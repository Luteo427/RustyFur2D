# Записи 165001–166000

[По модулям](README.md) · [Предыдущий том](symbols-0165.md) · [Следующий том](symbols-0167.md)

<a id="sym-165001"></a>

## SColorGradingColorWheel::Construct

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Private/SColorGradingColorWheel.h, строка 48 · prototype

```
void SColorGradingColorWheel::Construct(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-0165.md#sym-164956)

<a id="sym-165002"></a>

## SColorGradingColorWheel::SetColorPropertyHandle

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Private/SColorGradingColorWheel.h, строка 51 · prototype

```
void SColorGradingColorWheel::SetColorPropertyHandle(TSharedPtr<IPropertyHandle> InColorPropertyHandle)
```

[Разбор связанной реализации](symbols-0165.md#sym-164957)

Комментарий исходника

```
Sets the property handle for the color property to edit with this color wheel
```

<a id="sym-165003"></a>

## SColorGradingColorWheel::SetHeaderContent

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Private/SColorGradingColorWheel.h, строка 54 · prototype

```
void SColorGradingColorWheel::SetHeaderContent(const TSharedRef<SWidget> & HeaderContent)
```

[Разбор связанной реализации](symbols-0165.md#sym-164958)

Комментарий исходника

```
Sets the widget to display as the header of the color wheel
```

<a id="sym-165004"></a>

## SColorGradingColorWheel::PostUndo

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Private/SColorGradingColorWheel.h, строка 57 · prototype

```
void SColorGradingColorWheel::PostUndo(bool bSuccess)
```

[Разбор связанной реализации](symbols-0165.md#sym-164959)

Комментарий исходника

```
~ Begin FEditorUndoClient Interface
```

<a id="sym-165005"></a>

## SColorGradingColorWheel::PostRedo

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Private/SColorGradingColorWheel.h, строка 58 · prototype

```
void SColorGradingColorWheel::PostRedo(bool bSuccess)
```

[Разбор связанной реализации](symbols-0165.md#sym-164960)

<a id="sym-165006"></a>

## SColorGradingColorWheel::OnPropertyValueChanged

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Private/SColorGradingColorWheel.h, строка 62 · prototype

```
void SColorGradingColorWheel::OnPropertyValueChanged(UObject * Object,FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0165.md#sym-164961)

Комментарий исходника

```
Called when any property changes
```

<a id="sym-165007"></a>

## SColorGradingColorWheel::CreateColorGradingPicker

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Private/SColorGradingColorWheel.h, строка 65 · prototype

```
TSharedRef<SWidget> SColorGradingColorWheel::CreateColorGradingPicker()
```

Реализация для этой записи пока не установлена.

<a id="sym-165008"></a>

## SColorGradingColorWheel::CreateColorComponentSliders

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Private/SColorGradingColorWheel.h, строка 66 · prototype

```
TSharedRef<SWidget> SColorGradingColorWheel::CreateColorComponentSliders()
```

[Разбор связанной реализации](symbols-0165.md#sym-164963)

<a id="sym-165009"></a>

## SColorGradingColorWheel::GetColorPropertyMetadata

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Private/SColorGradingColorWheel.h, строка 68 · prototype

```
FColorPropertyMetadata SColorGradingColorWheel::GetColorPropertyMetadata() const
```

[Разбор связанной реализации](symbols-0165.md#sym-164964)

<a id="sym-165010"></a>

## SColorGradingColorWheel::IsPropertyEnabled

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Private/SColorGradingColorWheel.h, строка 70 · prototype

```
bool SColorGradingColorWheel::IsPropertyEnabled() const
```

[Разбор связанной реализации](symbols-0165.md#sym-164965)

<a id="sym-165011"></a>

## SColorGradingColorWheel::GetSlidersVisibility

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Private/SColorGradingColorWheel.h, строка 71 · prototype

```
EVisibility SColorGradingColorWheel::GetSlidersVisibility() const
```

[Разбор связанной реализации](symbols-0165.md#sym-164966)

<a id="sym-165012"></a>

## SColorGradingColorWheel::GetShortLayoutVisibility

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Private/SColorGradingColorWheel.h, строка 72 · prototype

```
EVisibility SColorGradingColorWheel::GetShortLayoutVisibility() const
```

[Разбор связанной реализации](symbols-0165.md#sym-164967)

<a id="sym-165013"></a>

## SColorGradingColorWheel::GetTallLayoutVisibility

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Private/SColorGradingColorWheel.h, строка 73 · prototype

```
EVisibility SColorGradingColorWheel::GetTallLayoutVisibility() const
```

[Разбор связанной реализации](symbols-0165.md#sym-164968)

<a id="sym-165014"></a>

## SColorGradingColorWheel::GetMaxWheelWidth

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Private/SColorGradingColorWheel.h, строка 74 · prototype

```
int32 SColorGradingColorWheel::GetMaxWheelWidth() const
```

[Разбор связанной реализации](symbols-0165.md#sym-164969)

<a id="sym-165015"></a>

## SColorGradingColorWheel::ShouldUseTallLayout

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Private/SColorGradingColorWheel.h, строка 75 · prototype

```
bool SColorGradingColorWheel::ShouldUseTallLayout() const
```

[Разбор связанной реализации](symbols-0165.md#sym-164970)

<a id="sym-165016"></a>

## SColorGradingColorWheel::GetColor

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Private/SColorGradingColorWheel.h, строка 77 · prototype

```
bool SColorGradingColorWheel::GetColor(FVector4 & OutCurrentColor)
```

[Разбор связанной реализации](symbols-0165.md#sym-164971)

<a id="sym-165017"></a>

## SColorGradingColorWheel::CommitColor

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Private/SColorGradingColorWheel.h, строка 78 · prototype

```
void SColorGradingColorWheel::CommitColor(FVector4 & NewValue,bool bShouldCommitValueChanges)
```

[Разбор связанной реализации](symbols-0165.md#sym-164972)

<a id="sym-165018"></a>

## SColorGradingColorWheel::TransactColorValue

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Private/SColorGradingColorWheel.h, строка 79 · prototype

```
void SColorGradingColorWheel::TransactColorValue()
```

[Разбор связанной реализации](symbols-0165.md#sym-164973)

<a id="sym-165019"></a>

## SColorGradingColorWheel::RecalculateHSVColor

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Private/SColorGradingColorWheel.h, строка 80 · prototype

```
void SColorGradingColorWheel::RecalculateHSVColor()
```

[Разбор связанной реализации](symbols-0165.md#sym-164974)

<a id="sym-165020"></a>

## SColorGradingColorWheel::BeginUsingColorPickerSlider

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Private/SColorGradingColorWheel.h, строка 82 · prototype

```
void SColorGradingColorWheel::BeginUsingColorPickerSlider()
```

[Разбор связанной реализации](symbols-0165.md#sym-164975)

<a id="sym-165021"></a>

## SColorGradingColorWheel::EndUsingColorPickerSlider

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Private/SColorGradingColorWheel.h, строка 83 · prototype

```
void SColorGradingColorWheel::EndUsingColorPickerSlider()
```

[Разбор связанной реализации](symbols-0165.md#sym-164976)

<a id="sym-165022"></a>

## SColorGradingColorWheel::BeginUsingComponentSlider

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Private/SColorGradingColorWheel.h, строка 84 · prototype

```
void SColorGradingColorWheel::BeginUsingComponentSlider(uint32 ComponentIndex)
```

[Разбор связанной реализации](symbols-0165.md#sym-164977)

<a id="sym-165023"></a>

## SColorGradingColorWheel::EndUsingComponentSlider

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Private/SColorGradingColorWheel.h, строка 85 · prototype

```
void SColorGradingColorWheel::EndUsingComponentSlider(float NewValue,uint32 ComponentIndex)
```

[Разбор связанной реализации](symbols-0165.md#sym-164978)

<a id="sym-165024"></a>

## SColorGradingColorWheel::GetComponent

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Private/SColorGradingColorWheel.h, строка 87 · prototype

```
UE::ColorGrading::EColorGradingComponent SColorGradingColorWheel::GetComponent(uint32 ComponentIndex) const
```

[Разбор связанной реализации](symbols-0165.md#sym-164979)

<a id="sym-165025"></a>

## SColorGradingColorWheel::GetComponentValue

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Private/SColorGradingColorWheel.h, строка 88 · prototype

```
TOptional<float> SColorGradingColorWheel::GetComponentValue(uint32 ComponentIndex) const
```

[Разбор связанной реализации](symbols-0165.md#sym-164980)

<a id="sym-165026"></a>

## SColorGradingColorWheel::SetComponentValue

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Private/SColorGradingColorWheel.h, строка 89 · prototype

```
void SColorGradingColorWheel::SetComponentValue(float NewValue,uint32 ComponentIndex)
```

[Разбор связанной реализации](symbols-0165.md#sym-164981)

<a id="sym-165027"></a>

## SColorGradingColorWheel::ComponentSupportsDynamicSliderValue

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Private/SColorGradingColorWheel.h, строка 91 · prototype

```
bool SColorGradingColorWheel::ComponentSupportsDynamicSliderValue(bool bDefaultValue,uint32 ComponentIndex) const
```

[Разбор связанной реализации](symbols-0165.md#sym-164982)

<a id="sym-165028"></a>

## SColorGradingColorWheel::UpdateComponentDynamicSliderMinValue

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Private/SColorGradingColorWheel.h, строка 92 · prototype

```
void SColorGradingColorWheel::UpdateComponentDynamicSliderMinValue(float NewValue,TWeakPtr<SWidget> SourceWidget,bool bIsOriginator,bool bUpdateOnlyIfLower)
```

[Разбор связанной реализации](symbols-0165.md#sym-164983)

<a id="sym-165029"></a>

## SColorGradingColorWheel::UpdateComponentDynamicSliderMaxValue

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Private/SColorGradingColorWheel.h, строка 93 · prototype

```
void SColorGradingColorWheel::UpdateComponentDynamicSliderMaxValue(float NewValue,TWeakPtr<SWidget> SourceWidget,bool bIsOriginator,bool bUpdateOnlyIfHigher)
```

[Разбор связанной реализации](symbols-0165.md#sym-164984)

<a id="sym-165030"></a>

## SColorGradingColorWheel::GetComponentMaxValue

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Private/SColorGradingColorWheel.h, строка 95 · prototype

```
TOptional<float> SColorGradingColorWheel::GetComponentMaxValue(TOptional<float> DefaultValue,uint32 ComponentIndex) const
```

[Разбор связанной реализации](symbols-0165.md#sym-164985)

<a id="sym-165031"></a>

## SColorGradingColorWheel::GetComponentMinSliderValue

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Private/SColorGradingColorWheel.h, строка 96 · prototype

```
TOptional<float> SColorGradingColorWheel::GetComponentMinSliderValue(TOptional<float> DefaultValue,uint32 ComponentIndex) const
```

[Разбор связанной реализации](symbols-0165.md#sym-164986)

<a id="sym-165032"></a>

## SColorGradingColorWheel::GetComponentMaxSliderValue

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Private/SColorGradingColorWheel.h, строка 97 · prototype

```
TOptional<float> SColorGradingColorWheel::GetComponentMaxSliderValue(TOptional<float> DefaultValue,uint32 ComponentIndex) const
```

[Разбор связанной реализации](symbols-0165.md#sym-164987)

<a id="sym-165033"></a>

## SColorGradingColorWheel::GetComponentSliderDeltaValue

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Private/SColorGradingColorWheel.h, строка 98 · prototype

```
float SColorGradingColorWheel::GetComponentSliderDeltaValue(float DefaultValue,uint32 ComponentIndex) const
```

[Разбор связанной реализации](symbols-0165.md#sym-164988)

<a id="sym-165034"></a>

## SColorGradingColorWheel::GetMetadataMinValue

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Private/SColorGradingColorWheel.h, строка 100 · prototype

```
TOptional<float> SColorGradingColorWheel::GetMetadataMinValue() const
```

[Разбор связанной реализации](symbols-0165.md#sym-164989)

<a id="sym-165035"></a>

## SColorGradingColorWheel::GetMetadataMaxValue

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Private/SColorGradingColorWheel.h, строка 101 · prototype

```
TOptional<float> SColorGradingColorWheel::GetMetadataMaxValue() const
```

[Разбор связанной реализации](symbols-0165.md#sym-164990)

<a id="sym-165036"></a>

## SColorGradingColorWheel::GetMetadataSliderMinValue

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Private/SColorGradingColorWheel.h, строка 102 · prototype

```
TOptional<float> SColorGradingColorWheel::GetMetadataSliderMinValue() const
```

[Разбор связанной реализации](symbols-0165.md#sym-164991)

<a id="sym-165037"></a>

## SColorGradingColorWheel::GetMetadataSliderMaxValue

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Private/SColorGradingColorWheel.h, строка 103 · prototype

```
TOptional<float> SColorGradingColorWheel::GetMetadataSliderMaxValue() const
```

[Разбор связанной реализации](symbols-0165.md#sym-164992)

<a id="sym-165038"></a>

## SColorGradingColorWheel::GetMetadataDelta

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Private/SColorGradingColorWheel.h, строка 104 · prototype

```
float SColorGradingColorWheel::GetMetadataDelta() const
```

[Разбор связанной реализации](symbols-0165.md#sym-164993)

<a id="sym-165039"></a>

## SColorGradingColorWheel::GetMetadataShiftMultiplier

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Private/SColorGradingColorWheel.h, строка 105 · prototype

```
float SColorGradingColorWheel::GetMetadataShiftMultiplier() const
```

[Разбор связанной реализации](symbols-0165.md#sym-164994)

<a id="sym-165040"></a>

## SColorGradingColorWheel::GetMetadataCtrlMultiplier

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Private/SColorGradingColorWheel.h, строка 106 · prototype

```
float SColorGradingColorWheel::GetMetadataCtrlMultiplier() const
```

[Разбор связанной реализации](symbols-0165.md#sym-164995)

<a id="sym-165041"></a>

## SColorGradingColorWheel::GetMetadataSupportDynamicSliderMinValue

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Private/SColorGradingColorWheel.h, строка 107 · prototype

```
bool SColorGradingColorWheel::GetMetadataSupportDynamicSliderMinValue() const
```

[Разбор связанной реализации](symbols-0165.md#sym-164996)

<a id="sym-165042"></a>

## SColorGradingColorWheel::GetMetadataSupportDynamicSliderMaxValue

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Private/SColorGradingColorWheel.h, строка 108 · prototype

```
bool SColorGradingColorWheel::GetMetadataSupportDynamicSliderMaxValue() const
```

[Разбор связанной реализации](symbols-0165.md#sym-164997)

<a id="sym-165043"></a>

## SColorGradingColorWheelPanel::~SColorGradingColorWheelPanel

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Private/SColorGradingColorWheelPanel.cpp, строка 24 · function

```
SColorGradingColorWheelPanel::~SColorGradingColorWheelPanel()
```

AST · строки 24–31

```
26 Если (ColorGradingDataModel)
28   Вызывает ColorGradingDataModel->OnColorGradingGroupSelectionChanged().RemoveAll(this)
29   Вызывает ColorGradingDataModel->OnColorGradingElementSelectionChanged().RemoveAll(this)
```

<a id="sym-165044"></a>

## SColorGradingColorWheelPanel::Construct

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Private/SColorGradingColorWheelPanel.cpp, строка 33 · function

```
void SColorGradingColorWheelPanel::Construct(const FArguments & InArgs)
```

AST · строки 33–216

```
35 Записывает в ColorGradingDataModel значение InArgs._ColorGradingDataModelSource
37 Если (ColorGradingDataModel)
39   Вызывает ColorGradingDataModel->OnColorGradingGroupSelectionChanged().AddSP(this, &SColorGradingColorWheelPanel::OnColorGradingGroupSelectionChanged)
40   Вызывает ColorGradingDataModel->OnColorGradingElementSelectionChanged().AddSP(this, &SColorGradingColorWheelPanel::OnColorGradingElementSelectionChanged)
43 Вызывает ColorWheels.AddDefaulted(NumColorWheels)
45 Цикл — for (int32 Index = 0; Index < NumColorWheels; ++Index)
46   Операция — ChildSlot [ SNew(SVerticalBox) // Message indicating that multi select is unavailable in this panel + SVerticalBox::Slot() [ SNew(SBox) .Visibility(this, &SColorGradingColorWheelPanel::GetMultiSelectWarningVisibility) .HAlign(EHorizontalAlignment::HAlign_Center) .VAlign(EVerticalAlignment::VAlign_Center) [ SNew(STextBlock) .Text(LOCTEXT("MultiSelectWarning", "Multi-select editing is unavailable in the Color Grading panel.")) ] ] // Color wheel panel + SVerticalBox::Slot() [ SNew(SSplitter) .Orientation(Orient_Horizontal) .PhysicalSplitterHandleSize(2.0f) .HitDetectionSplitterHandleSize(5.0f) .Style(FAppStyle::Get(), "DetailsView.Splitter") .Visibility(this, &SColorGradingColorWheelPanel::GetColorWheelPanelVisibility) + SSplitter::Slot() .Value(0.8f) [ SNew(SVerticalBox) // Toolbar slot + SVerticalBox::Slot() .AutoHeight() .Padding(6, 4) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() [ SAssignNew(ColorGradingGroupPropertyBox, SBox) ] + SHorizontalBox::Slot() .FillWidth(1.0f) [ SNew(SSpacer) ] + SHorizontalBox::Slot() .AutoWidth() [ SAssignNew(ColorGradingElementsToolBarBox, SHorizontalBox) ] + SHorizontalBox::Slot() .FillWidth(1.0f) [ SNew(SSpacer) ] + SHorizontalBox::Slot() .AutoWidth() [ MakeColorDisplayModeCheckbox() ] ] + SVerticalBox::Slot() .AutoHeight() [ SNew(SSeparator) .Thickness(2.0f) ] + SVerticalBox::Slot() .FillHeight(1.0f) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .FillWidth(1.0f) .HAlign(HAlign_Fill) [ SAssignNew(ColorWheels[0], SColorGradingColorWheel) .ColorDisplayMode(UE::ColorGrading::EColorGradingColorDisplayMode::RGB) // Offset wheel is locked to RGB mode ] + SHorizontalBox::Slot() .AutoWidth() [ SNew(SSeparator) .Orientation(EOrientation::Orient_Vertical) .Thickness(2.0f) ] + SHorizontalBox::Slot() .FillWidth(1.0f) .HAlign(HAlign_Fill) [ SAssignNew(ColorWheels[1], SColorGradingColorWheel) .ColorDisplayMode(this, &SColorGradingColorWheelPanel::GetColorDisplayMode) ] + SHorizontalBox::Slot() .AutoWidth() [ SNew(SSeparator) .Orientation(EOrientation::Orient_Vertical) .Thickness(2.0f) ] + SHorizontalBox::Slot() .FillWidth(1.0f) .HAlign(HAlign_Fill) [ SAssignNew(ColorWheels[2], SColorGradingColorWheel) .ColorDisplayMode(this, &SColorGradingColorWheelPanel::GetColorDisplayMode) ] + SHorizontalBox::Slot() .AutoWidth() [ SNew(SSeparator) .Orientation(EOrientation::Orient_Vertical) .Thickness(2.0f) ] + SHorizontalBox::Slot() .FillWidth(1.0f) .HAlign(HAlign_Fill) [ SAssignNew(ColorWheels[3], SColorGradingColorWheel) .ColorDisplayMode(this, &SColorGradingColorWheelPanel::GetColorDisplayMode) ] + SHorizontalBox::Slot() .AutoWidth() [ SNew(SSeparator) .Orientation(EOrientation::Orient_Vertical) .Thickness(2.0f) ] + SHorizontalBox::Slot() .FillWidth(1.0f) .HAlign(HAlign_Fill) [ SAssignNew(ColorWheels[4], SColorGradingColorWheel) .ColorDisplayMode(this, &SColorGradingColorWheelPanel::GetColorDisplayMode) ] ] ] + SSplitter::Slot() .Value(0.2f) [ SAssignNew(DetailView, SColorGradingDetailView) .PropertyRowGeneratorSource(ColorGradingDataModel->GetPropertyRowGenerator()) .OnFilterDetailTreeNode(this, &SColorGradingColorWheelPanel::FilterDetailTreeNode) ] ] ]
```

<a id="sym-165045"></a>

## SColorGradingColorWheelPanel::Refresh

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Private/SColorGradingColorWheelPanel.cpp, строка 218 · function

```
void SColorGradingColorWheelPanel::Refresh()
```

AST · строки 218–245

```
220 Если (ColorGradingDataModel)
222   Если (FColorGradingEditorDataModel::FColorGradingGroup* ColorGradingGroup = ColorGradingDataModel->GetSelectedColorGradingGroup())
224     Вызывает FillColorGradingGroupProperty(*ColorGradingGroup)
225     Вызывает FillColorGradingElementsToolBar(ColorGradingGroup->ColorGradingElements)
227     Если (const FColorGradingEditorDataModel::FColorGradingElement* ColorGradingElement = ColorGradingDataModel->GetSelectedColorGradingElement())
229       Вызывает FillColorWheels(*ColorGradingElement)
231     Иначе
233       Вызывает ClearColorWheels()
236   Иначе
238     Вызывает ClearColorGradingGroupProperty()
239     Вызывает ClearColorGradingElementsToolBar()
240     Вызывает ClearColorWheels()
243   Вызывает DetailView->Refresh()
```

<a id="sym-165046"></a>

## SColorGradingColorWheelPanel::GetPanelState

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Private/SColorGradingColorWheelPanel.cpp, строка 247 · function

```
void SColorGradingColorWheelPanel::GetPanelState(FColorGradingPanelState & OutPanelState)
```

Выполняет присваивание OutPanelState.ColorDisplayMode из ColorDisplayMode. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 247–250

```
249 Записывает в OutPanelState.ColorDisplayMode значение ColorDisplayMode
```

<a id="sym-165047"></a>

## SColorGradingColorWheelPanel::SetPanelState

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Private/SColorGradingColorWheelPanel.cpp, строка 252 · function

```
void SColorGradingColorWheelPanel::SetPanelState(const FColorGradingPanelState & InPanelState)
```

Выполняет присваивание ColorDisplayMode из InPanelState.ColorDisplayMode. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 252–256

```
255 Записывает в ColorDisplayMode значение InPanelState.ColorDisplayMode
```

<a id="sym-165048"></a>

## SColorGradingColorWheelPanel::MakeColorDisplayModeCheckbox

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Private/SColorGradingColorWheelPanel.cpp, строка 258 · function

```
TSharedRef<SWidget> SColorGradingColorWheelPanel::MakeColorDisplayModeCheckbox()
```

AST · строки 258–273

```
260 Операция — using SDisplayModeControl = SSegmentedControl<UE::ColorGrading::EColorGradingColorDisplayMode>;
261 Возвращает SNew(SDisplayModeControl) .OnValueChanged(this, &SColorGradingColorWheelPanel::OnColorDisplayModeChanged) .Value(this, &SColorGradingColorWheelPanel::GetColorDisplayMode) .UniformPadding(FMargin(16.0f, 2.0f)) + SDisplayModeControl::Slot(UE::ColorGrading::EColorGradingColorDisplayMode::RGB) .Text(this, &SColorGradingColorWheelPanel::GetColorDisplayModeLabel, UE::ColorGrading::EColorGradingColorDisplayMode::RGB) .ToolTip(this, &SColorGradingColorWheelPanel::GetColorDisplayModeToolTip, UE::ColorGrading::EColorGradingColorDisplayMode::RGB) + SDisplayModeControl::Slot(UE::ColorGrading::EColorGradingColorDisplayMode::HSV) .Text(this, &SColorGradingColorWheelPanel::GetColorDisplayModeLabel, UE::ColorGrading::EColorGradingColorDisplayMode::HSV) .ToolTip(this, &SColorGradingColorWheelPanel::GetColorDisplayModeToolTip, UE::ColorGrading::EColorGradingColorDisplayMode::HSV)
```

<a id="sym-165049"></a>

## SColorGradingColorWheelPanel::FillColorGradingGroupProperty

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Private/SColorGradingColorWheelPanel.cpp, строка 275 · function

```
void SColorGradingColorWheelPanel::FillColorGradingGroupProperty(const FColorGradingEditorDataModel::FColorGradingGroup & ColorGradingGroup)
```

AST · строки 275–315

```
277 Если (ColorGradingGroupPropertyBox.IsValid())
279   Объявляет — TSharedRef<SHorizontalBox> PropertyNameBox = SNew(SHorizontalBox);
281   Если (ColorGradingGroup.EditConditionPropertyHandle.IsValid())
283     Если (TSharedPtr<IDetailTreeNode> EditConditionTreeNode = ColorGradingDataModel->GetPropertyRowGenerator()->FindTreeNode(ColorGradingGroup.EditConditionPropertyHandle))
285       Объявляет — FNodeWidgets EditConditionWidgets = EditConditionTreeNode->CreateNodeWidgets();
287       Если (EditConditionWidgets.ValueWidget.IsValid())
289         Операция — PropertyNameBox->AddSlot() .HAlign(HAlign_Left) .VAlign(VAlign_Center) .Padding(2, 0, 4, 0) .AutoWidth() [ EditConditionWidgets.ValueWidget.ToSharedRef() ]
301   Объявляет — TSharedRef<SWidget> GroupHeaderWidget = ColorGradingGroup.GroupHeaderWidget.IsValid() ? ColorGradingGroup.GroupHeaderWidget.ToSharedRef() : SNew(STextBlock).Text(ColorGradingGroup.DisplayName).Font(FAppStyle::Get().GetFontStyle("NormalFontBold"));
305   Операция — PropertyNameBox->AddSlot() .HAlign(HAlign_Left) .VAlign(VAlign_Center) .Padding(2, 0, 0, 0) [ GroupHeaderWidget ]
313   Вызывает ColorGradingGroupPropertyBox->SetContent(PropertyNameBox)
```

<a id="sym-165050"></a>

## SColorGradingColorWheelPanel::ClearColorGradingGroupProperty

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Private/SColorGradingColorWheelPanel.cpp, строка 317 · function

```
void SColorGradingColorWheelPanel::ClearColorGradingGroupProperty()
```

Передаёт управление ColorGradingGroupPropertyBox->SetContent с аргументами SNullWidget::NullWidget. Сам вызов записан как отдельная инструкция.

AST · строки 317–320

```
319 Вызывает ColorGradingGroupPropertyBox->SetContent(SNullWidget::NullWidget)
```

<a id="sym-165051"></a>

## SColorGradingColorWheelPanel::FillColorGradingElementsToolBar

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Private/SColorGradingColorWheelPanel.cpp, строка 322 · function

```
void SColorGradingColorWheelPanel::FillColorGradingElementsToolBar(const TArray<FColorGradingEditorDataModel::FColorGradingElement> & ColorGradingElements)
```

AST · строки 322–343

```
324 Вызывает ColorGradingElementsToolBarBox->ClearChildren()
326 Перебор — for (const FColorGradingEditorDataModel::FColorGradingElement& Element : ColorGradingElements)
328   Операция — ColorGradingElementsToolBarBox->AddSlot() .AutoWidth() .Padding(2.0f, 0.0f, 2.0f, 0.0f) [ SNew(SCheckBox) .Style(FAppStyle::Get(), "DetailsView.SectionButton") .OnCheckStateChanged(this, &SColorGradingColorWheelPanel::OnColorGradingElementCheckedChanged, Element.DisplayName) .IsChecked(this, &SColorGradingColorWheelPanel::IsColorGradingElementSelected, Element.DisplayName) [ SNew(STextBlock) .TextStyle(FAppStyle::Get(), "SmallText") .Text(Element.DisplayName) ] ]
```

<a id="sym-165052"></a>

## SColorGradingColorWheelPanel::ClearColorGradingElementsToolBar

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Private/SColorGradingColorWheelPanel.cpp, строка 345 · function

```
void SColorGradingColorWheelPanel::ClearColorGradingElementsToolBar()
```

Передаёт управление ColorGradingElementsToolBarBox->ClearChildren без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 345–348

```
347 Вызывает ColorGradingElementsToolBarBox->ClearChildren()
```

<a id="sym-165053"></a>

## SColorGradingColorWheelPanel::FillColorWheels

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Private/SColorGradingColorWheelPanel.cpp, строка 350 · function

```
void SColorGradingColorWheelPanel::FillColorWheels(const FColorGradingEditorDataModel::FColorGradingElement & ColorGradingElement)
```

AST · строки 350–368

```
352 Объявляет — auto FillColorWheel = [this](const TSharedPtr<SColorGradingColorWheel>& ColorWheel, const TSharedPtr<IPropertyHandle>& PropertyHandle, const TOptional<FResetToDefaultOverride>& ResetToDefaultOverride) { if (ColorWheel.IsValid()) { ColorWheel->SetColorPropertyHandle(PropertyHandle); ColorWheel->SetHeaderContent(CreateColorWheelHeaderWidget(PropertyHandle, ResetToDefaultOverride)); } };
363 Вызывает FillColorWheel(ColorWheels[0], ColorGradingElement.SaturationPropertyHandle, ColorGradingElement.SaturationResetToDefaultOverride)
364 Вызывает FillColorWheel(ColorWheels[1], ColorGradingElement.ContrastPropertyHandle, ColorGradingElement.ContrastResetToDefaultOverride)
365 Вызывает FillColorWheel(ColorWheels[2], ColorGradingElement.GammaPropertyHandle, ColorGradingElement.GammaResetToDefaultOverride)
366 Вызывает FillColorWheel(ColorWheels[3], ColorGradingElement.GainPropertyHandle, ColorGradingElement.GainResetToDefaultOverride)
367 Вызывает FillColorWheel(ColorWheels[4], ColorGradingElement.OffsetPropertyHandle, ColorGradingElement.OffsetResetToDefaultOverride)
```

<a id="sym-165054"></a>

## SColorGradingColorWheelPanel::FillColorWheels::__anonc6a9e5540102

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Private/SColorGradingColorWheelPanel.cpp, строка 355 · function

```
SColorGradingColorWheelPanel::FillColorWheels::__anonc6a9e5540102(const TSharedPtr<SColorGradingColorWheel>& ColorWheel, const TSharedPtr<IPropertyHandle>& PropertyHandle, const TOptional<FResetToDefaultOverride>& ResetToDefaultOverride)
```

Лямбда AST · строки 355–361

```
352 Захват лямбды — [this]
356 Если (ColorWheel.IsValid())
358   Вызывает ColorWheel->SetColorPropertyHandle(PropertyHandle)
359   Вызывает ColorWheel->SetHeaderContent(CreateColorWheelHeaderWidget(PropertyHandle, ResetToDefaultOverride))
```

<a id="sym-165055"></a>

## SColorGradingColorWheelPanel::ClearColorWheels

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Private/SColorGradingColorWheelPanel.cpp, строка 370 · function

```
void SColorGradingColorWheelPanel::ClearColorWheels()
```

AST · строки 370–380

```
372 Перебор — for (const TSharedPtr<SColorGradingColorWheel>& ColorWheel : ColorWheels)
374   Если (ColorWheel.IsValid())
376     Вызывает ColorWheel->SetColorPropertyHandle(nullptr)
377     Вызывает ColorWheel->SetHeaderContent(SNullWidget::NullWidget)
379 Операция — ;
```

<a id="sym-165056"></a>

## SColorGradingColorWheelPanel::CreateColorWheelHeaderWidget

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Private/SColorGradingColorWheelPanel.cpp, строка 382 · function

```
TSharedRef<SWidget> SColorGradingColorWheelPanel::CreateColorWheelHeaderWidget(const TSharedPtr<IPropertyHandle> & ColorPropertyHandle,const TOptional<FResetToDefaultOverride> & ResetToDefaultOverride)
```

AST · строки 382–428

```
384 Если (TSharedPtr<IDetailTreeNode> TreeNode = ColorGradingDataModel->GetPropertyRowGenerator()->FindTreeNode(ColorPropertyHandle))
386   Объявляет — FNodeWidgets NodeWidgets = TreeNode->CreateNodeWidgets();
388   Объявляет — TSharedRef<SHorizontalBox> PropertyNameBox = SNew(SHorizontalBox);
390   Если (NodeWidgets.EditConditionWidget.IsValid())
392     Операция — PropertyNameBox->AddSlot() .VAlign(VAlign_Center) .HAlign(HAlign_Left) .Padding(2, 0, 0, 0) .AutoWidth() [ NodeWidgets.EditConditionWidget.ToSharedRef() ]
402   Если (NodeWidgets.NameWidget.IsValid())
404     Операция — PropertyNameBox->AddSlot() .HAlign(NodeWidgets.NameWidgetLayoutData.HorizontalAlignment) .VAlign(NodeWidgets.NameWidgetLayoutData.VerticalAlignment) .Padding(2, 0, 0, 0) [ NodeWidgets.NameWidget.ToSharedRef() ]
411     Операция — PropertyNameBox->AddSlot() .HAlign(HAlign_Right) .VAlign(VAlign_Center) .FillWidth(1.0f) [ SNew(SBox) .MinDesiredWidth(22.0f) [ CreateColorPropertyExtensions(ColorPropertyHandle, TreeNode, ResetToDefaultOverride) ] ]
424   Возвращает PropertyNameBox
427 Возвращает SNullWidget::NullWidget
```

<a id="sym-165057"></a>

## SColorGradingColorWheelPanel::CreateColorPropertyExtensions

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Private/SColorGradingColorWheelPanel.cpp, строка 430 · function

```
TSharedRef<SWidget> SColorGradingColorWheelPanel::CreateColorPropertyExtensions(const TSharedPtr<IPropertyHandle> & ColorPropertyHandle,const TSharedPtr<IDetailTreeNode> & DetailTreeNode,const TOptional<FResetToDefaultOverride> & ResetToDefaultOverride)
```

AST · строки 430–510

```
435 Объявляет — TWeakPtr<IPropertyHandle> WeakColorPropertyHandle = ColorPropertyHandle;
437 Объявляет — FPropertyRowExtensionButton ResetToDefaultButton;
438 Записывает в ResetToDefaultButton.Label значение NSLOCTEXT("PropertyEditor", "ResetToDefault", "Reset to Default")
439 Записывает в ResetToDefaultButton.UIAction значение FUIAction( FExecuteAction::CreateLambda([WeakColorPropertyHandle, ResetToDefaultOverride] { if (WeakColorPropertyHandle.IsValid()) { if (ResetToDefaultOverride.IsSet()) { WeakColorPropertyHandle.Pin()->ExecuteCustomResetToDefault(ResetToDefaultOverride.GetValue()); } else { WeakColorPropertyHandle.Pin()->ResetToDefault(); } } }), FCanExecuteAction::CreateLambda([WeakColorPropertyHandle] { const bool bIsEditable = WeakColorPropertyHandle.Pin()->IsEditable(); return bIsEditable; }), FIsActionChecked(), FIsActionButtonVisible::CreateLambda([WeakColorPropertyHandle] { bool bShowResetToDefaultButton = false; if (WeakColorPropertyHandle.IsValid()) { if (!WeakColorPropertyHandle.Pin()->HasMetaData("NoResetToDefault") && !WeakColorPropertyHandle.Pin()->GetInstanceMetaData("NoResetToDefault")) { bShowResetToDefaultButton = WeakColorPropertyHandle.Pin()->CanResetToDefault(); } } return bShowResetToDefaultButton; }) )
475 Записывает в ResetToDefaultButton.Icon значение FSlateIcon(FAppStyle::Get().GetStyleSetName(), "PropertyWindow.DiffersFromDefault")
476 Записывает в ResetToDefaultButton.ToolTip значение NSLOCTEXT("PropertyEditor", "ResetToDefaultPropertyValueToolTip", "Reset this property to its default value.")
479 Объявляет — FPropertyEditorModule& PropertyEditorModule = FModuleManager::Get().GetModuleChecked<FPropertyEditorModule>("PropertyEditor");
481 Объявляет — FOnGenerateGlobalRowExtensionArgs Args;
482 Записывает в Args.OwnerTreeNode значение DetailTreeNode
483 Записывает в Args.PropertyHandle значение ColorPropertyHandle
485 Объявляет — TArray<FPropertyRowExtensionButton> ExtensionButtons;
486 Вызывает PropertyEditorModule.GetGlobalRowExtensionDelegate().Broadcast(Args, ExtensionButtons)
488 Объявляет — FSlimHorizontalToolBarBuilder ToolbarBuilder(TSharedPtr<FUICommandList>(), FMultiBoxCustomization::None);
489 Вызывает ToolbarBuilder.SetLabelVisibility(EVisibility::Collapsed)
490 Вызывает ToolbarBuilder.SetStyle(&FAppStyle::Get(), "DetailsView.ExtensionToolBar")
491 Вызывает ToolbarBuilder.SetIsFocusable(false)
494 Перебор — for (const FPropertyRowExtensionButton& Extension : ExtensionButtons)
496   Вызывает ToolbarBuilder.AddToolBarButton( Extension.UIAction, NAME_None, Extension.Label, Extension.ToolTip, Extension.Icon, EUserInterfaceActionType::Button, NAME_None, {}, {}, FMenuEntryResizeParams{ .AllowClipping = true } )
503 Вызывает ToolbarBuilder.AddToolBarButton( ResetToDefaultButton.UIAction, NAME_None, ResetToDefaultButton.Label, ResetToDefaultButton.ToolTip, ResetToDefaultButton.Icon, EUserInterfaceActionType::Button, NAME_None, {}, {}, FMenuEntryResizeParams{ .AllowClipping = false } )
509 Возвращает ToolbarBuilder.MakeWidget()
```

<a id="sym-165058"></a>

## SColorGradingColorWheelPanel::CreateColorPropertyExtensions::__anonc6a9e5540202

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Private/SColorGradingColorWheelPanel.cpp, строка 441 · function

```
SColorGradingColorWheelPanel::CreateColorPropertyExtensions::__anonc6a9e5540202
```

Лямбда AST · строки 441–453

```
440 Захват лямбды — [WeakColorPropertyHandle, ResetToDefaultOverride]
442 Если (WeakColorPropertyHandle.IsValid())
444   Если (ResetToDefaultOverride.IsSet())
446     Вызывает WeakColorPropertyHandle.Pin()->ExecuteCustomResetToDefault(ResetToDefaultOverride.GetValue())
448   Иначе
450     Вызывает WeakColorPropertyHandle.Pin()->ResetToDefault()
```

<a id="sym-165059"></a>

## SColorGradingColorWheelPanel::CreateColorPropertyExtensions::__anonc6a9e5540302

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Private/SColorGradingColorWheelPanel.cpp, строка 455 · function

```
SColorGradingColorWheelPanel::CreateColorPropertyExtensions::__anonc6a9e5540302
```

Лямбда AST · строки 455–458

```
454 Захват лямбды — [WeakColorPropertyHandle]
456 Объявляет — const bool bIsEditable = WeakColorPropertyHandle.Pin()->IsEditable();
457 Возвращает bIsEditable
```

<a id="sym-165060"></a>

## SColorGradingColorWheelPanel::CreateColorPropertyExtensions::__anonc6a9e5540402

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Private/SColorGradingColorWheelPanel.cpp, строка 461 · function

```
SColorGradingColorWheelPanel::CreateColorPropertyExtensions::__anonc6a9e5540402
```

Лямбда AST · строки 461–472

```
460 Захват лямбды — [WeakColorPropertyHandle]
462 Объявляет — bool bShowResetToDefaultButton = false;
463 Если (WeakColorPropertyHandle.IsValid())
465   Если (!WeakColorPropertyHandle.Pin()->HasMetaData("NoResetToDefault") && !WeakColorPropertyHandle.Pin()->GetInstanceMetaData("NoResetToDefault"))
467     Записывает в bShowResetToDefaultButton значение WeakColorPropertyHandle.Pin()->CanResetToDefault()
471 Возвращает bShowResetToDefaultButton
```

<a id="sym-165061"></a>

## SColorGradingColorWheelPanel::FilterDetailTreeNode

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Private/SColorGradingColorWheelPanel.cpp, строка 512 · function

```
bool SColorGradingColorWheelPanel::FilterDetailTreeNode(const TSharedRef<IDetailTreeNode> & InDetailTreeNode)
```

AST · строки 512–532

```
514 Если (ColorGradingDataModel)
516   Если (FColorGradingEditorDataModel::FColorGradingGroup* ColorGradingGroup = ColorGradingDataModel->GetSelectedColorGradingGroup())
520     Если (InDetailTreeNode->GetNodeType() == EDetailNodeType::Category)
522       Возвращает ColorGradingGroup->DetailsViewCategories.Contains(InDetailTreeNode->GetNodeName())
524     Иначе
526       Возвращает true
531 Возвращает false
```

<a id="sym-165062"></a>

## SColorGradingColorWheelPanel::OnColorGradingGroupSelectionChanged

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Private/SColorGradingColorWheelPanel.cpp, строка 534 · function

```
void SColorGradingColorWheelPanel::OnColorGradingGroupSelectionChanged()
```

Передаёт управление Refresh без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 534–537

```
536 Вызывает Refresh()
```

<a id="sym-165063"></a>

## SColorGradingColorWheelPanel::OnColorGradingElementSelectionChanged

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Private/SColorGradingColorWheelPanel.cpp, строка 539 · function

```
void SColorGradingColorWheelPanel::OnColorGradingElementSelectionChanged()
```

AST · строки 539–549

```
541 Если (const FColorGradingEditorDataModel::FColorGradingElement* ColorGradingElement = ColorGradingDataModel->GetSelectedColorGradingElement())
543   Вызывает FillColorWheels(*ColorGradingElement)
545 Иначе
547   Вызывает ClearColorWheels()
```

<a id="sym-165064"></a>

## SColorGradingColorWheelPanel::OnColorGradingElementCheckedChanged

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Private/SColorGradingColorWheelPanel.cpp, строка 551 · function

```
void SColorGradingColorWheelPanel::OnColorGradingElementCheckedChanged(ECheckBoxState State,FText ElementName)
```

AST · строки 551–565

```
553 Если (State == ECheckBoxState::Checked && ColorGradingDataModel)
555   Если (FColorGradingEditorDataModel::FColorGradingGroup* ColorGradingGroup = ColorGradingDataModel->GetSelectedColorGradingGroup())
557     Объявляет — int32 ColorGradingElementIndex = ColorGradingGroup->ColorGradingElements.IndexOfByPredicate([=](const FColorGradingEditorDataModel::FColorGradingElement& Element) { return Element.DisplayName.CompareTo(ElementName) == 0; });
562     Вызывает ColorGradingDataModel->SetSelectedColorGradingElement(ColorGradingElementIndex)
```

<a id="sym-165065"></a>

## SColorGradingColorWheelPanel::OnColorGradingElementCheckedChanged::__anonc6a9e5540502

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Private/SColorGradingColorWheelPanel.cpp, строка 558 · function

```
SColorGradingColorWheelPanel::OnColorGradingElementCheckedChanged::__anonc6a9e5540502(const FColorGradingEditorDataModel::FColorGradingElement& Element)
```

Лямбда AST · строки 558–560

```
557 Захват лямбды — [=]
559 Возвращает Element.DisplayName.CompareTo(ElementName) == 0
```

<a id="sym-165066"></a>

## SColorGradingColorWheelPanel::IsColorGradingElementSelected

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Private/SColorGradingColorWheelPanel.cpp, строка 567 · function

```
ECheckBoxState SColorGradingColorWheelPanel::IsColorGradingElementSelected(FText ElementName) const
```

AST · строки 567–581

```
569 Если (ColorGradingDataModel)
571   Если (const FColorGradingEditorDataModel::FColorGradingElement* ColorGradingElement = ColorGradingDataModel->GetSelectedColorGradingElement())
573     Если (ColorGradingElement->DisplayName.CompareTo(ElementName) == 0)
575       Возвращает ECheckBoxState::Checked
580 Возвращает ECheckBoxState::Unchecked
```

<a id="sym-165067"></a>

## SColorGradingColorWheelPanel::GetColorWheelPanelVisibility

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Private/SColorGradingColorWheelPanel.cpp, строка 583 · function

```
EVisibility SColorGradingColorWheelPanel::GetColorWheelPanelVisibility() const
```

AST · строки 583–587

```
585 Объявляет — bool bHasObject = ColorGradingDataModel && ColorGradingDataModel->GetPropertyRowGenerator()->GetSelectedObjects().Num() == 1;
586 Возвращает bHasObject ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-165068"></a>

## SColorGradingColorWheelPanel::GetMultiSelectWarningVisibility

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Private/SColorGradingColorWheelPanel.cpp, строка 589 · function

```
EVisibility SColorGradingColorWheelPanel::GetMultiSelectWarningVisibility() const
```

AST · строки 589–593

```
591 Объявляет — bool bHasMultipleObjects = ColorGradingDataModel && ColorGradingDataModel->GetPropertyRowGenerator()->GetSelectedObjects().Num() > 1;
592 Возвращает bHasMultipleObjects ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-165069"></a>

## SColorGradingColorWheelPanel::OnColorDisplayModeChanged

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Private/SColorGradingColorWheelPanel.cpp, строка 595 · function

```
void SColorGradingColorWheelPanel::OnColorDisplayModeChanged(UE::ColorGrading::EColorGradingColorDisplayMode InColorDisplayMode)
```

Выполняет присваивание ColorDisplayMode из InColorDisplayMode. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 595–598

```
597 Записывает в ColorDisplayMode значение InColorDisplayMode
```

<a id="sym-165070"></a>

## SColorGradingColorWheelPanel::GetColorDisplayModeLabel

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Private/SColorGradingColorWheelPanel.cpp, строка 600 · function

```
FText SColorGradingColorWheelPanel::GetColorDisplayModeLabel(UE::ColorGrading::EColorGradingColorDisplayMode InColorDisplayMode) const
```

AST · строки 600–611

```
602 Объявляет — FText Text;
604 Выбор ветви — switch (InColorDisplayMode)
606   Ветка UE::ColorGrading::EColorGradingColorDisplayMode::RGB
606     Записывает в Text значение LOCTEXT("ColorWheel_RGBColorDisplayModeLabel", "RGB")
606     Выходит из ближайшего цикла или switch — break;
607   Ветка UE::ColorGrading::EColorGradingColorDisplayMode::HSV
607     Записывает в Text значение LOCTEXT("ColorWheel_HSVColorDisplayModeLabel", "HSV")
607     Выходит из ближайшего цикла или switch — break;
610 Возвращает Text
```

<a id="sym-165071"></a>

## SColorGradingColorWheelPanel::GetColorDisplayModeToolTip

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Private/SColorGradingColorWheelPanel.cpp, строка 613 · function

```
FText SColorGradingColorWheelPanel::GetColorDisplayModeToolTip(UE::ColorGrading::EColorGradingColorDisplayMode InColorDisplayMode) const
```

AST · строки 613–624

```
615 Объявляет — FText Text;
617 Выбор ветви — switch (InColorDisplayMode)
619   Ветка UE::ColorGrading::EColorGradingColorDisplayMode::RGB
619     Записывает в Text значение LOCTEXT("ColorWheel_RGBColorDisplayModeToolTip", "Change to RGB color mode")
619     Выходит из ближайшего цикла или switch — break;
620   Ветка UE::ColorGrading::EColorGradingColorDisplayMode::HSV
620     Записывает в Text значение LOCTEXT("ColorWheel_HSVColorDisplayModeToolTip", "Change to HSV color mode")
620     Выходит из ближайшего цикла или switch — break;
623 Возвращает Text
```

<a id="sym-165072"></a>

## SColorGradingColorWheelPanel::SLATE_BEGIN_ARGS

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Private/SColorGradingColorWheelPanel.h, строка 30 · function

```
SColorGradingColorWheelPanel::SLATE_BEGIN_ARGS(SColorGradingColorWheelPanel)
```

AST · строки 30–30

```
30 Пустое тело функции.
```

<a id="sym-165073"></a>

## SColorGradingColorWheelPanel::SLATE_ARGUMENT

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Private/SColorGradingColorWheelPanel.h, строка 31 · prototype

```
SColorGradingColorWheelPanel::SLATE_ARGUMENT(TSharedPtr<FColorGradingEditorDataModel>,ColorGradingDataModelSource)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-165074"></a>

## SColorGradingColorWheelPanel::Refresh

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Private/SColorGradingColorWheelPanel.h, строка 37 · prototype

```
void SColorGradingColorWheelPanel::Refresh()
```

[Разбор связанной реализации](symbols-0166.md#sym-165045)

Комментарий исходника

```
Regenerates the color wheel panel from the current state of the data model source
```

<a id="sym-165075"></a>

## SColorGradingColorWheelPanel::GetPanelState

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Private/SColorGradingColorWheelPanel.h, строка 40 · prototype

```
void SColorGradingColorWheelPanel::GetPanelState(FColorGradingPanelState & OutPanelState)
```

[Разбор связанной реализации](symbols-0166.md#sym-165046)

Комментарий исходника

```
Adds the state of the color wheel panel to the specified drawer state
```

<a id="sym-165076"></a>

## SColorGradingColorWheelPanel::SetPanelState

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Private/SColorGradingColorWheelPanel.h, строка 43 · prototype

```
void SColorGradingColorWheelPanel::SetPanelState(const FColorGradingPanelState & InPanelState)
```

[Разбор связанной реализации](symbols-0166.md#sym-165047)

Комментарий исходника

```
Sets the state of the color wheel panel from the specified drawer state
```

<a id="sym-165077"></a>

## SColorGradingColorWheelPanel::MakeColorDisplayModeCheckbox

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Private/SColorGradingColorWheelPanel.h, строка 46 · prototype

```
TSharedRef<SWidget> SColorGradingColorWheelPanel::MakeColorDisplayModeCheckbox()
```

[Разбор связанной реализации](symbols-0166.md#sym-165048)

<a id="sym-165078"></a>

## SColorGradingColorWheelPanel::FillColorGradingGroupProperty

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Private/SColorGradingColorWheelPanel.h, строка 48 · prototype

```
void SColorGradingColorWheelPanel::FillColorGradingGroupProperty(const FColorGradingEditorDataModel::FColorGradingGroup & ColorGradingGroup)
```

[Разбор связанной реализации](symbols-0166.md#sym-165049)

<a id="sym-165079"></a>

## SColorGradingColorWheelPanel::ClearColorGradingGroupProperty

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Private/SColorGradingColorWheelPanel.h, строка 49 · prototype

```
void SColorGradingColorWheelPanel::ClearColorGradingGroupProperty()
```

[Разбор связанной реализации](symbols-0166.md#sym-165050)

<a id="sym-165080"></a>

## SColorGradingColorWheelPanel::FillColorGradingElementsToolBar

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Private/SColorGradingColorWheelPanel.h, строка 51 · prototype

```
void SColorGradingColorWheelPanel::FillColorGradingElementsToolBar(const TArray<FColorGradingEditorDataModel::FColorGradingElement> & ColorGradingElements)
```

[Разбор связанной реализации](symbols-0166.md#sym-165051)

<a id="sym-165081"></a>

## SColorGradingColorWheelPanel::ClearColorGradingElementsToolBar

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Private/SColorGradingColorWheelPanel.h, строка 52 · prototype

```
void SColorGradingColorWheelPanel::ClearColorGradingElementsToolBar()
```

[Разбор связанной реализации](symbols-0166.md#sym-165052)

<a id="sym-165082"></a>

## SColorGradingColorWheelPanel::FillColorWheels

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Private/SColorGradingColorWheelPanel.h, строка 54 · prototype

```
void SColorGradingColorWheelPanel::FillColorWheels(const FColorGradingEditorDataModel::FColorGradingElement & ColorGradingElement)
```

[Разбор связанной реализации](symbols-0166.md#sym-165053)

<a id="sym-165083"></a>

## SColorGradingColorWheelPanel::ClearColorWheels

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Private/SColorGradingColorWheelPanel.h, строка 55 · prototype

```
void SColorGradingColorWheelPanel::ClearColorWheels()
```

[Разбор связанной реализации](symbols-0166.md#sym-165055)

<a id="sym-165084"></a>

## SColorGradingColorWheelPanel::CreateColorWheelHeaderWidget

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Private/SColorGradingColorWheelPanel.h, строка 57 · prototype

```
TSharedRef<SWidget> SColorGradingColorWheelPanel::CreateColorWheelHeaderWidget(const TSharedPtr<IPropertyHandle> & ColorPropertyHandle,const TOptional<FResetToDefaultOverride> & ResetToDefaultOverride)
```

[Разбор связанной реализации](symbols-0166.md#sym-165056)

<a id="sym-165085"></a>

## SColorGradingColorWheelPanel::CreateColorPropertyExtensions

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Private/SColorGradingColorWheelPanel.h, строка 58 · prototype

```
TSharedRef<SWidget> SColorGradingColorWheelPanel::CreateColorPropertyExtensions(const TSharedPtr<IPropertyHandle> & ColorPropertyHandle,const TSharedPtr<IDetailTreeNode> & DetailTreeNode,const TOptional<FResetToDefaultOverride> & ResetToDefaultOverride)
```

[Разбор связанной реализации](symbols-0166.md#sym-165057)

<a id="sym-165086"></a>

## SColorGradingColorWheelPanel::FilterDetailTreeNode

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Private/SColorGradingColorWheelPanel.h, строка 60 · prototype

```
bool SColorGradingColorWheelPanel::FilterDetailTreeNode(const TSharedRef<IDetailTreeNode> & InDetailTreeNode)
```

[Разбор связанной реализации](symbols-0166.md#sym-165061)

<a id="sym-165087"></a>

## SColorGradingColorWheelPanel::OnColorGradingGroupSelectionChanged

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Private/SColorGradingColorWheelPanel.h, строка 62 · prototype

```
void SColorGradingColorWheelPanel::OnColorGradingGroupSelectionChanged()
```

[Разбор связанной реализации](symbols-0166.md#sym-165062)

<a id="sym-165088"></a>

## SColorGradingColorWheelPanel::OnColorGradingElementSelectionChanged

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Private/SColorGradingColorWheelPanel.h, строка 63 · prototype

```
void SColorGradingColorWheelPanel::OnColorGradingElementSelectionChanged()
```

[Разбор связанной реализации](symbols-0166.md#sym-165063)

<a id="sym-165089"></a>

## SColorGradingColorWheelPanel::OnColorGradingElementCheckedChanged

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Private/SColorGradingColorWheelPanel.h, строка 65 · prototype

```
void SColorGradingColorWheelPanel::OnColorGradingElementCheckedChanged(ECheckBoxState State,FText ElementName)
```

[Разбор связанной реализации](symbols-0166.md#sym-165064)

<a id="sym-165090"></a>

## SColorGradingColorWheelPanel::IsColorGradingElementSelected

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Private/SColorGradingColorWheelPanel.h, строка 67 · prototype

```
ECheckBoxState SColorGradingColorWheelPanel::IsColorGradingElementSelected(FText ElementName) const
```

[Разбор связанной реализации](symbols-0166.md#sym-165066)

<a id="sym-165091"></a>

## SColorGradingColorWheelPanel::GetColorWheelPanelVisibility

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Private/SColorGradingColorWheelPanel.h, строка 68 · prototype

```
EVisibility SColorGradingColorWheelPanel::GetColorWheelPanelVisibility() const
```

[Разбор связанной реализации](symbols-0166.md#sym-165067)

<a id="sym-165092"></a>

## SColorGradingColorWheelPanel::GetMultiSelectWarningVisibility

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Private/SColorGradingColorWheelPanel.h, строка 69 · prototype

```
EVisibility SColorGradingColorWheelPanel::GetMultiSelectWarningVisibility() const
```

[Разбор связанной реализации](symbols-0166.md#sym-165068)

<a id="sym-165093"></a>

## SColorGradingColorWheelPanel::GetColorDisplayMode

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Private/SColorGradingColorWheelPanel.h, строка 71 · function

```
UE::ColorGrading::EColorGradingColorDisplayMode SColorGradingColorWheelPanel::GetColorDisplayMode() const
```

AST · строки 71–71

```
71 Возвращает ColorDisplayMode
```

<a id="sym-165094"></a>

## SColorGradingColorWheelPanel::OnColorDisplayModeChanged

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Private/SColorGradingColorWheelPanel.h, строка 72 · prototype

```
void SColorGradingColorWheelPanel::OnColorDisplayModeChanged(UE::ColorGrading::EColorGradingColorDisplayMode InColorDisplayMode)
```

[Разбор связанной реализации](symbols-0166.md#sym-165069)

<a id="sym-165095"></a>

## SColorGradingColorWheelPanel::GetColorDisplayModeLabel

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Private/SColorGradingColorWheelPanel.h, строка 73 · prototype

```
FText SColorGradingColorWheelPanel::GetColorDisplayModeLabel(UE::ColorGrading::EColorGradingColorDisplayMode InColorDisplayMode) const
```

[Разбор связанной реализации](symbols-0166.md#sym-165070)

<a id="sym-165096"></a>

## SColorGradingColorWheelPanel::GetColorDisplayModeToolTip

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Private/SColorGradingColorWheelPanel.h, строка 74 · prototype

```
FText SColorGradingColorWheelPanel::GetColorDisplayModeToolTip(UE::ColorGrading::EColorGradingColorDisplayMode InColorDisplayMode) const
```

[Разбор связанной реализации](symbols-0166.md#sym-165071)

<a id="sym-165097"></a>

## SColorGradingPanel::~SColorGradingPanel

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Private/SColorGradingPanel.cpp, строка 37 · function

```
SColorGradingPanel::~SColorGradingPanel()
```

AST · строки 37–51

```
39 Вызывает FCoreUObjectDelegates::OnObjectsReplaced.RemoveAll(this)
41 Если (GEngine)
43   Вызывает GEngine->OnLevelActorAdded().RemoveAll(this)
44   Вызывает GEngine->OnLevelActorDeleted().RemoveAll(this)
47 Если (GEditor)
49   Вызывает GEditor->UnregisterForUndo(this)
```

<a id="sym-165098"></a>

## SColorGradingPanel::Construct

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Private/SColorGradingPanel.cpp, строка 53 · function

```
void SColorGradingPanel::Construct(const FArguments & InArgs)
```

AST · строки 53–188

```
55 Записывает в bIsInDrawer значение InArgs._IsInDrawer
56 Записывает в DockCallback значение InArgs._OnDocked
57 Записывает в OverrideWorld значение InArgs._OverrideWorld
58 Записывает в ActorFilter значение InArgs._ActorFilter
60 Записывает в ColorGradingDataModel значение MakeShared<FColorGradingEditorDataModel>()
61 Вызывает ColorGradingDataModel->OnDataModelGenerated().AddSP(this, &SColorGradingPanel::OnColorGradingDataModelGenerated)
63 Объявляет — const FName ModuleName = FName(TEXT("ColorGrading"));
64 Записывает в ObjectListModel значение MakeShared<FObjectMixerEditorList>(ModuleName, InArgs._SelectionInterface)
65 Вызывает ObjectListModel->Initialize()
66 Вызывает ObjectListModel->SetDefaultFilterClass(UColorGradingMixerObjectFilter::StaticClass())
68 Объявляет — TSharedRef<SWidget> ObjectListWidget = ObjectListModel->GetOrCreateWidget();
69 Записывает в ColorGradingObjectListView значение StaticCastSharedRef<SSceneOutliner>(ObjectListWidget).ToSharedPtr()
71 Объявляет — TSharedRef<SObjectMixerEditorList> ObjectMixerList = StaticCastSharedRef<SObjectMixerEditorList>(ObjectListWidget);
72 Вызывает ObjectMixerList->GetOnItemSelectionChanged().AddSP(this, &SColorGradingPanel::OnListSelectionChanged)
73 Вызывает ObjectMixerList->GetOnSelectionSynchronized().AddSP(this, &SColorGradingPanel::OnListSelectionSynchronized)
75 Вызывает ObjectMixerList->AddFilter( MakeShared<TSceneOutlinerPredicateFilter<FActorTreeItem>>( FActorTreeItem::FFilterPredicate::CreateSPLambda(this, [this](const AActor* Actor) { if (ActorFilter) { return ActorFilter(Actor); } return true; }), FSceneOutlinerFilter::EDefaultBehaviour::Pass ) )
90 Вызывает GEditor->RegisterForUndo(this)
92 Вызывает RefreshColorGradingList()
94 Операция — ChildSlot [ SNew(SBorder) .BorderImage(FAppStyle::Get().GetBrush("Brushes.Panel")) .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) .Padding(FMargin(0.0f, 0.0f)) [ // Splitter to divide the object list and the color panel SNew(SSplitter) .Orientation(Orient_Horizontal) .PhysicalSplitterHandleSize(2.0f) // Splitter slot for object list +SSplitter::Slot() .Value(0.2f) [ SNew(SBox) .Padding(FMargin(4.f)) [ ObjectListWidget ] ] // Splitter slot for color grading controls/details +SSplitter::Slot() .Value(0.8f) [ SNew(SVerticalBox) // Toolbar slot for the main drawer toolbar +SVerticalBox::Slot() .AutoHeight() .Padding(0, 0, 0, 0) [ SNew(SBorder) .Padding(FMargin(3)) .BorderImage(bIsInDrawer ? FStyleDefaults::GetNoBrush() : FAppStyle::Get().GetBrush("Brushes.Panel")) [ SNew(SBox) .HeightOverride(28.0f) [ SNew(SHorizontalBox) // Slot for the color grading group toolbar +SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Left) .VAlign(VAlign_Center) [ SAssignNew(ColorGradingGroupToolBarBox, SHorizontalBox) .Visibility(this, &SColorGradingPanel::GetColorGradingGroupToolBarVisibility) ] +SHorizontalBox::Slot() .FillWidth(1.0f) [ SNew(SSpacer) ] // Slot for the "Dock in Layout" button +SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Right) .VAlign(VAlign_Center) [ CreateDockInLayoutButton() ] ] ] ] +SVerticalBox::Slot() .AutoHeight() [ SNew(SSeparator) .Thickness(2.0f) ] // Slot for the color panel +SVerticalBox::Slot() [ SNew(SBorder) .Padding(0.f) .BorderImage(FAppStyle::Get().GetBrush("Brushes.Panel")) [ SAssignNew(ColorWheelPanel, SColorGradingColorWheelPanel) .ColorGradingDataModelSource(ColorGradingDataModel) ] ] ] ] ]
```

<a id="sym-165099"></a>

## SColorGradingPanel::Construct::__anon01f0c0600102

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Private/SColorGradingPanel.cpp, строка 78 · function

```
SColorGradingPanel::Construct::__anon01f0c0600102(const AActor* Actor)
```

Лямбда AST · строки 78–85

```
77 Захват лямбды — [this]
79 Если (ActorFilter)
81   Возвращает ActorFilter(Actor)
84 Возвращает true
```

<a id="sym-165100"></a>

## SColorGradingPanel::Refresh

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Private/SColorGradingPanel.cpp, строка 190 · function

```
void SColorGradingPanel::Refresh()
```

AST · строки 190–205

```
192 Объявляет — FColorGradingPanelState PanelState;
193 Вызывает GetPanelState(PanelState)
195 Вызывает ColorGradingDataModel->Reset()
197 Вызывает RefreshColorGradingList()
199 Если (ColorWheelPanel.IsValid())
201   Вызывает ColorWheelPanel->Refresh()
204 Вызывает SetPanelState(PanelState)
```

<a id="sym-165101"></a>

## SColorGradingPanel::GetPanelState

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Private/SColorGradingPanel.cpp, строка 207 · function

```
void SColorGradingPanel::GetPanelState(FColorGradingPanelState & OutPanelState) const
```

AST · строки 207–227

```
209 Вызывает ColorGradingDataModel->GetPanelState(OutPanelState)
211 Если (ColorWheelPanel.IsValid())
213   Вызывает ColorWheelPanel->GetPanelState(OutPanelState)
216 Если (ColorGradingObjectListView.IsValid())
218   Объявляет — TArray<FSceneOutlinerTreeItemPtr> SelectedItems = ColorGradingObjectListView->GetSelectedItems();
219   Объявляет — TArray<UObject*> SelectedObjects;
220   Объявляет — TArray<UObject*> ControlledObjects;
222   Вызывает GetSelectedAndControlledObjects(SelectedItems, SelectedObjects, ControlledObjects)
224   Вызывает OutPanelState.SelectedObjects.Append(SelectedObjects)
225   Вызывает OutPanelState.ControlledObjects.Append(ControlledObjects)
```

<a id="sym-165102"></a>

## SColorGradingPanel::SetPanelState

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Private/SColorGradingPanel.cpp, строка 229 · function

```
void SColorGradingPanel::SetPanelState(const FColorGradingPanelState & InPanelState)
```

AST · строки 229–259

```
231 Объявляет — TArray<FSceneOutlinerTreeItemPtr> ItemsToSelect;
233 Перебор — for (const TWeakObjectPtr<UObject>& SelectedObject : InPanelState.SelectedObjects)
235   Если (!SelectedObject.IsValid())
237     Переходит к следующей итерации — continue;
240   Объявляет — FSceneOutlinerTreeItemPtr Item = ColorGradingObjectListView->GetTreeItem(SelectedObject.Get());
241   Если (Item.IsValid())
243     Вызывает ItemsToSelect.Add(Item)
247 Если (!ItemsToSelect.IsEmpty() && ColorGradingObjectListView.IsValid())
249   Вызывает ColorGradingObjectListView->ClearSelection()
250   Вызывает ColorGradingObjectListView->SetItemSelection(ItemsToSelect, true)
253 Вызывает ColorGradingDataModel->SetPanelState(InPanelState)
255 Если (ColorWheelPanel.IsValid())
257   Вызывает ColorWheelPanel->SetPanelState(InPanelState)
```

<a id="sym-165103"></a>

## SColorGradingPanel::SetSelectedObjects

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Private/SColorGradingPanel.cpp, строка 261 · function

```
void SColorGradingPanel::SetSelectedObjects(const TArray<UObject * > & SelectedObjects,const TArray<UObject * > * ControlledObjects)
```

AST · строки 261–277

```
263 Объявляет — const TArray<UObject*>& ControlledObjectsToUse = ControlledObjects ? *ControlledObjects : SelectedObjects;
265 Вызывает ColorGradingDataModel->SetObjects(ControlledObjectsToUse)
267 Объявляет — FColorGradingPanelState PanelState;
268 Вызывает GetPanelState(PanelState)
270 Вызывает PanelState.SelectedObjects.Empty(SelectedObjects.Num())
271 Вызывает PanelState.SelectedObjects.Append(SelectedObjects)
273 Вызывает PanelState.ControlledObjects.Empty(ControlledObjectsToUse.Num())
274 Вызывает PanelState.ControlledObjects.Append(ControlledObjectsToUse)
276 Вызывает SetPanelState(PanelState)
```

<a id="sym-165104"></a>

## SColorGradingPanel::CreateDockInLayoutButton

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Private/SColorGradingPanel.cpp, строка 279 · function

```
TSharedRef<SWidget> SColorGradingPanel::CreateDockInLayoutButton()
```

AST · строки 279–312

```
281 Если (bIsInDrawer && DockCallback.IsBound())
283   Возвращает SNew(SButton) .ButtonStyle(FAppStyle::Get(), "SimpleButton") .ToolTipText(LOCTEXT("DockInLayout_Tooltip", "Docks this panel in the current window, copying all settings from the drawer.\nThe drawer will still be usable.")) .OnClicked(this, &SColorGradingPanel::DockInLayout) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(4.0, 0.0f) [ SNew(SImage) .ColorAndOpacity(FSlateColor::UseForeground()) .Image(FAppStyle::Get().GetBrush("Icons.Layout")) ] + SHorizontalBox::Slot() .VAlign(VAlign_Center) .Padding(4.0, 0.0f) [ SNew(STextBlock) .Text(LOCTEXT("DockInLayout", "Dock in Layout")) .ColorAndOpacity(FSlateColor::UseForeground()) ] ]
311 Возвращает SNullWidget::NullWidget
```

<a id="sym-165105"></a>

## SColorGradingPanel::GetWorld

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Private/SColorGradingPanel.cpp, строка 314 · function

```
UWorld * SColorGradingPanel::GetWorld()
```

AST · строки 314–334

```
316 Если (OverrideWorld.IsSet() && OverrideWorld.Get())
318   Возвращает OverrideWorld.Get()
321 Объявляет — ULevelEditorSubsystem* LevelEditorSubsystem = GEditor->GetEditorSubsystem<ULevelEditorSubsystem>();
322 Если (!LevelEditorSubsystem)
324   Возвращает nullptr
327 Объявляет — ULevel* Level = LevelEditorSubsystem->GetCurrentLevel();
328 Если (!Level)
330   Возвращает nullptr
333 Возвращает Level->GetWorld()
```

<a id="sym-165106"></a>

## SColorGradingPanel::RefreshColorGradingList

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Private/SColorGradingPanel.cpp, строка 336 · function

```
void SColorGradingPanel::RefreshColorGradingList()
```

AST · строки 336–342

```
338 Если (ObjectListModel)
340   Вызывает ObjectListModel->RequestRebuildList()
```

<a id="sym-165107"></a>

## SColorGradingPanel::FillColorGradingGroupToolBar

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Private/SColorGradingPanel.cpp, строка 344 · function

```
void SColorGradingPanel::FillColorGradingGroupToolBar()
```

AST · строки 344–389

```
346 Если (ColorGradingGroupToolBarBox.IsValid())
348   Вызывает ColorGradingGroupToolBarBox->ClearChildren()
349   Вызывает ColorGradingGroupTextBlocks.Empty(ColorGradingDataModel->ColorGradingGroups.Num())
351   Цикл — for (int32 Index = 0; Index < ColorGradingDataModel->ColorGradingGroups.Num(); ++Index)
353     Объявляет — TSharedPtr<SInlineEditableTextBlock> TextBlock = nullptr;
355     Операция — ColorGradingGroupToolBarBox->AddSlot() .AutoWidth() .Padding(2.0f, 0.0f, 2.0f, 0.0f) [ SNew(SCheckBox) .Style(FAppStyle::Get(), "DetailsView.SectionButton") .OnCheckStateChanged(this, &SColorGradingPanel::OnColorGradingGroupCheckedChanged, Index) .IsChecked(this, &SColorGradingPanel::IsColorGradingGroupSelected, Index) .OnGetMenuContent(this, &SColorGradingPanel::GetColorGradingGroupMenuContent, Index) [ SNew(SBox) .HeightOverride(20.0) [ SAssignNew(TextBlock, SInlineEditableTextBlock) .Text(this, &SColorGradingPanel::GetColorGradingGroupDisplayName, Index) .Font(this, &SColorGradingPanel::GetColorGradingGroupDisplayNameFont, Index) .OnTextCommitted(this, &SColorGradingPanel::OnColorGradingGroupRenamed, Index) ] ] ]
376     Вызывает ColorGradingGroupTextBlocks.Add(TextBlock)
379   Если (ColorGradingDataModel->ColorGradingGroupToolBarWidget.IsValid())
381     Операция — ColorGradingGroupToolBarBox->AddSlot() .AutoWidth() .Padding(2.0f, 0.0f, 2.0f, 0.0f) [ ColorGradingDataModel->ColorGradingGroupToolBarWidget.ToSharedRef() ]
```

<a id="sym-165108"></a>

## SColorGradingPanel::GetColorGradingGroupToolBarVisibility

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Private/SColorGradingPanel.cpp, строка 391 · function

```
EVisibility SColorGradingPanel::GetColorGradingGroupToolBarVisibility() const
```

AST · строки 391–399

```
393 Если (ColorGradingDataModel->bShowColorGradingGroupToolBar)
395   Возвращает EVisibility::Visible
398 Возвращает EVisibility::Hidden
```

<a id="sym-165109"></a>

## SColorGradingPanel::IsColorGradingGroupSelected

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Private/SColorGradingPanel.cpp, строка 401 · function

```
ECheckBoxState SColorGradingPanel::IsColorGradingGroupSelected(int32 GroupIndex) const
```

AST · строки 401–404

```
403 Возвращает ColorGradingDataModel->GetSelectedColorGradingGroupIndex() == GroupIndex ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-165110"></a>

## SColorGradingPanel::OnColorGradingGroupCheckedChanged

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Private/SColorGradingPanel.cpp, строка 406 · function

```
void SColorGradingPanel::OnColorGradingGroupCheckedChanged(ECheckBoxState State,int32 GroupIndex)
```

AST · строки 406–412

```
408 Если (State == ECheckBoxState::Checked)
410   Вызывает ColorGradingDataModel->SetSelectedColorGradingGroup(GroupIndex)
```

<a id="sym-165111"></a>

## SColorGradingPanel::GetColorGradingGroupDisplayName

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Private/SColorGradingPanel.cpp, строка 414 · function

```
FText SColorGradingPanel::GetColorGradingGroupDisplayName(int32 GroupIndex) const
```

AST · строки 414–428

```
416 Если (ColorGradingDataModel->ColorGradingGroups.IsValidIndex(GroupIndex))
418   Объявляет — FText DisplayName = ColorGradingDataModel->ColorGradingGroups[GroupIndex].DisplayName;
419   Если (DisplayName.IsEmpty())
421     Возвращает LOCTEXT("ColorGradingGroupEmptyNameLabel", "Unnamed")
424   Возвращает DisplayName
427 Возвращает FText::GetEmpty()
```

<a id="sym-165112"></a>

## SColorGradingPanel::GetColorGradingGroupDisplayNameFont

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Private/SColorGradingPanel.cpp, строка 430 · function

```
FSlateFontInfo SColorGradingPanel::GetColorGradingGroupDisplayNameFont(int32 GroupIndex) const
```

AST · строки 430–442

```
432 Если (ColorGradingDataModel->ColorGradingGroups.IsValidIndex(GroupIndex))
434   Объявляет — FText DisplayName = ColorGradingDataModel->ColorGradingGroups[GroupIndex].DisplayName;
435   Если (DisplayName.IsEmpty())
437     Возвращает FAppStyle::Get().GetFontStyle("NormalFontItalic")
441 Возвращает FAppStyle::Get().GetFontStyle("NormalFont")
```

<a id="sym-165113"></a>

## SColorGradingPanel::GetColorGradingGroupMenuContent

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Private/SColorGradingPanel.cpp, строка 444 · function

```
TSharedRef<SWidget> SColorGradingPanel::GetColorGradingGroupMenuContent(int32 GroupIndex)
```

AST · строки 444–478

```
446 Если (ColorGradingDataModel->ColorGradingGroups.IsValidIndex(GroupIndex))
448   Объявляет — const FColorGradingEditorDataModel::FColorGradingGroup& Group = ColorGradingDataModel->ColorGradingGroups[GroupIndex];
450   Объявляет — FMenuBuilder MenuBuilder(true, nullptr);
452   Объявляет — const FGenericCommands& GenericCommands = FGenericCommands::Get();
454   Если (Group.bCanBeRenamed)
456     Вызывает MenuBuilder.AddMenuEntry( GenericCommands.Rename->GetLabel(), GenericCommands.Rename->GetDescription(), GenericCommands.Rename->GetIcon(), FUIAction(FExecuteAction::CreateSP(this, &SColorGradingPanel::OnColorGradingGroupRequestRename, GroupIndex)) )
464   Если (Group.bCanBeDeleted)
466     Вызывает MenuBuilder.AddMenuEntry( GenericCommands.Delete->GetLabel(), GenericCommands.Delete->GetDescription(), GenericCommands.Delete->GetIcon(), FUIAction(FExecuteAction::CreateSP(this, &SColorGradingPanel::OnColorGradingGroupDeleted, GroupIndex)) )
474   Возвращает MenuBuilder.MakeWidget()
477 Возвращает SNullWidget::NullWidget
```

<a id="sym-165114"></a>

## SColorGradingPanel::OnColorGradingGroupDeleted

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Private/SColorGradingPanel.cpp, строка 480 · function

```
void SColorGradingPanel::OnColorGradingGroupDeleted(int32 GroupIndex)
```

AST · строки 480–492

```
485 Объявляет — int32 SelectedGroupIndex = ColorGradingDataModel->GetSelectedColorGradingGroupIndex();
486 Если (SelectedGroupIndex >= GroupIndex)
488   Вызывает ColorGradingDataModel->SetSelectedColorGradingGroup(SelectedGroupIndex - 1)
491 Вызывает ColorGradingDataModel->OnColorGradingGroupDeleted().Broadcast(GroupIndex)
```

<a id="sym-165115"></a>

## SColorGradingPanel::OnColorGradingGroupRequestRename

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Private/SColorGradingPanel.cpp, строка 494 · function

```
void SColorGradingPanel::OnColorGradingGroupRequestRename(int32 GroupIndex)
```

AST · строки 494–500

```
496 Если (ColorGradingGroupTextBlocks.IsValidIndex(GroupIndex) && ColorGradingGroupTextBlocks[GroupIndex].IsValid())
498   Вызывает ColorGradingGroupTextBlocks[GroupIndex]->EnterEditingMode()
```

<a id="sym-165116"></a>

## SColorGradingPanel::OnColorGradingGroupRenamed

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Private/SColorGradingPanel.cpp, строка 502 · function

```
void SColorGradingPanel::OnColorGradingGroupRenamed(const FText & InText,ETextCommit::Type TextCommitType,int32 GroupIndex)
```

AST · строки 502–505

```
504 Вызывает ColorGradingDataModel->OnColorGradingGroupRenamed().Broadcast(GroupIndex, InText)
```

<a id="sym-165117"></a>

## SColorGradingPanel::OnColorGradingDataModelGenerated

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Private/SColorGradingPanel.cpp, строка 507 · function

```
void SColorGradingPanel::OnColorGradingDataModelGenerated()
```

AST · строки 507–515

```
509 Вызывает FillColorGradingGroupToolBar()
511 Если (ColorWheelPanel.IsValid())
513   Вызывает ColorWheelPanel->Refresh()
```

<a id="sym-165118"></a>

## SColorGradingPanel::OnListSelectionChanged

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Private/SColorGradingPanel.cpp, строка 517 · function

```
void SColorGradingPanel::OnListSelectionChanged(FSceneOutlinerTreeItemPtr TreeItem,ESelectInfo::Type Type)
```

AST · строки 517–525

```
519 Если (Type == ESelectInfo::Direct)
521   Завершает вызов без значения
524 Вызывает UpdateSelectionFromList()
```

<a id="sym-165119"></a>

## SColorGradingPanel::OnListSelectionSynchronized

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Private/SColorGradingPanel.cpp, строка 527 · function

```
void SColorGradingPanel::OnListSelectionSynchronized()
```

Передаёт управление UpdateSelectionFromList без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 527–530

```
529 Вызывает UpdateSelectionFromList()
```

<a id="sym-165120"></a>

## SColorGradingPanel::UpdateSelectionFromList

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Private/SColorGradingPanel.cpp, строка 532 · function

```
void SColorGradingPanel::UpdateSelectionFromList()
```

AST · строки 532–545

```
534 Объявляет — TArray<FSceneOutlinerTreeItemPtr> SelectedOutlinerItems = ColorGradingObjectListView->GetSelectedItems();
535 Объявляет — TArray<UObject*> SelectedObjects;
536 Объявляет — TArray<UObject*> ControlledObjects;
538 Вызывает GetSelectedAndControlledObjects(SelectedOutlinerItems, SelectedObjects, ControlledObjects)
540 Объявляет — TArray<TWeakObjectPtr<UObject>> OldControlledObjects = ColorGradingDataModel->GetObjects();
541 Если (!Algo::Compare(OldControlledObjects, ControlledObjects))
543   Вызывает SetSelectedObjects(SelectedObjects, &ControlledObjects)
```

<a id="sym-165121"></a>

## SColorGradingPanel::GetSelectedAndControlledObjects

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Private/SColorGradingPanel.cpp, строка 547 · function

```
void SColorGradingPanel::GetSelectedAndControlledObjects(const TArray<FSceneOutlinerTreeItemPtr> & InSelectedItems,TArray<UObject * > & OutSelectedObjects,TArray<UObject * > & OutControlledObjects) const
```

AST · строки 547–607

```
549 Вызывает OutSelectedObjects.Reserve(InSelectedItems.Num())
550 Вызывает OutControlledObjects.Reserve(InSelectedItems.Num())
552 Перебор — for (FSceneOutlinerTreeItemPtr TreeItem : InSelectedItems)
554   Если (!TreeItem.IsValid())
556     Переходит к следующей итерации — continue;
559   Если (const FActorTreeItem* ActorTreeItem = TreeItem->CastTo<FActorTreeItem>())
561     Если (AActor* Actor = ActorTreeItem->Actor.Get())
564       Если (const FObjectMixerEditorListRowActor* ObjectMixerActorItem = TreeItem->CastTo<FObjectMixerEditorListRowActor>())
566         Если (AActor* ParentActor = ObjectMixerActorItem->OverrideParent.Get())
568           Если (const IColorGradingMixerObjectHierarchyConfig* HierarchyConfig = FColorGradingMixerObjectFilterRegistry::GetClassHierarchyConfig(ParentActor->GetClass()))
570             Если (HierarchyConfig->IsActorAssociated(ParentActor, Actor))
572               Вызывает OutControlledObjects.Add(ParentActor)
573               Вызывает OutSelectedObjects.Add(Actor)
574               Переходит к следующей итерации — continue;
581       Вызывает OutControlledObjects.Add(Actor)
582       Вызывает OutSelectedObjects.Add(Actor)
583       Переходит к следующей итерации — continue;
587   Если (const FComponentTreeItem* ComponentTreeItem = TreeItem->CastTo<FComponentTreeItem>())
589     Если (UActorComponent* Component = ComponentTreeItem->Component.Get())
591       Вызывает OutControlledObjects.Add(Component)
592       Вызывает OutSelectedObjects.Add(Component)
593       Переходит к следующей итерации — continue;
597   Если (const FObjectMixerEditorListRowUObject* ObjectTreeItem = TreeItem->CastTo<FObjectMixerEditorListRowUObject>())
599     Если (UObject* Object = ObjectTreeItem->ObjectSoftPtr.Get())
601       Вызывает OutControlledObjects.Add(Object)
602       Вызывает OutSelectedObjects.Add(Object)
603       Переходит к следующей итерации — continue;
```

<a id="sym-165122"></a>

## SColorGradingPanel::DockInLayout

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Private/SColorGradingPanel.cpp, строка 609 · function

```
FReply SColorGradingPanel::DockInLayout()
```

AST · строки 609–614

```
611 Вызывает DockCallback.ExecuteIfBound()
613 Возвращает FReply::Handled()
```

<a id="sym-165123"></a>

## IColorGradingEditorDataModelGenerator::~IColorGradingEditorDataModelGenerator

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Public/ColorGradingEditorDataModel.h, строка 21 · prototype

```
IColorGradingEditorDataModelGenerator::~IColorGradingEditorDataModelGenerator()
```

Явное объявление · строки 21–21

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-165124"></a>

## IColorGradingEditorDataModelGenerator::Initialize

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Public/ColorGradingEditorDataModel.h, строка 23 · prototype

```
void IColorGradingEditorDataModelGenerator::Initialize(const TSharedRef<class FColorGradingEditorDataModel> & ColorGradingDataModel,const TSharedRef<IPropertyRowGenerator> & PropertyRowGenerator)
```

Явное объявление · строки 23–23

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-165125"></a>

## IColorGradingEditorDataModelGenerator::Destroy

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Public/ColorGradingEditorDataModel.h, строка 24 · prototype

```
void IColorGradingEditorDataModelGenerator::Destroy(const TSharedRef<class FColorGradingEditorDataModel> & ColorGradingDataModel,const TSharedRef<IPropertyRowGenerator> & PropertyRowGenerator)
```

Явное объявление · строки 24–24

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-165126"></a>

## IColorGradingEditorDataModelGenerator::GenerateDataModel

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Public/ColorGradingEditorDataModel.h, строка 27 · prototype

```
void IColorGradingEditorDataModelGenerator::GenerateDataModel(IPropertyRowGenerator & PropertyRowGenerator,class FColorGradingEditorDataModel & OutColorGradingDataModel)
```

Явное объявление · строки 27–27

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-165127"></a>

## DECLARE_DELEGATE_RetVal

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Public/ColorGradingEditorDataModel.h, строка 30 · prototype

```
DECLARE_DELEGATE_RetVal(TSharedRef<IColorGradingEditorDataModelGenerator>,FGetDetailsDataModelGenerator)
```

Явное объявление · строки 30–30

```
Объявляет одноадресный делегат. Аргументы объявления — (TSharedRef<IColorGradingEditorDataModelGenerator>,FGetDetailsDataModelGenerator). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:41  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType())
```

<a id="sym-165128"></a>

## FColorGradingEditorDataModel::RegisterColorGradingDataModelGenerator

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Public/ColorGradingEditorDataModel.h, строка 41 · function

```
void FColorGradingEditorDataModel::RegisterColorGradingDataModelGenerator(FGetDetailsDataModelGenerator CreateGeneratorDelegate)
```

AST · строки 41–45

```
43 Объявляет — UClass* Class = T::StaticClass();
44 Вызывает RegisteredDataModelGenerators.Add(Class, CreateGeneratorDelegate)
```

<a id="sym-165129"></a>

## FColorGradingEditorDataModel::DECLARE_MULTICAST_DELEGATE

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Public/ColorGradingEditorDataModel.h, строка 117 · prototype

```
FColorGradingEditorDataModel::DECLARE_MULTICAST_DELEGATE(FOnDataModelGenerated)
```

Явное объявление · строки 117–117

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnDataModelGenerated). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-165130"></a>

## FColorGradingEditorDataModel::DECLARE_MULTICAST_DELEGATE

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Public/ColorGradingEditorDataModel.h, строка 118 · prototype

```
FColorGradingEditorDataModel::DECLARE_MULTICAST_DELEGATE(FOnColorGradingSelectionChanged)
```

Явное объявление · строки 118–118

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnColorGradingSelectionChanged). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-165131"></a>

## FColorGradingEditorDataModel::DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Public/ColorGradingEditorDataModel.h, строка 119 · prototype

```
FColorGradingEditorDataModel::DECLARE_MULTICAST_DELEGATE_OneParam(FOnColorGradingGroupDeleted,int32)
```

Явное объявление · строки 119–119

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnColorGradingGroupDeleted,int32). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-165132"></a>

## FColorGradingEditorDataModel::DECLARE_MULTICAST_DELEGATE_TwoParams

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Public/ColorGradingEditorDataModel.h, строка 120 · prototype

```
FColorGradingEditorDataModel::DECLARE_MULTICAST_DELEGATE_TwoParams(FOnColorGradingGroupRenamed,int32,const FText &)
```

Явное объявление · строки 120–120

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnColorGradingGroupRenamed,int32,const FText &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-165133"></a>

## FColorGradingEditorDataModel::FColorGradingEditorDataModel

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Public/ColorGradingEditorDataModel.h, строка 123 · prototype

```
UE_API FColorGradingEditorDataModel::FColorGradingEditorDataModel()
```

[Разбор связанной реализации](symbols-0165.md#sym-164722)

<a id="sym-165134"></a>

## FColorGradingEditorDataModel::GetPropertyRowGenerator

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Public/ColorGradingEditorDataModel.h, строка 126 · function

```
TSharedRef<IPropertyRowGenerator> FColorGradingEditorDataModel::GetPropertyRowGenerator() const
```

Возвращает результат PropertyRowGenerator.ToSharedRef без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 126–126

```
126 Возвращает PropertyRowGenerator.ToSharedRef()
```

<a id="sym-165135"></a>

## FColorGradingEditorDataModel::GetObjects

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Public/ColorGradingEditorDataModel.h, строка 129 · prototype

```
UE_API TArray<TWeakObjectPtr<UObject>> FColorGradingEditorDataModel::GetObjects() const
```

[Разбор связанной реализации](symbols-0165.md#sym-164723)

Комментарий исходника

```
Gets the list of objects from which the color grading properties were generated from
```

<a id="sym-165136"></a>

## FColorGradingEditorDataModel::SetObjects

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Public/ColorGradingEditorDataModel.h, строка 132 · prototype

```
UE_API void FColorGradingEditorDataModel::SetObjects(const TArray<UObject * > & InObjects)
```

[Разбор связанной реализации](symbols-0165.md#sym-164724)

Комментарий исходника

```
Sets the objects from which the color grading properties will be generated from
```

<a id="sym-165137"></a>

## FColorGradingEditorDataModel::HasObjectOfType

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Public/ColorGradingEditorDataModel.h, строка 135 · prototype

```
UE_API bool FColorGradingEditorDataModel::HasObjectOfType(const UClass * InClass) const
```

[Разбор связанной реализации](symbols-0165.md#sym-164725)

Комментарий исходника

```
Gets whether the data model has objects of the specified class
```

<a id="sym-165138"></a>

## FColorGradingEditorDataModel::Reset

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Public/ColorGradingEditorDataModel.h, строка 138 · prototype

```
UE_API void FColorGradingEditorDataModel::Reset()
```

[Разбор связанной реализации](symbols-0165.md#sym-164726)

Комментарий исходника

```
Resets the data model to be empty
```

<a id="sym-165139"></a>

## FColorGradingEditorDataModel::GetPanelState

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Public/ColorGradingEditorDataModel.h, строка 141 · prototype

```
UE_API void FColorGradingEditorDataModel::GetPanelState(FColorGradingPanelState & OutPanelState)
```

[Разбор связанной реализации](symbols-0165.md#sym-164727)

Комментарий исходника

```
Adds the state of the data model to the specified drawer state
```

<a id="sym-165140"></a>

## FColorGradingEditorDataModel::SetPanelState

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Public/ColorGradingEditorDataModel.h, строка 144 · prototype

```
UE_API void FColorGradingEditorDataModel::SetPanelState(const FColorGradingPanelState & InPanelState)
```

[Разбор связанной реализации](symbols-0165.md#sym-164728)

Комментарий исходника

```
Sets the state of the data model from the specified drawer state
```

<a id="sym-165141"></a>

## FColorGradingEditorDataModel::GetSelectedColorGradingGroupIndex

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Public/ColorGradingEditorDataModel.h, строка 147 · function

```
int32 FColorGradingEditorDataModel::GetSelectedColorGradingGroupIndex() const
```

AST · строки 147–147

```
147 Возвращает SelectedColorGradingGroupIndex
```

<a id="sym-165142"></a>

## FColorGradingEditorDataModel::GetSelectedColorGradingGroup

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Public/ColorGradingEditorDataModel.h, строка 150 · prototype

```
UE_API FColorGradingGroup * FColorGradingEditorDataModel::GetSelectedColorGradingGroup()
```

[Разбор связанной реализации](symbols-0165.md#sym-164729)

Комментарий исходника

```
Gets a pointer to the selected color grading group, or null if there isn't a valid selection
```

<a id="sym-165143"></a>

## FColorGradingEditorDataModel::SetSelectedColorGradingGroup

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Public/ColorGradingEditorDataModel.h, строка 153 · prototype

```
UE_API void FColorGradingEditorDataModel::SetSelectedColorGradingGroup(int32 InColorGradingGroupIndex)
```

[Разбор связанной реализации](symbols-0165.md#sym-164730)

Комментарий исходника

```
Sets the selected color grading group
```

<a id="sym-165144"></a>

## FColorGradingEditorDataModel::OnDataModelGenerated

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Public/ColorGradingEditorDataModel.h, строка 156 · function

```
FOnDataModelGenerated & FColorGradingEditorDataModel::OnDataModelGenerated()
```

Границы Ctags · строки 156–156

```
156 Возвращает OnDataModelGeneratedDelegate
```

<a id="sym-165145"></a>

## FColorGradingEditorDataModel::OnColorGradingGroupSelectionChanged

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Public/ColorGradingEditorDataModel.h, строка 159 · function

```
FOnColorGradingSelectionChanged & FColorGradingEditorDataModel::OnColorGradingGroupSelectionChanged()
```

Границы Ctags · строки 159–159

```
159 Возвращает OnColorGradingGroupSelectionChangedDelegate
```

<a id="sym-165146"></a>

## FColorGradingEditorDataModel::GetSelectedColorGradingElementIndex

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Public/ColorGradingEditorDataModel.h, строка 162 · function

```
int32 FColorGradingEditorDataModel::GetSelectedColorGradingElementIndex() const
```

AST · строки 162–162

```
162 Возвращает SelectedColorGradingElementIndex
```

<a id="sym-165147"></a>

## FColorGradingEditorDataModel::GetSelectedColorGradingElement

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Public/ColorGradingEditorDataModel.h, строка 165 · prototype

```
UE_API FColorGradingElement * FColorGradingEditorDataModel::GetSelectedColorGradingElement()
```

[Разбор связанной реализации](symbols-0165.md#sym-164731)

Комментарий исходника

```
Gets a pointer to the selected color grading element, or null if there isn't a valid selection
```

<a id="sym-165148"></a>

## FColorGradingEditorDataModel::SetSelectedColorGradingElement

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Public/ColorGradingEditorDataModel.h, строка 168 · prototype

```
UE_API void FColorGradingEditorDataModel::SetSelectedColorGradingElement(int32 InColorGradingElementIndex)
```

[Разбор связанной реализации](symbols-0165.md#sym-164732)

Комментарий исходника

```
Sets the selected color grading element
```

<a id="sym-165149"></a>

## FColorGradingEditorDataModel::OnColorGradingElementSelectionChanged

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Public/ColorGradingEditorDataModel.h, строка 171 · function

```
FOnColorGradingSelectionChanged & FColorGradingEditorDataModel::OnColorGradingElementSelectionChanged()
```

Границы Ctags · строки 171–171

```
171 Возвращает OnColorGradingElementSelectionChangedDelegate
```

<a id="sym-165150"></a>

## FColorGradingEditorDataModel::OnColorGradingGroupDeleted

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Public/ColorGradingEditorDataModel.h, строка 174 · function

```
FOnColorGradingGroupDeleted & FColorGradingEditorDataModel::OnColorGradingGroupDeleted()
```

Границы Ctags · строки 174–174

```
174 Возвращает OnColorGradingGroupDeletedDelegate
```

<a id="sym-165151"></a>

## FColorGradingEditorDataModel::OnColorGradingGroupRenamed

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Public/ColorGradingEditorDataModel.h, строка 177 · function

```
FOnColorGradingGroupRenamed & FColorGradingEditorDataModel::OnColorGradingGroupRenamed()
```

Границы Ctags · строки 177–177

```
177 Возвращает OnColorGradingGroupRenamedDelegate
```

<a id="sym-165152"></a>

## FColorGradingEditorDataModel::InitializeDataModelGenerator

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Public/ColorGradingEditorDataModel.h, строка 181 · prototype

```
UE_API void FColorGradingEditorDataModel::InitializeDataModelGenerator(UClass * InClass)
```

[Разбор связанной реализации](symbols-0165.md#sym-164733)

Комментарий исходника

```
Initializes any needed data model generators for the specified class
```

<a id="sym-165153"></a>

## FColorGradingEditorDataModel::GetDataModelGenerator

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Public/ColorGradingEditorDataModel.h, строка 184 · prototype

```
UE_API TSharedPtr<IColorGradingEditorDataModelGenerator> FColorGradingEditorDataModel::GetDataModelGenerator(UClass * InClass) const
```

[Разбор связанной реализации](symbols-0165.md#sym-164734)

Комментарий исходника

```
Attempts to find an instance of a data model generator that can be used for the specified class
```

<a id="sym-165154"></a>

## FColorGradingEditorDataModel::OnPropertyRowGeneratorRefreshed

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Public/ColorGradingEditorDataModel.h, строка 187 · prototype

```
UE_API void FColorGradingEditorDataModel::OnPropertyRowGeneratorRefreshed()
```

[Разбор связанной реализации](symbols-0165.md#sym-164735)

Комментарий исходника

```
Callback that is raised when the property row generator the data model is generated from has been refreshed
```

<a id="sym-165155"></a>

## ColorGradingEditorUtil::MakeColorGradingLaunchButton

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Public/ColorGradingEditorUtil.h, строка 15 · prototype

```
TSharedRef<SWidget> ColorGradingEditorUtil::MakeColorGradingLaunchButton(bool bWrapInBox=true)
```

[Разбор связанной реализации](symbols-0165.md#sym-164753)

Комментарий исходника

```
Make a button that opens the Color Grading editor.
@param bWrapInBox If true, wrap the button in a box that centers it and adds standard padding for use in the Details panel.
```

<a id="sym-165156"></a>

## IColorGradingMixerObjectHierarchyConfig::~IColorGradingMixerObjectHierarchyConfig

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Public/ColorGradingMixerObjectFilterRegistry.h, строка 19 · prototype

```
IColorGradingMixerObjectHierarchyConfig::~IColorGradingMixerObjectHierarchyConfig()
```

Явное объявление · строки 19–19

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-165157"></a>

## IColorGradingMixerObjectHierarchyConfig::FindAssociatedActors

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Public/ColorGradingMixerObjectFilterRegistry.h, строка 22 · function

```
TArray<AActor * > IColorGradingMixerObjectHierarchyConfig::FindAssociatedActors(UObject * ParentObject) const
```

AST · строки 22–22

```
22 Возвращает {}
```

<a id="sym-165158"></a>

## IColorGradingMixerObjectHierarchyConfig::IsActorAssociated

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Public/ColorGradingMixerObjectFilterRegistry.h, строка 29 · function

```
bool IColorGradingMixerObjectHierarchyConfig::IsActorAssociated(UObject * ParentObject,AActor * AssociatedActor) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 29–29

```
29 Возвращает false
```

<a id="sym-165159"></a>

## IColorGradingMixerObjectHierarchyConfig::GetActorSubObjects

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Public/ColorGradingMixerObjectFilterRegistry.h, строка 32 · function

```
TArray<FObjectMixerEditorActorSubObject> IColorGradingMixerObjectHierarchyConfig::GetActorSubObjects(UObject * ParentObject) const
```

AST · строки 32–32

```
32 Возвращает {}
```

<a id="sym-165160"></a>

## IColorGradingMixerObjectHierarchyConfig::HasCustomDropHandling

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Public/ColorGradingMixerObjectFilterRegistry.h, строка 38 · function

```
bool IColorGradingMixerObjectHierarchyConfig::HasCustomDropHandling() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 38–38

```
38 Возвращает false
```

<a id="sym-165161"></a>

## IColorGradingMixerObjectHierarchyConfig::ValidateDrop

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Public/ColorGradingMixerObjectFilterRegistry.h, строка 41 · function

```
FSceneOutlinerDragValidationInfo IColorGradingMixerObjectHierarchyConfig::ValidateDrop(UObject * DropTarget,const FSceneOutlinerDragDropPayload & Payload) const
```

Возвращает результат FSceneOutlinerDragValidationInfo::Invalid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 41–41

```
41 Возвращает FSceneOutlinerDragValidationInfo::Invalid()
```

<a id="sym-165162"></a>

## IColorGradingMixerObjectHierarchyConfig::OnDrop

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Public/ColorGradingMixerObjectFilterRegistry.h, строка 44 · function

```
bool IColorGradingMixerObjectHierarchyConfig::OnDrop(UObject * DropTarget,const FSceneOutlinerDragDropPayload & Payload,const FSceneOutlinerDragValidationInfo & ValidationInfo) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 44–44

```
44 Возвращает false
```

<a id="sym-165163"></a>

## IColorGradingMixerObjectHierarchyConfig::GetPropertiesThatRequireListRefresh

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Public/ColorGradingMixerObjectFilterRegistry.h, строка 50 · function

```
TSet<FName> IColorGradingMixerObjectHierarchyConfig::GetPropertiesThatRequireListRefresh() const
```

AST · строки 50–50

```
50 Возвращает {}
```

<a id="sym-165164"></a>

## DECLARE_DELEGATE_RetVal

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Public/ColorGradingMixerObjectFilterRegistry.h, строка 53 · prototype

```
DECLARE_DELEGATE_RetVal(TSharedRef<IColorGradingMixerObjectHierarchyConfig>,FGetObjectHierarchyConfig)
```

Явное объявление · строки 53–53

```
Объявляет одноадресный делегат. Аргументы объявления — (TSharedRef<IColorGradingMixerObjectHierarchyConfig>,FGetObjectHierarchyConfig). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:41  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType())
```

<a id="sym-165165"></a>

## IColorGradingMixerSelectionHandler::DECLARE_DELEGATE

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Public/ColorGradingMixerObjectFilterRegistry.h, строка 59 · prototype

```
IColorGradingMixerSelectionHandler::DECLARE_DELEGATE(FOnSelectionChanged)
```

Явное объявление · строки 59–59

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnSelectionChanged). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:20  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void())
```

<a id="sym-165166"></a>

## IColorGradingMixerSelectionHandler::~IColorGradingMixerSelectionHandler

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Public/ColorGradingMixerObjectFilterRegistry.h, строка 61 · prototype

```
IColorGradingMixerSelectionHandler::~IColorGradingMixerSelectionHandler()
```

Явное объявление · строки 61–61

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-165167"></a>

## IColorGradingMixerSelectionHandler::CanSelectSubObject

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Public/ColorGradingMixerObjectFilterRegistry.h, строка 64 · function

```
bool IColorGradingMixerSelectionHandler::CanSelectSubObject(const UObject * InObject)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 64–64

```
64 Возвращает false
```

<a id="sym-165168"></a>

## IColorGradingMixerSelectionHandler::SelectSubObjects

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Public/ColorGradingMixerObjectFilterRegistry.h, строка 67 · function

```
void IColorGradingMixerSelectionHandler::SelectSubObjects(const TArray<UObject * > & InSelectedObjects,bool bShouldSelect,bool bSelectEvenIfHidden) const
```

AST · строки 67–67

```
67 Пустое тело функции.
```

<a id="sym-165169"></a>

## IColorGradingMixerSelectionHandler::GetSelectedSubObjectsInEditor

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Public/ColorGradingMixerObjectFilterRegistry.h, строка 70 · function

```
TArray<UObject * > IColorGradingMixerSelectionHandler::GetSelectedSubObjectsInEditor() const
```

AST · строки 70–70

```
70 Возвращает {}
```

<a id="sym-165170"></a>

## DECLARE_DELEGATE_RetVal

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Public/ColorGradingMixerObjectFilterRegistry.h, строка 76 · prototype

```
DECLARE_DELEGATE_RetVal(TSharedRef<IColorGradingMixerSelectionHandler>,FGetSelectionHandler)
```

Явное объявление · строки 76–76

```
Объявляет одноадресный делегат. Аргументы объявления — (TSharedRef<IColorGradingMixerSelectionHandler>,FGetSelectionHandler). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:41  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType())
```

<a id="sym-165171"></a>

## FColorGradingMixerObjectFilterRegistry::RegisterObjectClassToFilter

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Public/ColorGradingMixerObjectFilterRegistry.h, строка 90 · function

```
void FColorGradingMixerObjectFilterRegistry::RegisterObjectClassToFilter(UClass * Class,FGetObjectHierarchyConfig CreateConfigDelegate=nullptr)
```

AST · строки 90–98

```
92 Вызывает ObjectClassesToFilter.Add(Class)
94 Если (CreateConfigDelegate.IsBound())
96   Вызывает HierarchyConfigs.Add(Class, CreateConfigDelegate)
```

<a id="sym-165172"></a>

## FColorGradingMixerObjectFilterRegistry::RegisterActorClassToPlace

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Public/ColorGradingMixerObjectFilterRegistry.h, строка 101 · function

```
void FColorGradingMixerObjectFilterRegistry::RegisterActorClassToPlace(TSubclassOf<AActor> Class)
```

Передаёт управление ActorClassesToPlace.Add с аргументами Class. Сам вызов записан как отдельная инструкция.

AST · строки 101–104

```
103 Вызывает ActorClassesToPlace.Add(Class)
```

<a id="sym-165173"></a>

## FColorGradingMixerObjectFilterRegistry::RegisterSelectionHandler

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Public/ColorGradingMixerObjectFilterRegistry.h, строка 110 · function

```
void FColorGradingMixerObjectFilterRegistry::RegisterSelectionHandler(FGetSelectionHandler InCreateHandlerDelegate)
```

Передаёт управление SelectionHandlers.Add с аргументами InCreateHandlerDelegate. Сам вызов записан как отдельная инструкция.

AST · строки 110–113

```
112 Вызывает SelectionHandlers.Add(InCreateHandlerDelegate)
```

<a id="sym-165174"></a>

## FColorGradingMixerObjectFilterRegistry::GetObjectClassesToFilter

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Public/ColorGradingMixerObjectFilterRegistry.h, строка 116 · function

```
const TSet<UClass * > & FColorGradingMixerObjectFilterRegistry::GetObjectClassesToFilter()
```

Границы Ctags · строки 116–116

```
116 Возвращает ObjectClassesToFilter
```

<a id="sym-165175"></a>

## FColorGradingMixerObjectFilterRegistry::GetActorClassesToPlace

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Public/ColorGradingMixerObjectFilterRegistry.h, строка 119 · function

```
const TSet<TSubclassOf<AActor>> & FColorGradingMixerObjectFilterRegistry::GetActorClassesToPlace()
```

Границы Ctags · строки 119–119

```
119 Возвращает ActorClassesToPlace
```

<a id="sym-165176"></a>

## FColorGradingMixerObjectFilterRegistry::GetClassHierarchyConfig

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Public/ColorGradingMixerObjectFilterRegistry.h, строка 122 · prototype

```
UE_API const IColorGradingMixerObjectHierarchyConfig * FColorGradingMixerObjectFilterRegistry::GetClassHierarchyConfig(TSubclassOf<AActor> Class)
```

[Разбор связанной реализации](symbols-0165.md#sym-164786)

Комментарий исходника

```
Get the hierarchy configuration for a class, or null if none was provided
```

<a id="sym-165177"></a>

## FColorGradingMixerObjectFilterRegistry::CreateSelectionHandlers

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Public/ColorGradingMixerObjectFilterRegistry.h, строка 125 · prototype

```
TArray<TSharedPtr<IColorGradingMixerSelectionHandler>> FColorGradingMixerObjectFilterRegistry::CreateSelectionHandlers()
```

[Разбор связанной реализации](symbols-0165.md#sym-164787)

Комментарий исходника

```
Instantiates a list of all selection handlers that have been registered to the color grading drawer
```

<a id="sym-165178"></a>

## DECLARE_DELEGATE_RetVal_OneParam

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Public/DetailView/SColorGradingDetailView.h, строка 26 · prototype

```
DECLARE_DELEGATE_RetVal_OneParam(bool,FOnFilterDetailTreeNode,const TSharedRef<IDetailTreeNode> &)
```

Явное объявление · строки 26–26

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FOnFilterDetailTreeNode,const TSharedRef<IDetailTreeNode> &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-165179"></a>

## SColorGradingDetailView::SLATE_BEGIN_ARGS

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Public/DetailView/SColorGradingDetailView.h, строка 36 · function

```
SColorGradingDetailView::SLATE_BEGIN_ARGS(SColorGradingDetailView)
```

AST · строки 36–36

```
36 Пустое тело функции.
```

<a id="sym-165180"></a>

## SColorGradingDetailView::SLATE_ARGUMENT

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Public/DetailView/SColorGradingDetailView.h, строка 37 · prototype

```
SColorGradingDetailView::SLATE_ARGUMENT(TSharedPtr<IPropertyRowGenerator>,PropertyRowGeneratorSource)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-165181"></a>

## SColorGradingDetailView::Tick

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Public/DetailView/SColorGradingDetailView.h, строка 44 · prototype

```
UE_API void SColorGradingDetailView::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-0165.md#sym-164941)

Комментарий исходника

```
~ SWidget interface
```

<a id="sym-165182"></a>

## SColorGradingDetailView::Refresh

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Public/DetailView/SColorGradingDetailView.h, строка 48 · prototype

```
UE_API void SColorGradingDetailView::Refresh()
```

[Разбор связанной реализации](symbols-0165.md#sym-164942)

Комментарий исходника

```
Regenerates this widget based on the current state of its property row generator source
```

<a id="sym-165183"></a>

## SColorGradingDetailView::SaveExpandedItems

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Public/DetailView/SColorGradingDetailView.h, строка 51 · prototype

```
UE_API void SColorGradingDetailView::SaveExpandedItems()
```

[Разбор связанной реализации](symbols-0165.md#sym-164943)

Комментарий исходника

```
Saves the expansion state of all properties being displayed in this detail view to the user's config file
```

<a id="sym-165184"></a>

## SColorGradingDetailView::RestoreExpandedItems

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Public/DetailView/SColorGradingDetailView.h, строка 54 · prototype

```
UE_API void SColorGradingDetailView::RestoreExpandedItems()
```

[Разбор связанной реализации](symbols-0165.md#sym-164944)

Комментарий исходника

```
Restores the expansion state of all properties being displayed in this detail view from the user's config file
```

<a id="sym-165185"></a>

## SColorGradingDetailView::UpdateTreeNodes

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Public/DetailView/SColorGradingDetailView.h, строка 58 · prototype

```
UE_API void SColorGradingDetailView::UpdateTreeNodes()
```

[Разбор связанной реализации](symbols-0165.md#sym-164945)

Комментарий исходника

```
Updates the detail tree using the current state of the property row generator source
```

<a id="sym-165186"></a>

## SColorGradingDetailView::UpdateExpansionState

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Public/DetailView/SColorGradingDetailView.h, строка 61 · prototype

```
UE_API void SColorGradingDetailView::UpdateExpansionState(const TSharedRef<FColorGradingDetailTreeItem> InTreeItem)
```

[Разбор связанной реализации](symbols-0165.md#sym-164946)

Комментарий исходника

```
Updates the expansion state of the specified tree item using the stored expansion state configuration
```

<a id="sym-165187"></a>

## SColorGradingDetailView::SetNodeExpansionState

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Public/DetailView/SColorGradingDetailView.h, строка 64 · prototype

```
UE_API void SColorGradingDetailView::SetNodeExpansionState(TSharedRef<FColorGradingDetailTreeItem> InTreeNode,bool bIsItemExpanded,bool bRecursive)
```

[Разбор связанной реализации](symbols-0165.md#sym-164949)

Комментарий исходника

```
Sets the expansion state of the specified tree item, and optionally recursively sets the expansion state of its children
```

<a id="sym-165188"></a>

## SColorGradingDetailView::GenerateNodeRow

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Public/DetailView/SColorGradingDetailView.h, строка 67 · prototype

```
UE_API TSharedRef<ITableRow> SColorGradingDetailView::GenerateNodeRow(TSharedRef<FColorGradingDetailTreeItem> InTreeNode,const TSharedRef<STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-0165.md#sym-164947)

Комментарий исходника

```
Generates a table row widget for the specified tree item
```

<a id="sym-165189"></a>

## SColorGradingDetailView::GetChildrenForNode

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Public/DetailView/SColorGradingDetailView.h, строка 70 · prototype

```
UE_API void SColorGradingDetailView::GetChildrenForNode(TSharedRef<FColorGradingDetailTreeItem> InTreeNode,TArray<TSharedRef<FColorGradingDetailTreeItem>> & OutChildren)
```

[Разбор связанной реализации](symbols-0165.md#sym-164948)

Комментарий исходника

```
Gets a list of child tree items for the specified tree item
```

<a id="sym-165190"></a>

## SColorGradingDetailView::OnSetExpansionRecursive

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Public/DetailView/SColorGradingDetailView.h, строка 73 · prototype

```
UE_API void SColorGradingDetailView::OnSetExpansionRecursive(TSharedRef<FColorGradingDetailTreeItem> InTreeNode,bool bIsItemExpanded)
```

[Разбор связанной реализации](symbols-0165.md#sym-164950)

Комментарий исходника

```
Raised when the underlying tree widget is setting the expansion state of the specified tree item recursively
```

<a id="sym-165191"></a>

## SColorGradingDetailView::OnExpansionChanged

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Public/DetailView/SColorGradingDetailView.h, строка 76 · prototype

```
UE_API void SColorGradingDetailView::OnExpansionChanged(TSharedRef<FColorGradingDetailTreeItem> InTreeNode,bool bIsItemExpanded)
```

[Разбор связанной реализации](symbols-0165.md#sym-164951)

Комментарий исходника

```
Raised when the underlying tree widget is setting the expansion state of the specified tree item
```

<a id="sym-165192"></a>

## SColorGradingDetailView::OnRowReleased

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Public/DetailView/SColorGradingDetailView.h, строка 79 · prototype

```
UE_API void SColorGradingDetailView::OnRowReleased(const TSharedRef<ITableRow> & TableRow)
```

[Разбор связанной реализации](symbols-0165.md#sym-164952)

Комментарий исходника

```
Raised when the underlying tree widget is releasing the specified table row
```

<a id="sym-165193"></a>

## SColorGradingDetailView::GetScrollBarVisibility

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Public/DetailView/SColorGradingDetailView.h, строка 82 · prototype

```
UE_API EVisibility SColorGradingDetailView::GetScrollBarVisibility() const
```

[Разбор связанной реализации](symbols-0165.md#sym-164953)

Комментарий исходника

```
Gets the visibility of the scrollbar for the detail view
```

<a id="sym-165194"></a>

## IColorGradingEditor::~IColorGradingEditor

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Public/IColorGradingEditor.h, строка 18 · prototype

```
IColorGradingEditor::~IColorGradingEditor()
```

Явное объявление · строки 18–18

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-165195"></a>

## IColorGradingEditor::GetColorGradingTabSpawnerId

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Public/IColorGradingEditor.h, строка 21 · prototype

```
FName IColorGradingEditor::GetColorGradingTabSpawnerId() const
```

Явное объявление · строки 21–21

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-165196"></a>

## IColorGradingEditor::Get

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Public/IColorGradingEditor.h, строка 29 · function

```
IColorGradingEditor & IColorGradingEditor::Get()
```

Границы Ctags · строки 29–32

```
31 Возвращает FModuleManager::GetModuleChecked<IColorGradingEditor>(ModuleName)
```

<a id="sym-165197"></a>

## IColorGradingEditor::IsAvailable

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Public/IColorGradingEditor.h, строка 39 · function

```
bool IColorGradingEditor::IsAvailable()
```

AST · строки 39–42

```
41 Возвращает FModuleManager::Get().IsModuleLoaded(ModuleName)
```

<a id="sym-165198"></a>

## SColorGradingPanel::~SColorGradingPanel

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Public/SColorGradingPanel.h, строка 28 · prototype

```
UE_API SColorGradingPanel::~SColorGradingPanel()
```

[Разбор связанной реализации](symbols-0166.md#sym-165097)

<a id="sym-165199"></a>

## SColorGradingPanel::SLATE_BEGIN_ARGS

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Public/SColorGradingPanel.h, строка 30 · function

```
SColorGradingPanel::SLATE_BEGIN_ARGS(SColorGradingPanel)
```

AST · строки 30–32

```
31 Инициализирует — : _IsInDrawer(false)
32 Пустое тело функции.
```

<a id="sym-165200"></a>

## SColorGradingPanel::SLATE_ARGUMENT

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Public/SColorGradingPanel.h, строка 35 · prototype

```
SColorGradingPanel::SLATE_ARGUMENT(bool,IsInDrawer)
```

[Одноимённые определения макроса](macros.md#macro-1803)

Комментарий исходника

```
Indicates whether this widget is in a drawer or docked in a tab
```

<a id="sym-165201"></a>

## SColorGradingPanel::Refresh

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Public/SColorGradingPanel.h, строка 54 · prototype

```
UE_API void SColorGradingPanel::Refresh()
```

[Разбор связанной реализации](symbols-0166.md#sym-165100)

Комментарий исходника

```
Refreshes the panel's UI to match the current state of the level
```

<a id="sym-165202"></a>

## SColorGradingPanel::GetPanelState

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Public/SColorGradingPanel.h, строка 57 · prototype

```
UE_API void SColorGradingPanel::GetPanelState(FColorGradingPanelState & OutPanelState) const
```

[Разбор связанной реализации](symbols-0166.md#sym-165101)

Комментарий исходника

```
Gets the state of the panel UI
```

<a id="sym-165203"></a>

## SColorGradingPanel::SetPanelState

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Public/SColorGradingPanel.h, строка 60 · prototype

```
UE_API void SColorGradingPanel::SetPanelState(const FColorGradingPanelState & InPanelState)
```

[Разбор связанной реализации](symbols-0166.md#sym-165102)

Комментарий исходника

```
Sets the state of the panel UI
```

<a id="sym-165204"></a>

## SColorGradingPanel::SetSelectedObjects

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Public/SColorGradingPanel.h, строка 67 · prototype

```
UE_API void SColorGradingPanel::SetSelectedObjects(const TArray<UObject * > & SelectedObjects,const TArray<UObject * > * ControlledObjects=nullptr)
```

[Разбор связанной реализации](symbols-0166.md#sym-165103)

Комментарий исходника

```
Set the list of selected objects, updating state and data model as appropriate.
If ControlledObjects is provided, only the objects in that array will be used to display the color grading wheels.
Otherwise, the controlled objects will use the contents of SelectedObjects.
```

<a id="sym-165205"></a>

## SColorGradingPanel::CreateDockInLayoutButton

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Public/SColorGradingPanel.h, строка 71 · prototype

```
UE_API TSharedRef<SWidget> SColorGradingPanel::CreateDockInLayoutButton()
```

[Разбор связанной реализации](symbols-0166.md#sym-165104)

Комментарий исходника

```
Creates the button used to dock the drawer in the operator panel
```

<a id="sym-165206"></a>

## SColorGradingPanel::GetWorld

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Public/SColorGradingPanel.h, строка 74 · prototype

```
UE_API UWorld * SColorGradingPanel::GetWorld()
```

[Разбор связанной реализации](symbols-0166.md#sym-165105)

Комментарий исходника

```
Get the world currently being edited
```

<a id="sym-165207"></a>

## SColorGradingPanel::RefreshColorGradingList

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Public/SColorGradingPanel.h, строка 77 · prototype

```
UE_API void SColorGradingPanel::RefreshColorGradingList()
```

[Разбор связанной реализации](symbols-0166.md#sym-165106)

Комментарий исходника

```
Refreshes the object list, filling it with the current color gradable objects from the root actor and world
```

<a id="sym-165208"></a>

## SColorGradingPanel::FillColorGradingGroupToolBar

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Public/SColorGradingPanel.h, строка 80 · prototype

```
UE_API void SColorGradingPanel::FillColorGradingGroupToolBar()
```

[Разбор связанной реализации](symbols-0166.md#sym-165107)

Комментарий исходника

```
Fills the color grading group toolbar using the color grading data model
```

<a id="sym-165209"></a>

## SColorGradingPanel::GetColorGradingGroupToolBarVisibility

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Public/SColorGradingPanel.h, строка 83 · prototype

```
UE_API EVisibility SColorGradingPanel::GetColorGradingGroupToolBarVisibility() const
```

[Разбор связанной реализации](symbols-0166.md#sym-165108)

Комментарий исходника

```
Gets the visibility state of the color grading group toolbar
```

<a id="sym-165210"></a>

## SColorGradingPanel::IsColorGradingGroupSelected

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Public/SColorGradingPanel.h, строка 86 · prototype

```
UE_API ECheckBoxState SColorGradingPanel::IsColorGradingGroupSelected(int32 GroupIndex) const
```

[Разбор связанной реализации](symbols-0166.md#sym-165109)

Комментарий исходника

```
Gets whether the color grading group at the specified index is currently selected
```

<a id="sym-165211"></a>

## SColorGradingPanel::OnColorGradingGroupCheckedChanged

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Public/SColorGradingPanel.h, строка 89 · prototype

```
UE_API void SColorGradingPanel::OnColorGradingGroupCheckedChanged(ECheckBoxState State,int32 GroupIndex)
```

[Разбор связанной реализации](symbols-0166.md#sym-165110)

Комментарий исходника

```
Raised when the user has selected the specified color grading group
```

<a id="sym-165212"></a>

## SColorGradingPanel::GetColorGradingGroupDisplayName

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Public/SColorGradingPanel.h, строка 92 · prototype

```
UE_API FText SColorGradingPanel::GetColorGradingGroupDisplayName(int32 GroupIndex) const
```

[Разбор связанной реализации](symbols-0166.md#sym-165111)

Комментарий исходника

```
Gets the display name of the specified color grading group
```

<a id="sym-165213"></a>

## SColorGradingPanel::GetColorGradingGroupDisplayNameFont

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Public/SColorGradingPanel.h, строка 95 · prototype

```
UE_API FSlateFontInfo SColorGradingPanel::GetColorGradingGroupDisplayNameFont(int32 GroupIndex) const
```

[Разбор связанной реализации](symbols-0166.md#sym-165112)

Комментарий исходника

```
Gets the font of the display name label of the specified color grading group
```

<a id="sym-165214"></a>

## SColorGradingPanel::GetColorGradingGroupMenuContent

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Public/SColorGradingPanel.h, строка 98 · prototype

```
UE_API TSharedRef<SWidget> SColorGradingPanel::GetColorGradingGroupMenuContent(int32 GroupIndex)
```

[Разбор связанной реализации](symbols-0166.md#sym-165113)

Комментарий исходника

```
Gets the content for the right click menu for the color grading group
```

<a id="sym-165215"></a>

## SColorGradingPanel::OnColorGradingGroupDeleted

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Public/SColorGradingPanel.h, строка 101 · prototype

```
UE_API void SColorGradingPanel::OnColorGradingGroupDeleted(int32 GroupIndex)
```

[Разбор связанной реализации](symbols-0166.md#sym-165114)

Комментарий исходника

```
Raised when a color grading group has been deleted by the user
```

<a id="sym-165216"></a>

## SColorGradingPanel::OnColorGradingGroupRequestRename

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Public/SColorGradingPanel.h, строка 104 · prototype

```
UE_API void SColorGradingPanel::OnColorGradingGroupRequestRename(int32 GroupIndex)
```

[Разбор связанной реализации](symbols-0166.md#sym-165115)

Комментарий исходника

```
Raised when a rename has been requested on a color grading group
```

<a id="sym-165217"></a>

## SColorGradingPanel::OnColorGradingGroupRenamed

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Public/SColorGradingPanel.h, строка 107 · prototype

```
UE_API void SColorGradingPanel::OnColorGradingGroupRenamed(const FText & InText,ETextCommit::Type TextCommitType,int32 GroupIndex)
```

[Разбор связанной реализации](symbols-0166.md#sym-165116)

Комментарий исходника

```
Raised when a rename has been committed on a color grading group
```

<a id="sym-165218"></a>

## SColorGradingPanel::OnColorGradingDataModelGenerated

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Public/SColorGradingPanel.h, строка 110 · prototype

```
UE_API void SColorGradingPanel::OnColorGradingDataModelGenerated()
```

[Разбор связанной реализации](symbols-0166.md#sym-165117)

Комментарий исходника

```
Raised when the color grading data model has been generated
```

<a id="sym-165219"></a>

## SColorGradingPanel::DockInLayout

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Public/SColorGradingPanel.h, строка 113 · prototype

```
UE_API FReply SColorGradingPanel::DockInLayout()
```

[Разбор связанной реализации](symbols-0166.md#sym-165122)

Комментарий исходника

```
Raised when the "Dock in Layout" button has been clicked
```

<a id="sym-165220"></a>

## SColorGradingPanel::OnListSelectionChanged

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Public/SColorGradingPanel.h, строка 116 · prototype

```
UE_API void SColorGradingPanel::OnListSelectionChanged(FSceneOutlinerTreeItemPtr TreeItem,ESelectInfo::Type Type)
```

[Разбор связанной реализации](symbols-0166.md#sym-165118)

Комментарий исходника

```
Raised when the user has selected a new item in any of the drawer's list views
```

<a id="sym-165221"></a>

## SColorGradingPanel::OnListSelectionSynchronized

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Public/SColorGradingPanel.h, строка 119 · prototype

```
UE_API void SColorGradingPanel::OnListSelectionSynchronized()
```

[Разбор связанной реализации](symbols-0166.md#sym-165119)

Комментарий исходника

```
Raised when the drawer's outliner has been synchronized with the editor selection
```

<a id="sym-165222"></a>

## SColorGradingPanel::UpdateSelectionFromList

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Public/SColorGradingPanel.h, строка 122 · prototype

```
UE_API void SColorGradingPanel::UpdateSelectionFromList()
```

[Разбор связанной реализации](symbols-0166.md#sym-165120)

Комментарий исходника

```
Update the selected items to match the list view
```

<a id="sym-165223"></a>

## SColorGradingPanel::GetSelectedAndControlledObjects

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/Public/SColorGradingPanel.h, строка 125 · prototype

```
UE_API void SColorGradingPanel::GetSelectedAndControlledObjects(const TArray<FSceneOutlinerTreeItemPtr> & InSelectedItems,TArray<UObject * > & OutSelectedObjects,TArray<UObject * > & OutControlledObjects) const
```

[Разбор связанной реализации](symbols-0166.md#sym-165121)

Комментарий исходника

```
Given an array of selected tree items, determine which objects will be selected and/or controlled
```

<a id="sym-165224"></a>

## UAssetDefinition_ConsoleVariables::GetAssetDisplayName

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/AssetDefinition/AssetDefinition_ConsoleVariables.cpp, строка 14 · function

```
FText UAssetDefinition_ConsoleVariables::GetAssetDisplayName() const
```

Возвращает результат LOCTEXT с аргументами "ConsoleVariable_AssetName", "Console Variable Collection". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 14–17

```
16 Возвращает LOCTEXT("ConsoleVariable_AssetName", "Console Variable Collection")
```

<a id="sym-165225"></a>

## UAssetDefinition_ConsoleVariables::GetAssetClass

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/AssetDefinition/AssetDefinition_ConsoleVariables.cpp, строка 19 · function

```
TSoftClassPtr<UObject> UAssetDefinition_ConsoleVariables::GetAssetClass() const
```

Возвращает результат UConsoleVariablesAsset::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 19–22

```
21 Возвращает UConsoleVariablesAsset::StaticClass()
```

<a id="sym-165226"></a>

## UAssetDefinition_ConsoleVariables::GetAssetColor

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/AssetDefinition/AssetDefinition_ConsoleVariables.cpp, строка 24 · function

```
FLinearColor UAssetDefinition_ConsoleVariables::GetAssetColor() const
```

Возвращает результат FColor с аргументами 238, 181, 235, 255. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 24–27

```
26 Возвращает FColor(238, 181, 235, 255)
```

<a id="sym-165227"></a>

## UAssetDefinition_ConsoleVariables::GetAssetCategories

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/AssetDefinition/AssetDefinition_ConsoleVariables.cpp, строка 29 · function

```
TConstArrayView<FAssetCategoryPath> UAssetDefinition_ConsoleVariables::GetAssetCategories() const
```

AST · строки 29–33

```
31 Объявляет — static const auto Categories = { FAssetCategoryPath(EAssetCategoryPaths::Misc, LOCTEXT("ConsoleVariable_CategorySection", "Other"), ECategoryMenuType::Section) };
32 Возвращает Categories
```

<a id="sym-165228"></a>

## UAssetDefinition_ConsoleVariables::OpenAssets

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/AssetDefinition/AssetDefinition_ConsoleVariables.cpp, строка 35 · function

```
EAssetCommandResult UAssetDefinition_ConsoleVariables::OpenAssets(const FAssetOpenArgs & OpenArgs) const
```

AST · строки 35–46

```
37 Объявляет — TArray<UObject*> Objects = OpenArgs.LoadObjects<UObject>();
38 Если (Objects.Num() && Objects[0])
40   Объявляет — FConsoleVariablesEditorModule& Module = FConsoleVariablesEditorModule::Get();
42   Вызывает Module.OpenConsoleVariablesDialogWithAssetSelected(FAssetData(Objects[0]))
45 Возвращает EAssetCommandResult::Handled
```

<a id="sym-165229"></a>

## UAssetDefinition_ConsoleVariables::GetAssetOpenSupport

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/AssetDefinition/AssetDefinition_ConsoleVariables.cpp, строка 48 · function

```
FAssetOpenSupport UAssetDefinition_ConsoleVariables::GetAssetOpenSupport(const FAssetOpenSupportArgs & OpenSupportArgs) const
```

AST · строки 48–53

```
50 Объявляет — FAssetOpenSupport Support(OpenSupportArgs.OpenMethod, OpenSupportArgs.OpenMethod == EAssetOpenMethod::Edit);
51 Записывает в Support.RequiredToolkitMode значение EToolkitMode::WorldCentric
52 Возвращает Support
```

<a id="sym-165230"></a>

## MenuExtension_ConsoleVariablesAsset::ExecuteOpenAssetInEditor

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/AssetDefinition/AssetDefinition_ConsoleVariables.cpp, строка 60 · function

```
void MenuExtension_ConsoleVariablesAsset::ExecuteOpenAssetInEditor(const FToolMenuContext & InContext)
```

AST · строки 60–68

```
62 Объявляет — const UContentBrowserAssetContextMenuContext* Context = UContentBrowserAssetContextMenuContext::FindContextWithAssets(InContext);
63 Если (Context && Context->SelectedAssets.Num() == 1)
65   Объявляет — FConsoleVariablesEditorModule& Module = FConsoleVariablesEditorModule::Get();
66   Вызывает Module.OpenConsoleVariablesDialogWithAssetSelected(Context->SelectedAssets[0])
```

<a id="sym-165231"></a>

## MenuExtension_ConsoleVariablesAsset::CanExecuteOpenAssetInEditor

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/AssetDefinition/AssetDefinition_ConsoleVariables.cpp, строка 70 · function

```
bool MenuExtension_ConsoleVariablesAsset::CanExecuteOpenAssetInEditor(const FToolMenuContext & InContext)
```

AST · строки 70–73

```
72 Возвращает UContentBrowserAssetContextMenuContext::GetNumAssetsSelected(InContext) == 1
```

<a id="sym-165232"></a>

## MenuExtension_ConsoleVariablesAsset::ExecuteVariableCollection

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/AssetDefinition/AssetDefinition_ConsoleVariables.cpp, строка 75 · function

```
void MenuExtension_ConsoleVariablesAsset::ExecuteVariableCollection(const FToolMenuContext & InContext,bool bOnlyIncludeChecked)
```

AST · строки 75–93

```
77 Если (const UContentBrowserAssetContextMenuContext* Context = UContentBrowserAssetContextMenuContext::FindContextWithAssets(InContext))
79   Вызывает check(GIsEditor)
80   Объявляет — UWorld* CurrentWorld = GEditor->GetEditorWorldContext().World();
82   Перебор — for (const FAssetData& Asset : Context->SelectedAssets)
84     Если (Asset.GetClass() == UConsoleVariablesAsset::StaticClass())
86       Если (UConsoleVariablesAsset* ConsoleVariableAsset = Cast<UConsoleVariablesAsset>(Asset.GetAsset()))
88         Вызывает ConsoleVariableAsset->ExecuteSavedCommands(CurrentWorld, bOnlyIncludeChecked)
```

<a id="sym-165233"></a>

## MenuExtension_ConsoleVariablesAsset::__anonb43efad70102

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/AssetDefinition/AssetDefinition_ConsoleVariables.cpp, строка 95 · function

```
MenuExtension_ConsoleVariablesAsset::__anonb43efad70102
```

Лямбда AST · строки 95–130

```
95 Захват лямбды — []
96 Вызывает UToolMenus::RegisterStartupCallback(FSimpleMulticastDelegate::FDelegate::CreateLambda([]() { FToolMenuOwnerScoped OwnerScoped(UE_MODULE_NAME); UToolMenu* Menu = UE::ContentBrowser::ExtendToolMenu_AssetContextMenu(UConsoleVariablesAsset::StaticClass()); FToolMenuSection& Section = Menu->FindOrAddSection("GetAssetActions"); Section.AddDynamicEntry(NAME_None, FNewToolMenuSectionDelegate::CreateLambda([](FToolMenuSection& InSection) { if (const UContentBrowserAssetContextMenuContext* Context = UContentBrowserAssetContextMenuContext::FindContextWithAssets(InSection)) { InSection.AddMenuEntry("AssetActions_OpenVariableCollection", LOCTEXT("AssetActions_OpenVariableCollectionLabel", "Open Variable Collection in Editor"), LOCTEXT("AssetActions_OpenVariableCollectionToolTip", "Open this console variable collection in the Console Variables Editor. Select only one asset at a time."), FSlateIcon(FAppStyle::Get().GetStyleSetName(), "SystemWideCommands.SummonOpenAssetDialog"), FToolUIAction( FToolMenuExecuteAction::CreateStatic(&ExecuteOpenAssetInEditor), FToolMenuCanExecuteAction::CreateStatic(&CanExecuteOpenAssetInEditor), FToolMenuGetActionCheckState() )); InSection.AddMenuEntry("AssetActions_ExecuteVariableCollection", LOCTEXT("AssetActions_ExecuteVariableCollectionLabel", "Execute Variable Collection"), LOCTEXT("AssetActions_ExecuteVariableCollectionToolTip", "Executes all commands and variables saved to the selected assets."), FSlateIcon(FConsoleVariablesEditorStyle::Get().GetStyleSetName(), "ConsoleVariables.ToolbarButton.Small"), FToolUIAction(FToolMenuExecuteAction::CreateStatic(&ExecuteVariableCollection, false))); InSection.AddMenuEntry("AssetActions_ExecuteOnlyCheckedInVariableCollection", LOCTEXT("AssetActions_ExecuteOnlyCheckedInVariableCollectionLabel", "Execute Variable Collection (Only Checked)"), LOCTEXT("AssetActions_ExecuteOnlyCheckedInVariableCollectionToolTip", "Executes commands and variables with a Checked checkstate saved to the selected assets. Checkstates can be edited in the Console Variables Editor UI."), FSlateIcon(FConsoleVariablesEditorStyle::Get().GetStyleSetName(), "ConsoleVariables.ToolbarButton.Small"), FToolUIAction(FToolMenuExecuteAction::CreateStatic(&ExecuteVariableCollection, true))); } })); }))
```

<a id="sym-165234"></a>

## MenuExtension_ConsoleVariablesAsset::__anonb43efad70102::__anonb43efad70202

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/AssetDefinition/AssetDefinition_ConsoleVariables.cpp, строка 97 · function

```
MenuExtension_ConsoleVariablesAsset::__anonb43efad70102::__anonb43efad70202()
```

Лямбда AST · строки 97–129

```
96 Захват лямбды — []
98 Объявляет — FToolMenuOwnerScoped OwnerScoped(UE_MODULE_NAME);
99 Объявляет — UToolMenu* Menu = UE::ContentBrowser::ExtendToolMenu_AssetContextMenu(UConsoleVariablesAsset::StaticClass());
101 Объявляет — FToolMenuSection& Section = Menu->FindOrAddSection("GetAssetActions");
102 Вызывает Section.AddDynamicEntry(NAME_None, FNewToolMenuSectionDelegate::CreateLambda([](FToolMenuSection& InSection) { if (const UContentBrowserAssetContextMenuContext* Context = UContentBrowserAssetContextMenuContext::FindContextWithAssets(InSection)) { InSection.AddMenuEntry("AssetActions_OpenVariableCollection", LOCTEXT("AssetActions_OpenVariableCollectionLabel", "Open Variable Collection in Editor"), LOCTEXT("AssetActions_OpenVariableCollectionToolTip", "Open this console variable collection in the Console Variables Editor. Select only one asset at a time."), FSlateIcon(FAppStyle::Get().GetStyleSetName(), "SystemWideCommands.SummonOpenAssetDialog"), FToolUIAction( FToolMenuExecuteAction::CreateStatic(&ExecuteOpenAssetInEditor), FToolMenuCanExecuteAction::CreateStatic(&CanExecuteOpenAssetInEditor), FToolMenuGetActionCheckState() )); InSection.AddMenuEntry("AssetActions_ExecuteVariableCollection", LOCTEXT("AssetActions_ExecuteVariableCollectionLabel", "Execute Variable Collection"), LOCTEXT("AssetActions_ExecuteVariableCollectionToolTip", "Executes all commands and variables saved to the selected assets."), FSlateIcon(FConsoleVariablesEditorStyle::Get().GetStyleSetName(), "ConsoleVariables.ToolbarButton.Small"), FToolUIAction(FToolMenuExecuteAction::CreateStatic(&ExecuteVariableCollection, false))); InSection.AddMenuEntry("AssetActions_ExecuteOnlyCheckedInVariableCollection", LOCTEXT("AssetActions_ExecuteOnlyCheckedInVariableCollectionLabel", "Execute Variable Collection (Only Checked)"), LOCTEXT("AssetActions_ExecuteOnlyCheckedInVariableCollectionToolTip", "Executes commands and variables with a Checked checkstate saved to the selected assets. Checkstates can be edited in the Console Variables Editor UI."), FSlateIcon(FConsoleVariablesEditorStyle::Get().GetStyleSetName(), "ConsoleVariables.ToolbarButton.Small"), FToolUIAction(FToolMenuExecuteAction::CreateStatic(&ExecuteVariableCollection, true))); } }))
```

<a id="sym-165235"></a>

## MenuExtension_ConsoleVariablesAsset::__anonb43efad70102::__anonb43efad70202::__anonb43efad70302

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/AssetDefinition/AssetDefinition_ConsoleVariables.cpp, строка 103 · function

```
MenuExtension_ConsoleVariablesAsset::__anonb43efad70102::__anonb43efad70202::__anonb43efad70302(FToolMenuSection& InSection)
```

Лямбда AST · строки 103–128

```
102 Захват лямбды — []
104 Если (const UContentBrowserAssetContextMenuContext* Context = UContentBrowserAssetContextMenuContext::FindContextWithAssets(InSection))
106   Вызывает InSection.AddMenuEntry("AssetActions_OpenVariableCollection", LOCTEXT("AssetActions_OpenVariableCollectionLabel", "Open Variable Collection in Editor"), LOCTEXT("AssetActions_OpenVariableCollectionToolTip", "Open this console variable collection in the Console Variables Editor. Select only one asset at a time."), FSlateIcon(FAppStyle::Get().GetStyleSetName(), "SystemWideCommands.SummonOpenAssetDialog"), FToolUIAction( FToolMenuExecuteAction::CreateStatic(&ExecuteOpenAssetInEditor), FToolMenuCanExecuteAction::CreateStatic(&CanExecuteOpenAssetInEditor), FToolMenuGetActionCheckState() ))
116   Вызывает InSection.AddMenuEntry("AssetActions_ExecuteVariableCollection", LOCTEXT("AssetActions_ExecuteVariableCollectionLabel", "Execute Variable Collection"), LOCTEXT("AssetActions_ExecuteVariableCollectionToolTip", "Executes all commands and variables saved to the selected assets."), FSlateIcon(FConsoleVariablesEditorStyle::Get().GetStyleSetName(), "ConsoleVariables.ToolbarButton.Small"), FToolUIAction(FToolMenuExecuteAction::CreateStatic(&ExecuteVariableCollection, false)))
122   Вызывает InSection.AddMenuEntry("AssetActions_ExecuteOnlyCheckedInVariableCollection", LOCTEXT("AssetActions_ExecuteOnlyCheckedInVariableCollectionLabel", "Execute Variable Collection (Only Checked)"), LOCTEXT("AssetActions_ExecuteOnlyCheckedInVariableCollectionToolTip", "Executes commands and variables with a Checked checkstate saved to the selected assets. Checkstates can be edited in the Console Variables Editor UI."), FSlateIcon(FConsoleVariablesEditorStyle::Get().GetStyleSetName(), "ConsoleVariables.ToolbarButton.Small"), FToolUIAction(FToolMenuExecuteAction::CreateStatic(&ExecuteVariableCollection, true)))
```

<a id="sym-165236"></a>

## UAssetDefinition_ConsoleVariables::GetAssetDisplayName

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/AssetDefinition/AssetDefinition_ConsoleVariables.h, строка 15 · prototype

```
FText UAssetDefinition_ConsoleVariables::GetAssetDisplayName() const
```

[Разбор связанной реализации](symbols-0166.md#sym-165224)

Комментарий исходника

```
UAssetDefinition Begin
```

<a id="sym-165237"></a>

## UAssetDefinition_ConsoleVariables::GetAssetClass

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/AssetDefinition/AssetDefinition_ConsoleVariables.h, строка 16 · prototype

```
TSoftClassPtr<UObject> UAssetDefinition_ConsoleVariables::GetAssetClass() const
```

[Разбор связанной реализации](symbols-0166.md#sym-165225)

<a id="sym-165238"></a>

## UAssetDefinition_ConsoleVariables::GetAssetColor

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/AssetDefinition/AssetDefinition_ConsoleVariables.h, строка 17 · prototype

```
FLinearColor UAssetDefinition_ConsoleVariables::GetAssetColor() const
```

[Разбор связанной реализации](symbols-0166.md#sym-165226)

<a id="sym-165239"></a>

## UAssetDefinition_ConsoleVariables::GetAssetCategories

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/AssetDefinition/AssetDefinition_ConsoleVariables.h, строка 18 · prototype

```
TConstArrayView<FAssetCategoryPath> UAssetDefinition_ConsoleVariables::GetAssetCategories() const
```

[Разбор связанной реализации](symbols-0166.md#sym-165227)

<a id="sym-165240"></a>

## UAssetDefinition_ConsoleVariables::OpenAssets

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/AssetDefinition/AssetDefinition_ConsoleVariables.h, строка 19 · prototype

```
EAssetCommandResult UAssetDefinition_ConsoleVariables::OpenAssets(const FAssetOpenArgs & OpenArgs) const
```

[Разбор связанной реализации](symbols-0166.md#sym-165228)

<a id="sym-165241"></a>

## UAssetDefinition_ConsoleVariables::GetAssetOpenSupport

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/AssetDefinition/AssetDefinition_ConsoleVariables.h, строка 20 · prototype

```
FAssetOpenSupport UAssetDefinition_ConsoleVariables::GetAssetOpenSupport(const FAssetOpenSupportArgs & OpenSupportArgs) const
```

[Разбор связанной реализации](symbols-0166.md#sym-165229)

<a id="sym-165242"></a>

## FConsoleVariablesEditorCommandInfo::ExecuteCommand

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/ConsoleVariablesEditorCommandInfo.cpp, строка 16 · function

```
void FConsoleVariablesEditorCommandInfo::ExecuteCommand(const FString & NewValueAsString,const bool bShouldTransactInConcert,const bool bSetInSession,const bool bIsInteractiveChange)
```

AST · строки 16–39

```
20 Объявляет — const FString FullCommand = FString::Printf(TEXT("%s %s"), *Command, *NewValueAsString).TrimStartAndEnd();
21 Если (IConsoleVariable* AsVariable = GetConsoleVariablePtr())
23   Вызывает AsVariable->Set(*NewValueAsString, GetSource())
24   Записывает в bSetInCurrentSession значение bSetInSession
26   Если (!bIsInteractiveChange)
28     Вызывает PrintCommandOrVariable()
31 Иначе
33   Вызывает GEngine->Exec(GetCurrentWorld(), *FullCommand)
35 Если (!bIsInteractiveChange && bShouldTransactInConcert)
37   Вызывает FConsoleVariablesEditorModule::Get().SendMultiUserConsoleVariableChange(ERemoteCVarChangeType::Update, Command, NewValueAsString, GetSource())
```

<a id="sym-165243"></a>

## FConsoleVariablesEditorCommandInfo::PrintCommandOrVariable

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/ConsoleVariablesEditorCommandInfo.cpp, строка 41 · function

```
void FConsoleVariablesEditorCommandInfo::PrintCommandOrVariable()
```

AST · строки 41–52

```
43 Объявляет — FString FullCommand = FString::Printf(TEXT("%s"), *Command).TrimStartAndEnd();
45 Объявляет — FString Value;
46 Если (GetCurrentValueAsString(Value))
48   Записывает в FullCommand значение FString::Printf(TEXT("%s %s"), *FullCommand, *Value).TrimStartAndEnd()
51 Вызывает UE_LOGF(LogConsoleVariablesEditor, Log, "Cmd: %ls", *FullCommand)
```

<a id="sym-165244"></a>

## FConsoleVariablesEditorCommandInfo::GetConsoleObjectPtr

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/ConsoleVariablesEditorCommandInfo.cpp, строка 55 · function

```
IConsoleObject * FConsoleVariablesEditorCommandInfo::GetConsoleObjectPtr()
```

AST · строки 55–78

```
59 Если (!ConsoleObjectPtr && !bHasAttemptedFind)
61   Записывает в bHasAttemptedFind значение true
64   Объявляет — int32 IndexOfSpace = INDEX_NONE;
65   Если (Command.FindChar(TEXT(' '), IndexOfSpace))
67     Объявляет — const FStringView CommandKeyView = FStringView(*Command, IndexOfSpace).TrimStartAndEnd();
68     Объявляет — TStringBuilder<260> CommandKey;
69     Вызывает CommandKey.Append(CommandKeyView)
70     Записывает в ConsoleObjectPtr значение IConsoleManager::Get().FindConsoleObject(*CommandKey)
72   Иначе
74     Записывает в ConsoleObjectPtr значение IConsoleManager::Get().FindConsoleObject(*Command)
77 Возвращает ConsoleObjectPtr
```

<a id="sym-165245"></a>

## FConsoleVariablesEditorCommandInfo::GetConsoleVariablePtr

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/ConsoleVariablesEditorCommandInfo.cpp, строка 81 · function

```
IConsoleVariable * FConsoleVariablesEditorCommandInfo::GetConsoleVariablePtr()
```

AST · строки 81–89

```
83 Если (IConsoleObject* ObjectPtr = GetConsoleObjectPtr())
85   Возвращает ObjectPtr->AsVariable()
88 Возвращает nullptr
```

<a id="sym-165246"></a>

## FConsoleVariablesEditorCommandInfo::GetConsoleCommandPtr

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/ConsoleVariablesEditorCommandInfo.cpp, строка 95 · function

```
IConsoleCommand * FConsoleVariablesEditorCommandInfo::GetConsoleCommandPtr()
```

AST · строки 95–103

```
97 Если (IConsoleObject* ObjectPtr = GetConsoleObjectPtr())
99   Возвращает ObjectPtr->AsCommand()
102 Возвращает nullptr
```

<a id="sym-165247"></a>

## FConsoleVariablesEditorCommandInfo::GetCurrentWorld

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/ConsoleVariablesEditorCommandInfo.cpp, строка 105 · function

```
UWorld * FConsoleVariablesEditorCommandInfo::GetCurrentWorld()
```

AST · строки 105–117

```
107 Объявляет — UWorld* CurrentWorld = nullptr;
108 Если (GIsEditor)
110   Записывает в CurrentWorld значение GEditor->GetEditorWorldContext().World()
112 Иначе
112   Если (UGameEngine* GameEngine = Cast<UGameEngine>(GEngine))
114     Записывает в CurrentWorld значение GameEngine->GetGameWorld()
116 Возвращает CurrentWorld
```

<a id="sym-165248"></a>

## FConsoleVariablesEditorCommandInfo::GetHelpText

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/ConsoleVariablesEditorCommandInfo.cpp, строка 119 · function

```
FString FConsoleVariablesEditorCommandInfo::GetHelpText()
```

AST · строки 119–126

```
121 Если (const IConsoleVariable* AsVariable = GetConsoleVariablePtr())
123   Возвращает FString(AsVariable->GetHelp())
125 Возвращает ""
```

<a id="sym-165249"></a>

## FConsoleVariablesEditorCommandInfo::GetSource

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/ConsoleVariablesEditorCommandInfo.cpp, строка 128 · function

```
EConsoleVariableFlags FConsoleVariablesEditorCommandInfo::GetSource()
```

AST · строки 128–135

```
130 Если (const IConsoleObject* ConsoleObject = GetConsoleObjectPtr())
132   Возвращает (EConsoleVariableFlags)((uint32)ConsoleObject->GetFlags() & ECVF_SetByMask)
134 Возвращает ECVF_Default
```

<a id="sym-165250"></a>

## FConsoleVariablesEditorCommandInfo::ClearSourceFlags

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/ConsoleVariablesEditorCommandInfo.cpp, строка 137 · function

```
void FConsoleVariablesEditorCommandInfo::ClearSourceFlags()
```

AST · строки 137–146

```
139 Если (IConsoleObject* ConsoleObject = GetConsoleObjectPtr())
141   Перебор — for (const FStaticConsoleVariableFlagInfo& StaticConsoleVariableFlagInfo : SupportedFlags)
143     Вызывает ConsoleObject->ClearFlags(StaticConsoleVariableFlagInfo.Flag)
```

<a id="sym-165251"></a>

## FConsoleVariablesEditorCommandInfo::SetSourceFlag

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/ConsoleVariablesEditorCommandInfo.cpp, строка 148 · function

```
void FConsoleVariablesEditorCommandInfo::SetSourceFlag(const EConsoleVariableFlags InSource)
```

AST · строки 148–168

```
150 Если (IConsoleVariable* AsVariable = GetConsoleVariablePtr())
152   Вызывает AsVariable->Set(*AsVariable->GetString(), StartupSource)
153   Завершает вызов без значения
156 Объявляет — const uint32 OldPri = (uint32)GetSource();
157 Объявляет — const uint32 NewPri = (uint32)InSource;
158 Если (NewPri < OldPri)
160   Завершает вызов без значения
163 Если (IConsoleObject* ConsoleObject = GetConsoleObjectPtr())
165   Вызывает ClearSourceFlags()
166   Вызывает ConsoleObject->SetFlags((EConsoleVariableFlags)InSource)
```

<a id="sym-165252"></a>

## FConsoleVariablesEditorCommandInfo::GetSourceAsText

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/ConsoleVariablesEditorCommandInfo.cpp, строка 170 · function

```
FText FConsoleVariablesEditorCommandInfo::GetSourceAsText()
```

AST · строки 170–183

```
173 Если (ObjectType != EConsoleObjectType::Variable)
175   Возвращает LOCTEXT("Source_IsNotConsoleVariableButConsoleCommand", "Command")
177 Если (bSetInCurrentSession)
179   Возвращает LOCTEXT("Source_SetByCurrentPreset", "Session")
182 Возвращает ConvertConsoleVariableSetByFlagToText(GetSource())
```

<a id="sym-165253"></a>

## FConsoleVariablesEditorCommandInfo::ConvertConsoleVariableSetByFlagToText

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/ConsoleVariablesEditorCommandInfo.cpp, строка 185 · function

```
FText FConsoleVariablesEditorCommandInfo::ConvertConsoleVariableSetByFlagToText(const EConsoleVariableFlags InFlag)
```

AST · строки 185–199

```
187 Объявляет — FText ReturnValue = LOCTEXT("UnknownSource", "<UNKNOWN>");
188 Если (const FStaticConsoleVariableFlagInfo* Match = Algo::FindByPredicate( SupportedFlags, [InFlag](const FStaticConsoleVariableFlagInfo& Comparator) { return Comparator.Flag == InFlag; }))
195   Записывает в ReturnValue значение (*Match).DisplayText
198 Возвращает ReturnValue
```

<a id="sym-165254"></a>

## FConsoleVariablesEditorCommandInfo::ConvertConsoleVariableSetByFlagToText::__anon3f9e22c90102

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/ConsoleVariablesEditorCommandInfo.cpp, строка 191 · function

```
FConsoleVariablesEditorCommandInfo::ConvertConsoleVariableSetByFlagToText::__anon3f9e22c90102(const FStaticConsoleVariableFlagInfo& Comparator)
```

Лямбда AST · строки 191–193

```
190 Захват лямбды — [InFlag]
192 Возвращает Comparator.Flag == InFlag
```

<a id="sym-165255"></a>

## FConsoleVariablesEditorCommandInfo::GetCurrentValueAsString

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/ConsoleVariablesEditorCommandInfo.cpp, строка 201 · function

```
bool FConsoleVariablesEditorCommandInfo::GetCurrentValueAsString(FString & OutValueAsString)
```

AST · строки 201–211

```
203 Если (const IConsoleVariable* AsVariable = GetConsoleVariablePtr())
205   Записывает в OutValueAsString значение AsVariable->GetString()
207   Возвращает true
210 Возвращает false
```

<a id="sym-165256"></a>

## FConsoleVariablesEditorCommandInfo::IsCurrentValueDifferentFromInputValue

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/ConsoleVariablesEditorCommandInfo.cpp, строка 213 · function

```
bool FConsoleVariablesEditorCommandInfo::IsCurrentValueDifferentFromInputValue(const FString & InValueToCompare)
```

AST · строки 213–232

```
215 Если (const IConsoleVariable* AsVariable = GetConsoleVariablePtr())
218   Если (AsVariable->IsVariableFloat())
220     Объявляет — const float A = AsVariable->GetFloat();
221     Объявляет — const float B = FCString::Atof(*InValueToCompare);
222     Возвращает !FMath::IsNearlyEqual(A, B)
225   Возвращает !AsVariable->GetString().Equals(InValueToCompare)
227 Иначе
227   Если (ObjectType == EConsoleObjectType::NullObject || ObjectType == EConsoleObjectType::Command)
229     Возвращает true
231 Возвращает false
```

<a id="sym-165257"></a>

## FConsoleVariablesEditorCommandInfo::OnConsoleVariableChanged

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/ConsoleVariablesEditorCommandInfo.cpp, строка 234 · function

```
void FConsoleVariablesEditorCommandInfo::OnConsoleVariableChanged(IConsoleVariable * ChangedVariable)
```

AST · строки 234–237

```
236 Вызывает FConsoleVariablesEditorModule::Get().OnConsoleVariableChanged(*this, ChangedVariable)
```

<a id="sym-165258"></a>

## UConsoleVariablesEditorFunctionLibrary::GetCurrentlyLoadedPreset

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/ConsoleVariablesEditorFunctionLibrary.cpp, строка 17 · function

```
UConsoleVariablesAsset * UConsoleVariablesEditorFunctionLibrary::GetCurrentlyLoadedPreset()
```

AST · строки 17–22

```
19 Объявляет — const FConsoleVariablesEditorModule& ConsoleVariablesEditorModule = FConsoleVariablesEditorModule::Get();
21 Возвращает ConsoleVariablesEditorModule.GetPresetAsset()
```

<a id="sym-165259"></a>

## UConsoleVariablesEditorFunctionLibrary::LoadPresetIntoConsoleVariablesEditor

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/ConsoleVariablesEditorFunctionLibrary.cpp, строка 24 · function

```
void UConsoleVariablesEditorFunctionLibrary::LoadPresetIntoConsoleVariablesEditor(const UConsoleVariablesAsset * InAsset,const EConsoleVariablesEditorPresetImportMode InImportMode)
```

AST · строки 24–37

```
26 Если (!InAsset)
28   Вызывает UE_LOGF(LogConsoleVariablesEditor, Error, "%s: InAsset was nullptr, please verify that InAsset is valid.", __FUNCTION__)
31   Завершает вызов без значения
34 Объявляет — const FConsoleVariablesEditorModule& ConsoleVariablesEditorModule = FConsoleVariablesEditorModule::Get();
36 Вызывает ConsoleVariablesEditorModule.OpenConsoleVariablesDialogWithAssetSelected(FAssetData(InAsset), InImportMode)
```

<a id="sym-165260"></a>

## UConsoleVariablesEditorFunctionLibrary::CopyCurrentListToAsset

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/ConsoleVariablesEditorFunctionLibrary.cpp, строка 39 · function

```
bool UConsoleVariablesEditorFunctionLibrary::CopyCurrentListToAsset(UConsoleVariablesAsset * InAsset)
```

AST · строки 39–54

```
41 Если (!InAsset)
43   Вызывает UE_LOGF(LogConsoleVariablesEditor, Error, "%s: InAsset was nullptr, please verify that InAsset is valid.", __FUNCTION__)
46   Возвращает false
49 Объявляет — const FConsoleVariablesEditorModule& ConsoleVariablesEditorModule = FConsoleVariablesEditorModule::Get();
51 Вызывает InAsset->CopyFrom(ConsoleVariablesEditorModule.GetPresetAsset())
52 Вызывает InAsset->MarkPackageDirty()
53 Возвращает true
```

<a id="sym-165261"></a>

## UConsoleVariablesEditorFunctionLibrary::AddValidatedCommandToCurrentPreset

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/ConsoleVariablesEditorFunctionLibrary.cpp, строка 56 · function

```
bool UConsoleVariablesEditorFunctionLibrary::AddValidatedCommandToCurrentPreset(const FString NewCommand)
```

AST · строки 56–69

```
58 Объявляет — const FConsoleVariablesEditorModule& ConsoleVariablesEditorModule = FConsoleVariablesEditorModule::Get();
60 Если (const FReply Reply = ConsoleVariablesEditorModule.ValidateConsoleInputAndAddToCurrentPreset(FText::FromString(NewCommand)); Reply.IsEventHandled())
63   Вызывает GetCurrentlyLoadedPreset()->MarkPackageDirty()
65   Возвращает true
68 Возвращает false
```

<a id="sym-165262"></a>

## UConsoleVariablesEditorFunctionLibrary::RemoveCommandFromCurrentPreset

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/ConsoleVariablesEditorFunctionLibrary.cpp, строка 71 · function

```
bool UConsoleVariablesEditorFunctionLibrary::RemoveCommandFromCurrentPreset(const FString NewCommand)
```

AST · строки 71–85

```
73 Объявляет — const FConsoleVariablesEditorModule& ConsoleVariablesEditorModule = FConsoleVariablesEditorModule::Get();
75 Если (const bool bSuccess = GetCurrentlyLoadedPreset()->RemoveConsoleVariable(NewCommand))
77   Вызывает ConsoleVariablesEditorModule.RebuildList()
79   Вызывает GetCurrentlyLoadedPreset()->MarkPackageDirty()
81   Возвращает bSuccess
84 Возвращает false
```

<a id="sym-165263"></a>

## UConsoleVariablesEditorFunctionLibrary::GetListOfCommandsFromPreset

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/ConsoleVariablesEditorFunctionLibrary.cpp, строка 87 · function

```
bool UConsoleVariablesEditorFunctionLibrary::GetListOfCommandsFromPreset(const UConsoleVariablesAsset * InAsset,TArray<FString> & OutCommandList)
```

AST · строки 87–113

```
90 Если (!InAsset)
92   Вызывает UE_LOGF(LogConsoleVariablesEditor, Error, "%s: InAsset was nullptr, please verify that InAsset is valid.", __FUNCTION__)
95   Возвращает false
98 Вызывает OutCommandList.Empty()
99 Перебор — for (const FConsoleVariablesEditorAssetSaveData& Command : InAsset->GetSavedCommands())
101   Вызывает OutCommandList.Add(Command.CommandName)
104 Если (OutCommandList.Num() < 0)
106   Вызывает UE_LOGF(LogConsoleVariablesEditor, Error, "%s: InAsset has no saved commands. Please verify you're using the right asset.", __FUNCTION__)
109   Возвращает false
112 Возвращает true
```

<a id="sym-165264"></a>

## UConsoleVariablesEditorFunctionLibrary::SetConsoleVariableByName_Float

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/ConsoleVariablesEditorFunctionLibrary.cpp, строка 115 · function

```
bool UConsoleVariablesEditorFunctionLibrary::SetConsoleVariableByName_Float(const FString InCommandName,const float InValue)
```

AST · строки 115–119

```
118 Возвращает SetConsoleVariableByName_String(InCommandName, FString::SanitizeFloat(InValue))
```

<a id="sym-165265"></a>

## UConsoleVariablesEditorFunctionLibrary::SetConsoleVariableByName_Bool

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/ConsoleVariablesEditorFunctionLibrary.cpp, строка 121 · function

```
bool UConsoleVariablesEditorFunctionLibrary::SetConsoleVariableByName_Bool(const FString InCommandName,const bool InValue)
```

Возвращает результат SetConsoleVariableByName_String с аргументами InCommandName, InValue ? "true" : "false". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 121–125

```
124 Возвращает SetConsoleVariableByName_String(InCommandName, InValue ? "true" : "false")
```

<a id="sym-165266"></a>

## UConsoleVariablesEditorFunctionLibrary::SetConsoleVariableByName_Int

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/ConsoleVariablesEditorFunctionLibrary.cpp, строка 127 · function

```
bool UConsoleVariablesEditorFunctionLibrary::SetConsoleVariableByName_Int(const FString InCommandName,const int32 InValue)
```

AST · строки 127–131

```
130 Возвращает SetConsoleVariableByName_String(InCommandName, FString::FromInt(InValue))
```

<a id="sym-165267"></a>

## UConsoleVariablesEditorFunctionLibrary::SetConsoleVariableByName_String

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/ConsoleVariablesEditorFunctionLibrary.cpp, строка 133 · function

```
bool UConsoleVariablesEditorFunctionLibrary::SetConsoleVariableByName_String(const FString InCommandName,const FString InValue)
```

AST · строки 133–158

```
136 Объявляет — FConsoleVariablesEditorModule& ConsoleVariablesEditorModule = FConsoleVariablesEditorModule::Get();
138 Если (const TWeakPtr<FConsoleVariablesEditorCommandInfo> CommandInfo = ConsoleVariablesEditorModule.FindCommandInfoByName(InCommandName); CommandInfo.IsValid())
141   Если (CommandInfo.Pin()->GetConsoleVariablePtr())
143     Вызывает CommandInfo.Pin()->ExecuteCommand(InValue)
144     Возвращает true
147   Вызывает UE_LOGF(LogConsoleVariablesEditor, Error, "%s: Command %ls is not a variable type. Please do not enter console commands, only console variables.", __FUNCTION__, *InCommandName)
151 Иначе
153   Вызывает UE_LOGF(LogConsoleVariablesEditor, Error, "%s: FConsoleVariablesEditorCommandInfo was not foundwith given name: %ls.", __FUNCTION__, *InCommandName)
157 Возвращает false
```

<a id="sym-165268"></a>

## UConsoleVariablesEditorFunctionLibrary::GetConsoleVariableStringValue

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/ConsoleVariablesEditorFunctionLibrary.cpp, строка 160 · function

```
bool UConsoleVariablesEditorFunctionLibrary::GetConsoleVariableStringValue(const FString InCommandName,FString & OutValue)
```

AST · строки 160–179

```
163 Объявляет — FConsoleVariablesEditorModule& ConsoleVariablesEditorModule = FConsoleVariablesEditorModule::Get();
165 Если (const TWeakPtr<FConsoleVariablesEditorCommandInfo> CommandInfo = ConsoleVariablesEditorModule.FindCommandInfoByName(InCommandName); CommandInfo.IsValid())
168   Если (const IConsoleVariable* AsVariable = CommandInfo.Pin()->GetConsoleVariablePtr())
170     Записывает в OutValue значение AsVariable->GetString()
171     Возвращает true
175 Вызывает UE_LOGF(LogConsoleVariablesEditor, Error, "%s: FConsoleVariablesEditorCommandInfo was not foundwith given name: %ls.", __FUNCTION__, *InCommandName)
178 Возвращает false
```

<a id="sym-165269"></a>

## UConsoleVariablesEditorFunctionLibrary::GetConsoleVariableSourceByName

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/ConsoleVariablesEditorFunctionLibrary.cpp, строка 181 · function

```
bool UConsoleVariablesEditorFunctionLibrary::GetConsoleVariableSourceByName(const FString InCommandName,FString & OutValue)
```

AST · строки 181–196

```
183 Объявляет — FConsoleVariablesEditorModule& ConsoleVariablesEditorModule = FConsoleVariablesEditorModule::Get();
185 Если (const TWeakPtr<FConsoleVariablesEditorCommandInfo> CommandInfo = ConsoleVariablesEditorModule.FindCommandInfoByName(InCommandName); CommandInfo.IsValid())
188   Записывает в OutValue значение CommandInfo.Pin()->GetSourceAsText().ToString()
189   Возвращает true
192 Вызывает UE_LOGF(LogConsoleVariablesEditor, Error, "%s: FConsoleVariablesEditorCommandInfo was not found with given name: %ls.", __FUNCTION__, *InCommandName)
195 Возвращает false
```

<a id="sym-165270"></a>

## UConsoleVariablesEditorFunctionLibrary::GetEnableMultiUserCVarSync

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/ConsoleVariablesEditorFunctionLibrary.cpp, строка 198 · function

```
bool UConsoleVariablesEditorFunctionLibrary::GetEnableMultiUserCVarSync()
```

AST · строки 198–209

```
200 Если (const UConcertCVarSynchronization* CVarSync = GetDefault<UConcertCVarSynchronization>())
202   Возвращает CVarSync->bSyncCVarTransactions
205 Вызывает UE_LOGF(LogConsoleVariablesEditor, Error, "%s: UConcertCVarSynchronization was not found, please verify the Multi-user plugin is enabled and this object class is compiled.", __FUNCTION__)
208 Возвращает false
```

<a id="sym-165271"></a>

## UConsoleVariablesEditorFunctionLibrary::SetEnableMultiUserCVarSync

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/ConsoleVariablesEditorFunctionLibrary.cpp, строка 211 · function

```
void UConsoleVariablesEditorFunctionLibrary::SetEnableMultiUserCVarSync(bool bNewSetting)
```

AST · строки 211–222

```
213 Если (UConcertCVarSynchronization* CVarSync = GetMutableDefault<UConcertCVarSynchronization>())
215   Записывает в CVarSync->bSyncCVarTransactions значение bNewSetting
216   Завершает вызов без значения
219 Вызывает UE_LOGF(LogConsoleVariablesEditor, Error, "%s: UConcertCVarSynchronization was not found, please verify the Multi-user plugin is enabled and this object class is compiled.", __FUNCTION__)
```

<a id="sym-165272"></a>

## UE::ConsoleVariablesEditor::ModuleUtils::Private::CheckIsRunningPieAndWarnSyncDisabledInPie

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/ConsoleVariablesEditorModule.cpp, строка 32 · function

```
bool UE::ConsoleVariablesEditor::ModuleUtils::Private::CheckIsRunningPieAndWarnSyncDisabledInPie()
```

AST · строки 32–44

```
35 Объявляет — static bool bHaveWarnedAboutPIE = false;
37 Объявляет — const bool bRunningInPIE = GEditor && GEditor->IsPlaySessionInProgress();
38 Если (bRunningInPIE && !bHaveWarnedAboutPIE)
40   Вызывает UE_LOGF(LogConsoleVariablesEditor, Display, "Play In Editor is about to start or has started; Multi-User Cvar sync is suspended during PIE.")
41   Записывает в bHaveWarnedAboutPIE значение bRunningInPIE
43 Возвращает bRunningInPIE
```

<a id="sym-165273"></a>

## FConsoleVariablesEditorModule::Get

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/ConsoleVariablesEditorModule.cpp, строка 49 · function

```
FConsoleVariablesEditorModule & FConsoleVariablesEditorModule::Get()
```

Границы Ctags · строки 49–53

```
51 Объявляет — static const FName ConsoleVariablesEditorModuleName("ConsoleVariablesEditor");
52 Возвращает FModuleManager::GetModuleChecked<FConsoleVariablesEditorModule>(ConsoleVariablesEditorModuleName)
```

<a id="sym-165274"></a>

## FConsoleVariablesEditorModule::StartupModule

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/ConsoleVariablesEditorModule.cpp, строка 55 · function

```
void FConsoleVariablesEditorModule::StartupModule()
```

AST · строки 55–60

```
57 Вызывает FConsoleVariablesEditorStyle::Initialize()
59 Вызывает FCoreDelegates::OnFEngineLoopInitComplete.AddRaw(this, &FConsoleVariablesEditorModule::OnFEngineLoopInitComplete)
```

<a id="sym-165275"></a>

## FConsoleVariablesEditorModule::PreUnloadCallback

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/ConsoleVariablesEditorModule.cpp, строка 62 · function

```
void FConsoleVariablesEditorModule::PreUnloadCallback()
```

AST · строки 62–69

```
64 Если (OnConsoleObjectUnregisteredHandle.IsValid())
66   Вызывает IConsoleManager::Get().OnConsoleObjectUnregistered().Remove(OnConsoleObjectUnregisteredHandle)
67   Вызывает OnConsoleObjectUnregisteredHandle.Reset()
```

<a id="sym-165276"></a>

## FConsoleVariablesEditorModule::ShutdownModule

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/ConsoleVariablesEditorModule.cpp, строка 71 · function

```
void FConsoleVariablesEditorModule::ShutdownModule()
```

AST · строки 71–88

```
73 Вызывает UToolMenus::UnregisterOwner(this)
75 Вызывает FCoreDelegates::OnFEngineLoopInitComplete.RemoveAll(this)
77 Вызывает FConsoleVariablesEditorStyle::Shutdown()
79 Вызывает MainPanel.Reset()
81 Вызывает ConsoleObjectsMainReference.Empty()
84 Если (ISettingsModule* SettingsModule = FModuleManager::GetModulePtr<ISettingsModule>("Settings"))
86   Вызывает SettingsModule->UnregisterSettings("Project", "Plugins", "Console Variables Editor")
```

<a id="sym-165277"></a>

## FConsoleVariablesEditorModule::SavePreset

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/ConsoleVariablesEditorModule.cpp, строка 90 · function

```
void FConsoleVariablesEditorModule::SavePreset() const
```

AST · строки 90–96

```
92 Если (MainPanel.IsValid())
94   Вызывает MainPanel->SaveCurrentPreset()
```

<a id="sym-165278"></a>

## FConsoleVariablesEditorModule::SaveSpecificPreset

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/ConsoleVariablesEditorModule.cpp, строка 98 · function

```
void FConsoleVariablesEditorModule::SaveSpecificPreset(const TObjectPtr<UConsoleVariablesAsset> Preset) const
```

AST · строки 98–104

```
100 Если (MainPanel.IsValid())
102   Вызывает MainPanel->SaveSpecificPreset(Preset)
```

<a id="sym-165279"></a>

## FConsoleVariablesEditorModule::SavePresetAs

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/ConsoleVariablesEditorModule.cpp, строка 106 · function

```
void FConsoleVariablesEditorModule::SavePresetAs() const
```

AST · строки 106–112

```
108 Если (MainPanel.IsValid())
110   Вызывает MainPanel->SaveCurrentPresetAs()
```

<a id="sym-165280"></a>

## FConsoleVariablesEditorModule::SaveSpecificPresetAs

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/ConsoleVariablesEditorModule.cpp, строка 114 · function

```
void FConsoleVariablesEditorModule::SaveSpecificPresetAs(const TObjectPtr<UConsoleVariablesAsset> Preset) const
```

AST · строки 114–120

```
116 Если (MainPanel.IsValid())
118   Вызывает MainPanel->SaveSpecificPresetAs(Preset)
```

<a id="sym-165281"></a>

## FConsoleVariablesEditorModule::OpenConsoleVariablesDialogWithPreset

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/ConsoleVariablesEditorModule.cpp, строка 122 · function

```
void FConsoleVariablesEditorModule::OpenConsoleVariablesDialogWithPreset(const TObjectPtr<UConsoleVariablesAsset> Preset) const
```

AST · строки 122–129

```
125 Если (MainPanel.IsValid())
127   Вызывает MainPanel->ImportPreset(Preset)
```

<a id="sym-165282"></a>

## FConsoleVariablesEditorModule::OpenConsoleVariablesDialogWithAssetSelected

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/ConsoleVariablesEditorModule.cpp, строка 131 · function

```
void FConsoleVariablesEditorModule::OpenConsoleVariablesDialogWithAssetSelected(const FAssetData & InAssetData,const EConsoleVariablesEditorPresetImportMode InImportMode) const
```

AST · строки 131–142

```
133 Если (InAssetData.IsValid())
135   Вызывает OpenConsoleVariablesEditor()
138 Если (MainPanel.IsValid())
140   Вызывает MainPanel->ImportPreset(InAssetData, InImportMode)
```

<a id="sym-165283"></a>

## FConsoleVariablesEditorModule::QueryAndBeginTrackingConsoleVariables

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/ConsoleVariablesEditorModule.cpp, строка 144 · function

```
void FConsoleVariablesEditorModule::QueryAndBeginTrackingConsoleVariables()
```

AST · строки 144–176

```
146 Объявляет — const int32 VariableCount = ConsoleObjectsMainReference.Num();
148 Вызывает ConsoleObjectsMainReference.Empty(VariableCount)
150 Вызывает IConsoleManager::Get().ForEachConsoleObjectThatStartsWith(FConsoleObjectVisitor::CreateLambda( [this] (const TCHAR* Key, IConsoleObject* ConsoleObject) { if (!ConsoleObject || ConsoleObject->TestFlags(ECVF_Unregistered)) { return; } const TSharedRef<FConsoleVariablesEditorCommandInfo> Info = MakeShared<FConsoleVariablesEditorCommandInfo>(Key); Info->StartupSource = Info->GetSource(); Info->ConsoleObjectPtr = ConsoleObject; Info->bHasAttemptedFind = true; if (IConsoleVariable* AsVariable = ConsoleObject->AsVariable()) { Info->OnVariableChangedCallbackHandle = AsVariable->OnChangedDelegate().AddSP( Info, &FConsoleVariablesEditorCommandInfo::OnConsoleVariableChanged); } AddConsoleObjectCommandInfoToMainReference(Info); }), TEXT(""))
175 Записывает в OnConsoleObjectUnregisteredHandle значение IConsoleManager::Get().OnConsoleObjectUnregistered().AddRaw(this, &FConsoleVariablesEditorModule::OnConsoleObjectUnregistered)
```

<a id="sym-165284"></a>

## FConsoleVariablesEditorModule::QueryAndBeginTrackingConsoleVariables::__anon5b981a040102

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/ConsoleVariablesEditorModule.cpp, строка 152 · function

```
FConsoleVariablesEditorModule::QueryAndBeginTrackingConsoleVariables::__anon5b981a040102(const TCHAR* Key, IConsoleObject* ConsoleObject)
```

Лямбда AST · строки 152–172

```
151 Захват лямбды — [this]
153 Если (!ConsoleObject || ConsoleObject->TestFlags(ECVF_Unregistered))
155   Завершает вызов без значения
158 Объявляет — const TSharedRef<FConsoleVariablesEditorCommandInfo> Info = MakeShared<FConsoleVariablesEditorCommandInfo>(Key);
161 Записывает в Info->StartupSource значение Info->GetSource()
162 Записывает в Info->ConsoleObjectPtr значение ConsoleObject
163 Записывает в Info->bHasAttemptedFind значение true
165 Если (IConsoleVariable* AsVariable = ConsoleObject->AsVariable())
167   Записывает в Info->OnVariableChangedCallbackHandle значение AsVariable->OnChangedDelegate().AddSP( Info, &FConsoleVariablesEditorCommandInfo::OnConsoleVariableChanged)
171 Вызывает AddConsoleObjectCommandInfoToMainReference(Info)
```

<a id="sym-165285"></a>

## FConsoleVariablesEditorModule::AddConsoleObjectCommandInfoToMainReference

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/ConsoleVariablesEditorModule.cpp, строка 178 · function

```
void FConsoleVariablesEditorModule::AddConsoleObjectCommandInfoToMainReference(TSharedRef<FConsoleVariablesEditorCommandInfo> InCommandInfo)
```

Передаёт управление ConsoleObjectsMainReference.Add с аргументами InCommandInfo->Command, InCommandInfo. Сам вызов записан как отдельная инструкция.

AST · строки 178–181

```
180 Вызывает ConsoleObjectsMainReference.Add(InCommandInfo->Command, InCommandInfo)
```

<a id="sym-165286"></a>

## FConsoleVariablesEditorModule::FindCommandInfoByName

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/ConsoleVariablesEditorModule.cpp, строка 183 · function

```
TWeakPtr<FConsoleVariablesEditorCommandInfo> FConsoleVariablesEditorModule::FindCommandInfoByName(const FString & NameToSearch,ESearchCase::Type InSearchCase)
```

AST · строки 183–187

```
185 Объявляет — TSharedPtr<FConsoleVariablesEditorCommandInfo>* Match = ConsoleObjectsMainReference.Find(NameToSearch);
186 Возвращает Match ? *Match : nullptr
```

<a id="sym-165287"></a>

## FConsoleVariablesEditorModule::FindCommandInfosMatchingTokens

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/ConsoleVariablesEditorModule.cpp, строка 189 · function

```
TArray<TWeakPtr<FConsoleVariablesEditorCommandInfo>> FConsoleVariablesEditorModule::FindCommandInfosMatchingTokens(const TArray<FString> & InTokens,ESearchCase::Type InSearchCase)
```

AST · строки 189–226

```
192 Объявляет — TArray<TWeakPtr<FConsoleVariablesEditorCommandInfo>> ReturnValue;
194 Перебор — for (const TPair<FString, TSharedPtr<FConsoleVariablesEditorCommandInfo>>& It : ConsoleObjectsMainReference)
196   Объявляет — const TSharedPtr<FConsoleVariablesEditorCommandInfo>& CommandInfo = It.Value;
197   Объявляет — FString CommandSearchableText = CommandInfo->Command + " " + CommandInfo->GetHelpText() + " " + CommandInfo->GetSourceAsText().ToString();
199   Перебор — for (const FString& Token : InTokens)
201     Объявляет — bool bMatchFound = false;
204     Объявляет — const FString SpaceDelimiter = " ";
205     Объявляет — TArray<FString> OutSpacedArray;
206     Если (Token.Contains(SpaceDelimiter) && Token.ParseIntoArray(OutSpacedArray, *SpaceDelimiter, true) > 1)
208       Записывает в bMatchFound значение Algo::AllOf(OutSpacedArray, [&CommandSearchableText, InSearchCase](const FString& Comparator) { return CommandSearchableText.Contains(Comparator, InSearchCase); })
213     Иначе
215       Записывает в bMatchFound значение CommandSearchableText.Contains(Token, InSearchCase)
218     Если (bMatchFound)
220       Вызывает ReturnValue.Add(CommandInfo)
225 Возвращает ReturnValue
```

<a id="sym-165288"></a>

## FConsoleVariablesEditorModule::FindCommandInfosMatchingTokens::__anon5b981a040202

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/ConsoleVariablesEditorModule.cpp, строка 209 · function

```
FConsoleVariablesEditorModule::FindCommandInfosMatchingTokens::__anon5b981a040202(const FString& Comparator)
```

Лямбда AST · строки 209–211

```
208 Захват лямбды — [&CommandSearchableText, InSearchCase]
210 Возвращает CommandSearchableText.Contains(Comparator, InSearchCase)
```

<a id="sym-165289"></a>

## FConsoleVariablesEditorModule::GetPresetAsset

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/ConsoleVariablesEditorModule.cpp, строка 228 · function

```
TObjectPtr<UConsoleVariablesAsset> FConsoleVariablesEditorModule::GetPresetAsset() const
```

AST · строки 228–231

```
230 Возвращает EditingPresetAsset
```

<a id="sym-165290"></a>

## FConsoleVariablesEditorModule::GetGlobalSearchAsset

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/ConsoleVariablesEditorModule.cpp, строка 233 · function

```
TObjectPtr<UConsoleVariablesAsset> FConsoleVariablesEditorModule::GetGlobalSearchAsset() const
```

AST · строки 233–236

```
235 Возвращает EditingGlobalSearchAsset
```

<a id="sym-165291"></a>

## FConsoleVariablesEditorModule::ValidateConsoleInputAndAddToCurrentPreset

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/ConsoleVariablesEditorModule.cpp, строка 238 · function

```
FReply FConsoleVariablesEditorModule::ValidateConsoleInputAndAddToCurrentPreset(const FText & CommittedText) const
```

Возвращает результат MainPanel->ValidateConsoleInputAndAddToCurrentPreset с аргументами CommittedText. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 238–241

```
240 Возвращает MainPanel->ValidateConsoleInputAndAddToCurrentPreset(CommittedText)
```

<a id="sym-165292"></a>

## FConsoleVariablesEditorModule::RebuildList

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/ConsoleVariablesEditorModule.cpp, строка 243 · function

```
void FConsoleVariablesEditorModule::RebuildList(const FString InConsoleCommandToScrollTo,bool bShouldCacheValues) const
```

Передаёт управление MainPanel->RebuildList с аргументами InConsoleCommandToScrollTo, bShouldCacheValues. Сам вызов записан как отдельная инструкция.

AST · строки 243–246

```
245 Вызывает MainPanel->RebuildList(InConsoleCommandToScrollTo, bShouldCacheValues)
```

<a id="sym-165293"></a>

## FConsoleVariablesEditorModule::RefreshList

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/ConsoleVariablesEditorModule.cpp, строка 248 · function

```
void FConsoleVariablesEditorModule::RefreshList() const
```

Передаёт управление MainPanel->RefreshList без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 248–251

```
250 Вызывает MainPanel->RefreshList()
```

<a id="sym-165294"></a>

## FConsoleVariablesEditorModule::UpdatePresetValuesForSave

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/ConsoleVariablesEditorModule.cpp, строка 253 · function

```
void FConsoleVariablesEditorModule::UpdatePresetValuesForSave(TObjectPtr<UConsoleVariablesAsset> InAsset)
```

Передаёт управление MainPanel->UpdatePresetValuesForSave с аргументами InAsset. Сам вызов записан как отдельная инструкция.

AST · строки 253–256

```
255 Вызывает MainPanel->UpdatePresetValuesForSave(InAsset)
```

<a id="sym-165295"></a>

## FConsoleVariablesEditorModule::PopulateGlobalSearchAssetWithVariablesMatchingTokens

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/ConsoleVariablesEditorModule.cpp, строка 258 · function

```
bool FConsoleVariablesEditorModule::PopulateGlobalSearchAssetWithVariablesMatchingTokens(const TArray<FString> & InTokens)
```

AST · строки 258–277

```
261 Объявляет — TArray<FConsoleVariablesEditorAssetSaveData> NullList;
262 Вызывает EditingGlobalSearchAsset->ReplaceSavedCommands(NullList)
264 Перебор — for (const TWeakPtr<FConsoleVariablesEditorCommandInfo>& CommandInfo : FindCommandInfosMatchingTokens(InTokens))
266   Вызывает EditingGlobalSearchAsset->AddOrSetConsoleObjectSavedData( { CommandInfo.Pin()->Command, CommandInfo.Pin()->GetConsoleVariablePtr() ? CommandInfo.Pin()->GetConsoleVariablePtr()->GetString() : "", ECheckBoxState::Checked } )
276 Возвращает EditingGlobalSearchAsset->GetSavedCommandsCount() > 0
```

<a id="sym-165296"></a>

## FConsoleVariablesEditorModule::SendMultiUserConsoleVariableChange

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/ConsoleVariablesEditorModule.cpp, строка 279 · function

```
void FConsoleVariablesEditorModule::SendMultiUserConsoleVariableChange(ERemoteCVarChangeType InChangeType,const FString & InVariableName,const FString & InValueAsString,EConsoleVariableFlags InFlags)
```

AST · строки 279–286

```
281 Объявляет — using namespace UE::ConsoleVariablesEditor::ModuleUtils::Private;
282 Если (MainPanel->GetMultiUserManager().IsLocalUserInMultiUserSession() && !CheckIsRunningPieAndWarnSyncDisabledInPie())
284   Вызывает MainPanel->GetMultiUserManager().SendConsoleVariableChange(InChangeType, InVariableName, InValueAsString, InFlags)
```

<a id="sym-165297"></a>

## FConsoleVariablesEditorModule::OnRemoteCvarChanged

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/ConsoleVariablesEditorModule.cpp, строка 288 · function

```
void FConsoleVariablesEditorModule::OnRemoteCvarChanged(ERemoteCVarChangeType InChangeType,const FString InName,const FString InValue,EConsoleVariableFlags InFlags)
```

AST · строки 288–325

```
290 Объявляет — using namespace UE::ConsoleVariablesEditor::ModuleUtils::Private;
291 Если (MainPanel->GetMultiUserManager().IsLocalUserInMultiUserSession() && !CheckIsRunningPieAndWarnSyncDisabledInPie() && GetDefault<UConcertCVarSynchronization>()->bSyncCVarTransactions)
295   Объявляет — FScopeMultiUserReceiveCVar CVarChange(*InName, CommandsReceivedFromMultiUser);
297   Объявляет — FConsoleVariablesEditorCommandInfo Info(InName);
298   Если (IConsoleVariable* AsVariable = Info.GetConsoleVariablePtr())
300     Вызывает AsVariable->Set(*InValue, (EConsoleVariableFlags)(InFlags & ECVF_SetByMask))
302   Иначе
304     Вызывает GEngine->Exec(FConsoleVariablesEditorCommandInfo::GetCurrentWorld(), *FString::Printf(TEXT("%s %s"), *InName, *InValue))
308   Если (InChangeType == ERemoteCVarChangeType::Remove)
310     Вызывает EditingPresetAsset->RemoveConsoleVariable(InName)
312   Иначе
314     Вызывает EditingPresetAsset->AddOrSetConsoleObjectSavedData( { InName, InValue, ECheckBoxState::Checked } )
323   Вызывает MainPanel->OnRemoteCvarChanged()
```

<a id="sym-165298"></a>

## FConsoleVariablesEditorModule::OnFEngineLoopInitComplete

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/ConsoleVariablesEditorModule.cpp, строка 327 · function

```
void FConsoleVariablesEditorModule::OnFEngineLoopInitComplete()
```

AST · строки 327–335

```
329 Вызывает RegisterMenuItem()
330 Вызывает RegisterProjectSettings()
331 Вызывает QueryAndBeginTrackingConsoleVariables()
332 Вызывает CreateEditingPresets()
334 Записывает в MainPanel значение MakeShared<FConsoleVariablesEditorMainPanel>()
```

<a id="sym-165299"></a>

## FConsoleVariablesEditorModule::RegisterMenuItem

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/ConsoleVariablesEditorModule.cpp, строка 337 · function

```
void FConsoleVariablesEditorModule::RegisterMenuItem()
```

AST · строки 337–348

```
339 Объявляет — FTabSpawnerEntry& BrowserSpawnerEntry = FGlobalTabmanager::Get()->RegisterNomadTabSpawner( ConsoleVariablesToolkitPanelTabId, FOnSpawnTab::CreateRaw(this, & FConsoleVariablesEditorModule::SpawnMainPanelTab)) .SetIcon(FSlateIcon(FConsoleVariablesEditorStyle::Get().GetStyleSetName(), "ConsoleVariables.ToolbarButton", "ConsoleVariables.ToolbarButton.Small")) .SetDisplayName(LOCTEXT("OpenConsoleVariablesEditorMenuItem", "Console Variables")) .SetTooltipText(LOCTEXT("OpenConsoleVariablesEditorTooltip", "Open the Console Variables Editor")) .SetMenuType(ETabSpawnerMenuType::Enabled);
347 Вызывает BrowserSpawnerEntry.SetGroup(WorkspaceMenu::GetMenuStructure().GetLevelEditorCategory())
```

<a id="sym-165300"></a>

## FConsoleVariablesEditorModule::RegisterProjectSettings

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/ConsoleVariablesEditorModule.cpp, строка 350 · function

```
void FConsoleVariablesEditorModule::RegisterProjectSettings() const
```

AST · строки 350–361

```
352 Объявляет — ISettingsModule& SettingsModule = FModuleManager::LoadModuleChecked<ISettingsModule>("Settings");
355 Объявляет — const TSharedPtr<ISettingsSection> ProjectSettingsSectionPtr = SettingsModule.RegisterSettings( "Project", "Plugins", "Console Variables Editor", LOCTEXT("ConsoleVariablesSettingsCategoryDisplayName", "Console Variables Editor"), LOCTEXT("ConsoleVariablesSettingsDescription", "Configure the Console Variables Editor user settings"), GetMutableDefault<UConsoleVariablesEditorProjectSettings>());
```

<a id="sym-165301"></a>

## FConsoleVariablesEditorModule::OnConsoleVariableChanged

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/ConsoleVariablesEditorModule.cpp, строка 363 · function

```
void FConsoleVariablesEditorModule::OnConsoleVariableChanged(FConsoleVariablesEditorCommandInfo & CommandInfo,IConsoleVariable * ChangedVariable)
```

AST · строки 363–432

```
366 Если (IsEngineExitRequested() || GIsAutomationTesting)
368   Завершает вызов без значения
371 Вызывает check(EditingPresetAsset)
374 Объявляет — const FString& Key = CommandInfo.Command;
376 Объявляет — FConsoleVariablesEditorAssetSaveData FoundData;
377 Объявляет — bool bIsVariableCurrentlyTracked = EditingPresetAsset->FindSavedDataByCommandString(Key, FoundData, ESearchCase::IgnoreCase);
379 Объявляет — const UConsoleVariablesEditorProjectSettings* Settings = GetDefault<UConsoleVariablesEditorProjectSettings>();
380 Вызывает check(Settings)
382 Если (!bIsVariableCurrentlyTracked)
386   Если (Settings->bAddAllChangedConsoleVariablesToCurrentPreset && !Settings->ChangedConsoleVariableSkipList.Contains(Key) && CommandInfo.IsCurrentValueDifferentFromInputValue(CommandInfo.StartupValueAsString))
390     Если (MainPanel.IsValid())
392       Вызывает MainPanel->AddConsoleObjectToCurrentPreset( Key, // If we're not in preset mode then pass empty value
						// This forces the row to get the current value at the time it's generated MainPanel->GetEditorListMode() == FConsoleVariablesEditorList::EConsoleVariablesEditorListMode::Preset ? ChangedVariable->GetString() : "", true )
402       Записывает в bIsVariableCurrentlyTracked значение true
407 Если (MainPanel.IsValid())
409   Вызывает MainPanel->RefreshList()
413 Если (bIsVariableCurrentlyTracked)
415   Если (MainPanel.IsValid())
417     Вызывает MainPanel->UpdateCachedValue(Key, ChangedVariable->GetString())
426   Если (!CommandsReceivedFromMultiUser.Find(Key))
428     Вызывает SendMultiUserConsoleVariableChange(ERemoteCVarChangeType::Update, Key, ChangedVariable->GetString(), ChangedVariable->GetFlags())
```

<a id="sym-165302"></a>

## FConsoleVariablesEditorModule::OnConsoleObjectUnregistered

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/ConsoleVariablesEditorModule.cpp, строка 434 · function

```
void FConsoleVariablesEditorModule::OnConsoleObjectUnregistered(const TCHAR * InName,IConsoleObject * InConsoleObject)
```

AST · строки 434–465

```
437 Если (IsEngineExitRequested())
439   Завершает вызов без значения
442 Если (ensure(InName))
444   Если (ensure(EditingPresetAsset))
446     Вызывает EditingPresetAsset->RemoveConsoleVariable(InName)
450 Объявляет — TSharedPtr<FConsoleVariablesEditorCommandInfo> Found;
451 Если (ConsoleObjectsMainReference.RemoveAndCopyValue(InName, Found))
453   Если (Found.IsValid())
456     Записывает в Found->ConsoleObjectPtr значение nullptr
459   Если (MainPanel.IsValid())
462     Вызывает MainPanel->RefreshList()
```

<a id="sym-165303"></a>

## FConsoleVariablesEditorModule::AllocateTransientPreset

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/ConsoleVariablesEditorModule.cpp, строка 467 · function

```
TObjectPtr<UConsoleVariablesAsset> FConsoleVariablesEditorModule::AllocateTransientPreset(const FName DesiredName) const
```

AST · строки 467–477

```
469 Объявляет — const FString PackageName = "/Temp/ConsoleVariablesEditor/PendingConsoleVariablesPresets";
471 Объявляет — UPackage* NewPackage = CreatePackage(*PackageName);
472 Вызывает NewPackage->SetFlags(RF_Transient)
473 Вызывает NewPackage->AddToRoot()
475 Возвращает NewObject<UConsoleVariablesAsset>( NewPackage, DesiredName, RF_Transient | RF_Transactional | RF_Standalone)
```

<a id="sym-165304"></a>

## FConsoleVariablesEditorModule::CreateEditingPresets

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/ConsoleVariablesEditorModule.cpp, строка 479 · function

```
void FConsoleVariablesEditorModule::CreateEditingPresets()
```

AST · строки 479–484

```
481 Записывает в EditingPresetAsset значение AllocateTransientPreset("ConsoleVariablesPreset_PendingPreset")
483 Записывает в EditingGlobalSearchAsset значение AllocateTransientPreset("ConsoleVariablesPreset_GlobalSearch")
```

<a id="sym-165305"></a>

## FConsoleVariablesEditorModule::SpawnMainPanelTab

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/ConsoleVariablesEditorModule.cpp, строка 486 · function

```
TSharedRef<SDockTab> FConsoleVariablesEditorModule::SpawnMainPanelTab(const FSpawnTabArgs & Args)
```

AST · строки 486–493

```
488 Объявляет — const TSharedRef<SDockTab> DockTab = SNew(SDockTab).TabRole(ETabRole::NomadTab);
489 Вызывает DockTab->SetContent(MainPanel->GetOrCreateWidget())
490 Вызывает MainPanel->RebuildList()
492 Возвращает DockTab
```

<a id="sym-165306"></a>

## FConsoleVariablesEditorModule::OpenConsoleVariablesEditor

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/ConsoleVariablesEditorModule.cpp, строка 495 · function

```
void FConsoleVariablesEditorModule::OpenConsoleVariablesEditor()
```

AST · строки 495–498

```
497 Вызывает FGlobalTabmanager::Get()->TryInvokeTab(ConsoleVariablesToolkitPanelTabId)
```

<a id="sym-165307"></a>

## FConsoleVariablesEditorModule::AddReferencedObjects

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/ConsoleVariablesEditorModule.cpp, строка 500 · function

```
void FConsoleVariablesEditorModule::AddReferencedObjects(FReferenceCollector & Collector)
```

AST · строки 500–504

```
502 Вызывает Collector.AddReferencedObject(EditingPresetAsset)
503 Вызывает Collector.AddReferencedObject(EditingGlobalSearchAsset)
```

<a id="sym-165308"></a>

## FConsoleVariablesEditorModule::GetReferencerName

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/ConsoleVariablesEditorModule.cpp, строка 506 · function

```
FString FConsoleVariablesEditorModule::GetReferencerName() const
```

Возвращает результат TEXT с аргументами "FConsoleVariablesEditorModule". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 506–509

```
508 Возвращает TEXT("FConsoleVariablesEditorModule")
```

<a id="sym-165309"></a>

## FConsoleVariablesEditorStyle::Initialize

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/ConsoleVariablesEditorStyle.cpp, строка 15 · function

```
void FConsoleVariablesEditorStyle::Initialize()
```

AST · строки 15–22

```
17 Если (!StyleInstance.IsValid())
19   Записывает в StyleInstance значение Create()
20   Вызывает FSlateStyleRegistry::RegisterSlateStyle(*StyleInstance)
```

<a id="sym-165310"></a>

## FConsoleVariablesEditorStyle::Shutdown

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/ConsoleVariablesEditorStyle.cpp, строка 24 · function

```
void FConsoleVariablesEditorStyle::Shutdown()
```

AST · строки 24–29

```
26 Вызывает FSlateStyleRegistry::UnRegisterSlateStyle(*StyleInstance)
27 Вызывает ensure(StyleInstance.IsUnique())
28 Вызывает StyleInstance.Reset()
```

<a id="sym-165311"></a>

## FConsoleVariablesEditorStyle::ReloadTextures

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/ConsoleVariablesEditorStyle.cpp, строка 31 · function

```
void FConsoleVariablesEditorStyle::ReloadTextures()
```

AST · строки 31–34

```
33 Вызывает FSlateApplication::Get().GetRenderer()->ReloadTextureResources()
```

<a id="sym-165312"></a>

## FConsoleVariablesEditorStyle::Get

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/ConsoleVariablesEditorStyle.cpp, строка 36 · function

```
const ISlateStyle & FConsoleVariablesEditorStyle::Get()
```

Границы Ctags · строки 36–39

```
38 Возвращает *StyleInstance
```

<a id="sym-165313"></a>

## FConsoleVariablesEditorStyle::GetStyleSetName

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/ConsoleVariablesEditorStyle.cpp, строка 41 · function

```
const FName & FConsoleVariablesEditorStyle::GetStyleSetName() const
```

Границы Ctags · строки 41–45

```
43 Объявляет — static FName ConsoleVariablesStyleSetName(TEXT("ConsoleVariablesEditor"));
44 Возвращает ConsoleVariablesStyleSetName
```

<a id="sym-165314"></a>

## FConsoleVariablesEditorStyle::GetBrush

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/ConsoleVariablesEditorStyle.cpp, строка 47 · function

```
const FSlateBrush * FConsoleVariablesEditorStyle::GetBrush(const FName PropertyName,const ANSICHAR * Specifier,const ISlateStyle * RequestingStyle) const
```

Возвращает результат StyleInstance->GetBrush с аргументами PropertyName, Specifier. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 47–50

```
49 Возвращает StyleInstance->GetBrush(PropertyName, Specifier)
```

<a id="sym-165315"></a>

## FConsoleVariablesEditorStyle::GetExternalPluginContent

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/ConsoleVariablesEditorStyle.cpp, строка 65 · function

```
FString FConsoleVariablesEditorStyle::GetExternalPluginContent(const FString & PluginName,const FString & RelativePath,const ANSICHAR * Extension)
```

AST · строки 65–69

```
67 Объявляет — FString ContentDir = IPluginManager::Get().FindPlugin(PluginName)->GetBaseDir() / RelativePath + Extension;
68 Возвращает ContentDir
```

<a id="sym-165316"></a>

## FConsoleVariablesEditorStyle::Create

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/ConsoleVariablesEditorStyle.cpp, строка 71 · function

```
TSharedRef<FSlateStyleSet> FConsoleVariablesEditorStyle::Create()
```

AST · строки 71–108

```
73 Объявляет — TSharedRef<FSlateStyleSet> Style = MakeShared<FSlateStyleSet>("ConsoleVariablesEditor");
75 Объявляет — TSharedPtr<IPlugin> Plugin = IPluginManager::Get().FindPlugin(TEXT("ConsoleVariables"));
76 Вызывает check(Plugin.IsValid())
77 Если (Plugin.IsValid())
79   Вызывает Style->SetContentRoot(FPaths::Combine(Plugin->GetBaseDir(), TEXT("Resources")))
82 Вызывает Style->SetCoreContentRoot(FPaths::EngineContentDir() / TEXT("Slate"))
85 Вызывает Style->Set("ConsoleVariables.ToolbarButton", new IMAGE_BRUSH_SVG("Icons/ConsoleVariables", Icon40x40))
86 Вызывает Style->Set("ConsoleVariables.ToolbarButton.Small", new IMAGE_BRUSH_SVG("Icons/ConsoleVariables", Icon20x20))
88 Вызывает Style->Set("ConsoleVariables.Favorite.Outline", new IMAGE_BRUSH_SVG("Icons/FavoriteOutline", Icon40x40))
89 Вызывает Style->Set("ConsoleVariables.Favorite.Outline.Small", new IMAGE_BRUSH_SVG("Icons/FavoriteOutline", Icon16x16))
91 Вызывает Style->Set("ConsoleVariables.GlobalSearch", new IMAGE_BRUSH_SVG("Icons/SearchGlobal", Icon40x40))
92 Вызывает Style->Set("ConsoleVariables.GlobalSearch.Small", new IMAGE_BRUSH_SVG("Icons/SearchGlobal", Icon16x16))
95 Вызывает Style->Set("ConsoleVariablesEditor.GroupBorder", new BOX_BRUSH("Common/DarkGroupBorder", FMargin(4.0f / 16.0f)))
96 Вызывает Style->Set("ConsoleVariablesEditor.BrightBorder", new FSlateColorBrush(FStyleColors::Header))
99 Вызывает Style->Set("ConsoleVariablesEditor.HeaderRowBorder", new FSlateColorBrush(FStyleColors::Black))
100 Вызывает Style->Set("ConsoleVariablesEditor.CommandGroupBorder", new BOX_BRUSH("Common/DarkGroupBorder", FMargin(4.0f / 16.0f)))
101 Вызывает Style->Set("ConsoleVariablesEditor.DefaultBorder", new FSlateColorBrush(FStyleColors::Transparent))
105 Вызывает Style->Set("Icons.MultiUser", new IMAGE_PLUGIN_BRUSH_SVG("ConcertSharedSlate","Content/Icons/icon_MultiUser", Icon16x16))
107 Возвращает Style
```

<a id="sym-165317"></a>

## FConsoleVariablesEditorStyle::Initialize

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/ConsoleVariablesEditorStyle.h, строка 11 · prototype

```
void FConsoleVariablesEditorStyle::Initialize()
```

[Разбор связанной реализации](symbols-0166.md#sym-165309)

<a id="sym-165318"></a>

## FConsoleVariablesEditorStyle::Shutdown

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/ConsoleVariablesEditorStyle.h, строка 13 · prototype

```
void FConsoleVariablesEditorStyle::Shutdown()
```

[Разбор связанной реализации](symbols-0166.md#sym-165310)

<a id="sym-165319"></a>

## FConsoleVariablesEditorStyle::ReloadTextures

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/ConsoleVariablesEditorStyle.h, строка 15 · prototype

```
void FConsoleVariablesEditorStyle::ReloadTextures()
```

[Разбор связанной реализации](symbols-0166.md#sym-165311)

<a id="sym-165320"></a>

## FConsoleVariablesEditorStyle::Get

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/ConsoleVariablesEditorStyle.h, строка 17 · prototype

```
const ISlateStyle & FConsoleVariablesEditorStyle::Get()
```

[Разбор связанной реализации](symbols-0166.md#sym-165312)

<a id="sym-165321"></a>

## FConsoleVariablesEditorStyle::GetStyleSetName

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/ConsoleVariablesEditorStyle.h, строка 19 · prototype

```
const FName & FConsoleVariablesEditorStyle::GetStyleSetName() const
```

[Разбор связанной реализации](symbols-0166.md#sym-165313)

<a id="sym-165322"></a>

## FConsoleVariablesEditorStyle::GetBrush

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/ConsoleVariablesEditorStyle.h, строка 21 · prototype

```
const FSlateBrush * FConsoleVariablesEditorStyle::GetBrush(const FName PropertyName,const ANSICHAR * Specifier=nullptr,const ISlateStyle * RequestingStyle=nullptr) const
```

[Разбор связанной реализации](symbols-0166.md#sym-165314)

<a id="sym-165323"></a>

## FConsoleVariablesEditorStyle::GetWidgetStyle

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/ConsoleVariablesEditorStyle.h, строка 24 · function

```
const WidgetStyleType & FConsoleVariablesEditorStyle::GetWidgetStyle(FName PropertyName,const ANSICHAR * Specifier=nullptr)
```

Границы Ctags · строки 24–27

```
26 Возвращает StyleInstance->GetWidgetStyle<WidgetStyleType>(PropertyName, Specifier)
```

<a id="sym-165324"></a>

## FConsoleVariablesEditorStyle::GetExternalPluginContent

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/ConsoleVariablesEditorStyle.h, строка 31 · prototype

```
FString FConsoleVariablesEditorStyle::GetExternalPluginContent(const FString & PluginName,const FString & RelativePath,const ANSICHAR * Extension)
```

[Разбор связанной реализации](symbols-0166.md#sym-165315)

<a id="sym-165325"></a>

## FConsoleVariablesEditorStyle::Create

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/ConsoleVariablesEditorStyle.h, строка 33 · prototype

```
TSharedRef<FSlateStyleSet> FConsoleVariablesEditorStyle::Create()
```

[Разбор связанной реализации](symbols-0166.md#sym-165316)

<a id="sym-165326"></a>

## UConsoleVariablesEditorFactory::UConsoleVariablesEditorFactory

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Factories/ConsoleVariablesEditorFactory.cpp, строка 13 · function

```
UConsoleVariablesEditorFactory::UConsoleVariablesEditorFactory()
```

AST · строки 13–22

```
15 Записывает в SupportedClass значение UConsoleVariablesAsset::StaticClass()
18 Записывает в bCreateNew значение true
21 Записывает в bEditAfterNew значение true
```

<a id="sym-165327"></a>

## UConsoleVariablesEditorFactory::FactoryCreateNew

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Factories/ConsoleVariablesEditorFactory.cpp, строка 24 · function

```
UObject * UConsoleVariablesEditorFactory::FactoryCreateNew(UClass * InClass,UObject * InParent,FName InName,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

AST · строки 24–27

```
26 Возвращает NewObject<UConsoleVariablesAsset>(InParent, InClass, InName, Flags)
```

<a id="sym-165328"></a>

## UConsoleVariablesEditorFactory::ShouldShowInNewMenu

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Factories/ConsoleVariablesEditorFactory.cpp, строка 29 · function

```
bool UConsoleVariablesEditorFactory::ShouldShowInNewMenu() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 29–32

```
31 Возвращает true
```

<a id="sym-165329"></a>

## UConsoleVariablesEditorFactory::UConsoleVariablesEditorFactory

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Factories/ConsoleVariablesEditorFactory.h, строка 17 · prototype

```
UConsoleVariablesEditorFactory::UConsoleVariablesEditorFactory()
```

[Разбор связанной реализации](symbols-0166.md#sym-165326)

<a id="sym-165330"></a>

## UConsoleVariablesEditorFactory::FactoryCreateNew

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Factories/ConsoleVariablesEditorFactory.h, строка 19 · prototype

```
UObject * UConsoleVariablesEditorFactory::FactoryCreateNew(UClass * InClass,UObject * InParent,FName InName,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

[Разбор связанной реализации](symbols-0166.md#sym-165327)

<a id="sym-165331"></a>

## UConsoleVariablesEditorFactory::ShouldShowInNewMenu

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Factories/ConsoleVariablesEditorFactory.h, строка 20 · prototype

```
bool UConsoleVariablesEditorFactory::ShouldShowInNewMenu() const
```

[Разбор связанной реализации](symbols-0166.md#sym-165328)

<a id="sym-165332"></a>

## SConsoleVariableSessionRow::SLATE_BEGIN_ARGS

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/MultiUser/ConcertConsoleVariableSessionCustomization.cpp, строка 51 · function

```
SConsoleVariableSessionRow::SLATE_BEGIN_ARGS(SConsoleVariableSessionRow)
```

AST · строки 51–51

```
51 Пустое тело функции.
```

<a id="sym-165333"></a>

## SConsoleVariableSessionRow::Construct

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/MultiUser/ConcertConsoleVariableSessionCustomization.cpp, строка 56 · function

```
void SConsoleVariableSessionRow::Construct(const FArguments & InArgs,TWeakPtr<IConcertSyncClient> InSyncClient,TWeakPtr<IConcertClientSession> InClientSession,TSharedPtr<FConcertCVarDetails> InClientInfo,const TSharedRef<STableViewBase> & InOwnerTableView)
```

AST · строки 56–70

```
60 Записывает в SyncClient значение MoveTemp(InSyncClient)
61 Записывает в ClientSession значение MoveTemp(InClientSession)
62 Записывает в ClientSetting значение MoveTemp(InClientInfo)
63 Вызывает SMultiColumnTableRow<TSharedPtr<FConcertCVarDetails>>::Construct( FSuperRowType::FArguments() .Style(&FAppStyle::Get().GetWidgetStyle<FTableRowStyle>("TableView.AlternatingRow")), InOwnerTableView )
69 Вызывает SetToolTipText(MakeAttributeSP(this, &SConsoleVariableSessionRow::GetRowToolTip))
```

<a id="sym-165334"></a>

## SConsoleVariableSessionRow::GenerateWidgetForColumn

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/MultiUser/ConcertConsoleVariableSessionCustomization.cpp, строка 73 · function

```
TSharedRef<SWidget> SConsoleVariableSessionRow::GenerateWidgetForColumn(const FName & ColumnName)
```

AST · строки 73–120

```
75 Операция — using ThisType = SConsoleVariableSessionRow;
76 Если (ColumnName == ConsoleVariableSessionUI::DisplayNameColumnName)
78   Возвращает SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(FMargin(4.0f, 0.0f, 0.0f, 0.0f)) [ SNew(STextBlock) .Font(this, &SConsoleVariableSessionRow::GetAvatarFont) .ColorAndOpacity(this, &SConsoleVariableSessionRow::GetAvatarColor) .Text(FEditorFontGlyphs::Square) ] // The client display name. +SHorizontalBox::Slot() .VAlign(VAlign_Center) [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("NoBorder")) .ColorAndOpacity(FLinearColor(0.75f, 0.75f, 0.75f)) .Padding(FMargin(6.0f, 4.0f)) [ SNew(STextBlock) .Font(FAppStyle::GetFontStyle("BoldFont")) .Text(GetDisplayName()) ] ]
105 Иначе
107   Вызывает check(ColumnName == ConsoleVariableSessionUI::TransactColumnName)
109   Возвращает SNew(SHorizontalBox) +SHorizontalBox::Slot() .HAlign(HAlign_Left) [ SAssignNew(Transact,SCheckBox) .IsChecked(this, &ThisType::GetTransactState) .OnCheckStateChanged(this, &ThisType::SetTransactState) .IsEnabled(this, &ThisType::CheckBoxEnabled) .ToolTipText_Lambda([this](){return GetTransactToolTip();}) ]
```

<a id="sym-165335"></a>

## SConsoleVariableSessionRow::GenerateWidgetForColumn::__anond95b66080102

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/MultiUser/ConcertConsoleVariableSessionCustomization.cpp, строка 117 · function

```
SConsoleVariableSessionRow::GenerateWidgetForColumn::__anond95b66080102()
```

Лямбда AST · строки 117–117

```
117 Захват лямбды — [this]
117 Возвращает GetTransactToolTip()
```

<a id="sym-165336"></a>

## SConsoleVariableSessionRow::GetToolTipNoSync

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/MultiUser/ConcertConsoleVariableSessionCustomization.cpp, строка 122 · function

```
FText SConsoleVariableSessionRow::GetToolTipNoSync()
```

AST · строки 122–125

```
124 Возвращает FText::Format(LOCTEXT("NoSyncEnabled_ToolTip", "Synchronize Disabled on {0}"), GetDisplayName())
```

<a id="sym-165337"></a>

## SConsoleVariableSessionRow::GetTransactToolTip

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/MultiUser/ConcertConsoleVariableSessionCustomization.cpp, строка 128 · function

```
FText SConsoleVariableSessionRow::GetTransactToolTip()
```

AST · строки 128–139

```
130 Объявляет — TSharedPtr<FConcertCVarDetails> SettingPin = ClientSetting.Pin();
131 Если (SettingPin.IsValid())
133   Если (SettingPin->bCVarSyncEnabled)
135     Возвращает LOCTEXT("Transact_ToolTip", "Sets whether this client should receive CVar changes.")
138 Возвращает GetToolTipNoSync()
```

<a id="sym-165338"></a>

## SConsoleVariableSessionRow::GetTransactState

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/MultiUser/ConcertConsoleVariableSessionCustomization.cpp, строка 141 · function

```
ECheckBoxState SConsoleVariableSessionRow::GetTransactState() const
```

AST · строки 141–152

```
143 Объявляет — TSharedPtr<FConcertCVarDetails> SettingPin = ClientSetting.Pin();
144 Если (SettingPin.IsValid())
146   Если (SettingPin->Settings.bReceiveCVarChanges)
148     Возвращает ECheckBoxState::Checked
151 Возвращает ECheckBoxState::Unchecked
```

<a id="sym-165339"></a>

## SConsoleVariableSessionRow::SetTransactState

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/MultiUser/ConcertConsoleVariableSessionCustomization.cpp, строка 154 · function

```
void SConsoleVariableSessionRow::SetTransactState(ECheckBoxState InValue)
```

AST · строки 154–162

```
156 Объявляет — TSharedPtr<FConcertCVarDetails> SettingPin = ClientSetting.Pin();
157 Если (SettingPin.IsValid())
159   Записывает в SettingPin->Settings.bReceiveCVarChanges значение ECheckBoxState::Checked == InValue?true:false
160   Вызывает NotifyChange(SettingPin)
```

<a id="sym-165340"></a>

## SConsoleVariableSessionRow::CheckBoxEnabled

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/MultiUser/ConcertConsoleVariableSessionCustomization.cpp, строка 164 · function

```
bool SConsoleVariableSessionRow::CheckBoxEnabled() const
```

AST · строки 164–172

```
166 Объявляет — TSharedPtr<FConcertCVarDetails> Setting = ClientSetting.Pin();
167 Если (Setting.IsValid())
169   Возвращает Setting->bCVarSyncEnabled
171 Возвращает false
```

<a id="sym-165341"></a>

## SConsoleVariableSessionRow::UpdateUI

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/MultiUser/ConcertConsoleVariableSessionCustomization.cpp, строка 174 · function

```
void SConsoleVariableSessionRow::UpdateUI()
```

AST · строки 174–186

```
176 Объявляет — TSharedPtr<FConcertCVarDetails> Setting = ClientSetting.Pin();
177 Если (Setting.IsValid())
179   Если (Transact.IsValid())
181     Вызывает Transact->SetEnabled(Setting->bCVarSyncEnabled)
182     Вызывает Transact->SetIsChecked(Setting->Settings.bReceiveCVarChanges)
183     Вызывает Transact->SetToolTipText(GetTransactToolTip())
```

<a id="sym-165342"></a>

## SConsoleVariableSessionRow::GetRowToolTip

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/MultiUser/ConcertConsoleVariableSessionCustomization.cpp, строка 188 · function

```
FText SConsoleVariableSessionRow::GetRowToolTip() const
```

AST · строки 188–194

```
192 Объявляет — TSharedPtr<FConcertCVarDetails> SettingPin = ClientSetting.Pin();
193 Возвращает SettingPin.IsValid() ? SettingPin->Details.ToDisplayString() : FText()
```

<a id="sym-165343"></a>

## SConsoleVariableSessionRow::GetDisplayName

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/MultiUser/ConcertConsoleVariableSessionCustomization.cpp, строка 196 · function

```
FText SConsoleVariableSessionRow::GetDisplayName() const
```

AST · строки 196–216

```
198 Объявляет — TSharedPtr<FConcertCVarDetails> SettingPin = ClientSetting.Pin();
199 Если (SettingPin.IsValid())
204   Объявляет — TSharedPtr<IConcertClientSession> ClientSessionPin = ClientSession.Pin();
205   Если (ClientSessionPin.IsValid() && SettingPin->Details.ClientEndpointId == ClientSessionPin->GetSessionClientEndpointId())
207     Возвращает FText::Format(LOCTEXT("ClientDisplayNameIsYouFmt", "{0} (You)"), FText::FromString(ClientSessionPin->GetLocalClientInfo().DisplayName))
212   Возвращает FText::FromString(SettingPin->Details.ClientInfo.DisplayName)
215 Возвращает FText()
```

<a id="sym-165344"></a>

## SConsoleVariableSessionRow::GetAvatarFont

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/MultiUser/ConcertConsoleVariableSessionCustomization.cpp, строка 218 · function

```
FSlateFontInfo SConsoleVariableSessionRow::GetAvatarFont() const
```

AST · строки 218–240

```
220 Объявляет — static const FName ButtonIconSyle = TEXT("FontAwesome.10");
222 Объявляет — FSlateFontInfo ClientIconFontInfo = FAppStyle::Get().GetFontStyle(ButtonIconSyle);
223 Записывает в ClientIconFontInfo.Size значение 8
224 Записывает в ClientIconFontInfo.OutlineSettings.OutlineSize значение 1
226 Объявляет — TSharedPtr<FConcertCVarDetails> ClientSettingPin = ClientSetting.Pin();
227 Если (ClientSettingPin.IsValid())
229   Объявляет — FConcertSessionClientInfo& Client = ClientSettingPin->Details;
230   Объявляет — FLinearColor ClientOutlineColor = Client.ClientInfo.AvatarColor * 0.6f;
231   Записывает в ClientOutlineColor.A значение Client.ClientInfo.AvatarColor.A
232   Записывает в ClientIconFontInfo.OutlineSettings.OutlineColor значение ClientOutlineColor
234 Иначе
236   Записывает в ClientIconFontInfo.OutlineSettings.OutlineColor значение FLinearColor(0.75, 0.75, 0.75)
239 Возвращает ClientIconFontInfo
```

<a id="sym-165345"></a>

## SConsoleVariableSessionRow::GetAvatarColor

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/MultiUser/ConcertConsoleVariableSessionCustomization.cpp, строка 242 · function

```
FSlateColor SConsoleVariableSessionRow::GetAvatarColor() const
```

AST · строки 242–251

```
244 Объявляет — TSharedPtr<FConcertCVarDetails> ClientSettingPin = ClientSetting.Pin();
245 Если (ClientSettingPin.IsValid())
247   Возвращает ClientSettingPin->Details.ClientInfo.AvatarColor
250 Возвращает FSlateColor(FLinearColor(0.75, 0.75, 0.75))
```

<a id="sym-165346"></a>

## SConsoleVariableSessionRow::NotifyChange

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/MultiUser/ConcertConsoleVariableSessionCustomization.cpp, строка 253 · function

```
void SConsoleVariableSessionRow::NotifyChange(TSharedPtr<FConcertCVarDetails> & SettingPin)
```

AST · строки 253–258

```
255 Вызывает check(SettingPin.IsValid())
256 Объявляет — const FConcertCVarDetails& Ref = *SettingPin.Get();
257 Вызывает SettingChangeDelegate.Broadcast(Ref)
```

<a id="sym-165347"></a>

## SConsoleVariableSessionRow::SettingChanged

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/MultiUser/ConcertConsoleVariableSessionCustomization.cpp, строка 260 · function

```
FOnConcertCVarDetailChanged & SConsoleVariableSessionRow::SettingChanged()
```

Границы Ctags · строки 260–263

```
262 Возвращает SettingChangeDelegate
```

<a id="sym-165348"></a>

## GetLocalSessionConcertClientAsSetting

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/MultiUser/ConcertConsoleVariableSessionCustomization.cpp, строка 276 · function

```
FConcertCVarDetails GetLocalSessionConcertClientAsSetting(UConcertCVarConfig const * Config,TSharedPtr<IConcertClientSession> & Session)
```

AST · строки 276–289

```
280 Объявляет — UConcertCVarSynchronization const* Sync = GetDefault<UConcertCVarSynchronization>();
281 Объявляет — const FConcertClientInfo &ClientInfo = Session->GetLocalClientInfo();
282 Объявляет — FConcertCVarDetails LocalClientSetting;
283 Записывает в LocalClientSetting.Details.ClientEndpointId значение Session->GetSessionClientEndpointId()
285 Записывает в LocalClientSetting.Details.ClientInfo значение ClientInfo
286 Записывает в LocalClientSetting.Settings значение Config->LocalSettings
287 Записывает в LocalClientSetting.bCVarSyncEnabled значение Sync->bSyncCVarTransactions
288 Возвращает MoveTemp(LocalClientSetting)
```

<a id="sym-165349"></a>

## FConcertConsoleVariableSessionCustomization::PopulateClientList

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/MultiUser/ConcertConsoleVariableSessionCustomization.cpp, строка 291 · function

```
void FConcertConsoleVariableSessionCustomization::PopulateClientList()
```

AST · строки 291–335

```
293 Вызывает Clients.Reset()
295 Если (!IConcertSyncClientModule::IsAvailable())
297   Завершает вызов без значения
300 Объявляет — TSharedPtr<IConcertSyncClient> ConcertSyncClient = IConcertSyncClientModule::Get().GetClient(TEXT("MultiUser"));
301 Объявляет — IConcertClientRef ConcertClient = ConcertSyncClient->GetConcertClient();
302 Объявляет — TSharedPtr<IConcertClientSession> Session = ConcertClient->GetCurrentSession();
304 Если (Session)
306   Объявляет — UConcertCVarConfig const* Settings = GetDefault<UConcertCVarConfig>();
308   Вызывает Clients.Reserve(Settings->RemoteDetails.Num()+1)
310   Объявляет — FConcertCVarDetails Local = GetLocalSessionConcertClientAsSetting(Settings,Session);
312   Вызывает Clients.Emplace(MakeShared<FConcertCVarDetails>(MoveTemp(Local)))
314   Цикл — for (int32 DuplicateIndex = 0; DuplicateIndex < 5; ++DuplicateIndex)
316     Объявляет — auto DupeCliant = MakeShared<FConcertCVarDetails>(Local);
317     Записывает в DupeCliant->Details.ClientInfo.AvatarColor значение FLinearColor::MakeRandomSeededColor(DuplicateIndex)
318     Записывает в DupeCliant->Details.ClientEndpointId значение FGuid::NewGuid()
319     Записывает в DupeCliant->Details.ClientInfo.DisplayName значение DupeCliant->Details.ClientEndpointId.ToString()
321     Вызывает Clients.Emplace(DupeCliant)
324   Перебор — for (FConcertCVarDetails const& Client : Settings->RemoteDetails)
326     Вызывает Clients.Emplace(MakeShared<FConcertCVarDetails>(Client))
330 Если (ClientsListViewWeak.IsValid())
332   Объявляет — TSharedPtr<SListViewCVarDetail> ClientsListView = ClientsListViewWeak.Pin();
333   Вызывает ClientsListView->RequestListRefresh()
```

<a id="sym-165350"></a>

## FConcertConsoleVariableSessionCustomization::UpdateClientSettings

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/MultiUser/ConcertConsoleVariableSessionCustomization.cpp, строка 337 · function

```
void FConcertConsoleVariableSessionCustomization::UpdateClientSettings(EConcertClientStatus Status,const FConcertCVarDetails & InSetting)
```

AST · строки 337–377

```
340 Объявляет — int32 Index = Clients.IndexOfByPredicate([&InSetting](const TSharedPtr<FConcertCVarDetails>& Setting) { return Setting->Details.ClientEndpointId == InSetting.Details.ClientEndpointId; });
344 Выбор ветви — switch(Status)
346   Ветка EConcertClientStatus::Connected
347     Вызывает Clients.Emplace(MakeShared<FConcertCVarDetails>(InSetting))
348     Выходит из ближайшего цикла или switch — break;
349   Ветка EConcertClientStatus::Updated
350     Вызывает check(Index != INDEX_NONE)
351     Записывает в Clients[Index]->Settings значение InSetting.Settings
352     Записывает в Clients[Index]->bCVarSyncEnabled значение InSetting.bCVarSyncEnabled
353     Выходит из ближайшего цикла или switch — break;
354   Ветка EConcertClientStatus::Disconnected
355     Вызывает check(Index != INDEX_NONE)
356     Вызывает Clients.RemoveAt(Index)
357     Выходит из ближайшего цикла или switch — break;
358 Операция — ;
360 Если (ClientsListViewWeak.IsValid())
362   Объявляет — TSharedPtr<SListViewCVarDetail> ClientsListView = ClientsListViewWeak.Pin();
363   Если (Status == EConcertClientStatus::Disconnected || Status == EConcertClientStatus::Connected )
366     Вызывает ClientsListView->RequestListRefresh()
368   Иначе
370     Объявляет — TSharedPtr<SConsoleVariableSessionRow> Row = StaticCastSharedPtr<SConsoleVariableSessionRow>(ClientsListView->WidgetFromItem(Clients[Index]));
371     Если (Row.IsValid())
373       Вызывает Row->UpdateUI()
```

<a id="sym-165351"></a>

## FConcertConsoleVariableSessionCustomization::UpdateClientSettings::__anond95b66080202

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/MultiUser/ConcertConsoleVariableSessionCustomization.cpp, строка 340 · function

```
FConcertConsoleVariableSessionCustomization::UpdateClientSettings::__anond95b66080202(const TSharedPtr<FConcertCVarDetails>& Setting)
```

Лямбда AST · строки 340–342

```
340 Захват лямбды — [&InSetting]
341 Возвращает Setting->Details.ClientEndpointId == InSetting.Details.ClientEndpointId
```

<a id="sym-165352"></a>

## FConcertConsoleVariableSessionCustomization::SettingChange

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/MultiUser/ConcertConsoleVariableSessionCustomization.cpp, строка 379 · function

```
void FConcertConsoleVariableSessionCustomization::SettingChange(const FConcertCVarDetails & Setting)
```

Передаёт управление DetailDelegate.Broadcast с аргументами Setting. Сам вызов записан как отдельная инструкция.

AST · строки 379–382

```
381 Вызывает DetailDelegate.Broadcast(Setting)
```

<a id="sym-165353"></a>

## FConcertConsoleVariableSessionCustomization::CustomizeDetails

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/MultiUser/ConcertConsoleVariableSessionCustomization.cpp, строка 384 · function

```
void FConcertConsoleVariableSessionCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailLayout)
```

AST · строки 384–435

```
386 Объявляет — IDetailCategoryBuilder& Settings = DetailLayout.EditCategory(TEXT("MultiUserClientTransaction"));
387 Вызывает Settings.SetDisplayName(LOCTEXT("MultiUserClientTransaction", "Multi-User Client Transaction"))
389 Объявляет — TSharedPtr<IPropertyHandle> SettingsProperty = DetailLayout.GetProperty( GET_MEMBER_NAME_CHECKED(UConcertCVarConfig, LocalSettings));
391 Вызывает SettingsProperty->MarkHiddenByCustomization()
394 Объявляет — TSharedPtr<IPropertyHandle> RemoteSettingsProperty = DetailLayout.GetProperty( GET_MEMBER_NAME_CHECKED(UConcertCVarConfig, RemoteDetails));
396 Вызывает RemoteSettingsProperty->MarkHiddenByCustomization()
398 Вызывает PopulateClientList()
400 Объявляет — FDetailWidgetRow& Row = Settings.AddCustomRow(LOCTEXT("MultiUserSettings", "Multi-User Client Settings"));
401 Объявляет — auto HandleGenerateRow = [this](TSharedPtr<FConcertCVarDetails> InClientInfo, const TSharedRef<STableViewBase>& OwnerTable) -> TSharedRef<ITableRow> { if (!IConcertSyncClientModule::IsAvailable()) { return SNew(STableRow<TSharedPtr<FConcertCVarDetails>>, OwnerTable); } TSharedPtr<IConcertSyncClient> ConcertSyncClient = IConcertSyncClientModule::Get().GetClient(TEXT("MultiUser")); IConcertClientRef ConcertClient = ConcertSyncClient->GetConcertClient(); TSharedPtr<IConcertClientSession> ConcertClientSession = ConcertClient->GetCurrentSession(); TSharedRef<SConsoleVariableSessionRow> Row = SNew(SConsoleVariableSessionRow, ConcertSyncClient, ConcertClientSession, InClientInfo, OwnerTable); Row->SettingChanged().AddSP(this,&FConcertConsoleVariableSessionCustomization::SettingChange); return Row; };
419 Операция — Row.WholeRowContent() [ SAssignNew(ClientsListViewWeak,SListView<TSharedPtr<FConcertCVarDetails>>) .SelectionMode(ESelectionMode::None) .ListItemsSource(&Clients) .OnGenerateRow_Lambda(HandleGenerateRow) .HeaderRow ( SNew(SHeaderRow) +SHeaderRow::Column(ConsoleVariableSessionUI::DisplayNameColumnName) .DefaultLabel(LOCTEXT("UserDisplayName", "Display Name")) +SHeaderRow::Column(ConsoleVariableSessionUI::TransactColumnName) .DefaultLabel(LOCTEXT("Transact", "Transact Console Variables")) ) ]
```

<a id="sym-165354"></a>

## FConcertConsoleVariableSessionCustomization::CustomizeDetails::__anond95b66080302

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/MultiUser/ConcertConsoleVariableSessionCustomization.cpp, строка 403 · function

```
TSharedRef<ITableRow> FConcertConsoleVariableSessionCustomization::CustomizeDetails::__anond95b66080302(TSharedPtr<FConcertCVarDetails> InClientInfo, const TSharedRef<STableViewBase>& OwnerTable)
```

Лямбда AST · строки 403–418

```
401 Захват лямбды — [this]
404 Если (!IConcertSyncClientModule::IsAvailable())
406   Возвращает SNew(STableRow<TSharedPtr<FConcertCVarDetails>>, OwnerTable)
409 Объявляет — TSharedPtr<IConcertSyncClient> ConcertSyncClient = IConcertSyncClientModule::Get().GetClient(TEXT("MultiUser"));
410 Объявляет — IConcertClientRef ConcertClient = ConcertSyncClient->GetConcertClient();
411 Объявляет — TSharedPtr<IConcertClientSession> ConcertClientSession = ConcertClient->GetCurrentSession();
412 Объявляет — TSharedRef<SConsoleVariableSessionRow> Row = SNew(SConsoleVariableSessionRow, ConcertSyncClient, ConcertClientSession, InClientInfo, OwnerTable);
416 Вызывает Row->SettingChanged().AddSP(this,&FConcertConsoleVariableSessionCustomization::SettingChange)
417 Возвращает Row
```

<a id="sym-165355"></a>

## DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/MultiUser/ConcertConsoleVariableSessionCustomization.h, строка 16 · prototype

```
DECLARE_MULTICAST_DELEGATE_OneParam(FOnConcertCVarDetailChanged,const FConcertCVarDetails &)
```

Явное объявление · строки 16–16

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnConcertCVarDetailChanged,const FConcertCVarDetails &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-165356"></a>

## FConcertConsoleVariableSessionCustomization::CustomizeDetails

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/MultiUser/ConcertConsoleVariableSessionCustomization.h, строка 23 · prototype

```
void FConcertConsoleVariableSessionCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailLayout)
```

[Разбор связанной реализации](symbols-0166.md#sym-165353)

<a id="sym-165357"></a>

## FConcertConsoleVariableSessionCustomization::UpdateClientSettings

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/MultiUser/ConcertConsoleVariableSessionCustomization.h, строка 25 · prototype

```
void FConcertConsoleVariableSessionCustomization::UpdateClientSettings(EConcertClientStatus Status,const FConcertCVarDetails & RecordSetting)
```

[Разбор связанной реализации](symbols-0166.md#sym-165350)

<a id="sym-165358"></a>

## FConcertConsoleVariableSessionCustomization::PopulateClientList

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/MultiUser/ConcertConsoleVariableSessionCustomization.h, строка 26 · prototype

```
void FConcertConsoleVariableSessionCustomization::PopulateClientList()
```

[Разбор связанной реализации](symbols-0166.md#sym-165349)

<a id="sym-165359"></a>

## FConcertConsoleVariableSessionCustomization::OnSettingChanged

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/MultiUser/ConcertConsoleVariableSessionCustomization.h, строка 28 · function

```
FOnConcertCVarDetailChanged & FConcertConsoleVariableSessionCustomization::OnSettingChanged()
```

Границы Ctags · строки 28–31

```
30 Возвращает DetailDelegate
```

<a id="sym-165360"></a>

## FConcertConsoleVariableSessionCustomization::SettingChange

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/MultiUser/ConcertConsoleVariableSessionCustomization.h, строка 34 · prototype

```
void FConcertConsoleVariableSessionCustomization::SettingChange(const FConcertCVarDetails & Setting)
```

[Разбор связанной реализации](symbols-0166.md#sym-165352)

<a id="sym-165361"></a>

## DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/MultiUser/ConcertConsoleVariableSyncCustomization.h, строка 27 · prototype

```
DECLARE_MULTICAST_DELEGATE_OneParam(FOnCVarSyncPropertyValueChanged,bool)
```

Явное объявление · строки 27–27

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnCVarSyncPropertyValueChanged,bool). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-165362"></a>

## FConcertConsoleVariableSyncCustomization::OpenMultiUserExcludeProperty

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/MultiUser/ConcertConsoleVariableSyncCustomization.h, строка 33 · function

```
void FConcertConsoleVariableSyncCustomization::OpenMultiUserExcludeProperty()
```

AST · строки 33–36

```
35 Вызывает FModuleManager::GetModulePtr<ISettingsModule>("Settings")->ShowViewer("Project", "Plugins", "Concert Sync")
```

<a id="sym-165363"></a>

## FConcertConsoleVariableSyncCustomization::OnSyncPropertyValueChanged

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/MultiUser/ConcertConsoleVariableSyncCustomization.h, строка 38 · function

```
FOnCVarSyncPropertyValueChanged & FConcertConsoleVariableSyncCustomization::OnSyncPropertyValueChanged()
```

Границы Ctags · строки 38–42

```
40 Объявляет — static FOnCVarSyncPropertyValueChanged SyncPropertyChanged;
41 Возвращает SyncPropertyChanged
```

<a id="sym-165364"></a>

## FConcertConsoleVariableSyncCustomization::SyncPropertyChanged

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/MultiUser/ConcertConsoleVariableSyncCustomization.h, строка 44 · function

```
void FConcertConsoleVariableSyncCustomization::SyncPropertyChanged()
```

AST · строки 44–48

```
46 Объявляет — UConcertCVarSynchronization const* Sync = GetDefault<UConcertCVarSynchronization>();
47 Вызывает OnSyncPropertyValueChanged().Broadcast(Sync->bSyncCVarTransactions)
```

<a id="sym-165365"></a>

## FConcertConsoleVariableSyncCustomization::CustomizeDetails

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/MultiUser/ConcertConsoleVariableSyncCustomization.h, строка 50 · function

```
void FConcertConsoleVariableSyncCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailLayout)
```

AST · строки 50–89

```
52 Объявляет — IDetailCategoryBuilder& TakeSync = DetailLayout.EditCategory("MultiUserSynchronization");
53 Вызывает TakeSync.SetDisplayName(LOCTEXT("MultiUserSynchronization", "Multi-User Synchronization"))
55 Объявляет — TSharedPtr<IPropertyHandle> SyncTakeRecordingProperty = DetailLayout.GetProperty( GET_MEMBER_NAME_CHECKED(UConcertCVarSynchronization, bSyncCVarTransactions));
57 Вызывает SyncTakeRecordingProperty->MarkHiddenByCustomization()
58 Вызывает SyncTakeRecordingProperty->SetOnPropertyValueChanged(FSimpleDelegate::CreateRaw(this, &ThisType::SyncPropertyChanged))
60 Объявляет — TSharedPtr<SWidget> NameWidget;
61 Объявляет — TSharedPtr<SWidget> ValueWidget;
63 Объявляет — IDetailPropertyRow& SyncDisplayProperty = TakeSync.AddProperty(SyncTakeRecordingProperty);
64 Вызывает SyncDisplayProperty.GetDefaultWidgets(NameWidget,ValueWidget)
65 Объявляет — FDetailWidgetRow& Row = SyncDisplayProperty.CustomWidget(true);
67 Операция — Row.NameContent() [ NameWidget.ToSharedRef() ]
72 Операция — Row.ValueContent() .MinDesiredWidth(250) .MaxDesiredWidth(0) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .FillWidth(1.0) .HAlign(HAlign_Left) [ SNew(SBox) .WidthOverride(250.f) [ ValueWidget.ToSharedRef() ] ] ]
```

<a id="sym-165366"></a>

## UE::ConsoleVariables::MultiUser::Private::FManagerImpl::FManagerImpl

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/MultiUser/ConsoleVariableSync.cpp, строка 30 · function

```
UE::ConsoleVariables::MultiUser::Private::FManagerImpl::FManagerImpl()
```

AST · строки 30–52

```
32 Если (IConcertSyncClientModule::IsAvailable())
34   Если (TSharedPtr<IConcertSyncClient> ConcertSyncClient = IConcertSyncClientModule::Get().GetClient(TEXT("MultiUser")))
36     Объявляет — IConcertClientRef ConcertClient = ConcertSyncClient->GetConcertClient();
37     Вызывает ConcertClient->OnSessionStartup().AddRaw(this, &FManagerImpl::Register)
38     Вызывает ConcertClient->OnSessionShutdown().AddRaw(this, &FManagerImpl::Unregister)
40     Если (TSharedPtr<IConcertClientSession> ConcertClientSession = ConcertClient->GetCurrentSession())
42       Вызывает Register(ConcertClientSession.ToSharedRef())
45     Вызывает ConcertClient->OnSessionConnectionChanged().AddRaw(this, &FManagerImpl::OnSessionConnectionChanged)
47     Вызывает RegisterExtensions()
49     Записывает в bIsInitialized значение true
```

<a id="sym-165367"></a>

## UE::ConsoleVariables::MultiUser::Private::FManagerImpl::~FManagerImpl

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/MultiUser/ConsoleVariableSync.cpp, строка 54 · function

```
UE::ConsoleVariables::MultiUser::Private::FManagerImpl::~FManagerImpl()
```

AST · строки 54–68

```
56 Если (IConcertSyncClientModule::IsAvailable())
58   Вызывает Unregister()
59   Если (const TSharedPtr<IConcertSyncClient> ConcertSyncClient = IConcertSyncClientModule::Get().GetClient(TEXT("MultiUser")))
61     Объявляет — IConcertClientRef ConcertClient = ConcertSyncClient->GetConcertClient();
62     Вызывает ConcertClient->OnSessionStartup().RemoveAll(this)
63     Вызывает ConcertClient->OnSessionShutdown().RemoveAll(this)
67 Вызывает UnregisterExtensions()
```

<a id="sym-165368"></a>

## UE::ConsoleVariables::MultiUser::Private::FManagerImpl::RegisterExtensions

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/MultiUser/ConsoleVariableSync.cpp, строка 70 · function

```
void UE::ConsoleVariables::MultiUser::Private::FManagerImpl::RegisterExtensions()
```

AST · строки 70–91

```
72 Если (GIsEditor)
74   Объявляет — FPropertyEditorModule& PropertyEditorModule = FModuleManager::Get().LoadModuleChecked<FPropertyEditorModule>("PropertyEditor");
76   Записывает в SyncDelegate значение FConcertConsoleVariableSyncCustomization::OnSyncPropertyValueChanged().AddRaw( this,&FManagerImpl::OnSyncPropertyChange)
79   Вызывает PropertyEditorModule.RegisterCustomClassLayout( UConcertCVarSynchronization::StaticClass()->GetFName(), FOnGetDetailCustomizationInstance::CreateLambda(&MakeShared<FConcertConsoleVariableSyncCustomization>))
83   Вызывает PropertyEditorModule.RegisterCustomClassLayout( UConcertCVarConfig::StaticClass()->GetFName(), FOnGetDetailCustomizationInstance::CreateLambda([this]() { Customization = MakeShared<FConcertConsoleVariableSessionCustomization>(); Customization->OnSettingChanged().AddRaw(this,&FManagerImpl::SettingChange); return Customization->AsShared(); }))
```

<a id="sym-165369"></a>

## UE::ConsoleVariables::MultiUser::Private::FManagerImpl::RegisterExtensions::__anon86663dba0102

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/MultiUser/ConsoleVariableSync.cpp, строка 85 · function

```
UE::ConsoleVariables::MultiUser::Private::FManagerImpl::RegisterExtensions::__anon86663dba0102()
```

Лямбда AST · строки 85–89

```
85 Захват лямбды — [this]
86 Записывает в Customization значение MakeShared<FConcertConsoleVariableSessionCustomization>()
87 Вызывает Customization->OnSettingChanged().AddRaw(this,&FManagerImpl::SettingChange)
88 Возвращает Customization->AsShared()
```

<a id="sym-165370"></a>

## UE::ConsoleVariables::MultiUser::Private::FManagerImpl::UnregisterExtensions

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/MultiUser/ConsoleVariableSync.cpp, строка 93 · function

```
void UE::ConsoleVariables::MultiUser::Private::FManagerImpl::UnregisterExtensions()
```

AST · строки 93–105

```
95 Объявляет — FPropertyEditorModule* PropertyEditorModule = FModuleManager::Get().GetModulePtr<FPropertyEditorModule>("PropertyEditor");
96 Если (PropertyEditorModule)
98   Если (UObjectInitialized())
100     Вызывает PropertyEditorModule->UnregisterCustomClassLayout(UConcertCVarSynchronization::StaticClass()->GetFName())
101     Вызывает PropertyEditorModule->UnregisterCustomClassLayout(UConcertCVarConfig::StaticClass()->GetFName())
103   Вызывает FConcertConsoleVariableSyncCustomization::OnSyncPropertyValueChanged().Remove(SyncDelegate)
```

<a id="sym-165371"></a>

## UE::ConsoleVariables::MultiUser::Private::FManagerImpl::OnSyncPropertyChange

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/MultiUser/ConsoleVariableSync.cpp, строка 107 · function

```
void UE::ConsoleVariables::MultiUser::Private::FManagerImpl::OnSyncPropertyChange(bool Value)
```

AST · строки 107–129

```
109 Объявляет — TSharedPtr<IConcertClientSession> Session = WeakSession.Pin();
110 Если (Session.IsValid())
112   Объявляет — FConcertCVarSyncChangeEvent OutEvent;
113   Записывает в OutEvent.EndpointId значение Session->GetSessionClientEndpointId()
114   Записывает в OutEvent.bSyncCVarChanges значение Value
115   Вызывает Session->SendCustomEvent(OutEvent, Session->GetSessionClientEndpointIds(), EConcertMessageFlags::ReliableOrdered)
117   Если (Customization.IsValid())
119     Объявляет — UConcertCVarConfig const* Config = GetDefault<UConcertCVarConfig>();
120     Объявляет — FConcertCVarDetails Item;
121     Записывает в Item.Details.ClientEndpointId значение Session->GetSessionClientEndpointId()
122     Записывает в Item.Settings значение Config->LocalSettings
123     Записывает в Item.bCVarSyncEnabled значение Value
124     Вызывает Customization->UpdateClientSettings(EConcertClientStatus::Updated, Item)
127 Объявляет — UConcertCVarSynchronization* Sync = GetMutableDefault<UConcertCVarSynchronization>();
128 Вызывает Sync->SaveConfig()
```

<a id="sym-165372"></a>

## UE::ConsoleVariables::MultiUser::Private::FManagerImpl::ConnectToSession

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/MultiUser/ConsoleVariableSync.cpp, строка 131 · function

```
void UE::ConsoleVariables::MultiUser::Private::FManagerImpl::ConnectToSession(IConcertClientSession & InSession)
```

AST · строки 131–139

```
133 Вызывает UE_LOGF(LogConsoleVariablesEditor, VeryVerbose, "Multi-user Console Variable Editor listening to session: %ls", *InSession.GetSessionInfo().SessionName)
135 Записывает в ClientChangeDelegate значение InSession.OnSessionClientChanged().AddRaw(this, &FManagerImpl::OnSessionClientChanged)
137 Вызывает SendInitialState(InSession)
138 Вызывает UpdateSessionClientList()
```

<a id="sym-165373"></a>

## UE::ConsoleVariables::MultiUser::Private::FManagerImpl::SendInitialState

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/MultiUser/ConsoleVariableSync.cpp, строка 141 · function

```
void UE::ConsoleVariables::MultiUser::Private::FManagerImpl::SendInitialState(IConcertClientSession & InSession)
```

AST · строки 141–156

```
144 Объявляет — UConcertCVarConfig const* CurrentSettings = GetDefault<UConcertCVarConfig>();
145 Объявляет — FConcertCVarChangeEvent OutEvent;
146 Записывает в OutEvent.EndpointId значение InSession.GetSessionClientEndpointId()
147 Записывает в OutEvent.Settings значение CurrentSettings->LocalSettings
148 Вызывает InSession.SendCustomEvent(OutEvent, InSession.GetSessionClientEndpointIds(), EConcertMessageFlags::ReliableOrdered)
151 Объявляет — UConcertCVarSynchronization const* SyncState = GetDefault<UConcertCVarSynchronization>();
152 Объявляет — FConcertCVarSyncChangeEvent SyncEvent;
153 Записывает в SyncEvent.EndpointId значение OutEvent.EndpointId
154 Записывает в SyncEvent.bSyncCVarChanges значение SyncState->bSyncCVarTransactions
155 Вызывает InSession.SendCustomEvent(SyncEvent, InSession.GetSessionClientEndpointIds(), EConcertMessageFlags::ReliableOrdered)
```

<a id="sym-165374"></a>

## UE::ConsoleVariables::MultiUser::Private::FManagerImpl::OnSessionClientChanged

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/MultiUser/ConsoleVariableSync.cpp, строка 158 · function

```
void UE::ConsoleVariables::MultiUser::Private::FManagerImpl::OnSessionClientChanged(IConcertClientSession & InSession,EConcertClientStatus ClientStatus,const FConcertSessionClientInfo & InClientInfo)
```

AST · строки 158–197

```
160 Вызывает check(WeakSession.IsValid())
162 Объявляет — UConcertCVarConfig* Settings = GetMutableDefault<UConcertCVarConfig>();
163 Объявляет — TArray<FConcertCVarDetails>& Clients = Settings->RemoteDetails;
165 Объявляет — int32 Index = Clients.IndexOfByPredicate([&InClientInfo](const FConcertCVarDetails& Setting) { return Setting.Details.ClientEndpointId == InClientInfo.ClientEndpointId; });
169 Выбор ветви — switch(ClientStatus)
171   Ветка EConcertClientStatus::Connected
173     Вызывает check(Index == INDEX_NONE)
174     Объявляет — FConcertCVarDetails ConcertCVar;
175     Записывает в ConcertCVar.Details значение InClientInfo
176     Вызывает Clients.Emplace(MoveTemp(ConcertCVar))
178     Вызывает SendInitialState(InSession)
180     Выходит из ближайшего цикла или switch — break;
181   Ветка EConcertClientStatus::Disconnected
182     Выходит из ближайшего цикла или switch — break;
183   Ветка EConcertClientStatus::Updated
184     Выходит из ближайшего цикла или switch — break;
185 Операция — ;
187 Если (Customization.IsValid())
189   Вызывает Customization->UpdateClientSettings(ClientStatus, Index == INDEX_NONE ? Clients.Last() : Clients[Index] )
192 Если (ClientStatus == EConcertClientStatus::Disconnected && Index != INDEX_NONE)
194   Вызывает Clients.RemoveAt(Index)
196 Вызывает Settings->SaveConfig()
```

<a id="sym-165375"></a>

## UE::ConsoleVariables::MultiUser::Private::FManagerImpl::OnSessionClientChanged::__anon86663dba0202

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/MultiUser/ConsoleVariableSync.cpp, строка 165 · function

```
UE::ConsoleVariables::MultiUser::Private::FManagerImpl::OnSessionClientChanged::__anon86663dba0202(const FConcertCVarDetails& Setting)
```

Лямбда AST · строки 165–167

```
165 Захват лямбды — [&InClientInfo]
166 Возвращает Setting.Details.ClientEndpointId == InClientInfo.ClientEndpointId
```

<a id="sym-165376"></a>

## UE::ConsoleVariables::MultiUser::Private::FManagerImpl::AddRemoteClient

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/MultiUser/ConsoleVariableSync.cpp, строка 200 · function

```
void UE::ConsoleVariables::MultiUser::Private::FManagerImpl::AddRemoteClient(const FConcertSessionClientInfo & ClientInfo)
```

AST · строки 200–207

```
202 Объявляет — UConcertCVarConfig* Config = GetMutableDefault<UConcertCVarConfig>();
203 Объявляет — FConcertCVarDetails Setting;
204 Записывает в Setting.Details значение ClientInfo
206 Вызывает Config->RemoteDetails.Emplace(MoveTemp(Setting))
```

<a id="sym-165377"></a>

## UE::ConsoleVariables::MultiUser::Private::FManagerImpl::UpdateSessionClientList

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/MultiUser/ConsoleVariableSync.cpp, строка 209 · function

```
void UE::ConsoleVariables::MultiUser::Private::FManagerImpl::UpdateSessionClientList()
```

AST · строки 209–231

```
211 Объявляет — TSharedPtr<IConcertClientSession> Session = WeakSession.Pin();
213 Вызывает check(Session.IsValid())
215 Объявляет — TArray<FConcertSessionClientInfo> ConnectedClients = Session->GetSessionClients();
217 Объявляет — UConcertCVarConfig* Config = GetMutableDefault<UConcertCVarConfig>();
218 Вызывает Config->RemoteDetails.Reset()
219 Вызывает Config->RemoteDetails.Reserve(ConnectedClients.Num())
221 Перебор — for (FConcertSessionClientInfo& Client : ConnectedClients)
223   Вызывает AddRemoteClient(Client)
226 Если (Customization)
228   Вызывает Customization->PopulateClientList()
230 Вызывает Config->SaveConfig()
```

<a id="sym-165378"></a>

## UE::ConsoleVariables::MultiUser::Private::FManagerImpl::DisconnectFromSession

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/MultiUser/ConsoleVariableSync.cpp, строка 233 · function

```
void UE::ConsoleVariables::MultiUser::Private::FManagerImpl::DisconnectFromSession()
```

AST · строки 233–241

```
235 Вызывает check(WeakSession.IsValid())
237 Объявляет — TSharedPtr<IConcertClientSession> Session = WeakSession.Pin();
238 Вызывает UE_LOGF(LogConsoleVariablesEditor, VeryVerbose, "Multi-user Console Variable Editor disconnecting from Session: %ls", *Session->GetSessionInfo().SessionName)
239 Вызывает Session->OnSessionClientChanged().Remove(ClientChangeDelegate)
```

<a id="sym-165379"></a>

## UE::ConsoleVariables::MultiUser::Private::FManagerImpl::OnSessionConnectionChanged

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/MultiUser/ConsoleVariableSync.cpp, строка 243 · function

```
void UE::ConsoleVariables::MultiUser::Private::FManagerImpl::OnSessionConnectionChanged(IConcertClientSession & InSession,EConcertConnectionStatus ConnectionStatus)
```

AST · строки 243–256

```
245 Если (ConnectionStatus == EConcertConnectionStatus::Connected)
247   Вызывает DisconnectFromSession()
248   Вызывает ConnectToSession(InSession)
250 Иначе
250   Если (ConnectionStatus == EConcertConnectionStatus::Disconnecting)
252     Вызывает DisconnectFromSession()
255 Вызывает ConnectionChanged.Broadcast(ConnectionStatus)
```

<a id="sym-165380"></a>

## UE::ConsoleVariables::MultiUser::Private::FManagerImpl::HandleCVarChange

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/MultiUser/ConsoleVariableSync.cpp, строка 258 · function

```
void UE::ConsoleVariables::MultiUser::Private::FManagerImpl::HandleCVarChange(const FConcertSessionContext & Context,const FConcertCVarChangeEvent & InEvent)
```

AST · строки 258–292

```
260 Объявляет — TSharedPtr<IConcertClientSession> Session = WeakSession.Pin();
261 Если (Session.IsValid())
263   Объявляет — UConcertCVarConfig* Config = GetMutableDefault<UConcertCVarConfig>();
264   Если (InEvent.EndpointId == Session->GetSessionClientEndpointId())
266     Записывает в Config->LocalSettings значение InEvent.Settings
267     Если (Customization.IsValid())
269       Объявляет — FConcertCVarDetails Item;
270       Записывает в Item.Details.ClientEndpointId значение InEvent.EndpointId
271       Записывает в Item.Settings значение InEvent.Settings
272       Записывает в Item.bCVarSyncEnabled значение GetDefault<UConcertCVarSynchronization>()->bSyncCVarTransactions
273       Вызывает Customization->UpdateClientSettings(EConcertClientStatus::Updated, Item)
277   Иначе
279     Перебор — for (FConcertCVarDetails& Item : Config->RemoteDetails)
281       Если (Item.Details.ClientEndpointId == InEvent.EndpointId)
283         Записывает в Item.Settings значение InEvent.Settings
284         Если (Customization.IsValid())
286           Вызывает Customization->UpdateClientSettings(EConcertClientStatus::Updated, Item)
```

<a id="sym-165381"></a>

## UE::ConsoleVariables::MultiUser::Private::FManagerImpl::HandleCVarSync

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/MultiUser/ConsoleVariableSync.cpp, строка 294 · function

```
void UE::ConsoleVariables::MultiUser::Private::FManagerImpl::HandleCVarSync(const FConcertSessionContext & Context,const FConcertCVarSyncChangeEvent & InEvent)
```

AST · строки 294–313

```
296 Объявляет — TSharedPtr<IConcertClientSession> Session = WeakSession.Pin();
297 Если (Session.IsValid())
299   Объявляет — UConcertCVarConfig* Config = GetMutableDefault<UConcertCVarConfig>();
300   Перебор — for(FConcertCVarDetails& Item : Config->RemoteDetails)
302     Если (Item.Details.ClientEndpointId == InEvent.EndpointId && Item.bCVarSyncEnabled != InEvent.bSyncCVarChanges)
305       Записывает в Item.bCVarSyncEnabled значение InEvent.bSyncCVarChanges
306       Если (Customization.IsValid())
308         Вызывает Customization->UpdateClientSettings(EConcertClientStatus::Updated, Item)
```

<a id="sym-165382"></a>

## UE::ConsoleVariables::MultiUser::Private::FManagerImpl::ConvertChangeType

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/MultiUser/ConsoleVariableSync.cpp, строка 315 · function

```
EConsoleVariableChangeType UE::ConsoleVariables::MultiUser::Private::FManagerImpl::ConvertChangeType(ERemoteCVarChangeType InType)
```

AST · строки 315–324

```
317 Выбор ветви — switch (InType)
319   Ветка ERemoteCVarChangeType::Add
319     Возвращает EConsoleVariableChangeType::Add
320   Ветка ERemoteCVarChangeType::Remove
320     Возвращает EConsoleVariableChangeType::Remove
321   Ветка default
322     Возвращает EConsoleVariableChangeType::Modify
```

<a id="sym-165383"></a>

## UE::ConsoleVariables::MultiUser::Private::FManagerImpl::ConvertChangeType

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/MultiUser/ConsoleVariableSync.cpp, строка 326 · function

```
ERemoteCVarChangeType UE::ConsoleVariables::MultiUser::Private::FManagerImpl::ConvertChangeType(EConsoleVariableChangeType InType)
```

AST · строки 326–335

```
328 Выбор ветви — switch (InType)
330   Ветка EConsoleVariableChangeType::Add
330     Возвращает ERemoteCVarChangeType::Add
331   Ветка EConsoleVariableChangeType::Remove
331     Возвращает ERemoteCVarChangeType::Remove
332   Ветка default
333     Возвращает ERemoteCVarChangeType::Update
```

<a id="sym-165384"></a>

## UE::ConsoleVariables::MultiUser::Private::FManagerImpl::HandleCVarSet

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/MultiUser/ConsoleVariableSync.cpp, строка 337 · function

```
void UE::ConsoleVariables::MultiUser::Private::FManagerImpl::HandleCVarSet(const FConcertSessionContext & Context,const FConcertSetConsoleVariableEvent & InEvent)
```

AST · строки 337–353

```
340 Если (TSharedPtr<IConcertClientSession> Session = WeakSession.Pin())
342   Если (Context.SourceEndpointId == Session->GetSessionClientEndpointId())
344     Завершает вызов без значения
348 Если (CanReceiveConsoleVariable())
350   Объявляет — EConsoleVariableFlags Flags = static_cast<EConsoleVariableFlags>(InEvent.Flags);
351   Вызывает RemoteCVarChanged.Broadcast(ConvertChangeType(InEvent.ChangeType), InEvent.Variable, InEvent.Value, Flags)
```

<a id="sym-165385"></a>

## UE::ConsoleVariables::MultiUser::Private::FManagerImpl::Register

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/MultiUser/ConsoleVariableSync.cpp, строка 358 · function

```
void UE::ConsoleVariables::MultiUser::Private::FManagerImpl::Register(TSharedRef<IConcertClientSession> InSession)
```

AST · строки 358–365

```
360 Записывает в WeakSession значение InSession
362 Вызывает InSession->RegisterCustomEventHandler<FConcertCVarChangeEvent>(this, &FManagerImpl::HandleCVarChange)
363 Вызывает InSession->RegisterCustomEventHandler<FConcertCVarSyncChangeEvent>(this, &FManagerImpl::HandleCVarSync)
364 Вызывает InSession->RegisterCustomEventHandler<FConcertSetConsoleVariableEvent>(this, &FManagerImpl::HandleCVarSet)
```

<a id="sym-165386"></a>

## UE::ConsoleVariables::MultiUser::Private::FManagerImpl::Unregister

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/MultiUser/ConsoleVariableSync.cpp, строка 370 · function

```
void UE::ConsoleVariables::MultiUser::Private::FManagerImpl::Unregister()
```

AST · строки 370–380

```
372 Если (TSharedPtr<IConcertClientSession> Session = WeakSession.Pin())
374   Вызывает Session->UnregisterCustomEventHandler<FConcertSetConsoleVariableEvent>(this)
375   Вызывает Session->UnregisterCustomEventHandler<FConcertCVarSyncChangeEvent>(this)
376   Вызывает Session->UnregisterCustomEventHandler<FConcertCVarChangeEvent>(this)
379 Вызывает WeakSession.Reset()
```

<a id="sym-165387"></a>

## UE::ConsoleVariables::MultiUser::Private::FManagerImpl::Unregister

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/MultiUser/ConsoleVariableSync.cpp, строка 385 · function

```
void UE::ConsoleVariables::MultiUser::Private::FManagerImpl::Unregister(TSharedRef<IConcertClientSession> InSession)
```

Передаёт управление Unregister без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 385–388

```
387 Вызывает Unregister()
```

<a id="sym-165388"></a>

## UE::ConsoleVariables::MultiUser::Private::FManagerImpl::CanReceiveConsoleVariable

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/MultiUser/ConsoleVariableSync.cpp, строка 393 · function

```
bool UE::ConsoleVariables::MultiUser::Private::FManagerImpl::CanReceiveConsoleVariable() const
```

AST · строки 393–398

```
395 Объявляет — UConcertCVarSynchronization const* Sync = GetDefault<UConcertCVarSynchronization>();
396 Объявляет — UConcertCVarConfig const* Config = GetDefault<UConcertCVarConfig>();
397 Возвращает Sync->bSyncCVarTransactions && Config->LocalSettings.bReceiveCVarChanges
```

<a id="sym-165389"></a>

## UE::ConsoleVariables::MultiUser::Private::FManagerImpl::SettingChange

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/MultiUser/ConsoleVariableSync.cpp, строка 400 · function

```
void UE::ConsoleVariables::MultiUser::Private::FManagerImpl::SettingChange(const FConcertCVarDetails & InChanged)
```

AST · строки 400–428

```
402 Объявляет — TSharedPtr<IConcertClientSession> Session = WeakSession.Pin();
403 Если (Session.IsValid())
405   Объявляет — UConcertCVarConfig* Config = GetMutableDefault<UConcertCVarConfig>();
406   Если (InChanged.Details.ClientEndpointId == Session->GetSessionClientEndpointId())
408     Записывает в Config->LocalSettings значение InChanged.Settings
410   Иначе
412     Перебор — for(FConcertCVarDetails& Item : Config->RemoteDetails)
414       Если (Item.Details.ClientEndpointId == InChanged.Details.ClientEndpointId)
416         Записывает в Item.Settings значение InChanged.Settings
421   Вызывает Config->SaveConfig()
423   Объявляет — FConcertCVarChangeEvent OutEvent;
424   Записывает в OutEvent.Settings значение InChanged.Settings
425   Записывает в OutEvent.EndpointId значение InChanged.Details.ClientEndpointId
426   Вызывает Session->SendCustomEvent(OutEvent, Session->GetSessionClientEndpointIds(), EConcertMessageFlags::ReliableOrdered)
```

<a id="sym-165390"></a>

## UE::ConsoleVariables::MultiUser::Private::FManagerImpl::SendConsoleVariableChange

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/MultiUser/ConsoleVariableSync.cpp, строка 434 · function

```
void UE::ConsoleVariables::MultiUser::Private::FManagerImpl::SendConsoleVariableChange(ERemoteCVarChangeType InChangeType,FString InName,FString InValue,EConsoleVariableFlags InFlags)
```

AST · строки 434–453

```
436 Объявляет — TSharedPtr<IConcertClientSession> Session = WeakSession.Pin();
437 Если (!bIsEnabled || !Session.IsValid())
439   Завершает вызов без значения
442 Объявляет — const bool bRenderThreadVersion = InFlags & ECVF_RenderThreadSafe;
443 Если (bRenderThreadVersion)
446   Завершает вызов без значения
449 Объявляет — uint32 OutFlags = static_cast<uint32>(InFlags);
450 Объявляет — FConcertSetConsoleVariableEvent OutEvent{ConvertChangeType(InChangeType), MoveTemp(InName), MoveTemp(InValue), InFlags};
451 Вызывает Session->SendCustomEvent(OutEvent, Session->GetSessionClientEndpointIds(), EConcertMessageFlags::ReliableOrdered | EConcertMessageFlags::UniqueId)
```

<a id="sym-165391"></a>

## UE::ConsoleVariables::MultiUser::Private::FManagerImpl::SendListItemCheckStateChange

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/MultiUser/ConsoleVariableSync.cpp, строка 459 · function

```
void UE::ConsoleVariables::MultiUser::Private::FManagerImpl::SendListItemCheckStateChange(FString InName,ECheckBoxState InCheckState)
```

AST · строки 459–469

```
461 Объявляет — TSharedPtr<IConcertClientSession> Session = WeakSession.Pin();
462 Если (!bIsEnabled || !Session.IsValid())
464   Завершает вызов без значения
466 Объявляет — FConcertSetListItemCheckStateEvent OutEvent{MoveTemp(InName), MoveTemp(InCheckState)};
467 Вызывает Session->SendCustomEvent(OutEvent, Session->GetSessionClientEndpointIds(), EConcertMessageFlags::ReliableOrdered | EConcertMessageFlags::UniqueId)
```

<a id="sym-165392"></a>

## UE::ConsoleVariables::MultiUser::Private::FManager::FManager

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/MultiUser/ConsoleVariableSync.cpp, строка 500 · function

```
UE::ConsoleVariables::MultiUser::Private::FManager::FManager()
```

AST · строки 500–503

```
502 Записывает в Implementation значение MakeUnique<FManagerImpl>()
```

<a id="sym-165393"></a>

## UE::ConsoleVariables::MultiUser::Private::FManager::~FManager

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/MultiUser/ConsoleVariableSync.cpp, строка 505 · prototype

```
UE::ConsoleVariables::MultiUser::Private::FManager::~FManager()
```

Явное объявление · строки 505–505

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-165394"></a>

## UE::ConsoleVariables::MultiUser::Private::FManager::OnRemoteCVarChange

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/MultiUser/ConsoleVariableSync.cpp, строка 507 · function

```
FOnRemoteCVarChange & UE::ConsoleVariables::MultiUser::Private::FManager::OnRemoteCVarChange()
```

Границы Ctags · строки 507–510

```
509 Возвращает Implementation->RemoteCVarChanged
```

<a id="sym-165395"></a>

## UE::ConsoleVariables::MultiUser::Private::FManager::OnRemoteListItemCheckStateChange

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/MultiUser/ConsoleVariableSync.cpp, строка 512 · function

```
FOnRemoteListItemCheckStateChange & UE::ConsoleVariables::MultiUser::Private::FManager::OnRemoteListItemCheckStateChange()
```

Границы Ctags · строки 512–515

```
514 Возвращает Implementation->RemoteListItemCheckStateChanged
```

<a id="sym-165396"></a>

## UE::ConsoleVariables::MultiUser::Private::FManager::OnConnectionChange

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/MultiUser/ConsoleVariableSync.cpp, строка 517 · function

```
FOnMultiUserConnectionChange & UE::ConsoleVariables::MultiUser::Private::FManager::OnConnectionChange()
```

Границы Ctags · строки 517–520

```
519 Возвращает Implementation->ConnectionChanged
```

<a id="sym-165397"></a>

## UE::ConsoleVariables::MultiUser::Private::FManager::SendConsoleVariableChange

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/MultiUser/ConsoleVariableSync.cpp, строка 522 · function

```
void UE::ConsoleVariables::MultiUser::Private::FManager::SendConsoleVariableChange(ERemoteCVarChangeType InChangeType,FString InName,FString InValue,EConsoleVariableFlags InFlags)
```

AST · строки 522–525

```
524 Вызывает Implementation->SendConsoleVariableChange(InChangeType, MoveTemp(InName), MoveTemp(InValue), InFlags)
```

<a id="sym-165398"></a>

## UE::ConsoleVariables::MultiUser::Private::FManager::SendListItemCheckStateChange

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/MultiUser/ConsoleVariableSync.cpp, строка 527 · function

```
void UE::ConsoleVariables::MultiUser::Private::FManager::SendListItemCheckStateChange(FString InName,ECheckBoxState InCheckedState)
```

AST · строки 527–530

```
529 Вызывает Implementation->SendListItemCheckStateChange(MoveTemp(InName), MoveTemp(InCheckedState))
```

<a id="sym-165399"></a>

## UE::ConsoleVariables::MultiUser::Private::FManager::SetEnableMultiUserSupport

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/MultiUser/ConsoleVariableSync.cpp, строка 532 · function

```
void UE::ConsoleVariables::MultiUser::Private::FManager::SetEnableMultiUserSupport(bool bIsEnabled)
```

Выполняет присваивание Implementation->bIsEnabled из bIsEnabled. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 532–535

```
534 Записывает в Implementation->bIsEnabled значение bIsEnabled
```

<a id="sym-165400"></a>

## UE::ConsoleVariables::MultiUser::Private::FManager::IsInitialized

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/MultiUser/ConsoleVariableSync.cpp, строка 537 · function

```
bool UE::ConsoleVariables::MultiUser::Private::FManager::IsInitialized() const
```

AST · строки 537–540

```
539 Возвращает Implementation->bIsInitialized
```

<a id="sym-165401"></a>

## UE::ConsoleVariables::MultiUser::Private::FManager::IsSyncEnabled

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/MultiUser/ConsoleVariableSync.cpp, строка 542 · function

```
bool UE::ConsoleVariables::MultiUser::Private::FManager::IsSyncEnabled() const
```

AST · строки 542–545

```
544 Возвращает Implementation->bIsEnabled
```

<a id="sym-165402"></a>

## UE::ConsoleVariables::MultiUser::Private::FManager::IsSessionValid

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/MultiUser/ConsoleVariableSync.cpp, строка 547 · function

```
bool UE::ConsoleVariables::MultiUser::Private::FManager::IsSessionValid() const
```

Возвращает результат Implementation->WeakSession.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 547–550

```
549 Возвращает Implementation->WeakSession.IsValid()
```

<a id="sym-165403"></a>

## UE::ConsoleVariables::MultiUser::Private::FManager::IsLocalUserInMultiUserSession

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/MultiUser/ConsoleVariableSync.cpp, строка 552 · function

```
bool UE::ConsoleVariables::MultiUser::Private::FManager::IsLocalUserInMultiUserSession()
```

AST · строки 552–555

```
554 Возвращает IsSyncEnabled() && IsSessionValid()
```

<a id="sym-165404"></a>

## DECLARE_MULTICAST_DELEGATE_FourParams

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/MultiUser/ConsoleVariableSync.h, строка 22 · prototype

```
DECLARE_MULTICAST_DELEGATE_FourParams(FOnRemoteCVarChange,ERemoteCVarChangeType,FString,FString,EConsoleVariableFlags)
```

Явное объявление · строки 22–22

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnRemoteCVarChange,ERemoteCVarChangeType,FString,FString,EConsoleVariableFlags). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:76  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type, Param4Type))
```

<a id="sym-165405"></a>

## DECLARE_MULTICAST_DELEGATE_TwoParams

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/MultiUser/ConsoleVariableSync.h, строка 23 · prototype

```
DECLARE_MULTICAST_DELEGATE_TwoParams(FOnRemoteListItemCheckStateChange,FString,ECheckBoxState)
```

Явное объявление · строки 23–23

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnRemoteListItemCheckStateChange,FString,ECheckBoxState). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-165406"></a>

## DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/MultiUser/ConsoleVariableSync.h, строка 24 · prototype

```
DECLARE_MULTICAST_DELEGATE_OneParam(FOnMultiUserConnectionChange,EConcertConnectionStatus)
```

Явное объявление · строки 24–24

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnMultiUserConnectionChange,EConcertConnectionStatus). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-165407"></a>

## UE::ConsoleVariables::MultiUser::Private::FManager::FManager

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/MultiUser/ConsoleVariableSync.h, строка 33 · prototype

```
UE::ConsoleVariables::MultiUser::Private::FManager::FManager()
```

[Разбор связанной реализации](symbols-0166.md#sym-165392)

<a id="sym-165408"></a>

## UE::ConsoleVariables::MultiUser::Private::FManager::~FManager

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/MultiUser/ConsoleVariableSync.h, строка 34 · prototype

```
UE::ConsoleVariables::MultiUser::Private::FManager::~FManager()
```

[Разбор связанной реализации](symbols-0166.md#sym-165393)

<a id="sym-165409"></a>

## UE::ConsoleVariables::MultiUser::Private::FManager::FManager

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/MultiUser/ConsoleVariableSync.h, строка 37 · prototype

```
UE::ConsoleVariables::MultiUser::Private::FManager::FManager(const FManager &)
```

Явное объявление · строки 37–37

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-165410"></a>

## UE::ConsoleVariables::MultiUser::Private::FManager::FManager

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/MultiUser/ConsoleVariableSync.h, строка 38 · prototype

```
UE::ConsoleVariables::MultiUser::Private::FManager::FManager(FManager &&)
```

Явное объявление · строки 38–38

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-165411"></a>

## UE::ConsoleVariables::MultiUser::Private::FManager::operator =

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/MultiUser/ConsoleVariableSync.h, строка 39 · prototype

```
FManager & UE::ConsoleVariables::MultiUser::Private::FManager::operator =(const FManager &)
```

Явное объявление · строки 39–39

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-165412"></a>

## UE::ConsoleVariables::MultiUser::Private::FManager::operator =

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/MultiUser/ConsoleVariableSync.h, строка 40 · prototype

```
FManager & UE::ConsoleVariables::MultiUser::Private::FManager::operator =(FManager &&)
```

Явное объявление · строки 40–40

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-165413"></a>

## UE::ConsoleVariables::MultiUser::Private::FManager::OnRemoteCVarChange

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/MultiUser/ConsoleVariableSync.h, строка 43 · prototype

```
FOnRemoteCVarChange & UE::ConsoleVariables::MultiUser::Private::FManager::OnRemoteCVarChange()
```

[Разбор связанной реализации](symbols-0166.md#sym-165394)

Комментарий исходника

```
Delegate that is invoked when a remote client has sent a new console variable value.
```

<a id="sym-165414"></a>

## UE::ConsoleVariables::MultiUser::Private::FManager::OnRemoteListItemCheckStateChange

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/MultiUser/ConsoleVariableSync.h, строка 46 · prototype

```
FOnRemoteListItemCheckStateChange & UE::ConsoleVariables::MultiUser::Private::FManager::OnRemoteListItemCheckStateChange()
```

[Разбор связанной реализации](symbols-0166.md#sym-165395)

Комментарий исходника

```
Delegate invoked when a remote client's console variable list item in CVE is manually checked or unchecked.
```

<a id="sym-165415"></a>

## UE::ConsoleVariables::MultiUser::Private::FManager::OnConnectionChange

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/MultiUser/ConsoleVariableSync.h, строка 49 · prototype

```
FOnMultiUserConnectionChange & UE::ConsoleVariables::MultiUser::Private::FManager::OnConnectionChange()
```

[Разбор связанной реализации](symbols-0166.md#sym-165396)

Комментарий исходника

```
Delegate that is invoked when the connection status changes for this client.
```

<a id="sym-165416"></a>

## UE::ConsoleVariables::MultiUser::Private::FManager::SendConsoleVariableChange

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/MultiUser/ConsoleVariableSync.h, строка 52 · prototype

```
void UE::ConsoleVariables::MultiUser::Private::FManager::SendConsoleVariableChange(ERemoteCVarChangeType InChangeType,FString InName,FString InValue,EConsoleVariableFlags InFlags)
```

[Разбор связанной реализации](symbols-0166.md#sym-165397)

Комментарий исходника

```
Sends the named console variable with value to all connected Multi-user clients
```

<a id="sym-165417"></a>

## UE::ConsoleVariables::MultiUser::Private::FManager::SendListItemCheckStateChange

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/MultiUser/ConsoleVariableSync.h, строка 55 · prototype

```
void UE::ConsoleVariables::MultiUser::Private::FManager::SendListItemCheckStateChange(FString InName,ECheckBoxState InCheckedState)
```

[Разбор связанной реализации](symbols-0166.md#sym-165398)

Комментарий исходника

```
Sends the named console variable with value to all connected Multi-user clients
```

<a id="sym-165418"></a>

## UE::ConsoleVariables::MultiUser::Private::FManager::SetEnableMultiUserSupport

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/MultiUser/ConsoleVariableSync.h, строка 58 · prototype

```
void UE::ConsoleVariables::MultiUser::Private::FManager::SetEnableMultiUserSupport(bool bIsEnabled)
```

[Разбор связанной реализации](symbols-0166.md#sym-165399)

Комментарий исходника

```
Enables / disables multi-user message handling.
```

<a id="sym-165419"></a>

## UE::ConsoleVariables::MultiUser::Private::FManager::IsInitialized

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/MultiUser/ConsoleVariableSync.h, строка 60 · prototype

```
bool UE::ConsoleVariables::MultiUser::Private::FManager::IsInitialized() const
```

[Разбор связанной реализации](symbols-0166.md#sym-165400)

<a id="sym-165420"></a>

## UE::ConsoleVariables::MultiUser::Private::FManager::IsSyncEnabled

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/MultiUser/ConsoleVariableSync.h, строка 62 · prototype

```
bool UE::ConsoleVariables::MultiUser::Private::FManager::IsSyncEnabled() const
```

[Разбор связанной реализации](symbols-0166.md#sym-165401)

<a id="sym-165421"></a>

## UE::ConsoleVariables::MultiUser::Private::FManager::IsSessionValid

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/MultiUser/ConsoleVariableSync.h, строка 64 · prototype

```
bool UE::ConsoleVariables::MultiUser::Private::FManager::IsSessionValid() const
```

[Разбор связанной реализации](symbols-0166.md#sym-165402)

<a id="sym-165422"></a>

## UE::ConsoleVariables::MultiUser::Private::FManager::IsLocalUserInMultiUserSession

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/MultiUser/ConsoleVariableSync.h, строка 66 · prototype

```
bool UE::ConsoleVariables::MultiUser::Private::FManager::IsLocalUserInMultiUserSession()
```

[Разбор связанной реализации](symbols-0166.md#sym-165403)

<a id="sym-165423"></a>

## FConsoleVariablesEditorList::~FConsoleVariablesEditorList

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/List/ConsoleVariablesEditorList.cpp, строка 7 · function

```
FConsoleVariablesEditorList::~FConsoleVariablesEditorList()
```

Передаёт управление ListWidget.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 7–10

```
9 Вызывает ListWidget.Reset()
```

<a id="sym-165424"></a>

## FConsoleVariablesEditorList::GetOrCreateWidget

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/List/ConsoleVariablesEditorList.cpp, строка 12 · function

```
TSharedRef<SWidget> FConsoleVariablesEditorList::GetOrCreateWidget()
```

AST · строки 12–20

```
14 Если (!ListWidget.IsValid())
16   Вызывает SAssignNew(ListWidget, SConsoleVariablesEditorList, SharedThis(this))
19 Возвращает ListWidget.ToSharedRef()
```

<a id="sym-165425"></a>

## FConsoleVariablesEditorList::SetSearchString

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/List/ConsoleVariablesEditorList.cpp, строка 22 · function

```
void FConsoleVariablesEditorList::SetSearchString(const FString & SearchString)
```

Передаёт управление ListWidget->SetSearchStringInSearchInputField с аргументами SearchString. Сам вызов записан как отдельная инструкция.

AST · строки 22–25

```
24 Вызывает ListWidget->SetSearchStringInSearchInputField(SearchString)
```

<a id="sym-165426"></a>

## FConsoleVariablesEditorList::RebuildList

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/List/ConsoleVariablesEditorList.cpp, строка 27 · function

```
void FConsoleVariablesEditorList::RebuildList(const FString & InConsoleCommandToScrollTo,bool bShouldCacheValues) const
```

AST · строки 27–33

```
29 Если (ListWidget.IsValid())
31   Вызывает ListWidget->RebuildListWithListMode(GetListMode(), InConsoleCommandToScrollTo, bShouldCacheValues)
```

<a id="sym-165427"></a>

## FConsoleVariablesEditorList::RefreshList

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/List/ConsoleVariablesEditorList.cpp, строка 35 · function

```
void FConsoleVariablesEditorList::RefreshList() const
```

AST · строки 35–41

```
37 Если (ListWidget.IsValid())
39   Вызывает ListWidget->RefreshList()
```

<a id="sym-165428"></a>

## FConsoleVariablesEditorList::UpdatePresetValuesForSave

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/List/ConsoleVariablesEditorList.cpp, строка 43 · function

```
void FConsoleVariablesEditorList::UpdatePresetValuesForSave(TObjectPtr<UConsoleVariablesAsset> InAsset) const
```

AST · строки 43–49

```
45 Если (ListWidget.IsValid())
47   Вызывает ListWidget->UpdatePresetValuesForSave(InAsset)
```

<a id="sym-165429"></a>

## FConsoleVariablesEditorList::UpdateCachedValue

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/List/ConsoleVariablesEditorList.cpp, строка 50 · function

```
void FConsoleVariablesEditorList::UpdateCachedValue(const FString & InCommand,const FString & InValue)
```

AST · строки 50–56

```
52 Если (ListWidget.IsValid())
54   Вызывает ListWidget->UpdateCachedValue(InCommand, InValue)
```

<a id="sym-165430"></a>

## FConsoleVariablesEditorList::FConsoleVariablesEditorList

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/List/ConsoleVariablesEditorList.h, строка 25 · function

```
FConsoleVariablesEditorList::FConsoleVariablesEditorList()
```

AST · строки 25–25

```
25 Пустое тело функции.
```

<a id="sym-165431"></a>

## FConsoleVariablesEditorList::~FConsoleVariablesEditorList

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/List/ConsoleVariablesEditorList.h, строка 27 · prototype

```
FConsoleVariablesEditorList::~FConsoleVariablesEditorList()
```

[Разбор связанной реализации](symbols-0166.md#sym-165423)

<a id="sym-165432"></a>

## FConsoleVariablesEditorList::GetOrCreateWidget

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/List/ConsoleVariablesEditorList.h, строка 29 · prototype

```
TSharedRef<SWidget> FConsoleVariablesEditorList::GetOrCreateWidget()
```

[Разбор связанной реализации](symbols-0166.md#sym-165424)

<a id="sym-165433"></a>

## FConsoleVariablesEditorList::SetSearchString

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/List/ConsoleVariablesEditorList.h, строка 31 · prototype

```
void FConsoleVariablesEditorList::SetSearchString(const FString & SearchString)
```

[Разбор связанной реализации](symbols-0166.md#sym-165425)

<a id="sym-165434"></a>

## FConsoleVariablesEditorList::GetListMode

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/List/ConsoleVariablesEditorList.h, строка 33 · function

```
EConsoleVariablesEditorListMode FConsoleVariablesEditorList::GetListMode() const
```

AST · строки 33–36

```
35 Возвращает CurrentListMode
```

<a id="sym-165435"></a>

## FConsoleVariablesEditorList::SetListMode

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/List/ConsoleVariablesEditorList.h, строка 38 · function

```
void FConsoleVariablesEditorList::SetListMode(EConsoleVariablesEditorListMode NewListMode)
```

AST · строки 38–41

```
40 Записывает в CurrentListMode значение NewListMode
40 Операция — ;
```

<a id="sym-165436"></a>

## FConsoleVariablesEditorList::RebuildList

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/List/ConsoleVariablesEditorList.h, строка 47 · prototype

```
void FConsoleVariablesEditorList::RebuildList(const FString & InConsoleCommandToScrollTo="",bool bShouldCacheValues=true) const
```

[Разбор связанной реализации](symbols-0166.md#sym-165426)

Комментарий исходника

```
Regenerate the list items and refresh the list. Call when adding or removing variables.
@param bShouldCacheValues If true, the current list's current values will be cached and then restored when the list is rebuilt. Otherwise preset values will be used.
```

<a id="sym-165437"></a>

## FConsoleVariablesEditorList::RefreshList

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/List/ConsoleVariablesEditorList.h, строка 53 · prototype

```
void FConsoleVariablesEditorList::RefreshList() const
```

[Разбор связанной реализации](symbols-0166.md#sym-165427)

Комментарий исходника

```
Refresh filters and sorting.
Useful for when the list state has gone stale but the variable count has not changed.
```

<a id="sym-165438"></a>

## FConsoleVariablesEditorList::UpdatePresetValuesForSave

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/List/ConsoleVariablesEditorList.h, строка 56 · prototype

```
void FConsoleVariablesEditorList::UpdatePresetValuesForSave(TObjectPtr<UConsoleVariablesAsset> InAsset) const
```

[Разбор связанной реализации](symbols-0166.md#sym-165428)

Комментарий исходника

```
Updates the saved values in a UConsoleVariablesAsset so that the command/value map can be saved to disk
```

<a id="sym-165439"></a>

## FConsoleVariablesEditorList::UpdateCachedValue

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/List/ConsoleVariablesEditorList.h, строка 59 · prototype

```
void FConsoleVariablesEditorList::UpdateCachedValue(const FString & Command,const FString & Value)
```

[Разбор связанной реализации](symbols-0166.md#sym-165429)

Комментарий исходника

```
Update cached value
```

<a id="sym-165440"></a>

## ConsoleVariablesEditorListFilter_SetByCurrentPreset::ConsoleVariablesEditorListFilter_SetByCurrentPreset

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/List/ConsoleVariablesEditorListFilters/ConsoleVariablesEditorListFilter_SetByCurrentPreset.h, строка 13 · function

```
ConsoleVariablesEditorListFilter_SetByCurrentPreset::ConsoleVariablesEditorListFilter_SetByCurrentPreset()
```

AST · строки 13–18

```
16 Вызывает SetFilterActive(false)
17 Вызывает SetFilterMatchType(EConsoleVariablesEditorListFilterMatchType::MatchAll)
```

<a id="sym-165441"></a>

## ConsoleVariablesEditorListFilter_SetByCurrentPreset::GetFilterName

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/List/ConsoleVariablesEditorListFilters/ConsoleVariablesEditorListFilter_SetByCurrentPreset.h, строка 20 · function

```
FString ConsoleVariablesEditorListFilter_SetByCurrentPreset::GetFilterName()
```

AST · строки 20–23

```
22 Возвращает "Show Only Set By Current Preset"
```

<a id="sym-165442"></a>

## ConsoleVariablesEditorListFilter_SetByCurrentPreset::GetFilterButtonLabel

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/List/ConsoleVariablesEditorListFilters/ConsoleVariablesEditorListFilter_SetByCurrentPreset.h, строка 25 · function

```
FText ConsoleVariablesEditorListFilter_SetByCurrentPreset::GetFilterButtonLabel()
```

Возвращает результат LOCTEXT с аргументами "ShowOnlySetByCurrentPresetFilter", "Show Only Set By Current Preset". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 25–28

```
27 Возвращает LOCTEXT("ShowOnlySetByCurrentPresetFilter", "Show Only Set By Current Preset")
```

<a id="sym-165443"></a>

## ConsoleVariablesEditorListFilter_SetByCurrentPreset::GetFilterButtonToolTip

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/List/ConsoleVariablesEditorListFilters/ConsoleVariablesEditorListFilter_SetByCurrentPreset.h, строка 30 · function

```
FText ConsoleVariablesEditorListFilter_SetByCurrentPreset::GetFilterButtonToolTip()
```

Возвращает результат LOCTEXT с аргументами "ShowOnlySetByCurrentPresetFilterTooltip", "Show only rows that have been set by the current preset.". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 30–33

```
32 Возвращает LOCTEXT("ShowOnlySetByCurrentPresetFilterTooltip", "Show only rows that have been set by the current preset.")
```

<a id="sym-165444"></a>

## ConsoleVariablesEditorListFilter_SetByCurrentPreset::DoesItemPassFilter

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/List/ConsoleVariablesEditorListFilters/ConsoleVariablesEditorListFilter_SetByCurrentPreset.h, строка 35 · function

```
bool ConsoleVariablesEditorListFilter_SetByCurrentPreset::DoesItemPassFilter(const FConsoleVariablesEditorListRowPtr & InItem)
```

AST · строки 35–46

```
37 Если (InItem.IsValid())
39   Если (const TSharedPtr<FConsoleVariablesEditorCommandInfo> PinnedCommand = InItem->GetCommandInfo().Pin())
41     Возвращает PinnedCommand->bSetInCurrentSession
45 Возвращает false
```

<a id="sym-165445"></a>

## ConsoleVariablesEditorListFilter_SetInSession::ConsoleVariablesEditorListFilter_SetInSession

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/List/ConsoleVariablesEditorListFilters/ConsoleVariablesEditorListFilter_SetInSession.h, строка 13 · function

```
ConsoleVariablesEditorListFilter_SetInSession::ConsoleVariablesEditorListFilter_SetInSession()
```

AST · строки 13–18

```
16 Вызывает SetFilterActive(false)
17 Вызывает SetFilterMatchType(EConsoleVariablesEditorListFilterMatchType::MatchAll)
```

<a id="sym-165446"></a>

## ConsoleVariablesEditorListFilter_SetInSession::GetFilterName

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/List/ConsoleVariablesEditorListFilters/ConsoleVariablesEditorListFilter_SetInSession.h, строка 20 · function

```
FString ConsoleVariablesEditorListFilter_SetInSession::GetFilterName()
```

AST · строки 20–23

```
22 Возвращает "Show Only Set In Session"
```

<a id="sym-165447"></a>

## ConsoleVariablesEditorListFilter_SetInSession::GetFilterButtonLabel

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/List/ConsoleVariablesEditorListFilters/ConsoleVariablesEditorListFilter_SetInSession.h, строка 25 · function

```
FText ConsoleVariablesEditorListFilter_SetInSession::GetFilterButtonLabel()
```

Возвращает результат LOCTEXT с аргументами "ShowOnlySetInSessionFilter", "Show Only Set In Session". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 25–28

```
27 Возвращает LOCTEXT("ShowOnlySetInSessionFilter", "Show Only Set In Session")
```

<a id="sym-165448"></a>

## ConsoleVariablesEditorListFilter_SetInSession::GetFilterButtonToolTip

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/List/ConsoleVariablesEditorListFilters/ConsoleVariablesEditorListFilter_SetInSession.h, строка 30 · function

```
FText ConsoleVariablesEditorListFilter_SetInSession::GetFilterButtonToolTip()
```

Возвращает результат LOCTEXT с аргументами "ShowOnlySetInSessionFilterTooltip", "Show only rows that have been set in the current session.". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 30–33

```
32 Возвращает LOCTEXT("ShowOnlySetInSessionFilterTooltip", "Show only rows that have been set in the current session.")
```

<a id="sym-165449"></a>

## ConsoleVariablesEditorListFilter_SetInSession::DoesItemPassFilter

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/List/ConsoleVariablesEditorListFilters/ConsoleVariablesEditorListFilter_SetInSession.h, строка 35 · function

```
bool ConsoleVariablesEditorListFilter_SetInSession::DoesItemPassFilter(const FConsoleVariablesEditorListRowPtr & InItem)
```

AST · строки 35–46

```
37 Если (InItem.IsValid())
39   Если (const TSharedPtr<FConsoleVariablesEditorCommandInfo> PinnedCommand = InItem->GetCommandInfo().Pin())
41     Возвращает PinnedCommand->bSetInCurrentSession
45 Возвращает false
```

<a id="sym-165450"></a>

## ConsoleVariablesEditorListFilter_ShowOnlyCommands::ConsoleVariablesEditorListFilter_ShowOnlyCommands

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/List/ConsoleVariablesEditorListFilters/ConsoleVariablesEditorListFilter_ShowOnlyCommands.h, строка 13 · function

```
ConsoleVariablesEditorListFilter_ShowOnlyCommands::ConsoleVariablesEditorListFilter_ShowOnlyCommands()
```

AST · строки 13–18

```
16 Вызывает SetFilterActive(false)
17 Вызывает SetFilterMatchType(EConsoleVariablesEditorListFilterMatchType::MatchAll)
```

<a id="sym-165451"></a>

## ConsoleVariablesEditorListFilter_ShowOnlyCommands::GetFilterName

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/List/ConsoleVariablesEditorListFilters/ConsoleVariablesEditorListFilter_ShowOnlyCommands.h, строка 20 · function

```
FString ConsoleVariablesEditorListFilter_ShowOnlyCommands::GetFilterName()
```

AST · строки 20–23

```
22 Возвращает "Show Only Commands"
```

<a id="sym-165452"></a>

## ConsoleVariablesEditorListFilter_ShowOnlyCommands::GetFilterButtonLabel

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/List/ConsoleVariablesEditorListFilters/ConsoleVariablesEditorListFilter_ShowOnlyCommands.h, строка 25 · function

```
FText ConsoleVariablesEditorListFilter_ShowOnlyCommands::GetFilterButtonLabel()
```

Возвращает результат LOCTEXT с аргументами "ShowOnlyCommandsFilter", "Show Only Commands". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 25–28

```
27 Возвращает LOCTEXT("ShowOnlyCommandsFilter", "Show Only Commands")
```

<a id="sym-165453"></a>

## ConsoleVariablesEditorListFilter_ShowOnlyCommands::GetFilterButtonToolTip

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/List/ConsoleVariablesEditorListFilters/ConsoleVariablesEditorListFilter_ShowOnlyCommands.h, строка 30 · function

```
FText ConsoleVariablesEditorListFilter_ShowOnlyCommands::GetFilterButtonToolTip()
```

Возвращает результат LOCTEXT с аргументами "ShowOnlyCommandsFilterTooltip", "Show only rows that represent console commands, like 'stat unit'.". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 30–33

```
32 Возвращает LOCTEXT("ShowOnlyCommandsFilterTooltip", "Show only rows that represent console commands, like 'stat unit'.")
```

<a id="sym-165454"></a>

## ConsoleVariablesEditorListFilter_ShowOnlyCommands::DoesItemPassFilter

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/List/ConsoleVariablesEditorListFilters/ConsoleVariablesEditorListFilter_ShowOnlyCommands.h, строка 35 · function

```
bool ConsoleVariablesEditorListFilter_ShowOnlyCommands::DoesItemPassFilter(const FConsoleVariablesEditorListRowPtr & InItem)
```

AST · строки 35–46

```
37 Если (InItem.IsValid())
39   Если (const TSharedPtr<FConsoleVariablesEditorCommandInfo> PinnedCommand = InItem->GetCommandInfo().Pin())
41     Возвращает PinnedCommand->ObjectType != FConsoleVariablesEditorCommandInfo::EConsoleObjectType::Variable
45 Возвращает false
```

<a id="sym-165455"></a>

## ConsoleVariablesEditorListFilter_ShowOnlyModifiedVariables::ConsoleVariablesEditorListFilter_ShowOnlyModifiedVariables

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/List/ConsoleVariablesEditorListFilters/ConsoleVariablesEditorListFilter_ShowOnlyModifiedVariables.h, строка 13 · function

```
ConsoleVariablesEditorListFilter_ShowOnlyModifiedVariables::ConsoleVariablesEditorListFilter_ShowOnlyModifiedVariables()
```

AST · строки 13–18

```
16 Вызывает SetFilterActive(false)
17 Вызывает SetFilterMatchType(EConsoleVariablesEditorListFilterMatchType::MatchAll)
```

<a id="sym-165456"></a>

## ConsoleVariablesEditorListFilter_ShowOnlyModifiedVariables::GetFilterName

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/List/ConsoleVariablesEditorListFilters/ConsoleVariablesEditorListFilter_ShowOnlyModifiedVariables.h, строка 20 · function

```
FString ConsoleVariablesEditorListFilter_ShowOnlyModifiedVariables::GetFilterName()
```

AST · строки 20–23

```
22 Возвращает "Show Only Modified Variables"
```

<a id="sym-165457"></a>

## ConsoleVariablesEditorListFilter_ShowOnlyModifiedVariables::GetFilterButtonLabel

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/List/ConsoleVariablesEditorListFilters/ConsoleVariablesEditorListFilter_ShowOnlyModifiedVariables.h, строка 25 · function

```
FText ConsoleVariablesEditorListFilter_ShowOnlyModifiedVariables::GetFilterButtonLabel()
```

Возвращает результат LOCTEXT с аргументами "ShowOnlyModifiedVariablesFilter", "Show Only Modified". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 25–28

```
27 Возвращает LOCTEXT("ShowOnlyModifiedVariablesFilter", "Show Only Modified")
```

<a id="sym-165458"></a>

## ConsoleVariablesEditorListFilter_ShowOnlyModifiedVariables::GetFilterButtonToolTip

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/List/ConsoleVariablesEditorListFilters/ConsoleVariablesEditorListFilter_ShowOnlyModifiedVariables.h, строка 30 · function

```
FText ConsoleVariablesEditorListFilter_ShowOnlyModifiedVariables::GetFilterButtonToolTip()
```

Возвращает результат LOCTEXT с аргументами "ShowOnlyModifiedVariablesFilterTooltip", "Show only rows that have a current value that differs from the preset value.". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 30–33

```
32 Возвращает LOCTEXT("ShowOnlyModifiedVariablesFilterTooltip", "Show only rows that have a current value that differs from the preset value.")
```

<a id="sym-165459"></a>

## ConsoleVariablesEditorListFilter_ShowOnlyModifiedVariables::DoesItemPassFilter

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/List/ConsoleVariablesEditorListFilters/ConsoleVariablesEditorListFilter_ShowOnlyModifiedVariables.h, строка 35 · function

```
bool ConsoleVariablesEditorListFilter_ShowOnlyModifiedVariables::DoesItemPassFilter(const FConsoleVariablesEditorListRowPtr & InItem)
```

AST · строки 35–43

```
37 Если (InItem.IsValid())
39   Возвращает InItem->DoesCurrentValueDifferFromPresetValue()
42 Возвращает false
```

<a id="sym-165460"></a>

## ConsoleVariablesEditorListFilter_ShowOnlyVariables::ConsoleVariablesEditorListFilter_ShowOnlyVariables

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/List/ConsoleVariablesEditorListFilters/ConsoleVariablesEditorListFilter_ShowOnlyVariables.h, строка 13 · function

```
ConsoleVariablesEditorListFilter_ShowOnlyVariables::ConsoleVariablesEditorListFilter_ShowOnlyVariables()
```

AST · строки 13–18

```
16 Вызывает SetFilterActive(false)
17 Вызывает SetFilterMatchType(EConsoleVariablesEditorListFilterMatchType::MatchAll)
```

<a id="sym-165461"></a>

## ConsoleVariablesEditorListFilter_ShowOnlyVariables::GetFilterName

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/List/ConsoleVariablesEditorListFilters/ConsoleVariablesEditorListFilter_ShowOnlyVariables.h, строка 20 · function

```
FString ConsoleVariablesEditorListFilter_ShowOnlyVariables::GetFilterName()
```

AST · строки 20–23

```
22 Возвращает "Show Only Variables"
```

<a id="sym-165462"></a>

## ConsoleVariablesEditorListFilter_ShowOnlyVariables::GetFilterButtonLabel

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/List/ConsoleVariablesEditorListFilters/ConsoleVariablesEditorListFilter_ShowOnlyVariables.h, строка 25 · function

```
FText ConsoleVariablesEditorListFilter_ShowOnlyVariables::GetFilterButtonLabel()
```

Возвращает результат LOCTEXT с аргументами "ShowOnlyVariablesFilter", "Show Only Variables". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 25–28

```
27 Возвращает LOCTEXT("ShowOnlyVariablesFilter", "Show Only Variables")
```

<a id="sym-165463"></a>

## ConsoleVariablesEditorListFilter_ShowOnlyVariables::GetFilterButtonToolTip

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/List/ConsoleVariablesEditorListFilters/ConsoleVariablesEditorListFilter_ShowOnlyVariables.h, строка 30 · function

```
FText ConsoleVariablesEditorListFilter_ShowOnlyVariables::GetFilterButtonToolTip()
```

Возвращает результат LOCTEXT с аргументами "ShowOnlyVariablesFilterTooltip", "Show only rows that represent console variables.". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 30–33

```
32 Возвращает LOCTEXT("ShowOnlyVariablesFilterTooltip", "Show only rows that represent console variables.")
```

<a id="sym-165464"></a>

## ConsoleVariablesEditorListFilter_ShowOnlyVariables::DoesItemPassFilter

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/List/ConsoleVariablesEditorListFilters/ConsoleVariablesEditorListFilter_ShowOnlyVariables.h, строка 35 · function

```
bool ConsoleVariablesEditorListFilter_ShowOnlyVariables::DoesItemPassFilter(const FConsoleVariablesEditorListRowPtr & InItem)
```

AST · строки 35–46

```
37 Если (InItem.IsValid())
39   Если (const TSharedPtr<FConsoleVariablesEditorCommandInfo> PinnedCommand = InItem->GetCommandInfo().Pin())
41     Возвращает PinnedCommand->ObjectType == FConsoleVariablesEditorCommandInfo::EConsoleObjectType::Variable
45 Возвращает false
```

<a id="sym-165465"></a>

## FConsoleVariablesEditorListFilter_Source::FConsoleVariablesEditorListFilter_Source

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/List/ConsoleVariablesEditorListFilters/ConsoleVariablesEditorListFilter_Source.h, строка 13 · function

```
FConsoleVariablesEditorListFilter_Source::FConsoleVariablesEditorListFilter_Source(const EConsoleVariableFlags InSourceFlag)
```

AST · строки 13–14

```
14 Инициализирует — : SourceFlag(InSourceFlag)
14 Пустое тело функции.
```

<a id="sym-165466"></a>

## FConsoleVariablesEditorListFilter_Source::GetFilterName

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/List/ConsoleVariablesEditorListFilters/ConsoleVariablesEditorListFilter_Source.h, строка 16 · function

```
FString FConsoleVariablesEditorListFilter_Source::GetFilterName()
```

AST · строки 16–19

```
18 Возвращает FConsoleVariablesEditorCommandInfo::ConvertConsoleVariableSetByFlagToText(SourceFlag).ToString()
```

<a id="sym-165467"></a>

## FConsoleVariablesEditorListFilter_Source::GetFilterButtonLabel

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/List/ConsoleVariablesEditorListFilters/ConsoleVariablesEditorListFilter_Source.h, строка 21 · function

```
FText FConsoleVariablesEditorListFilter_Source::GetFilterButtonLabel()
```

AST · строки 21–24

```
23 Возвращает FText::Format(LOCTEXT("ShowSourceTextFilterFormat", "Show {0}"), FText::FromString(GetFilterName()))
```

<a id="sym-165468"></a>

## FConsoleVariablesEditorListFilter_Source::GetFilterButtonToolTip

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/List/ConsoleVariablesEditorListFilters/ConsoleVariablesEditorListFilter_Source.h, строка 26 · function

```
FText FConsoleVariablesEditorListFilter_Source::GetFilterButtonToolTip()
```

AST · строки 26–31

```
28 Возвращает FText::Format( LOCTEXT("ShowSourceTextFilterTooltipFormat", "Show rows that have a Source field matching '{0}'"), FText::FromString(GetFilterName()))
```

<a id="sym-165469"></a>

## FConsoleVariablesEditorListFilter_Source::DoesItemPassFilter

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/List/ConsoleVariablesEditorListFilters/ConsoleVariablesEditorListFilter_Source.h, строка 33 · function

```
bool FConsoleVariablesEditorListFilter_Source::DoesItemPassFilter(const FConsoleVariablesEditorListRowPtr & InItem)
```

AST · строки 33–45

```
35 Если (InItem.IsValid())
37   Если (const TSharedPtr<FConsoleVariablesEditorCommandInfo> PinnedCommand = InItem->GetCommandInfo().Pin())
39     Объявляет — const EConsoleVariableFlags Source = PinnedCommand->GetSource();
40     Возвращает Source == SourceFlag
44 Возвращает false
```

<a id="sym-165470"></a>

## IConsoleVariablesEditorListFilter::~IConsoleVariablesEditorListFilter

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/List/ConsoleVariablesEditorListFilters/IConsoleVariablesEditorListFilter.h, строка 19 · prototype

```
IConsoleVariablesEditorListFilter::~IConsoleVariablesEditorListFilter()
```

Явное объявление · строки 19–19

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-165471"></a>

## IConsoleVariablesEditorListFilter::GetFilterName

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/List/ConsoleVariablesEditorListFilters/IConsoleVariablesEditorListFilter.h, строка 21 · prototype

```
FString IConsoleVariablesEditorListFilter::GetFilterName()
```

Явное объявление · строки 21–21

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-165472"></a>

## IConsoleVariablesEditorListFilter::GetFilterButtonLabel

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/List/ConsoleVariablesEditorListFilters/IConsoleVariablesEditorListFilter.h, строка 24 · prototype

```
FText IConsoleVariablesEditorListFilter::GetFilterButtonLabel()
```

Явное объявление · строки 24–24

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-165473"></a>

## IConsoleVariablesEditorListFilter::GetFilterButtonToolTip

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/List/ConsoleVariablesEditorListFilters/IConsoleVariablesEditorListFilter.h, строка 26 · prototype

```
FText IConsoleVariablesEditorListFilter::GetFilterButtonToolTip()
```

Явное объявление · строки 26–26

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-165474"></a>

## IConsoleVariablesEditorListFilter::SetFilterActive

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/List/ConsoleVariablesEditorListFilters/IConsoleVariablesEditorListFilter.h, строка 28 · function

```
void IConsoleVariablesEditorListFilter::SetFilterActive(const bool bNewEnabled)
```

Выполняет присваивание bIsFilterActive из bNewEnabled. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 28–31

```
30 Записывает в bIsFilterActive значение bNewEnabled
```

<a id="sym-165475"></a>

## IConsoleVariablesEditorListFilter::ToggleFilterActive

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/List/ConsoleVariablesEditorListFilters/IConsoleVariablesEditorListFilter.h, строка 33 · function

```
void IConsoleVariablesEditorListFilter::ToggleFilterActive()
```

AST · строки 33–36

```
35 Записывает в bIsFilterActive значение !bIsFilterActive
```

<a id="sym-165476"></a>

## IConsoleVariablesEditorListFilter::GetIsFilterActive

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/List/ConsoleVariablesEditorListFilters/IConsoleVariablesEditorListFilter.h, строка 38 · function

```
bool IConsoleVariablesEditorListFilter::GetIsFilterActive() const
```

AST · строки 38–41

```
40 Возвращает bIsFilterActive
```

<a id="sym-165477"></a>

## IConsoleVariablesEditorListFilter::SetFilterMatchType

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/List/ConsoleVariablesEditorListFilters/IConsoleVariablesEditorListFilter.h, строка 43 · function

```
void IConsoleVariablesEditorListFilter::SetFilterMatchType(const EConsoleVariablesEditorListFilterMatchType InType)
```

Выполняет присваивание FilterMatchType из InType. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 43–46

```
45 Записывает в FilterMatchType значение InType
```

<a id="sym-165478"></a>

## IConsoleVariablesEditorListFilter::GetFilterMatchType

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/List/ConsoleVariablesEditorListFilters/IConsoleVariablesEditorListFilter.h, строка 48 · function

```
EConsoleVariablesEditorListFilterMatchType IConsoleVariablesEditorListFilter::GetFilterMatchType() const
```

AST · строки 48–51

```
50 Возвращает FilterMatchType
```

<a id="sym-165479"></a>

## IConsoleVariablesEditorListFilter::DoesItemPassFilter

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/List/ConsoleVariablesEditorListFilters/IConsoleVariablesEditorListFilter.h, строка 53 · function

```
bool IConsoleVariablesEditorListFilter::DoesItemPassFilter(const FConsoleVariablesEditorListRowPtr & InItem)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 53–56

```
55 Возвращает false
```

<a id="sym-165480"></a>

## FConsoleVariablesEditorListRow::~FConsoleVariablesEditorListRow

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/List/ConsoleVariablesEditorListRow.cpp, строка 14 · function

```
FConsoleVariablesEditorListRow::~FConsoleVariablesEditorListRow()
```

Передаёт управление FlushReferences без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 14–17

```
16 Вызывает FlushReferences()
```

<a id="sym-165481"></a>

## FConsoleVariablesEditorListRow::FlushReferences

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/List/ConsoleVariablesEditorListRow.cpp, строка 19 · function

```
void FConsoleVariablesEditorListRow::FlushReferences()
```

AST · строки 19–25

```
21 Если (ChildRows.Num())
23   Вызывает ChildRows.Empty()
```

<a id="sym-165482"></a>

## FConsoleVariablesEditorListRow::GetCommandInfo

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/List/ConsoleVariablesEditorListRow.cpp, строка 27 · function

```
TWeakPtr<FConsoleVariablesEditorCommandInfo> FConsoleVariablesEditorListRow::GetCommandInfo() const
```

AST · строки 27–30

```
29 Возвращает CommandInfo
```

<a id="sym-165483"></a>

## FConsoleVariablesEditorListRow::GetRowType

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/List/ConsoleVariablesEditorListRow.cpp, строка 32 · function

```
FConsoleVariablesEditorListRow::EConsoleVariablesEditorListRowType FConsoleVariablesEditorListRow::GetRowType() const
```

AST · строки 32–35

```
34 Возвращает RowType
```

<a id="sym-165484"></a>

## FConsoleVariablesEditorListRow::GetChildDepth

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/List/ConsoleVariablesEditorListRow.cpp, строка 37 · function

```
int32 FConsoleVariablesEditorListRow::GetChildDepth() const
```

AST · строки 37–40

```
39 Возвращает ChildDepth
```

<a id="sym-165485"></a>

## FConsoleVariablesEditorListRow::SetChildDepth

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/List/ConsoleVariablesEditorListRow.cpp, строка 42 · function

```
void FConsoleVariablesEditorListRow::SetChildDepth(const int32 InDepth)
```

Выполняет присваивание ChildDepth из InDepth. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 42–45

```
44 Записывает в ChildDepth значение InDepth
```

<a id="sym-165486"></a>

## FConsoleVariablesEditorListRow::GetSortOrder

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/List/ConsoleVariablesEditorListRow.cpp, строка 47 · function

```
int32 FConsoleVariablesEditorListRow::GetSortOrder() const
```

AST · строки 47–50

```
49 Возвращает SortOrder
```

<a id="sym-165487"></a>

## FConsoleVariablesEditorListRow::SetSortOrder

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/List/ConsoleVariablesEditorListRow.cpp, строка 52 · function

```
void FConsoleVariablesEditorListRow::SetSortOrder(const int32 InNewOrder)
```

Выполняет присваивание SortOrder из InNewOrder. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 52–55

```
54 Записывает в SortOrder значение InNewOrder
```

<a id="sym-165488"></a>

## FConsoleVariablesEditorListRow::GetDirectParentRow

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/List/ConsoleVariablesEditorListRow.cpp, строка 57 · function

```
TWeakPtr<FConsoleVariablesEditorListRow> FConsoleVariablesEditorListRow::GetDirectParentRow() const
```

AST · строки 57–60

```
59 Возвращает DirectParentRow
```

<a id="sym-165489"></a>

## FConsoleVariablesEditorListRow::SetDirectParentRow

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/List/ConsoleVariablesEditorListRow.cpp, строка 62 · function

```
void FConsoleVariablesEditorListRow::SetDirectParentRow(const TWeakPtr<FConsoleVariablesEditorListRow> & InDirectParentRow)
```

Выполняет присваивание DirectParentRow из InDirectParentRow. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 62–66

```
65 Записывает в DirectParentRow значение InDirectParentRow
```

<a id="sym-165490"></a>

## FConsoleVariablesEditorListRow::GetChildRows

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/List/ConsoleVariablesEditorListRow.cpp, строка 68 · function

```
const TArray<FConsoleVariablesEditorListRowPtr> & FConsoleVariablesEditorListRow::GetChildRows() const
```

Границы Ctags · строки 68–71

```
70 Возвращает ChildRows
```

<a id="sym-165491"></a>

## FConsoleVariablesEditorListRow::GetChildCount

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/List/ConsoleVariablesEditorListRow.cpp, строка 73 · function

```
int32 FConsoleVariablesEditorListRow::GetChildCount() const
```

Возвращает результат ChildRows.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 73–76

```
75 Возвращает ChildRows.Num()
```

<a id="sym-165492"></a>

## FConsoleVariablesEditorListRow::SetChildRows

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/List/ConsoleVariablesEditorListRow.cpp, строка 78 · function

```
void FConsoleVariablesEditorListRow::SetChildRows(const TArray<FConsoleVariablesEditorListRowPtr> & InChildRows)
```

Выполняет присваивание ChildRows из InChildRows. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 78–81

```
80 Записывает в ChildRows значение InChildRows
```

<a id="sym-165493"></a>

## FConsoleVariablesEditorListRow::AddToChildRows

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/List/ConsoleVariablesEditorListRow.cpp, строка 83 · function

```
void FConsoleVariablesEditorListRow::AddToChildRows(const FConsoleVariablesEditorListRowPtr & InRow)
```

Передаёт управление ChildRows.Add с аргументами InRow. Сам вызов записан как отдельная инструкция.

AST · строки 83–86

```
85 Вызывает ChildRows.Add(InRow)
```

<a id="sym-165494"></a>

## FConsoleVariablesEditorListRow::InsertChildRowAtIndex

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/List/ConsoleVariablesEditorListRow.cpp, строка 88 · function

```
void FConsoleVariablesEditorListRow::InsertChildRowAtIndex(const FConsoleVariablesEditorListRowPtr & InRow,const int32 AtIndex)
```

Передаёт управление ChildRows.Insert с аргументами InRow, AtIndex. Сам вызов записан как отдельная инструкция.

AST · строки 88–92

```
91 Вызывает ChildRows.Insert(InRow, AtIndex)
```

<a id="sym-165495"></a>

## FConsoleVariablesEditorListRow::GetIsTreeViewItemExpanded

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/List/ConsoleVariablesEditorListRow.cpp, строка 94 · function

```
bool FConsoleVariablesEditorListRow::GetIsTreeViewItemExpanded() const
```

AST · строки 94–97

```
96 Возвращает bIsTreeViewItemExpanded
```

<a id="sym-165496"></a>

## FConsoleVariablesEditorListRow::SetIsTreeViewItemExpanded

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/List/ConsoleVariablesEditorListRow.cpp, строка 99 · function

```
void FConsoleVariablesEditorListRow::SetIsTreeViewItemExpanded(const bool bNewExpanded)
```

Выполняет присваивание bIsTreeViewItemExpanded из bNewExpanded. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 99–102

```
101 Записывает в bIsTreeViewItemExpanded значение bNewExpanded
```

<a id="sym-165497"></a>

## FConsoleVariablesEditorListRow::GetShouldFlashOnScrollIntoView

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/List/ConsoleVariablesEditorListRow.cpp, строка 104 · function

```
bool FConsoleVariablesEditorListRow::GetShouldFlashOnScrollIntoView() const
```

AST · строки 104–107

```
106 Возвращает bShouldFlashOnScrollIntoView
```

<a id="sym-165498"></a>

## FConsoleVariablesEditorListRow::SetShouldFlashOnScrollIntoView

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/List/ConsoleVariablesEditorListRow.cpp, строка 109 · function

```
void FConsoleVariablesEditorListRow::SetShouldFlashOnScrollIntoView(const bool bNewShouldFlashOnScrollIntoView)
```

Выполняет присваивание bShouldFlashOnScrollIntoView из bNewShouldFlashOnScrollIntoView. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 109–112

```
111 Записывает в bShouldFlashOnScrollIntoView значение bNewShouldFlashOnScrollIntoView
```

<a id="sym-165499"></a>

## FConsoleVariablesEditorListRow::GetShouldExpandAllChildren

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/List/ConsoleVariablesEditorListRow.cpp, строка 114 · function

```
bool FConsoleVariablesEditorListRow::GetShouldExpandAllChildren() const
```

AST · строки 114–117

```
116 Возвращает bShouldExpandAllChildren
```

<a id="sym-165500"></a>

## FConsoleVariablesEditorListRow::SetShouldExpandAllChildren

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/List/ConsoleVariablesEditorListRow.cpp, строка 119 · function

```
void FConsoleVariablesEditorListRow::SetShouldExpandAllChildren(const bool bNewShouldExpandAllChildren)
```

Выполняет присваивание bShouldExpandAllChildren из bNewShouldExpandAllChildren. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 119–122

```
121 Записывает в bShouldExpandAllChildren значение bNewShouldExpandAllChildren
```

<a id="sym-165501"></a>

## FConsoleVariablesEditorListRow::ResetToStartupValueAndSource

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/List/ConsoleVariablesEditorListRow.cpp, строка 124 · function

```
void FConsoleVariablesEditorListRow::ResetToStartupValueAndSource() const
```

AST · строки 124–131

```
126 Если (const TSharedPtr<FConsoleVariablesEditorCommandInfo> PinnedCommand = GetCommandInfo().Pin())
128   Вызывает PinnedCommand->SetSourceFlag(PinnedCommand->StartupSource)
129   Вызывает PinnedCommand->ExecuteCommand(PinnedCommand->StartupValueAsString, true, false)
```

<a id="sym-165502"></a>

## FConsoleVariablesEditorListRow::GetPresetValue

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/List/ConsoleVariablesEditorListRow.cpp, строка 133 · function

```
const FString & FConsoleVariablesEditorListRow::GetPresetValue() const
```

Границы Ctags · строки 133–136

```
135 Возвращает PresetValue
```

<a id="sym-165503"></a>

## FConsoleVariablesEditorListRow::SetPresetValue

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/List/ConsoleVariablesEditorListRow.cpp, строка 138 · function

```
void FConsoleVariablesEditorListRow::SetPresetValue(const FString & InPresetValue)
```

Выполняет присваивание PresetValue из InPresetValue. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 138–141

```
140 Записывает в PresetValue значение InPresetValue
```

<a id="sym-165504"></a>

## FConsoleVariablesEditorListRow::MatchSearchTokensToSearchTerms

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/List/ConsoleVariablesEditorListRow.cpp, строка 143 · function

```
bool FConsoleVariablesEditorListRow::MatchSearchTokensToSearchTerms(const TArray<FString> InTokens,ESearchCase::Type InSearchCase)
```

AST · строки 143–189

```
147 Объявляет — bool bMatchFound = InTokens.Num() == 0;
149 Если (!bMatchFound)
151   Объявляет — const TSharedPtr<FConsoleVariablesEditorCommandInfo> PinnedInfo = CommandInfo.Pin();
153   Объявляет — FString SearchTerms = PinnedInfo->Command + PinnedInfo->GetSourceAsText().ToString();
155   Если (const IConsoleVariable* AsVariable = PinnedInfo->GetConsoleVariablePtr())
158     Обновляет SearchTerms операцией += с AsVariable->GetString() + PinnedInfo->GetHelpText()
162   Перебор — for (const FString& Token : InTokens)
165     Объявляет — const FString SpaceDelimiter = " ";
166     Объявляет — TArray<FString> OutSpacedArray;
167     Если (Token.Contains(SpaceDelimiter) && Token.ParseIntoArray(OutSpacedArray, *SpaceDelimiter, true) > 1)
169       Записывает в bMatchFound значение Algo::AllOf(OutSpacedArray, [&SearchTerms, InSearchCase](const FString& Comparator) { return SearchTerms.Contains(Comparator, InSearchCase); })
174     Иначе
176       Записывает в bMatchFound значение SearchTerms.Contains(Token, InSearchCase)
179     Если (bMatchFound)
181       Выходит из ближайшего цикла или switch — break;
186 Записывает в bDoesRowMatchSearchTerms значение bMatchFound
188 Возвращает bMatchFound
```

<a id="sym-165505"></a>

## FConsoleVariablesEditorListRow::MatchSearchTokensToSearchTerms::__anonceaac4fa0102

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/List/ConsoleVariablesEditorListRow.cpp, строка 170 · function

```
FConsoleVariablesEditorListRow::MatchSearchTokensToSearchTerms::__anonceaac4fa0102(const FString& Comparator)
```

Лямбда AST · строки 170–172

```
169 Захват лямбды — [&SearchTerms, InSearchCase]
171 Возвращает SearchTerms.Contains(Comparator, InSearchCase)
```

<a id="sym-165506"></a>

## FConsoleVariablesEditorListRow::ExecuteSearchOnChildNodes

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/List/ConsoleVariablesEditorListRow.cpp, строка 191 · function

```
void FConsoleVariablesEditorListRow::ExecuteSearchOnChildNodes(const FString & SearchString) const
```

AST · строки 191–198

```
193 Объявляет — TArray<FString> Tokens;
195 Вызывает SearchString.ParseIntoArray(Tokens, TEXT(" "), true)
197 Вызывает ExecuteSearchOnChildNodes(Tokens)
```

<a id="sym-165507"></a>

## FConsoleVariablesEditorListRow::ExecuteSearchOnChildNodes

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/List/ConsoleVariablesEditorListRow.cpp, строка 200 · function

```
void FConsoleVariablesEditorListRow::ExecuteSearchOnChildNodes(const TArray<FString> & Tokens) const
```

AST · строки 200–227

```
202 Перебор — for (const FConsoleVariablesEditorListRowPtr& ChildRow : GetChildRows())
204   Если (!ensure(ChildRow.IsValid()))
206     Переходит к следующей итерации — continue;
209   Если (ChildRow->GetRowType() == EConsoleVariablesEditorListRowType::CommandGroup)
211     Если (ChildRow->MatchSearchTokensToSearchTerms(Tokens))
214       Вызывает ChildRow->ExecuteSearchOnChildNodes("")
216     Иначе
219       Вызывает ChildRow->ExecuteSearchOnChildNodes(Tokens)
222   Иначе
224     Вызывает ChildRow->MatchSearchTokensToSearchTerms(Tokens)
```

<a id="sym-165508"></a>

## FConsoleVariablesEditorListRow::GetDoesRowPassFilters

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/List/ConsoleVariablesEditorListRow.cpp, строка 229 · function

```
bool FConsoleVariablesEditorListRow::GetDoesRowPassFilters() const
```

AST · строки 229–232

```
231 Возвращает bDoesRowPassFilters
```

<a id="sym-165509"></a>

## FConsoleVariablesEditorListRow::SetDoesRowPassFilters

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/List/ConsoleVariablesEditorListRow.cpp, строка 234 · function

```
void FConsoleVariablesEditorListRow::SetDoesRowPassFilters(const bool bPass)
```

Выполняет присваивание bDoesRowPassFilters из bPass. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 234–237

```
236 Записывает в bDoesRowPassFilters значение bPass
```

<a id="sym-165510"></a>

## FConsoleVariablesEditorListRow::DoesCurrentValueDifferFromPresetValue

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/List/ConsoleVariablesEditorListRow.cpp, строка 239 · function

```
bool FConsoleVariablesEditorListRow::DoesCurrentValueDifferFromPresetValue() const
```

AST · строки 239–242

```
241 Возвращает bDoesCurrentValueDifferFromPresetValue
```

<a id="sym-165511"></a>

## FConsoleVariablesEditorListRow::SetDoesCurrentValueDifferFromPresetValue

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/List/ConsoleVariablesEditorListRow.cpp, строка 244 · function

```
void FConsoleVariablesEditorListRow::SetDoesCurrentValueDifferFromPresetValue(const bool bNewValue)
```

Выполняет присваивание bDoesCurrentValueDifferFromPresetValue из bNewValue. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 244–248

```
247 Записывает в bDoesCurrentValueDifferFromPresetValue значение bNewValue
```

<a id="sym-165512"></a>

## FConsoleVariablesEditorListRow::GetIsSelected

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/List/ConsoleVariablesEditorListRow.cpp, строка 250 · function

```
bool FConsoleVariablesEditorListRow::GetIsSelected() const
```

AST · строки 250–253

```
252 Возвращает bIsSelected
```

<a id="sym-165513"></a>

## FConsoleVariablesEditorListRow::SetIsSelected

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/List/ConsoleVariablesEditorListRow.cpp, строка 255 · function

```
void FConsoleVariablesEditorListRow::SetIsSelected(const bool bNewSelected)
```

Выполняет присваивание bIsSelected из bNewSelected. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 255–258

```
257 Записывает в bIsSelected значение bNewSelected
```

<a id="sym-165514"></a>

## FConsoleVariablesEditorListRow::GetWidgetCheckedState

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/List/ConsoleVariablesEditorListRow.cpp, строка 260 · function

```
ECheckBoxState FConsoleVariablesEditorListRow::GetWidgetCheckedState() const
```

AST · строки 260–263

```
262 Возвращает WidgetCheckedState
```

<a id="sym-165515"></a>

## FConsoleVariablesEditorListRow::SetWidgetCheckedState

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/List/ConsoleVariablesEditorListRow.cpp, строка 265 · function

```
void FConsoleVariablesEditorListRow::SetWidgetCheckedState(const ECheckBoxState NewState,const bool bShouldUpdateHierarchyCheckedStates)
```

Выполняет присваивание WidgetCheckedState из NewState. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 265–269

```
268 Записывает в WidgetCheckedState значение NewState
```

<a id="sym-165516"></a>

## FConsoleVariablesEditorListRow::IsRowChecked

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/List/ConsoleVariablesEditorListRow.cpp, строка 271 · function

```
bool FConsoleVariablesEditorListRow::IsRowChecked() const
```

AST · строки 271–274

```
273 Возвращает GetWidgetCheckedState() == ECheckBoxState::Checked
```

<a id="sym-165517"></a>

## FConsoleVariablesEditorListRow::ShouldBeVisible

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/List/ConsoleVariablesEditorListRow.cpp, строка 276 · function

```
bool FConsoleVariablesEditorListRow::ShouldBeVisible() const
```

AST · строки 276–279

```
278 Возвращает (bDoesRowMatchSearchTerms && bDoesRowPassFilters) || HasVisibleChildren()
```

<a id="sym-165518"></a>

## FConsoleVariablesEditorListRow::GetDesiredVisibility

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/List/ConsoleVariablesEditorListRow.cpp, строка 281 · function

```
EVisibility FConsoleVariablesEditorListRow::GetDesiredVisibility() const
```

AST · строки 281–284

```
283 Возвращает ShouldBeVisible() ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-165519"></a>

## FConsoleVariablesEditorListRow::GetCachedValue

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/List/ConsoleVariablesEditorListRow.cpp, строка 286 · function

```
const FString & FConsoleVariablesEditorListRow::GetCachedValue() const
```

Границы Ctags · строки 286–289

```
288 Возвращает CachedValue
```

<a id="sym-165520"></a>

## FConsoleVariablesEditorListRow::SetCachedValue

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/List/ConsoleVariablesEditorListRow.cpp, строка 291 · function

```
void FConsoleVariablesEditorListRow::SetCachedValue(const FString & NewCachedValue)
```

Выполняет присваивание CachedValue из NewCachedValue. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 291–294

```
293 Записывает в CachedValue значение NewCachedValue
```

<a id="sym-165521"></a>

## FConsoleVariablesEditorListRow::GetSelectedTreeViewItems

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/List/ConsoleVariablesEditorListRow.cpp, строка 296 · function

```
TArray<FConsoleVariablesEditorListRowPtr> FConsoleVariablesEditorListRow::GetSelectedTreeViewItems() const
```

AST · строки 296–299

```
298 Возвращает ListViewPtr.Pin()->GetSelectedTreeViewItems()
```

<a id="sym-165522"></a>

## FConsoleVariablesEditorListRow::OnActionButtonClicked

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/List/ConsoleVariablesEditorListRow.cpp, строка 301 · function

```
FReply FConsoleVariablesEditorListRow::OnActionButtonClicked()
```

AST · строки 301–372

```
303 Объявляет — const bool bIsListValid = GetListViewPtr().IsValid() && GetListViewPtr().Pin()->GetListModelPtr().IsValid();
306 Если (!ensure(bIsListValid))
308   Возвращает FReply::Unhandled()
311 Объявляет — FConsoleVariablesEditorModule& ConsoleVariablesEditorModule = FConsoleVariablesEditorModule::Get();
312 Объявляет — const TObjectPtr<UConsoleVariablesAsset> EditableAsset = ConsoleVariablesEditorModule.GetPresetAsset();
313 Вызывает check(EditableAsset)
315 Объявляет — const FConsoleVariablesEditorList::EConsoleVariablesEditorListMode ListMode = bIsListValid ? GetListViewPtr().Pin()->GetListModelPtr().Pin()->GetListMode() : FConsoleVariablesEditorList::EConsoleVariablesEditorListMode::Preset;
320 Объявляет — bool bWillRemove = true;
323 Объявляет — const bool bIsGlobalSearch = ListMode == FConsoleVariablesEditorList::EConsoleVariablesEditorListMode::GlobalSearch;
324 Если (bIsGlobalSearch)
326   Объявляет — FConsoleVariablesEditorAssetSaveData MatchingData;
327   Объявляет — const FString& ClickedCommandName = GetCommandInfo().Pin()->Command;
328   Если (!ConsoleVariablesEditorModule.GetPresetAsset()->FindSavedDataByCommandString(ClickedCommandName, MatchingData, ESearchCase::IgnoreCase))
330     Записывает в bWillRemove значение false
334 Перебор — for (const FConsoleVariablesEditorListRowPtr& RowPtr : GetRowsAffectedByActions())
336   Если (!RowPtr.IsValid())
338     Переходит к следующей итерации — continue;
341   Объявляет — TSharedPtr<FConsoleVariablesEditorCommandInfo> Info = RowPtr->GetCommandInfo().Pin();
342   Объявляет — const FString& CommandName = Info->Command;
344   Если (bWillRemove)
346     Объявляет — const FString& StartupValue = Info->StartupValueAsString;
347     Объявляет — const EConsoleVariableFlags Source = Info->GetSource();
349     Вызывает RowPtr->ResetToStartupValueAndSource()
350     Вызывает EditableAsset->RemoveConsoleVariable(CommandName)
352     Вызывает ConsoleVariablesEditorModule.SendMultiUserConsoleVariableChange(ERemoteCVarChangeType::Remove, CommandName, StartupValue, Source)
355     Вызывает ListViewPtr.Pin()->RebuildListWithListMode(ListViewPtr.Pin()->GetListModelPtr().Pin()->GetListMode())
357   Иначе
359     Вызывает ensureMsgf(bIsGlobalSearch, TEXT("Add to preset operation should only occur in global search mode"))
361     Вызывает EditableAsset->AddOrSetConsoleObjectSavedData( { CommandName, "", ECheckBoxState::Checked } )
371 Возвращает FReply::Handled()
```

<a id="sym-165523"></a>

## FConsoleVariablesEditorListRow::IsGlobalSearch

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/List/ConsoleVariablesEditorListRow.cpp, строка 374 · function

```
bool FConsoleVariablesEditorListRow::IsGlobalSearch() const
```

AST · строки 374–388

```
376 Если (!ListViewPtr.IsValid())
378   Возвращает false
381 Объявляет — const TWeakPtr<FConsoleVariablesEditorList> ListModelPtr = ListViewPtr.Pin()->GetListModelPtr();
382 Если (!ListModelPtr.IsValid())
384   Возвращает false
387 Возвращает ListModelPtr.Pin()->GetListMode() == FConsoleVariablesEditorList::EConsoleVariablesEditorListMode::GlobalSearch
```

<a id="sym-165524"></a>

## FConsoleVariablesEditorListRow::IsInPreset

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/List/ConsoleVariablesEditorListRow.cpp, строка 390 · function

```
bool FConsoleVariablesEditorListRow::IsInPreset() const
```

AST · строки 390–397

```
392 Объявляет — const FString& CommandName = GetCommandInfo().Pin()->Command;
393 Объявляет — FConsoleVariablesEditorAssetSaveData MatchingData;
395 Объявляет — const FConsoleVariablesEditorModule& ConsoleVariablesEditorModule = FConsoleVariablesEditorModule::Get();
396 Возвращает ConsoleVariablesEditorModule.GetPresetAsset()->FindSavedDataByCommandString(CommandName, MatchingData)
```

<a id="sym-165525"></a>

## FConsoleVariablesEditorListRow::GetRowsAffectedByActions

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/List/ConsoleVariablesEditorListRow.cpp, строка 399 · function

```
TArray<FConsoleVariablesEditorListRowPtr> FConsoleVariablesEditorListRow::GetRowsAffectedByActions()
```

AST · строки 399–414

```
401 Объявляет — TArray<FConsoleVariablesEditorListRowPtr> AffectedRows = GetSelectedTreeViewItems();
402 Объявляет — const bool bIsRowSelected = AffectedRows.ContainsByPredicate([this](const FConsoleVariablesEditorListRowPtr& RowPtr) { return RowPtr.Get() == this; });
407 Если (!bIsRowSelected)
409   Вызывает AffectedRows.Empty(1)
410   Вызывает AffectedRows.Add(AsShared())
413 Возвращает AffectedRows
```

<a id="sym-165526"></a>

## FConsoleVariablesEditorListRow::GetRowsAffectedByActions::__anonceaac4fa0202

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/List/ConsoleVariablesEditorListRow.cpp, строка 403 · function

```
FConsoleVariablesEditorListRow::GetRowsAffectedByActions::__anonceaac4fa0202(const FConsoleVariablesEditorListRowPtr& RowPtr)
```

Лямбда AST · строки 403–405

```
402 Захват лямбды — [this]
404 Возвращает RowPtr.Get() == this
```

<a id="sym-165527"></a>

## FConsoleVariablesEditorListRow::ResetToPresetValue

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/List/ConsoleVariablesEditorListRow.cpp, строка 416 · function

```
void FConsoleVariablesEditorListRow::ResetToPresetValue()
```

AST · строки 416–421

```
418 Объявляет — const FString& Value = GetPresetValue();
419 Вызывает GetCommandInfo().Pin()->ExecuteCommand(Value)
420 Вызывает SetCachedValue(Value)
```

<a id="sym-165528"></a>

## FConsoleVariablesEditorListRow::~FConsoleVariablesEditorListRow

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/List/ConsoleVariablesEditorListRow.h, строка 25 · prototype

```
FConsoleVariablesEditorListRow::~FConsoleVariablesEditorListRow()
```

[Разбор связанной реализации](symbols-0166.md#sym-165480)

<a id="sym-165529"></a>

## FConsoleVariablesEditorListRow::FlushReferences

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/List/ConsoleVariablesEditorListRow.h, строка 27 · prototype

```
void FConsoleVariablesEditorListRow::FlushReferences()
```

[Разбор связанной реализации](symbols-0166.md#sym-165481)

<a id="sym-165530"></a>

## FConsoleVariablesEditorListRow::FConsoleVariablesEditorListRow

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/List/ConsoleVariablesEditorListRow.h, строка 29 · function

```
FConsoleVariablesEditorListRow::FConsoleVariablesEditorListRow(const TWeakPtr<FConsoleVariablesEditorCommandInfo> InCommandInfo,const FString & InPresetValue,const EConsoleVariablesEditorListRowType InRowType,const ECheckBoxState StartingWidgetCheckboxState,const TSharedRef<SConsoleVariablesEditorList> & InListView,const int32 IndexInList,const TWeakPtr<FConsoleVariablesEditorListRow> & InDirectParentRow)
```

AST · строки 29–50

```
33 Инициализирует — : CommandInfo(InCommandInfo) , PresetValue(InPresetValue) , RowType(InRowType) , WidgetCheckedState(StartingWidgetCheckboxState) , ListViewPtr(InListView) , SortOrder(IndexInList) , DirectParentRow(InDirectParentRow)
41 Если (PresetValue.IsEmpty())
43   Если (const auto Variable = CommandInfo.Pin()->GetConsoleVariablePtr())
45     Записывает в PresetValue значение Variable->GetString()
49 Вызывает SetCachedValue(PresetValue)
```

<a id="sym-165531"></a>

## FConsoleVariablesEditorListRow::GetCommandInfo

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/List/ConsoleVariablesEditorListRow.h, строка 52 · prototype

```
TWeakPtr<FConsoleVariablesEditorCommandInfo> FConsoleVariablesEditorListRow::GetCommandInfo() const
```

[Разбор связанной реализации](symbols-0166.md#sym-165482)

<a id="sym-165532"></a>

## FConsoleVariablesEditorListRow::GetRowType

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/List/ConsoleVariablesEditorListRow.h, строка 54 · prototype

```
EConsoleVariablesEditorListRowType FConsoleVariablesEditorListRow::GetRowType() const
```

[Разбор связанной реализации](symbols-0166.md#sym-165483)

<a id="sym-165533"></a>

## FConsoleVariablesEditorListRow::GetChildDepth

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/List/ConsoleVariablesEditorListRow.h, строка 56 · prototype

```
int32 FConsoleVariablesEditorListRow::GetChildDepth() const
```

[Разбор связанной реализации](symbols-0166.md#sym-165484)

<a id="sym-165534"></a>

## FConsoleVariablesEditorListRow::SetChildDepth

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/List/ConsoleVariablesEditorListRow.h, строка 57 · prototype

```
void FConsoleVariablesEditorListRow::SetChildDepth(const int32 InDepth)
```

[Разбор связанной реализации](symbols-0166.md#sym-165485)

<a id="sym-165535"></a>

## FConsoleVariablesEditorListRow::GetSortOrder

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/List/ConsoleVariablesEditorListRow.h, строка 59 · prototype

```
int32 FConsoleVariablesEditorListRow::GetSortOrder() const
```

[Разбор связанной реализации](symbols-0166.md#sym-165486)

<a id="sym-165536"></a>

## FConsoleVariablesEditorListRow::SetSortOrder

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/List/ConsoleVariablesEditorListRow.h, строка 60 · prototype

```
void FConsoleVariablesEditorListRow::SetSortOrder(const int32 InNewOrder)
```

[Разбор связанной реализации](symbols-0166.md#sym-165487)

<a id="sym-165537"></a>

## FConsoleVariablesEditorListRow::GetDirectParentRow

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/List/ConsoleVariablesEditorListRow.h, строка 62 · prototype

```
TWeakPtr<FConsoleVariablesEditorListRow> FConsoleVariablesEditorListRow::GetDirectParentRow() const
```

[Разбор связанной реализации](symbols-0166.md#sym-165488)

<a id="sym-165538"></a>

## FConsoleVariablesEditorListRow::SetDirectParentRow

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/List/ConsoleVariablesEditorListRow.h, строка 63 · prototype

```
void FConsoleVariablesEditorListRow::SetDirectParentRow(const TWeakPtr<FConsoleVariablesEditorListRow> & InDirectParentRow)
```

[Разбор связанной реализации](symbols-0166.md#sym-165489)

<a id="sym-165539"></a>

## FConsoleVariablesEditorListRow::GetChildRows

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/List/ConsoleVariablesEditorListRow.h, строка 66 · prototype

```
const TArray<FConsoleVariablesEditorListRowPtr> & FConsoleVariablesEditorListRow::GetChildRows() const
```

[Разбор связанной реализации](symbols-0166.md#sym-165490)

Комментарий исходника

```
bHasGeneratedChildren must be true to get actual children.
```

<a id="sym-165540"></a>

## FConsoleVariablesEditorListRow::GetChildCount

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/List/ConsoleVariablesEditorListRow.h, строка 68 · prototype

```
int32 FConsoleVariablesEditorListRow::GetChildCount() const
```

[Разбор связанной реализации](symbols-0166.md#sym-165491)

Комментарий исходника

```
bHasGeneratedChildren must be true to get an accurate value.
```

<a id="sym-165541"></a>

## FConsoleVariablesEditorListRow::SetChildRows

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/List/ConsoleVariablesEditorListRow.h, строка 69 · prototype

```
void FConsoleVariablesEditorListRow::SetChildRows(const TArray<FConsoleVariablesEditorListRowPtr> & InChildRows)
```

[Разбор связанной реализации](symbols-0166.md#sym-165492)

Комментарий исходника

```
bHasGeneratedChildren must be true to get an accurate value.
```

<a id="sym-165542"></a>

## FConsoleVariablesEditorListRow::AddToChildRows

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/List/ConsoleVariablesEditorListRow.h, строка 70 · prototype

```
void FConsoleVariablesEditorListRow::AddToChildRows(const FConsoleVariablesEditorListRowPtr & InRow)
```

[Разбор связанной реализации](symbols-0166.md#sym-165493)

<a id="sym-165543"></a>

## FConsoleVariablesEditorListRow::InsertChildRowAtIndex

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/List/ConsoleVariablesEditorListRow.h, строка 71 · prototype

```
void FConsoleVariablesEditorListRow::InsertChildRowAtIndex(const FConsoleVariablesEditorListRowPtr & InRow,const int32 AtIndex=0)
```

[Разбор связанной реализации](symbols-0166.md#sym-165494)

<a id="sym-165544"></a>

## FConsoleVariablesEditorListRow::GetIsTreeViewItemExpanded

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/List/ConsoleVariablesEditorListRow.h, строка 73 · prototype

```
bool FConsoleVariablesEditorListRow::GetIsTreeViewItemExpanded() const
```

[Разбор связанной реализации](symbols-0166.md#sym-165495)

<a id="sym-165545"></a>

## FConsoleVariablesEditorListRow::SetIsTreeViewItemExpanded

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/List/ConsoleVariablesEditorListRow.h, строка 74 · prototype

```
void FConsoleVariablesEditorListRow::SetIsTreeViewItemExpanded(const bool bNewExpanded)
```

[Разбор связанной реализации](symbols-0166.md#sym-165496)

<a id="sym-165546"></a>

## FConsoleVariablesEditorListRow::GetShouldFlashOnScrollIntoView

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/List/ConsoleVariablesEditorListRow.h, строка 76 · prototype

```
bool FConsoleVariablesEditorListRow::GetShouldFlashOnScrollIntoView() const
```

[Разбор связанной реализации](symbols-0166.md#sym-165497)

<a id="sym-165547"></a>

## FConsoleVariablesEditorListRow::SetShouldFlashOnScrollIntoView

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/List/ConsoleVariablesEditorListRow.h, строка 77 · prototype

```
void FConsoleVariablesEditorListRow::SetShouldFlashOnScrollIntoView(const bool bNewShouldFlashOnScrollIntoView)
```

[Разбор связанной реализации](symbols-0166.md#sym-165498)

<a id="sym-165548"></a>

## FConsoleVariablesEditorListRow::RequestFlash

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/List/ConsoleVariablesEditorListRow.h, строка 81 · function

```
void FConsoleVariablesEditorListRow::RequestFlash()
```

Передаёт управление OnFlashRequested.Broadcast без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 81–81

```
81 Вызывает OnFlashRequested.Broadcast()
```

<a id="sym-165549"></a>

## FConsoleVariablesEditorListRow::GetShouldExpandAllChildren

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/List/ConsoleVariablesEditorListRow.h, строка 83 · prototype

```
bool FConsoleVariablesEditorListRow::GetShouldExpandAllChildren() const
```

[Разбор связанной реализации](symbols-0166.md#sym-165499)

<a id="sym-165550"></a>

## FConsoleVariablesEditorListRow::SetShouldExpandAllChildren

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/List/ConsoleVariablesEditorListRow.h, строка 84 · prototype

```
void FConsoleVariablesEditorListRow::SetShouldExpandAllChildren(const bool bNewShouldExpandAllChildren)
```

[Разбор связанной реализации](symbols-0166.md#sym-165500)

<a id="sym-165551"></a>

## FConsoleVariablesEditorListRow::ResetToStartupValueAndSource

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/List/ConsoleVariablesEditorListRow.h, строка 86 · prototype

```
void FConsoleVariablesEditorListRow::ResetToStartupValueAndSource() const
```

[Разбор связанной реализации](symbols-0166.md#sym-165501)

<a id="sym-165552"></a>

## FConsoleVariablesEditorListRow::GetPresetValue

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/List/ConsoleVariablesEditorListRow.h, строка 88 · prototype

```
const FString & FConsoleVariablesEditorListRow::GetPresetValue() const
```

[Разбор связанной реализации](symbols-0166.md#sym-165502)

<a id="sym-165553"></a>

## FConsoleVariablesEditorListRow::SetPresetValue

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/List/ConsoleVariablesEditorListRow.h, строка 89 · prototype

```
void FConsoleVariablesEditorListRow::SetPresetValue(const FString & InPresetValue)
```

[Разбор связанной реализации](symbols-0166.md#sym-165503)

<a id="sym-165554"></a>

## FConsoleVariablesEditorListRow::MatchSearchTokensToSearchTerms

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/List/ConsoleVariablesEditorListRow.h, строка 96 · prototype

```
bool FConsoleVariablesEditorListRow::MatchSearchTokensToSearchTerms(const TArray<FString> InTokens,ESearchCase::Type InSearchCase=ESearchCase::IgnoreCase)
```

[Разбор связанной реализации](symbols-0166.md#sym-165504)

Комментарий исходника

```
Individual members of InTokens will be considered "AnyOf" or "OR" searches. If SearchTerms contains any individual member it will match.
Members will be tested for a space character (" "). If a space is found, a subsearch will be run.
This subsearch will be an "AllOf" or "AND" type search in which all strings, separated by a space, must be found in the search terms.
```

<a id="sym-165555"></a>

## FConsoleVariablesEditorListRow::ExecuteSearchOnChildNodes

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/List/ConsoleVariablesEditorListRow.h, строка 99 · prototype

```
void FConsoleVariablesEditorListRow::ExecuteSearchOnChildNodes(const FString & SearchString) const
```

[Разбор связанной реализации](symbols-0166.md#sym-165506)

Комментарий исходника

```
This overload creates tokens from a string first, then calls ExecuteSearchOnChildNodes(const TArray<FString>& Tokens).
```

<a id="sym-165556"></a>

## FConsoleVariablesEditorListRow::ExecuteSearchOnChildNodes

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/List/ConsoleVariablesEditorListRow.h, строка 100 · prototype

```
void FConsoleVariablesEditorListRow::ExecuteSearchOnChildNodes(const TArray<FString> & Tokens) const
```

[Разбор связанной реализации](symbols-0166.md#sym-165507)

<a id="sym-165557"></a>

## FConsoleVariablesEditorListRow::GetDoesRowPassFilters

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/List/ConsoleVariablesEditorListRow.h, строка 102 · prototype

```
bool FConsoleVariablesEditorListRow::GetDoesRowPassFilters() const
```

[Разбор связанной реализации](symbols-0166.md#sym-165508)

<a id="sym-165558"></a>

## FConsoleVariablesEditorListRow::SetDoesRowPassFilters

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/List/ConsoleVariablesEditorListRow.h, строка 103 · prototype

```
void FConsoleVariablesEditorListRow::SetDoesRowPassFilters(const bool bPass)
```

[Разбор связанной реализации](symbols-0166.md#sym-165509)

<a id="sym-165559"></a>

## FConsoleVariablesEditorListRow::DoesCurrentValueDifferFromPresetValue

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/List/ConsoleVariablesEditorListRow.h, строка 105 · prototype

```
bool FConsoleVariablesEditorListRow::DoesCurrentValueDifferFromPresetValue() const
```

[Разбор связанной реализации](symbols-0166.md#sym-165510)

<a id="sym-165560"></a>

## FConsoleVariablesEditorListRow::SetDoesCurrentValueDifferFromPresetValue

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/List/ConsoleVariablesEditorListRow.h, строка 106 · prototype

```
void FConsoleVariablesEditorListRow::SetDoesCurrentValueDifferFromPresetValue(const bool bNewValue)
```

[Разбор связанной реализации](symbols-0166.md#sym-165511)

<a id="sym-165561"></a>

## FConsoleVariablesEditorListRow::GetIsSelected

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/List/ConsoleVariablesEditorListRow.h, строка 108 · prototype

```
bool FConsoleVariablesEditorListRow::GetIsSelected() const
```

[Разбор связанной реализации](symbols-0166.md#sym-165512)

<a id="sym-165562"></a>

## FConsoleVariablesEditorListRow::SetIsSelected

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/List/ConsoleVariablesEditorListRow.h, строка 109 · prototype

```
void FConsoleVariablesEditorListRow::SetIsSelected(const bool bNewSelected)
```

[Разбор связанной реализации](symbols-0166.md#sym-165513)

<a id="sym-165563"></a>

## FConsoleVariablesEditorListRow::GetWidgetCheckedState

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/List/ConsoleVariablesEditorListRow.h, строка 111 · prototype

```
ECheckBoxState FConsoleVariablesEditorListRow::GetWidgetCheckedState() const
```

[Разбор связанной реализации](symbols-0166.md#sym-165514)

<a id="sym-165564"></a>

## FConsoleVariablesEditorListRow::SetWidgetCheckedState

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/List/ConsoleVariablesEditorListRow.h, строка 112 · prototype

```
void FConsoleVariablesEditorListRow::SetWidgetCheckedState(const ECheckBoxState NewState,const bool bShouldUpdateHierarchyCheckedStates=false)
```

[Разбор связанной реализации](symbols-0166.md#sym-165515)

<a id="sym-165565"></a>

## FConsoleVariablesEditorListRow::IsRowChecked

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/List/ConsoleVariablesEditorListRow.h, строка 114 · prototype

```
bool FConsoleVariablesEditorListRow::IsRowChecked() const
```

[Разбор связанной реализации](symbols-0166.md#sym-165516)

<a id="sym-165566"></a>

## FConsoleVariablesEditorListRow::ShouldBeVisible

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/List/ConsoleVariablesEditorListRow.h, строка 116 · prototype

```
bool FConsoleVariablesEditorListRow::ShouldBeVisible() const
```

[Разбор связанной реализации](symbols-0166.md#sym-165517)

<a id="sym-165567"></a>

## FConsoleVariablesEditorListRow::GetDesiredVisibility

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/List/ConsoleVariablesEditorListRow.h, строка 117 · prototype

```
EVisibility FConsoleVariablesEditorListRow::GetDesiredVisibility() const
```

[Разбор связанной реализации](symbols-0166.md#sym-165518)

<a id="sym-165568"></a>

## FConsoleVariablesEditorListRow::HasVisibleChildren

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/List/ConsoleVariablesEditorListRow.h, строка 119 · function

```
bool FConsoleVariablesEditorListRow::HasVisibleChildren() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 119–122

```
121 Возвращает false
```

<a id="sym-165569"></a>

## FConsoleVariablesEditorListRow::GetListViewPtr

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/List/ConsoleVariablesEditorListRow.h, строка 124 · function

```
TWeakPtr<SConsoleVariablesEditorList> FConsoleVariablesEditorListRow::GetListViewPtr() const
```

AST · строки 124–127

```
126 Возвращает ListViewPtr
```

<a id="sym-165570"></a>

## FConsoleVariablesEditorListRow::GetCachedValue

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/List/ConsoleVariablesEditorListRow.h, строка 129 · prototype

```
const FString & FConsoleVariablesEditorListRow::GetCachedValue() const
```

[Разбор связанной реализации](symbols-0166.md#sym-165519)

<a id="sym-165571"></a>

## FConsoleVariablesEditorListRow::SetCachedValue

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/List/ConsoleVariablesEditorListRow.h, строка 130 · prototype

```
void FConsoleVariablesEditorListRow::SetCachedValue(const FString & CachedValue)
```

[Разбор связанной реализации](symbols-0166.md#sym-165520)

<a id="sym-165572"></a>

## FConsoleVariablesEditorListRow::GetSelectedTreeViewItems

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/List/ConsoleVariablesEditorListRow.h, строка 132 · prototype

```
TArray<FConsoleVariablesEditorListRowPtr> FConsoleVariablesEditorListRow::GetSelectedTreeViewItems() const
```

[Разбор связанной реализации](symbols-0166.md#sym-165521)

<a id="sym-165573"></a>

## FConsoleVariablesEditorListRow::IsGlobalSearch

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/List/ConsoleVariablesEditorListRow.h, строка 135 · prototype

```
bool FConsoleVariablesEditorListRow::IsGlobalSearch() const
```

[Разбор связанной реализации](symbols-0166.md#sym-165523)

Комментарий исходника

```
Return true if the row is being displayed in Global Search mode.
```

<a id="sym-165574"></a>

## FConsoleVariablesEditorListRow::IsInPreset

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/List/ConsoleVariablesEditorListRow.h, строка 138 · prototype

```
bool FConsoleVariablesEditorListRow::IsInPreset() const
```

[Разбор связанной реализации](symbols-0166.md#sym-165524)

Комментарий исходника

```
Return true if the command represented by the row is included in the current preset.
```

<a id="sym-165575"></a>

## FConsoleVariablesEditorListRow::GetRowsAffectedByActions

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/List/ConsoleVariablesEditorListRow.h, строка 145 · prototype

```
TArray<FConsoleVariablesEditorListRowPtr> FConsoleVariablesEditorListRow::GetRowsAffectedByActions()
```

[Разбор связанной реализации](symbols-0166.md#sym-165525)

Комментарий исходника

```
Get an array of all rows that should be affected if an action is performed on this row.
This takes multi-selection into account and imitates the Outliner visibility widget's behavior by only
returning the row itself if the row is outside of the current selection.
```

<a id="sym-165576"></a>

## FConsoleVariablesEditorListRow::OnActionButtonClicked

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/List/ConsoleVariablesEditorListRow.h, строка 147 · prototype

```
FReply FConsoleVariablesEditorListRow::OnActionButtonClicked()
```

[Разбор связанной реализации](symbols-0166.md#sym-165522)

<a id="sym-165577"></a>

## FConsoleVariablesEditorListRow::ResetToPresetValue

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/List/ConsoleVariablesEditorListRow.h, строка 149 · prototype

```
void FConsoleVariablesEditorListRow::ResetToPresetValue()
```

[Разбор связанной реализации](symbols-0166.md#sym-165527)

<a id="sym-165578"></a>

## SConsoleVariablesEditorList::Construct

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/List/SConsoleVariablesEditorList.cpp, строка 46 · function

```
void SConsoleVariablesEditorList::Construct(const FArguments & InArgs,TSharedRef<FConsoleVariablesEditorList> ListModel)
```

AST · строки 46–279

```
48 Записывает в ListModelPtr значение ListModel
51 Записывает в ActiveSortingColumnName значение CustomSortOrderColumnName
52 Записывает в ActiveSortingType значение EColumnSortMode::Ascending
54 Записывает в HeaderRow значение SNew(SHeaderRow) .CanSelectGeneratedColumn(true).Visibility(EVisibility::Visible)
57 Вызывает GenerateHeaderRow()
59 Вызывает SetupFilters()
61 Операция — ChildSlot [ SNew(SVerticalBox) + SVerticalBox::Slot() .VAlign(VAlign_Top) .AutoHeight() .Padding(FMargin(8.f, 0.f, 8.f, 0.f)) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .HAlign(HAlign_Fill) .VAlign(VAlign_Center) .Padding(0.f, 1.f, 0.f, 1.f) [ SAssignNew(ListSearchBoxPtr, SSearchBox) .HintText(LOCTEXT("ConsoleVariablesEditorList_SearchHintText", "Search...")) .ToolTipText(LOCTEXT("ConsoleVariablesEditorList_TooltipText", "Search tracked variables, values, sources or help text")) .OnTextChanged_Raw(this, &SConsoleVariablesEditorList::OnListViewSearchTextChanged) ] // Global Search Button +SHorizontalBox::Slot() .VAlign(VAlign_Center) .HAlign(HAlign_Right) .AutoWidth() .Padding(FMargin(8.f, 0.f, 0.f, 0.f)) [ SNew(SButton) .ContentPadding(FMargin(4, 1.5f)) .VAlign(VAlign_Center) .OnClicked_Lambda([this]() { const FString SearchString = GetSearchStringFromSearchInputField().ToLower().TrimStartAndEnd(); ListSearchBoxPtr->SetText(FText::GetEmpty()); VisibleTreeViewObjects.Empty(); return TryEnterGlobalSearch(SearchString); }) .ToolTipText(LOCTEXT("OpenInGlobalSearchButtonTooltip", "Search All Console Variables")) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .Padding(0, 1, 4, 0) .AutoWidth() [ SNew(SImage) .Image(FConsoleVariablesEditorStyle::Get().GetBrush("ConsoleVariables.GlobalSearch.Small")) ] +SHorizontalBox::Slot() .Padding(4.f, 1.f, 0.f, 0.f) .AutoWidth() [ SNew(STextBlock) .Text(LOCTEXT("GlobalSearchButtonText","Search All")) ] ] ] // Show Options +SHorizontalBox::Slot() .HAlign(HAlign_Right) .VAlign(VAlign_Center) .AutoWidth() .Padding(8.f, 1.f, 0.f, 1.f) [ SAssignNew( ViewOptionsComboButton, SComboButton ) .ContentPadding(4.f) .ToolTipText(LOCTEXT("ShowOptions_Tooltip", "Show options to affect the visibility of items in the Console Variables Editor list")) .ComboButtonStyle( FAppStyle::Get(), "SimpleComboButtonWithIcon" ) // Use the tool bar item style for this button .OnGetMenuContent( this, &SConsoleVariablesEditorList::BuildShowOptionsMenu) .HasDownArrow(false) .ButtonContent() [ SNew(SImage) .ColorAndOpacity(FSlateColor::UseForeground()) .Image( FAppStyle::Get().GetBrush("Icons.Settings") ) ] ] ] +SVerticalBox::Slot() .AutoHeight() .Padding(FMargin(8.f, 4.f, 8.f, 4.f)) [ SAssignNew(GlobalSearchesHBox, SHorizontalBox) .Visibility_Lambda([this]() { const bool bShouldBeVisible = GlobalSearchesContainer.IsValid() && GlobalSearchesContainer->GetChildren()->Num() > 0; return bShouldBeVisible ? EVisibility::SelfHitTestInvisible : EVisibility::Collapsed; }) +SHorizontalBox::Slot() .HAlign(HAlign_Fill) [ SAssignNew(GlobalSearchesContainer, SWrapBox) .InnerSlotPadding(FVector2d(6, 4)) .UseAllottedSize(true) ] +SHorizontalBox::Slot() .HAlign(HAlign_Right) .VAlign(VAlign_Center) .AutoWidth() .Padding(8.f, 1.f, 2.f, 1.f) [ // Remove Button SAssignNew(RemoveGlobalSearchesButtonPtr, SCheckBox) .Padding(0) .ToolTipText( LOCTEXT("RemoveGlobalSearchesButtonTooltip", "Remove all global searches from the console variables editor.")) .Style(&FAppStyle::Get().GetWidgetStyle<FCheckBoxStyle>("ToggleButtonCheckbox")) .ForegroundColor(FSlateColor::UseForeground()) .IsChecked(false) .OnCheckStateChanged_Lambda([this] (ECheckBoxState NewCheckState) { GlobalSearchesContainer->ClearChildren(); CurrentGlobalSearches.Empty(); RebuildListWithListMode(FConsoleVariablesEditorList::EConsoleVariablesEditorListMode::Preset); RemoveGlobalSearchesButtonPtr->SetIsChecked(false); }) [ SNew(SImage) .Visibility(EVisibility::SelfHitTestInvisible) .Image(FAppStyle::Get().GetBrush("Icons.X")) .ColorAndOpacity(FSlateColor::UseForeground()) ] ] ] + SVerticalBox::Slot() [ SNew(SWidgetSwitcher) .WidgetIndex_Lambda([this]() { return DoesTreeViewHaveVisibleChildren() ? 0 : 1; }) + SWidgetSwitcher::Slot() .HAlign(HAlign_Fill) .Padding(0.0f, 2.0f, 0.0f, 2.0f) [ SAssignNew(TreeViewPtr, STreeView<FConsoleVariablesEditorListRowPtr>) .HeaderRow(HeaderRow) .SelectionMode(ESelectionMode::Multi) .OnContextMenuOpening(this, &SConsoleVariablesEditorList::OnTreeViewContextMenuOpening) .OnSelectionChanged_Lambda([this] (const FConsoleVariablesEditorListRowPtr& Row, const ESelectInfo::Type SelectionType) { if(Row.IsValid()) { Row->SetIsSelected(TreeViewPtr->GetSelectedItems().Contains(Row)); } }) .TreeItemsSource(&VisibleTreeViewObjects) .OnGenerateRow_Lambda([this](FConsoleVariablesEditorListRowPtr Row, const TSharedRef<STableViewBase>& OwnerTable) { check(Row.IsValid()); return SNew(SConsoleVariablesEditorListRow, TreeViewPtr.ToSharedRef(), Row) .Visibility_Raw(Row.Get(), &FConsoleVariablesEditorListRow::GetDesiredVisibility); }) .OnGetChildren_Raw(this, &SConsoleVariablesEditorList::OnGetRowChildren) .OnExpansionChanged_Raw(this, &SConsoleVariablesEditorList::OnRowChildExpansionChange, false) .OnSetExpansionRecursive(this, &SConsoleVariablesEditorList::OnRowChildExpansionChange, true) ] // For when no rows exist in view + SWidgetSwitcher::Slot() .HAlign(HAlign_Fill) .Padding(0.0f, 24.0f, 0.0f, 2.0f) [ SAssignNew(EmptyAreaBorder, SBorder) .BorderImage(FStyleDefaults::GetNoBrush()) .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) [ SNew(SRichTextBlock) .DecoratorStyleSet(&FAppStyle::Get()) .AutoWrapText(true) .Justification(ETextJustify::Center) .Text_Lambda([this]() { if (VisibleTreeViewObjects.Num() == 0) { if (TreeViewRootObjects.Num() == 0) { if (GetListModelPtr().Pin()->GetListMode() == FConsoleVariablesEditorList::EConsoleVariablesEditorListMode::GlobalSearch) { // Global Search Empty List (without filter) return LOCTEXT("ConsoleVariablesEditorList_EmptyListGlobalSearch", "No matching console variables found in Unreal Engine.\n\nCheck your search criteria."); } // Preset Empty List (without Filter) return LOCTEXT("ConsoleVariablesEditorList_EmptyListPresetWithoutFilter", "Type in a variable to the console or <RichTextBlock.Bold>Search All</> to add to your list."); } } // Preset Empty List (with filter) return LOCTEXT("ConsoleVariablesEditorList_EmptyListPresetWithFilter", "No matching console variables in your list.\n\nCheck your filter or <RichTextBlock.Bold>Search All</> console variables instead."); }) ] ] ] ]
272 Если (EmptyAreaBorder.IsValid())
274   Вызывает EmptyAreaBorder->SetOnMouseButtonUp( FPointerEventHandler::CreateSP(this, &SConsoleVariablesEditorList::OnEmptyAreaMouseButtonUp))
278 Вызывает EvaluateIfRowsPassFilters()
```

<a id="sym-165579"></a>

## SConsoleVariablesEditorList::Construct::__anon3bf6f2d50102

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/List/SConsoleVariablesEditorList.cpp, строка 94 · function

```
SConsoleVariablesEditorList::Construct::__anon3bf6f2d50102()
```

Лямбда AST · строки 94–99

```
93 Захват лямбды — [this]
95 Объявляет — const FString SearchString = GetSearchStringFromSearchInputField().ToLower().TrimStartAndEnd();
96 Вызывает ListSearchBoxPtr->SetText(FText::GetEmpty())
97 Вызывает VisibleTreeViewObjects.Empty()
98 Возвращает TryEnterGlobalSearch(SearchString)
```

<a id="sym-165580"></a>

## SConsoleVariablesEditorList::Construct::__anon3bf6f2d50202

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/List/SConsoleVariablesEditorList.cpp, строка 150 · function

```
SConsoleVariablesEditorList::Construct::__anon3bf6f2d50202()
```

Лямбда AST · строки 150–155

```
149 Захват лямбды — [this]
151 Объявляет — const bool bShouldBeVisible = GlobalSearchesContainer.IsValid() && GlobalSearchesContainer->GetChildren()->Num() > 0;
154 Возвращает bShouldBeVisible ? EVisibility::SelfHitTestInvisible : EVisibility::Collapsed
```

<a id="sym-165581"></a>

## SConsoleVariablesEditorList::Construct::__anon3bf6f2d50302

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/List/SConsoleVariablesEditorList.cpp, строка 180 · function

```
SConsoleVariablesEditorList::Construct::__anon3bf6f2d50302(ECheckBoxState NewCheckState)
```

Лямбда AST · строки 180–187

```
179 Захват лямбды — [this]
181 Вызывает GlobalSearchesContainer->ClearChildren()
182 Вызывает CurrentGlobalSearches.Empty()
184 Вызывает RebuildListWithListMode(FConsoleVariablesEditorList::EConsoleVariablesEditorListMode::Preset)
186 Вызывает RemoveGlobalSearchesButtonPtr->SetIsChecked(false)
```

<a id="sym-165582"></a>

## SConsoleVariablesEditorList::Construct::__anon3bf6f2d50402

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/List/SConsoleVariablesEditorList.cpp, строка 201 · function

```
SConsoleVariablesEditorList::Construct::__anon3bf6f2d50402()
```

Лямбда AST · строки 201–203

```
200 Захват лямбды — [this]
202 Возвращает DoesTreeViewHaveVisibleChildren() ? 0 : 1
```

<a id="sym-165583"></a>

## SConsoleVariablesEditorList::Construct::__anon3bf6f2d50502

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/List/SConsoleVariablesEditorList.cpp, строка 214 · function

```
SConsoleVariablesEditorList::Construct::__anon3bf6f2d50502(const FConsoleVariablesEditorListRowPtr& Row, const ESelectInfo::Type SelectionType)
```

Лямбда AST · строки 214–219

```
213 Захват лямбды — [this]
215 Если (Row.IsValid())
217   Вызывает Row->SetIsSelected(TreeViewPtr->GetSelectedItems().Contains(Row))
```

<a id="sym-165584"></a>

## SConsoleVariablesEditorList::Construct::__anon3bf6f2d50602

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/List/SConsoleVariablesEditorList.cpp, строка 222 · function

```
SConsoleVariablesEditorList::Construct::__anon3bf6f2d50602(FConsoleVariablesEditorListRowPtr Row, const TSharedRef<STableViewBase>& OwnerTable)
```

Лямбда AST · строки 222–227

```
221 Захват лямбды — [this]
223 Вызывает check(Row.IsValid())
225 Возвращает SNew(SConsoleVariablesEditorListRow, TreeViewPtr.ToSharedRef(), Row) .Visibility_Raw(Row.Get(), &FConsoleVariablesEditorListRow::GetDesiredVisibility)
```

<a id="sym-165585"></a>

## SConsoleVariablesEditorList::Construct::__anon3bf6f2d50702

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/List/SConsoleVariablesEditorList.cpp, строка 248 · function

```
SConsoleVariablesEditorList::Construct::__anon3bf6f2d50702()
```

Лямбда AST · строки 248–266

```
247 Захват лямбды — [this]
249 Если (VisibleTreeViewObjects.Num() == 0)
251   Если (TreeViewRootObjects.Num() == 0)
253     Если (GetListModelPtr().Pin()->GetListMode() == FConsoleVariablesEditorList::EConsoleVariablesEditorListMode::GlobalSearch)
256       Возвращает LOCTEXT("ConsoleVariablesEditorList_EmptyListGlobalSearch", "No matching console variables found in Unreal Engine.\n\nCheck your search criteria.")
260     Возвращает LOCTEXT("ConsoleVariablesEditorList_EmptyListPresetWithoutFilter", "Type in a variable to the console or <RichTextBlock.Bold>Search All</> to add to your list.")
265 Возвращает LOCTEXT("ConsoleVariablesEditorList_EmptyListPresetWithFilter", "No matching console variables in your list.\n\nCheck your filter or <RichTextBlock.Bold>Search All</> console variables instead.")
```

<a id="sym-165586"></a>

## SConsoleVariablesEditorList::~SConsoleVariablesEditorList

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/List/SConsoleVariablesEditorList.cpp, строка 281 · function

```
SConsoleVariablesEditorList::~SConsoleVariablesEditorList()
```

AST · строки 281–301

```
283 Вызывает HeaderRow.Reset()
285 Вызывает ListSearchBoxPtr.Reset()
286 Вызывает ViewOptionsComboButton.Reset()
287 Вызывает GlobalSearchesHBox.Reset()
288 Вызывает GlobalSearchesContainer.Reset()
289 Вызывает CurrentGlobalSearches.Empty()
290 Вызывает RemoveGlobalSearchesButtonPtr.Reset()
291 Вызывает ListBoxContainerPtr.Reset()
293 Вызывает FlushMemory(false)
295 Вызывает ShowFilters.Reset()
296 Вызывает TreeViewPtr.Reset()
297 Вызывает VisibleTreeViewObjects.Reset()
298 Вызывает LastPresetObjects.Reset()
300 Вызывает CachedCommandStates.Empty()
```

<a id="sym-165587"></a>

## SConsoleVariablesEditorList::TryEnterGlobalSearch

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/List/SConsoleVariablesEditorList.cpp, строка 303 · function

```
FReply SConsoleVariablesEditorList::TryEnterGlobalSearch(const FString & SearchString)
```

AST · строки 303–391

```
305 Объявляет — FReply ReturnValue = FReply::Unhandled();
308 Если (SearchString.IsEmpty() && CurrentGlobalSearches.Num() == 0)
310   Вызывает UE_LOGF(LogConsoleVariablesEditor, Verbose, "%s: Global search request is empty. Exiting Global Search.", __FUNCTION__)
315   Если (ListModelPtr.Pin()->GetListMode() == FConsoleVariablesEditorList::EConsoleVariablesEditorListMode::GlobalSearch)
317     Вызывает RebuildListWithListMode(FConsoleVariablesEditorList::EConsoleVariablesEditorListMode::Preset)
320   Возвращает ReturnValue
324 Объявляет — TArray<FString> ExistingButtonStrings;
327 Объявляет — TArray<FString> OutTokens;
328 Вызывает SearchString.ParseIntoArray(OutTokens, TEXT("|"), true)
331 Перебор — for (const TSharedRef<SConsoleVariablesEditorGlobalSearchToggle>& GlobalSearchButton : CurrentGlobalSearches)
333   Объявляет — const FString ButtonText = GlobalSearchButton->GetGlobalSearchText().ToString();
334   Вызывает ExistingButtonStrings.Add(ButtonText)
337   Если (OutTokens.ContainsByPredicate([this, &ButtonText](const FString& Token) { return Token.Equals(ButtonText, ESearchCase::IgnoreCase); }))
342     Вызывает GlobalSearchButton->SetIsButtonChecked(true)
346   Если (GlobalSearchButton->GetIsToggleChecked())
348     Вызывает OutTokens.AddUnique(ButtonText)
352 Объявляет — FConsoleVariablesEditorModule& ConsoleVariablesEditorModule = FConsoleVariablesEditorModule::Get();
354 Объявляет — const bool bFoundMatches = ConsoleVariablesEditorModule.PopulateGlobalSearchAssetWithVariablesMatchingTokens(OutTokens);
357 Перебор — for (const FString& TokenString : OutTokens)
360   Если (!ExistingButtonStrings.Contains(TokenString))
362     Объявляет — TSharedRef<SConsoleVariablesEditorGlobalSearchToggle> NewGlobalSearchButton = SNew(SConsoleVariablesEditorGlobalSearchToggle, FText::FromString(TokenString)) .OnToggleClickedOnce_Lambda([this]() { return TryEnterGlobalSearch(); }) .OnToggleCtrlClicked(this, &SConsoleVariablesEditorList::HandleRemoveGlobalSearchToggleButton) .OnToggleRightButtonClicked(this, &SConsoleVariablesEditorList::HandleRemoveGlobalSearchToggleButton);
371     Вызывает CurrentGlobalSearches.Add(NewGlobalSearchButton)
376 Вызывает RefreshGlobalSearchWidgets()
378 Записывает в ReturnValue значение FReply::Handled()
381 Если (!bFoundMatches)
383   Вызывает UE_LOGF(LogConsoleVariablesEditor, Warning, "%s: Failed to find console variable objects with names containing search string %ls", __FUNCTION__, *SearchString)
388 Вызывает RebuildListWithListMode(FConsoleVariablesEditorList::EConsoleVariablesEditorListMode::GlobalSearch)
390 Возвращает ReturnValue
```

<a id="sym-165588"></a>

## SConsoleVariablesEditorList::TryEnterGlobalSearch::__anon3bf6f2d50802

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/List/SConsoleVariablesEditorList.cpp, строка 338 · function

```
SConsoleVariablesEditorList::TryEnterGlobalSearch::__anon3bf6f2d50802(const FString& Token)
```

Лямбда AST · строки 338–340

```
337 Захват лямбды — [this, &ButtonText]
339 Возвращает Token.Equals(ButtonText, ESearchCase::IgnoreCase)
```

<a id="sym-165589"></a>

## SConsoleVariablesEditorList::TryEnterGlobalSearch::__anon3bf6f2d50902

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/List/SConsoleVariablesEditorList.cpp, строка 365 · function

```
SConsoleVariablesEditorList::TryEnterGlobalSearch::__anon3bf6f2d50902()
```

Лямбда AST · строки 365–367

```
364 Захват лямбды — [this]
366 Возвращает TryEnterGlobalSearch()
```

<a id="sym-165590"></a>

## SConsoleVariablesEditorList::HandleRemoveGlobalSearchToggleButton

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/List/SConsoleVariablesEditorList.cpp, строка 393 · function

```
FReply SConsoleVariablesEditorList::HandleRemoveGlobalSearchToggleButton()
```

AST · строки 393–398

```
395 Вызывает CleanUpGlobalSearchesMarkedForDelete()
396 Вызывает RefreshGlobalSearchWidgets()
397 Возвращает TryEnterGlobalSearch()
```

<a id="sym-165591"></a>

## SConsoleVariablesEditorList::CleanUpGlobalSearchesMarkedForDelete

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/List/SConsoleVariablesEditorList.cpp, строка 400 · function

```
void SConsoleVariablesEditorList::CleanUpGlobalSearchesMarkedForDelete()
```

AST · строки 400–409

```
402 Цикл — for (int32 GlobalSearchItr = CurrentGlobalSearches.Num() - 1; GlobalSearchItr >= 0; GlobalSearchItr--)
404   Если (CurrentGlobalSearches[GlobalSearchItr]->GetIsMarkedForDelete())
406     Вызывает CurrentGlobalSearches.RemoveAt(GlobalSearchItr)
```

<a id="sym-165592"></a>

## SConsoleVariablesEditorList::RefreshGlobalSearchWidgets

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/List/SConsoleVariablesEditorList.cpp, строка 411 · function

```
void SConsoleVariablesEditorList::RefreshGlobalSearchWidgets()
```

AST · строки 411–422

```
413 Вызывает GlobalSearchesContainer->ClearChildren()
415 Перебор — for (const TSharedRef<SConsoleVariablesEditorGlobalSearchToggle>& GlobalSearchButton : CurrentGlobalSearches)
417   Операция — GlobalSearchesContainer->AddSlot() [ GlobalSearchButton ]
```

<a id="sym-165593"></a>

## SConsoleVariablesEditorList::RebuildListWithListMode

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/List/SConsoleVariablesEditorList.cpp, строка 424 · function

```
void SConsoleVariablesEditorList::RebuildListWithListMode(FConsoleVariablesEditorList::EConsoleVariablesEditorListMode NewListMode,const FString & InConsoleCommandToScrollTo,bool bShouldCacheValues)
```

AST · строки 424–475

```
427 Если (bShouldCacheValues)
429   Вызывает CacheCurrentListItemData()
433 Если (GetListModelPtr().Pin()->GetListMode() == FConsoleVariablesEditorList::EConsoleVariablesEditorListMode::Preset && NewListMode != FConsoleVariablesEditorList::EConsoleVariablesEditorListMode::Preset)
436   Записывает в LastPresetObjects значение TreeViewRootObjects
439 Вызывает GetListModelPtr().Pin()->SetListMode(NewListMode)
442 Вызывает GenerateTreeView(bShouldCacheValues)
444 Если (bShouldCacheValues)
446   Вызывает RestorePreviousListItemData()
448 Иначе
451   Вызывает CachedCommandStates.Empty()
454 Вызывает RefreshList()
456 Если (!InConsoleCommandToScrollTo.IsEmpty())
458   Объявляет — FConsoleVariablesEditorListRowPtr ScrollToItem = nullptr;
460   Перебор — for (const FConsoleVariablesEditorListRowPtr& Item : TreeViewRootObjects)
462     Если (Item->GetCommandInfo().Pin()->Command.Equals(InConsoleCommandToScrollTo, ESearchCase::IgnoreCase))
464       Записывает в ScrollToItem значение Item
465       Выходит из ближайшего цикла или switch — break;
469   Если (ScrollToItem.IsValid())
471     Вызывает ScrollToItem->SetShouldFlashOnScrollIntoView(true)
472     Вызывает TreeViewPtr->RequestScrollIntoView(ScrollToItem)
```

<a id="sym-165594"></a>

## SConsoleVariablesEditorList::RefreshList

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/List/SConsoleVariablesEditorList.cpp, строка 477 · function

```
void SConsoleVariablesEditorList::RefreshList()
```

AST · строки 477–496

```
479 Если (TreeViewRootObjects.Num() > 0)
482   Вызывает ExecuteListViewSearchOnAllRows(GetSearchStringFromSearchInputField(), false)
485   Объявляет — const FName& SortingName = GetActiveSortingColumnName();
486   Вызывает ExecuteSort(SortingName, GetSortModeForColumn(SortingName), false)
489   Вызывает EvaluateIfRowsPassFilters(false)
492   Вызывает OnListItemCheckBoxStateChange(ECheckBoxState::Undetermined)
495 Вызывает FindVisibleObjectsAndRequestTreeRefresh()
```

<a id="sym-165595"></a>

## SConsoleVariablesEditorList::GetSelectedTreeViewItems

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/List/SConsoleVariablesEditorList.cpp, строка 498 · function

```
TArray<FConsoleVariablesEditorListRowPtr> SConsoleVariablesEditorList::GetSelectedTreeViewItems() const
```

Возвращает результат TreeViewPtr->GetSelectedItems без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 498–501

```
500 Возвращает TreeViewPtr->GetSelectedItems()
```

<a id="sym-165596"></a>

## SConsoleVariablesEditorList::GetTreeViewItems

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/List/SConsoleVariablesEditorList.cpp, строка 503 · function

```
TArray<FConsoleVariablesEditorListRowPtr> SConsoleVariablesEditorList::GetTreeViewItems() const
```

AST · строки 503–506

```
505 Возвращает TreeViewRootObjects
```

<a id="sym-165597"></a>

## SConsoleVariablesEditorList::SetTreeViewItems

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/List/SConsoleVariablesEditorList.cpp, строка 508 · function

```
void SConsoleVariablesEditorList::SetTreeViewItems(const TArray<FConsoleVariablesEditorListRowPtr> & InItems)
```

AST · строки 508–513

```
510 Записывает в TreeViewRootObjects значение InItems
512 Вызывает TreeViewPtr->RequestListRefresh()
```

<a id="sym-165598"></a>

## SConsoleVariablesEditorList::UpdatePresetValuesForSave

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/List/SConsoleVariablesEditorList.cpp, строка 515 · function

```
void SConsoleVariablesEditorList::UpdatePresetValuesForSave(const TObjectPtr<UConsoleVariablesAsset> InAsset) const
```

AST · строки 515–538

```
517 Объявляет — TArray<FConsoleVariablesEditorAssetSaveData> NewSavedCommands;
519 Объявляет — const TArray<FConsoleVariablesEditorListRowPtr>& Items = ListModelPtr.IsValid() && ListModelPtr.Pin()->GetListMode() == FConsoleVariablesEditorList::EConsoleVariablesEditorListMode::Preset ? TreeViewRootObjects : LastPresetObjects;
523 Перебор — for (const FConsoleVariablesEditorListRowPtr& Item : Items)
525   Если (const TWeakPtr<FConsoleVariablesEditorCommandInfo> CommandInfo = Item->GetCommandInfo(); CommandInfo.IsValid())
527     Вызывает NewSavedCommands.Add( { CommandInfo.Pin()->Command, Item->GetCachedValue(), Item->GetWidgetCheckedState() } )
537 Вызывает InAsset->ReplaceSavedCommands(NewSavedCommands)
```

<a id="sym-165599"></a>

## SConsoleVariablesEditorList::UpdateCachedValue

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/List/SConsoleVariablesEditorList.cpp, строка 540 · function

```
void SConsoleVariablesEditorList::UpdateCachedValue(const FString & InCommand,const FString & InValue)
```

AST · строки 540–554

```
542 Объявляет — const TArray<FConsoleVariablesEditorListRowPtr>& Items = ListModelPtr.IsValid() && ListModelPtr.Pin()->GetListMode() == FConsoleVariablesEditorList::EConsoleVariablesEditorListMode::Preset ? TreeViewRootObjects : LastPresetObjects;
545 Объявляет — const FConsoleVariablesEditorListRowPtr* Item = Algo::FindByPredicate(Items, [InCommand](const FConsoleVariablesEditorListRowPtr& Item) { TSharedPtr<FConsoleVariablesEditorCommandInfo> CommandInfo = Item->GetCommandInfo().Pin(); return CommandInfo ? CommandInfo->Command == InCommand : false; });
550 Если (Item && (*Item)->IsRowChecked())
552   Вызывает (*Item)->SetCachedValue(InValue)
```

<a id="sym-165600"></a>

## SConsoleVariablesEditorList::UpdateCachedValue::__anon3bf6f2d50a02

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/List/SConsoleVariablesEditorList.cpp, строка 546 · function

```
SConsoleVariablesEditorList::UpdateCachedValue::__anon3bf6f2d50a02(const FConsoleVariablesEditorListRowPtr& Item)
```

Лямбда AST · строки 546–549

```
545 Захват лямбды — [InCommand]
547 Объявляет — TSharedPtr<FConsoleVariablesEditorCommandInfo> CommandInfo = Item->GetCommandInfo().Pin();
548 Возвращает CommandInfo ? CommandInfo->Command == InCommand : false
```

<a id="sym-165601"></a>

## SConsoleVariablesEditorList::GetSearchStringFromSearchInputField

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/List/SConsoleVariablesEditorList.cpp, строка 556 · function

```
FString SConsoleVariablesEditorList::GetSearchStringFromSearchInputField() const
```

AST · строки 556–561

```
558 Возвращает ensureAlwaysMsgf(ListSearchBoxPtr.IsValid(), TEXT("%hs: ListSearchBoxPtr is not valid. Check to make sure it was created."), __FUNCTION__) ? ListSearchBoxPtr->GetText().ToString() : ""
```

<a id="sym-165602"></a>

## SConsoleVariablesEditorList::SetSearchStringInSearchInputField

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/List/SConsoleVariablesEditorList.cpp, строка 563 · function

```
void SConsoleVariablesEditorList::SetSearchStringInSearchInputField(const FString InSearchString) const
```

AST · строки 563–570

```
565 Если (ensureAlwaysMsgf(ListSearchBoxPtr.IsValid(), TEXT("%hs: ListSearchBoxPtr is not valid. Check to make sure it was created."), __FUNCTION__))
568   Вызывает ListSearchBoxPtr->SetText(FText::FromString(InSearchString))
```

<a id="sym-165603"></a>

## SConsoleVariablesEditorList::ExecuteListViewSearchOnAllRows

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/List/SConsoleVariablesEditorList.cpp, строка 572 · function

```
void SConsoleVariablesEditorList::ExecuteListViewSearchOnAllRows(const FString & SearchString,const bool bShouldRefreshAfterward)
```

AST · строки 572–598

```
575 Объявляет — TArray<FString> Tokens;
578 Вызывает SearchString.ParseIntoArray(Tokens, TEXT("|"), true)
580 Перебор — for (const TSharedPtr<FConsoleVariablesEditorListRow>& ChildRow : TreeViewRootObjects)
582   Если (!ensure(ChildRow.IsValid()))
584     Переходит к следующей итерации — continue;
587   Объявляет — const bool bGroupMatch = ChildRow->MatchSearchTokensToSearchTerms(Tokens);
591   Вызывает ChildRow->ExecuteSearchOnChildNodes(bGroupMatch ? "" : SearchString)
594 Если (bShouldRefreshAfterward)
596   Вызывает FindVisibleObjectsAndRequestTreeRefresh()
```

<a id="sym-165604"></a>

## SConsoleVariablesEditorList::DoesTreeViewHaveVisibleChildren

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/List/SConsoleVariablesEditorList.cpp, строка 600 · function

```
bool SConsoleVariablesEditorList::DoesTreeViewHaveVisibleChildren() const
```

AST · строки 600–616

```
602 Если (TreeViewPtr.IsValid())
604   Перебор — for (const TSharedPtr<FConsoleVariablesEditorListRow>& Header : TreeViewRootObjects)
606     Объявляет — const EVisibility HeaderVisibility = Header->GetDesiredVisibility();
608     Если (HeaderVisibility != EVisibility::Hidden && HeaderVisibility != EVisibility::Collapsed)
610       Возвращает true
615 Возвращает false
```

<a id="sym-165605"></a>

## SConsoleVariablesEditorList::SetTreeViewItemExpanded

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/List/SConsoleVariablesEditorList.cpp, строка 618 · function

```
void SConsoleVariablesEditorList::SetTreeViewItemExpanded(const TSharedPtr<FConsoleVariablesEditorListRow> & RowToExpand,const bool bNewExpansion) const
```

AST · строки 618–624

```
620 Если (TreeViewPtr.IsValid())
622   Вызывает TreeViewPtr->SetItemExpansion(RowToExpand, bNewExpansion)
```

<a id="sym-165606"></a>

## SConsoleVariablesEditorList::SetAllListViewItemsCheckState

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/List/SConsoleVariablesEditorList.cpp, строка 626 · function

```
void SConsoleVariablesEditorList::SetAllListViewItemsCheckState(const ECheckBoxState InNewState)
```

AST · строки 626–632

```
628 Перебор — for (const TSharedPtr<FConsoleVariablesEditorListRow>& Row : TreeViewRootObjects)
630   Вызывает Row->SetWidgetCheckedState(InNewState)
```

<a id="sym-165607"></a>

## SConsoleVariablesEditorList::DoesListHaveCheckedMembers

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/List/SConsoleVariablesEditorList.cpp, строка 634 · function

```
bool SConsoleVariablesEditorList::DoesListHaveCheckedMembers() const
```

AST · строки 634–647

```
636 Перебор — for (const TSharedPtr<FConsoleVariablesEditorListRow>& Row : TreeViewRootObjects)
638   Если (Row->GetCommandInfo().Pin()->ObjectType == FConsoleVariablesEditorCommandInfo::EConsoleObjectType::Variable && Row->GetWidgetCheckedState() == ECheckBoxState::Checked)
642     Возвращает true
646 Возвращает false
```

<a id="sym-165608"></a>

## SConsoleVariablesEditorList::DoesListHaveUncheckedMembers

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/List/SConsoleVariablesEditorList.cpp, строка 649 · function

```
bool SConsoleVariablesEditorList::DoesListHaveUncheckedMembers() const
```

AST · строки 649–662

```
651 Перебор — for (const TSharedPtr<FConsoleVariablesEditorListRow>& Row : TreeViewRootObjects)
653   Если (Row->GetCommandInfo().Pin()->ObjectType == FConsoleVariablesEditorCommandInfo::EConsoleObjectType::Variable && Row->GetWidgetCheckedState() == ECheckBoxState::Unchecked)
657     Возвращает true
661 Возвращает false
```

<a id="sym-165609"></a>

## SConsoleVariablesEditorList::OnListItemCheckBoxStateChange

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/List/SConsoleVariablesEditorList.cpp, строка 664 · function

```
void SConsoleVariablesEditorList::OnListItemCheckBoxStateChange(const ECheckBoxState InNewState)
```

AST · строки 664–677

```
666 Записывает в HeaderCheckBoxState значение ECheckBoxState::Checked
668 Если (DoesListHaveUncheckedMembers())
670   Записывает в HeaderCheckBoxState значение ECheckBoxState::Unchecked
672   Если (DoesListHaveCheckedMembers())
674     Записывает в HeaderCheckBoxState значение ECheckBoxState::Undetermined
```

<a id="sym-165610"></a>

## SConsoleVariablesEditorList::ToggleFilterActive

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/List/SConsoleVariablesEditorList.cpp, строка 679 · function

```
void SConsoleVariablesEditorList::ToggleFilterActive(const FString & FilterName)
```

AST · строки 679–693

```
681 Если (const TSharedRef<IConsoleVariablesEditorListFilter>* Match = Algo::FindByPredicate(ShowFilters, [&FilterName](TSharedRef<IConsoleVariablesEditorListFilter> Comparator) { return Comparator->GetFilterName().Equals(FilterName); }))
688   Объявляет — const TSharedRef<IConsoleVariablesEditorListFilter> Filter = *Match;
689   Вызывает Filter->ToggleFilterActive()
691   Вызывает EvaluateIfRowsPassFilters()
```

<a id="sym-165611"></a>

## SConsoleVariablesEditorList::ToggleFilterActive::__anon3bf6f2d50b02

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/List/SConsoleVariablesEditorList.cpp, строка 684 · function

```
SConsoleVariablesEditorList::ToggleFilterActive::__anon3bf6f2d50b02(TSharedRef<IConsoleVariablesEditorListFilter> Comparator)
```

Лямбда AST · строки 684–686

```
683 Захват лямбды — [&FilterName]
685 Возвращает Comparator->GetFilterName().Equals(FilterName)
```

<a id="sym-165612"></a>

## SConsoleVariablesEditorList::EvaluateIfRowsPassFilters

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/List/SConsoleVariablesEditorList.cpp, строка 695 · function

```
void SConsoleVariablesEditorList::EvaluateIfRowsPassFilters(const bool bShouldRefreshAfterward)
```

AST · строки 695–745

```
699 Объявляет — TSet<TSharedRef<IConsoleVariablesEditorListFilter>> MatchAnyOfFilters;
700 Объявляет — TSet<TSharedRef<IConsoleVariablesEditorListFilter>> MatchAllOfFilters;
702 Перебор — for (const TSharedRef<IConsoleVariablesEditorListFilter>& Filter : ShowFilters)
704   Если (Filter->GetFilterMatchType() == IConsoleVariablesEditorListFilter::EConsoleVariablesEditorListFilterMatchType::MatchAll)
707     Вызывает MatchAllOfFilters.Add(Filter)
709   Иначе
711     Вызывает MatchAnyOfFilters.Add(Filter)
715 Перебор — for (const FConsoleVariablesEditorListRowPtr& Row : TreeViewRootObjects)
717   Если (Row.IsValid() && Row->GetRowType() == FConsoleVariablesEditorListRow::SingleCommand)
721     Объявляет — auto AnyOfProjection = [&Row](const TSharedRef<IConsoleVariablesEditorListFilter>& Filter) { return Filter->GetIsFilterActive() && Filter->DoesItemPassFilter(Row); };
729     Объявляет — auto AllOfProjection = [&Row](const TSharedRef<IConsoleVariablesEditorListFilter>& Filter) { return !Filter->GetIsFilterActive() || Filter->DoesItemPassFilter(Row); };
734     Объявляет — const bool bPassesAnyOf = Algo::AnyOf(MatchAnyOfFilters, AnyOfProjection);
735     Объявляет — const bool bPassesAllOf = Algo::AllOf(MatchAllOfFilters, AllOfProjection);
737     Вызывает Row->SetDoesRowPassFilters(bPassesAnyOf && bPassesAllOf)
741 Если (bShouldRefreshAfterward)
743   Вызывает FindVisibleObjectsAndRequestTreeRefresh()
```

<a id="sym-165613"></a>

## SConsoleVariablesEditorList::EvaluateIfRowsPassFilters::__anon3bf6f2d50c02

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/List/SConsoleVariablesEditorList.cpp, строка 722 · function

```
SConsoleVariablesEditorList::EvaluateIfRowsPassFilters::__anon3bf6f2d50c02(const TSharedRef<IConsoleVariablesEditorListFilter>& Filter)
```

Лямбда AST · строки 722–724

```
721 Захват лямбды — [&Row]
723 Возвращает Filter->GetIsFilterActive() && Filter->DoesItemPassFilter(Row)
```

<a id="sym-165614"></a>

## SConsoleVariablesEditorList::EvaluateIfRowsPassFilters::__anon3bf6f2d50d02

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/List/SConsoleVariablesEditorList.cpp, строка 730 · function

```
SConsoleVariablesEditorList::EvaluateIfRowsPassFilters::__anon3bf6f2d50d02(const TSharedRef<IConsoleVariablesEditorListFilter>& Filter)
```

Лямбда AST · строки 730–732

```
729 Захват лямбды — [&Row]
731 Возвращает !Filter->GetIsFilterActive() || Filter->DoesItemPassFilter(Row)
```

<a id="sym-165615"></a>

## SConsoleVariablesEditorList::GetSortModeForColumn

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/List/SConsoleVariablesEditorList.cpp, строка 747 · function

```
EColumnSortMode::Type SConsoleVariablesEditorList::GetSortModeForColumn(FName InColumnName) const
```

AST · строки 747–757

```
749 Объявляет — EColumnSortMode::Type ColumnSortMode = EColumnSortMode::None;
751 Если (GetActiveSortingColumnName().IsEqual(InColumnName))
753   Записывает в ColumnSortMode значение ActiveSortingType
756 Возвращает ColumnSortMode
```

<a id="sym-165616"></a>

## SConsoleVariablesEditorList::OnSortColumnCalled

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/List/SConsoleVariablesEditorList.cpp, строка 759 · function

```
void SConsoleVariablesEditorList::OnSortColumnCalled(EColumnSortPriority::Type Priority,const FName & ColumnName,EColumnSortMode::Type SortMode)
```

AST · строки 759–762

```
761 Вызывает ExecuteSort(ColumnName, CycleSortMode(ColumnName))
```

<a id="sym-165617"></a>

## SConsoleVariablesEditorList::CycleSortMode

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/List/SConsoleVariablesEditorList.cpp, строка 764 · function

```
EColumnSortMode::Type SConsoleVariablesEditorList::CycleSortMode(const FName & InColumnName)
```

AST · строки 764–780

```
767 Если (InColumnName.IsEqual(CustomSortOrderColumnName))
769   Записывает в ActiveSortingType значение EColumnSortMode::Ascending
771 Иначе
773   Объявляет — const EColumnSortMode::Type PreviousColumnSortMode = GetSortModeForColumn(InColumnName);
774   Записывает в ActiveSortingType значение PreviousColumnSortMode == EColumnSortMode::Ascending ? EColumnSortMode::Descending : EColumnSortMode::Ascending
778 Записывает в ActiveSortingColumnName значение InColumnName
779 Возвращает ActiveSortingType
```

<a id="sym-165618"></a>

## SConsoleVariablesEditorList::ExecuteSort

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/List/SConsoleVariablesEditorList.cpp, строка 782 · function

```
void SConsoleVariablesEditorList::ExecuteSort(const FName & InColumnName,const EColumnSortMode::Type InColumnSortMode,const bool bShouldRefreshAfterward)
```

AST · строки 782–804

```
785 Если (InColumnName.IsEqual(CustomSortOrderColumnName))
787   Вызывает TreeViewRootObjects.StableSort(SortByOrderAscending)
789 Если (InColumnName.IsEqual(SourceColumnName))
791   Вызывает TreeViewRootObjects.StableSort( InColumnSortMode == EColumnSortMode::Ascending ? SortBySourceAscending : SortBySourceDescending)
794 Если (InColumnName.IsEqual(VariableNameColumnName))
796   Вызывает TreeViewRootObjects.StableSort( InColumnSortMode == EColumnSortMode::Ascending ? SortByVariableNameAscending : SortByVariableNameDescending)
800 Если (bShouldRefreshAfterward)
802   Вызывает FindVisibleObjectsAndRequestTreeRefresh()
```

<a id="sym-165619"></a>

## SConsoleVariablesEditorList::SetSortOrder

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/List/SConsoleVariablesEditorList.cpp, строка 806 · function

```
void SConsoleVariablesEditorList::SetSortOrder(const bool bShouldRefreshAfterward)
```

AST · строки 806–815

```
808 Цикл — for (int32 RowItr = 0; RowItr < TreeViewRootObjects.Num(); RowItr++)
810   Объявляет — const TSharedPtr<FConsoleVariablesEditorListRow>& ChildRow = TreeViewRootObjects[RowItr];
811   Вызывает ChildRow->SetSortOrder(RowItr)
814 Вызывает ExecuteSort(CustomSortOrderColumnName, CycleSortMode(CustomSortOrderColumnName), bShouldRefreshAfterward)
```

<a id="sym-165620"></a>

## SConsoleVariablesEditorList::GenerateHeaderRow

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/List/SConsoleVariablesEditorList.cpp, строка 817 · function

```
TSharedPtr<SHeaderRow> SConsoleVariablesEditorList::GenerateHeaderRow()
```

AST · строки 817–916

```
819 Вызывает check(HeaderRow)
820 Вызывает HeaderRow->ClearColumns()
822 Вызывает HeaderRow->AddColumn( SHeaderRow::Column(CustomSortOrderColumnName) .DefaultLabel(FText::FromString("#")) .ToolTipText(LOCTEXT("ClickToSort","Click to sort")) .HAlignHeader(EHorizontalAlignment::HAlign_Center) .FillWidth(0.4f) .ShouldGenerateWidget(true) .SortMode_Raw(this, &SConsoleVariablesEditorList::GetSortModeForColumn, CustomSortOrderColumnName) .OnSort_Raw(this, &SConsoleVariablesEditorList::OnSortColumnCalled) )
833 Вызывает HeaderRow->AddColumn( SHeaderRow::Column(CheckBoxColumnName) .DefaultLabel(LOCTEXT("ConsoleVariablesEditorList_ConsoleVariableCheckboxHeaderText", "Checkbox")) .HAlignHeader(EHorizontalAlignment::HAlign_Center) .FixedWidth(25.f) .ShouldGenerateWidget(true) .HeaderContent() [ SNew(SCheckBox) .IsChecked_Lambda([this]() { return HeaderCheckBoxState; }) .OnCheckStateChanged_Lambda([this] (const ECheckBoxState NewState) { HeaderCheckBoxState = NewState; for (const FConsoleVariablesEditorListRowPtr& Object : TreeViewRootObjects) { if (Object->GetCommandInfo().Pin()->ObjectType == FConsoleVariablesEditorCommandInfo::EConsoleObjectType::Variable) { Object->SetWidgetCheckedState(NewState); if (NewState == ECheckBoxState::Unchecked) { Object->ResetToStartupValueAndSource(); } else if (NewState == ECheckBoxState::Checked) { Object->ResetToPresetValue(); } } } }) ] )
870 Вызывает HeaderRow->AddColumn( SHeaderRow::Column(VariableNameColumnName) .DefaultLabel(LOCTEXT("ConsoleVariablesEditorList_ConsoleVariableNameHeaderText", "Console Variable Name")) .ToolTipText(LOCTEXT("ClickToSort","Click to sort")) .HAlignHeader(EHorizontalAlignment::HAlign_Left) .FillWidth(1.7f) .ShouldGenerateWidget(true) .SortMode_Raw(this, &SConsoleVariablesEditorList::GetSortModeForColumn, VariableNameColumnName) .OnSort_Raw(this, &SConsoleVariablesEditorList::OnSortColumnCalled) )
881 Вызывает HeaderRow->AddColumn( SHeaderRow::Column(ValueColumnName) .DefaultLabel(LOCTEXT("ConsoleVariablesEditorList_ConsoleVariableValueHeaderText", "Value")) .HAlignHeader(EHorizontalAlignment::HAlign_Left) .ShouldGenerateWidget(true) .FillWidth(0.8f) )
889 Вызывает HeaderRow->AddColumn( SHeaderRow::Column(SourceColumnName) .DefaultLabel(LOCTEXT("ConsoleVariablesEditorList_SourceHeaderText", "Source")) .ToolTipText(LOCTEXT("ClickToSort","Click to sort")) .HAlignHeader(EHorizontalAlignment::HAlign_Left) .SortMode_Raw(this, &SConsoleVariablesEditorList::GetSortModeForColumn, SourceColumnName) .OnSort_Raw(this, &SConsoleVariablesEditorList::OnSortColumnCalled) )
898 Вызывает HeaderRow->AddColumn( SHeaderRow::Column(ActionButtonColumnName) .DefaultLabel(LOCTEXT("ConsoleVariablesEditorList_ConsoleVariableActionButtonHeaderText", "Action")) .HAlignHeader(EHorizontalAlignment::HAlign_Center) .FixedWidth(25.f) .ShouldGenerateWidget(true) .HeaderContent() [ SNew(SScaleBox) [ SNew(SImage) .Image(this, &SConsoleVariablesEditorList::GetActionColumnImage) .ColorAndOpacity(FSlateColor::UseForeground()) ] ] )
915 Возвращает HeaderRow
```

<a id="sym-165621"></a>

## SConsoleVariablesEditorList::GenerateHeaderRow::__anon3bf6f2d50e02

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/List/SConsoleVariablesEditorList.cpp, строка 843 · function

```
SConsoleVariablesEditorList::GenerateHeaderRow::__anon3bf6f2d50e02()
```

Лямбда AST · строки 843–845

```
842 Захват лямбды — [this]
844 Возвращает HeaderCheckBoxState
```

<a id="sym-165622"></a>

## SConsoleVariablesEditorList::GenerateHeaderRow::__anon3bf6f2d50f02

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/List/SConsoleVariablesEditorList.cpp, строка 847 · function

```
SConsoleVariablesEditorList::GenerateHeaderRow::__anon3bf6f2d50f02(const ECheckBoxState NewState)
```

Лямбда AST · строки 847–866

```
846 Захват лямбды — [this]
848 Записывает в HeaderCheckBoxState значение NewState
850 Перебор — for (const FConsoleVariablesEditorListRowPtr& Object : TreeViewRootObjects)
852   Если (Object->GetCommandInfo().Pin()->ObjectType == FConsoleVariablesEditorCommandInfo::EConsoleObjectType::Variable)
855     Вызывает Object->SetWidgetCheckedState(NewState)
856     Если (NewState == ECheckBoxState::Unchecked)
858       Вызывает Object->ResetToStartupValueAndSource()
860     Иначе
860       Если (NewState == ECheckBoxState::Checked)
862         Вызывает Object->ResetToPresetValue()
```

<a id="sym-165623"></a>

## SConsoleVariablesEditorList::SetupFilters

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/List/SConsoleVariablesEditorList.cpp, строка 918 · function

```
void SConsoleVariablesEditorList::SetupFilters()
```

AST · строки 918–952

```
920 Объявляет — TArray<EConsoleVariableFlags> SourceFilterTypes = { ECVF_SetByConstructor, ECVF_SetByScalability, ECVF_SetByGameSetting, ECVF_SetByProjectSetting, ECVF_SetBySystemSettingsIni, ECVF_SetByDeviceProfile, ECVF_SetByGameOverride, ECVF_SetByConsoleVariablesIni, ECVF_SetByCommandline, ECVF_SetByCode, ECVF_SetByConsole, ECVF_SetByPreview };
936 Перебор — for (const EConsoleVariableFlags Type : SourceFilterTypes)
938   Вызывает ShowFilters.Add(MakeShared<FConsoleVariablesEditorListFilter_Source>(Type))
942 Вызывает ShowFilters.Add(MakeShared<ConsoleVariablesEditorListFilter_ShowOnlyModifiedVariables>())
945 Вызывает ShowFilters.Add(MakeShared<ConsoleVariablesEditorListFilter_SetInSession>())
948 Вызывает ShowFilters.Add(MakeShared<ConsoleVariablesEditorListFilter_ShowOnlyVariables>())
951 Вызывает ShowFilters.Add(MakeShared<ConsoleVariablesEditorListFilter_ShowOnlyCommands>())
```

<a id="sym-165624"></a>

## SConsoleVariablesEditorList::BuildShowOptionsMenu

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/List/SConsoleVariablesEditorList.cpp, строка 954 · function

```
TSharedRef<SWidget> SConsoleVariablesEditorList::BuildShowOptionsMenu()
```

AST · строки 954–1039

```
956 Объявляет — FMenuBuilder ShowOptionsMenuBuilder = FMenuBuilder(true, nullptr);
958 Вызывает ShowOptionsMenuBuilder.BeginSection("", LOCTEXT("ShowOptions_ShowSectionHeading", "Show"))
961 Объявляет — auto AddFiltersLambda = [this, &ShowOptionsMenuBuilder](const TSharedRef<IConsoleVariablesEditorListFilter>& InFilter) { const FString& FilterName = InFilter->GetFilterName(); ShowOptionsMenuBuilder.AddMenuEntry( InFilter->GetFilterButtonLabel(), InFilter->GetFilterButtonToolTip(), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda( [this, FilterName]() { ToggleFilterActive(FilterName); } ), FCanExecuteAction(), FIsActionChecked::CreateSP( InFilter, &IConsoleVariablesEditorListFilter::GetIsFilterActive ) ), NAME_None, EUserInterfaceActionType::ToggleButton ); };
984 Перебор — for (const TSharedRef<IConsoleVariablesEditorListFilter>& Filter : ShowFilters)
986   Вызывает AddFiltersLambda(Filter)
989 Вызывает ShowOptionsMenuBuilder.EndSection()
991 Вызывает ShowOptionsMenuBuilder.BeginSection("", LOCTEXT("ShowOptions_SortSectionHeading", "Sort"))
993 Вызывает ShowOptionsMenuBuilder.AddMenuEntry( LOCTEXT("SetSortOrder", "Set Sort Order"), LOCTEXT("ConsoleVariablesEditorList_SetSortOrder_Tooltip", "Makes the current order of the variables list the saved order."), FSlateIcon(), FUIAction(FExecuteAction::CreateRaw(this, &SConsoleVariablesEditorList::SetSortOrder, true)), NAME_None, EUserInterfaceActionType::Button )
1002 Вызывает ShowOptionsMenuBuilder.EndSection()
1004 Вызывает ShowOptionsMenuBuilder.BeginSection("", LOCTEXT("ShowOptions_OptionsSectionHeading", "Options"))
1006 Вызывает ShowOptionsMenuBuilder.AddMenuEntry( LOCTEXT("TrackAllVariableChanges", "Track All Variable Changes"), LOCTEXT("ConsoleVariablesEditorList_TrackAllVariableChanges_Tooltip", "When variables are changed outside the Console Variables Editor, this option will add the variables to the current preset. Does not apply to console commands like 'r.SetNearClipPlane' or 'stat fps'."), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([]() { if (UConsoleVariablesEditorProjectSettings* ProjectSettingsPtr = GetMutableDefault<UConsoleVariablesEditorProjectSettings>()) { ProjectSettingsPtr->bAddAllChangedConsoleVariablesToCurrentPreset = !ProjectSettingsPtr->bAddAllChangedConsoleVariablesToCurrentPreset; } }), FCanExecuteAction(), FIsActionChecked::CreateLambda( []() { if (const UConsoleVariablesEditorProjectSettings* ProjectSettingsPtr = GetMutableDefault<UConsoleVariablesEditorProjectSettings>()) { return ProjectSettingsPtr->bAddAllChangedConsoleVariablesToCurrentPreset; } return false; }) ), NAME_None, EUserInterfaceActionType::ToggleButton )
1036 Вызывает ShowOptionsMenuBuilder.EndSection()
1038 Возвращает ShowOptionsMenuBuilder.MakeWidget()
```

<a id="sym-165625"></a>

## SConsoleVariablesEditorList::BuildShowOptionsMenu::__anon3bf6f2d51002

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/List/SConsoleVariablesEditorList.cpp, строка 962 · function

```
SConsoleVariablesEditorList::BuildShowOptionsMenu::__anon3bf6f2d51002(const TSharedRef<IConsoleVariablesEditorListFilter>& InFilter)
```

Лямбда AST · строки 962–982

```
961 Захват лямбды — [this, &ShowOptionsMenuBuilder]
963 Объявляет — const FString& FilterName = InFilter->GetFilterName();
965 Вызывает ShowOptionsMenuBuilder.AddMenuEntry( InFilter->GetFilterButtonLabel(), InFilter->GetFilterButtonToolTip(), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda( [this, FilterName]() { ToggleFilterActive(FilterName); } ), FCanExecuteAction(), FIsActionChecked::CreateSP( InFilter, &IConsoleVariablesEditorListFilter::GetIsFilterActive ) ), NAME_None, EUserInterfaceActionType::ToggleButton )
```

<a id="sym-165626"></a>

## SConsoleVariablesEditorList::BuildShowOptionsMenu::__anon3bf6f2d51002::__anon3bf6f2d51102

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/List/SConsoleVariablesEditorList.cpp, строка 972 · function

```
SConsoleVariablesEditorList::BuildShowOptionsMenu::__anon3bf6f2d51002::__anon3bf6f2d51102()
```

Лямбда AST · строки 972–974

```
971 Захват лямбды — [this, FilterName]
973 Вызывает ToggleFilterActive(FilterName)
```

<a id="sym-165627"></a>

## SConsoleVariablesEditorList::BuildShowOptionsMenu::__anon3bf6f2d51202

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/List/SConsoleVariablesEditorList.cpp, строка 1012 · function

```
SConsoleVariablesEditorList::BuildShowOptionsMenu::__anon3bf6f2d51202()
```

Лямбда AST · строки 1012–1019

```
1011 Захват лямбды — []
1013 Если (UConsoleVariablesEditorProjectSettings* ProjectSettingsPtr = GetMutableDefault<UConsoleVariablesEditorProjectSettings>())
1016   Записывает в ProjectSettingsPtr->bAddAllChangedConsoleVariablesToCurrentPreset значение !ProjectSettingsPtr->bAddAllChangedConsoleVariablesToCurrentPreset
```

<a id="sym-165628"></a>

## SConsoleVariablesEditorList::BuildShowOptionsMenu::__anon3bf6f2d51302

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/List/SConsoleVariablesEditorList.cpp, строка 1022 · function

```
SConsoleVariablesEditorList::BuildShowOptionsMenu::__anon3bf6f2d51302()
```

Лямбда AST · строки 1022–1030

```
1021 Захват лямбды — []
1023 Если (const UConsoleVariablesEditorProjectSettings* ProjectSettingsPtr = GetMutableDefault<UConsoleVariablesEditorProjectSettings>())
1026   Возвращает ProjectSettingsPtr->bAddAllChangedConsoleVariablesToCurrentPreset
1029 Возвращает false
```

<a id="sym-165629"></a>

## SConsoleVariablesEditorList::FlushMemory

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/List/SConsoleVariablesEditorList.cpp, строка 1041 · function

```
void SConsoleVariablesEditorList::FlushMemory(const bool bShouldKeepMemoryAllocated)
```

AST · строки 1041–1051

```
1043 Если (bShouldKeepMemoryAllocated)
1045   Вызывает TreeViewRootObjects.Reset()
1047 Иначе
1049   Вызывает TreeViewRootObjects.Empty()
```

<a id="sym-165630"></a>

## SConsoleVariablesEditorList::SetAllGroupsCollapsed

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/List/SConsoleVariablesEditorList.cpp, строка 1053 · function

```
void SConsoleVariablesEditorList::SetAllGroupsCollapsed()
```

AST · строки 1053–1068

```
1055 Если (TreeViewPtr.IsValid())
1057   Перебор — for (const FConsoleVariablesEditorListRowPtr& RootRow : TreeViewRootObjects)
1059     Если (!RootRow.IsValid())
1061       Переходит к следующей итерации — continue;
1064     Вызывает TreeViewPtr->SetItemExpansion(RootRow, false)
1065     Вызывает RootRow->SetIsTreeViewItemExpanded(false)
```

<a id="sym-165631"></a>

## SConsoleVariablesEditorList::OnListViewSearchTextChanged

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/List/SConsoleVariablesEditorList.cpp, строка 1070 · function

```
void SConsoleVariablesEditorList::OnListViewSearchTextChanged(const FText & Text)
```

AST · строки 1070–1073

```
1072 Вызывает ExecuteListViewSearchOnAllRows(Text.ToString(), true)
```

<a id="sym-165632"></a>

## SConsoleVariablesEditorList::CacheCurrentListItemData

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/List/SConsoleVariablesEditorList.cpp, строка 1075 · function

```
void SConsoleVariablesEditorList::CacheCurrentListItemData()
```

AST · строки 1075–1098

```
1077 Объявляет — const TArray<FConsoleVariablesEditorListRowPtr>& ListItems = GetListModelPtr().Pin()->GetListMode() == FConsoleVariablesEditorList::EConsoleVariablesEditorListMode::Preset ? TreeViewRootObjects : LastPresetObjects;
1081 Вызывает CachedCommandStates.Empty(CachedCommandStates.Num())
1083 Перебор — for (const TSharedPtr<FConsoleVariablesEditorListRow>& Item : ListItems)
1085   Если (const TSharedPtr<FConsoleVariablesEditorCommandInfo>& CommandInfo = Item->GetCommandInfo().Pin())
1087     Объявляет — const FString& CommandName = CommandInfo->Command;
1089     Вызывает CachedCommandStates.Add( { CommandInfo->Command, Item->GetCachedValue(), Item->GetWidgetCheckedState() } )
```

<a id="sym-165633"></a>

## SConsoleVariablesEditorList::RestorePreviousListItemData

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/List/SConsoleVariablesEditorList.cpp, строка 1100 · function

```
void SConsoleVariablesEditorList::RestorePreviousListItemData()
```

AST · строки 1100–1125

```
1102 Перебор — for (const TSharedPtr<FConsoleVariablesEditorListRow>& Item : TreeViewRootObjects)
1104   Если (const TSharedPtr<FConsoleVariablesEditorCommandInfo>& CommandInfo = Item->GetCommandInfo().Pin())
1106     Объявляет — FConsoleVariablesEditorCommandInfo::EConsoleObjectType CommandType = CommandInfo->ObjectType;
1108     Если (CommandInfo->GetConsoleObjectPtr())
1110       Объявляет — const FString& CommandName = CommandInfo->Command;
1112       Если (const FConsoleVariablesEditorAssetSaveData* Match = Algo::FindByPredicate( CachedCommandStates, [CommandName](const FConsoleVariablesEditorAssetSaveData& CachedData) { return CachedData.CommandName.Equals(CommandName, ESearchCase::IgnoreCase); }))
1119         Вызывает Item->SetCachedValue((*Match).CommandValueAsString)
1120         Вызывает Item->SetWidgetCheckedState((*Match).CheckedState)
```

<a id="sym-165634"></a>

## SConsoleVariablesEditorList::RestorePreviousListItemData::__anon3bf6f2d51402

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/List/SConsoleVariablesEditorList.cpp, строка 1115 · function

```
SConsoleVariablesEditorList::RestorePreviousListItemData::__anon3bf6f2d51402(const FConsoleVariablesEditorAssetSaveData& CachedData)
```

Лямбда AST · строки 1115–1117

```
1114 Захват лямбды — [CommandName]
1116 Возвращает CachedData.CommandName.Equals(CommandName, ESearchCase::IgnoreCase)
```

<a id="sym-165635"></a>

## SConsoleVariablesEditorList::GenerateTreeView

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/List/SConsoleVariablesEditorList.cpp, строка 1127 · function

```
void SConsoleVariablesEditorList::GenerateTreeView(const bool bSkipExecutionOfCachedCommands)
```

AST · строки 1127–1263

```
1129 Если (!ensure(TreeViewPtr.IsValid()))
1131   Завершает вызов без значения
1134 Вызывает FlushMemory(true)
1136 Объявляет — const bool bIsPresetMode = ListModelPtr.Pin()->GetListMode() == FConsoleVariablesEditorList::EConsoleVariablesEditorListMode::Preset;
1139 Объявляет — FConsoleVariablesEditorModule& ConsoleVariablesEditorModule = FConsoleVariablesEditorModule::Get();
1141 Объявляет — TObjectPtr<UConsoleVariablesAsset> EditableAsset = nullptr;
1143 Выбор ветви — switch (ListModelPtr.Pin()->GetListMode())
1145   Ветка FConsoleVariablesEditorList::EConsoleVariablesEditorListMode::Preset
1146     Записывает в EditableAsset значение ConsoleVariablesEditorModule.GetPresetAsset()
1147     Выходит из ближайшего цикла или switch — break;
1149   Ветка FConsoleVariablesEditorList::EConsoleVariablesEditorListMode::GlobalSearch
1150     Записывает в EditableAsset значение ConsoleVariablesEditorModule.GetGlobalSearchAsset()
1151     Выходит из ближайшего цикла или switch — break;
1153   Ветка default
1154     Вызывает checkNoEntry()
1157 Вызывает check(EditableAsset)
1159 Объявляет — TArray<FConsoleVariablesEditorAssetSaveData> SavedCommands = EditableAsset->GetSavedCommands();
1161 Перебор — for (const FConsoleVariablesEditorAssetSaveData& SavedCommand : SavedCommands)
1163   Вызывает UE_LOGF(LogConsoleVariablesEditor, VeryVerbose, "%s: Considering %ls for the list", __FUNCTION__, *SavedCommand.CommandName)
1167   Объявляет — TSharedPtr<FConsoleVariablesEditorCommandInfo> CommandInfo = ConsoleVariablesEditorModule.FindCommandInfoByName(SavedCommand.CommandName).Pin();
1171   Если (!CommandInfo.IsValid())
1173     Записывает в CommandInfo значение MakeShared<FConsoleVariablesEditorCommandInfo>(SavedCommand.CommandName)
1175     Вызывает FConsoleVariablesEditorModule::Get().AddConsoleObjectCommandInfoToMainReference( CommandInfo.ToSharedRef())
1179   Если (CommandInfo.IsValid())
1181     Объявляет — FConsoleVariablesEditorListRowPtr RowToAdd = nullptr;
1184     Если (Algo::FindByPredicate( TreeViewRootObjects, [this, &CommandInfo](const FConsoleVariablesEditorListRowPtr& ExistingRow) { return ExistingRow->GetCommandInfo().IsValid() && ExistingRow->GetCommandInfo().Pin()->Command.Equals(CommandInfo->Command, ESearchCase::IgnoreCase); }) != nullptr)
1192       Вызывает UE_LOGF(LogConsoleVariablesEditor, VeryVerbose, "%s: Not Adding %ls to the list because it's already in the list", __FUNCTION__, *SavedCommand.CommandName)
1194       Переходит к следующей итерации — continue;
1197     Если (TSharedPtr<FConsoleVariablesEditorListRow>* MatchingLastPresetRow = Algo::FindByPredicate( LastPresetObjects, [this, &CommandInfo](const FConsoleVariablesEditorListRowPtr& ExistingRow) { return ExistingRow->GetCommandInfo().IsValid() && ExistingRow->GetCommandInfo().Pin()->Command.Equals(CommandInfo->Command, ESearchCase::IgnoreCase); }))
1205       Вызывает UE_LOGF(LogConsoleVariablesEditor, VeryVerbose, "%s: Adding %ls to the list from cache", __FUNCTION__, *SavedCommand.CommandName)
1207       Записывает в RowToAdd значение *MatchingLastPresetRow
1209     Иначе
1211       Объявляет — const ECheckBoxState NewCheckedState = SavedCommand.CheckedState == ECheckBoxState::Unchecked ? ECheckBoxState::Unchecked : ECheckBoxState::Checked;
1215       Записывает в RowToAdd значение MakeShared<FConsoleVariablesEditorListRow>( CommandInfo, SavedCommand.CommandValueAsString, FConsoleVariablesEditorListRow::SingleCommand, NewCheckedState, SharedThis(this), TreeViewRootObjects.Num(), nullptr)
1222     Если (RowToAdd)
1224       Объявляет — bool bIsEligibleForExecution = bIsPresetMode && CommandInfo->ObjectType != FConsoleVariablesEditorCommandInfo::EConsoleObjectType::NullObject && RowToAdd->IsRowChecked() && !SavedCommand.CommandValueAsString.IsEmpty() && CommandInfo->IsCurrentValueDifferentFromInputValue(SavedCommand.CommandValueAsString);
1231       Если (bIsEligibleForExecution && bSkipExecutionOfCachedCommands)
1235         Записывает в bIsEligibleForExecution значение !CachedCommandStates.ContainsByPredicate( [this, &CommandInfo](const FConsoleVariablesEditorAssetSaveData& Comparator) { return Comparator.CommandName.Equals(CommandInfo->Command, ESearchCase::IgnoreCase); })
1243       Если (bIsEligibleForExecution)
1245         Вызывает CommandInfo->ExecuteCommand(SavedCommand.CommandValueAsString)
1248       Вызывает UE_LOGF(LogConsoleVariablesEditor, VeryVerbose, "%s: Adding %ls to the list with a new row item", __FUNCTION__, *SavedCommand.CommandName)
1251       Вызывает TreeViewRootObjects.Add(RowToAdd)
1257 Если (bIsPresetMode)
1259   Вызывает LastPresetObjects.Empty(LastPresetObjects.Num())
1262 Вызывает TreeViewPtr->RequestTreeRefresh()
```

<a id="sym-165636"></a>

## SConsoleVariablesEditorList::GenerateTreeView::__anon3bf6f2d51502

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/List/SConsoleVariablesEditorList.cpp, строка 1187 · function

```
SConsoleVariablesEditorList::GenerateTreeView::__anon3bf6f2d51502(const FConsoleVariablesEditorListRowPtr& ExistingRow)
```

Лямбда AST · строки 1187–1190

```
1186 Захват лямбды — [this, &CommandInfo]
1188 Возвращает ExistingRow->GetCommandInfo().IsValid() && ExistingRow->GetCommandInfo().Pin()->Command.Equals(CommandInfo->Command, ESearchCase::IgnoreCase)
```

<a id="sym-165637"></a>

## SConsoleVariablesEditorList::GenerateTreeView::__anon3bf6f2d51602

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/List/SConsoleVariablesEditorList.cpp, строка 1200 · function

```
SConsoleVariablesEditorList::GenerateTreeView::__anon3bf6f2d51602(const FConsoleVariablesEditorListRowPtr& ExistingRow)
```

Лямбда AST · строки 1200–1203

```
1199 Захват лямбды — [this, &CommandInfo]
1201 Возвращает ExistingRow->GetCommandInfo().IsValid() && ExistingRow->GetCommandInfo().Pin()->Command.Equals(CommandInfo->Command, ESearchCase::IgnoreCase)
```

<a id="sym-165638"></a>

## SConsoleVariablesEditorList::GenerateTreeView::__anon3bf6f2d51702

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/List/SConsoleVariablesEditorList.cpp, строка 1238 · function

```
SConsoleVariablesEditorList::GenerateTreeView::__anon3bf6f2d51702(const FConsoleVariablesEditorAssetSaveData& Comparator)
```

Лямбда AST · строки 1238–1240

```
1237 Захват лямбды — [this, &CommandInfo]
1239 Возвращает Comparator.CommandName.Equals(CommandInfo->Command, ESearchCase::IgnoreCase)
```

<a id="sym-165639"></a>

## SConsoleVariablesEditorList::FindVisibleTreeViewObjects

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/List/SConsoleVariablesEditorList.cpp, строка 1265 · function

```
void SConsoleVariablesEditorList::FindVisibleTreeViewObjects()
```

AST · строки 1265–1276

```
1267 Вызывает VisibleTreeViewObjects.Empty()
1269 Перебор — for (const TSharedPtr<FConsoleVariablesEditorListRow>& Row : TreeViewRootObjects)
1271   Если (Row->ShouldBeVisible())
1273     Вызывает VisibleTreeViewObjects.Add(Row)
```

<a id="sym-165640"></a>

## SConsoleVariablesEditorList::FindVisibleObjectsAndRequestTreeRefresh

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/List/SConsoleVariablesEditorList.cpp, строка 1278 · function

```
void SConsoleVariablesEditorList::FindVisibleObjectsAndRequestTreeRefresh()
```

AST · строки 1278–1282

```
1280 Вызывает FindVisibleTreeViewObjects()
1281 Вызывает TreeViewPtr->RequestTreeRefresh()
```

<a id="sym-165641"></a>

## SConsoleVariablesEditorList::OnGetRowChildren

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/List/SConsoleVariablesEditorList.cpp, строка 1284 · function

```
void SConsoleVariablesEditorList::OnGetRowChildren(FConsoleVariablesEditorListRowPtr Row,TArray<FConsoleVariablesEditorListRowPtr> & OutChildren) const
```

AST · строки 1284–1296

```
1286 Если (Row.IsValid())
1288   Записывает в OutChildren значение Row->GetChildRows()
1290   Если (Row->GetShouldExpandAllChildren())
1292     Вызывает SetChildExpansionRecursively(Row, true)
1293     Вызывает Row->SetShouldExpandAllChildren(false)
```

<a id="sym-165642"></a>

## SConsoleVariablesEditorList::OnRowChildExpansionChange

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/List/SConsoleVariablesEditorList.cpp, строка 1298 · function

```
void SConsoleVariablesEditorList::OnRowChildExpansionChange(FConsoleVariablesEditorListRowPtr Row,const bool bIsExpanded,const bool bIsRecursive) const
```

AST · строки 1298–1320

```
1300 Если (Row.IsValid())
1302   Если (bIsRecursive)
1304     Если (bIsExpanded)
1306       Если (Row->GetRowType() != FConsoleVariablesEditorListRow::HeaderRow)
1308         Вызывает Row->SetShouldExpandAllChildren(true)
1311     Иначе
1313       Вызывает SetChildExpansionRecursively(Row, bIsExpanded)
1317   Вызывает TreeViewPtr->SetItemExpansion(Row, bIsExpanded)
1318   Вызывает Row->SetIsTreeViewItemExpanded(bIsExpanded)
```

<a id="sym-165643"></a>

## SConsoleVariablesEditorList::SetChildExpansionRecursively

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/List/SConsoleVariablesEditorList.cpp, строка 1322 · function

```
void SConsoleVariablesEditorList::SetChildExpansionRecursively(const FConsoleVariablesEditorListRowPtr & InRow,const bool bNewIsExpanded) const
```

AST · строки 1322–1334

```
1324 Если (InRow.IsValid())
1326   Перебор — for (const FConsoleVariablesEditorListRowPtr& Child : InRow->GetChildRows())
1328     Вызывает TreeViewPtr->SetItemExpansion(Child, bNewIsExpanded)
1329     Вызывает Child->SetIsTreeViewItemExpanded(bNewIsExpanded)
1331     Вызывает SetChildExpansionRecursively(Child, bNewIsExpanded)
```

<a id="sym-165644"></a>

## SConsoleVariablesEditorList::GetActionColumnImage

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/List/SConsoleVariablesEditorList.cpp, строка 1337 · function

```
const FSlateBrush * SConsoleVariablesEditorList::GetActionColumnImage() const
```

AST · строки 1337–1350

```
1339 Объявляет — const FConsoleVariablesEditorList::EConsoleVariablesEditorListMode ListMode = ListModelPtr.IsValid() ? ListModelPtr.Pin()->GetListMode() : FConsoleVariablesEditorList::EConsoleVariablesEditorListMode::Preset;
1344 Если (ListMode == FConsoleVariablesEditorList::EConsoleVariablesEditorListMode::GlobalSearch)
1346   Возвращает FAppStyle::Get().GetBrush("Icons.Star")
1349 Возвращает FAppStyle::Get().GetBrush("Icons.Delete")
```

<a id="sym-165645"></a>

## SConsoleVariablesEditorList::OnKeyDown

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/List/SConsoleVariablesEditorList.cpp, строка 1352 · function

```
FReply SConsoleVariablesEditorList::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

AST · строки 1352–1369

```
1354 Если (InKeyEvent.IsControlDown())
1356   Если (InKeyEvent.GetKey() == EKeys::C)
1358     Вызывает CopySelectedNamesAndValues()
1359     Вызывает FlashSelectedRows()
1360     Возвращает FReply::Handled()
1362   Если (InKeyEvent.GetKey() == EKeys::V)
1364     Вызывает PasteNameAndValue()
1365     Возвращает FReply::Handled()
1368 Возвращает SCompoundWidget::OnKeyDown(MyGeometry, InKeyEvent)
```

<a id="sym-165646"></a>

## SConsoleVariablesEditorList::FlashSelectedRows

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/List/SConsoleVariablesEditorList.cpp, строка 1371 · function

```
void SConsoleVariablesEditorList::FlashSelectedRows()
```

AST · строки 1371–1380

```
1373 Перебор — for (const FConsoleVariablesEditorListRowPtr& Row : TreeViewPtr->GetSelectedItems())
1375   Если (Row.IsValid())
1377     Вызывает Row->RequestFlash()
```

<a id="sym-165647"></a>

## SConsoleVariablesEditorList::FlashRowByCommand

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/List/SConsoleVariablesEditorList.cpp, строка 1382 · function

```
void SConsoleVariablesEditorList::FlashRowByCommand(const FString & InCommandName)
```

AST · строки 1382–1397

```
1384 Перебор — for (const FConsoleVariablesEditorListRowPtr& Row : TreeViewRootObjects)
1386   Если (!Row.IsValid())
1388     Переходит к следующей итерации — continue;
1390   Объявляет — const TSharedPtr<FConsoleVariablesEditorCommandInfo> RowCommand = Row->GetCommandInfo().Pin();
1391   Если (RowCommand.IsValid() && RowCommand->Command.Equals(InCommandName, ESearchCase::IgnoreCase))
1393     Вызывает Row->RequestFlash()
1394     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-165648"></a>

## SConsoleVariablesEditorList::CopySelectedVariableNames

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/List/SConsoleVariablesEditorList.cpp, строка 1399 · function

```
void SConsoleVariablesEditorList::CopySelectedVariableNames()
```

AST · строки 1399–1432

```
1401 Объявляет — const TArray<FConsoleVariablesEditorListRowPtr> SelectedItems = TreeViewPtr->GetSelectedItems();
1402 Если (SelectedItems.Num() == 0)
1404   Завершает вызов без значения
1407 Объявляет — FString ClipboardText;
1408 Перебор — for (const FConsoleVariablesEditorListRowPtr& Row : SelectedItems)
1410   Если (!Row.IsValid())
1412     Переходит к следующей итерации — continue;
1415   Объявляет — const TSharedPtr<FConsoleVariablesEditorCommandInfo> CommandInfo = Row->GetCommandInfo().Pin();
1416   Если (!CommandInfo.IsValid())
1418     Переходит к следующей итерации — continue;
1421   Если (!ClipboardText.IsEmpty())
1423     Обновляет ClipboardText операцией += с TEXT("\n")
1425   Обновляет ClipboardText операцией += с CommandInfo->Command
1428 Если (!ClipboardText.IsEmpty())
1430   Вызывает FPlatformApplicationMisc::ClipboardCopy(*ClipboardText)
```

<a id="sym-165649"></a>

## SConsoleVariablesEditorList::CopySelectedNamesAndValues

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/List/SConsoleVariablesEditorList.cpp, строка 1434 · function

```
void SConsoleVariablesEditorList::CopySelectedNamesAndValues()
```

AST · строки 1434–1473

```
1436 Объявляет — const TArray<FConsoleVariablesEditorListRowPtr> SelectedItems = TreeViewPtr->GetSelectedItems();
1437 Если (SelectedItems.Num() == 0)
1439   Завершает вызов без значения
1442 Объявляет — FString ClipboardText;
1443 Перебор — for (const FConsoleVariablesEditorListRowPtr& Row : SelectedItems)
1445   Если (!Row.IsValid())
1447     Переходит к следующей итерации — continue;
1450   Объявляет — const TSharedPtr<FConsoleVariablesEditorCommandInfo> CommandInfo = Row->GetCommandInfo().Pin();
1451   Если (!CommandInfo.IsValid())
1453     Переходит к следующей итерации — continue;
1456   Объявляет — FString Value;
1457   Если (!CommandInfo->GetCurrentValueAsString(Value))
1459     Записывает в Value значение Row->GetCachedValue()
1462   Если (!ClipboardText.IsEmpty())
1464     Обновляет ClipboardText операцией += с TEXT("\n")
1466   Обновляет ClipboardText операцией += с FString::Printf(TEXT("%s %s"), *CommandInfo->Command, *Value)
1469 Если (!ClipboardText.IsEmpty())
1471   Вызывает FPlatformApplicationMisc::ClipboardCopy(*ClipboardText)
```

<a id="sym-165650"></a>

## SConsoleVariablesEditorList::CopySelectedValues

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/List/SConsoleVariablesEditorList.cpp, строка 1475 · function

```
void SConsoleVariablesEditorList::CopySelectedValues()
```

AST · строки 1475–1514

```
1477 Объявляет — const TArray<FConsoleVariablesEditorListRowPtr> SelectedItems = TreeViewPtr->GetSelectedItems();
1478 Если (SelectedItems.Num() == 0)
1480   Завершает вызов без значения
1483 Объявляет — FString ClipboardText;
1484 Перебор — for (const FConsoleVariablesEditorListRowPtr& Row : SelectedItems)
1486   Если (!Row.IsValid())
1488     Переходит к следующей итерации — continue;
1491   Объявляет — const TSharedPtr<FConsoleVariablesEditorCommandInfo> CommandInfo = Row->GetCommandInfo().Pin();
1492   Если (!CommandInfo.IsValid())
1494     Переходит к следующей итерации — continue;
1497   Объявляет — FString Value;
1498   Если (!CommandInfo->GetCurrentValueAsString(Value))
1500     Записывает в Value значение Row->GetCachedValue()
1503   Если (!ClipboardText.IsEmpty())
1505     Обновляет ClipboardText операцией += с TEXT("\n")
1507   Обновляет ClipboardText операцией += с Value
1510 Если (!ClipboardText.IsEmpty())
1512   Вызывает FPlatformApplicationMisc::ClipboardCopy(*ClipboardText)
```

<a id="sym-165651"></a>

## SConsoleVariablesEditorList::PasteValueToSelectedVariable

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/List/SConsoleVariablesEditorList.cpp, строка 1516 · function

```
void SConsoleVariablesEditorList::PasteValueToSelectedVariable()
```

AST · строки 1516–1550

```
1518 Объявляет — const TArray<FConsoleVariablesEditorListRowPtr> SelectedItems = TreeViewPtr->GetSelectedItems();
1519 Если (SelectedItems.Num() != 1)
1521   Завершает вызов без значения
1524 Объявляет — const FConsoleVariablesEditorListRowPtr& Row = SelectedItems[0];
1525 Если (!Row.IsValid() || !Row->IsRowChecked())
1527   Завершает вызов без значения
1530 Объявляет — const TSharedPtr<FConsoleVariablesEditorCommandInfo> CommandInfo = Row->GetCommandInfo().Pin();
1531 Если (!CommandInfo.IsValid() || CommandInfo->ObjectType != FConsoleVariablesEditorCommandInfo::EConsoleObjectType::Variable)
1534   Завершает вызов без значения
1537 Объявляет — FString ClipboardText;
1538 Вызывает FPlatformApplicationMisc::ClipboardPaste(ClipboardText)
1539 Записывает в ClipboardText значение ClipboardText.TrimStartAndEnd()
1541 Если (ClipboardText.IsEmpty())
1543   Завершает вызов без значения
1546 Вызывает CommandInfo->ExecuteCommand(ClipboardText)
1547 Вызывает Row->SetCachedValue(ClipboardText)
1548 Вызывает Row->RequestFlash()
1549 Вызывает FindVisibleObjectsAndRequestTreeRefresh()
```

<a id="sym-165652"></a>

## SConsoleVariablesEditorList::PasteNameAndValue

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/List/SConsoleVariablesEditorList.cpp, строка 1552 · function

```
void SConsoleVariablesEditorList::PasteNameAndValue()
```

AST · строки 1552–1640

```
1554 Объявляет — FString ClipboardText;
1555 Вызывает FPlatformApplicationMisc::ClipboardPaste(ClipboardText)
1557 Если (ClipboardText.IsEmpty())
1559   Завершает вызов без значения
1562 Объявляет — TArray<FString> Lines;
1563 Вызывает ClipboardText.ParseIntoArrayLines(Lines)
1565 Объявляет — bool bAppliedAny = false;
1567 Перебор — for (const FString& Line : Lines)
1569   Объявляет — const FString TrimmedLine = Line.TrimStartAndEnd();
1570   Если (TrimmedLine.IsEmpty())
1572     Переходит к следующей итерации — continue;
1575   Объявляет — FString CommandName;
1576   Объявляет — FString Value;
1577   Если (!TrimmedLine.Split(TEXT(" "), &CommandName, &Value))
1579     Вызывает UE_LOG(LogConsoleVariablesEditor, Error, TEXT("Paste Name and Value: Failed to parse '%s' as a console variable command. Expected format: 'VariableName Value'"), *TrimmedLine)
1582     Переходит к следующей итерации — continue;
1585   Записывает в CommandName значение CommandName.TrimStartAndEnd()
1586   Записывает в Value значение Value.TrimStartAndEnd()
1588   Если (CommandName.IsEmpty() || Value.IsEmpty())
1590     Вызывает UE_LOG(LogConsoleVariablesEditor, Error, TEXT("Paste Name and Value: Failed to parse '%s' as a console variable command. Expected format: 'VariableName Value'"), *TrimmedLine)
1593     Переходит к следующей итерации — continue;
1596   Объявляет — TSharedPtr<FConsoleVariablesEditorCommandInfo> CommandInfo = FConsoleVariablesEditorModule::Get().FindCommandInfoByName(CommandName).Pin();
1599   Если (!CommandInfo.IsValid())
1601     Вызывает UE_LOG(LogConsoleVariablesEditor, Error, TEXT("Paste Name and Value: Console variable '%s' not found."), *CommandName)
1604     Переходит к следующей итерации — continue;
1607   Вызывает CommandInfo->ExecuteCommand(Value)
1608   Записывает в bAppliedAny значение true
1610   Объявляет — bool bFoundExistingRow = false;
1611   Перебор — for (const FConsoleVariablesEditorListRowPtr& Row : TreeViewRootObjects)
1613     Если (Row.IsValid() && Row->GetCommandInfo().IsValid())
1615       Объявляет — const TSharedPtr<FConsoleVariablesEditorCommandInfo> RowCommand = Row->GetCommandInfo().Pin();
1616       Если (RowCommand.IsValid() && RowCommand->Command.Equals(CommandName, ESearchCase::IgnoreCase))
1618         Вызывает Row->SetCachedValue(Value)
1619         Вызывает Row->RequestFlash()
1620         Записывает в bFoundExistingRow значение true
1621         Выходит из ближайшего цикла или switch — break;
1628   Если (!bFoundExistingRow)
1630     Объявляет — const FString CommandLine = FString::Printf(TEXT("%s %s"), *CommandName, *Value);
1631     Вызывает FConsoleVariablesEditorModule::Get().ValidateConsoleInputAndAddToCurrentPreset( FText::FromString(CommandLine))
1636 Если (bAppliedAny)
1638   Вызывает FindVisibleObjectsAndRequestTreeRefresh()
```

<a id="sym-165653"></a>

## SConsoleVariablesEditorList::OnTreeViewContextMenuOpening

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/List/SConsoleVariablesEditorList.cpp, строка 1642 · function

```
TSharedPtr<SWidget> SConsoleVariablesEditorList::OnTreeViewContextMenuOpening()
```

Возвращает результат BuildContextMenuWidget без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1642–1645

```
1644 Возвращает BuildContextMenuWidget()
```

<a id="sym-165654"></a>

## SConsoleVariablesEditorList::BuildContextMenuWidget

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/List/SConsoleVariablesEditorList.cpp, строка 1647 · function

```
TSharedRef<SWidget> SConsoleVariablesEditorList::BuildContextMenuWidget()
```

AST · строки 1647–1758

```
1649 Объявляет — const TArray<FConsoleVariablesEditorListRowPtr> SelectedItems = TreeViewPtr->GetSelectedItems();
1650 Объявляет — const bool bHasSelection = SelectedItems.Num() > 0;
1652 Объявляет — bool bCanPasteValue = false;
1653 Если (SelectedItems.Num() == 1)
1655   Объявляет — const FConsoleVariablesEditorListRowPtr& Row = SelectedItems[0];
1656   Если (Row.IsValid() && Row->IsRowChecked())
1658     Объявляет — const TSharedPtr<FConsoleVariablesEditorCommandInfo> CommandInfo = Row->GetCommandInfo().Pin();
1659     Записывает в bCanPasteValue значение CommandInfo.IsValid() && CommandInfo->ObjectType == FConsoleVariablesEditorCommandInfo::EConsoleObjectType::Variable
1664 Объявляет — const TAttribute<FText> CopyValueChord = FInputChord(EModifierKey::Shift, EKeys::RightMouseButton).GetInputText(false);
1666 Объявляет — const TAttribute<FText> PasteValueChord = FInputChord(EModifierKey::Shift, EKeys::LeftMouseButton).GetInputText(false);
1668 Объявляет — const TAttribute<FText> CopyNameAndValueChord = FInputChord(EModifierKey::Control, EKeys::C).GetInputText(false);
1670 Объявляет — const TAttribute<FText> PasteNameAndValueChord = FInputChord(EModifierKey::Control, EKeys::V).GetInputText(false);
1673 Объявляет — FMenuBuilder MenuBuilder(true, nullptr);
1675 Вызывает MenuBuilder.BeginSection("Edit", LOCTEXT("EditSectionHeading", "Edit"))
1677 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("CopyValue", "Copy Value"), LOCTEXT("CopyValueTooltip", "Copy the selected console variable value(s) to the clipboard"), FSlateIcon(FAppStyle::GetAppStyleSetName(), "GenericCommands.Copy"), FUIAction( FExecuteAction::CreateLambda([this]() { CopySelectedValues(); FlashSelectedRows(); }), FCanExecuteAction::CreateLambda([bHasSelection]() { return bHasSelection; }) ), NAME_None, EUserInterfaceActionType::Button, NAME_None, CopyValueChord )
1695 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("PasteValue", "Paste Value"), LOCTEXT("PasteValueTooltip", "Paste the clipboard value into the selected console variable"), FSlateIcon(FAppStyle::GetAppStyleSetName(), "GenericCommands.Paste"), FUIAction( FExecuteAction::CreateSP(this, &SConsoleVariablesEditorList::PasteValueToSelectedVariable), FCanExecuteAction::CreateLambda([bCanPasteValue]() { return bCanPasteValue; }) ), NAME_None, EUserInterfaceActionType::Button, NAME_None, PasteValueChord )
1709 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("CopyName", "Copy Console Variable Name"), LOCTEXT("CopyNameTooltip", "Copy the selected console variable name(s) to the clipboard"), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([this]() { CopySelectedVariableNames(); FlashSelectedRows(); }), FCanExecuteAction::CreateLambda([bHasSelection]() { return bHasSelection; }) ) )
1723 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("CopyNameAndValue", "Copy Console Variable Name And Value"), LOCTEXT("CopyNameAndValueTooltip", "Copy the selected console variable(s) as 'Name Value' to the clipboard"), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([this]() { CopySelectedNamesAndValues(); FlashSelectedRows(); }), FCanExecuteAction::CreateLambda([bHasSelection]() { return bHasSelection; }) ), NAME_None, EUserInterfaceActionType::Button, NAME_None, CopyNameAndValueChord )
1744 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("PasteNameAndValue", "Paste Name and Value"), LOCTEXT("PasteNameAndValueTooltip", "Paste 'Name Value' from the clipboard and apply, adding the variable to the preset if it isn't already present"), FSlateIcon(), FUIAction(FExecuteAction::CreateSP(this, &SConsoleVariablesEditorList::PasteNameAndValue)), NAME_None, EUserInterfaceActionType::Button, NAME_None, PasteNameAndValueChord )
1755 Вызывает MenuBuilder.EndSection()
1757 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-165655"></a>

## SConsoleVariablesEditorList::BuildContextMenuWidget::__anon3bf6f2d51802

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/List/SConsoleVariablesEditorList.cpp, строка 1683 · function

```
SConsoleVariablesEditorList::BuildContextMenuWidget::__anon3bf6f2d51802()
```

Лямбда AST · строки 1683–1686

```
1682 Захват лямбды — [this]
1684 Вызывает CopySelectedValues()
1685 Вызывает FlashSelectedRows()
```

<a id="sym-165656"></a>

## SConsoleVariablesEditorList::BuildContextMenuWidget::__anon3bf6f2d51902

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/List/SConsoleVariablesEditorList.cpp, строка 1687 · function

```
SConsoleVariablesEditorList::BuildContextMenuWidget::__anon3bf6f2d51902()
```

Лямбда AST · строки 1687–1687

```
1687 Захват лямбды — [bHasSelection]
1687 Возвращает bHasSelection
```

<a id="sym-165657"></a>

## SConsoleVariablesEditorList::BuildContextMenuWidget::__anon3bf6f2d51a02

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/List/SConsoleVariablesEditorList.cpp, строка 1701 · function

```
SConsoleVariablesEditorList::BuildContextMenuWidget::__anon3bf6f2d51a02()
```

Лямбда AST · строки 1701–1701

```
1701 Захват лямбды — [bCanPasteValue]
1701 Возвращает bCanPasteValue
```

<a id="sym-165658"></a>

## SConsoleVariablesEditorList::BuildContextMenuWidget::__anon3bf6f2d51b02

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/List/SConsoleVariablesEditorList.cpp, строка 1715 · function

```
SConsoleVariablesEditorList::BuildContextMenuWidget::__anon3bf6f2d51b02()
```

Лямбда AST · строки 1715–1718

```
1714 Захват лямбды — [this]
1716 Вызывает CopySelectedVariableNames()
1717 Вызывает FlashSelectedRows()
```

<a id="sym-165659"></a>

## SConsoleVariablesEditorList::BuildContextMenuWidget::__anon3bf6f2d51c02

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/List/SConsoleVariablesEditorList.cpp, строка 1719 · function

```
SConsoleVariablesEditorList::BuildContextMenuWidget::__anon3bf6f2d51c02()
```

Лямбда AST · строки 1719–1719

```
1719 Захват лямбды — [bHasSelection]
1719 Возвращает bHasSelection
```

<a id="sym-165660"></a>

## SConsoleVariablesEditorList::BuildContextMenuWidget::__anon3bf6f2d51d02

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/List/SConsoleVariablesEditorList.cpp, строка 1729 · function

```
SConsoleVariablesEditorList::BuildContextMenuWidget::__anon3bf6f2d51d02()
```

Лямбда AST · строки 1729–1732

```
1728 Захват лямбды — [this]
1730 Вызывает CopySelectedNamesAndValues()
1731 Вызывает FlashSelectedRows()
```

<a id="sym-165661"></a>

## SConsoleVariablesEditorList::BuildContextMenuWidget::__anon3bf6f2d51e02

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/List/SConsoleVariablesEditorList.cpp, строка 1733 · function

```
SConsoleVariablesEditorList::BuildContextMenuWidget::__anon3bf6f2d51e02()
```

Лямбда AST · строки 1733–1733

```
1733 Захват лямбды — [bHasSelection]
1733 Возвращает bHasSelection
```

<a id="sym-165662"></a>

## SConsoleVariablesEditorList::OnEmptyAreaMouseButtonUp

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/List/SConsoleVariablesEditorList.cpp, строка 1760 · function

```
FReply SConsoleVariablesEditorList::OnEmptyAreaMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 1760–1777

```
1762 Если (MouseEvent.GetEffectingButton() != EKeys::RightMouseButton)
1764   Возвращает FReply::Unhandled()
1767 Объявляет — const TSharedRef<SWidget> MenuWidget = BuildContextMenuWidget();
1768 Объявляет — FWidgetPath WidgetPath = MouseEvent.GetEventPath() != nullptr ? *MouseEvent.GetEventPath() : FWidgetPath();
1769 Вызывает FSlateApplication::Get().PushMenu( AsShared(), WidgetPath, MenuWidget, MouseEvent.GetScreenSpacePosition(), FPopupTransitionEffect(FPopupTransitionEffect::ContextMenu) )
1776 Возвращает FReply::Handled()
```

<a id="sym-165663"></a>

## SConsoleVariablesEditorList::SLATE_BEGIN_ARGS

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/List/SConsoleVariablesEditorList.h, строка 31 · function

```
SConsoleVariablesEditorList::SLATE_BEGIN_ARGS(SConsoleVariablesEditorList)
```

AST · строки 31–32

```
32 Пустое тело функции.
```

<a id="sym-165664"></a>

## SConsoleVariablesEditorList::SLATE_END_ARGS

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/List/SConsoleVariablesEditorList.h, строка 34 · prototype

```
SConsoleVariablesEditorList::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-165665"></a>

## SConsoleVariablesEditorList::OnKeyDown

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/List/SConsoleVariablesEditorList.h, строка 40 · prototype

```
FReply SConsoleVariablesEditorList::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

[Разбор связанной реализации](symbols-0166.md#sym-165645)

<a id="sym-165666"></a>

## SConsoleVariablesEditorList::GetListModelPtr

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/List/SConsoleVariablesEditorList.h, строка 42 · function

```
TWeakPtr<FConsoleVariablesEditorList> SConsoleVariablesEditorList::GetListModelPtr()
```

AST · строки 42–45

```
44 Возвращает ListModelPtr
```

<a id="sym-165667"></a>

## SConsoleVariablesEditorList::TryEnterGlobalSearch

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/List/SConsoleVariablesEditorList.h, строка 47 · prototype

```
FReply SConsoleVariablesEditorList::TryEnterGlobalSearch(const FString & SearchString="")
```

[Разбор связанной реализации](symbols-0166.md#sym-165587)

<a id="sym-165668"></a>

## SConsoleVariablesEditorList::HandleRemoveGlobalSearchToggleButton

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/List/SConsoleVariablesEditorList.h, строка 48 · prototype

```
FReply SConsoleVariablesEditorList::HandleRemoveGlobalSearchToggleButton()
```

[Разбор связанной реализации](symbols-0166.md#sym-165590)

<a id="sym-165669"></a>

## SConsoleVariablesEditorList::CleanUpGlobalSearchesMarkedForDelete

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/List/SConsoleVariablesEditorList.h, строка 49 · prototype

```
void SConsoleVariablesEditorList::CleanUpGlobalSearchesMarkedForDelete()
```

[Разбор связанной реализации](symbols-0166.md#sym-165591)

<a id="sym-165670"></a>

## SConsoleVariablesEditorList::RefreshGlobalSearchWidgets

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/List/SConsoleVariablesEditorList.h, строка 51 · prototype

```
void SConsoleVariablesEditorList::RefreshGlobalSearchWidgets()
```

[Разбор связанной реализации](symbols-0166.md#sym-165592)

Комментарий исходника

```
Remove all widgets from the global search container then recreate them
```

<a id="sym-165671"></a>

## SConsoleVariablesEditorList::RebuildListWithListMode

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/List/SConsoleVariablesEditorList.h, строка 57 · prototype

```
void SConsoleVariablesEditorList::RebuildListWithListMode(FConsoleVariablesEditorList::EConsoleVariablesEditorListMode NewListMode,const FString & InConsoleCommandToScrollTo="",bool bShouldCacheValues=true)
```

[Разбор связанной реализации](symbols-0166.md#sym-165593)

Комментарий исходника

```
Regenerate the list items and refresh the list. Call when adding or removing variables.
@param bShouldCacheValues If true, the current list's current values will be cached and then restored when the list is rebuilt. Otherwise preset values will be used.
```

<a id="sym-165672"></a>

## SConsoleVariablesEditorList::RefreshList

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/List/SConsoleVariablesEditorList.h, строка 63 · prototype

```
void SConsoleVariablesEditorList::RefreshList()
```

[Разбор связанной реализации](symbols-0166.md#sym-165594)

Комментарий исходника

```
Refresh filters and sorting.
Useful for when the list state has gone stale but the variable count has not changed.
```

<a id="sym-165673"></a>

## SConsoleVariablesEditorList::GetSelectedTreeViewItems

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/List/SConsoleVariablesEditorList.h, строка 65 · prototype

```
TArray<FConsoleVariablesEditorListRowPtr> SConsoleVariablesEditorList::GetSelectedTreeViewItems() const
```

[Разбор связанной реализации](symbols-0166.md#sym-165595)

<a id="sym-165674"></a>

## SConsoleVariablesEditorList::GetTreeViewItems

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/List/SConsoleVariablesEditorList.h, строка 67 · prototype

```
TArray<FConsoleVariablesEditorListRowPtr> SConsoleVariablesEditorList::GetTreeViewItems() const
```

[Разбор связанной реализации](symbols-0166.md#sym-165596)

<a id="sym-165675"></a>

## SConsoleVariablesEditorList::SetTreeViewItems

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/List/SConsoleVariablesEditorList.h, строка 68 · prototype

```
void SConsoleVariablesEditorList::SetTreeViewItems(const TArray<FConsoleVariablesEditorListRowPtr> & InItems)
```

[Разбор связанной реализации](symbols-0166.md#sym-165597)

<a id="sym-165676"></a>

## SConsoleVariablesEditorList::UpdatePresetValuesForSave

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/List/SConsoleVariablesEditorList.h, строка 71 · prototype

```
void SConsoleVariablesEditorList::UpdatePresetValuesForSave(const TObjectPtr<UConsoleVariablesAsset> InAsset) const
```

[Разбор связанной реализации](symbols-0166.md#sym-165598)

Комментарий исходника

```
Updates the saved values in a UConsoleVariablesAsset so that the command/value map can be saved to disk
```

<a id="sym-165677"></a>

## SConsoleVariablesEditorList::UpdateCachedValue

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/List/SConsoleVariablesEditorList.h, строка 74 · prototype

```
void SConsoleVariablesEditorList::UpdateCachedValue(const FString & InCommand,const FString & InValue)
```

[Разбор связанной реализации](symbols-0166.md#sym-165599)

Комментарий исходника

```
Update the cached value stored for the given command.
```

<a id="sym-165678"></a>

## SConsoleVariablesEditorList::GetSearchStringFromSearchInputField

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/List/SConsoleVariablesEditorList.h, строка 76 · prototype

```
FString SConsoleVariablesEditorList::GetSearchStringFromSearchInputField() const
```

[Разбор связанной реализации](symbols-0166.md#sym-165601)

<a id="sym-165679"></a>

## SConsoleVariablesEditorList::SetSearchStringInSearchInputField

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/List/SConsoleVariablesEditorList.h, строка 77 · prototype

```
void SConsoleVariablesEditorList::SetSearchStringInSearchInputField(const FString InSearchString) const
```

[Разбор связанной реализации](symbols-0166.md#sym-165602)

<a id="sym-165680"></a>

## SConsoleVariablesEditorList::ExecuteListViewSearchOnAllRows

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/List/SConsoleVariablesEditorList.h, строка 78 · prototype

```
void SConsoleVariablesEditorList::ExecuteListViewSearchOnAllRows(const FString & SearchString,const bool bShouldRefreshAfterward=true)
```

[Разбор связанной реализации](symbols-0166.md#sym-165603)

<a id="sym-165681"></a>

## SConsoleVariablesEditorList::DoesTreeViewHaveVisibleChildren

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/List/SConsoleVariablesEditorList.h, строка 80 · prototype

```
bool SConsoleVariablesEditorList::DoesTreeViewHaveVisibleChildren() const
```

[Разбор связанной реализации](symbols-0166.md#sym-165604)

<a id="sym-165682"></a>

## SConsoleVariablesEditorList::SetTreeViewItemExpanded

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/List/SConsoleVariablesEditorList.h, строка 82 · prototype

```
void SConsoleVariablesEditorList::SetTreeViewItemExpanded(const TSharedPtr<FConsoleVariablesEditorListRow> & RowToExpand,const bool bNewExpansion) const
```

[Разбор связанной реализации](symbols-0166.md#sym-165605)

<a id="sym-165683"></a>

## SConsoleVariablesEditorList::SetAllListViewItemsCheckState

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/List/SConsoleVariablesEditorList.h, строка 84 · prototype

```
void SConsoleVariablesEditorList::SetAllListViewItemsCheckState(const ECheckBoxState InNewState)
```

[Разбор связанной реализации](symbols-0166.md#sym-165606)

<a id="sym-165684"></a>

## SConsoleVariablesEditorList::DoesListHaveCheckedMembers

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/List/SConsoleVariablesEditorList.h, строка 86 · prototype

```
bool SConsoleVariablesEditorList::DoesListHaveCheckedMembers() const
```

[Разбор связанной реализации](symbols-0166.md#sym-165607)

<a id="sym-165685"></a>

## SConsoleVariablesEditorList::DoesListHaveUncheckedMembers

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/List/SConsoleVariablesEditorList.h, строка 88 · prototype

```
bool SConsoleVariablesEditorList::DoesListHaveUncheckedMembers() const
```

[Разбор связанной реализации](symbols-0166.md#sym-165608)

<a id="sym-165686"></a>

## SConsoleVariablesEditorList::OnListItemCheckBoxStateChange

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/List/SConsoleVariablesEditorList.h, строка 90 · prototype

```
void SConsoleVariablesEditorList::OnListItemCheckBoxStateChange(const ECheckBoxState InNewState)
```

[Разбор связанной реализации](symbols-0166.md#sym-165609)

<a id="sym-165687"></a>

## SConsoleVariablesEditorList::ToggleFilterActive

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/List/SConsoleVariablesEditorList.h, строка 92 · prototype

```
void SConsoleVariablesEditorList::ToggleFilterActive(const FString & FilterName)
```

[Разбор связанной реализации](symbols-0166.md#sym-165610)

<a id="sym-165688"></a>

## SConsoleVariablesEditorList::EvaluateIfRowsPassFilters

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/List/SConsoleVariablesEditorList.h, строка 93 · prototype

```
void SConsoleVariablesEditorList::EvaluateIfRowsPassFilters(const bool bShouldRefreshAfterward=true)
```

[Разбор связанной реализации](symbols-0166.md#sym-165612)

<a id="sym-165689"></a>

## SConsoleVariablesEditorList::GetActiveSortingColumnName

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/List/SConsoleVariablesEditorList.h, строка 97 · function

```
const FName & SConsoleVariablesEditorList::GetActiveSortingColumnName() const
```

Границы Ctags · строки 97–100

```
99 Возвращает ActiveSortingColumnName
```

<a id="sym-165690"></a>

## SConsoleVariablesEditorList::GetSortModeForColumn

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/List/SConsoleVariablesEditorList.h, строка 101 · prototype

```
EColumnSortMode::Type SConsoleVariablesEditorList::GetSortModeForColumn(FName InColumnName) const
```

[Разбор связанной реализации](symbols-0166.md#sym-165615)

<a id="sym-165691"></a>

## SConsoleVariablesEditorList::OnSortColumnCalled

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/List/SConsoleVariablesEditorList.h, строка 102 · prototype

```
void SConsoleVariablesEditorList::OnSortColumnCalled(EColumnSortPriority::Type Priority,const FName & ColumnName,EColumnSortMode::Type SortMode)
```

[Разбор связанной реализации](symbols-0166.md#sym-165616)

<a id="sym-165692"></a>

## SConsoleVariablesEditorList::CycleSortMode

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/List/SConsoleVariablesEditorList.h, строка 103 · prototype

```
EColumnSortMode::Type SConsoleVariablesEditorList::CycleSortMode(const FName & InColumnName)
```

[Разбор связанной реализации](symbols-0166.md#sym-165617)

<a id="sym-165693"></a>

## SConsoleVariablesEditorList::ExecuteSort

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/List/SConsoleVariablesEditorList.h, строка 104 · prototype

```
void SConsoleVariablesEditorList::ExecuteSort(const FName & InColumnName,const EColumnSortMode::Type InColumnSortMode,const bool bShouldRefreshAfterward=true)
```

[Разбор связанной реализации](symbols-0166.md#sym-165618)

<a id="sym-165694"></a>

## SConsoleVariablesEditorList::ClearSorting

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/List/SConsoleVariablesEditorList.h, строка 106 · function

```
void SConsoleVariablesEditorList::ClearSorting()
```

AST · строки 106–110

```
108 Записывает в ActiveSortingColumnName значение NAME_None
109 Записывает в ActiveSortingType значение EColumnSortMode::None
```

<a id="sym-165695"></a>

## SConsoleVariablesEditorList::SetSortOrder

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/List/SConsoleVariablesEditorList.h, строка 111 · prototype

```
void SConsoleVariablesEditorList::SetSortOrder(const bool bShouldRefreshAfterward=true)
```

[Разбор связанной реализации](symbols-0166.md#sym-165619)

<a id="sym-165696"></a>

## SConsoleVariablesEditorList::CopySelectedVariableNames

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/List/SConsoleVariablesEditorList.h, строка 115 · prototype

```
void SConsoleVariablesEditorList::CopySelectedVariableNames()
```

[Разбор связанной реализации](symbols-0166.md#sym-165648)

<a id="sym-165697"></a>

## SConsoleVariablesEditorList::CopySelectedNamesAndValues

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/List/SConsoleVariablesEditorList.h, строка 116 · prototype

```
void SConsoleVariablesEditorList::CopySelectedNamesAndValues()
```

[Разбор связанной реализации](symbols-0166.md#sym-165649)

<a id="sym-165698"></a>

## SConsoleVariablesEditorList::CopySelectedValues

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/List/SConsoleVariablesEditorList.h, строка 117 · prototype

```
void SConsoleVariablesEditorList::CopySelectedValues()
```

[Разбор связанной реализации](symbols-0166.md#sym-165650)

<a id="sym-165699"></a>

## SConsoleVariablesEditorList::PasteValueToSelectedVariable

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/List/SConsoleVariablesEditorList.h, строка 118 · prototype

```
void SConsoleVariablesEditorList::PasteValueToSelectedVariable()
```

[Разбор связанной реализации](symbols-0166.md#sym-165651)

<a id="sym-165700"></a>

## SConsoleVariablesEditorList::PasteNameAndValue

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/List/SConsoleVariablesEditorList.h, строка 119 · prototype

```
void SConsoleVariablesEditorList::PasteNameAndValue()
```

[Разбор связанной реализации](symbols-0166.md#sym-165652)

<a id="sym-165701"></a>

## SConsoleVariablesEditorList::GenerateHeaderRow

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/List/SConsoleVariablesEditorList.h, строка 135 · prototype

```
TSharedPtr<SHeaderRow> SConsoleVariablesEditorList::GenerateHeaderRow()
```

[Разбор связанной реализации](symbols-0166.md#sym-165620)

<a id="sym-165702"></a>

## SConsoleVariablesEditorList::SetupFilters

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/List/SConsoleVariablesEditorList.h, строка 138 · prototype

```
void SConsoleVariablesEditorList::SetupFilters()
```

[Разбор связанной реализации](symbols-0166.md#sym-165623)

<a id="sym-165703"></a>

## SConsoleVariablesEditorList::BuildShowOptionsMenu

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/List/SConsoleVariablesEditorList.h, строка 140 · prototype

```
TSharedRef<SWidget> SConsoleVariablesEditorList::BuildShowOptionsMenu()
```

[Разбор связанной реализации](symbols-0166.md#sym-165624)

<a id="sym-165704"></a>

## SConsoleVariablesEditorList::FlushMemory

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/List/SConsoleVariablesEditorList.h, строка 142 · prototype

```
void SConsoleVariablesEditorList::FlushMemory(const bool bShouldKeepMemoryAllocated)
```

[Разбор связанной реализации](symbols-0166.md#sym-165629)

<a id="sym-165705"></a>

## SConsoleVariablesEditorList::SetAllGroupsCollapsed

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/List/SConsoleVariablesEditorList.h, строка 144 · prototype

```
void SConsoleVariablesEditorList::SetAllGroupsCollapsed()
```

[Разбор связанной реализации](symbols-0166.md#sym-165630)

<a id="sym-165706"></a>

## SConsoleVariablesEditorList::OnListViewSearchTextChanged

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/List/SConsoleVariablesEditorList.h, строка 148 · prototype

```
void SConsoleVariablesEditorList::OnListViewSearchTextChanged(const FText & Text)
```

[Разбор связанной реализации](symbols-0166.md#sym-165631)

<a id="sym-165707"></a>

## SConsoleVariablesEditorList::OnTreeViewContextMenuOpening

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/List/SConsoleVariablesEditorList.h, строка 164 · prototype

```
TSharedPtr<SWidget> SConsoleVariablesEditorList::OnTreeViewContextMenuOpening()
```

[Разбор связанной реализации](symbols-0166.md#sym-165653)

<a id="sym-165708"></a>

## SConsoleVariablesEditorList::BuildContextMenuWidget

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/List/SConsoleVariablesEditorList.h, строка 165 · prototype

```
TSharedRef<SWidget> SConsoleVariablesEditorList::BuildContextMenuWidget()
```

[Разбор связанной реализации](symbols-0166.md#sym-165654)

<a id="sym-165709"></a>

## SConsoleVariablesEditorList::OnEmptyAreaMouseButtonUp

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/List/SConsoleVariablesEditorList.h, строка 166 · prototype

```
FReply SConsoleVariablesEditorList::OnEmptyAreaMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0166.md#sym-165662)

<a id="sym-165710"></a>

## SConsoleVariablesEditorList::FlashSelectedRows

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/List/SConsoleVariablesEditorList.h, строка 169 · prototype

```
void SConsoleVariablesEditorList::FlashSelectedRows()
```

[Разбор связанной реализации](symbols-0166.md#sym-165646)

Комментарий исходника

```
Flash all currently selected rows, e.g. after a Ctrl+C / Ctrl+V hotkey.
```

<a id="sym-165711"></a>

## SConsoleVariablesEditorList::FlashRowByCommand

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/List/SConsoleVariablesEditorList.h, строка 171 · prototype

```
void SConsoleVariablesEditorList::FlashRowByCommand(const FString & InCommandName)
```

[Разбор связанной реализации](symbols-0166.md#sym-165647)

Комментарий исходника

```
Flash a row whose command matches InCommandName (case-insensitive).
```

<a id="sym-165712"></a>

## SConsoleVariablesEditorList::CacheCurrentListItemData

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/List/SConsoleVariablesEditorList.h, строка 177 · prototype

```
void SConsoleVariablesEditorList::CacheCurrentListItemData()
```

[Разбор связанной реализации](symbols-0166.md#sym-165632)

<a id="sym-165713"></a>

## SConsoleVariablesEditorList::RestorePreviousListItemData

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/List/SConsoleVariablesEditorList.h, строка 178 · prototype

```
void SConsoleVariablesEditorList::RestorePreviousListItemData()
```

[Разбор связанной реализации](symbols-0166.md#sym-165633)

<a id="sym-165714"></a>

## SConsoleVariablesEditorList::GenerateTreeView

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/List/SConsoleVariablesEditorList.h, строка 179 · prototype

```
void SConsoleVariablesEditorList::GenerateTreeView(const bool bSkipExecutionOfCachedCommands=true)
```

[Разбор связанной реализации](symbols-0166.md#sym-165635)

<a id="sym-165715"></a>

## SConsoleVariablesEditorList::FindVisibleTreeViewObjects

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/List/SConsoleVariablesEditorList.h, строка 180 · prototype

```
void SConsoleVariablesEditorList::FindVisibleTreeViewObjects()
```

[Разбор связанной реализации](symbols-0166.md#sym-165639)

<a id="sym-165716"></a>

## SConsoleVariablesEditorList::FindVisibleObjectsAndRequestTreeRefresh

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/List/SConsoleVariablesEditorList.h, строка 181 · prototype

```
void SConsoleVariablesEditorList::FindVisibleObjectsAndRequestTreeRefresh()
```

[Разбор связанной реализации](symbols-0166.md#sym-165640)

<a id="sym-165717"></a>

## SConsoleVariablesEditorList::OnGetRowChildren

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/List/SConsoleVariablesEditorList.h, строка 183 · prototype

```
void SConsoleVariablesEditorList::OnGetRowChildren(FConsoleVariablesEditorListRowPtr Row,TArray<FConsoleVariablesEditorListRowPtr> & OutChildren) const
```

[Разбор связанной реализации](symbols-0166.md#sym-165641)

<a id="sym-165718"></a>

## SConsoleVariablesEditorList::OnRowChildExpansionChange

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/List/SConsoleVariablesEditorList.h, строка 184 · prototype

```
void SConsoleVariablesEditorList::OnRowChildExpansionChange(FConsoleVariablesEditorListRowPtr Row,const bool bIsExpanded,const bool bIsRecursive=false) const
```

[Разбор связанной реализации](symbols-0166.md#sym-165642)

<a id="sym-165719"></a>

## SConsoleVariablesEditorList::SetChildExpansionRecursively

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/List/SConsoleVariablesEditorList.h, строка 186 · prototype

```
void SConsoleVariablesEditorList::SetChildExpansionRecursively(const FConsoleVariablesEditorListRowPtr & InRow,const bool bNewIsExpanded) const
```

[Разбор связанной реализации](symbols-0166.md#sym-165643)

<a id="sym-165720"></a>

## SConsoleVariablesEditorList::GetActionColumnImage

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/List/SConsoleVariablesEditorList.h, строка 188 · prototype

```
const FSlateBrush * SConsoleVariablesEditorList::GetActionColumnImage() const
```

[Разбор связанной реализации](symbols-0166.md#sym-165644)

<a id="sym-165721"></a>

## SConsoleVariablesEditorList::__anon899362ba0102

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/List/SConsoleVariablesEditorList.h, строка 212 · function

```
SConsoleVariablesEditorList::__anon899362ba0102(const FConsoleVariablesEditorListRowPtr& A, const FConsoleVariablesEditorListRowPtr& B)
```

Лямбда AST · строки 212–214

```
211 Захват лямбды — []
213 Возвращает A->GetSortOrder() < B->GetSortOrder()
```

<a id="sym-165722"></a>

## SConsoleVariablesEditorList::__anon899362ba0202

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/List/SConsoleVariablesEditorList.h, строка 217 · function

```
SConsoleVariablesEditorList::__anon899362ba0202(const FConsoleVariablesEditorListRowPtr& A, const FConsoleVariablesEditorListRowPtr& B)
```

Лямбда AST · строки 217–219

```
216 Захват лямбды — []
218 Возвращает A->GetCommandInfo().Pin()->GetSourceAsText().ToString() < B->GetCommandInfo().Pin()->GetSourceAsText().ToString()
```

<a id="sym-165723"></a>

## SConsoleVariablesEditorList::__anon899362ba0302

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/List/SConsoleVariablesEditorList.h, строка 222 · function

```
SConsoleVariablesEditorList::__anon899362ba0302(const FConsoleVariablesEditorListRowPtr& A, const FConsoleVariablesEditorListRowPtr& B)
```

Лямбда AST · строки 222–224

```
221 Захват лямбды — []
223 Возвращает B->GetCommandInfo().Pin()->GetSourceAsText().ToString() < A->GetCommandInfo().Pin()->GetSourceAsText().ToString()
```

<a id="sym-165724"></a>

## SConsoleVariablesEditorList::__anon899362ba0402

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/List/SConsoleVariablesEditorList.h, строка 227 · function

```
SConsoleVariablesEditorList::__anon899362ba0402(const FConsoleVariablesEditorListRowPtr& A, const FConsoleVariablesEditorListRowPtr& B)
```

Лямбда AST · строки 227–229

```
226 Захват лямбды — []
228 Возвращает A->GetCommandInfo().Pin()->Command < B->GetCommandInfo().Pin()->Command
```

<a id="sym-165725"></a>

## SConsoleVariablesEditorList::__anon899362ba0502

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/List/SConsoleVariablesEditorList.h, строка 232 · function

```
SConsoleVariablesEditorList::__anon899362ba0502(const FConsoleVariablesEditorListRowPtr& A, const FConsoleVariablesEditorListRowPtr& B)
```

Лямбда AST · строки 232–234

```
231 Захват лямбды — []
233 Возвращает B->GetCommandInfo().Pin()->Command < A->GetCommandInfo().Pin()->Command
```

<a id="sym-165726"></a>

## FConsoleVariablesListRowDragDropOp::DRAG_DROP_OPERATOR_TYPE

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/List/SConsoleVariablesEditorListRow.cpp, строка 27 · prototype

```
FConsoleVariablesListRowDragDropOp::DRAG_DROP_OPERATOR_TYPE(FConsoleVariablesListRowDragDropOp,FDecoratedDragDropOp)
```

[Одноимённые определения макроса](macros.md#macro-470)

<a id="sym-165727"></a>

## FConsoleVariablesListRowDragDropOp::New

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/List/SConsoleVariablesEditorListRow.cpp, строка 33 · function

```
TSharedRef<FConsoleVariablesListRowDragDropOp> FConsoleVariablesListRowDragDropOp::New(const TArray<FConsoleVariablesEditorListRowPtr> & InItems)
```

AST · строки 33–61

```
35 Вызывает check(InItems.Num() > 0)
37 Объявляет — TSharedRef<FConsoleVariablesListRowDragDropOp> Operation = MakeShareable( new FConsoleVariablesListRowDragDropOp());
40 Записывает в Operation->DraggedItems значение InItems
42 Записывает в Operation->DefaultHoverIcon значение FAppStyle::Get().GetBrush("Graph.ConnectorFeedback.Error")
45 Если (InItems.Num() == 1)
47   Записывает в Operation->DefaultHoverText значение FText::FromString(InItems[0]->GetCommandInfo().Pin()->Command)
49 Иначе
51   Записывает в Operation->DefaultHoverText значение FText::Format( SConsoleVariablesEditorListRow::MultiDragFormatText, FText::AsNumber(Operation->DraggedItems.Num()) )
58 Вызывает Operation->Construct()
60 Возвращает Operation
```

<a id="sym-165728"></a>

## SConsoleVariablesEditorListRow::Construct

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/List/SConsoleVariablesEditorListRow.cpp, строка 64 · function

```
void SConsoleVariablesEditorListRow::Construct(const FArguments & InArgs,const TSharedRef<STableViewBase> & InOwnerTable,const TWeakPtr<FConsoleVariablesEditorListRow> InRow)
```

AST · строки 64–98

```
68 Вызывает check(InRow.IsValid())
70 Записывает в Item значение InRow
71 Объявляет — const FConsoleVariablesEditorListRowPtr PinnedItem = Item.Pin();
72 Объявляет — const TSharedPtr<FConsoleVariablesEditorCommandInfo> PinnedCommand = PinnedItem->GetCommandInfo().Pin();
74 Вызывает check(PinnedCommand.IsValid())
77 Записывает в FlashAnimation значение FCurveSequence(0.f, FlashAnimationDuration, ECurveEaseFunction::QuadInOut)
79 Вызывает SMultiColumnTableRow<FConsoleVariablesEditorListRowPtr>::Construct( FSuperRowType::FArguments() .Padding(FMargin(0.0f, 1.0f)) .OnCanAcceptDrop(this, &SConsoleVariablesEditorListRow::HandleCanAcceptDrop) .OnAcceptDrop(this, &SConsoleVariablesEditorListRow::HandleAcceptDrop) .OnDragDetected(this, &SConsoleVariablesEditorListRow::HandleDragDetected) .OnDragLeave(this, &SConsoleVariablesEditorListRow::HandleDragLeave) .Style(&FAppStyle::Get().GetWidgetStyle<FTableRowStyle>("TableView.AlternatingRow")), InOwnerTable )
90 Если (PinnedItem->GetShouldFlashOnScrollIntoView())
92   Вызывает FlashRow()
94   Вызывает PinnedItem->SetShouldFlashOnScrollIntoView(false)
97 Вызывает PinnedItem->OnFlashRequested.AddSP(this, &SConsoleVariablesEditorListRow::FlashRow)
```

<a id="sym-165729"></a>

## SConsoleVariablesEditorListRow::OnMouseButtonUp

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/List/SConsoleVariablesEditorListRow.cpp, строка 100 · function

```
FReply SConsoleVariablesEditorListRow::OnMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 100–125

```
102 Если (MouseEvent.GetModifierKeys().IsShiftDown())
104   Объявляет — const FConsoleVariablesEditorListRowPtr PinnedItem = Item.Pin();
105   Объявляет — const TSharedPtr<SConsoleVariablesEditorList> ListView = PinnedItem.IsValid() ? PinnedItem->GetListViewPtr().Pin() : nullptr;
107   Если (ListView.IsValid())
109     Если (MouseEvent.GetEffectingButton() == EKeys::RightMouseButton)
111       Вызывает ListView->CopySelectedValues()
112       Вызывает FlashRow()
113       Возвращает FReply::Handled()
115     Если (MouseEvent.GetEffectingButton() == EKeys::LeftMouseButton)
117       Вызывает ListView->PasteValueToSelectedVariable()
118       Вызывает FlashRow()
119       Возвращает FReply::Handled()
124 Возвращает SMultiColumnTableRow<FConsoleVariablesEditorListRowPtr>::OnMouseButtonUp(MyGeometry, MouseEvent)
```

<a id="sym-165730"></a>

## SConsoleVariablesEditorListRow::GenerateWidgetForColumn

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/List/SConsoleVariablesEditorListRow.cpp, строка 127 · function

```
TSharedRef<SWidget> SConsoleVariablesEditorListRow::GenerateWidgetForColumn(const FName & InColumnName)
```

AST · строки 127–160

```
129 Объявляет — const FConsoleVariablesEditorListRowPtr PinnedItem = Item.Pin();
131 Объявляет — const TSharedPtr<SWidget> CellWidget = GenerateCells(InColumnName, PinnedItem);
133 Объявляет — const TSharedRef<SImage> FlashImage = SNew(SImage) .Image(new FSlateColorBrush(FStyleColors::White)) .Visibility_Raw( this, &SConsoleVariablesEditorListRow::GetFlashImageVisibility) .ColorAndOpacity_Raw( this, &SConsoleVariablesEditorListRow::GetFlashImageColorAndOpacity);
140 Вызывает FlashImages.Add(FlashImage)
142 Возвращает SNew(SOverlay) .Visibility(EVisibility::SelfHitTestInvisible) + SOverlay::Slot() [ FlashImage ] + SOverlay::Slot() [ SNew(SBorder) .HAlign(HAlign_Fill) .VAlign(VAlign_Center) .BorderImage(GetBorderImage(PinnedItem->GetRowType())) [ CellWidget.ToSharedRef() ] ]
```

<a id="sym-165731"></a>

## SConsoleVariablesEditorListRow::~SConsoleVariablesEditorListRow

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/List/SConsoleVariablesEditorListRow.cpp, строка 162 · function

```
SConsoleVariablesEditorListRow::~SConsoleVariablesEditorListRow()
```

AST · строки 162–172

```
164 Вызывает Item.Reset()
165 Вызывает HoverToolTip.Reset()
167 Вызывает FlashImages.Empty()
169 Вызывает ValueChildInputWidget.Reset()
171 Вызывает HoverableWidgetsPtr.Reset()
```

<a id="sym-165732"></a>

## SConsoleVariablesEditorListRow::HandleDragDetected

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/List/SConsoleVariablesEditorListRow.cpp, строка 174 · function

```
FReply SConsoleVariablesEditorListRow::HandleDragDetected(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 174–181

```
176 Объявляет — TArray<FConsoleVariablesEditorListRowPtr> DraggedItems = Item.Pin()->GetSelectedTreeViewItems();
177 Объявляет — TSharedRef<FConsoleVariablesListRowDragDropOp> Operation = FConsoleVariablesListRowDragDropOp::New(DraggedItems);
180 Возвращает FReply::Handled().BeginDragDrop(Operation)
```

<a id="sym-165733"></a>

## SConsoleVariablesEditorListRow::HandleDragLeave

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/List/SConsoleVariablesEditorListRow.cpp, строка 183 · function

```
void SConsoleVariablesEditorListRow::HandleDragLeave(const FDragDropEvent & DragDropEvent)
```

AST · строки 183–190

```
185 Если (TSharedPtr<FConsoleVariablesListRowDragDropOp> Operation = DragDropEvent.GetOperationAs<FConsoleVariablesListRowDragDropOp>())
188   Вызывает Operation->ResetToDefaultToolTip()
```

<a id="sym-165734"></a>

## SConsoleVariablesEditorListRow::HandleCanAcceptDrop

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/List/SConsoleVariablesEditorListRow.cpp, строка 192 · function

```
TOptional<EItemDropZone> SConsoleVariablesEditorListRow::HandleCanAcceptDrop(const FDragDropEvent & DragDropEvent,EItemDropZone DropZone,FConsoleVariablesEditorListRowPtr TargetItem)
```

AST · строки 192–252

```
197 Объявляет — TSharedPtr<FConsoleVariablesListRowDragDropOp> Operation = DragDropEvent.GetOperationAs<FConsoleVariablesListRowDragDropOp>();
200 Если (!Operation.IsValid())
202   Возвращает TOptional<EItemDropZone>()
205 Объявляет — const bool bShouldEvaluateDrop = Item.IsValid() && Item.Pin()->GetListViewPtr().IsValid() && Item.Pin()->GetListViewPtr().Pin()->GetActiveSortingColumnName().IsEqual( SConsoleVariablesEditorList::CustomSortOrderColumnName);
209 Если (!bShouldEvaluateDrop)
211   Вызывает Operation->SetToolTip( LOCTEXT("SortByCustomOrderDrgDropWarning", "Sort by custom order (\"#\") to drag & drop"), FAppStyle::Get().GetBrush("Graph.ConnectorFeedback.Error") )
216   Возвращает TOptional<EItemDropZone>()
219 Объявляет — const bool bIsDropDenied = !TargetItem.IsValid() || Operation->DraggedItems.Num() < 1 || !TargetItem->GetCommandInfo().IsValid() || Operation->DraggedItems.Contains(TargetItem);
222 Объявляет — FString BoolAsString = bIsDropDenied ? "true" : "false";
224 Если (bIsDropDenied)
226   Вызывает Operation->ResetToDefaultToolTip()
228   Возвращает TOptional<EItemDropZone>()
231 Объявляет — FText ItemNameText = FText::FromString(Operation->DraggedItems[0]->GetCommandInfo().Pin()->Command);
233 Если (Operation->DraggedItems.Num() > 1)
235   Записывает в ItemNameText значение FText::Format(MultiDragFormatText, FText::AsNumber(Operation->DraggedItems.Num()))
238 Объявляет — const FText DropPermittedText = FText::Format(InsertFormatText, ItemNameText, DropZone == EItemDropZone::BelowItem ? BelowText : AboveText, FText::FromString(TargetItem->GetCommandInfo().Pin()->Command) );
245 Вызывает Operation->SetToolTip( DropPermittedText, FAppStyle::Get().GetBrush("Graph.ConnectorFeedback.OK") )
251 Возвращает DropZone == EItemDropZone::OntoItem ? EItemDropZone::AboveItem : DropZone
```

<a id="sym-165735"></a>

## SConsoleVariablesEditorListRow::HandleAcceptDrop

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/List/SConsoleVariablesEditorListRow.cpp, строка 254 · function

```
FReply SConsoleVariablesEditorListRow::HandleAcceptDrop(const FDragDropEvent & DragDropEvent,EItemDropZone DropZone,FConsoleVariablesEditorListRowPtr TargetItem)
```

AST · строки 254–302

```
257 Объявляет — TSharedPtr<FConsoleVariablesListRowDragDropOp> Operation = DragDropEvent.GetOperationAs<FConsoleVariablesListRowDragDropOp>();
260 Если (!Operation.IsValid())
262   Возвращает FReply::Unhandled()
265 Объявляет — const TSharedPtr<SConsoleVariablesEditorList> ListView = Item.Pin()->GetListViewPtr().Pin();
267 Объявляет — TArray<FConsoleVariablesEditorListRowPtr> DraggedItems = Operation->DraggedItems;
269 Объявляет — TArray<FConsoleVariablesEditorListRowPtr> AllTreeItemsCopy = ListView->GetTreeViewItems();
271 Перебор — for (FConsoleVariablesEditorListRowPtr DraggedItem : DraggedItems)
273   Если (!DraggedItem.IsValid() || !AllTreeItemsCopy.Contains(DraggedItem))
275     Переходит к следующей итерации — continue;
278   Вызывает AllTreeItemsCopy.Remove(DraggedItem)
281 Объявляет — const int32 TargetIndex = AllTreeItemsCopy.IndexOfByKey(TargetItem);
283 Если (TargetIndex > -1)
285   Цикл — for (int32 ItemIndex = DraggedItems.Num() - 1; ItemIndex >= 0; ItemIndex--)
287     Объявляет — FConsoleVariablesEditorListRowPtr DraggedItem = DraggedItems[ItemIndex];
289     Если (!DraggedItem.IsValid() || AllTreeItemsCopy.Contains(DraggedItem))
291       Переходит к следующей итерации — continue;
294     Вызывает AllTreeItemsCopy.Insert(DraggedItem, DropZone == EItemDropZone::AboveItem ? TargetIndex : TargetIndex + 1)
297   Вызывает ListView->SetTreeViewItems(AllTreeItemsCopy)
298   Вызывает ListView->SetSortOrder()
301 Возвращает FReply::Handled()
```

<a id="sym-165736"></a>

## SConsoleVariablesEditorListRow::FlashRow

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/List/SConsoleVariablesEditorListRow.cpp, строка 304 · function

```
void SConsoleVariablesEditorListRow::FlashRow()
```

AST · строки 304–307

```
306 Вызывает FlashAnimation.Play(this->AsShared())
```

<a id="sym-165737"></a>

## SConsoleVariablesEditorListRow::GetHoverableWidgetsVisibility

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/List/SConsoleVariablesEditorListRow.cpp, строка 309 · function

```
EVisibility SConsoleVariablesEditorListRow::GetHoverableWidgetsVisibility() const
```

AST · строки 309–320

```
311 Объявляет — const FConsoleVariablesEditorListRowPtr RowPtr = Item.Pin();
313 Если (IsHovered() || IsSelected() || (RowPtr.IsValid() && RowPtr->IsGlobalSearch() && RowPtr->IsInPreset()))
316   Возвращает EVisibility::Visible
319 Возвращает EVisibility::Collapsed
```

<a id="sym-165738"></a>

## SConsoleVariablesEditorListRow::GetFlashImageVisibility

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/List/SConsoleVariablesEditorListRow.cpp, строка 322 · function

```
EVisibility SConsoleVariablesEditorListRow::GetFlashImageVisibility() const
```

AST · строки 322–325

```
324 Возвращает FlashAnimation.IsPlaying() ? EVisibility::SelfHitTestInvisible : EVisibility::Hidden
```

<a id="sym-165739"></a>

## SConsoleVariablesEditorListRow::GetFlashImageColorAndOpacity

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/List/SConsoleVariablesEditorListRow.cpp, строка 327 · function

```
FSlateColor SConsoleVariablesEditorListRow::GetFlashImageColorAndOpacity() const
```

AST · строки 327–337

```
329 Если (FlashAnimation.IsPlaying())
332   Объявляет — const float Progress = FMath::Abs(FMath::Abs((FlashAnimation.GetLerp() - 0.5f) * 2) - 1);
333   Возвращает FLinearColor::LerpUsingHSV(FLinearColor::Transparent, FlashColor, Progress)
336 Возвращает FLinearColor::Transparent
```

<a id="sym-165740"></a>

## SConsoleVariablesEditorListRow::GetBorderImage

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/List/SConsoleVariablesEditorListRow.cpp, строка 339 · function

```
const FSlateBrush * SConsoleVariablesEditorListRow::GetBorderImage(const FConsoleVariablesEditorListRow::EConsoleVariablesEditorListRowType InRowType)
```

AST · строки 339–353

```
342 Выбор ветви — switch (InRowType)
344   Ветка FConsoleVariablesEditorListRow::CommandGroup
345     Возвращает FConsoleVariablesEditorStyle::Get().GetBrush("ConsoleVariablesEditor.CommandGroupBorder")
347   Ветка FConsoleVariablesEditorListRow::HeaderRow
348     Возвращает FConsoleVariablesEditorStyle::Get().GetBrush("ConsoleVariablesEditor.HeaderRowBorder")
350   Ветка default
351     Возвращает FConsoleVariablesEditorStyle::Get().GetBrush("ConsoleVariablesEditor.DefaultBorder")
```

<a id="sym-165741"></a>

## SConsoleVariablesEditorListRow::GenerateCells

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/List/SConsoleVariablesEditorListRow.cpp, строка 355 · function

```
TSharedRef<SWidget> SConsoleVariablesEditorListRow::GenerateCells(const FName & InColumnName,const TSharedPtr<FConsoleVariablesEditorListRow> PinnedItem)
```

AST · строки 355–433

```
359 Если (InColumnName.IsEqual(SConsoleVariablesEditorList::CustomSortOrderColumnName))
361   Возвращает SNew(STextBlock) .Visibility(EVisibility::SelfHitTestInvisible) .Justification(ETextJustify::Center) .Text_Lambda([this, PinnedItem]() { return FText::AsNumber(PinnedItem->GetSortOrder() + 1); })
369 Если (InColumnName.IsEqual(SConsoleVariablesEditorList::CheckBoxColumnName))
371   Возвращает SNew(SBox) .Visibility(EVisibility::SelfHitTestInvisible) .HAlign(HAlign_Center) .Padding(FMargin(1,0,0,0)) [ SNew(SCheckBox) .HAlign(HAlign_Center) .IsChecked_Raw(this, &SConsoleVariablesEditorListRow::GetCheckboxState) .OnCheckStateChanged_Raw(this, &SConsoleVariablesEditorListRow::OnCheckboxStateChange) .Visibility(Item.Pin()->GetCommandInfo().Pin()->ObjectType == FConsoleVariablesEditorCommandInfo::EConsoleObjectType::Variable ? EVisibility::Visible : EVisibility::Collapsed) ]
386 Если (InColumnName.IsEqual(SConsoleVariablesEditorList::VariableNameColumnName))
388   Если (!HoverToolTip.IsValid())
390     Записывает в HoverToolTip значение SConsoleVariablesEditorTooltipWidget::MakeTooltip( PinnedItem->GetCommandInfo().Pin()->Command, PinnedItem->GetCommandInfo().Pin()->GetHelpText())
394   Возвращает SNew(SBox) .Visibility(EVisibility::SelfHitTestInvisible) .HAlign(HAlign_Left) .VAlign(VAlign_Center) .Padding(FMargin(TextBlockLeftPadding, 0.f, 0.f, 0.f)) [ SNew(STextBlock) .Visibility(EVisibility::Visible) .Justification(ETextJustify::Left) .Text(FText::FromString(PinnedItem->GetCommandInfo().Pin()->Command)) .ToolTip(HoverToolTip) ]
407 Если (InColumnName.IsEqual(SConsoleVariablesEditorList::ValueColumnName))
409   Возвращает GenerateValueCellWidget(PinnedItem)
411 Если (InColumnName.IsEqual(SConsoleVariablesEditorList::SourceColumnName))
413   Возвращает SNew(SBox) .Visibility(EVisibility::HitTestInvisible) .HAlign(HAlign_Left) .VAlign(VAlign_Center) .Padding(FMargin(TextBlockLeftPadding, 0.f, 0.f, 0.f)) [ SNew(STextBlock) .Text_Lambda([this]() { return Item.Pin()->GetCommandInfo().Pin()->GetSourceAsText(); }) ]
426 Если (InColumnName.IsEqual(SConsoleVariablesEditorList::ActionButtonColumnName))
428   Возвращает SNew(SConsoleVariablesEditorListRowHoverWidgets, Item) .Visibility(this, &SConsoleVariablesEditorListRow::GetHoverableWidgetsVisibility)
432 Возвращает SNullWidget::NullWidget
```

<a id="sym-165742"></a>

## SConsoleVariablesEditorListRow::GenerateCells::__anonb4e91fed0102

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/List/SConsoleVariablesEditorListRow.cpp, строка 365 · function

```
SConsoleVariablesEditorListRow::GenerateCells::__anonb4e91fed0102()
```

Лямбда AST · строки 365–367

```
364 Захват лямбды — [this, PinnedItem]
366 Возвращает FText::AsNumber(PinnedItem->GetSortOrder() + 1)
```

<a id="sym-165743"></a>

## SConsoleVariablesEditorListRow::GenerateCells::__anonb4e91fed0202

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/List/SConsoleVariablesEditorListRow.cpp, строка 421 · function

```
SConsoleVariablesEditorListRow::GenerateCells::__anonb4e91fed0202()
```

Лямбда AST · строки 421–423

```
420 Захват лямбды — [this]
422 Возвращает Item.Pin()->GetCommandInfo().Pin()->GetSourceAsText()
```

<a id="sym-165744"></a>

## SConsoleVariablesEditorListRow::GetCheckboxState

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/List/SConsoleVariablesEditorListRow.cpp, строка 435 · function

```
ECheckBoxState SConsoleVariablesEditorListRow::GetCheckboxState() const
```

AST · строки 435–450

```
438 Если (Item.Pin()->GetCommandInfo().Pin()->ObjectType != FConsoleVariablesEditorCommandInfo::EConsoleObjectType::Variable)
441   Возвращает ECheckBoxState::Checked
444 Если (ensure(Item.IsValid()))
446   Возвращает Item.Pin()->GetWidgetCheckedState()
449 Возвращает ECheckBoxState::Checked
```

<a id="sym-165745"></a>

## SConsoleVariablesEditorListRow::OnCheckboxStateChange

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/List/SConsoleVariablesEditorListRow.cpp, строка 452 · function

```
void SConsoleVariablesEditorListRow::OnCheckboxStateChange(const ECheckBoxState InNewState) const
```

AST · строки 452–495

```
454 Объявляет — const TSharedPtr<FConsoleVariablesEditorListRow> PinnedItem = Item.Pin();
456 Если (!PinnedItem.IsValid())
458   Завершает вызов без значения
461 Перебор — for (const FConsoleVariablesEditorListRowPtr& RowPtr : PinnedItem->GetRowsAffectedByActions())
463   Если (!RowPtr.IsValid())
465     Переходит к следующей итерации — continue;
468   Если (RowPtr->GetCommandInfo().Pin()->ObjectType != FConsoleVariablesEditorCommandInfo::EConsoleObjectType::Variable)
472     Переходит к следующей итерации — continue;
475   Вызывает RowPtr->SetWidgetCheckedState(InNewState, true)
477   Если (RowPtr->GetRowType() == FConsoleVariablesEditorListRow::SingleCommand)
479     Если (RowPtr->IsRowChecked())
481       Вызывает RowPtr->GetCommandInfo().Pin()->ExecuteCommand(RowPtr->GetCachedValue())
483     Иначе
485       Вызывает RowPtr->ResetToStartupValueAndSource()
490 Если (const TWeakPtr<SConsoleVariablesEditorList> ListView = PinnedItem->GetListViewPtr(); ListView.IsValid())
492   Объявляет — const TSharedPtr<SConsoleVariablesEditorList> PinnedListView = ListView.Pin();
493   Вызывает PinnedListView->OnListItemCheckBoxStateChange(InNewState)
```

<a id="sym-165746"></a>

## SConsoleVariablesEditorListRow::GenerateValueCellWidget

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/List/SConsoleVariablesEditorListRow.cpp, строка 497 · function

```
TSharedRef<SWidget> SConsoleVariablesEditorListRow::GenerateValueCellWidget(const TSharedPtr<FConsoleVariablesEditorListRow> PinnedItem)
```

AST · строки 497–594

```
500 Если (PinnedItem->GetCommandInfo().IsValid())
502   Записывает в ValueChildInputWidget значение SConsoleVariablesEditorListValueInput::GetInputWidget(Item)
503   Объявляет — const TSharedRef<SHorizontalBox> FinalValueWidget = SNew(SHorizontalBox) .ToolTipText_Lambda([this, PinnedItem]() { if (const TSharedPtr<FConsoleVariablesEditorCommandInfo> PinnedCommand = PinnedItem->GetCommandInfo(). Pin(); PinnedCommand.IsValid()) { return FText::Format( ValueWidgetToolTipFormatText, FText::FromString(PinnedItem->GetCachedValue()), FText::FromString(PinnedItem->GetPresetValue()), FText::FromString(PinnedCommand->StartupValueAsString), FConsoleVariablesEditorCommandInfo::ConvertConsoleVariableSetByFlagToText( PinnedCommand->StartupSource) ); } return FText::GetEmpty(); });
524   Операция — FinalValueWidget->AddSlot() .VAlign(VAlign_Center) .Padding(FMargin(2, 0)) [ ValueChildInputWidget.ToSharedRef() ]
531   Операция — FinalValueWidget->AddSlot() .AutoWidth() .VAlign(VAlign_Center) .Padding(FMargin(2, 0)) [ SNew(SButton) .IsFocusable(false) .ToolTipText(FText::Format(RevertButtonFormatText, FText::FromString(PinnedItem->GetPresetValue()))) .ButtonStyle(&FAppStyle::Get().GetWidgetStyle<FButtonStyle>("NoBorder")) .ContentPadding(0) .Visibility_Lambda([this, PinnedItem]() { if (PinnedItem.IsValid() && PinnedItem->GetRowType() == FConsoleVariablesEditorListRow::SingleCommand) { const TSharedPtr<FConsoleVariablesEditorCommandInfo> CommandInfo = PinnedItem->GetCommandInfo().Pin(); if (CommandInfo.IsValid() && CommandInfo->ObjectType == FConsoleVariablesEditorCommandInfo::EConsoleObjectType::Variable) { PinnedItem->SetDoesCurrentValueDifferFromPresetValue( CommandInfo->IsCurrentValueDifferentFromInputValue( PinnedItem->GetPresetValue())); return PinnedItem->IsRowChecked() && PinnedItem-> DoesCurrentValueDifferFromPresetValue() ? EVisibility::Visible : EVisibility::Collapsed; } } return EVisibility::Collapsed; }) .OnClicked_Lambda([this, PinnedItem]() { for (const FConsoleVariablesEditorListRowPtr& RowPtr : PinnedItem->GetRowsAffectedByActions()) { const TSharedPtr<FConsoleVariablesEditorCommandInfo> CommandInfo = PinnedItem->GetCommandInfo().Pin(); if (!CommandInfo.IsValid() || CommandInfo->ObjectType != FConsoleVariablesEditorCommandInfo::EConsoleObjectType::Variable) { continue; } RowPtr->ResetToPresetValue(); } return FReply::Handled(); }) [ SNew(SImage) .Image(FAppStyle::Get().GetBrush("PropertyWindow.DiffersFromDefault")) .ColorAndOpacity(FSlateColor::UseForeground()) ] ]
590   Возвращает FinalValueWidget
593 Возвращает SNullWidget::NullWidget
```

<a id="sym-165747"></a>

## SConsoleVariablesEditorListRow::GenerateValueCellWidget::__anonb4e91fed0302

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/List/SConsoleVariablesEditorListRow.cpp, строка 506 · function

```
SConsoleVariablesEditorListRow::GenerateValueCellWidget::__anonb4e91fed0302()
```

Лямбда AST · строки 506–522

```
505 Захват лямбды — [this, PinnedItem]
507 Если (const TSharedPtr<FConsoleVariablesEditorCommandInfo> PinnedCommand = PinnedItem->GetCommandInfo(). Pin(); PinnedCommand.IsValid())
511   Возвращает FText::Format( ValueWidgetToolTipFormatText, FText::FromString(PinnedItem->GetCachedValue()), FText::FromString(PinnedItem->GetPresetValue()), FText::FromString(PinnedCommand->StartupValueAsString), FConsoleVariablesEditorCommandInfo::ConvertConsoleVariableSetByFlagToText( PinnedCommand->StartupSource) )
521 Возвращает FText::GetEmpty()
```

<a id="sym-165748"></a>

## SConsoleVariablesEditorListRow::GenerateValueCellWidget::__anonb4e91fed0402

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/List/SConsoleVariablesEditorListRow.cpp, строка 542 · function

```
SConsoleVariablesEditorListRow::GenerateValueCellWidget::__anonb4e91fed0402()
```

Лямбда AST · строки 542–564

```
541 Захват лямбды — [this, PinnedItem]
543 Если (PinnedItem.IsValid() && PinnedItem->GetRowType() == FConsoleVariablesEditorListRow::SingleCommand)
546   Объявляет — const TSharedPtr<FConsoleVariablesEditorCommandInfo> CommandInfo = PinnedItem->GetCommandInfo().Pin();
549   Если (CommandInfo.IsValid() && CommandInfo->ObjectType == FConsoleVariablesEditorCommandInfo::EConsoleObjectType::Variable)
552     Вызывает PinnedItem->SetDoesCurrentValueDifferFromPresetValue( CommandInfo->IsCurrentValueDifferentFromInputValue( PinnedItem->GetPresetValue()))
556     Возвращает PinnedItem->IsRowChecked() && PinnedItem-> DoesCurrentValueDifferFromPresetValue() ? EVisibility::Visible : EVisibility::Collapsed
563 Возвращает EVisibility::Collapsed
```

<a id="sym-165749"></a>

## SConsoleVariablesEditorListRow::GenerateValueCellWidget::__anonb4e91fed0502

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/List/SConsoleVariablesEditorListRow.cpp, строка 566 · function

```
SConsoleVariablesEditorListRow::GenerateValueCellWidget::__anonb4e91fed0502()
```

Лямбда AST · строки 566–582

```
565 Захват лямбды — [this, PinnedItem]
567 Перебор — for (const FConsoleVariablesEditorListRowPtr& RowPtr : PinnedItem->GetRowsAffectedByActions())
569   Объявляет — const TSharedPtr<FConsoleVariablesEditorCommandInfo> CommandInfo = PinnedItem->GetCommandInfo().Pin();
572   Если (!CommandInfo.IsValid() || CommandInfo->ObjectType != FConsoleVariablesEditorCommandInfo::EConsoleObjectType::Variable)
575     Переходит к следующей итерации — continue;
578   Вызывает RowPtr->ResetToPresetValue()
581 Возвращает FReply::Handled()
```

<a id="sym-165750"></a>

## SConsoleVariablesEditorListRowHoverWidgets::Construct

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/List/SConsoleVariablesEditorListRow.cpp, строка 596 · function

```
void SConsoleVariablesEditorListRowHoverWidgets::Construct(const FArguments & InArgs,const TWeakPtr<FConsoleVariablesEditorListRow> InRow)
```

AST · строки 596–629

```
599 Вызывает check(InRow.IsValid())
601 Записывает в Item значение InRow
603 Объявляет — const FText ButtonTooltip = LOCTEXT("RemoveCvarTooltip", "Remove cvar from this list and reset its value to the startup value.");
604 Объявляет — const FSlateBrush* ButtonImage = FAppStyle::Get().GetBrush("Icons.Delete");
606 Операция — ChildSlot [ // Action Button SNew(SButton) .ButtonStyle(&FAppStyle::Get().GetWidgetStyle<FButtonStyle>("NoBorder")) .Visibility(EVisibility::Visible) .ToolTipText(this, &SConsoleVariablesEditorListRowHoverWidgets::GetButtonTooltip) .ButtonColorAndOpacity(FStyleColors::Transparent) .ContentPadding(0.f) .OnClicked_Lambda([this]() { return Item.Pin()->OnActionButtonClicked(); }) [ SNew(SScaleBox) [ SNew(SImage) .Visibility(EVisibility::SelfHitTestInvisible) .Image(this, &SConsoleVariablesEditorListRowHoverWidgets::GetButtonImage) .ColorAndOpacity(this, &SConsoleVariablesEditorListRowHoverWidgets::GetActionButtonColorAndOpacity) ] ] ]
```

<a id="sym-165751"></a>

## SConsoleVariablesEditorListRowHoverWidgets::Construct::__anonb4e91fed0602

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/List/SConsoleVariablesEditorListRow.cpp, строка 616 · function

```
SConsoleVariablesEditorListRowHoverWidgets::Construct::__anonb4e91fed0602()
```

Лямбда AST · строки 616–618

```
615 Захват лямбды — [this]
617 Возвращает Item.Pin()->OnActionButtonClicked()
```

<a id="sym-165752"></a>

## SConsoleVariablesEditorListRowHoverWidgets::~SConsoleVariablesEditorListRowHoverWidgets

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/List/SConsoleVariablesEditorListRow.cpp, строка 631 · function

```
SConsoleVariablesEditorListRowHoverWidgets::~SConsoleVariablesEditorListRowHoverWidgets()
```

Передаёт управление Item.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 631–634

```
633 Вызывает Item.Reset()
```

<a id="sym-165753"></a>

## SConsoleVariablesEditorListRowHoverWidgets::GetActionButtonColorAndOpacity

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/List/SConsoleVariablesEditorListRow.cpp, строка 636 · function

```
FSlateColor SConsoleVariablesEditorListRowHoverWidgets::GetActionButtonColorAndOpacity() const
```

AST · строки 636–644

```
638 Если (IsHovered())
640   Возвращает FSlateColor::UseForeground()
643 Возвращает FSlateColor::UseSubduedForeground()
```

<a id="sym-165754"></a>

## SConsoleVariablesEditorListRowHoverWidgets::GetButtonImage

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/List/SConsoleVariablesEditorListRow.cpp, строка 646 · function

```
const FSlateBrush * SConsoleVariablesEditorListRowHoverWidgets::GetButtonImage() const
```

AST · строки 646–657

```
648 Объявляет — const FConsoleVariablesEditorListRowPtr RowPtr = Item.Pin();
649 Если (RowPtr.IsValid() && RowPtr->IsGlobalSearch())
651   Возвращает RowPtr->IsInPreset() ? FAppStyle::Get().GetBrush("Icons.Star") : FConsoleVariablesEditorStyle::Get().GetBrush("ConsoleVariables.Favorite.Outline.Small")
656 Возвращает FAppStyle::Get().GetBrush("Icons.Delete")
```

<a id="sym-165755"></a>

## SConsoleVariablesEditorListRowHoverWidgets::GetButtonTooltip

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/List/SConsoleVariablesEditorListRow.cpp, строка 659 · function

```
FText SConsoleVariablesEditorListRowHoverWidgets::GetButtonTooltip() const
```

AST · строки 659–670

```
661 Объявляет — const FConsoleVariablesEditorListRowPtr RowPtr = Item.Pin();
662 Если (RowPtr.IsValid() && RowPtr->IsGlobalSearch())
664   Возвращает RowPtr->IsInPreset() ? LOCTEXT("RemoveCvarFromPresetTooltip", "Remove this cvar from your current preset.") : LOCTEXT("AddCvarToPresetTooltip", "Add this cvar to your current preset.")
669 Возвращает LOCTEXT("RemoveCvarTooltip", "Remove cvar from this list and reset its value to the startup value.")
```

<a id="sym-165756"></a>

## SConsoleVariablesEditorListRow::SLATE_BEGIN_ARGS

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/List/SConsoleVariablesEditorListRow.h, строка 23 · function

```
SConsoleVariablesEditorListRow::SLATE_BEGIN_ARGS(SConsoleVariablesEditorListRow)
```

AST · строки 23–24

```
24 Пустое тело функции.
```

<a id="sym-165757"></a>

## SConsoleVariablesEditorListRow::SLATE_END_ARGS

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/List/SConsoleVariablesEditorListRow.h, строка 26 · prototype

```
SConsoleVariablesEditorListRow::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-165758"></a>

## SConsoleVariablesEditorListRow::GenerateWidgetForColumn

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/List/SConsoleVariablesEditorListRow.h, строка 30 · prototype

```
TSharedRef<SWidget> SConsoleVariablesEditorListRow::GenerateWidgetForColumn(const FName & InColumnName)
```

[Разбор связанной реализации](symbols-0166.md#sym-165730)

<a id="sym-165759"></a>

## SConsoleVariablesEditorListRow::OnMouseButtonUp

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/List/SConsoleVariablesEditorListRow.h, строка 32 · prototype

```
FReply SConsoleVariablesEditorListRow::OnMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0166.md#sym-165729)

<a id="sym-165760"></a>

## SConsoleVariablesEditorListRow::HandleDragDetected

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/List/SConsoleVariablesEditorListRow.h, строка 36 · prototype

```
FReply SConsoleVariablesEditorListRow::HandleDragDetected(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0166.md#sym-165732)

<a id="sym-165761"></a>

## SConsoleVariablesEditorListRow::HandleDragLeave

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/List/SConsoleVariablesEditorListRow.h, строка 37 · prototype

```
void SConsoleVariablesEditorListRow::HandleDragLeave(const FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-0166.md#sym-165733)

<a id="sym-165762"></a>

## SConsoleVariablesEditorListRow::HandleCanAcceptDrop

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/List/SConsoleVariablesEditorListRow.h, строка 38 · prototype

```
TOptional<EItemDropZone> SConsoleVariablesEditorListRow::HandleCanAcceptDrop(const FDragDropEvent & DragDropEvent,EItemDropZone DropZone,FConsoleVariablesEditorListRowPtr TargetItem)
```

[Разбор связанной реализации](symbols-0166.md#sym-165734)

<a id="sym-165763"></a>

## SConsoleVariablesEditorListRow::HandleAcceptDrop

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/List/SConsoleVariablesEditorListRow.h, строка 39 · prototype

```
FReply SConsoleVariablesEditorListRow::HandleAcceptDrop(const FDragDropEvent & DragDropEvent,EItemDropZone DropZone,FConsoleVariablesEditorListRowPtr TargetItem)
```

[Разбор связанной реализации](symbols-0166.md#sym-165735)

<a id="sym-165764"></a>

## SConsoleVariablesEditorListRow::FlashRow

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/List/SConsoleVariablesEditorListRow.h, строка 41 · prototype

```
void SConsoleVariablesEditorListRow::FlashRow()
```

[Разбор связанной реализации](symbols-0166.md#sym-165736)

<a id="sym-165765"></a>

## SConsoleVariablesEditorListRow::GetHoverableWidgetsVisibility

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/List/SConsoleVariablesEditorListRow.h, строка 43 · prototype

```
EVisibility SConsoleVariablesEditorListRow::GetHoverableWidgetsVisibility() const
```

[Разбор связанной реализации](symbols-0166.md#sym-165737)

<a id="sym-165766"></a>

## SConsoleVariablesEditorListRow::GetFlashImageVisibility

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/List/SConsoleVariablesEditorListRow.h, строка 44 · prototype

```
EVisibility SConsoleVariablesEditorListRow::GetFlashImageVisibility() const
```

[Разбор связанной реализации](symbols-0166.md#sym-165738)

<a id="sym-165767"></a>

## SConsoleVariablesEditorListRow::GetFlashImageColorAndOpacity

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/List/SConsoleVariablesEditorListRow.h, строка 45 · prototype

```
FSlateColor SConsoleVariablesEditorListRow::GetFlashImageColorAndOpacity() const
```

[Разбор связанной реализации](symbols-0166.md#sym-165739)

<a id="sym-165768"></a>

## SConsoleVariablesEditorListRow::GetBorderImage

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/List/SConsoleVariablesEditorListRow.h, строка 47 · prototype

```
const FSlateBrush * SConsoleVariablesEditorListRow::GetBorderImage(const FConsoleVariablesEditorListRow::EConsoleVariablesEditorListRowType InRowType)
```

[Разбор связанной реализации](symbols-0166.md#sym-165740)

<a id="sym-165769"></a>

## SConsoleVariablesEditorListRow::GenerateCells

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/List/SConsoleVariablesEditorListRow.h, строка 49 · prototype

```
TSharedRef<SWidget> SConsoleVariablesEditorListRow::GenerateCells(const FName & InColumnName,const TSharedPtr<FConsoleVariablesEditorListRow> PinnedItem)
```

[Разбор связанной реализации](symbols-0166.md#sym-165741)

<a id="sym-165770"></a>

## SConsoleVariablesEditorListRow::GetCheckboxState

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/List/SConsoleVariablesEditorListRow.h, строка 51 · prototype

```
ECheckBoxState SConsoleVariablesEditorListRow::GetCheckboxState() const
```

[Разбор связанной реализации](symbols-0166.md#sym-165744)

<a id="sym-165771"></a>

## SConsoleVariablesEditorListRow::OnCheckboxStateChange

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/List/SConsoleVariablesEditorListRow.h, строка 52 · prototype

```
void SConsoleVariablesEditorListRow::OnCheckboxStateChange(const ECheckBoxState InNewState) const
```

[Разбор связанной реализации](symbols-0166.md#sym-165745)

<a id="sym-165772"></a>

## SConsoleVariablesEditorListRow::GenerateValueCellWidget

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/List/SConsoleVariablesEditorListRow.h, строка 54 · prototype

```
TSharedRef<SWidget> SConsoleVariablesEditorListRow::GenerateValueCellWidget(const TSharedPtr<FConsoleVariablesEditorListRow> PinnedItem)
```

[Разбор связанной реализации](symbols-0166.md#sym-165746)

<a id="sym-165773"></a>

## SConsoleVariablesEditorListRowHoverWidgets::SLATE_BEGIN_ARGS

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/List/SConsoleVariablesEditorListRow.h, строка 93 · function

```
SConsoleVariablesEditorListRowHoverWidgets::SLATE_BEGIN_ARGS(SConsoleVariablesEditorListRowHoverWidgets)
```

AST · строки 93–94

```
94 Пустое тело функции.
```

<a id="sym-165774"></a>

## SConsoleVariablesEditorListRowHoverWidgets::SLATE_END_ARGS

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/List/SConsoleVariablesEditorListRow.h, строка 96 · prototype

```
SConsoleVariablesEditorListRowHoverWidgets::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-165775"></a>

## SConsoleVariablesEditorListRowHoverWidgets::GetActionButtonColorAndOpacity

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/List/SConsoleVariablesEditorListRow.h, строка 104 · prototype

```
FSlateColor SConsoleVariablesEditorListRowHoverWidgets::GetActionButtonColorAndOpacity() const
```

[Разбор связанной реализации](symbols-0166.md#sym-165753)

<a id="sym-165776"></a>

## SConsoleVariablesEditorListRowHoverWidgets::GetButtonImage

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/List/SConsoleVariablesEditorListRow.h, строка 105 · prototype

```
const FSlateBrush * SConsoleVariablesEditorListRowHoverWidgets::GetButtonImage() const
```

[Разбор связанной реализации](symbols-0166.md#sym-165754)

<a id="sym-165777"></a>

## SConsoleVariablesEditorListRowHoverWidgets::GetButtonTooltip

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/List/SConsoleVariablesEditorListRow.h, строка 106 · prototype

```
FText SConsoleVariablesEditorListRowHoverWidgets::GetButtonTooltip() const
```

[Разбор связанной реализации](symbols-0166.md#sym-165755)

<a id="sym-165778"></a>

## SConsoleVariablesEditorListValueInput::~SConsoleVariablesEditorListValueInput

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/List/SConsoleVariablesEditorListValueInput.cpp, строка 13 · function

```
SConsoleVariablesEditorListValueInput::~SConsoleVariablesEditorListValueInput()
```

Передаёт управление Item.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 13–16

```
15 Вызывает Item.Reset()
```

<a id="sym-165779"></a>

## SConsoleVariablesEditorListValueInput::GetInputWidget

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/List/SConsoleVariablesEditorListValueInput.cpp, строка 18 · function

```
TSharedRef<SConsoleVariablesEditorListValueInput> SConsoleVariablesEditorListValueInput::GetInputWidget(const TWeakPtr<FConsoleVariablesEditorListRow> InRow)
```

AST · строки 18–66

```
21 Объявляет — const FConsoleVariablesEditorListRowPtr PinnedItem = InRow.Pin();
23 Вызывает check(PinnedItem)
25 Если (PinnedItem->GetCommandInfo().IsValid())
27   Объявляет — const TSharedPtr<FConsoleVariablesEditorCommandInfo> PinnedInfo = PinnedItem->GetCommandInfo().Pin();
29   Если (const IConsoleVariable* Variable = PinnedInfo->GetConsoleVariablePtr())
31     Если (Variable->IsVariableFloat())
33       Возвращает SNew(SConsoleVariablesEditorListValueInput_Float, InRow)
36     Если (Variable->IsVariableBool())
38       Возвращает SNew(SConsoleVariablesEditorListValueInput_Bool, InRow)
41     Если (Variable->IsVariableInt())
43       Возвращает SNew(SConsoleVariablesEditorListValueInput_Int, InRow)
46     Если (Variable->IsVariableString())
48       Возвращает SNew(SConsoleVariablesEditorListValueInput_String, InRow)
52     Если (PinnedInfo->Command.Contains("showflag", ESearchCase::IgnoreCase))
54       Возвращает SNew(SConsoleVariablesEditorListValueInput_Int, InRow, true)
59   Объявляет — const FString CachedValue = PinnedItem->GetCachedValue();
60   Возвращает SNew(SConsoleVariablesEditorListValueInput_Command, InRow, CachedValue.IsEmpty() ? PinnedItem->GetPresetValue() : CachedValue)
65 Возвращает SNew(SConsoleVariablesEditorListValueInput_String, InRow)
```

<a id="sym-165780"></a>

## SConsoleVariablesEditorListValueInput::IsRowChecked

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/List/SConsoleVariablesEditorListValueInput.cpp, строка 68 · function

```
bool SConsoleVariablesEditorListValueInput::IsRowChecked() const
```

AST · строки 68–71

```
70 Возвращает Item.Pin()->IsRowChecked()
```

<a id="sym-165781"></a>

## SConsoleVariablesEditorListValueInput_Float::Construct

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/List/SConsoleVariablesEditorListValueInput.cpp, строка 73 · function

```
void SConsoleVariablesEditorListValueInput_Float::Construct(const FArguments & InArgs,const TWeakPtr<FConsoleVariablesEditorListRow> InRow)
```

AST · строки 73–114

```
76 Вызывает check (InRow.IsValid())
78 Записывает в Item значение InRow
80 Записывает в ProjectSettingsPtr значение GetMutableDefault<UConsoleVariablesEditorProjectSettings>()
82 Операция — ChildSlot [ SAssignNew(InputWidget, SSpinBox<float>) .MaxFractionalDigits(3) .Value_Lambda([this] { check (Item.IsValid()); if (Item.Pin()->GetWidgetCheckedState() == ECheckBoxState::Checked || (ProjectSettingsPtr && ProjectSettingsPtr->UncheckedRowDisplayType == EConsoleVariablesEditorRowDisplayType::ShowCurrentValue)) { if (const IConsoleVariable* AsVariable = Item.Pin()->GetCommandInfo().Pin()->GetConsoleVariablePtr()) { return FCString::Atof(*FString::SanitizeFloat(AsVariable->GetFloat())); } } return FCString::Atof(*Item.Pin()->GetCachedValue()); }) .OnValueChanged(this, &SConsoleVariablesEditorListValueInput_Float::OnSliderAffected, false) .OnValueCommitted_Lambda([this] (const float InValue, ETextCommit::Type CommitType) { if (CommitType != ETextCommit::Default) { OnSliderAffected(InValue, true); } }) .IsEnabled(this, &SConsoleVariablesEditorListValueInput::IsRowChecked) ]
113 Вызывает Item.Pin()->SetCachedValue(GetInputValueAsString())
```

<a id="sym-165782"></a>

## SConsoleVariablesEditorListValueInput_Float::Construct::__anon55e265e20102

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/List/SConsoleVariablesEditorListValueInput.cpp, строка 87 · function

```
SConsoleVariablesEditorListValueInput_Float::Construct::__anon55e265e20102
```

Лямбда AST · строки 87–101

```
86 Захват лямбды — [this]
88 Вызывает check (Item.IsValid())
90 Если (Item.Pin()->GetWidgetCheckedState() == ECheckBoxState::Checked || (ProjectSettingsPtr && ProjectSettingsPtr->UncheckedRowDisplayType == EConsoleVariablesEditorRowDisplayType::ShowCurrentValue))
94   Если (const IConsoleVariable* AsVariable = Item.Pin()->GetCommandInfo().Pin()->GetConsoleVariablePtr())
96     Возвращает FCString::Atof(*FString::SanitizeFloat(AsVariable->GetFloat()))
100 Возвращает FCString::Atof(*Item.Pin()->GetCachedValue())
```

<a id="sym-165783"></a>

## SConsoleVariablesEditorListValueInput_Float::Construct::__anon55e265e20202

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/List/SConsoleVariablesEditorListValueInput.cpp, строка 104 · function

```
SConsoleVariablesEditorListValueInput_Float::Construct::__anon55e265e20202(const float InValue, ETextCommit::Type CommitType)
```

Лямбда AST · строки 104–109

```
103 Захват лямбды — [this]
105 Если (CommitType != ETextCommit::Default)
107   Вызывает OnSliderAffected(InValue, true)
```

<a id="sym-165784"></a>

## SConsoleVariablesEditorListValueInput_Float::~SConsoleVariablesEditorListValueInput_Float

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/List/SConsoleVariablesEditorListValueInput.cpp, строка 116 · function

```
SConsoleVariablesEditorListValueInput_Float::~SConsoleVariablesEditorListValueInput_Float()
```

Передаёт управление InputWidget.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 116–119

```
118 Вызывает InputWidget.Reset()
```

<a id="sym-165785"></a>

## SConsoleVariablesEditorListValueInput_Float::SetInputValue

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/List/SConsoleVariablesEditorListValueInput.cpp, строка 121 · function

```
void SConsoleVariablesEditorListValueInput_Float::SetInputValue(const FString & InValueAsString)
```

AST · строки 121–124

```
123 Вызывает InputWidget->SetValue(FCString::Atof(*InValueAsString))
```

<a id="sym-165786"></a>

## SConsoleVariablesEditorListValueInput_Float::GetInputValueAsString

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/List/SConsoleVariablesEditorListValueInput.cpp, строка 126 · function

```
FString SConsoleVariablesEditorListValueInput_Float::GetInputValueAsString()
```

AST · строки 126–129

```
128 Возвращает FString::SanitizeFloat(GetInputValue())
```

<a id="sym-165787"></a>

## SConsoleVariablesEditorListValueInput_Float::GetInputValue

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/List/SConsoleVariablesEditorListValueInput.cpp, строка 131 · function

```
float SConsoleVariablesEditorListValueInput_Float::GetInputValue() const
```

Возвращает результат InputWidget->GetValue без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 131–134

```
133 Возвращает InputWidget->GetValue()
```

<a id="sym-165788"></a>

## SConsoleVariablesEditorListValueInput_Float::OnSliderAffected

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/List/SConsoleVariablesEditorListValueInput.cpp, строка 136 · function

```
void SConsoleVariablesEditorListValueInput_Float::OnSliderAffected(const float InValue,const bool bPrintCommand)
```

AST · строки 136–157

```
138 Если (!Item.IsValid())
140   Завершает вызов без значения
143 Объявляет — const TSharedPtr<FConsoleVariablesEditorListRow> PinnedItem = Item.Pin();
145 Объявляет — const FString ValueAsString = FString::SanitizeFloat(InValue);
147 Перебор — for (const FConsoleVariablesEditorListRowPtr& RowPtr : PinnedItem->GetRowsAffectedByActions())
149   Если (RowPtr->GetCommandInfo().Pin()->ObjectType != FConsoleVariablesEditorCommandInfo::EConsoleObjectType::Variable)
151     Переходит к следующей итерации — continue;
154   Вызывает RowPtr->GetCommandInfo().Pin()->ExecuteCommand(ValueAsString, true, true, !bPrintCommand)
155   Вызывает RowPtr->SetCachedValue(ValueAsString)
```

<a id="sym-165789"></a>

## SConsoleVariablesEditorListValueInput_Int::Construct

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/List/SConsoleVariablesEditorListValueInput.cpp, строка 159 · function

```
void SConsoleVariablesEditorListValueInput_Int::Construct(const FArguments & InArgs,const TWeakPtr<FConsoleVariablesEditorListRow> InRow,const bool bIsShowFlag)
```

AST · строки 159–211

```
163 Вызывает check (InRow.IsValid())
165 Записывает в Item значение InRow
167 Записывает в ProjectSettingsPtr значение GetMutableDefault<UConsoleVariablesEditorProjectSettings>()
169 Операция — ChildSlot [ SAssignNew(InputWidget, SSpinBox<int32>) .Style(&FAppStyle::Get().GetWidgetStyle<FSpinBoxStyle>("NumericEntrySpinBox")) .Value_Lambda([this] { check (Item.IsValid()); if (Item.Pin()->GetWidgetCheckedState() == ECheckBoxState::Checked || (ProjectSettingsPtr && ProjectSettingsPtr->UncheckedRowDisplayType == EConsoleVariablesEditorRowDisplayType::ShowCurrentValue)) { if (const IConsoleVariable* AsVariable = Item.Pin()->GetCommandInfo().Pin()->GetConsoleVariablePtr()) { return FCString::Atoi(*AsVariable->GetString()); } } return FCString::Atoi(*Item.Pin()->GetCachedValue()); }) .OnValueChanged(this, &SConsoleVariablesEditorListValueInput_Int::OnSliderAffected, false) .OnValueCommitted_Lambda([this] (const int32 InValue, ETextCommit::Type CommitType) { if (CommitType != ETextCommit::Default) { OnSliderAffected(InValue, true); } }) .IsEnabled(this, &SConsoleVariablesEditorListValueInput::IsRowChecked) ]
200 Если (bIsShowFlag)
202   Вызывает InputWidget->SetMinSliderValue(0)
203   Вызывает InputWidget->SetMaxSliderValue(2)
205   Объявляет — const int32 PresetValue = FCString::Atoi(*Item.Pin()->GetPresetValue());
207   Вызывает Item.Pin()->SetPresetValue(FString::FromInt(FMath::Clamp(PresetValue, 0, 2)))
210 Вызывает Item.Pin()->SetCachedValue(GetInputValueAsString())
```

<a id="sym-165790"></a>

## SConsoleVariablesEditorListValueInput_Int::Construct::__anon55e265e20302

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/List/SConsoleVariablesEditorListValueInput.cpp, строка 174 · function

```
SConsoleVariablesEditorListValueInput_Int::Construct::__anon55e265e20302
```

Лямбда AST · строки 174–188

```
173 Захват лямбды — [this]
175 Вызывает check (Item.IsValid())
177 Если (Item.Pin()->GetWidgetCheckedState() == ECheckBoxState::Checked || (ProjectSettingsPtr && ProjectSettingsPtr->UncheckedRowDisplayType == EConsoleVariablesEditorRowDisplayType::ShowCurrentValue))
181   Если (const IConsoleVariable* AsVariable = Item.Pin()->GetCommandInfo().Pin()->GetConsoleVariablePtr())
183     Возвращает FCString::Atoi(*AsVariable->GetString())
187 Возвращает FCString::Atoi(*Item.Pin()->GetCachedValue())
```

<a id="sym-165791"></a>

## SConsoleVariablesEditorListValueInput_Int::Construct::__anon55e265e20402

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/List/SConsoleVariablesEditorListValueInput.cpp, строка 191 · function

```
SConsoleVariablesEditorListValueInput_Int::Construct::__anon55e265e20402(const int32 InValue, ETextCommit::Type CommitType)
```

Лямбда AST · строки 191–196

```
190 Захват лямбды — [this]
192 Если (CommitType != ETextCommit::Default)
194   Вызывает OnSliderAffected(InValue, true)
```

<a id="sym-165792"></a>

## SConsoleVariablesEditorListValueInput_Int::~SConsoleVariablesEditorListValueInput_Int

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/List/SConsoleVariablesEditorListValueInput.cpp, строка 213 · function

```
SConsoleVariablesEditorListValueInput_Int::~SConsoleVariablesEditorListValueInput_Int()
```

Передаёт управление InputWidget.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 213–216

```
215 Вызывает InputWidget.Reset()
```

<a id="sym-165793"></a>

## SConsoleVariablesEditorListValueInput_Int::SetInputValue

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/List/SConsoleVariablesEditorListValueInput.cpp, строка 218 · function

```
void SConsoleVariablesEditorListValueInput_Int::SetInputValue(const FString & InValueAsString)
```

AST · строки 218–237

```
220 Если (InValueAsString.IsNumeric())
222   Вызывает InputWidget->SetValue(FCString::Atoi(*InValueAsString))
224 Иначе
226   Вызывает InputWidget->SetValue(2)
228   Если (InValueAsString.TrimStartAndEnd().ToLower() == "true")
230     Вызывает InputWidget->SetValue(1)
232   Иначе
232     Если (InValueAsString.TrimStartAndEnd().ToLower() == "false")
234       Вызывает InputWidget->SetValue(0)
```

<a id="sym-165794"></a>

## SConsoleVariablesEditorListValueInput_Int::GetInputValueAsString

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/List/SConsoleVariablesEditorListValueInput.cpp, строка 239 · function

```
FString SConsoleVariablesEditorListValueInput_Int::GetInputValueAsString()
```

AST · строки 239–242

```
241 Возвращает FString::FromInt(GetInputValue())
```

<a id="sym-165795"></a>

## SConsoleVariablesEditorListValueInput_Int::GetInputValue

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/List/SConsoleVariablesEditorListValueInput.cpp, строка 244 · function

```
int32 SConsoleVariablesEditorListValueInput_Int::GetInputValue() const
```

Возвращает результат InputWidget->GetValue без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 244–247

```
246 Возвращает InputWidget->GetValue()
```

<a id="sym-165796"></a>

## SConsoleVariablesEditorListValueInput_Int::OnSliderAffected

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/List/SConsoleVariablesEditorListValueInput.cpp, строка 249 · function

```
void SConsoleVariablesEditorListValueInput_Int::OnSliderAffected(const int32 InValue,const bool bPrintCommand)
```

AST · строки 249–282

```
251 Если (!Item.IsValid())
253   Завершает вызов без значения
256 Объявляет — const TSharedPtr<FConsoleVariablesEditorListRow> PinnedItem = Item.Pin();
258 Объявляет — const FString ValueAsString = FString::FromInt(InValue);
260 Перебор — for (const FConsoleVariablesEditorListRowPtr& RowPtr : PinnedItem->GetRowsAffectedByActions())
262   Если (RowPtr->GetCommandInfo().Pin()->ObjectType != FConsoleVariablesEditorCommandInfo::EConsoleObjectType::Variable)
264     Переходит к следующей итерации — continue;
267   Если (!RowPtr->GetCachedValue().Equals(ValueAsString))
269     Вызывает RowPtr->GetCommandInfo().Pin()->ExecuteCommand(ValueAsString, true, true, !bPrintCommand)
270     Вызывает RowPtr->SetCachedValue(ValueAsString)
272     Переходит к следующей итерации — continue;
277   Если (bPrintCommand)
279     Вызывает RowPtr->GetCommandInfo().Pin()->PrintCommandOrVariable()
```

<a id="sym-165797"></a>

## SConsoleVariablesEditorListValueInput_String::Construct

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/List/SConsoleVariablesEditorListValueInput.cpp, строка 284 · function

```
void SConsoleVariablesEditorListValueInput_String::Construct(const FArguments & InArgs,const TWeakPtr<FConsoleVariablesEditorListRow> InRow)
```

AST · строки 284–338

```
287 Вызывает check (InRow.IsValid())
289 Записывает в Item значение InRow
291 Записывает в ProjectSettingsPtr значение GetMutableDefault<UConsoleVariablesEditorProjectSettings>()
293 Операция — ChildSlot [ SAssignNew(InputWidget, SEditableTextBox) .Text_Lambda([this] { check (Item.IsValid()); if (Item.Pin()->GetWidgetCheckedState() == ECheckBoxState::Checked || (ProjectSettingsPtr && ProjectSettingsPtr->UncheckedRowDisplayType == EConsoleVariablesEditorRowDisplayType::ShowCurrentValue)) { if (const IConsoleVariable* AsVariable = Item.Pin()->GetCommandInfo().Pin()->GetConsoleVariablePtr()) { return FText::FromString(*AsVariable->GetString()); } } return FText::FromString(Item.Pin()->GetCachedValue()); }) .OnTextCommitted_Lambda([this] (const FText& InValue, ETextCommit::Type InTextCommitType) { check (Item.IsValid()); const TSharedPtr<FConsoleVariablesEditorListRow> PinnedItem = Item.Pin(); const FString ValueAsString = InValue.ToString(); for (const FConsoleVariablesEditorListRowPtr& RowPtr : PinnedItem->GetRowsAffectedByActions()) { if (RowPtr->GetCommandInfo().Pin()->ObjectType != FConsoleVariablesEditorCommandInfo::EConsoleObjectType::Variable) { continue; } if (!RowPtr->GetCachedValue().Equals(ValueAsString)) { RowPtr->GetCommandInfo().Pin()->ExecuteCommand(ValueAsString); RowPtr->SetCachedValue(ValueAsString); } } }) .IsEnabled(this, &SConsoleVariablesEditorListValueInput::IsRowChecked) ]
337 Вызывает Item.Pin()->SetCachedValue(GetInputValueAsString())
```

<a id="sym-165798"></a>

## SConsoleVariablesEditorListValueInput_String::Construct::__anon55e265e20502

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/List/SConsoleVariablesEditorListValueInput.cpp, строка 297 · function

```
SConsoleVariablesEditorListValueInput_String::Construct::__anon55e265e20502
```

Лямбда AST · строки 297–311

```
296 Захват лямбды — [this]
298 Вызывает check (Item.IsValid())
300 Если (Item.Pin()->GetWidgetCheckedState() == ECheckBoxState::Checked || (ProjectSettingsPtr && ProjectSettingsPtr->UncheckedRowDisplayType == EConsoleVariablesEditorRowDisplayType::ShowCurrentValue))
304   Если (const IConsoleVariable* AsVariable = Item.Pin()->GetCommandInfo().Pin()->GetConsoleVariablePtr())
306     Возвращает FText::FromString(*AsVariable->GetString())
310 Возвращает FText::FromString(Item.Pin()->GetCachedValue())
```

<a id="sym-165799"></a>

## SConsoleVariablesEditorListValueInput_String::Construct::__anon55e265e20602

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/List/SConsoleVariablesEditorListValueInput.cpp, строка 313 · function

```
SConsoleVariablesEditorListValueInput_String::Construct::__anon55e265e20602(const FText& InValue, ETextCommit::Type InTextCommitType)
```

Лямбда AST · строки 313–333

```
312 Захват лямбды — [this]
314 Вызывает check (Item.IsValid())
316 Объявляет — const TSharedPtr<FConsoleVariablesEditorListRow> PinnedItem = Item.Pin();
318 Объявляет — const FString ValueAsString = InValue.ToString();
320 Перебор — for (const FConsoleVariablesEditorListRowPtr& RowPtr : PinnedItem->GetRowsAffectedByActions())
322   Если (RowPtr->GetCommandInfo().Pin()->ObjectType != FConsoleVariablesEditorCommandInfo::EConsoleObjectType::Variable)
324     Переходит к следующей итерации — continue;
327   Если (!RowPtr->GetCachedValue().Equals(ValueAsString))
329     Вызывает RowPtr->GetCommandInfo().Pin()->ExecuteCommand(ValueAsString)
330     Вызывает RowPtr->SetCachedValue(ValueAsString)
```

<a id="sym-165800"></a>

## SConsoleVariablesEditorListValueInput_String::~SConsoleVariablesEditorListValueInput_String

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/List/SConsoleVariablesEditorListValueInput.cpp, строка 340 · function

```
SConsoleVariablesEditorListValueInput_String::~SConsoleVariablesEditorListValueInput_String()
```

Передаёт управление InputWidget.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 340–343

```
342 Вызывает InputWidget.Reset()
```

<a id="sym-165801"></a>

## SConsoleVariablesEditorListValueInput_String::SetInputValue

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/List/SConsoleVariablesEditorListValueInput.cpp, строка 345 · function

```
void SConsoleVariablesEditorListValueInput_String::SetInputValue(const FString & InValueAsString)
```

AST · строки 345–348

```
347 Вызывает InputWidget->SetText(FText::FromString(InValueAsString))
```

<a id="sym-165802"></a>

## SConsoleVariablesEditorListValueInput_String::GetInputValueAsString

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/List/SConsoleVariablesEditorListValueInput.cpp, строка 350 · function

```
FString SConsoleVariablesEditorListValueInput_String::GetInputValueAsString()
```

Возвращает результат GetInputValue без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 350–353

```
352 Возвращает GetInputValue()
```

<a id="sym-165803"></a>

## SConsoleVariablesEditorListValueInput_String::GetInputValue

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/List/SConsoleVariablesEditorListValueInput.cpp, строка 355 · function

```
FString SConsoleVariablesEditorListValueInput_String::GetInputValue() const
```

AST · строки 355–358

```
357 Возвращает InputWidget->GetText().ToString()
```

<a id="sym-165804"></a>

## SConsoleVariablesEditorListValueInput_Bool::Construct

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/List/SConsoleVariablesEditorListValueInput.cpp, строка 360 · function

```
void SConsoleVariablesEditorListValueInput_Bool::Construct(const FArguments & InArgs,const TWeakPtr<FConsoleVariablesEditorListRow> InRow)
```

AST · строки 360–404

```
363 Вызывает check (InRow.IsValid())
365 Записывает в Item значение InRow
367 Записывает в ProjectSettingsPtr значение GetMutableDefault<UConsoleVariablesEditorProjectSettings>()
369 Операция — ChildSlot [ SAssignNew(InputWidget, SButton) .OnClicked_Lambda([this] () { const bool bValueAsBool = GetInputValue(); SetInputValue(!bValueAsBool); return FReply::Handled(); }) .IsEnabled(this, &SConsoleVariablesEditorListValueInput::IsRowChecked) [ SAssignNew(ButtonText, STextBlock) .Justification(ETextJustify::Center) .Text_Lambda([this]() { check (Item.IsValid()); if (Item.Pin()->GetWidgetCheckedState() == ECheckBoxState::Checked || (ProjectSettingsPtr && ProjectSettingsPtr->UncheckedRowDisplayType == EConsoleVariablesEditorRowDisplayType::ShowCurrentValue)) { if (const IConsoleVariable* AsVariable = Item.Pin()->GetCommandInfo().Pin()->GetConsoleVariablePtr()) { return FText::FromString(AsVariable->GetString()); } } return FText::FromString(Item.Pin()->GetCachedValue()); }) ] ]
403 Вызывает Item.Pin()->SetCachedValue(GetInputValueAsString())
```

<a id="sym-165805"></a>

## SConsoleVariablesEditorListValueInput_Bool::Construct::__anon55e265e20702

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/List/SConsoleVariablesEditorListValueInput.cpp, строка 373 · function

```
SConsoleVariablesEditorListValueInput_Bool::Construct::__anon55e265e20702()
```

Лямбда AST · строки 373–379

```
372 Захват лямбды — [this]
374 Объявляет — const bool bValueAsBool = GetInputValue();
376 Вызывает SetInputValue(!bValueAsBool)
378 Возвращает FReply::Handled()
```

<a id="sym-165806"></a>

## SConsoleVariablesEditorListValueInput_Bool::Construct::__anon55e265e20802

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/List/SConsoleVariablesEditorListValueInput.cpp, строка 385 · function

```
SConsoleVariablesEditorListValueInput_Bool::Construct::__anon55e265e20802()
```

Лямбда AST · строки 385–399

```
384 Захват лямбды — [this]
386 Вызывает check (Item.IsValid())
388 Если (Item.Pin()->GetWidgetCheckedState() == ECheckBoxState::Checked || (ProjectSettingsPtr && ProjectSettingsPtr->UncheckedRowDisplayType == EConsoleVariablesEditorRowDisplayType::ShowCurrentValue))
392   Если (const IConsoleVariable* AsVariable = Item.Pin()->GetCommandInfo().Pin()->GetConsoleVariablePtr())
394     Возвращает FText::FromString(AsVariable->GetString())
398 Возвращает FText::FromString(Item.Pin()->GetCachedValue())
```

<a id="sym-165807"></a>

## SConsoleVariablesEditorListValueInput_Bool::~SConsoleVariablesEditorListValueInput_Bool

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/List/SConsoleVariablesEditorListValueInput.cpp, строка 406 · function

```
SConsoleVariablesEditorListValueInput_Bool::~SConsoleVariablesEditorListValueInput_Bool()
```

AST · строки 406–410

```
408 Вызывает InputWidget.Reset()
409 Вызывает ButtonText.Reset()
```

<a id="sym-165808"></a>

## SConsoleVariablesEditorListValueInput_Bool::SetInputValue

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/List/SConsoleVariablesEditorListValueInput.cpp, строка 412 · function

```
void SConsoleVariablesEditorListValueInput_Bool::SetInputValue(const FString & InValueAsString)
```

AST · строки 412–434

```
414 Если (!Item.IsValid())
416   Завершает вызов без значения
419 Объявляет — const TSharedPtr<FConsoleVariablesEditorListRow> PinnedItem = Item.Pin();
421 Перебор — for (const FConsoleVariablesEditorListRowPtr& RowPtr : PinnedItem->GetRowsAffectedByActions())
423   Если (RowPtr->GetCommandInfo().Pin()->ObjectType != FConsoleVariablesEditorCommandInfo::EConsoleObjectType::Variable)
425     Переходит к следующей итерации — continue;
428   Если (!RowPtr->GetCachedValue().Equals(InValueAsString))
430     Вызывает RowPtr->GetCommandInfo().Pin()->ExecuteCommand(InValueAsString)
431     Вызывает RowPtr->SetCachedValue(InValueAsString)
```

<a id="sym-165809"></a>

## SConsoleVariablesEditorListValueInput_Bool::SetInputValue

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/List/SConsoleVariablesEditorListValueInput.cpp, строка 436 · function

```
void SConsoleVariablesEditorListValueInput_Bool::SetInputValue(const bool bNewValue)
```

AST · строки 436–439

```
438 Вызывает SetInputValue(BoolToString(bNewValue))
```

<a id="sym-165810"></a>

## SConsoleVariablesEditorListValueInput_Bool::GetInputValueAsString

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/List/SConsoleVariablesEditorListValueInput.cpp, строка 441 · function

```
FString SConsoleVariablesEditorListValueInput_Bool::GetInputValueAsString()
```

AST · строки 441–444

```
443 Возвращает ButtonText->GetText().ToString()
```

<a id="sym-165811"></a>

## SConsoleVariablesEditorListValueInput_Bool::GetInputValue

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/List/SConsoleVariablesEditorListValueInput.cpp, строка 446 · function

```
bool SConsoleVariablesEditorListValueInput_Bool::GetInputValue()
```

AST · строки 446–449

```
448 Возвращает StringToBool(GetInputValueAsString())
```

<a id="sym-165812"></a>

## SConsoleVariablesEditorListValueInput_Command::Construct

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/List/SConsoleVariablesEditorListValueInput.cpp, строка 451 · function

```
void SConsoleVariablesEditorListValueInput_Command::Construct(const FArguments & InArgs,const TWeakPtr<FConsoleVariablesEditorListRow> InRow,const FString & InSavedText)
```

AST · строки 451–520

```
454 Вызывает check (InRow.IsValid())
456 Записывает в Item значение InRow
458 Записывает в ProjectSettingsPtr значение GetMutableDefault<UConsoleVariablesEditorProjectSettings>()
460 Операция — ChildSlot [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .VAlign(VAlign_Center) [ SAssignNew(InputText, SEditableTextBox) .Text(FText::FromString(InSavedText)) .HintText(LOCTEXT("CommandValueTypeRowInputHintText", "Value...")) .IsEnabled(this, &SConsoleVariablesEditorListValueInput::IsRowChecked) .Visibility(Item.Pin()->GetCommandInfo().Pin()->ObjectType == FConsoleVariablesEditorCommandInfo::EConsoleObjectType::Command ? EVisibility::Visible : EVisibility::Collapsed) ] +SHorizontalBox::Slot() .Padding(FMargin(2.f, 0, 0, 0)) .VAlign(VAlign_Fill) [ SAssignNew(InputWidget, SButton) .OnClicked_Lambda([this] () { check (Item.IsValid()); if (const TSharedPtr<FConsoleVariablesEditorListRow> PinnedItem = Item.Pin()) { if (const TSharedPtr<FConsoleVariablesEditorCommandInfo> PinnedCommand = PinnedItem->GetCommandInfo().Pin()) { const FString InputValueAsString = InputText->GetText().ToString(); PinnedCommand->ExecuteCommand(InputValueAsString); PinnedItem->SetCachedValue(InputValueAsString); } return FReply::Handled(); } return FReply::Unhandled(); }) .IsEnabled(this, &SConsoleVariablesEditorListValueInput::IsRowChecked) .ContentPadding(FMargin(0.f)) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .Padding(FMargin(2.f, 0, 0, 0)) .VAlign(VAlign_Center) [ SNew(STextBlock) .Justification(ETextJustify::Center) .Text(LOCTEXT("ConsoleCommandExecutionButtonText", "Execute")) ] ] ] ]
519 Вызывает Item.Pin()->SetCachedValue(GetInputValueAsString())
```

<a id="sym-165813"></a>

## SConsoleVariablesEditorListValueInput_Command::Construct::__anon55e265e20902

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/List/SConsoleVariablesEditorListValueInput.cpp, строка 482 · function

```
SConsoleVariablesEditorListValueInput_Command::Construct::__anon55e265e20902()
```

Лямбда AST · строки 482–501

```
481 Захват лямбды — [this]
483 Вызывает check (Item.IsValid())
485 Если (const TSharedPtr<FConsoleVariablesEditorListRow> PinnedItem = Item.Pin())
487   Если (const TSharedPtr<FConsoleVariablesEditorCommandInfo> PinnedCommand = PinnedItem->GetCommandInfo().Pin())
490     Объявляет — const FString InputValueAsString = InputText->GetText().ToString();
492     Вызывает PinnedCommand->ExecuteCommand(InputValueAsString)
494     Вызывает PinnedItem->SetCachedValue(InputValueAsString)
497   Возвращает FReply::Handled()
500 Возвращает FReply::Unhandled()
```

<a id="sym-165814"></a>

## SConsoleVariablesEditorListValueInput_Command::~SConsoleVariablesEditorListValueInput_Command

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/List/SConsoleVariablesEditorListValueInput.cpp, строка 522 · function

```
SConsoleVariablesEditorListValueInput_Command::~SConsoleVariablesEditorListValueInput_Command()
```

AST · строки 522–526

```
524 Вызывает InputWidget.Reset()
525 Вызывает InputText.Reset()
```

<a id="sym-165815"></a>

## SConsoleVariablesEditorListValueInput_Command::SetInputValue

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/List/SConsoleVariablesEditorListValueInput.cpp, строка 528 · function

```
void SConsoleVariablesEditorListValueInput_Command::SetInputValue(const FString & InValueAsString)
```

AST · строки 528–531

```
530 Вызывает InputText->SetText(FText::FromString(InValueAsString))
```

<a id="sym-165816"></a>

## SConsoleVariablesEditorListValueInput_Command::GetInputValueAsString

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/List/SConsoleVariablesEditorListValueInput.cpp, строка 533 · function

```
FString SConsoleVariablesEditorListValueInput_Command::GetInputValueAsString()
```

Возвращает результат GetInputValue без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 533–536

```
535 Возвращает GetInputValue()
```

<a id="sym-165817"></a>

## SConsoleVariablesEditorListValueInput_Command::GetInputValue

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/List/SConsoleVariablesEditorListValueInput.cpp, строка 538 · function

```
FString SConsoleVariablesEditorListValueInput_Command::GetInputValue() const
```

AST · строки 538–541

```
540 Возвращает InputText->GetText().ToString()
```

<a id="sym-165818"></a>

## SConsoleVariablesEditorListValueInput::GetInputWidget

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/List/SConsoleVariablesEditorListValueInput.h, строка 20 · prototype

```
TSharedRef<SConsoleVariablesEditorListValueInput> SConsoleVariablesEditorListValueInput::GetInputWidget(const TWeakPtr<FConsoleVariablesEditorListRow> InRow)
```

[Разбор связанной реализации](symbols-0166.md#sym-165779)

<a id="sym-165819"></a>

## SConsoleVariablesEditorListValueInput::SetInputValue

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/List/SConsoleVariablesEditorListValueInput.h, строка 22 · prototype

```
void SConsoleVariablesEditorListValueInput::SetInputValue(const FString & InValueAsString)
```

Явное объявление · строки 22–22

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-165820"></a>

## SConsoleVariablesEditorListValueInput::GetInputValueAsString

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/List/SConsoleVariablesEditorListValueInput.h, строка 23 · prototype

```
FString SConsoleVariablesEditorListValueInput::GetInputValueAsString()
```

Явное объявление · строки 23–23

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-165821"></a>

## SConsoleVariablesEditorListValueInput::IsRowChecked

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/List/SConsoleVariablesEditorListValueInput.h, строка 25 · prototype

```
bool SConsoleVariablesEditorListValueInput::IsRowChecked() const
```

[Разбор связанной реализации](symbols-0166.md#sym-165780)

<a id="sym-165822"></a>

## SConsoleVariablesEditorListValueInput_Float::SLATE_BEGIN_ARGS

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/List/SConsoleVariablesEditorListValueInput.h, строка 38 · function

```
SConsoleVariablesEditorListValueInput_Float::SLATE_BEGIN_ARGS(SConsoleVariablesEditorListValueInput_Float)
```

AST · строки 38–39

```
39 Пустое тело функции.
```

<a id="sym-165823"></a>

## SConsoleVariablesEditorListValueInput_Float::SLATE_END_ARGS

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/List/SConsoleVariablesEditorListValueInput.h, строка 41 · prototype

```
SConsoleVariablesEditorListValueInput_Float::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-165824"></a>

## SConsoleVariablesEditorListValueInput_Float::SetInputValue

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/List/SConsoleVariablesEditorListValueInput.h, строка 47 · prototype

```
void SConsoleVariablesEditorListValueInput_Float::SetInputValue(const FString & InValueAsString)
```

[Разбор связанной реализации](symbols-0166.md#sym-165785)

<a id="sym-165825"></a>

## SConsoleVariablesEditorListValueInput_Float::GetInputValueAsString

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/List/SConsoleVariablesEditorListValueInput.h, строка 48 · prototype

```
FString SConsoleVariablesEditorListValueInput_Float::GetInputValueAsString()
```

[Разбор связанной реализации](symbols-0166.md#sym-165786)

<a id="sym-165826"></a>

## SConsoleVariablesEditorListValueInput_Float::GetInputValue

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/List/SConsoleVariablesEditorListValueInput.h, строка 50 · prototype

```
float SConsoleVariablesEditorListValueInput_Float::GetInputValue() const
```

[Разбор связанной реализации](symbols-0166.md#sym-165787)

<a id="sym-165827"></a>

## SConsoleVariablesEditorListValueInput_Float::OnSliderAffected

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/List/SConsoleVariablesEditorListValueInput.h, строка 51 · prototype

```
void SConsoleVariablesEditorListValueInput_Float::OnSliderAffected(const float InValue,const bool bPrintCommand)
```

[Разбор связанной реализации](symbols-0166.md#sym-165788)

<a id="sym-165828"></a>

## SConsoleVariablesEditorListValueInput_Int::SLATE_BEGIN_ARGS

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/List/SConsoleVariablesEditorListValueInput.h, строка 62 · function

```
SConsoleVariablesEditorListValueInput_Int::SLATE_BEGIN_ARGS(SConsoleVariablesEditorListValueInput_Int)
```

AST · строки 62–63

```
63 Пустое тело функции.
```

<a id="sym-165829"></a>

## SConsoleVariablesEditorListValueInput_Int::SLATE_END_ARGS

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/List/SConsoleVariablesEditorListValueInput.h, строка 65 · prototype

```
SConsoleVariablesEditorListValueInput_Int::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-165830"></a>

## SConsoleVariablesEditorListValueInput_Int::SetInputValue

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/List/SConsoleVariablesEditorListValueInput.h, строка 72 · prototype

```
void SConsoleVariablesEditorListValueInput_Int::SetInputValue(const FString & InValueAsString)
```

[Разбор связанной реализации](symbols-0166.md#sym-165793)

<a id="sym-165831"></a>

## SConsoleVariablesEditorListValueInput_Int::GetInputValueAsString

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/List/SConsoleVariablesEditorListValueInput.h, строка 73 · prototype

```
FString SConsoleVariablesEditorListValueInput_Int::GetInputValueAsString()
```

[Разбор связанной реализации](symbols-0166.md#sym-165794)

<a id="sym-165832"></a>

## SConsoleVariablesEditorListValueInput_Int::GetInputValue

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/List/SConsoleVariablesEditorListValueInput.h, строка 75 · prototype

```
int32 SConsoleVariablesEditorListValueInput_Int::GetInputValue() const
```

[Разбор связанной реализации](symbols-0166.md#sym-165795)

<a id="sym-165833"></a>

## SConsoleVariablesEditorListValueInput_Int::OnSliderAffected

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/List/SConsoleVariablesEditorListValueInput.h, строка 76 · prototype

```
void SConsoleVariablesEditorListValueInput_Int::OnSliderAffected(const int32 InValue,const bool bPrintCommand)
```

[Разбор связанной реализации](symbols-0166.md#sym-165796)

<a id="sym-165834"></a>

## SConsoleVariablesEditorListValueInput_String::SLATE_BEGIN_ARGS

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/List/SConsoleVariablesEditorListValueInput.h, строка 87 · function

```
SConsoleVariablesEditorListValueInput_String::SLATE_BEGIN_ARGS(SConsoleVariablesEditorListValueInput_String)
```

AST · строки 87–88

```
88 Пустое тело функции.
```

<a id="sym-165835"></a>

## SConsoleVariablesEditorListValueInput_String::SLATE_END_ARGS

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/List/SConsoleVariablesEditorListValueInput.h, строка 90 · prototype

```
SConsoleVariablesEditorListValueInput_String::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-165836"></a>

## SConsoleVariablesEditorListValueInput_String::SetInputValue

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/List/SConsoleVariablesEditorListValueInput.h, строка 96 · prototype

```
void SConsoleVariablesEditorListValueInput_String::SetInputValue(const FString & InValueAsString)
```

[Разбор связанной реализации](symbols-0166.md#sym-165801)

<a id="sym-165837"></a>

## SConsoleVariablesEditorListValueInput_String::GetInputValueAsString

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/List/SConsoleVariablesEditorListValueInput.h, строка 97 · prototype

```
FString SConsoleVariablesEditorListValueInput_String::GetInputValueAsString()
```

[Разбор связанной реализации](symbols-0166.md#sym-165802)

<a id="sym-165838"></a>

## SConsoleVariablesEditorListValueInput_String::GetInputValue

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/List/SConsoleVariablesEditorListValueInput.h, строка 99 · prototype

```
FString SConsoleVariablesEditorListValueInput_String::GetInputValue() const
```

[Разбор связанной реализации](symbols-0166.md#sym-165803)

<a id="sym-165839"></a>

## SConsoleVariablesEditorListValueInput_Bool::SLATE_BEGIN_ARGS

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/List/SConsoleVariablesEditorListValueInput.h, строка 110 · function

```
SConsoleVariablesEditorListValueInput_Bool::SLATE_BEGIN_ARGS(SConsoleVariablesEditorListValueInput_Bool)
```

AST · строки 110–111

```
111 Пустое тело функции.
```

<a id="sym-165840"></a>

## SConsoleVariablesEditorListValueInput_Bool::SLATE_END_ARGS

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/List/SConsoleVariablesEditorListValueInput.h, строка 113 · prototype

```
SConsoleVariablesEditorListValueInput_Bool::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-165841"></a>

## SConsoleVariablesEditorListValueInput_Bool::SetInputValue

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/List/SConsoleVariablesEditorListValueInput.h, строка 119 · prototype

```
void SConsoleVariablesEditorListValueInput_Bool::SetInputValue(const FString & InValueAsString)
```

[Разбор связанной реализации](symbols-0166.md#sym-165808)

<a id="sym-165842"></a>

## SConsoleVariablesEditorListValueInput_Bool::SetInputValue

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/List/SConsoleVariablesEditorListValueInput.h, строка 120 · prototype

```
void SConsoleVariablesEditorListValueInput_Bool::SetInputValue(const bool bNewValue)
```

[Разбор связанной реализации](symbols-0166.md#sym-165809)

<a id="sym-165843"></a>

## SConsoleVariablesEditorListValueInput_Bool::GetInputValueAsString

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/List/SConsoleVariablesEditorListValueInput.h, строка 121 · prototype

```
FString SConsoleVariablesEditorListValueInput_Bool::GetInputValueAsString()
```

[Разбор связанной реализации](symbols-0166.md#sym-165810)

<a id="sym-165844"></a>

## SConsoleVariablesEditorListValueInput_Bool::GetInputValue

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/List/SConsoleVariablesEditorListValueInput.h, строка 123 · prototype

```
bool SConsoleVariablesEditorListValueInput_Bool::GetInputValue()
```

[Разбор связанной реализации](symbols-0166.md#sym-165811)

<a id="sym-165845"></a>

## SConsoleVariablesEditorListValueInput_Bool::StringToBool

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/List/SConsoleVariablesEditorListValueInput.h, строка 125 · function

```
bool SConsoleVariablesEditorListValueInput_Bool::StringToBool(const FString & InString)
```

AST · строки 125–128

```
127 Возвращает InString.TrimStartAndEnd().ToLower() == "true"
```

<a id="sym-165846"></a>

## SConsoleVariablesEditorListValueInput_Bool::BoolToString

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/List/SConsoleVariablesEditorListValueInput.h, строка 130 · function

```
FString SConsoleVariablesEditorListValueInput_Bool::BoolToString(const bool bNewBool)
```

AST · строки 130–133

```
132 Возвращает bNewBool ? "true" : "false"
```

<a id="sym-165847"></a>

## SConsoleVariablesEditorListValueInput_Command::SLATE_BEGIN_ARGS

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/List/SConsoleVariablesEditorListValueInput.h, строка 145 · function

```
SConsoleVariablesEditorListValueInput_Command::SLATE_BEGIN_ARGS(SConsoleVariablesEditorListValueInput_Command)
```

AST · строки 145–146

```
146 Пустое тело функции.
```

<a id="sym-165848"></a>

## SConsoleVariablesEditorListValueInput_Command::SLATE_END_ARGS

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/List/SConsoleVariablesEditorListValueInput.h, строка 148 · prototype

```
SConsoleVariablesEditorListValueInput_Command::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-165849"></a>

## SConsoleVariablesEditorListValueInput_Command::SetInputValue

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/List/SConsoleVariablesEditorListValueInput.h, строка 155 · prototype

```
void SConsoleVariablesEditorListValueInput_Command::SetInputValue(const FString & InValueAsString)
```

[Разбор связанной реализации](symbols-0166.md#sym-165815)

<a id="sym-165850"></a>

## SConsoleVariablesEditorListValueInput_Command::GetInputValueAsString

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/List/SConsoleVariablesEditorListValueInput.h, строка 156 · prototype

```
FString SConsoleVariablesEditorListValueInput_Command::GetInputValueAsString()
```

[Разбор связанной реализации](symbols-0166.md#sym-165816)

<a id="sym-165851"></a>

## SConsoleVariablesEditorListValueInput_Command::GetInputValue

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/List/SConsoleVariablesEditorListValueInput.h, строка 158 · prototype

```
FString SConsoleVariablesEditorListValueInput_Command::GetInputValue() const
```

[Разбор связанной реализации](symbols-0166.md#sym-165817)

<a id="sym-165852"></a>

## FConsoleVariablesEditorMainPanel::FConsoleVariablesEditorMainPanel

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/MainPanel/ConsoleVariablesEditorMainPanel.cpp, строка 22 · function

```
FConsoleVariablesEditorMainPanel::FConsoleVariablesEditorMainPanel()
```

AST · строки 22–32

```
24 Записывает в EditorList значение MakeShared<FConsoleVariablesEditorList>()
26 Записывает в OnConnectionChangedHandle значение MultiUserManager.OnConnectionChange().AddStatic( &FConsoleVariablesEditorMainPanel::OnConnectionChanged)
28 Записывает в OnRemoteCVarChangeHandle значение MultiUserManager.OnRemoteCVarChange().AddStatic( &FConsoleVariablesEditorMainPanel::OnRemoteCvarChange)
30 Записывает в OnRemoteListItemCheckStateChangeHandle значение MultiUserManager.OnRemoteListItemCheckStateChange().AddStatic( &FConsoleVariablesEditorMainPanel::OnRemoteListItemCheckStateChange)
```

<a id="sym-165853"></a>

## FConsoleVariablesEditorMainPanel::~FConsoleVariablesEditorMainPanel

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/MainPanel/ConsoleVariablesEditorMainPanel.cpp, строка 34 · function

```
FConsoleVariablesEditorMainPanel::~FConsoleVariablesEditorMainPanel()
```

AST · строки 34–41

```
36 Вызывает MainPanelWidget.Reset()
37 Вызывает EditorList.Reset()
38 Вызывает MultiUserManager.OnConnectionChange().Remove(OnConnectionChangedHandle)
39 Вызывает MultiUserManager.OnRemoteCVarChange().Remove(OnRemoteCVarChangeHandle)
40 Вызывает MultiUserManager.OnRemoteListItemCheckStateChange().Remove(OnRemoteListItemCheckStateChangeHandle)
```

<a id="sym-165854"></a>

## FConsoleVariablesEditorMainPanel::GetOrCreateWidget

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/MainPanel/ConsoleVariablesEditorMainPanel.cpp, строка 43 · function

```
TSharedRef<SWidget> FConsoleVariablesEditorMainPanel::GetOrCreateWidget()
```

AST · строки 43–51

```
45 Если (!MainPanelWidget.IsValid())
47   Вызывает SAssignNew(MainPanelWidget, SConsoleVariablesEditorMainPanel, SharedThis(this))
50 Возвращает MainPanelWidget.ToSharedRef()
```

<a id="sym-165855"></a>

## FConsoleVariablesEditorMainPanel::GetConsoleVariablesModule

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/MainPanel/ConsoleVariablesEditorMainPanel.cpp, строка 53 · function

```
FConsoleVariablesEditorModule & FConsoleVariablesEditorMainPanel::GetConsoleVariablesModule()
```

Возвращает результат FConsoleVariablesEditorModule::Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 53–56

```
55 Возвращает FConsoleVariablesEditorModule::Get()
```

<a id="sym-165856"></a>

## FConsoleVariablesEditorMainPanel::GetEditingAsset

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/MainPanel/ConsoleVariablesEditorMainPanel.cpp, строка 58 · function

```
TObjectPtr<UConsoleVariablesAsset> FConsoleVariablesEditorMainPanel::GetEditingAsset()
```

AST · строки 58–61

```
60 Возвращает GetConsoleVariablesModule().GetPresetAsset()
```

<a id="sym-165857"></a>

## FConsoleVariablesEditorMainPanel::AddConsoleObjectToCurrentPreset

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/MainPanel/ConsoleVariablesEditorMainPanel.cpp, строка 63 · function

```
void FConsoleVariablesEditorMainPanel::AddConsoleObjectToCurrentPreset(const FString InConsoleCommand,const FString InValue,const bool bScrollToNewRow) const
```

AST · строки 63–85

```
66 Если (const TObjectPtr<UConsoleVariablesAsset> Asset = GetEditingAsset())
68   Объявляет — const FString TrimmedCommand = InConsoleCommand.TrimStartAndEnd();
69   Объявляет — FConsoleVariablesEditorAssetSaveData ExistingData;
70   Объявляет — const bool bHadCommandInAsset = Asset->FindSavedDataByCommandString(TrimmedCommand, ExistingData, ESearchCase::IgnoreCase);
72   Вызывает Asset->AddOrSetConsoleObjectSavedData( { TrimmedCommand, InValue, ECheckBoxState::Checked } )
80   Если (GetEditorList().Pin()->GetListMode() == FConsoleVariablesEditorList::EConsoleVariablesEditorListMode::Preset)
82     Вызывает RebuildList(bScrollToNewRow ? InConsoleCommand : "")
```

<a id="sym-165858"></a>

## FConsoleVariablesEditorMainPanel::UpdateCachedValue

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/MainPanel/ConsoleVariablesEditorMainPanel.cpp, строка 87 · function

```
void FConsoleVariablesEditorMainPanel::UpdateCachedValue(const FString & InConsoleVariable,const FString & InValue)
```

AST · строки 87–93

```
89 Если (TSharedPtr<FConsoleVariablesEditorList> TheEditorList = GetEditorList().Pin())
91   Вызывает TheEditorList->UpdateCachedValue(InConsoleVariable, InValue)
```

<a id="sym-165859"></a>

## FConsoleVariablesEditorMainPanel::OnRemoteCvarChanged

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/MainPanel/ConsoleVariablesEditorMainPanel.cpp, строка 95 · function

```
void FConsoleVariablesEditorMainPanel::OnRemoteCvarChanged()
```

AST · строки 95–101

```
97 Если (GetEditorListMode() == FConsoleVariablesEditorList::EConsoleVariablesEditorListMode::Preset)
99   Вызывает RebuildList()
```

<a id="sym-165860"></a>

## FConsoleVariablesEditorMainPanel::ValidateConsoleInputAndAddToCurrentPreset

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/MainPanel/ConsoleVariablesEditorMainPanel.cpp, строка 103 · function

```
FReply FConsoleVariablesEditorMainPanel::ValidateConsoleInputAndAddToCurrentPreset(const FText & CommittedText) const
```

AST · строки 103–180

```
106 Если (const TSharedPtr<FConsoleVariablesEditorList> PinnedList = GetEditorList().Pin())
108   Вызывает PinnedList->SetSearchString("")
111 Объявляет — const FString CommandString = CommittedText.ToString().TrimStartAndEnd();
113 Если (CommandString.IsEmpty())
115   Вызывает UE_LOGF(LogConsoleVariablesEditor, Warning, "%s: Input is blank.", __FUNCTION__)
117   Возвращает FReply::Unhandled()
120 Объявляет — FString CommandKey;
121 Объявляет — FString ValueString;
122 Объявляет — FString AdditionalParams;
124 Если (CommandString.Contains(" "))
128   Объявляет — const int32 IndexOfLastSpace = CommandString.Find(" ", ESearchCase::IgnoreCase, ESearchDir::FromEnd);
129   Записывает в CommandKey значение CommandString.Left(IndexOfLastSpace).TrimStartAndEnd()
130   Записывает в ValueString значение CommandString.RightChop(IndexOfLastSpace).TrimStartAndEnd()
133   Если (CommandKey.Contains(" "))
135     Объявляет — const int32 IndexOfFirstSpace = CommandString.Find(" ", ESearchCase::IgnoreCase, ESearchDir::FromStart);
136     Записывает в AdditionalParams значение CommandKey.RightChop(IndexOfFirstSpace).TrimStartAndEnd()
137     Записывает в CommandKey значение CommandKey.Left(IndexOfFirstSpace).TrimStartAndEnd()
140 Иначе
142   Записывает в CommandKey значение CommandString
145 Если (IConsoleObject* ConsoleObject = IConsoleManager::Get().FindConsoleObject(*CommandKey))
147   Если (ValueString.IsEmpty())
149     Если (const IConsoleVariable* AsVariable = ConsoleObject->AsVariable())
151       Записывает в ValueString значение AsVariable->GetString()
155   Вызывает AddConsoleObjectToCurrentPreset( CommandKey + " " + AdditionalParams, ValueString, true )
162 Иначе
162   Если (GEngine->Exec(FConsoleVariablesEditorCommandInfo::GetCurrentWorld(), *CommandString))
164     Вызывает AddConsoleObjectToCurrentPreset( CommandString, "", true )
170   Иначе
172     Вызывает UE_LOGF(LogConsoleVariablesEditor, Warning, "%s: Input '%ls' is not a recognized console variable or command.", __FUNCTION__, *CommandString)
176     Возвращает FReply::Unhandled()
179 Возвращает FReply::Handled()
```

<a id="sym-165861"></a>

## FConsoleVariablesEditorMainPanel::RebuildList

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/MainPanel/ConsoleVariablesEditorMainPanel.cpp, строка 182 · function

```
void FConsoleVariablesEditorMainPanel::RebuildList(const FString InConsoleCommandToScrollTo,bool bShouldCacheValues) const
```

AST · строки 182–188

```
184 Если (EditorList.IsValid())
186   Вызывает EditorList->RebuildList(InConsoleCommandToScrollTo)
```

<a id="sym-165862"></a>

## FConsoleVariablesEditorMainPanel::RefreshList

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/MainPanel/ConsoleVariablesEditorMainPanel.cpp, строка 190 · function

```
void FConsoleVariablesEditorMainPanel::RefreshList() const
```

AST · строки 190–196

```
192 Если (EditorList.IsValid())
194   Вызывает EditorList->RefreshList()
```

<a id="sym-165863"></a>

## FConsoleVariablesEditorMainPanel::UpdatePresetValuesForSave

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/MainPanel/ConsoleVariablesEditorMainPanel.cpp, строка 198 · function

```
void FConsoleVariablesEditorMainPanel::UpdatePresetValuesForSave(TObjectPtr<UConsoleVariablesAsset> InAsset) const
```

AST · строки 198–204

```
200 Если (EditorList.IsValid())
202   Вызывает EditorList->UpdatePresetValuesForSave(InAsset)
```

<a id="sym-165864"></a>

## FConsoleVariablesEditorMainPanel::RefreshMultiUserDetails

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/MainPanel/ConsoleVariablesEditorMainPanel.cpp, строка 206 · function

```
void FConsoleVariablesEditorMainPanel::RefreshMultiUserDetails() const
```

AST · строки 206–212

```
208 Если (MainPanelWidget.IsValid())
210   Вызывает MainPanelWidget->RefreshMultiUserDetails()
```

<a id="sym-165865"></a>

## FConsoleVariablesEditorMainPanel::SaveCurrentPreset

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/MainPanel/ConsoleVariablesEditorMainPanel.cpp, строка 214 · function

```
void FConsoleVariablesEditorMainPanel::SaveCurrentPreset()
```

AST · строки 214–233

```
216 Если (const TWeakObjectPtr<UConsoleVariablesAsset> EditingAsset = GetEditingAsset(); EditingAsset.IsValid() && ReferenceAssetOnDisk.IsValid())
219   Вызывает UpdatePresetValuesForSave(EditingAsset.Get())
221   Если (UPackage* ReferencePackage = ReferenceAssetOnDisk.Get()->GetPackage())
223     Вызывает ReferenceAssetOnDisk->CopyFrom(EditingAsset.Get())
225     Вызывает UEditorLoadingAndSavingUtils::SavePackages({ ReferencePackage }, false)
227     Завершает вызов без значения
232 Вызывает SaveCurrentPresetAs()
```

<a id="sym-165866"></a>

## FConsoleVariablesEditorMainPanel::SaveSpecificPreset

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/MainPanel/ConsoleVariablesEditorMainPanel.cpp, строка 235 · function

```
void FConsoleVariablesEditorMainPanel::SaveSpecificPreset(const TObjectPtr<UConsoleVariablesAsset> InPreset) const
```

AST · строки 235–249

```
237 Если (InPreset)
239   Если (UPackage* ReferencePackage = InPreset->GetPackage())
241     Вызывает UEditorLoadingAndSavingUtils::SavePackages({ ReferencePackage }, false)
243     Завершает вызов без значения
248 Вызывает SaveSpecificPresetAs(InPreset)
```

<a id="sym-165867"></a>

## FConsoleVariablesEditorMainPanel::SaveCurrentPresetAs

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/MainPanel/ConsoleVariablesEditorMainPanel.cpp, строка 251 · function

```
void FConsoleVariablesEditorMainPanel::SaveCurrentPresetAs()
```

AST · строки 251–270

```
253 Если (const TWeakObjectPtr<UConsoleVariablesAsset> EditingAsset = GetEditingAsset(); EditingAsset.IsValid())
255   Вызывает UpdatePresetValuesForSave(EditingAsset.Get())
257   Объявляет — TArray<UObject*> SavedAssets;
258   Вызывает FEditorFileUtils::SaveAssetsAs({ EditingAsset.Get() }, SavedAssets)
260   Если (SavedAssets.Num())
262     Объявляет — UConsoleVariablesAsset* SavedAsset = Cast<UConsoleVariablesAsset>(SavedAssets[0]);
264     Если (ensure(SavedAsset))
266       Записывает в ReferenceAssetOnDisk значение SavedAsset
```

<a id="sym-165868"></a>

## FConsoleVariablesEditorMainPanel::SaveSpecificPresetAs

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/MainPanel/ConsoleVariablesEditorMainPanel.cpp, строка 272 · function

```
void FConsoleVariablesEditorMainPanel::SaveSpecificPresetAs(const TObjectPtr<UConsoleVariablesAsset> InPreset) const
```

AST · строки 272–279

```
274 Если (InPreset)
276   Объявляет — TArray<UObject*> SavedAssets;
277   Вызывает FEditorFileUtils::SaveAssetsAs({ InPreset }, SavedAssets)
```

<a id="sym-165869"></a>

## FConsoleVariablesEditorMainPanel::ImportPreset

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/MainPanel/ConsoleVariablesEditorMainPanel.cpp, строка 281 · function

```
void FConsoleVariablesEditorMainPanel::ImportPreset(const FAssetData & InPresetAsset,const EConsoleVariablesEditorPresetImportMode InImportMode)
```

AST · строки 281–292

```
283 Вызывает FSlateApplication::Get().DismissAllMenus()
285 Если (UConsoleVariablesAsset* Preset = CastChecked<UConsoleVariablesAsset>(InPresetAsset.GetAsset()))
287   Если (const TObjectPtr<UConsoleVariablesAsset> EditingAsset = GetEditingAsset(); ImportPreset_Impl(Preset, EditingAsset, InImportMode))
289     Вызывает EditorList->RebuildList("", false)
```

<a id="sym-165870"></a>

## FConsoleVariablesEditorMainPanel::ImportPreset

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/MainPanel/ConsoleVariablesEditorMainPanel.cpp, строка 294 · function

```
void FConsoleVariablesEditorMainPanel::ImportPreset(const TObjectPtr<UConsoleVariablesAsset> InPreset)
```

AST · строки 294–302

```
296 Вызывает FSlateApplication::Get().DismissAllMenus()
298 Если (const TObjectPtr<UConsoleVariablesAsset> EditingAsset = GetEditingAsset(); ImportPreset_Impl(InPreset, EditingAsset, EConsoleVariablesEditorPresetImportMode::UseDefault))
300   Вызывает EditorList->RebuildList("", false)
```

<a id="sym-165871"></a>

## FConsoleVariablesEditorMainPanel::ImportPreset_Impl

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/MainPanel/ConsoleVariablesEditorMainPanel.cpp, строка 304 · function

```
bool FConsoleVariablesEditorMainPanel::ImportPreset_Impl(const TObjectPtr<UConsoleVariablesAsset> Preset,const TObjectPtr<UConsoleVariablesAsset> EditingAsset,const EConsoleVariablesEditorPresetImportMode InImportMode)
```

AST · строки 304–357

```
307 Если (Preset && EditingAsset)
309   Объявляет — bool bReplaceExisting = InImportMode == EConsoleVariablesEditorPresetImportMode::ReplaceExisting ? true : false;
311   Объявляет — FConsoleVariablesEditorModule& CVarModule = GetConsoleVariablesModule();
312   Если (InImportMode == EConsoleVariablesEditorPresetImportMode::UseDefault)
314     Если (UConsoleVariablesEditorProjectSettings* ProjectSettingsPtr = GetMutableDefault<UConsoleVariablesEditorProjectSettings>())
317       Записывает в bReplaceExisting значение ProjectSettingsPtr->PresetImportMode == EConsoleVariablesEditorPresetImportMode::ReplaceExisting
322   Если (bReplaceExisting || EditingAsset->GetSavedCommands().IsEmpty())
324     Записывает в ReferenceAssetOnDisk значение Preset
326   Иначе
326     Если (ReferenceAssetOnDisk.Get() != EditingAsset.Get())
328       Вызывает ReferenceAssetOnDisk.Reset()
331   Вызывает EditingAsset->Modify()
333   Если (bReplaceExisting)
336     Перебор — for (const FConsoleVariablesEditorAssetSaveData& CommandData : EditingAsset->GetSavedCommands())
338       Объявляет — const TWeakPtr<FConsoleVariablesEditorCommandInfo>& Command = CVarModule.FindCommandInfoByName(CommandData.CommandName);
339       Если (const TSharedPtr<FConsoleVariablesEditorCommandInfo> PinnedCommand = Command.Pin())
341         Вызывает PinnedCommand->SetSourceFlag(PinnedCommand->StartupSource)
342         Вызывает PinnedCommand->ExecuteCommand(PinnedCommand->StartupValueAsString, true, false)
346     Вызывает EditingAsset->CopyFrom(Preset)
348   Иначе
350     Вызывает EditingAsset->AddFrom(Preset)
353   Возвращает true
356 Возвращает false
```

<a id="sym-165872"></a>

## FConsoleVariablesEditorMainPanel::OnConnectionChanged

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/MainPanel/ConsoleVariablesEditorMainPanel.cpp, строка 359 · function

```
void FConsoleVariablesEditorMainPanel::OnConnectionChanged(EConcertConnectionStatus Status)
```

AST · строки 359–372

```
361 Выбор ветви — switch (Status)
363   Ветка EConcertConnectionStatus::Connected
364     Вызывает UE_LOGF(LogConsoleVariablesEditor, VeryVerbose, "Multi-user has connected to a session.")
365     Выходит из ближайшего цикла или switch — break;
366   Ветка EConcertConnectionStatus::Disconnected
367     Вызывает UE_LOGF(LogConsoleVariablesEditor, VeryVerbose, "Multi-user has disconnected from session.")
368     Выходит из ближайшего цикла или switch — break;
369   Ветка default
370     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-165873"></a>

## FConsoleVariablesEditorMainPanel::OnRemoteCvarChange

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/MainPanel/ConsoleVariablesEditorMainPanel.cpp, строка 374 · function

```
void FConsoleVariablesEditorMainPanel::OnRemoteCvarChange(ERemoteCVarChangeType InChangeType,FString InName,FString InValue,EConsoleVariableFlags InFlags)
```

AST · строки 374–379

```
376 Объявляет — FConsoleVariablesEditorModule& ConsoleVariablesEditorModule = FConsoleVariablesEditorModule::Get();
378 Вызывает ConsoleVariablesEditorModule.OnRemoteCvarChanged(InChangeType, MoveTemp(InName), MoveTemp(InValue), InFlags)
```

<a id="sym-165874"></a>

## FConsoleVariablesEditorMainPanel::OnRemoteListItemCheckStateChange

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/MainPanel/ConsoleVariablesEditorMainPanel.cpp, строка 381 · function

```
void FConsoleVariablesEditorMainPanel::OnRemoteListItemCheckStateChange(const FString InName,ECheckBoxState InCheckedState)
```

AST · строки 381–387

```
383 Объявляет — const FString CheckStateAsString = InCheckedState == ECheckBoxState::Checked ? "Checked" : InCheckedState == ECheckBoxState::Unchecked ? "Unchecked" : "Undetermined";
385 Вызывает UE_LOGF(LogConsoleVariablesEditor, Display, "%s: Remote check state change for list item with name '%ls' set to '%ls'", __FUNCTION__, *InName, *CheckStateAsString)
```

<a id="sym-165875"></a>

## FConsoleVariablesEditorMainPanel::SendListItemCheckStateChange

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/MainPanel/ConsoleVariablesEditorMainPanel.cpp, строка 389 · function

```
void FConsoleVariablesEditorMainPanel::SendListItemCheckStateChange(const FString & InName,ECheckBoxState InCheckedState)
```

AST · строки 389–392

```
391 Вызывает GetMultiUserManager().SendListItemCheckStateChange(InName, InCheckedState)
```

<a id="sym-165876"></a>

## FConsoleVariablesEditorMainPanel::FConsoleVariablesEditorMainPanel

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/MainPanel/ConsoleVariablesEditorMainPanel.h, строка 20 · prototype

```
FConsoleVariablesEditorMainPanel::FConsoleVariablesEditorMainPanel()
```

[Разбор связанной реализации](symbols-0166.md#sym-165852)

<a id="sym-165877"></a>

## FConsoleVariablesEditorMainPanel::~FConsoleVariablesEditorMainPanel

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/MainPanel/ConsoleVariablesEditorMainPanel.h, строка 22 · prototype

```
FConsoleVariablesEditorMainPanel::~FConsoleVariablesEditorMainPanel()
```

[Разбор связанной реализации](symbols-0166.md#sym-165853)

<a id="sym-165878"></a>

## FConsoleVariablesEditorMainPanel::GetOrCreateWidget

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/MainPanel/ConsoleVariablesEditorMainPanel.h, строка 24 · prototype

```
TSharedRef<SWidget> FConsoleVariablesEditorMainPanel::GetOrCreateWidget()
```

[Разбор связанной реализации](symbols-0166.md#sym-165854)

<a id="sym-165879"></a>

## FConsoleVariablesEditorMainPanel::GetConsoleVariablesModule

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/MainPanel/ConsoleVariablesEditorMainPanel.h, строка 26 · prototype

```
FConsoleVariablesEditorModule & FConsoleVariablesEditorMainPanel::GetConsoleVariablesModule()
```

[Разбор связанной реализации](symbols-0166.md#sym-165855)

<a id="sym-165880"></a>

## FConsoleVariablesEditorMainPanel::GetEditingAsset

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/MainPanel/ConsoleVariablesEditorMainPanel.h, строка 27 · prototype

```
TObjectPtr<UConsoleVariablesAsset> FConsoleVariablesEditorMainPanel::GetEditingAsset()
```

[Разбор связанной реализации](symbols-0166.md#sym-165856)

<a id="sym-165881"></a>

## FConsoleVariablesEditorMainPanel::AddConsoleObjectToCurrentPreset

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/MainPanel/ConsoleVariablesEditorMainPanel.h, строка 29 · prototype

```
void FConsoleVariablesEditorMainPanel::AddConsoleObjectToCurrentPreset(const FString InConsoleCommand,const FString InValue,const bool bScrollToNewRow=false) const
```

[Разбор связанной реализации](symbols-0166.md#sym-165857)

<a id="sym-165882"></a>

## FConsoleVariablesEditorMainPanel::UpdateCachedValue

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/MainPanel/ConsoleVariablesEditorMainPanel.h, строка 33 · prototype

```
void FConsoleVariablesEditorMainPanel::UpdateCachedValue(const FString & InConsoleVar,const FString & Value)
```

[Разбор связанной реализации](symbols-0166.md#sym-165858)

<a id="sym-165883"></a>

## FConsoleVariablesEditorMainPanel::OnRemoteCvarChanged

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/MainPanel/ConsoleVariablesEditorMainPanel.h, строка 35 · prototype

```
void FConsoleVariablesEditorMainPanel::OnRemoteCvarChanged()
```

[Разбор связанной реализации](symbols-0166.md#sym-165859)

<a id="sym-165884"></a>

## FConsoleVariablesEditorMainPanel::ValidateConsoleInputAndAddToCurrentPreset

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/MainPanel/ConsoleVariablesEditorMainPanel.h, строка 37 · prototype

```
FReply FConsoleVariablesEditorMainPanel::ValidateConsoleInputAndAddToCurrentPreset(const FText & CommittedText) const
```

[Разбор связанной реализации](symbols-0166.md#sym-165860)

<a id="sym-165885"></a>

## FConsoleVariablesEditorMainPanel::RebuildList

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/MainPanel/ConsoleVariablesEditorMainPanel.h, строка 43 · prototype

```
void FConsoleVariablesEditorMainPanel::RebuildList(const FString InConsoleCommandToScrollTo="",bool bShouldCacheValues=true) const
```

[Разбор связанной реализации](symbols-0166.md#sym-165861)

Комментарий исходника

```
Regenerate the list items and refresh the list. Call when adding or removing variables.
@param bShouldCacheValues If true, the current list's current values will be cached and then restored when the list is rebuilt. Otherwise preset values will be used.
```

<a id="sym-165886"></a>

## FConsoleVariablesEditorMainPanel::RefreshList

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/MainPanel/ConsoleVariablesEditorMainPanel.h, строка 49 · prototype

```
void FConsoleVariablesEditorMainPanel::RefreshList() const
```

[Разбор связанной реализации](symbols-0166.md#sym-165862)

Комментарий исходника

```
Refresh filters and sorting.
Useful for when the list state has gone stale but the variable count has not changed.
```

<a id="sym-165887"></a>

## FConsoleVariablesEditorMainPanel::UpdatePresetValuesForSave

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/MainPanel/ConsoleVariablesEditorMainPanel.h, строка 51 · prototype

```
void FConsoleVariablesEditorMainPanel::UpdatePresetValuesForSave(TObjectPtr<UConsoleVariablesAsset> InAsset) const
```

[Разбор связанной реализации](symbols-0166.md#sym-165863)

<a id="sym-165888"></a>

## FConsoleVariablesEditorMainPanel::RefreshMultiUserDetails

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/MainPanel/ConsoleVariablesEditorMainPanel.h, строка 53 · prototype

```
void FConsoleVariablesEditorMainPanel::RefreshMultiUserDetails() const
```

[Разбор связанной реализации](symbols-0166.md#sym-165864)

<a id="sym-165889"></a>

## FConsoleVariablesEditorMainPanel::SaveCurrentPreset

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/MainPanel/ConsoleVariablesEditorMainPanel.h, строка 57 · prototype

```
void FConsoleVariablesEditorMainPanel::SaveCurrentPreset()
```

[Разбор связанной реализации](symbols-0166.md#sym-165865)

<a id="sym-165890"></a>

## FConsoleVariablesEditorMainPanel::SaveSpecificPreset

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/MainPanel/ConsoleVariablesEditorMainPanel.h, строка 58 · prototype

```
void FConsoleVariablesEditorMainPanel::SaveSpecificPreset(const TObjectPtr<UConsoleVariablesAsset> InPreset) const
```

[Разбор связанной реализации](symbols-0166.md#sym-165866)

<a id="sym-165891"></a>

## FConsoleVariablesEditorMainPanel::SaveCurrentPresetAs

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/MainPanel/ConsoleVariablesEditorMainPanel.h, строка 59 · prototype

```
void FConsoleVariablesEditorMainPanel::SaveCurrentPresetAs()
```

[Разбор связанной реализации](symbols-0166.md#sym-165867)

<a id="sym-165892"></a>

## FConsoleVariablesEditorMainPanel::SaveSpecificPresetAs

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/MainPanel/ConsoleVariablesEditorMainPanel.h, строка 60 · prototype

```
void FConsoleVariablesEditorMainPanel::SaveSpecificPresetAs(const TObjectPtr<UConsoleVariablesAsset> InPreset) const
```

[Разбор связанной реализации](symbols-0166.md#sym-165868)

<a id="sym-165893"></a>

## FConsoleVariablesEditorMainPanel::ImportPreset

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/MainPanel/ConsoleVariablesEditorMainPanel.h, строка 61 · prototype

```
void FConsoleVariablesEditorMainPanel::ImportPreset(const FAssetData & InPresetAsset,const EConsoleVariablesEditorPresetImportMode InImportMode=EConsoleVariablesEditorPresetImportMode::UseDefault)
```

[Разбор связанной реализации](symbols-0166.md#sym-165869)

<a id="sym-165894"></a>

## FConsoleVariablesEditorMainPanel::ImportPreset

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/MainPanel/ConsoleVariablesEditorMainPanel.h, строка 62 · prototype

```
void FConsoleVariablesEditorMainPanel::ImportPreset(const TObjectPtr<UConsoleVariablesAsset> InPreset)
```

[Разбор связанной реализации](symbols-0166.md#sym-165870)

<a id="sym-165895"></a>

## FConsoleVariablesEditorMainPanel::GetReferenceAssetOnDisk

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/MainPanel/ConsoleVariablesEditorMainPanel.h, строка 64 · function

```
TWeakObjectPtr<UConsoleVariablesAsset> FConsoleVariablesEditorMainPanel::GetReferenceAssetOnDisk() const
```

AST · строки 64–67

```
66 Возвращает ReferenceAssetOnDisk
```

<a id="sym-165896"></a>

## FConsoleVariablesEditorMainPanel::GetEditorList

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/MainPanel/ConsoleVariablesEditorMainPanel.h, строка 69 · function

```
TWeakPtr<FConsoleVariablesEditorList> FConsoleVariablesEditorMainPanel::GetEditorList() const
```

AST · строки 69–72

```
71 Возвращает EditorList
```

<a id="sym-165897"></a>

## FConsoleVariablesEditorMainPanel::GetEditorListMode

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/MainPanel/ConsoleVariablesEditorMainPanel.h, строка 74 · function

```
FConsoleVariablesEditorList::EConsoleVariablesEditorListMode FConsoleVariablesEditorMainPanel::GetEditorListMode() const
```

Возвращает результат EditorList->GetListMode без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 74–77

```
76 Возвращает EditorList->GetListMode()
```

<a id="sym-165898"></a>

## FConsoleVariablesEditorMainPanel::GetMultiUserManager

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/MainPanel/ConsoleVariablesEditorMainPanel.h, строка 79 · function

```
UE::ConsoleVariables::MultiUser::Private::FManager & FConsoleVariablesEditorMainPanel::GetMultiUserManager()
```

Границы Ctags · строки 79–82

```
81 Возвращает MultiUserManager
```

<a id="sym-165899"></a>

## FConsoleVariablesEditorMainPanel::ImportPreset_Impl

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/MainPanel/ConsoleVariablesEditorMainPanel.h, строка 86 · prototype

```
bool FConsoleVariablesEditorMainPanel::ImportPreset_Impl(const TObjectPtr<UConsoleVariablesAsset> Preset,const TObjectPtr<UConsoleVariablesAsset> EditingAsset,const EConsoleVariablesEditorPresetImportMode InImportMode)
```

[Разбор связанной реализации](symbols-0166.md#sym-165871)

<a id="sym-165900"></a>

## FConsoleVariablesEditorMainPanel::OnConnectionChanged

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/MainPanel/ConsoleVariablesEditorMainPanel.h, строка 95 · prototype

```
void FConsoleVariablesEditorMainPanel::OnConnectionChanged(EConcertConnectionStatus Status)
```

[Разбор связанной реализации](symbols-0166.md#sym-165872)

<a id="sym-165901"></a>

## FConsoleVariablesEditorMainPanel::OnRemoteCvarChange

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/MainPanel/ConsoleVariablesEditorMainPanel.h, строка 96 · prototype

```
void FConsoleVariablesEditorMainPanel::OnRemoteCvarChange(ERemoteCVarChangeType InChangeType,FString InName,FString InValue,EConsoleVariableFlags InFlags)
```

[Разбор связанной реализации](symbols-0166.md#sym-165873)

<a id="sym-165902"></a>

## FConsoleVariablesEditorMainPanel::OnRemoteListItemCheckStateChange

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/MainPanel/ConsoleVariablesEditorMainPanel.h, строка 97 · prototype

```
void FConsoleVariablesEditorMainPanel::OnRemoteListItemCheckStateChange(const FString InName,ECheckBoxState InCheckedState)
```

[Разбор связанной реализации](symbols-0166.md#sym-165874)

<a id="sym-165903"></a>

## FConsoleVariablesEditorMainPanel::SendListItemCheckStateChange

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/MainPanel/ConsoleVariablesEditorMainPanel.h, строка 99 · prototype

```
void FConsoleVariablesEditorMainPanel::SendListItemCheckStateChange(const FString & InName,ECheckBoxState InCheckedState)
```

[Разбор связанной реализации](symbols-0166.md#sym-165875)

<a id="sym-165904"></a>

## SConsoleVariablesEditorMainPanel::Construct

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/MainPanel/SConsoleVariablesEditorMainPanel.cpp, строка 36 · function

```
void SConsoleVariablesEditorMainPanel::Construct(const FArguments & InArgs,const TSharedRef<FConsoleVariablesEditorMainPanel> & InMainPanel)
```

AST · строки 36–85

```
39 Вызывает check(InMainPanel->GetEditorList().IsValid())
41 Записывает в MainPanel значение InMainPanel
43 Операция — ChildSlot [ SNew(SVerticalBox) +SVerticalBox::Slot() .HAlign(HAlign_Fill) .AutoHeight() .Padding(FMargin(8.f, 0.f, 8.f, 0.f)) [ GeneratePanelToolbar() ] +SVerticalBox::Slot() .HAlign(HAlign_Fill) .AutoHeight() .Padding(FMargin(8.f, 0.f, 8.f, 0.f)) [ SAssignNew(AddConsoleObjectInputBoxPtr, SConsoleVariablesEditorCustomConsoleInputBox) .Visibility(EVisibility::Collapsed) .OnTextCommitted(this, &SConsoleVariablesEditorMainPanel::ValidateConsoleInputAndAddToCurrentPreset) ] +SVerticalBox::Slot() [ SNew(SSplitter) .Orientation(Orient_Vertical) .ResizeMode(ESplitterResizeMode::FixedSize) +SSplitter::Slot() [ MainPanel.Pin()->GetEditorList().Pin()->GetOrCreateWidget() ] +SSplitter::Slot() [ SAssignNew(MultiUserDetailsBox, SVerticalBox) .Visibility(EVisibility::Collapsed) ] ] ]
84 Вызывает CreateConcertButtonIfNeeded()
```

<a id="sym-165905"></a>

## SConsoleVariablesEditorMainPanel::~SConsoleVariablesEditorMainPanel

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/MainPanel/SConsoleVariablesEditorMainPanel.cpp, строка 87 · function

```
SConsoleVariablesEditorMainPanel::~SConsoleVariablesEditorMainPanel()
```

AST · строки 87–93

```
89 Вызывает MainPanel.Reset()
90 Вызывает ToolbarHBox.Reset()
91 Вызывает ConcertButtonPtr.Reset()
92 Вызывает MultiUserDetailsBox.Reset()
```

<a id="sym-165906"></a>

## SConsoleVariablesEditorMainPanel::ValidateConsoleInputAndAddToCurrentPreset

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/MainPanel/SConsoleVariablesEditorMainPanel.cpp, строка 95 · function

```
void SConsoleVariablesEditorMainPanel::ValidateConsoleInputAndAddToCurrentPreset(const FText & CommittedText) const
```

AST · строки 95–98

```
97 Вызывает MainPanel.Pin()->ValidateConsoleInputAndAddToCurrentPreset(CommittedText)
```

<a id="sym-165907"></a>

## SConsoleVariablesEditorMainPanel::RefreshMultiUserDetails

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/MainPanel/SConsoleVariablesEditorMainPanel.cpp, строка 100 · function

```
void SConsoleVariablesEditorMainPanel::RefreshMultiUserDetails() const
```

AST · строки 100–118

```
102 Объявляет — UConcertCVarSynchronization* CVarSync = GetMutableDefault<UConcertCVarSynchronization>();
104 Объявляет — UConcertCVarConfig* CVarConfig = GetMutableDefault<UConcertCVarConfig>();
106 Вызывает MultiUserDetailsBox->ClearChildren()
108 Операция — MultiUserDetailsBox->AddSlot() .AutoHeight() [ GetConcertDetailsWidget(CVarSync) ]
114 Операция — MultiUserDetailsBox->AddSlot() [ GetConcertDetailsWidget(CVarConfig) ]
```

<a id="sym-165908"></a>

## SConsoleVariablesEditorMainPanel::ToggleMultiUserDetails

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/MainPanel/SConsoleVariablesEditorMainPanel.cpp, строка 120 · function

```
void SConsoleVariablesEditorMainPanel::ToggleMultiUserDetails(ECheckBoxState CheckState) const
```

AST · строки 120–129

```
122 Объявляет — const bool bShouldBeVisible = CheckState == ECheckBoxState::Checked;
123 Вызывает MultiUserDetailsBox->SetVisibility(bShouldBeVisible ? EVisibility::SelfHitTestInvisible : EVisibility::Collapsed)
125 Если (bShouldBeVisible)
127   Вызывает RefreshMultiUserDetails()
```

<a id="sym-165909"></a>

## SConsoleVariablesEditorMainPanel::GeneratePanelToolbar

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/MainPanel/SConsoleVariablesEditorMainPanel.cpp, строка 131 · function

```
TSharedRef<SWidget> SConsoleVariablesEditorMainPanel::GeneratePanelToolbar()
```

AST · строки 131–180

```
133 Возвращает SAssignNew(ToolbarHBox, SHorizontalBox) // Add Console Variable button + SHorizontalBox::Slot() .VAlign(VAlign_Fill) .HAlign(HAlign_Left) .Padding(FMargin(0, 4)) [ SNew(SPositiveActionButton) .Text(LOCTEXT("ConsoleVariable", "Console Variable")) .OnClicked(this, &SConsoleVariablesEditorMainPanel::HandleAddConsoleVariableButtonClicked) ] // Presets Management Button + SHorizontalBox::Slot() .VAlign(VAlign_Center) .HAlign(HAlign_Right) .Padding(FMargin(8.f, 4, 0.f, 4)) [ SNew(SComboButton) .ToolTipText(LOCTEXT("PresetManagementButton_Tooltip", "Export the current CVar list to a preset, or import a copy of an existing preset.")) .ContentPadding(FMargin(4, 0.5f)) .ComboButtonStyle(&FAppStyle::Get().GetWidgetStyle<FComboButtonStyle>("ComboButton")) .OnGetMenuContent(this, &SConsoleVariablesEditorMainPanel::OnGeneratePresetsMenu) .ForegroundColor(FStyleColors::Foreground) .ButtonContent() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .Padding(0, 1, 4, 0) .AutoWidth() [ SNew(SImage) .Image(FAppStyle::Get().GetBrush("AssetEditor.SaveAsset")) .ColorAndOpacity(FSlateColor::UseForeground()) ] + SHorizontalBox::Slot() .Padding(0, 1, 0, 0) .AutoWidth() [ SNew(STextBlock) .Text(LOCTEXT("PresetsToolbarButton", "Presets")) ] ] ]
```

<a id="sym-165910"></a>

## SConsoleVariablesEditorMainPanel::HandleAddConsoleVariableButtonClicked

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/MainPanel/SConsoleVariablesEditorMainPanel.cpp, строка 182 · function

```
FReply SConsoleVariablesEditorMainPanel::HandleAddConsoleVariableButtonClicked()
```

AST · строки 182–194

```
184 Если (AddConsoleObjectInputBoxPtr.IsValid())
186   Вызывает AddConsoleObjectInputBoxPtr->SetVisibility(EVisibility::Visible)
188   Вызывает AddConsoleObjectInputBoxPtr->TakeKeyboardFocus()
190   Возвращает FReply::Handled()
193 Возвращает FReply::Unhandled()
```

<a id="sym-165911"></a>

## SConsoleVariablesEditorMainPanel::CreateConcertButtonIfNeeded

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/MainPanel/SConsoleVariablesEditorMainPanel.cpp, строка 196 · function

```
void SConsoleVariablesEditorMainPanel::CreateConcertButtonIfNeeded()
```

AST · строки 196–221

```
198 Если (MainPanel.Pin()->GetMultiUserManager().IsInitialized())
201   Операция — ToolbarHBox->AddSlot() .HAlign(HAlign_Right) .VAlign(VAlign_Center) .AutoWidth() .Padding(11.f, 1.f, 1.f, 1.f) [ SAssignNew(ConcertButtonPtr, SCheckBox) .Padding(4.f) .ToolTipText(LOCTEXT("ShowConcertSettings_Tip", "Show the multi-user controls for Console Variables")) .Style(&FAppStyle::Get().GetWidgetStyle<FCheckBoxStyle>("ToggleButtonCheckbox")) .ForegroundColor(FSlateColor::UseForeground()) .IsChecked(false) .OnCheckStateChanged_Raw(this, &SConsoleVariablesEditorMainPanel::ToggleMultiUserDetails) [ SNew(SImage) .Image(FConsoleVariablesEditorStyle::Get().GetBrush("Icons.MultiUser")) .ColorAndOpacity(FSlateColor::UseForeground()) ] ]
```

<a id="sym-165912"></a>

## SConsoleVariablesEditorMainPanel::OnGeneratePresetsMenu

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/MainPanel/SConsoleVariablesEditorMainPanel.cpp, строка 223 · function

```
TSharedRef<SWidget> SConsoleVariablesEditorMainPanel::OnGeneratePresetsMenu()
```

AST · строки 223–388

```
225 Объявляет — FMenuBuilder MenuBuilder(true, NULL);
227 Объявляет — IContentBrowserSingleton& ContentBrowser = FModuleManager::LoadModuleChecked<FContentBrowserModule>("ContentBrowser").Get();
230 Объявляет — const FText LoadedPresetName = MainPanel.Pin()->GetReferenceAssetOnDisk().IsValid() ? FText::Format( LoadedPresetFormatText, FText::FromString(MainPanel.Pin()->GetReferenceAssetOnDisk()->GetName())) : NoLoadedPresetText;
235 Объявляет — FUIAction PresetNameAction = FUIAction();
236 Записывает в PresetNameAction.CanExecuteAction значение FCanExecuteAction::CreateLambda([]() { return false; })
238 Вызывает MenuBuilder.AddMenuEntry( LoadedPresetName, LoadedPresetName, FSlateIcon(), PresetNameAction, NAME_None, EUserInterfaceActionType::None )
247 Вызывает MenuBuilder.AddMenuSeparator()
249 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("SavePreset_Text", "Save Preset"), LOCTEXT("SavePreset_Tooltip", "Save the current preset if one has been loaded. Otherwise, the Save As dialog will be opened."), FSlateIcon(FAppStyle::Get().GetStyleSetName(), "AssetEditor.SaveAsset"), FUIAction(FExecuteAction::CreateRaw(MainPanel.Pin().Get(), &FConsoleVariablesEditorMainPanel::SaveCurrentPreset)), NAME_None, EUserInterfaceActionType::Button )
258 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("SavePresetAs_Text", "Save Preset As"), LOCTEXT("SavePresetAs_Tooltip", "Save the current configuration as a new preset that can be shared between multiple jobs, or imported later as the base of a new configuration."), FSlateIcon(FAppStyle::Get().GetStyleSetName(), "AssetEditor.SaveAssetAs"), FUIAction(FExecuteAction::CreateRaw(MainPanel.Pin().Get(), &FConsoleVariablesEditorMainPanel::SaveCurrentPresetAs)), NAME_None, EUserInterfaceActionType::Button )
267 Объявляет — FAssetPickerConfig AssetPickerConfig;
269 Записывает в AssetPickerConfig.SelectionMode значение ESelectionMode::Single
270 Записывает в AssetPickerConfig.InitialAssetViewType значение EAssetViewType::Column
271 Записывает в AssetPickerConfig.bFocusSearchBoxWhenOpened значение true
272 Записывает в AssetPickerConfig.bAllowNullSelection значение false
273 Записывает в AssetPickerConfig.bShowBottomToolbar значение true
274 Записывает в AssetPickerConfig.bAutohideSearchBar значение false
275 Записывает в AssetPickerConfig.bAllowDragging значение false
276 Записывает в AssetPickerConfig.bCanShowClasses значение false
277 Записывает в AssetPickerConfig.bShowPathInColumnView значение true
278 Записывает в AssetPickerConfig.bShowTypeInColumnView значение false
279 Записывает в AssetPickerConfig.bSortByPathInColumnView значение false
280 Записывает в AssetPickerConfig.bForceShowEngineContent значение false
281 Записывает в AssetPickerConfig.bForceShowPluginContent значение false
283 Записывает в AssetPickerConfig.AssetShowWarningText значение LOCTEXT("NoPresets_Warning", "No Presets Found")
284 Вызывает AssetPickerConfig.Filter.ClassPaths.Add(UConsoleVariablesAsset::StaticClass()->GetClassPathName())
285 Записывает в AssetPickerConfig.Filter.bRecursiveClasses значение true
286 Записывает в AssetPickerConfig.OnAssetSelected значение FOnAssetSelected::CreateLambda( [this](const FAssetData& InAssetData) { if (MainPanel.IsValid()) { MainPanel.Pin()->ImportPreset(InAssetData); } })
296 Вызывает MenuBuilder.BeginSection(NAME_None, LOCTEXT("ImportPreset_MenuSection", "Import Preset"))
298 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("ImportPreset_ImportMode_Add", "Add Preset to Existing Console Variables"), LOCTEXT( "ImportPreset_ImportMode_Add_Tooltip", "Add the list of variables from the imported preset to the current preset, replacing the " "values of any overlapping variables with the values from the imported preset." ), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([this]() { if (UConsoleVariablesEditorProjectSettings* ProjectSettingsPtr = GetMutableDefault<UConsoleVariablesEditorProjectSettings>()) { ProjectSettingsPtr->PresetImportMode = EConsoleVariablesEditorPresetImportMode::AddToExisting; } }), FCanExecuteAction(), FIsActionChecked::CreateLambda([this]() { if (const UConsoleVariablesEditorProjectSettings* ProjectSettingsPtr = GetDefault<UConsoleVariablesEditorProjectSettings>()) { return ProjectSettingsPtr->PresetImportMode == EConsoleVariablesEditorPresetImportMode::AddToExisting; } return false; }) ), NAME_None, EUserInterfaceActionType::RadioButton )
331 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("ImportPreset_ImportMode_Replace", "Replace Console Variables with Preset"), LOCTEXT( "ImportPreset_ImportMode_Replace_Tooltip", "Completely replace the list of variables in the current preset, resetting them " "to their default values and removing them from the list before importing the new preset's variable list." ), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([this]() { if (UConsoleVariablesEditorProjectSettings* ProjectSettingsPtr = GetMutableDefault<UConsoleVariablesEditorProjectSettings>()) { ProjectSettingsPtr->PresetImportMode = EConsoleVariablesEditorPresetImportMode::ReplaceExisting; } }), FCanExecuteAction(), FIsActionChecked::CreateLambda([this]() { if (const UConsoleVariablesEditorProjectSettings* ProjectSettingsPtr = GetDefault<UConsoleVariablesEditorProjectSettings>()) { return ProjectSettingsPtr->PresetImportMode == EConsoleVariablesEditorPresetImportMode::ReplaceExisting; } return false; }) ), NAME_None, EUserInterfaceActionType::RadioButton )
364 Вызывает MenuBuilder.AddMenuSeparator()
366 Объявляет — TSharedRef<SWidget> PresetPicker = SNew(SBox) .MinDesiredWidth(400.f) .MinDesiredHeight(400.f) [ ContentBrowser.CreateAssetPicker(AssetPickerConfig) ];
373 Вызывает MenuBuilder.AddWidget(PresetPicker, FText(), true, false)
375 Вызывает MenuBuilder.EndSection()
377 Объявляет — TSharedRef<SWidget> Widget = MenuBuilder.MakeWidget();
378 Объявляет — FChildren* ChildWidgets = Widget->GetChildren();
379 Цикл — for (int32 ChildItr = 0; ChildItr < ChildWidgets->Num(); ChildItr++)
381   Объявляет — TSharedRef<SWidget> Child = ChildWidgets->GetChildAt(ChildItr);
383   Вызывает Child->EnableToolTipForceField(false)
385 Вызывает Widget->EnableToolTipForceField(false)
387 Возвращает Widget
```

<a id="sym-165913"></a>

## SConsoleVariablesEditorMainPanel::OnGeneratePresetsMenu::__anon58c76b870102

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/MainPanel/SConsoleVariablesEditorMainPanel.cpp, строка 236 · function

```
SConsoleVariablesEditorMainPanel::OnGeneratePresetsMenu::__anon58c76b870102()
```

Лямбда AST · строки 236–236

```
236 Захват лямбды — []
236 Возвращает false
```

<a id="sym-165914"></a>

## SConsoleVariablesEditorMainPanel::OnGeneratePresetsMenu::__anon58c76b870202

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/MainPanel/SConsoleVariablesEditorMainPanel.cpp, строка 288 · function

```
SConsoleVariablesEditorMainPanel::OnGeneratePresetsMenu::__anon58c76b870202(const FAssetData& InAssetData)
```

Лямбда AST · строки 288–293

```
287 Захват лямбды — [this]
289 Если (MainPanel.IsValid())
291   Вызывает MainPanel.Pin()->ImportPreset(InAssetData)
```

<a id="sym-165915"></a>

## SConsoleVariablesEditorMainPanel::OnGeneratePresetsMenu::__anon58c76b870302

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/MainPanel/SConsoleVariablesEditorMainPanel.cpp, строка 307 · function

```
SConsoleVariablesEditorMainPanel::OnGeneratePresetsMenu::__anon58c76b870302()
```

Лямбда AST · строки 307–314

```
307 Захват лямбды — [this]
308 Если (UConsoleVariablesEditorProjectSettings* ProjectSettingsPtr = GetMutableDefault<UConsoleVariablesEditorProjectSettings>())
311   Записывает в ProjectSettingsPtr->PresetImportMode значение EConsoleVariablesEditorPresetImportMode::AddToExisting
```

<a id="sym-165916"></a>

## SConsoleVariablesEditorMainPanel::OnGeneratePresetsMenu::__anon58c76b870402

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/MainPanel/SConsoleVariablesEditorMainPanel.cpp, строка 316 · function

```
SConsoleVariablesEditorMainPanel::OnGeneratePresetsMenu::__anon58c76b870402()
```

Лямбда AST · строки 316–325

```
316 Захват лямбды — [this]
317 Если (const UConsoleVariablesEditorProjectSettings* ProjectSettingsPtr = GetDefault<UConsoleVariablesEditorProjectSettings>())
320   Возвращает ProjectSettingsPtr->PresetImportMode == EConsoleVariablesEditorPresetImportMode::AddToExisting
324 Возвращает false
```

<a id="sym-165917"></a>

## SConsoleVariablesEditorMainPanel::OnGeneratePresetsMenu::__anon58c76b870502

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/MainPanel/SConsoleVariablesEditorMainPanel.cpp, строка 340 · function

```
SConsoleVariablesEditorMainPanel::OnGeneratePresetsMenu::__anon58c76b870502()
```

Лямбда AST · строки 340–347

```
340 Захват лямбды — [this]
341 Если (UConsoleVariablesEditorProjectSettings* ProjectSettingsPtr = GetMutableDefault<UConsoleVariablesEditorProjectSettings>())
344   Записывает в ProjectSettingsPtr->PresetImportMode значение EConsoleVariablesEditorPresetImportMode::ReplaceExisting
```

<a id="sym-165918"></a>

## SConsoleVariablesEditorMainPanel::OnGeneratePresetsMenu::__anon58c76b870602

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/MainPanel/SConsoleVariablesEditorMainPanel.cpp, строка 349 · function

```
SConsoleVariablesEditorMainPanel::OnGeneratePresetsMenu::__anon58c76b870602()
```

Лямбда AST · строки 349–358

```
349 Захват лямбды — [this]
350 Если (const UConsoleVariablesEditorProjectSettings* ProjectSettingsPtr = GetDefault<UConsoleVariablesEditorProjectSettings>())
353   Возвращает ProjectSettingsPtr->PresetImportMode == EConsoleVariablesEditorPresetImportMode::ReplaceExisting
357 Возвращает false
```

<a id="sym-165919"></a>

## SConsoleVariablesEditorMainPanel::GetConcertDetailsWidget

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/MainPanel/SConsoleVariablesEditorMainPanel.cpp, строка 390 · function

```
TSharedRef<SWidget> SConsoleVariablesEditorMainPanel::GetConcertDetailsWidget(UObject * InObject)
```

AST · строки 390–405

```
392 Объявляет — FPropertyEditorModule& PropertyEditorModule = FModuleManager::Get().LoadModuleChecked<FPropertyEditorModule>("PropertyEditor");
394 Объявляет — FDetailsViewArgs DetailsViewArgs;
395 Записывает в DetailsViewArgs.bAllowSearch значение false
396 Записывает в DetailsViewArgs.NameAreaSettings значение FDetailsViewArgs::HideNameArea
397 Записывает в DetailsViewArgs.bHideSelectionTip значение true
398 Записывает в DetailsViewArgs.bShowScrollBar значение false
400 Объявляет — TSharedRef<IDetailsView> Details = PropertyEditorModule.CreateDetailView(DetailsViewArgs);
402 Вызывает Details->SetObjects(TArray{InObject})
404 Возвращает Details
```

<a id="sym-165920"></a>

## SConsoleVariablesEditorMainPanel::SLATE_BEGIN_ARGS

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/MainPanel/SConsoleVariablesEditorMainPanel.h, строка 20 · function

```
SConsoleVariablesEditorMainPanel::SLATE_BEGIN_ARGS(SConsoleVariablesEditorMainPanel)
```

AST · строки 20–21

```
21 Пустое тело функции.
```

<a id="sym-165921"></a>

## SConsoleVariablesEditorMainPanel::SLATE_END_ARGS

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/MainPanel/SConsoleVariablesEditorMainPanel.h, строка 23 · prototype

```
SConsoleVariablesEditorMainPanel::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-165922"></a>

## SConsoleVariablesEditorMainPanel::ValidateConsoleInputAndAddToCurrentPreset

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/MainPanel/SConsoleVariablesEditorMainPanel.h, строка 30 · prototype

```
void SConsoleVariablesEditorMainPanel::ValidateConsoleInputAndAddToCurrentPreset(const FText & CommittedText) const
```

[Разбор связанной реализации](symbols-0166.md#sym-165906)

Комментарий исходника

```
A handler for when text is committed to the Console Input Box that appears when clicking the "Add Console Variable" button
```

<a id="sym-165923"></a>

## SConsoleVariablesEditorMainPanel::RefreshMultiUserDetails

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/MainPanel/SConsoleVariablesEditorMainPanel.h, строка 32 · prototype

```
void SConsoleVariablesEditorMainPanel::RefreshMultiUserDetails() const
```

[Разбор связанной реализации](symbols-0166.md#sym-165907)

<a id="sym-165924"></a>

## SConsoleVariablesEditorMainPanel::ToggleMultiUserDetails

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/MainPanel/SConsoleVariablesEditorMainPanel.h, строка 33 · prototype

```
void SConsoleVariablesEditorMainPanel::ToggleMultiUserDetails(ECheckBoxState CheckState) const
```

[Разбор связанной реализации](symbols-0166.md#sym-165908)

<a id="sym-165925"></a>

## SConsoleVariablesEditorMainPanel::GeneratePanelToolbar

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/MainPanel/SConsoleVariablesEditorMainPanel.h, строка 48 · prototype

```
TSharedRef<SWidget> SConsoleVariablesEditorMainPanel::GeneratePanelToolbar()
```

[Разбор связанной реализации](symbols-0166.md#sym-165909)

Комментарий исходника

```
Creates the toolbar at the top of the MainPanel widget
```

<a id="sym-165926"></a>

## SConsoleVariablesEditorMainPanel::HandleAddConsoleVariableButtonClicked

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/MainPanel/SConsoleVariablesEditorMainPanel.h, строка 50 · prototype

```
FReply SConsoleVariablesEditorMainPanel::HandleAddConsoleVariableButtonClicked()
```

[Разбор связанной реализации](symbols-0166.md#sym-165910)

<a id="sym-165927"></a>

## SConsoleVariablesEditorMainPanel::CreateConcertButtonIfNeeded

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/MainPanel/SConsoleVariablesEditorMainPanel.h, строка 52 · prototype

```
void SConsoleVariablesEditorMainPanel::CreateConcertButtonIfNeeded()
```

[Разбор связанной реализации](symbols-0166.md#sym-165911)

<a id="sym-165928"></a>

## SConsoleVariablesEditorMainPanel::OnGeneratePresetsMenu

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/MainPanel/SConsoleVariablesEditorMainPanel.h, строка 64 · prototype

```
TSharedRef<SWidget> SConsoleVariablesEditorMainPanel::OnGeneratePresetsMenu()
```

[Разбор связанной реализации](symbols-0166.md#sym-165912)

Комментарий исходника

```
Creates a special asset picker widget to display when the Save/Load button is clicked
```

<a id="sym-165929"></a>

## SConsoleVariablesEditorMainPanel::GetConcertDetailsWidget

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/MainPanel/SConsoleVariablesEditorMainPanel.h, строка 69 · prototype

```
TSharedRef<SWidget> SConsoleVariablesEditorMainPanel::GetConcertDetailsWidget(UObject * InObject)
```

[Разбор связанной реализации](symbols-0166.md#sym-165919)

Комментарий исходника

```
Generates a customized details widget given an object. Intended for multi-user settings display.
```

<a id="sym-165930"></a>

## SConsoleVariablesEditorGlobalSearchToggle::Construct

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/Widgets/SConsoleVariablesEditorGlobalSearchToggle.cpp, строка 15 · function

```
void SConsoleVariablesEditorGlobalSearchToggle::Construct(const FArguments & Args,const FText & InButtonText)
```

AST · строки 15–82

```
17 Записывает в OnToggleCtrlClicked значение Args._OnToggleCtrlClicked
18 Записывает в OnToggleAltClicked значение Args._OnToggleAltClicked
19 Записывает в OnToggleMiddleButtonClicked значение Args._OnToggleMiddleButtonClicked
20 Записывает в OnToggleRightButtonClicked значение Args._OnToggleRightButtonClicked
21 Записывает в OnToggleClickedOnce значение Args._OnToggleClickedOnce
23 Записывает в GlobalSearchText значение InButtonText
24 Записывает в CheckedColor значение USlateThemeManager::Get().GetColor(EStyleColor::Primary)
25 Записывает в UncheckedColor значение USlateThemeManager::Get().GetColor(EStyleColor::Black)
27 Операция — ChildSlot [ SNew(SBorder) .Padding(1.0f) .BorderImage(FAppStyle::Get().GetBrush("ContentBrowser.FilterBackground")) [ SAssignNew( ToggleButtonPtr, SCheckBox ) .Style(FAppStyle::Get(), "ContentBrowser.FilterButton") .ToolTipText(LOCTEXT("GlobalSearchPillButtonTooltip","Toggle this search")) .Padding(0.0f) .IsChecked(this, &SConsoleVariablesEditorGlobalSearchToggle::GetCheckedState) .OnCheckStateChanged_Lambda( [this](ECheckBoxState NewCheckboxState) { SetIsButtonChecked(!GetIsToggleChecked()); if (FSlateApplication::Get().GetModifierKeys().IsControlDown() && OnToggleCtrlClicked.IsBound()) { SetIsMarkedForDelete(true); OnToggleCtrlClicked.Execute(); } else if (FSlateApplication::Get().GetModifierKeys().IsAltDown() && OnToggleAltClicked.IsBound()) { SetIsMarkedForDelete(true); OnToggleAltClicked.Execute(); } else if (OnToggleClickedOnce.IsBound()) { SetIsMarkedForDelete(false); OnToggleClickedOnce.Execute(); } }) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .VAlign(VAlign_Center) .AutoWidth() [ SNew(SImage) .Image(FAppStyle::Get().GetBrush("ContentBrowser.FilterImage")) .ColorAndOpacity_Lambda([this]() { return GetIsToggleChecked() ? CheckedColor : UncheckedColor; }) ] +SHorizontalBox::Slot() .Padding(2.f) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(FText::Format(INVTEXT("\"{0}\""), GlobalSearchText)) // Show text in quotes ] ] ] ]
```

<a id="sym-165931"></a>

## SConsoleVariablesEditorGlobalSearchToggle::Construct::__anon76f5c6fd0102

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/Widgets/SConsoleVariablesEditorGlobalSearchToggle.cpp, строка 40 · function

```
SConsoleVariablesEditorGlobalSearchToggle::Construct::__anon76f5c6fd0102(ECheckBoxState NewCheckboxState)
```

Лямбда AST · строки 40–58

```
39 Захват лямбды — [this]
41 Вызывает SetIsButtonChecked(!GetIsToggleChecked())
43 Если (FSlateApplication::Get().GetModifierKeys().IsControlDown() && OnToggleCtrlClicked.IsBound())
45   Вызывает SetIsMarkedForDelete(true)
46   Вызывает OnToggleCtrlClicked.Execute()
48 Иначе
48   Если (FSlateApplication::Get().GetModifierKeys().IsAltDown() && OnToggleAltClicked.IsBound())
50     Вызывает SetIsMarkedForDelete(true)
51     Вызывает OnToggleAltClicked.Execute()
53   Иначе
53     Если (OnToggleClickedOnce.IsBound())
55       Вызывает SetIsMarkedForDelete(false)
56       Вызывает OnToggleClickedOnce.Execute()
```

<a id="sym-165932"></a>

## SConsoleVariablesEditorGlobalSearchToggle::Construct::__anon76f5c6fd0202

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/Widgets/SConsoleVariablesEditorGlobalSearchToggle.cpp, строка 68 · function

```
SConsoleVariablesEditorGlobalSearchToggle::Construct::__anon76f5c6fd0202()
```

Лямбда AST · строки 68–70

```
67 Захват лямбды — [this]
69 Возвращает GetIsToggleChecked() ? CheckedColor : UncheckedColor
```

<a id="sym-165933"></a>

## SConsoleVariablesEditorGlobalSearchToggle::~SConsoleVariablesEditorGlobalSearchToggle

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/Widgets/SConsoleVariablesEditorGlobalSearchToggle.cpp, строка 84 · function

```
SConsoleVariablesEditorGlobalSearchToggle::~SConsoleVariablesEditorGlobalSearchToggle()
```

AST · строки 84–93

```
86 Вызывает OnToggleCtrlClicked.Unbind()
87 Вызывает OnToggleAltClicked.Unbind()
88 Вызывает OnToggleMiddleButtonClicked.Unbind()
89 Вызывает OnToggleRightButtonClicked.Unbind()
90 Вызывает OnToggleClickedOnce.Unbind()
92 Вызывает ToggleButtonPtr.Reset()
```

<a id="sym-165934"></a>

## SConsoleVariablesEditorGlobalSearchToggle::OnMouseButtonDown

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/Widgets/SConsoleVariablesEditorGlobalSearchToggle.cpp, строка 95 · function

```
FReply SConsoleVariablesEditorGlobalSearchToggle::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

Возвращает результат FReply::Handled без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 95–98

```
97 Возвращает FReply::Handled()
```

<a id="sym-165935"></a>

## SConsoleVariablesEditorGlobalSearchToggle::OnMouseButtonUp

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/Widgets/SConsoleVariablesEditorGlobalSearchToggle.cpp, строка 100 · function

```
FReply SConsoleVariablesEditorGlobalSearchToggle::OnMouseButtonUp(const FGeometry & InMyGeometry,const FPointerEvent & InMouseEvent)
```

AST · строки 100–114

```
102 Если (InMouseEvent.GetEffectingButton() == EKeys::MiddleMouseButton && OnToggleMiddleButtonClicked.IsBound())
104   Вызывает SetIsMarkedForDelete(true)
105   Возвращает OnToggleMiddleButtonClicked.Execute().ReleaseMouseCapture()
107 Иначе
107   Если (InMouseEvent.GetEffectingButton() == EKeys::RightMouseButton && OnToggleRightButtonClicked.IsBound())
109     Вызывает SetIsMarkedForDelete(true)
110     Возвращает OnToggleRightButtonClicked.Execute().ReleaseMouseCapture()
113 Возвращает FReply::Handled().ReleaseMouseCapture()
```

<a id="sym-165936"></a>

## SConsoleVariablesEditorGlobalSearchToggle::GetIsToggleChecked

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/Widgets/SConsoleVariablesEditorGlobalSearchToggle.cpp, строка 116 · function

```
bool SConsoleVariablesEditorGlobalSearchToggle::GetIsToggleChecked() const
```

AST · строки 116–119

```
118 Возвращает bIsToggleChecked
```

<a id="sym-165937"></a>

## SConsoleVariablesEditorGlobalSearchToggle::GetCheckedState

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/Widgets/SConsoleVariablesEditorGlobalSearchToggle.cpp, строка 121 · function

```
ECheckBoxState SConsoleVariablesEditorGlobalSearchToggle::GetCheckedState() const
```

AST · строки 121–124

```
123 Возвращает GetIsToggleChecked() ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-165938"></a>

## SConsoleVariablesEditorGlobalSearchToggle::SetIsButtonChecked

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/Widgets/SConsoleVariablesEditorGlobalSearchToggle.cpp, строка 126 · function

```
void SConsoleVariablesEditorGlobalSearchToggle::SetIsButtonChecked(const bool bNewIsButtonChecked)
```

Выполняет присваивание bIsToggleChecked из bNewIsButtonChecked. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 126–129

```
128 Записывает в bIsToggleChecked значение bNewIsButtonChecked
```

<a id="sym-165939"></a>

## SConsoleVariablesEditorGlobalSearchToggle::GetIsMarkedForDelete

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/Widgets/SConsoleVariablesEditorGlobalSearchToggle.cpp, строка 131 · function

```
bool SConsoleVariablesEditorGlobalSearchToggle::GetIsMarkedForDelete() const
```

AST · строки 131–134

```
133 Возвращает bIsMarkedForDelete
```

<a id="sym-165940"></a>

## SConsoleVariablesEditorGlobalSearchToggle::SetIsMarkedForDelete

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/Widgets/SConsoleVariablesEditorGlobalSearchToggle.cpp, строка 136 · function

```
void SConsoleVariablesEditorGlobalSearchToggle::SetIsMarkedForDelete(const bool bNewMark)
```

Выполняет присваивание bIsMarkedForDelete из bNewMark. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 136–139

```
138 Записывает в bIsMarkedForDelete значение bNewMark
```

<a id="sym-165941"></a>

## SConsoleVariablesEditorGlobalSearchToggle::SLATE_BEGIN_ARGS

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/Widgets/SConsoleVariablesEditorGlobalSearchToggle.h, строка 16 · function

```
SConsoleVariablesEditorGlobalSearchToggle::SLATE_BEGIN_ARGS(SConsoleVariablesEditorGlobalSearchToggle)
```

AST · строки 16–17

```
17 Пустое тело функции.
```

<a id="sym-165942"></a>

## SConsoleVariablesEditorGlobalSearchToggle::SLATE_EVENT

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/Widgets/SConsoleVariablesEditorGlobalSearchToggle.h, строка 18 · prototype

```
SConsoleVariablesEditorGlobalSearchToggle::SLATE_EVENT(FOnClicked,OnToggleCtrlClicked)
```

[Одноимённые определения макроса](macros.md#macro-1810)

<a id="sym-165943"></a>

## SConsoleVariablesEditorGlobalSearchToggle::Construct

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/Widgets/SConsoleVariablesEditorGlobalSearchToggle.h, строка 25 · prototype

```
void SConsoleVariablesEditorGlobalSearchToggle::Construct(const FArguments & Args,const FText & InButtonText)
```

[Разбор связанной реализации](symbols-0166.md#sym-165930)

<a id="sym-165944"></a>

## SConsoleVariablesEditorGlobalSearchToggle::OnMouseButtonDown

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/Widgets/SConsoleVariablesEditorGlobalSearchToggle.h, строка 29 · prototype

```
FReply SConsoleVariablesEditorGlobalSearchToggle::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0166.md#sym-165934)

<a id="sym-165945"></a>

## SConsoleVariablesEditorGlobalSearchToggle::OnMouseButtonUp

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/Widgets/SConsoleVariablesEditorGlobalSearchToggle.h, строка 30 · prototype

```
FReply SConsoleVariablesEditorGlobalSearchToggle::OnMouseButtonUp(const FGeometry & InMyGeometry,const FPointerEvent & InMouseEvent)
```

[Разбор связанной реализации](symbols-0166.md#sym-165935)

<a id="sym-165946"></a>

## SConsoleVariablesEditorGlobalSearchToggle::GetIsToggleChecked

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/Widgets/SConsoleVariablesEditorGlobalSearchToggle.h, строка 33 · prototype

```
bool SConsoleVariablesEditorGlobalSearchToggle::GetIsToggleChecked() const
```

[Разбор связанной реализации](symbols-0166.md#sym-165936)

<a id="sym-165947"></a>

## SConsoleVariablesEditorGlobalSearchToggle::GetCheckedState

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/Widgets/SConsoleVariablesEditorGlobalSearchToggle.h, строка 34 · prototype

```
ECheckBoxState SConsoleVariablesEditorGlobalSearchToggle::GetCheckedState() const
```

[Разбор связанной реализации](symbols-0166.md#sym-165937)

<a id="sym-165948"></a>

## SConsoleVariablesEditorGlobalSearchToggle::SetIsButtonChecked

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/Widgets/SConsoleVariablesEditorGlobalSearchToggle.h, строка 35 · prototype

```
void SConsoleVariablesEditorGlobalSearchToggle::SetIsButtonChecked(const bool bNewIsButtonChecked)
```

[Разбор связанной реализации](symbols-0166.md#sym-165938)

<a id="sym-165949"></a>

## SConsoleVariablesEditorGlobalSearchToggle::GetIsMarkedForDelete

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/Widgets/SConsoleVariablesEditorGlobalSearchToggle.h, строка 37 · prototype

```
bool SConsoleVariablesEditorGlobalSearchToggle::GetIsMarkedForDelete() const
```

[Разбор связанной реализации](symbols-0166.md#sym-165939)

<a id="sym-165950"></a>

## SConsoleVariablesEditorGlobalSearchToggle::SetIsMarkedForDelete

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/Widgets/SConsoleVariablesEditorGlobalSearchToggle.h, строка 38 · prototype

```
void SConsoleVariablesEditorGlobalSearchToggle::SetIsMarkedForDelete(const bool bNewMark)
```

[Разбор связанной реализации](symbols-0166.md#sym-165940)

<a id="sym-165951"></a>

## SConsoleVariablesEditorGlobalSearchToggle::GetGlobalSearchText

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/Widgets/SConsoleVariablesEditorGlobalSearchToggle.h, строка 40 · function

```
const FText & SConsoleVariablesEditorGlobalSearchToggle::GetGlobalSearchText()
```

Границы Ctags · строки 40–43

```
42 Возвращает GlobalSearchText
```

<a id="sym-165952"></a>

## SConsoleVariablesEditorTooltipWidget::SLATE_BEGIN_ARGS

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/Widgets/SConsoleVariablesEditorTooltipWidget.h, строка 17 · function

```
SConsoleVariablesEditorTooltipWidget::SLATE_BEGIN_ARGS(SConsoleVariablesEditorTooltipWidget)
```

AST · строки 17–18

```
18 Пустое тело функции.
```

<a id="sym-165953"></a>

## SConsoleVariablesEditorTooltipWidget::SLATE_END_ARGS

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/Widgets/SConsoleVariablesEditorTooltipWidget.h, строка 20 · function

```
SConsoleVariablesEditorTooltipWidget::SLATE_END_ARGS()
```

Границы Ctags · строки 20–61

```
24 Объявляет — TSharedPtr<SVerticalBox> VerticalBox;
26 Операция — ChildSlot [ SAssignNew(VerticalBox, SVerticalBox) +SVerticalBox::Slot() .AutoHeight() .Padding(0, 0, 0, 4) [ SNew(SBorder) .Padding(6) .BorderImage(FAppStyle::Get().GetBrush("ContentBrowser.TileViewTooltip.ContentBorder")) [ SNew(STextBlock) .Text(FText::FromString(InCommandName)) .Font(FAppStyle::Get().GetFontStyle("ContentBrowser.TileViewTooltip.NameFont")) .AutoWrapText(true) ] ] ]
46 Если (!InHelpString.IsEmpty())
48   Операция — VerticalBox->AddSlot() .AutoHeight() [ SNew(SBorder) .Padding(6) .BorderImage(FAppStyle::Get().GetBrush("ContentBrowser.TileViewTooltip.ContentBorder")) [ SNew(STextBlock) .Text(FText::FromString(InHelpString)) .AutoWrapText(true) ] ]
```

<a id="sym-165954"></a>

## SConsoleVariablesEditorTooltipWidget::MakeTooltip

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Private/Views/Widgets/SConsoleVariablesEditorTooltipWidget.h, строка 63 · function

```
TSharedRef<SToolTip> SConsoleVariablesEditorTooltipWidget::MakeTooltip(const FString InCommandName,const FString InHelpString)
```

AST · строки 63–75

```
65 Возвращает SNew(SToolTip) .BorderImage(FAppStyle::Get().GetBrush("ContentBrowser.TileViewTooltip.NonContentBorder")) [ SNew(SBox) .WidthOverride(TooltipWindowWidth) [ SNew(SConsoleVariablesEditorTooltipWidget, InCommandName, InHelpString) ] ]
```

<a id="sym-165955"></a>

## FConsoleVariablesEditorCommandInfo::FConsoleVariablesEditorCommandInfo

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Public/ConsoleVariablesEditorCommandInfo.h, строка 34 · function

```
FConsoleVariablesEditorCommandInfo::FConsoleVariablesEditorCommandInfo(const FString & InCommand)
```

AST · строки 34–48

```
35 Инициализирует — : Command(InCommand)
37 Если (GetConsoleObjectPtr())
39   Записывает в ObjectType значение EConsoleObjectType::Command
41   Если (const IConsoleVariable* AsVariable = GetConsoleVariablePtr())
43     Записывает в ObjectType значение EConsoleObjectType::Variable
44     Записывает в StartupValueAsString значение AsVariable->GetString()
45     Записывает в StartupSource значение GetSource()
```

<a id="sym-165956"></a>

## FConsoleVariablesEditorCommandInfo::~FConsoleVariablesEditorCommandInfo

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Public/ConsoleVariablesEditorCommandInfo.h, строка 50 · function

```
FConsoleVariablesEditorCommandInfo::~FConsoleVariablesEditorCommandInfo()
```

AST · строки 50–59

```
52 Если (!IsEngineExitRequested())
54   Если (IConsoleVariable* AsVariable = GetConsoleVariablePtr())
56     Вызывает AsVariable->OnChangedDelegate().Remove(OnVariableChangedCallbackHandle)
```

<a id="sym-165957"></a>

## FConsoleVariablesEditorCommandInfo::operator ==

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Public/ConsoleVariablesEditorCommandInfo.h, строка 61 · function

```
bool FConsoleVariablesEditorCommandInfo::operator ==(const FConsoleVariablesEditorCommandInfo & Comparator) const
```

Возвращает результат Command.Equals с аргументами Comparator.Command, ESearchCase::IgnoreCase. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 61–64

```
63 Возвращает Command.Equals(Comparator.Command, ESearchCase::IgnoreCase)
```

<a id="sym-165958"></a>

## FConsoleVariablesEditorCommandInfo::SetIfChangedInCurrentPreset

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Public/ConsoleVariablesEditorCommandInfo.h, строка 66 · function

```
void FConsoleVariablesEditorCommandInfo::SetIfChangedInCurrentPreset(const bool bNewSetting)
```

Выполняет присваивание bSetInCurrentSession из bNewSetting. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 66–69

```
68 Записывает в bSetInCurrentSession значение bNewSetting
```

<a id="sym-165959"></a>

## FConsoleVariablesEditorCommandInfo::ExecuteCommand

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Public/ConsoleVariablesEditorCommandInfo.h, строка 78 · prototype

```
UE_API void FConsoleVariablesEditorCommandInfo::ExecuteCommand(const FString & NewValueAsString,const bool bShouldTransactInConcert=true,const bool bSetInSession=true,const bool bIsInteractiveChange=false)
```

[Разбор связанной реализации](symbols-0166.md#sym-165242)

Комментарий исходника

```
Sets a variable to the specified value whilst maintaining its SetBy flag.
Non-variables will be executed through the console.
@param bShouldTransactInConcert If true, send this value to multi-user.
@param bSetInSession If true, this CommandInfo's associated variable row will display "Session" in the UI.
@param bIsInteractiveChange If true, don't print the command or send it to multi-user/concert.
```

<a id="sym-165960"></a>

## FConsoleVariablesEditorCommandInfo::PrintCommandOrVariable

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Public/ConsoleVariablesEditorCommandInfo.h, строка 85 · prototype

```
UE_API void FConsoleVariablesEditorCommandInfo::PrintCommandOrVariable()
```

[Разбор связанной реализации](symbols-0166.md#sym-165243)

Комментарий исходника

```
Prints the current value or state of the command, similar to the text generated in teh output log when entering a command manually.
```

<a id="sym-165961"></a>

## FConsoleVariablesEditorCommandInfo::GetConsoleObjectPtr

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Public/ConsoleVariablesEditorCommandInfo.h, строка 88 · prototype

```
UE_API IConsoleObject * FConsoleVariablesEditorCommandInfo::GetConsoleObjectPtr()
```

[Разбор связанной реализации](symbols-0166.md#sym-165244)

Комментарий исходника

```
Get a reference to the cached console object. May return nullptr if unregistered.
```

<a id="sym-165962"></a>

## FConsoleVariablesEditorCommandInfo::GetConsoleVariablePtr

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Public/ConsoleVariablesEditorCommandInfo.h, строка 91 · prototype

```
UE_API IConsoleVariable * FConsoleVariablesEditorCommandInfo::GetConsoleVariablePtr()
```

[Разбор связанной реализации](symbols-0166.md#sym-165245)

Комментарий исходника

```
Return the console object as a console variable object if applicable. May return nullptr if unregistered.
```

<a id="sym-165963"></a>

## FConsoleVariablesEditorCommandInfo::GetConsoleCommandPtr

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Public/ConsoleVariablesEditorCommandInfo.h, строка 97 · prototype

```
UE_API IConsoleCommand * FConsoleVariablesEditorCommandInfo::GetConsoleCommandPtr()
```

[Разбор связанной реализации](symbols-0166.md#sym-165246)

Комментарий исходника

```
Return the console object as a console command object if applicable.
Does not consider externally parsed console commands, as they have no associated objects.
```

<a id="sym-165964"></a>

## FConsoleVariablesEditorCommandInfo::GetCurrentWorld

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Public/ConsoleVariablesEditorCommandInfo.h, строка 99 · prototype

```
UE_API UWorld * FConsoleVariablesEditorCommandInfo::GetCurrentWorld()
```

[Разбор связанной реализации](symbols-0166.md#sym-165247)

<a id="sym-165965"></a>

## FConsoleVariablesEditorCommandInfo::GetHelpText

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Public/ConsoleVariablesEditorCommandInfo.h, строка 101 · prototype

```
UE_API FString FConsoleVariablesEditorCommandInfo::GetHelpText()
```

[Разбор связанной реализации](symbols-0166.md#sym-165248)

<a id="sym-165966"></a>

## FConsoleVariablesEditorCommandInfo::GetSource

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Public/ConsoleVariablesEditorCommandInfo.h, строка 103 · prototype

```
UE_API EConsoleVariableFlags FConsoleVariablesEditorCommandInfo::GetSource()
```

[Разбор связанной реализации](symbols-0166.md#sym-165249)

<a id="sym-165967"></a>

## FConsoleVariablesEditorCommandInfo::ClearSourceFlags

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Public/ConsoleVariablesEditorCommandInfo.h, строка 105 · prototype

```
UE_API void FConsoleVariablesEditorCommandInfo::ClearSourceFlags()
```

[Разбор связанной реализации](symbols-0166.md#sym-165250)

<a id="sym-165968"></a>

## FConsoleVariablesEditorCommandInfo::SetSourceFlag

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Public/ConsoleVariablesEditorCommandInfo.h, строка 107 · prototype

```
UE_API void FConsoleVariablesEditorCommandInfo::SetSourceFlag(const EConsoleVariableFlags InSource)
```

[Разбор связанной реализации](symbols-0166.md#sym-165251)

<a id="sym-165969"></a>

## FConsoleVariablesEditorCommandInfo::GetSourceAsText

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Public/ConsoleVariablesEditorCommandInfo.h, строка 109 · prototype

```
UE_API FText FConsoleVariablesEditorCommandInfo::GetSourceAsText()
```

[Разбор связанной реализации](symbols-0166.md#sym-165252)

<a id="sym-165970"></a>

## FConsoleVariablesEditorCommandInfo::ConvertConsoleVariableSetByFlagToText

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Public/ConsoleVariablesEditorCommandInfo.h, строка 111 · prototype

```
UE_API FText FConsoleVariablesEditorCommandInfo::ConvertConsoleVariableSetByFlagToText(const EConsoleVariableFlags InFlag)
```

[Разбор связанной реализации](symbols-0166.md#sym-165253)

<a id="sym-165971"></a>

## FConsoleVariablesEditorCommandInfo::GetCurrentValueAsString

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Public/ConsoleVariablesEditorCommandInfo.h, строка 117 · prototype

```
UE_API bool FConsoleVariablesEditorCommandInfo::GetCurrentValueAsString(FString & OutValueAsString)
```

[Разбор связанной реализации](symbols-0166.md#sym-165255)

Комментарий исходника

```
If this console object is a variable, get its value as string via OutValueAsString.
If it's not a variable type (such as a command) then this function will return false.
```

<a id="sym-165972"></a>

## FConsoleVariablesEditorCommandInfo::IsCurrentValueDifferentFromInputValue

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Public/ConsoleVariablesEditorCommandInfo.h, строка 119 · prototype

```
UE_API bool FConsoleVariablesEditorCommandInfo::IsCurrentValueDifferentFromInputValue(const FString & InValueToCompare)
```

[Разбор связанной реализации](symbols-0166.md#sym-165256)

<a id="sym-165973"></a>

## FConsoleVariablesEditorCommandInfo::OnConsoleVariableChanged

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Public/ConsoleVariablesEditorCommandInfo.h, строка 121 · prototype

```
UE_API void FConsoleVariablesEditorCommandInfo::OnConsoleVariableChanged(IConsoleVariable * ChangedVariable)
```

[Разбор связанной реализации](symbols-0166.md#sym-165257)

<a id="sym-165974"></a>

## UConsoleVariablesEditorFunctionLibrary::GetCurrentlyLoadedPreset

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Public/ConsoleVariablesEditorFunctionLibrary.h, строка 26 · prototype

```
UE_API UConsoleVariablesAsset * UConsoleVariablesEditorFunctionLibrary::GetCurrentlyLoadedPreset()
```

[Разбор связанной реализации](symbols-0166.md#sym-165258)

Комментарий исходника

```
Return the currently loaded list of variables in the Console Variables Editor.
```

<a id="sym-165975"></a>

## UConsoleVariablesEditorFunctionLibrary::LoadPresetIntoConsoleVariablesEditor

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Public/ConsoleVariablesEditorFunctionLibrary.h, строка 30 · prototype

```
UE_API void UConsoleVariablesEditorFunctionLibrary::LoadPresetIntoConsoleVariablesEditor(const UConsoleVariablesAsset * InAsset,const EConsoleVariablesEditorPresetImportMode InImportMode=EConsoleVariablesEditorPresetImportMode::AddToExisting)
```

[Разбор связанной реализации](symbols-0166.md#sym-165259)

Комментарий исходника

```
Loads the given asset in the Console Variables Editor and sets all its variable values.
```

<a id="sym-165976"></a>

## UConsoleVariablesEditorFunctionLibrary::CopyCurrentListToAsset

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Public/ConsoleVariablesEditorFunctionLibrary.h, строка 38 · prototype

```
UE_API bool UConsoleVariablesEditorFunctionLibrary::CopyCurrentListToAsset(UConsoleVariablesAsset * InAsset)
```

[Разбор связанной реализации](symbols-0166.md#sym-165260)

Комментарий исходника

```
Saves the current list in the Console Variables Editor to the given asset.
The Asset will not be automatically saved.
@return true if successful.
```

<a id="sym-165977"></a>

## UConsoleVariablesEditorFunctionLibrary::AddValidatedCommandToCurrentPreset

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Public/ConsoleVariablesEditorFunctionLibrary.h, строка 46 · prototype

```
UE_API bool UConsoleVariablesEditorFunctionLibrary::AddValidatedCommandToCurrentPreset(const FString NewCommand)
```

[Разбор связанной реализации](symbols-0166.md#sym-165261)

Комментарий исходника

```
Adds a validated command to the current preset with its current value.
The Asset will not be automatically saved.
@return true if successful.
```

<a id="sym-165978"></a>

## UConsoleVariablesEditorFunctionLibrary::RemoveCommandFromCurrentPreset

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Public/ConsoleVariablesEditorFunctionLibrary.h, строка 54 · prototype

```
UE_API bool UConsoleVariablesEditorFunctionLibrary::RemoveCommandFromCurrentPreset(const FString NewCommand)
```

[Разбор связанной реализации](symbols-0166.md#sym-165262)

Комментарий исходника

```
Removes a command from the current preset if it exists in the saved data.
The Asset will not be automatically saved.
@return true if successful.
```

<a id="sym-165979"></a>

## UConsoleVariablesEditorFunctionLibrary::GetListOfCommandsFromPreset

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Public/ConsoleVariablesEditorFunctionLibrary.h, строка 58 · prototype

```
UE_API bool UConsoleVariablesEditorFunctionLibrary::GetListOfCommandsFromPreset(const UConsoleVariablesAsset * InAsset,TArray<FString> & OutCommandList)
```

[Разбор связанной реализации](symbols-0166.md#sym-165263)

Комментарий исходника

```
Return an array of strings containing the command names for each command found in the given preset.
```

<a id="sym-165980"></a>

## UConsoleVariablesEditorFunctionLibrary::SetConsoleVariableByName_Float

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Public/ConsoleVariablesEditorFunctionLibrary.h, строка 62 · prototype

```
UE_API bool UConsoleVariablesEditorFunctionLibrary::SetConsoleVariableByName_Float(const FString InCommandName,const float InValue)
```

[Разбор связанной реализации](symbols-0166.md#sym-165264)

Комментарий исходника

```
Set a console variable value directly. Returns true if the console object exists.
```

<a id="sym-165981"></a>

## UConsoleVariablesEditorFunctionLibrary::SetConsoleVariableByName_Bool

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Public/ConsoleVariablesEditorFunctionLibrary.h, строка 66 · prototype

```
UE_API bool UConsoleVariablesEditorFunctionLibrary::SetConsoleVariableByName_Bool(const FString InCommandName,const bool InValue)
```

[Разбор связанной реализации](symbols-0166.md#sym-165265)

Комментарий исходника

```
Set a console variable value directly. Returns true if the console object exists.
```

<a id="sym-165982"></a>

## UConsoleVariablesEditorFunctionLibrary::SetConsoleVariableByName_Int

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Public/ConsoleVariablesEditorFunctionLibrary.h, строка 70 · prototype

```
UE_API bool UConsoleVariablesEditorFunctionLibrary::SetConsoleVariableByName_Int(const FString InCommandName,const int32 InValue)
```

[Разбор связанной реализации](symbols-0166.md#sym-165266)

Комментарий исходника

```
Set a console variable value directly. Returns true if the console object exists.
```

<a id="sym-165983"></a>

## UConsoleVariablesEditorFunctionLibrary::SetConsoleVariableByName_String

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Public/ConsoleVariablesEditorFunctionLibrary.h, строка 74 · prototype

```
UE_API bool UConsoleVariablesEditorFunctionLibrary::SetConsoleVariableByName_String(const FString InCommandName,const FString InValue)
```

[Разбор связанной реализации](symbols-0166.md#sym-165267)

Комментарий исходника

```
Set a console variable value directly. Returns true if the console object exists.
```

<a id="sym-165984"></a>

## UConsoleVariablesEditorFunctionLibrary::GetConsoleVariableStringValue

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Public/ConsoleVariablesEditorFunctionLibrary.h, строка 78 · prototype

```
UE_API bool UConsoleVariablesEditorFunctionLibrary::GetConsoleVariableStringValue(const FString InCommandName,FString & OutValue)
```

[Разбор связанной реализации](symbols-0166.md#sym-165268)

Комментарий исходника

```
Get a console variable's string value directly. Returns true if the console object exists.
```

<a id="sym-165985"></a>

## UConsoleVariablesEditorFunctionLibrary::GetConsoleVariableSourceByName

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Public/ConsoleVariablesEditorFunctionLibrary.h, строка 82 · prototype

```
UE_API bool UConsoleVariablesEditorFunctionLibrary::GetConsoleVariableSourceByName(const FString InCommandName,FString & OutValue)
```

[Разбор связанной реализации](symbols-0166.md#sym-165269)

Комментарий исходника

```
Set a console variable value directly. Returns true if the console object exists.
```

<a id="sym-165986"></a>

## UConsoleVariablesEditorFunctionLibrary::GetEnableMultiUserCVarSync

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Public/ConsoleVariablesEditorFunctionLibrary.h, строка 86 · prototype

```
UE_API bool UConsoleVariablesEditorFunctionLibrary::GetEnableMultiUserCVarSync()
```

[Разбор связанной реализации](symbols-0166.md#sym-165270)

Комментарий исходника

```
Return whether the Multi-user sync setting for the current instance of the editor is enabled.
```

<a id="sym-165987"></a>

## UConsoleVariablesEditorFunctionLibrary::SetEnableMultiUserCVarSync

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Public/ConsoleVariablesEditorFunctionLibrary.h, строка 90 · prototype

```
UE_API void UConsoleVariablesEditorFunctionLibrary::SetEnableMultiUserCVarSync(bool bNewSetting)
```

[Разбор связанной реализации](symbols-0166.md#sym-165271)

Комментарий исходника

```
Enable or disable the Multi-user sync setting for the current instance of the editor.
```

<a id="sym-165988"></a>

## DECLARE_LOG_CATEGORY_CLASS

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Public/ConsoleVariablesEditorLog.h, строка 7 · prototype

```
DECLARE_LOG_CATEGORY_CLASS(LogConsoleVariablesEditor,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-327)

<a id="sym-165989"></a>

## FConsoleVariablesEditorModule::Get

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Public/ConsoleVariablesEditorModule.h, строка 25 · prototype

```
FConsoleVariablesEditorModule & FConsoleVariablesEditorModule::Get()
```

[Разбор связанной реализации](symbols-0166.md#sym-165273)

<a id="sym-165990"></a>

## FConsoleVariablesEditorModule::StartupModule

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Public/ConsoleVariablesEditorModule.h, строка 28 · prototype

```
void FConsoleVariablesEditorModule::StartupModule()
```

[Разбор связанной реализации](symbols-0166.md#sym-165274)

Комментарий исходника

```
~ Begin IModuleInterface Interface
```

<a id="sym-165991"></a>

## FConsoleVariablesEditorModule::PreUnloadCallback

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Public/ConsoleVariablesEditorModule.h, строка 29 · prototype

```
void FConsoleVariablesEditorModule::PreUnloadCallback()
```

[Разбор связанной реализации](symbols-0166.md#sym-165275)

<a id="sym-165992"></a>

## FConsoleVariablesEditorModule::ShutdownModule

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Public/ConsoleVariablesEditorModule.h, строка 30 · prototype

```
void FConsoleVariablesEditorModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0166.md#sym-165276)

<a id="sym-165993"></a>

## FConsoleVariablesEditorModule::SavePreset

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Public/ConsoleVariablesEditorModule.h, строка 33 · prototype

```
void FConsoleVariablesEditorModule::SavePreset() const
```

[Разбор связанной реализации](symbols-0166.md#sym-165277)

<a id="sym-165994"></a>

## FConsoleVariablesEditorModule::SaveSpecificPreset

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Public/ConsoleVariablesEditorModule.h, строка 34 · prototype

```
void FConsoleVariablesEditorModule::SaveSpecificPreset(const TObjectPtr<UConsoleVariablesAsset> Preset) const
```

[Разбор связанной реализации](symbols-0166.md#sym-165278)

<a id="sym-165995"></a>

## FConsoleVariablesEditorModule::SavePresetAs

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Public/ConsoleVariablesEditorModule.h, строка 35 · prototype

```
void FConsoleVariablesEditorModule::SavePresetAs() const
```

[Разбор связанной реализации](symbols-0166.md#sym-165279)

<a id="sym-165996"></a>

## FConsoleVariablesEditorModule::SaveSpecificPresetAs

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Public/ConsoleVariablesEditorModule.h, строка 36 · prototype

```
void FConsoleVariablesEditorModule::SaveSpecificPresetAs(const TObjectPtr<UConsoleVariablesAsset> Preset) const
```

[Разбор связанной реализации](symbols-0166.md#sym-165280)

<a id="sym-165997"></a>

## FConsoleVariablesEditorModule::OpenConsoleVariablesDialogWithPreset

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Public/ConsoleVariablesEditorModule.h, строка 37 · prototype

```
void FConsoleVariablesEditorModule::OpenConsoleVariablesDialogWithPreset(const TObjectPtr<UConsoleVariablesAsset> Preset) const
```

[Разбор связанной реализации](symbols-0166.md#sym-165281)

<a id="sym-165998"></a>

## FConsoleVariablesEditorModule::OpenConsoleVariablesDialogWithAssetSelected

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Public/ConsoleVariablesEditorModule.h, строка 38 · prototype

```
void FConsoleVariablesEditorModule::OpenConsoleVariablesDialogWithAssetSelected(const FAssetData & InAssetData,const EConsoleVariablesEditorPresetImportMode InImportMode=EConsoleVariablesEditorPresetImportMode::UseDefault) const
```

[Разбор связанной реализации](symbols-0166.md#sym-165282)

<a id="sym-165999"></a>

## FConsoleVariablesEditorModule::QueryAndBeginTrackingConsoleVariables

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Public/ConsoleVariablesEditorModule.h, строка 41 · prototype

```
void FConsoleVariablesEditorModule::QueryAndBeginTrackingConsoleVariables()
```

[Разбор связанной реализации](symbols-0166.md#sym-165283)

Комментарий исходника

```
Find all console variables and cache their startup values
```

<a id="sym-166000"></a>

## FConsoleVariablesEditorModule::AddConsoleObjectCommandInfoToMainReference

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/Public/ConsoleVariablesEditorModule.h, строка 43 · prototype

```
void FConsoleVariablesEditorModule::AddConsoleObjectCommandInfoToMainReference(TSharedRef<FConsoleVariablesEditorCommandInfo> InCommandInfo)
```

[Разбор связанной реализации](symbols-0166.md#sym-165285)

