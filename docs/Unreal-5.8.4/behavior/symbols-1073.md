# Записи 1072001–1073000

[По модулям](README.md) · [Предыдущий том](symbols-1072.md) · [Следующий том](symbols-1074.md)

<a id="sym-1072001"></a>

## SAnimTimingTrackNode::SLATE_BEGIN_ARGS

Source/Editor/Persona/Private/SAnimTimingPanel.h, строка 66 · function

```
SAnimTimingTrackNode::SLATE_BEGIN_ARGS(SAnimTimingTrackNode)
```

AST · строки 66–68

```
67 Инициализирует — : _bUseTooltip(true)
68 Пустое тело функции.
```

<a id="sym-1072002"></a>

## SAnimTimingTrackNode::SLATE_ATTRIBUTE

Source/Editor/Persona/Private/SAnimTimingPanel.h, строка 70 · prototype

```
SAnimTimingTrackNode::SLATE_ATTRIBUTE(float,ViewInputMin)
```

[Одноимённые определения макроса](macros.md#macro-1805)

<a id="sym-1072003"></a>

## SAnimTimingPanel::SLATE_BEGIN_ARGS

Source/Editor/Persona/Private/SAnimTimingPanel.h, строка 92 · function

```
SAnimTimingPanel::SLATE_BEGIN_ARGS(SAnimTimingPanel)
```

AST · строки 92–101

```
93 Инициализирует — : _InSequence(nullptr) , _WidgetWidth(0) , _CurrentPosition(0) , _ViewInputMin(0) , _ViewInputMax(0) , _InputMin(0) , _InputMax(0) , _OnSetInputViewRange()
101 Пустое тело функции.
```

<a id="sym-1072004"></a>

## SAnimTimingPanel::SLATE_ARGUMENT

Source/Editor/Persona/Private/SAnimTimingPanel.h, строка 103 · prototype

```
SAnimTimingPanel::SLATE_ARGUMENT(UAnimSequenceBase *,InSequence)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-1072005"></a>

## SAnimTimingPanel::Update

Source/Editor/Persona/Private/SAnimTimingPanel.h, строка 119 · prototype

```
void SAnimTimingPanel::Update()
```

[Разбор связанной реализации](symbols-1072.md#sym-1071968)

Комментарий исходника

```
Updates panel widgets
```

<a id="sym-1072006"></a>

## SAnimTimingPanel::IsElementDisplayEnabled

Source/Editor/Persona/Private/SAnimTimingPanel.h, строка 123 · prototype

```
bool SAnimTimingPanel::IsElementDisplayEnabled(ENotifyTimingElementType::Type ElementType) const
```

[Разбор связанной реализации](symbols-1072.md#sym-1071971)

Комментарий исходника

```
Access to display enabled flags in multiple forms
```

<a id="sym-1072007"></a>

## SAnimTimingPanel::IsElementDisplayChecked

Source/Editor/Persona/Private/SAnimTimingPanel.h, строка 124 · prototype

```
ECheckBoxState SAnimTimingPanel::IsElementDisplayChecked(ENotifyTimingElementType::Type ElementType) const
```

[Разбор связанной реализации](symbols-1072.md#sym-1071973)

<a id="sym-1072008"></a>

## SAnimTimingPanel::IsElementDisplayVisible

Source/Editor/Persona/Private/SAnimTimingPanel.h, строка 125 · prototype

```
EVisibility SAnimTimingPanel::IsElementDisplayVisible(ENotifyTimingElementType::Type ElementType) const
```

[Разбор связанной реализации](symbols-1072.md#sym-1071974)

<a id="sym-1072009"></a>

## SAnimTimingPanel::OnElementDisplayEnabledChanged

Source/Editor/Persona/Private/SAnimTimingPanel.h, строка 129 · prototype

```
void SAnimTimingPanel::OnElementDisplayEnabledChanged(ENotifyTimingElementType::Type ElementType)
```

[Разбор связанной реализации](symbols-1072.md#sym-1071972)

Комментарий исходника

```
Callback from slate when element display flag changes
@param ElementType - Flag to set
```

<a id="sym-1072010"></a>

## SAnimTimingPanel::GetTimingRelevantElements

Source/Editor/Persona/Private/SAnimTimingPanel.h, строка 134 · prototype

```
void SAnimTimingPanel::GetTimingRelevantElements(UAnimSequenceBase * Sequence,TArray<TSharedPtr<FTimingRelevantElementBase>> & Elements)
```

[Разбор связанной реализации](symbols-1072.md#sym-1071975)

Комментарий исходника

```
Inspects the provided sequence, collect and sorts the requested elements
@param Sequence - Sequence to inspect
@param Elements - Out array of elements
```

<a id="sym-1072011"></a>

## SAnimTimingPanel::Tick

Source/Editor/Persona/Private/SAnimTimingPanel.h, строка 139 · prototype

```
void SAnimTimingPanel::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-1072.md#sym-1071969)

Комментарий исходника

```
Tick the panel state
```

<a id="sym-1072012"></a>

## SAnimTimingPanel::RefreshTrackNodes

Source/Editor/Persona/Private/SAnimTimingPanel.h, строка 142 · prototype

```
void SAnimTimingPanel::RefreshTrackNodes()
```

[Разбор связанной реализации](symbols-1072.md#sym-1071970)

Комментарий исходника

```
Clears the timing track and rebuilds the nodes
```

<a id="sym-1072013"></a>

## S2ColumnWidget::Construct

Source/Editor/Persona/Private/SAnimTrackPanel.cpp, строка 21 · function

```
void S2ColumnWidget::Construct(const FArguments & InArgs)
```

AST · строки 21–50

```
23 Операция — this->ChildSlot [ SNew( SBorder ) .Padding( FMargin(2.f, 2.f) ) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .HAlign(HAlign_Left) .FillWidth(1) [ SAssignNew(LeftColumn, SVerticalBox) ] +SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Right) [ SNew( SBox ) .WidthOverride(InArgs._WidgetWidth) .HAlign(HAlign_Center) [ SAssignNew(RightColumn,SVerticalBox) ] ] ] ]
```

<a id="sym-1072014"></a>

## SAnimTrackPanel::Construct

Source/Editor/Persona/Private/SAnimTrackPanel.cpp, строка 55 · function

```
void SAnimTrackPanel::Construct(const FArguments & InArgs)
```

AST · строки 55–64

```
57 Записывает в ViewInputMin значение InArgs._ViewInputMin
58 Записывает в ViewInputMax значение InArgs._ViewInputMax
59 Записывает в InputMin значение InArgs._InputMin
60 Записывает в InputMax значение InArgs._InputMax
61 Записывает в OnSetInputViewRange значение InArgs._OnSetInputViewRange
63 Записывает в WidgetWidth значение InArgs._WidgetWidth
```

<a id="sym-1072015"></a>

## SAnimTrackPanel::Create2ColumnWidget

Source/Editor/Persona/Private/SAnimTrackPanel.cpp, строка 66 · function

```
TSharedRef<class S2ColumnWidget> SAnimTrackPanel::Create2ColumnWidget(TSharedRef<SVerticalBox> Parent)
```

AST · строки 66–78

```
68 Объявляет — TSharedPtr<S2ColumnWidget> NewTrack;
69 Операция — Parent->AddSlot() .AutoHeight() .VAlign(VAlign_Center) [ SAssignNew (NewTrack, S2ColumnWidget) .WidgetWidth(WidgetWidth) ]
77 Возвращает NewTrack.ToSharedRef()
```

<a id="sym-1072016"></a>

## SAnimTrackPanel::PanInputViewRange

Source/Editor/Persona/Private/SAnimTrackPanel.cpp, строка 80 · function

```
void SAnimTrackPanel::PanInputViewRange(int32 ScreenDelta,FVector2f ScreenViewSize)
```

AST · строки 80–90

```
82 Объявляет — FTrackScaleInfo ScaleInfo(ViewInputMin.Get(), ViewInputMax.Get(), 0.f, 0.f, ScreenViewSize);
84 Объявляет — float InputDeltaX = ScaleInfo.PixelsPerInput > 0.0f ? ScreenDelta/ScaleInfo.PixelsPerInput : 0.0f;
86 Объявляет — float NewViewInputMin = ViewInputMin.Get() + InputDeltaX;
87 Объявляет — float NewViewInputMax = ViewInputMax.Get() + InputDeltaX;
89 Вызывает InputViewRangeChanged(NewViewInputMin, NewViewInputMax)
```

<a id="sym-1072017"></a>

## SAnimTrackPanel::PanInputViewRange

Source/Editor/Persona/Private/SAnimTrackPanel.cpp, строка 92 · function

```
void SAnimTrackPanel::PanInputViewRange(int32 ScreenDelta,FVector2D ScreenViewSize)
```

AST · строки 92–95

```
94 Вызывает PanInputViewRange(ScreenDelta, UE::Slate::CastToVector2f(ScreenViewSize))
```

<a id="sym-1072018"></a>

## SAnimTrackPanel::InputViewRangeChanged

Source/Editor/Persona/Private/SAnimTrackPanel.cpp, строка 97 · function

```
void SAnimTrackPanel::InputViewRangeChanged(float ViewMin,float ViewMax)
```

Передаёт управление OnSetInputViewRange.ExecuteIfBound с аргументами ViewMin, ViewMax. Сам вызов записан как отдельная инструкция.

AST · строки 97–100

```
99 Вызывает OnSetInputViewRange.ExecuteIfBound(ViewMin, ViewMax)
```

<a id="sym-1072019"></a>

## FTrackColorTracker::FTrackColorTracker

Source/Editor/Persona/Private/SAnimTrackPanel.h, строка 25 · function

```
FTrackColorTracker::FTrackColorTracker()
```

AST · строки 25–28

```
26 Инициализирует — : CurrentColor(0)
27 Пустое тело функции.
```

<a id="sym-1072020"></a>

## FTrackColorTracker::AddColor

Source/Editor/Persona/Private/SAnimTrackPanel.h, строка 31 · function

```
void FTrackColorTracker::AddColor(FLinearColor NewColor)
```

Передаёт управление Colors.Add с аргументами NewColor. Сам вызов записан как отдельная инструкция.

AST · строки 31–34

```
33 Вызывает Colors.Add(NewColor)
```

<a id="sym-1072021"></a>

## FTrackColorTracker::GetNextColor

Source/Editor/Persona/Private/SAnimTrackPanel.h, строка 37 · function

```
FLinearColor FTrackColorTracker::GetNextColor()
```

AST · строки 37–42

```
39 Объявляет — FLinearColor& Col = Colors[CurrentColor++];
40 Обновляет CurrentColor операцией %= с Colors.Num()
41 Возвращает Col
```

<a id="sym-1072022"></a>

## S2ColumnWidget::SLATE_BEGIN_ARGS

Source/Editor/Persona/Private/SAnimTrackPanel.h, строка 64 · function

```
S2ColumnWidget::SLATE_BEGIN_ARGS(S2ColumnWidget)
```

AST · строки 64–65

```
65 Пустое тело функции.
```

<a id="sym-1072023"></a>

## S2ColumnWidget::SLATE_ARGUMENT

Source/Editor/Persona/Private/SAnimTrackPanel.h, строка 66 · prototype

```
S2ColumnWidget::SLATE_ARGUMENT(float,WidgetWidth)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-1072024"></a>

## SAnimTrackPanel::SLATE_BEGIN_ARGS

Source/Editor/Persona/Private/SAnimTrackPanel.h, строка 78 · function

```
SAnimTrackPanel::SLATE_BEGIN_ARGS(SAnimTrackPanel)
```

AST · строки 78–84

```
79 Инициализирует — : _ViewInputMin() , _ViewInputMax() , _InputMin() , _InputMax() , _OnSetInputViewRange()
84 Пустое тело функции.
```

<a id="sym-1072025"></a>

## SAnimTrackPanel::SLATE_ARGUMENT

Source/Editor/Persona/Private/SAnimTrackPanel.h, строка 86 · prototype

```
SAnimTrackPanel::SLATE_ARGUMENT(float,WidgetWidth)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-1072026"></a>

## SAnimTrackPanel::PanInputViewRange

Source/Editor/Persona/Private/SAnimTrackPanel.h, строка 97 · prototype

```
void SAnimTrackPanel::PanInputViewRange(int32 ScreenDelta,FVector2D ScreenViewSize)
```

[Разбор связанной реализации](symbols-1073.md#sym-1072017)

<a id="sym-1072027"></a>

## SAnimTrackPanel::PanInputViewRange

Source/Editor/Persona/Private/SAnimTrackPanel.h, строка 98 · prototype

```
void SAnimTrackPanel::PanInputViewRange(int32 ScreenDelta,FVector2f ScreenViewSize)
```

[Разбор связанной реализации](symbols-1073.md#sym-1072016)

<a id="sym-1072028"></a>

## SAnimTrackPanel::GetSequenceLength

Source/Editor/Persona/Private/SAnimTrackPanel.h, строка 100 · function

```
float SAnimTrackPanel::GetSequenceLength() const
```

AST · строки 100–100

```
100 Возвращает 0.0f
```

<a id="sym-1072029"></a>

## SAnimTrackPanel::InputViewRangeChanged

Source/Editor/Persona/Private/SAnimTrackPanel.h, строка 106 · prototype

```
void SAnimTrackPanel::InputViewRangeChanged(float ViewMin,float ViewMax)
```

[Разбор связанной реализации](symbols-1073.md#sym-1072018)

Комментарий исходника

```
Calls out to notify of a range change, can be overridden by derived classes to respond
but they must call this version too after processing range changes
```

<a id="sym-1072030"></a>

## SAnimTrackPanel::Create2ColumnWidget

Source/Editor/Persona/Private/SAnimTrackPanel.h, строка 109 · prototype

```
TSharedRef<class S2ColumnWidget> SAnimTrackPanel::Create2ColumnWidget(TSharedRef<SVerticalBox> Parent)
```

[Разбор связанной реализации](symbols-1073.md#sym-1072015)

Комментарий исходника

```
Create a 2 column widget
```

<a id="sym-1072031"></a>

## SBlendSpaceEditor::~SBlendSpaceEditor

Source/Editor/Persona/Private/SAnimationBlendSpace.cpp, строка 30 · function

```
SBlendSpaceEditor::~SBlendSpaceEditor()
```

Передаёт управление FCoreUObjectDelegates::OnObjectPropertyChanged.Remove с аргументами OnPropertyChangedHandleDelegateHandle. Сам вызов записан как отдельная инструкция.

AST · строки 30–33

```
32 Вызывает FCoreUObjectDelegates::OnObjectPropertyChanged.Remove(OnPropertyChangedHandleDelegateHandle)
```

<a id="sym-1072032"></a>

## SBlendSpaceEditor::Construct

Source/Editor/Persona/Private/SAnimationBlendSpace.cpp, строка 35 · function

```
void SBlendSpaceEditor::Construct(const FArguments & InArgs)
```

AST · строки 35–109

```
37 Записывает в BlendSpace значение InArgs._BlendSpace
39 Записывает в OnBlendSpaceSampleAdded значение InArgs._OnBlendSpaceSampleAdded
40 Записывает в OnBlendSpaceSampleDuplicated значение InArgs._OnBlendSpaceSampleDuplicated
41 Записывает в OnBlendSpaceSampleRemoved значение InArgs._OnBlendSpaceSampleRemoved
42 Записывает в OnBlendSpaceSampleReplaced значение InArgs._OnBlendSpaceSampleReplaced
43 Записывает в OnSetPreviewPosition значение InArgs._OnSetPreviewPosition
45 Записывает в bShouldSetPreviewPosition значение false
47 Вызывает SAnimEditorBase::Construct(SAnimEditorBase::FArguments() .DisplayAnimTimeline(false) .DisplayAnimScrubBar(InArgs._DisplayScrubBar) .DisplayAnimScrubBarEditing(false), PreviewScenePtr.Pin())
53 Операция — NonScrollEditorPanels->AddSlot() [ SNew(SVerticalBox) +SVerticalBox::Slot() .FillHeight(1.0f) [ SNew(SOverlay) + SOverlay::Slot() [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .FillWidth(1) .Padding(4.0f) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .FillWidth(1) .Padding(2) [ SNew(SVerticalBox) // Grid area +SVerticalBox::Slot() .FillHeight(1) [ SAssignNew(BlendSpaceGridWidget, SBlendSpaceGridWidget) .Cursor(EMouseCursor::Crosshairs) .BlendSpaceBase(BlendSpace) .NotifyHook(this) .Position(InArgs._PreviewPosition) .FilteredPosition(InArgs._PreviewFilteredPosition) .OnSampleMoved(this, &SBlendSpaceEditor::OnSampleMoved) .OnSampleRemoved(this, &SBlendSpaceEditor::OnSampleRemoved) .OnSampleAdded(this, &SBlendSpaceEditor::OnSampleAdded) .OnSampleDuplicated(this, &SBlendSpaceEditor::OnSampleDuplicated) .OnSampleReplaced(this, &SBlendSpaceEditor::OnSampleReplaced) .OnNavigateUp(InArgs._OnBlendSpaceNavigateUp) .OnNavigateDown(InArgs._OnBlendSpaceNavigateDown) .OnCanvasDoubleClicked(InArgs._OnBlendSpaceCanvasDoubleClicked) .OnSampleDoubleClicked(InArgs._OnBlendSpaceSampleDoubleClicked) .OnExtendSampleTooltip(InArgs._OnExtendSampleTooltip) .OnGetBlendSpaceSampleName(InArgs._OnGetBlendSpaceSampleName) .StatusBarName(InArgs._StatusBarName) ] ] ] ] ] ]
102 Записывает в OnPropertyChangedHandle значение FCoreUObjectDelegates::FOnObjectPropertyChanged::FDelegate::CreateRaw(this, &SBlendSpaceEditor::OnPropertyChanged)
103 Записывает в OnPropertyChangedHandleDelegateHandle значение FCoreUObjectDelegates::OnObjectPropertyChanged.Add(OnPropertyChangedHandle)
108 Вызывает ResampleData()
```

<a id="sym-1072033"></a>

## SBlendSpaceEditor::Construct

Source/Editor/Persona/Private/SAnimationBlendSpace.cpp, строка 111 · function

```
void SBlendSpaceEditor::Construct(const FArguments & InArgs,const TSharedRef<class IPersonaPreviewScene> & InPreviewScene)
```

AST · строки 111–116

```
113 Записывает в PreviewScenePtr значение InPreviewScene
115 Вызывает Construct(InArgs)
```

<a id="sym-1072034"></a>

## SBlendSpaceEditor::OnSampleMoved

Source/Editor/Persona/Private/SAnimationBlendSpace.cpp, строка 118 · function

```
void SBlendSpaceEditor::OnSampleMoved(const int32 SampleIndex,const FVector & NewValue,bool bIsInteractive)
```

AST · строки 118–146

```
120 Объявляет — bool bMoveSuccessful = true;
123 Если (!bIsInteractive || !SampleMoveTransaction.IsValid())
125   Записывает в SampleMoveTransaction значение MakeUnique<FScopedTransaction>(LOCTEXT("MoveSample", "Moving Blendspace Sample"))
126   Вызывает BlendSpace->Modify()
129 Если (BlendSpace->IsValidBlendSampleIndex(SampleIndex) && BlendSpace->GetBlendSample(SampleIndex).SampleValue != NewValue && !BlendSpace->IsTooCloseToExistingSamplePoint(NewValue, SampleIndex))
131   Записывает в bMoveSuccessful значение BlendSpace->EditSampleValue(SampleIndex, NewValue)
132   Если (bMoveSuccessful)
134     Вызывает BlendSpace->ValidateSampleData()
135     Вызывает BlendSpace->PostEditChange()
136     Вызывает ResampleData()
141 Если (!bIsInteractive)
143   Вызывает ensure(SampleMoveTransaction.IsValid())
144   Вызывает SampleMoveTransaction.Reset()
```

<a id="sym-1072035"></a>

## SBlendSpaceEditor::OnSampleRemoved

Source/Editor/Persona/Private/SAnimationBlendSpace.cpp, строка 148 · function

```
void SBlendSpaceEditor::OnSampleRemoved(const int32 SampleIndex)
```

AST · строки 148–165

```
150 Объявляет — FScopedTransaction ScopedTransaction(LOCTEXT("RemoveSample", "Removing Blendspace Sample"));
151 Вызывает BlendSpace->Modify()
153 Объявляет — const bool bRemoveSuccessful = BlendSpace->DeleteSample(SampleIndex);
154 Если (bRemoveSuccessful)
156   Вызывает ResampleData()
157   Вызывает BlendSpace->ValidateSampleData()
159   Вызывает BlendSpaceGridWidget->InvalidateCachedData()
160   Вызывает BlendSpaceGridWidget->InvalidateState()
162   Вызывает OnBlendSpaceSampleRemoved.ExecuteIfBound(SampleIndex)
163   Вызывает BlendSpace->PostEditChange()
```

<a id="sym-1072036"></a>

## SBlendSpaceEditor::OnSampleAdded

Source/Editor/Persona/Private/SAnimationBlendSpace.cpp, строка 168 · function

```
int32 SBlendSpaceEditor::OnSampleAdded(UAnimSequence * Animation,const FVector & Value,bool bRunAnalysis)
```

AST · строки 168–208

```
170 Объявляет — FScopedTransaction ScopedTransaction(LOCTEXT("AddSample", "Adding Blendspace Sample"));
171 Вызывает BlendSpace->Modify()
173 Объявляет — FVector AdjustedValue = Value;
174 Объявляет — bool bAnalyzed[3] = { false, false, false };
176 Если (BlendSpace->IsAsset() && bRunAnalysis)
178   Записывает в AdjustedValue значение BlendSpaceAnalysis::CalculateSampleValue(*BlendSpace, *Animation, 1.0, Value, bAnalyzed)
181 Объявляет — int32 NewSampleIndex = -1;
183 Если (BlendSpace->IsAsset())
185   Записывает в NewSampleIndex значение BlendSpace->AddSample(Animation, AdjustedValue)
187 Иначе
189   Записывает в NewSampleIndex значение BlendSpace->AddSample(AdjustedValue)
192 Если (NewSampleIndex >= 0)
194   Вызывает ResampleData()
195   Вызывает BlendSpace->ValidateSampleData()
197   Вызывает BlendSpaceGridWidget->InvalidateCachedData()
198   Вызывает BlendSpaceGridWidget->InvalidateState()
200   Если (OnBlendSpaceSampleAdded.IsBound())
202     Вызывает OnBlendSpaceSampleAdded.Execute(Animation, AdjustedValue, bRunAnalysis)
204   Вызывает BlendSpace->PostEditChange()
207 Возвращает NewSampleIndex
```

<a id="sym-1072037"></a>

## SBlendSpaceEditor::OnSampleDuplicated

Source/Editor/Persona/Private/SAnimationBlendSpace.cpp, строка 210 · function

```
void SBlendSpaceEditor::OnSampleDuplicated(const int32 SampleIndex,const FVector & NewValue,bool bRunAnalysis)
```

AST · строки 210–217

```
212 Объявляет — FScopedTransaction ScopedTransaction(LOCTEXT("DuplicateSample", "Duplicating Blendspace Sample"));
213 Вызывает BlendSpace->Modify()
215 Объявляет — const FBlendSample& OrigSample = BlendSpace->GetBlendSample(SampleIndex);
216 Вызывает OnSampleAdded(OrigSample.Animation, NewValue, bRunAnalysis)
```

<a id="sym-1072038"></a>

## SBlendSpaceEditor::OnSampleReplaced

Source/Editor/Persona/Private/SAnimationBlendSpace.cpp, строка 219 · function

```
void SBlendSpaceEditor::OnSampleReplaced(int32 InSampleIndex,UAnimSequence * Animation)
```

AST · строки 219–240

```
221 Объявляет — FScopedTransaction ScopedTransaction(LOCTEXT("ReplaceSample", "Replacing Blendspace Sample"));
222 Вызывает BlendSpace->Modify()
224 Объявляет — bool bUpdateSuccessful = false;
225 Если (BlendSpace->IsAsset())
227   Записывает в bUpdateSuccessful значение BlendSpace->ReplaceSampleAnimation(InSampleIndex, Animation)
229 Иначе
231   Записывает в bUpdateSuccessful значение true
234 Если (bUpdateSuccessful)
236   Вызывает ResampleData()
237   Вызывает BlendSpace->ValidateSampleData()
238   Вызывает OnBlendSpaceSampleReplaced.ExecuteIfBound(InSampleIndex, Animation)
```

<a id="sym-1072039"></a>

## SBlendSpaceEditor::PostUndoRedo

Source/Editor/Persona/Private/SAnimationBlendSpace.cpp, строка 242 · function

```
void SBlendSpaceEditor::PostUndoRedo()
```

AST · строки 242–256

```
245 Вызывает BlendSpace->ValidateSampleData()
246 Вызывает ResampleData()
249 Вызывает BlendSpaceGridWidget->InvalidateCachedData()
252 Вызывает BlendSpaceGridWidget->InvalidateState()
255 Записывает в bShouldSetPreviewPosition значение true
```

<a id="sym-1072040"></a>

## SBlendSpaceEditor::GetPreviewScene

Source/Editor/Persona/Private/SAnimationBlendSpace.cpp, строка 258 · function

```
TSharedPtr<class IPersonaPreviewScene> SBlendSpaceEditor::GetPreviewScene() const
```

Возвращает результат PreviewScenePtr.Pin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 258–261

```
260 Возвращает PreviewScenePtr.Pin()
```

<a id="sym-1072041"></a>

## SBlendSpaceEditor::UpdatePreviewParameter

Source/Editor/Persona/Private/SAnimationBlendSpace.cpp, строка 263 · function

```
void SBlendSpaceEditor::UpdatePreviewParameter() const
```

AST · строки 263–284

```
265 Если (GetPreviewScene().IsValid())
267   Объявляет — class UDebugSkelMeshComponent* Component = GetPreviewScene()->GetPreviewMeshComponent();
269   Если (Component != nullptr && Component->IsPreviewOn())
271     Если (Component->PreviewInstance->GetCurrentAsset() == BlendSpace)
273       Объявляет — const FVector PreviewPosition = BlendSpaceGridWidget->GetPreviewPosition();
274       Вызывает Component->PreviewInstance->SetBlendSpacePosition(PreviewPosition)
275       Вызывает GetPreviewScene()->InvalidateViews()
279 Иначе
279   Если (OnSetPreviewPosition.IsBound())
281     Объявляет — const FVector PreviewPosition = BlendSpaceGridWidget->GetPreviewPosition();
282     Вызывает OnSetPreviewPosition.Execute(PreviewPosition)
```

<a id="sym-1072042"></a>

## SBlendSpaceEditor::UpdateFromBlendSpaceState

Source/Editor/Persona/Private/SAnimationBlendSpace.cpp, строка 286 · function

```
void SBlendSpaceEditor::UpdateFromBlendSpaceState() const
```

AST · строки 286–303

```
288 Если (GetPreviewScene().IsValid())
290   Объявляет — class UDebugSkelMeshComponent* Component = GetPreviewScene()->GetPreviewMeshComponent();
292   Если (Component != nullptr && Component->IsPreviewOn())
294     Если (Component->PreviewInstance->GetCurrentAsset() == BlendSpace)
296       Объявляет — FVector FilteredPosition;
297       Объявляет — FVector Position;
298       Вызывает Component->PreviewInstance->GetBlendSpaceState(Position, FilteredPosition)
299       Вызывает BlendSpaceGridWidget->SetPreviewingState(Position, FilteredPosition)
```

<a id="sym-1072043"></a>

## SBlendSpaceEditor::Tick

Source/Editor/Persona/Private/SAnimationBlendSpace.cpp, строка 305 · function

```
void SBlendSpaceEditor::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 305–315

```
308 Если (BlendSpaceGridWidget->IsPreviewing() || bShouldSetPreviewPosition)
310   Вызывает UpdatePreviewParameter()
311   Записывает в bShouldSetPreviewPosition значение false
314 Вызывает UpdateFromBlendSpaceState()
```

<a id="sym-1072044"></a>

## SBlendSpaceEditor::OnPropertyChanged

Source/Editor/Persona/Private/SAnimationBlendSpace.cpp, строка 317 · function

```
void SBlendSpaceEditor::OnPropertyChanged(UObject * ObjectBeingModified,FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 317–325

```
319 Если (ObjectBeingModified == BlendSpace)
321   Вызывает BlendSpace->ValidateSampleData()
322   Вызывает ResampleData()
323   Вызывает BlendSpaceGridWidget->InvalidateCachedData()
```

<a id="sym-1072045"></a>

## SBlendSpaceEditor::NotifyPreChange

Source/Editor/Persona/Private/SAnimationBlendSpace.cpp, строка 327 · function

```
void SBlendSpaceEditor::NotifyPreChange(FProperty * PropertyAboutToChange)
```

AST · строки 327–333

```
329 Если (BlendSpace)
331   Вызывает BlendSpace->Modify()
```

<a id="sym-1072046"></a>

## SBlendSpaceEditor::NotifyPostChange

Source/Editor/Persona/Private/SAnimationBlendSpace.cpp, строка 335 · function

```
void SBlendSpaceEditor::NotifyPostChange(const FPropertyChangedEvent & PropertyChangedEvent,FProperty * PropertyThatChanged)
```

AST · строки 335–343

```
337 Если (BlendSpace)
339   Вызывает BlendSpace->ValidateSampleData()
340   Вызывает ResampleData()
341   Вызывает BlendSpace->MarkPackageDirty()
```

<a id="sym-1072047"></a>

## SBlendSpaceEditor::ResampleData

Source/Editor/Persona/Private/SAnimationBlendSpace.cpp, строка 345 · function

```
void SBlendSpaceEditor::ResampleData()
```

AST · строки 345–351

```
347 Если (BlendSpace)
349   Вызывает BlendSpace->ResampleData()
```

<a id="sym-1072048"></a>

## SBlendSpaceEditor::SLATE_BEGIN_ARGS

Source/Editor/Persona/Private/SAnimationBlendSpace.h, строка 23 · function

```
SBlendSpaceEditor::SLATE_BEGIN_ARGS(SBlendSpaceEditor)
```

AST · строки 23–27

```
24 Инициализирует — : _BlendSpace(nullptr) , _DisplayScrubBar(true) , _StatusBarName(TEXT("AssetEditor.AnimationEditor.MainMenu"))
27 Пустое тело функции.
```

<a id="sym-1072049"></a>

## SBlendSpaceEditor::SLATE_ARGUMENT

Source/Editor/Persona/Private/SAnimationBlendSpace.h, строка 28 · prototype

```
SBlendSpaceEditor::SLATE_ARGUMENT(UBlendSpace *,BlendSpace)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-1072050"></a>

## SBlendSpaceEditor::Construct

Source/Editor/Persona/Private/SAnimationBlendSpace.h, строка 48 · prototype

```
void SBlendSpaceEditor::Construct(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-1073.md#sym-1072032)

<a id="sym-1072051"></a>

## SBlendSpaceEditor::Construct

Source/Editor/Persona/Private/SAnimationBlendSpace.h, строка 50 · prototype

```
void SBlendSpaceEditor::Construct(const FArguments & InArgs,const TSharedRef<class IPersonaPreviewScene> & InPreviewScene)
```

[Разбор связанной реализации](symbols-1073.md#sym-1072033)

<a id="sym-1072052"></a>

## SBlendSpaceEditor::Tick

Source/Editor/Persona/Private/SAnimationBlendSpace.h, строка 53 · prototype

```
void SBlendSpaceEditor::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-1073.md#sym-1072043)

Комментарий исходника

```
Begin SWidget overrides
```

<a id="sym-1072053"></a>

## SBlendSpaceEditor::NotifyPreChange

Source/Editor/Persona/Private/SAnimationBlendSpace.h, строка 57 · prototype

```
void SBlendSpaceEditor::NotifyPreChange(FProperty * PropertyAboutToChange)
```

[Разбор связанной реализации](symbols-1073.md#sym-1072045)

Комментарий исходника

```
Begin FNotifyHook overrides
```

<a id="sym-1072054"></a>

## SBlendSpaceEditor::NotifyPostChange

Source/Editor/Persona/Private/SAnimationBlendSpace.h, строка 58 · prototype

```
void SBlendSpaceEditor::NotifyPostChange(const FPropertyChangedEvent & PropertyChangedEvent,FProperty * PropertyThatChanged)
```

[Разбор связанной реализации](symbols-1073.md#sym-1072046)

<a id="sym-1072055"></a>

## SBlendSpaceEditor::OnSampleMoved

Source/Editor/Persona/Private/SAnimationBlendSpace.h, строка 62 · prototype

```
void SBlendSpaceEditor::OnSampleMoved(const int32 SampleIndex,const FVector & NewValue,bool bIsInteractive)
```

[Разбор связанной реализации](symbols-1073.md#sym-1072034)

<a id="sym-1072056"></a>

## SBlendSpaceEditor::OnSampleRemoved

Source/Editor/Persona/Private/SAnimationBlendSpace.h, строка 63 · prototype

```
void SBlendSpaceEditor::OnSampleRemoved(const int32 SampleIndex)
```

[Разбор связанной реализации](symbols-1073.md#sym-1072035)

<a id="sym-1072057"></a>

## SBlendSpaceEditor::OnSampleAdded

Source/Editor/Persona/Private/SAnimationBlendSpace.h, строка 64 · prototype

```
int32 SBlendSpaceEditor::OnSampleAdded(UAnimSequence * Animation,const FVector & Value,bool bRunAnalysis)
```

[Разбор связанной реализации](symbols-1073.md#sym-1072036)

<a id="sym-1072058"></a>

## SBlendSpaceEditor::OnSampleDuplicated

Source/Editor/Persona/Private/SAnimationBlendSpace.h, строка 65 · prototype

```
void SBlendSpaceEditor::OnSampleDuplicated(const int32 SampleIndex,const FVector & NewValue,bool bRunAnalysis)
```

[Разбор связанной реализации](symbols-1073.md#sym-1072037)

<a id="sym-1072059"></a>

## SBlendSpaceEditor::OnSampleReplaced

Source/Editor/Persona/Private/SAnimationBlendSpace.h, строка 66 · prototype

```
void SBlendSpaceEditor::OnSampleReplaced(const int32 SampleIndex,UAnimSequence * Animation)
```

[Разбор связанной реализации](symbols-1073.md#sym-1072038)

<a id="sym-1072060"></a>

## SBlendSpaceEditor::GetEditorObject

Source/Editor/Persona/Private/SAnimationBlendSpace.h, строка 69 · function

```
UAnimationAsset * SBlendSpaceEditor::GetEditorObject() const
```

AST · строки 69–69

```
69 Возвращает BlendSpace
```

<a id="sym-1072061"></a>

## SBlendSpaceEditor::PostUndo

Source/Editor/Persona/Private/SAnimationBlendSpace.h, строка 73 · function

```
void SBlendSpaceEditor::PostUndo(bool bSuccess)
```

Передаёт управление PostUndoRedo без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 73–73

```
73 Вызывает PostUndoRedo()
```

<a id="sym-1072062"></a>

## SBlendSpaceEditor::PostRedo

Source/Editor/Persona/Private/SAnimationBlendSpace.h, строка 74 · function

```
void SBlendSpaceEditor::PostRedo(bool bSuccess)
```

Передаёт управление PostUndoRedo без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 74–74

```
74 Вызывает PostUndoRedo()
```

<a id="sym-1072063"></a>

## SBlendSpaceEditor::PostUndoRedo

Source/Editor/Persona/Private/SAnimationBlendSpace.h, строка 77 · prototype

```
void SBlendSpaceEditor::PostUndoRedo()
```

[Разбор связанной реализации](symbols-1073.md#sym-1072039)

Комментарий исходника

```
Delegate which is called when the Editor has performed an undo operation
```

<a id="sym-1072064"></a>

## SBlendSpaceEditor::UpdatePreviewParameter

Source/Editor/Persona/Private/SAnimationBlendSpace.h, строка 80 · prototype

```
void SBlendSpaceEditor::UpdatePreviewParameter() const
```

[Разбор связанной реализации](symbols-1073.md#sym-1072041)

Комментарий исходника

```
Updates Persona's preview window
```

<a id="sym-1072065"></a>

## SBlendSpaceEditor::UpdateFromBlendSpaceState

Source/Editor/Persona/Private/SAnimationBlendSpace.h, строка 83 · prototype

```
void SBlendSpaceEditor::UpdateFromBlendSpaceState() const
```

[Разбор связанной реализации](symbols-1073.md#sym-1072042)

Комментарий исходника

```
Updates Persona's preview window with additional data that should always be shown.
```

<a id="sym-1072066"></a>

## SBlendSpaceEditor::GetPreviewScene

Source/Editor/Persona/Private/SAnimationBlendSpace.h, строка 86 · prototype

```
TSharedPtr<class IPersonaPreviewScene> SBlendSpaceEditor::GetPreviewScene() const
```

[Разбор связанной реализации](symbols-1073.md#sym-1072040)

Комментарий исходника

```
Retrieves the preview scene shown by Persona
```

<a id="sym-1072067"></a>

## SBlendSpaceEditor::OnPropertyChanged

Source/Editor/Persona/Private/SAnimationBlendSpace.h, строка 89 · prototype

```
void SBlendSpaceEditor::OnPropertyChanged(UObject * ObjectBeingModified,FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1073.md#sym-1072044)

Комментарий исходника

```
Global callback to anticipate on changes to the blend space
```

<a id="sym-1072068"></a>

## SBlendSpaceEditor::ResampleData

Source/Editor/Persona/Private/SAnimationBlendSpace.h, строка 91 · prototype

```
void SBlendSpaceEditor::ResampleData()
```

[Разбор связанной реализации](symbols-1073.md#sym-1072047)

<a id="sym-1072069"></a>

## PaintTriangle

Source/Editor/Persona/Private/SAnimationBlendSpaceGridWidget.cpp, строка 75 · function

```
void PaintTriangle(const FVector2D & P0,const FVector2D & P1,const FVector2D & P2,const FGeometry & AllottedGeometry,FLinearColor Color,const FSlateBrush * Brush,FSlateWindowElementList & OutDrawElements,int32 DrawLayerId)
```

AST · строки 75–102

```
85 Объявляет — const FVector2D* Points[3] = { &P0, &P1, &P2 };
87 Объявляет — TArray<FSlateVertex> Vertices;
88 Вызывает Vertices.Reserve(3)
90 Цикл — for (int32 PointIndex = 0; PointIndex != 3; ++PointIndex)
92   Вызывает Vertices.AddZeroed()
93   Объявляет — FSlateVertex& NewVert = Vertices.Last();
94   Записывает в NewVert.Position значение FVector2f(AllottedGeometry.LocalToAbsolute(*Points[PointIndex]))
95   Записывает в NewVert.Color значение Color.ToFColor(false)
99 Объявляет — TArray<SlateIndex> VertexIndices = { 0, 1, 2 };
100 Вызывает FSlateDrawElement::MakeCustomVerts( OutDrawElements, DrawLayerId, Brush->GetRenderingResource(), Vertices, VertexIndices, nullptr, 0, 0)
```

<a id="sym-1072070"></a>

## PaintPolygon

Source/Editor/Persona/Private/SAnimationBlendSpaceGridWidget.cpp, строка 107 · function

```
void PaintPolygon(TArray<FVector2D> & Points,const FGeometry & AllottedGeometry,FLinearColor FillColor,FLinearColor OutlineColor,const FSlateBrush * Brush,FSlateWindowElementList & OutDrawElements,int32 DrawLayerId)
```

AST · строки 107–176

```
116 Объявляет — TArray<FSlateVertex> Vertices;
117 Вызывает Vertices.Reserve(Points.Num() + 1)
120 Вызывает Vertices.AddZeroed()
122 Объявляет — FSlateVertex& MidVertex = Vertices.Last();
123 Цикл — for (int32 PointIndex = 0; PointIndex != Points.Num(); ++PointIndex)
125   Вызывает Vertices.AddZeroed()
126   Объявляет — FSlateVertex& NewVert = Vertices.Last();
127   Записывает в NewVert.Position значение FVector2f(AllottedGeometry.LocalToAbsolute(Points[PointIndex]))
128   Записывает в NewVert.Color значение FillColor.ToFColor(false)
129   Обновляет MidVertex.Position операцией += с NewVert.Position
131 Обновляет MidVertex.Position операцией /= с static_cast<float>(Points.Num())
132 Записывает в MidVertex.Color значение FillColor.ToFColor(false)
135 Операция — struct FComparePoints { FComparePoints(const FSlateVertex& Mid) : MidPoint(Mid) {} bool operator()(const FSlateVertex& A, const FSlateVertex& B) const { const FVector2D DeltaA = FVector2D(A.Position) - FVector2D(MidPoint.Position); const FVector2D DeltaB = FVector2D(B.Position) - FVector2D(MidPoint.Position); const double AngleA = FMath::Atan2(DeltaA.Y, DeltaA.X); const double AngleB = FMath::Atan2(DeltaB.Y, DeltaB.X); return AngleA < AngleB; } FSlateVertex MidPoint; }
148 Вызывает Algo::Sort(MakeArrayView(Vertices.GetData() + 1, Vertices.Num() - 1), FComparePoints(MidVertex))
150 Если (FillColor.A > 0)
153   Объявляет — TArray<SlateIndex> VertexIndices;
154   Цикл — for (int VertexIndex = 1; VertexIndex < Vertices.Num(); ++VertexIndex)
156     Вызывает VertexIndices.Add(0)
157     Вызывает VertexIndices.Add(VertexIndex)
158     Вызывает VertexIndices.Add(VertexIndex + 1 >= Vertices.Num() ? 1 : VertexIndex + 1)
161   Вызывает FSlateDrawElement::MakeCustomVerts( OutDrawElements, DrawLayerId, Brush->GetRenderingResource(), Vertices, VertexIndices, nullptr, 0, 0)
165 Если (OutlineColor.A > 0)
167   Объявляет — TArray<FVector2D> LinePoints;
168   Вызывает LinePoints.Reserve(Points.Num() + 1)
169   Цикл — for (int VertexIndex = 1; VertexIndex <= Vertices.Num(); ++VertexIndex)
171     Вызывает LinePoints.Add(FVector2D(VertexIndex < Vertices.Num() ? Vertices[VertexIndex].Position : Vertices[1].Position))
173   Вызывает FSlateDrawElement::MakeLines( OutDrawElements, DrawLayerId + 1, FPaintGeometry(), LinePoints, ESlateDrawEffect::None, OutlineColor, true, 1.0f)
```

<a id="sym-1072071"></a>

## PaintPolygon::FComparePoints::FComparePoints

Source/Editor/Persona/Private/SAnimationBlendSpaceGridWidget.cpp, строка 137 · function

```
PaintPolygon::FComparePoints::FComparePoints(const FSlateVertex & Mid)
```

AST · строки 137–137

```
137 Инициализирует — : MidPoint(Mid)
137 Пустое тело функции.
```

<a id="sym-1072072"></a>

## PaintPolygon::FComparePoints::operator ()

Source/Editor/Persona/Private/SAnimationBlendSpaceGridWidget.cpp, строка 138 · function

```
bool PaintPolygon::FComparePoints::operator ()(const FSlateVertex & A,const FSlateVertex & B) const
```

AST · строки 138–145

```
140 Объявляет — const FVector2D DeltaA = FVector2D(A.Position) - FVector2D(MidPoint.Position);
141 Объявляет — const FVector2D DeltaB = FVector2D(B.Position) - FVector2D(MidPoint.Position);
142 Объявляет — const double AngleA = FMath::Atan2(DeltaA.Y, DeltaA.X);
143 Объявляет — const double AngleB = FMath::Atan2(DeltaB.Y, DeltaB.X);
144 Возвращает AngleA < AngleB
```

<a id="sym-1072073"></a>

## PaintCircle

Source/Editor/Persona/Private/SAnimationBlendSpaceGridWidget.cpp, строка 179 · function

```
void PaintCircle(const FVector2D & Centre,const float Radius,const int32 NumVerts,const FGeometry & AllottedGeometry,FLinearColor FillColor,FLinearColor OutlineColor,const FSlateBrush * Brush,FSlateWindowElementList & OutDrawElements,int32 DrawLayerId)
```

AST · строки 179–205

```
191 Объявляет — int32 NumVertsPerSector = ((NumVerts + 3) / 4);
192 Объявляет — TArray<FVector2D> Points;
193 Вызывает Points.SetNum(NumVertsPerSector * 4)
194 Цикл — for (int32 Index = 0 ; Index != NumVertsPerSector ; ++Index)
196   Объявляет — float Angle = Index * (HALF_PI / NumVertsPerSector);
197   Объявляет — float S, C;
198   Вызывает FMath::SinCos(&S, &C, Angle)
199   Записывает в Points[Index + NumVertsPerSector * 0] значение Centre + FVector2D(C * Radius, S * Radius)
200   Записывает в Points[Index + NumVertsPerSector * 1] значение Centre + FVector2D(-S * Radius, C * Radius)
201   Записывает в Points[Index + NumVertsPerSector * 2] значение Centre + FVector2D(-C * Radius, -S * Radius)
202   Записывает в Points[Index + NumVertsPerSector * 3] значение Centre + FVector2D(S * Radius, -C * Radius)
204 Вызывает PaintPolygon(Points, AllottedGeometry, FillColor, OutlineColor, Brush, OutDrawElements, DrawLayerId)
```

<a id="sym-1072074"></a>

## SBlendSpaceGridWidget::Construct

Source/Editor/Persona/Private/SAnimationBlendSpaceGridWidget.cpp, строка 207 · function

```
void SBlendSpaceGridWidget::Construct(const FArguments & InArgs)
```

AST · строки 207–475

```
209 Записывает в BlendSpaceBase значение InArgs._BlendSpaceBase
210 Записывает в PreviousBlendSpaceBase значение BlendSpaceBase.Get()
211 Записывает в TargetPosition значение InArgs._Position
212 Записывает в FilteredPosition значение InArgs._FilteredPosition
213 Записывает в NotifyHook значение InArgs._NotifyHook
214 Записывает в OnSampleAdded значение InArgs._OnSampleAdded
215 Записывает в OnSampleDuplicated значение InArgs._OnSampleDuplicated
216 Записывает в OnSampleMoved значение InArgs._OnSampleMoved
217 Записывает в OnSampleRemoved значение InArgs._OnSampleRemoved
218 Записывает в OnSampleReplaced значение InArgs._OnSampleReplaced
219 Записывает в OnNavigateUp значение InArgs._OnNavigateUp
220 Записывает в OnNavigateDown значение InArgs._OnNavigateDown
221 Записывает в OnCanvasDoubleClicked значение InArgs._OnCanvasDoubleClicked
222 Записывает в OnSampleDoubleClicked значение InArgs._OnSampleDoubleClicked
223 Записывает в OnGetBlendSpaceSampleName значение InArgs._OnGetBlendSpaceSampleName
224 Записывает в OnExtendSampleTooltip значение InArgs._OnExtendSampleTooltip
225 Записывает в bReadOnly значение InArgs._ReadOnly
226 Записывает в bShowAxisLabels значение InArgs._ShowAxisLabels
227 Записывает в bShowSettingsButtons значение InArgs._ShowSettingsButtons
228 Записывает в StatusBarName значение InArgs._StatusBarName
230 Записывает в GridType значение (BlendSpaceBase.Get() != nullptr && BlendSpaceBase.Get()->IsA<UBlendSpace1D>()) ? EGridType::SingleAxis : EGridType::TwoAxis
231 Записывает в BlendParametersToDraw значение (GridType == EGridType::SingleAxis) ? 1 : 2
233 Записывает в HighlightedSampleIndex значение SelectedSampleIndex = DraggedSampleIndex = ToolTipSampleIndex = INDEX_NONE
234 Записывает в DragState значение EDragState::None
236 Записывает в bHighlightPreviewPin значение false
238 Записывает в PreviewPosition.X значение BlendSpaceBase.Get() != nullptr ? (BlendSpaceBase.Get()->GetBlendParameter(0).GetRange() * .5f) + BlendSpaceBase.Get()->GetBlendParameter(0).Min : 0.0f
239 Записывает в PreviewPosition.Y значение BlendSpaceBase.Get() != nullptr ? (GridType == EGridType::TwoAxis ? (BlendSpaceBase.Get()->GetBlendParameter(1).GetRange() * .5f) + BlendSpaceBase.Get()->GetBlendParameter(1).Min : 0.0f) : 0.0f
240 Записывает в PreviewPosition.Z значение 0.0f
242 Записывает в PreviewFilteredPosition значение PreviewPosition
244 Записывает в bShowTriangulation значение true
245 Записывает в bMouseIsOverGeometry значение false
246 Записывает в bRefreshCachedData значение true
247 Записывает в bStretchToFit значение true
248 Записывает в bShowAnimationNames значение false
251 Вызывает FGenericCommands::Register()
252 Вызывает BindCommands()
254 Записывает в InvalidSamplePositionDragDropText значение FText::FromString(TEXT("Invalid Sample Position"))
257 Записывает в KeyColor значение FAppStyle::GetSlateColor("BlendSpaceKey.Regular")
258 Записывает в HighlightKeyColor значение FAppStyle::GetSlateColor("BlendSpaceKey.Highlight")
259 Записывает в SelectKeyColor значение FAppStyle::GetSlateColor("BlendSpaceKey.Pressed")
260 Записывает в PreDragKeyColor значение FAppStyle::GetSlateColor("BlendSpaceKey.Pressed")
261 Записывает в DragKeyColor значение FAppStyle::GetSlateColor("BlendSpaceKey.Drag")
262 Записывает в InvalidColor значение FAppStyle::GetSlateColor("BlendSpaceKey.Invalid")
263 Записывает в DropKeyColor значение FAppStyle::GetSlateColor("BlendSpaceKey.Drop")
264 Записывает в PreviewKeyColor значение FAppStyle::GetSlateColor("BlendSpaceKey.Preview")
265 Записывает в GridLinesColor значение GetDefault<UEditorStyleSettings>()->RegularColor
266 Записывает в GridOutlineColor значение GetDefault<UEditorStyleSettings>()->RuleColor
267 Записывает в TriangulationColor значение FSlateColor(EStyleColor::Foreground)
268 Записывает в TriangulationCurrentColor значение FSlateColor(EStyleColor::Highlight)
271 Записывает в BackgroundImage значение FAppStyle::GetBrush(TEXT("Graph.Panel.SolidBackground"))
272 Записывает в KeyBrush значение FAppStyle::GetBrush("CurveEd.CurveKey")
273 Записывает в PreviewBrush значение FAppStyle::GetBrush("BlendSpaceEditor.PreviewIcon")
274 Записывает в ArrowBrushes[(uint8)EArrowDirection::Up] значение FAppStyle::GetBrush("BlendSpaceEditor.ArrowUp")
275 Записывает в ArrowBrushes[(uint8)EArrowDirection::Down] значение FAppStyle::GetBrush("BlendSpaceEditor.ArrowDown")
276 Записывает в ArrowBrushes[(uint8)EArrowDirection::Right] значение FAppStyle::GetBrush("BlendSpaceEditor.ArrowRight")
277 Записывает в ArrowBrushes[(uint8)EArrowDirection::Left] значение FAppStyle::GetBrush("BlendSpaceEditor.ArrowLeft")
278 Записывает в LabelBrush значение FAppStyle::GetBrush(TEXT("BlendSpaceEditor.LabelBackground"))
281 Записывает в FontInfo значение FAppStyle::GetFontStyle("CurveEd.InfoFont")
284 Записывает в KeySize значение FVector2D(11.0f, 11.0f)
285 Записывает в PreviewSize значение FVector2D(21.0f, 21.0f)
286 Записывает в DragThreshold значение 9.0f
287 Записывает в ClickAndHighlightThreshold значение 12.0f
288 Записывает в TextMargin значение 8.0f
289 Записывает в GridMargin значение bShowAxisLabels ? FMargin(MaxVerticalAxisTextWidth + (TextMargin * 2.0f), TextMargin, (HorizontalAxisMaxTextWidth *.5f) + TextMargin, MaxHorizontalAxisTextHeight + (TextMargin * 2.0f)) : FMargin(TextMargin, TextMargin, TextMargin, TextMargin)
292 Объявляет — const bool bShowInputBoxLabel = true;
294 Операция — this->ChildSlot [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() [ SNew(SBorder) .VAlign(VAlign_Top) .HAlign(HAlign_Left) .BorderImage(FAppStyle::GetBrush("NoBorder")) .DesiredSizeScale(FVector2D(1.0f, 1.0f)) .Padding_Lambda([&]() { return FMargin(GridMargin.Left + 6.f, 0, 0, 0) + GridRatioMargin; }) [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() // Button to show triangulation .AutoWidth() [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("NoBorder")) .Visibility(TAttribute<EVisibility>::Create(TAttribute<EVisibility>::FGetter::CreateSP(this, &SBlendSpaceGridWidget::GetTriangulationButtonVisibility))) .VAlign(VAlign_Center) [ SNew(SButton) .ToolTipText(LOCTEXT("ShowTriangulation", "Show Triangulation")) .OnClicked(this, &SBlendSpaceGridWidget::ToggleTriangulationVisibility) .ButtonColorAndOpacity_Lambda([this]() -> FLinearColor { return bShowTriangulation ? FAppStyle::GetSlateColor("SelectionColor").GetSpecifiedColor() : FLinearColor::White; }) .ContentPadding(1.f) [ SNew(SImage) .Image(FAppStyle::GetBrush("BlendSpaceEditor.ToggleTriangulation")) .ColorAndOpacity(FSlateColor::UseForeground()) ] ] ] + SHorizontalBox::Slot() // Button to toggle labels .AutoWidth() [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("NoBorder")) .Visibility(TAttribute<EVisibility>::Create(TAttribute<EVisibility>::FGetter::CreateSP(this, &SBlendSpaceGridWidget::GetAnimationNamesButtonVisibility))) .VAlign(VAlign_Center) [ SNew(SButton) .ToolTipText(LOCTEXT("ShowAnimationNames", "Show Sample Names")) .OnClicked(this, &SBlendSpaceGridWidget::ToggleShowAnimationNames) .ButtonColorAndOpacity_Lambda([this]() -> FLinearColor { return bShowAnimationNames ? FAppStyle::GetSlateColor("SelectionColor").GetSpecifiedColor() : FLinearColor::White; }) .ContentPadding(1.f) [ SNew(SImage) .Image(FAppStyle::GetBrush("BlendSpaceEditor.ToggleLabels")) .ColorAndOpacity(FSlateColor::UseForeground()) ] ] ] + SHorizontalBox::Slot() // Button to fit or stretch the graph .AutoWidth() [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("NoBorder")) .Visibility(TAttribute<EVisibility>::Create(TAttribute<EVisibility>::FGetter::CreateSP(this, &SBlendSpaceGridWidget::GetFittingButtonVisibility))) .VAlign(VAlign_Center) [ SNew(SButton) .ToolTipText(this, &SBlendSpaceGridWidget::GetFittingTypeButtonToolTipText) .OnClicked(this, &SBlendSpaceGridWidget::ToggleFittingType) .ContentPadding(1.f) .ButtonColorAndOpacity_Lambda([this]() -> FLinearColor { return bStretchToFit ? FAppStyle::GetSlateColor("SelectionColor").GetSpecifiedColor() : FLinearColor::White; }) [ SNew(SImage) .Image(FAppStyle::GetBrush("BlendSpaceEditor.ZoomToFit")) .ColorAndOpacity(FSlateColor::UseForeground()) ] ] ] + SHorizontalBox::Slot() // Sample X value input .AutoWidth() [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("NoBorder")) .Visibility(TAttribute<EVisibility>::Create(TAttribute<EVisibility>::FGetter::CreateSP(this, &SBlendSpaceGridWidget::GetInputBoxVisibility, 0))) .VAlign(VAlign_Center) [ CreateGridEntryBox(0, bShowInputBoxLabel).ToSharedRef() ] ] + SHorizontalBox::Slot() // Sample Y value input .AutoWidth() [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("NoBorder")) .Visibility(TAttribute<EVisibility>::Create(TAttribute<EVisibility>::FGetter::CreateSP(this, &SBlendSpaceGridWidget::GetInputBoxVisibility, 1))) .VAlign(VAlign_Center) [ CreateGridEntryBox(1, bShowInputBoxLabel).ToSharedRef() ] ] ] + SVerticalBox::Slot() // Tip for dragging in, when there are no samples .AutoHeight() .Padding(FMargin(2.0f, 3.0f, 0.0f, 0.0f )) [ SNew(STextBlock) .Text(LOCTEXT("BlendSpaceSamplesToolTip", "Drag and Drop Animations from the Asset Browser to place Sample Points")) .Font(FAppStyle::GetFontStyle(TEXT("AnimViewport.MessageFont"))) .ColorAndOpacity(FLinearColor(1.0f, 1.0f, 1.0f, 0.7f)) .Visibility(TAttribute<EVisibility>::Create(TAttribute<EVisibility>::FGetter::CreateSP(this, &SBlendSpaceGridWidget::GetSampleToolTipVisibility))) ] + SVerticalBox::Slot() // Tip for adjusting the preview point .AutoHeight() .Padding(FMargin(2.0f, 3.0f, 0.0f, 0.0f)) [ SNew(STextBlock) .Text(LOCTEXT("BlendspacePreviewToolTip", "Hold Control to set the Preview Point (Green)" )) .Font(FAppStyle::GetFontStyle(TEXT("AnimViewport.MessageFont"))) .ColorAndOpacity(FLinearColor(1.0f, 1.0f, 1.0f, 0.7f)) .Visibility(TAttribute<EVisibility>::Create(TAttribute<EVisibility>::FGetter::CreateSP(this, &SBlendSpaceGridWidget::GetPreviewToolTipVisibility))) ] ] ] ] ] ]
435 Операция — SAssignNew(ToolTip, SToolTip) .BorderImage(FCoreStyle::Get().GetBrush("ToolTip.Background")) [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() [ SNew(STextBlock) .Text(this, &SBlendSpaceGridWidget::GetToolTipAnimationName) .Font(FCoreStyle::Get().GetFontStyle("ToolTip.LargerFont")) ] + SVerticalBox::Slot() .AutoHeight() [ SNew(STextBlock) .Text(this, &SBlendSpaceGridWidget::GetToolTipSampleValue) .Font(FCoreStyle::Get().GetFontStyle("ToolTip.LargerFont")) ] + SVerticalBox::Slot() .AutoHeight() [ SNew(STextBlock) .Text(this, &SBlendSpaceGridWidget::GetToolTipSampleValidity) .Font(FCoreStyle::Get().GetFontStyle("ToolTip.LargerFont")) .Visibility_Lambda([this]() { return GetToolTipSampleValidity().IsEmpty() ? EVisibility::Collapsed : EVisibility::Visible; }) ] + SVerticalBox::Slot() .AutoHeight() [ SAssignNew(ToolTipExtensionContainer, SBox) ] ]
471 Если (TargetPosition.IsSet())
473   Вызывает StartPreviewing()
```

<a id="sym-1072075"></a>

## SBlendSpaceGridWidget::Construct::__anonfe76272b0102

Source/Editor/Persona/Private/SAnimationBlendSpaceGridWidget.cpp, строка 313 · function

```
SBlendSpaceGridWidget::Construct::__anonfe76272b0102()
```

Лямбда AST · строки 313–313

```
313 Захват лямбды — [&]
313 Возвращает FMargin(GridMargin.Left + 6.f, 0, 0, 0) + GridRatioMargin
```

<a id="sym-1072076"></a>

## SBlendSpaceGridWidget::Construct::__anonfe76272b0202

Source/Editor/Persona/Private/SAnimationBlendSpaceGridWidget.cpp, строка 331 · function

```
FLinearColor SBlendSpaceGridWidget::Construct::__anonfe76272b0202()
```

Лямбда AST · строки 331–331

```
331 Захват лямбды — [this]
331 Возвращает bShowTriangulation ? FAppStyle::GetSlateColor("SelectionColor").GetSpecifiedColor() : FLinearColor::White
```

<a id="sym-1072077"></a>

## SBlendSpaceGridWidget::Construct::__anonfe76272b0302

Source/Editor/Persona/Private/SAnimationBlendSpaceGridWidget.cpp, строка 352 · function

```
FLinearColor SBlendSpaceGridWidget::Construct::__anonfe76272b0302()
```

Лямбда AST · строки 352–352

```
352 Захват лямбды — [this]
352 Возвращает bShowAnimationNames ? FAppStyle::GetSlateColor("SelectionColor").GetSpecifiedColor() : FLinearColor::White
```

<a id="sym-1072078"></a>

## SBlendSpaceGridWidget::Construct::__anonfe76272b0402

Source/Editor/Persona/Private/SAnimationBlendSpaceGridWidget.cpp, строка 374 · function

```
FLinearColor SBlendSpaceGridWidget::Construct::__anonfe76272b0402()
```

Лямбда AST · строки 374–374

```
374 Захват лямбды — [this]
374 Возвращает bStretchToFit ? FAppStyle::GetSlateColor("SelectionColor").GetSpecifiedColor() : FLinearColor::White
```

<a id="sym-1072079"></a>

## SBlendSpaceGridWidget::Construct::__anonfe76272b0502

Source/Editor/Persona/Private/SAnimationBlendSpaceGridWidget.cpp, строка 461 · function

```
SBlendSpaceGridWidget::Construct::__anonfe76272b0502()
```

Лямбда AST · строки 461–461

```
461 Захват лямбды — [this]
461 Возвращает GetToolTipSampleValidity().IsEmpty() ? EVisibility::Collapsed : EVisibility::Visible
```

<a id="sym-1072080"></a>

## SBlendSpaceGridWidget::~SBlendSpaceGridWidget

Source/Editor/Persona/Private/SAnimationBlendSpaceGridWidget.cpp, строка 477 · function

```
SBlendSpaceGridWidget::~SBlendSpaceGridWidget()
```

Передаёт управление EnableStatusBarMessage с аргументами false. Сам вызов записан как отдельная инструкция.

AST · строки 477–480

```
479 Вызывает EnableStatusBarMessage(false)
```

<a id="sym-1072081"></a>

## SBlendSpaceGridWidget::CreateGridEntryBox

Source/Editor/Persona/Private/SAnimationBlendSpaceGridWidget.cpp, строка 482 · function

```
TSharedPtr<SWidget> SBlendSpaceGridWidget::CreateGridEntryBox(const int32 BoxIndex,const bool bShowLabel)
```

AST · строки 482–505

```
484 Возвращает SNew(SNumericEntryBox<float>) .Font(FAppStyle::GetFontStyle("CurveEd.InfoFont")) .Value(this, &SBlendSpaceGridWidget::GetInputBoxValue, BoxIndex) .UndeterminedString(LOCTEXT("MultipleValues", "Multiple Values")) .OnValueCommitted(this, &SBlendSpaceGridWidget::OnInputBoxValueCommited, BoxIndex) .OnValueChanged(this, &SBlendSpaceGridWidget::OnInputBoxValueChanged, BoxIndex, true) .OnBeginSliderMovement(this, &SBlendSpaceGridWidget::OnInputSliderBegin, BoxIndex) .OnEndSliderMovement(this, &SBlendSpaceGridWidget::OnInputSliderEnd, BoxIndex) .LabelVAlign(VAlign_Center) .AllowSpin(true) .MinValue(this, &SBlendSpaceGridWidget::GetInputBoxMinValue, BoxIndex) .MaxValue(this, &SBlendSpaceGridWidget::GetInputBoxMaxValue, BoxIndex) .MinSliderValue(this, &SBlendSpaceGridWidget::GetInputBoxMinValue, BoxIndex) .MaxSliderValue(this, &SBlendSpaceGridWidget::GetInputBoxMaxValue, BoxIndex) .MinDesiredValueWidth(60.0f) .Label() [ SNew(STextBlock) .Visibility(bShowLabel ? EVisibility::Visible : EVisibility::Collapsed) .Text_Lambda([this, BoxIndex]() { return (BoxIndex == 0) ? ParameterXName : ParameterYName; }) ]
```

<a id="sym-1072082"></a>

## SBlendSpaceGridWidget::CreateGridEntryBox::__anonfe76272b0602

Source/Editor/Persona/Private/SAnimationBlendSpaceGridWidget.cpp, строка 503 · function

```
SBlendSpaceGridWidget::CreateGridEntryBox::__anonfe76272b0602()
```

Лямбда AST · строки 503–503

```
503 Захват лямбды — [this, BoxIndex]
503 Возвращает (BoxIndex == 0) ? ParameterXName : ParameterYName
```

<a id="sym-1072083"></a>

## SBlendSpaceGridWidget::OnPaint

Source/Editor/Persona/Private/SAnimationBlendSpaceGridWidget.cpp, строка 507 · function

```
int32 SBlendSpaceGridWidget::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

AST · строки 507–533

```
509 Вызывает SCompoundWidget::OnPaint(Args, AllottedGeometry, MyCullingRect, OutDrawElements, LayerId, InWidgetStyle, bParentEnabled && IsEnabled())
511 Вызывает PaintBackgroundAndGrid(AllottedGeometry, MyCullingRect, OutDrawElements, LayerId)
513 Ветка препроцессора — #if 0
516   Вызывает PaintGridSampleWeights(AllottedGeometry, MyCullingRect, OutDrawElements, LayerId)
519 Вызывает PaintTriangulation(AllottedGeometry, MyCullingRect, OutDrawElements, LayerId)
520 Вызывает PaintSampleKeys(AllottedGeometry, MyCullingRect, OutDrawElements, LayerId)
522 Если (bShowAxisLabels)
524   Вызывает PaintAxisText(AllottedGeometry, MyCullingRect, OutDrawElements, LayerId)
527 Если (bShowAnimationNames)
529   Вызывает PaintAnimationNames(AllottedGeometry, MyCullingRect, OutDrawElements, LayerId)
532 Возвращает LayerId
```

<a id="sym-1072084"></a>

## SBlendSpaceGridWidget::PaintBackgroundAndGrid

Source/Editor/Persona/Private/SAnimationBlendSpaceGridWidget.cpp, строка 535 · function

```
void SBlendSpaceGridWidget::PaintBackgroundAndGrid(const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 & DrawLayerId) const
```

AST · строки 535–590

```
537 Если (const UBlendSpace* BlendSpace = BlendSpaceBase.Get())
540   Объявляет — const FVector2D GridSize = CachedGridRectangle.GetSize();
541   Объявляет — const FVector2D GridOffset = CachedGridRectangle.GetTopLeft();
544   Вызывает FSlateDrawElement::MakeBox( OutDrawElements, DrawLayerId + 1, AllottedGeometry.ToPaintGeometry(GridSize, FSlateLayoutTransform(GridOffset)), BackgroundImage )
546   Объявляет — TArray<FVector2D> LinePoints;
549   Вызывает LinePoints.SetNumZeroed(2)
550   Объявляет — const FVector2D StartVectors[2] = { FVector2D(1.0f, 0.0f), FVector2D(0.0f, 1.0f) };
551   Объявляет — const FVector2D OffsetVectors[2] = { FVector2D(0.0f, GridSize.Y), FVector2D(GridSize.X, 0.0f) };
552   Цикл — for (uint32 ParameterIndex = 0; ParameterIndex < BlendParametersToDraw; ++ParameterIndex)
554     Объявляет — const FBlendParameter& BlendParameter = BlendSpace->GetBlendParameter(ParameterIndex);
555     Объявляет — const float Steps = static_cast<float>(GridSize[ParameterIndex] / ( BlendParameter.GridNum));
557     Цикл — for (int32 Index = 1; Index < BlendParameter.GridNum; ++Index)
560       Записывает в LinePoints[0] значение ((Index * Steps) * StartVectors[ParameterIndex]) + GridOffset
561       Записывает в LinePoints[1] значение LinePoints[0] + OffsetVectors[ParameterIndex]
563       Вызывает FSlateDrawElement::MakeLines( OutDrawElements, DrawLayerId + 2, AllottedGeometry.ToPaintGeometry(), LinePoints, ESlateDrawEffect::None, GridLinesColor, true)
568   Вызывает LinePoints.SetNumZeroed(5)
571   Записывает в LinePoints[0] значение GridOffset
573   Записывает в LinePoints[1] значение GridOffset
574   Обновляет LinePoints[1].X операцией += с GridSize.X
576   Записывает в LinePoints[2] значение GridOffset
577   Обновляет LinePoints[2].X операцией += с GridSize.X
578   Обновляет LinePoints[2].Y операцией += с GridSize.Y
580   Записывает в LinePoints[3] значение GridOffset
581   Обновляет LinePoints[3].Y операцией += с GridSize.Y
583   Записывает в LinePoints[4] значение GridOffset
585   Вызывает FSlateDrawElement::MakeLines( OutDrawElements, DrawLayerId + 3, AllottedGeometry.ToPaintGeometry(), LinePoints, ESlateDrawEffect::None, GridOutlineColor, true, 2.0f)
589 Обновляет DrawLayerId операцией += с 3
```

<a id="sym-1072085"></a>

## SBlendSpaceGridWidget::GetSampleLookupWeight

Source/Editor/Persona/Private/SAnimationBlendSpaceGridWidget.cpp, строка 593 · function

```
float SBlendSpaceGridWidget::GetSampleLookupWeight(int32 SampleIndex) const
```

AST · строки 593–615

```
595 Объявляет — const UBlendSpace* BlendSpace = BlendSpaceBase.Get();
596 Если (BlendSpace && BlendSpace->bInterpolateUsingGrid)
598   Объявляет — const TArray<FBlendSample>& Samples = BlendSpace->GetBlendSamples();
599   Объявляет — const FBlendSample& Sample = Samples[SampleIndex];
601   Объявляет — TArray<FBlendSampleData> SampleDataList;
602   Объявляет — int32 TempTriangulationIndex = -1;
603   Вызывает BlendSpace->GetSamplesFromBlendInput(Sample.SampleValue, SampleDataList, TempTriangulationIndex, true)
604   Объявляет — float LookedUpSampleWeight = 0.0f;
605   Перебор — for (const FBlendSampleData& LookedUpSample : SampleDataList)
607     Если (LookedUpSample.SampleDataIndex == SampleIndex)
609       Обновляет LookedUpSampleWeight операцией += с LookedUpSample.GetClampedWeight()
612   Возвращает FMath::Clamp(LookedUpSampleWeight, 0.0f, 1.0f)
614 Возвращает 1.0f
```

<a id="sym-1072086"></a>

## SBlendSpaceGridWidget::PaintSampleKeys

Source/Editor/Persona/Private/SAnimationBlendSpaceGridWidget.cpp, строка 619 · function

```
void SBlendSpaceGridWidget::PaintSampleKeys(const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 & DrawLayerId) const
```

AST · строки 619–736

```
625 Объявляет — const int32 FilteredPositionLayer = DrawLayerId + 1;
626 Объявляет — const int32 PreviewPositionLayer = DrawLayerId + 2;
627 Объявляет — const int32 SampleLayer = DrawLayerId + 3;
629 Если (const UBlendSpace* BlendSpace = BlendSpaceBase.Get())
632   Объявляет — const TArray<FBlendSample>& Samples = BlendSpace->GetBlendSamples();
633   Цикл — for (int32 SampleIndex = 0; SampleIndex < Samples.Num(); ++SampleIndex)
635     Объявляет — const FBlendSample& Sample = Samples[SampleIndex];
637     Объявляет — FLinearColor DrawColor = KeyColor.GetSpecifiedColor();
638     Если (DraggedSampleIndex == SampleIndex)
640       Записывает в DrawColor значение (DragState == EDragState::PreDrag) ? PreDragKeyColor.GetSpecifiedColor() : DragKeyColor.GetSpecifiedColor()
642     Иначе
642       Если (SelectedSampleIndex == SampleIndex)
644         Записывает в DrawColor значение SelectKeyColor.GetSpecifiedColor()
646       Иначе
646         Если (HighlightedSampleIndex == SampleIndex)
648           Записывает в DrawColor значение HighlightKeyColor.GetSpecifiedColor()
650         Иначе
650           Если (!Sample.bIsValid)
652             Записывает в DrawColor значение InvalidColor.GetSpecifiedColor()
655     Объявляет — const FVector2D GridPosition = SampleValueToScreenPosition(Sample.SampleValue) - (KeySize * 0.5f);
656     Вызывает FSlateDrawElement::MakeBox( OutDrawElements, SampleLayer, AllottedGeometry.ToPaintGeometry(KeySize, FSlateLayoutTransform(GridPosition)), KeyBrush, ESlateDrawEffect::None, DrawColor )
660     Объявляет — const float SampleLookupWeight = GetSampleLookupWeight(SampleIndex);
661     Если (SampleLookupWeight <= SampleLookupWeightThreshold)
663       Объявляет — const FVector2D CirclePosition = SampleValueToScreenPosition(Sample.SampleValue);
664       Объявляет — FLinearColor IsolatedColor = FLinearColor::Red;
665       Записывает в IsolatedColor.A значение SampleLookupWeightThreshold > 0.0f ? (SampleLookupWeightThreshold - SampleLookupWeight) / SampleLookupWeightThreshold : 1.0f
668       Обновляет IsolatedColor.A операцией *= с 0.4f
669       Вызывает PaintCircle(CirclePosition, 8.0f, 12, AllottedGeometry, IsolatedColor, IsolatedColor, LabelBrush, OutDrawElements, SampleLayer - 1)
676   Объявляет — const FVector2D GridPosition = SampleValueToScreenPosition(PreviewFilteredPosition) - (PreviewSize * .5f);
677   Вызывает FSlateDrawElement::MakeBox( OutDrawElements, FilteredPositionLayer, AllottedGeometry.ToPaintGeometry(PreviewSize, FSlateLayoutTransform(GridPosition)), PreviewBrush, ESlateDrawEffect::None, PreviewKeyColor.GetSpecifiedColor() * 0.7f)
684   Объявляет — const FVector2D GridPosition = SampleValueToScreenPosition(PreviewPosition) - (PreviewSize * .5f);
685   Вызывает FSlateDrawElement::MakeBox( OutDrawElements, PreviewPositionLayer, AllottedGeometry.ToPaintGeometry(PreviewSize, FSlateLayoutTransform(GridPosition)), PreviewBrush, ESlateDrawEffect::None, PreviewKeyColor.GetSpecifiedColor())
690   Если (DragState == EDragState::DragDrop || DragState == EDragState::InvalidDragDrop)
692     Объявляет — const FVector2D GridPoint = SnapScreenPositionToGrid( LocalMousePosition, FSlateApplication::Get().GetModifierKeys().IsShiftDown()) - (KeySize * .5f);
694     Вызывает FSlateDrawElement::MakeBox( OutDrawElements, SampleLayer, AllottedGeometry.ToPaintGeometry(KeySize, FSlateLayoutTransform(GridPoint)), KeyBrush, ESlateDrawEffect::None, (DragState == EDragState::DragDrop) ? DropKeyColor.GetSpecifiedColor() : InvalidColor.GetSpecifiedColor() )
700   Если (bSamplePreviewing && FSlateApplication::Get().GetModifierKeys().IsAltDown())
702     Перебор — for (const FBlendSampleData& PreviewedSample : PreviewedSamples)
704       Объявляет — float Weight = PreviewedSample.TotalWeight;
705       Объявляет — int32 SampleIndex = PreviewedSample.SampleDataIndex;
706       Объявляет — FVector2D Point = SampleValueToScreenPosition(Samples[SampleIndex].SampleValue);
708       Объявляет — float MaxWeightWidth = 48;
709       Объявляет — float WeightHeight = 6;
710       Объявляет — float Border = 1.0f;
712       Обновляет Point.Y операцией -= с KeySize.Y / 2 + WeightHeight * 1.25
713       Обновляет Point.X операцией -= с MaxWeightWidth * 0.5f
715       Объявляет — FGeometry FillGeometry = AllottedGeometry.MakeChild( FVector2D(MaxWeightWidth, WeightHeight), FSlateLayoutTransform(FVector2D(Point.X, Point.Y)) );
719       Объявляет — FGeometry BorderGeometry = AllottedGeometry.MakeChild( FVector2D(Weight * (MaxWeightWidth - 2 * Border), WeightHeight - 2 * Border), FSlateLayoutTransform(FVector2D(Point.X + Border, Point.Y + Border)) );
724       Вызывает FSlateDrawElement::MakeBox( OutDrawElements, DrawLayerId + 1, FillGeometry.ToPaintGeometry(), LabelBrush, ESlateDrawEffect::None, FLinearColor::Black)
728       Вызывает FSlateDrawElement::MakeBox( OutDrawElements, DrawLayerId + 2, BorderGeometry.ToPaintGeometry(), LabelBrush, ESlateDrawEffect::None, FLinearColor::Gray)
735 Обновляет DrawLayerId операцией += с 3
```

<a id="sym-1072087"></a>

## SBlendSpaceGridWidget::PaintAxisText

Source/Editor/Persona/Private/SAnimationBlendSpaceGridWidget.cpp, строка 739 · function

```
void SBlendSpaceGridWidget::PaintAxisText(const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 & DrawLayerId) const
```

AST · строки 739–839

```
745 Объявляет — const TSharedRef< FSlateFontMeasure > FontMeasure = FSlateApplication::Get().GetRenderer()->GetFontMeasureService();
746 Объявляет — const FVector2D GridCenter = CachedGridRectangle.GetCenter();
749 Объявляет — FString Text = ParameterXName.ToString();
750 Объявляет — FVector2D TextSize = FontMeasure->Measure(Text, FontInfo);
754 Объявляет — FVector2D ArrowSize = ArrowBrushes[(uint8)EArrowDirection::Left]->GetImageSize();
755 Объявляет — FVector2D TextPosition = FVector2D(GridCenter.X - (TextSize.X * .5f), CachedGridRectangle.Bottom + TextMargin + (ArrowSize.Y * .25f));
756 Объявляет — FVector2D ArrowPosition = FVector2D(TextPosition.X - ArrowSize.X - 10.f/* give padding*/, TextPosition.Y);
757 Вызывает FSlateDrawElement::MakeBox( OutDrawElements, DrawLayerId + 1, AllottedGeometry.ToPaintGeometry(ArrowSize, FSlateLayoutTransform(ArrowPosition)), ArrowBrushes[(uint8)EArrowDirection::Left], ESlateDrawEffect::None, FLinearColor::White)
762 Вызывает FSlateDrawElement::MakeText( OutDrawElements, DrawLayerId + 1, AllottedGeometry.MakeChild(FVector2D(1.0f, 1.0f), FSlateLayoutTransform(TextPosition)).ToPaintGeometry(), Text, FontInfo, ESlateDrawEffect::None, FLinearColor::White)
767 Записывает в ArrowSize значение ArrowBrushes[(uint8)EArrowDirection::Right]->GetImageSize()
768 Записывает в ArrowPosition значение FVector2D(TextPosition.X + TextSize.X + 10.f/* give padding*/, TextPosition.Y)
769 Вызывает FSlateDrawElement::MakeBox( OutDrawElements, DrawLayerId + 1, AllottedGeometry.ToPaintGeometry(ArrowSize, FSlateLayoutTransform(ArrowPosition)), ArrowBrushes[(uint8)EArrowDirection::Right], ESlateDrawEffect::None, FLinearColor::White)
773 Записывает в Text значение FString::SanitizeFloat(SampleValueMin.X)
774 Записывает в TextSize значение FontMeasure->Measure(Text, FontInfo)
777 Объявляет — FVector2D MinTextPosition(CachedGridRectangle.Left - (TextSize.X * .5f), CachedGridRectangle.Bottom + TextMargin + (TextSize.Y * .25f));
778 Вызывает FSlateDrawElement::MakeText( OutDrawElements, DrawLayerId + 1, AllottedGeometry.MakeChild(FVector2D(1.0f, 1.0f), FSlateLayoutTransform(MinTextPosition)).ToPaintGeometry(), Text, FontInfo, ESlateDrawEffect::None, FLinearColor::White)
782 Записывает в Text значение FString::SanitizeFloat(SampleValueMax.X)
783 Записывает в TextSize значение FontMeasure->Measure(Text, FontInfo)
786 Объявляет — FVector2D MaxTextPosition(CachedGridRectangle.Right - (TextSize.X * .5f), CachedGridRectangle.Bottom + TextMargin + (TextSize.Y * .25f));
787 Вызывает FSlateDrawElement::MakeText( OutDrawElements, DrawLayerId + 1, AllottedGeometry.MakeChild(FVector2D(1.0f, 1.0f), FSlateLayoutTransform(MaxTextPosition)).ToPaintGeometry(), Text, FontInfo, ESlateDrawEffect::None, FLinearColor::White)
792 Если (GridType == EGridType::TwoAxis)
795   Записывает в Text значение ParameterYName.ToString()
796   Записывает в TextSize значение FontMeasure->Measure(Text, FontInfo)
799   Записывает в ArrowSize значение ArrowBrushes[(uint8)EArrowDirection::Up]->GetImageSize()
800   Записывает в TextPosition значение FVector2D(((GridMargin.Left - TextSize.X) * 0.5f - (ArrowSize.X * .25f)) + GridRatioMargin.Left, GridCenter.Y - (TextSize.Y * .5f))
801   Записывает в ArrowPosition значение FVector2D(TextPosition.X + TextSize.X * 0.5f - ArrowSize.X * 0.5f, TextPosition.Y - ArrowSize.Y - 10.f/* give padding*/)
802   Вызывает FSlateDrawElement::MakeBox( OutDrawElements, DrawLayerId + 1, AllottedGeometry.ToPaintGeometry(ArrowSize, FSlateLayoutTransform(ArrowPosition)), ArrowBrushes[(uint8)EArrowDirection::Up], ESlateDrawEffect::None, FLinearColor::White)
807   Вызывает FSlateDrawElement::MakeText( OutDrawElements, DrawLayerId + 1, AllottedGeometry.MakeChild(FVector2D(1.0f, 1.0f), FSlateLayoutTransform(TextPosition)).ToPaintGeometry(), Text, FontInfo, ESlateDrawEffect::None, FLinearColor::White)
812   Записывает в ArrowSize значение ArrowBrushes[(uint8)EArrowDirection::Down]->GetImageSize()
813   Записывает в ArrowPosition значение FVector2D(TextPosition.X + TextSize.X * 0.5f - ArrowSize.X * 0.5f, TextPosition.Y + TextSize.Y + 10.f/* give padding*/)
814   Вызывает FSlateDrawElement::MakeBox( OutDrawElements, DrawLayerId + 1, AllottedGeometry.ToPaintGeometry(ArrowSize, FSlateLayoutTransform(ArrowPosition)), ArrowBrushes[(uint8)EArrowDirection::Down], ESlateDrawEffect::None, FLinearColor::White)
818   Записывает в Text значение FString::SanitizeFloat(SampleValueMin.Y)
819   Записывает в TextSize значение FontMeasure->Measure(Text, FontInfo)
822   Объявляет — FVector2D MinValuePosition(((GridMargin.Left - TextSize.X) * 0.5f - (TextSize.X * .25f)) + GridRatioMargin.Left, CachedGridRectangle.Bottom - (TextSize.Y * .5f));
823   Вызывает FSlateDrawElement::MakeText(OutDrawElements, DrawLayerId + 1, AllottedGeometry.MakeChild( FVector2D(1.0f, 1.0f), FSlateLayoutTransform(MinValuePosition) ).ToPaintGeometry(), Text, FontInfo, ESlateDrawEffect::None, FLinearColor::White)
829   Записывает в Text значение FString::SanitizeFloat(SampleValueMax.Y)
830   Записывает в TextSize значение FontMeasure->Measure(Text, FontInfo)
833   Вызывает FSlateDrawElement::MakeText(OutDrawElements, DrawLayerId + 1, AllottedGeometry.MakeChild( FVector2D(1.0f, 1.0f), FSlateLayoutTransform( FVector2D( ((GridMargin.Left - TextSize.X) * 0.5f - (TextSize.X * .25f) ) + GridRatioMargin.Left, CachedGridRectangle.Top - (TextSize.Y * .5f)) )).ToPaintGeometry(), Text, FontInfo, ESlateDrawEffect::None, FLinearColor::White)
838 Обновляет DrawLayerId операцией += с 1
```

<a id="sym-1072088"></a>

## SBlendSpaceGridWidget::PaintGridSampleWeights

Source/Editor/Persona/Private/SAnimationBlendSpaceGridWidget.cpp, строка 842 · function

```
void SBlendSpaceGridWidget::PaintGridSampleWeights(const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 & DrawLayerId) const
```

AST · строки 842–899

```
848 Объявляет — const UBlendSpace* BlendSpace = BlendSpaceBase.Get();
849 Если (!BlendSpace)
851   Завершает вызов без значения
853 Если (!BlendSpace->bInterpolateUsingGrid)
855   Завершает вызов без значения
858 Объявляет — const TSharedRef< FSlateFontMeasure > FontMeasure = FSlateApplication::Get().GetRenderer()->GetFontMeasureService();
860 Объявляет — const TArray<FEditorElement>& GridSamples = BlendSpace->GetGridSamples();
861 Объявляет — int32 NumGridSamples = GridSamples.Num();
862 Объявляет — const TArray<FBlendSample>& Samples = BlendSpace->GetBlendSamples();
863 Цикл — for (int32 GridSampleIndex = 0 ; GridSampleIndex != NumGridSamples ; ++GridSampleIndex)
865   Объявляет — const FEditorElement& EditorElement = GridSamples[GridSampleIndex];
867   Объявляет — int32 TextOffset = 0;
868   Цикл — for (int32 ElementIndex = 0 ; ElementIndex != 3 ; ++ElementIndex)
870     Объявляет — float SampleWeight = EditorElement.Weights[ElementIndex];
871     Объявляет — int32 SampleIndex = EditorElement.Indices[ElementIndex];
872     Если (SampleWeight <= 0 || SampleIndex < 0)
874       Переходит к следующей итерации — continue;
877     Объявляет — const FBlendSample& Sample = Samples[SampleIndex];
879     Объявляет — const FText Name = FText::Format(LOCTEXT("SampleNameFormatWeight", "{0} ({1}) {2}"), GetSampleName(Sample, SampleIndex), FText::AsNumber(SampleIndex), SampleWeight);
881     Объявляет — const FVector2D TextSize = FontMeasure->Measure(Name, FontInfo);
882     Объявляет — const FVector2D Padding = FVector2D(12.0f, 4.0f);
884     Объявляет — FVector GridSamplePosition = BlendSpace->GetGridPosition(GridSampleIndex);
888     Объявляет — FVector2D GridPosition = SampleValueToScreenPosition(GridSamplePosition);
889     Обновляет GridPosition операцией += с FVector2D(-TextSize.X / 2, -2 * KeySize.Y)
890     Обновляет GridPosition.Y операцией -= с TextSize.Y * TextOffset++
891     Обновляет GridPosition.X операцией -= с Padding.X / 2
892     Обновляет GridPosition.Y операцией += с Padding.Y / 2
894     Вызывает FSlateDrawElement::MakeText( OutDrawElements, DrawLayerId + 2, AllottedGeometry.MakeChild(FVector2f(1.0f, 1.0f), FSlateLayoutTransform(GridPosition + Padding / 2)).ToPaintGeometry(), Name, FontInfo, ESlateDrawEffect::None, FLinearColor::White)
```

<a id="sym-1072089"></a>

## SBlendSpaceGridWidget::PaintTriangulation

Source/Editor/Persona/Private/SAnimationBlendSpaceGridWidget.cpp, строка 903 · function

```
void SBlendSpaceGridWidget::PaintTriangulation(const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 & DrawLayerId) const
```

AST · строки 903–1061

```
909 Объявляет — const UBlendSpace* BlendSpace = BlendSpaceBase.Get();
910 Если (!BlendSpace)
912   Завершает вызов без значения
914 Если ((bReadOnly && BlendSpace->bInterpolateUsingGrid) || (!bReadOnly && !bShowTriangulation))
916   Завершает вызов без значения
919 Объявляет — TArray<FVector2D> PolygonPoints;
920 Объявляет — const TArray<FBlendSample>& Samples = BlendSpace->GetBlendSamples();
921 Если (!BlendSpace->bInterpolateUsingGrid)
924   Объявляет — const FBlendSpaceData& BlendSpaceData = BlendSpace->GetBlendSpaceData();
925   Перебор — for (const FBlendSpaceSegment& Segment : BlendSpaceData.Segments)
927     Объявляет — int32 SampleIndex = Segment.SampleIndices[0];
928     Объявляет — int32 SampleIndex1 = Segment.SampleIndices[1];
929     Объявляет — TArray<FVector2D> Points;
930     Вызывает Points.Add(SampleValueToScreenPosition(Samples[SampleIndex].SampleValue))
931     Вызывает Points.Add(SampleValueToScreenPosition(Samples[SampleIndex1].SampleValue))
932     Вызывает FSlateDrawElement::MakeLines( OutDrawElements, DrawLayerId + 1, AllottedGeometry.ToPaintGeometry(), Points, ESlateDrawEffect::None, TriangulationColor.GetSpecifiedColor(), true, 0.5f)
937   Объявляет — const float CriticalDot = FMath::Cos(FMath::DegreesToRadians(CriticalTriangulationAngle));
938   Перебор — for (const FBlendSpaceTriangle& Triangle : BlendSpaceData.Triangles)
940     Объявляет — FLinearColor TriangleFillColor = TriangulationCurrentColor.GetSpecifiedColor();
941     Объявляет — FLinearColor TriangleLineColor = TriangulationColor.GetSpecifiedColor();
942     Записывает в TriangleFillColor.A значение 0.03f
943     Объявляет — int32 TriangleLayer = DrawLayerId + 1;
945     Объявляет — FVector2D ScreenPositions[3] = { SampleValueToScreenPosition(Samples[Triangle.SampleIndices[0]].SampleValue), SampleValueToScreenPosition(Samples[Triangle.SampleIndices[1]].SampleValue), SampleValueToScreenPosition(Samples[Triangle.SampleIndices[2]].SampleValue), };
954     Объявляет — FVector2D NormalizedPositions[3] = { SampleValueToNormalizedPosition(Samples[Triangle.SampleIndices[0]].SampleValue), SampleValueToNormalizedPosition(Samples[Triangle.SampleIndices[1]].SampleValue), SampleValueToNormalizedPosition(Samples[Triangle.SampleIndices[2]].SampleValue), };
960     Цикл — for (int32 Index = 0; Index != 3; ++Index)
962       Объявляет — FVector2D A = NormalizedPositions[(Index + 2) % 3] - NormalizedPositions[(Index + 1) % 3];
963       Объявляет — FVector2D B = NormalizedPositions[Index] - NormalizedPositions[(Index + 1) % 3];
964       Объявляет — double Dot = A.GetSafeNormal() | B.GetSafeNormal();
965       Объявляет — double Area = 0.5f * FMath::Abs(B ^ A);
966       Если (Dot > CriticalDot || Area < CriticalTriangulationArea)
968         Записывает в TriangleFillColor значение FLinearColor::Red
969         Записывает в TriangleFillColor.A значение 0.5f
970         Записывает в TriangleLineColor значение FLinearColor::Red
971         Записывает в TriangleLayer значение DrawLayerId + 10
976     Объявляет — FVector2D MidPoint(0, 0);
977     Вызывает PolygonPoints.Empty(3)
978     Цикл — for (int32 Index0 = 0; Index0 != FBlendSpaceTriangle::NUM_VERTICES; ++Index0)
980       Объявляет — int32 Index1 = (Index0 + 1) % FBlendSpaceTriangle::NUM_VERTICES;
981       Объявляет — int32 Index2 = (Index0 + 2) % FBlendSpaceTriangle::NUM_VERTICES;
982       Объявляет — int32 SampleIndex0 = Triangle.SampleIndices[Index0];
983       Объявляет — int32 SampleIndex1 = Triangle.SampleIndices[Index1];
984       Объявляет — int32 SampleIndex2 = Triangle.SampleIndices[Index2];
986       Объявляет — TArray<FVector2D> Points = { ScreenPositions[Index0], ScreenPositions[Index1] };
987       Обновляет MidPoint операцией += с SampleValueToScreenPosition(Samples[SampleIndex0].SampleValue) / 3.0f
989       Вызывает FSlateDrawElement::MakeLines( OutDrawElements, TriangleLayer, AllottedGeometry.ToPaintGeometry(), Points, ESlateDrawEffect::None, TriangleLineColor, true, 0.5f)
992       Вызывает PolygonPoints.Push(ScreenPositions[Index0])
995     Вызывает PaintTriangle(PolygonPoints[0], PolygonPoints[1], PolygonPoints[2], AllottedGeometry, TriangleFillColor, LabelBrush, OutDrawElements, DrawLayerId)
998     Ветка препроцессора — #ifdef DEBUG_BLENDSPACE_TRIANGULATION
1000       Если (!bSamplePreviewing)
1002         Цикл — for (int32 Index0 = 0; Index0 != FBlendSpaceTriangle::NUM_VERTICES; ++Index0)
1004           Если (Triangle.EdgeInfo[Index0].NeighbourTriangleIndex < 0)
1006             Объявляет — int32 Index1 = (Index0 + 1) % FBlendSpaceTriangle::NUM_VERTICES;
1007             Объявляет — FVector2D MidEdge = ( ScreenPositions[Index0] + ScreenPositions[Index1]) * 0.5;
1008             Объявляет — float PullInAmount = 0.2;
1009             Вызывает FSlateDrawElement::MakeText( OutDrawElements, DrawLayerId + 1, AllottedGeometry.MakeChild( FMath::Lerp(ScreenPositions[Index0], MidEdge, PullInAmount), FVector2D(1.0f, 1.0f)).ToPaintGeometry(), FText::AsNumber(Triangle.EdgeInfo[Index0].AdjacentPerimeterTriangleIndices[0]), FontInfo, ESlateDrawEffect::None, FLinearColor::Red)
1015             Вызывает FSlateDrawElement::MakeText( OutDrawElements, DrawLayerId + 1, AllottedGeometry.MakeChild( FMath::Lerp(ScreenPositions[Index1], MidEdge, PullInAmount), FVector2D(1.0f, 1.0f)).ToPaintGeometry(), FText::AsNumber(Triangle.EdgeInfo[Index0].AdjacentPerimeterTriangleIndices[1]), FontInfo, ESlateDrawEffect::None, FLinearColor::Red)
1025     Ветка препроцессора — #ifdef DEBUG_BLENDSPACE_TRIANGULATION
1027       Объявляет — FText Text = FText::AsNumber(&Triangle - &BlendSpaceData.Triangles[0]);
1028       Вызывает FSlateDrawElement::MakeText( OutDrawElements, DrawLayerId + 1, AllottedGeometry.MakeChild( FVector2D(MidPoint.X, MidPoint.Y), FVector2D(1.0f, 1.0f)).ToPaintGeometry(), Text, FontInfo, ESlateDrawEffect::None, FLinearColor::Gray)
1037 Если (bSamplePreviewing && FSlateApplication::Get().GetModifierKeys().IsAltDown())
1039   Вызывает PolygonPoints.Empty(3)
1040   Перебор — for (const FBlendSampleData& PreviewedSample : PreviewedSamples)
1042     Объявляет — float Weight = PreviewedSample.TotalWeight;
1043     Если (Weight)
1045       Объявляет — int32 SampleIndex = PreviewedSample.SampleDataIndex;
1046       Объявляет — FVector2D Point = SampleValueToScreenPosition(Samples[SampleIndex].SampleValue);
1047       Вызывает PolygonPoints.Push(Point)
1050   Если (PolygonPoints.Num())
1052     Объявляет — FLinearColor FillColor = TriangulationCurrentColor.GetSpecifiedColor();
1053     Записывает в FillColor.A значение 0.2f
1054     Объявляет — FLinearColor OutlineColor = FillColor;
1055     Записывает в OutlineColor.A значение 0.5f
1056     Вызывает PaintPolygon(PolygonPoints, AllottedGeometry, FillColor, OutlineColor, LabelBrush, OutDrawElements, DrawLayerId)
1060 Обновляет DrawLayerId операцией += с 1
```

<a id="sym-1072090"></a>

## SBlendSpaceGridWidget::GetSampleName

Source/Editor/Persona/Private/SAnimationBlendSpaceGridWidget.cpp, строка 1063 · function

```
FText SBlendSpaceGridWidget::GetSampleName(const FBlendSample & InBlendSample,int32 InSampleIndex) const
```

AST · строки 1063–1078

```
1065 Если (OnGetBlendSpaceSampleName.IsBound())
1067   Возвращает FText::FromName(OnGetBlendSpaceSampleName.Execute(InSampleIndex))
1069 Иначе
1071   Если (InBlendSample.Animation != nullptr)
1073     Возвращает FText::FromString(InBlendSample.Animation->GetName())
1077 Возвращает LOCTEXT("NoAnimationSetTooltipText", "No Animation Set")
```

<a id="sym-1072091"></a>

## SBlendSpaceGridWidget::PaintAnimationNames

Source/Editor/Persona/Private/SAnimationBlendSpaceGridWidget.cpp, строка 1080 · function

```
void SBlendSpaceGridWidget::PaintAnimationNames(const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 & DrawLayerId) const
```

AST · строки 1080–1112

```
1082 Если (const UBlendSpace* BlendSpace = BlendSpaceBase.Get())
1084   Объявляет — const TSharedRef< FSlateFontMeasure > FontMeasure = FSlateApplication::Get().GetRenderer()->GetFontMeasureService();
1085   Объявляет — const TArray<FBlendSample>& Samples = BlendSpace->GetBlendSamples();
1086   Цикл — for (int32 SampleIndex = 0; SampleIndex < Samples.Num(); ++SampleIndex)
1088     Объявляет — const FBlendSample& Sample = Samples[SampleIndex];
1090     Объявляет — const FText Name = !Sample.bUseSingleFrameForBlending ? FText::Format(LOCTEXT("SampleNameFormat", "{0} ({1})"), GetSampleName(Sample, SampleIndex), FText::AsNumber(SampleIndex)) : FText::Format(LOCTEXT("FrameIndexSampleNameFormat", "{0} ({1}) (Frame {2})"), GetSampleName(Sample, SampleIndex), FText::AsNumber(SampleIndex), FText::AsNumber(Sample.FrameIndexToSample));
1094     Объявляет — const FVector2D TextSize = FontMeasure->Measure(Name, FontInfo);
1095     Объявляет — const FVector2D Padding = FVector2D(12.0f, 4.0f);
1097     Объявляет — FVector2D GridPosition = SampleValueToScreenPosition(Sample.SampleValue);
1098     Обновляет GridPosition операцией += с FVector2D(-TextSize.X / 2, KeySize.Y / 2)
1099     Обновляет GridPosition.X операцией -= с Padding.X / 2
1100     Обновляет GridPosition.Y операцией += с Padding.Y / 2
1102     Вызывает FSlateDrawElement::MakeBox( OutDrawElements, DrawLayerId + 1, AllottedGeometry.MakeChild(TextSize + Padding, FSlateLayoutTransform(GridPosition)).ToPaintGeometry(), LabelBrush, ESlateDrawEffect::None, FLinearColor::Black)
1105     Вызывает FSlateDrawElement::MakeText( OutDrawElements, DrawLayerId + 2, AllottedGeometry.MakeChild(FVector2D(1.0f, 1.0f), FSlateLayoutTransform(GridPosition + Padding/2)).ToPaintGeometry(), Name, FontInfo, ESlateDrawEffect::None, FLinearColor::White)
1111 Обновляет DrawLayerId операцией += с 2
```

<a id="sym-1072092"></a>

## SBlendSpaceGridWidget::OnDrop

Source/Editor/Persona/Private/SAnimationBlendSpaceGridWidget.cpp, строка 1114 · function

```
FReply SBlendSpaceGridWidget::OnDrop(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

AST · строки 1114–1162

```
1116 Если (!bReadOnly && BlendSpaceBase.IsSet())
1119   Если (DragState == EDragState::DragDrop || DragState == EDragState::InvalidDragDrop || DragState == EDragState::DragDropOverride)
1121     Если (DragState == EDragState::DragDrop)
1123       Объявляет — TSharedPtr<FAssetDragDropOp> DragDropOperation = DragDropEvent.GetOperationAs<FAssetDragDropOp>();
1124       Если (DragDropOperation.IsValid())
1126         Объявляет — const FVector SampleValue = ScreenPositionToSampleValueWithSnapping( LocalMousePosition, FSlateApplication::Get().GetModifierKeys().IsShiftDown());
1129         Объявляет — const TArray<FAssetData>& Assets = DragDropOperation->GetAssets();
1130         Цикл — for (int Index = 0 ; Index != Assets.Num() ; ++Index)
1132           Объявляет — const FAssetData& AssetData = Assets[Index];
1133           Объявляет — UObject* Asset = AssetData.GetAsset();
1134           Объявляет — UAnimSequence* Animation = (UAnimSequence*) Asset;
1135           Если (OnSampleAdded.IsBound())
1137             Вызывает OnSampleAdded.Execute(Animation, SampleValue, true)
1142     Иначе
1142       Если (DragState == EDragState::DragDropOverride)
1144         Объявляет — TSharedPtr<FAssetDragDropOp> DragDropOperation = DragDropEvent.GetOperationAs<FAssetDragDropOp>();
1145         Если (DragDropOperation.IsValid())
1147           Объявляет — UAnimSequence* Animation = FAssetData::GetFirstAsset<UAnimSequence>(DragDropOperation->GetAssets());
1148           Объявляет — int32 DroppedSampleIndex = GetClosestSamplePointIndexToMouse();
1149           Вызывает OnSampleReplaced.ExecuteIfBound(DroppedSampleIndex, Animation)
1153     Записывает в DragState значение EDragState::None
1156   Записывает в DragDropAnimationSequence значение nullptr
1157   Записывает в DragDropAnimationName значение FText::GetEmpty()
1158   Записывает в HoveredAnimationName значение FText::GetEmpty()
1161 Возвращает FReply::Unhandled()
```

<a id="sym-1072093"></a>

## SBlendSpaceGridWidget::OnDragEnter

Source/Editor/Persona/Private/SAnimationBlendSpaceGridWidget.cpp, строка 1164 · function

```
void SBlendSpaceGridWidget::OnDragEnter(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

AST · строки 1164–1173

```
1166 Если (!bReadOnly && BlendSpaceBase.IsSet())
1168   Если (DragDropEvent.GetOperationAs<FAssetDragDropOp>().IsValid())
1170     Записывает в DragState значение IsValidDragDropOperation(DragDropEvent, InvalidDragDropText) ? EDragState::DragDrop : EDragState::InvalidDragDrop
```

<a id="sym-1072094"></a>

## SBlendSpaceGridWidget::OnDragOver

Source/Editor/Persona/Private/SAnimationBlendSpaceGridWidget.cpp, строка 1175 · function

```
FReply SBlendSpaceGridWidget::OnDragOver(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

AST · строки 1175–1194

```
1177 Если (!bReadOnly && BlendSpaceBase.IsSet())
1179   Если (DragState == EDragState::DragDrop || DragState == EDragState::InvalidDragDrop || DragState == EDragState::DragDropOverride)
1181     Записывает в LocalMousePosition значение MyGeometry.AbsoluteToLocal(DragDropEvent.GetScreenSpacePosition())
1184     Объявляет — TSharedPtr<FAssetDragDropOp> DragDropOperation = DragDropEvent.GetOperationAs<FAssetDragDropOp>();
1185     Если (DragDropOperation.IsValid())
1187       Вызывает DragDropOperation->SetToolTip(GetToolTipSampleValue(), DragDropOperation->GetIcon())
1190     Возвращает FReply::Handled()
1193 Возвращает FReply::Unhandled()
```

<a id="sym-1072095"></a>

## SBlendSpaceGridWidget::OnDragLeave

Source/Editor/Persona/Private/SAnimationBlendSpaceGridWidget.cpp, строка 1196 · function

```
void SBlendSpaceGridWidget::OnDragLeave(const FDragDropEvent & DragDropEvent)
```

AST · строки 1196–1208

```
1198 Если (!bReadOnly && BlendSpaceBase.IsSet())
1200   Если (DragState == EDragState::DragDrop || DragState == EDragState::InvalidDragDrop || DragState == EDragState::DragDropOverride)
1202     Записывает в DragState значение EDragState::None
1203     Записывает в DragDropAnimationSequence значение nullptr
1204     Записывает в DragDropAnimationName значение FText::GetEmpty()
1205     Записывает в HoveredAnimationName значение FText::GetEmpty()
```

<a id="sym-1072096"></a>

## SBlendSpaceGridWidget::OnMouseButtonUp

Source/Editor/Persona/Private/SAnimationBlendSpaceGridWidget.cpp, строка 1210 · function

```
FReply SBlendSpaceGridWidget::OnMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 1210–1240

```
1212 Если (!bReadOnly && BlendSpaceBase.IsSet())
1214   Если (this->HasMouseCapture())
1216     Если (DragState == EDragState::None || DragState == EDragState::PreDrag)
1218       Вызывает ProcessClick(MyGeometry, MouseEvent)
1220     Иначе
1220       Если (DragState == EDragState::DragSample)
1223         Вызывает ResetToolTip()
1224         Вызывает OnSampleMoved.ExecuteIfBound(DraggedSampleIndex, LastDragPosition, false)
1228     Записывает в DragState значение EDragState::None
1229     Записывает в DraggedSampleIndex значение INDEX_NONE
1231     Возвращает FReply::Handled().ReleaseMouseCapture()
1233   Иначе
1235     Возвращает ProcessClick(MyGeometry, MouseEvent)
1239 Возвращает FReply::Unhandled()
```

<a id="sym-1072097"></a>

## SBlendSpaceGridWidget::OnMouseButtonDown

Source/Editor/Persona/Private/SAnimationBlendSpaceGridWidget.cpp, строка 1242 · function

```
FReply SBlendSpaceGridWidget::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 1242–1266

```
1244 Если (!bReadOnly && BlendSpaceBase.IsSet())
1246   Если (MouseEvent.GetEffectingButton() == EKeys::LeftMouseButton)
1249     Если (HighlightedSampleIndex != INDEX_NONE)
1251       Записывает в DraggedSampleIndex значение SelectedSampleIndex = HighlightedSampleIndex
1252       Записывает в HighlightedSampleIndex значение INDEX_NONE
1253       Вызывает ResetToolTip()
1254       Записывает в DragState значение EDragState::PreDrag
1255       Записывает в MouseDownPosition значение LocalMousePosition
1258       Возвращает FReply::Handled().CaptureMouse(SharedThis(this))
1262   Возвращает FReply::Handled()
1265 Возвращает FReply::Unhandled()
```

<a id="sym-1072098"></a>

## SBlendSpaceGridWidget::OnMouseButtonDoubleClick

Source/Editor/Persona/Private/SAnimationBlendSpaceGridWidget.cpp, строка 1268 · function

```
FReply SBlendSpaceGridWidget::OnMouseButtonDoubleClick(const FGeometry & InMyGeometry,const FPointerEvent & InMouseEvent)
```

AST · строки 1268–1287

```
1270 Если (!bReadOnly && BlendSpaceBase.IsSet())
1272   Если (InMouseEvent.GetEffectingButton() == EKeys::LeftMouseButton)
1274     Если (SelectedSampleIndex != INDEX_NONE)
1276       Вызывает OnSampleDoubleClicked.ExecuteIfBound(SelectedSampleIndex)
1278     Иначе
1280       Вызывает OnCanvasDoubleClicked.ExecuteIfBound()
1282     Возвращает FReply::Handled()
1286 Возвращает FReply::Unhandled()
```

<a id="sym-1072099"></a>

## SBlendSpaceGridWidget::OnMouseMove

Source/Editor/Persona/Private/SAnimationBlendSpaceGridWidget.cpp, строка 1289 · function

```
FReply SBlendSpaceGridWidget::OnMouseMove(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 1289–1360

```
1291 Если (!bReadOnly && BlendSpaceBase.IsSet())
1293   Вызывает EnableStatusBarMessage(true)
1297 Записывает в LocalMousePosition значение MyGeometry.AbsoluteToLocal(MouseEvent.GetScreenSpacePosition())
1298 Записывает в LastMousePosition значение MouseEvent.GetScreenSpacePosition()
1300 Если (!bReadOnly)
1302   Если (this->HasMouseCapture())
1304     Если (DragState == EDragState::None)
1306       Если (HighlightedSampleIndex != INDEX_NONE)
1308         Записывает в DragState значение EDragState::DragSample
1309         Записывает в DraggedSampleIndex значение HighlightedSampleIndex
1310         Записывает в HighlightedSampleIndex значение INDEX_NONE
1311         Возвращает FReply::Handled()
1314     Иначе
1314       Если (DragState == EDragState::PreDrag)
1317         Если ((LocalMousePosition - MouseDownPosition).SizeSquared() > DragThreshold)
1319           Записывает в DragState значение EDragState::DragSample
1320           Записывает в HighlightedSampleIndex значение INDEX_NONE
1321           Вызывает ShowToolTip()
1322           Возвращает FReply::Handled()
1326   Иначе
1326     Если (IsHovered() && bMouseIsOverGeometry)
1328       Если (MouseEvent.IsControlDown())
1330         Вызывает StartPreviewing()
1331         Записывает в DragState значение EDragState::Preview
1333         Вызывает ShowToolTip()
1336         Записывает в bAdvancedPreview значение MouseEvent.IsAltDown()
1337         Возвращает FReply::Handled()
1339       Иначе
1339         Если (TargetPosition.IsSet())
1341           Вызывает StartPreviewing()
1342           Записывает в DragState значение EDragState::None
1343           Вызывает ShowToolTip()
1346           Записывает в bAdvancedPreview значение MouseEvent.IsAltDown()
1347           Возвращает FReply::Handled()
1349         Иначе
1349           Если (bSamplePreviewing)
1351             Вызывает StopPreviewing()
1352             Записывает в DragState значение EDragState::None
1353             Вызывает ResetToolTip()
1354             Возвращает FReply::Handled()
1359 Возвращает FReply::Unhandled()
```

<a id="sym-1072100"></a>

## SBlendSpaceGridWidget::ProcessClick

Source/Editor/Persona/Private/SAnimationBlendSpaceGridWidget.cpp, строка 1362 · function

```
FReply SBlendSpaceGridWidget::ProcessClick(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 1362–1433

```
1364 Если (!bReadOnly && BlendSpaceBase.IsSet())
1366   Если (MouseEvent.GetEffectingButton() == EKeys::LeftMouseButton)
1368     Записывает в SelectedSampleIndex значение INDEX_NONE
1370     Если (HighlightedSampleIndex == INDEX_NONE)
1373       Записывает в SelectedSampleIndex значение GetClosestSamplePointIndexToMouse()
1375     Иначе
1378       Записывает в SelectedSampleIndex значение HighlightedSampleIndex
1379       Записывает в HighlightedSampleIndex значение INDEX_NONE
1382   Иначе
1382     Если (MouseEvent.GetEffectingButton() == EKeys::RightMouseButton)
1384       Объявляет — auto PushMenu = [this, &MouseEvent](TSharedPtr<SWidget> InMenuContent) { if (InMenuContent.IsValid()) { const FWidgetPath WidgetPath = MouseEvent.GetEventPath() != nullptr ? *MouseEvent.GetEventPath() : FWidgetPath(); const FVector2D MousePosition = MouseEvent.GetScreenSpacePosition(); // This is of a fixed size atm since MenuContent->GetDesiredSize() will not take the detail // customization into account and return an incorrect (small) size const FVector2D ExpectedSize(300, 300); const FVector2D MenuPosition = FSlateApplication::Get().CalculatePopupWindowPosition( FSlateRect(static_cast<float>(MousePosition.X), static_cast<float>(MousePosition.Y), static_cast<float>(MousePosition.X), static_cast<float>(MousePosition.Y)), ExpectedSize, false); FSlateApplication::Get().PushMenu( AsShared(), WidgetPath, InMenuContent.ToSharedRef(), MenuPosition, FPopupTransitionEffect(FPopupTransitionEffect::ContextMenu) ); } };
1407       Если (HighlightedSampleIndex != INDEX_NONE)
1409         Записывает в SelectedSampleIndex значение HighlightedSampleIndex
1412         Объявляет — TSharedPtr<SWidget> MenuContent = CreateBlendSampleContextMenu();
1415         Записывает в HighlightedSampleIndex значение INDEX_NONE
1417         Вызывает PushMenu(MenuContent)
1419         Возвращает FReply::Handled().SetUserFocus(MenuContent.ToSharedRef(), EFocusCause::SetDirectly).ReleaseMouseCapture()
1421       Иначе
1423         Объявляет — TSharedPtr<SWidget> MenuContent = CreateNewBlendSampleContextMenu(MyGeometry.AbsoluteToLocal(MouseEvent.GetScreenSpacePosition()));
1425         Вызывает PushMenu(MenuContent)
1427         Возвращает FReply::Handled().SetUserFocus(MenuContent.ToSharedRef(), EFocusCause::SetDirectly).ReleaseMouseCapture()
1432 Возвращает FReply::Unhandled()
```

<a id="sym-1072101"></a>

## SBlendSpaceGridWidget::ProcessClick::__anonfe76272b0702

Source/Editor/Persona/Private/SAnimationBlendSpaceGridWidget.cpp, строка 1385 · function

```
SBlendSpaceGridWidget::ProcessClick::__anonfe76272b0702(TSharedPtr<SWidget> InMenuContent)
```

Лямбда AST · строки 1385–1404

```
1384 Захват лямбды — [this, &MouseEvent]
1386 Если (InMenuContent.IsValid())
1388   Объявляет — const FWidgetPath WidgetPath = MouseEvent.GetEventPath() != nullptr ? *MouseEvent.GetEventPath() : FWidgetPath();
1389   Объявляет — const FVector2D MousePosition = MouseEvent.GetScreenSpacePosition();
1392   Объявляет — const FVector2D ExpectedSize(300, 300);
1393   Объявляет — const FVector2D MenuPosition = FSlateApplication::Get().CalculatePopupWindowPosition( FSlateRect(static_cast<float>(MousePosition.X), static_cast<float>(MousePosition.Y), static_cast<float>(MousePosition.X), static_cast<float>(MousePosition.Y)), ExpectedSize, false);
1396   Вызывает FSlateApplication::Get().PushMenu( AsShared(), WidgetPath, InMenuContent.ToSharedRef(), MenuPosition, FPopupTransitionEffect(FPopupTransitionEffect::ContextMenu) )
```

<a id="sym-1072102"></a>

## SBlendSpaceGridWidget::OnKeyDown

Source/Editor/Persona/Private/SAnimationBlendSpaceGridWidget.cpp, строка 1435 · function

```
FReply SBlendSpaceGridWidget::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

AST · строки 1435–1477

```
1437 Если (!bReadOnly && BlendSpaceBase.IsSet())
1439   Если (UICommandList->ProcessCommandBindings(InKeyEvent))
1441     Возвращает FReply::Handled()
1445   Если (IsHovered() && bMouseIsOverGeometry)
1447     Если ((InKeyEvent.GetKey() == EKeys::LeftControl) || (InKeyEvent.GetKey() == EKeys::RightControl))
1449       Вызывает StartPreviewing()
1450       Записывает в DragState значение EDragState::Preview
1452       Вызывает ShowToolTip()
1453       Возвращает FReply::Handled()
1457     Если ((InKeyEvent.GetKey() == EKeys::LeftAlt) || (InKeyEvent.GetKey() == EKeys::RightAlt))
1459       Записывает в bAdvancedPreview значение true
1460       Возвращает FReply::Handled()
1463     Если (InKeyEvent.GetKey() == EKeys::PageUp)
1465       Вызывает OnNavigateUp.ExecuteIfBound()
1466       Возвращает FReply::Handled()
1468     Иначе
1468       Если (InKeyEvent.GetKey() == EKeys::PageDown)
1470         Вызывает OnNavigateDown.ExecuteIfBound()
1471         Возвращает FReply::Handled()
1476 Возвращает FReply::Unhandled()
```

<a id="sym-1072103"></a>

## SBlendSpaceGridWidget::OnKeyUp

Source/Editor/Persona/Private/SAnimationBlendSpaceGridWidget.cpp, строка 1479 · function

```
FReply SBlendSpaceGridWidget::OnKeyUp(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

AST · строки 1479–1506

```
1481 Если (!bReadOnly && BlendSpaceBase.IsSet())
1484   Если ((InKeyEvent.GetKey() == EKeys::LeftControl) || (InKeyEvent.GetKey() == EKeys::RightControl))
1486     Вызывает StopPreviewing()
1487     Записывает в DragState значение EDragState::None
1488     Вызывает ResetToolTip()
1489     Возвращает FReply::Handled()
1492   Если ((InKeyEvent.GetKey() == EKeys::LeftAlt) || (InKeyEvent.GetKey() == EKeys::RightAlt))
1494     Записывает в bAdvancedPreview значение false
1495     Возвращает FReply::Handled()
1499   Если ( InKeyEvent.GetKey() == EKeys::Escape)
1501     Записывает в SelectedSampleIndex значение INDEX_NONE
1505 Возвращает FReply::Unhandled()
```

<a id="sym-1072104"></a>

## SBlendSpaceGridWidget::MakeViewContextMenuEntries

Source/Editor/Persona/Private/SAnimationBlendSpaceGridWidget.cpp, строка 1508 · function

```
void SBlendSpaceGridWidget::MakeViewContextMenuEntries(FMenuBuilder & InMenuBuilder)
```

AST · строки 1508–1570

```
1510 Вызывает InMenuBuilder.BeginSection("ViewOptions", LOCTEXT("ViewOptionsMenuHeader", "View Options"))
1512 Если (GetTriangulationButtonVisibility() == EVisibility::Visible)
1514   Объявляет — TAttribute<FText> ShowTriangulation = TAttribute<FText>::Create( [this]() { return (BlendSpaceBase.Get() && BlendSpaceBase.Get()->bInterpolateUsingGrid) ? LOCTEXT("ShowGridToSampleConnections", "Show Grid/Sample Connections") : LOCTEXT("ShowTriangulation", "Show Triangulation"); });
1521   Объявляет — TAttribute<FText> ShowTriangulationToolTip = TAttribute<FText>::Create( [this]() { return (BlendSpaceBase.Get() && BlendSpaceBase.Get()->bInterpolateUsingGrid) ? LOCTEXT("ShowGridToSampleConnectionsToolTip", "Show which samples each grid point is associated with") : LOCTEXT("ShowTriangulationToolTip", "Show the Delaunay triangulation for all blend space samples"); });
1529   Вызывает InMenuBuilder.AddMenuEntry( ShowTriangulation, ShowTriangulationToolTip, FSlateIcon(FAppStyle::GetAppStyleSetName(), "BlendSpaceEditor.ToggleTriangulation"), FUIAction( FExecuteAction::CreateLambda([this](){ bShowTriangulation = !bShowTriangulation; }), FCanExecuteAction(), FGetActionCheckState::CreateLambda([this](){ return bShowTriangulation ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; }) ), NAME_None, EUserInterfaceActionType::ToggleButton )
1543 Вызывает InMenuBuilder.AddMenuEntry( LOCTEXT("ShowAnimationNames", "Show Sample Names"), LOCTEXT("ShowAnimationNamesToolTip", "Show the names of each of the samples"), FSlateIcon(FAppStyle::GetAppStyleSetName(), "BlendSpaceEditor.ToggleLabels"), FUIAction( FExecuteAction::CreateLambda([this](){ bShowAnimationNames = !bShowAnimationNames; }), FCanExecuteAction(), FGetActionCheckState::CreateLambda([this](){ return bShowAnimationNames ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; }) ), NAME_None, EUserInterfaceActionType::ToggleButton )
1556 Вызывает InMenuBuilder.AddMenuEntry( LOCTEXT("StretchFittingText", "Stretch Grid to Fit"), LOCTEXT("StretchFittingTextToolTip", "Whether to stretch the grid to fit or to fit the grid to the largest axis"), FSlateIcon(FAppStyle::GetAppStyleSetName(), "BlendSpaceEditor.ZoomToFit"), FUIAction( FExecuteAction::CreateLambda([this](){ ToggleFittingType(); }), FCanExecuteAction(), FGetActionCheckState::CreateLambda([this](){ return bStretchToFit ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; }) ), NAME_None, EUserInterfaceActionType::ToggleButton )
1569 Вызывает InMenuBuilder.EndSection()
```

<a id="sym-1072105"></a>

## SBlendSpaceGridWidget::MakeViewContextMenuEntries::__anonfe76272b0802

Source/Editor/Persona/Private/SAnimationBlendSpaceGridWidget.cpp, строка 1516 · function

```
SBlendSpaceGridWidget::MakeViewContextMenuEntries::__anonfe76272b0802()
```

Лямбда AST · строки 1516–1520

```
1515 Захват лямбды — [this]
1517 Возвращает (BlendSpaceBase.Get() && BlendSpaceBase.Get()->bInterpolateUsingGrid) ? LOCTEXT("ShowGridToSampleConnections", "Show Grid/Sample Connections") : LOCTEXT("ShowTriangulation", "Show Triangulation")
```

<a id="sym-1072106"></a>

## SBlendSpaceGridWidget::MakeViewContextMenuEntries::__anonfe76272b0902

Source/Editor/Persona/Private/SAnimationBlendSpaceGridWidget.cpp, строка 1523 · function

```
SBlendSpaceGridWidget::MakeViewContextMenuEntries::__anonfe76272b0902()
```

Лямбда AST · строки 1523–1527

```
1522 Захват лямбды — [this]
1524 Возвращает (BlendSpaceBase.Get() && BlendSpaceBase.Get()->bInterpolateUsingGrid) ? LOCTEXT("ShowGridToSampleConnectionsToolTip", "Show which samples each grid point is associated with") : LOCTEXT("ShowTriangulationToolTip", "Show the Delaunay triangulation for all blend space samples")
```

<a id="sym-1072107"></a>

## SBlendSpaceGridWidget::MakeViewContextMenuEntries::__anonfe76272b0a02

Source/Editor/Persona/Private/SAnimationBlendSpaceGridWidget.cpp, строка 1534 · function

```
SBlendSpaceGridWidget::MakeViewContextMenuEntries::__anonfe76272b0a02()
```

Лямбда AST · строки 1534–1534

```
1534 Захват лямбды — [this]
1534 Записывает в bShowTriangulation значение !bShowTriangulation
```

<a id="sym-1072108"></a>

## SBlendSpaceGridWidget::MakeViewContextMenuEntries::__anonfe76272b0b02

Source/Editor/Persona/Private/SAnimationBlendSpaceGridWidget.cpp, строка 1536 · function

```
SBlendSpaceGridWidget::MakeViewContextMenuEntries::__anonfe76272b0b02()
```

Лямбда AST · строки 1536–1536

```
1536 Захват лямбды — [this]
1536 Возвращает bShowTriangulation ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-1072109"></a>

## SBlendSpaceGridWidget::MakeViewContextMenuEntries::__anonfe76272b0c02

Source/Editor/Persona/Private/SAnimationBlendSpaceGridWidget.cpp, строка 1548 · function

```
SBlendSpaceGridWidget::MakeViewContextMenuEntries::__anonfe76272b0c02()
```

Лямбда AST · строки 1548–1548

```
1548 Захват лямбды — [this]
1548 Записывает в bShowAnimationNames значение !bShowAnimationNames
```

<a id="sym-1072110"></a>

## SBlendSpaceGridWidget::MakeViewContextMenuEntries::__anonfe76272b0d02

Source/Editor/Persona/Private/SAnimationBlendSpaceGridWidget.cpp, строка 1550 · function

```
SBlendSpaceGridWidget::MakeViewContextMenuEntries::__anonfe76272b0d02()
```

Лямбда AST · строки 1550–1550

```
1550 Захват лямбды — [this]
1550 Возвращает bShowAnimationNames ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-1072111"></a>

## SBlendSpaceGridWidget::MakeViewContextMenuEntries::__anonfe76272b0e02

Source/Editor/Persona/Private/SAnimationBlendSpaceGridWidget.cpp, строка 1561 · function

```
SBlendSpaceGridWidget::MakeViewContextMenuEntries::__anonfe76272b0e02()
```

Лямбда AST · строки 1561–1561

```
1561 Захват лямбды — [this]
1561 Вызывает ToggleFittingType()
```

<a id="sym-1072112"></a>

## SBlendSpaceGridWidget::MakeViewContextMenuEntries::__anonfe76272b0f02

Source/Editor/Persona/Private/SAnimationBlendSpaceGridWidget.cpp, строка 1563 · function

```
SBlendSpaceGridWidget::MakeViewContextMenuEntries::__anonfe76272b0f02()
```

Лямбда AST · строки 1563–1563

```
1563 Захват лямбды — [this]
1563 Возвращает bStretchToFit ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-1072113"></a>

## SBlendSpaceGridWidget::CreateBlendSampleContextMenu

Source/Editor/Persona/Private/SAnimationBlendSpaceGridWidget.cpp, строка 1572 · function

```
TSharedPtr<SWidget> SBlendSpaceGridWidget::CreateBlendSampleContextMenu()
```

AST · строки 1572–1627

```
1574 Объявляет — const bool bShouldCloseWindowAfterMenuSelection = true;
1575 Объявляет — FMenuBuilder MenuBuilder(bShouldCloseWindowAfterMenuSelection, UICommandList);
1577 Объявляет — TSharedPtr<IStructureDetailsView> StructureDetailsView;
1579 Объявляет — FDetailsViewArgs DetailsViewArgs;
1581 Записывает в DetailsViewArgs.bAllowSearch значение false
1582 Записывает в DetailsViewArgs.bHideSelectionTip значение true
1583 Записывает в DetailsViewArgs.bLockable значение false
1584 Записывает в DetailsViewArgs.bSearchInitialKeyFocus значение true
1585 Записывает в DetailsViewArgs.bUpdatesFromSelection значение false
1586 Записывает в DetailsViewArgs.NotifyHook значение NotifyHook
1587 Записывает в DetailsViewArgs.bShowOptions значение true
1588 Записывает в DetailsViewArgs.bShowModifiedPropertiesOption значение false
1591 Объявляет — FStructureDetailsViewArgs StructureViewArgs;
1593 Записывает в StructureViewArgs.bShowObjects значение true
1594 Записывает в StructureViewArgs.bShowAssets значение true
1595 Записывает в StructureViewArgs.bShowClasses значение true
1596 Записывает в StructureViewArgs.bShowInterfaces значение true
1599 Записывает в StructureDetailsView значение FModuleManager::GetModuleChecked<FPropertyEditorModule>("PropertyEditor") .CreateStructureDetailView(DetailsViewArgs, StructureViewArgs, nullptr, LOCTEXT("SampleData", "Blend Sample"))
1602 Если (const UBlendSpace* BlendSpace = BlendSpaceBase.Get())
1604   Объявляет — const FBlendSample& Sample = BlendSpace->GetBlendSample(HighlightedSampleIndex);
1605   Вызывает StructureDetailsView->GetDetailsView()->SetGenericLayoutDetailsDelegate( FOnGetDetailCustomizationInstance::CreateStatic( &FBlendSampleDetails::MakeInstance, BlendSpace, this, HighlightedSampleIndex))
1609   Объявляет — FStructOnScope* Struct = new FStructOnScope(FBlendSample::StaticStruct(), (uint8*)&Sample);
1610   Вызывает Struct->SetPackage(BlendSpace->GetOutermost())
1611   Вызывает StructureDetailsView->SetStructureData(MakeShareable(Struct))
1615 Вызывает MenuBuilder.BeginSection("Sample", LOCTEXT("SampleMenuHeader", "Sample"))
1617 Вызывает MenuBuilder.AddMenuEntry(FGenericCommands::Get().Cut)
1618 Вызывает MenuBuilder.AddMenuEntry(FGenericCommands::Get().Copy)
1619 Вызывает MenuBuilder.AddMenuEntry(FGenericCommands::Get().Delete)
1620 Вызывает MenuBuilder.AddWidget(StructureDetailsView->GetWidget().ToSharedRef(), FText::GetEmpty(), true)
1622 Вызывает MenuBuilder.EndSection()
1624 Вызывает MakeViewContextMenuEntries(MenuBuilder)
1626 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-1072114"></a>

## SBlendSpaceGridWidget::CreateNewBlendSampleContextMenu

Source/Editor/Persona/Private/SAnimationBlendSpaceGridWidget.cpp, строка 1629 · function

```
TSharedPtr<SWidget> SBlendSpaceGridWidget::CreateNewBlendSampleContextMenu(const FVector2D & InMousePosition)
```

AST · строки 1629–1679

```
1631 Объявляет — const bool bShouldCloseWindowAfterMenuSelection = true;
1632 Объявляет — FMenuBuilder MenuBuilder(bShouldCloseWindowAfterMenuSelection, UICommandList);
1634 Объявляет — FVector NewSampleValue;
1635 Если (FSlateApplication::Get().GetModifierKeys().IsShiftDown())
1637   Записывает в NewSampleValue значение ScreenPositionToSampleValue(SnapScreenPositionToGrid(InMousePosition, FSlateApplication::Get().GetModifierKeys().IsShiftDown()), false)
1639 Иначе
1641   Объявляет — const FVector2D GridPosition(FMath::Clamp(InMousePosition.X, CachedGridRectangle.Left, CachedGridRectangle.Right), FMath::Clamp(InMousePosition.Y, CachedGridRectangle.Top, CachedGridRectangle.Bottom));
1643   Записывает в NewSampleValue значение ScreenPositionToSampleValue(GridPosition, false)
1646 Если (const UBlendSpace* BlendSpace = BlendSpaceBase.Get())
1648   Вызывает MenuBuilder.BeginSection("Sample", LOCTEXT("SampleMenuHeader", "Sample"))
1650   Вызывает MenuBuilder.AddMenuEntry(FGenericCommands::Get().Paste)
1651   Вызывает MenuBuilder.AddMenuEntry(FGenericCommands::Get().Delete)
1653   Если (!BlendSpace->IsAsset())
1656     Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("AddNewSample", "Add New Sample"), LOCTEXT("AddNewSampleTooltip", "Add a new sample to the blendspace at this location"), FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.Plus"), FUIAction( FExecuteAction::CreateLambda( [this, NewSampleValue]() { if (OnSampleAdded.IsBound()) { OnSampleAdded.Execute(nullptr, NewSampleValue, false); } }) ) )
1673   Вызывает MenuBuilder.EndSection()
1676 Вызывает MakeViewContextMenuEntries(MenuBuilder)
1678 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-1072115"></a>

## SBlendSpaceGridWidget::CreateNewBlendSampleContextMenu::__anonfe76272b1002

Source/Editor/Persona/Private/SAnimationBlendSpaceGridWidget.cpp, строка 1663 · function

```
SBlendSpaceGridWidget::CreateNewBlendSampleContextMenu::__anonfe76272b1002()
```

Лямбда AST · строки 1663–1668

```
1662 Захват лямбды — [this, NewSampleValue]
1664 Если (OnSampleAdded.IsBound())
1666   Вызывает OnSampleAdded.Execute(nullptr, NewSampleValue, false)
```

<a id="sym-1072116"></a>

## SBlendSpaceGridWidget::ToggleTriangulationVisibility

Source/Editor/Persona/Private/SAnimationBlendSpaceGridWidget.cpp, строка 1681 · function

```
FReply SBlendSpaceGridWidget::ToggleTriangulationVisibility()
```

AST · строки 1681–1685

```
1683 Записывает в bShowTriangulation значение !bShowTriangulation
1684 Возвращает FReply::Handled()
```

<a id="sym-1072117"></a>

## SBlendSpaceGridWidget::CalculateGridPoints

Source/Editor/Persona/Private/SAnimationBlendSpaceGridWidget.cpp, строка 1687 · function

```
void SBlendSpaceGridWidget::CalculateGridPoints()
```

AST · строки 1687–1715

```
1689 Вызывает CachedGridPoints.Empty(SampleGridDivisions.X * SampleGridDivisions.Y)
1690 Вызывает CachedSamplePoints.Empty(SampleGridDivisions.X * SampleGridDivisions.Y)
1691 Если (SampleGridDivisions.X <= 0 || (GridType == EGridType::TwoAxis && SampleGridDivisions.Y <= 0))
1693   Завершает вызов без значения
1695 Цикл — for (int32 GridY = 0; GridY < ((GridType == EGridType::TwoAxis) ? SampleGridDivisions.Y + 1 : 1); ++GridY)
1697   Цикл — for (int32 GridX = 0; GridX < SampleGridDivisions.X + 1; ++GridX)
1700     Объявляет — FVector2D GridPoint( GridX * (1.0f / SampleGridDivisions.X), (GridType == EGridType::TwoAxis) ? GridY * (1.0f / SampleGridDivisions.Y) : 0.5f);
1705     Обновляет GridPoint операцией *= с CachedGridRectangle.GetSize()
1706     Обновляет GridPoint операцией += с CachedGridRectangle.GetTopLeft()
1707     Вызывает CachedGridPoints.Add(GridPoint)
1709     Вызывает CachedSamplePoints.Add(FVector( SampleValueMin.X + (GridX * (SampleValueRange.X / SampleGridDivisions.X)), (GridType == EGridType::TwoAxis) ? SampleValueMax.Y - (GridY * (SampleValueRange.Y / SampleGridDivisions.Y)) : 0.0f, 0.0f))
```

<a id="sym-1072118"></a>

## SBlendSpaceGridWidget::SnapScreenPositionToGrid

Source/Editor/Persona/Private/SAnimationBlendSpaceGridWidget.cpp, строка 1717 · function

```
const FVector2D SBlendSpaceGridWidget::SnapScreenPositionToGrid(const FVector2D & InPosition,bool bForceSnap) const
```

AST · строки 1717–1730

```
1719 Объявляет — const int32 GridPointIndex = FindClosestGridPointIndexFromScreenPosition(InPosition);
1720 Объявляет — const FVector2D& GridPoint = CachedGridPoints[GridPointIndex];
1722 Объявляет — const bool bSnapX = bForceSnap || bSampleSnapToGrid[0];
1723 Объявляет — const bool bSnapY = bForceSnap || bSampleSnapToGrid[1];
1725 Возвращает FVector2D { bSnapX ? GridPoint.X : InPosition.X, bSnapY ? GridPoint.Y : InPosition.Y }
```

<a id="sym-1072119"></a>

## SBlendSpaceGridWidget::ScreenPositionToSampleValueWithSnapping

Source/Editor/Persona/Private/SAnimationBlendSpaceGridWidget.cpp, строка 1732 · function

```
const FVector SBlendSpaceGridWidget::ScreenPositionToSampleValueWithSnapping(const FVector2D & InPosition,bool bForceSnap) const
```

AST · строки 1732–1747

```
1734 Объявляет — FVector SampleValue = ScreenPositionToSampleValue(InPosition, true);
1736 Объявляет — const int32 GridPointIndex = FindClosestGridPointIndexFromScreenPosition(InPosition);
1737 Объявляет — const FVector GridPos = CachedSamplePoints[GridPointIndex];
1739 Объявляет — const bool bSnapX = bForceSnap || bSampleSnapToGrid[0];
1740 Объявляет — const bool bSnapY = bForceSnap || bSampleSnapToGrid[1];
1741 Возвращает FVector { bSnapX ? GridPos.X : SampleValue.X, bSnapY ? GridPos.Y : SampleValue.Y, 0.f }
```

<a id="sym-1072120"></a>

## SBlendSpaceGridWidget::FindClosestGridPointIndexFromScreenPosition

Source/Editor/Persona/Private/SAnimationBlendSpaceGridWidget.cpp, строка 1749 · function

```
int32 SBlendSpaceGridWidget::FindClosestGridPointIndexFromScreenPosition(const FVector2D & InPosition) const
```

AST · строки 1749–1772

```
1752 Объявляет — const FVector2D GridPosition( FMath::Clamp(InPosition.X, CachedGridRectangle.Left, CachedGridRectangle.Right), FMath::Clamp(InPosition.Y, CachedGridRectangle.Top, CachedGridRectangle.Bottom));
1756 Объявляет — double Distance = TNumericLimits<double>::Max();
1757 Объявляет — int32 GridPointIndex = INDEX_NONE;
1758 Цикл — for (int32 Index = 0; Index < CachedGridPoints.Num(); ++Index)
1760   Объявляет — const FVector2D& GridPoint = CachedGridPoints[Index];
1761   Объявляет — const double DistanceToGrid = FVector2D::DistSquared(GridPosition, GridPoint);
1762   Если (DistanceToGrid < Distance)
1764     Записывает в Distance значение DistanceToGrid
1765     Записывает в GridPointIndex значение Index
1769 Вызывает checkf(GridPointIndex != INDEX_NONE, TEXT("Unable to find gridpoint"))
1771 Возвращает GridPointIndex
```

<a id="sym-1072121"></a>

## SBlendSpaceGridWidget::SampleValueToNormalizedPosition

Source/Editor/Persona/Private/SAnimationBlendSpaceGridWidget.cpp, строка 1774 · function

```
const FVector2D SBlendSpaceGridWidget::SampleValueToNormalizedPosition(const FVector & SampleValue) const
```

AST · строки 1774–1781

```
1777 Объявляет — FVector2D NormalizedPosition( ((SampleValue.X - SampleValueMin.X) / SampleValueRange.X), GridType == EGridType::TwoAxis ? ((SampleValueMax.Y - SampleValue.Y) / SampleValueRange.Y) : 0.5f);
1780 Возвращает NormalizedPosition
```

<a id="sym-1072122"></a>

## SBlendSpaceGridWidget::SampleValueToScreenPosition

Source/Editor/Persona/Private/SAnimationBlendSpaceGridWidget.cpp, строка 1783 · function

```
const FVector2D SBlendSpaceGridWidget::SampleValueToScreenPosition(const FVector & SampleValue) const
```

AST · строки 1783–1790

```
1785 Объявляет — const FVector2D NormalizedPosition = SampleValueToNormalizedPosition(SampleValue);
1786 Объявляет — const FVector2D GridSize = CachedGridRectangle.GetSize();
1787 Объявляет — const FVector2D GridCorner = CachedGridRectangle.GetCenter() - 0.5f * GridSize;
1788 Объявляет — const FVector2D ScreenPosition = GridCorner + NormalizedPosition * CachedGridRectangle.GetSize();
1789 Возвращает ScreenPosition
```

<a id="sym-1072123"></a>

## SBlendSpaceGridWidget::ScreenPositionToSampleValue

Source/Editor/Persona/Private/SAnimationBlendSpaceGridWidget.cpp, строка 1792 · function

```
const FVector SBlendSpaceGridWidget::ScreenPositionToSampleValue(const FVector2D & ScreenPosition,bool bClamp) const
```

AST · строки 1792–1814

```
1794 Объявляет — FVector2D LocalGridPosition = ScreenPosition;
1796 Обновляет LocalGridPosition операцией -= с CachedGridRectangle.GetCenter()
1797 Обновляет LocalGridPosition операцией /= с (CachedGridRectangle.GetSize() * 0.5f)
1798 Обновляет LocalGridPosition операцией += с FVector2D::UnitVector
1799 Обновляет LocalGridPosition операцией *= с 0.5f
1802 Объявляет — FVector SampleValue ( (LocalGridPosition.X * SampleValueRange.X) + SampleValueMin.X, (GridType == EGridType::TwoAxis) ? SampleValueMax.Y - (LocalGridPosition.Y * SampleValueRange.Y) : 0.0f, 0.f );
1808 Если (bClamp)
1810   Записывает в SampleValue.X значение FMath::Clamp(SampleValue.X, SampleValueMin.X, SampleValueMax.X)
1811   Записывает в SampleValue.Y значение FMath::Clamp(SampleValue.Y, SampleValueMin.Y, SampleValueMax.Y)
1813 Возвращает SampleValue
```

<a id="sym-1072124"></a>

## SBlendSpaceGridWidget::GetGridRectangleFromGeometry

Source/Editor/Persona/Private/SAnimationBlendSpaceGridWidget.cpp, строка 1816 · function

```
const FSlateRect SBlendSpaceGridWidget::GetGridRectangleFromGeometry(const FGeometry & MyGeometry)
```

AST · строки 1816–1826

```
1818 Объявляет — const float TopOffset = bReadOnly ? 0.0f : 20.0f;
1819 Объявляет — FSlateRect WindowRect = FSlateRect(0, TopOffset, static_cast<float>(MyGeometry.GetLocalSize().X), static_cast<float>(MyGeometry.GetLocalSize().Y));
1820 Если (!bStretchToFit)
1822   Вызывает UpdateGridRatioMargin(WindowRect.GetSize())
1825 Возвращает WindowRect.InsetBy(GridMargin + GridRatioMargin)
```

<a id="sym-1072125"></a>

## SBlendSpaceGridWidget::IsSampleValueWithinMouseRange

Source/Editor/Persona/Private/SAnimationBlendSpaceGridWidget.cpp, строка 1828 · function

```
bool SBlendSpaceGridWidget::IsSampleValueWithinMouseRange(const FVector & SampleValue,float & OutDistance) const
```

AST · строки 1828–1833

```
1830 Объявляет — const FVector2D GridPosition = SampleValueToScreenPosition(SampleValue);
1831 Записывает в OutDistance значение static_cast<float>(FVector2D::Distance(LocalMousePosition, GridPosition))
1832 Возвращает (OutDistance < ClickAndHighlightThreshold)
```

<a id="sym-1072126"></a>

## SBlendSpaceGridWidget::GetClosestSamplePointIndexToMouse

Source/Editor/Persona/Private/SAnimationBlendSpaceGridWidget.cpp, строка 1835 · function

```
int32 SBlendSpaceGridWidget::GetClosestSamplePointIndexToMouse() const
```

AST · строки 1835–1859

```
1837 Объявляет — float BestDistance = FLT_MAX;
1838 Объявляет — int32 BestIndex = INDEX_NONE;
1840 Если (const UBlendSpace* BlendSpace = BlendSpaceBase.Get())
1842   Объявляет — const TArray<FBlendSample>& Samples = BlendSpace->GetBlendSamples();
1843   Цикл — for (int32 SampleIndex = 0; SampleIndex < Samples.Num(); ++SampleIndex)
1845     Объявляет — const FBlendSample& Sample = Samples[SampleIndex];
1846     Объявляет — float Distance;
1847     Если (IsSampleValueWithinMouseRange(Sample.SampleValue, Distance))
1849       Если (Distance < BestDistance)
1851         Записывает в BestDistance значение Distance
1852         Записывает в BestIndex значение SampleIndex
1858 Возвращает BestIndex
```

<a id="sym-1072127"></a>

## SBlendSpaceGridWidget::StartPreviewing

Source/Editor/Persona/Private/SAnimationBlendSpaceGridWidget.cpp, строка 1861 · function

```
void SBlendSpaceGridWidget::StartPreviewing()
```

AST · строки 1861–1865

```
1863 Записывает в bSamplePreviewing значение true
1864 Записывает в LastPreviewingMousePosition значение LocalMousePosition
```

<a id="sym-1072128"></a>

## SBlendSpaceGridWidget::StopPreviewing

Source/Editor/Persona/Private/SAnimationBlendSpaceGridWidget.cpp, строка 1867 · function

```
void SBlendSpaceGridWidget::StopPreviewing()
```

Выполняет присваивание bSamplePreviewing из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1867–1870

```
1869 Записывает в bSamplePreviewing значение false
```

<a id="sym-1072129"></a>

## SBlendSpaceGridWidget::GetToolTipSampleValidity

Source/Editor/Persona/Private/SAnimationBlendSpaceGridWidget.cpp, строка 1872 · function

```
FText SBlendSpaceGridWidget::GetToolTipSampleValidity() const
```

AST · строки 1872–1920

```
1874 Объявляет — const UBlendSpace* BlendSpace = BlendSpaceBase.Get();
1875 Объявляет — FText ToolTipText = FText::GetEmpty();
1876 Если (!bReadOnly && BlendSpace && BlendSpace->bInterpolateUsingGrid)
1878   Объявляет — int32 SampleIndex = INDEX_NONE;
1879   Если (DragState == EDragState::None)
1881     Записывает в SampleIndex значение HighlightedSampleIndex
1883   Иначе
1883     Если (DragState == EDragState::DragSample)
1885       Записывает в SampleIndex значение DraggedSampleIndex
1887     Иначе
1889       Записывает в SampleIndex значение INDEX_NONE
1892   Если (SampleIndex != INDEX_NONE && BlendSpace->IsValidBlendSampleIndex(SampleIndex))
1894     Объявляет — float SampleLookupWeight = GetSampleLookupWeight(SampleIndex);
1895     Если (SampleLookupWeight >= 1.0f)
1897       Возвращает ToolTipText
1899     Иначе
1899       Если (SampleLookupWeight <= 0.0f)
1901         Записывает в ToolTipText значение FText::Format( LOCTEXT("SampleValidityZero", "Self weight is zero"), SampleLookupWeight)
1905       Иначе
1905         Если (SampleLookupWeight <= SampleLookupWeightThreshold)
1907           Записывает в ToolTipText значение FText::Format( LOCTEXT("SampleValidityLow", "Self weight is low: {0}"), SampleLookupWeight)
1911         Иначе
1911           Если (SampleLookupWeight < 1.0f)
1913             Записывает в ToolTipText значение FText::Format( LOCTEXT("SampleValidity", "Self weight: {0}"), SampleLookupWeight)
1919 Возвращает ToolTipText
```

<a id="sym-1072130"></a>

## SBlendSpaceGridWidget::GetToolTipAnimationName

Source/Editor/Persona/Private/SAnimationBlendSpaceGridWidget.cpp, строка 1922 · function

```
FText SBlendSpaceGridWidget::GetToolTipAnimationName() const
```

AST · строки 1922–2008

```
1924 Объявляет — FText ToolTipText = FText::GetEmpty();
1925 Если (const UBlendSpace* BlendSpace = BlendSpaceBase.Get())
1927   Объявляет — const FText PreviewValue = LOCTEXT("PreviewValueTooltip", "Preview Value");
1929   Если (bReadOnly)
1931     Записывает в ToolTipText значение PreviewValue
1933   Иначе
1935     Выбор ветви — switch (DragState)
1938       Ветка EDragState::None
1940         Если (bHighlightPreviewPin)
1942           Записывает в ToolTipText значение PreviewValue
1944         Иначе
1944           Если (HighlightedSampleIndex != INDEX_NONE && BlendSpace->IsValidBlendSampleIndex(HighlightedSampleIndex))
1946             Объявляет — const FBlendSample& BlendSample = BlendSpace->GetBlendSample(HighlightedSampleIndex);
1947             Записывает в ToolTipText значение !BlendSample.bUseSingleFrameForBlending ? FText::Format(LOCTEXT("SampleNameFormat", "{0} ({1})"), GetSampleName(BlendSample, HighlightedSampleIndex), FText::AsNumber(HighlightedSampleIndex)) : FText::Format(LOCTEXT("FrameIndexSampleNameFormat", "{0} ({1}) (Frame {2})"), GetSampleName(BlendSample, HighlightedSampleIndex), FText::AsNumber(HighlightedSampleIndex), FText::AsNumber(BlendSample.FrameIndexToSample))
1951           Иначе
1951             Если (TargetPosition.IsSet())
1953               Записывает в ToolTipText значение PreviewValue
1955         Выходит из ближайшего цикла или switch — break;
1958       Ветка EDragState::PreDrag
1960         Выходит из ближайшего цикла или switch — break;
1964       Ветка EDragState::DragSample
1966         Если (BlendSpace->IsValidBlendSampleIndex(DraggedSampleIndex))
1968           Объявляет — const FBlendSample& BlendSample = BlendSpace->GetBlendSample(DraggedSampleIndex);
1969           Записывает в ToolTipText значение !BlendSample.bUseSingleFrameForBlending ? FText::Format(LOCTEXT("SampleNameFormat", "{0} ({1})"), GetSampleName(BlendSample, DraggedSampleIndex), FText::AsNumber(DraggedSampleIndex)) : FText::Format(LOCTEXT("FrameIndexSampleNameFormat", "{0} ({1}) (Frame {2})"), GetSampleName(BlendSample, DraggedSampleIndex), FText::AsNumber(DraggedSampleIndex), FText::AsNumber(BlendSample.FrameIndexToSample))
1974         Выходит из ближайшего цикла или switch — break;
1978       Ветка EDragState::DragDrop
1980         Записывает в ToolTipText значение DragDropAnimationName
1981         Выходит из ближайшего цикла или switch — break;
1984       Ветка EDragState::DragDropOverride
1986         Записывает в ToolTipText значение DragDropAnimationName
1987         Выходит из ближайшего цикла или switch — break;
1990       Ветка EDragState::InvalidDragDrop
1992         Выходит из ближайшего цикла или switch — break;
1996       Ветка EDragState::Preview
1998         Записывает в ToolTipText значение PreviewValue
1999         Выходит из ближайшего цикла или switch — break;
2001       Ветка default
2002         Вызывает check(false)
2007 Возвращает ToolTipText
```

<a id="sym-1072131"></a>

## SBlendSpaceGridWidget::GetToolTipSampleValue

Source/Editor/Persona/Private/SAnimationBlendSpaceGridWidget.cpp, строка 2010 · function

```
FText SBlendSpaceGridWidget::GetToolTipSampleValue() const
```

AST · строки 2010–2147

```
2012 Объявляет — FText ToolTipText = FText::GetEmpty();
2014 Если (const UBlendSpace* BlendSpace = BlendSpaceBase.Get())
2016   Объявляет — static const FTextFormat OneAxisFormat = LOCTEXT("OneAxisFormat", "{0}: {1}");
2017   Объявляет — static const FTextFormat TwoAxisFormat = LOCTEXT("TwoAxisFormat", "{0}: {1}  {2}: {3}");
2018   Объявляет — const FTextFormat& ValueFormattingText = (GridType == EGridType::TwoAxis) ? TwoAxisFormat : OneAxisFormat;
2020   Объявляет — auto AddAdvancedPreview = [this, &ToolTipText, BlendSpace]() { FTextBuilder TextBuilder; TextBuilder.AppendLine(ToolTipText); if (bAdvancedPreview) { for (const FBlendSampleData& SampleData : PreviewedSamples) { if(BlendSpace->IsValidBlendSampleIndex(SampleData.SampleDataIndex)) { const FBlendSample& BlendSample = BlendSpace->GetBlendSample(SampleData.SampleDataIndex); const FText SampleNameWithWeight = !BlendSample.bUseSingleFrameForBlending ? FText::Format(LOCTEXT("SampleFormat", "{0} ({1}): {2}"), GetSampleName(BlendSample, SampleData.SampleDataIndex), FText::AsNumber(SampleData.SampleDataIndex),FText::AsNumber(SampleData.TotalWeight)) : FText::Format(LOCTEXT("FrameIndexSampleFormat", "{0} ({1}) (Frame {2}): {3}"), GetSampleName(BlendSample, SampleData.SampleDataIndex), FText::AsNumber(SampleData.SampleDataIndex), FText::AsNumber(BlendSample.FrameIndexToSample), FText::AsNumber(SampleData.TotalWeight)); TextBuilder.AppendLine(SampleNameWithWeight); } } } ToolTipText = TextBuilder.ToText(); };
2043   Если (bReadOnly)
2045     Записывает в ToolTipText значение FText::Format(ValueFormattingText, ParameterXName, FText::FromString(FString::SanitizeFloat(PreviewPosition.X)), ParameterYName, FText::FromString(FString::SanitizeFloat(PreviewPosition.Y)))
2047     Вызывает AddAdvancedPreview()
2049   Иначе
2051     Выбор ветви — switch (DragState)
2054       Ветка EDragState::None
2056         Если (bHighlightPreviewPin)
2058           Записывает в ToolTipText значение FText::Format(ValueFormattingText, ParameterXName, FText::FromString(FString::SanitizeFloat(PreviewPosition.X)), ParameterYName, FText::FromString(FString::SanitizeFloat(PreviewPosition.Y)))
2060           Вызывает AddAdvancedPreview()
2062         Иначе
2062           Если (HighlightedSampleIndex != INDEX_NONE && BlendSpace->IsValidBlendSampleIndex(HighlightedSampleIndex))
2064             Объявляет — const FBlendSample& BlendSample = BlendSpace->GetBlendSample(HighlightedSampleIndex);
2067             Если (BlendSample.bIsValid)
2069               Записывает в ToolTipText значение FText::Format(ValueFormattingText, ParameterXName, FText::FromString(FString::SanitizeFloat(BlendSample.SampleValue.X)), ParameterYName, FText::FromString(FString::SanitizeFloat(BlendSample.SampleValue.Y)))
2071             Иначе
2073               Записывает в ToolTipText значение GetSampleErrorMessage(BlendSample)
2076           Иначе
2076             Если (TargetPosition.IsSet())
2078               Записывает в ToolTipText значение FText::Format(ValueFormattingText, ParameterXName, FText::FromString(FString::SanitizeFloat(PreviewPosition.X)), ParameterYName, FText::FromString(FString::SanitizeFloat(PreviewPosition.Y)))
2080               Вызывает AddAdvancedPreview()
2082         Выходит из ближайшего цикла или switch — break;
2085       Ветка EDragState::PreDrag
2087         Выходит из ближайшего цикла или switch — break;
2091       Ветка EDragState::DragSample
2093         Если (DraggedSampleIndex != INDEX_NONE)
2095           Объявляет — const FBlendSample& BlendSample = BlendSpace->GetBlendSample(DraggedSampleIndex);
2096           Записывает в ToolTipText значение FText::Format(ValueFormattingText, ParameterXName, FText::FromString(FString::SanitizeFloat(BlendSample.SampleValue.X)), ParameterYName, FText::FromString(FString::SanitizeFloat(BlendSample.SampleValue.Y)))
2098         Выходит из ближайшего цикла или switch — break;
2102       Ветка EDragState::DragDrop
2104         Объявляет — const FVector SampleValue = ScreenPositionToSampleValueWithSnapping(LocalMousePosition, FSlateApplication::Get().GetModifierKeys().IsShiftDown());
2106         Записывает в ToolTipText значение FText::Format(ValueFormattingText, ParameterXName, FText::FromString(FString::SanitizeFloat(SampleValue.X)), ParameterYName, FText::FromString(FString::SanitizeFloat(SampleValue.Y)))
2108         Выходит из ближайшего цикла или switch — break;
2111       Ветка EDragState::DragDropOverride
2113         Если (HoveredAnimationName.IsEmpty())
2115           Объявляет — static const FTextFormat OverrideAnimationFormat = LOCTEXT("InvalidSampleChangingFormat", "Changing sample to {0}");
2116           Записывает в ToolTipText значение FText::Format(OverrideAnimationFormat, DragDropAnimationName)
2118         Иначе
2120           Объявляет — static const FTextFormat OverrideAnimationFormat = LOCTEXT("ValidSampleChangingFormat", "Changing sample from {0} to {1}");
2121           Записывает в ToolTipText значение FText::Format(OverrideAnimationFormat, HoveredAnimationName, DragDropAnimationName)
2123         Выходит из ближайшего цикла или switch — break;
2126       Ветка EDragState::InvalidDragDrop
2128         Записывает в ToolTipText значение InvalidDragDropText
2129         Выходит из ближайшего цикла или switch — break;
2133       Ветка EDragState::Preview
2135         Записывает в ToolTipText значение FText::Format(ValueFormattingText, ParameterXName, FText::FromString(FString::SanitizeFloat(PreviewPosition.X)), ParameterYName, FText::FromString(FString::SanitizeFloat(PreviewPosition.Y)))
2137         Вызывает AddAdvancedPreview()
2138         Выходит из ближайшего цикла или switch — break;
2140       Ветка default
2141         Вызывает check(false)
2146 Возвращает ToolTipText
```

<a id="sym-1072132"></a>

## SBlendSpaceGridWidget::GetToolTipSampleValue::__anonfe76272b1102

Source/Editor/Persona/Private/SAnimationBlendSpaceGridWidget.cpp, строка 2021 · function

```
SBlendSpaceGridWidget::GetToolTipSampleValue::__anonfe76272b1102()
```

Лямбда AST · строки 2021–2041

```
2020 Захват лямбды — [this, &ToolTipText, BlendSpace]
2022 Объявляет — FTextBuilder TextBuilder;
2023 Вызывает TextBuilder.AppendLine(ToolTipText)
2025 Если (bAdvancedPreview)
2027   Перебор — for (const FBlendSampleData& SampleData : PreviewedSamples)
2029     Если (BlendSpace->IsValidBlendSampleIndex(SampleData.SampleDataIndex))
2031       Объявляет — const FBlendSample& BlendSample = BlendSpace->GetBlendSample(SampleData.SampleDataIndex);
2032       Объявляет — const FText SampleNameWithWeight = !BlendSample.bUseSingleFrameForBlending ? FText::Format(LOCTEXT("SampleFormat", "{0} ({1}): {2}"), GetSampleName(BlendSample, SampleData.SampleDataIndex), FText::AsNumber(SampleData.SampleDataIndex),FText::AsNumber(SampleData.TotalWeight)) : FText::Format(LOCTEXT("FrameIndexSampleFormat", "{0} ({1}) (Frame {2}): {3}"), GetSampleName(BlendSample, SampleData.SampleDataIndex), FText::AsNumber(SampleData.SampleDataIndex), FText::AsNumber(BlendSample.FrameIndexToSample), FText::AsNumber(SampleData.TotalWeight));
2035       Вызывает TextBuilder.AppendLine(SampleNameWithWeight)
2040 Записывает в ToolTipText значение TextBuilder.ToText()
```

<a id="sym-1072133"></a>

## SBlendSpaceGridWidget::EnableStatusBarMessage

Source/Editor/Persona/Private/SAnimationBlendSpaceGridWidget.cpp, строка 2149 · function

```
void SBlendSpaceGridWidget::EnableStatusBarMessage(bool bEnable)
```

AST · строки 2149–2178

```
2151 Если (!bReadOnly)
2153   Если (bEnable)
2155     Если (!StatusBarMessageHandle.IsValid())
2157       Если (UStatusBarSubsystem* StatusBarSubsystem = GEditor->GetEditorSubsystem<UStatusBarSubsystem>())
2159         Записывает в StatusBarMessageHandle значение StatusBarSubsystem->PushStatusBarMessage(StatusBarName, MakeAttributeLambda([]() { return LOCTEXT("StatusBarMssage", "Hold Ctrl to move preview value, and Alt to show weight details. Click and drag sample points to move them, with Shift to snap to the grid."); }))
2166   Иначе
2168     Если (StatusBarMessageHandle.IsValid())
2170       Если (UStatusBarSubsystem* StatusBarSubsystem = GEditor->GetEditorSubsystem<UStatusBarSubsystem>())
2172         Вызывает StatusBarSubsystem->PopStatusBarMessage(StatusBarName, StatusBarMessageHandle)
2173         Вызывает StatusBarMessageHandle.Reset()
```

<a id="sym-1072134"></a>

## SBlendSpaceGridWidget::EnableStatusBarMessage::__anonfe76272b1202

Source/Editor/Persona/Private/SAnimationBlendSpaceGridWidget.cpp, строка 2160 · function

```
SBlendSpaceGridWidget::EnableStatusBarMessage::__anonfe76272b1202()
```

Лямбда AST · строки 2160–2162

```
2159 Захват лямбды — []
2161 Возвращает LOCTEXT("StatusBarMssage", "Hold Ctrl to move preview value, and Alt to show weight details. Click and drag sample points to move them, with Shift to snap to the grid.")
```

<a id="sym-1072135"></a>

## SBlendSpaceGridWidget::GetSampleErrorMessage

Source/Editor/Persona/Private/SAnimationBlendSpaceGridWidget.cpp, строка 2180 · function

```
FText SBlendSpaceGridWidget::GetSampleErrorMessage(const FBlendSample & BlendSample) const
```

AST · строки 2180–2206

```
2182 Объявляет — const FVector2D GridPosition = SampleValueToScreenPosition(BlendSample.SampleValue);
2184 Если (BlendSample.Animation == nullptr)
2186   Объявляет — static const FText NoAnimationErrorText = LOCTEXT("NoAnimationErrorText", "Invalid Animation for Sample");
2187   Возвращает NoAnimationErrorText
2190 Иначе
2190   Если (!CachedGridPoints.FindByPredicate([&](const FVector2D& Other) { return FMath::IsNearlyEqual(GridPosition.X, Other.X) && FMath::IsNearlyEqual(GridPosition.Y, Other.Y);}))
2192     Объявляет — static const FText SampleNotAtGridPoint = LOCTEXT("SampleNotAtGridPointErrorText", "Sample is not on a valid Grid Point");
2193     Возвращает SampleNotAtGridPoint
2195   Иначе
2195     Если (const UBlendSpace* BlendSpaceBaseObject = BlendSpaceBase.Get())
2197       Если (!BlendSpaceBaseObject->IsSingleFrameBlendingIndexInBounds(BlendSample))
2199         Объявляет — static const FText SamplingIndexOutOfBounds = LOCTEXT("SingleFrameBlendingIndexOutOfBounds", "Single frame blending index is out of bounds.");
2200         Возвращает SamplingIndexOutOfBounds
2204 Объявляет — static const FText UnknownError = LOCTEXT("UnknownErrorText", "Sample is invalid for an Unknown Reason");
2205 Возвращает UnknownError
```

<a id="sym-1072136"></a>

## SBlendSpaceGridWidget::GetSampleErrorMessage::__anonfe76272b1302

Source/Editor/Persona/Private/SAnimationBlendSpaceGridWidget.cpp, строка 2190 · function

```
SBlendSpaceGridWidget::GetSampleErrorMessage::__anonfe76272b1302(const FVector2D& Other)
```

Лямбда AST · строки 2190–2190

```
2190 Захват лямбды — [&]
2190 Возвращает FMath::IsNearlyEqual(GridPosition.X, Other.X) && FMath::IsNearlyEqual(GridPosition.Y, Other.Y)
```

<a id="sym-1072137"></a>

## SBlendSpaceGridWidget::ShowToolTip

Source/Editor/Persona/Private/SAnimationBlendSpaceGridWidget.cpp, строка 2208 · function

```
void SBlendSpaceGridWidget::ShowToolTip()
```

AST · строки 2208–2220

```
2210 Если (HighlightedSampleIndex != INDEX_NONE && ToolTipSampleIndex != HighlightedSampleIndex)
2212   Записывает в ToolTipSampleIndex значение HighlightedSampleIndex
2213   Если (OnExtendSampleTooltip.IsBound())
2215     Вызывает ToolTipExtensionContainer->SetContent(OnExtendSampleTooltip.Execute(HighlightedSampleIndex))
2219 Вызывает SetToolTip(ToolTip)
```

<a id="sym-1072138"></a>

## SBlendSpaceGridWidget::ResetToolTip

Source/Editor/Persona/Private/SAnimationBlendSpaceGridWidget.cpp, строка 2222 · function

```
void SBlendSpaceGridWidget::ResetToolTip()
```

AST · строки 2222–2227

```
2224 Записывает в ToolTipSampleIndex значение INDEX_NONE
2225 Вызывает ToolTipExtensionContainer->SetContent(SNullWidget::NullWidget)
2226 Вызывает SetToolTip(nullptr)
```

<a id="sym-1072139"></a>

## SBlendSpaceGridWidget::GetInputBoxVisibility

Source/Editor/Persona/Private/SAnimationBlendSpaceGridWidget.cpp, строка 2229 · function

```
EVisibility SBlendSpaceGridWidget::GetInputBoxVisibility(const int32 ParameterIndex) const
```

AST · строки 2229–2240

```
2231 Объявляет — bool bVisible = !bReadOnly;
2233 Обновляет bVisible операцией &= с (SelectedSampleIndex != INDEX_NONE && DraggedSampleIndex == INDEX_NONE)
2234 Если ( ParameterIndex == 1 )
2236   Обновляет bVisible операцией &= с (GridType == EGridType::TwoAxis)
2239 Возвращает bVisible ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-1072140"></a>

## SBlendSpaceGridWidget::GetInputBoxValue

Source/Editor/Persona/Private/SAnimationBlendSpaceGridWidget.cpp, строка 2242 · function

```
TOptional<float> SBlendSpaceGridWidget::GetInputBoxValue(const int32 ParameterIndex) const
```

AST · строки 2242–2255

```
2244 Вызывает checkf(ParameterIndex < 3, TEXT("Invalid parameter index, suppose to be within FVector array range"))
2245 Объявляет — float ReturnValue = 0.0f;
2246 Если (const UBlendSpace* BlendSpace = BlendSpaceBase.Get())
2248   Если (SelectedSampleIndex != INDEX_NONE && SelectedSampleIndex < BlendSpace->GetNumberOfBlendSamples())
2250     Объявляет — const FBlendSample& BlendSample = BlendSpace->GetBlendSample(SelectedSampleIndex);
2251     Записывает в ReturnValue значение static_cast<float>(BlendSample.SampleValue[ParameterIndex])
2254 Возвращает ReturnValue
```

<a id="sym-1072141"></a>

## SBlendSpaceGridWidget::GetInputBoxMinValue

Source/Editor/Persona/Private/SAnimationBlendSpaceGridWidget.cpp, строка 2257 · function

```
TOptional<float> SBlendSpaceGridWidget::GetInputBoxMinValue(const int32 ParameterIndex) const
```

AST · строки 2257–2261

```
2259 Вызывает checkf(ParameterIndex < 3, TEXT("Invalid parameter index, suppose to be within FVector array range"))
2260 Возвращает static_cast<float>(SampleValueMin[ParameterIndex])
```

<a id="sym-1072142"></a>

## SBlendSpaceGridWidget::GetInputBoxMaxValue

Source/Editor/Persona/Private/SAnimationBlendSpaceGridWidget.cpp, строка 2263 · function

```
TOptional<float> SBlendSpaceGridWidget::GetInputBoxMaxValue(const int32 ParameterIndex) const
```

AST · строки 2263–2267

```
2265 Вызывает checkf(ParameterIndex < 3, TEXT("Invalid parameter index, suppose to be within FVector array range"))
2266 Возвращает static_cast<float>(SampleValueMax[ParameterIndex])
```

<a id="sym-1072143"></a>

## SBlendSpaceGridWidget::GetInputBoxDelta

Source/Editor/Persona/Private/SAnimationBlendSpaceGridWidget.cpp, строка 2269 · function

```
float SBlendSpaceGridWidget::GetInputBoxDelta(const int32 ParameterIndex) const
```

AST · строки 2269–2273

```
2271 Вызывает checkf(ParameterIndex < 3, TEXT("Invalid parameter index, suppose to be within FVector array range"))
2272 Возвращает static_cast<float>(SampleGridDelta[ParameterIndex])
```

<a id="sym-1072144"></a>

## SBlendSpaceGridWidget::OnInputBoxValueCommited

Source/Editor/Persona/Private/SAnimationBlendSpaceGridWidget.cpp, строка 2275 · function

```
void SBlendSpaceGridWidget::OnInputBoxValueCommited(const float NewValue,ETextCommit::Type CommitType,const int32 ParameterIndex)
```

Передаёт управление OnInputBoxValueChanged с аргументами NewValue, ParameterIndex, false. Сам вызов записан как отдельная инструкция.

AST · строки 2275–2278

```
2277 Вызывает OnInputBoxValueChanged(NewValue, ParameterIndex, false)
```

<a id="sym-1072145"></a>

## SBlendSpaceGridWidget::OnInputBoxValueChanged

Source/Editor/Persona/Private/SAnimationBlendSpaceGridWidget.cpp, строка 2280 · function

```
void SBlendSpaceGridWidget::OnInputBoxValueChanged(const float NewValue,const int32 ParameterIndex,bool bIsInteractive)
```

AST · строки 2280–2315

```
2283 Если (bIsInteractive && !bSliderMovement[ParameterIndex])
2285   Завершает вызов без значения
2288 Вызывает checkf(ParameterIndex < 2, TEXT("Invalid parameter index, suppose to be within FVector array range"))
2290 Если (SelectedSampleIndex != INDEX_NONE && BlendSpaceBase.Get() != nullptr)
2293   Объявляет — const FBlendSample& Sample = BlendSpaceBase.Get()->GetBlendSample(SelectedSampleIndex);
2294   Объявляет — FVector SampleValue = Sample.SampleValue;
2297   Если (bSampleSnapToGrid[ParameterIndex])
2299     Объявляет — const double MinOffset = NewValue - SampleValueMin[ParameterIndex];
2300     Объявляет — double GridSteps = MinOffset / SampleGridDelta[ParameterIndex];
2301     Объявляет — int64 FlooredSteps = FMath::FloorToInt(GridSteps);
2302     Обновляет GridSteps операцией -= с FlooredSteps
2303     Записывает в FlooredSteps значение (GridSteps > .5) ? FlooredSteps + 1 : FlooredSteps
2306     Записывает в SampleValue[ParameterIndex] значение SampleValueMin[ParameterIndex] + (FlooredSteps * SampleGridDelta[ParameterIndex])
2308   Иначе
2310     Записывает в SampleValue[ParameterIndex] значение NewValue
2313   Вызывает OnSampleMoved.ExecuteIfBound(SelectedSampleIndex, SampleValue, bIsInteractive)
```

<a id="sym-1072146"></a>

## SBlendSpaceGridWidget::OnInputSliderBegin

Source/Editor/Persona/Private/SAnimationBlendSpaceGridWidget.cpp, строка 2317 · function

```
void SBlendSpaceGridWidget::OnInputSliderBegin(const int32 ParameterIndex)
```

AST · строки 2317–2321

```
2319 Вызывает ensure(bSliderMovement[ParameterIndex] == false)
2320 Записывает в bSliderMovement[ParameterIndex] значение true
```

<a id="sym-1072147"></a>

## SBlendSpaceGridWidget::OnInputSliderEnd

Source/Editor/Persona/Private/SAnimationBlendSpaceGridWidget.cpp, строка 2323 · function

```
void SBlendSpaceGridWidget::OnInputSliderEnd(const float NewValue,const int32 ParameterIndex)
```

AST · строки 2323–2327

```
2325 Вызывает ensure(bSliderMovement[ParameterIndex] == true)
2326 Записывает в bSliderMovement[ParameterIndex] значение false
```

<a id="sym-1072148"></a>

## SBlendSpaceGridWidget::GetSampleToolTipVisibility

Source/Editor/Persona/Private/SAnimationBlendSpaceGridWidget.cpp, строка 2329 · function

```
EVisibility SBlendSpaceGridWidget::GetSampleToolTipVisibility() const
```

AST · строки 2329–2333

```
2332 Возвращает (!bReadOnly && BlendSpaceBase.Get() != nullptr && BlendSpaceBase.Get()->GetNumberOfBlendSamples() == 0) ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-1072149"></a>

## SBlendSpaceGridWidget::GetPreviewToolTipVisibility

Source/Editor/Persona/Private/SAnimationBlendSpaceGridWidget.cpp, строка 2335 · function

```
EVisibility SBlendSpaceGridWidget::GetPreviewToolTipVisibility() const
```

Выбирает возвращаемое выражение по условию bReadOnly. При истинном условии вычисляется EVisibility::Collapsed, при ложном — EVisibility::Visible.

AST · строки 2335–2339

```
2338 Возвращает bReadOnly ? EVisibility::Collapsed : EVisibility::Visible
```

<a id="sym-1072150"></a>

## SBlendSpaceGridWidget::GetTriangulationButtonVisibility

Source/Editor/Persona/Private/SAnimationBlendSpaceGridWidget.cpp, строка 2341 · function

```
EVisibility SBlendSpaceGridWidget::GetTriangulationButtonVisibility() const
```

AST · строки 2341–2354

```
2343 Если (bShowSettingsButtons && GridType == EGridType::TwoAxis)
2345   Если (const UBlendSpace* BlendSpace = BlendSpaceBase.Get())
2347     Если (!BlendSpace->bInterpolateUsingGrid)
2349       Возвращает EVisibility::Visible
2353 Возвращает EVisibility::Collapsed
```

<a id="sym-1072151"></a>

## SBlendSpaceGridWidget::GetAnimationNamesButtonVisibility

Source/Editor/Persona/Private/SAnimationBlendSpaceGridWidget.cpp, строка 2356 · function

```
EVisibility SBlendSpaceGridWidget::GetAnimationNamesButtonVisibility() const
```

Выбирает возвращаемое выражение по условию bShowSettingsButtons. При истинном условии вычисляется EVisibility::Visible, при ложном — EVisibility::Collapsed.

AST · строки 2356–2359

```
2358 Возвращает bShowSettingsButtons ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-1072152"></a>

## SBlendSpaceGridWidget::ToggleFittingType

Source/Editor/Persona/Private/SAnimationBlendSpaceGridWidget.cpp, строка 2361 · function

```
FReply SBlendSpaceGridWidget::ToggleFittingType()
```

AST · строки 2361–2372

```
2363 Записывает в bStretchToFit значение !bStretchToFit
2366 Если (bStretchToFit)
2368   Записывает в GridRatioMargin.Top значение GridRatioMargin.Bottom = GridRatioMargin.Left = GridRatioMargin.Right = 0.0f
2371 Возвращает FReply::Handled()
```

<a id="sym-1072153"></a>

## SBlendSpaceGridWidget::ToggleShowAnimationNames

Source/Editor/Persona/Private/SAnimationBlendSpaceGridWidget.cpp, строка 2374 · function

```
FReply SBlendSpaceGridWidget::ToggleShowAnimationNames()
```

AST · строки 2374–2378

```
2376 Записывает в bShowAnimationNames значение !bShowAnimationNames
2377 Возвращает FReply::Handled()
```

<a id="sym-1072154"></a>

## SBlendSpaceGridWidget::UpdateGridRatioMargin

Source/Editor/Persona/Private/SAnimationBlendSpaceGridWidget.cpp, строка 2380 · function

```
void SBlendSpaceGridWidget::UpdateGridRatioMargin(const FVector2D & GeometrySize)
```

AST · строки 2380–2397

```
2382 Если (GridType == EGridType::TwoAxis)
2385   Записывает в GridRatioMargin.Top значение GridRatioMargin.Bottom = GridRatioMargin.Left = GridRatioMargin.Right = 0.0f
2386   Если (GeometrySize.Y > GeometrySize.X)
2388     Объявляет — const double Difference = GeometrySize.Y - GeometrySize.X;
2389     Записывает в GridRatioMargin.Top значение GridRatioMargin.Bottom = static_cast<float>(Difference) * 0.5f
2391   Иначе
2391     Если (GeometrySize.X > GeometrySize.Y)
2393       Объявляет — const double Difference = GeometrySize.X - GeometrySize.Y;
2394       Записывает в GridRatioMargin.Left значение GridRatioMargin.Right = static_cast<float>(Difference) * 0.5f
```

<a id="sym-1072155"></a>

## SBlendSpaceGridWidget::GetFittingTypeButtonToolTipText

Source/Editor/Persona/Private/SAnimationBlendSpaceGridWidget.cpp, строка 2399 · function

```
FText SBlendSpaceGridWidget::GetFittingTypeButtonToolTipText() const
```

AST · строки 2399–2404

```
2401 Объявляет — static const FText StretchText = LOCTEXT("StretchFittingText", "Stretch Grid to Fit");
2402 Объявляет — static const FText GridRatioText = LOCTEXT("GridRatioFittingText", "Fit Grid to Largest Axis");
2403 Возвращает (bStretchToFit) ? GridRatioText : StretchText
```

<a id="sym-1072156"></a>

## SBlendSpaceGridWidget::GetFittingButtonVisibility

Source/Editor/Persona/Private/SAnimationBlendSpaceGridWidget.cpp, строка 2406 · function

```
EVisibility SBlendSpaceGridWidget::GetFittingButtonVisibility() const
```

AST · строки 2406–2409

```
2408 Возвращает (bShowSettingsButtons && (GridType == EGridType::TwoAxis)) ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-1072157"></a>

## SBlendSpaceGridWidget::UpdateCachedBlendParameterData

Source/Editor/Persona/Private/SAnimationBlendSpaceGridWidget.cpp, строка 2411 · function

```
void SBlendSpaceGridWidget::UpdateCachedBlendParameterData()
```

AST · строки 2411–2460

```
2413 Если (const UBlendSpace* BlendSpace = BlendSpaceBase.Get())
2415   Объявляет — const FBlendParameter& BlendParameterX = BlendSpace->GetBlendParameter(0);
2416   Объявляет — const FBlendParameter& BlendParameterY = BlendSpace->GetBlendParameter(1);
2417   Записывает в SampleValueRange.X значение BlendParameterX.Max - BlendParameterX.Min
2418   Записывает в SampleValueRange.Y значение BlendParameterY.Max - BlendParameterY.Min
2420   Записывает в SampleValueMin.X значение BlendParameterX.Min
2421   Записывает в SampleValueMin.Y значение BlendParameterY.Min
2423   Записывает в SampleValueMax.X значение BlendParameterX.Max
2424   Записывает в SampleValueMax.Y значение BlendParameterY.Max
2426   Записывает в SampleGridDelta значение SampleValueRange
2427   Обновляет SampleGridDelta.X операцией /= с (BlendParameterX.GridNum)
2428   Обновляет SampleGridDelta.Y операцией /= с (BlendParameterY.GridNum)
2430   Записывает в bSampleSnapToGrid[0] значение BlendParameterX.bSnapToGrid
2431   Записывает в bSampleSnapToGrid[1] значение BlendParameterY.bSnapToGrid
2433   Записывает в SampleGridDivisions.X значение BlendParameterX.GridNum
2434   Записывает в SampleGridDivisions.Y значение BlendParameterY.GridNum
2436   Записывает в ParameterXName значение FText::FromString(BlendParameterX.DisplayName)
2437   Записывает в ParameterYName значение FText::FromString(BlendParameterY.DisplayName)
2439   Объявляет — const TSharedRef< FSlateFontMeasure > FontMeasure = FSlateApplication::Get().GetRenderer()->GetFontMeasureService();
2440   Записывает в MaxVerticalAxisTextWidth значение HorizontalAxisMaxTextWidth = MaxHorizontalAxisTextHeight = 0.0f
2441   Объявляет — FVector2D TextSize = FontMeasure->Measure(ParameterYName, FontInfo);
2442   Записывает в MaxVerticalAxisTextWidth значение FMath::Max(MaxVerticalAxisTextWidth, static_cast<float>(TextSize.X))
2444   Записывает в TextSize значение FontMeasure->Measure(FString::SanitizeFloat(SampleValueMin.Y), FontInfo)
2445   Записывает в MaxVerticalAxisTextWidth значение FMath::Max(MaxVerticalAxisTextWidth, static_cast<float>(TextSize.X))
2447   Записывает в TextSize значение FontMeasure->Measure(FString::SanitizeFloat(SampleValueMax.Y), FontInfo)
2448   Записывает в MaxVerticalAxisTextWidth значение FMath::Max(MaxVerticalAxisTextWidth, static_cast<float>(TextSize.X))
2450   Записывает в TextSize значение FontMeasure->Measure(ParameterXName, FontInfo)
2451   Записывает в MaxHorizontalAxisTextHeight значение FMath::Max(MaxHorizontalAxisTextHeight, static_cast<float>(TextSize.Y))
2453   Записывает в TextSize значение FontMeasure->Measure(FString::SanitizeFloat(SampleValueMin.X), FontInfo)
2454   Записывает в MaxHorizontalAxisTextHeight значение FMath::Max(MaxHorizontalAxisTextHeight, static_cast<float>(TextSize.Y))
2456   Записывает в TextSize значение FontMeasure->Measure(FString::SanitizeFloat(SampleValueMax.X), FontInfo)
2457   Записывает в MaxHorizontalAxisTextHeight значение FMath::Max(MaxHorizontalAxisTextHeight, static_cast<float>(TextSize.Y))
2458   Записывает в HorizontalAxisMaxTextWidth значение static_cast<float>(TextSize.X)
```

<a id="sym-1072158"></a>

## SBlendSpaceGridWidget::OnMouseEnter

Source/Editor/Persona/Private/SAnimationBlendSpaceGridWidget.cpp, строка 2462 · function

```
void SBlendSpaceGridWidget::OnMouseEnter(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 2462–2467

```
2464 Вызывает SCompoundWidget::OnMouseEnter(MyGeometry, MouseEvent)
2465 Записывает в bMouseIsOverGeometry значение true
2466 Вызывает EnableStatusBarMessage(true)
```

<a id="sym-1072159"></a>

## SBlendSpaceGridWidget::OnMouseLeave

Source/Editor/Persona/Private/SAnimationBlendSpaceGridWidget.cpp, строка 2469 · function

```
void SBlendSpaceGridWidget::OnMouseLeave(const FPointerEvent & MouseEvent)
```

AST · строки 2469–2474

```
2471 Вызывает SCompoundWidget::OnMouseLeave(MouseEvent)
2472 Записывает в bMouseIsOverGeometry значение false
2473 Вызывает EnableStatusBarMessage(false)
```

<a id="sym-1072160"></a>

## SBlendSpaceGridWidget::OnFocusLost

Source/Editor/Persona/Private/SAnimationBlendSpaceGridWidget.cpp, строка 2476 · function

```
void SBlendSpaceGridWidget::OnFocusLost(const FFocusEvent & InFocusEvent)
```

AST · строки 2476–2489

```
2478 Вызывает SCompoundWidget::OnFocusLost(InFocusEvent)
2480 Если (DragState == EDragState::DragSample)
2482   Вызывает OnSampleMoved.ExecuteIfBound(DraggedSampleIndex, LastDragPosition, false)
2484 Записывает в HighlightedSampleIndex значение DraggedSampleIndex = INDEX_NONE
2485 Записывает в DragState значение EDragState::None
2486 Записывает в bSamplePreviewing значение false
2487 Вызывает ResetToolTip()
2488 Вызывает EnableStatusBarMessage(false)
```

<a id="sym-1072161"></a>

## SBlendSpaceGridWidget::SupportsKeyboardFocus

Source/Editor/Persona/Private/SAnimationBlendSpaceGridWidget.cpp, строка 2491 · function

```
bool SBlendSpaceGridWidget::SupportsKeyboardFocus() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 2491–2494

```
2493 Возвращает true
```

<a id="sym-1072162"></a>

## SBlendSpaceGridWidget::Tick

Source/Editor/Persona/Private/SAnimationBlendSpaceGridWidget.cpp, строка 2496 · function

```
void SBlendSpaceGridWidget::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 2496–2651

```
2498 Объявляет — const int32 PreviousSampleIndex = HighlightedSampleIndex;
2499 Записывает в HighlightedSampleIndex значение INDEX_NONE
2500 Объявляет — const bool bPreviousHighlightPreviewPin = bHighlightPreviewPin;
2502 Если (const UBlendSpace* BlendSpace = BlendSpaceBase.Get())
2504   Если (PreviousBlendSpaceBase.Get() != BlendSpace)
2506     Записывает в PreviousBlendSpaceBase значение BlendSpace
2507     Вызывает InvalidateCachedData()
2510   Записывает в GridType значение BlendSpace->IsA<UBlendSpace1D>() ? EGridType::SingleAxis : EGridType::TwoAxis
2511   Записывает в BlendParametersToDraw значение (GridType == EGridType::SingleAxis) ? 1 : 2
2513   Если (!bReadOnly)
2515     Если (DragState == EDragState::None)
2518       Объявляет — float Distance;
2519       Записывает в bHighlightPreviewPin значение IsSampleValueWithinMouseRange(PreviewPosition, Distance)
2520       Если (bHighlightPreviewPin)
2522         Если (bHighlightPreviewPin != bPreviousHighlightPreviewPin)
2524           Вызывает ShowToolTip()
2527       Иначе
2527         Если (bPreviousHighlightPreviewPin != bHighlightPreviewPin)
2529           Вызывает ResetToolTip()
2533       Записывает в HighlightedSampleIndex значение GetClosestSamplePointIndexToMouse()
2535       Если (!bHighlightPreviewPin)
2538         Если (PreviousSampleIndex != HighlightedSampleIndex)
2540           Если (HighlightedSampleIndex != INDEX_NONE)
2542             Вызывает ShowToolTip()
2544           Иначе
2546             Вызывает ResetToolTip()
2551     Иначе
2551       Если (DragState == EDragState::DragSample)
2555         Объявляет — FVector SampleValue = ScreenPositionToSampleValueWithSnapping(LocalMousePosition, FSlateApplication::Get().GetModifierKeys().IsShiftDown());
2557         Объявляет — const FBlendSample& BlendSample = BlendSpace->GetBlendSample(DraggedSampleIndex);
2558         Если (SampleValue != LastDragPosition)
2560           Записывает в LastDragPosition значение SampleValue
2561           Вызывает OnSampleMoved.ExecuteIfBound(DraggedSampleIndex, SampleValue, true)
2564       Иначе
2564         Если (DragState == EDragState::DragDrop || DragState == EDragState::InvalidDragDrop || DragState == EDragState::DragDropOverride)
2569           Объявляет — const FVector DropSampleValue = ScreenPositionToSampleValueWithSnapping(LocalMousePosition, FSlateApplication::Get().GetModifierKeys().IsShiftDown());
2570           Объявляет — const bool bValidPosition = BlendSpace->IsSampleWithinBounds(DropSampleValue);
2571           Объявляет — const bool bExistingSample = BlendSpace->IsTooCloseToExistingSamplePoint(DropSampleValue, INDEX_NONE);
2572           Объявляет — const bool bValidSequence = ValidateAnimationSequence(DragDropAnimationSequence, InvalidDragDropText);
2574           Если (!bValidSequence)
2576             Записывает в DragState значение EDragState::InvalidDragDrop
2578           Иначе
2578             Если (!bValidPosition)
2580               Записывает в InvalidDragDropText значение InvalidSamplePositionDragDropText
2581               Записывает в DragState значение EDragState::InvalidDragDrop
2583             Иначе
2583               Если (bExistingSample)
2585                 Объявляет — const TArray<FBlendSample>& Samples = BlendSpace->GetBlendSamples();
2586                 Цикл — for (int32 SampleIndex = 0; SampleIndex < Samples.Num(); ++SampleIndex)
2588                   Объявляет — const FBlendSample& Sample = Samples[SampleIndex];
2589                   Если (Sample.SampleValue == DropSampleValue)
2591                     Записывает в HoveredAnimationName значение Sample.Animation ? FText::FromString(Sample.Animation->GetName()) : FText::GetEmpty()
2592                     Выходит из ближайшего цикла или switch — break;
2596                 Записывает в DragState значение EDragState::DragDropOverride
2598               Иначе
2598                 Если (bValidPosition && bValidSequence && !bExistingSample)
2600                   Записывает в DragState значение EDragState::DragDrop
2606   Если (bSamplePreviewing)
2609     Записывает в LastPreviewingMousePosition.X значение LocalMousePosition.X
2610     Записывает в LastPreviewingMousePosition.Y значение LocalMousePosition.Y
2611     Объявляет — FModifierKeysState ModifierKeyState = FSlateApplication::Get().GetModifierKeys();
2612     Объявляет — bool bIsManualPreviewing = !bReadOnly && IsHovered() && bMouseIsOverGeometry && ModifierKeyState.IsControlDown();
2613     Если (TargetPosition.IsSet() && !bIsManualPreviewing)
2615       Записывает в PreviewPosition значение TargetPosition.Get()
2616       Если (bReadOnly)
2619         Записывает в PreviewPosition значение BlendSpace->GetClampedAndWrappedBlendInput(PreviewPosition)
2622     Иначе
2624       Записывает в PreviewPosition значение ScreenPositionToSampleValue(LastPreviewingMousePosition, true)
2628     Если (FilteredPosition.IsSet())
2630       Записывает в PreviewFilteredPosition значение BlendSpace->GetClampedAndWrappedBlendInput(FilteredPosition.Get())
2634     Вызывает PreviewedSamples.Empty(4)
2635     Вызывает BlendSpace->GetSamplesFromBlendInput(PreviewPosition, PreviewedSamples, CachedTriangulationIndex, false)
2640 Если (bRefreshCachedData)
2642   Вызывает UpdateCachedBlendParameterData()
2643   Записывает в GridMargin значение bShowAxisLabels ? FMargin(MaxVerticalAxisTextWidth + (TextMargin * 2.0f), TextMargin, (HorizontalAxisMaxTextWidth *.5f) + TextMargin, MaxHorizontalAxisTextHeight + (TextMargin * 2.0f)) : FMargin(TextMargin, TextMargin, TextMargin, TextMargin)
2645   Записывает в bRefreshCachedData значение false
2649 Записывает в CachedGridRectangle значение GetGridRectangleFromGeometry(AllottedGeometry)
2650 Вызывает CalculateGridPoints()
```

<a id="sym-1072163"></a>

## SBlendSpaceGridWidget::GetPreviewPosition

Source/Editor/Persona/Private/SAnimationBlendSpaceGridWidget.cpp, строка 2653 · function

```
const FVector SBlendSpaceGridWidget::GetPreviewPosition() const
```

AST · строки 2653–2656

```
2655 Возвращает PreviewPosition
```

<a id="sym-1072164"></a>

## SBlendSpaceGridWidget::SetPreviewingState

Source/Editor/Persona/Private/SAnimationBlendSpaceGridWidget.cpp, строка 2658 · function

```
void SBlendSpaceGridWidget::SetPreviewingState(const FVector & InPosition,const FVector & InFilteredPosition)
```

AST · строки 2658–2669

```
2660 Если (const UBlendSpace* BlendSpace = BlendSpaceBase.Get())
2662   Записывает в PreviewFilteredPosition значение BlendSpace->GetClampedAndWrappedBlendInput(InFilteredPosition)
2664 Иначе
2666   Записывает в PreviewFilteredPosition значение InFilteredPosition
2668 Записывает в PreviewPosition значение InPosition
```

<a id="sym-1072165"></a>

## SBlendSpaceGridWidget::InvalidateCachedData

Source/Editor/Persona/Private/SAnimationBlendSpaceGridWidget.cpp, строка 2671 · function

```
void SBlendSpaceGridWidget::InvalidateCachedData()
```

Выполняет присваивание bRefreshCachedData из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 2671–2674

```
2673 Записывает в bRefreshCachedData значение true
```

<a id="sym-1072166"></a>

## SBlendSpaceGridWidget::InvalidateState

Source/Editor/Persona/Private/SAnimationBlendSpaceGridWidget.cpp, строка 2676 · function

```
void SBlendSpaceGridWidget::InvalidateState()
```

AST · строки 2676–2690

```
2678 Если (HighlightedSampleIndex != INDEX_NONE)
2680   Вызывает ResetToolTip()
2683 Если (DragState != EDragState::None)
2685   Записывает в DragState значение EDragState::None
2688 Записывает в SelectedSampleIndex значение (BlendSpaceBase.Get() != nullptr && BlendSpaceBase.Get()->IsValidBlendSampleIndex(SelectedSampleIndex)) ? SelectedSampleIndex : INDEX_NONE
2689 Записывает в HighlightedSampleIndex значение DraggedSampleIndex = INDEX_NONE
```

<a id="sym-1072167"></a>

## SBlendSpaceGridWidget::IsValidDragDropOperation

Source/Editor/Persona/Private/SAnimationBlendSpaceGridWidget.cpp, строка 2692 · function

```
const bool SBlendSpaceGridWidget::IsValidDragDropOperation(const FDragDropEvent & DragDropEvent,FText & InvalidOperationText)
```

AST · строки 2692–2724

```
2694 Объявляет — bool bResult = false;
2696 Объявляет — TSharedPtr<FAssetDragDropOp> DragDropOperation = DragDropEvent.GetOperationAs<FAssetDragDropOp>();
2698 Если (DragDropOperation.IsValid())
2701   Записывает в DragDropAnimationSequence значение FAssetData::GetFirstAsset<UAnimSequence>(DragDropOperation->GetAssets())
2702   Если (DragDropAnimationSequence)
2704     Записывает в bResult значение ValidateAnimationSequence(DragDropAnimationSequence, InvalidOperationText)
2706   Иначе
2709     Записывает в bResult значение false
2710     Записывает в InvalidOperationText значение FText::FromString("Invalid Asset Type")
2714 Если (!bResult)
2716   Вызывает DragDropOperation->SetToolTip(InvalidOperationText, DragDropOperation->GetIcon())
2718 Иначе
2720   Записывает в DragDropAnimationName значение FText::FromString(DragDropAnimationSequence->GetName())
2723 Возвращает bResult
```

<a id="sym-1072168"></a>

## SBlendSpaceGridWidget::ValidateAnimationSequence

Source/Editor/Persona/Private/SAnimationBlendSpaceGridWidget.cpp, строка 2726 · function

```
bool SBlendSpaceGridWidget::ValidateAnimationSequence(const UAnimSequence * AnimationSequence,FText & InvalidOperationText) const
```

AST · строки 2726–2770

```
2728 Если (AnimationSequence != nullptr)
2730   Если (const UBlendSpace* BlendSpace = BlendSpaceBase.Get())
2732     Если (BlendSpace->IsAsset())
2735       Если ( BlendSpace->GetNumberOfBlendSamples() > 0)
2737         Объявляет — const bool bIsAdditive = BlendSpace->ShouldAnimationBeAdditive();
2738         Если (AnimationSequence->IsValidAdditive() != bIsAdditive)
2740           Записывает в InvalidOperationText значение FText::FromString(bIsAdditive ? "Animation should be additive" : "Animation should be non-additive")
2741           Возвращает false
2745         Если (!BlendSpace->DoesAnimationMatchExistingSamples(AnimationSequence))
2747           Записывает в InvalidOperationText значение FText::FromString("Additive Animation Type does not match existing Samples")
2748           Возвращает false
2753       Если (!BlendSpace->IsAnimationCompatible(AnimationSequence))
2755         Записывает в InvalidOperationText значение FText::FromString("Invalid Additive Animation Type")
2756         Возвращает false
2760       Если (!BlendSpace->IsAnimationCompatibleWithSkeleton(AnimationSequence))
2762         Записывает в InvalidOperationText значение FText::FromString("Animation is incompatible with the skeleton")
2763         Возвращает false
2769 Возвращает AnimationSequence != nullptr
```

<a id="sym-1072169"></a>

## SBlendSpaceGridWidget::IsPreviewing

Source/Editor/Persona/Private/SAnimationBlendSpaceGridWidget.cpp, строка 2772 · function

```
const bool SBlendSpaceGridWidget::IsPreviewing() const
```

AST · строки 2772–2777

```
2774 Объявляет — FModifierKeysState ModifierKeyState = FSlateApplication::Get().GetModifierKeys();
2775 Объявляет — bool bIsManualPreviewing = !bReadOnly && IsHovered() && bMouseIsOverGeometry && ModifierKeyState.IsControlDown();
2776 Возвращает (bSamplePreviewing && !TargetPosition.IsSet()) || (TargetPosition.IsSet() && bIsManualPreviewing)
```

<a id="sym-1072170"></a>

## SBlendSpaceGridWidget::BindCommands

Source/Editor/Persona/Private/SAnimationBlendSpaceGridWidget.cpp, строка 2779 · function

```
void SBlendSpaceGridWidget::BindCommands()
```

AST · строки 2779–2808

```
2782 Вызывает check(!UICommandList.IsValid())
2783 Записывает в UICommandList значение MakeShared<FUICommandList>()
2785 Вызывает UICommandList->MapAction( FGenericCommands::Get().Cut, FExecuteAction::CreateSP(this, &SBlendSpaceGridWidget::OnBlendSampleCut), FCanExecuteAction::CreateSP(this, &SBlendSpaceGridWidget::CanBlendSampleCutCopy) )
2791 Вызывает UICommandList->MapAction( FGenericCommands::Get().Copy, FExecuteAction::CreateSP(this, &SBlendSpaceGridWidget::OnBlendSampleCopy), FCanExecuteAction::CreateSP(this, &SBlendSpaceGridWidget::CanBlendSampleCutCopy) )
2797 Вызывает UICommandList->MapAction( FGenericCommands::Get().Paste, FExecuteAction::CreateSP(this, &SBlendSpaceGridWidget::OnBlendSamplePaste), FCanExecuteAction::CreateSP(this, &SBlendSpaceGridWidget::CanBlendSamplePaste) )
2803 Вызывает UICommandList->MapAction( FGenericCommands::Get().Delete, FExecuteAction::CreateSP(this, &SBlendSpaceGridWidget::OnBlendSampleDelete), FCanExecuteAction::CreateSP(this, &SBlendSpaceGridWidget::CanBlendSampleDelete) )
```

<a id="sym-1072171"></a>

## SBlendSpaceGridWidget::CanBlendSampleCutCopy

Source/Editor/Persona/Private/SAnimationBlendSpaceGridWidget.cpp, строка 2810 · function

```
bool SBlendSpaceGridWidget::CanBlendSampleCutCopy()
```

AST · строки 2810–2813

```
2812 Возвращает BlendSpaceBase.Get()->IsValidBlendSampleIndex(SelectedSampleIndex)
```

<a id="sym-1072172"></a>

## SBlendSpaceGridWidget::CanBlendSamplePaste

Source/Editor/Persona/Private/SAnimationBlendSpaceGridWidget.cpp, строка 2815 · function

```
bool SBlendSpaceGridWidget::CanBlendSamplePaste()
```

AST · строки 2815–2820

```
2817 Объявляет — FString PastedText;
2818 Вызывает FPlatformApplicationMisc::ClipboardPaste(PastedText)
2819 Возвращает PastedText.StartsWith(BlendSpaceBase.Get()->IsAsset() ? BlendSampleClipboardHeaderAsset : BlendSampleClipboardHeaderGraph)
```

<a id="sym-1072173"></a>

## SBlendSpaceGridWidget::CanBlendSampleDelete

Source/Editor/Persona/Private/SAnimationBlendSpaceGridWidget.cpp, строка 2822 · function

```
bool SBlendSpaceGridWidget::CanBlendSampleDelete()
```

AST · строки 2822–2825

```
2824 Возвращает BlendSpaceBase.Get()->IsValidBlendSampleIndex(SelectedSampleIndex)
```

<a id="sym-1072174"></a>

## SBlendSpaceGridWidget::OnBlendSampleDelete

Source/Editor/Persona/Private/SAnimationBlendSpaceGridWidget.cpp, строка 2827 · function

```
void SBlendSpaceGridWidget::OnBlendSampleDelete()
```

AST · строки 2827–2841

```
2829 Если (SelectedSampleIndex != INDEX_NONE)
2831   Вызывает OnSampleRemoved.ExecuteIfBound(SelectedSampleIndex)
2833   Если (SelectedSampleIndex == HighlightedSampleIndex)
2835     Записывает в HighlightedSampleIndex значение INDEX_NONE
2836     Вызывает ResetToolTip()
2839   Записывает в SelectedSampleIndex значение INDEX_NONE
```

<a id="sym-1072175"></a>

## SBlendSpaceGridWidget::OnBlendSampleCut

Source/Editor/Persona/Private/SAnimationBlendSpaceGridWidget.cpp, строка 2843 · function

```
void SBlendSpaceGridWidget::OnBlendSampleCut()
```

AST · строки 2843–2850

```
2845 Если (BlendSpaceBase.Get()->IsValidBlendSampleIndex(SelectedSampleIndex))
2847   Вызывает OnBlendSampleCopy()
2848   Вызывает OnSampleRemoved.ExecuteIfBound(SelectedSampleIndex)
```

<a id="sym-1072176"></a>

## SBlendSpaceGridWidget::OnBlendSampleCopy

Source/Editor/Persona/Private/SAnimationBlendSpaceGridWidget.cpp, строка 2852 · function

```
void SBlendSpaceGridWidget::OnBlendSampleCopy()
```

AST · строки 2852–2901

```
2854 Операция — typedef TJsonWriter<TCHAR, TPrettyJsonPrintPolicy<TCHAR>> FStringWriter;
2855 Операция — typedef TJsonWriterFactory<TCHAR, TPrettyJsonPrintPolicy<TCHAR>> FStringWriterFactory;
2856 Объявляет — TSharedRef<FJsonObject> RootJsonObject = MakeShareable(new FJsonObject());
2858 Объявляет — const UBlendSpace* BlendSpace = BlendSpaceBase.Get();
2859 Если (!BlendSpace->IsValidBlendSampleIndex(SelectedSampleIndex))
2861   Завершает вызов без значения
2864 Если (BlendSpace->IsAsset())
2866   Объявляет — FBlendSample SampleToCopy = BlendSpace->GetBlendSample(SelectedSampleIndex);
2867   Вызывает FJsonObjectConverter::UStructToJsonObject(FBlendSample::StaticStruct(), &SampleToCopy, RootJsonObject, 0 /* CheckFlags */, 0 /* SkipFlags */)
2869 Иначе
2871   Объявляет — UBlendSpaceGraph* BlendSpaceGraph = CastChecked<UBlendSpaceGraph>(BlendSpace->GetOuter());
2872   Объявляет — UAnimGraphNode_BlendSpaceGraphBase* BlendSpaceNode = CastChecked<UAnimGraphNode_BlendSpaceGraphBase>(BlendSpaceGraph->GetOuter());
2873   Объявляет — UAnimationBlendSpaceSampleGraph* GraphSampleToCopy = CastChecked<UAnimationBlendSpaceSampleGraph>(BlendSpaceNode->GetGraphs()[SelectedSampleIndex]);
2875   Объявляет — TSet<UObject*> NodesSet;
2876   Перебор — for (TObjectPtr<UEdGraphNode>& Node : GraphSampleToCopy->Nodes)
2878     Вызывает NodesSet.Add(Node)
2881   Объявляет — FStringOutputDevice NodesString;
2882   Вызывает FEdGraphUtilities::ExportNodesToText(NodesSet, NodesString)
2883   Вызывает RootJsonObject->SetField(TEXT("Nodes"), MakeShared<FJsonValueString>(NodesString))
2887   Объявляет — UEdGraphPin* ResultNodePosePin = GraphSampleToCopy->ResultNode->FindPinChecked(TEXT("Result"), EEdGraphPinDirection::EGPD_Input);
2888   Если (ResultNodePosePin->LinkedTo.Num() == 1)
2890     Объявляет — UEdGraphPin* ConnectedNodePosePin = ResultNodePosePin->LinkedTo[0];
2891     Объявляет — UEdGraphNode* OwningNode = ConnectedNodePosePin->GetOwningNode();
2892     Вызывает RootJsonObject->SetField(TEXT("NodeConnectedToResult"), MakeShared<FJsonValueString>(OwningNode->NodeGuid.ToString()))
2896 Объявляет — FString SerializedStr;
2897 Объявляет — TSharedRef<FStringWriter> Writer = FStringWriterFactory::Create(&SerializedStr);
2898 Вызывает FJsonSerializer::Serialize(RootJsonObject, Writer)
2899 Записывает в SerializedStr значение *FString::Printf(TEXT("%s%s"), BlendSpace->IsAsset() ? *BlendSampleClipboardHeaderAsset : *BlendSampleClipboardHeaderGraph, *SerializedStr)
2900 Вызывает FPlatformApplicationMisc::ClipboardCopy(*SerializedStr)
```

<a id="sym-1072177"></a>

## SBlendSpaceGridWidget::OnBlendSamplePaste

Source/Editor/Persona/Private/SAnimationBlendSpaceGridWidget.cpp, строка 2903 · function

```
void SBlendSpaceGridWidget::OnBlendSamplePaste()
```

AST · строки 2903–2987

```
2905 Объявляет — FString PastedText;
2906 Вызывает FPlatformApplicationMisc::ClipboardPaste(PastedText)
2908 Вызывает check(OnSampleAdded.IsBound())
2910 Объявляет — const FVector SampleValue = ScreenPositionToSampleValue(LocalMousePosition, true);
2911 Объявляет — int32 NewSampleIndex = INDEX_NONE;
2913 Если (BlendSpaceBase.Get()->IsAsset())
2915   Вызывает check(PastedText.StartsWith(BlendSampleClipboardHeaderAsset))
2916   Вызывает PastedText.RightChopInline(BlendSampleClipboardHeaderAsset.Len())
2918   Объявляет — TSharedPtr<FJsonObject> RootJsonObject;
2919   Объявляет — TSharedRef<TJsonReader<>> Reader = TJsonReaderFactory<>::Create(PastedText);
2920   Если (!FJsonSerializer::Deserialize(Reader, RootJsonObject))
2922     Завершает вызов без значения
2925   Объявляет — FBlendSample SampleToPaste;
2926   Если (FJsonObjectConverter::JsonObjectToUStruct(RootJsonObject.ToSharedRef(), FBlendSample::StaticStruct(), &SampleToPaste, 0 /* CheckFlags */, 0 /* SkipFlags */))
2928     Объявляет — const FScopedTransaction Transaction(LOCTEXT("PasteBlendSpaceSample", "Paste Blend Space Sample"));
2929     Записывает в NewSampleIndex значение OnSampleAdded.Execute(SampleToPaste.Animation, SampleValue, false)
2932 Иначе
2934   Вызывает check(PastedText.StartsWith(BlendSampleClipboardHeaderGraph))
2935   Вызывает PastedText.RightChopInline(BlendSampleClipboardHeaderGraph.Len())
2937   Объявляет — TSharedPtr<FJsonObject> RootJsonObject;
2938   Объявляет — TSharedRef<TJsonReader<>> Reader = TJsonReaderFactory<>::Create(PastedText);
2939   Если (!FJsonSerializer::Deserialize(Reader, RootJsonObject))
2941     Завершает вызов без значения
2944   Вызывает check(RootJsonObject->HasField(TEXT("Nodes")))
2946   Объявляет — const FScopedTransaction Transaction(LOCTEXT("PasteBlendSpaceSample", "Paste Blend Space Sample"));
2948   Объявляет — UBlendSpaceGraph* BlendSpaceGraph = CastChecked<UBlendSpaceGraph>(BlendSpaceBase.Get()->GetOuter());
2949   Объявляет — UAnimGraphNode_BlendSpaceGraphBase* BlendSpaceNode = CastChecked<UAnimGraphNode_BlendSpaceGraphBase>(BlendSpaceGraph->GetOuter());
2950   Объявляет — UAnimationBlendSpaceSampleGraph* DestinationGraph = nullptr;
2951   Записывает в NewSampleIndex значение OnSampleAdded.Execute(nullptr, SampleValue, false)
2952   Записывает в DestinationGraph значение CastChecked<UAnimationBlendSpaceSampleGraph>(BlendSpaceNode->GetGraphs()[NewSampleIndex])
2954   Объявляет — FString NodesSetString = RootJsonObject->GetStringField(TEXT("Nodes"));
2955   Объявляет — TSet<UEdGraphNode*> ImportedNodes;
2956   Вызывает FEdGraphUtilities::ImportNodesFromText(DestinationGraph, NodesSetString, ImportedNodes)
2959   Если (RootJsonObject->HasField(TEXT("NodeConnectedToResult")))
2961     Объявляет — FString NodeConnectedToResult = RootJsonObject->GetStringField(TEXT("NodeConnectedToResult"));
2962     Объявляет — FGuid ResultNodeGuid(NodeConnectedToResult);
2964     Объявляет — UEdGraphPin* ResultNodePosePin = DestinationGraph->ResultNode->FindPinChecked(TEXT("Result"), EEdGraphPinDirection::EGPD_Input);
2965     Вызывает check(ResultNodePosePin->LinkedTo.Num() == 0)
2966     Перебор — for (UEdGraphNode* Node : ImportedNodes)
2968       Если (Node->NodeGuid == ResultNodeGuid)
2970         Объявляет — UEdGraphPin* PosePin = Node->FindPinChecked(TEXT("Pose"), EEdGraphPinDirection::EGPD_Output);
2971         Вызывает check(PosePin->LinkedTo.Num() == 0)
2973         Вызывает PosePin->MakeLinkTo(ResultNodePosePin)
2974         Выходит из ближайшего цикла или switch — break;
2979   Перебор — for (UEdGraphNode* ImportedNode : ImportedNodes)
2981     Вызывает ImportedNode->CreateNewGuid()
2985 Записывает в SelectedSampleIndex значение NewSampleIndex
2986 Записывает в HighlightedSampleIndex значение INDEX_NONE
```

<a id="sym-1072178"></a>

## DECLARE_DELEGATE_ThreeParams

Source/Editor/Persona/Private/SAnimationBlendSpaceGridWidget.h, строка 26 · prototype

```
DECLARE_DELEGATE_ThreeParams(FOnSampleMoved,const int32,const FVector &,bool)
```

Явное объявление · строки 26–26

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnSampleMoved,const int32,const FVector &,bool). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:66  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type))
```

<a id="sym-1072179"></a>

## DECLARE_DELEGATE_TwoParams

Source/Editor/Persona/Private/SAnimationBlendSpaceGridWidget.h, строка 27 · prototype

```
DECLARE_DELEGATE_TwoParams(FOnSampleAnimationChanged,UAnimSequence *,const FVector &)
```

Явное объявление · строки 27–27

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnSampleAnimationChanged,UAnimSequence *,const FVector &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-1072180"></a>

## SBlendSpaceGridWidget::SLATE_BEGIN_ARGS

Source/Editor/Persona/Private/SAnimationBlendSpaceGridWidget.h, строка 34 · function

```
SBlendSpaceGridWidget::SLATE_BEGIN_ARGS(SBlendSpaceGridWidget)
```

AST · строки 34–41

```
35 Инициализирует — : _BlendSpaceBase(nullptr) , _NotifyHook(nullptr) , _ReadOnly(false) , _ShowAxisLabels(true) , _ShowSettingsButtons(true) , _StatusBarName(TEXT("AssetEditor.AnimationEditor.MainMenu"))
41 Пустое тело функции.
```

<a id="sym-1072181"></a>

## SBlendSpaceGridWidget::~SBlendSpaceGridWidget

Source/Editor/Persona/Private/SAnimationBlendSpaceGridWidget.h, строка 91 · prototype

```
SBlendSpaceGridWidget::~SBlendSpaceGridWidget()
```

[Разбор связанной реализации](symbols-1073.md#sym-1072080)

<a id="sym-1072182"></a>

## SBlendSpaceGridWidget::Construct

Source/Editor/Persona/Private/SAnimationBlendSpaceGridWidget.h, строка 98 · prototype

```
void SBlendSpaceGridWidget::Construct(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-1073.md#sym-1072074)

Комментарий исходника

```
Construct this widget

@param	InArgs	The declaration data for this widget
```

<a id="sym-1072183"></a>

## SBlendSpaceGridWidget::OnPaint

Source/Editor/Persona/Private/SAnimationBlendSpaceGridWidget.h, строка 101 · prototype

```
int32 SBlendSpaceGridWidget::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

[Разбор связанной реализации](symbols-1073.md#sym-1072083)

Комментарий исходника

```
SWidget Interface
```

<a id="sym-1072184"></a>

## SBlendSpaceGridWidget::OnDragEnter

Source/Editor/Persona/Private/SAnimationBlendSpaceGridWidget.h, строка 102 · prototype

```
void SBlendSpaceGridWidget::OnDragEnter(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-1073.md#sym-1072093)

<a id="sym-1072185"></a>

## SBlendSpaceGridWidget::OnDragOver

Source/Editor/Persona/Private/SAnimationBlendSpaceGridWidget.h, строка 103 · prototype

```
FReply SBlendSpaceGridWidget::OnDragOver(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-1073.md#sym-1072094)

<a id="sym-1072186"></a>

## SBlendSpaceGridWidget::OnDragLeave

Source/Editor/Persona/Private/SAnimationBlendSpaceGridWidget.h, строка 104 · prototype

```
void SBlendSpaceGridWidget::OnDragLeave(const FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-1073.md#sym-1072095)

<a id="sym-1072187"></a>

## SBlendSpaceGridWidget::OnDrop

Source/Editor/Persona/Private/SAnimationBlendSpaceGridWidget.h, строка 105 · prototype

```
FReply SBlendSpaceGridWidget::OnDrop(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-1073.md#sym-1072092)

<a id="sym-1072188"></a>

## SBlendSpaceGridWidget::OnMouseButtonUp

Source/Editor/Persona/Private/SAnimationBlendSpaceGridWidget.h, строка 106 · prototype

```
FReply SBlendSpaceGridWidget::OnMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1073.md#sym-1072096)

<a id="sym-1072189"></a>

## SBlendSpaceGridWidget::OnMouseButtonDown

Source/Editor/Persona/Private/SAnimationBlendSpaceGridWidget.h, строка 107 · prototype

```
FReply SBlendSpaceGridWidget::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1073.md#sym-1072097)

<a id="sym-1072190"></a>

## SBlendSpaceGridWidget::OnMouseButtonDoubleClick

Source/Editor/Persona/Private/SAnimationBlendSpaceGridWidget.h, строка 108 · prototype

```
FReply SBlendSpaceGridWidget::OnMouseButtonDoubleClick(const FGeometry & InMyGeometry,const FPointerEvent & InMouseEvent)
```

[Разбор связанной реализации](symbols-1073.md#sym-1072098)

<a id="sym-1072191"></a>

## SBlendSpaceGridWidget::OnMouseMove

Source/Editor/Persona/Private/SAnimationBlendSpaceGridWidget.h, строка 109 · prototype

```
FReply SBlendSpaceGridWidget::OnMouseMove(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1073.md#sym-1072099)

<a id="sym-1072192"></a>

## SBlendSpaceGridWidget::OnKeyDown

Source/Editor/Persona/Private/SAnimationBlendSpaceGridWidget.h, строка 110 · prototype

```
FReply SBlendSpaceGridWidget::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

[Разбор связанной реализации](symbols-1073.md#sym-1072102)

<a id="sym-1072193"></a>

## SBlendSpaceGridWidget::OnKeyUp

Source/Editor/Persona/Private/SAnimationBlendSpaceGridWidget.h, строка 111 · prototype

```
FReply SBlendSpaceGridWidget::OnKeyUp(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

[Разбор связанной реализации](symbols-1073.md#sym-1072103)

<a id="sym-1072194"></a>

## SBlendSpaceGridWidget::OnMouseEnter

Source/Editor/Persona/Private/SAnimationBlendSpaceGridWidget.h, строка 112 · prototype

```
void SBlendSpaceGridWidget::OnMouseEnter(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1073.md#sym-1072158)

<a id="sym-1072195"></a>

## SBlendSpaceGridWidget::OnMouseLeave

Source/Editor/Persona/Private/SAnimationBlendSpaceGridWidget.h, строка 113 · prototype

```
void SBlendSpaceGridWidget::OnMouseLeave(const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1073.md#sym-1072159)

<a id="sym-1072196"></a>

## SBlendSpaceGridWidget::OnFocusLost

Source/Editor/Persona/Private/SAnimationBlendSpaceGridWidget.h, строка 114 · prototype

```
void SBlendSpaceGridWidget::OnFocusLost(const FFocusEvent & InFocusEvent)
```

[Разбор связанной реализации](symbols-1073.md#sym-1072160)

<a id="sym-1072197"></a>

## SBlendSpaceGridWidget::Tick

Source/Editor/Persona/Private/SAnimationBlendSpaceGridWidget.h, строка 115 · prototype

```
void SBlendSpaceGridWidget::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-1073.md#sym-1072162)

<a id="sym-1072198"></a>

## SBlendSpaceGridWidget::SupportsKeyboardFocus

Source/Editor/Persona/Private/SAnimationBlendSpaceGridWidget.h, строка 116 · prototype

```
bool SBlendSpaceGridWidget::SupportsKeyboardFocus() const
```

[Разбор связанной реализации](symbols-1073.md#sym-1072161)

<a id="sym-1072199"></a>

## SBlendSpaceGridWidget::GetPreviewPosition

Source/Editor/Persona/Private/SAnimationBlendSpaceGridWidget.h, строка 120 · prototype

```
const FVector SBlendSpaceGridWidget::GetPreviewPosition() const
```

[Разбор связанной реализации](symbols-1073.md#sym-1072163)

Комментарий исходника

```
Returns the sample value for previewing the blend space
```

<a id="sym-1072200"></a>

## SBlendSpaceGridWidget::SetPreviewingState

Source/Editor/Persona/Private/SAnimationBlendSpaceGridWidget.h, строка 123 · prototype

```
void SBlendSpaceGridWidget::SetPreviewingState(const FVector & InPosition,const FVector & InFilteredPosition)
```

[Разбор связанной реализации](symbols-1073.md#sym-1072164)

Комментарий исходника

```
Records the state of the blend space being used for previewing so it can be displayed
```

<a id="sym-1072201"></a>

## SBlendSpaceGridWidget::IsPreviewing

Source/Editor/Persona/Private/SAnimationBlendSpaceGridWidget.h, строка 126 · prototype

```
const bool SBlendSpaceGridWidget::IsPreviewing() const
```

[Разбор связанной реализации](symbols-1073.md#sym-1072169)

Комментарий исходника

```
Flag whether or not the user is actively previewing the blend space (moving the sample value)
```

<a id="sym-1072202"></a>

## SBlendSpaceGridWidget::GetSelectedSampleIndex

Source/Editor/Persona/Private/SAnimationBlendSpaceGridWidget.h, строка 128 · function

```
int32 SBlendSpaceGridWidget::GetSelectedSampleIndex() const
```

AST · строки 128–128

```
128 Возвращает SelectedSampleIndex
```

<a id="sym-1072203"></a>

## SBlendSpaceGridWidget::InvalidateCachedData

Source/Editor/Persona/Private/SAnimationBlendSpaceGridWidget.h, строка 130 · prototype

```
void SBlendSpaceGridWidget::InvalidateCachedData()
```

[Разбор связанной реализации](symbols-1073.md#sym-1072165)

<a id="sym-1072204"></a>

## SBlendSpaceGridWidget::InvalidateState

Source/Editor/Persona/Private/SAnimationBlendSpaceGridWidget.h, строка 131 · prototype

```
void SBlendSpaceGridWidget::InvalidateState()
```

[Разбор связанной реализации](symbols-1073.md#sym-1072166)

<a id="sym-1072205"></a>

## SBlendSpaceGridWidget::PaintBackgroundAndGrid

Source/Editor/Persona/Private/SAnimationBlendSpaceGridWidget.h, строка 134 · prototype

```
void SBlendSpaceGridWidget::PaintBackgroundAndGrid(const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 & DrawLayerId) const
```

[Разбор связанной реализации](symbols-1073.md#sym-1072084)

Комментарий исходника

```
Drawing functionality for grid, legend, key and triangulation *
```

<a id="sym-1072206"></a>

## SBlendSpaceGridWidget::PaintSampleKeys

Source/Editor/Persona/Private/SAnimationBlendSpaceGridWidget.h, строка 135 · prototype

```
void SBlendSpaceGridWidget::PaintSampleKeys(const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 & DrawLayerId) const
```

[Разбор связанной реализации](symbols-1073.md#sym-1072086)

<a id="sym-1072207"></a>

## SBlendSpaceGridWidget::PaintAxisText

Source/Editor/Persona/Private/SAnimationBlendSpaceGridWidget.h, строка 136 · prototype

```
void SBlendSpaceGridWidget::PaintAxisText(const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 & DrawLayerId) const
```

[Разбор связанной реализации](symbols-1073.md#sym-1072087)

<a id="sym-1072208"></a>

## SBlendSpaceGridWidget::PaintTriangulation

Source/Editor/Persona/Private/SAnimationBlendSpaceGridWidget.h, строка 137 · prototype

```
void SBlendSpaceGridWidget::PaintTriangulation(const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 & DrawLayerId) const
```

[Разбор связанной реализации](symbols-1073.md#sym-1072089)

<a id="sym-1072209"></a>

## SBlendSpaceGridWidget::PaintAnimationNames

Source/Editor/Persona/Private/SAnimationBlendSpaceGridWidget.h, строка 138 · prototype

```
void SBlendSpaceGridWidget::PaintAnimationNames(const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 & DrawLayerId) const
```

[Разбор связанной реализации](symbols-1073.md#sym-1072091)

<a id="sym-1072210"></a>

## SBlendSpaceGridWidget::PaintGridSampleWeights

Source/Editor/Persona/Private/SAnimationBlendSpaceGridWidget.h, строка 139 · prototype

```
void SBlendSpaceGridWidget::PaintGridSampleWeights(const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 & DrawLayerId) const
```

[Разбор связанной реализации](symbols-1073.md#sym-1072088)

<a id="sym-1072211"></a>

## SBlendSpaceGridWidget::IsValidDragDropOperation

Source/Editor/Persona/Private/SAnimationBlendSpaceGridWidget.h, строка 142 · prototype

```
const bool SBlendSpaceGridWidget::IsValidDragDropOperation(const FDragDropEvent & DragDropEvent,FText & InvalidOperationText)
```

[Разбор связанной реализации](symbols-1073.md#sym-1072167)

Комментарий исходника

```
Validation for drag and drop operation, will populate InvalidOperationText and return false in case it is invalid
```

<a id="sym-1072212"></a>

## SBlendSpaceGridWidget::ValidateAnimationSequence

Source/Editor/Persona/Private/SAnimationBlendSpaceGridWidget.h, строка 145 · prototype

```
bool SBlendSpaceGridWidget::ValidateAnimationSequence(const UAnimSequence * AnimationSequence,FText & InvalidOperationText) const
```

[Разбор связанной реализации](symbols-1073.md#sym-1072168)

Комментарий исходника

```
Validation functionality for the given animation sequence, will populate InvalidOperationText and return false in case it is invalid
```

<a id="sym-1072213"></a>

## SBlendSpaceGridWidget::StartPreviewing

Source/Editor/Persona/Private/SAnimationBlendSpaceGridWidget.h, строка 148 · prototype

```
void SBlendSpaceGridWidget::StartPreviewing()
```

[Разбор связанной реализации](symbols-1073.md#sym-1072127)

Комментарий исходника

```
Preview toggling
```

<a id="sym-1072214"></a>

## SBlendSpaceGridWidget::StopPreviewing

Source/Editor/Persona/Private/SAnimationBlendSpaceGridWidget.h, строка 149 · prototype

```
void SBlendSpaceGridWidget::StopPreviewing()
```

[Разбор связанной реализации](symbols-1073.md#sym-1072128)

<a id="sym-1072215"></a>

## SBlendSpaceGridWidget::MakeViewContextMenuEntries

Source/Editor/Persona/Private/SAnimationBlendSpaceGridWidget.h, строка 152 · prototype

```
void SBlendSpaceGridWidget::MakeViewContextMenuEntries(FMenuBuilder & InMenuBuilder)
```

[Разбор связанной реализации](symbols-1073.md#sym-1072104)

Комментарий исходника

```
Common view options for the context menus
```

<a id="sym-1072216"></a>

## SBlendSpaceGridWidget::CreateBlendSampleContextMenu

Source/Editor/Persona/Private/SAnimationBlendSpaceGridWidget.h, строка 155 · prototype

```
TSharedPtr<SWidget> SBlendSpaceGridWidget::CreateBlendSampleContextMenu()
```

[Разбор связанной реализации](symbols-1073.md#sym-1072113)

Комментарий исходника

```
Blend sample context menu creation
```

<a id="sym-1072217"></a>

## SBlendSpaceGridWidget::CreateNewBlendSampleContextMenu

Source/Editor/Persona/Private/SAnimationBlendSpaceGridWidget.h, строка 158 · prototype

```
TSharedPtr<SWidget> SBlendSpaceGridWidget::CreateNewBlendSampleContextMenu(const FVector2D & InMousePosition)
```

[Разбор связанной реализации](symbols-1073.md#sym-1072114)

Комментарий исходника

```
Create a new blend sample via the context menu
```

<a id="sym-1072218"></a>

## SBlendSpaceGridWidget::CreateGridEntryBox

Source/Editor/Persona/Private/SAnimationBlendSpaceGridWidget.h, строка 161 · prototype

```
TSharedPtr<SWidget> SBlendSpaceGridWidget::CreateGridEntryBox(const int32 BoxIndex,const bool bShowLabel)
```

[Разбор связанной реализации](symbols-1073.md#sym-1072081)

Комментарий исходника

```
Construct the grid widget to change the grid position for the selected sample
```

<a id="sym-1072219"></a>

## SBlendSpaceGridWidget::ProcessClick

Source/Editor/Persona/Private/SAnimationBlendSpaceGridWidget.h, строка 164 · prototype

```
FReply SBlendSpaceGridWidget::ProcessClick(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1073.md#sym-1072100)

Комментарий исходника

```
Handles a mouse click operation on mouse up
```

<a id="sym-1072220"></a>

## SBlendSpaceGridWidget::ToggleTriangulationVisibility

Source/Editor/Persona/Private/SAnimationBlendSpaceGridWidget.h, строка 166 · prototype

```
FReply SBlendSpaceGridWidget::ToggleTriangulationVisibility()
```

[Разбор связанной реализации](symbols-1073.md#sym-1072116)

Комментарий исходника

```
Toggle for drawing the triangulation (only available for 2D blendspace)
```

<a id="sym-1072221"></a>

## SBlendSpaceGridWidget::GetTriangulationButtonVisibility

Source/Editor/Persona/Private/SAnimationBlendSpaceGridWidget.h, строка 168 · prototype

```
EVisibility SBlendSpaceGridWidget::GetTriangulationButtonVisibility() const
```

[Разбор связанной реализации](symbols-1073.md#sym-1072150)

Комментарий исходника

```
Returns whether or not the triangulation button should be visible, see above
```

<a id="sym-1072222"></a>

## SBlendSpaceGridWidget::GetAnimationNamesButtonVisibility

Source/Editor/Persona/Private/SAnimationBlendSpaceGridWidget.h, строка 170 · prototype

```
EVisibility SBlendSpaceGridWidget::GetAnimationNamesButtonVisibility() const
```

[Разбор связанной реализации](symbols-1073.md#sym-1072151)

Комментарий исходника

```
Returns whether or not the animation names button should be visible
```

<a id="sym-1072223"></a>

## SBlendSpaceGridWidget::ToggleFittingType

Source/Editor/Persona/Private/SAnimationBlendSpaceGridWidget.h, строка 172 · prototype

```
FReply SBlendSpaceGridWidget::ToggleFittingType()
```

[Разбор связанной реализации](symbols-1073.md#sym-1072152)

Комментарий исходника

```
Toggle for how the grid area is determined (only available for 2D blendspace)
```

<a id="sym-1072224"></a>

## SBlendSpaceGridWidget::GetFittingButtonVisibility

Source/Editor/Persona/Private/SAnimationBlendSpaceGridWidget.h, строка 174 · prototype

```
EVisibility SBlendSpaceGridWidget::GetFittingButtonVisibility() const
```

[Разбор связанной реализации](symbols-1073.md#sym-1072156)

Комментарий исходника

```
Returns whether or not the fitting button should be visible
```

<a id="sym-1072225"></a>

## SBlendSpaceGridWidget::UpdateGridRatioMargin

Source/Editor/Persona/Private/SAnimationBlendSpaceGridWidget.h, строка 176 · prototype

```
void SBlendSpaceGridWidget::UpdateGridRatioMargin(const FVector2D & GeometrySize)
```

[Разбор связанной реализации](symbols-1073.md#sym-1072154)

Комментарий исходника

```
Calculates a margin offset according to whether or not we should take into account the largest axis when creating the grid area
```

<a id="sym-1072226"></a>

## SBlendSpaceGridWidget::GetFittingTypeButtonToolTipText

Source/Editor/Persona/Private/SAnimationBlendSpaceGridWidget.h, строка 177 · prototype

```
FText SBlendSpaceGridWidget::GetFittingTypeButtonToolTipText() const
```

[Разбор связанной реализации](symbols-1073.md#sym-1072155)

<a id="sym-1072227"></a>

## SBlendSpaceGridWidget::ToggleShowAnimationNames

Source/Editor/Persona/Private/SAnimationBlendSpaceGridWidget.h, строка 179 · prototype

```
FReply SBlendSpaceGridWidget::ToggleShowAnimationNames()
```

[Разбор связанной реализации](symbols-1073.md#sym-1072153)

Комментарий исходника

```
Toggles the animation labels being shown
```

<a id="sym-1072228"></a>

## SBlendSpaceGridWidget::CalculateGridPoints

Source/Editor/Persona/Private/SAnimationBlendSpaceGridWidget.h, строка 182 · prototype

```
void SBlendSpaceGridWidget::CalculateGridPoints()
```

[Разбор связанной реализации](symbols-1073.md#sym-1072117)

Комментарий исходника

```
Calculates the screen space grid points
```

<a id="sym-1072229"></a>

## SBlendSpaceGridWidget::SnapScreenPositionToGrid

Source/Editor/Persona/Private/SAnimationBlendSpaceGridWidget.h, строка 184 · prototype

```
const FVector2D SBlendSpaceGridWidget::SnapScreenPositionToGrid(const FVector2D & InPosition,bool ForceSnap) const
```

[Разбор связанной реализации](symbols-1073.md#sym-1072118)

Комментарий исходника

```
Snaps the given screen position to the closest grid point
```

<a id="sym-1072230"></a>

## SBlendSpaceGridWidget::ScreenPositionToSampleValueWithSnapping

Source/Editor/Persona/Private/SAnimationBlendSpaceGridWidget.h, строка 186 · prototype

```
const FVector SBlendSpaceGridWidget::ScreenPositionToSampleValueWithSnapping(const FVector2D & InPosition,bool bForceSnap) const
```

[Разбор связанной реализации](symbols-1073.md#sym-1072119)

Комментарий исходника

```
Snaps the given screen position to the sample value on the grid
```

<a id="sym-1072231"></a>

## SBlendSpaceGridWidget::FindClosestGridPointIndexFromScreenPosition

Source/Editor/Persona/Private/SAnimationBlendSpaceGridWidget.h, строка 188 · prototype

```
int32 SBlendSpaceGridWidget::FindClosestGridPointIndexFromScreenPosition(const FVector2D & InPosition) const
```

[Разбор связанной реализации](symbols-1073.md#sym-1072120)

Комментарий исходника

```
Returns the index of the closest grid point to the given mouse position
```

<a id="sym-1072232"></a>

## SBlendSpaceGridWidget::SampleValueToScreenPosition

Source/Editor/Persona/Private/SAnimationBlendSpaceGridWidget.h, строка 190 · prototype

```
const FVector2D SBlendSpaceGridWidget::SampleValueToScreenPosition(const FVector & SampleValue) const
```

[Разбор связанной реализации](symbols-1073.md#sym-1072122)

Комментарий исходника

```
Converts the given sample value to a screen space position
```

<a id="sym-1072233"></a>

## SBlendSpaceGridWidget::SampleValueToNormalizedPosition

Source/Editor/Persona/Private/SAnimationBlendSpaceGridWidget.h, строка 192 · prototype

```
const FVector2D SBlendSpaceGridWidget::SampleValueToNormalizedPosition(const FVector & SampleValue) const
```

[Разбор связанной реализации](symbols-1073.md#sym-1072121)

Комментарий исходника

```
Converts the given sample value to a normalized position (between 0 and 1)
```

<a id="sym-1072234"></a>

## SBlendSpaceGridWidget::ScreenPositionToSampleValue

Source/Editor/Persona/Private/SAnimationBlendSpaceGridWidget.h, строка 194 · prototype

```
const FVector SBlendSpaceGridWidget::ScreenPositionToSampleValue(const FVector2D & GridPosition,bool bClamp) const
```

[Разбор связанной реализации](symbols-1073.md#sym-1072123)

Комментарий исходника

```
Converts a screen space (grid) position to a sample value, with optional clamping
```

<a id="sym-1072235"></a>

## SBlendSpaceGridWidget::GetGridRectangleFromGeometry

Source/Editor/Persona/Private/SAnimationBlendSpaceGridWidget.h, строка 196 · prototype

```
const FSlateRect SBlendSpaceGridWidget::GetGridRectangleFromGeometry(const FGeometry & MyGeometry)
```

[Разбор связанной реализации](symbols-1073.md#sym-1072124)

Комментарий исходника

```
Returns the (calculated) grid rectangle given the supplied geometry, and calls UpdateGridRatioMargin
```

<a id="sym-1072236"></a>

## SBlendSpaceGridWidget::IsSampleValueWithinMouseRange

Source/Editor/Persona/Private/SAnimationBlendSpaceGridWidget.h, строка 198 · prototype

```
bool SBlendSpaceGridWidget::IsSampleValueWithinMouseRange(const FVector & SampleValue,float & OutDistance) const
```

[Разбор связанной реализации](symbols-1073.md#sym-1072125)

Комментарий исходника

```
Checks whether or not the blendspace sample value is within the range of the mouse position
```

<a id="sym-1072237"></a>

## SBlendSpaceGridWidget::GetClosestSamplePointIndexToMouse

Source/Editor/Persona/Private/SAnimationBlendSpaceGridWidget.h, строка 200 · prototype

```
int32 SBlendSpaceGridWidget::GetClosestSamplePointIndexToMouse() const
```

[Разбор связанной реализации](symbols-1073.md#sym-1072126)

Комментарий исходника

```
Get the sample index that most closely corresponds to the mouse position
```

<a id="sym-1072238"></a>

## SBlendSpaceGridWidget::ShowToolTip

Source/Editor/Persona/Private/SAnimationBlendSpaceGridWidget.h, строка 203 · prototype

```
void SBlendSpaceGridWidget::ShowToolTip()
```

[Разбор связанной реализации](symbols-1073.md#sym-1072137)

Комментарий исходника

```
Sets the tooltip instance on the underlying widget instance
```

<a id="sym-1072239"></a>

## SBlendSpaceGridWidget::ResetToolTip

Source/Editor/Persona/Private/SAnimationBlendSpaceGridWidget.h, строка 205 · prototype

```
void SBlendSpaceGridWidget::ResetToolTip()
```

[Разбор связанной реализации](symbols-1073.md#sym-1072138)

Комментарий исходника

```
Resets the tooltip instance on the underlying widget instance to nullptr
```

<a id="sym-1072240"></a>

## SBlendSpaceGridWidget::GetToolTipAnimationName

Source/Editor/Persona/Private/SAnimationBlendSpaceGridWidget.h, строка 207 · prototype

```
FText SBlendSpaceGridWidget::GetToolTipAnimationName() const
```

[Разбор связанной реализации](symbols-1073.md#sym-1072130)

Комментарий исходника

```
Tool tip text content getters
```

<a id="sym-1072241"></a>

## SBlendSpaceGridWidget::GetToolTipSampleValue

Source/Editor/Persona/Private/SAnimationBlendSpaceGridWidget.h, строка 208 · prototype

```
FText SBlendSpaceGridWidget::GetToolTipSampleValue() const
```

[Разбор связанной реализации](symbols-1073.md#sym-1072131)

<a id="sym-1072242"></a>

## SBlendSpaceGridWidget::GetToolTipSampleValidity

Source/Editor/Persona/Private/SAnimationBlendSpaceGridWidget.h, строка 209 · prototype

```
FText SBlendSpaceGridWidget::GetToolTipSampleValidity() const
```

[Разбор связанной реализации](symbols-1073.md#sym-1072129)

<a id="sym-1072243"></a>

## SBlendSpaceGridWidget::GetSampleErrorMessage

Source/Editor/Persona/Private/SAnimationBlendSpaceGridWidget.h, строка 210 · prototype

```
FText SBlendSpaceGridWidget::GetSampleErrorMessage(const struct FBlendSample & BlendSample) const
```

[Разбор связанной реализации](symbols-1073.md#sym-1072135)

<a id="sym-1072244"></a>

## SBlendSpaceGridWidget::GetInputBoxVisibility

Source/Editor/Persona/Private/SAnimationBlendSpaceGridWidget.h, строка 213 · prototype

```
EVisibility SBlendSpaceGridWidget::GetInputBoxVisibility(const int32 ParameterIndex) const
```

[Разбор связанной реализации](symbols-1073.md#sym-1072139)

Комментарий исходника

```
Functionality for the grid input box widgets (also used by FBlendSampleDetails)
```

<a id="sym-1072245"></a>

## SBlendSpaceGridWidget::GetInputBoxValue

Source/Editor/Persona/Private/SAnimationBlendSpaceGridWidget.h, строка 214 · prototype

```
TOptional<float> SBlendSpaceGridWidget::GetInputBoxValue(const int32 ParameterIndex) const
```

[Разбор связанной реализации](symbols-1073.md#sym-1072140)

<a id="sym-1072246"></a>

## SBlendSpaceGridWidget::GetInputBoxMinValue

Source/Editor/Persona/Private/SAnimationBlendSpaceGridWidget.h, строка 215 · prototype

```
TOptional<float> SBlendSpaceGridWidget::GetInputBoxMinValue(const int32 ParameterIndex) const
```

[Разбор связанной реализации](symbols-1073.md#sym-1072141)

<a id="sym-1072247"></a>

## SBlendSpaceGridWidget::GetInputBoxMaxValue

Source/Editor/Persona/Private/SAnimationBlendSpaceGridWidget.h, строка 216 · prototype

```
TOptional<float> SBlendSpaceGridWidget::GetInputBoxMaxValue(const int32 ParameterIndex) const
```

[Разбор связанной реализации](symbols-1073.md#sym-1072142)

<a id="sym-1072248"></a>

## SBlendSpaceGridWidget::GetInputBoxDelta

Source/Editor/Persona/Private/SAnimationBlendSpaceGridWidget.h, строка 217 · prototype

```
float SBlendSpaceGridWidget::GetInputBoxDelta(const int32 ParameterIndex) const
```

[Разбор связанной реализации](symbols-1073.md#sym-1072143)

<a id="sym-1072249"></a>

## SBlendSpaceGridWidget::OnInputBoxValueCommited

Source/Editor/Persona/Private/SAnimationBlendSpaceGridWidget.h, строка 218 · prototype

```
void SBlendSpaceGridWidget::OnInputBoxValueCommited(const float NewValue,ETextCommit::Type CommitType,const int32 ParameterIndex)
```

[Разбор связанной реализации](symbols-1073.md#sym-1072144)

<a id="sym-1072250"></a>

## SBlendSpaceGridWidget::OnInputBoxValueChanged

Source/Editor/Persona/Private/SAnimationBlendSpaceGridWidget.h, строка 219 · prototype

```
void SBlendSpaceGridWidget::OnInputBoxValueChanged(const float NewValue,const int32 ParameterIndex,bool bIsInteractive)
```

[Разбор связанной реализации](symbols-1073.md#sym-1072145)

<a id="sym-1072251"></a>

## SBlendSpaceGridWidget::OnInputSliderBegin

Source/Editor/Persona/Private/SAnimationBlendSpaceGridWidget.h, строка 220 · prototype

```
void SBlendSpaceGridWidget::OnInputSliderBegin(const int32 ParameterIndex)
```

[Разбор связанной реализации](symbols-1073.md#sym-1072146)

<a id="sym-1072252"></a>

## SBlendSpaceGridWidget::OnInputSliderEnd

Source/Editor/Persona/Private/SAnimationBlendSpaceGridWidget.h, строка 221 · prototype

```
void SBlendSpaceGridWidget::OnInputSliderEnd(const float NewValue,const int32 ParameterIndex)
```

[Разбор связанной реализации](symbols-1073.md#sym-1072147)

<a id="sym-1072253"></a>

## SBlendSpaceGridWidget::BindCommands

Source/Editor/Persona/Private/SAnimationBlendSpaceGridWidget.h, строка 224 · prototype

```
void SBlendSpaceGridWidget::BindCommands()
```

[Разбор связанной реализации](symbols-1073.md#sym-1072170)

Комментарий исходника

```
Binds commands to functions in this class
```

<a id="sym-1072254"></a>

## SBlendSpaceGridWidget::OnBlendSampleCut

Source/Editor/Persona/Private/SAnimationBlendSpaceGridWidget.h, строка 227 · prototype

```
void SBlendSpaceGridWidget::OnBlendSampleCut()
```

[Разбор связанной реализации](symbols-1073.md#sym-1072175)

Комментарий исходника

```
Handlers for blend sample actions
```

<a id="sym-1072255"></a>

## SBlendSpaceGridWidget::OnBlendSampleCopy

Source/Editor/Persona/Private/SAnimationBlendSpaceGridWidget.h, строка 228 · prototype

```
void SBlendSpaceGridWidget::OnBlendSampleCopy()
```

[Разбор связанной реализации](symbols-1073.md#sym-1072176)

<a id="sym-1072256"></a>

## SBlendSpaceGridWidget::OnBlendSamplePaste

Source/Editor/Persona/Private/SAnimationBlendSpaceGridWidget.h, строка 229 · prototype

```
void SBlendSpaceGridWidget::OnBlendSamplePaste()
```

[Разбор связанной реализации](symbols-1073.md#sym-1072177)

<a id="sym-1072257"></a>

## SBlendSpaceGridWidget::OnBlendSampleDelete

Source/Editor/Persona/Private/SAnimationBlendSpaceGridWidget.h, строка 230 · prototype

```
void SBlendSpaceGridWidget::OnBlendSampleDelete()
```

[Разбор связанной реализации](symbols-1073.md#sym-1072174)

<a id="sym-1072258"></a>

## SBlendSpaceGridWidget::CanBlendSampleCutCopy

Source/Editor/Persona/Private/SAnimationBlendSpaceGridWidget.h, строка 233 · prototype

```
bool SBlendSpaceGridWidget::CanBlendSampleCutCopy()
```

[Разбор связанной реализации](symbols-1073.md#sym-1072171)

Комментарий исходника

```
Returns whether or not the action is possible
```

<a id="sym-1072259"></a>

## SBlendSpaceGridWidget::CanBlendSamplePaste

Source/Editor/Persona/Private/SAnimationBlendSpaceGridWidget.h, строка 234 · prototype

```
bool SBlendSpaceGridWidget::CanBlendSamplePaste()
```

[Разбор связанной реализации](symbols-1073.md#sym-1072172)

<a id="sym-1072260"></a>

## SBlendSpaceGridWidget::CanBlendSampleDelete

Source/Editor/Persona/Private/SAnimationBlendSpaceGridWidget.h, строка 235 · prototype

```
bool SBlendSpaceGridWidget::CanBlendSampleDelete()
```

[Разбор связанной реализации](symbols-1073.md#sym-1072173)

<a id="sym-1072261"></a>

## SBlendSpaceGridWidget::GetSampleToolTipVisibility

Source/Editor/Persona/Private/SAnimationBlendSpaceGridWidget.h, строка 238 · prototype

```
EVisibility SBlendSpaceGridWidget::GetSampleToolTipVisibility() const
```

[Разбор связанной реализации](symbols-1073.md#sym-1072148)

Комментарий исходника

```
Returns whether or not the sample tool tips should be visible
```

<a id="sym-1072262"></a>

## SBlendSpaceGridWidget::GetPreviewToolTipVisibility

Source/Editor/Persona/Private/SAnimationBlendSpaceGridWidget.h, строка 239 · prototype

```
EVisibility SBlendSpaceGridWidget::GetPreviewToolTipVisibility() const
```

[Разбор связанной реализации](symbols-1073.md#sym-1072149)

<a id="sym-1072263"></a>

## SBlendSpaceGridWidget::UpdateCachedBlendParameterData

Source/Editor/Persona/Private/SAnimationBlendSpaceGridWidget.h, строка 242 · prototype

```
void SBlendSpaceGridWidget::UpdateCachedBlendParameterData()
```

[Разбор связанной реализации](symbols-1073.md#sym-1072157)

Комментарий исходника

```
Updates the cached blend parameter data
```

<a id="sym-1072264"></a>

## SBlendSpaceGridWidget::GetSampleName

Source/Editor/Persona/Private/SAnimationBlendSpaceGridWidget.h, строка 245 · prototype

```
FText SBlendSpaceGridWidget::GetSampleName(const FBlendSample & InBlendSample,int32 InSampleIndex) const
```

[Разбор связанной реализации](symbols-1073.md#sym-1072090)

Комментарий исходника

```
Gets the name to display for a sample
```

<a id="sym-1072265"></a>

## SBlendSpaceGridWidget::EnableStatusBarMessage

Source/Editor/Persona/Private/SAnimationBlendSpaceGridWidget.h, строка 248 · prototype

```
void SBlendSpaceGridWidget::EnableStatusBarMessage(bool bEnable)
```

[Разбор связанной реализации](symbols-1073.md#sym-1072133)

Комментарий исходника

```
Enable/disable the status bar message
```

<a id="sym-1072266"></a>

## SBlendSpaceGridWidget::GetSampleLookupWeight

Source/Editor/Persona/Private/SAnimationBlendSpaceGridWidget.h, строка 254 · prototype

```
float SBlendSpaceGridWidget::GetSampleLookupWeight(int32 SampleIndex) const
```

[Разбор связанной реализации](symbols-1073.md#sym-1072085)

Комментарий исходника

```
This returns the weight for this sample if a lookup was made on its position. Ideally this would be 1 
(and will be for triangulation). It will not always be so when using the grid.
```

<a id="sym-1072267"></a>

## SImportPathDialog::Construct

Source/Editor/Persona/Private/SAnimationDlgs.cpp, строка 25 · function

```
void SImportPathDialog::Construct(const FArguments & InArgs)
```

AST · строки 25–107

```
27 Записывает в AssetPath значение FText::FromString(FPackageName::GetLongPackagePath(InArgs._DefaultAssetPath.ToString()))
29 Если (AssetPath.IsEmpty())
31   Записывает в AssetPath значение LastUsedAssetPath
33 Иначе
35   Записывает в LastUsedAssetPath значение AssetPath
38 Объявляет — FPathPickerConfig PathPickerConfig;
39 Записывает в PathPickerConfig.DefaultPath значение AssetPath.ToString()
40 Записывает в PathPickerConfig.OnPathSelected значение FOnPathSelected::CreateSP(this, &SImportPathDialog::OnPathChange)
41 Записывает в PathPickerConfig.bAddDefaultPath значение true
43 Объявляет — FContentBrowserModule& ContentBrowserModule = FModuleManager::LoadModuleChecked<FContentBrowserModule>("ContentBrowser");
45 Вызывает SWindow::Construct(SWindow::FArguments() .Title(LOCTEXT("SImportPathDialog_Title", "Select folder to import to")) .SupportsMinimize(false) .SupportsMaximize(false) //.SizingRule( ESizingRule::Autosized ) .ClientSize(FVector2D(450, 450)) [ SNew(SVerticalBox) + SVerticalBox::Slot() // Add user input block .Padding(2) [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("ToolPanel.GroupBorder")) [ SNew(SVerticalBox) +SVerticalBox::Slot() .AutoHeight() [ SNew(STextBlock) .Text(LOCTEXT("SelectPath", "Select Path to create animation")) .Font(FCoreStyle::GetDefaultFontStyle("Regular", 14)) ] +SVerticalBox::Slot() .FillHeight(1) .Padding(3) [ ContentBrowserModule.Get().CreatePathPicker(PathPickerConfig) ] ] ] +SVerticalBox::Slot() .AutoHeight() .HAlign(HAlign_Right) .Padding(5) [ SNew(SUniformGridPanel) .SlotPadding(FAppStyle::GetMargin("StandardDialog.SlotPadding")) .MinDesiredSlotWidth(FAppStyle::GetFloat("StandardDialog.MinDesiredSlotWidth")) .MinDesiredSlotHeight(FAppStyle::GetFloat("StandardDialog.MinDesiredSlotHeight")) +SUniformGridPanel::Slot(0, 0) [ SNew(SButton) .HAlign(HAlign_Center) .ContentPadding(FAppStyle::GetMargin("StandardDialog.ContentPadding")) .Text(LOCTEXT("OK", "OK")) .OnClicked(this, &SImportPathDialog::OnButtonClick, EAppReturnType::Ok) .IsEnabled(this, &SImportPathDialog::IsOkButtonEnabled) ] +SUniformGridPanel::Slot(1, 0) [ SNew(SButton) .HAlign(HAlign_Center) .ContentPadding(FAppStyle::GetMargin("StandardDialog.ContentPadding")) .Text(LOCTEXT("Cancel", "Cancel")) .OnClicked(this, &SImportPathDialog::OnButtonClick, EAppReturnType::Cancel) ] ] ])
```

<a id="sym-1072268"></a>

## SImportPathDialog::OnPathChange

Source/Editor/Persona/Private/SAnimationDlgs.cpp, строка 109 · function

```
void SImportPathDialog::OnPathChange(const FString & NewPath)
```

AST · строки 109–113

```
111 Записывает в AssetPath значение FText::FromString(NewPath)
112 Записывает в LastUsedAssetPath значение AssetPath
```

<a id="sym-1072269"></a>

## SImportPathDialog::OnButtonClick

Source/Editor/Persona/Private/SAnimationDlgs.cpp, строка 115 · function

```
FReply SImportPathDialog::OnButtonClick(EAppReturnType::Type ButtonID)
```

AST · строки 115–121

```
117 Записывает в UserResponse значение ButtonID
118 Вызывает RequestDestroyWindow()
120 Возвращает FReply::Handled()
```

<a id="sym-1072270"></a>

## SImportPathDialog::IsOkButtonEnabled

Source/Editor/Persona/Private/SAnimationDlgs.cpp, строка 123 · function

```
bool SImportPathDialog::IsOkButtonEnabled() const
```

AST · строки 123–126

```
125 Возвращает !AssetPath.IsEmptyOrWhitespace()
```

<a id="sym-1072271"></a>

## SImportPathDialog::ShowModal

Source/Editor/Persona/Private/SAnimationDlgs.cpp, строка 128 · function

```
EAppReturnType::Type SImportPathDialog::ShowModal()
```

AST · строки 128–132

```
130 Вызывает GEditor->EditorAddModalWindow(SharedThis(this))
131 Возвращает UserResponse
```

<a id="sym-1072272"></a>

## SImportPathDialog::GetAssetPath

Source/Editor/Persona/Private/SAnimationDlgs.cpp, строка 134 · function

```
FString SImportPathDialog::GetAssetPath()
```

Возвращает результат AssetPath.ToString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 134–137

```
136 Возвращает AssetPath.ToString()
```

<a id="sym-1072273"></a>

## SImportPathDialog::SLATE_BEGIN_ARGS

Source/Editor/Persona/Private/SAnimationDlgs.h, строка 13 · function

```
SImportPathDialog::SLATE_BEGIN_ARGS(SImportPathDialog)
```

AST · строки 13–15

```
14 Пустое тело функции.
```

<a id="sym-1072274"></a>

## SImportPathDialog::SLATE_ARGUMENT

Source/Editor/Persona/Private/SAnimationDlgs.h, строка 17 · function

```
SImportPathDialog::SLATE_ARGUMENT(FText,DefaultAssetPath)
```

Границы Ctags · строки 17–23

```
22 Пустое тело функции.
```

<a id="sym-1072275"></a>

## SImportPathDialog::Construct

Source/Editor/Persona/Private/SAnimationDlgs.h, строка 25 · prototype

```
void SImportPathDialog::Construct(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-1073.md#sym-1072267)

<a id="sym-1072276"></a>

## SImportPathDialog::ShowModal

Source/Editor/Persona/Private/SAnimationDlgs.h, строка 29 · prototype

```
EAppReturnType::Type SImportPathDialog::ShowModal()
```

[Разбор связанной реализации](symbols-1073.md#sym-1072271)

Комментарий исходника

```
Displays the dialog in a blocking fashion
```

<a id="sym-1072277"></a>

## SImportPathDialog::GetAssetPath

Source/Editor/Persona/Private/SAnimationDlgs.h, строка 32 · prototype

```
FString SImportPathDialog::GetAssetPath()
```

[Разбор связанной реализации](symbols-1073.md#sym-1072272)

Комментарий исходника

```
Gets the resulting asset path
```

<a id="sym-1072278"></a>

## SImportPathDialog::OnPathChange

Source/Editor/Persona/Private/SAnimationDlgs.h, строка 35 · prototype

```
void SImportPathDialog::OnPathChange(const FString & NewPath)
```

[Разбор связанной реализации](symbols-1073.md#sym-1072268)

<a id="sym-1072279"></a>

## SImportPathDialog::OnButtonClick

Source/Editor/Persona/Private/SAnimationDlgs.h, строка 36 · prototype

```
FReply SImportPathDialog::OnButtonClick(EAppReturnType::Type ButtonID)
```

[Разбор связанной реализации](symbols-1073.md#sym-1072269)

<a id="sym-1072280"></a>

## SImportPathDialog::IsOkButtonEnabled

Source/Editor/Persona/Private/SAnimationDlgs.h, строка 37 · prototype

```
bool SImportPathDialog::IsOkButtonEnabled() const
```

[Разбор связанной реализации](symbols-1073.md#sym-1072270)

<a id="sym-1072281"></a>

## SAnimationEditorViewport::Construct

Source/Editor/Persona/Private/SAnimationEditorViewport.cpp, строка 60 · function

```
void SAnimationEditorViewport::Construct(const FArguments & InArgs,const FAnimationEditorViewportRequiredArgs & InRequiredArgs)
```

AST · строки 60–108

```
62 Записывает в PreviewScenePtr значение InRequiredArgs.PreviewScene
63 Записывает в TabBodyPtr значение InRequiredArgs.TabBody
64 Записывает в AssetEditorToolkitPtr значение InRequiredArgs.AssetEditorToolkit
65 Записывает в Extenders значение InArgs._Extenders
66 Записывает в ContextName значение InArgs._ContextName
67 Записывает в bShowShowMenu значение InArgs._ShowShowMenu
68 Записывает в bShowLODMenu значение InArgs._ShowLODMenu
69 Записывает в bShowPlaySpeedMenu значение InArgs._ShowPlaySpeedMenu
70 Записывает в bShowStats значение InArgs._ShowStats
71 Записывает в bShowFloorOptions значение InArgs._ShowFloorOptions
72 Записывает в bShowTurnTable значение InArgs._ShowTurnTable
73 Записывает в bShowPhysicsMenu значение InArgs._ShowPhysicsMenu
74 Записывает в ViewportIndex значение InRequiredArgs.ViewportIndex
76 Вызывает SEditorViewport::Construct( SEditorViewport::FArguments() .IsEnabled(FSlateApplication::Get().GetNormalExecutionAttribute()) .AddMetaData<FTagMetaData>(TEXT("Persona.Viewport")) )
82 Вызывает Client->VisibilityDelegate.BindSP(this, &SAnimationEditorViewport::IsVisible)
85 Объявляет — auto ScenePtr = PreviewScenePtr.Pin();
86 Если (ScenePtr.IsValid())
88   Объявляет — UWorld* World = ScenePtr->GetWorld();
89   Если (World != nullptr && GWorld != nullptr && GWorld->Scene != nullptr)
91     Вызывает World->ShaderPlatformChanged(GWorld->Scene->GetShaderPlatform())
95 Объявляет — UEditorEngine* Editor = (UEditorEngine*)GEngine;
96 Записывает в PreviewFeatureLevelChangedHandle значение Editor->OnPreviewShaderPlatformChanged().AddLambda( [PreviewScenePtrWeak = PreviewScenePtr](EShaderPlatform NewShaderPlatform) { if (TSharedPtr<IPersonaPreviewScene> ScenePtr = PreviewScenePtrWeak.Pin()) { UWorld* World = ScenePtr->GetWorld(); if (World != nullptr) { World->ShaderPlatformChanged(NewShaderPlatform); } } })
```

<a id="sym-1072282"></a>

## SAnimationEditorViewport::Construct::__anone2aec2770102

Source/Editor/Persona/Private/SAnimationEditorViewport.cpp, строка 98 · function

```
SAnimationEditorViewport::Construct::__anone2aec2770102(EShaderPlatform NewShaderPlatform)
```

Лямбда AST · строки 98–107

```
97 Захват лямбды — [PreviewScenePtrWeak = PreviewScenePtr]
99 Если (TSharedPtr<IPersonaPreviewScene> ScenePtr = PreviewScenePtrWeak.Pin())
101   Объявляет — UWorld* World = ScenePtr->GetWorld();
102   Если (World != nullptr)
104     Вызывает World->ShaderPlatformChanged(NewShaderPlatform)
```

<a id="sym-1072283"></a>

## SAnimationEditorViewport::~SAnimationEditorViewport

Source/Editor/Persona/Private/SAnimationEditorViewport.cpp, строка 110 · function

```
SAnimationEditorViewport::~SAnimationEditorViewport()
```

AST · строки 110–114

```
112 Объявляет — UEditorEngine* Editor = (UEditorEngine*)GEngine;
113 Вызывает Editor->OnPreviewShaderPlatformChanged().Remove(PreviewFeatureLevelChangedHandle)
```

<a id="sym-1072284"></a>

## SAnimationEditorViewport::PopulateViewportOverlays

Source/Editor/Persona/Private/SAnimationEditorViewport.cpp, строка 116 · function

```
void SAnimationEditorViewport::PopulateViewportOverlays(TSharedRef<SOverlay> Overlay)
```

AST · строки 116–167

```
118 Вызывает SEditorViewport::PopulateViewportOverlays(Overlay)
121 Операция — Overlay->AddSlot() .VAlign(VAlign_Bottom) .HAlign(HAlign_Right) .Padding(5.0f) [ BuildShaderPlatformWidget() ]
129 Если (TSharedPtr<SAnimationEditorViewportTabBody> ViewportTab = TabBodyPtr.Pin())
131   Объявляет — TSharedRef<SVerticalBox> VerticalBox = SNew(SVerticalBox);
134   Операция — Overlay->AddSlot() .VAlign(VAlign_Top) .HAlign(HAlign_Fill) [ VerticalBox ]
142   Если (TSharedPtr<IPinnedCommandList> PinnedCommands = ViewportTab->GetPinnedCommands())
145     Операция — VerticalBox->AddSlot() .AutoHeight() [ PinnedCommands.ToSharedRef() ]
154   Операция — VerticalBox->AddSlot() .AutoHeight() .Padding(FMargin(4.0f, 3.0f, 0.0f, 0.0f)) [ // Display text (e.g., item being previewed) SNew(SRichTextBlock) .Visibility(EVisibility::SelfHitTestInvisible) .DecoratorStyleSet(&FAppStyle::Get()) .Text(ViewportTab.Get(), &SAnimationEditorViewportTabBody::GetDisplayString) .TextStyle(&FAppStyle::Get().GetWidgetStyle<FTextBlockStyle>("AnimViewport.MessageText")) ]
```

<a id="sym-1072285"></a>

## SAnimationEditorViewport::MakeEditorViewportClient

Source/Editor/Persona/Private/SAnimationEditorViewport.cpp, строка 169 · function

```
TSharedRef<FEditorViewportClient> SAnimationEditorViewport::MakeEditorViewportClient()
```

AST · строки 169–191

```
171 Объявляет — using namespace EditorViewportDefs;
174 Записывает в LevelViewportClient значение MakeShareable(new FAnimationViewportClient(PreviewScenePtr.Pin().ToSharedRef(), SharedThis(this), AssetEditorToolkitPtr.Pin().ToSharedRef(), ViewportIndex, bShowStats))
177 Вызывает LevelViewportClient->Initialize()
179 Записывает в LevelViewportClient->ViewportType значение LVT_Perspective
180 Записывает в LevelViewportClient->bSetListenerPosition значение false
182 Объявляет — const bool bUsingLUFCoordinateSysem = AxisDisplayInfo::GetAxisDisplayCoordinateSystem() == EAxisList::LeftUpForward;
184 Объявляет — FVector LocalViewLocation = FVector(DefaultPerspectiveViewLocation.X, (bUsingLUFCoordinateSysem ? -DefaultPerspectiveViewLocation.Y : DefaultPerspectiveViewLocation.Y), DefaultPerspectiveViewLocation.Z);
187 Объявляет — FRotator LocalViewRotation = DefaultPerspectiveViewRotation + (bUsingLUFCoordinateSysem ? FRotator(0, -90, 0) : FRotator(0, 0, 0));
188 Вызывает LevelViewportClient->SetInitialViewTransform(LVT_Perspective, LocalViewLocation, LocalViewRotation, DEFAULT_ORTHOZOOM)
190 Возвращает LevelViewportClient.ToSharedRef()
```

<a id="sym-1072286"></a>

## SAnimationEditorViewport::BuildViewportToolbar

Source/Editor/Persona/Private/SAnimationEditorViewport.cpp, строка 193 · function

```
TSharedPtr<SWidget> SAnimationEditorViewport::BuildViewportToolbar()
```

AST · строки 193–318

```
196 Объявляет — const FName ViewportToolbarName = "AnimationEditor.ViewportToolbar";
198 Если (!UToolMenus::Get()->IsMenuRegistered(ViewportToolbarName))
200   Объявляет — UToolMenu* const ViewportToolbarMenu = UToolMenus::Get()->RegisterMenu( ViewportToolbarName, NAME_None /* parent */, EMultiBoxType::SlimHorizontalToolBar );
204   Записывает в ViewportToolbarMenu->StyleName значение "ViewportToolbar"
208   Объявляет — FToolMenuSection& LeftSection = ViewportToolbarMenu->AddSection("Left");
210   Вызывает LeftSection.AddEntry(UE::UnrealEd::CreateTransformsSubmenu())
212   Вызывает LeftSection.AddEntry(UE::UnrealEd::CreateSnappingSubmenu())
217   Объявляет — FToolMenuSection& RightSection = ViewportToolbarMenu->AddSection("Right");
218   Записывает в RightSection.Alignment значение EToolMenuSectionAlign::Last
223   Вызывает RightSection.AddEntry(UE::UnrealEd::CreateCameraSubmenu(UE::UnrealEd::FViewportCameraMenuOptions().ShowAll()))
224   Объявляет — const FName SubmenuName = UToolMenus::JoinMenuPaths(ViewportToolbarName, "Camera");
225   Вызывает UE::AnimationEditor::ExtendCameraMenu(SubmenuName)
230   Объявляет — const FName ViewModesMenuName = "AnimationEditor.ViewportToolbar.ViewModes";
234   Объявляет — const FName ParentSubmenuName = "UnrealEd.ViewportToolbar.View";
236   Если (!UToolMenus::Get()->IsMenuRegistered(ParentSubmenuName))
238     Вызывает UToolMenus::Get()->RegisterMenu(ParentSubmenuName)
242   Вызывает UToolMenus::Get()->RegisterMenu(ViewModesMenuName, ParentSubmenuName)
245   Вызывает UE::AnimationEditor::ExtendViewModesSubmenu(ViewModesMenuName)
247   Вызывает RightSection.AddEntry(UE::UnrealEd::CreateViewModesSubmenu())
250   Вызывает RightSection.AddEntry(UE::AnimationEditor::CreateShowSubmenu())
251   Вызывает RightSection.AddEntry(UE::AnimationEditor::CreateLODSubmenu())
252   Вызывает RightSection.AddEntry(UE::AnimationEditor::CreateSkinWeightProfileMenu())
256   Объявляет — const FName AssetViewerProfileMenuName = "AnimationEditor.ViewportToolbar.AssetViewerProfile";
257   Вызывает RightSection.AddEntry(UE::UnrealEd::CreateAssetViewerProfileSubmenu())
258   Вызывает UE::AdvancedPreviewScene::Menus::ExtendAdvancedPreviewSceneSettings(AssetViewerProfileMenuName)
259   Вызывает UE::AnimationEditor::ExtendPreviewSceneSettingsSubmenu(AssetViewerProfileMenuName)
260   Вызывает UE::UnrealEd::ExtendPreviewSceneSettingsWithTabEntry(AssetViewerProfileMenuName)
265   Объявляет — FToolMenuInsert PhysicsSubmenuInsert("LOD", EToolMenuInsertType::Before);
266   Вызывает UE::AnimationEditor::AddPhysicsMenu(ViewportToolbarName, PhysicsSubmenuInsert)
271 Объявляет — FToolMenuContext ViewportToolbarContext;
273 Если (TSharedPtr<IPersonaPreviewScene> PreviewScene = PreviewScenePtr.Pin())
275   Вызывает ViewportToolbarContext.AppendCommandList(PreviewScene->GetCommandList())
278 Если (TSharedPtr<SAnimationEditorViewportTabBody> TabBody = TabBodyPtr.Pin())
280   Вызывает ViewportToolbarContext.AppendCommandList(TabBody->GetCommandList())
283 Вызывает ViewportToolbarContext.AppendCommandList(GetCommandList())
287 Вызывает Extenders.Add(UE::AnimationEditor::GetViewModesLegacyExtenders(TabBodyPtr))
288 Вызывает ViewportToolbarContext.AddExtender(FExtender::Combine(Extenders))
293 Объявляет — UUnrealEdViewportToolbarContext* const ContextObject = UE::UnrealEd::CreateViewportToolbarDefaultContext(SharedThis(this));
296 Записывает в ContextObject->AssetEditorToolkit значение AssetEditorToolkitPtr
297 Записывает в ContextObject->PreviewSettingsTabId значение FPersonaTabs::AdvancedPreviewSceneSettingsID
299 Вызывает ViewportToolbarContext.AddObject(ContextObject)
304 Объявляет — UAnimViewportContext* const ContextObject = NewObject<UAnimViewportContext>();
305 Записывает в ContextObject->ViewportTabBody значение TabBodyPtr.Pin()
307 Вызывает ViewportToolbarContext.AddObject(ContextObject)
311 Если (TSharedPtr<SAnimationEditorViewportTabBody> Tab = TabBodyPtr.Pin())
313   Вызывает Tab->GetAssetEditorToolkit()->InitToolMenuContext(ViewportToolbarContext)
317 Возвращает UToolMenus::Get()->GenerateWidget(ViewportToolbarName, ViewportToolbarContext)
```

<a id="sym-1072287"></a>

## SAnimationEditorViewport::CreatePreviewProfileController

Source/Editor/Persona/Private/SAnimationEditorViewport.cpp, строка 320 · function

```
TSharedPtr<IPreviewProfileController> SAnimationEditorViewport::CreatePreviewProfileController()
```

AST · строки 320–323

```
322 Возвращает MakeShared<FPreviewProfileController>()
```

<a id="sym-1072288"></a>

## SAnimationEditorViewport::PostUndo

Source/Editor/Persona/Private/SAnimationEditorViewport.cpp, строка 325 · function

```
void SAnimationEditorViewport::PostUndo(bool bSuccess)
```

Передаёт управление LevelViewportClient->Invalidate без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 325–328

```
327 Вызывает LevelViewportClient->Invalidate()
```

<a id="sym-1072289"></a>

## SAnimationEditorViewport::PostRedo

Source/Editor/Persona/Private/SAnimationEditorViewport.cpp, строка 330 · function

```
void SAnimationEditorViewport::PostRedo(bool bSuccess)
```

Передаёт управление LevelViewportClient->Invalidate без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 330–333

```
332 Вызывает LevelViewportClient->Invalidate()
```

<a id="sym-1072290"></a>

## SAnimationEditorViewport::OnFocusViewportToSelection

Source/Editor/Persona/Private/SAnimationEditorViewport.cpp, строка 335 · function

```
void SAnimationEditorViewport::OnFocusViewportToSelection()
```

AST · строки 335–342

```
337 Если (LevelViewportClient)
339   Объявляет — TSharedRef<FAnimationViewportClient> AnimViewportClient = StaticCastSharedRef<FAnimationViewportClient>(LevelViewportClient.ToSharedRef());
340   Вызывает AnimViewportClient->OnFocusViewportToSelection()
```

<a id="sym-1072291"></a>

## SAnimationEditorViewport::BindCommands

Source/Editor/Persona/Private/SAnimationEditorViewport.cpp, строка 344 · function

```
void SAnimationEditorViewport::BindCommands()
```

AST · строки 344–359

```
346 Вызывает SEditorViewport::BindCommands()
348 Вызывает FShowFlagMenuCommands::Get().BindCommands(*CommandList, Client)
349 Вызывает FBufferVisualizationMenuCommands::Get().BindCommands(*CommandList, Client)
350 Вызывает FNaniteVisualizationMenuCommands::Get().BindCommands(*CommandList, Client)
352 Если (TSharedPtr<SAnimationEditorViewportTabBody> TabBody = TabBodyPtr.Pin())
354   Если (TSharedPtr<FAssetEditorToolkit> ParentAssetEditor = TabBody->GetAssetEditorToolkit())
356     Вызывает CommandList->Append(ParentAssetEditor->GetToolkitCommands())
```

<a id="sym-1072292"></a>

## SAnimationEditorViewport::OnDragEnter

Source/Editor/Persona/Private/SAnimationEditorViewport.cpp, строка 361 · function

```
void SAnimationEditorViewport::OnDragEnter(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

AST · строки 361–368

```
363 Вызывает SEditorViewport::OnDragEnter(MyGeometry, DragDropEvent)
364 Если (AssetEditorToolkitPtr.IsValid())
366   Вызывает AssetEditorToolkitPtr.Pin()->OnViewportDragEnter(MyGeometry, DragDropEvent)
```

<a id="sym-1072293"></a>

## SAnimationEditorViewport::OnDragLeave

Source/Editor/Persona/Private/SAnimationEditorViewport.cpp, строка 370 · function

```
void SAnimationEditorViewport::OnDragLeave(const FDragDropEvent & DragDropEvent)
```

AST · строки 370–377

```
372 Вызывает SEditorViewport::OnDragLeave(DragDropEvent)
373 Если (AssetEditorToolkitPtr.IsValid())
375   Вызывает AssetEditorToolkitPtr.Pin()->OnViewportDragLeave(DragDropEvent)
```

<a id="sym-1072294"></a>

## SAnimationEditorViewport::OnDrop

Source/Editor/Persona/Private/SAnimationEditorViewport.cpp, строка 379 · function

```
FReply SAnimationEditorViewport::OnDrop(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

AST · строки 379–390

```
381 Если (AssetEditorToolkitPtr.IsValid())
383   Объявляет — const FReply ReplyFromToolkit = AssetEditorToolkitPtr.Pin()->OnViewportDrop(MyGeometry, DragDropEvent);
384   Если (ReplyFromToolkit.IsEventHandled())
386     Возвращает ReplyFromToolkit
389 Возвращает SEditorViewport::OnDrop(MyGeometry, DragDropEvent)
```

<a id="sym-1072295"></a>

## SAnimationEditorViewportTabBody::SAnimationEditorViewportTabBody

Source/Editor/Persona/Private/SAnimationEditorViewport.cpp, строка 395 · function

```
SAnimationEditorViewportTabBody::SAnimationEditorViewportTabBody()
```

AST · строки 395–401

```
396 Инициализирует — : SelectedTurnTableSpeed(EAnimationPlaybackSpeeds::Normal) , SelectedTurnTableMode(EPersonaTurnTableMode::Stopped) , SectionsDisplayMode(ESectionDisplayMode::None)
400 Вызывает CreatePinnedCommands()
```

<a id="sym-1072296"></a>

## SAnimationEditorViewportTabBody::CanUseGizmos

Source/Editor/Persona/Private/SAnimationEditorViewport.cpp, строка 403 · function

```
bool SAnimationEditorViewportTabBody::CanUseGizmos() const
```

AST · строки 403–436

```
405 Если (bAlwaysShowTransformToolbar)
407   Возвращает true
410 Объявляет — class UDebugSkelMeshComponent* Component = GetPreviewScene()->GetPreviewMeshComponent();
412 Если (Component != NULL)
414   Если (Component->bForceRefpose)
416     Возвращает false
418   Иначе
418     Если (Component->IsPreviewOn())
420       Возвращает true
424 Если (LevelViewportClient.IsValid())
426   Если (const FEditorModeTools* ModeTools = LevelViewportClient->GetModeTools())
428     Если (ModeTools->UsesTransformWidget())
430       Возвращает true
435 Возвращает false
```

<a id="sym-1072297"></a>

## ConcatenateLine

Source/Editor/Persona/Private/SAnimationEditorViewport.cpp, строка 438 · function

```
FText ConcatenateLine(const FText & InText,const FText & InNewLine)
```

AST · строки 438–446

```
440 Если (InText.IsEmpty())
442   Возвращает InNewLine
445 Возвращает FText::Format(LOCTEXT("ViewportTextNewlineFormatter", "{0}\n{1}"), InText, InNewLine)
```

<a id="sym-1072298"></a>

## SAnimationEditorViewportTabBody::GetDisplayString

Source/Editor/Persona/Private/SAnimationEditorViewport.cpp, строка 448 · function

```
FText SAnimationEditorViewportTabBody::GetDisplayString() const
```

AST · строки 448–524

```
450 Объявляет — class UDebugSkelMeshComponent* Component = GetPreviewScene()->GetPreviewMeshComponent();
451 Объявляет — TSharedPtr<IEditableSkeleton> EditableSkeleton = GetPreviewScene()->GetPersonaToolkit()->GetEditableSkeleton();
452 Объявляет — FName TargetSkeletonName = (EditableSkeleton.IsValid() && EditableSkeleton->IsSkeletonValid()) ? EditableSkeleton->GetSkeleton().GetFName() : NAME_None;
454 Объявляет — FText DefaultText;
456 Если (Component != NULL)
458   Если (Component->bForceRefpose)
460     Записывает в DefaultText значение LOCTEXT("ReferencePose", "Reference pose")
462   Иначе
462     Если (Component->IsPreviewOn())
464       Записывает в DefaultText значение FText::Format(LOCTEXT("Previewing", "Previewing {0}"), FText::FromString(Component->GetPreviewText()))
466     Иначе
466       Если (Component->AnimClass != NULL)
468         Объявляет — TSharedPtr<FBlueprintEditor> BPEditor = BlueprintEditorPtr.Pin();
469         Объявляет — const bool bWarnAboutBoneManip = BPEditor.IsValid() && BPEditor->IsModeCurrent(FPersonaModes::AnimBlueprintEditMode);
470         Если (bWarnAboutBoneManip)
472           Записывает в DefaultText значение FText::Format(LOCTEXT("PreviewingAnimBP_WarnDisabled", "Previewing {0}. \nBone manipulation is disabled in this mode. "), FText::FromString(Component->AnimClass->GetName()))
474         Иначе
476           Записывает в DefaultText значение FText::Format(LOCTEXT("PreviewingAnimBP", "Previewing {0}"), FText::FromString(Component->AnimClass->GetName()))
479       Иначе
479         Если (Component->GetSkeletalMeshAsset() == NULL && TargetSkeletonName != NAME_None)
481           Записывает в DefaultText значение FText::Format(LOCTEXT("NoMeshFound", "No skeletal mesh found for skeleton '{0}'"), FText::FromName(TargetSkeletonName))
484   Если (Component->IsDisplayingNaniteFallback())
486     Записывает в DefaultText значение ConcatenateLine(LOCTEXT("ShowingFallbackWarning", "<TextBlock.ShadowedTextWarning>(Showing Fallback)</>"), DefaultText)
490 Если (OnGetViewportText.IsBound())
492   Записывает в DefaultText значение ConcatenateLine(DefaultText, OnGetViewportText.Execute(EViewportCorner::TopLeft))
495 Объявляет — TSharedPtr<FAnimationViewportClient> AnimViewportClient = StaticCastSharedPtr<FAnimationViewportClient>(LevelViewportClient);
497 Если (AnimViewportClient->IsShowingMeshStats())
499   Записывает в DefaultText значение ConcatenateLine(DefaultText, AnimViewportClient->GetDisplayInfo(AnimViewportClient->IsDetailedMeshStats()))
501 Иначе
501   Если (AnimViewportClient->IsShowingSelectedNodeStats())
504     Если (IAnimationEditContext* PersonaContext = AnimViewportClient->GetModeTools()->GetInteractiveToolsContext()->ContextObjectStore->FindContext<UAnimationEditModeContext>())
506       Объявляет — TArray<FText> EditModeDebugText;
507       Вызывает PersonaContext->GetOnScreenDebugInfo(EditModeDebugText)
508       Перебор — for(FText& Text : EditModeDebugText)
510         Записывает в DefaultText значение ConcatenateLine(DefaultText, Text)
515 Если (Component)
517   Перебор — for(const FGetExtendedViewportText& TextDelegate : Component->GetExtendedViewportTextDelegates())
519     Записывает в DefaultText значение ConcatenateLine(DefaultText, TextDelegate.Execute())
523 Возвращает DefaultText
```

<a id="sym-1072299"></a>

## SAnimationEditorViewportTabBody::SaveState

Source/Editor/Persona/Private/SAnimationEditorViewport.cpp, строка 526 · function

```
TSharedRef<IPersonaViewportState> SAnimationEditorViewportTabBody::SaveState() const
```

AST с фрагментами · строки 526–535

```
528 Объявляет — TSharedRef<FPersonaModeSharedData> State = MakeShareable(new(FPersonaModeSharedData));
530 Если (const TSharedPtr<FAnimationViewportClient>& AnimViewportClient = GetAnimationViewportClient())
532   Вызывает State->Save(AnimViewportClient.ToSharedRef())
534 Возвращает State
```

<a id="sym-1072300"></a>

## SAnimationEditorViewportTabBody::RestoreState

Source/Editor/Persona/Private/SAnimationEditorViewport.cpp, строка 537 · function

```
void SAnimationEditorViewportTabBody::RestoreState(TSharedRef<IPersonaViewportState> InState)
```

AST · строки 537–544

```
539 Если (const TSharedPtr<FAnimationViewportClient>& AnimViewportClient = GetAnimationViewportClient())
541   Объявляет — TSharedRef<FPersonaModeSharedData> State = StaticCastSharedRef<FPersonaModeSharedData>(InState);
542   Вызывает State->Restore(AnimViewportClient.ToSharedRef())
```

<a id="sym-1072301"></a>

## SAnimationEditorViewportTabBody::GetViewportClient

Source/Editor/Persona/Private/SAnimationEditorViewport.cpp, строка 546 · function

```
FEditorViewportClient & SAnimationEditorViewportTabBody::GetViewportClient() const
```

Границы Ctags · строки 546–549

```
548 Возвращает *LevelViewportClient
```

<a id="sym-1072302"></a>

## SAnimationEditorViewportTabBody::GetPinnedCommandList

Source/Editor/Persona/Private/SAnimationEditorViewport.cpp, строка 551 · function

```
TSharedRef<IPinnedCommandList> SAnimationEditorViewportTabBody::GetPinnedCommandList() const
```

Возвращает результат PinnedCommands.ToSharedRef без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 551–554

```
553 Возвращает PinnedCommands.ToSharedRef()
```

<a id="sym-1072303"></a>

## SAnimationEditorViewportTabBody::GetPinnedCommands

Source/Editor/Persona/Private/SAnimationEditorViewport.cpp, строка 556 · function

```
const TSharedPtr<IPinnedCommandList> & SAnimationEditorViewportTabBody::GetPinnedCommands()
```

Границы Ctags · строки 556–563

```
558 Если (!PinnedCommands)
560   Вызывает CreatePinnedCommands()
562 Возвращает PinnedCommands
```

<a id="sym-1072304"></a>

## SAnimationEditorViewportTabBody::AddNotification

Source/Editor/Persona/Private/SAnimationEditorViewport.cpp, строка 565 · function

```
TWeakPtr<SWidget> SAnimationEditorViewportTabBody::AddNotification(TAttribute<EMessageSeverity::Type> InSeverity,TAttribute<bool> InCanBeDismissed,const TSharedRef<SWidget> & InNotificationWidget,FPersonaViewportNotificationOptions InOptions)
```

AST · строки 565–657

```
567 Объявляет — TSharedPtr<SBorder> ContainingWidget = nullptr;
568 Объявляет — TWeakPtr<SWidget> WeakNotificationWidget = InNotificationWidget;
570 Объявляет — auto GetPadding = [WeakNotificationWidget]() { if(WeakNotificationWidget.IsValid()) { return WeakNotificationWidget.Pin()->GetVisibility() == EVisibility::Visible ? FMargin(2.0f) : FMargin(0.0f); } return FMargin(0.0f); };
580 Объявляет — TAttribute<EVisibility> GetVisibility(EVisibility::Visible);
582 Если (InOptions.OnGetVisibility.IsSet())
584   Записывает в GetVisibility значение InOptions.OnGetVisibility
587 Объявляет — TAttribute<const FSlateBrush*> GetBrushForSeverity = TAttribute<const FSlateBrush*>::Create([InSeverity]() { switch(InSeverity.Get()) { case EMessageSeverity::Error: return FAppStyle::GetBrush("AnimViewport.Notification.Error"); case EMessageSeverity::PerformanceWarning: case EMessageSeverity::Warning: return FAppStyle::GetBrush("AnimViewport.Notification.Warning"); default: case EMessageSeverity::Info: return FAppStyle::GetBrush("AnimViewport.Notification.Message"); } });
602 Если (InOptions.OnGetBrushOverride.IsSet())
604   Записывает в GetBrushForSeverity значение InOptions.OnGetBrushOverride
607 Объявляет — TSharedPtr<SHorizontalBox> BodyBox = nullptr;
609 Операция — ViewportNotificationsContainer->AddSlot() .HAlign(HAlign_Right) .AutoHeight() .Padding(MakeAttributeLambda(GetPadding)) [ SAssignNew(ContainingWidget, SBorder) .Visibility(GetVisibility) .BorderImage(GetBrushForSeverity) [ SAssignNew(BodyBox, SHorizontalBox) +SHorizontalBox::Slot() .FillWidth(1.0f) [ InNotificationWidget ] ] ]
627 Объявляет — TWeakPtr<SWidget> WeakContainingWidget = ContainingWidget;
628 Объявляет — auto DismissNotification = [this, WeakContainingWidget]() { if(WeakContainingWidget.IsValid()) { RemoveNotification(WeakContainingWidget.Pin().ToSharedRef()); } return FReply::Handled(); };
638 Объявляет — auto GetDismissButtonVisibility = [InCanBeDismissed]() { return InCanBeDismissed.Get() ? EVisibility::Visible : EVisibility::Collapsed; };
644 Операция — BodyBox->InsertSlot(0) .AutoWidth() .HAlign(HAlign_Center) .VAlign(VAlign_Top) [ SNew(SButton) .Visibility_Lambda(GetDismissButtonVisibility) .ButtonStyle(FAppStyle::Get(), "AnimViewport.Notification.CloseButton") .ToolTipText(LOCTEXT("DismissNotificationToolTip", "Dismiss this notification.")) .OnClicked_Lambda(DismissNotification) ]
656 Возвращает ContainingWidget
```

<a id="sym-1072305"></a>

## SAnimationEditorViewportTabBody::AddNotification::__anone2aec2770202

Source/Editor/Persona/Private/SAnimationEditorViewport.cpp, строка 571 · function

```
SAnimationEditorViewportTabBody::AddNotification::__anone2aec2770202()
```

Лямбда AST · строки 571–578

```
570 Захват лямбды — [WeakNotificationWidget]
572 Если (WeakNotificationWidget.IsValid())
574   Возвращает WeakNotificationWidget.Pin()->GetVisibility() == EVisibility::Visible ? FMargin(2.0f) : FMargin(0.0f)
577 Возвращает FMargin(0.0f)
```

<a id="sym-1072306"></a>

## SAnimationEditorViewportTabBody::AddNotification::__anone2aec2770302

Source/Editor/Persona/Private/SAnimationEditorViewport.cpp, строка 588 · function

```
SAnimationEditorViewportTabBody::AddNotification::__anone2aec2770302()
```

Лямбда AST · строки 588–600

```
587 Захват лямбды — [InSeverity]
589 Выбор ветви — switch(InSeverity.Get())
591   Ветка EMessageSeverity::Error
592     Возвращает FAppStyle::GetBrush("AnimViewport.Notification.Error")
593   Ветка EMessageSeverity::PerformanceWarning
594   Ветка EMessageSeverity::Warning
595     Возвращает FAppStyle::GetBrush("AnimViewport.Notification.Warning")
596   Ветка default
597   Ветка EMessageSeverity::Info
598     Возвращает FAppStyle::GetBrush("AnimViewport.Notification.Message")
```

<a id="sym-1072307"></a>

## SAnimationEditorViewportTabBody::AddNotification::__anone2aec2770402

Source/Editor/Persona/Private/SAnimationEditorViewport.cpp, строка 629 · function

```
SAnimationEditorViewportTabBody::AddNotification::__anone2aec2770402()
```

Лямбда AST · строки 629–636

```
628 Захват лямбды — [this, WeakContainingWidget]
630 Если (WeakContainingWidget.IsValid())
632   Вызывает RemoveNotification(WeakContainingWidget.Pin().ToSharedRef())
635 Возвращает FReply::Handled()
```

<a id="sym-1072308"></a>

## SAnimationEditorViewportTabBody::AddNotification::__anone2aec2770502

Source/Editor/Persona/Private/SAnimationEditorViewport.cpp, строка 639 · function

```
SAnimationEditorViewportTabBody::AddNotification::__anone2aec2770502()
```

Лямбда AST · строки 639–641

```
638 Захват лямбды — [InCanBeDismissed]
640 Возвращает InCanBeDismissed.Get() ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-1072309"></a>

## SAnimationEditorViewportTabBody::RemoveNotification

Source/Editor/Persona/Private/SAnimationEditorViewport.cpp, строка 659 · function

```
void SAnimationEditorViewportTabBody::RemoveNotification(const TWeakPtr<SWidget> & InContainingWidget)
```

AST · строки 659–665

```
661 Если (InContainingWidget.IsValid())
663   Вызывает ViewportNotificationsContainer->RemoveSlot(InContainingWidget.Pin().ToSharedRef())
```

<a id="sym-1072310"></a>

## SAnimationEditorViewportTabBody::AddOverlayWidget

Source/Editor/Persona/Private/SAnimationEditorViewport.cpp, строка 667 · function

```
void SAnimationEditorViewportTabBody::AddOverlayWidget(TSharedRef<SWidget> InOverlaidWidget,int32 ZOrder)
```

AST · строки 667–673

```
669 Операция — ViewportWidget->ViewportOverlay->AddSlot(ZOrder) [ InOverlaidWidget ]
```

<a id="sym-1072311"></a>

## SAnimationEditorViewportTabBody::RemoveOverlayWidget

Source/Editor/Persona/Private/SAnimationEditorViewport.cpp, строка 675 · function

```
void SAnimationEditorViewportTabBody::RemoveOverlayWidget(TSharedRef<SWidget> InOverlaidWidget)
```

Передаёт управление ViewportWidget->ViewportOverlay->RemoveSlot с аргументами InOverlaidWidget. Сам вызов записан как отдельная инструкция.

AST · строки 675–678

```
677 Вызывает ViewportWidget->ViewportOverlay->RemoveSlot(InOverlaidWidget)
```

<a id="sym-1072312"></a>

## SAnimationEditorViewportTabBody::RefreshViewport

Source/Editor/Persona/Private/SAnimationEditorViewport.cpp, строка 680 · function

```
void SAnimationEditorViewportTabBody::RefreshViewport()
```

Передаёт управление LevelViewportClient->Invalidate без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 680–683

```
682 Вызывает LevelViewportClient->Invalidate()
```

<a id="sym-1072313"></a>

## SAnimationEditorViewportTabBody::GetAssetEditorToolkit

Source/Editor/Persona/Private/SAnimationEditorViewport.cpp, строка 685 · function

```
TSharedPtr<FAssetEditorToolkit> SAnimationEditorViewportTabBody::GetAssetEditorToolkit() const
```

Возвращает результат AssetEditorToolkitPtr.Pin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 685–688

```
687 Возвращает AssetEditorToolkitPtr.Pin()
```

<a id="sym-1072314"></a>

## SAnimationEditorViewportTabBody::IsVisible

Source/Editor/Persona/Private/SAnimationEditorViewport.cpp, строка 690 · function

```
bool SAnimationEditorViewportTabBody::IsVisible() const
```

Возвращает результат ViewportWidget.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 690–693

```
692 Возвращает ViewportWidget.IsValid()
```

<a id="sym-1072315"></a>

## SAnimationEditorViewportTabBody::OnKeyDown

Source/Editor/Persona/Private/SAnimationEditorViewport.cpp, строка 695 · function

```
FReply SAnimationEditorViewportTabBody::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

AST · строки 695–708

```
697 Если (UICommandList.IsValid() && UICommandList->ProcessCommandBindings(InKeyEvent))
699   Возвращает FReply::Handled()
702 Если (OnKeyDownDelegate.IsBound())
704   Возвращает OnKeyDownDelegate.Execute(MyGeometry, InKeyEvent)
707 Возвращает FReply::Unhandled()
```

<a id="sym-1072316"></a>

## SAnimationEditorViewportTabBody::Construct

Source/Editor/Persona/Private/SAnimationEditorViewport.cpp, строка 710 · function

```
void SAnimationEditorViewportTabBody::Construct(const FArguments & InArgs,const TSharedRef<class IPersonaPreviewScene> & InPreviewScene,const TSharedRef<class FAssetEditorToolkit> & InAssetEditorToolkit,int32 InViewportIndex)
```

AST · строки 710–832

```
712 Записывает в PreviewScenePtr значение StaticCastSharedRef<FAnimationEditorPreviewScene>(InPreviewScene)
713 Записывает в AssetEditorToolkitPtr значение InAssetEditorToolkit
714 Записывает в BlueprintEditorPtr значение InArgs._BlueprintEditor
715 Записывает в bShowTimeline значение InArgs._ShowTimeline
716 Записывает в bAlwaysShowTransformToolbar значение InArgs._AlwaysShowTransformToolbar
717 Записывает в OnInvokeTab значение InArgs._OnInvokeTab
718 Записывает в OnGetViewportText значение InArgs._OnGetViewportText
719 Записывает в ContextName значение InArgs._ContextName
720 Записывает в TimelineDelegates значение InArgs._TimelineDelegates
723 Вызывает InPreviewScene->RegisterOnAnimChanged(FOnAnimChanged::CreateSP(this, &SAnimationEditorViewportTabBody::AnimChanged))
724 Вызывает InPreviewScene->RegisterOnPreviewMeshChanged(FOnPreviewMeshChanged::CreateSP(this, &SAnimationEditorViewportTabBody::HandlePreviewMeshChanged))
726 Объявляет — const FSlateFontInfo SmallLayoutFont = FCoreStyle::GetDefaultFontStyle("Regular", 9);
728 Вызывает FAnimViewportMenuCommands::Register()
729 Вызывает FAnimViewportShowCommands::Register()
730 Вызывает FAnimViewportLODCommands::Register()
731 Вызывает FAnimViewportPlaybackCommands::Register()
734 Записывает в UVChannelCombo значение SNew(STextComboBox) .OptionsSource(&UVChannels) .Font(SmallLayoutFont) .OnSelectionChanged(this, &SAnimationEditorViewportTabBody::ComboBoxSelectionChanged)
739 Объявляет — FAnimationEditorViewportRequiredArgs ViewportArgs(InPreviewScene, SharedThis(this), InAssetEditorToolkit, InViewportIndex);
741 Записывает в ViewportWidget значение SNew(SAnimationEditorViewport, ViewportArgs) .Extenders(InArgs._Extenders) .ContextName(InArgs._ContextName) .ShowShowMenu(InArgs._ShowShowMenu) .ShowLODMenu(InArgs._ShowLODMenu) .ShowPlaySpeedMenu(InArgs._ShowPlaySpeedMenu) .ShowStats(InArgs._ShowStats) .ShowFloorOptions(InArgs._ShowFloorOptions) .ShowTurnTable(InArgs._ShowTurnTable) .ShowPhysicsMenu(InArgs._ShowPhysicsMenu)
752 Объявляет — TSharedPtr<SVerticalBox> ViewportContainer = nullptr;
754 Операция — this->ChildSlot [ SAssignNew(ViewportContainer, SVerticalBox) // Build our toolbar level toolbar +SVerticalBox::Slot() .FillHeight(1) [ SNew(SOverlay) // The viewport +SOverlay::Slot() [ ViewportWidget.ToSharedRef() ] // The 'dirty/in-error' indicator text in the bottom-right corner +SOverlay::Slot() .Padding(8) .VAlign(VAlign_Bottom) .HAlign(HAlign_Right) [ SAssignNew(ViewportNotificationsContainer, SVerticalBox) ] ] ]
781 Если (bShowTimeline && ViewportContainer.IsValid())
783   Операция — ViewportContainer->AddSlot() .AutoHeight() [ SAssignNew(ScrubPanelContainer, SVerticalBox) +SVerticalBox::Slot() .AutoHeight() [ SNew(SAnimationScrubPanel, GetPreviewScene()) .ViewInputMin(this, &SAnimationEditorViewportTabBody::GetViewMinInput) .ViewInputMax(this, &SAnimationEditorViewportTabBody::GetViewMaxInput) .bAllowZoom(true) .TimelineDelegates(TimelineDelegates) ] ]
798   Вызывает UpdateScrubPanel(InPreviewScene->GetPreviewAnimationAsset())
801 Записывает в LevelViewportClient значение ViewportWidget->GetViewportClient()
803 Если (const TSharedPtr<FAnimationViewportClient>& AnimViewportClient = GetAnimationViewportClient())
806   Вызывает AnimViewportClient->SetViewMode(AnimViewportClient->ConfigOption ->GetAssetEditorOptions(AssetEditorToolkitPtr.Pin()->GetEditorName()) .ViewportConfigs[InViewportIndex] .ViewModeIndex)
812 Вызывает UpdateShowFlagForMeshEdges()
815 Вызывает OnSetTurnTableMode(SelectedTurnTableMode)
816 Вызывает OnSetTurnTableSpeed(SelectedTurnTableSpeed)
818 Вызывает BindCommands()
820 Вызывает PopulateNumUVChannels()
822 Вызывает GetPreviewScene()->OnRecordingStateChanged().AddSP(this, &SAnimationEditorViewportTabBody::AddRecordingNotification)
824 Вызывает AddPostProcessNotification()
826 Вызывает AddMinLODNotification()
828 Если (TSharedPtr<FAnimationEditorPreviewScene> PreviewScene = PreviewScenePtr.Pin())
830   Вызывает UE::AdvancedPreviewScene::BindDefaultOnSettingsChangedHandler(PreviewScene, LevelViewportClient)
```

<a id="sym-1072317"></a>

## SAnimationEditorViewportTabBody::BindCommands

Source/Editor/Persona/Private/SAnimationEditorViewport.cpp, строка 834 · function

```
void SAnimationEditorViewportTabBody::BindCommands()
```

AST · строки 834–1364

```
836 Объявляет — FUICommandList_Pinnable& CommandList = *UICommandList;
839 Объявляет — const FAnimViewportMenuCommands& MenuActions = FAnimViewportMenuCommands::Get();
841 Вызывает CommandList.MapAction( MenuActions.TogglePauseAnimationOnCameraMove, FExecuteAction::CreateSP(this, &SAnimationEditorViewportTabBody::TogglePauseAnimationOnCameraMove), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &SAnimationEditorViewportTabBody::GetShouldPauseAnimationOnCameraMove))
847 Вызывает CommandList.MapAction( MenuActions.CameraFollowNone, FExecuteAction::CreateSP(this, &SAnimationEditorViewportTabBody::SetCameraFollowMode, EAnimationViewportCameraFollowMode::None, FName()), FCanExecuteAction::CreateSP(this, &SAnimationEditorViewportTabBody::CanChangeCameraMode), FIsActionChecked::CreateSP(this, &SAnimationEditorViewportTabBody::IsCameraFollowEnabled, EAnimationViewportCameraFollowMode::None))
853 Вызывает CommandList.MapAction( MenuActions.CameraFollowBounds, FExecuteAction::CreateSP(this, &SAnimationEditorViewportTabBody::SetCameraFollowMode, EAnimationViewportCameraFollowMode::Bounds, FName()), FCanExecuteAction::CreateSP(this, &SAnimationEditorViewportTabBody::CanChangeCameraMode), FIsActionChecked::CreateSP(this, &SAnimationEditorViewportTabBody::IsCameraFollowEnabled, EAnimationViewportCameraFollowMode::Bounds))
859 Вызывает CommandList.MapAction( MenuActions.CameraFollowRoot, FExecuteAction::CreateSP(this, &SAnimationEditorViewportTabBody::SetCameraFollowMode, EAnimationViewportCameraFollowMode::Root, FName()), FCanExecuteAction::CreateSP(this, &SAnimationEditorViewportTabBody::CanChangeCameraMode), FIsActionChecked::CreateSP(this, &SAnimationEditorViewportTabBody::IsCameraFollowEnabled, EAnimationViewportCameraFollowMode::Root))
865 Вызывает CommandList.MapAction( MenuActions.JumpToDefaultCamera, FExecuteAction::CreateSP(this, &SAnimationEditorViewportTabBody::JumpToDefaultCamera), FCanExecuteAction::CreateSP(this, &SAnimationEditorViewportTabBody::HasDefaultCameraSet))
870 Вызывает CommandList.MapAction( MenuActions.SaveCameraAsDefault, FExecuteAction::CreateSP(this, &SAnimationEditorViewportTabBody::SaveCameraAsDefault), FCanExecuteAction::CreateSP(this, &SAnimationEditorViewportTabBody::CanSaveCameraAsDefault))
875 Вызывает CommandList.MapAction( MenuActions.ClearDefaultCamera, FExecuteAction::CreateSP(this, &SAnimationEditorViewportTabBody::ClearDefaultCamera), FCanExecuteAction::CreateSP(this, &SAnimationEditorViewportTabBody::HasDefaultCameraSet))
880 Вызывает CommandList.MapAction( MenuActions.PreviewSceneSettings, FExecuteAction::CreateSP(this, &SAnimationEditorViewportTabBody::OpenPreviewSceneSettings))
884 Если (const TSharedPtr<FAnimationViewportClient>& AnimationViewportClientPtr = GetAnimationViewportClient())
886   Если (FAnimationViewportClient* AnimViewportClient = AnimationViewportClientPtr.Get())
888     Вызывает CommandList.MapAction( MenuActions.SetCPUSkinning, FExecuteAction::CreateSP(AnimViewportClient, &FAnimationViewportClient::ToggleCPUSkinning), FCanExecuteAction(), FIsActionChecked::CreateSP(AnimViewportClient, &FAnimationViewportClient::IsSetCPUSkinningChecked) )
895     Вызывает CommandList.MapAction( MenuActions.SetShowNormals, FExecuteAction::CreateSP(AnimViewportClient, &FAnimationViewportClient::ToggleShowNormals), FCanExecuteAction(), FIsActionChecked::CreateSP(AnimViewportClient, &FAnimationViewportClient::IsSetShowNormalsChecked) )
902     Вызывает CommandList.MapAction( MenuActions.SetShowTangents, FExecuteAction::CreateSP(AnimViewportClient, &FAnimationViewportClient::ToggleShowTangents), FCanExecuteAction(), FIsActionChecked::CreateSP(AnimViewportClient, &FAnimationViewportClient::IsSetShowTangentsChecked) )
909     Вызывает CommandList.MapAction( MenuActions.SetShowBinormals, FExecuteAction::CreateSP(AnimViewportClient, &FAnimationViewportClient::ToggleShowBinormals), FCanExecuteAction(), FIsActionChecked::CreateSP(AnimViewportClient, &FAnimationViewportClient::IsSetShowBinormalsChecked) )
919 Объявляет — const FAnimViewportShowCommands& ViewportShowMenuCommands = FAnimViewportShowCommands::Get();
921 Вызывает CommandList.MapAction( ViewportShowMenuCommands.ShowBound, FExecuteAction::CreateSP(this, &SAnimationEditorViewportTabBody::ShowBound), FCanExecuteAction::CreateSP(this, &SAnimationEditorViewportTabBody::CanShowBound), FIsActionChecked::CreateSP(this, &SAnimationEditorViewportTabBody::IsShowBoundEnabled))
927 Вызывает CommandList.MapAction( ViewportShowMenuCommands.UseInGameBound, FExecuteAction::CreateSP(this, &SAnimationEditorViewportTabBody::UseInGameBound), FCanExecuteAction::CreateSP(this, &SAnimationEditorViewportTabBody::CanUseInGameBound), FIsActionChecked::CreateSP(this, &SAnimationEditorViewportTabBody::IsUsingInGameBound))
933 Вызывает CommandList.MapAction( ViewportShowMenuCommands.UseFixedBounds, FExecuteAction::CreateSP(this, &SAnimationEditorViewportTabBody::UseFixedBounds), FCanExecuteAction::CreateSP(this, &SAnimationEditorViewportTabBody::CanUseFixedBounds), FIsActionChecked::CreateSP(this, &SAnimationEditorViewportTabBody::IsUsingFixedBounds))
939 Вызывает CommandList.MapAction( ViewportShowMenuCommands.UsePreSkinnedBounds, FExecuteAction::CreateSP(this, &SAnimationEditorViewportTabBody::UsePreSkinnedBounds), FCanExecuteAction::CreateSP(this, &SAnimationEditorViewportTabBody::CanUsePreSkinnedBounds), FIsActionChecked::CreateSP(this, &SAnimationEditorViewportTabBody::IsUsingPreSkinnedBounds))
945 Вызывает CommandList.MapAction( ViewportShowMenuCommands.ShowPreviewMesh, FExecuteAction::CreateSP(this, &SAnimationEditorViewportTabBody::ToggleShowPreviewMesh), FCanExecuteAction::CreateSP(this, &SAnimationEditorViewportTabBody::CanShowPreviewMesh), FIsActionChecked::CreateSP(this, &SAnimationEditorViewportTabBody::IsShowPreviewMeshEnabled))
952 Вызывает CommandList.MapAction( ViewportShowMenuCommands.ShowNaniteFallback, FExecuteAction::CreateSP(this, &SAnimationEditorViewportTabBody::ToggleShowNaniteFallback), FCanExecuteAction::CreateSP(this, &SAnimationEditorViewportTabBody::CanShowNaniteFallback), FIsActionChecked::CreateSP(this, &SAnimationEditorViewportTabBody::IsShowNaniteFallbackEnabled))
958 Вызывает CommandList.MapAction( ViewportShowMenuCommands.ShowMorphTargets, FExecuteAction::CreateSP(this, &SAnimationEditorViewportTabBody::OnShowMorphTargets), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &SAnimationEditorViewportTabBody::IsShowingMorphTargets))
964 Вызывает CommandList.MapAction( ViewportShowMenuCommands.ShowBoneNames, FExecuteAction::CreateSP(this, &SAnimationEditorViewportTabBody::OnShowBoneNames), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &SAnimationEditorViewportTabBody::IsShowingBoneNames))
970 Вызывает CommandList.MapAction( ViewportShowMenuCommands.ShowBoneColors, FExecuteAction::CreateSP(this, &SAnimationEditorViewportTabBody::OnShowBoneColors), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &SAnimationEditorViewportTabBody::IsShowingBoneColors))
976 Вызывает CommandList.MapAction( ViewportShowMenuCommands.ShowRawAnimation, FExecuteAction::CreateSP(this, &SAnimationEditorViewportTabBody::OnShowRawAnimation), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &SAnimationEditorViewportTabBody::IsShowingRawAnimation))
982 Вызывает CommandList.MapAction( ViewportShowMenuCommands.ShowNonRetargetedAnimation, FExecuteAction::CreateSP(this, &SAnimationEditorViewportTabBody::OnShowNonRetargetedAnimation), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &SAnimationEditorViewportTabBody::IsShowingNonRetargetedPose))
988 Вызывает CommandList.MapAction( ViewportShowMenuCommands.ShowAdditiveBaseBones, FExecuteAction::CreateSP(this, &SAnimationEditorViewportTabBody::OnShowAdditiveBase), FCanExecuteAction::CreateSP(this, &SAnimationEditorViewportTabBody::IsPreviewingAnimation), FIsActionChecked::CreateSP(this, &SAnimationEditorViewportTabBody::IsShowingAdditiveBase))
994 Вызывает CommandList.MapAction( ViewportShowMenuCommands.ShowSourceRawAnimation, FExecuteAction::CreateSP(this, &SAnimationEditorViewportTabBody::OnShowSourceRawAnimation), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &SAnimationEditorViewportTabBody::IsShowingSourceRawAnimation))
1000 Вызывает CommandList.MapAction( ViewportShowMenuCommands.ShowBakedAnimation, FExecuteAction::CreateSP(this, &SAnimationEditorViewportTabBody::OnShowBakedAnimation), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &SAnimationEditorViewportTabBody::IsShowingBakedAnimation))
1007 Вызывает CommandList.BeginGroup(TEXT("MeshDisplayInfo"))
1009 Вызывает CommandList.MapAction( ViewportShowMenuCommands.ShowDisplayInfoBasic, FExecuteAction::CreateSP(this, &SAnimationEditorViewportTabBody::OnShowDisplayInfo, (int32)EDisplayInfoMode::Basic), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &SAnimationEditorViewportTabBody::IsShowingMeshInfo, (int32)EDisplayInfoMode::Basic))
1015 Вызывает CommandList.MapAction( ViewportShowMenuCommands.ShowDisplayInfoDetailed, FExecuteAction::CreateSP(this, &SAnimationEditorViewportTabBody::OnShowDisplayInfo, (int32)EDisplayInfoMode::Detailed), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &SAnimationEditorViewportTabBody::IsShowingMeshInfo, (int32)EDisplayInfoMode::Detailed))
1021 Вызывает CommandList.MapAction( ViewportShowMenuCommands.ShowDisplayInfoSkelControls, FExecuteAction::CreateSP(this, &SAnimationEditorViewportTabBody::OnShowDisplayInfo, (int32)EDisplayInfoMode::SkeletalControls), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &SAnimationEditorViewportTabBody::IsShowingMeshInfo, (int32)EDisplayInfoMode::SkeletalControls))
1027 Вызывает CommandList.MapAction( ViewportShowMenuCommands.HideDisplayInfo, FExecuteAction::CreateSP(this, &SAnimationEditorViewportTabBody::OnShowDisplayInfo, (int32)EDisplayInfoMode::None), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &SAnimationEditorViewportTabBody::IsShowingMeshInfo, (int32)EDisplayInfoMode::None))
1033 Вызывает CommandList.EndGroup()
1036 Вызывает CommandList.BeginGroup(TEXT("MaterialOverlay"))
1038 Вызывает CommandList.MapAction( ViewportShowMenuCommands.ShowOverlayNone, FExecuteAction::CreateSP(this, &SAnimationEditorViewportTabBody::OnShowOverlayNone), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &SAnimationEditorViewportTabBody::IsShowingOverlayNone))
1044 Вызывает CommandList.MapAction( ViewportShowMenuCommands.ShowBoneWeight, FExecuteAction::CreateSP(this, &SAnimationEditorViewportTabBody::OnShowOverlayBoneWeight), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &SAnimationEditorViewportTabBody::IsShowingOverlayBoneWeight))
1050 Вызывает CommandList.MapAction( ViewportShowMenuCommands.ShowMorphTargetVerts, FExecuteAction::CreateSP(this, &SAnimationEditorViewportTabBody::OnShowOverlayMorphTargetVert), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &SAnimationEditorViewportTabBody::IsShowingOverlayMorphTargetVerts))
1056 Вызывает CommandList.EndGroup()
1059 Вызывает CommandList.MapAction( ViewportShowMenuCommands.ShowSockets, FExecuteAction::CreateSP(this, &SAnimationEditorViewportTabBody::OnShowSockets), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &SAnimationEditorViewportTabBody::IsShowingSockets))
1066 Вызывает CommandList.MapAction( ViewportShowMenuCommands.ShowAttributes, FExecuteAction::CreateSP(this, &SAnimationEditorViewportTabBody::OnShowAttributes), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &SAnimationEditorViewportTabBody::IsShowingAttributes))
1073 Вызывает CommandList.BeginGroup(TEXT("BoneDrawingMode"))
1075 Вызывает CommandList.MapAction( ViewportShowMenuCommands.ShowBoneDrawNone, FExecuteAction::CreateSP(this, &SAnimationEditorViewportTabBody::OnSetBoneDrawMode, (int32)EBoneDrawMode::None), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &SAnimationEditorViewportTabBody::IsBoneDrawModeSet, (int32)EBoneDrawMode::None))
1081 Вызывает CommandList.MapAction( ViewportShowMenuCommands.ShowBoneDrawSelected, FExecuteAction::CreateSP(this, &SAnimationEditorViewportTabBody::OnSetBoneDrawMode, (int32)EBoneDrawMode::Selected), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &SAnimationEditorViewportTabBody::IsBoneDrawModeSet, (int32)EBoneDrawMode::Selected))
1087 Вызывает CommandList.MapAction( ViewportShowMenuCommands.ShowBoneDrawSelectedAndParents, FExecuteAction::CreateSP(this, &SAnimationEditorViewportTabBody::OnSetBoneDrawMode, (int32)EBoneDrawMode::SelectedAndParents), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &SAnimationEditorViewportTabBody::IsBoneDrawModeSet, (int32)EBoneDrawMode::SelectedAndParents))
1093 Вызывает CommandList.MapAction( ViewportShowMenuCommands.ShowBoneDrawSelectedAndChildren, FExecuteAction::CreateSP(this, &SAnimationEditorViewportTabBody::OnSetBoneDrawMode, (int32)EBoneDrawMode::SelectedAndChildren), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &SAnimationEditorViewportTabBody::IsBoneDrawModeSet, (int32)EBoneDrawMode::SelectedAndChildren))
1099 Вызывает CommandList.MapAction( ViewportShowMenuCommands.ShowBoneDrawSelectedAndParentsAndChildren, FExecuteAction::CreateSP(this, &SAnimationEditorViewportTabBody::OnSetBoneDrawMode, (int32)EBoneDrawMode::SelectedAndParentsAndChildren), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &SAnimationEditorViewportTabBody::IsBoneDrawModeSet, (int32)EBoneDrawMode::SelectedAndParentsAndChildren))
1105 Вызывает CommandList.MapAction( ViewportShowMenuCommands.ShowBoneDrawAll, FExecuteAction::CreateSP(this, &SAnimationEditorViewportTabBody::OnSetBoneDrawMode, (int32)EBoneDrawMode::All), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &SAnimationEditorViewportTabBody::IsBoneDrawModeSet, (int32)EBoneDrawMode::All))
1111 Вызывает CommandList.MapAction( ViewportShowMenuCommands.ToggleShowBoneDrawAll, FExecuteAction::CreateSP(this, &SAnimationEditorViewportTabBody::ToggleShowAllBones), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &SAnimationEditorViewportTabBody::IsBoneDrawModeSet, (int32)EBoneDrawMode::All))
1117 Вызывает CommandList.EndGroup()
1120 Вызывает CommandList.BeginGroup(TEXT("BoneLocalAxesMode"))
1122 Вызывает CommandList.MapAction( ViewportShowMenuCommands.ShowLocalAxesNone, FExecuteAction::CreateSP(this, &SAnimationEditorViewportTabBody::OnSetLocalAxesMode, (int32)ELocalAxesMode::None), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &SAnimationEditorViewportTabBody::IsLocalAxesModeSet, (int32)ELocalAxesMode::None))
1128 Вызывает CommandList.MapAction( ViewportShowMenuCommands.ShowLocalAxesSelected, FExecuteAction::CreateSP(this, &SAnimationEditorViewportTabBody::OnSetLocalAxesMode, (int32)ELocalAxesMode::Selected), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &SAnimationEditorViewportTabBody::IsLocalAxesModeSet, (int32)ELocalAxesMode::Selected))
1134 Вызывает CommandList.MapAction( ViewportShowMenuCommands.ShowLocalAxesAll, FExecuteAction::CreateSP(this, &SAnimationEditorViewportTabBody::OnSetLocalAxesMode, (int32)ELocalAxesMode::All), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &SAnimationEditorViewportTabBody::IsLocalAxesModeSet, (int32)ELocalAxesMode::All))
1140 Вызывает CommandList.EndGroup()
1143 Вызывает CommandList.MapAction( ViewportShowMenuCommands.EnableClothSimulation, FExecuteAction::CreateSP(this, &SAnimationEditorViewportTabBody::OnEnableClothSimulation), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &SAnimationEditorViewportTabBody::IsClothSimulationEnabled))
1149 Вызывает CommandList.MapAction( ViewportShowMenuCommands.ResetClothSimulation, FExecuteAction::CreateSP(this, &SAnimationEditorViewportTabBody::OnResetClothSimulation), FCanExecuteAction::CreateSP(this, &SAnimationEditorViewportTabBody::IsClothSimulationEnabled))
1154 Вызывает CommandList.MapAction( ViewportShowMenuCommands.PauseClothWithAnim, FExecuteAction::CreateSP(this, &SAnimationEditorViewportTabBody::OnPauseClothingSimWithAnim), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &SAnimationEditorViewportTabBody::IsPausingClothingSimWithAnim))
1160 Вызывает CommandList.BeginGroup(TEXT("ClothSectionDisplayMode"))
1162 Вызывает CommandList.MapAction( ViewportShowMenuCommands.ShowAllSections, FExecuteAction::CreateSP(this, &SAnimationEditorViewportTabBody::OnSetSectionsDisplayMode, ESectionDisplayMode::ShowAll), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &SAnimationEditorViewportTabBody::IsSectionsDisplayMode, ESectionDisplayMode::ShowAll))
1168 Вызывает CommandList.MapAction( ViewportShowMenuCommands.ShowOnlyClothSections, FExecuteAction::CreateSP(this, &SAnimationEditorViewportTabBody::OnSetSectionsDisplayMode, ESectionDisplayMode::ShowOnlyClothSections), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &SAnimationEditorViewportTabBody::IsSectionsDisplayMode, ESectionDisplayMode::ShowOnlyClothSections))
1174 Вызывает CommandList.MapAction( ViewportShowMenuCommands.HideOnlyClothSections, FExecuteAction::CreateSP(this, &SAnimationEditorViewportTabBody::OnSetSectionsDisplayMode, ESectionDisplayMode::HideOnlyClothSections), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &SAnimationEditorViewportTabBody::IsSectionsDisplayMode, ESectionDisplayMode::HideOnlyClothSections))
1180 Вызывает CommandList.EndGroup()
1182 Вызывает CommandList.BeginGroup(TEXT("TimecodeSettings"))
1184 Вызывает CommandList.MapAction( ViewportShowMenuCommands.ShowTimecode, FExecuteAction::CreateSP(this, &SAnimationEditorViewportTabBody::OnToggleShowTimecode), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &SAnimationEditorViewportTabBody::IsShowTimecode))
1190 Вызывает CommandList.EndGroup()
1193 Вызывает GetPreviewScene()->RegisterOnSelectedLODChanged(FOnSelectedLODChanged::CreateSP(this, &SAnimationEditorViewportTabBody::OnLODModelChanged))
1195 Объявляет — const FAnimViewportLODCommands& ViewportLODMenuCommands = FAnimViewportLODCommands::Get();
1197 Вызывает CommandList.BeginGroup(TEXT("LOD"))
1199 Объявляет — UDebugSkelMeshComponent* PreviewComponent = GetPreviewScene()->GetPreviewMeshComponent();
1201 Если (PreviewComponent)
1204   Вызывает CommandList.MapAction( ViewportLODMenuCommands.LODDebug, FExecuteAction::CreateSP(this, &SAnimationEditorViewportTabBody::OnSetLODTrackDebuggedInstance), FCanExecuteAction::CreateLambda([PreviewComponent]() { return PreviewComponent->PreviewInstance ? (bool)PreviewComponent->PreviewInstance->GetDebugSkeletalMeshComponent() : false; }), FIsActionChecked::CreateLambda([PreviewComponent]() { return PreviewComponent->IsTrackingAttachedLOD(); }), FIsActionButtonVisible::CreateLambda([PreviewComponent]() { return PreviewComponent->PreviewInstance ? (bool)PreviewComponent->PreviewInstance->GetDebugSkeletalMeshComponent() : false; }))
1211   Вызывает PreviewComponent->RegisterOnDebugForceLODChangedDelegate(FOnDebugForceLODChanged::CreateSP(this, &SAnimationEditorViewportTabBody::OnDebugForcedLODChanged))
1215 Вызывает CommandList.MapAction( ViewportLODMenuCommands.LODAuto, FExecuteAction::CreateSP(this, &SAnimationEditorViewportTabBody::OnSetLODModel, 0), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &SAnimationEditorViewportTabBody::IsLODModelSelected, 0))
1222 Вызывает CommandList.MapAction( ViewportLODMenuCommands.LOD0, FExecuteAction::CreateSP(this, &SAnimationEditorViewportTabBody::OnSetLODModel, 1), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &SAnimationEditorViewportTabBody::IsLODModelSelected, 1))
1230 Вызывает CommandList.EndGroup()
1232 Вызывает CommandList.MapAction( ViewportShowMenuCommands.AutoAlignFloorToMesh, FExecuteAction::CreateSP(this, &SAnimationEditorViewportTabBody::OnToggleAutoAlignFloor), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &SAnimationEditorViewportTabBody::IsAutoAlignFloor))
1239 Объявляет — const FAnimViewportPlaybackCommands& ViewportPlaybackCommands = FAnimViewportPlaybackCommands::Get();
1241 Вызывает CommandList.MapAction( ViewportShowMenuCommands.MuteAudio, FExecuteAction::CreateSP(this, &SAnimationEditorViewportTabBody::OnToggleMuteAudio), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &SAnimationEditorViewportTabBody::IsAudioMuted))
1247 Вызывает CommandList.MapAction( ViewportShowMenuCommands.UseAudioAttenuation, FExecuteAction::CreateSP(this, &SAnimationEditorViewportTabBody::OnToggleUseAudioAttenuation), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &SAnimationEditorViewportTabBody::IsAudioAttenuationEnabled))
1253 Вызывает CommandList.BeginGroup(TEXT("RootMotion"))
1255 Вызывает CommandList.MapAction( ViewportShowMenuCommands.DoNotProcessRootMotion, FExecuteAction::CreateSP(this, &SAnimationEditorViewportTabBody::SetProcessRootMotionMode, EProcessRootMotionMode::Ignore), FIsActionChecked::CreateSP(this, &SAnimationEditorViewportTabBody::CanUseProcessRootMotionMode, EProcessRootMotionMode::Ignore), FIsActionChecked::CreateSP(this, &SAnimationEditorViewportTabBody::IsProcessRootMotionModeSet, EProcessRootMotionMode::Ignore))
1261 Вызывает CommandList.MapAction( ViewportShowMenuCommands.ProcessRootMotionLoopAndReset, FExecuteAction::CreateSP(this, &SAnimationEditorViewportTabBody::SetProcessRootMotionMode, EProcessRootMotionMode::LoopAndReset), FIsActionChecked::CreateSP(this, &SAnimationEditorViewportTabBody::CanUseProcessRootMotionMode, EProcessRootMotionMode::LoopAndReset), FIsActionChecked::CreateSP(this, &SAnimationEditorViewportTabBody::IsProcessRootMotionModeSet, EProcessRootMotionMode::LoopAndReset))
1267 Вызывает CommandList.MapAction( ViewportShowMenuCommands.ProcessRootMotionLoop, FExecuteAction::CreateSP(this, &SAnimationEditorViewportTabBody::SetProcessRootMotionMode, EProcessRootMotionMode::Loop), FIsActionChecked::CreateSP(this, &SAnimationEditorViewportTabBody::CanUseProcessRootMotionMode, EProcessRootMotionMode::Loop), FIsActionChecked::CreateSP(this, &SAnimationEditorViewportTabBody::IsProcessRootMotionModeSet, EProcessRootMotionMode::Loop))
1273 Вызывает CommandList.MapAction( ViewportShowMenuCommands.DoNotVisualizeRootMotion, FExecuteAction::CreateSP(this, &SAnimationEditorViewportTabBody::SetVisualizeRootMotionMode, EVisualizeRootMotionMode::None), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &SAnimationEditorViewportTabBody::IsVisualizeRootMotionModeSet, EVisualizeRootMotionMode::None))
1279 Вызывает CommandList.MapAction( ViewportShowMenuCommands.VisualizeRootMotionTrajectory, FExecuteAction::CreateSP(this, &SAnimationEditorViewportTabBody::SetVisualizeRootMotionMode, EVisualizeRootMotionMode::Trajectory), FIsActionChecked::CreateSP(this, &SAnimationEditorViewportTabBody::CanVisualizeRootMotion), FIsActionChecked::CreateSP(this, &SAnimationEditorViewportTabBody::IsVisualizeRootMotionModeSet, EVisualizeRootMotionMode::Trajectory))
1285 Вызывает CommandList.MapAction( ViewportShowMenuCommands.VisualizeRootMotionTrajectoryAndOrientation, FExecuteAction::CreateSP(this, &SAnimationEditorViewportTabBody::SetVisualizeRootMotionMode, EVisualizeRootMotionMode::TrajectoryAndOrientation), FIsActionChecked::CreateSP(this, &SAnimationEditorViewportTabBody::CanVisualizeRootMotion), FIsActionChecked::CreateSP(this, &SAnimationEditorViewportTabBody::IsVisualizeRootMotionModeSet, EVisualizeRootMotionMode::TrajectoryAndOrientation))
1291 Вызывает CommandList.MapAction( ViewportShowMenuCommands.ShowNotificationVisualizations, FExecuteAction::CreateSP(this, &SAnimationEditorViewportTabBody::ToggleNotificationVisualizations), FIsActionChecked(), FIsActionChecked::CreateSP(this, &SAnimationEditorViewportTabBody::IsNotificationVisualizationsEnabled))
1297 Вызывает CommandList.MapAction( ViewportShowMenuCommands.ShowAssetUserDataVisualizations, FExecuteAction::CreateSP(this, &SAnimationEditorViewportTabBody::ToggleAssetUserDataVisualizations), FIsActionChecked(), FIsActionChecked::CreateSP(this, &SAnimationEditorViewportTabBody::IsAssetUserDataVisualizationsEnabled))
1303 Вызывает CommandList.EndGroup()
1305 Вызывает CommandList.MapAction( ViewportShowMenuCommands.DisablePostProcessBlueprint, FExecuteAction::CreateSP(this, &SAnimationEditorViewportTabBody::OnToggleDisablePostProcess), FCanExecuteAction::CreateSP(this, &SAnimationEditorViewportTabBody::CanDisablePostProcess), FIsActionChecked::CreateSP(this, &SAnimationEditorViewportTabBody::IsDisablePostProcessChecked))
1311 Вызывает CommandList.BeginGroup(TEXT("TurnTableSpeeds"))
1314 Цикл — for (int32 i = 0; i < int(EAnimationPlaybackSpeeds::NumPlaybackSpeeds); ++i)
1316   Вызывает CommandList.MapAction( ViewportPlaybackCommands.TurnTableSpeeds[i], FExecuteAction::CreateSP(this, &SAnimationEditorViewportTabBody::OnSetTurnTableSpeed, i), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &SAnimationEditorViewportTabBody::IsTurnTableSpeedSelected, i))
1323 Вызывает CommandList.EndGroup()
1325 Вызывает CommandList.BeginGroup(TEXT("TurnTableMode"))
1327 Вызывает CommandList.MapAction( ViewportPlaybackCommands.PersonaTurnTablePlay, FExecuteAction::CreateSP(this, &SAnimationEditorViewportTabBody::OnSetTurnTableMode, int32(EPersonaTurnTableMode::Playing)), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &SAnimationEditorViewportTabBody::IsTurnTableModeSelected, int32(EPersonaTurnTableMode::Playing)))
1333 Вызывает CommandList.MapAction( ViewportPlaybackCommands.PersonaTurnTablePause, FExecuteAction::CreateSP(this, &SAnimationEditorViewportTabBody::OnSetTurnTableMode, int32(EPersonaTurnTableMode::Paused)), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &SAnimationEditorViewportTabBody::IsTurnTableModeSelected, int32(EPersonaTurnTableMode::Paused)))
1339 Вызывает CommandList.MapAction( ViewportPlaybackCommands.PersonaTurnTableStop, FExecuteAction::CreateSP(this, &SAnimationEditorViewportTabBody::OnSetTurnTableMode, int32(EPersonaTurnTableMode::Stopped)), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &SAnimationEditorViewportTabBody::IsTurnTableModeSelected, int32(EPersonaTurnTableMode::Stopped)))
1345 Вызывает CommandList.EndGroup()
1347 Вызывает CommandList.MapAction( FEditorViewportCommands::Get().FocusViewportToSelection, FExecuteAction::CreateSP(this, &SAnimationEditorViewportTabBody::HandleFocusCamera))
1351 Если (const TSharedPtr<FAssetEditorToolkit>& AssetEditorToolkit = GetAssetEditorToolkit())
1353   Объявляет — TSharedPtr<FUICommandList> ToolkitCommandList = ConstCastSharedRef<FUICommandList>(AssetEditorToolkit->GetToolkitCommands());
1355   Вызывает ToolkitCommandList->Append(UICommandList->AsShared())
1358 Вызывает PinnedCommands->BindCommandList(UICommandList.ToSharedRef())
1360 Если (TSharedPtr<FAnimationEditorPreviewScene> AnimationEditorPreviewScene = PreviewScenePtr.Pin())
1362   Вызывает PinnedCommands->BindCommandList(AnimationEditorPreviewScene->GetPinnedCommandList().ToSharedRef())
```

<a id="sym-1072318"></a>

## SAnimationEditorViewportTabBody::BindCommands::__anone2aec2770602

Source/Editor/Persona/Private/SAnimationEditorViewport.cpp, строка 1207 · function

```
SAnimationEditorViewportTabBody::BindCommands::__anone2aec2770602()
```

Лямбда AST · строки 1207–1207

```
1207 Захват лямбды — [PreviewComponent]
1207 Возвращает PreviewComponent->PreviewInstance ? (bool)PreviewComponent->PreviewInstance->GetDebugSkeletalMeshComponent() : false
```

<a id="sym-1072319"></a>

## SAnimationEditorViewportTabBody::BindCommands::__anone2aec2770702

Source/Editor/Persona/Private/SAnimationEditorViewport.cpp, строка 1208 · function

```
SAnimationEditorViewportTabBody::BindCommands::__anone2aec2770702()
```

Лямбда AST · строки 1208–1208

```
1208 Захват лямбды — [PreviewComponent]
1208 Возвращает PreviewComponent->IsTrackingAttachedLOD()
```

<a id="sym-1072320"></a>

## SAnimationEditorViewportTabBody::BindCommands::__anone2aec2770802

Source/Editor/Persona/Private/SAnimationEditorViewport.cpp, строка 1209 · function

```
SAnimationEditorViewportTabBody::BindCommands::__anone2aec2770802()
```

Лямбда AST · строки 1209–1209

```
1209 Захват лямбды — [PreviewComponent]
1209 Возвращает PreviewComponent->PreviewInstance ? (bool)PreviewComponent->PreviewInstance->GetDebugSkeletalMeshComponent() : false
```

<a id="sym-1072321"></a>

## SAnimationEditorViewportTabBody::OnSetTurnTableSpeed

Source/Editor/Persona/Private/SAnimationEditorViewport.cpp, строка 1366 · function

```
void SAnimationEditorViewportTabBody::OnSetTurnTableSpeed(int32 SpeedIndex)
```

AST · строки 1366–1379

```
1368 Записывает в SelectedTurnTableSpeed значение (EAnimationPlaybackSpeeds::Type)SpeedIndex
1370 Объявляет — UDebugSkelMeshComponent* PreviewComponent = GetPreviewScene()->GetPreviewMeshComponent();
1371 Если (PreviewComponent)
1373   Объявляет — const float TurnTableSpeed = (SelectedTurnTableSpeed == EAnimationPlaybackSpeeds::Custom) ? GetCustomTurnTableSpeed() : EAnimationPlaybackSpeeds::Values[SelectedTurnTableSpeed];
1377   Записывает в PreviewComponent->TurnTableSpeedScaling значение TurnTableSpeed
```

<a id="sym-1072322"></a>

## SAnimationEditorViewportTabBody::IsTurnTableSpeedSelected

Source/Editor/Persona/Private/SAnimationEditorViewport.cpp, строка 1381 · function

```
bool SAnimationEditorViewportTabBody::IsTurnTableSpeedSelected(int32 SpeedIndex) const
```

AST · строки 1381–1384

```
1383 Возвращает (SelectedTurnTableSpeed == SpeedIndex)
```

<a id="sym-1072323"></a>

## SAnimationEditorViewportTabBody::OnSetTurnTableMode

Source/Editor/Persona/Private/SAnimationEditorViewport.cpp, строка 1386 · function

```
void SAnimationEditorViewportTabBody::OnSetTurnTableMode(int32 ModeIndex)
```

AST · строки 1386–1395

```
1388 Записывает в SelectedTurnTableMode значение (EPersonaTurnTableMode::Type)ModeIndex
1390 Объявляет — UDebugSkelMeshComponent* PreviewComponent = GetPreviewScene()->GetPreviewMeshComponent();
1391 Если (PreviewComponent)
1393   Вызывает PreviewComponent->SetTurnTableMode(SelectedTurnTableMode)
```

<a id="sym-1072324"></a>

## SAnimationEditorViewportTabBody::IsTurnTableModeSelected

Source/Editor/Persona/Private/SAnimationEditorViewport.cpp, строка 1397 · function

```
bool SAnimationEditorViewportTabBody::IsTurnTableModeSelected(int32 ModeIndex) const
```

AST · строки 1397–1400

```
1399 Возвращает (SelectedTurnTableMode == ModeIndex)
```

<a id="sym-1072325"></a>

## SAnimationEditorViewportTabBody::GetLODModelCount

Source/Editor/Persona/Private/SAnimationEditorViewport.cpp, строка 1402 · function

```
int32 SAnimationEditorViewportTabBody::GetLODModelCount() const
```

AST · строки 1402–1410

```
1404 Объявляет — UDebugSkelMeshComponent* PreviewComponent = GetPreviewScene()->GetPreviewMeshComponent();
1405 Если ( PreviewComponent && PreviewComponent->GetSkeletalMeshAsset())
1407   Возвращает PreviewComponent->GetSkeletalMeshAsset()->GetResourceForRendering()->LODRenderData.Num()
1409 Возвращает 0
```

<a id="sym-1072326"></a>

## SAnimationEditorViewportTabBody::OnShowMorphTargets

Source/Editor/Persona/Private/SAnimationEditorViewport.cpp, строка 1412 · function

```
void SAnimationEditorViewportTabBody::OnShowMorphTargets()
```

AST · строки 1412–1420

```
1414 Вызывает ForEachDebugMesh([](UDebugSkelMeshComponent* InMesh) { InMesh->bDisableMorphTarget = !InMesh->bDisableMorphTarget; InMesh->MarkRenderStateDirty(); })
1419 Вызывает RefreshViewport()
```

<a id="sym-1072327"></a>

## SAnimationEditorViewportTabBody::OnShowMorphTargets::__anone2aec2770902

Source/Editor/Persona/Private/SAnimationEditorViewport.cpp, строка 1415 · function

```
SAnimationEditorViewportTabBody::OnShowMorphTargets::__anone2aec2770902(UDebugSkelMeshComponent* InMesh)
```

Лямбда AST · строки 1415–1418

```
1414 Захват лямбды — []
1416 Записывает в InMesh->bDisableMorphTarget значение !InMesh->bDisableMorphTarget
1417 Вызывает InMesh->MarkRenderStateDirty()
```

<a id="sym-1072328"></a>

## SAnimationEditorViewportTabBody::OnShowBoneNames

Source/Editor/Persona/Private/SAnimationEditorViewport.cpp, строка 1422 · function

```
void SAnimationEditorViewportTabBody::OnShowBoneNames()
```

AST · строки 1422–1435

```
1424 Вызывает ForEachDebugMesh([](UDebugSkelMeshComponent* InMesh) { InMesh->bShowBoneNames = !InMesh->bShowBoneNames; InMesh->MarkRenderStateDirty(); })
1429 Вызывает RefreshViewport()
1431 Если (const TSharedPtr<FAnimationViewportClient>& AnimViewportClient = GetAnimationViewportClient())
1433   Вызывает AnimViewportClient->UpdateBonesToDraw()
```

<a id="sym-1072329"></a>

## SAnimationEditorViewportTabBody::OnShowBoneNames::__anone2aec2770a02

Source/Editor/Persona/Private/SAnimationEditorViewport.cpp, строка 1425 · function

```
SAnimationEditorViewportTabBody::OnShowBoneNames::__anone2aec2770a02(UDebugSkelMeshComponent* InMesh)
```

Лямбда AST · строки 1425–1428

```
1424 Захват лямбды — []
1426 Записывает в InMesh->bShowBoneNames значение !InMesh->bShowBoneNames
1427 Вызывает InMesh->MarkRenderStateDirty()
```

<a id="sym-1072330"></a>

## SAnimationEditorViewportTabBody::OnShowRawAnimation

Source/Editor/Persona/Private/SAnimationEditorViewport.cpp, строка 1437 · function

```
void SAnimationEditorViewportTabBody::OnShowRawAnimation()
```

AST · строки 1437–1445

```
1439 Вызывает ForEachDebugMesh([](UDebugSkelMeshComponent* InMesh) { InMesh->bDisplayRawAnimation = !InMesh->bDisplayRawAnimation; InMesh->MarkRenderStateDirty(); })
1444 Вызывает RefreshViewport()
```

<a id="sym-1072331"></a>

## SAnimationEditorViewportTabBody::OnShowRawAnimation::__anone2aec2770b02

Source/Editor/Persona/Private/SAnimationEditorViewport.cpp, строка 1440 · function

```
SAnimationEditorViewportTabBody::OnShowRawAnimation::__anone2aec2770b02(UDebugSkelMeshComponent* InMesh)
```

Лямбда AST · строки 1440–1443

```
1439 Захват лямбды — []
1441 Записывает в InMesh->bDisplayRawAnimation значение !InMesh->bDisplayRawAnimation
1442 Вызывает InMesh->MarkRenderStateDirty()
```

<a id="sym-1072332"></a>

## SAnimationEditorViewportTabBody::OnShowNonRetargetedAnimation

Source/Editor/Persona/Private/SAnimationEditorViewport.cpp, строка 1447 · function

```
void SAnimationEditorViewportTabBody::OnShowNonRetargetedAnimation()
```

AST · строки 1447–1455

```
1449 Вызывает ForEachDebugMesh([](UDebugSkelMeshComponent* InMesh) { InMesh->bDisplayNonRetargetedPose = !InMesh->bDisplayNonRetargetedPose; InMesh->MarkRenderStateDirty(); })
1454 Вызывает RefreshViewport()
```

<a id="sym-1072333"></a>

## SAnimationEditorViewportTabBody::OnShowNonRetargetedAnimation::__anone2aec2770c02

Source/Editor/Persona/Private/SAnimationEditorViewport.cpp, строка 1450 · function

```
SAnimationEditorViewportTabBody::OnShowNonRetargetedAnimation::__anone2aec2770c02(UDebugSkelMeshComponent* InMesh)
```

Лямбда AST · строки 1450–1453

```
1449 Захват лямбды — []
1451 Записывает в InMesh->bDisplayNonRetargetedPose значение !InMesh->bDisplayNonRetargetedPose
1452 Вызывает InMesh->MarkRenderStateDirty()
```

<a id="sym-1072334"></a>

## SAnimationEditorViewportTabBody::OnShowSourceRawAnimation

Source/Editor/Persona/Private/SAnimationEditorViewport.cpp, строка 1457 · function

```
void SAnimationEditorViewportTabBody::OnShowSourceRawAnimation()
```

AST · строки 1457–1465

```
1459 Вызывает ForEachDebugMesh([](UDebugSkelMeshComponent* InMesh) { InMesh->bDisplaySourceAnimation = !InMesh->bDisplaySourceAnimation; InMesh->MarkRenderStateDirty(); })
1464 Вызывает RefreshViewport()
```

<a id="sym-1072335"></a>

## SAnimationEditorViewportTabBody::OnShowSourceRawAnimation::__anone2aec2770d02

Source/Editor/Persona/Private/SAnimationEditorViewport.cpp, строка 1460 · function

```
SAnimationEditorViewportTabBody::OnShowSourceRawAnimation::__anone2aec2770d02(UDebugSkelMeshComponent* InMesh)
```

Лямбда AST · строки 1460–1463

```
1459 Захват лямбды — []
1461 Записывает в InMesh->bDisplaySourceAnimation значение !InMesh->bDisplaySourceAnimation
1462 Вызывает InMesh->MarkRenderStateDirty()
```

<a id="sym-1072336"></a>

## SAnimationEditorViewportTabBody::OnShowBakedAnimation

Source/Editor/Persona/Private/SAnimationEditorViewport.cpp, строка 1467 · function

```
void SAnimationEditorViewportTabBody::OnShowBakedAnimation()
```

AST · строки 1467–1475

```
1469 Вызывает ForEachDebugMesh([](UDebugSkelMeshComponent* InMesh) { InMesh->bDisplayBakedAnimation = !InMesh->bDisplayBakedAnimation; InMesh->MarkRenderStateDirty(); })
1474 Вызывает RefreshViewport()
```

<a id="sym-1072337"></a>

## SAnimationEditorViewportTabBody::OnShowBakedAnimation::__anone2aec2770e02

Source/Editor/Persona/Private/SAnimationEditorViewport.cpp, строка 1470 · function

```
SAnimationEditorViewportTabBody::OnShowBakedAnimation::__anone2aec2770e02(UDebugSkelMeshComponent* InMesh)
```

Лямбда AST · строки 1470–1473

```
1469 Захват лямбды — []
1471 Записывает в InMesh->bDisplayBakedAnimation значение !InMesh->bDisplayBakedAnimation
1472 Вызывает InMesh->MarkRenderStateDirty()
```

<a id="sym-1072338"></a>

## SAnimationEditorViewportTabBody::OnShowAdditiveBase

Source/Editor/Persona/Private/SAnimationEditorViewport.cpp, строка 1477 · function

```
void SAnimationEditorViewportTabBody::OnShowAdditiveBase()
```

AST · строки 1477–1485

```
1479 Вызывает ForEachDebugMesh([](UDebugSkelMeshComponent* InMesh) { InMesh->bDisplayAdditiveBasePose = !InMesh->bDisplayAdditiveBasePose; InMesh->MarkRenderStateDirty(); })
1484 Вызывает RefreshViewport()
```

<a id="sym-1072339"></a>

## SAnimationEditorViewportTabBody::OnShowAdditiveBase::__anone2aec2770f02

Source/Editor/Persona/Private/SAnimationEditorViewport.cpp, строка 1480 · function

```
SAnimationEditorViewportTabBody::OnShowAdditiveBase::__anone2aec2770f02(UDebugSkelMeshComponent* InMesh)
```

Лямбда AST · строки 1480–1483

```
1479 Захват лямбды — []
1481 Записывает в InMesh->bDisplayAdditiveBasePose значение !InMesh->bDisplayAdditiveBasePose
1482 Вызывает InMesh->MarkRenderStateDirty()
```

<a id="sym-1072340"></a>

## SAnimationEditorViewportTabBody::IsPreviewingAnimation

Source/Editor/Persona/Private/SAnimationEditorViewport.cpp, строка 1487 · function

```
bool SAnimationEditorViewportTabBody::IsPreviewingAnimation() const
```

AST · строки 1487–1491

```
1489 Объявляет — UDebugSkelMeshComponent* PreviewComponent = GetPreviewScene()->GetPreviewMeshComponent();
1490 Возвращает (PreviewComponent && PreviewComponent->PreviewInstance && (PreviewComponent->PreviewInstance == PreviewComponent->GetAnimInstance()))
```

<a id="sym-1072341"></a>

## SAnimationEditorViewportTabBody::IsShowingMorphTargets

Source/Editor/Persona/Private/SAnimationEditorViewport.cpp, строка 1493 · function

```
bool SAnimationEditorViewportTabBody::IsShowingMorphTargets() const
```

AST · строки 1493–1497

```
1495 Объявляет — UDebugSkelMeshComponent* PreviewComponent = GetPreviewScene()->GetPreviewMeshComponent();
1496 Возвращает PreviewComponent != NULL && PreviewComponent->bDisableMorphTarget == false
```

<a id="sym-1072342"></a>

## SAnimationEditorViewportTabBody::IsShowingBoneNames

Source/Editor/Persona/Private/SAnimationEditorViewport.cpp, строка 1499 · function

```
bool SAnimationEditorViewportTabBody::IsShowingBoneNames() const
```

AST · строки 1499–1503

```
1501 Объявляет — UDebugSkelMeshComponent* PreviewComponent = GetPreviewScene()->GetPreviewMeshComponent();
1502 Возвращает PreviewComponent != NULL && PreviewComponent->bShowBoneNames
```

<a id="sym-1072343"></a>

## SAnimationEditorViewportTabBody::OnShowBoneColors

Source/Editor/Persona/Private/SAnimationEditorViewport.cpp, строка 1505 · function

```
void SAnimationEditorViewportTabBody::OnShowBoneColors()
```

AST · строки 1505–1514

```
1507 Вызывает ForEachDebugMesh([](UDebugSkelMeshComponent* InMesh) { UPersonaOptions* Settings = GetMutableDefault<UPersonaOptions>(); Settings->bShowBoneColors = !Settings->bShowBoneColors; InMesh->MarkRenderStateDirty(); })
1513 Вызывает RefreshViewport()
```

<a id="sym-1072344"></a>

## SAnimationEditorViewportTabBody::OnShowBoneColors::__anone2aec2771002

Source/Editor/Persona/Private/SAnimationEditorViewport.cpp, строка 1508 · function

```
SAnimationEditorViewportTabBody::OnShowBoneColors::__anone2aec2771002(UDebugSkelMeshComponent* InMesh)
```

Лямбда AST · строки 1508–1512

```
1507 Захват лямбды — []
1509 Объявляет — UPersonaOptions* Settings = GetMutableDefault<UPersonaOptions>();
1510 Записывает в Settings->bShowBoneColors значение !Settings->bShowBoneColors
1511 Вызывает InMesh->MarkRenderStateDirty()
```

<a id="sym-1072345"></a>

## SAnimationEditorViewportTabBody::IsShowingBoneColors

Source/Editor/Persona/Private/SAnimationEditorViewport.cpp, строка 1516 · function

```
bool SAnimationEditorViewportTabBody::IsShowingBoneColors() const
```

AST · строки 1516–1520

```
1518 Объявляет — const UDebugSkelMeshComponent* PreviewComponent = GetPreviewScene()->GetPreviewMeshComponent();
1519 Возвращает PreviewComponent && GetDefault<UPersonaOptions>()->bShowBoneColors
```

<a id="sym-1072346"></a>

## SAnimationEditorViewportTabBody::IsShowingRawAnimation

Source/Editor/Persona/Private/SAnimationEditorViewport.cpp, строка 1522 · function

```
bool SAnimationEditorViewportTabBody::IsShowingRawAnimation() const
```

AST · строки 1522–1526

```
1524 Объявляет — UDebugSkelMeshComponent* PreviewComponent = GetPreviewScene()->GetPreviewMeshComponent();
1525 Возвращает PreviewComponent != NULL && PreviewComponent->bDisplayRawAnimation
```

<a id="sym-1072347"></a>

## SAnimationEditorViewportTabBody::OnToggleDisablePostProcess

Source/Editor/Persona/Private/SAnimationEditorViewport.cpp, строка 1528 · function

```
void SAnimationEditorViewportTabBody::OnToggleDisablePostProcess()
```

AST · строки 1528–1536

```
1530 Вызывает ForEachDebugMesh([](UDebugSkelMeshComponent* InMesh) { InMesh->ToggleDisablePostProcessBlueprint(); })
1535 Вызывает AddPostProcessNotification()
```

<a id="sym-1072348"></a>

## SAnimationEditorViewportTabBody::OnToggleDisablePostProcess::__anone2aec2771102

Source/Editor/Persona/Private/SAnimationEditorViewport.cpp, строка 1531 · function

```
SAnimationEditorViewportTabBody::OnToggleDisablePostProcess::__anone2aec2771102(UDebugSkelMeshComponent* InMesh)
```

Лямбда AST · строки 1531–1533

```
1530 Захват лямбды — []
1532 Вызывает InMesh->ToggleDisablePostProcessBlueprint()
```

<a id="sym-1072349"></a>

## SAnimationEditorViewportTabBody::CanDisablePostProcess

Source/Editor/Persona/Private/SAnimationEditorViewport.cpp, строка 1538 · function

```
bool SAnimationEditorViewportTabBody::CanDisablePostProcess() const
```

AST · строки 1538–1549

```
1540 Объявляет — const TArray<UDebugSkelMeshComponent*> PreviewMeshComponents = GetPreviewScene()->GetAllPreviewMeshComponents();
1541 Перебор — for (const UDebugSkelMeshComponent* PreviewMeshComponent : PreviewMeshComponents)
1543   Если (PreviewMeshComponent->PostProcessAnimInstance && PreviewMeshComponent->IsVisible())
1545     Возвращает true
1548 Возвращает false
```

<a id="sym-1072350"></a>

## SAnimationEditorViewportTabBody::IsDisablePostProcessChecked

Source/Editor/Persona/Private/SAnimationEditorViewport.cpp, строка 1551 · function

```
bool SAnimationEditorViewportTabBody::IsDisablePostProcessChecked()
```

AST · строки 1551–1563

```
1553 Объявляет — TArray<UDebugSkelMeshComponent*> PreviewMeshComponents = GetPreviewScene()->GetAllPreviewMeshComponents();
1554 Перебор — for (UDebugSkelMeshComponent* PreviewMeshComponent : PreviewMeshComponents)
1556   Если (PreviewMeshComponent->GetDisablePostProcessBlueprint())
1558     Возвращает true
1562 Возвращает false
```

<a id="sym-1072351"></a>

## SAnimationEditorViewportTabBody::IsShowingNonRetargetedPose

Source/Editor/Persona/Private/SAnimationEditorViewport.cpp, строка 1565 · function

```
bool SAnimationEditorViewportTabBody::IsShowingNonRetargetedPose() const
```

AST · строки 1565–1569

```
1567 Объявляет — UDebugSkelMeshComponent* PreviewComponent = GetPreviewScene()->GetPreviewMeshComponent();
1568 Возвращает PreviewComponent != NULL && PreviewComponent->bDisplayNonRetargetedPose
```

<a id="sym-1072352"></a>

## SAnimationEditorViewportTabBody::IsShowingAdditiveBase

Source/Editor/Persona/Private/SAnimationEditorViewport.cpp, строка 1571 · function

```
bool SAnimationEditorViewportTabBody::IsShowingAdditiveBase() const
```

AST · строки 1571–1575

```
1573 Объявляет — UDebugSkelMeshComponent* PreviewComponent = GetPreviewScene()->GetPreviewMeshComponent();
1574 Возвращает PreviewComponent != NULL && PreviewComponent->bDisplayAdditiveBasePose
```

<a id="sym-1072353"></a>

## SAnimationEditorViewportTabBody::IsShowingSourceRawAnimation

Source/Editor/Persona/Private/SAnimationEditorViewport.cpp, строка 1577 · function

```
bool SAnimationEditorViewportTabBody::IsShowingSourceRawAnimation() const
```

AST · строки 1577–1581

```
1579 Объявляет — UDebugSkelMeshComponent* PreviewComponent = GetPreviewScene()->GetPreviewMeshComponent();
1580 Возвращает PreviewComponent != NULL && PreviewComponent->bDisplaySourceAnimation
```

<a id="sym-1072354"></a>

## SAnimationEditorViewportTabBody::IsShowingBakedAnimation

Source/Editor/Persona/Private/SAnimationEditorViewport.cpp, строка 1583 · function

```
bool SAnimationEditorViewportTabBody::IsShowingBakedAnimation() const
```

AST · строки 1583–1587

```
1585 Объявляет — UDebugSkelMeshComponent* PreviewComponent = GetPreviewScene()->GetPreviewMeshComponent();
1586 Возвращает PreviewComponent != NULL && PreviewComponent->bDisplayBakedAnimation
```

<a id="sym-1072355"></a>

## SAnimationEditorViewportTabBody::OnShowDisplayInfo

Source/Editor/Persona/Private/SAnimationEditorViewport.cpp, строка 1589 · function

```
void SAnimationEditorViewportTabBody::OnShowDisplayInfo(int32 DisplayInfoMode)
```

AST · строки 1589–1595

```
1591 Если (const TSharedPtr<FAnimationViewportClient>& AnimViewportClient = GetAnimationViewportClient())
1593   Вызывает AnimViewportClient->OnSetShowMeshStats(DisplayInfoMode)
```

<a id="sym-1072356"></a>

## SAnimationEditorViewportTabBody::IsShowingMeshInfo

Source/Editor/Persona/Private/SAnimationEditorViewport.cpp, строка 1597 · function

```
bool SAnimationEditorViewportTabBody::IsShowingMeshInfo(int32 DisplayInfoMode) const
```

AST · строки 1597–1605

```
1599 Если (const TSharedPtr<FAnimationViewportClient>& AnimViewportClient = GetAnimationViewportClient())
1601   Возвращает AnimViewportClient->GetShowMeshStats() == DisplayInfoMode
1604 Возвращает false
```

<a id="sym-1072357"></a>

## SAnimationEditorViewportTabBody::OnShowOverlayNone

Source/Editor/Persona/Private/SAnimationEditorViewport.cpp, строка 1607 · function

```
void SAnimationEditorViewportTabBody::OnShowOverlayNone()
```

AST · строки 1607–1618

```
1609 Вызывает ForEachDebugMesh([](UDebugSkelMeshComponent* PreviewMeshComponent) { PreviewMeshComponent->SetShowBoneWeight(false); PreviewMeshComponent->SetShowMorphTargetVerts(false); PreviewMeshComponent->MarkRenderStateDirty(); })
1616 Вызывает UpdateShowFlagForMeshEdges()
1617 Вызывает RefreshViewport()
```

<a id="sym-1072358"></a>

## SAnimationEditorViewportTabBody::OnShowOverlayNone::__anone2aec2771202

Source/Editor/Persona/Private/SAnimationEditorViewport.cpp, строка 1610 · function

```
SAnimationEditorViewportTabBody::OnShowOverlayNone::__anone2aec2771202(UDebugSkelMeshComponent* PreviewMeshComponent)
```

Лямбда AST · строки 1610–1614

```
1609 Захват лямбды — []
1611 Вызывает PreviewMeshComponent->SetShowBoneWeight(false)
1612 Вызывает PreviewMeshComponent->SetShowMorphTargetVerts(false)
1613 Вызывает PreviewMeshComponent->MarkRenderStateDirty()
```

<a id="sym-1072359"></a>

## SAnimationEditorViewportTabBody::IsShowingOverlayNone

Source/Editor/Persona/Private/SAnimationEditorViewport.cpp, строка 1620 · function

```
bool SAnimationEditorViewportTabBody::IsShowingOverlayNone() const
```

AST · строки 1620–1624

```
1622 Объявляет — UDebugSkelMeshComponent* PreviewComponent = GetPreviewScene()->GetPreviewMeshComponent();
1623 Возвращает PreviewComponent != NULL && !PreviewComponent->bDrawBoneInfluences && !PreviewComponent->bDrawMorphTargetVerts
```

<a id="sym-1072360"></a>

## SAnimationEditorViewportTabBody::OnShowOverlayBoneWeight

Source/Editor/Persona/Private/SAnimationEditorViewport.cpp, строка 1626 · function

```
void SAnimationEditorViewportTabBody::OnShowOverlayBoneWeight()
```

AST · строки 1626–1636

```
1628 Вызывает ForEachDebugMesh([](UDebugSkelMeshComponent* PreviewMeshComponent) { PreviewMeshComponent->SetShowBoneWeight( !PreviewMeshComponent->bDrawBoneInfluences ); PreviewMeshComponent->MarkRenderStateDirty(); })
1634 Вызывает UpdateShowFlagForMeshEdges()
1635 Вызывает RefreshViewport()
```

<a id="sym-1072361"></a>

## SAnimationEditorViewportTabBody::OnShowOverlayBoneWeight::__anone2aec2771302

Source/Editor/Persona/Private/SAnimationEditorViewport.cpp, строка 1629 · function

```
SAnimationEditorViewportTabBody::OnShowOverlayBoneWeight::__anone2aec2771302(UDebugSkelMeshComponent* PreviewMeshComponent)
```

Лямбда AST · строки 1629–1632

```
1628 Захват лямбды — []
1630 Вызывает PreviewMeshComponent->SetShowBoneWeight( !PreviewMeshComponent->bDrawBoneInfluences )
1631 Вызывает PreviewMeshComponent->MarkRenderStateDirty()
```

<a id="sym-1072362"></a>

## SAnimationEditorViewportTabBody::IsShowingOverlayBoneWeight

Source/Editor/Persona/Private/SAnimationEditorViewport.cpp, строка 1638 · function

```
bool SAnimationEditorViewportTabBody::IsShowingOverlayBoneWeight() const
```

AST · строки 1638–1642

```
1640 Объявляет — UDebugSkelMeshComponent* PreviewComponent = GetPreviewScene()->GetPreviewMeshComponent();
1641 Возвращает PreviewComponent != NULL && PreviewComponent->bDrawBoneInfluences
```

<a id="sym-1072363"></a>

## SAnimationEditorViewportTabBody::OnShowOverlayMorphTargetVert

Source/Editor/Persona/Private/SAnimationEditorViewport.cpp, строка 1644 · function

```
void SAnimationEditorViewportTabBody::OnShowOverlayMorphTargetVert()
```

AST · строки 1644–1654

```
1646 Вызывает ForEachDebugMesh([](UDebugSkelMeshComponent* PreviewMeshComponent) { PreviewMeshComponent->SetShowMorphTargetVerts(!PreviewMeshComponent->bDrawMorphTargetVerts); PreviewMeshComponent->MarkRenderStateDirty(); })
1652 Вызывает UpdateShowFlagForMeshEdges()
1653 Вызывает RefreshViewport()
```

<a id="sym-1072364"></a>

## SAnimationEditorViewportTabBody::OnShowOverlayMorphTargetVert::__anone2aec2771402

Source/Editor/Persona/Private/SAnimationEditorViewport.cpp, строка 1647 · function

```
SAnimationEditorViewportTabBody::OnShowOverlayMorphTargetVert::__anone2aec2771402(UDebugSkelMeshComponent* PreviewMeshComponent)
```

Лямбда AST · строки 1647–1650

```
1646 Захват лямбды — []
1648 Вызывает PreviewMeshComponent->SetShowMorphTargetVerts(!PreviewMeshComponent->bDrawMorphTargetVerts)
1649 Вызывает PreviewMeshComponent->MarkRenderStateDirty()
```

<a id="sym-1072365"></a>

## SAnimationEditorViewportTabBody::IsShowingOverlayMorphTargetVerts

Source/Editor/Persona/Private/SAnimationEditorViewport.cpp, строка 1656 · function

```
bool SAnimationEditorViewportTabBody::IsShowingOverlayMorphTargetVerts() const
```

AST · строки 1656–1660

```
1658 Объявляет — UDebugSkelMeshComponent* PreviewComponent = GetPreviewScene()->GetPreviewMeshComponent();
1659 Возвращает PreviewComponent != NULL && PreviewComponent->bDrawMorphTargetVerts
```

<a id="sym-1072366"></a>

## SAnimationEditorViewportTabBody::SetBoneDrawSize

Source/Editor/Persona/Private/SAnimationEditorViewport.cpp, строка 1662 · function

```
void SAnimationEditorViewportTabBody::SetBoneDrawSize(float BoneDrawSize)
```

AST · строки 1662–1668

```
1664 Если (const TSharedPtr<FAnimationViewportClient>& AnimViewportClient = GetAnimationViewportClient())
1666   Вызывает AnimViewportClient->SetBoneDrawSize(BoneDrawSize)
```

<a id="sym-1072367"></a>

## SAnimationEditorViewportTabBody::GetBoneDrawSize

Source/Editor/Persona/Private/SAnimationEditorViewport.cpp, строка 1670 · function

```
float SAnimationEditorViewportTabBody::GetBoneDrawSize() const
```

AST · строки 1670–1678

```
1672 Если (const TSharedPtr<FAnimationViewportClient>& AnimViewportClient = GetAnimationViewportClient())
1674   Возвращает AnimViewportClient->GetBoneDrawSize()
1677 Возвращает 0.0f
```

<a id="sym-1072368"></a>

## SAnimationEditorViewportTabBody::SetCustomTurnTableSpeed

Source/Editor/Persona/Private/SAnimationEditorViewport.cpp, строка 1680 · function

```
void SAnimationEditorViewportTabBody::SetCustomTurnTableSpeed(float InCustomTurnTableSpeed)
```

AST · строки 1680–1684

```
1682 Записывает в CustomTurnTableSpeed значение InCustomTurnTableSpeed
1683 Вызывает OnSetTurnTableSpeed(EAnimationPlaybackSpeeds::Custom)
```

<a id="sym-1072369"></a>

## SAnimationEditorViewportTabBody::GetCustomTurnTableSpeed

Source/Editor/Persona/Private/SAnimationEditorViewport.cpp, строка 1686 · function

```
float SAnimationEditorViewportTabBody::GetCustomTurnTableSpeed() const
```

AST · строки 1686–1689

```
1688 Возвращает CustomTurnTableSpeed
```

<a id="sym-1072370"></a>

## SAnimationEditorViewportTabBody::OnSetBoneDrawMode

Source/Editor/Persona/Private/SAnimationEditorViewport.cpp, строка 1691 · function

```
void SAnimationEditorViewportTabBody::OnSetBoneDrawMode(int32 BoneDrawMode)
```

AST · строки 1691–1697

```
1693 Если (const TSharedPtr<FAnimationViewportClient>& AnimViewportClient = GetAnimationViewportClient())
1695   Вызывает AnimViewportClient->SetBoneDrawMode((EBoneDrawMode::Type)BoneDrawMode)
```

<a id="sym-1072371"></a>

## SAnimationEditorViewportTabBody::IsBoneDrawModeSet

Source/Editor/Persona/Private/SAnimationEditorViewport.cpp, строка 1699 · function

```
bool SAnimationEditorViewportTabBody::IsBoneDrawModeSet(int32 BoneDrawMode) const
```

AST · строки 1699–1707

```
1701 Если (const TSharedPtr<FAnimationViewportClient>& AnimViewportClient = GetAnimationViewportClient())
1703   Возвращает AnimViewportClient->IsBoneDrawModeSet((EBoneDrawMode::Type)BoneDrawMode)
1706 Возвращает false
```

<a id="sym-1072372"></a>

## SAnimationEditorViewportTabBody::ToggleShowAllBones

Source/Editor/Persona/Private/SAnimationEditorViewport.cpp, строка 1709 · function

```
void SAnimationEditorViewportTabBody::ToggleShowAllBones()
```

AST · строки 1709–1719

```
1711 Если (const TSharedPtr<FAnimationViewportClient>& AnimViewportClient = GetAnimationViewportClient())
1713   Объявляет — const EBoneDrawMode::Type DrawMode = IsBoneDrawModeSet(static_cast<int32>(EBoneDrawMode::All)) ? EBoneDrawMode::None : EBoneDrawMode::All;
1717   Вызывает AnimViewportClient->SetBoneDrawMode(DrawMode)
```

<a id="sym-1072373"></a>

## SAnimationEditorViewportTabBody::OnSetLocalAxesMode

Source/Editor/Persona/Private/SAnimationEditorViewport.cpp, строка 1721 · function

```
void SAnimationEditorViewportTabBody::OnSetLocalAxesMode(int32 LocalAxesMode)
```

AST · строки 1721–1727

```
1723 Если (const TSharedPtr<FAnimationViewportClient>& AnimViewportClient = GetAnimationViewportClient())
1725   Вызывает AnimViewportClient->SetLocalAxesMode((ELocalAxesMode::Type)LocalAxesMode)
```

<a id="sym-1072374"></a>

## SAnimationEditorViewportTabBody::IsLocalAxesModeSet

Source/Editor/Persona/Private/SAnimationEditorViewport.cpp, строка 1729 · function

```
bool SAnimationEditorViewportTabBody::IsLocalAxesModeSet(int32 LocalAxesMode) const
```

AST · строки 1729–1737

```
1731 Если (const TSharedPtr<FAnimationViewportClient>& AnimViewportClient = GetAnimationViewportClient())
1733   Возвращает AnimViewportClient->IsLocalAxesModeSet((ELocalAxesMode::Type)LocalAxesMode)
1736 Возвращает false
```

<a id="sym-1072375"></a>

## SAnimationEditorViewportTabBody::OnShowSockets

Source/Editor/Persona/Private/SAnimationEditorViewport.cpp, строка 1739 · function

```
void SAnimationEditorViewportTabBody::OnShowSockets()
```

AST · строки 1739–1748

```
1741 Вызывает ForEachDebugMesh([](UDebugSkelMeshComponent* PreviewMeshComponent) { PreviewMeshComponent->bDrawSockets = !PreviewMeshComponent->bDrawSockets; PreviewMeshComponent->MarkRenderStateDirty(); })
1747 Вызывает RefreshViewport()
```

<a id="sym-1072376"></a>

## SAnimationEditorViewportTabBody::OnShowSockets::__anone2aec2771502

Source/Editor/Persona/Private/SAnimationEditorViewport.cpp, строка 1742 · function

```
SAnimationEditorViewportTabBody::OnShowSockets::__anone2aec2771502(UDebugSkelMeshComponent* PreviewMeshComponent)
```

Лямбда AST · строки 1742–1745

```
1741 Захват лямбды — []
1743 Записывает в PreviewMeshComponent->bDrawSockets значение !PreviewMeshComponent->bDrawSockets
1744 Вызывает PreviewMeshComponent->MarkRenderStateDirty()
```

<a id="sym-1072377"></a>

## SAnimationEditorViewportTabBody::IsShowingSockets

Source/Editor/Persona/Private/SAnimationEditorViewport.cpp, строка 1750 · function

```
bool SAnimationEditorViewportTabBody::IsShowingSockets() const
```

AST · строки 1750–1754

```
1752 Объявляет — UDebugSkelMeshComponent* PreviewComponent = GetPreviewScene()->GetPreviewMeshComponent();
1753 Возвращает PreviewComponent != NULL && PreviewComponent->bDrawSockets
```

<a id="sym-1072378"></a>

## SAnimationEditorViewportTabBody::OnShowAttributes

Source/Editor/Persona/Private/SAnimationEditorViewport.cpp, строка 1756 · function

```
void SAnimationEditorViewportTabBody::OnShowAttributes()
```

AST · строки 1756–1765

```
1758 Вызывает ForEachDebugMesh([](UDebugSkelMeshComponent* PreviewMeshComponent) { PreviewMeshComponent->bDrawAttributes = !PreviewMeshComponent->bDrawAttributes; PreviewMeshComponent->MarkRenderStateDirty(); })
1764 Вызывает RefreshViewport()
```

<a id="sym-1072379"></a>

## SAnimationEditorViewportTabBody::OnShowAttributes::__anone2aec2771602

Source/Editor/Persona/Private/SAnimationEditorViewport.cpp, строка 1759 · function

```
SAnimationEditorViewportTabBody::OnShowAttributes::__anone2aec2771602(UDebugSkelMeshComponent* PreviewMeshComponent)
```

Лямбда AST · строки 1759–1762

```
1758 Захват лямбды — []
1760 Записывает в PreviewMeshComponent->bDrawAttributes значение !PreviewMeshComponent->bDrawAttributes
1761 Вызывает PreviewMeshComponent->MarkRenderStateDirty()
```

<a id="sym-1072380"></a>

## SAnimationEditorViewportTabBody::IsShowingAttributes

Source/Editor/Persona/Private/SAnimationEditorViewport.cpp, строка 1767 · function

```
bool SAnimationEditorViewportTabBody::IsShowingAttributes() const
```

AST · строки 1767–1771

```
1769 Объявляет — UDebugSkelMeshComponent* PreviewComponent = GetPreviewScene()->GetPreviewMeshComponent();
1770 Возвращает PreviewComponent != NULL && PreviewComponent->bDrawAttributes
```

<a id="sym-1072381"></a>

## SAnimationEditorViewportTabBody::OnToggleAutoAlignFloor

Source/Editor/Persona/Private/SAnimationEditorViewport.cpp, строка 1773 · function

```
void SAnimationEditorViewportTabBody::OnToggleAutoAlignFloor()
```

AST · строки 1773–1779

```
1775 Если (const TSharedPtr<FAnimationViewportClient>& AnimViewportClient = GetAnimationViewportClient())
1777   Вызывает AnimViewportClient->OnToggleAutoAlignFloor()
```

<a id="sym-1072382"></a>

## SAnimationEditorViewportTabBody::IsAutoAlignFloor

Source/Editor/Persona/Private/SAnimationEditorViewport.cpp, строка 1781 · function

```
bool SAnimationEditorViewportTabBody::IsAutoAlignFloor() const
```

AST · строки 1781–1789

```
1783 Если (const TSharedPtr<FAnimationViewportClient>& AnimViewportClient = GetAnimationViewportClient())
1785   Возвращает AnimViewportClient->IsAutoAlignFloor()
1788 Возвращает false
```

<a id="sym-1072383"></a>

## SAnimationEditorViewportTabBody::ShowBound

Source/Editor/Persona/Private/SAnimationEditorViewport.cpp, строка 1791 · function

```
void SAnimationEditorViewportTabBody::ShowBound()
```

AST · строки 1791–1808

```
1793 Если (const TSharedPtr<FAnimationViewportClient>& AnimViewportClient = GetAnimationViewportClient())
1795   Вызывает AnimViewportClient->ToggleShowBounds()
1797   Вызывает ForEachDebugMesh( [AnimViewportClientWeak = AnimViewportClient.ToWeakPtr()](UDebugSkelMeshComponent* PreviewMeshComponent) { if (const TSharedPtr<FAnimationViewportClient>& AnimViewportClient = AnimViewportClientWeak.Pin()) { PreviewMeshComponent->bDisplayBound = AnimViewportClient->EngineShowFlags.Bounds; PreviewMeshComponent->RecreateRenderState_Concurrent(); } } )
```

<a id="sym-1072384"></a>

## SAnimationEditorViewportTabBody::ShowBound::__anone2aec2771702

Source/Editor/Persona/Private/SAnimationEditorViewport.cpp, строка 1799 · function

```
SAnimationEditorViewportTabBody::ShowBound::__anone2aec2771702(UDebugSkelMeshComponent* PreviewMeshComponent)
```

Лямбда AST · строки 1799–1805

```
1798 Захват лямбды — [AnimViewportClientWeak = AnimViewportClient.ToWeakPtr()]
1800 Если (const TSharedPtr<FAnimationViewportClient>& AnimViewportClient = AnimViewportClientWeak.Pin())
1802   Записывает в PreviewMeshComponent->bDisplayBound значение AnimViewportClient->EngineShowFlags.Bounds
1803   Вызывает PreviewMeshComponent->RecreateRenderState_Concurrent()
```

<a id="sym-1072385"></a>

## SAnimationEditorViewportTabBody::CanShowBound

Source/Editor/Persona/Private/SAnimationEditorViewport.cpp, строка 1810 · function

```
bool SAnimationEditorViewportTabBody::CanShowBound() const
```

AST · строки 1810–1813

```
1812 Возвращает !GetPreviewScene()->GetAllPreviewMeshComponents().IsEmpty()
```

<a id="sym-1072386"></a>

## SAnimationEditorViewportTabBody::IsShowBoundEnabled

Source/Editor/Persona/Private/SAnimationEditorViewport.cpp, строка 1815 · function

```
bool SAnimationEditorViewportTabBody::IsShowBoundEnabled() const
```

AST · строки 1815–1823

```
1817 Если (const TSharedPtr<FAnimationViewportClient>& AnimViewportClient = GetAnimationViewportClient())
1819   Возвращает AnimViewportClient->IsSetShowBoundsChecked()
1822 Возвращает false
```

<a id="sym-1072387"></a>

## SAnimationEditorViewportTabBody::ToggleShowPreviewMesh

Source/Editor/Persona/Private/SAnimationEditorViewport.cpp, строка 1825 · function

```
void SAnimationEditorViewportTabBody::ToggleShowPreviewMesh()
```

AST · строки 1825–1832

```
1827 Объявляет — const bool bCurrentlyVisible = IsShowPreviewMeshEnabled();
1828 Вызывает ForEachDebugMesh([bCurrentlyVisible](UDebugSkelMeshComponent* PreviewMeshComponent) { PreviewMeshComponent->SetVisibility(!bCurrentlyVisible); })
```

<a id="sym-1072388"></a>

## SAnimationEditorViewportTabBody::ToggleShowPreviewMesh::__anone2aec2771802

Source/Editor/Persona/Private/SAnimationEditorViewport.cpp, строка 1829 · function

```
SAnimationEditorViewportTabBody::ToggleShowPreviewMesh::__anone2aec2771802(UDebugSkelMeshComponent* PreviewMeshComponent)
```

Лямбда AST · строки 1829–1831

```
1828 Захват лямбды — [bCurrentlyVisible]
1830 Вызывает PreviewMeshComponent->SetVisibility(!bCurrentlyVisible)
```

<a id="sym-1072389"></a>

## SAnimationEditorViewportTabBody::CanShowPreviewMesh

Source/Editor/Persona/Private/SAnimationEditorViewport.cpp, строка 1834 · function

```
bool SAnimationEditorViewportTabBody::CanShowPreviewMesh() const
```

AST · строки 1834–1837

```
1836 Возвращает !GetPreviewScene()->GetAllPreviewMeshComponents().IsEmpty()
```

<a id="sym-1072390"></a>

## SAnimationEditorViewportTabBody::IsShowPreviewMeshEnabled

Source/Editor/Persona/Private/SAnimationEditorViewport.cpp, строка 1839 · function

```
bool SAnimationEditorViewportTabBody::IsShowPreviewMeshEnabled() const
```

AST · строки 1839–1851

```
1841 Объявляет — TArray<UDebugSkelMeshComponent*> PreviewMeshComponents = GetPreviewScene()->GetAllPreviewMeshComponents();
1842 Перебор — for (UDebugSkelMeshComponent* PreviewMeshComponent : PreviewMeshComponents)
1844   Если (PreviewMeshComponent && PreviewMeshComponent->IsVisible())
1846     Возвращает true
1850 Возвращает false
```

<a id="sym-1072391"></a>

## SAnimationEditorViewportTabBody::ToggleShowNaniteFallback

Source/Editor/Persona/Private/SAnimationEditorViewport.cpp, строка 1853 · function

```
void SAnimationEditorViewportTabBody::ToggleShowNaniteFallback()
```

AST · строки 1853–1860

```
1855 Объявляет — const bool bCurrentlyEnabled = IsShowNaniteFallbackEnabled();
1856 Вызывает ForEachDebugMesh([bCurrentlyEnabled](UDebugSkelMeshComponent* PreviewMeshComponent) { PreviewMeshComponent->SetDisplayNaniteFallback(!bCurrentlyEnabled); })
```

<a id="sym-1072392"></a>

## SAnimationEditorViewportTabBody::ToggleShowNaniteFallback::__anone2aec2771902

Source/Editor/Persona/Private/SAnimationEditorViewport.cpp, строка 1857 · function

```
SAnimationEditorViewportTabBody::ToggleShowNaniteFallback::__anone2aec2771902(UDebugSkelMeshComponent* PreviewMeshComponent)
```

Лямбда AST · строки 1857–1859

```
1856 Захват лямбды — [bCurrentlyEnabled]
1858 Вызывает PreviewMeshComponent->SetDisplayNaniteFallback(!bCurrentlyEnabled)
```

<a id="sym-1072393"></a>

## SAnimationEditorViewportTabBody::CanShowNaniteFallback

Source/Editor/Persona/Private/SAnimationEditorViewport.cpp, строка 1862 · function

```
bool SAnimationEditorViewportTabBody::CanShowNaniteFallback() const
```

AST · строки 1862–1866

```
1864 Объявляет — const USkeletalMesh* PreviewMesh = GetPreviewScene()->GetPreviewMesh();
1865 Возвращает PreviewMesh && PreviewMesh->IsNaniteEnabled()
```

<a id="sym-1072394"></a>

## SAnimationEditorViewportTabBody::IsShowNaniteFallbackEnabled

Source/Editor/Persona/Private/SAnimationEditorViewport.cpp, строка 1868 · function

```
bool SAnimationEditorViewportTabBody::IsShowNaniteFallbackEnabled() const
```

AST · строки 1868–1880

```
1870 Объявляет — TArray<UDebugSkelMeshComponent*> PreviewMeshComponents = GetPreviewScene()->GetAllPreviewMeshComponents();
1871 Перебор — for (const UDebugSkelMeshComponent* PreviewMeshComponent : PreviewMeshComponents)
1873   Если (PreviewMeshComponent && PreviewMeshComponent->IsDisplayingNaniteFallback())
1875     Возвращает true
1879 Возвращает false
```

<a id="sym-1072395"></a>

## SAnimationEditorViewportTabBody::OnToggleShowTimecode

Source/Editor/Persona/Private/SAnimationEditorViewport.cpp, строка 1882 · function

```
void SAnimationEditorViewportTabBody::OnToggleShowTimecode()
```

AST · строки 1882–1885

```
1884 Вызывает GetPreviewScene()->ToggleShowTimecode()
```

<a id="sym-1072396"></a>

## SAnimationEditorViewportTabBody::IsShowTimecode

Source/Editor/Persona/Private/SAnimationEditorViewport.cpp, строка 1887 · function

```
bool SAnimationEditorViewportTabBody::IsShowTimecode() const
```

AST · строки 1887–1890

```
1889 Возвращает GetPreviewScene()->IsShowTimecode()
```

<a id="sym-1072397"></a>

## SAnimationEditorViewportTabBody::UseInGameBound

Source/Editor/Persona/Private/SAnimationEditorViewport.cpp, строка 1892 · function

```
void SAnimationEditorViewportTabBody::UseInGameBound()
```

AST · строки 1892–1898

```
1894 Вызывает ForEachDebugMesh([](UDebugSkelMeshComponent* PreviewMeshComponent) { PreviewMeshComponent->UseInGameBounds(! PreviewMeshComponent->IsUsingInGameBounds()); })
```

<a id="sym-1072398"></a>

## SAnimationEditorViewportTabBody::UseInGameBound::__anone2aec2771a02

Source/Editor/Persona/Private/SAnimationEditorViewport.cpp, строка 1895 · function

```
SAnimationEditorViewportTabBody::UseInGameBound::__anone2aec2771a02(UDebugSkelMeshComponent* PreviewMeshComponent)
```

Лямбда AST · строки 1895–1897

```
1894 Захват лямбды — []
1896 Вызывает PreviewMeshComponent->UseInGameBounds(! PreviewMeshComponent->IsUsingInGameBounds())
```

<a id="sym-1072399"></a>

## SAnimationEditorViewportTabBody::CanUseInGameBound

Source/Editor/Persona/Private/SAnimationEditorViewport.cpp, строка 1900 · function

```
bool SAnimationEditorViewportTabBody::CanUseInGameBound() const
```

AST · строки 1900–1912

```
1902 Объявляет — TArray<UDebugSkelMeshComponent*> PreviewMeshComponents = GetPreviewScene()->GetAllPreviewMeshComponents();
1903 Перебор — for (UDebugSkelMeshComponent* PreviewMeshComponent : PreviewMeshComponents)
1905   Если (IsShowBoundEnabled())
1907     Возвращает true
1911 Возвращает false
```

<a id="sym-1072400"></a>

## SAnimationEditorViewportTabBody::IsUsingInGameBound

Source/Editor/Persona/Private/SAnimationEditorViewport.cpp, строка 1914 · function

```
bool SAnimationEditorViewportTabBody::IsUsingInGameBound() const
```

AST · строки 1914–1925

```
1916 Объявляет — TArray<UDebugSkelMeshComponent*> PreviewMeshComponents = GetPreviewScene()->GetAllPreviewMeshComponents();
1917 Перебор — for (UDebugSkelMeshComponent* PreviewMeshComponent : PreviewMeshComponents)
1919   Если (PreviewMeshComponent->IsUsingInGameBounds())
1921     Возвращает true
1924 Возвращает false
```

<a id="sym-1072401"></a>

## SAnimationEditorViewportTabBody::UseFixedBounds

Source/Editor/Persona/Private/SAnimationEditorViewport.cpp, строка 1927 · function

```
void SAnimationEditorViewportTabBody::UseFixedBounds()
```

AST · строки 1927–1933

```
1929 Вызывает ForEachDebugMesh([](UDebugSkelMeshComponent* PreviewMeshComponent) { PreviewMeshComponent->bComponentUseFixedSkelBounds = !PreviewMeshComponent->bComponentUseFixedSkelBounds; })
```

<a id="sym-1072402"></a>

## SAnimationEditorViewportTabBody::UseFixedBounds::__anone2aec2771b02

Source/Editor/Persona/Private/SAnimationEditorViewport.cpp, строка 1930 · function

```
SAnimationEditorViewportTabBody::UseFixedBounds::__anone2aec2771b02(UDebugSkelMeshComponent* PreviewMeshComponent)
```

Лямбда AST · строки 1930–1932

```
1929 Захват лямбды — []
1931 Записывает в PreviewMeshComponent->bComponentUseFixedSkelBounds значение !PreviewMeshComponent->bComponentUseFixedSkelBounds
```

<a id="sym-1072403"></a>

## SAnimationEditorViewportTabBody::CanUseFixedBounds

Source/Editor/Persona/Private/SAnimationEditorViewport.cpp, строка 1935 · function

```
bool SAnimationEditorViewportTabBody::CanUseFixedBounds() const
```

AST · строки 1935–1939

```
1937 Объявляет — UDebugSkelMeshComponent* PreviewComponent = GetPreviewScene()->GetPreviewMeshComponent();
1938 Возвращает PreviewComponent != NULL && IsShowBoundEnabled()
```

<a id="sym-1072404"></a>

## SAnimationEditorViewportTabBody::IsUsingFixedBounds

Source/Editor/Persona/Private/SAnimationEditorViewport.cpp, строка 1941 · function

```
bool SAnimationEditorViewportTabBody::IsUsingFixedBounds() const
```

AST · строки 1941–1945

```
1943 Объявляет — UDebugSkelMeshComponent* PreviewComponent = GetPreviewScene()->GetPreviewMeshComponent();
1944 Возвращает PreviewComponent != NULL && PreviewComponent->bComponentUseFixedSkelBounds
```

<a id="sym-1072405"></a>

## SAnimationEditorViewportTabBody::UsePreSkinnedBounds

Source/Editor/Persona/Private/SAnimationEditorViewport.cpp, строка 1947 · function

```
void SAnimationEditorViewportTabBody::UsePreSkinnedBounds()
```

AST · строки 1947–1953

```
1949 Вызывает GetPreviewScene()->ForEachPreviewMesh([](UDebugSkelMeshComponent* PreviewMeshComponent) { PreviewMeshComponent->UsePreSkinnedBounds(!PreviewMeshComponent->IsUsingPreSkinnedBounds()); })
```

<a id="sym-1072406"></a>

## SAnimationEditorViewportTabBody::UsePreSkinnedBounds::__anone2aec2771c02

Source/Editor/Persona/Private/SAnimationEditorViewport.cpp, строка 1950 · function

```
SAnimationEditorViewportTabBody::UsePreSkinnedBounds::__anone2aec2771c02(UDebugSkelMeshComponent* PreviewMeshComponent)
```

Лямбда AST · строки 1950–1952

```
1949 Захват лямбды — []
1951 Вызывает PreviewMeshComponent->UsePreSkinnedBounds(!PreviewMeshComponent->IsUsingPreSkinnedBounds())
```

<a id="sym-1072407"></a>

## SAnimationEditorViewportTabBody::CanUsePreSkinnedBounds

Source/Editor/Persona/Private/SAnimationEditorViewport.cpp, строка 1955 · function

```
bool SAnimationEditorViewportTabBody::CanUsePreSkinnedBounds() const
```

AST · строки 1955–1959

```
1957 Объявляет — UDebugSkelMeshComponent* PreviewComponent = GetPreviewScene()->GetPreviewMeshComponent();
1958 Возвращает PreviewComponent != NULL && IsShowBoundEnabled()
```

<a id="sym-1072408"></a>

## SAnimationEditorViewportTabBody::IsUsingPreSkinnedBounds

Source/Editor/Persona/Private/SAnimationEditorViewport.cpp, строка 1961 · function

```
bool SAnimationEditorViewportTabBody::IsUsingPreSkinnedBounds() const
```

AST · строки 1961–1965

```
1963 Объявляет — UDebugSkelMeshComponent* PreviewComponent = GetPreviewScene()->GetPreviewMeshComponent();
1964 Возвращает PreviewComponent != NULL && PreviewComponent->IsUsingPreSkinnedBounds()
```

<a id="sym-1072409"></a>

## SAnimationEditorViewportTabBody::HandlePreviewMeshChanged

Source/Editor/Persona/Private/SAnimationEditorViewport.cpp, строка 1967 · function

```
void SAnimationEditorViewportTabBody::HandlePreviewMeshChanged(class USkeletalMesh * OldSkeletalMesh,class USkeletalMesh * NewSkeletalMesh)
```

AST · строки 1967–1975

```
1969 Вызывает PopulateNumUVChannels()
1971 Если (OldSkeletalMesh)
1973   Вызывает OldSkeletalMesh->OnPostMeshCached().RemoveAll(this)
```

<a id="sym-1072410"></a>

## SAnimationEditorViewportTabBody::AnimChanged

Source/Editor/Persona/Private/SAnimationEditorViewport.cpp, строка 1977 · function

```
void SAnimationEditorViewportTabBody::AnimChanged(UAnimationAsset * AnimAsset)
```

Передаёт управление UpdateScrubPanel с аргументами AnimAsset. Сам вызов записан как отдельная инструкция.

AST · строки 1977–1980

```
1979 Вызывает UpdateScrubPanel(AnimAsset)
```

<a id="sym-1072411"></a>

## SAnimationEditorViewportTabBody::ComboBoxSelectionChanged

Source/Editor/Persona/Private/SAnimationEditorViewport.cpp, строка 1982 · function

```
void SAnimationEditorViewportTabBody::ComboBoxSelectionChanged(TSharedPtr<FString> NewSelection,ESelectInfo::Type SelectInfo)
```

AST · строки 1982–2003

```
1984 Объявляет — const TSharedPtr<FAnimationViewportClient>& AnimViewportClient = GetAnimationViewportClient();
1985 Если (!AnimViewportClient)
1987   Завершает вызов без значения
1990 Объявляет — int32 NewUVSelection = UVChannels.Find(NewSelection) - 1;
1993 Если ( NewUVSelection < 0 )
1995   Вызывает AnimViewportClient->SetDrawUVOverlay(false)
1996   Завершает вызов без значения
1999 Вызывает AnimViewportClient->SetDrawUVOverlay(true)
2000 Вызывает AnimViewportClient->SetUVChannelToDraw(NewUVSelection)
2002 Вызывает RefreshViewport()
```

<a id="sym-1072412"></a>

## SAnimationEditorViewportTabBody::PopulateNumUVChannels

Source/Editor/Persona/Private/SAnimationEditorViewport.cpp, строка 2005 · function

```
void SAnimationEditorViewportTabBody::PopulateNumUVChannels()
```

AST · строки 2005–2023

```
2007 Вызывает NumUVChannels.Empty()
2009 Если (UDebugSkelMeshComponent* PreviewComponent = GetPreviewScene()->GetPreviewMeshComponent())
2011   Если (FSkeletalMeshRenderData* MeshResource = PreviewComponent->GetSkeletalMeshRenderData())
2013     Объявляет — int32 NumLods = MeshResource->LODRenderData.Num();
2014     Вызывает NumUVChannels.AddZeroed(NumLods)
2015     Цикл — for(int32 LOD = 0; LOD < NumLods; ++LOD)
2017       Записывает в NumUVChannels[LOD] значение MeshResource->LODRenderData[LOD].StaticVertexBuffers.StaticMeshVertexBuffer.GetNumTexCoords()
2022 Вызывает PopulateUVChoices()
```

<a id="sym-1072413"></a>

## SAnimationEditorViewportTabBody::PopulateUVChoices

Source/Editor/Persona/Private/SAnimationEditorViewport.cpp, строка 2025 · function

```
void SAnimationEditorViewportTabBody::PopulateUVChoices()
```

AST · строки 2025–2063

```
2027 Объявляет — const TSharedPtr<FAnimationViewportClient>& AnimViewportClient = GetAnimationViewportClient();
2028 Если (!AnimViewportClient)
2030   Завершает вызов без значения
2034 Вызывает UVChannels.Empty()
2036 Вызывает UVChannels.Add(MakeShareable(new FString(NSLOCTEXT("AnimationEditorViewport", "NoUVChannel", "None").ToString())))
2038 Если (UDebugSkelMeshComponent* PreviewComponent = GetPreviewScene()->GetPreviewMeshComponent())
2040   Объявляет — int32 CurrentLOD = FMath::Clamp(PreviewComponent->GetForcedLOD() - 1, 0, NumUVChannels.Num() - 1);
2042   Если (NumUVChannels.IsValidIndex(CurrentLOD))
2044     Цикл — for (int32 UVChannelID = 0; UVChannelID < NumUVChannels[CurrentLOD]; ++UVChannelID)
2046       Вызывает UVChannels.Add( MakeShareable( new FString( FText::Format( NSLOCTEXT("AnimationEditorViewport", "UVChannel_ID", "UV Channel {0}"), FText::AsNumber( UVChannelID ) ).ToString() ) ) )
2049     Объявляет — int32 CurrentUVChannel = AnimViewportClient->GetUVChannelToDraw();
2050     Если (!UVChannels.IsValidIndex(CurrentUVChannel))
2052       Записывает в CurrentUVChannel значение 0
2055     Вызывает AnimViewportClient->SetUVChannelToDraw(CurrentUVChannel)
2057     Если (UVChannelCombo.IsValid() && UVChannels.IsValidIndex(CurrentUVChannel))
2059       Вызывает UVChannelCombo->SetSelectedItem(UVChannels[CurrentUVChannel])
```

<a id="sym-1072414"></a>

## SAnimationEditorViewportTabBody::UpdateScrubPanel

Source/Editor/Persona/Private/SAnimationEditorViewport.cpp, строка 2065 · function

```
void SAnimationEditorViewportTabBody::UpdateScrubPanel(UAnimationAsset * AnimAsset)
```

AST · строки 2065–2098

```
2068 Если (ScrubPanelContainer.IsValid())
2070   Вызывает ScrubPanelContainer->ClearChildren()
2071   Объявляет — bool bUseDefaultScrubPanel = true;
2072   Если (UAnimMontage* Montage = Cast<UAnimMontage>(AnimAsset))
2074     Операция — ScrubPanelContainer->AddSlot() .AutoHeight() [ SNew(SAnimMontageScrubPanel, GetPreviewScene()) .ViewInputMin(this, &SAnimationEditorViewportTabBody::GetViewMinInput) .ViewInputMax(this, &SAnimationEditorViewportTabBody::GetViewMaxInput) .bAllowZoom(true) ]
2082     Записывает в bUseDefaultScrubPanel значение false
2084   Если (bUseDefaultScrubPanel)
2086     Операция — ScrubPanelContainer->AddSlot() .AutoHeight() [ SNew(SAnimationScrubPanel, GetPreviewScene()) .ViewInputMin(this, &SAnimationEditorViewportTabBody::GetViewMinInput) .ViewInputMax(this, &SAnimationEditorViewportTabBody::GetViewMaxInput) .bAllowZoom(true) .bDisplayAnimScrubBarEditing(false) .TimelineDelegates(TimelineDelegates) ]
```

<a id="sym-1072415"></a>

## SAnimationEditorViewportTabBody::GetViewMinInput

Source/Editor/Persona/Private/SAnimationEditorViewport.cpp, строка 2100 · function

```
float SAnimationEditorViewportTabBody::GetViewMinInput() const
```

AST · строки 2100–2125

```
2102 Если (TimelineDelegates.GetPlaybackTimeRangeDelegate.IsBound())
2104   Объявляет — const TOptional<FVector2f> TimeRange = TimelineDelegates.GetPlaybackTimeRangeDelegate.Execute();
2105   Если (TimeRange.IsSet())
2107     Возвращает TimeRange.GetValue().X
2111 Если (UDebugSkelMeshComponent* PreviewComponent = GetPreviewScene()->GetPreviewMeshComponent())
2113   Объявляет — UObject* PreviewAsset = GetPreviewScene()->GetPreviewAnimationAsset();
2114   Если (PreviewAsset != NULL)
2116     Возвращает 0.0f
2118   Иначе
2118     Если (PreviewComponent->GetAnimInstance() != NULL)
2120       Возвращает FMath::Max<float>((float)(PreviewComponent->GetAnimInstance()->LifeTimer - 30.0), 0.0f)
2124 Возвращает 0.f
```

<a id="sym-1072416"></a>

## SAnimationEditorViewportTabBody::GetViewMaxInput

Source/Editor/Persona/Private/SAnimationEditorViewport.cpp, строка 2127 · function

```
float SAnimationEditorViewportTabBody::GetViewMaxInput() const
```

AST · строки 2127–2153

```
2129 Если (TimelineDelegates.GetPlaybackTimeRangeDelegate.IsBound())
2131   Объявляет — const TOptional<FVector2f> TimeRange = TimelineDelegates.GetPlaybackTimeRangeDelegate.Execute();
2132   Если (TimeRange.IsSet())
2134     Возвращает TimeRange.GetValue().Y
2138 Объявляет — UDebugSkelMeshComponent* PreviewComponent = GetPreviewScene()->GetPreviewMeshComponent();
2139 Если (PreviewComponent != NULL)
2141   Объявляет — UObject* PreviewAsset = GetPreviewScene()->GetPreviewAnimationAsset();
2142   Если ((PreviewAsset != NULL) && (PreviewComponent->PreviewInstance != NULL))
2144     Возвращает PreviewComponent->PreviewInstance->GetLength()
2146   Иначе
2146     Если (PreviewComponent->GetAnimInstance() != NULL)
2148       Возвращает static_cast<float>(PreviewComponent->GetAnimInstance()->LifeTimer)
2152 Возвращает 0.f
```

<a id="sym-1072417"></a>

## SAnimationEditorViewportTabBody::UpdateShowFlagForMeshEdges

Source/Editor/Persona/Private/SAnimationEditorViewport.cpp, строка 2155 · function

```
void SAnimationEditorViewportTabBody::UpdateShowFlagForMeshEdges()
```

AST · строки 2155–2170

```
2157 Объявляет — bool bUseOverlayMaterial = false;
2158 Если (UDebugSkelMeshComponent* PreviewComponent = GetPreviewScene()->GetPreviewMeshComponent())
2160   Записывает в bUseOverlayMaterial значение PreviewComponent->bDrawBoneInfluences || PreviewComponent->bDrawMorphTargetVerts
2164 Объявляет — bool bShowMeshEdgesViewMode = false;
2165 Ветка препроцессора — #if 0
2166   Записывает в bShowMeshEdgesViewMode значение (CurrentViewMode == EAnimationEditorViewportMode::UnlitWithMeshEdges)
2169 Вызывает LevelViewportClient->EngineShowFlags.SetMeshEdges(bUseOverlayMaterial || bShowMeshEdgesViewMode)
```

<a id="sym-1072418"></a>

## SAnimationEditorViewportTabBody::GetLODSelection

Source/Editor/Persona/Private/SAnimationEditorViewport.cpp, строка 2172 · function

```
int32 SAnimationEditorViewportTabBody::GetLODSelection() const
```

AST · строки 2172–2190

```
2174 Объявляет — UDebugSkelMeshComponent* PreviewComponent = GetPreviewScene()->GetPreviewMeshComponent();
2176 Если (PreviewComponent)
2180   Если (PreviewComponent->GetForcedLOD() > 0)
2182     Возвращает PreviewComponent->GetPredictedLODLevel() + 1
2184   Иначе
2186     Возвращает PreviewComponent->GetForcedLOD()
2189 Возвращает 0
```

<a id="sym-1072419"></a>

## SAnimationEditorViewportTabBody::IsLODModelSelected

Source/Editor/Persona/Private/SAnimationEditorViewport.cpp, строка 2192 · function

```
bool SAnimationEditorViewportTabBody::IsLODModelSelected(int32 LODSelectionType) const
```

AST · строки 2192–2201

```
2194 Объявляет — UDebugSkelMeshComponent* PreviewComponent = GetPreviewScene()->GetPreviewMeshComponent();
2195 Если (PreviewComponent && PreviewComponent->IsTrackingAttachedLOD())
2197   Возвращает false
2200 Возвращает GetLODSelection() == LODSelectionType
```

<a id="sym-1072420"></a>

## SAnimationEditorViewportTabBody::IsTrackingAttachedMeshLOD

Source/Editor/Persona/Private/SAnimationEditorViewport.cpp, строка 2203 · function

```
bool SAnimationEditorViewportTabBody::IsTrackingAttachedMeshLOD() const
```

AST · строки 2203–2212

```
2205 Объявляет — UDebugSkelMeshComponent* PreviewComponent = GetPreviewScene()->GetPreviewMeshComponent();
2206 Если (PreviewComponent)
2208   Возвращает PreviewComponent->IsTrackingAttachedLOD()
2211 Возвращает false
```

<a id="sym-1072421"></a>

## SAnimationEditorViewportTabBody::OnSetLODModel

Source/Editor/Persona/Private/SAnimationEditorViewport.cpp, строка 2214 · function

```
void SAnimationEditorViewportTabBody::OnSetLODModel(int32 LODSelectionType)
```

AST · строки 2214–2224

```
2216 Объявляет — UDebugSkelMeshComponent* PreviewComponent = GetPreviewScene()->GetPreviewMeshComponent();
2218 Если ( PreviewComponent )
2220   Записывает в LODSelection значение LODSelectionType
2221   Вызывает PreviewComponent->SetDebugForcedLOD(LODSelectionType)
2222   Записывает в PreviewComponent->bTrackAttachedInstanceLOD значение false
```

<a id="sym-1072422"></a>

## SAnimationEditorViewportTabBody::OnSetLODTrackDebuggedInstance

Source/Editor/Persona/Private/SAnimationEditorViewport.cpp, строка 2226 · function

```
void SAnimationEditorViewportTabBody::OnSetLODTrackDebuggedInstance()
```

AST · строки 2226–2234

```
2228 Объявляет — UDebugSkelMeshComponent* PreviewComponent = GetPreviewScene()->GetPreviewMeshComponent();
2230 Если (PreviewComponent)
2232   Записывает в PreviewComponent->bTrackAttachedInstanceLOD значение true
```

<a id="sym-1072423"></a>

## SAnimationEditorViewportTabBody::OnLODModelChanged

Source/Editor/Persona/Private/SAnimationEditorViewport.cpp, строка 2236 · function

```
void SAnimationEditorViewportTabBody::OnLODModelChanged()
```

AST · строки 2236–2245

```
2238 Объявляет — UDebugSkelMeshComponent* PreviewComponent = GetPreviewScene()->GetPreviewMeshComponent();
2240 Если (PreviewComponent && LODSelection != PreviewComponent->GetForcedLOD())
2242   Записывает в LODSelection значение PreviewComponent->GetForcedLOD()
2243   Вызывает PopulateUVChoices()
```

<a id="sym-1072424"></a>

## SAnimationEditorViewportTabBody::OnDebugForcedLODChanged

Source/Editor/Persona/Private/SAnimationEditorViewport.cpp, строка 2247 · function

```
void SAnimationEditorViewportTabBody::OnDebugForcedLODChanged()
```

AST · строки 2247–2256

```
2249 Объявляет — UDebugSkelMeshComponent* PreviewComponent = GetPreviewScene()->GetPreviewMeshComponent();
2251 Если (PreviewComponent)
2253   Вызывает PopulateUVChoices()
2254   Вызывает GetPreviewScene()->BroadcastOnSelectedLODChanged()
```

<a id="sym-1072425"></a>

## SAnimationEditorViewportTabBody::OnSetSkinWeightProfile

Source/Editor/Persona/Private/SAnimationEditorViewport.cpp, строка 2258 · function

```
void SAnimationEditorViewportTabBody::OnSetSkinWeightProfile(FName InProfileName,ESkinWeightProfileLayer InLayer)
```

AST · строки 2258–2268

```
2261 Если (PreviewScenePtr.IsValid())
2263   Если (UDebugSkelMeshComponent* MeshComponent = PreviewScenePtr.Pin()->GetPreviewMeshComponent())
2265     Вызывает MeshComponent->SetSkinWeightProfile(InProfileName, InLayer)
```

<a id="sym-1072426"></a>

## SAnimationEditorViewportTabBody::IsSkinWeightProfileSelected

Source/Editor/Persona/Private/SAnimationEditorViewport.cpp, строка 2270 · function

```
bool SAnimationEditorViewportTabBody::IsSkinWeightProfileSelected(FName InProfileName,ESkinWeightProfileLayer InLayer) const
```

AST · строки 2270–2281

```
2273 Если (PreviewScenePtr.IsValid())
2275   Если (UDebugSkelMeshComponent* MeshComponent = PreviewScenePtr.Pin()->GetPreviewMeshComponent())
2277     Возвращает MeshComponent->GetCurrentSkinWeightProfileName(InLayer) == InProfileName
2280 Возвращает InProfileName.IsNone()
```

<a id="sym-1072427"></a>

## SAnimationEditorViewportTabBody::GetSelectedProfileNames

Source/Editor/Persona/Private/SAnimationEditorViewport.cpp, строка 2283 · function

```
TArray<FName> SAnimationEditorViewportTabBody::GetSelectedProfileNames() const
```

AST · строки 2283–2299

```
2287 Если (PreviewScenePtr.IsValid())
2289   Если (UDebugSkelMeshComponent* MeshComponent = PreviewScenePtr.Pin()->GetPreviewMeshComponent())
2291     Возвращает MeshComponent->GetCurrentSkinWeightProfileLayerNames()
2295 Объявляет — TArray<FName> ProfileNames;
2296 Вызывает ProfileNames.SetNum(FSkinWeightProfileStack::MaxLayerCount)
2298 Возвращает ProfileNames
```

<a id="sym-1072428"></a>

## SAnimationEditorViewportTabBody::OnBeginSliderMovementFloorOffset

Source/Editor/Persona/Private/SAnimationEditorViewport.cpp, строка 2301 · function

```
void SAnimationEditorViewportTabBody::OnBeginSliderMovementFloorOffset()
```

AST · строки 2301–2306

```
2304 Записывает в PendingTransaction значение MakeUnique<FScopedTransaction>(LOCTEXT("SetFloorOffset", "Set Floor Offset"))
2305 Вызывает PinnedCommands->AddCustomWidget(TEXT("FloorOffsetWidget"))
```

<a id="sym-1072429"></a>

## SAnimationEditorViewportTabBody::OnFloorOffsetChanged

Source/Editor/Persona/Private/SAnimationEditorViewport.cpp, строка 2308 · function

```
void SAnimationEditorViewportTabBody::OnFloorOffsetChanged(float InNewValue)
```

AST · строки 2308–2315

```
2310 Объявляет — FAnimationViewportClient& AnimViewportClient = (FAnimationViewportClient&)GetLevelViewportClient();
2312 Вызывает AnimViewportClient.SetFloorOffset(InNewValue)
2314 Вызывает PinnedCommands->AddCustomWidget(TEXT("FloorOffsetWidget"))
```

<a id="sym-1072430"></a>

## SAnimationEditorViewportTabBody::OnFloorOffsetCommitted

Source/Editor/Persona/Private/SAnimationEditorViewport.cpp, строка 2317 · function

```
void SAnimationEditorViewportTabBody::OnFloorOffsetCommitted(float InNewValue,ETextCommit::Type InCommitType)
```

AST · строки 2317–2332

```
2319 Если (!PendingTransaction)
2322   Записывает в PendingTransaction значение MakeUnique<FScopedTransaction>(LOCTEXT("SetFloorOffset", "Set Floor Offset"))
2325 Объявляет — FAnimationViewportClient& AnimViewportClient = (FAnimationViewportClient&)GetLevelViewportClient();
2327 Вызывает AnimViewportClient.SetFloorOffset(InNewValue)
2329 Вызывает PinnedCommands->AddCustomWidget(TEXT("FloorOffsetWidget"))
2331 Вызывает PendingTransaction.Reset()
```

<a id="sym-1072431"></a>

## SAnimationEditorViewportTabBody::CreatePinnedCommands

Source/Editor/Persona/Private/SAnimationEditorViewport.cpp, строка 2334 · function

```
void SAnimationEditorViewportTabBody::CreatePinnedCommands()
```

AST · строки 2334–2344

```
2337 Объявляет — IPinnedCommandListModule& PinnedCommandListModule = FModuleManager::LoadModuleChecked<IPinnedCommandListModule>(TEXT("PinnedCommandList"));
2339 Записывает в PinnedCommands значение PinnedCommandListModule.CreatePinnedCommandList((ContextName != NAME_None) ? ContextName : TEXT("PersonaViewport"))
2341 Вызывает PinnedCommands->SetStyle(&FAppStyle::Get(), TEXT("ViewportPinnedCommandList"))
2343 Записывает в UICommandList значение MakeShareable(new FUICommandList_Pinnable)
```

<a id="sym-1072432"></a>

## SAnimationEditorViewportTabBody::GetAnimationViewportClient

Source/Editor/Persona/Private/SAnimationEditorViewport.cpp, строка 2346 · function

```
TSharedPtr<FAnimationViewportClient> SAnimationEditorViewportTabBody::GetAnimationViewportClient() const
```

AST · строки 2346–2349

```
2348 Возвращает StaticCastSharedPtr<FAnimationViewportClient>(LevelViewportClient)
```

<a id="sym-1072433"></a>

## SAnimationEditorViewportTabBody::OpenPreviewSceneSettings

Source/Editor/Persona/Private/SAnimationEditorViewport.cpp, строка 2351 · function

```
void SAnimationEditorViewportTabBody::OpenPreviewSceneSettings()
```

Передаёт управление OnInvokeTab.ExecuteIfBound с аргументами FPersonaTabs::AdvancedPreviewSceneSettingsID. Сам вызов записан как отдельная инструкция.

AST · строки 2351–2354

```
2353 Вызывает OnInvokeTab.ExecuteIfBound(FPersonaTabs::AdvancedPreviewSceneSettingsID)
```

<a id="sym-1072434"></a>

## SAnimationEditorViewportTabBody::SetCameraFollowMode

Source/Editor/Persona/Private/SAnimationEditorViewport.cpp, строка 2356 · function

```
void SAnimationEditorViewportTabBody::SetCameraFollowMode(EAnimationViewportCameraFollowMode InCameraFollowMode,FName InBoneName)
```

AST · строки 2356–2362

```
2358 Если (const TSharedPtr<FAnimationViewportClient>& AnimViewportClient = GetAnimationViewportClient())
2360   Вызывает AnimViewportClient->SetCameraFollowMode(InCameraFollowMode, InBoneName)
```

<a id="sym-1072435"></a>

## SAnimationEditorViewportTabBody::IsCameraFollowEnabled

Source/Editor/Persona/Private/SAnimationEditorViewport.cpp, строка 2364 · function

```
bool SAnimationEditorViewportTabBody::IsCameraFollowEnabled(EAnimationViewportCameraFollowMode InCameraFollowMode) const
```

AST · строки 2364–2372

```
2366 Если (const TSharedPtr<FAnimationViewportClient>& AnimViewportClient = GetAnimationViewportClient())
2368   Возвращает (AnimViewportClient->GetCameraFollowMode() == InCameraFollowMode)
2371 Возвращает false
```

<a id="sym-1072436"></a>

## SAnimationEditorViewportTabBody::ToggleRotateCameraToFollowBone

Source/Editor/Persona/Private/SAnimationEditorViewport.cpp, строка 2374 · function

```
void SAnimationEditorViewportTabBody::ToggleRotateCameraToFollowBone()
```

AST · строки 2374–2380

```
2376 Если (const TSharedPtr<FAnimationViewportClient>& AnimViewportClient = GetAnimationViewportClient())
2378   Вызывает AnimViewportClient->ToggleRotateCameraToFollowBone()
```

<a id="sym-1072437"></a>

## SAnimationEditorViewportTabBody::GetBoneAsCameraAxis

Source/Editor/Persona/Private/SAnimationEditorViewport.cpp, строка 2382 · function

```
EAxis::Type SAnimationEditorViewportTabBody::GetBoneAsCameraAxis(FAnimationViewportClient::EDirection Direction) const
```

AST · строки 2382–2390

```
2384 Если (const TSharedPtr<FAnimationViewportClient>& AnimViewportClient = GetAnimationViewportClient())
2386   Возвращает AnimViewportClient->GetBoneAsCameraAxis(Direction)
2389 Возвращает EAxis::Type::None
```

<a id="sym-1072438"></a>

## SAnimationEditorViewportTabBody::GetBoneAsCameraPositionOffset

Source/Editor/Persona/Private/SAnimationEditorViewport.cpp, строка 2392 · function

```
UE::Math::TVector<double> SAnimationEditorViewportTabBody::GetBoneAsCameraPositionOffset() const
```

AST · строки 2392–2400

```
2394 Если (const TSharedPtr<FAnimationViewportClient>& AnimViewportClient = GetAnimationViewportClient())
2396   Возвращает AnimViewportClient->GetBoneAsCameraPositionOffset()
2399 Возвращает UE::Math::TVector<double>::Zero()
```

<a id="sym-1072439"></a>

## SAnimationEditorViewportTabBody::GetBoneAsCameraRotationOffset

Source/Editor/Persona/Private/SAnimationEditorViewport.cpp, строка 2402 · function

```
FRotator SAnimationEditorViewportTabBody::GetBoneAsCameraRotationOffset() const
```

AST · строки 2402–2410

```
2404 Если (const TSharedPtr<FAnimationViewportClient>& AnimViewportClient = GetAnimationViewportClient())
2406   Возвращает AnimViewportClient->GetBoneAsCameraRotationOffset()
2409 Возвращает FRotator()
```

<a id="sym-1072440"></a>

## SAnimationEditorViewportTabBody::SetBoneAsCameraAxis

Source/Editor/Persona/Private/SAnimationEditorViewport.cpp, строка 2412 · function

```
void SAnimationEditorViewportTabBody::SetBoneAsCameraAxis(FAnimationViewportClient::EDirection Direction,EAxis::Type Axis)
```

AST · строки 2412–2418

```
2414 Если (const TSharedPtr<FAnimationViewportClient>& AnimViewportClient = GetAnimationViewportClient())
2416   Возвращает AnimViewportClient->SetBoneAsCameraAxis(Direction, Axis)
```

<a id="sym-1072441"></a>

## SAnimationEditorViewportTabBody::SetBoneAsCameraPositionOffset

Source/Editor/Persona/Private/SAnimationEditorViewport.cpp, строка 2420 · function

```
void SAnimationEditorViewportTabBody::SetBoneAsCameraPositionOffset(UE::Math::TVector<double> Offset)
```

AST · строки 2420–2426

```
2422 Если (const TSharedPtr<FAnimationViewportClient>& AnimViewportClient = GetAnimationViewportClient())
2424   Вызывает AnimViewportClient->SetBoneAsCameraPositionOffset(Offset)
```

<a id="sym-1072442"></a>

## SAnimationEditorViewportTabBody::SetBoneAsCameraRotationOffset

Source/Editor/Persona/Private/SAnimationEditorViewport.cpp, строка 2428 · function

```
void SAnimationEditorViewportTabBody::SetBoneAsCameraRotationOffset(const FRotator & Offset)
```

AST · строки 2428–2434

```
2430 Если (const TSharedPtr<FAnimationViewportClient>& AnimViewportClient = GetAnimationViewportClient())
2432   Вызывает AnimViewportClient->SetBoneAsCameraRotationOffset(Offset)
```

<a id="sym-1072443"></a>

## SAnimationEditorViewportTabBody::GetShouldRotateCameraToFollowBone

Source/Editor/Persona/Private/SAnimationEditorViewport.cpp, строка 2436 · function

```
bool SAnimationEditorViewportTabBody::GetShouldRotateCameraToFollowBone() const
```

AST · строки 2436–2444

```
2438 Если (const TSharedPtr<FAnimationViewportClient>& AnimViewportClient = GetAnimationViewportClient())
2440   Возвращает AnimViewportClient->GetShouldRotateCameraToFollowBone()
2443 Возвращает false
```

<a id="sym-1072444"></a>

## SAnimationEditorViewportTabBody::TogglePauseAnimationOnCameraMove

Source/Editor/Persona/Private/SAnimationEditorViewport.cpp, строка 2446 · function

```
void SAnimationEditorViewportTabBody::TogglePauseAnimationOnCameraMove()
```

AST · строки 2446–2449

```
2448 Записывает в GetMutableDefault<UPersonaOptions>()->bPauseAnimationOnCameraMove значение !GetMutableDefault<UPersonaOptions>()->bPauseAnimationOnCameraMove
```

<a id="sym-1072445"></a>

## SAnimationEditorViewportTabBody::GetShouldPauseAnimationOnCameraMove

Source/Editor/Persona/Private/SAnimationEditorViewport.cpp, строка 2451 · function

```
bool SAnimationEditorViewportTabBody::GetShouldPauseAnimationOnCameraMove() const
```

AST · строки 2451–2454

```
2453 Возвращает GetMutableDefault<UPersonaOptions>()->bPauseAnimationOnCameraMove
```

<a id="sym-1072446"></a>

## SAnimationEditorViewportTabBody::GetCameraFollowBoneName

Source/Editor/Persona/Private/SAnimationEditorViewport.cpp, строка 2456 · function

```
FName SAnimationEditorViewportTabBody::GetCameraFollowBoneName() const
```

AST · строки 2456–2464

```
2458 Если (const TSharedPtr<FAnimationViewportClient>& AnimViewportClient = GetAnimationViewportClient())
2460   Возвращает AnimViewportClient->GetCameraFollowBoneName()
2463 Возвращает NAME_None
```

<a id="sym-1072447"></a>

## SAnimationEditorViewportTabBody::SaveCameraAsDefault

Source/Editor/Persona/Private/SAnimationEditorViewport.cpp, строка 2466 · function

```
void SAnimationEditorViewportTabBody::SaveCameraAsDefault()
```

AST · строки 2466–2472

```
2468 Если (const TSharedPtr<FAnimationViewportClient>& AnimViewportClient = GetAnimationViewportClient())
2470   Вызывает AnimViewportClient->SaveCameraAsDefault()
```

<a id="sym-1072448"></a>

## SAnimationEditorViewportTabBody::ClearDefaultCamera

Source/Editor/Persona/Private/SAnimationEditorViewport.cpp, строка 2474 · function

```
void SAnimationEditorViewportTabBody::ClearDefaultCamera()
```

AST · строки 2474–2480

```
2476 Если (const TSharedPtr<FAnimationViewportClient>& AnimViewportClient = GetAnimationViewportClient())
2478   Вызывает AnimViewportClient->ClearDefaultCamera()
```

<a id="sym-1072449"></a>

## SAnimationEditorViewportTabBody::JumpToDefaultCamera

Source/Editor/Persona/Private/SAnimationEditorViewport.cpp, строка 2482 · function

```
void SAnimationEditorViewportTabBody::JumpToDefaultCamera()
```

AST · строки 2482–2488

```
2484 Если (const TSharedPtr<FAnimationViewportClient>& AnimViewportClient = GetAnimationViewportClient())
2486   Вызывает AnimViewportClient->JumpToDefaultCamera()
```

<a id="sym-1072450"></a>

## SAnimationEditorViewportTabBody::CanSaveCameraAsDefault

Source/Editor/Persona/Private/SAnimationEditorViewport.cpp, строка 2490 · function

```
bool SAnimationEditorViewportTabBody::CanSaveCameraAsDefault() const
```

AST · строки 2490–2498

```
2492 Если (const TSharedPtr<FAnimationViewportClient>& AnimViewportClient = GetAnimationViewportClient())
2494   Возвращает AnimViewportClient->CanSaveCameraAsDefault()
2497 Возвращает false
```

<a id="sym-1072451"></a>

## SAnimationEditorViewportTabBody::HasDefaultCameraSet

Source/Editor/Persona/Private/SAnimationEditorViewport.cpp, строка 2500 · function

```
bool SAnimationEditorViewportTabBody::HasDefaultCameraSet() const
```

AST · строки 2500–2508

```
2502 Если (const TSharedPtr<FAnimationViewportClient>& AnimViewportClient = GetAnimationViewportClient())
2504   Возвращает (AnimViewportClient->HasDefaultCameraSet())
2507 Возвращает false
```

<a id="sym-1072452"></a>

## SAnimationEditorViewportTabBody::CanChangeCameraMode

Source/Editor/Persona/Private/SAnimationEditorViewport.cpp, строка 2510 · function

```
bool SAnimationEditorViewportTabBody::CanChangeCameraMode() const
```

AST · строки 2510–2514

```
2513 Возвращает !LevelViewportClient->IsOrtho()
```

<a id="sym-1072453"></a>

## SAnimationEditorViewportTabBody::OnToggleMuteAudio

Source/Editor/Persona/Private/SAnimationEditorViewport.cpp, строка 2516 · function

```
void SAnimationEditorViewportTabBody::OnToggleMuteAudio()
```

AST · строки 2516–2522

```
2518 Если (const TSharedPtr<FAnimationViewportClient>& AnimViewportClient = GetAnimationViewportClient())
2520   Вызывает AnimViewportClient->OnToggleMuteAudio()
```

<a id="sym-1072454"></a>

## SAnimationEditorViewportTabBody::IsAudioMuted

Source/Editor/Persona/Private/SAnimationEditorViewport.cpp, строка 2524 · function

```
bool SAnimationEditorViewportTabBody::IsAudioMuted() const
```

AST · строки 2524–2532

```
2526 Если (const TSharedPtr<FAnimationViewportClient>& AnimViewportClient = GetAnimationViewportClient())
2528   Возвращает AnimViewportClient->IsAudioMuted()
2531 Возвращает false
```

<a id="sym-1072455"></a>

## SAnimationEditorViewportTabBody::OnToggleUseAudioAttenuation

Source/Editor/Persona/Private/SAnimationEditorViewport.cpp, строка 2534 · function

```
void SAnimationEditorViewportTabBody::OnToggleUseAudioAttenuation()
```

AST · строки 2534–2540

```
2536 Если (const TSharedPtr<FAnimationViewportClient>& AnimViewportClient = GetAnimationViewportClient())
2538   Вызывает AnimViewportClient->OnToggleUseAudioAttenuation()
```

<a id="sym-1072456"></a>

## SAnimationEditorViewportTabBody::IsAudioAttenuationEnabled

Source/Editor/Persona/Private/SAnimationEditorViewport.cpp, строка 2542 · function

```
bool SAnimationEditorViewportTabBody::IsAudioAttenuationEnabled() const
```

AST · строки 2542–2550

```
2544 Если (const TSharedPtr<FAnimationViewportClient>& AnimViewportClient = GetAnimationViewportClient())
2546   Возвращает AnimViewportClient->IsUsingAudioAttenuation()
2549 Возвращает false
```

<a id="sym-1072457"></a>

## SAnimationEditorViewportTabBody::SetProcessRootMotionMode

Source/Editor/Persona/Private/SAnimationEditorViewport.cpp, строка 2552 · function

```
void SAnimationEditorViewportTabBody::SetProcessRootMotionMode(EProcessRootMotionMode Mode)
```

AST · строки 2552–2558

```
2554 Если (UDebugSkelMeshComponent* PreviewComponent = GetPreviewScene()->GetPreviewMeshComponent())
2556   Вызывает PreviewComponent->SetProcessRootMotionMode(Mode)
```

<a id="sym-1072458"></a>

## SAnimationEditorViewportTabBody::IsProcessRootMotionModeSet

Source/Editor/Persona/Private/SAnimationEditorViewport.cpp, строка 2560 · function

```
bool SAnimationEditorViewportTabBody::IsProcessRootMotionModeSet(EProcessRootMotionMode Mode) const
```

AST · строки 2560–2564

```
2562 Объявляет — const UDebugSkelMeshComponent* PreviewComponent = GetPreviewScene()->GetPreviewMeshComponent();
2563 Возвращает PreviewComponent ? (PreviewComponent->GetRequestedProcessRootMotionMode() == Mode) : false
```

<a id="sym-1072459"></a>

## SAnimationEditorViewportTabBody::CanUseProcessRootMotionMode

Source/Editor/Persona/Private/SAnimationEditorViewport.cpp, строка 2566 · function

```
bool SAnimationEditorViewportTabBody::CanUseProcessRootMotionMode(EProcessRootMotionMode Mode) const
```

AST · строки 2566–2574

```
2568 Если (const UDebugSkelMeshComponent* PreviewComponent = GetPreviewScene()->GetPreviewMeshComponent())
2570   Возвращает PreviewComponent->CanUseProcessRootMotionMode(Mode)
2573 Возвращает false
```

<a id="sym-1072460"></a>

## SAnimationEditorViewportTabBody::SetVisualizeRootMotionMode

Source/Editor/Persona/Private/SAnimationEditorViewport.cpp, строка 2576 · function

```
void SAnimationEditorViewportTabBody::SetVisualizeRootMotionMode(EVisualizeRootMotionMode Mode)
```

AST · строки 2576–2582

```
2578 Если (UDebugSkelMeshComponent* PreviewComponent = GetPreviewScene()->GetPreviewMeshComponent())
2580   Возвращает PreviewComponent->SetVisualizeRootMotionMode(Mode)
```

<a id="sym-1072461"></a>

## SAnimationEditorViewportTabBody::IsVisualizeRootMotionModeSet

Source/Editor/Persona/Private/SAnimationEditorViewport.cpp, строка 2584 · function

```
bool SAnimationEditorViewportTabBody::IsVisualizeRootMotionModeSet(EVisualizeRootMotionMode Mode) const
```

AST · строки 2584–2592

```
2586 Если (const UDebugSkelMeshComponent* PreviewComponent = GetPreviewScene()->GetPreviewMeshComponent())
2588   Возвращает PreviewComponent->IsVisualizeRootMotionMode(Mode)
2591 Возвращает false
```

<a id="sym-1072462"></a>

## SAnimationEditorViewportTabBody::CanVisualizeRootMotion

Source/Editor/Persona/Private/SAnimationEditorViewport.cpp, строка 2594 · function

```
bool SAnimationEditorViewportTabBody::CanVisualizeRootMotion() const
```

AST · строки 2594–2602

```
2596 Если (const UDebugSkelMeshComponent* PreviewComponent = GetPreviewScene()->GetPreviewMeshComponent())
2598   Возвращает PreviewComponent->DoesCurrentAssetHaveRootMotion()
2601 Возвращает false
```

<a id="sym-1072463"></a>

## SAnimationEditorViewportTabBody::ToggleNotificationVisualizations

Source/Editor/Persona/Private/SAnimationEditorViewport.cpp, строка 2604 · function

```
void SAnimationEditorViewportTabBody::ToggleNotificationVisualizations()
```

AST · строки 2604–2610

```
2606 Если (UDebugSkelMeshComponent* PreviewComponent = GetPreviewScene()->GetPreviewMeshComponent())
2608   Вызывает PreviewComponent->SetShowNotificationVisualizations(!PreviewComponent->IsNotificationVisualizationsEnabled())
```

<a id="sym-1072464"></a>

## SAnimationEditorViewportTabBody::IsNotificationVisualizationsEnabled

Source/Editor/Persona/Private/SAnimationEditorViewport.cpp, строка 2612 · function

```
bool SAnimationEditorViewportTabBody::IsNotificationVisualizationsEnabled() const
```

AST · строки 2612–2619

```
2614 Если (const UDebugSkelMeshComponent* PreviewComponent = GetPreviewScene()->GetPreviewMeshComponent())
2616   Возвращает PreviewComponent->IsNotificationVisualizationsEnabled()
2618 Возвращает false
```

<a id="sym-1072465"></a>

## SAnimationEditorViewportTabBody::ToggleAssetUserDataVisualizations

Source/Editor/Persona/Private/SAnimationEditorViewport.cpp, строка 2621 · function

```
void SAnimationEditorViewportTabBody::ToggleAssetUserDataVisualizations()
```

AST · строки 2621–2627

```
2623 Если (UDebugSkelMeshComponent* PreviewComponent = GetPreviewScene()->GetPreviewMeshComponent())
2625   Вызывает PreviewComponent->SetShowAssetUserDataVisualizations(!PreviewComponent->IsAssetUserDataVisualizationsEnabled())
```

<a id="sym-1072466"></a>

## SAnimationEditorViewportTabBody::IsAssetUserDataVisualizationsEnabled

Source/Editor/Persona/Private/SAnimationEditorViewport.cpp, строка 2629 · function

```
bool SAnimationEditorViewportTabBody::IsAssetUserDataVisualizationsEnabled() const
```

AST · строки 2629–2636

```
2631 Если (const UDebugSkelMeshComponent* PreviewComponent = GetPreviewScene()->GetPreviewMeshComponent())
2633   Возвращает PreviewComponent->IsAssetUserDataVisualizationsEnabled()
2635 Возвращает false
```

<a id="sym-1072467"></a>

## SAnimationEditorViewportTabBody::IsClothSimulationEnabled

Source/Editor/Persona/Private/SAnimationEditorViewport.cpp, строка 2638 · function

```
bool SAnimationEditorViewportTabBody::IsClothSimulationEnabled() const
```

AST · строки 2638–2648

```
2640 Объявляет — UDebugSkelMeshComponent* PreviewComponent = GetPreviewScene()->GetPreviewMeshComponent();
2642 Если ( PreviewComponent )
2644   Возвращает !PreviewComponent->bDisableClothSimulation
2647 Возвращает true
```

<a id="sym-1072468"></a>

## SAnimationEditorViewportTabBody::OnEnableClothSimulation

Source/Editor/Persona/Private/SAnimationEditorViewport.cpp, строка 2650 · function

```
void SAnimationEditorViewportTabBody::OnEnableClothSimulation()
```

AST · строки 2650–2660

```
2652 Объявляет — UDebugSkelMeshComponent* PreviewComponent = GetPreviewScene()->GetPreviewMeshComponent();
2654 Если ( PreviewComponent )
2656   Записывает в PreviewComponent->bDisableClothSimulation значение !PreviewComponent->bDisableClothSimulation
2658   Вызывает RefreshViewport()
```

<a id="sym-1072469"></a>

## SAnimationEditorViewportTabBody::OnResetClothSimulation

Source/Editor/Persona/Private/SAnimationEditorViewport.cpp, строка 2662 · function

```
void SAnimationEditorViewportTabBody::OnResetClothSimulation()
```

AST · строки 2662–2672

```
2664 Объявляет — UDebugSkelMeshComponent* PreviewComponent = GetPreviewScene()->GetPreviewMeshComponent();
2666 Если ( PreviewComponent )
2668   Вызывает PreviewComponent->RecreateClothingActors()
2670   Вызывает RefreshViewport()
```

<a id="sym-1072470"></a>

## SAnimationEditorViewportTabBody::IsApplyingClothWind

Source/Editor/Persona/Private/SAnimationEditorViewport.cpp, строка 2674 · function

```
bool SAnimationEditorViewportTabBody::IsApplyingClothWind() const
```

AST · строки 2674–2677

```
2676 Возвращает GetPreviewScene()->IsWindEnabled()
```

<a id="sym-1072471"></a>

## SAnimationEditorViewportTabBody::OnPauseClothingSimWithAnim

Source/Editor/Persona/Private/SAnimationEditorViewport.cpp, строка 2679 · function

```
void SAnimationEditorViewportTabBody::OnPauseClothingSimWithAnim()
```

AST · строки 2679–2704

```
2681 Объявляет — UDebugSkelMeshComponent* PreviewComponent = GetPreviewScene()->GetPreviewMeshComponent();
2683 Если (PreviewComponent)
2685   Записывает в PreviewComponent->bPauseClothingSimulationWithAnim значение !PreviewComponent->bPauseClothingSimulationWithAnim
2687   Объявляет — bool bShouldPause = PreviewComponent->bPauseClothingSimulationWithAnim;
2689   Если (PreviewComponent->IsPreviewOn() && PreviewComponent->PreviewInstance)
2691     Объявляет — UAnimSingleNodeInstance* PreviewInstance = PreviewComponent->PreviewInstance;
2692     Объявляет — const bool bPlaying = PreviewInstance->IsPlaying();
2694     Если (!bPlaying && bShouldPause)
2696       Вызывает PreviewComponent->SuspendClothingSimulation()
2698     Иначе
2698       Если (!bShouldPause && PreviewComponent->IsClothingSimulationSuspended())
2700         Вызывает PreviewComponent->ResumeClothingSimulation()
```

<a id="sym-1072472"></a>

## SAnimationEditorViewportTabBody::IsPausingClothingSimWithAnim

Source/Editor/Persona/Private/SAnimationEditorViewport.cpp, строка 2706 · function

```
bool SAnimationEditorViewportTabBody::IsPausingClothingSimWithAnim()
```

AST · строки 2706–2716

```
2708 Объявляет — UDebugSkelMeshComponent* PreviewComponent = GetPreviewScene()->GetPreviewMeshComponent();
2710 Если (PreviewComponent)
2712   Возвращает PreviewComponent->bPauseClothingSimulationWithAnim
2715 Возвращает false
```

<a id="sym-1072473"></a>

## SAnimationEditorViewportTabBody::SetWindStrength

Source/Editor/Persona/Private/SAnimationEditorViewport.cpp, строка 2718 · function

```
void SAnimationEditorViewportTabBody::SetWindStrength(float SliderPos)
```

AST · строки 2718–2742

```
2720 Объявляет — TSharedRef<FAnimationEditorPreviewScene> PreviewScene = GetPreviewScene();
2722 Если ( SliderPos <= 0.0f )
2724   Если ( PreviewScene->IsWindEnabled() )
2726     Вызывает PreviewScene->EnableWind(false)
2727     Вызывает PreviewScene->SetWindStrength(0.0f)
2728     Вызывает RefreshViewport()
2731   Завершает вызов без значения
2734 Если ( !PreviewScene->IsWindEnabled() )
2736   Вызывает PreviewScene->EnableWind(true)
2739 Вызывает GetPreviewScene()->SetWindStrength(SliderPos)
2741 Вызывает RefreshViewport()
```

<a id="sym-1072474"></a>

## SAnimationEditorViewportTabBody::GetWindStrengthSliderValue

Source/Editor/Persona/Private/SAnimationEditorViewport.cpp, строка 2744 · function

```
TOptional<float> SAnimationEditorViewportTabBody::GetWindStrengthSliderValue() const
```

AST · строки 2744–2747

```
2746 Возвращает GetPreviewScene()->GetWindStrength()
```

<a id="sym-1072475"></a>

## SAnimationEditorViewportTabBody::SetGravityScale

Source/Editor/Persona/Private/SAnimationEditorViewport.cpp, строка 2749 · function

```
void SAnimationEditorViewportTabBody::SetGravityScale(float SliderPos)
```

AST · строки 2749–2753

```
2751 Вызывает GetPreviewScene()->SetGravityScale(SliderPos)
2752 Вызывает RefreshViewport()
```

<a id="sym-1072476"></a>

## SAnimationEditorViewportTabBody::GetGravityScaleSliderValue

Source/Editor/Persona/Private/SAnimationEditorViewport.cpp, строка 2755 · function

```
float SAnimationEditorViewportTabBody::GetGravityScaleSliderValue() const
```

AST · строки 2755–2758

```
2757 Возвращает GetPreviewScene()->GetGravityScale()
```

<a id="sym-1072477"></a>

## SAnimationEditorViewportTabBody::OnSetSectionsDisplayMode

Source/Editor/Persona/Private/SAnimationEditorViewport.cpp, строка 2760 · function

```
void SAnimationEditorViewportTabBody::OnSetSectionsDisplayMode(ESectionDisplayMode DisplayMode)
```

AST · строки 2760–2788

```
2762 Объявляет — UDebugSkelMeshComponent* PreviewComponent = GetPreviewScene()->GetPreviewMeshComponent();
2764 Если (!PreviewComponent)
2766   Завершает вызов без значения
2769 Записывает в SectionsDisplayMode значение DisplayMode
2771 Выбор ветви — switch (SectionsDisplayMode)
2773   Ветка ESectionDisplayMode::ShowAll
2775     Вызывает PreviewComponent->RestoreClothSectionsVisibility()
2776     Выходит из ближайшего цикла или switch — break;
2777   Ветка ESectionDisplayMode::ShowOnlyClothSections
2779     Вызывает PreviewComponent->ToggleClothSectionsVisibility(true)
2780     Выходит из ближайшего цикла или switch — break;
2781   Ветка ESectionDisplayMode::HideOnlyClothSections
2783     Вызывает PreviewComponent->ToggleClothSectionsVisibility(false)
2784     Выходит из ближайшего цикла или switch — break;
2787 Вызывает RefreshViewport()
```

<a id="sym-1072478"></a>

## SAnimationEditorViewportTabBody::IsSectionsDisplayMode

Source/Editor/Persona/Private/SAnimationEditorViewport.cpp, строка 2790 · function

```
bool SAnimationEditorViewportTabBody::IsSectionsDisplayMode(ESectionDisplayMode DisplayMode) const
```

Результат определяет оператор == для левого операнда SectionsDisplayMode и правого операнда DisplayMode.

AST · строки 2790–2793

```
2792 Возвращает SectionsDisplayMode == DisplayMode
```

<a id="sym-1072479"></a>

## SAnimationEditorViewportTabBody::AddRecordingNotification

Source/Editor/Persona/Private/SAnimationEditorViewport.cpp, строка 2795 · function

```
void SAnimationEditorViewportTabBody::AddRecordingNotification()
```

AST · строки 2795–2901

```
2797 Если (WeakRecordingNotification.IsValid())
2799   Завершает вызов без значения
2802 Объявляет — auto GetRecordingStateText = [this]() { if(GetPreviewScene()->IsRecording()) { UAnimSequence* Recording = GetPreviewScene()->GetCurrentRecording(); const FString& Name = Recording ? Recording->GetName() : TEXT("None"); float TimeRecorded = GetPreviewScene()->GetCurrentRecordingTime(); FNumberFormattingOptions NumberOption; NumberOption.MaximumFractionalDigits = 2; NumberOption.MinimumFractionalDigits = 2; return FText::Format(LOCTEXT("AnimRecorder", "Recording '{0}' {1} secs"), FText::FromString(Name), FText::AsNumber(TimeRecorded, &NumberOption)); } return FText::GetEmpty(); };
2819 Объявляет — auto GetRecordingStateStateVisibility = [this]() { if (GetPreviewScene()->IsRecording()) { return EVisibility::Visible; } return EVisibility::Collapsed; };
2829 Объявляет — auto StopRecording = [this]() { if (GetPreviewScene()->IsRecording()) { GetPreviewScene()->StopRecording(); } return FReply::Handled(); };
2839 Записывает в WeakRecordingNotification значение AddNotification(EMessageSeverity::Info, true, SNew(SHorizontalBox) .Visibility_Lambda(GetRecordingStateStateVisibility) .ToolTipText(LOCTEXT("RecordingStatusTooltip", "Shows the status of animation recording.")) +SHorizontalBox::Slot() .FillWidth(1.0f) .Padding(2.0f, 4.0f) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(0.0f, 0.0f, 4.0f, 0.0f) [ SNew(STextBlock) .TextStyle(FAppStyle::Get(), "AnimViewport.MessageText") .Font(FAppStyle::Get().GetFontStyle("FontAwesome.9")) .Text(FEditorFontGlyphs::Video_Camera) ] +SHorizontalBox::Slot() .VAlign(VAlign_Center) .FillWidth(1.0f) [ SNew(STextBlock) .Text_Lambda(GetRecordingStateText) .TextStyle(FAppStyle::Get(), "AnimViewport.MessageText") ] ] +SHorizontalBox::Slot() .AutoWidth() .Padding(2.0f, 0.0f) [ SNew(SButton) .ForegroundColor(FSlateColor::UseForeground()) .ButtonStyle(FAppStyle::Get(), "FlatButton.Success") .ToolTipText(LOCTEXT("RecordingInViewportStop", "Stop recording animation.")) .OnClicked_Lambda(StopRecording) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(0.0f, 0.0f, 4.0f, 0.0f) [ SNew(STextBlock) .TextStyle(FAppStyle::Get(), "AnimViewport.MessageText") .Font(FAppStyle::Get().GetFontStyle("FontAwesome.9")) .Text(FEditorFontGlyphs::Stop) ] +SHorizontalBox::Slot() .VAlign(VAlign_Center) .AutoWidth() [ SNew(STextBlock) .TextStyle(FAppStyle::Get(), "AnimViewport.MessageText") .Text(LOCTEXT("AnimViewportStopRecordingButtonLabel", "Stop")) ] ] ], FPersonaViewportNotificationOptions(TAttribute<EVisibility>::Create(GetRecordingStateStateVisibility)) )
```

<a id="sym-1072480"></a>

## SAnimationEditorViewportTabBody::AddRecordingNotification::__anone2aec2771d02

Source/Editor/Persona/Private/SAnimationEditorViewport.cpp, строка 2803 · function

```
SAnimationEditorViewportTabBody::AddRecordingNotification::__anone2aec2771d02()
```

Лямбда AST · строки 2803–2817

```
2802 Захват лямбды — [this]
2804 Если (GetPreviewScene()->IsRecording())
2806   Объявляет — UAnimSequence* Recording = GetPreviewScene()->GetCurrentRecording();
2807   Объявляет — const FString& Name = Recording ? Recording->GetName() : TEXT("None");
2808   Объявляет — float TimeRecorded = GetPreviewScene()->GetCurrentRecordingTime();
2809   Объявляет — FNumberFormattingOptions NumberOption;
2810   Записывает в NumberOption.MaximumFractionalDigits значение 2
2811   Записывает в NumberOption.MinimumFractionalDigits значение 2
2812   Возвращает FText::Format(LOCTEXT("AnimRecorder", "Recording '{0}' {1} secs"), FText::FromString(Name), FText::AsNumber(TimeRecorded, &NumberOption))
2816 Возвращает FText::GetEmpty()
```

<a id="sym-1072481"></a>

## SAnimationEditorViewportTabBody::AddRecordingNotification::__anone2aec2771e02

Source/Editor/Persona/Private/SAnimationEditorViewport.cpp, строка 2820 · function

```
SAnimationEditorViewportTabBody::AddRecordingNotification::__anone2aec2771e02()
```

Лямбда AST · строки 2820–2827

```
2819 Захват лямбды — [this]
2821 Если (GetPreviewScene()->IsRecording())
2823   Возвращает EVisibility::Visible
2826 Возвращает EVisibility::Collapsed
```

<a id="sym-1072482"></a>

## SAnimationEditorViewportTabBody::AddRecordingNotification::__anone2aec2771f02

Source/Editor/Persona/Private/SAnimationEditorViewport.cpp, строка 2830 · function

```
SAnimationEditorViewportTabBody::AddRecordingNotification::__anone2aec2771f02()
```

Лямбда AST · строки 2830–2837

```
2829 Захват лямбды — [this]
2831 Если (GetPreviewScene()->IsRecording())
2833   Вызывает GetPreviewScene()->StopRecording()
2836 Возвращает FReply::Handled()
```

<a id="sym-1072483"></a>

## SAnimationEditorViewportTabBody::AddPostProcessNotification

Source/Editor/Persona/Private/SAnimationEditorViewport.cpp, строка 2903 · function

```
void SAnimationEditorViewportTabBody::AddPostProcessNotification()
```

AST · строки 2903–3072

```
2905 Если (WeakPostProcessNotification.IsValid())
2907   Завершает вызов без значения
2910 Объявляет — auto GetVisibility = [this]() { return CanDisablePostProcess() ? EVisibility::Visible : EVisibility::Collapsed; };
2915 Объявляет — auto GetPostProcessGraphName = [this]() { if (UDebugSkelMeshComponent* PreviewComponent = GetPreviewScene()->GetPreviewMeshComponent()) { if(PreviewComponent->GetSkeletalMeshAsset() && PreviewComponent->GetSkeletalMeshAsset()->GetPostProcessAnimBlueprint() && PreviewComponent->GetSkeletalMeshAsset()->GetPostProcessAnimBlueprint()->ClassGeneratedBy) { return FText::FromString(PreviewComponent->GetSkeletalMeshAsset()->GetPostProcessAnimBlueprint()->ClassGeneratedBy->GetName()); } } return FText::GetEmpty(); };
2928 Объявляет — auto DoesPostProcessModifyCurves = [this]() { if (UDebugSkelMeshComponent* PreviewComponent = GetPreviewScene()->GetPreviewMeshComponent()) { return (PreviewComponent->PostProcessAnimInstance && PreviewComponent->PostProcessAnimInstance->HasActiveCurves()); } return false; };
2938 Объявляет — auto GetText = [this, GetPostProcessGraphName, DoesPostProcessModifyCurves]() { return IsDisablePostProcessChecked() ? FText::Format(LOCTEXT("PostProcessDisabledText", "Post process Animation Blueprint '{0}' is disabled."), GetPostProcessGraphName()) : FText::Format(LOCTEXT("PostProcessRunningText", "Post process Animation Blueprint '{0}' is running. {1}"), GetPostProcessGraphName(), DoesPostProcessModifyCurves() ? LOCTEXT("PostProcessModifiesCurves", "Post process modifes curves.") : FText::GetEmpty()) ; };
2945 Объявляет — auto GetButtonText = [this]() { return IsDisablePostProcessChecked() ? LOCTEXT("PostProcessEnableText", "Enable") : LOCTEXT("PostProcessDisableText", "Disable"); };
2950 Объявляет — auto GetButtonTooltipText = [this]() { return IsDisablePostProcessChecked() ? LOCTEXT("PostProcessEnableTooltip", "Enable post process animation blueprint.") : LOCTEXT("PostProcessDisableTooltip", "Disable post process animation blueprint."); };
2955 Объявляет — auto GetButtonIcon = [this]() { return IsDisablePostProcessChecked() ? FEditorFontGlyphs::Check : FEditorFontGlyphs::Times; };
2960 Объявляет — auto EnablePostProcess = [this]() { OnToggleDisablePostProcess(); return FReply::Handled(); };
2966 Объявляет — auto EditPostProcess = [this]() { if (UDebugSkelMeshComponent* PreviewComponent = GetPreviewScene()->GetPreviewMeshComponent()) { if(PreviewComponent->GetSkeletalMeshAsset() && !PreviewComponent->GetSkeletalMeshAsset()->IsCompiling() && PreviewComponent->GetSkeletalMeshAsset()->GetPostProcessAnimBlueprint()) { GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->OpenEditorForAssets(TArray<UObject*>({ PreviewComponent->GetSkeletalMeshAsset()->GetPostProcessAnimBlueprint()->ClassGeneratedBy })); } } return FReply::Handled(); };
2979 Записывает в WeakPostProcessNotification значение AddNotification(EMessageSeverity::Warning, true, SNew(SHorizontalBox) .Visibility_Lambda(GetVisibility) +SHorizontalBox::Slot() .FillWidth(1.0f) .Padding(4.0f, 4.0f) [ SNew(SHorizontalBox) .ToolTipText_Lambda(GetText) +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(0.0f, 0.0f, 4.0f, 0.0f) [ SNew(STextBlock) .TextStyle(FAppStyle::Get(), "AnimViewport.MessageText") .Font(FAppStyle::Get().GetFontStyle("FontAwesome.9")) .Text(FEditorFontGlyphs::Exclamation_Triangle) ] +SHorizontalBox::Slot() .VAlign(VAlign_Center) .FillWidth(1.0f) [ SNew(STextBlock) .Text_Lambda(GetText) .TextStyle(FAppStyle::Get(), "AnimViewport.MessageText") ] ] +SHorizontalBox::Slot() .AutoWidth() .Padding(2.0f, 0.0f) [ SNew(SButton) .ForegroundColor(FSlateColor::UseForeground()) .ButtonStyle(FAppStyle::Get(), "FlatButton.Success") .ToolTipText_Lambda(GetButtonTooltipText) .OnClicked_Lambda(EnablePostProcess) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(0.0f, 0.0f, 4.0f, 0.0f) [ SNew(STextBlock) .TextStyle(FAppStyle::Get(), "AnimViewport.MessageText") .Font(FAppStyle::Get().GetFontStyle("FontAwesome.9")) .Text_Lambda(GetButtonIcon) ] +SHorizontalBox::Slot() .VAlign(VAlign_Center) .AutoWidth() [ SNew(STextBlock) .TextStyle(FAppStyle::Get(), "AnimViewport.MessageText") .Text_Lambda(GetButtonText) ] ] ] +SHorizontalBox::Slot() .AutoWidth() .Padding(2.0f, 0.0f) [ SNew(SButton) .ForegroundColor(FSlateColor::UseForeground()) .ButtonStyle(FAppStyle::Get(), "FlatButton") .ToolTipText(LOCTEXT("EditPostProcessAnimBPButtonToolTip", "Edit the post process Animation Blueprint.")) .OnClicked_Lambda(EditPostProcess) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(0.0f, 0.0f, 4.0f, 0.0f) [ SNew(STextBlock) .TextStyle(FAppStyle::Get(), "AnimViewport.MessageText") .Font(FAppStyle::Get().GetFontStyle("FontAwesome.9")) .Text(FEditorFontGlyphs::Pencil) ] +SHorizontalBox::Slot() .VAlign(VAlign_Center) .AutoWidth() [ SNew(STextBlock) .TextStyle(FAppStyle::Get(), "AnimViewport.MessageText") .Text(LOCTEXT("EditPostProcessAnimBPButtonText", "Edit")) ] ] ], FPersonaViewportNotificationOptions(TAttribute<EVisibility>::Create(GetVisibility)) )
```

<a id="sym-1072484"></a>

## SAnimationEditorViewportTabBody::AddPostProcessNotification::__anone2aec2772002

Source/Editor/Persona/Private/SAnimationEditorViewport.cpp, строка 2911 · function

```
SAnimationEditorViewportTabBody::AddPostProcessNotification::__anone2aec2772002()
```

Лямбда AST · строки 2911–2913

```
2910 Захват лямбды — [this]
2912 Возвращает CanDisablePostProcess() ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-1072485"></a>

## SAnimationEditorViewportTabBody::AddPostProcessNotification::__anone2aec2772102

Source/Editor/Persona/Private/SAnimationEditorViewport.cpp, строка 2916 · function

```
SAnimationEditorViewportTabBody::AddPostProcessNotification::__anone2aec2772102()
```

Лямбда AST · строки 2916–2926

```
2915 Захват лямбды — [this]
2917 Если (UDebugSkelMeshComponent* PreviewComponent = GetPreviewScene()->GetPreviewMeshComponent())
2919   Если (PreviewComponent->GetSkeletalMeshAsset() && PreviewComponent->GetSkeletalMeshAsset()->GetPostProcessAnimBlueprint() && PreviewComponent->GetSkeletalMeshAsset()->GetPostProcessAnimBlueprint()->ClassGeneratedBy)
2921     Возвращает FText::FromString(PreviewComponent->GetSkeletalMeshAsset()->GetPostProcessAnimBlueprint()->ClassGeneratedBy->GetName())
2925 Возвращает FText::GetEmpty()
```

<a id="sym-1072486"></a>

## SAnimationEditorViewportTabBody::AddPostProcessNotification::__anone2aec2772202

Source/Editor/Persona/Private/SAnimationEditorViewport.cpp, строка 2929 · function

```
SAnimationEditorViewportTabBody::AddPostProcessNotification::__anone2aec2772202()
```

Лямбда AST · строки 2929–2936

```
2928 Захват лямбды — [this]
2930 Если (UDebugSkelMeshComponent* PreviewComponent = GetPreviewScene()->GetPreviewMeshComponent())
2932   Возвращает (PreviewComponent->PostProcessAnimInstance && PreviewComponent->PostProcessAnimInstance->HasActiveCurves())
2935 Возвращает false
```

<a id="sym-1072487"></a>

## SAnimationEditorViewportTabBody::AddPostProcessNotification::__anone2aec2772302

Source/Editor/Persona/Private/SAnimationEditorViewport.cpp, строка 2939 · function

```
SAnimationEditorViewportTabBody::AddPostProcessNotification::__anone2aec2772302()
```

Лямбда AST · строки 2939–2943

```
2938 Захват лямбды — [this, GetPostProcessGraphName, DoesPostProcessModifyCurves]
2940 Возвращает IsDisablePostProcessChecked() ? FText::Format(LOCTEXT("PostProcessDisabledText", "Post process Animation Blueprint '{0}' is disabled."), GetPostProcessGraphName()) : FText::Format(LOCTEXT("PostProcessRunningText", "Post process Animation Blueprint '{0}' is running. {1}"), GetPostProcessGraphName(), DoesPostProcessModifyCurves() ? LOCTEXT("PostProcessModifiesCurves", "Post process modifes curves.") : FText::GetEmpty())
```

<a id="sym-1072488"></a>

## SAnimationEditorViewportTabBody::AddPostProcessNotification::__anone2aec2772402

Source/Editor/Persona/Private/SAnimationEditorViewport.cpp, строка 2946 · function

```
SAnimationEditorViewportTabBody::AddPostProcessNotification::__anone2aec2772402()
```

Лямбда AST · строки 2946–2948

```
2945 Захват лямбды — [this]
2947 Возвращает IsDisablePostProcessChecked() ? LOCTEXT("PostProcessEnableText", "Enable") : LOCTEXT("PostProcessDisableText", "Disable")
```

<a id="sym-1072489"></a>

## SAnimationEditorViewportTabBody::AddPostProcessNotification::__anone2aec2772502

Source/Editor/Persona/Private/SAnimationEditorViewport.cpp, строка 2951 · function

```
SAnimationEditorViewportTabBody::AddPostProcessNotification::__anone2aec2772502()
```

Лямбда AST · строки 2951–2953

```
2950 Захват лямбды — [this]
2952 Возвращает IsDisablePostProcessChecked() ? LOCTEXT("PostProcessEnableTooltip", "Enable post process animation blueprint.") : LOCTEXT("PostProcessDisableTooltip", "Disable post process animation blueprint.")
```

<a id="sym-1072490"></a>

## SAnimationEditorViewportTabBody::AddPostProcessNotification::__anone2aec2772602

Source/Editor/Persona/Private/SAnimationEditorViewport.cpp, строка 2956 · function

```
SAnimationEditorViewportTabBody::AddPostProcessNotification::__anone2aec2772602()
```

Лямбда AST · строки 2956–2958

```
2955 Захват лямбды — [this]
2957 Возвращает IsDisablePostProcessChecked() ? FEditorFontGlyphs::Check : FEditorFontGlyphs::Times
```

<a id="sym-1072491"></a>

## SAnimationEditorViewportTabBody::AddPostProcessNotification::__anone2aec2772702

Source/Editor/Persona/Private/SAnimationEditorViewport.cpp, строка 2961 · function

```
SAnimationEditorViewportTabBody::AddPostProcessNotification::__anone2aec2772702()
```

Лямбда AST · строки 2961–2964

```
2960 Захват лямбды — [this]
2962 Вызывает OnToggleDisablePostProcess()
2963 Возвращает FReply::Handled()
```

<a id="sym-1072492"></a>

## SAnimationEditorViewportTabBody::AddPostProcessNotification::__anone2aec2772802

Source/Editor/Persona/Private/SAnimationEditorViewport.cpp, строка 2967 · function

```
SAnimationEditorViewportTabBody::AddPostProcessNotification::__anone2aec2772802()
```

Лямбда AST · строки 2967–2977

```
2966 Захват лямбды — [this]
2968 Если (UDebugSkelMeshComponent* PreviewComponent = GetPreviewScene()->GetPreviewMeshComponent())
2970   Если (PreviewComponent->GetSkeletalMeshAsset() && !PreviewComponent->GetSkeletalMeshAsset()->IsCompiling() && PreviewComponent->GetSkeletalMeshAsset()->GetPostProcessAnimBlueprint())
2972     Вызывает GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->OpenEditorForAssets(TArray<UObject*>({ PreviewComponent->GetSkeletalMeshAsset()->GetPostProcessAnimBlueprint()->ClassGeneratedBy }))
2976 Возвращает FReply::Handled()
```

<a id="sym-1072493"></a>

## SAnimationEditorViewportTabBody::AddMinLODNotification

Source/Editor/Persona/Private/SAnimationEditorViewport.cpp, строка 3074 · function

```
void SAnimationEditorViewportTabBody::AddMinLODNotification()
```

AST · строки 3074–3122

```
3076 Если (WeakMinLODNotification.IsValid())
3078   Завершает вызов без значения
3081 Объявляет — auto GetMinLODNotificationVisibility = [this]() { if (GetPreviewScene()->GetPreviewMesh() && !GetPreviewScene()->GetPreviewMesh()->IsCompiling() && GetPreviewScene()->GetPreviewMesh()->GetDefaultMinLod() != 0) { return EVisibility::Visible; } return EVisibility::Collapsed; };
3091 Записывает в WeakMinLODNotification значение AddNotification(EMessageSeverity::Info, true, SNew(SHorizontalBox) .Visibility_Lambda(GetMinLODNotificationVisibility) .ToolTipText(LOCTEXT("MinLODNotificationTooltip", "This asset has a minimum LOD applied.")) +SHorizontalBox::Slot() .FillWidth(1.0f) .Padding(2.0f, 4.0f) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(0.0f, 0.0f, 4.0f, 0.0f) [ SNew(STextBlock) .TextStyle(FAppStyle::Get(), "AnimViewport.MessageText") .Font(FAppStyle::Get().GetFontStyle("FontAwesome.9")) .Text(FEditorFontGlyphs::Level_Down) ] +SHorizontalBox::Slot() .VAlign(VAlign_Center) .FillWidth(1.0f) [ SNew(STextBlock) .Text(LOCTEXT("MinLODNotification", "Min LOD applied")) .TextStyle(FAppStyle::Get(), "AnimViewport.MessageText") ] ], FPersonaViewportNotificationOptions(TAttribute<EVisibility>::Create(GetMinLODNotificationVisibility)) )
```

<a id="sym-1072494"></a>

## SAnimationEditorViewportTabBody::AddMinLODNotification::__anone2aec2772902

Source/Editor/Persona/Private/SAnimationEditorViewport.cpp, строка 3082 · function

```
SAnimationEditorViewportTabBody::AddMinLODNotification::__anone2aec2772902()
```

Лямбда AST · строки 3082–3089

```
3081 Захват лямбды — [this]
3083 Если (GetPreviewScene()->GetPreviewMesh() && !GetPreviewScene()->GetPreviewMesh()->IsCompiling() && GetPreviewScene()->GetPreviewMesh()->GetDefaultMinLod() != 0)
3085   Возвращает EVisibility::Visible
3088 Возвращает EVisibility::Collapsed
```

<a id="sym-1072495"></a>

## SAnimationEditorViewportTabBody::HandleFocusCamera

Source/Editor/Persona/Private/SAnimationEditorViewport.cpp, строка 3125 · function

```
void SAnimationEditorViewportTabBody::HandleFocusCamera()
```

AST · строки 3125–3131

```
3127 Если (const TSharedPtr<FAnimationViewportClient>& AnimViewportClient = GetAnimationViewportClient())
3129   Вызывает AnimViewportClient->FocusViewportOnPreviewMesh(false)
```

<a id="sym-1072496"></a>

## FAnimationEditorViewportRequiredArgs::FAnimationEditorViewportRequiredArgs

Source/Editor/Persona/Private/SAnimationEditorViewport.h, строка 28 · function

```
FAnimationEditorViewportRequiredArgs::FAnimationEditorViewportRequiredArgs(const TSharedRef<class IPersonaPreviewScene> & InPreviewScene,TSharedRef<class SAnimationEditorViewportTabBody> InTabBody,TSharedRef<class FAssetEditorToolkit> InAssetEditorToolkit,int32 InViewportIndex)
```

AST · строки 28–33

```
29 Инициализирует — : PreviewScene(InPreviewScene) , TabBody(InTabBody) , AssetEditorToolkit(InAssetEditorToolkit) , ViewportIndex(InViewportIndex)
33 Пустое тело функции.
```

<a id="sym-1072497"></a>

## SAnimationEditorViewport::SLATE_BEGIN_ARGS

Source/Editor/Persona/Private/SAnimationEditorViewport.h, строка 59 · function

```
SAnimationEditorViewport::SLATE_BEGIN_ARGS(SAnimationEditorViewport)
```

AST · строки 59–68

```
60 Инициализирует — : _ContextName(NAME_None) , _ShowShowMenu(true) , _ShowLODMenu(true) , _ShowPlaySpeedMenu(true) , _ShowStats(true) , _ShowFloorOptions(true) , _ShowTurnTable(true) , _ShowPhysicsMenu(false)
68 Пустое тело функции.
```

<a id="sym-1072498"></a>

## SAnimationEditorViewport::SLATE_ARGUMENT

Source/Editor/Persona/Private/SAnimationEditorViewport.h, строка 70 · prototype

```
SAnimationEditorViewport::SLATE_ARGUMENT(TArray<TSharedPtr<FExtender>>,Extenders)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-1072499"></a>

## SAnimationEditorViewport::~SAnimationEditorViewport

Source/Editor/Persona/Private/SAnimationEditorViewport.h, строка 91 · prototype

```
SAnimationEditorViewport::~SAnimationEditorViewport()
```

[Разбор связанной реализации](symbols-1073.md#sym-1072283)

<a id="sym-1072500"></a>

## SAnimationEditorViewport::GetViewportToolbar

Source/Editor/Persona/Private/SAnimationEditorViewport.h, строка 94 · function

```
TSharedPtr<SAnimViewportToolBar> SAnimationEditorViewport::GetViewportToolbar() const
```

AST · строки 94–94

```
94 Возвращает ViewportToolbar
```

<a id="sym-1072501"></a>

## SAnimationEditorViewport::IsPhysicsEditor

Source/Editor/Persona/Private/SAnimationEditorViewport.h, строка 96 · function

```
bool SAnimationEditorViewport::IsPhysicsEditor() const
```

AST · строки 96–96

```
96 Возвращает bShowPhysicsMenu
```

<a id="sym-1072502"></a>

## SAnimationEditorViewport::MakeEditorViewportClient

Source/Editor/Persona/Private/SAnimationEditorViewport.h, строка 99 · prototype

```
TSharedRef<FEditorViewportClient> SAnimationEditorViewport::MakeEditorViewportClient()
```

[Разбор связанной реализации](symbols-1073.md#sym-1072285)

Комментарий исходника

```
SEditorViewport interface
```

<a id="sym-1072503"></a>

## SAnimationEditorViewport::BuildViewportToolbar

Source/Editor/Persona/Private/SAnimationEditorViewport.h, строка 100 · prototype

```
TSharedPtr<SWidget> SAnimationEditorViewport::BuildViewportToolbar()
```

[Разбор связанной реализации](symbols-1073.md#sym-1072286)

<a id="sym-1072504"></a>

## SAnimationEditorViewport::CreatePreviewProfileController

Source/Editor/Persona/Private/SAnimationEditorViewport.h, строка 101 · prototype

```
TSharedPtr<IPreviewProfileController> SAnimationEditorViewport::CreatePreviewProfileController()
```

[Разбор связанной реализации](symbols-1073.md#sym-1072287)

<a id="sym-1072505"></a>

## SAnimationEditorViewport::OnFocusViewportToSelection

Source/Editor/Persona/Private/SAnimationEditorViewport.h, строка 102 · prototype

```
void SAnimationEditorViewport::OnFocusViewportToSelection()
```

[Разбор связанной реализации](symbols-1073.md#sym-1072290)

<a id="sym-1072506"></a>

## SAnimationEditorViewport::PopulateViewportOverlays

Source/Editor/Persona/Private/SAnimationEditorViewport.h, строка 103 · prototype

```
void SAnimationEditorViewport::PopulateViewportOverlays(TSharedRef<SOverlay> Overlay)
```

[Разбор связанной реализации](symbols-1073.md#sym-1072284)

<a id="sym-1072507"></a>

## SAnimationEditorViewport::PostUndo

Source/Editor/Persona/Private/SAnimationEditorViewport.h, строка 107 · prototype

```
void SAnimationEditorViewport::PostUndo(bool bSuccess)
```

[Разбор связанной реализации](symbols-1073.md#sym-1072288)

Комментарий исходника

```
Handle undo/redo by refreshing the viewport
```

<a id="sym-1072508"></a>

## SAnimationEditorViewport::PostRedo

Source/Editor/Persona/Private/SAnimationEditorViewport.h, строка 108 · prototype

```
void SAnimationEditorViewport::PostRedo(bool bSuccess)
```

[Разбор связанной реализации](symbols-1073.md#sym-1072289)

<a id="sym-1072509"></a>

## SAnimationEditorViewport::BindCommands

Source/Editor/Persona/Private/SAnimationEditorViewport.h, строка 110 · prototype

```
void SAnimationEditorViewport::BindCommands()
```

[Разбор связанной реализации](symbols-1073.md#sym-1072291)

<a id="sym-1072510"></a>

## SAnimationEditorViewport::OnDragEnter

Source/Editor/Persona/Private/SAnimationEditorViewport.h, строка 111 · prototype

```
void SAnimationEditorViewport::OnDragEnter(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-1073.md#sym-1072292)

<a id="sym-1072511"></a>

## SAnimationEditorViewport::OnDragLeave

Source/Editor/Persona/Private/SAnimationEditorViewport.h, строка 112 · prototype

```
void SAnimationEditorViewport::OnDragLeave(const FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-1073.md#sym-1072293)

<a id="sym-1072512"></a>

## SAnimationEditorViewport::OnDrop

Source/Editor/Persona/Private/SAnimationEditorViewport.h, строка 113 · prototype

```
FReply SAnimationEditorViewport::OnDrop(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-1073.md#sym-1072294)

<a id="sym-1072513"></a>

## SAnimationEditorViewportTabBody::SLATE_BEGIN_ARGS

Source/Editor/Persona/Private/SAnimationEditorViewport.h, строка 173 · function

```
SAnimationEditorViewportTabBody::SLATE_BEGIN_ARGS(SAnimationEditorViewportTabBody)
```

AST · строки 173–185

```
174 Инициализирует — : _BlueprintEditor() , _ContextName(NAME_None) , _ShowShowMenu(true) , _ShowLODMenu(true) , _ShowPlaySpeedMenu(true) , _ShowTimeline(true) , _ShowStats(true) , _AlwaysShowTransformToolbar(false) , _ShowFloorOptions(true) , _ShowTurnTable(true) , _ShowPhysicsMenu(false)
185 Пустое тело функции.
```

<a id="sym-1072514"></a>

## SAnimationEditorViewportTabBody::Construct

Source/Editor/Persona/Private/SAnimationEditorViewport.h, строка 219 · prototype

```
void SAnimationEditorViewportTabBody::Construct(const FArguments & InArgs,const TSharedRef<class IPersonaPreviewScene> & InPreviewScene,const TSharedRef<class FAssetEditorToolkit> & InAssetEditorToolkit,int32 InViewportIndex)
```

[Разбор связанной реализации](symbols-1073.md#sym-1072316)

<a id="sym-1072515"></a>

## SAnimationEditorViewportTabBody::SAnimationEditorViewportTabBody

Source/Editor/Persona/Private/SAnimationEditorViewport.h, строка 220 · prototype

```
SAnimationEditorViewportTabBody::SAnimationEditorViewportTabBody()
```

[Разбор связанной реализации](symbols-1073.md#sym-1072295)

<a id="sym-1072516"></a>

## SAnimationEditorViewportTabBody::SaveState

Source/Editor/Persona/Private/SAnimationEditorViewport.h, строка 223 · prototype

```
TSharedRef<IPersonaViewportState> SAnimationEditorViewportTabBody::SaveState() const
```

[Разбор связанной реализации](symbols-1073.md#sym-1072299)

Комментарий исходника

```
IPersonaViewport interface
```

<a id="sym-1072517"></a>

## SAnimationEditorViewportTabBody::RestoreState

Source/Editor/Persona/Private/SAnimationEditorViewport.h, строка 224 · prototype

```
void SAnimationEditorViewportTabBody::RestoreState(TSharedRef<IPersonaViewportState> InState)
```

[Разбор связанной реализации](symbols-1073.md#sym-1072300)

<a id="sym-1072518"></a>

## SAnimationEditorViewportTabBody::GetViewportClient

Source/Editor/Persona/Private/SAnimationEditorViewport.h, строка 225 · prototype

```
FEditorViewportClient & SAnimationEditorViewportTabBody::GetViewportClient() const
```

[Разбор связанной реализации](symbols-1073.md#sym-1072301)

<a id="sym-1072519"></a>

## SAnimationEditorViewportTabBody::GetPinnedCommandList

Source/Editor/Persona/Private/SAnimationEditorViewport.h, строка 226 · prototype

```
TSharedRef<IPinnedCommandList> SAnimationEditorViewportTabBody::GetPinnedCommandList() const
```

[Разбор связанной реализации](symbols-1073.md#sym-1072302)

<a id="sym-1072520"></a>

## SAnimationEditorViewportTabBody::AddNotification

Source/Editor/Persona/Private/SAnimationEditorViewport.h, строка 227 · prototype

```
TWeakPtr<SWidget> SAnimationEditorViewportTabBody::AddNotification(TAttribute<EMessageSeverity::Type> InSeverity,TAttribute<bool> InCanBeDismissed,const TSharedRef<SWidget> & InNotificationWidget,FPersonaViewportNotificationOptions InOptions)
```

[Разбор связанной реализации](symbols-1073.md#sym-1072304)

<a id="sym-1072521"></a>

## SAnimationEditorViewportTabBody::RemoveNotification

Source/Editor/Persona/Private/SAnimationEditorViewport.h, строка 228 · prototype

```
void SAnimationEditorViewportTabBody::RemoveNotification(const TWeakPtr<SWidget> & InContainingWidget)
```

[Разбор связанной реализации](symbols-1073.md#sym-1072309)

<a id="sym-1072522"></a>

## SAnimationEditorViewportTabBody::GetKeyDownDelegate

Source/Editor/Persona/Private/SAnimationEditorViewport.h, строка 229 · function

```
FPersonaViewportKeyDownDelegate & SAnimationEditorViewportTabBody::GetKeyDownDelegate()
```

Границы Ctags · строки 229–229

```
229 Возвращает OnKeyDownDelegate
```

<a id="sym-1072523"></a>

## SAnimationEditorViewportTabBody::AddOverlayWidget

Source/Editor/Persona/Private/SAnimationEditorViewport.h, строка 230 · prototype

```
void SAnimationEditorViewportTabBody::AddOverlayWidget(TSharedRef<SWidget> InOverlaidWidget,int32 ZOrder=INDEX_NONE)
```

[Разбор связанной реализации](symbols-1073.md#sym-1072310)

<a id="sym-1072524"></a>

## SAnimationEditorViewportTabBody::RemoveOverlayWidget

Source/Editor/Persona/Private/SAnimationEditorViewport.h, строка 231 · prototype

```
void SAnimationEditorViewportTabBody::RemoveOverlayWidget(TSharedRef<SWidget> InOverlaidWidget)
```

[Разбор связанной реализации](symbols-1073.md#sym-1072311)

<a id="sym-1072525"></a>

## SAnimationEditorViewportTabBody::OnKeyDown

Source/Editor/Persona/Private/SAnimationEditorViewport.h, строка 235 · prototype

```
FReply SAnimationEditorViewportTabBody::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

[Разбор связанной реализации](symbols-1073.md#sym-1072315)

Комментарий исходника

```
SWidget interface
```

<a id="sym-1072526"></a>

## SAnimationEditorViewportTabBody::RefreshViewport

Source/Editor/Persona/Private/SAnimationEditorViewport.h, строка 237 · prototype

```
void SAnimationEditorViewportTabBody::RefreshViewport()
```

[Разбор связанной реализации](symbols-1073.md#sym-1072312)

<a id="sym-1072527"></a>

## SAnimationEditorViewportTabBody::GetCommandList

Source/Editor/Persona/Private/SAnimationEditorViewport.h, строка 242 · function

```
const TSharedPtr<FUICommandList_Pinnable> & SAnimationEditorViewportTabBody::GetCommandList() const
```

Границы Ctags · строки 242–242

```
242 Возвращает UICommandList
```

<a id="sym-1072528"></a>

## SAnimationEditorViewportTabBody::HandlePreviewMeshChanged

Source/Editor/Persona/Private/SAnimationEditorViewport.h, строка 245 · prototype

```
void SAnimationEditorViewportTabBody::HandlePreviewMeshChanged(class USkeletalMesh * OldSkeletalMesh,class USkeletalMesh * NewSkeletalMesh)
```

[Разбор связанной реализации](symbols-1073.md#sym-1072409)

Комментарий исходника

```
Handle the skeletal mesh changing
```

<a id="sym-1072529"></a>

## SAnimationEditorViewportTabBody::GetLODModelCount

Source/Editor/Persona/Private/SAnimationEditorViewport.h, строка 248 · prototype

```
int32 SAnimationEditorViewportTabBody::GetLODModelCount() const
```

[Разбор связанной реализации](symbols-1073.md#sym-1072325)

Комментарий исходника

```
Function to get the number of LOD models associated with the preview skeletal mesh
```

<a id="sym-1072530"></a>

## SAnimationEditorViewportTabBody::IsLODModelSelected

Source/Editor/Persona/Private/SAnimationEditorViewport.h, строка 251 · prototype

```
bool SAnimationEditorViewportTabBody::IsLODModelSelected(int32 LODSelectionType) const
```

[Разбор связанной реализации](symbols-1073.md#sym-1072419)

Комментарий исходника

```
LOD model selection checking function
```

<a id="sym-1072531"></a>

## SAnimationEditorViewportTabBody::IsTrackingAttachedMeshLOD

Source/Editor/Persona/Private/SAnimationEditorViewport.h, строка 252 · prototype

```
bool SAnimationEditorViewportTabBody::IsTrackingAttachedMeshLOD() const
```

[Разбор связанной реализации](symbols-1073.md#sym-1072420)

<a id="sym-1072532"></a>

## SAnimationEditorViewportTabBody::GetLODSelection

Source/Editor/Persona/Private/SAnimationEditorViewport.h, строка 253 · prototype

```
int32 SAnimationEditorViewportTabBody::GetLODSelection() const
```

[Разбор связанной реализации](symbols-1073.md#sym-1072418)

<a id="sym-1072533"></a>

## SAnimationEditorViewportTabBody::GetViewportWidget

Source/Editor/Persona/Private/SAnimationEditorViewport.h, строка 256 · function

```
TSharedPtr<class SEditorViewport> SAnimationEditorViewportTabBody::GetViewportWidget() const
```

AST · строки 256–256

```
256 Возвращает ViewportWidget
```

<a id="sym-1072534"></a>

## SAnimationEditorViewportTabBody::GetLevelViewportClient

Source/Editor/Persona/Private/SAnimationEditorViewport.h, строка 259 · function

```
FEditorViewportClient & SAnimationEditorViewportTabBody::GetLevelViewportClient()
```

Границы Ctags · строки 259–262

```
261 Возвращает *LevelViewportClient
```

<a id="sym-1072535"></a>

## SAnimationEditorViewportTabBody::GetAnimationViewportClient

Source/Editor/Persona/Private/SAnimationEditorViewport.h, строка 265 · prototype

```
TSharedPtr<class FAnimationViewportClient> SAnimationEditorViewportTabBody::GetAnimationViewportClient() const
```

[Разбор связанной реализации](symbols-1073.md#sym-1072432)

Комментарий исходника

```
Gets the animation viewport client
```

<a id="sym-1072536"></a>

## SAnimationEditorViewportTabBody::GetDisplayString

Source/Editor/Persona/Private/SAnimationEditorViewport.h, строка 268 · prototype

```
FText SAnimationEditorViewportTabBody::GetDisplayString() const
```

[Разбор связанной реализации](symbols-1073.md#sym-1072298)

Комментарий исходника

```
Returns Detail description of what's going with viewport *
```

<a id="sym-1072537"></a>

## SAnimationEditorViewportTabBody::CanUseGizmos

Source/Editor/Persona/Private/SAnimationEditorViewport.h, строка 271 · prototype

```
bool SAnimationEditorViewportTabBody::CanUseGizmos() const
```

[Разбор связанной реализации](symbols-1073.md#sym-1072296)

Комментарий исходника

```
Can we use gizmos?
```

<a id="sym-1072538"></a>

## SAnimationEditorViewportTabBody::IsAutoAlignFloor

Source/Editor/Persona/Private/SAnimationEditorViewport.h, строка 274 · prototype

```
bool SAnimationEditorViewportTabBody::IsAutoAlignFloor() const
```

[Разбор связанной реализации](symbols-1073.md#sym-1072382)

Комментарий исходника

```
Function to check whether floor is auto aligned or not
```

<a id="sym-1072539"></a>

## SAnimationEditorViewportTabBody::SetWindStrength

Source/Editor/Persona/Private/SAnimationEditorViewport.h, строка 276 · prototype

```
void SAnimationEditorViewportTabBody::SetWindStrength(float SliderPos)
```

[Разбор связанной реализации](symbols-1073.md#sym-1072473)

<a id="sym-1072540"></a>

## SAnimationEditorViewportTabBody::GetWindStrengthSliderValue

Source/Editor/Persona/Private/SAnimationEditorViewport.h, строка 279 · prototype

```
TOptional<float> SAnimationEditorViewportTabBody::GetWindStrengthSliderValue() const
```

[Разбор связанной реализации](symbols-1073.md#sym-1072474)

Комментарий исходника

```
Function to get slider value which represents wind strength (0 - 1)
```

<a id="sym-1072541"></a>

## SAnimationEditorViewportTabBody::IsApplyingClothWind

Source/Editor/Persona/Private/SAnimationEditorViewport.h, строка 281 · prototype

```
bool SAnimationEditorViewportTabBody::IsApplyingClothWind() const
```

[Разбор связанной реализации](symbols-1073.md#sym-1072470)

<a id="sym-1072542"></a>

## SAnimationEditorViewportTabBody::SetGravityScale

Source/Editor/Persona/Private/SAnimationEditorViewport.h, строка 284 · prototype

```
void SAnimationEditorViewportTabBody::SetGravityScale(float SliderPos)
```

[Разбор связанной реализации](symbols-1073.md#sym-1072475)

Комментарий исходника

```
Show gravity scale
```

<a id="sym-1072543"></a>

## SAnimationEditorViewportTabBody::GetGravityScaleSliderValue

Source/Editor/Persona/Private/SAnimationEditorViewport.h, строка 285 · prototype

```
float SAnimationEditorViewportTabBody::GetGravityScaleSliderValue() const
```

[Разбор связанной реализации](symbols-1073.md#sym-1072476)

<a id="sym-1072544"></a>

## SAnimationEditorViewportTabBody::SetBoneDrawSize

Source/Editor/Persona/Private/SAnimationEditorViewport.h, строка 288 · prototype

```
void SAnimationEditorViewportTabBody::SetBoneDrawSize(float BoneDrawSize)
```

[Разбор связанной реализации](symbols-1073.md#sym-1072366)

Комментарий исходника

```
Adjustable bone draw size
```

<a id="sym-1072545"></a>

## SAnimationEditorViewportTabBody::GetBoneDrawSize

Source/Editor/Persona/Private/SAnimationEditorViewport.h, строка 289 · prototype

```
float SAnimationEditorViewportTabBody::GetBoneDrawSize() const
```

[Разбор связанной реализации](symbols-1073.md#sym-1072367)

<a id="sym-1072546"></a>

## SAnimationEditorViewportTabBody::SetCustomTurnTableSpeed

Source/Editor/Persona/Private/SAnimationEditorViewport.h, строка 291 · prototype

```
void SAnimationEditorViewportTabBody::SetCustomTurnTableSpeed(float InCustomTurnTableSpeed)
```

[Разбор связанной реализации](symbols-1073.md#sym-1072368)

<a id="sym-1072547"></a>

## SAnimationEditorViewportTabBody::GetCustomTurnTableSpeed

Source/Editor/Persona/Private/SAnimationEditorViewport.h, строка 292 · prototype

```
float SAnimationEditorViewportTabBody::GetCustomTurnTableSpeed() const
```

[Разбор связанной реализации](symbols-1073.md#sym-1072369)

<a id="sym-1072548"></a>

## SAnimationEditorViewportTabBody::OnSetLODModel

Source/Editor/Persona/Private/SAnimationEditorViewport.h, строка 295 · prototype

```
void SAnimationEditorViewportTabBody::OnSetLODModel(int32 LODSelectionType)
```

[Разбор связанной реализации](symbols-1073.md#sym-1072421)

Комментарий исходника

```
Function to set LOD model selection
```

<a id="sym-1072549"></a>

## SAnimationEditorViewportTabBody::OnSetLODTrackDebuggedInstance

Source/Editor/Persona/Private/SAnimationEditorViewport.h, строка 296 · prototype

```
void SAnimationEditorViewportTabBody::OnSetLODTrackDebuggedInstance()
```

[Разбор связанной реализации](symbols-1073.md#sym-1072422)

<a id="sym-1072550"></a>

## SAnimationEditorViewportTabBody::OnLODModelChanged

Source/Editor/Persona/Private/SAnimationEditorViewport.h, строка 297 · prototype

```
void SAnimationEditorViewportTabBody::OnLODModelChanged()
```

[Разбор связанной реализации](symbols-1073.md#sym-1072423)

<a id="sym-1072551"></a>

## SAnimationEditorViewportTabBody::OnDebugForcedLODChanged

Source/Editor/Persona/Private/SAnimationEditorViewport.h, строка 298 · prototype

```
void SAnimationEditorViewportTabBody::OnDebugForcedLODChanged()
```

[Разбор связанной реализации](symbols-1073.md#sym-1072424)

<a id="sym-1072552"></a>

## SAnimationEditorViewportTabBody::OnSetSkinWeightProfile

Source/Editor/Persona/Private/SAnimationEditorViewport.h, строка 300 · prototype

```
void SAnimationEditorViewportTabBody::OnSetSkinWeightProfile(FName InProfileName,ESkinWeightProfileLayer InLayer)
```

[Разбор связанной реализации](symbols-1073.md#sym-1072425)

<a id="sym-1072553"></a>

## SAnimationEditorViewportTabBody::IsSkinWeightProfileSelected

Source/Editor/Persona/Private/SAnimationEditorViewport.h, строка 301 · prototype

```
bool SAnimationEditorViewportTabBody::IsSkinWeightProfileSelected(FName InProfileName,ESkinWeightProfileLayer InLayer) const
```

[Разбор связанной реализации](symbols-1073.md#sym-1072426)

<a id="sym-1072554"></a>

## SAnimationEditorViewportTabBody::GetSelectedProfileNames

Source/Editor/Persona/Private/SAnimationEditorViewport.h, строка 302 · prototype

```
TArray<FName> SAnimationEditorViewportTabBody::GetSelectedProfileNames() const
```

[Разбор связанной реализации](symbols-1073.md#sym-1072427)

<a id="sym-1072555"></a>

## SAnimationEditorViewportTabBody::OnBeginSliderMovementFloorOffset

Source/Editor/Persona/Private/SAnimationEditorViewport.h, строка 304 · prototype

```
void SAnimationEditorViewportTabBody::OnBeginSliderMovementFloorOffset()
```

[Разбор связанной реализации](symbols-1073.md#sym-1072428)

<a id="sym-1072556"></a>

## SAnimationEditorViewportTabBody::OnFloorOffsetChanged

Source/Editor/Persona/Private/SAnimationEditorViewport.h, строка 305 · prototype

```
void SAnimationEditorViewportTabBody::OnFloorOffsetChanged(float InNewValue)
```

[Разбор связанной реализации](symbols-1073.md#sym-1072429)

<a id="sym-1072557"></a>

## SAnimationEditorViewportTabBody::OnFloorOffsetCommitted

Source/Editor/Persona/Private/SAnimationEditorViewport.h, строка 306 · prototype

```
void SAnimationEditorViewportTabBody::OnFloorOffsetCommitted(float InNewValue,ETextCommit::Type InCommitType)
```

[Разбор связанной реализации](symbols-1073.md#sym-1072430)

<a id="sym-1072558"></a>

## SAnimationEditorViewportTabBody::GetPinnedCommands

Source/Editor/Persona/Private/SAnimationEditorViewport.h, строка 308 · prototype

```
const TSharedPtr<IPinnedCommandList> & SAnimationEditorViewportTabBody::GetPinnedCommands()
```

[Разбор связанной реализации](symbols-1073.md#sym-1072303)

<a id="sym-1072559"></a>

## SAnimationEditorViewportTabBody::GetPreviewScene

Source/Editor/Persona/Private/SAnimationEditorViewport.h, строка 311 · function

```
TSharedRef<class FAnimationEditorPreviewScene> SAnimationEditorViewportTabBody::GetPreviewScene() const
```

AST · строки 311–311

```
311 Возвращает PreviewScenePtr.Pin().ToSharedRef()
```

<a id="sym-1072560"></a>

## SAnimationEditorViewportTabBody::GetAssetEditorToolkit

Source/Editor/Persona/Private/SAnimationEditorViewport.h, строка 314 · prototype

```
TSharedPtr<class FAssetEditorToolkit> SAnimationEditorViewportTabBody::GetAssetEditorToolkit() const
```

[Разбор связанной реализации](symbols-1073.md#sym-1072313)

Комментарий исходника

```
Get the asset editor toolkit we are embedded in
```

<a id="sym-1072561"></a>

## SAnimationEditorViewportTabBody::IsVisible

Source/Editor/Persona/Private/SAnimationEditorViewport.h, строка 317 · prototype

```
bool SAnimationEditorViewportTabBody::IsVisible() const
```

[Разбор связанной реализации](symbols-1073.md#sym-1072314)

<a id="sym-1072562"></a>

## SAnimationEditorViewportTabBody::BindCommands

Source/Editor/Persona/Private/SAnimationEditorViewport.h, строка 322 · prototype

```
void SAnimationEditorViewportTabBody::BindCommands()
```

[Разбор связанной реализации](symbols-1073.md#sym-1072317)

Комментарий исходника

```
Binds our UI commands to delegates
```

<a id="sym-1072563"></a>

## SAnimationEditorViewportTabBody::OnShowMorphTargets

Source/Editor/Persona/Private/SAnimationEditorViewport.h, строка 325 · prototype

```
void SAnimationEditorViewportTabBody::OnShowMorphTargets()
```

[Разбор связанной реализации](symbols-1073.md#sym-1072326)

Комментарий исходника

```
Show Morphtarget of SkeletalMesh *
```

<a id="sym-1072564"></a>

## SAnimationEditorViewportTabBody::IsShowingMorphTargets

Source/Editor/Persona/Private/SAnimationEditorViewport.h, строка 327 · prototype

```
bool SAnimationEditorViewportTabBody::IsShowingMorphTargets() const
```

[Разбор связанной реализации](symbols-1073.md#sym-1072341)

<a id="sym-1072565"></a>

## SAnimationEditorViewportTabBody::OnShowRawAnimation

Source/Editor/Persona/Private/SAnimationEditorViewport.h, строка 330 · prototype

```
void SAnimationEditorViewportTabBody::OnShowRawAnimation()
```

[Разбор связанной реализации](symbols-1073.md#sym-1072330)

Комментарий исходника

```
Show Raw Animation on top of Compressed Animation *
```

<a id="sym-1072566"></a>

## SAnimationEditorViewportTabBody::IsShowingRawAnimation

Source/Editor/Persona/Private/SAnimationEditorViewport.h, строка 332 · prototype

```
bool SAnimationEditorViewportTabBody::IsShowingRawAnimation() const
```

[Разбор связанной реализации](symbols-1073.md#sym-1072346)

<a id="sym-1072567"></a>

## SAnimationEditorViewportTabBody::OnToggleDisablePostProcess

Source/Editor/Persona/Private/SAnimationEditorViewport.h, строка 335 · prototype

```
void SAnimationEditorViewportTabBody::OnToggleDisablePostProcess()
```

[Разбор связанной реализации](symbols-1073.md#sym-1072347)

Комментарий исходника

```
Handlers for the disable post process flag
```

<a id="sym-1072568"></a>

## SAnimationEditorViewportTabBody::CanDisablePostProcess

Source/Editor/Persona/Private/SAnimationEditorViewport.h, строка 336 · prototype

```
bool SAnimationEditorViewportTabBody::CanDisablePostProcess() const
```

[Разбор связанной реализации](symbols-1073.md#sym-1072349)

<a id="sym-1072569"></a>

## SAnimationEditorViewportTabBody::IsDisablePostProcessChecked

Source/Editor/Persona/Private/SAnimationEditorViewport.h, строка 337 · prototype

```
bool SAnimationEditorViewportTabBody::IsDisablePostProcessChecked()
```

[Разбор связанной реализации](symbols-1073.md#sym-1072350)

<a id="sym-1072570"></a>

## SAnimationEditorViewportTabBody::OnShowNonRetargetedAnimation

Source/Editor/Persona/Private/SAnimationEditorViewport.h, строка 340 · prototype

```
void SAnimationEditorViewportTabBody::OnShowNonRetargetedAnimation()
```

[Разбор связанной реализации](symbols-1073.md#sym-1072332)

Комментарий исходника

```
Show non retargeted animation.
```

<a id="sym-1072571"></a>

## SAnimationEditorViewportTabBody::IsShowingNonRetargetedPose

Source/Editor/Persona/Private/SAnimationEditorViewport.h, строка 342 · prototype

```
bool SAnimationEditorViewportTabBody::IsShowingNonRetargetedPose() const
```

[Разбор связанной реализации](symbols-1073.md#sym-1072351)

<a id="sym-1072572"></a>

## SAnimationEditorViewportTabBody::OnShowSourceRawAnimation

Source/Editor/Persona/Private/SAnimationEditorViewport.h, строка 345 · prototype

```
void SAnimationEditorViewportTabBody::OnShowSourceRawAnimation()
```

[Разбор связанной реализации](symbols-1073.md#sym-1072334)

Комментарий исходника

```
Show non retargeted animation.
```

<a id="sym-1072573"></a>

## SAnimationEditorViewportTabBody::IsShowingSourceRawAnimation

Source/Editor/Persona/Private/SAnimationEditorViewport.h, строка 347 · prototype

```
bool SAnimationEditorViewportTabBody::IsShowingSourceRawAnimation() const
```

[Разбор связанной реализации](symbols-1073.md#sym-1072353)

<a id="sym-1072574"></a>

## SAnimationEditorViewportTabBody::OnShowBakedAnimation

Source/Editor/Persona/Private/SAnimationEditorViewport.h, строка 350 · prototype

```
void SAnimationEditorViewportTabBody::OnShowBakedAnimation()
```

[Разбор связанной реализации](symbols-1073.md#sym-1072336)

Комментарий исходника

```
Show non retargeted animation.
```

<a id="sym-1072575"></a>

## SAnimationEditorViewportTabBody::IsShowingBakedAnimation

Source/Editor/Persona/Private/SAnimationEditorViewport.h, строка 352 · prototype

```
bool SAnimationEditorViewportTabBody::IsShowingBakedAnimation() const
```

[Разбор связанной реализации](symbols-1073.md#sym-1072354)

<a id="sym-1072576"></a>

## SAnimationEditorViewportTabBody::OnShowAdditiveBase

Source/Editor/Persona/Private/SAnimationEditorViewport.h, строка 356 · prototype

```
void SAnimationEditorViewportTabBody::OnShowAdditiveBase()
```

[Разбор связанной реализации](symbols-1073.md#sym-1072338)

Комментарий исходника

```
Additive Base Pose on top of full animation *
```

<a id="sym-1072577"></a>

## SAnimationEditorViewportTabBody::IsShowingAdditiveBase

Source/Editor/Persona/Private/SAnimationEditorViewport.h, строка 358 · prototype

```
bool SAnimationEditorViewportTabBody::IsShowingAdditiveBase() const
```

[Разбор связанной реализации](symbols-1073.md#sym-1072352)

<a id="sym-1072578"></a>

## SAnimationEditorViewportTabBody::IsPreviewingAnimation

Source/Editor/Persona/Private/SAnimationEditorViewport.h, строка 360 · prototype

```
bool SAnimationEditorViewportTabBody::IsPreviewingAnimation() const
```

[Разбор связанной реализации](symbols-1073.md#sym-1072340)

<a id="sym-1072579"></a>

## SAnimationEditorViewportTabBody::OnShowBoneNames

Source/Editor/Persona/Private/SAnimationEditorViewport.h, строка 363 · prototype

```
void SAnimationEditorViewportTabBody::OnShowBoneNames()
```

[Разбор связанной реализации](symbols-1073.md#sym-1072328)

Комментарий исходника

```
Function to show/hide bone names
```

<a id="sym-1072580"></a>

## SAnimationEditorViewportTabBody::IsShowingBoneNames

Source/Editor/Persona/Private/SAnimationEditorViewport.h, строка 366 · prototype

```
bool SAnimationEditorViewportTabBody::IsShowingBoneNames() const
```

[Разбор связанной реализации](symbols-1073.md#sym-1072342)

Комментарий исходника

```
Function to check whether bone names are displayed or not
```

<a id="sym-1072581"></a>

## SAnimationEditorViewportTabBody::OnShowBoneColors

Source/Editor/Persona/Private/SAnimationEditorViewport.h, строка 369 · prototype

```
void SAnimationEditorViewportTabBody::OnShowBoneColors()
```

[Разбор связанной реализации](symbols-1073.md#sym-1072343)

Комментарий исходника

```
Function to show/hide bone colors
```

<a id="sym-1072582"></a>

## SAnimationEditorViewportTabBody::IsShowingBoneColors

Source/Editor/Persona/Private/SAnimationEditorViewport.h, строка 372 · prototype

```
bool SAnimationEditorViewportTabBody::IsShowingBoneColors() const
```

[Разбор связанной реализации](symbols-1073.md#sym-1072345)

Комментарий исходника

```
Function to check whether bone's are using multiple colors
```

<a id="sym-1072583"></a>

## SAnimationEditorViewportTabBody::OnShowOverlayNone

Source/Editor/Persona/Private/SAnimationEditorViewport.h, строка 375 · prototype

```
void SAnimationEditorViewportTabBody::OnShowOverlayNone()
```

[Разбор связанной реализации](symbols-1073.md#sym-1072357)

Комментарий исходника

```
Function to show/hide selected bone weight
```

<a id="sym-1072584"></a>

## SAnimationEditorViewportTabBody::IsShowingOverlayNone

Source/Editor/Persona/Private/SAnimationEditorViewport.h, строка 378 · prototype

```
bool SAnimationEditorViewportTabBody::IsShowingOverlayNone() const
```

[Разбор связанной реализации](symbols-1073.md#sym-1072359)

Комментарий исходника

```
Function to check whether bone weights are displayed or not
```

<a id="sym-1072585"></a>

## SAnimationEditorViewportTabBody::OnShowOverlayBoneWeight

Source/Editor/Persona/Private/SAnimationEditorViewport.h, строка 381 · prototype

```
void SAnimationEditorViewportTabBody::OnShowOverlayBoneWeight()
```

[Разбор связанной реализации](symbols-1073.md#sym-1072360)

Комментарий исходника

```
Function to show/hide selected bone weight
```

<a id="sym-1072586"></a>

## SAnimationEditorViewportTabBody::IsShowingOverlayBoneWeight

Source/Editor/Persona/Private/SAnimationEditorViewport.h, строка 384 · prototype

```
bool SAnimationEditorViewportTabBody::IsShowingOverlayBoneWeight() const
```

[Разбор связанной реализации](symbols-1073.md#sym-1072362)

Комментарий исходника

```
Function to check whether bone weights are displayed or not
```

<a id="sym-1072587"></a>

## SAnimationEditorViewportTabBody::OnShowOverlayMorphTargetVert

Source/Editor/Persona/Private/SAnimationEditorViewport.h, строка 387 · prototype

```
void SAnimationEditorViewportTabBody::OnShowOverlayMorphTargetVert()
```

[Разбор связанной реализации](symbols-1073.md#sym-1072363)

Комментарий исходника

```
Function to show/hide selected morphtarget overlay
```

<a id="sym-1072588"></a>

## SAnimationEditorViewportTabBody::IsShowingOverlayMorphTargetVerts

Source/Editor/Persona/Private/SAnimationEditorViewport.h, строка 390 · prototype

```
bool SAnimationEditorViewportTabBody::IsShowingOverlayMorphTargetVerts() const
```

[Разбор связанной реализации](symbols-1073.md#sym-1072365)

Комментарий исходника

```
Function to check whether morphtarget overlay is displayed or not
```

<a id="sym-1072589"></a>

## SAnimationEditorViewportTabBody::OnSetBoneDrawMode

Source/Editor/Persona/Private/SAnimationEditorViewport.h, строка 393 · prototype

```
void SAnimationEditorViewportTabBody::OnSetBoneDrawMode(int32 BoneDrawMode)
```

[Разбор связанной реализации](symbols-1073.md#sym-1072370)

Комментарий исходника

```
Function to set Local axes mode of the specificed type
```

<a id="sym-1072590"></a>

## SAnimationEditorViewportTabBody::IsBoneDrawModeSet

Source/Editor/Persona/Private/SAnimationEditorViewport.h, строка 396 · prototype

```
bool SAnimationEditorViewportTabBody::IsBoneDrawModeSet(int32 BoneDrawMode) const
```

[Разбор связанной реализации](symbols-1073.md#sym-1072371)

Комментарий исходника

```
Local axes mode checking function for the specificed type
```

<a id="sym-1072591"></a>

## SAnimationEditorViewportTabBody::ToggleShowAllBones

Source/Editor/Persona/Private/SAnimationEditorViewport.h, строка 399 · prototype

```
void SAnimationEditorViewportTabBody::ToggleShowAllBones()
```

[Разбор связанной реализации](symbols-1073.md#sym-1072372)

Комментарий исходника

```
Toggles showing all bones when not all bones are shown, none otherwise
```

<a id="sym-1072592"></a>

## SAnimationEditorViewportTabBody::OnSetLocalAxesMode

Source/Editor/Persona/Private/SAnimationEditorViewport.h, строка 402 · prototype

```
void SAnimationEditorViewportTabBody::OnSetLocalAxesMode(int32 LocalAxesMode)
```

[Разбор связанной реализации](symbols-1073.md#sym-1072373)

Комментарий исходника

```
Function to set Local axes mode of the specificed type
```

<a id="sym-1072593"></a>

## SAnimationEditorViewportTabBody::IsLocalAxesModeSet

Source/Editor/Persona/Private/SAnimationEditorViewport.h, строка 405 · prototype

```
bool SAnimationEditorViewportTabBody::IsLocalAxesModeSet(int32 LocalAxesMode) const
```

[Разбор связанной реализации](symbols-1073.md#sym-1072374)

Комментарий исходника

```
Local axes mode checking function for the specificed type
```

<a id="sym-1072594"></a>

## SAnimationEditorViewportTabBody::OnShowSockets

Source/Editor/Persona/Private/SAnimationEditorViewport.h, строка 408 · prototype

```
void SAnimationEditorViewportTabBody::OnShowSockets()
```

[Разбор связанной реализации](symbols-1073.md#sym-1072375)

Комментарий исходника

```
Function to show/hide socket hit points
```

<a id="sym-1072595"></a>

## SAnimationEditorViewportTabBody::IsShowingSockets

Source/Editor/Persona/Private/SAnimationEditorViewport.h, строка 411 · prototype

```
bool SAnimationEditorViewportTabBody::IsShowingSockets() const
```

[Разбор связанной реализации](symbols-1073.md#sym-1072377)

Комментарий исходника

```
Function to check whether socket hit points are displayed or not
```

<a id="sym-1072596"></a>

## SAnimationEditorViewportTabBody::OnShowAttributes

Source/Editor/Persona/Private/SAnimationEditorViewport.h, строка 414 · prototype

```
void SAnimationEditorViewportTabBody::OnShowAttributes()
```

[Разбор связанной реализации](symbols-1073.md#sym-1072378)

Комментарий исходника

```
Function to show/hide extracted transform attributes
```

<a id="sym-1072597"></a>

## SAnimationEditorViewportTabBody::IsShowingAttributes

Source/Editor/Persona/Private/SAnimationEditorViewport.h, строка 417 · prototype

```
bool SAnimationEditorViewportTabBody::IsShowingAttributes() const
```

[Разбор связанной реализации](symbols-1073.md#sym-1072380)

Комментарий исходника

```
Function to check whether extracted transform attributes are displayed or not
```

<a id="sym-1072598"></a>

## SAnimationEditorViewportTabBody::OnShowDisplayInfo

Source/Editor/Persona/Private/SAnimationEditorViewport.h, строка 420 · prototype

```
void SAnimationEditorViewportTabBody::OnShowDisplayInfo(int32 DisplayInfoMode)
```

[Разбор связанной реализации](symbols-1073.md#sym-1072355)

Комментарий исходника

```
Function to show/hide mesh info
```

<a id="sym-1072599"></a>

## SAnimationEditorViewportTabBody::IsShowingMeshInfo

Source/Editor/Persona/Private/SAnimationEditorViewport.h, строка 423 · prototype

```
bool SAnimationEditorViewportTabBody::IsShowingMeshInfo(int32 DisplayInfoMode) const
```

[Разбор связанной реализации](symbols-1073.md#sym-1072356)

Комментарий исходника

```
Function to check whether mesh info is displayed or not
```

<a id="sym-1072600"></a>

## SAnimationEditorViewportTabBody::OnToggleShowTimecode

Source/Editor/Persona/Private/SAnimationEditorViewport.h, строка 426 · prototype

```
void SAnimationEditorViewportTabBody::OnToggleShowTimecode()
```

[Разбор связанной реализации](symbols-1073.md#sym-1072395)

Комментарий исходника

```
Function to show/hide timecode display.
```

<a id="sym-1072601"></a>

## SAnimationEditorViewportTabBody::IsShowTimecode

Source/Editor/Persona/Private/SAnimationEditorViewport.h, строка 429 · prototype

```
bool SAnimationEditorViewportTabBody::IsShowTimecode() const
```

[Разбор связанной реализации](symbols-1073.md#sym-1072396)

Комментарий исходника

```
Function to check whether timecode is displayed or not
```

<a id="sym-1072602"></a>

## SAnimationEditorViewportTabBody::OnToggleAutoAlignFloor

Source/Editor/Persona/Private/SAnimationEditorViewport.h, строка 432 · prototype

```
void SAnimationEditorViewportTabBody::OnToggleAutoAlignFloor()
```

[Разбор связанной реализации](symbols-1073.md#sym-1072381)

Комментарий исходника

```
Toggles floor alignment in the preview scene
```

<a id="sym-1072603"></a>

## SAnimationEditorViewportTabBody::ShowBound

Source/Editor/Persona/Private/SAnimationEditorViewport.h, строка 435 · prototype

```
void SAnimationEditorViewportTabBody::ShowBound()
```

[Разбор связанной реализации](symbols-1073.md#sym-1072383)

Комментарий исходника

```
Called to toggle showing of the bounds of the current preview mesh
```

<a id="sym-1072604"></a>

## SAnimationEditorViewportTabBody::CanShowBound

Source/Editor/Persona/Private/SAnimationEditorViewport.h, строка 436 · prototype

```
bool SAnimationEditorViewportTabBody::CanShowBound() const
```

[Разбор связанной реализации](symbols-1073.md#sym-1072385)

<a id="sym-1072605"></a>

## SAnimationEditorViewportTabBody::IsShowBoundEnabled

Source/Editor/Persona/Private/SAnimationEditorViewport.h, строка 437 · prototype

```
bool SAnimationEditorViewportTabBody::IsShowBoundEnabled() const
```

[Разбор связанной реализации](symbols-1073.md#sym-1072386)

<a id="sym-1072606"></a>

## SAnimationEditorViewportTabBody::ToggleShowPreviewMesh

Source/Editor/Persona/Private/SAnimationEditorViewport.h, строка 440 · prototype

```
void SAnimationEditorViewportTabBody::ToggleShowPreviewMesh()
```

[Разбор связанной реализации](symbols-1073.md#sym-1072387)

Комментарий исходника

```
Called to toggle showing of the current preview mesh
```

<a id="sym-1072607"></a>

## SAnimationEditorViewportTabBody::CanShowPreviewMesh

Source/Editor/Persona/Private/SAnimationEditorViewport.h, строка 441 · prototype

```
bool SAnimationEditorViewportTabBody::CanShowPreviewMesh() const
```

[Разбор связанной реализации](symbols-1073.md#sym-1072389)

<a id="sym-1072608"></a>

## SAnimationEditorViewportTabBody::IsShowPreviewMeshEnabled

Source/Editor/Persona/Private/SAnimationEditorViewport.h, строка 442 · prototype

```
bool SAnimationEditorViewportTabBody::IsShowPreviewMeshEnabled() const
```

[Разбор связанной реализации](symbols-1073.md#sym-1072390)

<a id="sym-1072609"></a>

## SAnimationEditorViewportTabBody::ToggleShowNaniteFallback

Source/Editor/Persona/Private/SAnimationEditorViewport.h, строка 445 · prototype

```
void SAnimationEditorViewportTabBody::ToggleShowNaniteFallback()
```

[Разбор связанной реализации](symbols-1073.md#sym-1072391)

Комментарий исходника

```
Called to toggle showing the Nanite fallback of the current preview mesh
```

<a id="sym-1072610"></a>

## SAnimationEditorViewportTabBody::CanShowNaniteFallback

Source/Editor/Persona/Private/SAnimationEditorViewport.h, строка 446 · prototype

```
bool SAnimationEditorViewportTabBody::CanShowNaniteFallback() const
```

[Разбор связанной реализации](symbols-1073.md#sym-1072393)

<a id="sym-1072611"></a>

## SAnimationEditorViewportTabBody::IsShowNaniteFallbackEnabled

Source/Editor/Persona/Private/SAnimationEditorViewport.h, строка 447 · prototype

```
bool SAnimationEditorViewportTabBody::IsShowNaniteFallbackEnabled() const
```

[Разбор связанной реализации](symbols-1073.md#sym-1072394)

<a id="sym-1072612"></a>

## SAnimationEditorViewportTabBody::ForEachDebugMesh

Source/Editor/Persona/Private/SAnimationEditorViewport.h, строка 450 · function

```
void SAnimationEditorViewportTabBody::ForEachDebugMesh(TFunction<void (UDebugSkelMeshComponent *)> PerMeshFunction)
```

AST · строки 450–458

```
452 Объявляет — TArray<UDebugSkelMeshComponent*> PreviewMeshComponents;
453 Вызывает GetPreviewScene()->GetActor()->GetComponents(PreviewMeshComponents, true)
454 Перебор — for (UDebugSkelMeshComponent* PreviewMesh : PreviewMeshComponents)
456   Вызывает PerMeshFunction(PreviewMesh)
```

<a id="sym-1072613"></a>

## SAnimationEditorViewportTabBody::UseInGameBound

Source/Editor/Persona/Private/SAnimationEditorViewport.h, строка 461 · prototype

```
void SAnimationEditorViewportTabBody::UseInGameBound()
```

[Разбор связанной реализации](symbols-1073.md#sym-1072397)

Комментарий исходника

```
Called to toggle using in-game bound on current preview mesh
```

<a id="sym-1072614"></a>

## SAnimationEditorViewportTabBody::CanUseInGameBound

Source/Editor/Persona/Private/SAnimationEditorViewport.h, строка 462 · prototype

```
bool SAnimationEditorViewportTabBody::CanUseInGameBound() const
```

[Разбор связанной реализации](symbols-1073.md#sym-1072399)

<a id="sym-1072615"></a>

## SAnimationEditorViewportTabBody::IsUsingInGameBound

Source/Editor/Persona/Private/SAnimationEditorViewport.h, строка 463 · prototype

```
bool SAnimationEditorViewportTabBody::IsUsingInGameBound() const
```

[Разбор связанной реализации](symbols-1073.md#sym-1072400)

<a id="sym-1072616"></a>

## SAnimationEditorViewportTabBody::UseFixedBounds

Source/Editor/Persona/Private/SAnimationEditorViewport.h, строка 466 · prototype

```
void SAnimationEditorViewportTabBody::UseFixedBounds()
```

[Разбор связанной реализации](symbols-1073.md#sym-1072401)

Комментарий исходника

```
Called to toggle 'fixed bounds' option to preview
```

<a id="sym-1072617"></a>

## SAnimationEditorViewportTabBody::CanUseFixedBounds

Source/Editor/Persona/Private/SAnimationEditorViewport.h, строка 467 · prototype

```
bool SAnimationEditorViewportTabBody::CanUseFixedBounds() const
```

[Разбор связанной реализации](symbols-1073.md#sym-1072403)

<a id="sym-1072618"></a>

## SAnimationEditorViewportTabBody::IsUsingFixedBounds

Source/Editor/Persona/Private/SAnimationEditorViewport.h, строка 468 · prototype

```
bool SAnimationEditorViewportTabBody::IsUsingFixedBounds() const
```

[Разбор связанной реализации](symbols-1073.md#sym-1072404)

<a id="sym-1072619"></a>

## SAnimationEditorViewportTabBody::UsePreSkinnedBounds

Source/Editor/Persona/Private/SAnimationEditorViewport.h, строка 471 · prototype

```
void SAnimationEditorViewportTabBody::UsePreSkinnedBounds()
```

[Разбор связанной реализации](symbols-1073.md#sym-1072405)

Комментарий исходника

```
Called to toggle 'pre-skinned' option to preview
```

<a id="sym-1072620"></a>

## SAnimationEditorViewportTabBody::CanUsePreSkinnedBounds

Source/Editor/Persona/Private/SAnimationEditorViewport.h, строка 472 · prototype

```
bool SAnimationEditorViewportTabBody::CanUsePreSkinnedBounds() const
```

[Разбор связанной реализации](symbols-1073.md#sym-1072407)

<a id="sym-1072621"></a>

## SAnimationEditorViewportTabBody::IsUsingPreSkinnedBounds

Source/Editor/Persona/Private/SAnimationEditorViewport.h, строка 473 · prototype

```
bool SAnimationEditorViewportTabBody::IsUsingPreSkinnedBounds() const
```

[Разбор связанной реализации](symbols-1073.md#sym-1072408)

<a id="sym-1072622"></a>

## SAnimationEditorViewportTabBody::ComboBoxSelectionChanged

Source/Editor/Persona/Private/SAnimationEditorViewport.h, строка 476 · prototype

```
void SAnimationEditorViewportTabBody::ComboBoxSelectionChanged(TSharedPtr<FString> NewSelection,ESelectInfo::Type SelectInfo)
```

[Разбор связанной реализации](symbols-1073.md#sym-1072411)

Комментарий исходника

```
Called by UV channel combo box on selection change
```

<a id="sym-1072623"></a>

## SAnimationEditorViewportTabBody::PopulateNumUVChannels

Source/Editor/Persona/Private/SAnimationEditorViewport.h, строка 479 · prototype

```
void SAnimationEditorViewportTabBody::PopulateNumUVChannels()
```

[Разбор связанной реализации](symbols-1073.md#sym-1072412)

Комментарий исходника

```
Populates choices for UV Channel combo box for each lod based on current preview asset
```

<a id="sym-1072624"></a>

## SAnimationEditorViewportTabBody::PopulateUVChoices

Source/Editor/Persona/Private/SAnimationEditorViewport.h, строка 482 · prototype

```
void SAnimationEditorViewportTabBody::PopulateUVChoices()
```

[Разбор связанной реализации](symbols-1073.md#sym-1072413)

Комментарий исходника

```
Populates choices for UV Channel combo box
```

<a id="sym-1072625"></a>

## SAnimationEditorViewportTabBody::AnimChanged

Source/Editor/Persona/Private/SAnimationEditorViewport.h, строка 484 · prototype

```
void SAnimationEditorViewportTabBody::AnimChanged(UAnimationAsset * AnimAsset)
```

[Разбор связанной реализации](symbols-1073.md#sym-1072410)

<a id="sym-1072626"></a>

## SAnimationEditorViewportTabBody::OpenPreviewSceneSettings

Source/Editor/Persona/Private/SAnimationEditorViewport.h, строка 487 · prototype

```
void SAnimationEditorViewportTabBody::OpenPreviewSceneSettings()
```

[Разбор связанной реализации](symbols-1073.md#sym-1072433)

Комментарий исходника

```
Open the preview scene settings
```

<a id="sym-1072627"></a>

## SAnimationEditorViewportTabBody::SaveCameraAsDefault

Source/Editor/Persona/Private/SAnimationEditorViewport.h, строка 489 · prototype

```
void SAnimationEditorViewportTabBody::SaveCameraAsDefault()
```

[Разбор связанной реализации](symbols-1073.md#sym-1072447)

<a id="sym-1072628"></a>

## SAnimationEditorViewportTabBody::ClearDefaultCamera

Source/Editor/Persona/Private/SAnimationEditorViewport.h, строка 490 · prototype

```
void SAnimationEditorViewportTabBody::ClearDefaultCamera()
```

[Разбор связанной реализации](symbols-1073.md#sym-1072448)

<a id="sym-1072629"></a>

## SAnimationEditorViewportTabBody::JumpToDefaultCamera

Source/Editor/Persona/Private/SAnimationEditorViewport.h, строка 491 · prototype

```
void SAnimationEditorViewportTabBody::JumpToDefaultCamera()
```

[Разбор связанной реализации](symbols-1073.md#sym-1072449)

<a id="sym-1072630"></a>

## SAnimationEditorViewportTabBody::HasDefaultCameraSet

Source/Editor/Persona/Private/SAnimationEditorViewport.h, строка 492 · prototype

```
bool SAnimationEditorViewportTabBody::HasDefaultCameraSet() const
```

[Разбор связанной реализации](symbols-1073.md#sym-1072451)

<a id="sym-1072631"></a>

## SAnimationEditorViewportTabBody::CanSaveCameraAsDefault

Source/Editor/Persona/Private/SAnimationEditorViewport.h, строка 493 · prototype

```
bool SAnimationEditorViewportTabBody::CanSaveCameraAsDefault() const
```

[Разбор связанной реализации](symbols-1073.md#sym-1072450)

<a id="sym-1072632"></a>

## SAnimationEditorViewportTabBody::HandleFocusCamera

Source/Editor/Persona/Private/SAnimationEditorViewport.h, строка 496 · prototype

```
void SAnimationEditorViewportTabBody::HandleFocusCamera()
```

[Разбор связанной реализации](symbols-1073.md#sym-1072495)

Комментарий исходника

```
Focus the viewport on the preview mesh
```

<a id="sym-1072633"></a>

## SAnimationEditorViewportTabBody::CreatePinnedCommands

Source/Editor/Persona/Private/SAnimationEditorViewport.h, строка 498 · prototype

```
void SAnimationEditorViewportTabBody::CreatePinnedCommands()
```

[Разбор связанной реализации](symbols-1073.md#sym-1072431)

<a id="sym-1072634"></a>

## SAnimationEditorViewportTabBody::CanChangeCameraMode

Source/Editor/Persona/Private/SAnimationEditorViewport.h, строка 502 · prototype

```
bool SAnimationEditorViewportTabBody::CanChangeCameraMode() const
```

[Разбор связанной реализации](symbols-1073.md#sym-1072452)

Комментарий исходника

```
Called to determine whether the camera mode menu options should be enabled
```

<a id="sym-1072635"></a>

## SAnimationEditorViewportTabBody::OnToggleMuteAudio

Source/Editor/Persona/Private/SAnimationEditorViewport.h, строка 506 · prototype

```
void SAnimationEditorViewportTabBody::OnToggleMuteAudio()
```

[Разбор связанной реализации](symbols-1073.md#sym-1072453)

Комментарий исходника

```
Function to mute/unmute viewport audio
```

<a id="sym-1072636"></a>

## SAnimationEditorViewportTabBody::IsAudioMuted

Source/Editor/Persona/Private/SAnimationEditorViewport.h, строка 509 · prototype

```
bool SAnimationEditorViewportTabBody::IsAudioMuted() const
```

[Разбор связанной реализации](symbols-1073.md#sym-1072454)

Комментарий исходника

```
Whether audio from the viewport is muted
```

<a id="sym-1072637"></a>

## SAnimationEditorViewportTabBody::OnToggleUseAudioAttenuation

Source/Editor/Persona/Private/SAnimationEditorViewport.h, строка 512 · prototype

```
void SAnimationEditorViewportTabBody::OnToggleUseAudioAttenuation()
```

[Разбор связанной реализации](symbols-1073.md#sym-1072455)

Комментарий исходника

```
Function to enable/disable viewport audio attenuation
```

<a id="sym-1072638"></a>

## SAnimationEditorViewportTabBody::IsAudioAttenuationEnabled

Source/Editor/Persona/Private/SAnimationEditorViewport.h, строка 515 · prototype

```
bool SAnimationEditorViewportTabBody::IsAudioAttenuationEnabled() const
```

[Разбор связанной реализации](symbols-1073.md#sym-1072456)

Комментарий исходника

```
Whether audio from the viewport is attenuated
```

<a id="sym-1072639"></a>

## SAnimationEditorViewportTabBody::SetProcessRootMotionMode

Source/Editor/Persona/Private/SAnimationEditorViewport.h, строка 518 · prototype

```
void SAnimationEditorViewportTabBody::SetProcessRootMotionMode(EProcessRootMotionMode Mode)
```

[Разбор связанной реализации](symbols-1073.md#sym-1072457)

Комментарий исходника

```
Sets process root motion mode on the debug mesh
```

<a id="sym-1072640"></a>

## SAnimationEditorViewportTabBody::IsProcessRootMotionModeSet

Source/Editor/Persona/Private/SAnimationEditorViewport.h, строка 521 · prototype

```
bool SAnimationEditorViewportTabBody::IsProcessRootMotionModeSet(EProcessRootMotionMode Mode) const
```

[Разбор связанной реализации](symbols-1073.md#sym-1072458)

Комментарий исходника

```
Checks whether the supplied mode is set on the debug mesh
```

<a id="sym-1072641"></a>

## SAnimationEditorViewportTabBody::CanUseProcessRootMotionMode

Source/Editor/Persona/Private/SAnimationEditorViewport.h, строка 524 · prototype

```
bool SAnimationEditorViewportTabBody::CanUseProcessRootMotionMode(EProcessRootMotionMode Mode) const
```

[Разбор связанной реализации](symbols-1073.md#sym-1072459)

Комментарий исходника

```
Whether the supplied mode can be used
```

<a id="sym-1072642"></a>

## SAnimationEditorViewportTabBody::SetVisualizeRootMotionMode

Source/Editor/Persona/Private/SAnimationEditorViewport.h, строка 526 · prototype

```
void SAnimationEditorViewportTabBody::SetVisualizeRootMotionMode(EVisualizeRootMotionMode Mode)
```

[Разбор связанной реализации](symbols-1073.md#sym-1072460)

<a id="sym-1072643"></a>

## SAnimationEditorViewportTabBody::IsVisualizeRootMotionModeSet

Source/Editor/Persona/Private/SAnimationEditorViewport.h, строка 527 · prototype

```
bool SAnimationEditorViewportTabBody::IsVisualizeRootMotionModeSet(EVisualizeRootMotionMode Mode) const
```

[Разбор связанной реализации](symbols-1073.md#sym-1072461)

<a id="sym-1072644"></a>

## SAnimationEditorViewportTabBody::CanVisualizeRootMotion

Source/Editor/Persona/Private/SAnimationEditorViewport.h, строка 528 · prototype

```
bool SAnimationEditorViewportTabBody::CanVisualizeRootMotion() const
```

[Разбор связанной реализации](symbols-1073.md#sym-1072462)

<a id="sym-1072645"></a>

## SAnimationEditorViewportTabBody::ToggleNotificationVisualizations

Source/Editor/Persona/Private/SAnimationEditorViewport.h, строка 530 · prototype

```
void SAnimationEditorViewportTabBody::ToggleNotificationVisualizations()
```

[Разбор связанной реализации](symbols-1073.md#sym-1072463)

<a id="sym-1072646"></a>

## SAnimationEditorViewportTabBody::IsNotificationVisualizationsEnabled

Source/Editor/Persona/Private/SAnimationEditorViewport.h, строка 531 · prototype

```
bool SAnimationEditorViewportTabBody::IsNotificationVisualizationsEnabled() const
```

[Разбор связанной реализации](symbols-1073.md#sym-1072464)

<a id="sym-1072647"></a>

## SAnimationEditorViewportTabBody::ToggleAssetUserDataVisualizations

Source/Editor/Persona/Private/SAnimationEditorViewport.h, строка 533 · prototype

```
void SAnimationEditorViewportTabBody::ToggleAssetUserDataVisualizations()
```

[Разбор связанной реализации](symbols-1073.md#sym-1072465)

<a id="sym-1072648"></a>

## SAnimationEditorViewportTabBody::IsAssetUserDataVisualizationsEnabled

Source/Editor/Persona/Private/SAnimationEditorViewport.h, строка 534 · prototype

```
bool SAnimationEditorViewportTabBody::IsAssetUserDataVisualizationsEnabled() const
```

[Разбор связанной реализации](symbols-1073.md#sym-1072466)

<a id="sym-1072649"></a>

## SAnimationEditorViewportTabBody::OnSetTurnTableSpeed

Source/Editor/Persona/Private/SAnimationEditorViewport.h, строка 544 · prototype

```
void SAnimationEditorViewportTabBody::OnSetTurnTableSpeed(int32 SpeedIndex)
```

[Разбор связанной реализации](symbols-1073.md#sym-1072321)

<a id="sym-1072650"></a>

## SAnimationEditorViewportTabBody::OnSetTurnTableMode

Source/Editor/Persona/Private/SAnimationEditorViewport.h, строка 545 · prototype

```
void SAnimationEditorViewportTabBody::OnSetTurnTableMode(int32 ModeIndex)
```

[Разбор связанной реализации](symbols-1073.md#sym-1072323)

<a id="sym-1072651"></a>

## SAnimationEditorViewportTabBody::IsTurnTableModeSelected

Source/Editor/Persona/Private/SAnimationEditorViewport.h, строка 546 · prototype

```
bool SAnimationEditorViewportTabBody::IsTurnTableModeSelected(int32 ModeIndex) const
```

[Разбор связанной реализации](symbols-1073.md#sym-1072324)

<a id="sym-1072652"></a>

## SAnimationEditorViewportTabBody::SetCameraFollowMode

Source/Editor/Persona/Private/SAnimationEditorViewport.h, строка 552 · prototype

```
void SAnimationEditorViewportTabBody::SetCameraFollowMode(EAnimationViewportCameraFollowMode InCameraFollowMode,FName InBoneName)
```

[Разбор связанной реализации](symbols-1073.md#sym-1072434)

Комментарий исходника

```
Setup the camera follow mode
```

<a id="sym-1072653"></a>

## SAnimationEditorViewportTabBody::IsCameraFollowEnabled

Source/Editor/Persona/Private/SAnimationEditorViewport.h, строка 553 · prototype

```
bool SAnimationEditorViewportTabBody::IsCameraFollowEnabled(EAnimationViewportCameraFollowMode InCameraFollowMode) const
```

[Разбор связанной реализации](symbols-1073.md#sym-1072435)

<a id="sym-1072654"></a>

## SAnimationEditorViewportTabBody::GetCameraFollowBoneName

Source/Editor/Persona/Private/SAnimationEditorViewport.h, строка 554 · prototype

```
FName SAnimationEditorViewportTabBody::GetCameraFollowBoneName() const
```

[Разбор связанной реализации](symbols-1073.md#sym-1072446)

<a id="sym-1072655"></a>

## SAnimationEditorViewportTabBody::ToggleRotateCameraToFollowBone

Source/Editor/Persona/Private/SAnimationEditorViewport.h, строка 555 · prototype

```
void SAnimationEditorViewportTabBody::ToggleRotateCameraToFollowBone()
```

[Разбор связанной реализации](symbols-1073.md#sym-1072436)

<a id="sym-1072656"></a>

## SAnimationEditorViewportTabBody::GetBoneAsCameraAxis

Source/Editor/Persona/Private/SAnimationEditorViewport.h, строка 558 · prototype

```
EAxis::Type SAnimationEditorViewportTabBody::GetBoneAsCameraAxis(FAnimationViewportClient::EDirection Direction) const
```

[Разбор связанной реализации](symbols-1073.md#sym-1072437)

Комментарий исходника

```
Gets the axis for a direction when using the Bone As Camera follow mode
```

<a id="sym-1072657"></a>

## SAnimationEditorViewportTabBody::SetBoneAsCameraAxis

Source/Editor/Persona/Private/SAnimationEditorViewport.h, строка 561 · prototype

```
void SAnimationEditorViewportTabBody::SetBoneAsCameraAxis(FAnimationViewportClient::EDirection Direction,EAxis::Type Axis)
```

[Разбор связанной реализации](symbols-1073.md#sym-1072440)

Комментарий исходника

```
Sets the axis for a direction when using the Bone As Camera follow mode
```

<a id="sym-1072658"></a>

## SAnimationEditorViewportTabBody::GetBoneAsCameraPositionOffset

Source/Editor/Persona/Private/SAnimationEditorViewport.h, строка 564 · prototype

```
UE::Math::TVector<double> SAnimationEditorViewportTabBody::GetBoneAsCameraPositionOffset() const
```

[Разбор связанной реализации](symbols-1073.md#sym-1072438)

Комментарий исходника

```
Gets the position offset from the bone origin in world coordiantes for the Bone As Camera follow mode
```

<a id="sym-1072659"></a>

## SAnimationEditorViewportTabBody::GetBoneAsCameraRotationOffset

Source/Editor/Persona/Private/SAnimationEditorViewport.h, строка 567 · prototype

```
FRotator SAnimationEditorViewportTabBody::GetBoneAsCameraRotationOffset() const
```

[Разбор связанной реализации](symbols-1073.md#sym-1072439)

Комментарий исходника

```
Gets the rotation offset from the bone in world coordiantes for the Bone As Camera follow mode
```

<a id="sym-1072660"></a>

## SAnimationEditorViewportTabBody::SetBoneAsCameraPositionOffset

Source/Editor/Persona/Private/SAnimationEditorViewport.h, строка 571 · prototype

```
void SAnimationEditorViewportTabBody::SetBoneAsCameraPositionOffset(UE::Math::TVector<double> Offset)
```

[Разбор связанной реализации](symbols-1073.md#sym-1072441)

Комментарий исходника

```
Sets the position offset from the bone origin in world coordiantes for the Bone As Camera follow mode
```

<a id="sym-1072661"></a>

## SAnimationEditorViewportTabBody::SetBoneAsCameraRotationOffset

Source/Editor/Persona/Private/SAnimationEditorViewport.h, строка 574 · prototype

```
void SAnimationEditorViewportTabBody::SetBoneAsCameraRotationOffset(const FRotator & Offset)
```

[Разбор связанной реализации](symbols-1073.md#sym-1072442)

Комментарий исходника

```
Sets the rotation offset from the bone in world coordiantes for the Bone As Camera follow mode
```

<a id="sym-1072662"></a>

## SAnimationEditorViewportTabBody::GetShouldRotateCameraToFollowBone

Source/Editor/Persona/Private/SAnimationEditorViewport.h, строка 576 · prototype

```
bool SAnimationEditorViewportTabBody::GetShouldRotateCameraToFollowBone() const
```

[Разбор связанной реализации](symbols-1073.md#sym-1072443)

<a id="sym-1072663"></a>

## SAnimationEditorViewportTabBody::TogglePauseAnimationOnCameraMove

Source/Editor/Persona/Private/SAnimationEditorViewport.h, строка 577 · prototype

```
void SAnimationEditorViewportTabBody::TogglePauseAnimationOnCameraMove()
```

[Разбор связанной реализации](symbols-1073.md#sym-1072444)

<a id="sym-1072664"></a>

## SAnimationEditorViewportTabBody::GetShouldPauseAnimationOnCameraMove

Source/Editor/Persona/Private/SAnimationEditorViewport.h, строка 578 · prototype

```
bool SAnimationEditorViewportTabBody::GetShouldPauseAnimationOnCameraMove() const
```

[Разбор связанной реализации](symbols-1073.md#sym-1072445)

<a id="sym-1072665"></a>

## SAnimationEditorViewportTabBody::IsTurnTableSpeedSelected

Source/Editor/Persona/Private/SAnimationEditorViewport.h, строка 579 · prototype

```
bool SAnimationEditorViewportTabBody::IsTurnTableSpeedSelected(int32 SpeedIndex) const
```

[Разбор связанной реализации](symbols-1073.md#sym-1072322)

<a id="sym-1072666"></a>

## SAnimationEditorViewportTabBody::OnEnableClothSimulation

Source/Editor/Persona/Private/SAnimationEditorViewport.h, строка 586 · prototype

```
void SAnimationEditorViewportTabBody::OnEnableClothSimulation()
```

[Разбор связанной реализации](symbols-1073.md#sym-1072468)

Комментарий исходника

```
Enable cloth simulation
```

<a id="sym-1072667"></a>

## SAnimationEditorViewportTabBody::IsClothSimulationEnabled

Source/Editor/Persona/Private/SAnimationEditorViewport.h, строка 587 · prototype

```
bool SAnimationEditorViewportTabBody::IsClothSimulationEnabled() const
```

[Разбор связанной реализации](symbols-1073.md#sym-1072467)

<a id="sym-1072668"></a>

## SAnimationEditorViewportTabBody::OnResetClothSimulation

Source/Editor/Persona/Private/SAnimationEditorViewport.h, строка 590 · prototype

```
void SAnimationEditorViewportTabBody::OnResetClothSimulation()
```

[Разбор связанной реализации](symbols-1073.md#sym-1072469)

Комментарий исходника

```
Reset clothing simulation
```

<a id="sym-1072669"></a>

## SAnimationEditorViewportTabBody::OnPauseClothingSimWithAnim

Source/Editor/Persona/Private/SAnimationEditorViewport.h, строка 592 · prototype

```
void SAnimationEditorViewportTabBody::OnPauseClothingSimWithAnim()
```

[Разбор связанной реализации](symbols-1073.md#sym-1072471)

<a id="sym-1072670"></a>

## SAnimationEditorViewportTabBody::IsPausingClothingSimWithAnim

Source/Editor/Persona/Private/SAnimationEditorViewport.h, строка 593 · prototype

```
bool SAnimationEditorViewportTabBody::IsPausingClothingSimWithAnim()
```

[Разбор связанной реализации](symbols-1073.md#sym-1072472)

<a id="sym-1072671"></a>

## SAnimationEditorViewportTabBody::OnSetSectionsDisplayMode

Source/Editor/Persona/Private/SAnimationEditorViewport.h, строка 596 · prototype

```
void SAnimationEditorViewportTabBody::OnSetSectionsDisplayMode(ESectionDisplayMode DisplayMode)
```

[Разбор связанной реализации](symbols-1073.md#sym-1072477)

Комментарий исходника

```
Show all sections which means the original state
```

<a id="sym-1072672"></a>

## SAnimationEditorViewportTabBody::IsSectionsDisplayMode

Source/Editor/Persona/Private/SAnimationEditorViewport.h, строка 597 · prototype

```
bool SAnimationEditorViewportTabBody::IsSectionsDisplayMode(ESectionDisplayMode DisplayMode) const
```

[Разбор связанной реализации](symbols-1073.md#sym-1072478)

<a id="sym-1072673"></a>

## SAnimationEditorViewportTabBody::GetViewMinInput

Source/Editor/Persona/Private/SAnimationEditorViewport.h, строка 680 · prototype

```
float SAnimationEditorViewportTabBody::GetViewMinInput() const
```

[Разбор связанной реализации](symbols-1073.md#sym-1072415)

Комментарий исходника

```
Get Min/Max Input of value *
```

<a id="sym-1072674"></a>

## SAnimationEditorViewportTabBody::GetViewMaxInput

Source/Editor/Persona/Private/SAnimationEditorViewport.h, строка 681 · prototype

```
float SAnimationEditorViewportTabBody::GetViewMaxInput() const
```

[Разбор связанной реализации](symbols-1073.md#sym-1072416)

<a id="sym-1072675"></a>

## SAnimationEditorViewportTabBody::UpdateShowFlagForMeshEdges

Source/Editor/Persona/Private/SAnimationEditorViewport.h, строка 684 · prototype

```
void SAnimationEditorViewportTabBody::UpdateShowFlagForMeshEdges()
```

[Разбор связанной реализации](symbols-1073.md#sym-1072417)

Комментарий исходника

```
Sets The EngineShowFlags.MeshEdges flag on the viewport based on current state
```

<a id="sym-1072676"></a>

## SAnimationEditorViewportTabBody::UpdateScrubPanel

Source/Editor/Persona/Private/SAnimationEditorViewport.h, строка 687 · prototype

```
void SAnimationEditorViewportTabBody::UpdateScrubPanel(UAnimationAsset * AnimAsset)
```

[Разбор связанной реализации](symbols-1073.md#sym-1072414)

Комментарий исходника

```
Update scrub panel to reflect viewed animation asset
```

<a id="sym-1072677"></a>

## SAnimationEditorViewportTabBody::AddRecordingNotification

Source/Editor/Persona/Private/SAnimationEditorViewport.h, строка 690 · prototype

```
void SAnimationEditorViewportTabBody::AddRecordingNotification()
```

[Разбор связанной реализации](symbols-1073.md#sym-1072479)

Комментарий исходника

```
Adds a persistent notification to display recording state when recording
```

<a id="sym-1072678"></a>

## SAnimationEditorViewportTabBody::AddPostProcessNotification

Source/Editor/Persona/Private/SAnimationEditorViewport.h, строка 693 · prototype

```
void SAnimationEditorViewportTabBody::AddPostProcessNotification()
```

[Разбор связанной реализации](symbols-1073.md#sym-1072483)

Комментарий исходника

```
Adds a persistent notification to display post process graph state
```

<a id="sym-1072679"></a>

## SAnimationEditorViewportTabBody::AddMinLODNotification

Source/Editor/Persona/Private/SAnimationEditorViewport.h, строка 696 · prototype

```
void SAnimationEditorViewportTabBody::AddMinLODNotification()
```

[Разбор связанной реализации](symbols-1073.md#sym-1072493)

Комментарий исходника

```
Add a notification to tell the user a min LOD is being applied
```

<a id="sym-1072680"></a>

## SAnimationScrubPanel::Construct

Source/Editor/Persona/Private/SAnimationScrubPanel.cpp, строка 21 · function

```
void SAnimationScrubPanel::Construct(const SAnimationScrubPanel::FArguments & InArgs,const TSharedRef<IPersonaPreviewScene> & InPreviewScene)
```

AST · строки 21–106

```
23 Записывает в bSliderBeingDragged значение false
24 Записывает в LockedSequence значение InArgs._LockedSequence
25 Записывает в OnSetInputViewRange значение InArgs._OnSetInputViewRange
26 Записывает в TimelineDelegates значение InArgs._TimelineDelegates
27 Записывает в ViewInputMinAttribute значение InArgs._ViewInputMin
28 Записывает в ViewInputMaxAttribute значение InArgs._ViewInputMax
30 Записывает в PreviewScenePtr значение InPreviewScene
32 Объявляет — TSharedPtr<SHorizontalBox> HorizontalBox;
34 Операция — this->ChildSlot [ SAssignNew(HorizontalBox, SHorizontalBox) .AddMetaData<FTagMetaData>(TEXT("AnimScrub.Scrub")) +SHorizontalBox::Slot() .HAlign(HAlign_Fill) .VAlign(VAlign_Center) .FillWidth(1) .Padding(0.0f) [ SAssignNew(ScrubControlPanel, SScrubControlPanel) .IsEnabled(true)//this, &SAnimationScrubPanel::DoesSyncViewport) .Value(this, &SAnimationScrubPanel::GetScrubValue) .NumOfKeys(this, &SAnimationScrubPanel::GetNumberOfKeys) .SequenceLength(this, &SAnimationScrubPanel::GetSequenceLength) .DisplayDrag(this, &SAnimationScrubPanel::GetDisplayDrag) .OnValueChanged(this, &SAnimationScrubPanel::OnValueChanged, true) .OnBeginSliderMovement(this, &SAnimationScrubPanel::OnBeginSliderMovement) .OnEndSliderMovement(this, &SAnimationScrubPanel::OnEndSliderMovement) .OnClickedForwardPlay(this, &SAnimationScrubPanel::OnClick_Forward) .OnClickedForwardStep(this, &SAnimationScrubPanel::OnClick_Forward_Step) .OnClickedForwardEnd(this, &SAnimationScrubPanel::OnClick_Forward_End) .OnClickedBackwardPlay(this, &SAnimationScrubPanel::OnClick_Backward) .OnClickedBackwardStep(this, &SAnimationScrubPanel::OnClick_Backward_Step) .OnClickedBackwardEnd(this, &SAnimationScrubPanel::OnClick_Backward_End) .OnClickedToggleLoop(this, &SAnimationScrubPanel::OnClick_ToggleLoop) .OnClickedRecord(this, &SAnimationScrubPanel::OnClick_Record) .OnGetRecordVisibility(this, &SAnimationScrubPanel::OnGetRecordVisibility) .OnGetLooping(this, &SAnimationScrubPanel::IsLoopStatusOn) .OnGetPlaybackMode(this, &SAnimationScrubPanel::GetPlaybackMode) .OnGetRecording(this, &SAnimationScrubPanel::IsRecording) .ViewInputMin(this, &SAnimationScrubPanel::GetViewInputMin) .ViewInputMax(this, &SAnimationScrubPanel::GetViewInputMax) .bDisplayAnimScrubBarEditing(InArgs._bDisplayAnimScrubBarEditing) .OnSetInputViewRange(InArgs._OnSetInputViewRange) .OnCropAnimSequence( this, &SAnimationScrubPanel::OnCropAnimSequence ) .OnAddAnimSequence( this, &SAnimationScrubPanel::OnInsertAnimSequence ) .OnAppendAnimSequence(this, &SAnimationScrubPanel::OnAppendAnimSequence ) .OnReZeroAnimSequence( this, &SAnimationScrubPanel::OnReZeroAnimSequence ) .bAllowZoom(InArgs._bAllowZoom) .IsRealtimeStreamingMode(this, &SAnimationScrubPanel::IsRealtimeStreamingMode) ] ]
79 Объявляет — const FName MenuName = "AnimationEditor.Scrub.PlaybackMenu";
80 Если (!UToolMenus::Get()->IsMenuRegistered(MenuName))
82   Объявляет — UToolMenu* Menu = UToolMenus::Get()->RegisterMenu(MenuName);
83   Записывает в Menu->MenuType значение EMultiBoxType::SlimHorizontalToolBar
85   Объявляет — FToolMenuSection& UnnamedSection = Menu->AddSection(NAME_None);
86   Вызывает UnnamedSection.AddEntry(UE::AnimationEditor::CreatePlaybackSubmenu())
89 Объявляет — FToolMenuContext MenuContext;
91 Вызывает MenuContext.AppendCommandList(InPreviewScene->GetCommandList())
92 Объявляет — UAnimViewportContext* const ContextObject = NewObject<UAnimViewportContext>();
93 Записывает в ContextObject->PersonaPreviewScene значение InPreviewScene
94 Вызывает MenuContext.AddObject(ContextObject)
98 Операция — HorizontalBox->AddSlot() .HAlign(HAlign_Right) .AutoWidth() [ UToolMenus::Get()->GenerateWidget(MenuName, MenuContext) ]
```

<a id="sym-1072681"></a>

## SAnimationScrubPanel::OnClick_Forward_Step

Source/Editor/Persona/Private/SAnimationScrubPanel.cpp, строка 108 · function

```
FReply SAnimationScrubPanel::OnClick_Forward_Step()
```

AST · строки 108–145

```
110 Вызывает SetPlaybackMode(EPlaybackMode::Stopped)
112 Если (TimelineDelegates.StepForwardDelegate.IsBound())
114   Если (TimelineDelegates.StepForwardDelegate.Execute())
116     Возвращает FReply::Handled()
120 Объявляет — UDebugSkelMeshComponent* SMC = GetPreviewScene()->GetPreviewMeshComponent();
122 Если (UAnimSingleNodeInstance* PreviewInstance = GetPreviewInstance())
124   Объявляет — bool bShouldStepCloth = FMath::Abs(PreviewInstance->GetLength() - PreviewInstance->GetCurrentTime()) > SMALL_NUMBER;
126   Вызывает PreviewInstance->StepForward()
128   Если (SMC && bShouldStepCloth)
130     Записывает в SMC->bPerformSingleClothingTick значение true
133 Иначе
133   Если (SMC)
136     Объявляет — const float FixedFrameRate = 30.0f;
139     Записывает в SMC->GlobalAnimRateScale значение 1.0f
140     Вызывает GetPreviewScene()->Tick(1.0f / FixedFrameRate)
141     Записывает в SMC->GlobalAnimRateScale значение 0.0f
144 Возвращает FReply::Handled()
```

<a id="sym-1072682"></a>

## SAnimationScrubPanel::OnClick_Forward_End

Source/Editor/Persona/Private/SAnimationScrubPanel.cpp, строка 147 · function

```
FReply SAnimationScrubPanel::OnClick_Forward_End()
```

AST · строки 147–152

```
149 Вызывает SetPlaybackMode(EPlaybackMode::Stopped)
150 Вызывает OnValueChanged(GetViewInputMax(), false)
151 Возвращает FReply::Handled()
```

<a id="sym-1072683"></a>

## SAnimationScrubPanel::OnClick_Backward_Step

Source/Editor/Persona/Private/SAnimationScrubPanel.cpp, строка 154 · function

```
FReply SAnimationScrubPanel::OnClick_Backward_Step()
```

AST · строки 154–180

```
156 Вызывает SetPlaybackMode(EPlaybackMode::Stopped)
158 Если (TimelineDelegates.StepBackwardDelegate.IsBound())
160   Если (TimelineDelegates.StepBackwardDelegate.Execute())
162     Возвращает FReply::Handled()
166 Объявляет — UAnimSingleNodeInstance* PreviewInstance = GetPreviewInstance();
167 Объявляет — UDebugSkelMeshComponent* SMC = GetPreviewScene()->GetPreviewMeshComponent();
168 Если (PreviewInstance)
170   Объявляет — bool bShouldStepCloth = PreviewInstance->GetCurrentTime() > SMALL_NUMBER;
172   Вызывает PreviewInstance->StepBackward()
174   Если (SMC && bShouldStepCloth)
176     Записывает в SMC->bPerformSingleClothingTick значение true
179 Возвращает FReply::Handled()
```

<a id="sym-1072684"></a>

## SAnimationScrubPanel::OnClick_Backward_End

Source/Editor/Persona/Private/SAnimationScrubPanel.cpp, строка 182 · function

```
FReply SAnimationScrubPanel::OnClick_Backward_End()
```

AST · строки 182–187

```
184 Вызывает SetPlaybackMode(EPlaybackMode::Stopped)
185 Вызывает OnValueChanged(GetViewInputMin(), false)
186 Возвращает FReply::Handled()
```

<a id="sym-1072685"></a>

## SAnimationScrubPanel::OnClick_Forward

Source/Editor/Persona/Private/SAnimationScrubPanel.cpp, строка 189 · function

```
FReply SAnimationScrubPanel::OnClick_Forward()
```

AST · строки 189–224

```
191 Объявляет — UAnimSingleNodeInstance* PreviewInstance = GetPreviewInstance();
192 Объявляет — UDebugSkelMeshComponent* SMC = GetPreviewScene()->GetPreviewMeshComponent();
194 Объявляет — const EPlaybackMode::Type PlaybackMode = GetPlaybackMode();
195 Если (PlaybackMode == EPlaybackMode::PlayingForward)
197   Вызывает SetPlaybackMode(EPlaybackMode::Stopped)
199   Если (SMC && SMC->bPauseClothingSimulationWithAnim)
201     Вызывает SMC->SuspendClothingSimulation()
204 Иначе
206   Если ( GetScrubValue() >= GetSequenceLength() )
208     Вызывает OnValueChanged(0.0f, false)
210   Вызывает SetPlaybackMode(EPlaybackMode::PlayingForward)
212   Если (SMC && SMC->bPauseClothingSimulationWithAnim)
214     Вызывает SMC->ResumeClothingSimulation()
218 Если (SMC && !PreviewInstance)
220   Записывает в SMC->GlobalAnimRateScale значение (SMC->GlobalAnimRateScale > 0.0f) ? 0.0f : 1.0f
223 Возвращает FReply::Handled()
```

<a id="sym-1072686"></a>

## SAnimationScrubPanel::OnClick_Backward

Source/Editor/Persona/Private/SAnimationScrubPanel.cpp, строка 226 · function

```
FReply SAnimationScrubPanel::OnClick_Backward()
```

AST · строки 226–242

```
228 Объявляет — const EPlaybackMode::Type PlaybackMode = GetPlaybackMode();
229 Если (PlaybackMode == EPlaybackMode::PlayingForward)
231   Вызывает SetPlaybackMode(EPlaybackMode::Stopped)
233 Иначе
235   Если ( GetScrubValue() >= GetSequenceLength() )
237     Вызывает OnValueChanged(0.0f, false)
239   Вызывает SetPlaybackMode(EPlaybackMode::PlayingReverse)
241 Возвращает FReply::Handled()
```

<a id="sym-1072687"></a>

## SAnimationScrubPanel::OnClick_ToggleLoop

Source/Editor/Persona/Private/SAnimationScrubPanel.cpp, строка 244 · function

```
FReply SAnimationScrubPanel::OnClick_ToggleLoop()
```

AST · строки 244–265

```
246 Если (TimelineDelegates.GetIsLoopingDelegate.IsBound() && TimelineDelegates.SetIsLoopingDelegate.IsBound())
248   Объявляет — const TOptional<bool> PreviousState = TimelineDelegates.GetIsLoopingDelegate.Execute();
249   Если (PreviousState.IsSet())
251     Если (TimelineDelegates.SetIsLoopingDelegate.Execute(!PreviousState.GetValue()))
253       Возвращает FReply::Handled()
258 Объявляет — UAnimSingleNodeInstance* PreviewInstance = GetPreviewInstance();
259 Если (PreviewInstance)
261   Объявляет — bool bIsLooping = PreviewInstance->IsLooping();
262   Вызывает PreviewInstance->SetLooping(!bIsLooping)
264 Возвращает FReply::Handled()
```

<a id="sym-1072688"></a>

## SAnimationScrubPanel::OnClick_Record

Source/Editor/Persona/Private/SAnimationScrubPanel.cpp, строка 267 · function

```
FReply SAnimationScrubPanel::OnClick_Record()
```

AST · строки 267–272

```
269 Вызывает StaticCastSharedRef<FAnimationEditorPreviewScene>(GetPreviewScene())->RecordAnimation()
271 Возвращает FReply::Handled()
```

<a id="sym-1072689"></a>

## SAnimationScrubPanel::OnGetRecordVisibility

Source/Editor/Persona/Private/SAnimationScrubPanel.cpp, строка 274 · function

```
EVisibility SAnimationScrubPanel::OnGetRecordVisibility() const
```

AST · строки 274–285

```
276 Если (TimelineDelegates.GetRecordingVisibilityDelegate.IsBound())
278   Объявляет — const TOptional<EVisibility> Visibility = TimelineDelegates.GetRecordingVisibilityDelegate.Execute();
279   Если (Visibility.IsSet())
281     Возвращает Visibility.GetValue()
284 Возвращает EVisibility::Visible
```

<a id="sym-1072690"></a>

## SAnimationScrubPanel::IsLoopStatusOn

Source/Editor/Persona/Private/SAnimationScrubPanel.cpp, строка 287 · function

```
bool SAnimationScrubPanel::IsLoopStatusOn() const
```

AST · строки 287–300

```
289 Если (TimelineDelegates.GetIsLoopingDelegate.IsBound())
291   Объявляет — const TOptional<bool> PreviousState = TimelineDelegates.GetIsLoopingDelegate.Execute();
292   Если (PreviousState.IsSet())
294     Возвращает PreviousState.GetValue()
298 Объявляет — UAnimSingleNodeInstance* PreviewInstance = GetPreviewInstance();
299 Возвращает (PreviewInstance && PreviewInstance->IsLooping())
```

<a id="sym-1072691"></a>

## SAnimationScrubPanel::GetPlaybackMode

Source/Editor/Persona/Private/SAnimationScrubPanel.cpp, строка 302 · function

```
EPlaybackMode::Type SAnimationScrubPanel::GetPlaybackMode() const
```

AST · строки 302–326

```
304 Если (TimelineDelegates.GetPlaybackModeDelegate.IsBound())
306   Объявляет — const TOptional<int32> Mode = TimelineDelegates.GetPlaybackModeDelegate.Execute();
307   Если (Mode.IsSet())
309     Возвращает static_cast<EPlaybackMode::Type>(Mode.GetValue())
312 Если (UAnimSingleNodeInstance* PreviewInstance = GetPreviewInstance())
314   Если (PreviewInstance->IsPlaying())
316     Возвращает PreviewInstance->IsReverse() ? EPlaybackMode::PlayingReverse : EPlaybackMode::PlayingForward
318   Возвращает EPlaybackMode::Stopped
320 Иначе
320   Если (UDebugSkelMeshComponent* SMC = GetPreviewScene()->GetPreviewMeshComponent())
322     Возвращает (SMC->GlobalAnimRateScale > 0.0f) ? EPlaybackMode::PlayingForward : EPlaybackMode::Stopped
325 Возвращает EPlaybackMode::Stopped
```

<a id="sym-1072692"></a>

## SAnimationScrubPanel::IsRecording

Source/Editor/Persona/Private/SAnimationScrubPanel.cpp, строка 328 · function

```
bool SAnimationScrubPanel::IsRecording() const
```

AST · строки 328–339

```
330 Если (TimelineDelegates.IsRecordingActiveDelegate.IsBound())
332   Объявляет — const TOptional<bool> State = TimelineDelegates.IsRecordingActiveDelegate.Execute();
333   Если (State.IsSet())
335     Возвращает State.GetValue()
338 Возвращает StaticCastSharedRef<FAnimationEditorPreviewScene>(GetPreviewScene())->IsRecording()
```

<a id="sym-1072693"></a>

## SAnimationScrubPanel::IsRealtimeStreamingMode

Source/Editor/Persona/Private/SAnimationScrubPanel.cpp, строка 341 · function

```
bool SAnimationScrubPanel::IsRealtimeStreamingMode() const
```

AST · строки 341–345

```
343 Объявляет — UAnimSingleNodeInstance* PreviewInstance = GetPreviewInstance();
344 Возвращает ( ! (PreviewInstance && PreviewInstance->GetCurrentAsset()) )
```

<a id="sym-1072694"></a>

## SAnimationScrubPanel::GetViewInputMin

Source/Editor/Persona/Private/SAnimationScrubPanel.cpp, строка 347 · function

```
float SAnimationScrubPanel::GetViewInputMin() const
```

AST · строки 347–358

```
349 Если (TimelineDelegates.GetPlaybackTimeRangeDelegate.IsBound())
351   Объявляет — const TOptional<FVector2f> TimeRange = TimelineDelegates.GetPlaybackTimeRangeDelegate.Execute();
352   Если (TimeRange.IsSet())
354     Возвращает TimeRange.GetValue().X
357 Возвращает ViewInputMinAttribute.Get()
```

<a id="sym-1072695"></a>

## SAnimationScrubPanel::GetViewInputMax

Source/Editor/Persona/Private/SAnimationScrubPanel.cpp, строка 360 · function

```
float SAnimationScrubPanel::GetViewInputMax() const
```

AST · строки 360–371

```
362 Если (TimelineDelegates.GetPlaybackTimeRangeDelegate.IsBound())
364   Объявляет — const TOptional<FVector2f> TimeRange = TimelineDelegates.GetPlaybackTimeRangeDelegate.Execute();
365   Если (TimeRange.IsSet())
367     Возвращает TimeRange.GetValue().Y
370 Возвращает ViewInputMaxAttribute.Get()
```

<a id="sym-1072696"></a>

## SAnimationScrubPanel::OnValueChanged

Source/Editor/Persona/Private/SAnimationScrubPanel.cpp, строка 373 · function

```
void SAnimationScrubPanel::OnValueChanged(float NewValue,bool bFireNotifies)
```

AST · строки 373–396

```
375 Если (TimelineDelegates.SetPlaybackTimeDelegate.IsBound())
377   Если (TimelineDelegates.SetPlaybackTimeDelegate.Execute(NewValue, true))
379     Завершает вызов без значения
383 Если (UAnimSingleNodeInstance* PreviewInstance = GetPreviewInstance())
385   Вызывает PreviewInstance->SetPosition(NewValue, bFireNotifies)
387 Иначе
389   Объявляет — UAnimInstance* Instance;
390   Объявляет — FAnimBlueprintDebugData* DebugData;
391   Если (GetAnimBlueprintDebugData(/*out*/ Instance, /*out*/ DebugData))
393     Вызывает DebugData->SetSnapshotIndexByTime(Instance, NewValue)
```

<a id="sym-1072697"></a>

## SAnimationScrubPanel::OnBeginSliderMovement

Source/Editor/Persona/Private/SAnimationScrubPanel.cpp, строка 399 · function

```
void SAnimationScrubPanel::OnBeginSliderMovement()
```

AST · строки 399–407

```
401 Записывает в bSliderBeingDragged значение true
403 Если (UAnimSingleNodeInstance* PreviewInstance = GetPreviewInstance())
405   Вызывает SetPlaybackMode(EPlaybackMode::Stopped)
```

<a id="sym-1072698"></a>

## SAnimationScrubPanel::OnEndSliderMovement

Source/Editor/Persona/Private/SAnimationScrubPanel.cpp, строка 409 · function

```
void SAnimationScrubPanel::OnEndSliderMovement(float NewValue)
```

Выполняет присваивание bSliderBeingDragged из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 409–412

```
411 Записывает в bSliderBeingDragged значение false
```

<a id="sym-1072699"></a>

## SAnimationScrubPanel::GetNumberOfKeys

Source/Editor/Persona/Private/SAnimationScrubPanel.cpp, строка 414 · function

```
uint32 SAnimationScrubPanel::GetNumberOfKeys() const
```

AST · строки 414–459

```
416 Если (TimelineDelegates.GetNumberOfKeysDelegate.IsBound())
418   Объявляет — const TOptional<uint32> NumberOfKeys = TimelineDelegates.GetNumberOfKeysDelegate.Execute();
419   Если (NumberOfKeys.IsSet())
421     Возвращает NumberOfKeys.GetValue()
424 Если (DoesSyncViewport())
426   Объявляет — UAnimSingleNodeInstance* PreviewInstance = GetPreviewInstance();
427   Объявляет — float Length = PreviewInstance->GetLength();
429   Объявляет — int32 NumKeys = (int32) (Length/0.0333f);
430   Если (PreviewInstance->GetCurrentAsset())
432     Если (PreviewInstance->GetCurrentAsset()->IsA(UAnimSequenceBase::StaticClass()))
434       Записывает в NumKeys значение CastChecked<UAnimSequenceBase>(PreviewInstance->GetCurrentAsset())->GetNumberOfSampledKeys()
436     Иначе
436       Если (PreviewInstance->GetCurrentAsset()->IsA(UBlendSpace::StaticClass()))
439         Записывает в NumKeys значение 0
442   Возвращает NumKeys
444 Иначе
444   Если (LockedSequence)
446     Возвращает LockedSequence->GetNumberOfSampledKeys()
448   Иначе
450     Объявляет — UAnimInstance* Instance;
451     Объявляет — FAnimBlueprintDebugData* DebugData;
452     Если (GetAnimBlueprintDebugData(/*out*/ Instance, /*out*/ DebugData))
454       Возвращает DebugData->GetSnapshotLengthInFrames()
458 Возвращает 1
```

<a id="sym-1072700"></a>

## SAnimationScrubPanel::GetSequenceLength

Source/Editor/Persona/Private/SAnimationScrubPanel.cpp, строка 461 · function

```
float SAnimationScrubPanel::GetSequenceLength() const
```

AST · строки 461–492

```
463 Если (TimelineDelegates.GetPlaybackTimeRangeDelegate.IsBound())
465   Объявляет — const TOptional<FVector2f> TimeRange = TimelineDelegates.GetPlaybackTimeRangeDelegate.Execute();
466   Если (TimeRange.IsSet())
468     Возвращает TimeRange.GetValue().Y - TimeRange.GetValue().X
472 Если (DoesSyncViewport())
474   Объявляет — UAnimSingleNodeInstance* PreviewInstance = GetPreviewInstance();
475   Возвращает PreviewInstance->GetLength()
477 Иначе
477   Если (LockedSequence)
479     Возвращает LockedSequence->GetPlayLength()
481   Иначе
483     Объявляет — UAnimInstance* Instance;
484     Объявляет — FAnimBlueprintDebugData* DebugData;
485     Если (GetAnimBlueprintDebugData(/*out*/ Instance, /*out*/ DebugData))
487       Возвращает static_cast<float>(Instance->LifeTimer)
491 Возвращает 0.f
```

<a id="sym-1072701"></a>

## SAnimationScrubPanel::DoesSyncViewport

Source/Editor/Persona/Private/SAnimationScrubPanel.cpp, строка 494 · function

```
bool SAnimationScrubPanel::DoesSyncViewport() const
```

AST · строки 494–499

```
496 Объявляет — UAnimSingleNodeInstance* PreviewInstance = GetPreviewInstance();
498 Возвращает (( LockedSequence==nullptr && PreviewInstance ) || ( LockedSequence && PreviewInstance && PreviewInstance->GetCurrentAsset() == LockedSequence ))
```

<a id="sym-1072702"></a>

## SAnimationScrubPanel::Tick

Source/Editor/Persona/Private/SAnimationScrubPanel.cpp, строка 501 · function

```
void SAnimationScrubPanel::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 501–507

```
503 Если (bSliderBeingDragged)
505   Вызывает GetPreviewScene()->InvalidateViews()
```

<a id="sym-1072703"></a>

## SAnimationScrubPanel::GetPreviewInstance

Source/Editor/Persona/Private/SAnimationScrubPanel.cpp, строка 509 · function

```
class:UAnimSingleNodeInstance * SAnimationScrubPanel::GetPreviewInstance() const
```

AST · строки 509–513

```
511 Объявляет — UDebugSkelMeshComponent* PreviewMeshComponent = GetPreviewScene()->GetPreviewMeshComponent();
512 Возвращает PreviewMeshComponent && PreviewMeshComponent->IsPreviewOn()? PreviewMeshComponent->PreviewInstance : nullptr
```

<a id="sym-1072704"></a>

## SAnimationScrubPanel::GetScrubValue

Source/Editor/Persona/Private/SAnimationScrubPanel.cpp, строка 515 · function

```
float SAnimationScrubPanel::GetScrubValue() const
```

AST · строки 515–545

```
517 Если (TimelineDelegates.GetPlaybackTimeDelegate.IsBound())
519   Объявляет — const TOptional<float> Time = TimelineDelegates.GetPlaybackTimeDelegate.Execute();
520   Если (Time.IsSet())
522     Возвращает Time.GetValue()
526 Если (DoesSyncViewport())
528   Объявляет — UAnimSingleNodeInstance* PreviewInstance = GetPreviewInstance();
529   Если (PreviewInstance)
531     Возвращает PreviewInstance->GetCurrentTime()
534 Иначе
536   Объявляет — UAnimInstance* Instance;
537   Объявляет — FAnimBlueprintDebugData* DebugData;
538   Если (GetAnimBlueprintDebugData(/*out*/ Instance, /*out*/ DebugData))
540     Возвращает static_cast<float>(Instance->CurrentLifeTimerScrubPosition)
544 Возвращает 0.f
```

<a id="sym-1072705"></a>

## SAnimationScrubPanel::ReplaceLockedSequence

Source/Editor/Persona/Private/SAnimationScrubPanel.cpp, строка 547 · function

```
void SAnimationScrubPanel::ReplaceLockedSequence(class UAnimSequenceBase * NewLockedSequence)
```

Выполняет присваивание LockedSequence из NewLockedSequence. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 547–550

```
549 Записывает в LockedSequence значение NewLockedSequence
```

<a id="sym-1072706"></a>

## SAnimationScrubPanel::GetAnimInstanceWithBlueprint

Source/Editor/Persona/Private/SAnimationScrubPanel.cpp, строка 552 · function

```
UAnimInstance * SAnimationScrubPanel::GetAnimInstanceWithBlueprint() const
```

AST · строки 552–565

```
554 Если (UDebugSkelMeshComponent* DebugComponent = GetPreviewScene()->GetPreviewMeshComponent())
556   Объявляет — UAnimInstance* Instance = DebugComponent->GetAnimInstance();
558   Если ((Instance != nullptr) && (Instance->GetClass()->ClassGeneratedBy != nullptr))
560     Возвращает Instance
564 Возвращает nullptr
```

<a id="sym-1072707"></a>

## SAnimationScrubPanel::GetAnimBlueprintDebugData

Source/Editor/Persona/Private/SAnimationScrubPanel.cpp, строка 567 · function

```
bool SAnimationScrubPanel::GetAnimBlueprintDebugData(UAnimInstance * & Instance,FAnimBlueprintDebugData * & DebugInfo) const
```

AST · строки 567–588

```
569 Записывает в Instance значение GetAnimInstanceWithBlueprint()
571 Если (Instance != nullptr)
574   Если (UAnimBlueprintGeneratedClass* AnimBlueprintClass = Cast<UAnimBlueprintGeneratedClass>(Instance->GetClass()))
576     Если (UAnimBlueprint* Blueprint = Cast<UAnimBlueprint>(AnimBlueprintClass->ClassGeneratedBy))
578       Если (Blueprint->GetObjectBeingDebugged() == Instance)
580         Записывает в DebugInfo значение &(AnimBlueprintClass->GetAnimBlueprintDebugData())
581         Возвращает true
587 Возвращает false
```

<a id="sym-1072708"></a>

## SAnimationScrubPanel::OnCropAnimSequence

Source/Editor/Persona/Private/SAnimationScrubPanel.cpp, строка 590 · function

```
void SAnimationScrubPanel::OnCropAnimSequence(bool bFromStart,float CurrentTime)
```

AST · строки 590–624

```
592 Объявляет — UAnimSingleNodeInstance* PreviewInstance = GetPreviewInstance();
593 Если (PreviewInstance)
595   Объявляет — float Length = PreviewInstance->GetLength();
596   Если (PreviewInstance->GetCurrentAsset())
598     Объявляет — UAnimSequence* AnimSequence = Cast<UAnimSequence>( PreviewInstance->GetCurrentAsset() );
599     Если ( AnimSequence )
601       Объявляет — const FScopedTransaction Transaction( LOCTEXT("CropAnimSequence", "Crop Animation Sequence") );
604       Вызывает PreviewInstance->Modify()
607       Вызывает AnimSequence->Modify()
609       Объявляет — const FFrameTime AssetFrameTime = AnimSequence->GetSamplingFrameRate().AsFrameTime(CurrentTime);
610       Объявляет — const FFrameNumber RoundedAssetFrame = AssetFrameTime.RoundToFrame();
611       Объявляет — const TRange<FFrameNumber> TrimRange(TRangeBound<FFrameNumber>::Inclusive(bFromStart ? 0 : RoundedAssetFrame), bFromStart ? TRangeBound<FFrameNumber>::Exclusive(RoundedAssetFrame) : TRangeBound<FFrameNumber>::Exclusive(AnimSequence->GetNumberOfSampledKeys()));
615       Вызывает UE::Anim::AnimationData::Trim(AnimSequence, TrimRange)
618       Вызывает PreviewInstance->SetPosition( 0.0f, false )
620       Вызывает OnSetInputViewRange.ExecuteIfBound(0, AnimSequence->GetPlayLength())
```

<a id="sym-1072709"></a>

## SAnimationScrubPanel::OnAppendAnimSequence

Source/Editor/Persona/Private/SAnimationScrubPanel.cpp, строка 626 · function

```
void SAnimationScrubPanel::OnAppendAnimSequence(bool bFromStart,int32 NumOfFrames)
```

AST · строки 626–651

```
628 Объявляет — UAnimSingleNodeInstance* PreviewInstance = GetPreviewInstance();
629 Если (PreviewInstance && PreviewInstance->GetCurrentAsset())
631   Объявляет — UAnimSequence* AnimSequence = Cast<UAnimSequence>(PreviewInstance->GetCurrentAsset());
632   Если (AnimSequence)
634     Объявляет — const FScopedTransaction Transaction(LOCTEXT("InsertAnimSequence", "Insert Animation Sequence"));
637     Вызывает PreviewInstance->Modify()
640     Вызывает AnimSequence->Modify()
643     Объявляет — int32 StartFrame = (bFromStart)? 0 : AnimSequence->GetDataModel()->GetNumberOfFrames() - 1;
644     Объявляет — int32 EndFrame = StartFrame + NumOfFrames;
645     Объявляет — int32 CopyFrame = StartFrame;
646     Вызывает UE::Anim::AnimationData::DuplicateKeys(AnimSequence, StartFrame, NumOfFrames, CopyFrame)
648     Вызывает OnSetInputViewRange.ExecuteIfBound(0, AnimSequence->GetPlayLength())
```

<a id="sym-1072710"></a>

## SAnimationScrubPanel::OnInsertAnimSequence

Source/Editor/Persona/Private/SAnimationScrubPanel.cpp, строка 653 · function

```
void SAnimationScrubPanel::OnInsertAnimSequence(bool bBefore,int32 CurrentFrame)
```

AST · строки 653–676

```
655 Объявляет — UAnimSingleNodeInstance* PreviewInstance = GetPreviewInstance();
656 Если (PreviewInstance && PreviewInstance->GetCurrentAsset())
658   Объявляет — UAnimSequence* AnimSequence = Cast<UAnimSequence>(PreviewInstance->GetCurrentAsset());
659   Если (AnimSequence)
661     Объявляет — const FScopedTransaction Transaction(LOCTEXT("InsertAnimSequence", "Insert Animation Sequence"));
664     Вызывает PreviewInstance->Modify()
667     Вызывает AnimSequence->Modify()
670     Объявляет — const int32 StartFrame = (bBefore)? CurrentFrame : CurrentFrame + 1;
671     Вызывает UE::Anim::AnimationData::DuplicateKeys(AnimSequence, StartFrame, 1, CurrentFrame)
673     Вызывает OnSetInputViewRange.ExecuteIfBound(0, AnimSequence->GetPlayLength())
```

<a id="sym-1072711"></a>

## SAnimationScrubPanel::OnReZeroAnimSequence

Source/Editor/Persona/Private/SAnimationScrubPanel.cpp, строка 678 · function

```
void SAnimationScrubPanel::OnReZeroAnimSequence(int32 FrameIndex)
```

AST · строки 678–739

```
680 Объявляет — UAnimSingleNodeInstance* PreviewInstance = GetPreviewInstance();
681 Если (PreviewInstance)
683   Объявляет — UDebugSkelMeshComponent* PreviewSkelComp = GetPreviewScene()->GetPreviewMeshComponent();
685   Если (PreviewInstance->GetCurrentAsset() && PreviewSkelComp )
687     Если (UAnimSequence* AnimSequence = Cast<UAnimSequence>( PreviewInstance->GetCurrentAsset()))
689       Если (const USkeleton* Skeleton = AnimSequence->GetSkeleton())
691         Объявляет — const FName RootBoneName = Skeleton->GetReferenceSkeleton().GetBoneName(0);
693         Если (AnimSequence->GetDataModel()->IsValidBoneTrackName(RootBoneName))
695           Объявляет — TArray<FVector3f> PosKeys;
696           Объявляет — TArray<FQuat4f> RotKeys;
697           Объявляет — TArray<FVector3f> ScaleKeys;
699           Объявляет — TArray<FTransform> BoneTransforms;
700           Вызывает AnimSequence->GetDataModel()->GetBoneTrackTransforms(RootBoneName, BoneTransforms)
702           Вызывает PosKeys.SetNum(BoneTransforms.Num())
703           Вызывает RotKeys.SetNum(BoneTransforms.Num())
704           Вызывает ScaleKeys.SetNum(BoneTransforms.Num())
707           Объявляет — FVector FrameTransform = FVector::ZeroVector;
708           Если (FrameIndex == INDEX_NONE)
711             Записывает в FrameTransform значение PreviewSkelComp->GetComponentSpaceTransforms()[0].GetLocation()
713           Иначе
713             Если (BoneTransforms.IsValidIndex(FrameIndex))
716               Записывает в FrameTransform значение BoneTransforms[FrameIndex].GetLocation()
719           Объявляет — FVector ApplyTranslation = -1.f * FrameTransform;
722           Объявляет — const FVector WorldApplyTranslation = PreviewSkelComp->GetComponentTransform().TransformVector(ApplyTranslation);
723           Записывает в ApplyTranslation значение PreviewSkelComp->GetComponentTransform().InverseTransformVector(WorldApplyTranslation)
725           Цикл — for(int32 KeyIndex = 0; KeyIndex < BoneTransforms.Num(); KeyIndex++)
727             Записывает в PosKeys[KeyIndex] значение FVector3f(BoneTransforms[KeyIndex].GetLocation() + ApplyTranslation)
728             Записывает в RotKeys[KeyIndex] значение FQuat4f(BoneTransforms[KeyIndex].GetRotation())
729             Записывает в ScaleKeys[KeyIndex] значение FVector3f(BoneTransforms[KeyIndex].GetScale3D())
732           Объявляет — IAnimationDataController& Controller = AnimSequence->GetController();
733           Вызывает Controller.SetBoneTrackKeys(RootBoneName, PosKeys, RotKeys, ScaleKeys)
```

<a id="sym-1072712"></a>

## SAnimationScrubPanel::GetDisplayDrag

Source/Editor/Persona/Private/SAnimationScrubPanel.cpp, строка 741 · function

```
bool SAnimationScrubPanel::GetDisplayDrag() const
```

AST · строки 741–758

```
743 Если (TimelineDelegates.GetPlaybackTimeDelegate.IsBound())
745   Если (TimelineDelegates.GetPlaybackTimeDelegate.Execute().IsSet())
747     Возвращает true
751 Объявляет — UAnimSingleNodeInstance* PreviewInstance = GetPreviewInstance();
752 Если (PreviewInstance && PreviewInstance->GetCurrentAsset())
754   Возвращает true
757 Возвращает false
```

<a id="sym-1072713"></a>

## SAnimationScrubPanel::SetPlaybackMode

Source/Editor/Persona/Private/SAnimationScrubPanel.cpp, строка 760 · function

```
void SAnimationScrubPanel::SetPlaybackMode(EPlaybackMode::Type InMode)
```

AST · строки 760–793

```
762 Если (TimelineDelegates.SetPlaybackModeDelegate.IsBound())
764   Если (TimelineDelegates.SetPlaybackModeDelegate.Execute(InMode))
766     Завершает вызов без значения
770 Если (UAnimSingleNodeInstance* PreviewInstance = GetPreviewInstance())
772   Выбор ветви — switch(InMode)
774     Ветка EPlaybackMode::Stopped
776       Вызывает PreviewInstance->SetPlaying(false)
777       Выходит из ближайшего цикла или switch — break;
779     Ветка EPlaybackMode::PlayingForward
781       Вызывает PreviewInstance->SetReverse(false)
782       Вызывает PreviewInstance->SetPlaying(true)
783       Выходит из ближайшего цикла или switch — break;
785     Ветка EPlaybackMode::PlayingReverse
787       Вызывает PreviewInstance->SetReverse(true)
788       Вызывает PreviewInstance->SetPlaying(true)
789       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1072714"></a>

## SAnimationScrubPanel::SLATE_BEGIN_ARGS

Source/Editor/Persona/Private/SAnimationScrubPanel.h, строка 24 · function

```
SAnimationScrubPanel::SLATE_BEGIN_ARGS(SAnimationScrubPanel)
```

AST · строки 24–26

```
25 Инициализирует — : _LockedSequence()
26 Пустое тело функции.
```

<a id="sym-1072715"></a>

## SAnimationScrubPanel::SLATE_ARGUMENT

Source/Editor/Persona/Private/SAnimationScrubPanel.h, строка 28 · prototype

```
SAnimationScrubPanel::SLATE_ARGUMENT(UAnimSequenceBase *,LockedSequence)
```

[Одноимённые определения макроса](macros.md#macro-1803)

Комментарий исходника

```
If you'd like to lock to one asset for this scrub control, give this*
```

<a id="sym-1072716"></a>

## SAnimationScrubPanel::Tick

Source/Editor/Persona/Private/SAnimationScrubPanel.h, строка 50 · prototype

```
void SAnimationScrubPanel::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-1073.md#sym-1072702)

Комментарий исходника

```
SWidget interface
```

<a id="sym-1072717"></a>

## SAnimationScrubPanel::ReplaceLockedSequence

Source/Editor/Persona/Private/SAnimationScrubPanel.h, строка 53 · prototype

```
void SAnimationScrubPanel::ReplaceLockedSequence(class UAnimSequenceBase * NewLockedSequence)
```

[Разбор связанной реализации](symbols-1073.md#sym-1072705)

<a id="sym-1072718"></a>

## SAnimationScrubPanel::OnClick_Forward_Step

Source/Editor/Persona/Private/SAnimationScrubPanel.h, строка 61 · prototype

```
FReply SAnimationScrubPanel::OnClick_Forward_Step()
```

[Разбор связанной реализации](symbols-1073.md#sym-1072681)

Комментарий исходника

```
notifiers
```

<a id="sym-1072719"></a>

## SAnimationScrubPanel::OnClick_Forward_End

Source/Editor/Persona/Private/SAnimationScrubPanel.h, строка 62 · prototype

```
FReply SAnimationScrubPanel::OnClick_Forward_End()
```

[Разбор связанной реализации](symbols-1073.md#sym-1072682)

<a id="sym-1072720"></a>

## SAnimationScrubPanel::OnClick_Backward_Step

Source/Editor/Persona/Private/SAnimationScrubPanel.h, строка 63 · prototype

```
FReply SAnimationScrubPanel::OnClick_Backward_Step()
```

[Разбор связанной реализации](symbols-1073.md#sym-1072683)

<a id="sym-1072721"></a>

## SAnimationScrubPanel::OnClick_Backward_End

Source/Editor/Persona/Private/SAnimationScrubPanel.h, строка 64 · prototype

```
FReply SAnimationScrubPanel::OnClick_Backward_End()
```

[Разбор связанной реализации](symbols-1073.md#sym-1072684)

<a id="sym-1072722"></a>

## SAnimationScrubPanel::OnClick_Forward

Source/Editor/Persona/Private/SAnimationScrubPanel.h, строка 66 · prototype

```
FReply SAnimationScrubPanel::OnClick_Forward()
```

[Разбор связанной реализации](symbols-1073.md#sym-1072685)

<a id="sym-1072723"></a>

## SAnimationScrubPanel::OnClick_Backward

Source/Editor/Persona/Private/SAnimationScrubPanel.h, строка 67 · prototype

```
FReply SAnimationScrubPanel::OnClick_Backward()
```

[Разбор связанной реализации](symbols-1073.md#sym-1072686)

<a id="sym-1072724"></a>

## SAnimationScrubPanel::OnClick_ToggleLoop

Source/Editor/Persona/Private/SAnimationScrubPanel.h, строка 69 · prototype

```
FReply SAnimationScrubPanel::OnClick_ToggleLoop()
```

[Разбор связанной реализации](symbols-1073.md#sym-1072687)

<a id="sym-1072725"></a>

## SAnimationScrubPanel::OnClick_Record

Source/Editor/Persona/Private/SAnimationScrubPanel.h, строка 71 · prototype

```
FReply SAnimationScrubPanel::OnClick_Record()
```

[Разбор связанной реализации](symbols-1073.md#sym-1072688)

<a id="sym-1072726"></a>

## SAnimationScrubPanel::OnGetRecordVisibility

Source/Editor/Persona/Private/SAnimationScrubPanel.h, строка 73 · prototype

```
EVisibility SAnimationScrubPanel::OnGetRecordVisibility() const
```

[Разбор связанной реализации](symbols-1073.md#sym-1072689)

<a id="sym-1072727"></a>

## SAnimationScrubPanel::AnimChanged

Source/Editor/Persona/Private/SAnimationScrubPanel.h, строка 75 · prototype

```
void SAnimationScrubPanel::AnimChanged(UAnimationAsset * AnimAsset)
```

Реализация для этой записи пока не установлена.

<a id="sym-1072728"></a>

## SAnimationScrubPanel::OnValueChanged

Source/Editor/Persona/Private/SAnimationScrubPanel.h, строка 77 · prototype

```
void SAnimationScrubPanel::OnValueChanged(float NewValue,bool bFireNotifies)
```

[Разбор связанной реализации](symbols-1073.md#sym-1072696)

<a id="sym-1072729"></a>

## SAnimationScrubPanel::OnCropAnimSequence

Source/Editor/Persona/Private/SAnimationScrubPanel.h, строка 80 · prototype

```
void SAnimationScrubPanel::OnCropAnimSequence(bool bFromStart,float CurrentTime)
```

[Разбор связанной реализации](symbols-1073.md#sym-1072708)

Комментарий исходника

```
Function to crop animation sequence before/after selected frame
```

<a id="sym-1072730"></a>

## SAnimationScrubPanel::OnAppendAnimSequence

Source/Editor/Persona/Private/SAnimationScrubPanel.h, строка 81 · prototype

```
void SAnimationScrubPanel::OnAppendAnimSequence(bool bFromStart,int32 NumOfFrames)
```

[Разбор связанной реализации](symbols-1073.md#sym-1072709)

<a id="sym-1072731"></a>

## SAnimationScrubPanel::OnInsertAnimSequence

Source/Editor/Persona/Private/SAnimationScrubPanel.h, строка 82 · prototype

```
void SAnimationScrubPanel::OnInsertAnimSequence(bool bBefore,int32 CurrentFrame)
```

[Разбор связанной реализации](symbols-1073.md#sym-1072710)

<a id="sym-1072732"></a>

## SAnimationScrubPanel::OnReZeroAnimSequence

Source/Editor/Persona/Private/SAnimationScrubPanel.h, строка 88 · prototype

```
void SAnimationScrubPanel::OnReZeroAnimSequence(int32 FrameIndex)
```

[Разбор связанной реализации](symbols-1073.md#sym-1072711)

Комментарий исходника

```
Sets the root bone to be at the origin at the specified frame.
If FrameIndex is INDEX_NONE then the current frame is used.
```

<a id="sym-1072733"></a>

## SAnimationScrubPanel::OnBeginSliderMovement

Source/Editor/Persona/Private/SAnimationScrubPanel.h, строка 91 · prototype

```
void SAnimationScrubPanel::OnBeginSliderMovement()
```

[Разбор связанной реализации](symbols-1073.md#sym-1072697)

Комментарий исходника

```
make sure viewport is freshes
```

<a id="sym-1072734"></a>

## SAnimationScrubPanel::OnEndSliderMovement

Source/Editor/Persona/Private/SAnimationScrubPanel.h, строка 92 · prototype

```
void SAnimationScrubPanel::OnEndSliderMovement(float NewValue)
```

[Разбор связанной реализации](symbols-1073.md#sym-1072698)

<a id="sym-1072735"></a>

## SAnimationScrubPanel::GetPlaybackMode

Source/Editor/Persona/Private/SAnimationScrubPanel.h, строка 94 · prototype

```
EPlaybackMode::Type SAnimationScrubPanel::GetPlaybackMode() const
```

[Разбор связанной реализации](symbols-1073.md#sym-1072691)

<a id="sym-1072736"></a>

## SAnimationScrubPanel::IsRecording

Source/Editor/Persona/Private/SAnimationScrubPanel.h, строка 95 · prototype

```
bool SAnimationScrubPanel::IsRecording() const
```

[Разбор связанной реализации](symbols-1073.md#sym-1072692)

<a id="sym-1072737"></a>

## SAnimationScrubPanel::IsLoopStatusOn

Source/Editor/Persona/Private/SAnimationScrubPanel.h, строка 96 · prototype

```
bool SAnimationScrubPanel::IsLoopStatusOn() const
```

[Разбор связанной реализации](symbols-1073.md#sym-1072690)

<a id="sym-1072738"></a>

## SAnimationScrubPanel::IsRealtimeStreamingMode

Source/Editor/Persona/Private/SAnimationScrubPanel.h, строка 97 · prototype

```
bool SAnimationScrubPanel::IsRealtimeStreamingMode() const
```

[Разбор связанной реализации](symbols-1073.md#sym-1072693)

<a id="sym-1072739"></a>

## SAnimationScrubPanel::GetViewInputMin

Source/Editor/Persona/Private/SAnimationScrubPanel.h, строка 98 · prototype

```
float SAnimationScrubPanel::GetViewInputMin() const
```

[Разбор связанной реализации](symbols-1073.md#sym-1072694)

<a id="sym-1072740"></a>

## SAnimationScrubPanel::GetViewInputMax

Source/Editor/Persona/Private/SAnimationScrubPanel.h, строка 99 · prototype

```
float SAnimationScrubPanel::GetViewInputMax() const
```

[Разбор связанной реализации](symbols-1073.md#sym-1072695)

<a id="sym-1072741"></a>

## SAnimationScrubPanel::GetScrubValue

Source/Editor/Persona/Private/SAnimationScrubPanel.h, строка 101 · prototype

```
float SAnimationScrubPanel::GetScrubValue() const
```

[Разбор связанной реализации](symbols-1073.md#sym-1072704)

<a id="sym-1072742"></a>

## SAnimationScrubPanel::GetPreviewInstance

Source/Editor/Persona/Private/SAnimationScrubPanel.h, строка 102 · prototype

```
class:UAnimSingleNodeInstance * SAnimationScrubPanel::GetPreviewInstance() const
```

[Разбор связанной реализации](symbols-1073.md#sym-1072703)

<a id="sym-1072743"></a>

## SAnimationScrubPanel::DoesSyncViewport

Source/Editor/Persona/Private/SAnimationScrubPanel.h, строка 111 · prototype

```
bool SAnimationScrubPanel::DoesSyncViewport() const
```

[Разбор связанной реализации](symbols-1073.md#sym-1072701)

Комментарий исходника

```
Do I need to sync with viewport? *
```

<a id="sym-1072744"></a>

## SAnimationScrubPanel::GetNumberOfKeys

Source/Editor/Persona/Private/SAnimationScrubPanel.h, строка 112 · prototype

```
uint32 SAnimationScrubPanel::GetNumberOfKeys() const
```

[Разбор связанной реализации](symbols-1073.md#sym-1072699)

<a id="sym-1072745"></a>

## SAnimationScrubPanel::GetSequenceLength

Source/Editor/Persona/Private/SAnimationScrubPanel.h, строка 113 · prototype

```
float SAnimationScrubPanel::GetSequenceLength() const
```

[Разбор связанной реализации](symbols-1073.md#sym-1072700)

<a id="sym-1072746"></a>

## SAnimationScrubPanel::GetAnimInstanceWithBlueprint

Source/Editor/Persona/Private/SAnimationScrubPanel.h, строка 116 · prototype

```
UAnimInstance * SAnimationScrubPanel::GetAnimInstanceWithBlueprint() const
```

[Разбор связанной реализации](symbols-1073.md#sym-1072706)

Комментарий исходника

```
Returns a UAnimInstance that came from a blueprint, or NULL (even if the UAnimInstance is not null, but it didn't come from a blueprint)
```

<a id="sym-1072747"></a>

## SAnimationScrubPanel::GetAnimBlueprintDebugData

Source/Editor/Persona/Private/SAnimationScrubPanel.h, строка 119 · prototype

```
bool SAnimationScrubPanel::GetAnimBlueprintDebugData(UAnimInstance * & Instance,FAnimBlueprintDebugData * & DebugInfo) const
```

[Разбор связанной реализации](symbols-1073.md#sym-1072707)

Комментарий исходника

```
Returns the debug data if the current preview is of an anim blueprint that is the selected debug object, or NULL
```

<a id="sym-1072748"></a>

## SAnimationScrubPanel::GetPreviewScene

Source/Editor/Persona/Private/SAnimationScrubPanel.h, строка 121 · function

```
TSharedRef<IPersonaPreviewScene> SAnimationScrubPanel::GetPreviewScene() const
```

AST · строки 121–121

```
121 Возвращает PreviewScenePtr.Pin().ToSharedRef()
```

<a id="sym-1072749"></a>

## SAnimationScrubPanel::GetDisplayDrag

Source/Editor/Persona/Private/SAnimationScrubPanel.h, строка 123 · prototype

```
bool SAnimationScrubPanel::GetDisplayDrag() const
```

[Разбор связанной реализации](symbols-1073.md#sym-1072712)

<a id="sym-1072750"></a>

## SAnimationScrubPanel::SetPlaybackMode

Source/Editor/Persona/Private/SAnimationScrubPanel.h, строка 125 · prototype

```
void SAnimationScrubPanel::SetPlaybackMode(EPlaybackMode::Type InMode)
```

[Разбор связанной реализации](symbols-1073.md#sym-1072713)

<a id="sym-1072751"></a>

## FFrontendFilter_AdditiveAnimAssets::FFrontendFilter_AdditiveAnimAssets

Source/Editor/Persona/Private/SAnimationSequenceBrowser.cpp, строка 64 · function

```
FFrontendFilter_AdditiveAnimAssets::FFrontendFilter_AdditiveAnimAssets(TSharedPtr<FFrontendFilterCategory> InCategory)
```

AST · строки 64–64

```
64 Инициализирует — : FFrontendFilter(InCategory)
64 Пустое тело функции.
```

<a id="sym-1072752"></a>

## FFrontendFilter_AdditiveAnimAssets::GetName

Source/Editor/Persona/Private/SAnimationSequenceBrowser.cpp, строка 67 · function

```
FString FFrontendFilter_AdditiveAnimAssets::GetName() const
```

Возвращает результат TEXT с аргументами "AdditiveAnimAssets". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 67–67

```
67 Возвращает TEXT("AdditiveAnimAssets")
```

<a id="sym-1072753"></a>

## FFrontendFilter_AdditiveAnimAssets::GetDisplayName

Source/Editor/Persona/Private/SAnimationSequenceBrowser.cpp, строка 68 · function

```
FText FFrontendFilter_AdditiveAnimAssets::GetDisplayName() const
```

AST · строки 68–71

```
70 Возвращает FText::Format(LOCTEXT("FFrontendFilter_AdditiveAnimAssets", "Additive Type ({0})"), ModeDisplayText)
```

<a id="sym-1072754"></a>

## FFrontendFilter_AdditiveAnimAssets::GetToolTipText

Source/Editor/Persona/Private/SAnimationSequenceBrowser.cpp, строка 72 · function

```
FText FFrontendFilter_AdditiveAnimAssets::GetToolTipText() const
```

Возвращает результат LOCTEXT с аргументами "FFrontendFilter_AdditiveAnimAssetsToolTip", "Show only animations that match a given additive type.". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 72–72

```
72 Возвращает LOCTEXT("FFrontendFilter_AdditiveAnimAssetsToolTip", "Show only animations that match a given additive type.")
```

<a id="sym-1072755"></a>

## FFrontendFilter_AdditiveAnimAssets::ModifyContextMenu

Source/Editor/Persona/Private/SAnimationSequenceBrowser.cpp, строка 74 · function

```
void FFrontendFilter_AdditiveAnimAssets::ModifyContextMenu(FMenuBuilder & MenuBuilder)
```

AST · строки 74–113

```
76 Вызывает MenuBuilder.BeginSection(TEXT("FilterMode"), LOCTEXT("FilterMode", "Filter Mode"))
78 Объявляет — TSharedRef<SWidget> ComboBox = SNew(SEnumComboBox, StaticEnum<EAdditiveTypeFilterMode>()) .CurrentValue_Lambda([this]() { return static_cast<int32>(Mode); }) .OnEnumSelectionChanged_Lambda([this](uint32 NewValue, ESelectInfo::Type) { Mode = static_cast<EAdditiveTypeFilterMode>(NewValue); ModeDisplayText = StaticEnum<EAdditiveTypeFilterMode>()->GetDisplayNameTextByValue(NewValue); switch (Mode) { case EAdditiveTypeFilterMode::NonAdditive: ModeTagString = StaticEnum<EAdditiveAnimationType>()->GetNameStringByValue(AAT_None); bInvertComparison = false; break; case EAdditiveTypeFilterMode::AnyAdditive: ModeTagString = StaticEnum<EAdditiveAnimationType>()->GetNameStringByValue(AAT_None); bInvertComparison = true; break; case EAdditiveTypeFilterMode::LocalSpaceBase: ModeTagString = StaticEnum<EAdditiveAnimationType>()->GetNameStringByValue(AAT_LocalSpaceBase); bInvertComparison = false; break; case EAdditiveTypeFilterMode::RotationOffsetMeshSpace: ModeTagString = StaticEnum<EAdditiveAnimationType>()->GetNameStringByValue(AAT_RotationOffsetMeshSpace); bInvertComparison = false; } OnChanged().Broadcast(); });
110 Вызывает MenuBuilder.AddWidget(ComboBox, LOCTEXT("Mode", "Mode"))
112 Вызывает MenuBuilder.EndSection()
```

<a id="sym-1072756"></a>

## FFrontendFilter_AdditiveAnimAssets::ModifyContextMenu::__anon382c860d0102

Source/Editor/Persona/Private/SAnimationSequenceBrowser.cpp, строка 80 · function

```
FFrontendFilter_AdditiveAnimAssets::ModifyContextMenu::__anon382c860d0102()
```

Лямбда AST · строки 80–82

```
79 Захват лямбды — [this]
81 Возвращает static_cast<int32>(Mode)
```

<a id="sym-1072757"></a>

## FFrontendFilter_AdditiveAnimAssets::ModifyContextMenu::__anon382c860d0202

Source/Editor/Persona/Private/SAnimationSequenceBrowser.cpp, строка 84 · function

```
FFrontendFilter_AdditiveAnimAssets::ModifyContextMenu::__anon382c860d0202(uint32 NewValue, ESelectInfo::Type)
```

Лямбда AST · строки 84–108

```
83 Захват лямбды — [this]
85 Записывает в Mode значение static_cast<EAdditiveTypeFilterMode>(NewValue)
86 Записывает в ModeDisplayText значение StaticEnum<EAdditiveTypeFilterMode>()->GetDisplayNameTextByValue(NewValue)
88 Выбор ветви — switch (Mode)
90   Ветка EAdditiveTypeFilterMode::NonAdditive
91     Записывает в ModeTagString значение StaticEnum<EAdditiveAnimationType>()->GetNameStringByValue(AAT_None)
92     Записывает в bInvertComparison значение false
93     Выходит из ближайшего цикла или switch — break;
94   Ветка EAdditiveTypeFilterMode::AnyAdditive
95     Записывает в ModeTagString значение StaticEnum<EAdditiveAnimationType>()->GetNameStringByValue(AAT_None)
96     Записывает в bInvertComparison значение true
97     Выходит из ближайшего цикла или switch — break;
98   Ветка EAdditiveTypeFilterMode::LocalSpaceBase
99     Записывает в ModeTagString значение StaticEnum<EAdditiveAnimationType>()->GetNameStringByValue(AAT_LocalSpaceBase)
100     Записывает в bInvertComparison значение false
101     Выходит из ближайшего цикла или switch — break;
102   Ветка EAdditiveTypeFilterMode::RotationOffsetMeshSpace
103     Записывает в ModeTagString значение StaticEnum<EAdditiveAnimationType>()->GetNameStringByValue(AAT_RotationOffsetMeshSpace)
104     Записывает в bInvertComparison значение false
107 Вызывает OnChanged().Broadcast()
```

<a id="sym-1072758"></a>

## FFrontendFilter_AdditiveAnimAssets::PassesFilter

Source/Editor/Persona/Private/SAnimationSequenceBrowser.cpp, строка 116 · function

```
bool FFrontendFilter_AdditiveAnimAssets::PassesFilter(FAssetFilterType InItem) const
```

AST · строки 116–125

```
118 Объявляет — FAssetData ItemAssetData;
119 Если (InItem.Legacy_TryGetAssetData(ItemAssetData))
121   Объявляет — const FString TagValue = ItemAssetData.GetTagValueRef<FString>(GET_MEMBER_NAME_CHECKED(UAnimSequence, AdditiveAnimType));
122   Возвращает !TagValue.IsEmpty() && (bInvertComparison ^ TagValue.Equals(ModeTagString))
124 Возвращает false
```

<a id="sym-1072759"></a>

## FFrontendFilter_SkeletonNotify::FFrontendFilter_SkeletonNotify

Source/Editor/Persona/Private/SAnimationSequenceBrowser.cpp, строка 137 · function

```
FFrontendFilter_SkeletonNotify::FFrontendFilter_SkeletonNotify(TSharedPtr<FFrontendFilterCategory> InCategory,TSharedPtr<IEditableSkeleton> InEditableSkeleton)
```

AST · строки 137–140

```
138 Инициализирует — : FFrontendFilter(InCategory) , EditableSkeleton(InEditableSkeleton)
140 Пустое тело функции.
```

<a id="sym-1072760"></a>

## FFrontendFilter_SkeletonNotify::GetName

Source/Editor/Persona/Private/SAnimationSequenceBrowser.cpp, строка 143 · function

```
FString FFrontendFilter_SkeletonNotify::GetName() const
```

Возвращает результат TEXT с аргументами "SkeletonNotifyAssets". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 143–146

```
145 Возвращает TEXT("SkeletonNotifyAssets")
```

<a id="sym-1072761"></a>

## FFrontendFilter_SkeletonNotify::GetDisplayName

Source/Editor/Persona/Private/SAnimationSequenceBrowser.cpp, строка 148 · function

```
FText FFrontendFilter_SkeletonNotify::GetDisplayName() const
```

AST · строки 148–151

```
150 Возвращает NotifyString.IsEmpty() ? LOCTEXT("FFrontendFilter_SkeletonNotifyAssetsEmpty", "Uses Skeleton Notify...") : FText::Format(LOCTEXT("FFrontendFilter_SkeletonNotifyAssets", "Uses Skeleton Notify: {0}"), FText::FromString(NotifyString))
```

<a id="sym-1072762"></a>

## FFrontendFilter_SkeletonNotify::GetToolTipText

Source/Editor/Persona/Private/SAnimationSequenceBrowser.cpp, строка 153 · function

```
FText FFrontendFilter_SkeletonNotify::GetToolTipText() const
```

AST · строки 153–156

```
155 Возвращает NotifyString.IsEmpty() ? LOCTEXT("FFrontendFilter_SkeletonNotifyAssetsEmptyTooltip", "Show assets that contains a (specified) skeleton notify") : FText::Format(LOCTEXT("FFrontendFilter_SkeletonNotifyAssetsTooltip", "Show assets that use skeleton notify '{0}'"), FText::FromString(NotifyString))
```

<a id="sym-1072763"></a>

## FFrontendFilter_SkeletonNotify::ModifyContextMenu

Source/Editor/Persona/Private/SAnimationSequenceBrowser.cpp, строка 158 · function

```
void FFrontendFilter_SkeletonNotify::ModifyContextMenu(FMenuBuilder & MenuBuilder)
```

AST · строки 158–211

```
160 Вызывает MenuBuilder.BeginSection(TEXT("NotifySection"), LOCTEXT("NotifySectionHeading", "Choose Notify"))
162 Вызывает MenuBuilder.AddMenuEntry(LOCTEXT("AllNotifyFilterName", "Any Animation Notify"), LOCTEXT("AllNotifyFilterName_ToolTip", "Consider all Animation Notifies, rather than a specific one, for filtering."), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([this]() { if (!NotifyString.IsEmpty()) { NotifyString.Empty(); } OnChanged().Broadcast(); }), FCanExecuteAction::CreateLambda([this]() { return !NotifyString.IsEmpty(); }), FGetActionCheckState::CreateLambda([this]() { return NotifyString.IsEmpty() ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; }) ), NAME_None, EUserInterfaceActionType::ToggleButton )
188 Объявляет — TSharedRef<SWidget> Widget = SNew(SBox) .HeightOverride(300.0f) .WidthOverride(200.0f) [ SNew(SSkeletonAnimNotifies) .IsPicker(true) .ShowNotifies(true) .ShowSyncMarkers(false) .ShowCompatibleSkeletonAssets(true) .ShowOtherAssets(true) .EditableSkeleton(EditableSkeleton.Pin()) .OnItemSelected_Lambda([this](const FName& InNotifyName) { FSlateApplication::Get().DismissAllMenus(); NotifyString = InNotifyName.ToString(); OnChanged().Broadcast(); }) ];
208 Вызывает MenuBuilder.AddWidget(Widget, FText(), true)
210 Вызывает MenuBuilder.EndSection()
```

<a id="sym-1072764"></a>

## FFrontendFilter_SkeletonNotify::ModifyContextMenu::__anon382c860d0302

Source/Editor/Persona/Private/SAnimationSequenceBrowser.cpp, строка 167 · function

```
FFrontendFilter_SkeletonNotify::ModifyContextMenu::__anon382c860d0302()
```

Лямбда AST · строки 167–174

```
166 Захват лямбды — [this]
168 Если (!NotifyString.IsEmpty())
170   Вызывает NotifyString.Empty()
173 Вызывает OnChanged().Broadcast()
```

<a id="sym-1072765"></a>

## FFrontendFilter_SkeletonNotify::ModifyContextMenu::__anon382c860d0402

Source/Editor/Persona/Private/SAnimationSequenceBrowser.cpp, строка 176 · function

```
FFrontendFilter_SkeletonNotify::ModifyContextMenu::__anon382c860d0402()
```

Лямбда AST · строки 176–178

```
175 Захват лямбды — [this]
177 Возвращает !NotifyString.IsEmpty()
```

<a id="sym-1072766"></a>

## FFrontendFilter_SkeletonNotify::ModifyContextMenu::__anon382c860d0502

Source/Editor/Persona/Private/SAnimationSequenceBrowser.cpp, строка 180 · function

```
FFrontendFilter_SkeletonNotify::ModifyContextMenu::__anon382c860d0502()
```

Лямбда AST · строки 180–182

```
179 Захват лямбды — [this]
181 Возвращает NotifyString.IsEmpty() ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-1072767"></a>

## FFrontendFilter_SkeletonNotify::ModifyContextMenu::__anon382c860d0602

Source/Editor/Persona/Private/SAnimationSequenceBrowser.cpp, строка 201 · function

```
FFrontendFilter_SkeletonNotify::ModifyContextMenu::__anon382c860d0602(const FName& InNotifyName)
```

Лямбда AST · строки 201–205

```
200 Захват лямбды — [this]
202 Вызывает FSlateApplication::Get().DismissAllMenus()
203 Записывает в NotifyString значение InNotifyName.ToString()
204 Вызывает OnChanged().Broadcast()
```

<a id="sym-1072768"></a>

## FFrontendFilter_SkeletonNotify::GetColor

Source/Editor/Persona/Private/SAnimationSequenceBrowser.cpp, строка 213 · function

```
FLinearColor FFrontendFilter_SkeletonNotify::GetColor() const
```

Возвращает результат FLinearColor с аргументами 0.0f, 0.4f, 0.6f, 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 213–216

```
215 Возвращает FLinearColor(0.0f, 0.4f, 0.6f, 1)
```

<a id="sym-1072769"></a>

## FFrontendFilter_SkeletonNotify::PassesFilter

Source/Editor/Persona/Private/SAnimationSequenceBrowser.cpp, строка 219 · function

```
bool FFrontendFilter_SkeletonNotify::PassesFilter(FAssetFilterType InItem) const
```

AST · строки 219–248

```
221 Объявляет — FAssetData ItemAssetData;
222 Если (InItem.Legacy_TryGetAssetData(ItemAssetData))
224   Объявляет — const FString TagValue = ItemAssetData.GetTagValueRef<FString>(USkeleton::AnimNotifyTag);
225   Если (!TagValue.IsEmpty())
227     Если (!NotifyString.IsEmpty())
230       Объявляет — TArray<FString> NotifyValues;
231       Если (TagValue.ParseIntoArray(NotifyValues, *USkeleton::AnimNotifyTagDelimiter, true) > 0)
233         Перебор — for (const FString& NotifyValue : NotifyValues)
235           Если (NotifyValue == NotifyString)
237             Возвращает true
243     Возвращает NotifyString.IsEmpty()
247 Возвращает false
```

<a id="sym-1072770"></a>

## FFrontendFilter_SkeletonNotify::SetNotifyFilter

Source/Editor/Persona/Private/SAnimationSequenceBrowser.cpp, строка 250 · function

```
void FFrontendFilter_SkeletonNotify::SetNotifyFilter(const FName & InNotifyFilter)
```

AST · строки 250–255

```
252 Записывает в NotifyString значение InNotifyFilter.ToString()
253 Вызывает OnChanged().Broadcast()
254 Вызывает SetActive(true)
```

<a id="sym-1072771"></a>

## FFrontendFilter_SkeletonSyncMarker::FFrontendFilter_SkeletonSyncMarker

Source/Editor/Persona/Private/SAnimationSequenceBrowser.cpp, строка 269 · function

```
FFrontendFilter_SkeletonSyncMarker::FFrontendFilter_SkeletonSyncMarker(TSharedPtr<FFrontendFilterCategory> InCategory,TSharedPtr<IEditableSkeleton> InEditableSkeleton)
```

AST · строки 269–272

```
270 Инициализирует — : FFrontendFilter(InCategory) , EditableSkeleton(InEditableSkeleton)
272 Пустое тело функции.
```

<a id="sym-1072772"></a>

## FFrontendFilter_SkeletonSyncMarker::GetName

Source/Editor/Persona/Private/SAnimationSequenceBrowser.cpp, строка 275 · function

```
FString FFrontendFilter_SkeletonSyncMarker::GetName() const
```

Возвращает результат TEXT с аргументами "SkeletonSyncMarkerAssets". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 275–278

```
277 Возвращает TEXT("SkeletonSyncMarkerAssets")
```

<a id="sym-1072773"></a>

## FFrontendFilter_SkeletonSyncMarker::GetDisplayName

Source/Editor/Persona/Private/SAnimationSequenceBrowser.cpp, строка 280 · function

```
FText FFrontendFilter_SkeletonSyncMarker::GetDisplayName() const
```

AST · строки 280–283

```
282 Возвращает SyncMarkerString.IsEmpty() ? LOCTEXT("FFrontendFilter_SkeletonSyncMarkerAssetsEmpty", "Uses Sync Marker...") : FText::Format(LOCTEXT("FFrontendFilter_SkeletonSyncMarkerAssets", "Uses Sync Marker: {0}"), FText::FromString(SyncMarkerString))
```

<a id="sym-1072774"></a>

## FFrontendFilter_SkeletonSyncMarker::GetToolTipText

Source/Editor/Persona/Private/SAnimationSequenceBrowser.cpp, строка 285 · function

```
FText FFrontendFilter_SkeletonSyncMarker::GetToolTipText() const
```

AST · строки 285–288

```
287 Возвращает SyncMarkerString.IsEmpty() ? LOCTEXT("FFrontendFilter_SkeletonSyncMarkerAssetsEmptyTooltip", "Show assets that contains a (specified) sync marker") : FText::Format(LOCTEXT("FFrontendFilter_SkeletonSyncMarkerAssetsTooltip", "Show assets that use sync marker '{0}'"), FText::FromString(SyncMarkerString))
```

<a id="sym-1072775"></a>

## FFrontendFilter_SkeletonSyncMarker::ModifyContextMenu

Source/Editor/Persona/Private/SAnimationSequenceBrowser.cpp, строка 290 · function

```
void FFrontendFilter_SkeletonSyncMarker::ModifyContextMenu(FMenuBuilder & MenuBuilder)
```

AST · строки 290–343

```
292 Вызывает MenuBuilder.BeginSection(TEXT("SyncMarkerSection"), LOCTEXT("SyncMarkerSectionHeading", "Choose Sync Marker"))
294 Вызывает MenuBuilder.AddMenuEntry(LOCTEXT("AllSyncMarkerFilterName", "Any Animation Sync Marker"), LOCTEXT("AllSyncMarkerFilterName_ToolTip", "Consider all Sync Markers, rather than a specific one, for filtering."), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([this]() { if (!SyncMarkerString.IsEmpty()) { SyncMarkerString.Empty(); } OnChanged().Broadcast(); }), FCanExecuteAction::CreateLambda([this]() { return !SyncMarkerString.IsEmpty(); }), FGetActionCheckState::CreateLambda([this]() { return SyncMarkerString.IsEmpty() ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; }) ), NAME_None, EUserInterfaceActionType::ToggleButton )
320 Объявляет — TSharedRef<SWidget> Widget = SNew(SBox) .HeightOverride(300.0f) .WidthOverride(200.0f) [ SNew(SSkeletonAnimNotifies) .IsPicker(true) .ShowNotifies(false) .ShowSyncMarkers(true) .ShowCompatibleSkeletonAssets(true) .ShowOtherAssets(true) .EditableSkeleton(EditableSkeleton.Pin()) .OnItemSelected_Lambda([this](const FName& InNotifyName) { FSlateApplication::Get().DismissAllMenus(); SyncMarkerString = InNotifyName.ToString(); OnChanged().Broadcast(); }) ];
340 Вызывает MenuBuilder.AddWidget(Widget, FText(), true)
342 Вызывает MenuBuilder.EndSection()
```

<a id="sym-1072776"></a>

## FFrontendFilter_SkeletonSyncMarker::ModifyContextMenu::__anon382c860d0702

Source/Editor/Persona/Private/SAnimationSequenceBrowser.cpp, строка 299 · function

```
FFrontendFilter_SkeletonSyncMarker::ModifyContextMenu::__anon382c860d0702()
```

Лямбда AST · строки 299–306

```
298 Захват лямбды — [this]
300 Если (!SyncMarkerString.IsEmpty())
302   Вызывает SyncMarkerString.Empty()
305 Вызывает OnChanged().Broadcast()
```

<a id="sym-1072777"></a>

## FFrontendFilter_SkeletonSyncMarker::ModifyContextMenu::__anon382c860d0802

Source/Editor/Persona/Private/SAnimationSequenceBrowser.cpp, строка 308 · function

```
FFrontendFilter_SkeletonSyncMarker::ModifyContextMenu::__anon382c860d0802()
```

Лямбда AST · строки 308–310

```
307 Захват лямбды — [this]
309 Возвращает !SyncMarkerString.IsEmpty()
```

<a id="sym-1072778"></a>

## FFrontendFilter_SkeletonSyncMarker::ModifyContextMenu::__anon382c860d0902

Source/Editor/Persona/Private/SAnimationSequenceBrowser.cpp, строка 312 · function

```
FFrontendFilter_SkeletonSyncMarker::ModifyContextMenu::__anon382c860d0902()
```

Лямбда AST · строки 312–314

```
311 Захват лямбды — [this]
313 Возвращает SyncMarkerString.IsEmpty() ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-1072779"></a>

## FFrontendFilter_SkeletonSyncMarker::ModifyContextMenu::__anon382c860d0a02

Source/Editor/Persona/Private/SAnimationSequenceBrowser.cpp, строка 333 · function

```
FFrontendFilter_SkeletonSyncMarker::ModifyContextMenu::__anon382c860d0a02(const FName& InNotifyName)
```

Лямбда AST · строки 333–337

```
332 Захват лямбды — [this]
334 Вызывает FSlateApplication::Get().DismissAllMenus()
335 Записывает в SyncMarkerString значение InNotifyName.ToString()
336 Вызывает OnChanged().Broadcast()
```

<a id="sym-1072780"></a>

## FFrontendFilter_SkeletonSyncMarker::GetColor

Source/Editor/Persona/Private/SAnimationSequenceBrowser.cpp, строка 345 · function

```
FLinearColor FFrontendFilter_SkeletonSyncMarker::GetColor() const
```

Возвращает результат FLinearColor с аргументами 0.62f, 0.43f, 0.0f, 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 345–348

```
347 Возвращает FLinearColor(0.62f, 0.43f, 0.0f, 1)
```

<a id="sym-1072781"></a>

## FFrontendFilter_SkeletonSyncMarker::PassesFilter

Source/Editor/Persona/Private/SAnimationSequenceBrowser.cpp, строка 351 · function

```
bool FFrontendFilter_SkeletonSyncMarker::PassesFilter(FAssetFilterType InItem) const
```

AST · строки 351–380

```
353 Объявляет — FAssetData ItemAssetData;
354 Если (InItem.Legacy_TryGetAssetData(ItemAssetData))
356   Объявляет — const FString TagValue = ItemAssetData.GetTagValueRef<FString>(USkeleton::AnimSyncMarkerTag);
357   Если (!TagValue.IsEmpty())
359     Если (!SyncMarkerString.IsEmpty())
362       Объявляет — TArray<FString> SyncMarkerValues;
363       Если (TagValue.ParseIntoArray(SyncMarkerValues, *USkeleton::AnimSyncMarkerTagDelimiter, true) > 0)
365         Перебор — for (const FString& SyncMarkerValue : SyncMarkerValues)
367           Если (SyncMarkerValue == SyncMarkerString)
369             Возвращает true
375     Возвращает SyncMarkerString.IsEmpty()
379 Возвращает false
```

<a id="sym-1072782"></a>

## FFrontendFilter_SkeletonSyncMarker::SetSyncMarkerFilter

Source/Editor/Persona/Private/SAnimationSequenceBrowser.cpp, строка 382 · function

```
void FFrontendFilter_SkeletonSyncMarker::SetSyncMarkerFilter(const FName & InNotifyFilter)
```

AST · строки 382–387

```
384 Записывает в SyncMarkerString значение InNotifyFilter.ToString()
385 Вызывает OnChanged().Broadcast()
386 Вызывает SetActive(true)
```

<a id="sym-1072783"></a>

## FFrontendFilter_Attributes::FFrontendFilter_Attributes

Source/Editor/Persona/Private/SAnimationSequenceBrowser.cpp, строка 401 · function

```
FFrontendFilter_Attributes::FFrontendFilter_Attributes(TSharedPtr<FFrontendFilterCategory> InCategory,TSharedPtr<IEditableSkeleton> InEditableSkeleton)
```

AST · строки 401–404

```
402 Инициализирует — : FFrontendFilter(InCategory) , EditableSkeleton(InEditableSkeleton)
404 Пустое тело функции.
```

<a id="sym-1072784"></a>

## FFrontendFilter_Attributes::GetName

Source/Editor/Persona/Private/SAnimationSequenceBrowser.cpp, строка 407 · function

```
FString FFrontendFilter_Attributes::GetName() const
```

Возвращает результат TEXT с аргументами "AttributeAssets". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 407–410

```
409 Возвращает TEXT("AttributeAssets")
```

<a id="sym-1072785"></a>

## FFrontendFilter_Attributes::GetDisplayName

Source/Editor/Persona/Private/SAnimationSequenceBrowser.cpp, строка 412 · function

```
FText FFrontendFilter_Attributes::GetDisplayName() const
```

AST · строки 412–417

```
414 Возвращает AttributeName.IsEmpty() ? LOCTEXT("FFrontendFilter_AttributeAssetsEmpty", "Uses Attributes") : FText::Format(LOCTEXT("FFrontendFilter_AttributeAssets", "Uses Attribute: {0}"), FText::FromString(AttributeName))
```

<a id="sym-1072786"></a>

## FFrontendFilter_Attributes::GetToolTipText

Source/Editor/Persona/Private/SAnimationSequenceBrowser.cpp, строка 419 · function

```
FText FFrontendFilter_Attributes::GetToolTipText() const
```

AST · строки 419–424

```
421 Возвращает AttributeName.IsEmpty() ? LOCTEXT("FFrontendFilter_AttributeAssetsEmptyTooltip", "Show assets that contains a (specified) attribute") : FText::Format(LOCTEXT("FFrontendFilter_AttributeAssetsTooltip", "Show assets that use attribute '{0}'"), FText::FromString(AttributeName))
```

<a id="sym-1072787"></a>

## FFrontendFilter_Attributes::ModifyContextMenu

Source/Editor/Persona/Private/SAnimationSequenceBrowser.cpp, строка 426 · function

```
void FFrontendFilter_Attributes::ModifyContextMenu(FMenuBuilder & MenuBuilder)
```

AST · строки 426–471

```
428 Вызывает MenuBuilder.BeginSection(TEXT("AttributeSection"), LOCTEXT("AttributeSectionHeading", "Choose Attribute"))
430 Вызывает MenuBuilder.AddMenuEntry(LOCTEXT("AllAttributeFilterName", "Any attribute"), LOCTEXT("AllAttributeFilterName_ToolTip", "Consider all animation attributes for filtering."), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([this]() { AttributeName.Empty(); OnChanged().Broadcast(); }), FCanExecuteAction::CreateLambda([this]() { return !AttributeName.IsEmpty(); }), FGetActionCheckState::CreateLambda([this]() { return AttributeName.IsEmpty() ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; }) ), NAME_None, EUserInterfaceActionType::ToggleButton )
452 Объявляет — TSharedRef<SWidget> Widget = SNew(SBox) .HeightOverride(300.0f) .WidthOverride(200.0f) [ SNew(SAnimAttributePicker, &EditableSkeleton->GetSkeleton()) .bEnableMultiSelect(false) .OnAttributesPicked_Lambda([this](const TConstArrayView<FAnimationAttributeIdentifier> InAttributes) { check(InAttributes.Num() == 1); FSlateApplication::Get().DismissAllMenus(); AttributeName = InAttributes[0].GetName().ToString(); OnChanged().Broadcast(); }) ];
468 Вызывает MenuBuilder.AddWidget(Widget, FText(), true)
470 Вызывает MenuBuilder.EndSection()
```

<a id="sym-1072788"></a>

## FFrontendFilter_Attributes::ModifyContextMenu::__anon382c860d0b02

Source/Editor/Persona/Private/SAnimationSequenceBrowser.cpp, строка 435 · function

```
FFrontendFilter_Attributes::ModifyContextMenu::__anon382c860d0b02()
```

Лямбда AST · строки 435–438

```
434 Захват лямбды — [this]
436 Вызывает AttributeName.Empty()
437 Вызывает OnChanged().Broadcast()
```

<a id="sym-1072789"></a>

## FFrontendFilter_Attributes::ModifyContextMenu::__anon382c860d0c02

Source/Editor/Persona/Private/SAnimationSequenceBrowser.cpp, строка 440 · function

```
FFrontendFilter_Attributes::ModifyContextMenu::__anon382c860d0c02()
```

Лямбда AST · строки 440–442

```
439 Захват лямбды — [this]
441 Возвращает !AttributeName.IsEmpty()
```

<a id="sym-1072790"></a>

## FFrontendFilter_Attributes::ModifyContextMenu::__anon382c860d0d02

Source/Editor/Persona/Private/SAnimationSequenceBrowser.cpp, строка 444 · function

```
FFrontendFilter_Attributes::ModifyContextMenu::__anon382c860d0d02()
```

Лямбда AST · строки 444–446

```
443 Захват лямбды — [this]
445 Возвращает AttributeName.IsEmpty() ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-1072791"></a>

## FFrontendFilter_Attributes::ModifyContextMenu::__anon382c860d0e02

Source/Editor/Persona/Private/SAnimationSequenceBrowser.cpp, строка 460 · function

```
FFrontendFilter_Attributes::ModifyContextMenu::__anon382c860d0e02(const TConstArrayView<FAnimationAttributeIdentifier> InAttributes)
```

Лямбда AST · строки 460–465

```
459 Захват лямбды — [this]
461 Вызывает check(InAttributes.Num() == 1)
462 Вызывает FSlateApplication::Get().DismissAllMenus()
463 Записывает в AttributeName значение InAttributes[0].GetName().ToString()
464 Вызывает OnChanged().Broadcast()
```

<a id="sym-1072792"></a>

## FFrontendFilter_Attributes::GetColor

Source/Editor/Persona/Private/SAnimationSequenceBrowser.cpp, строка 473 · function

```
FLinearColor FFrontendFilter_Attributes::GetColor() const
```

Возвращает результат FLinearColor с аргументами 0.6f, 0.0f, 0.2f, 1.0f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 473–476

```
475 Возвращает FLinearColor(0.6f, 0.0f, 0.2f, 1.0f)
```

<a id="sym-1072793"></a>

## FFrontendFilter_Attributes::PassesFilter

Source/Editor/Persona/Private/SAnimationSequenceBrowser.cpp, строка 479 · function

```
bool FFrontendFilter_Attributes::PassesFilter(FAssetFilterType InItem) const
```

AST · строки 479–507

```
481 Объявляет — FAssetData ItemAssetData;
482 Если (InItem.Legacy_TryGetAssetData(ItemAssetData))
484   Объявляет — const FString TagValue = ItemAssetData.GetTagValueRef<FString>(USkeleton::AttributeTag);
485   Если (!TagValue.IsEmpty())
488     Объявляет — FAnimationAttributeIdentifierArray AttributesIdentifierArray;
489     Вызывает FAnimationAttributeIdentifierArray::StaticStruct()->ImportText(*TagValue, &AttributesIdentifierArray, nullptr, PPF_None, GLog, FAnimationAttributeIdentifierArray::StaticStruct()->GetName())
491     Если (AttributeName.IsEmpty() && !AttributesIdentifierArray.AttributeIdentifiers.IsEmpty())
493       Возвращает true
496     Перебор — for (const FAnimationAttributeIdentifier& AttrId : AttributesIdentifierArray.AttributeIdentifiers)
498       Если (AttrId.GetName().ToString() == AttributeName)
500         Возвращает true
506 Возвращает false
```

<a id="sym-1072794"></a>

## FFrontendFilter_Curves::FFrontendFilter_Curves

Source/Editor/Persona/Private/SAnimationSequenceBrowser.cpp, строка 522 · function

```
FFrontendFilter_Curves::FFrontendFilter_Curves(TSharedPtr<FFrontendFilterCategory> InCategory,TSharedPtr<IEditableSkeleton> InEditableSkeleton)
```

AST · строки 522–525

```
523 Инициализирует — : FFrontendFilter(InCategory) , EditableSkeleton(InEditableSkeleton)
525 Пустое тело функции.
```

<a id="sym-1072795"></a>

## FFrontendFilter_Curves::GetName

Source/Editor/Persona/Private/SAnimationSequenceBrowser.cpp, строка 528 · function

```
FString FFrontendFilter_Curves::GetName() const
```

Возвращает результат TEXT с аргументами "CurveAssets". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 528–531

```
530 Возвращает TEXT("CurveAssets")
```

<a id="sym-1072796"></a>

## FFrontendFilter_Curves::GetDisplayName

Source/Editor/Persona/Private/SAnimationSequenceBrowser.cpp, строка 533 · function

```
FText FFrontendFilter_Curves::GetDisplayName() const
```

AST · строки 533–536

```
535 Возвращает CurveString.IsEmpty() ? LOCTEXT("FFrontendFilter_CurveAssetsEmpty", "Uses Curve...") : FText::Format(LOCTEXT("FFrontendFilter_CurveAssets", "Uses Curve: {0}"), FText::FromString(CurveString))
```

<a id="sym-1072797"></a>

## FFrontendFilter_Curves::GetToolTipText

Source/Editor/Persona/Private/SAnimationSequenceBrowser.cpp, строка 538 · function

```
FText FFrontendFilter_Curves::GetToolTipText() const
```

AST · строки 538–541

```
540 Возвращает CurveString.IsEmpty() ? LOCTEXT("FFrontendFilter_CurveAssetsEmptyTooltip", "Show assets that contains a (specified) curve") : FText::Format(LOCTEXT("FFrontendFilter_CurveAssetsTooltip", "Show assets that use curve '{0}'"), FText::FromString(CurveString))
```

<a id="sym-1072798"></a>

## FFrontendFilter_Curves::ModifyContextMenu

Source/Editor/Persona/Private/SAnimationSequenceBrowser.cpp, строка 543 · function

```
void FFrontendFilter_Curves::ModifyContextMenu(FMenuBuilder & MenuBuilder)
```

AST · строки 543–591

```
545 Вызывает MenuBuilder.BeginSection(TEXT("CurveSection"), LOCTEXT("CurveSectionHeading", "Choose Curve"))
547 Вызывает MenuBuilder.AddMenuEntry(LOCTEXT("AllCurveFilterName", "Any Animation Curve"), LOCTEXT("AllCurveFilterName_ToolTip", "Consider all Animation Curves, rather than a specific one, for filtering."), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([this]() { if (!CurveString.IsEmpty()) { CurveString.Empty(); } OnChanged().Broadcast(); }), FCanExecuteAction::CreateLambda([this]() { return !CurveString.IsEmpty(); }), FGetActionCheckState::CreateLambda([this]() { return CurveString.IsEmpty() ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; }) ), NAME_None, EUserInterfaceActionType::ToggleButton )
573 Объявляет — TSharedRef<SWidget> Widget = SNew(SBox) .HeightOverride(300.0f) .WidthOverride(200.0f) [ SNew(SAnimCurvePicker, &EditableSkeleton->GetSkeleton()) .OnCurvesPicked_Lambda([this](const TConstArrayView<FName> InCurveNames) { check(InCurveNames.Num() == 1); FSlateApplication::Get().DismissAllMenus(); CurveString = InCurveNames[0].ToString(); OnChanged().Broadcast(); }) ];
588 Вызывает MenuBuilder.AddWidget(Widget, FText(), true)
590 Вызывает MenuBuilder.EndSection()
```

<a id="sym-1072799"></a>

## FFrontendFilter_Curves::ModifyContextMenu::__anon382c860d0f02

Source/Editor/Persona/Private/SAnimationSequenceBrowser.cpp, строка 552 · function

```
FFrontendFilter_Curves::ModifyContextMenu::__anon382c860d0f02()
```

Лямбда AST · строки 552–559

```
551 Захват лямбды — [this]
553 Если (!CurveString.IsEmpty())
555   Вызывает CurveString.Empty()
558 Вызывает OnChanged().Broadcast()
```

<a id="sym-1072800"></a>

## FFrontendFilter_Curves::ModifyContextMenu::__anon382c860d1002

Source/Editor/Persona/Private/SAnimationSequenceBrowser.cpp, строка 561 · function

```
FFrontendFilter_Curves::ModifyContextMenu::__anon382c860d1002()
```

Лямбда AST · строки 561–563

```
560 Захват лямбды — [this]
562 Возвращает !CurveString.IsEmpty()
```

<a id="sym-1072801"></a>

## FFrontendFilter_Curves::ModifyContextMenu::__anon382c860d1102

Source/Editor/Persona/Private/SAnimationSequenceBrowser.cpp, строка 565 · function

```
FFrontendFilter_Curves::ModifyContextMenu::__anon382c860d1102()
```

Лямбда AST · строки 565–567

```
564 Захват лямбды — [this]
566 Возвращает CurveString.IsEmpty() ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-1072802"></a>

## FFrontendFilter_Curves::ModifyContextMenu::__anon382c860d1202

Source/Editor/Persona/Private/SAnimationSequenceBrowser.cpp, строка 580 · function

```
FFrontendFilter_Curves::ModifyContextMenu::__anon382c860d1202(const TConstArrayView<FName> InCurveNames)
```

Лямбда AST · строки 580–585

```
579 Захват лямбды — [this]
581 Вызывает check(InCurveNames.Num() == 1)
582 Вызывает FSlateApplication::Get().DismissAllMenus()
583 Записывает в CurveString значение InCurveNames[0].ToString()
584 Вызывает OnChanged().Broadcast()
```

<a id="sym-1072803"></a>

## FFrontendFilter_Curves::GetColor

Source/Editor/Persona/Private/SAnimationSequenceBrowser.cpp, строка 593 · function

```
FLinearColor FFrontendFilter_Curves::GetColor() const
```

Возвращает результат FLinearColor с аргументами 0.0f, 0.6f, 0.2f, 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 593–596

```
595 Возвращает FLinearColor(0.0f, 0.6f, 0.2f, 1)
```

<a id="sym-1072804"></a>

## FFrontendFilter_Curves::PassesFilter

Source/Editor/Persona/Private/SAnimationSequenceBrowser.cpp, строка 599 · function

```
bool FFrontendFilter_Curves::PassesFilter(FAssetFilterType InItem) const
```

AST · строки 599–628

```
601 Объявляет — FAssetData ItemAssetData;
602 Если (InItem.Legacy_TryGetAssetData(ItemAssetData))
604   Объявляет — const FString TagValue = ItemAssetData.GetTagValueRef<FString>(USkeleton::CurveNameTag);
605   Если (!TagValue.IsEmpty())
607     Если (!CurveString.IsEmpty())
610       Объявляет — TArray<FString> CurveValues;
611       Если (TagValue.ParseIntoArray(CurveValues, *USkeleton::CurveTagDelimiter, true) > 0)
613         Перебор — for (const FString& CurveValue : CurveValues)
615           Если (CurveValue == CurveString)
617             Возвращает true
623     Возвращает CurveString.IsEmpty()
627 Возвращает false
```

<a id="sym-1072805"></a>

## FFrontendFilter_Curves::SetCurveFilter

Source/Editor/Persona/Private/SAnimationSequenceBrowser.cpp, строка 630 · function

```
void FFrontendFilter_Curves::SetCurveFilter(const FName & InCurveFilter)
```

AST · строки 630–635

```
632 Записывает в CurveString значение InCurveFilter.ToString()
633 Вызывает OnChanged().Broadcast()
634 Вызывает SetActive(true)
```

<a id="sym-1072806"></a>

## FFrontendFilter_SoundWaves::FFrontendFilter_SoundWaves

Source/Editor/Persona/Private/SAnimationSequenceBrowser.cpp, строка 649 · function

```
FFrontendFilter_SoundWaves::FFrontendFilter_SoundWaves(TSharedPtr<FFrontendFilterCategory> InCategory)
```

AST · строки 649–649

```
649 Инициализирует — : FFrontendFilter(InCategory)
649 Пустое тело функции.
```

<a id="sym-1072807"></a>

## FFrontendFilter_SoundWaves::GetName

Source/Editor/Persona/Private/SAnimationSequenceBrowser.cpp, строка 652 · function

```
FString FFrontendFilter_SoundWaves::GetName() const
```

Возвращает результат TEXT с аргументами "ShowSoundWaves". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 652–652

```
652 Возвращает TEXT("ShowSoundWaves")
```

<a id="sym-1072808"></a>

## FFrontendFilter_SoundWaves::GetDisplayName

Source/Editor/Persona/Private/SAnimationSequenceBrowser.cpp, строка 653 · function

```
FText FFrontendFilter_SoundWaves::GetDisplayName() const
```

Возвращает результат LOCTEXT с аргументами "FFrontendFilter_SoundWaves", "Show Sound Waves". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 653–653

```
653 Возвращает LOCTEXT("FFrontendFilter_SoundWaves", "Show Sound Waves")
```

<a id="sym-1072809"></a>

## FFrontendFilter_SoundWaves::GetToolTipText

Source/Editor/Persona/Private/SAnimationSequenceBrowser.cpp, строка 654 · function

```
FText FFrontendFilter_SoundWaves::GetToolTipText() const
```

Возвращает результат LOCTEXT с аргументами "FFrontendFilter_SoundWavesToolTip", "Show sound waves.". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 654–654

```
654 Возвращает LOCTEXT("FFrontendFilter_SoundWavesToolTip", "Show sound waves.")
```

<a id="sym-1072810"></a>

## FFrontendFilter_SoundWaves::IsInverseFilter

Source/Editor/Persona/Private/SAnimationSequenceBrowser.cpp, строка 655 · function

```
bool FFrontendFilter_SoundWaves::IsInverseFilter() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 655–655

```
655 Возвращает true
```

<a id="sym-1072811"></a>

## FFrontendFilter_SoundWaves::PassesFilter

Source/Editor/Persona/Private/SAnimationSequenceBrowser.cpp, строка 658 · function

```
bool FFrontendFilter_SoundWaves::PassesFilter(FAssetFilterType InItem) const
```

AST · строки 658–666

```
660 Объявляет — FAssetData ItemAssetData;
661 Если (InItem.Legacy_TryGetAssetData(ItemAssetData))
663   Возвращает !ItemAssetData.IsInstanceOf(USoundWave::StaticClass())
665 Возвращает false
```

<a id="sym-1072812"></a>

## FFrontendFilter_Folder::FFrontendFilter_Folder

Source/Editor/Persona/Private/SAnimationSequenceBrowser.cpp, строка 673 · function

```
FFrontendFilter_Folder::FFrontendFilter_Folder(TSharedPtr<FFrontendFilterCategory> InCategory,int32 InFolderIndex,FSimpleDelegate InOnActiveStateChanged)
```

AST · строки 673–677

```
674 Инициализирует — : FFrontendFilter(InCategory) , FolderIndex(InFolderIndex) , OnActiveStateChanged(InOnActiveStateChanged)
677 Пустое тело функции.
```

<a id="sym-1072813"></a>

## FFrontendFilter_Folder::GetName

Source/Editor/Persona/Private/SAnimationSequenceBrowser.cpp, строка 680 · function

```
FString FFrontendFilter_Folder::GetName() const
```

AST · строки 680–683

```
682 Возвращает FString::Printf(TEXT("ShowFolder%d"), FolderIndex)
```

<a id="sym-1072814"></a>

## FFrontendFilter_Folder::GetDisplayName

Source/Editor/Persona/Private/SAnimationSequenceBrowser.cpp, строка 685 · function

```
FText FFrontendFilter_Folder::GetDisplayName() const
```

AST · строки 685–688

```
687 Возвращает Folder.IsEmpty() ? FText::Format(LOCTEXT("FolderFormatInvalid", "Show Specified Folder {0}"), FText::AsNumber(FolderIndex + 1)) : FText::Format(LOCTEXT("FolderFormatValid", "Folder: {0}"), FText::FromString(Folder))
```

<a id="sym-1072815"></a>

## FFrontendFilter_Folder::GetToolTipText

Source/Editor/Persona/Private/SAnimationSequenceBrowser.cpp, строка 690 · function

```
FText FFrontendFilter_Folder::GetToolTipText() const
```

AST · строки 690–693

```
692 Возвращает Folder.IsEmpty() ? LOCTEXT("FFrontendFilter_FolderToolTip", "Show assets in a specified folder") : FText::Format(LOCTEXT("FolderFormatValidToolTip", "Show assets in folder: {0}"), FText::FromString(Folder))
```

<a id="sym-1072816"></a>

## FFrontendFilter_Folder::GetColor

Source/Editor/Persona/Private/SAnimationSequenceBrowser.cpp, строка 695 · function

```
FLinearColor FFrontendFilter_Folder::GetColor() const
```

Возвращает результат FLinearColor с аргументами 0.6f, 0.6f, 0.0f, 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 695–698

```
697 Возвращает FLinearColor(0.6f, 0.6f, 0.0f, 1)
```

<a id="sym-1072817"></a>

## FFrontendFilter_Folder::ModifyContextMenu

Source/Editor/Persona/Private/SAnimationSequenceBrowser.cpp, строка 700 · function

```
void FFrontendFilter_Folder::ModifyContextMenu(FMenuBuilder & MenuBuilder)
```

AST · строки 700–726

```
702 Вызывает MenuBuilder.BeginSection(TEXT("FolderSection"), LOCTEXT("FolderSectionHeading", "Choose Folder"))
704 Объявляет — FContentBrowserModule& ContentBrowserModule = FModuleManager::Get().LoadModuleChecked<FContentBrowserModule>("ContentBrowser");
705 Объявляет — FPathPickerConfig PathPickerConfig;
706 Записывает в PathPickerConfig.DefaultPath значение Folder
707 Записывает в PathPickerConfig.bAllowContextMenu значение false
708 Записывает в PathPickerConfig.OnPathSelected значение FOnPathSelected::CreateLambda([this](const FString& InPath) { Folder = InPath; FSlateApplication::Get().DismissAllMenus(); OnActiveStateChanged.ExecuteIfBound(); })
715 Объявляет — TSharedRef<SWidget> FolderWidget = SNew(SBox) .HeightOverride(300.0f) .WidthOverride(200.0f) [ ContentBrowserModule.Get().CreatePathPicker(PathPickerConfig) ];
723 Вызывает MenuBuilder.AddWidget(FolderWidget, FText(), true)
725 Вызывает MenuBuilder.EndSection()
```

<a id="sym-1072818"></a>

## FFrontendFilter_Folder::ModifyContextMenu::__anon382c860d1302

Source/Editor/Persona/Private/SAnimationSequenceBrowser.cpp, строка 709 · function

```
FFrontendFilter_Folder::ModifyContextMenu::__anon382c860d1302(const FString& InPath)
```

Лямбда AST · строки 709–713

```
708 Захват лямбды — [this]
710 Записывает в Folder значение InPath
711 Вызывает FSlateApplication::Get().DismissAllMenus()
712 Вызывает OnActiveStateChanged.ExecuteIfBound()
```

<a id="sym-1072819"></a>

## FFrontendFilter_Folder::SaveSettings

Source/Editor/Persona/Private/SAnimationSequenceBrowser.cpp, строка 728 · function

```
void FFrontendFilter_Folder::SaveSettings(const FString & IniFilename,const FString & IniSection,const FString & SettingsString) const
```

AST · строки 728–731

```
730 Вызывает GConfig->SetString(*IniSection, *(SettingsString + TEXT(".Folder")), *Folder, IniFilename)
```

<a id="sym-1072820"></a>

## FFrontendFilter_Folder::LoadSettings

Source/Editor/Persona/Private/SAnimationSequenceBrowser.cpp, строка 733 · function

```
void FFrontendFilter_Folder::LoadSettings(const FString & IniFilename,const FString & IniSection,const FString & SettingsString)
```

AST · строки 733–736

```
735 Вызывает GConfig->GetString(*IniSection, *(SettingsString + TEXT(".Folder")), Folder, IniFilename)
```

<a id="sym-1072821"></a>

## FFrontendFilter_Folder::PassesFilter

Source/Editor/Persona/Private/SAnimationSequenceBrowser.cpp, строка 738 · function

```
bool FFrontendFilter_Folder::PassesFilter(FAssetFilterType InItem) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 738–742

```
741 Возвращает true
```

<a id="sym-1072822"></a>

## FFrontendFilter_Folder::ActiveStateChanged

Source/Editor/Persona/Private/SAnimationSequenceBrowser.cpp, строка 744 · function

```
void FFrontendFilter_Folder::ActiveStateChanged(bool bEnable)
```

AST · строки 744–748

```
746 Записывает в bEnabled значение bEnable
747 Вызывает OnActiveStateChanged.ExecuteIfBound()
```

<a id="sym-1072823"></a>

## SAnimationSequenceBrowser::~SAnimationSequenceBrowser

Source/Editor/Persona/Private/SAnimationSequenceBrowser.cpp, строка 768 · function

```
SAnimationSequenceBrowser::~SAnimationSequenceBrowser()
```

AST · строки 768–782

```
770 Если (PreviewComponent)
772   Цикл — for(int32 ComponentIdx = PreviewComponent->GetAttachChildren().Num() - 1 ; ComponentIdx >= 0 ; --ComponentIdx)
774     Объявляет — USceneComponent* Component = PreviewComponent->GetAttachChildren()[ComponentIdx];
775     Если (Component)
777       Вызывает CleanupPreviewSceneComponent(Component)
780   Вызывает check(PreviewComponent->GetAttachChildren().Num() == 0)
```

<a id="sym-1072824"></a>

## SAnimationSequenceBrowser::OnRequestOpenAssets

Source/Editor/Persona/Private/SAnimationSequenceBrowser.cpp, строка 784 · function

```
void SAnimationSequenceBrowser::OnRequestOpenAssets(const TArray<FAssetData> & SelectedAssets,bool bFromHistory)
```

AST · строки 784–790

```
786 Если (SelectedAssets.Num() == 1)
788   Вызывает OnRequestOpenAsset(SelectedAssets[0], bFromHistory)
```

<a id="sym-1072825"></a>

## SAnimationSequenceBrowser::OnRequestOpenAsset

Source/Editor/Persona/Private/SAnimationSequenceBrowser.cpp, строка 792 · function

```
void SAnimationSequenceBrowser::OnRequestOpenAsset(const FAssetData & AssetData,bool bFromHistory)
```

AST · строки 792–817

```
794 Если (UObject* RawAsset = AssetData.GetAsset())
796   Если (UAnimationAsset* AnimationAsset = Cast<UAnimationAsset>(RawAsset))
798     Если (FSlateApplication::Get().GetModifierKeys().IsShiftDown())
800       Объявляет — IAnimationEditorModule& AnimationEditorModule = FModuleManager::LoadModuleChecked<IAnimationEditorModule>("AnimationEditor");
801       Вызывает AnimationEditorModule.CreateAnimationEditor(EToolkitMode::Standalone, nullptr, AnimationAsset)
803     Иначе
805       Если (!bFromHistory)
807         Вызывает AddAssetToHistory(AssetData)
809       Вызывает OnOpenNewAsset.ExecuteIfBound(AnimationAsset)
812   Иначе
812     Если (USoundWave* SoundWave = Cast<USoundWave>(RawAsset))
814       Вызывает PlayPreviewAudio(SoundWave)
```

<a id="sym-1072826"></a>

## SAnimationSequenceBrowser::OnGetAssetContextMenu

Source/Editor/Persona/Private/SAnimationSequenceBrowser.cpp, строка 819 · function

```
TSharedPtr<SWidget> SAnimationSequenceBrowser::OnGetAssetContextMenu(const TArray<FAssetData> & SelectedAssets)
```

AST · строки 819–979

```
821 Объявляет — UToolMenus* ToolMenus = UToolMenus::Get();
822 Объявляет — const FName SequenceBrowserContextMenuName = "AnimationSequenceBrowser.SequenceContextMenu";
823 Если (!ToolMenus->IsMenuRegistered(SequenceBrowserContextMenuName))
825   Вызывает ToolMenus->RegisterMenu(SequenceBrowserContextMenuName)
827 Объявляет — UToolMenu* Menu = ToolMenus->FindMenu(SequenceBrowserContextMenuName);
829 Вызывает Menu->AddDynamicSection("SequenceContextMenuDynamic", FNewToolMenuDelegate::CreateLambda([this, SelectedAssets](UToolMenu* InMenu) { bool bHasSelectedAnimSequence = false; bool bHasSelectedAnimAsset = false; if (SelectedAssets.Num()) { for (auto Iter = SelectedAssets.CreateConstIterator(); Iter; ++Iter) { UObject* Asset = Iter->GetAsset(); if (Cast<UAnimSequence>(Asset)) { bHasSelectedAnimSequence = true; } if (Cast<UAnimationAsset>(Asset)) { bHasSelectedAnimAsset = true; } } } if (bHasSelectedAnimSequence) { FToolMenuSection& Section = InMenu->AddSection("SequenceOptions", LOCTEXT("AssetHeading", "Asset")); Section.AddMenuEntry("ApplyCompression", LOCTEXT("ApplyCompression", "Apply Compression"), LOCTEXT("ApplyCompression_ToolTip", "Apply a compression scheme from the options given to the selected animations"), FSlateIcon(), FUIAction( FExecuteAction::CreateSP(this, &SAnimationSequenceBrowser::OnApplyCompression, SelectedAssets), FCanExecuteAction() ) ); Section.AddMenuEntry("ExportAnimationsToFBX", LOCTEXT("ExportAnimationsToFBX", "Export to FBX"), LOCTEXT("ExportAnimationsToFBX_ToolTip", "Export Animation(s) To FBX"), FSlateIcon(), FUIAction( FExecuteAction::CreateSP(this, &SAnimationSequenceBrowser::OnExportToFBX, SelectedAssets), FCanExecuteAction() ) ); Section.AddMenuEntry("AddLoopingInterpolation", LOCTEXT("AddLoopingInterpolation", "Add Looping Interpolation"), LOCTEXT("AddLoopingInterpolation_ToolTip", "Add an extra frame at the end of the animation to create better looping"), FSlateIcon(), FUIAction( FExecuteAction::CreateSP(this, &SAnimationSequenceBrowser::OnAddLoopingInterpolation, SelectedAssets), FCanExecuteAction() ) ); Section.AddMenuEntry("ReimportAnimation", LOCTEXT("ReimportAnimation", "Reimport Animation"), LOCTEXT("ReimportAnimation_ToolTip", "Reimport current animation."), FSlateIcon(), FUIAction( FExecuteAction::CreateSP(this, &SAnimationSequenceBrowser::OnReimportAnimation, SelectedAssets), FCanExecuteAction() ) ); } if (SelectedAssets.Num() == 1 && SelectedAssets[0].IsInstanceOf(USoundWave::StaticClass())) { FToolMenuSection& Section = InMenu->AddSection("SequenceAudioOptions", LOCTEXT("AssetHeading", "Asset")); Section.AddMenuEntry("PlayAudio", LOCTEXT("PlayAudio", "Play Audio"), LOCTEXT("PlayAudio_ToolTip", "Play this audio asset as a preview"), FSlateIcon(), FUIAction( FExecuteAction::CreateSP(this, &SAnimationSequenceBrowser::HandlePlayAudio, SelectedAssets[0]), FCanExecuteAction() ) ); UAudioComponent* AudioComponent = PersonaToolkitPtr.Pin()->GetPreviewScene()->GetActor()->FindComponentByClass<UAudioComponent>(); if (AudioComponent) { if (AudioComponent->IsPlaying()) { Section.AddMenuEntry("StopAudio", LOCTEXT("StopAudio", "Stop Audio"), LOCTEXT("StopAudio_ToolTip", "Stop the currently playing preview audio"), FSlateIcon(), FUIAction( FExecuteAction::CreateSP(this, &SAnimationSequenceBrowser::HandleStopAudio), FCanExecuteAction() ) ); } } } { FToolMenuSection& Section = InMenu->FindOrAddSection("SequenceOptions", LOCTEXT("AssetHeading", "Asset")); Section.AddMenuEntry("SetCurrentPreviewMesh", LOCTEXT("SetCurrentPreviewMesh", "Set Current Preview Mesh"), LOCTEXT("SetCurrentPreviewMesh_ToolTip", "Set current preview mesh to be used when previewed by this asset. This only applies when you open Persona using this asset."), FSlateIcon(), FUIAction( FExecuteAction::CreateSP(this, &SAnimationSequenceBrowser::OnSetCurrentPreviewMesh, SelectedAssets), FCanExecuteAction() ) ); } { FToolMenuSection& Section = InMenu->AddSection("SequenceGeneralOptions", LOCTEXT("AnimationSequenceGeneralOptions", "Options")); Section.AddMenuEntry("SaveSelectedAssets", LOCTEXT("SaveSelectedAssets", "Save"), LOCTEXT("SaveSelectedAssets_ToolTip", "Save the selected assets"), FSlateIcon(FAppStyle::GetAppStyleSetName(), "Level.SaveIcon16x"), FUIAction( FExecuteAction::CreateSP(this, &SAnimationSequenceBrowser::SaveSelectedAssets, SelectedAssets), FCanExecuteAction::CreateSP(this, &SAnimationSequenceBrowser::CanSaveSelectedAssets, SelectedAssets) )); Section.AddMenuEntry("OpenSequenceInNewWindow", LOCTEXT("AnimSequenceBase_OpenInNewWindow", "Open In New Window"), LOCTEXT("AnimSequenceBase_OpenInNewWindowTooltip", "Will always open asset in a new window, and not re-use existing window. (Shift+Double-Click)"), FSlateIcon(FAppStyle::GetAppStyleSetName(), "ContentBrowser.AssetActions.OpenInExternalEditor"), FUIAction( FExecuteAction::CreateSP(this, &SAnimationSequenceBrowser::OpenInNewWindow, SelectedAssets), FCanExecuteAction() )); Section.AddMenuEntry(FGlobalEditorCommonCommands::Get().FindInContentBrowser); } }))
965 Объявляет — UAnimationSequenceBrowserContextMenuContext* ContextObject = NewObject<UAnimationSequenceBrowserContextMenuContext>();
966 Записывает в ContextObject->OwningAnimSequenceBrowser значение SharedThis(this)
967 Вызывает ContextObject->SelectedObjects.Reset()
968 Цикл — for (auto Iter = SelectedAssets.CreateConstIterator(); Iter; ++Iter)
970   Объявляет — UObject* Asset = Iter->GetAsset();
971   Если (Asset != nullptr)
973     Вызывает ContextObject->SelectedObjects.Add(Asset)
977 Объявляет — FToolMenuContext MenuContext(Commands, nullptr, ContextObject);
978 Возвращает ToolMenus->GenerateWidget(SequenceBrowserContextMenuName, MenuContext)
```

<a id="sym-1072827"></a>

## SAnimationSequenceBrowser::OnGetAssetContextMenu::__anon382c860d1402

Source/Editor/Persona/Private/SAnimationSequenceBrowser.cpp, строка 830 · function

```
SAnimationSequenceBrowser::OnGetAssetContextMenu::__anon382c860d1402(UToolMenu* InMenu)
```

Лямбда AST · строки 830–963

```
829 Захват лямбды — [this, SelectedAssets]
831 Объявляет — bool bHasSelectedAnimSequence = false;
832 Объявляет — bool bHasSelectedAnimAsset = false;
833 Если (SelectedAssets.Num())
835   Цикл — for (auto Iter = SelectedAssets.CreateConstIterator(); Iter; ++Iter)
837     Объявляет — UObject* Asset = Iter->GetAsset();
838     Если (Cast<UAnimSequence>(Asset))
840       Записывает в bHasSelectedAnimSequence значение true
842     Если (Cast<UAnimationAsset>(Asset))
844       Записывает в bHasSelectedAnimAsset значение true
849 Если (bHasSelectedAnimSequence)
851   Объявляет — FToolMenuSection& Section = InMenu->AddSection("SequenceOptions", LOCTEXT("AssetHeading", "Asset"));
853   Вызывает Section.AddMenuEntry("ApplyCompression", LOCTEXT("ApplyCompression", "Apply Compression"), LOCTEXT("ApplyCompression_ToolTip", "Apply a compression scheme from the options given to the selected animations"), FSlateIcon(), FUIAction( FExecuteAction::CreateSP(this, &SAnimationSequenceBrowser::OnApplyCompression, SelectedAssets), FCanExecuteAction() ) )
863   Вызывает Section.AddMenuEntry("ExportAnimationsToFBX", LOCTEXT("ExportAnimationsToFBX", "Export to FBX"), LOCTEXT("ExportAnimationsToFBX_ToolTip", "Export Animation(s) To FBX"), FSlateIcon(), FUIAction( FExecuteAction::CreateSP(this, &SAnimationSequenceBrowser::OnExportToFBX, SelectedAssets), FCanExecuteAction() ) )
873   Вызывает Section.AddMenuEntry("AddLoopingInterpolation", LOCTEXT("AddLoopingInterpolation", "Add Looping Interpolation"), LOCTEXT("AddLoopingInterpolation_ToolTip", "Add an extra frame at the end of the animation to create better looping"), FSlateIcon(), FUIAction( FExecuteAction::CreateSP(this, &SAnimationSequenceBrowser::OnAddLoopingInterpolation, SelectedAssets), FCanExecuteAction() ) )
883   Вызывает Section.AddMenuEntry("ReimportAnimation", LOCTEXT("ReimportAnimation", "Reimport Animation"), LOCTEXT("ReimportAnimation_ToolTip", "Reimport current animation."), FSlateIcon(), FUIAction( FExecuteAction::CreateSP(this, &SAnimationSequenceBrowser::OnReimportAnimation, SelectedAssets), FCanExecuteAction() ) )
894 Если (SelectedAssets.Num() == 1 && SelectedAssets[0].IsInstanceOf(USoundWave::StaticClass()))
896   Объявляет — FToolMenuSection& Section = InMenu->AddSection("SequenceAudioOptions", LOCTEXT("AssetHeading", "Asset"));
898   Вызывает Section.AddMenuEntry("PlayAudio", LOCTEXT("PlayAudio", "Play Audio"), LOCTEXT("PlayAudio_ToolTip", "Play this audio asset as a preview"), FSlateIcon(), FUIAction( FExecuteAction::CreateSP(this, &SAnimationSequenceBrowser::HandlePlayAudio, SelectedAssets[0]), FCanExecuteAction() ) )
908   Объявляет — UAudioComponent* AudioComponent = PersonaToolkitPtr.Pin()->GetPreviewScene()->GetActor()->FindComponentByClass<UAudioComponent>();
909   Если (AudioComponent)
911     Если (AudioComponent->IsPlaying())
913       Вызывает Section.AddMenuEntry("StopAudio", LOCTEXT("StopAudio", "Stop Audio"), LOCTEXT("StopAudio_ToolTip", "Stop the currently playing preview audio"), FSlateIcon(), FUIAction( FExecuteAction::CreateSP(this, &SAnimationSequenceBrowser::HandleStopAudio), FCanExecuteAction() ) )
927 Объявляет — FToolMenuSection& Section = InMenu->FindOrAddSection("SequenceOptions", LOCTEXT("AssetHeading", "Asset"));
929 Вызывает Section.AddMenuEntry("SetCurrentPreviewMesh", LOCTEXT("SetCurrentPreviewMesh", "Set Current Preview Mesh"), LOCTEXT("SetCurrentPreviewMesh_ToolTip", "Set current preview mesh to be used when previewed by this asset. This only applies when you open Persona using this asset."), FSlateIcon(), FUIAction( FExecuteAction::CreateSP(this, &SAnimationSequenceBrowser::OnSetCurrentPreviewMesh, SelectedAssets), FCanExecuteAction() ) )
941 Объявляет — FToolMenuSection& Section = InMenu->AddSection("SequenceGeneralOptions", LOCTEXT("AnimationSequenceGeneralOptions", "Options"));
943 Вызывает Section.AddMenuEntry("SaveSelectedAssets", LOCTEXT("SaveSelectedAssets", "Save"), LOCTEXT("SaveSelectedAssets_ToolTip", "Save the selected assets"), FSlateIcon(FAppStyle::GetAppStyleSetName(), "Level.SaveIcon16x"), FUIAction( FExecuteAction::CreateSP(this, &SAnimationSequenceBrowser::SaveSelectedAssets, SelectedAssets), FCanExecuteAction::CreateSP(this, &SAnimationSequenceBrowser::CanSaveSelectedAssets, SelectedAssets) ))
952 Вызывает Section.AddMenuEntry("OpenSequenceInNewWindow", LOCTEXT("AnimSequenceBase_OpenInNewWindow", "Open In New Window"), LOCTEXT("AnimSequenceBase_OpenInNewWindowTooltip", "Will always open asset in a new window, and not re-use existing window. (Shift+Double-Click)"), FSlateIcon(FAppStyle::GetAppStyleSetName(), "ContentBrowser.AssetActions.OpenInExternalEditor"), FUIAction( FExecuteAction::CreateSP(this, &SAnimationSequenceBrowser::OpenInNewWindow, SelectedAssets), FCanExecuteAction() ))
961 Вызывает Section.AddMenuEntry(FGlobalEditorCommonCommands::Get().FindInContentBrowser)
```

<a id="sym-1072828"></a>

## SAnimationSequenceBrowser::OpenInNewWindow

Source/Editor/Persona/Private/SAnimationSequenceBrowser.cpp, строка 981 · function

```
void SAnimationSequenceBrowser::OpenInNewWindow(TArray<FAssetData> AnimationAssets)
```

AST · строки 981–993

```
983 Цикл — for (auto Iter = AnimationAssets.CreateConstIterator(); Iter; ++Iter)
985   Объявляет — UObject* Asset = Iter->GetAsset();
986   Объявляет — UAnimationAsset* AnimationAsset = Cast<UAnimationAsset>(Asset);
987   Если (AnimationAsset)
989     Объявляет — IAnimationEditorModule& AnimationEditorModule = FModuleManager::LoadModuleChecked<IAnimationEditorModule>("AnimationEditor");
990     Вызывает AnimationEditorModule.CreateAnimationEditor(EToolkitMode::Standalone, nullptr, AnimationAsset)
```

<a id="sym-1072829"></a>

## SAnimationSequenceBrowser::FindInContentBrowser

Source/Editor/Persona/Private/SAnimationSequenceBrowser.cpp, строка 995 · function

```
void SAnimationSequenceBrowser::FindInContentBrowser()
```

AST · строки 995–1003

```
997 Объявляет — TArray<FAssetData> CurrentSelection = GetCurrentSelectionDelegate.Execute();
998 Если (CurrentSelection.Num() > 0)
1000   Объявляет — FContentBrowserModule& ContentBrowserModule = FModuleManager::Get().LoadModuleChecked<FContentBrowserModule>("ContentBrowser");
1001   Вызывает ContentBrowserModule.Get().SyncBrowserToAssets(CurrentSelection)
```

<a id="sym-1072830"></a>

## SAnimationSequenceBrowser::CanFindInContentBrowser

Source/Editor/Persona/Private/SAnimationSequenceBrowser.cpp, строка 1005 · function

```
bool SAnimationSequenceBrowser::CanFindInContentBrowser() const
```

AST · строки 1005–1009

```
1007 Объявляет — TArray<FAssetData> CurrentSelection = GetCurrentSelectionDelegate.Execute();
1008 Возвращает CurrentSelection.Num() > 0
```

<a id="sym-1072831"></a>

## SAnimationSequenceBrowser::GetSelectedPackages

Source/Editor/Persona/Private/SAnimationSequenceBrowser.cpp, строка 1011 · function

```
void SAnimationSequenceBrowser::GetSelectedPackages(const TArray<FAssetData> & Assets,TArray<UPackage * > & OutPackages) const
```

AST · строки 1011–1022

```
1013 Цикл — for (int32 AssetIdx = 0; AssetIdx < Assets.Num(); ++AssetIdx)
1015   Объявляет — UPackage* Package = FindPackage(nullptr, *Assets[AssetIdx].PackageName.ToString());
1017   Если ( Package )
1019     Вызывает OutPackages.Add(Package)
```

<a id="sym-1072832"></a>

## SAnimationSequenceBrowser::SaveSelectedAssets

Source/Editor/Persona/Private/SAnimationSequenceBrowser.cpp, строка 1024 · function

```
void SAnimationSequenceBrowser::SaveSelectedAssets(TArray<FAssetData> ObjectsToSave) const
```

AST · строки 1024–1032

```
1026 Объявляет — TArray<UPackage*> PackagesToSave;
1027 Вызывает GetSelectedPackages(ObjectsToSave, PackagesToSave)
1029 Объявляет — const bool bCheckDirty = false;
1030 Объявляет — const bool bPromptToSave = false;
1031 Объявляет — const FEditorFileUtils::EPromptReturnCode Return = FEditorFileUtils::PromptForCheckoutAndSave(PackagesToSave, bCheckDirty, bPromptToSave);
```

<a id="sym-1072833"></a>

## SAnimationSequenceBrowser::CanSaveSelectedAssets

Source/Editor/Persona/Private/SAnimationSequenceBrowser.cpp, строка 1034 · function

```
bool SAnimationSequenceBrowser::CanSaveSelectedAssets(TArray<FAssetData> ObjectsToSave) const
```

AST · строки 1034–1040

```
1036 Объявляет — TArray<UPackage*> Packages;
1037 Вызывает GetSelectedPackages(ObjectsToSave, Packages)
1039 Возвращает Packages.Num() > 0
```

<a id="sym-1072834"></a>

## SAnimationSequenceBrowser::OnApplyCompression

Source/Editor/Persona/Private/SAnimationSequenceBrowser.cpp, строка 1042 · function

```
void SAnimationSequenceBrowser::OnApplyCompression(TArray<FAssetData> SelectedAssets)
```

AST · строки 1042–1058

```
1044 Если ( SelectedAssets.Num() > 0 )
1046   Объявляет — TArray<TWeakObjectPtr<UAnimSequence>> AnimSequences;
1047   Перебор — for(const FAssetData& Asset : SelectedAssets)
1049     Если (UAnimSequence* AnimSequence = Cast<UAnimSequence>(Asset.GetAsset()) )
1051       Вызывает AnimSequences.Add( MakeWeakObjectPtr(AnimSequence) )
1055   Объявляет — FPersonaModule& PersonaModule = FModuleManager::GetModuleChecked<FPersonaModule>("Persona");
1056   Вызывает PersonaModule.ApplyCompression(AnimSequences, true)
```

<a id="sym-1072835"></a>

## SAnimationSequenceBrowser::OnExportToFBX

Source/Editor/Persona/Private/SAnimationSequenceBrowser.cpp, строка 1060 · function

```
void SAnimationSequenceBrowser::OnExportToFBX(TArray<FAssetData> SelectedAssets)
```

AST · строки 1060–1077

```
1062 Если (SelectedAssets.Num() > 0)
1064   Объявляет — TArray<TWeakObjectPtr<UAnimSequence>> AnimSequences;
1065   Перебор — for(const FAssetData& Asset : SelectedAssets)
1067     Если (UAnimSequence* AnimSequence = Cast<UAnimSequence>(Asset.GetAsset()))
1070       Вызывает AnimSequences.Add(MakeWeakObjectPtr(AnimSequence))
1074   Объявляет — FPersonaModule& PersonaModule = FModuleManager::GetModuleChecked<FPersonaModule>("Persona");
1075   Вызывает PersonaModule.ExportToFBX(AnimSequences, PersonaToolkitPtr.Pin()->GetPreviewScene()->GetPreviewMeshComponent()->GetSkeletalMeshAsset())
```

<a id="sym-1072836"></a>

## SAnimationSequenceBrowser::OnSetCurrentPreviewMesh

Source/Editor/Persona/Private/SAnimationSequenceBrowser.cpp, строка 1079 · function

```
void SAnimationSequenceBrowser::OnSetCurrentPreviewMesh(TArray<FAssetData> SelectedAssets)
```

AST · строки 1079–1096

```
1081 Если (SelectedAssets.Num() > 0)
1083   Объявляет — USkeletalMesh* PreviewMesh = PersonaToolkitPtr.Pin()->GetPreviewScene()->GetPreviewMeshComponent()->GetSkeletalMeshAsset();
1084   Если (PreviewMesh)
1086     Цикл — for(auto Iter = SelectedAssets.CreateIterator(); Iter; ++Iter)
1088       Объявляет — UAnimationAsset * AnimAsset = Cast<UAnimationAsset>(Iter->GetAsset());
1089       Если (AnimAsset)
1091         Вызывает AnimAsset->SetPreviewMesh(PreviewMesh)
```

<a id="sym-1072837"></a>

## SAnimationSequenceBrowser::OnAddLoopingInterpolation

Source/Editor/Persona/Private/SAnimationSequenceBrowser.cpp, строка 1098 · function

```
void SAnimationSequenceBrowser::OnAddLoopingInterpolation(TArray<FAssetData> SelectedAssets)
```

AST · строки 1098–1115

```
1100 Если (SelectedAssets.Num() > 0)
1102   Объявляет — TArray<TWeakObjectPtr<UAnimSequence>> AnimSequences;
1103   Перебор — for(const FAssetData& Asset : SelectedAssets)
1105     Если (UAnimSequence* AnimSequence = Cast<UAnimSequence>(Asset.GetAsset()))
1108       Вызывает AnimSequences.Add(MakeWeakObjectPtr(AnimSequence))
1112   Объявляет — FPersonaModule& PersonaModule = FModuleManager::GetModuleChecked<FPersonaModule>("Persona");
1113   Вызывает PersonaModule.AddLoopingInterpolation(AnimSequences)
```

<a id="sym-1072838"></a>

## SAnimationSequenceBrowser::OnReimportAnimation

Source/Editor/Persona/Private/SAnimationSequenceBrowser.cpp, строка 1117 · function

```
void SAnimationSequenceBrowser::OnReimportAnimation(TArray<FAssetData> SelectedAssets)
```

AST · строки 1117–1131

```
1119 Если (SelectedAssets.Num() > 0)
1121   Объявляет — TArray<UObject *> CopyOfSelectedAssets;
1122   Цикл — for (auto Iter = SelectedAssets.CreateIterator(); Iter; ++Iter)
1124     Если (UAnimSequence* AnimSequence = Cast<UAnimSequence>(Iter->GetAsset()))
1126       Вызывает CopyOfSelectedAssets.Add(AnimSequence)
1129   Вызывает FReimportManager::Instance()->ValidateAllSourceFileAndReimport(CopyOfSelectedAssets)
```

<a id="sym-1072839"></a>

## SAnimationSequenceBrowser::CanShowColumnForAssetRegistryTag

Source/Editor/Persona/Private/SAnimationSequenceBrowser.cpp, строка 1133 · function

```
bool SAnimationSequenceBrowser::CanShowColumnForAssetRegistryTag(FName AssetType,FName TagName) const
```

AST · строки 1133–1136

```
1135 Возвращает !AssetRegistryTagsToIgnore.Contains(TagName)
```

<a id="sym-1072840"></a>

## SAnimationSequenceBrowser::Construct

Source/Editor/Persona/Private/SAnimationSequenceBrowser.cpp, строка 1138 · function

```
void SAnimationSequenceBrowser::Construct(const FArguments & InArgs,const TSharedRef<IPersonaToolkit> & InPersonaToolkit)
```

AST с фрагментами · строки 1138–1334

```
1140 Записывает в PersonaToolkitPtr значение InPersonaToolkit
1141 Записывает в OnOpenNewAsset значение InArgs._OnOpenNewAsset
1142 Записывает в bShowHistory значение InArgs._ShowHistory
1144 Записывает в Commands значение MakeShareable(new FUICommandList())
1145 Вызывает Commands->MapAction(FGlobalEditorCommonCommands::Get().FindInContentBrowser, FUIAction( FExecuteAction::CreateSP(this, &SAnimationSequenceBrowser::FindInContentBrowser), FCanExecuteAction::CreateSP(this, &SAnimationSequenceBrowser::CanFindInContentBrowser) ))
1150 Записывает в CurrentAssetHistoryIndex значение INDEX_NONE
1151 Записывает в bTriedToCacheOrginalAsset значение false
1153 Записывает в bIsActiveTimerRegistered значение false
1155 Объявляет — FContentBrowserModule& ContentBrowserModule = FModuleManager::Get().LoadModuleChecked<FContentBrowserModule>(TEXT("ContentBrowser"));
1157 Вызывает CreateAssetTooltipResources()
1160 Записывает в Filter.bRecursiveClasses значение true
1161 Вызывает Filter.ClassPaths.Add(UAnimationAsset::StaticClass()->GetClassPathName())
1162 Вызывает Filter.ClassPaths.Add(USoundWave::StaticClass()->GetClassPathName())
1164 Объявляет — FAssetPickerConfig Config;
1165 Записывает в Config.Filter значение Filter
1166 Записывает в Config.InitialAssetViewType значение EAssetViewType::Column
1167 Записывает в Config.bAddFilterUI значение true
1168 Записывает в Config.bShowPathInColumnView значение true
1169 Записывает в Config.bSortByPathInColumnView значение true
1172 Записывает в Config.OnAssetDoubleClicked значение FOnAssetDoubleClicked::CreateSP(this, &SAnimationSequenceBrowser::OnRequestOpenAsset, false)
1173 Записывает в Config.OnGetAssetContextMenu значение FOnGetAssetContextMenu::CreateSP(this, &SAnimationSequenceBrowser::OnGetAssetContextMenu)
1174 Записывает в Config.OnAssetTagWantsToBeDisplayed значение FOnShouldDisplayAssetTag::CreateSP(this, &SAnimationSequenceBrowser::CanShowColumnForAssetRegistryTag)
1175 Записывает в Config.OnAssetEnterPressed значение FOnAssetEnterPressed::CreateSP(this, &SAnimationSequenceBrowser::OnRequestOpenAssets, false)
1176 Вызывает Config.SyncToAssetsDelegates.Add(&SyncToAssetsDelegate)
1177 Записывает в Config.OnShouldFilterAsset значение FOnShouldFilterAsset::CreateSP(this, &SAnimationSequenceBrowser::HandleFilterAsset)
1178 Вызывает Config.GetCurrentSelectionDelegates.Add(&GetCurrentSelectionDelegate)
1179 Вызывает Config.SetFilterDelegates.Add(&SetFilterDelegate)
1180 Записывает в Config.bFocusSearchBoxWhenOpened значение false
1181 Записывает в Config.DefaultFilterMenuExpansion значение EAssetTypeCategories::Animation
1183 Записывает в Config.SaveSettingsName значение SettingsIniSection
1185 Объявляет — TSharedPtr<FFrontendFilterCategory> AnimCategory = MakeShareable( new FFrontendFilterCategory(LOCTEXT("ExtraAnimationFilters", "Anim Filters"), LOCTEXT("ExtraAnimationFiltersTooltip", "Filter assets by all filters in this category.")) );
1186 Вызывает Config.ExtraFrontendFilters.Add( MakeShareable(new FFrontendFilter_AdditiveAnimAssets(AnimCategory)) )
1187 Объявляет — TSharedPtr<FFrontendFilterCategory> AudioCategory = MakeShareable(new FFrontendFilterCategory(LOCTEXT("AudioFilters", "Audio Filters"), LOCTEXT("AudioFiltersTooltip", "Filter audio assets.")));
1188 Вызывает Config.ExtraFrontendFilters.Add( MakeShareable(new FFrontendFilter_SoundWaves(AudioCategory)) )
1189 Объявляет — TSharedPtr<FFrontendFilterCategory> FolderCategory = MakeShareable(new FFrontendFilterCategory(LOCTEXT("FolderFilters", "Folder Filters"), LOCTEXT("FolderFiltersTooltip", "Filter by folders.")));
1190 Объявляет — const uint32 NumFilters = GetDefault<UPersonaOptions>()->NumFolderFiltersInAssetBrowser;
1191 Цикл — for(uint32 FilterIndex = 0; FilterIndex < NumFilters; ++FilterIndex)
1193   Объявляет — TSharedRef<FFrontendFilter_Folder> FolderFilter = MakeShared<FFrontendFilter_Folder>(FolderCategory, FilterIndex, FSimpleDelegate::CreateLambda([this]() { Filter.PackagePaths.Empty(); for(TSharedPtr<FFrontendFilter_Folder> CurrentFolderFilter : FolderFilters) { if(CurrentFolderFilter->bEnabled) { Filter.PackagePaths.Add(*CurrentFolderFilter->Folder); } } SetFilterDelegate.ExecuteIfBound(Filter); }));
1208   Вызывает FolderFilters.Add(FolderFilter)
1209   Вызывает Config.ExtraFrontendFilters.Add(FolderFilter)
1212 Записывает в SkeletonNotifyFilter значение MakeShareable(new FFrontendFilter_SkeletonNotify(AnimCategory, InPersonaToolkit->GetEditableSkeleton()))
1213 Вызывает Config.ExtraFrontendFilters.Add(SkeletonNotifyFilter.ToSharedRef())
1214 Вызывает Config.ExtraFrontendFilters.Add(MakeShareable(new FFrontendFilter_Curves(AnimCategory, InPersonaToolkit->GetEditableSkeleton())))
1215 Вызывает Config.ExtraFrontendFilters.Add(MakeShareable(new FFrontendFilter_SkeletonSyncMarker(AnimCategory, InPersonaToolkit->GetEditableSkeleton())))
1216 Вызывает Config.ExtraFrontendFilters.Add(MakeShareable(new FFrontendFilter_Attributes(AnimCategory, InPersonaToolkit->GetEditableSkeleton())))
1218 Записывает в Config.OnIsAssetValidForCustomToolTip значение FOnIsAssetValidForCustomToolTip::CreateLambda([](const FAssetData& AssetData) {return AssetData.IsAssetLoaded(); })
1219 Записывает в Config.OnGetCustomAssetToolTip значение FOnGetCustomAssetToolTip::CreateSP(this, &SAnimationSequenceBrowser::CreateCustomAssetToolTip)
1220 Записывает в Config.OnVisualizeAssetToolTip значение FOnVisualizeAssetToolTip::CreateSP(this, &SAnimationSequenceBrowser::OnVisualizeAssetToolTip)
1221 Записывает в Config.OnAssetToolTipClosing значение FOnAssetToolTipClosing::CreateSP( this, &SAnimationSequenceBrowser::OnAssetToolTipClosing )
1224 Объявляет — UObject* AnimSequenceDefaultObject = UAnimSequence::StaticClass()->GetDefaultObject();
1225 Объявляет — FAssetRegistryTagsContextData TagsContext(AnimSequenceDefaultObject, EAssetRegistryTagsCaller::Uncategorized);
1226 Вызывает AnimSequenceDefaultObject->GetAssetRegistryTags(TagsContext)
1227 Перебор — for (const TPair<FName,UObject::FAssetRegistryTag>& TagPair : TagsContext.Tags)
1229   Вызывает Config.HiddenColumnNames.Add(TagPair.Key.ToString())
1233 Вызывает Config.HiddenColumnNames.Add(TEXT("Class"))
1235 Объявляет — static const FName DefaultForegroundName("DefaultForeground");
1237 Объявляет — TSharedRef< SMenuAnchor > BackMenuAnchorPtr = SNew(SMenuAnchor) .Placement(MenuPlacement_BelowAnchor) .OnGetMenuContent(this, &SAnimationSequenceBrowser::CreateHistoryMenu, true) [ SNew(SButton) .OnClicked(this, &SAnimationSequenceBrowser::OnGoBackInHistory) .ForegroundColor(FAppStyle::GetSlateColor(DefaultForegroundName)) .ButtonStyle(FAppStyle::Get(), "FlatButton") .ContentPadding(FMargin(1, 0)) .IsEnabled(this, &SAnimationSequenceBrowser::CanStepBackwardInHistory) .ToolTipText(LOCTEXT("Backward_Tooltip", "Step backward in the asset history. Right click to see full history.")) [ SNew(STextBlock) .TextStyle(FAppStyle::Get(), "ContentBrowser.TopBar.Font") .Font(FAppStyle::Get().GetFontStyle("FontAwesome.11")) .Text(FText::FromString(FString(TEXT("\xf060"))) /*fa-arrow-left*/) ] ];
1256 Объявляет — TSharedRef< SMenuAnchor > FwdMenuAnchorPtr = SNew(SMenuAnchor) .Placement(MenuPlacement_BelowAnchor) .OnGetMenuContent(this, &SAnimationSequenceBrowser::CreateHistoryMenu, false) [ SNew(SButton) .OnClicked(this, &SAnimationSequenceBrowser::OnGoForwardInHistory) .ForegroundColor(FAppStyle::GetSlateColor(DefaultForegroundName)) .ButtonStyle(FAppStyle::Get(), "FlatButton") .ContentPadding(FMargin(1, 0)) .IsEnabled(this, &SAnimationSequenceBrowser::CanStepForwardInHistory) .ToolTipText(LOCTEXT("Forward_Tooltip", "Step forward in the asset history. Right click to see full history.")) [ SNew(STextBlock) .TextStyle(FAppStyle::Get(), "ContentBrowser.TopBar.Font") .Font(FAppStyle::Get().GetFontStyle("FontAwesome.11")) .Text(FText::FromString(FString(TEXT("\xf061"))) /*fa-arrow-right*/) ] ];
1275 Операция — this->ChildSlot [ SNew(SVerticalBox) +SVerticalBox::Slot() .AutoHeight() [ SNew(SBorder) .Visibility(this, &SAnimationSequenceBrowser::GetHistoryVisibility) .Padding(FMargin(3)) .BorderImage( FAppStyle::GetBrush("ToolPanel.GroupBorder") ) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .HAlign(HAlign_Left) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() [ SNew(SBorder) .OnMouseButtonDown(this, &SAnimationSequenceBrowser::OnMouseDownHistory, TWeakPtr<SMenuAnchor>(BackMenuAnchorPtr)) .BorderImage( FAppStyle::GetBrush("NoBorder") ) [ BackMenuAnchorPtr ] ] +SHorizontalBox::Slot() .AutoWidth() [ SNew(SBorder) .OnMouseButtonDown(this, &SAnimationSequenceBrowser::OnMouseDownHistory, TWeakPtr<SMenuAnchor>(FwdMenuAnchorPtr)) .BorderImage( FAppStyle::GetBrush("NoBorder") ) [ FwdMenuAnchorPtr ] ] ] ] ] +SVerticalBox::Slot() .FillHeight(1.f) [ SNew(SBorder) .Padding(FMargin(3)) .BorderImage(FAppStyle::GetBrush("ToolPanel.GroupBorder")) [ ContentBrowserModule.Get().CreateAssetPicker(Config) ] ] ]
1329 Вызывает AssetRegistryTagsToIgnore.Add(TEXT("Skeleton"))
1330 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS AssetRegistryTagsToIgnore.Add(TEXT("SequenceLength"));
1332 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS AssetRegistryTagsToIgnore.Add(GET_MEMBER_NAME_CHECKED(UAnimSequenceBase, RateScale));
```

<a id="sym-1072841"></a>

## SAnimationSequenceBrowser::Construct::__anon382c860d1502

Source/Editor/Persona/Private/SAnimationSequenceBrowser.cpp, строка 1195 · function

```
SAnimationSequenceBrowser::Construct::__anon382c860d1502()
```

Лямбда AST · строки 1195–1207

```
1194 Захват лямбды — [this]
1196 Вызывает Filter.PackagePaths.Empty()
1198 Перебор — for(TSharedPtr<FFrontendFilter_Folder> CurrentFolderFilter : FolderFilters)
1200   Если (CurrentFolderFilter->bEnabled)
1202     Вызывает Filter.PackagePaths.Add(*CurrentFolderFilter->Folder)
1206 Вызывает SetFilterDelegate.ExecuteIfBound(Filter)
```

<a id="sym-1072842"></a>

## SAnimationSequenceBrowser::Construct::__anon382c860d1602

Source/Editor/Persona/Private/SAnimationSequenceBrowser.cpp, строка 1218 · function

```
SAnimationSequenceBrowser::Construct::__anon382c860d1602(const FAssetData& AssetData)
```

Лямбда AST · строки 1218–1218

```
1218 Захват лямбды — []
1218 Возвращает AssetData.IsAssetLoaded()
```

<a id="sym-1072843"></a>

## SAnimationSequenceBrowser::OnKeyDown

Source/Editor/Persona/Private/SAnimationSequenceBrowser.cpp, строка 1336 · function

```
FReply SAnimationSequenceBrowser::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

AST · строки 1336–1344

```
1338 Если (Commands->ProcessCommandBindings(InKeyEvent))
1340   Возвращает FReply::Handled()
1343 Возвращает FReply::Unhandled()
```

<a id="sym-1072844"></a>

## SAnimationSequenceBrowser::AddAssetToHistory

Source/Editor/Persona/Private/SAnimationSequenceBrowser.cpp, строка 1346 · function

```
void SAnimationSequenceBrowser::AddAssetToHistory(const FAssetData & AssetData)
```

AST · строки 1346–1368

```
1348 Вызывает CacheOriginalAnimAssetHistory()
1350 Если (CurrentAssetHistoryIndex == AssetHistory.Num() - 1)
1353   Если (AssetHistory.Num() == MaxAssetsHistory)
1357     Вызывает AssetHistory.RemoveAt(0)
1360 Иначе
1363   Вызывает AssetHistory.RemoveAt(CurrentAssetHistoryIndex + 1, AssetHistory.Num() - (CurrentAssetHistoryIndex + 1), EAllowShrinking::Yes)
1366 Вызывает AssetHistory.Add(AssetData)
1367 Записывает в CurrentAssetHistoryIndex значение AssetHistory.Num() - 1
```

<a id="sym-1072845"></a>

## SAnimationSequenceBrowser::OnMouseDownHistory

Source/Editor/Persona/Private/SAnimationSequenceBrowser.cpp, строка 1370 · function

```
FReply SAnimationSequenceBrowser::OnMouseDownHistory(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent,TWeakPtr<SMenuAnchor> InMenuAnchor)
```

AST · строки 1370–1379

```
1372 Если (MouseEvent.GetEffectingButton() == EKeys::RightMouseButton)
1374   Вызывает InMenuAnchor.Pin()->SetIsOpen(true)
1375   Возвращает FReply::Handled()
1378 Возвращает FReply::Unhandled()
```

<a id="sym-1072846"></a>

## SAnimationSequenceBrowser::CreateHistoryMenu

Source/Editor/Persona/Private/SAnimationSequenceBrowser.cpp, строка 1381 · function

```
TSharedRef<SWidget> SAnimationSequenceBrowser::CreateHistoryMenu(bool bInBackHistory) const
```

AST · строки 1381–1430

```
1383 Объявляет — FMenuBuilder MenuBuilder(true, nullptr);
1384 Если (bInBackHistory)
1386   Объявляет — int32 HistoryIdx = CurrentAssetHistoryIndex - 1;
1387   Цикл с условием — while( HistoryIdx >= 0 )
1389     Объявляет — const FAssetData& AssetData = AssetHistory[ HistoryIdx ];
1391     Если (AssetData.IsValid())
1393       Объявляет — const FText DisplayName = FText::FromName(AssetData.AssetName);
1394       Объявляет — const FText Tooltip = FText::FromString( AssetData.GetObjectPathString() );
1396       Вызывает MenuBuilder.AddMenuEntry(DisplayName, Tooltip, FSlateIcon(), FUIAction( FExecuteAction::CreateRaw(const_cast<SAnimationSequenceBrowser*>(this), &SAnimationSequenceBrowser::GoToHistoryIndex, HistoryIdx) ), NAME_None, EUserInterfaceActionType::Button)
1403     Операция — --HistoryIdx
1406 Иначе
1408   Объявляет — int32 HistoryIdx = CurrentAssetHistoryIndex + 1;
1409   Цикл с условием — while( HistoryIdx < AssetHistory.Num() )
1411     Объявляет — const FAssetData& AssetData = AssetHistory[ HistoryIdx ];
1413     Если (AssetData.IsValid())
1415       Объявляет — const FText DisplayName = FText::FromName(AssetData.AssetName);
1416       Объявляет — const FText Tooltip = FText::FromString(AssetData.GetObjectPathString());
1418       Вызывает MenuBuilder.AddMenuEntry(DisplayName, Tooltip, FSlateIcon(), FUIAction( FExecuteAction::CreateRaw(const_cast<SAnimationSequenceBrowser*>(this), &SAnimationSequenceBrowser::GoToHistoryIndex, HistoryIdx) ), NAME_None, EUserInterfaceActionType::Button)
1425     Операция — ++HistoryIdx
1429 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-1072847"></a>

## SAnimationSequenceBrowser::CanStepBackwardInHistory

Source/Editor/Persona/Private/SAnimationSequenceBrowser.cpp, строка 1432 · function

```
bool SAnimationSequenceBrowser::CanStepBackwardInHistory() const
```

AST · строки 1432–1445

```
1434 Объявляет — int32 HistoryIdx = CurrentAssetHistoryIndex - 1;
1435 Цикл с условием — while( HistoryIdx >= 0 )
1437   Если (AssetHistory[HistoryIdx].IsValid())
1439     Возвращает true
1442   Операция — --HistoryIdx
1444 Возвращает false
```

<a id="sym-1072848"></a>

## SAnimationSequenceBrowser::CanStepForwardInHistory

Source/Editor/Persona/Private/SAnimationSequenceBrowser.cpp, строка 1447 · function

```
bool SAnimationSequenceBrowser::CanStepForwardInHistory() const
```

AST · строки 1447–1460

```
1449 Объявляет — int32 HistoryIdx = CurrentAssetHistoryIndex + 1;
1450 Цикл с условием — while( HistoryIdx < AssetHistory.Num() )
1452   Если (AssetHistory[HistoryIdx].IsValid())
1454     Возвращает true
1457   Операция — ++HistoryIdx
1459 Возвращает false
```

<a id="sym-1072849"></a>

## SAnimationSequenceBrowser::OnGoForwardInHistory

Source/Editor/Persona/Private/SAnimationSequenceBrowser.cpp, строка 1462 · function

```
FReply SAnimationSequenceBrowser::OnGoForwardInHistory()
```

AST · строки 1462–1475

```
1464 Цикл с условием — while( CurrentAssetHistoryIndex < AssetHistory.Num() - 1)
1466   Операция — ++CurrentAssetHistoryIndex
1468   Если ( AssetHistory[CurrentAssetHistoryIndex].IsValid() )
1470     Вызывает GoToHistoryIndex(CurrentAssetHistoryIndex)
1471     Выходит из ближайшего цикла или switch — break;
1474 Возвращает FReply::Handled()
```

<a id="sym-1072850"></a>

## SAnimationSequenceBrowser::OnGoBackInHistory

Source/Editor/Persona/Private/SAnimationSequenceBrowser.cpp, строка 1477 · function

```
FReply SAnimationSequenceBrowser::OnGoBackInHistory()
```

AST · строки 1477–1490

```
1479 Цикл с условием — while( CurrentAssetHistoryIndex > 0 )
1481   Операция — --CurrentAssetHistoryIndex
1483   Если ( AssetHistory[CurrentAssetHistoryIndex].IsValid() )
1485     Вызывает GoToHistoryIndex(CurrentAssetHistoryIndex)
1486     Выходит из ближайшего цикла или switch — break;
1489 Возвращает FReply::Handled()
```

<a id="sym-1072851"></a>

## SAnimationSequenceBrowser::GoToHistoryIndex

Source/Editor/Persona/Private/SAnimationSequenceBrowser.cpp, строка 1492 · function

```
void SAnimationSequenceBrowser::GoToHistoryIndex(int32 InHistoryIdx)
```

AST · строки 1492–1499

```
1494 Если (AssetHistory[InHistoryIdx].IsValid())
1496   Записывает в CurrentAssetHistoryIndex значение InHistoryIdx
1497   Вызывает OnRequestOpenAsset(AssetHistory[InHistoryIdx], /**bFromHistory=*/true)
```

<a id="sym-1072852"></a>

## SAnimationSequenceBrowser::CacheOriginalAnimAssetHistory

Source/Editor/Persona/Private/SAnimationSequenceBrowser.cpp, строка 1501 · function

```
void SAnimationSequenceBrowser::CacheOriginalAnimAssetHistory()
```

AST · строки 1501–1522

```
1505 Если (!bTriedToCacheOrginalAsset)
1507   Записывает в bTriedToCacheOrginalAsset значение true
1509   Если (AssetHistory.Num() == 0)
1511     Объявляет — USkeleton* DesiredSkeleton = PersonaToolkitPtr.Pin()->GetSkeleton();
1513     Если (UObject* PreviewAsset = PersonaToolkitPtr.Pin()->GetPreviewScene()->GetPreviewAnimationAsset())
1515       Объявляет — FAssetRegistryModule& AssetRegistryModule = FModuleManager::LoadModuleChecked<FAssetRegistryModule>("AssetRegistry");
1516       Объявляет — FAssetData AssetData = AssetRegistryModule.Get().GetAssetByObjectPath(FSoftObjectPath(PreviewAsset));
1517       Вызывает AssetHistory.Add(AssetData)
1518       Записывает в CurrentAssetHistoryIndex значение AssetHistory.Num() - 1
```

<a id="sym-1072853"></a>

## SAnimationSequenceBrowser::SelectAsset

Source/Editor/Persona/Private/SAnimationSequenceBrowser.cpp, строка 1524 · function

```
void SAnimationSequenceBrowser::SelectAsset(UAnimationAsset * AnimAsset)
```

AST · строки 1524–1540

```
1526 Объявляет — FAssetData AssetData(AnimAsset);
1528 Если (AssetData.IsValid())
1530   Объявляет — TArray<FAssetData> CurrentSelection = GetCurrentSelectionDelegate.Execute();
1532   Если ( !CurrentSelection.Contains(AssetData) )
1534     Объявляет — TArray<FAssetData> AssetsToSelect;
1535     Вызывает AssetsToSelect.Add(AssetData)
1537     Вызывает SyncToAssetsDelegate.Execute(AssetsToSelect)
```

<a id="sym-1072854"></a>

## SAnimationSequenceBrowser::FilterBySkeletonNotify

Source/Editor/Persona/Private/SAnimationSequenceBrowser.cpp, строка 1542 · function

```
void SAnimationSequenceBrowser::FilterBySkeletonNotify(const FName & InNotifyName)
```

AST · строки 1542–1547

```
1544 Вызывает check(SkeletonNotifyFilter.IsValid())
1546 Вызывает SkeletonNotifyFilter->SetNotifyFilter(InNotifyName)
```

<a id="sym-1072855"></a>

## SAnimationSequenceBrowser::AddToHistory

Source/Editor/Persona/Private/SAnimationSequenceBrowser.cpp, строка 1549 · function

```
void SAnimationSequenceBrowser::AddToHistory(UAnimationAsset * AnimAsset)
```

AST · строки 1549–1556

```
1551 Если (AnimAsset)
1553   Объявляет — FAssetData AssetData(AnimAsset);
1554   Вызывает AddAssetToHistory(AssetData)
```

<a id="sym-1072856"></a>

## SAnimationSequenceBrowser::CreateCustomAssetToolTip

Source/Editor/Persona/Private/SAnimationSequenceBrowser.cpp, строка 1558 · function

```
TSharedRef<SToolTip> SAnimationSequenceBrowser::CreateCustomAssetToolTip(FAssetData & AssetData)
```

AST · строки 1558–1715

```
1561 Объявляет — TArray<UObject::FAssetRegistryTag> Tags;
1562 Объявляет — UClass* AssetClass = FindObject<UClass>(AssetData.AssetClassPath);
1563 Вызывает check(AssetClass)
1564 Объявляет — UObject* DefaultObject = AssetClass->GetDefaultObject();
1565 Объявляет — FAssetRegistryTagsContextData TagsContext(DefaultObject, EAssetRegistryTagsCaller::Uncategorized);
1566 Вызывает DefaultObject->GetAssetRegistryTags(TagsContext)
1568 Объявляет — TArray<FName> TagsToShow;
1569 Объявляет — FName NameSkeleton(TEXT("Skeleton"));
1570 Перебор — for (const TPair<FName, UObject::FAssetRegistryTag>& TagPair : TagsContext.Tags)
1572   Если (TagPair.Key != NameSkeleton && TagPair.Value.Type != UObject::FAssetRegistryTag::TT_Hidden)
1574     Вызывает TagsToShow.Add(TagPair.Key)
1579 Объявляет — TSharedRef<SVerticalBox> DescriptionBox = SNew(SVerticalBox);
1580 Перебор — for(TPair<FName, FAssetTagValueRef> TagPair : AssetData.TagsAndValues)
1582   Если (TagsToShow.Contains(TagPair.Key))
1585     Объявляет — FText DisplayName;
1586     Если (FProperty* Field = FindFProperty<FProperty>(AssetClass, TagPair.Key))
1588       Записывает в DisplayName значение Field->GetDisplayNameText()
1590     Иначе
1592       Записывает в DisplayName значение FText::FromName(TagPair.Key)
1595     Операция — DescriptionBox->AddSlot() .AutoHeight() .Padding(0,0,5,0) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() [ SNew(STextBlock) .Text(FText::Format(LOCTEXT("AssetTagKey", "{0}: "), DisplayName)) .ColorAndOpacity(FSlateColor::UseSubduedForeground()) ] + SHorizontalBox::Slot() .AutoWidth() [ SNew(STextBlock) .Text(TagPair.Value.AsText()) .ColorAndOpacity(FSlateColor::UseForeground()) ] ]
1619 Операция — DescriptionBox->AddSlot() .AutoHeight() .Padding(0,0,5,0) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() [ SNew(STextBlock) .Text(LOCTEXT("AssetBrowser_FolderPathLabel", "Folder :")) .ColorAndOpacity(FSlateColor::UseSubduedForeground()) ] + SHorizontalBox::Slot() .AutoWidth() [ SNew(STextBlock) .Text(FText::FromName(AssetData.PackagePath)) .ColorAndOpacity(FSlateColor::UseForeground()) .WrapTextAt(300.f) ] ]
1642 Объявляет — TSharedPtr<SHorizontalBox> ContentBox = nullptr;
1643 Объявляет — TSharedRef<SToolTip> ToolTipWidget = SNew(SToolTip) .TextMargin(1.f) .BorderImage(FAppStyle::GetBrush("ContentBrowser.TileViewTooltip.ToolTipBorder")) [ SNew(SBorder) .Padding(6.f) .BorderImage(FAppStyle::GetBrush("ContentBrowser.TileViewTooltip.NonContentBorder")) [ SNew(SVerticalBox) +SVerticalBox::Slot() .AutoHeight() .Padding(0,0,0,4) [ SNew(SBorder) .Padding(6.f) .BorderImage(FAppStyle::GetBrush("ContentBrowser.TileViewTooltip.ContentBorder")) [ SNew(SBox) .HAlign(HAlign_Left) [ SNew(STextBlock) .Text(FText::FromName(AssetData.AssetName)) .Font(FAppStyle::GetFontStyle("ContentBrowser.TileViewTooltip.NameFont")) ] ] ] + SVerticalBox::Slot() [ SAssignNew(ContentBox, SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() [ SNew(SBorder) .Padding(6.f) .Visibility(AssetClass->IsChildOf<UAnimationAsset>() ? EVisibility::Visible : EVisibility::Collapsed) .BorderImage(FAppStyle::GetBrush("ContentBrowser.TileViewTooltip.ContentBorder")) [ SNew(SOverlay) +SOverlay::Slot() .VAlign(VAlign_Center) .HAlign(HAlign_Center) [ SNew(STextBlock) .Text(LOCTEXT("NoPreviewMesh", "No Preview Mesh")) ] + SOverlay::Slot() .VAlign(VAlign_Center) .HAlign(HAlign_Center) [ ViewportWidget.ToSharedRef() ] ] ] ] ] ];
1703 Операция — ContentBox->AddSlot() .Padding(AssetClass->IsChildOf<UAnimationAsset>() ? 4.f : 0, 0, 0, 0) [ SNew(SBorder) .Padding(6.f) .BorderImage(FAppStyle::GetBrush("ContentBrowser.TileViewTooltip.ContentBorder")) [ DescriptionBox ] ]
1714 Возвращает ToolTipWidget
```

<a id="sym-1072857"></a>

## SAnimationSequenceBrowser::CreateAssetTooltipResources

Source/Editor/Persona/Private/SAnimationSequenceBrowser.cpp, строка 1717 · function

```
void SAnimationSequenceBrowser::CreateAssetTooltipResources()
```

AST · строки 1717–1748

```
1719 Вызывает SAssignNew(ViewportWidget, SViewport) .EnableGammaCorrection(false) .ViewportSize(FVector2D(128, 128))
1723 Записывает в ViewportClient значение MakeShareable(new FAnimationAssetViewportClient(PreviewScene))
1724 Записывает в SceneViewport значение FSceneViewport::Create(ViewportClient, ViewportWidget)
1725 Записывает в PreviewComponent значение NewObject<UDebugSkelMeshComponent>()
1728 Записывает в ViewportClient->ViewportType значение LVT_Perspective
1729 Записывает в ViewportClient->bSetListenerPosition значение false
1731 Вызывает ViewportClient->SetViewLocation(EditorViewportDefs::DefaultPerspectiveViewLocation)
1732 Вызывает ViewportClient->SetViewRotation(EditorViewportDefs::DefaultPerspectiveViewRotation)
1734 Вызывает ViewportClient->SetRealtime(true)
1735 Вызывает ViewportClient->SetViewMode(VMI_Lit)
1736 Вызывает ViewportClient->ToggleOrbitCamera(true)
1737 Вызывает ViewportClient->VisibilityDelegate.BindSP(this, &SAnimationSequenceBrowser::IsToolTipPreviewVisible)
1740 Записывает в PreviewComponent->VisibilityBasedAnimTickOption значение EVisibilityBasedAnimTickOption::AlwaysTickPoseAndRefreshBones
1741 Вызывает PreviewScene.AddComponent(PreviewComponent, FTransform::Identity)
1743 Объявляет — const USkeletalMeshEditorSettings* Options = GetDefault<USkeletalMeshEditorSettings>();
1745 Вызывает PreviewScene.SetLightDirection(Options->AnimPreviewLightingDirection)
1746 Вызывает PreviewScene.SetLightColor(Options->AnimPreviewDirectionalColor)
1747 Вызывает PreviewScene.SetLightBrightness(Options->AnimPreviewLightBrightness)
```

<a id="sym-1072858"></a>

## SAnimationSequenceBrowser::OnVisualizeAssetToolTip

Source/Editor/Persona/Private/SAnimationSequenceBrowser.cpp, строка 1750 · function

```
bool SAnimationSequenceBrowser::OnVisualizeAssetToolTip(const TSharedPtr<SWidget> & TooltipContent,FAssetData & AssetData)
```

AST · строки 1750–1801

```
1753 Объявляет — USkeletalMesh* MeshToUse = nullptr;
1754 Объявляет — UClass* AssetClass = FindObject<UClass>(AssetData.AssetClassPath);
1755 Если (AssetClass->IsChildOf(UAnimationAsset::StaticClass()) && AssetData.IsAssetLoaded() && AssetData.GetAsset())
1759   Объявляет — UAnimationAsset* Asset = StaticCast<UAnimationAsset*>(AssetData.GetAsset());
1760   Объявляет — USkeleton* Skeleton = Asset->GetSkeleton();
1761   Если (Skeleton)
1763     Записывает в MeshToUse значение Skeleton->GetAssetPreviewMesh(Asset)
1766   Если (MeshToUse)
1768     Если (PreviewComponent->GetSkeletalMeshAsset() != MeshToUse)
1770       Вызывает PreviewComponent->SetSkeletalMesh(MeshToUse)
1773     Вызывает PreviewComponent->EnablePreview(true, Asset)
1774     Вызывает PreviewComponent->PreviewInstance->PlayAnim(true)
1776     Объявляет — const FBoxSphereBounds MeshImportedBounds = MeshToUse->GetImportedBounds();
1777     Объявляет — const float HalfFov = FMath::DegreesToRadians(ViewportClient->ViewFOV) / 2.0f;
1778     Объявляет — const float TargetDist = static_cast<float>(MeshImportedBounds.SphereRadius / FMath::Tan(HalfFov));
1780     Вызывает ViewportClient->SetViewRotation(FRotator(0.0f, -45.0f, 0.0f))
1781     Вызывает ViewportClient->SetViewLocationForOrbiting(FVector(0.0f, 0.0f, MeshImportedBounds.BoxExtent.Z / 2.0f), TargetDist)
1783     Вызывает ViewportWidget->SetVisibility(EVisibility::Visible)
1786     Если ( !bIsActiveTimerRegistered )
1788       Записывает в bIsActiveTimerRegistered значение true
1789       Вызывает RegisterActiveTimer(0.f, FWidgetActiveTimerDelegate::CreateSP(this, &SAnimationSequenceBrowser::UpdateTootipPreview))
1792   Иначе
1794     Вызывает ViewportWidget->SetVisibility(EVisibility::Hidden)
1800 Возвращает false
```

<a id="sym-1072859"></a>

## SAnimationSequenceBrowser::OnAssetToolTipClosing

Source/Editor/Persona/Private/SAnimationSequenceBrowser.cpp, строка 1803 · function

```
void SAnimationSequenceBrowser::OnAssetToolTipClosing()
```

AST · строки 1803–1805

```
1804 Пустое тело функции.
```

<a id="sym-1072860"></a>

## SAnimationSequenceBrowser::CleanupPreviewSceneComponent

Source/Editor/Persona/Private/SAnimationSequenceBrowser.cpp, строка 1807 · function

```
void SAnimationSequenceBrowser::CleanupPreviewSceneComponent(USceneComponent * Component)
```

AST · строки 1807–1819

```
1809 Если (Component)
1811   Цикл — for(int32 ComponentIdx = Component->GetAttachChildren().Num() - 1 ; ComponentIdx >= 0 ; --ComponentIdx)
1813     Объявляет — USceneComponent* ChildComponent = Component->GetAttachChildren()[ComponentIdx];
1814     Вызывает CleanupPreviewSceneComponent(ChildComponent)
1816   Вызывает check(Component->GetAttachChildren().Num() == 0)
1817   Вызывает Component->DestroyComponent()
```

<a id="sym-1072861"></a>

## SAnimationSequenceBrowser::UpdateTootipPreview

Source/Editor/Persona/Private/SAnimationSequenceBrowser.cpp, строка 1821 · function

```
EActiveTimerReturnType SAnimationSequenceBrowser::UpdateTootipPreview(double InCurrentTime,float InDeltaTime)
```

AST · строки 1821–1835

```
1823 Если (PreviewComponent && IsToolTipPreviewVisible() && ViewportWidget->IsParentValid())
1826   Вызывает PreviewComponent->GetScene()->GetWorld()->Tick( LEVELTICK_All, InDeltaTime )
1828 Иначе
1830   Записывает в bIsActiveTimerRegistered значение false
1831   Возвращает EActiveTimerReturnType::Stop
1834 Возвращает EActiveTimerReturnType::Continue
```

<a id="sym-1072862"></a>

## SAnimationSequenceBrowser::IsToolTipPreviewVisible

Source/Editor/Persona/Private/SAnimationSequenceBrowser.cpp, строка 1837 · function

```
bool SAnimationSequenceBrowser::IsToolTipPreviewVisible()
```

AST · строки 1837–1846

```
1839 Объявляет — bool bVisible = false;
1841 Если (ViewportWidget.IsValid())
1843   Записывает в bVisible значение ViewportWidget->GetVisibility() == EVisibility::Visible
1845 Возвращает bVisible
```

<a id="sym-1072863"></a>

## SAnimationSequenceBrowser::GetHistoryVisibility

Source/Editor/Persona/Private/SAnimationSequenceBrowser.cpp, строка 1848 · function

```
EVisibility SAnimationSequenceBrowser::GetHistoryVisibility() const
```

Выбирает возвращаемое выражение по условию bShowHistory. При истинном условии вычисляется EVisibility::Visible, при ложном — EVisibility::Collapsed.

AST · строки 1848–1851

```
1850 Возвращает bShowHistory ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-1072864"></a>

## SAnimationSequenceBrowser::HandleFilterAsset

Source/Editor/Persona/Private/SAnimationSequenceBrowser.cpp, строка 1853 · function

```
bool SAnimationSequenceBrowser::HandleFilterAsset(const FAssetData & InAssetData) const
```

AST · строки 1853–1865

```
1855 Если (InAssetData.IsInstanceOf(UAnimationAsset::StaticClass()))
1857   Объявляет — const USkeleton* DesiredSkeleton = PersonaToolkitPtr.Pin()->GetSkeleton();
1858   Если (DesiredSkeleton)
1860     Возвращает !DesiredSkeleton->IsCompatibleForEditor(InAssetData)
1864 Возвращает false
```

<a id="sym-1072865"></a>

## SAnimationSequenceBrowser::HandlePlayAudio

Source/Editor/Persona/Private/SAnimationSequenceBrowser.cpp, строка 1867 · function

```
void SAnimationSequenceBrowser::HandlePlayAudio(FAssetData InAssetData)
```

AST · строки 1867–1870

```
1869 Вызывает PlayPreviewAudio(Cast<USoundWave>(InAssetData.GetAsset()))
```

<a id="sym-1072866"></a>

## SAnimationSequenceBrowser::HandleStopAudio

Source/Editor/Persona/Private/SAnimationSequenceBrowser.cpp, строка 1872 · function

```
void SAnimationSequenceBrowser::HandleStopAudio()
```

AST · строки 1872–1879

```
1874 Объявляет — UAudioComponent* AudioComponent = PersonaToolkitPtr.Pin()->GetPreviewScene()->GetActor()->FindComponentByClass<UAudioComponent>();
1875 Если (AudioComponent)
1877   Вызывает AudioComponent->Stop()
```

<a id="sym-1072867"></a>

## SAnimationSequenceBrowser::PlayPreviewAudio

Source/Editor/Persona/Private/SAnimationSequenceBrowser.cpp, строка 1881 · function

```
void SAnimationSequenceBrowser::PlayPreviewAudio(USoundWave * InSoundWave)
```

AST · строки 1881–1901

```
1883 Если (InSoundWave)
1885   Объявляет — UAudioComponent* AudioComponent = PersonaToolkitPtr.Pin()->GetPreviewScene()->GetActor()->FindComponentByClass<UAudioComponent>();
1886   Если (AudioComponent)
1889     Если (AudioComponent->IsPlaying() && AudioComponent->Sound == InSoundWave)
1891       Вызывает AudioComponent->Stop()
1893     Иначе
1895       Вызывает AudioComponent->Stop()
1896       Вызывает AudioComponent->SetSound(InSoundWave)
1897       Вызывает AudioComponent->Play()
```

<a id="sym-1072868"></a>

## FAnimationAssetViewportClient::FAnimationAssetViewportClient

Source/Editor/Persona/Private/SAnimationSequenceBrowser.cpp, строка 1903 · function

```
FAnimationAssetViewportClient::FAnimationAssetViewportClient(FPreviewScene & InPreviewScene)
```

AST · строки 1903–1922

```
1904 Инициализирует — : FEditorViewportClient(nullptr, &InPreviewScene)
1906 Вызывает SetViewMode(VMI_Lit)
1909 Вызывает EngineShowFlags.SetCompositeEditorPrimitives(true)
1910 Вызывает EngineShowFlags.DisableAdvancedFeatures()
1913 Записывает в DrawHelper.bDrawPivot значение false
1914 Записывает в DrawHelper.bDrawWorldBox значение false
1915 Записывает в DrawHelper.bDrawKillZ значение false
1916 Записывает в DrawHelper.bDrawGrid значение true
1917 Записывает в DrawHelper.GridColorAxis значение FColor(70, 70, 70)
1918 Записывает в DrawHelper.GridColorMajor значение FColor(40, 40, 40)
1919 Записывает в DrawHelper.GridColorMinor значение FColor(20, 20, 20)
1920 Записывает в DrawHelper.PerspectiveGridSize значение UE_OLD_HALF_WORLD_MAX1
1921 Записывает в bDrawAxes значение false
```

<a id="sym-1072869"></a>

## FAnimationAssetViewportClient::GetScene

Source/Editor/Persona/Private/SAnimationSequenceBrowser.cpp, строка 1924 · function

```
FSceneInterface * FAnimationAssetViewportClient::GetScene() const
```

Возвращает результат PreviewScene->GetScene без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1924–1927

```
1926 Возвращает PreviewScene->GetScene()
```

<a id="sym-1072870"></a>

## FAnimationAssetViewportClient::GetBackgroundColor

Source/Editor/Persona/Private/SAnimationSequenceBrowser.cpp, строка 1929 · function

```
FLinearColor FAnimationAssetViewportClient::GetBackgroundColor() const
```

Возвращает результат FLinearColor с аргументами 0.8f, 0.85f, 0.85f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1929–1932

```
1931 Возвращает FLinearColor(0.8f, 0.85f, 0.85f)
```

<a id="sym-1072871"></a>

## FAnimationAssetViewportClient::FAnimationAssetViewportClient

Source/Editor/Persona/Private/SAnimationSequenceBrowser.h, строка 48 · prototype

```
FAnimationAssetViewportClient::FAnimationAssetViewportClient(FPreviewScene & InPreviewScene)
```

[Разбор связанной реализации](symbols-1073.md#sym-1072868)

<a id="sym-1072872"></a>

## FAnimationAssetViewportClient::GetScene

Source/Editor/Persona/Private/SAnimationSequenceBrowser.h, строка 51 · prototype

```
FSceneInterface * FAnimationAssetViewportClient::GetScene() const
```

[Разбор связанной реализации](symbols-1073.md#sym-1072869)

Комментарий исходника

```
FEditorViewportClient interface
```

<a id="sym-1072873"></a>

## FAnimationAssetViewportClient::GetBackgroundColor

Source/Editor/Persona/Private/SAnimationSequenceBrowser.h, строка 52 · prototype

```
FLinearColor FAnimationAssetViewportClient::GetBackgroundColor() const
```

[Разбор связанной реализации](symbols-1073.md#sym-1072870)

<a id="sym-1072874"></a>

## SAnimationSequenceBrowser::SLATE_BEGIN_ARGS

Source/Editor/Persona/Private/SAnimationSequenceBrowser.h, строка 62 · function

```
SAnimationSequenceBrowser::SLATE_BEGIN_ARGS(SAnimationSequenceBrowser)
```

AST · строки 62–64

```
63 Инициализирует — : _ShowHistory(false)
64 Пустое тело функции.
```

<a id="sym-1072875"></a>

## SAnimationSequenceBrowser::Construct

Source/Editor/Persona/Private/SAnimationSequenceBrowser.h, строка 72 · prototype

```
void SAnimationSequenceBrowser::Construct(const FArguments & InArgs,const TSharedRef<class IPersonaToolkit> & InPersonaToolkit)
```

[Разбор связанной реализации](symbols-1073.md#sym-1072840)

<a id="sym-1072876"></a>

## SAnimationSequenceBrowser::OnRequestOpenAssets

Source/Editor/Persona/Private/SAnimationSequenceBrowser.h, строка 74 · prototype

```
void SAnimationSequenceBrowser::OnRequestOpenAssets(const TArray<FAssetData> & SelectedAssets,bool bFromHistory)
```

[Разбор связанной реализации](symbols-1073.md#sym-1072824)

<a id="sym-1072877"></a>

## SAnimationSequenceBrowser::OnRequestOpenAsset

Source/Editor/Persona/Private/SAnimationSequenceBrowser.h, строка 76 · prototype

```
void SAnimationSequenceBrowser::OnRequestOpenAsset(const FAssetData & AssetData,bool bFromHistory)
```

[Разбор связанной реализации](symbols-1073.md#sym-1072825)

<a id="sym-1072878"></a>

## SAnimationSequenceBrowser::OnKeyDown

Source/Editor/Persona/Private/SAnimationSequenceBrowser.h, строка 78 · prototype

```
FReply SAnimationSequenceBrowser::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

[Разбор связанной реализации](symbols-1073.md#sym-1072843)

<a id="sym-1072879"></a>

## SAnimationSequenceBrowser::~SAnimationSequenceBrowser

Source/Editor/Persona/Private/SAnimationSequenceBrowser.h, строка 80 · prototype

```
SAnimationSequenceBrowser::~SAnimationSequenceBrowser()
```

[Разбор связанной реализации](symbols-1073.md#sym-1072823)

<a id="sym-1072880"></a>

## SAnimationSequenceBrowser::SelectAsset

Source/Editor/Persona/Private/SAnimationSequenceBrowser.h, строка 83 · prototype

```
void SAnimationSequenceBrowser::SelectAsset(UAnimationAsset * AnimAsset)
```

[Разбор связанной реализации](symbols-1073.md#sym-1072853)

Комментарий исходника

```
IAnimationSequenceBrowser interface
```

<a id="sym-1072881"></a>

## SAnimationSequenceBrowser::AddToHistory

Source/Editor/Persona/Private/SAnimationSequenceBrowser.h, строка 84 · prototype

```
void SAnimationSequenceBrowser::AddToHistory(UAnimationAsset * AnimAsset)
```

[Разбор связанной реализации](symbols-1073.md#sym-1072855)

<a id="sym-1072882"></a>

## SAnimationSequenceBrowser::FilterBySkeletonNotify

Source/Editor/Persona/Private/SAnimationSequenceBrowser.h, строка 85 · prototype

```
void SAnimationSequenceBrowser::FilterBySkeletonNotify(const FName & InNotifyName)
```

[Разбор связанной реализации](symbols-1073.md#sym-1072854)

<a id="sym-1072883"></a>

## SAnimationSequenceBrowser::OnGetAssetContextMenu

Source/Editor/Persona/Private/SAnimationSequenceBrowser.h, строка 88 · prototype

```
TSharedPtr<SWidget> SAnimationSequenceBrowser::OnGetAssetContextMenu(const TArray<FAssetData> & SelectedAssets)
```

[Разбор связанной реализации](symbols-1073.md#sym-1072826)

Комментарий исходника

```
Delegate that handles creation of context menu
```

<a id="sym-1072884"></a>

## SAnimationSequenceBrowser::OpenInNewWindow

Source/Editor/Persona/Private/SAnimationSequenceBrowser.h, строка 91 · prototype

```
void SAnimationSequenceBrowser::OpenInNewWindow(TArray<FAssetData> AnimationAssets)
```

[Разбор связанной реализации](symbols-1073.md#sym-1072828)

Комментарий исходника

```
Delegate to open animation assets each in a new window
```

<a id="sym-1072885"></a>

## SAnimationSequenceBrowser::FindInContentBrowser

Source/Editor/Persona/Private/SAnimationSequenceBrowser.h, строка 94 · prototype

```
void SAnimationSequenceBrowser::FindInContentBrowser()
```

[Разбор связанной реализации](symbols-1073.md#sym-1072829)

Комментарий исходника

```
Delegate to handle "Find in Content Browser" context menu option
```

<a id="sym-1072886"></a>

## SAnimationSequenceBrowser::CanFindInContentBrowser

Source/Editor/Persona/Private/SAnimationSequenceBrowser.h, строка 97 · prototype

```
bool SAnimationSequenceBrowser::CanFindInContentBrowser() const
```

[Разбор связанной реализации](symbols-1073.md#sym-1072830)

Комментарий исходника

```
Delegate to handle enabling the "Find in Content Browser" context menu option
```

<a id="sym-1072887"></a>

## SAnimationSequenceBrowser::SaveSelectedAssets

Source/Editor/Persona/Private/SAnimationSequenceBrowser.h, строка 100 · prototype

```
void SAnimationSequenceBrowser::SaveSelectedAssets(TArray<FAssetData> ObjectsToSave) const
```

[Разбор связанной реализации](symbols-1073.md#sym-1072832)

Комментарий исходника

```
Delegate to handle "Save" context menu option
```

<a id="sym-1072888"></a>

## SAnimationSequenceBrowser::CanSaveSelectedAssets

Source/Editor/Persona/Private/SAnimationSequenceBrowser.h, строка 103 · prototype

```
bool SAnimationSequenceBrowser::CanSaveSelectedAssets(TArray<FAssetData> ObjectsToSave) const
```

[Разбор связанной реализации](symbols-1073.md#sym-1072833)

Комментарий исходника

```
Delegate to handle enabling the "Save" context menu option
```

<a id="sym-1072889"></a>

## SAnimationSequenceBrowser::OnApplyCompression

Source/Editor/Persona/Private/SAnimationSequenceBrowser.h, строка 107 · prototype

```
void SAnimationSequenceBrowser::OnApplyCompression(TArray<FAssetData> SelectedAssets)
```

[Разбор связанной реализации](symbols-1073.md#sym-1072834)

Комментарий исходника

```
Delegate to handle compression context menu option 
Applies a chosen compression method to the selected assets
```

<a id="sym-1072890"></a>

## SAnimationSequenceBrowser::OnExportToFBX

Source/Editor/Persona/Private/SAnimationSequenceBrowser.h, строка 110 · prototype

```
void SAnimationSequenceBrowser::OnExportToFBX(TArray<FAssetData> SelectedAssets)
```

[Разбор связанной реализации](symbols-1073.md#sym-1072835)

Комментарий исходника

```
Delegate to handle Export FBX context menu option
```

<a id="sym-1072891"></a>

## SAnimationSequenceBrowser::OnAddLoopingInterpolation

Source/Editor/Persona/Private/SAnimationSequenceBrowser.h, строка 113 · prototype

```
void SAnimationSequenceBrowser::OnAddLoopingInterpolation(TArray<FAssetData> SelectedAssets)
```

[Разбор связанной реализации](symbols-1073.md#sym-1072837)

Комментарий исходника

```
Delegate to handle Add looping interpolation context menu option
```

<a id="sym-1072892"></a>

## SAnimationSequenceBrowser::OnSetCurrentPreviewMesh

Source/Editor/Persona/Private/SAnimationSequenceBrowser.h, строка 116 · prototype

```
void SAnimationSequenceBrowser::OnSetCurrentPreviewMesh(TArray<FAssetData> SelectedAssets)
```

[Разбор связанной реализации](symbols-1073.md#sym-1072836)

Комментарий исходника

```
Delegate to handle set current preview mesh context menu option
```

<a id="sym-1072893"></a>

## SAnimationSequenceBrowser::OnReimportAnimation

Source/Editor/Persona/Private/SAnimationSequenceBrowser.h, строка 119 · prototype

```
void SAnimationSequenceBrowser::OnReimportAnimation(TArray<FAssetData> SelectedAssets)
```

[Разбор связанной реализации](symbols-1073.md#sym-1072838)

Комментарий исходника

```
Delegate to handle reimport selected animations
```

<a id="sym-1072894"></a>

## SAnimationSequenceBrowser::OnCreateCopy

Source/Editor/Persona/Private/SAnimationSequenceBrowser.h, строка 124 · prototype

```
void SAnimationSequenceBrowser::OnCreateCopy(TArray<FAssetData> Selected)
```

Комментарий исходника

```
This will allow duplicate the current object, and remap to new skeleton 
Only allowed for AnimSequence
```

<a id="sym-1072895"></a>

## SAnimationSequenceBrowser::CanShowColumnForAssetRegistryTag

Source/Editor/Persona/Private/SAnimationSequenceBrowser.h, строка 127 · prototype

```
bool SAnimationSequenceBrowser::CanShowColumnForAssetRegistryTag(FName AssetType,FName TagName) const
```

[Разбор связанной реализации](symbols-1073.md#sym-1072839)

<a id="sym-1072896"></a>

## SAnimationSequenceBrowser::GetSelectedPackages

Source/Editor/Persona/Private/SAnimationSequenceBrowser.h, строка 130 · prototype

```
void SAnimationSequenceBrowser::GetSelectedPackages(const TArray<FAssetData> & Assets,TArray<UPackage * > & OutPackages) const
```

[Разбор связанной реализации](symbols-1073.md#sym-1072831)

Комментарий исходника

```
Populate supplied OutPackages with the packages for the supplied Assets array
```

<a id="sym-1072897"></a>

## SAnimationSequenceBrowser::AddAssetToHistory

Source/Editor/Persona/Private/SAnimationSequenceBrowser.h, строка 133 · prototype

```
void SAnimationSequenceBrowser::AddAssetToHistory(const FAssetData & AssetData)
```

[Разбор связанной реализации](symbols-1073.md#sym-1072844)

Комментарий исходника

```
Adds the supplied asset to the asset history
```

<a id="sym-1072898"></a>

## SAnimationSequenceBrowser::CacheOriginalAnimAssetHistory

Source/Editor/Persona/Private/SAnimationSequenceBrowser.h, строка 135 · prototype

```
void SAnimationSequenceBrowser::CacheOriginalAnimAssetHistory()
```

[Разбор связанной реализации](symbols-1073.md#sym-1072852)

<a id="sym-1072899"></a>

## SAnimationSequenceBrowser::OnGoForwardInHistory

Source/Editor/Persona/Private/SAnimationSequenceBrowser.h, строка 138 · prototype

```
FReply SAnimationSequenceBrowser::OnGoForwardInHistory()
```

[Разбор связанной реализации](symbols-1073.md#sym-1072849)

Комментарий исходника

```
Single step forward in history
```

<a id="sym-1072900"></a>

## SAnimationSequenceBrowser::OnGoBackInHistory

Source/Editor/Persona/Private/SAnimationSequenceBrowser.h, строка 141 · prototype

```
FReply SAnimationSequenceBrowser::OnGoBackInHistory()
```

[Разбор связанной реализации](symbols-1073.md#sym-1072850)

Комментарий исходника

```
Single step back in history
```

<a id="sym-1072901"></a>

## SAnimationSequenceBrowser::GoToHistoryIndex

Source/Editor/Persona/Private/SAnimationSequenceBrowser.h, строка 144 · prototype

```
void SAnimationSequenceBrowser::GoToHistoryIndex(int32 InHistoryIdx)
```

[Разбор связанной реализации](symbols-1073.md#sym-1072851)

Комментарий исходника

```
Jumps immediately to an index in the history if valid
```

<a id="sym-1072902"></a>

## SAnimationSequenceBrowser::CanStepBackwardInHistory

Source/Editor/Persona/Private/SAnimationSequenceBrowser.h, строка 147 · prototype

```
bool SAnimationSequenceBrowser::CanStepBackwardInHistory() const
```

[Разбор связанной реализации](symbols-1073.md#sym-1072847)

Комментарий исходника

```
Returns TRUE if stepping backward in history is allowed
```

<a id="sym-1072903"></a>

## SAnimationSequenceBrowser::CanStepForwardInHistory

Source/Editor/Persona/Private/SAnimationSequenceBrowser.h, строка 150 · prototype

```
bool SAnimationSequenceBrowser::CanStepForwardInHistory() const
```

[Разбор связанной реализации](symbols-1073.md#sym-1072848)

Комментарий исходника

```
Returns TRUE if stepping forward in history is allowed
```

<a id="sym-1072904"></a>

## SAnimationSequenceBrowser::OnMouseDownHistory

Source/Editor/Persona/Private/SAnimationSequenceBrowser.h, строка 157 · prototype

```
FReply SAnimationSequenceBrowser::OnMouseDownHistory(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent,TWeakPtr<SMenuAnchor> InMenuAnchor)
```

[Разбор связанной реализации](symbols-1073.md#sym-1072845)

Комментарий исходника

```
Mouse down callback to display a history menu

@param InMenuAnchor		This is the anchor the menu will use for positioning
```

<a id="sym-1072905"></a>

## SAnimationSequenceBrowser::CreateHistoryMenu

Source/Editor/Persona/Private/SAnimationSequenceBrowser.h, строка 166 · prototype

```
TSharedRef<SWidget> SAnimationSequenceBrowser::CreateHistoryMenu(bool bInBackHistory) const
```

[Разбор связанной реализации](symbols-1073.md#sym-1072846)

Комментарий исходника

```
Callback to create the history menu.

@param bInBackHistory		TRUE if the back history is requested, FALSE if the forward history is

@return						The menu widget displaying all available history
```

<a id="sym-1072906"></a>

## SAnimationSequenceBrowser::CreateAssetTooltipResources

Source/Editor/Persona/Private/SAnimationSequenceBrowser.h, строка 171 · prototype

```
void SAnimationSequenceBrowser::CreateAssetTooltipResources()
```

[Разбор связанной реализации](symbols-1073.md#sym-1072857)

Комментарий исходника

```
Create the viewport and required objects to control the viewport used in tooltips
```

<a id="sym-1072907"></a>

## SAnimationSequenceBrowser::CreateCustomAssetToolTip

Source/Editor/Persona/Private/SAnimationSequenceBrowser.h, строка 176 · prototype

```
TSharedRef<SToolTip> SAnimationSequenceBrowser::CreateCustomAssetToolTip(FAssetData & AssetData)
```

[Разбор связанной реализации](symbols-1073.md#sym-1072856)

Комментарий исходника

```
Create a custom asset view tooltip for the provided asset
```

<a id="sym-1072908"></a>

## SAnimationSequenceBrowser::OnVisualizeAssetToolTip

Source/Editor/Persona/Private/SAnimationSequenceBrowser.h, строка 181 · prototype

```
bool SAnimationSequenceBrowser::OnVisualizeAssetToolTip(const TSharedPtr<SWidget> & TooltipContent,FAssetData & AssetData)
```

[Разбор связанной реализации](symbols-1073.md#sym-1072858)

Комментарий исходника

```
Called as a tooltip is about to show;
```

<a id="sym-1072909"></a>

## SAnimationSequenceBrowser::OnAssetToolTipClosing

Source/Editor/Persona/Private/SAnimationSequenceBrowser.h, строка 186 · prototype

```
void SAnimationSequenceBrowser::OnAssetToolTipClosing()
```

[Разбор связанной реализации](symbols-1073.md#sym-1072859)

Комментарий исходника

```
Called as a tooltip is closing
```

<a id="sym-1072910"></a>

## SAnimationSequenceBrowser::CleanupPreviewSceneComponent

Source/Editor/Persona/Private/SAnimationSequenceBrowser.h, строка 191 · prototype

```
void SAnimationSequenceBrowser::CleanupPreviewSceneComponent(USceneComponent * Component)
```

[Разбор связанной реализации](symbols-1073.md#sym-1072860)

Комментарий исходника

```
Cleaup a component from the preview scene along with any attached children
```

<a id="sym-1072911"></a>

## SAnimationSequenceBrowser::IsToolTipPreviewVisible

Source/Editor/Persona/Private/SAnimationSequenceBrowser.h, строка 196 · prototype

```
bool SAnimationSequenceBrowser::IsToolTipPreviewVisible()
```

[Разбор связанной реализации](symbols-1073.md#sym-1072862)

Комментарий исходника

```
Has the animation asset preview tool tip been visualized
```

<a id="sym-1072912"></a>

## SAnimationSequenceBrowser::GetHistoryVisibility

Source/Editor/Persona/Private/SAnimationSequenceBrowser.h, строка 199 · prototype

```
EVisibility SAnimationSequenceBrowser::GetHistoryVisibility() const
```

[Разбор связанной реализации](symbols-1073.md#sym-1072863)

Комментарий исходника

```
Returns visible when not in a Blueprint mode (anim mode, etc...)
```

<a id="sym-1072913"></a>

## SAnimationSequenceBrowser::HandleFilterAsset

Source/Editor/Persona/Private/SAnimationSequenceBrowser.h, строка 202 · prototype

```
bool SAnimationSequenceBrowser::HandleFilterAsset(const FAssetData & InAssetData) const
```

[Разбор связанной реализации](symbols-1073.md#sym-1072864)

Комментарий исходника

```
Perform additional filtering
```

<a id="sym-1072914"></a>

## SAnimationSequenceBrowser::HandlePlayAudio

Source/Editor/Persona/Private/SAnimationSequenceBrowser.h, строка 205 · prototype

```
void SAnimationSequenceBrowser::HandlePlayAudio(FAssetData InAssetData)
```

[Разбор связанной реализации](symbols-1073.md#sym-1072865)

Комментарий исходника

```
Handle playing audio from the right-click menu
```

<a id="sym-1072915"></a>

## SAnimationSequenceBrowser::HandleStopAudio

Source/Editor/Persona/Private/SAnimationSequenceBrowser.h, строка 208 · prototype

```
void SAnimationSequenceBrowser::HandleStopAudio()
```

[Разбор связанной реализации](symbols-1073.md#sym-1072866)

Комментарий исходника

```
Handle stopping audio from the right-click menu
```

<a id="sym-1072916"></a>

## SAnimationSequenceBrowser::PlayPreviewAudio

Source/Editor/Persona/Private/SAnimationSequenceBrowser.h, строка 211 · prototype

```
void SAnimationSequenceBrowser::PlayPreviewAudio(USoundWave * InSoundWave)
```

[Разбор связанной реализации](symbols-1073.md#sym-1072867)

Комментарий исходника

```
Play the specified sound on the preview audio component
```

<a id="sym-1072917"></a>

## SAnimationSequenceBrowser::UpdateTootipPreview

Source/Editor/Persona/Private/SAnimationSequenceBrowser.h, строка 286 · prototype

```
EActiveTimerReturnType SAnimationSequenceBrowser::UpdateTootipPreview(double InCurrentTime,float InDeltaTime)
```

[Разбор связанной реализации](symbols-1073.md#sym-1072861)

Комментарий исходника

```
Updates the animation preview in the tooltip
```

<a id="sym-1072918"></a>

## SAssetShortcut::SLATE_BEGIN_ARGS

Source/Editor/Persona/Private/SAssetFamilyShortcutBar.cpp, строка 44 · function

```
SAssetShortcut::SLATE_BEGIN_ARGS(SAssetShortcut)
```

AST · строки 44–45

```
45 Пустое тело функции.
```

<a id="sym-1072919"></a>

## SAssetShortcut::SLATE_END_ARGS

Source/Editor/Persona/Private/SAssetFamilyShortcutBar.cpp, строка 47 · function

```
SAssetShortcut::SLATE_END_ARGS()
```

Границы Ctags · строки 47–178

```
51 Записывает в AssetData значение InAssetData
52 Записывает в AssetFamily значение InAssetFamily
53 Записывает в HostingApp значение InHostingApp
54 Записывает в ThumbnailPoolPtr значение InThumbnailPool
55 Записывает в bPackageDirty значение false
57 Объявляет — FAssetRegistryModule& AssetRegistryModule = FModuleManager::LoadModuleChecked<FAssetRegistryModule>(TEXT("AssetRegistry"));
58 Вызывает AssetRegistryModule.Get().OnFilesLoaded().AddSP(this, &SAssetShortcut::HandleFilesLoaded)
59 Вызывает AssetRegistryModule.Get().OnAssetAdded().AddSP(this, &SAssetShortcut::HandleAssetAdded)
60 Вызывает AssetRegistryModule.Get().OnAssetRemoved().AddSP(this, &SAssetShortcut::HandleAssetRemoved)
61 Вызывает AssetRegistryModule.Get().OnAssetRenamed().AddSP(this, &SAssetShortcut::HandleAssetRenamed)
63 Вызывает GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->OnAssetEditorRequestedOpen().AddSP(this, &SAssetShortcut::HandleAssetOpened)
64 Вызывает AssetFamily->GetOnAssetOpened().AddSP(this, &SAssetShortcut::HandleAssetOpened)
66 Записывает в AssetThumbnail значение MakeShareable(new FAssetThumbnail(InAssetData, AssetShortcutConstants::ThumbnailSize, AssetShortcutConstants::ThumbnailSize, InThumbnailPool))
67 Записывает в AssetThumbnailSmall значение MakeShareable(new FAssetThumbnail(InAssetData, AssetShortcutConstants::ThumbnailSizeSmall, AssetShortcutConstants::ThumbnailSizeSmall, InThumbnailPool))
69 Объявляет — TArray<FAssetData> Assets;
70 Вызывает InAssetFamily->FindAssetsOfType(InAssetData.GetClass(), Assets)
71 Записывает в bMultipleAssetsExist значение Assets.Num() > 1
72 Записывает в AssetDirtyBrush значение FAppStyle::Get().GetBrush("Icons.DirtyBadge")
74 Объявляет — const FToolBarStyle& ToolBarStyle = FAppStyle::Get().GetWidgetStyle<FToolBarStyle>("ToolBar");
76 Операция — ChildSlot [ SNew(SHorizontalBox) // This is the fat button for when there are not multiple options +SHorizontalBox::Slot() .VAlign(VAlign_Center) [ SAssignNew(CheckBox, SCheckBox) .Style(FAppStyle::Get(), "SegmentedCombo.ButtonOnly") .OnCheckStateChanged(this, &SAssetShortcut::HandleOpenAssetShortcut) .IsChecked(this, &SAssetShortcut::GetCheckState) .Visibility(this, &SAssetShortcut::GetSoloButtonVisibility) .ToolTipText(this, &SAssetShortcut::GetButtonTooltip) .Padding(0.0f) [ SNew(SOverlay) + SOverlay::Slot() .VAlign(VAlign_Center) .HAlign(HAlign_Center) .Padding(FMargin(28.f, 4.f)) [ SNew(SImage) .ColorAndOpacity(this, &SAssetShortcut::GetAssetTint) .Image(this, &SAssetShortcut::GetAssetIcon) ] + SOverlay::Slot() .VAlign(VAlign_Bottom) .HAlign(HAlign_Right) .Padding(FMargin(2.f, 2.f)) [ SNew(SImage) .ColorAndOpacity(FSlateColor::UseForeground()) .Image(this, &SAssetShortcut::GetDirtyImage) ] ] ] // This is the left half of the button / combo pair for when there are multiple options +SHorizontalBox::Slot() .VAlign(VAlign_Center) [ SAssignNew(CheckBox, SCheckBox) .Style(FAppStyle::Get(), "SegmentedCombo.Left") .OnCheckStateChanged(this, &SAssetShortcut::HandleOpenAssetShortcut) .IsChecked(this, &SAssetShortcut::GetCheckState) .Visibility(this, &SAssetShortcut::GetComboButtonVisibility) .ToolTipText(this, &SAssetShortcut::GetButtonTooltip) .Padding(0.0f) [ SNew(SOverlay) + SOverlay::Slot() .VAlign(VAlign_Center) .HAlign(HAlign_Center) .Padding(FMargin(16.f, 4.f)) [ SNew(SImage) .ColorAndOpacity(this, &SAssetShortcut::GetAssetTint) .Image(this, &SAssetShortcut::GetAssetIcon) ] + SOverlay::Slot() .VAlign(VAlign_Bottom) .HAlign(HAlign_Right) .Padding(FMargin(2.f, 2.f)) [ SNew(SImage) .ColorAndOpacity(FSlateColor::UseForeground()) .Image(this, &SAssetShortcut::GetDirtyImage) ] ] ] +SHorizontalBox::Slot() .VAlign(VAlign_Center) .AutoWidth() [ SNew(SSeparator) .Visibility(this, &SAssetShortcut::GetComboVisibility) .Thickness(1.0f) .Orientation(EOrientation::Orient_Vertical) ] +SHorizontalBox::Slot() .VAlign(VAlign_Center) .AutoWidth() [ SNew(SComboButton) .Visibility(this, &SAssetShortcut::GetComboVisibility) .ContentPadding(FMargin(7.f, 0.f)) .ForegroundColor(FSlateColor::UseForeground()) .ComboButtonStyle(&FAppStyle::Get(), "SegmentedCombo.Right") .OnGetMenuContent(this, &SAssetShortcut::HandleGetMenuContent) .ToolTipText(LOCTEXT("AssetComboTooltip", "Find other assets of this type and perform asset operations.\nShift-Click to open in new window.")) ] ]
175 Вызывает EnableToolTipForceField(true)
177 Записывает в DirtyStateTimerHandle значение RegisterActiveTimer(1.0f / 10.0f, FWidgetActiveTimerDelegate::CreateSP(this, &SAssetShortcut::HandleRefreshDirtyState))
```

<a id="sym-1072920"></a>

## SAssetShortcut::~SAssetShortcut

Source/Editor/Persona/Private/SAssetFamilyShortcutBar.cpp, строка 180 · function

```
SAssetShortcut::~SAssetShortcut()
```

AST · строки 180–197

```
182 Если (FModuleManager::Get().IsModuleLoaded(TEXT("AssetRegistry")))
184   Объявляет — IAssetRegistry* AssetRegistry = FModuleManager::GetModuleChecked<FAssetRegistryModule>(TEXT("AssetRegistry")).TryGet();
185   Если (AssetRegistry)
187     Вызывает AssetRegistry->OnFilesLoaded().RemoveAll(this)
188     Вызывает AssetRegistry->OnAssetAdded().RemoveAll(this)
189     Вызывает AssetRegistry->OnAssetRemoved().RemoveAll(this)
190     Вызывает AssetRegistry->OnAssetRenamed().RemoveAll(this)
194 Вызывает AssetFamily->GetOnAssetOpened().RemoveAll(this)
195 Вызывает GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->OnAssetEditorRequestedOpen().RemoveAll(this)
196 Вызывает UnRegisterActiveTimer(DirtyStateTimerHandle.ToSharedRef())
```

<a id="sym-1072921"></a>

## SAssetShortcut::HandleOpenAssetShortcut

Source/Editor/Persona/Private/SAssetFamilyShortcutBar.cpp, строка 199 · function

```
void SAssetShortcut::HandleOpenAssetShortcut(ECheckBoxState InState)
```

AST · строки 199–214

```
201 Если (AssetData.IsValid())
203   Если (UObject* AssetObject = AssetData.GetAsset())
205     Объявляет — TArray<UObject*> Assets;
206     Вызывает Assets.Add(AssetObject)
207     Вызывает GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->OpenEditorForAssets(Assets)
209   Иначе
211     Вызывает UE_LOGF(LogAnimation, Error, "Asset cannot be opened: %ls", *AssetData.GetObjectPathString())
```

<a id="sym-1072922"></a>

## SAssetShortcut::GetAssetText

Source/Editor/Persona/Private/SAssetFamilyShortcutBar.cpp, строка 216 · function

```
FText SAssetShortcut::GetAssetText() const
```

AST · строки 216–219

```
218 Возвращает AssetFamily->GetAssetTypeDisplayName(AssetData.GetClass())
```

<a id="sym-1072923"></a>

## SAssetShortcut::GetAssetIcon

Source/Editor/Persona/Private/SAssetFamilyShortcutBar.cpp, строка 221 · function

```
const FSlateBrush * SAssetShortcut::GetAssetIcon() const
```

AST · строки 221–224

```
223 Возвращает AssetFamily->GetAssetTypeDisplayIcon(AssetData.GetClass())
```

<a id="sym-1072924"></a>

## SAssetShortcut::GetAssetTint

Source/Editor/Persona/Private/SAssetFamilyShortcutBar.cpp, строка 226 · function

```
FSlateColor SAssetShortcut::GetAssetTint() const
```

AST · строки 226–233

```
228 Если (GetCheckState() == ECheckBoxState::Checked)
230   Возвращает FSlateColor::UseForeground()
232 Возвращает AssetFamily->GetAssetTypeDisplayTint(AssetData.GetClass())
```

<a id="sym-1072925"></a>

## SAssetShortcut::GetCheckState

Source/Editor/Persona/Private/SAssetFamilyShortcutBar.cpp, строка 235 · function

```
ECheckBoxState SAssetShortcut::GetCheckState() const
```

AST · строки 235–252

```
237 Если (HostingApp.IsValid())
239   Объявляет — const TArray<UObject*>* Objects = HostingApp.Pin()->GetObjectsCurrentlyBeingEdited();
240   Если (Objects != nullptr)
242     Перебор — for (UObject* Object : *Objects)
244       Если (Object->GetPathName().Compare(AssetData.GetObjectPathString(), ESearchCase::IgnoreCase) == 0)
246         Возвращает ECheckBoxState::Checked
251 Возвращает ECheckBoxState::Unchecked
```

<a id="sym-1072926"></a>

## SAssetShortcut::GetAssetTextColor

Source/Editor/Persona/Private/SAssetFamilyShortcutBar.cpp, строка 254 · function

```
FSlateColor SAssetShortcut::GetAssetTextColor() const
```

AST · строки 254–258

```
256 Объявляет — static const FName InvertedForeground("InvertedForeground");
257 Возвращает GetCheckState() == ECheckBoxState::Checked || CheckBox->IsHovered() ? FAppStyle::GetSlateColor(InvertedForeground) : FSlateColor::UseForeground()
```

<a id="sym-1072927"></a>

## SAssetShortcut::HandleGetMenuContent

Source/Editor/Persona/Private/SAssetFamilyShortcutBar.cpp, строка 260 · function

```
TSharedRef<SWidget> SAssetShortcut::HandleGetMenuContent()
```

AST · строки 260–311

```
262 Объявляет — FContentBrowserModule& ContentBrowserModule = FModuleManager::Get().LoadModuleChecked<FContentBrowserModule>(TEXT("ContentBrowser"));
264 Объявляет — const bool bInShouldCloseWindowAfterMenuSelection = true;
265 Объявляет — FMenuBuilder MenuBuilder(bInShouldCloseWindowAfterMenuSelection, nullptr);
267 Вызывает MenuBuilder.BeginSection("AssetActions", LOCTEXT("AssetActionsSection", "Asset Actions"))
269 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("ShowInContentBrowser", "Show In Content Browser"), LOCTEXT("ShowInContentBrowser_ToolTip", "Show this asset in the content browser."), FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.Search"), FUIAction(FExecuteAction::CreateSP(this, &SAssetShortcut::HandleShowInContentBrowser)))
275 Вызывает MenuBuilder.EndSection()
277 Если (bMultipleAssetsExist)
279   Вызывает MenuBuilder.BeginSection("AssetSelection", LOCTEXT("AssetSelectionSection", "Select Asset"))
281   Объявляет — FAssetPickerConfig AssetPickerConfig;
283   Объявляет — UClass* FilterClass = AssetFamily->GetAssetFamilyClass(AssetData.GetClass());
284   Если (FilterClass != nullptr)
286     Вызывает AssetPickerConfig.Filter.ClassPaths.Add(FilterClass->GetClassPathName())
287     Записывает в AssetPickerConfig.Filter.bRecursiveClasses значение true
290   Записывает в AssetPickerConfig.SelectionMode значение ESelectionMode::SingleToggle
291   Записывает в AssetPickerConfig.OnAssetSelected значение FOnAssetSelected::CreateSP(this, &SAssetShortcut::HandleAssetSelectedFromPicker)
292   Записывает в AssetPickerConfig.OnShouldFilterAsset значение FOnShouldFilterAsset::CreateSP(this, &SAssetShortcut::HandleFilterAsset)
293   Записывает в AssetPickerConfig.bAllowNullSelection значение false
294   Записывает в AssetPickerConfig.ThumbnailLabel значение EThumbnailLabel::ClassName
295   Записывает в AssetPickerConfig.InitialAssetViewType значение EAssetViewType::List
296   Записывает в AssetPickerConfig.InitialAssetSelection значение AssetData
298   Вызывает MenuBuilder.AddWidget( SNew(SBox) .WidthOverride(300.f) .HeightOverride(600.f) [ ContentBrowserModule.Get().CreateAssetPicker(AssetPickerConfig) ], FText(), true)
307   Вызывает MenuBuilder.EndSection()
310 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-1072928"></a>

## SAssetShortcut::HandleAssetSelectedFromPicker

Source/Editor/Persona/Private/SAssetFamilyShortcutBar.cpp, строка 313 · function

```
void SAssetShortcut::HandleAssetSelectedFromPicker(const struct FAssetData & InAssetData)
```

AST · строки 313–332

```
315 Если (InAssetData.IsValid())
317   Вызывает FSlateApplication::Get().DismissAllMenus()
319   Объявляет — TArray<UObject*> Assets;
320   Вызывает Assets.Add(InAssetData.GetAsset())
321   Вызывает GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->OpenEditorForAssets(Assets)
323 Иначе
323   Если (AssetData.IsValid())
325     Вызывает FSlateApplication::Get().DismissAllMenus()
328     Объявляет — TArray<UObject*> Assets;
329     Вызывает Assets.Add(AssetData.GetAsset())
330     Вызывает GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->OpenEditorForAssets(Assets)
```

<a id="sym-1072929"></a>

## SAssetShortcut::HandleFilterAsset

Source/Editor/Persona/Private/SAssetFamilyShortcutBar.cpp, строка 334 · function

```
bool SAssetShortcut::HandleFilterAsset(const struct FAssetData & InAssetData)
```

AST · строки 334–337

```
336 Возвращает !AssetFamily->IsAssetCompatible(InAssetData)
```

<a id="sym-1072930"></a>

## SAssetShortcut::GetSoloButtonVisibility

Source/Editor/Persona/Private/SAssetFamilyShortcutBar.cpp, строка 339 · function

```
EVisibility SAssetShortcut::GetSoloButtonVisibility() const
```

AST · строки 339–342

```
341 Возвращает AssetData.IsValid() && !bMultipleAssetsExist ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-1072931"></a>

## SAssetShortcut::GetComboButtonVisibility

Source/Editor/Persona/Private/SAssetFamilyShortcutBar.cpp, строка 344 · function

```
EVisibility SAssetShortcut::GetComboButtonVisibility() const
```

AST · строки 344–347

```
346 Возвращает AssetData.IsValid() && bMultipleAssetsExist ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-1072932"></a>

## SAssetShortcut::GetComboVisibility

Source/Editor/Persona/Private/SAssetFamilyShortcutBar.cpp, строка 349 · function

```
EVisibility SAssetShortcut::GetComboVisibility() const
```

AST · строки 349–352

```
351 Возвращает bMultipleAssetsExist && AssetData.IsValid() ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-1072933"></a>

## SAssetShortcut::HandleFilesLoaded

Source/Editor/Persona/Private/SAssetFamilyShortcutBar.cpp, строка 354 · function

```
void SAssetShortcut::HandleFilesLoaded()
```

AST · строки 354–359

```
356 Объявляет — TArray<FAssetData> Assets;
357 Вызывает AssetFamily->FindAssetsOfType(AssetData.GetClass(), Assets)
358 Записывает в bMultipleAssetsExist значение Assets.Num() > 1
```

<a id="sym-1072934"></a>

## SAssetShortcut::HandleAssetRemoved

Source/Editor/Persona/Private/SAssetFamilyShortcutBar.cpp, строка 361 · function

```
void SAssetShortcut::HandleAssetRemoved(const FAssetData & InAssetData)
```

AST · строки 361–369

```
363 Если (AssetFamily->IsAssetCompatible(InAssetData))
365   Объявляет — TArray<FAssetData> Assets;
366   Вызывает AssetFamily->FindAssetsOfType(AssetData.GetClass(), Assets)
367   Записывает в bMultipleAssetsExist значение Assets.Num() > 1
```

<a id="sym-1072935"></a>

## SAssetShortcut::HandleAssetRenamed

Source/Editor/Persona/Private/SAssetFamilyShortcutBar.cpp, строка 371 · function

```
void SAssetShortcut::HandleAssetRenamed(const FAssetData & InAssetData,const FString & InOldObjectPath)
```

AST · строки 371–382

```
373 Если (AssetFamily->IsAssetCompatible(InAssetData))
375   Если (InOldObjectPath == AssetData.GetObjectPathString())
377     Записывает в AssetData значение InAssetData
379     Вызывает RegenerateThumbnail()
```

<a id="sym-1072936"></a>

## SAssetShortcut::HandleAssetAdded

Source/Editor/Persona/Private/SAssetFamilyShortcutBar.cpp, строка 384 · function

```
void SAssetShortcut::HandleAssetAdded(const FAssetData & InAssetData)
```

AST · строки 384–396

```
386 Объявляет — const IAssetRegistry& AssetRegistry = FModuleManager::LoadModuleChecked<FAssetRegistryModule>("AssetRegistry").Get();
387 Если (!AssetRegistry.IsLoadingAssets())
389   Если (AssetFamily->IsAssetCompatible(InAssetData))
391     Объявляет — TArray<FAssetData> Assets;
392     Вызывает AssetFamily->FindAssetsOfType(AssetData.GetClass(), Assets)
393     Записывает в bMultipleAssetsExist значение Assets.Num() > 1
```

<a id="sym-1072937"></a>

## SAssetShortcut::HandleShowInContentBrowser

Source/Editor/Persona/Private/SAssetFamilyShortcutBar.cpp, строка 398 · function

```
void SAssetShortcut::HandleShowInContentBrowser()
```

AST · строки 398–404

```
400 Объявляет — FContentBrowserModule& ContentBrowserModule = FModuleManager::Get().LoadModuleChecked<FContentBrowserModule>(TEXT("ContentBrowser"));
401 Объявляет — TArray<FAssetData> Assets;
402 Вызывает Assets.Add(AssetData)
403 Вызывает ContentBrowserModule.Get().SyncBrowserToAssets(Assets)
```

<a id="sym-1072938"></a>

## SAssetShortcut::HandleAssetOpened

Source/Editor/Persona/Private/SAssetFamilyShortcutBar.cpp, строка 406 · function

```
void SAssetShortcut::HandleAssetOpened(UObject * InAsset)
```

AST · строки 406–417

```
408 Объявляет — const FAssetData InAssetData(InAsset);
410 Если (AssetFamily.IsValid() && AssetFamily->IsAssetCompatible(InAssetData))
412   Если (AssetFamily->FindAssetOfType(InAsset->GetClass()) == InAssetData)
414     Вызывает RefreshAsset()
```

<a id="sym-1072939"></a>

## SAssetShortcut::GetThumbnailVisibility

Source/Editor/Persona/Private/SAssetFamilyShortcutBar.cpp, строка 419 · function

```
EVisibility SAssetShortcut::GetThumbnailVisibility() const
```

AST · строки 419–422

```
421 Возвращает FMultiBoxSettings::UseSmallToolBarIcons.Get() ? EVisibility::Collapsed : EVisibility::Visible
```

<a id="sym-1072940"></a>

## SAssetShortcut::GetSmallThumbnailVisibility

Source/Editor/Persona/Private/SAssetFamilyShortcutBar.cpp, строка 424 · function

```
EVisibility SAssetShortcut::GetSmallThumbnailVisibility() const
```

AST · строки 424–427

```
426 Возвращает FMultiBoxSettings::UseSmallToolBarIcons.Get() ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-1072941"></a>

## SAssetShortcut::GetDirtyImage

Source/Editor/Persona/Private/SAssetFamilyShortcutBar.cpp, строка 429 · function

```
const FSlateBrush * SAssetShortcut::GetDirtyImage() const
```

Выбирает возвращаемое выражение по условию bPackageDirty. При истинном условии вычисляется AssetDirtyBrush, при ложном — nullptr.

AST · строки 429–432

```
431 Возвращает bPackageDirty ? AssetDirtyBrush : nullptr
```

<a id="sym-1072942"></a>

## SAssetShortcut::RefreshAsset

Source/Editor/Persona/Private/SAssetFamilyShortcutBar.cpp, строка 434 · function

```
void SAssetShortcut::RefreshAsset()
```

AST · строки 434–465

```
436 Если (HostingApp.IsValid())
439   Объявляет — bool bAssetBeingEdited = false;
440   Объявляет — const TArray<UObject*>* Objects = HostingApp.Pin()->GetObjectsCurrentlyBeingEdited();
441   Если (Objects != nullptr)
443     Перебор — for (UObject* Object : *Objects)
445       Если (FAssetData(Object) == AssetData)
447         Записывает в bAssetBeingEdited значение true
448         Выходит из ближайшего цикла или switch — break;
454   Если (!bAssetBeingEdited)
456     Объявляет — FAssetData NewAssetData = AssetFamily->FindAssetOfType(AssetData.GetClass());
457     Если (NewAssetData != AssetData)
459       Записывает в AssetData значение NewAssetData
461       Вызывает RegenerateThumbnail()
```

<a id="sym-1072943"></a>

## SAssetShortcut::RegenerateThumbnail

Source/Editor/Persona/Private/SAssetFamilyShortcutBar.cpp, строка 467 · function

```
void SAssetShortcut::RegenerateThumbnail()
```

AST · строки 467–474

```
469 Если (AssetData.IsValid())
471   Записывает в AssetThumbnail значение MakeShareable(new FAssetThumbnail(AssetData, AssetShortcutConstants::ThumbnailSize, AssetShortcutConstants::ThumbnailSize, ThumbnailPoolPtr.Pin()))
472   Записывает в AssetThumbnailSmall значение MakeShareable(new FAssetThumbnail(AssetData, AssetShortcutConstants::ThumbnailSizeSmall, AssetShortcutConstants::ThumbnailSizeSmall, ThumbnailPoolPtr.Pin()))
```

<a id="sym-1072944"></a>

## SAssetShortcut::HandleRefreshDirtyState

Source/Editor/Persona/Private/SAssetFamilyShortcutBar.cpp, строка 476 · function

```
EActiveTimerReturnType SAssetShortcut::HandleRefreshDirtyState(double InCurrentTime,float InDeltaTime)
```

AST · строки 476–492

```
478 Если (AssetData.IsAssetLoaded())
480   Если (!AssetPackage.IsValid())
482     Записывает в AssetPackage значение AssetData.GetPackage()
485   Если (AssetPackage.IsValid())
487     Записывает в bPackageDirty значение AssetPackage->IsDirty()
491 Возвращает EActiveTimerReturnType::Continue
```

<a id="sym-1072945"></a>

## SAssetShortcut::GetButtonTooltip

Source/Editor/Persona/Private/SAssetFamilyShortcutBar.cpp, строка 494 · function

```
FText SAssetShortcut::GetButtonTooltip() const
```

AST · строки 494–497

```
496 Возвращает FText::Format(LOCTEXT("AssetTooltipFormat", "{0}\n{1}"), FText::FromName(AssetData.AssetName), FText::FromString(AssetData.GetFullName()))
```

<a id="sym-1072946"></a>

## SAssetFamilyShortcutBar::Construct

Source/Editor/Persona/Private/SAssetFamilyShortcutBar.cpp, строка 538 · function

```
void SAssetFamilyShortcutBar::Construct(const FArguments & InArgs,const TSharedRef<FWorkflowCentricApplication> & InHostingApp,const TSharedRef<IAssetFamily> & InAssetFamily)
```

AST · строки 538–555

```
540 Записывает в WeakHostingApp значение InHostingApp
541 Записывает в AssetFamily значение InAssetFamily
543 Записывает в ThumbnailPool значение MakeShareable(new FAssetThumbnailPool(16))
545 Вызывает InAssetFamily->GetOnAssetFamilyChanged().AddSP(this, &SAssetFamilyShortcutBar::OnAssetFamilyChanged)
547 Записывает в HorizontalBox значение SNew(SHorizontalBox)
549 Вызывает BuildShortcuts()
551 Операция — ChildSlot [ HorizontalBox.ToSharedRef() ]
```

<a id="sym-1072947"></a>

## SAssetFamilyShortcutBar::BuildShortcuts

Source/Editor/Persona/Private/SAssetFamilyShortcutBar.cpp, строка 557 · function

```
void SAssetFamilyShortcutBar::BuildShortcuts()
```

AST · строки 557–587

```
559 Объявляет — TArray<UClass*> AssetTypes;
560 Вызывает AssetFamily->GetAssetTypes(AssetTypes)
562 Перебор — for (UClass* Class : AssetTypes)
564   Объявляет — FAssetData AssetData = AssetFamily->FindAssetOfType(Class);
565   Операция — HorizontalBox->AddSlot() .AutoWidth() .Padding(0.0f, 4.0f, 16.0f, 4.0f) [ SNew(SAssetShortcut, WeakHostingApp.Pin().ToSharedRef(), AssetFamily.ToSharedRef(), AssetData, ThumbnailPool.ToSharedRef()) .Visibility_Lambda([Class]() { IAssetTools& AssetTools = FModuleManager::LoadModuleChecked<FAssetToolsModule>("AssetTools").Get(); bool bIsVisible = false; TWeakPtr<IAssetTypeActions> AssetTypeActions = AssetTools.GetAssetTypeActionsForClass(Class); if (AssetTypeActions.IsValid()) { if (const UClass* SupportedClass = AssetTypeActions.Pin()->GetSupportedClass()) { bIsVisible = AssetTools.GetAssetClassPathPermissionList(EAssetClassAction::ViewAsset)->PassesFilter(SupportedClass->GetClassPathName().ToString()); } } return bIsVisible ? EVisibility::Visible : EVisibility::Collapsed; }) ]
```

<a id="sym-1072948"></a>

## SAssetFamilyShortcutBar::BuildShortcuts::__anon189034630102

Source/Editor/Persona/Private/SAssetFamilyShortcutBar.cpp, строка 571 · function

```
SAssetFamilyShortcutBar::BuildShortcuts::__anon189034630102()
```

Лямбда AST · строки 571–584

```
570 Захват лямбды — [Class]
572 Объявляет — IAssetTools& AssetTools = FModuleManager::LoadModuleChecked<FAssetToolsModule>("AssetTools").Get();
574 Объявляет — bool bIsVisible = false;
575 Объявляет — TWeakPtr<IAssetTypeActions> AssetTypeActions = AssetTools.GetAssetTypeActionsForClass(Class);
576 Если (AssetTypeActions.IsValid())
578   Если (const UClass* SupportedClass = AssetTypeActions.Pin()->GetSupportedClass())
580     Записывает в bIsVisible значение AssetTools.GetAssetClassPathPermissionList(EAssetClassAction::ViewAsset)->PassesFilter(SupportedClass->GetClassPathName().ToString())
583 Возвращает bIsVisible ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-1072949"></a>

## SAssetFamilyShortcutBar::OnAssetFamilyChanged

Source/Editor/Persona/Private/SAssetFamilyShortcutBar.cpp, строка 589 · function

```
void SAssetFamilyShortcutBar::OnAssetFamilyChanged()
```

AST · строки 589–603

```
591 Вызывает HorizontalBox->ClearChildren()
593 Объявляет — const TArray<UObject*>* CurrentObjects = WeakHostingApp.Pin()->GetObjectsCurrentlyBeingEdited();
594 Если (CurrentObjects && CurrentObjects->Num() > 0 && (*CurrentObjects)[0])
596   Вызывает AssetFamily->GetOnAssetFamilyChanged().RemoveAll((this))
597   Вызывает AssetFamily.Reset()
598   Записывает в AssetFamily значение FPersonaAssetFamilyManager::Get().CreatePersonaAssetFamily((*CurrentObjects)[0])
599   Вызывает AssetFamily->GetOnAssetFamilyChanged().AddSP(this, &SAssetFamilyShortcutBar::OnAssetFamilyChanged)
601   Вызывает BuildShortcuts()
```

<a id="sym-1072950"></a>

## SAssetFamilyShortcutBar::SLATE_BEGIN_ARGS

Source/Editor/Persona/Private/SAssetFamilyShortcutBar.h, строка 16 · function

```
SAssetFamilyShortcutBar::SLATE_BEGIN_ARGS(SAssetFamilyShortcutBar)
```

AST · строки 16–17

```
17 Пустое тело функции.
```

<a id="sym-1072951"></a>

## SAssetFamilyShortcutBar::SLATE_END_ARGS

Source/Editor/Persona/Private/SAssetFamilyShortcutBar.h, строка 19 · prototype

```
SAssetFamilyShortcutBar::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-1072952"></a>

## SAssetFamilyShortcutBar::BuildShortcuts

Source/Editor/Persona/Private/SAssetFamilyShortcutBar.h, строка 24 · prototype

```
void SAssetFamilyShortcutBar::BuildShortcuts()
```

[Разбор связанной реализации](symbols-1073.md#sym-1072947)

<a id="sym-1072953"></a>

## SAssetFamilyShortcutBar::OnAssetFamilyChanged

Source/Editor/Persona/Private/SAssetFamilyShortcutBar.h, строка 26 · prototype

```
void SAssetFamilyShortcutBar::OnAssetFamilyChanged()
```

[Разбор связанной реализации](symbols-1073.md#sym-1072949)

<a id="sym-1072954"></a>

## SBoneMappingListRow::Construct

Source/Editor/Persona/Private/SBoneMappingBase.cpp, строка 26 · function

```
void SBoneMappingListRow::Construct(const FArguments & InArgs,const TSharedRef<STableViewBase> & InOwnerTableView)
```

AST · строки 26–38

```
28 Записывает в Item значение InArgs._Item
29 Записывает в BoneMappingListView значение InArgs._BoneMappingListView
30 Записывает в OnBoneMappingChanged значение InArgs._OnBoneMappingChanged
31 Записывает в OnGetBoneMapping значение InArgs._OnGetBoneMapping
32 Записывает в OnGetReferenceSkeleton значение InArgs._OnGetReferenceSkeleton
33 Записывает в OnGetFilteredText значение InArgs._OnGetFilteredText
35 Вызывает check( Item.IsValid() )
37 Вызывает SMultiColumnTableRow< FDisplayedBoneMappingInfoPtr >::Construct( FSuperRowType::FArguments(), InOwnerTableView )
```

<a id="sym-1072955"></a>

## SBoneMappingListRow::GenerateWidgetForColumn

Source/Editor/Persona/Private/SBoneMappingBase.cpp, строка 40 · function

```
TSharedRef<SWidget> SBoneMappingListRow::GenerateWidgetForColumn(const FName & ColumnName)
```

AST · строки 40–95

```
42 Если ( ColumnName == ColumnId_NodeNameLabel )
44   Объявляет — TSharedPtr< SInlineEditableTextBlock > InlineWidget;
45   Объявляет — TSharedRef< SWidget > NewWidget = SNew( SVerticalBox ) + SVerticalBox::Slot() .AutoHeight() .Padding( 0.0f, 4.0f ) .VAlign( VAlign_Center ) [ SAssignNew(InlineWidget, SInlineEditableTextBlock) .Text( FText::FromString(Item->GetDisplayName()) ) .HighlightText( this, &SBoneMappingListRow::GetFilterText ) .IsReadOnly(true) .IsSelected(this, &SMultiColumnTableRow< FDisplayedBoneMappingInfoPtr >::IsSelectedExclusively) ];
60   Возвращает NewWidget
62 Иначе
66   Возвращает SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .Padding(0.0f, 1.0f) .VAlign(VAlign_Center) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() [ SNew(SBoneSelectionWidget) .ToolTipText(FText::Format(LOCTEXT("BoneSelectinWidget", "Select Bone for node {0}"), FText::FromString(Item->GetDisplayName()))) .OnBoneSelectionChanged(this, &SBoneMappingListRow::OnBoneSelectionChanged) .OnGetSelectedBone(this, &SBoneMappingListRow::GetSelectedBone) .OnGetReferenceSkeleton(OnGetReferenceSkeleton) .bShowVirtualBones(false) ] +SHorizontalBox::Slot() .AutoWidth() [ SNew(SButton) .OnClicked(FOnClicked::CreateSP(this, &SBoneMappingListRow::OnClearButtonClicked)) .Text(FText::FromString(TEXT("x"))) ] ]
```

<a id="sym-1072956"></a>

## SBoneMappingListRow::OnClearButtonClicked

Source/Editor/Persona/Private/SBoneMappingBase.cpp, строка 97 · function

```
FReply SBoneMappingListRow::OnClearButtonClicked()
```

AST · строки 97–105

```
99 Если (OnBoneMappingChanged.IsBound())
101   Вызывает OnBoneMappingChanged.Execute(Item->GetNodeName(), NAME_None)
104 Возвращает FReply::Handled()
```

<a id="sym-1072957"></a>

## SBoneMappingListRow::OnBoneSelectionChanged

Source/Editor/Persona/Private/SBoneMappingBase.cpp, строка 107 · function

```
void SBoneMappingListRow::OnBoneSelectionChanged(FName Name)
```

AST · строки 107–113

```
109 Если (OnBoneMappingChanged.IsBound())
111   Вызывает OnBoneMappingChanged.Execute(Item->GetNodeName(), Name)
```

<a id="sym-1072958"></a>

## SBoneMappingListRow::GetSelectedBone

Source/Editor/Persona/Private/SBoneMappingBase.cpp, строка 115 · function

```
FName SBoneMappingListRow::GetSelectedBone(bool & bMultipleValues) const
```

AST · строки 115–123

```
117 Если (OnGetBoneMapping.IsBound())
119   Возвращает OnGetBoneMapping.Execute(Item->GetNodeName())
122 Возвращает NAME_None
```

<a id="sym-1072959"></a>

## SBoneMappingListRow::GetFilterText

Source/Editor/Persona/Private/SBoneMappingBase.cpp, строка 125 · function

```
FText SBoneMappingListRow::GetFilterText() const
```

AST · строки 125–133

```
127 Если (OnGetFilteredText.IsBound())
129   Возвращает OnGetFilteredText.Execute()
132 Возвращает FText::GetEmpty()
```

<a id="sym-1072960"></a>

## SBoneMappingBase::Construct

Source/Editor/Persona/Private/SBoneMappingBase.cpp, строка 138 · function

```
void SBoneMappingBase::Construct(const FArguments & InArgs,FSimpleMulticastDelegate & InOnPostUndo)
```

AST · строки 138–188

```
140 Записывает в OnGetReferenceSkeletonDelegate значение InArgs._OnGetReferenceSkeleton
141 Записывает в OnGetBoneMappingDelegate значение InArgs._OnGetBoneMapping
142 Записывает в OnBoneMappingChangedDelegate значение InArgs._OnBoneMappingChanged
143 Записывает в OnCreateBoneMappingDelegate значение InArgs._OnCreateBoneMapping
145 Вызывает InOnPostUndo.Add(FSimpleDelegate::CreateSP( this, &SBoneMappingBase::PostUndo ) )
147 Операция — ChildSlot [ SNew( SVerticalBox ) // now show bone mapping + SVerticalBox::Slot() .AutoHeight() .Padding(0,2) [ SNew(SHorizontalBox) // Filter entry +SHorizontalBox::Slot() .FillWidth( 1 ) [ SAssignNew( NameFilterBox, SSearchBox ) .SelectAllTextWhenFocused( true ) .OnTextChanged( this, &SBoneMappingBase::OnFilterTextChanged ) .OnTextCommitted( this, &SBoneMappingBase::OnFilterTextCommitted ) ] ] + SVerticalBox::Slot() .FillHeight( 1.0f ) // This is required to make the scrollbar work, as content overflows Slate containers by default [ SAssignNew( BoneMappingListView, SBoneMappingListType ) .ListItemsSource( &BoneMappingList ) .OnGenerateRow( this, &SBoneMappingBase::GenerateBoneMappingRow ) .HeaderRow ( SNew( SHeaderRow ) + SHeaderRow::Column( ColumnId_NodeNameLabel ) .DefaultLabel( LOCTEXT( "BoneMappingBase_SourceNameLabel", "Source" ) ) .FixedWidth(150.f) + SHeaderRow::Column( ColumnID_BoneNameLabel ) .DefaultLabel( LOCTEXT( "BoneMappingBase_TargetNameLabel", "Target" ) ) ) ] ]
187 Вызывает RefreshBoneMappingList()
```

<a id="sym-1072961"></a>

## SBoneMappingBase::OnFilterTextChanged

Source/Editor/Persona/Private/SBoneMappingBase.cpp, строка 190 · function

```
void SBoneMappingBase::OnFilterTextChanged(const FText & SearchText)
```

AST · строки 190–200

```
195 Если (FilterText.CompareToCaseIgnored(SearchText) != 0)
197   Записывает в FilterText значение SearchText
198   Вызывает RefreshBoneMappingList()
```

<a id="sym-1072962"></a>

## SBoneMappingBase::OnFilterTextCommitted

Source/Editor/Persona/Private/SBoneMappingBase.cpp, строка 202 · function

```
void SBoneMappingBase::OnFilterTextCommitted(const FText & SearchText,ETextCommit::Type CommitInfo)
```

Передаёт управление OnFilterTextChanged с аргументами  SearchText . Сам вызов записан как отдельная инструкция.

AST · строки 202–206

```
205 Вызывает OnFilterTextChanged( SearchText )
```

<a id="sym-1072963"></a>

## SBoneMappingBase::GenerateBoneMappingRow

Source/Editor/Persona/Private/SBoneMappingBase.cpp, строка 208 · function

```
TSharedRef<ITableRow> SBoneMappingBase::GenerateBoneMappingRow(TSharedPtr<FDisplayedBoneMappingInfo> InInfo,const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 208–220

```
210 Вызывает check( InInfo.IsValid() )
212 Возвращает SNew(SBoneMappingListRow, OwnerTable) .Item(InInfo) .BoneMappingListView(BoneMappingListView) .OnBoneMappingChanged(OnBoneMappingChangedDelegate) .OnGetBoneMapping(OnGetBoneMappingDelegate) .OnGetReferenceSkeleton(OnGetReferenceSkeletonDelegate) .OnGetFilteredText(this, &SBoneMappingBase::GetFilterText)
```

<a id="sym-1072964"></a>

## SBoneMappingBase::RefreshBoneMappingList

Source/Editor/Persona/Private/SBoneMappingBase.cpp, строка 222 · function

```
void SBoneMappingBase::RefreshBoneMappingList()
```

AST · строки 222–227

```
224 Вызывает OnCreateBoneMappingDelegate.ExecuteIfBound(FilterText.ToString(), BoneMappingList)
226 Вызывает BoneMappingListView->RequestListRefresh()
```

<a id="sym-1072965"></a>

## SBoneMappingBase::PostUndo

Source/Editor/Persona/Private/SBoneMappingBase.cpp, строка 229 · function

```
void SBoneMappingBase::PostUndo()
```

Передаёт управление RefreshBoneMappingList без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 229–232

```
231 Вызывает RefreshBoneMappingList()
```

<a id="sym-1072966"></a>

## SCreateClothingSettingsPanel::Construct

Source/Editor/Persona/Private/SCreateClothingSettingsPanel.cpp, строка 24 · function

```
void SCreateClothingSettingsPanel::Construct(const FArguments & InArgs)
```

AST · строки 24–102

```
26 Вызывает check(InArgs._LodIndex != INDEX_NONE && InArgs._SectionIndex != INDEX_NONE)
28 Объявляет — FPropertyEditorModule& PropertyEditorModule = FModuleManager::GetModuleChecked<FPropertyEditorModule>("PropertyEditor");
30 Объявляет — TSharedPtr<IStructureDetailsView> StructureDetailsView;
32 Записывает в OnCreateDelegate значение InArgs._OnCreateRequested
34 Записывает в bIsSubImport значение InArgs._bIsSubImport
36 Записывает в BuildParams.LodIndex значение InArgs._LodIndex
37 Записывает в BuildParams.SourceSection значение InArgs._SectionIndex
39 Объявляет — FDetailsViewArgs DetailsViewArgs;
41 Записывает в DetailsViewArgs.bAllowSearch значение false
42 Записывает в DetailsViewArgs.bHideSelectionTip значение true
43 Записывает в DetailsViewArgs.bLockable значение false
44 Записывает в DetailsViewArgs.bSearchInitialKeyFocus значение true
45 Записывает в DetailsViewArgs.bUpdatesFromSelection значение false
46 Записывает в DetailsViewArgs.NotifyHook значение nullptr
47 Записывает в DetailsViewArgs.bShowOptions значение true
48 Записывает в DetailsViewArgs.bShowModifiedPropertiesOption значение false
49 Записывает в DetailsViewArgs.bShowScrollBar значение false
52 Объявляет — FStructureDetailsViewArgs StructureViewArgs;
54 Записывает в StructureViewArgs.bShowObjects значение true
55 Записывает в StructureViewArgs.bShowAssets значение true
56 Записывает в StructureViewArgs.bShowClasses значение true
57 Записывает в StructureViewArgs.bShowInterfaces значение true
60 Записывает в StructureDetailsView значение PropertyEditorModule.CreateStructureDetailView(DetailsViewArgs, StructureViewArgs, nullptr)
62 Вызывает StructureDetailsView->GetDetailsView()->SetGenericLayoutDetailsDelegate(FOnGetDetailCustomizationInstance::CreateStatic(&FClothCreateSettingsCustomization::MakeInstance, InArgs._Mesh, InArgs._bIsSubImport))
64 Записывает в BuildParams.AssetName значение InArgs._MeshName + TEXT("_Clothing")
65 Записывает в BuildParams.PhysicsAsset значение InArgs._Mesh->GetPhysicsAsset()
67 Объявляет — FStructOnScope* Struct = new FStructOnScope(FSkeletalMeshClothBuildParams::StaticStruct(), (uint8*)&BuildParams);
68 Вызывает StructureDetailsView->SetStructureData(MakeShareable(Struct))
70 Операция — this->ChildSlot [ SNew(SBox) .MinDesiredWidth(300.0f) [ SNew(SVerticalBox) +SVerticalBox::Slot() .MaxHeight(500.0f) .Padding(2.f) [ StructureDetailsView->GetWidget()->AsShared() ] +SVerticalBox::Slot() .AutoHeight() .Padding(2.f) .HAlign(HAlign_Right) [ SNew(SUniformGridPanel) .SlotPadding(2.f) +SUniformGridPanel::Slot(0, 0) [ SNew(SButton) .Text(LOCTEXT("Label_Create", "Create")) .OnClicked(this, &SCreateClothingSettingsPanel::OnCreateClicked) .ToolTipText(this, &SCreateClothingSettingsPanel::GetCreateButtonTooltip) .IsEnabled(this, &SCreateClothingSettingsPanel::CanCreateClothing) ] ] ] ]
```

<a id="sym-1072967"></a>

## SCreateClothingSettingsPanel::GetCreateButtonTooltip

Source/Editor/Persona/Private/SCreateClothingSettingsPanel.cpp, строка 104 · function

```
FText SCreateClothingSettingsPanel::GetCreateButtonTooltip() const
```

AST · строки 104–123

```
106 Если (CanCreateClothing())
108   Если (bIsSubImport)
110     Возвращает LOCTEXT("CreateTooltip_NewLod", "Create new simulation mesh for the specified asset and LOD.")
112   Иначе
114     Возвращает LOCTEXT("CreateTooltip_NewAsset", "Create new clothing asset from selected section.")
117 Иначе
117   Если (bIsSubImport)
119     Возвращает LOCTEXT("CreateTooltip_NewLodInvalid", "Select an asset and LOD level to create a simulation mesh.")
122 Возвращает FText::GetEmpty()
```

<a id="sym-1072968"></a>

## SCreateClothingSettingsPanel::CanCreateClothing

Source/Editor/Persona/Private/SCreateClothingSettingsPanel.cpp, строка 125 · function

```
bool SCreateClothingSettingsPanel::CanCreateClothing() const
```

AST · строки 125–135

```
128 Если (bIsSubImport)
130   Возвращает BuildParams.TargetAsset.IsValid() && BuildParams.TargetLod != INDEX_NONE
134 Возвращает true
```

<a id="sym-1072969"></a>

## SCreateClothingSettingsPanel::OnCreateClicked

Source/Editor/Persona/Private/SCreateClothingSettingsPanel.cpp, строка 137 · function

```
FReply SCreateClothingSettingsPanel::OnCreateClicked()
```

AST · строки 137–142

```
139 Вызывает OnCreateDelegate.ExecuteIfBound(BuildParams)
141 Возвращает FReply::Handled()
```

<a id="sym-1072970"></a>

## FClothCreateSettingsCustomization::OnGetTargetAssetMenu

Source/Editor/Persona/Private/SCreateClothingSettingsPanel.cpp, строка 144 · function

```
TSharedRef<SWidget> FClothCreateSettingsCustomization::OnGetTargetAssetMenu()
```

AST · строки 144–167

```
146 Объявляет — FMenuBuilder Builder(true, nullptr, TSharedPtr<FExtender>(), true);
148 Вызывает Builder.BeginSection(TEXT("TargetAssetDropdown"), LOCTEXT("TargetAssetMenuHeader", "Available Assets"))
150 Если (const USkeletalMesh* const Mesh = MeshPtr.Get())
152   Объявляет — const int32 NumCloths = Mesh->GetMeshClothingAssets().Num();
153   Цикл — for (int32 ClothIndex = 0; ClothIndex < NumCloths; ++ClothIndex)
155     Если (const UClothingAssetCommon* const ClothingAsset = Cast<const UClothingAssetCommon>(Mesh->GetMeshClothingAssets()[ClothIndex]))
157       Объявляет — FUIAction Action;
158       Записывает в Action.ExecuteAction значение FExecuteAction::CreateSP(this, &FClothCreateSettingsCustomization::OnAssetSelected, ClothIndex)
159       Вызывает Builder.AddMenuEntry(FText::FromString(ClothingAsset->GetName()), LOCTEXT("TargetAsset_Tooltip", "Select this clothing as the target to import to."), FSlateIcon(), Action)
164 Вызывает Builder.EndSection()
166 Возвращает Builder.MakeWidget()
```

<a id="sym-1072971"></a>

## FClothCreateSettingsCustomization::GetTargetAssetText

Source/Editor/Persona/Private/SCreateClothingSettingsPanel.cpp, строка 169 · function

```
FText FClothCreateSettingsCustomization::GetTargetAssetText() const
```

AST · строки 169–181

```
171 Вызывает check(ParamsStruct)
173 Если (UClothingAssetBase* Target = ParamsStruct->TargetAsset.Get())
175   Возвращает FText::FromString(Target->GetName())
177 Иначе
179   Возвращает LOCTEXT("SelectAssetPrompt", "Select target clothing...")
```

<a id="sym-1072972"></a>

## FClothCreateSettingsCustomization::OnAssetSelected

Source/Editor/Persona/Private/SCreateClothingSettingsPanel.cpp, строка 183 · function

```
void FClothCreateSettingsCustomization::OnAssetSelected(int32 InMeshClothingIndex)
```

AST · строки 183–199

```
185 Вызывает check(ParamsStruct)
187 Если (USkeletalMesh* Mesh = MeshPtr.Get())
189   Если (Mesh->GetMeshClothingAssets().IsValidIndex(InMeshClothingIndex) && Mesh->GetMeshClothingAssets()[InMeshClothingIndex])
192     Если (ParamsStruct->TargetAsset != Mesh->GetMeshClothingAssets()[InMeshClothingIndex])
194       Записывает в ParamsStruct->TargetAsset значение Mesh->GetMeshClothingAssets()[InMeshClothingIndex]
195       Записывает в ParamsStruct->TargetLod значение INDEX_NONE
```

<a id="sym-1072973"></a>

## FClothCreateSettingsCustomization::OnGetTargetLodMenu

Source/Editor/Persona/Private/SCreateClothingSettingsPanel.cpp, строка 201 · function

```
TSharedRef<SWidget> FClothCreateSettingsCustomization::OnGetTargetLodMenu()
```

AST · строки 201–239

```
203 Вызывает check(ParamsStruct)
205 Объявляет — const USkeletalMesh* const Mesh = MeshPtr.Get();
207 Объявляет — FMenuBuilder Builder(true, nullptr, TSharedPtr<FExtender>(), true);
209 Вызывает Builder.BeginSection(TEXT("TargetLodDropdown"), LOCTEXT("TargetLodMenuHeader", "Available LODs"))
211 Если (const UClothingAssetCommon* const ClothingAsset = Cast<const UClothingAssetCommon>(ParamsStruct->TargetAsset.Get()))
213   Объявляет — const int32 NumLodEntries = ClothingAsset->GetNumLods();
214   Цикл — for(int32 LodEntryIndex = 0; LodEntryIndex < NumLodEntries + 1; ++LodEntryIndex)
216     Объявляет — FText EntryText;
217     Объявляет — FText EntryTooltip;
219     Если (LodEntryIndex < NumLodEntries)
221       Записывает в EntryText значение FText::Format(LOCTEXT("LodEntryTextReplace", "Replace LOD {0}"), FText::AsNumber(LodEntryIndex))
222       Записывает в EntryTooltip значение FText::Format(LOCTEXT("ImportLodReplaceTooltip", "Replace the simulation mesh in LOD {0} of {1} with this section."), FText::AsNumber(LodEntryIndex), FText::FromString(ClothingAsset->GetName()))
224     Иначе
226       Записывает в EntryText значение FText::Format(LOCTEXT("LodEntryTextAdd", "Add LOD {0}"), FText::AsNumber(LodEntryIndex))
227       Записывает в EntryTooltip значение LOCTEXT("ImportLodNewTooltip", "Use the selected section to add a as a new LOD")
230     Объявляет — FUIAction Action;
231     Записывает в Action.ExecuteAction значение FExecuteAction::CreateSP(this, &FClothCreateSettingsCustomization::OnLodSelected, LodEntryIndex)
232     Вызывает Builder.AddMenuEntry(EntryText, EntryTooltip, FSlateIcon(), Action)
236 Вызывает Builder.EndSection()
238 Возвращает Builder.MakeWidget()
```

<a id="sym-1072974"></a>

## FClothCreateSettingsCustomization::GetTargetLodText

Source/Editor/Persona/Private/SCreateClothingSettingsPanel.cpp, строка 241 · function

```
FText FClothCreateSettingsCustomization::GetTargetLodText() const
```

AST · строки 241–256

```
243 Вызывает check(ParamsStruct)
245 Если (!CanSelectLod())
247   Возвращает LOCTEXT("LodMenuSelectAsset", "Select an Asset")
250 Если (ParamsStruct->TargetLod == INDEX_NONE)
252   Возвращает LOCTEXT("SelectALod", "Select a LOD")
255 Возвращает FText::Format(LOCTEXT("LodDropdownEntry", "LOD {0}"), FText::AsNumber(ParamsStruct->TargetLod))
```

<a id="sym-1072975"></a>

## FClothCreateSettingsCustomization::OnLodSelected

Source/Editor/Persona/Private/SCreateClothingSettingsPanel.cpp, строка 258 · function

```
void FClothCreateSettingsCustomization::OnLodSelected(int32 InLodIndex)
```

AST · строки 258–263

```
260 Вызывает check(ParamsStruct)
262 Записывает в ParamsStruct->TargetLod значение InLodIndex
```

<a id="sym-1072976"></a>

## FClothCreateSettingsCustomization::CanSelectLod

Source/Editor/Persona/Private/SCreateClothingSettingsPanel.cpp, строка 265 · function

```
bool FClothCreateSettingsCustomization::CanSelectLod() const
```

AST · строки 265–270

```
267 Вызывает check(ParamsStruct)
269 Возвращает ParamsStruct->TargetAsset.IsValid()
```

<a id="sym-1072977"></a>

## FClothCreateSettingsCustomization::CustomizeDetails

Source/Editor/Persona/Private/SCreateClothingSettingsPanel.cpp, строка 272 · function

```
void FClothCreateSettingsCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 272–380

```
275 Объявляет — TArray<TSharedPtr<FStructOnScope>> Structs;
276 Вызывает DetailBuilder.GetStructsBeingCustomized(Structs)
278 Если (Structs.Num() == 0)
281   Завершает вызов без значения
284 Объявляет — const UStruct* Struct = Structs[0]->GetStruct();
285 Если (!Struct || Struct != FSkeletalMeshClothBuildParams::StaticStruct())
288   Завершает вызов без значения
292 Записывает в ParamsStruct значение (FSkeletalMeshClothBuildParams*)Structs[0]->GetStructMemory()
294 Объявляет — TSharedPtr<IPropertyHandle> LodIndexProperty = DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(FSkeletalMeshClothBuildParams, LodIndex), (UClass*)FSkeletalMeshClothBuildParams::StaticStruct());
295 Объявляет — TSharedPtr<IPropertyHandle> SectionIndexProperty = DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(FSkeletalMeshClothBuildParams, SourceSection), (UClass*)FSkeletalMeshClothBuildParams::StaticStruct());
297 Вызывает check(LodIndexProperty.IsValid() && SectionIndexProperty.IsValid())
299 Вызывает LodIndexProperty->MarkHiddenByCustomization()
300 Вызывает SectionIndexProperty->MarkHiddenByCustomization()
302 Объявляет — TSharedPtr<IPropertyHandle> TargetAssetProperty = DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(FSkeletalMeshClothBuildParams, TargetAsset), (UClass*)FSkeletalMeshClothBuildParams::StaticStruct());
303 Объявляет — TSharedPtr<IPropertyHandle> TargetLodProperty = DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(FSkeletalMeshClothBuildParams, TargetLod), (UClass*)FSkeletalMeshClothBuildParams::StaticStruct());
305 Вызывает check(TargetAssetProperty.IsValid() && TargetLodProperty.IsValid())
306 Вызывает TargetAssetProperty->MarkHiddenByCustomization()
307 Вызывает TargetLodProperty->MarkHiddenByCustomization()
309 Если (bIsSubImport)
312   Объявляет — TSharedPtr<IPropertyHandle> AssetNameProperty = DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(FSkeletalMeshClothBuildParams, AssetName), (UClass*)FSkeletalMeshClothBuildParams::StaticStruct());
313   Если (AssetNameProperty.IsValid())
315     Вызывает AssetNameProperty->MarkHiddenByCustomization()
319   Объявляет — TSharedPtr<IPropertyHandle> PhysicsAssetProperty = DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(FSkeletalMeshClothBuildParams, PhysicsAsset), (UClass*)FSkeletalMeshClothBuildParams::StaticStruct());
320   Если (AssetNameProperty.IsValid())
322     Вызывает PhysicsAssetProperty->MarkHiddenByCustomization()
325   Объявляет — IDetailCategoryBuilder& TargetCategory = DetailBuilder.EditCategory(TEXT("Target"));
327   Объявляет — FDetailWidgetRow& AssetRow = TargetCategory.AddCustomRow(LOCTEXT("Asset_FilterString", "Target Asset"));
329   Операция — AssetRow.NameContent() [ TargetAssetProperty->CreatePropertyNameWidget() ]
333   Операция — AssetRow.ValueContent() [ SNew(SComboButton) .OnGetMenuContent(this, &FClothCreateSettingsCustomization::OnGetTargetAssetMenu) .ContentPadding(2.f) .ButtonStyle(FAppStyle::Get(), "PropertyEditor.AssetComboStyle") .ForegroundColor(FAppStyle::GetColor("PropertyEditor.AssetName.ColorAndOpacity")) .CollapseMenuOnParentFocus(true) .ButtonContent() [ SNew(STextBlock) .Text(this, &FClothCreateSettingsCustomization::GetTargetAssetText) .TextStyle(FAppStyle::Get(), "PropertyEditor.AssetClass") .Font(DetailBuilder.GetDetailFont()) ] ]
350   Объявляет — FDetailWidgetRow& LodRow = TargetCategory.AddCustomRow(LOCTEXT("Lod_FilterString", "Target Lod"));
352   Операция — LodRow.NameContent() [ LodIndexProperty->CreatePropertyNameWidget() ]
356   Операция — LodRow.ValueContent() [ SNew(SComboButton) .IsEnabled(this, &FClothCreateSettingsCustomization::CanSelectLod) .OnGetMenuContent(this, &FClothCreateSettingsCustomization::OnGetTargetLodMenu) .ContentPadding(2.f) .CollapseMenuOnParentFocus(true) .ButtonContent() [ SNew(STextBlock) .Text(this, &FClothCreateSettingsCustomization::GetTargetLodText) .Font(DetailBuilder.GetDetailFont()) ] ]
371 Иначе
374   Объявляет — TSharedPtr<IPropertyHandle> RemapProperty = DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(FSkeletalMeshClothBuildParams, bRemapParameters), (UClass*)FSkeletalMeshClothBuildParams::StaticStruct());
375   Если (RemapProperty.IsValid())
377     Вызывает RemapProperty->MarkHiddenByCustomization()
```

<a id="sym-1072978"></a>

## SMontageEditor::CreateDocumentAnchor

Source/Editor/Persona/Private/SMontageEditor.cpp, строка 34 · function

```
TSharedRef<SWidget> SMontageEditor::CreateDocumentAnchor()
```

AST · строки 34–37

```
36 Возвращает IDocumentation::Get()->CreateAnchor(TEXT("Engine/Animation/AnimMontage"))
```

<a id="sym-1072979"></a>

## SMontageEditor::Construct

Source/Editor/Persona/Private/SMontageEditor.cpp, строка 39 · function

```
void SMontageEditor::Construct(const FArguments & InArgs,const FMontageEditorRequiredArgs & InRequiredArgs)
```

AST · строки 39–62

```
41 Записывает в MontageObj значение InArgs._Montage
42 Вызывает check(MontageObj)
44 Записывает в AnimModel значение MakeShared<FAnimModel_AnimMontage>(InRequiredArgs.PreviewScene, InRequiredArgs.EditableSkeleton, InRequiredArgs.CommandList, MontageObj)
45 Записывает в AnimModel->OnSelectObjects значение FOnObjectsSelected::CreateSP(this, &SAnimEditorBase::OnSelectionChanged)
46 Записывает в AnimModel->OnSectionsChanged значение InArgs._OnSectionsChanged
47 Записывает в AnimModel->OnInvokeTab значение InArgs._OnInvokeTab
49 Записывает в AnimModel->OnEditCurves значение FOnEditCurves::CreateLambda([this, InOnEditCurves = InArgs._OnEditCurves](UAnimSequenceBase* InAnimSequence, const TArray<IAnimationEditor::FCurveEditInfo>& InCurveInfo, const TSharedPtr<ITimeSliderController>& InExternalTimeSliderController) { InOnEditCurves.ExecuteIfBound(InAnimSequence, InCurveInfo, TimelineWidget->GetTimeSliderController()); })
54 Вызывает AnimModel->Initialize()
56 Вызывает MontageObj->RegisterOnMontageChanged(UAnimMontage::FOnMontageChanged::CreateSP(AnimModel.Get(), &FAnimModel_AnimMontage::RefreshTracks))
58 Вызывает SAnimEditorBase::Construct( SAnimEditorBase::FArguments() .OnObjectsSelected(InArgs._OnObjectsSelected) .AnimModel(AnimModel), InRequiredArgs.PreviewScene )
```

<a id="sym-1072980"></a>

## SMontageEditor::Construct::__anond25ddc220102

Source/Editor/Persona/Private/SMontageEditor.cpp, строка 50 · function

```
SMontageEditor::Construct::__anond25ddc220102(UAnimSequenceBase* InAnimSequence, const TArray<IAnimationEditor::FCurveEditInfo>& InCurveInfo, const TSharedPtr<ITimeSliderController>& InExternalTimeSliderController)
```

Лямбда AST · строки 50–52

```
49 Захват лямбды — [this, InOnEditCurves = InArgs._OnEditCurves]
51 Вызывает InOnEditCurves.ExecuteIfBound(InAnimSequence, InCurveInfo, TimelineWidget->GetTimeSliderController())
```

<a id="sym-1072981"></a>

## SMontageEditor::~SMontageEditor

Source/Editor/Persona/Private/SMontageEditor.cpp, строка 64 · function

```
SMontageEditor::~SMontageEditor()
```

AST · строки 64–70

```
66 Если (MontageObj)
68   Вызывает MontageObj->UnregisterOnMontageChanged(this)
```

<a id="sym-1072982"></a>

## FMontageEditorRequiredArgs::FMontageEditorRequiredArgs

Source/Editor/Persona/Private/SMontageEditor.h, строка 22 · function

```
FMontageEditorRequiredArgs::FMontageEditorRequiredArgs(const TSharedRef<class IPersonaPreviewScene> & InPreviewScene,const TSharedRef<class IEditableSkeleton> & InEditableSkeleton,FSimpleMulticastDelegate & InOnSectionsChanged,const TSharedRef<FUICommandList> & InCommandList)
```

AST · строки 22–27

```
23 Инициализирует — : PreviewScene(InPreviewScene) , EditableSkeleton(InEditableSkeleton) , OnSectionsChanged(InOnSectionsChanged) , CommandList(InCommandList)
27 Пустое тело функции.
```

<a id="sym-1072983"></a>

## SMontageEditor::SLATE_BEGIN_ARGS

Source/Editor/Persona/Private/SMontageEditor.h, строка 47 · function

```
SMontageEditor::SLATE_BEGIN_ARGS(SMontageEditor)
```

AST · строки 47–49

```
48 Инициализирует — : _Montage(NULL)
49 Пустое тело функции.
```

<a id="sym-1072984"></a>

## SMontageEditor::~SMontageEditor

Source/Editor/Persona/Private/SMontageEditor.h, строка 64 · prototype

```
SMontageEditor::~SMontageEditor()
```

[Разбор связанной реализации](symbols-1073.md#sym-1072981)

<a id="sym-1072985"></a>

## SMontageEditor::Construct

Source/Editor/Persona/Private/SMontageEditor.h, строка 66 · prototype

```
void SMontageEditor::Construct(const FArguments & InArgs,const FMontageEditorRequiredArgs & InRequiredArgs)
```

[Разбор связанной реализации](symbols-1073.md#sym-1072979)

<a id="sym-1072986"></a>

## SMontageEditor::SetMontageObj

Source/Editor/Persona/Private/SMontageEditor.h, строка 68 · prototype

```
void SMontageEditor::SetMontageObj(UAnimMontage * NewMontage)
```

Реализация для этой записи пока не установлена.

<a id="sym-1072987"></a>

## SMontageEditor::GetMontageObj

Source/Editor/Persona/Private/SMontageEditor.h, строка 69 · function

```
UAnimMontage * SMontageEditor::GetMontageObj() const
```

AST · строки 69–69

```
69 Возвращает MontageObj
```

<a id="sym-1072988"></a>

## SMontageEditor::GetEditorObject

Source/Editor/Persona/Private/SMontageEditor.h, строка 71 · function

```
UAnimationAsset * SMontageEditor::GetEditorObject() const
```

Возвращает результат GetMontageObj без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 71–71

```
71 Возвращает GetMontageObj()
```

<a id="sym-1072989"></a>

## SMontageEditor::CreateDocumentAnchor

Source/Editor/Persona/Private/SMontageEditor.h, строка 81 · prototype

```
TSharedRef<SWidget> SMontageEditor::CreateDocumentAnchor()
```

[Разбор связанной реализации](symbols-1073.md#sym-1072978)

Комментарий исходника

```
~ Begin SAnimEditorBase Interface
```

<a id="sym-1072990"></a>

## SMorphTargetListRow::SLATE_BEGIN_ARGS

Source/Editor/Persona/Private/SMorphTargetViewer.cpp, строка 48 · function

```
SMorphTargetListRow::SLATE_BEGIN_ARGS(SMorphTargetListRow)
```

AST · строки 48–48

```
48 Пустое тело функции.
```

<a id="sym-1072991"></a>

## SMorphTargetListRow::SLATE_ARGUMENT

Source/Editor/Persona/Private/SMorphTargetViewer.cpp, строка 51 · prototype

```
SMorphTargetListRow::SLATE_ARGUMENT(FDisplayedMorphTargetInfoPtr,Item)
```

[Одноимённые определения макроса](macros.md#macro-1803)

Комментарий исходника

```
The item for this row *
```

<a id="sym-1072992"></a>

## SMorphTargetListRow::GenerateWidgetForColumn

Source/Editor/Persona/Private/SMorphTargetViewer.cpp, строка 64 · prototype

```
TSharedRef<SWidget> SMorphTargetListRow::GenerateWidgetForColumn(const FName & ColumnName)
```

[Разбор связанной реализации](symbols-1074.md#sym-1073003)

Комментарий исходника

```
Overridden from SMultiColumnTableRow.  Generates a widget for this column of the tree row.
```

<a id="sym-1072993"></a>

## SMorphTargetListRow::OnBeginSlideMorphTargetWeight

Source/Editor/Persona/Private/SMorphTargetViewer.cpp, строка 71 · prototype

```
void SMorphTargetListRow::OnBeginSlideMorphTargetWeight()
```

[Разбор связанной реализации](symbols-1074.md#sym-1073004)

Комментарий исходника

```
Called when the user begins/ends dragging the slider on the SSpinBox
```

<a id="sym-1072994"></a>

## SMorphTargetListRow::OnEndSlideMorphTargetWeight

Source/Editor/Persona/Private/SMorphTargetViewer.cpp, строка 72 · prototype

```
void SMorphTargetListRow::OnEndSlideMorphTargetWeight(float Value)
```

[Разбор связанной реализации](symbols-1074.md#sym-1073005)

<a id="sym-1072995"></a>

## SMorphTargetListRow::OnMorphTargetWeightChanged

Source/Editor/Persona/Private/SMorphTargetViewer.cpp, строка 80 · prototype

```
void SMorphTargetListRow::OnMorphTargetWeightChanged(float NewWeight)
```

[Разбор связанной реализации](symbols-1074.md#sym-1073008)

Комментарий исходника

```
Called when the user changes the value of the SSpinBox

@param NewWeight - The new number the SSpinBox is set to
```

<a id="sym-1072996"></a>

## SMorphTargetListRow::OnMorphTargetWeightValueCommitted

Source/Editor/Persona/Private/SMorphTargetViewer.cpp, строка 88 · prototype

```
void SMorphTargetListRow::OnMorphTargetWeightValueCommitted(float NewWeight,ETextCommit::Type CommitType)
```

[Разбор связанной реализации](symbols-1074.md#sym-1073009)

Комментарий исходника

```
Called when the user types the value and enters

@param NewWeight - The new number the SSpinBox is set to
```

<a id="sym-1072997"></a>

## SMorphTargetListRow::IsMorphTargetWeightSliderEnabled

Source/Editor/Persona/Private/SMorphTargetViewer.cpp, строка 93 · prototype

```
bool SMorphTargetListRow::IsMorphTargetWeightSliderEnabled() const
```

[Разбор связанной реализации](symbols-1074.md#sym-1073010)

Комментарий исходника

```
Called to know if we enable or disable the weight sliders
```

<a id="sym-1072998"></a>

## SMorphTargetListRow::GetMorphTargetWeightSliderToolTip

Source/Editor/Persona/Private/SMorphTargetViewer.cpp, строка 98 · prototype

```
FText SMorphTargetListRow::GetMorphTargetWeightSliderToolTip() const
```

[Разбор связанной реализации](symbols-1074.md#sym-1073011)

Комментарий исходника

```
Show the tooltip for the weight widget
```

<a id="sym-1072999"></a>

## SMorphTargetListRow::OnMorphTargetAutoFillChecked

Source/Editor/Persona/Private/SMorphTargetViewer.cpp, строка 101 · prototype

```
void SMorphTargetListRow::OnMorphTargetAutoFillChecked(ECheckBoxState InState)
```

[Разбор связанной реализации](symbols-1074.md#sym-1073006)

Комментарий исходника

```
Auto fill check call back functions
```

<a id="sym-1073000"></a>

## SMorphTargetListRow::IsMorphTargetAutoFillChangedChecked

Source/Editor/Persona/Private/SMorphTargetViewer.cpp, строка 102 · prototype

```
ECheckBoxState SMorphTargetListRow::IsMorphTargetAutoFillChangedChecked() const
```

[Разбор связанной реализации](symbols-1074.md#sym-1073007)

