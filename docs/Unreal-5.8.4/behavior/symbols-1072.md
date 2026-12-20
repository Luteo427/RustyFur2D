# Записи 1071001–1072000

[По модулям](README.md) · [Предыдущий том](symbols-1071.md) · [Следующий том](symbols-1073.md)

<a id="sym-1071001"></a>

## SAnimCompositePanel::SLATE_ARGUMENT

Source/Editor/Persona/Private/SAnimCompositePanel.h, строка 37 · prototype

```
SAnimCompositePanel::SLATE_ARGUMENT(class UAnimComposite *,Composite)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-1071002"></a>

## SAnimCompositePanel::Construct

Source/Editor/Persona/Private/SAnimCompositePanel.h, строка 48 · prototype

```
void SAnimCompositePanel::Construct(const FArguments & InArgs,const TSharedRef<FAnimModel> & InModel)
```

[Разбор связанной реализации](symbols-1071.md#sym-1070983)

<a id="sym-1071003"></a>

## SAnimCompositePanel::Update

Source/Editor/Persona/Private/SAnimCompositePanel.h, строка 51 · prototype

```
void SAnimCompositePanel::Update()
```

[Разбор связанной реализации](symbols-1071.md#sym-1070985)

Комментарий исходника

```
Recreates the editor panel to reflect changes to the composite
```

<a id="sym-1071004"></a>

## SAnimCompositePanel::ClearSelected

Source/Editor/Persona/Private/SAnimCompositePanel.h, строка 54 · prototype

```
void SAnimCompositePanel::ClearSelected()
```

[Разбор связанной реализации](symbols-1071.md#sym-1070989)

Комментарий исходника

```
Clears the selected segment from the details panel
```

<a id="sym-1071005"></a>

## SAnimCompositePanel::ShowSegmentInDetailsView

Source/Editor/Persona/Private/SAnimCompositePanel.h, строка 57 · prototype

```
void SAnimCompositePanel::ShowSegmentInDetailsView(int32 SegmentIndex)
```

[Разбор связанной реализации](symbols-1071.md#sym-1070988)

Комментарий исходника

```
Handlers for when the user clicks on a anim sequence node
```

<a id="sym-1071006"></a>

## SAnimCompositePanel::PreAnimUpdate

Source/Editor/Persona/Private/SAnimCompositePanel.h, строка 60 · prototype

```
void SAnimCompositePanel::PreAnimUpdate()
```

[Разбор связанной реализации](symbols-1071.md#sym-1070990)

Комментарий исходника

```
Delegate handlers for when the composite is being edited
```

<a id="sym-1071007"></a>

## SAnimCompositePanel::PostAnimUpdate

Source/Editor/Persona/Private/SAnimCompositePanel.h, строка 61 · prototype

```
void SAnimCompositePanel::PostAnimUpdate()
```

[Разбор связанной реализации](symbols-1071.md#sym-1070991)

<a id="sym-1071008"></a>

## SAnimCompositePanel::SortAndUpdateComposite

Source/Editor/Persona/Private/SAnimCompositePanel.h, строка 64 · prototype

```
void SAnimCompositePanel::SortAndUpdateComposite()
```

[Разбор связанной реализации](symbols-1071.md#sym-1070992)

Комментарий исходника

```
This will sort all components of the composite and update (recreate) the UI
```

<a id="sym-1071009"></a>

## SAnimCompositePanel::OnCompositeChange

Source/Editor/Persona/Private/SAnimCompositePanel.h, строка 67 · prototype

```
void SAnimCompositePanel::OnCompositeChange(class UObject * EditorAnimBaseObj,bool bRebuild)
```

[Разбор связанной реализации](symbols-1071.md#sym-1070986)

Комментарий исходника

```
Handler for when composite is edited in details view
```

<a id="sym-1071010"></a>

## SAnimCompositePanel::TriggerRebuildPanel

Source/Editor/Persona/Private/SAnimCompositePanel.h, строка 70 · prototype

```
EActiveTimerReturnType SAnimCompositePanel::TriggerRebuildPanel(double InCurrentTime,float InDeltaTime)
```

[Разбор связанной реализации](symbols-1071.md#sym-1070987)

Комментарий исходника

```
One-off active timer to trigger a panel rebuild
```

<a id="sym-1071011"></a>

## SAnimCompositePanel::PostUndo

Source/Editor/Persona/Private/SAnimCompositePanel.h, строка 73 · prototype

```
void SAnimCompositePanel::PostUndo(bool bSuccess)
```

[Разбор связанной реализации](symbols-1071.md#sym-1070994)

Комментарий исходника

```
FEditorUndoClient interface
```

<a id="sym-1071012"></a>

## SAnimCompositePanel::PostRedo

Source/Editor/Persona/Private/SAnimCompositePanel.h, строка 74 · prototype

```
void SAnimCompositePanel::PostRedo(bool bSuccess)
```

[Разбор связанной реализации](symbols-1071.md#sym-1070995)

<a id="sym-1071013"></a>

## SAnimCompositePanel::PostUndoRedo

Source/Editor/Persona/Private/SAnimCompositePanel.h, строка 75 · prototype

```
void SAnimCompositePanel::PostUndoRedo()
```

[Разбор связанной реализации](symbols-1071.md#sym-1070996)

<a id="sym-1071014"></a>

## SAnimCompositePanel::CollapseComposite

Source/Editor/Persona/Private/SAnimCompositePanel.h, строка 77 · prototype

```
void SAnimCompositePanel::CollapseComposite()
```

[Разбор связанной реализации](symbols-1071.md#sym-1070993)

<a id="sym-1071015"></a>

## SAnimCompositePanel::HandleGetNodeColor

Source/Editor/Persona/Private/SAnimCompositePanel.h, строка 80 · prototype

```
FLinearColor SAnimCompositePanel::HandleGetNodeColor(const FAnimSegment & InSegment) const
```

[Разбор связанной реализации](symbols-1071.md#sym-1070997)

Комментарий исходника

```
Get a color for an anim segment
```

<a id="sym-1071016"></a>

## SAnimCompositePanel::HandleObjectsSelected

Source/Editor/Persona/Private/SAnimCompositePanel.h, строка 82 · prototype

```
void SAnimCompositePanel::HandleObjectsSelected(const TArray<UObject * > & InObjects)
```

[Разбор связанной реализации](symbols-1071.md#sym-1070998)

<a id="sym-1071017"></a>

## SAnimCompositePanel::OnIsAnimAssetValid

Source/Editor/Persona/Private/SAnimCompositePanel.h, строка 84 · prototype

```
bool SAnimCompositePanel::OnIsAnimAssetValid(const UAnimSequenceBase * AnimSequenceBase,FText * OutReason)
```

[Разбор связанной реализации](symbols-1071.md#sym-1070999)

<a id="sym-1071018"></a>

## SAnimCurveEd::GetTimeStep

Source/Editor/Persona/Private/SAnimCurveEd.cpp, строка 28 · function

```
float SAnimCurveEd::GetTimeStep(FTrackScaleInfo & ScaleInfo) const
```

AST · строки 28–39

```
30 Если (NumberOfKeys.Get())
32   Объявляет — int32 Divider = SScrubWidget::GetDivider(ViewMinInput.Get(), ViewMaxInput.Get(), ScaleInfo.WidgetSize, TimelineLength.Get(), NumberOfKeys.Get());
33   Объявляет — const FAnimKeyHelper Helper(TimelineLength.Get(), NumberOfKeys.Get());
34   Объявляет — float TimePerKey = Helper.TimePerKey();
35   Возвращает TimePerKey * Divider
38 Возвращает 0.0f
```

<a id="sym-1071019"></a>

## SAnimCurveEd::OnPaint

Source/Editor/Persona/Private/SAnimCurveEd.cpp, строка 41 · function

```
int32 SAnimCurveEd::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

AST · строки 41–74

```
43 Объявляет — int32 NewLayerId = SCurveEditor::OnPaint(Args, AllottedGeometry, MyCullingRect, OutDrawElements, LayerId, InWidgetStyle, bParentEnabled) + 1;
45 Объявляет — float Value = 0.f;
47 Если (OnGetScrubValue.IsBound())
49   Записывает в Value значение OnGetScrubValue.Execute()
52 Объявляет — FPaintGeometry MyGeometry = AllottedGeometry.ToPaintGeometry();
55 Объявляет — FTrackScaleInfo ScaleInfo(ViewMinInput.Get(), ViewMaxInput.Get(), 0.f, 0.f, AllottedGeometry.GetLocalSize());
56 Объявляет — float XPos = ScaleInfo.InputToLocalX(Value);
58 Объявляет — TArray<FVector2D> LinePoints;
59 Вызывает LinePoints.Add(FVector2D(XPos, 0.f))
60 Вызывает LinePoints.Add(FVector2D(XPos, AllottedGeometry.GetLocalSize().Y))
63 Вызывает FSlateDrawElement::MakeLines( OutDrawElements, NewLayerId, MyGeometry, LinePoints, ESlateDrawEffect::None, FLinearColor::Red )
73 Возвращает NewLayerId
```

<a id="sym-1071020"></a>

## SAnimCurveEd::OnMouseWheel

Source/Editor/Persona/Private/SAnimCurveEd.cpp, строка 76 · function

```
FReply SAnimCurveEd::OnMouseWheel(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 76–92

```
78 Объявляет — const float ZoomDelta = -0.1f * MouseEvent.GetWheelDelta();
80 Объявляет — const FVector2D WidgetSpace = MyGeometry.AbsoluteToLocal(MouseEvent.GetScreenSpacePosition());
81 Объявляет — const float ZoomRatio = FMath::Clamp(static_cast<float>(WidgetSpace.X / MyGeometry.GetLocalSize().X), 0.f, 1.f);
83 Объявляет — const float InputViewSize = ViewMaxInput.Get() - ViewMinInput.Get();
84 Объявляет — const float InputChange = InputViewSize * ZoomDelta;
86 Объявляет — const float NewViewMinInput = ViewMinInput.Get() - (InputChange * ZoomRatio);
87 Объявляет — const float NewViewMaxInput = ViewMaxInput.Get() + (InputChange * (1.f - ZoomRatio));
89 Вызывает SetInputMinMax(NewViewMinInput, NewViewMaxInput)
91 Возвращает FReply::Handled()
```

<a id="sym-1071021"></a>

## SAnimCurveEd::OnCursorQuery

Source/Editor/Persona/Private/SAnimCurveEd.cpp, строка 94 · function

```
FCursorReply SAnimCurveEd::OnCursorQuery(const FGeometry & MyGeometry,const FPointerEvent & CursorEvent) const
```

AST · строки 94–102

```
96 Если (ViewMinInput.Get() > 0.f || ViewMaxInput.Get() < TimelineLength.Get())
98   Возвращает FCursorReply::Cursor(EMouseCursor::GrabHand)
101 Возвращает FCursorReply::Unhandled()
```

<a id="sym-1071022"></a>

## SAnimCurveEd::Construct

Source/Editor/Persona/Private/SAnimCurveEd.cpp, строка 104 · function

```
void SAnimCurveEd::Construct(const FArguments & InArgs)
```

AST · строки 104–125

```
106 Записывает в OnGetScrubValue значение InArgs._OnGetScrubValue
107 Записывает в NumberOfKeys значение InArgs._NumberOfKeys
108 Вызывает SetClipping(EWidgetClipping::ClipToBounds)
110 Вызывает SCurveEditor::Construct(SCurveEditor::FArguments() .ViewMinInput(InArgs._ViewMinInput) .ViewMaxInput(InArgs._ViewMaxInput) .DataMinInput(InArgs._DataMinInput) .DataMaxInput(InArgs._DataMaxInput) .ViewMinOutput(0.f) .ViewMaxOutput(1.f) .ZoomToFitVertical(true) .ZoomToFitHorizontal(false) .TimelineLength(InArgs._TimelineLength) .DrawCurve(InArgs._DrawCurve) .HideUI(InArgs._HideUI) .AllowZoomOutput(false) .DesiredSize(InArgs._DesiredSize) .OnSetInputViewRange(InArgs._OnSetInputViewRange))
```

<a id="sym-1071023"></a>

## SAnimCurveEd::SetDefaultOutput

Source/Editor/Persona/Private/SAnimCurveEd.cpp, строка 127 · function

```
void SAnimCurveEd::SetDefaultOutput(const float MinZoomRange)
```

AST · строки 127–133

```
129 Объявляет — const float NewMinOutput = (ViewMinOutput.Get());
130 Объявляет — const float NewMaxOutput = (ViewMaxOutput.Get() + MinZoomRange);
132 Вызывает SetOutputMinMax(NewMinOutput, NewMaxOutput)
```

<a id="sym-1071024"></a>

## SAnimCurveEd::SLATE_BEGIN_ARGS

Source/Editor/Persona/Private/SAnimCurveEd.h, строка 35 · function

```
SAnimCurveEd::SLATE_BEGIN_ARGS(SAnimCurveEd)
```

AST · строки 35–42

```
36 Инициализирует — : _ViewMinInput(0.0f) , _ViewMaxInput(10.0f) , _TimelineLength(5.0f) , _DrawCurve(true) , _HideUI(true) , _OnGetScrubValue()
42 Пустое тело функции.
```

<a id="sym-1071025"></a>

## SAnimCurveEd::SLATE_ATTRIBUTE

Source/Editor/Persona/Private/SAnimCurveEd.h, строка 44 · prototype

```
SAnimCurveEd::SLATE_ATTRIBUTE(float,ViewMinInput)
```

[Одноимённые определения макроса](macros.md#macro-1805)

<a id="sym-1071026"></a>

## SAnimCurveEd::OnPaint

Source/Editor/Persona/Private/SAnimCurveEd.h, строка 61 · prototype

```
int32 SAnimCurveEd::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

[Разбор связанной реализации](symbols-1072.md#sym-1071019)

Комментарий исходника

```
SWidget interface
```

<a id="sym-1071027"></a>

## SAnimCurveEd::OnMouseWheel

Source/Editor/Persona/Private/SAnimCurveEd.h, строка 62 · prototype

```
FReply SAnimCurveEd::OnMouseWheel(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1072.md#sym-1071020)

<a id="sym-1071028"></a>

## SAnimCurveEd::OnCursorQuery

Source/Editor/Persona/Private/SAnimCurveEd.h, строка 63 · prototype

```
FCursorReply SAnimCurveEd::OnCursorQuery(const FGeometry & MyGeometry,const FPointerEvent & CursorEvent) const
```

[Разбор связанной реализации](symbols-1072.md#sym-1071021)

<a id="sym-1071029"></a>

## SAnimCurveEd::SetDefaultOutput

Source/Editor/Persona/Private/SAnimCurveEd.h, строка 67 · prototype

```
void SAnimCurveEd::SetDefaultOutput(const float MinZoomRange)
```

[Разбор связанной реализации](symbols-1072.md#sym-1071023)

Комментарий исходника

```
SCurveEditor interface
```

<a id="sym-1071030"></a>

## SAnimCurveEd::GetTimeStep

Source/Editor/Persona/Private/SAnimCurveEd.h, строка 68 · prototype

```
float SAnimCurveEd::GetTimeStep(FTrackScaleInfo & ScaleInfo) const
```

[Разбор связанной реализации](symbols-1072.md#sym-1071018)

<a id="sym-1071031"></a>

## ENUM_CLASS_FLAGS

Source/Editor/Persona/Private/SAnimCurveMetadataEditor.cpp, строка 63 · prototype

```
ENUM_CLASS_FLAGS(EAnimCurveMetadataEditorFilterFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1071032"></a>

## FAnimCurveMetadataEditorFilter::FAnimCurveMetadataEditorFilter

Source/Editor/Persona/Private/SAnimCurveMetadataEditor.cpp, строка 68 · function

```
FAnimCurveMetadataEditorFilter::FAnimCurveMetadataEditorFilter(EAnimCurveMetadataEditorFilterFlags InFlags,const FString & InName,const FText & InDisplayName,const FText & InToolTipText,FLinearColor InColor,TSharedPtr<FFilterCategory> InCategory)
```

AST · строки 68–74

```
69 Инициализирует — : FGenericFilter<EAnimCurveMetadataEditorFilterFlags>(InCategory, InName, InDisplayName, FGenericFilter<EAnimCurveMetadataEditorFilterFlags>::FOnItemFiltered()) , Flags(InFlags)
72 Записывает в ToolTip значение InToolTipText
73 Записывает в Color значение InColor
```

<a id="sym-1071033"></a>

## FAnimCurveMetadataEditorFilter::IsActive

Source/Editor/Persona/Private/SAnimCurveMetadataEditor.cpp, строка 76 · function

```
bool FAnimCurveMetadataEditorFilter::IsActive() const
```

AST · строки 76–79

```
78 Возвращает bIsActive
```

<a id="sym-1071034"></a>

## FAnimCurveMetadataEditorFilter::GetFlags

Source/Editor/Persona/Private/SAnimCurveMetadataEditor.cpp, строка 81 · function

```
EAnimCurveMetadataEditorFilterFlags FAnimCurveMetadataEditorFilter::GetFlags() const
```

AST · строки 81–84

```
83 Возвращает Flags
```

<a id="sym-1071035"></a>

## FAnimCurveMetadataEditorFilter::ActiveStateChanged

Source/Editor/Persona/Private/SAnimCurveMetadataEditor.cpp, строка 88 · function

```
void FAnimCurveMetadataEditorFilter::ActiveStateChanged(bool bActive)
```

Выполняет присваивание bIsActive из bActive. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 88–91

```
90 Записывает в bIsActive значение bActive
```

<a id="sym-1071036"></a>

## FAnimCurveMetadataEditorFilter::PassesFilter

Source/Editor/Persona/Private/SAnimCurveMetadataEditor.cpp, строка 93 · function

```
bool FAnimCurveMetadataEditorFilter::PassesFilter(EAnimCurveMetadataEditorFilterFlags InItem) const
```

Возвращает результат EnumHasAnyFlags с аргументами InItem, Flags. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 93–96

```
95 Возвращает EnumHasAnyFlags(InItem, Flags)
```

<a id="sym-1071037"></a>

## SAnimCurveMetadataEditorRow::Construct

Source/Editor/Persona/Private/SAnimCurveMetadataEditor.cpp, строка 103 · function

```
void SAnimCurveMetadataEditorRow::Construct(const FArguments & InArgs,const TSharedRef<STableViewBase> & InOwnerTableView,const TSharedRef<IPersonaPreviewScene> & InPreviewScene)
```

AST · строки 103–112

```
105 Записывает в Item значение InArgs._Item
106 Записывает в AnimCurveViewerPtr значение InArgs._AnimCurveViewerPtr
107 Записывает в PreviewScenePtr значение InPreviewScene
109 Вызывает check( Item.IsValid() )
111 Вызывает SMultiColumnTableRow< TSharedPtr<FAnimCurveMetadataEditorItem> >::Construct( FSuperRowType::FArguments(), InOwnerTableView )
```

<a id="sym-1071038"></a>

## SAnimCurveMetadataEditorRow::GenerateWidgetForColumn

Source/Editor/Persona/Private/SAnimCurveMetadataEditor.cpp, строка 114 · function

```
TSharedRef<SWidget> SAnimCurveMetadataEditorRow::GenerateWidgetForColumn(const FName & ColumnName)
```

AST · строки 114–190

```
116 Если ( ColumnName == CurveMetadataEditorColumns::AnimCurveNameLabel )
118   Объявляет — TSharedPtr<SAnimCurveMetadataEditor> AnimCurveViewer = AnimCurveViewerPtr.Pin();
119   Если (AnimCurveViewer.IsValid())
121     Возвращает SNew(SVerticalBox) .ToolTipText(this, &SAnimCurveMetadataEditorRow::GetItemName) + SVerticalBox::Slot() .FillHeight(1.0f) .Padding(4) .VAlign(VAlign_Center) [ SAssignNew(Item->EditableText, SInlineEditableTextBlock) .OnTextCommitted(AnimCurveViewer.Get(), &SAnimCurveMetadataEditor::OnNameCommitted, Item) .Font(FAppStyle::Get().GetFontStyle("SmallFont")) .IsSelected(this, &SAnimCurveMetadataEditorRow::IsSelected) .Text(this, &SAnimCurveMetadataEditorRow::GetItemName) .HighlightText(this, &SAnimCurveMetadataEditorRow::GetFilterText) ]
139 Иначе
139   Если (ColumnName == CurveMetadataEditorColumns::AnimCurveTypeLabel)
141     Объявляет — TSharedPtr<SAnimCurveMetadataEditor> AnimCurveViewer = AnimCurveViewerPtr.Pin();
142     Если (AnimCurveViewer.IsValid())
144       Возвращает SNew(SVerticalBox) .ToolTipText(LOCTEXT("AnimCurveTypeTooltip", "The type of the curve (e.g. morph target, material).")) + SVerticalBox::Slot() .FillHeight(1.0f) .VAlign(VAlign_Center) [ GetCurveTypeWidget() ]
156   Иначе
156     Если (ColumnName == CurveMetadataEditorColumns::AnimCurveNumBoneLabel)
158       Возвращает SNew(SVerticalBox) .ToolTipText(LOCTEXT("AnimCurveBonesTooltip", "The number of bones linked to this curve.")) + SVerticalBox::Slot() .FillHeight(1.0f) .Padding(0.0f, 1.0f) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(this, &SAnimCurveMetadataEditorRow::GetNumConnectedBones) .TextStyle(&FCoreStyle::Get().GetWidgetStyle<FTextBlockStyle>( "SmallText" )) ]
172     Иначе
172       Если (ColumnName == CurveMetadataEditorColumns::AnimCurveMaxLODLabel)
174         Возвращает SNew(SVerticalBox) .ToolTipText(LOCTEXT("AnimCurveLODTooltip", "The max LOD this curve is used with.")) + SVerticalBox::Slot() .FillHeight(1.0f) .Padding(0.0f, 1.0f) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(this, &SAnimCurveMetadataEditorRow::GetMaxLOD) .TextStyle(&FCoreStyle::Get().GetWidgetStyle<FTextBlockStyle>( "SmallText" )) ]
189 Возвращает SNullWidget::NullWidget
```

<a id="sym-1071039"></a>

## SAnimCurveMetadataEditorRow::GetNumConnectedBones

Source/Editor/Persona/Private/SAnimCurveMetadataEditor.cpp, строка 192 · function

```
FText SAnimCurveMetadataEditorRow::GetNumConnectedBones() const
```

AST · строки 192–204

```
194 Если (Item->AnimCurveMetaData.IsValid())
196   Объявляет — const FCurveMetaData* CurveMetaData = Item->AnimCurveMetaData->GetCurveMetaData(Item->CurveName);
197   Если (CurveMetaData)
199     Возвращает FText::AsNumber(CurveMetaData->LinkedBones.Num())
203 Возвращает FText::AsNumber(0)
```

<a id="sym-1071040"></a>

## SAnimCurveMetadataEditorRow::GetMaxLOD

Source/Editor/Persona/Private/SAnimCurveMetadataEditor.cpp, строка 206 · function

```
FText SAnimCurveMetadataEditorRow::GetMaxLOD() const
```

AST · строки 206–218

```
208 Если (Item->AnimCurveMetaData.IsValid())
210   Объявляет — const FCurveMetaData* CurveMetaData = Item->AnimCurveMetaData->GetCurveMetaData(Item->CurveName);
211   Если (CurveMetaData)
213     Возвращает FText::AsNumber(CurveMetaData->MaxLOD)
217 Возвращает FText::AsNumber(0)
```

<a id="sym-1071041"></a>

## SAnimCurveMetadataEditorRow::GetCurveTypeWidget

Source/Editor/Persona/Private/SAnimCurveMetadataEditor.cpp, строка 220 · function

```
TSharedRef<SWidget> SAnimCurveMetadataEditorRow::GetCurveTypeWidget()
```

AST · строки 220–260

```
222 Возвращает SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() .Padding(0.f, 1.f, 1.f, 1.f) .VAlign(VAlign_Center) .HAlign(HAlign_Center) [ SNew(SCheckBox) .OnCheckStateChanged(this, &SAnimCurveMetadataEditorRow::OnAnimCurveTypeBoxChecked, true) .IsChecked(this, &SAnimCurveMetadataEditorRow::IsAnimCurveTypeBoxChangedChecked, true) .CheckedImage(FAppStyle::GetBrush("AnimCurveViewer.MorphTargetOn")) .CheckedPressedImage(FAppStyle::GetBrush("AnimCurveViewer.MorphTargetOn")) .UncheckedImage(FAppStyle::GetBrush("AnimCurveViewer.MorphTargetOff")) .CheckedHoveredImage(FAppStyle::GetBrush("AnimCurveViewer.MorphTargetOn")) .UncheckedHoveredImage(FAppStyle::GetBrush("AnimCurveViewer.MorphTargetOff")) .ToolTipText(LOCTEXT("CurveTypeMorphTarget_Tooltip", "MorphTarget")) .ForegroundColor(FAppStyle::GetSlateColor("DefaultForeground")) ] +SHorizontalBox::Slot() .AutoWidth() .Padding(0.f, 1.f, 1.f, 1.f) .VAlign(VAlign_Center) .HAlign(HAlign_Center) [ SNew(SCheckBox) .OnCheckStateChanged(this, &SAnimCurveMetadataEditorRow::OnAnimCurveTypeBoxChecked, false) .IsChecked(this, &SAnimCurveMetadataEditorRow::IsAnimCurveTypeBoxChangedChecked, false) .CheckedImage(FAppStyle::GetBrush("AnimCurveViewer.MaterialOn")) .CheckedPressedImage(FAppStyle::GetBrush("AnimCurveViewer.MaterialOn")) .UncheckedImage(FAppStyle::GetBrush("AnimCurveViewer.MaterialOff")) .CheckedHoveredImage(FAppStyle::GetBrush("AnimCurveViewer.MaterialOn")) .UncheckedHoveredImage(FAppStyle::GetBrush("AnimCurveViewer.MaterialOff")) .ToolTipText(LOCTEXT("CurveTypeMaterial_Tooltip", "Material")) .ForegroundColor(FAppStyle::GetSlateColor("DefaultForeground")) ]
```

<a id="sym-1071042"></a>

## SAnimCurveMetadataEditorRow::OnAnimCurveTypeBoxChecked

Source/Editor/Persona/Private/SAnimCurveMetadataEditor.cpp, строка 262 · function

```
void SAnimCurveMetadataEditorRow::OnAnimCurveTypeBoxChecked(ECheckBoxState InState,bool bMorphTarget)
```

AST · строки 262–288

```
264 Если (Item->AnimCurveMetaData.IsValid())
266   Объявляет — bool bNewData = (InState == ECheckBoxState::Checked);
267   Если (bMorphTarget)
269     Вызывает Item->AnimCurveMetaData->SetCurveMetaDataMorphTarget(Item->CurveName, bNewData)
271   Иначе
273     Вызывает Item->AnimCurveMetaData->SetCurveMetaDataMaterial(Item->CurveName, bNewData)
277 Объявляет — UAnimInstance* AnimInstance = PreviewScenePtr.Pin()->GetPreviewMeshComponent()->GetAnimInstance();
278 Если (AnimInstance)
280   Вызывает AnimInstance->RecalcRequiredCurves(UE::Anim::FCurveFilterSettings())
283 Объявляет — TSharedPtr<SAnimCurveMetadataEditor> AnimCurveViewer = AnimCurveViewerPtr.Pin();
284 Если (AnimCurveViewer.IsValid())
286   Вызывает AnimCurveViewer->RefreshCurveList(false)
```

<a id="sym-1071043"></a>

## SAnimCurveMetadataEditorRow::IsAnimCurveTypeBoxChangedChecked

Source/Editor/Persona/Private/SAnimCurveMetadataEditor.cpp, строка 290 · function

```
ECheckBoxState SAnimCurveMetadataEditorRow::IsAnimCurveTypeBoxChangedChecked(bool bMorphTarget) const
```

AST · строки 290–312

```
292 Объявляет — bool bData = false;
294 Если (Item->AnimCurveMetaData.IsValid())
296   Объявляет — const FCurveMetaData* CurveMetaData = Item->AnimCurveMetaData->GetCurveMetaData(Item->CurveName);
298   Если (CurveMetaData)
300     Если (bMorphTarget)
302       Записывает в bData значение CurveMetaData->Type.bMorphtarget != 0
304     Иначе
306       Записывает в bData значение CurveMetaData->Type.bMaterial != 0
311 Возвращает (bData)? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-1071044"></a>

## SAnimCurveMetadataEditorRow::GetItemName

Source/Editor/Persona/Private/SAnimCurveMetadataEditor.cpp, строка 314 · function

```
FText SAnimCurveMetadataEditorRow::GetItemName() const
```

Возвращает результат FText::FromName с аргументами Item->CurveName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 314–317

```
316 Возвращает FText::FromName(Item->CurveName)
```

<a id="sym-1071045"></a>

## SAnimCurveMetadataEditorRow::GetFilterText

Source/Editor/Persona/Private/SAnimCurveMetadataEditor.cpp, строка 319 · function

```
FText SAnimCurveMetadataEditorRow::GetFilterText() const
```

AST · строки 319–330

```
321 Объявляет — TSharedPtr<SAnimCurveMetadataEditor> AnimCurveViewer = AnimCurveViewerPtr.Pin();
322 Если (AnimCurveViewer.IsValid())
324   Возвращает AnimCurveViewer->GetFilterText()
326 Иначе
328   Возвращает FText::GetEmpty()
```

<a id="sym-1071046"></a>

## SAnimCurveMetadataEditor::Construct

Source/Editor/Persona/Private/SAnimCurveMetadataEditor.cpp, строка 335 · function

```
void SAnimCurveMetadataEditor::Construct(const FArguments & InArgs,UObject * InAnimCurveMetaDataHost,const TSharedRef<IPersonaPreviewScene> & InPreviewScene,FOnObjectsSelected InOnObjectsSelected)
```

AST · строки 335–506

```
337 Записывает в AnimCurveMetaDataHost значение Cast<IInterface_AssetUserData>(InAnimCurveMetaDataHost)
340 Если (AnimCurveMetaDataHost.IsValid() && AnimCurveMetaDataHost->GetAssetUserData<UAnimCurveMetaData>() == nullptr)
342   Объявляет — UAnimCurveMetaData* NewMetadata = NewObject<UAnimCurveMetaData>(InAnimCurveMetaDataHost, NAME_None, RF_Transactional);
343   Вызывает AnimCurveMetaDataHost->AddAssetUserData(NewMetadata)
347 Вызывает SetEnabled(MakeAttributeLambda([this]() { return GetAnimCurveMetaData() != nullptr; }))
352 Записывает в OnObjectsSelected значение InOnObjectsSelected
354 Вызывает EditorObjectTracker.SetAllowOnePerClass(false)
356 Записывает в PreviewScenePtr значение InPreviewScene
358 Вызывает InPreviewScene->RegisterOnPreviewMeshChanged(FOnPreviewMeshChanged::CreateSP(this, &SAnimCurveMetadataEditor::OnPreviewMeshChanged))
359 Вызывает InPreviewScene->RegisterOnAnimChanged(FOnAnimChanged::CreateSP(this, &SAnimCurveMetadataEditor::OnPreviewAssetChanged))
361 Если (UAnimCurveMetaData* AnimCurveMetaData = GetAnimCurveMetaData())
363   Записывает в CurveMetaDataChangedHandle значение AnimCurveMetaData->RegisterOnCurveMetaDataChanged(FSimpleMulticastDelegate::FDelegate::CreateSP(this, &SAnimCurveMetadataEditor::HandleCurveMetaDataChange))
367 Вызывает FCurveViewerCommands::Register()
368 Вызывает BindCommands()
370 Записывает в CurrentCurveFlag значение EAnimCurveMetadataEditorFilterFlags::None
372 Объявляет — TSharedPtr<FFilterCategory> FilterCategory = MakeShared<FFilterCategory>(LOCTEXT("CurveFiltersLabel", "Curve Filters"), LOCTEXT("CurveFiltersToolTip", "Filter what kind fo curves can be displayed."));
374 Вызывает Filters.Add(MakeShared<FAnimCurveMetadataEditorFilter>( EAnimCurveMetadataEditorFilterFlags::MorphTarget, "MorphTarget", LOCTEXT("MorphTargetLabel", "Morph Target"), LOCTEXT("MorphTargetTooltip", "Show morph target curves"), FLinearColor::Red, FilterCategory ))
383 Вызывает Filters.Add(MakeShared<FAnimCurveMetadataEditorFilter>( EAnimCurveMetadataEditorFilterFlags::Material, "Material", LOCTEXT("MaterialLabel", "Material"), LOCTEXT("MaterialTooltip", "Show material curves"), FLinearColor::Green, FilterCategory ))
392 Объявляет — TSharedRef<SBasicFilterBar<EAnimCurveMetadataEditorFilterFlags>> FilterBar = SNew(SBasicFilterBar<EAnimCurveMetadataEditorFilterFlags>) .CustomFilters(Filters) .UseSectionsForCategories(true) .OnFilterChanged_Lambda([this]() { CurrentCurveFlag = EAnimCurveMetadataEditorFilterFlags::None; for(const TSharedRef<FFilterBase<EAnimCurveMetadataEditorFilterFlags>>& Filter : Filters) { TSharedRef<FAnimCurveMetadataEditorFilter> AnimCurveFilter = StaticCastSharedRef<FAnimCurveMetadataEditorFilter>(Filter); if(AnimCurveFilter->IsActive()) { CurrentCurveFlag |= AnimCurveFilter->GetFlags(); } } RefreshCurveList(false); });
411 Операция — ChildSlot [ SNew( SVerticalBox ) + SVerticalBox::Slot() .AutoHeight() .HAlign(HAlign_Left) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() .Padding(2.0f) [ SNew(SPositiveActionButton) .Text(LOCTEXT("AddCurveButton", "Add Curve")) .ToolTipText(LOCTEXT("AddCurveButtonToolTip", "Add a new curve metadata entry")) .OnClicked_Lambda([this]() { OnAddClicked(); return FReply::Handled(); }) ] +SHorizontalBox::Slot() .AutoWidth() .Padding(2.0f) [ SNew(SSimpleButton) .Text(LOCTEXT("FindReplaceCurvesButton", "Find/Replace Curves...")) .ToolTipText(LOCTEXT("FindReplaceCurvesButtonTooltip", "Find and replace curves across multiple assets")) .Icon(FAppStyle::GetBrush("Kismet.Tabs.FindResults")) .OnClicked_Lambda([this]() { FindReplaceCurves(); return FReply::Handled(); }) ] ] + SVerticalBox::Slot() .AutoHeight() .Padding(0,2) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() .Padding(2.0f,0.0f) [ SBasicFilterBar<EAnimCurveMetadataEditorFilterFlags>::MakeAddFilterButton(FilterBar) ] // Filter entry +SHorizontalBox::Slot() .FillWidth(1.0f) .Padding(2.0f,0.0f) [ SAssignNew( NameFilterBox, SSearchBox ) .SelectAllTextWhenFocused( true ) .OnTextChanged( this, &SAnimCurveMetadataEditor::OnFilterTextChanged ) .OnTextCommitted( this, &SAnimCurveMetadataEditor::OnFilterTextCommitted ) ] ] + SVerticalBox::Slot() .AutoHeight() [ FilterBar ] + SVerticalBox::Slot() .FillHeight(1.0f) [ SAssignNew( AnimCurveListView, SListView< TSharedPtr<FAnimCurveMetadataEditorItem> > ) .ListItemsSource( &AnimCurveList ) .OnGenerateRow( this, &SAnimCurveMetadataEditor::GenerateAnimCurveRow ) .OnContextMenuOpening( this, &SAnimCurveMetadataEditor::OnGetContextMenuContent ) .SelectionMode(ESelectionMode::Multi) .OnSelectionChanged( this, &SAnimCurveMetadataEditor::OnSelectionChanged ) .HeaderRow ( SNew( SHeaderRow ) + SHeaderRow::Column(CurveMetadataEditorColumns::AnimCurveNameLabel) .FillWidth(0.65f) .DefaultLabel( LOCTEXT( "AnimCurveNameLabel", "Curve Name" ) ) + SHeaderRow::Column(CurveMetadataEditorColumns::AnimCurveTypeLabel) .FixedWidth(48.0f) .DefaultLabel(LOCTEXT("AnimCurveTypeLabel", "Type")) + SHeaderRow::Column(CurveMetadataEditorColumns::AnimCurveNumBoneLabel) .FillWidth(0.17f) .DefaultLabel(LOCTEXT("AnimCurveNumBoneLabel", "Bones")) +SHeaderRow::Column(CurveMetadataEditorColumns::AnimCurveMaxLODLabel) .FillWidth(0.17f) .DefaultLabel(LOCTEXT("AnimCurveMaxLODLabel", "Max LOD")) ) ] ]
505 Вызывает RefreshCurveList(true)
```

<a id="sym-1071047"></a>

## SAnimCurveMetadataEditor::Construct::__anon1f63b3220102

Source/Editor/Persona/Private/SAnimCurveMetadataEditor.cpp, строка 348 · function

```
SAnimCurveMetadataEditor::Construct::__anon1f63b3220102()
```

Лямбда AST · строки 348–350

```
347 Захват лямбды — [this]
349 Возвращает GetAnimCurveMetaData() != nullptr
```

<a id="sym-1071048"></a>

## SAnimCurveMetadataEditor::Construct::__anon1f63b3220202

Source/Editor/Persona/Private/SAnimCurveMetadataEditor.cpp, строка 396 · function

```
SAnimCurveMetadataEditor::Construct::__anon1f63b3220202()
```

Лямбда AST · строки 396–409

```
395 Захват лямбды — [this]
397 Записывает в CurrentCurveFlag значение EAnimCurveMetadataEditorFilterFlags::None
399 Перебор — for(const TSharedRef<FFilterBase<EAnimCurveMetadataEditorFilterFlags>>& Filter : Filters)
401   Объявляет — TSharedRef<FAnimCurveMetadataEditorFilter> AnimCurveFilter = StaticCastSharedRef<FAnimCurveMetadataEditorFilter>(Filter);
402   Если (AnimCurveFilter->IsActive())
404     Обновляет CurrentCurveFlag операцией |= с AnimCurveFilter->GetFlags()
408 Вызывает RefreshCurveList(false)
```

<a id="sym-1071049"></a>

## SAnimCurveMetadataEditor::Construct::__anon1f63b3220302

Source/Editor/Persona/Private/SAnimCurveMetadataEditor.cpp, строка 427 · function

```
SAnimCurveMetadataEditor::Construct::__anon1f63b3220302()
```

Лямбда AST · строки 427–430

```
426 Захват лямбды — [this]
428 Вызывает OnAddClicked()
429 Возвращает FReply::Handled()
```

<a id="sym-1071050"></a>

## SAnimCurveMetadataEditor::Construct::__anon1f63b3220402

Source/Editor/Persona/Private/SAnimCurveMetadataEditor.cpp, строка 441 · function

```
SAnimCurveMetadataEditor::Construct::__anon1f63b3220402()
```

Лямбда AST · строки 441–444

```
440 Захват лямбды — [this]
442 Вызывает FindReplaceCurves()
443 Возвращает FReply::Handled()
```

<a id="sym-1071051"></a>

## SAnimCurveMetadataEditor::~SAnimCurveMetadataEditor

Source/Editor/Persona/Private/SAnimCurveMetadataEditor.cpp, строка 508 · function

```
SAnimCurveMetadataEditor::~SAnimCurveMetadataEditor()
```

AST · строки 508–520

```
510 Если (PreviewScenePtr.IsValid() )
512   Вызывает PreviewScenePtr.Pin()->UnregisterOnPreviewMeshChanged(this)
513   Вызывает PreviewScenePtr.Pin()->UnregisterOnAnimChanged(this)
516 Если (UAnimCurveMetaData* AnimCurveMetaData = GetAnimCurveMetaData())
518   Вызывает AnimCurveMetaData->UnregisterOnCurveMetaDataChanged(CurveMetaDataChangedHandle)
```

<a id="sym-1071052"></a>

## SAnimCurveMetadataEditor::OnKeyDown

Source/Editor/Persona/Private/SAnimCurveMetadataEditor.cpp, строка 522 · function

```
FReply SAnimCurveMetadataEditor::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

AST · строки 522–529

```
524 Если (UICommandList.IsValid() && UICommandList->ProcessCommandBindings(InKeyEvent))
526   Возвращает FReply::Handled()
528 Возвращает FReply::Unhandled()
```

<a id="sym-1071053"></a>

## SAnimCurveMetadataEditor::BindCommands

Source/Editor/Persona/Private/SAnimCurveMetadataEditor.cpp, строка 531 · function

```
void SAnimCurveMetadataEditor::BindCommands()
```

AST · строки 531–574

```
534 Вызывает check(!UICommandList.IsValid())
536 Записывает в UICommandList значение MakeShareable(new FUICommandList)
538 Объявляет — FUICommandList& CommandList = *UICommandList;
541 Объявляет — const FCurveViewerCommands& MenuActions = FCurveViewerCommands::Get();
545 Вызывает CommandList.MapAction( FGenericCommands::Get().Rename, FExecuteAction::CreateSP(this, &SAnimCurveMetadataEditor::OnRenameClicked), FCanExecuteAction::CreateSP(this, &SAnimCurveMetadataEditor::CanRename))
550 Вызывает CommandList.MapAction( FGenericCommands::Get().Delete, FExecuteAction::CreateSP(this, &SAnimCurveMetadataEditor::OnDeleteNameClicked), FCanExecuteAction::CreateSP(this, &SAnimCurveMetadataEditor::CanDelete))
555 Вызывает CommandList.MapAction( FGenericCommands::Get().Copy, FExecuteAction::CreateSP(this, &SAnimCurveMetadataEditor::OnCopyClicked), FCanExecuteAction::CreateSP(this, &SAnimCurveMetadataEditor::CanCopy))
560 Вызывает CommandList.MapAction( FGenericCommands::Get().Paste, FExecuteAction::CreateSP(this, &SAnimCurveMetadataEditor::OnPasteClicked), FCanExecuteAction::CreateSP(this, &SAnimCurveMetadataEditor::CanPaste))
565 Вызывает CommandList.MapAction( MenuActions.AddCurve, FExecuteAction::CreateSP(this, &SAnimCurveMetadataEditor::OnAddClicked), FCanExecuteAction())
570 Вызывает CommandList.MapAction( MenuActions.FindCurveUses, FExecuteAction::CreateSP(this, &SAnimCurveMetadataEditor::OnFindCurveUsesClicked), FCanExecuteAction::CreateSP(this, &SAnimCurveMetadataEditor::CanFindCurveUses))
```

<a id="sym-1071054"></a>

## SAnimCurveMetadataEditor::OnPreviewMeshChanged

Source/Editor/Persona/Private/SAnimCurveMetadataEditor.cpp, строка 576 · function

```
void SAnimCurveMetadataEditor::OnPreviewMeshChanged(class USkeletalMesh * OldPreviewMesh,class USkeletalMesh * NewPreviewMesh)
```

Передаёт управление RefreshCurveList с аргументами true. Сам вызов записан как отдельная инструкция.

AST · строки 576–579

```
578 Вызывает RefreshCurveList(true)
```

<a id="sym-1071055"></a>

## SAnimCurveMetadataEditor::OnFilterTextChanged

Source/Editor/Persona/Private/SAnimCurveMetadataEditor.cpp, строка 581 · function

```
void SAnimCurveMetadataEditor::OnFilterTextChanged(const FText & SearchText)
```

AST · строки 581–586

```
583 Записывает в FilterText значение SearchText
585 Вызывает RefreshCurveList(false)
```

<a id="sym-1071056"></a>

## SAnimCurveMetadataEditor::OnCurvesChanged

Source/Editor/Persona/Private/SAnimCurveMetadataEditor.cpp, строка 588 · function

```
void SAnimCurveMetadataEditor::OnCurvesChanged()
```

Передаёт управление RefreshCurveList с аргументами true. Сам вызов записан как отдельная инструкция.

AST · строки 588–591

```
590 Вызывает RefreshCurveList(true)
```

<a id="sym-1071057"></a>

## SAnimCurveMetadataEditor::OnFilterTextCommitted

Source/Editor/Persona/Private/SAnimCurveMetadataEditor.cpp, строка 593 · function

```
void SAnimCurveMetadataEditor::OnFilterTextCommitted(const FText & SearchText,ETextCommit::Type CommitInfo)
```

Передаёт управление OnFilterTextChanged с аргументами  SearchText . Сам вызов записан как отдельная инструкция.

AST · строки 593–597

```
596 Вызывает OnFilterTextChanged( SearchText )
```

<a id="sym-1071058"></a>

## SAnimCurveMetadataEditor::GenerateAnimCurveRow

Source/Editor/Persona/Private/SAnimCurveMetadataEditor.cpp, строка 599 · function

```
TSharedRef<ITableRow> SAnimCurveMetadataEditor::GenerateAnimCurveRow(TSharedPtr<FAnimCurveMetadataEditorItem> InInfo,const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 599–607

```
601 Вызывает check( InInfo.IsValid() )
603 Возвращает SNew( SAnimCurveMetadataEditorRow, OwnerTable, PreviewScenePtr.Pin().ToSharedRef() ) .Item( InInfo ) .AnimCurveViewerPtr( SharedThis(this) )
```

<a id="sym-1071059"></a>

## SAnimCurveMetadataEditor::OnGetContextMenuContent

Source/Editor/Persona/Private/SAnimCurveMetadataEditor.cpp, строка 609 · function

```
TSharedPtr<SWidget> SAnimCurveMetadataEditor::OnGetContextMenuContent() const
```

AST · строки 609–628

```
611 Объявляет — const bool bShouldCloseWindowAfterMenuSelection = true;
612 Объявляет — FMenuBuilder MenuBuilder( bShouldCloseWindowAfterMenuSelection, UICommandList);
614 Объявляет — const FCurveViewerCommands& Actions = FCurveViewerCommands::Get();
616 Вызывает MenuBuilder.BeginSection("AnimCurveAction", LOCTEXT( "CurveAction", "Curve Actions" ) )
618 Вызывает MenuBuilder.AddMenuEntry(FGenericCommands::Get().Rename, NAME_None, LOCTEXT("RenameSmartNameLabel", "Rename Curve"), LOCTEXT("RenameSmartNameToolTip", "Rename the selected curve"))
619 Вызывает MenuBuilder.AddMenuEntry(FGenericCommands::Get().Delete, NAME_None, LOCTEXT("DeleteSmartNameLabel", "Delete Curve"), LOCTEXT("DeleteSmartNameToolTip", "Delete the selected curve"))
620 Вызывает MenuBuilder.AddMenuEntry(FGenericCommands::Get().Copy)
621 Вызывает MenuBuilder.AddMenuEntry(FGenericCommands::Get().Paste)
622 Вызывает MenuBuilder.AddMenuEntry(Actions.AddCurve)
623 Вызывает MenuBuilder.AddMenuEntry(Actions.FindCurveUses)
625 Вызывает MenuBuilder.EndSection()
627 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-1071060"></a>

## SAnimCurveMetadataEditor::OnRenameClicked

Source/Editor/Persona/Private/SAnimCurveMetadataEditor.cpp, строка 630 · function

```
void SAnimCurveMetadataEditor::OnRenameClicked()
```

AST · строки 630–635

```
632 Объявляет — TArray< TSharedPtr<FAnimCurveMetadataEditorItem> > SelectedItems = AnimCurveListView->GetSelectedItems();
634 Вызывает SelectedItems[0]->EditableText->EnterEditingMode()
```

<a id="sym-1071061"></a>

## SAnimCurveMetadataEditor::CanRename

Source/Editor/Persona/Private/SAnimCurveMetadataEditor.cpp, строка 637 · function

```
bool SAnimCurveMetadataEditor::CanRename()
```

AST · строки 637–640

```
639 Возвращает AnimCurveListView->GetNumItemsSelected() == 1
```

<a id="sym-1071062"></a>

## SAnimCurveMetadataEditor::OnAddClicked

Source/Editor/Persona/Private/SAnimCurveMetadataEditor.cpp, строка 642 · function

```
void SAnimCurveMetadataEditor::OnAddClicked()
```

AST · строки 642–657

```
644 Объявляет — TSharedRef<STextEntryPopup> TextEntry = SNew(STextEntryPopup) .Label(LOCTEXT("NewSmartnameLabel", "New Name")) .OnTextCommitted(this, &SAnimCurveMetadataEditor::CreateNewNameEntry);
649 Объявляет — FSlateApplication& SlateApp = FSlateApplication::Get();
650 Вызывает SlateApp.PushMenu( AsShared(), FWidgetPath(), TextEntry, SlateApp.GetCursorPos(), FPopupTransitionEffect::TypeInPopup )
```

<a id="sym-1071063"></a>

## SAnimCurveMetadataEditor::OnFindCurveUsesClicked

Source/Editor/Persona/Private/SAnimCurveMetadataEditor.cpp, строка 659 · function

```
void SAnimCurveMetadataEditor::OnFindCurveUsesClicked()
```

Передаёт управление FindReplaceCurves без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 659–662

```
661 Вызывает FindReplaceCurves()
```

<a id="sym-1071064"></a>

## SAnimCurveMetadataEditor::CanFindCurveUses

Source/Editor/Persona/Private/SAnimCurveMetadataEditor.cpp, строка 664 · function

```
bool SAnimCurveMetadataEditor::CanFindCurveUses()
```

AST · строки 664–667

```
666 Возвращает AnimCurveListView->GetNumItemsSelected() == 1
```

<a id="sym-1071065"></a>

## SAnimCurveMetadataEditor::FindReplaceCurves

Source/Editor/Persona/Private/SAnimCurveMetadataEditor.cpp, строка 669 · function

```
void SAnimCurveMetadataEditor::FindReplaceCurves()
```

AST · строки 669–703

```
671 Объявляет — FName CurveName = NAME_None;
672 Объявляет — bool bMorphTarget = false;
673 Объявляет — bool bMaterial = false;
674 Объявляет — TArray<TSharedPtr<FAnimCurveMetadataEditorItem>> SelectedItems = AnimCurveListView->GetSelectedItems();
675 Если (SelectedItems.Num() > 0)
677   Записывает в CurveName значение SelectedItems[0]->CurveName
678   Записывает в bMorphTarget значение EnumHasAnyFlags(SelectedItems[0]->Flags, EAnimCurveMetadataEditorFilterFlags::MorphTarget)
679   Записывает в bMaterial значение EnumHasAnyFlags(SelectedItems[0]->Flags, EAnimCurveMetadataEditorFilterFlags::Material)
682 Если (TSharedPtr<SDockTab> ActiveTab = FGlobalTabmanager::Get()->GetActiveTab())
684   Если (TSharedPtr<FTabManager> TabManager = ActiveTab->GetTabManagerPtr())
686     Если (TSharedPtr<SDockTab> Tab = TabManager->TryInvokeTab(FPersonaTabs::FindReplaceID))
688       Объявляет — TSharedRef<IAnimAssetFindReplace> FindReplaceWidget = StaticCastSharedRef<IAnimAssetFindReplace>(Tab->GetContent());
689       Вызывает FindReplaceWidget->SetCurrentProcessor(UAnimAssetFindReplaceCurves::StaticClass())
690       Если (CurveName != NAME_None)
692         Если (UAnimAssetFindReplaceCurves* Processor = FindReplaceWidget->GetProcessor<UAnimAssetFindReplaceCurves>())
694           Вызывает Processor->SetFindString(CurveName.ToString())
695           Вызывает Processor->SetFindWholeWord(true)
696           Вызывает Processor->SetSearchMaterials(bMaterial)
697           Вызывает Processor->SetSearchMorphTargets(bMorphTarget)
```

<a id="sym-1071066"></a>

## SAnimCurveMetadataEditor::CreateNewNameEntry

Source/Editor/Persona/Private/SAnimCurveMetadataEditor.cpp, строка 705 · function

```
void SAnimCurveMetadataEditor::CreateNewNameEntry(const FText & CommittedText,ETextCommit::Type CommitType)
```

AST · строки 705–721

```
707 Вызывает FSlateApplication::Get().DismissAllMenus()
709 Если (UAnimCurveMetaData* AnimCurveMetaData = GetAnimCurveMetaData())
711   Если (!CommittedText.IsEmpty() && CommitType == ETextCommit::OnEnter)
713     Объявляет — FName NewName = FName(*CommittedText.ToString());
714     Если (AnimCurveMetaData->AddCurveMetaData(NewName))
717       Вызывает RefreshCurveList(true)
```

<a id="sym-1071067"></a>

## SAnimCurveMetadataEditor::GetAnimInstance

Source/Editor/Persona/Private/SAnimCurveMetadataEditor.cpp, строка 723 · function

```
UAnimInstance * SAnimCurveMetadataEditor::GetAnimInstance() const
```

AST · строки 723–726

```
725 Возвращает PreviewScenePtr.Pin()->GetPreviewMeshComponent()->GetAnimInstance()
```

<a id="sym-1071068"></a>

## SAnimCurveMetadataEditor::CreateAnimCurveList

Source/Editor/Persona/Private/SAnimCurveMetadataEditor.cpp, строка 728 · function

```
void SAnimCurveMetadataEditor::CreateAnimCurveList(const FString & SearchText,bool bInFullRefresh)
```

AST · строки 728–824

```
730 Если (UAnimCurveMetaData* AnimCurveMetaData = GetAnimCurveMetaData())
732   Объявляет — bool bDirty = bInFullRefresh;
734   Вызывает AnimCurveList.Reset()
736   Если (bInFullRefresh)
738     Вызывает AllSeenAnimCurvesMap.Reset()
741   Объявляет — auto AddCurve = [this, AnimCurveMetaData](FName InCurveName, EAnimCurveMetadataEditorFilterFlags InFlags) { // Only add if the curve doesnt exist TSharedPtr<FAnimCurveMetadataEditorItem>* ExistingItem = AllSeenAnimCurvesMap.Find(InCurveName); if(ExistingItem == nullptr) { UEditorAnimCurveBoneLinks* EditorMirrorObj = Cast<UEditorAnimCurveBoneLinks> (EditorObjectTracker.GetEditorObjectForClass(UEditorAnimCurveBoneLinks::StaticClass())); EditorMirrorObj->Initialize(AnimCurveMetaData, InCurveName, FOnAnimCurveBonesChange::CreateSP(this, &SAnimCurveMetadataEditor::ApplyCurveBoneLinks)); TSharedRef<FAnimCurveMetadataEditorItem> NewInfo = FAnimCurveMetadataEditorItem::Make(AnimCurveMetaData, InCurveName, InFlags, EditorMirrorObj); AllSeenAnimCurvesMap.Add(InCurveName, NewInfo); } else { (*ExistingItem)->Flags = InFlags; } };
760   Вызывает AnimCurveMetaData->ForEachCurveMetaData([&AddCurve](FName InCurveName, const FCurveMetaData& InCurveMetaData) { EAnimCurveMetadataEditorFilterFlags Flags = EAnimCurveMetadataEditorFilterFlags::None; if(InCurveMetaData.Type.bMaterial) { Flags |= EAnimCurveMetadataEditorFilterFlags::Material; } if(InCurveMetaData.Type.bMorphtarget) { Flags |= EAnimCurveMetadataEditorFilterFlags::MorphTarget; } AddCurve(InCurveName, Flags); })
775   Перебор — for (const TPair<FName, TSharedPtr<FAnimCurveMetadataEditorItem>>& CurveNameValuePair : AllSeenAnimCurvesMap)
777     Объявляет — TSharedPtr<FAnimCurveMetadataEditorItem> Item = CurveNameValuePair.Value;
779     Объявляет — bool bAddToList = true;
782     Если (!FilterText.IsEmpty())
784       Если (!CurveNameValuePair.Key.ToString().Contains(*FilterText.ToString()))
786         Записывает в bAddToList значение false
790     Если (CurrentCurveFlag != EAnimCurveMetadataEditorFilterFlags::None)
792       Записывает в bAddToList значение EnumHasAnyFlags(Item->Flags, CurrentCurveFlag)
795     Если (Item->bShown != bAddToList)
797       Записывает в Item->bShown значение bAddToList
798       Записывает в bDirty значение true
802     Если (bAddToList)
804       Вызывает AnimCurveList.Add(Item)
808   Если (bDirty)
811     Операция — struct FSortSmartNamesAlphabetically { bool operator()(const TSharedPtr<FAnimCurveMetadataEditorItem>& A, const TSharedPtr<FAnimCurveMetadataEditorItem>& B) const { return (A.Get()->CurveName.Compare(B.Get()->CurveName) < 0); } }
819     Вызывает AnimCurveList.Sort(FSortSmartNamesAlphabetically())
821     Вызывает AnimCurveListView->RequestListRefresh()
```

<a id="sym-1071069"></a>

## SAnimCurveMetadataEditor::CreateAnimCurveList::__anon1f63b3220502

Source/Editor/Persona/Private/SAnimCurveMetadataEditor.cpp, строка 742 · function

```
SAnimCurveMetadataEditor::CreateAnimCurveList::__anon1f63b3220502(FName InCurveName, EAnimCurveMetadataEditorFilterFlags InFlags)
```

Лямбда AST · строки 742–757

```
741 Захват лямбды — [this, AnimCurveMetaData]
744 Объявляет — TSharedPtr<FAnimCurveMetadataEditorItem>* ExistingItem = AllSeenAnimCurvesMap.Find(InCurveName);
745 Если (ExistingItem == nullptr)
747   Объявляет — UEditorAnimCurveBoneLinks* EditorMirrorObj = Cast<UEditorAnimCurveBoneLinks> (EditorObjectTracker.GetEditorObjectForClass(UEditorAnimCurveBoneLinks::StaticClass()));
748   Вызывает EditorMirrorObj->Initialize(AnimCurveMetaData, InCurveName, FOnAnimCurveBonesChange::CreateSP(this, &SAnimCurveMetadataEditor::ApplyCurveBoneLinks))
749   Объявляет — TSharedRef<FAnimCurveMetadataEditorItem> NewInfo = FAnimCurveMetadataEditorItem::Make(AnimCurveMetaData, InCurveName, InFlags, EditorMirrorObj);
751   Вызывает AllSeenAnimCurvesMap.Add(InCurveName, NewInfo)
753 Иначе
755   Записывает в (*ExistingItem)->Flags значение InFlags
```

<a id="sym-1071070"></a>

## SAnimCurveMetadataEditor::CreateAnimCurveList::__anon1f63b3220602

Source/Editor/Persona/Private/SAnimCurveMetadataEditor.cpp, строка 761 · function

```
SAnimCurveMetadataEditor::CreateAnimCurveList::__anon1f63b3220602(FName InCurveName, const FCurveMetaData& InCurveMetaData)
```

Лямбда AST · строки 761–772

```
760 Захват лямбды — [&AddCurve]
762 Объявляет — EAnimCurveMetadataEditorFilterFlags Flags = EAnimCurveMetadataEditorFilterFlags::None;
763 Если (InCurveMetaData.Type.bMaterial)
765   Обновляет Flags операцией |= с EAnimCurveMetadataEditorFilterFlags::Material
767 Если (InCurveMetaData.Type.bMorphtarget)
769   Обновляет Flags операцией |= с EAnimCurveMetadataEditorFilterFlags::MorphTarget
771 Вызывает AddCurve(InCurveName, Flags)
```

<a id="sym-1071071"></a>

## SAnimCurveMetadataEditor::CreateAnimCurveList::FSortSmartNamesAlphabetically::operator ()

Source/Editor/Persona/Private/SAnimCurveMetadataEditor.cpp, строка 813 · function

```
bool SAnimCurveMetadataEditor::CreateAnimCurveList::FSortSmartNamesAlphabetically::operator ()(const TSharedPtr<FAnimCurveMetadataEditorItem> & A,const TSharedPtr<FAnimCurveMetadataEditorItem> & B) const
```

AST · строки 813–816

```
815 Возвращает (A.Get()->CurveName.Compare(B.Get()->CurveName) < 0)
```

<a id="sym-1071072"></a>

## SAnimCurveMetadataEditor::PostUndoRedo

Source/Editor/Persona/Private/SAnimCurveMetadataEditor.cpp, строка 826 · function

```
void SAnimCurveMetadataEditor::PostUndoRedo()
```

Передаёт управление RefreshCurveList с аргументами true. Сам вызов записан как отдельная инструкция.

AST · строки 826–829

```
828 Вызывает RefreshCurveList(true)
```

<a id="sym-1071073"></a>

## SAnimCurveMetadataEditor::OnPreviewAssetChanged

Source/Editor/Persona/Private/SAnimCurveMetadataEditor.cpp, строка 831 · function

```
void SAnimCurveMetadataEditor::OnPreviewAssetChanged(class UAnimationAsset * NewAsset)
```

AST · строки 831–835

```
833 Вызывает OverrideCurves.Empty()
834 Вызывает RefreshCurveList(true)
```

<a id="sym-1071074"></a>

## SAnimCurveMetadataEditor::RefreshCurveList

Source/Editor/Persona/Private/SAnimCurveMetadataEditor.cpp, строка 837 · function

```
void SAnimCurveMetadataEditor::RefreshCurveList(bool bInFullRefresh)
```

AST · строки 837–840

```
839 Вызывает CreateAnimCurveList(FilterText.ToString(), bInFullRefresh)
```

<a id="sym-1071075"></a>

## SAnimCurveMetadataEditor::OnNameCommitted

Source/Editor/Persona/Private/SAnimCurveMetadataEditor.cpp, строка 842 · function

```
void SAnimCurveMetadataEditor::OnNameCommitted(const FText & InNewName,ETextCommit::Type,TSharedPtr<FAnimCurveMetadataEditorItem> Item)
```

AST · строки 842–875

```
844 Если (UAnimCurveMetaData* AnimCurveMetaData = GetAnimCurveMetaData())
846   Объявляет — FName NewName(*InNewName.ToString());
847   Если (NewName == Item->CurveName)
851   Иначе
851     Если (NewName != NAME_None)
853       Если (!AnimCurveMetaData->RenameCurveMetaData(Item->CurveName, NewName))
855         Объявляет — FFormatNamedArguments Args;
856         Вызывает Args.Add(TEXT("InvalidName"), FText::FromName(NewName) )
857         Объявляет — FNotificationInfo Info(FText::Format(LOCTEXT("AnimCurveRenamed", "The name \"{InvalidName}\" is invalid or already used."), Args));
859         Записывает в Info.bUseLargeFont значение false
860         Записывает в Info.ExpireDuration значение 5.0f
862         Объявляет — TSharedPtr<SNotificationItem> Notification = FSlateNotificationManager::Get().AddNotification(Info);
863         Если (Notification.IsValid())
865           Вызывает Notification->SetCompletionState(SNotificationItem::CS_Fail)
868       Иначе
870         Вызывает AllSeenAnimCurvesMap.Remove(Item->CurveName)
871         Вызывает AnimCurveList.Remove(Item)
```

<a id="sym-1071076"></a>

## SAnimCurveMetadataEditor::OnDeleteNameClicked

Source/Editor/Persona/Private/SAnimCurveMetadataEditor.cpp, строка 877 · function

```
void SAnimCurveMetadataEditor::OnDeleteNameClicked()
```

AST · строки 877–891

```
879 Объявляет — TArray< TSharedPtr<FAnimCurveMetadataEditorItem> > SelectedItems = AnimCurveListView->GetSelectedItems();
880 Объявляет — TArray<FName> SelectedNames;
882 Перебор — for (TSharedPtr<FAnimCurveMetadataEditorItem> Item : SelectedItems)
884   Вызывает SelectedNames.Add(Item->CurveName)
887 Если (UAnimCurveMetaData* AnimCurveMetaData = GetAnimCurveMetaData())
889   Вызывает AnimCurveMetaData->RemoveCurveMetaData(SelectedNames)
```

<a id="sym-1071077"></a>

## SAnimCurveMetadataEditor::CanDelete

Source/Editor/Persona/Private/SAnimCurveMetadataEditor.cpp, строка 893 · function

```
bool SAnimCurveMetadataEditor::CanDelete()
```

AST · строки 893–896

```
895 Возвращает AnimCurveListView->GetNumItemsSelected() > 0
```

<a id="sym-1071078"></a>

## SAnimCurveMetadataEditor::OnCopyClicked

Source/Editor/Persona/Private/SAnimCurveMetadataEditor.cpp, строка 900 · function

```
void SAnimCurveMetadataEditor::OnCopyClicked()
```

AST · строки 900–925

```
902 Если (UAnimCurveMetaData* AnimCurveMetaData = GetAnimCurveMetaData())
904   Объявляет — TArray<TSharedPtr<FAnimCurveMetadataEditorItem>> SelectedItems = AnimCurveListView->GetSelectedItems();
906   Объявляет — FAnimCurveMetadataEditorClipboard Clipboard;
908   Перебор — for (TSharedPtr<FAnimCurveMetadataEditorItem> Item : SelectedItems)
910     Объявляет — FAnimCurveMetadataEditorClipboardEntry Entry;
911     Записывает в Entry.CurveName значение Item->CurveName
913     Если (const FCurveMetaData* CurveMetaData = AnimCurveMetaData->GetCurveMetaData(Item->CurveName))
915       Записывает в Entry.MetaData значение *CurveMetaData
918     Вызывает Clipboard.Entries.Add(Entry)
921   Объявляет — FString ClipboardString = ClipboardHeader;
922   Вызывает FAnimCurveMetadataEditorClipboard::StaticStruct()->ExportText(ClipboardString, &Clipboard, nullptr, nullptr, PPF_None, nullptr)
923   Вызывает FPlatformApplicationMisc::ClipboardCopy(*ClipboardString)
```

<a id="sym-1071079"></a>

## SAnimCurveMetadataEditor::CanCopy

Source/Editor/Persona/Private/SAnimCurveMetadataEditor.cpp, строка 927 · function

```
bool SAnimCurveMetadataEditor::CanCopy() const
```

AST · строки 927–930

```
929 Возвращает AnimCurveListView->GetNumItemsSelected() > 0
```

<a id="sym-1071080"></a>

## SAnimCurveMetadataEditor::OnPasteClicked

Source/Editor/Persona/Private/SAnimCurveMetadataEditor.cpp, строка 932 · function

```
void SAnimCurveMetadataEditor::OnPasteClicked()
```

AST · строки 932–955

```
934 Если (UAnimCurveMetaData* AnimCurveMetaData = GetAnimCurveMetaData())
936   Объявляет — FScopedTransaction Transaction(LOCTEXT("PasteCurves", "Paste Curves"));
938   Объявляет — FString TextToImport;
939   Вызывает FPlatformApplicationMisc::ClipboardPaste(TextToImport)
940   Вызывает TextToImport.RemoveFromStart(ClipboardHeader)
942   Объявляет — FAnimCurveMetadataEditorClipboard Clipboard;
943   Вызывает FAnimCurveMetadataEditorClipboard::StaticStruct()->ImportText(*TextToImport, &Clipboard, nullptr, PPF_None, GLog, FAnimCurveMetadataEditorClipboard::StaticStruct()->GetName())
945   Перебор — for(const FAnimCurveMetadataEditorClipboardEntry& Entry : Clipboard.Entries)
947     Вызывает AnimCurveMetaData->AddCurveMetaData(Entry.CurveName)
948     Вызывает AnimCurveMetaData->SetCurveMetaDataBoneLinks(Entry.CurveName, Entry.MetaData.LinkedBones, Entry.MetaData.MaxLOD, GetSkeleton())
949     Вызывает AnimCurveMetaData->SetCurveMetaDataMaterial(Entry.CurveName, Entry.MetaData.Type.bMaterial)
950     Вызывает AnimCurveMetaData->SetCurveMetaDataMorphTarget(Entry.CurveName, Entry.MetaData.Type.bMorphtarget)
952     Вызывает RefreshCurveList(true)
```

<a id="sym-1071081"></a>

## SAnimCurveMetadataEditor::CanPaste

Source/Editor/Persona/Private/SAnimCurveMetadataEditor.cpp, строка 957 · function

```
bool SAnimCurveMetadataEditor::CanPaste() const
```

AST · строки 957–962

```
959 Объявляет — FString TextToImport;
960 Вызывает FPlatformApplicationMisc::ClipboardPaste(TextToImport)
961 Возвращает TextToImport.StartsWith(ClipboardHeader)
```

<a id="sym-1071082"></a>

## SAnimCurveMetadataEditor::OnSelectionChanged

Source/Editor/Persona/Private/SAnimCurveMetadataEditor.cpp, строка 964 · function

```
void SAnimCurveMetadataEditor::OnSelectionChanged(TSharedPtr<FAnimCurveMetadataEditorItem> InItem,ESelectInfo::Type SelectInfo)
```

AST · строки 964–1001

```
966 Если (SelectInfo != ESelectInfo::Direct)
969   Если (UAnimCurveMetaData* AnimCurveMetaData = GetAnimCurveMetaData())
972     Объявляет — TArray<UObject*> SelectedObjects;
974     Объявляет — TArray< TSharedPtr< FAnimCurveMetadataEditorItem > > SelectedRows = AnimCurveListView->GetSelectedItems();
975     Цикл — for (auto ItemIt = SelectedRows.CreateIterator(); ItemIt; ++ItemIt)
977       Объявляет — TSharedPtr< FAnimCurveMetadataEditorItem > RowItem = (*ItemIt);
978       Объявляет — UEditorAnimCurveBoneLinks* EditorMirrorObj = RowItem->EditorMirrorObject;
979       Если (RowItem == InItem)
982         Объявляет — TArray<FBoneReference> BoneLinks;
983         Объявляет — FName CurrentName = RowItem->CurveName;
984         Объявляет — const FCurveMetaData* CurveMetaData = AnimCurveMetaData->GetCurveMetaData(CurrentName);
985         Объявляет — uint8 MaxLOD = 0xFF;
986         Если (CurveMetaData)
988           Записывает в BoneLinks значение CurveMetaData->LinkedBones
989           Записывает в MaxLOD значение CurveMetaData->MaxLOD
992         Вызывает EditorMirrorObj->Refresh(CurrentName, BoneLinks, MaxLOD)
995       Вызывает SelectedObjects.Add(EditorMirrorObj)
998     Вызывает OnObjectsSelected.ExecuteIfBound(SelectedObjects)
```

<a id="sym-1071083"></a>

## SAnimCurveMetadataEditor::ApplyCurveBoneLinks

Source/Editor/Persona/Private/SAnimCurveMetadataEditor.cpp, строка 1003 · function

```
void SAnimCurveMetadataEditor::ApplyCurveBoneLinks(UEditorAnimCurveBoneLinks * EditorObj)
```

AST · строки 1003–1012

```
1005 Если (UAnimCurveMetaData* AnimCurveMetaData = GetAnimCurveMetaData())
1007   Если (EditorObj && !GIsTransacting)
1009     Вызывает AnimCurveMetaData->SetCurveMetaDataBoneLinks(EditorObj->CurveName, EditorObj->ConnectedBones, EditorObj->MaxLOD, GetSkeleton())
```

<a id="sym-1071084"></a>

## SAnimCurveMetadataEditor::HandleCurveMetaDataChange

Source/Editor/Persona/Private/SAnimCurveMetadataEditor.cpp, строка 1014 · function

```
void SAnimCurveMetadataEditor::HandleCurveMetaDataChange()
```

AST · строки 1014–1018

```
1016 Вызывает AnimCurveList.Empty()
1017 Вызывает RefreshCurveList(true)
```

<a id="sym-1071085"></a>

## SAnimCurveMetadataEditor::GetAnimCurveMetaData

Source/Editor/Persona/Private/SAnimCurveMetadataEditor.cpp, строка 1020 · function

```
UAnimCurveMetaData * SAnimCurveMetadataEditor::GetAnimCurveMetaData() const
```

AST · строки 1020–1028

```
1022 Если (IInterface_AssetUserData* AssetUserData = AnimCurveMetaDataHost.Get())
1024   Возвращает AssetUserData->GetAssetUserData<UAnimCurveMetaData>()
1027 Возвращает nullptr
```

<a id="sym-1071086"></a>

## SAnimCurveMetadataEditor::GetSkeleton

Source/Editor/Persona/Private/SAnimCurveMetadataEditor.cpp, строка 1030 · function

```
USkeleton * SAnimCurveMetadataEditor::GetSkeleton() const
```

AST · строки 1030–1042

```
1032 Если (USkeleton* Skeleton = Cast<USkeleton>(AnimCurveMetaDataHost.Get()))
1034   Возвращает Skeleton
1036 Иначе
1036   Если (USkeletalMesh* SkeletalMesh = Cast<USkeletalMesh>(AnimCurveMetaDataHost.Get()))
1038     Возвращает SkeletalMesh->GetSkeleton()
1041 Возвращает nullptr
```

<a id="sym-1071087"></a>

## FAnimCurveMetadataEditorItem::Make

Source/Editor/Persona/Private/SAnimCurveMetadataEditor.h, строка 69 · function

```
TSharedRef<FAnimCurveMetadataEditorItem> FAnimCurveMetadataEditorItem::Make(UAnimCurveMetaData * InAnimCurveMetaData,const FName & InCurveName,EAnimCurveMetadataEditorFilterFlags InFlags,UEditorAnimCurveBoneLinks * InEditorMirrorObject)
```

AST · строки 69–72

```
71 Возвращает MakeShareable(new FAnimCurveMetadataEditorItem(InAnimCurveMetaData, InCurveName, InFlags, InEditorMirrorObject))
```

<a id="sym-1071088"></a>

## FAnimCurveMetadataEditorItem::FAnimCurveMetadataEditorItem

Source/Editor/Persona/Private/SAnimCurveMetadataEditor.h, строка 76 · function

```
FAnimCurveMetadataEditorItem::FAnimCurveMetadataEditorItem(UAnimCurveMetaData * InAnimCurveMetaData,const FName & InCurveName,EAnimCurveMetadataEditorFilterFlags InFlags,UEditorAnimCurveBoneLinks * InEditorMirrorObject)
```

AST · строки 76–82

```
77 Инициализирует — : CurveName(InCurveName) , AnimCurveMetaData(InAnimCurveMetaData) , EditorMirrorObject(InEditorMirrorObject) , Flags(InFlags) , bShown(false)
82 Пустое тело функции.
```

<a id="sym-1071089"></a>

## SAnimCurveMetadataEditorRow::SLATE_BEGIN_ARGS

Source/Editor/Persona/Private/SAnimCurveMetadataEditor.h, строка 92 · function

```
SAnimCurveMetadataEditorRow::SLATE_BEGIN_ARGS(SAnimCurveMetadataEditorRow)
```

AST · строки 92–92

```
92 Пустое тело функции.
```

<a id="sym-1071090"></a>

## SAnimCurveMetadataEditorRow::SLATE_ARGUMENT

Source/Editor/Persona/Private/SAnimCurveMetadataEditor.h, строка 95 · prototype

```
SAnimCurveMetadataEditorRow::SLATE_ARGUMENT(TSharedPtr<FAnimCurveMetadataEditorItem>,Item)
```

[Одноимённые определения макроса](macros.md#macro-1803)

Комментарий исходника

```
The item for this row *
```

<a id="sym-1071091"></a>

## SAnimCurveMetadataEditorRow::GenerateWidgetForColumn

Source/Editor/Persona/Private/SAnimCurveMetadataEditor.h, строка 105 · prototype

```
TSharedRef<SWidget> SAnimCurveMetadataEditorRow::GenerateWidgetForColumn(const FName & ColumnName)
```

[Разбор связанной реализации](symbols-1072.md#sym-1071038)

Комментарий исходника

```
Overridden from SMultiColumnTableRow.  Generates a widget for this column of the tree row.
```

<a id="sym-1071092"></a>

## SAnimCurveMetadataEditorRow::OnAnimCurveTypeBoxChecked

Source/Editor/Persona/Private/SAnimCurveMetadataEditor.h, строка 109 · prototype

```
void SAnimCurveMetadataEditorRow::OnAnimCurveTypeBoxChecked(ECheckBoxState InState,bool bMorphTarget)
```

[Разбор связанной реализации](symbols-1072.md#sym-1071042)

Комментарий исходника

```
Curve Flag checks for morphtarget or material
```

<a id="sym-1071093"></a>

## SAnimCurveMetadataEditorRow::IsAnimCurveTypeBoxChangedChecked

Source/Editor/Persona/Private/SAnimCurveMetadataEditor.h, строка 110 · prototype

```
ECheckBoxState SAnimCurveMetadataEditorRow::IsAnimCurveTypeBoxChangedChecked(bool bMorphTarget) const
```

[Разбор связанной реализации](symbols-1072.md#sym-1071043)

<a id="sym-1071094"></a>

## SAnimCurveMetadataEditorRow::GetItemName

Source/Editor/Persona/Private/SAnimCurveMetadataEditor.h, строка 113 · prototype

```
FText SAnimCurveMetadataEditorRow::GetItemName() const
```

[Разбор связанной реализации](symbols-1072.md#sym-1071044)

Комментарий исходника

```
Returns name of this curve
```

<a id="sym-1071095"></a>

## SAnimCurveMetadataEditorRow::GetFilterText

Source/Editor/Persona/Private/SAnimCurveMetadataEditor.h, строка 115 · prototype

```
FText SAnimCurveMetadataEditorRow::GetFilterText() const
```

[Разбор связанной реализации](symbols-1072.md#sym-1071045)

Комментарий исходника

```
Get text we are filtering for
```

<a id="sym-1071096"></a>

## SAnimCurveMetadataEditorRow::GetCurveTypeWidget

Source/Editor/Persona/Private/SAnimCurveMetadataEditor.h, строка 126 · prototype

```
TSharedRef<SWidget> SAnimCurveMetadataEditorRow::GetCurveTypeWidget()
```

[Разбор связанной реализации](symbols-1072.md#sym-1071041)

Комментарий исходника

```
Returns curve type widget constructed
```

<a id="sym-1071097"></a>

## SAnimCurveMetadataEditorRow::GetNumConnectedBones

Source/Editor/Persona/Private/SAnimCurveMetadataEditor.h, строка 129 · prototype

```
FText SAnimCurveMetadataEditorRow::GetNumConnectedBones() const
```

[Разбор связанной реализации](symbols-1072.md#sym-1071039)

Комментарий исходника

```
returns display text for number of connected joint setting
```

<a id="sym-1071098"></a>

## SAnimCurveMetadataEditorRow::GetMaxLOD

Source/Editor/Persona/Private/SAnimCurveMetadataEditor.h, строка 132 · prototype

```
FText SAnimCurveMetadataEditorRow::GetMaxLOD() const
```

[Разбор связанной реализации](symbols-1072.md#sym-1071040)

Комментарий исходника

```
returns display text for max LOD setting
```

<a id="sym-1071099"></a>

## SAnimCurveMetadataEditor::SLATE_BEGIN_ARGS

Source/Editor/Persona/Private/SAnimCurveMetadataEditor.h, строка 141 · function

```
SAnimCurveMetadataEditor::SLATE_BEGIN_ARGS(SAnimCurveMetadataEditor)
```

AST · строки 141–142

```
142 Пустое тело функции.
```

<a id="sym-1071100"></a>

## SAnimCurveMetadataEditor::SLATE_END_ARGS

Source/Editor/Persona/Private/SAnimCurveMetadataEditor.h, строка 144 · prototype

```
SAnimCurveMetadataEditor::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-1071101"></a>

## SAnimCurveMetadataEditor::~SAnimCurveMetadataEditor

Source/Editor/Persona/Private/SAnimCurveMetadataEditor.h, строка 158 · prototype

```
SAnimCurveMetadataEditor::~SAnimCurveMetadataEditor()
```

[Разбор связанной реализации](symbols-1072.md#sym-1071051)

Комментарий исходника

```
Destructor - resets the animation curve
```

<a id="sym-1071102"></a>

## SAnimCurveMetadataEditor::OnKeyDown

Source/Editor/Persona/Private/SAnimCurveMetadataEditor.h, строка 161 · prototype

```
FReply SAnimCurveMetadataEditor::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

[Разбор связанной реализации](symbols-1072.md#sym-1071052)

Комментарий исходника

```
SWidget interface
```

<a id="sym-1071103"></a>

## SAnimCurveMetadataEditor::OnPreviewMeshChanged

Source/Editor/Persona/Private/SAnimCurveMetadataEditor.h, строка 169 · prototype

```
void SAnimCurveMetadataEditor::OnPreviewMeshChanged(class USkeletalMesh * OldPreviewMesh,class USkeletalMesh * NewPreviewMesh)
```

[Разбор связанной реализации](symbols-1072.md#sym-1071054)

Комментарий исходника

```
Is registered with Persona to handle when its preview mesh is changed.

@param NewPreviewMesh - The new preview mesh being used by Persona
```

<a id="sym-1071104"></a>

## SAnimCurveMetadataEditor::OnPreviewAssetChanged

Source/Editor/Persona/Private/SAnimCurveMetadataEditor.h, строка 176 · prototype

```
void SAnimCurveMetadataEditor::OnPreviewAssetChanged(class UAnimationAsset * NewPreviewAsset)
```

[Разбор связанной реализации](symbols-1072.md#sym-1071073)

Комментарий исходника

```
Is registered with Persona to handle when its preview asset is changed.

Pose Asset will have to add curve manually
```

<a id="sym-1071105"></a>

## SAnimCurveMetadataEditor::OnCurvesChanged

Source/Editor/Persona/Private/SAnimCurveMetadataEditor.h, строка 179 · prototype

```
void SAnimCurveMetadataEditor::OnCurvesChanged()
```

[Разбор связанной реализации](symbols-1072.md#sym-1071056)

Комментарий исходника

```
Is registered with Persona to handle when curves change.
```

<a id="sym-1071106"></a>

## SAnimCurveMetadataEditor::OnFilterTextChanged

Source/Editor/Persona/Private/SAnimCurveMetadataEditor.h, строка 187 · prototype

```
void SAnimCurveMetadataEditor::OnFilterTextChanged(const FText & SearchText)
```

[Разбор связанной реализации](symbols-1072.md#sym-1071055)

Комментарий исходника

```
Filters the SListView when the user changes the search text box (NameFilterBox)

@param SearchText - The text the user has typed
```

<a id="sym-1071107"></a>

## SAnimCurveMetadataEditor::OnFilterTextCommitted

Source/Editor/Persona/Private/SAnimCurveMetadataEditor.h, строка 197 · prototype

```
void SAnimCurveMetadataEditor::OnFilterTextCommitted(const FText & SearchText,ETextCommit::Type CommitInfo)
```

[Разбор связанной реализации](symbols-1072.md#sym-1071057)

Комментарий исходника

```
Filters the SListView when the user hits enter or clears the search box
Simply calls OnFilterTextChanged

@param SearchText - The text the user has typed
@param CommitInfo - Not used
```

<a id="sym-1071108"></a>

## SAnimCurveMetadataEditor::GenerateAnimCurveRow

Source/Editor/Persona/Private/SAnimCurveMetadataEditor.h, строка 207 · prototype

```
TSharedRef<ITableRow> SAnimCurveMetadataEditor::GenerateAnimCurveRow(TSharedPtr<FAnimCurveMetadataEditorItem> InInfo,const TSharedRef<STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-1072.md#sym-1071058)

Комментарий исходника

```
Create a widget for an entry in the tree from an info

@param InInfo - Shared pointer to the morph target we're generating a row for
@param OwnerTable - The table that owns this row

@return A new Slate widget, containing the UI for this row
```

<a id="sym-1071109"></a>

## SAnimCurveMetadataEditor::GetFilterText

Source/Editor/Persona/Private/SAnimCurveMetadataEditor.h, строка 213 · function

```
FText & SAnimCurveMetadataEditor::GetFilterText()
```

Границы Ctags · строки 213–213

```
213 Возвращает FilterText
```

<a id="sym-1071110"></a>

## SAnimCurveMetadataEditor::PostUndo

Source/Editor/Persona/Private/SAnimCurveMetadataEditor.h, строка 216 · function

```
void SAnimCurveMetadataEditor::PostUndo(bool bSuccess)
```

Передаёт управление PostUndoRedo без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 216–216

```
216 Вызывает PostUndoRedo()
```

<a id="sym-1071111"></a>

## SAnimCurveMetadataEditor::PostRedo

Source/Editor/Persona/Private/SAnimCurveMetadataEditor.h, строка 217 · function

```
void SAnimCurveMetadataEditor::PostRedo(bool bSuccess)
```

Передаёт управление PostUndoRedo без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 217–217

```
217 Вызывает PostUndoRedo()
```

<a id="sym-1071112"></a>

## SAnimCurveMetadataEditor::PostUndoRedo

Source/Editor/Persona/Private/SAnimCurveMetadataEditor.h, строка 222 · prototype

```
void SAnimCurveMetadataEditor::PostUndoRedo()
```

[Разбор связанной реализации](symbols-1072.md#sym-1071072)

Комментарий исходника

```
Refreshes the morph target list after an undo
```

<a id="sym-1071113"></a>

## SAnimCurveMetadataEditor::RefreshCurveList

Source/Editor/Persona/Private/SAnimCurveMetadataEditor.h, строка 224 · prototype

```
void SAnimCurveMetadataEditor::RefreshCurveList(bool bInFullRefresh)
```

[Разбор связанной реализации](symbols-1072.md#sym-1071074)

<a id="sym-1071114"></a>

## SAnimCurveMetadataEditor::OnNameCommitted

Source/Editor/Persona/Private/SAnimCurveMetadataEditor.h, строка 227 · prototype

```
void SAnimCurveMetadataEditor::OnNameCommitted(const FText & NewName,ETextCommit::Type CommitType,TSharedPtr<FAnimCurveMetadataEditorItem> Item)
```

[Разбор связанной реализации](symbols-1072.md#sym-1071075)

Комментарий исходника

```
When a name is committed after being edited in the list
```

<a id="sym-1071115"></a>

## SAnimCurveMetadataEditor::BindCommands

Source/Editor/Persona/Private/SAnimCurveMetadataEditor.h, строка 231 · prototype

```
void SAnimCurveMetadataEditor::BindCommands()
```

[Разбор связанной реализации](symbols-1072.md#sym-1071053)

<a id="sym-1071116"></a>

## SAnimCurveMetadataEditor::OnGetContextMenuContent

Source/Editor/Persona/Private/SAnimCurveMetadataEditor.h, строка 234 · prototype

```
TSharedPtr<SWidget> SAnimCurveMetadataEditor::OnGetContextMenuContent() const
```

[Разбор связанной реализации](symbols-1072.md#sym-1071059)

Комментарий исходника

```
Handler for context menus
```

<a id="sym-1071117"></a>

## SAnimCurveMetadataEditor::OnSelectionChanged

Source/Editor/Persona/Private/SAnimCurveMetadataEditor.h, строка 235 · prototype

```
void SAnimCurveMetadataEditor::OnSelectionChanged(TSharedPtr<FAnimCurveMetadataEditorItem> InItem,ESelectInfo::Type SelectInfo)
```

[Разбор связанной реализации](symbols-1072.md#sym-1071082)

<a id="sym-1071118"></a>

## SAnimCurveMetadataEditor::CreateAnimCurveList

Source/Editor/Persona/Private/SAnimCurveMetadataEditor.h, строка 243 · prototype

```
void SAnimCurveMetadataEditor::CreateAnimCurveList(const FString & SearchText=FString (),bool bInFullRefresh=false)
```

[Разбор связанной реализации](symbols-1072.md#sym-1071068)

Комментарий исходника

```
Clears and rebuilds the table, according to an optional search string

@param SearchText - Optional search string
```

<a id="sym-1071119"></a>

## SAnimCurveMetadataEditor::OnDeleteNameClicked

Source/Editor/Persona/Private/SAnimCurveMetadataEditor.h, строка 245 · prototype

```
void SAnimCurveMetadataEditor::OnDeleteNameClicked()
```

[Разбор связанной реализации](symbols-1072.md#sym-1071076)

<a id="sym-1071120"></a>

## SAnimCurveMetadataEditor::CanDelete

Source/Editor/Persona/Private/SAnimCurveMetadataEditor.h, строка 246 · prototype

```
bool SAnimCurveMetadataEditor::CanDelete()
```

[Разбор связанной реализации](symbols-1072.md#sym-1071077)

<a id="sym-1071121"></a>

## SAnimCurveMetadataEditor::OnRenameClicked

Source/Editor/Persona/Private/SAnimCurveMetadataEditor.h, строка 248 · prototype

```
void SAnimCurveMetadataEditor::OnRenameClicked()
```

[Разбор связанной реализации](symbols-1072.md#sym-1071060)

<a id="sym-1071122"></a>

## SAnimCurveMetadataEditor::CanRename

Source/Editor/Persona/Private/SAnimCurveMetadataEditor.h, строка 249 · prototype

```
bool SAnimCurveMetadataEditor::CanRename()
```

[Разбор связанной реализации](symbols-1072.md#sym-1071061)

<a id="sym-1071123"></a>

## SAnimCurveMetadataEditor::OnCopyClicked

Source/Editor/Persona/Private/SAnimCurveMetadataEditor.h, строка 251 · prototype

```
void SAnimCurveMetadataEditor::OnCopyClicked()
```

[Разбор связанной реализации](symbols-1072.md#sym-1071078)

<a id="sym-1071124"></a>

## SAnimCurveMetadataEditor::CanCopy

Source/Editor/Persona/Private/SAnimCurveMetadataEditor.h, строка 252 · prototype

```
bool SAnimCurveMetadataEditor::CanCopy() const
```

[Разбор связанной реализации](symbols-1072.md#sym-1071079)

<a id="sym-1071125"></a>

## SAnimCurveMetadataEditor::OnPasteClicked

Source/Editor/Persona/Private/SAnimCurveMetadataEditor.h, строка 254 · prototype

```
void SAnimCurveMetadataEditor::OnPasteClicked()
```

[Разбор связанной реализации](symbols-1072.md#sym-1071080)

<a id="sym-1071126"></a>

## SAnimCurveMetadataEditor::CanPaste

Source/Editor/Persona/Private/SAnimCurveMetadataEditor.h, строка 255 · prototype

```
bool SAnimCurveMetadataEditor::CanPaste() const
```

[Разбор связанной реализации](symbols-1072.md#sym-1071081)

<a id="sym-1071127"></a>

## SAnimCurveMetadataEditor::OnAddClicked

Source/Editor/Persona/Private/SAnimCurveMetadataEditor.h, строка 257 · prototype

```
void SAnimCurveMetadataEditor::OnAddClicked()
```

[Разбор связанной реализации](symbols-1072.md#sym-1071062)

<a id="sym-1071128"></a>

## SAnimCurveMetadataEditor::OnFindCurveUsesClicked

Source/Editor/Persona/Private/SAnimCurveMetadataEditor.h, строка 259 · prototype

```
void SAnimCurveMetadataEditor::OnFindCurveUsesClicked()
```

[Разбор связанной реализации](symbols-1072.md#sym-1071063)

<a id="sym-1071129"></a>

## SAnimCurveMetadataEditor::CanFindCurveUses

Source/Editor/Persona/Private/SAnimCurveMetadataEditor.h, строка 260 · prototype

```
bool SAnimCurveMetadataEditor::CanFindCurveUses()
```

[Разбор связанной реализации](symbols-1072.md#sym-1071064)

<a id="sym-1071130"></a>

## SAnimCurveMetadataEditor::CreateNewNameEntry

Source/Editor/Persona/Private/SAnimCurveMetadataEditor.h, строка 263 · prototype

```
void SAnimCurveMetadataEditor::CreateNewNameEntry(const FText & CommittedText,ETextCommit::Type CommitType)
```

[Разбор связанной реализации](symbols-1072.md#sym-1071066)

Комментарий исходника

```
Adds a new curve metadata name entry to the skeleton
```

<a id="sym-1071131"></a>

## SAnimCurveMetadataEditor::HandleCurveMetaDataChange

Source/Editor/Persona/Private/SAnimCurveMetadataEditor.h, строка 266 · prototype

```
void SAnimCurveMetadataEditor::HandleCurveMetaDataChange()
```

[Разбор связанной реализации](symbols-1072.md#sym-1071084)

Комментарий исходника

```
Handle curve meta data removal
```

<a id="sym-1071132"></a>

## SAnimCurveMetadataEditor::GetAnimCurveMetaData

Source/Editor/Persona/Private/SAnimCurveMetadataEditor.h, строка 269 · prototype

```
UAnimCurveMetaData * SAnimCurveMetadataEditor::GetAnimCurveMetaData() const
```

[Разбор связанной реализации](symbols-1072.md#sym-1071085)

Комментарий исходника

```
Get the metadata to edit
```

<a id="sym-1071133"></a>

## SAnimCurveMetadataEditor::GetSkeleton

Source/Editor/Persona/Private/SAnimCurveMetadataEditor.h, строка 272 · prototype

```
USkeleton * SAnimCurveMetadataEditor::GetSkeleton() const
```

[Разбор связанной реализации](symbols-1072.md#sym-1071086)

Комментарий исходника

```
Get the skeleton associated with any bone references
```

<a id="sym-1071134"></a>

## SAnimCurveMetadataEditor::GetAnimInstance

Source/Editor/Persona/Private/SAnimCurveMetadataEditor.h, строка 275 · prototype

```
UAnimInstance * SAnimCurveMetadataEditor::GetAnimInstance() const
```

[Разбор связанной реализации](symbols-1072.md#sym-1071067)

Комментарий исходника

```
Get the anim instance we are viewing
```

<a id="sym-1071135"></a>

## SAnimCurveMetadataEditor::FindReplaceCurves

Source/Editor/Persona/Private/SAnimCurveMetadataEditor.h, строка 278 · prototype

```
void SAnimCurveMetadataEditor::FindReplaceCurves()
```

[Разбор связанной реализации](symbols-1072.md#sym-1071065)

Комментарий исходника

```
Open the find/replace tab to process curves. Automatically supplies the name of the selected curve, if any
```

<a id="sym-1071136"></a>

## SAnimCurveMetadataEditor::ApplyCurveBoneLinks

Source/Editor/Persona/Private/SAnimCurveMetadataEditor.h, строка 321 · prototype

```
void SAnimCurveMetadataEditor::ApplyCurveBoneLinks(class UEditorAnimCurveBoneLinks * EditorObj)
```

[Разбор связанной реализации](symbols-1072.md#sym-1071083)

Комментарий исходника

```
apply curve bone links from editor mirror object to skeleton
```

<a id="sym-1071137"></a>

## SAnimCurvePicker::~SAnimCurvePicker

Source/Editor/Persona/Private/SAnimCurvePicker.cpp, строка 23 · function

```
SAnimCurvePicker::~SAnimCurvePicker()
```

AST · строки 23–25

```
24 Пустое тело функции.
```

<a id="sym-1071138"></a>

## SAnimCurvePicker::Construct

Source/Editor/Persona/Private/SAnimCurvePicker.cpp, строка 27 · function

```
void SAnimCurvePicker::Construct(const FArguments & InArgs,const USkeleton * InSkeleton)
```

AST · строки 27–159

```
29 Записывает в OnCurvesPicked значение InArgs._OnCurvesPicked
30 Записывает в IsCurveNameMarkedForExclusion значение InArgs._IsCurveNameMarkedForExclusion
31 Записывает в Skeleton значение InSkeleton
32 Записывает в bShowOtherSkeletonCurves значение false
34 Вызывает SAssignNew(SearchBox, SSearchBox) .HintText(LOCTEXT("SearchBoxHint", "Search")) .OnTextChanged(this, &SAnimCurvePicker::HandleFilterTextChanged)
38 Вызывает SAssignNew(NameListView, SListView<TSharedPtr<FName>>) .SelectionMode(InArgs._bEnableMultiselect ? ESelectionMode::Multi : ESelectionMode::Single) .OnSelectionChanged_Lambda([this, InArgs](TSharedPtr<FName> InNameItem, ESelectInfo::Type SelectInfo) { if (InNameItem && !InArgs._bEnableMultiselect) { OnCurvesPicked.ExecuteIfBound(TArray<FName>{ *InNameItem }); } }) .ListItemsSource(&CurveNames) .OnGenerateRow(this, &SAnimCurvePicker::HandleGenerateRow)
50 Объявляет — const float HorizontalPadding = 8.0f;
51 Объявляет — const float VerticalPadding = 2.0f;
52 Объявляет — const float WeightOverride = 300.0f;
54 Объявляет — TSharedPtr<SVerticalBox> VerticalBox;
56 Операция — ChildSlot [ SNew(SMenuOwner) [ SNew(SListViewSelectorDropdownMenu<TSharedPtr<FName>>, SearchBox, NameListView) [ SAssignNew(VerticalBox, SVerticalBox) +SVerticalBox::Slot() .AutoHeight() .Padding(HorizontalPadding, VerticalPadding) [ SearchBox.ToSharedRef() ] +SVerticalBox::Slot() .FillHeight(1.0f) .Padding(HorizontalPadding, VerticalPadding) [ SNew(SBox) .WidthOverride(WeightOverride) .HeightOverride(WeightOverride) [ SNew(SOverlay) +SOverlay::Slot() [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("Graph.StateNode.Body")) .BorderBackgroundColor(FAppStyle::Get().GetSlateColor("Colors.Input")) ] +SOverlay::Slot() [ SNew(SScrollBox) .Orientation(EOrientation::Orient_Vertical) +SScrollBox::Slot() .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) [ NameListView.ToSharedRef() ] ] ] ] ] ] ]
101 Если (Skeleton.IsValid())
103   Операция — VerticalBox->AddSlot() .AutoHeight() .Padding(HorizontalPadding, VerticalPadding) [ SNew(SCheckBox) .ToolTipText(LOCTEXT("ShowOtherSkeletonsTooltip", "Whether to show all curves or just the curves from the current skeleton")) .IsChecked_Lambda([this]() { return bShowOtherSkeletonCurves ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; }) .OnCheckStateChanged_Lambda([this](ECheckBoxState InState) { bShowOtherSkeletonCurves = (InState == ECheckBoxState::Checked); RefreshListItems(); }) .Content() [ SNew(STextBlock) .Text(LOCTEXT("ShowOtherSkeletons", "Show curves from other skeletons")) ] ]
126 Если (InArgs._bEnableMultiselect)
128   Операция — VerticalBox->AddSlot() .AutoHeight() .Padding(HorizontalPadding, VerticalPadding) [ SNew(SButton) .ButtonStyle(FAppStyle::Get(), "PrimaryButton") .Text(LOCTEXT("ConfirmButton", "Confirm")) .IsEnabled_Lambda([this]() { return NameListView->GetNumItemsSelected() > 0; }) .OnClicked_Lambda([this]() { TArray<TSharedPtr<FName>> SelectionPtrs; NameListView->GetSelectedItems(SelectionPtrs); check(SelectionPtrs.Num() > 0); TArray<FName> Selection; for (TSharedPtr<FName> Selected : SelectionPtrs) { Selection.Add(*Selected); } OnCurvesPicked.ExecuteIfBound(Selection); return FReply::Handled(); }) ]
158 Вызывает RefreshListItems()
```

<a id="sym-1071139"></a>

## SAnimCurvePicker::Construct::__anon690e8c780102

Source/Editor/Persona/Private/SAnimCurvePicker.cpp, строка 41 · function

```
SAnimCurvePicker::Construct::__anon690e8c780102(TSharedPtr<FName> InNameItem, ESelectInfo::Type SelectInfo)
```

Лямбда AST · строки 41–46

```
40 Захват лямбды — [this, InArgs]
42 Если (InNameItem && !InArgs._bEnableMultiselect)
44   Вызывает OnCurvesPicked.ExecuteIfBound(TArray<FName>{ *InNameItem })
```

<a id="sym-1071140"></a>

## SAnimCurvePicker::Construct::__anon690e8c780202

Source/Editor/Persona/Private/SAnimCurvePicker.cpp, строка 110 · function

```
SAnimCurvePicker::Construct::__anon690e8c780202()
```

Лямбда AST · строки 110–112

```
109 Захват лямбды — [this]
111 Возвращает bShowOtherSkeletonCurves ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-1071141"></a>

## SAnimCurvePicker::Construct::__anon690e8c780302

Source/Editor/Persona/Private/SAnimCurvePicker.cpp, строка 114 · function

```
SAnimCurvePicker::Construct::__anon690e8c780302(ECheckBoxState InState)
```

Лямбда AST · строки 114–117

```
113 Захват лямбды — [this]
115 Записывает в bShowOtherSkeletonCurves значение (InState == ECheckBoxState::Checked)
116 Вызывает RefreshListItems()
```

<a id="sym-1071142"></a>

## SAnimCurvePicker::Construct::__anon690e8c780402

Source/Editor/Persona/Private/SAnimCurvePicker.cpp, строка 136 · function

```
SAnimCurvePicker::Construct::__anon690e8c780402()
```

Лямбда AST · строки 136–138

```
135 Захват лямбды — [this]
137 Возвращает NameListView->GetNumItemsSelected() > 0
```

<a id="sym-1071143"></a>

## SAnimCurvePicker::Construct::__anon690e8c780502

Source/Editor/Persona/Private/SAnimCurvePicker.cpp, строка 140 · function

```
SAnimCurvePicker::Construct::__anon690e8c780502()
```

Лямбда AST · строки 140–154

```
139 Захват лямбды — [this]
141 Объявляет — TArray<TSharedPtr<FName>> SelectionPtrs;
142 Вызывает NameListView->GetSelectedItems(SelectionPtrs)
143 Вызывает check(SelectionPtrs.Num() > 0)
145 Объявляет — TArray<FName> Selection;
146 Перебор — for (TSharedPtr<FName> Selected : SelectionPtrs)
148   Вызывает Selection.Add(*Selected)
151 Вызывает OnCurvesPicked.ExecuteIfBound(Selection)
153 Возвращает FReply::Handled()
```

<a id="sym-1071144"></a>

## SAnimCurvePicker::HandleGenerateRow

Source/Editor/Persona/Private/SAnimCurvePicker.cpp, строка 161 · function

```
TSharedRef<ITableRow> SAnimCurvePicker::HandleGenerateRow(TSharedPtr<FName> InItem,const TSharedRef<STableViewBase> & InOwnerTable)
```

AST · строки 161–175

```
163 Возвращает SNew(STableRow<TSharedPtr<FName>>, InOwnerTable) .Padding(FMargin(8.0f, 0.0f)) [ SNew(SBox) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(FText::FromName(*InItem)) .HighlightText_Lambda([this]() { return FText::FromString(FilterText); }) ] ]
```

<a id="sym-1071145"></a>

## SAnimCurvePicker::HandleGenerateRow::__anon690e8c780602

Source/Editor/Persona/Private/SAnimCurvePicker.cpp, строка 172 · function

```
SAnimCurvePicker::HandleGenerateRow::__anon690e8c780602()
```

Лямбда AST · строки 172–172

```
172 Захват лямбды — [this]
172 Возвращает FText::FromString(FilterText)
```

<a id="sym-1071146"></a>

## SAnimCurvePicker::RefreshListItems

Source/Editor/Persona/Private/SAnimCurvePicker.cpp, строка 177 · function

```
void SAnimCurvePicker::RefreshListItems()
```

AST · строки 177–253

```
179 Объявляет — const USkeleton* CurrentSkeleton = Skeleton.Get();
180 Объявляет — FString CurrentSkeletonName;
181 Если (CurrentSkeleton)
183   Записывает в CurrentSkeletonName значение FAssetData(CurrentSkeleton).GetExportTextName()
186 Вызывает CurveNames.Reset()
187 Вызывает UniqueCurveNames.Reset()
191 Если (CurrentSkeleton)
193   Вызывает CurrentSkeleton->ForEachCurveMetaData([this](FName InCurveName, const FCurveMetaData& InMetaData) { UniqueCurveNames.Add(InCurveName); })
200 Объявляет — const FAssetRegistryModule& AssetRegistryModule = FModuleManager::LoadModuleChecked<FAssetRegistryModule>("AssetRegistry");
202 Объявляет — FARFilter Filter;
203 Записывает в Filter.bRecursiveClasses значение true
204 Вызывает Filter.ClassPaths.Append({ UAnimationAsset::StaticClass()->GetClassPathName(), USkeletalMesh::StaticClass()->GetClassPathName(), USkeleton::StaticClass()->GetClassPathName() } )
206 Объявляет — TArray<FAssetData> FoundAssetData;
207 Вызывает AssetRegistryModule.Get().GetAssets(Filter, FoundAssetData)
210 Перебор — for (FAssetData& AssetData : FoundAssetData)
212   Если (!bShowOtherSkeletonCurves && AssetData.GetClass() != USkeleton::StaticClass())
214     Если (!CurrentSkeletonName.IsEmpty())
217       Объявляет — const FString SkeletonName = AssetData.GetTagValueRef<FString>(USkeleton::StaticClass()->GetFName());
218       Если (SkeletonName != CurrentSkeletonName)
220         Переходит к следующей итерации — continue;
225   Объявляет — const FString TagValue = AssetData.GetTagValueRef<FString>(USkeleton::CurveNameTag);
226   Если (!TagValue.IsEmpty())
228     Объявляет — TArray<FString> AssetCurveNames;
229     Если (TagValue.ParseIntoArray(AssetCurveNames, *USkeleton::CurveTagDelimiter, true) > 0)
231       Перебор — for (const FString& CurveNameString : AssetCurveNames)
233         Объявляет — FName CurveName = FName(*CurveNameString);
235         Если (CurveName == NAME_None)
237           Переходит к следующей итерации — continue;
240         Если (IsCurveNameMarkedForExclusion.IsBound() && IsCurveNameMarkedForExclusion.Execute(CurveName))
242           Переходит к следующей итерации — continue;
245         Вызывает UniqueCurveNames.Add(CurveName)
252 Вызывает FilterAvailableCurves()
```

<a id="sym-1071147"></a>

## SAnimCurvePicker::RefreshListItems::__anon690e8c780702

Source/Editor/Persona/Private/SAnimCurvePicker.cpp, строка 194 · function

```
SAnimCurvePicker::RefreshListItems::__anon690e8c780702(FName InCurveName, const FCurveMetaData& InMetaData)
```

Лямбда AST · строки 194–196

```
193 Захват лямбды — [this]
195 Вызывает UniqueCurveNames.Add(InCurveName)
```

<a id="sym-1071148"></a>

## SAnimCurvePicker::FilterAvailableCurves

Source/Editor/Persona/Private/SAnimCurvePicker.cpp, строка 255 · function

```
void SAnimCurvePicker::FilterAvailableCurves()
```

AST с фрагментами · строки 255–282

```
257 Вызывает CurveNames.Reset()
260 Перебор — for (const FName& UniqueCurveName : UniqueCurveNames)
262   Если (FilterText.IsEmpty() || UniqueCurveName.ToString().Contains(FilterText))
264     Вызывает CurveNames.Add(MakeShared<FName>(UniqueCurveName))
270 Операция — struct FNameSortItemSortOp { FORCEINLINE bool operator()( const TSharedPtr<FName>& A, const TSharedPtr<FName>& B ) const { return (A->ToString().Compare(B->ToString()) < 0); } }
277 Вызывает CurveNames.Sort(FNameSortItemSortOp())
281 Вызывает NameListView->RequestListRefresh()
```

<a id="sym-1071149"></a>

## SAnimCurvePicker::FilterAvailableCurves::FNameSortItemSortOp::operator ()

Source/Editor/Persona/Private/SAnimCurvePicker.cpp, строка 272 · function

```
bool SAnimCurvePicker::FilterAvailableCurves::FNameSortItemSortOp::operator ()(const TSharedPtr<FName> & A,const TSharedPtr<FName> & B) const
```

AST · строки 272–275

```
274 Возвращает (A->ToString().Compare(B->ToString()) < 0)
```

<a id="sym-1071150"></a>

## SAnimCurvePicker::HandleFilterTextChanged

Source/Editor/Persona/Private/SAnimCurvePicker.cpp, строка 284 · function

```
void SAnimCurvePicker::HandleFilterTextChanged(const FText & InFilterText)
```

AST · строки 284–289

```
286 Записывает в FilterText значение InFilterText.ToString()
288 Вызывает FilterAvailableCurves()
```

<a id="sym-1071151"></a>

## SAnimCurvePicker::SLATE_BEGIN_ARGS

Source/Editor/Persona/Private/SAnimCurvePicker.h, строка 22 · function

```
SAnimCurvePicker::SLATE_BEGIN_ARGS(SAnimCurvePicker)
```

AST · строки 22–24

```
23 Инициализирует — : _bEnableMultiselect(false)
24 Пустое тело функции.
```

<a id="sym-1071152"></a>

## SAnimCurvePicker::ConvertOnCurvePickedFn

Source/Editor/Persona/Private/SAnimCurvePicker.h, строка 26 · function

```
FOnCurvesPicked SAnimCurvePicker::ConvertOnCurvePickedFn(const FOnCurvePicked & LegacyDelegate)
```

AST с фрагментами · строки 26–33

```
28 Возвращает FOnCurvesPicked::CreateLambda([LegacyDelegate](const TConstArrayView<FName> PickedCurves) { check(PickedCurves.Num() == 1) LegacyDelegate.ExecuteIfBound(PickedCurves[0]); })
```

<a id="sym-1071153"></a>

## SAnimCurvePicker::ConvertOnCurvePickedFn::__anonf7a2379d0102

Source/Editor/Persona/Private/SAnimCurvePicker.h, строка 29 · function

```
SAnimCurvePicker::ConvertOnCurvePickedFn::__anonf7a2379d0102(const TConstArrayView<FName> PickedCurves)
```

Лямбда AST с фрагментами · строки 29–32

```
28 Захват лямбды — [LegacyDelegate]
30 Вызывает check(PickedCurves.Num() == 1)
31 Вызывает LegacyDelegate.ExecuteIfBound(PickedCurves[0])
```

<a id="sym-1071154"></a>

## SAnimCurvePicker::SLATE_EVENT

Source/Editor/Persona/Private/SAnimCurvePicker.h, строка 37 · prototype

```
5.6,"Use FOnCurvesPicked instead",FOnCurvePicked,OnCurvePicked,OnCurvesPicked,ConvertOnCurvePickedFn SAnimCurvePicker::SLATE_EVENT(FOnCurvesPicked,OnCurvesPicked)
```

[Одноимённые определения макроса](macros.md#macro-1810)

<a id="sym-1071155"></a>

## SAnimCurvePicker::RefreshListItems

Source/Editor/Persona/Private/SAnimCurvePicker.h, строка 54 · prototype

```
void SAnimCurvePicker::RefreshListItems()
```

[Разбор связанной реализации](symbols-1072.md#sym-1071146)

Комментарий исходника

```
Refresh the list of available curves
```

<a id="sym-1071156"></a>

## SAnimCurvePicker::FilterAvailableCurves

Source/Editor/Persona/Private/SAnimCurvePicker.h, строка 57 · prototype

```
void SAnimCurvePicker::FilterAvailableCurves()
```

[Разбор связанной реализации](symbols-1072.md#sym-1071148)

Комментарий исходника

```
Filter available curves
```

<a id="sym-1071157"></a>

## SAnimCurvePicker::HandleGenerateRow

Source/Editor/Persona/Private/SAnimCurvePicker.h, строка 60 · prototype

```
TSharedRef<ITableRow> SAnimCurvePicker::HandleGenerateRow(TSharedPtr<FName> InItem,const TSharedRef<STableViewBase> & InOwnerTable)
```

[Разбор связанной реализации](symbols-1072.md#sym-1071144)

Комментарий исходника

```
UI handlers
```

<a id="sym-1071158"></a>

## SAnimCurvePicker::HandleFilterTextChanged

Source/Editor/Persona/Private/SAnimCurvePicker.h, строка 61 · prototype

```
void SAnimCurvePicker::HandleFilterTextChanged(const FText & InFilterText)
```

[Разбор связанной реализации](symbols-1072.md#sym-1071150)

<a id="sym-1071159"></a>

## ENUM_CLASS_FLAGS

Source/Editor/Persona/Private/SAnimCurveViewer.cpp, строка 63 · prototype

```
ENUM_CLASS_FLAGS(EAnimCurveViewerFilterFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1071160"></a>

## FAnimCurveViewerFilter::FAnimCurveViewerFilter

Source/Editor/Persona/Private/SAnimCurveViewer.cpp, строка 68 · function

```
FAnimCurveViewerFilter::FAnimCurveViewerFilter(EAnimCurveViewerFilterFlags InFlags,const FString & InName,const FText & InDisplayName,const FText & InToolTipText,FLinearColor InColor,TSharedPtr<FFilterCategory> InCategory)
```

AST · строки 68–74

```
69 Инициализирует — : FGenericFilter<EAnimCurveViewerFilterFlags>(InCategory, InName, InDisplayName, FGenericFilter<EAnimCurveViewerFilterFlags>::FOnItemFiltered()) , Flags(InFlags)
72 Записывает в ToolTip значение InToolTipText
73 Записывает в Color значение InColor
```

<a id="sym-1071161"></a>

## FAnimCurveViewerFilter::IsActive

Source/Editor/Persona/Private/SAnimCurveViewer.cpp, строка 76 · function

```
bool FAnimCurveViewerFilter::IsActive() const
```

AST · строки 76–79

```
78 Возвращает bIsActive
```

<a id="sym-1071162"></a>

## FAnimCurveViewerFilter::GetFlags

Source/Editor/Persona/Private/SAnimCurveViewer.cpp, строка 81 · function

```
EAnimCurveViewerFilterFlags FAnimCurveViewerFilter::GetFlags() const
```

AST · строки 81–84

```
83 Возвращает Flags
```

<a id="sym-1071163"></a>

## FAnimCurveViewerFilter::ActiveStateChanged

Source/Editor/Persona/Private/SAnimCurveViewer.cpp, строка 88 · function

```
void FAnimCurveViewerFilter::ActiveStateChanged(bool bActive)
```

Выполняет присваивание bIsActive из bActive. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 88–91

```
90 Записывает в bIsActive значение bActive
```

<a id="sym-1071164"></a>

## FAnimCurveViewerFilter::PassesFilter

Source/Editor/Persona/Private/SAnimCurveViewer.cpp, строка 93 · function

```
bool FAnimCurveViewerFilter::PassesFilter(EAnimCurveViewerFilterFlags InItem) const
```

Возвращает результат EnumHasAnyFlags с аргументами InItem, Flags. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 93–96

```
95 Возвращает EnumHasAnyFlags(InItem, Flags)
```

<a id="sym-1071165"></a>

## FDisplayedAnimCurveInfo::GetActiveFlag

Source/Editor/Persona/Private/SAnimCurveViewer.cpp, строка 103 · function

```
bool FDisplayedAnimCurveInfo::GetActiveFlag(const TSharedPtr<SAnimCurveViewer> & InAnimCurveViewer,bool bInMorphTarget) const
```

AST · строки 103–160

```
105 Объявляет — const UAnimInstance* AnimInstance = InAnimCurveViewer->GetAnimInstance();
106 Если (AnimInstance)
108   Объявляет — auto FindMorphOrMatCurveOnAnimInstance = [AnimInstance](const FName& CurveName, bool bIsMorphTarget) { const TMap<FName, float>& CurveList = AnimInstance->GetAnimationCurveList(bIsMorphTarget ? EAnimCurveType::MorphTargetCurve : EAnimCurveType::MaterialCurve); return CurveList.Find(CurveName) != nullptr; };
114   Если (InAnimCurveViewer->PoseWatchPicker.IsValid())
116     Если (UPoseWatchPoseElement* PoseWatchPoseElement = InAnimCurveViewer->PoseWatchPicker->GetCurrentPoseWatch())
118       Если (UAnimBlueprintGeneratedClass* AnimClass = Cast<UAnimBlueprintGeneratedClass>(AnimInstance->GetClass()))
121         Если (const UAnimBlueprintGeneratedClass* RootClass = Cast<UAnimBlueprintGeneratedClass>(AnimClass->GetRootClass()))
123           Объявляет — const FAnimBlueprintDebugData& DebugData = RootClass->AnimBlueprintDebugData;
124           Перебор — for (const FAnimNodePoseWatch& AnimNodePoseWatch : DebugData.AnimNodePoseWatch)
126             Если (AnimNodePoseWatch.PoseWatchPoseElement == PoseWatchPoseElement)
128               Объявляет — UE::Anim::ECurveElementFlags Flags = AnimNodePoseWatch.GetCurves().GetFlags(CurveName);
129               Возвращает EnumHasAnyFlags(Flags, bInMorphTarget ? UE::Anim::ECurveElementFlags::MorphTarget : UE::Anim::ECurveElementFlags::Material)
135     Иначе
138       Возвращает FindMorphOrMatCurveOnAnimInstance(CurveName, bInMorphTarget)
141   Иначе
144     Если (FindMorphOrMatCurveOnAnimInstance(CurveName, bInMorphTarget))
146       Возвращает true
149     Если (TSharedPtr<IEditableSkeleton> EditableSkeleton = InAnimCurveViewer->EditableSkeletonPtr.Pin())
151       Если (const FCurveMetaData* CurveMetaData = EditableSkeleton->GetSkeleton().GetCurveMetaData(CurveName))
153         Возвращает bInMorphTarget ? CurveMetaData->Type.bMorphtarget : CurveMetaData->Type.bMaterial
159 Возвращает false
```

<a id="sym-1071166"></a>

## FDisplayedAnimCurveInfo::GetActiveFlag::__anonf58c760c0102

Source/Editor/Persona/Private/SAnimCurveViewer.cpp, строка 108 · function

```
FDisplayedAnimCurveInfo::GetActiveFlag::__anonf58c760c0102(const FName& CurveName, bool bIsMorphTarget)
```

Лямбда AST · строки 108–111

```
108 Захват лямбды — [AnimInstance]
109 Объявляет — const TMap<FName, float>& CurveList = AnimInstance->GetAnimationCurveList(bIsMorphTarget ? EAnimCurveType::MorphTargetCurve : EAnimCurveType::MaterialCurve);
110 Возвращает CurveList.Find(CurveName) != nullptr
```

<a id="sym-1071167"></a>

## SAnimCurveListRow::Construct

Source/Editor/Persona/Private/SAnimCurveViewer.cpp, строка 162 · function

```
void SAnimCurveListRow::Construct(const FArguments & InArgs,const TSharedRef<STableViewBase> & InOwnerTableView,const TSharedRef<IPersonaPreviewScene> & InPreviewScene)
```

AST · строки 162–171

```
164 Записывает в Item значение InArgs._Item
165 Записывает в AnimCurveViewerPtr значение InArgs._AnimCurveViewerPtr
166 Записывает в PreviewScenePtr значение InPreviewScene
168 Вызывает check( Item.IsValid() )
170 Вызывает SMultiColumnTableRow< TSharedPtr<FDisplayedAnimCurveInfo> >::Construct( FSuperRowType::FArguments(), InOwnerTableView )
```

<a id="sym-1071168"></a>

## SAnimCurveListRow::GenerateWidgetForColumn

Source/Editor/Persona/Private/SAnimCurveViewer.cpp, строка 173 · function

```
TSharedRef<SWidget> SAnimCurveListRow::GenerateWidgetForColumn(const FName & ColumnName)
```

AST · строки 173–254

```
175 Если ( ColumnName == CurveViewerColumns::AnimCurveNameLabel )
177   Объявляет — TSharedPtr<SAnimCurveViewer> AnimCurveViewer = AnimCurveViewerPtr.Pin();
178   Если (AnimCurveViewer.IsValid())
180     Возвращает SNew(SVerticalBox) .ToolTipText(this, &SAnimCurveListRow::GetItemName) + SVerticalBox::Slot() .FillHeight(1.0f) .Padding(4) .VAlign(VAlign_Center) [ SNew(STextBlock) .Font(this, &SAnimCurveListRow::GetItemFont) .Text(this, &SAnimCurveListRow::GetItemName) .HighlightText(this, &SAnimCurveListRow::GetFilterText) ]
196 Иначе
196   Если (ColumnName == CurveViewerColumns::AnimCurveTypeLabel)
198     Объявляет — TSharedPtr<SAnimCurveViewer> AnimCurveViewer = AnimCurveViewerPtr.Pin();
199     Если (AnimCurveViewer.IsValid())
201       Возвращает SNew(SVerticalBox) .ToolTipText(LOCTEXT("AnimCurveTypeTooltip", "The type of the curve (e.g. morph target, material).")) + SVerticalBox::Slot() .FillHeight(1.0f) .VAlign(VAlign_Center) [ GetCurveTypeWidget() ]
213   Иначе
213     Если ( ColumnName == CurveViewerColumns::AnimCurveWeightLabel )
216       Возвращает SNew( SVerticalBox ) .ToolTipText(LOCTEXT("AnimCurveWeightTooltip", "The current weight of the curve.")) + SVerticalBox::Slot() .FillHeight(1.0f) .Padding( 0.0f, 1.0f ) .VAlign( VAlign_Center ) [ SNew( SSpinBox<float> ) .Font(FAppStyle::Get().GetFontStyle("SmallFont")) .Value(this, &SAnimCurveListRow::GetWeight) .IsEnabled(this, &SAnimCurveListRow::CanBeEdited) .MinSliderValue(this, &SAnimCurveListRow::GetMinWeight) .MaxSliderValue(this, &SAnimCurveListRow::GetMaxWeight) .OnValueChanged( this, &SAnimCurveListRow::OnAnimCurveWeightChanged ) .OnValueCommitted( this, &SAnimCurveListRow::OnAnimCurveWeightValueCommitted ) ]
235     Иначе
235       Если ( ColumnName == CurveViewerColumns::AnimCurveEditLabel)
237         Возвращает SNew(SVerticalBox) .ToolTipText(LOCTEXT("OverrideTooltip", "Whether the value of this curve is being overriden, or populated from the debugged data.")) + SVerticalBox::Slot() .FillHeight(1.0f) .Padding(0.0f, 1.0f) .VAlign(VAlign_Center) .HAlign(HAlign_Center) [ SNew(SCheckBox) .OnCheckStateChanged(this, &SAnimCurveListRow::OnAnimCurveOverrideChecked) .IsChecked(this, &SAnimCurveListRow::IsAnimCurveOverrideChecked) ]
253 Возвращает SNullWidget::NullWidget
```

<a id="sym-1071169"></a>

## SAnimCurveListRow::GetCurveTypeWidget

Source/Editor/Persona/Private/SAnimCurveViewer.cpp, строка 256 · function

```
TSharedRef<SWidget> SAnimCurveListRow::GetCurveTypeWidget()
```

AST · строки 256–304

```
258 Возвращает SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() .Padding(0.f, 1.f, 1.f, 1.f) .VAlign(VAlign_Center) .HAlign(HAlign_Center) [ SNew(SImage) .ToolTipText(LOCTEXT("CurveTypeMorphTarget_Tooltip", "MorphTarget")) .Image_Lambda([this]() { bool bHasCurveType = GetActiveFlag(true); if(bHasCurveType) { return FAppStyle::GetBrush("AnimCurveViewer.MorphTargetOn"); } else { return FAppStyle::GetBrush("AnimCurveViewer.MorphTargetOff"); } }) ] +SHorizontalBox::Slot() .AutoWidth() .Padding(0.f, 1.f, 1.f, 1.f) .VAlign(VAlign_Center) .HAlign(HAlign_Center) [ SNew(SImage) .ToolTipText(LOCTEXT("CurveTypeMaterial_Tooltip", "Material")) .Image_Lambda([this]() { bool bHasCurveType = GetActiveFlag(false); if(bHasCurveType) { return FAppStyle::GetBrush("AnimCurveViewer.MaterialOn"); } else { return FAppStyle::GetBrush("AnimCurveViewer.MaterialOff"); } }) ]
```

<a id="sym-1071170"></a>

## SAnimCurveListRow::GetCurveTypeWidget::__anonf58c760c0202

Source/Editor/Persona/Private/SAnimCurveViewer.cpp, строка 269 · function

```
SAnimCurveListRow::GetCurveTypeWidget::__anonf58c760c0202()
```

Лямбда AST · строки 269–279

```
268 Захват лямбды — [this]
270 Объявляет — bool bHasCurveType = GetActiveFlag(true);
271 Если (bHasCurveType)
273   Возвращает FAppStyle::GetBrush("AnimCurveViewer.MorphTargetOn")
275 Иначе
277   Возвращает FAppStyle::GetBrush("AnimCurveViewer.MorphTargetOff")
```

<a id="sym-1071171"></a>

## SAnimCurveListRow::GetCurveTypeWidget::__anonf58c760c0302

Source/Editor/Persona/Private/SAnimCurveViewer.cpp, строка 291 · function

```
SAnimCurveListRow::GetCurveTypeWidget::__anonf58c760c0302()
```

Лямбда AST · строки 291–301

```
290 Захват лямбды — [this]
292 Объявляет — bool bHasCurveType = GetActiveFlag(false);
293 Если (bHasCurveType)
295   Возвращает FAppStyle::GetBrush("AnimCurveViewer.MaterialOn")
297 Иначе
299   Возвращает FAppStyle::GetBrush("AnimCurveViewer.MaterialOff")
```

<a id="sym-1071172"></a>

## SAnimCurveListRow::GetActiveFlag

Source/Editor/Persona/Private/SAnimCurveViewer.cpp, строка 306 · function

```
bool SAnimCurveListRow::GetActiveFlag(bool bMorphTarget) const
```

AST · строки 306–316

```
309 Объявляет — TSharedPtr<SAnimCurveViewer> AnimCurveViewer = AnimCurveViewerPtr.Pin();
310 Если (AnimCurveViewer.IsValid())
312   Возвращает Item->GetActiveFlag(AnimCurveViewer, bMorphTarget)
315 Возвращает false
```

<a id="sym-1071173"></a>

## SAnimCurveListRow::IsAnimCurveTypeBoxChangedChecked

Source/Editor/Persona/Private/SAnimCurveViewer.cpp, строка 318 · function

```
ECheckBoxState SAnimCurveListRow::IsAnimCurveTypeBoxChangedChecked(bool bMorphTarget) const
```

AST · строки 318–323

```
320 Объявляет — bool bHasCurveType = GetActiveFlag(bMorphTarget);
322 Возвращает (bHasCurveType) ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-1071174"></a>

## SAnimCurveListRow::OnAnimCurveOverrideChecked

Source/Editor/Persona/Private/SAnimCurveViewer.cpp, строка 325 · function

```
void SAnimCurveListRow::OnAnimCurveOverrideChecked(ECheckBoxState InState)
```

AST · строки 325–342

```
327 Записывает в Item->bOverrideData значение InState == ECheckBoxState::Checked
329 Объявляет — TSharedPtr<SAnimCurveViewer> AnimCurveViewer = AnimCurveViewerPtr.Pin();
330 Если (AnimCurveViewer.IsValid())
332   Если (Item->bOverrideData)
334     Вызывает AnimCurveViewer->AddAnimCurveOverride(Item->CurveName, Item->Weight)
336   Иначе
339     Вызывает AnimCurveViewer->RemoveAnimCurveOverride(Item->CurveName)
```

<a id="sym-1071175"></a>

## SAnimCurveListRow::IsAnimCurveOverrideChecked

Source/Editor/Persona/Private/SAnimCurveViewer.cpp, строка 344 · function

```
ECheckBoxState SAnimCurveListRow::IsAnimCurveOverrideChecked() const
```

AST · строки 344–347

```
346 Возвращает (Item->bOverrideData) ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-1071176"></a>

## SAnimCurveListRow::OnAnimCurveWeightChanged

Source/Editor/Persona/Private/SAnimCurveViewer.cpp, строка 349 · function

```
void SAnimCurveListRow::OnAnimCurveWeightChanged(float NewWeight)
```

AST · строки 349–386

```
351 Записывает в Item->Weight значение NewWeight
352 Записывает в Item->bOverrideData значение true
354 Объявляет — TSharedPtr<SAnimCurveViewer> AnimCurveViewer = AnimCurveViewerPtr.Pin();
355 Если (AnimCurveViewer.IsValid())
358   Объявляет — bool bItemIsSelected = AnimCurveViewer->AnimCurveListView->IsItemSelected(Item);
359   Если (!bItemIsSelected)
361     Вызывает AnimCurveViewer->AnimCurveListView->SetSelection(Item, ESelectInfo::Direct)
365   Вызывает AnimCurveViewer->AddAnimCurveOverride(Item->CurveName, Item->Weight)
368   Объявляет — TArray< TSharedPtr< FDisplayedAnimCurveInfo > > SelectedRows = AnimCurveViewer->AnimCurveListView->GetSelectedItems();
369   Цикл — for (auto ItemIt = SelectedRows.CreateIterator(); ItemIt; ++ItemIt)
371     Объявляет — TSharedPtr< FDisplayedAnimCurveInfo > RowItem = (*ItemIt);
373     Если (RowItem != Item)
375       Записывает в RowItem->Weight значение NewWeight
376       Записывает в RowItem->bOverrideData значение true
377       Вызывает AnimCurveViewer->AddAnimCurveOverride(RowItem->CurveName, RowItem->Weight)
381   Если (PreviewScenePtr.IsValid())
383     Вызывает PreviewScenePtr.Pin()->InvalidateViews()
```

<a id="sym-1071177"></a>

## SAnimCurveListRow::OnAnimCurveWeightValueCommitted

Source/Editor/Persona/Private/SAnimCurveViewer.cpp, строка 388 · function

```
void SAnimCurveListRow::OnAnimCurveWeightValueCommitted(float NewWeight,ETextCommit::Type CommitType)
```

AST · строки 388–394

```
390 Если (CommitType == ETextCommit::OnEnter || CommitType == ETextCommit::OnUserMovedFocus)
392   Вызывает OnAnimCurveWeightChanged(NewWeight)
```

<a id="sym-1071178"></a>

## SAnimCurveListRow::GetItemName

Source/Editor/Persona/Private/SAnimCurveViewer.cpp, строка 396 · function

```
FText SAnimCurveListRow::GetItemName() const
```

Возвращает результат FText::FromName с аргументами Item->CurveName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 396–399

```
398 Возвращает FText::FromName(Item->CurveName)
```

<a id="sym-1071179"></a>

## SAnimCurveListRow::GetFilterText

Source/Editor/Persona/Private/SAnimCurveViewer.cpp, строка 401 · function

```
FText SAnimCurveListRow::GetFilterText() const
```

AST · строки 401–412

```
403 Объявляет — TSharedPtr<SAnimCurveViewer> AnimCurveViewer = AnimCurveViewerPtr.Pin();
404 Если (AnimCurveViewer.IsValid())
406   Возвращает AnimCurveViewer->GetFilterText()
408 Иначе
410   Возвращает FText::GetEmpty()
```

<a id="sym-1071180"></a>

## SAnimCurveListRow::GetActiveWeight

Source/Editor/Persona/Private/SAnimCurveViewer.cpp, строка 415 · function

```
bool SAnimCurveListRow::GetActiveWeight(float & OutWeight) const
```

AST · строки 415–470

```
418 Объявляет — TSharedPtr<SAnimCurveViewer> AnimCurveViewer = AnimCurveViewerPtr.Pin();
419 Если (AnimCurveViewer.IsValid())
421   Объявляет — const UAnimInstance* AnimInstance = AnimCurveViewer->GetAnimInstance();
422   Если (AnimInstance)
425     Если (AnimCurveViewer->PoseWatchPicker.IsValid())
428       Если (UPoseWatchPoseElement* PoseWatchPoseElement = AnimCurveViewer->PoseWatchPicker->GetCurrentPoseWatch())
430         Если (UAnimBlueprintGeneratedClass* AnimClass = Cast<UAnimBlueprintGeneratedClass>(AnimInstance->GetClass()))
433           Если (const UAnimBlueprintGeneratedClass* RootClass = Cast<UAnimBlueprintGeneratedClass>(AnimClass->GetRootClass()))
435             Объявляет — const FAnimBlueprintDebugData& DebugData = RootClass->AnimBlueprintDebugData;
436             Перебор — for (const FAnimNodePoseWatch& AnimNodePoseWatch : DebugData.AnimNodePoseWatch)
438               Если (AnimNodePoseWatch.PoseWatchPoseElement == PoseWatchPoseElement)
440                 Объявляет — bool bHasElement = false;
441                 Объявляет — float CurrentValue = AnimNodePoseWatch.GetCurves().Get(Item->CurveName, bHasElement);
442                 Если (bHasElement)
444                   Записывает в OutWeight значение CurrentValue
445                   Возвращает true
447                 Выходит из ближайшего цикла или switch — break;
454         Возвращает false
459     Объявляет — const TMap<FName, float>& CurveList = AnimInstance->GetAnimationCurveList(EAnimCurveType::AttributeCurve);
460     Объявляет — const float* CurrentValue = CurveList.Find(Item->CurveName);
461     Если (CurrentValue)
463       Записывает в OutWeight значение *CurrentValue
464       Возвращает true
469 Возвращает false
```

<a id="sym-1071181"></a>

## SAnimCurveListRow::CanBeEdited

Source/Editor/Persona/Private/SAnimCurveViewer.cpp, строка 472 · function

```
bool SAnimCurveListRow::CanBeEdited() const
```

AST · строки 472–480

```
474 Если (const TSharedPtr<SAnimCurveViewer> AnimCurveViewer = AnimCurveViewerPtr.Pin())
476   Возвращает !AnimCurveViewer->bIsReadOnlyViewer
479 Возвращает false
```

<a id="sym-1071182"></a>

## SAnimCurveListRow::GetItemFont

Source/Editor/Persona/Private/SAnimCurveViewer.cpp, строка 482 · function

```
FSlateFontInfo SAnimCurveListRow::GetItemFont() const
```

AST · строки 482–489

```
485 Объявляет — float Weight = 0.f;
486 Объявляет — const bool bItemActive = GetActiveWeight(Weight);
488 Возвращает bItemActive ? FAppStyle::Get().GetFontStyle("AnimCurveViewer.ActiveCurveFont") : FAppStyle::Get().GetFontStyle("SmallFont")
```

<a id="sym-1071183"></a>

## SAnimCurveListRow::GetWeight

Source/Editor/Persona/Private/SAnimCurveViewer.cpp, строка 491 · function

```
float SAnimCurveListRow::GetWeight() const
```

AST · строки 491–508

```
493 Объявляет — float Weight = 0.0f;
494 Объявляет — bool bItemActive = false;
495 Если (!Item->bOverrideData)
497   Записывает в bItemActive значение GetActiveWeight(Weight)
498   Записывает в MinWeight значение FMath::Min(MinWeight, Weight)
499   Записывает в MaxWeight значение FMath::Max(MaxWeight, Weight)
502 Если (!bItemActive)
504   Записывает в Weight значение Item->Weight
507 Возвращает Weight
```

<a id="sym-1071184"></a>

## SAnimCurveListRow::GetMinWeight

Source/Editor/Persona/Private/SAnimCurveViewer.cpp, строка 510 · function

```
TOptional<float> SAnimCurveListRow::GetMinWeight() const
```

AST · строки 510–513

```
512 Возвращает MinWeight
```

<a id="sym-1071185"></a>

## SAnimCurveListRow::GetMaxWeight

Source/Editor/Persona/Private/SAnimCurveViewer.cpp, строка 515 · function

```
TOptional<float> SAnimCurveListRow::GetMaxWeight() const
```

AST · строки 515–518

```
517 Возвращает MaxWeight
```

<a id="sym-1071186"></a>

## SAnimCurveViewer::Construct

Source/Editor/Persona/Private/SAnimCurveViewer.cpp, строка 523 · function

```
void SAnimCurveViewer::Construct(const FArguments & InArgs,const TSharedRef<IPersonaPreviewScene> & InPreviewScene,FOnObjectsSelected InOnObjectsSelected)
```

AST · строки 523–705

```
525 Записывает в OnObjectsSelected значение InOnObjectsSelected
527 Записывает в PreviewScenePtr значение InPreviewScene
528 Записывает в EditableSkeletonPtr значение InArgs._EditableSkeleton
529 Записывает в bIsReadOnlyViewer значение InArgs._bIsReadOnly
531 Вызывает InPreviewScene->RegisterOnPreviewMeshChanged(FOnPreviewMeshChanged::CreateSP(this, &SAnimCurveViewer::OnPreviewMeshChanged))
532 Вызывает InPreviewScene->RegisterOnAnimChanged(FOnAnimChanged::CreateSP(this, &SAnimCurveViewer::OnPreviewAssetChanged))
535 Вызывает FCurveViewerCommands::Register()
536 Вызывает BindCommands()
538 Записывает в CurrentCurveFlag значение EAnimCurveViewerFilterFlags::Active
539 Объявляет — TArray<FName> HiddenColumns;
540 Если (bIsReadOnlyViewer)
542   Вызывает HiddenColumns.Add(CurveViewerColumns::AnimCurveEditLabel)
545 Объявляет — TSharedPtr<FFilterCategory> FilterCategory = MakeShared<FFilterCategory>(LOCTEXT("CurveFiltersLabel", "Curve Filters"), LOCTEXT("CurveFiltersToolTip", "Filter what kind fo curves can be displayed."));
547 Вызывает Filters.Add(MakeShared<FAnimCurveViewerFilter>( EAnimCurveViewerFilterFlags::Active, "Active", LOCTEXT("ShowActiveLabel", "Active"), LOCTEXT("ShowActiveTooltip", "Show only active curves"), FLinearColor::Yellow, FilterCategory ))
556 Вызывает Filters.Add(MakeShared<FAnimCurveViewerFilter>( EAnimCurveViewerFilterFlags::MorphTarget, "MorphTarget", LOCTEXT("MorphTargetLabel", "Morph Target"), LOCTEXT("MorphTargetTooltip", "Show morph target curves"), FLinearColor::Red, FilterCategory ))
565 Вызывает Filters.Add(MakeShared<FAnimCurveViewerFilter>( EAnimCurveViewerFilterFlags::Material, "Material", LOCTEXT("MaterialLabel", "Material"), LOCTEXT("MaterialTooltip", "Show material curves"), FLinearColor::Green, FilterCategory ))
574 Объявляет — TSharedRef<SBasicFilterBar<EAnimCurveViewerFilterFlags>> FilterBar = SNew(SBasicFilterBar<EAnimCurveViewerFilterFlags>) .CustomFilters(Filters) .bPinAllFrontendFilters(true) .UseSectionsForCategories(true) .OnFilterChanged_Lambda([this]() { CurrentCurveFlag = EAnimCurveViewerFilterFlags::ShowAll; for(const TSharedRef<FFilterBase<EAnimCurveViewerFilterFlags>>& Filter : Filters) { TSharedRef<FAnimCurveViewerFilter> AnimCurveFilter = StaticCastSharedRef<FAnimCurveViewerFilter>(Filter); if(AnimCurveFilter->IsActive()) { CurrentCurveFlag |= AnimCurveFilter->GetFlags(); } } RefreshCurveList(true); });
594 Вызывает Filters[0]->SetActive(true)
596 Операция — ChildSlot [ SNew( SVerticalBox ) +SVerticalBox::Slot() .Padding(2.0f,2.0f) .AutoHeight() .HAlign(HAlign_Left) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() [ SNew(SSimpleButton) .Text(LOCTEXT("RefreshButton", "Refresh")) .ToolTipText(LOCTEXT("RefreshButtonTooltip", "Refresh the displayed curves, clearing out any curves that are not currently active")) .Icon(FAppStyle::GetBrush("Icons.Refresh")) .OnClicked_Lambda([this]() { AllSeenAnimCurvesMap.Reset(); RefreshCurveList(true); return FReply::Handled(); }) ] +SHorizontalBox::Slot() .AutoWidth() [ SNew(SSimpleButton) .Text(LOCTEXT("FindReplaceCurvesButton", "Find/Replace Curves...")) .ToolTipText(LOCTEXT("FindReplaceCurvesButtonTooltip", "Find and replace curves across multiple assets")) .Icon(FAppStyle::GetBrush("Kismet.Tabs.FindResults")) .OnClicked_Lambda([this]() { FindReplaceCurves(); return FReply::Handled(); }) ] ] +SVerticalBox::Slot() .AutoHeight() .Padding(0.0f,2.0f) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() .Padding(2.0f,0.0f) [ SBasicFilterBar<EAnimCurveViewerFilterFlags>::MakeAddFilterButton(FilterBar) ] +SHorizontalBox::Slot() .FillWidth(1.0f) .Padding(2.0f,0.0f) [ SAssignNew( NameFilterBox, SSearchBox ) .SelectAllTextWhenFocused( true ) .OnTextChanged( this, &SAnimCurveViewer::OnFilterTextChanged ) .OnTextCommitted( this, &SAnimCurveViewer::OnFilterTextCommitted ) ] +SHorizontalBox::Slot() .AutoWidth() .Padding(2.0f,0.0f) [ SNew(SBox) .MaxDesiredWidth(200.0f) [ CreateCurveSourceSelector() ] ] ] +SVerticalBox::Slot() .AutoHeight() [ FilterBar ] +SVerticalBox::Slot() .FillHeight(1.0f) [ SAssignNew(AnimCurveListView, SAnimCurveListType) .OnContextMenuOpening( this, &SAnimCurveViewer::OnGetContextMenuContent ) .ListItemsSource( &AnimCurveList ) .OnGenerateRow( this, &SAnimCurveViewer::GenerateAnimCurveRow ) .SelectionMode(ESelectionMode::Multi) .HeaderRow ( SNew( SHeaderRow ) .HiddenColumnsList(HiddenColumns) + SHeaderRow::Column(CurveViewerColumns::AnimCurveNameLabel) .FillWidth(1.f) .DefaultLabel( LOCTEXT( "AnimCurveNameLabel", "Curve Name" ) ) .DefaultTooltip(LOCTEXT("AnimCurveNameTooltip", "The name of the curve.")) + SHeaderRow::Column(CurveViewerColumns::AnimCurveTypeLabel) .FixedWidth(48.0f) .DefaultLabel(LOCTEXT("AnimCurveTypeLabel", "Type")) .DefaultTooltip(LOCTEXT("AnimCurveTypeTooltip", "The type of the curve (e.g. morph target, material).")) + SHeaderRow::Column(CurveViewerColumns::AnimCurveWeightLabel ) .FillWidth(1.f) .DefaultLabel( LOCTEXT( "AnimCurveWeightLabel", "Weight" ) ) .DefaultTooltip(LOCTEXT("AnimCurveWeightTooltip", "The current weight of the curve.")) + SHeaderRow::Column(CurveViewerColumns::AnimCurveEditLabel) .FixedWidth(24.0f) .DefaultLabel(FText::GetEmpty()) .DefaultTooltip(LOCTEXT("OverrideTooltip", "Whether the value of this curve is being overriden, or populated from the debugged data.")) ) ] ]
704 Вызывает RefreshCurveList(true)
```

<a id="sym-1071187"></a>

## SAnimCurveViewer::Construct::__anonf58c760c0402

Source/Editor/Persona/Private/SAnimCurveViewer.cpp, строка 579 · function

```
SAnimCurveViewer::Construct::__anonf58c760c0402()
```

Лямбда AST · строки 579–592

```
578 Захват лямбды — [this]
580 Записывает в CurrentCurveFlag значение EAnimCurveViewerFilterFlags::ShowAll
582 Перебор — for(const TSharedRef<FFilterBase<EAnimCurveViewerFilterFlags>>& Filter : Filters)
584   Объявляет — TSharedRef<FAnimCurveViewerFilter> AnimCurveFilter = StaticCastSharedRef<FAnimCurveViewerFilter>(Filter);
585   Если (AnimCurveFilter->IsActive())
587     Обновляет CurrentCurveFlag операцией |= с AnimCurveFilter->GetFlags()
591 Вызывает RefreshCurveList(true)
```

<a id="sym-1071188"></a>

## SAnimCurveViewer::Construct::__anonf58c760c0502

Source/Editor/Persona/Private/SAnimCurveViewer.cpp, строка 613 · function

```
SAnimCurveViewer::Construct::__anonf58c760c0502()
```

Лямбда AST · строки 613–617

```
612 Захват лямбды — [this]
614 Вызывает AllSeenAnimCurvesMap.Reset()
615 Вызывает RefreshCurveList(true)
616 Возвращает FReply::Handled()
```

<a id="sym-1071189"></a>

## SAnimCurveViewer::Construct::__anonf58c760c0602

Source/Editor/Persona/Private/SAnimCurveViewer.cpp, строка 627 · function

```
SAnimCurveViewer::Construct::__anonf58c760c0602()
```

Лямбда AST · строки 627–630

```
626 Захват лямбды — [this]
628 Вызывает FindReplaceCurves()
629 Возвращает FReply::Handled()
```

<a id="sym-1071190"></a>

## SAnimCurveViewer::~SAnimCurveViewer

Source/Editor/Persona/Private/SAnimCurveViewer.cpp, строка 707 · function

```
SAnimCurveViewer::~SAnimCurveViewer()
```

AST · строки 707–716

```
709 Если (PreviewScenePtr.IsValid() )
711   Вызывает PreviewScenePtr.Pin()->UnregisterOnPreviewMeshChanged(this)
712   Вызывает PreviewScenePtr.Pin()->UnregisterOnAnimChanged(this)
715 Вызывает AnimationEditorUtils::OnPoseWatchesChanged().RemoveAll(this)
```

<a id="sym-1071191"></a>

## SAnimCurveViewer::OnPreviewMeshChanged

Source/Editor/Persona/Private/SAnimCurveViewer.cpp, строка 718 · function

```
void SAnimCurveViewer::OnPreviewMeshChanged(class USkeletalMesh * OldPreviewMesh,class USkeletalMesh * NewPreviewMesh)
```

Передаёт управление RefreshCurveList с аргументами true. Сам вызов записан как отдельная инструкция.

AST · строки 718–721

```
720 Вызывает RefreshCurveList(true)
```

<a id="sym-1071192"></a>

## SAnimCurveViewer::OnFilterTextChanged

Source/Editor/Persona/Private/SAnimCurveViewer.cpp, строка 723 · function

```
void SAnimCurveViewer::OnFilterTextChanged(const FText & SearchText)
```

AST · строки 723–728

```
725 Записывает в FilterText значение SearchText
727 Вызывает RefreshCurveList(false)
```

<a id="sym-1071193"></a>

## SAnimCurveViewer::OnFilterTextCommitted

Source/Editor/Persona/Private/SAnimCurveViewer.cpp, строка 730 · function

```
void SAnimCurveViewer::OnFilterTextCommitted(const FText & SearchText,ETextCommit::Type CommitInfo)
```

Передаёт управление OnFilterTextChanged с аргументами  SearchText . Сам вызов записан как отдельная инструкция.

AST · строки 730–734

```
733 Вызывает OnFilterTextChanged( SearchText )
```

<a id="sym-1071194"></a>

## SAnimCurveViewer::GenerateAnimCurveRow

Source/Editor/Persona/Private/SAnimCurveViewer.cpp, строка 736 · function

```
TSharedRef<ITableRow> SAnimCurveViewer::GenerateAnimCurveRow(TSharedPtr<FDisplayedAnimCurveInfo> InInfo,const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 736–744

```
738 Вызывает check( InInfo.IsValid() )
740 Возвращает SNew( SAnimCurveListRow, OwnerTable, PreviewScenePtr.Pin().ToSharedRef() ) .Item( InInfo ) .AnimCurveViewerPtr( SharedThis(this) )
```

<a id="sym-1071195"></a>

## SAnimCurveViewer::Tick

Source/Editor/Persona/Private/SAnimCurveViewer.cpp, строка 746 · function

```
void SAnimCurveViewer::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 746–753

```
748 Если (GetAnimInstance())
751   Вызывает RefreshCurveList(false)
```

<a id="sym-1071196"></a>

## SAnimCurveViewer::OnKeyDown

Source/Editor/Persona/Private/SAnimCurveViewer.cpp, строка 755 · function

```
FReply SAnimCurveViewer::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

AST · строки 755–762

```
757 Если (UICommandList.IsValid() && UICommandList->ProcessCommandBindings(InKeyEvent))
759   Возвращает FReply::Handled()
761 Возвращает FReply::Unhandled()
```

<a id="sym-1071197"></a>

## SAnimCurveViewer::GetAnimInstance

Source/Editor/Persona/Private/SAnimCurveViewer.cpp, строка 764 · function

```
UAnimInstance * SAnimCurveViewer::GetAnimInstance() const
```

AST · строки 764–782

```
766 Объявляет — UDebugSkelMeshComponent* MeshComponent = PreviewScenePtr.Pin()->GetPreviewMeshComponent();
767 Объявляет — UAnimInstance* AnimInstance = MeshComponent->GetAnimInstance();
768 Если (AnimInstance)
771   Если (AnimInstance == MeshComponent->PreviewInstance.Get())
773     Объявляет — UAnimPreviewInstance* AnimPreviewInstance = MeshComponent->PreviewInstance;
774     Если (USkeletalMeshComponent* DebuggedComponent = AnimPreviewInstance->GetDebugSkeletalMeshComponent())
776       Записывает в AnimInstance значение DebuggedComponent->GetAnimInstance()
781 Возвращает AnimInstance
```

<a id="sym-1071198"></a>

## SAnimCurveViewer::CreateAnimCurveList

Source/Editor/Persona/Private/SAnimCurveViewer.cpp, строка 784 · function

```
void SAnimCurveViewer::CreateAnimCurveList(const FString & SearchText,bool bInFullRefresh)
```

AST · строки 784–984

```
786 Если (!AnimCurveListView.IsValid())
788   Завершает вызов без значения
791 Объявляет — bool bDirty = bInFullRefresh;
793 Вызывает AnimCurveList.Reset()
795 Объявляет — auto AddCurve = [this](FName InCurveName, UE::Anim::ECurveElementFlags InFlags) { // Only add if the curve doesnt exist TSharedPtr<FDisplayedAnimCurveInfo>* ExistingItem = AllSeenAnimCurvesMap.Find(InCurveName); if(ExistingItem == nullptr) { TSharedRef<FDisplayedAnimCurveInfo> NewInfo = FDisplayedAnimCurveInfo::Make(InCurveName); float Weight = 0.f; const bool bOverride = GetAnimCurveOverride(InCurveName, Weight); NewInfo->bOverrideData = bOverride; NewInfo->Weight = Weight; NewInfo->bMaterial = EnumHasAnyFlags(InFlags, UE::Anim::ECurveElementFlags::Material); NewInfo->bMorphTarget = EnumHasAnyFlags(InFlags, UE::Anim::ECurveElementFlags::MorphTarget); AllSeenAnimCurvesMap.Add(InCurveName, NewInfo); } else { (*ExistingItem)->bMaterial = EnumHasAnyFlags(InFlags, UE::Anim::ECurveElementFlags::Material); (*ExistingItem)->bMorphTarget = EnumHasAnyFlags(InFlags, UE::Anim::ECurveElementFlags::MorphTarget); } };
820 Если (TSharedPtr<IEditableSkeleton> EditableSkeleton = EditableSkeletonPtr.Pin())
822   Вызывает EditableSkeleton->GetSkeleton().ForEachCurveMetaData([&AddCurve](FName InCurveName, const FCurveMetaData& InCurveMetaData) { UE::Anim::ECurveElementFlags Flags = UE::Anim::ECurveElementFlags::None; if(InCurveMetaData.Type.bMaterial) { Flags |= UE::Anim::ECurveElementFlags::Material; } if(InCurveMetaData.Type.bMorphtarget) { Flags |= UE::Anim::ECurveElementFlags::MorphTarget; } AddCurve(InCurveName, Flags); })
838 Объявляет — TSet<FName> ActiveCurves;
839 Объявляет — const UAnimInstance* AnimInstance = GetAnimInstance();
841 Если (AnimInstance)
843   Объявляет — bool bIsPoseWatchActive = false;
844   Если (PoseWatchPicker.IsValid())
847     Если (UPoseWatchPoseElement* PoseWatchPoseElement = PoseWatchPicker->GetCurrentPoseWatch())
849       Записывает в bIsPoseWatchActive значение true
850       Если (UAnimBlueprintGeneratedClass* AnimClass = Cast<UAnimBlueprintGeneratedClass>(AnimInstance->GetClass()))
853         Если (const UAnimBlueprintGeneratedClass* RootClass = Cast<UAnimBlueprintGeneratedClass>(AnimClass->GetRootClass()))
855           Объявляет — const FAnimBlueprintDebugData& DebugData = RootClass->AnimBlueprintDebugData;
856           Перебор — for (const FAnimNodePoseWatch& AnimNodePoseWatch : DebugData.AnimNodePoseWatch)
858             Если (AnimNodePoseWatch.PoseWatchPoseElement == PoseWatchPoseElement)
860               Вызывает AnimNodePoseWatch.GetCurves().ForEachElement([this, &AddCurve, &ActiveCurves](const UE::Anim::FCurveElement& InElement) { if (EnumHasAnyFlags(CurrentCurveFlag, EAnimCurveViewerFilterFlags::MorphTarget)) { if (EnumHasAnyFlags(InElement.Flags, UE::Anim::ECurveElementFlags::MorphTarget)) { AddCurve(InElement.Name, InElement.Flags); ActiveCurves.Add(InElement.Name); } } if (EnumHasAnyFlags(CurrentCurveFlag, EAnimCurveViewerFilterFlags::Material)) { if (EnumHasAnyFlags(InElement.Flags, UE::Anim::ECurveElementFlags::Material)) { AddCurve(InElement.Name, InElement.Flags); ActiveCurves.Add(InElement.Name); } } // If we arent filtering by curve type, just show all curves if (!EnumHasAnyFlags(CurrentCurveFlag, EAnimCurveViewerFilterFlags::MorphTarget | EAnimCurveViewerFilterFlags::Material)) { AddCurve(InElement.Name, InElement.Flags); ActiveCurves.Add(InElement.Name); } })
886               Выходит из ближайшего цикла или switch — break;
895   Если (!bIsPoseWatchActive)
897     Если (EnumHasAnyFlags(CurrentCurveFlag, EAnimCurveViewerFilterFlags::MorphTarget))
899       Перебор — for (const TPair<FName, float>& CurveValuePair : AnimInstance->GetAnimationCurveList(EAnimCurveType::MorphTargetCurve))
901         Вызывает AddCurve(CurveValuePair.Key, UE::Anim::ECurveElementFlags::MorphTarget)
902         Вызывает ActiveCurves.Add(CurveValuePair.Key)
905     Если (EnumHasAnyFlags(CurrentCurveFlag, EAnimCurveViewerFilterFlags::Material))
907       Перебор — for (const TPair<FName, float>& CurveValuePair : AnimInstance->GetAnimationCurveList(EAnimCurveType::MaterialCurve))
909         Вызывает AddCurve(CurveValuePair.Key, UE::Anim::ECurveElementFlags::Material)
910         Вызывает ActiveCurves.Add(CurveValuePair.Key)
915     Если (!EnumHasAnyFlags(CurrentCurveFlag, EAnimCurveViewerFilterFlags::MorphTarget | EAnimCurveViewerFilterFlags::Material))
917       Перебор — for (const TPair<FName, float>& CurveValuePair : AnimInstance->GetAnimationCurveList(EAnimCurveType::AttributeCurve))
919         Вызывает AddCurve(CurveValuePair.Key, UE::Anim::ECurveElementFlags::None)
920         Вызывает ActiveCurves.Add(CurveValuePair.Key)
927 Перебор — for (const TPair<FName, TSharedPtr<FDisplayedAnimCurveInfo>>& CurveNameValuePair : AllSeenAnimCurvesMap)
929   Объявляет — bool bAddToList = true;
932   Если (!FilterText.IsEmpty())
934     Если (!CurveNameValuePair.Key.ToString().Contains(*FilterText.ToString()))
936       Записывает в bAddToList значение false
941   Если (bAddToList)
943     Если ((EnumHasAnyFlags(CurrentCurveFlag, EAnimCurveViewerFilterFlags::MorphTarget) && !CurveNameValuePair.Value->bMorphTarget) || (EnumHasAnyFlags(CurrentCurveFlag, EAnimCurveViewerFilterFlags::Material) && !CurveNameValuePair.Value->bMaterial))
946       Записывает в bAddToList значение false
951   Если (bAddToList && EnumHasAnyFlags(CurrentCurveFlag, EAnimCurveViewerFilterFlags::Active))
953     Записывает в bAddToList значение ActiveCurves.Contains(CurveNameValuePair.Key)
956   Если (CurveNameValuePair.Value->bShown != bAddToList)
958     Записывает в CurveNameValuePair.Value->bShown значение bAddToList
959     Записывает в bDirty значение true
963   Если (bAddToList)
965     Вызывает AnimCurveList.Add(CurveNameValuePair.Value)
969 Если (bDirty)
972   Операция — struct FSortSmartNamesAlphabetically { bool operator()(const TSharedPtr<FDisplayedAnimCurveInfo>& A, const TSharedPtr<FDisplayedAnimCurveInfo>& B) const { return (A.Get()->CurveName.Compare(B.Get()->CurveName) < 0); } }
980   Вызывает AnimCurveList.Sort(FSortSmartNamesAlphabetically())
982   Вызывает AnimCurveListView->RequestListRefresh()
```

<a id="sym-1071199"></a>

## SAnimCurveViewer::CreateAnimCurveList::__anonf58c760c0702

Source/Editor/Persona/Private/SAnimCurveViewer.cpp, строка 796 · function

```
SAnimCurveViewer::CreateAnimCurveList::__anonf58c760c0702(FName InCurveName, UE::Anim::ECurveElementFlags InFlags)
```

Лямбда AST · строки 796–817

```
795 Захват лямбды — [this]
798 Объявляет — TSharedPtr<FDisplayedAnimCurveInfo>* ExistingItem = AllSeenAnimCurvesMap.Find(InCurveName);
799 Если (ExistingItem == nullptr)
801   Объявляет — TSharedRef<FDisplayedAnimCurveInfo> NewInfo = FDisplayedAnimCurveInfo::Make(InCurveName);
803   Объявляет — float Weight = 0.f;
804   Объявляет — const bool bOverride = GetAnimCurveOverride(InCurveName, Weight);
805   Записывает в NewInfo->bOverrideData значение bOverride
806   Записывает в NewInfo->Weight значение Weight
807   Записывает в NewInfo->bMaterial значение EnumHasAnyFlags(InFlags, UE::Anim::ECurveElementFlags::Material)
808   Записывает в NewInfo->bMorphTarget значение EnumHasAnyFlags(InFlags, UE::Anim::ECurveElementFlags::MorphTarget)
810   Вызывает AllSeenAnimCurvesMap.Add(InCurveName, NewInfo)
812 Иначе
814   Записывает в (*ExistingItem)->bMaterial значение EnumHasAnyFlags(InFlags, UE::Anim::ECurveElementFlags::Material)
815   Записывает в (*ExistingItem)->bMorphTarget значение EnumHasAnyFlags(InFlags, UE::Anim::ECurveElementFlags::MorphTarget)
```

<a id="sym-1071200"></a>

## SAnimCurveViewer::CreateAnimCurveList::__anonf58c760c0802

Source/Editor/Persona/Private/SAnimCurveViewer.cpp, строка 823 · function

```
SAnimCurveViewer::CreateAnimCurveList::__anonf58c760c0802(FName InCurveName, const FCurveMetaData& InCurveMetaData)
```

Лямбда AST · строки 823–834

```
822 Захват лямбды — [&AddCurve]
824 Объявляет — UE::Anim::ECurveElementFlags Flags = UE::Anim::ECurveElementFlags::None;
825 Если (InCurveMetaData.Type.bMaterial)
827   Обновляет Flags операцией |= с UE::Anim::ECurveElementFlags::Material
829 Если (InCurveMetaData.Type.bMorphtarget)
831   Обновляет Flags операцией |= с UE::Anim::ECurveElementFlags::MorphTarget
833 Вызывает AddCurve(InCurveName, Flags)
```

<a id="sym-1071201"></a>

## SAnimCurveViewer::CreateAnimCurveList::__anonf58c760c0902

Source/Editor/Persona/Private/SAnimCurveViewer.cpp, строка 861 · function

```
SAnimCurveViewer::CreateAnimCurveList::__anonf58c760c0902(const UE::Anim::FCurveElement& InElement)
```

Лямбда AST · строки 861–885

```
860 Захват лямбды — [this, &AddCurve, &ActiveCurves]
862 Если (EnumHasAnyFlags(CurrentCurveFlag, EAnimCurveViewerFilterFlags::MorphTarget))
864   Если (EnumHasAnyFlags(InElement.Flags, UE::Anim::ECurveElementFlags::MorphTarget))
866     Вызывает AddCurve(InElement.Name, InElement.Flags)
867     Вызывает ActiveCurves.Add(InElement.Name)
870 Если (EnumHasAnyFlags(CurrentCurveFlag, EAnimCurveViewerFilterFlags::Material))
872   Если (EnumHasAnyFlags(InElement.Flags, UE::Anim::ECurveElementFlags::Material))
874     Вызывает AddCurve(InElement.Name, InElement.Flags)
875     Вызывает ActiveCurves.Add(InElement.Name)
880 Если (!EnumHasAnyFlags(CurrentCurveFlag, EAnimCurveViewerFilterFlags::MorphTarget | EAnimCurveViewerFilterFlags::Material))
882   Вызывает AddCurve(InElement.Name, InElement.Flags)
883   Вызывает ActiveCurves.Add(InElement.Name)
```

<a id="sym-1071202"></a>

## SAnimCurveViewer::CreateAnimCurveList::FSortSmartNamesAlphabetically::operator ()

Source/Editor/Persona/Private/SAnimCurveViewer.cpp, строка 974 · function

```
bool SAnimCurveViewer::CreateAnimCurveList::FSortSmartNamesAlphabetically::operator ()(const TSharedPtr<FDisplayedAnimCurveInfo> & A,const TSharedPtr<FDisplayedAnimCurveInfo> & B) const
```

AST · строки 974–977

```
976 Возвращает (A.Get()->CurveName.Compare(B.Get()->CurveName) < 0)
```

<a id="sym-1071203"></a>

## SAnimCurveViewer::CreateCurveSourceSelector

Source/Editor/Persona/Private/SAnimCurveViewer.cpp, строка 986 · function

```
TSharedRef<SWidget> SAnimCurveViewer::CreateCurveSourceSelector()
```

AST · строки 986–1015

```
988 Объявляет — bool bShowPoseWatches = false;
989 Если (const UAnimInstance* AnimInstance = GetAnimInstance())
991   Если (UAnimBlueprintGeneratedClass* AnimClass = Cast<UAnimBlueprintGeneratedClass>(AnimInstance->GetClass()))
993     Записывает в bShowPoseWatches значение true
997 Если (bShowPoseWatches)
999   Записывает в PoseWatchPicker значение SNew(SPoseWatchPicker) .AnimBlueprintGeneratedClass_Lambda([this]() -> const UAnimBlueprintGeneratedClass* { if(const UAnimInstance* AnimInstance = GetAnimInstance()) { return Cast<UAnimBlueprintGeneratedClass>(AnimInstance->GetClass()); } return nullptr; }) .DefaultEntryDisplayText(LOCTEXT("PoseWatchOutputCurves", "Output Curves"))
1011   Возвращает PoseWatchPicker.ToSharedRef()
1014 Возвращает SNullWidget::NullWidget
```

<a id="sym-1071204"></a>

## SAnimCurveViewer::CreateCurveSourceSelector::__anonf58c760c0a02

Source/Editor/Persona/Private/SAnimCurveViewer.cpp, строка 1001 · function

```
const UAnimBlueprintGeneratedClass * SAnimCurveViewer::CreateCurveSourceSelector::__anonf58c760c0a02()
```

Лямбда AST · строки 1001–1008

```
1000 Захват лямбды — [this]
1002 Если (const UAnimInstance* AnimInstance = GetAnimInstance())
1004   Возвращает Cast<UAnimBlueprintGeneratedClass>(AnimInstance->GetClass())
1007 Возвращает nullptr
```

<a id="sym-1071205"></a>

## SAnimCurveViewer::AddAnimCurveOverride

Source/Editor/Persona/Private/SAnimCurveViewer.cpp, строка 1017 · function

```
void SAnimCurveViewer::AddAnimCurveOverride(FName & Name,float Weight)
```

AST · строки 1017–1027

```
1019 Объявляет — float& Value = OverrideCurves.FindOrAdd(Name);
1020 Записывает в Value значение Weight
1022 Объявляет — UAnimSingleNodeInstance* SingleNodeInstance = Cast<UAnimSingleNodeInstance>(GetAnimInstance());
1023 Если (SingleNodeInstance)
1025   Вызывает SingleNodeInstance->SetPreviewCurveOverride(Name, Value, false)
```

<a id="sym-1071206"></a>

## SAnimCurveViewer::RemoveAnimCurveOverride

Source/Editor/Persona/Private/SAnimCurveViewer.cpp, строка 1029 · function

```
void SAnimCurveViewer::RemoveAnimCurveOverride(FName & Name)
```

AST · строки 1029–1038

```
1031 Вызывает OverrideCurves.Remove(Name)
1033 Объявляет — UAnimSingleNodeInstance* SingleNodeInstance = Cast<UAnimSingleNodeInstance>(GetAnimInstance());
1034 Если (SingleNodeInstance)
1036   Вызывает SingleNodeInstance->SetPreviewCurveOverride(Name, 0.f, true)
```

<a id="sym-1071207"></a>

## SAnimCurveViewer::GetAnimCurveOverride

Source/Editor/Persona/Private/SAnimCurveViewer.cpp, строка 1040 · function

```
bool SAnimCurveViewer::GetAnimCurveOverride(FName & Name,float & Weight)
```

AST · строки 1040–1053

```
1042 Записывает в Weight значение 0.f
1043 Объявляет — float* WeightPtr = OverrideCurves.Find(Name);
1044 Если (WeightPtr)
1046   Записывает в Weight значение *WeightPtr
1047   Возвращает true
1049 Иначе
1051   Возвращает false
```

<a id="sym-1071208"></a>

## SAnimCurveViewer::PostUndoRedo

Source/Editor/Persona/Private/SAnimCurveViewer.cpp, строка 1055 · function

```
void SAnimCurveViewer::PostUndoRedo()
```

Передаёт управление RefreshCurveList с аргументами true. Сам вызов записан как отдельная инструкция.

AST · строки 1055–1058

```
1057 Вызывает RefreshCurveList(true)
```

<a id="sym-1071209"></a>

## SAnimCurveViewer::OnPreviewAssetChanged

Source/Editor/Persona/Private/SAnimCurveViewer.cpp, строка 1060 · function

```
void SAnimCurveViewer::OnPreviewAssetChanged(class UAnimationAsset * NewAsset)
```

AST · строки 1060–1064

```
1062 Вызывает OverrideCurves.Empty()
1063 Вызывает RefreshCurveList(true)
```

<a id="sym-1071210"></a>

## SAnimCurveViewer::ApplyCustomCurveOverride

Source/Editor/Persona/Private/SAnimCurveViewer.cpp, строка 1066 · function

```
void SAnimCurveViewer::ApplyCustomCurveOverride(UAnimInstance * AnimInstance) const
```

AST · строки 1066–1073

```
1068 Цикл — for (auto Iter = OverrideCurves.CreateConstIterator(); Iter; ++Iter)
1071   Вызывает AnimInstance->AddCurveValue(Iter.Key(), Iter.Value())
```

<a id="sym-1071211"></a>

## SAnimCurveViewer::RefreshCurveList

Source/Editor/Persona/Private/SAnimCurveViewer.cpp, строка 1075 · function

```
void SAnimCurveViewer::RefreshCurveList(bool bInFullRefresh)
```

AST · строки 1075–1078

```
1077 Вызывает CreateAnimCurveList(FilterText.ToString(), bInFullRefresh)
```

<a id="sym-1071212"></a>

## SAnimCurveViewer::HandleCurveMetaDataChange

Source/Editor/Persona/Private/SAnimCurveViewer.cpp, строка 1080 · function

```
void SAnimCurveViewer::HandleCurveMetaDataChange()
```

AST · строки 1080–1084

```
1082 Вызывает AnimCurveList.Empty()
1083 Вызывает RefreshCurveList(true)
```

<a id="sym-1071213"></a>

## SAnimCurveViewer::BindCommands

Source/Editor/Persona/Private/SAnimCurveViewer.cpp, строка 1086 · function

```
void SAnimCurveViewer::BindCommands()
```

AST · строки 1086–1103

```
1089 Вызывает check(!UICommandList.IsValid())
1091 Записывает в UICommandList значение MakeShared<FUICommandList>()
1093 Объявляет — FUICommandList& CommandList = *UICommandList;
1096 Объявляет — const FCurveViewerCommands& MenuActions = FCurveViewerCommands::Get();
1099 Вызывает CommandList.MapAction( MenuActions.FindCurveUses, FExecuteAction::CreateSP(this, &SAnimCurveViewer::OnFindCurveUsesClicked), FCanExecuteAction::CreateSP(this, &SAnimCurveViewer::CanFindCurveUses))
```

<a id="sym-1071214"></a>

## SAnimCurveViewer::OnGetContextMenuContent

Source/Editor/Persona/Private/SAnimCurveViewer.cpp, строка 1105 · function

```
TSharedPtr<SWidget> SAnimCurveViewer::OnGetContextMenuContent() const
```

AST · строки 1105–1117

```
1107 Объявляет — const bool bShouldCloseWindowAfterMenuSelection = true;
1108 Объявляет — FMenuBuilder MenuBuilder( bShouldCloseWindowAfterMenuSelection, UICommandList);
1110 Объявляет — const FCurveViewerCommands& Actions = FCurveViewerCommands::Get();
1112 Вызывает MenuBuilder.BeginSection("AnimCurveAction", LOCTEXT( "CurveAction", "Curve Actions" ) )
1113 Вызывает MenuBuilder.AddMenuEntry(Actions.FindCurveUses)
1114 Вызывает MenuBuilder.EndSection()
1116 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-1071215"></a>

## SAnimCurveViewer::OnFindCurveUsesClicked

Source/Editor/Persona/Private/SAnimCurveViewer.cpp, строка 1119 · function

```
void SAnimCurveViewer::OnFindCurveUsesClicked()
```

Передаёт управление FindReplaceCurves без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1119–1122

```
1121 Вызывает FindReplaceCurves()
```

<a id="sym-1071216"></a>

## SAnimCurveViewer::CanFindCurveUses

Source/Editor/Persona/Private/SAnimCurveViewer.cpp, строка 1124 · function

```
bool SAnimCurveViewer::CanFindCurveUses()
```

AST · строки 1124–1127

```
1126 Возвращает AnimCurveListView->GetNumItemsSelected() == 1
```

<a id="sym-1071217"></a>

## SAnimCurveViewer::FindReplaceCurves

Source/Editor/Persona/Private/SAnimCurveViewer.cpp, строка 1129 · function

```
void SAnimCurveViewer::FindReplaceCurves()
```

AST · строки 1129–1163

```
1131 Объявляет — FName CurveName = NAME_None;
1132 Объявляет — bool bMorphTarget = false;
1133 Объявляет — bool bMaterial = false;
1134 Объявляет — TArray<TSharedPtr<FDisplayedAnimCurveInfo>> SelectedItems = AnimCurveListView->GetSelectedItems();
1135 Если (SelectedItems.Num() > 0)
1137   Записывает в CurveName значение SelectedItems[0]->CurveName
1138   Записывает в bMorphTarget значение SelectedItems[0]->GetActiveFlag(SharedThis(this), true)
1139   Записывает в bMaterial значение SelectedItems[0]->GetActiveFlag(SharedThis(this), false)
1142 Если (TSharedPtr<SDockTab> ActiveTab = FGlobalTabmanager::Get()->GetActiveTab())
1144   Если (TSharedPtr<FTabManager> TabManager = ActiveTab->GetTabManagerPtr())
1146     Если (TSharedPtr<SDockTab> Tab = TabManager->TryInvokeTab(FPersonaTabs::FindReplaceID))
1148       Объявляет — TSharedRef<IAnimAssetFindReplace> FindReplaceWidget = StaticCastSharedRef<IAnimAssetFindReplace>(Tab->GetContent());
1149       Вызывает FindReplaceWidget->SetCurrentProcessor(UAnimAssetFindReplaceCurves::StaticClass())
1150       Если (CurveName != NAME_None)
1152         Если (UAnimAssetFindReplaceCurves* Processor = FindReplaceWidget->GetProcessor<UAnimAssetFindReplaceCurves>())
1154           Вызывает Processor->SetFindString(CurveName.ToString())
1155           Вызывает Processor->SetFindWholeWord(true)
1156           Вызывает Processor->SetSearchMaterials(bMaterial)
1157           Вызывает Processor->SetSearchMorphTargets(bMorphTarget)
```

<a id="sym-1071218"></a>

## FDisplayedAnimCurveInfo::Make

Source/Editor/Persona/Private/SAnimCurveViewer.h, строка 54 · function

```
TSharedRef<FDisplayedAnimCurveInfo> FDisplayedAnimCurveInfo::Make(const FName & InCurveName)
```

AST · строки 54–57

```
56 Возвращает MakeShareable(new FDisplayedAnimCurveInfo(InCurveName))
```

<a id="sym-1071219"></a>

## FDisplayedAnimCurveInfo::GetActiveFlag

Source/Editor/Persona/Private/SAnimCurveViewer.h, строка 60 · prototype

```
bool FDisplayedAnimCurveInfo::GetActiveFlag(const TSharedPtr<SAnimCurveViewer> & InAnimCurveViewer,bool bMorphTarget) const
```

[Разбор связанной реализации](symbols-1072.md#sym-1071165)

Комментарий исходника

```
Get the active morph/material flag for this curve
```

<a id="sym-1071220"></a>

## FDisplayedAnimCurveInfo::FDisplayedAnimCurveInfo

Source/Editor/Persona/Private/SAnimCurveViewer.h, строка 64 · function

```
FDisplayedAnimCurveInfo::FDisplayedAnimCurveInfo(const FName & InCurveName)
```

AST · строки 64–71

```
65 Инициализирует — : CurveName(InCurveName) , Weight(0.0f) , bOverrideData(false) , bShown(false) , bMorphTarget(false) , bMaterial(false)
71 Пустое тело функции.
```

<a id="sym-1071221"></a>

## SAnimCurveListRow::SLATE_BEGIN_ARGS

Source/Editor/Persona/Private/SAnimCurveViewer.h, строка 83 · function

```
SAnimCurveListRow::SLATE_BEGIN_ARGS(SAnimCurveListRow)
```

AST · строки 83–83

```
83 Пустое тело функции.
```

<a id="sym-1071222"></a>

## SAnimCurveListRow::SLATE_ARGUMENT

Source/Editor/Persona/Private/SAnimCurveViewer.h, строка 86 · prototype

```
SAnimCurveListRow::SLATE_ARGUMENT(TSharedPtr<FDisplayedAnimCurveInfo>,Item)
```

[Одноимённые определения макроса](macros.md#macro-1803)

Комментарий исходника

```
The item for this row *
```

<a id="sym-1071223"></a>

## SAnimCurveListRow::GenerateWidgetForColumn

Source/Editor/Persona/Private/SAnimCurveViewer.h, строка 96 · prototype

```
TSharedRef<SWidget> SAnimCurveListRow::GenerateWidgetForColumn(const FName & ColumnName)
```

[Разбор связанной реализации](symbols-1072.md#sym-1071168)

Комментарий исходника

```
Overridden from SMultiColumnTableRow.  Generates a widget for this column of the tree row.
```

<a id="sym-1071224"></a>

## SAnimCurveListRow::OnAnimCurveWeightChanged

Source/Editor/Persona/Private/SAnimCurveViewer.h, строка 106 · prototype

```
void SAnimCurveListRow::OnAnimCurveWeightChanged(float NewWeight)
```

[Разбор связанной реализации](symbols-1072.md#sym-1071176)

Комментарий исходника

```
Called when the user changes the value of the SSpinBox

@param NewWeight - The new number the SSpinBox is set to
```

<a id="sym-1071225"></a>

## SAnimCurveListRow::OnAnimCurveWeightValueCommitted

Source/Editor/Persona/Private/SAnimCurveViewer.h, строка 113 · prototype

```
void SAnimCurveListRow::OnAnimCurveWeightValueCommitted(float NewWeight,ETextCommit::Type CommitType)
```

[Разбор связанной реализации](symbols-1072.md#sym-1071177)

Комментарий исходника

```
Called when the user types the value and enters

@param NewWeight - The new number the SSpinBox is set to
```

<a id="sym-1071226"></a>

## SAnimCurveListRow::OnAnimCurveOverrideChecked

Source/Editor/Persona/Private/SAnimCurveViewer.h, строка 116 · prototype

```
void SAnimCurveListRow::OnAnimCurveOverrideChecked(ECheckBoxState InState)
```

[Разбор связанной реализации](symbols-1072.md#sym-1071174)

Комментарий исходника

```
Override check call back functions
```

<a id="sym-1071227"></a>

## SAnimCurveListRow::IsAnimCurveOverrideChecked

Source/Editor/Persona/Private/SAnimCurveViewer.h, строка 117 · prototype

```
ECheckBoxState SAnimCurveListRow::IsAnimCurveOverrideChecked() const
```

[Разбор связанной реализации](symbols-1072.md#sym-1071175)

<a id="sym-1071228"></a>

## SAnimCurveListRow::GetActiveFlag

Source/Editor/Persona/Private/SAnimCurveViewer.h, строка 120 · prototype

```
bool SAnimCurveListRow::GetActiveFlag(bool bMorphTarget) const
```

[Разбор связанной реализации](symbols-1072.md#sym-1071172)

Комментарий исходника

```
Check for an active morph target or material flag
```

<a id="sym-1071229"></a>

## SAnimCurveListRow::IsAnimCurveTypeBoxChangedChecked

Source/Editor/Persona/Private/SAnimCurveViewer.h, строка 123 · prototype

```
ECheckBoxState SAnimCurveListRow::IsAnimCurveTypeBoxChangedChecked(bool bMorphTarget) const
```

[Разбор связанной реализации](symbols-1072.md#sym-1071173)

Комментарий исходника

```
Curve Flag checks for morphtarget or material
```

<a id="sym-1071230"></a>

## SAnimCurveListRow::GetWeight

Source/Editor/Persona/Private/SAnimCurveViewer.h, строка 126 · prototype

```
float SAnimCurveListRow::GetWeight() const
```

[Разбор связанной реализации](symbols-1072.md#sym-1071183)

Комментарий исходника

```
Returns the weight of this curve
```

<a id="sym-1071231"></a>

## SAnimCurveListRow::GetMinWeight

Source/Editor/Persona/Private/SAnimCurveViewer.h, строка 128 · prototype

```
TOptional<float> SAnimCurveListRow::GetMinWeight() const
```

[Разбор связанной реализации](symbols-1072.md#sym-1071184)

Комментарий исходника

```
Returns the min seen weight of this curve
```

<a id="sym-1071232"></a>

## SAnimCurveListRow::GetMaxWeight

Source/Editor/Persona/Private/SAnimCurveViewer.h, строка 130 · prototype

```
TOptional<float> SAnimCurveListRow::GetMaxWeight() const
```

[Разбор связанной реализации](symbols-1072.md#sym-1071185)

Комментарий исходника

```
Returns the max seen weight of this curve
```

<a id="sym-1071233"></a>

## SAnimCurveListRow::GetItemName

Source/Editor/Persona/Private/SAnimCurveViewer.h, строка 132 · prototype

```
FText SAnimCurveListRow::GetItemName() const
```

[Разбор связанной реализации](symbols-1072.md#sym-1071178)

Комментарий исходника

```
Returns name of this curve
```

<a id="sym-1071234"></a>

## SAnimCurveListRow::GetFilterText

Source/Editor/Persona/Private/SAnimCurveViewer.h, строка 134 · prototype

```
FText SAnimCurveListRow::GetFilterText() const
```

[Разбор связанной реализации](symbols-1072.md#sym-1071179)

Комментарий исходника

```
Get text we are filtering for
```

<a id="sym-1071235"></a>

## SAnimCurveListRow::GetItemFont

Source/Editor/Persona/Private/SAnimCurveViewer.h, строка 136 · prototype

```
FSlateFontInfo SAnimCurveListRow::GetItemFont() const
```

[Разбор связанной реализации](symbols-1072.md#sym-1071182)

Комментарий исходника

```
Return font for text of item
```

<a id="sym-1071236"></a>

## SAnimCurveListRow::GetActiveWeight

Source/Editor/Persona/Private/SAnimCurveViewer.h, строка 139 · prototype

```
bool SAnimCurveListRow::GetActiveWeight(float & OutWeight) const
```

[Разбор связанной реализации](symbols-1072.md#sym-1071180)

Комментарий исходника

```
Get current active weight. Returns false if not currently active
```

<a id="sym-1071237"></a>

## SAnimCurveListRow::CanBeEdited

Source/Editor/Persona/Private/SAnimCurveViewer.h, строка 142 · prototype

```
bool SAnimCurveListRow::CanBeEdited() const
```

[Разбор связанной реализации](symbols-1072.md#sym-1071181)

Комментарий исходника

```
If the values of the curve represented by this row can be edited
```

<a id="sym-1071238"></a>

## SAnimCurveListRow::GetCurveTypeWidget

Source/Editor/Persona/Private/SAnimCurveViewer.h, строка 160 · prototype

```
TSharedRef<SWidget> SAnimCurveListRow::GetCurveTypeWidget()
```

[Разбор связанной реализации](symbols-1072.md#sym-1071169)

Комментарий исходника

```
Returns curve type widget constructed
```

<a id="sym-1071239"></a>

## SAnimCurveViewer::SLATE_BEGIN_ARGS

Source/Editor/Persona/Private/SAnimCurveViewer.h, строка 169 · function

```
SAnimCurveViewer::SLATE_BEGIN_ARGS(SAnimCurveViewer)
```

AST · строки 169–169

```
169 Пустое тело функции.
```

<a id="sym-1071240"></a>

## SAnimCurveViewer::SLATE_ARGUMENT

Source/Editor/Persona/Private/SAnimCurveViewer.h, строка 171 · prototype

```
SAnimCurveViewer::SLATE_ARGUMENT(TSharedPtr<IEditableSkeleton>,EditableSkeleton)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-1071241"></a>

## SAnimCurveViewer::~SAnimCurveViewer

Source/Editor/Persona/Private/SAnimCurveViewer.h, строка 187 · prototype

```
SAnimCurveViewer::~SAnimCurveViewer()
```

[Разбор связанной реализации](symbols-1072.md#sym-1071190)

Комментарий исходника

```
Destructor - resets the animation curve
```

<a id="sym-1071242"></a>

## SAnimCurveViewer::OnPreviewMeshChanged

Source/Editor/Persona/Private/SAnimCurveViewer.h, строка 195 · prototype

```
void SAnimCurveViewer::OnPreviewMeshChanged(class USkeletalMesh * OldPreviewMesh,class USkeletalMesh * NewPreviewMesh)
```

[Разбор связанной реализации](symbols-1072.md#sym-1071191)

Комментарий исходника

```
Is registered with Persona to handle when its preview mesh is changed.

@param NewPreviewMesh - The new preview mesh being used by Persona
```

<a id="sym-1071243"></a>

## SAnimCurveViewer::OnPreviewAssetChanged

Source/Editor/Persona/Private/SAnimCurveViewer.h, строка 202 · prototype

```
void SAnimCurveViewer::OnPreviewAssetChanged(class UAnimationAsset * NewPreviewAsset)
```

[Разбор связанной реализации](symbols-1072.md#sym-1071209)

Комментарий исходника

```
Is registered with Persona to handle when its preview asset is changed.

Pose Asset will have to add curve manually
```

<a id="sym-1071244"></a>

## SAnimCurveViewer::OnFilterTextChanged

Source/Editor/Persona/Private/SAnimCurveViewer.h, строка 210 · prototype

```
void SAnimCurveViewer::OnFilterTextChanged(const FText & SearchText)
```

[Разбор связанной реализации](symbols-1072.md#sym-1071192)

Комментарий исходника

```
Filters the SListView when the user changes the search text box (NameFilterBox)

@param SearchText - The text the user has typed
```

<a id="sym-1071245"></a>

## SAnimCurveViewer::OnFilterTextCommitted

Source/Editor/Persona/Private/SAnimCurveViewer.h, строка 220 · prototype

```
void SAnimCurveViewer::OnFilterTextCommitted(const FText & SearchText,ETextCommit::Type CommitInfo)
```

[Разбор связанной реализации](symbols-1072.md#sym-1071193)

Комментарий исходника

```
Filters the SListView when the user hits enter or clears the search box
Simply calls OnFilterTextChanged

@param SearchText - The text the user has typed
@param CommitInfo - Not used
```

<a id="sym-1071246"></a>

## SAnimCurveViewer::GenerateAnimCurveRow

Source/Editor/Persona/Private/SAnimCurveViewer.h, строка 230 · prototype

```
TSharedRef<ITableRow> SAnimCurveViewer::GenerateAnimCurveRow(TSharedPtr<FDisplayedAnimCurveInfo> InInfo,const TSharedRef<STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-1072.md#sym-1071194)

Комментарий исходника

```
Create a widget for an entry in the tree from an info

@param InInfo - Shared pointer to the morph target we're generating a row for
@param OwnerTable - The table that owns this row

@return A new Slate widget, containing the UI for this row
```

<a id="sym-1071247"></a>

## SAnimCurveViewer::AddAnimCurveOverride

Source/Editor/Persona/Private/SAnimCurveViewer.h, строка 239 · prototype

```
void SAnimCurveViewer::AddAnimCurveOverride(FName & Name,float Weight)
```

[Разбор связанной реализации](symbols-1072.md#sym-1071205)

Комментарий исходника

```
Adds a curve override or updates the weight for an existing one

@param Name - Name of the curve we want to override
@param Weight - How much of this curve to apply (0.0 - 1.0)
```

<a id="sym-1071248"></a>

## SAnimCurveViewer::RemoveAnimCurveOverride

Source/Editor/Persona/Private/SAnimCurveViewer.h, строка 242 · prototype

```
void SAnimCurveViewer::RemoveAnimCurveOverride(FName & Name)
```

[Разбор связанной реализации](symbols-1072.md#sym-1071206)

Комментарий исходника

```
Removes an existing curve override
```

<a id="sym-1071249"></a>

## SAnimCurveViewer::GetAnimCurveOverride

Source/Editor/Persona/Private/SAnimCurveViewer.h, строка 245 · prototype

```
bool SAnimCurveViewer::GetAnimCurveOverride(FName & Name,float & Weight)
```

[Разбор связанной реализации](symbols-1072.md#sym-1071207)

Комментарий исходника

```
Is there currently an override for this curve, and if so, what is its weight
```

<a id="sym-1071250"></a>

## SAnimCurveViewer::GetFilterText

Source/Editor/Persona/Private/SAnimCurveViewer.h, строка 251 · function

```
FText & SAnimCurveViewer::GetFilterText()
```

Границы Ctags · строки 251–251

```
251 Возвращает FilterText
```

<a id="sym-1071251"></a>

## SAnimCurveViewer::PostUndo

Source/Editor/Persona/Private/SAnimCurveViewer.h, строка 254 · function

```
void SAnimCurveViewer::PostUndo(bool bSuccess)
```

Передаёт управление PostUndoRedo без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 254–254

```
254 Вызывает PostUndoRedo()
```

<a id="sym-1071252"></a>

## SAnimCurveViewer::PostRedo

Source/Editor/Persona/Private/SAnimCurveViewer.h, строка 255 · function

```
void SAnimCurveViewer::PostRedo(bool bSuccess)
```

Передаёт управление PostUndoRedo без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 255–255

```
255 Вызывает PostUndoRedo()
```

<a id="sym-1071253"></a>

## SAnimCurveViewer::PostUndoRedo

Source/Editor/Persona/Private/SAnimCurveViewer.h, строка 260 · prototype

```
void SAnimCurveViewer::PostUndoRedo()
```

[Разбор связанной реализации](symbols-1072.md#sym-1071208)

Комментарий исходника

```
Refreshes the morph target list after an undo
```

<a id="sym-1071254"></a>

## SAnimCurveViewer::Tick

Source/Editor/Persona/Private/SAnimCurveViewer.h, строка 263 · prototype

```
void SAnimCurveViewer::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-1072.md#sym-1071195)

Комментарий исходника

```
SWidget interface
```

<a id="sym-1071255"></a>

## SAnimCurveViewer::OnKeyDown

Source/Editor/Persona/Private/SAnimCurveViewer.h, строка 264 · prototype

```
FReply SAnimCurveViewer::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

[Разбор связанной реализации](symbols-1072.md#sym-1071196)

<a id="sym-1071256"></a>

## SAnimCurveViewer::RefreshCurveList

Source/Editor/Persona/Private/SAnimCurveViewer.h, строка 266 · prototype

```
void SAnimCurveViewer::RefreshCurveList(bool bInFullRefresh)
```

[Разбор связанной реализации](symbols-1072.md#sym-1071211)

<a id="sym-1071257"></a>

## SAnimCurveViewer::CreateAnimCurveList

Source/Editor/Persona/Private/SAnimCurveViewer.h, строка 276 · prototype

```
void SAnimCurveViewer::CreateAnimCurveList(const FString & SearchText=FString (),bool bInFullRefresh=false)
```

[Разбор связанной реализации](symbols-1072.md#sym-1071198)

Комментарий исходника

```
Clears and rebuilds the table, according to an optional search string

@param SearchText - Optional search string
```

<a id="sym-1071258"></a>

## SAnimCurveViewer::ApplyCustomCurveOverride

Source/Editor/Persona/Private/SAnimCurveViewer.h, строка 278 · prototype

```
void SAnimCurveViewer::ApplyCustomCurveOverride(UAnimInstance * AnimInstance) const
```

[Разбор связанной реализации](symbols-1072.md#sym-1071210)

<a id="sym-1071259"></a>

## SAnimCurveViewer::HandleCurveMetaDataChange

Source/Editor/Persona/Private/SAnimCurveViewer.h, строка 281 · prototype

```
void SAnimCurveViewer::HandleCurveMetaDataChange()
```

[Разбор связанной реализации](symbols-1072.md#sym-1071212)

Комментарий исходника

```
Handle curve meta data removal
```

<a id="sym-1071260"></a>

## SAnimCurveViewer::GetAnimInstance

Source/Editor/Persona/Private/SAnimCurveViewer.h, строка 284 · prototype

```
UAnimInstance * SAnimCurveViewer::GetAnimInstance() const
```

[Разбор связанной реализации](symbols-1072.md#sym-1071197)

Комментарий исходника

```
Get the anim instance we are viewing
```

<a id="sym-1071261"></a>

## SAnimCurveViewer::CreateCurveSourceSelector

Source/Editor/Persona/Private/SAnimCurveViewer.h, строка 286 · prototype

```
TSharedRef<SWidget> SAnimCurveViewer::CreateCurveSourceSelector()
```

[Разбор связанной реализации](symbols-1072.md#sym-1071203)

<a id="sym-1071262"></a>

## SAnimCurveViewer::BindCommands

Source/Editor/Persona/Private/SAnimCurveViewer.h, строка 288 · prototype

```
void SAnimCurveViewer::BindCommands()
```

[Разбор связанной реализации](symbols-1072.md#sym-1071213)

<a id="sym-1071263"></a>

## SAnimCurveViewer::OnGetContextMenuContent

Source/Editor/Persona/Private/SAnimCurveViewer.h, строка 291 · prototype

```
TSharedPtr<SWidget> SAnimCurveViewer::OnGetContextMenuContent() const
```

[Разбор связанной реализации](symbols-1072.md#sym-1071214)

Комментарий исходника

```
Build context menu
```

<a id="sym-1071264"></a>

## SAnimCurveViewer::OnFindCurveUsesClicked

Source/Editor/Persona/Private/SAnimCurveViewer.h, строка 293 · prototype

```
void SAnimCurveViewer::OnFindCurveUsesClicked()
```

[Разбор связанной реализации](symbols-1072.md#sym-1071215)

<a id="sym-1071265"></a>

## SAnimCurveViewer::CanFindCurveUses

Source/Editor/Persona/Private/SAnimCurveViewer.h, строка 294 · prototype

```
bool SAnimCurveViewer::CanFindCurveUses()
```

[Разбор связанной реализации](symbols-1072.md#sym-1071216)

<a id="sym-1071266"></a>

## SAnimCurveViewer::FindReplaceCurves

Source/Editor/Persona/Private/SAnimCurveViewer.h, строка 295 · prototype

```
void SAnimCurveViewer::FindReplaceCurves()
```

[Разбор связанной реализации](symbols-1072.md#sym-1071217)

<a id="sym-1071267"></a>

## SAnimEditorBase::CreateDocumentAnchor

Source/Editor/Persona/Private/SAnimEditorBase.cpp, строка 23 · function

```
TSharedRef<SWidget> SAnimEditorBase::CreateDocumentAnchor()
```

AST · строки 23–26

```
25 Возвращает IDocumentation::Get()->CreateAnchor(TEXT("Engine/Animation/Sequences"))
```

<a id="sym-1071268"></a>

## SAnimEditorBase::Construct

Source/Editor/Persona/Private/SAnimEditorBase.cpp, строка 28 · function

```
void SAnimEditorBase::Construct(const FArguments & InArgs,const TSharedPtr<class IPersonaPreviewScene> & InPreviewScene)
```

AST · строки 28–81

```
30 Записывает в PreviewScenePtr значение InPreviewScene
31 Записывает в OnObjectsSelected значение InArgs._OnObjectsSelected
33 Вызывает SetInputViewRange(0, GetSequenceLength())
35 Объявляет — TSharedPtr<SVerticalBox> AnimVerticalBox;
37 Объявляет — TSharedPtr<SWidget> TimelineToUse;
38 Если (InArgs._DisplayAnimTimeline)
40   Вызывает check(InArgs._AnimModel.IsValid())
41   Записывает в TimelineToUse значение SAssignNew(TimelineWidget, SAnimTimeline, InArgs._AnimModel.ToSharedRef())
43 Иначе
45   Записывает в TimelineToUse значение SNullWidget::NullWidget
48 Операция — ChildSlot [ SAssignNew(AnimVerticalBox, SVerticalBox) +SVerticalBox::Slot() .FillHeight(1) [ SNew(SOverlay) +SOverlay::Slot() [ SAssignNew(NonScrollEditorPanels, SVerticalBox) ] +SOverlay::Slot() [ TimelineToUse.ToSharedRef() ] ] ]
66 Если (InArgs._DisplayAnimScrubBar)
69   Операция — AnimVerticalBox->AddSlot() .AutoHeight() .VAlign(VAlign_Bottom) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .FillWidth(1) [ ConstructAnimScrubPanel(InArgs._DisplayAnimScrubBarEditing) ] ]
```

<a id="sym-1071269"></a>

## SAnimEditorBase::ConstructAnimScrubPanel

Source/Editor/Persona/Private/SAnimEditorBase.cpp, строка 83 · function

```
TSharedRef<SWidget> SAnimEditorBase::ConstructAnimScrubPanel(bool bDisplayAnimScrubBarEditing)
```

AST · строки 83–97

```
85 Если (PreviewScenePtr.IsValid())
87   Возвращает SAssignNew( AnimScrubPanel, SAnimationScrubPanel, PreviewScenePtr.Pin().ToSharedRef() ) .LockedSequence(Cast<UAnimSequenceBase>(GetEditorObject())) .ViewInputMin(this, &SAnimEditorBase::GetViewMinInput) .ViewInputMax(this, &SAnimEditorBase::GetViewMaxInput) .bDisplayAnimScrubBarEditing(bDisplayAnimScrubBarEditing) .OnSetInputViewRange(this, &SAnimEditorBase::SetInputViewRange) .bAllowZoom(true)
96 Возвращает SNullWidget::NullWidget
```

<a id="sym-1071270"></a>

## SAnimEditorBase::AddReferencedObjects

Source/Editor/Persona/Private/SAnimEditorBase.cpp, строка 99 · function

```
void SAnimEditorBase::AddReferencedObjects(FReferenceCollector & Collector)
```

Передаёт управление EditorObjectTracker.AddReferencedObjects с аргументами Collector. Сам вызов записан как отдельная инструкция.

AST · строки 99–102

```
101 Вызывает EditorObjectTracker.AddReferencedObjects(Collector)
```

<a id="sym-1071271"></a>

## SAnimEditorBase::ShowInDetailsView

Source/Editor/Persona/Private/SAnimEditorBase.cpp, строка 104 · function

```
UObject * SAnimEditorBase::ShowInDetailsView(UClass * EdClass)
```

AST · строки 104–123

```
106 Вызывает check(GetEditorObject()!=NULL)
108 Объявляет — UObject *Obj = EditorObjectTracker.GetEditorObjectForClass(EdClass);
110 Если (Obj != NULL)
112   Если (Obj->IsA(UEditorAnimBaseObj::StaticClass()))
114     Объявляет — UEditorAnimBaseObj *EdObj = Cast<UEditorAnimBaseObj>(Obj);
115     Вызывает InitDetailsViewEditorObject(EdObj)
117     Объявляет — TArray<UObject*> Objects;
118     Вызывает Objects.Add(EdObj)
119     Вызывает OnObjectsSelected.ExecuteIfBound(Objects)
122 Возвращает Obj
```

<a id="sym-1071272"></a>

## SAnimEditorBase::ClearDetailsView

Source/Editor/Persona/Private/SAnimEditorBase.cpp, строка 125 · function

```
void SAnimEditorBase::ClearDetailsView()
```

AST · строки 125–129

```
127 Объявляет — TArray<UObject*> Objects;
128 Вызывает OnObjectsSelected.ExecuteIfBound(Objects)
```

<a id="sym-1071273"></a>

## SAnimEditorBase::GetEditorObjectName

Source/Editor/Persona/Private/SAnimEditorBase.cpp, строка 131 · function

```
FText SAnimEditorBase::GetEditorObjectName() const
```

AST · строки 131–141

```
133 Если (GetEditorObject() != NULL)
135   Возвращает FText::FromString(GetEditorObject()->GetName())
137 Иначе
139   Возвращает LOCTEXT("NoEditorObject", "No Editor Object")
```

<a id="sym-1071274"></a>

## SAnimEditorBase::OnSelectionChanged

Source/Editor/Persona/Private/SAnimEditorBase.cpp, строка 143 · function

```
void SAnimEditorBase::OnSelectionChanged(const TArray<UObject * > & SelectedItems)
```

Передаёт управление OnObjectsSelected.ExecuteIfBound с аргументами SelectedItems. Сам вызов записан как отдельная инструкция.

AST · строки 143–146

```
145 Вызывает OnObjectsSelected.ExecuteIfBound(SelectedItems)
```

<a id="sym-1071275"></a>

## SAnimEditorBase::GetPreviewInstance

Source/Editor/Persona/Private/SAnimEditorBase.cpp, строка 148 · function

```
class:UAnimSingleNodeInstance * SAnimEditorBase::GetPreviewInstance() const
```

AST · строки 148–151

```
150 Возвращает (GetPreviewScene()->GetPreviewMeshComponent()) ? GetPreviewScene()->GetPreviewMeshComponent()->PreviewInstance : nullptr
```

<a id="sym-1071276"></a>

## SAnimEditorBase::GetScrubValue

Source/Editor/Persona/Private/SAnimEditorBase.cpp, строка 153 · function

```
float SAnimEditorBase::GetScrubValue() const
```

AST · строки 153–165

```
155 Объявляет — UAnimSingleNodeInstance * PreviewInstance = GetPreviewInstance();
156 Если (PreviewInstance)
158   Объявляет — float CurTime = PreviewInstance->GetCurrentTime();
159   Возвращает (CurTime)
161 Иначе
163   Возвращает 0.f
```

<a id="sym-1071277"></a>

## SAnimEditorBase::SetInputViewRange

Source/Editor/Persona/Private/SAnimEditorBase.cpp, строка 167 · function

```
void SAnimEditorBase::SetInputViewRange(float InViewMinInput,float InViewMaxInput)
```

AST · строки 167–171

```
169 Записывает в ViewMaxInput значение FMath::Min<float>(InViewMaxInput, GetSequenceLength())
170 Записывает в ViewMinInput значение FMath::Max<float>(InViewMinInput, 0.f)
```

<a id="sym-1071278"></a>

## SAnimEditorBase::GetSequenceLength

Source/Editor/Persona/Private/SAnimEditorBase.cpp, строка 173 · function

```
float SAnimEditorBase::GetSequenceLength() const
```

AST · строки 173–186

```
175 Если (UAnimSequenceBase* AnimSeqBase = Cast<UAnimSequenceBase>(GetEditorObject()))
177   Возвращает AnimSeqBase->GetPlayLength()
179 Иначе
179   Если (UBlendSpace* BlendSpaceBase = Cast<UBlendSpace>(GetEditorObject()))
182     Возвращает 1.0f
185 Возвращает 0.f
```

<a id="sym-1071279"></a>

## SAnimEditorBase::SLATE_BEGIN_ARGS

Source/Editor/Persona/Private/SAnimEditorBase.h, строка 37 · function

```
SAnimEditorBase::SLATE_BEGIN_ARGS(SAnimEditorBase)
```

AST · строки 37–40

```
38 Инициализирует — : _DisplayAnimTimeline(true) , _DisplayAnimScrubBar(false)
40 Пустое тело функции.
```

<a id="sym-1071280"></a>

## SAnimEditorBase::SLATE_EVENT

Source/Editor/Persona/Private/SAnimEditorBase.h, строка 42 · prototype

```
SAnimEditorBase::SLATE_EVENT(FOnObjectsSelected,OnObjectsSelected)
```

[Одноимённые определения макроса](macros.md#macro-1810)

<a id="sym-1071281"></a>

## SAnimEditorBase::GetViewMinInput

Source/Editor/Persona/Private/SAnimEditorBase.h, строка 57 · function

```
float SAnimEditorBase::GetViewMinInput() const
```

AST · строки 57–57

```
57 Возвращает ViewMinInput
```

<a id="sym-1071282"></a>

## SAnimEditorBase::GetViewMaxInput

Source/Editor/Persona/Private/SAnimEditorBase.h, строка 58 · function

```
float SAnimEditorBase::GetViewMaxInput() const
```

AST · строки 58–58

```
58 Возвращает ViewMaxInput
```

<a id="sym-1071283"></a>

## SAnimEditorBase::GetMinInput

Source/Editor/Persona/Private/SAnimEditorBase.h, строка 61 · function

```
float SAnimEditorBase::GetMinInput() const
```

AST · строки 61–61

```
61 Возвращает 0.f
```

<a id="sym-1071284"></a>

## SAnimEditorBase::GetMaxInput

Source/Editor/Persona/Private/SAnimEditorBase.h, строка 62 · function

```
float SAnimEditorBase::GetMaxInput() const
```

Возвращает результат GetSequenceLength без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 62–62

```
62 Возвращает GetSequenceLength()
```

<a id="sym-1071285"></a>

## SAnimEditorBase::SetInputViewRange

Source/Editor/Persona/Private/SAnimEditorBase.h, строка 64 · prototype

```
void SAnimEditorBase::SetInputViewRange(float InViewMinInput,float InViewMaxInput)
```

[Разбор связанной реализации](symbols-1072.md#sym-1071277)

<a id="sym-1071286"></a>

## SAnimEditorBase::ScrollInputViewRange

Source/Editor/Persona/Private/SAnimEditorBase.h, строка 67 · prototype

```
void SAnimEditorBase::ScrollInputViewRange(float ScreenDelta,FVector2D ScreenViewSize)
```

Комментарий исходника

```
Scrolls the input view based on the supplied ScreenDelta
```

<a id="sym-1071287"></a>

## SAnimEditorBase::OnSelectionChanged

Source/Editor/Persona/Private/SAnimEditorBase.h, строка 70 · prototype

```
void SAnimEditorBase::OnSelectionChanged(const TArray<UObject * > & SelectedItems)
```

[Разбор связанной реализации](symbols-1072.md#sym-1071274)

Комментарий исходника

```
Delegate when selection changed *
```

<a id="sym-1071288"></a>

## SAnimEditorBase::GetScrubValue

Source/Editor/Persona/Private/SAnimEditorBase.h, строка 73 · prototype

```
float SAnimEditorBase::GetScrubValue() const
```

[Разбор связанной реализации](symbols-1072.md#sym-1071276)

Комментарий исходника

```
Get Current Scrub Value *
```

<a id="sym-1071289"></a>

## SAnimEditorBase::ShowInDetailsView

Source/Editor/Persona/Private/SAnimEditorBase.h, строка 76 · prototype

```
UObject * SAnimEditorBase::ShowInDetailsView(UClass * EdClass)
```

[Разбор связанной реализации](symbols-1072.md#sym-1071271)

Комментарий исходника

```
Creates an editor object from the given type to be used in a details panel
```

<a id="sym-1071290"></a>

## SAnimEditorBase::ClearDetailsView

Source/Editor/Persona/Private/SAnimEditorBase.h, строка 79 · prototype

```
void SAnimEditorBase::ClearDetailsView()
```

[Разбор связанной реализации](symbols-1072.md#sym-1071272)

Комментарий исходника

```
Clears the detail view of whatever we displayed last
```

<a id="sym-1071291"></a>

## SAnimEditorBase::AddReferencedObjects

Source/Editor/Persona/Private/SAnimEditorBase.h, строка 82 · prototype

```
void SAnimEditorBase::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-1072.md#sym-1071270)

Комментарий исходника

```
FGCObject interface start
```

<a id="sym-1071292"></a>

## SAnimEditorBase::GetReferencerName

Source/Editor/Persona/Private/SAnimEditorBase.h, строка 83 · function

```
FString SAnimEditorBase::GetReferencerName() const
```

Возвращает результат TEXT с аргументами "SAnimEditorBase". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 83–86

```
85 Возвращает TEXT("SAnimEditorBase")
```

<a id="sym-1071293"></a>

## SAnimEditorBase::CreateDocumentAnchor

Source/Editor/Persona/Private/SAnimEditorBase.h, строка 90 · prototype

```
TSharedRef<SWidget> SAnimEditorBase::CreateDocumentAnchor()
```

[Разбор связанной реализации](symbols-1072.md#sym-1071267)

Комментарий исходника

```
Creates a anchor widget for each animation editor type
```

<a id="sym-1071294"></a>

## SAnimEditorBase::GetPreviewScene

Source/Editor/Persona/Private/SAnimEditorBase.h, строка 96 · function

```
TSharedRef<IPersonaPreviewScene> SAnimEditorBase::GetPreviewScene() const
```

AST · строки 96–96

```
96 Возвращает PreviewScenePtr.Pin().ToSharedRef()
```

<a id="sym-1071295"></a>

## SAnimEditorBase::ConstructAnimScrubPanel

Source/Editor/Persona/Private/SAnimEditorBase.h, строка 99 · prototype

```
TSharedRef<SWidget> SAnimEditorBase::ConstructAnimScrubPanel(bool bDisplayAnimScrubBarEditing)
```

[Разбор связанной реализации](symbols-1072.md#sym-1071269)

Комментарий исходника

```
Allows derived classes to create different animation scrub panel
```

<a id="sym-1071296"></a>

## SAnimEditorBase::InitDetailsViewEditorObject

Source/Editor/Persona/Private/SAnimEditorBase.h, строка 102 · function

```
void SAnimEditorBase::InitDetailsViewEditorObject(class UEditorAnimBaseObj * EdObj)
```

Границы Ctags · строки 102–102

```
102 Пустое тело функции.
```

<a id="sym-1071297"></a>

## SAnimEditorBase::GetSequenceLength

Source/Editor/Persona/Private/SAnimEditorBase.h, строка 105 · prototype

```
float SAnimEditorBase::GetSequenceLength() const
```

[Разбор связанной реализации](symbols-1072.md#sym-1071278)

Комментарий исходника

```
Get the length of the current sequence
```

<a id="sym-1071298"></a>

## SAnimEditorBase::GetEditorObject

Source/Editor/Persona/Private/SAnimEditorBase.h, строка 108 · prototype

```
UAnimationAsset * SAnimEditorBase::GetEditorObject() const
```

Явное объявление · строки 108–108

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1071299"></a>

## SAnimEditorBase::GetEditorObjectName

Source/Editor/Persona/Private/SAnimEditorBase.h, строка 111 · prototype

```
FText SAnimEditorBase::GetEditorObjectName() const
```

[Разбор связанной реализации](symbols-1072.md#sym-1071273)

Комментарий исходника

```
Get Name of Object being edited *
```

<a id="sym-1071300"></a>

## SAnimEditorBase::GetPreviewInstance

Source/Editor/Persona/Private/SAnimEditorBase.h, строка 118 · prototype

```
class:UAnimSingleNodeInstance * SAnimEditorBase::GetPreviewInstance() const
```

[Разбор связанной реализации](symbols-1072.md#sym-1071275)

Комментарий исходника

```
To get scrub value, get preview instance *
```

<a id="sym-1071301"></a>

## SAnimEditorBase::GetPercentageInternal

Source/Editor/Persona/Private/SAnimEditorBase.h, строка 139 · prototype

```
float SAnimEditorBase::GetPercentageInternal() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1071302"></a>

## SAnimMontagePanel::Construct

Source/Editor/Persona/Private/SAnimMontagePanel.cpp, строка 39 · function

```
void SAnimMontagePanel::Construct(const FArguments & InArgs,const TSharedRef<FAnimModel_AnimMontage> & InModel)
```

AST · строки 39–87

```
41 Вызывает SAnimTrackPanel::Construct( SAnimTrackPanel::FArguments() .WidgetWidth(InArgs._WidgetWidth) .ViewInputMin(InArgs._ViewInputMin) .ViewInputMax(InArgs._ViewInputMax) .InputMin(InArgs._InputMin) .InputMax(InArgs._InputMax) .OnSetInputViewRange(InArgs._OnSetInputViewRange))
49 Записывает в WeakModel значение InModel
50 Записывает в Montage значение InArgs._Montage
51 Записывает в OnInvokeTab значение InArgs._OnInvokeTab
52 Записывает в SectionTimingNodeVisibility значение InArgs._SectionTimingNodeVisibility
53 Записывает в CurrentPreviewSlot значение 0
54 Записывает в bIsSelecting значение false
56 Вызывает InModel->OnHandleObjectsSelected().AddSP(this, &SAnimMontagePanel::HandleObjectsSelected)
58 Записывает в bChildAnimMontage значение InArgs._bChildAnimMontage
61 Записывает в CurrentPosition значение InArgs._CurrentPosition
63 Записывает в bIsActiveTimerRegistered значение false
65 Вызывает EnsureStartingSection()
66 Вызывает EnsureSlotNode()
68 Если (GEditor)
70   Вызывает GEditor->RegisterForUndo(this)
73 Операция — this->ChildSlot [ SAssignNew( PanelArea, SBorder ) .Padding(0.0f) .BorderImage( FAppStyle::GetBrush("NoBorder") ) .ColorAndOpacity( FLinearColor::White ) ]
81 Вызывает InModel->GetEditableSkeleton()->RegisterOnNotifiesChanged(FSimpleDelegate::CreateSP(this, &SAnimMontagePanel::Update))
82 Вызывает InModel->OnTracksChanged().Add(FSimpleDelegate::CreateSP(this, &SAnimMontagePanel::Update))
84 Вызывает CollapseMontage()
86 Вызывает Update()
```

<a id="sym-1071303"></a>

## SAnimMontagePanel::~SAnimMontagePanel

Source/Editor/Persona/Private/SAnimMontagePanel.cpp, строка 89 · function

```
SAnimMontagePanel::~SAnimMontagePanel()
```

AST · строки 89–95

```
91 Если (GEditor)
93   Вызывает GEditor->UnregisterForUndo(this)
```

<a id="sym-1071304"></a>

## SAnimMontagePanel::GetPreviewInstance

Source/Editor/Persona/Private/SAnimMontagePanel.cpp, строка 97 · function

```
UAnimPreviewInstance * SAnimMontagePanel::GetPreviewInstance() const
```

AST · строки 97–101

```
99 Объявляет — UDebugSkelMeshComponent* PreviewMeshComponent = WeakModel.Pin()->GetPreviewScene()->GetPreviewMeshComponent();
100 Возвращает PreviewMeshComponent && PreviewMeshComponent->IsPreviewOn()? PreviewMeshComponent->PreviewInstance : nullptr
```

<a id="sym-1071305"></a>

## SAnimMontagePanel::OnIsAnimAssetValid

Source/Editor/Persona/Private/SAnimMontagePanel.cpp, строка 103 · function

```
bool SAnimMontagePanel::OnIsAnimAssetValid(const UAnimSequenceBase * AnimSequenceBase,FText * OutReason)
```

AST · строки 103–128

```
105 Если (AnimSequenceBase)
107   Если (UAnimationSettings::Get()->bEnforceSupportedFrameRates)
109     Объявляет — const FFrameRate AssetFrameRate = AnimSequenceBase->GetSamplingFrameRate();
111     Объявляет — const UAnimMontage* AnimMontage = WeakModel.Pin()->GetAsset<UAnimMontage>();
112     Объявляет — const FFrameRate MontageFrameRate = WeakModel.Pin()->GetAsset<UAnimMontage>()->GetCommonTargetFrameRate();
113     Объявляет — const bool bContainsSegments = AnimMontage->SlotAnimTracks.Num() != 0 && AnimMontage->SlotAnimTracks[0].AnimTrack.AnimSegments.Num() != 0;
114     Если (MontageFrameRate.IsValid() && bContainsSegments && !AssetFrameRate.IsMultipleOf(MontageFrameRate) && !AssetFrameRate.IsFactorOf(MontageFrameRate))
116       Если (OutReason)
118         Записывает в *OutReason значение FText::Format(LOCTEXT("InvalidFrameRate", "Animation Asset {0} its framerate {1} is incompatible with the Anim Montage's {2}"), FText::FromString(AnimSequenceBase->GetName()), AssetFrameRate.ToPrettyText(), MontageFrameRate.ToPrettyText())
121       Возвращает false
125   Возвращает true
127 Возвращает false
```

<a id="sym-1071306"></a>

## SAnimMontagePanel::OnFindParentClassInContentBrowserClicked

Source/Editor/Persona/Private/SAnimMontagePanel.cpp, строка 130 · function

```
FReply SAnimMontagePanel::OnFindParentClassInContentBrowserClicked()
```

AST · строки 130–144

```
132 Если (Montage != nullptr)
134   Объявляет — UObject* ParentClass = Montage->ParentAsset;
135   Если (ParentClass != nullptr)
137     Объявляет — TArray< UObject* > ParentObjectList;
138     Вызывает ParentObjectList.Add(ParentClass)
139     Вызывает GEditor->SyncBrowserToObjects(ParentObjectList)
143 Возвращает FReply::Handled()
```

<a id="sym-1071307"></a>

## SAnimMontagePanel::OnEditParentClassClicked

Source/Editor/Persona/Private/SAnimMontagePanel.cpp, строка 146 · function

```
FReply SAnimMontagePanel::OnEditParentClassClicked()
```

AST · строки 146–158

```
148 Если (Montage != nullptr)
150   Объявляет — UObject* ParentClass = Montage->ParentAsset;
151   Если (ParentClass != nullptr)
153     Вызывает GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->OpenEditorForAsset(ParentClass)
157 Возвращает FReply::Handled()
```

<a id="sym-1071308"></a>

## SAnimMontagePanel::OnSetMontagePreviewSlot

Source/Editor/Persona/Private/SAnimMontagePanel.cpp, строка 160 · function

```
void SAnimMontagePanel::OnSetMontagePreviewSlot(int32 SlotIndex)
```

AST · строки 160–168

```
162 Объявляет — UAnimSingleNodeInstance * PreviewInstance = GetPreviewInstance();
163 Если (PreviewInstance && Montage->SlotAnimTracks.IsValidIndex(SlotIndex))
165   Объявляет — const FName SlotName = Montage->SlotAnimTracks[SlotIndex].SlotName;
166   Вызывает PreviewInstance->SetMontagePreviewSlot(SlotName)
```

<a id="sym-1071309"></a>

## SAnimMontagePanel::ValidIndexes

Source/Editor/Persona/Private/SAnimMontagePanel.cpp, строка 170 · function

```
bool SAnimMontagePanel::ValidIndexes(int32 AnimSlotIndex,int32 AnimSegmentIndex) const
```

AST · строки 170–173

```
172 Возвращает (Montage != nullptr && Montage->SlotAnimTracks.IsValidIndex(AnimSlotIndex) && Montage->SlotAnimTracks[AnimSlotIndex].AnimTrack.AnimSegments.IsValidIndex(AnimSegmentIndex) )
```

<a id="sym-1071310"></a>

## SAnimMontagePanel::ValidSection

Source/Editor/Persona/Private/SAnimMontagePanel.cpp, строка 175 · function

```
bool SAnimMontagePanel::ValidSection(int32 SectionIndex) const
```

AST · строки 175–178

```
177 Возвращает (Montage != nullptr && Montage->CompositeSections.IsValidIndex(SectionIndex))
```

<a id="sym-1071311"></a>

## SAnimMontagePanel::HandleNotifiesChanged

Source/Editor/Persona/Private/SAnimMontagePanel.cpp, строка 180 · function

```
void SAnimMontagePanel::HandleNotifiesChanged()
```

AST · строки 180–183

```
182 Вызывает WeakModel.Pin()->OnTracksChanged().Broadcast()
```

<a id="sym-1071312"></a>

## SAnimMontagePanel::GetSectionTime

Source/Editor/Persona/Private/SAnimMontagePanel.cpp, строка 186 · function

```
bool SAnimMontagePanel::GetSectionTime(int32 SectionIndex,float & OutTime) const
```

AST · строки 186–195

```
188 Если (Montage != nullptr && Montage->CompositeSections.IsValidIndex(SectionIndex))
190   Записывает в OutTime значение Montage->CompositeSections[SectionIndex].GetTime()
191   Возвращает true
194 Возвращает false
```

<a id="sym-1071313"></a>

## SAnimMontagePanel::GetSectionNames

Source/Editor/Persona/Private/SAnimMontagePanel.cpp, строка 197 · function

```
TArray<FString> SAnimMontagePanel::GetSectionNames() const
```

AST · строки 197–208

```
199 Объявляет — TArray<FString> Names;
200 Если (Montage != nullptr)
202   Цикл — for( int32 I=0; I < Montage->CompositeSections.Num(); I++)
204     Вызывает Names.Add(Montage->CompositeSections[I].SectionName.ToString())
207 Возвращает Names
```

<a id="sym-1071314"></a>

## SAnimMontagePanel::GetSectionStartTimes

Source/Editor/Persona/Private/SAnimMontagePanel.cpp, строка 210 · function

```
TArray<float> SAnimMontagePanel::GetSectionStartTimes() const
```

AST · строки 210–221

```
212 Объявляет — TArray<float> Times;
213 Если (Montage != nullptr)
215   Цикл — for( int32 I=0; I < Montage->CompositeSections.Num(); I++)
217     Вызывает Times.Add(Montage->CompositeSections[I].GetTime())
220 Возвращает Times
```

<a id="sym-1071315"></a>

## SAnimMontagePanel::GetMarkerBarInformation

Source/Editor/Persona/Private/SAnimMontagePanel.cpp, строка 223 · function

```
TArray<FTrackMarkerBar> SAnimMontagePanel::GetMarkerBarInformation() const
```

AST · строки 223–237

```
225 Объявляет — TArray<FTrackMarkerBar> MarkerBars;
226 Если (Montage != nullptr)
228   Цикл — for( int32 I=0; I < Montage->CompositeSections.Num(); I++)
230     Объявляет — FTrackMarkerBar Bar;
231     Записывает в Bar.Time значение Montage->CompositeSections[I].GetTime()
232     Записывает в Bar.DrawColour значение FLinearColor(0.f,1.f,0.f)
233     Вызывает MarkerBars.Add(Bar)
236 Возвращает MarkerBars
```

<a id="sym-1071316"></a>

## SAnimMontagePanel::GetAnimSegmentStartTimes

Source/Editor/Persona/Private/SAnimMontagePanel.cpp, строка 239 · function

```
TArray<float> SAnimMontagePanel::GetAnimSegmentStartTimes() const
```

AST · строки 239–253

```
241 Объявляет — TArray<float> Times;
242 Если (Montage != nullptr)
244   Цикл — for ( int32 i=0; i < Montage->SlotAnimTracks.Num(); i++)
246     Цикл — for (int32 j=0; j < Montage->SlotAnimTracks[i].AnimTrack.AnimSegments.Num(); j++)
248       Вызывает Times.Add( Montage->SlotAnimTracks[i].AnimTrack.AnimSegments[j].StartPos )
252 Возвращает Times
```

<a id="sym-1071317"></a>

## SAnimMontagePanel::PreAnimUpdate

Source/Editor/Persona/Private/SAnimMontagePanel.cpp, строка 255 · function

```
void SAnimMontagePanel::PreAnimUpdate()
```

Передаёт управление Montage->Modify без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 255–258

```
257 Вызывает Montage->Modify()
```

<a id="sym-1071318"></a>

## SAnimMontagePanel::OnMontageModified

Source/Editor/Persona/Private/SAnimMontagePanel.cpp, строка 260 · function

```
void SAnimMontagePanel::OnMontageModified()
```

AST · строки 260–264

```
262 Вызывает Montage->PostEditChange()
263 Вызывает Montage->MarkPackageDirty()
```

<a id="sym-1071319"></a>

## SAnimMontagePanel::PostAnimUpdate

Source/Editor/Persona/Private/SAnimMontagePanel.cpp, строка 266 · function

```
void SAnimMontagePanel::PostAnimUpdate()
```

AST · строки 266–270

```
268 Вызывает SortAndUpdateMontage()
269 Вызывает OnMontageModified()
```

<a id="sym-1071320"></a>

## SAnimMontagePanel::IsDiffererentFromParent

Source/Editor/Persona/Private/SAnimMontagePanel.cpp, строка 272 · function

```
bool SAnimMontagePanel::IsDiffererentFromParent(FName SlotName,int32 SegmentIdx,const FAnimSegment & Segment)
```

AST · строки 272–293

```
275 Если (Montage && ensureAlways(Montage->ParentAsset))
278   Объявляет — UAnimMontage* ParentMontage = Cast<UAnimMontage>(Montage->ParentAsset);
279   Если (ParentMontage->IsValidSlot(SlotName))
281     Объявляет — const FAnimTrack* ParentTrack = ParentMontage->GetAnimationData(SlotName);
283     Если (ParentTrack && ParentTrack->AnimSegments.IsValidIndex(SegmentIdx))
285       Объявляет — UAnimSequenceBase* SourceAsset = ParentTrack->AnimSegments[SegmentIdx].GetAnimReference();
286       Возвращает (SourceAsset != Segment.GetAnimReference())
292 Возвращает true
```

<a id="sym-1071321"></a>

## SAnimMontagePanel::ReplaceAnimationMapping

Source/Editor/Persona/Private/SAnimMontagePanel.cpp, строка 295 · function

```
void SAnimMontagePanel::ReplaceAnimationMapping(FName SlotName,int32 SegmentIdx,UAnimSequenceBase * OldSequenceBase,UAnimSequenceBase * NewSequenceBase)
```

AST · строки 295–321

```
298 Если (Montage && ensureAlways(Montage->ParentAsset))
301   Объявляет — UAnimMontage* ParentMontage = Cast<UAnimMontage>(Montage->ParentAsset);
302   Если (ParentMontage->IsValidSlot(SlotName))
304     Объявляет — const FAnimTrack* ParentTrack = ParentMontage->GetAnimationData(SlotName);
306     Если (ParentTrack && ParentTrack->AnimSegments.IsValidIndex(SegmentIdx))
308       Объявляет — UAnimSequenceBase* SourceAsset = ParentTrack->AnimSegments[SegmentIdx].GetAnimReference();
309       Если (Montage->RemapAsset(SourceAsset, NewSequenceBase))
312         Завершает вызов без значения
320 Вызывает FMessageDialog::Open(EAppMsgType::Ok, LOCTEXT("FailedToRemap", "Make sure the target animation is valid. If source is additive, target animation has to be additive also."))
```

<a id="sym-1071322"></a>

## SAnimMontagePanel::RebuildMontagePanel

Source/Editor/Persona/Private/SAnimMontagePanel.cpp, строка 323 · function

```
void SAnimMontagePanel::RebuildMontagePanel(bool bNotifyAsset)
```

AST · строки 323–332

```
325 Вызывает SortAndUpdateMontage()
326 Вызывает WeakModel.Pin()->OnSectionsChanged.Execute()
328 Если (bNotifyAsset)
330   Вызывает OnMontageModified()
```

<a id="sym-1071323"></a>

## SAnimMontagePanel::CollapseMontage

Source/Editor/Persona/Private/SAnimMontagePanel.cpp, строка 336 · function

```
void SAnimMontagePanel::CollapseMontage()
```

AST · строки 336–351

```
338 Если (Montage==nullptr)
340   Завершает вызов без значения
343 Цикл — for (int32 i=0; i < Montage->SlotAnimTracks.Num(); i++)
345   Вызывает Montage->SlotAnimTracks[i].AnimTrack.CollapseAnimSegments()
348 Вызывает Montage->UpdateLinkableElements()
350 Вызывает WeakModel.Pin()->RecalculateSequenceLength()
```

<a id="sym-1071324"></a>

## SAnimMontagePanel::SortAndUpdateMontage

Source/Editor/Persona/Private/SAnimMontagePanel.cpp, строка 354 · function

```
void SAnimMontagePanel::SortAndUpdateMontage()
```

AST · строки 354–380

```
356 Если (Montage==nullptr)
358   Завершает вызов без значения
361 Вызывает SortAnimSegments()
363 Вызывает Montage->UpdateLinkableElements()
365 Вызывает WeakModel.Pin()->RecalculateSequenceLength()
367 Вызывает SortSections()
369 Вызывает StaticCastSharedPtr<FAnimModel_AnimMontage>(WeakModel.Pin())->RefreshNotifyTriggerOffsets()
376 Вызывает WeakModel.Pin()->RefreshTracks()
379 Вызывает RestartPreview()
```

<a id="sym-1071325"></a>

## SAnimMontagePanel::ClampToEndTime

Source/Editor/Persona/Private/SAnimMontagePanel.cpp, строка 384 · function

```
bool SAnimMontagePanel::ClampToEndTime(float NewEndTime)
```

AST · строки 384–416

```
386 Объявляет — float SequenceLength = GetSequenceLength();
388 Объявляет — bool bClampingNeeded = (SequenceLength > 0.f && NewEndTime < SequenceLength);
389 Если (bClampingNeeded)
391   Объявляет — float ratio = NewEndTime / Montage->GetPlayLength();
393   Цикл — for(int32 i=0; i < Montage->CompositeSections.Num(); i++)
395     Если (Montage->CompositeSections[i].GetTime() > NewEndTime)
397       Объявляет — float CurrentTime = Montage->CompositeSections[i].GetTime();
398       Вызывает Montage->CompositeSections[i].SetTime(CurrentTime * ratio)
402   Цикл — for(int32 i=0; i < Montage->Notifies.Num(); i++)
404     Объявляет — FAnimNotifyEvent& Notify = Montage->Notifies[i];
405     Объявляет — float NotifyTime = Notify.GetTime();
407     Если (NotifyTime >= NewEndTime)
409       Вызывает Notify.SetTime(NotifyTime * ratio)
410       Записывает в Notify.TriggerTimeOffset значение GetTriggerTimeOffsetForType(Montage->CalculateOffsetForNotify(Notify.GetTime()))
415 Возвращает bClampingNeeded
```

<a id="sym-1071326"></a>

## SAnimMontagePanel::AddNewSection

Source/Editor/Persona/Private/SAnimMontagePanel.cpp, строка 418 · function

```
void SAnimMontagePanel::AddNewSection(float StartTime,FString SectionName)
```

AST · строки 418–432

```
420 Если ( Montage != nullptr )
422   Объявляет — const FScopedTransaction Transaction( LOCTEXT("AddNewSection", "Add New Section") );
423   Вызывает Montage->Modify()
425   Если (Montage->AddAnimCompositeSection(FName(*SectionName), StartTime) != INDEX_NONE)
427     Вызывает RebuildMontagePanel()
429   Вызывает OnMontageModified()
430   Вызывает WeakModel.Pin()->OnSectionsChanged.Execute()
```

<a id="sym-1071327"></a>

## SAnimMontagePanel::RemoveSection

Source/Editor/Persona/Private/SAnimMontagePanel.cpp, строка 434 · function

```
void SAnimMontagePanel::RemoveSection(int32 SectionIndex)
```

AST · строки 434–459

```
436 Если (ValidSection(SectionIndex))
438   Объявляет — const FScopedTransaction Transaction( LOCTEXT("DeleteSection", "Delete Section") );
439   Вызывает Montage->Modify()
442   Объявляет — const FName SectionNameToRemove = Montage->CompositeSections[SectionIndex].SectionName;
443   Перебор — for (FCompositeSection& CompositeSection : Montage->CompositeSections)
445     Если (CompositeSection.NextSectionName == SectionNameToRemove)
447       Записывает в CompositeSection.NextSectionName значение NAME_None
452   Вызывает Montage->CompositeSections.RemoveAt(SectionIndex)
453   Вызывает EnsureStartingSection()
454   Вызывает OnMontageModified()
455   Вызывает WeakModel.Pin()->RefreshTracks()
456   Вызывает WeakModel.Pin()->OnSectionsChanged.Execute()
457   Вызывает RestartPreview()
```

<a id="sym-1071328"></a>

## SAnimMontagePanel::GetSectionName

Source/Editor/Persona/Private/SAnimMontagePanel.cpp, строка 461 · function

```
FString SAnimMontagePanel::GetSectionName(int32 SectionIndex) const
```

AST · строки 461–468

```
463 Если (ValidSection(SectionIndex))
465   Возвращает Montage->GetSectionName(SectionIndex).ToString()
467 Возвращает FString()
```

<a id="sym-1071329"></a>

## SAnimMontagePanel::RenameSlotNode

Source/Editor/Persona/Private/SAnimMontagePanel.cpp, строка 470 · function

```
void SAnimMontagePanel::RenameSlotNode(int32 SlotIndex,FString NewSlotName)
```

AST · строки 470–486

```
472 Если (Montage->SlotAnimTracks.IsValidIndex(SlotIndex))
474   Объявляет — FName NewName(*NewSlotName);
475   Если (Montage->SlotAnimTracks[SlotIndex].SlotName != NewName)
477     Объявляет — const FScopedTransaction Transaction( LOCTEXT("RenameSlot", "Rename Slot") );
478     Вызывает WeakModel.Pin()->GetEditableSkeleton()->RegisterSlotNode(NewName)
480     Вызывает Montage->Modify()
482     Записывает в Montage->SlotAnimTracks[SlotIndex].SlotName значение NewName
483     Вызывает OnMontageModified()
```

<a id="sym-1071330"></a>

## SAnimMontagePanel::AddNewMontageSlot

Source/Editor/Persona/Private/SAnimMontagePanel.cpp, строка 488 · function

```
void SAnimMontagePanel::AddNewMontageSlot(FName NewSlotName)
```

AST · строки 488–506

```
490 Если ( Montage != nullptr )
492   Объявляет — const FScopedTransaction Transaction( LOCTEXT("AddSlot", "Add Slot") );
494   Вызывает WeakModel.Pin()->GetEditableSkeleton()->RegisterSlotNode(NewSlotName)
496   Вызывает Montage->Modify()
498   Вызывает Montage->AddSlot(NewSlotName)
500   Вызывает OnMontageModified()
502   Вызывает Update()
504   Вызывает WeakModel.Pin()->RefreshTracks()
```

<a id="sym-1071331"></a>

## SAnimMontagePanel::GetMontageSlotName

Source/Editor/Persona/Private/SAnimMontagePanel.cpp, строка 508 · function

```
FText SAnimMontagePanel::GetMontageSlotName(int32 SlotIndex) const
```

AST · строки 508–515

```
510 Если (Montage->SlotAnimTracks.IsValidIndex(SlotIndex) && Montage->SlotAnimTracks[SlotIndex].SlotName != NAME_None)
512   Возвращает FText::FromName( Montage->SlotAnimTracks[SlotIndex].SlotName )
514 Возвращает FText::GetEmpty()
```

<a id="sym-1071332"></a>

## SAnimMontagePanel::RemoveMontageSlot

Source/Editor/Persona/Private/SAnimMontagePanel.cpp, строка 517 · function

```
void SAnimMontagePanel::RemoveMontageSlot(int32 AnimSlotIndex)
```

AST · строки 517–542

```
519 Если ( Montage != nullptr && Montage->SlotAnimTracks.IsValidIndex( AnimSlotIndex ) )
521   Объявляет — const FScopedTransaction Transaction( LOCTEXT("RemoveSlot", "Remove Slot") );
522   Вызывает Montage->Modify()
524   Вызывает Montage->SlotAnimTracks.RemoveAt(AnimSlotIndex)
525   Вызывает OnMontageModified()
526   Вызывает Update()
529   Перебор — for(FAnimNotifyEvent& Event : Montage->Notifies)
531     Вызывает Event.ConditionalRelink()
535   Перебор — for(FCompositeSection& Section : Montage->CompositeSections)
537     Вызывает Section.ConditionalRelink()
540   Вызывает WeakModel.Pin()->RefreshTracks()
```

<a id="sym-1071333"></a>

## SAnimMontagePanel::CanRemoveMontageSlot

Source/Editor/Persona/Private/SAnimMontagePanel.cpp, строка 544 · function

```
bool SAnimMontagePanel::CanRemoveMontageSlot(int32 AnimSlotIndex)
```

AST · строки 544–547

```
546 Возвращает (Montage != nullptr) && (Montage->SlotAnimTracks.Num()) > 1
```

<a id="sym-1071334"></a>

## SAnimMontagePanel::DuplicateMontageSlot

Source/Editor/Persona/Private/SAnimMontagePanel.cpp, строка 549 · function

```
void SAnimMontagePanel::DuplicateMontageSlot(int32 AnimSlotIndex)
```

AST · строки 549–565

```
551 Если (Montage != nullptr && Montage->SlotAnimTracks.IsValidIndex(AnimSlotIndex))
553   Объявляет — const FScopedTransaction Transaction(LOCTEXT("DuplicateSlot", "Duplicate Slot"));
554   Вызывает Montage->Modify()
556   Объявляет — FSlotAnimationTrack& NewTrack = Montage->AddSlot(FAnimSlotGroup::DefaultSlotName);
557   Записывает в NewTrack.AnimTrack значение Montage->SlotAnimTracks[AnimSlotIndex].AnimTrack
559   Вызывает OnMontageModified()
561   Вызывает Update()
563   Вызывает WeakModel.Pin()->RefreshTracks()
```

<a id="sym-1071335"></a>

## SAnimMontagePanel::RestartPreview

Source/Editor/Persona/Private/SAnimMontagePanel.cpp, строка 567 · function

```
void SAnimMontagePanel::RestartPreview()
```

AST · строки 567–576

```
569 Если (UDebugSkelMeshComponent* MeshComponent = WeakModel.Pin()->GetPreviewScene()->GetPreviewMeshComponent())
571   Если (UAnimPreviewInstance* Preview = MeshComponent->PreviewInstance)
573     Вызывает Preview->MontagePreview_PreviewNormal(INDEX_NONE, Preview->IsPlaying())
```

<a id="sym-1071336"></a>

## SAnimMontagePanel::RestartPreviewPlayAllSections

Source/Editor/Persona/Private/SAnimMontagePanel.cpp, строка 578 · function

```
void SAnimMontagePanel::RestartPreviewPlayAllSections()
```

AST · строки 578–587

```
580 Если (UDebugSkelMeshComponent* MeshComponent = WeakModel.Pin()->GetPreviewScene()->GetPreviewMeshComponent())
582   Если (UAnimPreviewInstance* Preview = MeshComponent->PreviewInstance)
584     Вызывает Preview->MontagePreview_PreviewAllSections(Preview->IsPlaying())
```

<a id="sym-1071337"></a>

## SAnimMontagePanel::MakeDefaultSequentialSections

Source/Editor/Persona/Private/SAnimMontagePanel.cpp, строка 589 · function

```
void SAnimMontagePanel::MakeDefaultSequentialSections()
```

AST · строки 589–598

```
591 Вызывает check( Montage != nullptr )
592 Вызывает SortSections()
593 Цикл — for(int32 SectionIdx=0; SectionIdx < Montage->CompositeSections.Num(); SectionIdx++)
595   Записывает в Montage->CompositeSections[SectionIdx].NextSectionName значение Montage->CompositeSections.IsValidIndex(SectionIdx+1) ? Montage->CompositeSections[SectionIdx+1].SectionName : NAME_None
597 Вызывает RestartPreview()
```

<a id="sym-1071338"></a>

## SAnimMontagePanel::ClearSquenceOrdering

Source/Editor/Persona/Private/SAnimMontagePanel.cpp, строка 600 · function

```
void SAnimMontagePanel::ClearSquenceOrdering()
```

AST · строки 600–609

```
602 Вызывает check( Montage != nullptr )
603 Вызывает SortSections()
604 Цикл — for(int32 SectionIdx=0; SectionIdx < Montage->CompositeSections.Num(); SectionIdx++)
606   Записывает в Montage->CompositeSections[SectionIdx].NextSectionName значение NAME_None
608 Вызывает RestartPreview()
```

<a id="sym-1071339"></a>

## SAnimMontagePanel::PostUndo

Source/Editor/Persona/Private/SAnimMontagePanel.cpp, строка 611 · function

```
void SAnimMontagePanel::PostUndo(bool bSuccess)
```

Передаёт управление PostRedoUndo без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 611–614

```
613 Вызывает PostRedoUndo()
```

<a id="sym-1071340"></a>

## SAnimMontagePanel::PostRedo

Source/Editor/Persona/Private/SAnimMontagePanel.cpp, строка 616 · function

```
void SAnimMontagePanel::PostRedo(bool bSuccess)
```

Передаёт управление PostRedoUndo без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 616–619

```
618 Вызывает PostRedoUndo()
```

<a id="sym-1071341"></a>

## SAnimMontagePanel::PostRedoUndo

Source/Editor/Persona/Private/SAnimMontagePanel.cpp, строка 621 · function

```
void SAnimMontagePanel::PostRedoUndo()
```

AST · строки 621–638

```
625 Объявляет — UAnimPreviewInstance* Preview = nullptr;
626 Если (UDebugSkelMeshComponent* MeshComponent = WeakModel.Pin()->GetPreviewScene()->GetPreviewMeshComponent())
628   Записывает в Preview значение MeshComponent->PreviewInstance
630 Объявляет — const float PrevTime = Preview ? Preview->GetCurrentTime() : 0.0f;
632 Вызывает RebuildMontagePanel()
634 Если (Preview)
636   Вызывает Preview->SetPosition(PrevTime, false)
```

<a id="sym-1071342"></a>

## SAnimMontagePanel::Update

Source/Editor/Persona/Private/SAnimMontagePanel.cpp, строка 640 · function

```
void SAnimMontagePanel::Update()
```

AST · строки 640–753

```
642 Если ( Montage != nullptr )
644   Записывает в CurrentPreviewSlot значение FMath::Clamp(CurrentPreviewSlot, 0, Montage->SlotAnimTracks.Num() - 1)
645   Вызывает OnSetMontagePreviewSlot(CurrentPreviewSlot)
647   Объявляет — int32 ColorIdx=0;
649   Объявляет — const FSlateColor GreenAccent = FAppStyle::Get().GetSlateColor("Colors.AccentGreen");
650   Объявляет — FLinearColor NodeColor = GreenAccent.GetSpecifiedColor();
652   Объявляет — const FSlateColor OrangeAccent = FAppStyle::Get().GetSlateColor("Colors.AccentOrange");
653   Объявляет — FLinearColor OutOfDateNodeColor = OrangeAccent.GetSpecifiedColor();
655   Объявляет — TSharedPtr<SVerticalBox> MontageSlots;
656   Вызывает PanelArea->SetContent( SAssignNew( MontageSlots, SVerticalBox ) )
660   Вызывает MontageSlots->ClearChildren()
662   Вызывает RefreshTimingNodes()
668   Объявляет — int32 NumAnimTracks = Montage->SlotAnimTracks.Num();
670   Вызывает SlotNameComboBoxes.Empty(NumAnimTracks)
671   Вызывает SlotNameComboSelectedNames.Empty(NumAnimTracks)
672   Вызывает SlotWarningImages.Empty(NumAnimTracks)
673   Вызывает SlotNameComboBoxes.AddZeroed(NumAnimTracks)
674   Вызывает SlotNameComboSelectedNames.AddZeroed(NumAnimTracks)
675   Вызывает SlotWarningImages.AddZeroed(NumAnimTracks)
677   Вызывает RefreshComboLists()
678   Вызывает check(SlotNameComboBoxes.Num() == NumAnimTracks)
679   Вызывает check(SlotNameComboSelectedNames.Num() == NumAnimTracks)
681   Цикл — for (int32 SlotAnimIdx = 0; SlotAnimIdx < NumAnimTracks; SlotAnimIdx++)
683     Объявляет — int32 FoundIndex = SlotNameList.Find(SlotNameComboSelectedNames[SlotAnimIdx]);
684     Объявляет — TSharedPtr<FString> ComboItem = SlotNameComboListItems[FoundIndex];
686     Если (bChildAnimMontage)
688       Операция — MontageSlots->AddSlot() .AutoHeight() .VAlign(VAlign_Center) [ SNew(SAnimSegmentsPanel) .AnimTrack(&Montage->SlotAnimTracks[SlotAnimIdx].AnimTrack) .SlotName(Montage->SlotAnimTracks[SlotAnimIdx].SlotName) .NodeSelectionSet(&SelectionSet) .ViewInputMin(ViewInputMin) .ViewInputMax(ViewInputMax) .bChildAnimMontage(bChildAnimMontage) .OnGetNodeColor_Lambda([NodeColor, OutOfDateNodeColor](const FAnimSegment& InSegment) { if (InSegment.IsPlayLengthOutOfDate()) { return OutOfDateNodeColor; } return NodeColor; }) .OnPreAnimUpdate(this, &SAnimMontagePanel::PreAnimUpdate) .OnPostAnimUpdate(this, &SAnimMontagePanel::PostAnimUpdate) .OnAnimReplaceMapping(this, &SAnimMontagePanel::ReplaceAnimationMapping) .OnDiffFromParentAsset(this, &SAnimMontagePanel::IsDiffererentFromParent) .TrackMaxValue(this, &SAnimMontagePanel::GetSequenceLength) .TrackNumDiscreteValues(Montage->GetNumberOfSampledKeys()) .OnIsAnimAssetValid(this, &SAnimMontagePanel::OnIsAnimAssetValid) ]
718     Иначе
720       Операция — MontageSlots->AddSlot() .AutoHeight() .VAlign(VAlign_Center) [ SNew(SAnimSegmentsPanel) .AnimTrack(&Montage->SlotAnimTracks[SlotAnimIdx].AnimTrack) .SlotName(Montage->SlotAnimTracks[SlotAnimIdx].SlotName) .NodeSelectionSet(&SelectionSet) .ViewInputMin(ViewInputMin) .ViewInputMax(ViewInputMax) .bChildAnimMontage(bChildAnimMontage) .OnGetNodeColor_Lambda([NodeColor, OutOfDateNodeColor](const FAnimSegment& InSegment) { if (InSegment.IsPlayLengthOutOfDate()) { return OutOfDateNodeColor; } return NodeColor; }) .TrackMaxValue(this, &SAnimMontagePanel::GetSequenceLength) .TrackNumDiscreteValues(Montage->GetNumberOfSampledKeys()) .OnAnimSegmentNodeClicked(this, &SAnimMontagePanel::ShowSegmentInDetailsView, SlotAnimIdx) .OnPreAnimUpdate(this, &SAnimMontagePanel::PreAnimUpdate) .OnPostAnimUpdate(this, &SAnimMontagePanel::PostAnimUpdate) .OnAnimSegmentRemoved(this, &SAnimMontagePanel::OnAnimSegmentRemoved, SlotAnimIdx) .OnTrackRightClickContextMenu(this, &SAnimMontagePanel::SummonTrackContextMenu, static_cast<int>(SlotAnimIdx)) .OnIsAnimAssetValid(this, &SAnimMontagePanel::OnIsAnimAssetValid) ]
```

<a id="sym-1071343"></a>

## SAnimMontagePanel::Update::__anon87d3a0100102

Source/Editor/Persona/Private/SAnimMontagePanel.cpp, строка 700 · function

```
SAnimMontagePanel::Update::__anon87d3a0100102(const FAnimSegment& InSegment)
```

Лямбда AST · строки 700–707

```
699 Захват лямбды — [NodeColor, OutOfDateNodeColor]
701 Если (InSegment.IsPlayLengthOutOfDate())
703   Возвращает OutOfDateNodeColor
706 Возвращает NodeColor
```

<a id="sym-1071344"></a>

## SAnimMontagePanel::Update::__anon87d3a0100202

Source/Editor/Persona/Private/SAnimMontagePanel.cpp, строка 732 · function

```
SAnimMontagePanel::Update::__anon87d3a0100202(const FAnimSegment& InSegment)
```

Лямбда AST · строки 732–739

```
731 Захват лямбды — [NodeColor, OutOfDateNodeColor]
733 Если (InSegment.IsPlayLengthOutOfDate())
735   Возвращает OutOfDateNodeColor
738 Возвращает NodeColor
```

<a id="sym-1071345"></a>

## SAnimMontagePanel::OnMouseButtonDown

Source/Editor/Persona/Private/SAnimMontagePanel.cpp, строка 755 · function

```
FReply SAnimMontagePanel::OnMouseButtonDown(const FGeometry & InMyGeometry,const FPointerEvent & InMouseEvent)
```

AST · строки 755–762

```
757 Объявляет — FReply Reply = SAnimTrackPanel::OnMouseButtonDown( InMyGeometry, InMouseEvent );
759 Вызывает ClearSelected()
761 Возвращает Reply
```

<a id="sym-1071346"></a>

## SAnimMontagePanel::SummonTrackContextMenu

Source/Editor/Persona/Private/SAnimMontagePanel.cpp, строка 764 · function

```
void SAnimMontagePanel::SummonTrackContextMenu(FMenuBuilder & MenuBuilder,float DataPosX,int32 SectionIndex,int32 AnimSlotIndex)
```

AST · строки 764–813

```
766 Объявляет — FUIAction UIAction;
769 Вызывает MenuBuilder.BeginSection("AnimMontageSections", LOCTEXT("Sections", "Sections"))
772 Вызывает UIAction.ExecuteAction.BindRaw(this, &SAnimMontagePanel::OnNewSectionClicked, static_cast<float>(DataPosX))
773 Вызывает UIAction.CanExecuteAction.BindRaw(this, &SAnimMontagePanel::CanAddNewSection)
774 Вызывает MenuBuilder.AddMenuEntry(LOCTEXT("NewMontageSection", "New Montage Section"), LOCTEXT("NewMontageSectionToolTip", "Adds a new Montage Section"), FSlateIcon(), UIAction)
775 Вызывает UIAction.CanExecuteAction.Unbind()
777 Вызывает MenuBuilder.EndSection()
780 Вызывает MenuBuilder.BeginSection("AnimMontageSlots", LOCTEXT("Slots", "Slots") )
782 Вызывает MenuBuilder.AddSubMenu( LOCTEXT("NewSlot", "New Slot"), LOCTEXT("NewSlotToolTip", "Adds a new Slot"), FNewMenuDelegate::CreateSP(this, &SAnimMontagePanel::BuildNewSlotMenu) )
788 Если (AnimSlotIndex != INDEX_NONE)
790   Вызывает UIAction.ExecuteAction.BindRaw(this, &SAnimMontagePanel::RemoveMontageSlot, AnimSlotIndex)
791   Вызывает UIAction.CanExecuteAction.BindRaw(this, &SAnimMontagePanel::CanRemoveMontageSlot, AnimSlotIndex)
792   Вызывает MenuBuilder.AddMenuEntry(LOCTEXT("DeleteSlot", "Delete Slot"), LOCTEXT("DeleteSlotToolTip", "Deletes Slot"), FSlateIcon(), UIAction)
793   Вызывает UIAction.CanExecuteAction.Unbind()
795   Вызывает UIAction.ExecuteAction.BindRaw(this, &SAnimMontagePanel::DuplicateMontageSlot, AnimSlotIndex)
796   Вызывает MenuBuilder.AddMenuEntry(LOCTEXT("DuplicateSlot", "Duplicate Slot"), LOCTEXT("DuplicateSlotToolTip", "Duplicates the slected slot"), FSlateIcon(), UIAction)
799 Вызывает MenuBuilder.EndSection()
801 Вызывает MenuBuilder.BeginSection("AnimMontageElementBulkActions", LOCTEXT("BulkLinkActions", "Bulk Link Actions"))
803 Вызывает MenuBuilder.AddSubMenu(LOCTEXT("SetElementLink_SubMenu", "Set Elements to..."), LOCTEXT("SetElementLink_TooTip", "Sets all montage elements (Sections, Notifies) to a chosen link type."), FNewMenuDelegate::CreateSP(this, &SAnimMontagePanel::FillElementSubMenuForTimes))
805 Если (Montage->SlotAnimTracks.Num() > 1)
807   Вызывает MenuBuilder.AddSubMenu(LOCTEXT("SetToSlotMenu", "Link all Elements to Slot..."), LOCTEXT("SetToSlotMenuToolTip", "Link all elements to a selected slot"), FNewMenuDelegate::CreateSP(this, &SAnimMontagePanel::FillSlotSubMenu))
810 Вызывает MenuBuilder.EndSection()
812 Вызывает LastContextHeading.Empty()
```

<a id="sym-1071347"></a>

## SAnimMontagePanel::FillElementSubMenuForTimes

Source/Editor/Persona/Private/SAnimMontagePanel.cpp, строка 815 · function

```
void SAnimMontagePanel::FillElementSubMenuForTimes(FMenuBuilder & MenuBuilder)
```

AST · строки 815–820

```
817 Вызывает MenuBuilder.AddMenuEntry(LOCTEXT("SubLinkAbs", "Absolute"), LOCTEXT("SubLinkAbsTooltip", "Set all elements to absolute link"), FSlateIcon(), FUIAction(FExecuteAction::CreateSP(this, &SAnimMontagePanel::OnSetElementsToLinkMode, EAnimLinkMethod::Absolute)))
818 Вызывает MenuBuilder.AddMenuEntry(LOCTEXT("SubLinkRel", "Relative"), LOCTEXT("SubLinkRelTooltip", "Set all elements to relative link"), FSlateIcon(), FUIAction(FExecuteAction::CreateSP(this, &SAnimMontagePanel::OnSetElementsToLinkMode, EAnimLinkMethod::Relative)))
819 Вызывает MenuBuilder.AddMenuEntry(LOCTEXT("SubLinkPro", "Proportional"), LOCTEXT("SubLinkProTooltip", "Set all elements to proportional link"), FSlateIcon(), FUIAction(FExecuteAction::CreateSP(this, &SAnimMontagePanel::OnSetElementsToLinkMode, EAnimLinkMethod::Proportional)))
```

<a id="sym-1071348"></a>

## SAnimMontagePanel::FillSlotSubMenu

Source/Editor/Persona/Private/SAnimMontagePanel.cpp, строка 822 · function

```
void SAnimMontagePanel::FillSlotSubMenu(FMenuBuilder & Menubuilder)
```

AST · строки 822–829

```
824 Цикл — for(int32 SlotIdx = 0 ; SlotIdx < Montage->SlotAnimTracks.Num() ; ++SlotIdx)
826   Объявляет — FSlotAnimationTrack& Slot = Montage->SlotAnimTracks[SlotIdx];
827   Вызывает Menubuilder.AddMenuEntry(FText::Format(LOCTEXT("SubSlotMenuNameEntry", "{SlotName}"), FText::FromString(Slot.SlotName.ToString())), LOCTEXT("SubSlotEntry", "Set to link to this slot"), FSlateIcon(), FUIAction(FExecuteAction::CreateSP(this, &SAnimMontagePanel::OnSetElementsToSlot, SlotIdx)))
```

<a id="sym-1071349"></a>

## SAnimMontagePanel::BuildNewSlotMenu

Source/Editor/Persona/Private/SAnimMontagePanel.cpp, строка 833 · function

```
void SAnimMontagePanel::BuildNewSlotMenu(FMenuBuilder & InMenuBuilder)
```

AST · строки 833–866

```
835 Объявляет — USkeleton* Skeleton = Montage->GetSkeleton();
836 Объявляет — FName CurrentSlotGroupName = FAnimSlotGroup::DefaultGroupName;
837 Если (Montage->SlotAnimTracks.Num() > 0)
839   Объявляет — FName CurrentSlotName = Montage->SlotAnimTracks[0].SlotName;
840   Записывает в CurrentSlotGroupName значение Skeleton->GetSlotGroupName(CurrentSlotName)
843 Если (FAnimSlotGroup* SlotGroup = Skeleton->FindAnimSlotGroup(CurrentSlotGroupName))
845   Вызывает InMenuBuilder.BeginSection("AnimMontageAvailableAddSlots", FText::FromString(SlotGroup->GroupName.ToString()))
847   Перебор — for (const FName& SlotName : SlotGroup->SlotNames)
849     Объявляет — FText SlotItemText = FText::FromString(*SlotName.ToString());
851     Объявляет — FText Tooltip = CanCreateNewSlot(SlotName) ? FText::Format(LOCTEXT("SlotTooltipFormat", "Add new Slot '{0}'"), SlotItemText) : FText::Format(LOCTEXT("SlotUnavailableTooltipFormat", "Slot '{0}' already has a track in this Montage"), SlotItemText);
854     Вызывает InMenuBuilder.AddMenuEntry( SlotItemText, Tooltip, FSlateIcon(), FUIAction( FExecuteAction::CreateSP(this, &SAnimMontagePanel::AddNewMontageSlot, SlotName), FCanExecuteAction::CreateSP(this, &SAnimMontagePanel::CanCreateNewSlot, SlotName) ))
864   Вызывает InMenuBuilder.EndSection()
```

<a id="sym-1071350"></a>

## SAnimMontagePanel::CanCreateNewSlot

Source/Editor/Persona/Private/SAnimMontagePanel.cpp, строка 868 · function

```
bool SAnimMontagePanel::CanCreateNewSlot(FName InName) const
```

AST · строки 868–879

```
870 Перебор — for (auto &Track : Montage->SlotAnimTracks)
872   Если (Track.SlotName == InName)
874     Возвращает false
878 Возвращает true
```

<a id="sym-1071351"></a>

## SAnimMontagePanel::CreateNewSlot

Source/Editor/Persona/Private/SAnimMontagePanel.cpp, строка 881 · function

```
void SAnimMontagePanel::CreateNewSlot(const FText & NewSlotName,ETextCommit::Type CommitInfo)
```

AST · строки 881–889

```
883 Если (CommitInfo == ETextCommit::OnEnter)
885   Вызывает AddNewMontageSlot(*NewSlotName.ToString())
888 Вызывает FSlateApplication::Get().DismissAllMenus()
```

<a id="sym-1071352"></a>

## SAnimMontagePanel::OnNewSectionClicked

Source/Editor/Persona/Private/SAnimMontagePanel.cpp, строка 892 · function

```
void SAnimMontagePanel::OnNewSectionClicked(float DataPosX)
```

AST · строки 892–909

```
895 Объявляет — TSharedRef<STextEntryPopup> TextEntry = SNew(STextEntryPopup) .Label( LOCTEXT("NewSectionNameLabel", "Section Name") ) .OnTextCommitted( this, &SAnimMontagePanel::CreateNewSection, DataPosX );
902 Вызывает FSlateApplication::Get().PushMenu( AsShared(), // Menu being summoned from a menu that is closing: Parent widget should be k2 not the menu thats open or it will be closed when the menu is dismissed FWidgetPath(), TextEntry, FSlateApplication::Get().GetCursorPos(), FPopupTransitionEffect( FPopupTransitionEffect::TypeInPopup ) )
```

<a id="sym-1071353"></a>

## SAnimMontagePanel::CanAddNewSection

Source/Editor/Persona/Private/SAnimMontagePanel.cpp, строка 911 · function

```
bool SAnimMontagePanel::CanAddNewSection()
```

AST · строки 911–915

```
914 Возвращает Montage && Montage->GetPlayLength() > 0.0f
```

<a id="sym-1071354"></a>

## SAnimMontagePanel::CreateNewSection

Source/Editor/Persona/Private/SAnimMontagePanel.cpp, строка 917 · function

```
void SAnimMontagePanel::CreateNewSection(const FText & NewSectionName,ETextCommit::Type CommitInfo,float StartTime)
```

AST · строки 917–924

```
919 Если (CommitInfo == ETextCommit::OnEnter)
921   Вызывает AddNewSection(StartTime,NewSectionName.ToString())
923 Вызывает FSlateApplication::Get().DismissAllMenus()
```

<a id="sym-1071355"></a>

## SAnimMontagePanel::ShowSegmentInDetailsView

Source/Editor/Persona/Private/SAnimMontagePanel.cpp, строка 926 · function

```
void SAnimMontagePanel::ShowSegmentInDetailsView(int32 AnimSegmentIndex,int32 AnimSlotIndex)
```

AST · строки 926–939

```
928 Если (!bIsSelecting)
930   Объявляет — TGuardValue<bool> GuardValue(bIsSelecting, true);
932   Объявляет — UEditorAnimSegment *Obj = Cast<UEditorAnimSegment>(WeakModel.Pin()->ShowInDetailsView(UEditorAnimSegment::StaticClass()));
933   Если (Obj != nullptr)
935     Вызывает Obj->InitFromAnim(Montage, FOnAnimObjectChange::CreateSP(this, &SAnimMontagePanel::OnMontageChange))
936     Вызывает Obj->InitAnimSegment(AnimSlotIndex,AnimSegmentIndex)
```

<a id="sym-1071356"></a>

## SAnimMontagePanel::TriggerRebuildMontagePanel

Source/Editor/Persona/Private/SAnimMontagePanel.cpp, строка 941 · function

```
EActiveTimerReturnType SAnimMontagePanel::TriggerRebuildMontagePanel(double InCurrentTime,float InDeltaTime)
```

AST · строки 941–947

```
943 Вызывает RebuildMontagePanel()
945 Записывает в bIsActiveTimerRegistered значение false
946 Возвращает EActiveTimerReturnType::Stop
```

<a id="sym-1071357"></a>

## SAnimMontagePanel::OnMontageChange

Source/Editor/Persona/Private/SAnimMontagePanel.cpp, строка 949 · function

```
void SAnimMontagePanel::OnMontageChange(UObject * EditorAnimBaseObj,bool bRebuild)
```

AST · строки 949–974

```
951 Если ( Montage != nullptr )
953   Объявляет — float PreviousSeqLength = GetSequenceLength();
955   Если (bRebuild && !bIsActiveTimerRegistered)
957     Записывает в bIsActiveTimerRegistered значение true
958     Вызывает RegisterActiveTimer(0.f, FWidgetActiveTimerDelegate::CreateSP(this, &SAnimMontagePanel::TriggerRebuildMontagePanel))
960   Иначе
962     Вызывает CollapseMontage()
966   Если (GetSequenceLength() != PreviousSeqLength)
969     Вызывает RestartPreview()
972   Вызывает OnMontageModified()
```

<a id="sym-1071358"></a>

## SAnimMontagePanel::ClearSelected

Source/Editor/Persona/Private/SAnimMontagePanel.cpp, строка 976 · function

```
void SAnimMontagePanel::ClearSelected()
```

AST · строки 976–985

```
978 Если (!bIsSelecting)
980   Объявляет — TGuardValue<bool> GuardValue(bIsSelecting, true);
982   Вызывает SelectionSet.Empty()
983   Вызывает WeakModel.Pin()->ClearDetailsView()
```

<a id="sym-1071359"></a>

## SAnimMontagePanel::OnSlotNameChanged

Source/Editor/Persona/Private/SAnimMontagePanel.cpp, строка 987 · function

```
void SAnimMontagePanel::OnSlotNameChanged(TSharedPtr<FString> NewSelection,ESelectInfo::Type SelectInfo,int32 AnimSlotIndex)
```

AST · строки 987–1012

```
990 Если (SelectInfo != ESelectInfo::Direct)
992   Объявляет — int32 ItemIndex = SlotNameComboListItems.Find(NewSelection);
993   Если (ItemIndex != INDEX_NONE)
995     Объявляет — FName NewSlotName = SlotNameList[ItemIndex];
997     Записывает в SlotNameComboSelectedNames[AnimSlotIndex] значение NewSlotName
998     Если (SlotNameComboBoxes[AnimSlotIndex].IsValid())
1000       Вызывает SlotNameComboBoxes[AnimSlotIndex]->SetToolTipText(FText::FromString(*NewSelection))
1003     Если (Montage->GetSkeleton()->ContainsSlotName(NewSlotName))
1005       Вызывает RenameSlotNode(AnimSlotIndex, NewSlotName.ToString())
1009     Вызывает ClearSelected()
```

<a id="sym-1071360"></a>

## SAnimMontagePanel::IsSlotPreviewed

Source/Editor/Persona/Private/SAnimMontagePanel.cpp, строка 1014 · function

```
bool SAnimMontagePanel::IsSlotPreviewed(int32 SlotIndex) const
```

AST · строки 1014–1017

```
1016 Возвращает (SlotIndex == CurrentPreviewSlot)
```

<a id="sym-1071361"></a>

## SAnimMontagePanel::OnSlotPreviewedChanged

Source/Editor/Persona/Private/SAnimMontagePanel.cpp, строка 1019 · function

```
void SAnimMontagePanel::OnSlotPreviewedChanged(int32 SlotIndex)
```

AST · строки 1019–1023

```
1021 Записывает в CurrentPreviewSlot значение SlotIndex
1022 Вызывает OnSetMontagePreviewSlot(CurrentPreviewSlot)
```

<a id="sym-1071362"></a>

## SAnimMontagePanel::OnSlotListOpening

Source/Editor/Persona/Private/SAnimMontagePanel.cpp, строка 1025 · function

```
void SAnimMontagePanel::OnSlotListOpening(int32 AnimSlotIndex)
```

Передаёт управление RefreshComboLists с аргументами true. Сам вызов записан как отдельная инструкция.

AST · строки 1025–1029

```
1028 Вызывает RefreshComboLists(true)
```

<a id="sym-1071363"></a>

## SAnimMontagePanel::OnOpenAnimSlotManager

Source/Editor/Persona/Private/SAnimMontagePanel.cpp, строка 1031 · function

```
void SAnimMontagePanel::OnOpenAnimSlotManager()
```

Передаёт управление OnInvokeTab.ExecuteIfBound с аргументами FPersonaTabs::SkeletonSlotNamesID. Сам вызов записан как отдельная инструкция.

AST · строки 1031–1034

```
1033 Вызывает OnInvokeTab.ExecuteIfBound(FPersonaTabs::SkeletonSlotNamesID)
```

<a id="sym-1071364"></a>

## SAnimMontagePanel::RefreshComboLists

Source/Editor/Persona/Private/SAnimMontagePanel.cpp, строка 1036 · function

```
void SAnimMontagePanel::RefreshComboLists(bool bOnlyRefreshIfDifferent)
```

AST · строки 1036–1095

```
1039 Объявляет — int32 NumAnimTracks = Montage->SlotAnimTracks.Num();
1040 Цикл — for (int32 TrackIndex = 0; TrackIndex < NumAnimTracks; TrackIndex++)
1042   Объявляет — FName TrackSlotName = Montage->SlotAnimTracks[TrackIndex].SlotName;
1043   Вызывает WeakModel.Pin()->GetEditableSkeleton()->RegisterSlotNode(TrackSlotName)
1044   Записывает в SlotNameComboSelectedNames[TrackIndex] значение TrackSlotName
1049 Объявляет — TArray<TSharedPtr<FString>> NewSlotNameComboListItems;
1050 Объявляет — TArray<FName> NewSlotNameList;
1052 Объявляет — bool bIsSlotNameListDifferent = false;
1054 Объявляет — const TArray<FAnimSlotGroup>& SlotGroups = Montage->GetSkeleton()->GetSlotGroups();
1055 Перебор — for (auto SlotGroup : SlotGroups)
1057   Объявляет — int32 Index = 0;
1058   Перебор — for (auto SlotName : SlotGroup.SlotNames)
1060     Вызывает NewSlotNameList.Add(SlotName)
1062     Объявляет — FString ComboItemString = FString::Printf(TEXT("%s.%s"), *SlotGroup.GroupName.ToString(), *SlotName.ToString());
1063     Вызывает NewSlotNameComboListItems.Add(MakeShareable(new FString(ComboItemString)))
1065     Записывает в bIsSlotNameListDifferent значение bIsSlotNameListDifferent || (!SlotNameComboListItems.IsValidIndex(Index) || (SlotNameComboListItems[Index] != NewSlotNameComboListItems[Index]))
1066     Операция — Index++
1071 Если (bIsSlotNameListDifferent || !bOnlyRefreshIfDifferent || (NewSlotNameComboListItems.Num() == 0))
1073   Записывает в SlotNameComboListItems значение NewSlotNameComboListItems
1074   Записывает в SlotNameList значение NewSlotNameList
1077   Цикл — for (int32 TrackIndex = 0; TrackIndex < NumAnimTracks; TrackIndex++)
1079     Если (SlotNameComboBoxes[TrackIndex].IsValid())
1081       Объявляет — FName SelectedSlotName = SlotNameComboSelectedNames[TrackIndex];
1082       Если (Montage->GetSkeleton()->ContainsSlotName(SelectedSlotName))
1084         Объявляет — int32 FoundIndex = SlotNameList.Find(SelectedSlotName);
1085         Объявляет — TSharedPtr<FString> ComboItem = SlotNameComboListItems[FoundIndex];
1087         Вызывает SlotNameComboBoxes[TrackIndex]->SetSelectedItem(ComboItem)
1088         Вызывает SlotNameComboBoxes[TrackIndex]->SetToolTipText(FText::FromString(*ComboItem))
1090       Вызывает SlotNameComboBoxes[TrackIndex]->RefreshOptions()
```

<a id="sym-1071365"></a>

## SAnimMontagePanel::OnSetElementsToLinkMode

Source/Editor/Persona/Private/SAnimMontagePanel.cpp, строка 1097 · function

```
void SAnimMontagePanel::OnSetElementsToLinkMode(EAnimLinkMethod::Type NewLinkMethod)
```

AST · строки 1097–1119

```
1099 Объявляет — TArray<FAnimLinkableElement*> Elements;
1100 Вызывает CollectLinkableElements(Elements)
1102 Перебор — for(FAnimLinkableElement* Element : Elements)
1104   Вызывает Element->ChangeLinkMethod(NewLinkMethod)
1108 Перебор — for(FAnimNotifyEvent& Notify : Montage->Notifies)
1110   Если (Notify.GetDuration() > 0.0f)
1113     Если (Notify.GetLinkMethod() != Notify.EndLink.GetLinkMethod())
1115       Вызывает Notify.EndLink.ChangeLinkMethod(Notify.GetLinkMethod())
```

<a id="sym-1071366"></a>

## SAnimMontagePanel::OnSetElementsToSlot

Source/Editor/Persona/Private/SAnimMontagePanel.cpp, строка 1121 · function

```
void SAnimMontagePanel::OnSetElementsToSlot(int32 SlotIndex)
```

AST · строки 1121–1143

```
1123 Объявляет — TArray<FAnimLinkableElement*> Elements;
1124 Вызывает CollectLinkableElements(Elements)
1126 Перебор — for(FAnimLinkableElement* Element : Elements)
1128   Вызывает Element->ChangeSlotIndex(SlotIndex)
1132 Перебор — for(FAnimNotifyEvent& Notify : Montage->Notifies)
1134   Если (Notify.GetDuration() > 0.0f)
1137     Если (Notify.GetSlotIndex() != Notify.EndLink.GetSlotIndex())
1139       Вызывает Notify.EndLink.ChangeSlotIndex(Notify.GetSlotIndex())
```

<a id="sym-1071367"></a>

## SAnimMontagePanel::CollectLinkableElements

Source/Editor/Persona/Private/SAnimMontagePanel.cpp, строка 1145 · function

```
void SAnimMontagePanel::CollectLinkableElements(TArray<FAnimLinkableElement * > & Elements)
```

AST · строки 1145–1158

```
1147 Перебор — for(auto& Composite : Montage->CompositeSections)
1149   Объявляет — FAnimLinkableElement* Element = &Composite;
1150   Вызывает Elements.Add(Element)
1153 Перебор — for(auto& Notify : Montage->Notifies)
1155   Объявляет — FAnimLinkableElement* Element = &Notify;
1156   Вызывает Elements.Add(Element)
```

<a id="sym-1071368"></a>

## SAnimMontagePanel::OnAnimSegmentRemoved

Source/Editor/Persona/Private/SAnimMontagePanel.cpp, строка 1160 · function

```
void SAnimMontagePanel::OnAnimSegmentRemoved(int32 SegmentIndex,int32 SlotIndex)
```

AST · строки 1160–1189

```
1162 Объявляет — TArray<FAnimLinkableElement*> LinkableElements;
1163 Вызывает CollectLinkableElements(LinkableElements)
1165 Перебор — for(FAnimNotifyEvent& Notify : Montage->Notifies)
1167   Если (Notify.NotifyStateClass)
1169     Вызывает LinkableElements.Add(&Notify.EndLink)
1175 Перебор — for(FAnimLinkableElement* Element : LinkableElements)
1177   Если (Element->GetSlotIndex() == SlotIndex)
1179     Если (Element->GetSegmentIndex() == SegmentIndex)
1181       Вызывает Element->Clear()
1183     Иначе
1183       Если (Element->GetSegmentIndex() > SegmentIndex)
1185         Вызывает Element->SetSegmentIndex(Element->GetSegmentIndex() - 1)
```

<a id="sym-1071369"></a>

## SAnimMontagePanel::GetSequenceLength

Source/Editor/Persona/Private/SAnimMontagePanel.cpp, строка 1191 · function

```
float SAnimMontagePanel::GetSequenceLength() const
```

AST · строки 1191–1198

```
1193 Если (Montage != nullptr)
1195   Возвращает Montage->GetPlayLength()
1197 Возвращает 0.0f
```

<a id="sym-1071370"></a>

## SAnimMontagePanel::RefreshTimingNodes

Source/Editor/Persona/Private/SAnimMontagePanel.cpp, строка 1200 · function

```
void SAnimMontagePanel::RefreshTimingNodes()
```

AST · строки 1200–1231

```
1202 Если (SectionNameTrack.IsValid())
1205   Вызывает SectionNameTrack->ClearTrack()
1207   Объявляет — TArray<TSharedPtr<FTimingRelevantElementBase>> TimingElements;
1208   Объявляет — TArray<TSharedRef<SAnimTimingNode>> SectionTimingNodes;
1209   Вызывает SAnimTimingPanel::GetTimingRelevantElements(Montage, TimingElements)
1210   Цикл — for(int32 Idx = 0 ; Idx < TimingElements.Num() ; ++Idx)
1212     Объявляет — TSharedPtr<FTimingRelevantElementBase>& Element = TimingElements[Idx];
1213     Если (Element->GetType() == ENotifyTimingElementType::Section)
1215       Объявляет — TSharedRef<SAnimTimingTrackNode> Node = SNew(SAnimTimingTrackNode) .ViewInputMin(ViewInputMin) .ViewInputMax(ViewInputMax) .DataStartPos(Element->GetElementTime()) .Element(Element) .bUseTooltip(true);
1222       Вызывает Node->SetVisibility(SectionTimingNodeVisibility)
1224       Вызывает SectionNameTrack->AddTrackNode ( Node )
```

<a id="sym-1071371"></a>

## SAnimMontagePanel::SortSections

Source/Editor/Persona/Private/SAnimMontagePanel.cpp, строка 1233 · function

```
void SAnimMontagePanel::SortSections()
```

AST · строки 1233–1236

```
1235 Вызывает StaticCastSharedPtr<FAnimModel_AnimMontage>(WeakModel.Pin())->SortSections()
```

<a id="sym-1071372"></a>

## SAnimMontagePanel::EnsureStartingSection

Source/Editor/Persona/Private/SAnimMontagePanel.cpp, строка 1238 · function

```
void SAnimMontagePanel::EnsureStartingSection()
```

AST · строки 1238–1241

```
1240 Вызывает StaticCastSharedPtr<FAnimModel_AnimMontage>(WeakModel.Pin())->EnsureStartingSection()
```

<a id="sym-1071373"></a>

## SAnimMontagePanel::EnsureSlotNode

Source/Editor/Persona/Private/SAnimMontagePanel.cpp, строка 1243 · function

```
void SAnimMontagePanel::EnsureSlotNode()
```

AST · строки 1243–1250

```
1245 Если (Montage && Montage->SlotAnimTracks.Num() == 0)
1247   Вызывает AddNewMontageSlot(FAnimSlotGroup::DefaultSlotName)
1248   Вызывает OnMontageModified()
```

<a id="sym-1071374"></a>

## SAnimMontagePanel::SortAnimSegments

Source/Editor/Persona/Private/SAnimMontagePanel.cpp, строка 1252 · function

```
void SAnimMontagePanel::SortAnimSegments()
```

AST · строки 1252–1258

```
1254 Цикл — for (int32 I=0; I < Montage->SlotAnimTracks.Num(); I++)
1256   Вызывает Montage->SlotAnimTracks[I].AnimTrack.SortAnimSegments()
```

<a id="sym-1071375"></a>

## SAnimMontagePanel::HandleObjectsSelected

Source/Editor/Persona/Private/SAnimMontagePanel.cpp, строка 1260 · function

```
void SAnimMontagePanel::HandleObjectsSelected(const TArray<UObject * > & InObjects)
```

AST · строки 1260–1266

```
1262 Если (!bIsSelecting)
1264   Вызывает ClearSelected()
```

<a id="sym-1071376"></a>

## SAnimMontagePanel::SetSectionTime

Source/Editor/Persona/Private/SAnimMontagePanel.cpp, строка 1268 · function

```
void SAnimMontagePanel::SetSectionTime(int32 SectionIndex,float NewTime)
```

AST · строки 1268–1281

```
1270 Если (Montage && Montage->CompositeSections.IsValidIndex(SectionIndex))
1272   Объявляет — const FScopedTransaction Transaction(LOCTEXT("EditSection", "Edit Section Start Time"));
1273   Вызывает Montage->Modify()
1275   Объявляет — FCompositeSection& Section = Montage->CompositeSections[SectionIndex];
1276   Вызывает Section.SetTime(NewTime)
1277   Вызывает Section.Link(Montage, NewTime)
1279   Вызывает SortAndUpdateMontage()
```

<a id="sym-1071377"></a>

## SAnimMontagePanel::SLATE_BEGIN_ARGS

Source/Editor/Persona/Private/SAnimMontagePanel.h, строка 43 · function

```
SAnimMontagePanel::SLATE_BEGIN_ARGS(SAnimMontagePanel)
```

AST · строки 43–55

```
44 Инициализирует — : _Montage() , _CurrentPosition() , _ViewInputMin() , _ViewInputMax() , _InputMin() , _InputMax() , _OnSetInputViewRange() , _OnGetScrubValue() , _OnMontageChange() , _OnInvokeTab() , _bChildAnimMontage(false)
55 Пустое тело функции.
```

<a id="sym-1071378"></a>

## SAnimMontagePanel::SLATE_ARGUMENT

Source/Editor/Persona/Private/SAnimMontagePanel.h, строка 57 · prototype

```
SAnimMontagePanel::SLATE_ARGUMENT(class UAnimMontage *,Montage)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-1071379"></a>

## SAnimMontagePanel::Construct

Source/Editor/Persona/Private/SAnimMontagePanel.h, строка 75 · prototype

```
void SAnimMontagePanel::Construct(const FArguments & InArgs,const TSharedRef<FAnimModel_AnimMontage> & InModel)
```

[Разбор связанной реализации](symbols-1072.md#sym-1071302)

<a id="sym-1071380"></a>

## SAnimMontagePanel::OnSetMontagePreviewSlot

Source/Editor/Persona/Private/SAnimMontagePanel.h, строка 78 · prototype

```
void SAnimMontagePanel::OnSetMontagePreviewSlot(int32 SlotIndex)
```

[Разбор связанной реализации](symbols-1072.md#sym-1071308)

Комментарий исходника

```
Handler for when the preview slot is changed
```

<a id="sym-1071381"></a>

## SAnimMontagePanel::OnMouseButtonDown

Source/Editor/Persona/Private/SAnimMontagePanel.h, строка 81 · prototype

```
FReply SAnimMontagePanel::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1072.md#sym-1071345)

Комментарий исходника

```
SWidget interface
```

<a id="sym-1071382"></a>

## SAnimMontagePanel::RestartPreview

Source/Editor/Persona/Private/SAnimMontagePanel.h, строка 83 · prototype

```
void SAnimMontagePanel::RestartPreview()
```

[Разбор связанной реализации](symbols-1072.md#sym-1071335)

<a id="sym-1071383"></a>

## SAnimMontagePanel::RestartPreviewFromSection

Source/Editor/Persona/Private/SAnimMontagePanel.h, строка 84 · prototype

```
void SAnimMontagePanel::RestartPreviewFromSection(int32 FromSectionIdx=INDEX_NONE)
```

Реализация для этой записи пока не установлена.

<a id="sym-1071384"></a>

## SAnimMontagePanel::RestartPreviewPlayAllSections

Source/Editor/Persona/Private/SAnimMontagePanel.h, строка 85 · prototype

```
void SAnimMontagePanel::RestartPreviewPlayAllSections()
```

[Разбор связанной реализации](symbols-1072.md#sym-1071336)

<a id="sym-1071385"></a>

## SAnimMontagePanel::Update

Source/Editor/Persona/Private/SAnimMontagePanel.h, строка 88 · prototype

```
void SAnimMontagePanel::Update()
```

[Разбор связанной реализации](symbols-1072.md#sym-1071342)

Комментарий исходника

```
This is the main function that creates the UI widgets for the montage tool.
```

<a id="sym-1071386"></a>

## SAnimMontagePanel::SummonTrackContextMenu

Source/Editor/Persona/Private/SAnimMontagePanel.h, строка 91 · prototype

```
void SAnimMontagePanel::SummonTrackContextMenu(FMenuBuilder & MenuBuilder,float DataPosX,int32 SectionIndex,int32 AnimSlotIndex)
```

[Разбор связанной реализации](symbols-1072.md#sym-1071346)

Комментарий исходника

```
Functions used as delegates that build the context menus for the montage tracks
```

<a id="sym-1071387"></a>

## SAnimMontagePanel::SummonSectionContextMenu

Source/Editor/Persona/Private/SAnimMontagePanel.h, строка 92 · prototype

```
void SAnimMontagePanel::SummonSectionContextMenu(FMenuBuilder & MenuBuilder,int32 SectionIndex)
```

Реализация для этой записи пока не установлена.

<a id="sym-1071388"></a>

## SAnimMontagePanel::FillElementSubMenuForTimes

Source/Editor/Persona/Private/SAnimMontagePanel.h, строка 93 · prototype

```
void SAnimMontagePanel::FillElementSubMenuForTimes(FMenuBuilder & MenuBuilder)
```

[Разбор связанной реализации](symbols-1072.md#sym-1071347)

<a id="sym-1071389"></a>

## SAnimMontagePanel::FillSlotSubMenu

Source/Editor/Persona/Private/SAnimMontagePanel.h, строка 94 · prototype

```
void SAnimMontagePanel::FillSlotSubMenu(FMenuBuilder & Menubuilder)
```

[Разбор связанной реализации](symbols-1072.md#sym-1071348)

<a id="sym-1071390"></a>

## SAnimMontagePanel::BuildNewSlotMenu

Source/Editor/Persona/Private/SAnimMontagePanel.h, строка 96 · prototype

```
void SAnimMontagePanel::BuildNewSlotMenu(FMenuBuilder & InMenuBuilder)
```

[Разбор связанной реализации](symbols-1072.md#sym-1071349)

<a id="sym-1071391"></a>

## SAnimMontagePanel::CreateNewSlot

Source/Editor/Persona/Private/SAnimMontagePanel.h, строка 97 · prototype

```
void SAnimMontagePanel::CreateNewSlot(FName InName)
```

Реализация для этой записи пока не установлена.

<a id="sym-1071392"></a>

## SAnimMontagePanel::CanCreateNewSlot

Source/Editor/Persona/Private/SAnimMontagePanel.h, строка 98 · prototype

```
bool SAnimMontagePanel::CanCreateNewSlot(FName InName) const
```

[Разбор связанной реализации](symbols-1072.md#sym-1071350)

<a id="sym-1071393"></a>

## SAnimMontagePanel::OnNewSectionClicked

Source/Editor/Persona/Private/SAnimMontagePanel.h, строка 100 · prototype

```
void SAnimMontagePanel::OnNewSectionClicked(float DataPosX)
```

[Разбор связанной реализации](symbols-1072.md#sym-1071352)

<a id="sym-1071394"></a>

## SAnimMontagePanel::CanAddNewSection

Source/Editor/Persona/Private/SAnimMontagePanel.h, строка 101 · prototype

```
bool SAnimMontagePanel::CanAddNewSection()
```

[Разбор связанной реализации](symbols-1072.md#sym-1071353)

<a id="sym-1071395"></a>

## SAnimMontagePanel::ShowSegmentInDetailsView

Source/Editor/Persona/Private/SAnimMontagePanel.h, строка 103 · prototype

```
void SAnimMontagePanel::ShowSegmentInDetailsView(int32 AnimSegmentIndex,int32 AnimSlotIndex)
```

[Разбор связанной реализации](symbols-1072.md#sym-1071355)

<a id="sym-1071396"></a>

## SAnimMontagePanel::ShowSectionInDetailsView

Source/Editor/Persona/Private/SAnimMontagePanel.h, строка 104 · prototype

```
void SAnimMontagePanel::ShowSectionInDetailsView(int32 SectionIndex)
```

Реализация для этой записи пока не установлена.

<a id="sym-1071397"></a>

## SAnimMontagePanel::ClearSelected

Source/Editor/Persona/Private/SAnimMontagePanel.h, строка 106 · prototype

```
void SAnimMontagePanel::ClearSelected()
```

[Разбор связанной реализации](symbols-1072.md#sym-1071358)

<a id="sym-1071398"></a>

## SAnimMontagePanel::CheckSlotName

Source/Editor/Persona/Private/SAnimMontagePanel.h, строка 109 · prototype

```
void SAnimMontagePanel::CheckSlotName(const FText & SlotName,int32 SlotNodeIndex,bool bShouldCheckCollapsed=false) const
```

Комментарий исходника

```
helper method to check whether the slot name is empty or not. If empty, shows an error message to provide a valid name
```

<a id="sym-1071399"></a>

## SAnimMontagePanel::OnSlotNameChanged

Source/Editor/Persona/Private/SAnimMontagePanel.h, строка 112 · prototype

```
void SAnimMontagePanel::OnSlotNameChanged(const FText & NewText,int32 SlotNodeIndex)
```

Комментарий исходника

```
check the slot name whether valid or not while the user is typing
```

<a id="sym-1071400"></a>

## SAnimMontagePanel::GetMontageSlotName

Source/Editor/Persona/Private/SAnimMontagePanel.h, строка 115 · prototype

```
FText SAnimMontagePanel::GetMontageSlotName(int32 SlotIndex) const
```

[Разбор связанной реализации](symbols-1072.md#sym-1071331)

Комментарий исходника

```
get slot name from a montage editor and check the slot name whether valid or not
```

<a id="sym-1071401"></a>

## SAnimMontagePanel::IsSlotPreviewed

Source/Editor/Persona/Private/SAnimMontagePanel.h, строка 118 · prototype

```
bool SAnimMontagePanel::IsSlotPreviewed(int32 SlotIndex) const
```

[Разбор связанной реализации](symbols-1072.md#sym-1071360)

Комментарий исходника

```
Handlers for preview slot checkbox UI
```

<a id="sym-1071402"></a>

## SAnimMontagePanel::OnSlotPreviewedChanged

Source/Editor/Persona/Private/SAnimMontagePanel.h, строка 119 · prototype

```
void SAnimMontagePanel::OnSlotPreviewedChanged(int32 SlotIndex)
```

[Разбор связанной реализации](symbols-1072.md#sym-1071361)

<a id="sym-1071403"></a>

## SAnimMontagePanel::OnSetElementsToLinkMode

Source/Editor/Persona/Private/SAnimMontagePanel.h, строка 122 · prototype

```
void SAnimMontagePanel::OnSetElementsToLinkMode(EAnimLinkMethod::Type NewLinkMethod)
```

[Разбор связанной реализации](symbols-1072.md#sym-1071365)

Комментарий исходника

```
Context menu callback to set all elements in the montage to a given link method
```

<a id="sym-1071404"></a>

## SAnimMontagePanel::CollectLinkableElements

Source/Editor/Persona/Private/SAnimMontagePanel.h, строка 125 · prototype

```
void SAnimMontagePanel::CollectLinkableElements(TArray<FAnimLinkableElement * > & Elements)
```

[Разбор связанной реализации](symbols-1072.md#sym-1071367)

Комментарий исходника

```
Fills the given array with all linkable elements in the montage
```

<a id="sym-1071405"></a>

## SAnimMontagePanel::OnSetElementsToSlot

Source/Editor/Persona/Private/SAnimMontagePanel.h, строка 128 · prototype

```
void SAnimMontagePanel::OnSetElementsToSlot(int32 SlotIndex)
```

[Разбор связанной реализации](symbols-1072.md#sym-1071366)

Комментарий исходника

```
Context menu callback to set all elements in the montage to a given slot
```

<a id="sym-1071406"></a>

## SAnimMontagePanel::RefreshTimingNodes

Source/Editor/Persona/Private/SAnimMontagePanel.h, строка 131 · prototype

```
void SAnimMontagePanel::RefreshTimingNodes()
```

[Разбор связанной реализации](symbols-1072.md#sym-1071370)

Комментарий исходника

```
Clears the name track of timing nodes and rebuilds them
```

<a id="sym-1071407"></a>

## SAnimMontagePanel::SortSections

Source/Editor/Persona/Private/SAnimMontagePanel.h, строка 134 · prototype

```
void SAnimMontagePanel::SortSections()
```

[Разбор связанной реализации](symbols-1072.md#sym-1071371)

Комментарий исходника

```
Sort Composite Sections by Start Time
```

<a id="sym-1071408"></a>

## SAnimMontagePanel::EnsureStartingSection

Source/Editor/Persona/Private/SAnimMontagePanel.h, строка 137 · prototype

```
void SAnimMontagePanel::EnsureStartingSection()
```

[Разбор связанной реализации](symbols-1072.md#sym-1071372)

Комментарий исходника

```
Ensure there is at least one section in the montage and that the first section starts at T=0.f
```

<a id="sym-1071409"></a>

## SAnimMontagePanel::EnsureSlotNode

Source/Editor/Persona/Private/SAnimMontagePanel.h, строка 140 · prototype

```
void SAnimMontagePanel::EnsureSlotNode()
```

[Разбор связанной реализации](symbols-1072.md#sym-1071373)

Комментарий исходника

```
Ensure there is at least one slot node track
```

<a id="sym-1071410"></a>

## SAnimMontagePanel::SortAnimSegments

Source/Editor/Persona/Private/SAnimMontagePanel.h, строка 143 · prototype

```
void SAnimMontagePanel::SortAnimSegments()
```

[Разбор связанной реализации](symbols-1072.md#sym-1071374)

Комментарий исходника

```
Sort Segments by starting time
```

<a id="sym-1071411"></a>

## SAnimMontagePanel::SortAndUpdateMontage

Source/Editor/Persona/Private/SAnimMontagePanel.h, строка 145 · prototype

```
void SAnimMontagePanel::SortAndUpdateMontage()
```

[Разбор связанной реализации](symbols-1072.md#sym-1071324)

<a id="sym-1071412"></a>

## SAnimMontagePanel::CollapseMontage

Source/Editor/Persona/Private/SAnimMontagePanel.h, строка 146 · prototype

```
void SAnimMontagePanel::CollapseMontage()
```

[Разбор связанной реализации](symbols-1072.md#sym-1071323)

<a id="sym-1071413"></a>

## SAnimMontagePanel::ClampToEndTime

Source/Editor/Persona/Private/SAnimMontagePanel.h, строка 148 · prototype

```
bool SAnimMontagePanel::ClampToEndTime(float NewEndTime)
```

[Разбор связанной реализации](symbols-1072.md#sym-1071325)

<a id="sym-1071414"></a>

## SAnimMontagePanel::PostUndo

Source/Editor/Persona/Private/SAnimMontagePanel.h, строка 151 · prototype

```
void SAnimMontagePanel::PostUndo(bool bSuccess)
```

[Разбор связанной реализации](symbols-1072.md#sym-1071339)

Комментарий исходника

```
FEditorUndoClient interface
```

<a id="sym-1071415"></a>

## SAnimMontagePanel::PostRedo

Source/Editor/Persona/Private/SAnimMontagePanel.h, строка 152 · prototype

```
void SAnimMontagePanel::PostRedo(bool bSuccess)
```

[Разбор связанной реализации](symbols-1072.md#sym-1071340)

<a id="sym-1071416"></a>

## SAnimMontagePanel::PostRedoUndo

Source/Editor/Persona/Private/SAnimMontagePanel.h, строка 154 · prototype

```
void SAnimMontagePanel::PostRedoUndo()
```

[Разбор связанной реализации](symbols-1072.md#sym-1071341)

<a id="sym-1071417"></a>

## SAnimMontagePanel::GetSectionTime

Source/Editor/Persona/Private/SAnimMontagePanel.h, строка 156 · prototype

```
bool SAnimMontagePanel::GetSectionTime(int32 SectionIndex,float & OutTime) const
```

[Разбор связанной реализации](symbols-1072.md#sym-1071312)

<a id="sym-1071418"></a>

## SAnimMontagePanel::ValidIndexes

Source/Editor/Persona/Private/SAnimMontagePanel.h, строка 158 · prototype

```
bool SAnimMontagePanel::ValidIndexes(int32 AnimSlotIndex,int32 AnimSegmentIndex) const
```

[Разбор связанной реализации](symbols-1072.md#sym-1071309)

<a id="sym-1071419"></a>

## SAnimMontagePanel::ValidSection

Source/Editor/Persona/Private/SAnimMontagePanel.h, строка 159 · prototype

```
bool SAnimMontagePanel::ValidSection(int32 SectionIndex) const
```

[Разбор связанной реализации](symbols-1072.md#sym-1071310)

<a id="sym-1071420"></a>

## SAnimMontagePanel::RefreshNotifyTriggerOffsets

Source/Editor/Persona/Private/SAnimMontagePanel.h, строка 162 · prototype

```
void SAnimMontagePanel::RefreshNotifyTriggerOffsets()
```

Комментарий исходника

```
Updates Notify trigger offsets to take into account current montage state
```

<a id="sym-1071421"></a>

## SAnimMontagePanel::HandleNotifiesChanged

Source/Editor/Persona/Private/SAnimMontagePanel.h, строка 165 · prototype

```
void SAnimMontagePanel::HandleNotifiesChanged()
```

[Разбор связанной реализации](symbols-1072.md#sym-1071311)

Комментарий исходника

```
Handle notifies changing, so we rebuild timing
```

<a id="sym-1071422"></a>

## SAnimMontagePanel::TriggerRebuildMontagePanel

Source/Editor/Persona/Private/SAnimMontagePanel.h, строка 168 · prototype

```
EActiveTimerReturnType SAnimMontagePanel::TriggerRebuildMontagePanel(double InCurrentTime,float InDeltaTime)
```

[Разбор связанной реализации](symbols-1072.md#sym-1071356)

Комментарий исходника

```
One-off active timer to trigger a montage panel rebuild
```

<a id="sym-1071423"></a>

## SAnimMontagePanel::RebuildMontagePanel

Source/Editor/Persona/Private/SAnimMontagePanel.h, строка 171 · prototype

```
void SAnimMontagePanel::RebuildMontagePanel(bool bNotifyAsset=true)
```

[Разбор связанной реализации](symbols-1072.md#sym-1071322)

Комментарий исходника

```
Rebuilds the montage panel
```

<a id="sym-1071424"></a>

## SAnimMontagePanel::GetPreviewInstance

Source/Editor/Persona/Private/SAnimMontagePanel.h, строка 173 · prototype

```
UAnimPreviewInstance * SAnimMontagePanel::GetPreviewInstance() const
```

[Разбор связанной реализации](symbols-1072.md#sym-1071304)

<a id="sym-1071425"></a>

## SAnimMontagePanel::OnIsAnimAssetValid

Source/Editor/Persona/Private/SAnimMontagePanel.h, строка 175 · prototype

```
bool SAnimMontagePanel::OnIsAnimAssetValid(const UAnimSequenceBase * AnimSequenceBase,FText * OutReason)
```

[Разбор связанной реализации](symbols-1072.md#sym-1071305)

<a id="sym-1071426"></a>

## SAnimMontagePanel::OnMontageChange

Source/Editor/Persona/Private/SAnimMontagePanel.h, строка 179 · prototype

```
void SAnimMontagePanel::OnMontageChange(class UObject * EditorAnimBaseObj,bool Rebuild)
```

[Разбор связанной реализации](symbols-1072.md#sym-1071357)

Комментарий исходника

```
These are meant to be callbacks used by the montage editing UI widgets
```

<a id="sym-1071427"></a>

## SAnimMontagePanel::SetSectionTime

Source/Editor/Persona/Private/SAnimMontagePanel.h, строка 181 · prototype

```
void SAnimMontagePanel::SetSectionTime(int32 SectionIndex,float NewTime)
```

[Разбор связанной реализации](symbols-1072.md#sym-1071376)

<a id="sym-1071428"></a>

## SAnimMontagePanel::GetSectionStartTimes

Source/Editor/Persona/Private/SAnimMontagePanel.h, строка 183 · prototype

```
TArray<float> SAnimMontagePanel::GetSectionStartTimes() const
```

[Разбор связанной реализации](symbols-1072.md#sym-1071314)

<a id="sym-1071429"></a>

## SAnimMontagePanel::GetMarkerBarInformation

Source/Editor/Persona/Private/SAnimMontagePanel.h, строка 184 · prototype

```
TArray<FTrackMarkerBar> SAnimMontagePanel::GetMarkerBarInformation() const
```

[Разбор связанной реализации](symbols-1072.md#sym-1071315)

<a id="sym-1071430"></a>

## SAnimMontagePanel::GetSectionNames

Source/Editor/Persona/Private/SAnimMontagePanel.h, строка 185 · prototype

```
TArray<FString> SAnimMontagePanel::GetSectionNames() const
```

[Разбор связанной реализации](symbols-1072.md#sym-1071313)

<a id="sym-1071431"></a>

## SAnimMontagePanel::GetAnimSegmentStartTimes

Source/Editor/Persona/Private/SAnimMontagePanel.h, строка 186 · prototype

```
TArray<float> SAnimMontagePanel::GetAnimSegmentStartTimes() const
```

[Разбор связанной реализации](symbols-1072.md#sym-1071316)

<a id="sym-1071432"></a>

## SAnimMontagePanel::AddNewSection

Source/Editor/Persona/Private/SAnimMontagePanel.h, строка 188 · prototype

```
void SAnimMontagePanel::AddNewSection(float StartTime,FString SectionName)
```

[Разбор связанной реализации](symbols-1072.md#sym-1071326)

<a id="sym-1071433"></a>

## SAnimMontagePanel::RemoveSection

Source/Editor/Persona/Private/SAnimMontagePanel.h, строка 189 · prototype

```
void SAnimMontagePanel::RemoveSection(int32 SectionIndex)
```

[Разбор связанной реализации](symbols-1072.md#sym-1071327)

<a id="sym-1071434"></a>

## SAnimMontagePanel::GetSectionName

Source/Editor/Persona/Private/SAnimMontagePanel.h, строка 190 · prototype

```
FString SAnimMontagePanel::GetSectionName(int32 SectionIndex) const
```

[Разбор связанной реализации](symbols-1072.md#sym-1071328)

<a id="sym-1071435"></a>

## SAnimMontagePanel::RenameSlotNode

Source/Editor/Persona/Private/SAnimMontagePanel.h, строка 192 · prototype

```
void SAnimMontagePanel::RenameSlotNode(int32 SlotIndex,FString NewSlotName)
```

[Разбор связанной реализации](symbols-1072.md#sym-1071329)

<a id="sym-1071436"></a>

## SAnimMontagePanel::AddNewMontageSlot

Source/Editor/Persona/Private/SAnimMontagePanel.h, строка 195 · prototype

```
void SAnimMontagePanel::AddNewMontageSlot(FName NewSlotName)
```

[Разбор связанной реализации](symbols-1072.md#sym-1071330)

Комментарий исходника

```
UI Slot Action handlers
```

<a id="sym-1071437"></a>

## SAnimMontagePanel::RemoveMontageSlot

Source/Editor/Persona/Private/SAnimMontagePanel.h, строка 196 · prototype

```
void SAnimMontagePanel::RemoveMontageSlot(int32 AnimSlotIndex)
```

[Разбор связанной реализации](symbols-1072.md#sym-1071332)

<a id="sym-1071438"></a>

## SAnimMontagePanel::CanRemoveMontageSlot

Source/Editor/Persona/Private/SAnimMontagePanel.h, строка 197 · prototype

```
bool SAnimMontagePanel::CanRemoveMontageSlot(int32 AnimSlotIndex)
```

[Разбор связанной реализации](symbols-1072.md#sym-1071333)

<a id="sym-1071439"></a>

## SAnimMontagePanel::DuplicateMontageSlot

Source/Editor/Persona/Private/SAnimMontagePanel.h, строка 198 · prototype

```
void SAnimMontagePanel::DuplicateMontageSlot(int32 AnimSlotIndex)
```

[Разбор связанной реализации](symbols-1072.md#sym-1071334)

<a id="sym-1071440"></a>

## SAnimMontagePanel::MakeDefaultSequentialSections

Source/Editor/Persona/Private/SAnimMontagePanel.h, строка 200 · prototype

```
void SAnimMontagePanel::MakeDefaultSequentialSections()
```

[Разбор связанной реализации](symbols-1072.md#sym-1071337)

<a id="sym-1071441"></a>

## SAnimMontagePanel::ClearSquenceOrdering

Source/Editor/Persona/Private/SAnimMontagePanel.h, строка 201 · prototype

```
void SAnimMontagePanel::ClearSquenceOrdering()
```

[Разбор связанной реализации](symbols-1072.md#sym-1071338)

<a id="sym-1071442"></a>

## SAnimMontagePanel::PreAnimUpdate

Source/Editor/Persona/Private/SAnimMontagePanel.h, строка 204 · prototype

```
void SAnimMontagePanel::PreAnimUpdate()
```

[Разбор связанной реализации](symbols-1072.md#sym-1071317)

Комментарий исходника

```
Delegete handlers for when the editor UI is changing the montage
```

<a id="sym-1071443"></a>

## SAnimMontagePanel::PostAnimUpdate

Source/Editor/Persona/Private/SAnimMontagePanel.h, строка 205 · prototype

```
void SAnimMontagePanel::PostAnimUpdate()
```

[Разбор связанной реализации](symbols-1072.md#sym-1071319)

<a id="sym-1071444"></a>

## SAnimMontagePanel::OnMontageModified

Source/Editor/Persona/Private/SAnimMontagePanel.h, строка 206 · prototype

```
void SAnimMontagePanel::OnMontageModified()
```

[Разбор связанной реализации](symbols-1072.md#sym-1071318)

<a id="sym-1071445"></a>

## SAnimMontagePanel::ReplaceAnimationMapping

Source/Editor/Persona/Private/SAnimMontagePanel.h, строка 207 · prototype

```
void SAnimMontagePanel::ReplaceAnimationMapping(FName SlotName,int32 SegmentIdx,UAnimSequenceBase * OldSequenceBase,UAnimSequenceBase * NewSequenceBase)
```

[Разбор связанной реализации](symbols-1072.md#sym-1071321)

<a id="sym-1071446"></a>

## SAnimMontagePanel::IsDiffererentFromParent

Source/Editor/Persona/Private/SAnimMontagePanel.h, строка 208 · prototype

```
bool SAnimMontagePanel::IsDiffererentFromParent(FName SlotName,int32 SegmentIdx,const FAnimSegment & Segment)
```

[Разбор связанной реализации](symbols-1072.md#sym-1071320)

<a id="sym-1071447"></a>

## SAnimMontagePanel::OnFindParentClassInContentBrowserClicked

Source/Editor/Persona/Private/SAnimMontagePanel.h, строка 213 · prototype

```
FReply SAnimMontagePanel::OnFindParentClassInContentBrowserClicked()
```

[Разбор связанной реализации](symbols-1072.md#sym-1071306)

<a id="sym-1071448"></a>

## SAnimMontagePanel::OnEditParentClassClicked

Source/Editor/Persona/Private/SAnimMontagePanel.h, строка 214 · prototype

```
FReply SAnimMontagePanel::OnEditParentClassClicked()
```

[Разбор связанной реализации](symbols-1072.md#sym-1071307)

<a id="sym-1071449"></a>

## SAnimMontagePanel::HandleObjectsSelected

Source/Editor/Persona/Private/SAnimMontagePanel.h, строка 216 · prototype

```
void SAnimMontagePanel::HandleObjectsSelected(const TArray<UObject * > & InObjects)
```

[Разбор связанной реализации](symbols-1072.md#sym-1071375)

<a id="sym-1071450"></a>

## SAnimMontagePanel::OnOpenAnimSlotManager

Source/Editor/Persona/Private/SAnimMontagePanel.h, строка 218 · prototype

```
void SAnimMontagePanel::OnOpenAnimSlotManager()
```

[Разбор связанной реализации](symbols-1072.md#sym-1071363)

<a id="sym-1071451"></a>

## SAnimMontagePanel::OnSlotNameChanged

Source/Editor/Persona/Private/SAnimMontagePanel.h, строка 274 · prototype

```
void SAnimMontagePanel::OnSlotNameChanged(TSharedPtr<FString> NewSelection,ESelectInfo::Type SelectInfo,int32 AnimSlotIndex)
```

[Разбор связанной реализации](symbols-1072.md#sym-1071359)

<a id="sym-1071452"></a>

## SAnimMontagePanel::OnSlotListOpening

Source/Editor/Persona/Private/SAnimMontagePanel.h, строка 275 · prototype

```
void SAnimMontagePanel::OnSlotListOpening(int32 AnimSlotIndex)
```

[Разбор связанной реализации](symbols-1072.md#sym-1071362)

<a id="sym-1071453"></a>

## SAnimMontagePanel::RefreshComboLists

Source/Editor/Persona/Private/SAnimMontagePanel.h, строка 277 · prototype

```
void SAnimMontagePanel::RefreshComboLists(bool bOnlyRefreshIfDifferent=false)
```

[Разбор связанной реализации](symbols-1072.md#sym-1071364)

<a id="sym-1071454"></a>

## SAnimMontagePanel::CreateNewSlot

Source/Editor/Persona/Private/SAnimMontagePanel.h, строка 279 · prototype

```
void SAnimMontagePanel::CreateNewSlot(const FText & NewSlotName,ETextCommit::Type CommitInfo)
```

[Разбор связанной реализации](symbols-1072.md#sym-1071351)

<a id="sym-1071455"></a>

## SAnimMontagePanel::CreateNewSection

Source/Editor/Persona/Private/SAnimMontagePanel.h, строка 280 · prototype

```
void SAnimMontagePanel::CreateNewSection(const FText & NewSectionName,ETextCommit::Type CommitInfo,float StartTime)
```

[Разбор связанной реализации](symbols-1072.md#sym-1071354)

<a id="sym-1071456"></a>

## SAnimMontagePanel::OnAnimSegmentRemoved

Source/Editor/Persona/Private/SAnimMontagePanel.h, строка 285 · prototype

```
void SAnimMontagePanel::OnAnimSegmentRemoved(int32 SegmentIndex,int32 SlotIndex)
```

[Разбор связанной реализации](symbols-1072.md#sym-1071368)

Комментарий исходника

```
Called when a segment is removed from a track, so we can adjust the indices in linkable elements
@param SegmentIndex - Index of the removed segment
```

<a id="sym-1071457"></a>

## SAnimMontagePanel::GetSequenceLength

Source/Editor/Persona/Private/SAnimMontagePanel.h, строка 289 · prototype

```
float SAnimMontagePanel::GetSequenceLength() const
```

[Разбор связанной реализации](symbols-1072.md#sym-1071369)

Комментарий исходника

```
Gets the length of the montage we are currently editing
```

<a id="sym-1071458"></a>

## SAnimMontageScrubPanel::Construct

Source/Editor/Persona/Private/SAnimMontageScrubPanel.cpp, строка 8 · function

```
void SAnimMontageScrubPanel::Construct(const SAnimMontageScrubPanel::FArguments & InArgs,const TSharedRef<IPersonaPreviewScene> & InPreviewScene)
```

AST · строки 8–21

```
10 Записывает в MontageEditor значение InArgs._MontageEditor
11 Вызывает SAnimationScrubPanel::Construct( SAnimationScrubPanel::FArguments() .LockedSequence(InArgs._LockedSequence) .ViewInputMin(InArgs._ViewInputMin) .ViewInputMax(InArgs._ViewInputMax) .OnSetInputViewRange(InArgs._OnSetInputViewRange) .OnCropAnimSequence(InArgs._OnCropAnimSequence) .OnReZeroAnimSequence(InArgs._OnReZeroAnimSequence) .bAllowZoom(InArgs._bAllowZoom), InPreviewScene )
```

<a id="sym-1071459"></a>

## SAnimMontageScrubPanel::OnClick_ToggleLoop

Source/Editor/Persona/Private/SAnimMontageScrubPanel.cpp, строка 23 · function

```
FReply SAnimMontageScrubPanel::OnClick_ToggleLoop()
```

AST · строки 23–31

```
25 Если (UAnimPreviewInstance* AnimPreviewInstance = Cast<UAnimPreviewInstance>(GetPreviewInstance()))
27   Объявляет — bool bIsLooping = AnimPreviewInstance->IsLooping();
28   Вызывает AnimPreviewInstance->MontagePreview_SetLooping(!bIsLooping)
30 Возвращает FReply::Handled()
```

<a id="sym-1071460"></a>

## SAnimMontageScrubPanel::OnClick_Backward

Source/Editor/Persona/Private/SAnimMontageScrubPanel.cpp, строка 33 · function

```
FReply SAnimMontageScrubPanel::OnClick_Backward()
```

AST · строки 33–59

```
35 Если (UAnimPreviewInstance* AnimPreviewInstance = Cast<UAnimPreviewInstance>(GetPreviewInstance()))
37   Если (! AnimPreviewInstance->IsPlaying() || ! AnimPreviewInstance->IsReverse())
40     Если (! AnimPreviewInstance->IsPlayingMontage())
42       Вызывает AnimPreviewInstance->MontagePreview_SetReverse(true)
43       Вызывает AnimPreviewInstance->MontagePreview_Restart()
45     Иначе
47       Вызывает AnimPreviewInstance->MontagePreview_SetReverse(true)
48       Вызывает AnimPreviewInstance->MontagePreview_SetPlaying(true)
51   Иначе
53     Вызывает AnimPreviewInstance->MontagePreview_SetPlaying(false)
55   Возвращает FReply::Handled()
58 Возвращает SAnimationScrubPanel::OnClick_Backward()
```

<a id="sym-1071461"></a>

## SAnimMontageScrubPanel::OnClick_Forward

Source/Editor/Persona/Private/SAnimMontageScrubPanel.cpp, строка 61 · function

```
FReply SAnimMontageScrubPanel::OnClick_Forward()
```

AST · строки 61–87

```
63 Если (UAnimPreviewInstance* AnimPreviewInstance = Cast<UAnimPreviewInstance>(GetPreviewInstance()))
65   Если (! AnimPreviewInstance->IsPlaying() || AnimPreviewInstance->IsReverse())
68     Если (! AnimPreviewInstance->IsPlayingMontage())
70       Вызывает AnimPreviewInstance->MontagePreview_SetReverse(false)
71       Вызывает AnimPreviewInstance->MontagePreview_Restart()
73     Иначе
75       Вызывает AnimPreviewInstance->MontagePreview_SetReverse(false)
76       Вызывает AnimPreviewInstance->MontagePreview_SetPlaying(true)
79   Иначе
81     Вызывает AnimPreviewInstance->MontagePreview_SetPlaying(false)
83   Возвращает FReply::Handled()
86 Возвращает SAnimationScrubPanel::OnClick_Forward()
```

<a id="sym-1071462"></a>

## SAnimMontageScrubPanel::OnClick_Backward_End

Source/Editor/Persona/Private/SAnimMontageScrubPanel.cpp, строка 89 · function

```
FReply SAnimMontageScrubPanel::OnClick_Backward_End()
```

AST · строки 89–96

```
91 Если (UAnimPreviewInstance* AnimPreviewInstance = Cast<UAnimPreviewInstance>(GetPreviewInstance()))
93   Вызывает AnimPreviewInstance->MontagePreview_JumpToStart()
95 Возвращает FReply::Handled()
```

<a id="sym-1071463"></a>

## SAnimMontageScrubPanel::OnClick_Forward_End

Source/Editor/Persona/Private/SAnimMontageScrubPanel.cpp, строка 98 · function

```
FReply SAnimMontageScrubPanel::OnClick_Forward_End()
```

AST · строки 98–105

```
100 Если (UAnimPreviewInstance* AnimPreviewInstance = Cast<UAnimPreviewInstance>(GetPreviewInstance()))
102   Вызывает AnimPreviewInstance->MontagePreview_JumpToEnd()
104 Возвращает FReply::Handled()
```

<a id="sym-1071464"></a>

## SAnimMontageScrubPanel::OnClick_Backward_Step

Source/Editor/Persona/Private/SAnimMontageScrubPanel.cpp, строка 107 · function

```
FReply SAnimMontageScrubPanel::OnClick_Backward_Step()
```

AST · строки 107–114

```
109 Если (UAnimPreviewInstance* AnimPreviewInstance = Cast<UAnimPreviewInstance>(GetPreviewInstance()))
111   Вызывает AnimPreviewInstance->MontagePreview_StepBackward()
113 Возвращает FReply::Handled()
```

<a id="sym-1071465"></a>

## SAnimMontageScrubPanel::OnClick_Forward_Step

Source/Editor/Persona/Private/SAnimMontageScrubPanel.cpp, строка 116 · function

```
FReply SAnimMontageScrubPanel::OnClick_Forward_Step()
```

AST · строки 116–123

```
118 Если (UAnimPreviewInstance* AnimPreviewInstance = Cast<UAnimPreviewInstance>(GetPreviewInstance()))
120   Вызывает AnimPreviewInstance->MontagePreview_StepForward()
122 Возвращает FReply::Handled()
```

<a id="sym-1071466"></a>

## SAnimMontageScrubPanel::OnValueChanged

Source/Editor/Persona/Private/SAnimMontageScrubPanel.cpp, строка 125 · function

```
void SAnimMontageScrubPanel::OnValueChanged(float NewValue,bool bFireNotifies)
```

AST · строки 125–131

```
127 Если (UAnimPreviewInstance* AnimPreviewInstance = Cast<UAnimPreviewInstance>(GetPreviewInstance()))
129   Вызывает AnimPreviewInstance->MontagePreview_JumpToPosition(NewValue)
```

<a id="sym-1071467"></a>

## SAnimMontageScrubPanel::SLATE_BEGIN_ARGS

Source/Editor/Persona/Private/SAnimMontageScrubPanel.h, строка 16 · function

```
SAnimMontageScrubPanel::SLATE_BEGIN_ARGS(SAnimMontageScrubPanel)
```

AST · строки 16–19

```
17 Инициализирует — : _MontageEditor() , _LockedSequence()
19 Пустое тело функции.
```

<a id="sym-1071468"></a>

## SAnimMontageScrubPanel::SLATE_ARGUMENT

Source/Editor/Persona/Private/SAnimMontageScrubPanel.h, строка 20 · prototype

```
SAnimMontageScrubPanel::SLATE_ARGUMENT(TWeakPtr<class SMontageEditor>,MontageEditor)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-1071469"></a>

## SAnimMontageScrubPanel::OnClick_Backward_End

Source/Editor/Persona/Private/SAnimMontageScrubPanel.h, строка 42 · prototype

```
FReply SAnimMontageScrubPanel::OnClick_Backward_End()
```

[Разбор связанной реализации](symbols-1072.md#sym-1071462)

Комментарий исходника

```
notifiers
```

<a id="sym-1071470"></a>

## SAnimMontageScrubPanel::OnClick_Forward_End

Source/Editor/Persona/Private/SAnimMontageScrubPanel.h, строка 43 · prototype

```
FReply SAnimMontageScrubPanel::OnClick_Forward_End()
```

[Разбор связанной реализации](symbols-1072.md#sym-1071463)

<a id="sym-1071471"></a>

## SAnimMontageScrubPanel::OnClick_Backward_Step

Source/Editor/Persona/Private/SAnimMontageScrubPanel.h, строка 45 · prototype

```
FReply SAnimMontageScrubPanel::OnClick_Backward_Step()
```

[Разбор связанной реализации](symbols-1072.md#sym-1071464)

<a id="sym-1071472"></a>

## SAnimMontageScrubPanel::OnClick_Forward_Step

Source/Editor/Persona/Private/SAnimMontageScrubPanel.h, строка 46 · prototype

```
FReply SAnimMontageScrubPanel::OnClick_Forward_Step()
```

[Разбор связанной реализации](symbols-1072.md#sym-1071465)

<a id="sym-1071473"></a>

## SAnimMontageScrubPanel::OnClick_Forward

Source/Editor/Persona/Private/SAnimMontageScrubPanel.h, строка 48 · prototype

```
FReply SAnimMontageScrubPanel::OnClick_Forward()
```

[Разбор связанной реализации](symbols-1072.md#sym-1071461)

<a id="sym-1071474"></a>

## SAnimMontageScrubPanel::OnClick_Backward

Source/Editor/Persona/Private/SAnimMontageScrubPanel.h, строка 49 · prototype

```
FReply SAnimMontageScrubPanel::OnClick_Backward()
```

[Разбор связанной реализации](symbols-1072.md#sym-1071460)

<a id="sym-1071475"></a>

## SAnimMontageScrubPanel::OnClick_ToggleLoop

Source/Editor/Persona/Private/SAnimMontageScrubPanel.h, строка 51 · prototype

```
FReply SAnimMontageScrubPanel::OnClick_ToggleLoop()
```

[Разбор связанной реализации](symbols-1072.md#sym-1071459)

<a id="sym-1071476"></a>

## SAnimMontageScrubPanel::OnValueChanged

Source/Editor/Persona/Private/SAnimMontageScrubPanel.h, строка 53 · prototype

```
void SAnimMontageScrubPanel::OnValueChanged(float NewValue,bool bFireNotifies=true)
```

[Разбор связанной реализации](symbols-1072.md#sym-1071466)

<a id="sym-1071477"></a>

## FAnimMontageSectionsSummoner::FAnimMontageSectionsSummoner

Source/Editor/Persona/Private/SAnimMontageSectionsPanel.cpp, строка 27 · function

```
FAnimMontageSectionsSummoner::FAnimMontageSectionsSummoner(TSharedPtr<class FAssetEditorToolkit> InHostingApp,const TSharedRef<IPersonaToolkit> & InPersonaToolkit,FSimpleMulticastDelegate & InOnSectionsChanged)
```

AST · строки 27–39

```
28 Инициализирует — : FWorkflowTabFactory(FPersonaTabs::AnimMontageSectionsID, InHostingApp) , PersonaToolkit(InPersonaToolkit) , OnSectionsChanged(InOnSectionsChanged)
32 Записывает в TabLabel значение LOCTEXT("MontageSectionsTabTitle", "Montage Sections")
33 Записывает в TabIcon значение FSlateIcon(FAppStyle::GetAppStyleSetName(), "Persona.Tabs.AnimSlotManager")
35 Записывает в bIsSingleton значение true
37 Записывает в ViewMenuDescription значение LOCTEXT("MontageSectionsMenu", "Montage Sections")
38 Записывает в ViewMenuTooltip значение LOCTEXT("MontageSectionsMenu_ToolTip", "Manage montage's sections.")
```

<a id="sym-1071478"></a>

## FAnimMontageSectionsSummoner::CreateTabBody

Source/Editor/Persona/Private/SAnimMontageSectionsPanel.cpp, строка 41 · function

```
TSharedRef<SWidget> FAnimMontageSectionsSummoner::CreateTabBody(const FWorkflowTabSpawnInfo & Info) const
```

AST · строки 41–44

```
43 Возвращает SNew(SAnimMontageSectionsPanel, PersonaToolkit.Pin().ToSharedRef(), OnSectionsChanged)
```

<a id="sym-1071479"></a>

## FAnimMontageSectionsSummoner::CreateTabToolTipWidget

Source/Editor/Persona/Private/SAnimMontageSectionsPanel.cpp, строка 46 · function

```
TSharedPtr<SToolTip> FAnimMontageSectionsSummoner::CreateTabToolTipWidget(const FWorkflowTabSpawnInfo & Info) const
```

AST · строки 46–49

```
48 Возвращает IDocumentation::Get()->CreateToolTip(LOCTEXT("WindowTooltip", "This tab lets you modify a montage's sections"), NULL, TEXT("Shared/Editors/Persona"), TEXT("AnimMontageSections_Window"))
```

<a id="sym-1071480"></a>

## SAnimMontageSectionsPanel::Construct

Source/Editor/Persona/Private/SAnimMontageSectionsPanel.cpp, строка 54 · function

```
void SAnimMontageSectionsPanel::Construct(const FArguments & InArgs,const TSharedRef<IPersonaToolkit> & InPersonaToolkit,FSimpleMulticastDelegate & InOnSectionsChanged)
```

AST · строки 54–79

```
56 Записывает в WeakPersonaToolkit значение InPersonaToolkit
58 Вызывает InOnSectionsChanged.Add(FSimpleDelegate::CreateSP(this, &SAnimMontageSectionsPanel::Update))
60 Объявляет — UAnimMontage* Montage = Cast<UAnimMontage>(WeakPersonaToolkit.Pin()->GetAnimationAsset());
61 Если (Montage)
63   Вызывает Montage->RegisterOnMontageChanged(UAnimMontage::FOnMontageChanged::CreateSP(this, &SAnimMontageSectionsPanel::Update))
66 Если (GEditor)
68   Вызывает GEditor->RegisterForUndo(this)
71 Операция — this->ChildSlot [ SAssignNew( PanelArea, SBorder ) .BorderImage( FAppStyle::GetBrush("NoBorder") ) .ColorAndOpacity( FLinearColor::White ) ]
78 Вызывает Update()
```

<a id="sym-1071481"></a>

## SAnimMontageSectionsPanel::~SAnimMontageSectionsPanel

Source/Editor/Persona/Private/SAnimMontageSectionsPanel.cpp, строка 81 · function

```
SAnimMontageSectionsPanel::~SAnimMontageSectionsPanel()
```

AST · строки 81–96

```
83 Если (TSharedPtr<IPersonaToolkit> PersonaToolkit = WeakPersonaToolkit.Pin())
85   Объявляет — UAnimMontage* Montage = Cast<UAnimMontage>(PersonaToolkit->GetAnimationAsset());
86   Если (Montage)
88     Вызывает Montage->UnregisterOnMontageChanged(this)
92 Если (GEditor)
94   Вызывает GEditor->RegisterForUndo(this)
```

<a id="sym-1071482"></a>

## SAnimMontageSectionsPanel::Update

Source/Editor/Persona/Private/SAnimMontageSectionsPanel.cpp, строка 98 · function

```
void SAnimMontageSectionsPanel::Update()
```

AST · строки 98–421

```
100 Объявляет — int32 ColorIdx=0;
101 Объявляет — FLinearColor Colors[] = { FLinearColor(0.9f, 0.9f, 0.9f, 0.9f), FLinearColor(0.5f, 0.5f, 0.5f) };
102 Объявляет — FLinearColor NodeColor = GetDefault<UPersonaOptions>()->SectionTimingNodeColor;
103 Объявляет — FLinearColor SelectedColor = FLinearColor(1.0f,0.65f,0.0f);
104 Объявляет — FLinearColor LoopColor = FLinearColor(0.0f, 0.25f, 0.25f, 0.5f);
106 Объявляет — UAnimMontage* Montage = Cast<UAnimMontage>(WeakPersonaToolkit.Pin()->GetAnimationAsset());
107 Если ( Montage != nullptr )
109   Объявляет — bool bChildAnimMontage = Montage->HasParentAsset();
111   Объявляет — TSharedPtr<STrack> Track;
112   Объявляет — TSharedPtr<SVerticalBox> ContentArea;
113   Вызывает PanelArea->SetContent( SAssignNew( ContentArea, SVerticalBox ) )
117   Вызывает ContentArea->ClearChildren()
119   Объявляет — TArray<bool> Used;
120   Вызывает Used.AddZeroed(Montage->CompositeSections.Num())
122   Объявляет — int RowIdx=0;
125   Операция — ContentArea->AddSlot() .AutoHeight() .VAlign(VAlign_Center) [ SNew(SBorder) .BorderImage(FCoreStyle::Get().GetBrush("ToolPanel.GroupBorder")) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(2.0f) [ SNew(SButton) .ButtonStyle(FAppStyle::Get(), "FlatButton.Success") .IsEnabled(!bChildAnimMontage) .ToolTipText( LOCTEXT("CreateDefaultToolTip", "Reconstructs section ordering based on start time") ) .OnClicked(this, &SAnimMontageSectionsPanel::MakeDefaultSequence) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .VAlign(VAlign_Center) .Padding(0.0f, 0.0f, 2.0f, 0.0f) .AutoWidth() [ SNew(STextBlock) .Text(FEditorFontGlyphs::File) .TextStyle(FAppStyle::Get(), "FlatButton.DefaultTextStyle") .Font(FAppStyle::Get().GetFontStyle("FontAwesome.11")) ] +SHorizontalBox::Slot() .VAlign(VAlign_Center) .AutoWidth() [ SNew(STextBlock) .Text( LOCTEXT("CreateDefault", "Create Default") ) .TextStyle(FAppStyle::Get(), "FlatButton.DefaultTextStyle") ] ] ] + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(2.0f) [ SNew(SButton) .ButtonStyle(FAppStyle::Get(), "FlatButton.Danger") .TextStyle(FAppStyle::Get(), "FlatButton.DefaultTextStyle") .IsEnabled(!bChildAnimMontage) .ToolTipText( LOCTEXT("ClearToolTip", "Resets section orderings") ) .OnClicked(this, &SAnimMontageSectionsPanel::ClearSequence) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .VAlign(VAlign_Center) .Padding(0.0f, 0.0f, 2.0f, 0.0f) .AutoWidth() [ SNew(STextBlock) .Text(FEditorFontGlyphs::Times) .TextStyle(FAppStyle::Get(), "FlatButton.DefaultTextStyle") .Font(FAppStyle::Get().GetFontStyle("FontAwesome.11")) ] +SHorizontalBox::Slot() .VAlign(VAlign_Center) .AutoWidth() [ SNew(STextBlock) .Text( LOCTEXT("Clear", "Clear") ) .TextStyle(FAppStyle::Get(), "FlatButton.DefaultTextStyle") ] ] ] + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(2.0f) [ SNew(SButton) .ButtonStyle(FAppStyle::Get(), "FlatButton") .ToolTipText( LOCTEXT("PreviewAllToolTip", "Preview all sections in their specified order") ) .OnClicked(this, &SAnimMontageSectionsPanel::PreviewAllSectionsClicked) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .VAlign(VAlign_Center) .Padding(0.0f, 0.0f, 2.0f, 0.0f) .AutoWidth() [ SNew(STextBlock) .Text(FEditorFontGlyphs::Play) .TextStyle(FAppStyle::Get(), "FlatButton.DefaultTextStyle") .Font(FAppStyle::Get().GetFontStyle("FontAwesome.11")) ] +SHorizontalBox::Slot() .VAlign(VAlign_Center) .AutoWidth() [ SNew(STextBlock) .Text( LOCTEXT("PreviewAll", "Preview All") ) .TextStyle(FAppStyle::Get(), "FlatButton.DefaultTextStyle") ] ] ] ] ]
234   Объявляет — TSharedPtr<SVerticalBox> MontageSlots;
235   Операция — ContentArea->AddSlot() [ SNew(SScrollBox) +SScrollBox::Slot() [ SAssignNew(MontageSlots, SVerticalBox) ] ]
247   Объявляет — TSharedPtr<SWrapBox> WrapBox;
249   Цикл с условием — while(true)
251     Объявляет — int32 SectionIdx = 0;
252     Объявляет — TArray<bool> UsedInThisRow;
253     Вызывает UsedInThisRow.AddZeroed(Montage->CompositeSections.Num())
256     Цикл — for(;SectionIdx < Montage->CompositeSections.Num(); SectionIdx++)
258       Если (!Used[SectionIdx])
259         Выходит из ближайшего цикла или switch — break;
262     Если (SectionIdx >= Montage->CompositeSections.Num())
265       Выходит из ближайшего цикла или switch — break;
269     Операция — MontageSlots->AddSlot() .AutoHeight() .VAlign(VAlign_Center) .Padding(0.0f, 2.0f, 0.0f, 0.0f) [ SNew(SBorder) .BorderImage(FCoreStyle::Get().GetBrush("ToolPanel.GroupBorder")) [ SAssignNew(WrapBox, SWrapBox) .UseAllottedSize(true) ] ]
282     Операция — WrapBox->AddSlot() .Padding(2.0f) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .VAlign(VAlign_Center) [ SNew(SButton) .ToolTipText( LOCTEXT("PreviewToolTip", "Preview this track") ) .ButtonStyle(FAppStyle::Get(), "FlatButton") .TextStyle(FAppStyle::Get(), "FlatButton.DefaultTextStyle") .OnClicked(this, &SAnimMontageSectionsPanel::PreviewSectionClicked, SectionIdx) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .VAlign(VAlign_Center) .Padding(0.0f, 0.0f, 2.0f, 0.0f) .AutoWidth() [ SNew(STextBlock) .Text(FEditorFontGlyphs::Play) .TextStyle(FAppStyle::Get(), "FlatButton.DefaultTextStyle") .Font(FAppStyle::Get().GetFontStyle("FontAwesome.11")) ] +SHorizontalBox::Slot() .VAlign(VAlign_Center) .AutoWidth() [ SNew(STextBlock) .Text( LOCTEXT("Preview", "Preview") ) .TextStyle(FAppStyle::Get(), "FlatButton.DefaultTextStyle") ] ] ] ]
319     Цикл с условием — while(true)
322       Если (Montage->IsValidSectionIndex(SectionIdx) && UsedInThisRow[SectionIdx]==false)
324         Записывает в UsedInThisRow[SectionIdx] значение true
325         Записывает в Used[SectionIdx] значение true
327         Объявляет — int32 NextSectionIdx = Montage->GetSectionIndex( Montage->CompositeSections[SectionIdx].NextSectionName );
329         Операция — WrapBox->AddSlot() .Padding(2.0f) [ SNew(SButton) .IsEnabled(!bChildAnimMontage) .ButtonColorAndOpacity(IsLoop(SectionIdx) ? LoopColor : NodeColor) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .VAlign(VAlign_Center) .Padding(0.0f, 0.0f, 2.0f, 0.0f) .AutoWidth() [ SNew(STextBlock) .Text(FText::FromName(Montage->CompositeSections[SectionIdx].SectionName)) .TextStyle(FAppStyle::Get(), "FlatButton.DefaultTextStyle") ] ] ]
349         Объявляет — FText TextIcon;
350         Объявляет — FText ToolTipText;
351         Если (NextSectionIdx != INDEX_NONE)
353           Если (NextSectionIdx == SectionIdx)
355             Записывает в TextIcon значение FEditorFontGlyphs::Undo
356             Записывает в ToolTipText значение LOCTEXT("NextSectionLoopedTooltip", "Pick the next section (currently looped).")
358           Иначе
360             Если (NextSectionIdx > SectionIdx)
362               Записывает в TextIcon значение FEditorFontGlyphs::Arrow_Right
364             Иначе
366               Записывает в TextIcon значение FEditorFontGlyphs::Arrow_Left
368             Записывает в ToolTipText значение FText::Format(LOCTEXT("NextSectionWithCurrentTooltip", "Pick the next section (currently {0})."), FText::FromName(Montage->CompositeSections[SectionIdx].NextSectionName))
371         Иначе
373           Записывает в TextIcon значение FEditorFontGlyphs::Square
374           Записывает в ToolTipText значение LOCTEXT("NextSectionTooltip", "Pick the next section.")
377         Операция — WrapBox->AddSlot() .Padding(2.0f) .VAlign(VAlign_Center) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .VAlign(VAlign_Center) [ SNew(SComboButton) .ToolTipText(ToolTipText) .IsEnabled(!bChildAnimMontage) .ButtonStyle(FAppStyle::Get(), "FlatButton") .HasDownArrow(false) .OnGetMenuContent(this, &SAnimMontageSectionsPanel::OnGetSectionMenuContent, SectionIdx) .ContentPadding(FMargin(4.0, 2.0)) .ButtonContent() [ SNew(STextBlock) .Text(TextIcon) .TextStyle(FAppStyle::Get(), "FlatButton.DefaultTextStyle") .Font(FAppStyle::Get().GetFontStyle("FontAwesome.11")) ] ] ]
402         Записывает в SectionIdx значение NextSectionIdx
404         Переходит к следующей итерации — continue;
406       Иначе
408         Выходит из ближайшего цикла или switch — break;
414   Операция — RowIdx++
417 Иначе
419   Вызывает PanelArea->ClearContent()
```

<a id="sym-1071483"></a>

## SAnimMontageSectionsPanel::OnGetSectionMenuContent

Source/Editor/Persona/Private/SAnimMontageSectionsPanel.cpp, строка 423 · function

```
TSharedRef<SWidget> SAnimMontageSectionsPanel::OnGetSectionMenuContent(int32 SectionIdx)
```

AST · строки 423–459

```
425 Объявляет — UAnimMontage* Montage = Cast<UAnimMontage>(WeakPersonaToolkit.Pin()->GetAnimationAsset());
427 Объявляет — FMenuBuilder MenuBuilder(true, nullptr);
429 Вызывает MenuBuilder.BeginSection("Section", LOCTEXT("SectionHeader", "Section"))
431 Если (Montage->CompositeSections[SectionIdx].NextSectionName != NAME_None)
433   Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("RemoveLink", "Remove Link"), LOCTEXT("RemoveLinkTooltip", "Remove the link between this section and the next"), FSlateIcon(), FUIAction(FExecuteAction::CreateSP(this, &SAnimMontageSectionsPanel::RemoveLink, SectionIdx)) )
441 Вызывает MenuBuilder.EndSection()
443 Вызывает MenuBuilder.BeginSection("NextSection", LOCTEXT("NExtSectionHeader", "Next Section"))
445 Цикл — for(int32 NextSectionIdx = 0; NextSectionIdx < Montage->CompositeSections.Num(); NextSectionIdx++)
447   Объявляет — FText SectionNameText = FText::FromName(Montage->CompositeSections[NextSectionIdx].SectionName);
448   Вызывает MenuBuilder.AddMenuEntry( SectionNameText, FText::Format(LOCTEXT("SetNextSectionTooltip", "Set {0} to be the next section"), SectionNameText), FSlateIcon(), FUIAction(FExecuteAction::CreateSP(this, &SAnimMontageSectionsPanel::SetNextSectionIndex, SectionIdx, NextSectionIdx)) )
456 Вызывает MenuBuilder.EndSection()
458 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-1071484"></a>

## SAnimMontageSectionsPanel::RestartPreview

Source/Editor/Persona/Private/SAnimMontageSectionsPanel.cpp, строка 461 · function

```
void SAnimMontageSectionsPanel::RestartPreview()
```

AST · строки 461–470

```
463 Если (UDebugSkelMeshComponent* MeshComponent = WeakPersonaToolkit.Pin()->GetPreviewScene()->GetPreviewMeshComponent())
465   Если (UAnimPreviewInstance* Preview = MeshComponent->PreviewInstance)
467     Вызывает Preview->MontagePreview_PreviewNormal(INDEX_NONE, Preview->IsPlaying())
```

<a id="sym-1071485"></a>

## SAnimMontageSectionsPanel::RestartPreviewPlayAllSections

Source/Editor/Persona/Private/SAnimMontageSectionsPanel.cpp, строка 472 · function

```
void SAnimMontageSectionsPanel::RestartPreviewPlayAllSections()
```

AST · строки 472–481

```
474 Если (UDebugSkelMeshComponent* MeshComponent = WeakPersonaToolkit.Pin()->GetPreviewScene()->GetPreviewMeshComponent())
476   Если (UAnimPreviewInstance* Preview = MeshComponent->PreviewInstance)
478     Вызывает Preview->MontagePreview_PreviewAllSections(Preview->IsPlaying())
```

<a id="sym-1071486"></a>

## SAnimMontageSectionsPanel::RestartPreviewFromSection

Source/Editor/Persona/Private/SAnimMontageSectionsPanel.cpp, строка 483 · function

```
void SAnimMontageSectionsPanel::RestartPreviewFromSection(int32 FromSectionIdx)
```

AST · строки 483–492

```
485 Если (UDebugSkelMeshComponent* MeshComponent = WeakPersonaToolkit.Pin()->GetPreviewScene()->GetPreviewMeshComponent())
487   Если (UAnimPreviewInstance* Preview = MeshComponent->PreviewInstance)
489     Вызывает Preview->MontagePreview_PreviewNormal(FromSectionIdx, Preview->IsPlaying())
```

<a id="sym-1071487"></a>

## SAnimMontageSectionsPanel::SortSections

Source/Editor/Persona/Private/SAnimMontageSectionsPanel.cpp, строка 494 · function

```
void SAnimMontageSectionsPanel::SortSections()
```

AST · строки 494–509

```
496 Объявляет — UAnimMontage* Montage = Cast<UAnimMontage>(WeakPersonaToolkit.Pin()->GetAnimationAsset());
498 Операция — struct FCompareSections { bool operator()( const FCompositeSection &A, const FCompositeSection &B ) const { return A.GetTime() < B.GetTime(); } }
505 Если (Montage != nullptr)
507   Вызывает Montage->CompositeSections.Sort(FCompareSections())
```

<a id="sym-1071488"></a>

## SAnimMontageSectionsPanel::SortSections::FCompareSections::operator ()

Source/Editor/Persona/Private/SAnimMontageSectionsPanel.cpp, строка 500 · function

```
bool SAnimMontageSectionsPanel::SortSections::FCompareSections::operator ()(const FCompositeSection & A,const FCompositeSection & B) const
```

AST · строки 500–503

```
502 Возвращает A.GetTime() < B.GetTime()
```

<a id="sym-1071489"></a>

## SAnimMontageSectionsPanel::MakeDefaultSequentialSections

Source/Editor/Persona/Private/SAnimMontageSectionsPanel.cpp, строка 511 · function

```
void SAnimMontageSectionsPanel::MakeDefaultSequentialSections()
```

AST · строки 511–529

```
513 Объявляет — UAnimMontage* Montage = Cast<UAnimMontage>(WeakPersonaToolkit.Pin()->GetAnimationAsset());
514 Если ( Montage != nullptr )
516   Объявляет — const FScopedTransaction Transaction( LOCTEXT("MakeDefaultSequentialSections", "Make default sequential sections") );
517   Вызывает Montage->Modify()
519   Вызывает SortSections()
520   Цикл — for(int32 SectionIdx=0; SectionIdx < Montage->CompositeSections.Num(); SectionIdx++)
522     Записывает в Montage->CompositeSections[SectionIdx].NextSectionName значение Montage->CompositeSections.IsValidIndex(SectionIdx+1) ? Montage->CompositeSections[SectionIdx+1].SectionName : NAME_None
524   Вызывает RestartPreview()
525   Вызывает Update()
527   Вызывает Montage->PostEditChange()
```

<a id="sym-1071490"></a>

## SAnimMontageSectionsPanel::ClearSequenceOrdering

Source/Editor/Persona/Private/SAnimMontageSectionsPanel.cpp, строка 531 · function

```
void SAnimMontageSectionsPanel::ClearSequenceOrdering()
```

AST · строки 531–546

```
533 Объявляет — UAnimMontage* Montage = Cast<UAnimMontage>(WeakPersonaToolkit.Pin()->GetAnimationAsset());
534 Если ( Montage != nullptr )
536   Объявляет — const FScopedTransaction Transaction( LOCTEXT("ClearSectionOrdering", "Clear section ordering") );
537   Вызывает Montage->Modify()
539   Вызывает SortSections()
540   Цикл — for(int32 SectionIdx=0; SectionIdx < Montage->CompositeSections.Num(); SectionIdx++)
542     Записывает в Montage->CompositeSections[SectionIdx].NextSectionName значение NAME_None
544   Вызывает RestartPreview()
```

<a id="sym-1071491"></a>

## SAnimMontageSectionsPanel::SetNextSectionIndex

Source/Editor/Persona/Private/SAnimMontageSectionsPanel.cpp, строка 548 · function

```
void SAnimMontageSectionsPanel::SetNextSectionIndex(int32 SectionIdx,int32 NextSectionIndex)
```

AST · строки 548–560

```
550 Объявляет — UAnimMontage* Montage = Cast<UAnimMontage>(WeakPersonaToolkit.Pin()->GetAnimationAsset());
551 Если (Montage && Montage->IsValidSectionIndex(SectionIdx) && Montage->IsValidSectionIndex(NextSectionIndex))
553   Объявляет — const FScopedTransaction Transaction( LOCTEXT("SetNextSection", "Set next section") );
554   Вызывает Montage->Modify()
556   Записывает в Montage->CompositeSections[SectionIdx].NextSectionName значение Montage->CompositeSections[NextSectionIndex].SectionName
557   Вызывает Update()
558   Вызывает RestartPreview()
```

<a id="sym-1071492"></a>

## SAnimMontageSectionsPanel::PreviewAllSectionsClicked

Source/Editor/Persona/Private/SAnimMontageSectionsPanel.cpp, строка 562 · function

```
FReply SAnimMontageSectionsPanel::PreviewAllSectionsClicked()
```

AST · строки 562–566

```
564 Вызывает RestartPreviewPlayAllSections()
565 Возвращает FReply::Handled()
```

<a id="sym-1071493"></a>

## SAnimMontageSectionsPanel::PreviewSectionClicked

Source/Editor/Persona/Private/SAnimMontageSectionsPanel.cpp, строка 568 · function

```
FReply SAnimMontageSectionsPanel::PreviewSectionClicked(int32 SectionIndex)
```

AST · строки 568–572

```
570 Вызывает RestartPreviewFromSection(SectionIndex)
571 Возвращает FReply::Handled()
```

<a id="sym-1071494"></a>

## SAnimMontageSectionsPanel::RemoveLink

Source/Editor/Persona/Private/SAnimMontageSectionsPanel.cpp, строка 574 · function

```
void SAnimMontageSectionsPanel::RemoveLink(int32 SectionIndex)
```

AST · строки 574–588

```
576 Объявляет — UAnimMontage* Montage = Cast<UAnimMontage>(WeakPersonaToolkit.Pin()->GetAnimationAsset());
577 Если (Montage && Montage->IsValidSectionIndex(SectionIndex))
579   Объявляет — const FScopedTransaction Transaction( LOCTEXT("RemoveNextSection", "Remove Next Section from Montage") );
580   Вызывает Montage->Modify()
582   Записывает в Montage->CompositeSections[SectionIndex].NextSectionName значение NAME_None
583   Вызывает RestartPreview()
584   Вызывает Update()
586   Вызывает Montage->PostEditChange()
```

<a id="sym-1071495"></a>

## SAnimMontageSectionsPanel::MakeDefaultSequence

Source/Editor/Persona/Private/SAnimMontageSectionsPanel.cpp, строка 590 · function

```
FReply SAnimMontageSectionsPanel::MakeDefaultSequence()
```

AST · строки 590–601

```
592 Объявляет — UAnimMontage* Montage = Cast<UAnimMontage>(WeakPersonaToolkit.Pin()->GetAnimationAsset());
593 Если (Montage)
595   Вызывает MakeDefaultSequentialSections()
596   Вызывает Update()
597   Вызывает Montage->PostEditChange()
600 Возвращает FReply::Handled()
```

<a id="sym-1071496"></a>

## SAnimMontageSectionsPanel::ClearSequence

Source/Editor/Persona/Private/SAnimMontageSectionsPanel.cpp, строка 603 · function

```
FReply SAnimMontageSectionsPanel::ClearSequence()
```

AST · строки 603–614

```
605 Объявляет — UAnimMontage* Montage = Cast<UAnimMontage>(WeakPersonaToolkit.Pin()->GetAnimationAsset());
606 Если (Montage)
608   Вызывает ClearSequenceOrdering()
609   Вызывает Update()
610   Вызывает Montage->PostEditChange()
613 Возвращает FReply::Handled()
```

<a id="sym-1071497"></a>

## SAnimMontageSectionsPanel::IsLoop

Source/Editor/Persona/Private/SAnimMontageSectionsPanel.cpp, строка 616 · function

```
bool SAnimMontageSectionsPanel::IsLoop(int32 SectionIdx)
```

AST · строки 616–646

```
618 Объявляет — UAnimMontage* Montage = Cast<UAnimMontage>(WeakPersonaToolkit.Pin()->GetAnimationAsset());
619 Если (Montage && Montage->CompositeSections.IsValidIndex(SectionIdx))
621   Объявляет — TArray<bool> Used;
622   Вызывает Used.AddZeroed(Montage->CompositeSections.Num())
623   Объявляет — int32 CurrentIdx = SectionIdx;
624   Цикл с условием — while(true)
626     Записывает в CurrentIdx значение Montage->GetSectionIndex(Montage->CompositeSections[CurrentIdx].NextSectionName)
627     Если (CurrentIdx == INDEX_NONE)
630       Возвращает false
632     Если (CurrentIdx == SectionIdx)
635       Возвращает true
637     Если (Used[CurrentIdx])
640       Возвращает false
642     Записывает в Used[CurrentIdx] значение true
645 Возвращает false
```

<a id="sym-1071498"></a>

## FAnimMontageSectionsSummoner::FAnimMontageSectionsSummoner

Source/Editor/Persona/Private/SAnimMontageSectionsPanel.h, строка 27 · prototype

```
FAnimMontageSectionsSummoner::FAnimMontageSectionsSummoner(TSharedPtr<class FAssetEditorToolkit> InHostingApp,const TSharedRef<class IPersonaToolkit> & InPersonaToolkit,FSimpleMulticastDelegate & InOnSectionsChanged)
```

[Разбор связанной реализации](symbols-1072.md#sym-1071477)

<a id="sym-1071499"></a>

## FAnimMontageSectionsSummoner::CreateTabBody

Source/Editor/Persona/Private/SAnimMontageSectionsPanel.h, строка 29 · prototype

```
TSharedRef<SWidget> FAnimMontageSectionsSummoner::CreateTabBody(const FWorkflowTabSpawnInfo & Info) const
```

[Разбор связанной реализации](symbols-1072.md#sym-1071478)

<a id="sym-1071500"></a>

## FAnimMontageSectionsSummoner::CreateTabToolTipWidget

Source/Editor/Persona/Private/SAnimMontageSectionsPanel.h, строка 30 · prototype

```
TSharedPtr<SToolTip> FAnimMontageSectionsSummoner::CreateTabToolTipWidget(const FWorkflowTabSpawnInfo & Info) const
```

[Разбор связанной реализации](symbols-1072.md#sym-1071479)

<a id="sym-1071501"></a>

## SAnimMontageSectionsPanel::SLATE_BEGIN_ARGS

Source/Editor/Persona/Private/SAnimMontageSectionsPanel.h, строка 40 · function

```
SAnimMontageSectionsPanel::SLATE_BEGIN_ARGS(SAnimMontageSectionsPanel)
```

AST · строки 40–41

```
41 Пустое тело функции.
```

<a id="sym-1071502"></a>

## SAnimMontageSectionsPanel::~SAnimMontageSectionsPanel

Source/Editor/Persona/Private/SAnimMontageSectionsPanel.h, строка 45 · prototype

```
SLATE_END_ARGS () SAnimMontageSectionsPanel::~SAnimMontageSectionsPanel()
```

Реализация для этой записи пока не установлена.

<a id="sym-1071503"></a>

## SAnimMontageSectionsPanel::PostUndo

Source/Editor/Persona/Private/SAnimMontageSectionsPanel.h, строка 48 · function

```
void SAnimMontageSectionsPanel::PostUndo(bool bSuccess)
```

Передаёт управление Update без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 48–48

```
48 Вызывает Update()
```

<a id="sym-1071504"></a>

## SAnimMontageSectionsPanel::PostRedo

Source/Editor/Persona/Private/SAnimMontageSectionsPanel.h, строка 49 · function

```
void SAnimMontageSectionsPanel::PostRedo(bool bSuccess)
```

Передаёт управление Update без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 49–49

```
49 Вызывает Update()
```

<a id="sym-1071505"></a>

## SAnimMontageSectionsPanel::Construct

Source/Editor/Persona/Private/SAnimMontageSectionsPanel.h, строка 51 · prototype

```
void SAnimMontageSectionsPanel::Construct(const FArguments & InArgs,const TSharedRef<IPersonaToolkit> & InPersonaToolkit,FSimpleMulticastDelegate & InOnSectionsChanged)
```

[Разбор связанной реализации](symbols-1072.md#sym-1071480)

<a id="sym-1071506"></a>

## SAnimMontageSectionsPanel::Update

Source/Editor/Persona/Private/SAnimMontageSectionsPanel.h, строка 54 · prototype

```
void SAnimMontageSectionsPanel::Update()
```

[Разбор связанной реализации](symbols-1072.md#sym-1071482)

Комментарий исходника

```
Rebuild panel widgets
```

<a id="sym-1071507"></a>

## SAnimMontageSectionsPanel::SetNextSectionIndex

Source/Editor/Persona/Private/SAnimMontageSectionsPanel.h, строка 59 · prototype

```
void SAnimMontageSectionsPanel::SetNextSectionIndex(int32 SectionIdx,int32 NextSecitonIdx)
```

[Разбор связанной реализации](symbols-1072.md#sym-1071491)

Комментарий исходника

```
Callback when a section in the upper display is clicked
@param SectionIdx - Section that was clicked
@param NextSecitonIdx - Section to set as the next section
```

<a id="sym-1071508"></a>

## SAnimMontageSectionsPanel::RemoveLink

Source/Editor/Persona/Private/SAnimMontageSectionsPanel.h, строка 63 · prototype

```
void SAnimMontageSectionsPanel::RemoveLink(int32 SectionIndex)
```

[Разбор связанной реализации](symbols-1072.md#sym-1071494)

Комментарий исходника

```
Unlinks the requested section
@param SectionIndex - Section to unlink
```

<a id="sym-1071509"></a>

## SAnimMontageSectionsPanel::MakeDefaultSequence

Source/Editor/Persona/Private/SAnimMontageSectionsPanel.h, строка 67 · prototype

```
FReply SAnimMontageSectionsPanel::MakeDefaultSequence()
```

[Разбор связанной реализации](symbols-1072.md#sym-1071495)

Комментарий исходника

```
Set section to play sequentially (default behavior)
```

<a id="sym-1071510"></a>

## SAnimMontageSectionsPanel::ClearSequence

Source/Editor/Persona/Private/SAnimMontageSectionsPanel.h, строка 69 · prototype

```
FReply SAnimMontageSectionsPanel::ClearSequence()
```

[Разбор связанной реализации](symbols-1072.md#sym-1071496)

Комментарий исходника

```
Completely remove section sequence data
```

<a id="sym-1071511"></a>

## SAnimMontageSectionsPanel::PreviewAllSectionsClicked

Source/Editor/Persona/Private/SAnimMontageSectionsPanel.h, строка 72 · prototype

```
FReply SAnimMontageSectionsPanel::PreviewAllSectionsClicked()
```

[Разбор связанной реализации](symbols-1072.md#sym-1071492)

Комментарий исходника

```
Starts playing from the first section
```

<a id="sym-1071512"></a>

## SAnimMontageSectionsPanel::PreviewSectionClicked

Source/Editor/Persona/Private/SAnimMontageSectionsPanel.h, строка 75 · prototype

```
FReply SAnimMontageSectionsPanel::PreviewSectionClicked(int32 SectionIndex)
```

[Разбор связанной реализации](symbols-1072.md#sym-1071493)

Комментарий исходника

```
Plays the clicked section
@param SectionIndex - Section to play
```

<a id="sym-1071513"></a>

## SAnimMontageSectionsPanel::OnGetSectionMenuContent

Source/Editor/Persona/Private/SAnimMontageSectionsPanel.h, строка 80 · prototype

```
TSharedRef<SWidget> SAnimMontageSectionsPanel::OnGetSectionMenuContent(int32 SectionIdx)
```

[Разбор связанной реализации](symbols-1072.md#sym-1071483)

Комментарий исходника

```
Shows the context menu for a section
```

<a id="sym-1071514"></a>

## SAnimMontageSectionsPanel::RestartPreview

Source/Editor/Persona/Private/SAnimMontageSectionsPanel.h, строка 83 · prototype

```
void SAnimMontageSectionsPanel::RestartPreview()
```

[Разбор связанной реализации](symbols-1072.md#sym-1071484)

Комментарий исходника

```
Restarts the preview animation
```

<a id="sym-1071515"></a>

## SAnimMontageSectionsPanel::RestartPreviewPlayAllSections

Source/Editor/Persona/Private/SAnimMontageSectionsPanel.h, строка 86 · prototype

```
void SAnimMontageSectionsPanel::RestartPreviewPlayAllSections()
```

[Разбор связанной реализации](symbols-1072.md#sym-1071485)

Комментарий исходника

```
Restarts the preview animation playing all sections
```

<a id="sym-1071516"></a>

## SAnimMontageSectionsPanel::RestartPreviewFromSection

Source/Editor/Persona/Private/SAnimMontageSectionsPanel.h, строка 89 · prototype

```
void SAnimMontageSectionsPanel::RestartPreviewFromSection(int32 FromSectionIdx)
```

[Разбор связанной реализации](symbols-1072.md#sym-1071486)

Комментарий исходника

```
Restarts the preview animation from the specified sections
```

<a id="sym-1071517"></a>

## SAnimMontageSectionsPanel::SortSections

Source/Editor/Persona/Private/SAnimMontageSectionsPanel.h, строка 91 · prototype

```
void SAnimMontageSectionsPanel::SortSections()
```

[Разбор связанной реализации](symbols-1072.md#sym-1071487)

<a id="sym-1071518"></a>

## SAnimMontageSectionsPanel::MakeDefaultSequentialSections

Source/Editor/Persona/Private/SAnimMontageSectionsPanel.h, строка 93 · prototype

```
void SAnimMontageSectionsPanel::MakeDefaultSequentialSections()
```

[Разбор связанной реализации](symbols-1072.md#sym-1071489)

<a id="sym-1071519"></a>

## SAnimMontageSectionsPanel::ClearSequenceOrdering

Source/Editor/Persona/Private/SAnimMontageSectionsPanel.h, строка 95 · prototype

```
void SAnimMontageSectionsPanel::ClearSequenceOrdering()
```

[Разбор связанной реализации](symbols-1072.md#sym-1071490)

<a id="sym-1071520"></a>

## SAnimMontageSectionsPanel::IsLoop

Source/Editor/Persona/Private/SAnimMontageSectionsPanel.h, строка 99 · prototype

```
bool SAnimMontageSectionsPanel::IsLoop(int32 SectionIdx)
```

[Разбор связанной реализации](symbols-1072.md#sym-1071497)

Комментарий исходника

```
Returns whether or not the provided section is part of a loop
@param SectionIdx - Section to check
```

<a id="sym-1071521"></a>

## SAnimNotifyNode::Construct

Source/Editor/Persona/Private/SAnimNotifyNode.cpp, строка 33 · function

```
void SAnimNotifyNode::Construct(const FArguments & InArgs)
```

AST · строки 33–45

```
35 Записывает в Font значение FCoreStyle::GetDefaultFontStyle("Regular", 10)
36 Записывает в bBeingDragged значение false
37 Записывает в CurrentDragHandle значение ENotifyStateHandleHit::None
38 Записывает в bDrawTooltipToRight значение true
39 Записывает в bSelected значение false
40 Записывает в DragMarkerTransactionIdx значение INDEX_NONE
42 Вызывает SetClipping(EWidgetClipping::ClipToBounds)
44 Вызывает SetToolTipText(TAttribute<FText>(this, &SAnimNotifyNode::GetNodeTooltip))
```

<a id="sym-1071522"></a>

## SAnimNotifyNode::SetSequence

Source/Editor/Persona/Private/SAnimNotifyNode.cpp, строка 47 · function

```
void SAnimNotifyNode::SetSequence(class UAnimSequenceBase * InSequence)
```

Выполняет присваивание Sequence из InSequence. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 47–50

```
49 Записывает в Sequence значение InSequence
```

<a id="sym-1071523"></a>

## SAnimNotifyNode::SetAnimNotify

Source/Editor/Persona/Private/SAnimNotifyNode.cpp, строка 52 · function

```
void SAnimNotifyNode::SetAnimNotify(FAnimNotifyEvent * InAnimNotifyEvent)
```

AST · строки 52–56

```
54 Вызывает MakeNodeInterface<FNotifyNodeInterface>(InAnimNotifyEvent)
55 Вызывает NodeObjectInterface->CacheName()
```

<a id="sym-1071524"></a>

## SAnimNotifyNode::SetAnimSyncMarker

Source/Editor/Persona/Private/SAnimNotifyNode.cpp, строка 58 · function

```
void SAnimNotifyNode::SetAnimSyncMarker(FAnimSyncMarker * InMarker)
```

AST · строки 58–62

```
60 Вызывает MakeNodeInterface<FSyncMarkerNodeInterface>(InMarker)
61 Вызывает NodeObjectInterface->CacheName()
```

<a id="sym-1071525"></a>

## SAnimNotifyNode::SetOnNotifyNodeDragStarted

Source/Editor/Persona/Private/SAnimNotifyNode.cpp, строка 64 · function

```
void SAnimNotifyNode::SetOnNotifyNodeDragStarted(FOnNotifyNodeDragStarted InDragStarted)
```

Выполняет присваивание OnNodeDragStarted из InDragStarted. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 64–67

```
66 Записывает в OnNodeDragStarted значение InDragStarted
```

<a id="sym-1071526"></a>

## SAnimNotifyNode::SetOnNotifyStateHandleBeingDragged

Source/Editor/Persona/Private/SAnimNotifyNode.cpp, строка 69 · function

```
void SAnimNotifyNode::SetOnNotifyStateHandleBeingDragged(FOnNotifyStateHandleBeingDragged InHandleBeingDragged)
```

Выполняет присваивание OnNotifyStateHandleBeingDragged из InHandleBeingDragged. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 69–72

```
71 Записывает в OnNotifyStateHandleBeingDragged значение InHandleBeingDragged
```

<a id="sym-1071527"></a>

## SAnimNotifyNode::SetOnUpdatePanel

Source/Editor/Persona/Private/SAnimNotifyNode.cpp, строка 74 · function

```
void SAnimNotifyNode::SetOnUpdatePanel(FOnUpdatePanel InOnUpdatePanel)
```

Выполняет присваивание OnUpdatePanel из InOnUpdatePanel. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 74–77

```
76 Записывает в OnUpdatePanel значение InOnUpdatePanel
```

<a id="sym-1071528"></a>

## SAnimNotifyNode::SetPanTrackRequest

Source/Editor/Persona/Private/SAnimNotifyNode.cpp, строка 79 · function

```
void SAnimNotifyNode::SetPanTrackRequest(FPanTrackRequest InPanTrackRequest)
```

Выполняет присваивание PanTrackRequest из InPanTrackRequest. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 79–82

```
81 Записывает в PanTrackRequest значение InPanTrackRequest
```

<a id="sym-1071529"></a>

## SAnimNotifyNode::SetOnTrackSelectionChanged

Source/Editor/Persona/Private/SAnimNotifyNode.cpp, строка 84 · function

```
void SAnimNotifyNode::SetOnTrackSelectionChanged(FOnTrackSelectionChanged InOnTrackSelectionChanged)
```

Выполняет присваивание OnSelectionChanged из InOnTrackSelectionChanged. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 84–87

```
86 Записывает в OnSelectionChanged значение InOnTrackSelectionChanged
```

<a id="sym-1071530"></a>

## SAnimNotifyNode::SetViewInputMin

Source/Editor/Persona/Private/SAnimNotifyNode.cpp, строка 89 · function

```
void SAnimNotifyNode::SetViewInputMin(TAttribute<float> InViewInputMin)
```

Выполняет присваивание ViewInputMin из InViewInputMin. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 89–92

```
91 Записывает в ViewInputMin значение InViewInputMin
```

<a id="sym-1071531"></a>

## SAnimNotifyNode::SetViewInputMax

Source/Editor/Persona/Private/SAnimNotifyNode.cpp, строка 94 · function

```
void SAnimNotifyNode::SetViewInputMax(TAttribute<float> InViewInputMax)
```

Выполняет присваивание ViewInputMax из InViewInputMax. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 94–97

```
96 Записывает в ViewInputMax значение InViewInputMax
```

<a id="sym-1071532"></a>

## SAnimNotifyNode::SetStateEndTimingNode

Source/Editor/Persona/Private/SAnimNotifyNode.cpp, строка 99 · function

```
void SAnimNotifyNode::SetStateEndTimingNode(TSharedPtr<SAnimTimingNode> InStateEndTimingNode)
```

AST · строки 99–112

```
101 Если (InStateEndTimingNode.IsValid())
105   Вызывает InStateEndTimingNode->SlatePrepass(1.0f)
106   Операция — SAssignNew(EndMarkerNodeOverlay, SOverlay) + SOverlay::Slot() [ InStateEndTimingNode.ToSharedRef() ]
```

<a id="sym-1071533"></a>

## SAnimNotifyNode::SetOnSnapPosition

Source/Editor/Persona/Private/SAnimNotifyNode.cpp, строка 114 · function

```
void SAnimNotifyNode::SetOnSnapPosition(FOnSnapPosition InOnSnapPosition)
```

Выполняет присваивание OnSnapPosition из InOnSnapPosition. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 114–117

```
116 Записывает в OnSnapPosition значение InOnSnapPosition
```

<a id="sym-1071534"></a>

## SAnimNotifyNode::OnDragDetected

Source/Editor/Persona/Private/SAnimNotifyNode.cpp, строка 119 · function

```
FReply SAnimNotifyNode::OnDragDetected(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 119–146

```
121 Объявляет — FVector2D ScreenNodePosition = FVector2D(MyGeometry.AbsolutePosition);
124 Объявляет — bool bDragOnMarker = false;
125 Записывает в bBeingDragged значение true
127 Если (GetDurationSize() > 0.0f)
131   Объявляет — ENotifyStateHandleHit::Type MarkerHit = DurationHandleHitTest(LastMouseDownPosition);
132   Если (MarkerHit == ENotifyStateHandleHit::Start || MarkerHit == ENotifyStateHandleHit::End)
134     Записывает в bDragOnMarker значение true
135     Записывает в bBeingDragged значение false
136     Записывает в CurrentDragHandle значение MarkerHit
139     Вызывает check(DragMarkerTransactionIdx == INDEX_NONE)
140     Записывает в DragMarkerTransactionIdx значение GEditor->BeginTransaction(NSLOCTEXT("AnimNotifyNode", "StateNodeDragTransation", "Drag State Node Marker"))
141     Вызывает Sequence->Modify()
145 Возвращает OnNodeDragStarted.Execute(SharedThis(this), MouseEvent, ScreenNodePosition, bDragOnMarker)
```

<a id="sym-1071535"></a>

## SAnimNotifyNode::GetNotifyColor

Source/Editor/Persona/Private/SAnimNotifyNode.cpp, строка 148 · function

```
FLinearColor SAnimNotifyNode::GetNotifyColor() const
```

AST · строки 148–156

```
150 Объявляет — TOptional<FLinearColor> Color = NodeObjectInterface->GetEditorColor();
151 Объявляет — FLinearColor BaseColor = Color.Get(FLinearColor(1, 1, 0.5f));
153 Записывает в BaseColor.A значение 0.67f
155 Возвращает BaseColor
```

<a id="sym-1071536"></a>

## SAnimNotifyNode::GetNotifyText

Source/Editor/Persona/Private/SAnimNotifyNode.cpp, строка 158 · function

```
FText SAnimNotifyNode::GetNotifyText() const
```

AST · строки 158–162

```
161 Возвращает FText::FromName( NodeObjectInterface->GetName() )
```

<a id="sym-1071537"></a>

## SAnimNotifyNode::GetNodeTooltip

Source/Editor/Persona/Private/SAnimNotifyNode.cpp, строка 164 · function

```
FText SAnimNotifyNode::GetNodeTooltip() const
```

Возвращает результат NodeObjectInterface->GetNodeTooltip с аргументами Sequence. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 164–167

```
166 Возвращает NodeObjectInterface->GetNodeTooltip(Sequence)
```

<a id="sym-1071538"></a>

## SAnimNotifyNode::GetObjectBeingDisplayed

Source/Editor/Persona/Private/SAnimNotifyNode.cpp, строка 170 · function

```
UObject * SAnimNotifyNode::GetObjectBeingDisplayed() const
```

AST · строки 170–174

```
172 Объявляет — TOptional<UObject*> Object = NodeObjectInterface->GetObjectBeingDisplayed();
173 Возвращает Object.Get(Sequence)
```

<a id="sym-1071539"></a>

## SAnimNotifyNode::DropCancelled

Source/Editor/Persona/Private/SAnimNotifyNode.cpp, строка 176 · function

```
void SAnimNotifyNode::DropCancelled()
```

Выполняет присваивание bBeingDragged из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 176–179

```
178 Записывает в bBeingDragged значение false
```

<a id="sym-1071540"></a>

## SAnimNotifyNode::ComputeDesiredSize

Source/Editor/Persona/Private/SAnimNotifyNode.cpp, строка 181 · function

```
FVector2D SAnimNotifyNode::ComputeDesiredSize(float) const
```

Возвращает результат GetSize без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 181–184

```
183 Возвращает GetSize()
```

<a id="sym-1071541"></a>

## SAnimNotifyNode::HitTest

Source/Editor/Persona/Private/SAnimNotifyNode.cpp, строка 186 · function

```
bool SAnimNotifyNode::HitTest(const FGeometry & AllottedGeometry,FVector2D MouseLocalPose) const
```

AST · строки 186–193

```
188 Объявляет — FVector2D Position = GetWidgetPosition();
189 Объявляет — FVector2D Size = GetSize();
191 Возвращает MouseLocalPose.ComponentwiseAllGreaterOrEqual(Position) && MouseLocalPose.ComponentwiseAllLessOrEqual(Position + Size)
```

<a id="sym-1071542"></a>

## SAnimNotifyNode::DurationHandleHitTest

Source/Editor/Persona/Private/SAnimNotifyNode.cpp, строка 195 · function

```
ENotifyStateHandleHit::Type SAnimNotifyNode::DurationHandleHitTest(const FVector2D & CursorTrackPosition) const
```

AST · строки 195–229

```
197 Объявляет — ENotifyStateHandleHit::Type MarkerHit = ENotifyStateHandleHit::None;
200 Если (NotifyDurationSizeX > 0.0f)
203   Объявляет — const double ScrubHandleHalfWidth = ScrubHandleSize.X / 2.0f;
206   Объявляет — const FVector2D NotifyNodePosition(NotifyScrubHandleCentre - ScrubHandleHalfWidth, 0.0);
207   Объявляет — const FVector2D NotifyNodeSize(NotifyDurationSizeX + ScrubHandleHalfWidth * 2.0, NotifyHeight);
209   Объявляет — const FVector2D MouseRelativePosition(CursorTrackPosition - GetWidgetPosition());
211   Если (MouseRelativePosition.ComponentwiseAllGreaterThan(NotifyNodePosition) && MouseRelativePosition.ComponentwiseAllLessThan(NotifyNodePosition + NotifyNodeSize))
215     Если (MouseRelativePosition.X <= (NotifyNodePosition.X + ScrubHandleSize.X))
218       Записывает в MarkerHit значение ENotifyStateHandleHit::Start
220     Иначе
220       Если (MouseRelativePosition.X >= (NotifyNodePosition.X + NotifyNodeSize.X - ScrubHandleSize.X))
223         Записывает в MarkerHit значение ENotifyStateHandleHit::End
228 Возвращает MarkerHit
```

<a id="sym-1071543"></a>

## SAnimNotifyNode::UpdateSizeAndPosition

Source/Editor/Persona/Private/SAnimNotifyNode.cpp, строка 231 · function

```
void SAnimNotifyNode::UpdateSizeAndPosition(const FGeometry & AllottedGeometry)
```

AST · строки 231–273

```
233 Объявляет — FTrackScaleInfo ScaleInfo(ViewInputMin.Get(), ViewInputMax.Get(), 0, 0, AllottedGeometry.Size);
236 Записывает в CachedAllotedGeometrySize значение AllottedGeometry.Size * AllottedGeometry.Scale
238 Записывает в NotifyTimePositionX значение ScaleInfo.InputToLocalX(NodeObjectInterface->GetTime())
239 Записывает в NotifyDurationSizeX значение ScaleInfo.PixelsPerInput * NodeObjectInterface->GetDuration()
241 Объявляет — const TSharedRef< FSlateFontMeasure > FontMeasureService = FSlateApplication::Get().GetRenderer()->GetFontMeasureService();
242 Записывает в TextSize значение FontMeasureService->Measure( GetNotifyText(), Font )
243 Записывает в LabelWidth значение static_cast<float>(TextSize.X + (TextBorderSize.X * 2.0) + (ScrubHandleSize.X / 2.0))
245 Объявляет — const bool bDrawBranchingPoint = NodeObjectInterface->IsBranchingPoint();
246 Записывает в BranchingPointIconSize значение FVector2D(TextSize.Y, TextSize.Y)
247 Если (bDrawBranchingPoint)
249   Обновляет LabelWidth операцией += с static_cast<float>(BranchingPointIconSize.X + TextBorderSize.X) * 2.f
253 Объявляет — const float NotifyHandleBoxWidth = static_cast<float>(FMath::Max(ScrubHandleSize.X, AlignmentMarkerSize.X * 2));
256 Объявляет — const float LeftEdgeToNotify = NotifyTimePositionX;
257 Объявляет — const float RightEdgeToNotify = static_cast<float>(AllottedGeometry.Size.X) - NotifyTimePositionX;
258 Записывает в bDrawTooltipToRight значение NotifyDurationSizeX > 0.0f || ((RightEdgeToNotify > LabelWidth) || (RightEdgeToNotify > LeftEdgeToNotify))
261 Записывает в WidgetX значение bDrawTooltipToRight ? (NotifyTimePositionX - (NotifyHandleBoxWidth / 2.f)) : (NotifyTimePositionX - LabelWidth)
262 Записывает в WidgetSize значение bDrawTooltipToRight ? FVector2D((NotifyDurationSizeX > 0.0f ? NotifyDurationSizeX : FMath::Max(LabelWidth, NotifyDurationSizeX)), NotifyHeight) : FVector2D((LabelWidth + NotifyDurationSizeX), NotifyHeight)
263 Обновляет WidgetSize.X операцией += с NotifyHandleBoxWidth
265 Если (EndMarkerNodeOverlay.IsValid())
267   Объявляет — const FVector2D OverlaySize = EndMarkerNodeOverlay->GetDesiredSize();
268   Обновляет WidgetSize.X операцией += с OverlaySize.X
272 Записывает в NotifyScrubHandleCentre значение bDrawTooltipToRight ? NotifyHandleBoxWidth / 2.f : LabelWidth
```

<a id="sym-1071544"></a>

## SAnimNotifyNode::GetWidgetPosition

Source/Editor/Persona/Private/SAnimNotifyNode.cpp, строка 276 · function

```
FVector2D SAnimNotifyNode::GetWidgetPosition() const
```

Возвращает результат FVector2D с аргументами WidgetX, NotifyHeightOffset. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 276–279

```
278 Возвращает FVector2D(WidgetX, NotifyHeightOffset)
```

<a id="sym-1071545"></a>

## SAnimNotifyNode::GetNotifyPosition

Source/Editor/Persona/Private/SAnimNotifyNode.cpp, строка 281 · function

```
FVector2D SAnimNotifyNode::GetNotifyPosition() const
```

Возвращает результат FVector2D с аргументами NotifyTimePositionX, NotifyHeightOffset. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 281–284

```
283 Возвращает FVector2D(NotifyTimePositionX, NotifyHeightOffset)
```

<a id="sym-1071546"></a>

## SAnimNotifyNode::GetNotifyPositionOffset

Source/Editor/Persona/Private/SAnimNotifyNode.cpp, строка 286 · function

```
FVector2D SAnimNotifyNode::GetNotifyPositionOffset() const
```

AST · строки 286–289

```
288 Возвращает GetNotifyPosition() - GetWidgetPosition()
```

<a id="sym-1071547"></a>

## SAnimNotifyNode::GetSize

Source/Editor/Persona/Private/SAnimNotifyNode.cpp, строка 291 · function

```
FVector2D SAnimNotifyNode::GetSize() const
```

AST · строки 291–294

```
293 Возвращает WidgetSize
```

<a id="sym-1071548"></a>

## SAnimNotifyNode::OnPaint

Source/Editor/Persona/Private/SAnimNotifyNode.cpp, строка 296 · function

```
int32 SAnimNotifyNode::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

AST · строки 296–433

```
298 Объявляет — int32 MarkerLayer = LayerId + 1;
299 Объявляет — int32 ScrubHandleID = MarkerLayer + 1;
300 Объявляет — int32 TextLayerID = ScrubHandleID + 1;
301 Объявляет — int32 BranchPointLayerID = TextLayerID + 1;
303 Объявляет — FAnimNotifyEvent* AnimNotifyEvent = NodeObjectInterface->GetNotifyEvent();
306 Если (EndMarkerNodeOverlay.IsValid())
308   Объявляет — FVector2D MarkerSize = EndMarkerNodeOverlay->GetDesiredSize();
309   Объявляет — FVector2D MarkerOffset(NotifyDurationSizeX + MarkerSize.X * 0.5f + 5.0f, (NotifyHeight - MarkerSize.Y) * 0.5f);
310   Вызывает EndMarkerNodeOverlay->Paint(Args.WithNewParent(this), AllottedGeometry.MakeChild(MarkerSize, FSlateLayoutTransform(MarkerOffset)), MyCullingRect, OutDrawElements, LayerId, InWidgetStyle, bParentEnabled)
313 Объявляет — const FSlateBrush* StyleInfo = FAppStyle::GetBrush( TEXT("SpecialEditableTextImageNormal") );
315 Объявляет — FText Text = GetNotifyText();
316 Объявляет — FLinearColor NodeColor = SAnimNotifyNode::GetNotifyColor();
317 Объявляет — FLinearColor BoxColor = bSelected ? FAppStyle::GetSlateColor("SelectionColor").GetSpecifiedColor() : SAnimNotifyNode::GetNotifyColor();
319 Объявляет — const float HalfScrubHandleWidth = static_cast<float>(ScrubHandleSize.X) / 2.0f;
322 Если ( NotifyDurationSizeX > 0.f )
324   Объявляет — FVector2D DurationBoxSize = FVector2D(NotifyDurationSizeX, TextSize.Y + TextBorderSize.Y * 2.f);
325   Объявляет — FVector2D DurationBoxPosition = FVector2D(NotifyScrubHandleCentre, (NotifyHeight - TextSize.Y) * 0.5f);
326   Вызывает FSlateDrawElement::MakeBox( OutDrawElements, LayerId, AllottedGeometry.ToPaintGeometry(DurationBoxSize, FSlateLayoutTransform(DurationBoxPosition)), StyleInfo, ESlateDrawEffect::None, BoxColor)
334   Вызывает DrawScrubHandle(static_cast<float>(DurationBoxPosition.X + DurationBoxSize.X), OutDrawElements, ScrubHandleID, AllottedGeometry, MyCullingRect, NodeColor)
337   Если (AnimNotifyEvent && AnimNotifyEvent->EndTriggerTimeOffset != 0.f)
339     Объявляет — const float EndTime = AnimNotifyEvent->GetTime() + AnimNotifyEvent->GetDuration();
340     Если (EndTime != Sequence->GetPlayLength())
343       Объявляет — const float HandleCentre = NotifyDurationSizeX + (static_cast<float>(ScrubHandleSize.X) - 2.0f);
344       Вызывает DrawHandleOffset(AnimNotifyEvent->EndTriggerTimeOffset, HandleCentre, OutDrawElements, MarkerLayer, AllottedGeometry, MyCullingRect, NodeColor)
350 Объявляет — bool bDrawBranchingPoint = AnimNotifyEvent && AnimNotifyEvent->IsBranchingPoint();
353 Объявляет — FVector2D LabelSize = TextSize + TextBorderSize * 2.f;
354 Обновляет LabelSize.X операцией += с HalfScrubHandleWidth + (bDrawBranchingPoint ? (BranchingPointIconSize.X + TextBorderSize.X * 2.f) : 0.f)
356 Объявляет — FVector2D LabelPosition(bDrawTooltipToRight ? NotifyScrubHandleCentre : NotifyScrubHandleCentre - LabelSize.X, (NotifyHeight - TextSize.Y) * 0.5f);
358 Если ( NotifyDurationSizeX == 0.f )
360   Вызывает FSlateDrawElement::MakeBox( OutDrawElements, LayerId, AllottedGeometry.ToPaintGeometry(LabelSize, FSlateLayoutTransform(LabelPosition)), StyleInfo, ESlateDrawEffect::None, BoxColor)
370 Объявляет — FVector2D TextPosition = LabelPosition + TextBorderSize;
371 Если (bDrawTooltipToRight)
373   Обновляет TextPosition.X операцией += с HalfScrubHandleWidth
376 Объявляет — FVector2D DrawTextSize;
377 Записывает в DrawTextSize.X значение (NotifyDurationSizeX > 0.0f ? FMath::Min(NotifyDurationSizeX - (ScrubHandleSize.X + (bDrawBranchingPoint ? BranchingPointIconSize.X : 0)), TextSize.X) : TextSize.X)
378 Записывает в DrawTextSize.Y значение TextSize.Y
380 Если (bDrawBranchingPoint)
382   Обновляет TextPosition.X операцией += с BranchingPointIconSize.X
385 Объявляет — FPaintGeometry TextGeometry = AllottedGeometry.ToPaintGeometry(DrawTextSize, FSlateLayoutTransform(TextPosition));
386 Вызывает OutDrawElements.PushClip(FSlateClippingZone(TextGeometry))
388 Вызывает FSlateDrawElement::MakeText( OutDrawElements, TextLayerID, TextGeometry, Text, Font, ESlateDrawEffect::None, FLinearColor::Black )
398 Вызывает OutDrawElements.PopClip()
401 Если (bDrawBranchingPoint)
403   Объявляет — FVector2D BranchPointIconPos = LabelPosition + TextBorderSize;
404   Если (bDrawTooltipToRight)
406     Обновляет BranchPointIconPos.X операцией += с HalfScrubHandleWidth
408   Вызывает FSlateDrawElement::MakeBox( OutDrawElements, BranchPointLayerID, AllottedGeometry.ToPaintGeometry(BranchingPointIconSize, FSlateLayoutTransform(BranchPointIconPos)), FAppStyle::GetBrush(TEXT("AnimNotifyEditor.BranchingPoint")), ESlateDrawEffect::None, FLinearColor::White )
418 Вызывает DrawScrubHandle(NotifyScrubHandleCentre , OutDrawElements, ScrubHandleID, AllottedGeometry, MyCullingRect, NodeColor)
420 Если (AnimNotifyEvent && AnimNotifyEvent->TriggerTimeOffset != 0.f)
422   Объявляет — float NotifyTime = AnimNotifyEvent->GetTime();
423   Если (NotifyTime != 0.f && NotifyTime != Sequence->GetPlayLength())
425     Объявляет — float HandleCentre = NotifyScrubHandleCentre;
426     Объявляет — float &Offset = AnimNotifyEvent->TriggerTimeOffset;
428     Вызывает DrawHandleOffset(AnimNotifyEvent->TriggerTimeOffset, NotifyScrubHandleCentre, OutDrawElements, MarkerLayer, AllottedGeometry, MyCullingRect, NodeColor)
432 Возвращает TextLayerID
```

<a id="sym-1071549"></a>

## SAnimNotifyNode::OnMouseMove

Source/Editor/Persona/Private/SAnimNotifyNode.cpp, строка 435 · function

```
FReply SAnimNotifyNode::OnMouseMove(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 435–587

```
438 Если (!this->HasMouseCapture())
438   Возвращает FReply::Unhandled()
440 Если (CurrentDragHandle == ENotifyStateHandleHit::None)
443   Вызывает FSlateApplication::Get().ReleaseAllPointerCapture()
444   Возвращает FReply::Unhandled()
447 Объявляет — FTrackScaleInfo ScaleInfo(ViewInputMin.Get(), ViewInputMax.Get(), 0, 0, CachedAllotedGeometrySize);
449 Объявляет — const float XPositionInTrack = MyGeometry.AbsolutePosition.X - CachedTrackGeometry.AbsolutePosition.X;
450 Объявляет — const float TrackScreenSpaceXPosition = MyGeometry.AbsolutePosition.X - XPositionInTrack;
451 Объявляет — const float TrackScreenSpaceOrigin = static_cast<float>(CachedTrackGeometry.LocalToAbsolute(FVector2D(ScaleInfo.InputToLocalX(0.0f), 0.0f)).X);
452 Объявляет — const float TrackScreenSpaceLimit = static_cast<float>(CachedTrackGeometry.LocalToAbsolute(FVector2D(ScaleInfo.InputToLocalX(Sequence->GetPlayLength()), 0.0f)).X);
454 Если (CurrentDragHandle == ENotifyStateHandleHit::Start)
457   Объявляет — float OldDisplayTime = NodeObjectInterface->GetTime();
459   Если (MouseEvent.GetScreenSpacePosition().X >= TrackScreenSpaceXPosition && MouseEvent.GetScreenSpacePosition().X <= TrackScreenSpaceXPosition + CachedAllotedGeometrySize.X)
461     Объявляет — float NewDisplayTime = ScaleInfo.LocalXToInput((FVector2f(MouseEvent.GetScreenSpacePosition()) - MyGeometry.AbsolutePosition + XPositionInTrack).X);
462     Объявляет — const float NewDuration = NodeObjectInterface->GetDuration() + OldDisplayTime - NewDisplayTime;
465     Если (NewDuration < MinimumStateDuration)
467       Обновляет NewDisplayTime операцией -= с MinimumStateDuration - NewDuration
470     Вызывает NodeObjectInterface->SetTime(FMath::Max(0.0f, NewDisplayTime))
471     Вызывает NodeObjectInterface->SetDuration(NodeObjectInterface->GetDuration() + OldDisplayTime - NodeObjectInterface->GetTime())
473   Иначе
473     Если (NodeObjectInterface->GetDuration() > MinimumStateDuration)
475       Объявляет — float Overflow = HandleOverflowPan(MouseEvent.GetScreenSpacePosition(), TrackScreenSpaceXPosition, TrackScreenSpaceOrigin, TrackScreenSpaceLimit);
478       Записывает в ScaleInfo.ViewMinInput значение ViewInputMin.Get()
479       Записывает в ScaleInfo.ViewMaxInput значение ViewInputMax.Get()
481       Объявляет — float NewDisplayTime = ScaleInfo.LocalXToInput((FVector2f(MouseEvent.GetScreenSpacePosition()) - MyGeometry.AbsolutePosition + XPositionInTrack).X);
482       Вызывает NodeObjectInterface->SetTime(FMath::Max(0.0f, NewDisplayTime))
483       Вызывает NodeObjectInterface->SetDuration(NodeObjectInterface->GetDuration() + OldDisplayTime - NodeObjectInterface->GetTime())
486       Если (NodeObjectInterface->GetDuration() < MinimumStateDuration)
488         Объявляет — float EndTimeBefore = NodeObjectInterface->GetTime() + NodeObjectInterface->GetDuration();
489         Вызывает NodeObjectInterface->SetTime(NodeObjectInterface->GetTime() + NodeObjectInterface->GetDuration() - MinimumStateDuration)
490         Вызывает NodeObjectInterface->SetDuration(MinimumStateDuration)
491         Объявляет — float EndTimeAfter = NodeObjectInterface->GetTime() + NodeObjectInterface->GetDuration();
496   Если (FAnimNotifyEvent* AnimNotifyEvent = NodeObjectInterface->GetNotifyEvent())
498     Объявляет — float InputStartTime = AnimNotifyEvent->GetTime();
499     Объявляет — TOptional<EAnimEventTriggerOffsets::Type> OffsetForSnap;
500     Объявляет — float MarkerSnap = GetScrubHandleSnapPosition(InputStartTime, ENotifyStateHandleHit::Start, OffsetForSnap);
501     Если (MarkerSnap != -1.0f)
504       Объявляет — EAnimEventTriggerOffsets::Type Offset = EAnimEventTriggerOffsets::NoOffset;
505       Если (OffsetForSnap.IsSet())
507         Записывает в Offset значение OffsetForSnap.GetValue()
509       Иначе
511         Записывает в Offset значение (MarkerSnap < InputStartTime) ? EAnimEventTriggerOffsets::OffsetAfter : EAnimEventTriggerOffsets::OffsetBefore
514       Записывает в AnimNotifyEvent->TriggerTimeOffset значение GetTriggerTimeOffsetForType(Offset)
517       Записывает в OldDisplayTime значение AnimNotifyEvent->GetTime()
518       Вызывает AnimNotifyEvent->SetTime(MarkerSnap)
519       Вызывает AnimNotifyEvent->SetDuration(AnimNotifyEvent->GetDuration() + OldDisplayTime - AnimNotifyEvent->GetTime())
521     Иначе
523       Записывает в AnimNotifyEvent->TriggerTimeOffset значение GetTriggerTimeOffsetForType(EAnimEventTriggerOffsets::NoOffset)
527   Вызывает OnNotifyStateHandleBeingDragged.ExecuteIfBound(SharedThis(this), MouseEvent, CurrentDragHandle, NodeObjectInterface->GetTime())
529 Иначе
531   Если (MouseEvent.GetScreenSpacePosition().X >= TrackScreenSpaceXPosition && MouseEvent.GetScreenSpacePosition().X <= TrackScreenSpaceXPosition + CachedAllotedGeometrySize.X)
533     Объявляет — float NewDuration = ScaleInfo.LocalXToInput((FVector2f(MouseEvent.GetScreenSpacePosition()) - MyGeometry.AbsolutePosition + XPositionInTrack).X) - NodeObjectInterface->GetTime();
535     Вызывает NodeObjectInterface->SetDuration(FMath::Max(NewDuration, MinimumStateDuration))
537   Иначе
537     Если (NodeObjectInterface->GetDuration() > MinimumStateDuration)
539       Объявляет — float Overflow = HandleOverflowPan(MouseEvent.GetScreenSpacePosition(), TrackScreenSpaceXPosition, TrackScreenSpaceOrigin, TrackScreenSpaceLimit);
542       Записывает в ScaleInfo.ViewMinInput значение ViewInputMin.Get()
543       Записывает в ScaleInfo.ViewMaxInput значение ViewInputMax.Get()
545       Объявляет — float NewDuration = ScaleInfo.LocalXToInput((FVector2f(MouseEvent.GetScreenSpacePosition()) - MyGeometry.AbsolutePosition + XPositionInTrack).X) - NodeObjectInterface->GetTime();
546       Вызывает NodeObjectInterface->SetDuration(FMath::Max(NewDuration, MinimumStateDuration))
549   Если (NodeObjectInterface->GetTime() + NodeObjectInterface->GetDuration() > Sequence->GetPlayLength())
551     Вызывает NodeObjectInterface->SetDuration(Sequence->GetPlayLength() - NodeObjectInterface->GetTime())
555   Если (FAnimNotifyEvent* AnimNotifyEvent = NodeObjectInterface->GetNotifyEvent())
557     Объявляет — float InputEndTime = AnimNotifyEvent->GetTime() + AnimNotifyEvent->GetDuration();
558     Объявляет — TOptional<EAnimEventTriggerOffsets::Type> OffsetForSnap;
559     Объявляет — float MarkerSnap = GetScrubHandleSnapPosition(InputEndTime, ENotifyStateHandleHit::End, OffsetForSnap);
560     Если (MarkerSnap != -1.0f)
563       Объявляет — EAnimEventTriggerOffsets::Type Offset = EAnimEventTriggerOffsets::NoOffset;
564       Если (OffsetForSnap.IsSet())
566         Записывает в Offset значение OffsetForSnap.GetValue()
568       Иначе
570         Записывает в Offset значение (MarkerSnap < InputEndTime) ? EAnimEventTriggerOffsets::OffsetAfter : EAnimEventTriggerOffsets::OffsetBefore
572       Записывает в AnimNotifyEvent->EndTriggerTimeOffset значение GetTriggerTimeOffsetForType(Offset)
575       Вызывает AnimNotifyEvent->SetDuration(MarkerSnap - AnimNotifyEvent->GetTime())
577     Иначе
579       Записывает в AnimNotifyEvent->EndTriggerTimeOffset значение GetTriggerTimeOffsetForType(EAnimEventTriggerOffsets::NoOffset)
583   Вызывает OnNotifyStateHandleBeingDragged.ExecuteIfBound(SharedThis(this), MouseEvent, CurrentDragHandle, (NodeObjectInterface->GetTime() + NodeObjectInterface->GetDuration()))
586 Возвращает FReply::Handled()
```

<a id="sym-1071550"></a>

## SAnimNotifyNode::OnMouseButtonUp

Source/Editor/Persona/Private/SAnimNotifyNode.cpp, строка 589 · function

```
FReply SAnimNotifyNode::OnMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 589–615

```
591 Объявляет — bool bLeftButton = MouseEvent.GetEffectingButton() == EKeys::LeftMouseButton;
593 Если (bLeftButton && CurrentDragHandle != ENotifyStateHandleHit::None)
596   Записывает в CurrentDragHandle значение ENotifyStateHandleHit::None
599   Вызывает OnSelectionChanged.ExecuteIfBound()
602   Вызывает check(DragMarkerTransactionIdx != INDEX_NONE)
603   Вызывает GEditor->EndTransaction()
604   Записывает в DragMarkerTransactionIdx значение INDEX_NONE
606   Вызывает Sequence->PostEditChange()
607   Вызывает Sequence->MarkPackageDirty()
609   Вызывает OnUpdatePanel.ExecuteIfBound()
611   Возвращает FReply::Handled().ReleaseMouseCapture()
614 Возвращает FReply::Unhandled()
```

<a id="sym-1071551"></a>

## SAnimNotifyNode::GetScrubHandleSnapPosition

Source/Editor/Persona/Private/SAnimNotifyNode.cpp, строка 617 · function

```
float SAnimNotifyNode::GetScrubHandleSnapPosition(float NotifyInputX,ENotifyStateHandleHit::Type HandleToCheck,TOptional<EAnimEventTriggerOffsets::Type> & OffsetForSnap)
```

AST · строки 617–646

```
619 Объявляет — FTrackScaleInfo ScaleInfo(ViewInputMin.Get(), ViewInputMax.Get(), 0, 0, CachedAllotedGeometrySize);
621 Объявляет — const float MaxSnapDist = 5.0f;
623 Если (OnSnapPosition.IsBound() && !FSlateApplication::Get().GetModifierKeys().IsControlDown() && ScaleInfo.PixelsPerInput > 0.0f)
625   Объявляет — FName SnapType = NAME_None;
626   Если (OnSnapPosition.Execute(NotifyInputX, MaxSnapDist / ScaleInfo.PixelsPerInput, TArrayView<const FName>(), SnapType))
628     Объявляет — static const FName MontageSectionSnapTypeName("MontageSection");
629     Если (SnapType == MontageSectionSnapTypeName)
631       Если (HandleToCheck == ENotifyStateHandleHit::Start)
633         Записывает в OffsetForSnap значение EAnimEventTriggerOffsets::OffsetAfter
635       Иначе
635         Если (HandleToCheck == ENotifyStateHandleHit::End)
637           Записывает в OffsetForSnap значение EAnimEventTriggerOffsets::OffsetBefore
641     Возвращает NotifyInputX
645 Возвращает -1.0f
```

<a id="sym-1071552"></a>

## SAnimNotifyNode::OnFocusReceived

Source/Editor/Persona/Private/SAnimNotifyNode.cpp, строка 648 · function

```
FReply SAnimNotifyNode::OnFocusReceived(const FGeometry & MyGeometry,const FFocusEvent & InFocusEvent)
```

AST · строки 648–651

```
650 Возвращает FReply::Handled().SetUserFocus(AsShared(), EFocusCause::SetDirectly, true)
```

<a id="sym-1071553"></a>

## SAnimNotifyNode::HandleOverflowPan

Source/Editor/Persona/Private/SAnimNotifyNode.cpp, строка 653 · function

```
float SAnimNotifyNode::HandleOverflowPan(const FVector2D & ScreenCursorPos,float TrackScreenSpaceXPosition,float TrackScreenSpaceMin,float TrackScreenSpaceMax)
```

AST · строки 653–671

```
655 Объявляет — float Overflow = 0.0f;
657 Если (ScreenCursorPos.X < TrackScreenSpaceXPosition && TrackScreenSpaceXPosition > TrackScreenSpaceMin - 10.0f)
660   Записывает в Overflow значение FMath::Min(static_cast<float>(ScreenCursorPos.X) - TrackScreenSpaceXPosition, -10.0f)
662 Иначе
662   Если (ScreenCursorPos.X > CachedAllotedGeometrySize.X && (TrackScreenSpaceXPosition + CachedAllotedGeometrySize.X) < TrackScreenSpaceMax + 10.0f)
665     Записывает в Overflow значение FMath::Max(static_cast<float>(ScreenCursorPos.X) - (TrackScreenSpaceXPosition + static_cast<float>(CachedAllotedGeometrySize.X)), 10.0f)
668 Вызывает PanTrackRequest.ExecuteIfBound(static_cast<int32>(Overflow), CachedAllotedGeometrySize)
670 Возвращает Overflow
```

<a id="sym-1071554"></a>

## SAnimNotifyNode::DrawScrubHandle

Source/Editor/Persona/Private/SAnimNotifyNode.cpp, строка 673 · function

```
void SAnimNotifyNode::DrawScrubHandle(float ScrubHandleCentre,FSlateWindowElementList & OutDrawElements,int32 ScrubHandleID,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FLinearColor NodeColour) const
```

AST · строки 673–693

```
675 Объявляет — FVector2D ScrubHandlePosition(ScrubHandleCentre - ScrubHandleSize.X / 2.0f, (NotifyHeight - ScrubHandleSize.Y) / 2.f);
676 Вызывает FSlateDrawElement::MakeBox( OutDrawElements, ScrubHandleID, AllottedGeometry.ToPaintGeometry(ScrubHandleSize, FSlateLayoutTransform(ScrubHandlePosition)), FAppStyle::GetBrush( TEXT( "Sequencer.KeyDiamond" ) ), ESlateDrawEffect::None, NodeColour )
685 Вызывает FSlateDrawElement::MakeBox( OutDrawElements, ScrubHandleID, AllottedGeometry.ToPaintGeometry(ScrubHandleSize, FSlateLayoutTransform(ScrubHandlePosition)), FAppStyle::GetBrush( TEXT( "Sequencer.KeyDiamondBorder" ) ), ESlateDrawEffect::None, bSelected ? FAppStyle::GetSlateColor("SelectionColor").GetSpecifiedColor() : FLinearColor::Black )
```

<a id="sym-1071555"></a>

## SAnimNotifyNode::DrawHandleOffset

Source/Editor/Persona/Private/SAnimNotifyNode.cpp, строка 695 · function

```
void SAnimNotifyNode::DrawHandleOffset(const float & Offset,const float & HandleCentre,FSlateWindowElementList & OutDrawElements,int32 MarkerLayer,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FLinearColor NodeColor) const
```

AST · строки 695–718

```
697 Объявляет — FVector2D MarkerPosition;
698 Объявляет — FVector2D MarkerSize = AlignmentMarkerSize;
700 Если (Offset < 0.f)
702   Вызывает MarkerPosition.Set( HandleCentre - AlignmentMarkerSize.X, (NotifyHeight - AlignmentMarkerSize.Y) / 2.f)
704 Иначе
706   Вызывает MarkerPosition.Set( HandleCentre + AlignmentMarkerSize.X, (NotifyHeight - AlignmentMarkerSize.Y) / 2.f)
707   Записывает в MarkerSize.X значение -AlignmentMarkerSize.X
710 Вызывает FSlateDrawElement::MakeBox( OutDrawElements, MarkerLayer, AllottedGeometry.ToPaintGeometry(MarkerSize, FSlateLayoutTransform(MarkerPosition)), FAppStyle::GetBrush( TEXT( "Sequencer.Timeline.NotifyAlignmentMarker" ) ), ESlateDrawEffect::None, NodeColor )
```

<a id="sym-1071556"></a>

## SAnimNotifyNode::Tick

Source/Editor/Persona/Private/SAnimNotifyNode.cpp, строка 720 · function

```
void SAnimNotifyNode::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 720–723

```
722 Записывает в ScreenPosition значение FVector2D(AllottedGeometry.AbsolutePosition)
```

<a id="sym-1071557"></a>

## SAnimNotifyNode::OnFocusLost

Source/Editor/Persona/Private/SAnimNotifyNode.cpp, строка 725 · function

```
void SAnimNotifyNode::OnFocusLost(const FFocusEvent & InFocusEvent)
```

AST · строки 725–736

```
727 Если (CurrentDragHandle != ENotifyStateHandleHit::None)
730   Записывает в CurrentDragHandle значение ENotifyStateHandleHit::None
732   Вызывает check(DragMarkerTransactionIdx != INDEX_NONE)
733   Вызывает GEditor->EndTransaction()
734   Записывает в DragMarkerTransactionIdx значение INDEX_NONE
```

<a id="sym-1071558"></a>

## SAnimNotifyNode::SupportsKeyboardFocus

Source/Editor/Persona/Private/SAnimNotifyNode.cpp, строка 738 · function

```
bool SAnimNotifyNode::SupportsKeyboardFocus() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 738–743

```
742 Возвращает true
```

<a id="sym-1071559"></a>

## SAnimNotifyNode::OnCursorQuery

Source/Editor/Persona/Private/SAnimNotifyNode.cpp, строка 745 · function

```
FCursorReply SAnimNotifyNode::OnCursorQuery(const FGeometry & MyGeometry,const FPointerEvent & CursorEvent) const
```

AST · строки 745–762

```
748 Если (IsHovered() && GetDurationSize() > 0.0f)
750   Объявляет — const FVector2D RelMouseLocation = MyGeometry.AbsoluteToLocal(CursorEvent.GetScreenSpacePosition());
752   Объявляет — const float HandleHalfWidth = static_cast<float>(ScrubHandleSize.X / 2.0);
753   Объявляет — const float DistFromFirstHandle = FMath::Abs(static_cast<float>(RelMouseLocation.X) - NotifyScrubHandleCentre);
754   Объявляет — const float DistFromSecondHandle = FMath::Abs(static_cast<float>(RelMouseLocation.X) - (NotifyScrubHandleCentre + NotifyDurationSizeX));
756   Если (DistFromFirstHandle < HandleHalfWidth || DistFromSecondHandle < HandleHalfWidth || CurrentDragHandle != ENotifyStateHandleHit::None)
758     Возвращает FCursorReply::Cursor(EMouseCursor::ResizeLeftRight)
761 Возвращает FCursorReply::Unhandled()
```

<a id="sym-1071560"></a>

## DECLARE_DELEGATE_FourParams

Source/Editor/Persona/Private/SAnimNotifyPanel.cpp, строка 62 · function

```
FCopyNodes DECLARE_DELEGATE_FourParams(FPasteNodes,SAnimNotifyTrack *,float,ENotifyPasteMode::Type,ENotifyPasteMultipleMode::Type)
```

Границы Ctags · строки 62–96

```
68 Записывает в OutBuffer значение NULL
69 Записывает в OutOriginalTime значение -1.f
71 Вызывает FPlatformApplicationMisc::ClipboardPaste(OutPropertyString)
73 Если (!OutPropertyString.IsEmpty())
76   Объявляет — const FString HeaderString(TEXT("COPY_ANIMNOTIFYEVENT"));
79   Если (OutPropertyString.StartsWith(HeaderString) && OutPropertyString.Len() > HeaderString.Len())
81     Объявляет — int32 HeaderSize = HeaderString.Len();
82     Записывает в OutBuffer значение *OutPropertyString
83     Обновляет OutBuffer операцией += с HeaderSize
85     Объявляет — FString ReadLine;
87     Вызывает FParse::Line(&OutBuffer, ReadLine)
88     Вызывает FParse::Value(*ReadLine, TEXT("OriginalTime="), OutOriginalTime)
89     Вызывает FParse::Value(*ReadLine, TEXT("OriginalLength="), OutOriginalLength)
90     Вызывает FParse::Value(*ReadLine, TEXT("TrackSpan="), OutTrackSpan)
91     Возвращает true
95 Возвращает false
```

<a id="sym-1071561"></a>

## SAnimNotifyPair::SLATE_BEGIN_ARGS

Source/Editor/Persona/Private/SAnimNotifyPanel.cpp, строка 102 · function

```
SAnimNotifyPair::SLATE_BEGIN_ARGS(SAnimNotifyPair)
```

AST · строки 102–103

```
103 Пустое тело функции.
```

<a id="sym-1071562"></a>

## SAnimNotifyPair::SLATE_NAMED_SLOT

Source/Editor/Persona/Private/SAnimNotifyPanel.cpp, строка 105 · prototype

```
SAnimNotifyPair::SLATE_NAMED_SLOT(FArguments,LeftContent)
```

[Одноимённые определения макроса](macros.md#macro-1812)

<a id="sym-1071563"></a>

## SAnimNotifyPair::SLATE_EVENT

Source/Editor/Persona/Private/SAnimNotifyPanel.cpp, строка 108 · prototype

```
SAnimNotifyPair::SLATE_EVENT(FOnGetTimingNodeVisibilityForNode,OnGetTimingNodeVisibilityForNode)
```

[Одноимённые определения макроса](macros.md#macro-1810)

<a id="sym-1071564"></a>

## SAnimNotifyPair::GetWidgetPaddingLeft

Source/Editor/Persona/Private/SAnimNotifyPanel.cpp, строка 114 · prototype

```
float SAnimNotifyPair::GetWidgetPaddingLeft()
```

[Разбор связанной реализации](symbols-1072.md#sym-1071566)

<a id="sym-1071565"></a>

## SAnimNotifyPair::Construct

Source/Editor/Persona/Private/SAnimNotifyPanel.cpp, строка 121 · function

```
void SAnimNotifyPair::Construct(const FArguments & InArgs)
```

AST · строки 121–150

```
123 Записывает в NodePtr значение InArgs._Node
124 Записывает в PairedWidget значение InArgs._LeftContent.Widget
125 Вызывает check(NodePtr.IsValid())
126 Вызывает check(PairedWidget.IsValid())
128 Объявляет — float ScaleMult = 1.0f;
129 Объявляет — FVector2D NodeSize = NodePtr->ComputeDesiredSize(ScaleMult);
130 Вызывает SetVisibility(EVisibility::SelfHitTestInvisible)
132 Операция — this->ChildSlot [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() [ SNew(SBox) .HAlign(EHorizontalAlignment::HAlign_Center) .VAlign(EVerticalAlignment::VAlign_Center) [ PairedWidget->AsShared() ] ] + SHorizontalBox::Slot() [ NodePtr->AsShared() ] ]
```

<a id="sym-1071566"></a>

## SAnimNotifyPair::GetWidgetPaddingLeft

Source/Editor/Persona/Private/SAnimNotifyPanel.cpp, строка 152 · function

```
float SAnimNotifyPair::GetWidgetPaddingLeft()
```

AST · строки 152–155

```
154 Возвращает static_cast<float>(NodePtr->GetWidgetPosition().X - PairedWidget->GetDesiredSize().X)
```

<a id="sym-1071567"></a>

## SAnimNotifyTrack::SLATE_BEGIN_ARGS

Source/Editor/Persona/Private/SAnimNotifyPanel.cpp, строка 163 · function

```
SAnimNotifyTrack::SLATE_BEGIN_ARGS(SAnimNotifyTrack)
```

AST · строки 163–190

```
164 Инициализирует — : _Sequence(NULL) , _ViewInputMin() , _ViewInputMax() , _TrackIndex() , _TrackColor(FLinearColor::White) , _OnSelectionChanged() , _OnUpdatePanel() , _OnGetNotifyBlueprintData() , _OnGetNotifyStateBlueprintData() , _OnGetNotifyNativeClasses() , _OnGetNotifyStateNativeClasses() , _OnGetScrubValue() , _OnGetDraggedNodePos() , _OnNodeDragStarted() , _OnNotifyStateHandleBeingDragged() , _OnRequestTrackPan() , _OnRequestOffsetRefresh() , _OnDeleteNotify() , _OnGetIsAnimNotifySelectionValidForReplacement() , _OnReplaceSelectedWithNotify() , _OnReplaceSelectedWithBlueprintNotify() , _OnReplaceSelectedWithSyncMarker() , _OnDeselectAllNotifies() , _OnCopyNodes() , _OnPasteNodes() , _OnSetInputViewRange()
190 Пустое тело функции.
```

<a id="sym-1071568"></a>

## SAnimNotifyTrack::Construct

Source/Editor/Persona/Private/SAnimNotifyPanel.cpp, строка 230 · prototype

```
void SAnimNotifyTrack::Construct(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-1072.md#sym-1071654)

Комментарий исходника

```
Type used for list widget of tracks
```

<a id="sym-1071569"></a>

## SAnimNotifyTrack::Tick

Source/Editor/Persona/Private/SAnimNotifyPanel.cpp, строка 233 · function

```
void SAnimNotifyTrack::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

Передаёт управление UpdateCachedGeometry с аргументами  AllottedGeometry . Сам вызов записан как отдельная инструкция.

AST · строки 233–233

```
233 Вызывает UpdateCachedGeometry( AllottedGeometry )
```

<a id="sym-1071570"></a>

## SAnimNotifyTrack::OnPaint

Source/Editor/Persona/Private/SAnimNotifyPanel.cpp, строка 234 · prototype

```
int32 SAnimNotifyTrack::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

[Разбор связанной реализации](symbols-1072.md#sym-1071656)

<a id="sym-1071571"></a>

## SAnimNotifyTrack::OnCursorQuery

Source/Editor/Persona/Private/SAnimNotifyPanel.cpp, строка 235 · prototype

```
FCursorReply SAnimNotifyTrack::OnCursorQuery(const FGeometry & MyGeometry,const FPointerEvent & CursorEvent) const
```

[Разбор связанной реализации](symbols-1072.md#sym-1071657)

<a id="sym-1071572"></a>

## SAnimNotifyTrack::SupportsKeyboardFocus

Source/Editor/Persona/Private/SAnimNotifyPanel.cpp, строка 236 · function

```
bool SAnimNotifyTrack::SupportsKeyboardFocus() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 236–239

```
238 Возвращает true
```

<a id="sym-1071573"></a>

## SAnimNotifyTrack::Update

Source/Editor/Persona/Private/SAnimNotifyPanel.cpp, строка 245 · prototype

```
void SAnimNotifyTrack::Update()
```

[Разбор связанной реализации](symbols-1072.md#sym-1071700)

Комментарий исходника

```
Update the nodes to match the data that the panel is observing
```

<a id="sym-1071574"></a>

## SAnimNotifyTrack::GetCachedGeometry

Source/Editor/Persona/Private/SAnimNotifyPanel.cpp, строка 248 · function

```
const FGeometry & SAnimNotifyTrack::GetCachedGeometry() const
```

Границы Ctags · строки 248–248

```
248 Возвращает CachedGeometry
```

<a id="sym-1071575"></a>

## SAnimNotifyTrack::GetCachedScaleInfo

Source/Editor/Persona/Private/SAnimNotifyPanel.cpp, строка 250 · function

```
FTrackScaleInfo SAnimNotifyTrack::GetCachedScaleInfo() const
```

AST · строки 250–250

```
250 Возвращает FTrackScaleInfo(ViewInputMin.Get(), ViewInputMax.Get(), 0.f, 0.f, CachedGeometry.GetLocalSize())
```

<a id="sym-1071576"></a>

## SAnimNotifyTrack::HandleNodeDrop

Source/Editor/Persona/Private/SAnimNotifyPanel.cpp, строка 255 · prototype

```
void SAnimNotifyTrack::HandleNodeDrop(TSharedPtr<SAnimNotifyNode> Node,float Offset=0.0f)
```

[Разбор связанной реализации](symbols-1072.md#sym-1071709)

Комментарий исходника

```
Updates sequences when a notify node has been successfully dragged to a new position
@param Offset - Offset from the widget to the time handle
```

<a id="sym-1071577"></a>

## SAnimNotifyTrack::GetNumSelectedNodes

Source/Editor/Persona/Private/SAnimNotifyPanel.cpp, строка 258 · function

```
int32 SAnimNotifyTrack::GetNumSelectedNodes() const
```

Возвращает результат SelectedNodeIndices.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 258–258

```
258 Возвращает SelectedNodeIndices.Num()
```

<a id="sym-1071578"></a>

## SAnimNotifyTrack::GetTrackIndex

Source/Editor/Persona/Private/SAnimNotifyPanel.cpp, строка 261 · function

```
int32 SAnimNotifyTrack::GetTrackIndex() const
```

AST · строки 261–261

```
261 Возвращает TrackIndex
```

<a id="sym-1071579"></a>

## SAnimNotifyTrack::GetLastClickedTime

Source/Editor/Persona/Private/SAnimNotifyPanel.cpp, строка 264 · function

```
float SAnimNotifyTrack::GetLastClickedTime() const
```

AST · строки 264–264

```
264 Возвращает LastClickedTime
```

<a id="sym-1071580"></a>

## SAnimNotifyTrack::DisconnectSelectedNodesForDrag

Source/Editor/Persona/Private/SAnimNotifyPanel.cpp, строка 267 · prototype

```
void SAnimNotifyTrack::DisconnectSelectedNodesForDrag(TArray<TSharedPtr<SAnimNotifyNode>> & DragNodes)
```

[Разбор связанной реализации](symbols-1072.md#sym-1071710)

Комментарий исходника

```
Removes the node widgets from the track and adds them to the provided Array
```

<a id="sym-1071581"></a>

## SAnimNotifyTrack::AppendSelectionToSet

Source/Editor/Persona/Private/SAnimNotifyPanel.cpp, строка 270 · prototype

```
void SAnimNotifyTrack::AppendSelectionToSet(FGraphPanelSelectionSet & SelectionSet)
```

[Разбор связанной реализации](symbols-1072.md#sym-1071711)

Комментарий исходника

```
Adds our current selection to the provided set
```

<a id="sym-1071582"></a>

## SAnimNotifyTrack::AppendSelectionToArray

Source/Editor/Persona/Private/SAnimNotifyPanel.cpp, строка 272 · prototype

```
void SAnimNotifyTrack::AppendSelectionToArray(TArray<INotifyNodeObjectInterface * > & Selection) const
```

[Разбор связанной реализации](symbols-1072.md#sym-1071712)

Комментарий исходника

```
Adds our current selection to the provided array
```

<a id="sym-1071583"></a>

## SAnimNotifyTrack::AppendSelectedNodeWidgetsToArray

Source/Editor/Persona/Private/SAnimNotifyPanel.cpp, строка 274 · prototype

```
void SAnimNotifyTrack::AppendSelectedNodeWidgetsToArray(TArray<TSharedPtr<SAnimNotifyNode>> & NodeArray) const
```

[Разбор связанной реализации](symbols-1072.md#sym-1071715)

Комментарий исходника

```
Gets the currently selected SAnimNotifyNode instances
```

<a id="sym-1071584"></a>

## SAnimNotifyTrack::GetSelectedNotifyIndices

Source/Editor/Persona/Private/SAnimNotifyPanel.cpp, строка 276 · function

```
const TArray<int32> & SAnimNotifyTrack::GetSelectedNotifyIndices() const
```

Границы Ctags · строки 276–276

```
276 Возвращает SelectedNodeIndices
```

<a id="sym-1071585"></a>

## SAnimNotifyTrack::GetNodeObjectInterface

Source/Editor/Persona/Private/SAnimNotifyPanel.cpp, строка 278 · function

```
INotifyNodeObjectInterface * SAnimNotifyTrack::GetNodeObjectInterface(int32 NodeIndex)
```

AST · строки 278–278

```
278 Возвращает NotifyNodes[NodeIndex]->NodeObjectInterface
```

<a id="sym-1071586"></a>

## SAnimNotifyTrack::DeselectAllNotifyNodes

Source/Editor/Persona/Private/SAnimNotifyPanel.cpp, строка 283 · prototype

```
void SAnimNotifyTrack::DeselectAllNotifyNodes(bool bUpdateSelectionSet=true)
```

[Разбор связанной реализации](symbols-1072.md#sym-1071679)

Комментарий исходника

```
Deselects all currently selected notify nodes
@param bUpdateSelectionSet - Whether we should report a selection change to the panel
```

<a id="sym-1071587"></a>

## SAnimNotifyTrack::SelectNodesByGuid

Source/Editor/Persona/Private/SAnimNotifyPanel.cpp, строка 286 · prototype

```
void SAnimNotifyTrack::SelectNodesByGuid(const TSet<FGuid> & InGuids,bool bUpdateSelectionSet)
```

[Разбор связанной реализации](symbols-1072.md#sym-1071680)

Комментарий исходника

```
Select all nodes contained in the supplied Guid set.
```

<a id="sym-1071588"></a>

## SAnimNotifyTrack::GetNumNotifyNodes

Source/Editor/Persona/Private/SAnimNotifyPanel.cpp, строка 289 · function

```
int32 SAnimNotifyTrack::GetNumNotifyNodes() const
```

Возвращает результат NotifyNodes.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 289–289

```
289 Возвращает NotifyNodes.Num()
```

<a id="sym-1071589"></a>

## SAnimNotifyTrack::IsNodeSelected

Source/Editor/Persona/Private/SAnimNotifyPanel.cpp, строка 292 · function

```
bool SAnimNotifyTrack::IsNodeSelected(int32 NodeIndex) const
```

AST · строки 292–292

```
292 Возвращает NotifyNodes[NodeIndex]->bSelected
```

<a id="sym-1071590"></a>

## SAnimNotifyTrack::FindNotifyPropertyData

Source/Editor/Persona/Private/SAnimNotifyPanel.cpp, строка 295 · prototype

```
uint8 * SAnimNotifyTrack::FindNotifyPropertyData(UAnimSequenceBase * Sequence,int32 NotifyIndex,FArrayProperty * & ArrayProperty)
```

Комментарий исходника

```
get Property Data of one element (NotifyIndex) from Notifies property of Sequence
```

<a id="sym-1071591"></a>

## SAnimNotifyTrack::PasteSingleNotify

Source/Editor/Persona/Private/SAnimNotifyPanel.cpp, строка 298 · prototype

```
void SAnimNotifyTrack::PasteSingleNotify(FString & NotifyString,float PasteTime)
```

[Разбор связанной реализации](symbols-1072.md#sym-1071713)

Комментарий исходника

```
Paste a single Notify into this track from an exported string
```

<a id="sym-1071592"></a>

## SAnimNotifyTrack::PasteSingleSyncMarker

Source/Editor/Persona/Private/SAnimNotifyPanel.cpp, строка 301 · prototype

```
void SAnimNotifyTrack::PasteSingleSyncMarker(FString & MarkerString,float PasteTime)
```

[Разбор связанной реализации](symbols-1072.md#sym-1071714)

Комментарий исходника

```
Paste a single Sync Marker into this track from an exported string
```

<a id="sym-1071593"></a>

## SAnimNotifyTrack::RefreshMarqueeSelectedNodes

Source/Editor/Persona/Private/SAnimNotifyPanel.cpp, строка 304 · prototype

```
void SAnimNotifyTrack::RefreshMarqueeSelectedNodes(const FSlateRect & Rect,FNotifyMarqueeOperation & Marquee)
```

[Разбор связанной реализации](symbols-1072.md#sym-1071716)

Комментарий исходника

```
Uses the given track space rect and marquee information to refresh selection information
```

<a id="sym-1071594"></a>

## SAnimNotifyTrack::CreateNewBlueprintNotify

Source/Editor/Persona/Private/SAnimNotifyPanel.cpp, строка 307 · prototype

```
FAnimNotifyEvent & SAnimNotifyTrack::CreateNewBlueprintNotify(FString NewNotifyName,FString BlueprintPath,float StartTime)
```

[Разбор связанной реализации](symbols-1072.md#sym-1071664)

Комментарий исходника

```
Create new notifies
```

<a id="sym-1071595"></a>

## SAnimNotifyTrack::CreateNewNotify

Source/Editor/Persona/Private/SAnimNotifyPanel.cpp, строка 308 · prototype

```
FAnimNotifyEvent & SAnimNotifyTrack::CreateNewNotify(FString NewNotifyName,UClass * NotifyClass,float StartTime)
```

[Разбор связанной реализации](symbols-1072.md#sym-1071665)

<a id="sym-1071596"></a>

## SAnimNotifyTrack::GetBlueprintClassFromPath

Source/Editor/Persona/Private/SAnimNotifyPanel.cpp, строка 311 · prototype

```
TSubclassOf<UObject> SAnimNotifyTrack::GetBlueprintClassFromPath(FString BlueprintPath)
```

[Разбор связанной реализации](symbols-1072.md#sym-1071674)

Комментарий исходника

```
Get the Blueprint Class from the path of the Blueprint
```

<a id="sym-1071597"></a>

## SAnimNotifyTrack::MakeBlueprintNotifyName

Source/Editor/Persona/Private/SAnimNotifyPanel.cpp, строка 314 · prototype

```
FString SAnimNotifyTrack::MakeBlueprintNotifyName(const FString & InNotifyClassName)
```

[Разбор связанной реализации](symbols-1072.md#sym-1071717)

Комментарий исходника

```
Get the default Notify Name for a given blueprint notify asset
```

<a id="sym-1071598"></a>

## SAnimNotifyTrack::ClearNodeTooltips

Source/Editor/Persona/Private/SAnimNotifyPanel.cpp, строка 318 · prototype

```
void SAnimNotifyTrack::ClearNodeTooltips()
```

[Разбор связанной реализации](symbols-1072.md#sym-1071718)

Комментарий исходника

```
Need to make sure tool tips are cleared during node clear up so slate system won't
call into invalid notify.
```

<a id="sym-1071599"></a>

## SAnimNotifyTrack::FillNewNotifyMenu

Source/Editor/Persona/Private/SAnimNotifyPanel.cpp, строка 323 · prototype

```
void SAnimNotifyTrack::FillNewNotifyMenu(FMenuBuilder & MenuBuilderbool,bool bIsReplaceWithMenu=false)
```

[Разбор связанной реализации](symbols-1072.md#sym-1071660)

Комментарий исходника

```
Build up a "New Notify..." menu
```

<a id="sym-1071600"></a>

## SAnimNotifyTrack::FillNewNotifyStateMenu

Source/Editor/Persona/Private/SAnimNotifyPanel.cpp, строка 324 · prototype

```
void SAnimNotifyTrack::FillNewNotifyStateMenu(FMenuBuilder & MenuBuilder,bool bIsReplaceWithMenu=false)
```

[Разбор связанной реализации](symbols-1072.md#sym-1071659)

<a id="sym-1071601"></a>

## SAnimNotifyTrack::FillNewSyncMarkerMenu

Source/Editor/Persona/Private/SAnimNotifyPanel.cpp, строка 325 · prototype

```
void SAnimNotifyTrack::FillNewSyncMarkerMenu(FMenuBuilder & MenuBuilder,bool bIsReplaceWithMenu=false)
```

[Разбор связанной реализации](symbols-1072.md#sym-1071662)

<a id="sym-1071602"></a>

## SAnimNotifyTrack::OnAnimNotifyClassPicked

Source/Editor/Persona/Private/SAnimNotifyPanel.cpp, строка 326 · prototype

```
void SAnimNotifyTrack::OnAnimNotifyClassPicked(UClass * NotifyClass,bool bIsReplaceWithMenu=false)
```

[Разбор связанной реализации](symbols-1072.md#sym-1071658)

<a id="sym-1071603"></a>

## SAnimNotifyTrack::CreateNewBlueprintNotifyAtCursor

Source/Editor/Persona/Private/SAnimNotifyPanel.cpp, строка 329 · prototype

```
void SAnimNotifyTrack::CreateNewBlueprintNotifyAtCursor(FString NewNotifyName,FString BlueprintPath)
```

[Разбор связанной реализации](symbols-1072.md#sym-1071667)

Комментарий исходника

```
New notify functions
```

<a id="sym-1071604"></a>

## SAnimNotifyTrack::CreateNewNotifyAtCursor

Source/Editor/Persona/Private/SAnimNotifyPanel.cpp, строка 330 · prototype

```
void SAnimNotifyTrack::CreateNewNotifyAtCursor(FString NewNotifyName,UClass * NotifyClass)
```

[Разбор связанной реализации](symbols-1072.md#sym-1071668)

<a id="sym-1071605"></a>

## SAnimNotifyTrack::CreateNewSyncMarkerAtCursor

Source/Editor/Persona/Private/SAnimNotifyPanel.cpp, строка 331 · prototype

```
void SAnimNotifyTrack::CreateNewSyncMarkerAtCursor(FString NewSyncMarkerName)
```

[Разбор связанной реализации](symbols-1072.md#sym-1071669)

<a id="sym-1071606"></a>

## SAnimNotifyTrack::OnNewNotifyClicked

Source/Editor/Persona/Private/SAnimNotifyPanel.cpp, строка 332 · prototype

```
void SAnimNotifyTrack::OnNewNotifyClicked()
```

[Разбор связанной реализации](symbols-1072.md#sym-1071696)

<a id="sym-1071607"></a>

## SAnimNotifyTrack::OnNewSyncMarkerClicked

Source/Editor/Persona/Private/SAnimNotifyPanel.cpp, строка 333 · prototype

```
void SAnimNotifyTrack::OnNewSyncMarkerClicked()
```

[Разбор связанной реализации](symbols-1072.md#sym-1071697)

<a id="sym-1071608"></a>

## SAnimNotifyTrack::AddNewNotify

Source/Editor/Persona/Private/SAnimNotifyPanel.cpp, строка 334 · prototype

```
void SAnimNotifyTrack::AddNewNotify(const FText & NewNotifyName,ETextCommit::Type CommitInfo)
```

[Разбор связанной реализации](symbols-1072.md#sym-1071698)

<a id="sym-1071609"></a>

## SAnimNotifyTrack::AddNewSyncMarker

Source/Editor/Persona/Private/SAnimNotifyPanel.cpp, строка 335 · prototype

```
void SAnimNotifyTrack::AddNewSyncMarker(const FText & NewMarkerName,ETextCommit::Type CommitInfo)
```

[Разбор связанной реализации](symbols-1072.md#sym-1071699)

<a id="sym-1071610"></a>

## SAnimNotifyTrack::OnSetTriggerWeightNotifyClicked

Source/Editor/Persona/Private/SAnimNotifyPanel.cpp, строка 338 · prototype

```
void SAnimNotifyTrack::OnSetTriggerWeightNotifyClicked(int32 NotifyIndex)
```

Комментарий исходника

```
Trigger weight functions
```

<a id="sym-1071611"></a>

## SAnimNotifyTrack::SetTriggerWeight

Source/Editor/Persona/Private/SAnimNotifyPanel.cpp, строка 339 · prototype

```
void SAnimNotifyTrack::SetTriggerWeight(const FText & TriggerWeight,ETextCommit::Type CommitInfo,int32 NotifyIndex)
```

Реализация для этой записи пока не установлена.

<a id="sym-1071612"></a>

## SAnimNotifyTrack::ReplaceSelectedWithBlueprintNotify

Source/Editor/Persona/Private/SAnimNotifyPanel.cpp, строка 342 · prototype

```
void SAnimNotifyTrack::ReplaceSelectedWithBlueprintNotify(FString NewNotifyName,FString BlueprintPath)
```

[Разбор связанной реализации](symbols-1072.md#sym-1071670)

Комментарий исходника

```
"Replace with... " commands
```

<a id="sym-1071613"></a>

## SAnimNotifyTrack::ReplaceSelectedWithNotify

Source/Editor/Persona/Private/SAnimNotifyPanel.cpp, строка 343 · prototype

```
void SAnimNotifyTrack::ReplaceSelectedWithNotify(FString NewNotifyName,UClass * NotifyClass)
```

[Разбор связанной реализации](symbols-1072.md#sym-1071671)

<a id="sym-1071614"></a>

## SAnimNotifyTrack::ReplaceSelectedWithSyncMarker

Source/Editor/Persona/Private/SAnimNotifyPanel.cpp, строка 344 · prototype

```
void SAnimNotifyTrack::ReplaceSelectedWithSyncMarker(FString NewSyncMarkerName)
```

[Разбор связанной реализации](symbols-1072.md#sym-1071672)

<a id="sym-1071615"></a>

## SAnimNotifyTrack::IsValidToPlace

Source/Editor/Persona/Private/SAnimNotifyPanel.cpp, строка 345 · prototype

```
bool SAnimNotifyTrack::IsValidToPlace(UClass * NotifyClass) const
```

[Разбор связанной реализации](symbols-1072.md#sym-1071673)

<a id="sym-1071616"></a>

## SAnimNotifyTrack::IsSingleNodeSelected

Source/Editor/Persona/Private/SAnimNotifyPanel.cpp, строка 348 · prototype

```
bool SAnimNotifyTrack::IsSingleNodeSelected()
```

[Разбор связанной реализации](symbols-1072.md#sym-1071694)

Комментарий исходника

```
Whether we have one node selected
```

<a id="sym-1071617"></a>

## SAnimNotifyTrack::IsSingleNodeInClipboard

Source/Editor/Persona/Private/SAnimNotifyPanel.cpp, строка 350 · prototype

```
bool SAnimNotifyTrack::IsSingleNodeInClipboard()
```

[Разбор связанной реализации](symbols-1072.md#sym-1071695)

Комментарий исходника

```
Checks the clipboard for an anim notify buffer, and returns whether there's only one notify
```

<a id="sym-1071618"></a>

## SAnimNotifyTrack::CanPasteAnimNotify

Source/Editor/Persona/Private/SAnimNotifyPanel.cpp, строка 353 · prototype

```
bool SAnimNotifyTrack::CanPasteAnimNotify() const
```

[Разбор связанной реализации](symbols-1072.md#sym-1071689)

Комментарий исходника

```
Function to check whether it is possible to paste anim notify event
```

<a id="sym-1071619"></a>

## SAnimNotifyTrack::OnPasteNotifyClicked

Source/Editor/Persona/Private/SAnimNotifyPanel.cpp, строка 356 · prototype

```
void SAnimNotifyTrack::OnPasteNotifyClicked(ENotifyPasteMode::Type PasteMode,ENotifyPasteMultipleMode::Type MultiplePasteType=ENotifyPasteMultipleMode::Absolute)
```

[Разбор связанной реализации](symbols-1072.md#sym-1071690)

Комментарий исходника

```
Handler for context menu paste command
```

<a id="sym-1071620"></a>

## SAnimNotifyTrack::OnPasteNotifyTimeSet

Source/Editor/Persona/Private/SAnimNotifyPanel.cpp, строка 359 · prototype

```
void SAnimNotifyTrack::OnPasteNotifyTimeSet(const FText & TimeText,ETextCommit::Type CommitInfo)
```

Комментарий исходника

```
Handler for popup window asking the user for a paste time
```

<a id="sym-1071621"></a>

## SAnimNotifyTrack::OnPasteNotify

Source/Editor/Persona/Private/SAnimNotifyPanel.cpp, строка 362 · prototype

```
void SAnimNotifyTrack::OnPasteNotify(float TimeToPasteAt,ENotifyPasteMultipleMode::Type MultiplePasteType=ENotifyPasteMultipleMode::Absolute)
```

Комментарий исходника

```
Function to paste a previously copied notify
```

<a id="sym-1071622"></a>

## SAnimNotifyTrack::OnManageNotifies

Source/Editor/Persona/Private/SAnimNotifyPanel.cpp, строка 365 · prototype

```
void SAnimNotifyTrack::OnManageNotifies()
```

[Разбор связанной реализации](symbols-1072.md#sym-1071691)

Комментарий исходника

```
Provides direct access to the notify menu from the context menu
```

<a id="sym-1071623"></a>

## SAnimNotifyTrack::OnOpenNotifySource

Source/Editor/Persona/Private/SAnimNotifyPanel.cpp, строка 368 · prototype

```
void SAnimNotifyTrack::OnOpenNotifySource(UBlueprint * InSourceBlueprint) const
```

[Разбор связанной реализации](symbols-1072.md#sym-1071692)

Комментарий исходника

```
Opens the supplied blueprint in an editor
```

<a id="sym-1071624"></a>

## SAnimNotifyTrack::OnFindReferences

Source/Editor/Persona/Private/SAnimNotifyPanel.cpp, строка 371 · prototype

```
void SAnimNotifyTrack::OnFindReferences(FName InName,bool bInIsSyncMarker)
```

[Разбор связанной реализации](symbols-1072.md#sym-1071693)

Комментарий исходника

```
Filters the asset browser by the selected notify/sync marker
```

<a id="sym-1071625"></a>

## SAnimNotifyTrack::SelectTrackObjectNode

Source/Editor/Persona/Private/SAnimNotifyPanel.cpp, строка 379 · prototype

```
void SAnimNotifyTrack::SelectTrackObjectNode(int32 TrackNodeIndex,bool Append,bool bUpdateSelection=true)
```

[Разбор связанной реализации](symbols-1072.md#sym-1071676)

Комментарий исходника

```
Selects a node on the track. Supports multi selection
@param TrackNodeIndex - Index of the node to select.
@param Append - Whether to append to to current selection or start a new one.
@param bUpdateSelection - Whether to immediately inform Persona of a selection change
```

<a id="sym-1071626"></a>

## SAnimNotifyTrack::ToggleTrackObjectNodeSelectionStatus

Source/Editor/Persona/Private/SAnimNotifyPanel.cpp, строка 387 · prototype

```
void SAnimNotifyTrack::ToggleTrackObjectNodeSelectionStatus(int32 TrackNodeIndex,bool bUpdateSelection=true)
```

[Разбор связанной реализации](symbols-1072.md#sym-1071677)

Комментарий исходника

```
Toggles the selection status of a notify node, for example when
Control is held when clicking.
@param NotifyIndex - Index of the notify to toggle the selection status of
@param bUpdateSelection - Whether to immediately inform Persona of a selection change
```

<a id="sym-1071627"></a>

## SAnimNotifyTrack::DeselectTrackObjectNode

Source/Editor/Persona/Private/SAnimNotifyPanel.cpp, строка 394 · prototype

```
void SAnimNotifyTrack::DeselectTrackObjectNode(int32 TrackNodeIndex,bool bUpdateSelection=true)
```

[Разбор связанной реализации](symbols-1072.md#sym-1071678)

Комментарий исходника

```
Deselects requested notify node
@param NotifyIndex - Index of the notify node to deselect
@param bUpdateSelection - Whether to immediately inform Persona of a selection change
```

<a id="sym-1071628"></a>

## SAnimNotifyTrack::GetHitNotifyNode

Source/Editor/Persona/Private/SAnimNotifyPanel.cpp, строка 396 · prototype

```
int32 SAnimNotifyTrack::GetHitNotifyNode(const FGeometry & MyGeometry,const FVector2D & Position)
```

[Разбор связанной реализации](symbols-1072.md#sym-1071703)

<a id="sym-1071629"></a>

## SAnimNotifyTrack::SummonContextMenu

Source/Editor/Persona/Private/SAnimNotifyPanel.cpp, строка 398 · prototype

```
TSharedPtr<SWidget> SAnimNotifyTrack::SummonContextMenu(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1072.md#sym-1071681)

<a id="sym-1071630"></a>

## SAnimNotifyTrack::CreateContextMenuContent

Source/Editor/Persona/Private/SAnimNotifyPanel.cpp, строка 400 · prototype

```
UToolMenu * SAnimNotifyTrack::CreateContextMenuContent(FName BaseMenuName)
```

[Разбор связанной реализации](symbols-1072.md#sym-1071682)

<a id="sym-1071631"></a>

## SAnimNotifyTrack::ComputeDesiredSize

Source/Editor/Persona/Private/SAnimNotifyPanel.cpp, строка 402 · prototype

```
FVector2D SAnimNotifyTrack::ComputeDesiredSize(float) const
```

[Разбор связанной реализации](symbols-1072.md#sym-1071655)

<a id="sym-1071632"></a>

## SAnimNotifyTrack::OnMouseButtonUp

Source/Editor/Persona/Private/SAnimNotifyPanel.cpp, строка 403 · prototype

```
FReply SAnimNotifyTrack::OnMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1072.md#sym-1071675)

<a id="sym-1071633"></a>

## SAnimNotifyTrack::OnDrop

Source/Editor/Persona/Private/SAnimNotifyPanel.cpp, строка 405 · prototype

```
FReply SAnimNotifyTrack::OnDrop(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-1072.md#sym-1071708)

<a id="sym-1071634"></a>

## SAnimNotifyTrack::OnMouseButtonDown

Source/Editor/Persona/Private/SAnimNotifyPanel.cpp, строка 406 · prototype

```
FReply SAnimNotifyTrack::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1072.md#sym-1071706)

<a id="sym-1071635"></a>

## SAnimNotifyTrack::CalculateTime

Source/Editor/Persona/Private/SAnimNotifyPanel.cpp, строка 408 · prototype

```
float SAnimNotifyTrack::CalculateTime(const FGeometry & MyGeometry,FVector2D NodePos,bool bInputIsAbsolute=true)
```

[Разбор связанной реализации](symbols-1072.md#sym-1071707)

<a id="sym-1071636"></a>

## SAnimNotifyTrack::OnNotifyNodeDragStarted

Source/Editor/Persona/Private/SAnimNotifyPanel.cpp, строка 411 · prototype

```
FReply SAnimNotifyTrack::OnNotifyNodeDragStarted(TSharedRef<SAnimNotifyNode> NotifyNode,const FPointerEvent & MouseEvent,const FVector2D & ScreenNodePosition,const bool bDragOnMarker,int32 NotifyIndex)
```

[Разбор связанной реализации](symbols-1072.md#sym-1071704)

Комментарий исходника

```
Handler that is called when the user starts dragging a node
```

<a id="sym-1071637"></a>

## SAnimNotifyTrack::GetTimingNodeVisibility

Source/Editor/Persona/Private/SAnimNotifyPanel.cpp, строка 413 · prototype

```
const EVisibility SAnimNotifyTrack::GetTimingNodeVisibility(TSharedPtr<SAnimNotifyNode> NotifyNode)
```

[Разбор связанной реализации](symbols-1072.md#sym-1071719)

<a id="sym-1071638"></a>

## SAnimNotifyTrack::UpdateCachedGeometry

Source/Editor/Persona/Private/SAnimNotifyPanel.cpp, строка 426 · prototype

```
void SAnimNotifyTrack::UpdateCachedGeometry(const FGeometry & InGeometry)
```

[Разбор связанной реализации](symbols-1072.md#sym-1071720)

Комментарий исходника

```
Store the tracks geometry for later use
```

<a id="sym-1071639"></a>

## SAnimNotifyTrack::GetNotifyTrackPadding

Source/Editor/Persona/Private/SAnimNotifyPanel.cpp, строка 429 · function

```
FMargin SAnimNotifyTrack::GetNotifyTrackPadding(int32 NotifyIndex) const
```

AST · строки 429–434

```
431 Объявляет — const float LeftMargin = NotifyPairs[NotifyIndex]->GetWidgetPaddingLeft();
432 Объявляет — const float RightMargin = static_cast<float>(CachedGeometry.GetLocalSize().X - NotifyNodes[NotifyIndex]->GetWidgetPosition().X - NotifyNodes[NotifyIndex]->GetSize().X);
433 Возвращает FMargin(LeftMargin, 0, RightMargin, 0)
```

<a id="sym-1071640"></a>

## SAnimNotifyTrack::GetSyncMarkerTrackPadding

Source/Editor/Persona/Private/SAnimNotifyPanel.cpp, строка 437 · function

```
FMargin SAnimNotifyTrack::GetSyncMarkerTrackPadding(int32 SyncMarkerIndex) const
```

AST · строки 437–442

```
439 Объявляет — const float LeftMargin = static_cast<float>(NotifyNodes[SyncMarkerIndex]->GetWidgetPosition().X);
440 Объявляет — const float RightMargin = static_cast<float>(CachedGeometry.GetLocalSize().X - NotifyNodes[SyncMarkerIndex]->GetWidgetPosition().X - NotifyNodes[SyncMarkerIndex]->GetSize().X);
441 Возвращает FMargin(LeftMargin, 0, RightMargin, 0)
```

<a id="sym-1071641"></a>

## SAnimNotifyTrack::SendSelectionChanged

Source/Editor/Persona/Private/SAnimNotifyPanel.cpp, строка 445 · function

```
void SAnimNotifyTrack::SendSelectionChanged()
```

Передаёт управление OnSelectionChanged.ExecuteIfBound без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 445–448

```
447 Вызывает OnSelectionChanged.ExecuteIfBound()
```

<a id="sym-1071642"></a>

## SNotifyEdTrack::SLATE_BEGIN_ARGS

Source/Editor/Persona/Private/SAnimNotifyPanel.cpp, строка 531 · function

```
SNotifyEdTrack::SLATE_BEGIN_ARGS(SNotifyEdTrack)
```

AST · строки 531–544

```
532 Инициализирует — : _TrackIndex(INDEX_NONE) , _AnimNotifyPanel() , _Sequence() , _WidgetWidth() , _ViewInputMin() , _ViewInputMax() , _OnSelectionChanged() , _OnUpdatePanel() , _OnDeleteNotify() , _OnDeselectAllNotifies() , _OnCopyNodes() , _OnSetInputViewRange()
544 Пустое тело функции.
```

<a id="sym-1071643"></a>

## SNotifyEdTrack::SLATE_ARGUMENT

Source/Editor/Persona/Private/SAnimNotifyPanel.cpp, строка 545 · prototype

```
SNotifyEdTrack::SLATE_ARGUMENT(int32,TrackIndex)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-1071644"></a>

## SNotifyEdTrack::CanDeleteTrack

Source/Editor/Persona/Private/SAnimNotifyPanel.cpp, строка 575 · prototype

```
bool SNotifyEdTrack::CanDeleteTrack()
```

[Разбор связанной реализации](symbols-1072.md#sym-1071722)

<a id="sym-1071645"></a>

## SNotifyEdTrack::GetTrackName

Source/Editor/Persona/Private/SAnimNotifyPanel.cpp, строка 581 · function

```
FText SNotifyEdTrack::GetTrackName() const
```

AST · строки 581–590

```
583 Если (Sequence->AnimNotifyTracks.IsValidIndex(TrackIndex))
585   Возвращает FText::FromName(Sequence->AnimNotifyTracks[TrackIndex].TrackName)
589 Возвращает LOCTEXT("TrackName_Invalid", "Invalid Track")
```

<a id="sym-1071646"></a>

## FNotifyDragDropOp::FNotifyDragDropOp

Source/Editor/Persona/Private/SAnimNotifyPanel.cpp, строка 597 · function

```
FNotifyDragDropOp::FNotifyDragDropOp(float & InCurrentDragXPosition)
```

AST · строки 597–602

```
597 Инициализирует — : CurrentDragXPosition(InCurrentDragXPosition), SnapTime(-1.f), SelectionTimeLength(0.0f)
601 Пустое тело функции.
```

<a id="sym-1071647"></a>

## FNotifyDragDropOp::DRAG_DROP_OPERATOR_TYPE

Source/Editor/Persona/Private/SAnimNotifyPanel.cpp, строка 611 · function

```
FNotifyDragDropOp::DRAG_DROP_OPERATOR_TYPE(FNotifyDragDropOp,FDragDropOperation)
```

Границы Ctags · строки 611–638

```
615 Если ( bDropWasHandled == false )
617   Объявляет — int32 NumNodes = SelectedNodes.Num();
619   Объявляет — const FScopedTransaction Transaction(NumNodes > 0 ? LOCTEXT("MoveNotifiesEvent", "Move Anim Notifies") : LOCTEXT("MoveNotifyEvent", "Move Anim Notify"));
620   Вызывает Sequence->Modify()
622   Цикл — for(int32 CurrentNode = 0 ; CurrentNode < NumNodes ; ++CurrentNode)
624     Объявляет — TSharedPtr<SAnimNotifyNode> Node = SelectedNodes[CurrentNode];
625     Объявляет — float NodePositionOffset = NodeXOffsets[CurrentNode];
626     Объявляет — const FTrackClampInfo& ClampInfo = GetTrackClampInfo(Node->GetScreenPosition());
627     Вызывает ClampInfo.NotifyTrack->HandleNodeDrop(Node, NodePositionOffset)
628     Вызывает Node->DropCancelled()
631   Вызывает Sequence->PostEditChange()
632   Вызывает Sequence->MarkPackageDirty()
634   Вызывает OnUpdatePanel.ExecuteIfBound()
637 Вызывает FDragDropOperation::OnDrop(bDropWasHandled, MouseEvent)
```

<a id="sym-1071648"></a>

## FNotifyDragDropOp::OnDragged

Source/Editor/Persona/Private/SAnimNotifyPanel.cpp, строка 640 · function

```
void FNotifyDragDropOp::OnDragged(const class FDragDropEvent & DragDropEvent)
```

AST · строки 640–798

```
643 Записывает в SnappedNode значение NULL
645 Записывает в NodeGroupPosition значение DragDropEvent.GetScreenSpacePosition() + DragOffset
647 Объявляет — FTrackClampInfo* SelectionPositionClampInfo = &GetTrackClampInfo(DragDropEvent.GetScreenSpacePosition());
648 Если ((SelectionPositionClampInfo->NotifyTrack->GetTrackIndex() + TrackSpan) >= ClampInfos.Num())
651   Записывает в SelectionPositionClampInfo значение &ClampInfos[ClampInfos.Num() - TrackSpan - 1]
654 Объявляет — const FGeometry& TrackGeom = SelectionPositionClampInfo->NotifyTrack->GetCachedGeometry();
655 Объявляет — const FTrackScaleInfo& TrackScaleInfo = SelectionPositionClampInfo->NotifyTrack->GetCachedScaleInfo();
657 Объявляет — FVector2D SelectionBeginPosition = TrackGeom.LocalToAbsolute(TrackGeom.AbsoluteToLocal(NodeGroupPosition) + SelectedNodes[0]->GetNotifyPositionOffset());
659 Объявляет — float LocalTrackMin = TrackScaleInfo.InputToLocalX(0.0f);
660 Объявляет — float LocalTrackMax = TrackScaleInfo.InputToLocalX(Sequence->GetPlayLength());
661 Объявляет — float LocalTrackWidth = LocalTrackMax - LocalTrackMin;
664 Объявляет — float SnapMovement = 0.0f;
666 Объявляет — float SelectionBeginLocalPositionX = static_cast<float>(TrackGeom.AbsoluteToLocal(SelectionBeginPosition).X);
667 Объявляет — const float ClampedEnd = FMath::Clamp(SelectionBeginLocalPositionX + NodeGroupWidth, LocalTrackMin, LocalTrackMax);
668 Объявляет — const float ClampedBegin = FMath::Clamp(SelectionBeginLocalPositionX, LocalTrackMin, LocalTrackMax);
669 Если (ClampedBegin > SelectionBeginLocalPositionX)
671   Записывает в SelectionBeginLocalPositionX значение ClampedBegin
673 Иначе
673   Если (ClampedEnd < SelectionBeginLocalPositionX + NodeGroupWidth)
675     Записывает в SelectionBeginLocalPositionX значение ClampedEnd - NodeGroupWidth
678 Записывает в SelectionBeginPosition.X значение TrackGeom.LocalToAbsolute(FVector2D(SelectionBeginLocalPositionX, 0.0f)).X
681 Объявляет — bool bSnapped = false;
682 Цикл — for(int32 NodeIdx = 0 ; NodeIdx < SelectedNodes.Num() && !bSnapped; ++NodeIdx)
684   Объявляет — TSharedPtr<SAnimNotifyNode> CurrentNode = SelectedNodes[NodeIdx];
687   Вызывает CurrentNode->ClearLastSnappedTime()
689   Объявляет — const FTrackClampInfo& NodeClamp = GetTrackClampInfo(CurrentNode->GetScreenPosition());
691   Объявляет — FVector2D EventPosition = SelectionBeginPosition + FVector2D(TrackScaleInfo.PixelsPerInput * NodeTimeOffsets[NodeIdx], 0.0f);
694   Объявляет — FVector2D TrackNodePos = TrackGeom.AbsoluteToLocal(EventPosition);
695   Объявляет — const FVector2D OriginalNodePosition = TrackNodePos;
696   Объявляет — const float SequenceStart = TrackScaleInfo.InputToLocalX(0.f);
697   Объявляет — const float SequenceEnd = TrackScaleInfo.InputToLocalX(Sequence->GetPlayLength());
700   Записывает в SelectionBeginPosition.Y значение SelectionPositionClampInfo->TrackPos - 1.0f
702   Объявляет — float SnapX = GetSnapPosition(NodeClamp, static_cast<float>(TrackNodePos.X), bSnapped);
703   Если (FAnimNotifyEvent* CurrentEvent = CurrentNode->NodeObjectInterface->GetNotifyEvent())
705     Если (bSnapped)
707       Объявляет — EAnimEventTriggerOffsets::Type Offset = EAnimEventTriggerOffsets::NoOffset;
708       Если (SnapX == SequenceStart || SnapX == SequenceEnd)
710         Записывает в Offset значение SnapX > SequenceStart ? EAnimEventTriggerOffsets::OffsetBefore : EAnimEventTriggerOffsets::OffsetAfter
712       Иначе
714         Записывает в Offset значение (SnapX < TrackNodePos.X) ? EAnimEventTriggerOffsets::OffsetAfter : EAnimEventTriggerOffsets::OffsetBefore
717       Записывает в CurrentEvent->TriggerTimeOffset значение GetTriggerTimeOffsetForType(Offset)
718       Вызывает CurrentNode->SetLastSnappedTime(TrackScaleInfo.LocalXToInput(SnapX))
720       Если (SnapMovement == 0.0f)
722         Записывает в SnapMovement значение SnapX - static_cast<float>(TrackNodePos.X)
723         Записывает в TrackNodePos.X значение SnapX
724         Записывает в SnapTime значение TrackScaleInfo.LocalXToInput(SnapX)
725         Записывает в SnappedNode значение CurrentNode
727       Записывает в EventPosition значение NodeClamp.NotifyTrack->GetCachedGeometry().LocalToAbsolute(TrackNodePos)
729     Иначе
731       Записывает в CurrentEvent->TriggerTimeOffset значение GetTriggerTimeOffsetForType(EAnimEventTriggerOffsets::NoOffset)
734     Если (CurrentNode.IsValid() && CurrentEvent->GetDuration() > 0)
737       Если (!bSnapped)
739         Объявляет — const FVector2D TrackNodeEndPos = TrackNodePos + CurrentNode->GetDurationSize();
740         Записывает в SnapX значение GetSnapPosition(*SelectionPositionClampInfo, static_cast<float>(TrackNodeEndPos.X), bSnapped)
743         Если (SnapX >= CurrentNode->GetDurationSize())
745           Объявляет — EAnimEventTriggerOffsets::Type Offset = EAnimEventTriggerOffsets::NoOffset;
746           Если (SnapX == SequenceEnd)
749             Записывает в Offset значение EAnimEventTriggerOffsets::OffsetBefore
751           Иначе
753             Записывает в Offset значение (SnapX < TrackNodeEndPos.X) ? EAnimEventTriggerOffsets::OffsetAfter : EAnimEventTriggerOffsets::OffsetBefore
755           Записывает в CurrentEvent->EndTriggerTimeOffset значение GetTriggerTimeOffsetForType(Offset)
757           Если (SnapMovement == 0.0f)
759             Записывает в SnapMovement значение SnapX - static_cast<float>(TrackNodeEndPos.X)
760             Записывает в SnapTime значение TrackScaleInfo.LocalXToInput(SnapX) - CurrentEvent->GetDuration()
761             Вызывает CurrentNode->SetLastSnappedTime(SnapTime)
762             Записывает в SnappedNode значение CurrentNode
765         Иначе
768           Записывает в CurrentEvent->EndTriggerTimeOffset значение GetTriggerTimeOffsetForType(EAnimEventTriggerOffsets::NoOffset)
775 Обновляет SelectionBeginPosition.X операцией += с SnapMovement
777 Записывает в CurrentDragXPosition значение static_cast<float>(TrackGeom.AbsoluteToLocal(FVector2f(SelectionBeginPosition.X,0.0f)).X)
779 Вызывает CursorDecoratorWindow->MoveWindowTo(TrackGeom.LocalToAbsolute(TrackGeom.AbsoluteToLocal(SelectionBeginPosition) - SelectedNodes[0]->GetNotifyPositionOffset()))
780 Записывает в NodeGroupPosition значение SelectionBeginPosition
783 Объявляет — const float LocalMouseXPos = static_cast<float>(TrackGeom.AbsoluteToLocal(DragDropEvent.GetScreenSpacePosition()).X);
784 Объявляет — constexpr float LocalViewportMin = 0.0f;
785 Объявляет — const float LocalViewportMax = static_cast<float>(TrackGeom.GetLocalSize().X);
786 Если (LocalMouseXPos < LocalViewportMin && LocalViewportMin > LocalTrackMin - 10.0f)
788   Объявляет — const float ScreenDelta = FMath::Max(LocalMouseXPos - LocalViewportMin, -10.0f);
789   Вызывает RequestTrackPan.Execute(static_cast<int32>(ScreenDelta), FVector2f(LocalTrackWidth, 1.f))
791 Иначе
791   Если (LocalMouseXPos > LocalViewportMax && LocalViewportMax < LocalTrackMax + 10.0f)
793     Объявляет — const float ScreenDelta = FMath::Max(LocalMouseXPos - LocalViewportMax, 10.0f);
794     Вызывает RequestTrackPan.Execute(static_cast<int32>(ScreenDelta), FVector2f(LocalTrackWidth, 1.f))
797 Вызывает OnNodesBeingDragged.ExecuteIfBound(SelectedNodes, DragDropEvent, CurrentDragXPosition, TrackScaleInfo.LocalXToInput(CurrentDragXPosition))
```

<a id="sym-1071649"></a>

## FNotifyDragDropOp::GetSnapPosition

Source/Editor/Persona/Private/SAnimNotifyPanel.cpp, строка 800 · function

```
float FNotifyDragDropOp::GetSnapPosition(const FTrackClampInfo & ClampInfo,float WidgetSpaceNotifyPosition,bool & bOutSnapped)
```

AST · строки 800–833

```
802 Объявляет — const FTrackScaleInfo& ScaleInfo = ClampInfo.NotifyTrack->GetCachedScaleInfo();
804 Объявляет — const float MaxSnapDist = 5.f;
806 Объявляет — float CurrentMinSnapDest = MaxSnapDist;
807 Объявляет — float SnapPosition = ScaleInfo.LocalXToInput(WidgetSpaceNotifyPosition);
808 Объявляет — FName SnapTypeUnused;
809 Записывает в bOutSnapped значение OnSnapPosition.IsBound() && !FSlateApplication::Get().GetModifierKeys().IsControlDown() && ScaleInfo.PixelsPerInput > 0.0f && OnSnapPosition.Execute(SnapPosition, MaxSnapDist / ScaleInfo.PixelsPerInput, TArrayView<const FName>(), SnapTypeUnused)
810 Записывает в SnapPosition значение ScaleInfo.InputToLocalX(SnapPosition)
812 Объявляет — float WidgetSpaceStartPosition = ScaleInfo.InputToLocalX(0.0f);
813 Объявляет — float WidgetSpaceEndPosition = ScaleInfo.InputToLocalX(Sequence->GetPlayLength());
815 Если (!bOutSnapped)
818   Объявляет — float SnapDistBegin = FMath::Abs(WidgetSpaceStartPosition - WidgetSpaceNotifyPosition);
819   Объявляет — float SnapDistEnd = FMath::Abs(WidgetSpaceEndPosition - WidgetSpaceNotifyPosition);
820   Если (SnapDistBegin < CurrentMinSnapDest)
822     Записывает в SnapPosition значение WidgetSpaceStartPosition
823     Записывает в bOutSnapped значение true
825   Иначе
825     Если (SnapDistEnd < CurrentMinSnapDest)
827       Записывает в SnapPosition значение WidgetSpaceEndPosition
828       Записывает в bOutSnapped значение true
832 Возвращает SnapPosition
```

<a id="sym-1071650"></a>

## FNotifyDragDropOp::GetTrackClampInfo

Source/Editor/Persona/Private/SAnimNotifyPanel.cpp, строка 835 · function

```
FTrackClampInfo & FNotifyDragDropOp::GetTrackClampInfo(const FVector2D NodePos)
```

Границы Ctags · строки 835–849

```
837 Объявляет — int32 ClampInfoIndex = 0;
838 Объявляет — int32 SmallestNodeTrackDist = FMath::Abs(ClampInfos[0].TrackSnapTestPos - static_cast<int32>(NodePos.Y));
839 Цикл — for(int32 i = 0; i < ClampInfos.Num(); ++i)
841   Объявляет — const int32 Dist = FMath::Abs(ClampInfos[i].TrackSnapTestPos - static_cast<int32>(NodePos.Y));
842   Если (Dist < SmallestNodeTrackDist)
844     Записывает в SmallestNodeTrackDist значение Dist
845     Записывает в ClampInfoIndex значение i
848 Возвращает ClampInfos[ClampInfoIndex]
```

<a id="sym-1071651"></a>

## FNotifyDragDropOp::New

Source/Editor/Persona/Private/SAnimNotifyPanel.cpp, строка 871 · function

```
TSharedRef<FNotifyDragDropOp> FNotifyDragDropOp::New(TArray<TSharedPtr<SAnimNotifyNode>> NotifyNodes,TSharedPtr<SWidget> Decorator,const TArray<TSharedPtr<SAnimNotifyTrack>> & NotifyTracks,class UAnimSequenceBase * InSequence,const FVector2D & CursorPosition,const FVector2D & SelectionScreenPosition,float SelectionWidth,float & CurrentDragXPosition,FPanTrackRequest & RequestTrackPanDelegate,FOnSnapPosition & OnSnapPosition,FOnUpdatePanel & UpdatePanel,FOnNotifyNodesBeingDragged & OnNodesBeingDragged)
```

AST · строки 871–943

```
886 Объявляет — TSharedRef<FNotifyDragDropOp> Operation = MakeShareable(new FNotifyDragDropOp(CurrentDragXPosition));
887 Записывает в Operation->Sequence значение InSequence
888 Записывает в Operation->RequestTrackPan значение RequestTrackPanDelegate
889 Записывает в Operation->OnUpdatePanel значение UpdatePanel
890 Записывает в Operation->OnNodesBeingDragged значение OnNodesBeingDragged
892 Записывает в Operation->NodeGroupPosition значение SelectionScreenPosition
893 Записывает в Operation->NodeGroupWidth значение SelectionWidth
894 Записывает в Operation->DragOffset значение SelectionScreenPosition - CursorPosition
895 Записывает в Operation->OnSnapPosition значение OnSnapPosition
896 Записывает в Operation->Decorator значение Decorator
897 Записывает в Operation->SelectedNodes значение NotifyNodes
898 Записывает в Operation->TrackSpan значение NotifyNodes.Last()->NodeObjectInterface->GetTrackIndex() - NotifyNodes[0]->NodeObjectInterface->GetTrackIndex()
901 Объявляет — float BeginTime = MAX_flt;
902 Перебор — for(TSharedPtr<SAnimNotifyNode> Node : NotifyNodes)
904   Объявляет — float NotifyTime = Node->NodeObjectInterface->GetTime();
906   Если (NotifyTime < BeginTime)
908     Записывает в BeginTime значение NotifyTime
913 Перебор — for(TSharedPtr<SAnimNotifyNode> Node : NotifyNodes)
915   Объявляет — float NotifyTime = Node->NodeObjectInterface->GetTime();
917   Вызывает Node->ClearLastSnappedTime()
918   Вызывает Operation->NodeTimeOffsets.Add(NotifyTime - BeginTime)
919   Вызывает Operation->NodeTimes.Add(NotifyTime)
920   Вызывает Operation->NodeXOffsets.Add(static_cast<float>(Node->GetNotifyPositionOffset().X))
925   Записывает в Operation->SelectionTimeLength значение FMath::Max(Operation->SelectionTimeLength, NotifyTime + Node->NodeObjectInterface->GetDuration() - BeginTime)
928 Вызывает Operation->Construct()
930 Цикл — for(int32 i = 0; i < NotifyTracks.Num(); ++i)
932   Объявляет — FTrackClampInfo Info;
933   Записывает в Info.NotifyTrack значение NotifyTracks[i]
934   Объявляет — const FGeometry& CachedGeometry = Info.NotifyTrack->GetCachedGeometry();
936   Записывает в Info.TrackPos значение static_cast<int32>(CachedGeometry.AbsolutePosition.Y)
937   Записывает в Info.TrackSnapTestPos значение Info.TrackPos + static_cast<int32>(CachedGeometry.GetAbsoluteSize().Y / 2)
938   Вызывает Operation->ClampInfos.Add(Info)
941 Вызывает Operation->CursorDecoratorWindow->SetOpacity(0.5f)
942 Возвращает Operation
```

<a id="sym-1071652"></a>

## FNotifyDragDropOp::GetDefaultDecorator

Source/Editor/Persona/Private/SAnimNotifyPanel.cpp, строка 946 · function

```
TSharedPtr<SWidget> FNotifyDragDropOp::GetDefaultDecorator() const
```

AST · строки 946–949

```
948 Возвращает Decorator
```

<a id="sym-1071653"></a>

## FNotifyDragDropOp::GetHoverText

Source/Editor/Persona/Private/SAnimNotifyPanel.cpp, строка 951 · function

```
FText FNotifyDragDropOp::GetHoverText() const
```

AST · строки 951–961

```
953 Объявляет — FText HoverText = LOCTEXT("Invalid", "Invalid");
955 Если (SelectedNodes[0].IsValid())
957   Записывает в HoverText значение FText::FromName( SelectedNodes[0]->NodeObjectInterface->GetName() )
960 Возвращает HoverText
```

<a id="sym-1071654"></a>

## SAnimNotifyTrack::Construct

Source/Editor/Persona/Private/SAnimNotifyPanel.cpp, строка 967 · function

```
void SAnimNotifyTrack::Construct(const FArguments & InArgs)
```

AST · строки 967–1013

```
969 Вызывает SetClipping(EWidgetClipping::ClipToBounds)
971 Записывает в WeakCommandList значение InArgs._CommandList
972 Записывает в Sequence значение InArgs._Sequence
973 Записывает в ViewInputMin значение InArgs._ViewInputMin
974 Записывает в ViewInputMax значение InArgs._ViewInputMax
975 Записывает в OnSelectionChanged значение InArgs._OnSelectionChanged
976 Записывает в AnimNotifies значение InArgs._AnimNotifies
977 Записывает в AnimSyncMarkers значение InArgs._AnimSyncMarkers
978 Записывает в OnUpdatePanel значение InArgs._OnUpdatePanel
979 Записывает в OnGetNotifyBlueprintData значение InArgs._OnGetNotifyBlueprintData
980 Записывает в OnGetNotifyStateBlueprintData значение InArgs._OnGetNotifyStateBlueprintData
981 Записывает в OnGetNotifyNativeClasses значение InArgs._OnGetNotifyNativeClasses
982 Записывает в OnGetNotifyStateNativeClasses значение InArgs._OnGetNotifyStateNativeClasses
983 Записывает в TrackIndex значение InArgs._TrackIndex
984 Записывает в OnGetScrubValue значение InArgs._OnGetScrubValue
985 Записывает в OnGetDraggedNodePos значение InArgs._OnGetDraggedNodePos
986 Записывает в OnNodeDragStarted значение InArgs._OnNodeDragStarted
987 Записывает в OnNotifyStateHandleBeingDragged значение InArgs._OnNotifyStateHandleBeingDragged
988 Записывает в TrackColor значение InArgs._TrackColor
989 Записывает в OnSnapPosition значение InArgs._OnSnapPosition
990 Записывает в OnRequestTrackPan значение InArgs._OnRequestTrackPan
991 Записывает в OnRequestRefreshOffsets значение InArgs._OnRequestOffsetRefresh
992 Записывает в OnDeleteNotify значение InArgs._OnDeleteNotify
993 Записывает в OnGetIsAnimNotifySelectionValidforReplacement значение InArgs._OnGetIsAnimNotifySelectionValidForReplacement
994 Записывает в OnReplaceSelectedWithNotify значение InArgs._OnReplaceSelectedWithNotify
995 Записывает в OnReplaceSelectedWithBlueprintNotify значение InArgs._OnReplaceSelectedWithBlueprintNotify
996 Записывает в OnReplaceSelectedWithSyncMarker значение InArgs._OnReplaceSelectedWithSyncMarker
997 Записывает в OnDeselectAllNotifies значение InArgs._OnDeselectAllNotifies
998 Записывает в OnCopyNodes значение InArgs._OnCopyNodes
999 Записывает в OnPasteNodes значение InArgs._OnPasteNodes
1000 Записывает в OnSetInputViewRange значение InArgs._OnSetInputViewRange
1001 Записывает в OnGetTimingNodeVisibility значение InArgs._OnGetTimingNodeVisibility
1002 Записывает в OnInvokeTab значение InArgs._OnInvokeTab
1004 Операция — this->ChildSlot [ SAssignNew( TrackArea, SBorder ) .Visibility(EVisibility::SelfHitTestInvisible) .BorderImage( FAppStyle::GetBrush("NoBorder") ) .Padding( FMargin(0.f, 0.f) ) ]
1011 Вызывает Update()
```

<a id="sym-1071655"></a>

## SAnimNotifyTrack::ComputeDesiredSize

Source/Editor/Persona/Private/SAnimNotifyPanel.cpp, строка 1015 · function

```
FVector2D SAnimNotifyTrack::ComputeDesiredSize(float) const
```

AST · строки 1015–1021

```
1017 Объявляет — FVector2D Size;
1018 Записывает в Size.X значение 200
1019 Записывает в Size.Y значение FAnimTimelineTrack_NotifiesPanel::NotificationTrackHeight
1020 Возвращает Size
```

<a id="sym-1071656"></a>

## SAnimNotifyTrack::OnPaint

Source/Editor/Persona/Private/SAnimNotifyPanel.cpp, строка 1023 · function

```
int32 SAnimNotifyTrack::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

AST · строки 1023–1086

```
1025 Объявляет — const FSlateBrush* StyleInfo = FAppStyle::GetBrush( TEXT( "Persona.NotifyEditor.NotifyTrackBackground" ) );
1026 Объявляет — FLinearColor Color = TrackColor.Get();
1028 Объявляет — FPaintGeometry MyGeometry = AllottedGeometry.ToPaintGeometry();
1030 Объявляет — int32 CustomLayerId = LayerId + 1;
1031 Объявляет — FTrackScaleInfo ScaleInfo(ViewInputMin.Get(), ViewInputMax.Get(), 0.f, 0.f, AllottedGeometry.Size);
1033 Объявляет — bool bAnyDraggedNodes = false;
1034 Цикл — for ( int32 I=0; I<NotifyNodes.Num(); ++I )
1036   Если ( NotifyNodes[I].Get()->bBeingDragged == false )
1038     Вызывает NotifyNodes[I].Get()->UpdateSizeAndPosition(AllottedGeometry)
1040   Иначе
1042     Записывает в bAnyDraggedNodes значение true
1046 Если (TrackIndex < Sequence->AnimNotifyTracks.Num() - 1)
1049   Вызывает FSlateDrawElement::MakeLines( OutDrawElements, CustomLayerId, AllottedGeometry.ToPaintGeometry(), TArray<FVector2D>({ FVector2D(0.0f, AllottedGeometry.GetLocalSize().Y), FVector2D(AllottedGeometry.GetLocalSize().X, AllottedGeometry.GetLocalSize().Y) }), ESlateDrawEffect::None, FLinearColor(0.1f, 0.1f, 0.1f, 0.3f) )
1059 Операция — ++CustomLayerId
1061 Объявляет — float Value = 0.f;
1063 Если ( bAnyDraggedNodes && OnGetDraggedNodePos.IsBound() )
1065   Записывает в Value значение OnGetDraggedNodePos.Execute()
1067   Если (Value >= 0.0f)
1069     Объявляет — float XPos = Value;
1070     Объявляет — TArray<FVector2D> LinePoints;
1071     Вызывает LinePoints.Add(FVector2D(XPos, 0.f))
1072     Вызывает LinePoints.Add(FVector2D(XPos, AllottedGeometry.Size.Y))
1074     Вызывает FSlateDrawElement::MakeLines( OutDrawElements, CustomLayerId, MyGeometry, LinePoints, ESlateDrawEffect::None, FLinearColor(1.0f, 0.5f, 0.0f) )
1085 Возвращает SCompoundWidget::OnPaint(Args, AllottedGeometry, MyCullingRect, OutDrawElements, CustomLayerId, InWidgetStyle, bParentEnabled)
```

<a id="sym-1071657"></a>

## SAnimNotifyTrack::OnCursorQuery

Source/Editor/Persona/Private/SAnimNotifyPanel.cpp, строка 1088 · function

```
FCursorReply SAnimNotifyTrack::OnCursorQuery(const FGeometry & MyGeometry,const FPointerEvent & CursorEvent) const
```

AST · строки 1088–1096

```
1090 Если (ViewInputMin.Get() > 0.f || ViewInputMax.Get() < Sequence->GetPlayLength())
1092   Возвращает FCursorReply::Cursor(EMouseCursor::GrabHand)
1095 Возвращает FCursorReply::Unhandled()
```

<a id="sym-1071658"></a>

## SAnimNotifyTrack::OnAnimNotifyClassPicked

Source/Editor/Persona/Private/SAnimNotifyPanel.cpp, строка 1098 · function

```
void SAnimNotifyTrack::OnAnimNotifyClassPicked(UClass * NotifyClass,bool bIsReplaceWithMenu)
```

AST · строки 1098–1110

```
1100 Вызывает FSlateApplication::Get().DismissAllMenus()
1102 Если (bIsReplaceWithMenu)
1104   Вызывает ReplaceSelectedWithNotify(MakeBlueprintNotifyName(NotifyClass->GetName()), NotifyClass)
1106 Иначе
1108   Вызывает CreateNewNotifyAtCursor(MakeBlueprintNotifyName(NotifyClass->GetName()), NotifyClass)
```

<a id="sym-1071659"></a>

## SAnimNotifyTrack::FillNewNotifyStateMenu

Source/Editor/Persona/Private/SAnimNotifyPanel.cpp, строка 1112 · function

```
void SAnimNotifyTrack::FillNewNotifyStateMenu(FMenuBuilder & MenuBuilder,bool bIsReplaceWithMenu)
```

AST · строки 1112–1128

```
1115 Если (MenuBuilder.GetMultiBox()->GetBlocks().Num() > 1)
1117   Вызывает MenuBuilder.AddMenuSeparator()
1120 Объявляет — TSharedRef<SWidget> Widget = SNew(SBox) .WidthOverride(300.0f) .HeightOverride(300.0f) [ PersonaUtils::MakeAnimNotifyStatePicker(Sequence, FOnClassPicked::CreateRaw(this, &SAnimNotifyTrack::OnAnimNotifyClassPicked, bIsReplaceWithMenu)) ];
1127 Вызывает MenuBuilder.AddWidget(Widget, FText(), true, false)
```

<a id="sym-1071660"></a>

## SAnimNotifyTrack::FillNewNotifyMenu

Source/Editor/Persona/Private/SAnimNotifyPanel.cpp, строка 1130 · function

```
void SAnimNotifyTrack::FillNewNotifyMenu(FMenuBuilder & MenuBuilder,bool bIsReplaceWithMenu)
```

AST · строки 1130–1193

```
1133 Объявляет — USkeleton* SeqSkeleton = Sequence->GetSkeleton();
1134 Если (SeqSkeleton)
1136   Вызывает MenuBuilder.BeginSection("AnimNotifySubMenu", LOCTEXT("NewNotifySubMenu", "Notifies"))
1138   Если (!bIsReplaceWithMenu)
1140     Объявляет — FUIAction UIAction;
1141     Вызывает UIAction.ExecuteAction.BindSP( this, &SAnimNotifyTrack::OnNewNotifyClicked)
1143     Вызывает MenuBuilder.AddMenuEntry(LOCTEXT("NewNotify", "New Notify..."), LOCTEXT("NewNotifyToolTip", "Create a new animation notify"), FSlateIcon(), UIAction)
1146   Объявляет — ISkeletonEditorModule& SkeletonEditorModule = FModuleManager::LoadModuleChecked<ISkeletonEditorModule>("SkeletonEditor");
1147   Объявляет — TSharedRef<IEditableSkeleton> EditableSkeleton = SkeletonEditorModule.CreateEditableSkeleton(SeqSkeleton);
1149   Вызывает MenuBuilder.AddWidget( SNew(SBox) .WidthOverride(300.0f) .HeightOverride(250.0f) [ SNew(SSkeletonAnimNotifies) .IsPicker(true) .ShowSyncMarkers(false) .ShowNotifies(true) .ShowCompatibleSkeletonAssets(true) .ShowOtherAssets(true) .EditableSkeleton(EditableSkeleton) .OnItemSelected_Lambda([this, bIsReplaceWithMenu](const FName& InNotifyName) { FSlateApplication::Get().DismissAllMenus(); if (!bIsReplaceWithMenu) { CreateNewNotifyAtCursor(InNotifyName.ToString(), nullptr); } else { ReplaceSelectedWithNotify(InNotifyName.ToString(), nullptr); } }) ], FText(), true, false)
1177   Вызывает MenuBuilder.EndSection()
1180 Вызывает MenuBuilder.BeginSection("AnimNotifyNotifySubMenu", LOCTEXT("NewNotifySubMenu_Notifies", "Notifies"))
1183 Объявляет — TSharedRef<SWidget> Widget = SNew(SBox) .WidthOverride(300.0f) .HeightOverride(250.0f) [ PersonaUtils::MakeAnimNotifyPicker(Sequence, FOnClassPicked::CreateRaw(this, &SAnimNotifyTrack::OnAnimNotifyClassPicked, bIsReplaceWithMenu)) ];
1190 Вызывает MenuBuilder.AddWidget(Widget, FText(), true, false)
1192 Вызывает MenuBuilder.EndSection()
```

<a id="sym-1071661"></a>

## SAnimNotifyTrack::FillNewNotifyMenu::__anon04e6a2fe0102

Source/Editor/Persona/Private/SAnimNotifyPanel.cpp, строка 1162 · function

```
SAnimNotifyTrack::FillNewNotifyMenu::__anon04e6a2fe0102(const FName& InNotifyName)
```

Лямбда AST · строки 1162–1173

```
1161 Захват лямбды — [this, bIsReplaceWithMenu]
1163 Вызывает FSlateApplication::Get().DismissAllMenus()
1165 Если (!bIsReplaceWithMenu)
1167   Вызывает CreateNewNotifyAtCursor(InNotifyName.ToString(), nullptr)
1169 Иначе
1171   Вызывает ReplaceSelectedWithNotify(InNotifyName.ToString(), nullptr)
```

<a id="sym-1071662"></a>

## SAnimNotifyTrack::FillNewSyncMarkerMenu

Source/Editor/Persona/Private/SAnimNotifyPanel.cpp, строка 1195 · function

```
void SAnimNotifyTrack::FillNewSyncMarkerMenu(FMenuBuilder & MenuBuilder,bool bIsReplaceWithMenu)
```

AST · строки 1195–1243

```
1197 Объявляет — USkeleton* SeqSkeleton = Sequence->GetSkeleton();
1198 Если (SeqSkeleton)
1200   Вызывает MenuBuilder.BeginSection("AnimSyncMarkerSubMenu", LOCTEXT("NewSyncMarkerSubMenu", "Sync Markers"))
1202   Объявляет — FUIAction UIAction;
1203   Если (!bIsReplaceWithMenu)
1205     Вызывает UIAction.ExecuteAction.BindSP( this, &SAnimNotifyTrack::OnNewSyncMarkerClicked)
1207     Вызывает MenuBuilder.AddMenuEntry(LOCTEXT("NewSyncMarker", "New Sync Marker..."), LOCTEXT("NewSyncMarkerToolTip", "Create a new animation sync marker"), FSlateIcon(), UIAction)
1210   Объявляет — ISkeletonEditorModule& SkeletonEditorModule = FModuleManager::LoadModuleChecked<ISkeletonEditorModule>("SkeletonEditor");
1211   Объявляет — TSharedRef<IEditableSkeleton> EditableSkeleton = SkeletonEditorModule.CreateEditableSkeleton(SeqSkeleton);
1213   Вызывает MenuBuilder.AddWidget( SNew(SBox) .WidthOverride(300.0f) .HeightOverride(250.0f) [ SNew(SSkeletonAnimNotifies) .IsPicker(true) .ShowSyncMarkers(true) .ShowNotifies(false) .ShowCompatibleSkeletonAssets(true) .ShowOtherAssets(true) .EditableSkeleton(EditableSkeleton) .OnItemSelected_Lambda([this, bIsReplaceWithMenu](const FName& InNotifyName) { FSlateApplication::Get().DismissAllMenus(); if (!bIsReplaceWithMenu) { CreateNewSyncMarkerAtCursor(InNotifyName.ToString()); } else { ReplaceSelectedWithSyncMarker(InNotifyName.ToString()); } }) ], FText(), true, false)
1241   Вызывает MenuBuilder.EndSection()
```

<a id="sym-1071663"></a>

## SAnimNotifyTrack::FillNewSyncMarkerMenu::__anon04e6a2fe0202

Source/Editor/Persona/Private/SAnimNotifyPanel.cpp, строка 1226 · function

```
SAnimNotifyTrack::FillNewSyncMarkerMenu::__anon04e6a2fe0202(const FName& InNotifyName)
```

Лямбда AST · строки 1226–1237

```
1225 Захват лямбды — [this, bIsReplaceWithMenu]
1227 Вызывает FSlateApplication::Get().DismissAllMenus()
1229 Если (!bIsReplaceWithMenu)
1231   Вызывает CreateNewSyncMarkerAtCursor(InNotifyName.ToString())
1233 Иначе
1235   Вызывает ReplaceSelectedWithSyncMarker(InNotifyName.ToString())
```

<a id="sym-1071664"></a>

## SAnimNotifyTrack::CreateNewBlueprintNotify

Source/Editor/Persona/Private/SAnimNotifyPanel.cpp, строка 1245 · function

```
FAnimNotifyEvent & SAnimNotifyTrack::CreateNewBlueprintNotify(FString NewNotifyName,FString BlueprintPath,float StartTime)
```

Границы Ctags · строки 1245–1250

```
1247 Объявляет — TSubclassOf<UObject> BlueprintClass = GetBlueprintClassFromPath(BlueprintPath);
1248 Вызывает check(BlueprintClass)
1249 Возвращает CreateNewNotify(NewNotifyName, BlueprintClass, StartTime)
```

<a id="sym-1071665"></a>

## SAnimNotifyTrack::CreateNewNotify

Source/Editor/Persona/Private/SAnimNotifyPanel.cpp, строка 1252 · function

```
FAnimNotifyEvent & SAnimNotifyTrack::CreateNewNotify(FString NewNotifyName,UClass * NotifyClass,float StartTime)
```

Границы Ctags · строки 1252–1323

```
1255 Объявляет — int32 NewNotifyIndex = Sequence->Notifies.Add(FAnimNotifyEvent());
1256 Объявляет — FAnimNotifyEvent& NewEvent = Sequence->Notifies[NewNotifyIndex];
1257 Записывает в NewEvent.NotifyName значение FName(*NewNotifyName)
1258 Записывает в NewEvent.Guid значение FGuid::NewGuid()
1260 Вызывает NewEvent.Link(Sequence, StartTime)
1261 Записывает в NewEvent.TriggerTimeOffset значение GetTriggerTimeOffsetForType(Sequence->CalculateOffsetForNotify(StartTime))
1262 Записывает в NewEvent.TrackIndex значение TrackIndex
1264 Если ( NotifyClass )
1266   Объявляет — class UObject* AnimNotifyClass = NewObject<UObject>(Sequence, NotifyClass, NAME_None, RF_Transactional);
1267   Записывает в NewEvent.NotifyStateClass значение Cast<UAnimNotifyState>(AnimNotifyClass)
1268   Записывает в NewEvent.Notify значение Cast<UAnimNotify>(AnimNotifyClass)
1270   Если ( NewEvent.NotifyStateClass )
1273     Вызывает NewEvent.SetDuration(1 / 30.f)
1274     Вызывает NewEvent.EndLink.Link(Sequence, NewEvent.EndLink.GetTime())
1275     Записывает в NewEvent.TriggerWeightThreshold значение NewEvent.NotifyStateClass->GetDefaultTriggerWeightThreshold()
1277   Иначе
1277     Если ( NewEvent.Notify )
1279       Записывает в NewEvent.TriggerWeightThreshold значение NewEvent.Notify->GetDefaultTriggerWeightThreshold()
1282 Иначе
1284   Записывает в NewEvent.Notify значение NULL
1285   Записывает в NewEvent.NotifyStateClass значение NULL
1288 Если (NewEvent.Notify)
1290   Объявляет — TArray<FAssetData> SelectedAssets;
1291   Вызывает AssetSelectionUtils::GetSelectedAssets(SelectedAssets)
1293   Цикл — for( TFieldIterator<FObjectProperty> PropIt(NewEvent.Notify->GetClass()); PropIt; ++PropIt )
1295     Если (PropIt->GetBoolMetaData(TEXT("ExposeOnSpawn")))
1297       Объявляет — FObjectProperty* Property = *PropIt;
1298       Объявляет — const FAssetData* Asset = SelectedAssets.FindByPredicate([Property](const FAssetData& Other) { return Other.GetAsset()->IsA(Property->PropertyClass); });
1303       Если ( Asset )
1305         Объявляет — uint8* Offset = (*PropIt)->ContainerPtrToValuePtr<uint8>(NewEvent.Notify);
1306         Вызывает (*PropIt)->ImportText_Direct( *Asset->GetAsset()->GetPathName(), Offset, NewEvent.Notify, 0 )
1307         Выходит из ближайшего цикла или switch — break;
1312   Вызывает NewEvent.Notify->OnAnimNotifyCreatedInEditor(NewEvent)
1314 Иначе
1314   Если (NewEvent.NotifyStateClass)
1316     Вызывает NewEvent.NotifyStateClass->OnAnimNotifyCreatedInEditor(NewEvent)
1319 Вызывает Sequence->PostEditChange()
1320 Вызывает Sequence->MarkPackageDirty()
1322 Возвращает NewEvent
```

<a id="sym-1071666"></a>

## SAnimNotifyTrack::CreateNewNotify::__anon04e6a2fe0302

Source/Editor/Persona/Private/SAnimNotifyPanel.cpp, строка 1299 · function

```
SAnimNotifyTrack::CreateNewNotify::__anon04e6a2fe0302(const FAssetData& Other)
```

Лямбда AST · строки 1299–1301

```
1298 Захват лямбды — [Property]
1300 Возвращает Other.GetAsset()->IsA(Property->PropertyClass)
```

<a id="sym-1071667"></a>

## SAnimNotifyTrack::CreateNewBlueprintNotifyAtCursor

Source/Editor/Persona/Private/SAnimNotifyPanel.cpp, строка 1325 · function

```
void SAnimNotifyTrack::CreateNewBlueprintNotifyAtCursor(FString NewNotifyName,FString BlueprintPath)
```

AST · строки 1325–1330

```
1327 Объявляет — TSubclassOf<UObject> BlueprintClass = GetBlueprintClassFromPath(BlueprintPath);
1328 Вызывает check(BlueprintClass)
1329 Вызывает CreateNewNotifyAtCursor(NewNotifyName, BlueprintClass)
```

<a id="sym-1071668"></a>

## SAnimNotifyTrack::CreateNewNotifyAtCursor

Source/Editor/Persona/Private/SAnimNotifyPanel.cpp, строка 1332 · function

```
void SAnimNotifyTrack::CreateNewNotifyAtCursor(FString NewNotifyName,UClass * NotifyClass)
```

AST · строки 1332–1338

```
1334 Объявляет — const FScopedTransaction Transaction(LOCTEXT("AddNotifyEvent", "Add Anim Notify"));
1335 Вызывает Sequence->Modify()
1336 Вызывает CreateNewNotify(NewNotifyName, NotifyClass, LastClickedTime)
1337 Вызывает OnUpdatePanel.ExecuteIfBound()
```

<a id="sym-1071669"></a>

## SAnimNotifyTrack::CreateNewSyncMarkerAtCursor

Source/Editor/Persona/Private/SAnimNotifyPanel.cpp, строка 1340 · function

```
void SAnimNotifyTrack::CreateNewSyncMarkerAtCursor(FString NewSyncMarkerName)
```

AST · строки 1340–1358

```
1342 Объявляет — UAnimSequence* Seq = CastChecked<UAnimSequence>(Sequence);
1344 Объявляет — FScopedTransaction Transaction(LOCTEXT("AddSyncMarker", "Add Sync Marker"));
1345 Вызывает Seq->Modify()
1346 Объявляет — int32 NewIndex = Seq->AuthoredSyncMarkers.Add(FAnimSyncMarker());
1347 Объявляет — FAnimSyncMarker& SyncMarker = Seq->AuthoredSyncMarkers[NewIndex];
1348 Записывает в SyncMarker.MarkerName значение FName(*NewSyncMarkerName)
1349 Записывает в SyncMarker.TrackIndex значение TrackIndex
1350 Записывает в SyncMarker.Time значение LastClickedTime
1351 Записывает в SyncMarker.Guid значение FGuid::NewGuid()
1353 Вызывает Seq->PostEditChange()
1354 Вызывает Seq->MarkPackageDirty()
1355 Вызывает OnUpdatePanel.ExecuteIfBound()
1357 Вызывает UBlendSpace::UpdateBlendSpacesUsingAnimSequence(Seq)
```

<a id="sym-1071670"></a>

## SAnimNotifyTrack::ReplaceSelectedWithBlueprintNotify

Source/Editor/Persona/Private/SAnimNotifyPanel.cpp, строка 1360 · function

```
void SAnimNotifyTrack::ReplaceSelectedWithBlueprintNotify(FString NewNotifyName,FString BlueprintPath)
```

Передаёт управление OnReplaceSelectedWithBlueprintNotify.ExecuteIfBound с аргументами NewNotifyName, BlueprintPath. Сам вызов записан как отдельная инструкция.

AST · строки 1360–1363

```
1362 Вызывает OnReplaceSelectedWithBlueprintNotify.ExecuteIfBound(NewNotifyName, BlueprintPath)
```

<a id="sym-1071671"></a>

## SAnimNotifyTrack::ReplaceSelectedWithNotify

Source/Editor/Persona/Private/SAnimNotifyPanel.cpp, строка 1365 · function

```
void SAnimNotifyTrack::ReplaceSelectedWithNotify(FString NewNotifyName,UClass * NotifyClass)
```

Передаёт управление OnReplaceSelectedWithNotify.ExecuteIfBound с аргументами NewNotifyName, NotifyClass. Сам вызов записан как отдельная инструкция.

AST · строки 1365–1368

```
1367 Вызывает OnReplaceSelectedWithNotify.ExecuteIfBound(NewNotifyName, NotifyClass)
```

<a id="sym-1071672"></a>

## SAnimNotifyTrack::ReplaceSelectedWithSyncMarker

Source/Editor/Persona/Private/SAnimNotifyPanel.cpp, строка 1370 · function

```
void SAnimNotifyTrack::ReplaceSelectedWithSyncMarker(FString NewNotifyName)
```

Передаёт управление OnReplaceSelectedWithSyncMarker.ExecuteIfBound с аргументами NewNotifyName. Сам вызов записан как отдельная инструкция.

AST · строки 1370–1373

```
1372 Вызывает OnReplaceSelectedWithSyncMarker.ExecuteIfBound(NewNotifyName)
```

<a id="sym-1071673"></a>

## SAnimNotifyTrack::IsValidToPlace

Source/Editor/Persona/Private/SAnimNotifyPanel.cpp, строка 1375 · function

```
bool SAnimNotifyTrack::IsValidToPlace(UClass * NotifyClass) const
```

AST · строки 1375–1390

```
1377 Если (NotifyClass && NotifyClass->IsChildOf(UAnimNotify::StaticClass()))
1379   Объявляет — UAnimNotify* DefaultNotify = NotifyClass->GetDefaultObject<UAnimNotify>();
1380   Возвращает DefaultNotify->CanBePlaced(Sequence)
1383 Если (NotifyClass && NotifyClass->IsChildOf(UAnimNotifyState::StaticClass()))
1385   Объявляет — UAnimNotifyState* DefaultNotifyState = NotifyClass->GetDefaultObject<UAnimNotifyState>();
1386   Возвращает DefaultNotifyState->CanBePlaced(Sequence)
1389 Возвращает true
```

<a id="sym-1071674"></a>

## SAnimNotifyTrack::GetBlueprintClassFromPath

Source/Editor/Persona/Private/SAnimNotifyPanel.cpp, строка 1392 · function

```
TSubclassOf<UObject> SAnimNotifyTrack::GetBlueprintClassFromPath(FString BlueprintPath)
```

AST · строки 1392–1401

```
1394 Объявляет — TSubclassOf<UObject> BlueprintClass = NULL;
1395 Если (!BlueprintPath.IsEmpty())
1397   Объявляет — UBlueprint* BlueprintLibPtr = LoadObject<UBlueprint>(NULL, *BlueprintPath, NULL, 0, NULL);
1398   Записывает в BlueprintClass значение BlueprintLibPtr->GeneratedClass
1400 Возвращает BlueprintClass
```

<a id="sym-1071675"></a>

## SAnimNotifyTrack::OnMouseButtonUp

Source/Editor/Persona/Private/SAnimNotifyPanel.cpp, строка 1403 · function

```
FReply SAnimNotifyTrack::OnMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 1403–1448

```
1405 Объявляет — bool bLeftMouseButton = MouseEvent.GetEffectingButton() == EKeys::LeftMouseButton;
1406 Объявляет — bool bRightMouseButton = MouseEvent.GetEffectingButton() == EKeys::RightMouseButton;
1407 Объявляет — bool bShift = MouseEvent.IsShiftDown();
1408 Объявляет — bool bCtrl = MouseEvent.IsControlDown();
1410 Если ( bRightMouseButton )
1412   Объявляет — TSharedPtr<SWidget> WidgetToFocus;
1414   Записывает в WidgetToFocus значение SummonContextMenu(MyGeometry, MouseEvent)
1416   Возвращает (WidgetToFocus.IsValid()) ? FReply::Handled().ReleaseMouseCapture().SetUserFocus(WidgetToFocus.ToSharedRef(), EFocusCause::SetDirectly) : FReply::Handled().ReleaseMouseCapture()
1420 Иначе
1420   Если ( bLeftMouseButton )
1422     Объявляет — FVector2D CursorPos = MouseEvent.GetScreenSpacePosition();
1423     Записывает в CursorPos значение MyGeometry.AbsoluteToLocal(CursorPos)
1424     Объявляет — int32 NotifyIndex = GetHitNotifyNode(MyGeometry, CursorPos);
1425     Записывает в LastClickedTime значение CalculateTime(MyGeometry, MouseEvent.GetScreenSpacePosition())
1427     Если (NotifyIndex == INDEX_NONE)
1430       Вызывает OnDeselectAllNotifies.ExecuteIfBound()
1432     Иначе
1434       Если (bCtrl)
1436         Вызывает ToggleTrackObjectNodeSelectionStatus(NotifyIndex)
1438       Иначе
1440         Вызывает SelectTrackObjectNode(NotifyIndex, bShift)
1444     Возвращает FReply::Handled()
1447 Возвращает FReply::Unhandled()
```

<a id="sym-1071676"></a>

## SAnimNotifyTrack::SelectTrackObjectNode

Source/Editor/Persona/Private/SAnimNotifyPanel.cpp, строка 1450 · function

```
void SAnimNotifyTrack::SelectTrackObjectNode(int32 TrackNodeIndex,bool Append,bool bUpdateSelection)
```

AST · строки 1450–1477

```
1452 Если ( TrackNodeIndex != INDEX_NONE )
1455   Если (Sequence && !Append)
1457     Вызывает OnDeselectAllNotifies.ExecuteIfBound()
1461   Если (!SelectedNodeIndices.Contains(TrackNodeIndex))
1464     Если (NotifyNodes.IsValidIndex(TrackNodeIndex))
1466       Объявляет — TSharedPtr<SAnimNotifyNode> Node = NotifyNodes[TrackNodeIndex];
1467       Записывает в Node->bSelected значение true
1468       Вызывает SelectedNodeIndices.Add(TrackNodeIndex)
1470       Если (bUpdateSelection)
1472         Вызывает SendSelectionChanged()
```

<a id="sym-1071677"></a>

## SAnimNotifyTrack::ToggleTrackObjectNodeSelectionStatus

Source/Editor/Persona/Private/SAnimNotifyPanel.cpp, строка 1479 · function

```
void SAnimNotifyTrack::ToggleTrackObjectNodeSelectionStatus(int32 TrackNodeIndex,bool bUpdateSelection)
```

AST · строки 1479–1500

```
1481 Вызывает check(NotifyNodes.IsValidIndex(TrackNodeIndex))
1483 Объявляет — bool bSelected = SelectedNodeIndices.Contains(TrackNodeIndex);
1484 Если (bSelected)
1486   Вызывает SelectedNodeIndices.Remove(TrackNodeIndex)
1488 Иначе
1490   Вызывает SelectedNodeIndices.Add(TrackNodeIndex)
1493 Объявляет — TSharedPtr<SAnimNotifyNode> Node = NotifyNodes[TrackNodeIndex];
1494 Записывает в Node->bSelected значение !Node->bSelected
1496 Если (bUpdateSelection)
1498   Вызывает SendSelectionChanged()
```

<a id="sym-1071678"></a>

## SAnimNotifyTrack::DeselectTrackObjectNode

Source/Editor/Persona/Private/SAnimNotifyPanel.cpp, строка 1502 · function

```
void SAnimNotifyTrack::DeselectTrackObjectNode(int32 TrackNodeIndex,bool bUpdateSelection)
```

AST · строки 1502–1515

```
1504 Вызывает check(NotifyNodes.IsValidIndex(TrackNodeIndex))
1505 Объявляет — TSharedPtr<SAnimNotifyNode> Node = NotifyNodes[TrackNodeIndex];
1506 Записывает в Node->bSelected значение false
1508 Объявляет — int32 ItemsRemoved = SelectedNodeIndices.Remove(TrackNodeIndex);
1509 Вызывает check(ItemsRemoved > 0)
1511 Если (bUpdateSelection)
1513   Вызывает SendSelectionChanged()
```

<a id="sym-1071679"></a>

## SAnimNotifyTrack::DeselectAllNotifyNodes

Source/Editor/Persona/Private/SAnimNotifyPanel.cpp, строка 1517 · function

```
void SAnimNotifyTrack::DeselectAllNotifyNodes(bool bUpdateSelectionSet)
```

AST · строки 1517–1529

```
1519 Перебор — for(TSharedPtr<SAnimNotifyNode> Node : NotifyNodes)
1521   Записывает в Node->bSelected значение false
1523 Вызывает SelectedNodeIndices.Empty()
1525 Если (bUpdateSelectionSet)
1527   Вызывает SendSelectionChanged()
```

<a id="sym-1071680"></a>

## SAnimNotifyTrack::SelectNodesByGuid

Source/Editor/Persona/Private/SAnimNotifyPanel.cpp, строка 1531 · function

```
void SAnimNotifyTrack::SelectNodesByGuid(const TSet<FGuid> & InGuids,bool bUpdateSelectionSet)
```

AST · строки 1531–1549

```
1533 Вызывает SelectedNodeIndices.Empty()
1535 Цикл — for(int32 NodeIndex = 0; NodeIndex < NotifyNodes.Num(); ++NodeIndex)
1537   Объявляет — TSharedPtr<SAnimNotifyNode> Node = NotifyNodes[NodeIndex];
1538   Записывает в Node->bSelected значение InGuids.Contains(Node->NodeObjectInterface->GetGuid())
1539   Если (Node->bSelected)
1541     Вызывает SelectedNodeIndices.Add(NodeIndex)
1545 Если (bUpdateSelectionSet)
1547   Вызывает SendSelectionChanged()
```

<a id="sym-1071681"></a>

## SAnimNotifyTrack::SummonContextMenu

Source/Editor/Persona/Private/SAnimNotifyPanel.cpp, строка 1551 · function

```
TSharedPtr<SWidget> SAnimNotifyTrack::SummonContextMenu(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 1551–1598

```
1553 Объявляет — UToolMenus* ToolMenus = UToolMenus::Get();
1554 Если (!ToolMenus)
1556   Возвращает SNullWidget::NullWidget
1559 Объявляет — UAnimNotifyPanelContextMenuContext* MenuContext = NewObject<UAnimNotifyPanelContextMenuContext>();
1561 Объявляет — FVector2D CursorPos = MouseEvent.GetScreenSpacePosition();
1562 Записывает в LastClickedTime значение CalculateTime(MyGeometry, MouseEvent.GetScreenSpacePosition())
1564 Записывает в MenuContext->NodeIndex значение GetHitNotifyNode(MyGeometry, MyGeometry.AbsoluteToLocal(CursorPos))
1565 Записывает в MenuContext->NotifyTrack значение SharedThis(this)
1566 Записывает в MenuContext->NodeObject значение MenuContext->NodeIndex != INDEX_NONE ? NotifyNodes[MenuContext->NodeIndex]->NodeObjectInterface : nullptr
1567 Записывает в MenuContext->NotifyEvent значение MenuContext->NodeObject ? MenuContext->NodeObject->GetNotifyEvent() : nullptr
1568 Записывает в MenuContext->NotifyIndex значение MenuContext->NotifyEvent ? AnimNotifies.IndexOfByKey(MenuContext->NotifyEvent) : INDEX_NONE
1569 Записывает в MenuContext->MouseEvent значение MouseEvent
1571 Объявляет — static const FName BaseMenuName("Persona.AnimNotifyTrackContextMenu");
1572 Если (!ToolMenus->IsMenuRegistered(BaseMenuName))
1574   Вызывает CreateContextMenuContent(BaseMenuName)
1577 Объявляет — FToolMenuContext ToolMenuContext(MenuContext);
1578 Если (WeakCommandList.IsValid())
1580   Вызывает ToolMenuContext.AppendCommandList(WeakCommandList.Pin())
1583 Объявляет — TSharedPtr<SWidget> MenuWidget = ToolMenus->GenerateWidget(BaseMenuName, ToolMenuContext);
1585 Если (MenuWidget.IsValid())
1587   Объявляет — const FVector2D MouseCursorLocation = FSlateApplication::Get().GetCursorPos();
1589   Вызывает FSlateApplication::Get().PushMenu( SharedThis(this), FWidgetPath(), MenuWidget.ToSharedRef(), MouseCursorLocation, FPopupTransitionEffect(FPopupTransitionEffect::ContextMenu) )
1597 Возвращает TSharedPtr<SWidget>()
```

<a id="sym-1071682"></a>

## SAnimNotifyTrack::CreateContextMenuContent

Source/Editor/Persona/Private/SAnimNotifyPanel.cpp, строка 1600 · function

```
UToolMenu * SAnimNotifyTrack::CreateContextMenuContent(FName BaseMenuName)
```

AST · строки 1600–2036

```
1602 Объявляет — UToolMenus* ToolMenus = UToolMenus::Get();
1603 Объявляет — UToolMenu* Menu = ToolMenus->RegisterMenu(BaseMenuName);
1605 Вызывает Menu->AddDynamicSection(NAME_None, FNewToolMenuDelegate::CreateLambda([](UToolMenu* InMenu) { FToolMenuSection& Section = InMenu->AddSection("AnimNotify", LOCTEXT("NotifyHeading", "Notify")); UAnimNotifyPanelContextMenuContext* MenuContext = InMenu->FindContext<UAnimNotifyPanelContextMenuContext>(); TSharedPtr< SAnimNotifyTrack> SourceTrack = MenuContext->NotifyTrack.Pin(); if (MenuContext->NodeObject) { if (!SourceTrack->NotifyNodes[MenuContext->NodeIndex]->bSelected) { SourceTrack->SelectTrackObjectNode(MenuContext->NodeIndex, MenuContext->MouseEvent.IsControlDown()); } if (SourceTrack->IsSingleNodeSelected()) { // Add item to directly set notify time TSharedRef<SWidget> TimeWidget = SNew(SBox) .HAlign(HAlign_Right) .ToolTipText(LOCTEXT("SetTimeToolTip", "Set the time of this notify directly")) [ SNew(SBox) .Padding(FMargin(4.0f, 0.0f, 0.0f, 0.0f)) .WidthOverride(100.0f) [ SNew(SNumericEntryBox<float>) .Font(FAppStyle::GetFontStyle(TEXT("MenuItem.Font"))) .MinValue(0.0f) .MaxValue(SourceTrack->Sequence->GetPlayLength()) .Value(MenuContext->NodeObject->GetTime()) .AllowSpin(false) .OnValueCommitted_Lambda([SourceTrack, MenuContext](float InValue, ETextCommit::Type InCommitType) { if (InCommitType == ETextCommit::OnEnter && SourceTrack->NotifyNodes.IsValidIndex(MenuContext->NodeIndex)) { const FScopedTransaction Transaction(LOCTEXT("SetNotifyTimeTransaction", "Set Anim Notify trigger time")); SourceTrack->Sequence->Modify(); INotifyNodeObjectInterface* LocalNodeObject = SourceTrack->NotifyNodes[MenuContext->NodeIndex]->NodeObjectInterface; float NewTime = FMath::Clamp(InValue, 0.0f, SourceTrack->Sequence->GetPlayLength() - LocalNodeObject->GetDuration()); LocalNodeObject->SetTime(NewTime); if (FAnimNotifyEvent* Event = LocalNodeObject->GetNotifyEvent()) { Event->RefreshTriggerOffset(SourceTrack->Sequence->CalculateOffsetForNotify(Event->GetTime())); if (Event->GetDuration() > 0.0f) { Event->RefreshEndTriggerOffset(SourceTrack->Sequence->CalculateOffsetForNotify(Event->GetTime() + Event->GetDuration())); } } SourceTrack->OnUpdatePanel.ExecuteIfBound(); FSlateApplication::Get().DismissAllMenus(); } }) ] ]; Section.AddEntry( FToolMenuEntry::InitWidget(TEXT("AnimNotifyContextMenuTimeWidget"), TimeWidget, FText::FromString("Notify Begin Time"), true, false) ); // Add item to directly set notify frame TSharedRef<SWidget> FrameWidget = SNew(SBox) .HAlign(HAlign_Right) .ToolTipText(LOCTEXT("SetFrameToolTip", "Set the frame of this notify directly")) [ SNew(SBox) .Padding(FMargin(4.0f, 0.0f, 0.0f, 0.0f)) .WidthOverride(100.0f) [ SNew(SNumericEntryBox<int32>) .Font(FAppStyle::GetFontStyle(TEXT("MenuItem.Font"))) .MinValue(0) .MaxValue(SourceTrack->Sequence->GetNumberOfSampledKeys()) .Value(SourceTrack->Sequence->GetFrameAtTime(MenuContext->NodeObject->GetTime())) .AllowSpin(false) .OnValueCommitted_Lambda([SourceTrack, MenuContext](int32 InValue, ETextCommit::Type InCommitType) { if (InCommitType == ETextCommit::OnEnter && SourceTrack->NotifyNodes.IsValidIndex(MenuContext->NodeIndex)) { const FScopedTransaction Transaction(LOCTEXT("SetNotifyFrameTransaction", "Set Anim Notify trigger frame index")); SourceTrack->Sequence->Modify(); INotifyNodeObjectInterface* LocalNodeObject = SourceTrack->NotifyNodes[MenuContext->NodeIndex]->NodeObjectInterface; float NewTime = FMath::Clamp(SourceTrack->Sequence->GetTimeAtFrame(InValue), 0.0f, SourceTrack->Sequence->GetPlayLength() - LocalNodeObject->GetDuration()); LocalNodeObject->SetTime(NewTime); if (FAnimNotifyEvent* Event = LocalNodeObject->GetNotifyEvent()) { Event->RefreshTriggerOffset(SourceTrack->Sequence->CalculateOffsetForNotify(Event->GetTime())); if (Event->GetDuration() > 0.0f) { Event->RefreshEndTriggerOffset(SourceTrack->Sequence->CalculateOffsetForNotify(Event->GetTime() + Event->GetDuration())); } } SourceTrack->OnUpdatePanel.ExecuteIfBound(); FSlateApplication::Get().DismissAllMenus(); } }) ] ]; Section.AddEntry( FToolMenuEntry::InitWidget(TEXT("AnimNotifyContextMenuFrameWidget"), FrameWidget, FText::FromString("Notify Frame"), true, false) ); if (MenuContext->NotifyEvent) { // add menu to get threshold weight for triggering this notify TSharedRef<SWidget> ThresholdWeightWidget = SNew(SBox) .HAlign(HAlign_Right) .ToolTipText(LOCTEXT("MinTriggerWeightToolTip", "The minimum weight to trigger this notify")) [ SNew(SBox) .Padding(FMargin(4.0f, 0.0f, 0.0f, 0.0f)) .WidthOverride(100.0f) [ SNew(SNumericEntryBox<float>) .Font(FAppStyle::GetFontStyle(TEXT("MenuItem.Font"))) .MinValue(0.0f) .MaxValue(1.0f) .Value(MenuContext->NotifyEvent->TriggerWeightThreshold) .AllowSpin(false) .OnValueCommitted_Lambda([SourceTrack, MenuContext](float InValue, ETextCommit::Type InCommitType) { if (InCommitType == ETextCommit::OnEnter && SourceTrack->AnimNotifies.IsValidIndex(MenuContext->NotifyIndex)) { const FScopedTransaction Transaction(LOCTEXT("SetNotifyWeightTransaction", "Set Anim Notify trigger weight")); SourceTrack->Sequence->Modify(); float NewWeight = FMath::Max(InValue, ZERO_ANIMWEIGHT_THRESH); SourceTrack->AnimNotifies[MenuContext->NotifyIndex]->TriggerWeightThreshold = NewWeight; FSlateApplication::Get().DismissAllMenus(); } }) ] ]; Section.AddEntry( FToolMenuEntry::InitWidget(TEXT("AnimNotifyContextMenuTriggerWeightWidget"), ThresholdWeightWidget, FText::FromString("Min Trigger Weight"), true, false) ); // Add menu for changing duration if this is an AnimNotifyState if (MenuContext->NotifyEvent->NotifyStateClass) { TSharedRef<SWidget> NotifyStateDurationWidget = SNew(SBox) .HAlign(HAlign_Right) .ToolTipText(LOCTEXT("SetAnimStateDuration_ToolTip", "The duration of this Anim Notify State")) [ SNew(SBox) .Padding(FMargin(4.0f, 0.0f, 0.0f, 0.0f)) .WidthOverride(100.0f) [ SNew(SNumericEntryBox<float>) .Font(FAppStyle::GetFontStyle(TEXT("MenuItem.Font"))) .MinValue(SAnimNotifyNode::MinimumStateDuration) .MinSliderValue(SAnimNotifyNode::MinimumStateDuration) .MaxSliderValue(100.0f) .Value(MenuContext->NotifyEvent->GetDuration()) .AllowSpin(false) .OnValueCommitted_Lambda([SourceTrack, MenuContext](float InValue, ETextCommit::Type InCommitType) { if (InCommitType == ETextCommit::OnEnter && SourceTrack->AnimNotifies.IsValidIndex(MenuContext->NotifyIndex)) { const FScopedTransaction Transaction(LOCTEXT("SetNotifyDurationSecondsTransaction", "Set Anim Notify State duration in seconds")); SourceTrack->Sequence->Modify(); float NewDuration = FMath::Max(InValue, SAnimNotifyNode::MinimumStateDuration); float MaxDuration = SourceTrack->Sequence->GetPlayLength() - SourceTrack->AnimNotifies[MenuContext->NotifyIndex]->GetTime(); NewDuration = FMath::Min(NewDuration, MaxDuration); SourceTrack->AnimNotifies[MenuContext->NotifyIndex]->SetDuration(NewDuration); // If we have a delegate bound to refresh the offsets, call it. // This is used by the montage editor to keep the offsets up to date. SourceTrack->OnRequestRefreshOffsets.ExecuteIfBound(); FSlateApplication::Get().DismissAllMenus(); } }) ] ]; Section.AddEntry( FToolMenuEntry::InitWidget(TEXT("AnimNotifyContextStateDurationWidget"), NotifyStateDurationWidget, FText::FromString("Anim Notify State Duration"), true, false) ); TSharedRef<SWidget> NotifyStateDurationFramesWidget = SNew(SBox) .HAlign(HAlign_Right) .ToolTipText(LOCTEXT("SetAnimStateDurationFrames_ToolTip", "The duration of this Anim Notify State in frames")) [ SNew(SBox) .Padding(FMargin(4.0f, 0.0f, 0.0f, 0.0f)) .WidthOverride(100.0f) [ SNew(SNumericEntryBox<int32>) .Font(FAppStyle::GetFontStyle(TEXT("MenuItem.Font"))) .MinValue(1) .MinSliderValue(1) .MaxSliderValue(SourceTrack->Sequence->GetNumberOfSampledKeys()) .Value(SourceTrack->Sequence->GetFrameAtTime(MenuContext->NotifyEvent->GetDuration())) .AllowSpin(false) .OnValueCommitted_Lambda([SourceTrack, MenuContext](int32 InValue, ETextCommit::Type InCommitType) { if (InCommitType == ETextCommit::OnEnter && SourceTrack->AnimNotifies.IsValidIndex(MenuContext->NotifyIndex)) { const FScopedTransaction Transaction(LOCTEXT("SetNotifyDurationFramesTransaction", "Set Anim Notify State duration in frames")); SourceTrack->Sequence->Modify(); float NewDuration = FMath::Max(SourceTrack->Sequence->GetTimeAtFrame(InValue), SAnimNotifyNode::MinimumStateDuration); float MaxDuration = SourceTrack->Sequence->GetPlayLength() - SourceTrack->AnimNotifies[MenuContext->NotifyIndex]->GetTime(); NewDuration = FMath::Min(NewDuration, MaxDuration); SourceTrack->AnimNotifies[MenuContext->NotifyIndex]->SetDuration(NewDuration); // If we have a delegate bound to refresh the offsets, call it. // This is used by the montage editor to keep the offsets up to date. SourceTrack->OnRequestRefreshOffsets.ExecuteIfBound(); FSlateApplication::Get().DismissAllMenus(); } }) ] ]; Section.AddEntry( FToolMenuEntry::InitWidget(TEXT("AnimNotifyContextMenuStateFramesWidget"), NotifyStateDurationFramesWidget, FText::FromString("Anim Notify State Frames"), true, false) ); } } } } else { Section.AddSubMenu(TEXT("AddNotify"), NSLOCTEXT("NewNotifySubMenu", "NewNotifySubMenuAddNotify", "Add Notify..."), NSLOCTEXT("NewNotifySubMenu", "NewNotifySubMenuAddNotifyToolTip", "Add AnimNotifyEvent"), FNewMenuDelegate::CreateRaw(SourceTrack.Get(), &SAnimNotifyTrack::FillNewNotifyMenu, false), false, FSlateIcon()); Section.AddSubMenu(TEXT("AddNotifyState"), NSLOCTEXT("NewNotifySubMenu", "NewNotifySubMenuAddNotifyState", "Add Notify State..."), NSLOCTEXT("NewNotifySubMenu", "NewNotifySubMenuAddNotifyStateToolTip", "Add AnimNotifyState"), FNewMenuDelegate::CreateRaw(SourceTrack.Get(), &SAnimNotifyTrack::FillNewNotifyStateMenu, false), false, FSlateIcon()); if (SourceTrack->Sequence->IsA(UAnimSequence::StaticClass())) { Section.AddSubMenu(TEXT("AddSyncMarker"), NSLOCTEXT("NewSyncMarkerSubMenu", "NewSyncMarkerSubMenuAddNotifyState", "Add Sync Marker..."), NSLOCTEXT("NewSyncMarkerSubMenu", "NewSyncMarkerSubMenuAddNotifyStateToolTip", "Create a new animation sync marker"), FNewMenuDelegate::CreateRaw(SourceTrack.Get(), &SAnimNotifyTrack::FillNewSyncMarkerMenu, false), false, FSlateIcon()); } Section.AddMenuEntry(TEXT("ManageNotifies"), NSLOCTEXT("NewNotifySubMenu", "ManageNotifies", "Manage Notifies..."), NSLOCTEXT("NewNotifySubMenu", "ManageNotifiesToolTip", "Opens the Manage Notifies window"), FSlateIcon(), FUIAction(FExecuteAction::CreateSP(SourceTrack.Get(), &SAnimNotifyTrack::OnManageNotifies))); } FToolMenuSection& EditSection = InMenu->AddSection("AnimEdit", LOCTEXT("NotifyEditHeading", "Edit")); if (MenuContext->NodeObject) { // copy notify menu item EditSection.AddMenuEntry(FAnimNotifyPanelCommands::Get().CopyNotifies); // allow it to delete EditSection.AddMenuEntry(FAnimNotifyPanelCommands::Get().DeleteNotify); // allow it to cut notifies EditSection.AddMenuEntry(FAnimNotifyPanelCommands::Get().CutNotifies); if (MenuContext->NotifyEvent) { // For the "Replace With..." menu, make sure the current AnimNotify selection is valid for replacement if (SourceTrack->OnGetIsAnimNotifySelectionValidforReplacement.IsBound() && SourceTrack->OnGetIsAnimNotifySelectionValidforReplacement.Execute()) { // If this is an AnimNotifyState (has duration) allow it to be replaced with other AnimNotifyStates if (MenuContext->NotifyEvent->NotifyStateClass) { EditSection.AddSubMenu(TEXT("ReplaceWithNotifyState"), NSLOCTEXT("NewNotifySubMenu", "NewNotifySubMenuReplaceWithNotifyState", "Replace with Notify State..."), NSLOCTEXT("NewNotifySubMenu", "NewNotifySubMenuReplaceWithNotifyStateToolTip", "Replace with AnimNotifyState"), FNewMenuDelegate::CreateRaw(SourceTrack.Get(), &SAnimNotifyTrack::FillNewNotifyStateMenu, true), false, FSlateIcon()); } // If this is a regular AnimNotify (no duration) allow it to be replaced with other AnimNotifies else { EditSection.AddSubMenu(TEXT("ReplaceWithNotify"), NSLOCTEXT("NewNotifySubMenu", "NewNotifySubMenuReplaceWithNotify", "Replace with Notify..."), NSLOCTEXT("NewNotifySubMenu", "NewNotifySubMenuReplaceWithNotifyToolTip", "Replace with AnimNotifyEvent"), FNewMenuDelegate::CreateRaw(SourceTrack.Get(), &SAnimNotifyTrack::FillNewNotifyMenu, true), false, FSlateIcon() ); } } } else { if (MenuContext->NodeObject->GetType() == ENotifyNodeObjectTypes::SYNC_MARKER) { EditSection.AddSubMenu(TEXT("ReplaceSyncMarkers"), NSLOCTEXT("NewNotifySubMenu", "NewNotifySubMenuReplaceWithSyncMarker", "Replace Sync Marker(s)..."), NSLOCTEXT("NewNotifySubMenu", "NewNotifySubMenuReplaceWithSyncMarkerToolTip", "Replace the selected sync markers"), FNewMenuDelegate::CreateRaw(SourceTrack.Get(), &SAnimNotifyTrack::FillNewSyncMarkerMenu, true), false, FSlateIcon() ); } } } else { FString PropertyString; const TCHAR* Buffer; float OriginalTime; float OriginalLength; int32 TrackSpan; FUIAction NewAction; //Check whether can we show menu item to paste anim notify event if (ReadNotifyPasteHeader(PropertyString, Buffer, OriginalTime, OriginalLength, TrackSpan)) { // paste notify menu item if (SourceTrack->IsSingleNodeInClipboard()) { EditSection.AddMenuEntry(FAnimNotifyPanelCommands::Get().PasteNotifies); } else { NewAction.ExecuteAction.BindRaw( SourceTrack.Get(), &SAnimNotifyTrack::OnPasteNotifyClicked, ENotifyPasteMode::MousePosition, ENotifyPasteMultipleMode::Relative); EditSection.AddMenuEntry(TEXT("PasteMultipleRelative"), LOCTEXT("PasteMultRel", "Paste Multiple Relative"), LOCTEXT("PasteMultRelToolTip", "Paste multiple notifies beginning at the mouse cursor, maintaining the same relative spacing as the source."), FSlateIcon(), NewAction); EditSection.AddMenuEntry(FAnimNotifyPanelCommands::Get().PasteNotifies, LOCTEXT("PasteMultAbs", "Paste Multiple Absolute"), LOCTEXT("PasteMultAbsToolTip", "Paste multiple notifies beginning at the mouse cursor, maintaining absolute spacing.")); } if (OriginalTime < SourceTrack->Sequence->GetPlayLength()) { NewAction.ExecuteAction.BindRaw( SourceTrack.Get(), &SAnimNotifyTrack::OnPasteNotifyClicked, ENotifyPasteMode::OriginalTime, ENotifyPasteMultipleMode::Absolute); FText DisplayText = FText::Format(LOCTEXT("PasteAtOriginalTime", "Paste at original time ({0})"), FText::AsNumber(OriginalTime)); EditSection.AddMenuEntry(TEXT("Paste at Original Time"), DisplayText, LOCTEXT("PasteAtOriginalTimeToolTip", "Paste animation notify event at the time it was set to when it was copied"), FSlateIcon(), NewAction); } } } FToolMenuSection& ViewSection = InMenu->AddSection("AnimView", LOCTEXT("NotifyViewHeading", "View")); if (MenuContext->NotifyEvent) { UObject* NotifyObject = MenuContext->NotifyEvent->Notify; NotifyObject = NotifyObject ? NotifyObject : ToRawPtr(MenuContext->NotifyEvent->NotifyStateClass); FUIAction NewAction; if (NotifyObject) { if (Cast<UBlueprintGeneratedClass>(NotifyObject->GetClass())) { if (UBlueprint* Blueprint = Cast<UBlueprint>(NotifyObject->GetClass()->ClassGeneratedBy)) { NewAction.ExecuteAction.BindRaw( SourceTrack.Get(), &SAnimNotifyTrack::OnOpenNotifySource, Blueprint); ViewSection.AddMenuEntry(TEXT("OpenNotifyBlueprint"), LOCTEXT("OpenNotifyBlueprint", "Open Notify Blueprint"), LOCTEXT("OpenNotifyBlueprintTooltip", "Opens the source blueprint for this notify"), FSlateIcon(), NewAction); } } } else { // skeleton notify NewAction.ExecuteAction.BindRaw( SourceTrack.Get(), &SAnimNotifyTrack::OnFindReferences, MenuContext->NodeObject->GetName(), true); ViewSection.AddMenuEntry(TEXT("FindReferences"), LOCTEXT("FindNotifyReferences", "Find/Replace References..."), LOCTEXT("FindNotifyReferencesTooltip", "Find, replace and remove references to this  notify in the find/replace tab"), FSlateIcon(), NewAction); } } else if (MenuContext->NodeObject && MenuContext->NodeObject->GetType() == ENotifyNodeObjectTypes::SYNC_MARKER) { FUIAction NewAction; NewAction.ExecuteAction.BindRaw( SourceTrack.Get(), &SAnimNotifyTrack::OnFindReferences, MenuContext->NodeObject->GetName(), true); ViewSection.AddMenuEntry(TEXT("FindSyncReferences"), LOCTEXT("FindSyncMarkerReferences", "Find/Replace References..."), LOCTEXT("FindSyncMarkerReferencesTooltip", "Find, replace and remove references to this sync marker in the find/replace tab"), FSlateIcon(), NewAction); } }))
2035 Возвращает Menu
```

<a id="sym-1071683"></a>

## SAnimNotifyTrack::CreateContextMenuContent::__anon04e6a2fe0402

Source/Editor/Persona/Private/SAnimNotifyPanel.cpp, строка 1606 · function

```
SAnimNotifyTrack::CreateContextMenuContent::__anon04e6a2fe0402(UToolMenu* InMenu)
```

Лямбда AST · строки 1606–2034

```
1605 Захват лямбды — []
1607 Объявляет — FToolMenuSection& Section = InMenu->AddSection("AnimNotify", LOCTEXT("NotifyHeading", "Notify"));
1608 Объявляет — UAnimNotifyPanelContextMenuContext* MenuContext = InMenu->FindContext<UAnimNotifyPanelContextMenuContext>();
1609 Объявляет — TSharedPtr< SAnimNotifyTrack> SourceTrack = MenuContext->NotifyTrack.Pin();
1610 Если (MenuContext->NodeObject)
1612   Если (!SourceTrack->NotifyNodes[MenuContext->NodeIndex]->bSelected)
1614     Вызывает SourceTrack->SelectTrackObjectNode(MenuContext->NodeIndex, MenuContext->MouseEvent.IsControlDown())
1617   Если (SourceTrack->IsSingleNodeSelected())
1620     Объявляет — TSharedRef<SWidget> TimeWidget = SNew(SBox) .HAlign(HAlign_Right) .ToolTipText(LOCTEXT("SetTimeToolTip", "Set the time of this notify directly")) [ SNew(SBox) .Padding(FMargin(4.0f, 0.0f, 0.0f, 0.0f)) .WidthOverride(100.0f) [ SNew(SNumericEntryBox<float>) .Font(FAppStyle::GetFontStyle(TEXT("MenuItem.Font"))) .MinValue(0.0f) .MaxValue(SourceTrack->Sequence->GetPlayLength()) .Value(MenuContext->NodeObject->GetTime()) .AllowSpin(false) .OnValueCommitted_Lambda([SourceTrack, MenuContext](float InValue, ETextCommit::Type InCommitType) { if (InCommitType == ETextCommit::OnEnter && SourceTrack->NotifyNodes.IsValidIndex(MenuContext->NodeIndex)) { const FScopedTransaction Transaction(LOCTEXT("SetNotifyTimeTransaction", "Set Anim Notify trigger time")); SourceTrack->Sequence->Modify(); INotifyNodeObjectInterface* LocalNodeObject = SourceTrack->NotifyNodes[MenuContext->NodeIndex]->NodeObjectInterface; float NewTime = FMath::Clamp(InValue, 0.0f, SourceTrack->Sequence->GetPlayLength() - LocalNodeObject->GetDuration()); LocalNodeObject->SetTime(NewTime); if (FAnimNotifyEvent* Event = LocalNodeObject->GetNotifyEvent()) { Event->RefreshTriggerOffset(SourceTrack->Sequence->CalculateOffsetForNotify(Event->GetTime())); if (Event->GetDuration() > 0.0f) { Event->RefreshEndTriggerOffset(SourceTrack->Sequence->CalculateOffsetForNotify(Event->GetTime() + Event->GetDuration())); } } SourceTrack->OnUpdatePanel.ExecuteIfBound(); FSlateApplication::Get().DismissAllMenus(); } }) ] ];
1663     Вызывает Section.AddEntry( FToolMenuEntry::InitWidget(TEXT("AnimNotifyContextMenuTimeWidget"), TimeWidget, FText::FromString("Notify Begin Time"), true, false) )
1669     Объявляет — TSharedRef<SWidget> FrameWidget = SNew(SBox) .HAlign(HAlign_Right) .ToolTipText(LOCTEXT("SetFrameToolTip", "Set the frame of this notify directly")) [ SNew(SBox) .Padding(FMargin(4.0f, 0.0f, 0.0f, 0.0f)) .WidthOverride(100.0f) [ SNew(SNumericEntryBox<int32>) .Font(FAppStyle::GetFontStyle(TEXT("MenuItem.Font"))) .MinValue(0) .MaxValue(SourceTrack->Sequence->GetNumberOfSampledKeys()) .Value(SourceTrack->Sequence->GetFrameAtTime(MenuContext->NodeObject->GetTime())) .AllowSpin(false) .OnValueCommitted_Lambda([SourceTrack, MenuContext](int32 InValue, ETextCommit::Type InCommitType) { if (InCommitType == ETextCommit::OnEnter && SourceTrack->NotifyNodes.IsValidIndex(MenuContext->NodeIndex)) { const FScopedTransaction Transaction(LOCTEXT("SetNotifyFrameTransaction", "Set Anim Notify trigger frame index")); SourceTrack->Sequence->Modify(); INotifyNodeObjectInterface* LocalNodeObject = SourceTrack->NotifyNodes[MenuContext->NodeIndex]->NodeObjectInterface; float NewTime = FMath::Clamp(SourceTrack->Sequence->GetTimeAtFrame(InValue), 0.0f, SourceTrack->Sequence->GetPlayLength() - LocalNodeObject->GetDuration()); LocalNodeObject->SetTime(NewTime); if (FAnimNotifyEvent* Event = LocalNodeObject->GetNotifyEvent()) { Event->RefreshTriggerOffset(SourceTrack->Sequence->CalculateOffsetForNotify(Event->GetTime())); if (Event->GetDuration() > 0.0f) { Event->RefreshEndTriggerOffset(SourceTrack->Sequence->CalculateOffsetForNotify(Event->GetTime() + Event->GetDuration())); } } SourceTrack->OnUpdatePanel.ExecuteIfBound(); FSlateApplication::Get().DismissAllMenus(); } }) ] ];
1711     Вызывает Section.AddEntry( FToolMenuEntry::InitWidget(TEXT("AnimNotifyContextMenuFrameWidget"), FrameWidget, FText::FromString("Notify Frame"), true, false) )
1716     Если (MenuContext->NotifyEvent)
1719       Объявляет — TSharedRef<SWidget> ThresholdWeightWidget = SNew(SBox) .HAlign(HAlign_Right) .ToolTipText(LOCTEXT("MinTriggerWeightToolTip", "The minimum weight to trigger this notify")) [ SNew(SBox) .Padding(FMargin(4.0f, 0.0f, 0.0f, 0.0f)) .WidthOverride(100.0f) [ SNew(SNumericEntryBox<float>) .Font(FAppStyle::GetFontStyle(TEXT("MenuItem.Font"))) .MinValue(0.0f) .MaxValue(1.0f) .Value(MenuContext->NotifyEvent->TriggerWeightThreshold) .AllowSpin(false) .OnValueCommitted_Lambda([SourceTrack, MenuContext](float InValue, ETextCommit::Type InCommitType) { if (InCommitType == ETextCommit::OnEnter && SourceTrack->AnimNotifies.IsValidIndex(MenuContext->NotifyIndex)) { const FScopedTransaction Transaction(LOCTEXT("SetNotifyWeightTransaction", "Set Anim Notify trigger weight")); SourceTrack->Sequence->Modify(); float NewWeight = FMath::Max(InValue, ZERO_ANIMWEIGHT_THRESH); SourceTrack->AnimNotifies[MenuContext->NotifyIndex]->TriggerWeightThreshold = NewWeight; FSlateApplication::Get().DismissAllMenus(); } }) ] ];
1750       Вызывает Section.AddEntry( FToolMenuEntry::InitWidget(TEXT("AnimNotifyContextMenuTriggerWeightWidget"), ThresholdWeightWidget, FText::FromString("Min Trigger Weight"), true, false) )
1756       Если (MenuContext->NotifyEvent->NotifyStateClass)
1758         Объявляет — TSharedRef<SWidget> NotifyStateDurationWidget = SNew(SBox) .HAlign(HAlign_Right) .ToolTipText(LOCTEXT("SetAnimStateDuration_ToolTip", "The duration of this Anim Notify State")) [ SNew(SBox) .Padding(FMargin(4.0f, 0.0f, 0.0f, 0.0f)) .WidthOverride(100.0f) [ SNew(SNumericEntryBox<float>) .Font(FAppStyle::GetFontStyle(TEXT("MenuItem.Font"))) .MinValue(SAnimNotifyNode::MinimumStateDuration) .MinSliderValue(SAnimNotifyNode::MinimumStateDuration) .MaxSliderValue(100.0f) .Value(MenuContext->NotifyEvent->GetDuration()) .AllowSpin(false) .OnValueCommitted_Lambda([SourceTrack, MenuContext](float InValue, ETextCommit::Type InCommitType) { if (InCommitType == ETextCommit::OnEnter && SourceTrack->AnimNotifies.IsValidIndex(MenuContext->NotifyIndex)) { const FScopedTransaction Transaction(LOCTEXT("SetNotifyDurationSecondsTransaction", "Set Anim Notify State duration in seconds")); SourceTrack->Sequence->Modify(); float NewDuration = FMath::Max(InValue, SAnimNotifyNode::MinimumStateDuration); float MaxDuration = SourceTrack->Sequence->GetPlayLength() - SourceTrack->AnimNotifies[MenuContext->NotifyIndex]->GetTime(); NewDuration = FMath::Min(NewDuration, MaxDuration); SourceTrack->AnimNotifies[MenuContext->NotifyIndex]->SetDuration(NewDuration); // If we have a delegate bound to refresh the offsets, call it. // This is used by the montage editor to keep the offsets up to date. SourceTrack->OnRequestRefreshOffsets.ExecuteIfBound(); FSlateApplication::Get().DismissAllMenus(); } }) ] ];
1796         Вызывает Section.AddEntry( FToolMenuEntry::InitWidget(TEXT("AnimNotifyContextStateDurationWidget"), NotifyStateDurationWidget, FText::FromString("Anim Notify State Duration"), true, false) )
1800         Объявляет — TSharedRef<SWidget> NotifyStateDurationFramesWidget = SNew(SBox) .HAlign(HAlign_Right) .ToolTipText(LOCTEXT("SetAnimStateDurationFrames_ToolTip", "The duration of this Anim Notify State in frames")) [ SNew(SBox) .Padding(FMargin(4.0f, 0.0f, 0.0f, 0.0f)) .WidthOverride(100.0f) [ SNew(SNumericEntryBox<int32>) .Font(FAppStyle::GetFontStyle(TEXT("MenuItem.Font"))) .MinValue(1) .MinSliderValue(1) .MaxSliderValue(SourceTrack->Sequence->GetNumberOfSampledKeys()) .Value(SourceTrack->Sequence->GetFrameAtTime(MenuContext->NotifyEvent->GetDuration())) .AllowSpin(false) .OnValueCommitted_Lambda([SourceTrack, MenuContext](int32 InValue, ETextCommit::Type InCommitType) { if (InCommitType == ETextCommit::OnEnter && SourceTrack->AnimNotifies.IsValidIndex(MenuContext->NotifyIndex)) { const FScopedTransaction Transaction(LOCTEXT("SetNotifyDurationFramesTransaction", "Set Anim Notify State duration in frames")); SourceTrack->Sequence->Modify(); float NewDuration = FMath::Max(SourceTrack->Sequence->GetTimeAtFrame(InValue), SAnimNotifyNode::MinimumStateDuration); float MaxDuration = SourceTrack->Sequence->GetPlayLength() - SourceTrack->AnimNotifies[MenuContext->NotifyIndex]->GetTime(); NewDuration = FMath::Min(NewDuration, MaxDuration); SourceTrack->AnimNotifies[MenuContext->NotifyIndex]->SetDuration(NewDuration); // If we have a delegate bound to refresh the offsets, call it. // This is used by the montage editor to keep the offsets up to date. SourceTrack->OnRequestRefreshOffsets.ExecuteIfBound(); FSlateApplication::Get().DismissAllMenus(); } }) ] ];
1838         Вызывает Section.AddEntry( FToolMenuEntry::InitWidget(TEXT("AnimNotifyContextMenuStateFramesWidget"), NotifyStateDurationFramesWidget, FText::FromString("Anim Notify State Frames"), true, false) )
1848 Иначе
1850   Вызывает Section.AddSubMenu(TEXT("AddNotify"), NSLOCTEXT("NewNotifySubMenu", "NewNotifySubMenuAddNotify", "Add Notify..."), NSLOCTEXT("NewNotifySubMenu", "NewNotifySubMenuAddNotifyToolTip", "Add AnimNotifyEvent"), FNewMenuDelegate::CreateRaw(SourceTrack.Get(), &SAnimNotifyTrack::FillNewNotifyMenu, false), false, FSlateIcon())
1857   Вызывает Section.AddSubMenu(TEXT("AddNotifyState"), NSLOCTEXT("NewNotifySubMenu", "NewNotifySubMenuAddNotifyState", "Add Notify State..."), NSLOCTEXT("NewNotifySubMenu", "NewNotifySubMenuAddNotifyStateToolTip", "Add AnimNotifyState"), FNewMenuDelegate::CreateRaw(SourceTrack.Get(), &SAnimNotifyTrack::FillNewNotifyStateMenu, false), false, FSlateIcon())
1865   Если (SourceTrack->Sequence->IsA(UAnimSequence::StaticClass()))
1867     Вызывает Section.AddSubMenu(TEXT("AddSyncMarker"), NSLOCTEXT("NewSyncMarkerSubMenu", "NewSyncMarkerSubMenuAddNotifyState", "Add Sync Marker..."), NSLOCTEXT("NewSyncMarkerSubMenu", "NewSyncMarkerSubMenuAddNotifyStateToolTip", "Create a new animation sync marker"), FNewMenuDelegate::CreateRaw(SourceTrack.Get(), &SAnimNotifyTrack::FillNewSyncMarkerMenu, false), false, FSlateIcon())
1875   Вызывает Section.AddMenuEntry(TEXT("ManageNotifies"), NSLOCTEXT("NewNotifySubMenu", "ManageNotifies", "Manage Notifies..."), NSLOCTEXT("NewNotifySubMenu", "ManageNotifiesToolTip", "Opens the Manage Notifies window"), FSlateIcon(), FUIAction(FExecuteAction::CreateSP(SourceTrack.Get(), &SAnimNotifyTrack::OnManageNotifies)))
1882 Объявляет — FToolMenuSection& EditSection = InMenu->AddSection("AnimEdit", LOCTEXT("NotifyEditHeading", "Edit"));
1883 Если (MenuContext->NodeObject)
1886   Вызывает EditSection.AddMenuEntry(FAnimNotifyPanelCommands::Get().CopyNotifies)
1889   Вызывает EditSection.AddMenuEntry(FAnimNotifyPanelCommands::Get().DeleteNotify)
1892   Вызывает EditSection.AddMenuEntry(FAnimNotifyPanelCommands::Get().CutNotifies)
1894   Если (MenuContext->NotifyEvent)
1897     Если (SourceTrack->OnGetIsAnimNotifySelectionValidforReplacement.IsBound() && SourceTrack->OnGetIsAnimNotifySelectionValidforReplacement.Execute())
1900       Если (MenuContext->NotifyEvent->NotifyStateClass)
1902         Вызывает EditSection.AddSubMenu(TEXT("ReplaceWithNotifyState"), NSLOCTEXT("NewNotifySubMenu", "NewNotifySubMenuReplaceWithNotifyState", "Replace with Notify State..."), NSLOCTEXT("NewNotifySubMenu", "NewNotifySubMenuReplaceWithNotifyStateToolTip", "Replace with AnimNotifyState"), FNewMenuDelegate::CreateRaw(SourceTrack.Get(), &SAnimNotifyTrack::FillNewNotifyStateMenu, true), false, FSlateIcon())
1910       Иначе
1912         Вызывает EditSection.AddSubMenu(TEXT("ReplaceWithNotify"), NSLOCTEXT("NewNotifySubMenu", "NewNotifySubMenuReplaceWithNotify", "Replace with Notify..."), NSLOCTEXT("NewNotifySubMenu", "NewNotifySubMenuReplaceWithNotifyToolTip", "Replace with AnimNotifyEvent"), FNewMenuDelegate::CreateRaw(SourceTrack.Get(), &SAnimNotifyTrack::FillNewNotifyMenu, true), false, FSlateIcon() )
1922   Иначе
1924     Если (MenuContext->NodeObject->GetType() == ENotifyNodeObjectTypes::SYNC_MARKER)
1926       Вызывает EditSection.AddSubMenu(TEXT("ReplaceSyncMarkers"), NSLOCTEXT("NewNotifySubMenu", "NewNotifySubMenuReplaceWithSyncMarker", "Replace Sync Marker(s)..."), NSLOCTEXT("NewNotifySubMenu", "NewNotifySubMenuReplaceWithSyncMarkerToolTip", "Replace the selected sync markers"), FNewMenuDelegate::CreateRaw(SourceTrack.Get(), &SAnimNotifyTrack::FillNewSyncMarkerMenu, true), false, FSlateIcon() )
1936 Иначе
1938   Объявляет — FString PropertyString;
1939   Объявляет — const TCHAR* Buffer;
1940   Объявляет — float OriginalTime;
1941   Объявляет — float OriginalLength;
1942   Объявляет — int32 TrackSpan;
1943   Объявляет — FUIAction NewAction;
1945   Если (ReadNotifyPasteHeader(PropertyString, Buffer, OriginalTime, OriginalLength, TrackSpan))
1948     Если (SourceTrack->IsSingleNodeInClipboard())
1950       Вызывает EditSection.AddMenuEntry(FAnimNotifyPanelCommands::Get().PasteNotifies)
1952     Иначе
1954       Вызывает NewAction.ExecuteAction.BindRaw( SourceTrack.Get(), &SAnimNotifyTrack::OnPasteNotifyClicked, ENotifyPasteMode::MousePosition, ENotifyPasteMultipleMode::Relative)
1957       Вызывает EditSection.AddMenuEntry(TEXT("PasteMultipleRelative"), LOCTEXT("PasteMultRel", "Paste Multiple Relative"), LOCTEXT("PasteMultRelToolTip", "Paste multiple notifies beginning at the mouse cursor, maintaining the same relative spacing as the source."), FSlateIcon(), NewAction)
1963       Вызывает EditSection.AddMenuEntry(FAnimNotifyPanelCommands::Get().PasteNotifies, LOCTEXT("PasteMultAbs", "Paste Multiple Absolute"), LOCTEXT("PasteMultAbsToolTip", "Paste multiple notifies beginning at the mouse cursor, maintaining absolute spacing."))
1968     Если (OriginalTime < SourceTrack->Sequence->GetPlayLength())
1970       Вызывает NewAction.ExecuteAction.BindRaw( SourceTrack.Get(), &SAnimNotifyTrack::OnPasteNotifyClicked, ENotifyPasteMode::OriginalTime, ENotifyPasteMultipleMode::Absolute)
1973       Объявляет — FText DisplayText = FText::Format(LOCTEXT("PasteAtOriginalTime", "Paste at original time ({0})"), FText::AsNumber(OriginalTime));
1975       Вызывает EditSection.AddMenuEntry(TEXT("Paste at Original Time"), DisplayText, LOCTEXT("PasteAtOriginalTimeToolTip", "Paste animation notify event at the time it was set to when it was copied"), FSlateIcon(), NewAction)
1985 Объявляет — FToolMenuSection& ViewSection = InMenu->AddSection("AnimView", LOCTEXT("NotifyViewHeading", "View"));
1986 Если (MenuContext->NotifyEvent)
1988   Объявляет — UObject* NotifyObject = MenuContext->NotifyEvent->Notify;
1989   Записывает в NotifyObject значение NotifyObject ? NotifyObject : ToRawPtr(MenuContext->NotifyEvent->NotifyStateClass)
1990   Объявляет — FUIAction NewAction;
1992   Если (NotifyObject)
1994     Если (Cast<UBlueprintGeneratedClass>(NotifyObject->GetClass()))
1996       Если (UBlueprint* Blueprint = Cast<UBlueprint>(NotifyObject->GetClass()->ClassGeneratedBy))
1998         Вызывает NewAction.ExecuteAction.BindRaw( SourceTrack.Get(), &SAnimNotifyTrack::OnOpenNotifySource, Blueprint)
2000         Вызывает ViewSection.AddMenuEntry(TEXT("OpenNotifyBlueprint"), LOCTEXT("OpenNotifyBlueprint", "Open Notify Blueprint"), LOCTEXT("OpenNotifyBlueprintTooltip", "Opens the source blueprint for this notify"), FSlateIcon(), NewAction)
2008   Иначе
2011     Вызывает NewAction.ExecuteAction.BindRaw( SourceTrack.Get(), &SAnimNotifyTrack::OnFindReferences, MenuContext->NodeObject->GetName(), true)
2013     Вызывает ViewSection.AddMenuEntry(TEXT("FindReferences"), LOCTEXT("FindNotifyReferences", "Find/Replace References..."), LOCTEXT("FindNotifyReferencesTooltip", "Find, replace and remove references to this  notify in the find/replace tab"), FSlateIcon(), NewAction)
2021 Иначе
2021   Если (MenuContext->NodeObject && MenuContext->NodeObject->GetType() == ENotifyNodeObjectTypes::SYNC_MARKER)
2023     Объявляет — FUIAction NewAction;
2024     Вызывает NewAction.ExecuteAction.BindRaw( SourceTrack.Get(), &SAnimNotifyTrack::OnFindReferences, MenuContext->NodeObject->GetName(), true)
2027     Вызывает ViewSection.AddMenuEntry(TEXT("FindSyncReferences"), LOCTEXT("FindSyncMarkerReferences", "Find/Replace References..."), LOCTEXT("FindSyncMarkerReferencesTooltip", "Find, replace and remove references to this sync marker in the find/replace tab"), FSlateIcon(), NewAction)
```

<a id="sym-1071684"></a>

## SAnimNotifyTrack::CreateContextMenuContent::__anon04e6a2fe0402::__anon04e6a2fe0502

Source/Editor/Persona/Private/SAnimNotifyPanel.cpp, строка 1636 · function

```
SAnimNotifyTrack::CreateContextMenuContent::__anon04e6a2fe0402::__anon04e6a2fe0502(float InValue, ETextCommit::Type InCommitType)
```

Лямбда AST · строки 1636–1659

```
1635 Захват лямбды — [SourceTrack, MenuContext]
1637 Если (InCommitType == ETextCommit::OnEnter && SourceTrack->NotifyNodes.IsValidIndex(MenuContext->NodeIndex))
1639   Объявляет — const FScopedTransaction Transaction(LOCTEXT("SetNotifyTimeTransaction", "Set Anim Notify trigger time"));
1640   Вызывает SourceTrack->Sequence->Modify()
1642   Объявляет — INotifyNodeObjectInterface* LocalNodeObject = SourceTrack->NotifyNodes[MenuContext->NodeIndex]->NodeObjectInterface;
1644   Объявляет — float NewTime = FMath::Clamp(InValue, 0.0f, SourceTrack->Sequence->GetPlayLength() - LocalNodeObject->GetDuration());
1645   Вызывает LocalNodeObject->SetTime(NewTime)
1647   Если (FAnimNotifyEvent* Event = LocalNodeObject->GetNotifyEvent())
1649     Вызывает Event->RefreshTriggerOffset(SourceTrack->Sequence->CalculateOffsetForNotify(Event->GetTime()))
1650     Если (Event->GetDuration() > 0.0f)
1652       Вызывает Event->RefreshEndTriggerOffset(SourceTrack->Sequence->CalculateOffsetForNotify(Event->GetTime() + Event->GetDuration()))
1655   Вызывает SourceTrack->OnUpdatePanel.ExecuteIfBound()
1657   Вызывает FSlateApplication::Get().DismissAllMenus()
```

<a id="sym-1071685"></a>

## SAnimNotifyTrack::CreateContextMenuContent::__anon04e6a2fe0402::__anon04e6a2fe0602

Source/Editor/Persona/Private/SAnimNotifyPanel.cpp, строка 1685 · function

```
SAnimNotifyTrack::CreateContextMenuContent::__anon04e6a2fe0402::__anon04e6a2fe0602(int32 InValue, ETextCommit::Type InCommitType)
```

Лямбда AST · строки 1685–1708

```
1684 Захват лямбды — [SourceTrack, MenuContext]
1686 Если (InCommitType == ETextCommit::OnEnter && SourceTrack->NotifyNodes.IsValidIndex(MenuContext->NodeIndex))
1688   Объявляет — const FScopedTransaction Transaction(LOCTEXT("SetNotifyFrameTransaction", "Set Anim Notify trigger frame index"));
1689   Вызывает SourceTrack->Sequence->Modify()
1691   Объявляет — INotifyNodeObjectInterface* LocalNodeObject = SourceTrack->NotifyNodes[MenuContext->NodeIndex]->NodeObjectInterface;
1693   Объявляет — float NewTime = FMath::Clamp(SourceTrack->Sequence->GetTimeAtFrame(InValue), 0.0f, SourceTrack->Sequence->GetPlayLength() - LocalNodeObject->GetDuration());
1694   Вызывает LocalNodeObject->SetTime(NewTime)
1696   Если (FAnimNotifyEvent* Event = LocalNodeObject->GetNotifyEvent())
1698     Вызывает Event->RefreshTriggerOffset(SourceTrack->Sequence->CalculateOffsetForNotify(Event->GetTime()))
1699     Если (Event->GetDuration() > 0.0f)
1701       Вызывает Event->RefreshEndTriggerOffset(SourceTrack->Sequence->CalculateOffsetForNotify(Event->GetTime() + Event->GetDuration()))
1704   Вызывает SourceTrack->OnUpdatePanel.ExecuteIfBound()
1706   Вызывает FSlateApplication::Get().DismissAllMenus()
```

<a id="sym-1071686"></a>

## SAnimNotifyTrack::CreateContextMenuContent::__anon04e6a2fe0402::__anon04e6a2fe0702

Source/Editor/Persona/Private/SAnimNotifyPanel.cpp, строка 1735 · function

```
SAnimNotifyTrack::CreateContextMenuContent::__anon04e6a2fe0402::__anon04e6a2fe0702(float InValue, ETextCommit::Type InCommitType)
```

Лямбда AST · строки 1735–1746

```
1734 Захват лямбды — [SourceTrack, MenuContext]
1736 Если (InCommitType == ETextCommit::OnEnter && SourceTrack->AnimNotifies.IsValidIndex(MenuContext->NotifyIndex))
1738   Объявляет — const FScopedTransaction Transaction(LOCTEXT("SetNotifyWeightTransaction", "Set Anim Notify trigger weight"));
1739   Вызывает SourceTrack->Sequence->Modify()
1741   Объявляет — float NewWeight = FMath::Max(InValue, ZERO_ANIMWEIGHT_THRESH);
1742   Записывает в SourceTrack->AnimNotifies[MenuContext->NotifyIndex]->TriggerWeightThreshold значение NewWeight
1744   Вызывает FSlateApplication::Get().DismissAllMenus()
```

<a id="sym-1071687"></a>

## SAnimNotifyTrack::CreateContextMenuContent::__anon04e6a2fe0402::__anon04e6a2fe0802

Source/Editor/Persona/Private/SAnimNotifyPanel.cpp, строка 1775 · function

```
SAnimNotifyTrack::CreateContextMenuContent::__anon04e6a2fe0402::__anon04e6a2fe0802(float InValue, ETextCommit::Type InCommitType)
```

Лямбда AST · строки 1775–1792

```
1774 Захват лямбды — [SourceTrack, MenuContext]
1776 Если (InCommitType == ETextCommit::OnEnter && SourceTrack->AnimNotifies.IsValidIndex(MenuContext->NotifyIndex))
1778   Объявляет — const FScopedTransaction Transaction(LOCTEXT("SetNotifyDurationSecondsTransaction", "Set Anim Notify State duration in seconds"));
1779   Вызывает SourceTrack->Sequence->Modify()
1781   Объявляет — float NewDuration = FMath::Max(InValue, SAnimNotifyNode::MinimumStateDuration);
1782   Объявляет — float MaxDuration = SourceTrack->Sequence->GetPlayLength() - SourceTrack->AnimNotifies[MenuContext->NotifyIndex]->GetTime();
1783   Записывает в NewDuration значение FMath::Min(NewDuration, MaxDuration)
1784   Вызывает SourceTrack->AnimNotifies[MenuContext->NotifyIndex]->SetDuration(NewDuration)
1788   Вызывает SourceTrack->OnRequestRefreshOffsets.ExecuteIfBound()
1790   Вызывает FSlateApplication::Get().DismissAllMenus()
```

<a id="sym-1071688"></a>

## SAnimNotifyTrack::CreateContextMenuContent::__anon04e6a2fe0402::__anon04e6a2fe0902

Source/Editor/Persona/Private/SAnimNotifyPanel.cpp, строка 1817 · function

```
SAnimNotifyTrack::CreateContextMenuContent::__anon04e6a2fe0402::__anon04e6a2fe0902(int32 InValue, ETextCommit::Type InCommitType)
```

Лямбда AST · строки 1817–1834

```
1816 Захват лямбды — [SourceTrack, MenuContext]
1818 Если (InCommitType == ETextCommit::OnEnter && SourceTrack->AnimNotifies.IsValidIndex(MenuContext->NotifyIndex))
1820   Объявляет — const FScopedTransaction Transaction(LOCTEXT("SetNotifyDurationFramesTransaction", "Set Anim Notify State duration in frames"));
1821   Вызывает SourceTrack->Sequence->Modify()
1823   Объявляет — float NewDuration = FMath::Max(SourceTrack->Sequence->GetTimeAtFrame(InValue), SAnimNotifyNode::MinimumStateDuration);
1824   Объявляет — float MaxDuration = SourceTrack->Sequence->GetPlayLength() - SourceTrack->AnimNotifies[MenuContext->NotifyIndex]->GetTime();
1825   Записывает в NewDuration значение FMath::Min(NewDuration, MaxDuration)
1826   Вызывает SourceTrack->AnimNotifies[MenuContext->NotifyIndex]->SetDuration(NewDuration)
1830   Вызывает SourceTrack->OnRequestRefreshOffsets.ExecuteIfBound()
1832   Вызывает FSlateApplication::Get().DismissAllMenus()
```

<a id="sym-1071689"></a>

## SAnimNotifyTrack::CanPasteAnimNotify

Source/Editor/Persona/Private/SAnimNotifyPanel.cpp, строка 2039 · function

```
bool SAnimNotifyTrack::CanPasteAnimNotify() const
```

AST · строки 2039–2047

```
2041 Объявляет — FString PropertyString;
2042 Объявляет — const TCHAR* Buffer;
2043 Объявляет — float OriginalTime;
2044 Объявляет — float OriginalLength;
2045 Объявляет — int32 TrackSpan;
2046 Возвращает ReadNotifyPasteHeader(PropertyString, Buffer, OriginalTime, OriginalLength, TrackSpan)
```

<a id="sym-1071690"></a>

## SAnimNotifyTrack::OnPasteNotifyClicked

Source/Editor/Persona/Private/SAnimNotifyPanel.cpp, строка 2049 · function

```
void SAnimNotifyTrack::OnPasteNotifyClicked(ENotifyPasteMode::Type PasteMode,ENotifyPasteMultipleMode::Type MultiplePasteType)
```

AST · строки 2049–2053

```
2051 Объявляет — float ClickTime = PasteMode == ENotifyPasteMode::MousePosition ? LastClickedTime : -1.0f;
2052 Вызывает OnPasteNodes.ExecuteIfBound(this, ClickTime, PasteMode, MultiplePasteType)
```

<a id="sym-1071691"></a>

## SAnimNotifyTrack::OnManageNotifies

Source/Editor/Persona/Private/SAnimNotifyPanel.cpp, строка 2055 · function

```
void SAnimNotifyTrack::OnManageNotifies()
```

Передаёт управление OnInvokeTab.ExecuteIfBound с аргументами FPersonaTabs::SkeletonAnimNotifiesID. Сам вызов записан как отдельная инструкция.

AST · строки 2055–2058

```
2057 Вызывает OnInvokeTab.ExecuteIfBound(FPersonaTabs::SkeletonAnimNotifiesID)
```

<a id="sym-1071692"></a>

## SAnimNotifyTrack::OnOpenNotifySource

Source/Editor/Persona/Private/SAnimNotifyPanel.cpp, строка 2060 · function

```
void SAnimNotifyTrack::OnOpenNotifySource(UBlueprint * InSourceBlueprint) const
```

AST · строки 2060–2063

```
2062 Вызывает GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->OpenEditorForAsset(InSourceBlueprint)
```

<a id="sym-1071693"></a>

## SAnimNotifyTrack::OnFindReferences

Source/Editor/Persona/Private/SAnimNotifyPanel.cpp, строка 2065 · function

```
void SAnimNotifyTrack::OnFindReferences(FName InName,bool bInIsSyncMarker)
```

AST · строки 2065–2076

```
2067 Объявляет — IAssetEditorInstance* AssetEditor = GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->FindEditorForAsset(Sequence, true);
2068 Вызывает check(AssetEditor->GetEditorName() == TEXT("AnimationEditor"))
2069 Если (TSharedPtr<SDockTab> Tab = AssetEditor->GetAssociatedTabManager()->TryInvokeTab(FPersonaTabs::FindReplaceID))
2071   Объявляет — TSharedRef<IAnimAssetFindReplace> FindReplaceWidget = StaticCastSharedRef<IAnimAssetFindReplace>(Tab->GetContent());
2072   Вызывает FindReplaceWidget->SetCurrentProcessor(bInIsSyncMarker ? UAnimAssetFindReplaceSyncMarkers::StaticClass() : UAnimAssetFindReplaceNotifies::StaticClass())
2073   Объявляет — UAnimAssetFindReplaceProcessor_StringBase* Processor = Cast<UAnimAssetFindReplaceProcessor_StringBase>(FindReplaceWidget->GetCurrentProcessor());
2074   Вызывает Processor->SetFindString(InName.ToString())
```

<a id="sym-1071694"></a>

## SAnimNotifyTrack::IsSingleNodeSelected

Source/Editor/Persona/Private/SAnimNotifyPanel.cpp, строка 2078 · function

```
bool SAnimNotifyTrack::IsSingleNodeSelected()
```

AST · строки 2078–2081

```
2080 Возвращает SelectedNodeIndices.Num() == 1
```

<a id="sym-1071695"></a>

## SAnimNotifyTrack::IsSingleNodeInClipboard

Source/Editor/Persona/Private/SAnimNotifyPanel.cpp, строка 2083 · function

```
bool SAnimNotifyTrack::IsSingleNodeInClipboard()
```

AST · строки 2083–2099

```
2085 Объявляет — FString PropString;
2086 Объявляет — const TCHAR* Buffer;
2087 Объявляет — float OriginalTime;
2088 Объявляет — float OriginalLength;
2089 Объявляет — int32 TrackSpan;
2090 Объявляет — uint32 Count = 0;
2091 Если (ReadNotifyPasteHeader(PropString, Buffer, OriginalTime, OriginalLength, TrackSpan))
2094   Объявляет — FString TempLine;
2095   Вызывает FParse::Line(&Buffer, TempLine)
2096   Возвращает *Buffer == 0
2098 Возвращает false
```

<a id="sym-1071696"></a>

## SAnimNotifyTrack::OnNewNotifyClicked

Source/Editor/Persona/Private/SAnimNotifyPanel.cpp, строка 2101 · function

```
void SAnimNotifyTrack::OnNewNotifyClicked()
```

AST · строки 2101–2117

```
2104 Объявляет — TSharedRef<STextEntryPopup> TextEntry = SNew(STextEntryPopup) .Label( LOCTEXT("NewNotifyLabel", "Notify Name") ) .OnTextCommitted( this, &SAnimNotifyTrack::AddNewNotify );
2110 Вызывает FSlateApplication::Get().PushMenu( AsShared(), // Menu being summoned from a menu that is closing: Parent widget should be k2 not the menu thats open or it will be closed when the menu is dismissed FWidgetPath(), TextEntry, FSlateApplication::Get().GetCursorPos(), FPopupTransitionEffect( FPopupTransitionEffect::TypeInPopup ) )
```

<a id="sym-1071697"></a>

## SAnimNotifyTrack::OnNewSyncMarkerClicked

Source/Editor/Persona/Private/SAnimNotifyPanel.cpp, строка 2119 · function

```
void SAnimNotifyTrack::OnNewSyncMarkerClicked()
```

AST · строки 2119–2135

```
2122 Объявляет — TSharedRef<STextEntryPopup> TextEntry = SNew(STextEntryPopup) .Label(LOCTEXT("NewSyncMarkerLabel", "Sync Marker Name")) .OnTextCommitted(this, &SAnimNotifyTrack::AddNewSyncMarker);
2128 Вызывает FSlateApplication::Get().PushMenu( AsShared(), // Menu being summoned from a menu that is closing: Parent widget should be k2 not the menu thats open or it will be closed when the menu is dismissed FWidgetPath(), TextEntry, FSlateApplication::Get().GetCursorPos(), FPopupTransitionEffect(FPopupTransitionEffect::TypeInPopup) )
```

<a id="sym-1071698"></a>

## SAnimNotifyTrack::AddNewNotify

Source/Editor/Persona/Private/SAnimNotifyPanel.cpp, строка 2137 · function

```
void SAnimNotifyTrack::AddNewNotify(const FText & NewNotifyName,ETextCommit::Type CommitInfo)
```

AST · строки 2137–2152

```
2139 Если (CommitInfo == ETextCommit::OnEnter)
2141   Объявляет — const FScopedTransaction Transaction( LOCTEXT("AddNewNotifyEvent", "Add New Anim Notify") );
2142   Объявляет — FName NewName = FName( *NewNotifyName.ToString() );
2144   Вызывает CreateNewNotifyAtCursor(NewNotifyName.ToString(), (UClass*)nullptr)
2146   Объявляет — FBlueprintActionDatabase& ActionDatabase = FBlueprintActionDatabase::Get();
2147   Вызывает ActionDatabase.ClearAssetActions(UAnimBlueprint::StaticClass())
2148   Вызывает ActionDatabase.RefreshClassActions(UAnimBlueprint::StaticClass())
2151 Вызывает FSlateApplication::Get().DismissAllMenus()
```

<a id="sym-1071699"></a>

## SAnimNotifyTrack::AddNewSyncMarker

Source/Editor/Persona/Private/SAnimNotifyPanel.cpp, строка 2154 · function

```
void SAnimNotifyTrack::AddNewSyncMarker(const FText & NewNotifyName,ETextCommit::Type CommitInfo)
```

AST · строки 2154–2164

```
2156 Если (CommitInfo == ETextCommit::OnEnter)
2158   Объявляет — const FScopedTransaction Transaction(LOCTEXT("AddNewSyncMarker", "Add New Sync Marker"));
2160   Вызывает CreateNewSyncMarkerAtCursor(NewNotifyName.ToString())
2163 Вызывает FSlateApplication::Get().DismissAllMenus()
```

<a id="sym-1071700"></a>

## SAnimNotifyTrack::Update

Source/Editor/Persona/Private/SAnimNotifyPanel.cpp, строка 2166 · function

```
void SAnimNotifyTrack::Update()
```

AST · строки 2166–2318

```
2168 Вызывает NotifyPairs.Empty()
2169 Вызывает NotifyNodes.Empty()
2171 Вызывает TrackArea->SetContent( SAssignNew( NodeSlots, SOverlay ) )
2175 Если ( AnimNotifies.Num() > 0 )
2177   Объявляет — TArray<TSharedPtr<FTimingRelevantElementBase>> TimingElements;
2178   Вызывает SAnimTimingPanel::GetTimingRelevantElements(Sequence, TimingElements)
2179   Цикл — for (int32 NotifyIndex = 0; NotifyIndex < AnimNotifies.Num(); ++NotifyIndex)
2181     Объявляет — TSharedPtr<FTimingRelevantElementBase> Element;
2182     Объявляет — FAnimNotifyEvent* Event = AnimNotifies[NotifyIndex];
2184     Цикл — for(int32 Idx = 0 ; Idx < TimingElements.Num() ; ++Idx)
2186       Записывает в Element значение TimingElements[Idx]
2188       Если (Element->GetType() == ENotifyTimingElementType::NotifyStateBegin || Element->GetType() == ENotifyTimingElementType::BranchPointNotify || Element->GetType() == ENotifyTimingElementType::QueuedNotify)
2193         Объявляет — FTimingRelevantElement_Notify* NotifyElement = static_cast<FTimingRelevantElement_Notify*>(Element.Get());
2194         Если (Event == &Sequence->Notifies[NotifyElement->NotifyIndex])
2196           Выходит из ближайшего цикла или switch — break;
2201     Объявляет — TSharedPtr<SAnimNotifyNode> AnimNotifyNode = nullptr;
2202     Объявляет — TSharedPtr<SAnimNotifyPair> NotifyPair = nullptr;
2203     Объявляет — TSharedPtr<SAnimTimingNode> TimingNode = nullptr;
2204     Объявляет — TSharedPtr<SAnimTimingNode> EndTimingNode = nullptr;
2207     Объявляет — TAttribute<EVisibility> TimingNodeVisibility = TAttribute<EVisibility>::Create(TAttribute<EVisibility>::FGetter::CreateLambda( [this]() { if(OnGetTimingNodeVisibility.IsBound()) { return OnGetTimingNodeVisibility.Execute(ENotifyTimingElementType::QueuedNotify); } return EVisibility(EVisibility::Hidden); }));
2217     Вызывает SAssignNew(TimingNode, SAnimTimingNode) .InElement(Element) .bUseTooltip(true) .Visibility(TimingNodeVisibility)
2222     Если (Event->NotifyStateClass)
2224       Объявляет — TSharedPtr<FTimingRelevantElementBase>* FoundStateEndElement = TimingElements.FindByPredicate([Event](TSharedPtr<FTimingRelevantElementBase>& ElementToTest) { if(ElementToTest.IsValid() && ElementToTest->GetType() == ENotifyTimingElementType::NotifyStateEnd) { FTimingRelevantElement_NotifyStateEnd* StateElement = static_cast<FTimingRelevantElement_NotifyStateEnd*>(ElementToTest.Get()); return &(StateElement->Sequence->Notifies[StateElement->NotifyIndex]) == Event; } return false; });
2234       Если (FoundStateEndElement)
2237         Вызывает SAssignNew(EndTimingNode, SAnimTimingNode) .InElement(*FoundStateEndElement) .bUseTooltip(true) .Visibility(TimingNodeVisibility)
2245     Перебор — for (const FAnimNotifyNodeFactoryFunction& Factory : FAnimNotifyNodeFactory::GetRegisteredFactories())
2247       Записывает в AnimNotifyNode значение Factory(Event)
2248       Если (AnimNotifyNode.IsValid())
2250         Выходит из ближайшего цикла или switch — break;
2255     Если (!AnimNotifyNode.IsValid())
2257       Вызывает SAssignNew(AnimNotifyNode, SAnimNotifyNode)
2260     Вызывает AnimNotifyNode->SetSequence(Sequence)
2261     Вызывает AnimNotifyNode->SetAnimNotify(Event)
2262     Вызывает AnimNotifyNode->SetOnNotifyNodeDragStarted(FOnNotifyNodeDragStarted::CreateSP(this, &SAnimNotifyTrack::OnNotifyNodeDragStarted, NotifyIndex))
2263     Вызывает AnimNotifyNode->SetOnNotifyStateHandleBeingDragged(OnNotifyStateHandleBeingDragged)
2264     Вызывает AnimNotifyNode->SetOnUpdatePanel(OnUpdatePanel)
2265     Вызывает AnimNotifyNode->SetPanTrackRequest(OnRequestTrackPan)
2266     Вызывает AnimNotifyNode->SetViewInputMin(ViewInputMin)
2267     Вызывает AnimNotifyNode->SetViewInputMax(ViewInputMax)
2268     Вызывает AnimNotifyNode->SetOnSnapPosition(OnSnapPosition)
2269     Вызывает AnimNotifyNode->SetOnTrackSelectionChanged(OnSelectionChanged)
2270     Вызывает AnimNotifyNode->SetStateEndTimingNode(EndTimingNode)
2273     Вызывает SAssignNew(NotifyPair, SAnimNotifyPair) .LeftContent() [ TimingNode.ToSharedRef() ] .Node(AnimNotifyNode)
2280     Операция — NodeSlots->AddSlot() .Padding(TAttribute<FMargin>::Create(TAttribute<FMargin>::FGetter::CreateSP(this, &SAnimNotifyTrack::GetNotifyTrackPadding, NotifyIndex))) [ NotifyPair->AsShared() ]
2286     Вызывает NotifyNodes.Add(AnimNotifyNode)
2287     Вызывает NotifyPairs.Add(NotifyPair)
2291 Перебор — for (FAnimSyncMarker* SyncMarker : AnimSyncMarkers)
2293   Объявляет — TSharedPtr<SAnimNotifyNode> AnimSyncMarkerNode = nullptr;
2294   Объявляет — TSharedPtr<SAnimTimingNode> EndTimingNode = nullptr;
2296   Объявляет — const int32 NodeIndex = NotifyNodes.Num();
2297   Вызывает SAssignNew(AnimSyncMarkerNode, SAnimNotifyNode)
2299   Вызывает AnimSyncMarkerNode->SetSequence(Sequence)
2300   Вызывает AnimSyncMarkerNode->SetAnimSyncMarker(SyncMarker)
2301   Вызывает AnimSyncMarkerNode->SetOnNotifyNodeDragStarted(FOnNotifyNodeDragStarted::CreateSP(this, &SAnimNotifyTrack::OnNotifyNodeDragStarted, NodeIndex))
2302   Вызывает AnimSyncMarkerNode->SetOnUpdatePanel(OnUpdatePanel)
2303   Вызывает AnimSyncMarkerNode->SetPanTrackRequest(OnRequestTrackPan)
2304   Вызывает AnimSyncMarkerNode->SetViewInputMin(ViewInputMin)
2305   Вызывает AnimSyncMarkerNode->SetViewInputMax(ViewInputMax)
2306   Вызывает AnimSyncMarkerNode->SetOnSnapPosition(OnSnapPosition)
2307   Вызывает AnimSyncMarkerNode->SetOnTrackSelectionChanged(OnSelectionChanged)
2308   Вызывает AnimSyncMarkerNode->SetStateEndTimingNode(EndTimingNode)
2310   Операция — NodeSlots->AddSlot() .Padding(TAttribute<FMargin>::Create(TAttribute<FMargin>::FGetter::CreateSP(this, &SAnimNotifyTrack::GetSyncMarkerTrackPadding, NodeIndex))) [ AnimSyncMarkerNode->AsShared() ]
2316   Вызывает NotifyNodes.Add(AnimSyncMarkerNode)
```

<a id="sym-1071701"></a>

## SAnimNotifyTrack::Update::__anon04e6a2fe0a02

Source/Editor/Persona/Private/SAnimNotifyPanel.cpp, строка 2209 · function

```
SAnimNotifyTrack::Update::__anon04e6a2fe0a02()
```

Лямбда AST · строки 2209–2215

```
2208 Захват лямбды — [this]
2210 Если (OnGetTimingNodeVisibility.IsBound())
2212   Возвращает OnGetTimingNodeVisibility.Execute(ENotifyTimingElementType::QueuedNotify)
2214 Возвращает EVisibility(EVisibility::Hidden)
```

<a id="sym-1071702"></a>

## SAnimNotifyTrack::Update::__anon04e6a2fe0b02

Source/Editor/Persona/Private/SAnimNotifyPanel.cpp, строка 2225 · function

```
SAnimNotifyTrack::Update::__anon04e6a2fe0b02(TSharedPtr<FTimingRelevantElementBase>& ElementToTest)
```

Лямбда AST · строки 2225–2232

```
2224 Захват лямбды — [Event]
2226 Если (ElementToTest.IsValid() && ElementToTest->GetType() == ENotifyTimingElementType::NotifyStateEnd)
2228   Объявляет — FTimingRelevantElement_NotifyStateEnd* StateElement = static_cast<FTimingRelevantElement_NotifyStateEnd*>(ElementToTest.Get());
2229   Возвращает &(StateElement->Sequence->Notifies[StateElement->NotifyIndex]) == Event
2231 Возвращает false
```

<a id="sym-1071703"></a>

## SAnimNotifyTrack::GetHitNotifyNode

Source/Editor/Persona/Private/SAnimNotifyPanel.cpp, строка 2320 · function

```
int32 SAnimNotifyTrack::GetHitNotifyNode(const FGeometry & MyGeometry,const FVector2D & CursorPosition)
```

AST · строки 2320–2331

```
2322 Цикл — for (int32 I = NotifyNodes.Num() - 1; I >= 0; --I) //Run through from 'top most' Notify to bottom
2324   Если (NotifyNodes[I].Get()->HitTest(MyGeometry, CursorPosition))
2326     Возвращает I
2330 Возвращает INDEX_NONE
```

<a id="sym-1071704"></a>

## SAnimNotifyTrack::OnNotifyNodeDragStarted

Source/Editor/Persona/Private/SAnimNotifyPanel.cpp, строка 2333 · function

```
FReply SAnimNotifyTrack::OnNotifyNodeDragStarted(TSharedRef<SAnimNotifyNode> NotifyNode,const FPointerEvent & MouseEvent,const FVector2D & ScreenNodePosition,const bool bDragOnMarker,int32 NotifyIndex)
```

AST · строки 2333–2369

```
2336 Если (!NotifyNode->bSelected)
2338   Вызывает SelectTrackObjectNode(NotifyIndex, MouseEvent.IsShiftDown(), false)
2342 Вызывает SelectedNodeIndices.Sort([this](const int32& A, const int32& B) { const double TimeA = NotifyNodes[A]->NodeObjectInterface->GetTime(); const double TimeB = NotifyNodes[B]->NodeObjectInterface->GetTime(); return TimeA < TimeB; })
2350 Если (!bDragOnMarker)
2352   Объявляет — TArray<TSharedPtr<SAnimNotifyNode>> NodesToDrag;
2353   Объявляет — const TSharedRef<SOverlay> DragBox = SNew(SOverlay);
2354   Цикл — for (auto Iter = SelectedNodeIndices.CreateIterator(); Iter; ++Iter)
2356     Объявляет — const TSharedPtr<SAnimNotifyNode> Node = NotifyNodes[*Iter];
2357     Вызывает NodesToDrag.Add(Node)
2360   Объявляет — FVector2D DecoratorPosition = NodesToDrag[0]->GetWidgetPosition();
2361   Записывает в DecoratorPosition значение CachedGeometry.LocalToAbsolute(DecoratorPosition)
2362   Возвращает OnNodeDragStarted.Execute(NodesToDrag, DragBox, MouseEvent.GetScreenSpacePosition(), DecoratorPosition, bDragOnMarker)
2364 Иначе
2367   Возвращает FReply::Handled().CaptureMouse(NotifyNode).UseHighPrecisionMouseMovement(NotifyNode)
```

<a id="sym-1071705"></a>

## SAnimNotifyTrack::OnNotifyNodeDragStarted::__anon04e6a2fe0c02

Source/Editor/Persona/Private/SAnimNotifyPanel.cpp, строка 2343 · function

```
SAnimNotifyTrack::OnNotifyNodeDragStarted::__anon04e6a2fe0c02(const int32& A, const int32& B)
```

Лямбда AST · строки 2343–2347

```
2342 Захват лямбды — [this]
2344 Объявляет — const double TimeA = NotifyNodes[A]->NodeObjectInterface->GetTime();
2345 Объявляет — const double TimeB = NotifyNodes[B]->NodeObjectInterface->GetTime();
2346 Возвращает TimeA < TimeB
```

<a id="sym-1071706"></a>

## SAnimNotifyTrack::OnMouseButtonDown

Source/Editor/Persona/Private/SAnimNotifyPanel.cpp, строка 2371 · function

```
FReply SAnimNotifyTrack::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 2371–2395

```
2373 Объявляет — FVector2D CursorPos = MouseEvent.GetScreenSpacePosition();
2374 Записывает в CursorPos значение MyGeometry.AbsoluteToLocal(CursorPos)
2375 Объявляет — int32 HitIndex = GetHitNotifyNode(MyGeometry, CursorPos);
2377 Если (HitIndex != INDEX_NONE)
2379   Если (MouseEvent.GetEffectingButton() == EKeys::LeftMouseButton)
2383     Вызывает NotifyNodes[HitIndex]->SetLastMouseDownPosition(CursorPos)
2385     Возвращает FReply::Handled().DetectDrag(NotifyNodes[HitIndex].ToSharedRef(), EKeys::LeftMouseButton)
2387   Иначе
2387     Если (MouseEvent.GetEffectingButton() == EKeys::RightMouseButton)
2390       Возвращает FReply::Handled()
2394 Возвращает FReply::Unhandled()
```

<a id="sym-1071707"></a>

## SAnimNotifyTrack::CalculateTime

Source/Editor/Persona/Private/SAnimNotifyPanel.cpp, строка 2397 · function

```
float SAnimNotifyTrack::CalculateTime(const FGeometry & MyGeometry,FVector2D NodePos,bool bInputIsAbsolute)
```

AST · строки 2397–2405

```
2399 Если (bInputIsAbsolute)
2401   Записывает в NodePos значение MyGeometry.AbsoluteToLocal(NodePos)
2403 Объявляет — FTrackScaleInfo ScaleInfo(ViewInputMin.Get(), ViewInputMax.Get(), 0, 0, MyGeometry.Size);
2404 Возвращает FMath::Clamp<float>(ScaleInfo.LocalXToInput(static_cast<float>(NodePos.X)), 0.f, Sequence->GetPlayLength())
```

<a id="sym-1071708"></a>

## SAnimNotifyTrack::OnDrop

Source/Editor/Persona/Private/SAnimNotifyPanel.cpp, строка 2407 · function

```
FReply SAnimNotifyTrack::OnDrop(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

Возвращает результат FReply::Unhandled без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2407–2410

```
2409 Возвращает FReply::Unhandled()
```

<a id="sym-1071709"></a>

## SAnimNotifyTrack::HandleNodeDrop

Source/Editor/Persona/Private/SAnimNotifyPanel.cpp, строка 2412 · function

```
void SAnimNotifyTrack::HandleNodeDrop(TSharedPtr<SAnimNotifyNode> Node,float Offset)
```

AST · строки 2412–2426

```
2414 Вызывает ensure(Node.IsValid())
2416 Если (Node->NodeObjectInterface->GetType() == ENotifyNodeObjectTypes::SYNC_MARKER)
2418   Вызывает UBlendSpace::UpdateBlendSpacesUsingAnimSequence(Sequence)
2422 Объявляет — const float LocalX = static_cast<float>(GetCachedGeometry().AbsoluteToLocal(Node->GetScreenPosition()).X + Offset);
2423 Объявляет — const float SnapTime = Node->GetLastSnappedTime();
2424 Объявляет — const float Time = SnapTime != -1.0f ? SnapTime : GetCachedScaleInfo().LocalXToInput(LocalX);
2425 Вызывает Node->NodeObjectInterface->HandleDrop(Sequence, Time, TrackIndex)
```

<a id="sym-1071710"></a>

## SAnimNotifyTrack::DisconnectSelectedNodesForDrag

Source/Editor/Persona/Private/SAnimNotifyPanel.cpp, строка 2428 · function

```
void SAnimNotifyTrack::DisconnectSelectedNodesForDrag(TArray<TSharedPtr<SAnimNotifyNode>> & DragNodes)
```

AST · строки 2428–2450

```
2430 Если (SelectedNodeIndices.Num() == 0)
2432   Завершает вызов без значения
2435 Цикл — for(auto Iter = SelectedNodeIndices.CreateIterator(); Iter; ++Iter)
2437   Объявляет — const TSharedPtr<SAnimNotifyNode> Node = NotifyNodes[*Iter];
2438   Если (Node->NodeObjectInterface->GetNotifyEvent())
2440     Объявляет — const TSharedPtr<SAnimNotifyPair> Pair = NotifyPairs[*Iter];
2441     Вызывает NodeSlots->RemoveSlot(Pair->AsShared())
2443   Иначе
2445     Вызывает NodeSlots->RemoveSlot(Node->AsShared())
2448   Вызывает DragNodes.Add(Node)
```

<a id="sym-1071711"></a>

## SAnimNotifyTrack::AppendSelectionToSet

Source/Editor/Persona/Private/SAnimNotifyPanel.cpp, строка 2452 · function

```
void SAnimNotifyTrack::AppendSelectionToSet(FGraphPanelSelectionSet & SelectionSet)
```

AST · строки 2452–2469

```
2455 Перебор — for(int32 Index : SelectedNodeIndices)
2457   Если (FAnimNotifyEvent* Event = NotifyNodes[Index]->NodeObjectInterface->GetNotifyEvent())
2459     Если (Event->Notify)
2461       Вызывает SelectionSet.Add(Event->Notify)
2463     Иначе
2463       Если (Event->NotifyStateClass)
2465         Вызывает SelectionSet.Add(Event->NotifyStateClass)
```

<a id="sym-1071712"></a>

## SAnimNotifyTrack::AppendSelectionToArray

Source/Editor/Persona/Private/SAnimNotifyPanel.cpp, строка 2471 · function

```
void SAnimNotifyTrack::AppendSelectionToArray(TArray<INotifyNodeObjectInterface * > & Selection) const
```

AST · строки 2471–2477

```
2473 Перебор — for(int32 Idx : SelectedNodeIndices)
2475   Вызывает Selection.Add(NotifyNodes[Idx]->NodeObjectInterface)
```

<a id="sym-1071713"></a>

## SAnimNotifyTrack::PasteSingleNotify

Source/Editor/Persona/Private/SAnimNotifyPanel.cpp, строка 2479 · function

```
void SAnimNotifyTrack::PasteSingleNotify(FString & NotifyString,float PasteTime)
```

AST · строки 2479–2559

```
2481 Объявляет — int32 NewIdx = Sequence->Notifies.Add(FAnimNotifyEvent());
2482 Объявляет — FArrayProperty* ArrayProperty = NULL;
2483 Объявляет — uint8* PropertyData = Sequence->FindNotifyPropertyData(NewIdx, ArrayProperty);
2485 Если (PropertyData && ArrayProperty)
2487   Вызывает ArrayProperty->Inner->ImportText_Direct(*NotifyString, PropertyData, NULL, PPF_Copy)
2489   Объявляет — FAnimNotifyEvent& NewNotify = Sequence->Notifies[NewIdx];
2492   Объявляет — int32 NewSlotIndex = 0;
2493   Объявляет — float NewNotifyTime = PasteTime != 1.0f ? PasteTime : NewNotify.GetTime();
2494   Записывает в NewNotifyTime значение FMath::Clamp(NewNotifyTime, 0.0f, Sequence->GetPlayLength())
2496   Если (UAnimMontage* Montage = Cast<UAnimMontage>(Sequence))
2499     Объявляет — int32 OldSlotIndex = NewNotify.GetSlotIndex();
2500     Если (Montage->SlotAnimTracks.IsValidIndex(OldSlotIndex))
2503       Записывает в NewSlotIndex значение OldSlotIndex
2506   Вызывает NewNotify.Link(Sequence, PasteTime, NewSlotIndex)
2508   Записывает в NewNotify.TriggerTimeOffset значение GetTriggerTimeOffsetForType(Sequence->CalculateOffsetForNotify(NewNotify.GetTime()))
2509   Записывает в NewNotify.TrackIndex значение TrackIndex
2511   Объявляет — bool bValidNotify = true;
2512   Если (NewNotify.Notify)
2514     Объявляет — UAnimNotify* NewNotifyObject = Cast<UAnimNotify>(StaticDuplicateObject(NewNotify.Notify, Sequence));
2515     Вызывает check(NewNotifyObject)
2516     Записывает в bValidNotify значение NewNotifyObject->CanBePlaced(Sequence)
2517     Записывает в NewNotify.Notify значение NewNotifyObject
2519   Иначе
2519     Если (NewNotify.NotifyStateClass)
2521       Объявляет — UAnimNotifyState* NewNotifyStateObject = Cast<UAnimNotifyState>(StaticDuplicateObject(NewNotify.NotifyStateClass, Sequence));
2522       Вызывает check(NewNotifyStateObject)
2523       Записывает в NewNotify.NotifyStateClass значение NewNotifyStateObject
2524       Записывает в bValidNotify значение NewNotifyStateObject->CanBePlaced(Sequence)
2526       Если (UAnimMontage* Montage = Cast<UAnimMontage>(Sequence))
2528         Вызывает NewNotify.SetDuration(FMath::Clamp(NewNotify.Duration, 1 / 30.0f, Montage->CalculateSequenceLength() - NewNotify.GetTime()))
2531       Иначе
2533         Вызывает NewNotify.SetDuration(FMath::Clamp(NewNotify.Duration, 1 / 30.0f, Sequence->GetPlayLength() - NewNotify.GetTime()))
2535       Записывает в NewNotify.EndTriggerTimeOffset значение GetTriggerTimeOffsetForType(Sequence->CalculateOffsetForNotify(NewNotify.GetTime() + NewNotify.GetDuration()))
2536       Вызывает NewNotify.EndLink.Link(Sequence, NewNotify.EndLink.GetTime())
2539   Записывает в NewNotify.Guid значение FGuid::NewGuid()
2541   Если (!bValidNotify)
2544     Вызывает Sequence->Notifies.RemoveAt(NewIdx)
2546     Вызывает FMessageDialog::Open(EAppMsgType::Ok, LOCTEXT("FailedToPaste", "The notify is not allowed to be in this asset."))
2549 Иначе
2552   Вызывает Sequence->Notifies.RemoveAt(NewIdx)
2555 Вызывает OnDeselectAllNotifies.ExecuteIfBound()
2556 Вызывает Sequence->PostEditChange()
2557 Вызывает Sequence->MarkPackageDirty()
2558 Вызывает OnUpdatePanel.ExecuteIfBound()
```

<a id="sym-1071714"></a>

## SAnimNotifyTrack::PasteSingleSyncMarker

Source/Editor/Persona/Private/SAnimNotifyPanel.cpp, строка 2561 · function

```
void SAnimNotifyTrack::PasteSingleSyncMarker(FString & MarkerString,float PasteTime)
```

AST · строки 2561–2599

```
2563 Если (UAnimSequence* AnimSeq = Cast<UAnimSequence>(Sequence))
2565   Объявляет — int32 NewIdx = AnimSeq->AuthoredSyncMarkers.Add(FAnimSyncMarker());
2566   Объявляет — FArrayProperty* ArrayProperty = NULL;
2567   Объявляет — uint8* PropertyData = AnimSeq->FindSyncMarkerPropertyData(NewIdx, ArrayProperty);
2569   Если (PropertyData && ArrayProperty)
2571     Вызывает ArrayProperty->Inner->ImportText_Direct(*MarkerString, PropertyData, NULL, PPF_Copy)
2573     Объявляет — FAnimSyncMarker& SyncMarker = AnimSeq->AuthoredSyncMarkers[NewIdx];
2575     Если (PasteTime != -1.0f)
2577       Записывает в SyncMarker.Time значение PasteTime
2581     Записывает в SyncMarker.Time значение FMath::Clamp(SyncMarker.Time, 0.0f, Sequence->GetPlayLength())
2582     Записывает в SyncMarker.TrackIndex значение TrackIndex
2584     Записывает в SyncMarker.Guid значение FGuid::NewGuid()
2586   Иначе
2589     Вызывает AnimSeq->AuthoredSyncMarkers.RemoveAt(NewIdx)
2592   Вызывает UBlendSpace::UpdateBlendSpacesUsingAnimSequence(Sequence)
2594   Вызывает OnDeselectAllNotifies.ExecuteIfBound()
2595   Вызывает Sequence->PostEditChange()
2596   Вызывает Sequence->MarkPackageDirty()
2597   Вызывает OnUpdatePanel.ExecuteIfBound()
```

<a id="sym-1071715"></a>

## SAnimNotifyTrack::AppendSelectedNodeWidgetsToArray

Source/Editor/Persona/Private/SAnimNotifyPanel.cpp, строка 2601 · function

```
void SAnimNotifyTrack::AppendSelectedNodeWidgetsToArray(TArray<TSharedPtr<SAnimNotifyNode>> & NodeArray) const
```

AST · строки 2601–2610

```
2603 Перебор — for(TSharedPtr<SAnimNotifyNode> Node : NotifyNodes)
2605   Если (Node->bSelected)
2607     Вызывает NodeArray.Add(Node)
```

<a id="sym-1071716"></a>

## SAnimNotifyTrack::RefreshMarqueeSelectedNodes

Source/Editor/Persona/Private/SAnimNotifyPanel.cpp, строка 2612 · function

```
void SAnimNotifyTrack::RefreshMarqueeSelectedNodes(const FSlateRect & Rect,FNotifyMarqueeOperation & Marquee)
```

AST · строки 2612–2653

```
2614 Если (Marquee.Operation != FNotifyMarqueeOperation::Replace)
2617   Цикл — for(int32 Idx = 0 ; Idx < NotifyNodes.Num() ; ++Idx)
2619     Объявляет — TSharedPtr<SAnimNotifyNode> Notify = NotifyNodes[Idx];
2620     Объявляет — bool bWasSelected = Marquee.OriginalSelection.Contains(Notify);
2621     Если (bWasSelected)
2623       Вызывает SelectTrackObjectNode(Idx, true, false)
2625     Иначе
2625       Если (SelectedNodeIndices.Contains(Idx))
2627         Вызывает DeselectTrackObjectNode(Idx, false)
2632 Цикл — for(int32 Index = 0 ; Index < NotifyNodes.Num() ; ++Index)
2634   Объявляет — TSharedPtr<SAnimNotifyNode> Node = NotifyNodes[Index];
2635   Объявляет — FSlateRect NodeRect = FSlateRect(Node->GetWidgetPosition(), Node->GetWidgetPosition() + Node->GetSize());
2637   Если (FSlateRect::DoRectanglesIntersect(Rect, NodeRect))
2640     Если (Marquee.Operation == FNotifyMarqueeOperation::Remove)
2642       Если (SelectedNodeIndices.Contains(Index))
2644         Вызывает DeselectTrackObjectNode(Index, false)
2647     Иначе
2649       Вызывает SelectTrackObjectNode(Index, true, false)
```

<a id="sym-1071717"></a>

## SAnimNotifyTrack::MakeBlueprintNotifyName

Source/Editor/Persona/Private/SAnimNotifyPanel.cpp, строка 2655 · function

```
FString SAnimNotifyTrack::MakeBlueprintNotifyName(const FString & InNotifyClassName)
```

AST · строки 2655–2662

```
2657 Объявляет — FString DefaultNotifyName = InNotifyClassName;
2658 Записывает в DefaultNotifyName значение DefaultNotifyName.Replace(TEXT("AnimNotify_"), TEXT(""), ESearchCase::CaseSensitive)
2659 Записывает в DefaultNotifyName значение DefaultNotifyName.Replace(TEXT("AnimNotifyState_"), TEXT(""), ESearchCase::CaseSensitive)
2661 Возвращает DefaultNotifyName
```

<a id="sym-1071718"></a>

## SAnimNotifyTrack::ClearNodeTooltips

Source/Editor/Persona/Private/SAnimNotifyPanel.cpp, строка 2664 · function

```
void SAnimNotifyTrack::ClearNodeTooltips()
```

AST · строки 2664–2672

```
2666 Объявляет — FText EmptyTooltip;
2668 Перебор — for (TSharedPtr<SAnimNotifyNode> Node : NotifyNodes)
2670   Вызывает Node->SetToolTipText(EmptyTooltip)
```

<a id="sym-1071719"></a>

## SAnimNotifyTrack::GetTimingNodeVisibility

Source/Editor/Persona/Private/SAnimNotifyPanel.cpp, строка 2674 · function

```
const EVisibility SAnimNotifyTrack::GetTimingNodeVisibility(TSharedPtr<SAnimNotifyNode> NotifyNode)
```

AST · строки 2674–2686

```
2676 Если (OnGetTimingNodeVisibility.IsBound())
2678   Если (FAnimNotifyEvent* Event = NotifyNode->NodeObjectInterface->GetNotifyEvent())
2680     Возвращает Event->IsBranchingPoint() ? OnGetTimingNodeVisibility.Execute(ENotifyTimingElementType::BranchPointNotify) : OnGetTimingNodeVisibility.Execute(ENotifyTimingElementType::QueuedNotify)
2685 Возвращает EVisibility::Hidden
```

<a id="sym-1071720"></a>

## SAnimNotifyTrack::UpdateCachedGeometry

Source/Editor/Persona/Private/SAnimNotifyPanel.cpp, строка 2688 · function

```
void SAnimNotifyTrack::UpdateCachedGeometry(const FGeometry & InGeometry)
```

AST · строки 2688–2696

```
2690 Записывает в CachedGeometry значение InGeometry
2692 Перебор — for(TSharedPtr<SAnimNotifyNode> Node : NotifyNodes)
2694   Записывает в Node->CachedTrackGeometry значение InGeometry
```

<a id="sym-1071721"></a>

## SNotifyEdTrack::Construct

Source/Editor/Persona/Private/SAnimNotifyPanel.cpp, строка 2701 · function

```
void SNotifyEdTrack::Construct(const FArguments & InArgs)
```

AST · строки 2701–2756

```
2703 Записывает в Sequence значение InArgs._Sequence
2704 Записывает в TrackIndex значение InArgs._TrackIndex
2705 Объявляет — FAnimNotifyTrack& Track = Sequence->AnimNotifyTracks[InArgs._TrackIndex];
2708 Записывает в Track.TrackColor значение ((TrackIndex & 1) != 0) ? FLinearColor(0.9f, 0.9f, 0.9f, 0.9f) : FLinearColor(0.5f, 0.5f, 0.5f)
2710 Объявляет — TSharedRef<SAnimNotifyPanel> PanelRef = InArgs._AnimNotifyPanel.ToSharedRef();
2711 Записывает в AnimPanelPtr значение InArgs._AnimNotifyPanel
2714 Операция — this->ChildSlot [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .FillWidth(1) [ // Notification editor panel SAssignNew(NotifyTrack, SAnimNotifyTrack) .Sequence(Sequence) .TrackIndex(TrackIndex) .AnimNotifies(Track.Notifies) .AnimSyncMarkers(Track.SyncMarkers) .ViewInputMin(InArgs._ViewInputMin) .ViewInputMax(InArgs._ViewInputMax) .OnSelectionChanged(InArgs._OnSelectionChanged) .OnUpdatePanel(InArgs._OnUpdatePanel) .OnGetNotifyBlueprintData(InArgs._OnGetNotifyBlueprintData) .OnGetNotifyStateBlueprintData(InArgs._OnGetNotifyStateBlueprintData) .OnGetNotifyNativeClasses(InArgs._OnGetNotifyNativeClasses) .OnGetNotifyStateNativeClasses(InArgs._OnGetNotifyStateNativeClasses) .OnGetScrubValue(InArgs._OnGetScrubValue) .OnGetDraggedNodePos(InArgs._OnGetDraggedNodePos) .OnNodeDragStarted(InArgs._OnNodeDragStarted) .OnNotifyStateHandleBeingDragged(InArgs._OnNotifyStateHandleBeingDragged) .OnSnapPosition(InArgs._OnSnapPosition) .TrackColor(Track.TrackColor) .OnRequestTrackPan(FPanTrackRequest::CreateSP(PanelRef, &SAnimNotifyPanel::PanInputViewRange)) .OnRequestOffsetRefresh(InArgs._OnRequestRefreshOffsets) .OnDeleteNotify(InArgs._OnDeleteNotify) .OnGetIsAnimNotifySelectionValidForReplacement(PanelRef, &SAnimNotifyPanel::IsNotifySelectionValidForReplacement) .OnReplaceSelectedWithNotify(PanelRef, &SAnimNotifyPanel::OnReplaceSelectedWithNotify) .OnReplaceSelectedWithBlueprintNotify(PanelRef, &SAnimNotifyPanel::OnReplaceSelectedWithNotifyBlueprint) .OnReplaceSelectedWithSyncMarker(PanelRef, &SAnimNotifyPanel::OnReplaceSelectedWithSyncMarker) .OnDeselectAllNotifies(InArgs._OnDeselectAllNotifies) .OnCopyNodes(InArgs._OnCopyNodes) .OnPasteNodes(InArgs._OnPasteNodes) .OnSetInputViewRange(InArgs._OnSetInputViewRange) .OnGetTimingNodeVisibility(InArgs._OnGetTimingNodeVisibility) .OnInvokeTab(InArgs._OnInvokeTab) .CommandList(PanelRef->GetCommandList()) ] ]
```

<a id="sym-1071722"></a>

## SNotifyEdTrack::CanDeleteTrack

Source/Editor/Persona/Private/SAnimNotifyPanel.cpp, строка 2758 · function

```
bool SNotifyEdTrack::CanDeleteTrack()
```

AST · строки 2758–2761

```
2760 Возвращает AnimPanelPtr.Pin()->CanDeleteTrack(TrackIndex)
```

<a id="sym-1071723"></a>

## FAnimNotifyPanelCommands::RegisterCommands

Source/Editor/Persona/Private/SAnimNotifyPanel.cpp, строка 2766 · function

```
void FAnimNotifyPanelCommands::RegisterCommands()
```

AST · строки 2766–2772

```
2768 Вызывает UI_COMMAND(DeleteNotify, "Delete", "Deletes the selected notifies.", EUserInterfaceActionType::Button, FInputChord(EKeys::Platform_Delete))
2769 Вызывает UI_COMMAND(CopyNotifies, "Copy", "Copy animation notify events.", EUserInterfaceActionType::Button, FInputChord(EModifierKey::Control, EKeys::C))
2770 Вызывает UI_COMMAND(CutNotifies, "Cut", "Cut animation notify events.", EUserInterfaceActionType::Button, FInputChord(EModifierKey::Control, EKeys::X))
2771 Вызывает UI_COMMAND(PasteNotifies, "Paste", "Paste animation notify event here.", EUserInterfaceActionType::Button, FInputChord(EModifierKey::Control, EKeys::V))
```

<a id="sym-1071724"></a>

## SAnimNotifyPanel::Construct

Source/Editor/Persona/Private/SAnimNotifyPanel.cpp, строка 2777 · function

```
void SAnimNotifyPanel::Construct(const FArguments & InArgs,const TSharedRef<FAnimModel> & InModel)
```

AST · строки 2777–2839

```
2779 Вызывает SAnimTrackPanel::Construct( SAnimTrackPanel::FArguments() .WidgetWidth(InArgs._WidgetWidth) .ViewInputMin(InArgs._ViewInputMin) .ViewInputMax(InArgs._ViewInputMax) .InputMin(InArgs._InputMin) .InputMax(InArgs._InputMax) .OnSetInputViewRange(InArgs._OnSetInputViewRange))
2787 Записывает в WeakModel значение InModel
2788 Записывает в Sequence значение InArgs._Sequence
2789 Записывает в OnInvokeTab значение InArgs._OnInvokeTab
2790 Записывает в OnNotifiesChanged значение InArgs._OnNotifiesChanged
2791 Записывает в OnSnapPosition значение InArgs._OnSnapPosition
2792 Записывает в OnNotifyStateHandleBeingDragged значение InArgs._OnNotifyStateHandleBeingDragged
2793 Записывает в OnNotifyNodesBeingDragged значение InArgs._OnNotifyNodesBeingDragged
2794 Записывает в bIsSelecting значение false
2795 Записывает в bIsUpdating значение false
2796 Записывает в bUpdateRequested значение false
2797 Записывает в bRefreshRequested значение false
2799 Вызывает InModel->OnHandleObjectsSelected().AddSP(this, &SAnimNotifyPanel::HandleObjectsSelected)
2801 Вызывает FAnimNotifyPanelCommands::Register()
2802 Вызывает BindCommands()
2804 Вызывает Sequence->RegisterOnNotifyChanged(UAnimSequenceBase::FOnNotifyChanged::CreateSP(this, &SAnimNotifyPanel::RequestRefresh ))
2806 Вызывает InModel->GetEditableSkeleton()->RegisterOnNotifiesChanged(FSimpleDelegate::CreateSP(this, &SAnimNotifyPanel::RequestRefresh))
2807 Вызывает InModel->OnTracksChanged().Add(FSimpleDelegate::CreateSP(this, &SAnimNotifyPanel::RequestRefresh))
2809 Если (GEditor)
2811   Вызывает GEditor->RegisterForUndo(this)
2814 Записывает в CurrentPosition значение InArgs._CurrentPosition
2815 Записывает в OnSelectionChanged значение InArgs._OnSelectionChanged
2816 Записывает в WidgetWidth значение InArgs._WidgetWidth
2817 Записывает в OnGetScrubValue значение InArgs._OnGetScrubValue
2818 Записывает в OnRequestRefreshOffsets значение InArgs._OnRequestRefreshOffsets
2819 Записывает в OnGetTimingNodeVisibility значение InArgs._OnGetTimingNodeVisibility
2821 Операция — this->ChildSlot [ SAssignNew(PanelArea, SBorder) .Visibility(EVisibility::SelfHitTestInvisible) .AddMetaData<FTagMetaData>(TEXT("AnimNotify.Notify")) .BorderImage(FAppStyle::GetBrush("NoBorder")) .Padding(0.0f) .ColorAndOpacity(FLinearColor::White) ]
2832 Вызывает NotifyClassNames.Add(TEXT("Class'/Script/Engine.AnimNotify'"))
2833 Вызывает NotifyStateClassNames.Add(TEXT("Class'/Script/Engine.AnimNotifyState'"))
2835 Вызывает PopulateNotifyBlueprintClasses(NotifyClassNames)
2836 Вызывает PopulateNotifyBlueprintClasses(NotifyStateClassNames)
2838 Вызывает RequestUpdate()
```

<a id="sym-1071725"></a>

## SAnimNotifyPanel::~SAnimNotifyPanel

Source/Editor/Persona/Private/SAnimNotifyPanel.cpp, строка 2841 · function

```
SAnimNotifyPanel::~SAnimNotifyPanel()
```

AST · строки 2841–2849

```
2843 Вызывает Sequence->UnregisterOnNotifyChanged(this)
2845 Если (GEditor)
2847   Вызывает GEditor->UnregisterForUndo(this)
```

<a id="sym-1071726"></a>

## SAnimNotifyPanel::GetNewTrackName

Source/Editor/Persona/Private/SAnimNotifyPanel.cpp, строка 2851 · function

```
FName SAnimNotifyPanel::GetNewTrackName() const
```

AST · строки 2851–2870

```
2853 Объявляет — TArray<FName> TrackNames;
2854 Вызывает TrackNames.Reserve(50)
2856 Перебор — for (const FAnimNotifyTrack& Track : Sequence->AnimNotifyTracks)
2858   Вызывает TrackNames.Add(Track.TrackName)
2861 Объявляет — FName NameToTest;
2862 Объявляет — int32 TrackIndex = 1;
2864 Тело цикла — do
2866   Записывает в NameToTest значение *FString::FromInt(TrackIndex++)
2864 Условие продолжения — (TrackNames.Contains(NameToTest))
2869 Возвращает NameToTest
```

<a id="sym-1071727"></a>

## SAnimNotifyPanel::InsertTrack

Source/Editor/Persona/Private/SAnimNotifyPanel.cpp, строка 2872 · function

```
FReply SAnimNotifyPanel::InsertTrack(int32 TrackIndexToInsert)
```

AST · строки 2872–2905

```
2875 Цикл — for (int32 I=TrackIndexToInsert; I<Sequence->AnimNotifyTracks.Num(); ++I)
2877   Объявляет — FAnimNotifyTrack& Track = Sequence->AnimNotifyTracks[I];
2879   Объявляет — const int32 NewTrackIndex = I + 1;
2881   Перебор — for (FAnimNotifyEvent* Notify : Track.Notifies)
2884     Записывает в Notify->TrackIndex значение NewTrackIndex
2887   Перебор — for (FAnimSyncMarker* SyncMarker : Track.SyncMarkers)
2890     Записывает в SyncMarker->TrackIndex значение NewTrackIndex
2894 Объявляет — FAnimNotifyTrack NewItem;
2895 Записывает в NewItem.TrackName значение GetNewTrackName()
2896 Записывает в NewItem.TrackColor значение FLinearColor::White
2898 Вызывает Sequence->AnimNotifyTracks.Insert(NewItem, TrackIndexToInsert)
2899 Вызывает Sequence->PostEditChange()
2900 Вызывает Sequence->MarkPackageDirty()
2902 Вызывает RequestUpdate()
2904 Возвращает FReply::Handled()
```

<a id="sym-1071728"></a>

## SAnimNotifyPanel::AddTrack

Source/Editor/Persona/Private/SAnimNotifyPanel.cpp, строка 2907 · function

```
FReply SAnimNotifyPanel::AddTrack()
```

AST · строки 2907–2919

```
2909 Объявляет — FAnimNotifyTrack NewItem;
2910 Записывает в NewItem.TrackName значение GetNewTrackName()
2911 Записывает в NewItem.TrackColor значение FLinearColor::White
2913 Вызывает Sequence->AnimNotifyTracks.Add(NewItem)
2914 Вызывает Sequence->MarkPackageDirty()
2916 Вызывает RequestUpdate()
2918 Возвращает FReply::Handled()
```

<a id="sym-1071729"></a>

## SAnimNotifyPanel::DeleteTrack

Source/Editor/Persona/Private/SAnimNotifyPanel.cpp, строка 2921 · function

```
FReply SAnimNotifyPanel::DeleteTrack(int32 TrackIndexToDelete)
```

AST · строки 2921–2953

```
2923 Если (Sequence->AnimNotifyTracks.IsValidIndex(TrackIndexToDelete))
2925   Если (Sequence->AnimNotifyTracks[TrackIndexToDelete].Notifies.Num() == 0)
2928     Цикл — for (int32 I=TrackIndexToDelete+1; I<Sequence->AnimNotifyTracks.Num(); ++I)
2930       Объявляет — FAnimNotifyTrack& Track = Sequence->AnimNotifyTracks[I];
2931       Объявляет — const int32 NewTrackIndex = I - 1;
2933       Перебор — for (FAnimNotifyEvent* Notify : Track.Notifies)
2936         Записывает в Notify->TrackIndex значение NewTrackIndex
2939       Перебор — for (FAnimSyncMarker* SyncMarker : Track.SyncMarkers)
2942         Записывает в SyncMarker->TrackIndex значение NewTrackIndex
2946     Вызывает Sequence->AnimNotifyTracks.RemoveAt(TrackIndexToDelete)
2947     Вызывает Sequence->PostEditChange()
2948     Вызывает Sequence->MarkPackageDirty()
2949     Вызывает RequestUpdate()
2952 Возвращает FReply::Handled()
```

<a id="sym-1071730"></a>

## SAnimNotifyPanel::CanDeleteTrack

Source/Editor/Persona/Private/SAnimNotifyPanel.cpp, строка 2955 · function

```
bool SAnimNotifyPanel::CanDeleteTrack(int32 TrackIndexToDelete)
```

AST · строки 2955–2963

```
2957 Если (Sequence->AnimNotifyTracks.Num() > 1 && Sequence->AnimNotifyTracks.IsValidIndex(TrackIndexToDelete))
2959   Возвращает Sequence->AnimNotifyTracks[TrackIndexToDelete].Notifies.Num() == 0
2962 Возвращает false
```

<a id="sym-1071731"></a>

## SAnimNotifyPanel::OnCommitTrackName

Source/Editor/Persona/Private/SAnimNotifyPanel.cpp, строка 2965 · function

```
void SAnimNotifyPanel::OnCommitTrackName(const FText & InText,ETextCommit::Type CommitInfo,int32 TrackIndexToName)
```

AST · строки 2965–2975

```
2967 Если (Sequence->AnimNotifyTracks.IsValidIndex(TrackIndexToName))
2969   Объявляет — FScopedTransaction Transaction(FText::Format(LOCTEXT("RenameNotifyTrack", "Rename Notify Track to '{0}'"), InText));
2970   Вызывает Sequence->Modify()
2972   Объявляет — FText TrimText = FText::TrimPrecedingAndTrailing(InText);
2973   Записывает в Sequence->AnimNotifyTracks[TrackIndexToName].TrackName значение FName(*TrimText.ToString())
```

<a id="sym-1071732"></a>

## SAnimNotifyPanel::Update

Source/Editor/Persona/Private/SAnimNotifyPanel.cpp, строка 2977 · function

```
void SAnimNotifyPanel::Update()
```

AST · строки 2977–2992

```
2979 Если (!bIsUpdating)
2981   Объявляет — TGuardValue<bool> ScopeGuard(bIsUpdating, true);
2983   Если (Sequence != NULL)
2985     Вызывает Sequence->RefreshCacheData()
2988   Вызывает RefreshNotifyTracks()
2990   Вызывает OnNotifiesChanged.ExecuteIfBound()
```

<a id="sym-1071733"></a>

## SAnimNotifyPanel::RequestUpdate

Source/Editor/Persona/Private/SAnimNotifyPanel.cpp, строка 2994 · function

```
void SAnimNotifyPanel::RequestUpdate()
```

Выполняет присваивание bUpdateRequested из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 2994–2997

```
2996 Записывает в bUpdateRequested значение true
```

<a id="sym-1071734"></a>

## SAnimNotifyPanel::RequestRefresh

Source/Editor/Persona/Private/SAnimNotifyPanel.cpp, строка 2999 · function

```
void SAnimNotifyPanel::RequestRefresh()
```

Выполняет присваивание bRefreshRequested из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 2999–3002

```
3001 Записывает в bRefreshRequested значение true
```

<a id="sym-1071735"></a>

## FScopedSavedNotifySelection::FScopedSavedNotifySelection

Source/Editor/Persona/Private/SAnimNotifyPanel.cpp, строка 3007 · function

```
FScopedSavedNotifySelection::FScopedSavedNotifySelection(SAnimNotifyPanel & InPanel)
```

AST · строки 3007–3020

```
3008 Инициализирует — : Panel(InPanel)
3010 Перебор — for (TSharedPtr<SAnimNotifyTrack> Track : InPanel.NotifyAnimTracks)
3012   Цикл — for(int32 NodeIndex = 0; NodeIndex < Track->GetNumNotifyNodes(); ++NodeIndex)
3014     Если (Track->IsNodeSelected(NodeIndex))
3016       Вызывает SelectedNodeGuids.Add(Track->GetNodeObjectInterface(NodeIndex)->GetGuid())
```

<a id="sym-1071736"></a>

## FScopedSavedNotifySelection::~FScopedSavedNotifySelection

Source/Editor/Persona/Private/SAnimNotifyPanel.cpp, строка 3022 · function

```
FScopedSavedNotifySelection::~FScopedSavedNotifySelection()
```

AST · строки 3022–3029

```
3025 Перебор — for (TSharedPtr<SAnimNotifyTrack> Track : Panel.NotifyAnimTracks)
3027   Вызывает Track->SelectNodesByGuid(SelectedNodeGuids, false)
```

<a id="sym-1071737"></a>

## SAnimNotifyPanel::RefreshNotifyTracks

Source/Editor/Persona/Private/SAnimNotifyPanel.cpp, строка 3035 · function

```
void SAnimNotifyPanel::RefreshNotifyTracks()
```

AST · строки 3035–3101

```
3037 Вызывает check (Sequence)
3040 Объявляет — FScopedSavedNotifySelection ScopedSelection(*this);
3042 Объявляет — TSharedPtr<SVerticalBox> NotifySlots;
3043 Вызывает PanelArea->SetContent( SAssignNew( NotifySlots, SVerticalBox ) )
3049 Перебор — for (TSharedPtr<SAnimNotifyTrack> Track : NotifyAnimTracks)
3051   Вызывает Track->ClearNodeTooltips()
3054 Вызывает NotifyAnimTracks.Empty()
3055 Вызывает NotifyEditorTracks.Empty()
3057 Цикл — for(int32 TrackIndex = 0; TrackIndex < Sequence->AnimNotifyTracks.Num(); TrackIndex++)
3059   Объявляет — FAnimNotifyTrack& Track = Sequence->AnimNotifyTracks[TrackIndex];
3060   Объявляет — TSharedPtr<SNotifyEdTrack> EdTrack;
3062   Операция — NotifySlots->AddSlot() .AutoHeight() .VAlign(VAlign_Center) [ SAssignNew(EdTrack, SNotifyEdTrack) .TrackIndex(TrackIndex) .Sequence(Sequence) .AnimNotifyPanel(SharedThis(this)) .WidgetWidth(WidgetWidth) .ViewInputMin(ViewInputMin) .ViewInputMax(ViewInputMax) .OnGetScrubValue(OnGetScrubValue) .OnGetDraggedNodePos(this, &SAnimNotifyPanel::CalculateDraggedNodePos) .OnUpdatePanel(this, &SAnimNotifyPanel::RequestUpdate) .OnGetNotifyBlueprintData(this, &SAnimNotifyPanel::OnGetNotifyBlueprintData, &NotifyClassNames) .OnGetNotifyStateBlueprintData(this, &SAnimNotifyPanel::OnGetNotifyBlueprintData, &NotifyStateClassNames) .OnGetNotifyNativeClasses(this, &SAnimNotifyPanel::OnGetNativeNotifyData, UAnimNotify::StaticClass(), &NotifyClassNames) .OnGetNotifyStateNativeClasses(this, &SAnimNotifyPanel::OnGetNativeNotifyData, UAnimNotifyState::StaticClass(), &NotifyStateClassNames) .OnSelectionChanged(this, &SAnimNotifyPanel::OnTrackSelectionChanged) .OnNodeDragStarted(this, &SAnimNotifyPanel::OnNotifyNodeDragStarted) .OnNotifyStateHandleBeingDragged(OnNotifyStateHandleBeingDragged) .OnSnapPosition(OnSnapPosition) .OnRequestRefreshOffsets(OnRequestRefreshOffsets) .OnDeleteNotify(this, &SAnimNotifyPanel::DeleteSelectedNodeObjects) .OnDeselectAllNotifies(this, &SAnimNotifyPanel::DeselectAllNotifies) .OnCopyNodes(this, &SAnimNotifyPanel::CopySelectedNodesToClipboard) .OnPasteNodes(this, &SAnimNotifyPanel::OnPasteNodes) .OnSetInputViewRange(this, &SAnimNotifyPanel::InputViewRangeChanged) .OnGetTimingNodeVisibility(OnGetTimingNodeVisibility) .OnInvokeTab(OnInvokeTab) ]
3094   Вызывает NotifyAnimTracks.Add(EdTrack->NotifyTrack)
3095   Вызывает NotifyEditorTracks.Add(EdTrack)
3100 Вызывает OnTrackSelectionChanged()
```

<a id="sym-1071738"></a>

## SAnimNotifyPanel::CalculateDraggedNodePos

Source/Editor/Persona/Private/SAnimNotifyPanel.cpp, строка 3103 · function

```
float SAnimNotifyPanel::CalculateDraggedNodePos() const
```

AST · строки 3103–3106

```
3105 Возвращает CurrentDragXPosition
```

<a id="sym-1071739"></a>

## SAnimNotifyPanel::OnNotifyNodeDragStarted

Source/Editor/Persona/Private/SAnimNotifyPanel.cpp, строка 3108 · function

```
FReply SAnimNotifyPanel::OnNotifyNodeDragStarted(TArray<TSharedPtr<SAnimNotifyNode>> NotifyNodes,TSharedRef<SWidget> Decorator,const FVector2D & ScreenCursorPos,const FVector2D & ScreenNodePosition,const bool bDragOnMarker)
```

AST · строки 3108–3162

```
3110 Объявляет — TSharedRef<SOverlay> NodeDragDecoratorOverlay = SNew(SOverlay);
3111 Объявляет — TSharedRef<SBorder> NodeDragDecorator = SNew(SBorder) .BorderImage(FAppStyle::GetBrush("ToolPanel.GroupBorder")) [ NodeDragDecoratorOverlay ];
3117 Объявляет — TArray<TSharedPtr<SAnimNotifyNode>> Nodes;
3119 Перебор — for(TSharedPtr<SAnimNotifyTrack> Track : NotifyAnimTracks)
3121   Вызывает Track->DisconnectSelectedNodesForDrag(Nodes)
3124 Объявляет — const FGeometry& PanelGeometry = GetCachedGeometry();
3127 Объявляет — FVector2D OverlayOrigin = Nodes[0]->GetScreenPosition();
3130 Объявляет — const float FirstNodeLocalX = PanelGeometry.AbsoluteToLocal(OverlayOrigin).X;
3131 Объявляет — float LocalMinX = FirstNodeLocalX;
3132 Объявляет — float LocalMaxX = FirstNodeLocalX + Nodes[0]->GetDurationSize();
3134 Цикл — for (int32 Idx = 1; Idx < Nodes.Num(); ++Idx)
3136   Объявляет — const TSharedPtr<SAnimNotifyNode>& Node = Nodes[Idx];
3137   Объявляет — const FVector2D NodeAbsPos = Node->GetScreenPosition();
3138   Объявляет — const float NodeLocalX = PanelGeometry.AbsoluteToLocal(NodeAbsPos).X;
3139   Объявляет — const float NodeDuration = Node->GetDurationSize();
3141   Записывает в OverlayOrigin значение FVector2D::Min(OverlayOrigin, NodeAbsPos)
3142   Записывает в LocalMinX значение FMath::Min(LocalMinX, NodeLocalX)
3143   Записывает в LocalMaxX значение FMath::Max(LocalMaxX, NodeLocalX + NodeDuration)
3146 Объявляет — const FSlateRenderTransform InvTrackTransform = GetCachedGeometry().GetAccumulatedRenderTransform().Inverse();
3148 Перебор — for(const TSharedPtr<SAnimNotifyNode>& Node : Nodes)
3150   Объявляет — const FVector2D OffsetFromFirst(InvTrackTransform.TransformVector(Node->GetScreenPosition() - OverlayOrigin));
3152   Операция — NodeDragDecoratorOverlay->AddSlot() .Padding(FMargin(static_cast<float>(OffsetFromFirst.X), static_cast<float>(OffsetFromFirst.Y), 0.0f, 0.0f)) [ Node->AsShared() ]
3159 Объявляет — FPanTrackRequest PanRequestDelegate = FPanTrackRequest::CreateSP(this, &SAnimNotifyPanel::PanInputViewRange);
3160 Объявляет — FOnUpdatePanel UpdateDelegate = FOnUpdatePanel::CreateSP(this, &SAnimNotifyPanel::RequestUpdate);
3161 Возвращает FReply::Handled().BeginDragDrop(FNotifyDragDropOp::New(Nodes, NodeDragDecorator, NotifyAnimTracks, Sequence, ScreenCursorPos, OverlayOrigin, LocalMaxX - LocalMinX, CurrentDragXPosition, PanRequestDelegate, OnSnapPosition, UpdateDelegate, OnNotifyNodesBeingDragged))
```

<a id="sym-1071740"></a>

## SAnimNotifyPanel::GetSequenceLength

Source/Editor/Persona/Private/SAnimNotifyPanel.cpp, строка 3164 · function

```
float SAnimNotifyPanel::GetSequenceLength() const
```

Возвращает результат Sequence->GetPlayLength без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3164–3167

```
3166 Возвращает Sequence->GetPlayLength()
```

<a id="sym-1071741"></a>

## SAnimNotifyPanel::CutSelectedNodesToClipboard

Source/Editor/Persona/Private/SAnimNotifyPanel.cpp, строка 3169 · function

```
void SAnimNotifyPanel::CutSelectedNodesToClipboard()
```

AST · строки 3169–3173

```
3171 Вызывает CopySelectedNodesToClipboard()
3172 Вызывает DeleteSelectedNodeObjects()
```

<a id="sym-1071742"></a>

## SAnimNotifyPanel::PostUndo

Source/Editor/Persona/Private/SAnimNotifyPanel.cpp, строка 3175 · function

```
void SAnimNotifyPanel::PostUndo(bool bSuccess)
```

AST · строки 3175–3182

```
3177 Если (Sequence != NULL)
3179   Вызывает Sequence->RefreshCacheData()
3181 Вызывает RefreshNotifyTracks()
```

<a id="sym-1071743"></a>

## SAnimNotifyPanel::PostRedo

Source/Editor/Persona/Private/SAnimNotifyPanel.cpp, строка 3184 · function

```
void SAnimNotifyPanel::PostRedo(bool bSuccess)
```

AST · строки 3184–3191

```
3186 Если (Sequence != NULL)
3188   Вызывает Sequence->RefreshCacheData()
3190 Вызывает RefreshNotifyTracks()
```

<a id="sym-1071744"></a>

## SAnimNotifyPanel::OnDeletePressed

Source/Editor/Persona/Private/SAnimNotifyPanel.cpp, строка 3193 · function

```
void SAnimNotifyPanel::OnDeletePressed()
```

AST · строки 3193–3201

```
3197 Если (HasKeyboardFocus() || HasFocusedDescendants())
3199   Вызывает DeleteSelectedNodeObjects()
```

<a id="sym-1071745"></a>

## SAnimNotifyPanel::DeleteSelectedNodeObjects

Source/Editor/Persona/Private/SAnimNotifyPanel.cpp, строка 3203 · function

```
void SAnimNotifyPanel::DeleteSelectedNodeObjects()
```

AST · строки 3203–3239

```
3205 Объявляет — TArray<INotifyNodeObjectInterface*> SelectedNodes;
3206 Перебор — for (TSharedPtr<SAnimNotifyTrack> Track : NotifyAnimTracks)
3208   Вызывает Track->AppendSelectionToArray(SelectedNodes)
3211 Объявляет — const bool bContainsSyncMarkers = SelectedNodes.ContainsByPredicate([](const INotifyNodeObjectInterface* Interface) { return Interface->GetType() == ENotifyNodeObjectTypes::NOTIFY; });
3213 Если (SelectedNodes.Num() > 0)
3215   Объявляет — FScopedTransaction Transaction(LOCTEXT("DeleteMarkers", "Delete Animation Markers"));
3216   Вызывает Sequence->Modify(true)
3220   Перебор — for (INotifyNodeObjectInterface* NodeObject : SelectedNodes)
3222     Вызывает NodeObject->MarkForDelete(Sequence)
3225   Вызывает FNotifyNodeInterface::RemoveInvalidNotifies(Sequence)
3226   Вызывает FSyncMarkerNodeInterface::RemoveInvalidSyncMarkers(Sequence)
3228   Если (bContainsSyncMarkers)
3230     Вызывает UBlendSpace::UpdateBlendSpacesUsingAnimSequence(Sequence)
3235 Объявляет — TArray<UObject*> Objects;
3236 Вызывает OnSelectionChanged.ExecuteIfBound(Objects)
3238 Вызывает RequestUpdate()
```

<a id="sym-1071746"></a>

## SAnimNotifyPanel::DeleteSelectedNodeObjects::__anon04e6a2fe0d02

Source/Editor/Persona/Private/SAnimNotifyPanel.cpp, строка 3211 · function

```
SAnimNotifyPanel::DeleteSelectedNodeObjects::__anon04e6a2fe0d02(const INotifyNodeObjectInterface* Interface)
```

Лямбда AST · строки 3211–3211

```
3211 Захват лямбды — []
3211 Возвращает Interface->GetType() == ENotifyNodeObjectTypes::NOTIFY
```

<a id="sym-1071747"></a>

## SAnimNotifyPanel::SetSequence

Source/Editor/Persona/Private/SAnimNotifyPanel.cpp, строка 3241 · function

```
void SAnimNotifyPanel::SetSequence(class UAnimSequenceBase * InSequence)
```

AST · строки 3241–3248

```
3243 Если (InSequence != Sequence)
3245   Записывает в Sequence значение InSequence
3246   Вызывает RequestUpdate()
```

<a id="sym-1071748"></a>

## SAnimNotifyPanel::OnTrackSelectionChanged

Source/Editor/Persona/Private/SAnimNotifyPanel.cpp, строка 3250 · function

```
void SAnimNotifyPanel::OnTrackSelectionChanged()
```

AST · строки 3250–3279

```
3252 Если (!bIsSelecting)
3254   Объявляет — TGuardValue<bool> GuardValue(bIsSelecting, true);
3257   Объявляет — TArray<UObject*> NotifyObjects;
3259   Цикл — for(int32 TrackIdx = 0 ; TrackIdx < NotifyAnimTracks.Num() ; ++TrackIdx)
3261     Объявляет — TSharedPtr<SAnimNotifyTrack> Track = NotifyAnimTracks[TrackIdx];
3262     Объявляет — const TArray<int32>& TrackIndices = Track->GetSelectedNotifyIndices();
3263     Перебор — for(int32 Idx : TrackIndices)
3265       Объявляет — INotifyNodeObjectInterface* NodeObjectInterface = Track->GetNodeObjectInterface(Idx);
3266       Если (FAnimNotifyEvent* NotifyEvent = NodeObjectInterface->GetNotifyEvent())
3268         Объявляет — FString ObjName = MakeUniqueObjectName(GetTransientPackage(), UEditorNotifyObject::StaticClass()).ToString();
3269         Объявляет — UEditorNotifyObject* NewNotifyObject = NewObject<UEditorNotifyObject>(GetTransientPackage(), FName(*ObjName), RF_Public | RF_Standalone | RF_Transient);
3270         Вызывает NewNotifyObject->InitFromAnim(Sequence, FOnAnimObjectChange::CreateSP(this, &SAnimNotifyPanel::OnNotifyObjectChanged))
3271         Вызывает NewNotifyObject->InitialiseNotify(*Sequence->AnimNotifyTracks[TrackIdx].Notifies[Idx])
3272         Вызывает NotifyObjects.AddUnique(NewNotifyObject)
3277   Вызывает OnSelectionChanged.ExecuteIfBound(NotifyObjects)
```

<a id="sym-1071749"></a>

## SAnimNotifyPanel::DeselectAllNotifies

Source/Editor/Persona/Private/SAnimNotifyPanel.cpp, строка 3281 · function

```
void SAnimNotifyPanel::DeselectAllNotifies()
```

AST · строки 3281–3295

```
3283 Если (!bIsSelecting)
3285   Объявляет — TGuardValue<bool> GuardValue(bIsSelecting, true);
3287   Перебор — for(TSharedPtr<SAnimNotifyTrack> Track : NotifyAnimTracks)
3289     Вызывает Track->DeselectAllNotifyNodes(false)
3292   Объявляет — TArray<UObject*> NotifyObjects;
3293   Вызывает OnSelectionChanged.ExecuteIfBound(NotifyObjects)
```

<a id="sym-1071750"></a>

## SAnimNotifyPanel::CopySelectedNodesToClipboard

Source/Editor/Persona/Private/SAnimNotifyPanel.cpp, строка 3297 · function

```
void SAnimNotifyPanel::CopySelectedNodesToClipboard() const
```

AST · строки 3297–3347

```
3300 Объявляет — TArray<INotifyNodeObjectInterface*> SelectedNodes;
3301 Перебор — for(TSharedPtr<SAnimNotifyTrack> Track : NotifyAnimTracks)
3303   Вызывает Track->AppendSelectionToArray(SelectedNodes)
3306 Объявляет — const FString HeaderString(TEXT("COPY_ANIMNOTIFYEVENT"));
3308 Если (SelectedNodes.Num() > 0)
3310   Объявляет — FString StrValue(HeaderString);
3313   Вызывает SelectedNodes.Sort([](const INotifyNodeObjectInterface& A, const INotifyNodeObjectInterface& B) { return (A.GetTrackIndex() < B.GetTrackIndex()) || (A.GetTrackIndex() == B.GetTrackIndex() && A.GetTime() < B.GetTime()); })
3319   Объявляет — int32 MinTrack = MAX_int32;
3320   Объявляет — int32 MaxTrack = MIN_int32;
3321   Объявляет — float MinTime = MAX_flt;
3322   Перебор — for (const INotifyNodeObjectInterface* NodeObject : SelectedNodes)
3324     Записывает в MinTrack значение FMath::Min(MinTrack, NodeObject->GetTrackIndex())
3325     Записывает в MaxTrack значение FMath::Max(MaxTrack, NodeObject->GetTrackIndex())
3326     Записывает в MinTime значение FMath::Min(MinTime, NodeObject->GetTime())
3329   Объявляет — int32 TrackSpan = MaxTrack - MinTrack + 1;
3331   Обновляет StrValue операцией += с FString::Printf(TEXT("OriginalTime=%f,"), MinTime)
3332   Обновляет StrValue операцией += с FString::Printf(TEXT("OriginalLength=%f,"), Sequence->GetPlayLength())
3333   Обновляет StrValue операцией += с FString::Printf(TEXT("TrackSpan=%d"), TrackSpan)
3335   Перебор — for(const INotifyNodeObjectInterface* NodeObject : SelectedNodes)
3340     Обновляет StrValue операцией += с "\n"
3341     Обновляет StrValue операцией += с FString::Printf(TEXT("AbsTime=%f,NodeObjectType=%i,"), NodeObject->GetTime(), (int32)NodeObject->GetType())
3343     Вызывает NodeObject->ExportForCopy(Sequence, StrValue)
3345   Вызывает FPlatformApplicationMisc::ClipboardCopy(*StrValue)
```

<a id="sym-1071751"></a>

## SAnimNotifyPanel::CopySelectedNodesToClipboard::__anon04e6a2fe0e02

Source/Editor/Persona/Private/SAnimNotifyPanel.cpp, строка 3314 · function

```
SAnimNotifyPanel::CopySelectedNodesToClipboard::__anon04e6a2fe0e02(const INotifyNodeObjectInterface& A, const INotifyNodeObjectInterface& B)
```

Лямбда AST · строки 3314–3316

```
3313 Захват лямбды — []
3315 Возвращает (A.GetTrackIndex() < B.GetTrackIndex()) || (A.GetTrackIndex() == B.GetTrackIndex() && A.GetTime() < B.GetTime())
```

<a id="sym-1071752"></a>

## SAnimNotifyPanel::IsNotifySelectionValidForReplacement

Source/Editor/Persona/Private/SAnimNotifyPanel.cpp, строка 3349 · function

```
bool SAnimNotifyPanel::IsNotifySelectionValidForReplacement()
```

AST · строки 3349–3386

```
3352 Объявляет — TArray<INotifyNodeObjectInterface*> SelectedNodes;
3353 Перебор — for (TSharedPtr<SAnimNotifyTrack> Track : NotifyAnimTracks)
3355   Вызывает Track->AppendSelectionToArray(SelectedNodes)
3358 Объявляет — bool bSelectionContainsAnimNotify = false;
3359 Объявляет — bool bSelectionContainsAnimNotifyState = false;
3360 Перебор — for (INotifyNodeObjectInterface* NodeObject : SelectedNodes)
3362   Объявляет — FAnimNotifyEvent* NotifyEvent = NodeObject->GetNotifyEvent();
3363   Если (NotifyEvent)
3365     Если (NotifyEvent->Notify)
3367       Записывает в bSelectionContainsAnimNotify значение true
3369     Иначе
3369       Если (NotifyEvent->NotifyStateClass)
3371         Записывает в bSelectionContainsAnimNotifyState значение true
3374       Иначе
3376         Записывает в bSelectionContainsAnimNotify значение true
3383 Объявляет — bool bIsValidSelection = bSelectionContainsAnimNotify != bSelectionContainsAnimNotifyState;
3385 Возвращает bIsValidSelection
```

<a id="sym-1071753"></a>

## SAnimNotifyPanel::OnReplaceSelectedWithNotify

Source/Editor/Persona/Private/SAnimNotifyPanel.cpp, строка 3389 · function

```
void SAnimNotifyPanel::OnReplaceSelectedWithNotify(FString NewNotifyName,UClass * NewNotifyClass)
```

AST · строки 3389–3475

```
3391 Объявляет — TArray<INotifyNodeObjectInterface*> SelectedNodes;
3392 Перебор — for (TSharedPtr<SAnimNotifyTrack> Track : NotifyAnimTracks)
3394   Вызывает Track->AppendSelectionToArray(SelectedNodes)
3398 Вызывает SelectedNodes.Sort()
3400 Объявляет — const FScopedTransaction Transaction(LOCTEXT("ReplaceAnimNotify", "Replace Anim Notify"));
3401 Вызывает Sequence->Modify(true)
3404 Цикл — for(int32 index=SelectedNodes.Num()-1; index>=0; index--)
3406   Объявляет — INotifyNodeObjectInterface* NodeObject = SelectedNodes[index];
3407   Объявляет — FAnimNotifyEvent* OldEvent = NodeObject->GetNotifyEvent();
3408   Если (OldEvent)
3410     Объявляет — float BeginTime = OldEvent->GetTime();
3411     Объявляет — float Length = OldEvent->GetDuration();
3412     Объявляет — int32 TargetTrackIndex = OldEvent->TrackIndex;
3413     Объявляет — float TriggerTimeOffset = OldEvent->TriggerTimeOffset;
3414     Объявляет — float EndTriggerTimeOffset = OldEvent->EndTriggerTimeOffset;
3415     Объявляет — int32 SlotIndex = OldEvent->GetSlotIndex();
3416     Объявляет — int32 EndSlotIndex = OldEvent->EndLink.GetSlotIndex();
3417     Объявляет — int32 SegmentIndex = OldEvent->GetSegmentIndex();
3418     Объявляет — int32 EndSegmentIndex = OldEvent->GetSegmentIndex();
3419     Объявляет — EAnimLinkMethod::Type LinkMethod = OldEvent->GetLinkMethod();
3420     Объявляет — EAnimLinkMethod::Type EndLinkMethod = OldEvent->EndLink.GetLinkMethod();
3422     Объявляет — FColor OldColor = OldEvent->NotifyColor;
3423     Объявляет — UAnimNotify* OldEventPayload = OldEvent->Notify;
3424     Объявляет — UAnimNotifyState* OldEventStatePayload = OldEvent->NotifyStateClass;
3427     Вызывает NodeObject->Delete(Sequence)
3428     Объявляет — FAnimNotifyEvent& NewEvent = NotifyAnimTracks[TargetTrackIndex]->CreateNewNotify(NewNotifyName, NewNotifyClass, BeginTime);
3430     Записывает в NewEvent.TriggerTimeOffset значение TriggerTimeOffset
3431     Вызывает NewEvent.ChangeSlotIndex(SlotIndex)
3432     Вызывает NewEvent.SetSegmentIndex(SegmentIndex)
3433     Вызывает NewEvent.ChangeLinkMethod(LinkMethod)
3434     Записывает в NewEvent.NotifyColor значение OldColor
3437     Если ((OldEventPayload != nullptr) && (NewEvent.Notify != nullptr))
3439       Объявляет — UEngine::FCopyPropertiesForUnrelatedObjectsParams CopyParams;
3440       Записывает в CopyParams.bNotifyObjectReplacement значение true
3441       Вызывает UEngine::CopyPropertiesForUnrelatedObjects(OldEventPayload, NewEvent.Notify, CopyParams)
3445     Если (NewEvent.NotifyStateClass != nullptr)
3447       Если (OldEventStatePayload != nullptr)
3449         Объявляет — UEngine::FCopyPropertiesForUnrelatedObjectsParams CopyParams;
3450         Записывает в CopyParams.bNotifyObjectReplacement значение true
3451         Вызывает UEngine::CopyPropertiesForUnrelatedObjects(OldEventStatePayload, NewEvent.NotifyStateClass, CopyParams)
3454       Вызывает NewEvent.SetDuration(Length)
3455       Записывает в NewEvent.EndTriggerTimeOffset значение EndTriggerTimeOffset
3456       Вызывает NewEvent.EndLink.ChangeSlotIndex(EndSlotIndex)
3457       Вызывает NewEvent.EndLink.SetSegmentIndex(EndSegmentIndex)
3458       Вызывает NewEvent.EndLink.ChangeLinkMethod(EndLinkMethod)
3461     Вызывает NewEvent.Update()
3466 Объявляет — TArray<UObject*> Objects;
3467 Вызывает OnSelectionChanged.ExecuteIfBound(Objects)
3471 Вызывает Sequence->PostEditChange()
3472 Вызывает Sequence->MarkPackageDirty()
3474 Вызывает RequestUpdate()
```

<a id="sym-1071754"></a>

## SAnimNotifyPanel::OnReplaceSelectedWithNotifyBlueprint

Source/Editor/Persona/Private/SAnimNotifyPanel.cpp, строка 3477 · function

```
void SAnimNotifyPanel::OnReplaceSelectedWithNotifyBlueprint(FString NewBlueprintNotifyName,FString NewBlueprintNotifyClass)
```

AST · строки 3477–3481

```
3479 Объявляет — TSubclassOf<UObject> BlueprintClass = SAnimNotifyTrack::GetBlueprintClassFromPath(NewBlueprintNotifyClass);
3480 Вызывает OnReplaceSelectedWithNotify(NewBlueprintNotifyName, BlueprintClass)
```

<a id="sym-1071755"></a>

## SAnimNotifyPanel::OnReplaceSelectedWithSyncMarker

Source/Editor/Persona/Private/SAnimNotifyPanel.cpp, строка 3483 · function

```
void SAnimNotifyPanel::OnReplaceSelectedWithSyncMarker(FString NewSyncMarkerName)
```

AST · строки 3483–3525

```
3485 Если (UAnimSequence* Seq = Cast<UAnimSequence>(Sequence))
3487   Объявляет — TArray<INotifyNodeObjectInterface*> SelectedNodes;
3488   Перебор — for (TSharedPtr<SAnimNotifyTrack> Track : NotifyAnimTracks)
3490     Вызывает Track->AppendSelectionToArray(SelectedNodes)
3494   Вызывает SelectedNodes.Sort()
3496   Объявляет — const FScopedTransaction Transaction(LOCTEXT("ReplaceSyncMarker", "Replace Sync Marker"));
3497   Вызывает Seq->Modify(true)
3499   Перебор — for (INotifyNodeObjectInterface* NodeObject : SelectedNodes)
3501     Если (NodeObject->GetType() == ENotifyNodeObjectTypes::SYNC_MARKER)
3503       Объявляет — float Time = NodeObject->GetTime();
3504       Объявляет — int32 TrackIndex = NodeObject->GetTrackIndex();
3506       Вызывает NodeObject->Delete(Seq)
3508       Объявляет — FAnimSyncMarker& SyncMarker = Seq->AuthoredSyncMarkers.AddDefaulted_GetRef();
3509       Записывает в SyncMarker.MarkerName значение FName(*NewSyncMarkerName)
3510       Записывает в SyncMarker.TrackIndex значение TrackIndex
3511       Записывает в SyncMarker.Time значение Time
3512       Записывает в SyncMarker.Guid значение FGuid::NewGuid()
3517   Объявляет — TArray<UObject*> Objects;
3518   Вызывает OnSelectionChanged.ExecuteIfBound(Objects)
3520   Вызывает Seq->PostEditChange()
3521   Вызывает Seq->MarkPackageDirty()
3523   Вызывает RequestUpdate()
```

<a id="sym-1071756"></a>

## SAnimNotifyPanel::OnPasteNodes

Source/Editor/Persona/Private/SAnimNotifyPanel.cpp, строка 3527 · function

```
void SAnimNotifyPanel::OnPasteNodes(SAnimNotifyTrack * RequestTrack,float ClickTime,ENotifyPasteMode::Type PasteMode,ENotifyPasteMultipleMode::Type MultiplePasteType)
```

AST · строки 3527–3638

```
3529 Если (RequestTrack == nullptr)
3531   Перебор — for(TSharedPtr<SAnimNotifyTrack> Track : NotifyAnimTracks)
3533     Если (Track->HasKeyboardFocus())
3535       Записывает в RequestTrack значение Track.Get()
3536       Если (ClickTime == -1.0f)
3538         Записывает в ClickTime значение RequestTrack->GetLastClickedTime()
3540       Выходит из ближайшего цикла или switch — break;
3545 Объявляет — int32 PasteIdx = RequestTrack != nullptr ? RequestTrack->GetTrackIndex() : 0;
3546 Объявляет — int32 NumTracks = NotifyAnimTracks.Num();
3547 Объявляет — FString PropString;
3548 Объявляет — const TCHAR* Buffer;
3549 Объявляет — float OrigBeginTime;
3550 Объявляет — float OrigLength;
3551 Объявляет — int32 TrackSpan;
3552 Объявляет — int32 FirstTrack = -1;
3553 Объявляет — float ScaleMultiplier = 1.0f;
3555 Если (ReadNotifyPasteHeader(PropString, Buffer, OrigBeginTime, OrigLength, TrackSpan))
3557   Вызывает DeselectAllNotifies()
3559   Объявляет — FScopedTransaction Transaction(LOCTEXT("PasteNotifyEvent", "Paste Anim Notifies"));
3560   Вызывает Sequence->Modify()
3562   Если (ClickTime == -1.0f)
3564     Если (PasteMode == ENotifyPasteMode::OriginalTime)
3567       Записывает в ClickTime значение OrigBeginTime
3569     Иначе
3571       Записывает в ClickTime значение WeakModel.Pin()->GetScrubTime()
3576   Вызывает check(TrackSpan > 0)
3577   Если (PasteIdx + TrackSpan > NumTracks)
3579     Объявляет — int32 TracksToAdd = (PasteIdx + TrackSpan) - NumTracks;
3580     Цикл с условием — while(TracksToAdd)
3582       Вызывает AddTrack()
3583       Операция — --TracksToAdd
3585     Вызывает RefreshNotifyTracks()
3586     Записывает в NumTracks значение NotifyAnimTracks.Num()
3590   Если (MultiplePasteType == ENotifyPasteMultipleMode::Relative)
3592     Записывает в ScaleMultiplier значение Sequence->GetPlayLength() / OrigLength
3596   Объявляет — FString CurrentLine;
3597   Цикл с условием — while(FParse::Line(&Buffer, CurrentLine))
3599     Объявляет — int32 OriginalTrack;
3600     Объявляет — float OrigTime;
3601     Объявляет — int32 NodeObjectType;
3602     Объявляет — float PasteTime = -1.0f;
3603     Если (FParse::Value(*CurrentLine, TEXT("TrackIndex="), OriginalTrack) && FParse::Value(*CurrentLine, TEXT("AbsTime="), OrigTime) && FParse::Value(*CurrentLine, TEXT("NodeObjectType="), NodeObjectType))
3605       Объявляет — const int32 FirstComma = CurrentLine.Find(TEXT(","), ESearchCase::CaseSensitive, ESearchDir::FromStart);
3606       Объявляет — const int32 SecondComma = CurrentLine.Find(TEXT(","), ESearchCase::CaseSensitive, ESearchDir::FromStart, FirstComma + 1);
3607       Объявляет — FString NotifyExportString = CurrentLine.RightChop(SecondComma+1);
3610       Если (FirstTrack < 0)
3612         Записывает в FirstTrack значение OriginalTrack
3614       Объявляет — int32 TrackOffset = OriginalTrack - FirstTrack;
3616       Объявляет — float TimeOffset = OrigTime - OrigBeginTime;
3617       Объявляет — float TimeToPaste = ClickTime + TimeOffset * ScaleMultiplier;
3619       Если (PasteIdx + TrackOffset < NotifyAnimTracks.Num())
3621         Объявляет — TSharedPtr<SAnimNotifyTrack> TrackToUse = NotifyAnimTracks[PasteIdx + TrackOffset];
3622         Если (NodeObjectType == ENotifyNodeObjectTypes::NOTIFY)
3624           Вызывает TrackToUse->PasteSingleNotify(NotifyExportString, TimeToPaste)
3626         Иначе
3626           Если (NodeObjectType == ENotifyNodeObjectTypes::SYNC_MARKER)
3628             Вызывает TrackToUse->PasteSingleSyncMarker(NotifyExportString, TimeToPaste)
3630           Иначе
3632             Вызывает check(false)
```

<a id="sym-1071757"></a>

## SAnimNotifyPanel::BindCommands

Source/Editor/Persona/Private/SAnimNotifyPanel.cpp, строка 3640 · function

```
void SAnimNotifyPanel::BindCommands()
```

AST · строки 3640–3663

```
3643 Вызывает check(!CommandList.IsValid())
3644 Записывает в CommandList значение MakeShareable(new FUICommandList)
3646 Объявляет — const FAnimNotifyPanelCommands& Commands = FAnimNotifyPanelCommands::Get();
3648 Вызывает CommandList->MapAction( Commands.DeleteNotify, FExecuteAction::CreateSP(this, &SAnimNotifyPanel::OnDeletePressed))
3652 Вызывает CommandList->MapAction( Commands.CutNotifies, FExecuteAction::CreateSP(this, &SAnimNotifyPanel::CutSelectedNodesToClipboard))
3656 Вызывает CommandList->MapAction( Commands.CopyNotifies, FExecuteAction::CreateSP(this, &SAnimNotifyPanel::CopySelectedNodesToClipboard))
3660 Вызывает CommandList->MapAction( Commands.PasteNotifies, FExecuteAction::CreateSP(this, &SAnimNotifyPanel::OnPasteNodes, (SAnimNotifyTrack*)nullptr, -1.0f, ENotifyPasteMode::MousePosition, ENotifyPasteMultipleMode::Absolute))
```

<a id="sym-1071758"></a>

## SAnimNotifyPanel::OnKeyDown

Source/Editor/Persona/Private/SAnimNotifyPanel.cpp, строка 3665 · function

```
FReply SAnimNotifyPanel::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

AST · строки 3665–3672

```
3667 Если (CommandList.IsValid() && CommandList->ProcessCommandBindings(InKeyEvent))
3669   Возвращает FReply::Handled()
3671 Возвращает FReply::Unhandled()
```

<a id="sym-1071759"></a>

## SAnimNotifyPanel::OnMouseButtonDown

Source/Editor/Persona/Private/SAnimNotifyPanel.cpp, строка 3674 · function

```
FReply SAnimNotifyPanel::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 3674–3702

```
3676 Если (SAnimTrackPanel::OnMouseButtonDown(MyGeometry, MouseEvent).IsEventHandled())
3678   Возвращает FReply::Handled()
3681 Объявляет — bool bCreateMarquee = MouseEvent.IsMouseButtonDown(EKeys::LeftMouseButton) && (MouseEvent.IsAltDown());
3683 Если (bCreateMarquee)
3685   Объявляет — TArray<TSharedPtr<SAnimNotifyNode>> SelectedNodes;
3686   Перебор — for(TSharedPtr<SAnimNotifyTrack> Track : NotifyAnimTracks)
3688     Вызывает Track->AppendSelectedNodeWidgetsToArray(SelectedNodes)
3691   Вызывает Marquee.Start(MyGeometry.AbsoluteToLocal(MouseEvent.GetScreenSpacePosition()), Marquee.OperationTypeFromMouseEvent(MouseEvent), SelectedNodes)
3692   Если (Marquee.Operation == FNotifyMarqueeOperation::Replace)
3695     Вызывает DeselectAllNotifies()
3698   Возвращает FReply::Handled().DetectDrag(SharedThis(this), EKeys::LeftMouseButton)
3701 Возвращает FReply::Unhandled()
```

<a id="sym-1071760"></a>

## SAnimNotifyPanel::OnMouseButtonUp

Source/Editor/Persona/Private/SAnimNotifyPanel.cpp, строка 3704 · function

```
FReply SAnimNotifyPanel::OnMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 3704–3714

```
3706 Если (Marquee.bActive)
3708   Вызывает OnTrackSelectionChanged()
3709   Записывает в Marquee значение FNotifyMarqueeOperation()
3710   Возвращает FReply::Handled().ReleaseMouseCapture()
3713 Возвращает SAnimTrackPanel::OnMouseButtonUp(MyGeometry, MouseEvent)
```

<a id="sym-1071761"></a>

## SAnimNotifyPanel::OnMouseMove

Source/Editor/Persona/Private/SAnimNotifyPanel.cpp, строка 3716 · function

```
FReply SAnimNotifyPanel::OnMouseMove(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 3716–3732

```
3718 Объявляет — FReply BaseReply = SAnimTrackPanel::OnMouseMove(MyGeometry, MouseEvent);
3719 Если (!BaseReply.IsEventHandled())
3721   Объявляет — bool bLeftButton = MouseEvent.IsMouseButtonDown(EKeys::LeftMouseButton);
3723   Если (bLeftButton && Marquee.bActive)
3725     Вызывает Marquee.Rect.UpdateEndPoint(MyGeometry.AbsoluteToLocal(MouseEvent.GetScreenSpacePosition()))
3726     Вызывает RefreshMarqueeSelectedNodes(MyGeometry)
3727     Возвращает FReply::Handled()
3731 Возвращает BaseReply
```

<a id="sym-1071762"></a>

## SAnimNotifyPanel::OnPaint

Source/Editor/Persona/Private/SAnimNotifyPanel.cpp, строка 3734 · function

```
int32 SAnimNotifyPanel::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

AST · строки 3734–3752

```
3736 Записывает в LayerId значение SAnimTrackPanel::OnPaint(Args, AllottedGeometry, MyCullingRect, OutDrawElements, LayerId, InWidgetStyle, bParentEnabled)
3738 Объявляет — FVector2D Origin = AllottedGeometry.AbsoluteToLocal(Marquee.Rect.GetUpperLeft());
3739 Объявляет — FVector2D Extents = AllottedGeometry.AbsoluteToLocal(Marquee.Rect.GetSize());
3741 Если (Marquee.IsValid())
3743   Вызывает FSlateDrawElement::MakeBox( OutDrawElements, LayerId++, AllottedGeometry.ToPaintGeometry(Marquee.Rect.GetSize(), FSlateLayoutTransform(Marquee.Rect.GetUpperLeft())), FAppStyle::GetBrush(TEXT("MarqueeSelection")) )
3751 Возвращает LayerId
```

<a id="sym-1071763"></a>

## SAnimNotifyPanel::Tick

Source/Editor/Persona/Private/SAnimNotifyPanel.cpp, строка 3754 · function

```
void SAnimNotifyPanel::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 3754–3767

```
3756 Если (bUpdateRequested)
3758   Вызывает Update()
3759   Записывает в bUpdateRequested значение false
3760   Записывает в bRefreshRequested значение false
3762 Если (bRefreshRequested)
3764   Вызывает RefreshNotifyTracks()
3765   Записывает в bRefreshRequested значение false
```

<a id="sym-1071764"></a>

## SAnimNotifyPanel::RefreshMarqueeSelectedNodes

Source/Editor/Persona/Private/SAnimNotifyPanel.cpp, строка 3769 · function

```
void SAnimNotifyPanel::RefreshMarqueeSelectedNodes(const FGeometry & PanelGeo)
```

AST · строки 3769–3790

```
3771 Если (Marquee.IsValid())
3773   Объявляет — const FSlateRect MarqueeRect = Marquee.Rect.ToSlateRect();
3774   Объявляет — const FVector2D MarqueeTopLeftAbsolute = PanelGeo.LocalToAbsolute(MarqueeRect.GetTopLeft());
3776   Перебор — for(TSharedPtr<SAnimNotifyTrack> Track : NotifyAnimTracks)
3778     Если (Marquee.Operation == FNotifyMarqueeOperation::Replace || Marquee.OriginalSelection.Num() == 0)
3780       Вызывает Track->DeselectAllNotifyNodes(false)
3783     Объявляет — const FGeometry& TrackGeo = Track->GetCachedGeometry();
3786     Объявляет — const FSlateRect MarqueeTrackSpace = FSlateRect::FromPointAndExtent(TrackGeo.AbsoluteToLocal(MarqueeTopLeftAbsolute), MarqueeRect.GetSize());
3787     Вызывает Track->RefreshMarqueeSelectedNodes(MarqueeTrackSpace, Marquee)
```

<a id="sym-1071765"></a>

## SAnimNotifyPanel::OnDragDetected

Source/Editor/Persona/Private/SAnimNotifyPanel.cpp, строка 3792 · function

```
FReply SAnimNotifyPanel::OnDragDetected(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 3792–3796

```
3794 Записывает в Marquee.bActive значение true
3795 Возвращает FReply::Handled().CaptureMouse(SharedThis(this))
```

<a id="sym-1071766"></a>

## SAnimNotifyPanel::OnFocusLost

Source/Editor/Persona/Private/SAnimNotifyPanel.cpp, строка 3798 · function

```
void SAnimNotifyPanel::OnFocusLost(const FFocusEvent & InFocusEvent)
```

AST · строки 3798–3805

```
3800 Если (Marquee.bActive)
3802   Вызывает OnTrackSelectionChanged()
3804 Записывает в Marquee значение FNotifyMarqueeOperation()
```

<a id="sym-1071767"></a>

## SAnimNotifyPanel::PopulateNotifyBlueprintClasses

Source/Editor/Persona/Private/SAnimNotifyPanel.cpp, строка 3807 · function

```
void SAnimNotifyPanel::PopulateNotifyBlueprintClasses(TArray<FString> & InOutAllowedClasses)
```

AST · строки 3807–3811

```
3809 Объявляет — TArray<FAssetData> TempArray;
3810 Вызывает OnGetNotifyBlueprintData(TempArray, &InOutAllowedClasses)
```

<a id="sym-1071768"></a>

## SAnimNotifyPanel::OnGetNotifyBlueprintData

Source/Editor/Persona/Private/SAnimNotifyPanel.cpp, строка 3813 · function

```
void SAnimNotifyPanel::OnGetNotifyBlueprintData(TArray<FAssetData> & OutNotifyData,TArray<FString> * InOutAllowedClassNames)
```

AST · строки 3813–3892

```
3816 Если (InOutAllowedClassNames == NULL || InOutAllowedClassNames->Num() == 0)
3818   Завершает вызов без значения
3821 Объявляет — TArray<FAssetData> AssetDataList;
3822 Объявляет — TArray<FString> FoundClasses;
3825 Объявляет — FAssetRegistryModule& AssetRegistryModule = FModuleManager::LoadModuleChecked<FAssetRegistryModule>(TEXT("AssetRegistry"));
3828 Вызывает AssetRegistryModule.Get().GetAssetsByClass(UBlueprint::StaticClass()->GetClassPathName(), AssetDataList)
3831 Объявляет — int32 BeginClassCount = InOutAllowedClassNames->Num();
3832 Объявляет — int32 CurrentClassCount = -1;
3834 Цикл с условием — while(BeginClassCount != CurrentClassCount)
3836   Записывает в BeginClassCount значение InOutAllowedClassNames->Num()
3838   Цикл — for(int32 AssetIndex = 0; AssetIndex < AssetDataList.Num(); ++AssetIndex)
3840     Объявляет — FAssetData& AssetData = AssetDataList[AssetIndex];
3841     Объявляет — FString TagValue = AssetData.GetTagValueRef<FString>(FBlueprintTags::ParentClassPath);
3843     Если (InOutAllowedClassNames->Contains(TagValue))
3845       Объявляет — FString GenClass = AssetData.GetTagValueRef<FString>(FBlueprintTags::GeneratedClassPath);
3846       Объявляет — const uint32 ClassFlags = AssetData.GetTagValueRef<uint32>(FBlueprintTags::ClassFlags);
3847       Если (ClassFlags & CLASS_Abstract)
3849         Переходит к следующей итерации — continue;
3852       Если (!OutNotifyData.Contains(AssetData))
3855         Вызывает OutNotifyData.Add(AssetData)
3856         Вызывает FoundClasses.Add(GenClass)
3859       Если (!InOutAllowedClassNames->Contains(GenClass))
3862         Вызывает InOutAllowedClassNames->Add(GenClass)
3867   Записывает в CurrentClassCount значение InOutAllowedClassNames->Num()
3871 Объявляет — int32 NumNativeClasses = 0;
3872 Перебор — for(FString& AllowedClass : *InOutAllowedClassNames)
3874   Если (!AllowedClass.EndsWith(FString(TEXT("_C'"))))
3876     Операция — ++NumNativeClasses
3880 Если (FoundClasses.Num() < InOutAllowedClassNames->Num() - NumNativeClasses)
3883   Цикл — for(int32 ClassIndex = InOutAllowedClassNames->Num() - 1 ; ClassIndex >= 0 ; --ClassIndex)
3885     Объявляет — FString& ClassName = (*InOutAllowedClassNames)[ClassIndex];
3886     Если (ClassName.EndsWith(FString(TEXT("_C'"))) && !FoundClasses.Contains(ClassName))
3888       Вызывает InOutAllowedClassNames->RemoveAt(ClassIndex)
```

<a id="sym-1071769"></a>

## SAnimNotifyPanel::OnGetNativeNotifyData

Source/Editor/Persona/Private/SAnimNotifyPanel.cpp, строка 3894 · function

```
void SAnimNotifyPanel::OnGetNativeNotifyData(TArray<UClass * > & OutClasses,UClass * NotifyOutermost,TArray<FString> * OutAllowedBlueprintClassNames)
```

AST · строки 3894–3908

```
3896 Цикл — for(TObjectIterator<UClass> It ; It ; ++It)
3898   Объявляет — UClass* Class = *It;
3900   Если (Class->IsChildOf(NotifyOutermost) && Class->HasAllClassFlags(CLASS_Native) && !Class->IsInBlueprint())
3902     Вызывает OutClasses.Add(Class)
3904     Объявляет — FString ClassName = FObjectPropertyBase::GetExportPath(Class);
3905     Вызывает OutAllowedBlueprintClassNames->AddUnique(ClassName)
```

<a id="sym-1071770"></a>

## SAnimNotifyPanel::OnNotifyObjectChanged

Source/Editor/Persona/Private/SAnimNotifyPanel.cpp, строка 3910 · function

```
void SAnimNotifyPanel::OnNotifyObjectChanged(UObject * EditorBaseObj,bool bRebuild)
```

AST · строки 3910–3930

```
3912 Если (bRebuild)
3914   Если (UEditorNotifyObject* NotifyObject = Cast<UEditorNotifyObject>(EditorBaseObj))
3916     Объявляет — FScopedSavedNotifySelection ScopedSelection(*this);
3918     Перебор — for(FAnimNotifyEvent& Notify : Sequence->Notifies)
3920       Если (Notify.Guid == NotifyObject->Event.Guid)
3922         Если (NotifyAnimTracks.IsValidIndex(Notify.TrackIndex))
3924           Вызывает NotifyAnimTracks[Notify.TrackIndex]->Update()
```

<a id="sym-1071771"></a>

## SAnimNotifyPanel::OnNotifyTrackScrolled

Source/Editor/Persona/Private/SAnimNotifyPanel.cpp, строка 3932 · function

```
void SAnimNotifyPanel::OnNotifyTrackScrolled(float InScrollOffsetFraction)
```

AST · строки 3932–3943

```
3934 Объявляет — float Ratio = (ViewInputMax.Get() - ViewInputMin.Get()) / Sequence->GetPlayLength();
3935 Объявляет — float MaxOffset = (Ratio < 1.0f) ? 1.0f - Ratio : 0.0f;
3936 Записывает в InScrollOffsetFraction значение FMath::Clamp(InScrollOffsetFraction, 0.0f, MaxOffset)
3939 Объявляет — float NewMin = InScrollOffsetFraction * Sequence->GetPlayLength();
3940 Объявляет — float NewMax = (InScrollOffsetFraction + Ratio) * Sequence->GetPlayLength();
3942 Вызывает InputViewRangeChanged(NewMin, NewMax)
```

<a id="sym-1071772"></a>

## SAnimNotifyPanel::InputViewRangeChanged

Source/Editor/Persona/Private/SAnimNotifyPanel.cpp, строка 3945 · function

```
void SAnimNotifyPanel::InputViewRangeChanged(float ViewMin,float ViewMax)
```

AST · строки 3945–3955

```
3947 Объявляет — float Ratio = (ViewMax - ViewMin) / Sequence->GetPlayLength();
3948 Объявляет — float OffsetFraction = ViewMin / Sequence->GetPlayLength();
3949 Если (NotifyTrackScrollBar.IsValid())
3951   Вызывает NotifyTrackScrollBar->SetState(OffsetFraction, Ratio)
3954 Вызывает SAnimTrackPanel::InputViewRangeChanged(ViewMin, ViewMax)
```

<a id="sym-1071773"></a>

## SAnimNotifyPanel::HandleObjectsSelected

Source/Editor/Persona/Private/SAnimNotifyPanel.cpp, строка 3957 · function

```
void SAnimNotifyPanel::HandleObjectsSelected(const TArray<UObject * > & InObjects)
```

AST · строки 3957–3963

```
3959 Если (!bIsSelecting)
3961   Вызывает DeselectAllNotifies()
```

<a id="sym-1071774"></a>

## FNotifyMarqueeOperation::FNotifyMarqueeOperation

Source/Editor/Persona/Private/SAnimNotifyPanel.h, строка 71 · function

```
FNotifyMarqueeOperation::FNotifyMarqueeOperation()
```

AST · строки 71–75

```
72 Инициализирует — : Operation(Add) , bActive(false)
74 Пустое тело функции.
```

<a id="sym-1071775"></a>

## FNotifyMarqueeOperation::IsValid

Source/Editor/Persona/Private/SAnimNotifyPanel.h, строка 87 · function

```
bool FNotifyMarqueeOperation::IsValid() const
```

AST · строки 87–90

```
89 Возвращает Rect.IsValid() && bActive
```

<a id="sym-1071776"></a>

## FNotifyMarqueeOperation::Start

Source/Editor/Persona/Private/SAnimNotifyPanel.h, строка 92 · function

```
void FNotifyMarqueeOperation::Start(const FVector2D & InStartLocation,FNotifyMarqueeOperation::Type InOperationType,TArray<TSharedPtr<SAnimNotifyNode>> & InOriginalSelection)
```

AST · строки 92–97

```
94 Записывает в Rect значение FMarqueeRect(InStartLocation)
95 Записывает в Operation значение InOperationType
96 Записывает в OriginalSelection значение InOriginalSelection
```

<a id="sym-1071777"></a>

## FNotifyMarqueeOperation::End

Source/Editor/Persona/Private/SAnimNotifyPanel.h, строка 99 · function

```
void FNotifyMarqueeOperation::End()
```

AST · строки 99–102

```
101 Записывает в Rect значение FMarqueeRect()
```

<a id="sym-1071778"></a>

## FNotifyMarqueeOperation::OperationTypeFromMouseEvent

Source/Editor/Persona/Private/SAnimNotifyPanel.h, строка 106 · function

```
FNotifyMarqueeOperation::Type FNotifyMarqueeOperation::OperationTypeFromMouseEvent(const FPointerEvent & MouseEvent)
```

AST · строки 106–120

```
108 Если (MouseEvent.IsControlDown())
110   Возвращает FNotifyMarqueeOperation::Remove
112 Иначе
112   Если (MouseEvent.IsShiftDown())
114     Возвращает FNotifyMarqueeOperation::Add
116   Иначе
118     Возвращает FNotifyMarqueeOperation::Replace
```

<a id="sym-1071779"></a>

## FAnimNotifyPanelCommands::FAnimNotifyPanelCommands

Source/Editor/Persona/Private/SAnimNotifyPanel.h, строка 142 · function

```
FAnimNotifyPanelCommands::FAnimNotifyPanelCommands()
```

AST · строки 142–146

```
143 Инициализирует — : TCommands<FAnimNotifyPanelCommands>("AnimNotifyPanel", NSLOCTEXT("Contexts", "AnimNotifyPanel", "Anim Notify Panel"), NAME_None, FAppStyle::GetAppStyleSetName())
144 Пустое тело функции.
```

<a id="sym-1071780"></a>

## FAnimNotifyPanelCommands::RegisterCommands

Source/Editor/Persona/Private/SAnimNotifyPanel.h, строка 156 · prototype

```
void FAnimNotifyPanelCommands::RegisterCommands()
```

[Разбор связанной реализации](symbols-1072.md#sym-1071723)

<a id="sym-1071781"></a>

## SAnimNotifyPanel::SLATE_BEGIN_ARGS

Source/Editor/Persona/Private/SAnimNotifyPanel.h, строка 164 · function

```
SAnimNotifyPanel::SLATE_BEGIN_ARGS(SAnimNotifyPanel)
```

AST · строки 164–175

```
165 Инициализирует — : _Sequence() , _CurrentPosition() , _ViewInputMin() , _ViewInputMax() , _InputMin() , _InputMax() , _OnSetInputViewRange() , _OnSelectionChanged() , _OnGetScrubValue() , _OnRequestRefreshOffsets()
175 Пустое тело функции.
```

<a id="sym-1071782"></a>

## SAnimNotifyPanel::SLATE_ARGUMENT

Source/Editor/Persona/Private/SAnimNotifyPanel.h, строка 177 · prototype

```
SAnimNotifyPanel::SLATE_ARGUMENT(class UAnimSequenceBase *,Sequence)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-1071783"></a>

## SAnimNotifyPanel::~SAnimNotifyPanel

Source/Editor/Persona/Private/SAnimNotifyPanel.h, строка 198 · prototype

```
SAnimNotifyPanel::~SAnimNotifyPanel()
```

[Разбор связанной реализации](symbols-1072.md#sym-1071725)

<a id="sym-1071784"></a>

## SAnimNotifyPanel::SetSequence

Source/Editor/Persona/Private/SAnimNotifyPanel.h, строка 200 · prototype

```
void SAnimNotifyPanel::SetSequence(class UAnimSequenceBase * InSequence)
```

[Разбор связанной реализации](symbols-1072.md#sym-1071747)

<a id="sym-1071785"></a>

## SAnimNotifyPanel::GetNewTrackName

Source/Editor/Persona/Private/SAnimNotifyPanel.h, строка 203 · prototype

```
FName SAnimNotifyPanel::GetNewTrackName() const
```

[Разбор связанной реализации](symbols-1072.md#sym-1071726)

Комментарий исходника

```
Generate a new track name (smallest integer number that isn't currently used)
```

<a id="sym-1071786"></a>

## SAnimNotifyPanel::AddTrack

Source/Editor/Persona/Private/SAnimNotifyPanel.h, строка 205 · prototype

```
FReply SAnimNotifyPanel::AddTrack()
```

[Разбор связанной реализации](symbols-1072.md#sym-1071728)

<a id="sym-1071787"></a>

## SAnimNotifyPanel::InsertTrack

Source/Editor/Persona/Private/SAnimNotifyPanel.h, строка 206 · prototype

```
FReply SAnimNotifyPanel::InsertTrack(int32 TrackIndexToInsert)
```

[Разбор связанной реализации](symbols-1072.md#sym-1071727)

<a id="sym-1071788"></a>

## SAnimNotifyPanel::DeleteTrack

Source/Editor/Persona/Private/SAnimNotifyPanel.h, строка 207 · prototype

```
FReply SAnimNotifyPanel::DeleteTrack(int32 TrackIndexToDelete)
```

[Разбор связанной реализации](symbols-1072.md#sym-1071729)

<a id="sym-1071789"></a>

## SAnimNotifyPanel::CanDeleteTrack

Source/Editor/Persona/Private/SAnimNotifyPanel.h, строка 208 · prototype

```
bool SAnimNotifyPanel::CanDeleteTrack(int32 TrackIndexToDelete)
```

[Разбор связанной реализации](symbols-1072.md#sym-1071730)

<a id="sym-1071790"></a>

## SAnimNotifyPanel::OnCommitTrackName

Source/Editor/Persona/Private/SAnimNotifyPanel.h, строка 211 · prototype

```
void SAnimNotifyPanel::OnCommitTrackName(const FText & InText,ETextCommit::Type CommitInfo,int32 TrackIndexToName)
```

[Разбор связанной реализации](symbols-1072.md#sym-1071731)

Комментарий исходника

```
Handler function for renaming a notify track
```

<a id="sym-1071791"></a>

## SAnimNotifyPanel::RequestUpdate

Source/Editor/Persona/Private/SAnimNotifyPanel.h, строка 214 · prototype

```
void SAnimNotifyPanel::RequestUpdate()
```

[Разбор связанной реализации](symbols-1072.md#sym-1071733)

Комментарий исходника

```
Request a deferred Update call
```

<a id="sym-1071792"></a>

## SAnimNotifyPanel::Update

Source/Editor/Persona/Private/SAnimNotifyPanel.h, строка 216 · prototype

```
void SAnimNotifyPanel::Update()
```

[Разбор связанной реализации](symbols-1072.md#sym-1071732)

<a id="sym-1071793"></a>

## SAnimNotifyPanel::CalculateDraggedNodePos

Source/Editor/Persona/Private/SAnimNotifyPanel.h, строка 219 · prototype

```
float SAnimNotifyPanel::CalculateDraggedNodePos() const
```

[Разбор связанной реализации](symbols-1072.md#sym-1071738)

Комментарий исходника

```
Returns the position of the notify node currently being dragged. Returns -1 if no node is being dragged
```

<a id="sym-1071794"></a>

## SAnimNotifyPanel::OnNotifyNodeDragStarted

Source/Editor/Persona/Private/SAnimNotifyPanel.h, строка 222 · prototype

```
FReply SAnimNotifyPanel::OnNotifyNodeDragStarted(TArray<TSharedPtr<SAnimNotifyNode>> NotifyNodes,TSharedRef<SWidget> Decorator,const FVector2D & ScreenCursorPos,const FVector2D & ScreenNodePosition,const bool bDragOnMarker)
```

[Разбор связанной реализации](symbols-1072.md#sym-1071739)

Комментарий исходника

```
Handler for when a notify node drag has been initiated
```

<a id="sym-1071795"></a>

## SAnimNotifyPanel::GetSequenceLength

Source/Editor/Persona/Private/SAnimNotifyPanel.h, строка 224 · prototype

```
float SAnimNotifyPanel::GetSequenceLength() const
```

[Разбор связанной реализации](symbols-1072.md#sym-1071740)

<a id="sym-1071796"></a>

## SAnimNotifyPanel::CutSelectedNodesToClipboard

Source/Editor/Persona/Private/SAnimNotifyPanel.h, строка 226 · prototype

```
void SAnimNotifyPanel::CutSelectedNodesToClipboard()
```

[Разбор связанной реализации](symbols-1072.md#sym-1071741)

<a id="sym-1071797"></a>

## SAnimNotifyPanel::CopySelectedNodesToClipboard

Source/Editor/Persona/Private/SAnimNotifyPanel.h, строка 228 · prototype

```
void SAnimNotifyPanel::CopySelectedNodesToClipboard() const
```

[Разбор связанной реализации](symbols-1072.md#sym-1071750)

<a id="sym-1071798"></a>

## SAnimNotifyPanel::OnPasteNodes

Source/Editor/Persona/Private/SAnimNotifyPanel.h, строка 229 · prototype

```
void SAnimNotifyPanel::OnPasteNodes(SAnimNotifyTrack * RequestTrack,float ClickTime,ENotifyPasteMode::Type PasteMode,ENotifyPasteMultipleMode::Type MultiplePasteType)
```

[Разбор связанной реализации](symbols-1072.md#sym-1071756)

<a id="sym-1071799"></a>

## SAnimNotifyPanel::OnKeyDown

Source/Editor/Persona/Private/SAnimNotifyPanel.h, строка 232 · prototype

```
FReply SAnimNotifyPanel::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

[Разбор связанной реализации](symbols-1072.md#sym-1071758)

Комментарий исходника

```
SWidget Interface
```

<a id="sym-1071800"></a>

## SAnimNotifyPanel::OnMouseButtonDown

Source/Editor/Persona/Private/SAnimNotifyPanel.h, строка 233 · prototype

```
FReply SAnimNotifyPanel::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1072.md#sym-1071759)

<a id="sym-1071801"></a>

## SAnimNotifyPanel::OnMouseButtonUp

Source/Editor/Persona/Private/SAnimNotifyPanel.h, строка 234 · prototype

```
FReply SAnimNotifyPanel::OnMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1072.md#sym-1071760)

<a id="sym-1071802"></a>

## SAnimNotifyPanel::OnMouseMove

Source/Editor/Persona/Private/SAnimNotifyPanel.h, строка 235 · prototype

```
FReply SAnimNotifyPanel::OnMouseMove(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1072.md#sym-1071761)

<a id="sym-1071803"></a>

## SAnimNotifyPanel::OnDragDetected

Source/Editor/Persona/Private/SAnimNotifyPanel.h, строка 236 · prototype

```
FReply SAnimNotifyPanel::OnDragDetected(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1072.md#sym-1071765)

<a id="sym-1071804"></a>

## SAnimNotifyPanel::OnFocusLost

Source/Editor/Persona/Private/SAnimNotifyPanel.h, строка 237 · prototype

```
void SAnimNotifyPanel::OnFocusLost(const FFocusEvent & InFocusEvent)
```

[Разбор связанной реализации](symbols-1072.md#sym-1071766)

<a id="sym-1071805"></a>

## SAnimNotifyPanel::OnPaint

Source/Editor/Persona/Private/SAnimNotifyPanel.h, строка 238 · prototype

```
int32 SAnimNotifyPanel::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

[Разбор связанной реализации](symbols-1072.md#sym-1071762)

<a id="sym-1071806"></a>

## SAnimNotifyPanel::Tick

Source/Editor/Persona/Private/SAnimNotifyPanel.h, строка 239 · prototype

```
void SAnimNotifyPanel::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-1072.md#sym-1071763)

<a id="sym-1071807"></a>

## SAnimNotifyPanel::RefreshMarqueeSelectedNodes

Source/Editor/Persona/Private/SAnimNotifyPanel.h, строка 242 · prototype

```
void SAnimNotifyPanel::RefreshMarqueeSelectedNodes(const FGeometry & PanelGeo)
```

[Разбор связанной реализации](symbols-1072.md#sym-1071764)

<a id="sym-1071808"></a>

## SAnimNotifyPanel::OnNotifyObjectChanged

Source/Editor/Persona/Private/SAnimNotifyPanel.h, строка 244 · prototype

```
void SAnimNotifyPanel::OnNotifyObjectChanged(UObject * EditorBaseObj,bool bRebuild)
```

[Разбор связанной реализации](symbols-1072.md#sym-1071770)

<a id="sym-1071809"></a>

## SAnimNotifyPanel::IsNotifySelectionValidForReplacement

Source/Editor/Persona/Private/SAnimNotifyPanel.h, строка 247 · prototype

```
bool SAnimNotifyPanel::IsNotifySelectionValidForReplacement()
```

[Разбор связанной реализации](symbols-1072.md#sym-1071752)

Комментарий исходника

```
Check to make sure the current AnimNotify selection is a valid selection for replacing (i.e., AnimNotifies and AnimNotifyStates aren't mixed together in the selection)
```

<a id="sym-1071810"></a>

## SAnimNotifyPanel::OnReplaceSelectedWithNotify

Source/Editor/Persona/Private/SAnimNotifyPanel.h, строка 250 · prototype

```
void SAnimNotifyPanel::OnReplaceSelectedWithNotify(FString NewNotifyName,UClass * NewNotifyClass)
```

[Разбор связанной реализации](symbols-1072.md#sym-1071753)

Комментарий исходника

```
Handler for replacing with notify
```

<a id="sym-1071811"></a>

## SAnimNotifyPanel::OnReplaceSelectedWithNotifyBlueprint

Source/Editor/Persona/Private/SAnimNotifyPanel.h, строка 253 · prototype

```
void SAnimNotifyPanel::OnReplaceSelectedWithNotifyBlueprint(FString NewBlueprintNotifyName,FString NewBlueprintNotifyClass)
```

[Разбор связанной реализации](symbols-1072.md#sym-1071754)

Комментарий исходника

```
Handler for replacing with notify blueprint
```

<a id="sym-1071812"></a>

## SAnimNotifyPanel::OnReplaceSelectedWithSyncMarker

Source/Editor/Persona/Private/SAnimNotifyPanel.h, строка 256 · prototype

```
void SAnimNotifyPanel::OnReplaceSelectedWithSyncMarker(FString NewBlueprintNotifyName)
```

[Разбор связанной реализации](symbols-1072.md#sym-1071755)

Комментарий исходника

```
Handler for replacing with sync marker
```

<a id="sym-1071813"></a>

## SAnimNotifyPanel::HandleObjectsSelected

Source/Editor/Persona/Private/SAnimNotifyPanel.h, строка 258 · prototype

```
void SAnimNotifyPanel::HandleObjectsSelected(const TArray<UObject * > & InObjects)
```

[Разбор связанной реализации](symbols-1072.md#sym-1071773)

<a id="sym-1071814"></a>

## SAnimNotifyPanel::GetCommandList

Source/Editor/Persona/Private/SAnimNotifyPanel.h, строка 260 · function

```
TSharedRef<FUICommandList> SAnimNotifyPanel::GetCommandList() const
```

Возвращает результат CommandList.ToSharedRef без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 260–260

```
260 Возвращает CommandList.ToSharedRef()
```

<a id="sym-1071815"></a>

## SAnimNotifyPanel::RequestRefresh

Source/Editor/Persona/Private/SAnimNotifyPanel.h, строка 291 · prototype

```
void SAnimNotifyPanel::RequestRefresh()
```

[Разбор связанной реализации](symbols-1072.md#sym-1071734)

Комментарий исходника

```
Request a deferred RefreshNotifyTracks call
```

<a id="sym-1071816"></a>

## SAnimNotifyPanel::RefreshNotifyTracks

Source/Editor/Persona/Private/SAnimNotifyPanel.h, строка 295 · prototype

```
void SAnimNotifyPanel::RefreshNotifyTracks()
```

[Разбор связанной реализации](symbols-1072.md#sym-1071737)

Комментарий исходника

```
this just refresh notify tracks - UI purpose only
do not call this from here. This gets called by asset.
```

<a id="sym-1071817"></a>

## SAnimNotifyPanel::PostUndo

Source/Editor/Persona/Private/SAnimNotifyPanel.h, строка 298 · prototype

```
void SAnimNotifyPanel::PostUndo(bool bSuccess)
```

[Разбор связанной реализации](symbols-1072.md#sym-1071742)

Комментарий исходника

```
FEditorUndoClient interface
```

<a id="sym-1071818"></a>

## SAnimNotifyPanel::PostRedo

Source/Editor/Persona/Private/SAnimNotifyPanel.h, строка 299 · prototype

```
void SAnimNotifyPanel::PostRedo(bool bSuccess)
```

[Разбор связанной реализации](symbols-1072.md#sym-1071743)

<a id="sym-1071819"></a>

## SAnimNotifyPanel::OnDeletePressed

Source/Editor/Persona/Private/SAnimNotifyPanel.h, строка 302 · prototype

```
void SAnimNotifyPanel::OnDeletePressed()
```

[Разбор связанной реализации](symbols-1072.md#sym-1071744)

Комментарий исходника

```
Handler for delete command
```

<a id="sym-1071820"></a>

## SAnimNotifyPanel::DeleteSelectedNodeObjects

Source/Editor/Persona/Private/SAnimNotifyPanel.h, строка 305 · prototype

```
void SAnimNotifyPanel::DeleteSelectedNodeObjects()
```

[Разбор связанной реализации](symbols-1072.md#sym-1071745)

Комментарий исходника

```
Deletes all currently selected notifies in the panel
```

<a id="sym-1071821"></a>

## SAnimNotifyPanel::SupportsKeyboardFocus

Source/Editor/Persona/Private/SAnimNotifyPanel.h, строка 308 · function

```
bool SAnimNotifyPanel::SupportsKeyboardFocus() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 308–311

```
310 Возвращает true
```

<a id="sym-1071822"></a>

## SAnimNotifyPanel::OnTrackSelectionChanged

Source/Editor/Persona/Private/SAnimNotifyPanel.h, строка 314 · prototype

```
void SAnimNotifyPanel::OnTrackSelectionChanged()
```

[Разбор связанной реализации](symbols-1072.md#sym-1071748)

Комментарий исходника

```
Called when a track changes it's selection; iterates all tracks collecting selected items
```

<a id="sym-1071823"></a>

## SAnimNotifyPanel::DeselectAllNotifies

Source/Editor/Persona/Private/SAnimNotifyPanel.h, строка 317 · prototype

```
void SAnimNotifyPanel::DeselectAllNotifies()
```

[Разбор связанной реализации](symbols-1072.md#sym-1071749)

Комментарий исходника

```
Called to deselect all notifies across all tracks
```

<a id="sym-1071824"></a>

## SAnimNotifyPanel::BindCommands

Source/Editor/Persona/Private/SAnimNotifyPanel.h, строка 320 · prototype

```
void SAnimNotifyPanel::BindCommands()
```

[Разбор связанной реализации](symbols-1072.md#sym-1071757)

Комментарий исходника

```
Binds the UI commands for this widget to delegates
```

<a id="sym-1071825"></a>

## SAnimNotifyPanel::PopulateNotifyBlueprintClasses

Source/Editor/Persona/Private/SAnimNotifyPanel.h, строка 326 · prototype

```
void SAnimNotifyPanel::PopulateNotifyBlueprintClasses(TArray<FString> & InOutAllowedClasses)
```

[Разбор связанной реализации](symbols-1072.md#sym-1071767)

Комментарий исходника

```
Populates the given class array with all classes deriving from those originally present
@param InAssetsToSearch Assets to search to detect child classes
@param InOutAllowedClassNames Classes to allow, this will be expanded to cover all derived classes of those originally present
```

<a id="sym-1071826"></a>

## SAnimNotifyPanel::OnGetNotifyBlueprintData

Source/Editor/Persona/Private/SAnimNotifyPanel.h, строка 332 · prototype

```
void SAnimNotifyPanel::OnGetNotifyBlueprintData(TArray<FAssetData> & OutNotifyData,TArray<FString> * InOutAllowedClassNames)
```

[Разбор связанной реализации](symbols-1072.md#sym-1071768)

Комментарий исходника

```
Find blueprints matching allowed classes and all derived blueprints 
@param OutNotifyData Asset data matching allowed classes and their children
@param InOutAllowedClassNames Classes to allow, this will be expanded to cover all derived classes of those originally present
```

<a id="sym-1071827"></a>

## SAnimNotifyPanel::OnGetNativeNotifyData

Source/Editor/Persona/Private/SAnimNotifyPanel.h, строка 340 · prototype

```
void SAnimNotifyPanel::OnGetNativeNotifyData(TArray<UClass * > & OutClasses,UClass * NotifyOutermost,TArray<FString> * OutAllowedBlueprintClassNames)
```

[Разбор связанной реализации](symbols-1072.md#sym-1071769)

Комментарий исходника

```
Find classes that inherit from NotifyOutermost and add correctly formatted class name to OutAllowedBlueprintClassNames
 to allow us to find blueprints inherited from those types without loading the blueprints.
@param OutClasses Array of classes that inherit from NotifyOutermost
@param NotifyOutermost Outermost notify class to detect children of
@param OutAllowedBlueprintClassNames list of class names to add the native class names to
```

<a id="sym-1071828"></a>

## SAnimNotifyPanel::OnNotifyTrackScrolled

Source/Editor/Persona/Private/SAnimNotifyPanel.h, строка 342 · prototype

```
void SAnimNotifyPanel::OnNotifyTrackScrolled(float InScrollOffsetFraction)
```

[Разбор связанной реализации](symbols-1072.md#sym-1071771)

<a id="sym-1071829"></a>

## SAnimNotifyPanel::InputViewRangeChanged

Source/Editor/Persona/Private/SAnimNotifyPanel.h, строка 344 · prototype

```
void SAnimNotifyPanel::InputViewRangeChanged(float ViewMin,float ViewMax)
```

[Разбор связанной реализации](symbols-1072.md#sym-1071772)

<a id="sym-1071830"></a>

## SAnimPlusMinusSlider::SLATE_BEGIN_ARGS

Source/Editor/Persona/Private/SAnimPlusMinusSlider.h, строка 21 · function

```
SAnimPlusMinusSlider::SLATE_BEGIN_ARGS(SAnimPlusMinusSlider)
```

AST · строки 21–23

```
22 Инициализирует — : _ExtraWidget()
23 Пустое тело функции.
```

<a id="sym-1071831"></a>

## SAnimPlusMinusSlider::SLATE_ARGUMENT

Source/Editor/Persona/Private/SAnimPlusMinusSlider.h, строка 26 · function

```
SAnimPlusMinusSlider::SLATE_ARGUMENT(FText,Label)
```

Границы Ctags · строки 26–120

```
52 Объявляет — TSharedPtr<SHorizontalBox> SliderSlot;
54 Операция — this->ChildSlot [ SNew( SVerticalBox ) +SVerticalBox::Slot() .AutoHeight() .Padding( FMargin(0.0f, 2.0f, 70.0f, 2.0f) ) .HAlign( HAlign_Left ) [ SNew( STextBlock ) .Text( InArgs._Label ) .Font( FAppStyle::GetFontStyle( TEXT( "MenuItem.Font" ) ) ) ] +SVerticalBox::Slot() .AutoHeight() .Padding( FMargin(0.0f, 4.0f) ) [ SAssignNew(SliderSlot, SHorizontalBox ) +SHorizontalBox::Slot() .AutoWidth() .Padding( FMargin(0.0f, 0.0f, 1.0f, 0.0f) ) [ // '-' Button SNew(SButton) .Text(NSLOCTEXT("AnimationPlusMinusSlider", "Subtract", "-")) .TextStyle( FAppStyle::Get(), "ContentBrowser.NoneButtonText") .ButtonStyle( FAppStyle::Get(), "NoBorder" ) .OnClicked( InArgs._OnMinusClicked ) .ToolTipText( InArgs._MinusTooltip ) ] +SHorizontalBox::Slot() .FillWidth(1.0f) .Padding( FMargin(0.0f, 2.0f) ) [ //Slider control SNew(SSlider) .Value( InArgs._SliderValue ) .OnValueChanged( InArgs._OnSliderValueChanged ) .ToolTipText( InArgs._SliderTooltip ) ] +SHorizontalBox::Slot() .AutoWidth() .Padding( FMargin(1.0f, 0.0f, 0.0f, 0.0f) ) [ // '+' Button SNew(SButton) .Text(NSLOCTEXT("AnimationPlusMinusSlider", "Add", "+")) .TextStyle( FAppStyle::Get(), "ContentBrowser.NoneButtonText" ) .ButtonStyle( FAppStyle::Get(), "NoBorder" ) .OnClicked( InArgs._OnPlusClicked ) .ToolTipText( InArgs._PlusTooltip ) ] ] ]
111 Если (InArgs._ExtraWidget.IsValid())
113   Операция — SliderSlot->AddSlot() .AutoWidth() .Padding( 5.0f, 6.0f, 0.0f, 2.0f) [ InArgs._ExtraWidget->AsShared() ]
```

<a id="sym-1071832"></a>

## SAnimSegmentsPanel::Construct

Source/Editor/Persona/Private/SAnimSegmentsPanel.cpp, строка 29 · function

```
void SAnimSegmentsPanel::Construct(const FArguments & InArgs)
```

AST · строки 29–159

```
31 Записывает в bDragging значение false
32 Объявляет — const int32 NumTracks = 2;
34 Записывает в AnimTrack значение InArgs._AnimTrack
35 Записывает в SlotName значение InArgs._SlotName
36 Записывает в ViewInputMin значение InArgs._ViewInputMin
37 Записывает в ViewInputMax значение InArgs._ViewInputMax
39 Записывает в OnAnimSegmentNodeClickedDelegate значение InArgs._OnAnimSegmentNodeClicked
40 Записывает в OnAnimSegmentNodeDoubleClickedDelegate значение InArgs._OnAnimSegmentNodeDoubleClicked
41 Записывает в OnPreAnimUpdateDelegate значение InArgs._OnPreAnimUpdate
42 Записывает в OnPostAnimUpdateDelegate значение InArgs._OnPostAnimUpdate
43 Записывает в OnAnimSegmentRemovedDelegate значение InArgs._OnAnimSegmentRemoved
44 Записывает в OnAnimReplaceMapping значение InArgs._OnAnimReplaceMapping
45 Записывает в OnDiffFromParentAsset значение InArgs._OnDiffFromParentAsset
46 Записывает в OnGetNodeColor значение InArgs._OnGetNodeColor
47 Записывает в OnIsAnimAssetValid значение InArgs._OnIsAnimAssetValid
49 Записывает в bChildAnimMontage значение InArgs._bChildAnimMontage
52 Вызывает FAnimSegmentsPanelCommands::Register()
53 Вызывает BindCommands()
56 Вызывает TrackWidgets.Empty()
59 Объявляет — TArray<TSharedPtr<STrackNode>> AnimNodes;
61 Объявляет — FLinearColor SelectedColor = FAppStyle::GetSlateColor("SelectionColor").GetSpecifiedColor();
63 Объявляет — TSharedPtr<SVerticalBox> AnimSegmentTracks;
65 Операция — ChildSlot [ SAssignNew(AnimSegmentTracks, SVerticalBox) ]
70 Цикл — for (int32 TrackIdx=0; TrackIdx < NumTracks; TrackIdx++)
72   Объявляет — TSharedPtr<STrack> AnimSegmentTrack;
74   Если (bChildAnimMontage)
76     Операция — AnimSegmentTracks->AddSlot() .AutoHeight() .VAlign(VAlign_Center) .Padding(0.0f) [ SAssignNew(AnimSegmentTrack, STrack) .ViewInputMin(ViewInputMin) .ViewInputMax(ViewInputMax) .TrackMaxValue(InArgs._TrackMaxValue) .TrackNumDiscreteValues(InArgs._TrackNumDiscreteValues) .OnTrackRightClickContextMenu(InArgs._OnTrackRightClickContextMenu) .OnTrackDragDrop(this, &SAnimSegmentsPanel::OnTrackDragDrop) .OnAssetDragDrop(this, &SAnimSegmentsPanel::OnAssetDragDrop) ]
91   Иначе
93     Операция — AnimSegmentTracks->AddSlot() .AutoHeight() .VAlign(VAlign_Center) .Padding(0.0f) [ SAssignNew(AnimSegmentTrack, STrack) .ViewInputMin(ViewInputMin) .ViewInputMax(ViewInputMax) .TrackMaxValue(InArgs._TrackMaxValue) //section stuff .OnBarDrag(InArgs._OnBarDrag) .OnBarDrop(InArgs._OnBarDrop) .OnBarClicked(InArgs._OnBarClicked) .DraggableBars(InArgs._DraggableBars) .DraggableBarSnapPositions(InArgs._DraggableBarSnapPositions) .TrackNumDiscreteValues(InArgs._TrackNumDiscreteValues) .OnTrackRightClickContextMenu(InArgs._OnTrackRightClickContextMenu) .OnTrackDragDrop(this, &SAnimSegmentsPanel::OnTrackDragDrop) .OnAssetDragDrop(this, &SAnimSegmentsPanel::OnAssetDragDrop) ]
115   Вызывает TrackWidgets.Add(AnimSegmentTrack)
119 Цикл — for ( int32 SegmentIdx=0; SegmentIdx < AnimTrack->AnimSegments.Num(); SegmentIdx++ )
121   Если (bChildAnimMontage)
123     Вызывает TrackWidgets[SegmentIdx % TrackWidgets.Num()]->AddTrackNode( SNew(STrackNode) .ViewInputMax(this->ViewInputMax) .ViewInputMin(this->ViewInputMin) .NodeColor(this, &SAnimSegmentsPanel::GetNodeColor, SegmentIdx) .SelectedNodeColor(SelectedColor) .DataLength(this, &SAnimSegmentsPanel::GetSegmentLength, SegmentIdx) .DataStartPos(this, &SAnimSegmentsPanel::GetSegmentStartPos, SegmentIdx) .NodeName(this, &SAnimSegmentsPanel::GetAnimSegmentName, SegmentIdx) .ToolTipText(this, &SAnimSegmentsPanel::GetAnimSegmentDetailedInfo, SegmentIdx) .OnTrackNodeDropped(this, &SAnimSegmentsPanel::OnSegmentDropped, SegmentIdx) .OnNodeRightClickContextMenu(this, &SAnimSegmentsPanel::SummonSegmentNodeContextMenu, SegmentIdx) .NodeSelectionSet(InArgs._NodeSelectionSet) )
138   Иначе
140     Вызывает TrackWidgets[SegmentIdx % TrackWidgets.Num()]->AddTrackNode( SNew(STrackNode) .ViewInputMax(this->ViewInputMax) .ViewInputMin(this->ViewInputMin) .NodeColor(this, &SAnimSegmentsPanel::GetNodeColor, SegmentIdx) .SelectedNodeColor(SelectedColor) .DataLength(this, &SAnimSegmentsPanel::GetSegmentLength, SegmentIdx) .DataStartPos(this, &SAnimSegmentsPanel::GetSegmentStartPos, SegmentIdx) .NodeName(this, &SAnimSegmentsPanel::GetAnimSegmentName, SegmentIdx) .ToolTipText(this, &SAnimSegmentsPanel::GetAnimSegmentDetailedInfo, SegmentIdx) .OnTrackNodeDragged(this, &SAnimSegmentsPanel::SetSegmentStartPos, SegmentIdx) .OnTrackNodeDropped(this, &SAnimSegmentsPanel::OnSegmentDropped, SegmentIdx) .OnNodeRightClickContextMenu(this, &SAnimSegmentsPanel::SummonSegmentNodeContextMenu, SegmentIdx) .OnTrackNodeClicked(this, &SAnimSegmentsPanel::OnAnimSegmentNodeClicked, SegmentIdx) .OnTrackNodeDoubleClicked(this, &SAnimSegmentsPanel::OnAnimSegmentNodeDoubleClicked, SegmentIdx) .NodeSelectionSet(InArgs._NodeSelectionSet) )
```

<a id="sym-1071833"></a>

## SAnimSegmentsPanel::ValidIndex

Source/Editor/Persona/Private/SAnimSegmentsPanel.cpp, строка 161 · function

```
bool SAnimSegmentsPanel::ValidIndex(int32 AnimSegmentIndex) const
```

AST · строки 161–164

```
163 Возвращает (AnimTrack && AnimTrack->AnimSegments.IsValidIndex(AnimSegmentIndex))
```

<a id="sym-1071834"></a>

## SAnimSegmentsPanel::GetNodeColor

Source/Editor/Persona/Private/SAnimSegmentsPanel.cpp, строка 166 · function

```
FLinearColor SAnimSegmentsPanel::GetNodeColor(int32 AnimSegmentIndex) const
```

AST · строки 166–187

```
168 Объявляет — static const FLinearColor DisabledColor(64, 64, 64);
169 Объявляет — static const FLinearColor ChildMontageColor(128, 255, 0);
171 Если (ValidIndex(AnimSegmentIndex) && AnimTrack->AnimSegments[AnimSegmentIndex].IsValid())
173   Объявляет — bool bUseModifiedChildColor = bChildAnimMontage && OnDiffFromParentAsset.IsBound() && OnDiffFromParentAsset.Execute(SlotName, AnimSegmentIndex, AnimTrack->AnimSegments[AnimSegmentIndex]);
176   Если (bUseModifiedChildColor)
178     Возвращает ChildMontageColor
180   Иначе
180     Если (OnGetNodeColor.IsBound())
182       Возвращает OnGetNodeColor.Execute(AnimTrack->AnimSegments[AnimSegmentIndex])
186 Возвращает DisabledColor
```

<a id="sym-1071835"></a>

## SAnimSegmentsPanel::GetSegmentLength

Source/Editor/Persona/Private/SAnimSegmentsPanel.cpp, строка 189 · function

```
float SAnimSegmentsPanel::GetSegmentLength(int32 AnimSegmentIndex) const
```

AST · строки 189–196

```
191 Если (ValidIndex(AnimSegmentIndex))
193   Возвращает AnimTrack->AnimSegments[AnimSegmentIndex].GetLength()
195 Возвращает 0.f
```

<a id="sym-1071836"></a>

## SAnimSegmentsPanel::GetSegmentStartPos

Source/Editor/Persona/Private/SAnimSegmentsPanel.cpp, строка 198 · function

```
float SAnimSegmentsPanel::GetSegmentStartPos(int32 AnimSegmentIndex) const
```

AST · строки 198–205

```
200 Если (ValidIndex(AnimSegmentIndex))
202   Возвращает AnimTrack->AnimSegments[AnimSegmentIndex].StartPos
204 Возвращает 0.f
```

<a id="sym-1071837"></a>

## SAnimSegmentsPanel::GetAnimSegmentName

Source/Editor/Persona/Private/SAnimSegmentsPanel.cpp, строка 207 · function

```
FString SAnimSegmentsPanel::GetAnimSegmentName(int32 AnimSegmentIndex) const
```

AST · строки 207–236

```
209 Если (ValidIndex(AnimSegmentIndex))
211   Объявляет — FString TitleLabel;
212   Если (const UAnimSequenceBase* AnimReference = AnimTrack->AnimSegments[AnimSegmentIndex].GetAnimReference())
214     Объявляет — FString AssetName = AnimReference->GetName();
215     Если (AnimTrack->AnimSegments[AnimSegmentIndex].IsValid() == false)
217       Записывает в TitleLabel значение FString::Printf(TEXT("Error : %s"), *AssetName)
219     Иначе
219       Если (bChildAnimMontage)
221         Записывает в TitleLabel значение FString::Printf(TEXT("Child : %s"), *AssetName)
223       Иначе
225         Записывает в TitleLabel значение AssetName
228   Иначе
230     Записывает в TitleLabel значение LOCTEXT("UnboundAnimSequence", "Unbound Animation Sequence").ToString()
233   Возвращает TitleLabel
235 Возвращает FString()
```

<a id="sym-1071838"></a>

## SAnimSegmentsPanel::GetAnimSegmentDetailedInfo

Source/Editor/Persona/Private/SAnimSegmentsPanel.cpp, строка 238 · function

```
FText SAnimSegmentsPanel::GetAnimSegmentDetailedInfo(int32 AnimSegmentIndex) const
```

AST · строки 238–262

```
240 Если (ValidIndex(AnimSegmentIndex))
242   Объявляет — FAnimSegment& AnimSegment = AnimTrack->AnimSegments[AnimSegmentIndex];
243   Если (const UAnimSequenceBase* AnimReference = AnimTrack->AnimSegments[AnimSegmentIndex].GetAnimReference())
245     Объявляет — static const FNumberFormattingOptions FormatOptions = FNumberFormattingOptions() .SetMinimumFractionalDigits(2) .SetMaximumFractionalDigits(2);
249     Если (AnimTrack->AnimSegments[AnimSegmentIndex].IsValid())
251       Возвращает FText::Format(LOCTEXT("AnimSegmentPanel_GetAnimSegmentDetailedInfoFmt", "{0} {1} {2}"), FText::FromString(AnimReference->GetName()), FText::AsNumber(AnimSegment.GetLength(), &FormatOptions), AnimTrack->AnimSegments[AnimSegmentIndex].IsPlayLengthOutOfDate() ? LOCTEXT("AnimSegmentPanel_GetAnimSegmentDetailedInfoFmt_Warning_PlayTimeIncorrect", "(segment length does not match animation play length)") : FText::FromString(FString()))
254     Иначе
256       Возвращает FText::Format(LOCTEXT("AnimSegmentPanel_GetAnimSegmentDetailedInfoFmt_Error_RecursiveReference", "{0} {1} - ERROR: Recursive Reference Found"), FText::FromString(AnimReference->GetName()), FText::AsNumber(AnimSegment.GetLength(), &FormatOptions))
261 Возвращает FText::GetEmpty()
```

<a id="sym-1071839"></a>

## SAnimSegmentsPanel::SetSegmentStartPos

Source/Editor/Persona/Private/SAnimSegmentsPanel.cpp, строка 264 · function

```
void SAnimSegmentsPanel::SetSegmentStartPos(float NewStartPos,int32 AnimSegmentIndex)
```

AST · строки 264–278

```
266 Если (ValidIndex(AnimSegmentIndex))
268   Если (!bDragging)
270     Объявляет — const FScopedTransaction Transaction( LOCTEXT("AnimSegmentPanel_SetSegmentStart", "Edit Segment Start Time") );
271     Вызывает OnPreAnimUpdateDelegate.ExecuteIfBound()
272     Записывает в bDragging значение true
275   Записывает в AnimTrack->AnimSegments[AnimSegmentIndex].StartPos значение NewStartPos
276   Вызывает AnimTrack->CollapseAnimSegments()
```

<a id="sym-1071840"></a>

## SAnimSegmentsPanel::OnSegmentDropped

Source/Editor/Persona/Private/SAnimSegmentsPanel.cpp, строка 280 · function

```
void SAnimSegmentsPanel::OnSegmentDropped(int32 AnimSegmentIndex)
```

AST · строки 280–287

```
282 Если (bDragging)
284   Записывает в bDragging значение false
285   Вызывает OnPostAnimUpdateDelegate.ExecuteIfBound()
```

<a id="sym-1071841"></a>

## SAnimSegmentsPanel::SummonSegmentNodeContextMenu

Source/Editor/Persona/Private/SAnimSegmentsPanel.cpp, строка 289 · function

```
void SAnimSegmentsPanel::SummonSegmentNodeContextMenu(FMenuBuilder & MenuBuilder,int32 AnimSegmentIndex)
```

AST · строки 289–326

```
291 Объявляет — FUIAction UIAction;
293 Если (bChildAnimMontage)
295   Вызывает MenuBuilder.BeginSection("AnimSegmentsLabel", LOCTEXT("Anim Segment", "Anim Segment"))
298   Вызывает UIAction.ExecuteAction.BindRaw(this, &SAnimSegmentsPanel::RevertToParent, AnimSegmentIndex)
299   Вызывает MenuBuilder.AddMenuEntry(LOCTEXT("RevertToParentSegment", "Revert To Parent"), LOCTEXT("RevertToParentSegment_ToolTip", "Revert to Parent Animation"), FSlateIcon(), UIAction)
300   Вызывает MenuBuilder.AddSubMenu(LOCTEXT("PickAnimationForTheSegment", "Replace animation with..."), LOCTEXT("PickAnimationForTheSegment_TooTip", "Replace the current animation with another animation."), FNewMenuDelegate::CreateSP(this, &SAnimSegmentsPanel::FillSubMenu, AnimSegmentIndex))
302   Вызывает MenuBuilder.AddMenuSeparator()
304   Вызывает UIAction.ExecuteAction.BindRaw(this, &SAnimSegmentsPanel::OpenAsset, AnimSegmentIndex)
305   Вызывает MenuBuilder.AddMenuEntry(LOCTEXT("OpenAssetOfSegment", "Open Asset"), LOCTEXT("OpenAssetOfSegment_ToolTip", "Open Asset"), FSlateIcon(), UIAction)
308   Вызывает MenuBuilder.EndSection()
310 Иначе
312   Вызывает MenuBuilder.BeginSection("AnimSegmentsLabel", LOCTEXT("Anim Segment", "Anim Segment"))
314   Вызывает UIAction.ExecuteAction.BindRaw(this, &SAnimSegmentsPanel::RemoveAnimSegment, AnimSegmentIndex)
315   Вызывает MenuBuilder.AddMenuEntry(LOCTEXT("DeleteSegment", "Delete Segment"), LOCTEXT("DeleteSegmentHint", "Delete Segment"), FSlateIcon(), UIAction)
317   Вызывает UIAction.ExecuteAction.BindRaw(this, &SAnimSegmentsPanel::OpenAsset, AnimSegmentIndex)
318   Вызывает MenuBuilder.AddMenuEntry(LOCTEXT("OpenAssetOfSegment", "Open Asset"), LOCTEXT("OpenAssetOfSegment_ToolTip", "Open Asset"), FSlateIcon(), UIAction)
321   Вызывает UIAction.ExecuteAction.BindRaw(this, &SAnimSegmentsPanel::ResetSegmentLength, AnimSegmentIndex)
322   Вызывает MenuBuilder.AddMenuEntry(LOCTEXT("ResetSegmentLength", "Reset Segment Length"), LOCTEXT("ResetSegment_ToolTip", "Resets Segment its StartOffset and Length to match the referenced Animation"), FSlateIcon(), UIAction)
324   Вызывает MenuBuilder.EndSection()
```

<a id="sym-1071842"></a>

## SAnimSegmentsPanel::AddAnimSegment

Source/Editor/Persona/Private/SAnimSegmentsPanel.cpp, строка 328 · function

```
void SAnimSegmentsPanel::AddAnimSegment(UAnimSequenceBase * NewSequenceBase,float NewStartPos)
```

AST · строки 328–340

```
330 Объявляет — const FScopedTransaction Transaction( LOCTEXT("AnimSegmentPanel_AddSegment", "Add Segment") );
331 Вызывает OnPreAnimUpdateDelegate.ExecuteIfBound()
333 Объявляет — FAnimSegment NewSegment;
334 Вызывает NewSegment.SetAnimReference(NewSequenceBase, true)
336 Записывает в NewSegment.StartPos значение NewStartPos
338 Вызывает AnimTrack->AnimSegments.Add(NewSegment)
339 Вызывает OnPostAnimUpdateDelegate.ExecuteIfBound()
```

<a id="sym-1071843"></a>

## SAnimSegmentsPanel::ReplaceAnimSegment

Source/Editor/Persona/Private/SAnimSegmentsPanel.cpp, строка 342 · function

```
void SAnimSegmentsPanel::ReplaceAnimSegment(int32 AnimSegmentIndex,UAnimSequenceBase * NewSequenceBase)
```

AST · строки 342–358

```
344 Объявляет — const FScopedTransaction Transaction(LOCTEXT("AnimSegmentPanel_ReplaceSegment", "Replace Segment"));
345 Если (AnimTrack->AnimSegments.IsValidIndex(AnimSegmentIndex))
347   Объявляет — UAnimSequenceBase* OldSequenceBase = AnimTrack->AnimSegments[AnimSegmentIndex].GetAnimReference();
348   Если (OldSequenceBase != NewSequenceBase)
350     Вызывает OnPreAnimUpdateDelegate.ExecuteIfBound()
351     Вызывает OnAnimReplaceMapping.ExecuteIfBound(SlotName, AnimSegmentIndex, OldSequenceBase, NewSequenceBase)
352     Вызывает OnPostAnimUpdateDelegate.ExecuteIfBound()
357 Вызывает FSlateApplication::Get().DismissAllMenus()
```

<a id="sym-1071844"></a>

## SAnimSegmentsPanel::ReplaceAnimSegment

Source/Editor/Persona/Private/SAnimSegmentsPanel.cpp, строка 360 · function

```
void SAnimSegmentsPanel::ReplaceAnimSegment(const FAssetData & NewSequenceData,int32 AnimSegmentIndex)
```

AST · строки 360–367

```
362 Объявляет — UAnimSequenceBase* NewSequenceBase = Cast<UAnimSequenceBase> (NewSequenceData.GetAsset());
363 Если (NewSequenceBase)
365   Вызывает ReplaceAnimSegment(AnimSegmentIndex, NewSequenceBase)
```

<a id="sym-1071845"></a>

## SAnimSegmentsPanel::ReplaceAnimSegment

Source/Editor/Persona/Private/SAnimSegmentsPanel.cpp, строка 369 · function

```
void SAnimSegmentsPanel::ReplaceAnimSegment(UAnimSequenceBase * NewSequenceBase,float NewStartPos)
```

AST · строки 369–373

```
371 Объявляет — int32 SegmentIdx = AnimTrack->GetSegmentIndexAtTime(NewStartPos);
372 Вызывает ReplaceAnimSegment(SegmentIdx, NewSequenceBase)
```

<a id="sym-1071846"></a>

## SAnimSegmentsPanel::IsValidToAdd

Source/Editor/Persona/Private/SAnimSegmentsPanel.cpp, строка 375 · function

```
bool SAnimSegmentsPanel::IsValidToAdd(UAnimSequenceBase * NewSequenceBase,FText * OutReason) const
```

AST · строки 375–388

```
377 Если (AnimTrack == nullptr || NewSequenceBase == nullptr)
379   Возвращает false
382 Если (!AnimTrack->IsValidToAdd(NewSequenceBase, OutReason) || (OnIsAnimAssetValid.IsBound() && !OnIsAnimAssetValid.Execute(NewSequenceBase, OutReason)))
384   Возвращает false
387 Возвращает true
```

<a id="sym-1071847"></a>

## SAnimSegmentsPanel::RemoveAnimSegment

Source/Editor/Persona/Private/SAnimSegmentsPanel.cpp, строка 390 · function

```
void SAnimSegmentsPanel::RemoveAnimSegment(int32 AnimSegmentIndex)
```

AST · строки 390–402

```
392 Если (ValidIndex(AnimSegmentIndex))
394   Объявляет — const FScopedTransaction Transaction( LOCTEXT("RemoveAnimSegmentTransaction", "Remove Segment") );
395   Вызывает OnPreAnimUpdateDelegate.ExecuteIfBound()
397   Вызывает AnimTrack->AnimSegments.RemoveAt(AnimSegmentIndex)
399   Вызывает OnAnimSegmentRemovedDelegate.ExecuteIfBound(AnimSegmentIndex)
400   Вызывает OnPostAnimUpdateDelegate.ExecuteIfBound()
```

<a id="sym-1071848"></a>

## SAnimSegmentsPanel::RevertToParent

Source/Editor/Persona/Private/SAnimSegmentsPanel.cpp, строка 404 · function

```
void SAnimSegmentsPanel::RevertToParent(int32 AnimSegmentIndex)
```

Передаёт управление ReplaceAnimSegment с аргументами AnimSegmentIndex, nullptr. Сам вызов записан как отдельная инструкция.

AST · строки 404–407

```
406 Вызывает ReplaceAnimSegment(AnimSegmentIndex, nullptr)
```

<a id="sym-1071849"></a>

## SAnimSegmentsPanel::OpenAsset

Source/Editor/Persona/Private/SAnimSegmentsPanel.cpp, строка 409 · function

```
void SAnimSegmentsPanel::OpenAsset(int32 AnimSegmentIndex)
```

AST · строки 409–418

```
411 Если (ValidIndex(AnimSegmentIndex))
413   Если (UAnimSequenceBase* Asset = AnimTrack->AnimSegments[AnimSegmentIndex].GetAnimReference())
415     Вызывает GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->OpenEditorForAsset(Asset)
```

<a id="sym-1071850"></a>

## SAnimSegmentsPanel::ResetSegmentLength

Source/Editor/Persona/Private/SAnimSegmentsPanel.cpp, строка 420 · function

```
void SAnimSegmentsPanel::ResetSegmentLength(int32 AnimSegmentIndex)
```

AST · строки 420–435

```
422 Если (ValidIndex(AnimSegmentIndex))
424   Если (UAnimSequenceBase* Asset = AnimTrack->AnimSegments[AnimSegmentIndex].GetAnimReference())
426     Объявляет — const FScopedTransaction Transaction( LOCTEXT("ResetAnimSegmentTransaction", "Reset Segment Length") );
427     Вызывает OnPreAnimUpdateDelegate.ExecuteIfBound()
429     Записывает в AnimTrack->AnimSegments[AnimSegmentIndex].AnimStartTime значение 0.f
430     Записывает в AnimTrack->AnimSegments[AnimSegmentIndex].AnimEndTime значение Asset->GetPlayLength()
432     Вызывает OnPostAnimUpdateDelegate.ExecuteIfBound()
```

<a id="sym-1071851"></a>

## SAnimSegmentsPanel::FillSubMenu

Source/Editor/Persona/Private/SAnimSegmentsPanel.cpp, строка 437 · function

```
void SAnimSegmentsPanel::FillSubMenu(FMenuBuilder & MenuBuilder,int32 AnimSegmentIndex)
```

AST · строки 437–481

```
439 Если (ValidIndex(AnimSegmentIndex))
441   Объявляет — UAnimSequenceBase* OldSequenceBase = AnimTrack->AnimSegments[AnimSegmentIndex].GetAnimReference();
443   Если (ensureAlways(OldSequenceBase))
445     Объявляет — FAssetPickerConfig AssetPickerConfig;
448     Вызывает AssetPickerConfig.Filter.ClassPaths.Add(OldSequenceBase->GetClass()->GetClassPathName())
449     Записывает в AssetPickerConfig.Filter.bRecursiveClasses значение false
450     Записывает в AssetPickerConfig.bAllowNullSelection значение false
453     Объявляет — TEnumAsByte<EAdditiveAnimationType> AdditiveType;
454     Объявляет — bool bFilterAdditive = OldSequenceBase->GetClass() == UAnimSequence::StaticClass();
455     Если (bFilterAdditive)
457       Записывает в AdditiveType значение CastChecked<UAnimSequence>(OldSequenceBase)->AdditiveAnimType
460     Записывает в AssetPickerConfig.OnShouldFilterAsset значение FOnShouldFilterAsset::CreateRaw(this, &SAnimSegmentsPanel::ShouldFilter, OldSequenceBase->GetSkeleton(), bFilterAdditive, AdditiveType)
463     Записывает в AssetPickerConfig.OnAssetSelected значение FOnAssetSelected::CreateRaw(this, &SAnimSegmentsPanel::ReplaceAnimSegment, AnimSegmentIndex)
466     Записывает в AssetPickerConfig.InitialAssetViewType значение EAssetViewType::List
468     Объявляет — FContentBrowserModule& ContentBrowserModule = FModuleManager::Get().LoadModuleChecked<FContentBrowserModule>(TEXT("ContentBrowser"));
470     Вызывает MenuBuilder.AddWidget( SNew(SBox) .MaxDesiredHeight(600.0f) [ ContentBrowserModule.Get().CreateAssetPicker(AssetPickerConfig) ], FText(), true )
```

<a id="sym-1071852"></a>

## SAnimSegmentsPanel::ShouldFilter

Source/Editor/Persona/Private/SAnimSegmentsPanel.cpp, строка 483 · function

```
bool SAnimSegmentsPanel::ShouldFilter(const FAssetData & DataToDisplay,USkeleton * InSkeleton,bool bInFilterAdditive,TEnumAsByte<EAdditiveAnimationType> InAdditiveType)
```

AST · строки 483–497

```
485 Объявляет — bool bFilter = false;
486 Если (bInFilterAdditive)
488   Объявляет — UEnum* AdditiveTypeEnum = StaticEnum<EAdditiveAnimationType>();
489   Объявляет — const FString EnumString = DataToDisplay.GetTagValueRef<FString>(GET_MEMBER_NAME_CHECKED(UAnimSequence, AdditiveAnimType));
490   Объявляет — EAdditiveAnimationType AdditiveType = (!EnumString.IsEmpty() ? (EAdditiveAnimationType)AdditiveTypeEnum->GetValueByName(*EnumString) : AAT_None);
491   Обновляет bFilter операцией |= с (AdditiveType != InAdditiveType)
494 Обновляет bFilter операцией |= с InSkeleton->ShouldFilterAsset(DataToDisplay)
496 Возвращает bFilter
```

<a id="sym-1071853"></a>

## SAnimSegmentsPanel::OnTrackDragDrop

Source/Editor/Persona/Private/SAnimSegmentsPanel.cpp, строка 499 · function

```
void SAnimSegmentsPanel::OnTrackDragDrop(TSharedPtr<FDragDropOperation> DragDropOp,float DataPos)
```

AST · строки 499–540

```
501 Если (DragDropOp.IsValid() && DragDropOp->IsOfType<FAssetDragDropOp>())
503   Объявляет — TSharedPtr<FAssetDragDropOp> AssetOp = StaticCastSharedPtr<FAssetDragDropOp>(DragDropOp);
504   Если (AssetOp->HasAssets())
506     Объявляет — bool bFailedToAdd = false;
508     Если (bChildAnimMontage)
510       Объявляет — UAnimSequenceBase* DroppedSequence = FAssetData::GetFirstAsset<UAnimSequenceBase>(AssetOp->GetAssets());
511       Если (IsValidToAdd(DroppedSequence))
513         Вызывает ReplaceAnimSegment(DroppedSequence, DataPos)
515       Иначе
517         Записывает в bFailedToAdd значение true
520     Иначе
522       Объявляет — const FScopedTransaction Transaction( LOCTEXT("AnimSegmentPanel_AddSegments", "Add Segments") );
524       Перебор — for(const FAssetData& DroppedAssetData : AssetOp->GetAssets())
526         Объявляет — UAnimSequenceBase* DroppedSequence = Cast<UAnimSequenceBase>(DroppedAssetData.GetAsset());
527         Если (IsValidToAdd(DroppedSequence))
529           Вызывает AddAnimSegment(DroppedSequence, DataPos)
530           Обновляет DataPos операцией += с DroppedSequence->GetPlayLength()
532         Иначе
534           Записывает в bFailedToAdd значение true
```

<a id="sym-1071854"></a>

## SAnimSegmentsPanel::OnAssetDragDrop

Source/Editor/Persona/Private/SAnimSegmentsPanel.cpp, строка 542 · function

```
bool SAnimSegmentsPanel::OnAssetDragDrop(TSharedPtr<FAssetDragDropOp> AssetDragDropOp)
```

AST · строки 542–567

```
544 Если (AssetDragDropOp.IsValid())
546   Если (AssetDragDropOp->HasAssets())
548     Перебор — for(const FAssetData& DroppedAssetData : AssetDragDropOp->GetAssets())
550       Объявляет — FText FailureReason;
551       Объявляет — UAnimSequenceBase* DroppedSequence = Cast<UAnimSequenceBase>(DroppedAssetData.GetAsset());
553       Объявляет — bool bInvalidAsset = false;
554       Если (!IsValidToAdd(DroppedSequence, &FailureReason))
556         Вызывает AssetDragDropOp->SetToolTip(FailureReason, FAppStyle::GetBrush(TEXT("Graph.ConnectorFeedback.Error")))
557         Возвращает false
561     Вызывает AssetDragDropOp->SetToolTip(FText(), FAppStyle::GetBrush(TEXT("Graph.ConnectorFeedback.OK")))
562     Возвращает true
566 Возвращает false
```

<a id="sym-1071855"></a>

## SAnimSegmentsPanel::OnAnimSegmentNodeClicked

Source/Editor/Persona/Private/SAnimSegmentsPanel.cpp, строка 569 · function

```
void SAnimSegmentsPanel::OnAnimSegmentNodeClicked(int32 SegmentIdx)
```

Передаёт управление OnAnimSegmentNodeClickedDelegate.ExecuteIfBound с аргументами SegmentIdx. Сам вызов записан как отдельная инструкция.

AST · строки 569–572

```
571 Вызывает OnAnimSegmentNodeClickedDelegate.ExecuteIfBound(SegmentIdx)
```

<a id="sym-1071856"></a>

## SAnimSegmentsPanel::OnAnimSegmentNodeDoubleClicked

Source/Editor/Persona/Private/SAnimSegmentsPanel.cpp, строка 574 · function

```
void SAnimSegmentsPanel::OnAnimSegmentNodeDoubleClicked(int32 SegmentIdx)
```

AST · строки 574–584

```
576 Если (OnAnimSegmentNodeDoubleClickedDelegate.IsBound())
578   Вызывает OnAnimSegmentNodeDoubleClickedDelegate.ExecuteIfBound(SegmentIdx)
580 Иначе
582   Вызывает OpenAsset(SegmentIdx)
```

<a id="sym-1071857"></a>

## SAnimSegmentsPanel::RemoveSelectedAnimSegments

Source/Editor/Persona/Private/SAnimSegmentsPanel.cpp, строка 586 · function

```
void SAnimSegmentsPanel::RemoveSelectedAnimSegments()
```

AST · строки 586–603

```
588 Объявляет — TArray<int32> SelectedNodeIndices;
589 Цикл — for(int i = 0 ; i < TrackWidgets.Num() ; ++i)
591   Объявляет — TSharedPtr<STrack> Track = TrackWidgets[i];
592   Вызывает Track->GetSelectedNodeIndices(SelectedNodeIndices)
595   Цикл — for(int32 j = SelectedNodeIndices.Num() - 1 ; j >= 0 ; --j)
599     Объявляет — int32 ModifiedIndex = i + 2 * SelectedNodeIndices[j];
600     Вызывает RemoveAnimSegment(ModifiedIndex)
```

<a id="sym-1071858"></a>

## SAnimSegmentsPanel::BindCommands

Source/Editor/Persona/Private/SAnimSegmentsPanel.cpp, строка 605 · function

```
void SAnimSegmentsPanel::BindCommands()
```

AST · строки 605–619

```
607 Вызывает check(!UICommandList.IsValid())
609 Записывает в UICommandList значение MakeShareable(new FUICommandList)
610 Объявляет — const FAnimSegmentsPanelCommands& Commands = FAnimSegmentsPanelCommands::Get();
613 Если (!bChildAnimMontage)
615   Вызывает UICommandList->MapAction( Commands.DeleteSegment, FExecuteAction::CreateSP(this, &SAnimSegmentsPanel::RemoveSelectedAnimSegments))
```

<a id="sym-1071859"></a>

## SAnimSegmentsPanel::OnKeyDown

Source/Editor/Persona/Private/SAnimSegmentsPanel.cpp, строка 621 · function

```
FReply SAnimSegmentsPanel::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

AST · строки 621–628

```
623 Если (UICommandList->ProcessCommandBindings(InKeyEvent))
625   Возвращает FReply::Handled()
627 Возвращает FReply::Unhandled()
```

<a id="sym-1071860"></a>

## FAnimSegmentsPanelCommands::RegisterCommands

Source/Editor/Persona/Private/SAnimSegmentsPanel.cpp, строка 630 · function

```
void FAnimSegmentsPanelCommands::RegisterCommands()
```

AST · строки 630–634

```
633 Вызывает UI_COMMAND(DeleteSegment, "Delete", "Deletes the selected segment", EUserInterfaceActionType::Button, FInputChord(EKeys::Platform_Delete))
```

<a id="sym-1071861"></a>

## FAnimSegmentsPanelCommands::FAnimSegmentsPanelCommands

Source/Editor/Persona/Private/SAnimSegmentsPanel.h, строка 39 · function

```
FAnimSegmentsPanelCommands::FAnimSegmentsPanelCommands()
```

AST · строки 39–43

```
40 Инициализирует — : TCommands<FAnimSegmentsPanelCommands>("AnimMontagePanel", NSLOCTEXT("Contexts", "AnimMontagePanel", "Anim Montage Panel"), NAME_None, FAppStyle::GetAppStyleSetName())
41 Пустое тело функции.
```

<a id="sym-1071862"></a>

## FAnimSegmentsPanelCommands::RegisterCommands

Source/Editor/Persona/Private/SAnimSegmentsPanel.h, строка 47 · prototype

```
void FAnimSegmentsPanelCommands::RegisterCommands()
```

[Разбор связанной реализации](symbols-1072.md#sym-1071860)

<a id="sym-1071863"></a>

## SAnimSegmentsPanel::SLATE_BEGIN_ARGS

Source/Editor/Persona/Private/SAnimSegmentsPanel.h, строка 54 · function

```
SAnimSegmentsPanel::SLATE_BEGIN_ARGS(SAnimSegmentsPanel)
```

AST · строки 54–59

```
55 Инициализирует — : _AnimTrack(NULL) , _ViewInputMin() , _ViewInputMax() , _bChildAnimMontage(false)
59 Пустое тело функции.
```

<a id="sym-1071864"></a>

## SAnimSegmentsPanel::SLATE_ARGUMENT

Source/Editor/Persona/Private/SAnimSegmentsPanel.h, строка 61 · prototype

```
SAnimSegmentsPanel::SLATE_ARGUMENT(struct FAnimTrack *,AnimTrack)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-1071865"></a>

## SAnimSegmentsPanel::SupportsKeyboardFocus

Source/Editor/Persona/Private/SAnimSegmentsPanel.h, строка 97 · function

```
bool SAnimSegmentsPanel::SupportsKeyboardFocus() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 97–97

```
97 Возвращает true
```

<a id="sym-1071866"></a>

## SAnimSegmentsPanel::OnKeyDown

Source/Editor/Persona/Private/SAnimSegmentsPanel.h, строка 100 · prototype

```
FReply SAnimSegmentsPanel::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

[Разбор связанной реализации](symbols-1072.md#sym-1071859)

Комментарий исходника

```
Key handler
```

<a id="sym-1071867"></a>

## SAnimSegmentsPanel::ValidIndex

Source/Editor/Persona/Private/SAnimSegmentsPanel.h, строка 120 · prototype

```
bool SAnimSegmentsPanel::ValidIndex(int32 AnimSegmentIndex) const
```

[Разбор связанной реализации](symbols-1072.md#sym-1071833)

<a id="sym-1071868"></a>

## SAnimSegmentsPanel::GetNodeColor

Source/Editor/Persona/Private/SAnimSegmentsPanel.h, строка 121 · prototype

```
FLinearColor SAnimSegmentsPanel::GetNodeColor(int32 AnimSegmentIndex) const
```

[Разбор связанной реализации](symbols-1072.md#sym-1071834)

<a id="sym-1071869"></a>

## SAnimSegmentsPanel::GetSegmentLength

Source/Editor/Persona/Private/SAnimSegmentsPanel.h, строка 122 · prototype

```
float SAnimSegmentsPanel::GetSegmentLength(int32 AnimSegmentIndex) const
```

[Разбор связанной реализации](symbols-1072.md#sym-1071835)

<a id="sym-1071870"></a>

## SAnimSegmentsPanel::GetSegmentStartPos

Source/Editor/Persona/Private/SAnimSegmentsPanel.h, строка 123 · prototype

```
float SAnimSegmentsPanel::GetSegmentStartPos(int32 AnimSegmentIndex) const
```

[Разбор связанной реализации](symbols-1072.md#sym-1071836)

<a id="sym-1071871"></a>

## SAnimSegmentsPanel::GetAnimSegmentName

Source/Editor/Persona/Private/SAnimSegmentsPanel.h, строка 124 · prototype

```
FString SAnimSegmentsPanel::GetAnimSegmentName(int32 AnimSegmentIndex) const
```

[Разбор связанной реализации](symbols-1072.md#sym-1071837)

<a id="sym-1071872"></a>

## SAnimSegmentsPanel::GetAnimSegmentDetailedInfo

Source/Editor/Persona/Private/SAnimSegmentsPanel.h, строка 125 · prototype

```
FText SAnimSegmentsPanel::GetAnimSegmentDetailedInfo(int32 AnimSegmentIndex) const
```

[Разбор связанной реализации](symbols-1072.md#sym-1071838)

<a id="sym-1071873"></a>

## SAnimSegmentsPanel::SetSegmentStartPos

Source/Editor/Persona/Private/SAnimSegmentsPanel.h, строка 127 · prototype

```
void SAnimSegmentsPanel::SetSegmentStartPos(float NewStartPos,int32 AnimSegmentIndex)
```

[Разбор связанной реализации](symbols-1072.md#sym-1071839)

<a id="sym-1071874"></a>

## SAnimSegmentsPanel::OnSegmentDropped

Source/Editor/Persona/Private/SAnimSegmentsPanel.h, строка 128 · prototype

```
void SAnimSegmentsPanel::OnSegmentDropped(int32 AnimSegmentIndex)
```

[Разбор связанной реализации](symbols-1072.md#sym-1071840)

<a id="sym-1071875"></a>

## SAnimSegmentsPanel::ShowSegmentInDetailsView

Source/Editor/Persona/Private/SAnimSegmentsPanel.h, строка 130 · prototype

```
void SAnimSegmentsPanel::ShowSegmentInDetailsView(int32 AnimSlotIndex,int32 AnimSegmentIndex)
```

Реализация для этой записи пока не установлена.

<a id="sym-1071876"></a>

## SAnimSegmentsPanel::SummonSegmentNodeContextMenu

Source/Editor/Persona/Private/SAnimSegmentsPanel.h, строка 132 · prototype

```
void SAnimSegmentsPanel::SummonSegmentNodeContextMenu(FMenuBuilder & MenuBuilder,int32 AnimSegmentIndex)
```

[Разбор связанной реализации](symbols-1072.md#sym-1071841)

<a id="sym-1071877"></a>

## SAnimSegmentsPanel::AddAnimSegment

Source/Editor/Persona/Private/SAnimSegmentsPanel.h, строка 134 · prototype

```
void SAnimSegmentsPanel::AddAnimSegment(UAnimSequenceBase * NewSequenceBase,float NewStartPos)
```

[Разбор связанной реализации](symbols-1072.md#sym-1071842)

<a id="sym-1071878"></a>

## SAnimSegmentsPanel::IsValidToAdd

Source/Editor/Persona/Private/SAnimSegmentsPanel.h, строка 135 · prototype

```
bool SAnimSegmentsPanel::IsValidToAdd(UAnimSequenceBase * NewSequenceBase,FText * OutReason=nullptr) const
```

[Разбор связанной реализации](symbols-1072.md#sym-1071846)

<a id="sym-1071879"></a>

## SAnimSegmentsPanel::OnTrackDragDrop

Source/Editor/Persona/Private/SAnimSegmentsPanel.h, строка 136 · prototype

```
void SAnimSegmentsPanel::OnTrackDragDrop(TSharedPtr<FDragDropOperation> DragDropOp,float DataPos)
```

[Разбор связанной реализации](symbols-1072.md#sym-1071853)

<a id="sym-1071880"></a>

## SAnimSegmentsPanel::OnAssetDragDrop

Source/Editor/Persona/Private/SAnimSegmentsPanel.h, строка 137 · prototype

```
bool SAnimSegmentsPanel::OnAssetDragDrop(TSharedPtr<FAssetDragDropOp> AssetDragDropOp)
```

[Разбор связанной реализации](symbols-1072.md#sym-1071854)

<a id="sym-1071881"></a>

## SAnimSegmentsPanel::OnAnimSegmentNodeClicked

Source/Editor/Persona/Private/SAnimSegmentsPanel.h, строка 138 · prototype

```
void SAnimSegmentsPanel::OnAnimSegmentNodeClicked(int32 SegmentIdx)
```

[Разбор связанной реализации](symbols-1072.md#sym-1071855)

<a id="sym-1071882"></a>

## SAnimSegmentsPanel::OnAnimSegmentNodeDoubleClicked

Source/Editor/Persona/Private/SAnimSegmentsPanel.h, строка 139 · prototype

```
void SAnimSegmentsPanel::OnAnimSegmentNodeDoubleClicked(int32 SegmentIdx)
```

[Разбор связанной реализации](symbols-1072.md#sym-1071856)

<a id="sym-1071883"></a>

## SAnimSegmentsPanel::ReplaceAnimSegment

Source/Editor/Persona/Private/SAnimSegmentsPanel.h, строка 142 · prototype

```
void SAnimSegmentsPanel::ReplaceAnimSegment(UAnimSequenceBase * NewSequenceBase,float NewStartPos)
```

[Разбор связанной реализации](symbols-1072.md#sym-1071845)

Комментарий исходника

```
child anim montage
```

<a id="sym-1071884"></a>

## SAnimSegmentsPanel::ReplaceAnimSegment

Source/Editor/Persona/Private/SAnimSegmentsPanel.h, строка 143 · prototype

```
void SAnimSegmentsPanel::ReplaceAnimSegment(int32 AnimSegmentIndex,UAnimSequenceBase * NewSequenceBase)
```

[Разбор связанной реализации](symbols-1072.md#sym-1071843)

<a id="sym-1071885"></a>

## SAnimSegmentsPanel::ReplaceAnimSegment

Source/Editor/Persona/Private/SAnimSegmentsPanel.h, строка 144 · prototype

```
void SAnimSegmentsPanel::ReplaceAnimSegment(const FAssetData & NewSequenceData,int32 AnimSegmentIndex)
```

[Разбор связанной реализации](symbols-1072.md#sym-1071844)

<a id="sym-1071886"></a>

## SAnimSegmentsPanel::ShouldFilter

Source/Editor/Persona/Private/SAnimSegmentsPanel.h, строка 145 · prototype

```
bool SAnimSegmentsPanel::ShouldFilter(const FAssetData & DataToDisplay,USkeleton * InSkeleton,bool bInFilterAdditive,TEnumAsByte<EAdditiveAnimationType> InAdditiveType)
```

[Разбор связанной реализации](symbols-1072.md#sym-1071852)

<a id="sym-1071887"></a>

## SAnimSegmentsPanel::RemoveSelectedAnimSegments

Source/Editor/Persona/Private/SAnimSegmentsPanel.h, строка 148 · prototype

```
void SAnimSegmentsPanel::RemoveSelectedAnimSegments()
```

[Разбор связанной реализации](symbols-1072.md#sym-1071857)

Комментарий исходника

```
Remove all selected anim segments in all segment tracks
```

<a id="sym-1071888"></a>

## SAnimSegmentsPanel::RemoveAnimSegment

Source/Editor/Persona/Private/SAnimSegmentsPanel.h, строка 151 · prototype

```
void SAnimSegmentsPanel::RemoveAnimSegment(int32 AnimSegmentIndex)
```

[Разбор связанной реализации](symbols-1072.md#sym-1071847)

Комментарий исходника

```
Remove the specified anim segment
```

<a id="sym-1071889"></a>

## SAnimSegmentsPanel::RevertToParent

Source/Editor/Persona/Private/SAnimSegmentsPanel.h, строка 152 · prototype

```
void SAnimSegmentsPanel::RevertToParent(int32 AnimSegmentIndex)
```

[Разбор связанной реализации](symbols-1072.md#sym-1071848)

<a id="sym-1071890"></a>

## SAnimSegmentsPanel::OpenAsset

Source/Editor/Persona/Private/SAnimSegmentsPanel.h, строка 153 · prototype

```
void SAnimSegmentsPanel::OpenAsset(int32 AnimSegmentIndex)
```

[Разбор связанной реализации](symbols-1072.md#sym-1071849)

<a id="sym-1071891"></a>

## SAnimSegmentsPanel::ResetSegmentLength

Source/Editor/Persona/Private/SAnimSegmentsPanel.h, строка 154 · prototype

```
void SAnimSegmentsPanel::ResetSegmentLength(int32 AnimSegmentIndex)
```

[Разбор связанной реализации](symbols-1072.md#sym-1071850)

<a id="sym-1071892"></a>

## SAnimSegmentsPanel::FillSubMenu

Source/Editor/Persona/Private/SAnimSegmentsPanel.h, строка 155 · prototype

```
void SAnimSegmentsPanel::FillSubMenu(FMenuBuilder & MenuBuilder,int32 AnimSegmentIndex)
```

[Разбор связанной реализации](symbols-1072.md#sym-1071851)

<a id="sym-1071893"></a>

## SAnimSegmentsPanel::BindCommands

Source/Editor/Persona/Private/SAnimSegmentsPanel.h, строка 158 · prototype

```
void SAnimSegmentsPanel::BindCommands()
```

[Разбор связанной реализации](symbols-1072.md#sym-1071858)

Комментарий исходника

```
Bind UI commands for this widget
```

<a id="sym-1071894"></a>

## FRichCurveEditorModelNamed::FRichCurveEditorModelNamed

Source/Editor/Persona/Private/SAnimSequenceCurveEditor.cpp, строка 26 · function

```
FRichCurveEditorModelNamed::FRichCurveEditorModelNamed(const FName & InName,ERawCurveTrackTypes InType,int32 InCurveIndex,UAnimSequenceBase * InAnimSequence,FCurveEditorTreeItemID InTreeId)
```

AST · строки 26–70

```
27 Инициализирует — : FRichCurveEditorModel(InAnimSequence) , CurveName(InName) , AnimSequence(InAnimSequence) , CurveIndex(InCurveIndex) , Type(InType) , TreeId(InTreeId) , CurveId(FAnimationCurveIdentifier(InName, Type)) , bCurveRemoved(false)
36 Вызывает CurveModifiedDelegate.AddRaw(this, &FRichCurveEditorModelNamed::CurveHasChanged)
38 Вызывает InAnimSequence->GetDataModel()->GetModifiedEvent().AddRaw(this, &FRichCurveEditorModelNamed::OnModelHasChanged)
40 Если (Type == ERawCurveTrackTypes::RCT_Transform)
42   Вызывает UAnimationCurveIdentifierExtensions::GetTransformChildCurveIdentifier(CurveId, (ETransformCurveChannel)(CurveIndex / 3), (EVectorCurveChannel)(CurveIndex % 3))
44   Объявляет — const UEnum* TransformChannelEnum = StaticEnum<ETransformCurveChannel>();
45   Объявляет — const UEnum* VectorChannelEnum = StaticEnum<EVectorCurveChannel>();
46   Вызывает check(TransformChannelEnum && VectorChannelEnum)
48   Объявляет — const FString ChannelString = TransformChannelEnum->GetAuthoredNameStringByValue((int64)CurveId.Channel);
49   Объявляет — const FString AxisString = VectorChannelEnum->GetAuthoredNameStringByValue((int64)CurveId.Axis);
50   Объявляет — const FString ChannelAxisName = ChannelString + TEXT(".") + AxisString;
51   Объявляет — const FString LongName = FString::Printf(TEXT("%s.%s"), *CurveName.ToString(), *ChannelAxisName);
53   Вызывает SetShortDisplayName(FText::FromString(AxisString))
54   Вызывает SetLongDisplayName(FText::FromString(LongName))
55   Вызывает SetIntentionName(ChannelAxisName)
56   Вызывает SetLongIntentionName(LongName)
57   Вызывает SetChannelName(FName(*ChannelAxisName))
59 Иначе
61   Объявляет — const FText DisplayText = FText::FromName(CurveName);
62   Вызывает SetShortDisplayName(DisplayText)
63   Вызывает SetLongDisplayName(DisplayText)
64   Вызывает SetIntentionName(CurveName.ToString())
65   Вызывает SetLongIntentionName(CurveName.ToString())
66   Вызывает SetChannelName(CurveName)
69 Вызывает UpdateCachedCurve()
```

<a id="sym-1071895"></a>

## FRichCurveEditorModelNamed::~FRichCurveEditorModelNamed

Source/Editor/Persona/Private/SAnimSequenceCurveEditor.cpp, строка 73 · function

```
FRichCurveEditorModelNamed::~FRichCurveEditorModelNamed()
```

AST · строки 73–76

```
75 Вызывает AnimSequence->GetDataModel()->GetModifiedEvent().RemoveAll(this)
```

<a id="sym-1071896"></a>

## FRichCurveEditorModelNamed::IsValid

Source/Editor/Persona/Private/SAnimSequenceCurveEditor.cpp, строка 78 · function

```
bool FRichCurveEditorModelNamed::IsValid() const
```

AST · строки 78–81

```
80 Возвращает AnimSequence->GetDataModel()->FindCurve(FAnimationCurveIdentifier(CurveName, Type)) != nullptr
```

<a id="sym-1071897"></a>

## FRichCurveEditorModelNamed::GetRichCurve

Source/Editor/Persona/Private/SAnimSequenceCurveEditor.cpp, строка 83 · function

```
FRichCurve & FRichCurveEditorModelNamed::GetRichCurve()
```

Границы Ctags · строки 83–87

```
85 Вызывает check(AnimSequence.Get() != nullptr)
86 Возвращает CachedCurve
```

<a id="sym-1071898"></a>

## FRichCurveEditorModelNamed::GetReadOnlyRichCurve

Source/Editor/Persona/Private/SAnimSequenceCurveEditor.cpp, строка 89 · function

```
const FRichCurve & FRichCurveEditorModelNamed::GetReadOnlyRichCurve() const
```

Границы Ctags · строки 89–92

```
91 Возвращает const_cast<FRichCurveEditorModelNamed*>(this)->GetRichCurve()
```

<a id="sym-1071899"></a>

## FRichCurveEditorModelNamed::SetKeyPositions

Source/Editor/Persona/Private/SAnimSequenceCurveEditor.cpp, строка 94 · function

```
void FRichCurveEditorModelNamed::SetKeyPositions(TArrayView<const FKeyHandle> InKeys,TArrayView<const FKeyPosition> InKeyPositions,EPropertyChangeType::Type ChangeType)
```

AST · строки 94–112

```
96 Объявляет — const bool bInteractiveChange = ChangeType == EPropertyChangeType::Interactive;
99 Если (bInteractiveChange && !InteractiveBracket.IsValid())
101   Объявляет — IAnimationDataController& Controller = AnimSequence->GetController();
102   Записывает в InteractiveBracket значение MakeUnique<IAnimationDataController::FScopedBracket>(Controller, LOCTEXT("SetKeyPositions", "Set Key Positions"))
105 Вызывает FRichCurveEditorModel::SetKeyPositions(InKeys, InKeyPositions, ChangeType)
108 Если (!bInteractiveChange && InteractiveBracket.IsValid())
110   Вызывает InteractiveBracket.Reset()
```

<a id="sym-1071900"></a>

## FRichCurveEditorModelNamed::SetKeyAttributes

Source/Editor/Persona/Private/SAnimSequenceCurveEditor.cpp, строка 114 · function

```
void FRichCurveEditorModelNamed::SetKeyAttributes(TArrayView<const FKeyHandle> InKeys,TArrayView<const FKeyAttributes> InAttributes,EPropertyChangeType::Type ChangeType)
```

AST · строки 114–131

```
116 Объявляет — const bool bInteractiveChange = ChangeType == EPropertyChangeType::Interactive;
119 Если (bInteractiveChange && !InteractiveBracket.IsValid())
121   Объявляет — IAnimationDataController& Controller = AnimSequence->GetController();
122   Записывает в InteractiveBracket значение MakeUnique<IAnimationDataController::FScopedBracket>(Controller, LOCTEXT("SetKeyAttributes", "Set Key Attributes"))
125 Вызывает FRichCurveEditorModel::SetKeyAttributes(InKeys, InAttributes, ChangeType)
127 Если (!bInteractiveChange && InteractiveBracket.IsValid())
129   Вызывает InteractiveBracket.Reset()
```

<a id="sym-1071901"></a>

## FRichCurveEditorModelNamed::SetCurveAttributes

Source/Editor/Persona/Private/SAnimSequenceCurveEditor.cpp, строка 133 · function

```
void FRichCurveEditorModelNamed::SetCurveAttributes(const FCurveAttributes & InCurveAttributes)
```

AST · строки 133–137

```
135 Объявляет — IAnimationDataController& Controller = AnimSequence->GetController();
136 Вызывает Controller.SetCurveAttributes(CurveId, InCurveAttributes)
```

<a id="sym-1071902"></a>

## FRichCurveEditorModelNamed::CurveHasChanged

Source/Editor/Persona/Private/SAnimSequenceCurveEditor.cpp, строка 139 · function

```
void FRichCurveEditorModelNamed::CurveHasChanged()
```

AST · строки 139–157

```
141 Объявляет — IAnimationDataController& Controller = AnimSequence->GetController();
143 Выбор ветви — switch (Type)
145   Ветка ERawCurveTrackTypes::RCT_Vector
147     Вызывает ensure(false)
148     Выходит из ближайшего цикла или switch — break;
150   Ветка ERawCurveTrackTypes::RCT_Transform
151   Ветка ERawCurveTrackTypes::RCT_Float
153     Вызывает Controller.SetCurveKeys(CurveId, CachedCurve.GetConstRefOfKeys())
154     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1071903"></a>

## FRichCurveEditorModelNamed::OnModelHasChanged

Source/Editor/Persona/Private/SAnimSequenceCurveEditor.cpp, строка 159 · function

```
void FRichCurveEditorModelNamed::OnModelHasChanged(const EAnimDataModelNotifyType & NotifyType,IAnimationDataModel * Model,const FAnimDataModelNotifPayload & Payload)
```

AST · строки 159–230

```
161 Вызывает NotifyCollector.Handle(NotifyType)
163 Выбор ветви — switch (NotifyType)
165   Ветка EAnimDataModelNotifyType::CurveAdded
166   Ветка EAnimDataModelNotifyType::CurveChanged
167   Ветка EAnimDataModelNotifyType::CurveFlagsChanged
168   Ветка EAnimDataModelNotifyType::CurveScaled
170     Объявляет — const FCurvePayload& TypedPayload = Payload.GetPayload<FCurvePayload>();
171     Если (TypedPayload.Identifier.CurveName == CurveName)
173       Если (NotifyCollector.IsNotWithinBracket())
175         Вызывает UpdateCachedCurve()
177       Иначе
180         Если (bCurveRemoved && NotifyType == EAnimDataModelNotifyType::CurveAdded)
182           Записывает в bCurveRemoved значение false
187     Выходит из ближайшего цикла или switch — break;
190   Ветка EAnimDataModelNotifyType::CurveRemoved
193     Объявляет — const FCurveRemovedPayload& TypedPayload = Payload.GetPayload<FCurveRemovedPayload>();
194     Если (TypedPayload.Identifier.CurveName == CurveName)
196       Записывает в bCurveRemoved значение true
198     Выходит из ближайшего цикла или switch — break;
201   Ветка EAnimDataModelNotifyType::CurveRenamed
203     Объявляет — const FCurveRenamedPayload& TypedPayload = Payload.GetPayload<FCurveRenamedPayload>();
204     Если (TypedPayload.Identifier == CurveId)
206       Записывает в CurveName значение TypedPayload.NewIdentifier.CurveName
207       Записывает в CurveId значение TypedPayload.NewIdentifier
209       Если (NotifyCollector.IsNotWithinBracket())
211         Вызывает UpdateCachedCurve()
215     Выходит из ближайшего цикла или switch — break;
218   Ветка EAnimDataModelNotifyType::BracketClosed
220     Если (NotifyCollector.IsNotWithinBracket())
222       Если (!bCurveRemoved && NotifyCollector.Contains({ EAnimDataModelNotifyType::CurveAdded, EAnimDataModelNotifyType::CurveChanged, EAnimDataModelNotifyType::CurveFlagsChanged, EAnimDataModelNotifyType::CurveScaled, EAnimDataModelNotifyType::CurveRenamed }))
224         Вызывает UpdateCachedCurve()
227     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1071904"></a>

## FRichCurveEditorModelNamed::UpdateCachedCurve

Source/Editor/Persona/Private/SAnimSequenceCurveEditor.cpp, строка 232 · function

```
void FRichCurveEditorModelNamed::UpdateCachedCurve()
```

AST · строки 232–288

```
234 Объявляет — const FAnimCurveBase* CurveBase = AnimSequence->GetDataModel()->FindCurve(CurveId);
236 Вызывает check(CurveBase)
238 Объявляет — const FRichCurve* CurveToCopyFrom = [this, CurveBase]() -> const FRichCurve* { switch (Type) { case ERawCurveTrackTypes::RCT_Vector: { ensure(false); const FVectorCurve& VectorCurve = *(static_cast<const FVectorCurve*>(CurveBase)); check(CurveIndex < 3); return &VectorCurve.FloatCurves[CurveIndex]; } case ERawCurveTrackTypes::RCT_Transform: { const FTransformCurve& TransformCurve = *(static_cast<const FTransformCurve*>(CurveBase)); check(CurveIndex < 9); const int32 SubCurveIndex = CurveIndex % 3; switch (CurveIndex) { default: check(false); // fall through case 0: case 1: case 2: return &TransformCurve.TranslationCurve.FloatCurves[SubCurveIndex]; case 3: case 4: case 5: return &TransformCurve.RotationCurve.FloatCurves[SubCurveIndex]; case 6: case 7: case 8: return &TransformCurve.ScaleCurve.FloatCurves[SubCurveIndex]; } } case ERawCurveTrackTypes::RCT_Float: default: { const FFloatCurve& FloatCurve = *(static_cast<const FFloatCurve*>(CurveBase)); check(CurveIndex == 0); return &FloatCurve.FloatCurve; } } }();
284 Если (ensure(CurveToCopyFrom))
286   Записывает в CachedCurve значение *CurveToCopyFrom
```

<a id="sym-1071905"></a>

## FRichCurveEditorModelNamed::UpdateCachedCurve::__anonb85c5eba0102

Source/Editor/Persona/Private/SAnimSequenceCurveEditor.cpp, строка 239 · function

```
const FRichCurve * FRichCurveEditorModelNamed::UpdateCachedCurve::__anonb85c5eba0102()
```

Лямбда AST · строки 239–282

```
238 Захват лямбды — [this, CurveBase]
240 Выбор ветви — switch (Type)
242   Ветка ERawCurveTrackTypes::RCT_Vector
244     Вызывает ensure(false)
245     Объявляет — const FVectorCurve& VectorCurve = *(static_cast<const FVectorCurve*>(CurveBase));
246     Вызывает check(CurveIndex < 3)
247     Возвращает &VectorCurve.FloatCurves[CurveIndex]
249   Ветка ERawCurveTrackTypes::RCT_Transform
251     Объявляет — const FTransformCurve& TransformCurve = *(static_cast<const FTransformCurve*>(CurveBase));
252     Вызывает check(CurveIndex < 9)
253     Объявляет — const int32 SubCurveIndex = CurveIndex % 3;
254     Выбор ветви — switch (CurveIndex)
256       Ветка default
257         Вызывает check(false)
259       Ветка 0
260       Ветка 1
261       Ветка 2
262         Возвращает &TransformCurve.TranslationCurve.FloatCurves[SubCurveIndex]
263       Ветка 3
264       Ветка 4
265       Ветка 5
266         Возвращает &TransformCurve.RotationCurve.FloatCurves[SubCurveIndex]
267       Ветка 6
268       Ветка 7
269       Ветка 8
270         Возвращает &TransformCurve.ScaleCurve.FloatCurves[SubCurveIndex]
274   Ветка ERawCurveTrackTypes::RCT_Float
275   Ветка default
277     Объявляет — const FFloatCurve& FloatCurve = *(static_cast<const FFloatCurve*>(CurveBase));
278     Вызывает check(CurveIndex == 0)
279     Возвращает &FloatCurve.FloatCurve
```

<a id="sym-1071906"></a>

## FAnimSequenceCurveEditorItem::FAnimSequenceCurveEditorItem

Source/Editor/Persona/Private/SAnimSequenceCurveEditor.cpp, строка 293 · function

```
FAnimSequenceCurveEditorItem::FAnimSequenceCurveEditorItem(const FName & InName,ERawCurveTrackTypes InType,int32 InCurveIndex,UAnimSequenceBase * InAnimSequence,const FText & InCurveDisplayName,const FLinearColor & InCurveColor,FSimpleDelegate InOnCurveModified,FCurveEditorTreeItemID InTreeId)
```

AST · строки 293–303

```
294 Инициализирует — : Name(InName) , Type(InType) , CurveIndex(InCurveIndex) , AnimSequence(InAnimSequence) , CurveDisplayName(InCurveDisplayName) , CurveColor(InCurveColor) , OnCurveModified(InOnCurveModified) , TreeId(InTreeId)
302 Пустое тело функции.
```

<a id="sym-1071907"></a>

## FAnimSequenceCurveEditorItem::GenerateCurveEditorTreeWidget

Source/Editor/Persona/Private/SAnimSequenceCurveEditor.cpp, строка 305 · function

```
TSharedPtr<SWidget> FAnimSequenceCurveEditorItem::GenerateCurveEditorTreeWidget(const FName & InColumnName,TWeakPtr<FCurveEditor> InCurveEditor,FCurveEditorTreeItemID InTreeItemID,const TSharedRef<ITableRow> & InTableRow)
```

AST · строки 305–331

```
307 Если (InColumnName == ColumnNames.Label)
309   Возвращает SNew(SHorizontalBox) +SHorizontalBox::Slot() .Padding(FMargin(4.f)) .VAlign(VAlign_Center) .HAlign(HAlign_Right) .AutoWidth() [ SNew(STextBlock) .Text(CurveDisplayName) .ColorAndOpacity(FSlateColor(CurveColor)) ]
321 Иначе
321   Если (InColumnName == ColumnNames.SelectHeader)
323     Возвращает SNew(SCurveEditorTreeSelect, InCurveEditor, InTreeItemID, InTableRow)
325   Иначе
325     Если (InColumnName == ColumnNames.PinHeader)
327       Возвращает SNew(SCurveEditorTreePin, InCurveEditor, InTreeItemID, InTableRow)
330 Возвращает nullptr
```

<a id="sym-1071908"></a>

## FAnimSequenceCurveEditorItem::CreateCurveModels

Source/Editor/Persona/Private/SAnimSequenceCurveEditor.cpp, строка 333 · function

```
void FAnimSequenceCurveEditorItem::CreateCurveModels(TArray<TUniquePtr<FCurveModel>> & OutCurveModels)
```

AST · строки 333–342

```
335 Объявляет — TUniquePtr<FRichCurveEditorModelNamed> NewCurveModel = MakeUnique<FRichCurveEditorModelNamed>(Name, Type, CurveIndex, AnimSequence.Get(), TreeId);
336 Вызывает NewCurveModel->SetShortDisplayName(CurveDisplayName)
337 Вызывает NewCurveModel->SetLongDisplayName(CurveDisplayName)
338 Вызывает NewCurveModel->SetColor(CurveColor)
339 Вызывает NewCurveModel->OnCurveModified().Add(OnCurveModified)
341 Вызывает OutCurveModels.Add(MoveTemp(NewCurveModel))
```

<a id="sym-1071909"></a>

## FAnimSequenceCurveEditorItem::PassesFilter

Source/Editor/Persona/Private/SAnimSequenceCurveEditor.cpp, строка 344 · function

```
bool FAnimSequenceCurveEditorItem::PassesFilter(const FCurveEditorTreeFilter * InFilter) const
```

AST · строки 344–364

```
346 Если (InFilter->GetType() == ECurveEditorTreeFilterType::Text)
348   Объявляет — const FCurveEditorTreeTextFilter* Filter = static_cast<const FCurveEditorTreeTextFilter*>(InFilter);
349   Перебор — for (const FCurveEditorTreeTextFilterTerm& Term : Filter->GetTerms())
351     Перебор — for(const FCurveEditorTreeTextFilterToken& Token : Term.ChildToParentTokens)
353       Если (Token.Match(*CurveDisplayName.ToString()))
355         Возвращает true
360   Возвращает false
363 Возвращает false
```

<a id="sym-1071910"></a>

## FAnimSequenceCurveEditorBounds::FAnimSequenceCurveEditorBounds

Source/Editor/Persona/Private/SAnimSequenceCurveEditor.cpp, строка 379 · function

```
FAnimSequenceCurveEditorBounds::FAnimSequenceCurveEditorBounds(TSharedPtr<ITimeSliderController> InExternalTimeSliderController)
```

AST · строки 379–381

```
380 Инициализирует — : ExternalTimeSliderController(InExternalTimeSliderController)
381 Пустое тело функции.
```

<a id="sym-1071911"></a>

## FAnimSequenceCurveEditorBounds::GetInputBounds

Source/Editor/Persona/Private/SAnimSequenceCurveEditor.cpp, строка 383 · function

```
void FAnimSequenceCurveEditorBounds::GetInputBounds(double & OutMin,double & OutMax) const
```

AST · строки 383–388

```
385 Объявляет — FAnimatedRange ViewRange = ExternalTimeSliderController.Pin()->GetViewRange();
386 Записывает в OutMin значение ViewRange.GetLowerBoundValue()
387 Записывает в OutMax значение ViewRange.GetUpperBoundValue()
```

<a id="sym-1071912"></a>

## FAnimSequenceCurveEditorBounds::SetInputBounds

Source/Editor/Persona/Private/SAnimSequenceCurveEditor.cpp, строка 390 · function

```
void FAnimSequenceCurveEditorBounds::SetInputBounds(double InMin,double InMax)
```

AST · строки 390–393

```
392 Вызывает ExternalTimeSliderController.Pin()->SetViewRange(InMin, InMax, EViewRangeInterpolation::Immediate)
```

<a id="sym-1071913"></a>

## SAnimSequenceCurveEditor::Tick

Source/Editor/Persona/Private/SAnimSequenceCurveEditor.cpp, строка 398 · function

```
void SAnimSequenceCurveEditor::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 398–411

```
400 Вызывает IAnimSequenceCurveEditor::Tick(AllottedGeometry, InCurrentTime, InDeltaTime)
402 Перебор — for (const FAnimationCurveIdentifier& CurveToRemove : CurvesToRemove)
404   Объявляет — const int32 ChannelIndices = CurveToRemove.CurveType == ERawCurveTrackTypes::RCT_Transform ? 9 : 1;
405   Цикл — for (int32 ChannelIndex = 0; ChannelIndex < ChannelIndices; ++ChannelIndex)
407     Вызывает RemoveCurve(CurveToRemove.CurveName, CurveToRemove.CurveType, ChannelIndex)
410 Вызывает CurvesToRemove.Reset()
```

<a id="sym-1071914"></a>

## SAnimSequenceCurveEditor::~SAnimSequenceCurveEditor

Source/Editor/Persona/Private/SAnimSequenceCurveEditor.cpp, строка 413 · function

```
SAnimSequenceCurveEditor::~SAnimSequenceCurveEditor()
```

AST · строки 413–419

```
415 Если (AnimSequence)
417   Вызывает AnimSequence->GetDataModel()->GetModifiedEvent().RemoveAll(this)
```

<a id="sym-1071915"></a>

## SAnimSequenceCurveEditor::Construct

Source/Editor/Persona/Private/SAnimSequenceCurveEditor.cpp, строка 421 · function

```
void SAnimSequenceCurveEditor::Construct(const FArguments & InArgs,const TSharedRef<IPersonaPreviewScene> & InPreviewScene,UAnimSequenceBase * InAnimSequence)
```

AST · строки 421–485

```
423 Записывает в CurveEditor значение MakeShared<FCurveEditor>()
424 Записывает в CurveEditor->GridLineLabelFormatXAttribute значение LOCTEXT("GridXLabelFormat", "{0}s")
425 Вызывает CurveEditor->SetBounds(MakeUnique<FAnimSequenceCurveEditorBounds>(InArgs._ExternalTimeSliderController))
427 Объявляет — FCurveEditorInitParams CurveEditorInitParams;
428 Вызывает CurveEditor->InitCurveEditor(CurveEditorInitParams)
429 Записывает в CurveEditor->InputSnapRateAttribute значение InAnimSequence->GetSamplingFrameRate()
431 Записывает в AnimSequence значение InAnimSequence
433 Вызывает AnimSequence->GetDataModel()->GetModifiedEvent().AddRaw(this, &SAnimSequenceCurveEditor::OnModelHasChanged)
435 Записывает в CurveEditorTree значение SNew(SCurveEditorTree, CurveEditor) .OnContextMenuOpening(this, &SAnimSequenceCurveEditor::OnContextMenuOpening)
438 Объявляет — TSharedRef<SCurveEditorPanel> CurveEditorPanel = SNew(SCurveEditorPanel, CurveEditor.ToSharedRef()) .GridLineTint(FLinearColor(0.f, 0.f, 0.f, 0.3f)) .ExternalTimeSliderController(InArgs._ExternalTimeSliderController) .TabManager(InArgs._TabManager) .TreeContent() [ SNew(SVerticalBox) +SVerticalBox::Slot() .AutoHeight() [ SAssignNew(CurveEditorSearchBox, SCurveEditorTreeTextFilter, CurveEditor) ] +SVerticalBox::Slot() [ SNew(SScrollBorder, CurveEditorTree.ToSharedRef()) [ CurveEditorTree.ToSharedRef() ] ] +SVerticalBox::Slot() .AutoHeight() [ SNew(SCurveEditorTreeFilterStatusBar, CurveEditor) ] +SVerticalBox::Slot() .AutoHeight() .HAlign(HAlign_Center) [ SNew(SAnimTimelineTransportControls, InPreviewScene, InAnimSequence) ] ];
470 Операция — ChildSlot [ SNew(SVerticalBox) +SVerticalBox::Slot() .AutoHeight() .Padding(0.0f, 0.0f, 0.0f, 3.0f) [ MakeToolbar(CurveEditorPanel) ] +SVerticalBox::Slot() .FillHeight(1.0f) [ CurveEditorPanel ] ]
```

<a id="sym-1071916"></a>

## SAnimSequenceCurveEditor::OnModelHasChanged

Source/Editor/Persona/Private/SAnimSequenceCurveEditor.cpp, строка 487 · function

```
void SAnimSequenceCurveEditor::OnModelHasChanged(const EAnimDataModelNotifyType & NotifyType,IAnimationDataModel * Model,const FAnimDataModelNotifPayload & Payload)
```

AST · строки 487–509

```
489 Выбор ветви — switch(NotifyType)
491   Ветка EAnimDataModelNotifyType::CurveRemoved
492   Ветка EAnimDataModelNotifyType::CurveRenamed
494     Объявляет — const FCurvePayload& TypedPayload = Payload.GetPayload<FCurvePayload>();
495     Вызывает CurvesToRemove.Add(TypedPayload.Identifier)
496     Выходит из ближайшего цикла или switch — break;
498   Ветка EAnimDataModelNotifyType::CurveFlagsChanged
500     Объявляет — const FCurveFlagsChangedPayload& TypedPayload = Payload.GetPayload<FCurveFlagsChangedPayload>();
501     Если (Model->FindCurve(TypedPayload.Identifier)->GetCurveTypeFlag(AACF_Metadata))
503       Вызывает CurvesToRemove.Add(TypedPayload.Identifier)
505     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1071917"></a>

## SAnimSequenceCurveEditor::MakeToolbar

Source/Editor/Persona/Private/SAnimSequenceCurveEditor.cpp, строка 511 · function

```
TSharedRef<SWidget> SAnimSequenceCurveEditor::MakeToolbar(TSharedRef<SCurveEditorPanel> InEditorPanel)
```

AST · строки 511–518

```
513 Объявляет — FSlimHorizontalToolBarBuilder ToolBarBuilder(InEditorPanel->GetCommands(), FMultiBoxCustomization::None, InEditorPanel->GetToolbarExtender(), true);
514 Вызывает ToolBarBuilder.BeginSection("Asset")
515 Вызывает ToolBarBuilder.EndSection()
517 Возвращает ToolBarBuilder.MakeWidget()
```

<a id="sym-1071918"></a>

## SAnimSequenceCurveEditor::OnContextMenuOpening

Source/Editor/Persona/Private/SAnimSequenceCurveEditor.cpp, строка 520 · function

```
TSharedPtr<SWidget> SAnimSequenceCurveEditor::OnContextMenuOpening()
```

AST · строки 520–562

```
522 Объявляет — const TArray<FCurveEditorTreeItemID>& Selection = CurveEditorTree->GetSelectedItems();
523 Если (Selection.Num())
525   Объявляет — UToolMenus* ToolMenus = UToolMenus::Get();
526   Объявляет — static const FName MenuName = "SAnimSequenceCurveEditor.CurveEditorTreeContextMenu";
527   Если (!ToolMenus->IsMenuRegistered(MenuName))
529     Вызывает ToolMenus->RegisterMenu(MenuName)
532   Объявляет — FToolMenuContext Context;
533   Объявляет — UToolMenu* Menu = ToolMenus->GenerateMenu(MenuName, Context);
535   Объявляет — FToolMenuSection& Section = Menu->AddSection("Selection", LOCTEXT("SelectionLablel", "Selection"));
536   Вызывает Section.AddMenuEntry("RemoveSelectedCurves", LOCTEXT("RemoveCurveLabel", "Stop editing selected curve(s)"), LOCTEXT("RemoveCurveTooltip", "Removes the currently selected curve(s) from editing"), FSlateIcon(), FToolUIActionChoice(FExecuteAction::CreateLambda([this]() { // Remove all selected tree items, and associated curves TArray<FCurveModelID> ModelIDs; TArray<FCurveEditorTreeItemID> Selection = CurveEditorTree->GetSelectedItems(); for (const FCurveEditorTreeItemID& SelectedItem : Selection) { ModelIDs.Append(CurveEditor->GetTreeItem(SelectedItem).GetCurves()); CurveEditor->RemoveTreeItem(SelectedItem); } CurveEditorTree->ClearSelection(); for (const FCurveModelID& ID : ModelIDs) { CurveEditor->RemoveCurve(ID); } })) )
558   Возвращает ToolMenus->GenerateWidget(Menu)
561 Возвращает SNullWidget::NullWidget
```

<a id="sym-1071919"></a>

## SAnimSequenceCurveEditor::OnContextMenuOpening::__anonb85c5eba0202

Source/Editor/Persona/Private/SAnimSequenceCurveEditor.cpp, строка 540 · function

```
SAnimSequenceCurveEditor::OnContextMenuOpening::__anonb85c5eba0202()
```

Лямбда AST · строки 540–555

```
539 Захват лямбды — [this]
542 Объявляет — TArray<FCurveModelID> ModelIDs;
543 Объявляет — TArray<FCurveEditorTreeItemID> Selection = CurveEditorTree->GetSelectedItems();
544 Перебор — for (const FCurveEditorTreeItemID& SelectedItem : Selection)
546   Вызывает ModelIDs.Append(CurveEditor->GetTreeItem(SelectedItem).GetCurves())
547   Вызывает CurveEditor->RemoveTreeItem(SelectedItem)
549 Вызывает CurveEditorTree->ClearSelection()
551 Перебор — for (const FCurveModelID& ID : ModelIDs)
553   Вызывает CurveEditor->RemoveCurve(ID)
```

<a id="sym-1071920"></a>

## SAnimSequenceCurveEditor::ResetCurves

Source/Editor/Persona/Private/SAnimSequenceCurveEditor.cpp, строка 564 · function

```
void SAnimSequenceCurveEditor::ResetCurves()
```

AST · строки 564–568

```
566 Вызывает CurveEditor->RemoveAllTreeItems()
567 Вызывает CurveEditor->RemoveAllCurves()
```

<a id="sym-1071921"></a>

## SAnimSequenceCurveEditor::AddCurve

Source/Editor/Persona/Private/SAnimSequenceCurveEditor.cpp, строка 570 · function

```
void SAnimSequenceCurveEditor::AddCurve(const FText & InCurveDisplayName,const FLinearColor & InCurveColor,const FName & InName,ERawCurveTrackTypes InType,int32 InCurveIndex,FSimpleDelegate InOnCurveModified)
```

AST · строки 570–597

```
573 Перебор — for (const TPair<FCurveEditorTreeItemID, FCurveEditorTreeItem>& ItemPair : CurveEditor->GetTree()->GetAllItems())
575   Объявляет — TSharedPtr<FAnimSequenceCurveEditorItem> Item = StaticCastSharedPtr<FAnimSequenceCurveEditorItem>(ItemPair.Value.GetItem());
576   Если (Item->Name == InName && Item->Type == InType && Item->CurveIndex == InCurveIndex)
578     Завершает вызов без значения
582 Объявляет — FCurveEditorTreeItem* TreeItem = CurveEditor->AddTreeItem(FCurveEditorTreeItemID());
583 Вызывает TreeItem->SetStrongItem(MakeShared<FAnimSequenceCurveEditorItem>(InName, InType, InCurveIndex, AnimSequence, InCurveDisplayName, InCurveColor, InOnCurveModified, TreeItem->GetID()))
586 Объявляет — const TMap<FCurveEditorTreeItemID, ECurveEditorTreeSelectionState>& Selection = CurveEditor->GetTreeSelection();
587 Объявляет — TArray<FCurveEditorTreeItemID> NewSelection;
588 Вызывает NewSelection.Add(TreeItem->GetID())
589 Перебор — for(const auto& SelectionPair : Selection)
591   Если (SelectionPair.Value != ECurveEditorTreeSelectionState::None)
593     Вызывает NewSelection.Add(SelectionPair.Key)
596 Вызывает CurveEditor->SetTreeSelection(MoveTemp(NewSelection))
```

<a id="sym-1071922"></a>

## SAnimSequenceCurveEditor::RemoveCurve

Source/Editor/Persona/Private/SAnimSequenceCurveEditor.cpp, строка 599 · function

```
void SAnimSequenceCurveEditor::RemoveCurve(const FName & InName,ERawCurveTrackTypes InType,int32 InCurveIndex)
```

AST · строки 599–622

```
601 Перебор — for(const FCurveEditorTreeItemID& TreeItemID : CurveEditor->GetRootTreeItems())
603   Объявляет — FCurveEditorTreeItem& TreeItem = CurveEditor->GetTreeItem(TreeItemID);
604   Объявляет — TSharedPtr<FAnimSequenceCurveEditorItem> CurveItem = StaticCastSharedPtr<FAnimSequenceCurveEditorItem>(TreeItem.GetItem());
605   Если (CurveItem->Name == InName && CurveItem->Type == InType && CurveItem->CurveIndex == InCurveIndex)
607     Вызывает CurveEditor->RemoveTreeItem(TreeItemID)
608     Выходит из ближайшего цикла или switch — break;
612 Перебор — for(const auto& CurvePair : CurveEditor->GetCurves())
614   Объявляет — FRichCurveEditorModelNamed* Model = static_cast<FRichCurveEditorModelNamed*>(CurvePair.Value.Get());
615   Если (Model->CurveName == InName && Model->Type == InType && Model->CurveIndex == InCurveIndex)
618     Вызывает CurveEditor->RemoveCurve(CurvePair.Key)
619     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1071923"></a>

## SAnimSequenceCurveEditor::ZoomToFit

Source/Editor/Persona/Private/SAnimSequenceCurveEditor.cpp, строка 624 · function

```
void SAnimSequenceCurveEditor::ZoomToFit()
```

Передаёт управление CurveEditor->ZoomToFit с аргументами EAxisList::Y. Сам вызов записан как отдельная инструкция.

AST · строки 624–627

```
626 Вызывает CurveEditor->ZoomToFit(EAxisList::Y)
```

<a id="sym-1071924"></a>

## FRichCurveEditorModelNamed::FRichCurveEditorModelNamed

Source/Editor/Persona/Private/SAnimSequenceCurveEditor.h, строка 26 · prototype

```
FRichCurveEditorModelNamed::FRichCurveEditorModelNamed(const FName & InName,ERawCurveTrackTypes InType,int32 InCurveIndex,UAnimSequenceBase * InAnimSequence,FCurveEditorTreeItemID InTreeId=FCurveEditorTreeItemID ())
```

[Разбор связанной реализации](symbols-1072.md#sym-1071894)

<a id="sym-1071925"></a>

## FRichCurveEditorModelNamed::~FRichCurveEditorModelNamed

Source/Editor/Persona/Private/SAnimSequenceCurveEditor.h, строка 28 · prototype

```
FRichCurveEditorModelNamed::~FRichCurveEditorModelNamed()
```

[Разбор связанной реализации](symbols-1072.md#sym-1071895)

<a id="sym-1071926"></a>

## FRichCurveEditorModelNamed::IsValid

Source/Editor/Persona/Private/SAnimSequenceCurveEditor.h, строка 30 · prototype

```
bool FRichCurveEditorModelNamed::IsValid() const
```

[Разбор связанной реализации](symbols-1072.md#sym-1071896)

<a id="sym-1071927"></a>

## FRichCurveEditorModelNamed::GetRichCurve

Source/Editor/Persona/Private/SAnimSequenceCurveEditor.h, строка 31 · prototype

```
FRichCurve & FRichCurveEditorModelNamed::GetRichCurve()
```

[Разбор связанной реализации](symbols-1072.md#sym-1071897)

<a id="sym-1071928"></a>

## FRichCurveEditorModelNamed::GetReadOnlyRichCurve

Source/Editor/Persona/Private/SAnimSequenceCurveEditor.h, строка 32 · prototype

```
const FRichCurve & FRichCurveEditorModelNamed::GetReadOnlyRichCurve() const
```

[Разбор связанной реализации](symbols-1072.md#sym-1071898)

<a id="sym-1071929"></a>

## FRichCurveEditorModelNamed::SetKeyPositions

Source/Editor/Persona/Private/SAnimSequenceCurveEditor.h, строка 34 · prototype

```
void FRichCurveEditorModelNamed::SetKeyPositions(TArrayView<const FKeyHandle> InKeys,TArrayView<const FKeyPosition> InKeyPositions,EPropertyChangeType::Type ChangeType)
```

[Разбор связанной реализации](symbols-1072.md#sym-1071899)

<a id="sym-1071930"></a>

## FRichCurveEditorModelNamed::SetKeyAttributes

Source/Editor/Persona/Private/SAnimSequenceCurveEditor.h, строка 35 · prototype

```
void FRichCurveEditorModelNamed::SetKeyAttributes(TArrayView<const FKeyHandle> InKeys,TArrayView<const FKeyAttributes> InAttributes,EPropertyChangeType::Type ChangeType=EPropertyChangeType::Unspecified)
```

[Разбор связанной реализации](symbols-1072.md#sym-1071900)

<a id="sym-1071931"></a>

## FRichCurveEditorModelNamed::SetCurveAttributes

Source/Editor/Persona/Private/SAnimSequenceCurveEditor.h, строка 36 · prototype

```
void FRichCurveEditorModelNamed::SetCurveAttributes(const FCurveAttributes & InCurveAttributes)
```

[Разбор связанной реализации](symbols-1072.md#sym-1071901)

<a id="sym-1071932"></a>

## FRichCurveEditorModelNamed::CurveHasChanged

Source/Editor/Persona/Private/SAnimSequenceCurveEditor.h, строка 38 · prototype

```
void FRichCurveEditorModelNamed::CurveHasChanged()
```

[Разбор связанной реализации](symbols-1072.md#sym-1071902)

<a id="sym-1071933"></a>

## FRichCurveEditorModelNamed::OnModelHasChanged

Source/Editor/Persona/Private/SAnimSequenceCurveEditor.h, строка 39 · prototype

```
void FRichCurveEditorModelNamed::OnModelHasChanged(const EAnimDataModelNotifyType & NotifyType,IAnimationDataModel * Model,const FAnimDataModelNotifPayload & Payload)
```

[Разбор связанной реализации](symbols-1072.md#sym-1071903)

<a id="sym-1071934"></a>

## FRichCurveEditorModelNamed::UpdateCachedCurve

Source/Editor/Persona/Private/SAnimSequenceCurveEditor.h, строка 40 · prototype

```
void FRichCurveEditorModelNamed::UpdateCachedCurve()
```

[Разбор связанной реализации](symbols-1072.md#sym-1071904)

<a id="sym-1071935"></a>

## SAnimSequenceCurveEditor::SLATE_BEGIN_ARGS

Source/Editor/Persona/Private/SAnimSequenceCurveEditor.h, строка 58 · function

```
SAnimSequenceCurveEditor::SLATE_BEGIN_ARGS(SAnimSequenceCurveEditor)
```

AST · строки 58–58

```
58 Пустое тело функции.
```

<a id="sym-1071936"></a>

## SAnimSequenceCurveEditor::SLATE_ARGUMENT

Source/Editor/Persona/Private/SAnimSequenceCurveEditor.h, строка 60 · prototype

```
SAnimSequenceCurveEditor::SLATE_ARGUMENT(TSharedPtr<ITimeSliderController>,ExternalTimeSliderController)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-1071937"></a>

## SAnimSequenceCurveEditor::Construct

Source/Editor/Persona/Private/SAnimSequenceCurveEditor.h, строка 68 · prototype

```
void SAnimSequenceCurveEditor::Construct(const FArguments & InArgs,const TSharedRef<IPersonaPreviewScene> & InPreviewScene,UAnimSequenceBase * InAnimSequence)
```

[Разбор связанной реализации](symbols-1072.md#sym-1071915)

<a id="sym-1071938"></a>

## SAnimSequenceCurveEditor::ResetCurves

Source/Editor/Persona/Private/SAnimSequenceCurveEditor.h, строка 71 · prototype

```
void SAnimSequenceCurveEditor::ResetCurves()
```

[Разбор связанной реализации](symbols-1072.md#sym-1071920)

Комментарий исходника

```
IAnimSequenceCurveEditor interface
```

<a id="sym-1071939"></a>

## SAnimSequenceCurveEditor::AddCurve

Source/Editor/Persona/Private/SAnimSequenceCurveEditor.h, строка 72 · prototype

```
void SAnimSequenceCurveEditor::AddCurve(const FText & InCurveDisplayName,const FLinearColor & InCurveColor,const FName & InName,ERawCurveTrackTypes InType,int32 InCurveIndex,FSimpleDelegate InOnCurveModified)
```

[Разбор связанной реализации](symbols-1072.md#sym-1071921)

<a id="sym-1071940"></a>

## SAnimSequenceCurveEditor::RemoveCurve

Source/Editor/Persona/Private/SAnimSequenceCurveEditor.h, строка 73 · prototype

```
void SAnimSequenceCurveEditor::RemoveCurve(const FName & InName,ERawCurveTrackTypes InType,int32 InCurveIndex)
```

[Разбор связанной реализации](symbols-1072.md#sym-1071922)

<a id="sym-1071941"></a>

## SAnimSequenceCurveEditor::ZoomToFit

Source/Editor/Persona/Private/SAnimSequenceCurveEditor.h, строка 74 · prototype

```
void SAnimSequenceCurveEditor::ZoomToFit()
```

[Разбор связанной реализации](symbols-1072.md#sym-1071923)

<a id="sym-1071942"></a>

## SAnimSequenceCurveEditor::Tick

Source/Editor/Persona/Private/SAnimSequenceCurveEditor.h, строка 75 · prototype

```
void SAnimSequenceCurveEditor::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-1072.md#sym-1071913)

<a id="sym-1071943"></a>

## SAnimSequenceCurveEditor::OnModelHasChanged

Source/Editor/Persona/Private/SAnimSequenceCurveEditor.h, строка 77 · prototype

```
void SAnimSequenceCurveEditor::OnModelHasChanged(const EAnimDataModelNotifyType & NotifyType,IAnimationDataModel * Model,const FAnimDataModelNotifPayload & Payload)
```

[Разбор связанной реализации](symbols-1072.md#sym-1071916)

<a id="sym-1071944"></a>

## SAnimSequenceCurveEditor::MakeToolbar

Source/Editor/Persona/Private/SAnimSequenceCurveEditor.h, строка 80 · prototype

```
TSharedRef<SWidget> SAnimSequenceCurveEditor::MakeToolbar(TSharedRef<SCurveEditorPanel> InEditorPanel)
```

[Разбор связанной реализации](symbols-1072.md#sym-1071917)

Комментарий исходника

```
Build the toolbar for this curve editor
```

<a id="sym-1071945"></a>

## SAnimSequenceCurveEditor::OnContextMenuOpening

Source/Editor/Persona/Private/SAnimSequenceCurveEditor.h, строка 81 · prototype

```
TSharedPtr<SWidget> SAnimSequenceCurveEditor::OnContextMenuOpening()
```

[Разбор связанной реализации](symbols-1072.md#sym-1071918)

<a id="sym-1071946"></a>

## SAnimStreamableEditor::CreateDocumentAnchor

Source/Editor/Persona/Private/SAnimStreamableEditor.cpp, строка 12 · function

```
TSharedRef<SWidget> SAnimStreamableEditor::CreateDocumentAnchor()
```

AST · строки 12–15

```
14 Возвращает IDocumentation::Get()->CreateAnchor(TEXT("AnimatingObjects"))
```

<a id="sym-1071947"></a>

## SAnimStreamableEditor::Construct

Source/Editor/Persona/Private/SAnimStreamableEditor.cpp, строка 17 · function

```
void SAnimStreamableEditor::Construct(const FArguments & InArgs,const TSharedRef<class IPersonaPreviewScene> & InPreviewScene,const TSharedRef<class IEditableSkeleton> & InEditableSkeleton,const TSharedRef<FUICommandList> & InCommandList)
```

AST · строки 17–42

```
19 Записывает в StreamableAnim значение InArgs._StreamableAnim
20 Вызывает check(StreamableAnim)
22 Записывает в AnimModel значение MakeShared<FAnimModel_AnimSequenceBase>(InPreviewScene, InEditableSkeleton, InCommandList, StreamableAnim)
23 Записывает в AnimModel->OnSelectObjects значение FOnObjectsSelected::CreateSP(this, &SAnimEditorBase::OnSelectionChanged)
24 Записывает в AnimModel->OnInvokeTab значение InArgs._OnInvokeTab
26 Записывает в AnimModel->OnEditCurves значение FOnEditCurves::CreateLambda([this, InOnEditCurves = InArgs._OnEditCurves](UAnimSequenceBase* InAnimSequence, const TArray<IAnimationEditor::FCurveEditInfo>& InCurveInfo, const TSharedPtr<ITimeSliderController>& InExternalTimeSliderController) { InOnEditCurves.ExecuteIfBound(InAnimSequence, InCurveInfo, TimelineWidget->GetTimeSliderController()); })
31 Вызывает AnimModel->Initialize()
33 Вызывает SAnimEditorBase::Construct(SAnimEditorBase::FArguments() .OnObjectsSelected(InArgs._OnObjectsSelected) .AnimModel(AnimModel), InPreviewScene)
38 Если (GEditor)
40   Вызывает GEditor->RegisterForUndo(this)
```

<a id="sym-1071948"></a>

## SAnimStreamableEditor::Construct::__anon3293e55c0102

Source/Editor/Persona/Private/SAnimStreamableEditor.cpp, строка 27 · function

```
SAnimStreamableEditor::Construct::__anon3293e55c0102(UAnimSequenceBase* InAnimSequence, const TArray<IAnimationEditor::FCurveEditInfo>& InCurveInfo, const TSharedPtr<ITimeSliderController>& InExternalTimeSliderController)
```

Лямбда AST · строки 27–29

```
26 Захват лямбды — [this, InOnEditCurves = InArgs._OnEditCurves]
28 Вызывает InOnEditCurves.ExecuteIfBound(InAnimSequence, InCurveInfo, TimelineWidget->GetTimeSliderController())
```

<a id="sym-1071949"></a>

## SAnimStreamableEditor::~SAnimStreamableEditor

Source/Editor/Persona/Private/SAnimStreamableEditor.cpp, строка 44 · function

```
SAnimStreamableEditor::~SAnimStreamableEditor()
```

AST · строки 44–50

```
46 Если (GEditor)
48   Вызывает GEditor->UnregisterForUndo(this)
```

<a id="sym-1071950"></a>

## SAnimStreamableEditor::PostUndo

Source/Editor/Persona/Private/SAnimStreamableEditor.cpp, строка 52 · function

```
void SAnimStreamableEditor::PostUndo(bool bSuccess)
```

Передаёт управление PostUndoRedo без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 52–55

```
54 Вызывает PostUndoRedo()
```

<a id="sym-1071951"></a>

## SAnimStreamableEditor::PostRedo

Source/Editor/Persona/Private/SAnimStreamableEditor.cpp, строка 57 · function

```
void SAnimStreamableEditor::PostRedo(bool bSuccess)
```

Передаёт управление PostUndoRedo без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 57–60

```
59 Вызывает PostUndoRedo()
```

<a id="sym-1071952"></a>

## SAnimStreamableEditor::PostUndoRedo

Source/Editor/Persona/Private/SAnimStreamableEditor.cpp, строка 62 · function

```
void SAnimStreamableEditor::PostUndoRedo()
```

AST · строки 62–67

```
64 Вызывает GetPreviewScene()->SetPreviewAnimationAsset(StreamableAnim)
66 Вызывает AnimModel->RefreshTracks()
```

<a id="sym-1071953"></a>

## SAnimStreamableEditor::SLATE_BEGIN_ARGS

Source/Editor/Persona/Private/SAnimStreamableEditor.h, строка 22 · function

```
SAnimStreamableEditor::SLATE_BEGIN_ARGS(SAnimStreamableEditor)
```

AST · строки 22–24

```
23 Инициализирует — : _StreamableAnim(nullptr)
24 Пустое тело функции.
```

<a id="sym-1071954"></a>

## SAnimStreamableEditor::~SAnimStreamableEditor

Source/Editor/Persona/Private/SAnimStreamableEditor.h, строка 37 · prototype

```
SAnimStreamableEditor::~SAnimStreamableEditor()
```

[Разбор связанной реализации](symbols-1072.md#sym-1071949)

<a id="sym-1071955"></a>

## SAnimStreamableEditor::Construct

Source/Editor/Persona/Private/SAnimStreamableEditor.h, строка 39 · prototype

```
void SAnimStreamableEditor::Construct(const FArguments & InArgs,const TSharedRef<class IPersonaPreviewScene> & InPreviewScene,const TSharedRef<class IEditableSkeleton> & InEditableSkeleton,const TSharedRef<FUICommandList> & InCommandList)
```

[Разбор связанной реализации](symbols-1072.md#sym-1071947)

<a id="sym-1071956"></a>

## SAnimStreamableEditor::GetStreamableAnim

Source/Editor/Persona/Private/SAnimStreamableEditor.h, строка 42 · function

```
UAnimStreamable * SAnimStreamableEditor::GetStreamableAnim() const
```

AST · строки 42–42

```
42 Возвращает StreamableAnim
```

<a id="sym-1071957"></a>

## SAnimStreamableEditor::GetEditorObject

Source/Editor/Persona/Private/SAnimStreamableEditor.h, строка 43 · function

```
UAnimationAsset * SAnimStreamableEditor::GetEditorObject() const
```

Возвращает результат GetStreamableAnim без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 43–43

```
43 Возвращает GetStreamableAnim()
```

<a id="sym-1071958"></a>

## SAnimStreamableEditor::CreateDocumentAnchor

Source/Editor/Persona/Private/SAnimStreamableEditor.h, строка 51 · prototype

```
TSharedRef<SWidget> SAnimStreamableEditor::CreateDocumentAnchor()
```

[Разбор связанной реализации](symbols-1072.md#sym-1071946)

Комментарий исходника

```
~ Begin SAnimEditorBase Interface
```

<a id="sym-1071959"></a>

## SAnimStreamableEditor::PostUndo

Source/Editor/Persona/Private/SAnimStreamableEditor.h, строка 55 · prototype

```
void SAnimStreamableEditor::PostUndo(bool bSuccess)
```

[Разбор связанной реализации](symbols-1072.md#sym-1071950)

Комментарий исходника

```
FEditorUndoClient interface
```

<a id="sym-1071960"></a>

## SAnimStreamableEditor::PostRedo

Source/Editor/Persona/Private/SAnimStreamableEditor.h, строка 56 · prototype

```
void SAnimStreamableEditor::PostRedo(bool bSuccess)
```

[Разбор связанной реализации](symbols-1072.md#sym-1071951)

<a id="sym-1071961"></a>

## SAnimStreamableEditor::PostUndoRedo

Source/Editor/Persona/Private/SAnimStreamableEditor.h, строка 59 · prototype

```
void SAnimStreamableEditor::PostUndoRedo()
```

[Разбор связанной реализации](symbols-1072.md#sym-1071952)

Комментарий исходника

```
Post undo *
```

<a id="sym-1071962"></a>

## SAnimTimingNodeTooltip::Construct

Source/Editor/Persona/Private/SAnimTimingPanel.cpp, строка 41 · function

```
void SAnimTimingNodeTooltip::Construct(const FArguments & InArgs,const TSharedRef<FTimingRelevantElementBase> & InElement)
```

AST · строки 41–90

```
43 Записывает в Element значение InElement
44 Записывает в DescriptionBox значение SNew(SVerticalBox)
46 Объявляет — FArguments Args = InArgs;
47 Записывает в Args._TextMargin значение FMargin(1.0f)
48 Записывает в Args._BorderImage значение FAppStyle::GetBrush("ContentBrowser.TileViewToolTip.ToolTipBorder")
49 Записывает в Args._Content.Widget значение SNew(SBorder) .Padding(3) .BorderImage(FAppStyle::GetBrush("ContentBrowser.TileViewTooltip.NonContentBorder")) [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .Padding(0, 0, 0, 3) [ SNew(SBorder) .Padding(6) .BorderImage(FAppStyle::GetBrush("ContentBrowser.TileViewTooltip.ContentBorder")) [ SNew(SBox) .HAlign(HAlign_Left) [ SNew(STextBlock) .Text(FText::FromName(Element->GetTypeName())) .Font(FAppStyle::GetFontStyle("ContentBrowser.TileViewTooltip.NameFont")) ] ] ] + SVerticalBox::Slot() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .FillWidth(1.0f) [ SNew(SBorder) .Padding(3) .BorderImage(FAppStyle::GetBrush("ContentBrowser.TileViewTooltip.ContentBorder")) [ DescriptionBox.ToSharedRef() ] ] ] ]
89 Вызывает SToolTip::Construct(Args)
```

<a id="sym-1071963"></a>

## SAnimTimingNodeTooltip::OnOpening

Source/Editor/Persona/Private/SAnimTimingPanel.cpp, строка 92 · function

```
void SAnimTimingNodeTooltip::OnOpening()
```

AST · строки 92–122

```
94 Вызывает DescriptionBox->ClearChildren()
96 Объявляет — TMap<FString, FText> DescriptionItems;
97 Вызывает Element->GetDescriptionItems(DescriptionItems)
98 Перебор — for(TPair<FString, FText> ItemPair : DescriptionItems)
100   Операция — DescriptionBox->AddSlot() .AutoHeight() .Padding(0, 0, 3, 0) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() [ SNew(STextBlock) .Text(FText::Format(LOCTEXT("Item", "{0}: "), FText::FromString(ItemPair.Key))) .ColorAndOpacity(FSlateColor::UseSubduedForeground()) ] +SHorizontalBox::Slot() .AutoWidth() [ SNew(STextBlock) .Text(ItemPair.Value) .ColorAndOpacity(FSlateColor::UseForeground()) ] ]
```

<a id="sym-1071964"></a>

## SAnimTimingNode::Construct

Source/Editor/Persona/Private/SAnimTimingPanel.cpp, строка 128 · function

```
void SAnimTimingNode::Construct(const FArguments & InArgs)
```

AST · строки 128–181

```
130 Записывает в Element значение InArgs._InElement
132 Объявляет — const FSlateBrush* StyleInfo = FAppStyle::GetBrush(TEXT("SpecialEditableTextImageNormal"));
133 Объявляет — static FSlateFontInfo LabelFont = FCoreStyle::GetDefaultFontStyle("Regular", AnimTimingConstants::FontSize);
135 Объявляет — UPersonaOptions* EditorOptions = UPersonaOptions::StaticClass()->GetDefaultObject<UPersonaOptions>();
136 Вызывает check(EditorOptions)
139 Объявляет — FLinearColor NodeColour = FLinearColor::White;
140 Выбор ветви — switch(Element->GetType())
142   Ветка ENotifyTimingElementType::QueuedNotify
143   Ветка ENotifyTimingElementType::NotifyStateBegin
144   Ветка ENotifyTimingElementType::NotifyStateEnd
146     Записывает в NodeColour значение EditorOptions->NotifyTimingNodeColor
147     Выходит из ближайшего цикла или switch — break;
149   Ветка ENotifyTimingElementType::BranchPointNotify
151     Записывает в NodeColour значение EditorOptions->BranchingPointTimingNodeColor
152     Выходит из ближайшего цикла или switch — break;
154   Ветка ENotifyTimingElementType::Section
156     Записывает в NodeColour значение EditorOptions->SectionTimingNodeColor
157     Выходит из ближайшего цикла или switch — break;
159   Ветка default
160     Выходит из ближайшего цикла или switch — break;
163 Операция — this->ChildSlot [ SNew(SBorder) .BorderImage(StyleInfo) .BorderBackgroundColor(NodeColour) [ SNew(STextBlock) .Justification(ETextJustify::Center) .Text(FText::AsNumber(Element->TriggerIdx)) .Font(LabelFont) .ColorAndOpacity(FSlateColor(FLinearColor::Black)) ] ]
177 Если (InArgs._bUseTooltip)
179   Вызывает SetToolTip(SNew(SAnimTimingNodeTooltip, Element.ToSharedRef()))
```

<a id="sym-1071965"></a>

## SAnimTimingNode::ComputeDesiredSize

Source/Editor/Persona/Private/SAnimTimingPanel.cpp, строка 183 · function

```
FVector2D SAnimTimingNode::ComputeDesiredSize(float) const
```

AST · строки 183–190

```
186 Объявляет — const TSharedRef< FSlateFontMeasure > FontMeasureService = FSlateApplication::Get().GetRenderer()->GetFontMeasureService();
187 Объявляет — static FSlateFontInfo LabelFont = FCoreStyle::GetDefaultFontStyle("Regular", AnimTimingConstants::FontSize);
188 Объявляет — const float TextWidth = static_cast<float>(FontMeasureService->Measure(FString::FromInt(Element->TriggerIdx), LabelFont).X);
189 Возвращает FVector2D(FMath::Max(AnimTimingConstants::DefaultNodeSize, TextWidth), AnimTimingConstants::DefaultNodeSize)
```

<a id="sym-1071966"></a>

## SAnimTimingTrackNode::Construct

Source/Editor/Persona/Private/SAnimTimingPanel.cpp, строка 192 · function

```
void SAnimTimingTrackNode::Construct(const FArguments & InArgs)
```

AST · строки 192–214

```
194 Объявляет — const TAttribute<float> TimeAttr = TAttribute<float>::Create(TAttribute<float>::FGetter::CreateSP(InArgs._Element.ToSharedRef(), &FTimingRelevantElementBase::GetElementTime));
196 Вызывает STrackNode::Construct(STrackNode::FArguments() .ViewInputMin(InArgs._ViewInputMin) .ViewInputMax(InArgs._ViewInputMax) .DataStartPos(TimeAttr) .NodeName(InArgs._NodeName) .CenterOnPosition(true) .AllowDrag(false) .OverrideContent() [ SNew(SBox) .HAlign(HAlign_Center) [ SNew(SAnimTimingNode) .InElement(InArgs._Element) .bUseTooltip(InArgs._bUseTooltip) ] ] )
```

<a id="sym-1071967"></a>

## SAnimTimingPanel::Construct

Source/Editor/Persona/Private/SAnimTimingPanel.cpp, строка 216 · function

```
void SAnimTimingPanel::Construct(const FArguments & InArgs,const TSharedRef<FAnimModel_AnimMontage> & InModel)
```

AST · строки 216–248

```
218 Записывает в WeakModel значение InModel
220 Вызывает SAnimTrackPanel::Construct(SAnimTrackPanel::FArguments() .WidgetWidth(InArgs._WidgetWidth) .ViewInputMin(InArgs._ViewInputMin) .ViewInputMax(InArgs._ViewInputMax) .InputMin(InArgs._InputMin) .InputMax(InArgs._InputMax) .OnSetInputViewRange(InArgs._OnSetInputViewRange))
228 Записывает в AnimSequence значение InArgs._InSequence
230 Вызывает check(AnimSequence)
232 Операция — this->ChildSlot [ SAssignNew(PanelArea, SBorder) .BorderImage(FAppStyle::GetBrush("NoBorder")) .Padding(0.0f) .ColorAndOpacity(FLinearColor::White) ]
240 Вызывает Update()
243 Объявляет — ISkeletonEditorModule& SkeletonEditorModule = FModuleManager::LoadModuleChecked<ISkeletonEditorModule>("SkeletonEditor");
244 Объявляет — TSharedPtr<IEditableSkeleton> EditableSkeleton = SkeletonEditorModule.CreateEditableSkeleton(AnimSequence->GetSkeleton());
245 Вызывает EditableSkeleton->RegisterOnNotifiesChanged(FSimpleDelegate::CreateSP(this, &SAnimTimingPanel::RefreshTrackNodes))
247 Вызывает InModel->OnTracksChanged().Add(FSimpleDelegate::CreateSP(this, &SAnimTimingPanel::RefreshTrackNodes))
```

<a id="sym-1071968"></a>

## SAnimTimingPanel::Update

Source/Editor/Persona/Private/SAnimTimingPanel.cpp, строка 250 · function

```
void SAnimTimingPanel::Update()
```

AST · строки 250–271

```
252 Вызывает check(PanelArea.IsValid())
254 Объявляет — TSharedPtr<SVerticalBox> TimingSlots;
256 Вызывает PanelArea->SetContent(SAssignNew(TimingSlots, SVerticalBox))
258 Операция — TimingSlots->AddSlot() .AutoHeight() .VAlign(VAlign_Center) [ SAssignNew(Track, STimingTrack) .ViewInputMin(ViewInputMin) .ViewInputMax(ViewInputMax) .TrackMinValue(InputMin) .TrackMaxValue(InputMax) .TrackNumDiscreteValues(AnimSequence->GetNumberOfSampledKeys()) ]
270 Вызывает RefreshTrackNodes()
```

<a id="sym-1071969"></a>

## SAnimTimingPanel::Tick

Source/Editor/Persona/Private/SAnimTimingPanel.cpp, строка 273 · function

```
void SAnimTimingPanel::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

Передаёт управление SAnimTrackPanel::Tick с аргументами AllottedGeometry, InCurrentTime, InDeltaTime. Сам вызов записан как отдельная инструкция.

AST · строки 273–276

```
275 Вызывает SAnimTrackPanel::Tick(AllottedGeometry, InCurrentTime, InDeltaTime)
```

<a id="sym-1071970"></a>

## SAnimTimingPanel::RefreshTrackNodes

Source/Editor/Persona/Private/SAnimTimingPanel.cpp, строка 278 · function

```
void SAnimTimingPanel::RefreshTrackNodes()
```

AST · строки 278–303

```
280 Вызывает Elements.Empty()
281 Вызывает GetTimingRelevantElements(AnimSequence, Elements)
283 Вызывает Track->ClearTrack()
285 Объявляет — int32 NumElements = Elements.Num();
286 Цикл — for(int32 ElementIdx = 0 ; ElementIdx < NumElements ; ++ElementIdx)
288   Объявляет — TSharedPtr<FTimingRelevantElementBase> Element = Elements[ElementIdx];
289   Если (WeakModel.Pin()->IsTimingElementDisplayEnabled(Element->GetType()))
291     Вызывает Track->AddTrackNode( SNew(SAnimTimingTrackNode) .ViewInputMin(ViewInputMin) .ViewInputMax(ViewInputMax) .DataStartPos(Element.ToSharedRef(), &FTimingRelevantElementBase::GetElementTime) .NodeName(FString::FromInt(ElementIdx + 1)) .NodeColor(FLinearColor::Yellow) .Visibility(EVisibility::HitTestInvisible) .Element(Element) )
```

<a id="sym-1071971"></a>

## SAnimTimingPanel::IsElementDisplayEnabled

Source/Editor/Persona/Private/SAnimTimingPanel.cpp, строка 305 · function

```
bool SAnimTimingPanel::IsElementDisplayEnabled(ENotifyTimingElementType::Type ElementType) const
```

AST · строки 305–308

```
307 Возвращает WeakModel.Pin()->IsTimingElementDisplayEnabled(ElementType)
```

<a id="sym-1071972"></a>

## SAnimTimingPanel::OnElementDisplayEnabledChanged

Source/Editor/Persona/Private/SAnimTimingPanel.cpp, строка 310 · function

```
void SAnimTimingPanel::OnElementDisplayEnabledChanged(ENotifyTimingElementType::Type ElementType)
```

AST · строки 310–314

```
312 Вызывает WeakModel.Pin()->ToggleTimingElementDisplayEnabled(ElementType)
313 Вызывает Update()
```

<a id="sym-1071973"></a>

## SAnimTimingPanel::IsElementDisplayChecked

Source/Editor/Persona/Private/SAnimTimingPanel.cpp, строка 316 · function

```
ECheckBoxState SAnimTimingPanel::IsElementDisplayChecked(ENotifyTimingElementType::Type ElementType) const
```

AST · строки 316–319

```
318 Возвращает WeakModel.Pin()->IsTimingElementDisplayEnabled(ElementType) ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-1071974"></a>

## SAnimTimingPanel::IsElementDisplayVisible

Source/Editor/Persona/Private/SAnimTimingPanel.cpp, строка 321 · function

```
EVisibility SAnimTimingPanel::IsElementDisplayVisible(ENotifyTimingElementType::Type ElementType) const
```

AST · строки 321–324

```
323 Возвращает WeakModel.Pin()->IsTimingElementDisplayEnabled(ElementType) ? EVisibility::Visible : EVisibility::Hidden
```

<a id="sym-1071975"></a>

## SAnimTimingPanel::GetTimingRelevantElements

Source/Editor/Persona/Private/SAnimTimingPanel.cpp, строка 326 · function

```
void SAnimTimingPanel::GetTimingRelevantElements(UAnimSequenceBase * Sequence,TArray<TSharedPtr<FTimingRelevantElementBase>> & Elements)
```

AST · строки 326–380

```
328 Если (Sequence)
331   Объявляет — int32 NumNotifies = Sequence->Notifies.Num();
332   Цикл — for(int32 NotifyIdx = 0 ; NotifyIdx < NumNotifies ; ++NotifyIdx)
334     Объявляет — FAnimNotifyEvent& Notify = Sequence->Notifies[NotifyIdx];
336     Объявляет — FTimingRelevantElement_Notify* Element = new FTimingRelevantElement_Notify;
337     Записывает в Element->Sequence значение Sequence
338     Записывает в Element->NotifyIndex значение NotifyIdx
339     Вызывает Elements.Add(TSharedPtr<FTimingRelevantElementBase>(Element))
341     Если (Notify.NotifyStateClass)
344       Объявляет — FTimingRelevantElement_NotifyStateEnd* EndElement = new FTimingRelevantElement_NotifyStateEnd;
345       Записывает в EndElement->Sequence значение Sequence
346       Записывает в EndElement->NotifyIndex значение NotifyIdx
347       Вызывает Elements.Add(TSharedPtr<FTimingRelevantElementBase>(EndElement))
352   Если (UAnimMontage* Montage = Cast<UAnimMontage>(Sequence))
355     Объявляет — int32 NumSections = Montage->CompositeSections.Num();
357     Цикл — for(int32 SectionIdx = 0 ; SectionIdx < NumSections ; ++SectionIdx)
359       Объявляет — FCompositeSection& Section = Montage->CompositeSections[SectionIdx];
361       Объявляет — FTimingRelevantElement_Section* Element = new FTimingRelevantElement_Section;
362       Записывает в Element->Montage значение Montage
363       Записывает в Element->SectionIdx значение SectionIdx
364       Вызывает Elements.Add(TSharedPtr<FTimingRelevantElementBase>(Element))
369   Вызывает Elements.Sort([](const TSharedPtr<FTimingRelevantElementBase>& A, const TSharedPtr<FTimingRelevantElementBase>& B) { return A->Compare(*B); })
374   Объявляет — int32 NumElements = Elements.Num();
375   Цикл — for(int32 Idx = 0 ; Idx < NumElements ; ++Idx)
377     Записывает в Elements[Idx]->TriggerIdx значение Idx
```

<a id="sym-1071976"></a>

## SAnimTimingPanel::GetTimingRelevantElements::__anon2ba00eed0102

Source/Editor/Persona/Private/SAnimTimingPanel.cpp, строка 370 · function

```
SAnimTimingPanel::GetTimingRelevantElements::__anon2ba00eed0102(const TSharedPtr<FTimingRelevantElementBase>& A, const TSharedPtr<FTimingRelevantElementBase>& B)
```

Лямбда AST · строки 370–372

```
369 Захват лямбды — []
371 Возвращает A->Compare(*B)
```

<a id="sym-1071977"></a>

## FTimingRelevantElement_Section::GetTypeName

Source/Editor/Persona/Private/SAnimTimingPanel.cpp, строка 382 · function

```
FName FTimingRelevantElement_Section::GetTypeName()
```

Возвращает результат FName с аргументами "Montage Section". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 382–385

```
384 Возвращает FName("Montage Section")
```

<a id="sym-1071978"></a>

## FTimingRelevantElement_Section::GetElementTime

Source/Editor/Persona/Private/SAnimTimingPanel.cpp, строка 387 · function

```
float FTimingRelevantElement_Section::GetElementTime() const
```

AST с фрагментами · строки 387–395

```
389 Вызывает check(Montage)
390 Если (Montage->CompositeSections.IsValidIndex(SectionIdx))
392   Возвращает Montage->CompositeSections[SectionIdx].GetTime()
394 Возвращает -1.0f
```

<a id="sym-1071979"></a>

## FTimingRelevantElement_Section::GetType

Source/Editor/Persona/Private/SAnimTimingPanel.cpp, строка 397 · function

```
ENotifyTimingElementType::Type FTimingRelevantElement_Section::GetType()
```

AST · строки 397–400

```
399 Возвращает ENotifyTimingElementType::Section
```

<a id="sym-1071980"></a>

## FTimingRelevantElement_Section::GetDescriptionItems

Source/Editor/Persona/Private/SAnimTimingPanel.cpp, строка 402 · function

```
void FTimingRelevantElement_Section::GetDescriptionItems(TMap<FString,FText> & Items)
```

AST · строки 402–421

```
404 Вызывает check(Montage)
405 Если (Montage->CompositeSections.IsValidIndex(SectionIdx))
407   Объявляет — FCompositeSection& Section = Montage->CompositeSections[SectionIdx];
409   Вызывает Items.Add(LOCTEXT("SectionName", "Name").ToString(), FText::FromName(Section.SectionName))
410   Если (GetDefault<UPersonaOptions>()->TimelineDisplayFormat == EFrameNumberDisplayFormats::Frames)
412     Вызывает Items.Add(LOCTEXT("SectionTriggerFrame", "Trigger Frame").ToString(), FText::Format(LOCTEXT("SectionTriggerFrameValue", "{0}"), FText::AsNumber(Montage->GetFrameAtTime(Section.GetTime()))))
414   Иначе
416     Объявляет — FNumberFormattingOptions NumberOptions;
417     Записывает в NumberOptions.MinimumFractionalDigits значение 3
418     Вызывает Items.Add(LOCTEXT("SectionTriggerTime", "Trigger Time").ToString(), FText::Format(LOCTEXT("SectionTriggerTimeValue", "{0}s"), FText::AsNumber(Section.GetTime(), &NumberOptions)))
```

<a id="sym-1071981"></a>

## FTimingRelevantElement_Notify::GetTypeName

Source/Editor/Persona/Private/SAnimTimingPanel.cpp, строка 423 · function

```
FName FTimingRelevantElement_Notify::GetTypeName()
```

AST · строки 423–439

```
425 Объявляет — FName TypeName;
426 Выбор ветви — switch(GetType())
428   Ветка ENotifyTimingElementType::NotifyStateBegin
429     Записывает в TypeName значение FName("Notify State (Begin)")
430     Выходит из ближайшего цикла или switch — break;
431   Ветка ENotifyTimingElementType::BranchPointNotify
432     Записывает в TypeName значение FName("Branching Point")
433     Выходит из ближайшего цикла или switch — break;
434   Ветка default
435     Записывает в TypeName значение FName("Notify")
438 Возвращает TypeName
```

<a id="sym-1071982"></a>

## FTimingRelevantElement_Notify::GetElementTime

Source/Editor/Persona/Private/SAnimTimingPanel.cpp, строка 441 · function

```
float FTimingRelevantElement_Notify::GetElementTime() const
```

AST · строки 441–449

```
443 Вызывает check(Sequence)
444 Если (Sequence->Notifies.IsValidIndex(NotifyIndex))
446   Возвращает Sequence->Notifies[NotifyIndex].GetTriggerTime()
448 Возвращает -1.0f
```

<a id="sym-1071983"></a>

## FTimingRelevantElement_Notify::GetType

Source/Editor/Persona/Private/SAnimTimingPanel.cpp, строка 451 · function

```
ENotifyTimingElementType::Type FTimingRelevantElement_Notify::GetType()
```

AST · строки 451–476

```
453 Вызывает check(Sequence)
454 Если (Sequence->Notifies.IsValidIndex(NotifyIndex))
456   Объявляет — FAnimNotifyEvent& Event = Sequence->Notifies[NotifyIndex];
458   Если (Event.IsBranchingPoint())
460     Возвращает ENotifyTimingElementType::BranchPointNotify
462   Иначе
464     Если (Event.NotifyStateClass)
466       Возвращает ENotifyTimingElementType::NotifyStateBegin
468     Иначе
470       Возвращает ENotifyTimingElementType::QueuedNotify
475 Возвращает ENotifyTimingElementType::Max
```

<a id="sym-1071984"></a>

## FTimingRelevantElement_Notify::GetDescriptionItems

Source/Editor/Persona/Private/SAnimTimingPanel.cpp, строка 478 · function

```
void FTimingRelevantElement_Notify::GetDescriptionItems(TMap<FString,FText> & Items)
```

AST · строки 478–507

```
480 Вызывает check(Sequence)
481 Если (Sequence->Notifies.IsValidIndex(NotifyIndex))
483   Объявляет — FAnimNotifyEvent& Event = Sequence->Notifies[NotifyIndex];
485   Объявляет — FNumberFormattingOptions NumberOptions;
486   Записывает в NumberOptions.MinimumFractionalDigits значение 3
488   Вызывает Items.Add(LOCTEXT("NotifyName", "Name").ToString(), FText::FromName(Event.NotifyName))
490   Если (GetDefault<UPersonaOptions>()->TimelineDisplayFormat == EFrameNumberDisplayFormats::Frames)
492     Вызывает Items.Add(LOCTEXT("NotifyTriggerFrame", "Trigger Frame").ToString(), FText::Format(LOCTEXT("NotifyTriggerFrame_Val", "{0}"), FText::AsNumber(Sequence->GetFrameAtTime(Event.GetTime()))))
494   Иначе
496     Вызывает Items.Add(LOCTEXT("NotifyTriggerTime", "Trigger Time").ToString(), FText::Format(LOCTEXT("NotifyTriggerTime_Val", "{0}s"), FText::AsNumber(Event.GetTime(), &NumberOptions)))
500   Вызывает Items.Add(LOCTEXT("TrackIdx", "Track").ToString(), FText::AsNumber(Event.TrackIndex + 1))
502   Если (Event.NotifyStateClass)
504     Вызывает Items.Add(LOCTEXT("NotifyDuration", "Duration").ToString(), FText::Format(LOCTEXT("NotifyDuration_Val", "{0}s"), FText::AsNumber(Event.GetDuration(), &NumberOptions)))
```

<a id="sym-1071985"></a>

## FTimingRelevantElement_Notify::GetElementSortPriority

Source/Editor/Persona/Private/SAnimTimingPanel.cpp, строка 509 · function

```
int32 FTimingRelevantElement_Notify::GetElementSortPriority() const
```

AST · строки 509–518

```
511 Вызывает check(Sequence)
512 Если (Sequence->Notifies.IsValidIndex(NotifyIndex))
514   Объявляет — FAnimNotifyEvent& Event = Sequence->Notifies[NotifyIndex];
515   Возвращает Event.TrackIndex
517 Возвращает 0
```

<a id="sym-1071986"></a>

## FTimingRelevantElement_NotifyStateEnd::GetTypeName

Source/Editor/Persona/Private/SAnimTimingPanel.cpp, строка 520 · function

```
FName FTimingRelevantElement_NotifyStateEnd::GetTypeName()
```

AST · строки 520–523

```
522 Возвращает FName("Notify State (End)")
```

<a id="sym-1071987"></a>

## FTimingRelevantElement_NotifyStateEnd::GetElementTime

Source/Editor/Persona/Private/SAnimTimingPanel.cpp, строка 525 · function

```
float FTimingRelevantElement_NotifyStateEnd::GetElementTime() const
```

AST · строки 525–537

```
527 Вызывает check(Sequence)
528 Если (Sequence->Notifies.IsValidIndex(NotifyIndex))
530   Объявляет — FAnimNotifyEvent& Event = Sequence->Notifies[NotifyIndex];
531   Если (Event.NotifyStateClass)
533     Возвращает Event.GetEndTriggerTime()
536 Возвращает -1.0f
```

<a id="sym-1071988"></a>

## FTimingRelevantElement_NotifyStateEnd::GetType

Source/Editor/Persona/Private/SAnimTimingPanel.cpp, строка 539 · function

```
ENotifyTimingElementType::Type FTimingRelevantElement_NotifyStateEnd::GetType()
```

AST · строки 539–542

```
541 Возвращает ENotifyTimingElementType::NotifyStateEnd
```

<a id="sym-1071989"></a>

## FTimingRelevantElement_Notify::GetTypeName

Source/Editor/Persona/Private/SAnimTimingPanel.h, строка 29 · prototype

```
FName FTimingRelevantElement_Notify::GetTypeName()
```

[Разбор связанной реализации](symbols-1072.md#sym-1071981)

<a id="sym-1071990"></a>

## FTimingRelevantElement_Notify::GetElementTime

Source/Editor/Persona/Private/SAnimTimingPanel.h, строка 30 · prototype

```
float FTimingRelevantElement_Notify::GetElementTime() const
```

[Разбор связанной реализации](symbols-1072.md#sym-1071982)

<a id="sym-1071991"></a>

## FTimingRelevantElement_Notify::GetElementSortPriority

Source/Editor/Persona/Private/SAnimTimingPanel.h, строка 31 · prototype

```
int32 FTimingRelevantElement_Notify::GetElementSortPriority() const
```

[Разбор связанной реализации](symbols-1072.md#sym-1071985)

<a id="sym-1071992"></a>

## FTimingRelevantElement_Notify::GetType

Source/Editor/Persona/Private/SAnimTimingPanel.h, строка 32 · prototype

```
ENotifyTimingElementType::Type FTimingRelevantElement_Notify::GetType()
```

[Разбор связанной реализации](symbols-1072.md#sym-1071983)

<a id="sym-1071993"></a>

## FTimingRelevantElement_Notify::GetDescriptionItems

Source/Editor/Persona/Private/SAnimTimingPanel.h, строка 33 · prototype

```
void FTimingRelevantElement_Notify::GetDescriptionItems(TMap<FString,FText> & Items)
```

[Разбор связанной реализации](symbols-1072.md#sym-1071984)

<a id="sym-1071994"></a>

## FTimingRelevantElement_NotifyStateEnd::GetTypeName

Source/Editor/Persona/Private/SAnimTimingPanel.h, строка 39 · prototype

```
FName FTimingRelevantElement_NotifyStateEnd::GetTypeName()
```

[Разбор связанной реализации](symbols-1072.md#sym-1071986)

<a id="sym-1071995"></a>

## FTimingRelevantElement_NotifyStateEnd::GetElementTime

Source/Editor/Persona/Private/SAnimTimingPanel.h, строка 40 · prototype

```
float FTimingRelevantElement_NotifyStateEnd::GetElementTime() const
```

[Разбор связанной реализации](symbols-1072.md#sym-1071987)

<a id="sym-1071996"></a>

## FTimingRelevantElement_NotifyStateEnd::GetType

Source/Editor/Persona/Private/SAnimTimingPanel.h, строка 41 · prototype

```
ENotifyTimingElementType::Type FTimingRelevantElement_NotifyStateEnd::GetType()
```

[Разбор связанной реализации](symbols-1072.md#sym-1071988)

<a id="sym-1071997"></a>

## FTimingRelevantElement_Section::GetTypeName

Source/Editor/Persona/Private/SAnimTimingPanel.h, строка 49 · prototype

```
FName FTimingRelevantElement_Section::GetTypeName()
```

[Разбор связанной реализации](symbols-1072.md#sym-1071977)

<a id="sym-1071998"></a>

## FTimingRelevantElement_Section::GetElementTime

Source/Editor/Persona/Private/SAnimTimingPanel.h, строка 50 · prototype

```
float FTimingRelevantElement_Section::GetElementTime() const
```

[Разбор связанной реализации](symbols-1072.md#sym-1071978)

<a id="sym-1071999"></a>

## FTimingRelevantElement_Section::GetType

Source/Editor/Persona/Private/SAnimTimingPanel.h, строка 51 · prototype

```
ENotifyTimingElementType::Type FTimingRelevantElement_Section::GetType()
```

[Разбор связанной реализации](symbols-1072.md#sym-1071979)

<a id="sym-1072000"></a>

## FTimingRelevantElement_Section::GetDescriptionItems

Source/Editor/Persona/Private/SAnimTimingPanel.h, строка 52 · prototype

```
void FTimingRelevantElement_Section::GetDescriptionItems(TMap<FString,FText> & Items)
```

[Разбор связанной реализации](symbols-1072.md#sym-1071980)

