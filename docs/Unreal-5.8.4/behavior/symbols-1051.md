# Записи 1050001–1051000

[По модулям](README.md) · [Предыдущий том](symbols-1050.md) · [Следующий том](symbols-1052.md)

<a id="sym-1050001"></a>

## FLandscapeEditLayerCustomizationCommon::OnToggleVisibility

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_EditLayers.h, строка 31 · prototype

```
FReply FLandscapeEditLayerCustomizationCommon::OnToggleVisibility(int32 InLayerIndex)
```

[Разбор связанной реализации](symbols-1050.md#sym-1049956)

<a id="sym-1050002"></a>

## FLandscapeEditLayerCustomizationCommon::GetVisibilityBrushForLayer

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_EditLayers.h, строка 32 · prototype

```
const FSlateBrush * FLandscapeEditLayerCustomizationCommon::GetVisibilityBrushForLayer(int32 InLayerIndex) const
```

[Разбор связанной реализации](symbols-1050.md#sym-1049957)

<a id="sym-1050003"></a>

## FLandscapeEditLayerCustomizationCommon::OnLayerSelectionChanged

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_EditLayers.h, строка 34 · prototype

```
void FLandscapeEditLayerCustomizationCommon::OnLayerSelectionChanged(int32 LayerIndex)
```

[Разбор связанной реализации](symbols-1050.md#sym-1049958)

<a id="sym-1050004"></a>

## FLandscapeEditLayerCustomizationCommon::ShowOnlySelectedLayer

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_EditLayers.h, строка 35 · prototype

```
void FLandscapeEditLayerCustomizationCommon::ShowOnlySelectedLayer(int32 InLayerIndex)
```

[Разбор связанной реализации](symbols-1050.md#sym-1049959)

<a id="sym-1050005"></a>

## FLandscapeEditLayerCustomizationCommon::ShowAllLayers

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_EditLayers.h, строка 36 · prototype

```
void FLandscapeEditLayerCustomizationCommon::ShowAllLayers()
```

[Разбор связанной реализации](symbols-1050.md#sym-1049960)

<a id="sym-1050006"></a>

## FLandscapeEditLayerCustomizationCommon::GetLayerAlpha

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_EditLayers.h, строка 38 · prototype

```
TOptional<float> FLandscapeEditLayerCustomizationCommon::GetLayerAlpha(int32 InLayerIndex) const
```

[Разбор связанной реализации](symbols-1050.md#sym-1049961)

<a id="sym-1050007"></a>

## FLandscapeEditLayerCustomizationCommon::GetLayerAlphaMinValue

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_EditLayers.h, строка 39 · prototype

```
float FLandscapeEditLayerCustomizationCommon::GetLayerAlphaMinValue() const
```

[Разбор связанной реализации](symbols-1050.md#sym-1049962)

<a id="sym-1050008"></a>

## FLandscapeEditLayerCustomizationCommon::CanSetLayerAlpha

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_EditLayers.h, строка 40 · prototype

```
bool FLandscapeEditLayerCustomizationCommon::CanSetLayerAlpha(int32 InLayerIndex,FText & OutReason) const
```

[Разбор связанной реализации](symbols-1050.md#sym-1049963)

<a id="sym-1050009"></a>

## FLandscapeEditLayerCustomizationCommon::SetLayerAlpha

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_EditLayers.h, строка 41 · prototype

```
void FLandscapeEditLayerCustomizationCommon::SetLayerAlpha(float InAlpha,int32 InLayerIndex,bool bCommit,int32 InSliderIndex)
```

[Разбор связанной реализации](symbols-1050.md#sym-1049964)

<a id="sym-1050010"></a>

## FLandscapeEditLayerContextMenuCustomization_Base::MakeInstance

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_EditLayers.h, строка 48 · prototype

```
TSharedRef<IEditLayerCustomization> FLandscapeEditLayerContextMenuCustomization_Base::MakeInstance()
```

[Разбор связанной реализации](symbols-1050.md#sym-1049965)

<a id="sym-1050011"></a>

## FLandscapeEditLayerContextMenuCustomization_Base::CustomizeContextMenu

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_EditLayers.h, строка 51 · prototype

```
void FLandscapeEditLayerContextMenuCustomization_Base::CustomizeContextMenu(ULandscapeEditLayerBase * InEditLayer,FEditLayerCategoryToEntryMap & OutContextMenuEntryMap)
```

[Разбор связанной реализации](symbols-1050.md#sym-1049966)

Комментарий исходника

```
IEditLayerCustomization interface
```

<a id="sym-1050012"></a>

## FLandscapeEditLayerContextMenuCustomization_Layer::MakeInstance

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_EditLayers.h, строка 58 · prototype

```
TSharedRef<IEditLayerCustomization> FLandscapeEditLayerContextMenuCustomization_Layer::MakeInstance()
```

[Разбор связанной реализации](symbols-1050.md#sym-1049977)

<a id="sym-1050013"></a>

## FLandscapeEditLayerContextMenuCustomization_Layer::CustomizeContextMenu

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_EditLayers.h, строка 61 · prototype

```
void FLandscapeEditLayerContextMenuCustomization_Layer::CustomizeContextMenu(ULandscapeEditLayerBase * InEditLayer,FEditLayerCategoryToEntryMap & OutContextMenuEntryMap)
```

[Разбор связанной реализации](symbols-1050.md#sym-1049978)

Комментарий исходника

```
IEditLayerCustomization interface
```

<a id="sym-1050014"></a>

## FLandscapeEditLayerContextMenuCustomization_Layer::FillUnassignedBrushMenu

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_EditLayers.h, строка 65 · prototype

```
void FLandscapeEditLayerContextMenuCustomization_Layer::FillUnassignedBrushMenu(FMenuBuilder & MenuBuilder,TArray<ALandscapeBlueprintBrushBase * > Brushes,int32 InLayerIndex)
```

[Разбор связанной реализации](symbols-1050.md#sym-1049982)

Комментарий исходника

```
Add Existing BP Brush (Brushes with no landscape actor assigned)
```

<a id="sym-1050015"></a>

## FLandscapeEditLayerContextMenuCustomization_Layer::AssignBrushToEditLayer

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_EditLayers.h, строка 66 · prototype

```
void FLandscapeEditLayerContextMenuCustomization_Layer::AssignBrushToEditLayer(ALandscapeBlueprintBrushBase * Brush,int32 InLayerIndex)
```

[Разбор связанной реализации](symbols-1050.md#sym-1049983)

<a id="sym-1050016"></a>

## FLandscapeEditLayerContextMenuCustomization_Persistent::MakeInstance

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_EditLayers.h, строка 73 · prototype

```
TSharedRef<IEditLayerCustomization> FLandscapeEditLayerContextMenuCustomization_Persistent::MakeInstance()
```

[Разбор связанной реализации](symbols-1050.md#sym-1049984)

<a id="sym-1050017"></a>

## FLandscapeEditLayerContextMenuCustomization_Persistent::CustomizeContextMenu

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_EditLayers.h, строка 76 · prototype

```
void FLandscapeEditLayerContextMenuCustomization_Persistent::CustomizeContextMenu(ULandscapeEditLayerBase * InEditLayer,FEditLayerCategoryToEntryMap & OutContextMenuEntryMap)
```

[Разбор связанной реализации](symbols-1050.md#sym-1049985)

Комментарий исходника

```
IEditLayerCustomization interface
```

<a id="sym-1050018"></a>

## FLandscapeEditLayerContextMenuCustomization_Persistent::ClearEditLayerData

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_EditLayers.h, строка 80 · prototype

```
void FLandscapeEditLayerContextMenuCustomization_Persistent::ClearEditLayerData(int32 InEditLayerIndex,ELandscapeToolTargetType InClearMode)
```

[Разбор связанной реализации](symbols-1050.md#sym-1049988)

Комментарий исходника

```
Weightmap/Heightmap related functions
```

<a id="sym-1050019"></a>

## FLandscapeEditLayerContextMenuCustomization_Persistent::CanClearEditLayerData

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_EditLayers.h, строка 81 · prototype

```
bool FLandscapeEditLayerContextMenuCustomization_Persistent::CanClearEditLayerData(int32 InEditLayerIndex,ELandscapeToolTargetType InClearMode,FText & OutToolTip) const
```

[Разбор связанной реализации](symbols-1050.md#sym-1049989)

<a id="sym-1050020"></a>

## FLandscapeEditLayerContextMenuCustomization_Splines::MakeInstance

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_EditLayers.h, строка 88 · prototype

```
TSharedRef<IEditLayerCustomization> FLandscapeEditLayerContextMenuCustomization_Splines::MakeInstance()
```

[Разбор связанной реализации](symbols-1050.md#sym-1049990)

<a id="sym-1050021"></a>

## FLandscapeEditLayerContextMenuCustomization_Splines::CustomizeContextMenu

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_EditLayers.h, строка 91 · prototype

```
void FLandscapeEditLayerContextMenuCustomization_Splines::CustomizeContextMenu(ULandscapeEditLayerBase * InEditLayer,FEditLayerCategoryToEntryMap & OutContextMenuEntryMap)
```

[Разбор связанной реализации](symbols-1050.md#sym-1049991)

Комментарий исходника

```
IEditLayerCustomization interface
```

<a id="sym-1050022"></a>

## FLandscapeEditorDetailCustomization_EditLayersStack::MakeInstance

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_EditLayersStack.cpp, строка 60 · function

```
TSharedRef<IDetailCustomization> FLandscapeEditorDetailCustomization_EditLayersStack::MakeInstance()
```

Возвращает результат MakeShareable с аргументами new FLandscapeEditorDetailCustomization_EditLayersStack. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 60–63

```
62 Возвращает MakeShareable(new FLandscapeEditorDetailCustomization_EditLayersStack)
```

<a id="sym-1050023"></a>

## FLandscapeEditorDetailCustomization_EditLayersStack::CustomizeDetails

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_EditLayersStack.cpp, строка 66 · function

```
BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION void FLandscapeEditorDetailCustomization_EditLayersStack::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 66–89

```
68 Объявляет — IDetailCategoryBuilder& LayerCategory = DetailBuilder.EditCategory("Edit Layers");
70 Объявляет — FEdModeLandscape* LandscapeEdMode = GetEditorMode();
71 Если (LandscapeEdMode && LandscapeEdMode->GetLandscape() && (LandscapeEdMode->CurrentToolMode != nullptr) && (FName(LandscapeEdMode->CurrentTool->GetToolName()) != TEXT("Mask")))
76   Вызывает LayerCategory.AddCustomBuilder(MakeShareable(new FLandscapeEditorCustomNodeBuilder_Layers()))
78   Операция — LayerCategory.AddCustomRow(FText()) .Visibility(TAttribute<EVisibility>::Create(TAttribute<EVisibility>::FGetter::CreateLambda([]() { return ShouldShowLayersErrorMessageTip() ? EVisibility::Visible : EVisibility::Collapsed; }))) [ SNew(SMultiLineEditableTextBox) .IsReadOnly(true) .Font(DetailBuilder.GetDetailFontBold()) .BackgroundColor(TAttribute<FSlateColor>::Create(TAttribute<FSlateColor>::FGetter::CreateLambda([]() { return FAppStyle::GetColor("ErrorReporting.WarningBackgroundColor"); }))) .Text(TAttribute<FText>::Create(TAttribute<FText>::FGetter::CreateStatic(&FLandscapeEditorDetailCustomization_EditLayersStack::GetLayersErrorMessageText))) .AutoWrapText(true) ]
```

<a id="sym-1050024"></a>

## FLandscapeEditorDetailCustomization_EditLayersStack::CustomizeDetails::__anonaacb53c00102

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_EditLayersStack.cpp, строка 79 · function

```
FLandscapeEditorDetailCustomization_EditLayersStack::CustomizeDetails::__anonaacb53c00102()
```

Лямбда AST · строки 79–79

```
79 Захват лямбды — []
79 Возвращает ShouldShowLayersErrorMessageTip() ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-1050025"></a>

## FLandscapeEditorDetailCustomization_EditLayersStack::CustomizeDetails::__anonaacb53c00202

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_EditLayersStack.cpp, строка 84 · function

```
FLandscapeEditorDetailCustomization_EditLayersStack::CustomizeDetails::__anonaacb53c00202()
```

Лямбда AST · строки 84–84

```
84 Захват лямбды — []
84 Возвращает FAppStyle::GetColor("ErrorReporting.WarningBackgroundColor")
```

<a id="sym-1050026"></a>

## FLandscapeEditorDetailCustomization_EditLayersStack::ShouldShowLayersErrorMessageTip

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_EditLayersStack.cpp, строка 92 · function

```
END_SLATE_FUNCTION_BUILD_OPTIMIZATION bool FLandscapeEditorDetailCustomization_EditLayersStack::ShouldShowLayersErrorMessageTip()
```

AST · строки 92–100

```
94 Объявляет — FEdModeLandscape* LandscapeEdMode = GetEditorMode();
95 Если (LandscapeEdMode && LandscapeEdMode->DoesCurrentToolAffectEditLayers())
97   Возвращает !LandscapeEdMode->CanEditLayer()
99 Возвращает false
```

<a id="sym-1050027"></a>

## FLandscapeEditorDetailCustomization_EditLayersStack::GetLayersErrorMessageText

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_EditLayersStack.cpp, строка 102 · function

```
FText FLandscapeEditorDetailCustomization_EditLayersStack::GetLayersErrorMessageText()
```

AST · строки 102–111

```
104 Объявляет — FEdModeLandscape* LandscapeEdMode = GetEditorMode();
105 Объявляет — FText Reason;
106 Если (LandscapeEdMode && !LandscapeEdMode->CanEditLayer(&Reason))
108   Возвращает Reason
110 Возвращает FText::GetEmpty()
```

<a id="sym-1050028"></a>

## FLandscapeEditorCustomNodeBuilder_Layers::GetEditorMode

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_EditLayersStack.cpp, строка 115 · function

```
FEdModeLandscape * FLandscapeEditorCustomNodeBuilder_Layers::GetEditorMode()
```

AST · строки 115–118

```
117 Возвращает (FEdModeLandscape*)GLevelEditorModeTools().GetActiveMode(FBuiltinEditorModes::EM_Landscape)
```

<a id="sym-1050029"></a>

## FLandscapeEditorCustomNodeBuilder_Layers::FLandscapeEditorCustomNodeBuilder_Layers

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_EditLayersStack.cpp, строка 120 · function

```
FLandscapeEditorCustomNodeBuilder_Layers::FLandscapeEditorCustomNodeBuilder_Layers()
```

AST · строки 120–123

```
121 Инициализирует — : CurrentSlider(INDEX_NONE)
122 Пустое тело функции.
```

<a id="sym-1050030"></a>

## FLandscapeEditorCustomNodeBuilder_Layers::~FLandscapeEditorCustomNodeBuilder_Layers

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_EditLayersStack.cpp, строка 125 · function

```
FLandscapeEditorCustomNodeBuilder_Layers::~FLandscapeEditorCustomNodeBuilder_Layers()
```

AST · строки 125–127

```
126 Пустое тело функции.
```

<a id="sym-1050031"></a>

## FLandscapeEditorCustomNodeBuilder_Layers::SetOnRebuildChildren

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_EditLayersStack.cpp, строка 129 · function

```
void FLandscapeEditorCustomNodeBuilder_Layers::SetOnRebuildChildren(FSimpleDelegate InOnRegenerateChildren)
```

AST · строки 129–131

```
130 Пустое тело функции.
```

<a id="sym-1050032"></a>

## FLandscapeEditorCustomNodeBuilder_Layers::GenerateHeaderRowContent

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_EditLayersStack.cpp, строка 133 · function

```
void FLandscapeEditorCustomNodeBuilder_Layers::GenerateHeaderRowContent(FDetailWidgetRow & NodeRow)
```

AST · строки 133–168

```
135 Операция — NodeRow.NameWidget [ SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFont()) .Text(LOCTEXT("LayersLabel", "Layers")) ]
143 Объявляет — TSharedRef<SWidget> AddButton = PropertyCustomizationHelpers::MakeAddButton( FSimpleDelegate::CreateSP(this, &FLandscapeEditorCustomNodeBuilder_Layers::CreateLayer), MakeAttributeSPLambda(this, [this] { FText Reason; CanCreateLayer(Reason); return Reason; }), MakeAttributeSPLambda(this, [this] { FText Reason; return CanCreateLayer(Reason); }));
148 Операция — NodeRow.ValueWidget [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .FillWidth(1) // Fill the entire width if possible .VAlign(VAlign_Center) [ SNew(STextBlock) .MinDesiredWidth(125.0f) .Text(this, &FLandscapeEditorCustomNodeBuilder_Layers::GetNumLayersText) ] + SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Center) .VAlign(VAlign_Center) .Padding(4.0f, 1.0f, 0.0f, 1.0f) [ AddButton ] ]
```

<a id="sym-1050033"></a>

## FLandscapeEditorCustomNodeBuilder_Layers::GenerateHeaderRowContent::__anonaacb53c00302

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_EditLayersStack.cpp, строка 145 · function

```
FLandscapeEditorCustomNodeBuilder_Layers::GenerateHeaderRowContent::__anonaacb53c00302
```

Лямбда AST · строки 145–145

```
145 Захват лямбды — [this]
145 Объявляет — FText Reason;
145 Вызывает CanCreateLayer(Reason)
145 Возвращает Reason
```

<a id="sym-1050034"></a>

## FLandscapeEditorCustomNodeBuilder_Layers::GenerateHeaderRowContent::__anonaacb53c00402

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_EditLayersStack.cpp, строка 146 · function

```
FLandscapeEditorCustomNodeBuilder_Layers::GenerateHeaderRowContent::__anonaacb53c00402
```

Лямбда AST · строки 146–146

```
146 Захват лямбды — [this]
146 Объявляет — FText Reason;
146 Возвращает CanCreateLayer(Reason)
```

<a id="sym-1050035"></a>

## FLandscapeEditorCustomNodeBuilder_Layers::GenerateChildContent

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_EditLayersStack.cpp, строка 171 · function

```
BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION void FLandscapeEditorCustomNodeBuilder_Layers::GenerateChildContent(IDetailChildrenBuilder & ChildrenBuilder)
```

AST · строки 171–207

```
173 Если (const FEdModeLandscape* LandscapeEdMode = GetEditorMode())
175   Объявляет — TSharedPtr<SDragAndDropVerticalBox> LayerList = SNew(SDragAndDropVerticalBox) .OnCanAcceptDropAdvanced(this, &FLandscapeEditorCustomNodeBuilder_Layers::HandleCanAcceptDrop) .OnAcceptDrop(this, &FLandscapeEditorCustomNodeBuilder_Layers::HandleAcceptDrop) .OnDragDetected(this, &FLandscapeEditorCustomNodeBuilder_Layers::HandleDragDetected);
180   Вызывает LayerList->SetDropIndicator_Above(*FAppStyle::GetBrush("LandscapeEditor.TargetList.DropZone.Above"))
181   Вызывает LayerList->SetDropIndicator_Below(*FAppStyle::GetBrush("LandscapeEditor.TargetList.DropZone.Below"))
183   Операция — ChildrenBuilder.AddCustomRow(FText::FromString(FString(TEXT("Edit Layers")))) .Visibility(EVisibility::Visible) [ LayerList.ToSharedRef() ]
189   Вызывает InlineTextBlocks.Empty()
190   Объявляет — const int32 NumLayers = LandscapeEdMode->GetLayerCount();
191   Вызывает InlineTextBlocks.AddDefaulted(NumLayers)
193   Цикл — for (int32 i = NumLayers - 1; i >= 0 ; --i)
195     Объявляет — TSharedPtr<SWidget> GeneratedRowWidget = GenerateRow(i);
197     Если (GeneratedRowWidget.IsValid())
199       Операция — LayerList->AddSlot() .AutoHeight() [ GeneratedRowWidget.ToSharedRef() ]
```

<a id="sym-1050036"></a>

## FLandscapeEditorCustomNodeBuilder_Layers::GenerateRow

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_EditLayersStack.cpp, строка 211 · function

```
END_SLATE_FUNCTION_BUILD_OPTIMIZATION BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION TSharedPtr<SWidget> FLandscapeEditorCustomNodeBuilder_Layers::GenerateRow(int32 InLayerIndex)
```

AST · строки 211–397

```
213 Объявляет — TSharedRef<SWidget> DeleteButton = PropertyCustomizationHelpers::MakeDeleteButton( FSimpleDelegate::CreateSP(this, &FLandscapeEditorCustomNodeBuilder_Layers::DeleteLayer, InLayerIndex), MakeAttributeSPLambda(this, [this, InLayerIndex] { FText Reason; CanDeleteLayer(InLayerIndex, Reason); return Reason; }), MakeAttributeSPLambda(this, [this, InLayerIndex] { FText Reason; return CanDeleteLayer(InLayerIndex, Reason); }));
218 Объявляет — TSharedRef<SWidget> InspectObjectButton = PropertyCustomizationHelpers::MakeCustomButton( FAppStyle::GetBrush(TEXT("LandscapeEditor.InspectedObjects.ShowDetails")), FSimpleDelegate::CreateSP(this, &FLandscapeEditorCustomNodeBuilder_Layers::OnSetInspectedDetailsToEditLayer, InLayerIndex), LOCTEXT("LandscapeEditLayerInspect", "Inspect the edit layer in the Landscape Details panel"));
223 Объявляет — FEdModeLandscape* LandscapeEdMode = GetEditorMode();
224 Объявляет — TSharedPtr<SWidget> RowWidget = SNew(SLandscapeEditorSelectableBorder) .Padding(0.f) .VAlign(VAlign_Center) .OnContextMenuOpening(this, &FLandscapeEditorCustomNodeBuilder_Layers::OnLayerContextMenuOpening, InLayerIndex) .OnSelected(this, &FLandscapeEditorCustomNodeBuilder_Layers::OnLayerSelectionChanged, InLayerIndex) .IsSelected(TAttribute<bool>::Create(TAttribute<bool>::FGetter::CreateSP(this, &FLandscapeEditorCustomNodeBuilder_Layers::IsLayerSelected, InLayerIndex))) .OnDoubleClick(this, &FLandscapeEditorCustomNodeBuilder_Layers::OnLayerDoubleClick, InLayerIndex) .Visibility(EVisibility::Visible) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(SBox) .Padding(FMargin(2.0f, 0.0f, 2.0f, 0.0f)) [ SNew(SImage) .Image(FCoreStyle::Get().GetBrush("VerticalBoxDragIndicatorShort")) ] ] + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(SBox) .Padding(FMargin(2.0f, 0.0f, 2.0f, 0.0f)) [ SNew(SImage) .Image(this, &FLandscapeEditorCustomNodeBuilder_Layers::GetEditLayerIconBrush, InLayerIndex) .ToolTipText(this, &FLandscapeEditorCustomNodeBuilder_Layers::GetEditLayerShortTooltipText, InLayerIndex) ] ] + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(SButton) .ButtonStyle(FAppStyle::Get(), "NoBorder") .OnClicked(this, &FLandscapeEditorCustomNodeBuilder_Layers::OnToggleLock, InLayerIndex) .ToolTipText(LOCTEXT("LandscapeLayerLock", "Locks the current layer")) [ SNew(SImage) .Image(this, &FLandscapeEditorCustomNodeBuilder_Layers::GetLockBrushForLayer, InLayerIndex) ] ] + SHorizontalBox::Slot() .AutoWidth() .Padding(4, 0) .VAlign(VAlign_Center) [ SNew(SButton) .ContentPadding(0.0f) .ButtonStyle(FAppStyle::Get(), "NoBorder") .IsEnabled(MakeAttributeSPLambda(this, [this, InLayerIndex] { FText Reason; return CanToggleVisibility(InLayerIndex, Reason); })) .OnClicked(this, &FLandscapeEditorCustomNodeBuilder_Layers::OnToggleVisibility, InLayerIndex) .ToolTipText(MakeAttributeSPLambda(this, [this, InLayerIndex] { FText Reason; CanToggleVisibility(InLayerIndex, Reason); return Reason; })) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .Content() [ SNew(SImage) .Image(this, &FLandscapeEditorCustomNodeBuilder_Layers::GetVisibilityBrushForLayer, InLayerIndex) ] ] + SHorizontalBox::Slot() .FillWidth(1.0) .VAlign(VAlign_Center) .Padding(4, 0) [ SNew(SHorizontalBox) .Clipping(EWidgetClipping::OnDemand) + SHorizontalBox::Slot() .Padding(0) .FillWidth(1.0f) .VAlign(VAlign_Center) .HAlign(HAlign_Left) [ SAssignNew(InlineTextBlocks[InLayerIndex], SInlineEditableTextBlock) .IsEnabled(MakeAttributeSPLambda(this, [this, InLayerIndex] { FText Reason; return CanRenameLayer(InLayerIndex, Reason); })) .Text(this, &FLandscapeEditorCustomNodeBuilder_Layers::GetLayerDisplayName, InLayerIndex) .ColorAndOpacity(TAttribute<FSlateColor>::Create(TAttribute<FSlateColor>::FGetter::CreateSP(this, &FLandscapeEditorCustomNodeBuilder_Layers::GetLayerTextColor, InLayerIndex))) .ToolTipText(MakeAttributeSPLambda(this, [this, InLayerIndex] { FText Reason; CanRenameLayer(InLayerIndex, Reason); return Reason; })) .OnVerifyTextChanged(FOnVerifyTextChanged::CreateSP(this, &FLandscapeEditorCustomNodeBuilder_Layers::CanRenameLayerTo, InLayerIndex)) .OnTextCommitted(FOnTextCommitted::CreateSP(this, &FLandscapeEditorCustomNodeBuilder_Layers::SetLayerName, InLayerIndex)) ] ] + SHorizontalBox::Slot() .FillWidth(1.0f) .VAlign(VAlign_Center) .Padding(0, 2) .HAlign(HAlign_Right) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .Padding(0) .FillWidth(1.0f) .VAlign(VAlign_Center) .HAlign(HAlign_Left) [ SNew(STextBlock) .IsEnabled(MakeAttributeSPLambda(this, [this, InLayerIndex] { FText Reason; return CanSetLayerAlpha(InLayerIndex, Reason); })) .Visibility(this, &FLandscapeEditorCustomNodeBuilder_Layers::GetLayerAlphaVisibility, InLayerIndex) .Text(LOCTEXT("LandscapeLayerAlpha", "Alpha")) .ToolTipText(MakeAttributeSPLambda(this, [this, InLayerIndex] { FText Reason; CanSetLayerAlpha(InLayerIndex, Reason); return Reason; })) .ColorAndOpacity(TAttribute<FSlateColor>::Create(TAttribute<FSlateColor>::FGetter::CreateSP(this, &FLandscapeEditorCustomNodeBuilder_Layers::GetLayerTextColor, InLayerIndex))) ] + SHorizontalBox::Slot() .VAlign(VAlign_Center) .Padding(0, 2) .HAlign(HAlign_Left) .FillWidth(1.0f) [ SNew(SNumericEntryBox<float>) .AllowSpin(true) .MinValue_Lambda([this] { return GetLayerAlphaMinValue(); }) .MaxValue(1.0f) .MinSliderValue_Lambda([this] { return GetLayerAlphaMinValue(); }) .MaxSliderValue(1.0f) .Delta(0.01f) .MinDesiredValueWidth(60.0f) .IsEnabled(MakeAttributeSPLambda(this, [this, InLayerIndex] { FText Reason; return CanSetLayerAlpha(InLayerIndex, Reason); })) .Visibility(this, &FLandscapeEditorCustomNodeBuilder_Layers::GetLayerAlphaVisibility, InLayerIndex) .ToolTipText(MakeAttributeSPLambda(this, [this, InLayerIndex] { FText Reason; CanSetLayerAlpha(InLayerIndex, Reason); return Reason; })) .Value(this, &FLandscapeEditorCustomNodeBuilder_Layers::GetLayerAlpha, InLayerIndex) .OnValueChanged_Lambda([this, InLayerIndex](float InValue) { SetLayerAlpha(InValue, InLayerIndex, false, CurrentSlider); }) .OnValueCommitted_Lambda([this, InLayerIndex](float InValue, ETextCommit::Type InCommitType) { SetLayerAlpha(InValue, InLayerIndex, true, CurrentSlider); }) .OnBeginSliderMovement_Lambda([this, InLayerIndex]() { CurrentSlider = InLayerIndex; GEditor->BeginTransaction(LOCTEXT("Landscape_Layers_SetAlpha", "Set Layer Alpha")); }) .OnEndSliderMovement_Lambda([this](double) { GEditor->EndTransaction(); CurrentSlider = INDEX_NONE; }) ] ] + SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Center) .VAlign(VAlign_Center) .Padding(2.0f, 0.0f) [ InspectObjectButton ] + SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Center) .VAlign(VAlign_Center) .Padding(2.0f, 0.0f) [ DeleteButton ] ];
396 Возвращает RowWidget
```

<a id="sym-1050037"></a>

## FLandscapeEditorCustomNodeBuilder_Layers::GenerateRow::__anonaacb53c00502

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_EditLayersStack.cpp, строка 215 · function

```
FLandscapeEditorCustomNodeBuilder_Layers::GenerateRow::__anonaacb53c00502
```

Лямбда AST · строки 215–215

```
215 Захват лямбды — [this, InLayerIndex]
215 Объявляет — FText Reason;
215 Вызывает CanDeleteLayer(InLayerIndex, Reason)
215 Возвращает Reason
```

<a id="sym-1050038"></a>

## FLandscapeEditorCustomNodeBuilder_Layers::GenerateRow::__anonaacb53c00602

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_EditLayersStack.cpp, строка 216 · function

```
FLandscapeEditorCustomNodeBuilder_Layers::GenerateRow::__anonaacb53c00602
```

Лямбда AST · строки 216–216

```
216 Захват лямбды — [this, InLayerIndex]
216 Объявляет — FText Reason;
216 Возвращает CanDeleteLayer(InLayerIndex, Reason)
```

<a id="sym-1050039"></a>

## FLandscapeEditorCustomNodeBuilder_Layers::GenerateRow::__anonaacb53c00702

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_EditLayersStack.cpp, строка 282 · function

```
FLandscapeEditorCustomNodeBuilder_Layers::GenerateRow::__anonaacb53c00702
```

Лямбда AST · строки 282–282

```
282 Захват лямбды — [this, InLayerIndex]
282 Объявляет — FText Reason;
282 Возвращает CanToggleVisibility(InLayerIndex, Reason)
```

<a id="sym-1050040"></a>

## FLandscapeEditorCustomNodeBuilder_Layers::GenerateRow::__anonaacb53c00802

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_EditLayersStack.cpp, строка 284 · function

```
FLandscapeEditorCustomNodeBuilder_Layers::GenerateRow::__anonaacb53c00802
```

Лямбда AST · строки 284–284

```
284 Захват лямбды — [this, InLayerIndex]
284 Объявляет — FText Reason;
284 Вызывает CanToggleVisibility(InLayerIndex, Reason)
284 Возвращает Reason
```

<a id="sym-1050041"></a>

## FLandscapeEditorCustomNodeBuilder_Layers::GenerateRow::__anonaacb53c00902

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_EditLayersStack.cpp, строка 309 · function

```
FLandscapeEditorCustomNodeBuilder_Layers::GenerateRow::__anonaacb53c00902
```

Лямбда AST · строки 309–309

```
309 Захват лямбды — [this, InLayerIndex]
309 Объявляет — FText Reason;
309 Возвращает CanRenameLayer(InLayerIndex, Reason)
```

<a id="sym-1050042"></a>

## FLandscapeEditorCustomNodeBuilder_Layers::GenerateRow::__anonaacb53c00a02

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_EditLayersStack.cpp, строка 312 · function

```
FLandscapeEditorCustomNodeBuilder_Layers::GenerateRow::__anonaacb53c00a02
```

Лямбда AST · строки 312–312

```
312 Захват лямбды — [this, InLayerIndex]
312 Объявляет — FText Reason;
312 Вызывает CanRenameLayer(InLayerIndex, Reason)
312 Возвращает Reason
```

<a id="sym-1050043"></a>

## FLandscapeEditorCustomNodeBuilder_Layers::GenerateRow::__anonaacb53c00b02

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_EditLayersStack.cpp, строка 332 · function

```
FLandscapeEditorCustomNodeBuilder_Layers::GenerateRow::__anonaacb53c00b02
```

Лямбда AST · строки 332–332

```
332 Захват лямбды — [this, InLayerIndex]
332 Объявляет — FText Reason;
332 Возвращает CanSetLayerAlpha(InLayerIndex, Reason)
```

<a id="sym-1050044"></a>

## FLandscapeEditorCustomNodeBuilder_Layers::GenerateRow::__anonaacb53c00c02

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_EditLayersStack.cpp, строка 335 · function

```
FLandscapeEditorCustomNodeBuilder_Layers::GenerateRow::__anonaacb53c00c02
```

Лямбда AST · строки 335–335

```
335 Захват лямбды — [this, InLayerIndex]
335 Объявляет — FText Reason;
335 Вызывает CanSetLayerAlpha(InLayerIndex, Reason)
335 Возвращает Reason
```

<a id="sym-1050045"></a>

## FLandscapeEditorCustomNodeBuilder_Layers::GenerateRow::__anonaacb53c00d02

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_EditLayersStack.cpp, строка 347 · function

```
FLandscapeEditorCustomNodeBuilder_Layers::GenerateRow::__anonaacb53c00d02
```

Лямбда AST · строки 347–349

```
346 Захват лямбды — [this]
348 Возвращает GetLayerAlphaMinValue()
```

<a id="sym-1050046"></a>

## FLandscapeEditorCustomNodeBuilder_Layers::GenerateRow::__anonaacb53c00e02

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_EditLayersStack.cpp, строка 352 · function

```
FLandscapeEditorCustomNodeBuilder_Layers::GenerateRow::__anonaacb53c00e02
```

Лямбда AST · строки 352–354

```
351 Захват лямбды — [this]
353 Возвращает GetLayerAlphaMinValue()
```

<a id="sym-1050047"></a>

## FLandscapeEditorCustomNodeBuilder_Layers::GenerateRow::__anonaacb53c00f02

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_EditLayersStack.cpp, строка 358 · function

```
FLandscapeEditorCustomNodeBuilder_Layers::GenerateRow::__anonaacb53c00f02
```

Лямбда AST · строки 358–358

```
358 Захват лямбды — [this, InLayerIndex]
358 Объявляет — FText Reason;
358 Возвращает CanSetLayerAlpha(InLayerIndex, Reason)
```

<a id="sym-1050048"></a>

## FLandscapeEditorCustomNodeBuilder_Layers::GenerateRow::__anonaacb53c01002

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_EditLayersStack.cpp, строка 360 · function

```
FLandscapeEditorCustomNodeBuilder_Layers::GenerateRow::__anonaacb53c01002
```

Лямбда AST · строки 360–360

```
360 Захват лямбды — [this, InLayerIndex]
360 Объявляет — FText Reason;
360 Вызывает CanSetLayerAlpha(InLayerIndex, Reason)
360 Возвращает Reason
```

<a id="sym-1050049"></a>

## FLandscapeEditorCustomNodeBuilder_Layers::GenerateRow::__anonaacb53c01102

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_EditLayersStack.cpp, строка 362 · function

```
FLandscapeEditorCustomNodeBuilder_Layers::GenerateRow::__anonaacb53c01102(float InValue)
```

Лямбда AST · строки 362–362

```
362 Захват лямбды — [this, InLayerIndex]
362 Вызывает SetLayerAlpha(InValue, InLayerIndex, false, CurrentSlider)
```

<a id="sym-1050050"></a>

## FLandscapeEditorCustomNodeBuilder_Layers::GenerateRow::__anonaacb53c01202

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_EditLayersStack.cpp, строка 363 · function

```
FLandscapeEditorCustomNodeBuilder_Layers::GenerateRow::__anonaacb53c01202(float InValue, ETextCommit::Type InCommitType)
```

Лямбда AST · строки 363–363

```
363 Захват лямбды — [this, InLayerIndex]
363 Вызывает SetLayerAlpha(InValue, InLayerIndex, true, CurrentSlider)
```

<a id="sym-1050051"></a>

## FLandscapeEditorCustomNodeBuilder_Layers::GenerateRow::__anonaacb53c01302

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_EditLayersStack.cpp, строка 365 · function

```
FLandscapeEditorCustomNodeBuilder_Layers::GenerateRow::__anonaacb53c01302()
```

Лямбда AST · строки 365–368

```
364 Захват лямбды — [this, InLayerIndex]
366 Записывает в CurrentSlider значение InLayerIndex
367 Вызывает GEditor->BeginTransaction(LOCTEXT("Landscape_Layers_SetAlpha", "Set Layer Alpha"))
```

<a id="sym-1050052"></a>

## FLandscapeEditorCustomNodeBuilder_Layers::GenerateRow::__anonaacb53c01402

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_EditLayersStack.cpp, строка 370 · function

```
FLandscapeEditorCustomNodeBuilder_Layers::GenerateRow::__anonaacb53c01402(double)
```

Лямбда AST · строки 370–373

```
369 Захват лямбды — [this]
371 Вызывает GEditor->EndTransaction()
372 Записывает в CurrentSlider значение INDEX_NONE
```

<a id="sym-1050053"></a>

## FLandscapeEditorCustomNodeBuilder_Layers::GetLayerDisplayName

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_EditLayersStack.cpp, строка 400 · function

```
END_SLATE_FUNCTION_BUILD_OPTIMIZATION FText FLandscapeEditorCustomNodeBuilder_Layers::GetLayerDisplayName(int32 InLayerIndex) const
```

AST · строки 400–413

```
402 Объявляет — FEdModeLandscape* LandscapeEdMode = GetEditorMode();
403 Объявляет — ALandscape* Landscape = LandscapeEdMode ? LandscapeEdMode->GetLandscape() : nullptr;
404 Если (LandscapeEdMode && Landscape)
406   Если (const ULandscapeEditLayerBase* EditLayer = LandscapeEdMode->GetEditLayerConst(InLayerIndex))
408     Возвращает FText::FromName(EditLayer->GetName())
412 Возвращает FText::FromString(TEXT("None"))
```

<a id="sym-1050054"></a>

## FLandscapeEditorCustomNodeBuilder_Layers::IsLayerSelected

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_EditLayersStack.cpp, строка 415 · function

```
bool FLandscapeEditorCustomNodeBuilder_Layers::IsLayerSelected(int32 InLayerIndex) const
```

AST · строки 415–424

```
417 Объявляет — FEdModeLandscape* LandscapeEdMode = GetEditorMode();
418 Если (LandscapeEdMode)
420   Возвращает LandscapeEdMode->GetSelectedEditLayerIndex() == InLayerIndex
423 Возвращает false
```

<a id="sym-1050055"></a>

## FLandscapeEditorCustomNodeBuilder_Layers::CanRenameLayerTo

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_EditLayersStack.cpp, строка 426 · function

```
bool FLandscapeEditorCustomNodeBuilder_Layers::CanRenameLayerTo(const FText & InNewText,FText & OutErrorMessage,int32 InLayerIndex)
```

AST · строки 426–437

```
428 Если (const FEdModeLandscape* LandscapeEdMode = GetEditorMode())
430   Если (!LandscapeEdMode->CanRenameLayerTo(InLayerIndex, *InNewText.ToString()))
432     Записывает в OutErrorMessage значение LOCTEXT("Landscape_Layers_RenameFailed_AlreadyExists", "This edit layer name already exists")
433     Возвращает false
436 Возвращает true
```

<a id="sym-1050056"></a>

## FLandscapeEditorCustomNodeBuilder_Layers::SetLayerName

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_EditLayersStack.cpp, строка 439 · function

```
void FLandscapeEditorCustomNodeBuilder_Layers::SetLayerName(const FText & InText,ETextCommit::Type InCommitType,int32 InLayerIndex)
```

AST · строки 439–452

```
441 Если (const FEdModeLandscape* LandscapeEdMode = GetEditorMode())
443   Если (ULandscapeEditLayerBase* EditLayer = LandscapeEdMode->GetEditLayer(InLayerIndex))
445     Объявляет — const FScopedTransaction Transaction(LOCTEXT("Landscape_Layers_Rename", "Rename Edit Layer"));
447     Вызывает EditLayer->SetName(*InText.ToString(), /*bInModify =*/ true)
449     Вызывает OnLayerSelectionChanged(InLayerIndex)
```

<a id="sym-1050057"></a>

## FLandscapeEditorCustomNodeBuilder_Layers::GetLayerTextColor

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_EditLayersStack.cpp, строка 454 · function

```
FSlateColor FLandscapeEditorCustomNodeBuilder_Layers::GetLayerTextColor(int32 InLayerIndex) const
```

AST · строки 454–457

```
456 Возвращает IsLayerSelected(InLayerIndex) ? FStyleColors::ForegroundHover : FSlateColor::UseForeground()
```

<a id="sym-1050058"></a>

## FLandscapeEditorCustomNodeBuilder_Layers::OnLayerContextMenuOpening

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_EditLayersStack.cpp, строка 459 · function

```
TSharedPtr<SWidget> FLandscapeEditorCustomNodeBuilder_Layers::OnLayerContextMenuOpening(int32 InLayerIndex)
```

AST · строки 459–494

```
461 Объявляет — FMenuBuilder MenuBuilder(true, nullptr);
463 Если (const FEdModeLandscape* LandscapeEdMode = GetEditorMode())
465   Если (ULandscapeEditLayerBase* EditLayer = LandscapeEdMode->GetEditLayer(InLayerIndex))
469     Объявляет — FEditLayerCategoryToEntryMap ContextMenuEntries;
473     Объявляет — FName EditLayerCategory = FName("Edit Layers");
476     Объявляет — FMenuEntryParams RenameLayerEntry;
477     Записывает в RenameLayerEntry.DirectActions значение FUIAction( FExecuteAction::CreateSP(this, &FLandscapeEditorCustomNodeBuilder_Layers::RenameLayer, InLayerIndex), FCanExecuteAction::CreateSPLambda(this, [this, InLayerIndex] { FText Reason; return CanRenameLayer(InLayerIndex, Reason); }))
480     Записывает в RenameLayerEntry.ToolTipOverride значение MakeAttributeSPLambda(this, [this, InLayerIndex] { FText Reason; CanRenameLayer(InLayerIndex, Reason); return Reason; })
481     Записывает в RenameLayerEntry.LabelOverride значение LOCTEXT("RenameLayer", "Rename")
483     Вызывает ContextMenuEntries.FindOrAdd(EditLayerCategory).Entries.Add(RenameLayerEntry)
487     Объявляет — ILandscapeEditorModule& LandscapeEditorModule = FModuleManager::GetModuleChecked<ILandscapeEditorModule>("LandscapeEditor");
488     Записывает в EditLayerCustomizationClassInstances значение LandscapeEditorModule.QueryCustomEditLayerLayoutRecursive(EditLayer->GetClass())
489     Вызывает LandscapeEditorModule.ApplyEditLayerContextMenuCustomizations(EditLayer, EditLayerCustomizationClassInstances, ContextMenuEntries)
490     Вызывает LandscapeEditorUtils::BuildContextMenuFromCategoryEntryMap(ContextMenuEntries, MenuBuilder)
493 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-1050059"></a>

## FLandscapeEditorCustomNodeBuilder_Layers::OnLayerContextMenuOpening::__anonaacb53c01502

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_EditLayersStack.cpp, строка 479 · function

```
FLandscapeEditorCustomNodeBuilder_Layers::OnLayerContextMenuOpening::__anonaacb53c01502
```

Лямбда AST · строки 479–479

```
479 Захват лямбды — [this, InLayerIndex]
479 Объявляет — FText Reason;
479 Возвращает CanRenameLayer(InLayerIndex, Reason)
```

<a id="sym-1050060"></a>

## FLandscapeEditorCustomNodeBuilder_Layers::OnLayerContextMenuOpening::__anonaacb53c01602

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_EditLayersStack.cpp, строка 480 · function

```
FLandscapeEditorCustomNodeBuilder_Layers::OnLayerContextMenuOpening::__anonaacb53c01602
```

Лямбда AST · строки 480–480

```
480 Захват лямбды — [this, InLayerIndex]
480 Объявляет — FText Reason;
480 Вызывает CanRenameLayer(InLayerIndex, Reason)
480 Возвращает Reason
```

<a id="sym-1050061"></a>

## FLandscapeEditorCustomNodeBuilder_Layers::CanRenameLayer

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_EditLayersStack.cpp, строка 496 · function

```
bool FLandscapeEditorCustomNodeBuilder_Layers::CanRenameLayer(int32 InLayerIndex,FText & OutReason) const
```

AST · строки 496–519

```
498 Объявляет — FEdModeLandscape* LandscapeEdMode = GetEditorMode();
499 Если (LandscapeEdMode == nullptr)
501   Возвращает false
504 Объявляет — const ULandscapeEditLayerBase* EditLayer = LandscapeEdMode->GetEditLayerConst(InLayerIndex);
506 Если (EditLayer == nullptr)
508   Возвращает false
511 Если (EditLayer->IsLocked())
513   Записывает в OutReason значение LOCTEXT("RenameLayer_CantRenameLocked", "Cannot rename a locked edit layer")
514   Возвращает false
517 Записывает в OutReason значение LOCTEXT("RenameLayer_CanRename", "Rename the edit layer")
518 Возвращает true
```

<a id="sym-1050062"></a>

## FLandscapeEditorCustomNodeBuilder_Layers::RenameLayer

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_EditLayersStack.cpp, строка 521 · function

```
void FLandscapeEditorCustomNodeBuilder_Layers::RenameLayer(int32 InLayerIndex)
```

AST · строки 521–527

```
523 Если (InlineTextBlocks.IsValidIndex(InLayerIndex) && InlineTextBlocks[InLayerIndex].IsValid())
525   Вызывает InlineTextBlocks[InLayerIndex]->EnterEditingMode()
```

<a id="sym-1050063"></a>

## FLandscapeEditorCustomNodeBuilder_Layers::PickEditLayerClass

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_EditLayersStack.cpp, строка 529 · function

```
TSubclassOf<ULandscapeEditLayerBase> FLandscapeEditorCustomNodeBuilder_Layers::PickEditLayerClass() const
```

AST · строки 529–576

```
531 Операция — class FLandscapeEditLayerClassFilter : public IClassViewerFilter { public: FLandscapeEditLayerClassFilter() { AllowedChildrenOfClasses.Add(ULandscapeEditLayerBase::StaticClass()); DisallowedClassFlags = CLASS_Abstract | CLASS_Deprecated | CLASS_NewerVersionExists; }; virtual bool IsClassAllowed(const FClassViewerInitializationOptions& InInitOptions, const UClass* InClass, TSharedRef< class FClassViewerFilterFuncs > InFilterFuncs) override { bool bIsCorrectClass = InFilterFuncs->IfInChildOfClassesSet(AllowedChildrenOfClasses, InClass) != EFilterReturn::Failed; bool bValidClassFlags = !InClass->HasAnyClassFlags(DisallowedClassFlags); return (bIsCorrectClass && bValidClassFlags); }; virtual bool IsUnloadedClassAllowed(const FClassViewerInitializationOptions& InInitOptions, const TSharedRef< const class IUnloadedBlueprintData > InUnloadedClassData, TSharedRef< class FClassViewerFilterFuncs > InFilterFuncs) override { return false; }; private: /** All children of these classes will be included unless filtered out by another setting. */ TSet<const UClass*> AllowedChildrenOfClasses; /** Disallowed class flags. */ EClassFlags DisallowedClassFlags; }
562 Объявляет — FClassViewerModule& ClassViewerModule = FModuleManager::LoadModuleChecked<FClassViewerModule>("ClassViewer");
565 Объявляет — FClassViewerInitializationOptions Options;
566 Записывает в Options.Mode значение EClassViewerMode::ClassPicker
567 Записывает в Options.NameTypeToDisplay значение EClassViewerNameTypeToDisplay::DisplayName
569 Объявляет — TSharedPtr<FLandscapeEditLayerClassFilter> Filter = MakeShareable(new FLandscapeEditLayerClassFilter());
570 Вызывает Options.ClassFilters.Add(Filter.ToSharedRef())
572 Объявляет — const FText TitleText = LOCTEXT("PickEditLayerClass", "Pick Landscape Edit Layer Class");
573 Объявляет — UClass* ChosenClass = nullptr;
574 Вызывает SClassPickerDialog::PickClass(TitleText, Options, ChosenClass, ULandscapeEditLayerBase::StaticClass())
575 Возвращает TSubclassOf<ULandscapeEditLayerBase>(ChosenClass)
```

<a id="sym-1050064"></a>

## FLandscapeEditorCustomNodeBuilder_Layers::PickEditLayerClass::FLandscapeEditLayerClassFilter::FLandscapeEditLayerClassFilter

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_EditLayersStack.cpp, строка 534 · function

```
FLandscapeEditorCustomNodeBuilder_Layers::PickEditLayerClass::FLandscapeEditLayerClassFilter::FLandscapeEditLayerClassFilter()
```

AST · строки 534–538

```
536 Вызывает AllowedChildrenOfClasses.Add(ULandscapeEditLayerBase::StaticClass())
537 Записывает в DisallowedClassFlags значение CLASS_Abstract | CLASS_Deprecated | CLASS_NewerVersionExists
```

<a id="sym-1050065"></a>

## FLandscapeEditorCustomNodeBuilder_Layers::PickEditLayerClass::FLandscapeEditLayerClassFilter::IsClassAllowed

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_EditLayersStack.cpp, строка 540 · function

```
bool FLandscapeEditorCustomNodeBuilder_Layers::PickEditLayerClass::FLandscapeEditLayerClassFilter::IsClassAllowed(const FClassViewerInitializationOptions & InInitOptions,const UClass * InClass,TSharedRef<class FClassViewerFilterFuncs> InFilterFuncs)
```

AST · строки 540–546

```
542 Объявляет — bool bIsCorrectClass = InFilterFuncs->IfInChildOfClassesSet(AllowedChildrenOfClasses, InClass) != EFilterReturn::Failed;
543 Объявляет — bool bValidClassFlags = !InClass->HasAnyClassFlags(DisallowedClassFlags);
545 Возвращает (bIsCorrectClass && bValidClassFlags)
```

<a id="sym-1050066"></a>

## FLandscapeEditorCustomNodeBuilder_Layers::PickEditLayerClass::FLandscapeEditLayerClassFilter::IsUnloadedClassAllowed

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_EditLayersStack.cpp, строка 548 · function

```
bool FLandscapeEditorCustomNodeBuilder_Layers::PickEditLayerClass::FLandscapeEditLayerClassFilter::IsUnloadedClassAllowed(const FClassViewerInitializationOptions & InInitOptions,const TSharedRef<const class IUnloadedBlueprintData> InUnloadedClassData,TSharedRef<class FClassViewerFilterFuncs> InFilterFuncs)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 548–551

```
550 Возвращает false
```

<a id="sym-1050067"></a>

## FLandscapeEditorCustomNodeBuilder_Layers::CreateLayer

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_EditLayersStack.cpp, строка 578 · function

```
void FLandscapeEditorCustomNodeBuilder_Layers::CreateLayer()
```

AST · строки 578–604

```
580 Объявляет — FEdModeLandscape* LandscapeEdMode = GetEditorMode();
581 Объявляет — ALandscape* Landscape = LandscapeEdMode ? LandscapeEdMode->GetLandscape() : nullptr;
582 Если (Landscape)
584   Если (TSubclassOf<ULandscapeEditLayerBase> EditLayerClass = PickEditLayerClass())
587     Если (!EditLayerClass.GetDefaultObject()->SupportsMultiple())
589       Если (int32 NumLayersOfThisType = Landscape->GetLayersOfTypeConst(EditLayerClass).Num(); NumLayersOfThisType > 0)
591         Вызывает FMessageDialog::Open(EAppMsgType::Ok, FText::Format(LOCTEXT("Landscape_CreateLayer_CannotCreateMultiple", "Cannot create layer of type {0} : {1} {1}|plural(one=layer, other=layers) of this type already {1}|plural(one=exists, other=exist) and only 1 is allowed"), EditLayerClass->GetDisplayNameText(), NumLayersOfThisType))
593         Завершает вызов без значения
597     Объявляет — const FScopedTransaction Transaction(LOCTEXT("Landscape_Layers_Create", "Create Layer"));
598     Вызывает Landscape->CreateLayer(FName(EditLayerClass.GetDefaultObject()->GetDefaultName()), EditLayerClass)
599     Вызывает OnLayerSelectionChanged(Landscape->GetEditLayersConst().Num() - 1)
601     Вызывает LandscapeEdMode->RefreshDetailPanel()
```

<a id="sym-1050068"></a>

## FLandscapeEditorCustomNodeBuilder_Layers::GetNumLayersText

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_EditLayersStack.cpp, строка 606 · function

```
FText FLandscapeEditorCustomNodeBuilder_Layers::GetNumLayersText() const
```

AST · строки 606–616

```
608 Объявляет — FEdModeLandscape* LandscapeEdMode = GetEditorMode();
609 Объявляет — ALandscape* Landscape = LandscapeEdMode ? LandscapeEdMode->GetLandscape() : nullptr;
610 Если (Landscape)
612   Возвращает FText::Format(LOCTEXT("NumEditLayersText", "{0} Edit {0}|plural(one=Layer, other=Layers)"), Landscape->GetEditLayersConst().Num())
615 Возвращает FText()
```

<a id="sym-1050069"></a>

## FLandscapeEditorCustomNodeBuilder_Layers::CanCreateLayer

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_EditLayersStack.cpp, строка 618 · function

```
bool FLandscapeEditorCustomNodeBuilder_Layers::CanCreateLayer(FText & OutReason) const
```

AST · строки 618–633

```
620 Объявляет — FEdModeLandscape* LandscapeEdMode = GetEditorMode();
621 Объявляет — ALandscape* Landscape = LandscapeEdMode ? LandscapeEdMode->GetLandscape() : nullptr;
622 Если (Landscape)
624   Если (Landscape->IsMaxLayersReached())
626     Записывает в OutReason значение LOCTEXT("CreateLayerTooltip_MaxLayersReached", "Creates a new edit layer.\nCurrently disabled as the max number of layers has been reached. This can be adjusted in the landscape project settings : MaxNumberOfLayers)")
627     Возвращает false
631 Записывает в OutReason значение LOCTEXT("CreateLayerTooltip", "Creates a new edit layer")
632 Возвращает true
```

<a id="sym-1050070"></a>

## FLandscapeEditorCustomNodeBuilder_Layers::OnLayerDoubleClick

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_EditLayersStack.cpp, строка 635 · function

```
void FLandscapeEditorCustomNodeBuilder_Layers::OnLayerDoubleClick(int32 InLayerIndex) const
```

AST · строки 635–644

```
637 Если (FEdModeLandscape* LandscapeEdMode = GetEditorMode(); LandscapeEdMode && LandscapeEdMode->CurrentToolMode)
639   Если (const ULandscapeEditLayerBase* EditLayer = LandscapeEdMode->GetEditLayerConst(InLayerIndex))
641     Вызывает LandscapeEdMode->ToggleSplinesTool(EditLayer)
```

<a id="sym-1050071"></a>

## FLandscapeEditorCustomNodeBuilder_Layers::OnSetInspectedDetailsToEditLayer

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_EditLayersStack.cpp, строка 646 · function

```
void FLandscapeEditorCustomNodeBuilder_Layers::OnSetInspectedDetailsToEditLayer(int32 InLayerIndex) const
```

AST · строки 646–658

```
648 Если (FEdModeLandscape* LandscapeEdMode = GetEditorMode())
650   Если (const ULandscapeEditLayerBase* EditLayer = LandscapeEdMode->GetEditLayerConst(InLayerIndex))
653     Объявляет — TArray<TWeakObjectPtr<UObject>> InspectedObjects;
654     Вызывает InspectedObjects.Add(const_cast<ULandscapeEditLayerBase*>(EditLayer))
655     Вызывает LandscapeEdMode->SetInspectedObjects(InspectedObjects)
```

<a id="sym-1050072"></a>

## FLandscapeEditorCustomNodeBuilder_Layers::OnToggleLock

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_EditLayersStack.cpp, строка 660 · function

```
FReply FLandscapeEditorCustomNodeBuilder_Layers::OnToggleLock(int32 InLayerIndex)
```

AST · строки 660–671

```
662 Если (FEdModeLandscape* LandscapeEdMode = GetEditorMode())
664   Если (ULandscapeEditLayerBase* EditLayer = LandscapeEdMode->GetEditLayer(InLayerIndex))
666     Объявляет — const FScopedTransaction Transaction(LOCTEXT("Landscape_Layers_Locked", "Set Layer Locked"));
667     Вызывает EditLayer->SetLocked(!EditLayer->IsLocked(), /*bInModify = */true)
670 Возвращает FReply::Handled()
```

<a id="sym-1050073"></a>

## FLandscapeEditorCustomNodeBuilder_Layers::GetLayerAlphaVisibility

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_EditLayersStack.cpp, строка 673 · function

```
EVisibility FLandscapeEditorCustomNodeBuilder_Layers::GetLayerAlphaVisibility(int32 InLayerIndex) const
```

AST · строки 673–678

```
675 Объявляет — FEdModeLandscape* LandscapeEdMode = GetEditorMode();
676 Объявляет — bool bIsVisible = LandscapeEdMode && LandscapeEdMode->IsLayerAlphaVisible(InLayerIndex);
677 Возвращает bIsVisible ? EVisibility::Visible : EVisibility::Hidden
```

<a id="sym-1050074"></a>

## FLandscapeEditorCustomNodeBuilder_Layers::GetEditLayerShortTooltipText

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_EditLayersStack.cpp, строка 680 · function

```
FText FLandscapeEditorCustomNodeBuilder_Layers::GetEditLayerShortTooltipText(int32 InEditLayerIndex) const
```

AST · строки 680–691

```
682 Если (FEdModeLandscape* LandscapeEdMode = GetEditorMode())
684   Объявляет — const ULandscapeEditLayerBase* EditLayer = LandscapeEdMode->GetEditLayerConst(InEditLayerIndex);
687   Возвращает EditLayer ? EditLayer->GetClass()->GetToolTipText(/*bShortToolTip =*/ true) : FText()
690 Возвращает FText()
```

<a id="sym-1050075"></a>

## FLandscapeEditorCustomNodeBuilder_Layers::GetLockBrushForLayer

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_EditLayersStack.cpp, строка 693 · function

```
const FSlateBrush * FLandscapeEditorCustomNodeBuilder_Layers::GetLockBrushForLayer(int32 InLayerIndex) const
```

AST · строки 693–704

```
695 Объявляет — bool bIsLocked = false;
696 Если (FEdModeLandscape* LandscapeEdMode = GetEditorMode())
698   Если (const ULandscapeEditLayerBase* EditLayer = LandscapeEdMode->GetEditLayerConst(InLayerIndex))
700     Записывает в bIsLocked значение EditLayer->IsLocked()
703 Возвращает bIsLocked ? FAppStyle::GetBrush(TEXT("PropertyWindow.Locked")) : FAppStyle::GetBrush(TEXT("PropertyWindow.Unlocked"))
```

<a id="sym-1050076"></a>

## FLandscapeEditorCustomNodeBuilder_Layers::GetEditLayerIconBrush

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_EditLayersStack.cpp, строка 706 · function

```
const FSlateBrush * FLandscapeEditorCustomNodeBuilder_Layers::GetEditLayerIconBrush(int32 InLayerIndex) const
```

AST · строки 706–711

```
708 Объявляет — FEdModeLandscape* LandscapeEdMode = GetEditorMode();
709 Объявляет — const ULandscapeEditLayerBase* EditLayer = (LandscapeEdMode != nullptr) ? LandscapeEdMode->GetEditLayerConst(InLayerIndex) : nullptr;
710 Возвращает (EditLayer != nullptr) ? FSlateIconFinder::FindIconBrushForClass(EditLayer->GetClass()) : nullptr
```

<a id="sym-1050077"></a>

## FLandscapeEditorCustomNodeBuilder_Layers::SlotIndexToLayerIndex

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_EditLayersStack.cpp, строка 713 · function

```
int32 FLandscapeEditorCustomNodeBuilder_Layers::SlotIndexToLayerIndex(int32 SlotIndex)
```

AST · строки 713–724

```
715 Объявляет — FEdModeLandscape* LandscapeEdMode = GetEditorMode();
716 Объявляет — ALandscape* Landscape = LandscapeEdMode ? LandscapeEdMode->GetLandscape() : nullptr;
717 Если (!Landscape)
719   Возвращает INDEX_NONE
722 Вызывает check(Landscape->GetEditLayersConst().IsValidIndex(SlotIndex))
723 Возвращает Landscape->GetEditLayersConst().Num() - SlotIndex - 1
```

<a id="sym-1050078"></a>

## FLandscapeEditorCustomNodeBuilder_Layers::HandleDragDetected

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_EditLayersStack.cpp, строка 726 · function

```
FReply FLandscapeEditorCustomNodeBuilder_Layers::HandleDragDetected(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent,int32 SlotIndex,SVerticalBox::FSlot * Slot)
```

AST · строки 726–745

```
728 Объявляет — FEdModeLandscape* LandscapeEdMode = GetEditorMode();
729 Если (LandscapeEdMode && LandscapeEdMode->DoesCurrentToolAffectEditLayers())
731   Объявляет — int32 LayerIndex = SlotIndexToLayerIndex(SlotIndex);
732   Если (const ULandscapeEditLayerBase* EditLayer = LandscapeEdMode->GetEditLayerConst(LayerIndex))
734     Если (!EditLayer->IsLocked())
736       Объявляет — TSharedPtr<SWidget> Row = GenerateRow(LayerIndex);
737       Если (Row.IsValid())
739         Возвращает FReply::Handled().BeginDragDrop(FLandscapeListElementDragDropOp::New(SlotIndex, Slot, Row))
744 Возвращает FReply::Unhandled()
```

<a id="sym-1050079"></a>

## FLandscapeEditorCustomNodeBuilder_Layers::HandleCanAcceptDrop

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_EditLayersStack.cpp, строка 747 · function

```
TOptional<SDragAndDropVerticalBox::EItemDropZone> FLandscapeEditorCustomNodeBuilder_Layers::HandleCanAcceptDrop(const FDragDropEvent & DragDropEvent,SDragAndDropVerticalBox::EItemDropZone DropZone,int32 SlotIndex,SVerticalBox::FSlot * Slot)
```

AST · строки 747–770

```
749 Объявляет — TSharedPtr<FLandscapeListElementDragDropOp> DragDropOperation = DragDropEvent.GetOperationAs<FLandscapeListElementDragDropOp>();
750 Объявляет — const FEdModeLandscape* LandscapeEdMode = GetEditorMode();
752 Если (LandscapeEdMode && DragDropOperation.IsValid() && DragDropOperation->IsOfType<FLandscapeBrushDragDropOp>())
754   Объявляет — const int32 DestinationLayerIndex = SlotIndexToLayerIndex(SlotIndex);
756   Если (const ULandscapeEditLayerBase* EditLayer = LandscapeEdMode->GetEditLayerConst(DestinationLayerIndex))
758     Если (EditLayer->SupportsBlueprintBrushes())
760       Возвращает DropZone
762     Иначе
764       Возвращает TOptional<SDragAndDropVerticalBox::EItemDropZone>()
769 Возвращает DropZone
```

<a id="sym-1050080"></a>

## FLandscapeEditorCustomNodeBuilder_Layers::HandleAcceptDrop

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_EditLayersStack.cpp, строка 772 · function

```
FReply FLandscapeEditorCustomNodeBuilder_Layers::HandleAcceptDrop(FDragDropEvent const & DragDropEvent,SDragAndDropVerticalBox::EItemDropZone DropZone,int32 SlotIndex,SVerticalBox::FSlot * Slot)
```

AST · строки 772–834

```
774 Объявляет — TSharedPtr<FLandscapeListElementDragDropOp> DragDropOperation = DragDropEvent.GetOperationAs<FLandscapeListElementDragDropOp>();
776 Если (!DragDropOperation.IsValid())
778   Возвращает FReply::Unhandled()
781 Объявляет — FEdModeLandscape* LandscapeEdMode = GetEditorMode();
782 Объявляет — ALandscape* Landscape = LandscapeEdMode ? LandscapeEdMode->GetLandscape() : nullptr;
783 Если (!Landscape)
785   Возвращает FReply::Unhandled()
790 Если (DragDropOperation->IsOfType<FLandscapeBrushDragDropOp>())
792   Объявляет — int32 StartingBrushIndex = DragDropOperation->SlotIndexBeingDragged;
793   Объявляет — int32 StartingLayerIndex = LandscapeEdMode->GetSelectedEditLayerIndex();
794   Объявляет — int32 DestinationLayerIndex = SlotIndexToLayerIndex(SlotIndex);
796   Если ((StartingLayerIndex == INDEX_NONE) || (DestinationLayerIndex == INDEX_NONE) || (StartingLayerIndex == DestinationLayerIndex))
801     Возвращает FReply::Unhandled()
804   Объявляет — ALandscapeBlueprintBrushBase* Brush = Landscape->GetBrushForLayer(StartingLayerIndex, StartingBrushIndex);
805   Если (!ensure(Brush))
807     Возвращает FReply::Unhandled()
810   Объявляет — const FScopedTransaction Transaction(LOCTEXT("Landscape_LayerBrushes_MoveLayers", "Move Brush to Layer"));
811   Вызывает Landscape->RemoveBrushFromLayer(StartingLayerIndex, StartingBrushIndex)
812   Вызывает Landscape->AddBrushToLayer(DestinationLayerIndex, Brush)
814   Вызывает LandscapeEdMode->SetSelectedEditLayer(DestinationLayerIndex)
820   Возвращает FReply::Unhandled()
824 Объявляет — int32 StartingLayerIndex = SlotIndexToLayerIndex(DragDropOperation->SlotIndexBeingDragged);
825 Объявляет — int32 DestinationLayerIndex = SlotIndexToLayerIndex(SlotIndex);
826 Объявляет — const FScopedTransaction Transaction(LOCTEXT("Landscape_Layers_Reorder", "Reorder Layer"));
827 Если (Landscape->ReorderLayer(StartingLayerIndex, DestinationLayerIndex))
829   Вызывает LandscapeEdMode->SetSelectedEditLayer(DestinationLayerIndex)
830   Возвращает FReply::Handled()
833 Возвращает FReply::Unhandled()
```

<a id="sym-1050081"></a>

## FLandscapeListElementDragDropOp::New

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_EditLayersStack.cpp, строка 836 · function

```
TSharedRef<FLandscapeListElementDragDropOp> FLandscapeListElementDragDropOp::New(int32 InSlotIndexBeingDragged,SVerticalBox::FSlot * InSlotBeingDragged,TSharedPtr<SWidget> WidgetToShow)
```

AST · строки 836–848

```
838 Объявляет — TSharedRef<FLandscapeListElementDragDropOp> Operation = MakeShareable(new FLandscapeListElementDragDropOp);
840 Записывает в Operation->MouseCursor значение EMouseCursor::GrabHandClosed
841 Записывает в Operation->SlotIndexBeingDragged значение InSlotIndexBeingDragged
842 Записывает в Operation->SlotBeingDragged значение InSlotBeingDragged
843 Записывает в Operation->WidgetToShow значение WidgetToShow
845 Вызывает Operation->Construct()
847 Возвращает Operation
```

<a id="sym-1050082"></a>

## FLandscapeListElementDragDropOp::GetDefaultDecorator

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_EditLayersStack.cpp, строка 850 · function

```
TSharedPtr<SWidget> FLandscapeListElementDragDropOp::GetDefaultDecorator() const
```

AST · строки 850–858

```
852 Возвращает SNew(SBorder) .BorderImage(FAppStyle::GetBrush("ContentBrowser.AssetDragDropTooltipBackground")) .Content() [ WidgetToShow.ToSharedRef() ]
```

<a id="sym-1050083"></a>

## FLandscapeEditorDetailCustomization_EditLayersStack::MakeInstance

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_EditLayersStack.h, строка 41 · prototype

```
TSharedRef<IDetailCustomization> FLandscapeEditorDetailCustomization_EditLayersStack::MakeInstance()
```

[Разбор связанной реализации](symbols-1051.md#sym-1050022)

Комментарий исходника

```
Makes a new instance of this detail layout class for a specific detail view requesting it
```

<a id="sym-1050084"></a>

## FLandscapeEditorDetailCustomization_EditLayersStack::CustomizeDetails

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_EditLayersStack.h, строка 44 · prototype

```
void FLandscapeEditorDetailCustomization_EditLayersStack::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

Комментарий исходника

```
IDetailCustomization interface
```

<a id="sym-1050085"></a>

## FLandscapeEditorDetailCustomization_EditLayersStack::ShouldShowLayersErrorMessageTip

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_EditLayersStack.h, строка 47 · prototype

```
bool FLandscapeEditorDetailCustomization_EditLayersStack::ShouldShowLayersErrorMessageTip()
```

Реализация для этой записи пока не установлена.

<a id="sym-1050086"></a>

## FLandscapeEditorDetailCustomization_EditLayersStack::GetLayersErrorMessageText

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_EditLayersStack.h, строка 48 · prototype

```
FText FLandscapeEditorDetailCustomization_EditLayersStack::GetLayersErrorMessageText()
```

[Разбор связанной реализации](symbols-1051.md#sym-1050027)

<a id="sym-1050087"></a>

## FLandscapeEditorCustomNodeBuilder_Layers::FLandscapeEditorCustomNodeBuilder_Layers

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_EditLayersStack.h, строка 54 · prototype

```
FLandscapeEditorCustomNodeBuilder_Layers::FLandscapeEditorCustomNodeBuilder_Layers()
```

[Разбор связанной реализации](symbols-1051.md#sym-1050029)

<a id="sym-1050088"></a>

## FLandscapeEditorCustomNodeBuilder_Layers::~FLandscapeEditorCustomNodeBuilder_Layers

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_EditLayersStack.h, строка 55 · prototype

```
FLandscapeEditorCustomNodeBuilder_Layers::~FLandscapeEditorCustomNodeBuilder_Layers()
```

[Разбор связанной реализации](symbols-1051.md#sym-1050030)

<a id="sym-1050089"></a>

## FLandscapeEditorCustomNodeBuilder_Layers::SetOnRebuildChildren

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_EditLayersStack.h, строка 57 · prototype

```
void FLandscapeEditorCustomNodeBuilder_Layers::SetOnRebuildChildren(FSimpleDelegate InOnRegenerateChildren)
```

[Разбор связанной реализации](symbols-1051.md#sym-1050031)

<a id="sym-1050090"></a>

## FLandscapeEditorCustomNodeBuilder_Layers::GenerateHeaderRowContent

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_EditLayersStack.h, строка 58 · prototype

```
void FLandscapeEditorCustomNodeBuilder_Layers::GenerateHeaderRowContent(FDetailWidgetRow & NodeRow)
```

[Разбор связанной реализации](symbols-1051.md#sym-1050032)

<a id="sym-1050091"></a>

## FLandscapeEditorCustomNodeBuilder_Layers::GenerateChildContent

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_EditLayersStack.h, строка 59 · prototype

```
void FLandscapeEditorCustomNodeBuilder_Layers::GenerateChildContent(IDetailChildrenBuilder & ChildrenBuilder)
```

Реализация для этой записи пока не установлена.

<a id="sym-1050092"></a>

## FLandscapeEditorCustomNodeBuilder_Layers::Tick

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_EditLayersStack.h, строка 60 · function

```
void FLandscapeEditorCustomNodeBuilder_Layers::Tick(float DeltaTime)
```

AST · строки 60–60

```
60 Пустое тело функции.
```

<a id="sym-1050093"></a>

## FLandscapeEditorCustomNodeBuilder_Layers::RequiresTick

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_EditLayersStack.h, строка 61 · function

```
bool FLandscapeEditorCustomNodeBuilder_Layers::RequiresTick() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 61–61

```
61 Возвращает false
```

<a id="sym-1050094"></a>

## FLandscapeEditorCustomNodeBuilder_Layers::InitiallyCollapsed

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_EditLayersStack.h, строка 62 · function

```
bool FLandscapeEditorCustomNodeBuilder_Layers::InitiallyCollapsed() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 62–62

```
62 Возвращает false
```

<a id="sym-1050095"></a>

## FLandscapeEditorCustomNodeBuilder_Layers::GetName

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_EditLayersStack.h, строка 63 · function

```
FName FLandscapeEditorCustomNodeBuilder_Layers::GetName() const
```

AST · строки 63–63

```
63 Возвращает "Layers"
```

<a id="sym-1050096"></a>

## FLandscapeEditorCustomNodeBuilder_Layers::GetEditorMode

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_EditLayersStack.h, строка 66 · prototype

```
class:FEdModeLandscape * FLandscapeEditorCustomNodeBuilder_Layers::GetEditorMode()
```

[Разбор связанной реализации](symbols-1051.md#sym-1050028)

<a id="sym-1050097"></a>

## FLandscapeEditorCustomNodeBuilder_Layers::GenerateRow

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_EditLayersStack.h, строка 68 · prototype

```
TSharedPtr<SWidget> FLandscapeEditorCustomNodeBuilder_Layers::GenerateRow(int32 InLayerIndex)
```

Реализация для этой записи пока не установлена.

<a id="sym-1050098"></a>

## FLandscapeEditorCustomNodeBuilder_Layers::SlotIndexToLayerIndex

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_EditLayersStack.h, строка 71 · prototype

```
int32 FLandscapeEditorCustomNodeBuilder_Layers::SlotIndexToLayerIndex(int32 SlotIndex)
```

[Разбор связанной реализации](symbols-1051.md#sym-1050077)

Комментарий исходника

```
Drag/Drop handling
```

<a id="sym-1050099"></a>

## FLandscapeEditorCustomNodeBuilder_Layers::HandleDragDetected

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_EditLayersStack.h, строка 72 · prototype

```
FReply FLandscapeEditorCustomNodeBuilder_Layers::HandleDragDetected(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent,int32 SlotIndex,SVerticalBox::FSlot * Slot)
```

[Разбор связанной реализации](symbols-1051.md#sym-1050078)

<a id="sym-1050100"></a>

## FLandscapeEditorCustomNodeBuilder_Layers::HandleCanAcceptDrop

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_EditLayersStack.h, строка 73 · prototype

```
TOptional<SDragAndDropVerticalBox::EItemDropZone> FLandscapeEditorCustomNodeBuilder_Layers::HandleCanAcceptDrop(const FDragDropEvent & DragDropEvent,SDragAndDropVerticalBox::EItemDropZone DropZone,int32 SlotIndex,SVerticalBox::FSlot * Slot)
```

[Разбор связанной реализации](symbols-1051.md#sym-1050079)

<a id="sym-1050101"></a>

## FLandscapeEditorCustomNodeBuilder_Layers::HandleAcceptDrop

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_EditLayersStack.h, строка 74 · prototype

```
FReply FLandscapeEditorCustomNodeBuilder_Layers::HandleAcceptDrop(FDragDropEvent const & DragDropEvent,SDragAndDropVerticalBox::EItemDropZone DropZone,int32 SlotIndex,SVerticalBox::FSlot * Slot)
```

[Разбор связанной реализации](symbols-1051.md#sym-1050080)

<a id="sym-1050102"></a>

## FLandscapeEditorCustomNodeBuilder_Layers::IsLayerSelected

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_EditLayersStack.h, строка 76 · prototype

```
bool FLandscapeEditorCustomNodeBuilder_Layers::IsLayerSelected(int32 LayerIndex) const
```

[Разбор связанной реализации](symbols-1051.md#sym-1050054)

<a id="sym-1050103"></a>

## FLandscapeEditorCustomNodeBuilder_Layers::OnLayerDoubleClick

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_EditLayersStack.h, строка 77 · prototype

```
void FLandscapeEditorCustomNodeBuilder_Layers::OnLayerDoubleClick(int32 LayerIndex) const
```

[Разбор связанной реализации](symbols-1051.md#sym-1050070)

<a id="sym-1050104"></a>

## FLandscapeEditorCustomNodeBuilder_Layers::OnLayerContextMenuOpening

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_EditLayersStack.h, строка 78 · prototype

```
TSharedPtr<SWidget> FLandscapeEditorCustomNodeBuilder_Layers::OnLayerContextMenuOpening(int32 InLayerIndex)
```

[Разбор связанной реализации](symbols-1051.md#sym-1050058)

<a id="sym-1050105"></a>

## FLandscapeEditorCustomNodeBuilder_Layers::GetNumLayersText

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_EditLayersStack.h, строка 80 · prototype

```
FText FLandscapeEditorCustomNodeBuilder_Layers::GetNumLayersText() const
```

[Разбор связанной реализации](symbols-1051.md#sym-1050068)

<a id="sym-1050106"></a>

## FLandscapeEditorCustomNodeBuilder_Layers::CanCreateLayer

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_EditLayersStack.h, строка 82 · prototype

```
bool FLandscapeEditorCustomNodeBuilder_Layers::CanCreateLayer(FText & OutReason) const
```

[Разбор связанной реализации](symbols-1051.md#sym-1050069)

<a id="sym-1050107"></a>

## FLandscapeEditorCustomNodeBuilder_Layers::CreateLayer

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_EditLayersStack.h, строка 83 · prototype

```
void FLandscapeEditorCustomNodeBuilder_Layers::CreateLayer()
```

[Разбор связанной реализации](symbols-1051.md#sym-1050067)

<a id="sym-1050108"></a>

## FLandscapeEditorCustomNodeBuilder_Layers::GetEditLayerIconBrush

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_EditLayersStack.h, строка 85 · prototype

```
const FSlateBrush * FLandscapeEditorCustomNodeBuilder_Layers::GetEditLayerIconBrush(int32 InLayerIndex) const
```

[Разбор связанной реализации](symbols-1051.md#sym-1050076)

<a id="sym-1050109"></a>

## FLandscapeEditorCustomNodeBuilder_Layers::CanRenameLayerTo

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_EditLayersStack.h, строка 87 · prototype

```
bool FLandscapeEditorCustomNodeBuilder_Layers::CanRenameLayerTo(const FText & NewText,FText & OutErrorMessage,int32 InLayerIndex)
```

[Разбор связанной реализации](symbols-1051.md#sym-1050055)

<a id="sym-1050110"></a>

## FLandscapeEditorCustomNodeBuilder_Layers::CanRenameLayer

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_EditLayersStack.h, строка 88 · prototype

```
bool FLandscapeEditorCustomNodeBuilder_Layers::CanRenameLayer(int32 InLayerIndex,FText & OutReason) const
```

[Разбор связанной реализации](symbols-1051.md#sym-1050061)

<a id="sym-1050111"></a>

## FLandscapeEditorCustomNodeBuilder_Layers::RenameLayer

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_EditLayersStack.h, строка 89 · prototype

```
void FLandscapeEditorCustomNodeBuilder_Layers::RenameLayer(int32 InLayerIndex)
```

[Разбор связанной реализации](symbols-1051.md#sym-1050062)

<a id="sym-1050112"></a>

## FLandscapeEditorCustomNodeBuilder_Layers::SetLayerName

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_EditLayersStack.h, строка 91 · prototype

```
void FLandscapeEditorCustomNodeBuilder_Layers::SetLayerName(const FText & InText,ETextCommit::Type InCommitType,int32 InLayerIndex)
```

[Разбор связанной реализации](symbols-1051.md#sym-1050056)

<a id="sym-1050113"></a>

## FLandscapeEditorCustomNodeBuilder_Layers::GetLayerText

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_EditLayersStack.h, строка 92 · prototype

```
FText FLandscapeEditorCustomNodeBuilder_Layers::GetLayerText(int32 InLayerIndex) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1050114"></a>

## FLandscapeEditorCustomNodeBuilder_Layers::GetLayerTextColor

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_EditLayersStack.h, строка 93 · prototype

```
FSlateColor FLandscapeEditorCustomNodeBuilder_Layers::GetLayerTextColor(int32 InLayerIndex) const
```

[Разбор связанной реализации](symbols-1051.md#sym-1050057)

<a id="sym-1050115"></a>

## FLandscapeEditorCustomNodeBuilder_Layers::GetLayerDisplayName

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_EditLayersStack.h, строка 94 · prototype

```
FText FLandscapeEditorCustomNodeBuilder_Layers::GetLayerDisplayName(int32 InLayerIndex) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1050116"></a>

## FLandscapeEditorCustomNodeBuilder_Layers::GetLayerAlphaVisibility

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_EditLayersStack.h, строка 95 · prototype

```
EVisibility FLandscapeEditorCustomNodeBuilder_Layers::GetLayerAlphaVisibility(int32 InLayerIndex) const
```

[Разбор связанной реализации](symbols-1051.md#sym-1050073)

<a id="sym-1050117"></a>

## FLandscapeEditorCustomNodeBuilder_Layers::GetEditLayerShortTooltipText

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_EditLayersStack.h, строка 96 · prototype

```
FText FLandscapeEditorCustomNodeBuilder_Layers::GetEditLayerShortTooltipText(int32 InEditLayerIndex) const
```

[Разбор связанной реализации](symbols-1051.md#sym-1050074)

<a id="sym-1050118"></a>

## FLandscapeEditorCustomNodeBuilder_Layers::OnEditLayerIconClicked

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_EditLayersStack.h, строка 97 · prototype

```
FReply FLandscapeEditorCustomNodeBuilder_Layers::OnEditLayerIconClicked(int32 InEditLayerIndex) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1050119"></a>

## FLandscapeEditorCustomNodeBuilder_Layers::PickEditLayerClass

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_EditLayersStack.h, строка 99 · prototype

```
TSubclassOf<ULandscapeEditLayerBase> FLandscapeEditorCustomNodeBuilder_Layers::PickEditLayerClass() const
```

[Разбор связанной реализации](symbols-1051.md#sym-1050063)

<a id="sym-1050120"></a>

## FLandscapeEditorCustomNodeBuilder_Layers::OnSetInspectedDetailsToEditLayer

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_EditLayersStack.h, строка 101 · prototype

```
void FLandscapeEditorCustomNodeBuilder_Layers::OnSetInspectedDetailsToEditLayer(int32 InLayerIndex) const
```

[Разбор связанной реализации](symbols-1051.md#sym-1050071)

<a id="sym-1050121"></a>

## FLandscapeEditorCustomNodeBuilder_Layers::OnToggleLock

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_EditLayersStack.h, строка 103 · prototype

```
FReply FLandscapeEditorCustomNodeBuilder_Layers::OnToggleLock(int32 InLayerIndex)
```

[Разбор связанной реализации](symbols-1051.md#sym-1050072)

<a id="sym-1050122"></a>

## FLandscapeEditorCustomNodeBuilder_Layers::GetLockBrushForLayer

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_EditLayersStack.h, строка 104 · prototype

```
const FSlateBrush * FLandscapeEditorCustomNodeBuilder_Layers::GetLockBrushForLayer(int32 InLayerIndex) const
```

[Разбор связанной реализации](symbols-1051.md#sym-1050075)

<a id="sym-1050123"></a>

## FLandscapeListElementDragDropOp::DRAG_DROP_OPERATOR_TYPE

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_EditLayersStack.h, строка 120 · prototype

```
FLandscapeListElementDragDropOp::DRAG_DROP_OPERATOR_TYPE(FLandscapeListElementDragDropOp,FDragAndDropVerticalBoxOp)
```

[Одноимённые определения макроса](macros.md#macro-470)

<a id="sym-1050124"></a>

## FLandscapeListElementDragDropOp::New

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_EditLayersStack.h, строка 124 · prototype

```
TSharedRef<FLandscapeListElementDragDropOp> FLandscapeListElementDragDropOp::New(int32 InSlotIndexBeingDragged,SVerticalBox::FSlot * InSlotBeingDragged,TSharedPtr<SWidget> InWidgetToShow)
```

[Разбор связанной реализации](symbols-1051.md#sym-1050081)

<a id="sym-1050125"></a>

## FLandscapeListElementDragDropOp::~FLandscapeListElementDragDropOp

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_EditLayersStack.h, строка 127 · prototype

```
FLandscapeListElementDragDropOp::~FLandscapeListElementDragDropOp()
```

Явное объявление · строки 127–127

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1050126"></a>

## FLandscapeListElementDragDropOp::GetDefaultDecorator

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_EditLayersStack.h, строка 129 · prototype

```
TSharedPtr<SWidget> FLandscapeListElementDragDropOp::GetDefaultDecorator() const
```

[Разбор связанной реализации](symbols-1051.md#sym-1050082)

<a id="sym-1050127"></a>

## FLandscapeEditorDetailCustomization_ImportExport::MakeInstance

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_ImportExport.cpp, строка 48 · function

```
TSharedRef<IDetailCustomization> FLandscapeEditorDetailCustomization_ImportExport::MakeInstance()
```

Возвращает результат MakeShareable с аргументами new FLandscapeEditorDetailCustomization_ImportExport. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 48–51

```
50 Возвращает MakeShareable(new FLandscapeEditorDetailCustomization_ImportExport)
```

<a id="sym-1050128"></a>

## FLandscapeEditorDetailCustomization_ImportExport::CustomizeDetails

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_ImportExport.cpp, строка 54 · function

```
BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION void FLandscapeEditorDetailCustomization_ImportExport::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 54–340

```
56 Если (!IsToolActive("ImportExport"))
58   Завершает вызов без значения
61 Вызывает DetailBuilder.HideCategory("New Landscape")
62 Объявляет — IDetailCategoryBuilder& ImportExportCategory = DetailBuilder.EditCategory("Import / Export");
64 Операция — ImportExportCategory.AddCustomRow(FText::GetEmpty()) [ SNew(SUniformGridPanel) .SlotPadding(FMargin(10, 2)) + SUniformGridPanel::Slot(0, 0) [ SNew(SCheckBox) .Style(FAppStyle::Get(), "RadioButton") .IsChecked_Static(&FLandscapeEditorDetailCustomization_ImportExport::ModeIsChecked, EImportExportMode::Import) .OnCheckStateChanged_Static(&FLandscapeEditorDetailCustomization_ImportExport::OnModeChanged, EImportExportMode::Import) [ SNew(STextBlock) .Text(LOCTEXT("Import", "Import")) ] ] + SUniformGridPanel::Slot(1, 0) [ SNew(SCheckBox) .Style(FAppStyle::Get(), "RadioButton") .IsChecked_Static(&FLandscapeEditorDetailCustomization_ImportExport::ModeIsChecked, EImportExportMode::Export) .OnCheckStateChanged_Static(&FLandscapeEditorDetailCustomization_ImportExport::OnModeChanged, EImportExportMode::Export) [ SNew(STextBlock) .Text(LOCTEXT("Export", "Export")) ] ] ]
92 Объявляет — TSharedRef<IPropertyHandle> PropertyHandle_ImportHeightmapFilename = DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(ULandscapeEditorObject, ImportLandscape_HeightmapFilename));
93 Объявляет — TSharedRef<IPropertyHandle> PropertyHandle_ExportHeightmapFilename = DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(ULandscapeEditorObject, HeightmapExportFilename));
95 Вызывает PropertyHandle_ImportHeightmapFilename->SetOnPropertyValueChanged(FSimpleDelegate::CreateLambda([PropertyHandle_ImportHeightmapFilename]() { FLandscapeEditorDetailCustomization_ImportExport::FormatFilename(PropertyHandle_ImportHeightmapFilename, /*bForExport = */false); FLandscapeEditorDetailCustomization_ImportExport::OnImportHeightmapFilenameChanged(); }))
101 Вызывает PropertyHandle_ExportHeightmapFilename->SetOnPropertyValueChanged(FSimpleDelegate::CreateLambda([PropertyHandle_ExportHeightmapFilename]() { FLandscapeEditorDetailCustomization_ImportExport::FormatFilename(PropertyHandle_ExportHeightmapFilename, /*bForExport = */true); }))
106 Объявляет — TSharedRef<IPropertyHandle> PropertyHandle_HeightmapImportResult = DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(ULandscapeEditorObject, ImportLandscape_HeightmapImportResult));
107 Объявляет — TSharedRef<IPropertyHandle> PropertyHandle_HeightmapErrorMessage = DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(ULandscapeEditorObject, ImportLandscape_HeightmapErrorMessage));
108 Вызывает DetailBuilder.HideProperty(PropertyHandle_HeightmapImportResult)
109 Вызывает DetailBuilder.HideProperty(PropertyHandle_HeightmapErrorMessage)
111 Объявляет — TSharedRef<IPropertyHandle> PropertyHandle_ExportEditLayer = DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(ULandscapeEditorObject, bExportEditLayer));
112 Объявляет — TSharedRef<IPropertyHandle> PropertyHandle_ExportSingleFile = DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(ULandscapeEditorObject, bExportSingleFile));
113 Вызывает DetailBuilder.HideProperty(PropertyHandle_ExportEditLayer)
114 Вызывает DetailBuilder.HideProperty(PropertyHandle_ExportSingleFile)
116 Объявляет — auto AddHeightmapFileName = [&](TSharedRef<IPropertyHandle> PropertyHandle_HeightmapFilename, TAttribute<EVisibility> PropertyVisibility) { return ImportExportCategory.AddProperty(PropertyHandle_HeightmapFilename) .Visibility(PropertyVisibility) .CustomWidget() .NameContent() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .Padding(0, 0, 2, 0) [ SNew(SCheckBox) .IsChecked_Static(&FLandscapeEditorDetailCustomization_ImportExport::GetHeightmapSelectedCheckState) .OnCheckStateChanged_Static(&FLandscapeEditorDetailCustomization_ImportExport::OnHeightmapSelectedCheckStateChanged) ] + SHorizontalBox::Slot() .FillWidth(1) [ PropertyHandle_HeightmapFilename->CreatePropertyNameWidget() ] ] .ValueContent() .MinDesiredWidth(250.0f) .MaxDesiredWidth(0) [ SNew(SHorizontalBox) .IsEnabled_Static(&FLandscapeEditorDetailCustomization_ImportExport::IsHeightmapEnabled) + SHorizontalBox::Slot() .AutoWidth() .Padding(0, 0, 2, 0) [ SNew(SErrorText) .Visibility_Static(&GetImportResultErrorVisibility, PropertyHandle_HeightmapImportResult) .BackgroundColor_Static(&GetImportResultErrorColor, PropertyHandle_HeightmapImportResult) .ErrorText(NSLOCTEXT("UnrealEd", "Error", "!")) .ToolTip( SNew(SToolTip) .Text_Static(&GetPropertyValue<FText>, PropertyHandle_HeightmapErrorMessage) ) ] + SHorizontalBox::Slot() .FillWidth(1) [ SNew(SBox) // This path is edited via a SEditableTextBox (rather than using CreatePropertyValueWidget) so we have to specify a tooltip in order to display the full path if // the text box is to small to display the entire thing .ToolTipText_Static(&GetPropertyValueText, PropertyHandle_HeightmapFilename) [ SNew(SEditableTextBox) .Font(DetailBuilder.GetDetailFont()) .Text_Static(&GetPropertyValueText, PropertyHandle_HeightmapFilename) .OnTextCommitted_Static(&SetFilename, PropertyHandle_HeightmapFilename) .HintText(LOCTEXT("TargetLayerAssetPath_Hint", "(Please specify a heightmap)")) ] ] + SHorizontalBox::Slot() .AutoWidth() .Padding(1, 0, 0, 0) [ SNew(SButton) .ContentPadding(FMargin(4, 0)) .Text(NSLOCTEXT("UnrealEd", "GenericOpenDialog", "...")) .OnClicked_Static(&OnBrowseFilenameButtonClicked, PropertyHandle_HeightmapFilename) ] ] // Override the ResetToDefault so we can clear the file path and the check box on reset .OverrideResetToDefault(FResetToDefaultOverride::Create( FIsResetToDefaultVisible::CreateLambda([this, PropertyHandle_HeightmapFilename](TSharedPtr<IPropertyHandle> InProperty) { FString FilePathValue; PropertyHandle_HeightmapFilename->GetValue(FilePathValue); FEdModeLandscape* LandscapeEdMode = GetEditorMode(); if (LandscapeEdMode && LandscapeEdMode->UISettings) { // If the checkbox is selected or the file path is set show the reset button return !FilePathValue.IsEmpty() || LandscapeEdMode->UISettings->bHeightmapSelected; } return false; }), FResetToDefaultHandler::CreateLambda([this, PropertyHandle_HeightmapFilename](TSharedPtr<IPropertyHandle> InProperty) { // Reset the file path PropertyHandle_HeightmapFilename->SetValue(FString()); // Reset the selected check box FEdModeLandscape* LandscapeEdMode = GetEditorMode(); if (LandscapeEdMode && LandscapeEdMode->UISettings) { LandscapeEdMode->UISettings->bHeightmapSelected = false; } }) )); };
213 Вызывает AddHeightmapFileName(PropertyHandle_ExportHeightmapFilename, MakeAttributeLambda([]() { return FLandscapeEditorDetailCustomization_ImportExport::GetImportExportVisibility(false); }))
214 Вызывает AddHeightmapFileName(PropertyHandle_ImportHeightmapFilename, MakeAttributeLambda([]() { return FLandscapeEditorDetailCustomization_ImportExport::GetImportExportVisibility(true); }))
216 Объявляет — TSharedRef<IPropertyHandle> PropertyHandle_ImportType = DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(ULandscapeEditorObject, ImportType));
217 Вызывает ImportExportCategory.AddProperty(PropertyHandle_ImportType).Visibility(MakeAttributeLambda([]() { return FLandscapeEditorDetailCustomization_ImportExport::GetImportExportVisibility(true); }))
219 Объявляет — TSharedRef<IPropertyHandle> PropertyHandle_FlipYAxis = DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(ULandscapeEditorObject, bFlipYAxis));
220 Вызывает PropertyHandle_FlipYAxis->SetOnPropertyValueChanged(FSimpleDelegate::CreateLambda([]() { FLandscapeEditorDetailCustomization_ImportExport::OnImportHeightmapFilenameChanged(); }))
221 Вызывает ImportExportCategory.AddProperty(PropertyHandle_FlipYAxis).Visibility(MakeAttributeLambda([]() { return (!GetEditorMode()->UseSingleFileImport()) ? EVisibility::Visible : EVisibility::Collapsed; }))
223 Объявляет — TSharedPtr<SToolTip> ExportSingleFileTooltip = SNew(SToolTip) .Text(PropertyHandle_ExportSingleFile->GetToolTipText());
226 Объявляет — TSharedRef<IPropertyHandle> PropertyHandle_ImportExportMode = DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(ULandscapeEditorObject, ImportExportMode));
227 Объявляет — TSharedPtr<SWidget> NameWidget;
228 Объявляет — TSharedPtr<SWidget> ValueWidget;
229 Объявляет — IDetailPropertyRow& ImportExportModeRow = ImportExportCategory.AddProperty(PropertyHandle_ImportExportMode);
230 Вызывает ImportExportModeRow.Visibility(MakeAttributeLambda([]() { return FLandscapeEditorDetailCustomization_ImportExport::GetImportExportVisibility(true); }))
231 Вызывает ImportExportModeRow.GetDefaultWidgets(NameWidget, ValueWidget)
232 Операция — ImportExportModeRow.CustomWidget() .NameContent() [ SNew(SBox) .VAlign(VAlign_Center) .Padding(FMargin(0, 0, 2, 0)) [ SNew(STextBlock) .Text(MakeAttributeLambda([]() { return IsImporting() ? LOCTEXT("ImportMode", "Import Mode") : LOCTEXT("ExportMode", "Export Mode"); })) .Font(DetailBuilder.GetDetailFont()) .ToolTipText(MakeAttributeLambda([]() { return IsImporting() ? LOCTEXT("ImportModeTooltip", "Specifies whether all or only loaded landscape regions should be imported") : LOCTEXT("ExportModeToolTip", "Specifies whether all or only loaded landscape regions should be imported"); })) ] ] .ValueContent() [ ValueWidget.ToSharedRef() ]
253 Операция — ImportExportCategory.AddProperty(PropertyHandle_ExportSingleFile) .Visibility(MakeAttributeLambda([]() { return FLandscapeEditorDetailCustomization_ImportExport::GetImportExportVisibility(false); })) .IsEnabled(MakeAttributeLambda([]() { return FLandscapeEditorDetailCustomization_ImportExport::GetExportSingleFileIsEnabled(); })) .CustomWidget() .NameContent() [ SNew(SBox) .VAlign(VAlign_Center) .Padding(FMargin(0, 0, 2, 0)) [ SNew(STextBlock) .Text(PropertyHandle_ExportSingleFile->GetPropertyDisplayName()) .Font(DetailBuilder.GetDetailFont()) .ToolTip(ExportSingleFileTooltip) ] ] .ValueContent() [ SNew(SCheckBox) .IsChecked_Static(&FLandscapeEditorDetailCustomization_ImportExport::GetExportSingleFileCheckState) .OnCheckStateChanged_Lambda([this, PropertyHandle_ExportHeightmapFilename](ECheckBoxState NewCheckState) { FLandscapeEditorDetailCustomization_ImportExport::OnExportSingleFileCheckStateChanged(NewCheckState); FLandscapeEditorDetailCustomization_ImportExport::FormatFilename(PropertyHandle_ExportHeightmapFilename, /*bForExport = */true); }) ]
280 Вызывает ImportExportCategory.AddProperty(PropertyHandle_ExportEditLayer).Visibility(MakeAttributeLambda([this]() { return FLandscapeEditorDetailCustomization_ImportExport::GetImportExportVisibility(false); }))
285 Операция — ImportExportCategory.AddCustomRow(LOCTEXT("ImportResolution", "Import Resolution")) .Visibility(MakeAttributeLambda([]() { return FLandscapeEditorDetailCustomization_ImportExport::GetImportExportVisibility(true); })) .NameContent() [ SNew(SBox) .VAlign(VAlign_Center) .Padding(FMargin(0, 0, 2, 0)) [ SNew(STextBlock) .Font(DetailBuilder.GetDetailFont()) .Text(LOCTEXT("ImportResolution", "Import Resolution")) .ToolTipText(LOCTEXT("ImportResolutionTooltip", "Possible resolutions for the selected image")) ] ] .ValueContent() [ SNew(SBox) .Padding(FMargin(0, 0, 12, 0)) // Line up with the other properties due to having no reset to default button [ SNew(SComboButton) .OnGetMenuContent_Static(&FLandscapeEditorDetailCustomization_ImportExport::GetImportLandscapeResolutionMenu) .ContentPadding(2.0f) .ButtonContent() [ SNew(STextBlock) .Font(DetailBuilder.GetDetailFont()) .Text_Static(&FLandscapeEditorDetailCustomization_ImportExport::GetImportLandscapeResolution) ] ] ]
316 Объявляет — TSharedRef<IPropertyHandle> PropertyHandle_Layers = DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(ULandscapeEditorObject, ImportLandscape_Layers));
317 Вызывает ImportExportCategory.AddProperty(PropertyHandle_Layers)
319 Операция — ImportExportCategory.AddCustomRow(FText::GetEmpty()) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .FillWidth(1) + SHorizontalBox::Slot() .AutoWidth() [ SNew(SButton) .Text_Static(&GetImportExportButtonText) .OnClicked_Static(&OnImportExportButtonClicked) .IsEnabled_Static(&GetImportExportButtonIsEnabled) ] ]
334 Вызывает ImportExportCategory.AddCustomRow(FText::GetEmpty()) [ SNew(SWarningOrErrorBox) .Message(this, &FLandscapeEditorDetailCustomization_ImportExport::GetImportExportLandscapeErrorText) ] .Visibility(TAttribute<EVisibility>(this, &FLandscapeEditorDetailCustomization_ImportExport::GetImportExportLandscapeErrorVisibility))
```

<a id="sym-1050129"></a>

## FLandscapeEditorDetailCustomization_ImportExport::CustomizeDetails::__anon5fc3d8f10102

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_ImportExport.cpp, строка 96 · function

```
FLandscapeEditorDetailCustomization_ImportExport::CustomizeDetails::__anon5fc3d8f10102()
```

Лямбда AST · строки 96–99

```
95 Захват лямбды — [PropertyHandle_ImportHeightmapFilename]
97 Вызывает FLandscapeEditorDetailCustomization_ImportExport::FormatFilename(PropertyHandle_ImportHeightmapFilename, /*bForExport = */false)
98 Вызывает FLandscapeEditorDetailCustomization_ImportExport::OnImportHeightmapFilenameChanged()
```

<a id="sym-1050130"></a>

## FLandscapeEditorDetailCustomization_ImportExport::CustomizeDetails::__anon5fc3d8f10202

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_ImportExport.cpp, строка 102 · function

```
FLandscapeEditorDetailCustomization_ImportExport::CustomizeDetails::__anon5fc3d8f10202()
```

Лямбда AST · строки 102–104

```
101 Захват лямбды — [PropertyHandle_ExportHeightmapFilename]
103 Вызывает FLandscapeEditorDetailCustomization_ImportExport::FormatFilename(PropertyHandle_ExportHeightmapFilename, /*bForExport = */true)
```

<a id="sym-1050131"></a>

## FLandscapeEditorDetailCustomization_ImportExport::CustomizeDetails::__anon5fc3d8f10302

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_ImportExport.cpp, строка 117 · function

```
FLandscapeEditorDetailCustomization_ImportExport::CustomizeDetails::__anon5fc3d8f10302(TSharedRef<IPropertyHandle> PropertyHandle_HeightmapFilename, TAttribute<EVisibility> PropertyVisibility)
```

Лямбда AST · строки 117–211

```
116 Захват лямбды — [&]
118 Возвращает ImportExportCategory.AddProperty(PropertyHandle_HeightmapFilename) .Visibility(PropertyVisibility) .CustomWidget() .NameContent() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .Padding(0, 0, 2, 0) [ SNew(SCheckBox) .IsChecked_Static(&FLandscapeEditorDetailCustomization_ImportExport::GetHeightmapSelectedCheckState) .OnCheckStateChanged_Static(&FLandscapeEditorDetailCustomization_ImportExport::OnHeightmapSelectedCheckStateChanged) ] + SHorizontalBox::Slot() .FillWidth(1) [ PropertyHandle_HeightmapFilename->CreatePropertyNameWidget() ] ] .ValueContent() .MinDesiredWidth(250.0f) .MaxDesiredWidth(0) [ SNew(SHorizontalBox) .IsEnabled_Static(&FLandscapeEditorDetailCustomization_ImportExport::IsHeightmapEnabled) + SHorizontalBox::Slot() .AutoWidth() .Padding(0, 0, 2, 0) [ SNew(SErrorText) .Visibility_Static(&GetImportResultErrorVisibility, PropertyHandle_HeightmapImportResult) .BackgroundColor_Static(&GetImportResultErrorColor, PropertyHandle_HeightmapImportResult) .ErrorText(NSLOCTEXT("UnrealEd", "Error", "!")) .ToolTip( SNew(SToolTip) .Text_Static(&GetPropertyValue<FText>, PropertyHandle_HeightmapErrorMessage) ) ] + SHorizontalBox::Slot() .FillWidth(1) [ SNew(SBox) // This path is edited via a SEditableTextBox (rather than using CreatePropertyValueWidget) so we have to specify a tooltip in order to display the full path if // the text box is to small to display the entire thing .ToolTipText_Static(&GetPropertyValueText, PropertyHandle_HeightmapFilename) [ SNew(SEditableTextBox) .Font(DetailBuilder.GetDetailFont()) .Text_Static(&GetPropertyValueText, PropertyHandle_HeightmapFilename) .OnTextCommitted_Static(&SetFilename, PropertyHandle_HeightmapFilename) .HintText(LOCTEXT("TargetLayerAssetPath_Hint", "(Please specify a heightmap)")) ] ] + SHorizontalBox::Slot() .AutoWidth() .Padding(1, 0, 0, 0) [ SNew(SButton) .ContentPadding(FMargin(4, 0)) .Text(NSLOCTEXT("UnrealEd", "GenericOpenDialog", "...")) .OnClicked_Static(&OnBrowseFilenameButtonClicked, PropertyHandle_HeightmapFilename) ] ] // Override the ResetToDefault so we can clear the file path and the check box on reset .OverrideResetToDefault(FResetToDefaultOverride::Create( FIsResetToDefaultVisible::CreateLambda([this, PropertyHandle_HeightmapFilename](TSharedPtr<IPropertyHandle> InProperty) { FString FilePathValue; PropertyHandle_HeightmapFilename->GetValue(FilePathValue); FEdModeLandscape* LandscapeEdMode = GetEditorMode(); if (LandscapeEdMode && LandscapeEdMode->UISettings) { // If the checkbox is selected or the file path is set show the reset button return !FilePathValue.IsEmpty() || LandscapeEdMode->UISettings->bHeightmapSelected; } return false; }), FResetToDefaultHandler::CreateLambda([this, PropertyHandle_HeightmapFilename](TSharedPtr<IPropertyHandle> InProperty) { // Reset the file path PropertyHandle_HeightmapFilename->SetValue(FString()); // Reset the selected check box FEdModeLandscape* LandscapeEdMode = GetEditorMode(); if (LandscapeEdMode && LandscapeEdMode->UISettings) { LandscapeEdMode->UISettings->bHeightmapSelected = false; } }) ))
```

<a id="sym-1050132"></a>

## FLandscapeEditorDetailCustomization_ImportExport::CustomizeDetails::__anon5fc3d8f10302::__anon5fc3d8f10402

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_ImportExport.cpp, строка 185 · function

```
FLandscapeEditorDetailCustomization_ImportExport::CustomizeDetails::__anon5fc3d8f10302::__anon5fc3d8f10402(TSharedPtr<IPropertyHandle> InProperty)
```

Лямбда AST · строки 185–197

```
184 Захват лямбды — [this, PropertyHandle_HeightmapFilename]
186 Объявляет — FString FilePathValue;
187 Вызывает PropertyHandle_HeightmapFilename->GetValue(FilePathValue)
189 Объявляет — FEdModeLandscape* LandscapeEdMode = GetEditorMode();
190 Если (LandscapeEdMode && LandscapeEdMode->UISettings)
193   Возвращает !FilePathValue.IsEmpty() || LandscapeEdMode->UISettings->bHeightmapSelected
196 Возвращает false
```

<a id="sym-1050133"></a>

## FLandscapeEditorDetailCustomization_ImportExport::CustomizeDetails::__anon5fc3d8f10302::__anon5fc3d8f10502

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_ImportExport.cpp, строка 199 · function

```
FLandscapeEditorDetailCustomization_ImportExport::CustomizeDetails::__anon5fc3d8f10302::__anon5fc3d8f10502(TSharedPtr<IPropertyHandle> InProperty)
```

Лямбда AST · строки 199–209

```
198 Захват лямбды — [this, PropertyHandle_HeightmapFilename]
201 Вызывает PropertyHandle_HeightmapFilename->SetValue(FString())
204 Объявляет — FEdModeLandscape* LandscapeEdMode = GetEditorMode();
205 Если (LandscapeEdMode && LandscapeEdMode->UISettings)
207   Записывает в LandscapeEdMode->UISettings->bHeightmapSelected значение false
```

<a id="sym-1050134"></a>

## FLandscapeEditorDetailCustomization_ImportExport::CustomizeDetails::__anon5fc3d8f10602

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_ImportExport.cpp, строка 213 · function

```
FLandscapeEditorDetailCustomization_ImportExport::CustomizeDetails::__anon5fc3d8f10602()
```

Лямбда AST · строки 213–213

```
213 Захват лямбды — []
213 Возвращает FLandscapeEditorDetailCustomization_ImportExport::GetImportExportVisibility(false)
```

<a id="sym-1050135"></a>

## FLandscapeEditorDetailCustomization_ImportExport::CustomizeDetails::__anon5fc3d8f10702

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_ImportExport.cpp, строка 214 · function

```
FLandscapeEditorDetailCustomization_ImportExport::CustomizeDetails::__anon5fc3d8f10702()
```

Лямбда AST · строки 214–214

```
214 Захват лямбды — []
214 Возвращает FLandscapeEditorDetailCustomization_ImportExport::GetImportExportVisibility(true)
```

<a id="sym-1050136"></a>

## FLandscapeEditorDetailCustomization_ImportExport::CustomizeDetails::__anon5fc3d8f10802

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_ImportExport.cpp, строка 217 · function

```
FLandscapeEditorDetailCustomization_ImportExport::CustomizeDetails::__anon5fc3d8f10802()
```

Лямбда AST · строки 217–217

```
217 Захват лямбды — []
217 Возвращает FLandscapeEditorDetailCustomization_ImportExport::GetImportExportVisibility(true)
```

<a id="sym-1050137"></a>

## FLandscapeEditorDetailCustomization_ImportExport::CustomizeDetails::__anon5fc3d8f10902

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_ImportExport.cpp, строка 220 · function

```
FLandscapeEditorDetailCustomization_ImportExport::CustomizeDetails::__anon5fc3d8f10902()
```

Лямбда AST · строки 220–220

```
220 Захват лямбды — []
220 Вызывает FLandscapeEditorDetailCustomization_ImportExport::OnImportHeightmapFilenameChanged()
```

<a id="sym-1050138"></a>

## FLandscapeEditorDetailCustomization_ImportExport::CustomizeDetails::__anon5fc3d8f10a02

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_ImportExport.cpp, строка 221 · function

```
FLandscapeEditorDetailCustomization_ImportExport::CustomizeDetails::__anon5fc3d8f10a02()
```

Лямбда AST · строки 221–221

```
221 Захват лямбды — []
221 Возвращает (!GetEditorMode()->UseSingleFileImport()) ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-1050139"></a>

## FLandscapeEditorDetailCustomization_ImportExport::CustomizeDetails::__anon5fc3d8f10b02

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_ImportExport.cpp, строка 230 · function

```
FLandscapeEditorDetailCustomization_ImportExport::CustomizeDetails::__anon5fc3d8f10b02()
```

Лямбда AST · строки 230–230

```
230 Захват лямбды — []
230 Возвращает FLandscapeEditorDetailCustomization_ImportExport::GetImportExportVisibility(true)
```

<a id="sym-1050140"></a>

## FLandscapeEditorDetailCustomization_ImportExport::CustomizeDetails::__anon5fc3d8f10c02

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_ImportExport.cpp, строка 240 · function

```
FLandscapeEditorDetailCustomization_ImportExport::CustomizeDetails::__anon5fc3d8f10c02()
```

Лямбда AST · строки 240–240

```
240 Захват лямбды — []
240 Возвращает IsImporting() ? LOCTEXT("ImportMode", "Import Mode") : LOCTEXT("ExportMode", "Export Mode")
```

<a id="sym-1050141"></a>

## FLandscapeEditorDetailCustomization_ImportExport::CustomizeDetails::__anon5fc3d8f10d02

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_ImportExport.cpp, строка 242 · function

```
FLandscapeEditorDetailCustomization_ImportExport::CustomizeDetails::__anon5fc3d8f10d02()
```

Лямбда AST · строки 242–244

```
242 Захват лямбды — []
242 Возвращает IsImporting() ? LOCTEXT("ImportModeTooltip", "Specifies whether all or only loaded landscape regions should be imported") : LOCTEXT("ExportModeToolTip", "Specifies whether all or only loaded landscape regions should be imported")
```

<a id="sym-1050142"></a>

## FLandscapeEditorDetailCustomization_ImportExport::CustomizeDetails::__anon5fc3d8f10e02

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_ImportExport.cpp, строка 254 · function

```
FLandscapeEditorDetailCustomization_ImportExport::CustomizeDetails::__anon5fc3d8f10e02()
```

Лямбда AST · строки 254–254

```
254 Захват лямбды — []
254 Возвращает FLandscapeEditorDetailCustomization_ImportExport::GetImportExportVisibility(false)
```

<a id="sym-1050143"></a>

## FLandscapeEditorDetailCustomization_ImportExport::CustomizeDetails::__anon5fc3d8f10f02

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_ImportExport.cpp, строка 255 · function

```
FLandscapeEditorDetailCustomization_ImportExport::CustomizeDetails::__anon5fc3d8f10f02()
```

Лямбда AST · строки 255–255

```
255 Захват лямбды — []
255 Возвращает FLandscapeEditorDetailCustomization_ImportExport::GetExportSingleFileIsEnabled()
```

<a id="sym-1050144"></a>

## FLandscapeEditorDetailCustomization_ImportExport::CustomizeDetails::__anon5fc3d8f11002

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_ImportExport.cpp, строка 274 · function

```
FLandscapeEditorDetailCustomization_ImportExport::CustomizeDetails::__anon5fc3d8f11002(ECheckBoxState NewCheckState)
```

Лямбда AST · строки 274–277

```
273 Захват лямбды — [this, PropertyHandle_ExportHeightmapFilename]
275 Вызывает FLandscapeEditorDetailCustomization_ImportExport::OnExportSingleFileCheckStateChanged(NewCheckState)
276 Вызывает FLandscapeEditorDetailCustomization_ImportExport::FormatFilename(PropertyHandle_ExportHeightmapFilename, /*bForExport = */true)
```

<a id="sym-1050145"></a>

## FLandscapeEditorDetailCustomization_ImportExport::CustomizeDetails::__anon5fc3d8f11102

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_ImportExport.cpp, строка 281 · function

```
FLandscapeEditorDetailCustomization_ImportExport::CustomizeDetails::__anon5fc3d8f11102()
```

Лямбда AST · строки 281–283

```
280 Захват лямбды — [this]
282 Возвращает FLandscapeEditorDetailCustomization_ImportExport::GetImportExportVisibility(false)
```

<a id="sym-1050146"></a>

## FLandscapeEditorDetailCustomization_ImportExport::CustomizeDetails::__anon5fc3d8f11202

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_ImportExport.cpp, строка 286 · function

```
FLandscapeEditorDetailCustomization_ImportExport::CustomizeDetails::__anon5fc3d8f11202()
```

Лямбда AST · строки 286–286

```
286 Захват лямбды — []
286 Возвращает FLandscapeEditorDetailCustomization_ImportExport::GetImportExportVisibility(true)
```

<a id="sym-1050147"></a>

## FLandscapeEditorDetailCustomization_ImportExport::GetExportSingleFileIsEnabled

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_ImportExport.cpp, строка 343 · function

```
END_SLATE_FUNCTION_BUILD_OPTIMIZATION bool FLandscapeEditorDetailCustomization_ImportExport::GetExportSingleFileIsEnabled()
```

AST · строки 343–348

```
345 Объявляет — FEdModeLandscape* LandscapeEdMode = GetEditorMode();
347 Возвращает LandscapeEdMode && !LandscapeEdMode->UseSingleFileImport()
```

<a id="sym-1050148"></a>

## FLandscapeEditorDetailCustomization_ImportExport::GetExportSingleFileCheckState

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_ImportExport.cpp, строка 350 · function

```
ECheckBoxState FLandscapeEditorDetailCustomization_ImportExport::GetExportSingleFileCheckState()
```

AST · строки 350–354

```
352 Объявляет — FEdModeLandscape* LandscapeEdMode = GetEditorMode();
353 Возвращает (LandscapeEdMode && (LandscapeEdMode->UseSingleFileImport() || (LandscapeEdMode->UISettings && LandscapeEdMode->UISettings->bExportSingleFile))) ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-1050149"></a>

## FLandscapeEditorDetailCustomization_ImportExport::OnExportSingleFileCheckStateChanged

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_ImportExport.cpp, строка 356 · function

```
void FLandscapeEditorDetailCustomization_ImportExport::OnExportSingleFileCheckStateChanged(ECheckBoxState NewCheckState)
```

AST · строки 356–366

```
358 Объявляет — FEdModeLandscape* LandscapeEdMode = GetEditorMode();
359 Если (LandscapeEdMode && LandscapeEdMode->UISettings)
361   Если (NewCheckState != ECheckBoxState::Undetermined)
363     Записывает в LandscapeEdMode->UISettings->bExportSingleFile значение (NewCheckState == ECheckBoxState::Checked)
```

<a id="sym-1050150"></a>

## FLandscapeEditorDetailCustomization_ImportExport::GetImportExportVisibility

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_ImportExport.cpp, строка 368 · function

```
EVisibility FLandscapeEditorDetailCustomization_ImportExport::GetImportExportVisibility(bool bImport)
```

AST · строки 368–371

```
370 Возвращает IsImporting() == bImport ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-1050151"></a>

## FLandscapeEditorDetailCustomization_ImportExport::IsHeightmapEnabled

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_ImportExport.cpp, строка 373 · function

```
bool FLandscapeEditorDetailCustomization_ImportExport::IsHeightmapEnabled()
```

AST · строки 373–382

```
375 Объявляет — FEdModeLandscape* LandscapeEdMode = GetEditorMode();
376 Если (LandscapeEdMode && LandscapeEdMode->UISettings)
378   Возвращает LandscapeEdMode->UISettings->bHeightmapSelected
381 Возвращает false
```

<a id="sym-1050152"></a>

## FLandscapeEditorDetailCustomization_ImportExport::GetHeightmapSelectedCheckState

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_ImportExport.cpp, строка 384 · function

```
ECheckBoxState FLandscapeEditorDetailCustomization_ImportExport::GetHeightmapSelectedCheckState()
```

AST · строки 384–387

```
386 Возвращает IsHeightmapEnabled() ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-1050153"></a>

## FLandscapeEditorDetailCustomization_ImportExport::OnHeightmapSelectedCheckStateChanged

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_ImportExport.cpp, строка 389 · function

```
void FLandscapeEditorDetailCustomization_ImportExport::OnHeightmapSelectedCheckStateChanged(ECheckBoxState NewCheckedState)
```

AST · строки 389–399

```
391 Объявляет — FEdModeLandscape* LandscapeEdMode = GetEditorMode();
392 Если (LandscapeEdMode && LandscapeEdMode->UISettings)
394   Если (NewCheckedState != ECheckBoxState::Undetermined)
396     Записывает в LandscapeEdMode->UISettings->bHeightmapSelected значение (NewCheckedState == ECheckBoxState::Checked)
```

<a id="sym-1050154"></a>

## FLandscapeEditorDetailCustomization_ImportExport::ModeIsChecked

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_ImportExport.cpp, строка 401 · function

```
ECheckBoxState FLandscapeEditorDetailCustomization_ImportExport::ModeIsChecked(EImportExportMode Value)
```

AST · строки 401–405

```
403 Объявляет — FEdModeLandscape* LandscapeEdMode = GetEditorMode();
404 Возвращает (LandscapeEdMode && (LandscapeEdMode->ImportExportMode == Value)) ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-1050155"></a>

## FLandscapeEditorDetailCustomization_ImportExport::OnModeChanged

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_ImportExport.cpp, строка 407 · function

```
void FLandscapeEditorDetailCustomization_ImportExport::OnModeChanged(ECheckBoxState NewCheckedState,EImportExportMode Value)
```

AST · строки 407–432

```
409 Если (NewCheckedState == ECheckBoxState::Checked)
411   Объявляет — FEdModeLandscape* LandscapeEdMode = GetEditorMode();
412   Если (!LandscapeEdMode)
414     Завершает вызов без значения
417   Записывает в LandscapeEdMode->ImportExportMode значение Value
419   Если (Value == EImportExportMode::Import)
421     Если (ULandscapeInfo* LandscapeInfo = LandscapeEdMode->CurrentToolTarget.LandscapeInfo.Get())
423       Объявляет — FVector LocalPosition(LandscapeEdMode->UISettings->ImportLandscape_GizmoLocalPosition.X, LandscapeEdMode->UISettings->ImportLandscape_GizmoLocalPosition.Y, 0.0f);
424       Объявляет — FVector GizmoPosition = LandscapeInfo->GetLandscapeProxy()->LandscapeActorToWorld().TransformPosition(LocalPosition);
425       Если (ALandscapeGizmoActiveActor* GizmoActor = LandscapeEdMode->UISettings->CurrentGizmoActor.Get())
427         Вызывает GizmoActor->SetActorLocation(GizmoPosition)
```

<a id="sym-1050156"></a>

## FLandscapeEditorDetailCustomization_ImportExport::GetImportResultErrorVisibility

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_ImportExport.cpp, строка 434 · function

```
EVisibility FLandscapeEditorDetailCustomization_ImportExport::GetImportResultErrorVisibility(TSharedRef<IPropertyHandle> PropertyHandle_Result)
```

AST · строки 434–461

```
437 Если (!IsImporting())
439   Возвращает EVisibility::Collapsed
442 Объявляет — ELandscapeImportResult ImportResult;
443 Объявляет — FPropertyAccess::Result Result = PropertyHandle_Result->GetValue((uint8&)ImportResult);
445 Если (Result == FPropertyAccess::Fail)
447   Возвращает EVisibility::Collapsed
450 Если (Result == FPropertyAccess::MultipleValues)
452   Возвращает EVisibility::Visible
455 Если (ImportResult != ELandscapeImportResult::Success)
457   Возвращает EVisibility::Visible
460 Возвращает EVisibility::Collapsed
```

<a id="sym-1050157"></a>

## FLandscapeEditorDetailCustomization_ImportExport::GetImportResultErrorColor

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_ImportExport.cpp, строка 463 · function

```
FSlateColor FLandscapeEditorDetailCustomization_ImportExport::GetImportResultErrorColor(TSharedRef<IPropertyHandle> PropertyHandle_Result)
```

AST · строки 463–486

```
465 Объявляет — ELandscapeImportResult ImportResult;
466 Объявляет — FPropertyAccess::Result Result = PropertyHandle_Result->GetValue((uint8&)ImportResult);
468 Если (Result == FPropertyAccess::Fail || Result == FPropertyAccess::MultipleValues)
471   Возвращает FCoreStyle::Get().GetColor("ErrorReporting.BackgroundColor")
474 Выбор ветви — switch (ImportResult)
476   Ветка ELandscapeImportResult::Success
477     Возвращает FCoreStyle::Get().GetColor("InfoReporting.BackgroundColor")
478   Ветка ELandscapeImportResult::Warning
479     Возвращает FCoreStyle::Get().GetColor("ErrorReporting.WarningBackgroundColor")
480   Ветка ELandscapeImportResult::Error
481     Возвращает FCoreStyle::Get().GetColor("ErrorReporting.BackgroundColor")
482   Ветка default
483     Вызывает check(0)
484     Возвращает FSlateColor()
```

<a id="sym-1050158"></a>

## FLandscapeEditorDetailCustomization_ImportExport::SetFilename

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_ImportExport.cpp, строка 488 · function

```
void FLandscapeEditorDetailCustomization_ImportExport::SetFilename(const FText & NewValue,ETextCommit::Type CommitInfo,TSharedRef<IPropertyHandle> PropertyHandle_Filename)
```

AST · строки 488–492

```
490 Объявляет — FString Filename = NewValue.ToString();
491 Вызывает PropertyHandle_Filename->SetValue(Filename)
```

<a id="sym-1050159"></a>

## FLandscapeEditorDetailCustomization_ImportExport::OnBrowseFilenameButtonClicked

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_ImportExport.cpp, строка 494 · function

```
FReply FLandscapeEditorDetailCustomization_ImportExport::OnBrowseFilenameButtonClicked(TSharedRef<IPropertyHandle> PropertyHandle_Filename)
```

AST · строки 494–520

```
496 Объявляет — FEdModeLandscape* LandscapeEdMode = GetEditorMode();
497 Если (!LandscapeEdMode)
499   Возвращает FReply::Handled()
502 Объявляет — ILandscapeEditorModule& LandscapeEditorModule = FModuleManager::GetModuleChecked<ILandscapeEditorModule>("LandscapeEditor");
503 Объявляет — const bool bIsImporting = IsImporting();
504 Объявляет — const FString DialogType = bIsImporting ? LandscapeEditorModule.GetHeightmapImportDialogTypeString() : LandscapeEditorModule.GetHeightmapExportDialogTypeString();
505 Объявляет — const FString DialogTitle = bIsImporting ? LOCTEXT("ImportHeightmap", "Import Heightmap").ToString() : LOCTEXT("ExportHeightmap", "Export Heightmap").ToString();
507 Объявляет — TOptional<FString> OptionalFilename = LandscapeEditorUtils::GetImportExportFilename(DialogTitle, LandscapeEdMode->UISettings->LastImportPath, DialogType, bIsImporting);
509 Если (OptionalFilename.IsSet() && !OptionalFilename->IsEmpty())
511   Объявляет — const FString& Filename = OptionalFilename.GetValue();
513   Если (PropertyHandle_Filename->SetValue(Filename) == FPropertyAccess::Success)
515     Записывает в LandscapeEdMode->UISettings->LastImportPath значение FPaths::GetPath(Filename)
519 Возвращает FReply::Handled()
```

<a id="sym-1050160"></a>

## FLandscapeEditorDetailCustomization_ImportExport::OnImportHeightmapFilenameChanged

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_ImportExport.cpp, строка 522 · function

```
void FLandscapeEditorDetailCustomization_ImportExport::OnImportHeightmapFilenameChanged()
```

AST · строки 522–528

```
524 Если (FEdModeLandscape* LandscapeEdMode = GetEditorMode())
526   Вызывает LandscapeEdMode->UISettings->OnImportHeightmapFilenameChanged()
```

<a id="sym-1050161"></a>

## FLandscapeEditorDetailCustomization_ImportExport::FormatFilename

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_ImportExport.cpp, строка 530 · function

```
void FLandscapeEditorDetailCustomization_ImportExport::FormatFilename(TSharedRef<IPropertyHandle> PropertyHandle_Filename,bool bForExport)
```

AST · строки 530–548

```
532 Объявляет — FEdModeLandscape* LandscapeEdMode = GetEditorMode();
534 Если (LandscapeEdMode && !LandscapeEdMode->UseSingleFileImport() && (!bForExport || !LandscapeEdMode->UISettings->bExportSingleFile))
537   Объявляет — FString FilePath;
538   Если (PropertyHandle_Filename->GetValue(FilePath) == FPropertyAccess::Success)
540     Объявляет — FIntPoint OutCoord;
541     Объявляет — FString OutBaseFilePattern;
542     Если (FLandscapeImportHelper::ExtractCoordinates(FPaths::GetBaseFilename(FilePath), OutCoord, OutBaseFilePattern))
544       Вызывает PropertyHandle_Filename->SetValue(FString::Format(TEXT("{0}/{1}{2}"), { FPaths::GetPath(FilePath), OutBaseFilePattern, FPaths::GetExtension(FilePath, true) }))
```

<a id="sym-1050162"></a>

## FLandscapeEditorDetailCustomization_ImportExport::IsImporting

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_ImportExport.cpp, строка 550 · function

```
bool FLandscapeEditorDetailCustomization_ImportExport::IsImporting()
```

AST · строки 550–554

```
552 Объявляет — FEdModeLandscape* LandscapeEdMode = GetEditorMode();
553 Возвращает LandscapeEdMode && (LandscapeEdMode->ImportExportMode == EImportExportMode::Import)
```

<a id="sym-1050163"></a>

## FLandscapeEditorDetailCustomization_ImportExport::GetImportExportButtonText

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_ImportExport.cpp, строка 556 · function

```
FText FLandscapeEditorDetailCustomization_ImportExport::GetImportExportButtonText()
```

AST · строки 556–564

```
558 Если (IsImporting())
560   Возвращает LOCTEXT("Import", "Import")
563 Возвращает LOCTEXT("Export", "Export")
```

<a id="sym-1050164"></a>

## FLandscapeEditorDetailCustomization_ImportExport::OnImportExportButtonClicked

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_ImportExport.cpp, строка 566 · function

```
FReply FLandscapeEditorDetailCustomization_ImportExport::OnImportExportButtonClicked()
```

AST · строки 566–802

```
568 Объявляет — FEdModeLandscape* LandscapeEdMode = GetEditorMode();
569 Если (!LandscapeEdMode)
571   Возвращает FReply::Handled()
574 Объявляет — UWorld* World = LandscapeEdMode->GetWorld();
576 Если (ULandscapeInfo* LandscapeInfo = LandscapeEdMode->CurrentToolTarget.LandscapeInfo.Get())
578   Объявляет — FIntRect LandscapeExtent = LandscapeInfo->GetCompleteLandscapeExtent();
579   Обновляет LandscapeExtent.Max.X операцией += с 1
580   Обновляет LandscapeExtent.Max.Y операцией += с 1
582   Если (IsImporting())
584     Если (LandscapeEdMode->UISettings->CurrentGizmoActor.IsValid())
586       Объявляет — FGuid CurrentLayerGuid = LandscapeEdMode->GetCurrentLayerGuid();
588       Объявляет — const ELandscapeLayerPaintingRestriction PaintRestriction = ELandscapeLayerPaintingRestriction::None;
590       Объявляет — ELandscapeImportTransformType TransformType = LandscapeEdMode->UISettings->ImportType;
592       Объявляет — FVector LocalGizmoPosition = LandscapeInfo->GetLandscapeProxy()->LandscapeActorToWorld().InverseTransformPosition(LandscapeEdMode->UISettings->CurrentGizmoActor->GetActorLocation());
593       Объявляет — FIntPoint LocalGizmoPoint = FIntPoint(FMath::FloorToInt32(LocalGizmoPosition.X), FMath::FloorToInt32(LocalGizmoPosition.Y));
596       Записывает в LandscapeEdMode->UISettings->ImportLandscape_GizmoLocalPosition значение LocalGizmoPoint
598       Объявляет — FIntRect ImportRegion = LandscapeExtent;
599       Объявляет — FIntPoint ImportOffset(0, 0);
600       Если (TransformType == ELandscapeImportTransformType::ExpandOffset)
602         Записывает в ImportOffset значение LocalGizmoPoint - FIntPoint(LandscapeExtent.Min.X, LandscapeExtent.Min.Y)
604       Иначе
604         Если (TransformType == ELandscapeImportTransformType::None || TransformType == ELandscapeImportTransformType::Subregion)
609           Записывает в ImportOffset значение { LocalGizmoPoint.X, LocalGizmoPoint.Y }
613       Вызывает check(LandscapeEdMode->UISettings->ImportLandscape_HeightmapImportResult != ELandscapeImportResult::Error)
614       Объявляет — const bool bIsWorldPartition = LandscapeEdMode->GetWorld()->GetSubsystem<ULandscapeSubsystem>()->IsGridBased();
616       Если (bIsWorldPartition && LandscapeEdMode->UISettings->ImportExportMode != ELandscapeImportExportMode::LoadedOnly && LandscapeRegionUtils::NumLandscapeRegions(LandscapeInfo) > 0)
618         Объявляет — TArray<ALocationVolume*> LandscapeRegions;
619         Объявляет — TArray<AActor*> Children;
620         Вызывает LandscapeInfo->LandscapeActor->GetAttachedActors(Children)
621         Перебор — for (AActor* Child : Children)
623           Если (Child->IsA<ALocationVolume>())
625             Вызывает LandscapeRegions.Add(Cast<ALocationVolume>(Child))
629         Объявляет — int32 NumRegions = LandscapeRegions.Num();
631         Объявляет — FScopedSlowTask Progress(static_cast<float>(NumRegions), LOCTEXT("ImportingLandscapeRegions", "Importing Landscape Regions"));
632         Вызывает Progress.MakeDialog(/*bShowCancelButton = */ true)
634         Объявляет — auto RegionImporter = [&Progress, LandscapeInfo, CurrentLayerGuid, LandscapeEdMode, ImportRegion, TransformType, ImportOffset, PaintRestriction](const FBox& RegionBounds, const TArray<ALandscapeProxy*>& Proxies) { // todo need a better way of working out the landscape bounds of the StreamingProxies in this region. // What if some of the landscape is loaded? FIntRect LandscapeLoadedExtent; LandscapeInfo->GetLandscapeExtent(LandscapeLoadedExtent); LandscapeLoadedExtent.Max.X += 1; LandscapeLoadedExtent.Max.Y += 1; Progress.EnterProgressFrame(1.0f, LOCTEXT("ImportingLandscapeRegions", "Importing Landscape Regions")); if (LandscapeEdMode->UISettings->bHeightmapSelected) { LandscapeEdMode->ImportHeightData(LandscapeInfo, CurrentLayerGuid, LandscapeEdMode->UISettings->ImportLandscape_HeightmapFilename, LandscapeLoadedExtent, TransformType, ImportOffset, PaintRestriction, LandscapeEdMode->UISettings->bFlipYAxis); } for (const FLandscapeImportLayer& ImportLayer : LandscapeEdMode->UISettings->ImportLandscape_Layers) { if (ImportLayer.bSelected) { check(ImportLayer.ImportResult != ELandscapeImportResult::Error); LandscapeEdMode->ImportWeightData(LandscapeInfo, CurrentLayerGuid, ImportLayer.LayerInfo, ImportLayer.SourceFilePath, LandscapeLoadedExtent, TransformType, ImportOffset, PaintRestriction, LandscapeEdMode->UISettings->bFlipYAxis); } } return !Progress.ShouldCancel(); };
662         Вызывает LandscapeRegionUtils::ForEachRegion_LoadProcessUnload(LandscapeInfo, World, RegionImporter)
664         Объявляет — FLandscapeImageFileCache& LandscapeImageFileCache = FModuleManager::GetModuleChecked<ILandscapeEditorModule>("LandscapeEditor").GetImageFileCache();
665         Вызывает LandscapeImageFileCache.Clear()
667       Иначе
669         Объявляет — FScopedSlowTask Progress(static_cast<float>(1 + LandscapeEdMode->UISettings->ImportLandscape_Layers.Num()), LOCTEXT("ImportingLandscape", "Importing Landscape"));
670         Вызывает Progress.MakeDialog(/*bShowCancelButton = */ true)
672         Если (LandscapeEdMode->UISettings->bHeightmapSelected)
674           Вызывает Progress.EnterProgressFrame(1.0f, LOCTEXT("ImportingLandscapeHeight", "Importing Landscape Height"))
675           Вызывает LandscapeEdMode->ImportHeightData(LandscapeInfo, CurrentLayerGuid, LandscapeEdMode->UISettings->ImportLandscape_HeightmapFilename, ImportRegion, TransformType, ImportOffset, PaintRestriction, LandscapeEdMode->UISettings->bFlipYAxis)
678         Перебор — for (const FLandscapeImportLayer& ImportLayer : LandscapeEdMode->UISettings->ImportLandscape_Layers)
680           Если (Progress.ShouldCancel())
682             Переходит к следующей итерации — continue;
685           Если (ImportLayer.bSelected)
687             Вызывает Progress.EnterProgressFrame(1.0f, LOCTEXT("ImportingLandscapeWeight", "Importing Landscape Weight"))
688             Вызывает check(ImportLayer.ImportResult != ELandscapeImportResult::Error)
689             Вызывает LandscapeEdMode->ImportWeightData(LandscapeInfo, CurrentLayerGuid, ImportLayer.LayerInfo, ImportLayer.SourceFilePath, ImportRegion, TransformType, ImportOffset, PaintRestriction, LandscapeEdMode->UISettings->bFlipYAxis)
693         Вызывает LandscapeInfo->ForceLayersFullUpdate()
697   Иначе
699     Объявляет — auto BuildExportFileName = [](const FString& Filename, const FIntPoint& FileOffset, bool bUseOffset) { if (bUseOffset) { FString Extension = FPaths::GetExtension(Filename, true); FString BaseFilename = FPaths::GetBaseFilename(Filename, false); return FString::Format(TEXT("{0}_x{1}_y{2}{3}"), { BaseFilename, FString::FromInt(FileOffset.X), FString::FromInt(FileOffset.Y), Extension }); } return Filename; };
711     Объявляет — auto PerformExport = [BuildExportFileName](ULandscapeEditorObject* InLandscapeEditorSettings, ULandscapeInfo* InLandscapeInfo, const FIntRect& InExportRegion, const FIntPoint& InFileOffset, bool bInUseOffset) { if (InLandscapeEditorSettings->bHeightmapSelected) { FString ExportFilename = BuildExportFileName(InLandscapeEditorSettings->HeightmapExportFilename, InFileOffset, bInUseOffset); InLandscapeInfo->ExportHeightmap(ExportFilename, InExportRegion); } for (const FLandscapeImportLayer& ImportLayer : InLandscapeEditorSettings->ImportLandscape_Layers) { if (ImportLayer.bSelected) { FString ExportFilename = BuildExportFileName(ImportLayer.ExportFilePath, InFileOffset, bInUseOffset); InLandscapeInfo->ExportLayer(ImportLayer.LayerInfo, ExportFilename, InExportRegion); } } };
729     Объявляет — FScopedSetLandscapeEditingLayer Scope(LandscapeInfo->LandscapeActor.Get(), LandscapeEdMode->UISettings->bExportEditLayer ? LandscapeEdMode->GetCurrentLayerGuid() : FGuid());
731     Объявляет — ALandscape* Landscape = LandscapeInfo->LandscapeActor.Get();
732     Вызывает check(Landscape)
733     Если (LandscapeEdMode->UseSingleFileImport() || LandscapeEdMode->UISettings->bExportSingleFile)
736       Объявляет — FIntRect ExportRegion;
737       Если (LandscapeInfo->GetLandscapeExtent(ExportRegion))
739         Вызывает PerformExport(LandscapeEdMode->UISettings, LandscapeInfo, ExportRegion, FIntPoint(), /*bInUseOffset = */false)
742     Иначе
744       Объявляет — FScopedSlowTask Progress(0, LOCTEXT("ExportingLandscapeRegions", "Exporting Landscape Regions"));
745       Вызывает Progress.MakeDialog(/*bShowCancelButton = */ true)
747       Объявляет — auto Exporter = [&Progress, LandscapeInfo, Landscape, LandscapeEdMode, LandscapeExtent, PerformExport, World](const FBox& RegionBounds, const TArray<ALandscapeProxy*>& Proxies) { Progress.EnterProgressFrame(0.0f, LOCTEXT("ExportingLandscapeRegions", "Exporting Landscape Regions")); for (ALandscapeProxy* LandscapeProxy : Proxies) { FIntRect ExportRegion; if (LandscapeInfo->GetLandscapeExtent(LandscapeProxy, ExportRegion)) { const int32 YCoord = LandscapeEdMode->UISettings->bFlipYAxis ? LandscapeExtent.Max.Y - ExportRegion.Max.Y : ExportRegion.Min.Y - LandscapeExtent.Min.Y; FIntPoint FileOffset = FIntPoint((ExportRegion.Min.X - LandscapeExtent.Min.X) / Landscape->GetGridSize(), YCoord / Landscape->GetGridSize()); // Remove the shared line/column that this proxy has with its neighbors because it // will be included by the neighbor or lost if there is none (that could become an option to avoid that loss) ExportRegion.Max.X -= 1; ExportRegion.Max.Y -= 1; PerformExport(LandscapeEdMode->UISettings, LandscapeInfo, ExportRegion, FileOffset, /*bInUseOffset = */true); } } return !Progress.ShouldCancel(); };
772       Вызывает LandscapeRegionUtils::ForEachRegion_LoadProcessUnload(LandscapeInfo, World, Exporter)
776       Вызывает LandscapeInfo->ForEachLandscapeProxy([LandscapeInfo, Landscape, LandscapeEdMode, LandscapeExtent, BuildExportFileName, PerformExport](ALandscapeProxy* LandscapeProxy) { FIntRect ExportRegion; if (LandscapeInfo->GetLandscapeExtent(LandscapeProxy, ExportRegion)) { const int32 YCoord = LandscapeEdMode->UISettings->bFlipYAxis ? LandscapeExtent.Max.Y - ExportRegion.Max.Y : ExportRegion.Min.Y - LandscapeExtent.Min.Y; FIntPoint FileOffset = FIntPoint((ExportRegion.Min.X - LandscapeExtent.Min.X) / Landscape->GetGridSize(), YCoord / Landscape->GetGridSize()); // Remove the shared line/column that this proxy has with its neighbors because it // will be included by the neighbor or lost if there is none (that could become an option to avoid that loss) ExportRegion.Max.X -= 1; ExportRegion.Max.Y -= 1; PerformExport(LandscapeEdMode->UISettings, LandscapeInfo, ExportRegion, FileOffset, /*bInUseOffset = */true); } return true; })
797     Записывает в LandscapeEdMode->UISettings->ImportLandscape_GizmoLocalPosition значение LandscapeExtent.Min
801 Возвращает FReply::Handled()
```

<a id="sym-1050165"></a>

## FLandscapeEditorDetailCustomization_ImportExport::OnImportExportButtonClicked::__anon5fc3d8f11302

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_ImportExport.cpp, строка 635 · function

```
FLandscapeEditorDetailCustomization_ImportExport::OnImportExportButtonClicked::__anon5fc3d8f11302(const FBox& RegionBounds, const TArray<ALandscapeProxy*>& Proxies)
```

Лямбда AST · строки 635–660

```
634 Захват лямбды — [&Progress, LandscapeInfo, CurrentLayerGuid, LandscapeEdMode, ImportRegion, TransformType, ImportOffset, PaintRestriction]
638 Объявляет — FIntRect LandscapeLoadedExtent;
639 Вызывает LandscapeInfo->GetLandscapeExtent(LandscapeLoadedExtent)
640 Обновляет LandscapeLoadedExtent.Max.X операцией += с 1
641 Обновляет LandscapeLoadedExtent.Max.Y операцией += с 1
643 Вызывает Progress.EnterProgressFrame(1.0f, LOCTEXT("ImportingLandscapeRegions", "Importing Landscape Regions"))
645 Если (LandscapeEdMode->UISettings->bHeightmapSelected)
647   Вызывает LandscapeEdMode->ImportHeightData(LandscapeInfo, CurrentLayerGuid, LandscapeEdMode->UISettings->ImportLandscape_HeightmapFilename, LandscapeLoadedExtent, TransformType, ImportOffset, PaintRestriction, LandscapeEdMode->UISettings->bFlipYAxis)
650 Перебор — for (const FLandscapeImportLayer& ImportLayer : LandscapeEdMode->UISettings->ImportLandscape_Layers)
652   Если (ImportLayer.bSelected)
654     Вызывает check(ImportLayer.ImportResult != ELandscapeImportResult::Error)
655     Вызывает LandscapeEdMode->ImportWeightData(LandscapeInfo, CurrentLayerGuid, ImportLayer.LayerInfo, ImportLayer.SourceFilePath, LandscapeLoadedExtent, TransformType, ImportOffset, PaintRestriction, LandscapeEdMode->UISettings->bFlipYAxis)
659 Возвращает !Progress.ShouldCancel()
```

<a id="sym-1050166"></a>

## FLandscapeEditorDetailCustomization_ImportExport::OnImportExportButtonClicked::__anon5fc3d8f11402

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_ImportExport.cpp, строка 700 · function

```
FLandscapeEditorDetailCustomization_ImportExport::OnImportExportButtonClicked::__anon5fc3d8f11402(const FString& Filename, const FIntPoint& FileOffset, bool bUseOffset)
```

Лямбда AST · строки 700–709

```
699 Захват лямбды — []
701 Если (bUseOffset)
703   Объявляет — FString Extension = FPaths::GetExtension(Filename, true);
704   Объявляет — FString BaseFilename = FPaths::GetBaseFilename(Filename, false);
705   Возвращает FString::Format(TEXT("{0}_x{1}_y{2}{3}"), { BaseFilename, FString::FromInt(FileOffset.X), FString::FromInt(FileOffset.Y), Extension })
708 Возвращает Filename
```

<a id="sym-1050167"></a>

## FLandscapeEditorDetailCustomization_ImportExport::OnImportExportButtonClicked::__anon5fc3d8f11502

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_ImportExport.cpp, строка 712 · function

```
FLandscapeEditorDetailCustomization_ImportExport::OnImportExportButtonClicked::__anon5fc3d8f11502(ULandscapeEditorObject* InLandscapeEditorSettings, ULandscapeInfo* InLandscapeInfo, const FIntRect& InExportRegion, const FIntPoint& InFileOffset, bool bInUseOffset)
```

Лямбда AST · строки 712–727

```
711 Захват лямбды — [BuildExportFileName]
713 Если (InLandscapeEditorSettings->bHeightmapSelected)
715   Объявляет — FString ExportFilename = BuildExportFileName(InLandscapeEditorSettings->HeightmapExportFilename, InFileOffset, bInUseOffset);
716   Вызывает InLandscapeInfo->ExportHeightmap(ExportFilename, InExportRegion)
719 Перебор — for (const FLandscapeImportLayer& ImportLayer : InLandscapeEditorSettings->ImportLandscape_Layers)
721   Если (ImportLayer.bSelected)
723     Объявляет — FString ExportFilename = BuildExportFileName(ImportLayer.ExportFilePath, InFileOffset, bInUseOffset);
724     Вызывает InLandscapeInfo->ExportLayer(ImportLayer.LayerInfo, ExportFilename, InExportRegion)
```

<a id="sym-1050168"></a>

## FLandscapeEditorDetailCustomization_ImportExport::OnImportExportButtonClicked::__anon5fc3d8f11602

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_ImportExport.cpp, строка 748 · function

```
FLandscapeEditorDetailCustomization_ImportExport::OnImportExportButtonClicked::__anon5fc3d8f11602(const FBox& RegionBounds, const TArray<ALandscapeProxy*>& Proxies)
```

Лямбда AST · строки 748–770

```
747 Захват лямбды — [&Progress, LandscapeInfo, Landscape, LandscapeEdMode, LandscapeExtent, PerformExport, World]
749 Вызывает Progress.EnterProgressFrame(0.0f, LOCTEXT("ExportingLandscapeRegions", "Exporting Landscape Regions"))
750 Перебор — for (ALandscapeProxy* LandscapeProxy : Proxies)
752   Объявляет — FIntRect ExportRegion;
754   Если (LandscapeInfo->GetLandscapeExtent(LandscapeProxy, ExportRegion))
756     Объявляет — const int32 YCoord = LandscapeEdMode->UISettings->bFlipYAxis ? LandscapeExtent.Max.Y - ExportRegion.Max.Y : ExportRegion.Min.Y - LandscapeExtent.Min.Y;
757     Объявляет — FIntPoint FileOffset = FIntPoint((ExportRegion.Min.X - LandscapeExtent.Min.X) / Landscape->GetGridSize(), YCoord / Landscape->GetGridSize());
762     Обновляет ExportRegion.Max.X операцией -= с 1
763     Обновляет ExportRegion.Max.Y операцией -= с 1
765     Вызывает PerformExport(LandscapeEdMode->UISettings, LandscapeInfo, ExportRegion, FileOffset, /*bInUseOffset = */true)
768 Возвращает !Progress.ShouldCancel()
```

<a id="sym-1050169"></a>

## FLandscapeEditorDetailCustomization_ImportExport::OnImportExportButtonClicked::__anon5fc3d8f11702

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_ImportExport.cpp, строка 777 · function

```
FLandscapeEditorDetailCustomization_ImportExport::OnImportExportButtonClicked::__anon5fc3d8f11702(ALandscapeProxy* LandscapeProxy)
```

Лямбда AST · строки 777–793

```
776 Захват лямбды — [LandscapeInfo, Landscape, LandscapeEdMode, LandscapeExtent, BuildExportFileName, PerformExport]
778 Объявляет — FIntRect ExportRegion;
779 Если (LandscapeInfo->GetLandscapeExtent(LandscapeProxy, ExportRegion))
781   Объявляет — const int32 YCoord = LandscapeEdMode->UISettings->bFlipYAxis ? LandscapeExtent.Max.Y - ExportRegion.Max.Y : ExportRegion.Min.Y - LandscapeExtent.Min.Y;
782   Объявляет — FIntPoint FileOffset = FIntPoint((ExportRegion.Min.X - LandscapeExtent.Min.X) / Landscape->GetGridSize(), YCoord / Landscape->GetGridSize());
787   Обновляет ExportRegion.Max.X операцией -= с 1
788   Обновляет ExportRegion.Max.Y операцией -= с 1
790   Вызывает PerformExport(LandscapeEdMode->UISettings, LandscapeInfo, ExportRegion, FileOffset, /*bInUseOffset = */true)
792 Возвращает true
```

<a id="sym-1050170"></a>

## FLandscapeEditorDetailCustomization_ImportExport::GetImportExportButtonIsEnabled

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_ImportExport.cpp, строка 804 · function

```
bool FLandscapeEditorDetailCustomization_ImportExport::GetImportExportButtonIsEnabled()
```

AST · строки 804–856

```
806 Объявляет — FEdModeLandscape* LandscapeEdMode = GetEditorMode();
807 Если (!LandscapeEdMode)
809   Возвращает false
812 Объявляет — bool bHasOneSelection = false;
813 Если (LandscapeEdMode->UISettings->bHeightmapSelected)
815   Записывает в bHasOneSelection значение true
816   Если (IsImporting())
818     Если (LandscapeEdMode->UISettings->ImportLandscape_HeightmapImportResult == ELandscapeImportResult::Error || LandscapeEdMode->UISettings->ImportLandscape_HeightmapFilename.IsEmpty())
820       Возвращает false
823   Иначе
825     Если (LandscapeEdMode->UISettings->HeightmapExportFilename.IsEmpty())
827       Возвращает false
832 Перебор — for (const FLandscapeImportLayer& ImportLayer : LandscapeEdMode->UISettings->ImportLandscape_Layers)
834   Если (ImportLayer.bSelected)
836     Записывает в bHasOneSelection значение true
838     Если (IsImporting())
840       Если (ImportLayer.ImportResult == ELandscapeImportResult::Error || ImportLayer.SourceFilePath.IsEmpty())
842         Возвращает false
845     Иначе
847       Если (ImportLayer.ExportFilePath.IsEmpty())
849         Возвращает false
855 Возвращает bHasOneSelection && LandscapeEdMode->IsLandscapeResolutionCompliant()
```

<a id="sym-1050171"></a>

## FLandscapeEditorDetailCustomization_ImportExport::GetImportingVisibility

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_ImportExport.cpp, строка 858 · function

```
EVisibility FLandscapeEditorDetailCustomization_ImportExport::GetImportingVisibility() const
```

AST · строки 858–861

```
860 Возвращает IsImporting() ? EVisibility::Visible : EVisibility::Hidden
```

<a id="sym-1050172"></a>

## FLandscapeEditorDetailCustomization_ImportExport::GetImportExportLandscapeErrorVisibility

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_ImportExport.cpp, строка 863 · function

```
EVisibility FLandscapeEditorDetailCustomization_ImportExport::GetImportExportLandscapeErrorVisibility() const
```

AST · строки 863–873

```
865 Объявляет — FEdModeLandscape* EdMode = GetEditorMode();
867 Если (EdMode != nullptr)
869   Возвращает EdMode->IsLandscapeResolutionCompliant() ? EVisibility::Hidden : EVisibility::Visible
872 Возвращает EVisibility::Hidden
```

<a id="sym-1050173"></a>

## FLandscapeEditorDetailCustomization_ImportExport::GetImportExportLandscapeErrorText

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_ImportExport.cpp, строка 875 · function

```
FText FLandscapeEditorDetailCustomization_ImportExport::GetImportExportLandscapeErrorText() const
```

AST · строки 875–885

```
877 Объявляет — FEdModeLandscape* EdMode = GetEditorMode();
879 Если (EdMode != nullptr)
881   Возвращает EdMode->GetLandscapeResolutionErrorText()
884 Возвращает FText::GetEmpty()
```

<a id="sym-1050174"></a>

## FLandscapeEditorDetailCustomization_ImportExport::GetImportLandscapeResolutionMenu

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_ImportExport.cpp, строка 887 · function

```
TSharedRef<SWidget> FLandscapeEditorDetailCustomization_ImportExport::GetImportLandscapeResolutionMenu()
```

AST · строки 887–904

```
889 Объявляет — FEdModeLandscape* LandscapeEdMode = GetEditorMode();
891 Объявляет — FMenuBuilder MenuBuilder(true, nullptr);
892 Если (LandscapeEdMode)
894   Цикл — for (int32 i = 0; i < LandscapeEdMode->UISettings->HeightmapImportDescriptor.ImportResolutions.Num(); i++)
896     Объявляет — FFormatNamedArguments Args;
897     Вызывает Args.Add(TEXT("Width"), LandscapeEdMode->UISettings->HeightmapImportDescriptor.ImportResolutions[i].Width)
898     Вызывает Args.Add(TEXT("Height"), LandscapeEdMode->UISettings->HeightmapImportDescriptor.ImportResolutions[i].Height)
899     Вызывает MenuBuilder.AddMenuEntry(FText::Format(LOCTEXT("ImportResolution_Format", "{Width}\u00D7{Height}"), Args), FText(), FSlateIcon(), FExecuteAction::CreateStatic(&FLandscapeEditorDetailCustomization_ImportExport::OnChangeImportLandscapeResolution, i))
903 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-1050175"></a>

## FLandscapeEditorDetailCustomization_ImportExport::OnChangeImportLandscapeResolution

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_ImportExport.cpp, строка 906 · function

```
void FLandscapeEditorDetailCustomization_ImportExport::OnChangeImportLandscapeResolution(int32 Index)
```

AST · строки 906–912

```
908 Если (FEdModeLandscape* LandscapeEdMode = GetEditorMode())
910   Вызывает LandscapeEdMode->UISettings->OnChangeImportLandscapeResolution(Index)
```

<a id="sym-1050176"></a>

## FLandscapeEditorDetailCustomization_ImportExport::GetImportLandscapeResolution

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_ImportExport.cpp, строка 914 · function

```
FText FLandscapeEditorDetailCustomization_ImportExport::GetImportLandscapeResolution()
```

AST · строки 914–934

```
916 Объявляет — FEdModeLandscape* LandscapeEdMode = GetEditorMode();
917 Если (!LandscapeEdMode)
919   Возвращает FText::GetEmpty()
922 Объявляет — const int32 Width = LandscapeEdMode->UISettings->ImportLandscape_Width;
923 Объявляет — const int32 Height = LandscapeEdMode->UISettings->ImportLandscape_Height;
925 Если (Width != 0 && Height != 0)
927   Объявляет — FFormatNamedArguments Args;
928   Вызывает Args.Add(TEXT("Width"), Width)
929   Вызывает Args.Add(TEXT("Height"), Height)
930   Возвращает FText::Format(LOCTEXT("ImportResolution_Format", "{Width}\u00D7{Height}"), Args)
933 Возвращает LOCTEXT("ImportResolution_Invalid", "(invalid)")
```

<a id="sym-1050177"></a>

## FLandscapeEditorDetailCustomization_ImportExport::FLandscapeEditorDetailCustomization_ImportExport

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_ImportExport.h, строка 31 · function

```
FLandscapeEditorDetailCustomization_ImportExport::FLandscapeEditorDetailCustomization_ImportExport()
```

AST · строки 31–32

```
32 Пустое тело функции.
```

<a id="sym-1050178"></a>

## FLandscapeEditorDetailCustomization_ImportExport::MakeInstance

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_ImportExport.h, строка 35 · prototype

```
TSharedRef<IDetailCustomization> FLandscapeEditorDetailCustomization_ImportExport::MakeInstance()
```

[Разбор связанной реализации](symbols-1051.md#sym-1050127)

Комментарий исходника

```
Makes a new instance of this detail layout class for a specific detail view requesting it
```

<a id="sym-1050179"></a>

## FLandscapeEditorDetailCustomization_ImportExport::CustomizeDetails

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_ImportExport.h, строка 38 · prototype

```
void FLandscapeEditorDetailCustomization_ImportExport::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

Комментарий исходника

```
IDetailCustomization interface
```

<a id="sym-1050180"></a>

## FLandscapeEditorDetailCustomization_ImportExport::FormatFilename

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_ImportExport.h, строка 40 · prototype

```
void FLandscapeEditorDetailCustomization_ImportExport::FormatFilename(TSharedRef<IPropertyHandle> PropertyHandle_Filename,bool bForExport)
```

[Разбор связанной реализации](symbols-1051.md#sym-1050161)

<a id="sym-1050181"></a>

## FLandscapeEditorDetailCustomization_ImportExport::GetExportSingleFileIsEnabled

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_ImportExport.h, строка 42 · prototype

```
bool FLandscapeEditorDetailCustomization_ImportExport::GetExportSingleFileIsEnabled()
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 255](symbols-1051.md#sym-1050143)

<a id="sym-1050182"></a>

## FLandscapeEditorDetailCustomization_ImportExport::GetExportSingleFileCheckState

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_ImportExport.h, строка 43 · prototype

```
ECheckBoxState FLandscapeEditorDetailCustomization_ImportExport::GetExportSingleFileCheckState()
```

[Разбор связанной реализации](symbols-1051.md#sym-1050148)

<a id="sym-1050183"></a>

## FLandscapeEditorDetailCustomization_ImportExport::OnExportSingleFileCheckStateChanged

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_ImportExport.h, строка 44 · prototype

```
void FLandscapeEditorDetailCustomization_ImportExport::OnExportSingleFileCheckStateChanged(ECheckBoxState NewCheckState)
```

[Разбор связанной реализации](symbols-1051.md#sym-1050149)

<a id="sym-1050184"></a>

## FLandscapeEditorDetailCustomization_ImportExport::GetImportExportVisibility

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_ImportExport.h, строка 45 · prototype

```
EVisibility FLandscapeEditorDetailCustomization_ImportExport::GetImportExportVisibility(bool bImport)
```

[Разбор связанной реализации](symbols-1051.md#sym-1050150)

<a id="sym-1050185"></a>

## FLandscapeEditorDetailCustomization_ImportExport::IsHeightmapEnabled

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_ImportExport.h, строка 46 · prototype

```
bool FLandscapeEditorDetailCustomization_ImportExport::IsHeightmapEnabled()
```

[Разбор связанной реализации](symbols-1051.md#sym-1050151)

<a id="sym-1050186"></a>

## FLandscapeEditorDetailCustomization_ImportExport::GetHeightmapSelectedCheckState

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_ImportExport.h, строка 47 · prototype

```
ECheckBoxState FLandscapeEditorDetailCustomization_ImportExport::GetHeightmapSelectedCheckState()
```

[Разбор связанной реализации](symbols-1051.md#sym-1050152)

<a id="sym-1050187"></a>

## FLandscapeEditorDetailCustomization_ImportExport::OnHeightmapSelectedCheckStateChanged

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_ImportExport.h, строка 48 · prototype

```
void FLandscapeEditorDetailCustomization_ImportExport::OnHeightmapSelectedCheckStateChanged(ECheckBoxState CheckState)
```

[Разбор связанной реализации](symbols-1051.md#sym-1050153)

<a id="sym-1050188"></a>

## FLandscapeEditorDetailCustomization_ImportExport::ModeIsChecked

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_ImportExport.h, строка 49 · prototype

```
ECheckBoxState FLandscapeEditorDetailCustomization_ImportExport::ModeIsChecked(EImportExportMode Value)
```

[Разбор связанной реализации](symbols-1051.md#sym-1050154)

<a id="sym-1050189"></a>

## FLandscapeEditorDetailCustomization_ImportExport::OnModeChanged

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_ImportExport.h, строка 50 · prototype

```
void FLandscapeEditorDetailCustomization_ImportExport::OnModeChanged(ECheckBoxState NewCheckedState,EImportExportMode Value)
```

[Разбор связанной реализации](symbols-1051.md#sym-1050155)

<a id="sym-1050190"></a>

## FLandscapeEditorDetailCustomization_ImportExport::GetImportResultErrorVisibility

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_ImportExport.h, строка 52 · prototype

```
EVisibility FLandscapeEditorDetailCustomization_ImportExport::GetImportResultErrorVisibility(TSharedRef<IPropertyHandle> PropertyHandle_ImportResult)
```

[Разбор связанной реализации](symbols-1051.md#sym-1050156)

<a id="sym-1050191"></a>

## FLandscapeEditorDetailCustomization_ImportExport::GetImportResultErrorColor

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_ImportExport.h, строка 53 · prototype

```
FSlateColor FLandscapeEditorDetailCustomization_ImportExport::GetImportResultErrorColor(TSharedRef<IPropertyHandle> PropertyHandle_ImportResult)
```

[Разбор связанной реализации](symbols-1051.md#sym-1050157)

<a id="sym-1050192"></a>

## FLandscapeEditorDetailCustomization_ImportExport::SetFilename

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_ImportExport.h, строка 54 · prototype

```
void FLandscapeEditorDetailCustomization_ImportExport::SetFilename(const FText & NewValue,ETextCommit::Type CommitInfo,TSharedRef<IPropertyHandle> PropertyHandle_Filename)
```

[Разбор связанной реализации](symbols-1051.md#sym-1050158)

<a id="sym-1050193"></a>

## FLandscapeEditorDetailCustomization_ImportExport::OnBrowseFilenameButtonClicked

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_ImportExport.h, строка 55 · prototype

```
FReply FLandscapeEditorDetailCustomization_ImportExport::OnBrowseFilenameButtonClicked(TSharedRef<IPropertyHandle> PropertyHandle_Filename)
```

[Разбор связанной реализации](symbols-1051.md#sym-1050159)

<a id="sym-1050194"></a>

## FLandscapeEditorDetailCustomization_ImportExport::GetImportExportButtonText

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_ImportExport.h, строка 57 · prototype

```
FText FLandscapeEditorDetailCustomization_ImportExport::GetImportExportButtonText()
```

[Разбор связанной реализации](symbols-1051.md#sym-1050163)

<a id="sym-1050195"></a>

## FLandscapeEditorDetailCustomization_ImportExport::OnImportExportButtonClicked

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_ImportExport.h, строка 58 · prototype

```
FReply FLandscapeEditorDetailCustomization_ImportExport::OnImportExportButtonClicked()
```

[Разбор связанной реализации](symbols-1051.md#sym-1050164)

<a id="sym-1050196"></a>

## FLandscapeEditorDetailCustomization_ImportExport::GetImportExportButtonIsEnabled

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_ImportExport.h, строка 59 · prototype

```
bool FLandscapeEditorDetailCustomization_ImportExport::GetImportExportButtonIsEnabled()
```

[Разбор связанной реализации](symbols-1051.md#sym-1050170)

<a id="sym-1050197"></a>

## FLandscapeEditorDetailCustomization_ImportExport::GetImportExportLandscapeErrorVisibility

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_ImportExport.h, строка 61 · prototype

```
EVisibility FLandscapeEditorDetailCustomization_ImportExport::GetImportExportLandscapeErrorVisibility() const
```

[Разбор связанной реализации](symbols-1051.md#sym-1050172)

<a id="sym-1050198"></a>

## FLandscapeEditorDetailCustomization_ImportExport::GetImportingVisibility

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_ImportExport.h, строка 62 · prototype

```
EVisibility FLandscapeEditorDetailCustomization_ImportExport::GetImportingVisibility() const
```

[Разбор связанной реализации](symbols-1051.md#sym-1050171)

<a id="sym-1050199"></a>

## FLandscapeEditorDetailCustomization_ImportExport::GetImportExportLandscapeErrorText

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_ImportExport.h, строка 63 · prototype

```
FText FLandscapeEditorDetailCustomization_ImportExport::GetImportExportLandscapeErrorText() const
```

[Разбор связанной реализации](symbols-1051.md#sym-1050173)

<a id="sym-1050200"></a>

## FLandscapeEditorDetailCustomization_ImportExport::GetImportLandscapeResolutionMenu

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_ImportExport.h, строка 65 · prototype

```
TSharedRef<SWidget> FLandscapeEditorDetailCustomization_ImportExport::GetImportLandscapeResolutionMenu()
```

[Разбор связанной реализации](symbols-1051.md#sym-1050174)

<a id="sym-1050201"></a>

## FLandscapeEditorDetailCustomization_ImportExport::OnChangeImportLandscapeResolution

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_ImportExport.h, строка 66 · prototype

```
void FLandscapeEditorDetailCustomization_ImportExport::OnChangeImportLandscapeResolution(int32 DescriptorIndex)
```

[Разбор связанной реализации](symbols-1051.md#sym-1050175)

<a id="sym-1050202"></a>

## FLandscapeEditorDetailCustomization_ImportExport::GetImportLandscapeResolution

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_ImportExport.h, строка 67 · prototype

```
FText FLandscapeEditorDetailCustomization_ImportExport::GetImportLandscapeResolution()
```

[Разбор связанной реализации](symbols-1051.md#sym-1050176)

<a id="sym-1050203"></a>

## FLandscapeEditorDetailCustomization_ImportExport::OnImportHeightmapFilenameChanged

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_ImportExport.h, строка 69 · prototype

```
void FLandscapeEditorDetailCustomization_ImportExport::OnImportHeightmapFilenameChanged()
```

[Разбор связанной реализации](symbols-1051.md#sym-1050160)

<a id="sym-1050204"></a>

## FLandscapeEditorDetailCustomization_ImportExport::IsImporting

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_ImportExport.h, строка 71 · prototype

```
bool FLandscapeEditorDetailCustomization_ImportExport::IsImporting()
```

[Разбор связанной реализации](symbols-1051.md#sym-1050162)

<a id="sym-1050205"></a>

## FLandscapeEditorStructCustomization_FLandscapeImportLayer::MakeInstance

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_ImportLayers.cpp, строка 34 · function

```
TSharedRef<IPropertyTypeCustomization> FLandscapeEditorStructCustomization_FLandscapeImportLayer::MakeInstance()
```

Возвращает результат MakeShareable с аргументами new FLandscapeEditorStructCustomization_FLandscapeImportLayer. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 34–37

```
36 Возвращает MakeShareable(new FLandscapeEditorStructCustomization_FLandscapeImportLayer)
```

<a id="sym-1050206"></a>

## FLandscapeEditorStructCustomization_FLandscapeImportLayer::IsImporting

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_ImportLayers.cpp, строка 39 · function

```
bool FLandscapeEditorStructCustomization_FLandscapeImportLayer::IsImporting()
```

AST · строки 39–58

```
41 Если (FEdModeLandscape* LandscapeEdMode = GetEditorMode())
43   Если (IsToolActive("ImportExport"))
45     Возвращает LandscapeEdMode->ImportExportMode == EImportExportMode::Import
48   Если (IsToolActive("NewLandscape"))
50     Если (LandscapeEdMode->NewLandscapePreviewMode == ENewLandscapePreviewMode::ImportLandscape)
52       Возвращает true
57 Возвращает false
```

<a id="sym-1050207"></a>

## FLandscapeEditorStructCustomization_FLandscapeImportLayer::CustomizeHeader

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_ImportLayers.cpp, строка 60 · function

```
void FLandscapeEditorStructCustomization_FLandscapeImportLayer::CustomizeHeader(TSharedRef<IPropertyHandle> StructPropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 60–62

```
61 Пустое тело функции.
```

<a id="sym-1050208"></a>

## FLandscapeEditorStructCustomization_FLandscapeImportLayer::CustomizeChildren

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_ImportLayers.cpp, строка 64 · function

```
void FLandscapeEditorStructCustomization_FLandscapeImportLayer::CustomizeChildren(TSharedRef<IPropertyHandle> StructPropertyHandle,IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 64–285

```
66 Объявляет — TSharedRef<IPropertyHandle> PropertyHandle_LayerName = StructPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FLandscapeImportLayer, LayerName)).ToSharedRef();
67 Объявляет — TSharedRef<IPropertyHandle> PropertyHandle_LayerInfo = StructPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FLandscapeImportLayer, LayerInfo)).ToSharedRef();
68 Объявляет — TSharedRef<IPropertyHandle> PropertyHandle_SourceFilePath = StructPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FLandscapeImportLayer, SourceFilePath)).ToSharedRef();
69 Объявляет — TSharedRef<IPropertyHandle> PropertyHandle_ExportFilePath = StructPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FLandscapeImportLayer, ExportFilePath)).ToSharedRef();
70 Объявляет — TSharedRef<IPropertyHandle> PropertyHandle_ThumbnailMIC = StructPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FLandscapeImportLayer, ThumbnailMIC)).ToSharedRef();
71 Объявляет — TSharedRef<IPropertyHandle> PropertyHandle_ImportResult = StructPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FLandscapeImportLayer, ImportResult)).ToSharedRef();
72 Объявляет — TSharedRef<IPropertyHandle> PropertyHandle_ErrorMessage = StructPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FLandscapeImportLayer, ErrorMessage)).ToSharedRef();
73 Объявляет — TSharedRef<IPropertyHandle> PropertyHandle_Selected = StructPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FLandscapeImportLayer, bSelected)).ToSharedRef();
75 Вызывает PropertyHandle_SourceFilePath->SetOnPropertyValueChanged(FSimpleDelegate::CreateLambda([PropertyHandle_SourceFilePath]() { FLandscapeEditorDetailCustomization_ImportExport::FormatFilename(PropertyHandle_SourceFilePath, /*bForExport = */false); FLandscapeEditorStructCustomization_FLandscapeImportLayer::OnImportWeightmapFilenameChanged(); }))
81 Вызывает PropertyHandle_ExportFilePath->SetOnPropertyValueChanged(FSimpleDelegate::CreateLambda([PropertyHandle_ExportFilePath]() { FLandscapeEditorDetailCustomization_ImportExport::FormatFilename(PropertyHandle_ExportFilePath, /*bForExport = */true); }))
86 Объявляет — FName LayerName;
87 Объявляет — FText LayerNameText;
88 Объявляет — FPropertyAccess::Result Result = PropertyHandle_LayerName->GetValue(LayerName);
89 Вызывает check(Result != FPropertyAccess::Fail)
90 Записывает в LayerNameText значение FText::FromName(LayerName)
91 Если (Result == FPropertyAccess::MultipleValues)
93   Записывает в LayerName значение NAME_None
94   Записывает в LayerNameText значение NSLOCTEXT("PropertyEditor", "MultipleValues", "Multiple Values")
97 Объявляет — UObject* ThumbnailObject = nullptr;
99 Объявляет — UObject* ThumbnailMIC = nullptr;
100 Записывает в Result значение PropertyHandle_ThumbnailMIC->GetValue(ThumbnailMIC)
101 Вызывает checkSlow(Result == FPropertyAccess::Success)
103 Объявляет — UObject* LayerInfo = nullptr;
104 Записывает в Result значение PropertyHandle_LayerInfo->GetValue(LayerInfo)
105 Вызывает checkSlow(Result == FPropertyAccess::Success)
108 Записывает в ThumbnailObject значение ((LayerInfo != nullptr) && ThumbnailTools::AssetHasCustomThumbnail(LayerInfo->GetFullName())) ? LayerInfo : ThumbnailMIC
110 Объявляет — auto CreateFilePathNameContentWidget = [&](bool bImport) { return SNew(SHorizontalBox) .Visibility_Static(&GetImportExportVisibility, bImport) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .HAlign(HAlign_Left) .Padding(FMargin(2)) [ SNew(SCheckBox) .Visibility_Static(GetImportLayerSelectionVisibility) .IsEnabled_Static(&FLandscapeEditorStructCustomization_FLandscapeImportLayer::IsValidLayerInfo, PropertyHandle_LayerInfo) .IsChecked_Static(&FLandscapeEditorStructCustomization_FLandscapeImportLayer::GetImportLayerSelectedCheckState, PropertyHandle_Selected, PropertyHandle_LayerInfo) .OnCheckStateChanged_Static(&FLandscapeEditorStructCustomization_FLandscapeImportLayer::OnImportLayerSelectedCheckStateChanged, PropertyHandle_Selected) .ToolTipText_Static(&FLandscapeEditorStructCustomization_FLandscapeImportLayer::GetImportLayerSelectedToolTip, PropertyHandle_Selected, PropertyHandle_LayerInfo) ] + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(FMargin(2)) [ SNew(SLandscapeAssetThumbnail, ThumbnailObject, StructCustomizationUtils.GetThumbnailPool().ToSharedRef(), FName("LandscapeEditor.Target_Weightmap")) .ThumbnailSize(FIntPoint(48, 48)) ] + SHorizontalBox::Slot() .FillWidth(1) .VAlign(VAlign_Center) .Padding(FMargin(2)) [ SNew(STextBlock) .Font(StructCustomizationUtils.GetRegularFont()) .Text(LayerNameText) ]; };
146 Объявляет — auto CreateFilePathContentWidget = [&](TSharedRef<IPropertyHandle> PropertyHandle_Filepath, bool bImport) { return SNew(SBox) .VAlign(VAlign_Center) .Visibility_Static(&GetImportExportVisibility, bImport) .IsEnabled_Static(&FLandscapeEditorStructCustomization_FLandscapeImportLayer::IsImportLayerSelected, PropertyHandle_Selected, PropertyHandle_LayerInfo) [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() [ SNew(SHorizontalBox) .Visibility_Static(&FLandscapeEditorStructCustomization_FLandscapeImportLayer::GetLayerInfoAssignVisibility) + SHorizontalBox::Slot() [ SNew(SObjectPropertyEntryBox) .AllowedClass(ULandscapeLayerInfoObject::StaticClass()) .PropertyHandle(PropertyHandle_LayerInfo) .OnShouldFilterAsset_Static(&ShouldFilterLayerInfo, LayerName) .AllowCreate(false) ] + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(SButton) .ButtonStyle(FAppStyle::Get(), "HoverHintOnly") .ContentPadding(4.0f) .ForegroundColor(FSlateColor::UseForeground()) .IsFocusable(false) .ToolTipText(LOCTEXT("Target_Create", "Create Layer Info")) .Visibility_Static(&GetImportLayerCreateVisibility, PropertyHandle_LayerInfo) .OnClicked_Lambda([PropertyHandle_LayerInfo, LayerName]() { return FLandscapeEditorStructCustomization_FLandscapeImportLayer::OnImportLayerCreateClicked(PropertyHandle_LayerInfo, LayerName); }) [ SNew(SImage) .Image(FAppStyle::GetBrush("Icons.Plus")) .ColorAndOpacity(FSlateColor::UseForeground()) ] ] ] + SVerticalBox::Slot() .AutoHeight() [ SNew(SVerticalBox) .Visibility_Static(&FLandscapeEditorStructCustomization_FLandscapeImportLayer::GetImportLayerVisibility) .IsEnabled_Static(&FLandscapeEditorStructCustomization_FLandscapeImportLayer::IsImportLayerSelected, PropertyHandle_Selected, PropertyHandle_LayerInfo) + SVerticalBox::Slot() .AutoHeight() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .Padding(0, 0, 2, 0) [ SNew(SErrorText) .Visibility_Static(&GetErrorVisibility, PropertyHandle_ImportResult) .BackgroundColor_Static(&GetErrorColor, PropertyHandle_ImportResult) .ErrorText(NSLOCTEXT("UnrealEd", "Error", "!")) .ToolTip( SNew(SToolTip) .Text_Static(&GetErrorText, PropertyHandle_ErrorMessage) ) ] + SHorizontalBox::Slot() [ PropertyHandle_Filepath->CreatePropertyValueWidget() ] + SHorizontalBox::Slot() .AutoWidth() .Padding(1, 0, 0, 0) [ SNew(SButton) .ContentPadding(FMargin(4, 0)) .Text(NSLOCTEXT("UnrealEd", "GenericOpenDialog", "...")) .OnClicked_Static(&FLandscapeEditorStructCustomization_FLandscapeImportLayer::OnLayerFilenameButtonClicked, PropertyHandle_Filepath) ] ] ] ]; };
229 Объявляет — IDetailPropertyRow& ImportFilePathRow = ChildBuilder.AddProperty(PropertyHandle_SourceFilePath) .Visibility(TAttribute<EVisibility>::CreateLambda([PropertyHandle_Selected]() { return GetImportExportVisibility(/*bImport=*/true); }));
235 Вызывает ImportFilePathRow.CustomWidget() .NameContent() [ CreateFilePathNameContentWidget(/*bImport=*/true) ] .ValueContent() .MinDesiredWidth(250.0f) // copied from SPropertyEditorAsset::GetDesiredWidth .MaxDesiredWidth(0) [ CreateFilePathContentWidget(PropertyHandle_SourceFilePath, /*bImport=*/true) ] .OverrideResetToDefault(FResetToDefaultOverride::Create( FIsResetToDefaultVisible::CreateLambda([this, PropertyHandle_Selected, PropertyHandle_SourceFilePath, PropertyHandle_ExportFilePath](TSharedPtr<IPropertyHandle> InProperty) { return IsResetFilePathButtonShown(PropertyHandle_Selected, PropertyHandle_SourceFilePath, PropertyHandle_ExportFilePath); }), FResetToDefaultHandler::CreateLambda([this, PropertyHandle_LayerInfo, PropertyHandle_Selected, PropertyHandle_SourceFilePath, PropertyHandle_ExportFilePath](TSharedPtr<IPropertyHandle> InProperty) { OnResetFilePathButtonClicked(PropertyHandle_LayerInfo, PropertyHandle_Selected, PropertyHandle_SourceFilePath, PropertyHandle_ExportFilePath); }) ))
258 Объявляет — IDetailPropertyRow& ExportFilePathRow = ChildBuilder.AddProperty(PropertyHandle_ExportFilePath) .Visibility(TAttribute<EVisibility>::CreateLambda([PropertyHandle_Selected]() { return GetImportExportVisibility(/*bImport=*/false); }));
264 Вызывает ExportFilePathRow.CustomWidget() .NameContent() [ CreateFilePathNameContentWidget(/*bImport=*/false) ] .ValueContent() .MinDesiredWidth(250.0f) // copied from SPropertyEditorAsset::GetDesiredWidth .MaxDesiredWidth(0) [ CreateFilePathContentWidget(PropertyHandle_ExportFilePath, /*bImport=*/false) ] .OverrideResetToDefault(FResetToDefaultOverride::Create( FIsResetToDefaultVisible::CreateLambda([this, PropertyHandle_Selected, PropertyHandle_SourceFilePath, PropertyHandle_ExportFilePath](TSharedPtr<IPropertyHandle> InProperty) { return IsResetFilePathButtonShown(PropertyHandle_Selected, PropertyHandle_SourceFilePath, PropertyHandle_ExportFilePath); }), FResetToDefaultHandler::CreateLambda([this, PropertyHandle_LayerInfo, PropertyHandle_Selected, PropertyHandle_SourceFilePath, PropertyHandle_ExportFilePath](TSharedPtr<IPropertyHandle> InProperty) { OnResetFilePathButtonClicked(PropertyHandle_LayerInfo, PropertyHandle_Selected, PropertyHandle_SourceFilePath, PropertyHandle_ExportFilePath); }) ))
```

<a id="sym-1050209"></a>

## FLandscapeEditorStructCustomization_FLandscapeImportLayer::CustomizeChildren::__anon5157ad9f0102

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_ImportLayers.cpp, строка 76 · function

```
FLandscapeEditorStructCustomization_FLandscapeImportLayer::CustomizeChildren::__anon5157ad9f0102()
```

Лямбда AST · строки 76–79

```
75 Захват лямбды — [PropertyHandle_SourceFilePath]
77 Вызывает FLandscapeEditorDetailCustomization_ImportExport::FormatFilename(PropertyHandle_SourceFilePath, /*bForExport = */false)
78 Вызывает FLandscapeEditorStructCustomization_FLandscapeImportLayer::OnImportWeightmapFilenameChanged()
```

<a id="sym-1050210"></a>

## FLandscapeEditorStructCustomization_FLandscapeImportLayer::CustomizeChildren::__anon5157ad9f0202

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_ImportLayers.cpp, строка 82 · function

```
FLandscapeEditorStructCustomization_FLandscapeImportLayer::CustomizeChildren::__anon5157ad9f0202()
```

Лямбда AST · строки 82–84

```
81 Захват лямбды — [PropertyHandle_ExportFilePath]
83 Вызывает FLandscapeEditorDetailCustomization_ImportExport::FormatFilename(PropertyHandle_ExportFilePath, /*bForExport = */true)
```

<a id="sym-1050211"></a>

## FLandscapeEditorStructCustomization_FLandscapeImportLayer::CustomizeChildren::__anon5157ad9f0302

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_ImportLayers.cpp, строка 111 · function

```
FLandscapeEditorStructCustomization_FLandscapeImportLayer::CustomizeChildren::__anon5157ad9f0302(bool bImport)
```

Лямбда AST · строки 111–144

```
110 Захват лямбды — [&]
112 Возвращает SNew(SHorizontalBox) .Visibility_Static(&GetImportExportVisibility, bImport) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .HAlign(HAlign_Left) .Padding(FMargin(2)) [ SNew(SCheckBox) .Visibility_Static(GetImportLayerSelectionVisibility) .IsEnabled_Static(&FLandscapeEditorStructCustomization_FLandscapeImportLayer::IsValidLayerInfo, PropertyHandle_LayerInfo) .IsChecked_Static(&FLandscapeEditorStructCustomization_FLandscapeImportLayer::GetImportLayerSelectedCheckState, PropertyHandle_Selected, PropertyHandle_LayerInfo) .OnCheckStateChanged_Static(&FLandscapeEditorStructCustomization_FLandscapeImportLayer::OnImportLayerSelectedCheckStateChanged, PropertyHandle_Selected) .ToolTipText_Static(&FLandscapeEditorStructCustomization_FLandscapeImportLayer::GetImportLayerSelectedToolTip, PropertyHandle_Selected, PropertyHandle_LayerInfo) ] + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(FMargin(2)) [ SNew(SLandscapeAssetThumbnail, ThumbnailObject, StructCustomizationUtils.GetThumbnailPool().ToSharedRef(), FName("LandscapeEditor.Target_Weightmap")) .ThumbnailSize(FIntPoint(48, 48)) ] + SHorizontalBox::Slot() .FillWidth(1) .VAlign(VAlign_Center) .Padding(FMargin(2)) [ SNew(STextBlock) .Font(StructCustomizationUtils.GetRegularFont()) .Text(LayerNameText) ]
```

<a id="sym-1050212"></a>

## FLandscapeEditorStructCustomization_FLandscapeImportLayer::CustomizeChildren::__anon5157ad9f0402

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_ImportLayers.cpp, строка 147 · function

```
FLandscapeEditorStructCustomization_FLandscapeImportLayer::CustomizeChildren::__anon5157ad9f0402(TSharedRef<IPropertyHandle> PropertyHandle_Filepath, bool bImport)
```

Лямбда AST · строки 147–225

```
146 Захват лямбды — [&]
148 Возвращает SNew(SBox) .VAlign(VAlign_Center) .Visibility_Static(&GetImportExportVisibility, bImport) .IsEnabled_Static(&FLandscapeEditorStructCustomization_FLandscapeImportLayer::IsImportLayerSelected, PropertyHandle_Selected, PropertyHandle_LayerInfo) [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() [ SNew(SHorizontalBox) .Visibility_Static(&FLandscapeEditorStructCustomization_FLandscapeImportLayer::GetLayerInfoAssignVisibility) + SHorizontalBox::Slot() [ SNew(SObjectPropertyEntryBox) .AllowedClass(ULandscapeLayerInfoObject::StaticClass()) .PropertyHandle(PropertyHandle_LayerInfo) .OnShouldFilterAsset_Static(&ShouldFilterLayerInfo, LayerName) .AllowCreate(false) ] + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(SButton) .ButtonStyle(FAppStyle::Get(), "HoverHintOnly") .ContentPadding(4.0f) .ForegroundColor(FSlateColor::UseForeground()) .IsFocusable(false) .ToolTipText(LOCTEXT("Target_Create", "Create Layer Info")) .Visibility_Static(&GetImportLayerCreateVisibility, PropertyHandle_LayerInfo) .OnClicked_Lambda([PropertyHandle_LayerInfo, LayerName]() { return FLandscapeEditorStructCustomization_FLandscapeImportLayer::OnImportLayerCreateClicked(PropertyHandle_LayerInfo, LayerName); }) [ SNew(SImage) .Image(FAppStyle::GetBrush("Icons.Plus")) .ColorAndOpacity(FSlateColor::UseForeground()) ] ] ] + SVerticalBox::Slot() .AutoHeight() [ SNew(SVerticalBox) .Visibility_Static(&FLandscapeEditorStructCustomization_FLandscapeImportLayer::GetImportLayerVisibility) .IsEnabled_Static(&FLandscapeEditorStructCustomization_FLandscapeImportLayer::IsImportLayerSelected, PropertyHandle_Selected, PropertyHandle_LayerInfo) + SVerticalBox::Slot() .AutoHeight() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .Padding(0, 0, 2, 0) [ SNew(SErrorText) .Visibility_Static(&GetErrorVisibility, PropertyHandle_ImportResult) .BackgroundColor_Static(&GetErrorColor, PropertyHandle_ImportResult) .ErrorText(NSLOCTEXT("UnrealEd", "Error", "!")) .ToolTip( SNew(SToolTip) .Text_Static(&GetErrorText, PropertyHandle_ErrorMessage) ) ] + SHorizontalBox::Slot() [ PropertyHandle_Filepath->CreatePropertyValueWidget() ] + SHorizontalBox::Slot() .AutoWidth() .Padding(1, 0, 0, 0) [ SNew(SButton) .ContentPadding(FMargin(4, 0)) .Text(NSLOCTEXT("UnrealEd", "GenericOpenDialog", "...")) .OnClicked_Static(&FLandscapeEditorStructCustomization_FLandscapeImportLayer::OnLayerFilenameButtonClicked, PropertyHandle_Filepath) ] ] ] ]
```

<a id="sym-1050213"></a>

## FLandscapeEditorStructCustomization_FLandscapeImportLayer::CustomizeChildren::__anon5157ad9f0402::__anon5157ad9f0502

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_ImportLayers.cpp, строка 178 · function

```
FLandscapeEditorStructCustomization_FLandscapeImportLayer::CustomizeChildren::__anon5157ad9f0402::__anon5157ad9f0502()
```

Лямбда AST · строки 178–178

```
178 Захват лямбды — [PropertyHandle_LayerInfo, LayerName]
178 Возвращает FLandscapeEditorStructCustomization_FLandscapeImportLayer::OnImportLayerCreateClicked(PropertyHandle_LayerInfo, LayerName)
```

<a id="sym-1050214"></a>

## FLandscapeEditorStructCustomization_FLandscapeImportLayer::CustomizeChildren::__anon5157ad9f0602

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_ImportLayers.cpp, строка 231 · function

```
FLandscapeEditorStructCustomization_FLandscapeImportLayer::CustomizeChildren::__anon5157ad9f0602()
```

Лямбда AST · строки 231–233

```
230 Захват лямбды — [PropertyHandle_Selected]
232 Возвращает GetImportExportVisibility(/*bImport=*/true)
```

<a id="sym-1050215"></a>

## FLandscapeEditorStructCustomization_FLandscapeImportLayer::CustomizeChildren::__anon5157ad9f0702

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_ImportLayers.cpp, строка 248 · function

```
FLandscapeEditorStructCustomization_FLandscapeImportLayer::CustomizeChildren::__anon5157ad9f0702(TSharedPtr<IPropertyHandle> InProperty)
```

Лямбда AST · строки 248–250

```
247 Захват лямбды — [this, PropertyHandle_Selected, PropertyHandle_SourceFilePath, PropertyHandle_ExportFilePath]
249 Возвращает IsResetFilePathButtonShown(PropertyHandle_Selected, PropertyHandle_SourceFilePath, PropertyHandle_ExportFilePath)
```

<a id="sym-1050216"></a>

## FLandscapeEditorStructCustomization_FLandscapeImportLayer::CustomizeChildren::__anon5157ad9f0802

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_ImportLayers.cpp, строка 252 · function

```
FLandscapeEditorStructCustomization_FLandscapeImportLayer::CustomizeChildren::__anon5157ad9f0802(TSharedPtr<IPropertyHandle> InProperty)
```

Лямбда AST · строки 252–254

```
251 Захват лямбды — [this, PropertyHandle_LayerInfo, PropertyHandle_Selected, PropertyHandle_SourceFilePath, PropertyHandle_ExportFilePath]
253 Вызывает OnResetFilePathButtonClicked(PropertyHandle_LayerInfo, PropertyHandle_Selected, PropertyHandle_SourceFilePath, PropertyHandle_ExportFilePath)
```

<a id="sym-1050217"></a>

## FLandscapeEditorStructCustomization_FLandscapeImportLayer::CustomizeChildren::__anon5157ad9f0902

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_ImportLayers.cpp, строка 260 · function

```
FLandscapeEditorStructCustomization_FLandscapeImportLayer::CustomizeChildren::__anon5157ad9f0902()
```

Лямбда AST · строки 260–262

```
259 Захват лямбды — [PropertyHandle_Selected]
261 Возвращает GetImportExportVisibility(/*bImport=*/false)
```

<a id="sym-1050218"></a>

## FLandscapeEditorStructCustomization_FLandscapeImportLayer::CustomizeChildren::__anon5157ad9f0a02

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_ImportLayers.cpp, строка 277 · function

```
FLandscapeEditorStructCustomization_FLandscapeImportLayer::CustomizeChildren::__anon5157ad9f0a02(TSharedPtr<IPropertyHandle> InProperty)
```

Лямбда AST · строки 277–279

```
276 Захват лямбды — [this, PropertyHandle_Selected, PropertyHandle_SourceFilePath, PropertyHandle_ExportFilePath]
278 Возвращает IsResetFilePathButtonShown(PropertyHandle_Selected, PropertyHandle_SourceFilePath, PropertyHandle_ExportFilePath)
```

<a id="sym-1050219"></a>

## FLandscapeEditorStructCustomization_FLandscapeImportLayer::CustomizeChildren::__anon5157ad9f0b02

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_ImportLayers.cpp, строка 281 · function

```
FLandscapeEditorStructCustomization_FLandscapeImportLayer::CustomizeChildren::__anon5157ad9f0b02(TSharedPtr<IPropertyHandle> InProperty)
```

Лямбда AST · строки 281–283

```
280 Захват лямбды — [this, PropertyHandle_LayerInfo, PropertyHandle_Selected, PropertyHandle_SourceFilePath, PropertyHandle_ExportFilePath]
282 Вызывает OnResetFilePathButtonClicked(PropertyHandle_LayerInfo, PropertyHandle_Selected, PropertyHandle_SourceFilePath, PropertyHandle_ExportFilePath)
```

<a id="sym-1050220"></a>

## FLandscapeEditorStructCustomization_FLandscapeImportLayer::OnResetFilePathButtonClicked

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_ImportLayers.cpp, строка 287 · function

```
void FLandscapeEditorStructCustomization_FLandscapeImportLayer::OnResetFilePathButtonClicked(TSharedRef<IPropertyHandle> PropertyHandle_LayerInfo,TSharedRef<IPropertyHandle> PropertyHandle_Selected,TSharedRef<IPropertyHandle> PropertyHandle_SourceFilePath,TSharedRef<IPropertyHandle> PropertyHandle_ExportFilePath)
```

AST · строки 287–301

```
290 Операция — IsImporting() ? PropertyHandle_SourceFilePath->SetValue(FString()) : PropertyHandle_ExportFilePath->SetValue(FString())
293 Вызывает PropertyHandle_Selected->SetValue(false)
295 Если (IsValidLayerInfo(PropertyHandle_LayerInfo))
298   Объявляет — ULandscapeLayerInfoObject* EmptyLayerInfo = nullptr;
299   Вызывает PropertyHandle_LayerInfo->SetValue(EmptyLayerInfo)
```

<a id="sym-1050221"></a>

## FLandscapeEditorStructCustomization_FLandscapeImportLayer::IsResetFilePathButtonShown

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_ImportLayers.cpp, строка 303 · function

```
bool FLandscapeEditorStructCustomization_FLandscapeImportLayer::IsResetFilePathButtonShown(TSharedRef<IPropertyHandle> PropertyHandle_Selected,TSharedRef<IPropertyHandle> PropertyHandle_SourceFilePath,TSharedRef<IPropertyHandle> PropertyHandle_ExportFilePath)
```

AST · строки 303–315

```
305 Объявляет — TSharedRef<IPropertyHandle> CurrentFilePathHandle = IsImporting() ? PropertyHandle_SourceFilePath : PropertyHandle_ExportFilePath;
307 Объявляет — FString FilePathValue;
308 Вызывает CurrentFilePathHandle->GetValue(FilePathValue)
310 Объявляет — bool bIsSelected = false;
311 Вызывает PropertyHandle_Selected->GetValue(bIsSelected)
314 Возвращает bIsSelected || !FilePathValue.IsEmpty()
```

<a id="sym-1050222"></a>

## FLandscapeEditorStructCustomization_FLandscapeImportLayer::OnImportWeightmapFilenameChanged

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_ImportLayers.cpp, строка 317 · function

```
void FLandscapeEditorStructCustomization_FLandscapeImportLayer::OnImportWeightmapFilenameChanged()
```

AST · строки 317–324

```
319 Объявляет — FEdModeLandscape* LandscapeEdMode = GetEditorMode();
320 Если (LandscapeEdMode && LandscapeEdMode->UISettings)
322   Вызывает LandscapeEdMode->UISettings->OnImportWeightmapFilenameChanged()
```

<a id="sym-1050223"></a>

## FLandscapeEditorStructCustomization_FLandscapeImportLayer::OnLayerFilenameButtonClicked

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_ImportLayers.cpp, строка 326 · function

```
FReply FLandscapeEditorStructCustomization_FLandscapeImportLayer::OnLayerFilenameButtonClicked(TSharedRef<IPropertyHandle> PropertyHandle_LayerFilename)
```

AST · строки 326–352

```
328 Объявляет — FEdModeLandscape* LandscapeEdMode = GetEditorMode();
329 Если (!LandscapeEdMode)
331   Возвращает FReply::Handled()
334 Объявляет — ILandscapeEditorModule& LandscapeEditorModule = FModuleManager::GetModuleChecked<ILandscapeEditorModule>("LandscapeEditor");
335 Объявляет — const bool bIsImporting = IsImporting();
336 Объявляет — const FString DialogTypeString = bIsImporting ? LandscapeEditorModule.GetWeightmapImportDialogTypeString() : LandscapeEditorModule.GetWeightmapExportDialogTypeString();
337 Объявляет — const FString DialogTitle = bIsImporting ? LOCTEXT("ImportLayer", "Import Layer").ToString() : LOCTEXT("ExportLayer", "Export Layer").ToString();
339 Объявляет — TOptional<FString> OptionalExportImportPath = LandscapeEditorUtils::GetImportExportFilename(DialogTitle, LandscapeEdMode->UISettings->LastImportPath, DialogTypeString, bIsImporting);
341 Если (OptionalExportImportPath.IsSet() && !OptionalExportImportPath->IsEmpty())
343   Объявляет — const FString& Filename = OptionalExportImportPath.GetValue();
345   Если (PropertyHandle_LayerFilename->SetValue(Filename) == FPropertyAccess::Success)
347     Записывает в LandscapeEdMode->UISettings->LastImportPath значение FPaths::GetPath(Filename)
351 Возвращает FReply::Handled()
```

<a id="sym-1050224"></a>

## FLandscapeEditorStructCustomization_FLandscapeImportLayer::ShouldFilterLayerInfo

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_ImportLayers.cpp, строка 354 · function

```
bool FLandscapeEditorStructCustomization_FLandscapeImportLayer::ShouldFilterLayerInfo(const FAssetData & AssetData,FName LayerName)
```

AST · строки 354–364

```
356 Объявляет — const FName LayerNameMetaData = AssetData.GetTagValueRef<FName>("LayerName");
357 Если (!LayerNameMetaData.IsNone())
359   Возвращает LayerNameMetaData != LayerName
362 Объявляет — ULandscapeLayerInfoObject* LayerInfo = CastChecked<ULandscapeLayerInfoObject>(AssetData.GetAsset());
363 Возвращает LayerInfo->GetLayerName() != LayerName
```

<a id="sym-1050225"></a>

## FLandscapeEditorStructCustomization_FLandscapeImportLayer::GetImportLayerSelectionVisibility

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_ImportLayers.cpp, строка 366 · function

```
EVisibility FLandscapeEditorStructCustomization_FLandscapeImportLayer::GetImportLayerSelectionVisibility()
```

AST · строки 366–369

```
368 Возвращает IsToolActive("ImportExport") ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-1050226"></a>

## FLandscapeEditorStructCustomization_FLandscapeImportLayer::GetImportLayerCreateVisibility

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_ImportLayers.cpp, строка 371 · function

```
EVisibility FLandscapeEditorStructCustomization_FLandscapeImportLayer::GetImportLayerCreateVisibility(TSharedRef<IPropertyHandle> PropertyHandle_LayerInfo)
```

AST · строки 371–380

```
373 Если (IsToolActive("ImportExport"))
375   Возвращает EVisibility::Collapsed
379 Возвращает IsValidLayerInfo(PropertyHandle_LayerInfo) ? EVisibility::Collapsed : EVisibility::Visible
```

<a id="sym-1050227"></a>

## FLandscapeEditorStructCustomization_FLandscapeImportLayer::IsValidLayerInfo

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_ImportLayers.cpp, строка 382 · function

```
bool FLandscapeEditorStructCustomization_FLandscapeImportLayer::IsValidLayerInfo(TSharedRef<IPropertyHandle> PropertyHandle_LayerInfo)
```

AST · строки 382–386

```
384 Объявляет — UObject* LayerInfoAsUObject = nullptr;
385 Возвращает (PropertyHandle_LayerInfo->GetValue(LayerInfoAsUObject) != FPropertyAccess::Fail && LayerInfoAsUObject != nullptr)
```

<a id="sym-1050228"></a>

## FLandscapeEditorStructCustomization_FLandscapeImportLayer::GetImportExportVisibility

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_ImportLayers.cpp, строка 388 · function

```
EVisibility FLandscapeEditorStructCustomization_FLandscapeImportLayer::GetImportExportVisibility(bool bImport)
```

AST · строки 388–391

```
390 Возвращает IsImporting() == bImport ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-1050229"></a>

## FLandscapeEditorStructCustomization_FLandscapeImportLayer::OnImportLayerCreateClicked

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_ImportLayers.cpp, строка 393 · function

```
FReply FLandscapeEditorStructCustomization_FLandscapeImportLayer::OnImportLayerCreateClicked(const TSharedRef<IPropertyHandle> PropertyHandle_LayerInfo,FName LayerName)
```

AST · строки 393–435

```
395 Объявляет — FEdModeLandscape* LandscapeEdMode = GetEditorMode();
396 Если (!LandscapeEdMode)
398   Возвращает FReply::Handled()
402 Объявляет — FName FileName;
403 Объявляет — FString PackageName = UE::Landscape::GetLayerInfoObjectPackageName(LayerName, LandscapeEdMode->GetTargetLayerAssetPackagePath(), FileName);
405 Объявляет — TSharedRef<SDlgPickAssetPath> NewLayerDlg = SNew(SDlgPickAssetPath) .Title(LOCTEXT("CreateNewLayerInfo", "Create New Landscape Layer Info Object")) .DefaultAssetPath(FText::FromString(PackageName));
410 Если (NewLayerDlg->ShowModal() != EAppReturnType::Cancel)
412   Записывает в PackageName значение NewLayerDlg->GetAssetPath().ToString()
413   Записывает в FileName значение FName(*NewLayerDlg->GetAssetName().ToString())
416   Объявляет — ULandscapeLayerInfoObject* LayerInfo = UE::Landscape::CreateTargetLayerInfo(LayerName, PackageName, *FileName.ToString());
417   Если (LayerInfo == nullptr)
419     Возвращает FReply::Handled()
422   Вызывает LayerInfo->SetBlendMethod(GetDefault<ULandscapeSettings>()->GetTargetLayerDefaultBlendMethod(), /*bInModify = */false)
424   Объявляет — const UObject* LayerInfoAsUObject = LayerInfo;
425   Если (PropertyHandle_LayerInfo->SetValue(LayerInfoAsUObject) == FPropertyAccess::Success)
428     Объявляет — TArray<UObject*> Objects;
429     Вызывает Objects.Add(LayerInfo)
430     Вызывает GEditor->SyncBrowserToObjects(Objects)
434 Возвращает FReply::Handled()
```

<a id="sym-1050230"></a>

## FLandscapeEditorStructCustomization_FLandscapeImportLayer::GetLayerInfoAssignVisibility

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_ImportLayers.cpp, строка 437 · function

```
EVisibility FLandscapeEditorStructCustomization_FLandscapeImportLayer::GetLayerInfoAssignVisibility()
```

AST · строки 437–440

```
439 Возвращает IsToolActive("ImportExport") ? EVisibility::Collapsed : EVisibility::Visible
```

<a id="sym-1050231"></a>

## FLandscapeEditorStructCustomization_FLandscapeImportLayer::GetImportLayerVisibility

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_ImportLayers.cpp, строка 442 · function

```
EVisibility FLandscapeEditorStructCustomization_FLandscapeImportLayer::GetImportLayerVisibility()
```

AST · строки 442–462

```
444 Если (IsToolActive("ImportExport"))
446   Возвращает EVisibility::Visible
449 Если (IsToolActive("NewLandscape"))
451   Объявляет — FEdModeLandscape* LandscapeEdMode = GetEditorMode();
452   Если (LandscapeEdMode != nullptr)
454     Если (LandscapeEdMode->NewLandscapePreviewMode == ENewLandscapePreviewMode::ImportLandscape)
456       Возвращает EVisibility::Visible
461 Возвращает EVisibility::Collapsed
```

<a id="sym-1050232"></a>

## FLandscapeEditorStructCustomization_FLandscapeImportLayer::GetErrorVisibility

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_ImportLayers.cpp, строка 464 · function

```
EVisibility FLandscapeEditorStructCustomization_FLandscapeImportLayer::GetErrorVisibility(TSharedRef<IPropertyHandle> PropertyHandle_ImportResult)
```

AST · строки 464–480

```
466 Объявляет — ELandscapeImportResult WeightmapImportResult;
467 Объявляет — FPropertyAccess::Result Result = PropertyHandle_ImportResult->GetValue((uint8&)WeightmapImportResult);
469 Если (Result == FPropertyAccess::Fail || Result == FPropertyAccess::MultipleValues)
472   Возвращает EVisibility::Visible
475 Если (WeightmapImportResult != ELandscapeImportResult::Success)
477   Возвращает EVisibility::Visible
479 Возвращает EVisibility::Collapsed
```

<a id="sym-1050233"></a>

## FLandscapeEditorStructCustomization_FLandscapeImportLayer::GetErrorColor

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_ImportLayers.cpp, строка 482 · function

```
FSlateColor FLandscapeEditorStructCustomization_FLandscapeImportLayer::GetErrorColor(TSharedRef<IPropertyHandle> PropertyHandle_ImportResult)
```

AST · строки 482–505

```
484 Объявляет — ELandscapeImportResult WeightmapImportResult;
485 Объявляет — FPropertyAccess::Result Result = PropertyHandle_ImportResult->GetValue((uint8&)WeightmapImportResult);
487 Если (Result == FPropertyAccess::Fail || Result == FPropertyAccess::MultipleValues)
490   Возвращает FCoreStyle::Get().GetColor("ErrorReporting.BackgroundColor")
493 Выбор ветви — switch (WeightmapImportResult)
495   Ветка ELandscapeImportResult::Success
496     Возвращает FCoreStyle::Get().GetColor("InfoReporting.BackgroundColor")
497   Ветка ELandscapeImportResult::Warning
498     Возвращает FCoreStyle::Get().GetColor("ErrorReporting.WarningBackgroundColor")
499   Ветка ELandscapeImportResult::Error
500     Возвращает FCoreStyle::Get().GetColor("ErrorReporting.BackgroundColor")
501   Ветка default
502     Вызывает check(0)
503     Возвращает FSlateColor()
```

<a id="sym-1050234"></a>

## FLandscapeEditorStructCustomization_FLandscapeImportLayer::GetErrorText

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_ImportLayers.cpp, строка 507 · function

```
FText FLandscapeEditorStructCustomization_FLandscapeImportLayer::GetErrorText(TSharedRef<IPropertyHandle> PropertyHandle_ErrorMessage)
```

AST · строки 507–521

```
509 Объявляет — FText ErrorMessage;
510 Объявляет — FPropertyAccess::Result Result = PropertyHandle_ErrorMessage->GetValue(ErrorMessage);
511 Если (Result == FPropertyAccess::Fail)
513   Возвращает LOCTEXT("Import_LayerUnknownError", "Unknown Error")
515 Иначе
515   Если (Result == FPropertyAccess::MultipleValues)
517     Возвращает NSLOCTEXT("PropertyEditor", "MultipleValues", "Multiple Values")
520 Возвращает ErrorMessage
```

<a id="sym-1050235"></a>

## FLandscapeEditorStructCustomization_FLandscapeImportLayer::IsImportLayerSelected

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_ImportLayers.cpp, строка 523 · function

```
bool FLandscapeEditorStructCustomization_FLandscapeImportLayer::IsImportLayerSelected(TSharedRef<IPropertyHandle> PropertyHandle_Selected,TSharedRef<IPropertyHandle> PropertyHandle_LayerInfo)
```

AST · строки 523–539

```
525 Если (IsToolActive("ImportExport"))
528   Если (!IsValidLayerInfo(PropertyHandle_LayerInfo))
530     Возвращает false
533   Объявляет — bool bSelected;
534   Объявляет — FPropertyAccess::Result Result = PropertyHandle_Selected->GetValue(bSelected);
535   Возвращает Result == FPropertyAccess::Success ? bSelected : false
538 Возвращает true
```

<a id="sym-1050236"></a>

## FLandscapeEditorStructCustomization_FLandscapeImportLayer::GetImportLayerSelectedCheckState

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_ImportLayers.cpp, строка 541 · function

```
ECheckBoxState FLandscapeEditorStructCustomization_FLandscapeImportLayer::GetImportLayerSelectedCheckState(TSharedRef<IPropertyHandle> PropertyHandle_Selected,TSharedRef<IPropertyHandle> PropertyHandle_LayerInfo)
```

AST · строки 541–544

```
543 Возвращает IsImportLayerSelected(PropertyHandle_Selected, PropertyHandle_LayerInfo) ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-1050237"></a>

## FLandscapeEditorStructCustomization_FLandscapeImportLayer::GetImportLayerSelectedToolTip

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_ImportLayers.cpp, строка 546 · function

```
FText FLandscapeEditorStructCustomization_FLandscapeImportLayer::GetImportLayerSelectedToolTip(TSharedRef<IPropertyHandle> PropertyHandle_Selected,TSharedRef<IPropertyHandle> PropertyHandle_LayerInfo)
```

AST · строки 546–554

```
548 Если (!IsValidLayerInfo(PropertyHandle_LayerInfo))
550   Возвращает LOCTEXT("InvalidLayerInfo", "This layer doesn't have a valid LayerInfo object assigned.")
553 Возвращает FText()
```

<a id="sym-1050238"></a>

## FLandscapeEditorStructCustomization_FLandscapeImportLayer::OnImportLayerSelectedCheckStateChanged

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_ImportLayers.cpp, строка 556 · function

```
void FLandscapeEditorStructCustomization_FLandscapeImportLayer::OnImportLayerSelectedCheckStateChanged(ECheckBoxState CheckState,TSharedRef<IPropertyHandle> PropertyHandle_Selected)
```

Передаёт управление PropertyHandle_Selected->SetValue с аргументами CheckState == ECheckBoxState::Checked, EPropertyValueSetFlags::NotTransactable. Сам вызов записан как отдельная инструкция.

AST · строки 556–559

```
558 Вызывает PropertyHandle_Selected->SetValue(CheckState == ECheckBoxState::Checked, EPropertyValueSetFlags::NotTransactable)
```

<a id="sym-1050239"></a>

## FLandscapeEditorStructCustomization_FLandscapeImportLayer::MakeInstance

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_ImportLayers.h, строка 17 · prototype

```
TSharedRef<IPropertyTypeCustomization> FLandscapeEditorStructCustomization_FLandscapeImportLayer::MakeInstance()
```

[Разбор связанной реализации](symbols-1051.md#sym-1050205)

<a id="sym-1050240"></a>

## FLandscapeEditorStructCustomization_FLandscapeImportLayer::CustomizeHeader

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_ImportLayers.h, строка 19 · prototype

```
void FLandscapeEditorStructCustomization_FLandscapeImportLayer::CustomizeHeader(TSharedRef<IPropertyHandle> StructPropertyHandle,class FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

[Разбор связанной реализации](symbols-1051.md#sym-1050207)

<a id="sym-1050241"></a>

## FLandscapeEditorStructCustomization_FLandscapeImportLayer::CustomizeChildren

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_ImportLayers.h, строка 20 · prototype

```
void FLandscapeEditorStructCustomization_FLandscapeImportLayer::CustomizeChildren(TSharedRef<IPropertyHandle> StructPropertyHandle,class IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

[Разбор связанной реализации](symbols-1051.md#sym-1050208)

<a id="sym-1050242"></a>

## FLandscapeEditorStructCustomization_FLandscapeImportLayer::OnImportWeightmapFilenameChanged

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_ImportLayers.h, строка 23 · prototype

```
void FLandscapeEditorStructCustomization_FLandscapeImportLayer::OnImportWeightmapFilenameChanged()
```

[Разбор связанной реализации](symbols-1051.md#sym-1050222)

<a id="sym-1050243"></a>

## FLandscapeEditorStructCustomization_FLandscapeImportLayer::OnLayerFilenameButtonClicked

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_ImportLayers.h, строка 24 · prototype

```
FReply FLandscapeEditorStructCustomization_FLandscapeImportLayer::OnLayerFilenameButtonClicked(TSharedRef<IPropertyHandle> PropertyHandle_LayerFilename)
```

[Разбор связанной реализации](symbols-1051.md#sym-1050223)

<a id="sym-1050244"></a>

## FLandscapeEditorStructCustomization_FLandscapeImportLayer::ShouldFilterLayerInfo

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_ImportLayers.h, строка 25 · prototype

```
bool FLandscapeEditorStructCustomization_FLandscapeImportLayer::ShouldFilterLayerInfo(const struct FAssetData & AssetData,FName LayerName)
```

[Разбор связанной реализации](symbols-1051.md#sym-1050224)

<a id="sym-1050245"></a>

## FLandscapeEditorStructCustomization_FLandscapeImportLayer::GetImportLayerCreateVisibility

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_ImportLayers.h, строка 27 · prototype

```
EVisibility FLandscapeEditorStructCustomization_FLandscapeImportLayer::GetImportLayerCreateVisibility(TSharedRef<IPropertyHandle> PropertyHandle_LayerInfo)
```

[Разбор связанной реализации](symbols-1051.md#sym-1050226)

<a id="sym-1050246"></a>

## FLandscapeEditorStructCustomization_FLandscapeImportLayer::OnGetImportLayerCreateMenu

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_ImportLayers.h, строка 28 · prototype

```
TSharedRef<SWidget> FLandscapeEditorStructCustomization_FLandscapeImportLayer::OnGetImportLayerCreateMenu(TSharedRef<IPropertyHandle> PropertyHandle_LayerInfo,FName LayerName)
```

Реализация для этой записи пока не установлена.

<a id="sym-1050247"></a>

## FLandscapeEditorStructCustomization_FLandscapeImportLayer::OnImportLayerCreateClicked

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_ImportLayers.h, строка 29 · prototype

```
FReply FLandscapeEditorStructCustomization_FLandscapeImportLayer::OnImportLayerCreateClicked(const TSharedRef<IPropertyHandle> PropertyHandle_LayerInfo,FName LayerName)
```

[Разбор связанной реализации](symbols-1051.md#sym-1050229)

<a id="sym-1050248"></a>

## FLandscapeEditorStructCustomization_FLandscapeImportLayer::GetImportLayerSelectionVisibility

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_ImportLayers.h, строка 30 · prototype

```
EVisibility FLandscapeEditorStructCustomization_FLandscapeImportLayer::GetImportLayerSelectionVisibility()
```

[Разбор связанной реализации](symbols-1051.md#sym-1050225)

<a id="sym-1050249"></a>

## FLandscapeEditorStructCustomization_FLandscapeImportLayer::GetImportExportVisibility

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_ImportLayers.h, строка 31 · prototype

```
EVisibility FLandscapeEditorStructCustomization_FLandscapeImportLayer::GetImportExportVisibility(bool bImport)
```

[Разбор связанной реализации](symbols-1051.md#sym-1050228)

<a id="sym-1050250"></a>

## FLandscapeEditorStructCustomization_FLandscapeImportLayer::GetLayerInfoAssignVisibility

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_ImportLayers.h, строка 33 · prototype

```
EVisibility FLandscapeEditorStructCustomization_FLandscapeImportLayer::GetLayerInfoAssignVisibility()
```

[Разбор связанной реализации](symbols-1051.md#sym-1050230)

<a id="sym-1050251"></a>

## FLandscapeEditorStructCustomization_FLandscapeImportLayer::GetImportLayerVisibility

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_ImportLayers.h, строка 34 · prototype

```
EVisibility FLandscapeEditorStructCustomization_FLandscapeImportLayer::GetImportLayerVisibility()
```

[Разбор связанной реализации](symbols-1051.md#sym-1050231)

<a id="sym-1050252"></a>

## FLandscapeEditorStructCustomization_FLandscapeImportLayer::GetErrorVisibility

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_ImportLayers.h, строка 35 · prototype

```
EVisibility FLandscapeEditorStructCustomization_FLandscapeImportLayer::GetErrorVisibility(TSharedRef<IPropertyHandle> PropertyHandle_ImportResult)
```

[Разбор связанной реализации](symbols-1051.md#sym-1050232)

<a id="sym-1050253"></a>

## FLandscapeEditorStructCustomization_FLandscapeImportLayer::GetErrorColor

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_ImportLayers.h, строка 36 · prototype

```
FSlateColor FLandscapeEditorStructCustomization_FLandscapeImportLayer::GetErrorColor(TSharedRef<IPropertyHandle> PropertyHandle_ImportResult)
```

[Разбор связанной реализации](symbols-1051.md#sym-1050233)

<a id="sym-1050254"></a>

## FLandscapeEditorStructCustomization_FLandscapeImportLayer::GetErrorText

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_ImportLayers.h, строка 37 · prototype

```
FText FLandscapeEditorStructCustomization_FLandscapeImportLayer::GetErrorText(TSharedRef<IPropertyHandle> PropertyHandle_ErrorMessage)
```

[Разбор связанной реализации](symbols-1051.md#sym-1050234)

<a id="sym-1050255"></a>

## FLandscapeEditorStructCustomization_FLandscapeImportLayer::OnResetFilePathButtonClicked

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_ImportLayers.h, строка 39 · prototype

```
void FLandscapeEditorStructCustomization_FLandscapeImportLayer::OnResetFilePathButtonClicked(TSharedRef<IPropertyHandle> PropertyHandle_LayerInfo,TSharedRef<IPropertyHandle> PropertyHandle_Selected,TSharedRef<IPropertyHandle> PropertyHandle_SourceFilePath,TSharedRef<IPropertyHandle> PropertyHandle_ExportFilePath)
```

[Разбор связанной реализации](symbols-1051.md#sym-1050220)

<a id="sym-1050256"></a>

## FLandscapeEditorStructCustomization_FLandscapeImportLayer::IsResetFilePathButtonShown

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_ImportLayers.h, строка 40 · prototype

```
bool FLandscapeEditorStructCustomization_FLandscapeImportLayer::IsResetFilePathButtonShown(TSharedRef<IPropertyHandle> PropertyHandle_Selected,TSharedRef<IPropertyHandle> PropertyHandle_SourceFilePath,TSharedRef<IPropertyHandle> PropertyHandle_ExportFilePath)
```

[Разбор связанной реализации](symbols-1051.md#sym-1050221)

<a id="sym-1050257"></a>

## FLandscapeEditorStructCustomization_FLandscapeImportLayer::IsImportLayerSelected

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_ImportLayers.h, строка 41 · prototype

```
bool FLandscapeEditorStructCustomization_FLandscapeImportLayer::IsImportLayerSelected(TSharedRef<IPropertyHandle> PropertyHandle_Selected,TSharedRef<IPropertyHandle> PropertyHandle_LayerInfo)
```

[Разбор связанной реализации](symbols-1051.md#sym-1050235)

<a id="sym-1050258"></a>

## FLandscapeEditorStructCustomization_FLandscapeImportLayer::GetImportLayerSelectedCheckState

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_ImportLayers.h, строка 42 · prototype

```
ECheckBoxState FLandscapeEditorStructCustomization_FLandscapeImportLayer::GetImportLayerSelectedCheckState(TSharedRef<IPropertyHandle> PropertyHandle_Selected,TSharedRef<IPropertyHandle> PropertyHandle_LayerInfo)
```

[Разбор связанной реализации](symbols-1051.md#sym-1050236)

<a id="sym-1050259"></a>

## FLandscapeEditorStructCustomization_FLandscapeImportLayer::OnImportLayerSelectedCheckStateChanged

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_ImportLayers.h, строка 43 · prototype

```
void FLandscapeEditorStructCustomization_FLandscapeImportLayer::OnImportLayerSelectedCheckStateChanged(ECheckBoxState CheckState,TSharedRef<IPropertyHandle> PropertyHandle_Selected)
```

[Разбор связанной реализации](symbols-1051.md#sym-1050238)

<a id="sym-1050260"></a>

## FLandscapeEditorStructCustomization_FLandscapeImportLayer::GetImportLayerSelectedToolTip

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_ImportLayers.h, строка 44 · prototype

```
FText FLandscapeEditorStructCustomization_FLandscapeImportLayer::GetImportLayerSelectedToolTip(TSharedRef<IPropertyHandle> PropertyHandle_Selected,TSharedRef<IPropertyHandle> PropertyHandle_LayerInfo)
```

[Разбор связанной реализации](symbols-1051.md#sym-1050237)

<a id="sym-1050261"></a>

## FLandscapeEditorStructCustomization_FLandscapeImportLayer::IsValidLayerInfo

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_ImportLayers.h, строка 45 · prototype

```
bool FLandscapeEditorStructCustomization_FLandscapeImportLayer::IsValidLayerInfo(TSharedRef<IPropertyHandle> PropertyHandle_LayerInfo)
```

[Разбор связанной реализации](symbols-1051.md#sym-1050227)

<a id="sym-1050262"></a>

## FLandscapeEditorStructCustomization_FLandscapeImportLayer::IsImporting

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_ImportLayers.h, строка 46 · prototype

```
bool FLandscapeEditorStructCustomization_FLandscapeImportLayer::IsImporting()
```

[Разбор связанной реализации](symbols-1051.md#sym-1050206)

<a id="sym-1050263"></a>

## FLandscapeEditorDetailCustomization_LayersBrushStack::MakeInstance

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_LayersBrushStack.cpp, строка 37 · function

```
TSharedRef<IDetailCustomization> FLandscapeEditorDetailCustomization_LayersBrushStack::MakeInstance()
```

Возвращает результат MakeShareable с аргументами new FLandscapeEditorDetailCustomization_LayersBrushStack. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 37–40

```
39 Возвращает MakeShareable(new FLandscapeEditorDetailCustomization_LayersBrushStack)
```

<a id="sym-1050264"></a>

## FLandscapeEditorDetailCustomization_LayersBrushStack::CustomizeDetails

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_LayersBrushStack.cpp, строка 43 · function

```
BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION void FLandscapeEditorDetailCustomization_LayersBrushStack::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 43–55

```
45 Объявляет — FEdModeLandscape* LandscapeEdMode = GetEditorMode();
46 Если (LandscapeEdMode && LandscapeEdMode->GetLandscape() && (LandscapeEdMode->CurrentToolMode != nullptr) && (FName(LandscapeEdMode->CurrentTool->GetToolName()) != TEXT("Mask")))
51   Объявляет — IDetailCategoryBuilder& LayerCategory = DetailBuilder.EditCategory(FName("Edit Layer Blueprint Brushes"));
53   Вызывает LayerCategory.AddCustomBuilder(MakeShareable(new FLandscapeEditorCustomNodeBuilder_LayersBrushStack(DetailBuilder.GetThumbnailPool().ToSharedRef())))
```

<a id="sym-1050265"></a>

## FLandscapeEditorCustomNodeBuilder_LayersBrushStack::GetEditorMode

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_LayersBrushStack.cpp, строка 60 · function

```
END_SLATE_FUNCTION_BUILD_OPTIMIZATION FEdModeLandscape * FLandscapeEditorCustomNodeBuilder_LayersBrushStack::GetEditorMode()
```

AST · строки 60–63

```
62 Возвращает (FEdModeLandscape*)GLevelEditorModeTools().GetActiveMode(FBuiltinEditorModes::EM_Landscape)
```

<a id="sym-1050266"></a>

## FLandscapeEditorCustomNodeBuilder_LayersBrushStack::FLandscapeEditorCustomNodeBuilder_LayersBrushStack

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_LayersBrushStack.cpp, строка 65 · function

```
FLandscapeEditorCustomNodeBuilder_LayersBrushStack::FLandscapeEditorCustomNodeBuilder_LayersBrushStack(TSharedRef<FAssetThumbnailPool> InThumbnailPool)
```

AST · строки 65–68

```
66 Инициализирует — : ThumbnailPool(InThumbnailPool)
67 Пустое тело функции.
```

<a id="sym-1050267"></a>

## FLandscapeEditorCustomNodeBuilder_LayersBrushStack::~FLandscapeEditorCustomNodeBuilder_LayersBrushStack

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_LayersBrushStack.cpp, строка 70 · function

```
FLandscapeEditorCustomNodeBuilder_LayersBrushStack::~FLandscapeEditorCustomNodeBuilder_LayersBrushStack()
```

AST · строки 70–73

```
71 Пустое тело функции.
```

<a id="sym-1050268"></a>

## FLandscapeEditorCustomNodeBuilder_LayersBrushStack::SetOnRebuildChildren

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_LayersBrushStack.cpp, строка 75 · function

```
void FLandscapeEditorCustomNodeBuilder_LayersBrushStack::SetOnRebuildChildren(FSimpleDelegate InOnRegenerateChildren)
```

AST · строки 75–77

```
76 Пустое тело функции.
```

<a id="sym-1050269"></a>

## FLandscapeEditorCustomNodeBuilder_LayersBrushStack::GenerateHeaderRowContent

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_LayersBrushStack.cpp, строка 79 · function

```
void FLandscapeEditorCustomNodeBuilder_LayersBrushStack::GenerateHeaderRowContent(FDetailWidgetRow & NodeRow)
```

AST · строки 79–81

```
80 Пустое тело функции.
```

<a id="sym-1050270"></a>

## FLandscapeEditorCustomNodeBuilder_LayersBrushStack::GenerateChildContent

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_LayersBrushStack.cpp, строка 84 · function

```
BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION void FLandscapeEditorCustomNodeBuilder_LayersBrushStack::GenerateChildContent(IDetailChildrenBuilder & ChildrenBuilder)
```

AST · строки 84–139

```
86 Если (FEdModeLandscape* LandscapeEdMode = GetEditorMode(); LandscapeEdMode && LandscapeEdMode->CurrentToolMode)
88   Объявляет — const int32 BrushCount = LandscapeEdMode->GetBrushesForCurrentLayer().Num();
89   Объявляет — const ULandscapeEditLayerBase* EditLayer = LandscapeEdMode->GetCurrentEditLayerConst();
90   Вызывает check(EditLayer != nullptr)
92   Объявляет — TSharedPtr<SDragAndDropVerticalBox> BrushesList = SNew(SDragAndDropVerticalBox) .OnCanAcceptDropAdvanced(this, &FLandscapeEditorCustomNodeBuilder_LayersBrushStack::HandleCanAcceptDrop) .OnAcceptDrop(this, &FLandscapeEditorCustomNodeBuilder_LayersBrushStack::HandleAcceptDrop) .OnDragDetected(this, &FLandscapeEditorCustomNodeBuilder_LayersBrushStack::HandleDragDetected);
97   Вызывает BrushesList->SetDropIndicator_Above(*FAppStyle::GetBrush("LandscapeEditor.TargetList.DropZone.Above"))
98   Вызывает BrushesList->SetDropIndicator_Below(*FAppStyle::GetBrush("LandscapeEditor.TargetList.DropZone.Below"))
100   Объявляет — const TSharedPtr<SWidget> BrushesListWidget = SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .VAlign(VAlign_Center) .Padding(0, 2) [ BrushesList.ToSharedRef() ];
110   Объявляет — const FText DisabledToolTip = FText::Format(LOCTEXT("LandscapeEditLayerBlueprintBrushes_Disabled", "The type of layer {0} ({1}) doesn't support blueprint brushes."), FText::FromName(EditLayer->GetName()), EditLayer->GetClass()->GetDisplayNameText());
113   Объявляет — const TSharedPtr<SWidget> ErrorMessage = SNew(SMultiLineEditableTextBox) .IsReadOnly(true) .Font(IDetailLayoutBuilder::GetDetailFontBold()) .BackgroundColor(FAppStyle::GetColor("ErrorReporting.WarningBackgroundColor")) .Text(DisabledToolTip) .AutoWrapText(true);
120   Операция — ChildrenBuilder.AddCustomRow(LOCTEXT("LandscapeEditLayerBlueprintBrushes", "Edit Layer Blueprint Brushes")) .WholeRowContent() [ EditLayer->SupportsBlueprintBrushes() ? BrushesListWidget.ToSharedRef() : ErrorMessage.ToSharedRef() ]
126   Цикл — for (int32 i = 0; i < BrushCount; ++i)
128     Объявляет — TSharedPtr<SWidget> GeneratedRowWidget = GenerateRow(i);
129     Если (GeneratedRowWidget.IsValid())
131       Операция — BrushesList->AddSlot() .AutoHeight() [ GeneratedRowWidget.ToSharedRef() ]
```

<a id="sym-1050271"></a>

## FLandscapeEditorCustomNodeBuilder_LayersBrushStack::GenerateRow

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_LayersBrushStack.cpp, строка 143 · function

```
END_SLATE_FUNCTION_BUILD_OPTIMIZATION BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION TSharedPtr<SWidget> FLandscapeEditorCustomNodeBuilder_LayersBrushStack::GenerateRow(int32 InBrushIndex)
```

AST · строки 143–243

```
145 Объявляет — FEdModeLandscape* LandscapeEdMode = GetEditorMode();
146 Объявляет — TSharedPtr<SWidget> RowWidget = SNew(SLandscapeEditorSelectableBorder) .Padding(FMargin(8.0f, 0.f)) .VAlign(VAlign_Center) .OnContextMenuOpening(this, &FLandscapeEditorCustomNodeBuilder_LayersBrushStack::OnBrushContextMenuOpening, InBrushIndex) .OnSelected(this, &FLandscapeEditorCustomNodeBuilder_LayersBrushStack::OnBrushSelectionChanged, InBrushIndex) .IsSelected(TAttribute<bool>::Create(TAttribute<bool>::FGetter::CreateSP(this, &FLandscapeEditorCustomNodeBuilder_LayersBrushStack::IsBrushSelected, InBrushIndex))) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(SButton) .ContentPadding(0.0f) .ButtonStyle(FAppStyle::Get(), "NoBorder") .OnClicked(this, &FLandscapeEditorCustomNodeBuilder_LayersBrushStack::OnToggleVisibility, InBrushIndex) .ToolTipText(LOCTEXT("LandscapeBrushVisibility", "Toggle Brush Visibility")) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .Content() [ SNew(SImage) .Image(this, &FLandscapeEditorCustomNodeBuilder_LayersBrushStack::GetVisibilityBrush, InBrushIndex) ] ] +SHorizontalBox::Slot() .VAlign(VAlign_Center) .Padding(4, 0) [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .VAlign(VAlign_Center) .Padding(0, 2) [ SNew(STextBlock) .ColorAndOpacity(TAttribute<FSlateColor>::Create(TAttribute<FSlateColor>::FGetter::CreateSP(this, &FLandscapeEditorCustomNodeBuilder_LayersBrushStack::GetBrushTextColor, InBrushIndex))) .Text(this, &FLandscapeEditorCustomNodeBuilder_LayersBrushStack::GetBrushText, InBrushIndex) .IsEnabled(true) ] ] + SHorizontalBox::Slot() .AutoWidth() .Padding(0, 0, 4, 0) .VAlign(VAlign_Center) [ SNew(SCheckBox) .Style(FAppStyle::Get(), "ToggleButtonCheckbox") .IsChecked_Lambda([InBrushIndex, this]() { return this->IsAffectingHeightmap(InBrushIndex) ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; }) .OnCheckStateChanged_Raw(this, &FLandscapeEditorCustomNodeBuilder_LayersBrushStack::OnToggleAffectsHeightmap, InBrushIndex) .ToolTipText(LOCTEXT("LandscapeBrushAffectsHeightmap", "Toggle Affects Heightmap")) .HAlign(HAlign_Center) .Padding(FMargin(5.f, 3.f)) [ SNew(SImage) .ColorAndOpacity(FSlateColor::UseForeground()) .Image(this, &FLandscapeEditorCustomNodeBuilder_LayersBrushStack::GetAffectsHeightmapBrush, InBrushIndex) ] ] + SHorizontalBox::Slot() .AutoWidth() .Padding(0, 0, 4, 0) .VAlign(VAlign_Center) [ SNew(SCheckBox) .Style(FAppStyle::Get(), "ToggleButtonCheckbox") .IsChecked_Lambda([InBrushIndex, this]() { return this->IsAffectingWeightmap(InBrushIndex) ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; }) .OnCheckStateChanged_Raw(this, &FLandscapeEditorCustomNodeBuilder_LayersBrushStack::OnToggleAffectsWeightmap, InBrushIndex) .ToolTipText(LOCTEXT("LandscapeBrushAffectsWeightmap", "Toggle Affects Weightmap")) .HAlign(HAlign_Center) .Padding(FMargin(5.f, 3.f)) [ SNew(SImage) .ColorAndOpacity(FSlateColor::UseForeground()) .Image(this, &FLandscapeEditorCustomNodeBuilder_LayersBrushStack::GetAffectsWeightmapBrush, InBrushIndex) ] ] + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(SCheckBox) .Style(FAppStyle::Get(), "ToggleButtonCheckbox") .IsChecked_Lambda([InBrushIndex, this]() { return this->IsAffectingVisibilityLayer(InBrushIndex) ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; }) .OnCheckStateChanged_Raw(this, &FLandscapeEditorCustomNodeBuilder_LayersBrushStack::OnToggleAffectsVisibilityLayer, InBrushIndex) .ToolTipText(LOCTEXT("LandscapeBrushAffectsVisibilityLayer", "Toggle Affects Visibility Layer")) .HAlign(HAlign_Center) .Padding(FMargin(5.f, 3.f)) [ SNew(SImage) .ColorAndOpacity(FSlateColor::UseForeground()) .Image(this, &FLandscapeEditorCustomNodeBuilder_LayersBrushStack::GetAffectsVisibilityLayerBrush, InBrushIndex) ] ] ];
242 Возвращает RowWidget
```

<a id="sym-1050272"></a>

## FLandscapeEditorCustomNodeBuilder_LayersBrushStack::GenerateRow::__anon296c3f3e0102

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_LayersBrushStack.cpp, строка 194 · function

```
FLandscapeEditorCustomNodeBuilder_LayersBrushStack::GenerateRow::__anon296c3f3e0102()
```

Лямбда AST · строки 194–194

```
194 Захват лямбды — [InBrushIndex, this]
194 Возвращает this->IsAffectingHeightmap(InBrushIndex) ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-1050273"></a>

## FLandscapeEditorCustomNodeBuilder_LayersBrushStack::GenerateRow::__anon296c3f3e0202

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_LayersBrushStack.cpp, строка 212 · function

```
FLandscapeEditorCustomNodeBuilder_LayersBrushStack::GenerateRow::__anon296c3f3e0202()
```

Лямбда AST · строки 212–212

```
212 Захват лямбды — [InBrushIndex, this]
212 Возвращает this->IsAffectingWeightmap(InBrushIndex) ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-1050274"></a>

## FLandscapeEditorCustomNodeBuilder_LayersBrushStack::GenerateRow::__anon296c3f3e0302

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_LayersBrushStack.cpp, строка 229 · function

```
FLandscapeEditorCustomNodeBuilder_LayersBrushStack::GenerateRow::__anon296c3f3e0302()
```

Лямбда AST · строки 229–229

```
229 Захват лямбды — [InBrushIndex, this]
229 Возвращает this->IsAffectingVisibilityLayer(InBrushIndex) ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-1050275"></a>

## FLandscapeEditorCustomNodeBuilder_LayersBrushStack::OnBrushContextMenuOpening

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_LayersBrushStack.cpp, строка 246 · function

```
END_SLATE_FUNCTION_BUILD_OPTIMIZATION TSharedPtr<SWidget> FLandscapeEditorCustomNodeBuilder_LayersBrushStack::OnBrushContextMenuOpening(int32 InBrushIndex)
```

AST · строки 246–302

```
249 Объявляет — TArray<ALandscapeBlueprintBrushBase*> CurrentBrushes = GetBrushes();
250 Если (CurrentBrushes.IsValidIndex(InBrushIndex))
252   Объявляет — ALandscapeBlueprintBrushBase* CurrentBrush = CurrentBrushes[InBrushIndex];
254   Объявляет — FMenuBuilder MenuBuilder(true, NULL);
255   Вызывает MenuBuilder.BeginSection("LandscapeEditorBrushActions", LOCTEXT("LandscapeEditorBrushActions.Heading", "Brushes"))
257   Объявляет — TSharedRef<FLandscapeEditorCustomNodeBuilder_LayersBrushStack> SharedThis = AsShared();
259   Если (CurrentBrush != nullptr)
262     Объявляет — FUIAction ShowOnlySelectedAction = FUIAction(FExecuteAction::CreateLambda([SharedThis, CurrentBrush] { const FScopedTransaction Transaction(LOCTEXT("LandscapeBrushShowOnlySelectedTransaction", "Show Only Selected Brush")); GetEditorMode()->ShowOnlySelectedBrush(CurrentBrush); }));
267     Вызывает MenuBuilder.AddMenuEntry(LOCTEXT("LandscapeBrushShowOnlySelected", "Show Only Selected"), LOCTEXT("LandscapeBrushShowOnlySelectedToolTip", "Hides all other brushes from the same layer"), FSlateIcon(), ShowOnlySelectedAction)
270     Объявляет — FUIAction ShowHideSelectedAction = FUIAction(FExecuteAction::CreateLambda([SharedThis, CurrentBrush] { SharedThis->OnToggleVisibility(CurrentBrush); }));
275     Объявляет — FText MenuText = CurrentBrush->IsVisible() ? LOCTEXT("LandscapeBrushHideSelected", "Hide Selected") : LOCTEXT("LandscapeBrushShowSelected", "Show Selected");
276     Вызывает MenuBuilder.AddMenuEntry(MenuText, LOCTEXT("LandscapeBrushToggleVisiblityToolTip", "Toggle brush visiblity"), FSlateIcon(), ShowHideSelectedAction)
278     Вызывает MenuBuilder.AddMenuSeparator()
281     Объявляет — FUIAction DuplicateAction = FUIAction(FExecuteAction::CreateLambda([SharedThis, CurrentBrush] { const FScopedTransaction Transaction(LOCTEXT("LandscapeBrushDuplicateTransaction", "Duplicate Brush")); GetEditorMode()->DuplicateBrush(CurrentBrush); }));
286     Вызывает MenuBuilder.AddMenuEntry(LOCTEXT("LandscapeBrushDuplicate", "Duplicate"), LOCTEXT("LandscapeBrushDuplicateToolTip", "Duplicate brush"), FSlateIcon(), DuplicateAction)
289     Объявляет — FUIAction RemoveAction = FUIAction(FExecuteAction::CreateLambda([SharedThis, InBrushIndex] { const FScopedTransaction Transaction(LOCTEXT("LandscapeBrushRemoveTransaction", "Remove Brush")); GetEditorMode()->RemoveBrushFromCurrentLayer(InBrushIndex); }));
294     Вызывает MenuBuilder.AddMenuEntry(LOCTEXT("LandscapeBrushRemove", "Remove"), LOCTEXT("LandscapeBrushRemoveToolTip", "Remove brush from selected edit layer"), FSlateIcon(), RemoveAction)
297   Вызывает MenuBuilder.EndSection()
298   Возвращает MenuBuilder.MakeWidget()
301 Возвращает nullptr
```

<a id="sym-1050276"></a>

## FLandscapeEditorCustomNodeBuilder_LayersBrushStack::OnBrushContextMenuOpening::__anon296c3f3e0402

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_LayersBrushStack.cpp, строка 263 · function

```
FLandscapeEditorCustomNodeBuilder_LayersBrushStack::OnBrushContextMenuOpening::__anon296c3f3e0402
```

Лямбда AST · строки 263–266

```
262 Захват лямбды — [SharedThis, CurrentBrush]
264 Объявляет — const FScopedTransaction Transaction(LOCTEXT("LandscapeBrushShowOnlySelectedTransaction", "Show Only Selected Brush"));
265 Вызывает GetEditorMode()->ShowOnlySelectedBrush(CurrentBrush)
```

<a id="sym-1050277"></a>

## FLandscapeEditorCustomNodeBuilder_LayersBrushStack::OnBrushContextMenuOpening::__anon296c3f3e0502

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_LayersBrushStack.cpp, строка 271 · function

```
FLandscapeEditorCustomNodeBuilder_LayersBrushStack::OnBrushContextMenuOpening::__anon296c3f3e0502
```

Лямбда AST · строки 271–273

```
270 Захват лямбды — [SharedThis, CurrentBrush]
272 Вызывает SharedThis->OnToggleVisibility(CurrentBrush)
```

<a id="sym-1050278"></a>

## FLandscapeEditorCustomNodeBuilder_LayersBrushStack::OnBrushContextMenuOpening::__anon296c3f3e0602

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_LayersBrushStack.cpp, строка 282 · function

```
FLandscapeEditorCustomNodeBuilder_LayersBrushStack::OnBrushContextMenuOpening::__anon296c3f3e0602
```

Лямбда AST · строки 282–285

```
281 Захват лямбды — [SharedThis, CurrentBrush]
283 Объявляет — const FScopedTransaction Transaction(LOCTEXT("LandscapeBrushDuplicateTransaction", "Duplicate Brush"));
284 Вызывает GetEditorMode()->DuplicateBrush(CurrentBrush)
```

<a id="sym-1050279"></a>

## FLandscapeEditorCustomNodeBuilder_LayersBrushStack::OnBrushContextMenuOpening::__anon296c3f3e0702

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_LayersBrushStack.cpp, строка 290 · function

```
FLandscapeEditorCustomNodeBuilder_LayersBrushStack::OnBrushContextMenuOpening::__anon296c3f3e0702
```

Лямбда AST · строки 290–293

```
289 Захват лямбды — [SharedThis, InBrushIndex]
291 Объявляет — const FScopedTransaction Transaction(LOCTEXT("LandscapeBrushRemoveTransaction", "Remove Brush"));
292 Вызывает GetEditorMode()->RemoveBrushFromCurrentLayer(InBrushIndex)
```

<a id="sym-1050280"></a>

## FLandscapeEditorCustomNodeBuilder_LayersBrushStack::OnToggleAffectsHeightmap

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_LayersBrushStack.cpp, строка 304 · function

```
void FLandscapeEditorCustomNodeBuilder_LayersBrushStack::OnToggleAffectsHeightmap(ECheckBoxState InCheckBoxState,int32 InBrushIndex)
```

AST · строки 304–316

```
306 Если ((InCheckBoxState != ECheckBoxState::Checked) && (InCheckBoxState != ECheckBoxState::Unchecked))
308   Завершает вызов без значения
311 Если (ALandscapeBlueprintBrushBase* Brush = GetBrush(InBrushIndex))
313   Объявляет — const FScopedTransaction Transaction(LOCTEXT("Landscape_Brush_AffectsHeightmap", "Set Brush Can Affect Heightmap"));
314   Вызывает Brush->SetCanAffectHeightmap(InCheckBoxState == ECheckBoxState::Checked)
```

<a id="sym-1050281"></a>

## FLandscapeEditorCustomNodeBuilder_LayersBrushStack::OnToggleAffectsWeightmap

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_LayersBrushStack.cpp, строка 318 · function

```
void FLandscapeEditorCustomNodeBuilder_LayersBrushStack::OnToggleAffectsWeightmap(ECheckBoxState InCheckBoxState,int32 InBrushIndex)
```

AST · строки 318–330

```
320 Если ((InCheckBoxState != ECheckBoxState::Checked) && (InCheckBoxState != ECheckBoxState::Unchecked))
322   Завершает вызов без значения
325 Если (ALandscapeBlueprintBrushBase* Brush = GetBrush(InBrushIndex))
327   Объявляет — const FScopedTransaction Transaction(LOCTEXT("Landscape_Brush_AffectsWeightmap", "Set Brush Can Affect Weightmap"));
328   Вызывает Brush->SetCanAffectWeightmap(InCheckBoxState == ECheckBoxState::Checked)
```

<a id="sym-1050282"></a>

## FLandscapeEditorCustomNodeBuilder_LayersBrushStack::OnToggleAffectsVisibilityLayer

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_LayersBrushStack.cpp, строка 332 · function

```
void FLandscapeEditorCustomNodeBuilder_LayersBrushStack::OnToggleAffectsVisibilityLayer(ECheckBoxState InCheckBoxState,int32 InBrushIndex)
```

AST · строки 332–344

```
334 Если ((InCheckBoxState != ECheckBoxState::Checked) && (InCheckBoxState != ECheckBoxState::Unchecked))
336   Завершает вызов без значения
339 Если (ALandscapeBlueprintBrushBase* Brush = GetBrush(InBrushIndex))
341   Объявляет — const FScopedTransaction Transaction(LOCTEXT("Landscape_Brush_AffectsVisibilityLayer", "Set Brush Can Affect Visibility Layer"));
342   Вызывает Brush->SetCanAffectVisibilityLayer(InCheckBoxState == ECheckBoxState::Checked)
```

<a id="sym-1050283"></a>

## FLandscapeEditorCustomNodeBuilder_LayersBrushStack::OnToggleVisibility

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_LayersBrushStack.cpp, строка 346 · function

```
FReply FLandscapeEditorCustomNodeBuilder_LayersBrushStack::OnToggleVisibility(int32 InBrushIndex)
```

AST · строки 346–353

```
348 Если (ALandscapeBlueprintBrushBase* Brush = GetBrush(InBrushIndex))
350   Вызывает OnToggleVisibility(Brush)
352 Возвращает FReply::Handled()
```

<a id="sym-1050284"></a>

## FLandscapeEditorCustomNodeBuilder_LayersBrushStack::OnToggleVisibility

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_LayersBrushStack.cpp, строка 355 · function

```
void FLandscapeEditorCustomNodeBuilder_LayersBrushStack::OnToggleVisibility(ALandscapeBlueprintBrushBase * Brush)
```

AST · строки 355–360

```
357 Объявляет — const FScopedTransaction Transaction(LOCTEXT("Landscape_Brush_SetVisibility", "Set Brush Visibility"));
358 Объявляет — bool bVisible = Brush->IsVisible();
359 Вызывает Brush->SetIsVisible(!bVisible)
```

<a id="sym-1050285"></a>

## FLandscapeEditorCustomNodeBuilder_LayersBrushStack::GetAffectsWeightmapBrush

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_LayersBrushStack.cpp, строка 362 · function

```
const FSlateBrush * FLandscapeEditorCustomNodeBuilder_LayersBrushStack::GetAffectsWeightmapBrush(int32 InBrushIndex) const
```

AST · строки 362–365

```
364 Возвращает IsAffectingWeightmap(InBrushIndex) ? FAppStyle::GetBrush("LandscapeEditor.Brush.AffectsWeightmap") : FAppStyle::GetBrush("LandscapeEditor.Brush.AffectsWeightmap.Disabled")
```

<a id="sym-1050286"></a>

## FLandscapeEditorCustomNodeBuilder_LayersBrushStack::IsAffectingWeightmap

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_LayersBrushStack.cpp, строка 367 · function

```
bool FLandscapeEditorCustomNodeBuilder_LayersBrushStack::IsAffectingWeightmap(int32 InBrushIndex) const
```

AST · строки 367–372

```
369 Объявляет — ALandscapeBlueprintBrushBase* Brush = GetBrush(InBrushIndex);
371 Возвращает Brush && Brush->CanAffectWeightmap()
```

<a id="sym-1050287"></a>

## FLandscapeEditorCustomNodeBuilder_LayersBrushStack::GetAffectsHeightmapBrush

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_LayersBrushStack.cpp, строка 374 · function

```
const FSlateBrush * FLandscapeEditorCustomNodeBuilder_LayersBrushStack::GetAffectsHeightmapBrush(int32 InBrushIndex) const
```

AST · строки 374–377

```
376 Возвращает IsAffectingHeightmap(InBrushIndex) ? FAppStyle::GetBrush("LandscapeEditor.Brush.AffectsHeightmap") : FAppStyle::GetBrush("LandscapeEditor.Brush.AffectsHeightmap.Disabled")
```

<a id="sym-1050288"></a>

## FLandscapeEditorCustomNodeBuilder_LayersBrushStack::IsAffectingHeightmap

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_LayersBrushStack.cpp, строка 379 · function

```
bool FLandscapeEditorCustomNodeBuilder_LayersBrushStack::IsAffectingHeightmap(int32 InBrushIndex) const
```

AST · строки 379–384

```
381 Объявляет — ALandscapeBlueprintBrushBase* Brush = GetBrush(InBrushIndex);
383 Возвращает Brush && Brush->CanAffectHeightmap()
```

<a id="sym-1050289"></a>

## FLandscapeEditorCustomNodeBuilder_LayersBrushStack::GetAffectsVisibilityLayerBrush

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_LayersBrushStack.cpp, строка 386 · function

```
const FSlateBrush * FLandscapeEditorCustomNodeBuilder_LayersBrushStack::GetAffectsVisibilityLayerBrush(int32 InBrushIndex) const
```

AST · строки 386–389

```
388 Возвращает IsAffectingVisibilityLayer(InBrushIndex) ? FAppStyle::GetBrush("LandscapeEditor.Brush.AffectsVisibilityLayer.Enabled") : FAppStyle::GetBrush("LandscapeEditor.Brush.AffectsVisibilityLayer.Disabled")
```

<a id="sym-1050290"></a>

## FLandscapeEditorCustomNodeBuilder_LayersBrushStack::IsAffectingVisibilityLayer

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_LayersBrushStack.cpp, строка 391 · function

```
bool FLandscapeEditorCustomNodeBuilder_LayersBrushStack::IsAffectingVisibilityLayer(int32 InBrushIndex) const
```

AST · строки 391–396

```
393 Объявляет — ALandscapeBlueprintBrushBase* Brush = GetBrush(InBrushIndex);
395 Возвращает Brush && Brush->CanAffectVisibilityLayer()
```

<a id="sym-1050291"></a>

## FLandscapeEditorCustomNodeBuilder_LayersBrushStack::GetVisibilityBrush

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_LayersBrushStack.cpp, строка 398 · function

```
const FSlateBrush * FLandscapeEditorCustomNodeBuilder_LayersBrushStack::GetVisibilityBrush(int32 InBrushIndex) const
```

AST · строки 398–403

```
400 Объявляет — ALandscapeBlueprintBrushBase* Brush = GetBrush(InBrushIndex);
401 Объявляет — bool bIsVisible = Brush && Brush->IsVisible();
402 Возвращает bIsVisible ? FAppStyle::GetBrush("Level.VisibleIcon16x") : FAppStyle::GetBrush("Level.NotVisibleIcon16x")
```

<a id="sym-1050292"></a>

## FLandscapeEditorCustomNodeBuilder_LayersBrushStack::IsBrushEnabled

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_LayersBrushStack.cpp, строка 405 · function

```
bool FLandscapeEditorCustomNodeBuilder_LayersBrushStack::IsBrushEnabled(int32 InBrushIndex) const
```

AST · строки 405–413

```
407 Объявляет — ALandscapeBlueprintBrushBase* Brush = GetBrush(InBrushIndex);
408 Объявляет — const FEdModeLandscape* LandscapeEdMode = GetEditorMode();
409 Возвращает Brush && ((Brush->CanAffectHeightmap() && LandscapeEdMode->CurrentToolTarget.TargetType == ELandscapeToolTargetType::Heightmap) || (Brush->CanAffectWeightmap() && LandscapeEdMode->CurrentToolTarget.TargetType == ELandscapeToolTargetType::Weightmap) || (Brush->CanAffectVisibilityLayer() && LandscapeEdMode->CurrentToolTarget.TargetType == ELandscapeToolTargetType::Visibility))
```

<a id="sym-1050293"></a>

## FLandscapeEditorCustomNodeBuilder_LayersBrushStack::IsBrushSelected

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_LayersBrushStack.cpp, строка 415 · function

```
bool FLandscapeEditorCustomNodeBuilder_LayersBrushStack::IsBrushSelected(int32 InBrushIndex) const
```

AST · строки 415–419

```
417 Объявляет — ALandscapeBlueprintBrushBase* Brush = GetBrush(InBrushIndex);
418 Возвращает Brush && Brush->IsSelected()
```

<a id="sym-1050294"></a>

## FLandscapeEditorCustomNodeBuilder_LayersBrushStack::OnBrushSelectionChanged

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_LayersBrushStack.cpp, строка 421 · function

```
void FLandscapeEditorCustomNodeBuilder_LayersBrushStack::OnBrushSelectionChanged(int32 InBrushIndex)
```

AST · строки 421–444

```
423 Объявляет — FEdModeLandscape* LandscapeEdMode = GetEditorMode();
424 Если (!LandscapeEdMode || !LandscapeEdMode->CurrentToolMode)
426   Завершает вызов без значения
429 Объявляет — const FName CurrentToolName = LandscapeEdMode->CurrentTool->GetToolName();
430 Объявляет — const FName BlueprintBrushTool = TEXT("BlueprintBrush");
431 Объявляет — bool bSwitchTool = CurrentToolName != BlueprintBrushTool;
433 Объявляет — ALandscapeBlueprintBrushBase* Brush = GetBrush(InBrushIndex);
434 Если (Brush != nullptr)
436   Объявляет — FScopedTransaction Transaction(LOCTEXT("LandscapeBrushSelect", "Brush selection"));
437   Если (bSwitchTool)
439     Вызывает LandscapeEdMode->SetCurrentTool(BlueprintBrushTool)
441   Вызывает GEditor->SelectNone(true, true)
442   Вызывает GEditor->SelectActor(Brush, true, true)
```

<a id="sym-1050295"></a>

## FLandscapeEditorCustomNodeBuilder_LayersBrushStack::GetBrushText

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_LayersBrushStack.cpp, строка 446 · function

```
FText FLandscapeEditorCustomNodeBuilder_LayersBrushStack::GetBrushText(int32 InBrushIndex) const
```

AST · строки 446–454

```
448 Если (ALandscapeBlueprintBrushBase* Brush = GetBrush(InBrushIndex))
450   Возвращает FText::FromString(Brush->GetActorLabel())
453 Возвращает FText::FromName(NAME_None)
```

<a id="sym-1050296"></a>

## FLandscapeEditorCustomNodeBuilder_LayersBrushStack::GetBrushTextColor

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_LayersBrushStack.cpp, строка 456 · function

```
FSlateColor FLandscapeEditorCustomNodeBuilder_LayersBrushStack::GetBrushTextColor(int32 InBrushIndex) const
```

AST · строки 456–466

```
458 Объявляет — ALandscapeBlueprintBrushBase* Brush = GetBrush(InBrushIndex);
460 Если (Brush == nullptr)
462   Возвращает FSlateColor::UseSubduedForeground()
465 Возвращает IsBrushSelected(InBrushIndex) ? FStyleColors::ForegroundHover : FSlateColor::UseForeground()
```

<a id="sym-1050297"></a>

## FLandscapeEditorCustomNodeBuilder_LayersBrushStack::GetBrush

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_LayersBrushStack.cpp, строка 468 · function

```
ALandscapeBlueprintBrushBase * FLandscapeEditorCustomNodeBuilder_LayersBrushStack::GetBrush(int32 InBrushIndex) const
```

AST · строки 468–476

```
470 Если (FEdModeLandscape* LandscapeEdMode = GetEditorMode())
472   Возвращает LandscapeEdMode->GetBrushForCurrentLayer(InBrushIndex)
475 Возвращает nullptr
```

<a id="sym-1050298"></a>

## FLandscapeEditorCustomNodeBuilder_LayersBrushStack::GetBrushes

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_LayersBrushStack.cpp, строка 478 · function

```
TArray<ALandscapeBlueprintBrushBase * > FLandscapeEditorCustomNodeBuilder_LayersBrushStack::GetBrushes() const
```

AST · строки 478–486

```
480 Если (FEdModeLandscape* LandscapeEdMode = GetEditorMode())
482   Возвращает LandscapeEdMode->GetBrushesForCurrentLayer()
485 Возвращает TArray<ALandscapeBlueprintBrushBase*>()
```

<a id="sym-1050299"></a>

## FLandscapeEditorCustomNodeBuilder_LayersBrushStack::HandleDragDetected

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_LayersBrushStack.cpp, строка 488 · function

```
FReply FLandscapeEditorCustomNodeBuilder_LayersBrushStack::HandleDragDetected(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent,int32 SlotIndex,SVerticalBox::FSlot * Slot)
```

AST · строки 488–506

```
490 Если (FEdModeLandscape* LandscapeEdMode = GetEditorMode())
492   Если (const ULandscapeEditLayerBase* EditLayer = LandscapeEdMode->GetCurrentEditLayerConst())
494     Объявляет — const TArray<ALandscapeBlueprintBrushBase*>& BrushStack = LandscapeEdMode->GetBrushesForCurrentLayer();
495     Если (!EditLayer->IsLocked() && BrushStack.IsValidIndex(SlotIndex))
497       Объявляет — TSharedPtr<SWidget> Row = GenerateRow(SlotIndex);
498       Если (Row.IsValid())
500         Возвращает FReply::Handled().BeginDragDrop(FLandscapeBrushDragDropOp::New(SlotIndex, Slot, Row))
505 Возвращает FReply::Unhandled()
```

<a id="sym-1050300"></a>

## FLandscapeEditorCustomNodeBuilder_LayersBrushStack::HandleCanAcceptDrop

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_LayersBrushStack.cpp, строка 508 · function

```
TOptional<SDragAndDropVerticalBox::EItemDropZone> FLandscapeEditorCustomNodeBuilder_LayersBrushStack::HandleCanAcceptDrop(const FDragDropEvent & DragDropEvent,SDragAndDropVerticalBox::EItemDropZone DropZone,int32 SlotIndex,SVerticalBox::FSlot * Slot)
```

AST · строки 508–518

```
510 Объявляет — TSharedPtr<FLandscapeBrushDragDropOp> DragDropOperation = DragDropEvent.GetOperationAs<FLandscapeBrushDragDropOp>();
512 Если (DragDropOperation.IsValid())
514   Возвращает DropZone
517 Возвращает TOptional<SDragAndDropVerticalBox::EItemDropZone>()
```

<a id="sym-1050301"></a>

## FLandscapeEditorCustomNodeBuilder_LayersBrushStack::HandleAcceptDrop

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_LayersBrushStack.cpp, строка 520 · function

```
FReply FLandscapeEditorCustomNodeBuilder_LayersBrushStack::HandleAcceptDrop(FDragDropEvent const & DragDropEvent,SDragAndDropVerticalBox::EItemDropZone DropZone,int32 SlotIndex,SVerticalBox::FSlot * Slot)
```

AST · строки 520–542

```
522 Объявляет — TSharedPtr<FLandscapeBrushDragDropOp> DragDropOperation = DragDropEvent.GetOperationAs<FLandscapeBrushDragDropOp>();
524 Если (DragDropOperation.IsValid())
526   Объявляет — FEdModeLandscape* LandscapeEdMode = GetEditorMode();
527   Объявляет — ALandscape* Landscape = LandscapeEdMode ? LandscapeEdMode->GetLandscape() : nullptr;
528   Если (Landscape)
530     Объявляет — int32 StartingBrushIndex = DragDropOperation->SlotIndexBeingDragged;
531     Объявляет — int32 DestinationBrushIndex = SlotIndex;
532     Объявляет — const FScopedTransaction Transaction(LOCTEXT("Landscape_LayerBrushes_Reorder", "Reorder Layer Brush"));
533     Если (Landscape->ReorderLayerBrush(LandscapeEdMode->GetSelectedEditLayerIndex(), StartingBrushIndex, DestinationBrushIndex))
535       Вызывает LandscapeEdMode->RefreshDetailPanel()
536       Возвращает FReply::Handled()
541 Возвращает FReply::Unhandled()
```

<a id="sym-1050302"></a>

## FLandscapeBrushDragDropOp::New

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_LayersBrushStack.cpp, строка 544 · function

```
TSharedRef<FLandscapeBrushDragDropOp> FLandscapeBrushDragDropOp::New(int32 InSlotIndexBeingDragged,SVerticalBox::FSlot * InSlotBeingDragged,TSharedPtr<SWidget> InWidgetToShow)
```

AST · строки 544–559

```
549 Объявляет — TSharedRef<FLandscapeBrushDragDropOp> Operation = MakeShared<FLandscapeBrushDragDropOp>();
551 Записывает в Operation->MouseCursor значение EMouseCursor::GrabHandClosed
552 Записывает в Operation->SlotIndexBeingDragged значение InSlotIndexBeingDragged
553 Записывает в Operation->SlotBeingDragged значение InSlotBeingDragged
554 Записывает в Operation->WidgetToShow значение InWidgetToShow
556 Вызывает Operation->Construct()
558 Возвращает Operation
```

<a id="sym-1050303"></a>

## FLandscapeEditorDetailCustomization_LayersBrushStack::MakeInstance

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_LayersBrushStack.h, строка 36 · prototype

```
TSharedRef<IDetailCustomization> FLandscapeEditorDetailCustomization_LayersBrushStack::MakeInstance()
```

[Разбор связанной реализации](symbols-1051.md#sym-1050263)

Комментарий исходника

```
Makes a new instance of this detail layout class for a specific detail view requesting it
```

<a id="sym-1050304"></a>

## FLandscapeEditorDetailCustomization_LayersBrushStack::CustomizeDetails

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_LayersBrushStack.h, строка 39 · prototype

```
void FLandscapeEditorDetailCustomization_LayersBrushStack::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

Комментарий исходника

```
IDetailCustomization interface
```

<a id="sym-1050305"></a>

## FLandscapeEditorCustomNodeBuilder_LayersBrushStack::FLandscapeEditorCustomNodeBuilder_LayersBrushStack

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_LayersBrushStack.h, строка 45 · prototype

```
FLandscapeEditorCustomNodeBuilder_LayersBrushStack::FLandscapeEditorCustomNodeBuilder_LayersBrushStack(TSharedRef<FAssetThumbnailPool> ThumbnailPool)
```

[Разбор связанной реализации](symbols-1051.md#sym-1050266)

<a id="sym-1050306"></a>

## FLandscapeEditorCustomNodeBuilder_LayersBrushStack::~FLandscapeEditorCustomNodeBuilder_LayersBrushStack

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_LayersBrushStack.h, строка 46 · prototype

```
FLandscapeEditorCustomNodeBuilder_LayersBrushStack::~FLandscapeEditorCustomNodeBuilder_LayersBrushStack()
```

[Разбор связанной реализации](symbols-1051.md#sym-1050267)

<a id="sym-1050307"></a>

## FLandscapeEditorCustomNodeBuilder_LayersBrushStack::SetOnRebuildChildren

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_LayersBrushStack.h, строка 48 · prototype

```
void FLandscapeEditorCustomNodeBuilder_LayersBrushStack::SetOnRebuildChildren(FSimpleDelegate InOnRegenerateChildren)
```

[Разбор связанной реализации](symbols-1051.md#sym-1050268)

<a id="sym-1050308"></a>

## FLandscapeEditorCustomNodeBuilder_LayersBrushStack::GenerateHeaderRowContent

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_LayersBrushStack.h, строка 49 · prototype

```
void FLandscapeEditorCustomNodeBuilder_LayersBrushStack::GenerateHeaderRowContent(FDetailWidgetRow & NodeRow)
```

[Разбор связанной реализации](symbols-1051.md#sym-1050269)

<a id="sym-1050309"></a>

## FLandscapeEditorCustomNodeBuilder_LayersBrushStack::GenerateChildContent

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_LayersBrushStack.h, строка 50 · prototype

```
void FLandscapeEditorCustomNodeBuilder_LayersBrushStack::GenerateChildContent(IDetailChildrenBuilder & ChildrenBuilder)
```

Реализация для этой записи пока не установлена.

<a id="sym-1050310"></a>

## FLandscapeEditorCustomNodeBuilder_LayersBrushStack::Tick

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_LayersBrushStack.h, строка 51 · function

```
void FLandscapeEditorCustomNodeBuilder_LayersBrushStack::Tick(float DeltaTime)
```

AST · строки 51–51

```
51 Пустое тело функции.
```

<a id="sym-1050311"></a>

## FLandscapeEditorCustomNodeBuilder_LayersBrushStack::RequiresTick

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_LayersBrushStack.h, строка 52 · function

```
bool FLandscapeEditorCustomNodeBuilder_LayersBrushStack::RequiresTick() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 52–52

```
52 Возвращает false
```

<a id="sym-1050312"></a>

## FLandscapeEditorCustomNodeBuilder_LayersBrushStack::InitiallyCollapsed

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_LayersBrushStack.h, строка 53 · function

```
bool FLandscapeEditorCustomNodeBuilder_LayersBrushStack::InitiallyCollapsed() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 53–53

```
53 Возвращает false
```

<a id="sym-1050313"></a>

## FLandscapeEditorCustomNodeBuilder_LayersBrushStack::GetName

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_LayersBrushStack.h, строка 54 · function

```
FName FLandscapeEditorCustomNodeBuilder_LayersBrushStack::GetName() const
```

AST · строки 54–54

```
54 Возвращает "Brush Stack"
```

<a id="sym-1050314"></a>

## FLandscapeEditorCustomNodeBuilder_LayersBrushStack::GetEditorMode

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_LayersBrushStack.h, строка 59 · prototype

```
class:FEdModeLandscape * FLandscapeEditorCustomNodeBuilder_LayersBrushStack::GetEditorMode()
```

Реализация для этой записи пока не установлена.

<a id="sym-1050315"></a>

## FLandscapeEditorCustomNodeBuilder_LayersBrushStack::GenerateRow

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_LayersBrushStack.h, строка 61 · prototype

```
TSharedPtr<SWidget> FLandscapeEditorCustomNodeBuilder_LayersBrushStack::GenerateRow(int32 InBrushIndex)
```

Реализация для этой записи пока не установлена.

<a id="sym-1050316"></a>

## FLandscapeEditorCustomNodeBuilder_LayersBrushStack::OnBrushContextMenuOpening

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_LayersBrushStack.h, строка 62 · prototype

```
TSharedPtr<SWidget> FLandscapeEditorCustomNodeBuilder_LayersBrushStack::OnBrushContextMenuOpening(int32 InBrushIndex)
```

Реализация для этой записи пока не установлена.

<a id="sym-1050317"></a>

## FLandscapeEditorCustomNodeBuilder_LayersBrushStack::OnToggleVisibility

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_LayersBrushStack.h, строка 64 · prototype

```
FReply FLandscapeEditorCustomNodeBuilder_LayersBrushStack::OnToggleVisibility(int32 InBrushIndex)
```

[Разбор связанной реализации](symbols-1051.md#sym-1050283)

<a id="sym-1050318"></a>

## FLandscapeEditorCustomNodeBuilder_LayersBrushStack::OnToggleAffectsHeightmap

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_LayersBrushStack.h, строка 65 · prototype

```
void FLandscapeEditorCustomNodeBuilder_LayersBrushStack::OnToggleAffectsHeightmap(ECheckBoxState InCheckBoxState,int32 InBrushIndex)
```

[Разбор связанной реализации](symbols-1051.md#sym-1050280)

<a id="sym-1050319"></a>

## FLandscapeEditorCustomNodeBuilder_LayersBrushStack::OnToggleAffectsWeightmap

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_LayersBrushStack.h, строка 66 · prototype

```
void FLandscapeEditorCustomNodeBuilder_LayersBrushStack::OnToggleAffectsWeightmap(ECheckBoxState InCheckBoxState,int32 InBrushIndex)
```

[Разбор связанной реализации](symbols-1051.md#sym-1050281)

<a id="sym-1050320"></a>

## FLandscapeEditorCustomNodeBuilder_LayersBrushStack::OnToggleAffectsVisibilityLayer

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_LayersBrushStack.h, строка 67 · prototype

```
void FLandscapeEditorCustomNodeBuilder_LayersBrushStack::OnToggleAffectsVisibilityLayer(ECheckBoxState InCheckBoxState,int32 InBrushIndex)
```

[Разбор связанной реализации](symbols-1051.md#sym-1050282)

<a id="sym-1050321"></a>

## FLandscapeEditorCustomNodeBuilder_LayersBrushStack::OnToggleVisibility

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_LayersBrushStack.h, строка 69 · prototype

```
void FLandscapeEditorCustomNodeBuilder_LayersBrushStack::OnToggleVisibility(ALandscapeBlueprintBrushBase * Brush)
```

[Разбор связанной реализации](symbols-1051.md#sym-1050284)

<a id="sym-1050322"></a>

## FLandscapeEditorCustomNodeBuilder_LayersBrushStack::GetAffectsHeightmapBrush

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_LayersBrushStack.h, строка 71 · prototype

```
const FSlateBrush * FLandscapeEditorCustomNodeBuilder_LayersBrushStack::GetAffectsHeightmapBrush(int32 InBrushIndex) const
```

[Разбор связанной реализации](symbols-1051.md#sym-1050287)

<a id="sym-1050323"></a>

## FLandscapeEditorCustomNodeBuilder_LayersBrushStack::IsAffectingHeightmap

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_LayersBrushStack.h, строка 72 · prototype

```
bool FLandscapeEditorCustomNodeBuilder_LayersBrushStack::IsAffectingHeightmap(int32 InBrushIndex) const
```

[Разбор связанной реализации](symbols-1051.md#sym-1050288)

<a id="sym-1050324"></a>

## FLandscapeEditorCustomNodeBuilder_LayersBrushStack::GetAffectsWeightmapBrush

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_LayersBrushStack.h, строка 74 · prototype

```
const FSlateBrush * FLandscapeEditorCustomNodeBuilder_LayersBrushStack::GetAffectsWeightmapBrush(int32 InBrushIndex) const
```

[Разбор связанной реализации](symbols-1051.md#sym-1050285)

<a id="sym-1050325"></a>

## FLandscapeEditorCustomNodeBuilder_LayersBrushStack::IsAffectingWeightmap

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_LayersBrushStack.h, строка 75 · prototype

```
bool FLandscapeEditorCustomNodeBuilder_LayersBrushStack::IsAffectingWeightmap(int32 InBrushIndex) const
```

[Разбор связанной реализации](symbols-1051.md#sym-1050286)

<a id="sym-1050326"></a>

## FLandscapeEditorCustomNodeBuilder_LayersBrushStack::GetAffectsVisibilityLayerBrush

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_LayersBrushStack.h, строка 77 · prototype

```
const FSlateBrush * FLandscapeEditorCustomNodeBuilder_LayersBrushStack::GetAffectsVisibilityLayerBrush(int32 InBrushIndex) const
```

[Разбор связанной реализации](symbols-1051.md#sym-1050289)

<a id="sym-1050327"></a>

## FLandscapeEditorCustomNodeBuilder_LayersBrushStack::IsAffectingVisibilityLayer

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_LayersBrushStack.h, строка 78 · prototype

```
bool FLandscapeEditorCustomNodeBuilder_LayersBrushStack::IsAffectingVisibilityLayer(int32 InBrushIndex) const
```

[Разбор связанной реализации](symbols-1051.md#sym-1050290)

<a id="sym-1050328"></a>

## FLandscapeEditorCustomNodeBuilder_LayersBrushStack::GetVisibilityBrush

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_LayersBrushStack.h, строка 80 · prototype

```
const FSlateBrush * FLandscapeEditorCustomNodeBuilder_LayersBrushStack::GetVisibilityBrush(int32 InBrushIndex) const
```

[Разбор связанной реализации](symbols-1051.md#sym-1050291)

<a id="sym-1050329"></a>

## FLandscapeEditorCustomNodeBuilder_LayersBrushStack::IsBrushSelected

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_LayersBrushStack.h, строка 82 · prototype

```
bool FLandscapeEditorCustomNodeBuilder_LayersBrushStack::IsBrushSelected(int32 InBrushIndex) const
```

[Разбор связанной реализации](symbols-1051.md#sym-1050293)

<a id="sym-1050330"></a>

## FLandscapeEditorCustomNodeBuilder_LayersBrushStack::IsBrushEnabled

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_LayersBrushStack.h, строка 83 · prototype

```
bool FLandscapeEditorCustomNodeBuilder_LayersBrushStack::IsBrushEnabled(int32 InBrushIndex) const
```

[Разбор связанной реализации](symbols-1051.md#sym-1050292)

<a id="sym-1050331"></a>

## FLandscapeEditorCustomNodeBuilder_LayersBrushStack::OnBrushSelectionChanged

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_LayersBrushStack.h, строка 84 · prototype

```
void FLandscapeEditorCustomNodeBuilder_LayersBrushStack::OnBrushSelectionChanged(int32 InBrushIndex)
```

[Разбор связанной реализации](symbols-1051.md#sym-1050294)

<a id="sym-1050332"></a>

## FLandscapeEditorCustomNodeBuilder_LayersBrushStack::GetBrushText

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_LayersBrushStack.h, строка 85 · prototype

```
FText FLandscapeEditorCustomNodeBuilder_LayersBrushStack::GetBrushText(int32 InBrushIndex) const
```

[Разбор связанной реализации](symbols-1051.md#sym-1050295)

<a id="sym-1050333"></a>

## FLandscapeEditorCustomNodeBuilder_LayersBrushStack::GetBrushTextColor

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_LayersBrushStack.h, строка 86 · prototype

```
FSlateColor FLandscapeEditorCustomNodeBuilder_LayersBrushStack::GetBrushTextColor(int32 InBrushIndex) const
```

[Разбор связанной реализации](symbols-1051.md#sym-1050296)

<a id="sym-1050334"></a>

## FLandscapeEditorCustomNodeBuilder_LayersBrushStack::GetBrush

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_LayersBrushStack.h, строка 87 · prototype

```
ALandscapeBlueprintBrushBase * FLandscapeEditorCustomNodeBuilder_LayersBrushStack::GetBrush(int32 InBrushIndex) const
```

[Разбор связанной реализации](symbols-1051.md#sym-1050297)

<a id="sym-1050335"></a>

## FLandscapeEditorCustomNodeBuilder_LayersBrushStack::GetBrushes

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_LayersBrushStack.h, строка 88 · prototype

```
TArray<ALandscapeBlueprintBrushBase * > FLandscapeEditorCustomNodeBuilder_LayersBrushStack::GetBrushes() const
```

[Разбор связанной реализации](symbols-1051.md#sym-1050298)

<a id="sym-1050336"></a>

## FLandscapeEditorCustomNodeBuilder_LayersBrushStack::HandleDragDetected

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_LayersBrushStack.h, строка 91 · prototype

```
FReply FLandscapeEditorCustomNodeBuilder_LayersBrushStack::HandleDragDetected(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent,int32 SlotIndex,SVerticalBox::FSlot * Slot)
```

[Разбор связанной реализации](symbols-1051.md#sym-1050299)

Комментарий исходника

```
Drag/Drop handling
```

<a id="sym-1050337"></a>

## FLandscapeEditorCustomNodeBuilder_LayersBrushStack::HandleCanAcceptDrop

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_LayersBrushStack.h, строка 92 · prototype

```
TOptional<SDragAndDropVerticalBox::EItemDropZone> FLandscapeEditorCustomNodeBuilder_LayersBrushStack::HandleCanAcceptDrop(const FDragDropEvent & DragDropEvent,SDragAndDropVerticalBox::EItemDropZone DropZone,int32 SlotIndex,SVerticalBox::FSlot * Slot)
```

[Разбор связанной реализации](symbols-1051.md#sym-1050300)

<a id="sym-1050338"></a>

## FLandscapeEditorCustomNodeBuilder_LayersBrushStack::HandleAcceptDrop

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_LayersBrushStack.h, строка 93 · prototype

```
FReply FLandscapeEditorCustomNodeBuilder_LayersBrushStack::HandleAcceptDrop(FDragDropEvent const & DragDropEvent,SDragAndDropVerticalBox::EItemDropZone DropZone,int32 SlotIndex,SVerticalBox::FSlot * Slot)
```

[Разбор связанной реализации](symbols-1051.md#sym-1050301)

<a id="sym-1050339"></a>

## FLandscapeBrushDragDropOp::DRAG_DROP_OPERATOR_TYPE

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_LayersBrushStack.h, строка 99 · prototype

```
FLandscapeBrushDragDropOp::DRAG_DROP_OPERATOR_TYPE(FLandscapeBrushDragDropOp,FLandscapeListElementDragDropOp)
```

[Одноимённые определения макроса](macros.md#macro-470)

<a id="sym-1050340"></a>

## FLandscapeBrushDragDropOp::~FLandscapeBrushDragDropOp

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_LayersBrushStack.h, строка 105 · prototype

```
FLandscapeBrushDragDropOp::~FLandscapeBrushDragDropOp()
```

Явное объявление · строки 105–105

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1050341"></a>

## FLandscapeEditorDetailCustomization_MiscTools::MakeInstance

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_MiscTools.cpp, строка 27 · function

```
TSharedRef<IDetailCustomization> FLandscapeEditorDetailCustomization_MiscTools::MakeInstance()
```

Возвращает результат MakeShareable с аргументами new FLandscapeEditorDetailCustomization_MiscTools. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 27–30

```
29 Возвращает MakeShareable(new FLandscapeEditorDetailCustomization_MiscTools)
```

<a id="sym-1050342"></a>

## FLandscapeEditorDetailCustomization_MiscTools::CustomizeDetails

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_MiscTools.cpp, строка 33 · function

```
BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION void FLandscapeEditorDetailCustomization_MiscTools::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 33–356

```
35 Объявляет — IDetailCategoryBuilder& ToolsCategory = DetailBuilder.EditCategory("Tool Settings");
36 Объявляет — FEdModeLandscape* LandscapeEdMode = GetEditorMode();
37 Если (!LandscapeEdMode)
39   Завершает вызов без значения
42 Если (IsBrushSetActive("BrushSet_Component"))
44   Операция — ToolsCategory.AddCustomRow(LOCTEXT("Component.ClearSelection", "Clear Component Selection")) .Visibility(TAttribute<EVisibility>::Create(TAttribute<EVisibility>::FGetter::CreateStatic(&FLandscapeEditorDetailCustomization_MiscTools::GetClearComponentSelectionVisibility))) [ SNew(SButton) .Text(LOCTEXT("Component.ClearSelection", "Clear Component Selection")) .ToolTipText(LOCTEXT("Component.ClearSelectionToolTip", "Removes all components from the current selection")) .HAlign(HAlign_Center) .OnClicked_Static(&FLandscapeEditorDetailCustomization_MiscTools::OnClearComponentSelectionButtonClicked) ]
55 Объявляет — IDetailCategoryBuilder& SelectMaskCategory = DetailBuilder.EditCategory("Select Mask");
57 Операция — SelectMaskCategory.AddCustomRow(LOCTEXT("Mask.ClearSelection", "Clear Region Selection")) .Visibility(TAttribute<EVisibility>::Create(TAttribute<EVisibility>::FGetter::CreateStatic(&FLandscapeEditorDetailCustomization_MiscTools::GetClearRegionSelectionVisibility))) [ SNew(SButton) .Text(LOCTEXT("Mask.ClearSelection", "Clear Region Selection")) .ToolTipText(LOCTEXT("Mask.ClearSelectionToolTip", "Removes all painted regions from the current selection")) .HAlign(HAlign_Center) .OnClicked_Static(&FLandscapeEditorDetailCustomization_MiscTools::OnClearRegionSelectionButtonClicked) ]
68 Если (IsToolActive("Flatten"))
70   Объявляет — TSharedRef<IPropertyHandle> FlattenValueProperty = DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(ULandscapeEditorObject, FlattenTarget));
71   Объявляет — IDetailPropertyRow& FlattenValueRow = ToolsCategory.AddProperty(FlattenValueProperty);
72   Операция — FlattenValueRow.CustomWidget() .NameContent() [ FlattenValueProperty->CreatePropertyNameWidget() ] .ValueContent() [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .Padding(0.0f, 2.0f, 5.0f, 2.0f) .FillWidth(1.0f) .HAlign(HAlign_Left) .VAlign(VAlign_Center) [ SNew(SNumericEntryBox<float>) .AllowSpin(true) .Font(DetailBuilder.GetDetailFont()) .Value(this, &FLandscapeEditorDetailCustomization_MiscTools::GetFlattenValue) .OnValueChanged_Static(&FLandscapeEditorDetailCustomization_Base::OnValueChanged<float>, FlattenValueProperty) .OnValueCommitted_Static(&FLandscapeEditorDetailCustomization_Base::OnValueCommitted<float>, FlattenValueProperty) .SliderExponentNeutralValue(this, &FLandscapeEditorDetailCustomization_MiscTools::GetFlattenTargetValueMid) .SliderExponent(5.0f) .MinSliderValue(this, &FLandscapeEditorDetailCustomization_MiscTools::GetFlattenTargetValueMin) .MaxSliderValue(this, &FLandscapeEditorDetailCustomization_MiscTools::GetFlattenTargetValueMax) .MinDesiredValueWidth(75.0f) .ToolTipText(LOCTEXT("FlattenToolTips", "Target height to flatten towards (in Unreal Units)")) ] +SHorizontalBox::Slot() .AutoWidth() .Padding(0.0f, 2.0f, 5.0f, 2.0f) .HAlign(HAlign_Right) .VAlign(VAlign_Center) [ SNew(SFlattenHeightEyeDropperButton) .OnBegin(this, &FLandscapeEditorDetailCustomization_MiscTools::OnBeginFlattenToolEyeDrop) .OnComplete(this, &FLandscapeEditorDetailCustomization_MiscTools::OnCompletedFlattenToolEyeDrop) ] ]
111   Объявляет — TSharedRef<IPropertyHandle> TerraceIntervalProperty = DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(ULandscapeEditorObject, TerraceInterval));
112   Объявляет — IDetailPropertyRow& TerraceIntervalRow = ToolsCategory.AddProperty(TerraceIntervalProperty);
113   Операция — TerraceIntervalRow.CustomWidget() .NameContent() [ TerraceIntervalProperty->CreatePropertyNameWidget() ] .ValueContent() [ SNew(SNumericEntryBox<float>) .AllowSpin(true) .Font(DetailBuilder.GetDetailFont()) .Value_Static(&FLandscapeEditorDetailCustomization_Base::GetOptionalPropertyValue<float>, TerraceIntervalProperty) .OnValueChanged_Static(&FLandscapeEditorDetailCustomization_Base::OnValueChanged<float>, TerraceIntervalProperty) .OnValueCommitted_Static(&FLandscapeEditorDetailCustomization_Base::OnValueCommitted<float>, TerraceIntervalProperty) .SliderExponent(5.0f) .MinValue(1.0f) .MinSliderValue(1.0f) .MaxSliderValue(this, &FLandscapeEditorDetailCustomization_MiscTools::GetFlattenTerraceIntervalValueMax) .ToolTipText(LOCTEXT("TerraceIntervalToolTips", "Height of the terrace intervals in unreal units")) ]
134 Если (IsToolActive("Splines"))
136   Операция — ToolsCategory.AddCustomRow(LOCTEXT("SelectAllLabel", "Select all")) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .Padding(0, 6, 0, 0) [ SNew(STextBlock) .Font(DetailBuilder.GetDetailFont()) .ShadowOffset(FVector2D::UnitVector) .Text(LOCTEXT("Spline.SelectAll", "Select All:")) ] ]
148   Операция — ToolsCategory.AddCustomRow(LOCTEXT("SelectAllLabel", "Select all")) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() [ SNew(SButton) .ToolTipText(LOCTEXT("Spline.ControlPoints.All.Tooltip", "Selects all landscape spline points in the map.")) .Text(LOCTEXT("Spline.ControlPoints", "Points")) .HAlign(HAlign_Center) .OnClicked_Static(&FLandscapeEditorDetailCustomization_MiscTools::OnSelectAllControlPointsButtonClicked) ] + SHorizontalBox::Slot() [ SNew(SButton) .ToolTipText(LOCTEXT("Spline.Segments.All.Tooltip", "Selects all landscape spline segments in the map.")) .Text(LOCTEXT("Spline.Segments", "Segments")) .HAlign(HAlign_Center) .OnClicked_Static(&FLandscapeEditorDetailCustomization_MiscTools::OnSelectAllSegmentsButtonClicked) ] ]
168   Операция — ToolsCategory.AddCustomRow(LOCTEXT("Spline.bUseAutoRotateControlPoint.Selected", "Use Auto Rotate Point")) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .Padding(0, 6, 0, 0) [ SNew(SCheckBox) .OnCheckStateChanged(this, &FLandscapeEditorDetailCustomization_MiscTools::OnbUseAutoRotateControlPointChanged) .IsChecked(this, &FLandscapeEditorDetailCustomization_MiscTools::GetbUseAutoRotateControlPoint) .Content() [ SNew(STextBlock) .Text(LOCTEXT("Spline.bUseAutoRotateControlPoint.Selected", "Use Auto Rotate Point")) .ToolTipText(LOCTEXT("Spline.bUseAutoRotateControlPoint.Selected.Tooltip", "If enabled, the spline point auto-rotates to maintain a smooth spline after releasing the mouse button.")) ] ] ]
185   Операция — ToolsCategory.AddCustomRow(LOCTEXT("Spline.bAlwaysForward.Selected", "Auto-Rotate Always Forward")) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .Padding(0, 6, 0, 0) [ SNew(SCheckBox) .OnCheckStateChanged(this, &FLandscapeEditorDetailCustomization_MiscTools::OnbAlwaysRotateForwardChanged) .IsChecked(this, &FLandscapeEditorDetailCustomization_MiscTools::GetbAlwaysRotateForward) .Content() [ SNew(STextBlock) .Text(LOCTEXT("Spline.bAlwaysForward.Selected", "Auto-Rotate Always Forward")) .ToolTipText(LOCTEXT("Spline.bAlwaysForward.Selected.Tooltip", "If enabled, the spline point auto-rotates in a forward direction to maintain a consistent orientation after releasing the mouse button.")) ] ] ]
205 Если (IsToolActive("Ramp"))
207   Операция — ToolsCategory.AddCustomRow(LOCTEXT("RampLabel", "Ramp")) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .Padding(0, 6, 0, 0) [ SNew(STextBlock) .Font(DetailBuilder.GetDetailFont()) .ShadowOffset(FVector2D::UnitVector) .Text(LOCTEXT("Ramp.Hint", "Click to add ramp points, then press \"Add Ramp\".")) ] ]
219   Операция — ToolsCategory.AddCustomRow(LOCTEXT("ApplyRampLabel", "Apply Ramp")) [ SNew(SBox) .Padding(FMargin(0, 0, 12, 0)) // Line up with the other properties due to having no reset to default button [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .Padding(0, 0, 3, 0) [ SNew(SButton) .Text(LOCTEXT("Ramp.Reset", "Reset")) .ToolTipText(LOCTEXT("Ramp.ResetToolTip", "Clear the added ramp points")) .HAlign(HAlign_Center) .OnClicked_Static(&FLandscapeEditorDetailCustomization_MiscTools::OnResetRampButtonClicked) ] + SHorizontalBox::Slot() .Padding(3, 0, 0, 0) [ SNew(SButton) .IsEnabled_Static(&FLandscapeEditorDetailCustomization_MiscTools::GetApplyRampButtonIsEnabled) .Text(LOCTEXT("Ramp.Apply", "Add Ramp")) .ToolTipText(LOCTEXT("Ramp.ApplyToolTip", "Applies the current ramp to the height map of the currently selected edit layer")) .HAlign(HAlign_Center) .OnClicked_Static(&FLandscapeEditorDetailCustomization_MiscTools::OnApplyRampButtonClicked) ] ] ]
248 Если (IsToolActive("Mirror"))
250   Вызывает ToolsCategory.AddProperty(GET_MEMBER_NAME_CHECKED(ULandscapeEditorObject, MirrorPoint))
251   Вызывает ToolsCategory.AddProperty(GET_MEMBER_NAME_CHECKED(ULandscapeEditorObject, MirrorOp))
252   Операция — ToolsCategory.AddCustomRow(LOCTEXT("ApplyMirrorLabel", "Apply Mirror")) [ SNew(SBox) .Padding(FMargin(0, 0, 12, 0)) // Line up with the other properties due to having no reset to default button [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .Padding(0, 0, 3, 0) [ SNew(SButton) .Text(LOCTEXT("Mirror.Reset", "Recenter")) .ToolTipText(LOCTEXT("Mirror.ResetToolTip", "Center the mirror point on the current landscape")) .HAlign(HAlign_Center) .OnClicked_Lambda(&FLandscapeEditorDetailCustomization_MiscTools::OnResetMirrorPointButtonClicked) ] + SHorizontalBox::Slot() .Padding(3, 0, 0, 0) [ SNew(SButton) .IsEnabled_Lambda([]() { FEdModeLandscape* LandscapeEdMode = GetEditorMode(); return LandscapeEdMode && LandscapeEdMode->CanEditLayer(); }) .Text(LOCTEXT("Mirror.Apply", "Apply")) .ToolTipText(LOCTEXT("Mirror.ApplyToolTip", "Apply the mirror operation to the current landscape edit layer")) .HAlign(HAlign_Center) .OnClicked_Static(&FLandscapeEditorDetailCustomization_MiscTools::OnApplyMirrorButtonClicked) ] ] ]
281 Если (IsToolActive("AddComponent"))
283   Вызывает ToolsCategory.AddCustomRow(FText::GetEmpty()) [ SNew(SWarningOrErrorBox) .Message(this, &FLandscapeEditorDetailCustomization_MiscTools::GetMiscLandscapeErrorText) ] .Visibility(TAttribute<EVisibility>(this, &FLandscapeEditorDetailCustomization_MiscTools::GetMiscLandscapeErrorVisibility))
293 Объявляет — TSharedRef<IPropertyHandle> CurrentGizmoHandle = DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(ULandscapeEditorObject, CurrentGizmoActor));
294 Объявляет — TWeakObjectPtr<ALandscapeGizmoActiveActor> GizmoActor = LandscapeEdMode->UISettings->CurrentGizmoActor.Get();
295 Если (GizmoActor.IsValid())
297   Объявляет — FSlateFontInfo FontInfo = IDetailLayoutBuilder::GetDetailFont();
299   Вызывает ToolsCategory.AddProperty(CurrentGizmoHandle) .CustomWidget() .NameContent() [ SNew(STextBlock) .Text(LOCTEXT("LandscapeImportGizmoLocation", "Import Gizmo Location")) .Font(IDetailLayoutBuilder::GetDetailFont()) ] .ValueContent() .MinDesiredWidth(125.0f * 3.0f) .MaxDesiredWidth(125.0f * 3.0f) .VAlign(VAlign_Center) [ // Since FComponentTransformDetails::GenerateChildContent is not exposed, create a minimal vector component to display location // Drag features intentionally omitted to keep this widget minimal SNew(SVectorInputBox) .bColorAxisLabels(true) .Font(FontInfo) .X(TAttribute<TOptional<float>>::Create([GizmoActor]() { return GizmoActor.IsValid() ? GizmoActor->GetActorLocation().X : 0; })) .Y(TAttribute<TOptional<float>>::Create([GizmoActor]() { return GizmoActor.IsValid() ? GizmoActor->GetActorLocation().Y : 0; })) .Z(TAttribute<TOptional<float>>::Create([GizmoActor]() { return GizmoActor.IsValid() ? GizmoActor->GetActorLocation().Z : 0; })) .OnXCommitted_Lambda([GizmoActor](float NewX, ETextCommit::Type) { if (GizmoActor.IsValid()) { FScopedTransaction Transaction(LOCTEXT("LandscapeUpdateGizmoX", "Landscape Update Gizmo X Location")); GizmoActor->Modify(); // Apply delta from the current location GizmoActor->EditorApplyTranslation(FVector(NewX - GizmoActor->GetActorLocation().X, 0, 0), /*bAltDown =*/false, /*bShiftDown =*/false, /*bCtrlDown =*/false); } }) .OnYCommitted_Lambda([GizmoActor](float NewY, ETextCommit::Type) { if (GizmoActor.IsValid()) { FScopedTransaction Transaction(LOCTEXT("LandscapeUpdateGizmoY", "Landscape Update Gizmo Y Location")); GizmoActor->Modify(); // Apply delta from the current location GizmoActor->EditorApplyTranslation(FVector(0, NewY - GizmoActor->GetActorLocation().Y, 0), /*bAltDown =*/false, /*bShiftDown =*/false, /*bCtrlDown =*/false); } }) .OnZCommitted_Lambda([GizmoActor](float NewZ, ETextCommit::Type) { if (GizmoActor.IsValid()) { FScopedTransaction Transaction(LOCTEXT("LandscapeUpdateGizmoZ", "Landscape Update Gizmo Z Location")); GizmoActor->Modify(); // Apply delta from the current location GizmoActor->EditorApplyTranslation(FVector(0, 0, NewZ - GizmoActor->GetActorLocation().Z), /*bAltDown =*/false, /*bShiftDown =*/false, /*bCtrlDown =*/false); } }) ] .OverrideResetToDefault(FResetToDefaultOverride::Create( FIsResetToDefaultVisible::CreateStatic(&FLandscapeEditorDetailCustomization_MiscTools::IsResetGizmoButtonShown), FResetToDefaultHandler::CreateStatic(&FLandscapeEditorDetailCustomization_MiscTools::ResetGizmoToOrigin) ))
```

<a id="sym-1050343"></a>

## FLandscapeEditorDetailCustomization_MiscTools::CustomizeDetails::__anon9f6eacd10102

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_MiscTools.cpp, строка 271 · function

```
FLandscapeEditorDetailCustomization_MiscTools::CustomizeDetails::__anon9f6eacd10102()
```

Лямбда AST · строки 271–271

```
271 Захват лямбды — []
271 Объявляет — FEdModeLandscape* LandscapeEdMode = GetEditorMode();
271 Возвращает LandscapeEdMode && LandscapeEdMode->CanEditLayer()
```

<a id="sym-1050344"></a>

## FLandscapeEditorDetailCustomization_MiscTools::CustomizeDetails::__anon9f6eacd10202

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_MiscTools.cpp, строка 317 · function

```
FLandscapeEditorDetailCustomization_MiscTools::CustomizeDetails::__anon9f6eacd10202()
```

Лямбда AST · строки 317–317

```
317 Захват лямбды — [GizmoActor]
317 Возвращает GizmoActor.IsValid() ? GizmoActor->GetActorLocation().X : 0
```

<a id="sym-1050345"></a>

## FLandscapeEditorDetailCustomization_MiscTools::CustomizeDetails::__anon9f6eacd10302

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_MiscTools.cpp, строка 318 · function

```
FLandscapeEditorDetailCustomization_MiscTools::CustomizeDetails::__anon9f6eacd10302()
```

Лямбда AST · строки 318–318

```
318 Захват лямбды — [GizmoActor]
318 Возвращает GizmoActor.IsValid() ? GizmoActor->GetActorLocation().Y : 0
```

<a id="sym-1050346"></a>

## FLandscapeEditorDetailCustomization_MiscTools::CustomizeDetails::__anon9f6eacd10402

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_MiscTools.cpp, строка 319 · function

```
FLandscapeEditorDetailCustomization_MiscTools::CustomizeDetails::__anon9f6eacd10402()
```

Лямбда AST · строки 319–319

```
319 Захват лямбды — [GizmoActor]
319 Возвращает GizmoActor.IsValid() ? GizmoActor->GetActorLocation().Z : 0
```

<a id="sym-1050347"></a>

## FLandscapeEditorDetailCustomization_MiscTools::CustomizeDetails::__anon9f6eacd10502

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_MiscTools.cpp, строка 321 · function

```
FLandscapeEditorDetailCustomization_MiscTools::CustomizeDetails::__anon9f6eacd10502(float NewX, ETextCommit::Type)
```

Лямбда AST · строки 321–329

```
320 Захват лямбды — [GizmoActor]
322 Если (GizmoActor.IsValid())
324   Объявляет — FScopedTransaction Transaction(LOCTEXT("LandscapeUpdateGizmoX", "Landscape Update Gizmo X Location"));
325   Вызывает GizmoActor->Modify()
327   Вызывает GizmoActor->EditorApplyTranslation(FVector(NewX - GizmoActor->GetActorLocation().X, 0, 0), /*bAltDown =*/false, /*bShiftDown =*/false, /*bCtrlDown =*/false)
```

<a id="sym-1050348"></a>

## FLandscapeEditorDetailCustomization_MiscTools::CustomizeDetails::__anon9f6eacd10602

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_MiscTools.cpp, строка 331 · function

```
FLandscapeEditorDetailCustomization_MiscTools::CustomizeDetails::__anon9f6eacd10602(float NewY, ETextCommit::Type)
```

Лямбда AST · строки 331–339

```
330 Захват лямбды — [GizmoActor]
332 Если (GizmoActor.IsValid())
334   Объявляет — FScopedTransaction Transaction(LOCTEXT("LandscapeUpdateGizmoY", "Landscape Update Gizmo Y Location"));
335   Вызывает GizmoActor->Modify()
337   Вызывает GizmoActor->EditorApplyTranslation(FVector(0, NewY - GizmoActor->GetActorLocation().Y, 0), /*bAltDown =*/false, /*bShiftDown =*/false, /*bCtrlDown =*/false)
```

<a id="sym-1050349"></a>

## FLandscapeEditorDetailCustomization_MiscTools::CustomizeDetails::__anon9f6eacd10702

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_MiscTools.cpp, строка 341 · function

```
FLandscapeEditorDetailCustomization_MiscTools::CustomizeDetails::__anon9f6eacd10702(float NewZ, ETextCommit::Type)
```

Лямбда AST · строки 341–349

```
340 Захват лямбды — [GizmoActor]
342 Если (GizmoActor.IsValid())
344   Объявляет — FScopedTransaction Transaction(LOCTEXT("LandscapeUpdateGizmoZ", "Landscape Update Gizmo Z Location"));
345   Вызывает GizmoActor->Modify()
347   Вызывает GizmoActor->EditorApplyTranslation(FVector(0, 0, NewZ - GizmoActor->GetActorLocation().Z), /*bAltDown =*/false, /*bShiftDown =*/false, /*bCtrlDown =*/false)
```

<a id="sym-1050350"></a>

## FLandscapeEditorDetailCustomization_MiscTools::IsResetGizmoButtonShown

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_MiscTools.cpp, строка 359 · function

```
END_SLATE_FUNCTION_BUILD_OPTIMIZATION bool FLandscapeEditorDetailCustomization_MiscTools::IsResetGizmoButtonShown(TSharedPtr<IPropertyHandle> InProperty)
```

AST · строки 359–377

```
361 Если (FEdModeLandscape * LandscapeEdMode = GetEditorMode())
363   Объявляет — TWeakObjectPtr<ULandscapeInfo> LandscapeInfo = LandscapeEdMode->CurrentToolTarget.LandscapeInfo;
364   Объявляет — TWeakObjectPtr<ALandscapeGizmoActiveActor> CurrentGizmoActor = LandscapeEdMode->UISettings->CurrentGizmoActor;
366   Вызывает check(LandscapeInfo.Get())
367   Вызывает check(CurrentGizmoActor.Get())
369   Объявляет — FIntRect LandscapeExtent;
370   Вызывает LandscapeInfo->GetLandscapeExtent(LandscapeExtent)
371   Объявляет — const FTransform LandscapeToWorldTransform = LandscapeInfo->GetLandscapeProxy()->LandscapeActorToWorld();
372   Объявляет — const FVector LandscapeOrigin = LandscapeToWorldTransform.TransformPosition(FVector(LandscapeExtent.Min.X, LandscapeExtent.Min.Y, 0.0f));
374   Возвращает CurrentGizmoActor->GetActorLocation() != LandscapeOrigin
376 Возвращает false
```

<a id="sym-1050351"></a>

## FLandscapeEditorDetailCustomization_MiscTools::ResetGizmoToOrigin

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_MiscTools.cpp, строка 379 · function

```
void FLandscapeEditorDetailCustomization_MiscTools::ResetGizmoToOrigin(TSharedPtr<IPropertyHandle> InProperty)
```

AST · строки 379–400

```
381 Объявляет — FEdModeLandscape* LandscapeEdMode = GetEditorMode();
382 Если (!LandscapeEdMode)
384   Завершает вызов без значения
387 Объявляет — TWeakObjectPtr<ULandscapeInfo> LandscapeInfo = LandscapeEdMode->CurrentToolTarget.LandscapeInfo;
388 Объявляет — TWeakObjectPtr<ALandscapeGizmoActiveActor> CurrentGizmoActor = LandscapeEdMode->UISettings->CurrentGizmoActor;
390 Вызывает check(LandscapeInfo.Get())
391 Вызывает check(CurrentGizmoActor.Get())
393 Объявляет — FIntRect LandscapeExtent;
394 Вызывает LandscapeInfo->GetLandscapeExtent(LandscapeExtent)
395 Объявляет — const FTransform LandscapeToWorldTransform = LandscapeInfo->GetLandscapeProxy()->LandscapeActorToWorld();
396 Объявляет — const FVector LandscapeOrigin = LandscapeToWorldTransform.TransformPosition(FVector(LandscapeExtent.Min.X, LandscapeExtent.Min.Y, 0.0f));
398 Вызывает CurrentGizmoActor->Modify()
399 Вызывает CurrentGizmoActor->EditorApplyTranslation(LandscapeOrigin - CurrentGizmoActor->GetActorLocation(), /*bAltDown =*/false, /*bShiftDown =*/false, /*bCtrlDown =*/false)
```

<a id="sym-1050352"></a>

## FLandscapeEditorDetailCustomization_MiscTools::GetClearComponentSelectionVisibility

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_MiscTools.cpp, строка 402 · function

```
EVisibility FLandscapeEditorDetailCustomization_MiscTools::GetClearComponentSelectionVisibility()
```

AST · строки 402–419

```
404 Объявляет — FEdModeLandscape* LandscapeEdMode = GetEditorMode();
405 Если (LandscapeEdMode && LandscapeEdMode->CurrentTool)
407   Объявляет — const FName CurrentToolName = LandscapeEdMode->CurrentTool->GetToolName();
408   Если (CurrentToolName == FName("Select"))
410     Возвращает EVisibility::Visible
412   Иначе
412     Если (LandscapeEdMode->CurrentToolTarget.LandscapeInfo.IsValid() && LandscapeEdMode->CurrentToolTarget.LandscapeInfo->GetSelectedComponents().Num() > 0)
414       Возвращает EVisibility::Visible
418 Возвращает EVisibility::Collapsed
```

<a id="sym-1050353"></a>

## FLandscapeEditorDetailCustomization_MiscTools::OnClearComponentSelectionButtonClicked

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_MiscTools.cpp, строка 421 · function

```
FReply FLandscapeEditorDetailCustomization_MiscTools::OnClearComponentSelectionButtonClicked()
```

AST · строки 421–443

```
423 Объявляет — FEdModeLandscape* LandscapeEdMode = GetEditorMode();
424 Если (LandscapeEdMode)
426   Объявляет — ULandscapeInfo* LandscapeInfo = LandscapeEdMode->CurrentToolTarget.LandscapeInfo.Get();
427   Если (LandscapeInfo)
429     Объявляет — FScopedTransaction Transaction(LOCTEXT("Component.Undo_ClearSelected", "Clearing Selection"));
430     Вызывает LandscapeInfo->Modify()
432     Объявляет — TSet<ULandscapeComponent*> PreviouslySelectedComponents = LandscapeInfo->GetSelectedComponents();
433     Вызывает LandscapeInfo->ClearSelectedRegion(true)
436     Объявляет — FPropertyEditorModule& PropertyModule = FModuleManager::Get().LoadModuleChecked<FPropertyEditorModule>(TEXT("PropertyEditor"));
437     Объявляет — TArray<UObject*> ObjectsToRemove(PreviouslySelectedComponents.Array());
438     Вызывает PropertyModule.RemoveDeletedObjects(ObjectsToRemove)
442 Возвращает FReply::Handled()
```

<a id="sym-1050354"></a>

## FLandscapeEditorDetailCustomization_MiscTools::GetClearRegionSelectionVisibility

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_MiscTools.cpp, строка 445 · function

```
EVisibility FLandscapeEditorDetailCustomization_MiscTools::GetClearRegionSelectionVisibility()
```

AST · строки 445–463

```
447 Объявляет — FEdModeLandscape* LandscapeEdMode = GetEditorMode();
448 Если (LandscapeEdMode && LandscapeEdMode->CurrentTool)
450   Объявляет — const FName CurrentToolName = LandscapeEdMode->CurrentTool->GetToolName();
451   Если (CurrentToolName == FName("Mask"))
453     Возвращает EVisibility::Visible
455   Иначе
455     Если (LandscapeEdMode->CurrentTool && LandscapeEdMode->CurrentTool->SupportsMask() && LandscapeEdMode->CurrentToolTarget.LandscapeInfo.IsValid() && LandscapeEdMode->CurrentToolTarget.LandscapeInfo->SelectedRegion.Num() > 0)
458       Возвращает EVisibility::Visible
462 Возвращает EVisibility::Collapsed
```

<a id="sym-1050355"></a>

## FLandscapeEditorDetailCustomization_MiscTools::OnClearRegionSelectionButtonClicked

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_MiscTools.cpp, строка 465 · function

```
FReply FLandscapeEditorDetailCustomization_MiscTools::OnClearRegionSelectionButtonClicked()
```

AST · строки 465–480

```
467 Объявляет — FEdModeLandscape* LandscapeEdMode = GetEditorMode();
468 Если (LandscapeEdMode)
470   Объявляет — ULandscapeInfo* LandscapeInfo = LandscapeEdMode->CurrentToolTarget.LandscapeInfo.Get();
471   Если (LandscapeInfo)
473     Объявляет — FScopedTransaction Transaction(LOCTEXT("Region.Undo_ClearSelected", "Clearing Region Selection"));
474     Вызывает LandscapeInfo->Modify()
475     Вызывает LandscapeInfo->ClearSelectedRegion(false)
479 Возвращает FReply::Handled()
```

<a id="sym-1050356"></a>

## FLandscapeEditorDetailCustomization_MiscTools::OnSelectAllControlPointsButtonClicked

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_MiscTools.cpp, строка 482 · function

```
FReply FLandscapeEditorDetailCustomization_MiscTools::OnSelectAllControlPointsButtonClicked()
```

AST · строки 482–492

```
484 Объявляет — FEdModeLandscape* LandscapeEdMode = GetEditorMode();
485 Если (LandscapeEdMode && LandscapeEdMode->CurrentToolTarget.LandscapeInfo.IsValid())
488   Вызывает LandscapeEdMode->SelectAllSplineControlPoints(ESplineNavigationFlags::None)
491 Возвращает FReply::Handled()
```

<a id="sym-1050357"></a>

## FLandscapeEditorDetailCustomization_MiscTools::OnSelectAllSegmentsButtonClicked

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_MiscTools.cpp, строка 494 · function

```
FReply FLandscapeEditorDetailCustomization_MiscTools::OnSelectAllSegmentsButtonClicked()
```

AST · строки 494–504

```
496 Объявляет — FEdModeLandscape* LandscapeEdMode = GetEditorMode();
497 Если (LandscapeEdMode && LandscapeEdMode->CurrentToolTarget.LandscapeInfo.IsValid())
500   Вызывает LandscapeEdMode->SelectAllSplineSegments(ESplineNavigationFlags::None)
503 Возвращает FReply::Handled()
```

<a id="sym-1050358"></a>

## FLandscapeEditorDetailCustomization_MiscTools::OnbUseAutoRotateControlPointChanged

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_MiscTools.cpp, строка 506 · function

```
void FLandscapeEditorDetailCustomization_MiscTools::OnbUseAutoRotateControlPointChanged(ECheckBoxState NewState)
```

AST · строки 506–513

```
508 Объявляет — FEdModeLandscape* LandscapeEdMode = GetEditorMode();
509 Если (LandscapeEdMode)
511   Вызывает LandscapeEdMode->SetbUseAutoRotateOnJoin(NewState == ECheckBoxState::Checked)
```

<a id="sym-1050359"></a>

## FLandscapeEditorDetailCustomization_MiscTools::GetbUseAutoRotateControlPoint

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_MiscTools.cpp, строка 515 · function

```
ECheckBoxState FLandscapeEditorDetailCustomization_MiscTools::GetbUseAutoRotateControlPoint() const
```

AST · строки 515–523

```
517 Объявляет — FEdModeLandscape* LandscapeEdMode = GetEditorMode();
518 Если (LandscapeEdMode)
520   Возвращает LandscapeEdMode->GetbUseAutoRotateOnJoin() ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
522 Возвращает ECheckBoxState::Unchecked
```

<a id="sym-1050360"></a>

## FLandscapeEditorDetailCustomization_MiscTools::OnbAlwaysRotateForwardChanged

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_MiscTools.cpp, строка 525 · function

```
void FLandscapeEditorDetailCustomization_MiscTools::OnbAlwaysRotateForwardChanged(ECheckBoxState NewState)
```

AST · строки 525–532

```
527 Объявляет — FEdModeLandscape* LandscapeEdMode = GetEditorMode();
528 Если (LandscapeEdMode)
530   Вызывает LandscapeEdMode->SetbAlwaysRotateForward(NewState == ECheckBoxState::Checked)
```

<a id="sym-1050361"></a>

## FLandscapeEditorDetailCustomization_MiscTools::GetbAlwaysRotateForward

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_MiscTools.cpp, строка 534 · function

```
ECheckBoxState FLandscapeEditorDetailCustomization_MiscTools::GetbAlwaysRotateForward() const
```

AST · строки 534–542

```
536 Объявляет — FEdModeLandscape* LandscapeEdMode = GetEditorMode();
537 Если (LandscapeEdMode)
539   Возвращает LandscapeEdMode->GetbAlwaysRotateForward() ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
541 Возвращает ECheckBoxState::Unchecked
```

<a id="sym-1050362"></a>

## FLandscapeEditorDetailCustomization_MiscTools::OnApplyRampButtonClicked

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_MiscTools.cpp, строка 544 · function

```
FReply FLandscapeEditorDetailCustomization_MiscTools::OnApplyRampButtonClicked()
```

AST · строки 544–553

```
546 Объявляет — FEdModeLandscape* LandscapeEdMode = GetEditorMode();
547 Если (LandscapeEdMode != NULL && IsToolActive(FName("Ramp")))
549   Вызывает LandscapeEdMode->ApplyRampTool()
552 Возвращает FReply::Handled()
```

<a id="sym-1050363"></a>

## FLandscapeEditorDetailCustomization_MiscTools::GetApplyRampButtonIsEnabled

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_MiscTools.cpp, строка 555 · function

```
bool FLandscapeEditorDetailCustomization_MiscTools::GetApplyRampButtonIsEnabled()
```

AST · строки 555–564

```
557 Объявляет — FEdModeLandscape* LandscapeEdMode = GetEditorMode();
558 Если (LandscapeEdMode != NULL && IsToolActive(FName("Ramp")))
560   Возвращает LandscapeEdMode->CanApplyRampTool()
563 Возвращает false
```

<a id="sym-1050364"></a>

## FLandscapeEditorDetailCustomization_MiscTools::OnResetRampButtonClicked

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_MiscTools.cpp, строка 566 · function

```
FReply FLandscapeEditorDetailCustomization_MiscTools::OnResetRampButtonClicked()
```

AST · строки 566–575

```
568 Объявляет — FEdModeLandscape* LandscapeEdMode = GetEditorMode();
569 Если (LandscapeEdMode != NULL && IsToolActive(FName("Ramp")))
571   Вызывает LandscapeEdMode->ResetRampTool()
574 Возвращает FReply::Handled()
```

<a id="sym-1050365"></a>

## FLandscapeEditorDetailCustomization_MiscTools::OnApplyMirrorButtonClicked

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_MiscTools.cpp, строка 577 · function

```
FReply FLandscapeEditorDetailCustomization_MiscTools::OnApplyMirrorButtonClicked()
```

AST · строки 577–586

```
579 Объявляет — FEdModeLandscape* LandscapeEdMode = GetEditorMode();
580 Если (LandscapeEdMode != NULL && IsToolActive(FName("Mirror")))
582   Вызывает LandscapeEdMode->ApplyMirrorTool()
585 Возвращает FReply::Handled()
```

<a id="sym-1050366"></a>

## FLandscapeEditorDetailCustomization_MiscTools::OnResetMirrorPointButtonClicked

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_MiscTools.cpp, строка 588 · function

```
FReply FLandscapeEditorDetailCustomization_MiscTools::OnResetMirrorPointButtonClicked()
```

AST · строки 588–597

```
590 Объявляет — FEdModeLandscape* LandscapeEdMode = GetEditorMode();
591 Если (LandscapeEdMode != NULL && IsToolActive(FName("Mirror")))
593   Вызывает LandscapeEdMode->CenterMirrorTool()
596 Возвращает FReply::Handled()
```

<a id="sym-1050367"></a>

## FLandscapeEditorDetailCustomization_MiscTools::GetFlattenValue

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_MiscTools.cpp, строка 599 · function

```
TOptional<float> FLandscapeEditorDetailCustomization_MiscTools::GetFlattenValue() const
```

AST · строки 599–608

```
601 Объявляет — FEdModeLandscape* LandscapeEdMode = GetEditorMode();
602 Если (LandscapeEdMode != nullptr && IsToolActive(FName("Flatten")))
604   Возвращает LandscapeEdMode->UISettings->GetFlattenTarget(/* bInReturnPreviewValueIfActive = */true)
607 Возвращает 0.0f
```

<a id="sym-1050368"></a>

## FLandscapeEditorDetailCustomization_MiscTools::GetFlattenTargetValueMin

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_MiscTools.cpp, строка 610 · function

```
TOptional<float> FLandscapeEditorDetailCustomization_MiscTools::GetFlattenTargetValueMin() const
```

AST · строки 610–625

```
612 Объявляет — FEdModeLandscape* LandscapeEdMode = GetEditorMode();
613 Если ((LandscapeEdMode != nullptr) && IsToolActive(FName("Flatten")))
615   Если (ULandscapeInfo* LandscapeInfo = LandscapeEdMode->CurrentToolTarget.LandscapeInfo.Get())
617     Если (ALandscapeProxy* LandscapeProxy = LandscapeInfo->GetLandscapeProxy())
619       Возвращает LandscapeProxy->ActorToWorld().TransformPosition(FVector(0.0, 0.0, LandscapeDataAccess::GetLocalHeight(0))).Z
624 Возвращает TOptional<float>()
```

<a id="sym-1050369"></a>

## FLandscapeEditorDetailCustomization_MiscTools::GetFlattenTargetValueMid

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_MiscTools.cpp, строка 627 · function

```
float FLandscapeEditorDetailCustomization_MiscTools::GetFlattenTargetValueMid() const
```

AST · строки 627–642

```
629 Объявляет — FEdModeLandscape* LandscapeEdMode = GetEditorMode();
630 Если ((LandscapeEdMode != nullptr) && IsToolActive(FName("Flatten")))
632   Если (ULandscapeInfo* LandscapeInfo = LandscapeEdMode->CurrentToolTarget.LandscapeInfo.Get())
634     Если (ALandscapeProxy* LandscapeProxy = LandscapeInfo->GetLandscapeProxy())
636       Возвращает LandscapeProxy->ActorToWorld().TransformPosition(FVector(0.0, 0.0, LandscapeDataAccess::GetLocalHeight(LandscapeDataAccess::MidValue))).Z
641 Возвращает 0.0f
```

<a id="sym-1050370"></a>

## FLandscapeEditorDetailCustomization_MiscTools::GetFlattenTargetValueMax

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_MiscTools.cpp, строка 644 · function

```
TOptional<float> FLandscapeEditorDetailCustomization_MiscTools::GetFlattenTargetValueMax() const
```

AST · строки 644–659

```
646 Объявляет — FEdModeLandscape* LandscapeEdMode = GetEditorMode();
647 Если ((LandscapeEdMode != nullptr) && IsToolActive(FName("Flatten")))
649   Если (ULandscapeInfo* LandscapeInfo = LandscapeEdMode->CurrentToolTarget.LandscapeInfo.Get())
651     Если (ALandscapeProxy* LandscapeProxy = LandscapeInfo->GetLandscapeProxy())
653       Возвращает LandscapeProxy->ActorToWorld().TransformPosition(FVector(0.0, 0.0, LandscapeDataAccess::GetLocalHeight(LandscapeDataAccess::MaxValue))).Z
658 Возвращает TOptional<float>()
```

<a id="sym-1050371"></a>

## FLandscapeEditorDetailCustomization_MiscTools::GetFlattenTerraceIntervalValueMax

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_MiscTools.cpp, строка 661 · function

```
TOptional<float> FLandscapeEditorDetailCustomization_MiscTools::GetFlattenTerraceIntervalValueMax() const
```

AST · строки 661–678

```
663 Объявляет — FEdModeLandscape* LandscapeEdMode = GetEditorMode();
664 Если ((LandscapeEdMode != nullptr) && IsToolActive(FName("Flatten")))
666   Если (ULandscapeInfo* LandscapeInfo = LandscapeEdMode->CurrentToolTarget.LandscapeInfo.Get())
668     Если (ALandscapeProxy* LandscapeProxy = LandscapeInfo->GetLandscapeProxy())
670       Объявляет — float WorldMax = LandscapeProxy->ActorToWorld().TransformPosition(FVector(0.0, 0.0, LandscapeDataAccess::GetLocalHeight(LandscapeDataAccess::MaxValue))).Z;
671       Объявляет — float WorldMin = LandscapeProxy->ActorToWorld().TransformPosition(FVector(0.0, 0.0, LandscapeDataAccess::GetLocalHeight(0))).Z;
672       Возвращает FMath::Max(WorldMax - WorldMin, 1.0f)
677 Возвращает TOptional<float>()
```

<a id="sym-1050372"></a>

## FLandscapeEditorDetailCustomization_MiscTools::GetMiscLandscapeErrorVisibility

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_MiscTools.cpp, строка 680 · function

```
EVisibility FLandscapeEditorDetailCustomization_MiscTools::GetMiscLandscapeErrorVisibility() const
```

AST · строки 680–690

```
682 Объявляет — FEdModeLandscape* EdMode = GetEditorMode();
684 Если (EdMode != nullptr)
686   Возвращает EdMode->IsLandscapeResolutionCompliant() ? EVisibility::Hidden : EVisibility::Visible
689 Возвращает EVisibility::Hidden
```

<a id="sym-1050373"></a>

## FLandscapeEditorDetailCustomization_MiscTools::GetMiscLandscapeErrorText

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_MiscTools.cpp, строка 692 · function

```
FText FLandscapeEditorDetailCustomization_MiscTools::GetMiscLandscapeErrorText() const
```

AST · строки 692–702

```
694 Объявляет — FEdModeLandscape* EdMode = GetEditorMode();
696 Если (EdMode != nullptr)
698   Возвращает EdMode->GetLandscapeResolutionErrorText()
701 Возвращает FText::GetEmpty()
```

<a id="sym-1050374"></a>

## FLandscapeEditorDetailCustomization_MiscTools::OnBeginFlattenToolEyeDrop

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_MiscTools.cpp, строка 704 · function

```
void FLandscapeEditorDetailCustomization_MiscTools::OnBeginFlattenToolEyeDrop()
```

AST · строки 704–714

```
706 Объявляет — FEdModeLandscape* LandscapeEdMode = GetEditorMode();
707 Если (LandscapeEdMode != nullptr && IsToolActive(FName("Flatten")))
709   Записывает в LandscapeEdMode->UISettings->bFlattenEyeDropperModeActivated значение true
711   Записывает в LandscapeEdMode->UISettings->FlattenEyeDropperModeDesiredTarget значение LandscapeEdMode->UISettings->FlattenTarget
712   Вызывает LandscapeEdMode->CurrentTool->SetCanToolBeActivated(false)
```

<a id="sym-1050375"></a>

## FLandscapeEditorDetailCustomization_MiscTools::OnCompletedFlattenToolEyeDrop

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_MiscTools.cpp, строка 716 · function

```
void FLandscapeEditorDetailCustomization_MiscTools::OnCompletedFlattenToolEyeDrop(bool Canceled)
```

AST · строки 716–729

```
718 Объявляет — FEdModeLandscape* LandscapeEdMode = GetEditorMode();
719 Если (LandscapeEdMode != nullptr && IsToolActive(FName("Flatten")))
722   Если (!Canceled && LandscapeEdMode->UISettings->bFlattenEyeDropperModeActivated && LandscapeEdMode->UISettings->bFlattenEyeDropperModeMousingOverViewport)
724     Записывает в LandscapeEdMode->UISettings->FlattenTarget значение LandscapeEdMode->UISettings->FlattenEyeDropperModeDesiredTarget
726   Записывает в LandscapeEdMode->UISettings->bFlattenEyeDropperModeActivated значение false
727   Вызывает LandscapeEdMode->CurrentTool->SetCanToolBeActivated(true)
```

<a id="sym-1050376"></a>

## FLandscapeEditorDetailCustomization_MiscTools::MakeInstance

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_MiscTools.h, строка 29 · prototype

```
TSharedRef<IDetailCustomization> FLandscapeEditorDetailCustomization_MiscTools::MakeInstance()
```

[Разбор связанной реализации](symbols-1051.md#sym-1050341)

Комментарий исходника

```
Makes a new instance of this detail layout class for a specific detail view requesting it
```

<a id="sym-1050377"></a>

## FLandscapeEditorDetailCustomization_MiscTools::CustomizeDetails

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_MiscTools.h, строка 32 · prototype

```
void FLandscapeEditorDetailCustomization_MiscTools::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

Комментарий исходника

```
IDetailCustomization interface
```

<a id="sym-1050378"></a>

## FLandscapeEditorDetailCustomization_MiscTools::GetClearComponentSelectionVisibility

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_MiscTools.h, строка 36 · prototype

```
EVisibility FLandscapeEditorDetailCustomization_MiscTools::GetClearComponentSelectionVisibility()
```

[Разбор связанной реализации](symbols-1051.md#sym-1050352)

Комментарий исходника

```
Component Selection Tool
```

<a id="sym-1050379"></a>

## FLandscapeEditorDetailCustomization_MiscTools::OnClearComponentSelectionButtonClicked

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_MiscTools.h, строка 37 · prototype

```
FReply FLandscapeEditorDetailCustomization_MiscTools::OnClearComponentSelectionButtonClicked()
```

[Разбор связанной реализации](symbols-1051.md#sym-1050353)

<a id="sym-1050380"></a>

## FLandscapeEditorDetailCustomization_MiscTools::GetClearRegionSelectionVisibility

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_MiscTools.h, строка 40 · prototype

```
EVisibility FLandscapeEditorDetailCustomization_MiscTools::GetClearRegionSelectionVisibility()
```

[Разбор связанной реализации](symbols-1051.md#sym-1050354)

Комментарий исходника

```
Mask Tool
```

<a id="sym-1050381"></a>

## FLandscapeEditorDetailCustomization_MiscTools::OnClearRegionSelectionButtonClicked

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_MiscTools.h, строка 41 · prototype

```
FReply FLandscapeEditorDetailCustomization_MiscTools::OnClearRegionSelectionButtonClicked()
```

[Разбор связанной реализации](symbols-1051.md#sym-1050355)

<a id="sym-1050382"></a>

## FLandscapeEditorDetailCustomization_MiscTools::OnSelectAllControlPointsButtonClicked

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_MiscTools.h, строка 44 · prototype

```
FReply FLandscapeEditorDetailCustomization_MiscTools::OnSelectAllControlPointsButtonClicked()
```

[Разбор связанной реализации](symbols-1051.md#sym-1050356)

Комментарий исходника

```
Splines Tool
```

<a id="sym-1050383"></a>

## FLandscapeEditorDetailCustomization_MiscTools::OnSelectAllSegmentsButtonClicked

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_MiscTools.h, строка 45 · prototype

```
FReply FLandscapeEditorDetailCustomization_MiscTools::OnSelectAllSegmentsButtonClicked()
```

[Разбор связанной реализации](symbols-1051.md#sym-1050357)

<a id="sym-1050384"></a>

## FLandscapeEditorDetailCustomization_MiscTools::OnbUseAutoRotateControlPointChanged

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_MiscTools.h, строка 46 · prototype

```
void FLandscapeEditorDetailCustomization_MiscTools::OnbUseAutoRotateControlPointChanged(ECheckBoxState NewState)
```

[Разбор связанной реализации](symbols-1051.md#sym-1050358)

<a id="sym-1050385"></a>

## FLandscapeEditorDetailCustomization_MiscTools::GetbUseAutoRotateControlPoint

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_MiscTools.h, строка 47 · prototype

```
ECheckBoxState FLandscapeEditorDetailCustomization_MiscTools::GetbUseAutoRotateControlPoint() const
```

[Разбор связанной реализации](symbols-1051.md#sym-1050359)

<a id="sym-1050386"></a>

## FLandscapeEditorDetailCustomization_MiscTools::OnbAlwaysRotateForwardChanged

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_MiscTools.h, строка 48 · prototype

```
void FLandscapeEditorDetailCustomization_MiscTools::OnbAlwaysRotateForwardChanged(ECheckBoxState NewState)
```

[Разбор связанной реализации](symbols-1051.md#sym-1050360)

<a id="sym-1050387"></a>

## FLandscapeEditorDetailCustomization_MiscTools::GetbAlwaysRotateForward

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_MiscTools.h, строка 49 · prototype

```
ECheckBoxState FLandscapeEditorDetailCustomization_MiscTools::GetbAlwaysRotateForward() const
```

[Разбор связанной реализации](symbols-1051.md#sym-1050361)

<a id="sym-1050388"></a>

## FLandscapeEditorDetailCustomization_MiscTools::OnApplyRampButtonClicked

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_MiscTools.h, строка 52 · prototype

```
FReply FLandscapeEditorDetailCustomization_MiscTools::OnApplyRampButtonClicked()
```

[Разбор связанной реализации](symbols-1051.md#sym-1050362)

Комментарий исходника

```
Ramp Tool
```

<a id="sym-1050389"></a>

## FLandscapeEditorDetailCustomization_MiscTools::GetApplyRampButtonIsEnabled

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_MiscTools.h, строка 53 · prototype

```
bool FLandscapeEditorDetailCustomization_MiscTools::GetApplyRampButtonIsEnabled()
```

[Разбор связанной реализации](symbols-1051.md#sym-1050363)

<a id="sym-1050390"></a>

## FLandscapeEditorDetailCustomization_MiscTools::OnResetRampButtonClicked

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_MiscTools.h, строка 54 · prototype

```
FReply FLandscapeEditorDetailCustomization_MiscTools::OnResetRampButtonClicked()
```

[Разбор связанной реализации](symbols-1051.md#sym-1050364)

<a id="sym-1050391"></a>

## FLandscapeEditorDetailCustomization_MiscTools::OnApplyMirrorButtonClicked

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_MiscTools.h, строка 57 · prototype

```
FReply FLandscapeEditorDetailCustomization_MiscTools::OnApplyMirrorButtonClicked()
```

[Разбор связанной реализации](symbols-1051.md#sym-1050365)

Комментарий исходника

```
Mirror Tool
```

<a id="sym-1050392"></a>

## FLandscapeEditorDetailCustomization_MiscTools::OnResetMirrorPointButtonClicked

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_MiscTools.h, строка 58 · prototype

```
FReply FLandscapeEditorDetailCustomization_MiscTools::OnResetMirrorPointButtonClicked()
```

[Разбор связанной реализации](symbols-1051.md#sym-1050366)

<a id="sym-1050393"></a>

## FLandscapeEditorDetailCustomization_MiscTools::HandleFlattenValueChanged

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_MiscTools.h, строка 61 · prototype

```
void FLandscapeEditorDetailCustomization_MiscTools::HandleFlattenValueChanged(float NewValue)
```

Комментарий исходника

```
Flatten Tool
```

<a id="sym-1050394"></a>

## FLandscapeEditorDetailCustomization_MiscTools::OnBeginFlattenToolEyeDrop

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_MiscTools.h, строка 62 · prototype

```
void FLandscapeEditorDetailCustomization_MiscTools::OnBeginFlattenToolEyeDrop()
```

[Разбор связанной реализации](symbols-1051.md#sym-1050374)

<a id="sym-1050395"></a>

## FLandscapeEditorDetailCustomization_MiscTools::OnCompletedFlattenToolEyeDrop

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_MiscTools.h, строка 63 · prototype

```
void FLandscapeEditorDetailCustomization_MiscTools::OnCompletedFlattenToolEyeDrop(bool Canceled)
```

[Разбор связанной реализации](symbols-1051.md#sym-1050375)

<a id="sym-1050396"></a>

## FLandscapeEditorDetailCustomization_MiscTools::GetFlattenValue

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_MiscTools.h, строка 64 · prototype

```
TOptional<float> FLandscapeEditorDetailCustomization_MiscTools::GetFlattenValue() const
```

[Разбор связанной реализации](symbols-1051.md#sym-1050367)

<a id="sym-1050397"></a>

## FLandscapeEditorDetailCustomization_MiscTools::GetFlattenTargetValueMin

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_MiscTools.h, строка 65 · prototype

```
TOptional<float> FLandscapeEditorDetailCustomization_MiscTools::GetFlattenTargetValueMin() const
```

[Разбор связанной реализации](symbols-1051.md#sym-1050368)

<a id="sym-1050398"></a>

## FLandscapeEditorDetailCustomization_MiscTools::GetFlattenTargetValueMid

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_MiscTools.h, строка 66 · prototype

```
float FLandscapeEditorDetailCustomization_MiscTools::GetFlattenTargetValueMid() const
```

[Разбор связанной реализации](symbols-1051.md#sym-1050369)

<a id="sym-1050399"></a>

## FLandscapeEditorDetailCustomization_MiscTools::GetFlattenTargetValueMax

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_MiscTools.h, строка 67 · prototype

```
TOptional<float> FLandscapeEditorDetailCustomization_MiscTools::GetFlattenTargetValueMax() const
```

[Разбор связанной реализации](symbols-1051.md#sym-1050370)

<a id="sym-1050400"></a>

## FLandscapeEditorDetailCustomization_MiscTools::GetFlattenTerraceIntervalValueMax

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_MiscTools.h, строка 68 · prototype

```
TOptional<float> FLandscapeEditorDetailCustomization_MiscTools::GetFlattenTerraceIntervalValueMax() const
```

[Разбор связанной реализации](symbols-1051.md#sym-1050371)

<a id="sym-1050401"></a>

## FLandscapeEditorDetailCustomization_MiscTools::GetMiscLandscapeErrorVisibility

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_MiscTools.h, строка 71 · prototype

```
EVisibility FLandscapeEditorDetailCustomization_MiscTools::GetMiscLandscapeErrorVisibility() const
```

[Разбор связанной реализации](symbols-1051.md#sym-1050372)

Комментарий исходника

```
Common Error handling
```

<a id="sym-1050402"></a>

## FLandscapeEditorDetailCustomization_MiscTools::GetMiscLandscapeErrorText

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_MiscTools.h, строка 72 · prototype

```
FText FLandscapeEditorDetailCustomization_MiscTools::GetMiscLandscapeErrorText() const
```

[Разбор связанной реализации](symbols-1051.md#sym-1050373)

<a id="sym-1050403"></a>

## FLandscapeEditorDetailCustomization_MiscTools::IsResetGizmoButtonShown

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_MiscTools.h, строка 75 · prototype

```
bool FLandscapeEditorDetailCustomization_MiscTools::IsResetGizmoButtonShown(TSharedPtr<IPropertyHandle> InProperty=nullptr)
```

Комментарий исходника

```
Current Gizmo customization (Import, Copy tools)
```

<a id="sym-1050404"></a>

## FLandscapeEditorDetailCustomization_MiscTools::ResetGizmoToOrigin

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_MiscTools.h, строка 76 · prototype

```
void FLandscapeEditorDetailCustomization_MiscTools::ResetGizmoToOrigin(TSharedPtr<IPropertyHandle> InProperty=nullptr)
```

[Разбор связанной реализации](symbols-1051.md#sym-1050351)

<a id="sym-1050405"></a>

## FLandscapeEditorArrayBuilder_NewTargetLayer::GenerateHeaderRowContent

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_NewLandscape.cpp, строка 76 · function

```
void FLandscapeEditorArrayBuilder_NewTargetLayer::GenerateHeaderRowContent(FDetailWidgetRow & NodeRow)
```

AST · строки 76–106

```
78 Объявляет — const TSharedPtr<IPropertyHandle> PropertyHandle = GetPropertyHandle();
79 Вызывает check(PropertyHandle)
81 Операция — NodeRow .FilterString(PropertyHandle->GetPropertyDisplayName()) .NameContent() [ PropertyHandle->CreatePropertyNameWidget() ] .ValueContent() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(5.0f, 0.0f, 0.0f, 0.0f) [ SNew(SButton) .ButtonStyle(FAppStyle::Get(), "SimpleButton") .ToolTipText(LOCTEXT("NewLandscape_AutoFillTargetLayers_Tip", "Auto-Fill Target Layer Assets")) .OnClicked_Static(&FLandscapeEditorArrayBuilder_NewTargetLayer::ShowAutoFillTargetLayerDialog) .IsEnabled_Static(&FLandscapeEditorArrayBuilder_NewTargetLayer::HasWeightmapTargetLayers) [ SNew(SImage) .Image(FAppStyle::GetBrush("LandscapeEditor.Layer.AutoFill")) ] ] ]
```

<a id="sym-1050406"></a>

## FLandscapeEditorArrayBuilder_NewTargetLayer::HandleAutoFillTargetLayers

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_NewLandscape.cpp, строка 108 · function

```
FReply FLandscapeEditorArrayBuilder_NewTargetLayer::HandleAutoFillTargetLayers(const bool bCreateAssetForEmptyLayers)
```

AST · строки 108–118

```
110 Если (const FEdModeLandscape* LandscapeEdMode = static_cast<FEdModeLandscape*>(GLevelEditorModeTools().GetActiveMode(FBuiltinEditorModes::EM_Landscape)))
112   Объявляет — FScopedTransaction Transaction(LOCTEXT("NewLandscape_AutoFillTargetLayers", "Auto-Fill Target Layer Assets"));
114   Вызывает LandscapeEdMode->UISettings->AutoFillTargetLayers(LandscapeEdMode->GetTargetLayerAssetPackagePath(), bCreateAssetForEmptyLayers)
117 Возвращает FReply::Handled()
```

<a id="sym-1050407"></a>

## FLandscapeEditorArrayBuilder_NewTargetLayer::ShowAutoFillTargetLayerDialog

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_NewLandscape.cpp, строка 120 · function

```
FReply FLandscapeEditorArrayBuilder_NewTargetLayer::ShowAutoFillTargetLayerDialog()
```

AST · строки 120–186

```
122 Если (const FEdModeLandscape* LandscapeEdMode = static_cast<FEdModeLandscape*>(GLevelEditorModeTools().GetActiveMode(FBuiltinEditorModes::EM_Landscape)))
124   Объявляет — const FString& DefaultTargetLayerAssetPath = LandscapeEdMode->GetTargetLayerAssetPackagePath();
126   Объявляет — bool bIsCreateAssetForEmptyLayersChecked = false;
128   Объявляет — const TSharedPtr<SCustomDialog> DialogWindow = SNew(SCustomDialog) .Title(LOCTEXT("TargetLayerAutoFillLayers", "Auto-Fill Target Layer Assets")) .HAlignButtonBox(HAlign_Center) .Buttons({ SCustomDialog::FButton( LOCTEXT("OK", "OK"), /*InOnClicked = */FSimpleDelegate::CreateLambda([&bIsCreateAssetForEmptyLayersChecked]() { HandleAutoFillTargetLayers(bIsCreateAssetForEmptyLayersChecked); }), SCustomDialog::EButtonRole::Confirm) .SetPrimary(true), SCustomDialog::FButton(LOCTEXT("Cancel", "Cancel"), /*InOnClicked = */FSimpleDelegate(), SCustomDialog::EButtonRole::Cancel) }) .ContentAreaPadding(10.0f) .Content() [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() [ SNew(STextBlock) .WrapTextAt(512.0f) .Text(FText::Format(LOCTEXT("TargetLayerAutoFillDialog", "This operation will assign the layer info assets found within the default asset folder {0} to the landscape's target layers."), FText::FromString(LandscapeEdMode->GetTargetLayerAssetPackagePath()))) ] + SVerticalBox::Slot() .AutoHeight() .Padding(0, 10.0f, 0, 0) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() [ SNew(SCheckBox) .IsChecked_Lambda([&bIsCreateAssetForEmptyLayersChecked]() { return bIsCreateAssetForEmptyLayersChecked ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; }) .OnCheckStateChanged_Lambda([&bIsCreateAssetForEmptyLayersChecked](ECheckBoxState InState) { bIsCreateAssetForEmptyLayersChecked = (InState == ECheckBoxState::Checked); }) ] + SHorizontalBox::Slot() .AutoWidth() [ SNew(STextBlock) .Text(LOCTEXT("TargetLayerAutoFillDialog_CreateNew", "Create new assets in the default folder if none are found.")) ] ] + SVerticalBox::Slot() .AutoHeight() .Padding(0, 20.0f, 0, 0) // Create spacing between details and prompt [ SNew(STextBlock) .Text(LOCTEXT("TargetLayerAutoFillDialog_Prompt", "Do you want to auto-fill all target layers?")) ] ];
182   Вызывает DialogWindow->ShowModal()
185 Возвращает FReply::Handled()
```

<a id="sym-1050408"></a>

## FLandscapeEditorArrayBuilder_NewTargetLayer::ShowAutoFillTargetLayerDialog::__anone31877490102

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_NewLandscape.cpp, строка 135 · function

```
FLandscapeEditorArrayBuilder_NewTargetLayer::ShowAutoFillTargetLayerDialog::__anone31877490102()
```

Лямбда AST · строки 135–137

```
134 Захват лямбды — [&bIsCreateAssetForEmptyLayersChecked]
136 Вызывает HandleAutoFillTargetLayers(bIsCreateAssetForEmptyLayersChecked)
```

<a id="sym-1050409"></a>

## FLandscapeEditorArrayBuilder_NewTargetLayer::ShowAutoFillTargetLayerDialog::__anone31877490202

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_NewLandscape.cpp, строка 163 · function

```
FLandscapeEditorArrayBuilder_NewTargetLayer::ShowAutoFillTargetLayerDialog::__anone31877490202()
```

Лямбда AST · строки 163–163

```
163 Захват лямбды — [&bIsCreateAssetForEmptyLayersChecked]
163 Возвращает bIsCreateAssetForEmptyLayersChecked ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-1050410"></a>

## FLandscapeEditorArrayBuilder_NewTargetLayer::ShowAutoFillTargetLayerDialog::__anone31877490302

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_NewLandscape.cpp, строка 164 · function

```
FLandscapeEditorArrayBuilder_NewTargetLayer::ShowAutoFillTargetLayerDialog::__anone31877490302(ECheckBoxState InState)
```

Лямбда AST · строки 164–164

```
164 Захват лямбды — [&bIsCreateAssetForEmptyLayersChecked]
164 Записывает в bIsCreateAssetForEmptyLayersChecked значение (InState == ECheckBoxState::Checked)
```

<a id="sym-1050411"></a>

## FLandscapeEditorArrayBuilder_NewTargetLayer::HasWeightmapTargetLayers

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_NewLandscape.cpp, строка 188 · function

```
bool FLandscapeEditorArrayBuilder_NewTargetLayer::HasWeightmapTargetLayers()
```

AST · строки 188–196

```
190 Если (const FEdModeLandscape* LandscapeEdMode = static_cast<FEdModeLandscape*>(GLevelEditorModeTools().GetActiveMode(FBuiltinEditorModes::EM_Landscape)))
192   Возвращает !LandscapeEdMode->UISettings->NewLandscape_Layers.IsEmpty()
195 Возвращает false
```

<a id="sym-1050412"></a>

## FLandscapeEditorDetailCustomization_NewLandscape::MakeInstance

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_NewLandscape.cpp, строка 198 · function

```
TSharedRef<IDetailCustomization> FLandscapeEditorDetailCustomization_NewLandscape::MakeInstance()
```

Возвращает результат MakeShareable с аргументами new FLandscapeEditorDetailCustomization_NewLandscape. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 198–201

```
200 Возвращает MakeShareable(new FLandscapeEditorDetailCustomization_NewLandscape)
```

<a id="sym-1050413"></a>

## FLandscapeEditorDetailCustomization_NewLandscape::CustomizeDetails

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_NewLandscape.cpp, строка 204 · function

```
BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION void FLandscapeEditorDetailCustomization_NewLandscape::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 204–781

```
206 Если (!IsToolActive("NewLandscape"))
208   Завершает вызов без значения
211 Объявляет — IDetailCategoryBuilder& NewLandscapeCategory = DetailBuilder.EditCategory("New Landscape");
213 Операция — NewLandscapeCategory.AddCustomRow(FText::GetEmpty()) [ SNew(SBox) .Padding(2.0f) .HAlign(HAlign_Center) [ SNew(SSegmentedControl<ENewLandscapePreviewMode>) .Value_Lambda([this]() { FEdModeLandscape* LandscapeEdMode = GetEditorMode(); return LandscapeEdMode ? LandscapeEdMode->NewLandscapePreviewMode : ENewLandscapePreviewMode::NewLandscape; }) .OnValueChanged_Lambda([this](ENewLandscapePreviewMode Mode) { FEdModeLandscape* LandscapeEdMode = GetEditorMode(); if (LandscapeEdMode != nullptr) { LandscapeEdMode->NewLandscapePreviewMode = Mode; } }) +SSegmentedControl<ENewLandscapePreviewMode>::Slot(ENewLandscapePreviewMode::NewLandscape) .Text(LOCTEXT("NewLandscape", "Create New")) + SSegmentedControl<ENewLandscapePreviewMode>::Slot(ENewLandscapePreviewMode::ImportLandscape) .Text(LOCTEXT("ImportLandscape", "Import from File")) ] ]
242 Объявляет — TSharedRef<IPropertyHandle> PropertyHandle_FlipYAxis = DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(ULandscapeEditorObject, bFlipYAxis));
243 Вызывает NewLandscapeCategory.AddProperty(PropertyHandle_FlipYAxis).Visibility(MakeAttributeLambda([]() { FEdModeLandscape* LandscapeEdMode = GetEditorMode(); if (LandscapeEdMode != nullptr) { if ((LandscapeEdMode->NewLandscapePreviewMode == ENewLandscapePreviewMode::ImportLandscape) && !LandscapeEdMode->UseSingleFileImport()) { return EVisibility::Visible; } } return EVisibility::Collapsed; }))
257 Вызывает PropertyHandle_FlipYAxis->SetOnPropertyValueChanged(FSimpleDelegate::CreateLambda([this]() { OnImportHeightmapFilenameChanged(); }))
259 Объявляет — TSharedRef<IPropertyHandle> PropertyHandle_GridSize = DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(ULandscapeEditorObject, WorldPartitionGridSize));
260 Объявляет — TSharedRef<IPropertyHandle> PropertyHandle_RegionSize = DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(ULandscapeEditorObject, WorldPartitionRegionSize));
262 Объявляет — FEdModeLandscape* LandscapeEdMode = GetEditorMode();
263 Если (LandscapeEdMode->GetWorld()->GetSubsystem<ULandscapeSubsystem>()->IsGridBased())
265   Вызывает NewLandscapeCategory.AddProperty(PropertyHandle_GridSize)
266   Вызывает NewLandscapeCategory.AddProperty(PropertyHandle_RegionSize)
268 Иначе
270   Вызывает DetailBuilder.HideProperty(PropertyHandle_GridSize)
271   Вызывает DetailBuilder.HideProperty(PropertyHandle_RegionSize)
274 Объявляет — TSharedRef<IPropertyHandle> PropertyHandle_HeightmapFilename = DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(ULandscapeEditorObject, ImportLandscape_HeightmapFilename));
275 Объявляет — TSharedRef<IPropertyHandle> PropertyHandle_HeightmapImportResult = DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(ULandscapeEditorObject, ImportLandscape_HeightmapImportResult));
276 Объявляет — TSharedRef<IPropertyHandle> PropertyHandle_HeightmapErrorMessage = DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(ULandscapeEditorObject, ImportLandscape_HeightmapErrorMessage));
277 Вызывает DetailBuilder.HideProperty(PropertyHandle_HeightmapImportResult)
278 Вызывает DetailBuilder.HideProperty(PropertyHandle_HeightmapErrorMessage)
279 Вызывает PropertyHandle_HeightmapFilename->SetOnPropertyValueChanged(FSimpleDelegate::CreateLambda([this, PropertyHandle_HeightmapFilename]() { FLandscapeEditorDetailCustomization_ImportExport::FormatFilename(PropertyHandle_HeightmapFilename, /*bForExport = */false); OnImportHeightmapFilenameChanged(); }))
284 Операция — NewLandscapeCategory.AddProperty(PropertyHandle_HeightmapFilename) .Visibility(TAttribute<EVisibility>::Create(TAttribute<EVisibility>::FGetter::CreateStatic(&GetVisibilityOnlyInNewLandscapeMode, ENewLandscapePreviewMode::ImportLandscape))) .CustomWidget() .NameContent() [ PropertyHandle_HeightmapFilename->CreatePropertyNameWidget() ] .ValueContent() .MinDesiredWidth(250.0f) .MaxDesiredWidth(0) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .Padding(0,0,2,0) [ SNew(SErrorText) .Visibility_Static(&GetHeightmapErrorVisibility, PropertyHandle_HeightmapImportResult) .BackgroundColor_Static(&GetHeightmapErrorColor, PropertyHandle_HeightmapImportResult) .ErrorText(NSLOCTEXT("UnrealEd", "Error", "!")) .ToolTip( SNew(SToolTip) .Text_Static(&GetPropertyValue<FText>, PropertyHandle_HeightmapErrorMessage) ) ] + SHorizontalBox::Slot() .FillWidth(1) [ SNew(SBox) // This path is edited via a SEditableTextBox (rather than using CreatePropertyValueWidget) so we have to specify a tooltip in order to display the full path if // the text box is to small to display the entire thing .ToolTipText_Static(&GetPropertyValueText, PropertyHandle_HeightmapFilename) [ SNew(SEditableTextBox) .Font(DetailBuilder.GetDetailFont()) .Text_Static(&GetPropertyValueText, PropertyHandle_HeightmapFilename) .OnTextCommitted_Static(&SetImportHeightmapFilenameString, PropertyHandle_HeightmapFilename) .HintText(LOCTEXT("Import_HeightmapNotSet", "(Please specify a heightmap)")) ] ] + SHorizontalBox::Slot() .AutoWidth() .Padding(1,0,0,0) [ SNew(SButton) //.Font(DetailBuilder.GetDetailFont()) .ContentPadding(FMargin(4, 0)) .Text(NSLOCTEXT("UnrealEd", "GenericOpenDialog", "...")) .OnClicked_Static(&OnImportHeightmapFilenameButtonClicked, PropertyHandle_HeightmapFilename) ] ]
336 Операция — NewLandscapeCategory.AddCustomRow(LOCTEXT("HeightmapResolution", "Heightmap Resolution")) .Visibility(TAttribute<EVisibility>::Create(TAttribute<EVisibility>::FGetter::CreateStatic(&GetVisibilityOnlyInNewLandscapeMode, ENewLandscapePreviewMode::ImportLandscape))) .NameContent() [ SNew(SBox) .VAlign(VAlign_Center) .Padding(FMargin(2)) [ SNew(STextBlock) .Font(DetailBuilder.GetDetailFont()) .Text(LOCTEXT("HeightmapResolution", "Heightmap Resolution")) .ToolTipText(LOCTEXT("ImportResolutionTooltip", "Possible resolutions for the selected image")) ] ] .ValueContent() [ SNew(SBox) .Padding(FMargin(0,0,12,0)) // Line up with the other properties due to having no reset to default button [ SNew(SComboButton) .OnGetMenuContent(this, &FLandscapeEditorDetailCustomization_NewLandscape::GetImportLandscapeResolutionMenu) .ContentPadding(2.0f) .ButtonContent() [ SNew(STextBlock) .Font(DetailBuilder.GetDetailFont()) .Text(this, &FLandscapeEditorDetailCustomization_NewLandscape::GetImportLandscapeResolution) ] ] ]
367 Объявляет — TSharedRef<IPropertyHandle> PropertyHandle_Material = DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(ULandscapeEditorObject, NewLandscape_Material));
368 Объявляет — IDetailPropertyRow& MaterialPropertyRow = NewLandscapeCategory.AddProperty(PropertyHandle_Material);
371 Объявляет — FIsResetToDefaultVisible IsResetVisible = FIsResetToDefaultVisible::CreateSP(this, &FLandscapeEditorDetailCustomization_NewLandscape::ShouldShowResetMaterialToDefault);
372 Объявляет — FResetToDefaultHandler ResetHandler = FResetToDefaultHandler::CreateSP(this, &FLandscapeEditorDetailCustomization_NewLandscape::ResetMaterialToDefault);
373 Объявляет — FResetToDefaultOverride ResetOverride = FResetToDefaultOverride::Create(IsResetVisible, ResetHandler);
375 Вызывает MaterialPropertyRow.OverrideResetToDefault(ResetOverride)
377 Объявляет — TSharedRef<IPropertyHandle> PropertyHandle_AlphamapType = DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(ULandscapeEditorObject, ImportLandscape_AlphamapType));
378 Вызывает NewLandscapeCategory.AddProperty(PropertyHandle_AlphamapType) .Visibility(TAttribute<EVisibility>::Create(TAttribute<EVisibility>::FGetter::CreateStatic(&GetVisibilityOnlyInNewLandscapeMode, ENewLandscapePreviewMode::ImportLandscape)))
381 Объявляет — TSharedRef<IPropertyHandle> PropertyHandle_TargetLayerAssetFilePath = DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(ULandscapeEditorObject, TargetLayerAssetFilePath));
382 Вызывает NewLandscapeCategory.AddProperty(PropertyHandle_TargetLayerAssetFilePath)
384 Объявляет — TSharedRef<IPropertyHandle> PropertyHandle_Layers = DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(ULandscapeEditorObject, NewLandscape_Layers));
385 Объявляет — TSharedPtr<FLandscapeEditorArrayBuilder_NewTargetLayer> ArrayBuilder = MakeShared<FLandscapeEditorArrayBuilder_NewTargetLayer>(PropertyHandle_Layers);
386 Вызывает ArrayBuilder->OnGenerateArrayElementWidget(FOnGenerateArrayElementWidget::CreateSP(this, &FLandscapeEditorDetailCustomization_NewLandscape::GenerateLayersArrayElementWidget))
388 Вызывает NewLandscapeCategory.AddCustomBuilder(ArrayBuilder.ToSharedRef())
390 Операция — NewLandscapeCategory.AddCustomRow(LOCTEXT("LayersLabel", "Layers")) .Visibility(TAttribute<EVisibility>(this, &FLandscapeEditorDetailCustomization_NewLandscape::GetMaterialTipVisibility)) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .Padding(15, 12, 0, 12) [ SNew(STextBlock) .Font(DetailBuilder.GetDetailFont()) .Text(LOCTEXT("Material_Tip", "Hint: Assign a material to see the landscape layers it handles. Use Auto-Fill button to populate layer assets.")) ] ]
403 Объявляет — TSharedRef<IPropertyHandle> PropertyHandle_Location = DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(ULandscapeEditorObject, NewLandscape_Location));
404 Объявляет — TSharedRef<IPropertyHandle> PropertyHandle_Location_X = PropertyHandle_Location->GetChildHandle("X").ToSharedRef();
405 Объявляет — TSharedRef<IPropertyHandle> PropertyHandle_Location_Y = PropertyHandle_Location->GetChildHandle("Y").ToSharedRef();
406 Объявляет — TSharedRef<IPropertyHandle> PropertyHandle_Location_Z = PropertyHandle_Location->GetChildHandle("Z").ToSharedRef();
408 Объявляет — IDetailPropertyRow& LocationPropertyRow = NewLandscapeCategory.AddProperty(PropertyHandle_Location);
410 Объявляет — FIsResetToDefaultVisible IsResetLocationVisible = FIsResetToDefaultVisible::CreateSP(this, &FLandscapeEditorDetailCustomization_NewLandscape::ShouldShowResetLocationlToDefault);
411 Объявляет — FResetToDefaultHandler ResetLocationHandler = FResetToDefaultHandler::CreateSP(this, &FLandscapeEditorDetailCustomization_NewLandscape::ResetLocationToDefault);
412 Объявляет — FResetToDefaultOverride ResetLocationOverride = FResetToDefaultOverride::Create(IsResetLocationVisible, ResetLocationHandler);
414 Вызывает LocationPropertyRow.OverrideResetToDefault(ResetLocationOverride)
416 Операция — LocationPropertyRow .CustomWidget() .NameContent() [ PropertyHandle_Location->CreatePropertyNameWidget() ] .ValueContent() .MinDesiredWidth(125.0f * 3.0f) // copied from FComponentTransformDetails .MaxDesiredWidth(125.0f * 3.0f) [ SNew(SNumericVectorInputBox<FVector::FReal>) .bColorAxisLabels(true) .Font(DetailBuilder.GetDetailFont()) .X_Static(&GetOptionalPropertyValue<FVector::FReal>, PropertyHandle_Location_X) .Y_Static(&GetOptionalPropertyValue<FVector::FReal>, PropertyHandle_Location_Y) .Z_Static(&GetOptionalPropertyValue<FVector::FReal>, PropertyHandle_Location_Z) .OnXCommitted_Static(&SetPropertyValue<FVector::FReal>, PropertyHandle_Location_X) .OnYCommitted_Static(&SetPropertyValue<FVector::FReal>, PropertyHandle_Location_Y) .OnZCommitted_Static(&SetPropertyValue<FVector::FReal>, PropertyHandle_Location_Z) .OnXChanged_Lambda([=](FVector::FReal NewValue) { PropertyHandle_Location_X->SetValue(NewValue, EPropertyValueSetFlags::InteractiveChange); }) .OnYChanged_Lambda([=](FVector::FReal NewValue) { PropertyHandle_Location_Y->SetValue(NewValue, EPropertyValueSetFlags::InteractiveChange); }) .OnZChanged_Lambda([=](FVector::FReal NewValue) { PropertyHandle_Location_Z->SetValue(NewValue, EPropertyValueSetFlags::InteractiveChange); }) .AllowSpin(true) ]
441 Объявляет — TSharedRef<IPropertyHandle> PropertyHandle_Rotation = DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(ULandscapeEditorObject, NewLandscape_Rotation));
442 Объявляет — TSharedRef<IPropertyHandle> PropertyHandle_Rotation_Roll = PropertyHandle_Rotation->GetChildHandle("Roll").ToSharedRef();
443 Объявляет — TSharedRef<IPropertyHandle> PropertyHandle_Rotation_Pitch = PropertyHandle_Rotation->GetChildHandle("Pitch").ToSharedRef();
444 Объявляет — TSharedRef<IPropertyHandle> PropertyHandle_Rotation_Yaw = PropertyHandle_Rotation->GetChildHandle("Yaw").ToSharedRef();
446 Объявляет — IDetailPropertyRow& RotationPropertyRow = NewLandscapeCategory.AddProperty(PropertyHandle_Rotation);
448 Объявляет — FIsResetToDefaultVisible IsResetRotationVisible = FIsResetToDefaultVisible::CreateSP(this, &FLandscapeEditorDetailCustomization_NewLandscape::ShouldShowResetRotationToDefault);
449 Объявляет — FResetToDefaultHandler ResetRotationHandler = FResetToDefaultHandler::CreateSP(this, &FLandscapeEditorDetailCustomization_NewLandscape::ResetRotationToDefault);
450 Объявляет — FResetToDefaultOverride ResetRotationOverride = FResetToDefaultOverride::Create(IsResetRotationVisible, ResetRotationHandler);
452 Вызывает RotationPropertyRow.OverrideResetToDefault(ResetRotationOverride)
454 Операция — RotationPropertyRow .CustomWidget() .NameContent() [ PropertyHandle_Rotation->CreatePropertyNameWidget() ] .ValueContent() .MinDesiredWidth(125.0f * 3.0f) // copied from FComponentTransformDetails .MaxDesiredWidth(125.0f * 3.0f) [ SNew(SNumericRotatorInputBox<FRotator::FReal>) .bColorAxisLabels(true) .Font(DetailBuilder.GetDetailFont()) .Roll_Static(&GetOptionalPropertyValue<FRotator::FReal>, PropertyHandle_Rotation_Roll) .Pitch_Static(&GetOptionalPropertyValue<FRotator::FReal>, PropertyHandle_Rotation_Pitch) .Yaw_Static(&GetOptionalPropertyValue<FRotator::FReal>, PropertyHandle_Rotation_Yaw) .OnYawCommitted_Static(&SetPropertyValue<FRotator::FReal>, PropertyHandle_Rotation_Yaw) // not allowed to roll or pitch landscape .OnYawChanged_Lambda([=](FRotator::FReal NewValue){ PropertyHandle_Rotation_Yaw->SetValue(NewValue, EPropertyValueSetFlags::InteractiveChange); }) .AllowSpin(true) ]
475 Объявляет — TSharedRef<IPropertyHandle> PropertyHandle_Scale = DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(ULandscapeEditorObject, NewLandscape_Scale));
476 Объявляет — TSharedRef<IPropertyHandle> PropertyHandle_Scale_X = PropertyHandle_Scale->GetChildHandle("X").ToSharedRef();
477 Объявляет — TSharedRef<IPropertyHandle> PropertyHandle_Scale_Y = PropertyHandle_Scale->GetChildHandle("Y").ToSharedRef();
478 Объявляет — TSharedRef<IPropertyHandle> PropertyHandle_Scale_Z = PropertyHandle_Scale->GetChildHandle("Z").ToSharedRef();
480 Объявляет — IDetailPropertyRow& ScalePropertyRow = NewLandscapeCategory.AddProperty(PropertyHandle_Scale);
482 Объявляет — FIsResetToDefaultVisible IsResetScaleVisible = FIsResetToDefaultVisible::CreateSP(this, &FLandscapeEditorDetailCustomization_NewLandscape::ShouldShowResetScaleToDefault);
483 Объявляет — FResetToDefaultHandler ResetScaleHandler = FResetToDefaultHandler::CreateSP(this, &FLandscapeEditorDetailCustomization_NewLandscape::ResetScaleToDefault);
484 Объявляет — FResetToDefaultOverride ResetScaleOverride = FResetToDefaultOverride::Create(IsResetScaleVisible, ResetScaleHandler);
486 Вызывает ScalePropertyRow.OverrideResetToDefault(ResetScaleOverride)
488 Операция — ScalePropertyRow .CustomWidget() .NameContent() [ PropertyHandle_Scale->CreatePropertyNameWidget() ] .ValueContent() .MinDesiredWidth(125.0f * 3.0f) // copied from FComponentTransformDetails .MaxDesiredWidth(125.0f * 3.0f) [ SNew(SNumericVectorInputBox<FVector::FReal>) .bColorAxisLabels(true) .Font(DetailBuilder.GetDetailFont()) .X_Static(&GetOptionalPropertyValue<FVector::FReal>, PropertyHandle_Scale_X) .Y_Static(&GetOptionalPropertyValue<FVector::FReal>, PropertyHandle_Scale_Y) .Z_Static(&GetOptionalPropertyValue<FVector::FReal>, PropertyHandle_Scale_Z) .OnXCommitted_Static(&SetScale, PropertyHandle_Scale_X) .OnYCommitted_Static(&SetScale, PropertyHandle_Scale_Y) .OnZCommitted_Static(&SetScale, PropertyHandle_Scale_Z) .OnXChanged_Lambda([=](FVector::FReal NewValue) { PropertyHandle_Scale_X->SetValue(NewValue, EPropertyValueSetFlags::InteractiveChange); }) .OnYChanged_Lambda([=](FVector::FReal NewValue) { PropertyHandle_Scale_Y->SetValue(NewValue, EPropertyValueSetFlags::InteractiveChange); }) .OnZChanged_Lambda([=](FVector::FReal NewValue) { PropertyHandle_Scale_Z->SetValue(NewValue, EPropertyValueSetFlags::InteractiveChange); }) .AllowSpin(true) ]
513 Объявляет — TSharedRef<IPropertyHandle> PropertyHandle_QuadsPerSection = DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(ULandscapeEditorObject, NewLandscape_QuadsPerSection));
514 Операция — NewLandscapeCategory.AddProperty(PropertyHandle_QuadsPerSection) .CustomWidget() .NameContent() [ PropertyHandle_QuadsPerSection->CreatePropertyNameWidget() ] .ValueContent() [ SNew(SComboButton) .OnGetMenuContent_Static(&GetSectionSizeMenu, PropertyHandle_QuadsPerSection) .ContentPadding(2.0f) .ButtonContent() [ SNew(STextBlock) .Font(DetailBuilder.GetDetailFont()) .Text_Static(&GetSectionSize, PropertyHandle_QuadsPerSection) ] ]
533 Объявляет — TSharedRef<IPropertyHandle> PropertyHandle_SectionsPerComponent = DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(ULandscapeEditorObject, NewLandscape_SectionsPerComponent));
534 Операция — NewLandscapeCategory.AddProperty(PropertyHandle_SectionsPerComponent) .CustomWidget() .NameContent() [ PropertyHandle_SectionsPerComponent->CreatePropertyNameWidget() ] .ValueContent() [ SNew(SComboButton) .OnGetMenuContent_Static(&GetSectionsPerComponentMenu, PropertyHandle_SectionsPerComponent) .ContentPadding(2.0f) .ButtonContent() [ SNew(STextBlock) .Font(DetailBuilder.GetDetailFont()) .Text_Static(&GetSectionsPerComponent, PropertyHandle_SectionsPerComponent) ] ]
553 Объявляет — TSharedRef<IPropertyHandle> PropertyHandle_ComponentCount = DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(ULandscapeEditorObject, NewLandscape_ComponentCount));
554 Объявляет — TSharedRef<IPropertyHandle> PropertyHandle_ComponentCount_X = PropertyHandle_ComponentCount->GetChildHandle("X").ToSharedRef();
555 Объявляет — TSharedRef<IPropertyHandle> PropertyHandle_ComponentCount_Y = PropertyHandle_ComponentCount->GetChildHandle("Y").ToSharedRef();
556 Операция — NewLandscapeCategory.AddProperty(PropertyHandle_ComponentCount) .CustomWidget() .NameContent() [ PropertyHandle_ComponentCount->CreatePropertyNameWidget() ] .ValueContent() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .FillWidth(1) [ SNew(SNumericEntryBox<int32>) .Font(DetailBuilder.GetDetailFont()) .MinValue(1) .MaxValue_Lambda(LandscapeEditorUtils::GetMaxSizeInComponents) .MinSliderValue(1) .MaxSliderValue_Lambda(LandscapeEditorUtils::GetMaxSizeInComponents) .AllowSpin(true) .UndeterminedString(NSLOCTEXT("PropertyEditor", "MultipleValues", "Multiple Values")) .Value_Static(&FLandscapeEditorDetailCustomization_Base::OnGetValue<int32>, PropertyHandle_ComponentCount_X) .OnValueChanged_Static(&FLandscapeEditorDetailCustomization_Base::OnValueChanged<int32>, PropertyHandle_ComponentCount_X) .OnValueCommitted_Static(&FLandscapeEditorDetailCustomization_Base::OnValueCommitted<int32>, PropertyHandle_ComponentCount_X) ] + SHorizontalBox::Slot() .AutoWidth() .Padding(2, 0) .VAlign(VAlign_Center) [ SNew(STextBlock) .Font(DetailBuilder.GetDetailFont()) .Text(FText::FromString(FString().AppendChar(0xD7))) // Multiply sign ] + SHorizontalBox::Slot() .FillWidth(1) [ SNew(SNumericEntryBox<int32>) .Font(DetailBuilder.GetDetailFont()) .MinValue(1) .MaxValue_Lambda(LandscapeEditorUtils::GetMaxSizeInComponents) .MinSliderValue(1) .MaxSliderValue_Lambda(LandscapeEditorUtils::GetMaxSizeInComponents) .AllowSpin(true) .UndeterminedString(NSLOCTEXT("PropertyEditor", "MultipleValues", "Multiple Values")) .Value_Static(&FLandscapeEditorDetailCustomization_Base::OnGetValue<int32>, PropertyHandle_ComponentCount_Y) .OnValueChanged_Static(&FLandscapeEditorDetailCustomization_Base::OnValueChanged<int32>, PropertyHandle_ComponentCount_Y) .OnValueCommitted_Static(&FLandscapeEditorDetailCustomization_Base::OnValueCommitted<int32>, PropertyHandle_ComponentCount_Y) ] ]
606 Операция — NewLandscapeCategory.AddCustomRow(LOCTEXT("Resolution", "Overall Resolution")) .RowTag("LandscapeEditor.OverallResolution") .NameContent() [ SNew(SBox) .VAlign(VAlign_Center) .Padding(FMargin(2)) [ SNew(STextBlock) .Font(DetailBuilder.GetDetailFont()) .Text(LOCTEXT("Resolution", "Overall Resolution")) .ToolTipText(TAttribute<FText>(this, &FLandscapeEditorDetailCustomization_NewLandscape::GetOverallResolutionTooltip)) ] ] .ValueContent() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .FillWidth(1) [ SNew(SNumericEntryBox<int32>) .Font(DetailBuilder.GetDetailFont()) .MinValue(1) .MaxValue(8192) .MinSliderValue(1) .MaxSliderValue(8192) .AllowSpin(true) //.MinSliderValue(TAttribute<TOptional<int32> >(this, &FLandscapeEditorDetailCustomization_NewLandscape::GetMinLandscapeResolution)) //.MaxSliderValue(TAttribute<TOptional<int32> >(this, &FLandscapeEditorDetailCustomization_NewLandscape::GetMaxLandscapeResolution)) .Value(this, &FLandscapeEditorDetailCustomization_NewLandscape::GetLandscapeResolutionX) .OnValueChanged_Lambda([this](int32 NewValue) { OnChangeLandscapeResolutionX(NewValue, false); }) .OnValueCommitted_Lambda([this](int32 NewValue, ETextCommit::Type) { OnChangeLandscapeResolutionX(NewValue, true); }) .OnBeginSliderMovement_Lambda([this]() { bUsingSlider = true; GEditor->BeginTransaction(LOCTEXT("ChangeResolutionX_Transaction", "Change Landscape Resolution X")); }) .OnEndSliderMovement_Lambda([this](double) { GEditor->EndTransaction(); bUsingSlider = false; }) ] + SHorizontalBox::Slot() .AutoWidth() .Padding(2, 0) .VAlign(VAlign_Center) [ SNew(STextBlock) .Font(DetailBuilder.GetDetailFont()) .Text(FText::FromString(FString().AppendChar(0xD7))) // Multiply sign ] + SHorizontalBox::Slot() .FillWidth(1) [ SNew(SNumericEntryBox<int32>) .Font(DetailBuilder.GetDetailFont()) .MinValue(1) .MaxValue(8192) .MinSliderValue(1) .MaxSliderValue(8192) .AllowSpin(true) //.MinSliderValue(TAttribute<TOptional<int32> >(this, &FLandscapeEditorDetailCustomization_NewLandscape::GetMinLandscapeResolution)) //.MaxSliderValue(TAttribute<TOptional<int32> >(this, &FLandscapeEditorDetailCustomization_NewLandscape::GetMaxLandscapeResolution)) .Value(this, &FLandscapeEditorDetailCustomization_NewLandscape::GetLandscapeResolutionY) .OnValueChanged_Lambda([this](int32 NewValue) { OnChangeLandscapeResolutionY(NewValue, false); }) .OnValueCommitted_Lambda([this](int32 NewValue, ETextCommit::Type) { OnChangeLandscapeResolutionY(NewValue, true); }) .OnBeginSliderMovement_Lambda([this]() { bUsingSlider = true; GEditor->BeginTransaction(LOCTEXT("ChangeResolutionY_Transaction", "Change Landscape Resolution Y")); }) .OnEndSliderMovement_Lambda([this](double) { GEditor->EndTransaction(); bUsingSlider = false; }) ] ]
698 Операция — NewLandscapeCategory.AddCustomRow(LOCTEXT("TotalComponents", "Total Components")) .RowTag("LandscapeEditor.TotalComponents") .NameContent() [ SNew(SBox) .VAlign(VAlign_Center) .Padding(FMargin(2)) [ SNew(STextBlock) .Font(DetailBuilder.GetDetailFont()) .Text(LOCTEXT("TotalComponents", "Total Components")) .ToolTipText(LOCTEXT("NewLandscape_TotalComponents", "The total number of components that will be created for this landscape.")) ] ] .ValueContent() .VAlign(VAlign_Center) [ SNew(SEditableTextBox) .IsReadOnly(true) .Font(DetailBuilder.GetDetailFont()) .Text(this, &FLandscapeEditorDetailCustomization_NewLandscape::GetTotalComponentCount) ]
721 Операция — NewLandscapeCategory.AddCustomRow(FText::GetEmpty()).WholeRowContent() .VAlign(VAlign_Center) .HAlign(HAlign_Right) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .Padding(4,0) .AutoWidth() [ SNew(SButton) .Visibility_Static(&GetVisibilityOnlyInNewLandscapeMode, ENewLandscapePreviewMode::NewLandscape) .Text(LOCTEXT("FillWorld", "Fill World")) .ToolTipText(LOCTEXT("FillWorldTooltip", "Automatically set the component count such that the landscape fills the entire world (up to the maximum supported landscape resolution)")) .AddMetaData<FTutorialMetaData>(FTutorialMetaData(TEXT("FillWorldButton"), TEXT("LevelEditorToolBox"))) .OnClicked(this, &FLandscapeEditorDetailCustomization_NewLandscape::OnFillWorldButtonClicked) ] + SHorizontalBox::Slot() .Padding(4, 0) .AutoWidth() [ SNew(SButton) .Visibility_Static(&GetVisibilityOnlyInNewLandscapeMode, ENewLandscapePreviewMode::ImportLandscape) .Text(LOCTEXT("FitToData", "Fit To Data")) .ToolTipText(LOCTEXT("FitToDataTooltip", "Try to find a section size and number of sections that exactly matches the dimensions of the import data")) .AddMetaData<FTagMetaData>(TEXT("ImportButton")) .OnClicked(this, &FLandscapeEditorDetailCustomization_NewLandscape::OnFitImportDataButtonClicked) .IsEnabled(this, &FLandscapeEditorDetailCustomization_NewLandscape::GetImportButtonIsEnabled) ] + SHorizontalBox::Slot() .Padding(4, 0) .AutoWidth() [ SNew(SPrimaryButton) .Visibility_Static(&GetVisibilityOnlyInNewLandscapeMode, ENewLandscapePreviewMode::NewLandscape) .Text(LOCTEXT("Create", "Create")) .ToolTipText(LOCTEXT("CreateTooltip", "Create the landscape based on the currently selected parameters")) .AddMetaData<FTutorialMetaData>(FTutorialMetaData(TEXT("CreateButton"), TEXT("LevelEditorToolBox"))) .OnClicked(this, &FLandscapeEditorDetailCustomization_NewLandscape::OnCreateButtonClicked) .IsEnabled(this, &FLandscapeEditorDetailCustomization_NewLandscape::IsCreateButtonEnabled) ] + SHorizontalBox::Slot() .Padding(4, 0) .AutoWidth() [ SNew(SButton) .Visibility_Static(&GetVisibilityOnlyInNewLandscapeMode, ENewLandscapePreviewMode::ImportLandscape) .Text(LOCTEXT("Import", "Import")) .ToolTipText(LOCTEXT("ImportTooltip", "Create the landscape based on the currently selected parameters and applies the import data onto it")) .OnClicked(this, &FLandscapeEditorDetailCustomization_NewLandscape::OnCreateButtonClicked) .IsEnabled(this, &FLandscapeEditorDetailCustomization_NewLandscape::GetImportButtonIsEnabled) ] ]
774 Вызывает NewLandscapeCategory.AddCustomRow(FText::GetEmpty()) .WholeRowContent() [ SNew(SWarningOrErrorBox) .Message(this, &FLandscapeEditorDetailCustomization_NewLandscape::GetNewLandscapeErrorText) ] .Visibility(TAttribute<EVisibility>(this, &FLandscapeEditorDetailCustomization_NewLandscape::GetNewLandscapeErrorVisibility))
```

<a id="sym-1050414"></a>

## FLandscapeEditorDetailCustomization_NewLandscape::CustomizeDetails::__anone31877490402

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_NewLandscape.cpp, строка 221 · function

```
FLandscapeEditorDetailCustomization_NewLandscape::CustomizeDetails::__anone31877490402()
```

Лямбда AST · строки 221–225

```
220 Захват лямбды — [this]
222 Объявляет — FEdModeLandscape* LandscapeEdMode = GetEditorMode();
223 Возвращает LandscapeEdMode ? LandscapeEdMode->NewLandscapePreviewMode : ENewLandscapePreviewMode::NewLandscape
```

<a id="sym-1050415"></a>

## FLandscapeEditorDetailCustomization_NewLandscape::CustomizeDetails::__anone31877490502

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_NewLandscape.cpp, строка 227 · function

```
FLandscapeEditorDetailCustomization_NewLandscape::CustomizeDetails::__anone31877490502(ENewLandscapePreviewMode Mode)
```

Лямбда AST · строки 227–233

```
226 Захват лямбды — [this]
228 Объявляет — FEdModeLandscape* LandscapeEdMode = GetEditorMode();
229 Если (LandscapeEdMode != nullptr)
231   Записывает в LandscapeEdMode->NewLandscapePreviewMode значение Mode
```

<a id="sym-1050416"></a>

## FLandscapeEditorDetailCustomization_NewLandscape::CustomizeDetails::__anone31877490602

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_NewLandscape.cpp, строка 244 · function

```
FLandscapeEditorDetailCustomization_NewLandscape::CustomizeDetails::__anone31877490602()
```

Лямбда AST · строки 244–255

```
243 Захват лямбды — []
245 Объявляет — FEdModeLandscape* LandscapeEdMode = GetEditorMode();
246 Если (LandscapeEdMode != nullptr)
248   Если ((LandscapeEdMode->NewLandscapePreviewMode == ENewLandscapePreviewMode::ImportLandscape) && !LandscapeEdMode->UseSingleFileImport())
250     Возвращает EVisibility::Visible
254 Возвращает EVisibility::Collapsed
```

<a id="sym-1050417"></a>

## FLandscapeEditorDetailCustomization_NewLandscape::CustomizeDetails::__anone31877490702

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_NewLandscape.cpp, строка 257 · function

```
FLandscapeEditorDetailCustomization_NewLandscape::CustomizeDetails::__anone31877490702()
```

Лямбда AST · строки 257–257

```
257 Захват лямбды — [this]
257 Вызывает OnImportHeightmapFilenameChanged()
```

<a id="sym-1050418"></a>

## FLandscapeEditorDetailCustomization_NewLandscape::CustomizeDetails::__anone31877490802

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_NewLandscape.cpp, строка 280 · function

```
FLandscapeEditorDetailCustomization_NewLandscape::CustomizeDetails::__anone31877490802()
```

Лямбда AST · строки 280–283

```
279 Захват лямбды — [this, PropertyHandle_HeightmapFilename]
281 Вызывает FLandscapeEditorDetailCustomization_ImportExport::FormatFilename(PropertyHandle_HeightmapFilename, /*bForExport = */false)
282 Вызывает OnImportHeightmapFilenameChanged()
```

<a id="sym-1050419"></a>

## FLandscapeEditorDetailCustomization_NewLandscape::CustomizeDetails::__anone31877490902

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_NewLandscape.cpp, строка 435 · function

```
FLandscapeEditorDetailCustomization_NewLandscape::CustomizeDetails::__anone31877490902(FVector::FReal NewValue)
```

Лямбда AST · строки 435–435

```
435 Захват лямбды — [=]
435 Вызывает PropertyHandle_Location_X->SetValue(NewValue, EPropertyValueSetFlags::InteractiveChange)
```

<a id="sym-1050420"></a>

## FLandscapeEditorDetailCustomization_NewLandscape::CustomizeDetails::__anone31877490a02

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_NewLandscape.cpp, строка 436 · function

```
FLandscapeEditorDetailCustomization_NewLandscape::CustomizeDetails::__anone31877490a02(FVector::FReal NewValue)
```

Лямбда AST · строки 436–436

```
436 Захват лямбды — [=]
436 Вызывает PropertyHandle_Location_Y->SetValue(NewValue, EPropertyValueSetFlags::InteractiveChange)
```

<a id="sym-1050421"></a>

## FLandscapeEditorDetailCustomization_NewLandscape::CustomizeDetails::__anone31877490b02

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_NewLandscape.cpp, строка 437 · function

```
FLandscapeEditorDetailCustomization_NewLandscape::CustomizeDetails::__anone31877490b02(FVector::FReal NewValue)
```

Лямбда AST · строки 437–437

```
437 Захват лямбды — [=]
437 Вызывает PropertyHandle_Location_Z->SetValue(NewValue, EPropertyValueSetFlags::InteractiveChange)
```

<a id="sym-1050422"></a>

## FLandscapeEditorDetailCustomization_NewLandscape::CustomizeDetails::__anone31877490c02

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_NewLandscape.cpp, строка 471 · function

```
FLandscapeEditorDetailCustomization_NewLandscape::CustomizeDetails::__anone31877490c02(FRotator::FReal NewValue)
```

Лямбда AST · строки 471–471

```
471 Захват лямбды — [=]
471 Вызывает PropertyHandle_Rotation_Yaw->SetValue(NewValue, EPropertyValueSetFlags::InteractiveChange)
```

<a id="sym-1050423"></a>

## FLandscapeEditorDetailCustomization_NewLandscape::CustomizeDetails::__anone31877490d02

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_NewLandscape.cpp, строка 507 · function

```
FLandscapeEditorDetailCustomization_NewLandscape::CustomizeDetails::__anone31877490d02(FVector::FReal NewValue)
```

Лямбда AST · строки 507–507

```
507 Захват лямбды — [=]
507 Вызывает PropertyHandle_Scale_X->SetValue(NewValue, EPropertyValueSetFlags::InteractiveChange)
```

<a id="sym-1050424"></a>

## FLandscapeEditorDetailCustomization_NewLandscape::CustomizeDetails::__anone31877490e02

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_NewLandscape.cpp, строка 508 · function

```
FLandscapeEditorDetailCustomization_NewLandscape::CustomizeDetails::__anone31877490e02(FVector::FReal NewValue)
```

Лямбда AST · строки 508–508

```
508 Захват лямбды — [=]
508 Вызывает PropertyHandle_Scale_Y->SetValue(NewValue, EPropertyValueSetFlags::InteractiveChange)
```

<a id="sym-1050425"></a>

## FLandscapeEditorDetailCustomization_NewLandscape::CustomizeDetails::__anone31877490f02

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_NewLandscape.cpp, строка 509 · function

```
FLandscapeEditorDetailCustomization_NewLandscape::CustomizeDetails::__anone31877490f02(FVector::FReal NewValue)
```

Лямбда AST · строки 509–509

```
509 Захват лямбды — [=]
509 Вызывает PropertyHandle_Scale_Z->SetValue(NewValue, EPropertyValueSetFlags::InteractiveChange)
```

<a id="sym-1050426"></a>

## FLandscapeEditorDetailCustomization_NewLandscape::CustomizeDetails::__anone31877491002

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_NewLandscape.cpp, строка 637 · function

```
FLandscapeEditorDetailCustomization_NewLandscape::CustomizeDetails::__anone31877491002(int32 NewValue)
```

Лямбда AST · строки 637–639

```
636 Захват лямбды — [this]
638 Вызывает OnChangeLandscapeResolutionX(NewValue, false)
```

<a id="sym-1050427"></a>

## FLandscapeEditorDetailCustomization_NewLandscape::CustomizeDetails::__anone31877491102

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_NewLandscape.cpp, строка 641 · function

```
FLandscapeEditorDetailCustomization_NewLandscape::CustomizeDetails::__anone31877491102(int32 NewValue, ETextCommit::Type)
```

Лямбда AST · строки 641–643

```
640 Захват лямбды — [this]
642 Вызывает OnChangeLandscapeResolutionX(NewValue, true)
```

<a id="sym-1050428"></a>

## FLandscapeEditorDetailCustomization_NewLandscape::CustomizeDetails::__anone31877491202

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_NewLandscape.cpp, строка 645 · function

```
FLandscapeEditorDetailCustomization_NewLandscape::CustomizeDetails::__anone31877491202()
```

Лямбда AST · строки 645–648

```
644 Захват лямбды — [this]
646 Записывает в bUsingSlider значение true
647 Вызывает GEditor->BeginTransaction(LOCTEXT("ChangeResolutionX_Transaction", "Change Landscape Resolution X"))
```

<a id="sym-1050429"></a>

## FLandscapeEditorDetailCustomization_NewLandscape::CustomizeDetails::__anone31877491302

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_NewLandscape.cpp, строка 650 · function

```
FLandscapeEditorDetailCustomization_NewLandscape::CustomizeDetails::__anone31877491302(double)
```

Лямбда AST · строки 650–653

```
649 Захват лямбды — [this]
651 Вызывает GEditor->EndTransaction()
652 Записывает в bUsingSlider значение false
```

<a id="sym-1050430"></a>

## FLandscapeEditorDetailCustomization_NewLandscape::CustomizeDetails::__anone31877491402

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_NewLandscape.cpp, строка 678 · function

```
FLandscapeEditorDetailCustomization_NewLandscape::CustomizeDetails::__anone31877491402(int32 NewValue)
```

Лямбда AST · строки 678–680

```
677 Захват лямбды — [this]
679 Вызывает OnChangeLandscapeResolutionY(NewValue, false)
```

<a id="sym-1050431"></a>

## FLandscapeEditorDetailCustomization_NewLandscape::CustomizeDetails::__anone31877491502

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_NewLandscape.cpp, строка 682 · function

```
FLandscapeEditorDetailCustomization_NewLandscape::CustomizeDetails::__anone31877491502(int32 NewValue, ETextCommit::Type)
```

Лямбда AST · строки 682–684

```
681 Захват лямбды — [this]
683 Вызывает OnChangeLandscapeResolutionY(NewValue, true)
```

<a id="sym-1050432"></a>

## FLandscapeEditorDetailCustomization_NewLandscape::CustomizeDetails::__anone31877491602

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_NewLandscape.cpp, строка 686 · function

```
FLandscapeEditorDetailCustomization_NewLandscape::CustomizeDetails::__anone31877491602()
```

Лямбда AST · строки 686–689

```
685 Захват лямбды — [this]
687 Записывает в bUsingSlider значение true
688 Вызывает GEditor->BeginTransaction(LOCTEXT("ChangeResolutionY_Transaction", "Change Landscape Resolution Y"))
```

<a id="sym-1050433"></a>

## FLandscapeEditorDetailCustomization_NewLandscape::CustomizeDetails::__anone31877491702

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_NewLandscape.cpp, строка 691 · function

```
FLandscapeEditorDetailCustomization_NewLandscape::CustomizeDetails::__anone31877491702(double)
```

Лямбда AST · строки 691–694

```
690 Захват лямбды — [this]
692 Вызывает GEditor->EndTransaction()
693 Записывает в bUsingSlider значение false
```

<a id="sym-1050434"></a>

## FLandscapeEditorDetailCustomization_NewLandscape::GetOverallResolutionTooltip

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_NewLandscape.cpp, строка 784 · function

```
END_SLATE_FUNCTION_BUILD_OPTIMIZATION FText FLandscapeEditorDetailCustomization_NewLandscape::GetOverallResolutionTooltip() const
```

AST · строки 784–789

```
786 Возвращает (GetEditorMode() && GetEditorMode()->NewLandscapePreviewMode == ENewLandscapePreviewMode::ImportLandscape) ? LOCTEXT("ImportLandscape_OverallResolution", "Overall final resolution of the imported landscape in vertices") : LOCTEXT("NewLandscape_OverallResolution", "Overall final resolution of the new landscape in vertices")
```

<a id="sym-1050435"></a>

## FLandscapeEditorDetailCustomization_NewLandscape::SetScale

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_NewLandscape.cpp, строка 791 · function

```
void FLandscapeEditorDetailCustomization_NewLandscape::SetScale(FVector::FReal NewValue,ETextCommit::Type,TSharedRef<IPropertyHandle> PropertyHandle)
```

AST · строки 791–824

```
793 Объявляет — FScopedTransaction Transaction(LOCTEXT("ChangeScale_Transaction", "Change Landscape Scale"));
794 Объявляет — FVector::FReal OldValue = 0;
795 Вызывает PropertyHandle->GetValue(OldValue)
797 Если (NewValue == 0)
799   Если (OldValue < 0)
801     Записывает в NewValue значение -1
803   Иначе
805     Записывает в NewValue значение 1
809 Если (PropertyHandle->SetValue(NewValue) == FPropertyAccess::Success)
812   Объявляет — FName PropertyName = PropertyHandle->GetProperty()->GetFName();
813   Если (PropertyName == "X")
815     Объявляет — TSharedRef<IPropertyHandle> PropertyHandle_Y = PropertyHandle->GetParentHandle()->GetChildHandle("Y").ToSharedRef();
816     Вызывает ensure(PropertyHandle_Y->SetValue(NewValue) == FPropertyAccess::Success)
818   Иначе
818     Если (PropertyName == "Y")
820       Объявляет — TSharedRef<IPropertyHandle> PropertyHandle_X = PropertyHandle->GetParentHandle()->GetChildHandle("X").ToSharedRef();
821       Вызывает ensure(PropertyHandle_X->SetValue(NewValue) == FPropertyAccess::Success)
```

<a id="sym-1050436"></a>

## FLandscapeEditorDetailCustomization_NewLandscape::GetSectionSizeMenu

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_NewLandscape.cpp, строка 826 · function

```
TSharedRef<SWidget> FLandscapeEditorDetailCustomization_NewLandscape::GetSectionSizeMenu(TSharedRef<IPropertyHandle> PropertyHandle)
```

AST · строки 826–837

```
828 Объявляет — FMenuBuilder MenuBuilder(true, nullptr);
830 Цикл — for (int32 i = 0; i < UE_ARRAY_COUNT(FLandscapeConfig::SubsectionSizeQuadsValues); i++)
832   Вызывает MenuBuilder.AddMenuEntry(FText::Format(LOCTEXT("NxNQuads", "{0}\u00D7{0} Quads"), FText::AsNumber(FLandscapeConfig::SubsectionSizeQuadsValues[i])), FText::GetEmpty(), FSlateIcon(), FExecuteAction::CreateStatic(&OnChangeSectionSize, PropertyHandle, FLandscapeConfig::SubsectionSizeQuadsValues[i]))
836 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-1050437"></a>

## FLandscapeEditorDetailCustomization_NewLandscape::OnChangeSectionSize

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_NewLandscape.cpp, строка 839 · function

```
void FLandscapeEditorDetailCustomization_NewLandscape::OnChangeSectionSize(TSharedRef<IPropertyHandle> PropertyHandle,int32 NewSize)
```

Передаёт управление PropertyHandle->SetValue с аргументами NewSize. Сам вызов записан как отдельная инструкция.

AST · строки 839–842

```
841 Вызывает PropertyHandle->SetValue(NewSize)
```

<a id="sym-1050438"></a>

## FLandscapeEditorDetailCustomization_NewLandscape::GetSectionSize

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_NewLandscape.cpp, строка 844 · function

```
FText FLandscapeEditorDetailCustomization_NewLandscape::GetSectionSize(TSharedRef<IPropertyHandle> PropertyHandle)
```

AST · строки 844–859

```
846 Объявляет — int32 QuadsPerSection = 0;
847 Объявляет — FPropertyAccess::Result Result = PropertyHandle->GetValue(QuadsPerSection);
848 Если (Result == FPropertyAccess::Fail)
850   Возвращает LOCTEXT("GetSectionSize", "Unknown Error")
853 Если (Result == FPropertyAccess::MultipleValues)
855   Возвращает NSLOCTEXT("PropertyEditor", "MultipleValues", "Multiple Values")
858 Возвращает FText::Format(LOCTEXT("NxNQuads", "{0}\u00D7{0} Quads"), FText::AsNumber(QuadsPerSection))
```

<a id="sym-1050439"></a>

## FLandscapeEditorDetailCustomization_NewLandscape::GetSectionsPerComponentMenu

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_NewLandscape.cpp, строка 861 · function

```
TSharedRef<SWidget> FLandscapeEditorDetailCustomization_NewLandscape::GetSectionsPerComponentMenu(TSharedRef<IPropertyHandle> PropertyHandle)
```

AST · строки 861–875

```
863 Объявляет — FMenuBuilder MenuBuilder(true, nullptr);
865 Цикл — for (int32 i = 0; i < UE_ARRAY_COUNT(FLandscapeConfig::NumSectionValues); i++)
867   Объявляет — FFormatNamedArguments Args;
868   Вызывает Args.Add(TEXT("Width"), FLandscapeConfig::NumSectionValues[i])
869   Вызывает Args.Add(TEXT("Height"), FLandscapeConfig::NumSectionValues[i])
870   Вызывает MenuBuilder.AddMenuEntry(FText::Format(FLandscapeConfig::NumSectionValues[i] == 1 ? LOCTEXT("1x1Section", "{Width}\u00D7{Height} Section") : LOCTEXT("NxNSections", "{Width}\u00D7{Height} Sections"), Args), FText::GetEmpty(), FSlateIcon(), FExecuteAction::CreateStatic(&OnChangeSectionsPerComponent, PropertyHandle, FLandscapeConfig::NumSectionValues[i]))
874 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-1050440"></a>

## FLandscapeEditorDetailCustomization_NewLandscape::OnChangeSectionsPerComponent

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_NewLandscape.cpp, строка 877 · function

```
void FLandscapeEditorDetailCustomization_NewLandscape::OnChangeSectionsPerComponent(TSharedRef<IPropertyHandle> PropertyHandle,int32 NewSize)
```

Передаёт управление PropertyHandle->SetValue с аргументами NewSize. Сам вызов записан как отдельная инструкция.

AST · строки 877–880

```
879 Вызывает PropertyHandle->SetValue(NewSize)
```

<a id="sym-1050441"></a>

## FLandscapeEditorDetailCustomization_NewLandscape::GetSectionsPerComponent

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_NewLandscape.cpp, строка 882 · function

```
FText FLandscapeEditorDetailCustomization_NewLandscape::GetSectionsPerComponent(TSharedRef<IPropertyHandle> PropertyHandle)
```

AST · строки 882–900

```
884 Объявляет — int32 SectionsPerComponent = 0;
885 Объявляет — FPropertyAccess::Result Result = PropertyHandle->GetValue(SectionsPerComponent);
886 Если (Result == FPropertyAccess::Fail)
888   Возвращает LOCTEXT("GetSectionsPerComponent", "Unknown Error")
891 Если (Result == FPropertyAccess::MultipleValues)
893   Возвращает NSLOCTEXT("PropertyEditor", "MultipleValues", "Multiple Values")
896 Объявляет — FFormatNamedArguments Args;
897 Вызывает Args.Add(TEXT("Width"), SectionsPerComponent)
898 Вызывает Args.Add(TEXT("Height"), SectionsPerComponent)
899 Возвращает FText::Format(SectionsPerComponent == 1 ? LOCTEXT("1x1Section", "{Width}\u00D7{Height} Section") : LOCTEXT("NxNSections", "{Width}\u00D7{Height} Sections"), Args)
```

<a id="sym-1050442"></a>

## FLandscapeEditorDetailCustomization_NewLandscape::GetLandscapeResolutionX

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_NewLandscape.cpp, строка 902 · function

```
TOptional<int32> FLandscapeEditorDetailCustomization_NewLandscape::GetLandscapeResolutionX() const
```

AST · строки 902–911

```
904 Объявляет — FEdModeLandscape* LandscapeEdMode = GetEditorMode();
905 Если (LandscapeEdMode != nullptr)
907   Возвращает LandscapeEdMode->GetNewLandscapeResolutionX()
910 Возвращает 0
```

<a id="sym-1050443"></a>

## FLandscapeEditorDetailCustomization_NewLandscape::OnChangeLandscapeResolutionX

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_NewLandscape.cpp, строка 913 · function

```
void FLandscapeEditorDetailCustomization_NewLandscape::OnChangeLandscapeResolutionX(int32 NewValue,bool bCommit)
```

AST · строки 913–929

```
915 Объявляет — FEdModeLandscape* LandscapeEdMode = GetEditorMode();
916 Если (LandscapeEdMode != nullptr)
918   Объявляет — int32 NewComponentCountX = LandscapeEdMode->UISettings->CalcComponentsCount(NewValue);
919   Если (NewComponentCountX == LandscapeEdMode->UISettings->NewLandscape_ComponentCount.X)
921     Завершает вызов без значения
924   Объявляет — FScopedTransaction Transaction(LOCTEXT("ChangeResolutionX_Transaction", "Change Landscape Resolution X"), !bUsingSlider && bCommit);
926   Вызывает LandscapeEdMode->UISettings->Modify()
927   Записывает в LandscapeEdMode->UISettings->NewLandscape_ComponentCount.X значение NewComponentCountX
```

<a id="sym-1050444"></a>

## FLandscapeEditorDetailCustomization_NewLandscape::GetLandscapeResolutionY

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_NewLandscape.cpp, строка 931 · function

```
TOptional<int32> FLandscapeEditorDetailCustomization_NewLandscape::GetLandscapeResolutionY() const
```

AST · строки 931–940

```
933 Объявляет — FEdModeLandscape* LandscapeEdMode = GetEditorMode();
934 Если (LandscapeEdMode != nullptr)
936   Возвращает LandscapeEdMode->GetNewLandscapeResolutionY()
939 Возвращает 0
```

<a id="sym-1050445"></a>

## FLandscapeEditorDetailCustomization_NewLandscape::OnChangeLandscapeResolutionY

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_NewLandscape.cpp, строка 942 · function

```
void FLandscapeEditorDetailCustomization_NewLandscape::OnChangeLandscapeResolutionY(int32 NewValue,bool bCommit)
```

AST · строки 942–958

```
944 Объявляет — FEdModeLandscape* LandscapeEdMode = GetEditorMode();
945 Если (LandscapeEdMode != nullptr)
947   Объявляет — int32 NewComponentCountY = LandscapeEdMode->UISettings->CalcComponentsCount(NewValue);
948   Если (NewComponentCountY == LandscapeEdMode->UISettings->NewLandscape_ComponentCount.Y)
950     Завершает вызов без значения
953   Объявляет — FScopedTransaction Transaction(LOCTEXT("ChangeResolutionY_Transaction", "Change Landscape Resolution Y"), !bUsingSlider && bCommit);
955   Вызывает LandscapeEdMode->UISettings->Modify()
956   Записывает в LandscapeEdMode->UISettings->NewLandscape_ComponentCount.Y значение NewComponentCountY
```

<a id="sym-1050446"></a>

## FLandscapeEditorDetailCustomization_NewLandscape::GetMinLandscapeResolution

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_NewLandscape.cpp, строка 960 · function

```
TOptional<int32> FLandscapeEditorDetailCustomization_NewLandscape::GetMinLandscapeResolution() const
```

AST · строки 960–970

```
962 Объявляет — FEdModeLandscape* LandscapeEdMode = GetEditorMode();
963 Если (LandscapeEdMode != nullptr)
966   Возвращает (LandscapeEdMode->UISettings->NewLandscape_SectionsPerComponent * LandscapeEdMode->UISettings->NewLandscape_QuadsPerSection + 1)
969 Возвращает 0
```

<a id="sym-1050447"></a>

## FLandscapeEditorDetailCustomization_NewLandscape::GetMaxLandscapeResolution

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_NewLandscape.cpp, строка 972 · function

```
TOptional<int32> FLandscapeEditorDetailCustomization_NewLandscape::GetMaxLandscapeResolution() const
```

AST · строки 972–984

```
974 Объявляет — FEdModeLandscape* LandscapeEdMode = GetEditorMode();
975 Если (LandscapeEdMode != nullptr)
978   Объявляет — const int32 QuadsPerComponent = (LandscapeEdMode->UISettings->NewLandscape_SectionsPerComponent * LandscapeEdMode->UISettings->NewLandscape_QuadsPerSection);
980   Возвращает (8191 / QuadsPerComponent) * QuadsPerComponent + 1
983 Возвращает 0
```

<a id="sym-1050448"></a>

## FLandscapeEditorDetailCustomization_NewLandscape::GetTotalComponentCount

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_NewLandscape.cpp, строка 986 · function

```
FText FLandscapeEditorDetailCustomization_NewLandscape::GetTotalComponentCount() const
```

AST · строки 986–995

```
988 Объявляет — FEdModeLandscape* LandscapeEdMode = GetEditorMode();
989 Если (LandscapeEdMode != nullptr)
991   Возвращает FText::AsNumber(LandscapeEdMode->UISettings->NewLandscape_ComponentCount.X * LandscapeEdMode->UISettings->NewLandscape_ComponentCount.Y)
994 Возвращает FText::FromString(TEXT("---"))
```

<a id="sym-1050449"></a>

## FLandscapeEditorDetailCustomization_NewLandscape::GetVisibilityOnlyInNewLandscapeMode

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_NewLandscape.cpp, строка 998 · function

```
EVisibility FLandscapeEditorDetailCustomization_NewLandscape::GetVisibilityOnlyInNewLandscapeMode(ENewLandscapePreviewMode value)
```

AST · строки 998–1009

```
1000 Объявляет — FEdModeLandscape* LandscapeEdMode = GetEditorMode();
1001 Если (LandscapeEdMode != nullptr)
1003   Если (LandscapeEdMode->NewLandscapePreviewMode == value)
1005     Возвращает EVisibility::Visible
1008 Возвращает EVisibility::Collapsed
```

<a id="sym-1050450"></a>

## FLandscapeEditorDetailCustomization_NewLandscape::GenerateLayersArrayElementWidget

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_NewLandscape.cpp, строка 1011 · function

```
void FLandscapeEditorDetailCustomization_NewLandscape::GenerateLayersArrayElementWidget(TSharedRef<IPropertyHandle> InPropertyHandle,int32 InArrayIndex,IDetailChildrenBuilder & InChildrenBuilder)
```

AST · строки 1011–1015

```
1013 Вызывает InChildrenBuilder.AddProperty(InPropertyHandle) .Visibility(TAttribute<EVisibility>::Create(TAttribute<EVisibility>::FGetter::CreateSP(this, &FLandscapeEditorDetailCustomization_NewLandscape::GetLayerVisibility, InPropertyHandle)))
```

<a id="sym-1050451"></a>

## FLandscapeEditorDetailCustomization_NewLandscape::GetLayerVisibility

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_NewLandscape.cpp, строка 1017 · function

```
EVisibility FLandscapeEditorDetailCustomization_NewLandscape::GetLayerVisibility(TSharedRef<IPropertyHandle> InPropertyHandle) const
```

AST · строки 1017–1034

```
1019 Объявляет — const FEdModeLandscape* EdMode = GetEditorMode();
1020 Объявляет — TArray<void*> RawData;
1021 Вызывает InPropertyHandle->AccessRawData(RawData)
1023 Если ((EdMode != nullptr) && !RawData.IsEmpty() && (RawData[0] != nullptr))
1025   Объявляет — FLandscapeImportLayer* ImportLayer = reinterpret_cast<FLandscapeImportLayer*>(RawData[0]);
1027   Если ((EdMode->NewLandscapePreviewMode != ENewLandscapePreviewMode::ImportLandscape) && (ImportLayer->LayerName == ALandscapeProxy::VisibilityLayer->GetLayerName()))
1029     Возвращает EVisibility::Hidden
1033 Возвращает EVisibility::Visible
```

<a id="sym-1050452"></a>

## FLandscapeEditorDetailCustomization_NewLandscape::IsCreateButtonEnabled

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_NewLandscape.cpp, строка 1036 · function

```
bool FLandscapeEditorDetailCustomization_NewLandscape::IsCreateButtonEnabled() const
```

AST · строки 1036–1046

```
1038 Объявляет — const FEdModeLandscape* EdMode = GetEditorMode();
1040 Если (EdMode != nullptr)
1042   Возвращает EdMode->IsLandscapeResolutionCompliant()
1045 Возвращает true
```

<a id="sym-1050453"></a>

## FLandscapeEditorDetailCustomization_NewLandscape::GetNewLandscapeErrorVisibility

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_NewLandscape.cpp, строка 1048 · function

```
EVisibility FLandscapeEditorDetailCustomization_NewLandscape::GetNewLandscapeErrorVisibility() const
```

AST · строки 1048–1051

```
1050 Возвращает IsCreateButtonEnabled() ? EVisibility::Hidden : EVisibility::Visible
```

<a id="sym-1050454"></a>

## FLandscapeEditorDetailCustomization_NewLandscape::GetNewLandscapeErrorText

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_NewLandscape.cpp, строка 1053 · function

```
FText FLandscapeEditorDetailCustomization_NewLandscape::GetNewLandscapeErrorText() const
```

AST · строки 1053–1063

```
1055 Объявляет — const FEdModeLandscape* EdMode = GetEditorMode();
1057 Если (EdMode != nullptr)
1059   Возвращает EdMode->GetLandscapeResolutionErrorText()
1062 Возвращает FText::GetEmpty()
```

<a id="sym-1050455"></a>

## FLandscapeEditorDetailCustomization_NewLandscape::AddComponents

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_NewLandscape.cpp, строка 1065 · function

```
void FLandscapeEditorDetailCustomization_NewLandscape::AddComponents(ULandscapeInfo * InLandscapeInfo,ULandscapeSubsystem * InLandscapeSubsystem,const TArray<FIntPoint> & InComponentCoordinates,TArray<ALandscapeProxy * > & OutCreatedStreamingProxies)
```

AST · строки 1065–1143

```
1067 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(AddComponents)
1068 Объявляет — TArray<ULandscapeComponent*> NewComponents;
1069 Вызывает InLandscapeInfo->Modify()
1070 Перебор — for (const FIntPoint& ComponentCoordinate : InComponentCoordinates)
1072   Объявляет — ULandscapeComponent* LandscapeComponent = InLandscapeInfo->XYtoComponentMap.FindRef(ComponentCoordinate);
1073   Если (LandscapeComponent)
1075     Переходит к следующей итерации — continue;
1079   Объявляет — FIntPoint ComponentBase = ComponentCoordinate * InLandscapeInfo->ComponentSizeQuads;
1081   Объявляет — ALandscapeProxy* LandscapeProxy = InLandscapeSubsystem->FindOrAddLandscapeProxy(InLandscapeInfo, ComponentBase);
1082   Если (!LandscapeProxy)
1084     Переходит к следующей итерации — continue;
1087   Вызывает OutCreatedStreamingProxies.Add(LandscapeProxy)
1089   Записывает в LandscapeComponent значение NewObject<ULandscapeComponent>(LandscapeProxy, NAME_None, RF_Transactional)
1090   Вызывает NewComponents.Add(LandscapeComponent)
1091   Вызывает LandscapeComponent->Init( ComponentBase.X, ComponentBase.Y, LandscapeProxy->ComponentSizeQuads, LandscapeProxy->NumSubsections, LandscapeProxy->SubsectionSizeQuads )
1098   Объявляет — TArray<FColor> HeightData;
1099   Объявляет — const int32 ComponentVerts = (LandscapeComponent->SubsectionSizeQuads + 1) * LandscapeComponent->NumSubsections;
1100   Объявляет — const FColor DefaultHeightColor = LandscapeDataAccess::GetDefaultPackedHeightColor();
1101   Вызывает HeightData.Init(DefaultHeightColor, FMath::Square(ComponentVerts))
1103   Вызывает LandscapeComponent->InitHeightmapData(HeightData, true)
1104   Вызывает LandscapeComponent->UpdateMaterialInstances()
1106   Вызывает InLandscapeInfo->XYtoComponentMap.Add(ComponentCoordinate, LandscapeComponent)
1107   Вызывает InLandscapeInfo->XYtoAddCollisionMap.Remove(ComponentCoordinate)
1111 Цикл — for (int32 Idx = 0; Idx < NewComponents.Num(); Idx++)
1113   Вызывает NewComponents[Idx]->RegisterComponent()
1116 Объявляет — ALandscape* Landscape = InLandscapeInfo->LandscapeActor.Get();
1118 Перебор — for (ULandscapeComponent* NewComponent : NewComponents)
1120   Если (Landscape)
1122     Объявляет — TArray<ULandscapeComponent*> ComponentsUsingHeightmap;
1123     Вызывает ComponentsUsingHeightmap.Add(NewComponent)
1125     Перебор — for (const ULandscapeEditLayerBase* EditLayer : Landscape->GetEditLayersConst())
1128       Объявляет — TMap<UTexture2D*, UTexture2D*> CreatedHeightmapTextures;
1129       Вызывает NewComponent->AddDefaultLayerData(EditLayer->GetGuid(), ComponentsUsingHeightmap, CreatedHeightmapTextures)
1134   Вызывает NewComponent->UpdateCachedBounds()
1135   Вызывает NewComponent->UpdateBounds()
1136   Вызывает NewComponent->MarkRenderStateDirty()
1139 Если (Landscape)
1141   Вызывает GEngine->BroadcastOnActorMoved(Landscape)
```

<a id="sym-1050456"></a>

## FLandscapeEditorDetailCustomization_NewLandscape::OnCreateButtonClicked

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_NewLandscape.cpp, строка 1145 · function

```
FReply FLandscapeEditorDetailCustomization_NewLandscape::OnCreateButtonClicked()
```

AST · строки 1145–1398

```
1147 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FLandscapeEditorDetailCustomization_NewLandscape::OnCreateButtonClicked)
1149 Объявляет — FEdModeLandscape* LandscapeEdMode = GetEditorMode();
1150 Если (!LandscapeEdMode)
1152   Возвращает FReply::Handled()
1155 Объявляет — const bool bIsNewLandscape = LandscapeEdMode->NewLandscapePreviewMode == ENewLandscapePreviewMode::NewLandscape;
1157 Объявляет — UWorld* World = LandscapeEdMode->GetWorld();
1159 Объявляет — const bool bCreateLandscape = LandscapeEdMode != nullptr && World != nullptr && World->GetCurrentLevel()->bIsVisible;
1163 Если (!bCreateLandscape)
1165   Возвращает FReply::Handled()
1168 Объявляет — const bool bIsTempPackage = FPackageName::IsTempPackage(World->GetPackage()->GetName());
1169 Объявляет — ULandscapeEditorObject* UISettings = LandscapeEdMode->UISettings;
1171 Объявляет — const bool bIsWorldPartition = World->GetSubsystem<ULandscapeSubsystem>()->IsGridBased();
1172 Объявляет — const bool bLandscapeLargerThanRegion = static_cast<int32>(UISettings->WorldPartitionRegionSize) < UISettings->NewLandscape_ComponentCount.X || static_cast<int32>(UISettings->WorldPartitionRegionSize) < UISettings->NewLandscape_ComponentCount.Y;
1173 Объявляет — const bool bNeedsLandscapeRegions = bIsWorldPartition && bLandscapeLargerThanRegion;
1176 Если (bIsTempPackage && bNeedsLandscapeRegions)
1178   Объявляет — FString NewMapPackageName;
1179   Если (!FEditorFileUtils::SaveCurrentLevel())
1181     Вызывает UE_LOGF(LogLandscapeTools, Error, "Unable to save current level")
1182     Возвращает FReply::Handled()
1186 Объявляет — const int32 QuadsPerSection = UISettings->NewLandscape_QuadsPerSection;
1188 Объявляет — const FIntPoint TotalLandscapeComponentSize { UISettings->NewLandscape_ComponentCount.X, UISettings->NewLandscape_ComponentCount.Y };
1190 Объявляет — const int32 ComponentCountX = bNeedsLandscapeRegions ? FMath::Min(static_cast<int32>(UISettings->WorldPartitionRegionSize), TotalLandscapeComponentSize.X) : TotalLandscapeComponentSize.X;
1191 Объявляет — const int32 ComponentCountY = bNeedsLandscapeRegions ? FMath::Min(static_cast<int32>(UISettings->WorldPartitionRegionSize), TotalLandscapeComponentSize.Y) : TotalLandscapeComponentSize.Y;
1192 Объявляет — const int32 QuadsPerComponent = UISettings->NewLandscape_SectionsPerComponent * QuadsPerSection;
1193 Объявляет — const int32 SizeX = ComponentCountX * QuadsPerComponent + 1;
1194 Объявляет — const int32 SizeY = ComponentCountY * QuadsPerComponent + 1;
1196 Объявляет — TArray<FLandscapeImportLayerInfo> MaterialImportLayers;
1197 Объявляет — ELandscapeImportResult LayerImportResult = bIsNewLandscape ? UISettings->CreateNewLayersInfo(MaterialImportLayers) : UISettings->CreateImportLayersInfo(MaterialImportLayers);
1199 Если (LayerImportResult == ELandscapeImportResult::Error)
1201   Вызывает UE_LOGF(LogLandscapeTools, Error, "Unable to import weight maps")
1202   Возвращает FReply::Handled()
1205 Объявляет — TMap<FGuid, TArray<uint16>> HeightDataPerLayers;
1206 Объявляет — TMap<FGuid, TArray<FLandscapeImportLayerInfo>> MaterialLayerDataPerLayers;
1208 Объявляет — TArray<uint16> OutHeightData;
1210 Если (!(bIsNewLandscape || bNeedsLandscapeRegions))
1212   Вызывает UISettings->ExpandImportData(OutHeightData, MaterialImportLayers)
1215 Вызывает HeightDataPerLayers.Add(FGuid(), OutHeightData)
1217 Вызывает MaterialLayerDataPerLayers.Add(FGuid(), MoveTemp(MaterialImportLayers))
1219 Объявляет — TUniquePtr<FScopedTransaction> Transaction;
1221 Если (!bNeedsLandscapeRegions)
1223   Записывает в Transaction значение MakeUnique<FScopedTransaction>(bIsNewLandscape ? LOCTEXT("Undo_CreateLandscape", "Creating New Landscape") : LOCTEXT("Undo_CreateAndImportLandscape", "Creating and Importing New Landscape"))
1226 Объявляет — const FVector Offset = FTransform(UISettings->NewLandscape_Rotation, FVector::ZeroVector, UISettings->NewLandscape_Scale).TransformVector(FVector(-UISettings->NewLandscape_ComponentCount.X * QuadsPerComponent / 2.0, -UISettings->NewLandscape_ComponentCount.Y * QuadsPerComponent / 2.0, 0.0));
1228 Объявляет — ALandscape* Landscape = LandscapeEdMode->GetWorld()->SpawnActor<ALandscape>(UISettings->NewLandscape_Location + Offset, UISettings->NewLandscape_Rotation);
1229 Записывает в Landscape->LandscapeMaterial значение UISettings->NewLandscape_Material.Get()
1230 Вызывает Landscape->SetActorRelativeScale3D(UISettings->NewLandscape_Scale)
1237 Записывает в Landscape->StaticLightingLOD значение FMath::DivideAndRoundUp(FMath::CeilLogTwo((SizeX * SizeY) / (2048 * 2048) + 1), (uint32)2)
1239 Объявляет — FString ReimportHeightmapFilePath;
1240 Если (LandscapeEdMode->NewLandscapePreviewMode == ENewLandscapePreviewMode::ImportLandscape)
1242   Записывает в ReimportHeightmapFilePath значение UISettings->ImportLandscape_HeightmapFilename
1245 Вызывает Landscape->Import(FGuid::NewGuid(), 0, 0, SizeX - 1, SizeY - 1, UISettings->NewLandscape_SectionsPerComponent, QuadsPerSection, HeightDataPerLayers, *ReimportHeightmapFilePath, MaterialLayerDataPerLayers, UISettings->ImportLandscape_AlphamapType, TArrayView<const FLandscapeLayer>())
1247 Объявляет — ULandscapeInfo* LandscapeInfo = Landscape->GetLandscapeInfo();
1248 Вызывает check(LandscapeInfo)
1250 Вызывает FActorLabelUtilities::SetActorLabelUnique(Landscape, ALandscape::StaticClass()->GetName())
1252 Вызывает LandscapeInfo->UpdateLayerInfoMap(Landscape)
1255 Объявляет — const TArray<FLandscapeImportLayer>& ImportLandscapeLayersList = UISettings->NewLandscape_Layers;
1256 Цикл — for (int32 i = 0; i < ImportLandscapeLayersList.Num(); i++)
1258   Объявляет — ULandscapeLayerInfoObject* LayerInfo = ImportLandscapeLayersList[i].LayerInfo;
1259   Объявляет — FName LayerName = ImportLandscapeLayersList[i].LayerName;
1261   Если (LayerInfo != nullptr)
1263     Если (LandscapeEdMode->NewLandscapePreviewMode == ENewLandscapePreviewMode::ImportLandscape)
1265       Вызывает Landscape->AddTargetLayer(LayerInfo->GetLayerName(), FLandscapeTargetLayerSettings(LayerInfo, ImportLandscapeLayersList[i].SourceFilePath))
1267     Иначе
1269       Вызывает Landscape->AddTargetLayer(LayerInfo->GetLayerName(), FLandscapeTargetLayerSettings(LayerInfo))
1272     Объявляет — int32 LayerInfoIndex = LandscapeInfo->GetLayerInfoIndex(ImportLandscapeLayersList[i].LayerName);
1273     Если (ensure(LayerInfoIndex != INDEX_NONE))
1275       Объявляет — FLandscapeInfoLayerSettings& LayerSettings = LandscapeInfo->Layers[LayerInfoIndex];
1276       Записывает в LayerSettings.LayerInfoObj значение LayerInfo
1279   Иначе
1282     Вызывает Landscape->AddTargetLayer(LayerName, FLandscapeTargetLayerSettings())
1286 Вызывает LandscapeEdMode->UpdateLandscapeList()
1287 Вызывает LandscapeEdMode->SetLandscapeInfo(LandscapeInfo)
1288 Записывает в LandscapeEdMode->CurrentToolTarget.TargetType значение ELandscapeToolTargetType::Heightmap
1289 Вызывает LandscapeEdMode->SetCurrentTargetLayer(NAME_None, nullptr)
1290 Вызывает LandscapeEdMode->SetCurrentTool("Select")
1291 Вызывает LandscapeEdMode->SetCurrentTool("Sculpt")
1293 Вызывает World->GetSubsystem<ULandscapeSubsystem>()->ChangeGridSize(LandscapeInfo, UISettings->WorldPartitionGridSize)
1295 Объявляет — ULandscapeSubsystem* LandscapeSubsystem = World->GetSubsystem<ULandscapeSubsystem>();
1296 Объявляет — ALandscapeProxy* LandscapeProxy = LandscapeEdMode->CurrentToolTarget.LandscapeInfo->GetLandscapeProxy();
1298 Если (bNeedsLandscapeRegions)
1300   Объявляет — ULevel* Level = LandscapeProxy->GetLevel();
1301   Объявляет — UPackage* LevelPackage = Level->GetPackage();
1303   Объявляет — TArray<FIntPoint> NewComponents;
1304   Вызывает NewComponents.Empty(TotalLandscapeComponentSize.X * TotalLandscapeComponentSize.Y)
1305   Цикл — for (int32 Y = 0; Y < TotalLandscapeComponentSize.Y; Y++)
1307     Цикл — for (int32 X = 0; X < TotalLandscapeComponentSize.X; X++)
1309       Вызывает NewComponents.Add(FIntPoint(X, Y))
1313   Объявляет — int32 NumRegions = FMath::DivideAndRoundUp(TotalLandscapeComponentSize.X, static_cast<int32>(UISettings->WorldPartitionRegionSize)) * FMath::DivideAndRoundUp(TotalLandscapeComponentSize.Y, static_cast<int32>(UISettings->WorldPartitionRegionSize));
1316   Объявляет — FScopedSlowTask Progress(static_cast<float>(NumRegions), LOCTEXT("CreateLandscapeRegions", "Creating Landscape Editor Regions..."));
1317   Вызывает Progress.MakeDialog()
1319   Объявляет — TArray<ALocationVolume*> RegionVolumes;
1320   Объявляет — FBox LandscapeBounds;
1321   Объявляет — auto AddComponentsToRegion = [&Progress, NumRegions, bIsNewLandscape, LandscapeEdMode, World, LandscapeProxy, &UISettings, QuadsPerSection, LandscapeInfo, LandscapeSubsystem, &RegionVolumes, &LandscapeBounds,&MaterialLayerDataPerLayers](const FIntPoint& RegionCoordinate, const TArray<FIntPoint>& NewComponents) { TRACE_CPUPROFILER_EVENT_SCOPE(AddComponentsToRegion); // Create a LocationVolume around the region int32 RegionSizeXTexels = QuadsPerSection * UISettings->WorldPartitionRegionSize * UISettings->NewLandscape_SectionsPerComponent; int32 RegionSizeYTexels = QuadsPerSection * UISettings->WorldPartitionRegionSize * UISettings->NewLandscape_SectionsPerComponent; double RegionSizeX = RegionSizeXTexels * LandscapeProxy->GetActorScale3D().X; double RegionSizeY = RegionSizeYTexels * LandscapeProxy->GetActorScale3D().Y; ALocationVolume* RegionVolume = LandscapeRegionUtils::CreateLandscapeRegionVolume(World, LandscapeProxy, RegionCoordinate, RegionSizeX); if (RegionVolume) { RegionVolumes.Add(RegionVolume); } TArray<ALandscapeProxy*> CreatedStreamingProxies; AddComponents(LandscapeInfo, LandscapeSubsystem, NewComponents, CreatedStreamingProxies); FIntRect ImportRegion (RegionSizeXTexels * RegionCoordinate.X, RegionSizeYTexels* RegionCoordinate.Y, RegionSizeXTexels * (RegionCoordinate.X +1) + 1 , RegionSizeYTexels * (RegionCoordinate.Y +1) +1 ); FIntPoint ImportOffset(0, 0); if (!bIsNewLandscape && !UISettings->ImportLandscape_HeightmapFilename.IsEmpty()) { LandscapeEdMode->ImportHeightData(LandscapeInfo, LandscapeEdMode->GetCurrentLayerGuid(), UISettings->ImportLandscape_HeightmapFilename, ImportRegion, ELandscapeImportTransformType::Subregion, ImportOffset, ELandscapeLayerPaintingRestriction::None, LandscapeEdMode->UISettings->bFlipYAxis); TArray<FLandscapeImportLayerInfo>& Weights = *MaterialLayerDataPerLayers.Find(FGuid()); for (const TPair<FGuid, TArray<FLandscapeImportLayerInfo>>& Layer : MaterialLayerDataPerLayers) { for (const FLandscapeImportLayerInfo& WeightMap : Layer.Value) { LandscapeEdMode->ImportWeightData(LandscapeInfo, LandscapeEdMode->GetCurrentLayerGuid(), WeightMap.LayerInfo, WeightMap.SourceFilePath, ImportRegion, ELandscapeImportTransformType::Subregion, ImportOffset, ELandscapeLayerPaintingRestriction::None, LandscapeEdMode->UISettings->bFlipYAxis); } } } // ensures all the final height textures have been updated. LandscapeInfo->ForceLayersFullUpdate(); LandscapeEditorUtils::SaveLandscapeProxies(World, MakeArrayView(CreatedStreamingProxies)); LandscapeBounds += LandscapeInfo->GetCompleteBounds(); Progress.EnterProgressFrame(1.0f , FText::Format(LOCTEXT("LandscapeCreateRegion", "Creating Landscape Editor Regions ({0}, {1})"), RegionCoordinate.X, RegionCoordinate.Y)); return true; };
1367   Вызывает LandscapeEditorUtils::SaveObjects(TArrayView<ALandscape*>(TArray<ALandscape*> { LandscapeInfo->LandscapeActor.Get() }))
1369   Вызывает LandscapeRegionUtils::ForEachComponentByRegion(UISettings->WorldPartitionRegionSize, NewComponents, AddComponentsToRegion)
1373   Перебор — for (ALocationVolume* RegionVolume : RegionVolumes)
1375     Объявляет — const FVector Scale = RegionVolume->GetActorScale();
1376     Объявляет — const FVector NewScale{ Scale.X, Scale.Y, 1000000.0f};
1377     Вызывает RegionVolume->SetActorScale3D(NewScale)
1380   Вызывает LandscapeEditorUtils::SaveObjects(MakeArrayView(RegionVolumes))
1382   Объявляет — TArray<ALandscapeProxy*> AllProxies;
1385   Вызывает LandscapeInfo->ForEachLandscapeProxy([&AllProxies](ALandscapeProxy* Proxy) { if (Proxy->IsA<ALandscapeStreamingProxy>()) { AllProxies.Add(Proxy); } return true; })
1394   Вызывает LandscapeEditorUtils::SaveLandscapeProxies(World, MakeArrayView(AllProxies))
1397 Возвращает FReply::Handled()
```

<a id="sym-1050457"></a>

## FLandscapeEditorDetailCustomization_NewLandscape::OnCreateButtonClicked::__anone31877491802

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_NewLandscape.cpp, строка 1322 · function

```
FLandscapeEditorDetailCustomization_NewLandscape::OnCreateButtonClicked::__anone31877491802(const FIntPoint& RegionCoordinate, const TArray<FIntPoint>& NewComponents)
```

Лямбда AST · строки 1322–1365

```
1321 Захват лямбды — [&Progress, NumRegions, bIsNewLandscape, LandscapeEdMode, World, LandscapeProxy, &UISettings, QuadsPerSection, LandscapeInfo, LandscapeSubsystem, &RegionVolumes, &LandscapeBounds,&MaterialLayerDataPerLayers]
1323 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(AddComponentsToRegion)
1326 Объявляет — int32 RegionSizeXTexels = QuadsPerSection * UISettings->WorldPartitionRegionSize * UISettings->NewLandscape_SectionsPerComponent;
1327 Объявляет — int32 RegionSizeYTexels = QuadsPerSection * UISettings->WorldPartitionRegionSize * UISettings->NewLandscape_SectionsPerComponent;
1329 Объявляет — double RegionSizeX = RegionSizeXTexels * LandscapeProxy->GetActorScale3D().X;
1330 Объявляет — double RegionSizeY = RegionSizeYTexels * LandscapeProxy->GetActorScale3D().Y;
1331 Объявляет — ALocationVolume* RegionVolume = LandscapeRegionUtils::CreateLandscapeRegionVolume(World, LandscapeProxy, RegionCoordinate, RegionSizeX);
1332 Если (RegionVolume)
1334   Вызывает RegionVolumes.Add(RegionVolume)
1337 Объявляет — TArray<ALandscapeProxy*> CreatedStreamingProxies;
1338 Вызывает AddComponents(LandscapeInfo, LandscapeSubsystem, NewComponents, CreatedStreamingProxies)
1340 Объявляет — FIntRect ImportRegion (RegionSizeXTexels * RegionCoordinate.X, RegionSizeYTexels* RegionCoordinate.Y, RegionSizeXTexels * (RegionCoordinate.X +1) + 1 , RegionSizeYTexels * (RegionCoordinate.Y +1) +1 );
1341 Объявляет — FIntPoint ImportOffset(0, 0);
1343 Если (!bIsNewLandscape && !UISettings->ImportLandscape_HeightmapFilename.IsEmpty())
1345   Вызывает LandscapeEdMode->ImportHeightData(LandscapeInfo, LandscapeEdMode->GetCurrentLayerGuid(), UISettings->ImportLandscape_HeightmapFilename, ImportRegion, ELandscapeImportTransformType::Subregion, ImportOffset, ELandscapeLayerPaintingRestriction::None, LandscapeEdMode->UISettings->bFlipYAxis)
1347   Объявляет — TArray<FLandscapeImportLayerInfo>& Weights = *MaterialLayerDataPerLayers.Find(FGuid());
1349   Перебор — for (const TPair<FGuid, TArray<FLandscapeImportLayerInfo>>& Layer : MaterialLayerDataPerLayers)
1351     Перебор — for (const FLandscapeImportLayerInfo& WeightMap : Layer.Value)
1353       Вызывает LandscapeEdMode->ImportWeightData(LandscapeInfo, LandscapeEdMode->GetCurrentLayerGuid(), WeightMap.LayerInfo, WeightMap.SourceFilePath, ImportRegion, ELandscapeImportTransformType::Subregion, ImportOffset, ELandscapeLayerPaintingRestriction::None, LandscapeEdMode->UISettings->bFlipYAxis)
1359 Вызывает LandscapeInfo->ForceLayersFullUpdate()
1360 Вызывает LandscapeEditorUtils::SaveLandscapeProxies(World, MakeArrayView(CreatedStreamingProxies))
1361 Обновляет LandscapeBounds операцией += с LandscapeInfo->GetCompleteBounds()
1363 Вызывает Progress.EnterProgressFrame(1.0f , FText::Format(LOCTEXT("LandscapeCreateRegion", "Creating Landscape Editor Regions ({0}, {1})"), RegionCoordinate.X, RegionCoordinate.Y))
1364 Возвращает true
```

<a id="sym-1050458"></a>

## FLandscapeEditorDetailCustomization_NewLandscape::OnCreateButtonClicked::__anone31877491902

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_NewLandscape.cpp, строка 1385 · function

```
FLandscapeEditorDetailCustomization_NewLandscape::OnCreateButtonClicked::__anone31877491902(ALandscapeProxy* Proxy)
```

Лямбда AST · строки 1385–1392

```
1385 Захват лямбды — [&AllProxies]
1386 Если (Proxy->IsA<ALandscapeStreamingProxy>())
1388   Вызывает AllProxies.Add(Proxy)
1391 Возвращает true
```

<a id="sym-1050459"></a>

## FLandscapeEditorDetailCustomization_NewLandscape::OnFillWorldButtonClicked

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_NewLandscape.cpp, строка 1400 · function

```
FReply FLandscapeEditorDetailCustomization_NewLandscape::OnFillWorldButtonClicked()
```

AST · строки 1400–1433

```
1402 Объявляет — FEdModeLandscape* LandscapeEdMode = GetEditorMode();
1403 Если (LandscapeEdMode != nullptr)
1405   Объявляет — FScopedTransaction Transaction(LOCTEXT("FillWorld_Transaction", "Landscape Fill World"));
1407   Вызывает LandscapeEdMode->UISettings->Modify()
1409   Записывает в LandscapeEdMode->UISettings->NewLandscape_Location значение FVector::ZeroVector
1410   Объявляет — const int32 QuadsPerComponent = LandscapeEdMode->UISettings->NewLandscape_SectionsPerComponent * LandscapeEdMode->UISettings->NewLandscape_QuadsPerSection;
1411   Записывает в LandscapeEdMode->UISettings->NewLandscape_ComponentCount.X значение FMath::CeilToInt32(WORLD_MAX / QuadsPerComponent / LandscapeEdMode->UISettings->NewLandscape_Scale.X)
1412   Записывает в LandscapeEdMode->UISettings->NewLandscape_ComponentCount.Y значение FMath::CeilToInt32(WORLD_MAX / QuadsPerComponent / LandscapeEdMode->UISettings->NewLandscape_Scale.Y)
1414   Объявляет — const ULandscapeSettings* Settings = GetDefault<ULandscapeSettings>();
1415   Если (Settings->IsLandscapeResolutionRestricted())
1417     Объявляет — auto ClampComponentCount = [Settings, &QuadsPerComponent](int32& ComponentCount) { const float MaxResolution = static_cast<float>(Settings->GetSideResolutionLimit()); ComponentCount = FMath::Clamp(ComponentCount, 1, FMath::Min(32, FMath::FloorToInt((MaxResolution - 1) / QuadsPerComponent))); };
1423     Вызывает ClampComponentCount(LandscapeEdMode->UISettings->NewLandscape_ComponentCount.X)
1424     Вызывает ClampComponentCount(LandscapeEdMode->UISettings->NewLandscape_ComponentCount.Y)
1426   Иначе
1428     Вызывает LandscapeEdMode->UISettings->NewLandscape_ClampSize()
1432 Возвращает FReply::Handled()
```

<a id="sym-1050460"></a>

## FLandscapeEditorDetailCustomization_NewLandscape::OnFillWorldButtonClicked::__anone31877491a02

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_NewLandscape.cpp, строка 1418 · function

```
FLandscapeEditorDetailCustomization_NewLandscape::OnFillWorldButtonClicked::__anone31877491a02(int32& ComponentCount)
```

Лямбда AST · строки 1418–1421

```
1417 Захват лямбды — [Settings, &QuadsPerComponent]
1419 Объявляет — const float MaxResolution = static_cast<float>(Settings->GetSideResolutionLimit());
1420 Записывает в ComponentCount значение FMath::Clamp(ComponentCount, 1, FMath::Min(32, FMath::FloorToInt((MaxResolution - 1) / QuadsPerComponent)))
```

<a id="sym-1050461"></a>

## FLandscapeEditorDetailCustomization_NewLandscape::OnFitImportDataButtonClicked

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_NewLandscape.cpp, строка 1435 · function

```
FReply FLandscapeEditorDetailCustomization_NewLandscape::OnFitImportDataButtonClicked()
```

AST · строки 1435–1444

```
1437 Объявляет — FEdModeLandscape* LandscapeEdMode = GetEditorMode();
1438 Если (LandscapeEdMode != nullptr)
1440   Вызывает LandscapeEdMode->UISettings->ChooseBestComponentSizeForImport()
1443 Возвращает FReply::Handled()
```

<a id="sym-1050462"></a>

## FLandscapeEditorDetailCustomization_NewLandscape::GetImportButtonIsEnabled

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_NewLandscape.cpp, строка 1446 · function

```
bool FLandscapeEditorDetailCustomization_NewLandscape::GetImportButtonIsEnabled() const
```

AST · строки 1446–1469

```
1448 Объявляет — FEdModeLandscape* LandscapeEdMode = GetEditorMode();
1449 Если (LandscapeEdMode != nullptr)
1451   Если (LandscapeEdMode->UISettings->ImportLandscape_HeightmapImportResult == ELandscapeImportResult::Error || LandscapeEdMode->UISettings->ImportLandscape_HeightmapFilename.IsEmpty())
1454     Возвращает false
1457   Цикл — for (int32 i = 0; i < LandscapeEdMode->UISettings->NewLandscape_Layers.Num(); ++i)
1459     Если (LandscapeEdMode->UISettings->NewLandscape_Layers[i].ImportResult == ELandscapeImportResult::Error)
1461       Возвращает false
1465   Возвращает IsCreateButtonEnabled()
1468 Возвращает false
```

<a id="sym-1050463"></a>

## FLandscapeEditorDetailCustomization_NewLandscape::GetHeightmapErrorVisibility

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_NewLandscape.cpp, строка 1471 · function

```
EVisibility FLandscapeEditorDetailCustomization_NewLandscape::GetHeightmapErrorVisibility(TSharedRef<IPropertyHandle> PropertyHandle_HeightmapImportResult)
```

AST · строки 1471–1492

```
1473 Объявляет — ELandscapeImportResult HeightmapImportResult;
1474 Объявляет — FPropertyAccess::Result Result = PropertyHandle_HeightmapImportResult->GetValue((uint8&)HeightmapImportResult);
1476 Если (Result == FPropertyAccess::Fail)
1478   Возвращает EVisibility::Collapsed
1481 Если (Result == FPropertyAccess::MultipleValues)
1483   Возвращает EVisibility::Visible
1486 Если (HeightmapImportResult != ELandscapeImportResult::Success)
1488   Возвращает EVisibility::Visible
1491 Возвращает EVisibility::Collapsed
```

<a id="sym-1050464"></a>

## FLandscapeEditorDetailCustomization_NewLandscape::GetHeightmapErrorColor

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_NewLandscape.cpp, строка 1494 · function

```
FSlateColor FLandscapeEditorDetailCustomization_NewLandscape::GetHeightmapErrorColor(TSharedRef<IPropertyHandle> PropertyHandle_HeightmapImportResult)
```

AST · строки 1494–1517

```
1496 Объявляет — ELandscapeImportResult HeightmapImportResult;
1497 Объявляет — FPropertyAccess::Result Result = PropertyHandle_HeightmapImportResult->GetValue((uint8&)HeightmapImportResult);
1499 Если (Result == FPropertyAccess::Fail || Result == FPropertyAccess::MultipleValues)
1502   Возвращает FCoreStyle::Get().GetColor("ErrorReporting.BackgroundColor")
1505 Выбор ветви — switch (HeightmapImportResult)
1507   Ветка ELandscapeImportResult::Success
1508     Возвращает FCoreStyle::Get().GetColor("InfoReporting.BackgroundColor")
1509   Ветка ELandscapeImportResult::Warning
1510     Возвращает FCoreStyle::Get().GetColor("ErrorReporting.WarningBackgroundColor")
1511   Ветка ELandscapeImportResult::Error
1512     Возвращает FCoreStyle::Get().GetColor("ErrorReporting.BackgroundColor")
1513   Ветка default
1514     Вызывает check(0)
1515     Возвращает FSlateColor()
```

<a id="sym-1050465"></a>

## FLandscapeEditorDetailCustomization_NewLandscape::SetImportHeightmapFilenameString

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_NewLandscape.cpp, строка 1519 · function

```
void FLandscapeEditorDetailCustomization_NewLandscape::SetImportHeightmapFilenameString(const FText & NewValue,ETextCommit::Type CommitInfo,TSharedRef<IPropertyHandle> PropertyHandle_HeightmapFilename)
```

AST · строки 1519–1523

```
1521 Объявляет — FString HeightmapFilename = NewValue.ToString();
1522 Вызывает PropertyHandle_HeightmapFilename->SetValue(HeightmapFilename)
```

<a id="sym-1050466"></a>

## FLandscapeEditorDetailCustomization_NewLandscape::OnImportHeightmapFilenameChanged

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_NewLandscape.cpp, строка 1525 · function

```
void FLandscapeEditorDetailCustomization_NewLandscape::OnImportHeightmapFilenameChanged()
```

AST · строки 1525–1532

```
1527 Объявляет — FEdModeLandscape* LandscapeEdMode = GetEditorMode();
1528 Если (LandscapeEdMode != nullptr)
1530   Вызывает LandscapeEdMode->UISettings->OnImportHeightmapFilenameChanged()
```

<a id="sym-1050467"></a>

## FLandscapeEditorDetailCustomization_NewLandscape::OnImportHeightmapFilenameButtonClicked

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_NewLandscape.cpp, строка 1534 · function

```
FReply FLandscapeEditorDetailCustomization_NewLandscape::OnImportHeightmapFilenameButtonClicked(TSharedRef<IPropertyHandle> PropertyHandle_HeightmapFilename)
```

AST · строки 1534–1553

```
1536 Объявляет — FEdModeLandscape* LandscapeEdMode = GetEditorMode();
1537 Вызывает check(LandscapeEdMode != nullptr)
1539 Объявляет — ILandscapeEditorModule& LandscapeEditorModule = FModuleManager::GetModuleChecked<ILandscapeEditorModule>("LandscapeEditor");
1540 Объявляет — const FString FileTypes = LandscapeEditorModule.GetHeightmapImportDialogTypeString();
1542 Объявляет — TOptional<FString> OptionalFilename = LandscapeEditorUtils::GetImportExportFilename(NSLOCTEXT("UnrealEd", "Import", "Import").ToString(), LandscapeEdMode->UISettings->LastImportPath, FileTypes, /* bInImporting = */ true);
1543 Если (OptionalFilename.IsSet())
1545   Объявляет — const FString& Filename = OptionalFilename.GetValue();
1546   Если (PropertyHandle_HeightmapFilename->SetValue(Filename) == FPropertyAccess::Success)
1548     Записывает в LandscapeEdMode->UISettings->LastImportPath значение FPaths::GetPath(Filename)
1552 Возвращает FReply::Handled()
```

<a id="sym-1050468"></a>

## FLandscapeEditorDetailCustomization_NewLandscape::GetImportLandscapeResolutionMenu

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_NewLandscape.cpp, строка 1555 · function

```
TSharedRef<SWidget> FLandscapeEditorDetailCustomization_NewLandscape::GetImportLandscapeResolutionMenu()
```

AST · строки 1555–1572

```
1557 Объявляет — FMenuBuilder MenuBuilder(true, nullptr);
1559 Объявляет — FEdModeLandscape* LandscapeEdMode = GetEditorMode();
1560 Если (LandscapeEdMode != nullptr)
1562   Цикл — for (int32 i = 0; i < LandscapeEdMode->UISettings->HeightmapImportDescriptor.ImportResolutions.Num(); i++)
1564     Объявляет — FFormatNamedArguments Args;
1565     Вызывает Args.Add(TEXT("Width"), LandscapeEdMode->UISettings->HeightmapImportDescriptor.ImportResolutions[i].Width)
1566     Вызывает Args.Add(TEXT("Height"), LandscapeEdMode->UISettings->HeightmapImportDescriptor.ImportResolutions[i].Height)
1567     Вызывает MenuBuilder.AddMenuEntry(FText::Format(LOCTEXT("ImportResolution_Format", "{Width}\u00D7{Height}"), Args), FText(), FSlateIcon(), FExecuteAction::CreateSP(this, &FLandscapeEditorDetailCustomization_NewLandscape::OnChangeImportLandscapeResolution, i))
1571 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-1050469"></a>

## FLandscapeEditorDetailCustomization_NewLandscape::OnChangeImportLandscapeResolution

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_NewLandscape.cpp, строка 1574 · function

```
void FLandscapeEditorDetailCustomization_NewLandscape::OnChangeImportLandscapeResolution(int32 Index)
```

AST · строки 1574–1581

```
1576 Объявляет — FEdModeLandscape* LandscapeEdMode = GetEditorMode();
1577 Если (LandscapeEdMode != nullptr)
1579   Вызывает LandscapeEdMode->UISettings->OnChangeImportLandscapeResolution(Index)
```

<a id="sym-1050470"></a>

## FLandscapeEditorDetailCustomization_NewLandscape::GetImportLandscapeResolution

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_NewLandscape.cpp, строка 1583 · function

```
FText FLandscapeEditorDetailCustomization_NewLandscape::GetImportLandscapeResolution() const
```

AST · строки 1583–1604

```
1585 Объявляет — FEdModeLandscape* LandscapeEdMode = GetEditorMode();
1586 Если (LandscapeEdMode != nullptr)
1588   Объявляет — const int32 Width = LandscapeEdMode->UISettings->ImportLandscape_Width;
1589   Объявляет — const int32 Height = LandscapeEdMode->UISettings->ImportLandscape_Height;
1590   Если (Width != 0 && Height != 0)
1592     Объявляет — FFormatNamedArguments Args;
1593     Вызывает Args.Add(TEXT("Width"), Width)
1594     Вызывает Args.Add(TEXT("Height"), Height)
1595     Возвращает FText::Format(LOCTEXT("ImportResolution_Format", "{Width}\u00D7{Height}"), Args)
1597   Иначе
1599     Возвращает LOCTEXT("ImportResolution_Invalid", "(invalid)")
1603 Возвращает FText::GetEmpty()
```

<a id="sym-1050471"></a>

## FLandscapeEditorDetailCustomization_NewLandscape::GetMaterialTipVisibility

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_NewLandscape.cpp, строка 1606 · function

```
EVisibility FLandscapeEditorDetailCustomization_NewLandscape::GetMaterialTipVisibility() const
```

AST · строки 1606–1617

```
1608 Объявляет — FEdModeLandscape* LandscapeEdMode = GetEditorMode();
1609 Если (LandscapeEdMode != nullptr)
1611   Если (LandscapeEdMode->UISettings->NewLandscape_Layers.Num() == 0)
1613     Возвращает EVisibility::Visible
1616 Возвращает EVisibility::Collapsed
```

<a id="sym-1050472"></a>

## FLandscapeEditorDetailCustomization_NewLandscape::ResetMaterialToDefault

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_NewLandscape.cpp, строка 1619 · function

```
void FLandscapeEditorDetailCustomization_NewLandscape::ResetMaterialToDefault(TSharedPtr<IPropertyHandle> InPropertyHandle)
```

AST · строки 1619–1631

```
1621 Объявляет — const ULandscapeSettings* Settings = GetDefault<ULandscapeSettings>();
1622 Объявляет — TSoftObjectPtr<UMaterialInterface> DefaultMaterial = Settings->GetDefaultLandscapeMaterial();
1623 Объявляет — UObject* ValueToSet = nullptr;
1625 Если (!DefaultMaterial.IsNull())
1627   Записывает в ValueToSet значение DefaultMaterial.LoadSynchronous()
1630 Вызывает InPropertyHandle->SetValue(ValueToSet)
```

<a id="sym-1050473"></a>

## FLandscapeEditorDetailCustomization_NewLandscape::ShouldShowResetMaterialToDefault

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_NewLandscape.cpp, строка 1633 · function

```
bool FLandscapeEditorDetailCustomization_NewLandscape::ShouldShowResetMaterialToDefault(TSharedPtr<IPropertyHandle> InPropertyHandle)
```

AST · строки 1633–1642

```
1635 Объявляет — const ULandscapeSettings* Settings = GetDefault<ULandscapeSettings>();
1636 Объявляет — TSoftObjectPtr<UMaterialInterface> DefaultMaterial = Settings->GetDefaultLandscapeMaterial();
1638 Объявляет — UObject* Object;
1639 Вызывает InPropertyHandle->GetValue(Object)
1641 Возвращает DefaultMaterial.Get() != Object
```

<a id="sym-1050474"></a>

## FLandscapeEditorDetailCustomization_NewLandscape::ResetLocationToDefault

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_NewLandscape.cpp, строка 1644 · function

```
void FLandscapeEditorDetailCustomization_NewLandscape::ResetLocationToDefault(TSharedPtr<IPropertyHandle> InPropertyHandle)
```

Передаёт управление InPropertyHandle->SetValue с аргументами ULandscapeEditorObject::NewLandscape_DefaultLocation. Сам вызов записан как отдельная инструкция.

AST · строки 1644–1647

```
1646 Вызывает InPropertyHandle->SetValue(ULandscapeEditorObject::NewLandscape_DefaultLocation)
```

<a id="sym-1050475"></a>

## FLandscapeEditorDetailCustomization_NewLandscape::ShouldShowResetLocationlToDefault

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_NewLandscape.cpp, строка 1649 · function

```
bool FLandscapeEditorDetailCustomization_NewLandscape::ShouldShowResetLocationlToDefault(TSharedPtr<IPropertyHandle> InPropertyHandle)
```

AST · строки 1649–1655

```
1651 Объявляет — FVector Location;
1652 Вызывает InPropertyHandle->GetValue(Location)
1654 Возвращает Location != ULandscapeEditorObject::NewLandscape_DefaultLocation
```

<a id="sym-1050476"></a>

## FLandscapeEditorDetailCustomization_NewLandscape::ResetRotationToDefault

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_NewLandscape.cpp, строка 1657 · function

```
void FLandscapeEditorDetailCustomization_NewLandscape::ResetRotationToDefault(TSharedPtr<IPropertyHandle> InPropertyHandle)
```

Передаёт управление InPropertyHandle->SetValue с аргументами ULandscapeEditorObject::NewLandscape_DefaultRotation. Сам вызов записан как отдельная инструкция.

AST · строки 1657–1660

```
1659 Вызывает InPropertyHandle->SetValue(ULandscapeEditorObject::NewLandscape_DefaultRotation)
```

<a id="sym-1050477"></a>

## FLandscapeEditorDetailCustomization_NewLandscape::ShouldShowResetRotationToDefault

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_NewLandscape.cpp, строка 1662 · function

```
bool FLandscapeEditorDetailCustomization_NewLandscape::ShouldShowResetRotationToDefault(TSharedPtr<IPropertyHandle> InPropertyHandle)
```

AST · строки 1662–1668

```
1664 Объявляет — FRotator Rotation;
1665 Вызывает InPropertyHandle->GetValue(Rotation)
1667 Возвращает Rotation != ULandscapeEditorObject::NewLandscape_DefaultRotation
```

<a id="sym-1050478"></a>

## FLandscapeEditorDetailCustomization_NewLandscape::ResetScaleToDefault

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_NewLandscape.cpp, строка 1670 · function

```
void FLandscapeEditorDetailCustomization_NewLandscape::ResetScaleToDefault(TSharedPtr<IPropertyHandle> InPropertyHandle)
```

Передаёт управление InPropertyHandle->SetValue с аргументами ULandscapeEditorObject::NewLandscape_DefaultScale. Сам вызов записан как отдельная инструкция.

AST · строки 1670–1673

```
1672 Вызывает InPropertyHandle->SetValue(ULandscapeEditorObject::NewLandscape_DefaultScale)
```

<a id="sym-1050479"></a>

## FLandscapeEditorDetailCustomization_NewLandscape::ShouldShowResetScaleToDefault

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_NewLandscape.cpp, строка 1675 · function

```
bool FLandscapeEditorDetailCustomization_NewLandscape::ShouldShowResetScaleToDefault(TSharedPtr<IPropertyHandle> InPropertyHandle)
```

AST · строки 1675–1681

```
1677 Объявляет — FVector Scale;
1678 Вызывает InPropertyHandle->GetValue(Scale)
1680 Возвращает Scale != ULandscapeEditorObject::NewLandscape_DefaultScale
```

<a id="sym-1050480"></a>

## FLandscapeEditorArrayBuilder_NewTargetLayer::FLandscapeEditorArrayBuilder_NewTargetLayer

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_NewLandscape.h, строка 30 · function

```
FLandscapeEditorArrayBuilder_NewTargetLayer::FLandscapeEditorArrayBuilder_NewTargetLayer(TSharedRef<IPropertyHandle> InBaseProperty)
```

AST · строки 30–33

```
31 Инициализирует — : FDetailArrayBuilder(InBaseProperty)
32 Пустое тело функции.
```

<a id="sym-1050481"></a>

## FLandscapeEditorArrayBuilder_NewTargetLayer::GenerateHeaderRowContent

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_NewLandscape.h, строка 35 · prototype

```
void FLandscapeEditorArrayBuilder_NewTargetLayer::GenerateHeaderRowContent(FDetailWidgetRow & NodeRow)
```

[Разбор связанной реализации](symbols-1051.md#sym-1050405)

<a id="sym-1050482"></a>

## FLandscapeEditorArrayBuilder_NewTargetLayer::ShowAutoFillTargetLayerDialog

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_NewLandscape.h, строка 38 · prototype

```
FReply FLandscapeEditorArrayBuilder_NewTargetLayer::ShowAutoFillTargetLayerDialog()
```

[Разбор связанной реализации](symbols-1051.md#sym-1050407)

<a id="sym-1050483"></a>

## FLandscapeEditorArrayBuilder_NewTargetLayer::HandleAutoFillTargetLayers

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_NewLandscape.h, строка 39 · prototype

```
FReply FLandscapeEditorArrayBuilder_NewTargetLayer::HandleAutoFillTargetLayers(const bool bCreateAssetForEmptyLayers)
```

[Разбор связанной реализации](symbols-1051.md#sym-1050406)

<a id="sym-1050484"></a>

## FLandscapeEditorArrayBuilder_NewTargetLayer::HasWeightmapTargetLayers

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_NewLandscape.h, строка 40 · prototype

```
bool FLandscapeEditorArrayBuilder_NewTargetLayer::HasWeightmapTargetLayers()
```

[Разбор связанной реализации](symbols-1051.md#sym-1050411)

<a id="sym-1050485"></a>

## FLandscapeEditorDetailCustomization_NewLandscape::FLandscapeEditorDetailCustomization_NewLandscape

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_NewLandscape.h, строка 46 · function

```
FLandscapeEditorDetailCustomization_NewLandscape::FLandscapeEditorDetailCustomization_NewLandscape()
```

AST · строки 46–48

```
47 Инициализирует — : bUsingSlider(false)
48 Пустое тело функции.
```

<a id="sym-1050486"></a>

## FLandscapeEditorDetailCustomization_NewLandscape::MakeInstance

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_NewLandscape.h, строка 51 · prototype

```
TSharedRef<IDetailCustomization> FLandscapeEditorDetailCustomization_NewLandscape::MakeInstance()
```

[Разбор связанной реализации](symbols-1051.md#sym-1050412)

Комментарий исходника

```
Makes a new instance of this detail layout class for a specific detail view requesting it
```

<a id="sym-1050487"></a>

## FLandscapeEditorDetailCustomization_NewLandscape::CustomizeDetails

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_NewLandscape.h, строка 54 · prototype

```
void FLandscapeEditorDetailCustomization_NewLandscape::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

Комментарий исходника

```
IDetailCustomization interface
```

<a id="sym-1050488"></a>

## FLandscapeEditorDetailCustomization_NewLandscape::SetScale

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_NewLandscape.h, строка 57 · prototype

```
void FLandscapeEditorDetailCustomization_NewLandscape::SetScale(FVector::FReal NewValue,ETextCommit::Type,TSharedRef<IPropertyHandle> PropertyHandle)
```

[Разбор связанной реализации](symbols-1051.md#sym-1050435)

<a id="sym-1050489"></a>

## FLandscapeEditorDetailCustomization_NewLandscape::GetSectionSizeMenu

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_NewLandscape.h, строка 59 · prototype

```
TSharedRef<SWidget> FLandscapeEditorDetailCustomization_NewLandscape::GetSectionSizeMenu(TSharedRef<IPropertyHandle> PropertyHandle)
```

[Разбор связанной реализации](symbols-1051.md#sym-1050436)

<a id="sym-1050490"></a>

## FLandscapeEditorDetailCustomization_NewLandscape::OnChangeSectionSize

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_NewLandscape.h, строка 60 · prototype

```
void FLandscapeEditorDetailCustomization_NewLandscape::OnChangeSectionSize(TSharedRef<IPropertyHandle> PropertyHandle,int32 NewSize)
```

[Разбор связанной реализации](symbols-1051.md#sym-1050437)

<a id="sym-1050491"></a>

## FLandscapeEditorDetailCustomization_NewLandscape::GetSectionSize

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_NewLandscape.h, строка 61 · prototype

```
FText FLandscapeEditorDetailCustomization_NewLandscape::GetSectionSize(TSharedRef<IPropertyHandle> PropertyHandle)
```

[Разбор связанной реализации](symbols-1051.md#sym-1050438)

<a id="sym-1050492"></a>

## FLandscapeEditorDetailCustomization_NewLandscape::GetSectionsPerComponentMenu

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_NewLandscape.h, строка 63 · prototype

```
TSharedRef<SWidget> FLandscapeEditorDetailCustomization_NewLandscape::GetSectionsPerComponentMenu(TSharedRef<IPropertyHandle> PropertyHandle)
```

[Разбор связанной реализации](symbols-1051.md#sym-1050439)

<a id="sym-1050493"></a>

## FLandscapeEditorDetailCustomization_NewLandscape::OnChangeSectionsPerComponent

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_NewLandscape.h, строка 64 · prototype

```
void FLandscapeEditorDetailCustomization_NewLandscape::OnChangeSectionsPerComponent(TSharedRef<IPropertyHandle> PropertyHandle,int32 NewSize)
```

[Разбор связанной реализации](symbols-1051.md#sym-1050440)

<a id="sym-1050494"></a>

## FLandscapeEditorDetailCustomization_NewLandscape::GetSectionsPerComponent

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_NewLandscape.h, строка 65 · prototype

```
FText FLandscapeEditorDetailCustomization_NewLandscape::GetSectionsPerComponent(TSharedRef<IPropertyHandle> PropertyHandle)
```

[Разбор связанной реализации](symbols-1051.md#sym-1050441)

<a id="sym-1050495"></a>

## FLandscapeEditorDetailCustomization_NewLandscape::GetLandscapeResolutionX

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_NewLandscape.h, строка 67 · prototype

```
TOptional<int32> FLandscapeEditorDetailCustomization_NewLandscape::GetLandscapeResolutionX() const
```

[Разбор связанной реализации](symbols-1051.md#sym-1050442)

<a id="sym-1050496"></a>

## FLandscapeEditorDetailCustomization_NewLandscape::OnChangeLandscapeResolutionX

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_NewLandscape.h, строка 68 · prototype

```
void FLandscapeEditorDetailCustomization_NewLandscape::OnChangeLandscapeResolutionX(int32 NewValue,bool bCommit)
```

[Разбор связанной реализации](symbols-1051.md#sym-1050443)

<a id="sym-1050497"></a>

## FLandscapeEditorDetailCustomization_NewLandscape::GetLandscapeResolutionY

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_NewLandscape.h, строка 70 · prototype

```
TOptional<int32> FLandscapeEditorDetailCustomization_NewLandscape::GetLandscapeResolutionY() const
```

[Разбор связанной реализации](symbols-1051.md#sym-1050444)

<a id="sym-1050498"></a>

## FLandscapeEditorDetailCustomization_NewLandscape::OnChangeLandscapeResolutionY

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_NewLandscape.h, строка 71 · prototype

```
void FLandscapeEditorDetailCustomization_NewLandscape::OnChangeLandscapeResolutionY(int32 NewValue,bool bCommit)
```

[Разбор связанной реализации](symbols-1051.md#sym-1050445)

<a id="sym-1050499"></a>

## FLandscapeEditorDetailCustomization_NewLandscape::GetMinLandscapeResolution

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_NewLandscape.h, строка 73 · prototype

```
TOptional<int32> FLandscapeEditorDetailCustomization_NewLandscape::GetMinLandscapeResolution() const
```

[Разбор связанной реализации](symbols-1051.md#sym-1050446)

<a id="sym-1050500"></a>

## FLandscapeEditorDetailCustomization_NewLandscape::GetMaxLandscapeResolution

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_NewLandscape.h, строка 74 · prototype

```
TOptional<int32> FLandscapeEditorDetailCustomization_NewLandscape::GetMaxLandscapeResolution() const
```

[Разбор связанной реализации](symbols-1051.md#sym-1050447)

<a id="sym-1050501"></a>

## FLandscapeEditorDetailCustomization_NewLandscape::GetTotalComponentCount

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_NewLandscape.h, строка 76 · prototype

```
FText FLandscapeEditorDetailCustomization_NewLandscape::GetTotalComponentCount() const
```

[Разбор связанной реализации](symbols-1051.md#sym-1050448)

<a id="sym-1050502"></a>

## FLandscapeEditorDetailCustomization_NewLandscape::IsCreateButtonEnabled

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_NewLandscape.h, строка 78 · prototype

```
bool FLandscapeEditorDetailCustomization_NewLandscape::IsCreateButtonEnabled() const
```

[Разбор связанной реализации](symbols-1051.md#sym-1050452)

<a id="sym-1050503"></a>

## FLandscapeEditorDetailCustomization_NewLandscape::GetNewLandscapeErrorVisibility

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_NewLandscape.h, строка 79 · prototype

```
EVisibility FLandscapeEditorDetailCustomization_NewLandscape::GetNewLandscapeErrorVisibility() const
```

[Разбор связанной реализации](symbols-1051.md#sym-1050453)

<a id="sym-1050504"></a>

## FLandscapeEditorDetailCustomization_NewLandscape::GetNewLandscapeErrorText

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_NewLandscape.h, строка 80 · prototype

```
FText FLandscapeEditorDetailCustomization_NewLandscape::GetNewLandscapeErrorText() const
```

[Разбор связанной реализации](symbols-1051.md#sym-1050454)

<a id="sym-1050505"></a>

## FLandscapeEditorDetailCustomization_NewLandscape::OnCreateButtonClicked

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_NewLandscape.h, строка 82 · prototype

```
FReply FLandscapeEditorDetailCustomization_NewLandscape::OnCreateButtonClicked()
```

[Разбор связанной реализации](symbols-1051.md#sym-1050456)

<a id="sym-1050506"></a>

## FLandscapeEditorDetailCustomization_NewLandscape::OnFillWorldButtonClicked

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_NewLandscape.h, строка 83 · prototype

```
FReply FLandscapeEditorDetailCustomization_NewLandscape::OnFillWorldButtonClicked()
```

[Разбор связанной реализации](symbols-1051.md#sym-1050459)

<a id="sym-1050507"></a>

## FLandscapeEditorDetailCustomization_NewLandscape::GetVisibilityOnlyInNewLandscapeMode

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_NewLandscape.h, строка 85 · prototype

```
EVisibility FLandscapeEditorDetailCustomization_NewLandscape::GetVisibilityOnlyInNewLandscapeMode(ENewLandscapePreviewMode value)
```

[Разбор связанной реализации](symbols-1051.md#sym-1050449)

<a id="sym-1050508"></a>

## FLandscapeEditorDetailCustomization_NewLandscape::GenerateLayersArrayElementWidget

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_NewLandscape.h, строка 88 · prototype

```
void FLandscapeEditorDetailCustomization_NewLandscape::GenerateLayersArrayElementWidget(TSharedRef<IPropertyHandle> InPropertyHandle,int32 InArrayIndex,IDetailChildrenBuilder & InChildrenBuilder)
```

[Разбор связанной реализации](symbols-1051.md#sym-1050450)

Комментарий исходника

```
Called to generate ImportLayer children
```

<a id="sym-1050509"></a>

## FLandscapeEditorDetailCustomization_NewLandscape::GetLayerVisibility

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_NewLandscape.h, строка 89 · prototype

```
EVisibility FLandscapeEditorDetailCustomization_NewLandscape::GetLayerVisibility(TSharedRef<IPropertyHandle> InPropertyHandle) const
```

[Разбор связанной реализации](symbols-1051.md#sym-1050451)

<a id="sym-1050510"></a>

## FLandscapeEditorDetailCustomization_NewLandscape::GetHeightmapErrorVisibility

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_NewLandscape.h, строка 92 · prototype

```
EVisibility FLandscapeEditorDetailCustomization_NewLandscape::GetHeightmapErrorVisibility(TSharedRef<IPropertyHandle> PropertyHandle_HeightmapImportResult)
```

[Разбор связанной реализации](symbols-1051.md#sym-1050463)

Комментарий исходника

```
Import
```

<a id="sym-1050511"></a>

## FLandscapeEditorDetailCustomization_NewLandscape::GetHeightmapErrorColor

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_NewLandscape.h, строка 93 · prototype

```
FSlateColor FLandscapeEditorDetailCustomization_NewLandscape::GetHeightmapErrorColor(TSharedRef<IPropertyHandle> PropertyHandle_HeightmapImportResult)
```

[Разбор связанной реализации](symbols-1051.md#sym-1050464)

<a id="sym-1050512"></a>

## FLandscapeEditorDetailCustomization_NewLandscape::SetImportHeightmapFilenameString

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_NewLandscape.h, строка 94 · prototype

```
void FLandscapeEditorDetailCustomization_NewLandscape::SetImportHeightmapFilenameString(const FText & NewValue,ETextCommit::Type CommitInfo,TSharedRef<IPropertyHandle> PropertyHandle_HeightmapFilename)
```

[Разбор связанной реализации](symbols-1051.md#sym-1050465)

<a id="sym-1050513"></a>

## FLandscapeEditorDetailCustomization_NewLandscape::OnImportHeightmapFilenameChanged

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_NewLandscape.h, строка 95 · prototype

```
void FLandscapeEditorDetailCustomization_NewLandscape::OnImportHeightmapFilenameChanged()
```

[Разбор связанной реализации](symbols-1051.md#sym-1050466)

<a id="sym-1050514"></a>

## FLandscapeEditorDetailCustomization_NewLandscape::OnImportHeightmapFilenameButtonClicked

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_NewLandscape.h, строка 96 · prototype

```
FReply FLandscapeEditorDetailCustomization_NewLandscape::OnImportHeightmapFilenameButtonClicked(TSharedRef<IPropertyHandle> PropertyHandle_HeightmapFilename)
```

[Разбор связанной реализации](symbols-1051.md#sym-1050467)

<a id="sym-1050515"></a>

## FLandscapeEditorDetailCustomization_NewLandscape::GetImportLandscapeResolutionMenu

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_NewLandscape.h, строка 98 · prototype

```
TSharedRef<SWidget> FLandscapeEditorDetailCustomization_NewLandscape::GetImportLandscapeResolutionMenu()
```

[Разбор связанной реализации](symbols-1051.md#sym-1050468)

<a id="sym-1050516"></a>

## FLandscapeEditorDetailCustomization_NewLandscape::OnChangeImportLandscapeResolution

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_NewLandscape.h, строка 99 · prototype

```
void FLandscapeEditorDetailCustomization_NewLandscape::OnChangeImportLandscapeResolution(int32 NewConfigIndex)
```

[Разбор связанной реализации](symbols-1051.md#sym-1050469)

<a id="sym-1050517"></a>

## FLandscapeEditorDetailCustomization_NewLandscape::GetImportLandscapeResolution

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_NewLandscape.h, строка 100 · prototype

```
FText FLandscapeEditorDetailCustomization_NewLandscape::GetImportLandscapeResolution() const
```

[Разбор связанной реализации](symbols-1051.md#sym-1050470)

<a id="sym-1050518"></a>

## FLandscapeEditorDetailCustomization_NewLandscape::GetImportButtonIsEnabled

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_NewLandscape.h, строка 102 · prototype

```
bool FLandscapeEditorDetailCustomization_NewLandscape::GetImportButtonIsEnabled() const
```

[Разбор связанной реализации](symbols-1051.md#sym-1050462)

<a id="sym-1050519"></a>

## FLandscapeEditorDetailCustomization_NewLandscape::OnFitImportDataButtonClicked

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_NewLandscape.h, строка 103 · prototype

```
FReply FLandscapeEditorDetailCustomization_NewLandscape::OnFitImportDataButtonClicked()
```

[Разбор связанной реализации](symbols-1051.md#sym-1050461)

<a id="sym-1050520"></a>

## FLandscapeEditorDetailCustomization_NewLandscape::GetOverallResolutionTooltip

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_NewLandscape.h, строка 105 · prototype

```
FText FLandscapeEditorDetailCustomization_NewLandscape::GetOverallResolutionTooltip() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1050521"></a>

## FLandscapeEditorDetailCustomization_NewLandscape::GetMaterialTipVisibility

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_NewLandscape.h, строка 108 · prototype

```
EVisibility FLandscapeEditorDetailCustomization_NewLandscape::GetMaterialTipVisibility() const
```

[Разбор связанной реализации](symbols-1051.md#sym-1050471)

Комментарий исходника

```
Import layers
```

<a id="sym-1050522"></a>

## FLandscapeEditorDetailCustomization_NewLandscape::ResetMaterialToDefault

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_NewLandscape.h, строка 110 · prototype

```
void FLandscapeEditorDetailCustomization_NewLandscape::ResetMaterialToDefault(TSharedPtr<IPropertyHandle> InPropertyHandle)
```

[Разбор связанной реализации](symbols-1051.md#sym-1050472)

<a id="sym-1050523"></a>

## FLandscapeEditorDetailCustomization_NewLandscape::ShouldShowResetMaterialToDefault

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_NewLandscape.h, строка 111 · prototype

```
bool FLandscapeEditorDetailCustomization_NewLandscape::ShouldShowResetMaterialToDefault(TSharedPtr<IPropertyHandle> InPropertyHandle)
```

[Разбор связанной реализации](symbols-1051.md#sym-1050473)

<a id="sym-1050524"></a>

## FLandscapeEditorDetailCustomization_NewLandscape::ResetLocationToDefault

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_NewLandscape.h, строка 113 · prototype

```
void FLandscapeEditorDetailCustomization_NewLandscape::ResetLocationToDefault(TSharedPtr<IPropertyHandle> InPropertyHandle)
```

[Разбор связанной реализации](symbols-1051.md#sym-1050474)

<a id="sym-1050525"></a>

## FLandscapeEditorDetailCustomization_NewLandscape::ShouldShowResetLocationlToDefault

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_NewLandscape.h, строка 114 · prototype

```
bool FLandscapeEditorDetailCustomization_NewLandscape::ShouldShowResetLocationlToDefault(TSharedPtr<IPropertyHandle> InPropertyHandle)
```

[Разбор связанной реализации](symbols-1051.md#sym-1050475)

<a id="sym-1050526"></a>

## FLandscapeEditorDetailCustomization_NewLandscape::ResetRotationToDefault

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_NewLandscape.h, строка 116 · prototype

```
void FLandscapeEditorDetailCustomization_NewLandscape::ResetRotationToDefault(TSharedPtr<IPropertyHandle> InPropertyHandle)
```

[Разбор связанной реализации](symbols-1051.md#sym-1050476)

<a id="sym-1050527"></a>

## FLandscapeEditorDetailCustomization_NewLandscape::ShouldShowResetRotationToDefault

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_NewLandscape.h, строка 117 · prototype

```
bool FLandscapeEditorDetailCustomization_NewLandscape::ShouldShowResetRotationToDefault(TSharedPtr<IPropertyHandle> InPropertyHandle)
```

[Разбор связанной реализации](symbols-1051.md#sym-1050477)

<a id="sym-1050528"></a>

## FLandscapeEditorDetailCustomization_NewLandscape::ResetScaleToDefault

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_NewLandscape.h, строка 119 · prototype

```
void FLandscapeEditorDetailCustomization_NewLandscape::ResetScaleToDefault(TSharedPtr<IPropertyHandle> InPropertyHandle)
```

[Разбор связанной реализации](symbols-1051.md#sym-1050478)

<a id="sym-1050529"></a>

## FLandscapeEditorDetailCustomization_NewLandscape::ShouldShowResetScaleToDefault

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_NewLandscape.h, строка 120 · prototype

```
bool FLandscapeEditorDetailCustomization_NewLandscape::ShouldShowResetScaleToDefault(TSharedPtr<IPropertyHandle> InPropertyHandle)
```

[Разбор связанной реализации](symbols-1051.md#sym-1050479)

<a id="sym-1050530"></a>

## FLandscapeEditorDetailCustomization_NewLandscape::AddComponents

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_NewLandscape.h, строка 127 · prototype

```
void FLandscapeEditorDetailCustomization_NewLandscape::AddComponents(ULandscapeInfo * InLandscapeInfo,ULandscapeSubsystem * InLandscapeSubsystem,const TArray<FIntPoint> & InComponentCoordinates,TArray<ALandscapeProxy * > & OutCreatedStreamingProxies)
```

[Разбор связанной реализации](symbols-1051.md#sym-1050455)

<a id="sym-1050531"></a>

## FLandscapeEditorDetailCustomization_ResizeLandscape::MakeInstance

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_ResizeLandscape.cpp, строка 25 · function

```
TSharedRef<IDetailCustomization> FLandscapeEditorDetailCustomization_ResizeLandscape::MakeInstance()
```

Возвращает результат MakeShareable с аргументами new FLandscapeEditorDetailCustomization_ResizeLandscape. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 25–28

```
27 Возвращает MakeShareable(new FLandscapeEditorDetailCustomization_ResizeLandscape)
```

<a id="sym-1050532"></a>

## FLandscapeEditorDetailCustomization_ResizeLandscape::CustomizeDetails

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_ResizeLandscape.cpp, строка 31 · function

```
BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION void FLandscapeEditorDetailCustomization_ResizeLandscape::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 31–290

```
33 Если (!IsToolActive("ResizeLandscape"))
35   Завершает вызов без значения
38 Объявляет — IDetailCategoryBuilder& ResizeLandscapeCategory = DetailBuilder.EditCategory("Change Component Size");
40 Операция — ResizeLandscapeCategory.AddCustomRow(LOCTEXT("OriginalNewLabel", "Original New")) //.NameContent() //[ //] .ValueContent() .MinDesiredWidth(180) .MaxDesiredWidth(180) [ SNew(SBox) .VAlign(VAlign_Center) .Padding(FMargin(0,8,12,2)) // Line up with the other properties due to having no reset to default button [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .VAlign(VAlign_Center) [ SNew(STextBlock) .Font(DetailBuilder.GetDetailFont()) .Text(LOCTEXT("Original", "Original")) .ToolTipText(LOCTEXT("Original_Tip", "The properties of the landscape as it currently exists")) ] + SHorizontalBox::Slot() .VAlign(VAlign_Center) .FillWidth(1.1f) [ SNew(STextBlock) .Font(DetailBuilder.GetDetailFont()) .Text(LOCTEXT("New", "New")) .ToolTipText(LOCTEXT("New_Tip", "The properties the landscape will have after the resize operation is completed")) ] ] ]
73 Объявляет — TSharedRef<IPropertyHandle> PropertyHandle_QuadsPerSection = DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(ULandscapeEditorObject, ResizeLandscape_QuadsPerSection));
74 Операция — ResizeLandscapeCategory.AddProperty(PropertyHandle_QuadsPerSection) .OverrideResetToDefault(FResetToDefaultOverride::Create( FIsResetToDefaultVisible::CreateStatic(&FLandscapeEditorDetailCustomization_ResizeLandscape::IsSectionSizeResetToDefaultVisible), FResetToDefaultHandler::CreateStatic(&FLandscapeEditorDetailCustomization_ResizeLandscape::OnSectionSizeResetToDefault))) .CustomWidget() .NameContent() [ PropertyHandle_QuadsPerSection->CreatePropertyNameWidget() ] .ValueContent() .MinDesiredWidth(180) .MaxDesiredWidth(180) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .VAlign(VAlign_Center) [ SNew(STextBlock) .Font(DetailBuilder.GetDetailFont()) .Text_Static(&GetOriginalSectionSize) ] + SHorizontalBox::Slot() .VAlign(VAlign_Center) .FillWidth(1.1f) [ SNew(SComboButton) .OnGetMenuContent_Static(&GetSectionSizeMenu, PropertyHandle_QuadsPerSection) .ContentPadding(2.0f) .ButtonContent() [ SNew(STextBlock) .Font(DetailBuilder.GetDetailFont()) .Text_Static(&GetSectionSize, PropertyHandle_QuadsPerSection) ] ] ]
111 Объявляет — TSharedRef<IPropertyHandle> PropertyHandle_SectionsPerComponent = DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(ULandscapeEditorObject, ResizeLandscape_SectionsPerComponent));
112 Операция — ResizeLandscapeCategory.AddProperty(PropertyHandle_SectionsPerComponent) .OverrideResetToDefault(FResetToDefaultOverride::Create( FIsResetToDefaultVisible::CreateStatic(&FLandscapeEditorDetailCustomization_ResizeLandscape::IsSectionsPerComponentResetToDefaultVisible), FResetToDefaultHandler::CreateStatic(&FLandscapeEditorDetailCustomization_ResizeLandscape::OnSectionsPerComponentResetToDefault))) .CustomWidget() .NameContent() [ PropertyHandle_SectionsPerComponent->CreatePropertyNameWidget() ] .ValueContent() .MinDesiredWidth(180) .MaxDesiredWidth(180) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .VAlign(VAlign_Center) [ SNew(STextBlock) .Font(DetailBuilder.GetDetailFont()) .Text_Static(&GetOriginalSectionsPerComponent) ] + SHorizontalBox::Slot() .VAlign(VAlign_Center) .FillWidth(1.1f) [ SNew(SComboButton) .OnGetMenuContent_Static(&GetSectionsPerComponentMenu, PropertyHandle_SectionsPerComponent) .ContentPadding(2.0f) .ButtonContent() [ SNew(STextBlock) .Font(DetailBuilder.GetDetailFont()) .Text_Static(&GetSectionsPerComponent, PropertyHandle_SectionsPerComponent) ] ] ]
149 Объявляет — TSharedRef<IPropertyHandle> PropertyHandle_ConvertMode = DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(ULandscapeEditorObject, ResizeLandscape_ConvertMode));
150 Операция — ResizeLandscapeCategory.AddProperty(PropertyHandle_ConvertMode) .CustomWidget() .NameContent() [ PropertyHandle_ConvertMode->CreatePropertyNameWidget() ] .ValueContent() .MinDesiredWidth(180) .MaxDesiredWidth(180) [ PropertyHandle_ConvertMode->CreatePropertyValueWidget() ]
163 Объявляет — TSharedRef<IPropertyHandle> PropertyHandle_ComponentCount = DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(ULandscapeEditorObject, ResizeLandscape_ComponentCount));
164 Объявляет — TSharedRef<IPropertyHandle> PropertyHandle_ComponentCount_X = PropertyHandle_ComponentCount->GetChildHandle("X").ToSharedRef();
165 Объявляет — TSharedRef<IPropertyHandle> PropertyHandle_ComponentCount_Y = PropertyHandle_ComponentCount->GetChildHandle("Y").ToSharedRef();
166 Операция — ResizeLandscapeCategory.AddProperty(PropertyHandle_ComponentCount) .OverrideResetToDefault(FResetToDefaultOverride::Hide()) .CustomWidget() .NameContent() [ PropertyHandle_ComponentCount->CreatePropertyNameWidget() ] .ValueContent() .MinDesiredWidth(180) .MaxDesiredWidth(180) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .VAlign(VAlign_Center) [ SNew(STextBlock) .Font(DetailBuilder.GetDetailFont()) .Text_Static(&GetOriginalComponentCount) ] + SHorizontalBox::Slot() .VAlign(VAlign_Center) .FillWidth(1.1f) [ SNew(STextBlock) .Font(DetailBuilder.GetDetailFont()) .Text_Static(&GetComponentCount, PropertyHandle_ComponentCount_X, PropertyHandle_ComponentCount_Y) ] ]
195 Операция — ResizeLandscapeCategory.AddCustomRow(LOCTEXT("Resolution", "Overall Resolution")) .NameContent() [ SNew(SBox) .VAlign(VAlign_Center) .Padding(FMargin(2)) [ SNew(STextBlock) .Font(DetailBuilder.GetDetailFont()) .Text(LOCTEXT("Resolution", "Overall Resolution")) .ToolTipText(LOCTEXT("Resolution_Tip", "Overall resolution of the entire landscape in vertices")) ] ] .ValueContent() .MinDesiredWidth(180) .MaxDesiredWidth(180) [ SNew(SBox) .VAlign(VAlign_Center) .Padding(FMargin(0,0,12,0)) // Line up with the other properties due to having no reset to default button [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .VAlign(VAlign_Center) [ SNew(STextBlock) .Font(DetailBuilder.GetDetailFont()) .Text_Static(&GetOriginalLandscapeResolution) ] + SHorizontalBox::Slot() .VAlign(VAlign_Center) .FillWidth(1.1f) [ SNew(STextBlock) .Font(DetailBuilder.GetDetailFont()) .Text_Static(&GetLandscapeResolution) ] ] ]
235 Операция — ResizeLandscapeCategory.AddCustomRow(LOCTEXT("TotalComponents", "Total Components")) .NameContent() [ SNew(SBox) .VAlign(VAlign_Center) .Padding(FMargin(2)) [ SNew(STextBlock) .Font(DetailBuilder.GetDetailFont()) .Text(LOCTEXT("TotalComponents", "Total Components")) .ToolTipText(LOCTEXT("TotalComponents_Tip", "The total number of components in the landscape")) ] ] .ValueContent() .MinDesiredWidth(180) .MaxDesiredWidth(180) [ SNew(SBox) .VAlign(VAlign_Center) .Padding(FMargin(0,0,12,0)) // Line up with the other properties due to having no reset to default button [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .VAlign(VAlign_Center) [ SNew(STextBlock) .Font(DetailBuilder.GetDetailFont()) .Text_Static(&GetOriginalTotalComponentCount) ] + SHorizontalBox::Slot() .VAlign(VAlign_Center) .FillWidth(1.1f) [ SNew(STextBlock) .Font(DetailBuilder.GetDetailFont()) .Text_Static(&GetTotalComponentCount) ] ] ]
275 Операция — ResizeLandscapeCategory.AddCustomRow(FText::GetEmpty()) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .FillWidth(1) //[ //] + SHorizontalBox::Slot() .AutoWidth() [ SNew(SButton) .Text(LOCTEXT("Apply", "Apply")) .OnClicked(this, &FLandscapeEditorDetailCustomization_ResizeLandscape::OnApplyButtonClicked) ] ]
```

<a id="sym-1050533"></a>

## FLandscapeEditorDetailCustomization_ResizeLandscape::GetOriginalSectionSize

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_ResizeLandscape.cpp, строка 293 · function

```
END_SLATE_FUNCTION_BUILD_OPTIMIZATION FText FLandscapeEditorDetailCustomization_ResizeLandscape::GetOriginalSectionSize()
```

AST · строки 293–302

```
295 Объявляет — FEdModeLandscape* LandscapeEdMode = GetEditorMode();
296 Если (LandscapeEdMode != nullptr)
298   Возвращает FText::Format(LOCTEXT("NxNQuads", "{0}x{0} Quads"), FText::AsNumber(LandscapeEdMode->UISettings->ResizeLandscape_Original_QuadsPerSection))
301 Возвращает FText::FromString("---")
```

<a id="sym-1050534"></a>

## FLandscapeEditorDetailCustomization_ResizeLandscape::GetSectionSizeMenu

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_ResizeLandscape.cpp, строка 304 · function

```
TSharedRef<SWidget> FLandscapeEditorDetailCustomization_ResizeLandscape::GetSectionSizeMenu(TSharedRef<IPropertyHandle> PropertyHandle)
```

AST · строки 304–314

```
306 Объявляет — FMenuBuilder MenuBuilder(true, nullptr);
308 Цикл — for (int32 i = 0; i < UE_ARRAY_COUNT(FLandscapeConfig::SubsectionSizeQuadsValues); i++)
310   Вызывает MenuBuilder.AddMenuEntry(FText::Format(LOCTEXT("NxNQuads", "{0}x{0} Quads"), FText::AsNumber(FLandscapeConfig::SubsectionSizeQuadsValues[i])), FText::GetEmpty(), FSlateIcon(), FExecuteAction::CreateStatic(&OnChangeSectionSize, PropertyHandle, FLandscapeConfig::SubsectionSizeQuadsValues[i]))
313 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-1050535"></a>

## FLandscapeEditorDetailCustomization_ResizeLandscape::OnChangeSectionSize

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_ResizeLandscape.cpp, строка 316 · function

```
void FLandscapeEditorDetailCustomization_ResizeLandscape::OnChangeSectionSize(TSharedRef<IPropertyHandle> PropertyHandle,int32 NewSize)
```

Передаёт управление PropertyHandle->SetValue с аргументами NewSize. Сам вызов записан как отдельная инструкция.

AST · строки 316–319

```
318 Вызывает PropertyHandle->SetValue(NewSize)
```

<a id="sym-1050536"></a>

## FLandscapeEditorDetailCustomization_ResizeLandscape::GetSectionSize

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_ResizeLandscape.cpp, строка 321 · function

```
FText FLandscapeEditorDetailCustomization_ResizeLandscape::GetSectionSize(TSharedRef<IPropertyHandle> PropertyHandle)
```

AST · строки 321–336

```
323 Объявляет — int32 QuadsPerSection = 0;
324 Объявляет — FPropertyAccess::Result Result = PropertyHandle->GetValue(QuadsPerSection);
325 Если (Result == FPropertyAccess::Fail)
327   Возвращает LOCTEXT("GetSectionSize", "Unknown Error")
330 Если (Result == FPropertyAccess::MultipleValues)
332   Возвращает NSLOCTEXT("PropertyEditor", "MultipleValues", "Multiple Values")
335 Возвращает FText::Format(LOCTEXT("NxNQuads", "{0}x{0} Quads"), FText::AsNumber(QuadsPerSection))
```

<a id="sym-1050537"></a>

## FLandscapeEditorDetailCustomization_ResizeLandscape::IsSectionSizeResetToDefaultVisible

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_ResizeLandscape.cpp, строка 338 · function

```
bool FLandscapeEditorDetailCustomization_ResizeLandscape::IsSectionSizeResetToDefaultVisible(TSharedPtr<IPropertyHandle> PropertyHandle)
```

AST · строки 338–347

```
340 Объявляет — FEdModeLandscape* LandscapeEdMode = GetEditorMode();
341 Если (LandscapeEdMode != nullptr)
343   Возвращает LandscapeEdMode->UISettings->ResizeLandscape_QuadsPerSection != LandscapeEdMode->UISettings->ResizeLandscape_Original_QuadsPerSection
346 Возвращает false
```

<a id="sym-1050538"></a>

## FLandscapeEditorDetailCustomization_ResizeLandscape::OnSectionSizeResetToDefault

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_ResizeLandscape.cpp, строка 349 · function

```
void FLandscapeEditorDetailCustomization_ResizeLandscape::OnSectionSizeResetToDefault(TSharedPtr<IPropertyHandle> PropertyHandle)
```

AST · строки 349–356

```
351 Объявляет — FEdModeLandscape* LandscapeEdMode = GetEditorMode();
352 Если (LandscapeEdMode != nullptr)
354   Записывает в LandscapeEdMode->UISettings->ResizeLandscape_QuadsPerSection значение LandscapeEdMode->UISettings->ResizeLandscape_Original_QuadsPerSection
```

<a id="sym-1050539"></a>

## FLandscapeEditorDetailCustomization_ResizeLandscape::GetOriginalSectionsPerComponent

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_ResizeLandscape.cpp, строка 358 · function

```
FText FLandscapeEditorDetailCustomization_ResizeLandscape::GetOriginalSectionsPerComponent()
```

AST · строки 358–372

```
360 Объявляет — FEdModeLandscape* LandscapeEdMode = GetEditorMode();
361 Если (LandscapeEdMode != nullptr)
363   Объявляет — int32 SectionsPerComponent = LandscapeEdMode->UISettings->ResizeLandscape_Original_SectionsPerComponent;
365   Объявляет — FFormatNamedArguments Args;
366   Вызывает Args.Add(TEXT("Width"), SectionsPerComponent)
367   Вызывает Args.Add(TEXT("Height"), SectionsPerComponent)
368   Возвращает FText::Format(SectionsPerComponent == 1 ? LOCTEXT("1x1Section", "{Width}\u00D7{Height} Section") : LOCTEXT("NxNSections", "{Width}\u00D7{Height} Sections"), Args)
371 Возвращает FText::FromString("---")
```

<a id="sym-1050540"></a>

## FLandscapeEditorDetailCustomization_ResizeLandscape::GetSectionsPerComponentMenu

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_ResizeLandscape.cpp, строка 374 · function

```
TSharedRef<SWidget> FLandscapeEditorDetailCustomization_ResizeLandscape::GetSectionsPerComponentMenu(TSharedRef<IPropertyHandle> PropertyHandle)
```

AST · строки 374–387

```
376 Объявляет — FMenuBuilder MenuBuilder(true, nullptr);
378 Цикл — for (int32 i = 0; i < UE_ARRAY_COUNT(FLandscapeConfig::NumSectionValues); i++)
380   Объявляет — FFormatNamedArguments Args;
381   Вызывает Args.Add(TEXT("Width"), FLandscapeConfig::NumSectionValues[i])
382   Вызывает Args.Add(TEXT("Height"), FLandscapeConfig::NumSectionValues[i])
383   Вызывает MenuBuilder.AddMenuEntry(FText::Format(FLandscapeConfig::NumSectionValues[i] == 1 ? LOCTEXT("1x1Section", "{Width}\u00D7{Height} Section") : LOCTEXT("NxNSections", "{Width}\u00D7{Height} Sections"), Args), FText::GetEmpty(), FSlateIcon(), FExecuteAction::CreateStatic(&OnChangeSectionsPerComponent, PropertyHandle, FLandscapeConfig::NumSectionValues[i]))
386 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-1050541"></a>

## FLandscapeEditorDetailCustomization_ResizeLandscape::OnChangeSectionsPerComponent

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_ResizeLandscape.cpp, строка 389 · function

```
void FLandscapeEditorDetailCustomization_ResizeLandscape::OnChangeSectionsPerComponent(TSharedRef<IPropertyHandle> PropertyHandle,int32 NewSize)
```

Передаёт управление PropertyHandle->SetValue с аргументами NewSize. Сам вызов записан как отдельная инструкция.

AST · строки 389–392

```
391 Вызывает PropertyHandle->SetValue(NewSize)
```

<a id="sym-1050542"></a>

## FLandscapeEditorDetailCustomization_ResizeLandscape::GetSectionsPerComponent

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_ResizeLandscape.cpp, строка 394 · function

```
FText FLandscapeEditorDetailCustomization_ResizeLandscape::GetSectionsPerComponent(TSharedRef<IPropertyHandle> PropertyHandle)
```

AST · строки 394–412

```
396 Объявляет — int32 SectionsPerComponent = 0;
397 Объявляет — FPropertyAccess::Result Result = PropertyHandle->GetValue(SectionsPerComponent);
398 Если (Result == FPropertyAccess::Fail)
400   Возвращает LOCTEXT("GetSectionsPerComponent", "Unknown Error")
403 Если (Result == FPropertyAccess::MultipleValues)
405   Возвращает NSLOCTEXT("PropertyEditor", "MultipleValues", "Multiple Values")
408 Объявляет — FFormatNamedArguments Args;
409 Вызывает Args.Add(TEXT("Width"), SectionsPerComponent)
410 Вызывает Args.Add(TEXT("Height"), SectionsPerComponent)
411 Возвращает FText::Format(SectionsPerComponent == 1 ? LOCTEXT("1x1Section", "{Width}\u00D7{Height} Section") : LOCTEXT("NxNSections", "{Width}\u00D7{Height} Sections"), Args)
```

<a id="sym-1050543"></a>

## FLandscapeEditorDetailCustomization_ResizeLandscape::IsSectionsPerComponentResetToDefaultVisible

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_ResizeLandscape.cpp, строка 414 · function

```
bool FLandscapeEditorDetailCustomization_ResizeLandscape::IsSectionsPerComponentResetToDefaultVisible(TSharedPtr<IPropertyHandle> PropertyHandle)
```

AST · строки 414–423

```
416 Объявляет — FEdModeLandscape* LandscapeEdMode = GetEditorMode();
417 Если (LandscapeEdMode != nullptr)
419   Возвращает LandscapeEdMode->UISettings->ResizeLandscape_SectionsPerComponent != LandscapeEdMode->UISettings->ResizeLandscape_Original_SectionsPerComponent
422 Возвращает false
```

<a id="sym-1050544"></a>

## FLandscapeEditorDetailCustomization_ResizeLandscape::OnSectionsPerComponentResetToDefault

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_ResizeLandscape.cpp, строка 425 · function

```
void FLandscapeEditorDetailCustomization_ResizeLandscape::OnSectionsPerComponentResetToDefault(TSharedPtr<IPropertyHandle> PropertyHandle)
```

AST · строки 425–432

```
427 Объявляет — FEdModeLandscape* LandscapeEdMode = GetEditorMode();
428 Если (LandscapeEdMode != nullptr)
430   Записывает в LandscapeEdMode->UISettings->ResizeLandscape_SectionsPerComponent значение LandscapeEdMode->UISettings->ResizeLandscape_Original_SectionsPerComponent
```

<a id="sym-1050545"></a>

## FLandscapeEditorDetailCustomization_ResizeLandscape::GetOriginalComponentCount

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_ResizeLandscape.cpp, строка 434 · function

```
FText FLandscapeEditorDetailCustomization_ResizeLandscape::GetOriginalComponentCount()
```

AST · строки 434–444

```
436 Объявляет — FEdModeLandscape* LandscapeEdMode = GetEditorMode();
437 Если (LandscapeEdMode != nullptr)
439   Возвращает FText::Format(LOCTEXT("NxN", "{0}\u00D7{1}"), FText::AsNumber(LandscapeEdMode->UISettings->ResizeLandscape_Original_ComponentCount.X), FText::AsNumber(LandscapeEdMode->UISettings->ResizeLandscape_Original_ComponentCount.Y))
443 Возвращает FText::FromString(TEXT("---"))
```

<a id="sym-1050546"></a>

## FLandscapeEditorDetailCustomization_ResizeLandscape::GetComponentCount

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_ResizeLandscape.cpp, строка 446 · function

```
FText FLandscapeEditorDetailCustomization_ResizeLandscape::GetComponentCount(TSharedRef<IPropertyHandle> PropertyHandle_ComponentCount_X,TSharedRef<IPropertyHandle> PropertyHandle_ComponentCount_Y)
```

AST · строки 446–451

```
448 Возвращает FText::Format(LOCTEXT("NxN", "{0}\u00D7{1}"), FLandscapeEditorDetailCustomization_Base::GetPropertyValueText(PropertyHandle_ComponentCount_X), FLandscapeEditorDetailCustomization_Base::GetPropertyValueText(PropertyHandle_ComponentCount_Y))
```

<a id="sym-1050547"></a>

## FLandscapeEditorDetailCustomization_ResizeLandscape::GetOriginalLandscapeResolution

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_ResizeLandscape.cpp, строка 453 · function

```
FText FLandscapeEditorDetailCustomization_ResizeLandscape::GetOriginalLandscapeResolution()
```

AST · строки 453–465

```
455 Объявляет — FEdModeLandscape* LandscapeEdMode = GetEditorMode();
456 Если (LandscapeEdMode != nullptr)
458   Объявляет — const int32 Original_ComponentSizeQuads = LandscapeEdMode->UISettings->ResizeLandscape_Original_SectionsPerComponent * LandscapeEdMode->UISettings->ResizeLandscape_Original_QuadsPerSection;
459   Возвращает FText::Format(LOCTEXT("NxN", "{0}\u00D7{1}"), FText::AsNumber(LandscapeEdMode->UISettings->ResizeLandscape_Original_ComponentCount.X * Original_ComponentSizeQuads + 1), FText::AsNumber(LandscapeEdMode->UISettings->ResizeLandscape_Original_ComponentCount.Y * Original_ComponentSizeQuads + 1))
464 Возвращает FText::FromString(TEXT("---"))
```

<a id="sym-1050548"></a>

## FLandscapeEditorDetailCustomization_ResizeLandscape::GetLandscapeResolution

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_ResizeLandscape.cpp, строка 467 · function

```
FText FLandscapeEditorDetailCustomization_ResizeLandscape::GetLandscapeResolution()
```

AST · строки 467–479

```
469 Объявляет — FEdModeLandscape* LandscapeEdMode = GetEditorMode();
470 Если (LandscapeEdMode != nullptr)
472   Объявляет — const int32 ComponentSizeQuads = LandscapeEdMode->UISettings->ResizeLandscape_SectionsPerComponent * LandscapeEdMode->UISettings->ResizeLandscape_QuadsPerSection;
473   Возвращает FText::Format(LOCTEXT("NxN", "{0}\u00D7{1}"), FText::AsNumber(LandscapeEdMode->UISettings->ResizeLandscape_ComponentCount.X * ComponentSizeQuads + 1), FText::AsNumber(LandscapeEdMode->UISettings->ResizeLandscape_ComponentCount.Y * ComponentSizeQuads + 1))
478 Возвращает FText::FromString(TEXT("---"))
```

<a id="sym-1050549"></a>

## FLandscapeEditorDetailCustomization_ResizeLandscape::GetOriginalTotalComponentCount

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_ResizeLandscape.cpp, строка 481 · function

```
FText FLandscapeEditorDetailCustomization_ResizeLandscape::GetOriginalTotalComponentCount()
```

AST · строки 481–490

```
483 Объявляет — FEdModeLandscape* LandscapeEdMode = GetEditorMode();
484 Если (LandscapeEdMode != nullptr)
486   Возвращает FText::AsNumber(LandscapeEdMode->UISettings->ResizeLandscape_Original_ComponentCount.X * LandscapeEdMode->UISettings->ResizeLandscape_Original_ComponentCount.Y)
489 Возвращает FText::FromString(TEXT("---"))
```

<a id="sym-1050550"></a>

## FLandscapeEditorDetailCustomization_ResizeLandscape::GetTotalComponentCount

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_ResizeLandscape.cpp, строка 492 · function

```
FText FLandscapeEditorDetailCustomization_ResizeLandscape::GetTotalComponentCount()
```

AST · строки 492–501

```
494 Объявляет — FEdModeLandscape* LandscapeEdMode = GetEditorMode();
495 Если (LandscapeEdMode != nullptr)
497   Возвращает FText::AsNumber(LandscapeEdMode->UISettings->ResizeLandscape_ComponentCount.X * LandscapeEdMode->UISettings->ResizeLandscape_ComponentCount.Y)
500 Возвращает FText::FromString(TEXT("---"))
```

<a id="sym-1050551"></a>

## FLandscapeEditorDetailCustomization_ResizeLandscape::OnApplyButtonClicked

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_ResizeLandscape.cpp, строка 503 · function

```
FReply FLandscapeEditorDetailCustomization_ResizeLandscape::OnApplyButtonClicked()
```

AST · строки 503–521

```
505 Объявляет — FEdModeLandscape* LandscapeEdMode = GetEditorMode();
506 Если (LandscapeEdMode != nullptr)
508   Объявляет — FScopedTransaction Transaction(LOCTEXT("Undo", "Changing Landscape Component Size"));
510   Объявляет — const FIntPoint ComponentCount = LandscapeEdMode->UISettings->ResizeLandscape_ComponentCount;
511   Объявляет — const int32 SectionsPerComponent = LandscapeEdMode->UISettings->ResizeLandscape_SectionsPerComponent;
512   Объявляет — const int32 QuadsPerSection = LandscapeEdMode->UISettings->ResizeLandscape_QuadsPerSection;
513   Объявляет — const bool bResample = (LandscapeEdMode->UISettings->ResizeLandscape_ConvertMode == ELandscapeConvertMode::Resample);
514   Объявляет — ALandscape* NewLandscape = LandscapeEdMode->ChangeComponentSetting(ComponentCount.X, ComponentCount.Y, SectionsPerComponent, QuadsPerSection, bResample);
516   Вызывает LandscapeEdMode->UpdateLandscapeList()
517   Вызывает LandscapeEdMode->SetTargetLandscape(NewLandscape->GetLandscapeInfo())
520 Возвращает FReply::Handled()
```

<a id="sym-1050552"></a>

## FLandscapeEditorDetailCustomization_ResizeLandscape::MakeInstance

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_ResizeLandscape.h, строка 22 · prototype

```
TSharedRef<IDetailCustomization> FLandscapeEditorDetailCustomization_ResizeLandscape::MakeInstance()
```

[Разбор связанной реализации](symbols-1051.md#sym-1050531)

Комментарий исходника

```
Makes a new instance of this detail layout class for a specific detail view requesting it
```

<a id="sym-1050553"></a>

## FLandscapeEditorDetailCustomization_ResizeLandscape::CustomizeDetails

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_ResizeLandscape.h, строка 25 · prototype

```
void FLandscapeEditorDetailCustomization_ResizeLandscape::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

Комментарий исходника

```
IDetailCustomization interface
```

<a id="sym-1050554"></a>

## FLandscapeEditorDetailCustomization_ResizeLandscape::GetOriginalSectionSize

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_ResizeLandscape.h, строка 28 · prototype

```
FText FLandscapeEditorDetailCustomization_ResizeLandscape::GetOriginalSectionSize()
```

Реализация для этой записи пока не установлена.

<a id="sym-1050555"></a>

## FLandscapeEditorDetailCustomization_ResizeLandscape::GetSectionSizeMenu

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_ResizeLandscape.h, строка 29 · prototype

```
TSharedRef<SWidget> FLandscapeEditorDetailCustomization_ResizeLandscape::GetSectionSizeMenu(TSharedRef<IPropertyHandle> PropertyHandle)
```

[Разбор связанной реализации](symbols-1051.md#sym-1050534)

<a id="sym-1050556"></a>

## FLandscapeEditorDetailCustomization_ResizeLandscape::OnChangeSectionSize

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_ResizeLandscape.h, строка 30 · prototype

```
void FLandscapeEditorDetailCustomization_ResizeLandscape::OnChangeSectionSize(TSharedRef<IPropertyHandle> PropertyHandle,int32 NewSize)
```

[Разбор связанной реализации](symbols-1051.md#sym-1050535)

<a id="sym-1050557"></a>

## FLandscapeEditorDetailCustomization_ResizeLandscape::GetSectionSize

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_ResizeLandscape.h, строка 31 · prototype

```
FText FLandscapeEditorDetailCustomization_ResizeLandscape::GetSectionSize(TSharedRef<IPropertyHandle> PropertyHandle)
```

[Разбор связанной реализации](symbols-1051.md#sym-1050536)

<a id="sym-1050558"></a>

## FLandscapeEditorDetailCustomization_ResizeLandscape::IsSectionSizeResetToDefaultVisible

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_ResizeLandscape.h, строка 32 · prototype

```
bool FLandscapeEditorDetailCustomization_ResizeLandscape::IsSectionSizeResetToDefaultVisible(TSharedPtr<IPropertyHandle> PropertyHandle)
```

[Разбор связанной реализации](symbols-1051.md#sym-1050537)

<a id="sym-1050559"></a>

## FLandscapeEditorDetailCustomization_ResizeLandscape::OnSectionSizeResetToDefault

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_ResizeLandscape.h, строка 33 · prototype

```
void FLandscapeEditorDetailCustomization_ResizeLandscape::OnSectionSizeResetToDefault(TSharedPtr<IPropertyHandle> PropertyHandle)
```

[Разбор связанной реализации](symbols-1051.md#sym-1050538)

<a id="sym-1050560"></a>

## FLandscapeEditorDetailCustomization_ResizeLandscape::GetOriginalSectionsPerComponent

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_ResizeLandscape.h, строка 35 · prototype

```
FText FLandscapeEditorDetailCustomization_ResizeLandscape::GetOriginalSectionsPerComponent()
```

[Разбор связанной реализации](symbols-1051.md#sym-1050539)

<a id="sym-1050561"></a>

## FLandscapeEditorDetailCustomization_ResizeLandscape::GetSectionsPerComponentMenu

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_ResizeLandscape.h, строка 36 · prototype

```
TSharedRef<SWidget> FLandscapeEditorDetailCustomization_ResizeLandscape::GetSectionsPerComponentMenu(TSharedRef<IPropertyHandle> PropertyHandle)
```

[Разбор связанной реализации](symbols-1051.md#sym-1050540)

<a id="sym-1050562"></a>

## FLandscapeEditorDetailCustomization_ResizeLandscape::OnChangeSectionsPerComponent

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_ResizeLandscape.h, строка 37 · prototype

```
void FLandscapeEditorDetailCustomization_ResizeLandscape::OnChangeSectionsPerComponent(TSharedRef<IPropertyHandle> PropertyHandle,int32 NewSize)
```

[Разбор связанной реализации](symbols-1051.md#sym-1050541)

<a id="sym-1050563"></a>

## FLandscapeEditorDetailCustomization_ResizeLandscape::GetSectionsPerComponent

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_ResizeLandscape.h, строка 38 · prototype

```
FText FLandscapeEditorDetailCustomization_ResizeLandscape::GetSectionsPerComponent(TSharedRef<IPropertyHandle> PropertyHandle)
```

[Разбор связанной реализации](symbols-1051.md#sym-1050542)

<a id="sym-1050564"></a>

## FLandscapeEditorDetailCustomization_ResizeLandscape::IsSectionsPerComponentResetToDefaultVisible

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_ResizeLandscape.h, строка 39 · prototype

```
bool FLandscapeEditorDetailCustomization_ResizeLandscape::IsSectionsPerComponentResetToDefaultVisible(TSharedPtr<IPropertyHandle> PropertyHandle)
```

[Разбор связанной реализации](symbols-1051.md#sym-1050543)

<a id="sym-1050565"></a>

## FLandscapeEditorDetailCustomization_ResizeLandscape::OnSectionsPerComponentResetToDefault

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_ResizeLandscape.h, строка 40 · prototype

```
void FLandscapeEditorDetailCustomization_ResizeLandscape::OnSectionsPerComponentResetToDefault(TSharedPtr<IPropertyHandle> PropertyHandle)
```

[Разбор связанной реализации](symbols-1051.md#sym-1050544)

<a id="sym-1050566"></a>

## FLandscapeEditorDetailCustomization_ResizeLandscape::GetOriginalComponentCount

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_ResizeLandscape.h, строка 42 · prototype

```
FText FLandscapeEditorDetailCustomization_ResizeLandscape::GetOriginalComponentCount()
```

[Разбор связанной реализации](symbols-1051.md#sym-1050545)

<a id="sym-1050567"></a>

## FLandscapeEditorDetailCustomization_ResizeLandscape::GetComponentCount

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_ResizeLandscape.h, строка 43 · prototype

```
FText FLandscapeEditorDetailCustomization_ResizeLandscape::GetComponentCount(TSharedRef<IPropertyHandle> PropertyHandle_ComponentCount_X,TSharedRef<IPropertyHandle> PropertyHandle_ComponentCount_Y)
```

[Разбор связанной реализации](symbols-1051.md#sym-1050546)

<a id="sym-1050568"></a>

## FLandscapeEditorDetailCustomization_ResizeLandscape::GetOriginalLandscapeResolution

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_ResizeLandscape.h, строка 45 · prototype

```
FText FLandscapeEditorDetailCustomization_ResizeLandscape::GetOriginalLandscapeResolution()
```

[Разбор связанной реализации](symbols-1051.md#sym-1050547)

<a id="sym-1050569"></a>

## FLandscapeEditorDetailCustomization_ResizeLandscape::GetLandscapeResolution

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_ResizeLandscape.h, строка 46 · prototype

```
FText FLandscapeEditorDetailCustomization_ResizeLandscape::GetLandscapeResolution()
```

[Разбор связанной реализации](symbols-1051.md#sym-1050548)

<a id="sym-1050570"></a>

## FLandscapeEditorDetailCustomization_ResizeLandscape::GetOriginalTotalComponentCount

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_ResizeLandscape.h, строка 48 · prototype

```
FText FLandscapeEditorDetailCustomization_ResizeLandscape::GetOriginalTotalComponentCount()
```

[Разбор связанной реализации](symbols-1051.md#sym-1050549)

<a id="sym-1050571"></a>

## FLandscapeEditorDetailCustomization_ResizeLandscape::GetTotalComponentCount

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_ResizeLandscape.h, строка 49 · prototype

```
FText FLandscapeEditorDetailCustomization_ResizeLandscape::GetTotalComponentCount()
```

[Разбор связанной реализации](symbols-1051.md#sym-1050550)

<a id="sym-1050572"></a>

## FLandscapeEditorDetailCustomization_ResizeLandscape::OnApplyButtonClicked

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_ResizeLandscape.h, строка 51 · prototype

```
FReply FLandscapeEditorDetailCustomization_ResizeLandscape::OnApplyButtonClicked()
```

[Разбор связанной реализации](symbols-1051.md#sym-1050551)

<a id="sym-1050573"></a>

## FLandscapeEditorStructCustomization_FTargetLayerAssetPath::MakeInstance

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_TargetLayers.cpp, строка 62 · function

```
TSharedRef<IPropertyTypeCustomization> FLandscapeEditorStructCustomization_FTargetLayerAssetPath::MakeInstance()
```

Возвращает результат MakeShareable с аргументами new FLandscapeEditorStructCustomization_FTargetLayerAssetPath. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 62–65

```
64 Возвращает MakeShareable(new FLandscapeEditorStructCustomization_FTargetLayerAssetPath)
```

<a id="sym-1050574"></a>

## FLandscapeEditorStructCustomization_FTargetLayerAssetPath::CustomizeHeader

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_TargetLayers.cpp, строка 67 · function

```
void FLandscapeEditorStructCustomization_FTargetLayerAssetPath::CustomizeHeader(TSharedRef<IPropertyHandle> StructPropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 67–124

```
69 Объявляет — const TSharedRef<IPropertyHandle> PropertyHandle_TargetLayerDirectoryPath = StructPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FLandscapeTargetLayerAssetFilePath, DirectoryPath)).ToSharedRef();
71 Операция — HeaderRow .NameContent() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .Padding(5.0f, 0) [ SNew(SCheckBox) .IsChecked_Static(&FLandscapeEditorStructCustomization_FTargetLayerAssetPath::GetUseTargetLayerAssetPathCheckState) .OnCheckStateChanged_Static(&FLandscapeEditorStructCustomization_FTargetLayerAssetPath::OnUseTargetLayerAssetPathCheckStateChanged) .ToolTipText(LOCTEXT("TargetLayerAssetPathCheckbox_ToolTip", "Enable to override the default asset path")) ] + SHorizontalBox::Slot() .FillWidth(1) .HAlign(HAlign_Fill) [ PropertyHandle_TargetLayerDirectoryPath->CreatePropertyNameWidget(LOCTEXT("TargetLayerAssetPath", "Default Layer Asset Path"), LOCTEXT("TargetLayerAssetPath_ToolTip", "Asset folder where Landscape Layer Info assets will be searched when auto-populating landscape target layers")) ] ] .ValueContent() .HAlign(HAlign_Fill) .VAlign(VAlign_Center) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .FillWidth(1) .VAlign(VAlign_Center) [ SNew(SBox) // This path is edited via a SEditableTextBox (rather than using CreatePropertyValueWidget) so we have to specify a tooltip in order to display the full path if // the text box is to small to display the entire thing .ToolTipText_Static(&FLandscapeEditorStructCustomization_FTargetLayerAssetPath::GetTargetLayerAssetFilePath) [ SNew(SEditableTextBox) .Font(IDetailLayoutBuilder::GetDetailFont()) .Text_Static(&FLandscapeEditorStructCustomization_FTargetLayerAssetPath::GetTargetLayerAssetFilePath) .HintText(LOCTEXT("TargetLayerAssetPath_Hint", "(Specify a default path)")) .IsEnabled_Static(&FLandscapeEditorStructCustomization_FTargetLayerAssetPath::IsUseTargetLayerAssetPathEnabled) .IsReadOnly(true) ] ] + SHorizontalBox::Slot() .HAlign(HAlign_Right) .VAlign(VAlign_Center) .AutoWidth() [ SNew(SSimpleButton) .OnClicked_Static(&FLandscapeEditorStructCustomization_FTargetLayerAssetPath::OnSetTargetLayerAssetFilePath) .IsEnabled_Static(&FLandscapeEditorStructCustomization_FTargetLayerAssetPath::IsUseTargetLayerAssetPathEnabled) .Icon(FAppStyle::Get().GetBrush("Icons.FolderOpen")) ] ]
```

<a id="sym-1050575"></a>

## FLandscapeEditorStructCustomization_FTargetLayerAssetPath::CustomizeChildren

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_TargetLayers.cpp, строка 126 · function

```
void FLandscapeEditorStructCustomization_FTargetLayerAssetPath::CustomizeChildren(TSharedRef<IPropertyHandle> StructPropertyHandle,class IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 126–131

```
129 Объявляет — const TSharedRef<IPropertyHandle> PropertyHandle_TargetLayerFilePath = StructPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FLandscapeTargetLayerAssetFilePath, DirectoryPath)).ToSharedRef();
130 Вызывает PropertyHandle_TargetLayerFilePath->MarkHiddenByCustomization()
```

<a id="sym-1050576"></a>

## FLandscapeEditorStructCustomization_FTargetLayerAssetPath::GetTargetLayerAssetFilePath

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_TargetLayers.cpp, строка 133 · function

```
FText FLandscapeEditorStructCustomization_FTargetLayerAssetPath::GetTargetLayerAssetFilePath()
```

AST · строки 133–142

```
135 Объявляет — const FEdModeLandscape* LandscapeEdMode = GetEditorMode();
136 Если (LandscapeEdMode && LandscapeEdMode->UISettings)
138   Возвращает FText::FromString(LandscapeEdMode->GetTargetLayerAssetPackagePath(/* bIsEmptyPathValid */true))
141 Возвращает FText()
```

<a id="sym-1050577"></a>

## FLandscapeEditorStructCustomization_FTargetLayerAssetPath::OnSetTargetLayerAssetFilePath

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_TargetLayers.cpp, строка 144 · function

```
FReply FLandscapeEditorStructCustomization_FTargetLayerAssetPath::OnSetTargetLayerAssetFilePath()
```

AST · строки 144–165

```
146 Объявляет — const FEdModeLandscape* LandscapeEdMode = GetEditorMode();
147 Если ((LandscapeEdMode == nullptr) || (LandscapeEdMode->UISettings == nullptr))
149   Возвращает FReply::Unhandled()
152 Объявляет — FString DialogPath = LandscapeEdMode->GetTargetLayerAssetPackagePath(/*bIsEmptyPathValid = */false);
154 Объявляет — const TSharedRef<SDlgPickPath> NewPathDlg = SNew(SDlgPickPath) .Title(LOCTEXT("TargetLayerAssetFilePath_Dlg", "Set Target Layer Asset File Path")) .DefaultPath(FText::FromString(DialogPath));
159 Если (NewPathDlg->ShowModal() != EAppReturnType::Cancel)
161   Записывает в LandscapeEdMode->UISettings->TargetLayerAssetFilePath.DirectoryPath.Path значение NewPathDlg->GetPath().ToString()
164 Возвращает FReply::Handled()
```

<a id="sym-1050578"></a>

## FLandscapeEditorStructCustomization_FTargetLayerAssetPath::IsUseTargetLayerAssetPathEnabled

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_TargetLayers.cpp, строка 167 · function

```
bool FLandscapeEditorStructCustomization_FTargetLayerAssetPath::IsUseTargetLayerAssetPathEnabled()
```

AST · строки 167–176

```
169 Объявляет — const FEdModeLandscape* LandscapeEdMode = GetEditorMode();
170 Если (LandscapeEdMode && LandscapeEdMode->UISettings)
172   Возвращает LandscapeEdMode->UISettings->TargetLayerAssetFilePath.bUseAssetDirectoryPath
175 Возвращает false
```

<a id="sym-1050579"></a>

## FLandscapeEditorStructCustomization_FTargetLayerAssetPath::GetUseTargetLayerAssetPathCheckState

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_TargetLayers.cpp, строка 178 · function

```
ECheckBoxState FLandscapeEditorStructCustomization_FTargetLayerAssetPath::GetUseTargetLayerAssetPathCheckState()
```

AST · строки 178–181

```
180 Возвращает IsUseTargetLayerAssetPathEnabled() ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-1050580"></a>

## FLandscapeEditorStructCustomization_FTargetLayerAssetPath::OnUseTargetLayerAssetPathCheckStateChanged

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_TargetLayers.cpp, строка 183 · function

```
void FLandscapeEditorStructCustomization_FTargetLayerAssetPath::OnUseTargetLayerAssetPathCheckStateChanged(ECheckBoxState NewCheckedState)
```

AST · строки 183–193

```
185 Объявляет — const FEdModeLandscape* LandscapeEdMode = GetEditorMode();
186 Если (LandscapeEdMode && LandscapeEdMode->UISettings)
188   Если (NewCheckedState != ECheckBoxState::Undetermined)
190     Записывает в LandscapeEdMode->UISettings->TargetLayerAssetFilePath.bUseAssetDirectoryPath значение (NewCheckedState == ECheckBoxState::Checked)
```

<a id="sym-1050581"></a>

## FLandscapeEditorDetailCustomization_TargetLayers::MakeInstance

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_TargetLayers.cpp, строка 197 · function

```
TSharedRef<IDetailCustomization> FLandscapeEditorDetailCustomization_TargetLayers::MakeInstance()
```

Возвращает результат MakeShareable с аргументами new FLandscapeEditorDetailCustomization_TargetLayers. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 197–200

```
199 Возвращает MakeShareable(new FLandscapeEditorDetailCustomization_TargetLayers)
```

<a id="sym-1050582"></a>

## FLandscapeEditorDetailCustomization_TargetLayers::CustomizeDetails

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_TargetLayers.cpp, строка 203 · function

```
BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION void FLandscapeEditorDetailCustomization_TargetLayers::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 203–283

```
205 Объявляет — TSharedRef<IPropertyHandle> PropertyHandle_PaintingRestriction = DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(ULandscapeEditorObject, PaintingRestriction));
206 Объявляет — TSharedRef<IPropertyHandle> PropertyHandle_WeightBlendedTargetLayerPaintMode = DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(ULandscapeEditorObject, WeightBlendedTargetLayerPaintMode));
208 Объявляет — TSharedRef<IPropertyHandle> PropertyHandle_TargetLayerAssetFilePath = DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(ULandscapeEditorObject, TargetLayerAssetFilePath));
209 Объявляет — TSharedRef<IPropertyHandle> PropertyHandle_TargetDisplayOrder = DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(ULandscapeEditorObject, TargetDisplayOrder));
210 Вызывает PropertyHandle_TargetDisplayOrder->MarkHiddenByCustomization()
211 Объявляет — TSharedRef<IPropertyHandle> PropertyHandle_TargetDisplayOrderIsAscendingPropertyHandle = DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(ULandscapeEditorObject, bTargetDisplayOrdersAscending));
212 Вызывает PropertyHandle_TargetDisplayOrderIsAscendingPropertyHandle->MarkHiddenByCustomization()
214 Объявляет — TSharedRef<IPropertyHandle> PropertyHandle_TargetShowUnusedLayers = DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(ULandscapeEditorObject, ShowUnusedLayers));
215 Вызывает PropertyHandle_TargetShowUnusedLayers->MarkHiddenByCustomization()
217 Если (!ShouldShowTargetLayers())
219   Вызывает PropertyHandle_PaintingRestriction->MarkHiddenByCustomization()
220   Вызывает PropertyHandle_WeightBlendedTargetLayerPaintMode->MarkHiddenByCustomization()
221   Вызывает PropertyHandle_TargetLayerAssetFilePath->MarkHiddenByCustomization()
222   Завершает вызов без значения
225 Объявляет — IDetailCategoryBuilder& TargetsCategory = DetailBuilder.EditCategory("Target Layers");
226 Объявляет — FEdModeLandscape* LandscapeEdMode = GetEditorMode();
227 Вызывает check(LandscapeEdMode)
229 Вызывает TargetsCategory.AddProperty(PropertyHandle_PaintingRestriction) .Visibility(TAttribute<EVisibility>::CreateStatic(&FLandscapeEditorDetailCustomization_TargetLayers::GetPaintingRestrictionVisibility))
232 Вызывает TargetsCategory.AddProperty(PropertyHandle_WeightBlendedTargetLayerPaintMode) .Visibility(TAttribute<EVisibility>::CreateStatic(&FLandscapeEditorDetailCustomization_TargetLayers::GetWeightBlendedTargetLayerPaintModeVisibility))
235 Вызывает TargetsCategory.AddProperty(PropertyHandle_TargetLayerAssetFilePath)
237 Операция — TargetsCategory.AddCustomRow(FText()) .Visibility(TAttribute<EVisibility>::CreateStatic(&FLandscapeEditorDetailCustomization_TargetLayers::GetVisibilityMaskTipVisibility)) [ SNew(SMultiLineEditableTextBox) .IsReadOnly(true) .Font(DetailBuilder.GetDetailFontBold()) .BackgroundColor(FAppStyle::GetColor("ErrorReporting.WarningBackgroundColor")) .Text(LOCTEXT("Visibility_Tip", "Note: There are some areas where visibility painting is disabled because Component/Proxy don't have a \"Landscape Visibility Mask\" node in their material.")) .AutoWrapText(true) ]
248 Вызывает TargetsCategory.AddCustomBuilder(MakeShareable(new FLandscapeEditorCustomNodeBuilder_TargetLayers(DetailBuilder.GetThumbnailPool().ToSharedRef(), PropertyHandle_TargetDisplayOrder, PropertyHandle_TargetDisplayOrderIsAscendingPropertyHandle, PropertyHandle_TargetShowUnusedLayers)))
251 Операция — TargetsCategory.AddCustomRow(FText()) .Visibility(TAttribute<EVisibility>::CreateStatic(&FLandscapeEditorDetailCustomization_TargetLayers::GetPopulateTargetLayersInfoTipVisibility)) [ SNew(SMultiLineEditableTextBox) .IsReadOnly(true) .Font(DetailBuilder.GetDetailFontBold()) .BackgroundColor(FAppStyle::GetColor("InfoReporting.BackgroundColor")) .Text(LOCTEXT("PopulateTargetLayers_Tip", "There are currently no target layers assigned to this landscape. Use the buttons above to add new ones or populate them from the material(s) currently assigned to the landscape")) .AutoWrapText(true) ]
262 Операция — TargetsCategory.AddCustomRow(FText()) .Visibility(TAttribute<EVisibility>::CreateStatic(&FLandscapeEditorDetailCustomization_TargetLayers::GetTargetLayersInvalidInfoAssetTipVisibility)) [ SNew(SMultiLineEditableTextBox) .IsReadOnly(true) .Font(DetailBuilder.GetDetailFontBold()) .BackgroundColor(FAppStyle::GetColor("ErrorReporting.WarningBackgroundColor")) .Text(LOCTEXT("InvalidTargetLayers_Tip", "There are target layers with no layer info asset assigned. Create a new asset, select an existing, or use the Auto-Fill button above to quickly set assets for all layers")) .AutoWrapText(true) ]
273 Операция — TargetsCategory.AddCustomRow(FText()) .Visibility(TAttribute<EVisibility>::CreateStatic(&FLandscapeEditorDetailCustomization_TargetLayers::GetFilteredTargetLayersListInfoTipVisibility)) [ SNew(SMultiLineEditableTextBox) .IsReadOnly(true) .Font(DetailBuilder.GetDetailFontBold()) .BackgroundColor(FAppStyle::GetColor("InfoReporting.BackgroundColor")) .Text(LOCTEXT("FilteredTargetLayers_Tip", "All target layers assigned to this landscape are currently filtered. Use the buttons and/or the filter above to un-hide them.")) .AutoWrapText(true) ]
```

<a id="sym-1050583"></a>

## FLandscapeEditorDetailCustomization_TargetLayers::ShouldShowTargetLayers

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_TargetLayers.cpp, строка 286 · function

```
END_SLATE_FUNCTION_BUILD_OPTIMIZATION bool FLandscapeEditorDetailCustomization_TargetLayers::ShouldShowTargetLayers()
```

AST · строки 286–303

```
288 Объявляет — FEdModeLandscape* LandscapeEdMode = GetEditorMode();
289 Если (LandscapeEdMode && LandscapeEdMode->CurrentToolMode && LandscapeEdMode->CurrentTool)
291   Объявляет — const FName CurrentToolName = LandscapeEdMode->CurrentTool->GetToolName();
294   Если (LandscapeEdMode->CurrentToolMode->SupportedTargetTypes != ELandscapeToolTargetTypeFlags::None && CurrentToolName != TEXT("BlueprintBrush") && CurrentToolName != TEXT("Mask"))
298     Возвращает true
302 Возвращает false
```

<a id="sym-1050584"></a>

## FLandscapeEditorDetailCustomization_TargetLayers::GetPaintingRestrictionVisibility

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_TargetLayers.cpp, строка 305 · function

```
EVisibility FLandscapeEditorDetailCustomization_TargetLayers::GetPaintingRestrictionVisibility()
```

AST · строки 305–323

```
307 Объявляет — FEdModeLandscape* LandscapeEdMode = GetEditorMode();
309 Если (LandscapeEdMode && LandscapeEdMode->CurrentTool)
311   Объявляет — const FName CurrentToolName = LandscapeEdMode->CurrentTool->GetToolName();
314   Если ((LandscapeEdMode->CurrentToolTarget.TargetType == ELandscapeToolTargetType::Weightmap && CurrentToolName != TEXT("BlueprintBrush")) || (LandscapeEdMode->CurrentToolTarget.TargetType == ELandscapeToolTargetType::Invalid) || (LandscapeEdMode->CurrentToolTarget.TargetType == ELandscapeToolTargetType::Visibility))
318     Возвращает EVisibility::Visible
322 Возвращает EVisibility::Collapsed
```

<a id="sym-1050585"></a>

## FLandscapeEditorDetailCustomization_TargetLayers::GetWeightBlendedTargetLayerPaintModeVisibility

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_TargetLayers.cpp, строка 325 · function

```
EVisibility FLandscapeEditorDetailCustomization_TargetLayers::GetWeightBlendedTargetLayerPaintModeVisibility()
```

AST · строки 325–342

```
327 Объявляет — FEdModeLandscape* LandscapeEdMode = GetEditorMode();
329 Если (LandscapeEdMode && LandscapeEdMode->CurrentTool)
331   Объявляет — const FName CurrentToolName = LandscapeEdMode->CurrentTool->GetToolName();
334   Если ((LandscapeEdMode->CurrentToolTarget.TargetType == ELandscapeToolTargetType::Weightmap && CurrentToolName != TEXT("BlueprintBrush")) || (LandscapeEdMode->CurrentToolTarget.TargetType == ELandscapeToolTargetType::Invalid))
337     Возвращает EVisibility::Visible
341 Возвращает EVisibility::Collapsed
```

<a id="sym-1050586"></a>

## FLandscapeEditorDetailCustomization_TargetLayers::GetVisibilityMaskTipVisibility

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_TargetLayers.cpp, строка 344 · function

```
EVisibility FLandscapeEditorDetailCustomization_TargetLayers::GetVisibilityMaskTipVisibility()
```

AST · строки 344–362

```
346 Если (FEdModeLandscape* LandscapeEdMode = GetEditorMode(); (LandscapeEdMode != nullptr) && LandscapeEdMode->CurrentToolTarget.LandscapeInfo.IsValid())
348   Если (LandscapeEdMode->CurrentToolTarget.TargetType == ELandscapeToolTargetType::Visibility)
350     Объявляет — ULandscapeInfo* LandscapeInfo = LandscapeEdMode->CurrentToolTarget.LandscapeInfo.Get();
351     Объявляет — bool bHasValidHoleMaterial = true;
352     Вызывает LandscapeInfo->ForAllLandscapeComponents([&](ULandscapeComponent* LandscapeComponent) { bHasValidHoleMaterial &= LandscapeComponent->IsLandscapeHoleMaterialValid(); })
357     Возвращает bHasValidHoleMaterial ? EVisibility::Collapsed : EVisibility::Visible
361 Возвращает EVisibility::Collapsed
```

<a id="sym-1050587"></a>

## FLandscapeEditorDetailCustomization_TargetLayers::GetVisibilityMaskTipVisibility::__anonaf73928b0102

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_TargetLayers.cpp, строка 353 · function

```
FLandscapeEditorDetailCustomization_TargetLayers::GetVisibilityMaskTipVisibility::__anonaf73928b0102(ULandscapeComponent* LandscapeComponent)
```

Лямбда AST · строки 353–355

```
352 Захват лямбды — [&]
354 Обновляет bHasValidHoleMaterial операцией &= с LandscapeComponent->IsLandscapeHoleMaterialValid()
```

<a id="sym-1050588"></a>

## FLandscapeEditorDetailCustomization_TargetLayers::GetPopulateTargetLayersInfoTipVisibility

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_TargetLayers.cpp, строка 364 · function

```
EVisibility FLandscapeEditorDetailCustomization_TargetLayers::GetPopulateTargetLayersInfoTipVisibility()
```

AST · строки 364–380

```
366 Если (FEdModeLandscape* LandscapeEdMode = GetEditorMode(); (LandscapeEdMode != nullptr) && LandscapeEdMode->CurrentToolTarget.LandscapeInfo.IsValid())
368   Если ((LandscapeEdMode->CurrentToolTarget.TargetType == ELandscapeToolTargetType::Weightmap) || (LandscapeEdMode->CurrentToolTarget.TargetType == ELandscapeToolTargetType::Invalid))
371     Объявляет — ULandscapeInfo* LandscapeInfo = LandscapeEdMode->CurrentToolTarget.LandscapeInfo.Get();
373     Объявляет — const bool bIsVisibilityOnlyLayer = LandscapeInfo->Layers.Num() == 1 && LandscapeInfo->Layers[0].LayerInfoObj == ALandscapeProxy::VisibilityLayer;
375     Возвращает LandscapeInfo->Layers.IsEmpty() || bIsVisibilityOnlyLayer ? EVisibility::Visible : EVisibility::Collapsed
379 Возвращает EVisibility::Collapsed
```

<a id="sym-1050589"></a>

## FLandscapeEditorDetailCustomization_TargetLayers::GetTargetLayersInvalidInfoAssetTipVisibility

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_TargetLayers.cpp, строка 382 · function

```
EVisibility FLandscapeEditorDetailCustomization_TargetLayers::GetTargetLayersInvalidInfoAssetTipVisibility()
```

AST · строки 382–411

```
384 Если (FEdModeLandscape* LandscapeEdMode = GetEditorMode(); (LandscapeEdMode != nullptr) && LandscapeEdMode->CurrentToolTarget.LandscapeInfo.IsValid())
386   Если ((LandscapeEdMode->CurrentToolTarget.TargetType == ELandscapeToolTargetType::Weightmap) || (LandscapeEdMode->CurrentToolTarget.TargetType == ELandscapeToolTargetType::Invalid))
389     Объявляет — ULandscapeInfo* LandscapeInfo = LandscapeEdMode->CurrentToolTarget.LandscapeInfo.Get();
391     Объявляет — const bool bIsVisibilityOnlyLayer = LandscapeInfo->Layers.Num() == 1 && LandscapeInfo->Layers[0].LayerInfoObj == ALandscapeProxy::VisibilityLayer;
394     Если (LandscapeInfo->Layers.IsEmpty() || bIsVisibilityOnlyLayer)
396       Возвращает EVisibility::Collapsed
400     Перебор — for (FLandscapeInfoLayerSettings& Layer : LandscapeInfo->Layers)
402       Если (Layer.LayerInfoObj == nullptr)
404         Возвращает EVisibility::Visible
410 Возвращает EVisibility::Collapsed
```

<a id="sym-1050590"></a>

## FLandscapeEditorDetailCustomization_TargetLayers::GetFilteredTargetLayersListInfoTipVisibility

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_TargetLayers.cpp, строка 413 · function

```
EVisibility FLandscapeEditorDetailCustomization_TargetLayers::GetFilteredTargetLayersListInfoTipVisibility()
```

AST · строки 413–429

```
415 Если (FEdModeLandscape* LandscapeEdMode = GetEditorMode(); (LandscapeEdMode != nullptr) && LandscapeEdMode->CurrentToolTarget.LandscapeInfo.IsValid())
417   Если ((LandscapeEdMode->CurrentToolTarget.TargetType == ELandscapeToolTargetType::Weightmap) || (LandscapeEdMode->CurrentToolTarget.TargetType == ELandscapeToolTargetType::Invalid))
420     Объявляет — const TArray<TSharedRef<FLandscapeTargetListInfo>>& TargetList = LandscapeEdMode->GetTargetList();
422     Объявляет — const bool bHasTargetLayers = TargetList.Num() > LandscapeEdMode->GetTargetLayerStartingIndex();
423     Объявляет — const TArray<TSharedRef<FLandscapeTargetListInfo>> TargetDisplayList = FLandscapeEditorCustomNodeBuilder_TargetLayers::PrepareTargetLayerList(/*bInSort =*/ false, /*bInFilter = */true);
424     Возвращает (bHasTargetLayers && TargetDisplayList.IsEmpty()) ? EVisibility::Visible : EVisibility::Collapsed
428 Возвращает EVisibility::Collapsed
```

<a id="sym-1050591"></a>

## FLandscapeEditorCustomNodeBuilder_TargetLayers::GetEditorMode

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_TargetLayers.cpp, строка 434 · function

```
FEdModeLandscape * FLandscapeEditorCustomNodeBuilder_TargetLayers::GetEditorMode()
```

AST · строки 434–437

```
436 Возвращает (FEdModeLandscape*)GLevelEditorModeTools().GetActiveMode(FBuiltinEditorModes::EM_Landscape)
```

<a id="sym-1050592"></a>

## FLandscapeEditorCustomNodeBuilder_TargetLayers::FLandscapeEditorCustomNodeBuilder_TargetLayers

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_TargetLayers.cpp, строка 439 · function

```
FLandscapeEditorCustomNodeBuilder_TargetLayers::FLandscapeEditorCustomNodeBuilder_TargetLayers(TSharedRef<FAssetThumbnailPool> InThumbnailPool,TSharedRef<IPropertyHandle> InTargetDisplayOrderPropertyHandle,TSharedRef<IPropertyHandle> InTargetDisplayOrderIsAscendingPropertyHandle,TSharedRef<IPropertyHandle> InTargetShowUnusedLayersPropertyHandle)
```

AST · строки 439–446

```
441 Инициализирует — : ThumbnailPool(InThumbnailPool) , TargetDisplayOrderPropertyHandle(InTargetDisplayOrderPropertyHandle) , TargetDisplayOrderIsAscendingPropertyHandle(InTargetDisplayOrderIsAscendingPropertyHandle) , TargetShowUnusedLayersPropertyHandle(InTargetShowUnusedLayersPropertyHandle)
445 Пустое тело функции.
```

<a id="sym-1050593"></a>

## FLandscapeEditorCustomNodeBuilder_TargetLayers::~FLandscapeEditorCustomNodeBuilder_TargetLayers

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_TargetLayers.cpp, строка 448 · function

```
FLandscapeEditorCustomNodeBuilder_TargetLayers::~FLandscapeEditorCustomNodeBuilder_TargetLayers()
```

Передаёт управление FEdModeLandscape::TargetsListUpdated.RemoveAll с аргументами this. Сам вызов записан как отдельная инструкция.

AST · строки 448–451

```
450 Вызывает FEdModeLandscape::TargetsListUpdated.RemoveAll(this)
```

<a id="sym-1050594"></a>

## FLandscapeEditorCustomNodeBuilder_TargetLayers::SetOnRebuildChildren

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_TargetLayers.cpp, строка 453 · function

```
void FLandscapeEditorCustomNodeBuilder_TargetLayers::SetOnRebuildChildren(FSimpleDelegate InOnRegenerateChildren)
```

AST · строки 453–460

```
455 Вызывает FEdModeLandscape::TargetsListUpdated.RemoveAll(this)
456 Если (InOnRegenerateChildren.IsBound())
458   Вызывает FEdModeLandscape::TargetsListUpdated.Add(InOnRegenerateChildren)
```

<a id="sym-1050595"></a>

## FLandscapeEditorCustomNodeBuilder_TargetLayers::GenerateHeaderRowContent

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_TargetLayers.cpp, строка 462 · function

```
void FLandscapeEditorCustomNodeBuilder_TargetLayers::GenerateHeaderRowContent(FDetailWidgetRow & NodeRow)
```

AST · строки 462–533

```
464 Объявляет — FEdModeLandscape* LandscapeEdMode = GetEditorMode();
466 Если ((LandscapeEdMode == nullptr) || (LandscapeEdMode->CurrentToolMode == nullptr))
468   Завершает вызов без значения
471 Операция — NodeRow.NameWidget [ SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFont()) .Text(LOCTEXT("LayersLabel", "Layers")) ]
478 Если (EnumHasAllFlags(LandscapeEdMode->CurrentToolMode->SupportedTargetTypes, ELandscapeToolTargetTypeFlags::Weightmap))
480   Операция — NodeRow.ValueWidget [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .FillWidth(1) // Fill the entire width if possible .VAlign(VAlign_Center) [ SNew(STextBlock) .MinDesiredWidth(125.f) .Text(this, &FLandscapeEditorCustomNodeBuilder_TargetLayers::GetNumWeightmapTargetLayersText) ] + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(4.0f, 1.0f, 0.0f, 1.0f) [ PropertyCustomizationHelpers::MakeAddButton(FSimpleDelegate::CreateRaw(this, &FLandscapeEditorCustomNodeBuilder_TargetLayers::HandleCreateLayer), NSLOCTEXT("Landscape", "CreateLayer", "Create Layer")) ] + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(4.0f, 1.0f, 0.0f, 1.0f) [ SNew(SButton) .ButtonStyle( FAppStyle::Get(), "SimpleButton" ) .ToolTipText_Lambda([this]() { return HasUnassignedTargetLayers() ? LOCTEXT("TargetLayerCreateFromMaterialsToolTip", "Create Layers From Assigned Materials") : LOCTEXT("TargetLayerCreateFromMaterialsDisabledToolTip", "All Material Layers Created"); }) .OnClicked(this, &FLandscapeEditorCustomNodeBuilder_TargetLayers::HandleCreateLayersFromMaterials) .IsEnabled(this, &FLandscapeEditorCustomNodeBuilder_TargetLayers::HasUnassignedTargetLayers) [ SNew(SImage) .Image(FAppStyle::GetBrush("LandscapeEditor.Layer.Sync")) ] ] + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(4.0f, 1.0f, 0.0f, 1.0f) [ SNew(SButton) .ButtonStyle(FAppStyle::Get(), "SimpleButton") .ToolTipText(LOCTEXT("TargetLayerAutoFillLayers", "Auto-Fill Target Layer Assets")) .OnClicked(this, &FLandscapeEditorCustomNodeBuilder_TargetLayers::ShowAutoFillTargetLayerDialog) .IsEnabled(this, &FLandscapeEditorCustomNodeBuilder_TargetLayers::HasWeightmapTargetLayers) [ SNew(SImage) .Image(FAppStyle::GetBrush("LandscapeEditor.Layer.AutoFill")) ] ] ]
```

<a id="sym-1050596"></a>

## FLandscapeEditorCustomNodeBuilder_TargetLayers::GenerateHeaderRowContent::__anonaf73928b0202

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_TargetLayers.cpp, строка 507 · function

```
FLandscapeEditorCustomNodeBuilder_TargetLayers::GenerateHeaderRowContent::__anonaf73928b0202()
```

Лямбда AST · строки 507–507

```
507 Захват лямбды — [this]
507 Возвращает HasUnassignedTargetLayers() ? LOCTEXT("TargetLayerCreateFromMaterialsToolTip", "Create Layers From Assigned Materials") : LOCTEXT("TargetLayerCreateFromMaterialsDisabledToolTip", "All Material Layers Created")
```

<a id="sym-1050597"></a>

## FLandscapeEditorCustomNodeBuilder_TargetLayers::GetNumWeightmapTargetLayersText

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_TargetLayers.cpp, строка 535 · function

```
FText FLandscapeEditorCustomNodeBuilder_TargetLayers::GetNumWeightmapTargetLayersText() const
```

AST · строки 535–545

```
537 Объявляет — FEdModeLandscape* LandscapeEdMode = GetEditorMode();
538 Объявляет — ALandscape* Landscape = LandscapeEdMode ? LandscapeEdMode->GetLandscape() : nullptr;
539 Если (Landscape)
541   Возвращает FText::Format(LOCTEXT("NumTargetLayersText", "{0} Target {0}|plural(one=Layer, other=Layers)"), GetWeightmapTargetLayerCount())
544 Возвращает FText()
```

<a id="sym-1050598"></a>

## FLandscapeEditorCustomNodeBuilder_TargetLayers::GetUnassignedTargetLayersFromMaterial

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_TargetLayers.cpp, строка 547 · function

```
const TArray<const TSharedRef<FLandscapeTargetListInfo>> FLandscapeEditorCustomNodeBuilder_TargetLayers::GetUnassignedTargetLayersFromMaterial() const
```

AST · строки 547–580

```
549 Объявляет — TArray<const TSharedRef<FLandscapeTargetListInfo>> TargetLayerList;
551 Если (const FEdModeLandscape* LandscapeEdMode = GetEditorMode(); (LandscapeEdMode != nullptr) && LandscapeEdMode->CurrentToolTarget.LandscapeInfo.IsValid())
553   Объявляет — TWeakObjectPtr<ALandscape> LandscapeActor = LandscapeEdMode->CurrentToolTarget.LandscapeInfo->LandscapeActor;
555   Если (!LandscapeActor.Get())
557     Возвращает TargetLayerList
560   Объявляет — TSet<FName> LayerNames;
561   Вызывает LandscapeActor->GetLandscapeInfo()->ForEachLandscapeProxy([&LayerNames](ALandscapeProxy* Proxy) { LayerNames.Append(Proxy->RetrieveTargetLayerNamesFromMaterials(/*bIncludeVisibilityLayer =*/false)); return true; })
567   Перебор — for (const FName& LayerName : LayerNames)
569     Если (!LandscapeActor->GetTargetLayers().Find(LayerName))
571       Объявляет — const FLandscapeInfoLayerSettings LayerSettings = FLandscapeInfoLayerSettings(LayerName, LandscapeActor.Get());
572       Объявляет — const TSharedRef<FLandscapeTargetListInfo> Target = MakeShareable(new FLandscapeTargetListInfo(FText::FromName(LayerName), ELandscapeToolTargetType::Weightmap, LayerSettings, LandscapeEdMode->GetSelectedEditLayerIndex(), /* bIsLayerReferencedByMaterial=*/ true));
574       Вызывает TargetLayerList.Add(Target)
579 Возвращает TargetLayerList
```

<a id="sym-1050599"></a>

## FLandscapeEditorCustomNodeBuilder_TargetLayers::GetUnassignedTargetLayersFromMaterial::__anonaf73928b0302

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_TargetLayers.cpp, строка 562 · function

```
FLandscapeEditorCustomNodeBuilder_TargetLayers::GetUnassignedTargetLayersFromMaterial::__anonaf73928b0302(ALandscapeProxy* Proxy)
```

Лямбда AST · строки 562–565

```
561 Захват лямбды — [&LayerNames]
563 Вызывает LayerNames.Append(Proxy->RetrieveTargetLayerNamesFromMaterials(/*bIncludeVisibilityLayer =*/false))
564 Возвращает true
```

<a id="sym-1050600"></a>

## FLandscapeEditorCustomNodeBuilder_TargetLayers::HasUnassignedTargetLayers

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_TargetLayers.cpp, строка 582 · function

```
bool FLandscapeEditorCustomNodeBuilder_TargetLayers::HasUnassignedTargetLayers() const
```

AST · строки 582–585

```
584 Возвращает !GetUnassignedTargetLayersFromMaterial().IsEmpty()
```

<a id="sym-1050601"></a>

## FLandscapeEditorCustomNodeBuilder_TargetLayers::HandleCreateLayersFromMaterials

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_TargetLayers.cpp, строка 587 · function

```
FReply FLandscapeEditorCustomNodeBuilder_TargetLayers::HandleCreateLayersFromMaterials() const
```

AST · строки 587–619

```
589 Объявляет — FScopedTransaction Transaction(LOCTEXT("LandscapeTargetLayer_CreateFromMaterials", "Create Target Layers from Assigned materials"));
591 Если (FEdModeLandscape* LandscapeEdMode = GetEditorMode(); (LandscapeEdMode != nullptr) && LandscapeEdMode->CurrentToolTarget.LandscapeInfo.IsValid())
593   Объявляет — TWeakObjectPtr<ALandscape> LandscapeActor = LandscapeEdMode->CurrentToolTarget.LandscapeInfo->LandscapeActor;
595   Если (!LandscapeActor.Get())
597     Возвращает FReply::Handled()
600   Объявляет — const TArray<const TSharedRef<FLandscapeTargetListInfo>> TargetLayerList = GetUnassignedTargetLayersFromMaterial();
602   Если (!TargetLayerList.IsEmpty())
604     Перебор — for (const TSharedRef<FLandscapeTargetListInfo>& TargetLayer : TargetLayerList)
607       Если (!LandscapeActor->GetTargetLayers().Find(TargetLayer->GetLayerName()))
609         Вызывает LandscapeActor->AddTargetLayer(TargetLayer->GetLayerName(), FLandscapeTargetLayerSettings(TargetLayer->LayerInfoObj.Get()))
613     Вызывает LandscapeEdMode->GetLandscape()->GetLandscapeInfo()->UpdateLayerInfoMap()
614     Вызывает LandscapeEdMode->UpdateTargetList()
618 Возвращает FReply::Handled()
```

<a id="sym-1050602"></a>

## FLandscapeEditorCustomNodeBuilder_TargetLayers::ShowAutoFillTargetLayerDialog

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_TargetLayers.cpp, строка 622 · function

```
FReply FLandscapeEditorCustomNodeBuilder_TargetLayers::ShowAutoFillTargetLayerDialog() const
```

AST · строки 622–692

```
624 Объявляет — const FEdModeLandscape* LandscapeEdMode = GetEditorMode();
625 Вызывает check(LandscapeEdMode)
627 Объявляет — bool bIsCreateNewTargetLayersChecked = false;
629 Объявляет — const TSharedPtr<SCustomDialog> DialogWindow = SNew(SCustomDialog) .Title(LOCTEXT("TargetLayerAutoFillLayers", "Auto-Fill Target Layer Assets")) .HAlignButtonBox(HAlign_Center) .Buttons({ SCustomDialog::FButton( LOCTEXT("Unassigned Layers Only", "Unassigned Layers Only"), /*InOnClicked = */FSimpleDelegate::CreateLambda([this, &bIsCreateNewTargetLayersChecked]() { HandleAutoFillTargetLayers(/*bUpdateAllLayers = */false, bIsCreateNewTargetLayersChecked); }), SCustomDialog::EButtonRole::Confirm) .SetPrimary(true), SCustomDialog::FButton( LOCTEXT("All Layers", "All Layers"), /*InOnClicked = */FSimpleDelegate::CreateLambda([this, &bIsCreateNewTargetLayersChecked]() { HandleAutoFillTargetLayers(/*bUpdateAllLayers = */true, bIsCreateNewTargetLayersChecked); })), SCustomDialog::FButton(LOCTEXT("Cancel", "Cancel"), /*InOnClicked = */FSimpleDelegate(), SCustomDialog::EButtonRole::Cancel) }) .ContentAreaPadding(10.0f) .Content() [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() [ SNew(STextBlock) .WrapTextAt(512.0f) .Text(FText::Format(LOCTEXT("TargetLayerAutoFillDialog", "This operation will assign the layer info assets found within the default asset folder {0} to the landscape's target layers."), FText::FromString(LandscapeEdMode->GetTargetLayerAssetPackagePath()))) ] + SVerticalBox::Slot() .AutoHeight() .Padding(0, 10.0f, 0, 0) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() [ SNew(SCheckBox) .IsChecked_Lambda([&bIsCreateNewTargetLayersChecked]() { return bIsCreateNewTargetLayersChecked ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; }) .OnCheckStateChanged_Lambda([&bIsCreateNewTargetLayersChecked](ECheckBoxState InState) { bIsCreateNewTargetLayersChecked = (InState == ECheckBoxState::Checked); }) ] + SHorizontalBox::Slot() .AutoWidth() [ SNew(STextBlock) .Text(LOCTEXT("TargetLayerAutoFillDialog_CreateNew", "Create new assets in the default folder if none are found.")) ] ] + SVerticalBox::Slot() .AutoHeight() .Padding(0, 20.0f, 0, 0) // Create spacing between details and prompt [ SNew(STextBlock) .Text(LOCTEXT("TargetLayerAutoFillDialog_Prompt", "Please specify which target layers should be set.")) ] ];
689 Вызывает DialogWindow->ShowModal()
691 Возвращает FReply::Handled()
```

<a id="sym-1050603"></a>

## FLandscapeEditorCustomNodeBuilder_TargetLayers::ShowAutoFillTargetLayerDialog::__anonaf73928b0402

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_TargetLayers.cpp, строка 636 · function

```
FLandscapeEditorCustomNodeBuilder_TargetLayers::ShowAutoFillTargetLayerDialog::__anonaf73928b0402()
```

Лямбда AST · строки 636–638

```
635 Захват лямбды — [this, &bIsCreateNewTargetLayersChecked]
637 Вызывает HandleAutoFillTargetLayers(/*bUpdateAllLayers = */false, bIsCreateNewTargetLayersChecked)
```

<a id="sym-1050604"></a>

## FLandscapeEditorCustomNodeBuilder_TargetLayers::ShowAutoFillTargetLayerDialog::__anonaf73928b0502

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_TargetLayers.cpp, строка 644 · function

```
FLandscapeEditorCustomNodeBuilder_TargetLayers::ShowAutoFillTargetLayerDialog::__anonaf73928b0502()
```

Лямбда AST · строки 644–646

```
643 Захват лямбды — [this, &bIsCreateNewTargetLayersChecked]
645 Вызывает HandleAutoFillTargetLayers(/*bUpdateAllLayers = */true, bIsCreateNewTargetLayersChecked)
```

<a id="sym-1050605"></a>

## FLandscapeEditorCustomNodeBuilder_TargetLayers::ShowAutoFillTargetLayerDialog::__anonaf73928b0602

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_TargetLayers.cpp, строка 670 · function

```
FLandscapeEditorCustomNodeBuilder_TargetLayers::ShowAutoFillTargetLayerDialog::__anonaf73928b0602()
```

Лямбда AST · строки 670–670

```
670 Захват лямбды — [&bIsCreateNewTargetLayersChecked]
670 Возвращает bIsCreateNewTargetLayersChecked ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-1050606"></a>

## FLandscapeEditorCustomNodeBuilder_TargetLayers::ShowAutoFillTargetLayerDialog::__anonaf73928b0702

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_TargetLayers.cpp, строка 671 · function

```
FLandscapeEditorCustomNodeBuilder_TargetLayers::ShowAutoFillTargetLayerDialog::__anonaf73928b0702(ECheckBoxState InState)
```

Лямбда AST · строки 671–671

```
671 Захват лямбды — [&bIsCreateNewTargetLayersChecked]
671 Записывает в bIsCreateNewTargetLayersChecked значение (InState == ECheckBoxState::Checked)
```

<a id="sym-1050607"></a>

## FLandscapeEditorCustomNodeBuilder_TargetLayers::HandleAutoFillTargetLayers

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_TargetLayers.cpp, строка 694 · function

```
FReply FLandscapeEditorCustomNodeBuilder_TargetLayers::HandleAutoFillTargetLayers(const bool bUpdateAllLayers,const bool bCreateNewTargetLayers) const
```

AST · строки 694–727

```
696 Объявляет — FScopedTransaction Transaction(LOCTEXT("LandscapeTargetLayer_AutoFillTargetLayers", "Auto-Fill Target Layer Assets"));
698 Объявляет — const FEdModeLandscape* LandscapeEdMode = GetEditorMode();
699 Если (LandscapeEdMode == nullptr)
701   Возвращает FReply::Handled()
704 Перебор — for (const TSharedRef<FLandscapeTargetListInfo>& TargetInfo : PrepareTargetLayerList(/*bInSort = */true, /*bInFilter = */false))
707   Если (TargetInfo->TargetType == ELandscapeToolTargetType::Weightmap && (!TargetInfo->LayerInfoObj.IsValid() || bUpdateAllLayers))
709     Объявляет — const FString TargetLayerAssetFilePath = LandscapeEdMode->GetTargetLayerAssetPackagePath();
711     Если (const TOptional<FAssetData> AssetData = LandscapeEditorUtils::FindLandscapeTargetLayerInfoAsset(TargetInfo->LayerName, TargetLayerAssetFilePath); AssetData.IsSet())
714       Вызывает OnTargetLayerSetObject(*AssetData, TargetInfo)
716     Иначе
716       Если (bCreateNewTargetLayers)
718         Объявляет — FName FileName;
719         Вызывает UE::Landscape::GetLayerInfoObjectPackageName(TargetInfo->LayerName, TargetLayerAssetFilePath, FileName)
721         Вызывает CreateTargetLayerInfoAsset(TargetInfo, TargetLayerAssetFilePath, FileName.ToString())
726 Возвращает FReply::Handled()
```

<a id="sym-1050608"></a>

## FLandscapeEditorCustomNodeBuilder_TargetLayers::HandleCreateLayer

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_TargetLayers.cpp, строка 729 · function

```
void FLandscapeEditorCustomNodeBuilder_TargetLayers::HandleCreateLayer()
```

AST · строки 729–762

```
731 Если (FEdModeLandscape* LandscapeEdMode = GetEditorMode(); (LandscapeEdMode != nullptr) && LandscapeEdMode->CurrentToolTarget.LandscapeInfo.IsValid())
733   Объявляет — TWeakObjectPtr<ALandscape> Landscape = LandscapeEdMode->CurrentToolTarget.LandscapeInfo->LandscapeActor;
735   Если (!Landscape.Get())
737     Завершает вызов без значения
740   Объявляет — FScopedTransaction Transaction(LOCTEXT("LandscapeTargetLayer_Create", "Create a Target Layer"));
744   Объявляет — const FName& NewTargetLayerName = Landscape->GenerateUniqueTargetLayerName();
745   Вызывает Landscape->AddTargetLayer(NewTargetLayerName, FLandscapeTargetLayerSettings())
747   Вызывает LandscapeEdMode->CurrentToolTarget.LandscapeInfo->UpdateLayerInfoMap()
748   Вызывает LandscapeEdMode->UpdateTargetList()
751   Объявляет — const int32 NewTargetLayerIndex = LandscapeEdMode->GetTargetDisplayOrderList()->Find(NewTargetLayerName);
752   Записывает в LandscapeEdMode->PendingRenameTargetLayerIndex значение NewTargetLayerIndex - LandscapeEdMode->GetTargetLayerStartingIndex()
754   Вызывает LandscapeEdMode->RefreshDetailPanel()
757   Если (LandscapeEdMode->GetTargetList().IsValidIndex(NewTargetLayerIndex))
759     Вызывает OnTargetSelectionChanged(LandscapeEdMode->GetTargetList()[NewTargetLayerIndex])
```

<a id="sym-1050609"></a>

## FLandscapeEditorCustomNodeBuilder_TargetLayers::GetTargetLayerDisplayOrderButtonMenuContent

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_TargetLayers.cpp, строка 764 · function

```
TSharedRef<SWidget> FLandscapeEditorCustomNodeBuilder_TargetLayers::GetTargetLayerDisplayOrderButtonMenuContent()
```

AST · строки 764–855

```
766 Объявляет — FMenuBuilder MenuBuilder(/*bInShouldCloseWindowAfterMenuSelection=*/true, nullptr, nullptr, /*bCloseSelfOnly=*/ true);
768 Вызывает MenuBuilder.BeginSection("TargetLayerSortBy", LOCTEXT("SortByHeading", "Sort By"))
770 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("TargetLayerDisplayOrderDefault", "Default"), LOCTEXT("TargetLayerDisplayOrderDefaultToolTip", "Sort using order defined in the material."), FSlateIcon(), FUIAction( FExecuteAction::CreateSP(this, &FLandscapeEditorCustomNodeBuilder_TargetLayers::SetSelectedDisplayOrder, ELandscapeLayerDisplayMode::Default), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &FLandscapeEditorCustomNodeBuilder_TargetLayers::IsSelectedDisplayOrder, ELandscapeLayerDisplayMode::Default) ), NAME_None, EUserInterfaceActionType::RadioButton )
783 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("TargetLayerDisplayOrderAlphabetical", "Alphabetical"), LOCTEXT("TargetLayerDisplayOrderAlphabeticalToolTip", "Sort using alphabetical order."), FSlateIcon(), FUIAction( FExecuteAction::CreateSP(this, &FLandscapeEditorCustomNodeBuilder_TargetLayers::SetSelectedDisplayOrder, ELandscapeLayerDisplayMode::Alphabetical), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &FLandscapeEditorCustomNodeBuilder_TargetLayers::IsSelectedDisplayOrder, ELandscapeLayerDisplayMode::Alphabetical) ), NAME_None, EUserInterfaceActionType::RadioButton )
796 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("TargetLayerDisplayOrderBlendType", "By Blend Method"), LOCTEXT("TargetLayerDisplayOrderBlendTypeToolTip", "Sort using the blending method."), FSlateIcon(), FUIAction( FExecuteAction::CreateSP(this, &FLandscapeEditorCustomNodeBuilder_TargetLayers::SetSelectedDisplayOrder, ELandscapeLayerDisplayMode::ByBlendMethod), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &FLandscapeEditorCustomNodeBuilder_TargetLayers::IsSelectedDisplayOrder, ELandscapeLayerDisplayMode::ByBlendMethod) ), NAME_None, EUserInterfaceActionType::RadioButton )
809 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("TargetLayerDisplayOrderCustom", "Custom"), LOCTEXT("TargetLayerDisplayOrderCustomToolTip", "This sort options will be set when changing manually display order by dragging layers"), FSlateIcon(), FUIAction( FExecuteAction::CreateSP(this, &FLandscapeEditorCustomNodeBuilder_TargetLayers::SetSelectedDisplayOrder, ELandscapeLayerDisplayMode::UserSpecific), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &FLandscapeEditorCustomNodeBuilder_TargetLayers::IsSelectedDisplayOrder, ELandscapeLayerDisplayMode::UserSpecific) ), NAME_None, EUserInterfaceActionType::RadioButton )
822 Вызывает MenuBuilder.EndSection()
824 Вызывает MenuBuilder.BeginSection("TargetLayerSortType", LOCTEXT("SortTypeHeading", "Sort Type"))
826 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("TargetLayerDisplayOrderAscending", "Ascending"), LOCTEXT("TargetLayerDisplayOrderAscendingToolTip", "Sort the items in Ascending order"), FSlateIcon(), FUIAction( FExecuteAction::CreateSP(this, &FLandscapeEditorCustomNodeBuilder_TargetLayers::SetAscendingDisplayOrder, true), FCanExecuteAction::CreateSP(this, &FLandscapeEditorCustomNodeBuilder_TargetLayers::CanChangeDisplayOrderSortType), FIsActionChecked::CreateSP(this, &FLandscapeEditorCustomNodeBuilder_TargetLayers::IsAscendingDisplayOrder) ), NAME_None, EUserInterfaceActionType::RadioButton )
839 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("TargetLayerDisplayOrderDescending", "Descending"), LOCTEXT("TargetLayerDisplayOrderDescendingToolTip", "Sort the items in Descending order"), FSlateIcon(), FUIAction( FExecuteAction::CreateSP(this, &FLandscapeEditorCustomNodeBuilder_TargetLayers::SetAscendingDisplayOrder, false), FCanExecuteAction::CreateSP(this, &FLandscapeEditorCustomNodeBuilder_TargetLayers::CanChangeDisplayOrderSortType), FIsActionChecked::CreateSP(this, &FLandscapeEditorCustomNodeBuilder_TargetLayers::IsDescendingDisplayOrder) ), NAME_None, EUserInterfaceActionType::RadioButton )
852 Вызывает MenuBuilder.EndSection()
854 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-1050610"></a>

## FLandscapeEditorCustomNodeBuilder_TargetLayers::GetTargetLayerShowUnusedButtonMenuContent

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_TargetLayers.cpp, строка 857 · function

```
TSharedRef<SWidget> FLandscapeEditorCustomNodeBuilder_TargetLayers::GetTargetLayerShowUnusedButtonMenuContent()
```

AST · строки 857–893

```
859 Объявляет — FMenuBuilder MenuBuilder(/*bInShouldCloseWindowAfterMenuSelection=*/true, nullptr, nullptr, /*bCloseSelfOnly=*/ true);
861 Вызывает MenuBuilder.BeginSection("TargetLayerUnusedType", LOCTEXT("UnusedTypeHeading", "Layer Visibility"))
863 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("TargetLayerShowUnusedLayer", "Show all layers"), LOCTEXT("TargetLayerShowUnusedLayerToolTip", "Show all layers"), FSlateIcon(), FUIAction( FExecuteAction::CreateSP(this, &FLandscapeEditorCustomNodeBuilder_TargetLayers::ShowUnusedLayers, true), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &FLandscapeEditorCustomNodeBuilder_TargetLayers::ShouldShowUnusedLayers, true) ), NAME_None, EUserInterfaceActionType::RadioButton )
876 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("TargetLayerHideUnusedLayer", "Hide unused layers"), LOCTEXT("TargetLayerHideUnusedLayerToolTip", "Only show used layer"), FSlateIcon(), FUIAction( FExecuteAction::CreateSP(this, &FLandscapeEditorCustomNodeBuilder_TargetLayers::ShowUnusedLayers, false), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &FLandscapeEditorCustomNodeBuilder_TargetLayers::ShouldShowUnusedLayers, false) ), NAME_None, EUserInterfaceActionType::RadioButton )
890 Вызывает MenuBuilder.EndSection()
892 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-1050611"></a>

## FLandscapeEditorCustomNodeBuilder_TargetLayers::GetShowUnusedBrush

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_TargetLayers.cpp, строка 895 · function

```
const FSlateBrush * FLandscapeEditorCustomNodeBuilder_TargetLayers::GetShowUnusedBrush() const
```

AST · строки 895–903

```
897 Объявляет — const FSlateBrush* Brush = FAppStyle::GetBrush("Level.VisibleIcon16x");
898 Если (FEdModeLandscape* LandscapeEdMode = GetEditorMode(); (LandscapeEdMode != nullptr) && LandscapeEdMode->UISettings && !LandscapeEdMode->UISettings->ShowUnusedLayers)
900   Записывает в Brush значение FAppStyle::GetBrush("Level.NotVisibleIcon16x")
902 Возвращает Brush
```

<a id="sym-1050612"></a>

## FLandscapeEditorCustomNodeBuilder_TargetLayers::ShowUnusedLayers

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_TargetLayers.cpp, строка 905 · function

```
void FLandscapeEditorCustomNodeBuilder_TargetLayers::ShowUnusedLayers(bool Result)
```

Передаёт управление TargetShowUnusedLayersPropertyHandle->SetValue с аргументами Result. Сам вызов записан как отдельная инструкция.

AST · строки 905–908

```
907 Вызывает TargetShowUnusedLayersPropertyHandle->SetValue(Result)
```

<a id="sym-1050613"></a>

## FLandscapeEditorCustomNodeBuilder_TargetLayers::ShouldShowUnusedLayers

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_TargetLayers.cpp, строка 910 · function

```
bool FLandscapeEditorCustomNodeBuilder_TargetLayers::ShouldShowUnusedLayers(bool Result) const
```

AST · строки 910–918

```
912 Если (FEdModeLandscape* LandscapeEdMode = GetEditorMode())
914   Возвращает LandscapeEdMode->UISettings->ShowUnusedLayers == Result
917 Возвращает false
```

<a id="sym-1050614"></a>

## FLandscapeEditorCustomNodeBuilder_TargetLayers::SetSelectedDisplayOrder

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_TargetLayers.cpp, строка 920 · function

```
void FLandscapeEditorCustomNodeBuilder_TargetLayers::SetSelectedDisplayOrder(ELandscapeLayerDisplayMode InDisplayOrder)
```

AST · строки 920–923

```
922 Вызывает TargetDisplayOrderPropertyHandle->SetValue((uint8)InDisplayOrder)
```

<a id="sym-1050615"></a>

## FLandscapeEditorCustomNodeBuilder_TargetLayers::SetAscendingDisplayOrder

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_TargetLayers.cpp, строка 925 · function

```
void FLandscapeEditorCustomNodeBuilder_TargetLayers::SetAscendingDisplayOrder(bool bInIsAscending)
```

Передаёт управление TargetDisplayOrderIsAscendingPropertyHandle->SetValue с аргументами bInIsAscending. Сам вызов записан как отдельная инструкция.

AST · строки 925–928

```
927 Вызывает TargetDisplayOrderIsAscendingPropertyHandle->SetValue(bInIsAscending)
```

<a id="sym-1050616"></a>

## FLandscapeEditorCustomNodeBuilder_TargetLayers::CanChangeDisplayOrderSortType

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_TargetLayers.cpp, строка 930 · function

```
bool FLandscapeEditorCustomNodeBuilder_TargetLayers::CanChangeDisplayOrderSortType() const
```

AST · строки 930–939

```
932 Объявляет — FEdModeLandscape* LandscapeEdMode = GetEditorMode();
933 Если (LandscapeEdMode != nullptr)
935   Возвращает LandscapeEdMode->UISettings->TargetDisplayOrder != ELandscapeLayerDisplayMode::UserSpecific
938 Возвращает false
```

<a id="sym-1050617"></a>

## FLandscapeEditorCustomNodeBuilder_TargetLayers::IsSelectedDisplayOrder

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_TargetLayers.cpp, строка 941 · function

```
bool FLandscapeEditorCustomNodeBuilder_TargetLayers::IsSelectedDisplayOrder(ELandscapeLayerDisplayMode InDisplayOrder) const
```

AST · строки 941–950

```
943 Объявляет — FEdModeLandscape* LandscapeEdMode = GetEditorMode();
944 Если (LandscapeEdMode != nullptr)
946   Возвращает LandscapeEdMode->UISettings->TargetDisplayOrder == InDisplayOrder
949 Возвращает false
```

<a id="sym-1050618"></a>

## FLandscapeEditorCustomNodeBuilder_TargetLayers::IsAscendingDisplayOrder

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_TargetLayers.cpp, строка 952 · function

```
bool FLandscapeEditorCustomNodeBuilder_TargetLayers::IsAscendingDisplayOrder() const
```

AST · строки 952–961

```
954 Объявляет — FEdModeLandscape* LandscapeEdMode = GetEditorMode();
955 Если (LandscapeEdMode != nullptr)
957   Возвращает LandscapeEdMode->UISettings->bTargetDisplayOrdersAscending
960 Возвращает false
```

<a id="sym-1050619"></a>

## FLandscapeEditorCustomNodeBuilder_TargetLayers::IsDescendingDisplayOrder

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_TargetLayers.cpp, строка 963 · function

```
bool FLandscapeEditorCustomNodeBuilder_TargetLayers::IsDescendingDisplayOrder() const
```

AST · строки 963–972

```
965 Объявляет — FEdModeLandscape* LandscapeEdMode = GetEditorMode();
966 Если (LandscapeEdMode != nullptr)
968   Возвращает !LandscapeEdMode->UISettings->bTargetDisplayOrdersAscending
971 Возвращает false
```

<a id="sym-1050620"></a>

## FLandscapeEditorCustomNodeBuilder_TargetLayers::GetTargetLayerDisplayOrderBrush

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_TargetLayers.cpp, строка 974 · function

```
const FSlateBrush * FLandscapeEditorCustomNodeBuilder_TargetLayers::GetTargetLayerDisplayOrderBrush() const
```

AST · строки 974–996

```
976 Объявляет — FEdModeLandscape* LandscapeEdMode = GetEditorMode();
977 Если (LandscapeEdMode != nullptr)
979   Объявляет — auto AppendDisplayOrderSuffix = [bTargetDisplayOrdersAscending = LandscapeEdMode->UISettings->bTargetDisplayOrdersAscending](const TCHAR* InBaseBrushName) -> FName { return FName(FString::Format(TEXT("{0}.{1}"), { InBaseBrushName, bTargetDisplayOrdersAscending ? TEXT("Ascending") : TEXT("Descending")})); };
984   Выбор ветви — switch (LandscapeEdMode->UISettings->TargetDisplayOrder)
986     Ветка ELandscapeLayerDisplayMode::Default
986       Возвращает FAppStyle::Get().GetBrush(AppendDisplayOrderSuffix(TEXT("LandscapeEditor.Target_DisplayOrder.Default")))
987     Ветка ELandscapeLayerDisplayMode::Alphabetical
987       Возвращает FAppStyle::Get().GetBrush(AppendDisplayOrderSuffix(TEXT("LandscapeEditor.Target_DisplayOrder.Alphabetical")))
988     Ветка ELandscapeLayerDisplayMode::UserSpecific
988       Возвращает FAppStyle::Get().GetBrush("LandscapeEditor.Target_DisplayOrder.Custom")
989     Ветка ELandscapeLayerDisplayMode::ByBlendMethod
989       Возвращает FAppStyle::Get().GetBrush(AppendDisplayOrderSuffix(TEXT("LandscapeEditor.Target_DisplayOrder.ByBlendMethod")))
990     Ветка default
991       Вызывает checkNoEntry()
995 Возвращает nullptr
```

<a id="sym-1050621"></a>

## FLandscapeEditorCustomNodeBuilder_TargetLayers::GetTargetLayerDisplayOrderBrush::__anonaf73928b0802

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_TargetLayers.cpp, строка 980 · function

```
FName FLandscapeEditorCustomNodeBuilder_TargetLayers::GetTargetLayerDisplayOrderBrush::__anonaf73928b0802(const TCHAR* InBaseBrushName)
```

Лямбда AST · строки 980–982

```
979 Захват лямбды — [bTargetDisplayOrdersAscending = LandscapeEdMode->UISettings->bTargetDisplayOrdersAscending]
981 Возвращает FName(FString::Format(TEXT("{0}.{1}"), { InBaseBrushName, bTargetDisplayOrdersAscending ? TEXT("Ascending") : TEXT("Descending")}))
```

<a id="sym-1050622"></a>

## FLandscapeEditorCustomNodeBuilder_TargetLayers::ShouldShowLayer

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_TargetLayers.cpp, строка 998 · function

```
EVisibility FLandscapeEditorCustomNodeBuilder_TargetLayers::ShouldShowLayer(TSharedRef<FLandscapeTargetListInfo> Target) const
```

AST · строки 998–1012

```
1000 Если ((Target->TargetType == ELandscapeToolTargetType::Weightmap) || (Target->TargetType == ELandscapeToolTargetType::Invalid))
1003   Объявляет — FEdModeLandscape* LandscapeEdMode = GetEditorMode();
1005   Если (LandscapeEdMode != nullptr)
1007     Возвращает LandscapeEdMode->ShouldShowLayer(Target) ? EVisibility::Visible : EVisibility::Collapsed
1011 Возвращает EVisibility::Visible
```

<a id="sym-1050623"></a>

## FLandscapeEditorCustomNodeBuilder_TargetLayers::OnFilterTextChanged

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_TargetLayers.cpp, строка 1014 · function

```
void FLandscapeEditorCustomNodeBuilder_TargetLayers::OnFilterTextChanged(const FText & InFilterText)
```

AST · строки 1014–1020

```
1016 Если (FEdModeLandscape* LandscapeEdMode = GetEditorMode())
1018   Записывает в LandscapeEdMode->UISettings->TargetLayersFilterString значение InFilterText.ToString()
```

<a id="sym-1050624"></a>

## FLandscapeEditorCustomNodeBuilder_TargetLayers::OnFilterTextCommitted

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_TargetLayers.cpp, строка 1022 · function

```
void FLandscapeEditorCustomNodeBuilder_TargetLayers::OnFilterTextCommitted(const FText & InFilterText,ETextCommit::Type InCommitType)
```

AST · строки 1022–1030

```
1024 Если (InCommitType == ETextCommit::OnCleared)
1026   Вызывает LayersFilterSearchBox->SetText(FText::GetEmpty())
1027   Вызывает OnFilterTextChanged(FText::GetEmpty())
1028   Вызывает FSlateApplication::Get().ClearKeyboardFocus(EFocusCause::Cleared)
```

<a id="sym-1050625"></a>

## FLandscapeEditorCustomNodeBuilder_TargetLayers::GetWeightmapTargetLayerCount

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_TargetLayers.cpp, строка 1032 · function

```
int32 FLandscapeEditorCustomNodeBuilder_TargetLayers::GetWeightmapTargetLayerCount() const
```

AST · строки 1032–1049

```
1034 Если (const FEdModeLandscape* LandscapeEdMode = GetEditorMode(); (LandscapeEdMode != nullptr) && LandscapeEdMode->CurrentToolMode)
1037   Если ((LandscapeEdMode->CurrentToolTarget.TargetType == ELandscapeToolTargetType::Weightmap) || (LandscapeEdMode->CurrentToolTarget.TargetType == ELandscapeToolTargetType::Invalid))
1040     Возвращает Algo::CountIf(LandscapeEdMode->GetTargetList(), [](TSharedRef<FLandscapeTargetListInfo> InInfo) { FName LayerName = InInfo->GetLayerName(); return (LayerName != NAME_None) && (LayerName != UMaterialExpressionLandscapeVisibilityMask::ParameterName); })
1048 Возвращает 0
```

<a id="sym-1050626"></a>

## FLandscapeEditorCustomNodeBuilder_TargetLayers::GetWeightmapTargetLayerCount::__anonaf73928b0902

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_TargetLayers.cpp, строка 1041 · function

```
FLandscapeEditorCustomNodeBuilder_TargetLayers::GetWeightmapTargetLayerCount::__anonaf73928b0902(TSharedRef<FLandscapeTargetListInfo> InInfo)
```

Лямбда AST · строки 1041–1044

```
1040 Захват лямбды — []
1042 Объявляет — FName LayerName = InInfo->GetLayerName();
1043 Возвращает (LayerName != NAME_None) && (LayerName != UMaterialExpressionLandscapeVisibilityMask::ParameterName)
```

<a id="sym-1050627"></a>

## FLandscapeEditorCustomNodeBuilder_TargetLayers::HasWeightmapTargetLayers

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_TargetLayers.cpp, строка 1051 · function

```
bool FLandscapeEditorCustomNodeBuilder_TargetLayers::HasWeightmapTargetLayers() const
```

AST · строки 1051–1054

```
1053 Возвращает GetWeightmapTargetLayerCount() > 0
```

<a id="sym-1050628"></a>

## FLandscapeEditorCustomNodeBuilder_TargetLayers::GetLayersFilterVisibility

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_TargetLayers.cpp, строка 1056 · function

```
EVisibility FLandscapeEditorCustomNodeBuilder_TargetLayers::GetLayersFilterVisibility() const
```

AST · строки 1056–1059

```
1058 Возвращает HasWeightmapTargetLayers() ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-1050629"></a>

## FLandscapeEditorCustomNodeBuilder_TargetLayers::GetLayersDisplayOptionsVisibility

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_TargetLayers.cpp, строка 1061 · function

```
EVisibility FLandscapeEditorCustomNodeBuilder_TargetLayers::GetLayersDisplayOptionsVisibility() const
```

AST · строки 1061–1074

```
1063 Если (const FEdModeLandscape* LandscapeEdMode = GetEditorMode(); (LandscapeEdMode != nullptr) && LandscapeEdMode->CurrentToolMode)
1066   Если ((LandscapeEdMode->CurrentToolTarget.TargetType == ELandscapeToolTargetType::Weightmap) || (LandscapeEdMode->CurrentToolTarget.TargetType == ELandscapeToolTargetType::Invalid))
1069     Возвращает EVisibility::Visible
1073 Возвращает EVisibility::Collapsed
```

<a id="sym-1050630"></a>

## FLandscapeEditorCustomNodeBuilder_TargetLayers::GetLayersFilterText

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_TargetLayers.cpp, строка 1076 · function

```
FText FLandscapeEditorCustomNodeBuilder_TargetLayers::GetLayersFilterText() const
```

AST · строки 1076–1084

```
1078 Если (FEdModeLandscape* LandscapeEdMode = GetEditorMode())
1080   Возвращает FText::FromString(LandscapeEdMode->UISettings->TargetLayersFilterString)
1083 Возвращает FText()
```

<a id="sym-1050631"></a>

## FLandscapeEditorCustomNodeBuilder_TargetLayers::PrepareTargetLayerList

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_TargetLayers.cpp, строка 1086 · function

```
TArray<TSharedRef<FLandscapeTargetListInfo>> FLandscapeEditorCustomNodeBuilder_TargetLayers::PrepareTargetLayerList(bool bInSort,bool bInFilter)
```

AST · строки 1086–1117

```
1088 Объявляет — FEdModeLandscape* LandscapeEdMode = GetEditorMode();
1089 Если (LandscapeEdMode == nullptr)
1091   Возвращает {}
1093 Объявляет — const TArray<TSharedRef<FLandscapeTargetListInfo>>& TargetList = LandscapeEdMode->GetTargetList();
1094 Объявляет — const TArray<FName>* TargetDisplayOrderList = LandscapeEdMode->GetTargetDisplayOrderList();
1095 Если (TargetDisplayOrderList == nullptr)
1097   Возвращает {}
1100 Объявляет — TArray<TSharedRef<FLandscapeTargetListInfo>> FinalList(TargetList);
1101 Если (bInFilter)
1103   Вызывает FinalList.RemoveAllSwap([LandscapeEdMode](TSharedRef<FLandscapeTargetListInfo> InTargetInfo) { return !LandscapeEdMode->ShouldShowLayer(InTargetInfo); })
1109 Если (bInSort)
1111   Вызывает Algo::SortBy(FinalList, [TargetDisplayOrderList](TSharedRef<FLandscapeTargetListInfo> InTargetInfo) { return TargetDisplayOrderList->Find(InTargetInfo->GetLayerName()); })
1116 Возвращает FinalList
```

<a id="sym-1050632"></a>

## FLandscapeEditorCustomNodeBuilder_TargetLayers::PrepareTargetLayerList::__anonaf73928b0a02

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_TargetLayers.cpp, строка 1104 · function

```
FLandscapeEditorCustomNodeBuilder_TargetLayers::PrepareTargetLayerList::__anonaf73928b0a02(TSharedRef<FLandscapeTargetListInfo> InTargetInfo)
```

Лямбда AST · строки 1104–1106

```
1103 Захват лямбды — [LandscapeEdMode]
1105 Возвращает !LandscapeEdMode->ShouldShowLayer(InTargetInfo)
```

<a id="sym-1050633"></a>

## FLandscapeEditorCustomNodeBuilder_TargetLayers::PrepareTargetLayerList::__anonaf73928b0b02

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_TargetLayers.cpp, строка 1112 · function

```
FLandscapeEditorCustomNodeBuilder_TargetLayers::PrepareTargetLayerList::__anonaf73928b0b02(TSharedRef<FLandscapeTargetListInfo> InTargetInfo)
```

Лямбда AST · строки 1112–1114

```
1111 Захват лямбды — [TargetDisplayOrderList]
1113 Возвращает TargetDisplayOrderList->Find(InTargetInfo->GetLayerName())
```

<a id="sym-1050634"></a>

## FLandscapeEditorCustomNodeBuilder_TargetLayers::GenerateChildContent

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_TargetLayers.cpp, строка 1120 · function

```
BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION void FLandscapeEditorCustomNodeBuilder_TargetLayers::GenerateChildContent(IDetailChildrenBuilder & ChildrenBuilder)
```

AST · строки 1120–1254

```
1122 Объявляет — FEdModeLandscape* LandscapeEdMode = GetEditorMode();
1123 Если (LandscapeEdMode != nullptr)
1125   Объявляет — TSharedPtr<SDragAndDropVerticalBox> TargetLayerList = SNew(SDragAndDropVerticalBox) .OnCanAcceptDropAdvanced(this, &FLandscapeEditorCustomNodeBuilder_TargetLayers::HandleCanAcceptDrop) .OnAcceptDrop(this, &FLandscapeEditorCustomNodeBuilder_TargetLayers::HandleAcceptDrop) .OnDragDetected(this, &FLandscapeEditorCustomNodeBuilder_TargetLayers::HandleDragDetected);
1130   Вызывает TargetLayerList->SetDropIndicator_Above(*FAppStyle::GetBrush("LandscapeEditor.TargetList.DropZone.Above"))
1131   Вызывает TargetLayerList->SetDropIndicator_Below(*FAppStyle::GetBrush("LandscapeEditor.TargetList.DropZone.Below"))
1133   Операция — ChildrenBuilder.AddCustomRow(LOCTEXT("LayersLabel", "Layers")) .Visibility(EVisibility::Visible) [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .VAlign(VAlign_Top) .HAlign(HAlign_Fill) .Padding(FMargin(0.0f, 2.0f, 0.0f, 2.0f)) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(4.0f, 1.0f, 0.0f, 1.0f) [ SNew(SComboButton) .ComboButtonStyle(FAppStyle::Get(), "SimpleComboButtonWithIcon") .ForegroundColor(FSlateColor::UseForeground()) .HasDownArrow(true) .VAlign(VAlign_Center) .HAlign(HAlign_Center) .ToolTipText(LOCTEXT("TargetLayerSortButtonTooltip", "Define how we want to sort the displayed layers")) .OnGetMenuContent(this, &FLandscapeEditorCustomNodeBuilder_TargetLayers::GetTargetLayerDisplayOrderButtonMenuContent) .IsEnabled(this, &FLandscapeEditorCustomNodeBuilder_TargetLayers::HasWeightmapTargetLayers) .Visibility(this, &FLandscapeEditorCustomNodeBuilder_TargetLayers::GetLayersDisplayOptionsVisibility) .ButtonContent() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(SBox) .WidthOverride(16.0f) .HeightOverride(16.0f) [ SNew(SImage) .Image(this, &FLandscapeEditorCustomNodeBuilder_TargetLayers::GetTargetLayerDisplayOrderBrush) ] ] ] ] + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(4.0f, 1.0f, 0.0f, 1.0f) [ SNew(SComboButton) .ComboButtonStyle(FAppStyle::Get(), "SimpleComboButtonWithIcon") .ForegroundColor(FSlateColor::UseForeground()) .HasDownArrow(true) .VAlign(VAlign_Center) .HAlign(HAlign_Center) .ToolTipText(LOCTEXT("TargetLayerUnusedLayerButtonTooltip", "Define if we want to display unused layers")) .OnGetMenuContent(this, &FLandscapeEditorCustomNodeBuilder_TargetLayers::GetTargetLayerShowUnusedButtonMenuContent) .IsEnabled(this, &FLandscapeEditorCustomNodeBuilder_TargetLayers::HasWeightmapTargetLayers) .Visibility(this, &FLandscapeEditorCustomNodeBuilder_TargetLayers::GetLayersDisplayOptionsVisibility) .ButtonContent() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(SBox) .WidthOverride(16.0f) .HeightOverride(16.0f) [ SNew(SImage) .Image(this, &FLandscapeEditorCustomNodeBuilder_TargetLayers::GetShowUnusedBrush) ] ] ] ] + SHorizontalBox::Slot() //.AutoWidth() .VAlign(VAlign_Center) .HAlign(HAlign_Fill) .Padding(5.0f, 0.0f, 0.0f, 0.0f) [ SAssignNew(LayersFilterSearchBox, SSearchBox) .InitialText(this, &FLandscapeEditorCustomNodeBuilder_TargetLayers::GetLayersFilterText) .SelectAllTextWhenFocused(true) .HintText(LOCTEXT("LayersSearch", "Filter Target Layers")) .OnTextChanged(this, &FLandscapeEditorCustomNodeBuilder_TargetLayers::OnFilterTextChanged) .OnTextCommitted(this, &FLandscapeEditorCustomNodeBuilder_TargetLayers::OnFilterTextCommitted) .Visibility(this, &FLandscapeEditorCustomNodeBuilder_TargetLayers::GetLayersFilterVisibility) ] ] + SVerticalBox::Slot() .AutoHeight() .VAlign(VAlign_Top) .HAlign(HAlign_Fill) .Padding(2) [ TargetLayerList.ToSharedRef() ] ]
1238   Вызывает InlineTextBlocks.Empty()
1239   Вызывает InlineTextBlocks.Reserve(GetWeightmapTargetLayerCount())
1241   Перебор — for (const TSharedRef<FLandscapeTargetListInfo>& TargetInfo : PrepareTargetLayerList(/*bInSort = */true, /*bInFilter = */false))
1243     Объявляет — TSharedPtr<SWidget> GeneratedRowWidget = GenerateRow(TargetInfo);
1244     Если (GeneratedRowWidget.IsValid())
1246       Операция — TargetLayerList->AddSlot() .AutoHeight() [ GeneratedRowWidget.ToSharedRef() ]
```

<a id="sym-1050635"></a>

## FLandscapeEditorCustomNodeBuilder_TargetLayers::Tick

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_TargetLayers.cpp, строка 1257 · function

```
END_SLATE_FUNCTION_BUILD_OPTIMIZATION void FLandscapeEditorCustomNodeBuilder_TargetLayers::Tick(float DeltaTime)
```

AST · строки 1257–1264

```
1259 Если (FEdModeLandscape* LandscapeEdMode = GetEditorMode(); (LandscapeEdMode != nullptr) && LandscapeEdMode->PendingRenameTargetLayerIndex != INDEX_NONE)
1261   Вызывает OnRenameLayer(LandscapeEdMode->PendingRenameTargetLayerIndex)
1262   Записывает в LandscapeEdMode->PendingRenameTargetLayerIndex значение INDEX_NONE
```

<a id="sym-1050636"></a>

## FLandscapeEditorCustomNodeBuilder_TargetLayers::GenerateRow

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_TargetLayers.cpp, строка 1267 · function

```
BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION TSharedPtr<SWidget> FLandscapeEditorCustomNodeBuilder_TargetLayers::GenerateRow(const TSharedRef<FLandscapeTargetListInfo> Target)
```

AST · строки 1267–1743

```
1269 Объявляет — TSharedPtr<SWidget> RowWidget;
1271 Если (FEdModeLandscape* LandscapeEdMode = GetEditorMode(); LandscapeEdMode && LandscapeEdMode->CurrentTool && LandscapeEdMode->CurrentToolMode)
1273   Объявляет — ELandscapeToolTargetTypeFlags SupportedTargetTypes = UE::Landscape::GetLandscapeToolTargetTypeAsFlags(LandscapeEdMode->CurrentTool->GetSupportedTargetType()) & LandscapeEdMode->CurrentToolMode->SupportedTargetTypes & UE::Landscape::GetLandscapeToolTargetTypeAsFlags(Target->TargetType);
1276   Если (SupportedTargetTypes == ELandscapeToolTargetTypeFlags::None)
1278     Возвращает RowWidget
1282 Если (Target->TargetType != ELandscapeToolTargetType::Weightmap)
1284   Записывает в RowWidget значение SNew(SLandscapeEditorSelectableBorder) .Padding(0.0f) .VAlign(VAlign_Center) .OnContextMenuOpening(this, &FLandscapeEditorCustomNodeBuilder_TargetLayers::OnTargetLayerContextMenuOpening, Target, static_cast<int32>(INDEX_NONE)) .OnSelected_Static(&FLandscapeEditorCustomNodeBuilder_TargetLayers::OnTargetSelectionChanged, Target) .IsSelected_Static(&FLandscapeEditorCustomNodeBuilder_TargetLayers::GetTargetLayerIsSelected, Target) .Visibility(this, &FLandscapeEditorCustomNodeBuilder_TargetLayers::ShouldShowLayer, Target) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(FMargin(2)) [ SNew(SOverlay) + SOverlay::Slot() [ SNew(SLandscapeAssetThumbnail, /*Asset = */ nullptr, ThumbnailPool, Target->TargetType == ELandscapeToolTargetType::Heightmap ? FName("LandscapeEditor.Target_Heightmap") : FName("LandscapeEditor.Target_Visibility")) .ThumbnailSize(FIntPoint(48, 48)) ] // Bottom-right corner text indicating how the current tool will affect the target layer + SOverlay::Slot() .Padding(2) .VAlign(VAlign_Bottom) .HAlign(HAlign_Right) [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("AssetThumbnail", ".AssetThumbnailStatusBar")) [ SNew(SImage) .Image_Static(&FLandscapeEditorCustomNodeBuilder_TargetLayers::GetTargetLayerActionTypeBrush, Target) .DesiredSizeOverride(FVector2D(12.0f, 12.0f)) ] ] ] + SHorizontalBox::Slot() .VAlign(VAlign_Center) .Padding(4, 0) [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .VAlign(VAlign_Center) .Padding(0, 2) [ SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFont()) .Text(Target->TargetLayerDisplayName) .ColorAndOpacity_Static(&FLandscapeEditorCustomNodeBuilder_TargetLayers::GetTargetTextColor, Target) ] ] ]
1338 Иначе
1340   Вызывает InlineTextBlocks.Add(TSharedPtr<SInlineEditableTextBlock>())
1342   Объявляет — ULandscapeLayerInfoObject* LayerInfo = Target->LayerInfoObj.Get();
1343   Объявляет — UMaterialInstanceConstant* ThumbnailMIC = Target->ThumbnailMIC.Get();
1344   Объявляет — UObject* ThumbnailObject = nullptr;
1346   Если (Target->bIsLayerReferencedByMaterial)
1349     Записывает в ThumbnailObject значение ((LayerInfo != nullptr) && ThumbnailTools::AssetHasCustomThumbnail(LayerInfo->GetFullName())) ? static_cast<UObject*>(LayerInfo) : static_cast<UObject*>(ThumbnailMIC)
1353   Объявляет — TSharedRef<SWidget> DeleteButton = PropertyCustomizationHelpers::MakeDeleteButton( FSimpleDelegate::CreateStatic(&FLandscapeEditorCustomNodeBuilder_TargetLayers::OnTargetLayerDeleteClicked, Target), LOCTEXT("Tooltip_Delete", "Delete Layer"));
1357   Объявляет — TSharedRef<SWidget> CreateButton = PropertyCustomizationHelpers::MakeCustomButton( FAppStyle::GetBrush(TEXT("Icons.Plus")), FSimpleDelegate::CreateStatic(&FLandscapeEditorCustomNodeBuilder_TargetLayers::OnTargetLayerCreateClicked, Target), LOCTEXT("Tooltip_Create", "Create Layer Info"), TAttribute<bool>::CreateStatic(&FLandscapeEditorCustomNodeBuilder_TargetLayers::GetTargetLayerCreateEnabled, Target));
1365   Объявляет — TSharedRef<SToolTip> TargetLayerToolTip = SNew(SToolTip) .TextMargin(FMargin(1.f, -3.f)) .BorderImage(FAppStyle::GetBrush("AssetThumbnail.Tooltip.Border")) .Visibility((LayerInfo != nullptr) ? EVisibility::Visible : EVisibility::Collapsed) .Content() [ SNew(SDocumentationToolTip) [ SNew(SVerticalBox) // Layer name + SVerticalBox::Slot() .Padding(0.f, 0.f, 0.f, 6.f) .AutoHeight() [ SNew(STextBlock) .Text(Target->TargetLayerDisplayName) .Font(FAppStyle::GetFontStyle("AssetThumbnail.Font")) .ColorAndOpacity(FStyleColors::White) ] // Separator + SVerticalBox::Slot() .Padding(0.f, 0.f, 0.f, 6.f) .AutoHeight() [ SNew(SSeparator) .Orientation(Orient_Horizontal) .Thickness(1.f) .ColorAndOpacity(COLOR("#484848FF")) .SeparatorImage(FAppStyle::Get().GetBrush("WhiteBrush")) ] // Blend Method + SVerticalBox::Slot() .Padding(0.f, 0.f, 0.f, 6.f) .AutoHeight() [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() .Padding(0, 0, 4, 0) [ SNew(STextBlock) .Text(LOCTEXT("BlendMethodHeader", "Blend Method:")) ] + SHorizontalBox::Slot() .AutoWidth() [ SNew(STextBlock) .ColorAndOpacity(FStyleColors::White) .Text_Static(&FLandscapeEditorCustomNodeBuilder_TargetLayers::GetTargetBlendMethodText, Target, /*bInIncludeBlendGroup = */true) ] ] // Blend Group (if applicable) + SVerticalBox::Slot() .Padding(0.f, 0.f, 0.f, 6.f) .AutoHeight() [ SNew(SHorizontalBox) .Visibility_Static(&FLandscapeEditorCustomNodeBuilder_TargetLayers::GetTargetLayerBlendGroupStripVisibility, Target) + SHorizontalBox::Slot() .AutoWidth() .Padding(0.f, 0.f, 4.f, 0.f) [ SNew(STextBlock) .Text(LOCTEXT("BlendGroupHeader", "Blend Group:")) ] +SHorizontalBox::Slot() .AutoWidth() .Padding(0.f, 0.f, 4.f, 0.f) .VAlign(VAlign_Center) [ // Display a color box to explain the color in the thumbnail color strip SNew(SColorBlock) .Color_Static(&FLandscapeEditorCustomNodeBuilder_TargetLayers::GetTargetLayerBlendGroupStripColor, Target) .Size(12.f) ] + SHorizontalBox::Slot() .AutoWidth() [ SNew(STextBlock) .ColorAndOpacity(FStyleColors::White) .Text_Static(&FLandscapeEditorCustomNodeBuilder_TargetLayers::GetTargetBlendGroupText, Target, /*bInAllowNoName = */true) ] ] ] ];
1461   Записывает в RowWidget значение SNew(SLandscapeEditorSelectableBorder) .Padding(0.0f) .VAlign(VAlign_Center) .OnContextMenuOpening(this, &FLandscapeEditorCustomNodeBuilder_TargetLayers::OnTargetLayerContextMenuOpening, Target, InlineTextBlocks.Num() - 1) .OnSelected_Static(&FLandscapeEditorCustomNodeBuilder_TargetLayers::OnTargetSelectionChanged, Target) .IsSelected_Static(&FLandscapeEditorCustomNodeBuilder_TargetLayers::GetTargetLayerIsSelected, Target) .Visibility(this, &FLandscapeEditorCustomNodeBuilder_TargetLayers::ShouldShowLayer, Target) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(SBox) .Padding(FMargin(2.0f, 0.0f, 2.0f, 0.0f)) [ SNew(SImage) .Image(FCoreStyle::Get().GetBrush("VerticalBoxDragIndicator")) ] ] + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(FMargin(2)) [ SNew(SBox) .Visibility_Static(&FLandscapeEditorCustomNodeBuilder_TargetLayers::GetDebugModeLayerUsageVisibility, Target) .WidthOverride(48.0f) .HeightOverride(48.0f) [ SNew(SImage) .Image(FCoreStyle::Get().GetBrush("WhiteBrush")) .ColorAndOpacity_Static(&FLandscapeEditorCustomNodeBuilder_TargetLayers::GetLayerUsageDebugColor, Target) ] ] + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(FMargin(2)) [ SNew(SOverlay) .ToolTip(TargetLayerToolTip) + SOverlay::Slot() [ SNew(SLandscapeAssetThumbnail, ThumbnailObject, ThumbnailPool, Target->bIsLayerReferencedByMaterial ? FName("LandscapeEditor.Target_Weightmap") : FName("LandscapeEditor.Target_Unknown")) .Visibility_Static(&FLandscapeEditorCustomNodeBuilder_TargetLayers::GetDebugModeLayerUsageVisibility_Invert, Target) .ThumbnailSize(FIntPoint(48, 48)) // Open landscape layer info asset on double-click on the thumbnail : .OnAccessAsset_Lambda([Target](UObject* InObject) { // Note : the object being returned here is the landscape MIC so it's not what we use for opening the landscape layer info asset : 
							if ((Target->TargetType == ELandscapeToolTargetType::Weightmap) && (Target->LayerInfoObj != nullptr))
							{
								UAssetEditorSubsystem* AssetEditorSubsystem = GEditor->GetEditorSubsystem<UAssetEditorSubsystem>();
								return AssetEditorSubsystem->OpenEditorForAsset(Target->LayerInfoObj.Get());
							}
							return false;
						})
					]

					// Mimic the asset color strip to show a color for the blend group :
					+ SOverlay::Slot()
					.HAlign(HAlign_Fill)
					.VAlign(VAlign_Bottom)
					[
						SNew(SColorBlock)
						.Color_Static(&FLandscapeEditorCustomNodeBuilder_TargetLayers::GetTargetLayerBlendGroupStripColor, Target)
						.Size(2.f)
						.Visibility_Static(&FLandscapeEditorCustomNodeBuilder_TargetLayers::GetTargetLayerBlendGroupStripVisibility, Target)
					]

					// Bottom-right corner text indicating how the current tool will affect the target layer
					+ SOverlay::Slot()
					.Padding(2)
					.VAlign(VAlign_Bottom)
					.HAlign(HAlign_Right)
					[
						SNew(SBorder)
						.BorderImage(FAppStyle::GetBrush("AssetThumbnail", ".AssetThumbnailStatusBar"))
						[
							SNew(SImage)
							.Image_Static(&FLandscapeEditorCustomNodeBuilder_TargetLayers::GetTargetLayerActionTypeBrush, Target)
							.DesiredSizeOverride(FVector2D(12.0f, 12.0f))
						]
					]
				]
				
				+ SHorizontalBox::Slot()
				.VAlign(VAlign_Center)
				.Padding(4, 0)
				[
					SNew(SVerticalBox)
					+ SVerticalBox::Slot()
					.AutoHeight()
					.VAlign(VAlign_Center)
					.Padding(4, 3, 0, 3)
					[
						SNew(SHorizontalBox)
						+ SHorizontalBox::Slot()
						[
							SAssignNew(InlineTextBlocks.Last(), SInlineEditableTextBlock)
							.Font(IDetailLayoutBuilder::GetDetailFontBold())
							.Text(Target->TargetLayerDisplayName)
							.ColorAndOpacity_Static(&FLandscapeEditorCustomNodeBuilder_TargetLayers::GetTargetTextColor, Target)
							.OnVerifyTextChanged_Lambda([Target](const FText& InNewText, FText& OutErrorMessage)
							{
								const FName NewName(InNewText.ToString());

								if (Target->LayerName == NewName)
								{
									return true;
								}

								if (NewName == UMaterialExpressionLandscapeVisibilityMask::ParameterName)
								{
									OutErrorMessage = LOCTEXT("LandscapeTargetLayer_RenameFailed_ReservedName", "This target layer name is reserved for internal usage");
									return false;
								}

								if (NewName.IsNone())
								{
									OutErrorMessage = LOCTEXT("LandscapeTargetLayer_RenameFailed_EmptyName", "Target layer name cannot be empty");
									return false;
								}

								ALandscape* Landscape = Cast<ALandscape>(Target->Owner);
								if (Landscape->HasTargetLayer(NewName))
								{
									OutErrorMessage = LOCTEXT("LandscapeTargetLayer_RenameFailed_AlreadyExists", "This target layer name already exists");
									return false;
								}

								return true;
							})
							.OnTextCommitted_Lambda([Target](const FText& Text, ETextCommit::Type Type)
							{
								const FName NewName(Text.ToString());
								if (Target->LayerName == NewName)
								{
									return;
								}

								FScopedTransaction Transaction(LOCTEXT("LandscapeTargetLayer_Rename", "Rename Target Layer"));
								ALandscape* Landscape = Cast<ALandscape>(Target->Owner);
												
								const TMap<FName, FLandscapeTargetLayerSettings>& TargetLayers = Landscape->GetTargetLayers();
								Landscape->RemoveTargetLayer(FName(Target->TargetLayerDisplayName.ToString()));
											
								Target->TargetLayerDisplayName = Text;
								Target->LayerName = FName(Text.ToString());
								Landscape->AddTargetLayer(Target->LayerName, FLandscapeTargetLayerSettings());	
												
								Target->LandscapeInfo->UpdateLayerInfoMap();
								if (FEdModeLandscape* LandscapeEdMode = GetEditorMode())
								{
									LandscapeEdMode->UpdateTargetList();
								}
							})
						]
						+ SHorizontalBox::Slot()
						.HAlign(HAlign_Right)
						[
							SNew(STextBlock)
							.Font(IDetailLayoutBuilder::GetDetailFont())
							.Text_Static(&FLandscapeEditorCustomNodeBuilder_TargetLayers::GetTargetBlendMethodText, Target, /*bInIncludeBlendGroup = */true)
							.ToolTipText_Static(&FLandscapeEditorCustomNodeBuilder_TargetLayers::GetTargetBlendMethodTooltipText, Target)
							.ColorAndOpacity_Static(&FLandscapeEditorCustomNodeBuilder_TargetLayers::GetTargetTextColor, Target)
						]
					]
					+ SVerticalBox::Slot()
					.AutoHeight()
					.VAlign(VAlign_Center)
					[
						SNew(SHorizontalBox)
						.Visibility_Static(&FLandscapeEditorCustomNodeBuilder_TargetLayers::GetTargetLayerInfoSelectorVisibility, Target)
						+ SHorizontalBox::Slot()
						.FillWidth(1)
						.VAlign(VAlign_Center)
						[
							SNew(SObjectPropertyEntryBox)
							.ObjectPath(Target->LayerInfoObj != nullptr ? Target->LayerInfoObj->GetPathName() : FString())
							.AllowedClass(ULandscapeLayerInfoObject::StaticClass())
							.OnObjectChanged_Static(&FLandscapeEditorCustomNodeBuilder_TargetLayers::OnTargetLayerSetObject, Target)
							.OnShouldFilterAsset_Static(&FLandscapeEditorCustomNodeBuilder_TargetLayers::ShouldFilterLayerInfo, Target->LayerName)
							.AllowCreate(false)
						]
						+ SHorizontalBox::Slot()
						.AutoWidth()
						.VAlign(VAlign_Center)
						[
							CreateButton
						]
						+ SHorizontalBox::Slot()
						.AutoWidth()
						.VAlign(VAlign_Center)
						[
							DeleteButton
						]
					]
					+ SVerticalBox::Slot()
					.AutoHeight()
					[
						SNew(SHorizontalBox)
						.Visibility_Static(&FLandscapeEditorCustomNodeBuilder_TargetLayers::GetLayersSubstractiveBlendVisibility, Target)
						+ SHorizontalBox::Slot()
						.AutoWidth()
						.Padding(0, 2, 2, 2)
						[
							SNew(SCheckBox)
							.IsChecked_Static(&FLandscapeEditorCustomNodeBuilder_TargetLayers::IsLayersSubstractiveBlendChecked, Target)
							.OnCheckStateChanged_Static(&FLandscapeEditorCustomNodeBuilder_TargetLayers::OnLayersSubstractiveBlendChanged, Target)
							[
								SNew(STextBlock)
								.Text(LOCTEXT("SubtractiveBlend", "Subtractive Blend"))
								.ToolTipText(LOCTEXT("SubtractiveBlendTooltip", "If enabled, this target layer's effect on this edit layer will be inverted, "
									"allowing a given edit layer to effectively decrease the target layer's weight from edit layers underneath."))
								.ColorAndOpacity_Static(&FLandscapeEditorCustomNodeBuilder_TargetLayers::GetTargetTextColor, Target)
							]
						]
					]
					+ SVerticalBox::Slot()
					.AutoHeight()
					[
						SNew(SHorizontalBox)
						.Visibility_Static(&FLandscapeEditorCustomNodeBuilder_TargetLayers::GetDebugModeColorChannelVisibility, Target)
						+ SHorizontalBox::Slot()
						.AutoWidth()
						.Padding(0, 2, 2, 2)
						[
							SNew(SCheckBox)
							.IsChecked_Static(&FLandscapeEditorCustomNodeBuilder_TargetLayers::DebugModeColorChannelIsChecked, Target, 0)
							.OnCheckStateChanged_Static(&FLandscapeEditorCustomNodeBuilder_TargetLayers::OnDebugModeColorChannelChanged, Target, 0)
							[
								SNew(STextBlock)
								.Text(LOCTEXT("ViewMode.Debug_None", "None"))
							]
						]
						+ SHorizontalBox::Slot()
						.AutoWidth()
						.Padding(2)
						[
							SNew(SCheckBox)
							.IsChecked_Static(&FLandscapeEditorCustomNodeBuilder_TargetLayers::DebugModeColorChannelIsChecked, Target, 1)
							.OnCheckStateChanged_Static(&FLandscapeEditorCustomNodeBuilder_TargetLayers::OnDebugModeColorChannelChanged, Target, 1)
							[
								SNew(STextBlock)
								.Text(LOCTEXT("ViewMode.Debug_R", "R"))
							]
						]
						+ SHorizontalBox::Slot()
						.AutoWidth()
						.Padding(2)
						[
							SNew(SCheckBox)
							.IsChecked_Static(&FLandscapeEditorCustomNodeBuilder_TargetLayers::DebugModeColorChannelIsChecked, Target, 2)
							.OnCheckStateChanged_Static(&FLandscapeEditorCustomNodeBuilder_TargetLayers::OnDebugModeColorChannelChanged, Target, 2)
							[
								SNew(STextBlock)
								.Text(LOCTEXT("ViewMode.Debug_G", "G"))
							]
						]
						+ SHorizontalBox::Slot()
						.AutoWidth()
						.Padding(2)
						[
							SNew(SCheckBox)
							.IsChecked_Static(&FLandscapeEditorCustomNodeBuilder_TargetLayers::DebugModeColorChannelIsChecked, Target, 4)
							.OnCheckStateChanged_Static(&FLandscapeEditorCustomNodeBuilder_TargetLayers::OnDebugModeColorChannelChanged, Target, 4)
							[
								SNew(STextBlock)
								.Text(LOCTEXT("ViewMode.Debug_B", "B")) ] ] ] ] ]
1742 Возвращает RowWidget
```

<a id="sym-1050637"></a>

## FLandscapeEditorCustomNodeBuilder_TargetLayers::GenerateRow::__anonaf73928b0c02

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_TargetLayers.cpp, строка 1513 · function

```
FLandscapeEditorCustomNodeBuilder_TargetLayers::GenerateRow::__anonaf73928b0c02(UObject* InObject)
```

Лямбда AST · строки 1513–1521

```
1512 Захват лямбды — [Target]
1515 Если ((Target->TargetType == ELandscapeToolTargetType::Weightmap) && (Target->LayerInfoObj != nullptr))
1517   Объявляет — UAssetEditorSubsystem* AssetEditorSubsystem = GEditor->GetEditorSubsystem<UAssetEditorSubsystem>();
1518   Возвращает AssetEditorSubsystem->OpenEditorForAsset(Target->LayerInfoObj.Get())
1520 Возвращает false
```

<a id="sym-1050638"></a>

## FLandscapeEditorCustomNodeBuilder_TargetLayers::GenerateRow::__anonaf73928b0d02

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_TargetLayers.cpp, строка 1569 · function

```
FLandscapeEditorCustomNodeBuilder_TargetLayers::GenerateRow::__anonaf73928b0d02(const FText& InNewText, FText& OutErrorMessage)
```

Лямбда AST · строки 1569–1597

```
1568 Захват лямбды — [Target]
1570 Объявляет — const FName NewName(InNewText.ToString());
1572 Если (Target->LayerName == NewName)
1574   Возвращает true
1577 Если (NewName == UMaterialExpressionLandscapeVisibilityMask::ParameterName)
1579   Записывает в OutErrorMessage значение LOCTEXT("LandscapeTargetLayer_RenameFailed_ReservedName", "This target layer name is reserved for internal usage")
1580   Возвращает false
1583 Если (NewName.IsNone())
1585   Записывает в OutErrorMessage значение LOCTEXT("LandscapeTargetLayer_RenameFailed_EmptyName", "Target layer name cannot be empty")
1586   Возвращает false
1589 Объявляет — ALandscape* Landscape = Cast<ALandscape>(Target->Owner);
1590 Если (Landscape->HasTargetLayer(NewName))
1592   Записывает в OutErrorMessage значение LOCTEXT("LandscapeTargetLayer_RenameFailed_AlreadyExists", "This target layer name already exists")
1593   Возвращает false
1596 Возвращает true
```

<a id="sym-1050639"></a>

## FLandscapeEditorCustomNodeBuilder_TargetLayers::GenerateRow::__anonaf73928b0e02

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_TargetLayers.cpp, строка 1599 · function

```
FLandscapeEditorCustomNodeBuilder_TargetLayers::GenerateRow::__anonaf73928b0e02(const FText& Text, ETextCommit::Type Type)
```

Лямбда AST · строки 1599–1621

```
1598 Захват лямбды — [Target]
1600 Объявляет — const FName NewName(Text.ToString());
1601 Если (Target->LayerName == NewName)
1603   Завершает вызов без значения
1606 Объявляет — FScopedTransaction Transaction(LOCTEXT("LandscapeTargetLayer_Rename", "Rename Target Layer"));
1607 Объявляет — ALandscape* Landscape = Cast<ALandscape>(Target->Owner);
1609 Объявляет — const TMap<FName, FLandscapeTargetLayerSettings>& TargetLayers = Landscape->GetTargetLayers();
1610 Вызывает Landscape->RemoveTargetLayer(FName(Target->TargetLayerDisplayName.ToString()))
1612 Записывает в Target->TargetLayerDisplayName значение Text
1613 Записывает в Target->LayerName значение FName(Text.ToString())
1614 Вызывает Landscape->AddTargetLayer(Target->LayerName, FLandscapeTargetLayerSettings())
1616 Вызывает Target->LandscapeInfo->UpdateLayerInfoMap()
1617 Если (FEdModeLandscape* LandscapeEdMode = GetEditorMode())
1619   Вызывает LandscapeEdMode->UpdateTargetList()
```

<a id="sym-1050640"></a>

## FLandscapeEditorCustomNodeBuilder_TargetLayers::HandleDragDetected

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_TargetLayers.cpp, строка 1746 · function

```
END_SLATE_FUNCTION_BUILD_OPTIMIZATION FReply FLandscapeEditorCustomNodeBuilder_TargetLayers::HandleDragDetected(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent,int32 SlotIndex,SVerticalBox::FSlot * Slot)
```

AST · строки 1746–1768

```
1748 Объявляет — FEdModeLandscape* LandscapeEdMode = GetEditorMode();
1750 Если (LandscapeEdMode != nullptr)
1753   Объявляет — TArray<TSharedRef<FLandscapeTargetListInfo>> TargetDisplayList = PrepareTargetLayerList(/*bInSort =*/ true, /*bInFilter = */true);
1754   Если (TargetDisplayList.IsValidIndex(SlotIndex))
1756     Если (const TArray<FName>* TargetDisplayOrderList = LandscapeEdMode->GetTargetDisplayOrderList())
1758       Объявляет — TSharedPtr<SWidget> Row = GenerateRow(TargetDisplayList[SlotIndex]);
1759       Если (Row.IsValid())
1761         Возвращает FReply::Handled().BeginDragDrop(FTargetLayerDragDropOp::New(SlotIndex, Slot, Row))
1767 Возвращает FReply::Unhandled()
```

<a id="sym-1050641"></a>

## FLandscapeEditorCustomNodeBuilder_TargetLayers::HandleCanAcceptDrop

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_TargetLayers.cpp, строка 1770 · function

```
TOptional<SDragAndDropVerticalBox::EItemDropZone> FLandscapeEditorCustomNodeBuilder_TargetLayers::HandleCanAcceptDrop(const FDragDropEvent & DragDropEvent,SDragAndDropVerticalBox::EItemDropZone DropZone,int32 SlotIndex,SVerticalBox::FSlot * Slot)
```

AST · строки 1770–1780

```
1772 Объявляет — TSharedPtr<FTargetLayerDragDropOp> DragDropOperation = DragDropEvent.GetOperationAs<FTargetLayerDragDropOp>();
1774 Если (DragDropOperation.IsValid())
1776   Возвращает DropZone
1779 Возвращает TOptional<SDragAndDropVerticalBox::EItemDropZone>()
```

<a id="sym-1050642"></a>

## FLandscapeEditorCustomNodeBuilder_TargetLayers::HandleAcceptDrop

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_TargetLayers.cpp, строка 1782 · function

```
FReply FLandscapeEditorCustomNodeBuilder_TargetLayers::HandleAcceptDrop(FDragDropEvent const & DragDropEvent,SDragAndDropVerticalBox::EItemDropZone DropZone,int32 SlotIndex,SVerticalBox::FSlot * Slot)
```

AST · строки 1782–1814

```
1784 Объявляет — TSharedPtr<FTargetLayerDragDropOp> DragDropOperation = DragDropEvent.GetOperationAs<FTargetLayerDragDropOp>();
1786 Если (DragDropOperation.IsValid())
1788   Объявляет — FEdModeLandscape* LandscapeEdMode = GetEditorMode();
1790   Если (LandscapeEdMode != nullptr)
1793     Объявляет — TArray<TSharedRef<FLandscapeTargetListInfo>> TargetDisplayList = PrepareTargetLayerList(/*bInSort =*/ true, /*bInFilter = */true);
1795     Если (TargetDisplayList.IsValidIndex(DragDropOperation->SlotIndexBeingDragged) && TargetDisplayList.IsValidIndex(SlotIndex))
1797       Объявляет — const FName TargetLayerNameBeingDragged = TargetDisplayList[DragDropOperation->SlotIndexBeingDragged]->GetLayerName();
1798       Объявляет — const FName DestinationTargetLayerName = TargetDisplayList[SlotIndex]->GetLayerName();
1799       Если (const TArray<FName>* TargetDisplayOrderList = LandscapeEdMode->GetTargetDisplayOrderList())
1801         Объявляет — int32 StartingLayerIndex = TargetDisplayOrderList->Find(TargetLayerNameBeingDragged);
1802         Объявляет — int32 DestinationLayerIndex = TargetDisplayOrderList->Find(DestinationTargetLayerName);
1803         Если (StartingLayerIndex != INDEX_NONE && DestinationLayerIndex != INDEX_NONE)
1805           Вызывает LandscapeEdMode->MoveTargetLayerDisplayOrder(StartingLayerIndex, DestinationLayerIndex)
1806           Возвращает FReply::Handled()
1813 Возвращает FReply::Unhandled()
```

<a id="sym-1050643"></a>

## FLandscapeEditorCustomNodeBuilder_TargetLayers::GetTargetLayerIsSelected

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_TargetLayers.cpp, строка 1816 · function

```
bool FLandscapeEditorCustomNodeBuilder_TargetLayers::GetTargetLayerIsSelected(const TSharedRef<FLandscapeTargetListInfo> Target)
```

AST · строки 1816–1828

```
1818 Объявляет — FEdModeLandscape* LandscapeEdMode = GetEditorMode();
1819 Если (LandscapeEdMode)
1821   Возвращает LandscapeEdMode->CurrentToolTarget.TargetType == Target->TargetType && LandscapeEdMode->CurrentToolTarget.LayerName == Target->LayerName && LandscapeEdMode->CurrentToolTarget.LayerInfo == Target->LayerInfoObj
1827 Возвращает false
```

<a id="sym-1050644"></a>

## FLandscapeEditorCustomNodeBuilder_TargetLayers::GetTargetLayerActionType

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_TargetLayers.cpp, строка 1830 · function

```
ELandscapeTargetLayerActionType FLandscapeEditorCustomNodeBuilder_TargetLayers::GetTargetLayerActionType(const TSharedRef<FLandscapeTargetListInfo> Target)
```

AST · строки 1830–1839

```
1832 Объявляет — FEdModeLandscape* LandscapeEdMode = GetEditorMode();
1833 Если (LandscapeEdMode == nullptr)
1835   Возвращает ELandscapeTargetLayerActionType::None
1838 Возвращает LandscapeEdMode->GetEstimatedTargetLayerActionType(Target)
```

<a id="sym-1050645"></a>

## FLandscapeEditorCustomNodeBuilder_TargetLayers::GetTargetLayerActionTypeBrush

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_TargetLayers.cpp, строка 1841 · function

```
const FSlateBrush * FLandscapeEditorCustomNodeBuilder_TargetLayers::GetTargetLayerActionTypeBrush(const TSharedRef<FLandscapeTargetListInfo> Target)
```

AST · строки 1841–1858

```
1843 Выбор ветви — switch (GetTargetLayerActionType(Target))
1845   Ветка ELandscapeTargetLayerActionType::Normal
1847     Возвращает FAppStyle::GetBrush("LandscapeEditor.Brush.Action_Regular")
1849   Ветка ELandscapeTargetLayerActionType::Inverted
1851     Возвращает FAppStyle::GetBrush("LandscapeEditor.Brush.Action_Inverse")
1853   Ветка default
1854     Выходит из ближайшего цикла или switch — break;
1857 Возвращает nullptr
```

<a id="sym-1050646"></a>

## FLandscapeEditorCustomNodeBuilder_TargetLayers::GetTargetLayerBlendGroupStripColor

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_TargetLayers.cpp, строка 1860 · function

```
FLinearColor FLandscapeEditorCustomNodeBuilder_TargetLayers::GetTargetLayerBlendGroupStripColor(const TSharedRef<FLandscapeTargetListInfo> Target)
```

AST · строки 1860–1880

```
1862 Объявляет — FLinearColor Color = FLinearColor::Gray;
1863 Если (Target->LandscapeInfo.IsValid() && Target->LayerInfoObj.IsValid())
1865   Объявляет — TOptional<FTargetLayerBlendGroup> BlendGroup = Target->LandscapeInfo->GetBlendGroupForTargetLayer(Target->LayerInfoObj.Get());
1866   Если (BlendGroup.IsSet())
1869     Объявляет — const FString BlendGroupName = BlendGroup->GetName().ToString();
1870     Объявляет — uint32 Hash = FCrc::TypeCrc32<uint32>(static_cast<uint32>(BlendGroup->GetBlendMethod()));
1871     Записывает в Hash значение FCrc::MemCrc32(*BlendGroupName, BlendGroupName.Len() * sizeof(BlendGroupName[0]), Hash)
1873     Объявляет — const uint8 H = Hash & 0xFF;
1874     Объявляет — const uint8 S = 128 + ((Hash >> 8) & 0x7F);
1875     Объявляет — const uint8 V = 128 + ((Hash >> 16) & 0x7F);
1876     Возвращает FLinearColor::MakeFromHSV8(H, S, V)
1879 Возвращает Color
```

<a id="sym-1050647"></a>

## FLandscapeEditorCustomNodeBuilder_TargetLayers::GetTargetLayerBlendGroupStripVisibility

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_TargetLayers.cpp, строка 1882 · function

```
EVisibility FLandscapeEditorCustomNodeBuilder_TargetLayers::GetTargetLayerBlendGroupStripVisibility(const TSharedRef<FLandscapeTargetListInfo> Target)
```

AST · строки 1882–1894

```
1884 Объявляет — EVisibility Visibility = EVisibility::Collapsed;
1885 Если (Target->LandscapeInfo.IsValid() && Target->LayerInfoObj.IsValid())
1887   Объявляет — TOptional<FTargetLayerBlendGroup> BlendGroup = Target->LandscapeInfo->GetBlendGroupForTargetLayer(Target->LayerInfoObj.Get());
1888   Если (BlendGroup.IsSet())
1890     Записывает в Visibility значение EVisibility::Visible
1893 Возвращает Visibility
```

<a id="sym-1050648"></a>

## FLandscapeEditorCustomNodeBuilder_TargetLayers::OnTargetSelectionChanged

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_TargetLayers.cpp, строка 1896 · function

```
void FLandscapeEditorCustomNodeBuilder_TargetLayers::OnTargetSelectionChanged(const TSharedRef<FLandscapeTargetListInfo> Target)
```

AST · строки 1896–1912

```
1898 Объявляет — FEdModeLandscape* LandscapeEdMode = GetEditorMode();
1899 Если (LandscapeEdMode)
1901   Записывает в LandscapeEdMode->CurrentToolTarget.TargetType значение Target->TargetType
1902   Если (Target->TargetType == ELandscapeToolTargetType::Heightmap)
1904     Вызывает checkSlow(Target->LayerInfoObj == nullptr)
1905     Вызывает LandscapeEdMode->SetCurrentTargetLayer(NAME_None, nullptr)
1907   Иначе
1909     Вызывает LandscapeEdMode->SetCurrentTargetLayer(Target->LayerName, Target->LayerInfoObj)
```

<a id="sym-1050649"></a>

## FLandscapeEditorCustomNodeBuilder_TargetLayers::OnTargetLayerContextMenuOpening

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_TargetLayers.cpp, строка 1914 · function

```
TSharedPtr<SWidget> FLandscapeEditorCustomNodeBuilder_TargetLayers::OnTargetLayerContextMenuOpening(const TSharedRef<FLandscapeTargetListInfo> Target,const int32 InLayerIndex)
```

AST · строки 1914–1969

```
1916 Объявляет — FMenuBuilder MenuBuilder(true, nullptr);
1918 Вызывает MenuBuilder.BeginSection("LandscapeEditorLayerActions", LOCTEXT("LayerContextMenu.Heading", "Layer Actions"))
1920 Если (FEdModeLandscape* LandscapeEdMode = GetEditorMode())
1922   Объявляет — FUIAction LandscapeHeightmapChangeToolsAction = FUIAction(FExecuteAction::CreateStatic(&FLandscapeEditorCustomNodeBuilder_TargetLayers::OnHeightmapLayerContextMenu, Target));
1923   Вызывает MenuBuilder.AddMenuEntry(LOCTEXT("LayerContextMenu.ImportExport", "Import From/Export To File..."), LOCTEXT("LayerContextMenu.ImportExportToolTip", "Opens the Landscape Import tool in order to import / export layers from / to external files."), FSlateIcon(), LandscapeHeightmapChangeToolsAction)
1926   Если (Target->TargetType == ELandscapeToolTargetType::Weightmap && InLayerIndex != INDEX_NONE)
1929     Объявляет — FUIAction RebuildAction = FUIAction(FExecuteAction::CreateStatic(&FLandscapeEditorCustomNodeBuilder_TargetLayers::OnRebuildMICs, Target));
1930     Вызывает MenuBuilder.AddMenuEntry(LOCTEXT("LayerContextMenu.Rebuild", "Rebuild Materials"), LOCTEXT("LayerContextMenu.Rebuild_Tooltip", "Rebuild material instances used for this landscape."), FSlateIcon(), RebuildAction)
1933     Объявляет — FUIAction RenameAction = FUIAction(FExecuteAction::CreateSP(this, &FLandscapeEditorCustomNodeBuilder_TargetLayers::OnRenameLayer, InLayerIndex));
1934     Вызывает MenuBuilder.AddMenuEntry(LOCTEXT("LayerContextMenu.Rename", "Rename Layer"), LOCTEXT("LayerContextMenu.Rename_Tooltip", "Rename this target layer."), FSlateIcon(), RenameAction)
1937     Вызывает MenuBuilder.AddMenuSeparator()
1940     Объявляет — FUIAction FillAction = FUIAction(FExecuteAction::CreateStatic(&FLandscapeEditorCustomNodeBuilder_TargetLayers::OnFillLayer, Target), FCanExecuteAction::CreateLambda([Target]() { return Target->LayerInfoObj != nullptr; }));
1946     Вызывает MenuBuilder.AddMenuEntry(LOCTEXT("LayerContextMenu.Fill", "Fill Layer"), LOCTEXT("LayerContextMenu.Fill_Tooltip", "Fills this layer to 100% across the entire landscape. If this is a weight-blended layer, all other weight-blended layers will be cleared."), FSlateIcon(), FillAction)
1953   Объявляет — TAttribute<FText> CanClearLayerToolTipText = MakeAttributeSPLambda(this, [this, Target] {FText Reason; CanClearLayer(Target, Reason); return Reason; });
1954   Объявляет — FUIAction ClearAction = FUIAction(FExecuteAction::CreateStatic(&FLandscapeEditorCustomNodeBuilder_TargetLayers::OnClearLayer, Target), FCanExecuteAction::CreateSPLambda(this, [this, Target] {FText Reason; return CanClearLayer(Target, Reason); }));
1957   Объявляет — const ELandscapeToolTargetTypeFlags TargetTypeFlags = UE::Landscape::GetLandscapeToolTargetTypeAsFlags(Target->TargetType);
1958   Объявляет — const FText& TargetTypeText = FText::FromString(UE::Landscape::GetLandscapeToolTargetTypeFlagsAsString(TargetTypeFlags));
1960   Вызывает MenuBuilder.AddMenuEntry(FText::Format(LOCTEXT("LayerContextMenu.ClearLayer", "Clear {0} Layer"), TargetTypeText), CanClearLayerToolTipText, FSlateIcon(), ClearAction)
1966 Вызывает MenuBuilder.EndSection()
1968 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-1050650"></a>

## FLandscapeEditorCustomNodeBuilder_TargetLayers::OnTargetLayerContextMenuOpening::__anonaf73928b0f02

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_TargetLayers.cpp, строка 1942 · function

```
FLandscapeEditorCustomNodeBuilder_TargetLayers::OnTargetLayerContextMenuOpening::__anonaf73928b0f02()
```

Лямбда AST · строки 1942–1944

```
1941 Захват лямбды — [Target]
1943 Возвращает Target->LayerInfoObj != nullptr
```

<a id="sym-1050651"></a>

## FLandscapeEditorCustomNodeBuilder_TargetLayers::OnTargetLayerContextMenuOpening::__anonaf73928b1002

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_TargetLayers.cpp, строка 1953 · function

```
FLandscapeEditorCustomNodeBuilder_TargetLayers::OnTargetLayerContextMenuOpening::__anonaf73928b1002
```

Лямбда AST · строки 1953–1953

```
1953 Захват лямбды — [this, Target]
1953 Объявляет — FText Reason;
1953 Вызывает CanClearLayer(Target, Reason)
1953 Возвращает Reason
```

<a id="sym-1050652"></a>

## FLandscapeEditorCustomNodeBuilder_TargetLayers::OnTargetLayerContextMenuOpening::__anonaf73928b1102

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_TargetLayers.cpp, строка 1955 · function

```
FLandscapeEditorCustomNodeBuilder_TargetLayers::OnTargetLayerContextMenuOpening::__anonaf73928b1102
```

Лямбда AST · строки 1955–1955

```
1955 Захват лямбды — [this, Target]
1955 Объявляет — FText Reason;
1955 Возвращает CanClearLayer(Target, Reason)
```

<a id="sym-1050653"></a>

## FLandscapeEditorCustomNodeBuilder_TargetLayers::OnExportLayer

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_TargetLayers.cpp, строка 1971 · function

```
void FLandscapeEditorCustomNodeBuilder_TargetLayers::OnExportLayer(const TSharedRef<FLandscapeTargetListInfo> Target)
```

AST · строки 1971–2033

```
1973 Объявляет — FEdModeLandscape* LandscapeEdMode = GetEditorMode();
1974 Если (LandscapeEdMode)
1976   Вызывает check(!LandscapeEdMode->IsGridBased())
1977   Объявляет — IDesktopPlatform* DesktopPlatform = FDesktopPlatformModule::Get();
1979   Объявляет — ULandscapeInfo* LandscapeInfo = Target->LandscapeInfo.Get();
1980   Объявляет — ULandscapeLayerInfoObject* LayerInfoObj = Target->LayerInfoObj.Get();
1983   Объявляет — FString SaveDialogTitle;
1984   Объявляет — FString DefaultFileName;
1985   Объявляет — const TCHAR* FileTypes = nullptr;
1987   Объявляет — ILandscapeEditorModule& LandscapeEditorModule = FModuleManager::GetModuleChecked<ILandscapeEditorModule>("LandscapeEditor");
1989   Если (Target->TargetType == ELandscapeToolTargetType::Heightmap)
1991     Записывает в SaveDialogTitle значение LOCTEXT("ExportHeightmap", "Export Landscape Heightmap").ToString()
1992     Записывает в DefaultFileName значение TEXT("Heightmap")
1993     Записывает в FileTypes значение LandscapeEditorModule.GetHeightmapExportDialogTypeString()
1995   Иначе
1997     Вызывает check(LayerInfoObj != nullptr)
1998     Записывает в SaveDialogTitle значение FText::Format(LOCTEXT("ExportLayer", "Export Landscape Layer: {0}"), FText::FromName(LayerInfoObj->GetLayerName())).ToString()
1999     Записывает в DefaultFileName значение LayerInfoObj->GetLayerName().ToString()
2000     Записывает в FileTypes значение LandscapeEditorModule.GetWeightmapExportDialogTypeString()
2004   Объявляет — TArray<FString> SaveFilenames;
2005   Объявляет — bool bOpened = DesktopPlatform->SaveFileDialog( FSlateApplication::Get().FindBestParentWindowHandleForDialogs(nullptr), *SaveDialogTitle, *LandscapeEdMode->UISettings->LastImportPath, *DefaultFileName, FileTypes, EFileDialogFlags::None, SaveFilenames );
2015   Если (bOpened)
2017     Объявляет — const FString& SaveFilename(SaveFilenames[0]);
2018     Записывает в LandscapeEdMode->UISettings->LastImportPath значение FPaths::GetPath(SaveFilename)
2021     Если (Target->TargetType == ELandscapeToolTargetType::Heightmap)
2023       Вызывает LandscapeInfo->ExportHeightmap(SaveFilename)
2025     Иначе
2027       Вызывает LandscapeInfo->ExportLayer(LayerInfoObj, SaveFilename)
2030     Вызывает Target->SetReimportFilePath(SaveFilename)
```

<a id="sym-1050654"></a>

## FLandscapeEditorCustomNodeBuilder_TargetLayers::OnImportLayer

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_TargetLayers.cpp, строка 2035 · function

```
void FLandscapeEditorCustomNodeBuilder_TargetLayers::OnImportLayer(const TSharedRef<FLandscapeTargetListInfo> Target)
```

AST · строки 2035–2090

```
2037 Объявляет — FEdModeLandscape* LandscapeEdMode = GetEditorMode();
2038 Если (LandscapeEdMode)
2040   Вызывает check(!LandscapeEdMode->IsGridBased())
2041   Объявляет — IDesktopPlatform* DesktopPlatform = FDesktopPlatformModule::Get();
2043   Объявляет — ULandscapeInfo* LandscapeInfo = Target->LandscapeInfo.Get();
2044   Объявляет — ULandscapeLayerInfoObject* LayerInfoObj = Target->LayerInfoObj.Get();
2047   Объявляет — FString OpenDialogTitle;
2048   Объявляет — FString DefaultFileName;
2049   Объявляет — const TCHAR* FileTypes = nullptr;
2051   Объявляет — ILandscapeEditorModule& LandscapeEditorModule = FModuleManager::GetModuleChecked<ILandscapeEditorModule>("LandscapeEditor");
2053   Если (Target->TargetType == ELandscapeToolTargetType::Heightmap)
2055     Записывает в OpenDialogTitle значение *LOCTEXT("ImportHeightmap", "Import Landscape Heightmap").ToString()
2056     Записывает в DefaultFileName значение TEXT("Heightmap.png")
2057     Записывает в FileTypes значение LandscapeEditorModule.GetHeightmapImportDialogTypeString()
2059   Иначе
2061     Вызывает check(LayerInfoObj != nullptr)
2062     Записывает в OpenDialogTitle значение *FText::Format(LOCTEXT("ImportLayer", "Import Landscape Layer: {0}"), FText::FromName(LayerInfoObj->GetLayerName())).ToString()
2063     Записывает в DefaultFileName значение *FString::Printf(TEXT("%s.png"), *(LayerInfoObj->GetLayerName().ToString()))
2064     Записывает в FileTypes значение LandscapeEditorModule.GetWeightmapImportDialogTypeString()
2068   Объявляет — TArray<FString> OpenFilenames;
2069   Объявляет — bool bOpened = DesktopPlatform->OpenFileDialog( FSlateApplication::Get().FindBestParentWindowHandleForDialogs(nullptr), *OpenDialogTitle, *LandscapeEdMode->UISettings->LastImportPath, *DefaultFileName, FileTypes, EFileDialogFlags::None, OpenFilenames );
2079   Если (bOpened)
2081     Объявляет — const FString& OpenFilename(OpenFilenames[0]);
2082     Записывает в LandscapeEdMode->UISettings->LastImportPath значение FPaths::GetPath(OpenFilename)
2085     Вызывает LandscapeEdMode->ImportData(*Target, OpenFilename)
2087     Вызывает Target->SetReimportFilePath(OpenFilename)
```

<a id="sym-1050655"></a>

## FLandscapeEditorCustomNodeBuilder_TargetLayers::OnReimportLayer

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_TargetLayers.cpp, строка 2092 · function

```
void FLandscapeEditorCustomNodeBuilder_TargetLayers::OnReimportLayer(const TSharedRef<FLandscapeTargetListInfo> Target)
```

AST · строки 2092–2100

```
2094 Объявляет — FEdModeLandscape* LandscapeEdMode = GetEditorMode();
2095 Если (LandscapeEdMode)
2097   Вызывает check(!LandscapeEdMode->IsGridBased())
2098   Вызывает LandscapeEdMode->ReimportData(*Target)
```

<a id="sym-1050656"></a>

## FLandscapeEditorCustomNodeBuilder_TargetLayers::OnHeightmapLayerContextMenu

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_TargetLayers.cpp, строка 2102 · function

```
void FLandscapeEditorCustomNodeBuilder_TargetLayers::OnHeightmapLayerContextMenu(const TSharedRef<FLandscapeTargetListInfo> Target)
```

AST · строки 2102–2109

```
2104 Объявляет — FEdModeLandscape* LandscapeEdMode = GetEditorMode();
2105 Если (LandscapeEdMode)
2107   Вызывает LandscapeEdMode->SetCurrentTool("ImportExport")
```

<a id="sym-1050657"></a>

## FLandscapeEditorCustomNodeBuilder_TargetLayers::OnRenameLayer

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_TargetLayers.cpp, строка 2111 · function

```
void FLandscapeEditorCustomNodeBuilder_TargetLayers::OnRenameLayer(const int32 InLayerIndex)
```

AST · строки 2111–2118

```
2114 Если (FEdModeLandscape* LandscapeEdMode = GetEditorMode(); (LandscapeEdMode != nullptr) && InlineTextBlocks.IsValidIndex(InLayerIndex) && InlineTextBlocks[InLayerIndex].IsValid())
2116   Вызывает InlineTextBlocks[InLayerIndex]->EnterEditingMode()
```

<a id="sym-1050658"></a>

## FLandscapeEditorCustomNodeBuilder_TargetLayers::OnFillLayer

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_TargetLayers.cpp, строка 2120 · function

```
void FLandscapeEditorCustomNodeBuilder_TargetLayers::OnFillLayer(const TSharedRef<FLandscapeTargetListInfo> Target)
```

AST · строки 2120–2134

```
2122 Объявляет — FScopedTransaction Transaction(LOCTEXT("Undo_FillLayer", "Filling Landscape Layer"));
2123 Если (Target->LandscapeInfo.IsValid() && Target->LayerInfoObj.IsValid())
2125   Объявляет — FLandscapeEditDataInterface LandscapeEdit(Target->LandscapeInfo.Get());
2127   Объявляет — FEdModeLandscape* LandscapeEdMode = GetEditorMode();
2128   Если (LandscapeEdMode)
2130     Объявляет — FScopedSetLandscapeEditingLayer Scope(LandscapeEdMode->GetLandscape(), LandscapeEdMode->GetCurrentLayerGuid(), [&] { LandscapeEdMode->RequestLayersContentUpdateForceAll(); });
2131     Вызывает LandscapeEdit.FillLayer(Target->LayerInfoObj.Get())
```

<a id="sym-1050659"></a>

## FLandscapeEditorCustomNodeBuilder_TargetLayers::OnFillLayer::__anonaf73928b1202

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_TargetLayers.cpp, строка 2130 · function

```
FLandscapeEditorCustomNodeBuilder_TargetLayers::OnFillLayer::__anonaf73928b1202
```

Лямбда AST · строки 2130–2130

```
2130 Захват лямбды — [&]
2130 Вызывает LandscapeEdMode->RequestLayersContentUpdateForceAll()
```

<a id="sym-1050660"></a>

## FLandscapeEditorCustomNodeBuilder_TargetLayers::OnClearLayer

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_TargetLayers.cpp, строка 2136 · function

```
void FLandscapeEditorCustomNodeBuilder_TargetLayers::OnClearLayer(const TSharedRef<FLandscapeTargetListInfo> Target)
```

AST · строки 2136–2168

```
2138 Объявляет — FEdModeLandscape* LandscapeEdMode = GetEditorMode();
2140 Если (LandscapeEdMode && Target->LandscapeInfo.IsValid())
2142   Объявляет — ALandscape* Landscape = LandscapeEdMode->GetLandscape();
2143   Объявляет — const ULandscapeEditLayerBase* EditLayer = LandscapeEdMode->GetLandscapeSelectedLayer();
2144   Если (Landscape != nullptr && EditLayer != nullptr)
2146     Объявляет — const FScopedTransaction Transaction(FText::Format(LOCTEXT("Landscape_TargetLayers_Clear", "Clear Edit Layer {0} Data"), UEnum::GetDisplayValueAsText(Target->TargetType)));
2148     Выбор ветви — switch (Target->TargetType)
2150       Ветка ELandscapeToolTargetType::Weightmap
2151         Вызывает Landscape->ClearPaintLayer(LandscapeEdMode->GetSelectedEditLayerIndex(), Target->LayerInfoObj.Get())
2152         Выходит из ближайшего цикла или switch — break;
2153       Ветка ELandscapeToolTargetType::Heightmap
2154       Ветка ELandscapeToolTargetType::Visibility
2155         Вызывает Landscape->ClearEditLayer(LandscapeEdMode->GetSelectedEditLayerIndex(), /*InComponents =*/nullptr, UE::Landscape::GetLandscapeToolTargetTypeAsFlags(Target->TargetType))
2156         Выходит из ближайшего цикла или switch — break;
2157       Ветка default
2158         Вызывает check(false)
2159         Завершает вызов без значения
2162     Если (Target->TargetType == ELandscapeToolTargetType::Weightmap || Target->TargetType == ELandscapeToolTargetType::Visibility)
2164       Вызывает LandscapeEdMode->RequestUpdateLayerUsageInformation()
```

<a id="sym-1050661"></a>

## FLandscapeEditorCustomNodeBuilder_TargetLayers::CanClearLayer

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_TargetLayers.cpp, строка 2170 · function

```
bool FLandscapeEditorCustomNodeBuilder_TargetLayers::CanClearLayer(const TSharedRef<FLandscapeTargetListInfo> Target,FText & OutToolTip)
```

AST · строки 2170–2197

```
2172 Объявляет — FEdModeLandscape* LandscapeEdMode = GetEditorMode();
2173 Если (LandscapeEdMode && Target->LandscapeInfo.IsValid())
2175   Объявляет — const ULandscapeEditLayerBase* EditLayer = LandscapeEdMode->GetLandscapeSelectedLayer();
2177   Выбор ветви — switch (Target->TargetType)
2179     Ветка ELandscapeToolTargetType::Heightmap
2180       Записывает в OutToolTip значение LOCTEXT("LayerContextMenu.Clear_HeightmapTooltip", "Clears all sculpting heightmap data for this edit layer.")
2181       Выходит из ближайшего цикла или switch — break;
2182     Ветка ELandscapeToolTargetType::Visibility
2183       Записывает в OutToolTip значение LOCTEXT("LayerContextMenu.Clear_VisibilityLayerTooltip", "Removes all holes painted in the visibility for this edit layer.")
2184       Выходит из ближайшего цикла или switch — break;
2185     Ветка ELandscapeToolTargetType::Weightmap
2186       Записывает в OutToolTip значение LOCTEXT("LayerContextMenu.Clear_TargetLayerTooltip", "Clears this target layer to 0% across the entire landscape. If this is a weight-blended layer, other weight-blended layers will be adjusted to compensate.")
2187       Возвращает LandscapeEdMode->CanEditTargetLayer(&OutToolTip, Target->LayerInfoObj.Get(), EditLayer)
2188     Ветка default
2189       Вызывает check(false)
2190       Возвращает false
2193   Вызывает check(OutToolTip.ToString() != FString())
2194   Возвращает LandscapeEdMode->CanEditLayer(&OutToolTip, EditLayer)
2196 Возвращает false
```

<a id="sym-1050662"></a>

## FLandscapeEditorCustomNodeBuilder_TargetLayers::OnRebuildMICs

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_TargetLayers.cpp, строка 2199 · function

```
void FLandscapeEditorCustomNodeBuilder_TargetLayers::OnRebuildMICs(const TSharedRef<FLandscapeTargetListInfo> Target)
```

AST · строки 2199–2205

```
2201 Если (Target->LandscapeInfo.IsValid())
2203   Вызывает Target->LandscapeInfo.Get()->UpdateAllComponentMaterialInstances(/*bInvalidateCombinationMaterials = */true)
```

<a id="sym-1050663"></a>

## FLandscapeEditorCustomNodeBuilder_TargetLayers::ShouldFilterLayerInfo

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_TargetLayers.cpp, строка 2208 · function

```
bool FLandscapeEditorCustomNodeBuilder_TargetLayers::ShouldFilterLayerInfo(const FAssetData & AssetData,FName LayerName)
```

AST · строки 2208–2218

```
2210 Объявляет — const FName LayerNameMetaData = AssetData.GetTagValueRef<FName>("LayerName");
2211 Если (!LayerNameMetaData.IsNone())
2213   Возвращает LayerNameMetaData != LayerName
2216 Объявляет — ULandscapeLayerInfoObject* LayerInfo = CastChecked<ULandscapeLayerInfoObject>(AssetData.GetAsset());
2217 Возвращает LayerInfo->GetLayerName() != LayerName
```

<a id="sym-1050664"></a>

## FLandscapeEditorCustomNodeBuilder_TargetLayers::OnTargetLayerSetObject

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_TargetLayers.cpp, строка 2220 · function

```
void FLandscapeEditorCustomNodeBuilder_TargetLayers::OnTargetLayerSetObject(const FAssetData & AssetData,const TSharedRef<FLandscapeTargetListInfo> Target)
```

AST · строки 2220–2299

```
2222 Объявляет — FScopedTransaction Transaction(LOCTEXT("Undo_AssignTargetLayer", "Assigning Asset to Target Layer"));
2224 Объявляет — UObject* Object = AssetData.GetAsset();
2227 Если (Object == nullptr)
2229   Объявляет — ULandscapeInfo* LandscapeInfo = Target->LandscapeInfo.Get();
2230   Объявляет — ALandscape* LandscapeActor = LandscapeInfo->LandscapeActor.Get();
2232   Объявляет — int32 Index = LandscapeInfo->GetLayerInfoIndex(Target->LayerName, Target->Owner.Get());
2233   Если (ensure(Index != INDEX_NONE))
2235     Объявляет — FLandscapeInfoLayerSettings& LayerSettings = LandscapeInfo->Layers[Index];
2236     Вызывает LandscapeInfo->ReplaceLayer(LayerSettings.LayerInfoObj, nullptr)
2239   Если (FEdModeLandscape* LandscapeEdMode = GetEditorMode())
2241     Записывает в LandscapeEdMode->CurrentToolTarget.TargetType значение Target->TargetType
2242     Вызывает LandscapeEdMode->SetCurrentTargetLayer(Target->LayerName, nullptr)
2243     Вызывает LandscapeInfo->UpdateLayerInfoMap()
2244     Вызывает LandscapeEdMode->UpdateTargetList()
2245     Завершает вызов без значения
2249 Объявляет — ULandscapeLayerInfoObject* SelectedLayerInfo = const_cast<ULandscapeLayerInfoObject*>(CastChecked<ULandscapeLayerInfoObject>(Object));
2251 Если (SelectedLayerInfo != Target->LayerInfoObj.Get())
2253   Если (ensure(SelectedLayerInfo->GetLayerName() == Target->GetLayerName()))
2255     Объявляет — ULandscapeInfo* LandscapeInfo = Target->LandscapeInfo.Get();
2256     Объявляет — ALandscape* LandscapeActor = LandscapeInfo->LandscapeActor.Get();
2258     Если (!LandscapeActor->HasTargetLayer(Target->GetLayerName()))
2260       Вызывает LandscapeActor->AddTargetLayer(Target->GetLayerName(), FLandscapeTargetLayerSettings(SelectedLayerInfo))
2263     Если (Target->LayerInfoObj.IsValid())
2265       Объявляет — int32 Index = LandscapeInfo->GetLayerInfoIndex(Target->LayerInfoObj.Get(), Target->Owner.Get());
2266       Если (ensure(Index != INDEX_NONE))
2268         Объявляет — FLandscapeInfoLayerSettings& LayerSettings = LandscapeInfo->Layers[Index];
2269         Вызывает LandscapeInfo->ReplaceLayer(LayerSettings.LayerInfoObj, SelectedLayerInfo)
2272         Вызывает check(LandscapeInfo->GetLayerInfoIndex(SelectedLayerInfo, Target->Owner.Get()) != INDEX_NONE)
2275     Иначе
2277       Объявляет — int32 Index = LandscapeInfo->GetLayerInfoIndex(Target->LayerName, Target->Owner.Get());
2278       Если (ensure(Index != INDEX_NONE))
2280         Объявляет — FLandscapeInfoLayerSettings& LayerSettings = LandscapeInfo->Layers[Index];
2281         Записывает в LayerSettings.LayerInfoObj значение SelectedLayerInfo
2283         Вызывает Target->LandscapeInfo->CreateTargetLayerSettingsFor(SelectedLayerInfo)
2287     Если (FEdModeLandscape* LandscapeEdMode = GetEditorMode())
2289       Записывает в LandscapeEdMode->CurrentToolTarget.TargetType значение Target->TargetType
2290       Вызывает LandscapeEdMode->SetCurrentTargetLayer(Target->LayerName, SelectedLayerInfo)
2291       Вызывает LandscapeEdMode->UpdateTargetList()
2294   Иначе
2296     Вызывает FMessageDialog::Open(EAppMsgType::Ok, LOCTEXT("Error_LayerNameMismatch", "Can't use this layer info because the layer name does not match"))
```

<a id="sym-1050665"></a>

## FLandscapeEditorCustomNodeBuilder_TargetLayers::GetTargetLayerInfoSelectorVisibility

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_TargetLayers.cpp, строка 2301 · function

```
EVisibility FLandscapeEditorCustomNodeBuilder_TargetLayers::GetTargetLayerInfoSelectorVisibility(const TSharedRef<FLandscapeTargetListInfo> Target)
```

AST · строки 2301–2309

```
2303 Если (Target->TargetType == ELandscapeToolTargetType::Weightmap)
2305   Возвращает EVisibility::Visible
2308 Возвращает EVisibility::Collapsed
```

<a id="sym-1050666"></a>

## FLandscapeEditorCustomNodeBuilder_TargetLayers::GetTargetLayerCreateEnabled

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_TargetLayers.cpp, строка 2311 · function

```
bool FLandscapeEditorCustomNodeBuilder_TargetLayers::GetTargetLayerCreateEnabled(const TSharedRef<FLandscapeTargetListInfo> Target)
```

AST · строки 2311–2319

```
2313 Если (!Target->LayerInfoObj.IsValid())
2315   Возвращает true
2318 Возвращает false
```

<a id="sym-1050667"></a>

## FLandscapeEditorCustomNodeBuilder_TargetLayers::OnTargetLayerCreateClicked

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_TargetLayers.cpp, строка 2321 · function

```
void FLandscapeEditorCustomNodeBuilder_TargetLayers::OnTargetLayerCreateClicked(const TSharedRef<FLandscapeTargetListInfo> Target)
```

AST · строки 2321–2346

```
2323 Вызывает check(!Target->LayerInfoObj.IsValid())
2325 Объявляет — FScopedTransaction Transaction(LOCTEXT("Undo_Create", "Creating New Landscape Layer"));
2327 Если (FEdModeLandscape* LandscapeEdMode = GetEditorMode())
2329   Объявляет — FName LayerName = Target->GetLayerName();
2330   Объявляет — FName FileName;
2331   Объявляет — FString PackageName = UE::Landscape::GetLayerInfoObjectPackageName(LayerName, LandscapeEdMode->GetTargetLayerAssetPackagePath(), FileName);
2333   Объявляет — TSharedRef<SDlgPickAssetPath> NewLayerDlg = SNew(SDlgPickAssetPath) .Title(LOCTEXT("CreateNewLayerInfo", "Create New Landscape Layer Info Object")) .DefaultAssetPath(FText::FromString(PackageName));
2338   Если (NewLayerDlg->ShowModal() != EAppReturnType::Cancel)
2340     Записывает в PackageName значение NewLayerDlg->GetAssetPath().ToString()
2341     Записывает в FileName значение FName(*NewLayerDlg->GetAssetName().ToString())
2343     Вызывает CreateTargetLayerInfoAsset(Target, PackageName, FileName.ToString())
```

<a id="sym-1050668"></a>

## FLandscapeEditorCustomNodeBuilder_TargetLayers::CreateTargetLayerInfoAsset

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_TargetLayers.cpp, строка 2348 · function

```
void FLandscapeEditorCustomNodeBuilder_TargetLayers::CreateTargetLayerInfoAsset(const TSharedRef<FLandscapeTargetListInfo> Target,const FString & PackageName,const FString & FileName)
```

AST · строки 2348–2379

```
2350 Если (FEdModeLandscape* LandscapeEdMode = GetEditorMode())
2352   Объявляет — const FName LayerName = Target->GetLayerName();
2354   Объявляет — ULandscapeLayerInfoObject* LayerInfo = UE::Landscape::CreateTargetLayerInfo(LayerName, PackageName, FileName);
2355   Если (LayerInfo == nullptr)
2357     Завершает вызов без значения
2360   Если (LandscapeEdMode->CurrentToolTarget.LayerName == Target->LayerName && LandscapeEdMode->CurrentToolTarget.LayerInfo == Target->LayerInfoObj)
2363     Вызывает LandscapeEdMode->SetCurrentTargetLayer(Target->LayerName, Target->LayerInfoObj)
2366   Записывает в Target->LayerInfoObj значение LayerInfo
2367   Вызывает Target->LandscapeInfo->CreateTargetLayerSettingsFor(LayerInfo)
2370   Объявляет — TArray<UObject*> Objects;
2371   Вызывает Objects.Add(LayerInfo)
2372   Вызывает GEditor->SyncBrowserToObjects(Objects)
2374   Объявляет — ALandscape* LandscapeActor = Target->LandscapeInfo->LandscapeActor.Get();
2375   Вызывает LandscapeActor->UpdateTargetLayer(FName(LayerName), FLandscapeTargetLayerSettings(LayerInfo))
2377   Вызывает LandscapeEdMode->UpdateTargetList()
```

<a id="sym-1050669"></a>

## FLandscapeEditorCustomNodeBuilder_TargetLayers::OnTargetLayerDeleteClicked

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_TargetLayers.cpp, строка 2381 · function

```
void FLandscapeEditorCustomNodeBuilder_TargetLayers::OnTargetLayerDeleteClicked(const TSharedRef<FLandscapeTargetListInfo> Target)
```

AST · строки 2381–2399

```
2383 Вызывает check(Target->LandscapeInfo.IsValid())
2385 Если (FMessageDialog::Open(EAppMsgType::YesNo, LOCTEXT("Prompt_DeleteLayer", "Are you sure you want to delete this layer?")) == EAppReturnType::Yes)
2387   Объявляет — FScopedTransaction Transaction(LOCTEXT("Undo_Delete", "Delete Layer"));
2389   Объявляет — FEdModeLandscape* LandscapeEdMode = GetEditorMode();
2390   Объявляет — FScopedSetLandscapeEditingLayer Scope(LandscapeEdMode ? LandscapeEdMode->GetLandscape() : nullptr, LandscapeEdMode ? LandscapeEdMode->GetCurrentLayerGuid() : FGuid());
2392   Вызывает Target->LandscapeInfo->DeleteLayer(Target->LayerInfoObj.Get(), Target->LayerName)
2394   Если (LandscapeEdMode)
2396     Вызывает LandscapeEdMode->UpdateTargetList()
```

<a id="sym-1050670"></a>

## FLandscapeEditorCustomNodeBuilder_TargetLayers::GetLayerUsageDebugColor

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_TargetLayers.cpp, строка 2401 · function

```
FSlateColor FLandscapeEditorCustomNodeBuilder_TargetLayers::GetLayerUsageDebugColor(const TSharedRef<FLandscapeTargetListInfo> Target)
```

AST · строки 2401–2408

```
2403 Если (GLandscapeViewMode == ELandscapeViewMode::LayerUsage && Target->TargetType != ELandscapeToolTargetType::Heightmap && ensure(Target->LayerInfoObj.IsValid()))
2405   Возвращает FSlateColor(Target->LayerInfoObj->GetLayerUsageDebugColor())
2407 Возвращает FSlateColor(FLinearColor(0, 0, 0, 0))
```

<a id="sym-1050671"></a>

## FLandscapeEditorCustomNodeBuilder_TargetLayers::GetDebugModeLayerUsageVisibility

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_TargetLayers.cpp, строка 2410 · function

```
EVisibility FLandscapeEditorCustomNodeBuilder_TargetLayers::GetDebugModeLayerUsageVisibility(const TSharedRef<FLandscapeTargetListInfo> Target)
```

AST · строки 2410–2418

```
2412 Если (GLandscapeViewMode == ELandscapeViewMode::LayerUsage && Target->TargetType != ELandscapeToolTargetType::Heightmap && Target->LayerInfoObj.IsValid())
2414   Возвращает EVisibility::Visible
2417 Возвращает EVisibility::Collapsed
```

<a id="sym-1050672"></a>

## FLandscapeEditorCustomNodeBuilder_TargetLayers::GetDebugModeLayerUsageVisibility_Invert

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_TargetLayers.cpp, строка 2420 · function

```
EVisibility FLandscapeEditorCustomNodeBuilder_TargetLayers::GetDebugModeLayerUsageVisibility_Invert(const TSharedRef<FLandscapeTargetListInfo> Target)
```

AST · строки 2420–2428

```
2422 Если (GLandscapeViewMode == ELandscapeViewMode::LayerUsage && Target->TargetType != ELandscapeToolTargetType::Heightmap && Target->LayerInfoObj.IsValid())
2424   Возвращает EVisibility::Collapsed
2427 Возвращает EVisibility::Visible
```

<a id="sym-1050673"></a>

## FLandscapeEditorCustomNodeBuilder_TargetLayers::GetLayersSubstractiveBlendVisibility

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_TargetLayers.cpp, строка 2430 · function

```
EVisibility FLandscapeEditorCustomNodeBuilder_TargetLayers::GetLayersSubstractiveBlendVisibility(const TSharedRef<FLandscapeTargetListInfo> Target)
```

AST · строки 2430–2442

```
2432 Объявляет — FEdModeLandscape* LandscapeEdMode = GetEditorMode();
2433 Если (LandscapeEdMode != nullptr && Target->TargetType == ELandscapeToolTargetType::Weightmap && Target->LayerInfoObj.IsValid())
2435   Если (ULandscapeEditLayerBase* EditLayer = LandscapeEdMode->GetEditLayer(LandscapeEdMode->GetSelectedEditLayerIndex()))
2437     Возвращает EVisibility::Visible
2441 Возвращает EVisibility::Collapsed
```

<a id="sym-1050674"></a>

## FLandscapeEditorCustomNodeBuilder_TargetLayers::IsLayersSubstractiveBlendChecked

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_TargetLayers.cpp, строка 2444 · function

```
ECheckBoxState FLandscapeEditorCustomNodeBuilder_TargetLayers::IsLayersSubstractiveBlendChecked(const TSharedRef<FLandscapeTargetListInfo> Target)
```

AST · строки 2444–2461

```
2446 Если (const FEdModeLandscape* LandscapeEdMode = GetEditorMode())
2448   Объявляет — ULandscapeEditLayerBase* EditLayer = LandscapeEdMode->GetEditLayer(LandscapeEdMode->GetSelectedEditLayerIndex());
2449   Если (EditLayer && Target->LayerInfoObj.IsValid())
2451     Объявляет — const bool* AllocationBlend = EditLayer->GetWeightmapLayerAllocationBlend().Find(Target.Get().LayerInfoObj.Get());
2453     Если (AllocationBlend != nullptr)
2455       Возвращает (*AllocationBlend) ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
2460 Возвращает ECheckBoxState::Unchecked
```

<a id="sym-1050675"></a>

## FLandscapeEditorCustomNodeBuilder_TargetLayers::OnLayersSubstractiveBlendChanged

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_TargetLayers.cpp, строка 2463 · function

```
void FLandscapeEditorCustomNodeBuilder_TargetLayers::OnLayersSubstractiveBlendChanged(ECheckBoxState NewCheckedState,const TSharedRef<FLandscapeTargetListInfo> Target)
```

AST · строки 2463–2474

```
2465 Если (const FEdModeLandscape* LandscapeEdMode = GetEditorMode())
2467   Объявляет — FScopedTransaction Transaction(LOCTEXT("Undo_SubtractiveBlend", "Set Subtractive Blend Layer"));
2468   Объявляет — ULandscapeEditLayerBase* EditLayer = LandscapeEdMode->GetEditLayer(LandscapeEdMode->GetSelectedEditLayerIndex());
2469   Если (EditLayer != nullptr)
2471     Вызывает EditLayer->AddOrUpdateWeightmapAllocationLayerBlend(Target.Get().LayerInfoObj.Get(), NewCheckedState == ECheckBoxState::Checked, /*bInModify =*/true)
```

<a id="sym-1050676"></a>

## FLandscapeEditorCustomNodeBuilder_TargetLayers::GetDebugModeColorChannelVisibility

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_TargetLayers.cpp, строка 2476 · function

```
EVisibility FLandscapeEditorCustomNodeBuilder_TargetLayers::GetDebugModeColorChannelVisibility(const TSharedRef<FLandscapeTargetListInfo> Target)
```

AST · строки 2476–2484

```
2478 Если (GLandscapeViewMode == ELandscapeViewMode::DebugLayer && Target->TargetType != ELandscapeToolTargetType::Heightmap && Target->LayerInfoObj.IsValid())
2480   Возвращает EVisibility::Visible
2483 Возвращает EVisibility::Collapsed
```

<a id="sym-1050677"></a>

## FLandscapeEditorCustomNodeBuilder_TargetLayers::DebugModeColorChannelIsChecked

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_TargetLayers.cpp, строка 2486 · function

```
ECheckBoxState FLandscapeEditorCustomNodeBuilder_TargetLayers::DebugModeColorChannelIsChecked(const TSharedRef<FLandscapeTargetListInfo> Target,int32 Channel)
```

AST · строки 2486–2494

```
2488 Если (Target->DebugColorChannel == Channel)
2490   Возвращает ECheckBoxState::Checked
2493 Возвращает ECheckBoxState::Unchecked
```

<a id="sym-1050678"></a>

## FLandscapeEditorCustomNodeBuilder_TargetLayers::OnDebugModeColorChannelChanged

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_TargetLayers.cpp, строка 2496 · function

```
void FLandscapeEditorCustomNodeBuilder_TargetLayers::OnDebugModeColorChannelChanged(ECheckBoxState NewCheckedState,const TSharedRef<FLandscapeTargetListInfo> Target,int32 Channel)
```

AST · строки 2496–2528

```
2498 Если (NewCheckedState == ECheckBoxState::Checked)
2501   Если (ensure(Target->LayerInfoObj != nullptr))
2503     Объявляет — ULandscapeInfo* LandscapeInfo = Target->LandscapeInfo.Get();
2504     Объявляет — int32 Index = LandscapeInfo->GetLayerInfoIndex(Target->LayerInfoObj.Get(), Target->Owner.Get());
2505     Если (ensure(Index != INDEX_NONE))
2507       Цикл — for (auto It = LandscapeInfo->Layers.CreateIterator(); It; It++)
2509         Объявляет — FLandscapeInfoLayerSettings& LayerSettings = *It;
2510         Если (It.GetIndex() == Index)
2512           Записывает в LayerSettings.DebugColorChannel значение Channel
2514         Иначе
2516           Обновляет LayerSettings.DebugColorChannel операцией &= с ~Channel
2519       Вызывает LandscapeInfo->UpdateDebugColorMaterial()
2521       Если (FEdModeLandscape* LandscapeEdMode = GetEditorMode())
2523         Вызывает LandscapeEdMode->UpdateTargetList()
```

<a id="sym-1050679"></a>

## FLandscapeEditorCustomNodeBuilder_TargetLayers::GetTargetBlendMethodText

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_TargetLayers.cpp, строка 2530 · function

```
FText FLandscapeEditorCustomNodeBuilder_TargetLayers::GetTargetBlendMethodText(const TSharedRef<FLandscapeTargetListInfo> InTarget,bool bInIncludeBlendGroup)
```

AST · строки 2530–2550

```
2532 Объявляет — const ULandscapeLayerInfoObject* LayerInfo = InTarget->LayerInfoObj.Get();
2533 Если (LayerInfo == nullptr)
2535   Возвращает FText::GetEmpty()
2538 Объявляет — const UEnum* ModeEnum = StaticEnum<ELandscapeTargetLayerBlendMethod>();
2539 Вызывает check(ModeEnum != nullptr)
2540 Объявляет — FText Result = ModeEnum->GetDisplayNameTextByValue(static_cast<int64>(LayerInfo->GetBlendMethod()));
2541 Если (bInIncludeBlendGroup && (LayerInfo->GetBlendMethod() == ELandscapeTargetLayerBlendMethod::PremultipliedAlphaBlending) && !LayerInfo->GetBlendGroup().IsNone())
2543   Объявляет — FText BlendGroupName = GetTargetBlendGroupText(InTarget, /*bInAllowNoName = */false);
2544   Если (!BlendGroupName.IsEmpty())
2546     Записывает в Result значение FText::Format(LOCTEXT("PremultipliedAlphaBlendingBlendGroupName", "{0} ({1})"), Result, BlendGroupName)
2549 Возвращает Result
```

<a id="sym-1050680"></a>

## FLandscapeEditorCustomNodeBuilder_TargetLayers::GetTargetBlendGroupText

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_TargetLayers.cpp, строка 2552 · function

```
FText FLandscapeEditorCustomNodeBuilder_TargetLayers::GetTargetBlendGroupText(const TSharedRef<FLandscapeTargetListInfo> InTarget,bool bInAllowNoName)
```

AST · строки 2552–2575

```
2554 Объявляет — const ULandscapeLayerInfoObject* LayerInfo = InTarget->LayerInfoObj.Get();
2555 Если (LayerInfo == nullptr)
2557   Возвращает FText::GetEmpty()
2560 Объявляет — FName LayerGroupName;
2561 Если (LayerInfo->GetBlendMethod() == ELandscapeTargetLayerBlendMethod::PremultipliedAlphaBlending)
2563   Записывает в LayerGroupName значение LayerInfo->GetBlendGroup()
2566 Если (!LayerGroupName.IsNone())
2568   Возвращает FText::FromName(LayerGroupName)
2570 Иначе
2570   Если (bInAllowNoName)
2572     Возвращает LOCTEXT("UnnamedBlendGroupName", "(unnamed)")
2574 Возвращает FText::GetEmpty()
```

<a id="sym-1050681"></a>

## FLandscapeEditorCustomNodeBuilder_TargetLayers::GetTargetBlendMethodTooltipText

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_TargetLayers.cpp, строка 2577 · function

```
FText FLandscapeEditorCustomNodeBuilder_TargetLayers::GetTargetBlendMethodTooltipText(const TSharedRef<FLandscapeTargetListInfo> InTarget)
```

AST · строки 2577–2588

```
2579 Объявляет — const ULandscapeLayerInfoObject* LayerInfo = InTarget->LayerInfoObj.Get();
2580 Если (LayerInfo == nullptr)
2582   Возвращает FText::GetEmpty()
2585 Объявляет — const UEnum* ModeEnum = StaticEnum<ELandscapeTargetLayerBlendMethod>();
2586 Вызывает check(ModeEnum != nullptr)
2587 Возвращает ModeEnum->GetToolTipTextByIndex(ModeEnum->GetIndexByValue(static_cast<int64>(LayerInfo->GetBlendMethod())))
```

<a id="sym-1050682"></a>

## FLandscapeEditorCustomNodeBuilder_TargetLayers::GetTargetTextColor

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_TargetLayers.cpp, строка 2590 · function

```
FSlateColor FLandscapeEditorCustomNodeBuilder_TargetLayers::GetTargetTextColor(const TSharedRef<FLandscapeTargetListInfo> InTarget)
```

AST · строки 2590–2593

```
2592 Возвращает FLandscapeEditorCustomNodeBuilder_TargetLayers::GetTargetLayerIsSelected(InTarget) ? FStyleColors::ForegroundHover : FSlateColor::UseForeground()
```

<a id="sym-1050683"></a>

## SLandscapeEditorSelectableBorder::Construct

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_TargetLayers.cpp, строка 2597 · function

```
void SLandscapeEditorSelectableBorder::Construct(const FArguments & InArgs)
```

AST · строки 2597–2615

```
2599 Вызывает SBorder::Construct( SBorder::FArguments() .HAlign(InArgs._HAlign) .VAlign(InArgs._VAlign) .Padding(InArgs._Padding) .BorderImage(this, &SLandscapeEditorSelectableBorder::GetBorder) .Content() [ InArgs._Content.Widget ] )
2611 Записывает в OnContextMenuOpening значение InArgs._OnContextMenuOpening
2612 Записывает в OnSelected значение InArgs._OnSelected
2613 Записывает в IsSelected значение InArgs._IsSelected
2614 Записывает в OnDoubleClick значение InArgs._OnDoubleClick
```

<a id="sym-1050684"></a>

## SLandscapeEditorSelectableBorder::OnMouseButtonUp

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_TargetLayers.cpp, строка 2617 · function

```
FReply SLandscapeEditorSelectableBorder::OnMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 2617–2644

```
2619 Если (MyGeometry.IsUnderLocation(MouseEvent.GetScreenSpacePosition()))
2621   Если (MouseEvent.GetEffectingButton() == EKeys::LeftMouseButton && OnSelected.IsBound())
2624     Вызывает OnSelected.Execute()
2626     Возвращает FReply::Handled().ReleaseMouseCapture()
2628   Иначе
2628     Если (MouseEvent.GetEffectingButton() == EKeys::RightMouseButton && OnContextMenuOpening.IsBound())
2631       Объявляет — TSharedPtr<SWidget> Content = OnContextMenuOpening.Execute();
2632       Если (Content.IsValid())
2634         Объявляет — FWidgetPath WidgetPath = MouseEvent.GetEventPath() != nullptr ? *MouseEvent.GetEventPath() : FWidgetPath();
2636         Вызывает FSlateApplication::Get().PushMenu(SharedThis(this), WidgetPath, Content.ToSharedRef(), MouseEvent.GetScreenSpacePosition(), FPopupTransitionEffect(FPopupTransitionEffect::ContextMenu))
2639       Возвращает FReply::Handled().ReleaseMouseCapture()
2643 Возвращает FReply::Unhandled()
```

<a id="sym-1050685"></a>

## SLandscapeEditorSelectableBorder::OnMouseButtonDoubleClick

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_TargetLayers.cpp, строка 2646 · function

```
FReply SLandscapeEditorSelectableBorder::OnMouseButtonDoubleClick(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 2646–2660

```
2648 Если (MyGeometry.IsUnderLocation(MouseEvent.GetScreenSpacePosition()))
2650   Если (MouseEvent.GetEffectingButton() == EKeys::LeftMouseButton && OnDoubleClick.IsBound())
2653     Вызывает OnDoubleClick.Execute()
2655     Возвращает FReply::Handled().ReleaseMouseCapture()
2659 Возвращает FReply::Unhandled()
```

<a id="sym-1050686"></a>

## SLandscapeEditorSelectableBorder::GetBorder

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_TargetLayers.cpp, строка 2662 · function

```
const FSlateBrush * SLandscapeEditorSelectableBorder::GetBorder() const
```

AST · строки 2662–2679

```
2664 Объявляет — const bool bIsSelected = IsSelected.Get();
2665 Объявляет — const bool bHovered = IsHovered() && OnSelected.IsBound();
2667 Если (bIsSelected)
2669   Возвращает bHovered ? FAppStyle::GetBrush("LandscapeEditor.TargetList", ".RowSelectedHovered") : FAppStyle::GetBrush("LandscapeEditor.TargetList", ".RowSelected")
2673 Иначе
2675   Возвращает bHovered ? FAppStyle::GetBrush("LandscapeEditor.TargetList", ".RowBackgroundHovered") : FAppStyle::GetBrush("LandscapeEditor.TargetList", ".RowBackground")
```

<a id="sym-1050687"></a>

## FTargetLayerDragDropOp::New

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_TargetLayers.cpp, строка 2681 · function

```
TSharedRef<FTargetLayerDragDropOp> FTargetLayerDragDropOp::New(int32 InSlotIndexBeingDragged,SVerticalBox::FSlot * InSlotBeingDragged,TSharedPtr<SWidget> WidgetToShow)
```

AST · строки 2681–2693

```
2683 Объявляет — TSharedRef<FTargetLayerDragDropOp> Operation = MakeShareable(new FTargetLayerDragDropOp);
2685 Записывает в Operation->MouseCursor значение EMouseCursor::GrabHandClosed
2686 Записывает в Operation->SlotIndexBeingDragged значение InSlotIndexBeingDragged
2687 Записывает в Operation->SlotBeingDragged значение InSlotBeingDragged
2688 Записывает в Operation->WidgetToShow значение WidgetToShow
2690 Вызывает Operation->Construct()
2692 Возвращает Operation
```

<a id="sym-1050688"></a>

## FTargetLayerDragDropOp::~FTargetLayerDragDropOp

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_TargetLayers.cpp, строка 2695 · function

```
FTargetLayerDragDropOp::~FTargetLayerDragDropOp()
```

AST · строки 2695–2697

```
2696 Пустое тело функции.
```

<a id="sym-1050689"></a>

## FTargetLayerDragDropOp::GetDefaultDecorator

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_TargetLayers.cpp, строка 2699 · function

```
TSharedPtr<SWidget> FTargetLayerDragDropOp::GetDefaultDecorator() const
```

AST · строки 2699–2708

```
2701 Возвращает SNew(SBorder) .BorderImage(FAppStyle::GetBrush("ContentBrowser.AssetDragDropTooltipBackground")) .Content() [ WidgetToShow.ToSharedRef() ]
```

<a id="sym-1050690"></a>

## FLandscapeEditorStructCustomization_FTargetLayerAssetPath::MakeInstance

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_TargetLayers.h, строка 33 · prototype

```
TSharedRef<IPropertyTypeCustomization> FLandscapeEditorStructCustomization_FTargetLayerAssetPath::MakeInstance()
```

[Разбор связанной реализации](symbols-1051.md#sym-1050573)

<a id="sym-1050691"></a>

## FLandscapeEditorStructCustomization_FTargetLayerAssetPath::CustomizeHeader

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_TargetLayers.h, строка 35 · prototype

```
void FLandscapeEditorStructCustomization_FTargetLayerAssetPath::CustomizeHeader(TSharedRef<IPropertyHandle> StructPropertyHandle,class FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

[Разбор связанной реализации](symbols-1051.md#sym-1050574)

<a id="sym-1050692"></a>

## FLandscapeEditorStructCustomization_FTargetLayerAssetPath::CustomizeChildren

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_TargetLayers.h, строка 36 · prototype

```
void FLandscapeEditorStructCustomization_FTargetLayerAssetPath::CustomizeChildren(TSharedRef<IPropertyHandle> StructPropertyHandle,class IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

[Разбор связанной реализации](symbols-1051.md#sym-1050575)

<a id="sym-1050693"></a>

## FLandscapeEditorStructCustomization_FTargetLayerAssetPath::GetTargetLayerAssetFilePath

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_TargetLayers.h, строка 39 · prototype

```
FText FLandscapeEditorStructCustomization_FTargetLayerAssetPath::GetTargetLayerAssetFilePath()
```

[Разбор связанной реализации](symbols-1051.md#sym-1050576)

<a id="sym-1050694"></a>

## FLandscapeEditorStructCustomization_FTargetLayerAssetPath::OnSetTargetLayerAssetFilePath

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_TargetLayers.h, строка 40 · prototype

```
FReply FLandscapeEditorStructCustomization_FTargetLayerAssetPath::OnSetTargetLayerAssetFilePath()
```

[Разбор связанной реализации](symbols-1051.md#sym-1050577)

<a id="sym-1050695"></a>

## FLandscapeEditorStructCustomization_FTargetLayerAssetPath::IsUseTargetLayerAssetPathEnabled

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_TargetLayers.h, строка 42 · prototype

```
bool FLandscapeEditorStructCustomization_FTargetLayerAssetPath::IsUseTargetLayerAssetPathEnabled()
```

[Разбор связанной реализации](symbols-1051.md#sym-1050578)

<a id="sym-1050696"></a>

## FLandscapeEditorStructCustomization_FTargetLayerAssetPath::GetUseTargetLayerAssetPathCheckState

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_TargetLayers.h, строка 43 · prototype

```
ECheckBoxState FLandscapeEditorStructCustomization_FTargetLayerAssetPath::GetUseTargetLayerAssetPathCheckState()
```

[Разбор связанной реализации](symbols-1051.md#sym-1050579)

<a id="sym-1050697"></a>

## FLandscapeEditorStructCustomization_FTargetLayerAssetPath::OnUseTargetLayerAssetPathCheckStateChanged

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_TargetLayers.h, строка 44 · prototype

```
void FLandscapeEditorStructCustomization_FTargetLayerAssetPath::OnUseTargetLayerAssetPathCheckStateChanged(ECheckBoxState NewCheckedState)
```

[Разбор связанной реализации](symbols-1051.md#sym-1050580)

<a id="sym-1050698"></a>

## FLandscapeEditorDetailCustomization_TargetLayers::MakeInstance

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_TargetLayers.h, строка 51 · prototype

```
TSharedRef<IDetailCustomization> FLandscapeEditorDetailCustomization_TargetLayers::MakeInstance()
```

[Разбор связанной реализации](symbols-1051.md#sym-1050581)

Комментарий исходника

```
Makes a new instance of this detail layout class for a specific detail view requesting it
```

<a id="sym-1050699"></a>

## FLandscapeEditorDetailCustomization_TargetLayers::CustomizeDetails

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_TargetLayers.h, строка 54 · prototype

```
void FLandscapeEditorDetailCustomization_TargetLayers::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

Комментарий исходника

```
IDetailCustomization interface
```

<a id="sym-1050700"></a>

## FLandscapeEditorDetailCustomization_TargetLayers::ShouldShowTargetLayers

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_TargetLayers.h, строка 57 · prototype

```
bool FLandscapeEditorDetailCustomization_TargetLayers::ShouldShowTargetLayers()
```

Реализация для этой записи пока не установлена.

<a id="sym-1050701"></a>

## FLandscapeEditorDetailCustomization_TargetLayers::GetPaintingRestrictionVisibility

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_TargetLayers.h, строка 58 · prototype

```
EVisibility FLandscapeEditorDetailCustomization_TargetLayers::GetPaintingRestrictionVisibility()
```

[Разбор связанной реализации](symbols-1051.md#sym-1050584)

<a id="sym-1050702"></a>

## FLandscapeEditorDetailCustomization_TargetLayers::GetWeightBlendedTargetLayerPaintModeVisibility

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_TargetLayers.h, строка 59 · prototype

```
EVisibility FLandscapeEditorDetailCustomization_TargetLayers::GetWeightBlendedTargetLayerPaintModeVisibility()
```

[Разбор связанной реализации](symbols-1051.md#sym-1050585)

<a id="sym-1050703"></a>

## FLandscapeEditorDetailCustomization_TargetLayers::GetVisibilityMaskTipVisibility

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_TargetLayers.h, строка 60 · prototype

```
EVisibility FLandscapeEditorDetailCustomization_TargetLayers::GetVisibilityMaskTipVisibility()
```

[Разбор связанной реализации](symbols-1051.md#sym-1050586)

<a id="sym-1050704"></a>

## FLandscapeEditorDetailCustomization_TargetLayers::GetPopulateTargetLayersInfoTipVisibility

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_TargetLayers.h, строка 61 · prototype

```
EVisibility FLandscapeEditorDetailCustomization_TargetLayers::GetPopulateTargetLayersInfoTipVisibility()
```

[Разбор связанной реализации](symbols-1051.md#sym-1050588)

<a id="sym-1050705"></a>

## FLandscapeEditorDetailCustomization_TargetLayers::GetTargetLayersInvalidInfoAssetTipVisibility

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_TargetLayers.h, строка 62 · prototype

```
EVisibility FLandscapeEditorDetailCustomization_TargetLayers::GetTargetLayersInvalidInfoAssetTipVisibility()
```

[Разбор связанной реализации](symbols-1051.md#sym-1050589)

<a id="sym-1050706"></a>

## FLandscapeEditorDetailCustomization_TargetLayers::GetFilteredTargetLayersListInfoTipVisibility

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_TargetLayers.h, строка 63 · prototype

```
EVisibility FLandscapeEditorDetailCustomization_TargetLayers::GetFilteredTargetLayersListInfoTipVisibility()
```

[Разбор связанной реализации](symbols-1051.md#sym-1050590)

<a id="sym-1050707"></a>

## FLandscapeEditorCustomNodeBuilder_TargetLayers::FLandscapeEditorCustomNodeBuilder_TargetLayers

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_TargetLayers.h, строка 69 · prototype

```
FLandscapeEditorCustomNodeBuilder_TargetLayers::FLandscapeEditorCustomNodeBuilder_TargetLayers(TSharedRef<FAssetThumbnailPool> ThumbnailPool,TSharedRef<IPropertyHandle> InTargetDisplayOrderPropertyHandle,TSharedRef<IPropertyHandle> InTargetDisplayOrderIsAscendingPropertyHandle,TSharedRef<IPropertyHandle> InTargetShowUnusedLayersPropertyHandle)
```

[Разбор связанной реализации](symbols-1051.md#sym-1050592)

<a id="sym-1050708"></a>

## FLandscapeEditorCustomNodeBuilder_TargetLayers::~FLandscapeEditorCustomNodeBuilder_TargetLayers

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_TargetLayers.h, строка 71 · prototype

```
FLandscapeEditorCustomNodeBuilder_TargetLayers::~FLandscapeEditorCustomNodeBuilder_TargetLayers()
```

[Разбор связанной реализации](symbols-1051.md#sym-1050593)

<a id="sym-1050709"></a>

## FLandscapeEditorCustomNodeBuilder_TargetLayers::SetOnRebuildChildren

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_TargetLayers.h, строка 73 · prototype

```
void FLandscapeEditorCustomNodeBuilder_TargetLayers::SetOnRebuildChildren(FSimpleDelegate InOnRegenerateChildren)
```

[Разбор связанной реализации](symbols-1051.md#sym-1050594)

<a id="sym-1050710"></a>

## FLandscapeEditorCustomNodeBuilder_TargetLayers::GenerateHeaderRowContent

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_TargetLayers.h, строка 74 · prototype

```
void FLandscapeEditorCustomNodeBuilder_TargetLayers::GenerateHeaderRowContent(FDetailWidgetRow & NodeRow)
```

[Разбор связанной реализации](symbols-1051.md#sym-1050595)

<a id="sym-1050711"></a>

## FLandscapeEditorCustomNodeBuilder_TargetLayers::GenerateChildContent

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_TargetLayers.h, строка 75 · prototype

```
void FLandscapeEditorCustomNodeBuilder_TargetLayers::GenerateChildContent(IDetailChildrenBuilder & ChildrenBuilder)
```

Реализация для этой записи пока не установлена.

<a id="sym-1050712"></a>

## FLandscapeEditorCustomNodeBuilder_TargetLayers::Tick

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_TargetLayers.h, строка 76 · prototype

```
void FLandscapeEditorCustomNodeBuilder_TargetLayers::Tick(float DeltaTime)
```

Реализация для этой записи пока не установлена.

<a id="sym-1050713"></a>

## FLandscapeEditorCustomNodeBuilder_TargetLayers::RequiresTick

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_TargetLayers.h, строка 77 · function

```
bool FLandscapeEditorCustomNodeBuilder_TargetLayers::RequiresTick() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 77–77

```
77 Возвращает true
```

<a id="sym-1050714"></a>

## FLandscapeEditorCustomNodeBuilder_TargetLayers::InitiallyCollapsed

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_TargetLayers.h, строка 78 · function

```
bool FLandscapeEditorCustomNodeBuilder_TargetLayers::InitiallyCollapsed() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 78–78

```
78 Возвращает false
```

<a id="sym-1050715"></a>

## FLandscapeEditorCustomNodeBuilder_TargetLayers::GetName

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_TargetLayers.h, строка 79 · function

```
FName FLandscapeEditorCustomNodeBuilder_TargetLayers::GetName() const
```

AST · строки 79–79

```
79 Возвращает "TargetLayers"
```

<a id="sym-1050716"></a>

## FLandscapeEditorCustomNodeBuilder_TargetLayers::PrepareTargetLayerList

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_TargetLayers.h, строка 81 · prototype

```
TArray<TSharedRef<FLandscapeTargetListInfo>> FLandscapeEditorCustomNodeBuilder_TargetLayers::PrepareTargetLayerList(bool bInSort,bool bInFilter)
```

[Разбор связанной реализации](symbols-1051.md#sym-1050631)

<a id="sym-1050717"></a>

## FLandscapeEditorCustomNodeBuilder_TargetLayers::GetEditorMode

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_TargetLayers.h, строка 92 · prototype

```
class:FEdModeLandscape * FLandscapeEditorCustomNodeBuilder_TargetLayers::GetEditorMode()
```

[Разбор связанной реализации](symbols-1051.md#sym-1050591)

<a id="sym-1050718"></a>

## FLandscapeEditorCustomNodeBuilder_TargetLayers::GenerateRow

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_TargetLayers.h, строка 94 · prototype

```
TSharedPtr<SWidget> FLandscapeEditorCustomNodeBuilder_TargetLayers::GenerateRow(const TSharedRef<FLandscapeTargetListInfo> Target)
```

Реализация для этой записи пока не установлена.

<a id="sym-1050719"></a>

## FLandscapeEditorCustomNodeBuilder_TargetLayers::GetTargetLayerActionType

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_TargetLayers.h, строка 96 · prototype

```
ELandscapeTargetLayerActionType FLandscapeEditorCustomNodeBuilder_TargetLayers::GetTargetLayerActionType(const TSharedRef<FLandscapeTargetListInfo> Target)
```

[Разбор связанной реализации](symbols-1051.md#sym-1050644)

<a id="sym-1050720"></a>

## FLandscapeEditorCustomNodeBuilder_TargetLayers::GetTargetLayerActionTypeBrush

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_TargetLayers.h, строка 97 · prototype

```
const FSlateBrush * FLandscapeEditorCustomNodeBuilder_TargetLayers::GetTargetLayerActionTypeBrush(const TSharedRef<FLandscapeTargetListInfo> Target)
```

[Разбор связанной реализации](symbols-1051.md#sym-1050645)

<a id="sym-1050721"></a>

## FLandscapeEditorCustomNodeBuilder_TargetLayers::GetTargetLayerBlendGroupStripColor

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_TargetLayers.h, строка 98 · prototype

```
FLinearColor FLandscapeEditorCustomNodeBuilder_TargetLayers::GetTargetLayerBlendGroupStripColor(const TSharedRef<FLandscapeTargetListInfo> Target)
```

[Разбор связанной реализации](symbols-1051.md#sym-1050646)

<a id="sym-1050722"></a>

## FLandscapeEditorCustomNodeBuilder_TargetLayers::GetTargetLayerBlendGroupStripVisibility

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_TargetLayers.h, строка 99 · prototype

```
EVisibility FLandscapeEditorCustomNodeBuilder_TargetLayers::GetTargetLayerBlendGroupStripVisibility(const TSharedRef<FLandscapeTargetListInfo> Target)
```

[Разбор связанной реализации](symbols-1051.md#sym-1050647)

<a id="sym-1050723"></a>

## FLandscapeEditorCustomNodeBuilder_TargetLayers::GetTargetLayerIsSelected

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_TargetLayers.h, строка 100 · prototype

```
bool FLandscapeEditorCustomNodeBuilder_TargetLayers::GetTargetLayerIsSelected(const TSharedRef<FLandscapeTargetListInfo> Target)
```

[Разбор связанной реализации](symbols-1051.md#sym-1050643)

<a id="sym-1050724"></a>

## FLandscapeEditorCustomNodeBuilder_TargetLayers::OnTargetSelectionChanged

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_TargetLayers.h, строка 101 · prototype

```
void FLandscapeEditorCustomNodeBuilder_TargetLayers::OnTargetSelectionChanged(const TSharedRef<FLandscapeTargetListInfo> Target)
```

[Разбор связанной реализации](symbols-1051.md#sym-1050648)

<a id="sym-1050725"></a>

## FLandscapeEditorCustomNodeBuilder_TargetLayers::OnTargetLayerContextMenuOpening

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_TargetLayers.h, строка 102 · prototype

```
TSharedPtr<SWidget> FLandscapeEditorCustomNodeBuilder_TargetLayers::OnTargetLayerContextMenuOpening(const TSharedRef<FLandscapeTargetListInfo> Target,const int32 InLayerIndex)
```

[Разбор связанной реализации](symbols-1051.md#sym-1050649)

<a id="sym-1050726"></a>

## FLandscapeEditorCustomNodeBuilder_TargetLayers::OnRenameLayer

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_TargetLayers.h, строка 103 · prototype

```
void FLandscapeEditorCustomNodeBuilder_TargetLayers::OnRenameLayer(const int32 InLayerIndex)
```

[Разбор связанной реализации](symbols-1051.md#sym-1050657)

<a id="sym-1050727"></a>

## FLandscapeEditorCustomNodeBuilder_TargetLayers::OnExportLayer

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_TargetLayers.h, строка 104 · prototype

```
void FLandscapeEditorCustomNodeBuilder_TargetLayers::OnExportLayer(const TSharedRef<FLandscapeTargetListInfo> Target)
```

[Разбор связанной реализации](symbols-1051.md#sym-1050653)

<a id="sym-1050728"></a>

## FLandscapeEditorCustomNodeBuilder_TargetLayers::OnImportLayer

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_TargetLayers.h, строка 105 · prototype

```
void FLandscapeEditorCustomNodeBuilder_TargetLayers::OnImportLayer(const TSharedRef<FLandscapeTargetListInfo> Target)
```

[Разбор связанной реализации](symbols-1051.md#sym-1050654)

<a id="sym-1050729"></a>

## FLandscapeEditorCustomNodeBuilder_TargetLayers::OnReimportLayer

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_TargetLayers.h, строка 106 · prototype

```
void FLandscapeEditorCustomNodeBuilder_TargetLayers::OnReimportLayer(const TSharedRef<FLandscapeTargetListInfo> Target)
```

[Разбор связанной реализации](symbols-1051.md#sym-1050655)

<a id="sym-1050730"></a>

## FLandscapeEditorCustomNodeBuilder_TargetLayers::OnHeightmapLayerContextMenu

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_TargetLayers.h, строка 107 · prototype

```
void FLandscapeEditorCustomNodeBuilder_TargetLayers::OnHeightmapLayerContextMenu(const TSharedRef<FLandscapeTargetListInfo> Target)
```

[Разбор связанной реализации](symbols-1051.md#sym-1050656)

<a id="sym-1050731"></a>

## FLandscapeEditorCustomNodeBuilder_TargetLayers::OnFillLayer

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_TargetLayers.h, строка 108 · prototype

```
void FLandscapeEditorCustomNodeBuilder_TargetLayers::OnFillLayer(const TSharedRef<FLandscapeTargetListInfo> Target)
```

[Разбор связанной реализации](symbols-1051.md#sym-1050658)

<a id="sym-1050732"></a>

## FLandscapeEditorCustomNodeBuilder_TargetLayers::OnClearLayer

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_TargetLayers.h, строка 109 · prototype

```
void FLandscapeEditorCustomNodeBuilder_TargetLayers::OnClearLayer(const TSharedRef<FLandscapeTargetListInfo> Target)
```

[Разбор связанной реализации](symbols-1051.md#sym-1050660)

<a id="sym-1050733"></a>

## FLandscapeEditorCustomNodeBuilder_TargetLayers::CanClearLayer

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_TargetLayers.h, строка 110 · prototype

```
bool FLandscapeEditorCustomNodeBuilder_TargetLayers::CanClearLayer(const TSharedRef<FLandscapeTargetListInfo> Target,FText & OutToolTip)
```

[Разбор связанной реализации](symbols-1051.md#sym-1050661)

<a id="sym-1050734"></a>

## FLandscapeEditorCustomNodeBuilder_TargetLayers::OnRebuildMICs

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_TargetLayers.h, строка 111 · prototype

```
void FLandscapeEditorCustomNodeBuilder_TargetLayers::OnRebuildMICs(const TSharedRef<FLandscapeTargetListInfo> Target)
```

[Разбор связанной реализации](symbols-1051.md#sym-1050662)

<a id="sym-1050735"></a>

## FLandscapeEditorCustomNodeBuilder_TargetLayers::ShouldFilterLayerInfo

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_TargetLayers.h, строка 112 · prototype

```
bool FLandscapeEditorCustomNodeBuilder_TargetLayers::ShouldFilterLayerInfo(const struct FAssetData & AssetData,FName LayerName)
```

[Разбор связанной реализации](symbols-1051.md#sym-1050663)

<a id="sym-1050736"></a>

## FLandscapeEditorCustomNodeBuilder_TargetLayers::OnTargetLayerSetObject

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_TargetLayers.h, строка 113 · prototype

```
void FLandscapeEditorCustomNodeBuilder_TargetLayers::OnTargetLayerSetObject(const FAssetData & AssetData,const TSharedRef<FLandscapeTargetListInfo> Target)
```

[Разбор связанной реализации](symbols-1051.md#sym-1050664)

<a id="sym-1050737"></a>

## FLandscapeEditorCustomNodeBuilder_TargetLayers::GetTargetLayerInfoSelectorVisibility

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_TargetLayers.h, строка 114 · prototype

```
EVisibility FLandscapeEditorCustomNodeBuilder_TargetLayers::GetTargetLayerInfoSelectorVisibility(const TSharedRef<FLandscapeTargetListInfo> Target)
```

[Разбор связанной реализации](symbols-1051.md#sym-1050665)

<a id="sym-1050738"></a>

## FLandscapeEditorCustomNodeBuilder_TargetLayers::GetTargetLayerCreateEnabled

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_TargetLayers.h, строка 115 · prototype

```
bool FLandscapeEditorCustomNodeBuilder_TargetLayers::GetTargetLayerCreateEnabled(const TSharedRef<FLandscapeTargetListInfo> Target)
```

[Разбор связанной реализации](symbols-1051.md#sym-1050666)

<a id="sym-1050739"></a>

## FLandscapeEditorCustomNodeBuilder_TargetLayers::OnTargetLayerCreateClicked

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_TargetLayers.h, строка 116 · prototype

```
void FLandscapeEditorCustomNodeBuilder_TargetLayers::OnTargetLayerCreateClicked(const TSharedRef<FLandscapeTargetListInfo> Target)
```

[Разбор связанной реализации](symbols-1051.md#sym-1050667)

<a id="sym-1050740"></a>

## FLandscapeEditorCustomNodeBuilder_TargetLayers::CreateTargetLayerInfoAsset

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_TargetLayers.h, строка 117 · prototype

```
void FLandscapeEditorCustomNodeBuilder_TargetLayers::CreateTargetLayerInfoAsset(const TSharedRef<FLandscapeTargetListInfo> Target,const FString & PackageName,const FString & FileName)
```

[Разбор связанной реализации](symbols-1051.md#sym-1050668)

<a id="sym-1050741"></a>

## FLandscapeEditorCustomNodeBuilder_TargetLayers::OnTargetLayerDeleteClicked

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_TargetLayers.h, строка 118 · prototype

```
void FLandscapeEditorCustomNodeBuilder_TargetLayers::OnTargetLayerDeleteClicked(const TSharedRef<FLandscapeTargetListInfo> Target)
```

[Разбор связанной реализации](symbols-1051.md#sym-1050669)

<a id="sym-1050742"></a>

## FLandscapeEditorCustomNodeBuilder_TargetLayers::GetLayerUsageDebugColor

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_TargetLayers.h, строка 119 · prototype

```
FSlateColor FLandscapeEditorCustomNodeBuilder_TargetLayers::GetLayerUsageDebugColor(const TSharedRef<FLandscapeTargetListInfo> Target)
```

[Разбор связанной реализации](symbols-1051.md#sym-1050670)

<a id="sym-1050743"></a>

## FLandscapeEditorCustomNodeBuilder_TargetLayers::GetDebugModeLayerUsageVisibility

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_TargetLayers.h, строка 120 · prototype

```
EVisibility FLandscapeEditorCustomNodeBuilder_TargetLayers::GetDebugModeLayerUsageVisibility(const TSharedRef<FLandscapeTargetListInfo> Target)
```

[Разбор связанной реализации](symbols-1051.md#sym-1050671)

<a id="sym-1050744"></a>

## FLandscapeEditorCustomNodeBuilder_TargetLayers::GetDebugModeLayerUsageVisibility_Invert

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_TargetLayers.h, строка 121 · prototype

```
EVisibility FLandscapeEditorCustomNodeBuilder_TargetLayers::GetDebugModeLayerUsageVisibility_Invert(const TSharedRef<FLandscapeTargetListInfo> Target)
```

[Разбор связанной реализации](symbols-1051.md#sym-1050672)

<a id="sym-1050745"></a>

## FLandscapeEditorCustomNodeBuilder_TargetLayers::GetDebugModeColorChannelVisibility

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_TargetLayers.h, строка 122 · prototype

```
EVisibility FLandscapeEditorCustomNodeBuilder_TargetLayers::GetDebugModeColorChannelVisibility(const TSharedRef<FLandscapeTargetListInfo> Target)
```

[Разбор связанной реализации](symbols-1051.md#sym-1050676)

<a id="sym-1050746"></a>

## FLandscapeEditorCustomNodeBuilder_TargetLayers::DebugModeColorChannelIsChecked

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_TargetLayers.h, строка 123 · prototype

```
ECheckBoxState FLandscapeEditorCustomNodeBuilder_TargetLayers::DebugModeColorChannelIsChecked(const TSharedRef<FLandscapeTargetListInfo> Target,int32 Channel)
```

[Разбор связанной реализации](symbols-1051.md#sym-1050677)

<a id="sym-1050747"></a>

## FLandscapeEditorCustomNodeBuilder_TargetLayers::OnDebugModeColorChannelChanged

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_TargetLayers.h, строка 124 · prototype

```
void FLandscapeEditorCustomNodeBuilder_TargetLayers::OnDebugModeColorChannelChanged(ECheckBoxState NewCheckedState,const TSharedRef<FLandscapeTargetListInfo> Target,int32 Channel)
```

[Разбор связанной реализации](symbols-1051.md#sym-1050678)

<a id="sym-1050748"></a>

## FLandscapeEditorCustomNodeBuilder_TargetLayers::GetTargetBlendMethodText

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_TargetLayers.h, строка 125 · prototype

```
FText FLandscapeEditorCustomNodeBuilder_TargetLayers::GetTargetBlendMethodText(const TSharedRef<FLandscapeTargetListInfo> InTarget,bool bInIncludeBlendGroup)
```

[Разбор связанной реализации](symbols-1051.md#sym-1050679)

<a id="sym-1050749"></a>

## FLandscapeEditorCustomNodeBuilder_TargetLayers::GetTargetBlendGroupText

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_TargetLayers.h, строка 126 · prototype

```
FText FLandscapeEditorCustomNodeBuilder_TargetLayers::GetTargetBlendGroupText(const TSharedRef<FLandscapeTargetListInfo> InTarget,bool bInAllowNoName)
```

[Разбор связанной реализации](symbols-1051.md#sym-1050680)

<a id="sym-1050750"></a>

## FLandscapeEditorCustomNodeBuilder_TargetLayers::GetTargetBlendMethodTooltipText

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_TargetLayers.h, строка 127 · prototype

```
FText FLandscapeEditorCustomNodeBuilder_TargetLayers::GetTargetBlendMethodTooltipText(const TSharedRef<FLandscapeTargetListInfo> InTarget)
```

[Разбор связанной реализации](symbols-1051.md#sym-1050681)

<a id="sym-1050751"></a>

## FLandscapeEditorCustomNodeBuilder_TargetLayers::GetTargetTextColor

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_TargetLayers.h, строка 128 · prototype

```
FSlateColor FLandscapeEditorCustomNodeBuilder_TargetLayers::GetTargetTextColor(const TSharedRef<FLandscapeTargetListInfo> InTarget)
```

[Разбор связанной реализации](symbols-1051.md#sym-1050682)

<a id="sym-1050752"></a>

## FLandscapeEditorCustomNodeBuilder_TargetLayers::GetLayersSubstractiveBlendVisibility

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_TargetLayers.h, строка 130 · prototype

```
EVisibility FLandscapeEditorCustomNodeBuilder_TargetLayers::GetLayersSubstractiveBlendVisibility(const TSharedRef<FLandscapeTargetListInfo> Target)
```

[Разбор связанной реализации](symbols-1051.md#sym-1050673)

<a id="sym-1050753"></a>

## FLandscapeEditorCustomNodeBuilder_TargetLayers::IsLayersSubstractiveBlendChecked

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_TargetLayers.h, строка 131 · prototype

```
ECheckBoxState FLandscapeEditorCustomNodeBuilder_TargetLayers::IsLayersSubstractiveBlendChecked(const TSharedRef<FLandscapeTargetListInfo> Target)
```

[Разбор связанной реализации](symbols-1051.md#sym-1050674)

<a id="sym-1050754"></a>

## FLandscapeEditorCustomNodeBuilder_TargetLayers::OnLayersSubstractiveBlendChanged

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_TargetLayers.h, строка 132 · prototype

```
void FLandscapeEditorCustomNodeBuilder_TargetLayers::OnLayersSubstractiveBlendChanged(ECheckBoxState NewCheckedState,const TSharedRef<FLandscapeTargetListInfo> Target)
```

[Разбор связанной реализации](symbols-1051.md#sym-1050675)

<a id="sym-1050755"></a>

## FLandscapeEditorCustomNodeBuilder_TargetLayers::HandleDragDetected

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_TargetLayers.h, строка 135 · prototype

```
FReply FLandscapeEditorCustomNodeBuilder_TargetLayers::HandleDragDetected(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent,int32 SlotIndex,SVerticalBox::FSlot * Slot)
```

Комментарий исходника

```
Drag/Drop handling
```

<a id="sym-1050756"></a>

## FLandscapeEditorCustomNodeBuilder_TargetLayers::HandleCanAcceptDrop

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_TargetLayers.h, строка 136 · prototype

```
TOptional<SDragAndDropVerticalBox::EItemDropZone> FLandscapeEditorCustomNodeBuilder_TargetLayers::HandleCanAcceptDrop(const FDragDropEvent & DragDropEvent,SDragAndDropVerticalBox::EItemDropZone DropZone,int32 SlotIndex,SVerticalBox::FSlot * Slot)
```

[Разбор связанной реализации](symbols-1051.md#sym-1050641)

<a id="sym-1050757"></a>

## FLandscapeEditorCustomNodeBuilder_TargetLayers::HandleAcceptDrop

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_TargetLayers.h, строка 137 · prototype

```
FReply FLandscapeEditorCustomNodeBuilder_TargetLayers::HandleAcceptDrop(FDragDropEvent const & DragDropEvent,SDragAndDropVerticalBox::EItemDropZone DropZone,int32 SlotIndex,SVerticalBox::FSlot * Slot)
```

[Разбор связанной реализации](symbols-1051.md#sym-1050642)

<a id="sym-1050758"></a>

## FLandscapeEditorCustomNodeBuilder_TargetLayers::GetUnassignedTargetLayersFromMaterial

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_TargetLayers.h, строка 140 · prototype

```
const TArray<const TSharedRef<FLandscapeTargetListInfo>> FLandscapeEditorCustomNodeBuilder_TargetLayers::GetUnassignedTargetLayersFromMaterial() const
```

[Разбор связанной реализации](symbols-1051.md#sym-1050598)

Комментарий исходника

```
Create Layers From Materials
```

<a id="sym-1050759"></a>

## FLandscapeEditorCustomNodeBuilder_TargetLayers::HasUnassignedTargetLayers

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_TargetLayers.h, строка 141 · prototype

```
bool FLandscapeEditorCustomNodeBuilder_TargetLayers::HasUnassignedTargetLayers() const
```

[Разбор связанной реализации](symbols-1051.md#sym-1050600)

<a id="sym-1050760"></a>

## FLandscapeEditorCustomNodeBuilder_TargetLayers::HandleCreateLayersFromMaterials

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_TargetLayers.h, строка 142 · prototype

```
FReply FLandscapeEditorCustomNodeBuilder_TargetLayers::HandleCreateLayersFromMaterials() const
```

[Разбор связанной реализации](symbols-1051.md#sym-1050601)

<a id="sym-1050761"></a>

## FLandscapeEditorCustomNodeBuilder_TargetLayers::ShowAutoFillTargetLayerDialog

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_TargetLayers.h, строка 145 · prototype

```
FReply FLandscapeEditorCustomNodeBuilder_TargetLayers::ShowAutoFillTargetLayerDialog() const
```

[Разбор связанной реализации](symbols-1051.md#sym-1050602)

Комментарий исходника

```
Auto-Fill Target layers
```

<a id="sym-1050762"></a>

## FLandscapeEditorCustomNodeBuilder_TargetLayers::HandleAutoFillTargetLayers

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_TargetLayers.h, строка 146 · prototype

```
FReply FLandscapeEditorCustomNodeBuilder_TargetLayers::HandleAutoFillTargetLayers(const bool bUpdateAllLayers,const bool bCreateTargetLayers) const
```

[Разбор связанной реализации](symbols-1051.md#sym-1050607)

<a id="sym-1050763"></a>

## FLandscapeEditorCustomNodeBuilder_TargetLayers::HandleCreateLayer

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_TargetLayers.h, строка 148 · prototype

```
void FLandscapeEditorCustomNodeBuilder_TargetLayers::HandleCreateLayer()
```

[Разбор связанной реализации](symbols-1051.md#sym-1050608)

<a id="sym-1050764"></a>

## FLandscapeEditorCustomNodeBuilder_TargetLayers::GetTargetLayerDisplayOrderBrush

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_TargetLayers.h, строка 149 · prototype

```
const FSlateBrush * FLandscapeEditorCustomNodeBuilder_TargetLayers::GetTargetLayerDisplayOrderBrush() const
```

[Разбор связанной реализации](symbols-1051.md#sym-1050620)

<a id="sym-1050765"></a>

## FLandscapeEditorCustomNodeBuilder_TargetLayers::GetTargetLayerDisplayOrderButtonMenuContent

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_TargetLayers.h, строка 150 · prototype

```
TSharedRef<SWidget> FLandscapeEditorCustomNodeBuilder_TargetLayers::GetTargetLayerDisplayOrderButtonMenuContent()
```

[Разбор связанной реализации](symbols-1051.md#sym-1050609)

<a id="sym-1050766"></a>

## FLandscapeEditorCustomNodeBuilder_TargetLayers::SetSelectedDisplayOrder

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_TargetLayers.h, строка 151 · prototype

```
void FLandscapeEditorCustomNodeBuilder_TargetLayers::SetSelectedDisplayOrder(ELandscapeLayerDisplayMode InDisplayOrder)
```

[Разбор связанной реализации](symbols-1051.md#sym-1050614)

<a id="sym-1050767"></a>

## FLandscapeEditorCustomNodeBuilder_TargetLayers::SetAscendingDisplayOrder

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_TargetLayers.h, строка 152 · prototype

```
void FLandscapeEditorCustomNodeBuilder_TargetLayers::SetAscendingDisplayOrder(bool bInIsAscending)
```

[Разбор связанной реализации](symbols-1051.md#sym-1050615)

<a id="sym-1050768"></a>

## FLandscapeEditorCustomNodeBuilder_TargetLayers::IsSelectedDisplayOrder

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_TargetLayers.h, строка 153 · prototype

```
bool FLandscapeEditorCustomNodeBuilder_TargetLayers::IsSelectedDisplayOrder(ELandscapeLayerDisplayMode InDisplayOrder) const
```

[Разбор связанной реализации](symbols-1051.md#sym-1050617)

<a id="sym-1050769"></a>

## FLandscapeEditorCustomNodeBuilder_TargetLayers::IsAscendingDisplayOrder

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_TargetLayers.h, строка 154 · prototype

```
bool FLandscapeEditorCustomNodeBuilder_TargetLayers::IsAscendingDisplayOrder() const
```

[Разбор связанной реализации](symbols-1051.md#sym-1050618)

<a id="sym-1050770"></a>

## FLandscapeEditorCustomNodeBuilder_TargetLayers::IsDescendingDisplayOrder

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_TargetLayers.h, строка 155 · prototype

```
bool FLandscapeEditorCustomNodeBuilder_TargetLayers::IsDescendingDisplayOrder() const
```

[Разбор связанной реализации](symbols-1051.md#sym-1050619)

<a id="sym-1050771"></a>

## FLandscapeEditorCustomNodeBuilder_TargetLayers::CanChangeDisplayOrderSortType

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_TargetLayers.h, строка 156 · prototype

```
bool FLandscapeEditorCustomNodeBuilder_TargetLayers::CanChangeDisplayOrderSortType() const
```

[Разбор связанной реализации](symbols-1051.md#sym-1050616)

<a id="sym-1050772"></a>

## FLandscapeEditorCustomNodeBuilder_TargetLayers::GetTargetLayerShowUnusedButtonMenuContent

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_TargetLayers.h, строка 158 · prototype

```
TSharedRef<SWidget> FLandscapeEditorCustomNodeBuilder_TargetLayers::GetTargetLayerShowUnusedButtonMenuContent()
```

[Разбор связанной реализации](symbols-1051.md#sym-1050610)

<a id="sym-1050773"></a>

## FLandscapeEditorCustomNodeBuilder_TargetLayers::GetShowUnusedBrush

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_TargetLayers.h, строка 159 · prototype

```
const FSlateBrush * FLandscapeEditorCustomNodeBuilder_TargetLayers::GetShowUnusedBrush() const
```

[Разбор связанной реализации](symbols-1051.md#sym-1050611)

<a id="sym-1050774"></a>

## FLandscapeEditorCustomNodeBuilder_TargetLayers::ShowUnusedLayers

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_TargetLayers.h, строка 160 · prototype

```
void FLandscapeEditorCustomNodeBuilder_TargetLayers::ShowUnusedLayers(bool Result)
```

[Разбор связанной реализации](symbols-1051.md#sym-1050612)

<a id="sym-1050775"></a>

## FLandscapeEditorCustomNodeBuilder_TargetLayers::ShouldShowUnusedLayers

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_TargetLayers.h, строка 161 · prototype

```
bool FLandscapeEditorCustomNodeBuilder_TargetLayers::ShouldShowUnusedLayers(bool Result) const
```

[Разбор связанной реализации](symbols-1051.md#sym-1050613)

<a id="sym-1050776"></a>

## FLandscapeEditorCustomNodeBuilder_TargetLayers::ShouldShowLayer

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_TargetLayers.h, строка 162 · prototype

```
EVisibility FLandscapeEditorCustomNodeBuilder_TargetLayers::ShouldShowLayer(TSharedRef<FLandscapeTargetListInfo> Target) const
```

[Разбор связанной реализации](symbols-1051.md#sym-1050622)

<a id="sym-1050777"></a>

## FLandscapeEditorCustomNodeBuilder_TargetLayers::OnFilterTextChanged

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_TargetLayers.h, строка 164 · prototype

```
void FLandscapeEditorCustomNodeBuilder_TargetLayers::OnFilterTextChanged(const FText & InFilterText)
```

[Разбор связанной реализации](symbols-1051.md#sym-1050623)

<a id="sym-1050778"></a>

## FLandscapeEditorCustomNodeBuilder_TargetLayers::OnFilterTextCommitted

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_TargetLayers.h, строка 165 · prototype

```
void FLandscapeEditorCustomNodeBuilder_TargetLayers::OnFilterTextCommitted(const FText & InFilterText,ETextCommit::Type InCommitType)
```

[Разбор связанной реализации](symbols-1051.md#sym-1050624)

<a id="sym-1050779"></a>

## FLandscapeEditorCustomNodeBuilder_TargetLayers::GetWeightmapTargetLayerCount

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_TargetLayers.h, строка 166 · prototype

```
int32 FLandscapeEditorCustomNodeBuilder_TargetLayers::GetWeightmapTargetLayerCount() const
```

[Разбор связанной реализации](symbols-1051.md#sym-1050625)

<a id="sym-1050780"></a>

## FLandscapeEditorCustomNodeBuilder_TargetLayers::HasWeightmapTargetLayers

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_TargetLayers.h, строка 167 · prototype

```
bool FLandscapeEditorCustomNodeBuilder_TargetLayers::HasWeightmapTargetLayers() const
```

[Разбор связанной реализации](symbols-1051.md#sym-1050627)

<a id="sym-1050781"></a>

## FLandscapeEditorCustomNodeBuilder_TargetLayers::GetLayersFilterVisibility

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_TargetLayers.h, строка 168 · prototype

```
EVisibility FLandscapeEditorCustomNodeBuilder_TargetLayers::GetLayersFilterVisibility() const
```

[Разбор связанной реализации](symbols-1051.md#sym-1050628)

<a id="sym-1050782"></a>

## FLandscapeEditorCustomNodeBuilder_TargetLayers::GetLayersDisplayOptionsVisibility

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_TargetLayers.h, строка 169 · prototype

```
EVisibility FLandscapeEditorCustomNodeBuilder_TargetLayers::GetLayersDisplayOptionsVisibility() const
```

[Разбор связанной реализации](symbols-1051.md#sym-1050629)

<a id="sym-1050783"></a>

## FLandscapeEditorCustomNodeBuilder_TargetLayers::GetLayersFilterText

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_TargetLayers.h, строка 170 · prototype

```
FText FLandscapeEditorCustomNodeBuilder_TargetLayers::GetLayersFilterText() const
```

[Разбор связанной реализации](symbols-1051.md#sym-1050630)

<a id="sym-1050784"></a>

## FLandscapeEditorCustomNodeBuilder_TargetLayers::GetNumWeightmapTargetLayersText

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_TargetLayers.h, строка 171 · prototype

```
FText FLandscapeEditorCustomNodeBuilder_TargetLayers::GetNumWeightmapTargetLayersText() const
```

[Разбор связанной реализации](symbols-1051.md#sym-1050597)

<a id="sym-1050785"></a>

## SLandscapeEditorSelectableBorder::SLATE_BEGIN_ARGS

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_TargetLayers.h, строка 177 · function

```
SLandscapeEditorSelectableBorder::SLATE_BEGIN_ARGS(SLandscapeEditorSelectableBorder)
```

AST · строки 177–182

```
178 Инициализирует — : _Content() , _HAlign(HAlign_Fill) , _VAlign(VAlign_Fill) , _Padding(FMargin(2.0f))
182 Пустое тело функции.
```

<a id="sym-1050786"></a>

## SLandscapeEditorSelectableBorder::SLATE_DEFAULT_SLOT

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_TargetLayers.h, строка 183 · prototype

```
SLandscapeEditorSelectableBorder::SLATE_DEFAULT_SLOT(FArguments,Content)
```

[Одноимённые определения макроса](macros.md#macro-1808)

<a id="sym-1050787"></a>

## SLandscapeEditorSelectableBorder::OnMouseButtonUp

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_TargetLayers.h, строка 197 · prototype

```
FReply SLandscapeEditorSelectableBorder::OnMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1051.md#sym-1050684)

<a id="sym-1050788"></a>

## SLandscapeEditorSelectableBorder::OnMouseButtonDoubleClick

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_TargetLayers.h, строка 198 · prototype

```
FReply SLandscapeEditorSelectableBorder::OnMouseButtonDoubleClick(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1051.md#sym-1050685)

<a id="sym-1050789"></a>

## SLandscapeEditorSelectableBorder::GetBorder

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_TargetLayers.h, строка 199 · prototype

```
const FSlateBrush * SLandscapeEditorSelectableBorder::GetBorder() const
```

[Разбор связанной реализации](symbols-1051.md#sym-1050686)

<a id="sym-1050790"></a>

## FTargetLayerDragDropOp::DRAG_DROP_OPERATOR_TYPE

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_TargetLayers.h, строка 211 · prototype

```
FTargetLayerDragDropOp::DRAG_DROP_OPERATOR_TYPE(FTargetLayerDragDropOp,FDragAndDropVerticalBoxOp)
```

[Одноимённые определения макроса](macros.md#macro-470)

<a id="sym-1050791"></a>

## FTargetLayerDragDropOp::New

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_TargetLayers.h, строка 215 · prototype

```
TSharedRef<FTargetLayerDragDropOp> FTargetLayerDragDropOp::New(int32 InSlotIndexBeingDragged,SVerticalBox::FSlot * InSlotBeingDragged,TSharedPtr<SWidget> InWidgetToShow)
```

[Разбор связанной реализации](symbols-1051.md#sym-1050687)

<a id="sym-1050792"></a>

## FTargetLayerDragDropOp::~FTargetLayerDragDropOp

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_TargetLayers.h, строка 218 · prototype

```
FTargetLayerDragDropOp::~FTargetLayerDragDropOp()
```

[Разбор связанной реализации](symbols-1051.md#sym-1050688)

<a id="sym-1050793"></a>

## FTargetLayerDragDropOp::GetDefaultDecorator

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetailCustomization_TargetLayers.h, строка 220 · prototype

```
TSharedPtr<SWidget> FTargetLayerDragDropOp::GetDefaultDecorator() const
```

[Разбор связанной реализации](symbols-1051.md#sym-1050689)

<a id="sym-1050794"></a>

## FLandscapeEditorDetails::MakeInstance

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetails.cpp, строка 38 · function

```
TSharedRef<IDetailCustomization> FLandscapeEditorDetails::MakeInstance()
```

Возвращает результат MakeShareable с аргументами new FLandscapeEditorDetails. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 38–41

```
40 Возвращает MakeShareable(new FLandscapeEditorDetails)
```

<a id="sym-1050795"></a>

## FLandscapeEditorDetails::CustomizeDetails

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetails.cpp, строка 43 · function

```
void FLandscapeEditorDetails::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 43–224

```
45 Объявляет — FEdModeLandscape* LandscapeEdMode = GetEditorMode();
47 Если (LandscapeEdMode == nullptr)
49   Завершает вызов без значения
52 Объявляет — static const FLinearColor BorderColor = FLinearColor(0.2f, 0.2f, 0.2f, 0.2f);
53 Объявляет — static const FSlateBrush* BorderStyle = FAppStyle::GetBrush("DetailsView.GroupSection");
55 Объявляет — IDetailCategoryBuilder& LandscapeEditorCategory = DetailBuilder.EditCategory("LandscapeEditor", NSLOCTEXT("Contexts", "LandscapeEditor", "Landscape Editor"), ECategoryPriority::TypeSpecific);
57 Объявляет — IDetailCategoryBuilder& BrushSettingsCategory = DetailBuilder.EditCategory("Brush Settings");
61 Объявляет — auto CategorySorter = [](const TMap<FName, IDetailCategoryBuilder*>& Categories) { int32 Order = 0; auto SafeSetOrder = [&Categories, &Order](const FName& CategoryName ) { if (IDetailCategoryBuilder* const* Builder = Categories.Find(CategoryName)) { (*Builder)->SetSortOrder(Order++); } }; SafeSetOrder(FName("LandscapeEditor")); SafeSetOrder(FName("Import / Export")); SafeSetOrder(FName("Change Component Size")); SafeSetOrder(FName("New Landscape")); SafeSetOrder(FName("Tool Settings")); SafeSetOrder(FName("Brush Settings")); SafeSetOrder(FName("Select Mask")); SafeSetOrder(FName("Edit Layers")); SafeSetOrder(FName("Edit Layer Blueprint Brushes")); SafeSetOrder(FName("Target Layers")); };
86 Вызывает DetailBuilder.SortCategories(CategorySorter)
89 Объявляет — const ULandscapeSettings* Settings = GetDefault<ULandscapeSettings>();
90 Объявляет — TSharedRef<IPropertyHandle> BrushRadiusProperty = DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(ULandscapeEditorObject, BrushRadius));
91 Объявляет — TSharedRef<IPropertyHandle> PaintBrushRadiusProperty = DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(ULandscapeEditorObject, PaintBrushRadius));
92 Объявляет — const FString UIMaxString = FString::Printf(TEXT("%f"), Settings->GetBrushSizeUIMax());
93 Объявляет — const FString ClampMaxString = FString::Printf(TEXT("%f"), Settings->GetBrushSizeClampMax());
94 Вызывает BrushRadiusProperty->SetInstanceMetaData(TEXT("UIMax"), *UIMaxString)
95 Вызывает BrushRadiusProperty->SetInstanceMetaData(TEXT("ClampMax"), *ClampMaxString)
96 Вызывает PaintBrushRadiusProperty->SetInstanceMetaData(TEXT("UIMax"), *UIMaxString)
97 Вызывает PaintBrushRadiusProperty->SetInstanceMetaData(TEXT("ClampMax"), *ClampMaxString)
99 Операция — LandscapeEditorCategory.AddCustomRow(FText::GetEmpty()) .Visibility(TAttribute<EVisibility>::Create(TAttribute<EVisibility>::FGetter::CreateStatic(&FLandscapeEditorDetails::GetTargetLandscapeSelectorVisibility))) [ SNew(SComboButton) .OnGetMenuContent_Static(&FLandscapeEditorDetails::GetTargetLandscapeMenu) .ButtonContent() [ SNew(STextBlock) .Text_Static(&FLandscapeEditorDetails::GetTargetLandscapeName) ] ]
111 Объявляет — FText Reason;
112 Объявляет — bool bDisabledEditing = LandscapeEdMode->CurrentToolTarget.LandscapeInfo.IsValid() && !LandscapeEdMode->CanEditCurrentTarget(&Reason);
114 Если (bDisabledEditing)
116   Операция — LandscapeEditorCategory.AddCustomRow(FText::GetEmpty()) [ SNew(SMultiLineEditableTextBox) .IsReadOnly(true) .AutoWrapText(true) .Font(FCoreStyle::GetDefaultFontStyle("Bold", 10)) .Justification(ETextJustify::Center) .BackgroundColor(FCoreStyle::Get().GetColor("ErrorReporting.BackgroundColor")) .ForegroundColor(FCoreStyle::Get().GetColor("ErrorReporting.ForegroundColor")) .Text(Reason) ]
130 Если (bDisabledEditing && LandscapeEdMode->CurrentTool->GetToolName() != FName("NewLandscape"))
132   Завершает вызов без значения
137 Объявляет — TSharedPtr<SSegmentedControl<FName>> BrushSelectors = SNew(SSegmentedControl<FName>) .OnValueChanged(this, &FLandscapeEditorDetails::SetBrushCommand) .Value(this, &FLandscapeEditorDetails::GetCurrentBrushFName) ;
140 Перебор — for (FName BrushName : LandscapeEdMode->CurrentTool->ValidBrushes)
142   Объявляет — TSharedPtr<FUICommandInfo> Command = FLandscapeEditorCommands::Get().NameToCommandMap.FindRef(BrushName);
143   Если (Command.IsValid())
145     Вызывает BrushSelectors->AddSlot(BrushName) .Icon(Command->GetIcon().GetIcon()) .ToolTip(Command->GetDescription())
150 Вызывает BrushSelectors->RebuildChildren()
152 Объявляет — TSharedPtr<SSegmentedControl<FName>> FalloffSelectors = SNew(SSegmentedControl<FName>) .OnValueChanged(this, &FLandscapeEditorDetails::SetBrushCommand) .Value(this, &FLandscapeEditorDetails::GetCurrentBrushFalloffFName) + SSegmentedControl<FName>::Slot(FName("Circle_Smooth")).Icon(FLandscapeEditorCommands::Get().CircleBrush_Smooth->GetIcon().GetIcon()).ToolTip(FLandscapeEditorCommands::Get().CircleBrush_Smooth->GetDescription()) + SSegmentedControl<FName>::Slot(FName("Circle_Linear")).Icon(FLandscapeEditorCommands::Get().CircleBrush_Linear->GetIcon().GetIcon()).ToolTip(FLandscapeEditorCommands::Get().CircleBrush_Linear->GetDescription()) + SSegmentedControl<FName>::Slot(FName("Circle_Spherical")).Icon(FLandscapeEditorCommands::Get().CircleBrush_Spherical->GetIcon().GetIcon()).ToolTip(FLandscapeEditorCommands::Get().CircleBrush_Spherical->GetDescription()) + SSegmentedControl<FName>::Slot(FName("Circle_Tip")).Icon(FLandscapeEditorCommands::Get().CircleBrush_Tip->GetIcon().GetIcon()).ToolTip(FLandscapeEditorCommands::Get().CircleBrush_Tip->GetDescription());
160 Операция — LandscapeEditorCategory.AddCustomRow(FText::GetEmpty()) .Visibility(TAttribute<EVisibility>::Create(TAttribute<EVisibility>::FGetter::CreateSP(this, &FLandscapeEditorDetails::GetBrushSelectorVisibility))) .NameContent() [ SNew(STextBlock) .TextStyle( &FCoreStyle::Get().GetWidgetStyle<FTextBlockStyle>( "SmallText" ) ) .Text(LOCTEXT("BrushSelector", "Brush Type")) .ToolTipText(LOCTEXT("BrushSelectorToolTip", "Selects the type of brush to use")) ] .ValueContent() [ BrushSelectors.ToSharedRef() ]
174 Операция — LandscapeEditorCategory.AddCustomRow(FText::GetEmpty()) .Visibility(TAttribute<EVisibility>::Create(TAttribute<EVisibility>::FGetter::CreateSP(this, &FLandscapeEditorDetails::GetBrushFalloffSelectorVisibility))) .NameContent() [ SNew(STextBlock) .TextStyle( &FCoreStyle::Get().GetWidgetStyle<FTextBlockStyle>( "SmallText" ) ) .Text(LOCTEXT("BrushFalloff", "Brush Falloff")) .ToolTipText(LOCTEXT("BrushFalloffToolTip", "Selects the profile shape of the brush falloff")) ] .ValueContent() [ FalloffSelectors.ToSharedRef() ]
190 Записывает в Customization_NewLandscape значение MakeShareable(new FLandscapeEditorDetailCustomization_NewLandscape)
191 Вызывает Customization_NewLandscape->CustomizeDetails(DetailBuilder)
192 Записывает в Customization_ImportExport значение MakeShareable(new FLandscapeEditorDetailCustomization_ImportExport)
193 Вызывает Customization_ImportExport->CustomizeDetails(DetailBuilder)
194 Записывает в Customization_ResizeLandscape значение MakeShareable(new FLandscapeEditorDetailCustomization_ResizeLandscape)
195 Вызывает Customization_ResizeLandscape->CustomizeDetails(DetailBuilder)
196 Записывает в Customization_CopyPaste значение MakeShareable(new FLandscapeEditorDetailCustomization_CopyPaste)
197 Вызывает Customization_CopyPaste->CustomizeDetails(DetailBuilder)
198 Записывает в Customization_MiscTools значение MakeShareable(new FLandscapeEditorDetailCustomization_MiscTools)
199 Вызывает Customization_MiscTools->CustomizeDetails(DetailBuilder)
202 Записывает в Customization_AlphaBrush значение MakeShareable(new FLandscapeEditorDetailCustomization_AlphaBrush)
203 Вызывает Customization_AlphaBrush->CustomizeDetails(DetailBuilder)
206 Если (LandscapeEdMode->CurrentTool->GetToolName() != FName("NewLandscape"))
209   Записывает в Customization_Blueprint значение MakeShareable(new FLandscapeEditorDetailCustomization_Blueprint)
210   Вызывает Customization_Blueprint->CustomizeDetails(DetailBuilder)
213   Записывает в Customization_EditLayersStack значение MakeShareable(new FLandscapeEditorDetailCustomization_EditLayersStack)
214   Вызывает Customization_EditLayersStack->CustomizeDetails(DetailBuilder)
217   Записывает в Customization_LayersBrushStack значение MakeShareable(new FLandscapeEditorDetailCustomization_LayersBrushStack)
218   Вызывает Customization_LayersBrushStack->CustomizeDetails(DetailBuilder)
222 Записывает в Customization_TargetLayers значение MakeShareable(new FLandscapeEditorDetailCustomization_TargetLayers)
223 Вызывает Customization_TargetLayers->CustomizeDetails(DetailBuilder)
```

<a id="sym-1050796"></a>

## FLandscapeEditorDetails::CustomizeDetails::__anonb97bd76f0102

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetails.cpp, строка 62 · function

```
FLandscapeEditorDetails::CustomizeDetails::__anonb97bd76f0102(const TMap<FName, IDetailCategoryBuilder*>& Categories)
```

Лямбда AST · строки 62–84

```
61 Захват лямбды — []
63 Объявляет — int32 Order = 0;
64 Объявляет — auto SafeSetOrder = [&Categories, &Order](const FName& CategoryName ) { if (IDetailCategoryBuilder* const* Builder = Categories.Find(CategoryName)) { (*Builder)->SetSortOrder(Order++); } };
72 Вызывает SafeSetOrder(FName("LandscapeEditor"))
73 Вызывает SafeSetOrder(FName("Import / Export"))
74 Вызывает SafeSetOrder(FName("Change Component Size"))
75 Вызывает SafeSetOrder(FName("New Landscape"))
77 Вызывает SafeSetOrder(FName("Tool Settings"))
78 Вызывает SafeSetOrder(FName("Brush Settings"))
79 Вызывает SafeSetOrder(FName("Select Mask"))
81 Вызывает SafeSetOrder(FName("Edit Layers"))
82 Вызывает SafeSetOrder(FName("Edit Layer Blueprint Brushes"))
83 Вызывает SafeSetOrder(FName("Target Layers"))
```

<a id="sym-1050797"></a>

## FLandscapeEditorDetails::CustomizeDetails::__anonb97bd76f0102::__anonb97bd76f0202

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetails.cpp, строка 65 · function

```
FLandscapeEditorDetails::CustomizeDetails::__anonb97bd76f0102::__anonb97bd76f0202(const FName& CategoryName )
```

Лямбда AST · строки 65–70

```
64 Захват лямбды — [&Categories, &Order]
66 Если (IDetailCategoryBuilder* const* Builder = Categories.Find(CategoryName))
68   Вызывает (*Builder)->SetSortOrder(Order++)
```

<a id="sym-1050798"></a>

## FLandscapeEditorDetails::GetTargetLandscapeSelectorVisibility

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetails.cpp, строка 226 · function

```
EVisibility FLandscapeEditorDetails::GetTargetLandscapeSelectorVisibility()
```

AST · строки 226–235

```
228 Объявляет — FEdModeLandscape* LandscapeEdMode = GetEditorMode();
229 Если (LandscapeEdMode && (LandscapeEdMode->GetLandscapeList().Num() > 1) && !IsToolActive("NewLandscape"))
231   Возвращает EVisibility::Visible
234 Возвращает EVisibility::Collapsed
```

<a id="sym-1050799"></a>

## FLandscapeEditorDetails::GetLandscapeDisplayName

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetails.cpp, строка 237 · function

```
FText FLandscapeEditorDetails::GetLandscapeDisplayName(ALandscape * InLandscape)
```

AST · строки 237–252

```
239 Объявляет — FString DisplayString = InLandscape->GetActorLabel();
240 Если (UWorld* OwningWorld = InLandscape->GetWorld())
242   Объявляет — ULevel* Level = InLandscape->GetLevel();
243   Объявляет — ULevelInstanceSubsystem* LevelInstanceSubsystem = UWorld::GetSubsystem<ULevelInstanceSubsystem>(OwningWorld);
244   Если ((LevelInstanceSubsystem != nullptr) && (Level != nullptr) && (Level != OwningWorld->PersistentLevel))
248     Записывает в DisplayString значение LevelInstanceSubsystem->PrefixWithParentLevelInstanceActorLabels(DisplayString, Level)
251 Возвращает FText::FromString(DisplayString)
```

<a id="sym-1050800"></a>

## FLandscapeEditorDetails::GetTargetLandscapeName

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetails.cpp, строка 254 · function

```
FText FLandscapeEditorDetails::GetTargetLandscapeName()
```

AST · строки 254–269

```
256 Объявляет — FEdModeLandscape* LandscapeEdMode = GetEditorMode();
257 Если (LandscapeEdMode)
259   Объявляет — ULandscapeInfo* Info = LandscapeEdMode->CurrentToolTarget.LandscapeInfo.Get();
260   Если (Info)
262     Если (ALandscape* LandscapeActor = Info->LandscapeActor.Get())
264       Возвращает GetLandscapeDisplayName(LandscapeActor)
268 Возвращает FText()
```

<a id="sym-1050801"></a>

## FLandscapeEditorDetails::GetTargetLandscapeMenu

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetails.cpp, строка 271 · function

```
TSharedRef<SWidget> FLandscapeEditorDetails::GetTargetLandscapeMenu()
```

AST · строки 271–302

```
273 Объявляет — FEdModeLandscape* LandscapeEdMode = GetEditorMode();
274 Если (LandscapeEdMode)
276   Объявляет — FMenuBuilder MenuBuilder(true, NULL);
278   Объявляет — TArray<ULandscapeInfo*> LandscapeInfoList;
280   Объявляет — const TArray<FLandscapeListInfo>& LandscapeList = LandscapeEdMode->GetLandscapeList();
281   Цикл — for (auto It = LandscapeList.CreateConstIterator(); It; It++)
283     Если (ALandscape* LandscapeActor = It->Info->LandscapeActor.Get())
285       Вызывает LandscapeInfoList.Add(It->Info)
290   Вызывает LandscapeInfoList.Sort([](const ULandscapeInfo& InLHS, const ULandscapeInfo& InRHS) { return GetLandscapeDisplayName(InLHS.LandscapeActor.Get()).ToString().Compare(GetLandscapeDisplayName(InRHS.LandscapeActor.Get()).ToString()) < 0;})
292   Перебор — for (ULandscapeInfo* LandscapeInfo : LandscapeInfoList)
294     Объявляет — FUIAction Action = FUIAction(FExecuteAction::CreateStatic(&FLandscapeEditorDetails::OnChangeTargetLandscape, MakeWeakObjectPtr(LandscapeInfo)));
295     Вызывает MenuBuilder.AddMenuEntry(GetLandscapeDisplayName(LandscapeInfo->LandscapeActor.Get()), FText(), FSlateIcon(), Action)
298   Возвращает MenuBuilder.MakeWidget()
301 Возвращает SNullWidget::NullWidget
```

<a id="sym-1050802"></a>

## FLandscapeEditorDetails::GetTargetLandscapeMenu::__anonb97bd76f0302

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetails.cpp, строка 290 · function

```
FLandscapeEditorDetails::GetTargetLandscapeMenu::__anonb97bd76f0302(const ULandscapeInfo& InLHS, const ULandscapeInfo& InRHS)
```

Лямбда AST · строки 290–290

```
290 Захват лямбды — []
290 Возвращает GetLandscapeDisplayName(InLHS.LandscapeActor.Get()).ToString().Compare(GetLandscapeDisplayName(InRHS.LandscapeActor.Get()).ToString()) < 0
```

<a id="sym-1050803"></a>

## FLandscapeEditorDetails::OnChangeTargetLandscape

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetails.cpp, строка 304 · function

```
void FLandscapeEditorDetails::OnChangeTargetLandscape(TWeakObjectPtr<ULandscapeInfo> LandscapeInfo)
```

AST · строки 304–311

```
306 Объявляет — FEdModeLandscape* LandscapeEdMode = GetEditorMode();
307 Если (LandscapeEdMode)
309   Вызывает LandscapeEdMode->SetTargetLandscape(LandscapeInfo)
```

<a id="sym-1050804"></a>

## FLandscapeEditorDetails::GetCurrentBrushFName

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetails.cpp, строка 313 · function

```
FName FLandscapeEditorDetails::GetCurrentBrushFName() const
```

AST · строки 313–322

```
315 Объявляет — FEdModeLandscape* LandscapeEdMode = GetEditorMode();
316 Если (LandscapeEdMode != NULL && LandscapeEdMode->CurrentBrush != NULL)
318   Возвращает LandscapeEdMode->LandscapeBrushSets[LandscapeEdMode->CurrentBrushSetIndex].BrushSetName
321 Возвращает NAME_None
```

<a id="sym-1050805"></a>

## FLandscapeEditorDetails::GetBrushSelectorIsVisible

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetails.cpp, строка 324 · function

```
bool FLandscapeEditorDetails::GetBrushSelectorIsVisible() const
```

AST · строки 324–336

```
326 Объявляет — FEdModeLandscape* LandscapeEdMode = GetEditorMode();
327 Если (LandscapeEdMode && LandscapeEdMode->CurrentTool)
329   Если (LandscapeEdMode->CurrentTool->ValidBrushes.Num() >= 2)
331     Возвращает true
335 Возвращает false
```

<a id="sym-1050806"></a>

## FLandscapeEditorDetails::GetBrushSelectorVisibility

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetails.cpp, строка 338 · function

```
EVisibility FLandscapeEditorDetails::GetBrushSelectorVisibility() const
```

AST · строки 338–341

```
340 Возвращает GetBrushSelectorIsVisible() ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-1050807"></a>

## FLandscapeEditorDetails::GetCurrentBrushFalloffFName

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetails.cpp, строка 343 · function

```
FName FLandscapeEditorDetails::GetCurrentBrushFalloffFName() const
```

AST · строки 343–352

```
345 Объявляет — FEdModeLandscape* LandscapeEdMode = GetEditorMode();
346 Если (LandscapeEdMode != NULL && LandscapeEdMode->CurrentBrush != NULL && GetBrushFalloffSelectorIsVisible())
348   Возвращает LandscapeEdMode->CurrentBrush->GetBrushName()
351 Возвращает NAME_None
```

<a id="sym-1050808"></a>

## FLandscapeEditorDetails::SetBrushCommand

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetails.cpp, строка 354 · function

```
void FLandscapeEditorDetails::SetBrushCommand(FName InBrush)
```

AST · строки 354–362

```
356 Объявляет — TSharedPtr<FUICommandList> CommandList = GetEditorMode()->GetUICommandList();
357 Объявляет — TSharedPtr<FUICommandInfo> BrushCommand = FLandscapeEditorCommands::Get().NameToCommandMap.FindRef(InBrush);
358 Если (CommandList.IsValid() && BrushCommand.IsValid())
360   Вызывает CommandList->ExecuteAction( BrushCommand.ToSharedRef() )
```

<a id="sym-1050809"></a>

## FLandscapeEditorDetails::GetBrushFalloffSelectorIsVisible

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetails.cpp, строка 364 · function

```
bool FLandscapeEditorDetails::GetBrushFalloffSelectorIsVisible() const
```

AST · строки 364–378

```
366 Объявляет — FEdModeLandscape* LandscapeEdMode = GetEditorMode();
367 Если (LandscapeEdMode && LandscapeEdMode->CurrentBrush != NULL)
369   Объявляет — const FLandscapeBrushSet& CurrentBrushSet = LandscapeEdMode->LandscapeBrushSets[LandscapeEdMode->CurrentBrushSetIndex];
371   Если (CurrentBrushSet.Brushes.Num() >= 2)
373     Возвращает true
377 Возвращает false
```

<a id="sym-1050810"></a>

## FLandscapeEditorDetails::GetBrushFalloffSelectorVisibility

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetails.cpp, строка 380 · function

```
EVisibility FLandscapeEditorDetails::GetBrushFalloffSelectorVisibility() const
```

AST · строки 380–383

```
382 Возвращает GetBrushFalloffSelectorIsVisible() ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-1050811"></a>

## FLandscapeEditorDetails::IsBrushSetEnabled

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetails.cpp, строка 385 · function

```
bool FLandscapeEditorDetails::IsBrushSetEnabled() const
```

AST · строки 385–389

```
387 Объявляет — FEdModeLandscape* LandscapeEdMode = GetEditorMode();
388 Возвращает (LandscapeEdMode != nullptr && LandscapeEdMode->GetLandscapeList().Num() > 0)
```

<a id="sym-1050812"></a>

## FLandscapeEditorDetails::MakeInstance

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetails.h, строка 43 · prototype

```
TSharedRef<IDetailCustomization> FLandscapeEditorDetails::MakeInstance()
```

[Разбор связанной реализации](symbols-1051.md#sym-1050794)

Комментарий исходника

```
Makes a new instance of this detail layout class for a specific detail view requesting it
```

<a id="sym-1050813"></a>

## FLandscapeEditorDetails::CustomizeDetails

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetails.h, строка 46 · prototype

```
void FLandscapeEditorDetails::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-1051.md#sym-1050795)

Комментарий исходника

```
IDetailCustomization interface
```

<a id="sym-1050814"></a>

## FLandscapeEditorDetails::GetTargetLandscapeSelectorVisibility

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetails.h, строка 49 · prototype

```
EVisibility FLandscapeEditorDetails::GetTargetLandscapeSelectorVisibility()
```

[Разбор связанной реализации](symbols-1051.md#sym-1050798)

<a id="sym-1050815"></a>

## FLandscapeEditorDetails::GetLandscapeDisplayName

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetails.h, строка 50 · prototype

```
FText FLandscapeEditorDetails::GetLandscapeDisplayName(ALandscape * InLandscape)
```

[Разбор связанной реализации](symbols-1051.md#sym-1050799)

<a id="sym-1050816"></a>

## FLandscapeEditorDetails::GetTargetLandscapeName

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetails.h, строка 51 · prototype

```
FText FLandscapeEditorDetails::GetTargetLandscapeName()
```

[Разбор связанной реализации](symbols-1051.md#sym-1050800)

<a id="sym-1050817"></a>

## FLandscapeEditorDetails::GetTargetLandscapeMenu

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetails.h, строка 52 · prototype

```
TSharedRef<SWidget> FLandscapeEditorDetails::GetTargetLandscapeMenu()
```

[Разбор связанной реализации](symbols-1051.md#sym-1050801)

<a id="sym-1050818"></a>

## FLandscapeEditorDetails::OnChangeTargetLandscape

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetails.h, строка 53 · prototype

```
void FLandscapeEditorDetails::OnChangeTargetLandscape(TWeakObjectPtr<ULandscapeInfo> LandscapeInfo)
```

[Разбор связанной реализации](symbols-1051.md#sym-1050803)

<a id="sym-1050819"></a>

## FLandscapeEditorDetails::GetCurrentBrushFName

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetails.h, строка 55 · prototype

```
FName FLandscapeEditorDetails::GetCurrentBrushFName() const
```

[Разбор связанной реализации](symbols-1051.md#sym-1050804)

<a id="sym-1050820"></a>

## FLandscapeEditorDetails::GetBrushSelectorIsVisible

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetails.h, строка 56 · prototype

```
bool FLandscapeEditorDetails::GetBrushSelectorIsVisible() const
```

[Разбор связанной реализации](symbols-1051.md#sym-1050805)

<a id="sym-1050821"></a>

## FLandscapeEditorDetails::GetBrushSelectorVisibility

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetails.h, строка 57 · prototype

```
EVisibility FLandscapeEditorDetails::GetBrushSelectorVisibility() const
```

[Разбор связанной реализации](symbols-1051.md#sym-1050806)

<a id="sym-1050822"></a>

## FLandscapeEditorDetails::GetCurrentBrushFalloffFName

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetails.h, строка 59 · prototype

```
FName FLandscapeEditorDetails::GetCurrentBrushFalloffFName() const
```

[Разбор связанной реализации](symbols-1051.md#sym-1050807)

<a id="sym-1050823"></a>

## FLandscapeEditorDetails::GetBrushFalloffSelectorIsVisible

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetails.h, строка 60 · prototype

```
bool FLandscapeEditorDetails::GetBrushFalloffSelectorIsVisible() const
```

[Разбор связанной реализации](symbols-1051.md#sym-1050809)

<a id="sym-1050824"></a>

## FLandscapeEditorDetails::GetBrushFalloffSelectorVisibility

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetails.h, строка 61 · prototype

```
EVisibility FLandscapeEditorDetails::GetBrushFalloffSelectorVisibility() const
```

[Разбор связанной реализации](symbols-1051.md#sym-1050810)

<a id="sym-1050825"></a>

## FLandscapeEditorDetails::SetBrushCommand

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetails.h, строка 63 · prototype

```
void FLandscapeEditorDetails::SetBrushCommand(FName)
```

[Разбор связанной реализации](symbols-1051.md#sym-1050808)

<a id="sym-1050826"></a>

## FLandscapeEditorDetails::IsBrushSetEnabled

Source/Editor/LandscapeEditor/Private/LandscapeEditorDetails.h, строка 65 · prototype

```
bool FLandscapeEditorDetails::IsBrushSetEnabled() const
```

[Разбор связанной реализации](symbols-1051.md#sym-1050811)

<a id="sym-1050827"></a>

## FRegisteredLandscapeHeightmapFileFormat::FRegisteredLandscapeHeightmapFileFormat

Source/Editor/LandscapeEditor/Private/LandscapeEditorModule.cpp, строка 63 · prototype

```
FRegisteredLandscapeHeightmapFileFormat::FRegisteredLandscapeHeightmapFileFormat(TSharedRef<ILandscapeHeightmapFileFormat> InFileFormat)
```

[Разбор связанной реализации](symbols-1051.md#sym-1050860)

<a id="sym-1050828"></a>

## FRegisteredLandscapeWeightmapFileFormat::FRegisteredLandscapeWeightmapFileFormat

Source/Editor/LandscapeEditor/Private/LandscapeEditorModule.cpp, строка 72 · prototype

```
FRegisteredLandscapeWeightmapFileFormat::FRegisteredLandscapeWeightmapFileFormat(TSharedRef<ILandscapeWeightmapFileFormat> InFileFormat)
```

[Разбор связанной реализации](symbols-1051.md#sym-1050861)

<a id="sym-1050829"></a>

## FLandscapeEditorModule::StartupModule

Source/Editor/LandscapeEditor/Private/LandscapeEditorModule.cpp, строка 82 · function

```
void FLandscapeEditorModule::StartupModule()
```

AST · строки 82–183

```
84 Вызывает FLandscapeEditorCommands::Register()
87 Вызывает FEditorModeRegistry::Get().RegisterMode<FEdModeLandscape>( FBuiltinEditorModes::EM_Landscape, NSLOCTEXT("EditorModes", "LandscapeMode", "Landscape"), FSlateIcon(FAppStyle::GetAppStyleSetName(), "LevelEditor.LandscapeMode", "LevelEditor.LandscapeMode.Small"), true, 300 )
96 Объявляет — FEditorWidgetsModule& EditorWidgetsModule = FModuleManager::LoadModuleChecked<FEditorWidgetsModule>("EditorWidgets");
97 Вызывает EditorWidgetsModule.GetObjectNameEditSinkRegistry()->RegisterObjectNameEditSink(MakeShared<FLandscapeEditLayerObjectNameEditSink>())
100 Объявляет — FPropertyEditorModule& PropertyModule = FModuleManager::GetModuleChecked<FPropertyEditorModule>("PropertyEditor");
101 Вызывает PropertyModule.RegisterCustomClassLayout("LandscapeEditorObject", FOnGetDetailCustomizationInstance::CreateStatic(&FLandscapeEditorDetails::MakeInstance))
102 Вызывает PropertyModule.RegisterCustomPropertyTypeLayout("GizmoImportLayer", FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FLandscapeEditorStructCustomization_FGizmoImportLayer::MakeInstance))
103 Вызывает PropertyModule.RegisterCustomPropertyTypeLayout("LandscapeImportLayer", FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FLandscapeEditorStructCustomization_FLandscapeImportLayer::MakeInstance))
104 Вызывает PropertyModule.RegisterCustomPropertyTypeLayout("LandscapeTargetLayerAssetFilePath", FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FLandscapeEditorStructCustomization_FTargetLayerAssetPath::MakeInstance))
105 Вызывает PropertyModule.RegisterCustomPropertyTypeLayout("LandscapeGrassName", FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FLandscapeGrassNameCustomization::MakeInstance))
107 Вызывает PropertyModule.RegisterCustomClassLayout("LandscapeSplineControlPoint", FOnGetDetailCustomizationInstance::CreateStatic(&FLandscapeSplineDetails::MakeInstance))
108 Вызывает PropertyModule.RegisterCustomClassLayout("LandscapeSplineSegment", FOnGetDetailCustomizationInstance::CreateStatic(&FLandscapeSplineDetails::MakeInstance))
110 Вызывает PropertyModule.RegisterCustomClassLayout("LandscapeProxy", FOnGetDetailCustomizationInstance::CreateStatic(&FLandscapeProxyUIDetails::MakeInstance))
111 Вызывает PropertyModule.RegisterCustomClassLayout("LandscapeGrassType", FOnGetDetailCustomizationInstance::CreateStatic(&FLandscapeGrassTypeDetails::MakeInstance))
114 Вызывает RegisterCustomEditLayerClassLayout("LandscapeEditLayerBase", FOnGetLandscapeEditLayerCustomizationInstance::CreateStatic(&FLandscapeEditLayerContextMenuCustomization_Base::MakeInstance))
115 Вызывает RegisterCustomEditLayerClassLayout("LandscapeEditLayer", FOnGetLandscapeEditLayerCustomizationInstance::CreateStatic(&FLandscapeEditLayerContextMenuCustomization_Layer::MakeInstance))
116 Вызывает RegisterCustomEditLayerClassLayout("LandscapeEditLayerPersistent", FOnGetLandscapeEditLayerCustomizationInstance::CreateStatic(&FLandscapeEditLayerContextMenuCustomization_Persistent::MakeInstance))
117 Вызывает RegisterCustomEditLayerClassLayout("LandscapeEditLayerSplines", FOnGetLandscapeEditLayerCustomizationInstance::CreateStatic(&FLandscapeEditLayerContextMenuCustomization_Splines::MakeInstance))
120 Вызывает RegisterPropertySectionMappings()
122 Записывает в GlobalUICommandList значение MakeShareable(new FUICommandList)
123 Объявляет — const FLandscapeEditorCommands& LandscapeActions = FLandscapeEditorCommands::Get();
124 Вызывает GlobalUICommandList->MapAction(LandscapeActions.ViewModeNormal, FExecuteAction::CreateStatic(&ChangeLandscapeViewMode, ELandscapeViewMode::Normal), FCanExecuteAction(), FIsActionChecked::CreateStatic(&IsLandscapeViewModeSelected, ELandscapeViewMode::Normal))
125 Вызывает GlobalUICommandList->MapAction(LandscapeActions.ViewModeLOD, FExecuteAction::CreateStatic(&ChangeLandscapeViewMode, ELandscapeViewMode::LOD), FCanExecuteAction(), FIsActionChecked::CreateStatic(&IsLandscapeViewModeSelected, ELandscapeViewMode::LOD))
126 Вызывает GlobalUICommandList->MapAction(LandscapeActions.ViewModeLayerDensity, FExecuteAction::CreateStatic(&ChangeLandscapeViewMode, ELandscapeViewMode::LayerDensity), FCanExecuteAction(), FIsActionChecked::CreateStatic(&IsLandscapeViewModeSelected, ELandscapeViewMode::LayerDensity))
127 Вызывает GlobalUICommandList->MapAction(LandscapeActions.ViewModeLayerDebug, FExecuteAction::CreateStatic(&ChangeLandscapeViewMode, ELandscapeViewMode::DebugLayer), FCanExecuteAction(), FIsActionChecked::CreateStatic(&IsLandscapeViewModeSelected, ELandscapeViewMode::DebugLayer))
128 Вызывает GlobalUICommandList->MapAction(LandscapeActions.ViewModeWireframeOnTop, FExecuteAction::CreateStatic(&ChangeLandscapeViewMode, ELandscapeViewMode::WireframeOnTop), FCanExecuteAction(), FIsActionChecked::CreateStatic(&IsLandscapeViewModeSelected, ELandscapeViewMode::WireframeOnTop))
129 Вызывает GlobalUICommandList->MapAction(LandscapeActions.ViewModeLayerUsage, FExecuteAction::CreateStatic(&ChangeLandscapeViewMode, ELandscapeViewMode::LayerUsage), FCanExecuteAction(), FIsActionChecked::CreateStatic(&IsLandscapeViewModeSelected, ELandscapeViewMode::LayerUsage))
130 Вызывает GlobalUICommandList->MapAction(LandscapeActions.ViewModeLayerContribution, FExecuteAction::CreateStatic(&ChangeLandscapeViewMode, ELandscapeViewMode::LayerContribution), FCanExecuteAction(), FIsActionChecked::CreateStatic(&IsLandscapeViewModeSelected, ELandscapeViewMode::LayerContribution))
133 Объявляет — UToolMenu* ViewportMenu = UToolMenus::Get()->ExtendMenu("UnrealEd.ViewportToolbar.View");
134 Объявляет — FToolMenuSection& LandscapeSection = ViewportMenu->FindOrAddSection("LevelViewportLandscape");
135 Вызывает LandscapeSection.AddSubMenu( "LandscapeVisualizers", LOCTEXT("LandscapeSubMenu", "Visualizers"), LOCTEXT("LandscapeSubMenu_ToolTip", "Select a landscape visualizer"), FNewToolMenuDelegate::CreateRaw(this, &FLandscapeEditorModule::ConstructLandscapeViewportMenu), /*bInOpenSubMenuOnClick = */false, FSlateIcon(FAppStyle::GetAppStyleSetName(), "EditorViewport.Visualizers"))
143 Объявляет — FLevelEditorModule& LevelEditorModule = FModuleManager::LoadModuleChecked<FLevelEditorModule>("LevelEditor");
146 Если (TSharedPtr<FFilterCategory> EnvironmentFilterCategory = LevelEditorModule.GetOutlinerFilterCategory(FLevelEditorOutlinerBuiltInCategories::Environment()))
148   Объявляет — TSharedRef<FCustomClassFilterData> LandscapeActorClassData = MakeShared<FCustomClassFilterData>(ALandscape::StaticClass(), EnvironmentFilterCategory, FLinearColor::White);
149   Вызывает LevelEditorModule.AddCustomClassFilterToOutliner(LandscapeActorClassData)
153 Объявляет — UActorFactoryLandscape* LandscapeActorFactory = NewObject<UActorFactoryLandscape>();
154 Записывает в LandscapeActorFactory->NewActorClass значение ALandscape::StaticClass()
155 Вызывает GEditor->ActorFactories.Add(LandscapeActorFactory)
157 Объявляет — UActorFactoryLandscape* LandscapeProxyActorFactory = NewObject<UActorFactoryLandscape>();
158 Записывает в LandscapeProxyActorFactory->NewActorClass значение ALandscapeProxy::StaticClass()
159 Вызывает GEditor->ActorFactories.Add(LandscapeProxyActorFactory)
162 Вызывает RegisterHeightmapFileFormat(MakeShareable(new FLandscapeHeightmapFileFormat_Png()))
163 Вызывает RegisterWeightmapFileFormat(MakeShareable(new FLandscapeWeightmapFileFormat_Png()))
164 Вызывает RegisterHeightmapFileFormat(MakeShareable(new FLandscapeHeightmapFileFormat_Raw()))
165 Вызывает RegisterWeightmapFileFormat(MakeShareable(new FLandscapeWeightmapFileFormat_Raw()))
168 Объявляет — UToolMenu* BuildMenu = UToolMenus::Get()->ExtendMenu("LevelEditor.MainMenu.Build");
169 Если (BuildMenu)
171   Объявляет — FToolMenuSection& Section = BuildMenu->FindOrAddSection("LevelEditorLandscape");
173   Объявляет — FUIAction ActionSaveModifiedLandscapes(FExecuteAction::CreateStatic(&UE::Landscape::SaveModifiedLandscapes, UE::Landscape::EBuildFlags::WriteFinalLog), FCanExecuteAction::CreateStatic(&UE::Landscape::HasModifiedLandscapes));
174   Вызывает Section.AddMenuEntry(NAME_None, LOCTEXT("SaveModifiedLandscapes", "Save Modified Landscapes"), LOCTEXT("SaveModifiedLandscapesToolTip", "Save landscapes that were modified outside of the editor mode"), TAttribute<FSlateIcon>(), ActionSaveModifiedLandscapes, EUserInterfaceActionType::Button)
179 Объявляет — ILandscapeModule& LandscapeModule = FModuleManager::GetModuleChecked<ILandscapeModule>("Landscape");
180 Вызывает LandscapeModule.SetLandscapeEditorServices(this)
182 Вызывает LandscapeImageFileCache.Reset(new FLandscapeImageFileCache())
```

<a id="sym-1050830"></a>

## FLandscapeEditorModule::ShutdownModule

Source/Editor/LandscapeEditor/Private/LandscapeEditorModule.cpp, строка 188 · function

```
void FLandscapeEditorModule::ShutdownModule()
```

AST · строки 188–236

```
190 Вызывает FLandscapeEditorCommands::Unregister()
193 Вызывает FEditorModeRegistry::Get().UnregisterMode(FBuiltinEditorModes::EM_Landscape)
196 Объявляет — FEditorWidgetsModule& EditorWidgetsModule = FModuleManager::LoadModuleChecked<FEditorWidgetsModule>("EditorWidgets");
197 Вызывает EditorWidgetsModule.GetObjectNameEditSinkRegistry()->UnregisterObjectNameEditSink(MakeShared<FLandscapeEditLayerObjectNameEditSink>())
200 Объявляет — FPropertyEditorModule& PropertyModule = FModuleManager::GetModuleChecked<FPropertyEditorModule>("PropertyEditor");
201 Вызывает PropertyModule.UnregisterCustomClassLayout("LandscapeEditorObject")
202 Вызывает PropertyModule.UnregisterCustomPropertyTypeLayout("GizmoImportLayer")
203 Вызывает PropertyModule.UnregisterCustomPropertyTypeLayout("LandscapeImportLayer")
204 Вызывает PropertyModule.UnregisterCustomPropertyTypeLayout("LandscapeTargetLayerAssetFilePath")
205 Вызывает PropertyModule.UnregisterCustomPropertyTypeLayout("LandscapeGrassName")
207 Вызывает PropertyModule.UnregisterCustomClassLayout("LandscapeSplineControlPoint")
208 Вызывает PropertyModule.UnregisterCustomClassLayout("LandscapeSplineSegment")
210 Вызывает PropertyModule.UnregisterCustomClassLayout("LandscapeProxy")
211 Вызывает PropertyModule.UnregisterCustomClassLayout("LandscapeGrassType")
214 Вызывает UnregisterCustomEditLayerClassLayout("LandscapeEditLayerBase")
215 Вызывает UnregisterCustomEditLayerClassLayout("LandscapeEditLayer")
216 Вызывает UnregisterCustomEditLayerClassLayout("LandscapeEditLayerPersistent")
217 Вызывает UnregisterCustomEditLayerClassLayout("LandscapeEditLayerSplines")
220 Вызывает UnregisterPropertySectionMappings()
223 Объявляет — FLevelEditorModule& LevelEditorModule = FModuleManager::LoadModuleChecked<FLevelEditorModule>("LevelEditor");
224 Записывает в GlobalUICommandList значение nullptr
230 Объявляет — ILandscapeModule& LandscapeModule = FModuleManager::GetModuleChecked<ILandscapeModule>("Landscape");
231 Если (LandscapeModule.GetLandscapeEditorServices() == this)
233   Вызывает LandscapeModule.SetLandscapeEditorServices(nullptr)
235 Вызывает LandscapeImageFileCache.Reset()
```

<a id="sym-1050831"></a>

## FLandscapeEditorModule::ConstructLandscapeViewportMenu

Source/Editor/LandscapeEditor/Private/LandscapeEditorModule.cpp, строка 238 · function

```
void FLandscapeEditorModule::ConstructLandscapeViewportMenu(UToolMenu * InMenu)
```

AST · строки 238–254

```
240 Объявляет — const FLandscapeEditorCommands& LandscapeActions = FLandscapeEditorCommands::Get();
241 Объявляет — FToolMenuSection& MenuSection = InMenu->AddSection("LandscapeVisualizers", LOCTEXT("LandscapeHeader", "Landscape Visualizers"));
242 Вызывает MenuSection.AddMenuEntryWithCommandList(LandscapeActions.ViewModeNormal, GlobalUICommandList, LOCTEXT("LandscapeViewModeNormal", "Normal"))
243 Вызывает MenuSection.AddMenuEntryWithCommandList(LandscapeActions.ViewModeLOD, GlobalUICommandList, LOCTEXT("LandscapeViewModeLOD", "LOD"))
244 Вызывает MenuSection.AddMenuEntryWithCommandList(LandscapeActions.ViewModeLayerDensity, GlobalUICommandList, LOCTEXT("LandscapeViewModeLayerDensity", "Layer Density"))
245 Вызывает MenuSection.AddMenuEntryWithCommandList(LandscapeActions.ViewModeLayerUsage, GlobalUICommandList, LOCTEXT("LandscapeViewModeLayerUsage", "Layer Usage"))
247 Если (GLevelEditorModeTools().IsModeActive(FBuiltinEditorModes::EM_Landscape))
249   Вызывает MenuSection.AddMenuEntryWithCommandList(LandscapeActions.ViewModeLayerDebug, GlobalUICommandList, LOCTEXT("LandscapeViewModeLayerDebug", "Layer Debug"))
250   Объявляет — FEdModeLandscape* LandscapeMode = (FEdModeLandscape*)GLevelEditorModeTools().GetActiveMode(FBuiltinEditorModes::EM_Landscape);
251   Вызывает MenuSection.AddMenuEntryWithCommandList(LandscapeActions.ViewModeLayerContribution, GlobalUICommandList, LOCTEXT("LandscapeViewModeLayerContribution", "Layer Contribution"))
253 Вызывает MenuSection.AddMenuEntryWithCommandList(LandscapeActions.ViewModeWireframeOnTop, GlobalUICommandList, LOCTEXT("LandscapeViewModeWireframeOnTop", "Wireframe on Top"))
```

<a id="sym-1050832"></a>

## FLandscapeEditorModule::ChangeLandscapeViewMode

Source/Editor/LandscapeEditor/Private/LandscapeEditorModule.cpp, строка 256 · function

```
void FLandscapeEditorModule::ChangeLandscapeViewMode(ELandscapeViewMode::Type ViewMode)
```

AST · строки 256–267

```
258 Если (ViewMode != GLandscapeViewMode)
260   Записывает в GLandscapeViewMode значение ViewMode
262   Если (GEditor)
264     Вызывает GEditor->RedrawAllViewports(/*bInvalidateHitProxies =*/false)
```

<a id="sym-1050833"></a>

## FLandscapeEditorModule::IsLandscapeViewModeSelected

Source/Editor/LandscapeEditor/Private/LandscapeEditorModule.cpp, строка 269 · function

```
bool FLandscapeEditorModule::IsLandscapeViewModeSelected(ELandscapeViewMode::Type ViewMode)
```

Результат определяет оператор == для левого операнда GLandscapeViewMode и правого операнда ViewMode.

AST · строки 269–272

```
271 Возвращает GLandscapeViewMode == ViewMode
```

<a id="sym-1050834"></a>

## FLandscapeEditorModule::RegisterHeightmapFileFormat

Source/Editor/LandscapeEditor/Private/LandscapeEditorModule.cpp, строка 277 · function

```
void FLandscapeEditorModule::RegisterHeightmapFileFormat(TSharedRef<ILandscapeHeightmapFileFormat> FileFormat)
```

AST · строки 277–282

```
279 Вызывает HeightmapFormats.Emplace(FileFormat)
280 Вызывает HeightmapImportDialogTypeString.Reset()
281 Вызывает HeightmapExportDialogTypeString.Reset()
```

<a id="sym-1050835"></a>

## FLandscapeEditorModule::RegisterWeightmapFileFormat

Source/Editor/LandscapeEditor/Private/LandscapeEditorModule.cpp, строка 284 · function

```
void FLandscapeEditorModule::RegisterWeightmapFileFormat(TSharedRef<ILandscapeWeightmapFileFormat> FileFormat)
```

AST · строки 284–289

```
286 Вызывает WeightmapFormats.Emplace(FileFormat)
287 Вызывает WeightmapImportDialogTypeString.Reset()
288 Вызывает WeightmapExportDialogTypeString.Reset()
```

<a id="sym-1050836"></a>

## FLandscapeEditorModule::UnregisterHeightmapFileFormat

Source/Editor/LandscapeEditor/Private/LandscapeEditorModule.cpp, строка 291 · function

```
void FLandscapeEditorModule::UnregisterHeightmapFileFormat(TSharedRef<ILandscapeHeightmapFileFormat> FileFormat)
```

AST · строки 291–304

```
293 Объявляет — int32 Index = HeightmapFormats.IndexOfByPredicate( [FileFormat](const FRegisteredLandscapeHeightmapFileFormat& RegisteredFileFormat) { return RegisteredFileFormat.FileFormat == FileFormat; });
298 Если (Index != INDEX_NONE)
300   Вызывает HeightmapFormats.RemoveAt(Index)
301   Вызывает HeightmapImportDialogTypeString.Reset()
302   Вызывает HeightmapExportDialogTypeString.Reset()
```

<a id="sym-1050837"></a>

## FLandscapeEditorModule::UnregisterHeightmapFileFormat::__anonb6d443af0102

Source/Editor/LandscapeEditor/Private/LandscapeEditorModule.cpp, строка 295 · function

```
FLandscapeEditorModule::UnregisterHeightmapFileFormat::__anonb6d443af0102(const FRegisteredLandscapeHeightmapFileFormat& RegisteredFileFormat)
```

Лямбда AST · строки 295–297

```
294 Захват лямбды — [FileFormat]
296 Возвращает RegisteredFileFormat.FileFormat == FileFormat
```

<a id="sym-1050838"></a>

## FLandscapeEditorModule::UnregisterWeightmapFileFormat

Source/Editor/LandscapeEditor/Private/LandscapeEditorModule.cpp, строка 306 · function

```
void FLandscapeEditorModule::UnregisterWeightmapFileFormat(TSharedRef<ILandscapeWeightmapFileFormat> FileFormat)
```

AST · строки 306–319

```
308 Объявляет — int32 Index = WeightmapFormats.IndexOfByPredicate( [FileFormat](const FRegisteredLandscapeWeightmapFileFormat& RegisteredFileFormat) { return RegisteredFileFormat.FileFormat == FileFormat; });
313 Если (Index != INDEX_NONE)
315   Вызывает WeightmapFormats.RemoveAt(Index)
316   Вызывает WeightmapImportDialogTypeString.Reset()
317   Вызывает WeightmapExportDialogTypeString.Reset()
```

<a id="sym-1050839"></a>

## FLandscapeEditorModule::UnregisterWeightmapFileFormat::__anonb6d443af0202

Source/Editor/LandscapeEditor/Private/LandscapeEditorModule.cpp, строка 310 · function

```
FLandscapeEditorModule::UnregisterWeightmapFileFormat::__anonb6d443af0202(const FRegisteredLandscapeWeightmapFileFormat& RegisteredFileFormat)
```

Лямбда AST · строки 310–312

```
309 Захват лямбды — [FileFormat]
311 Возвращает RegisteredFileFormat.FileFormat == FileFormat
```

<a id="sym-1050840"></a>

## FLandscapeEditorModule::RegisterCustomEditLayerClassLayout

Source/Editor/LandscapeEditor/Private/LandscapeEditorModule.cpp, строка 321 · function

```
void FLandscapeEditorModule::RegisterCustomEditLayerClassLayout(FName ClassName,FOnGetLandscapeEditLayerCustomizationInstance EditLayerLayoutDelegate)
```

AST · строки 321–330

```
323 Если (ClassName != NAME_None)
325   Объявляет — FOnGetLandscapeEditLayerCustomizationInstance Callback;
326   Записывает в Callback значение EditLayerLayoutDelegate
328   Вызывает ClassNameToEditLayerCustomizationMap.Add(ClassName, Callback)
```

<a id="sym-1050841"></a>

## FLandscapeEditorModule::UnregisterCustomEditLayerClassLayout

Source/Editor/LandscapeEditor/Private/LandscapeEditorModule.cpp, строка 332 · function

```
void FLandscapeEditorModule::UnregisterCustomEditLayerClassLayout(FName ClassName)
```

AST · строки 332–338

```
334 Если (ClassName.IsValid() && (ClassName != NAME_None))
336   Вызывает ClassNameToEditLayerCustomizationMap.Remove(ClassName)
```

<a id="sym-1050842"></a>

## FLandscapeEditorModule::QueryCustomEditLayerLayoutRecursive

Source/Editor/LandscapeEditor/Private/LandscapeEditorModule.cpp, строка 340 · function

```
TArray<TSharedRef<IEditLayerCustomization>> FLandscapeEditorModule::QueryCustomEditLayerLayoutRecursive(UStruct * InClass)
```

AST · строки 340–370

```
342 Объявляет — TArray<TSharedRef<IEditLayerCustomization>> EditLayerCustomizationClassInstances;
343 Если (InClass == nullptr)
345   Возвращает EditLayerCustomizationClassInstances
348 Объявляет — TSet<UStruct*> ClassesToQuery;
351 Вызывает ClassesToQuery.Add(InClass)
353 Объявляет — UStruct* ParentStruct = InClass->GetSuperStruct();
354 Цикл с условием — while (ParentStruct && ParentStruct->IsA(UClass::StaticClass()) && !ClassesToQuery.Contains(ParentStruct))
356   Вызывает ClassesToQuery.Add(ParentStruct)
357   Записывает в ParentStruct значение ParentStruct->GetSuperStruct()
361 Цикл — for (auto ParentIt = ClassesToQuery.CreateConstIterator(); ParentIt; ++ParentIt)
363   Если (TSharedPtr<IEditLayerCustomization> CustomizationInstance = QueryCustomEditLayerLayoutForClass(*ParentIt))
365     Вызывает EditLayerCustomizationClassInstances.Add(CustomizationInstance.ToSharedRef())
369 Возвращает EditLayerCustomizationClassInstances
```

<a id="sym-1050843"></a>

## FLandscapeEditorModule::QueryCustomEditLayerLayoutForClass

Source/Editor/LandscapeEditor/Private/LandscapeEditorModule.cpp, строка 372 · function

```
TSharedPtr<IEditLayerCustomization> FLandscapeEditorModule::QueryCustomEditLayerLayoutForClass(UStruct * InClass)
```

AST · строки 372–386

```
374 Объявляет — const FOnGetLandscapeEditLayerCustomizationInstance* CustomizationDelegate = ClassNameToEditLayerCustomizationMap.Find(InClass->GetFName());
376 Если (CustomizationDelegate && CustomizationDelegate->IsBound())
379   Объявляет — TSharedPtr<IEditLayerCustomization> CustomizationInstance = CustomizationDelegate->Execute();
382   Возвращает CustomizationInstance
385 Возвращает nullptr
```

<a id="sym-1050844"></a>

## FLandscapeEditorModule::ApplyEditLayerContextMenuCustomizations

Source/Editor/LandscapeEditor/Private/LandscapeEditorModule.cpp, строка 388 · function

```
void FLandscapeEditorModule::ApplyEditLayerContextMenuCustomizations(ULandscapeEditLayerBase * InEditLayer,const TArray<TSharedRef<IEditLayerCustomization>> & InCustomizations,FEditLayerCategoryToEntryMap & OutContextMenuEntryMap)
```

AST · строки 388–399

```
390 Если (InEditLayer == nullptr || InCustomizations.IsEmpty())
392   Завершает вызов без значения
395 Перебор — for (TSharedRef<IEditLayerCustomization> CustomizationInstance : InCustomizations)
397   Вызывает CustomizationInstance->CustomizeContextMenu(InEditLayer, OutContextMenuEntryMap)
```

<a id="sym-1050845"></a>

## FLandscapeEditorModule::GetHeightmapImportDialogTypeString

Source/Editor/LandscapeEditor/Private/LandscapeEditorModule.cpp, строка 401 · prototype

```
const TCHAR * FLandscapeEditorModule::GetHeightmapImportDialogTypeString() const
```

[Разбор связанной реализации](symbols-1051.md#sym-1050865)

<a id="sym-1050846"></a>

## FLandscapeEditorModule::GetWeightmapImportDialogTypeString

Source/Editor/LandscapeEditor/Private/LandscapeEditorModule.cpp, строка 402 · prototype

```
const TCHAR * FLandscapeEditorModule::GetWeightmapImportDialogTypeString() const
```

[Разбор связанной реализации](symbols-1051.md#sym-1050866)

<a id="sym-1050847"></a>

## FLandscapeEditorModule::GetHeightmapExportDialogTypeString

Source/Editor/LandscapeEditor/Private/LandscapeEditorModule.cpp, строка 404 · prototype

```
const TCHAR * FLandscapeEditorModule::GetHeightmapExportDialogTypeString() const
```

[Разбор связанной реализации](symbols-1051.md#sym-1050867)

<a id="sym-1050848"></a>

## FLandscapeEditorModule::GetWeightmapExportDialogTypeString

Source/Editor/LandscapeEditor/Private/LandscapeEditorModule.cpp, строка 405 · prototype

```
const TCHAR * FLandscapeEditorModule::GetWeightmapExportDialogTypeString() const
```

[Разбор связанной реализации](symbols-1051.md#sym-1050868)

<a id="sym-1050849"></a>

## FLandscapeEditorModule::GetHeightmapFormatByExtension

Source/Editor/LandscapeEditor/Private/LandscapeEditorModule.cpp, строка 407 · prototype

```
const ILandscapeHeightmapFileFormat * FLandscapeEditorModule::GetHeightmapFormatByExtension(const TCHAR * Extension) const
```

[Разбор связанной реализации](symbols-1051.md#sym-1050869)

<a id="sym-1050850"></a>

## FLandscapeEditorModule::GetWeightmapFormatByExtension

Source/Editor/LandscapeEditor/Private/LandscapeEditorModule.cpp, строка 408 · prototype

```
const ILandscapeWeightmapFileFormat * FLandscapeEditorModule::GetWeightmapFormatByExtension(const TCHAR * Extension) const
```

[Разбор связанной реализации](symbols-1051.md#sym-1050871)

<a id="sym-1050851"></a>

## FLandscapeEditorModule::GetLandscapeLevelViewportCommandList

Source/Editor/LandscapeEditor/Private/LandscapeEditorModule.cpp, строка 410 · prototype

```
TSharedPtr<FUICommandList> FLandscapeEditorModule::GetLandscapeLevelViewportCommandList() const
```

[Разбор связанной реализации](symbols-1051.md#sym-1050873)

<a id="sym-1050852"></a>

## FLandscapeEditorModule::GetImageFileCache

Source/Editor/LandscapeEditor/Private/LandscapeEditorModule.cpp, строка 412 · prototype

```
FLandscapeImageFileCache & FLandscapeEditorModule::GetImageFileCache() const
```

[Разбор связанной реализации](symbols-1051.md#sym-1050874)

<a id="sym-1050853"></a>

## FLandscapeEditorModule::GetOrCreateEditLayer

Source/Editor/LandscapeEditor/Private/LandscapeEditorModule.cpp, строка 417 · prototype

```
int32 FLandscapeEditorModule::GetOrCreateEditLayer(FName InEditLayerName,ALandscape * InTargetLandscape,const TSubclassOf<ULandscapeEditLayerBase> & InEditLayerClass)
```

[Разбор связанной реализации](symbols-1051.md#sym-1050875)

Комментарий исходника

```
ILandscapeEditorServices implementation
```

<a id="sym-1050854"></a>

## FLandscapeEditorModule::RefreshDetailPanel

Source/Editor/LandscapeEditor/Private/LandscapeEditorModule.cpp, строка 418 · prototype

```
void FLandscapeEditorModule::RefreshDetailPanel()
```

[Разбор связанной реализации](symbols-1051.md#sym-1050876)

<a id="sym-1050855"></a>

## FLandscapeEditorModule::RegenerateLayerThumbnails

Source/Editor/LandscapeEditor/Private/LandscapeEditorModule.cpp, строка 419 · prototype

```
void FLandscapeEditorModule::RegenerateLayerThumbnails()
```

[Разбор связанной реализации](symbols-1051.md#sym-1050877)

<a id="sym-1050856"></a>

## FLandscapeEditorModule::RegisterPropertySection

Source/Editor/LandscapeEditor/Private/LandscapeEditorModule.cpp, строка 422 · prototype

```
TSharedRef<FPropertySection> FLandscapeEditorModule::RegisterPropertySection(FPropertyEditorModule & PropertyModule,FName ClassName,FName SectionName,FText DisplayName)
```

[Разбор связанной реализации](symbols-1051.md#sym-1050862)

<a id="sym-1050857"></a>

## FLandscapeEditorModule::RegisterPropertySectionMappings

Source/Editor/LandscapeEditor/Private/LandscapeEditorModule.cpp, строка 423 · prototype

```
void FLandscapeEditorModule::RegisterPropertySectionMappings()
```

[Разбор связанной реализации](symbols-1051.md#sym-1050863)

<a id="sym-1050858"></a>

## FLandscapeEditorModule::UnregisterPropertySectionMappings

Source/Editor/LandscapeEditor/Private/LandscapeEditorModule.cpp, строка 424 · prototype

```
void FLandscapeEditorModule::UnregisterPropertySectionMappings()
```

[Разбор связанной реализации](symbols-1051.md#sym-1050864)

<a id="sym-1050859"></a>

## IMPLEMENT_MODULE

Source/Editor/LandscapeEditor/Private/LandscapeEditorModule.cpp, строка 443 · prototype

```
IMPLEMENT_MODULE(FLandscapeEditorModule,LandscapeEditor)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-1050860"></a>

## FRegisteredLandscapeHeightmapFileFormat::FRegisteredLandscapeHeightmapFileFormat

Source/Editor/LandscapeEditor/Private/LandscapeEditorModule.cpp, строка 445 · function

```
FRegisteredLandscapeHeightmapFileFormat::FRegisteredLandscapeHeightmapFileFormat(TSharedRef<ILandscapeHeightmapFileFormat> InFileFormat)
```

AST · строки 445–460

```
446 Инициализирует — : FileFormat(MoveTemp(InFileFormat)) , FileTypeInfo(FileFormat->GetInfo())
449 Объявляет — bool bJoin = false;
450 Перебор — for (const FString& Extension : FileTypeInfo.Extensions)
452   Если (bJoin)
454     Обновляет ConcatenatedFileExtensions операцией += с TEXT(';')
456   Обновляет ConcatenatedFileExtensions операцией += с TEXT('*')
457   Обновляет ConcatenatedFileExtensions операцией += с Extension
458   Записывает в bJoin значение true
```

<a id="sym-1050861"></a>

## FRegisteredLandscapeWeightmapFileFormat::FRegisteredLandscapeWeightmapFileFormat

Source/Editor/LandscapeEditor/Private/LandscapeEditorModule.cpp, строка 462 · function

```
FRegisteredLandscapeWeightmapFileFormat::FRegisteredLandscapeWeightmapFileFormat(TSharedRef<ILandscapeWeightmapFileFormat> InFileFormat)
```

AST · строки 462–477

```
463 Инициализирует — : FileFormat(MoveTemp(InFileFormat)) , FileTypeInfo(FileFormat->GetInfo())
466 Объявляет — bool bJoin = false;
467 Перебор — for (const FString& Extension : FileTypeInfo.Extensions)
469   Если (bJoin)
471     Обновляет ConcatenatedFileExtensions операцией += с TEXT(';')
473   Обновляет ConcatenatedFileExtensions операцией += с TEXT('*')
474   Обновляет ConcatenatedFileExtensions операцией += с Extension
475   Записывает в bJoin значение true
```

<a id="sym-1050862"></a>

## FLandscapeEditorModule::RegisterPropertySection

Source/Editor/LandscapeEditor/Private/LandscapeEditorModule.cpp, строка 479 · function

```
TSharedRef<FPropertySection> FLandscapeEditorModule::RegisterPropertySection(FPropertyEditorModule & PropertyModule,FName ClassName,FName SectionName,FText DisplayName)
```

AST · строки 479–485

```
481 Объявляет — TSharedRef<FPropertySection> PropertySection = PropertyModule.FindOrCreateSection(ClassName, SectionName, DisplayName);
482 Вызывает RegisteredPropertySections.Add(ClassName, SectionName)
484 Возвращает PropertySection
```

<a id="sym-1050863"></a>

## FLandscapeEditorModule::RegisterPropertySectionMappings

Source/Editor/LandscapeEditor/Private/LandscapeEditorModule.cpp, строка 487 · function

```
void FLandscapeEditorModule::RegisterPropertySectionMappings()
```

AST · строки 487–523

```
489 Объявляет — const FName PropertyEditorModuleName("PropertyEditor");
490 Объявляет — FPropertyEditorModule& PropertyModule = FModuleManager::GetModuleChecked<FPropertyEditorModule>(PropertyEditorModuleName);
494 Объявляет — TSharedRef<FPropertySection> Section = RegisterPropertySection(PropertyModule, "LandscapeSplineSegment", "Physics", LOCTEXT("Physics", "Physics"));
495 Вызывает Section->AddCategory("Collision")
496 Вызывает Section->AddCategory("Physics")
501 Объявляет — TSharedRef<FPropertySection> Section = RegisterPropertySection(PropertyModule, "LandscapeSplineSegment", "Rendering", LOCTEXT("Rendering", "Rendering"));
502 Вызывает Section->AddCategory("VirtualTexture")
503 Вызывает Section->AddCategory("Mesh")
504 Вызывает Section->AddCategory("LandscapeSplineMeshes")
505 Вызывает Section->AddCategory("LandscapeSplineMeshEntry")
506 Вызывает Section->AddCategory("Rendering")
511 Объявляет — TSharedRef<FPropertySection> Section = RegisterPropertySection(PropertyModule, "LandscapeSplineControlPoint", "Physics", LOCTEXT("Physics", "Physics"));
512 Вызывает Section->AddCategory("Collision")
513 Вызывает Section->AddCategory("Physics")
518 Объявляет — TSharedRef<FPropertySection> Section = RegisterPropertySection(PropertyModule, "LandscapeSplineControlPoint", "Rendering", LOCTEXT("Rendering", "Rendering"));
519 Вызывает Section->AddCategory("VirtualTexture")
520 Вызывает Section->AddCategory("Mesh")
521 Вызывает Section->AddCategory("Rendering")
```

<a id="sym-1050864"></a>

## FLandscapeEditorModule::UnregisterPropertySectionMappings

Source/Editor/LandscapeEditor/Private/LandscapeEditorModule.cpp, строка 525 · function

```
void FLandscapeEditorModule::UnregisterPropertySectionMappings()
```

AST · строки 525–542

```
527 Объявляет — const FName PropertyEditorModuleName("PropertyEditor");
528 Объявляет — FPropertyEditorModule* PropertyModule = FModuleManager::GetModulePtr<FPropertyEditorModule>(PropertyEditorModuleName);
530 Если (!PropertyModule)
532   Завершает вызов без значения
535 Цикл — for (TMultiMap<FName, FName>::TIterator PropertySectionIterator = RegisteredPropertySections.CreateIterator(); PropertySectionIterator; ++PropertySectionIterator)
537   Вызывает PropertyModule->RemoveSection(PropertySectionIterator->Key, PropertySectionIterator->Value)
538   Вызывает PropertySectionIterator.RemoveCurrent()
541 Вызывает check(RegisteredPropertySections.IsEmpty())
```

<a id="sym-1050865"></a>

## FLandscapeEditorModule::GetHeightmapImportDialogTypeString

Source/Editor/LandscapeEditor/Private/LandscapeEditorModule.cpp, строка 544 · function

```
const TCHAR * FLandscapeEditorModule::GetHeightmapImportDialogTypeString() const
```

AST · строки 544–571

```
546 Если (HeightmapImportDialogTypeString.IsEmpty())
548   Записывает в HeightmapImportDialogTypeString значение TEXT("All Heightmap files|")
549   Объявляет — bool bJoin = false;
550   Перебор — for (const FRegisteredLandscapeHeightmapFileFormat& HeightmapFormat : HeightmapFormats)
552     Если (bJoin)
554       Обновляет HeightmapImportDialogTypeString операцией += с TEXT(';')
556     Обновляет HeightmapImportDialogTypeString операцией += с HeightmapFormat.ConcatenatedFileExtensions
557     Записывает в bJoin значение true
559   Обновляет HeightmapImportDialogTypeString операцией += с TEXT('|')
560   Перебор — for (const FRegisteredLandscapeHeightmapFileFormat& HeightmapFormat : HeightmapFormats)
562     Обновляет HeightmapImportDialogTypeString операцией += с HeightmapFormat.FileTypeInfo.Description.ToString()
563     Обновляет HeightmapImportDialogTypeString операцией += с TEXT('|')
564     Обновляет HeightmapImportDialogTypeString операцией += с HeightmapFormat.ConcatenatedFileExtensions
565     Обновляет HeightmapImportDialogTypeString операцией += с TEXT('|')
567   Обновляет HeightmapImportDialogTypeString операцией += с TEXT("All Files (*.*)|*.*")
570 Возвращает *HeightmapImportDialogTypeString
```

<a id="sym-1050866"></a>

## FLandscapeEditorModule::GetWeightmapImportDialogTypeString

Source/Editor/LandscapeEditor/Private/LandscapeEditorModule.cpp, строка 573 · function

```
const TCHAR * FLandscapeEditorModule::GetWeightmapImportDialogTypeString() const
```

AST · строки 573–600

```
575 Если (WeightmapImportDialogTypeString.IsEmpty())
577   Записывает в WeightmapImportDialogTypeString значение TEXT("All Layer files|")
578   Объявляет — bool bJoin = false;
579   Перебор — for (const FRegisteredLandscapeWeightmapFileFormat& WeightmapFormat : WeightmapFormats)
581     Если (bJoin)
583       Обновляет WeightmapImportDialogTypeString операцией += с TEXT(';')
585     Обновляет WeightmapImportDialogTypeString операцией += с WeightmapFormat.ConcatenatedFileExtensions
586     Записывает в bJoin значение true
588   Обновляет WeightmapImportDialogTypeString операцией += с TEXT('|')
589   Перебор — for (const FRegisteredLandscapeWeightmapFileFormat& WeightmapFormat : WeightmapFormats)
591     Обновляет WeightmapImportDialogTypeString операцией += с WeightmapFormat.FileTypeInfo.Description.ToString()
592     Обновляет WeightmapImportDialogTypeString операцией += с TEXT('|')
593     Обновляет WeightmapImportDialogTypeString операцией += с WeightmapFormat.ConcatenatedFileExtensions
594     Обновляет WeightmapImportDialogTypeString операцией += с TEXT('|')
596   Обновляет WeightmapImportDialogTypeString операцией += с TEXT("All Files (*.*)|*.*")
599 Возвращает *WeightmapImportDialogTypeString
```

<a id="sym-1050867"></a>

## FLandscapeEditorModule::GetHeightmapExportDialogTypeString

Source/Editor/LandscapeEditor/Private/LandscapeEditorModule.cpp, строка 602 · function

```
const TCHAR * FLandscapeEditorModule::GetHeightmapExportDialogTypeString() const
```

AST · строки 602–623

```
604 Если (HeightmapExportDialogTypeString.IsEmpty())
606   Записывает в HeightmapExportDialogTypeString значение TEXT("")
608   Перебор — for (const FRegisteredLandscapeHeightmapFileFormat& HeightmapFormat : HeightmapFormats)
610     Если (!HeightmapFormat.FileTypeInfo.bSupportsExport)
612       Переходит к следующей итерации — continue;
614     Обновляет HeightmapExportDialogTypeString операцией += с HeightmapFormat.FileTypeInfo.Description.ToString()
615     Обновляет HeightmapExportDialogTypeString операцией += с TEXT('|')
616     Обновляет HeightmapExportDialogTypeString операцией += с HeightmapFormat.ConcatenatedFileExtensions
617     Обновляет HeightmapExportDialogTypeString операцией += с TEXT('|')
619   Обновляет HeightmapExportDialogTypeString операцией += с TEXT("All Files (*.*)|*.*")
622 Возвращает *HeightmapExportDialogTypeString
```

<a id="sym-1050868"></a>

## FLandscapeEditorModule::GetWeightmapExportDialogTypeString

Source/Editor/LandscapeEditor/Private/LandscapeEditorModule.cpp, строка 625 · function

```
const TCHAR * FLandscapeEditorModule::GetWeightmapExportDialogTypeString() const
```

AST · строки 625–645

```
627 Если (WeightmapExportDialogTypeString.IsEmpty())
629   Записывает в WeightmapExportDialogTypeString значение TEXT("")
630   Перебор — for (const FRegisteredLandscapeWeightmapFileFormat& WeightmapFormat : WeightmapFormats)
632     Если (!WeightmapFormat.FileTypeInfo.bSupportsExport)
634       Переходит к следующей итерации — continue;
636     Обновляет WeightmapExportDialogTypeString операцией += с WeightmapFormat.FileTypeInfo.Description.ToString()
637     Обновляет WeightmapExportDialogTypeString операцией += с TEXT('|')
638     Обновляет WeightmapExportDialogTypeString операцией += с WeightmapFormat.ConcatenatedFileExtensions
639     Обновляет WeightmapExportDialogTypeString операцией += с TEXT('|')
641   Обновляет WeightmapExportDialogTypeString операцией += с TEXT("All Files (*.*)|*.*")
644 Возвращает *WeightmapExportDialogTypeString
```

<a id="sym-1050869"></a>

## FLandscapeEditorModule::GetHeightmapFormatByExtension

Source/Editor/LandscapeEditor/Private/LandscapeEditorModule.cpp, строка 647 · function

```
const ILandscapeHeightmapFileFormat * FLandscapeEditorModule::GetHeightmapFormatByExtension(const TCHAR * Extension) const
```

AST · строки 647–656

```
649 Объявляет — auto* FoundFormat = HeightmapFormats.FindByPredicate( [Extension](const FRegisteredLandscapeHeightmapFileFormat& HeightmapFormat) { return HeightmapFormat.FileTypeInfo.Extensions.Contains(Extension); });
655 Возвращает FoundFormat ? &FoundFormat->FileFormat.Get() : nullptr
```

<a id="sym-1050870"></a>

## FLandscapeEditorModule::GetHeightmapFormatByExtension::__anonb6d443af0302

Source/Editor/LandscapeEditor/Private/LandscapeEditorModule.cpp, строка 651 · function

```
FLandscapeEditorModule::GetHeightmapFormatByExtension::__anonb6d443af0302(const FRegisteredLandscapeHeightmapFileFormat& HeightmapFormat)
```

Лямбда AST · строки 651–653

```
650 Захват лямбды — [Extension]
652 Возвращает HeightmapFormat.FileTypeInfo.Extensions.Contains(Extension)
```

<a id="sym-1050871"></a>

## FLandscapeEditorModule::GetWeightmapFormatByExtension

Source/Editor/LandscapeEditor/Private/LandscapeEditorModule.cpp, строка 658 · function

```
const ILandscapeWeightmapFileFormat * FLandscapeEditorModule::GetWeightmapFormatByExtension(const TCHAR * Extension) const
```

AST · строки 658–667

```
660 Объявляет — auto* FoundFormat = WeightmapFormats.FindByPredicate( [Extension](const FRegisteredLandscapeWeightmapFileFormat& WeightmapFormat) { return WeightmapFormat.FileTypeInfo.Extensions.Contains(Extension); });
666 Возвращает FoundFormat ? &FoundFormat->FileFormat.Get() : nullptr
```

<a id="sym-1050872"></a>

## FLandscapeEditorModule::GetWeightmapFormatByExtension::__anonb6d443af0402

Source/Editor/LandscapeEditor/Private/LandscapeEditorModule.cpp, строка 662 · function

```
FLandscapeEditorModule::GetWeightmapFormatByExtension::__anonb6d443af0402(const FRegisteredLandscapeWeightmapFileFormat& WeightmapFormat)
```

Лямбда AST · строки 662–664

```
661 Захват лямбды — [Extension]
663 Возвращает WeightmapFormat.FileTypeInfo.Extensions.Contains(Extension)
```

<a id="sym-1050873"></a>

## FLandscapeEditorModule::GetLandscapeLevelViewportCommandList

Source/Editor/LandscapeEditor/Private/LandscapeEditorModule.cpp, строка 669 · function

```
TSharedPtr<FUICommandList> FLandscapeEditorModule::GetLandscapeLevelViewportCommandList() const
```

AST · строки 669–672

```
671 Возвращает GlobalUICommandList
```

<a id="sym-1050874"></a>

## FLandscapeEditorModule::GetImageFileCache

Source/Editor/LandscapeEditor/Private/LandscapeEditorModule.cpp, строка 674 · function

```
FLandscapeImageFileCache & FLandscapeEditorModule::GetImageFileCache() const
```

Границы Ctags · строки 674–678

```
676 Вызывает check(LandscapeImageFileCache != nullptr)
677 Возвращает *LandscapeImageFileCache
```

<a id="sym-1050875"></a>

## FLandscapeEditorModule::GetOrCreateEditLayer

Source/Editor/LandscapeEditor/Private/LandscapeEditorModule.cpp, строка 680 · function

```
int32 FLandscapeEditorModule::GetOrCreateEditLayer(FName InEditLayerName,ALandscape * InTargetLandscape,const TSubclassOf<ULandscapeEditLayerBase> & InEditLayerClass)
```

AST · строки 680–700

```
683 Объявляет — int32 ExistingLayerIndex = InTargetLandscape->GetLayerIndex(InEditLayerName);
684 Если (ExistingLayerIndex == INDEX_NONE)
686   Записывает в ExistingLayerIndex значение InTargetLandscape->CreateLayer(InEditLayerName, InEditLayerClass)
688   Объявляет — const ULandscapeSettings* Settings = GetDefault<ULandscapeSettings>();
689   Если (Settings && Settings->bShowDialogForAutomaticLayerCreation)
691     Объявляет — TSharedPtr<SLandscapeLayerListDialog> Dialog = SNew(SLandscapeLayerListDialog, InTargetLandscape);
692     Вызывает Dialog->ShowModal()
693     Записывает в ExistingLayerIndex значение Dialog->GetInsertedLayerIndex()
697 Вызывает RefreshDetailPanel()
699 Возвращает ExistingLayerIndex
```

<a id="sym-1050876"></a>

## FLandscapeEditorModule::RefreshDetailPanel

Source/Editor/LandscapeEditor/Private/LandscapeEditorModule.cpp, строка 702 · function

```
void FLandscapeEditorModule::RefreshDetailPanel()
```

AST · строки 702–708

```
704 Если (FEdModeLandscape* LandscapeMode = (FEdModeLandscape*)GLevelEditorModeTools().GetActiveMode(FBuiltinEditorModes::EM_Landscape))
706   Вызывает LandscapeMode->RefreshDetailPanel()
```

<a id="sym-1050877"></a>

## FLandscapeEditorModule::RegenerateLayerThumbnails

Source/Editor/LandscapeEditor/Private/LandscapeEditorModule.cpp, строка 710 · function

```
void FLandscapeEditorModule::RegenerateLayerThumbnails()
```

AST · строки 710–716

```
712 Если (FEdModeLandscape* LandscapeMode = (FEdModeLandscape*)GLevelEditorModeTools().GetActiveMode(FBuiltinEditorModes::EM_Landscape))
714   Вызывает LandscapeMode->RegenerateLayerThumbnails()
```

<a id="sym-1050878"></a>

## ULandscapeEditorObject::ULandscapeEditorObject

Source/Editor/LandscapeEditor/Private/LandscapeEditorObject.cpp, строка 36 · function

```
ULandscapeEditorObject::ULandscapeEditorObject(const FObjectInitializer & ObjectInitializer)
```

AST · строки 36–148

```
37 Инициализирует — : Super(ObjectInitializer) // Tool Settings: , ToolStrength(0.3f) , PaintToolStrength(0.3f) , bUseWeightTargetValue(false) , WeightTargetValue(1.0f) , MaximumValueRadius(10000.0f) , bCombinedLayersOperation(true) , FlattenMode(ELandscapeToolFlattenMode::Both) , bUseSlopeFlatten(false) , bPickValuePerApply(false) , bUseFlattenTarget(false) , FlattenTarget(0) , bShowFlattenTargetPreview(true) , TerraceInterval(1.0f) , TerraceSmooth(0.0001f) , RampWidth(2000) , RampSideFalloff(0.4f) , SmoothFilterKernelSize(4) , bDetailSmooth(false) , DetailScale(0.3f) , ErodeThresh(64) , ErodeSurfaceThickness(256) , ErodeIterationNum(28) , ErosionNoiseMode(ELandscapeToolErosionMode::Lower) , ErosionNoiseScale(60.0f) , bErosionUseLayerHardness(false) , RainAmount(128) , SedimentCapacity(0.3f) , HErodeIterationNum(75) , RainDistMode(ELandscapeToolHydroErosionMode::Both) , RainDistScale(60.0f) , bHErosionDetailSmooth(true) , HErosionDetailScale(0.01f) , NoiseMode(ELandscapeToolNoiseMode::Both) , NoiseScale(128.0f) , bUseSelectedRegion(true) , bUseNegativeMask(true) , PasteMode(ELandscapeToolPasteMode::Both) , bApplyToAllTargets(true) , SnapMode(ELandscapeGizmoSnapType::None) , bSmoothGizmoBrush(true) , MirrorPoint(FVector::ZeroVector) , MirrorOp(ELandscapeMirrorOperation::MinusXToPlusX) , ResizeLandscape_QuadsPerSection(0) , ResizeLandscape_SectionsPerComponent(0) , ResizeLandscape_ComponentCount(0, 0) , ResizeLandscape_ConvertMode(ELandscapeConvertMode::Expand) , NewLandscape_Material(nullptr) , NewLandscape_QuadsPerSection(63) , NewLandscape_SectionsPerComponent(1) , NewLandscape_ComponentCount(8, 8) , NewLandscape_Location(NewLandscape_DefaultLocation) , NewLandscape_Rotation(NewLandscape_DefaultRotation) , NewLandscape_Scale(NewLandscape_DefaultScale) , ImportLandscape_Width(0) , ImportLandscape_Height(0) , ImportLandscape_AlphamapType(ELandscapeImportAlphamapType::Additive) // Brush Settings: , BrushRadius(2048.0f) , PaintBrushRadius(2048.0f) , BrushFalloff(0.5f) , PaintBrushFalloff(0.5f) , bUseClayBrush(false) , bApplyWithoutMovingSculpt(true) , bApplyWithoutMovingPaint(false) , AlphaBrushScale(0.5f) , bAlphaBrushAutoRotate(true) , AlphaBrushRotation(0.0f) , AlphaBrushPanU(0.5f) , AlphaBrushPanV(0.5f) , bUseWorldSpacePatternBrush(false) , WorldSpacePatternBrushSettings(FVector2D::ZeroVector, 0.0f, false, 3200) , AlphaTexture(nullptr) , AlphaTextureChannel(ELandscapeTextureColorChannel::Red) , AlphaTextureSizeX(1) , AlphaTextureSizeY(1) , BrushComponentSize(1) , TargetDisplayOrder(ELandscapeLayerDisplayMode::Default) , bTargetDisplayOrdersAscending(true) , ShowUnusedLayers(true)
136 Операция — struct FConstructorStatics { ConstructorHelpers::FObjectFinder<UTexture2D> AlphaTexture; FConstructorStatics() : AlphaTexture(TEXT("/Engine/EditorLandscapeResources/DefaultAlphaTexture")) { } }
145 Объявляет — static FConstructorStatics ConstructorStatics;
147 Вызывает SetAlphaTexture(ConstructorStatics.AlphaTexture.Object, AlphaTextureChannel)
```

<a id="sym-1050879"></a>

## ULandscapeEditorObject::ULandscapeEditorObject::FConstructorStatics::FConstructorStatics

Source/Editor/LandscapeEditor/Private/LandscapeEditorObject.cpp, строка 140 · function

```
ULandscapeEditorObject::ULandscapeEditorObject::FConstructorStatics::FConstructorStatics()
```

AST · строки 140–143

```
141 Инициализирует — : AlphaTexture(TEXT("/Engine/EditorLandscapeResources/DefaultAlphaTexture"))
142 Пустое тело функции.
```

<a id="sym-1050880"></a>

## ULandscapeEditorObject::PostEditChangeProperty

Source/Editor/LandscapeEditor/Private/LandscapeEditorObject.cpp, строка 150 · function

```
void ULandscapeEditorObject::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 150–209

```
152 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
154 Вызывает SetbUseSelectedRegion(bUseSelectedRegion)
155 Вызывает SetbUseNegativeMask(bUseNegativeMask)
156 Вызывает SetPasteMode(PasteMode)
157 Вызывает SetGizmoSnapMode(SnapMode)
159 Если (PropertyChangedEvent.MemberProperty == nullptr || PropertyChangedEvent.MemberProperty->GetFName() == GET_MEMBER_NAME_CHECKED(ULandscapeEditorObject, AlphaTexture) || PropertyChangedEvent.MemberProperty->GetFName() == GET_MEMBER_NAME_CHECKED(ULandscapeEditorObject, AlphaTextureChannel))
163   Вызывает SetAlphaTexture(AlphaTexture, AlphaTextureChannel)
167 Если (PropertyChangedEvent.MemberProperty == nullptr || PropertyChangedEvent.MemberProperty->GetFName() == GET_MEMBER_NAME_CHECKED(ULandscapeEditorObject, NewLandscape_QuadsPerSection) || PropertyChangedEvent.MemberProperty->GetFName() == GET_MEMBER_NAME_CHECKED(ULandscapeEditorObject, NewLandscape_SectionsPerComponent) || PropertyChangedEvent.MemberProperty->GetFName() == GET_MEMBER_NAME_CHECKED(ULandscapeEditorObject, NewLandscape_ComponentCount))
173   Если (ParentMode && !ParentMode->IsGridBased())
175     Вызывает NewLandscape_ClampSize()
179 Если (PropertyChangedEvent.MemberProperty == nullptr || PropertyChangedEvent.MemberProperty->GetFName() == GET_MEMBER_NAME_CHECKED(ULandscapeEditorObject, ResizeLandscape_QuadsPerSection) || PropertyChangedEvent.MemberProperty->GetFName() == GET_MEMBER_NAME_CHECKED(ULandscapeEditorObject, ResizeLandscape_SectionsPerComponent) || PropertyChangedEvent.MemberProperty->GetFName() == GET_MEMBER_NAME_CHECKED(ULandscapeEditorObject, ResizeLandscape_ConvertMode))
184   Вызывает UpdateComponentCount()
187 Если (PropertyChangedEvent.MemberProperty == nullptr || PropertyChangedEvent.MemberProperty->GetFName() == GET_MEMBER_NAME_CHECKED(ULandscapeEditorObject, NewLandscape_Material) || PropertyChangedEvent.MemberProperty->GetFName() == GET_MEMBER_NAME_CHECKED(ULandscapeEditorObject, ImportLandscape_HeightmapFilename) || PropertyChangedEvent.MemberProperty->GetFName() == GET_MEMBER_NAME_CHECKED(ULandscapeEditorObject, ImportLandscape_Layers))
193   Объявляет — const bool bRefreshFromTarget = ParentMode && ParentMode->CurrentTool && ParentMode->CurrentTool->GetToolName() == FName(TEXT("ImportExport"));
194   Вызывает RefreshImportLayersList(bRefreshFromTarget)
197 Если (PropertyChangedEvent.MemberProperty == nullptr || PropertyChangedEvent.MemberProperty->GetFName() == GET_MEMBER_NAME_CHECKED(ULandscapeEditorObject, PaintingRestriction))
200   Вызывает UpdateComponentLayerAllowList()
203 Если (PropertyChangedEvent.MemberProperty == nullptr || (PropertyChangedEvent.MemberProperty->GetFName() == GET_MEMBER_NAME_CHECKED(ULandscapeEditorObject, TargetDisplayOrder)) || (PropertyChangedEvent.MemberProperty->GetFName() == GET_MEMBER_NAME_CHECKED(ULandscapeEditorObject, bTargetDisplayOrdersAscending)))
207   Вызывает UpdateTargetLayerDisplayOrder()
```

<a id="sym-1050881"></a>

## UE::Landscape::Editor::Private::GetConfigEnum

Source/Editor/LandscapeEditor/Private/LandscapeEditorObject.cpp, строка 214 · function

```
EnumType UE::Landscape::Editor::Private::GetConfigEnum(const TCHAR * InSection,const TCHAR * InKey,const EnumType & InDefaultValue,const TOptional<EnumType> & InInvalidValue=TOptional<EnumType> ())
```

AST · строки 214–235

```
216 Объявляет — EnumType Result = InDefaultValue;
217 Объявляет — int32 ParsedValue = static_cast<int32>(Result);
218 Если (GConfig->GetInt(InSection, InKey, ParsedValue, GEditorPerProjectIni))
220   Объявляет — UEnum* Enum = StaticEnum<EnumType>();
221   Вызывает check(Enum != nullptr)
222   Если (Enum->IsValidEnumValue(ParsedValue) && (!InInvalidValue.IsSet() || (static_cast<int32>(*InInvalidValue) != ParsedValue)))
225     Записывает в Result значение static_cast<EnumType>(ParsedValue)
227   Иначе
229     Вызывает UE_LOGF(LogLandscapeTools, Error, "Invalid enum value read from config file for enum %ls : %i, defaulting to : %ls", *Enum->GetName(), ParsedValue, *Enum->GetDisplayNameTextByValue(static_cast<int64>(InDefaultValue)).ToString())
234 Возвращает Result
```

<a id="sym-1050882"></a>

## ULandscapeEditorObject::Load

Source/Editor/LandscapeEditor/Private/LandscapeEditorObject.cpp, строка 239 · function

```
void ULandscapeEditorObject::Load()
```

AST · строки 239–371

```
241 Объявляет — using namespace UE::Landscape::Editor::Private;
243 Вызывает GConfig->GetFloat(TEXT("LandscapeEdit"), *GET_MEMBER_NAME_CHECKED(ULandscapeEditorObject, ToolStrength).ToString(), ToolStrength, GEditorPerProjectIni)
244 Вызывает GConfig->GetFloat(TEXT("LandscapeEdit"), *GET_MEMBER_NAME_CHECKED(ULandscapeEditorObject, PaintToolStrength).ToString(), PaintToolStrength, GEditorPerProjectIni)
245 Вызывает GConfig->GetFloat(TEXT("LandscapeEdit"), *GET_MEMBER_NAME_CHECKED(ULandscapeEditorObject, WeightTargetValue).ToString(), WeightTargetValue, GEditorPerProjectIni)
246 Вызывает GConfig->GetBool(TEXT("LandscapeEdit"), *GET_MEMBER_NAME_CHECKED(ULandscapeEditorObject, bUseWeightTargetValue).ToString(), bUseWeightTargetValue, GEditorPerProjectIni)
247 Вызывает GConfig->GetFloat(TEXT("LandscapeEdit"), *GET_MEMBER_NAME_CHECKED(ULandscapeEditorObject, BrushRadius).ToString(), BrushRadius, GEditorPerProjectIni)
248 Вызывает GConfig->GetFloat(TEXT("LandscapeEdit"), *GET_MEMBER_NAME_CHECKED(ULandscapeEditorObject, PaintBrushRadius).ToString(), PaintBrushRadius, GEditorPerProjectIni)
249 Вызывает GConfig->GetInt(TEXT("LandscapeEdit"), *GET_MEMBER_NAME_CHECKED(ULandscapeEditorObject, BrushComponentSize).ToString(), BrushComponentSize, GEditorPerProjectIni)
250 Вызывает GConfig->GetFloat(TEXT("LandscapeEdit"), *GET_MEMBER_NAME_CHECKED(ULandscapeEditorObject, BrushFalloff).ToString(), BrushFalloff, GEditorPerProjectIni)
251 Вызывает GConfig->GetFloat(TEXT("LandscapeEdit"), *GET_MEMBER_NAME_CHECKED(ULandscapeEditorObject, PaintBrushFalloff).ToString(), PaintBrushFalloff, GEditorPerProjectIni)
252 Вызывает GConfig->GetString(TEXT("LandscapeEdit"), TEXT("TargetLayerAssetFilePath"), TargetLayerAssetFilePath.DirectoryPath.Path, GEditorPerProjectIni)
253 Вызывает GConfig->GetBool(TEXT("LandscapeEdit"), TEXT("bUseTargetLayerAssetFilePath"), TargetLayerAssetFilePath.bUseAssetDirectoryPath, GEditorPerProjectIni)
254 Вызывает GConfig->GetBool(TEXT("LandscapeEdit"), *GET_MEMBER_NAME_CHECKED(ULandscapeEditorObject, bUseClayBrush).ToString(), bUseClayBrush, GEditorPerProjectIni)
255 Вызывает GConfig->GetFloat(TEXT("LandscapeEdit"), *GET_MEMBER_NAME_CHECKED(ULandscapeEditorObject, AlphaBrushScale).ToString(), AlphaBrushScale, GEditorPerProjectIni)
256 Вызывает GConfig->GetBool(TEXT("LandscapeEdit"), *GET_MEMBER_NAME_CHECKED(ULandscapeEditorObject, bAlphaBrushAutoRotate).ToString(), bAlphaBrushAutoRotate, GEditorPerProjectIni)
257 Вызывает GConfig->GetFloat(TEXT("LandscapeEdit"), *GET_MEMBER_NAME_CHECKED(ULandscapeEditorObject, AlphaBrushRotation).ToString(), AlphaBrushRotation, GEditorPerProjectIni)
258 Вызывает GConfig->GetFloat(TEXT("LandscapeEdit"), *GET_MEMBER_NAME_CHECKED(ULandscapeEditorObject, AlphaBrushPanU).ToString(), AlphaBrushPanU, GEditorPerProjectIni)
259 Вызывает GConfig->GetFloat(TEXT("LandscapeEdit"), *GET_MEMBER_NAME_CHECKED(ULandscapeEditorObject, AlphaBrushPanV).ToString(), AlphaBrushPanV, GEditorPerProjectIni)
260 Вызывает GConfig->GetBool(TEXT("LandscapeEdit"), *GET_MEMBER_NAME_CHECKED(ULandscapeEditorObject, bUseWorldSpacePatternBrush).ToString(), bUseWorldSpacePatternBrush, GEditorPerProjectIni)
261 Вызывает GConfig->GetVector2D(TEXT("LandscapeEdit"), TEXT("WorldSpacePatternBrushSettings.Origin"), WorldSpacePatternBrushSettings.Origin, GEditorPerProjectIni)
262 Вызывает GConfig->GetBool(TEXT("LandscapeEdit"), TEXT("WorldSpacePatternBrushSettings.bCenterTextureOnOrigin"), WorldSpacePatternBrushSettings.bCenterTextureOnOrigin, GEditorPerProjectIni)
263 Вызывает GConfig->GetFloat(TEXT("LandscapeEdit"), TEXT("WorldSpacePatternBrushSettings.RepeatSize"), WorldSpacePatternBrushSettings.RepeatSize, GEditorPerProjectIni)
264 Записывает в AlphaTextureChannel значение GetConfigEnum(TEXT("LandscapeEdit"), *GET_MEMBER_NAME_CHECKED(ULandscapeEditorObject, AlphaTextureChannel).ToString(), /*InDefaultValue = */ELandscapeTextureColorChannel::Red)
265 Объявляет — FString AlphaTextureName = (AlphaTexture != nullptr) ? AlphaTexture->GetPathName() : FString();
266 Вызывает GConfig->GetString(TEXT("LandscapeEdit"), TEXT("AlphaTextureName"), AlphaTextureName, GEditorPerProjectIni)
267 Объявляет — UTexture2D* LoadedTexture = LoadObject<UTexture2D>(nullptr, *AlphaTextureName, nullptr, LOAD_NoWarn);
268 Если ((LoadedTexture == nullptr) && !AlphaTextureName.IsEmpty())
270   Вызывает UE_LOGF(LogLandscapeTools, Error, "Cannot load alpha texture (%ls)", *AlphaTextureName)
272 Вызывает SetAlphaTexture(LoadedTexture, AlphaTextureChannel)
274 Записывает в FlattenMode значение GetConfigEnum(TEXT("LandscapeEdit"), *GET_MEMBER_NAME_CHECKED(ULandscapeEditorObject, FlattenMode).ToString(), /*InDefaultValue = */ELandscapeToolFlattenMode::Both, /*InInvalidValue = */{ ELandscapeToolFlattenMode::Invalid })
275 Вызывает GConfig->GetBool(TEXT("LandscapeEdit"), *GET_MEMBER_NAME_CHECKED(ULandscapeEditorObject, bUseSlopeFlatten).ToString(), bUseSlopeFlatten, GEditorPerProjectIni)
276 Вызывает GConfig->GetBool(TEXT("LandscapeEdit"), *GET_MEMBER_NAME_CHECKED(ULandscapeEditorObject, bPickValuePerApply).ToString(), bPickValuePerApply, GEditorPerProjectIni)
277 Вызывает GConfig->GetBool(TEXT("LandscapeEdit"), *GET_MEMBER_NAME_CHECKED(ULandscapeEditorObject, bUseFlattenTarget).ToString(), bUseFlattenTarget, GEditorPerProjectIni)
278 Вызывает GConfig->GetFloat(TEXT("LandscapeEdit"), *GET_MEMBER_NAME_CHECKED(ULandscapeEditorObject, FlattenTarget).ToString(), FlattenTarget, GEditorPerProjectIni)
279 Вызывает GConfig->GetBool(TEXT("LandscapeEdit"), *GET_MEMBER_NAME_CHECKED(ULandscapeEditorObject, bShowFlattenTargetPreview).ToString(), bShowFlattenTargetPreview, GEditorPerProjectIni)
281 Вызывает GConfig->GetFloat(TEXT("LandscapeEdit"), *GET_MEMBER_NAME_CHECKED(ULandscapeEditorObject, TerraceSmooth).ToString(), TerraceSmooth, GEditorPerProjectIni)
282 Вызывает GConfig->GetFloat(TEXT("LandscapeEdit"), *GET_MEMBER_NAME_CHECKED(ULandscapeEditorObject, TerraceInterval).ToString(), TerraceInterval, GEditorPerProjectIni)
284 Вызывает GConfig->GetFloat(TEXT("LandscapeEdit"), *GET_MEMBER_NAME_CHECKED(ULandscapeEditorObject, RampWidth).ToString(), RampWidth, GEditorPerProjectIni)
285 Вызывает GConfig->GetFloat(TEXT("LandscapeEdit"), *GET_MEMBER_NAME_CHECKED(ULandscapeEditorObject, RampSideFalloff).ToString(), RampSideFalloff, GEditorPerProjectIni)
287 Вызывает GConfig->GetBool(TEXT("LandscapeEdit"), *GET_MEMBER_NAME_CHECKED(ULandscapeEditorObject, bCombinedLayersOperation).ToString(), bCombinedLayersOperation, GEditorPerProjectIni)
288 Вызывает GConfig->GetBool(TEXT("LandscapeEdit"), *GET_MEMBER_NAME_CHECKED(ULandscapeEditorObject, bApplyWithoutMovingSculpt).ToString(), bApplyWithoutMovingSculpt, GEditorPerProjectIni)
289 Вызывает GConfig->GetBool(TEXT("LandscapeEdit"), *GET_MEMBER_NAME_CHECKED(ULandscapeEditorObject, bApplyWithoutMovingPaint).ToString(), bApplyWithoutMovingPaint, GEditorPerProjectIni)
291 Вызывает GConfig->GetInt(TEXT("LandscapeEdit"), *GET_MEMBER_NAME_CHECKED(ULandscapeEditorObject, ErodeThresh).ToString(), ErodeThresh, GEditorPerProjectIni)
292 Вызывает GConfig->GetInt(TEXT("LandscapeEdit"), *GET_MEMBER_NAME_CHECKED(ULandscapeEditorObject, ErodeIterationNum).ToString(), ErodeIterationNum, GEditorPerProjectIni)
293 Вызывает GConfig->GetInt(TEXT("LandscapeEdit"), *GET_MEMBER_NAME_CHECKED(ULandscapeEditorObject, ErodeSurfaceThickness).ToString(), ErodeSurfaceThickness, GEditorPerProjectIni)
294 Записывает в ErosionNoiseMode значение GetConfigEnum(TEXT("LandscapeEdit"), *GET_MEMBER_NAME_CHECKED(ULandscapeEditorObject, ErosionNoiseMode).ToString(), /*InDefaultValue = */ELandscapeToolErosionMode::Both, /*InInvalidValue = */{ ELandscapeToolErosionMode::Invalid })
295 Вызывает GConfig->GetFloat(TEXT("LandscapeEdit"), *GET_MEMBER_NAME_CHECKED(ULandscapeEditorObject, ErosionNoiseScale).ToString(), ErosionNoiseScale, GEditorPerProjectIni)
296 Вызывает GConfig->GetBool(TEXT("LandscapeEdit"), *GET_MEMBER_NAME_CHECKED(ULandscapeEditorObject, bErosionUseLayerHardness).ToString(), bErosionUseLayerHardness, GEditorPerProjectIni)
298 Вызывает GConfig->GetInt(TEXT("LandscapeEdit"), *GET_MEMBER_NAME_CHECKED(ULandscapeEditorObject, RainAmount).ToString(), RainAmount, GEditorPerProjectIni)
299 Вызывает GConfig->GetFloat(TEXT("LandscapeEdit"), *GET_MEMBER_NAME_CHECKED(ULandscapeEditorObject, SedimentCapacity).ToString(), SedimentCapacity, GEditorPerProjectIni)
300 Вызывает GConfig->GetInt(TEXT("LandscapeEdit"), *GET_MEMBER_NAME_CHECKED(ULandscapeEditorObject, HErodeIterationNum).ToString(), HErodeIterationNum, GEditorPerProjectIni)
301 Записывает в RainDistMode значение GetConfigEnum(TEXT("LandscapeEdit"), *GET_MEMBER_NAME_CHECKED(ULandscapeEditorObject, RainDistMode).ToString(), /*InDefaultValue = */ELandscapeToolHydroErosionMode::Both, /*InInvalidValue = */{ ELandscapeToolHydroErosionMode::Invalid })
302 Вызывает GConfig->GetFloat(TEXT("LandscapeEdit"), *GET_MEMBER_NAME_CHECKED(ULandscapeEditorObject, RainDistScale).ToString(), RainDistScale, GEditorPerProjectIni)
303 Вызывает GConfig->GetFloat(TEXT("LandscapeEdit"), *GET_MEMBER_NAME_CHECKED(ULandscapeEditorObject, HErosionDetailScale).ToString(), HErosionDetailScale, GEditorPerProjectIni)
304 Вызывает GConfig->GetBool(TEXT("LandscapeEdit"), *GET_MEMBER_NAME_CHECKED(ULandscapeEditorObject, bHErosionDetailSmooth).ToString(), bHErosionDetailSmooth, GEditorPerProjectIni)
306 Записывает в NoiseMode значение GetConfigEnum(TEXT("LandscapeEdit"), *GET_MEMBER_NAME_CHECKED(ULandscapeEditorObject, NoiseMode).ToString(), /*InDefaultValue = */ELandscapeToolNoiseMode::Both, /*InInvalidValue = */{ ELandscapeToolNoiseMode::Invalid })
307 Вызывает GConfig->GetFloat(TEXT("LandscapeEdit"), *GET_MEMBER_NAME_CHECKED(ULandscapeEditorObject, NoiseScale).ToString(), NoiseScale, GEditorPerProjectIni)
309 Вызывает GConfig->GetInt(TEXT("LandscapeEdit"), *GET_MEMBER_NAME_CHECKED(ULandscapeEditorObject, SmoothFilterKernelSize).ToString(), SmoothFilterKernelSize, GEditorPerProjectIni)
310 Вызывает GConfig->GetFloat(TEXT("LandscapeEdit"), *GET_MEMBER_NAME_CHECKED(ULandscapeEditorObject, DetailScale).ToString(), DetailScale, GEditorPerProjectIni)
311 Вызывает GConfig->GetBool(TEXT("LandscapeEdit"), *GET_MEMBER_NAME_CHECKED(ULandscapeEditorObject, bDetailSmooth).ToString(), bDetailSmooth, GEditorPerProjectIni)
313 Вызывает GConfig->GetFloat(TEXT("LandscapeEdit"), *GET_MEMBER_NAME_CHECKED(ULandscapeEditorObject, MaximumValueRadius).ToString(), MaximumValueRadius, GEditorPerProjectIni)
315 Вызывает GConfig->GetBool(TEXT("LandscapeEdit"), *GET_MEMBER_NAME_CHECKED(ULandscapeEditorObject, bSmoothGizmoBrush).ToString(), bSmoothGizmoBrush, GEditorPerProjectIni)
317 Вызывает SetPasteMode(GetConfigEnum(TEXT("LandscapeEdit"), *GET_MEMBER_NAME_CHECKED(ULandscapeEditorObject, PasteMode).ToString(), /*InDefaultValue = */ELandscapeToolPasteMode::Both, /*InInvalidValue = */{ ELandscapeToolPasteMode::Invalid }))
319 Записывает в MirrorOp значение GetConfigEnum(TEXT("LandscapeEdit"), *GET_MEMBER_NAME_CHECKED(ULandscapeEditorObject, MirrorOp).ToString(), /*InDefaultValue = */ELandscapeMirrorOperation::MinusXToPlusX)
321 Записывает в ResizeLandscape_ConvertMode значение GetConfigEnum(TEXT("LandscapeEdit"), *GET_MEMBER_NAME_CHECKED(ULandscapeEditorObject, ResizeLandscape_ConvertMode).ToString(), /*InDefaultValue = */ELandscapeConvertMode::Expand, /*InInvalidValue = */{ ELandscapeConvertMode::Invalid })
324 Вызывает GConfig->GetBool(TEXT("LandscapeEdit"), *GET_MEMBER_NAME_CHECKED(ULandscapeEditorObject, bApplyToAllTargets).ToString(), bApplyToAllTargets, GEditorPerProjectIni)
326 Вызывает GConfig->GetBool(TEXT("LandscapeEdit"), *GET_MEMBER_NAME_CHECKED(ULandscapeEditorObject, ShowUnusedLayers).ToString(), ShowUnusedLayers, GEditorPerProjectIni)
329 Вызывает SetbUseSelectedRegion(bUseSelectedRegion)
330 Вызывает SetbUseNegativeMask(bUseNegativeMask)
332 Объявляет — FString NewLandscapeMaterialName;
335 Если (!NewLandscape_Material.IsExplicitlyNull())
337   Записывает в NewLandscapeMaterialName значение NewLandscape_Material->GetPathName()
339 Иначе
342   Вызывает GConfig->GetString(TEXT("LandscapeEdit"), TEXT("NewLandscapeMaterialName"), NewLandscapeMaterialName, GEditorPerProjectIni)
344   Если (NewLandscapeMaterialName.IsEmpty())
348     Объявляет — const ULandscapeSettings* Settings = GetDefault<ULandscapeSettings>();
349     Объявляет — TSoftObjectPtr<UMaterialInterface> DefaultMaterial = Settings->GetDefaultLandscapeMaterial();
351     Если (!DefaultMaterial.IsNull())
353       Записывает в NewLandscapeMaterialName значение DefaultMaterial.ToString()
358 Если (!NewLandscapeMaterialName.IsEmpty())
360   Записывает в NewLandscape_Material значение LoadObject<UMaterialInterface>(nullptr, *NewLandscapeMaterialName, nullptr, LOAD_NoWarn)
363 Записывает в ImportType значение GetConfigEnum(TEXT("LandscapeEdit"), *GET_MEMBER_NAME_CHECKED(ULandscapeEditorObject, ImportType).ToString(), /*InDefaultValue = */ELandscapeImportTransformType::None)
364 Записывает в ImportExportMode значение GetConfigEnum(TEXT("LandscapeEdit"), *GET_MEMBER_NAME_CHECKED(ULandscapeEditorObject, ImportExportMode).ToString(), /*InDefaultValue = */ELandscapeImportExportMode::LoadedOnly)
365 Вызывает SetGizmoSnapMode(GetConfigEnum(TEXT("LandscapeEdit"), *GET_MEMBER_NAME_CHECKED(ULandscapeEditorObject, SnapMode).ToString(), /*InDefaultValue = */ELandscapeGizmoSnapType::None))
366 Записывает в ImportLandscape_AlphamapType значение GetConfigEnum(TEXT("LandscapeEdit"), *GET_MEMBER_NAME_CHECKED(ULandscapeEditorObject, ImportLandscape_AlphamapType).ToString(), /*InDefaultValue = */ELandscapeImportAlphamapType::Additive)
368 Записывает в WeightBlendedTargetLayerPaintMode значение GetConfigEnum(TEXT("LandscapeEdit"), *GET_MEMBER_NAME_CHECKED(ULandscapeEditorObject, WeightBlendedTargetLayerPaintMode).ToString(), /*InDefaultValue = */ELandscapeWeightBlendPaintMode::ExclusiveRequiresNoCtrl)
370 Вызывает RefreshImportLayersList()
```

<a id="sym-1050883"></a>

## ULandscapeEditorObject::Save

Source/Editor/LandscapeEditor/Private/LandscapeEditorObject.cpp, строка 374 · function

```
void ULandscapeEditorObject::Save()
```

AST · строки 374–459

```
376 Вызывает GConfig->SetFloat(TEXT("LandscapeEdit"), *GET_MEMBER_NAME_CHECKED(ULandscapeEditorObject, ToolStrength).ToString(), ToolStrength, GEditorPerProjectIni)
377 Вызывает GConfig->SetFloat(TEXT("LandscapeEdit"), *GET_MEMBER_NAME_CHECKED(ULandscapeEditorObject, PaintToolStrength).ToString(), PaintToolStrength, GEditorPerProjectIni)
378 Вызывает GConfig->SetFloat(TEXT("LandscapeEdit"), *GET_MEMBER_NAME_CHECKED(ULandscapeEditorObject, WeightTargetValue).ToString(), WeightTargetValue, GEditorPerProjectIni)
379 Вызывает GConfig->SetBool(TEXT("LandscapeEdit"), *GET_MEMBER_NAME_CHECKED(ULandscapeEditorObject, bUseWeightTargetValue).ToString(), bUseWeightTargetValue, GEditorPerProjectIni)
381 Вызывает GConfig->SetFloat(TEXT("LandscapeEdit"), *GET_MEMBER_NAME_CHECKED(ULandscapeEditorObject, BrushRadius).ToString(), BrushRadius, GEditorPerProjectIni)
382 Вызывает GConfig->SetFloat(TEXT("LandscapeEdit"), *GET_MEMBER_NAME_CHECKED(ULandscapeEditorObject, PaintBrushRadius).ToString(), PaintBrushRadius, GEditorPerProjectIni)
383 Вызывает GConfig->SetInt(TEXT("LandscapeEdit"), *GET_MEMBER_NAME_CHECKED(ULandscapeEditorObject, BrushComponentSize).ToString(), BrushComponentSize, GEditorPerProjectIni)
384 Вызывает GConfig->SetFloat(TEXT("LandscapeEdit"), *GET_MEMBER_NAME_CHECKED(ULandscapeEditorObject, BrushFalloff).ToString(), BrushFalloff, GEditorPerProjectIni)
385 Вызывает GConfig->SetFloat(TEXT("LandscapeEdit"), *GET_MEMBER_NAME_CHECKED(ULandscapeEditorObject, PaintBrushFalloff).ToString(), PaintBrushFalloff, GEditorPerProjectIni)
386 Вызывает GConfig->SetString(TEXT("LandscapeEdit"), TEXT("TargetLayerAssetFilePath"), *TargetLayerAssetFilePath.DirectoryPath.Path, GEditorPerProjectIni)
387 Вызывает GConfig->SetBool(TEXT("LandscapeEdit"), TEXT("bUseTargetLayerAssetFilePath"), TargetLayerAssetFilePath.bUseAssetDirectoryPath, GEditorPerProjectIni)
388 Вызывает GConfig->SetBool(TEXT("LandscapeEdit"), *GET_MEMBER_NAME_CHECKED(ULandscapeEditorObject, bUseClayBrush).ToString(), bUseClayBrush, GEditorPerProjectIni)
389 Вызывает GConfig->SetFloat(TEXT("LandscapeEdit"), *GET_MEMBER_NAME_CHECKED(ULandscapeEditorObject, AlphaBrushScale).ToString(), AlphaBrushScale, GEditorPerProjectIni)
390 Вызывает GConfig->SetBool(TEXT("LandscapeEdit"), *GET_MEMBER_NAME_CHECKED(ULandscapeEditorObject, bAlphaBrushAutoRotate).ToString(), bAlphaBrushAutoRotate, GEditorPerProjectIni)
391 Вызывает GConfig->SetFloat(TEXT("LandscapeEdit"), *GET_MEMBER_NAME_CHECKED(ULandscapeEditorObject, AlphaBrushRotation).ToString(), AlphaBrushRotation, GEditorPerProjectIni)
392 Вызывает GConfig->SetFloat(TEXT("LandscapeEdit"), *GET_MEMBER_NAME_CHECKED(ULandscapeEditorObject, AlphaBrushPanU).ToString(), AlphaBrushPanU, GEditorPerProjectIni)
393 Вызывает GConfig->SetFloat(TEXT("LandscapeEdit"), *GET_MEMBER_NAME_CHECKED(ULandscapeEditorObject, AlphaBrushPanV).ToString(), AlphaBrushPanV, GEditorPerProjectIni)
394 Вызывает GConfig->SetBool(TEXT("LandscapeEdit"), *GET_MEMBER_NAME_CHECKED(ULandscapeEditorObject, bUseWorldSpacePatternBrush).ToString(), bUseWorldSpacePatternBrush, GEditorPerProjectIni)
395 Вызывает GConfig->SetVector2D(TEXT("LandscapeEdit"), TEXT("WorldSpacePatternBrushSettings.Origin"), WorldSpacePatternBrushSettings.Origin, GEditorPerProjectIni)
396 Вызывает GConfig->SetBool(TEXT("LandscapeEdit"), TEXT("WorldSpacePatternBrushSettings.bCenterTextureOnOrigin"), WorldSpacePatternBrushSettings.bCenterTextureOnOrigin, GEditorPerProjectIni)
397 Вызывает GConfig->SetFloat(TEXT("LandscapeEdit"), TEXT("WorldSpacePatternBrushSettings.RepeatSize"), WorldSpacePatternBrushSettings.RepeatSize, GEditorPerProjectIni)
398 Объявляет — const FString AlphaTextureName = (AlphaTexture != nullptr) ? AlphaTexture->GetPathName() : FString();
399 Вызывает GConfig->SetString(TEXT("LandscapeEdit"), TEXT("AlphaTextureName"), *AlphaTextureName, GEditorPerProjectIni)
400 Вызывает GConfig->SetInt(TEXT("LandscapeEdit"), *GET_MEMBER_NAME_CHECKED(ULandscapeEditorObject, AlphaTextureChannel).ToString(), (int32)AlphaTextureChannel, GEditorPerProjectIni)
402 Вызывает GConfig->SetInt(TEXT("LandscapeEdit"), *GET_MEMBER_NAME_CHECKED(ULandscapeEditorObject, FlattenMode).ToString(), (int32)FlattenMode, GEditorPerProjectIni)
403 Вызывает GConfig->SetBool(TEXT("LandscapeEdit"), *GET_MEMBER_NAME_CHECKED(ULandscapeEditorObject, bUseSlopeFlatten).ToString(), bUseSlopeFlatten, GEditorPerProjectIni)
404 Вызывает GConfig->SetBool(TEXT("LandscapeEdit"), *GET_MEMBER_NAME_CHECKED(ULandscapeEditorObject, bPickValuePerApply).ToString(), bPickValuePerApply, GEditorPerProjectIni)
405 Вызывает GConfig->SetBool(TEXT("LandscapeEdit"), *GET_MEMBER_NAME_CHECKED(ULandscapeEditorObject, bUseFlattenTarget).ToString(), bUseFlattenTarget, GEditorPerProjectIni)
406 Вызывает GConfig->SetFloat(TEXT("LandscapeEdit"), *GET_MEMBER_NAME_CHECKED(ULandscapeEditorObject, FlattenTarget).ToString(), FlattenTarget, GEditorPerProjectIni)
407 Вызывает GConfig->SetBool(TEXT("LandscapeEdit"), *GET_MEMBER_NAME_CHECKED(ULandscapeEditorObject, bShowFlattenTargetPreview).ToString(), bShowFlattenTargetPreview, GEditorPerProjectIni)
408 Вызывает GConfig->SetFloat(TEXT("LandscapeEdit"), *GET_MEMBER_NAME_CHECKED(ULandscapeEditorObject, TerraceSmooth).ToString(), TerraceSmooth, GEditorPerProjectIni)
409 Вызывает GConfig->SetFloat(TEXT("LandscapeEdit"), *GET_MEMBER_NAME_CHECKED(ULandscapeEditorObject, TerraceInterval).ToString(), TerraceInterval, GEditorPerProjectIni)
411 Вызывает GConfig->SetFloat(TEXT("LandscapeEdit"), *GET_MEMBER_NAME_CHECKED(ULandscapeEditorObject, RampWidth).ToString(), RampWidth, GEditorPerProjectIni)
412 Вызывает GConfig->SetFloat(TEXT("LandscapeEdit"), *GET_MEMBER_NAME_CHECKED(ULandscapeEditorObject, RampSideFalloff).ToString(), RampSideFalloff, GEditorPerProjectIni)
414 Вызывает GConfig->SetBool(TEXT("LandscapeEdit"), *GET_MEMBER_NAME_CHECKED(ULandscapeEditorObject, bCombinedLayersOperation).ToString(), bCombinedLayersOperation, GEditorPerProjectIni)
415 Вызывает GConfig->SetBool(TEXT("LandscapeEdit"), *GET_MEMBER_NAME_CHECKED(ULandscapeEditorObject, bApplyWithoutMovingSculpt).ToString(), bApplyWithoutMovingSculpt, GEditorPerProjectIni)
416 Вызывает GConfig->SetBool(TEXT("LandscapeEdit"), *GET_MEMBER_NAME_CHECKED(ULandscapeEditorObject, bApplyWithoutMovingPaint).ToString(), bApplyWithoutMovingPaint, GEditorPerProjectIni)
418 Вызывает GConfig->SetInt(TEXT("LandscapeEdit"), *GET_MEMBER_NAME_CHECKED(ULandscapeEditorObject, ErodeThresh).ToString(), ErodeThresh, GEditorPerProjectIni)
419 Вызывает GConfig->SetInt(TEXT("LandscapeEdit"), *GET_MEMBER_NAME_CHECKED(ULandscapeEditorObject, ErodeIterationNum).ToString(), ErodeIterationNum, GEditorPerProjectIni)
420 Вызывает GConfig->SetInt(TEXT("LandscapeEdit"), *GET_MEMBER_NAME_CHECKED(ULandscapeEditorObject, ErodeSurfaceThickness).ToString(), ErodeSurfaceThickness, GEditorPerProjectIni)
421 Вызывает GConfig->SetInt(TEXT("LandscapeEdit"), *GET_MEMBER_NAME_CHECKED(ULandscapeEditorObject, ErosionNoiseMode).ToString(), (int32)ErosionNoiseMode, GEditorPerProjectIni)
422 Вызывает GConfig->SetFloat(TEXT("LandscapeEdit"), *GET_MEMBER_NAME_CHECKED(ULandscapeEditorObject, ErosionNoiseScale).ToString(), ErosionNoiseScale, GEditorPerProjectIni)
423 Вызывает GConfig->SetBool(TEXT("LandscapeEdit"), *GET_MEMBER_NAME_CHECKED(ULandscapeEditorObject, bErosionUseLayerHardness).ToString(), bErosionUseLayerHardness, GEditorPerProjectIni)
425 Вызывает GConfig->SetInt(TEXT("LandscapeEdit"), *GET_MEMBER_NAME_CHECKED(ULandscapeEditorObject, RainAmount).ToString(), RainAmount, GEditorPerProjectIni)
426 Вызывает GConfig->SetFloat(TEXT("LandscapeEdit"), *GET_MEMBER_NAME_CHECKED(ULandscapeEditorObject, SedimentCapacity).ToString(), SedimentCapacity, GEditorPerProjectIni)
427 Вызывает GConfig->SetInt(TEXT("LandscapeEdit"), *GET_MEMBER_NAME_CHECKED(ULandscapeEditorObject, HErodeIterationNum).ToString(), HErodeIterationNum, GEditorPerProjectIni)
428 Вызывает GConfig->SetInt(TEXT("LandscapeEdit"), *GET_MEMBER_NAME_CHECKED(ULandscapeEditorObject, RainDistMode).ToString(), (int32)RainDistMode, GEditorPerProjectIni)
429 Вызывает GConfig->SetFloat(TEXT("LandscapeEdit"), *GET_MEMBER_NAME_CHECKED(ULandscapeEditorObject, RainDistScale).ToString(), RainDistScale, GEditorPerProjectIni)
430 Вызывает GConfig->SetFloat(TEXT("LandscapeEdit"), *GET_MEMBER_NAME_CHECKED(ULandscapeEditorObject, HErosionDetailScale).ToString(), HErosionDetailScale, GEditorPerProjectIni)
431 Вызывает GConfig->SetBool(TEXT("LandscapeEdit"), *GET_MEMBER_NAME_CHECKED(ULandscapeEditorObject, bHErosionDetailSmooth).ToString(), bHErosionDetailSmooth, GEditorPerProjectIni)
433 Вызывает GConfig->SetInt(TEXT("LandscapeEdit"), *GET_MEMBER_NAME_CHECKED(ULandscapeEditorObject, NoiseMode).ToString(), (int32)NoiseMode, GEditorPerProjectIni)
434 Вызывает GConfig->SetFloat(TEXT("LandscapeEdit"), *GET_MEMBER_NAME_CHECKED(ULandscapeEditorObject, NoiseScale).ToString(), NoiseScale, GEditorPerProjectIni)
435 Вызывает GConfig->SetInt(TEXT("LandscapeEdit"), *GET_MEMBER_NAME_CHECKED(ULandscapeEditorObject, SmoothFilterKernelSize).ToString(), SmoothFilterKernelSize, GEditorPerProjectIni)
436 Вызывает GConfig->SetFloat(TEXT("LandscapeEdit"), *GET_MEMBER_NAME_CHECKED(ULandscapeEditorObject, DetailScale).ToString(), DetailScale, GEditorPerProjectIni)
437 Вызывает GConfig->SetBool(TEXT("LandscapeEdit"), *GET_MEMBER_NAME_CHECKED(ULandscapeEditorObject, bDetailSmooth).ToString(), bDetailSmooth, GEditorPerProjectIni)
439 Вызывает GConfig->SetFloat(TEXT("LandscapeEdit"), *GET_MEMBER_NAME_CHECKED(ULandscapeEditorObject, MaximumValueRadius).ToString(), MaximumValueRadius, GEditorPerProjectIni)
441 Вызывает GConfig->SetBool(TEXT("LandscapeEdit"), *GET_MEMBER_NAME_CHECKED(ULandscapeEditorObject, bSmoothGizmoBrush).ToString(), bSmoothGizmoBrush, GEditorPerProjectIni)
442 Вызывает GConfig->SetInt(TEXT("LandscapeEdit"), *GET_MEMBER_NAME_CHECKED(ULandscapeEditorObject, PasteMode).ToString(), (int32)PasteMode, GEditorPerProjectIni)
444 Вызывает GConfig->SetInt(TEXT("LandscapeEdit"), *GET_MEMBER_NAME_CHECKED(ULandscapeEditorObject, MirrorOp).ToString(), (int32)MirrorOp, GEditorPerProjectIni)
446 Вызывает GConfig->SetInt(TEXT("LandscapeEdit"), *GET_MEMBER_NAME_CHECKED(ULandscapeEditorObject, ResizeLandscape_ConvertMode).ToString(), (int32)ResizeLandscape_ConvertMode, GEditorPerProjectIni)
447 Вызывает GConfig->SetBool(TEXT("LandscapeEdit"), *GET_MEMBER_NAME_CHECKED(ULandscapeEditorObject, bApplyToAllTargets).ToString(), bApplyToAllTargets, GEditorPerProjectIni)
449 Объявляет — const FString NewLandscapeMaterialName = (NewLandscape_Material != nullptr) ? NewLandscape_Material->GetPathName() : FString();
450 Вызывает GConfig->SetString(TEXT("LandscapeEdit"), TEXT("NewLandscapeMaterialName"), *NewLandscapeMaterialName, GEditorPerProjectIni)
452 Вызывает GConfig->SetInt(TEXT("LandscapeEdit"), *GET_MEMBER_NAME_CHECKED(ULandscapeEditorObject, ImportType).ToString(), (int8)ImportType, GEditorPerProjectIni)
453 Вызывает GConfig->SetInt(TEXT("LandscapeEdit"), *GET_MEMBER_NAME_CHECKED(ULandscapeEditorObject, ImportExportMode).ToString(), (int8)ImportExportMode, GEditorPerProjectIni)
454 Вызывает GConfig->SetInt(TEXT("LandscapeEdit"), *GET_MEMBER_NAME_CHECKED(ULandscapeEditorObject, SnapMode).ToString(), (int8)SnapMode, GEditorPerProjectIni)
455 Вызывает GConfig->SetInt(TEXT("LandscapeEdit"), *GET_MEMBER_NAME_CHECKED(ULandscapeEditorObject, ImportLandscape_AlphamapType).ToString(), (uint8)ImportLandscape_AlphamapType, GEditorPerProjectIni)
457 Вызывает GConfig->SetBool(TEXT("LandscapeEdit"), *GET_MEMBER_NAME_CHECKED(ULandscapeEditorObject, ShowUnusedLayers).ToString(), ShowUnusedLayers, GEditorPerProjectIni)
458 Вызывает GConfig->SetInt(TEXT("LandscapeEdit"), *GET_MEMBER_NAME_CHECKED(ULandscapeEditorObject, WeightBlendedTargetLayerPaintMode).ToString(), (int32)WeightBlendedTargetLayerPaintMode, GEditorPerProjectIni)
```

<a id="sym-1050884"></a>

## ULandscapeEditorObject::SetbUseSelectedRegion

Source/Editor/LandscapeEditor/Private/LandscapeEditorObject.cpp, строка 462 · function

```
void ULandscapeEditorObject::SetbUseSelectedRegion(bool InbUseSelectedRegion)
```

AST · строки 462–473

```
464 Записывает в bUseSelectedRegion значение InbUseSelectedRegion
465 Если (bUseSelectedRegion)
467   Обновляет GLandscapeEditRenderMode операцией |= с ELandscapeEditRenderMode::Mask
469 Иначе
471   Обновляет GLandscapeEditRenderMode операцией &= с ~(ELandscapeEditRenderMode::Mask)
```

<a id="sym-1050885"></a>

## ULandscapeEditorObject::SetbUseNegativeMask

Source/Editor/LandscapeEditor/Private/LandscapeEditorObject.cpp, строка 474 · function

```
void ULandscapeEditorObject::SetbUseNegativeMask(bool InbUseNegativeMask)
```

AST · строки 474–485

```
476 Записывает в bUseNegativeMask значение InbUseNegativeMask
477 Если (bUseNegativeMask)
479   Обновляет GLandscapeEditRenderMode операцией |= с ELandscapeEditRenderMode::InvertedMask
481 Иначе
483   Обновляет GLandscapeEditRenderMode операцией &= с ~(ELandscapeEditRenderMode::InvertedMask)
```

<a id="sym-1050886"></a>

## ULandscapeEditorObject::SetPasteMode

Source/Editor/LandscapeEditor/Private/LandscapeEditorObject.cpp, строка 487 · function

```
void ULandscapeEditorObject::SetPasteMode(ELandscapeToolPasteMode InPasteMode)
```

Выполняет присваивание PasteMode из InPasteMode. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 487–490

```
489 Записывает в PasteMode значение InPasteMode
```

<a id="sym-1050887"></a>

## ULandscapeEditorObject::SetGizmoSnapMode

Source/Editor/LandscapeEditor/Private/LandscapeEditorObject.cpp, строка 492 · function

```
void ULandscapeEditorObject::SetGizmoSnapMode(ELandscapeGizmoSnapType InSnapMode)
```

AST · строки 492–516

```
494 Записывает в SnapMode значение InSnapMode
496 Если (CurrentGizmoActor.IsValid())
498   Записывает в CurrentGizmoActor->SnapType значение SnapMode
501 Если (SnapMode != ELandscapeGizmoSnapType::None)
504   Если (CurrentGizmoActor.IsValid() && CurrentGizmoActor->TargetLandscapeInfo.IsValid())
506     Объявляет — const FVector WidgetLocation = CurrentGizmoActor->GetActorLocation();
507     Объявляет — const FRotator WidgetRotation = CurrentGizmoActor->GetActorRotation();
509     Объявляет — const FVector SnappedWidgetLocation = CurrentGizmoActor->SnapToLandscapeGrid(WidgetLocation);
510     Объявляет — const FRotator SnappedWidgetRotation = CurrentGizmoActor->SnapToLandscapeGrid(WidgetRotation);
512     Вызывает CurrentGizmoActor->SetActorLocation(SnappedWidgetLocation, false)
513     Вызывает CurrentGizmoActor->SetActorRotation(SnappedWidgetRotation)
```

<a id="sym-1050888"></a>

## ULandscapeEditorObject::IsWeightmapTarget

Source/Editor/LandscapeEditor/Private/LandscapeEditorObject.cpp, строка 518 · function

```
bool ULandscapeEditorObject::IsWeightmapTarget() const
```

AST · строки 518–522

```
520 Вызывает check(ParentMode)
521 Возвращает !(ParentMode->CurrentToolTarget.TargetType == ELandscapeToolTargetType::Heightmap || ParentMode->CurrentToolTarget.TargetType == ELandscapeToolTargetType::Visibility)
```

<a id="sym-1050889"></a>

## ULandscapeEditorObject::LoadAlphaTextureSourceData

Source/Editor/LandscapeEditor/Private/LandscapeEditorObject.cpp, строка 524 · function

```
bool ULandscapeEditorObject::LoadAlphaTextureSourceData(UTexture2D * InTexture,TArray<uint8> & OutSourceData,int32 & OutSourceDataSizeX,int32 & OutSourceDataSizeY,ELandscapeTextureColorChannel & InOutTextureChannel)
```

AST · строки 524–587

```
526 Вызывает check(InTexture != nullptr)
528 Если (InTexture && InTexture->Source.IsValid() && !CVarLandscapeSimulateAlphaBrushTextureLoadFailure.GetValueOnGameThread())
531   Объявляет — FImage SourceImage;
532   Если (InTexture->Source.GetMipImage(SourceImage, 0) && (SourceImage.Format != ERawImageFormat::Invalid))
534     Записывает в OutSourceDataSizeX значение SourceImage.SizeX
535     Записывает в OutSourceDataSizeY значение SourceImage.SizeY
536     Объявляет — const int32 NumPixels = OutSourceDataSizeX * OutSourceDataSizeY;
539     Объявляет — EPixelFormat PixelFormat = InTexture->GetPixelFormat();
540     Объявляет — EPixelFormatChannelFlags ValidTextureChannels = GetPixelFormatValidChannels(PixelFormat);
541     Если (((InOutTextureChannel == ELandscapeTextureColorChannel::Green && !EnumHasAnyFlags(ValidTextureChannels, EPixelFormatChannelFlags::G))) || ((InOutTextureChannel == ELandscapeTextureColorChannel::Blue && !EnumHasAnyFlags(ValidTextureChannels, EPixelFormatChannelFlags::B))) || ((InOutTextureChannel == ELandscapeTextureColorChannel::Alpha && !EnumHasAnyFlags(ValidTextureChannels, EPixelFormatChannelFlags::A))))
546       Записывает в InOutTextureChannel значение ELandscapeTextureColorChannel::Red
550     Вызывает SourceImage.ChangeFormat(ERawImageFormat::BGRA8, EGammaSpace::Linear)
552     Объявляет — const int32 FinalDataSizeBytes = NumPixels;
553     Вызывает check(SourceImage.RawData.Num() == FinalDataSizeBytes * 4)
554     Вызывает OutSourceData.SetNum(FinalDataSizeBytes)
556     Объявляет — uint8* SrcPtr = SourceImage.RawData.GetData();
558     Выбор ветви — switch (InOutTextureChannel)
560       Ветка ELandscapeTextureColorChannel::Blue
561         Обновляет SrcPtr операцией += с 0
562         Выходит из ближайшего цикла или switch — break;
563       Ветка ELandscapeTextureColorChannel::Green
564         Обновляет SrcPtr операцией += с 1
565         Выходит из ближайшего цикла или switch — break;
566       Ветка ELandscapeTextureColorChannel::Red
567         Обновляет SrcPtr операцией += с 2
568         Выходит из ближайшего цикла или switch — break;
569       Ветка ELandscapeTextureColorChannel::Alpha
570         Обновляет SrcPtr операцией += с 3
571         Выходит из ближайшего цикла или switch — break;
572       Ветка default
573         Вызывает check(false)
574         Выходит из ближайшего цикла или switch — break;
577     Цикл — for (int32 Index = 0; Index < NumPixels; Index++, SrcPtr += 4)
579       Записывает в OutSourceData[Index] значение *SrcPtr
582     Возвращает true
586 Возвращает false
```

<a id="sym-1050890"></a>

## ULandscapeEditorObject::SetAlphaTexture

Source/Editor/LandscapeEditor/Private/LandscapeEditorObject.cpp, строка 589 · function

```
void ULandscapeEditorObject::SetAlphaTexture(UTexture2D * InTexture,ELandscapeTextureColorChannel InTextureChannel)
```

AST · строки 589–628

```
591 Записывает в AlphaTexture значение nullptr
592 Записывает в AlphaTextureChannel значение InTextureChannel
593 Записывает в AlphaTextureSizeX значение 0
594 Записывает в AlphaTextureSizeY значение 0
596 Объявляет — UTexture2D* DefaultAlphaTexture = GetClass()->GetDefaultObject<ULandscapeEditorObject>()->AlphaTexture;
598 Если (InTexture != nullptr)
600   Если (LoadAlphaTextureSourceData(InTexture, AlphaTextureData, AlphaTextureSizeX, AlphaTextureSizeY, AlphaTextureChannel))
602     Записывает в AlphaTexture значение InTexture
604   Иначе
606     Вызывает UE_LOGF(LogLandscapeTools, Error, "Invalid source data detected for texture (%ls), the default AlphaTexture (%ls) will be used.", *InTexture->GetPathName(), DefaultAlphaTexture ? *DefaultAlphaTexture->GetPathName() : TEXT("None"))
610 Если (AlphaTexture == nullptr)
612   Если (DefaultAlphaTexture == nullptr)
614     Вызывает UE_LOGF(LogLandscapeTools, Error, "No default AlphaTexture specified : the alpha brush won't work as expected.")
616   Иначе
616     Если (LoadAlphaTextureSourceData(DefaultAlphaTexture, AlphaTextureData, AlphaTextureSizeX, AlphaTextureSizeY, AlphaTextureChannel))
618       Записывает в AlphaTexture значение DefaultAlphaTexture
620     Иначе
622       Вызывает UE_LOGF(LogLandscapeTools, Error, "Invalid source data detected for default AlphaTexture (%ls)", *DefaultAlphaTexture->GetPathName())
627 Вызывает check ((AlphaTexture == nullptr) || HasValidAlphaTextureData())
```

<a id="sym-1050891"></a>

## ULandscapeEditorObject::HasValidAlphaTextureData

Source/Editor/LandscapeEditor/Private/LandscapeEditorObject.cpp, строка 630 · function

```
bool ULandscapeEditorObject::HasValidAlphaTextureData() const
```

AST · строки 630–633

```
632 Возвращает ((AlphaTextureSizeX > 0) && (AlphaTextureSizeY > 0) && !AlphaTextureData.IsEmpty())
```

<a id="sym-1050892"></a>

## ULandscapeEditorObject::ChooseBestComponentSizeForImport

Source/Editor/LandscapeEditor/Private/LandscapeEditorObject.cpp, строка 635 · function

```
void ULandscapeEditorObject::ChooseBestComponentSizeForImport()
```

Передаёт управление FLandscapeImportHelper::ChooseBestComponentSizeForImport с аргументами ImportLandscape_Width, ImportLandscape_Height, NewLandscape_QuadsPerSection, NewLandscape_SectionsPerComponent, NewLandscape_ComponentCount. Сам вызов записан как отдельная инструкция.

AST · строки 635–638

```
637 Вызывает FLandscapeImportHelper::ChooseBestComponentSizeForImport(ImportLandscape_Width, ImportLandscape_Height, NewLandscape_QuadsPerSection, NewLandscape_SectionsPerComponent, NewLandscape_ComponentCount)
```

<a id="sym-1050893"></a>

## ULandscapeEditorObject::UseSingleFileImport

Source/Editor/LandscapeEditor/Private/LandscapeEditorObject.cpp, строка 640 · function

```
bool ULandscapeEditorObject::UseSingleFileImport() const
```

AST · строки 640–648

```
642 Если (ParentMode)
644   Возвращает ParentMode->UseSingleFileImport()
647 Возвращает true
```

<a id="sym-1050894"></a>

## ULandscapeEditorObject::RefreshImports

Source/Editor/LandscapeEditor/Private/LandscapeEditorObject.cpp, строка 650 · function

```
void ULandscapeEditorObject::RefreshImports()
```

AST · строки 650–686

```
652 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(ULandscapeEditorObject::RefreshImports)
654 Вызывает ClearImportLandscapeData()
655 Записывает в HeightmapImportDescriptorIndex значение 0
656 Вызывает HeightmapImportDescriptor.Reset()
657 Записывает в ImportLandscape_Width значение 0
658 Записывает в ImportLandscape_Height значение 0
660 Записывает в ImportLandscape_HeightmapImportResult значение ELandscapeImportResult::Success
661 Записывает в ImportLandscape_HeightmapErrorMessage значение FText()
663 Если (!ImportLandscape_HeightmapFilename.IsEmpty())
665   Объявляет — FLandscapeTiledImage TiledImage;
667   Объявляет — FLandscapeFileInfo FileInfo = TiledImage.Load<uint16>(*ImportLandscape_HeightmapFilename);
669   Если (FileInfo.PossibleResolutions.Num() > 0)
671     Записывает в ImportLandscape_Width значение TiledImage.GetResolution().X
672     Записывает в ImportLandscape_Height значение TiledImage.GetResolution().Y
675   Если ( FileInfo.ResultCode != ELandscapeImportResult::Error)
677     Вызывает ChooseBestComponentSizeForImport()
678     Вызывает ImportLandscapeData()
681   Записывает в ImportLandscape_HeightmapImportResult значение FileInfo.ResultCode
682   Записывает в ImportLandscape_HeightmapErrorMessage значение FileInfo.ErrorMessage
685 Вызывает RefreshLayerImports()
```

<a id="sym-1050895"></a>

## ULandscapeEditorObject::RefreshLayerImports

Source/Editor/LandscapeEditor/Private/LandscapeEditorObject.cpp, строка 688 · function

```
void ULandscapeEditorObject::RefreshLayerImports()
```

AST · строки 688–702

```
691 Если (ImportLandscape_HeightmapFilename.IsEmpty())
693   Записывает в HeightmapImportDescriptorIndex значение 0
694   Записывает в ImportLandscape_Width значение 0
695   Записывает в ImportLandscape_Height значение 0
698 Перебор — for (FLandscapeImportLayer& UIImportLayer : ImportLandscape_Layers)
700   Вызывает RefreshLayerImport(UIImportLayer)
```

<a id="sym-1050896"></a>

## ULandscapeEditorObject::RefreshLayerImport

Source/Editor/LandscapeEditor/Private/LandscapeEditorObject.cpp, строка 704 · function

```
void ULandscapeEditorObject::RefreshLayerImport(FLandscapeImportLayer & ImportLayer)
```

AST · строки 704–737

```
706 Записывает в ImportLayer.ErrorMessage значение FText()
707 Записывает в ImportLayer.ImportResult значение ELandscapeImportResult::Success
709 Если (ImportLayer.LayerName == ALandscapeProxy::VisibilityLayer->GetLayerName())
711   Записывает в ImportLayer.LayerInfo значение ALandscapeProxy::VisibilityLayer
714 Если (!ImportLayer.SourceFilePath.IsEmpty())
716   Если (!ImportLayer.LayerInfo)
718     Записывает в ImportLayer.ImportResult значение ELandscapeImportResult::Error
719     Записывает в ImportLayer.ErrorMessage значение NSLOCTEXT("LandscapeEditor.NewLandscape", "Import_LayerInfoNotSet", "Can't import a layer file without a layer info")
721   Иначе
723     Объявляет — FLandscapeTiledImage TiledImage;
724     Объявляет — FLandscapeFileInfo FileInfo = TiledImage.Load<uint8>(*ImportLayer.SourceFilePath);
725     Записывает в ImportLayer.ImportResult значение FileInfo.ResultCode
726     Записывает в ImportLayer.ErrorMessage значение FileInfo.ErrorMessage
727     Если (FileInfo.ResultCode == ELandscapeImportResult::Success)
729       Если (FileInfo.PossibleResolutions[0] != FLandscapeFileResolution(ImportLandscape_Width, ImportLandscape_Height) && bHeightmapSelected)
731         Записывает в ImportLayer.ImportResult значение ELandscapeImportResult::Error
732         Записывает в ImportLayer.ErrorMessage значение NSLOCTEXT("LandscapeEditor.ImportLandscape", "Import_WeightHeightResolutionMismatch", "Weightmap import resolution isn't same as Heightmap resolution.")
```

<a id="sym-1050897"></a>

## ULandscapeEditorObject::OnChangeImportLandscapeResolution

Source/Editor/LandscapeEditor/Private/LandscapeEditorObject.cpp, строка 739 · function

```
void ULandscapeEditorObject::OnChangeImportLandscapeResolution(int32 DescriptorIndex)
```

AST · строки 739–748

```
741 Вызывает check(DescriptorIndex >= 0 && DescriptorIndex < HeightmapImportDescriptor.ImportResolutions.Num())
742 Записывает в HeightmapImportDescriptorIndex значение DescriptorIndex
743 Записывает в ImportLandscape_Width значение HeightmapImportDescriptor.ImportResolutions[HeightmapImportDescriptorIndex].Width
744 Записывает в ImportLandscape_Height значение HeightmapImportDescriptor.ImportResolutions[HeightmapImportDescriptorIndex].Height
745 Вызывает ClearImportLandscapeData()
746 Вызывает ImportLandscapeData()
747 Вызывает ChooseBestComponentSizeForImport()
```

<a id="sym-1050898"></a>

## ULandscapeEditorObject::ImportLandscapeData

Source/Editor/LandscapeEditor/Private/LandscapeEditorObject.cpp, строка 750 · function

```
void ULandscapeEditorObject::ImportLandscapeData()
```

AST · строки 750–761

```
752 Объявляет — FLandscapeTiledImage TiledImage;
753 Объявляет — FLandscapeFileInfo FileInfo = TiledImage.Load<uint16>(*ImportLandscape_HeightmapFilename);
755 Если (FileInfo.ResultCode == ELandscapeImportResult::Error)
757   Вызывает ImportLandscape_Data.Empty()
760 Вызывает TiledImage.Read(ImportLandscape_Data, bFlipYAxis)
```

<a id="sym-1050899"></a>

## ULandscapeEditorObject::CreateImportLayersInfo

Source/Editor/LandscapeEditor/Private/LandscapeEditorObject.cpp, строка 763 · function

```
ELandscapeImportResult ULandscapeEditorObject::CreateImportLayersInfo(TArray<FLandscapeImportLayerInfo> & OutImportLayerInfos)
```

AST · строки 763–800

```
765 Объявляет — const uint32 ImportSizeX = ImportLandscape_Width;
766 Объявляет — const uint32 ImportSizeY = ImportLandscape_Height;
768 Если (ImportLandscape_HeightmapImportResult == ELandscapeImportResult::Error)
771   Возвращает ELandscapeImportResult::Error
774 Вызывает OutImportLayerInfos.Reserve(NewLandscape_Layers.Num())
777 Перебор — for (FLandscapeImportLayer& UIImportLayer : NewLandscape_Layers)
779   Вызывает OutImportLayerInfos.Add((const FLandscapeImportLayer&)UIImportLayer)
780   Объявляет — FLandscapeImportLayerInfo& ImportLayer = OutImportLayerInfos.Last();
782   Если (ImportLayer.LayerInfo != nullptr && !ImportLayer.SourceFilePath.IsEmpty())
784     Объявляет — FLandscapeTiledImage LayerImage;
785     Объявляет — FLandscapeFileInfo LayerFileInfo = LayerImage.Load<uint8>(*ImportLayer.SourceFilePath);
787     Записывает в UIImportLayer.ImportResult значение LayerFileInfo.ResultCode
789     Если (UIImportLayer.ImportResult == ELandscapeImportResult::Error)
791       Вызывает FMessageDialog::Open(EAppMsgType::Ok, UIImportLayer.ErrorMessage)
792       Возвращает ELandscapeImportResult::Error
795     Вызывает LayerImage.Read(ImportLayer.LayerData)
799 Возвращает ELandscapeImportResult::Success
```

<a id="sym-1050900"></a>

## ULandscapeEditorObject::CreateNewLayersInfo

Source/Editor/LandscapeEditor/Private/LandscapeEditorObject.cpp, строка 802 · function

```
ELandscapeImportResult ULandscapeEditorObject::CreateNewLayersInfo(TArray<FLandscapeImportLayerInfo> & OutNewLayerInfos)
```

AST · строки 802–821

```
804 Объявляет — const int32 QuadsPerComponent = NewLandscape_SectionsPerComponent * NewLandscape_QuadsPerSection;
805 Объявляет — const int32 SizeX = NewLandscape_ComponentCount.X * QuadsPerComponent + 1;
806 Объявляет — const int32 SizeY = NewLandscape_ComponentCount.Y * QuadsPerComponent + 1;
808 Вызывает OutNewLayerInfos.Reset(NewLandscape_Layers.Num())
811 Перебор — for (const FLandscapeImportLayer& UIImportLayer : NewLandscape_Layers)
813   Объявляет — FLandscapeImportLayerInfo ImportLayer = FLandscapeImportLayerInfo(UIImportLayer.LayerName);
814   Записывает в ImportLayer.LayerInfo значение UIImportLayer.LayerInfo
815   Записывает в ImportLayer.SourceFilePath значение ""
816   Записывает в ImportLayer.LayerData значение TArray<uint8>()
817   Вызывает OutNewLayerInfos.Add(MoveTemp(ImportLayer))
820 Возвращает ELandscapeImportResult::Success
```

<a id="sym-1050901"></a>

## ULandscapeEditorObject::InitializeDefaultHeightData

Source/Editor/LandscapeEditor/Private/LandscapeEditorObject.cpp, строка 823 · function

```
void ULandscapeEditorObject::InitializeDefaultHeightData(TArray<uint16> & OutData)
```

AST · строки 823–844

```
825 Объявляет — const int32 QuadsPerComponent = NewLandscape_SectionsPerComponent * NewLandscape_QuadsPerSection;
826 Объявляет — const int32 SizeX = NewLandscape_ComponentCount.X * QuadsPerComponent + 1;
827 Объявляет — const int32 SizeY = NewLandscape_ComponentCount.Y * QuadsPerComponent + 1;
828 Объявляет — const int32 TotalSize = SizeX * SizeY;
830 Вызывает OutData.Reset()
831 Вызывает OutData.AddUninitialized(TotalSize)
833 Объявляет — TArray<uint16> StrideData;
834 Вызывает StrideData.AddUninitialized(SizeX)
836 Цикл — for (int32 X = 0; X < SizeX; ++X)
838   Записывает в StrideData[X] значение static_cast<uint16>(LandscapeDataAccess::MidValue)
840 Цикл — for (int32 Y = 0; Y < SizeY; ++Y)
842   Вызывает FMemory::Memcpy(&OutData[Y * SizeX], StrideData.GetData(), sizeof(uint16) * SizeX)
```

<a id="sym-1050902"></a>

## ULandscapeEditorObject::ExpandImportData

Source/Editor/LandscapeEditor/Private/LandscapeEditorObject.cpp, строка 846 · function

```
void ULandscapeEditorObject::ExpandImportData(TArray<uint16> & OutHeightData,TArray<FLandscapeImportLayerInfo> & OutImportLayerInfos)
```

AST · строки 846–868

```
848 Объявляет — const TArray<uint16>& ImportData = GetImportLandscapeData();
849 Если (ImportData.Num())
851   Объявляет — const int32 QuadsPerComponent = NewLandscape_SectionsPerComponent * NewLandscape_QuadsPerSection;
852   Объявляет — FLandscapeImportResolution RequiredResolution(NewLandscape_ComponentCount.X * QuadsPerComponent + 1, NewLandscape_ComponentCount.Y * QuadsPerComponent + 1);
853   Объявляет — FLandscapeImportResolution ImportResolution(ImportLandscape_Width, ImportLandscape_Height);
855   Вызывает FLandscapeImportHelper::TransformHeightmapImportData(ImportData, OutHeightData, ImportResolution, RequiredResolution, ELandscapeImportTransformType::ExpandCentered)
857   Цикл — for (int32 LayerIdx = 0; LayerIdx < OutImportLayerInfos.Num(); ++LayerIdx)
859     Объявляет — TArray<uint8>& OutImportLayerData = OutImportLayerInfos[LayerIdx].LayerData;
860     Объявляет — TArray<uint8> OutLayerData;
861     Если (OutImportLayerData.Num())
863       Вызывает FLandscapeImportHelper::TransformWeightmapImportData(OutImportLayerData, OutLayerData, ImportResolution, RequiredResolution, ELandscapeImportTransformType::ExpandCentered)
864       Записывает в OutImportLayerData значение MoveTemp(OutLayerData)
```

<a id="sym-1050903"></a>

## ULandscapeEditorObject::RefreshImportLayersList

Source/Editor/LandscapeEditor/Private/LandscapeEditorObject.cpp, строка 870 · function

```
void ULandscapeEditorObject::RefreshImportLayersList(bool bRefreshFromTarget,bool bRegenerateThumbnails)
```

AST · строки 870–948

```
872 Объявляет — TArray<FName> LayerNames;
873 Объявляет — TArray<ULandscapeLayerInfoObject*> LayerInfoObjs;
874 Объявляет — UMaterialInterface* Material = nullptr;
875 Если (bRefreshFromTarget)
877   Вызывает LayerNames.Reset(ImportLandscape_Layers.Num())
878   Вызывает LayerInfoObjs.Reset(ImportLandscape_Layers.Num())
879   Записывает в Material значение ParentMode->GetTargetLandscapeMaterial()
880   Перебор — for (const TSharedRef<FLandscapeTargetListInfo>& TargetListInfo : ParentMode->GetTargetList())
882     Если ((TargetListInfo->TargetType != ELandscapeToolTargetType::Weightmap) && (TargetListInfo->TargetType != ELandscapeToolTargetType::Visibility))
884       Переходит к следующей итерации — continue;
887     Вызывает LayerNames.Add(TargetListInfo->LayerName)
888     Вызывает LayerInfoObjs.Add(TargetListInfo->LayerInfoObj.Get())
891 Иначе
893   Записывает в Material значение NewLandscape_Material.Get()
894   Записывает в LayerNames значение UE::Landscape::RetrieveTargetLayerNamesFromMaterial(Material)
897 Объявляет — TArray<FLandscapeImportLayer>& LandscapeLayers = bRefreshFromTarget ? ImportLandscape_Layers : NewLandscape_Layers;
898 Объявляет — const TArray<FLandscapeImportLayer> OldLayersList = MoveTemp(LandscapeLayers);
899 Вызывает LandscapeLayers.Reset(LayerNames.Num())
902 Объявляет — FMaterialUpdateContext MaterialUpdateContext(FMaterialUpdateContext::EOptions::Default & ~FMaterialUpdateContext::EOptions::RecreateRenderStates);
903 Цикл — for (int32 i = 0; i < LayerNames.Num(); i++)
905   Объявляет — const FName& LayerName = LayerNames[i];
907   Если (!LayerName.IsNone())
909     Объявляет — bool bFound = false;
910     Объявляет — FLandscapeImportLayer NewImportLayer;
911     Записывает в NewImportLayer.ImportResult значение ELandscapeImportResult::Success
912     Записывает в NewImportLayer.ErrorMessage значение FText()
914     Цикл — for (int32 j = 0; j < OldLayersList.Num(); j++)
916       Если (OldLayersList[j].LayerName == LayerName)
918         Записывает в NewImportLayer значение OldLayersList[j]
919         Записывает в bFound значение true
920         Выходит из ближайшего цикла или switch — break;
924     Если (bFound && !bRegenerateThumbnails)
926       Если ((NewImportLayer.ThumbnailMIC != nullptr) && (NewImportLayer.ThumbnailMIC->Parent != Material))
928         Вызывает NewImportLayer.ThumbnailMIC->SetParentEditorOnly(Material)
929         Вызывает MaterialUpdateContext.AddMaterialInterface(NewImportLayer.ThumbnailMIC)
932     Иначе
934       Записывает в NewImportLayer.LayerName значение LayerName
935       Записывает в NewImportLayer.ThumbnailMIC значение UE::Landscape::CreateLandscapeLayerThumbnailMIC(MaterialUpdateContext, Material, LayerName)
938     Если (bRefreshFromTarget)
940       Записывает в NewImportLayer.LayerInfo значение LayerInfoObjs[i]
943     Вызывает RefreshLayerImport(NewImportLayer)
945     Вызывает LandscapeLayers.Add(MoveTemp(NewImportLayer))
```

<a id="sym-1050904"></a>

## ULandscapeEditorObject::AutoFillTargetLayers

Source/Editor/LandscapeEditor/Private/LandscapeEditorObject.cpp, строка 950 · function

```
void ULandscapeEditorObject::AutoFillTargetLayers(const FString & DefaultTargetLayerAssetPath,const bool bCreateAssetForEmptyLayers)
```

AST · строки 950–976

```
952 Перебор — for (FLandscapeImportLayer& NewLayer : NewLandscape_Layers)
954   Если (const TOptional<FAssetData> AssetData = LandscapeEditorUtils::FindLandscapeTargetLayerInfoAsset(NewLayer.LayerName, DefaultTargetLayerAssetPath); AssetData.IsSet())
957     Записывает в NewLayer.LayerInfo значение CastChecked<ULandscapeLayerInfoObject>(AssetData->GetAsset())
959   Иначе
959     Если (bCreateAssetForEmptyLayers)
962       Объявляет — ULandscapeLayerInfoObject* LayerInfo = UE::Landscape::CreateTargetLayerInfo(NewLayer.LayerName, DefaultTargetLayerAssetPath);
963       Если (LayerInfo == nullptr)
965         Переходит к следующей итерации — continue;
968       Записывает в NewLayer.LayerInfo значение LayerInfo
971       Объявляет — TArray<UObject*> Objects;
972       Вызывает Objects.Add(LayerInfo)
973       Вызывает GEditor->SyncBrowserToObjects(Objects)
```

<a id="sym-1050905"></a>

## ULandscapeEditorObject::UpdateComponentLayerAllowList

Source/Editor/LandscapeEditor/Private/LandscapeEditorObject.cpp, строка 978 · function

```
void ULandscapeEditorObject::UpdateComponentLayerAllowList()
```

AST · строки 978–984

```
980 Если (ParentMode && ParentMode->CurrentToolTarget.LandscapeInfo.IsValid())
982   Вызывает ParentMode->CurrentToolTarget.LandscapeInfo->UpdateComponentLayerAllowList()
```

<a id="sym-1050906"></a>

## ULandscapeEditorObject::UpdateTargetLayerDisplayOrder

Source/Editor/LandscapeEditor/Private/LandscapeEditorObject.cpp, строка 986 · function

```
void ULandscapeEditorObject::UpdateTargetLayerDisplayOrder()
```

AST · строки 986–992

```
988 Если (ParentMode != nullptr)
990   Вызывает ParentMode->UpdateTargetLayerDisplayOrder(TargetDisplayOrder, bTargetDisplayOrdersAscending)
```

<a id="sym-1050907"></a>

## ULandscapeEditorObject::GetCurrentToolStrength

Source/Editor/LandscapeEditor/Private/LandscapeEditorObject.cpp, строка 994 · function

```
float ULandscapeEditorObject::GetCurrentToolStrength() const
```

AST · строки 994–1001

```
996 Если (IsWeightmapTarget())
998   Возвращает PaintToolStrength
1000 Возвращает ToolStrength
```

<a id="sym-1050908"></a>

## ULandscapeEditorObject::SetCurrentToolStrength

Source/Editor/LandscapeEditor/Private/LandscapeEditorObject.cpp, строка 1003 · function

```
void ULandscapeEditorObject::SetCurrentToolStrength(float NewToolStrength)
```

AST · строки 1003–1013

```
1005 Если (IsWeightmapTarget())
1007   Записывает в PaintToolStrength значение NewToolStrength
1009 Иначе
1011   Записывает в ToolStrength значение NewToolStrength
```

<a id="sym-1050909"></a>

## ULandscapeEditorObject::GetCurrentToolBrushRadius

Source/Editor/LandscapeEditor/Private/LandscapeEditorObject.cpp, строка 1015 · function

```
float ULandscapeEditorObject::GetCurrentToolBrushRadius() const
```

AST · строки 1015–1024

```
1017 Если (IsWeightmapTarget())
1019   Возвращает PaintBrushRadius
1021 Возвращает BrushRadius
```

<a id="sym-1050910"></a>

## ULandscapeEditorObject::SetCurrentToolBrushRadius

Source/Editor/LandscapeEditor/Private/LandscapeEditorObject.cpp, строка 1026 · function

```
void ULandscapeEditorObject::SetCurrentToolBrushRadius(float NewBrushStrength)
```

AST · строки 1026–1036

```
1028 Если (IsWeightmapTarget())
1030   Записывает в PaintBrushRadius значение NewBrushStrength
1032 Иначе
1034   Записывает в BrushRadius значение NewBrushStrength
```

<a id="sym-1050911"></a>

## ULandscapeEditorObject::GetCurrentToolBrushFalloff

Source/Editor/LandscapeEditor/Private/LandscapeEditorObject.cpp, строка 1038 · function

```
float ULandscapeEditorObject::GetCurrentToolBrushFalloff() const
```

AST · строки 1038–1047

```
1040 Если (IsWeightmapTarget())
1042   Возвращает PaintBrushFalloff
1045 Возвращает BrushFalloff
```

<a id="sym-1050912"></a>

## ULandscapeEditorObject::SetCurrentToolBrushFalloff

Source/Editor/LandscapeEditor/Private/LandscapeEditorObject.cpp, строка 1049 · function

```
void ULandscapeEditorObject::SetCurrentToolBrushFalloff(float NewBrushFalloff)
```

AST · строки 1049–1059

```
1051 Если (IsWeightmapTarget())
1053   Записывает в PaintBrushFalloff значение NewBrushFalloff
1055 Иначе
1057   Записывает в BrushFalloff значение NewBrushFalloff
```

<a id="sym-1050913"></a>

## ULandscapeEditorObject::GetFlattenTarget

Source/Editor/LandscapeEditor/Private/LandscapeEditorObject.cpp, строка 1061 · function

```
float ULandscapeEditorObject::GetFlattenTarget(bool bInReturnPreviewValueIfActive) const
```

AST · строки 1061–1064

```
1063 Возвращает (bFlattenEyeDropperModeActivated && bInReturnPreviewValueIfActive) ? FlattenEyeDropperModeDesiredTarget : FlattenTarget
```

<a id="sym-1050914"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Editor/LandscapeEditor/Private/LandscapeEditorPrivate.h, строка 8 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogLandscapeTools,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1050915"></a>

## LandscapeEditorUtils::GetMaxSizeInComponents

Source/Editor/LandscapeEditor/Private/LandscapeEditorUtils.cpp, строка 30 · function

```
int32 LandscapeEditorUtils::GetMaxSizeInComponents()
```

AST · строки 30–34

```
32 Объявляет — const ULandscapeSettings* Settings = GetDefault<ULandscapeSettings>();
33 Возвращает Settings->MaxComponents
```

<a id="sym-1050916"></a>

## LandscapeEditorUtils::GetImportExportFilename

Source/Editor/LandscapeEditor/Private/LandscapeEditorUtils.cpp, строка 37 · function

```
TOptional<FString> LandscapeEditorUtils::GetImportExportFilename(const FString & InDialogTitle,const FString & InStartPath,const FString & InDialogTypeString,bool bInImporting)
```

AST · строки 37–93

```
39 Объявляет — FString Filename;
40 Объявляет — IDesktopPlatform* DesktopPlatform = FDesktopPlatformModule::Get();
42 Если (DesktopPlatform == nullptr)
44   Возвращает TOptional<FString>()
47 Объявляет — TArray<FString> Filenames;
48 Объявляет — ILandscapeEditorModule& LandscapeEditorModule = FModuleManager::GetModuleChecked<ILandscapeEditorModule>("LandscapeEditor");
49 Объявляет — FEdModeLandscape* LandscapeEdMode = static_cast<FEdModeLandscape*>(GLevelEditorModeTools().GetActiveMode(FBuiltinEditorModes::EM_Landscape));
51 Объявляет — bool bSuccess;
53 Если (bInImporting)
55   Записывает в bSuccess значение DesktopPlatform->OpenFileDialog( FSlateApplication::Get().FindBestParentWindowHandleForDialogs(nullptr), InDialogTitle, InStartPath, TEXT(""), InDialogTypeString, EFileDialogFlags::None, Filenames)
64 Иначе
66   Записывает в bSuccess значение DesktopPlatform->SaveFileDialog( FSlateApplication::Get().FindBestParentWindowHandleForDialogs(nullptr), InDialogTitle, InStartPath, TEXT(""), InDialogTypeString, EFileDialogFlags::None, Filenames)
76 Если (bSuccess)
78   Объявляет — FString TiledFileNamePattern;
80   Если (bInImporting && FLandscapeTiledImage::CheckTiledNamePath(Filenames[0], TiledFileNamePattern) && FMessageDialog::Open(EAppMsgType::YesNo, FText::FromString(FString::Format(TEXT("Use '{0}' Tiled Image?"), { TiledFileNamePattern }))) == EAppReturnType::Yes)
82     Записывает в Filename значение TiledFileNamePattern
84   Иначе
86     Записывает в Filename значение Filenames[0]
91 Возвращает TOptional<FString>(Filename)
```

<a id="sym-1050917"></a>

## LandscapeEditorUtils::SaveLandscapeProxies

Source/Editor/LandscapeEditor/Private/LandscapeEditorUtils.cpp, строка 95 · function

```
void LandscapeEditorUtils::SaveLandscapeProxies(UWorld * World,TArrayView<ALandscapeProxy * > Proxies)
```

AST · строки 95–101

```
98 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(SaveCreatedActors)
99 Объявляет — UWorldPartition::FDisableNonDirtyActorTrackingScope Scope(World->GetWorldPartition(), true);
100 Вызывает LandscapeEditorUtils::SaveObjects(Proxies)
```

<a id="sym-1050918"></a>

## LandscapeEditorUtils::GetLandscapeTargetLayerInfoAssets

Source/Editor/LandscapeEditor/Private/LandscapeEditorUtils.cpp, строка 103 · function

```
TArray<FAssetData> LandscapeEditorUtils::GetLandscapeTargetLayerInfoAssets()
```

AST · строки 103–117

```
105 Объявляет — TArray<FAssetData> LayerInfoAssets;
107 Объявляет — const UClass* AssetClass = ULandscapeLayerInfoObject::StaticClass();
108 Объявляет — const FAssetRegistryModule& AssetRegistryModule = FModuleManager::LoadModuleChecked<FAssetRegistryModule>("AssetRegistry");
109 Объявляет — FARFilter Filter;
110 Объявляет — const FName PackageName = *AssetClass->GetPackage()->GetName();
111 Объявляет — const FName AssetName = AssetClass->GetFName();
113 Вызывает Filter.ClassPaths.Add(FTopLevelAssetPath(PackageName, AssetName))
114 Вызывает AssetRegistryModule.Get().GetAssets(Filter, LayerInfoAssets)
116 Возвращает LayerInfoAssets
```

<a id="sym-1050919"></a>

## LandscapeEditorUtils::FindLandscapeTargetLayerInfoAsset

Source/Editor/LandscapeEditor/Private/LandscapeEditorUtils.cpp, строка 119 · function

```
TOptional<FAssetData> LandscapeEditorUtils::FindLandscapeTargetLayerInfoAsset(const FName & LayerName,const FString & TargetLayerAssetPackagePath)
```

AST · строки 119–147

```
121 Объявляет — TArray<FAssetData> LayerInfoAssets = GetLandscapeTargetLayerInfoAssets();
123 Объявляет — float BestScore = -1.0f;
124 Объявляет — TOptional<FAssetData> BestLayerInfoObj;
126 Перебор — for (const FAssetData& LayerInfoAsset : LayerInfoAssets)
128   Объявляет — const ULandscapeLayerInfoObject* LayerInfo = CastChecked<ULandscapeLayerInfoObject>(LayerInfoAsset.GetAsset());
129   Объявляет — FString CurrentPackagePath = LayerInfoAsset.PackagePath.ToString() + "/";
132   Если (LayerInfo && LayerInfo->GetLayerName() == LayerName && CurrentPackagePath.Contains(TargetLayerAssetPackagePath))
134     Объявляет — float WorstCase = static_cast<float>(TargetLayerAssetPackagePath.Len() + CurrentPackagePath.Len());
135     Записывает в WorstCase значение FMath::Max(WorstCase, 1.f)
137     Объявляет — const float Score = 1.0f - (static_cast<float>(Algo::LevenshteinDistance(TargetLayerAssetPackagePath, CurrentPackagePath)) / WorstCase);
138     Если (Score > BestScore)
140       Записывает в BestScore значение Score
141       Вызывает BestLayerInfoObj.Emplace(LayerInfoAsset)
146 Возвращает BestLayerInfoObj
```

<a id="sym-1050920"></a>

## LandscapeEditorUtils::BuildContextMenuFromCategoryEntryMap

Source/Editor/LandscapeEditor/Private/LandscapeEditorUtils.cpp, строка 149 · function

```
void LandscapeEditorUtils::BuildContextMenuFromCategoryEntryMap(const FEditLayerCategoryToEntryMap & InMap,FMenuBuilder & OutMenuBuilder)
```

AST · строки 149–170

```
151 Перебор — for (const TPair<FName, FEditLayerMenuBlock>& CategoryPair : InMap)
153   Объявляет — const FName& CategoryName = CategoryPair.Key;
154   Объявляет — const TArray<FMenuEntryParams>& MenuEntries = CategoryPair.Value.Entries;
156   Если (MenuEntries.IsEmpty())
158     Переходит к следующей итерации — continue;
161   Вызывает check(!CategoryPair.Value.SectionLabel.IsEmpty())
163   Вызывает OutMenuBuilder.BeginSection(CategoryName, CategoryPair.Value.SectionLabel)
164   Перебор — for (const FMenuEntryParams& Entry : MenuEntries)
166     Вызывает OutMenuBuilder.AddMenuEntry(Entry)
168   Вызывает OutMenuBuilder.EndSection()
```

<a id="sym-1050921"></a>

## FLandscapeHeightmapFileFormat_Png::FLandscapeHeightmapFileFormat_Png

Source/Editor/LandscapeEditor/Private/LandscapeFileFormatPng.cpp, строка 25 · function

```
FLandscapeHeightmapFileFormat_Png::FLandscapeHeightmapFileFormat_Png()
```

AST · строки 25–36

```
33 Записывает в FileTypeInfo.Description значение LOCTEXT("FileFormatPng_HeightmapDesc", "Heightmap .png files")
34 Вызывает FileTypeInfo.Extensions.Add(".png")
35 Записывает в FileTypeInfo.bSupportsExport значение true
```

<a id="sym-1050922"></a>

## FLandscapeHeightmapFileFormat_Png::Validate

Source/Editor/LandscapeEditor/Private/LandscapeFileFormatPng.cpp, строка 38 · function

```
FLandscapeFileInfo FLandscapeHeightmapFileFormat_Png::Validate(const TCHAR * HeightmapFilename,FName LayerName) const
```

AST · строки 38–92

```
40 Объявляет — FLandscapeFileInfo Result;
42 Объявляет — FImage Image;
43 Если ( !FImageUtils::LoadImage(HeightmapFilename,Image) )
45   Записывает в Result.ResultCode значение ELandscapeImportResult::Error
46   Записывает в Result.ErrorMessage значение LOCTEXT("Import_HeightmapFileReadError", "Error reading heightmap file")
47   Возвращает Result
51 Если ( Image.SizeX <= 0 || Image.SizeY <= 0)
53   Записывает в Result.ResultCode значение ELandscapeImportResult::Error
54   Записывает в Result.ErrorMessage значение LOCTEXT("Import_HeightmapFileCorruptPng", "The heightmap file cannot be read (corrupt png?)")
55   Возвращает Result
58 Объявляет — FLandscapeFileResolution ImportResolution;
59 Записывает в ImportResolution.Width значение Image.SizeX
60 Записывает в ImportResolution.Height значение Image.SizeY
61 Вызывает Result.PossibleResolutions.Add(ImportResolution)
63 Если ( ERawImageFormat::NumChannels(Image.Format) != 1 )
68   Записывает в Result.ResultCode значение ELandscapeImportResult::Warning
69   Записывает в Result.ErrorMessage значение LOCTEXT("Import_HeightmapFileColorPng", "The imported layer is not Grayscale. Results in-Editor will not be consistent with the source file.")
72 Если ( Result.ResultCode != ELandscapeImportResult::Warning && IsU8Channels(Image.Format) )
74   Записывает в Result.ResultCode значение ELandscapeImportResult::Warning
75   Записывает в Result.ErrorMessage значение LOCTEXT("Import_HeightmapFileLowBitDepth", "The heightmap file appears to be an 8-bit png, 16-bit is preferred. The import *can* continue, but the result may be lower quality than desired.")
91 Возвращает Result
```

<a id="sym-1050923"></a>

## FLandscapeHeightmapFileFormat_Png::Import

Source/Editor/LandscapeEditor/Private/LandscapeFileFormatPng.cpp, строка 94 · function

```
FLandscapeImportData<uint16> FLandscapeHeightmapFileFormat_Png::Import(const TCHAR * HeightmapFilename,FName LayerName,FLandscapeFileResolution ExpectedResolution) const
```

AST · строки 94–130

```
96 Объявляет — FLandscapeImportData<uint16> Result;
98 Объявляет — FImage Image;
99 Если ( !FImageUtils::LoadImage(HeightmapFilename,Image) )
101   Записывает в Result.ResultCode значение ELandscapeImportResult::Error
102   Записывает в Result.ErrorMessage значение LOCTEXT("Import_HeightmapFileReadError", "Error reading heightmap file")
103   Возвращает Result
106 Если (Image.SizeX != ExpectedResolution.Width || Image.SizeY != ExpectedResolution.Height)
108   Записывает в Result.ResultCode значение ELandscapeImportResult::Error
109   Записывает в Result.ErrorMessage значение LOCTEXT("Import_HeightmapResolutionMismatch", "The heightmap file's resolution does not match the requested resolution")
110   Возвращает Result
114 Записывает в Image.GammaSpace значение EGammaSpace::Linear
116 Объявляет — FImageView G16Image;
117 Записывает в G16Image.SizeX значение Image.SizeX
118 Записывает в G16Image.SizeY значение Image.SizeY
119 Записывает в G16Image.NumSlices значение 1
120 Записывает в G16Image.Format значение ERawImageFormat::G16
121 Записывает в G16Image.GammaSpace значение EGammaSpace::Linear
123 Вызывает Result.Data.SetNumUninitialized( G16Image.GetNumPixels() )
124 Записывает в G16Image.RawData значение Result.Data.GetData()
127 Вызывает FImageCore::CopyImage(Image,G16Image)
129 Возвращает Result
```

<a id="sym-1050924"></a>

## FLandscapeHeightmapFileFormat_Png::Export

Source/Editor/LandscapeEditor/Private/LandscapeFileFormatPng.cpp, строка 132 · function

```
void FLandscapeHeightmapFileFormat_Png::Export(const TCHAR * HeightmapFilename,FName LayerName,TArrayView<const uint16> Data,FLandscapeFileResolution DataResolution,FVector Scale) const
```

AST · строки 132–146

```
134 Объявляет — FImageView G16Image;
135 Записывает в G16Image.SizeX значение DataResolution.Width
136 Записывает в G16Image.SizeY значение DataResolution.Height
137 Записывает в G16Image.NumSlices значение 1
138 Записывает в G16Image.Format значение ERawImageFormat::G16
139 Записывает в G16Image.GammaSpace значение EGammaSpace::Linear
140 Записывает в G16Image.RawData значение (void *)Data.GetData()
141 Вызывает check( Data.NumBytes() >= (SIZE_T)G16Image.GetImageSizeBytes() )
143 Вызывает FImageUtils::SaveImageByExtension(HeightmapFilename, G16Image)
```

<a id="sym-1050925"></a>

## FLandscapeWeightmapFileFormat_Png::FLandscapeWeightmapFileFormat_Png

Source/Editor/LandscapeEditor/Private/LandscapeFileFormatPng.cpp, строка 150 · function

```
FLandscapeWeightmapFileFormat_Png::FLandscapeWeightmapFileFormat_Png()
```

AST · строки 150–157

```
154 Записывает в FileTypeInfo.Description значение LOCTEXT("FileFormatPng_WeightmapDesc", "Layer .png files")
155 Вызывает FileTypeInfo.Extensions.Add(".png")
156 Записывает в FileTypeInfo.bSupportsExport значение true
```

<a id="sym-1050926"></a>

## FLandscapeWeightmapFileFormat_Png::Validate

Source/Editor/LandscapeEditor/Private/LandscapeFileFormatPng.cpp, строка 161 · function

```
FLandscapeFileInfo FLandscapeWeightmapFileFormat_Png::Validate(const TCHAR * WeightmapFilename,FName LayerName) const
```

AST · строки 161–200

```
163 Объявляет — FLandscapeFileInfo Result;
165 Объявляет — FImage Image;
166 Если ( !FImageUtils::LoadImage(WeightmapFilename,Image) )
168   Записывает в Result.ResultCode значение ELandscapeImportResult::Error
169   Записывает в Result.ErrorMessage значение LOCTEXT("Import_LayerFileReadError", "Error reading layer file")
170   Возвращает Result
174 Если ( Image.SizeX <= 0 || Image.SizeY <= 0)
176   Записывает в Result.ResultCode значение ELandscapeImportResult::Error
177   Записывает в Result.ErrorMessage значение LOCTEXT("Import_LayerCorruptPng", "The layer file cannot be read (corrupt png?)")
178   Возвращает Result
181 Если ( ERawImageFormat::NumChannels(Image.Format) != 1 )
186   Записывает в Result.ResultCode значение ELandscapeImportResult::Warning
187   Записывает в Result.ErrorMessage значение LOCTEXT("Import_LayerColorPng", "The imported layer is not Grayscale. Results in-Editor will not be consistent with the source file.")
190 Объявляет — FLandscapeFileResolution ImportResolution;
191 Записывает в ImportResolution.Width значение Image.SizeX
192 Записывает в ImportResolution.Height значение Image.SizeY
193 Вызывает Result.PossibleResolutions.Add(ImportResolution)
199 Возвращает Result
```

<a id="sym-1050927"></a>

## FLandscapeWeightmapFileFormat_Png::Import

Source/Editor/LandscapeEditor/Private/LandscapeFileFormatPng.cpp, строка 202 · function

```
FLandscapeImportData<uint8> FLandscapeWeightmapFileFormat_Png::Import(const TCHAR * WeightmapFilename,FName LayerName,FLandscapeFileResolution ExpectedResolution) const
```

AST · строки 202–238

```
204 Объявляет — FLandscapeImportData<uint8> Result;
206 Объявляет — FImage Image;
207 Если ( !FImageUtils::LoadImage(WeightmapFilename,Image) )
209   Записывает в Result.ResultCode значение ELandscapeImportResult::Error
210   Записывает в Result.ErrorMessage значение LOCTEXT("Import_LayerFileReadError", "Error reading layer file")
211   Возвращает Result
214 Если (Image.SizeX != ExpectedResolution.Width || Image.SizeY != ExpectedResolution.Height)
216   Записывает в Result.ResultCode значение ELandscapeImportResult::Error
217   Записывает в Result.ErrorMessage значение LOCTEXT("Import_LayerResolutionMismatch", "The layer file's resolution does not match the requested resolution")
218   Возвращает Result
222 Записывает в Image.GammaSpace значение EGammaSpace::Linear
224 Объявляет — FImageView G8Image;
225 Записывает в G8Image.SizeX значение Image.SizeX
226 Записывает в G8Image.SizeY значение Image.SizeY
227 Записывает в G8Image.NumSlices значение 1
228 Записывает в G8Image.Format значение ERawImageFormat::G8
229 Записывает в G8Image.GammaSpace значение EGammaSpace::Linear
231 Вызывает Result.Data.SetNumUninitialized( G8Image.GetNumPixels() )
232 Записывает в G8Image.RawData значение Result.Data.GetData()
235 Вызывает FImageCore::CopyImage(Image,G8Image)
237 Возвращает Result
```

<a id="sym-1050928"></a>

## FLandscapeWeightmapFileFormat_Png::Export

Source/Editor/LandscapeEditor/Private/LandscapeFileFormatPng.cpp, строка 240 · function

```
void FLandscapeWeightmapFileFormat_Png::Export(const TCHAR * WeightmapFilename,FName LayerName,TArrayView<const uint8> Data,FLandscapeFileResolution DataResolution,FVector Scale) const
```

AST · строки 240–253

```
242 Объявляет — FImageView G8Image;
243 Записывает в G8Image.SizeX значение DataResolution.Width
244 Записывает в G8Image.SizeY значение DataResolution.Height
245 Записывает в G8Image.NumSlices значение 1
246 Записывает в G8Image.Format значение ERawImageFormat::G8
247 Записывает в G8Image.GammaSpace значение EGammaSpace::Linear
248 Записывает в G8Image.RawData значение (void *)Data.GetData()
249 Вызывает check( Data.NumBytes() >= (SIZE_T)G8Image.GetImageSizeBytes() )
251 Вызывает FImageUtils::SaveImageByExtension(WeightmapFilename, G8Image)
```

<a id="sym-1050929"></a>

## FLandscapeHeightmapFileFormat_Png::FLandscapeHeightmapFileFormat_Png

Source/Editor/LandscapeEditor/Private/LandscapeFileFormatPng.h, строка 17 · prototype

```
FLandscapeHeightmapFileFormat_Png::FLandscapeHeightmapFileFormat_Png()
```

[Разбор связанной реализации](symbols-1051.md#sym-1050921)

<a id="sym-1050930"></a>

## FLandscapeHeightmapFileFormat_Png::GetInfo

Source/Editor/LandscapeEditor/Private/LandscapeFileFormatPng.h, строка 19 · function

```
const FLandscapeFileTypeInfo & FLandscapeHeightmapFileFormat_Png::GetInfo() const
```

Границы Ctags · строки 19–22

```
21 Возвращает FileTypeInfo
```

<a id="sym-1050931"></a>

## FLandscapeHeightmapFileFormat_Png::Validate

Source/Editor/LandscapeEditor/Private/LandscapeFileFormatPng.h, строка 24 · prototype

```
FLandscapeFileInfo FLandscapeHeightmapFileFormat_Png::Validate(const TCHAR * HeightmapFilename,FName LayerName) const
```

[Разбор связанной реализации](symbols-1051.md#sym-1050922)

<a id="sym-1050932"></a>

## FLandscapeHeightmapFileFormat_Png::Import

Source/Editor/LandscapeEditor/Private/LandscapeFileFormatPng.h, строка 25 · prototype

```
FLandscapeImportData<uint16> FLandscapeHeightmapFileFormat_Png::Import(const TCHAR * HeightmapFilename,FName LayerName,FLandscapeFileResolution ExpectedResolution) const
```

[Разбор связанной реализации](symbols-1051.md#sym-1050923)

<a id="sym-1050933"></a>

## FLandscapeHeightmapFileFormat_Png::Export

Source/Editor/LandscapeEditor/Private/LandscapeFileFormatPng.h, строка 26 · prototype

```
void FLandscapeHeightmapFileFormat_Png::Export(const TCHAR * HeightmapFilename,FName LayerName,TArrayView<const uint16> Data,FLandscapeFileResolution DataResolution,FVector Scale) const
```

[Разбор связанной реализации](symbols-1051.md#sym-1050924)

<a id="sym-1050934"></a>

## FLandscapeWeightmapFileFormat_Png::FLandscapeWeightmapFileFormat_Png

Source/Editor/LandscapeEditor/Private/LandscapeFileFormatPng.h, строка 37 · prototype

```
FLandscapeWeightmapFileFormat_Png::FLandscapeWeightmapFileFormat_Png()
```

[Разбор связанной реализации](symbols-1051.md#sym-1050925)

<a id="sym-1050935"></a>

## FLandscapeWeightmapFileFormat_Png::GetInfo

Source/Editor/LandscapeEditor/Private/LandscapeFileFormatPng.h, строка 39 · function

```
const FLandscapeFileTypeInfo & FLandscapeWeightmapFileFormat_Png::GetInfo() const
```

Границы Ctags · строки 39–42

```
41 Возвращает FileTypeInfo
```

<a id="sym-1050936"></a>

## FLandscapeWeightmapFileFormat_Png::Validate

Source/Editor/LandscapeEditor/Private/LandscapeFileFormatPng.h, строка 44 · prototype

```
FLandscapeFileInfo FLandscapeWeightmapFileFormat_Png::Validate(const TCHAR * WeightmapFilename,FName LayerName) const
```

[Разбор связанной реализации](symbols-1051.md#sym-1050926)

<a id="sym-1050937"></a>

## FLandscapeWeightmapFileFormat_Png::Import

Source/Editor/LandscapeEditor/Private/LandscapeFileFormatPng.h, строка 45 · prototype

```
FLandscapeImportData<uint8> FLandscapeWeightmapFileFormat_Png::Import(const TCHAR * WeightmapFilename,FName LayerName,FLandscapeFileResolution ExpectedResolution) const
```

[Разбор связанной реализации](symbols-1051.md#sym-1050927)

<a id="sym-1050938"></a>

## FLandscapeWeightmapFileFormat_Png::Export

Source/Editor/LandscapeEditor/Private/LandscapeFileFormatPng.h, строка 46 · prototype

```
void FLandscapeWeightmapFileFormat_Png::Export(const TCHAR * WeightmapFilename,FName LayerName,TArrayView<const uint8> Data,FLandscapeFileResolution DataResolution,FVector Scale) const
```

[Разбор связанной реализации](symbols-1051.md#sym-1050928)

<a id="sym-1050939"></a>

## __anona82773f50111::WriteMetaData

Source/Editor/LandscapeEditor/Private/LandscapeFileFormatRaw.cpp, строка 24 · function

```
void __anona82773f50111::WriteMetaData(const TCHAR * InMapFilename,FLandscapeFileResolution InDataResolution,int32 InBitsPerPixel)
```

AST · строки 24–39

```
26 Объявляет — FString RawMetadataFilename = FPaths::SetExtension(InMapFilename, ".json");
27 Объявляет — FString JsonStr;
29 Объявляет — TSharedRef<TJsonWriter<TCHAR>> JsonWriter = TJsonWriterFactory<TCHAR>::Create(&JsonStr);
30 Объявляет — TSharedRef<FJsonObject> JsonObject = MakeShareable(new FJsonObject);
30 Операция — ;
31 Вызывает JsonObject->SetField(TEXT("width"), MakeShared<FJsonValueNumber>(InDataResolution.Width))
32 Вызывает JsonObject->SetField(TEXT("height"), MakeShared<FJsonValueNumber>(InDataResolution.Height))
33 Вызывает JsonObject->SetField(TEXT("bpp"), MakeShared<FJsonValueNumber>(InBitsPerPixel))
35 Если (FJsonSerializer::Serialize<TCHAR>(JsonObject, JsonWriter))
37   Вызывает FFileHelper::SaveStringToFile(JsonStr, *RawMetadataFilename)
```

<a id="sym-1050940"></a>

## GetRawResolution

Source/Editor/LandscapeEditor/Private/LandscapeFileFormatRaw.cpp, строка 42 · function

```
bool GetRawResolution(const TCHAR * InFilename,FLandscapeFileResolution & OutResolution,int32 & OutBitsPerPixel)
```

AST · строки 42–92

```
44 Объявляет — FString Extension = FPaths::GetExtension(InFilename);
45 Объявляет — FString RawMetadataFilename = FPaths::SetExtension(InFilename, ".json");
47 Записывает в OutBitsPerPixel значение 0
49 Если (FPaths::FileExists(RawMetadataFilename))
51   Объявляет — FString JsonStr;
52   Вызывает FFileHelper::LoadFileToString(JsonStr, *RawMetadataFilename)
53   Объявляет — TSharedRef<TJsonReader<TCHAR>> JsonReader = TJsonReaderFactory<TCHAR>::Create(JsonStr);
54   Объявляет — TSharedPtr<FJsonObject> JsonObject;
55   Если (FJsonSerializer::Deserialize(JsonReader, JsonObject))
57     Записывает в OutResolution.Width значение JsonObject->GetIntegerField(TEXT("width"))
58     Записывает в OutResolution.Height значение JsonObject->GetIntegerField(TEXT("height"))
60     Записывает в OutBitsPerPixel значение JsonObject->GetIntegerField(TEXT("bpp"))
62     Возвращает true
65   Возвращает false
68 Объявляет — const bool bIs16Bit = Extension == FString(TEXT("r16"));
69 Объявляет — const bool bIs8Bit = Extension == FString(TEXT("r8"));
71 Если (!(bIs16Bit || bIs8Bit))
73   Возвращает false
76 Объявляет — const int32 BytesPerPixel = bIs16Bit ? 2 : 1;
77 Объявляет — int64 FileSize = IFileManager::Get().FileSize(InFilename);
79 Объявляет — const int64 NumPixels = FileSize / BytesPerPixel;
80 Объявляет — const uint32 Dimension = FMath::TruncToInt32(FMath::Sqrt(static_cast<double>(NumPixels)));
81 Если (Dimension * Dimension == NumPixels)
83   Записывает в OutResolution.Width значение Dimension
84   Записывает в OutResolution.Height значение Dimension
86   Записывает в OutBitsPerPixel значение BytesPerPixel * 8
88   Возвращает true
91 Возвращает false
```

<a id="sym-1050941"></a>

## FLandscapeHeightmapFileFormat_Raw::FLandscapeHeightmapFileFormat_Raw

Source/Editor/LandscapeEditor/Private/LandscapeFileFormatRaw.cpp, строка 94 · function

```
FLandscapeHeightmapFileFormat_Raw::FLandscapeHeightmapFileFormat_Raw()
```

AST · строки 94–100

```
96 Записывает в FileTypeInfo.Description значение LOCTEXT("FileFormatRaw_HeightmapDesc", "Heightmap .r16/.raw files")
97 Вызывает FileTypeInfo.Extensions.Add(".r16")
98 Вызывает FileTypeInfo.Extensions.Add(".raw")
99 Записывает в FileTypeInfo.bSupportsExport значение true
```

<a id="sym-1050942"></a>

## FLandscapeHeightmapFileFormat_Raw::Validate

Source/Editor/LandscapeEditor/Private/LandscapeFileFormatRaw.cpp, строка 102 · function

```
FLandscapeFileInfo FLandscapeHeightmapFileFormat_Raw::Validate(const TCHAR * HeightmapFilename,FName LayerName) const
```

AST · строки 102–151

```
104 Объявляет — FLandscapeFileInfo Result;
106 Объявляет — int64 ImportFileSize = IFileManager::Get().FileSize(HeightmapFilename);
108 Если (ImportFileSize < 0)
110   Записывает в Result.ResultCode значение ELandscapeImportResult::Error
111   Записывает в Result.ErrorMessage значение LOCTEXT("Import_HeightmapFileReadError", "Error reading heightmap file")
113 Иначе
113   Если (ImportFileSize == 0 || ImportFileSize % 2 != 0)
115     Записывает в Result.ResultCode значение ELandscapeImportResult::Error
116     Записывает в Result.ErrorMessage значение LOCTEXT("Import_HeightmapFileInvalidSizeNot16bit", "The heightmap file has an invalid size (possibly not 16-bit?)")
118   Иначе
120     Объявляет — FLandscapeFileResolution Resolution;
121     Объявляет — int32 BitsPerPixel;
122     Если (GetRawResolution(HeightmapFilename, Resolution, BitsPerPixel))
124       Если (BitsPerPixel != 16)
126         Записывает в Result.ResultCode значение ELandscapeImportResult::Error
127         Записывает в Result.ErrorMessage значение LOCTEXT("Import_HeightmapFileBitsPerPixel", "Height file has an invalid number of bits per pixel")
129       Иначе
131         Записывает в Result.PossibleResolutions значение { Resolution }
134     Иначе
136       Если (BitsPerPixel == 0)
138         Записывает в Result.ResultCode значение ELandscapeImportResult::Error
139         Записывает в Result.ErrorMessage значение LOCTEXT("Import_RawFileInvalidExtension", "The file bit depth unknown bit depth use .r16 (height) or .r8 (weight)")
141       Иначе
143         Записывает в Result.ResultCode значение ELandscapeImportResult::Error
144         Записывает в Result.ErrorMessage значение LOCTEXT("Import_HeightmapFileInvalidSize", "The heightmap file has an invalid size (possibly not 16-bit?)")
150 Возвращает Result
```

<a id="sym-1050943"></a>

## FLandscapeHeightmapFileFormat_Raw::Import

Source/Editor/LandscapeEditor/Private/LandscapeFileFormatRaw.cpp, строка 153 · function

```
FLandscapeImportData<uint16> FLandscapeHeightmapFileFormat_Raw::Import(const TCHAR * HeightmapFilename,FName LayerName,FLandscapeFileResolution ExpectedResolution) const
```

AST · строки 153–176

```
155 Объявляет — FLandscapeImportData<uint16> Result;
157 Объявляет — TArray<uint8> TempData;
158 Если (!FFileHelper::LoadFileToArray(TempData, HeightmapFilename, FILEREAD_Silent))
160   Записывает в Result.ResultCode значение ELandscapeImportResult::Error
161   Записывает в Result.ErrorMessage значение LOCTEXT("Import_HeightmapFileReadError", "Error reading heightmap file")
163 Иначе
163   Если (TempData.Num() != (ExpectedResolution.Width * ExpectedResolution.Height * 2))
165     Записывает в Result.ResultCode значение ELandscapeImportResult::Error
166     Записывает в Result.ErrorMessage значение LOCTEXT("Import_HeightmapResolutionMismatch", "The heightmap file's resolution does not match the requested resolution")
168   Иначе
170     Вызывает Result.Data.Empty(ExpectedResolution.Width * ExpectedResolution.Height)
171     Вызывает Result.Data.AddUninitialized(ExpectedResolution.Width * ExpectedResolution.Height)
172     Вызывает FMemory::Memcpy(Result.Data.GetData(), TempData.GetData(), ExpectedResolution.Width * ExpectedResolution.Height * 2)
175 Возвращает Result
```

<a id="sym-1050944"></a>

## FLandscapeHeightmapFileFormat_Raw::Export

Source/Editor/LandscapeEditor/Private/LandscapeFileFormatRaw.cpp, строка 178 · function

```
void FLandscapeHeightmapFileFormat_Raw::Export(const TCHAR * HeightmapFilename,FName LayerName,TArrayView<const uint16> Data,FLandscapeFileResolution DataResolution,FVector Scale) const
```

AST · строки 178–194

```
180 Объявляет — TArray<uint8> TempData;
181 Вызывает TempData.Empty(DataResolution.Width * DataResolution.Height * 2)
182 Вызывает TempData.AddUninitialized(DataResolution.Width * DataResolution.Height * 2)
183 Вызывает FMemory::Memcpy(TempData.GetData(), Data.GetData(), DataResolution.Width * DataResolution.Height * 2)
185 Если (FFileHelper::SaveArrayToFile(TempData, HeightmapFilename))
187   Объявляет — FString Extension = FPaths::GetExtension(HeightmapFilename);
189   Если (Extension == "raw")
191     Вызывает WriteMetaData(HeightmapFilename, DataResolution, 16)
```

<a id="sym-1050945"></a>

## FLandscapeWeightmapFileFormat_Raw::FLandscapeWeightmapFileFormat_Raw

Source/Editor/LandscapeEditor/Private/LandscapeFileFormatRaw.cpp, строка 198 · function

```
FLandscapeWeightmapFileFormat_Raw::FLandscapeWeightmapFileFormat_Raw()
```

AST · строки 198–204

```
200 Записывает в FileTypeInfo.Description значение LOCTEXT("FileFormatRaw_WeightmapDesc", "Layer .r8/.raw files")
201 Вызывает FileTypeInfo.Extensions.Add(".r8")
202 Вызывает FileTypeInfo.Extensions.Add(".raw")
203 Записывает в FileTypeInfo.bSupportsExport значение true
```

<a id="sym-1050946"></a>

## FLandscapeWeightmapFileFormat_Raw::Validate

Source/Editor/LandscapeEditor/Private/LandscapeFileFormatRaw.cpp, строка 206 · function

```
FLandscapeFileInfo FLandscapeWeightmapFileFormat_Raw::Validate(const TCHAR * WeightmapFilename,FName LayerName) const
```

AST · строки 206–250

```
208 Объявляет — FLandscapeFileInfo Result;
210 Объявляет — int64 ImportFileSize = IFileManager::Get().FileSize(WeightmapFilename);
212 Если (ImportFileSize < 0)
214   Записывает в Result.ResultCode значение ELandscapeImportResult::Error
215   Записывает в Result.ErrorMessage значение LOCTEXT("Import_LayerFileReadError", "Error reading layer file")
217 Иначе
219   Объявляет — FLandscapeFileResolution Resolution;
220   Объявляет — int32 BitsPerPixel;
221   Если (GetRawResolution(WeightmapFilename, Resolution, BitsPerPixel))
223     Если (BitsPerPixel != 8)
225       Записывает в Result.ResultCode значение ELandscapeImportResult::Error
226       Записывает в Result.ErrorMessage значение LOCTEXT("Import_WeightmapFileBitsPerPixel", "Weightmap file has an invalid number of bits per pixel")
229     Иначе
231       Записывает в Result.PossibleResolutions значение { Resolution }
234   Иначе
236     Если (BitsPerPixel == 0)
238       Записывает в Result.ResultCode значение ELandscapeImportResult::Error
239       Записывает в Result.ErrorMessage значение LOCTEXT("Import_RawFileInvalidExtension", "The file bit depth unknown bit depth use .r16 (height) or .r8 (weight)")
241     Иначе
243       Записывает в Result.ResultCode значение ELandscapeImportResult::Error
244       Записывает в Result.ErrorMessage значение LOCTEXT("Import_WeightmapFileInvalidSize", "The layer file has an invalid size")
249 Возвращает Result
```

<a id="sym-1050947"></a>

## FLandscapeWeightmapFileFormat_Raw::Import

Source/Editor/LandscapeEditor/Private/LandscapeFileFormatRaw.cpp, строка 252 · function

```
FLandscapeImportData<uint8> FLandscapeWeightmapFileFormat_Raw::Import(const TCHAR * WeightmapFilename,FName LayerName,FLandscapeFileResolution ExpectedResolution) const
```

AST · строки 252–273

```
254 Объявляет — FLandscapeImportData<uint8> Result;
256 Объявляет — TArray<uint8> TempData;
257 Если (!FFileHelper::LoadFileToArray(TempData, WeightmapFilename, FILEREAD_Silent))
259   Записывает в Result.ResultCode значение ELandscapeImportResult::Error
260   Записывает в Result.ErrorMessage значение LOCTEXT("Import_LayerFileReadError", "Error reading layer file")
262 Иначе
262   Если (TempData.Num() != (ExpectedResolution.Width * ExpectedResolution.Height))
264     Записывает в Result.ResultCode значение ELandscapeImportResult::Error
265     Записывает в Result.ErrorMessage значение LOCTEXT("Import_LayerResolutionMismatch", "The layer file's resolution does not match the requested resolution")
267   Иначе
269     Записывает в Result.Data значение MoveTemp(TempData)
272 Возвращает Result
```

<a id="sym-1050948"></a>

## FLandscapeWeightmapFileFormat_Raw::Export

Source/Editor/LandscapeEditor/Private/LandscapeFileFormatRaw.cpp, строка 275 · function

```
void FLandscapeWeightmapFileFormat_Raw::Export(const TCHAR * WeightmapFilename,FName LayerName,TArrayView<const uint8> Data,FLandscapeFileResolution DataResolution,FVector Scale) const
```

AST · строки 275–286

```
277 Если (FFileHelper::SaveArrayToFile(Data, WeightmapFilename))
279   Объявляет — FString Extension = FPaths::GetExtension(WeightmapFilename);
281   Если (Extension == "raw")
283     Вызывает WriteMetaData(WeightmapFilename, DataResolution, 8)
```

<a id="sym-1050949"></a>

## FLandscapeHeightmapFileFormat_Raw::FLandscapeHeightmapFileFormat_Raw

Source/Editor/LandscapeEditor/Private/LandscapeFileFormatRaw.h, строка 17 · prototype

```
FLandscapeHeightmapFileFormat_Raw::FLandscapeHeightmapFileFormat_Raw()
```

[Разбор связанной реализации](symbols-1051.md#sym-1050941)

<a id="sym-1050950"></a>

## FLandscapeHeightmapFileFormat_Raw::GetInfo

Source/Editor/LandscapeEditor/Private/LandscapeFileFormatRaw.h, строка 19 · function

```
const FLandscapeFileTypeInfo & FLandscapeHeightmapFileFormat_Raw::GetInfo() const
```

Границы Ctags · строки 19–22

```
21 Возвращает FileTypeInfo
```

<a id="sym-1050951"></a>

## FLandscapeHeightmapFileFormat_Raw::Validate

Source/Editor/LandscapeEditor/Private/LandscapeFileFormatRaw.h, строка 24 · prototype

```
FLandscapeFileInfo FLandscapeHeightmapFileFormat_Raw::Validate(const TCHAR * HeightmapFilename,FName LayerName) const
```

[Разбор связанной реализации](symbols-1051.md#sym-1050942)

<a id="sym-1050952"></a>

## FLandscapeHeightmapFileFormat_Raw::Import

Source/Editor/LandscapeEditor/Private/LandscapeFileFormatRaw.h, строка 25 · prototype

```
FLandscapeImportData<uint16> FLandscapeHeightmapFileFormat_Raw::Import(const TCHAR * HeightmapFilename,FName LayerName,FLandscapeFileResolution ExpectedResolution) const
```

[Разбор связанной реализации](symbols-1051.md#sym-1050943)

<a id="sym-1050953"></a>

## FLandscapeHeightmapFileFormat_Raw::Export

Source/Editor/LandscapeEditor/Private/LandscapeFileFormatRaw.h, строка 26 · prototype

```
void FLandscapeHeightmapFileFormat_Raw::Export(const TCHAR * HeightmapFilename,FName LayerName,TArrayView<const uint16> Data,FLandscapeFileResolution DataResolution,FVector Scale) const
```

[Разбор связанной реализации](symbols-1051.md#sym-1050944)

<a id="sym-1050954"></a>

## FLandscapeWeightmapFileFormat_Raw::FLandscapeWeightmapFileFormat_Raw

Source/Editor/LandscapeEditor/Private/LandscapeFileFormatRaw.h, строка 37 · prototype

```
FLandscapeWeightmapFileFormat_Raw::FLandscapeWeightmapFileFormat_Raw()
```

[Разбор связанной реализации](symbols-1051.md#sym-1050945)

<a id="sym-1050955"></a>

## FLandscapeWeightmapFileFormat_Raw::GetInfo

Source/Editor/LandscapeEditor/Private/LandscapeFileFormatRaw.h, строка 39 · function

```
const FLandscapeFileTypeInfo & FLandscapeWeightmapFileFormat_Raw::GetInfo() const
```

Границы Ctags · строки 39–42

```
41 Возвращает FileTypeInfo
```

<a id="sym-1050956"></a>

## FLandscapeWeightmapFileFormat_Raw::Validate

Source/Editor/LandscapeEditor/Private/LandscapeFileFormatRaw.h, строка 44 · prototype

```
FLandscapeFileInfo FLandscapeWeightmapFileFormat_Raw::Validate(const TCHAR * WeightmapFilename,FName LayerName) const
```

[Разбор связанной реализации](symbols-1051.md#sym-1050946)

<a id="sym-1050957"></a>

## FLandscapeWeightmapFileFormat_Raw::Import

Source/Editor/LandscapeEditor/Private/LandscapeFileFormatRaw.h, строка 45 · prototype

```
FLandscapeImportData<uint8> FLandscapeWeightmapFileFormat_Raw::Import(const TCHAR * WeightmapFilename,FName LayerName,FLandscapeFileResolution ExpectedResolution) const
```

[Разбор связанной реализации](symbols-1051.md#sym-1050947)

<a id="sym-1050958"></a>

## FLandscapeWeightmapFileFormat_Raw::Export

Source/Editor/LandscapeEditor/Private/LandscapeFileFormatRaw.h, строка 46 · prototype

```
void FLandscapeWeightmapFileFormat_Raw::Export(const TCHAR * WeightmapFilename,FName Layername,TArrayView<const uint8> Data,FLandscapeFileResolution DataResolution,FVector Scale) const
```

[Разбор связанной реализации](symbols-1051.md#sym-1050948)

<a id="sym-1050959"></a>

## FLandscapeGrassTypeDetails::MakeInstance

Source/Editor/LandscapeEditor/Private/LandscapeGrassTypeDetails.cpp, строка 39 · function

```
TSharedRef<IDetailCustomization> FLandscapeGrassTypeDetails::MakeInstance()
```

Возвращает результат MakeShareable с аргументами new FLandscapeGrassTypeDetails. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 39–42

```
41 Возвращает MakeShareable(new FLandscapeGrassTypeDetails)
```

<a id="sym-1050960"></a>

## FLandscapeGrassTypeDetails::~FLandscapeGrassTypeDetails

Source/Editor/LandscapeEditor/Private/LandscapeGrassTypeDetails.cpp, строка 44 · function

```
FLandscapeGrassTypeDetails::~FLandscapeGrassTypeDetails()
```

AST · строки 44–46

```
45 Пустое тело функции.
```

<a id="sym-1050961"></a>

## FLandscapeGrassTypeDetails::CustomizeDetails

Source/Editor/LandscapeEditor/Private/LandscapeGrassTypeDetails.cpp, строка 48 · function

```
void FLandscapeGrassTypeDetails::CustomizeDetails(IDetailLayoutBuilder & DetailLayout)
```

AST · строки 48–108

```
50 Если (GShowBothPerQualityAndPerPlaformProperties)
52   Завершает вызов без значения
55 Объявляет — TArray<TWeakObjectPtr<UObject>> Objects;
56 Вызывает DetailLayout.GetObjectsBeingCustomized(Objects)
58 Объявляет — const TArray<FName> PerPlatformProperties = { GET_MEMBER_NAME_CHECKED(FGrassVariety, GrassDensity), GET_MEMBER_NAME_CHECKED(FGrassVariety, StartCullDistance), GET_MEMBER_NAME_CHECKED(FGrassVariety, EndCullDistance), };
65 Объявляет — const TArray<FName> PerQualityProperties = { GET_MEMBER_NAME_CHECKED(FGrassVariety, GrassDensityQuality), GET_MEMBER_NAME_CHECKED(FGrassVariety, StartCullDistanceQuality), GET_MEMBER_NAME_CHECKED(FGrassVariety, EndCullDistanceQuality), };
72 Если (Objects.Num() > 0)
75   Объявляет — TSharedPtr<IPropertyHandle> GrassVariety = DetailLayout.GetProperty(GET_MEMBER_NAME_CHECKED(ULandscapeGrassType, GrassVarieties));
76   Объявляет — TSharedPtr<IPropertyHandleArray> GrassVarietyArrayHandle = GrassVariety->AsArray();
78   Если (GrassVarietyArrayHandle.IsValid())
80     Объявляет — uint32 NumElements;
81     Вызывает GrassVarietyArrayHandle->GetNumElements(NumElements)
83     Цикл — for (uint32 Index = 0; Index < NumElements; ++Index)
85       Объявляет — TSharedRef<IPropertyHandle> ElementHandle = GrassVarietyArrayHandle->GetElement(Index);
87       Объявляет — uint32 NumChildren;
88       Вызывает ElementHandle->GetNumChildren(NumChildren)
90       Цикл — for (uint32 ChildIndex = 0; ChildIndex < NumChildren; ++ChildIndex)
92         Объявляет — TSharedRef<IPropertyHandle> ChildHandle = ElementHandle->GetChildHandle(ChildIndex).ToSharedRef();
93         Объявляет — const FName& ChildPropertyName = ChildHandle->GetProperty()->GetFName();
95         Если (PerPlatformProperties.Contains(ChildPropertyName) && GEngine && GEngine->UseGrassVarityPerQualityLevels)
97           Вызывает DetailLayout.HideProperty(ChildHandle)
100         Если (PerQualityProperties.Contains(ChildPropertyName) && GEngine && !GEngine->UseGrassVarityPerQualityLevels)
102           Вызывает DetailLayout.HideProperty(ChildHandle)
```

<a id="sym-1050962"></a>

## FLandscapeGrassNameCustomization::MakeInstance

Source/Editor/LandscapeEditor/Private/LandscapeGrassTypeDetails.cpp, строка 113 · function

```
TSharedRef<IPropertyTypeCustomization> FLandscapeGrassNameCustomization::MakeInstance()
```

Возвращает результат MakeShareable с аргументами new FLandscapeGrassNameCustomization. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 113–116

```
115 Возвращает MakeShareable(new FLandscapeGrassNameCustomization)
```

<a id="sym-1050963"></a>

## FLandscapeGrassNameCustomization::CustomizeHeader

Source/Editor/LandscapeEditor/Private/LandscapeGrassTypeDetails.cpp, строка 119 · function

```
void FLandscapeGrassNameCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> StructPropertyHandle,class FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 119–222

```
122 Объявляет — TSharedPtr<IPropertyHandle> PropertyHandle = StructPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FLandscapeGrassName, Name));
123 Вызывает check(PropertyHandle.IsValid())
124 Объявляет — TSharedPtr<IPropertyHandle> ParentPropertyHandle = PropertyHandle->GetParentHandle();
126 Объявляет — const bool bIsEditable = PropertyHandle->IsEditable();
129 Объявляет — TArray<UObject*> CustomizedObjects;
130 Вызывает StructPropertyHandle->GetOuterObjects(CustomizedObjects)
132 Объявляет — TSet<UMaterialInterface*> LandscapeMaterials;
133 Перебор — for (UObject* CustomizedObject : CustomizedObjects)
135   Если (ALandscapeProxy* Proxy = Cast<ALandscapeProxy>(CustomizedObject))
137     Вызывает Proxy->RetrieveAllLandscapeMaterials(LandscapeMaterials)
141 Объявляет — TSet<FName> AvailableGrassNames;
142 Перебор — for (UMaterialInterface* LandscapeMaterial : LandscapeMaterials)
144   Перебор — for (TPair<FName, TObjectPtr<ULandscapeGrassType>> NamedGrassType : LandscapeMaterial->GetCachedExpressionData().NamedGrassTypes)
146     Если (NamedGrassType.Key != NAME_None)
148       Вызывает AvailableGrassNames.Add(NamedGrassType.Key)
153 Записывает в ComboBoxOptions значение AvailableGrassNames.Array()
154 Вызывает ComboBoxOptions.Sort(FNameLexicalLess())
156 Объявляет — auto TextToName = [](const FText& InText) -> FName { FString String = InText.ToString(); String.TrimStartAndEndInline(); return FName(String); };
163 Объявляет — auto SetPropertyValue = [ParentPropertyHandle, PropertyHandle](const FName& InName) { // Prefer setting the Name's value through the parent property's handle (FLandscapeGrassName) if possible, so that the TMap's key uniqueness enforcement works as expected
			if (ParentPropertyHandle.IsValid())
			{
				// Since we'll use a formatted string (Name="MyName") to address the property, we need to escape the quote (") character, so that it doesn't interfere with the string quotes 
				FString EscapedName = InName.ToString();
				EscapedName.ReplaceInline(TEXT("\""), TEXT("\\\"")); // This is a bit of a hack, but to be able to call SetValueFromFormattedString (in order to set the property's inner Name), we need to address it using this property path : ParentPropertyHandle->SetValueFromFormattedString(FString::Format(TEXT("({0}=\"{1}\")"), { GET_MEMBER_NAME_CHECKED(FLandscapeGrassName, Name).ToString(), EscapedName })); } else if (PropertyHandle.IsValid()) { PropertyHandle->SetValueFromFormattedString(InName.ToString()); } };
181 Объявляет — TSharedPtr<SEditableTextBox> EditableTextBox = SNew(SEditableTextBox) .Text_Lambda([PropertyHandle]() { FString CurrentValue; FPropertyAccess::Result CurrentValueResult = PropertyHandle->GetValueAsFormattedString(CurrentValue); if (CurrentValueResult == FPropertyAccess::MultipleValues) { return LOCTEXT("MultipleValues", "Multiple Values"); } return FText::FromString(CurrentValue); }) .OnTextCommitted_Lambda([SetPropertyValue, TextToName/*, IsGrassNameUnique*/](const FText& InNewText, ETextCommit::Type) { // This might seem weird to go from FText to FString to FName and then back to FString but this allows // to transform an empty string into "None" (NAME_None) since, ultimately, this serves to set a FName const FName NewName = TextToName(InNewText); SetPropertyValue(NewName); });
201 Операция — HeaderRow .ValueContent() [ SNew(SComboBox<FName>) .OptionsSource(&ComboBoxOptions) .OnGenerateWidget_Lambda([](FName InName) { return SNew(STextBlock) .Text(FText::FromName(InName)); }) .OnSelectionChanged_Lambda([SetPropertyValue](FName InSelected, ESelectInfo::Type) { SetPropertyValue(InSelected); }) .Content() [ EditableTextBox.ToSharedRef() ] // Disable this custom widget by hand if the property is disabled (since this is custom, it doesn't automatically support the CanEditChange method) .IsEnabled(bIsEditable) ]
```

<a id="sym-1050964"></a>

## FLandscapeGrassNameCustomization::CustomizeHeader::__anonce5ced6a0102

Source/Editor/LandscapeEditor/Private/LandscapeGrassTypeDetails.cpp, строка 157 · function

```
FName FLandscapeGrassNameCustomization::CustomizeHeader::__anonce5ced6a0102(const FText& InText)
```

Лямбда AST · строки 157–161

```
156 Захват лямбды — []
158 Объявляет — FString String = InText.ToString();
159 Вызывает String.TrimStartAndEndInline()
160 Возвращает FName(String)
```

<a id="sym-1050965"></a>

## FLandscapeGrassNameCustomization::CustomizeHeader::__anonce5ced6a0202

Source/Editor/LandscapeEditor/Private/LandscapeGrassTypeDetails.cpp, строка 164 · function

```
FLandscapeGrassNameCustomization::CustomizeHeader::__anonce5ced6a0202(const FName& InName)
```

Лямбда AST · строки 164–179

```
163 Захват лямбды — [ParentPropertyHandle, PropertyHandle]
166 Если (ParentPropertyHandle.IsValid())
169   Объявляет — FString EscapedName = InName.ToString();
170   Вызывает EscapedName.ReplaceInline(TEXT("\""), TEXT("\\\""))
172   Вызывает ParentPropertyHandle->SetValueFromFormattedString(FString::Format(TEXT("({0}=\"{1}\")"), { GET_MEMBER_NAME_CHECKED(FLandscapeGrassName, Name).ToString(), EscapedName }))
175 Иначе
175   Если (PropertyHandle.IsValid())
177     Вызывает PropertyHandle->SetValueFromFormattedString(InName.ToString())
```

<a id="sym-1050966"></a>

## FLandscapeGrassNameCustomization::CustomizeHeader::__anonce5ced6a0302

Source/Editor/LandscapeEditor/Private/LandscapeGrassTypeDetails.cpp, строка 184 · function

```
FLandscapeGrassNameCustomization::CustomizeHeader::__anonce5ced6a0302()
```

Лямбда AST · строки 184–192

```
183 Захват лямбды — [PropertyHandle]
185 Объявляет — FString CurrentValue;
186 Объявляет — FPropertyAccess::Result CurrentValueResult = PropertyHandle->GetValueAsFormattedString(CurrentValue);
187 Если (CurrentValueResult == FPropertyAccess::MultipleValues)
189   Возвращает LOCTEXT("MultipleValues", "Multiple Values")
191 Возвращает FText::FromString(CurrentValue)
```

<a id="sym-1050967"></a>

## FLandscapeGrassNameCustomization::CustomizeHeader::__anonce5ced6a0402

Source/Editor/LandscapeEditor/Private/LandscapeGrassTypeDetails.cpp, строка 194 · function

```
FLandscapeGrassNameCustomization::CustomizeHeader::__anonce5ced6a0402(const FText& InNewText, ETextCommit::Type)
```

Лямбда AST · строки 194–199

```
193 Захват лямбды — [SetPropertyValue, TextToName/*, IsGrassNameUnique*/]
197 Объявляет — const FName NewName = TextToName(InNewText);
198 Вызывает SetPropertyValue(NewName)
```

<a id="sym-1050968"></a>

## FLandscapeGrassNameCustomization::CustomizeHeader::__anonce5ced6a0502

Source/Editor/LandscapeEditor/Private/LandscapeGrassTypeDetails.cpp, строка 207 · function

```
FLandscapeGrassNameCustomization::CustomizeHeader::__anonce5ced6a0502(FName InName)
```

Лямбда AST · строки 207–210

```
206 Захват лямбды — []
208 Возвращает SNew(STextBlock) .Text(FText::FromName(InName))
```

<a id="sym-1050969"></a>

## FLandscapeGrassNameCustomization::CustomizeHeader::__anonce5ced6a0602

Source/Editor/LandscapeEditor/Private/LandscapeGrassTypeDetails.cpp, строка 212 · function

```
FLandscapeGrassNameCustomization::CustomizeHeader::__anonce5ced6a0602(FName InSelected, ESelectInfo::Type)
```

Лямбда AST · строки 212–214

```
211 Захват лямбды — [SetPropertyValue]
213 Вызывает SetPropertyValue(InSelected)
```

<a id="sym-1050970"></a>

## FLandscapeGrassNameCustomization::CustomizeChildren

Source/Editor/LandscapeEditor/Private/LandscapeGrassTypeDetails.cpp, строка 225 · function

```
void FLandscapeGrassNameCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> StructPropertyHandle,class IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 225–227

```
226 Пустое тело функции.
```

<a id="sym-1050971"></a>

## FLandscapeGrassTypeDetails::MakeInstance

Source/Editor/LandscapeEditor/Private/LandscapeGrassTypeDetails.h, строка 25 · prototype

```
TSharedRef<IDetailCustomization> FLandscapeGrassTypeDetails::MakeInstance()
```

[Разбор связанной реализации](symbols-1051.md#sym-1050959)

Комментарий исходника

```
Makes a new instance of this detail layout class for a specific detail view requesting it
```

<a id="sym-1050972"></a>

## FLandscapeGrassTypeDetails::~FLandscapeGrassTypeDetails

Source/Editor/LandscapeEditor/Private/LandscapeGrassTypeDetails.h, строка 27 · prototype

```
FLandscapeGrassTypeDetails::~FLandscapeGrassTypeDetails()
```

[Разбор связанной реализации](symbols-1051.md#sym-1050960)

<a id="sym-1050973"></a>

## FLandscapeGrassTypeDetails::CustomizeDetails

Source/Editor/LandscapeEditor/Private/LandscapeGrassTypeDetails.h, строка 30 · prototype

```
void FLandscapeGrassTypeDetails::CustomizeDetails(IDetailLayoutBuilder & DetailLayout)
```

[Разбор связанной реализации](symbols-1051.md#sym-1050961)

Комментарий исходника

```
IDetailCustomization interface
```

<a id="sym-1050974"></a>

## FLandscapeGrassNameCustomization::MakeInstance

Source/Editor/LandscapeEditor/Private/LandscapeGrassTypeDetails.h, строка 40 · prototype

```
TSharedRef<IPropertyTypeCustomization> FLandscapeGrassNameCustomization::MakeInstance()
```

[Разбор связанной реализации](symbols-1051.md#sym-1050962)

Комментарий исходника

```
Makes a new instance of this detail layout class for a specific detail view requesting it
```

<a id="sym-1050975"></a>

## FLandscapeGrassNameCustomization::CustomizeHeader

Source/Editor/LandscapeEditor/Private/LandscapeGrassTypeDetails.h, строка 43 · prototype

```
void FLandscapeGrassNameCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> StructPropertyHandle,class FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

[Разбор связанной реализации](symbols-1051.md#sym-1050963)

Комментарий исходника

```
~ Begin IPropertyTypeCustomization overrides.
```

<a id="sym-1050976"></a>

## FLandscapeGrassNameCustomization::CustomizeChildren

Source/Editor/LandscapeEditor/Private/LandscapeGrassTypeDetails.h, строка 46 · prototype

```
void FLandscapeGrassNameCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> StructPropertyHandle,class IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

[Разбор связанной реализации](symbols-1051.md#sym-1050970)

Комментарий исходника

```
Overridden to do nothing
```

<a id="sym-1050977"></a>

## FLandscapeImageFileCache::ChooseCache

Source/Editor/LandscapeEditor/Private/LandscapeImageFileCache.cpp, строка 13 · function

```
FLandscapeImageFileCache::CacheType & FLandscapeImageFileCache::ChooseCache()
```

Возвращает результат индексирования CachedImages значением Cache8. Проверка допустимости индекса внутри оператора [] зависит от типа CachedImages.

Границы Ctags · строки 13–16

```
15 Возвращает CachedImages[Cache8]
```

<a id="sym-1050978"></a>

## FLandscapeImageFileCache::ChooseCache

Source/Editor/LandscapeEditor/Private/LandscapeImageFileCache.cpp, строка 19 · function

```
FLandscapeImageFileCache::CacheType & FLandscapeImageFileCache::ChooseCache()
```

Возвращает результат индексирования CachedImages значением Cache16. Проверка допустимости индекса внутри оператора [] зависит от типа CachedImages.

Границы Ctags · строки 19–22

```
21 Возвращает CachedImages[Cache16]
```

<a id="sym-1050979"></a>

## FLandscapeImageFileCache::FLandscapeImageFileCache

Source/Editor/LandscapeEditor/Private/LandscapeImageFileCache.cpp, строка 25 · function

```
FLandscapeImageFileCache::FLandscapeImageFileCache()
```

AST · строки 25–30

```
27 Объявляет — ULandscapeSettings* Settings = GetMutableDefault<ULandscapeSettings>();
28 Записывает в SettingsChangedHandle значение Settings->OnSettingChanged().AddRaw(this, &FLandscapeImageFileCache::OnLandscapeSettingsChanged)
29 Записывает в MaxCacheSize значение Settings->MaxImageImportCacheSizeMegaBytes * 1024U * 1024U
```

<a id="sym-1050980"></a>

## FLandscapeImageFileCache::~FLandscapeImageFileCache

Source/Editor/LandscapeEditor/Private/LandscapeImageFileCache.cpp, строка 32 · function

```
FLandscapeImageFileCache::~FLandscapeImageFileCache()
```

AST · строки 32–38

```
34 Если (UObjectInitialized() && !GExitPurge)
36   Вызывает GetMutableDefault<ULandscapeSettings>()->OnSettingChanged().Remove(SettingsChangedHandle)
```

<a id="sym-1050981"></a>

## FLandscapeImageFileCache::FindImage

Source/Editor/LandscapeEditor/Private/LandscapeImageFileCache.cpp, строка 41 · function

```
FLandscapeFileInfo FLandscapeImageFileCache::FindImage(const TCHAR * InImageFilename,FLandscapeImageDataRef & OutImageData)
```

AST · строки 41–116

```
43 Объявляет — FString FullyQualifiedFileName = FPaths::ConvertRelativePathToFull(FString(InImageFilename));
45 Объявляет — FCacheEntry* CacheEntry = ChooseCache<T>().Find(FullyQualifiedFileName);
46 Объявляет — FLandscapeFileInfo Result;
48 Если (CacheEntry)
50   Операция — CacheEntry->UsageCount++
51   Записывает в OutImageData значение CacheEntry->ImageData
52   Вызывает Result.PossibleResolutions.Add(FLandscapeFileResolution(OutImageData.Resolution.X, OutImageData.Resolution.Y))
53   Записывает в Result.ResultCode значение CacheEntry->ImageData.Result
54   Записывает в Result.ErrorMessage значение CacheEntry->ImageData.ErrorMessage
55   Возвращает Result
58 Объявляет — FLandscapeImageDataRef NewImageData;
59 Объявляет — ILandscapeEditorModule& LandscapeEditorModule = FModuleManager::GetModuleChecked<ILandscapeEditorModule>("LandscapeEditor");
60 Объявляет — const ILandscapeFileFormat<T>* FileFormat = LandscapeEditorModule.GetFormatByExtension<T>(*FPaths::GetExtension(InImageFilename, true));
62 Если (!FileFormat)
64   Записывает в Result.ResultCode значение ELandscapeImportResult::Error
65   Возвращает Result
68 Объявляет — const FLandscapeFileInfo FileInfo = FileFormat->Validate(InImageFilename);
70 Если (FileInfo.ResultCode != ELandscapeImportResult::Error && FileInfo.PossibleResolutions.Num() > 0)
72   Объявляет — FLandscapeFileResolution ExpectedResolution = FileInfo.PossibleResolutions[0];
73   Объявляет — FLandscapeImportData<T> ImportData = FileFormat->Import(InImageFilename, ExpectedResolution);
75   Если (ImportData.ResultCode == ELandscapeImportResult::Error)
78     Записывает в Result.ResultCode значение ELandscapeImportResult::Error
79     Записывает в Result.ErrorMessage значение ImportData.ErrorMessage
80     Возвращает Result
82   Иначе
82     Если (ImportData.ResultCode == ELandscapeImportResult::Warning)
85       Записывает в NewImageData.Result значение ELandscapeImportResult::Warning
86       Записывает в NewImageData.ErrorMessage значение ImportData.ErrorMessage
88     Иначе
91       Записывает в NewImageData.Result значение FileInfo.ResultCode
92       Записывает в NewImageData.ErrorMessage значение FileInfo.ErrorMessage
95   Объявляет — const int32 BufferSize = ImportData.Data.Num() * sizeof(T);
96   Записывает в NewImageData.Data значение TSharedPtr<TArray<uint8>>(new TArray<uint8>())
97   Вызывает NewImageData.Data->SetNumUninitialized(BufferSize)
98   Вызывает FMemory::Memcpy(NewImageData.Data->GetData(), ImportData.Data.GetData(), BufferSize)
99   Записывает в NewImageData.Resolution значение FIntPoint(ExpectedResolution.Width, ExpectedResolution.Height)
100   Записывает в NewImageData.BytesPerPixel значение BufferSize / (ExpectedResolution.Width * ExpectedResolution.Height)
102 Иначе
104   Возвращает FileInfo
107 Вызывает Trim()
108 Записывает в OutImageData значение NewImageData
109 Вызывает Add<T>(FullyQualifiedFileName, OutImageData)
111 Вызывает Result.PossibleResolutions.Add(FLandscapeFileResolution(OutImageData.Resolution.X, OutImageData.Resolution.Y))
112 Записывает в Result.ResultCode значение NewImageData.Result
113 Записывает в Result.ErrorMessage значение NewImageData.ErrorMessage
115 Возвращает Result
```

<a id="sym-1050982"></a>

## FLandscapeImageFileCache::FindImage

Source/Editor/LandscapeEditor/Private/LandscapeImageFileCache.cpp, строка 120 · prototype

```
FLandscapeFileInfo FLandscapeImageFileCache::FindImage(const TCHAR * InImageFilename,FLandscapeImageDataRef & OutImageData)
```

[Разбор связанной реализации](symbols-1051.md#sym-1050981)

Комментарий исходника

```
FindImage is a public symbol, so requires explicit instantiation.  Or if its inlined, then everything it references must be inlined
or explicitly instantiated.
```

<a id="sym-1050983"></a>

## FLandscapeImageFileCache::FindImage

Source/Editor/LandscapeEditor/Private/LandscapeImageFileCache.cpp, строка 121 · prototype

```
FLandscapeFileInfo FLandscapeImageFileCache::FindImage(const TCHAR * InImageFilename,FLandscapeImageDataRef & OutImageData)
```

[Разбор связанной реализации](symbols-1051.md#sym-1050981)

<a id="sym-1050984"></a>

## FLandscapeImageFileCache::MonitorCallback

Source/Editor/LandscapeEditor/Private/LandscapeImageFileCache.cpp, строка 124 · function

```
void FLandscapeImageFileCache::MonitorCallback(const TArray<struct FFileChangeData> & Changes)
```

AST · строки 124–135

```
126 Перебор — for (const FFileChangeData& Change : Changes)
128   Если (Change.Action == FFileChangeData::FCA_Modified || Change.Action == FFileChangeData::FCA_Removed)
131     Объявляет — FString FullyQualifiedFileName = FPaths::ConvertRelativePathToFull(Change.Filename);
132     Вызывает Remove(FullyQualifiedFileName)
```

<a id="sym-1050985"></a>

## FLandscapeImageFileCache::MonitorFile

Source/Editor/LandscapeEditor/Private/LandscapeImageFileCache.cpp, строка 137 · function

```
bool FLandscapeImageFileCache::MonitorFile(const FString & InFullyQualifiedFileName)
```

AST · строки 137–160

```
139 Вызывает check(!FPaths::IsRelative(InFullyQualifiedFileName))
141 Объявляет — FString Directory = FPaths::GetPath(InFullyQualifiedFileName);
143 Объявляет — FDirectoryWatcherModule& DirectoryWatcherModule = FModuleManager::LoadModuleChecked<FDirectoryWatcherModule>("DirectoryWatcher");
145 Если (FDirectoryMonitor* Monitor = MonitoredDirs.Find(Directory))
147   Операция — Monitor->NumFiles++
148   Возвращает true
150 Иначе
152   Объявляет — FDelegateHandle Handle;
153   Объявляет — bool bWatcherResult = DirectoryWatcherModule.Get()->RegisterDirectoryChangedCallback_Handle(Directory, IDirectoryWatcher::FDirectoryChanged::CreateRaw(this, &FLandscapeImageFileCache::MonitorCallback), Handle);
154   Если (bWatcherResult)
156     Вызывает MonitoredDirs.Add(Directory, FDirectoryMonitor(Handle))
158   Возвращает bWatcherResult
```

<a id="sym-1050986"></a>

## FLandscapeImageFileCache::UnmonitorFile

Source/Editor/LandscapeEditor/Private/LandscapeImageFileCache.cpp, строка 162 · function

```
void FLandscapeImageFileCache::UnmonitorFile(const FString & InFullyQualifiedFileName)
```

AST · строки 162–181

```
164 Вызывает check(!FPaths::IsRelative(InFullyQualifiedFileName))
166 Объявляет — FString Directory = FPaths::GetPath(InFullyQualifiedFileName);
168 Объявляет — FDirectoryWatcherModule& DirectoryWatcherModule = FModuleManager::LoadModuleChecked<FDirectoryWatcherModule>("DirectoryWatcher");
170 Если (FDirectoryMonitor* Monitor = MonitoredDirs.Find(Directory))
172   Вызывает check(Monitor->NumFiles > 0)
174   Операция — Monitor->NumFiles--
175   Если (Monitor->NumFiles == 0)
177     Вызывает DirectoryWatcherModule.Get()->UnregisterDirectoryChangedCallback_Handle(Directory, Monitor->MonitorHandle)
178     Вызывает MonitoredDirs.Remove(Directory)
```

<a id="sym-1050987"></a>

## FLandscapeImageFileCache::Add

Source/Editor/LandscapeEditor/Private/LandscapeImageFileCache.cpp, строка 184 · function

```
void FLandscapeImageFileCache::Add(const FString & InFullyQualifiedFileName,FLandscapeImageDataRef NewImageData)
```

AST · строки 184–194

```
186 Вызывает check(!FPaths::IsRelative(InFullyQualifiedFileName))
188 Объявляет — CacheType& Cache = ChooseCache<T>();
189 Вызывает check(Cache.Find(InFullyQualifiedFileName) == nullptr)
191 Вызывает Cache.Add(InFullyQualifiedFileName, FCacheEntry(NewImageData))
192 Вызывает MonitorFile(InFullyQualifiedFileName)
193 Обновляет CacheSize операцией += с NewImageData.Data->Num()
```

<a id="sym-1050988"></a>

## FLandscapeImageFileCache::Remove

Source/Editor/LandscapeEditor/Private/LandscapeImageFileCache.cpp, строка 196 · function

```
void FLandscapeImageFileCache::Remove(const FString & InFullyQualifiedFileName)
```

AST · строки 196–209

```
198 Вызывает check(!FPaths::IsRelative(InFullyQualifiedFileName))
200 Перебор — for (CacheType& Cache : CachedImages)
202   Если (FCacheEntry* CacheEntry = Cache.Find(InFullyQualifiedFileName))
204     Обновляет CacheSize операцией -= с CacheEntry->ImageData.Data->Num()
205     Вызывает Cache.Remove(InFullyQualifiedFileName)
206     Вызывает UnmonitorFile(InFullyQualifiedFileName)
```

<a id="sym-1050989"></a>

## FLandscapeImageFileCache::OnLandscapeSettingsChanged

Source/Editor/LandscapeEditor/Private/LandscapeImageFileCache.cpp, строка 211 · function

```
void FLandscapeImageFileCache::OnLandscapeSettingsChanged(UObject * InObject,struct FPropertyChangedEvent & InPropertyChangedEvent)
```

AST · строки 211–218

```
213 Если (InPropertyChangedEvent.GetPropertyName() == "MaxImageImportCacheSizeMegaBytes")
215   Объявляет — ULandscapeSettings* LandscapeSettings = Cast<ULandscapeSettings>(InObject);
216   Вызывает SetMaxSize(LandscapeSettings->MaxImageImportCacheSizeMegaBytes)
```

<a id="sym-1050990"></a>

## FLandscapeImageFileCache::SetMaxSize

Source/Editor/LandscapeEditor/Private/LandscapeImageFileCache.cpp, строка 220 · function

```
void FLandscapeImageFileCache::SetMaxSize(uint64 InNewMaxSize)
```

AST · строки 220–227

```
222 Если (MaxCacheSize != InNewMaxSize)
224   Записывает в MaxCacheSize значение InNewMaxSize * 1024U *1024U
225   Вызывает Trim()
```

<a id="sym-1050991"></a>

## FLandscapeImageFileCache::Clear

Source/Editor/LandscapeEditor/Private/LandscapeImageFileCache.cpp, строка 229 · function

```
void FLandscapeImageFileCache::Clear()
```

AST · строки 229–242

```
231 Перебор — for (CacheType& Cache : CachedImages)
233   Вызывает Cache.Empty()
235 Объявляет — FDirectoryWatcherModule& DirectoryWatcherModule = FModuleManager::LoadModuleChecked<FDirectoryWatcherModule>("DirectoryWatcher");
237 Перебор — for (const TPair<FString, FDirectoryMonitor>& MonitoredDir : MonitoredDirs)
239   Вызывает DirectoryWatcherModule.Get()->UnregisterDirectoryChangedCallback_Handle(MonitoredDir.Key, MonitoredDir.Value.MonitorHandle)
241 Вызывает MonitoredDirs.Empty()
```

<a id="sym-1050992"></a>

## FLandscapeImageFileCache::Trim

Source/Editor/LandscapeEditor/Private/LandscapeImageFileCache.cpp, строка 245 · function

```
void FLandscapeImageFileCache::Trim()
```

AST · строки 245–286

```
247 Если (CacheSize < MaxCacheSize)
249   Завершает вызов без значения
252 Операция — using RemovalPriorityData = TTuple<uint32, FString, uint32>;
253 Объявляет — TArray<RemovalPriorityData> AllCacheEntries;
256 Перебор — for (CacheType& Cache : CachedImages)
258   Перебор — for (const TPair<FString, FCacheEntry>& It : Cache)
260     Вызывает AllCacheEntries.Push(RemovalPriorityData(It.Value.UsageCount, It.Key, It.Value.ImageData.Data->Num()))
263 Вызывает AllCacheEntries.Sort([](const RemovalPriorityData& LHS, const RemovalPriorityData& RHS) { return LHS.Get<0>() < RHS.Get<0>(); })
266 Объявляет — TArray<FString> ToRemove;
267 Объявляет — uint64 Size = CacheSize;
268 Перебор — for (const RemovalPriorityData& Entry : AllCacheEntries)
270   Вызывает ToRemove.Add(Entry.Get<1>())
271   Объявляет — uint64 ImageSize = Entry.Get<2>();
272   Обновляет Size операцией -= с ImageSize
273   Если (Size <= MaxCacheSize)
275     Выходит из ближайшего цикла или switch — break;
282 Перебор — for (const FString& Filename : ToRemove)
284   Вызывает Remove(Filename)
```

<a id="sym-1050993"></a>

## FLandscapeImageFileCache::Trim::__anond29ac4590102

Source/Editor/LandscapeEditor/Private/LandscapeImageFileCache.cpp, строка 263 · function

```
FLandscapeImageFileCache::Trim::__anond29ac4590102(const RemovalPriorityData& LHS, const RemovalPriorityData& RHS)
```

Лямбда AST · строки 263–263

```
263 Захват лямбды — []
263 Возвращает LHS.Get<0>() < RHS.Get<0>()
```

<a id="sym-1050994"></a>

## FLandscapeImageFileCache::FLandscapeImageFileCache

Source/Editor/LandscapeEditor/Private/LandscapeImageFileCache.h, строка 33 · prototype

```
FLandscapeImageFileCache::FLandscapeImageFileCache()
```

[Разбор связанной реализации](symbols-1051.md#sym-1050979)

<a id="sym-1050995"></a>

## FLandscapeImageFileCache::~FLandscapeImageFileCache

Source/Editor/LandscapeEditor/Private/LandscapeImageFileCache.h, строка 34 · prototype

```
FLandscapeImageFileCache::~FLandscapeImageFileCache()
```

[Разбор связанной реализации](symbols-1051.md#sym-1050980)

<a id="sym-1050996"></a>

## FLandscapeImageFileCache::FindImage

Source/Editor/LandscapeEditor/Private/LandscapeImageFileCache.h, строка 37 · prototype

```
FLandscapeFileInfo FLandscapeImageFileCache::FindImage(const TCHAR * InImageFilename,FLandscapeImageDataRef & OutImageData)
```

[Разбор связанной реализации](symbols-1051.md#sym-1050981)

<a id="sym-1050997"></a>

## FLandscapeImageFileCache::SetMaxSize

Source/Editor/LandscapeEditor/Private/LandscapeImageFileCache.h, строка 39 · prototype

```
void FLandscapeImageFileCache::SetMaxSize(uint64 InNewMaxSize)
```

[Разбор связанной реализации](symbols-1051.md#sym-1050990)

<a id="sym-1050998"></a>

## FLandscapeImageFileCache::Clear

Source/Editor/LandscapeEditor/Private/LandscapeImageFileCache.h, строка 41 · prototype

```
void FLandscapeImageFileCache::Clear()
```

[Разбор связанной реализации](symbols-1051.md#sym-1050991)

<a id="sym-1050999"></a>

## FLandscapeImageFileCache::FCacheEntry::FCacheEntry

Source/Editor/LandscapeEditor/Private/LandscapeImageFileCache.h, строка 47 · function

```
FLandscapeImageFileCache::FCacheEntry::FCacheEntry(FLandscapeImageDataRef ImageData)
```

AST · строки 47–47

```
47 Инициализирует — : ImageData(ImageData)
47 Пустое тело функции.
```

<a id="sym-1051000"></a>

## FLandscapeImageFileCache::FDirectoryMonitor::FDirectoryMonitor

Source/Editor/LandscapeEditor/Private/LandscapeImageFileCache.h, строка 55 · function

```
FLandscapeImageFileCache::FDirectoryMonitor::FDirectoryMonitor(FDelegateHandle Handle)
```

Выполняет присваивание MonitorHandle из Handle. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 55–55

```
55 Записывает в MonitorHandle значение Handle
```

