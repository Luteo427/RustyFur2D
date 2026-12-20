# Записи 174001–175000

[По модулям](README.md) · [Предыдущий том](symbols-0174.md) · [Следующий том](symbols-0176.md)

<a id="sym-174001"></a>

## FAnalyzedMaterialNode::FindStaticSwitchParameter::__anonc4a1155d0302

Plugins/Editor/MaterialAnalyzer/Source/Private/AnalyzedMaterialNode.h, строка 157 · function

```
FAnalyzedMaterialNode::FindStaticSwitchParameter::__anonc4a1155d0302(const FStaticSwitchParameterNodeRef& Entry)
```

Лямбда AST · строки 157–157

```
157 Захват лямбды — [&]
157 Возвращает Entry->ParameterName == ParameterName
```

<a id="sym-174002"></a>

## FAnalyzedMaterialNode::FindStaticComponentMaskParameter

Plugins/Editor/MaterialAnalyzer/Source/Private/AnalyzedMaterialNode.h, строка 162 · function

```
FStaticComponentMaskParameterNodeRef FAnalyzedMaterialNode::FindStaticComponentMaskParameter(FName ParameterName)
```

AST · строки 162–167

```
164 Объявляет — FStaticComponentMaskParameterNodeRef* StaticComponentMaskParameter = StaticComponentMaskParameters.FindByPredicate([&](const FStaticComponentMaskParameterNodeRef& Entry) { return Entry->ParameterName == ParameterName; });
165 Вызывает check(StaticComponentMaskParameter != nullptr)
166 Возвращает *StaticComponentMaskParameter
```

<a id="sym-174003"></a>

## FAnalyzedMaterialNode::FindStaticComponentMaskParameter::__anonc4a1155d0402

Plugins/Editor/MaterialAnalyzer/Source/Private/AnalyzedMaterialNode.h, строка 164 · function

```
FAnalyzedMaterialNode::FindStaticComponentMaskParameter::__anonc4a1155d0402(const FStaticComponentMaskParameterNodeRef& Entry)
```

Лямбда AST · строки 164–164

```
164 Захват лямбды — [&]
164 Возвращает Entry->ParameterName == ParameterName
```

<a id="sym-174004"></a>

## FAnalyzedMaterialNode::HasAnyFilteredParameters

Plugins/Editor/MaterialAnalyzer/Source/Private/AnalyzedMaterialNode.h, строка 169 · function

```
bool FAnalyzedMaterialNode::HasAnyFilteredParameters(const FString & ParameterFilter) const
```

AST · строки 169–214

```
172 Объявляет — const bool bHasAnyFilteredBaseProperties = BasePropertyOverrides.FindByPredicate( [&](const FBasePropertyOverrideNodeRef& Entry) -> bool { // Only overridden parameters are displayed, so ignore any inherited parameters for this search return Entry->bOverride && Entry->ParameterName.ToString().Contains(ParameterFilter); }) != nullptr;
178 Если (bHasAnyFilteredBaseProperties)
180   Возвращает true
183 Объявляет — const bool bHasAnyFilteredStaticSwitchParameters = StaticSwitchParameters.FindByPredicate( [&](const FStaticSwitchParameterNodeRef& Entry) -> bool { // Only overridden parameters are displayed, so ignore any inherited parameters for this search return Entry->bOverride && Entry->ParameterName.ToString().Contains(ParameterFilter); }) != nullptr;
189 Если (bHasAnyFilteredStaticSwitchParameters)
191   Возвращает true
194 Объявляет — const bool bHasAnyFilteredStaticComponentMaskParameters = StaticComponentMaskParameters.FindByPredicate( [&](const FStaticComponentMaskParameterNodeRef& Entry) -> bool { // Only overridden parameters are displayed, so ignore any inherited parameters for this search return Entry->bOverride && Entry->ParameterName.ToString().Contains(ParameterFilter); }) != nullptr;
200 Если (bHasAnyFilteredStaticComponentMaskParameters)
202   Возвращает true
206 Перебор — for (const FAnalyzedMaterialNodeRef& Child : ChildNodes)
208   Если (Child->HasAnyFilteredParameters(ParameterFilter))
210     Возвращает true
213 Возвращает false
```

<a id="sym-174005"></a>

## FAnalyzedMaterialNode::HasAnyFilteredParameters::__anonc4a1155d0502

Plugins/Editor/MaterialAnalyzer/Source/Private/AnalyzedMaterialNode.h, строка 174 · function

```
bool FAnalyzedMaterialNode::HasAnyFilteredParameters::__anonc4a1155d0502(const FBasePropertyOverrideNodeRef& Entry)
```

Лямбда AST · строки 174–177

```
173 Захват лямбды — [&]
176 Возвращает Entry->bOverride && Entry->ParameterName.ToString().Contains(ParameterFilter)
```

<a id="sym-174006"></a>

## FAnalyzedMaterialNode::HasAnyFilteredParameters::__anonc4a1155d0602

Plugins/Editor/MaterialAnalyzer/Source/Private/AnalyzedMaterialNode.h, строка 185 · function

```
bool FAnalyzedMaterialNode::HasAnyFilteredParameters::__anonc4a1155d0602(const FStaticSwitchParameterNodeRef& Entry)
```

Лямбда AST · строки 185–188

```
184 Захват лямбды — [&]
187 Возвращает Entry->bOverride && Entry->ParameterName.ToString().Contains(ParameterFilter)
```

<a id="sym-174007"></a>

## FAnalyzedMaterialNode::HasAnyFilteredParameters::__anonc4a1155d0702

Plugins/Editor/MaterialAnalyzer/Source/Private/AnalyzedMaterialNode.h, строка 196 · function

```
bool FAnalyzedMaterialNode::HasAnyFilteredParameters::__anonc4a1155d0702(const FStaticComponentMaskParameterNodeRef& Entry)
```

Лямбда AST · строки 196–199

```
195 Захват лямбды — [&]
198 Возвращает Entry->bOverride && Entry->ParameterName.ToString().Contains(ParameterFilter)
```

<a id="sym-174008"></a>

## SAnalyzedMaterialNodeWidgetItem::Construct

Plugins/Editor/MaterialAnalyzer/Source/Private/SAnalyzedMaterialNodeWidgetItem.cpp, строка 19 · function

```
void SAnalyzedMaterialNodeWidgetItem::Construct(const FArguments & InArgs,const TSharedRef<STableViewBase> & InOwnerTableView)
```

AST · строки 19–37

```
21 Записывает в MaterialInfo значение InArgs._MaterialInfoToVisualize
23 Вызывает SetPadding(0)
24 Записывает в BasePropertyOverrideNodes значение MaterialInfo->BasePropertyOverrides
25 Записывает в StaticSwitchNodes значение MaterialInfo->StaticSwitchParameters
26 Записывает в StaticMaterialLayerNodes значение MaterialInfo->MaterialLayerParameters
27 Записывает в StaticComponentMaskNodes значение MaterialInfo->StaticComponentMaskParameters
28 Записывает в AssetData значение MaterialInfo->AssetData
29 Записывает в CachedMaterialName значение FText::FromString(MaterialInfo->Path)
30 Записывает в TotalNumberOfChildren значение MaterialInfo->TotalNumberOfChildren()
31 Записывает в NumberOfChildren значение MaterialInfo->ActualNumberOfChildren()
33 Вызывает SMultiColumnTableRow< FAnalyzedMaterialNodeRef >::Construct(SMultiColumnTableRow< FAnalyzedMaterialNodeRef >::FArguments() .Padding(0) .Style(FAppStyle::Get(), "DataTableEditor.CellListViewRow") , InOwnerTableView)
```

<a id="sym-174009"></a>

## SAnalyzedMaterialNodeWidgetItem::GenerateWidgetForColumn

Plugins/Editor/MaterialAnalyzer/Source/Private/SAnalyzedMaterialNodeWidgetItem.cpp, строка 39 · function

```
TSharedRef<SWidget> SAnalyzedMaterialNodeWidgetItem::GenerateWidgetForColumn(const FName & ColumnName)
```

AST · строки 39–103

```
41 Если (ColumnName == NAME_MaterialName)
43   Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(SExpanderArrow, SharedThis(this)) .IndentAmount(16) ] +SHorizontalBox::Slot() .AutoWidth() .Padding(2.0f, 0.0f) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(this, &SAnalyzedMaterialNodeWidgetItem::GetMaterialName) ] + SHorizontalBox::Slot() .Padding(1.0f, 1.0f) .AutoWidth() [ SNew(SButton) .OnClicked(this, &SAnalyzedMaterialNodeWidgetItem::FindInContentBrowser) .ButtonStyle(FAppStyle::Get(), "HoverHintOnly") .ToolTipText(LOCTEXT("BrowseInContentBrowser", "Browse to this asset in the Content Browser")) .DesiredSizeScale(FVector2D(0.4f, 0.4f)) .VAlign(VAlign_Center) [ SNew(SImage) .Image(FSlateIcon(FAppStyle::GetAppStyleSetName(), "SystemWideCommands.FindInContentBrowser").GetIcon()) ] ]
75 Иначе
75   Если (ColumnName == NAME_NumberOfChildren)
77     Возвращает SNew(STextBlock) .Text(this, &SAnalyzedMaterialNodeWidgetItem::GetNumberOfChildren) .Justification(ETextJustify::Left)
81   Иначе
81     Если (ColumnName == NAME_BasePropertyOverrides)
83       Возвращает SNew(SBasePropertyOverrideWidget) .StaticInfos(BasePropertyOverrideNodes)
86     Иначе
86       Если (ColumnName == NAME_MaterialLayerParameters)
88         Возвращает SNew(SStaticMaterialLayerParameterWidget) .StaticInfos(StaticMaterialLayerNodes)
91       Иначе
91         Если (ColumnName == NAME_StaticSwitchParameters)
93           Возвращает SNew(SStaticSwitchParameterWidget) .StaticInfos(StaticSwitchNodes)
96         Иначе
96           Если (ColumnName == NAME_StaticComponentMaskParameters)
98             Возвращает SNew(SStaticComponentMaskParameterWidget) .StaticInfos(StaticComponentMaskNodes)
102 Возвращает SNullWidget::NullWidget
```

<a id="sym-174010"></a>

## SAnalyzedMaterialNodeWidgetItem::FindInContentBrowser

Plugins/Editor/MaterialAnalyzer/Source/Private/SAnalyzedMaterialNodeWidgetItem.cpp, строка 105 · function

```
FReply SAnalyzedMaterialNodeWidgetItem::FindInContentBrowser()
```

AST · строки 105–111

```
107 Объявляет — TArray<FAssetData> AssetDataArray;
108 Вызывает AssetDataArray.Add(AssetData)
109 Вызывает GEditor->SyncBrowserToObjects(AssetDataArray)
110 Возвращает FReply::Handled()
```

<a id="sym-174011"></a>

## SStaticParameterWidget::Construct

Plugins/Editor/MaterialAnalyzer/Source/Private/SAnalyzedMaterialNodeWidgetItem.cpp, строка 116 · function

```
void SStaticParameterWidget::Construct(const FArguments & InArgs)
```

AST · строки 116–175

```
118 Записывает в StaticNodes значение InArgs._StaticInfos
119 Записывает в StyleSet значение InArgs._StyleSet
121 Записывает в DataVerticalBox значение SNew(SVerticalBox).Visibility(EVisibility::Collapsed)
123 Цикл — for (int i = 0; i < StaticNodes.Num(); ++i)
125   Если (!StaticNodes[i]->bOverride)
127     Переходит к следующей итерации — continue;
130   Операция — DataVerticalBox->AddSlot() [ CreateRowWidget(StaticNodes[i]) ]
136 Операция — ChildSlot [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() [ SAssignNew(ExpanderButton, SButton) .ButtonStyle(FCoreStyle::Get(), "NoBorder") .VAlign(VAlign_Center) .HAlign(HAlign_Center) .ClickMethod(EButtonClickMethod::MouseDown) .OnClicked(this, &SStaticParameterWidget<NodeType>::DoExpand) .ContentPadding(0.f) .ForegroundColor(FSlateColor::UseForeground()) .IsFocusable(false) [ SNew(SImage) .Image(this, &SStaticParameterWidget <NodeType>::GetExpanderImage) .ColorAndOpacity(FSlateColor::UseForeground()) ] ] + SHorizontalBox::Slot() [ SNew(STextBlock) .Text(this, &SStaticParameterWidget<NodeType>::GetBaseText) ] ] +SVerticalBox::Slot() .AutoHeight() [ DataVerticalBox.ToSharedRef() ] ]
174 Вызывает ExpanderButton->SetVisibility(DataVerticalBox->NumSlots() > 0 ? EVisibility::Visible : EVisibility::Hidden)
```

<a id="sym-174012"></a>

## SStaticParameterWidget::GetBaseText

Plugins/Editor/MaterialAnalyzer/Source/Private/SAnalyzedMaterialNodeWidgetItem.cpp, строка 178 · function

```
FText SStaticParameterWidget::GetBaseText() const
```

Возвращает результат LOCTEXT с аргументами "NotOverridenErrorMessage", "Override SStaticParameterWidget::GetBaseText". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 178–181

```
180 Возвращает LOCTEXT("NotOverridenErrorMessage", "Override SStaticParameterWidget::GetBaseText")
```

<a id="sym-174013"></a>

## SBasePropertyOverrideWidget::GetBaseText

Plugins/Editor/MaterialAnalyzer/Source/Private/SAnalyzedMaterialNodeWidgetItem.cpp, строка 184 · function

```
FText SBasePropertyOverrideWidget::GetBaseText() const
```

AST · строки 184–187

```
186 Возвращает FText::Format(FTextFormat(LOCTEXT("NumberOfBasePropertyOverrides", "{0} Base Property Overrides")), DataVerticalBox->NumSlots())
```

<a id="sym-174014"></a>

## SBasePropertyOverrideWidget::CreateRowWidget

Plugins/Editor/MaterialAnalyzer/Source/Private/SAnalyzedMaterialNodeWidgetItem.cpp, строка 189 · function

```
TSharedRef<SWidget> SBasePropertyOverrideWidget::CreateRowWidget(FBasePropertyOverrideNodeRef RowData)
```

AST · строки 189–229

```
191 Объявляет — FText DisplayText = FText::GetEmpty();
193 Если (RowData->ParameterID.IsEqual(TEXT("bOverride_OpacityMaskClipValue")))
195   Записывает в DisplayText значение FText::AsNumber(RowData->ParameterValue)
197 Иначе
197   Если (RowData->ParameterID.IsEqual(TEXT("bOverride_BlendMode")))
199     Объявляет — int32 BlendID = (int32)RowData->ParameterValue;
200     Записывает в DisplayText значение FText::FromString(GetBlendModeString((EBlendMode)BlendID))
202   Иначе
202     Если (RowData->ParameterID.IsEqual(TEXT("bOverride_ShadingModel")))
204       Объявляет — int32 BlendID = (int32)RowData->ParameterValue;
205       Записывает в DisplayText значение FText::FromString(GetShadingModelString((EMaterialShadingModel)BlendID))
207     Иначе
209       Записывает в DisplayText значение RowData->ParameterValue ? LOCTEXT("True", "True") : LOCTEXT("False", "False")
213 Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot() .Padding(24, 0, 0, 0) [ SNew(STextBlock) .Text(FText::FromName(RowData->ParameterName)) .HighlightText(RowData->HighlightText) ] + SHorizontalBox::Slot() .Padding(2, 0, 0, 0) .AutoWidth() .HAlign(HAlign_Right) [ SNew(STextBlock) .Text(DisplayText) ]
```

<a id="sym-174015"></a>

## SStaticSwitchParameterWidget::GetBaseText

Plugins/Editor/MaterialAnalyzer/Source/Private/SAnalyzedMaterialNodeWidgetItem.cpp, строка 231 · function

```
FText SStaticSwitchParameterWidget::GetBaseText() const
```

AST · строки 231–234

```
233 Возвращает FText::Format(FTextFormat(LOCTEXT("NumberOfStaticSwitchParameters", "{0} Static Switch Parameters")), DataVerticalBox->NumSlots())
```

<a id="sym-174016"></a>

## SStaticSwitchParameterWidget::CreateRowWidget

Plugins/Editor/MaterialAnalyzer/Source/Private/SAnalyzedMaterialNodeWidgetItem.cpp, строка 236 · function

```
TSharedRef<SWidget> SStaticSwitchParameterWidget::CreateRowWidget(FStaticSwitchParameterNodeRef RowData)
```

AST · строки 236–254

```
238 Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot() .Padding(24, 0, 0, 0) [ SNew(STextBlock) .Text(FText::FromName(RowData->ParameterName)) .HighlightText(RowData->HighlightText) ] + SHorizontalBox::Slot() .Padding(2, 0, 0, 0) .AutoWidth() .HAlign(HAlign_Right) [ SNew(STextBlock) .Text(RowData->ParameterValue ? LOCTEXT("True", "True") : LOCTEXT("False", "False")) ]
```

<a id="sym-174017"></a>

## SStaticComponentMaskParameterWidget::GetBaseText

Plugins/Editor/MaterialAnalyzer/Source/Private/SAnalyzedMaterialNodeWidgetItem.cpp, строка 256 · function

```
FText SStaticComponentMaskParameterWidget::GetBaseText() const
```

AST · строки 256–259

```
258 Возвращает FText::Format(FTextFormat(LOCTEXT("NumberOfStaticComponentMaskParameters", "{0} Static Component Mask Parameters")), DataVerticalBox->NumSlots())
```

<a id="sym-174018"></a>

## SStaticComponentMaskParameterWidget::CreateRowWidget

Plugins/Editor/MaterialAnalyzer/Source/Private/SAnalyzedMaterialNodeWidgetItem.cpp, строка 262 · function

```
TSharedRef<SWidget> SStaticComponentMaskParameterWidget::CreateRowWidget(FStaticComponentMaskParameterNodeRef RowData)
```

AST · строки 262–346

```
264 Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .Padding(24, 0, 0, 0) [ SNew(STextBlock) .Text(FText::FromName(RowData->ParameterName)) .HighlightText(RowData->HighlightText) ] + SHorizontalBox::Slot() .HAlign(HAlign_Right) [ SNew(SVerticalBox) +SVerticalBox::Slot() [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() .Padding(0, 0, 10, 0) [ SNew(STextBlock) .Text(FText::FromString(TEXT("R"))) ] +SHorizontalBox::Slot() .HAlign(HAlign_Right) [ SNew(STextBlock) .Text(RowData->R ? LOCTEXT("True", "True") : LOCTEXT("False", "False")) ] ] + SVerticalBox::Slot() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .Padding(0, 0, 10, 0) [ SNew(STextBlock) .Text(FText::FromString(TEXT("G"))) ] + SHorizontalBox::Slot() .HAlign(HAlign_Right) [ SNew(STextBlock) .Text(RowData->G ? LOCTEXT("True", "True") : LOCTEXT("False", "False")) ] ] + SVerticalBox::Slot() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .Padding(0, 0, 10, 0) [ SNew(STextBlock) .Text(FText::FromString(TEXT("B"))) ] + SHorizontalBox::Slot() .HAlign(HAlign_Right) [ SNew(STextBlock) .Text(RowData->B ? LOCTEXT("True", "True") : LOCTEXT("False", "False")) ] ] + SVerticalBox::Slot() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .Padding(0,0,10,0) [ SNew(STextBlock) .Text(FText::FromString(TEXT("A"))) ] + SHorizontalBox::Slot() .HAlign(HAlign_Right) [ SNew(STextBlock) .Text(RowData->A ? LOCTEXT("True", "True") : LOCTEXT("False", "False")) ] ] ]
```

<a id="sym-174019"></a>

## SStaticMaterialLayerParameterWidget::GetBaseText

Plugins/Editor/MaterialAnalyzer/Source/Private/SAnalyzedMaterialNodeWidgetItem.cpp, строка 348 · function

```
FText SStaticMaterialLayerParameterWidget::GetBaseText() const
```

AST · строки 348–351

```
350 Возвращает FText::Format(FTextFormat(LOCTEXT("NumberOfStaticMaterialLayerParameters", "{0} Static Material Layer Parameters")), DataVerticalBox->NumSlots())
```

<a id="sym-174020"></a>

## SStaticMaterialLayerParameterWidget::CreateRowWidget

Plugins/Editor/MaterialAnalyzer/Source/Private/SAnalyzedMaterialNodeWidgetItem.cpp, строка 353 · function

```
TSharedRef<SWidget> SStaticMaterialLayerParameterWidget::CreateRowWidget(FStaticMaterialLayerParameterNodeRef RowData)
```

AST · строки 353–370

```
355 Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot() .Padding(24, 0, 0, 0) [ SNew(STextBlock) .Text(FText::FromName(RowData->ParameterName)) .HighlightText(RowData->HighlightText) ] + SHorizontalBox::Slot() .Padding(2, 0, 0, 0) [ SNew(STextBlock) .Text(FText::FromString(RowData->ParameterValue)) ]
```

<a id="sym-174021"></a>

## SStaticParameterWidget::DoExpand

Plugins/Editor/MaterialAnalyzer/Source/Private/SAnalyzedMaterialNodeWidgetItem.cpp, строка 373 · function

```
FReply SStaticParameterWidget::DoExpand()
```

AST · строки 373–386

```
375 Если (bIsExpanded)
377   Вызывает DataVerticalBox->SetVisibility(EVisibility::Collapsed)
378   Записывает в bIsExpanded значение false
380 Иначе
382   Вызывает DataVerticalBox->SetVisibility(EVisibility::Visible)
383   Записывает в bIsExpanded значение true
385 Возвращает FReply::Handled()
```

<a id="sym-174022"></a>

## SStaticParameterWidget::GetExpanderImage

Plugins/Editor/MaterialAnalyzer/Source/Private/SAnalyzedMaterialNodeWidgetItem.cpp, строка 390 · function

```
const FSlateBrush * SStaticParameterWidget::GetExpanderImage() const
```

AST · строки 390–421

```
392 Объявляет — FName ResourceName;
393 Если (bIsExpanded)
395   Если (ExpanderButton->IsHovered())
397     Объявляет — static FName ExpandedHoveredName = "TreeArrow_Expanded_Hovered";
398     Записывает в ResourceName значение ExpandedHoveredName
400   Иначе
402     Объявляет — static FName ExpandedName = "TreeArrow_Expanded";
403     Записывает в ResourceName значение ExpandedName
406 Иначе
408   Если (ExpanderButton->IsHovered())
410     Объявляет — static FName CollapsedHoveredName = "TreeArrow_Collapsed_Hovered";
411     Записывает в ResourceName значение CollapsedHoveredName
413   Иначе
415     Объявляет — static FName CollapsedName = "TreeArrow_Collapsed";
416     Записывает в ResourceName значение CollapsedName
420 Возвращает StyleSet->GetBrush(ResourceName)
```

<a id="sym-174023"></a>

## SAnalyzedMaterialNodeWidgetItem::SLATE_BEGIN_ARGS

Plugins/Editor/MaterialAnalyzer/Source/Private/SAnalyzedMaterialNodeWidgetItem.h, строка 24 · function

```
SAnalyzedMaterialNodeWidgetItem::SLATE_BEGIN_ARGS(SAnalyzedMaterialNodeWidgetItem)
```

AST · строки 24–26

```
25 Инициализирует — : _MaterialInfoToVisualize()
26 Пустое тело функции.
```

<a id="sym-174024"></a>

## SAnalyzedMaterialNodeWidgetItem::Construct

Plugins/Editor/MaterialAnalyzer/Source/Private/SAnalyzedMaterialNodeWidgetItem.h, строка 40 · prototype

```
void SAnalyzedMaterialNodeWidgetItem::Construct(const FArguments & InArgs,const TSharedRef<STableViewBase> & InOwnerTableView)
```

[Разбор связанной реализации](symbols-0175.md#sym-174008)

Комментарий исходника

```
Construct child widgets that comprise this widget.

@param InArgs Declaration from which to construct this widget.
```

<a id="sym-174025"></a>

## SAnalyzedMaterialNodeWidgetItem::GenerateWidgetForColumn

Plugins/Editor/MaterialAnalyzer/Source/Private/SAnalyzedMaterialNodeWidgetItem.h, строка 44 · prototype

```
TSharedRef<SWidget> SAnalyzedMaterialNodeWidgetItem::GenerateWidgetForColumn(const FName & ColumnName)
```

[Разбор связанной реализации](symbols-0175.md#sym-174009)

Комментарий исходника

```
SMultiColumnTableRow overrides
```

<a id="sym-174026"></a>

## SAnalyzedMaterialNodeWidgetItem::FindInContentBrowser

Plugins/Editor/MaterialAnalyzer/Source/Private/SAnalyzedMaterialNodeWidgetItem.h, строка 46 · prototype

```
FReply SAnalyzedMaterialNodeWidgetItem::FindInContentBrowser()
```

[Разбор связанной реализации](symbols-0175.md#sym-174010)

<a id="sym-174027"></a>

## SAnalyzedMaterialNodeWidgetItem::GetMaterialName

Plugins/Editor/MaterialAnalyzer/Source/Private/SAnalyzedMaterialNodeWidgetItem.h, строка 47 · function

```
FText SAnalyzedMaterialNodeWidgetItem::GetMaterialName() const
```

AST · строки 47–50

```
49 Возвращает CachedMaterialName
```

<a id="sym-174028"></a>

## SAnalyzedMaterialNodeWidgetItem::GetNumberOfChildren

Plugins/Editor/MaterialAnalyzer/Source/Private/SAnalyzedMaterialNodeWidgetItem.h, строка 52 · function

```
FText SAnalyzedMaterialNodeWidgetItem::GetNumberOfChildren() const
```

AST · строки 52–55

```
54 Возвращает FText::Format(FTextFormat::FromString(TEXT("{0}/{1}")), NumberOfChildren, TotalNumberOfChildren)
```

<a id="sym-174029"></a>

## SStaticParameterWidget::SLATE_BEGIN_ARGS

Plugins/Editor/MaterialAnalyzer/Source/Private/SAnalyzedMaterialNodeWidgetItem.h, строка 75 · function

```
SStaticParameterWidget::SLATE_BEGIN_ARGS(SStaticParameterWidget)
```

AST · строки 75–78

```
76 Инициализирует — : _StyleSet(&FCoreStyle::Get()), _StaticInfos()
78 Пустое тело функции.
```

<a id="sym-174030"></a>

## SStaticParameterWidget::SStaticParameterWidget

Plugins/Editor/MaterialAnalyzer/Source/Private/SAnalyzedMaterialNodeWidgetItem.h, строка 85 · function

```
SStaticParameterWidget::SStaticParameterWidget()
```

AST · строки 85–89

```
85 Инициализирует — : bIsExpanded(false)
87 Пустое тело функции.
```

<a id="sym-174031"></a>

## SStaticParameterWidget::CreateRowWidget

Plugins/Editor/MaterialAnalyzer/Source/Private/SAnalyzedMaterialNodeWidgetItem.h, строка 91 · function

```
TSharedRef<SWidget> SStaticParameterWidget::CreateRowWidget(NodeType RowData)
```

AST · строки 91–94

```
93 Возвращает SNullWidget::NullWidget
```

<a id="sym-174032"></a>

## SStaticParameterWidget::GetBaseText

Plugins/Editor/MaterialAnalyzer/Source/Private/SAnalyzedMaterialNodeWidgetItem.h, строка 96 · prototype

```
FText SStaticParameterWidget::GetBaseText() const
```

[Разбор связанной реализации](symbols-0175.md#sym-174012)

<a id="sym-174033"></a>

## SStaticParameterWidget::Construct

Plugins/Editor/MaterialAnalyzer/Source/Private/SAnalyzedMaterialNodeWidgetItem.h, строка 98 · prototype

```
void SStaticParameterWidget::Construct(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-0175.md#sym-174011)

<a id="sym-174034"></a>

## SStaticParameterWidget::DoExpand

Plugins/Editor/MaterialAnalyzer/Source/Private/SAnalyzedMaterialNodeWidgetItem.h, строка 105 · prototype

```
FReply SStaticParameterWidget::DoExpand()
```

[Разбор связанной реализации](symbols-0175.md#sym-174021)

<a id="sym-174035"></a>

## SStaticParameterWidget::GetExpanderImage

Plugins/Editor/MaterialAnalyzer/Source/Private/SAnalyzedMaterialNodeWidgetItem.h, строка 106 · prototype

```
const FSlateBrush * SStaticParameterWidget::GetExpanderImage() const
```

[Разбор связанной реализации](symbols-0175.md#sym-174022)

<a id="sym-174036"></a>

## SBasePropertyOverrideWidget::CreateRowWidget

Plugins/Editor/MaterialAnalyzer/Source/Private/SAnalyzedMaterialNodeWidgetItem.h, строка 118 · prototype

```
TSharedRef<SWidget> SBasePropertyOverrideWidget::CreateRowWidget(FBasePropertyOverrideNodeRef RowData)
```

[Разбор связанной реализации](symbols-0175.md#sym-174014)

<a id="sym-174037"></a>

## SBasePropertyOverrideWidget::GetBaseText

Plugins/Editor/MaterialAnalyzer/Source/Private/SAnalyzedMaterialNodeWidgetItem.h, строка 120 · prototype

```
FText SBasePropertyOverrideWidget::GetBaseText() const
```

[Разбор связанной реализации](symbols-0175.md#sym-174013)

<a id="sym-174038"></a>

## SStaticSwitchParameterWidget::CreateRowWidget

Plugins/Editor/MaterialAnalyzer/Source/Private/SAnalyzedMaterialNodeWidgetItem.h, строка 126 · prototype

```
TSharedRef<SWidget> SStaticSwitchParameterWidget::CreateRowWidget(FStaticSwitchParameterNodeRef RowData)
```

[Разбор связанной реализации](symbols-0175.md#sym-174016)

<a id="sym-174039"></a>

## SStaticSwitchParameterWidget::GetBaseText

Plugins/Editor/MaterialAnalyzer/Source/Private/SAnalyzedMaterialNodeWidgetItem.h, строка 128 · prototype

```
FText SStaticSwitchParameterWidget::GetBaseText() const
```

[Разбор связанной реализации](symbols-0175.md#sym-174015)

<a id="sym-174040"></a>

## SStaticComponentMaskParameterWidget::CreateRowWidget

Plugins/Editor/MaterialAnalyzer/Source/Private/SAnalyzedMaterialNodeWidgetItem.h, строка 134 · prototype

```
TSharedRef<SWidget> SStaticComponentMaskParameterWidget::CreateRowWidget(FStaticComponentMaskParameterNodeRef RowData)
```

[Разбор связанной реализации](symbols-0175.md#sym-174018)

<a id="sym-174041"></a>

## SStaticComponentMaskParameterWidget::GetBaseText

Plugins/Editor/MaterialAnalyzer/Source/Private/SAnalyzedMaterialNodeWidgetItem.h, строка 136 · prototype

```
FText SStaticComponentMaskParameterWidget::GetBaseText() const
```

[Разбор связанной реализации](symbols-0175.md#sym-174017)

<a id="sym-174042"></a>

## SStaticMaterialLayerParameterWidget::CreateRowWidget

Plugins/Editor/MaterialAnalyzer/Source/Private/SAnalyzedMaterialNodeWidgetItem.h, строка 143 · prototype

```
TSharedRef<SWidget> SStaticMaterialLayerParameterWidget::CreateRowWidget(FStaticMaterialLayerParameterNodeRef RowData)
```

[Разбор связанной реализации](symbols-0175.md#sym-174020)

<a id="sym-174043"></a>

## SStaticMaterialLayerParameterWidget::GetBaseText

Plugins/Editor/MaterialAnalyzer/Source/Private/SAnalyzedMaterialNodeWidgetItem.h, строка 144 · prototype

```
FText SStaticMaterialLayerParameterWidget::GetBaseText() const
```

[Разбор связанной реализации](symbols-0175.md#sym-174019)

<a id="sym-174044"></a>

## SMaterialAnalyzer::SMaterialAnalyzer

Plugins/Editor/MaterialAnalyzer/Source/Private/SMaterialAnalyzer.cpp, строка 34 · function

```
SMaterialAnalyzer::SMaterialAnalyzer()
```

AST · строки 34–51

```
35 Инициализирует — : BuildBaseMaterialTreeTask(nullptr) , AnalyzeTreeTask(nullptr) , AnalyzeForIdenticalPermutationsTask(nullptr) , bWaitingForAssetRegistryLoad(false)
40 Вызывает BasePropertyOverrideNames.Empty()
41 Вызывает BasePropertyOverrideNames.Add(TEXT("bOverride_OpacityMaskClipValue"), TEXT("OpacityMaskClipValueOverride"))
42 Вызывает BasePropertyOverrideNames.Add(TEXT("bOverride_BlendMode"), TEXT("BlendModeOverride"))
43 Вызывает BasePropertyOverrideNames.Add(TEXT("bOverride_ShadingModel"), TEXT("ShadingModelOverride"))
44 Вызывает BasePropertyOverrideNames.Add(TEXT("bOverride_DitheredLODTransition"), TEXT("DitheredLODTransitionOverride"))
45 Вызывает BasePropertyOverrideNames.Add(TEXT("bOverride_CastDynamicShadowAsMasked"), TEXT("CastDynamicShadowAsMaskedOverride"))
46 Вызывает BasePropertyOverrideNames.Add(TEXT("bOverride_TwoSided"), TEXT("TwoSidedOverride"))
47 Вызывает BasePropertyOverrideNames.Add(TEXT("bOverride_bIsThinSurface"), TEXT("bIsThinSurfaceOverride"))
48 Вызывает BasePropertyOverrideNames.Add(TEXT("bOverride_OutputTranslucentVelocity"), TEXT("bOutputTranslucentVelocity"))
49 Вызывает BasePropertyOverrideNames.Add(TEXT("bOverride_bHasPixelAnimation"), TEXT("bHasPixelAnimation"))
50 Вызывает BasePropertyOverrideNames.Add(TEXT("bOverride_bEnableTessellation"), TEXT("bEnableTessellation"))
```

<a id="sym-174045"></a>

## SMaterialAnalyzer::~SMaterialAnalyzer

Plugins/Editor/MaterialAnalyzer/Source/Private/SMaterialAnalyzer.cpp, строка 53 · function

```
SMaterialAnalyzer::~SMaterialAnalyzer()
```

AST · строки 53–56

```
54 Пустое тело функции.
```

<a id="sym-174046"></a>

## FindParentAssetData

Plugins/Editor/MaterialAnalyzer/Source/Private/SMaterialAnalyzer.cpp, строка 58 · function

```
const FAssetData * FindParentAssetData(const FAssetData * InAssetData,const TArray<FAssetData> & ArrayToSearch)
```

AST · строки 58–89

```
60 Вызывает check(InAssetData != nullptr)
61 Объявляет — static const FName NAME_Parent = TEXT("Parent");
62 Объявляет — FString ParentPathString = InAssetData->GetTagValueRef<FString>(NAME_Parent);
64 Объявляет — int32 FirstCut = INDEX_NONE;
65 Вызывает ParentPathString.FindChar(L'\'', FirstCut)
67 Объявляет — FSoftObjectPath ParentPath;
69 Если (FirstCut != INDEX_NONE)
71   Записывает в ParentPath значение ParentPathString.Mid(FirstCut + 1, ParentPathString.Len() - FirstCut - 2)
73 Иначе
75   Записывает в ParentPath значение ParentPathString
78 Если (ParentPath.IsValid())
80   Возвращает ArrayToSearch.FindByPredicate( [&](FAssetData& Entry) { return Entry.GetSoftObjectPath() == ParentPath; } )
88 Возвращает nullptr
```

<a id="sym-174047"></a>

## FindParentAssetData::__anon7059ecd30102

Plugins/Editor/MaterialAnalyzer/Source/Private/SMaterialAnalyzer.cpp, строка 82 · function

```
FindParentAssetData::__anon7059ecd30102(FAssetData& Entry)
```

Лямбда AST · строки 82–84

```
81 Захват лямбды — [&]
83 Возвращает Entry.GetSoftObjectPath() == ParentPath
```

<a id="sym-174048"></a>

## SMaterialAnalyzer::Construct

Plugins/Editor/MaterialAnalyzer/Source/Private/SMaterialAnalyzer.cpp, строка 91 · function

```
void SMaterialAnalyzer::Construct(const FArguments & InArgs,const TSharedRef<SDockTab> & ConstructUnderMajorTab,const TSharedPtr<SWindow> & ConstructUnderWindow)
```

AST · строки 91–257

```
93 Объявляет — TArray<const UClass*> AllowedClasses;
94 Вызывает AllowedClasses.Add(UMaterialInterface::StaticClass())
96 Объявляет — TSharedRef<SWidget> AssetPickerWidget = SNew(SObjectPropertyEntryBox) .ObjectPath(this, &SMaterialAnalyzer::GetCurrentAssetPath) .AllowedClass(UMaterialInterface::StaticClass()) .OnObjectChanged(this, &SMaterialAnalyzer::OnAssetSelected) .AllowClear(false) .DisplayUseSelected(true) .DisplayBrowse(true) .NewAssetFactories(TArray<UFactory*>()) .IsEnabled(this, &SMaterialAnalyzer::IsMaterialSelectionAllowed);
106 Операция — this->ChildSlot [ SNew(SBorder) .BorderImage(FCoreStyle::Get().GetBrush("ToolPanel.GroupBorder")) .BorderBackgroundColor(FLinearColor::Gray) // Darken the outer border [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .Padding(FMargin(5.0f, 5.0f, 5.0f, 5.0f)) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(LOCTEXT("MaterialToAnalyzeLabel", "Material To Analyze: ")) ] + SHorizontalBox::Slot() .FillWidth(0.4f) [ AssetPickerWidget ] + SHorizontalBox::Slot() .FillWidth(0.4f) [ SNew(SFilterSearchBox) .HintText(LOCTEXT("MaterialParametersToFilterHint", "Parameters to Filter...")) .ToolTipText(LOCTEXT("FilterSearchHint", "Type here to search (pressing enter selects the results)")) .OnTextCommitted(this, &SMaterialAnalyzer::OnParameterFilterChanged) ] +SHorizontalBox::Slot() .FillWidth(0.2f) [ SNew(SButton) .ButtonStyle(FAppStyle::Get(), "ButtonStyle") .OnClicked(this, &SMaterialAnalyzer::OnExportAnalyzedMaterialToCSV) .ContentPadding(FMargin(2.0f)) .Content() [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() .Padding(2.0f) [ SNew(SImage) .Image(FAppStyle::Get().GetBrush("Icons.Save")) .ColorAndOpacity(FSlateColor(EStyleColor::Black)) ] +SHorizontalBox::Slot() .AutoWidth() .Padding(2.0f) [ SNew(STextBlock) .Text(LOCTEXT("ExportToCSV", "Export to CSV")) .ColorAndOpacity(FSlateColor(EStyleColor::Black)) ] ] ] ] + SVerticalBox::Slot() .FillHeight(1.0f) [ SNew(SSplitter) .Orientation(EOrientation::Orient_Vertical) + SSplitter::Slot() [ SNew(SBorder) .Padding(0) .BorderImage(FCoreStyle::Get().GetBrush("ToolPanel.GroupBorder")) [ SAssignNew(MaterialTree, SAnalyzedMaterialTree) .TreeItemsSource(&MaterialTreeRoot) .OnGenerateRow(this, &SMaterialAnalyzer::HandleReflectorTreeGenerateRow) .OnGetChildren(this, &SMaterialAnalyzer::HandleReflectorTreeGetChildren) .OnSetExpansionRecursive(this, &SMaterialAnalyzer::HandleReflectorTreeRecursiveExpansion) .HeaderRow ( SNew(SHeaderRow) + SHeaderRow::Column(SAnalyzedMaterialNodeWidgetItem::NAME_MaterialName) .DefaultLabel(LOCTEXT("MaterialNameLabel", "Material Name")) .FillWidth(0.80f) + SHeaderRow::Column(SAnalyzedMaterialNodeWidgetItem::NAME_NumberOfChildren) .DefaultLabel(LOCTEXT("NumberOfMaterialChildrenLabel", "Number of Children (Direct/Total)")) + SHeaderRow::Column(SAnalyzedMaterialNodeWidgetItem::NAME_BasePropertyOverrides) .DefaultLabel(LOCTEXT("BasePropertyOverridesLabel", "Base Property Overrides")) + SHeaderRow::Column(SAnalyzedMaterialNodeWidgetItem::NAME_MaterialLayerParameters) .DefaultLabel(LOCTEXT("MaterialLayerParametersLabel", "Material Layer Parameters")) + SHeaderRow::Column(SAnalyzedMaterialNodeWidgetItem::NAME_StaticSwitchParameters) .DefaultLabel(LOCTEXT("StaticSwitchParametersLabel", "Static Switch Parameters")) + SHeaderRow::Column(SAnalyzedMaterialNodeWidgetItem::NAME_StaticComponentMaskParameters) .DefaultLabel(LOCTEXT("StaticComponenetMaskParametersLabel", "Static Component Mask Parameters")) ) ] ] + SSplitter::Slot() [ SNew(SBorder) .BorderImage(FCoreStyle::Get().GetBrush("ToolPanel.GroupBorder")) .BorderBackgroundColor(FLinearColor::Gray) // Darken the outer border [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(LOCTEXT("SuggestionsLabel", "Suggestions")) ] + SVerticalBox::Slot() [ SAssignNew(SuggestionsBox, SScrollBox) ] ] ] ] + SVerticalBox::Slot() .AutoHeight() .VAlign(EVerticalAlignment::VAlign_Bottom) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .VAlign(VAlign_Center) [ SAssignNew(StatusBox, STextBlock) .Text(LOCTEXT("DoneLabel", "Done")) ] +SHorizontalBox::Slot() .HAlign(HAlign_Right) .Padding(0,0,4,0) [ SAssignNew(StatusThrobber, SThrobber) .Animate(SThrobber::EAnimation::None) ] ] ] ]
246 Объявляет — FAssetRegistryModule& AssetRegistryModule = FModuleManager::LoadModuleChecked<FAssetRegistryModule>(TEXT("AssetRegistry"));
247 Если (AssetRegistryModule.Get().IsLoadingAssets())
249   Вызывает StartAsyncWork(LOCTEXT("WaitingForAssetRegistry", "Waiting for Asset Registry to finish loading"))
250   Записывает в bWaitingForAssetRegistryLoad значение true
252 Иначе
254   Вызывает SetupAssetRegistryCallbacks()
255   Вызывает BuildBasicMaterialTree()
```

<a id="sym-174049"></a>

## SMaterialAnalyzer::SetupAssetRegistryCallbacks

Plugins/Editor/MaterialAnalyzer/Source/Private/SMaterialAnalyzer.cpp, строка 259 · function

```
void SMaterialAnalyzer::SetupAssetRegistryCallbacks()
```

AST · строки 259–263

```
261 Объявляет — FAssetRegistryModule& AssetRegistryModule = FModuleManager::LoadModuleChecked<FAssetRegistryModule>(TEXT("AssetRegistry"));
262 Вызывает AssetRegistryModule.Get().OnAssetAdded().AddSP(this, &SMaterialAnalyzer::OnAssetAdded)
```

<a id="sym-174050"></a>

## SMaterialAnalyzer::OnAssetAdded

Plugins/Editor/MaterialAnalyzer/Source/Private/SMaterialAnalyzer.cpp, строка 265 · function

```
void SMaterialAnalyzer::OnAssetAdded(const FAssetData & InAssetData)
```

AST · строки 265–271

```
267 Если (InAssetData.IsInstanceOf(UMaterialInterface::StaticClass()))
269   Вызывает RecentlyAddedAssetData.Add(InAssetData)
```

<a id="sym-174051"></a>

## SMaterialAnalyzer::OnAssetSelected

Plugins/Editor/MaterialAnalyzer/Source/Private/SMaterialAnalyzer.cpp, строка 273 · function

```
void SMaterialAnalyzer::OnAssetSelected(const FAssetData & AssetData)
```

AST · строки 273–280

```
275 Если (AnalyzeTreeTask == nullptr)
277   Записывает в CurrentlySelectedAsset значение AssetData
278   Вызывает UpdateViewForSelectedAsset()
```

<a id="sym-174052"></a>

## SMaterialAnalyzer::OnParameterFilterChanged

Plugins/Editor/MaterialAnalyzer/Source/Private/SMaterialAnalyzer.cpp, строка 282 · function

```
void SMaterialAnalyzer::OnParameterFilterChanged(const FText & Filter,const ETextCommit::Type InTextAction)
```

AST · строки 282–297

```
284 Если (AnalyzeTreeTask == nullptr)
286   Записывает в ParameterFilter значение Filter
287   Записывает в bHasParameterFilterChanged значение true
292   Если (CurrentlySelectedAsset.IsValid())
294     Вызывает RecentlyAddedAssetData.Add(CurrentlySelectedAsset)
```

<a id="sym-174053"></a>

## WriteAnalyzedMaterialNodeToCSVStringInternal

Plugins/Editor/MaterialAnalyzer/Source/Private/SMaterialAnalyzer.cpp, строка 299 · function

```
void WriteAnalyzedMaterialNodeToCSVStringInternal(const FAnalyzedMaterialNodeRef & Node,FDiagnosticTableWriterCSV & CSVTable)
```

AST · строки 299–362

```
301 Объявляет — auto AddCSVCell = [&CSVTable](int32 NumElements, const TFunction<FString(int32 ElementIndex)>& ElementNameCallback) -> void { FString Cell; for (int32 ElementIndex = 0; ElementIndex < NumElements; ++ElementIndex) { Cell += ElementNameCallback(ElementIndex); if (ElementIndex + 1 < NumElements) { Cell += TEXT("\n"); } } CSVTable.AddColumn(TEXT("%s"), *Cell); };
315 Объявляет — FString Output;
317 Вызывает CSVTable.AddColumn(TEXT("%s"), *Node->AssetData.AssetName.ToString())
319 Вызывает AddCSVCell( Node->BasePropertyOverrides.Num(), [Node](int32 ElementIndex) { return FString::Printf(TEXT("%s ( %f )"), *Node->BasePropertyOverrides[ElementIndex]->ParameterName.ToString(), Node->BasePropertyOverrides[ElementIndex]->ParameterValue); } )
326 Вызывает AddCSVCell( Node->MaterialLayerParameters.Num(), [Node](int32 ElementIndex) { return FString::Printf(TEXT("%s ( %s )"), *Node->MaterialLayerParameters[ElementIndex]->ParameterName.ToString(), *Node->MaterialLayerParameters[ElementIndex]->ParameterValue); } )
333 Вызывает AddCSVCell( Node->StaticSwitchParameters.Num(), [Node](int32 ElementIndex) { return FString::Printf(TEXT("%s ( %s )"), *Node->StaticSwitchParameters[ElementIndex]->ParameterName.ToString(), Node->StaticSwitchParameters[ElementIndex]->ParameterValue ? TEXT("True") : TEXT("False")); } )
340 Вызывает AddCSVCell( Node->StaticComponentMaskParameters.Num(), [Node](int32 ElementIndex) { const FStaticComponentMaskParameterNode& Parameter = *Node->StaticComponentMaskParameters[ElementIndex]; return FString::Printf( TEXT("%s ( %s%s%s%s )"), *Parameter.ParameterName.ToString(), Parameter.R ? TEXT("R") : TEXT("_"), Parameter.G ? TEXT("G") : TEXT("_"), Parameter.B ? TEXT("B") : TEXT("_"), Parameter.A ? TEXT("A") : TEXT("_") ); } )
356 Вызывает CSVTable.CycleRow()
358 Перебор — for (const FAnalyzedMaterialNodeRef& ChildNode : Node->GetChildNodes())
360   Вызывает WriteAnalyzedMaterialNodeToCSVStringInternal(ChildNode, CSVTable)
```

<a id="sym-174054"></a>

## WriteAnalyzedMaterialNodeToCSVStringInternal::__anon7059ecd30202

Plugins/Editor/MaterialAnalyzer/Source/Private/SMaterialAnalyzer.cpp, строка 302 · function

```
void WriteAnalyzedMaterialNodeToCSVStringInternal::__anon7059ecd30202(int32 NumElements, const TFunction<FString(int32 ElementIndex)>& ElementNameCallback)
```

Лямбда AST · строки 302–313

```
301 Захват лямбды — [&CSVTable]
303 Объявляет — FString Cell;
304 Цикл — for (int32 ElementIndex = 0; ElementIndex < NumElements; ++ElementIndex)
306   Обновляет Cell операцией += с ElementNameCallback(ElementIndex)
307   Если (ElementIndex + 1 < NumElements)
309     Обновляет Cell операцией += с TEXT("\n")
312 Вызывает CSVTable.AddColumn(TEXT("%s"), *Cell)
```

<a id="sym-174055"></a>

## WriteAnalyzedMaterialNodeToCSVStringInternal::__anon7059ecd30302

Plugins/Editor/MaterialAnalyzer/Source/Private/SMaterialAnalyzer.cpp, строка 322 · function

```
WriteAnalyzedMaterialNodeToCSVStringInternal::__anon7059ecd30302(int32 ElementIndex)
```

Лямбда AST · строки 322–324

```
321 Захват лямбды — [Node]
323 Возвращает FString::Printf(TEXT("%s ( %f )"), *Node->BasePropertyOverrides[ElementIndex]->ParameterName.ToString(), Node->BasePropertyOverrides[ElementIndex]->ParameterValue)
```

<a id="sym-174056"></a>

## WriteAnalyzedMaterialNodeToCSVStringInternal::__anon7059ecd30402

Plugins/Editor/MaterialAnalyzer/Source/Private/SMaterialAnalyzer.cpp, строка 329 · function

```
WriteAnalyzedMaterialNodeToCSVStringInternal::__anon7059ecd30402(int32 ElementIndex)
```

Лямбда AST · строки 329–331

```
328 Захват лямбды — [Node]
330 Возвращает FString::Printf(TEXT("%s ( %s )"), *Node->MaterialLayerParameters[ElementIndex]->ParameterName.ToString(), *Node->MaterialLayerParameters[ElementIndex]->ParameterValue)
```

<a id="sym-174057"></a>

## WriteAnalyzedMaterialNodeToCSVStringInternal::__anon7059ecd30502

Plugins/Editor/MaterialAnalyzer/Source/Private/SMaterialAnalyzer.cpp, строка 336 · function

```
WriteAnalyzedMaterialNodeToCSVStringInternal::__anon7059ecd30502(int32 ElementIndex)
```

Лямбда AST · строки 336–338

```
335 Захват лямбды — [Node]
337 Возвращает FString::Printf(TEXT("%s ( %s )"), *Node->StaticSwitchParameters[ElementIndex]->ParameterName.ToString(), Node->StaticSwitchParameters[ElementIndex]->ParameterValue ? TEXT("True") : TEXT("False"))
```

<a id="sym-174058"></a>

## WriteAnalyzedMaterialNodeToCSVStringInternal::__anon7059ecd30602

Plugins/Editor/MaterialAnalyzer/Source/Private/SMaterialAnalyzer.cpp, строка 343 · function

```
WriteAnalyzedMaterialNodeToCSVStringInternal::__anon7059ecd30602(int32 ElementIndex)
```

Лямбда AST · строки 343–353

```
342 Захват лямбды — [Node]
344 Объявляет — const FStaticComponentMaskParameterNode& Parameter = *Node->StaticComponentMaskParameters[ElementIndex];
345 Возвращает FString::Printf( TEXT("%s ( %s%s%s%s )"), *Parameter.ParameterName.ToString(), Parameter.R ? TEXT("R") : TEXT("_"), Parameter.G ? TEXT("G") : TEXT("_"), Parameter.B ? TEXT("B") : TEXT("_"), Parameter.A ? TEXT("A") : TEXT("_") )
```

<a id="sym-174059"></a>

## WriteAnalyzedMaterialNodeToCSVString

Plugins/Editor/MaterialAnalyzer/Source/Private/SMaterialAnalyzer.cpp, строка 364 · function

```
void WriteAnalyzedMaterialNodeToCSVString(const FAnalyzedMaterialNodeRef & Node,FDiagnosticTableWriterCSV & CSVTable)
```

AST · строки 364–374

```
366 Вызывает CSVTable.AddColumn(TEXT("MATERIAL"))
367 Вызывает CSVTable.AddColumn(TEXT("BASE PROPERTY OVERRIDES"))
368 Вызывает CSVTable.AddColumn(TEXT("LAYER PARAMETERS"))
369 Вызывает CSVTable.AddColumn(TEXT("STATIC SWITCHES"))
370 Вызывает CSVTable.AddColumn(TEXT("STATIC COMPONENT MASKS"))
371 Вызывает CSVTable.CycleRow()
373 Вызывает WriteAnalyzedMaterialNodeToCSVStringInternal(Node, CSVTable)
```

<a id="sym-174060"></a>

## SaveFileDialog

Plugins/Editor/MaterialAnalyzer/Source/Private/SMaterialAnalyzer.cpp, строка 376 · function

```
bool SaveFileDialog(const FString & Title,const FString & FileTypes,FString & OutFilename,FString & InOutLastFileanme)
```

AST · строки 376–402

```
378 Вызывает OutFilename.Empty()
380 Объявляет — TArray<FString> OutFilenames;
381 Если (IDesktopPlatform* DesktopPlatform = FDesktopPlatformModule::Get())
383   Объявляет — const bool bFileChosen = DesktopPlatform->SaveFileDialog( FSlateApplication::Get().FindBestParentWindowHandleForDialogs(nullptr), Title, FPaths::GetPath(InOutLastFileanme), FPaths::GetPathLeaf(InOutLastFileanme), FileTypes, EFileDialogFlags::None, OutFilenames );
392   Если (bFileChosen && OutFilenames.Num() > 0)
395     Записывает в OutFilename значение OutFilenames[0]
396     Записывает в InOutLastFileanme значение OutFilenames[0]
397     Возвращает true
401 Возвращает false
```

<a id="sym-174061"></a>

## SMaterialAnalyzer::OnExportAnalyzedMaterialToCSV

Plugins/Editor/MaterialAnalyzer/Source/Private/SMaterialAnalyzer.cpp, строка 404 · function

```
FReply SMaterialAnalyzer::OnExportAnalyzedMaterialToCSV()
```

AST · строки 404–424

```
406 Если (!MaterialTreeRoot.IsEmpty())
408   Объявляет — FString ExportFilename;
409   Объявляет — static FString LastUsedFilename = FPaths::Combine(FPaths::GetProjectFilePath(), TEXT("Saved"), TEXT("Logs"), TEXT("MaterialProperties.csv"));
410   Если (SaveFileDialog(NSLOCTEXT("UnrealEd", "Export", "Export").ToString(), TEXT("Comma Separated Value (CSV) Files|*.csv"), ExportFilename, LastUsedFilename))
412     Если (TUniquePtr<FArchive> CSVTableFile = TUniquePtr<FArchive>{ IFileManager::Get().CreateFileWriter(*ExportFilename) })
414       Объявляет — FDiagnosticTableWriterCSV CSVTable{ CSVTableFile.Get() };
415       Вызывает WriteAnalyzedMaterialNodeToCSVString(MaterialTreeRoot[0], CSVTable)
417     Иначе
419       Вызывает FPlatformMisc::MessageBoxExt(EAppMsgType::Ok, TEXT("Export operation failed!"), *NSLOCTEXT("UnrealEd", "Error", "!").ToString())
423 Возвращает FReply::Handled()
```

<a id="sym-174062"></a>

## SMaterialAnalyzer::UpdateViewForSelectedAsset

Plugins/Editor/MaterialAnalyzer/Source/Private/SMaterialAnalyzer.cpp, строка 426 · function

```
void SMaterialAnalyzer::UpdateViewForSelectedAsset()
```

AST · строки 426–459

```
428 Если (CurrentlySelectedAsset.IsValid())
430   Объявляет — const FAssetData* ParentAssetData = &CurrentlySelectedAsset;
431   Объявляет — const FAssetData* NextParentAssetData = FindParentAssetData(&CurrentlySelectedAsset, AssetDataArray);
433   Цикл с условием — while (NextParentAssetData != nullptr)
435     Записывает в ParentAssetData значение NextParentAssetData
436     Записывает в NextParentAssetData значение FindParentAssetData(ParentAssetData, AssetDataArray)
440   Вызывает MaterialTreeRoot.Empty(1)
442   Объявляет — FAnalyzedMaterialNodeRef* NewRoot = AllMaterialTreeRoots.FindByPredicate([&](FAnalyzedMaterialNodeRef& Entry) { return Entry->ObjectPath == ParentAssetData->GetSoftObjectPath(); });
446   Вызывает check(NewRoot != nullptr)
448   Вызывает MaterialTreeRoot.Add(*NewRoot)
450   Вызывает MaterialTree->RequestTreeRefresh()
452   Вызывает SuggestionsBox->ClearChildren()
454   Записывает в AnalyzeTreeTask значение new FAsyncTask<FAnalyzeMaterialTreeAsyncTask>(*NewRoot, AssetDataArray, ParameterFilter)
456   Вызывает StartAsyncWork(FText::Format(LOCTEXT("AnalyzingMaterial", "Analyzing {0}"), FText::FromString(AnalyzeTreeTask->GetTask().CurrentMaterialNode->Path)))
457   Вызывает AnalyzeTreeTask->StartBackgroundTask()
```

<a id="sym-174063"></a>

## SMaterialAnalyzer::UpdateViewForSelectedAsset::__anon7059ecd30702

Plugins/Editor/MaterialAnalyzer/Source/Private/SMaterialAnalyzer.cpp, строка 443 · function

```
SMaterialAnalyzer::UpdateViewForSelectedAsset::__anon7059ecd30702(FAnalyzedMaterialNodeRef& Entry)
```

Лямбда AST · строки 443–445

```
442 Захват лямбды — [&]
444 Возвращает Entry->ObjectPath == ParentAssetData->GetSoftObjectPath()
```

<a id="sym-174064"></a>

## SMaterialAnalyzer::Tick

Plugins/Editor/MaterialAnalyzer/Source/Private/SMaterialAnalyzer.cpp, строка 461 · function

```
void SMaterialAnalyzer::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 461–579

```
463 Вызывает SCompoundWidget::Tick(AllottedGeometry, InCurrentTime, InDeltaTime)
465 Если (bWaitingForAssetRegistryLoad)
467   Объявляет — FAssetRegistryModule& AssetRegistryModule = FModuleManager::LoadModuleChecked<FAssetRegistryModule>(TEXT("AssetRegistry"));
468   Если (!AssetRegistryModule.Get().IsLoadingAssets())
470     Вызывает SetupAssetRegistryCallbacks()
471     Вызывает BuildBasicMaterialTree()
472     Записывает в bWaitingForAssetRegistryLoad значение false
475 Иначе
477   Если (BuildBaseMaterialTreeTask != nullptr && BuildBaseMaterialTreeTask->IsDone())
479     Операция — delete BuildBaseMaterialTreeTask
480     Записывает в BuildBaseMaterialTreeTask значение nullptr
481     Вызывает AsyncWorkFinished(FText::Format(FTextFormat(LOCTEXT("DoneWithMaterialInterfaces", "Done with {0} MaterialInterfaces")), GetTotalNumberOfMaterialNodes()))
485     Если (bHasParameterFilterChanged)
487       Вызывает UpdateViewForSelectedAsset()
488       Записывает в bHasParameterFilterChanged значение false
490     Иначе
492       Вызывает MaterialTree->RequestTreeRefresh()
496   Если (BuildBaseMaterialTreeTask == nullptr && RecentlyAddedAssetData.Num() > 0)
502     Вызывает AssetDataArray.Append(RecentlyAddedAssetData)
503     Вызывает RecentlyAddedAssetData.Empty()
504     Вызывает AllMaterialTreeRoots.Empty(AllMaterialTreeRoots.Num())
506     Записывает в BuildBaseMaterialTreeTask значение new FAsyncTask<FBuildBasicMaterialTreeAsyncTask>(AllMaterialTreeRoots, AssetDataArray)
507     Вызывает BuildBaseMaterialTreeTask->StartBackgroundTask()
509     Вызывает StartAsyncWork(LOCTEXT("BuildingBasicTree", "Building Basic MaterialTree"))
512   Если (AnalyzeTreeTask != nullptr && AnalyzeTreeTask->IsDone())
514     Если (AnalyzeTreeTask->GetTask().LoadNextMaterial())
516       Вызывает StartAsyncWork(FText::Format(LOCTEXT("AnalyzingMaterial", "Analyzing {0}"), FText::FromString(AnalyzeTreeTask->GetTask().CurrentMaterialNode->Path)))
517       Вызывает AnalyzeTreeTask->StartBackgroundTask()
519     Иначе
521       Вызывает MaterialTree->RequestListRefresh()
525       Записывает в AnalyzeForIdenticalPermutationsTask значение new FAsyncTask<FAnalyzeForIdenticalPermutationsAsyncTask>(AnalyzeTreeTask->GetTask().MaterialTreeRoot)
526       Вызывает AnalyzeForIdenticalPermutationsTask->StartBackgroundTask()
528       Операция — delete AnalyzeTreeTask
529       Записывает в AnalyzeTreeTask значение nullptr
531       Вызывает StartAsyncWork(LOCTEXT("AnalyzingTreeForIdenticalPermutations", "Analyzing material tree for identical permutations"))
535   Если (AnalyzeForIdenticalPermutationsTask != nullptr && AnalyzeForIdenticalPermutationsTask->IsDone())
537     Вызывает MaterialTree->RequestListRefresh()
538     Вызывает AsyncWorkFinished(LOCTEXT("Done", "Done!"))
540     Объявляет — TMultiMap<int32, FPermutationSuggestionData> Suggestions = AnalyzeForIdenticalPermutationsTask->GetTask().GetSuggestions();
542     Вызывает Suggestions.KeySort([](int32 A, int32 B) { return A > B; // sort to show most improvement possibility first })
549     Объявляет — int32 BackgroundColorCounter = 0;
550     Вызывает SuggestionDataArray.Empty()
551     Цикл — for (auto It = Suggestions.CreateConstIterator(); It; ++It)
553       Объявляет — TSharedPtr<FPermutationSuggestionView> SuggestionHeader = MakeShareable(new FPermutationSuggestionView());
554       Записывает в SuggestionHeader->Header значение It.Value().Header
555       Перебор — for (FString Material : It.Value().Materials)
557         Объявляет — TSharedPtr<FPermutationSuggestionView> SuggestionChild = MakeShareable(new FPermutationSuggestionView());
558         Записывает в SuggestionChild->Header значение FText::FromString(Material)
559         Вызывает SuggestionHeader->Children.Add(SuggestionChild)
561       Вызывает SuggestionDataArray.Add(SuggestionHeader)
564     Операция — SuggestionsBox->AddSlot() [ SAssignNew(SuggestionsTree, STreeView<TSharedPtr<FPermutationSuggestionView>>) .TreeItemsSource(&SuggestionDataArray) .OnGenerateRow(this, &SMaterialAnalyzer::OnGenerateSuggestionRow) .OnGetChildren(this, &SMaterialAnalyzer::OnGetSuggestionChildren) ]
575     Операция — delete AnalyzeForIdenticalPermutationsTask
576     Записывает в AnalyzeForIdenticalPermutationsTask значение nullptr
```

<a id="sym-174065"></a>

## SMaterialAnalyzer::Tick::__anon7059ecd30802

Plugins/Editor/MaterialAnalyzer/Source/Private/SMaterialAnalyzer.cpp, строка 542 · function

```
SMaterialAnalyzer::Tick::__anon7059ecd30802(int32 A, int32 B)
```

Лямбда AST · строки 542–544

```
542 Захват лямбды — []
543 Возвращает A > B
```

<a id="sym-174066"></a>

## SMaterialAnalyzer::OnGenerateSuggestionRow

Plugins/Editor/MaterialAnalyzer/Source/Private/SMaterialAnalyzer.cpp, строка 581 · function

```
TSharedRef<ITableRow> SMaterialAnalyzer::OnGenerateSuggestionRow(TSharedPtr<FPermutationSuggestionView> Item,const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 581–649

```
583 Если (Item->Children.Num() > 0)
585   Возвращает SNew(STableRow<TSharedPtr<FPermutationSuggestionView>>, OwnerTable) [ SNew(SVerticalBox) +SVerticalBox::Slot() .AutoHeight() .VAlign(VAlign_Bottom) [ SNew(SEditableText) .IsReadOnly(true) .Text(Item->Header) ] + SVerticalBox::Slot() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() [ SNew(STextBlock) .Visibility(this, &SMaterialAnalyzer::ShouldShowAdvancedRecommendations, Item) .Text(LOCTEXT("PermutationRecommendation", "It is recommended that you reparent them in a way so only dynamic parameters differ.")) ] + SHorizontalBox::Slot() .FillWidth(1.0f) [ SNullWidget::NullWidget ] +SHorizontalBox::Slot() .AutoWidth() [ SNew(SButton) .ButtonStyle(FAppStyle::Get(), "SimpleSharpButton") .Visibility(this, &SMaterialAnalyzer::ShouldShowAdvancedRecommendations, Item) .OnClicked(this, &SMaterialAnalyzer::CreateLocalSuggestionCollectionClicked, Item) .ContentPadding(FMargin(2.0f)) .Content() [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() .Padding(2.0f) [ SNew(SImage) .Image(FAppStyle::Get().GetBrush("Icons.Plus")) .ColorAndOpacity(FSlateColor(EStyleColor::Black)) ] +SHorizontalBox::Slot() .AutoWidth() .Padding(2.0f) [ SNew(STextBlock) .Text(LOCTEXT("CreateLocalCollection", "Create Local Collection")) .ColorAndOpacity(FSlateColor(EStyleColor::Black)) ] ] ] ] ]
643 Возвращает SNew(STableRow<TSharedPtr<FPermutationSuggestionView>>, OwnerTable) [ SNew(SEditableText) .IsReadOnly(true) .Text(Item->Header) ]
```

<a id="sym-174067"></a>

## SMaterialAnalyzer::ShouldShowAdvancedRecommendations

Plugins/Editor/MaterialAnalyzer/Source/Private/SMaterialAnalyzer.cpp, строка 651 · function

```
EVisibility SMaterialAnalyzer::ShouldShowAdvancedRecommendations(TSharedPtr<FPermutationSuggestionView> Item) const
```

AST · строки 651–654

```
653 Возвращает SuggestionsTree->IsItemExpanded(Item) ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-174068"></a>

## SMaterialAnalyzer::OnGetSuggestionChildren

Plugins/Editor/MaterialAnalyzer/Source/Private/SMaterialAnalyzer.cpp, строка 656 · function

```
void SMaterialAnalyzer::OnGetSuggestionChildren(TSharedPtr<FPermutationSuggestionView> InParent,TArray<TSharedPtr<FPermutationSuggestionView>> & OutChildren)
```

Выполняет присваивание OutChildren из InParent->Children. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 656–659

```
658 Записывает в OutChildren значение InParent->Children
```

<a id="sym-174069"></a>

## SMaterialAnalyzer::CreateLocalSuggestionCollectionClicked

Plugins/Editor/MaterialAnalyzer/Source/Private/SMaterialAnalyzer.cpp, строка 661 · function

```
FReply SMaterialAnalyzer::CreateLocalSuggestionCollectionClicked(TSharedPtr<FPermutationSuggestionView> InSuggestion)
```

AST · строки 661–710

```
663 Объявляет — TArray<TSharedPtr<ICollectionContainer>> CollectionContainers;
664 Вызывает FCollectionManagerModule::GetModule().Get().GetVisibleCollectionContainers(CollectionContainers)
666 Если (CollectionContainers.Num() == 1)
668   Вызывает CreateLocalSuggestionCollection(*CollectionContainers[0], *InSuggestion)
670 Иначе
673   Объявляет — FMenuBuilder MenuBuilder(/*bInShouldCloseWindowAfterMenuSelection=*/true, nullptr);
675   Вызывает MenuBuilder.BeginSection(NAME_None, LOCTEXT("MaterialAnalyzerCollectionContainersMenuHeading", "Collection Containers"))
677   Перебор — for (const TSharedPtr<ICollectionContainer>& CollectionContainer : CollectionContainers)
679     Вызывает MenuBuilder.AddMenuEntry( CollectionContainer->GetCollectionSource()->GetTitle(), TAttribute<FText>(), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([this, CollectionContainer, InSuggestion]() { CreateLocalSuggestionCollection(*CollectionContainer, *InSuggestion); }), FCanExecuteAction::CreateLambda([CollectionContainer]() { return !CollectionContainer->IsReadOnly(ECollectionShareType::CST_Local); })))
694   Вызывает MenuBuilder.EndSection()
696   Объявляет — FWidgetPath WidgetPath;
697   Если (FSlateApplication::Get().GeneratePathToWidgetUnchecked(AsShared(), WidgetPath))
699     Вызывает FSlateApplication::Get().PushMenu( AsShared(), WidgetPath, MenuBuilder.MakeWidget(), FSlateApplication::Get().GetCursorPos(), FPopupTransitionEffect(FPopupTransitionEffect::TopMenu) )
709 Возвращает FReply::Handled()
```

<a id="sym-174070"></a>

## SMaterialAnalyzer::CreateLocalSuggestionCollectionClicked::__anon7059ecd30902

Plugins/Editor/MaterialAnalyzer/Source/Private/SMaterialAnalyzer.cpp, строка 685 · function

```
SMaterialAnalyzer::CreateLocalSuggestionCollectionClicked::__anon7059ecd30902()
```

Лямбда AST · строки 685–687

```
684 Захват лямбды — [this, CollectionContainer, InSuggestion]
686 Вызывает CreateLocalSuggestionCollection(*CollectionContainer, *InSuggestion)
```

<a id="sym-174071"></a>

## SMaterialAnalyzer::CreateLocalSuggestionCollectionClicked::__anon7059ecd30a02

Plugins/Editor/MaterialAnalyzer/Source/Private/SMaterialAnalyzer.cpp, строка 689 · function

```
SMaterialAnalyzer::CreateLocalSuggestionCollectionClicked::__anon7059ecd30a02()
```

Лямбда AST · строки 689–691

```
688 Захват лямбды — [CollectionContainer]
690 Возвращает !CollectionContainer->IsReadOnly(ECollectionShareType::CST_Local)
```

<a id="sym-174072"></a>

## SMaterialAnalyzer::CreateLocalSuggestionCollection

Plugins/Editor/MaterialAnalyzer/Source/Private/SMaterialAnalyzer.cpp, строка 712 · function

```
void SMaterialAnalyzer::CreateLocalSuggestionCollection(ICollectionContainer & InCollectionContainer,const FPermutationSuggestionView & InSuggestion)
```

AST · строки 712–751

```
714 Объявляет — TArray<FString> AllSelectedPackageNames;
715 Объявляет — ECollectionShareType::Type ShareType = ECollectionShareType::CST_Local;
716 Перебор — for (TSharedPtr<FPermutationSuggestionView> Child : InSuggestion.Children)
718   Вызывает AllSelectedPackageNames.Add(Child->Header.ToString())
721 Если (AllSelectedPackageNames.Num() > 0)
723   Объявляет — FString FirstAssetString = CurrentlySelectedAsset.AssetName.ToString() + TEXT("_") + FString::FromInt(InSuggestion.Children.Num());
724   Объявляет — FName FirstAssetName = FName(*FirstAssetString);
726   Вызывает InCollectionContainer.CreateUniqueCollectionName(FirstAssetName, ShareType, FirstAssetName)
728   Объявляет — FAssetRegistryModule& AssetRegistryModule = FModuleManager::LoadModuleChecked<FAssetRegistryModule>(TEXT("AssetRegistry"));
729   Объявляет — TArray<FName> PackageNamesToAddToCollection;
731   Объявляет — TArray<FName> PackageNameSet;
732   Перебор — for (FString PackageToAdd : AllSelectedPackageNames)
734     Вызывает PackageNameSet.Add(FName(*FPaths::GetBaseFilename(*PackageToAdd, false)))
738   Объявляет — const FText MaterialAnalyzerText = LOCTEXT("MaterialAnalyzerPrefix", "MaterialAnalyzer");
739   Объявляет — FName ParentName = FName(*MaterialAnalyzerText.ToString());
740   Если (!InCollectionContainer.CollectionExists(ParentName, ShareType))
742     Вызывает InCollectionContainer.CreateCollection(ParentName, ShareType, ECollectionStorageMode::Static)
745   Объявляет — const bool bCollectionSucceeded = IAssetManagerEditorModule::Get().WriteCollection(InCollectionContainer, FirstAssetName, ShareType, PackageNameSet, true);
746   Если (bCollectionSucceeded)
748     Вызывает InCollectionContainer.ReparentCollection(FirstAssetName, ShareType, ParentName, ShareType)
```

<a id="sym-174073"></a>

## SMaterialAnalyzer::StartAsyncWork

Plugins/Editor/MaterialAnalyzer/Source/Private/SMaterialAnalyzer.cpp, строка 753 · function

```
void SMaterialAnalyzer::StartAsyncWork(const FText & WorkText)
```

AST · строки 753–767

```
755 Записывает в bIsAsyncWorkInProgress значение true
757 Если (StatusBox.IsValid())
759   Вызывает StatusBox->SetText(WorkText)
762 Если (StatusThrobber.IsValid())
764   Вызывает StatusThrobber->SetAnimate(SThrobber::Horizontal)
765   Вызывает StatusThrobber->SetVisibility(EVisibility::SelfHitTestInvisible)
```

<a id="sym-174074"></a>

## SMaterialAnalyzer::AsyncWorkFinished

Plugins/Editor/MaterialAnalyzer/Source/Private/SMaterialAnalyzer.cpp, строка 769 · function

```
void SMaterialAnalyzer::AsyncWorkFinished(const FText & CompleteText)
```

AST · строки 769–783

```
771 Если (StatusBox.IsValid())
773   Вызывает StatusBox->SetText(CompleteText)
776 Если (StatusThrobber.IsValid())
778   Вызывает StatusThrobber->SetAnimate(SThrobber::None)
779   Вызывает StatusThrobber->SetVisibility(EVisibility::Collapsed)
782 Записывает в bIsAsyncWorkInProgress значение false
```

<a id="sym-174075"></a>

## SMaterialAnalyzer::GetTotalNumberOfMaterialNodes

Plugins/Editor/MaterialAnalyzer/Source/Private/SMaterialAnalyzer.cpp, строка 785 · function

```
int32 SMaterialAnalyzer::GetTotalNumberOfMaterialNodes()
```

AST · строки 785–795

```
787 Объявляет — int32 NumMaterialNodes = AllMaterialTreeRoots.Num();
789 Цикл — for(int i = 0; i < AllMaterialTreeRoots.Num(); ++i)
791   Обновляет NumMaterialNodes операцией += с AllMaterialTreeRoots[i]->TotalNumberOfChildren()
794 Возвращает NumMaterialNodes
```

<a id="sym-174076"></a>

## SMaterialAnalyzer::GetCurrentAssetPath

Plugins/Editor/MaterialAnalyzer/Source/Private/SMaterialAnalyzer.cpp, строка 797 · function

```
FString SMaterialAnalyzer::GetCurrentAssetPath() const
```

AST · строки 797–800

```
799 Возвращает CurrentlySelectedAsset.IsValid() ? CurrentlySelectedAsset.GetObjectPathString() : FString("")
```

<a id="sym-174077"></a>

## SMaterialAnalyzer::BuildBasicMaterialTree

Plugins/Editor/MaterialAnalyzer/Source/Private/SMaterialAnalyzer.cpp, строка 802 · function

```
void SMaterialAnalyzer::BuildBasicMaterialTree()
```

AST · строки 802–825

```
804 Объявляет — static const FName AssetRegistryName(TEXT("AssetRegistry"));
805 Объявляет — FAssetRegistryModule& AssetRegistryModule = FModuleManager::LoadModuleChecked<FAssetRegistryModule>(AssetRegistryName);
807 Объявляет — IAssetRegistry& AssetRegistry = AssetRegistryModule.Get();
809 Вызывает AssetRegistry.GetAssetsByClass(UMaterial::StaticClass()->GetClassPathName(), AssetDataArray, true)
810 Вызывает AssetRegistry.GetAssetsByClass(UMaterialInstance::StaticClass()->GetClassPathName(), AssetDataArray, true)
812 Если (BuildBaseMaterialTreeTask == nullptr && AssetDataArray.Num() > 0)
814   Вызывает AllMaterialTreeRoots.Empty(AllMaterialTreeRoots.Num())
815   Записывает в BuildBaseMaterialTreeTask значение new FAsyncTask<FBuildBasicMaterialTreeAsyncTask>(AllMaterialTreeRoots, AssetDataArray)
816   Вызывает BuildBaseMaterialTreeTask->StartBackgroundTask()
818   Вызывает StartAsyncWork(LOCTEXT("BuildingBasicTree", "Building Basic MaterialTree"))
820   Если (StatusThrobber.IsValid())
822     Вызывает StatusThrobber->SetAnimate(SThrobber::EAnimation::Horizontal)
```

<a id="sym-174078"></a>

## SMaterialAnalyzer::HandleReflectorTreeGenerateRow

Plugins/Editor/MaterialAnalyzer/Source/Private/SMaterialAnalyzer.cpp, строка 827 · function

```
TSharedRef<ITableRow> SMaterialAnalyzer::HandleReflectorTreeGenerateRow(FAnalyzedMaterialNodeRef InMaterialNode,const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 827–839

```
829 Объявляет — TSharedPtr<SAnalyzedMaterialNodeWidgetItem> NewWidget = SNew(SAnalyzedMaterialNodeWidgetItem, OwnerTable) .MaterialInfoToVisualize(InMaterialNode);
833 Если (!InMaterialNode->Parent.IsValid())
835   Вызывает MaterialTree->SetItemExpansion(InMaterialNode, true)
838 Возвращает NewWidget.ToSharedRef()
```

<a id="sym-174079"></a>

## SMaterialAnalyzer::HandleReflectorTreeGetChildren

Plugins/Editor/MaterialAnalyzer/Source/Private/SMaterialAnalyzer.cpp, строка 841 · function

```
void SMaterialAnalyzer::HandleReflectorTreeGetChildren(FAnalyzedMaterialNodeRef InMaterialNode,TArray<FAnalyzedMaterialNodeRef> & OutChildren)
```

AST · строки 841–858

```
843 Если (ParameterFilter.IsEmpty())
845   Записывает в OutChildren значение InMaterialNode->GetChildNodes()
847 Иначе
849   Вызывает OutChildren.Empty(InMaterialNode->GetChildNodes().Num())
850   Перебор — for (const FAnalyzedMaterialNodeRef& ChildNode : InMaterialNode->GetChildNodes())
852     Если (ChildNode->HasAnyFilteredParameters(ParameterFilter.ToString()))
854       Вызывает OutChildren.Add(ChildNode)
```

<a id="sym-174080"></a>

## SMaterialAnalyzer::HandleReflectorTreeRecursiveExpansion

Plugins/Editor/MaterialAnalyzer/Source/Private/SMaterialAnalyzer.cpp, строка 860 · function

```
void SMaterialAnalyzer::HandleReflectorTreeRecursiveExpansion(FAnalyzedMaterialNodeRef InTreeNode,bool bIsItemExpanded)
```

AST · строки 860–875

```
862 Объявляет — TArray< FAnalyzedMaterialNodeRef > Children = InTreeNode->GetChildNodes();
864 Если (Children.Num())
866   Вызывает MaterialTree->SetItemExpansion(InTreeNode, bIsItemExpanded)
867   Объявляет — const bool bShouldSaveState = true;
869   Цикл — for (int32 ChildIndex = 0; ChildIndex < Children.Num(); ++ChildIndex)
871     Объявляет — FAnalyzedMaterialNodeRef Child = Children[ChildIndex];
872     Вызывает MaterialTree->SetItemExpansion(Child, bIsItemExpanded)
```

<a id="sym-174081"></a>

## FBuildBasicMaterialTreeAsyncTask::FindOrMakeBranchNode

Plugins/Editor/MaterialAnalyzer/Source/Private/SMaterialAnalyzer.cpp, строка 877 · function

```
FAnalyzedMaterialNodePtr FBuildBasicMaterialTreeAsyncTask::FindOrMakeBranchNode(FAnalyzedMaterialNodePtr ParentNode,const FAssetData * ChildData)
```

AST · строки 877–900

```
879 Вызывает check(ChildData != nullptr)
880 Объявляет — FAnalyzedMaterialNodeRef* OutNode = nullptr;
882 Объявляет — FSoftObjectPath ChildPath = ChildData->GetSoftObjectPath();
884 Объявляет — TArray<FAnalyzedMaterialNodeRef>& NodesToSearch = ParentNode.IsValid() ? ParentNode->GetChildNodes() : MaterialTreeRoot;
886 Записывает в OutNode значение NodesToSearch.FindByPredicate([&](FAnalyzedMaterialNodeRef& Entry) { return Entry->ObjectPath == ChildPath; })
888 Если (OutNode == nullptr)
890   Объявляет — FAnalyzedMaterialNode ChildNode;
891   Записывает в ChildNode.Path значение ChildData->AssetName.ToString()
892   Записывает в ChildNode.ObjectPath значение ChildData->GetSoftObjectPath()
893   Записывает в ChildNode.Parent значение ParentNode
894   Записывает в ChildNode.AssetData значение *ChildData
895   Вызывает NodesToSearch.Add(FAnalyzedMaterialNodeRef(new FAnalyzedMaterialNode(ChildNode)))
896   Записывает в OutNode значение &NodesToSearch[NodesToSearch.Num() - 1]
899 Возвращает FAnalyzedMaterialNodePtr (*OutNode)
```

<a id="sym-174082"></a>

## FBuildBasicMaterialTreeAsyncTask::FindOrMakeBranchNode::__anon7059ecd30b02

Plugins/Editor/MaterialAnalyzer/Source/Private/SMaterialAnalyzer.cpp, строка 886 · function

```
FBuildBasicMaterialTreeAsyncTask::FindOrMakeBranchNode::__anon7059ecd30b02(FAnalyzedMaterialNodeRef& Entry)
```

Лямбда AST · строки 886–886

```
886 Захват лямбды — [&]
886 Возвращает Entry->ObjectPath == ChildPath
```

<a id="sym-174083"></a>

## FBuildBasicMaterialTreeAsyncTask::DoWork

Plugins/Editor/MaterialAnalyzer/Source/Private/SMaterialAnalyzer.cpp, строка 902 · function

```
void FBuildBasicMaterialTreeAsyncTask::DoWork()
```

AST · строки 902–924

```
904 Цикл — for(int i = 0; i < AssetDataToAnalyze.Num(); ++i)
906   Объявляет — const FAssetData& AssetData = AssetDataToAnalyze[i];
908   Объявляет — TArray<const FAssetData*> FullBranch;
910   Объявляет — const FAssetData* CurrentBranchNode = &AssetData;
911   Цикл с условием — while(CurrentBranchNode)
913     Вызывает FullBranch.Add(CurrentBranchNode)
914     Записывает в CurrentBranchNode значение FindParentAssetData(CurrentBranchNode, AssetDataToAnalyze)
917   Объявляет — FAnalyzedMaterialNodePtr ParentNode = nullptr;
919   Цикл — for(int Depth = FullBranch.Num() - 1; Depth >= 0; --Depth)
921     Записывает в ParentNode значение FindOrMakeBranchNode(ParentNode, FullBranch[Depth])
```

<a id="sym-174084"></a>

## FAnalyzeMaterialTreeAsyncTask::LoadNextMaterial

Plugins/Editor/MaterialAnalyzer/Source/Private/SMaterialAnalyzer.cpp, строка 926 · function

```
bool FAnalyzeMaterialTreeAsyncTask::LoadNextMaterial()
```

AST · строки 926–944

```
928 Если (CurrentMaterialQueueIndex < MaterialQueue.Num())
930   Записывает в CurrentMaterialNode значение MaterialQueue[CurrentMaterialQueueIndex]
931   Вызывает check(CurrentMaterialNode->ObjectPath.IsValid())
933   Записывает в CurrentMaterialInterface значение FindObject<UMaterialInterface>(NULL, *CurrentMaterialNode->ObjectPath.ToString())
934   Если (CurrentMaterialInterface == nullptr)
936     Записывает в CurrentMaterialInterface значение LoadObject<UMaterialInterface>(NULL, *CurrentMaterialNode->ObjectPath.ToString())
937     Вызывает check(CurrentMaterialInterface)
940   Возвращает true
943 Возвращает false
```

<a id="sym-174085"></a>

## FAnalyzeMaterialTreeAsyncTask::DoWork

Plugins/Editor/MaterialAnalyzer/Source/Private/SMaterialAnalyzer.cpp, строка 946 · function

```
void FAnalyzeMaterialTreeAsyncTask::DoWork()
```

AST · строки 946–1210

```
948 Вызывает MaterialQueue.Append(CurrentMaterialNode->GetChildNodes())
950 Объявляет — TArray<FMaterialParameterInfo> MaterialLayersParameterInfo;
952 Вызывает check(CurrentMaterialInterface != nullptr)
954 Объявляет — TArray<FMaterialParameterInfo> ParameterInfo;
955 Объявляет — TArray<FGuid> Guids;
957 Объявляет — UMaterial* CurrentMaterial = Cast<UMaterial>(CurrentMaterialInterface);
958 Объявляет — UMaterialInstance* CurrentMaterialInstance = Cast<UMaterialInstance>(CurrentMaterialInterface);
960 Объявляет — bool bCanBeOverriden = CurrentMaterial != nullptr;
962 Если (CurrentMaterial != nullptr)
964   Вызывает CurrentMaterial->GetAllStaticSwitchParameterInfo(StaticSwitchParameterInfo, StaticSwitchGuids)
966   Вызывает CurrentMaterial->GetAllStaticComponentMaskParameterInfo(StaticMaskParameterInfo, StaticMaskGuids)
969 Вызывает CurrentMaterialNode->BasePropertyOverrides.Empty(BasePropertyOverrideNames.Num())
971 Объявляет — const FString ParameterFilterString = this->ParameterFilter.ToString();
972 Объявляет — auto IsIncludedInParameterFilter = [&ParameterFilterString](const FName& Name) -> bool { return ParameterFilterString.IsEmpty() || Name.ToString().Contains(ParameterFilterString); };
977 Перебор — for (const TPair<FName, FName>& BasePropertyOverrideName : BasePropertyOverrideNames)
979   Объявляет — float TempValue = 0.0f;
980   Объявляет — bool bIsOverridden = false;
982   Если (!IsIncludedInParameterFilter(BasePropertyOverrideName.Value))
984     Переходит к следующей итерации — continue;
987   Если (BasePropertyOverrideName.Key.IsEqual(TEXT("bOverride_OpacityMaskClipValue")))
989     Записывает в TempValue значение CurrentMaterialInterface->GetOpacityMaskClipValue()
990     Если (CurrentMaterialInstance)
992       Записывает в bIsOverridden значение CurrentMaterialInstance->BasePropertyOverrides.bOverride_OpacityMaskClipValue
995   Иначе
995     Если (BasePropertyOverrideName.Key.IsEqual(TEXT("bOverride_BlendMode")))
997       Записывает в TempValue значение (float)CurrentMaterialInterface->GetBlendMode()
998       Если (CurrentMaterialInstance)
1000         Записывает в bIsOverridden значение CurrentMaterialInstance->BasePropertyOverrides.bOverride_BlendMode
1003     Иначе
1003       Если (BasePropertyOverrideName.Key.IsEqual(TEXT("bOverride_ShadingModel")))
1005         Если (CurrentMaterialInterface->IsShadingModelFromMaterialExpression())
1007           Записывает в TempValue значение (float)MSM_FromMaterialExpression
1009         Иначе
1011           Вызывает ensure(CurrentMaterialInterface->GetShadingModels().CountShadingModels() == 1)
1012           Записывает в TempValue значение (float)CurrentMaterialInterface->GetShadingModels().GetFirstShadingModel()
1015         Если (CurrentMaterialInstance)
1017           Записывает в bIsOverridden значение CurrentMaterialInstance->BasePropertyOverrides.bOverride_ShadingModel
1020       Иначе
1020         Если (BasePropertyOverrideName.Key.IsEqual(TEXT("bOverride_DitheredLODTransition")))
1022           Записывает в TempValue значение (float)CurrentMaterialInterface->IsDitheredLODTransition()
1023           Если (CurrentMaterialInstance)
1025             Записывает в bIsOverridden значение CurrentMaterialInstance->BasePropertyOverrides.bOverride_DitheredLODTransition
1028         Иначе
1028           Если (BasePropertyOverrideName.Key.IsEqual(TEXT("bOverride_CastDynamicShadowAsMasked")))
1030             Записывает в TempValue значение CurrentMaterialInterface->GetCastShadowAsMasked()
1031             Если (CurrentMaterialInstance)
1033               Записывает в bIsOverridden значение CurrentMaterialInstance->BasePropertyOverrides.bOverride_CastDynamicShadowAsMasked
1036           Иначе
1036             Если (BasePropertyOverrideName.Key.IsEqual(TEXT("bOverride_TwoSided")))
1038               Записывает в TempValue значение CurrentMaterialInterface->IsTwoSided()
1039               Если (CurrentMaterialInstance)
1041                 Записывает в bIsOverridden значение CurrentMaterialInstance->BasePropertyOverrides.bOverride_TwoSided
1044             Иначе
1044               Если (BasePropertyOverrideName.Key.IsEqual(TEXT("bOverride_bIsThinSurface")))
1046                 Записывает в TempValue значение CurrentMaterialInterface->IsThinSurface()
1047                 Если (CurrentMaterialInstance)
1049                   Записывает в bIsOverridden значение CurrentMaterialInstance->BasePropertyOverrides.bOverride_bIsThinSurface
1052               Иначе
1052                 Если (BasePropertyOverrideName.Key.IsEqual(TEXT("bOverride_OutputTranslucentVelocity")))
1054                   Записывает в TempValue значение CurrentMaterialInterface->IsTranslucencyWritingVelocity()
1055                   Если (CurrentMaterialInstance)
1057                     Записывает в bIsOverridden значение CurrentMaterialInstance->BasePropertyOverrides.bOverride_OutputTranslucentVelocity
1060                 Иначе
1060                   Если (BasePropertyOverrideName.Key.IsEqual(TEXT("bOverride_bHasPixelAnimation")))
1062                     Записывает в TempValue значение CurrentMaterialInterface->HasPixelAnimation()
1063                     Если (CurrentMaterialInstance)
1065                       Записывает в bIsOverridden значение CurrentMaterialInstance->BasePropertyOverrides.bOverride_bHasPixelAnimation
1068                   Иначе
1068                     Если (BasePropertyOverrideName.Key.IsEqual(TEXT("bOverride_bEnableTessellation")))
1070                       Записывает в TempValue значение CurrentMaterialInterface->IsTessellationEnabled()
1071                       Если (CurrentMaterialInstance)
1073                         Записывает в bIsOverridden значение CurrentMaterialInstance->BasePropertyOverrides.bOverride_bEnableTessellation
1078   Объявляет — FAnalyzedMaterialNodePtr Parent = CurrentMaterialNode->Parent;
1079   Если (!bIsOverridden && Parent.IsValid())
1082     Объявляет — FBasePropertyOverrideNodeRef ParentParameter = Parent->FindBasePropertyOverride(BasePropertyOverrideName.Value);
1084     Вызывает CurrentMaterialNode->BasePropertyOverrides.Add(FBasePropertyOverrideNodeRef( new FBasePropertyOverrideNode(ParentParameter->ParameterName, ParentParameter->ParameterID, ParentParameter->ParameterValue, false, this->ParameterFilter)))
1091   Иначе
1093     Вызывает CurrentMaterialNode->BasePropertyOverrides.Add(FBasePropertyOverrideNodeRef( new FBasePropertyOverrideNode(BasePropertyOverrideName.Value, BasePropertyOverrideName.Key, TempValue, bIsOverridden, this->ParameterFilter)))
1098 Объявляет — FMaterialLayersFunctions MaterialLayers;
1099 Если (CurrentMaterialInterface->GetMaterialLayers(MaterialLayers))
1101   Объявляет — bool bIsOverridden = false;
1102   Если (CurrentMaterialInstance)
1104     Объявляет — FMaterialLayersFunctions ParentMaterialLayers;
1105     Объявляет — const bool bParentHasLayers = CurrentMaterialInstance->Parent->GetMaterialLayers(ParentMaterialLayers);
1106     Записывает в bIsOverridden значение !bParentHasLayers || MaterialLayers != ParentMaterialLayers
1109   Вызывает CurrentMaterialNode->MaterialLayerParameters.Add(FStaticMaterialLayerParameterNodeRef( new FStaticMaterialLayerParameterNode(FName(), MaterialLayers.GetStaticPermutationString(), bIsOverridden, this->ParameterFilter)))
1116 Вызывает CurrentMaterialNode->StaticSwitchParameters.Empty(StaticSwitchParameterInfo.Num())
1118 Цикл — for (int ParameterIndex = 0; ParameterIndex < StaticSwitchParameterInfo.Num(); ++ParameterIndex)
1120   Объявляет — FMaterialParameterMetadata Meta;
1121   Объявляет — bool bIsOverridden = false;
1122   Если (CurrentMaterialInstance)
1124     Записывает в bIsOverridden значение CurrentMaterialInstance->GetParameterOverrideValue(EMaterialParameterType::StaticSwitch, StaticSwitchParameterInfo[ParameterIndex], Meta)
1126   Иначе
1126     Если (CurrentMaterial)
1128       Записывает в bIsOverridden значение CurrentMaterial->GetParameterValue(EMaterialParameterType::StaticSwitch, StaticSwitchParameterInfo[ParameterIndex], Meta)
1131   Если (!IsIncludedInParameterFilter(StaticSwitchParameterInfo[ParameterIndex].Name))
1133     Переходит к следующей итерации — continue;
1136   Если (!bIsOverridden)
1139     Объявляет — FAnalyzedMaterialNodePtr Parent = CurrentMaterialNode->Parent;
1141     Вызывает check(Parent.IsValid())
1143     Объявляет — FStaticSwitchParameterNodeRef ParentParameter = Parent->FindStaticSwitchParameter(StaticSwitchParameterInfo[ParameterIndex].Name);
1145     Вызывает CurrentMaterialNode->StaticSwitchParameters.Add(FStaticSwitchParameterNodeRef( new FStaticSwitchParameterNode(ParentParameter->ParameterName, ParentParameter->ParameterValue, false, this->ParameterFilter)))
1151   Иначе
1153     Вызывает CurrentMaterialNode->StaticSwitchParameters.Add(FStaticSwitchParameterNodeRef( new FStaticSwitchParameterNode(StaticSwitchParameterInfo[ParameterIndex].Name, Meta.Value.AsStaticSwitch(), true, this->ParameterFilter)))
1158 Вызывает CurrentMaterialNode->StaticComponentMaskParameters.Empty(StaticMaskParameterInfo.Num())
1160 Цикл — for (int ParameterIndex = 0; ParameterIndex < StaticMaskParameterInfo.Num(); ++ParameterIndex)
1162   Если (!IsIncludedInParameterFilter(StaticMaskParameterInfo[ParameterIndex].Name))
1164     Переходит к следующей итерации — continue;
1167   Объявляет — FMaterialParameterMetadata Meta;
1168   Объявляет — bool bIsOverridden = false;
1169   Если (CurrentMaterialInstance)
1171     Записывает в bIsOverridden значение CurrentMaterialInstance->GetParameterOverrideValue(EMaterialParameterType::StaticComponentMask, StaticMaskParameterInfo[ParameterIndex], Meta)
1173   Иначе
1173     Если (CurrentMaterial)
1175       Записывает в bIsOverridden значение CurrentMaterial->GetParameterValue(EMaterialParameterType::StaticComponentMask, StaticMaskParameterInfo[ParameterIndex], Meta)
1178   Если (!bIsOverridden)
1181     Объявляет — FAnalyzedMaterialNodePtr Parent = CurrentMaterialNode->Parent;
1183     Вызывает check(Parent.IsValid())
1185     Объявляет — FStaticComponentMaskParameterNodeRef ParentParameter = Parent->FindStaticComponentMaskParameter(StaticMaskParameterInfo[ParameterIndex].Name);
1187     Вызывает CurrentMaterialNode->StaticComponentMaskParameters.Add(FStaticComponentMaskParameterNodeRef( new FStaticComponentMaskParameterNode(ParentParameter->ParameterName, ParentParameter->R, ParentParameter->G, ParentParameter->B, ParentParameter->A, false, this->ParameterFilter)))
1196   Иначе
1198     Вызывает CurrentMaterialNode->StaticComponentMaskParameters.Add(FStaticComponentMaskParameterNodeRef( new FStaticComponentMaskParameterNode(StaticMaskParameterInfo[ParameterIndex].Name, Meta.Value.Bool[0], Meta.Value.Bool[1], Meta.Value.Bool[2], Meta.Value.Bool[3], true, this->ParameterFilter)))
1209 Операция — CurrentMaterialQueueIndex++
```

<a id="sym-174086"></a>

## FAnalyzeMaterialTreeAsyncTask::DoWork::__anon7059ecd30c02

Plugins/Editor/MaterialAnalyzer/Source/Private/SMaterialAnalyzer.cpp, строка 973 · function

```
bool FAnalyzeMaterialTreeAsyncTask::DoWork::__anon7059ecd30c02(const FName& Name)
```

Лямбда AST · строки 973–975

```
972 Захват лямбды — [&ParameterFilterString]
974 Возвращает ParameterFilterString.IsEmpty() || Name.ToString().Contains(ParameterFilterString)
```

<a id="sym-174087"></a>

## FAnalyzeForIdenticalPermutationsAsyncTask::CreateMaterialPermutationHashForNode

Plugins/Editor/MaterialAnalyzer/Source/Private/SMaterialAnalyzer.cpp, строка 1212 · function

```
bool FAnalyzeForIdenticalPermutationsAsyncTask::CreateMaterialPermutationHashForNode(const FAnalyzedMaterialNodeRef & MaterialNode,uint32 & OutHash)
```

AST · строки 1212–1250

```
1214 Объявляет — TArray<char> ByteArray;
1216 Объявляет — bool bAnyOverrides = false;
1218 Цикл — for (int ParameterIndex = 0; ParameterIndex < MaterialNode->BasePropertyOverrides.Num(); ++ParameterIndex)
1220   Объявляет — FString FloatToHash = FString::SanitizeFloat(MaterialNode->BasePropertyOverrides[ParameterIndex]->ParameterValue);
1221   Вызывает ByteArray.Append(TCHAR_TO_ANSI(*FloatToHash), FloatToHash.Len())
1222   Записывает в bAnyOverrides значение bAnyOverrides || MaterialNode->BasePropertyOverrides[ParameterIndex]->bOverride
1225 Цикл — for (int ParameterIndex = 0; ParameterIndex < MaterialNode->MaterialLayerParameters.Num(); ++ParameterIndex)
1227   Вызывает ByteArray.Append(TCHAR_TO_ANSI(*MaterialNode->MaterialLayerParameters[ParameterIndex]->ParameterValue), MaterialNode->MaterialLayerParameters[ParameterIndex]->ParameterValue.Len())
1228   Записывает в bAnyOverrides значение bAnyOverrides || MaterialNode->MaterialLayerParameters[ParameterIndex]->bOverride
1231 Цикл — for(int ParameterIndex = 0; ParameterIndex < MaterialNode->StaticSwitchParameters.Num(); ++ParameterIndex)
1233   Вызывает ByteArray.Add(MaterialNode->StaticSwitchParameters[ParameterIndex]->ParameterValue ? 1 : 0)
1234   Записывает в bAnyOverrides значение bAnyOverrides || MaterialNode->StaticSwitchParameters[ParameterIndex]->bOverride
1237 Цикл — for(int ParameterIndex = 0; ParameterIndex < MaterialNode->StaticComponentMaskParameters.Num(); ++ParameterIndex)
1239   Объявляет — FStaticComponentMaskParameterNodeRef NodeRef = MaterialNode->StaticComponentMaskParameters[ParameterIndex];
1240   Вызывает ByteArray.Add(NodeRef->R ? 1 : 0)
1241   Вызывает ByteArray.Add(NodeRef->G ? 1 : 0)
1242   Вызывает ByteArray.Add(NodeRef->B ? 1 : 0)
1243   Вызывает ByteArray.Add(NodeRef->A ? 1 : 0)
1244   Записывает в bAnyOverrides значение bAnyOverrides || NodeRef->bOverride
1247 Записывает в OutHash значение CityHash32(ByteArray.GetData(), ByteArray.Num())
1249 Возвращает bAnyOverrides
```

<a id="sym-174088"></a>

## FAnalyzeForIdenticalPermutationsAsyncTask::DoWork

Plugins/Editor/MaterialAnalyzer/Source/Private/SMaterialAnalyzer.cpp, строка 1252 · function

```
void FAnalyzeForIdenticalPermutationsAsyncTask::DoWork()
```

AST · строки 1252–1269

```
1254 Цикл — for(int i = 0; i < MaterialQueue.Num(); ++i)
1256   Объявляет — FAnalyzedMaterialNodeRef CurrentMaterialNode = MaterialQueue[i];
1258   Вызывает MaterialQueue.Append(CurrentMaterialNode->GetChildNodes())
1260   Объявляет — uint32 MaterialPermutationHash = 0;
1262   Если (CreateMaterialPermutationHashForNode(CurrentMaterialNode, MaterialPermutationHash))
1264     Вызывает MaterialPermutationHashToMaterialObjectPath.FindOrAdd(MaterialPermutationHash).Add(CurrentMaterialNode->ObjectPath)
1268 Вызывает GatherSuggestions()
```

<a id="sym-174089"></a>

## FAnalyzeForIdenticalPermutationsAsyncTask::GatherSuggestions

Plugins/Editor/MaterialAnalyzer/Source/Private/SMaterialAnalyzer.cpp, строка 1271 · function

```
void FAnalyzeForIdenticalPermutationsAsyncTask::GatherSuggestions()
```

AST · строки 1271–1297

```
1273 Вызывает Suggestions.Empty()
1274 Перебор — for (TPair<uint32, TArray<FSoftObjectPath>>& IdenticalPermutations : MaterialPermutationHashToMaterialObjectPath)
1276   Если (IdenticalPermutations.Value.Num() > 1)
1278     Объявляет — TArray<FString> AllNames;
1279     Записывает в AssetCount значение IdenticalPermutations.Value.Num()
1280     Цикл — for (int i = 0; i < IdenticalPermutations.Value.Num(); ++i)
1282       Объявляет — FString PermutationString = IdenticalPermutations.Value[i].ToString();
1283       Вызывает AllNames.Add(PermutationString)
1286     Объявляет — FPermutationSuggestionData NewData = FPermutationSuggestionData(FText::Format(LOCTEXT("IdenticalStaticPermutationSuggestions", "The following {0} materials all have identical static parameter permutations."), FText::AsNumber(AssetCount)), AllNames);
1290     Вызывает Suggestions.Add ( AssetCount, NewData )
```

<a id="sym-174090"></a>

## FBuildBasicMaterialTreeAsyncTask::FBuildBasicMaterialTreeAsyncTask

Plugins/Editor/MaterialAnalyzer/Source/Private/SMaterialAnalyzer.h, строка 31 · function

```
FBuildBasicMaterialTreeAsyncTask::FBuildBasicMaterialTreeAsyncTask(TArray<FAnalyzedMaterialNodeRef> & InMaterialTreeRoot,const TArray<FAssetData> & InAssetDataToAnalyze,const FString & InParameterFilter=TEXT (""))
```

AST · строки 31–36

```
32 Инициализирует — : MaterialTreeRoot(InMaterialTreeRoot) , AssetDataToAnalyze(InAssetDataToAnalyze) , ParameterFilter(InParameterFilter)
35 Пустое тело функции.
```

<a id="sym-174091"></a>

## FBuildBasicMaterialTreeAsyncTask::FindOrMakeBranchNode

Plugins/Editor/MaterialAnalyzer/Source/Private/SMaterialAnalyzer.h, строка 38 · prototype

```
FAnalyzedMaterialNodePtr FBuildBasicMaterialTreeAsyncTask::FindOrMakeBranchNode(FAnalyzedMaterialNodePtr ParentNode,const FAssetData * ChildData)
```

[Разбор связанной реализации](symbols-0175.md#sym-174081)

<a id="sym-174092"></a>

## FBuildBasicMaterialTreeAsyncTask::DoWork

Plugins/Editor/MaterialAnalyzer/Source/Private/SMaterialAnalyzer.h, строка 43 · prototype

```
void FBuildBasicMaterialTreeAsyncTask::DoWork()
```

[Разбор связанной реализации](symbols-0175.md#sym-174083)

Комментарий исходника

```
Loads and hashes the file data. Empties the data if the hash check fails
```

<a id="sym-174093"></a>

## FBuildBasicMaterialTreeAsyncTask::GetStatId

Plugins/Editor/MaterialAnalyzer/Source/Private/SMaterialAnalyzer.h, строка 45 · function

```
TStatId FBuildBasicMaterialTreeAsyncTask::GetStatId() const
```

Передаёт управление RETURN_QUICK_DECLARE_CYCLE_STAT с аргументами FBuildBasicMaterialTreeAsyncTask, STATGROUP_ThreadPoolAsyncTasks. Сам вызов записан как отдельная инструкция.

AST · строки 45–48

```
47 Вызывает RETURN_QUICK_DECLARE_CYCLE_STAT(FBuildBasicMaterialTreeAsyncTask, STATGROUP_ThreadPoolAsyncTasks)
```

<a id="sym-174094"></a>

## FAnalyzeMaterialTreeAsyncTask::FAnalyzeMaterialTreeAsyncTask

Plugins/Editor/MaterialAnalyzer/Source/Private/SMaterialAnalyzer.h, строка 75 · function

```
FAnalyzeMaterialTreeAsyncTask::FAnalyzeMaterialTreeAsyncTask(FAnalyzedMaterialNodeRef InMaterialTreeRoot,const TArray<FAssetData> & InAssetDataToAnalyze,const FText & InParameterFilter=FText::GetEmpty ())
```

AST · строки 75–85

```
75 Инициализирует — : MaterialTreeRoot(InMaterialTreeRoot), AssetDataToAnalyze(InAssetDataToAnalyze), CurrentMaterialQueueIndex(0), CurrentMaterialNode(InMaterialTreeRoot), ParameterFilter(InParameterFilter)
82 Вызывает MaterialQueue.Empty(MaterialTreeRoot->TotalNumberOfChildren())
83 Вызывает MaterialQueue.Add(MaterialTreeRoot)
84 Вызывает LoadNextMaterial()
```

<a id="sym-174095"></a>

## FAnalyzeMaterialTreeAsyncTask::LoadNextMaterial

Plugins/Editor/MaterialAnalyzer/Source/Private/SMaterialAnalyzer.h, строка 87 · prototype

```
bool FAnalyzeMaterialTreeAsyncTask::LoadNextMaterial()
```

[Разбор связанной реализации](symbols-0175.md#sym-174084)

<a id="sym-174096"></a>

## FAnalyzeMaterialTreeAsyncTask::DoWork

Plugins/Editor/MaterialAnalyzer/Source/Private/SMaterialAnalyzer.h, строка 89 · prototype

```
void FAnalyzeMaterialTreeAsyncTask::DoWork()
```

[Разбор связанной реализации](symbols-0175.md#sym-174085)

<a id="sym-174097"></a>

## FAnalyzeMaterialTreeAsyncTask::CanAbandon

Plugins/Editor/MaterialAnalyzer/Source/Private/SMaterialAnalyzer.h, строка 92 · function

```
bool FAnalyzeMaterialTreeAsyncTask::CanAbandon()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 92–95

```
94 Возвращает false
```

<a id="sym-174098"></a>

## FAnalyzeMaterialTreeAsyncTask::Abandon

Plugins/Editor/MaterialAnalyzer/Source/Private/SMaterialAnalyzer.h, строка 96 · function

```
void FAnalyzeMaterialTreeAsyncTask::Abandon()
```

AST · строки 96–98

```
97 Пустое тело функции.
```

<a id="sym-174099"></a>

## FAnalyzeMaterialTreeAsyncTask::GetStatId

Plugins/Editor/MaterialAnalyzer/Source/Private/SMaterialAnalyzer.h, строка 100 · function

```
TStatId FAnalyzeMaterialTreeAsyncTask::GetStatId() const
```

Передаёт управление RETURN_QUICK_DECLARE_CYCLE_STAT с аргументами FAnalyzeMaterialTreeAsyncTask, STATGROUP_ThreadPoolAsyncTasks. Сам вызов записан как отдельная инструкция.

AST · строки 100–103

```
102 Вызывает RETURN_QUICK_DECLARE_CYCLE_STAT(FAnalyzeMaterialTreeAsyncTask, STATGROUP_ThreadPoolAsyncTasks)
```

<a id="sym-174100"></a>

## FPermutationSuggestionData::FPermutationSuggestionData

Plugins/Editor/MaterialAnalyzer/Source/Private/SMaterialAnalyzer.h, строка 111 · function

```
FPermutationSuggestionData::FPermutationSuggestionData(const FText & InHeader,TArray<FString> InMaterials)
```

AST · строки 111–115

```
112 Инициализирует — : Header(InHeader) , Materials(InMaterials)
114 Пустое тело функции.
```

<a id="sym-174101"></a>

## FAnalyzeForSuggestions::GetSuggestions

Plugins/Editor/MaterialAnalyzer/Source/Private/SMaterialAnalyzer.h, строка 129 · function

```
TMultiMap<int32,FPermutationSuggestionData> FAnalyzeForSuggestions::GetSuggestions()
```

AST · строки 129–132

```
131 Возвращает Suggestions
```

<a id="sym-174102"></a>

## FAnalyzeForSuggestions::FAnalyzeForSuggestions

Plugins/Editor/MaterialAnalyzer/Source/Private/SMaterialAnalyzer.h, строка 135 · function

```
FAnalyzeForSuggestions::FAnalyzeForSuggestions()
```

AST · строки 135–138

```
136 Инициализирует — :Suggestions(TMultiMap<int32, FPermutationSuggestionData>())
137 Пустое тело функции.
```

<a id="sym-174103"></a>

## FAnalyzeForSuggestions::~FAnalyzeForSuggestions

Plugins/Editor/MaterialAnalyzer/Source/Private/SMaterialAnalyzer.h, строка 140 · prototype

```
FAnalyzeForSuggestions::~FAnalyzeForSuggestions()
```

Явное объявление · строки 140–140

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-174104"></a>

## FAnalyzeForSuggestions::GatherSuggestions

Plugins/Editor/MaterialAnalyzer/Source/Private/SMaterialAnalyzer.h, строка 144 · prototype

```
void FAnalyzeForSuggestions::GatherSuggestions()
```

Явное объявление · строки 144–144

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-174105"></a>

## FAnalyzeForIdenticalPermutationsAsyncTask::~FAnalyzeForIdenticalPermutationsAsyncTask

Plugins/Editor/MaterialAnalyzer/Source/Private/SMaterialAnalyzer.h, строка 151 · prototype

```
FAnalyzeForIdenticalPermutationsAsyncTask::~FAnalyzeForIdenticalPermutationsAsyncTask()
```

Явное объявление · строки 151–151

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-174106"></a>

## FAnalyzeForIdenticalPermutationsAsyncTask::FAnalyzeForIdenticalPermutationsAsyncTask

Plugins/Editor/MaterialAnalyzer/Source/Private/SMaterialAnalyzer.h, строка 161 · function

```
FAnalyzeForIdenticalPermutationsAsyncTask::FAnalyzeForIdenticalPermutationsAsyncTask(FAnalyzedMaterialNodeRef InMaterialTreeRoot)
```

AST · строки 161–166

```
161 Инициализирует — : MaterialTreeRoot(InMaterialTreeRoot)
164 Вызывает MaterialQueue.Empty(MaterialTreeRoot->TotalNumberOfChildren())
165 Вызывает MaterialQueue.Add(MaterialTreeRoot)
```

<a id="sym-174107"></a>

## FAnalyzeForIdenticalPermutationsAsyncTask::CreateMaterialPermutationHashForNode

Plugins/Editor/MaterialAnalyzer/Source/Private/SMaterialAnalyzer.h, строка 168 · prototype

```
bool FAnalyzeForIdenticalPermutationsAsyncTask::CreateMaterialPermutationHashForNode(const FAnalyzedMaterialNodeRef & MaterialNode,uint32 & OutHash)
```

[Разбор связанной реализации](symbols-0175.md#sym-174087)

<a id="sym-174108"></a>

## FAnalyzeForIdenticalPermutationsAsyncTask::DoWork

Plugins/Editor/MaterialAnalyzer/Source/Private/SMaterialAnalyzer.h, строка 169 · prototype

```
void FAnalyzeForIdenticalPermutationsAsyncTask::DoWork()
```

[Разбор связанной реализации](symbols-0175.md#sym-174088)

<a id="sym-174109"></a>

## FAnalyzeForIdenticalPermutationsAsyncTask::CanAbandon

Plugins/Editor/MaterialAnalyzer/Source/Private/SMaterialAnalyzer.h, строка 172 · function

```
bool FAnalyzeForIdenticalPermutationsAsyncTask::CanAbandon()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 172–175

```
174 Возвращает false
```

<a id="sym-174110"></a>

## FAnalyzeForIdenticalPermutationsAsyncTask::Abandon

Plugins/Editor/MaterialAnalyzer/Source/Private/SMaterialAnalyzer.h, строка 176 · function

```
void FAnalyzeForIdenticalPermutationsAsyncTask::Abandon()
```

AST · строки 176–178

```
177 Пустое тело функции.
```

<a id="sym-174111"></a>

## FAnalyzeForIdenticalPermutationsAsyncTask::GatherSuggestions

Plugins/Editor/MaterialAnalyzer/Source/Private/SMaterialAnalyzer.h, строка 180 · prototype

```
void FAnalyzeForIdenticalPermutationsAsyncTask::GatherSuggestions()
```

[Разбор связанной реализации](symbols-0175.md#sym-174089)

<a id="sym-174112"></a>

## FAnalyzeForIdenticalPermutationsAsyncTask::GetStatId

Plugins/Editor/MaterialAnalyzer/Source/Private/SMaterialAnalyzer.h, строка 182 · function

```
TStatId FAnalyzeForIdenticalPermutationsAsyncTask::GetStatId() const
```

Передаёт управление RETURN_QUICK_DECLARE_CYCLE_STAT с аргументами FAnalyzeForIdenticalPermutationsAsyncTask, STATGROUP_ThreadPoolAsyncTasks. Сам вызов записан как отдельная инструкция.

AST · строки 182–185

```
184 Вызывает RETURN_QUICK_DECLARE_CYCLE_STAT(FAnalyzeForIdenticalPermutationsAsyncTask, STATGROUP_ThreadPoolAsyncTasks)
```

<a id="sym-174113"></a>

## SMaterialAnalyzer::SLATE_BEGIN_ARGS

Plugins/Editor/MaterialAnalyzer/Source/Private/SMaterialAnalyzer.h, строка 191 · function

```
SMaterialAnalyzer::SLATE_BEGIN_ARGS(SMaterialAnalyzer)
```

AST · строки 191–192

```
192 Пустое тело функции.
```

<a id="sym-174114"></a>

## SMaterialAnalyzer::SMaterialAnalyzer

Plugins/Editor/MaterialAnalyzer/Source/Private/SMaterialAnalyzer.h, строка 198 · prototype

```
SMaterialAnalyzer::SMaterialAnalyzer()
```

[Разбор связанной реализации](symbols-0175.md#sym-174044)

<a id="sym-174115"></a>

## SMaterialAnalyzer::~SMaterialAnalyzer

Plugins/Editor/MaterialAnalyzer/Source/Private/SMaterialAnalyzer.h, строка 199 · prototype

```
SMaterialAnalyzer::~SMaterialAnalyzer()
```

[Разбор связанной реализации](symbols-0175.md#sym-174045)

<a id="sym-174116"></a>

## SMaterialAnalyzer::Construct

Plugins/Editor/MaterialAnalyzer/Source/Private/SMaterialAnalyzer.h, строка 209 · prototype

```
void SMaterialAnalyzer::Construct(const FArguments & InArgs,const TSharedRef<SDockTab> & ConstructUnderMajorTab,const TSharedPtr<SWindow> & ConstructUnderWindow)
```

[Разбор связанной реализации](symbols-0175.md#sym-174048)

Комментарий исходника

```
Constructs the application.

@param InArgs The Slate argument list.
@param ConstructUnderMajorTab The major tab which will contain the session front-end.
@param ConstructUnderWindow The window in which this widget is being constructed.
@param InStyleSet The style set to use.
```

<a id="sym-174117"></a>

## SMaterialAnalyzer::Tick

Plugins/Editor/MaterialAnalyzer/Source/Private/SMaterialAnalyzer.h, строка 211 · prototype

```
void SMaterialAnalyzer::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-0175.md#sym-174064)

<a id="sym-174118"></a>

## SMaterialAnalyzer::OnGenerateSuggestionRow

Plugins/Editor/MaterialAnalyzer/Source/Private/SMaterialAnalyzer.h, строка 213 · prototype

```
TSharedRef<ITableRow> SMaterialAnalyzer::OnGenerateSuggestionRow(TSharedPtr<FPermutationSuggestionView> Item,const TSharedRef<STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-0175.md#sym-174066)

<a id="sym-174119"></a>

## SMaterialAnalyzer::ShouldShowAdvancedRecommendations

Plugins/Editor/MaterialAnalyzer/Source/Private/SMaterialAnalyzer.h, строка 214 · prototype

```
EVisibility SMaterialAnalyzer::ShouldShowAdvancedRecommendations(TSharedPtr<FPermutationSuggestionView> Item) const
```

[Разбор связанной реализации](symbols-0175.md#sym-174067)

<a id="sym-174120"></a>

## SMaterialAnalyzer::OnAssetAdded

Plugins/Editor/MaterialAnalyzer/Source/Private/SMaterialAnalyzer.h, строка 215 · prototype

```
void SMaterialAnalyzer::OnAssetAdded(const FAssetData & InAssetData)
```

[Разбор связанной реализации](symbols-0175.md#sym-174050)

<a id="sym-174121"></a>

## SMaterialAnalyzer::OnAssetSelected

Plugins/Editor/MaterialAnalyzer/Source/Private/SMaterialAnalyzer.h, строка 243 · prototype

```
void SMaterialAnalyzer::OnAssetSelected(const FAssetData & AssetData)
```

[Разбор связанной реализации](symbols-0175.md#sym-174051)

<a id="sym-174122"></a>

## SMaterialAnalyzer::OnParameterFilterChanged

Plugins/Editor/MaterialAnalyzer/Source/Private/SMaterialAnalyzer.h, строка 244 · prototype

```
void SMaterialAnalyzer::OnParameterFilterChanged(const FText & Filter,const ETextCommit::Type InTextAction)
```

[Разбор связанной реализации](symbols-0175.md#sym-174052)

<a id="sym-174123"></a>

## SMaterialAnalyzer::OnExportAnalyzedMaterialToCSV

Plugins/Editor/MaterialAnalyzer/Source/Private/SMaterialAnalyzer.h, строка 246 · prototype

```
FReply SMaterialAnalyzer::OnExportAnalyzedMaterialToCSV()
```

[Разбор связанной реализации](symbols-0175.md#sym-174061)

<a id="sym-174124"></a>

## SMaterialAnalyzer::BuildBasicMaterialTree

Plugins/Editor/MaterialAnalyzer/Source/Private/SMaterialAnalyzer.h, строка 248 · prototype

```
void SMaterialAnalyzer::BuildBasicMaterialTree()
```

[Разбор связанной реализации](symbols-0175.md#sym-174077)

<a id="sym-174125"></a>

## SMaterialAnalyzer::GetTotalNumberOfMaterialNodes

Plugins/Editor/MaterialAnalyzer/Source/Private/SMaterialAnalyzer.h, строка 250 · prototype

```
int32 SMaterialAnalyzer::GetTotalNumberOfMaterialNodes()
```

[Разбор связанной реализации](symbols-0175.md#sym-174075)

<a id="sym-174126"></a>

## SMaterialAnalyzer::SetupAssetRegistryCallbacks

Plugins/Editor/MaterialAnalyzer/Source/Private/SMaterialAnalyzer.h, строка 252 · prototype

```
void SMaterialAnalyzer::SetupAssetRegistryCallbacks()
```

[Разбор связанной реализации](symbols-0175.md#sym-174049)

<a id="sym-174127"></a>

## SMaterialAnalyzer::OnGetSuggestionChildren

Plugins/Editor/MaterialAnalyzer/Source/Private/SMaterialAnalyzer.h, строка 254 · prototype

```
void SMaterialAnalyzer::OnGetSuggestionChildren(TSharedPtr<FPermutationSuggestionView> InParent,TArray<TSharedPtr<FPermutationSuggestionView>> & OutChildren)
```

[Разбор связанной реализации](symbols-0175.md#sym-174068)

<a id="sym-174128"></a>

## SMaterialAnalyzer::CreateLocalSuggestionCollectionClicked

Plugins/Editor/MaterialAnalyzer/Source/Private/SMaterialAnalyzer.h, строка 255 · prototype

```
FReply SMaterialAnalyzer::CreateLocalSuggestionCollectionClicked(TSharedPtr<FPermutationSuggestionView> InSuggestion)
```

[Разбор связанной реализации](symbols-0175.md#sym-174069)

<a id="sym-174129"></a>

## SMaterialAnalyzer::CreateLocalSuggestionCollection

Plugins/Editor/MaterialAnalyzer/Source/Private/SMaterialAnalyzer.h, строка 256 · prototype

```
void SMaterialAnalyzer::CreateLocalSuggestionCollection(ICollectionContainer & InCollectionContainer,const FPermutationSuggestionView & InSuggestion)
```

[Разбор связанной реализации](symbols-0175.md#sym-174072)

<a id="sym-174130"></a>

## SMaterialAnalyzer::StartAsyncWork

Plugins/Editor/MaterialAnalyzer/Source/Private/SMaterialAnalyzer.h, строка 257 · prototype

```
void SMaterialAnalyzer::StartAsyncWork(const FText & WorkText)
```

[Разбор связанной реализации](symbols-0175.md#sym-174073)

<a id="sym-174131"></a>

## SMaterialAnalyzer::AsyncWorkFinished

Plugins/Editor/MaterialAnalyzer/Source/Private/SMaterialAnalyzer.h, строка 259 · prototype

```
void SMaterialAnalyzer::AsyncWorkFinished(const FText & CompleteText)
```

[Разбор связанной реализации](symbols-0175.md#sym-174074)

<a id="sym-174132"></a>

## SMaterialAnalyzer::GetCurrentAssetPath

Plugins/Editor/MaterialAnalyzer/Source/Private/SMaterialAnalyzer.h, строка 261 · prototype

```
FString SMaterialAnalyzer::GetCurrentAssetPath() const
```

[Разбор связанной реализации](symbols-0175.md#sym-174076)

<a id="sym-174133"></a>

## SMaterialAnalyzer::HandleReflectorTreeGenerateRow

Plugins/Editor/MaterialAnalyzer/Source/Private/SMaterialAnalyzer.h, строка 266 · prototype

```
TSharedRef<ITableRow> SMaterialAnalyzer::HandleReflectorTreeGenerateRow(FAnalyzedMaterialNodeRef InReflectorNode,const TSharedRef<STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-0175.md#sym-174078)

Комментарий исходника

```
Callback for generating a row in the reflector tree view.
```

<a id="sym-174134"></a>

## SMaterialAnalyzer::HandleReflectorTreeGetChildren

Plugins/Editor/MaterialAnalyzer/Source/Private/SMaterialAnalyzer.h, строка 269 · prototype

```
void SMaterialAnalyzer::HandleReflectorTreeGetChildren(FAnalyzedMaterialNodeRef InReflectorNode,TArray<FAnalyzedMaterialNodeRef> & OutChildren)
```

[Разбор связанной реализации](symbols-0175.md#sym-174079)

Комментарий исходника

```
Callback for getting the child items of the given reflector tree node.
```

<a id="sym-174135"></a>

## SMaterialAnalyzer::HandleReflectorTreeRecursiveExpansion

Plugins/Editor/MaterialAnalyzer/Source/Private/SMaterialAnalyzer.h, строка 277 · prototype

```
void SMaterialAnalyzer::HandleReflectorTreeRecursiveExpansion(FAnalyzedMaterialNodeRef InTreeNode,bool bIsItemExpanded)
```

[Разбор связанной реализации](symbols-0175.md#sym-174080)

Комментарий исходника

```
Called to recursively expand/collapse the children of the given item

@param InTreeNode		The node that was expanded or collapsed
@param bIsItemExpanded	True if the item is expanded, false if it is collapsed
```

<a id="sym-174136"></a>

## SMaterialAnalyzer::UpdateViewForSelectedAsset

Plugins/Editor/MaterialAnalyzer/Source/Private/SMaterialAnalyzer.h, строка 279 · prototype

```
void SMaterialAnalyzer::UpdateViewForSelectedAsset()
```

[Разбор связанной реализации](symbols-0175.md#sym-174062)

<a id="sym-174137"></a>

## SMaterialAnalyzer::IsMaterialSelectionAllowed

Plugins/Editor/MaterialAnalyzer/Source/Private/SMaterialAnalyzer.h, строка 281 · function

```
bool SMaterialAnalyzer::IsMaterialSelectionAllowed() const
```

Возвращает результат применения оператора ! к bIsAsyncWorkInProgress.

AST · строки 281–285

```
284 Возвращает !bIsAsyncWorkInProgress
```

<a id="sym-174138"></a>

## FMaterialAssetWizardModule::StartupModule

Plugins/Editor/MaterialAssetWizard/Source/MaterialAssetWizard/Private/MaterialAssetWizardModule.cpp, строка 12 · function

```
void FMaterialAssetWizardModule::StartupModule()
```

AST · строки 12–113

```
16 Объявляет — FAssetDetailsDisplayInfo MaterialInfo;
19 Ветка препроцессора — #if 0
21   Объявляет — FDisplayedPropertyData NumEmittersProperty;
22   Записывает в NumEmittersProperty.ShouldDisplayPropertyDelegate значение FDisplayedPropertyData::FShouldDisplayProperty::CreateLambda([](const FAssetData& AssetData) -> bool { return AssetData.FindTag("NumEmitters"); })
26   Записывает в NumEmittersProperty.NameWidgetDelegate значение FDisplayedPropertyData::FGenerateWidget::CreateLambda([](const FAssetData& AssetData) -> TSharedRef<SWidget> { return SNew(STextBlock) .Text(LOCTEXT("NumberOfEmitters", "Number of Emitters")); })
31   Записывает в NumEmittersProperty.ValueWidgetDelegate значение FDisplayedPropertyData::FGenerateWidget::CreateLambda([](const FAssetData& AssetData) -> TSharedRef<SWidget> { int32 NumEmitters = INDEX_NONE; if(AssetData.GetTagValue("NumEmitters", NumEmitters)) { return SNew(STextBlock).Text(FText::AsNumber(NumEmitters)); } return SNullWidget::NullWidget; })
42   Записывает в MaterialInfo.DisplayedProperties значение { NumEmittersProperty }
47   Записывает в MaterialInfo.GetDescriptionDelegate значение FAssetDetailsDisplayInfo::FGetDescription::CreateLambda([](const FAssetData& AssetData) { FName DescriptionTagName("TemplateAssetDescription"); if(AssetData.FindTag(DescriptionTagName)) { FString Description; AssetData.GetTagValue(DescriptionTagName, Description); return FText::FromString(Description); } return FText::GetEmpty(); })
61 Вызывает FTaggedAssetBrowserDetailsDisplayDatabase::RegisterClass(UMaterial::StaticClass(), MaterialInfo)
66 Объявляет — FAssetDetailsDisplayInfo MaterialInstanceInfo;
69 Ветка препроцессора — #if 0
71   Объявляет — FDisplayedPropertyData NumEmittersProperty;
72   Записывает в NumEmittersProperty.ShouldDisplayPropertyDelegate значение FDisplayedPropertyData::FShouldDisplayProperty::CreateLambda([](const FAssetData& AssetData) -> bool { return AssetData.FindTag("NumEmitters"); })
76   Записывает в NumEmittersProperty.NameWidgetDelegate значение FDisplayedPropertyData::FGenerateWidget::CreateLambda([](const FAssetData& AssetData) -> TSharedRef<SWidget> { return SNew(STextBlock) .Text(LOCTEXT("NumberOfEmitters", "Number of Emitters")); })
81   Записывает в NumEmittersProperty.ValueWidgetDelegate значение FDisplayedPropertyData::FGenerateWidget::CreateLambda([](const FAssetData& AssetData) -> TSharedRef<SWidget> { int32 NumEmitters = INDEX_NONE; if(AssetData.GetTagValue("NumEmitters", NumEmitters)) { return SNew(STextBlock).Text(FText::AsNumber(NumEmitters)); } return SNullWidget::NullWidget; })
92   Записывает в MaterialInstanceInfo.DisplayedProperties значение { NumEmittersProperty }
97   Записывает в MaterialInstanceInfo.GetDescriptionDelegate значение FAssetDetailsDisplayInfo::FGetDescription::CreateLambda([](const FAssetData& AssetData) { FName DescriptionTagName("TemplateAssetDescription"); if(AssetData.FindTag(DescriptionTagName)) { FString Description; AssetData.GetTagValue(DescriptionTagName, Description); return FText::FromString(Description); } return FText::GetEmpty(); })
111 Вызывает FTaggedAssetBrowserDetailsDisplayDatabase::RegisterClass(UMaterialInstanceConstant::StaticClass(), MaterialInstanceInfo)
```

<a id="sym-174139"></a>

## FMaterialAssetWizardModule::ShutdownModule

Plugins/Editor/MaterialAssetWizard/Source/MaterialAssetWizard/Private/MaterialAssetWizardModule.cpp, строка 115 · function

```
void FMaterialAssetWizardModule::ShutdownModule()
```

AST · строки 115–119

```
116 Пустое тело функции.
```

<a id="sym-174140"></a>

## UMaterialFactoryWithAssetWizardBase::ConfigureProperties

Plugins/Editor/MaterialAssetWizard/Source/MaterialAssetWizard/Private/MaterialFactoryWithAssetWizard.cpp, строка 17 · function

```
bool UMaterialFactoryWithAssetWizardBase::ConfigureProperties()
```

AST · строки 17–26

```
19 Если (SupportedClass == nullptr)
21   Возвращает false
25 Возвращает true
```

<a id="sym-174141"></a>

## UMaterialFactoryWithAssetWizardBase::ConfigurePropertiesAsync

Plugins/Editor/MaterialAssetWizard/Source/MaterialAssetWizard/Private/MaterialFactoryWithAssetWizard.cpp, строка 28 · function

```
bool UMaterialFactoryWithAssetWizardBase::ConfigurePropertiesAsync(FOnFactoryConfigurePropertiesAsyncComplete OnComplete,FOnFactoryConfigurePropertiesAsyncCancelled OnCancelled)
```

AST · строки 28–57

```
30 Объявляет — UObject* ConfigUObject = ConfigurationPath.TryLoad();
31 Если (UTaggedAssetBrowserConfiguration* ConfigurationAsset = Cast<UTaggedAssetBrowserConfiguration>(ConfigUObject))
33   Объявляет — SWindow::FArguments WindowArgs = CreateWindowArguments();
34   Объявляет — STaggedAssetBrowser::FArguments AssetBrowserArgs = CreateTaggedAssetBrowserArguments();
36   Объявляет — STaggedAssetBrowserWindow::FArguments AssetBrowserWindowArgs;
37   Вызывает AssetBrowserWindowArgs.AssetBrowserArgs(AssetBrowserArgs)
38   Вызывает AssetBrowserWindowArgs.WindowArgs(WindowArgs)
40   Объявляет — STaggedAssetBrowserAssetFactoryWindow::FAsyncFactoryArguments AsyncArguments;
41   Вызывает AsyncArguments.Factory.Reset(this)
42   Записывает в AsyncArguments.OnAssetsActivated значение FOnAssetsActivated::CreateUObject(this, &UMaterialFactoryWithAssetWizardBase::OnAssetsActivated)
43   Записывает в AsyncArguments.OnFactoryConfigurePropertiesComplete значение OnComplete
44   Записывает в AsyncArguments.OnFactoryConfigurePropertiesCancelled значение OnCancelled
46   Объявляет — TSharedRef<STaggedAssetBrowserAssetFactoryWindow> CreateAssetBrowserWindow = SNew(STaggedAssetBrowserAssetFactoryWindow, *ConfigurationAsset, *SupportedClass.Get()) .AssetBrowserWindowArgs(AssetBrowserWindowArgs) .AsyncFactoryArguments(AsyncArguments);
50   Вызывает FSlateApplication::Get().AddWindow(CreateAssetBrowserWindow, true)
52   Возвращает true
55 Вызывает OnComplete.ExecuteIfBound(this)
56 Возвращает true
```

<a id="sym-174142"></a>

## UMaterialFactoryWithAssetWizardBase::OnAssetsActivated

Plugins/Editor/MaterialAssetWizard/Source/MaterialAssetWizard/Private/MaterialFactoryWithAssetWizard.cpp, строка 59 · function

```
void UMaterialFactoryWithAssetWizardBase::OnAssetsActivated(const TArray<FAssetData> & AssetData,EAssetTypeActivationMethod::Type Method)
```

AST · строки 59–70

```
61 Если (AssetData.Num() == 1)
63   Объявляет — FAssetData SelectedAsset = AssetData[0];
64   Вызывает ensure(SelectedAsset.GetClass() == UMaterial::StaticClass())
66   Объявляет — UMaterial* MaterialAsset = Cast<UMaterial>(SelectedAsset.GetAsset());
68   Записывает в BaseMaterial значение MaterialAsset
```

<a id="sym-174143"></a>

## UMaterialFactoryWithAssetWizardBase::CreateWindowArguments

Plugins/Editor/MaterialAssetWizard/Source/MaterialAssetWizard/Private/MaterialFactoryWithAssetWizard.cpp, строка 72 · function

```
SWindow::FArguments UMaterialFactoryWithAssetWizardBase::CreateWindowArguments() const
```

AST · строки 72–82

```
74 Объявляет — SWindow::FArguments Result;
75 Вызывает Result.SupportsMaximize(false)
76 Вызывает Result.SupportsMinimize(false)
77 Вызывает Result.ClientSize(FVector2D(1400, 750))
78 Вызывает Result.SizingRule(ESizingRule::UserSized)
79 Вызывает Result.Title(WindowTitle)
81 Возвращает Result
```

<a id="sym-174144"></a>

## UMaterialFactoryWithAssetWizardBase::CreateTaggedAssetBrowserArguments

Plugins/Editor/MaterialAssetWizard/Source/MaterialAssetWizard/Private/MaterialFactoryWithAssetWizard.cpp, строка 84 · function

```
STaggedAssetBrowser::FArguments UMaterialFactoryWithAssetWizardBase::CreateTaggedAssetBrowserArguments() const
```

AST · строки 84–107

```
86 Объявляет — FDefaultDetailsTabConfiguration DefaultDetailsTabConfiguration;
87 Записывает в DefaultDetailsTabConfiguration.bUseDefaultDetailsTab значение true
88 Записывает в DefaultDetailsTabConfiguration.EmptySelectionMessage значение EmptySelectionMessage
90 Объявляет — STaggedAssetBrowser::FInterfaceOverrideProfiles OverrideProfiles;
91 Записывает в OverrideProfiles.AssetViewOptionsProfileName значение FName("TaggedAssetBrowser")
92 Записывает в OverrideProfiles.DefaultFilterMenuExpansion значение EAssetTypeCategories::Materials
93 Записывает в OverrideProfiles.FilterBarSaveName значение FName("TaggedAssetBrowser.MaterialFactory")
95 Объявляет — FString PackagePath = FEditorDirectories::Get().GetLastDirectory(ELastDirectory::NEW_ASSET);
96 Объявляет — FString AssetName = "TmpAsset";
97 Объявляет — FName PackageName = FName(PackagePath + "/" + AssetName);
98 Объявляет — FAssetData PseudoReferencingAsset(PackageName, FName(PackagePath), FName(AssetName), UObject::StaticClass()->GetClassPathName());
100 Объявляет — STaggedAssetBrowser::FArguments Result;
101 Вызывает Result.AvailableClasses({ UMaterial::StaticClass() })
102 Вызывает Result.DefaultDetailsTabConfiguration(DefaultDetailsTabConfiguration)
103 Вызывает Result.InterfaceOverrideProfiles(OverrideProfiles)
104 Вызывает Result.AdditionalReferencingAssets({ PseudoReferencingAsset })
106 Возвращает Result
```

<a id="sym-174145"></a>

## UMaterialFactoryWithAssetWizard::UMaterialFactoryWithAssetWizard

Plugins/Editor/MaterialAssetWizard/Source/MaterialAssetWizard/Private/MaterialFactoryWithAssetWizard.cpp, строка 109 · function

```
UMaterialFactoryWithAssetWizard::UMaterialFactoryWithAssetWizard()
```

AST · строки 109–119

```
111 Записывает в SupportedClass значение UMaterial::StaticClass()
112 Записывает в bCreateNew значение true
113 Записывает в bEditAfterNew значение true
114 Записывает в SupportedWorkflows значение (uint8) (EFactoryCreateWorkflow::Default | EFactoryCreateWorkflow::Asynchronous)
116 Записывает в ConfigurationPath значение GetDefault<UMaterialEditorSettings>()->MaterialWizardConfiguration
117 Записывает в WindowTitle значение LOCTEXT("MaterialAssetBrowserWindowTitle", "Create Material - Select another material as a base")
118 Записывает в EmptySelectionMessage значение LOCTEXT("EmptyMaterialFactorySelectionMessage", "Select a material as a starting point for your new material.\n")
```

<a id="sym-174146"></a>

## UMaterialFactoryWithAssetWizard::FactoryCreateNew

Plugins/Editor/MaterialAssetWizard/Source/MaterialAssetWizard/Private/MaterialFactoryWithAssetWizard.cpp, строка 121 · function

```
UObject * UMaterialFactoryWithAssetWizard::FactoryCreateNew(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

AST · строки 121–144

```
123 Вызывает check(Class->IsChildOf(UMaterial::StaticClass()))
125 Объявляет — const UMaterialEditorSettings* Settings = GetDefault<UMaterialEditorSettings>();
126 Вызывает check(Settings)
128 Объявляет — UMaterial* NewMaterial;
131 Если (BaseMaterial.IsValid())
133   Записывает в NewMaterial значение Cast<UMaterial>(StaticDuplicateObject(BaseMaterial.Get(), InParent, Name, Flags, Class))
136 Иначе
138   Записывает в NewMaterial значение NewObject<UMaterial>(InParent, Class, Name, Flags | RF_Transactional)
141 Вызывает NewMaterial->CacheShaders(EMaterialShaderPrecompileMode::Background)
143 Возвращает NewMaterial
```

<a id="sym-174147"></a>

## UMaterialFactoryWithAssetWizard::ShouldShowInNewMenu

Plugins/Editor/MaterialAssetWizard/Source/MaterialAssetWizard/Private/MaterialFactoryWithAssetWizard.cpp, строка 146 · function

```
bool UMaterialFactoryWithAssetWizard::ShouldShowInNewMenu() const
```

AST · строки 146–149

```
148 Возвращает UFactory::ShouldShowInNewMenu() && GetDefault<UMaterialEditorSettings>()->MaterialWizardConfiguration != nullptr
```

<a id="sym-174148"></a>

## UMaterialInstanceConstantFactoryWithAssetWizard::UMaterialInstanceConstantFactoryWithAssetWizard

Plugins/Editor/MaterialAssetWizard/Source/MaterialAssetWizard/Private/MaterialFactoryWithAssetWizard.cpp, строка 151 · function

```
UMaterialInstanceConstantFactoryWithAssetWizard::UMaterialInstanceConstantFactoryWithAssetWizard()
```

AST · строки 151–161

```
153 Записывает в SupportedClass значение UMaterialInstanceConstant::StaticClass()
154 Записывает в bCreateNew значение true
155 Записывает в bEditAfterNew значение true
156 Записывает в SupportedWorkflows значение (uint8) (EFactoryCreateWorkflow::Default | EFactoryCreateWorkflow::Asynchronous)
158 Записывает в ConfigurationPath значение GetDefault<UMaterialEditorSettings>()->MaterialInstanceWizardConfiguration
159 Записывает в WindowTitle значение LOCTEXT("MaterialInstanceAssetBrowserWindowTitle", "Create Material Instance - Select another Material as a base")
160 Записывает в EmptySelectionMessage значение LOCTEXT("EmptyMaterialInstanceFactorySelectionMessage", "Select a material as a starting point for your new material instance.\n")
```

<a id="sym-174149"></a>

## UMaterialInstanceConstantFactoryWithAssetWizard::FactoryCreateNew

Plugins/Editor/MaterialAssetWizard/Source/MaterialAssetWizard/Private/MaterialFactoryWithAssetWizard.cpp, строка 163 · function

```
UObject * UMaterialInstanceConstantFactoryWithAssetWizard::FactoryCreateNew(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

AST · строки 163–175

```
165 Вызывает check(Class->IsChildOf(UMaterialInstanceConstant::StaticClass()))
167 Объявляет — UMaterialInstanceConstant* NewMaterialInstance = NewObject<UMaterialInstanceConstant>(InParent, Class, Name, Flags | RF_Transactional);
169 Если (BaseMaterial.IsValid())
171   Вызывает UMaterialEditingLibrary::SetMaterialInstanceParent(NewMaterialInstance, BaseMaterial.Get())
174 Возвращает NewMaterialInstance
```

<a id="sym-174150"></a>

## UMaterialInstanceConstantFactoryWithAssetWizard::ShouldShowInNewMenu

Plugins/Editor/MaterialAssetWizard/Source/MaterialAssetWizard/Private/MaterialFactoryWithAssetWizard.cpp, строка 177 · function

```
bool UMaterialInstanceConstantFactoryWithAssetWizard::ShouldShowInNewMenu() const
```

AST · строки 177–180

```
179 Возвращает UFactory::ShouldShowInNewMenu() && GetDefault<UMaterialEditorSettings>()->MaterialInstanceWizardConfiguration != nullptr
```

<a id="sym-174151"></a>

## FMaterialAssetWizardModule::StartupModule

Plugins/Editor/MaterialAssetWizard/Source/MaterialAssetWizard/Public/MaterialAssetWizardModule.h, строка 12 · prototype

```
void FMaterialAssetWizardModule::StartupModule()
```

[Разбор связанной реализации](symbols-0175.md#sym-174138)

Комментарий исходника

```
IModuleInterface implementation
```

<a id="sym-174152"></a>

## FMaterialAssetWizardModule::ShutdownModule

Plugins/Editor/MaterialAssetWizard/Source/MaterialAssetWizard/Public/MaterialAssetWizardModule.h, строка 13 · prototype

```
void FMaterialAssetWizardModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0175.md#sym-174139)

<a id="sym-174153"></a>

## UMaterialFactoryWithAssetWizardBase::UMaterialFactoryWithAssetWizardBase

Plugins/Editor/MaterialAssetWizard/Source/MaterialAssetWizard/Public/MaterialFactoryWithAssetWizard.h, строка 20 · prototype

```
UMaterialFactoryWithAssetWizardBase::UMaterialFactoryWithAssetWizardBase()
```

Явное объявление · строки 20–20

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-174154"></a>

## UMaterialFactoryWithAssetWizardBase::ConfigureProperties

Plugins/Editor/MaterialAssetWizard/Source/MaterialAssetWizard/Public/MaterialFactoryWithAssetWizard.h, строка 22 · prototype

```
bool UMaterialFactoryWithAssetWizardBase::ConfigureProperties()
```

[Разбор связанной реализации](symbols-0175.md#sym-174140)

<a id="sym-174155"></a>

## UMaterialFactoryWithAssetWizardBase::ConfigurePropertiesAsync

Plugins/Editor/MaterialAssetWizard/Source/MaterialAssetWizard/Public/MaterialFactoryWithAssetWizard.h, строка 23 · prototype

```
bool UMaterialFactoryWithAssetWizardBase::ConfigurePropertiesAsync(FOnFactoryConfigurePropertiesAsyncComplete OnComplete,FOnFactoryConfigurePropertiesAsyncCancelled OnCancelled)
```

[Разбор связанной реализации](symbols-0175.md#sym-174141)

<a id="sym-174156"></a>

## UMaterialFactoryWithAssetWizardBase::ShouldShowInNewMenu

Plugins/Editor/MaterialAssetWizard/Source/MaterialAssetWizard/Public/MaterialFactoryWithAssetWizard.h, строка 24 · function

```
bool UMaterialFactoryWithAssetWizardBase::ShouldShowInNewMenu() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 24–24

```
24 Возвращает false
```

<a id="sym-174157"></a>

## UMaterialFactoryWithAssetWizardBase::OnAssetsActivated

Plugins/Editor/MaterialAssetWizard/Source/MaterialAssetWizard/Public/MaterialFactoryWithAssetWizard.h, строка 27 · prototype

```
void UMaterialFactoryWithAssetWizardBase::OnAssetsActivated(const TArray<FAssetData> & AssetData,EAssetTypeActivationMethod::Type Method)
```

[Разбор связанной реализации](symbols-0175.md#sym-174142)

<a id="sym-174158"></a>

## UMaterialFactoryWithAssetWizardBase::CreateWindowArguments

Plugins/Editor/MaterialAssetWizard/Source/MaterialAssetWizard/Public/MaterialFactoryWithAssetWizard.h, строка 29 · prototype

```
SWindow::FArguments UMaterialFactoryWithAssetWizardBase::CreateWindowArguments() const
```

[Разбор связанной реализации](symbols-0175.md#sym-174143)

<a id="sym-174159"></a>

## UMaterialFactoryWithAssetWizardBase::CreateTaggedAssetBrowserArguments

Plugins/Editor/MaterialAssetWizard/Source/MaterialAssetWizard/Public/MaterialFactoryWithAssetWizard.h, строка 30 · prototype

```
STaggedAssetBrowser::FArguments UMaterialFactoryWithAssetWizardBase::CreateTaggedAssetBrowserArguments() const
```

[Разбор связанной реализации](symbols-0175.md#sym-174144)

<a id="sym-174160"></a>

## UMaterialFactoryWithAssetWizard::UMaterialFactoryWithAssetWizard

Plugins/Editor/MaterialAssetWizard/Source/MaterialAssetWizard/Public/MaterialFactoryWithAssetWizard.h, строка 54 · prototype

```
UMaterialFactoryWithAssetWizard::UMaterialFactoryWithAssetWizard()
```

[Разбор связанной реализации](symbols-0175.md#sym-174145)

<a id="sym-174161"></a>

## UMaterialFactoryWithAssetWizard::FactoryCreateNew

Plugins/Editor/MaterialAssetWizard/Source/MaterialAssetWizard/Public/MaterialFactoryWithAssetWizard.h, строка 56 · prototype

```
UObject * UMaterialFactoryWithAssetWizard::FactoryCreateNew(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

[Разбор связанной реализации](symbols-0175.md#sym-174146)

<a id="sym-174162"></a>

## UMaterialFactoryWithAssetWizard::ShouldShowInNewMenu

Plugins/Editor/MaterialAssetWizard/Source/MaterialAssetWizard/Public/MaterialFactoryWithAssetWizard.h, строка 57 · prototype

```
bool UMaterialFactoryWithAssetWizard::ShouldShowInNewMenu() const
```

[Разбор связанной реализации](symbols-0175.md#sym-174147)

<a id="sym-174163"></a>

## UMaterialInstanceConstantFactoryWithAssetWizard::UMaterialInstanceConstantFactoryWithAssetWizard

Plugins/Editor/MaterialAssetWizard/Source/MaterialAssetWizard/Public/MaterialFactoryWithAssetWizard.h, строка 67 · prototype

```
UMaterialInstanceConstantFactoryWithAssetWizard::UMaterialInstanceConstantFactoryWithAssetWizard()
```

[Разбор связанной реализации](symbols-0175.md#sym-174148)

<a id="sym-174164"></a>

## UMaterialInstanceConstantFactoryWithAssetWizard::FactoryCreateNew

Plugins/Editor/MaterialAssetWizard/Source/MaterialAssetWizard/Public/MaterialFactoryWithAssetWizard.h, строка 69 · prototype

```
UObject * UMaterialInstanceConstantFactoryWithAssetWizard::FactoryCreateNew(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

[Разбор связанной реализации](symbols-0175.md#sym-174149)

<a id="sym-174165"></a>

## UMaterialInstanceConstantFactoryWithAssetWizard::ShouldShowInNewMenu

Plugins/Editor/MaterialAssetWizard/Source/MaterialAssetWizard/Public/MaterialFactoryWithAssetWizard.h, строка 70 · prototype

```
bool UMaterialInstanceConstantFactoryWithAssetWizard::ShouldShowInNewMenu() const
```

[Разбор связанной реализации](symbols-0175.md#sym-174150)

<a id="sym-174166"></a>

## FStaticPermutationProperties::FStaticPermutationProperties

Plugins/Editor/MaterialValidation/Source/Private/MaterialValidationAssetData.h, строка 42 · prototype

```
FStaticPermutationProperties::FStaticPermutationProperties()
```

[Разбор связанной реализации](symbols-0175.md#sym-174215)

<a id="sym-174167"></a>

## FStaticPermutationProperties::operator ==

Plugins/Editor/MaterialValidation/Source/Private/MaterialValidationAssetData.h, строка 44 · prototype

```
bool FStaticPermutationProperties::operator ==(const FStaticPermutationProperties & Other) const
```

Явное объявление · строки 44–44

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-174168"></a>

## FStaticPermutationPropertyOverrideFlags::FStaticPermutationPropertyOverrideFlags

Plugins/Editor/MaterialValidation/Source/Private/MaterialValidationAssetData.h, строка 81 · prototype

```
FStaticPermutationPropertyOverrideFlags::FStaticPermutationPropertyOverrideFlags()
```

[Разбор связанной реализации](symbols-0175.md#sym-174217)

<a id="sym-174169"></a>

## MaterialValidation::BuildPermutationHash

Plugins/Editor/MaterialValidation/Source/Private/MaterialValidationAssetData.h, строка 142 · prototype

```
uint32 MaterialValidation::BuildPermutationHash(FStaticPermutationProperties const & InStaticProperties,TConstArrayView<uint32> InStaticSwitchValues,TConstArrayView<uint32> InComponentMaskValues,uint32 InMaterialLayerHash)
```

[Разбор связанной реализации](symbols-0175.md#sym-174224)

<a id="sym-174170"></a>

## MaterialValidation::SBaseMaterialTableRow::SLATE_BEGIN_ARGS

Plugins/Editor/MaterialValidation/Source/Private/MaterialValidationChangelistTab.cpp, строка 72 · function

```
MaterialValidation::SBaseMaterialTableRow::SLATE_BEGIN_ARGS(SBaseMaterialTableRow)
```

AST · строки 72–72

```
72 Пустое тело функции.
```

<a id="sym-174171"></a>

## MaterialValidation::SBaseMaterialTableRow::SLATE_ARGUMENT

Plugins/Editor/MaterialValidation/Source/Private/MaterialValidationChangelistTab.cpp, строка 73 · function

```
MaterialValidation::SBaseMaterialTableRow::SLATE_ARGUMENT(TSharedPtr<FBaseMaterialRow>,Item)
```

Границы Ctags · строки 73–81

```
79 Записывает в Item значение InArgs._Item
80 Вызывает SMultiColumnTableRow<TSharedPtr<FBaseMaterialRow>>::Construct(FSuperRowType::FArguments(), InOwnerTable)
```

<a id="sym-174172"></a>

## MaterialValidation::SBaseMaterialTableRow::GenerateWidgetForColumn

Plugins/Editor/MaterialValidation/Source/Private/MaterialValidationChangelistTab.cpp, строка 83 · function

```
TSharedRef<SWidget> MaterialValidation::SBaseMaterialTableRow::GenerateWidgetForColumn(const FName & ColumnName)
```

AST · строки 83–125

```
85 Если (!Item.IsValid())
87   Возвращает SNew(STextBlock).Text(FText::GetEmpty())
89 Если (ColumnName == FBaseMaterialRow::ColumnId_AssetPath)
91   Если (Item->bIsSummaryRow)
93     Возвращает SNew(STextBlock) .Text(LOCTEXT("TotalRow", "Total")) .Font(FAppStyle::GetFontStyle("BoldFont"))
97   Возвращает GenerateAssetPathWidget(Item->AssetPath, FSlateColor::UseForeground())
99 Если (ColumnName == FBaseMaterialRow::ColumnId_Instances)
101   Если (Item->bIsSummaryRow)
103     Возвращает SNew(STextBlock).Text(FText::GetEmpty())
105   Возвращает SNew(STextBlock).Text(FText::AsNumber(Item->InstanceCount))
107 Если (ColumnName == FBaseMaterialRow::ColumnId_ChangelistInstances)
109   Если (Item->bIsSummaryRow)
111     Возвращает SNew(STextBlock).Text(FText::GetEmpty())
113   Возвращает SNew(STextBlock).Text(FText::AsNumber(Item->ChangelistInstanceCount))
115 Если (ColumnName == FBaseMaterialRow::ColumnId_FastDelta)
117   Возвращает MakeDeltaCell(Item->FastShaderDelta)
119 Если (ColumnName == FBaseMaterialRow::ColumnId_SlowDelta)
121   Возвращает MakeDeltaCell(Item->SlowShaderDelta)
124 Возвращает SNew(STextBlock).Text(GUnknownText)
```

<a id="sym-174173"></a>

## MaterialValidation::SBaseMaterialTableRow::MakeDeltaCell

Plugins/Editor/MaterialValidation/Source/Private/MaterialValidationChangelistTab.cpp, строка 128 · function

```
TSharedRef<SWidget> MaterialValidation::SBaseMaterialTableRow::MakeDeltaCell(TOptional<int32> Delta)
```

AST · строки 128–137

```
130 Если (Delta.IsSet())
132   Возвращает SNew(STextBlock) .Text(GetTextSignedInt(*Delta)) .ColorAndOpacity(GetDeltaColor(*Delta))
136 Возвращает SNew(STextBlock).Text(GEmptyText)
```

<a id="sym-174174"></a>

## MaterialValidation::SChangelistsTab::SLATE_BEGIN_ARGS

Plugins/Editor/MaterialValidation/Source/Private/MaterialValidationChangelistTab.cpp, строка 154 · function

```
MaterialValidation::SChangelistsTab::SLATE_BEGIN_ARGS(SChangelistsTab)
```

AST · строки 154–154

```
154 Пустое тело функции.
```

<a id="sym-174175"></a>

## MaterialValidation::SChangelistsTab::SLATE_END_ARGS

Plugins/Editor/MaterialValidation/Source/Private/MaterialValidationChangelistTab.cpp, строка 155 · function

```
MaterialValidation::SChangelistsTab::SLATE_END_ARGS()
```

Границы Ctags · строки 155–304

```
160 Операция — ChildSlot [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .Padding(4.f, 4.f, 4.f, 0.f) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(0.f, 0.f, 8.f, 0.f) [ SNew(SCheckBox) .IsChecked_Lambda([this]() { return bFilterOpenedFilesOnly ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; }) .OnCheckStateChanged_Lambda([this](ECheckBoxState NewState) { bFilterOpenedFilesOnly = (NewState == ECheckBoxState::Checked); }) .ToolTipText(LOCTEXT("FilterOpenedOnly_Tooltip", "Only show changelists that have at least one file opened for edit (excluding shelved-only changelists).")) [ SNew(STextBlock).Text(LOCTEXT("FilterOpenedOnly", "Opened files only")) ] ] + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(SCheckBox) .IsChecked_Lambda([this]() { return bFilterMaterialAssetsOnly ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; }) .OnCheckStateChanged_Lambda([this](ECheckBoxState NewState) { bFilterMaterialAssetsOnly = (NewState == ECheckBoxState::Checked); }) .ToolTipText(LOCTEXT("FilterMaterialsOnly_Tooltip", "Only show changelists that contain at least one material, material instance, or material function asset.")) [ SNew(STextBlock).Text(LOCTEXT("FilterMaterialsOnly", "Material assets only")) ] ] ] + SVerticalBox::Slot() .AutoHeight() .Padding(4.f) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .FillWidth(1.f) [ SAssignNew(ChangelistComboBox, SComboBox<TSharedPtr<FChangelistEntry>>) .OptionsSource(&ChangelistEntries) .OnGenerateWidget_Lambda([](TSharedPtr<FChangelistEntry> Entry) -> TSharedRef<SWidget> { return SNew(STextBlock) .Text(Entry.IsValid() ? Entry->DisplayText : FText::GetEmpty()); }) .OnSelectionChanged_Lambda([this](TSharedPtr<FChangelistEntry> Entry, ESelectInfo::Type) { if (SelectedEntry != Entry) { SelectedEntry = Entry; ResetMaterialsList(); } }) [ SNew(STextBlock) .Text_Lambda([this]() { return SelectedEntry.IsValid() ? SelectedEntry->DisplayText : LOCTEXT("NoChangelist", "(no changelist selected)"); }) ] ] + SHorizontalBox::Slot() .AutoWidth() .Padding(4.f, 0.f) [ SNew(SButton) .Text(LOCTEXT("Refresh", "Refresh")) .OnClicked(this, &SChangelistsTab::OnRefreshClicked) ] + SHorizontalBox::Slot() .AutoWidth() [ SNew(SButton) .Text(LOCTEXT("Validate", "Validate")) .OnClicked(this, &SChangelistsTab::OnValidateClicked) ] + SHorizontalBox::Slot() .AutoWidth() .Padding(4.f, 0.f) [ SNew(SButton) .Text(LOCTEXT("ValidateSlow", "Validate (Slow)")) .OnClicked(this, &SChangelistsTab::OnValidateSlowClicked) ] ] + SVerticalBox::Slot() .FillHeight(1.f) .Padding(4.f) [ SNew(SScrollBox) + SScrollBox::Slot() [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() [ SAssignNew(BaseMaterialsList, SListView<TSharedPtr<FBaseMaterialRow>>) .HeaderRow( SNew(SHeaderRow) + SHeaderRow::Column(FBaseMaterialRow::ColumnId_AssetPath) .HAlignHeader(HAlign_Center).HAlignCell(HAlign_Left) .DefaultLabel(LOCTEXT("ColAssetPath", "Base Material")) .ManualWidth_Lambda([]() { return GAssetNameColumnWidth; }) .OnWidthChanged_Lambda([](float NewWidth) { GAssetNameColumnWidth = NewWidth; }) + SHeaderRow::Column(FBaseMaterialRow::ColumnId_Instances) .HAlignHeader(HAlign_Center).HAlignCell(HAlign_Center) .DefaultLabel(LOCTEXT("ColInstances", "Instance Count")) .FixedWidth(100.f) + SHeaderRow::Column(FBaseMaterialRow::ColumnId_ChangelistInstances) .HAlignHeader(HAlign_Center).HAlignCell(HAlign_Center) .DefaultLabel(LOCTEXT("ColCLInstances", "Instances in Changelist")) .FixedWidth(150.f) + SHeaderRow::Column(FBaseMaterialRow::ColumnId_FastDelta) .HAlignHeader(HAlign_Center).HAlignCell(HAlign_Center) .DefaultLabel(LOCTEXT("ColFastDelta", "Shader Delta (Fast)")) .FixedWidth(130.f) + SHeaderRow::Column(FBaseMaterialRow::ColumnId_SlowDelta) .HAlignHeader(HAlign_Center).HAlignCell(HAlign_Center) .DefaultLabel(LOCTEXT("ColSlowDelta", "Shader Delta (Slow)")) .FixedWidth(130.f) ) .ListItemsSource(&BaseMaterialRows) .OnGenerateRow_Lambda([](TSharedPtr<FBaseMaterialRow> Item, const TSharedRef<STableViewBase>& OwnerTable) { return SNew(SBaseMaterialTableRow, OwnerTable).Item(Item); }) .SelectionMode(ESelectionMode::None) ] + SVerticalBox::Slot() .AutoHeight() .Padding(0.f, 4.f) [ SAssignNew(NotesText, STextBlock) .AutoWrapText(true) ] ] ] ]
```

<a id="sym-174176"></a>

## MaterialValidation::SChangelistsTab::SLATE_END_ARGS::__anon5bf6f3a30102

Plugins/Editor/MaterialValidation/Source/Private/MaterialValidationChangelistTab.cpp, строка 174 · function

```
MaterialValidation::SChangelistsTab::SLATE_END_ARGS::__anon5bf6f3a30102()
```

Лямбда AST · строки 174–174

```
174 Захват лямбды — [this]
174 Возвращает bFilterOpenedFilesOnly ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-174177"></a>

## MaterialValidation::SChangelistsTab::SLATE_END_ARGS::__anon5bf6f3a30202

Plugins/Editor/MaterialValidation/Source/Private/MaterialValidationChangelistTab.cpp, строка 175 · function

```
MaterialValidation::SChangelistsTab::SLATE_END_ARGS::__anon5bf6f3a30202(ECheckBoxState NewState)
```

Лямбда AST · строки 175–175

```
175 Захват лямбды — [this]
175 Записывает в bFilterOpenedFilesOnly значение (NewState == ECheckBoxState::Checked)
```

<a id="sym-174178"></a>

## MaterialValidation::SChangelistsTab::SLATE_END_ARGS::__anon5bf6f3a30302

Plugins/Editor/MaterialValidation/Source/Private/MaterialValidationChangelistTab.cpp, строка 186 · function

```
MaterialValidation::SChangelistsTab::SLATE_END_ARGS::__anon5bf6f3a30302()
```

Лямбда AST · строки 186–186

```
186 Захват лямбды — [this]
186 Возвращает bFilterMaterialAssetsOnly ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-174179"></a>

## MaterialValidation::SChangelistsTab::SLATE_END_ARGS::__anon5bf6f3a30402

Plugins/Editor/MaterialValidation/Source/Private/MaterialValidationChangelistTab.cpp, строка 187 · function

```
MaterialValidation::SChangelistsTab::SLATE_END_ARGS::__anon5bf6f3a30402(ECheckBoxState NewState)
```

Лямбда AST · строки 187–187

```
187 Захват лямбды — [this]
187 Записывает в bFilterMaterialAssetsOnly значение (NewState == ECheckBoxState::Checked)
```

<a id="sym-174180"></a>

## MaterialValidation::SChangelistsTab::SLATE_END_ARGS::__anon5bf6f3a30502

Plugins/Editor/MaterialValidation/Source/Private/MaterialValidationChangelistTab.cpp, строка 205 · function

```
TSharedRef<SWidget> MaterialValidation::SChangelistsTab::SLATE_END_ARGS::__anon5bf6f3a30502(TSharedPtr<FChangelistEntry> Entry)
```

Лямбда AST · строки 205–208

```
204 Захват лямбды — []
206 Возвращает SNew(STextBlock) .Text(Entry.IsValid() ? Entry->DisplayText : FText::GetEmpty())
```

<a id="sym-174181"></a>

## MaterialValidation::SChangelistsTab::SLATE_END_ARGS::__anon5bf6f3a30602

Plugins/Editor/MaterialValidation/Source/Private/MaterialValidationChangelistTab.cpp, строка 210 · function

```
MaterialValidation::SChangelistsTab::SLATE_END_ARGS::__anon5bf6f3a30602(TSharedPtr<FChangelistEntry> Entry, ESelectInfo::Type)
```

Лямбда AST · строки 210–216

```
209 Захват лямбды — [this]
211 Если (SelectedEntry != Entry)
213   Записывает в SelectedEntry значение Entry
214   Вызывает ResetMaterialsList()
```

<a id="sym-174182"></a>

## MaterialValidation::SChangelistsTab::SLATE_END_ARGS::__anon5bf6f3a30702

Plugins/Editor/MaterialValidation/Source/Private/MaterialValidationChangelistTab.cpp, строка 220 · function

```
MaterialValidation::SChangelistsTab::SLATE_END_ARGS::__anon5bf6f3a30702()
```

Лямбда AST · строки 220–224

```
219 Захват лямбды — [this]
221 Возвращает SelectedEntry.IsValid() ? SelectedEntry->DisplayText : LOCTEXT("NoChangelist", "(no changelist selected)")
```

<a id="sym-174183"></a>

## MaterialValidation::SChangelistsTab::SLATE_END_ARGS::__anon5bf6f3a30802

Plugins/Editor/MaterialValidation/Source/Private/MaterialValidationChangelistTab.cpp, строка 268 · function

```
MaterialValidation::SChangelistsTab::SLATE_END_ARGS::__anon5bf6f3a30802()
```

Лямбда AST · строки 268–268

```
268 Захват лямбды — []
268 Возвращает GAssetNameColumnWidth
```

<a id="sym-174184"></a>

## MaterialValidation::SChangelistsTab::SLATE_END_ARGS::__anon5bf6f3a30902

Plugins/Editor/MaterialValidation/Source/Private/MaterialValidationChangelistTab.cpp, строка 269 · function

```
MaterialValidation::SChangelistsTab::SLATE_END_ARGS::__anon5bf6f3a30902(float NewWidth)
```

Лямбда AST · строки 269–269

```
269 Захват лямбды — []
269 Записывает в GAssetNameColumnWidth значение NewWidth
```

<a id="sym-174185"></a>

## MaterialValidation::SChangelistsTab::SLATE_END_ARGS::__anon5bf6f3a30a02

Plugins/Editor/MaterialValidation/Source/Private/MaterialValidationChangelistTab.cpp, строка 289 · function

```
MaterialValidation::SChangelistsTab::SLATE_END_ARGS::__anon5bf6f3a30a02(TSharedPtr<FBaseMaterialRow> Item, const TSharedRef<STableViewBase>& OwnerTable)
```

Лямбда AST · строки 289–291

```
288 Захват лямбды — []
290 Возвращает SNew(SBaseMaterialTableRow, OwnerTable).Item(Item)
```

<a id="sym-174186"></a>

## MaterialValidation::SChangelistsTab::ResetMaterialsList

Plugins/Editor/MaterialValidation/Source/Private/MaterialValidationChangelistTab.cpp, строка 308 · function

```
void MaterialValidation::SChangelistsTab::ResetMaterialsList()
```

AST · строки 308–313

```
310 Вызывает BaseMaterialRows.Reset()
311 Вызывает BaseMaterialsList->RequestListRefresh()
312 Вызывает NotesText->SetText(FText::GetEmpty())
```

<a id="sym-174187"></a>

## MaterialValidation::SChangelistsTab::OnRefreshClicked

Plugins/Editor/MaterialValidation/Source/Private/MaterialValidationChangelistTab.cpp, строка 316 · function

```
FReply MaterialValidation::SChangelistsTab::OnRefreshClicked()
```

AST · строки 316–405

```
318 Если (!ISourceControlModule::Get().IsEnabled())
320   Вызывает NotesText->SetText(LOCTEXT("SCDisabled", "Source control is not enabled."))
321   Возвращает FReply::Handled()
324 Объявляет — ISourceControlProvider& Provider = ISourceControlModule::Get().GetProvider();
326 Объявляет — TSharedRef<FUpdatePendingChangelistsStatus, ESPMode::ThreadSafe> UpdateOp = ISourceControlOperation::Create<FUpdatePendingChangelistsStatus>();
327 Вызывает UpdateOp->SetUpdateAllChangelists(true)
328 Вызывает UpdateOp->SetUpdateFilesStates(true)
329 Вызывает Provider.Execute(UpdateOp, EConcurrency::Synchronous)
331 Объявляет — TArray<FSourceControlChangelistRef> Changelists = Provider.GetChangelists(EStateCacheUsage::Use);
332 Объявляет — TArray<FSourceControlChangelistStateRef> ChangelistStates;
333 Вызывает Provider.GetState(Changelists, ChangelistStates, EStateCacheUsage::Use)
335 Вызывает ChangelistEntries.Reset()
336 Перебор — for (FSourceControlChangelistStateRef const& State : ChangelistStates)
339   Если (bFilterOpenedFilesOnly && State->GetFilesStatesNum() == 0)
341     Переходит к следующей итерации — continue;
345   Если (bFilterMaterialAssetsOnly && !ChangelistHasMaterialAsset(State))
347     Переходит к следующей итерации — continue;
351   Объявляет — FString Description = State->GetDescriptionText().ToString();
352   Объявляет — int32 NewlineIndex;
353   Если (Description.FindChar(TEXT('\n'), NewlineIndex))
355     Вызывает Description.LeftInline(NewlineIndex)
356     Вызывает Description.TrimEndInline()
359   Объявляет — TSharedPtr<FChangelistEntry> Entry = MakeShared<FChangelistEntry>();
360   Записывает в Entry->ChangelistState значение State
361   Записывает в Entry->DisplayText значение FText::Format(LOCTEXT("EntryFmt", "{0}: {1}"), State->GetDisplayText(), FText::FromString(Description))
362   Вызывает ChangelistEntries.Add(Entry)
366 Вызывает ChangelistEntries.Sort([](TSharedPtr<FChangelistEntry> const& A, TSharedPtr<FChangelistEntry> const& B) { int64 const NumA = FCString::Atoi64(*A->ChangelistState->GetDisplayText().ToString()); int64 const NumB = FCString::Atoi64(*B->ChangelistState->GetDisplayText().ToString()); return NumA > NumB; })
373 Вызывает ChangelistComboBox->RefreshOptions()
377 Объявляет — FText const PreviousDisplayText = SelectedEntry.IsValid() ? SelectedEntry->ChangelistState->GetDisplayText() : FText::GetEmpty();
378 Объявляет — TSharedPtr<FChangelistEntry>* ReselectedEntry = ChangelistEntries.FindByPredicate([&PreviousDisplayText](TSharedPtr<FChangelistEntry> const& E) { return E->ChangelistState->GetDisplayText().EqualTo(PreviousDisplayText); });
383 Если (ReselectedEntry)
385   Записывает в SelectedEntry значение *ReselectedEntry
386   Вызывает ChangelistComboBox->SetSelectedItem(SelectedEntry)
388 Иначе
391   Вызывает ResetMaterialsList()
393   Если (ChangelistEntries.Num() > 0)
395     Вызывает ChangelistComboBox->SetSelectedItem(ChangelistEntries[0])
396     Записывает в SelectedEntry значение ChangelistEntries[0]
398   Иначе
400     Записывает в SelectedEntry значение nullptr
404 Возвращает FReply::Handled()
```

<a id="sym-174188"></a>

## MaterialValidation::SChangelistsTab::OnRefreshClicked::__anon5bf6f3a30b02

Plugins/Editor/MaterialValidation/Source/Private/MaterialValidationChangelistTab.cpp, строка 367 · function

```
MaterialValidation::SChangelistsTab::OnRefreshClicked::__anon5bf6f3a30b02(TSharedPtr<FChangelistEntry> const& A, TSharedPtr<FChangelistEntry> const& B)
```

Лямбда AST · строки 367–371

```
366 Захват лямбды — []
368 Объявляет — int64 const NumA = FCString::Atoi64(*A->ChangelistState->GetDisplayText().ToString());
369 Объявляет — int64 const NumB = FCString::Atoi64(*B->ChangelistState->GetDisplayText().ToString());
370 Возвращает NumA > NumB
```

<a id="sym-174189"></a>

## MaterialValidation::SChangelistsTab::OnRefreshClicked::__anon5bf6f3a30c02

Plugins/Editor/MaterialValidation/Source/Private/MaterialValidationChangelistTab.cpp, строка 379 · function

```
MaterialValidation::SChangelistsTab::OnRefreshClicked::__anon5bf6f3a30c02(TSharedPtr<FChangelistEntry> const& E)
```

Лямбда AST · строки 379–381

```
378 Захват лямбды — [&PreviousDisplayText]
380 Возвращает E->ChangelistState->GetDisplayText().EqualTo(PreviousDisplayText)
```

<a id="sym-174190"></a>

## MaterialValidation::SChangelistsTab::FindGroupForMaterial

Plugins/Editor/MaterialValidation/Source/Private/MaterialValidationChangelistTab.cpp, строка 429 · function

```
UMaterialValidationGroup * MaterialValidation::SChangelistsTab::FindGroupForMaterial(TArray<UMaterialValidationGroup * > const & InGroups,UMaterial * InMaterial)
```

AST · строки 429–442

```
431 Перебор — for (UMaterialValidationGroup* Group : InGroups)
433   Объявляет — bool bIsInGroupPath = false;
434   Объявляет — bool bIsInGroup = false;
435   Вызывает UMaterialValidationLibrary::IsMaterialInGroup(Group, InMaterial, bIsInGroupPath, bIsInGroup)
436   Если (bIsInGroupPath)
438     Возвращает Group
441 Возвращает nullptr
```

<a id="sym-174191"></a>

## MaterialValidation::SChangelistsTab::FindGroupForMaterialInstance

Plugins/Editor/MaterialValidation/Source/Private/MaterialValidationChangelistTab.cpp, строка 445 · function

```
UMaterialValidationGroup * MaterialValidation::SChangelistsTab::FindGroupForMaterialInstance(TArray<UMaterialValidationGroup * > const & InGroups,UMaterialInstanceConstant * InInstance)
```

AST · строки 445–458

```
447 Перебор — for (UMaterialValidationGroup* Group : InGroups)
449   Объявляет — bool bMaterialInGroup = false;
450   Объявляет — bool bMaterialPermutationInGroup = false;
451   Вызывает UMaterialValidationLibrary::IsMaterialInstanceInGroup(Group, InInstance, bMaterialInGroup, bMaterialPermutationInGroup)
452   Если (bMaterialInGroup)
454     Возвращает Group
457 Возвращает nullptr
```

<a id="sym-174192"></a>

## MaterialValidation::SChangelistsTab::CollectFromChangelist

Plugins/Editor/MaterialValidation/Source/Private/MaterialValidationChangelistTab.cpp, строка 465 · function

```
void MaterialValidation::SChangelistsTab::CollectFromChangelist(TArray<UMaterialValidationGroup * > const & InGroups,TArray<FSourceControlStateRef> const & InFileStates,bool bExpandFunctions,FValidateCollectionResult & OutResult)
```

AST · строки 465–533

```
467 Перебор — for (FSourceControlStateRef const& FileState : InFileStates)
469   Объявляет — FString const& Filename = FileState->GetFilename();
471   Объявляет — FString PackageName;
472   Если (!FPackageName::TryConvertFilenameToLongPackageName(Filename, PackageName))
474     Переходит к следующей итерации — continue;
477   Операция — ++OutResult.TotalFilesChecked
479   Объявляет — FString const ShortName = FPackageName::GetShortName(PackageName);
480   Объявляет — FString const ObjectPath = PackageName + TEXT(".") + ShortName;
481   Объявляет — UObject* WorkspaceAsset = StaticLoadObject(UObject::StaticClass(), nullptr, *ObjectPath, nullptr, LOAD_NoWarn | LOAD_Quiet);
482   Если (WorkspaceAsset == nullptr)
484     Вызывает OutResult.SkippedAssets.Add(FPaths::GetCleanFilename(Filename))
485     Переходит к следующей итерации — continue;
488   Объявляет — UMaterial* Material = Cast<UMaterial>(WorkspaceAsset);
489   Объявляет — UMaterialInstanceConstant* MaterialInstance = Cast<UMaterialInstanceConstant>(WorkspaceAsset);
490   Объявляет — UMaterialFunction* MaterialFunction = Cast<UMaterialFunction>(WorkspaceAsset);
492   Если (Material != nullptr)
494     Если (FindGroupForMaterial(InGroups, Material))
496       Вызывает OutResult.BaseMaterials.AddUnique(Material)
497       Операция — OutResult.ChangelistInstanceCounts.FindOrAdd(FSoftObjectPath(Material))++
498       Вызывает OutResult.ModifiedObjects.Add(Material)
501   Если (MaterialInstance != nullptr && MaterialInstance->bHasStaticPermutationResource)
503     Если (FindGroupForMaterialInstance(InGroups, MaterialInstance))
505       Вызывает OutResult.BaseMaterials.AddUnique(MaterialInstance->GetMaterial())
506       Операция — OutResult.ChangelistInstanceCounts.FindOrAdd(FSoftObjectPath(MaterialInstance->GetMaterial()))++
507       Вызывает OutResult.ModifiedObjects.Add(MaterialInstance)
511   Если (MaterialFunction != nullptr)
513     Записывает в OutResult.bHasFunctionFiles значение true
515     Если (bExpandFunctions)
521       Объявляет — TArray<FAssetData> MaterialAssetDatas;
522       Вызывает UMaterialEditingLibrary::GetMaterialsReferencingFunction(MaterialFunction, MaterialAssetDatas)
523       Перебор — for (FAssetData const& AssetData : MaterialAssetDatas)
525         Если (UMaterial* BaseMaterial = Cast<UMaterial>(AssetData.GetAsset()))
527           Вызывает OutResult.BaseMaterials.AddUnique(BaseMaterial)
```

<a id="sym-174193"></a>

## MaterialValidation::SChangelistsTab::EnsureValidSelection

Plugins/Editor/MaterialValidation/Source/Private/MaterialValidationChangelistTab.cpp, строка 536 · function

```
bool MaterialValidation::SChangelistsTab::EnsureValidSelection()
```

AST · строки 536–549

```
538 Если (!SelectedEntry.IsValid())
540   Вызывает NotesText->SetText(LOCTEXT("NoSelection", "No changelist selected. Press Refresh first."))
541   Возвращает false
543 Если (!SelectedEntry->ChangelistState.IsValid())
545   Вызывает NotesText->SetText(LOCTEXT("InvalidState", "Changelist state is no longer valid. Press Refresh."))
546   Возвращает false
548 Возвращает true
```

<a id="sym-174194"></a>

## MaterialValidation::SChangelistsTab::UpdateResults

Plugins/Editor/MaterialValidation/Source/Private/MaterialValidationChangelistTab.cpp, строка 565 · function

```
void MaterialValidation::SChangelistsTab::UpdateResults(FValidateCollectionResult const & Collection,TMap<FSoftObjectPath,FPerMaterialResult> const & PerMaterialResults,EValidationMode Mode)
```

AST · строки 565–640

```
568 Если (!BaseMaterialRows.IsEmpty() && BaseMaterialRows.Last()->bIsSummaryRow)
570   Вызывает BaseMaterialRows.Pop()
574 Перебор — for (UMaterial* Material : Collection.BaseMaterials)
576   Объявляет — FSoftObjectPath const Path(Material);
579   Объявляет — TSharedPtr<FBaseMaterialRow>* Existing = BaseMaterialRows.FindByPredicate([&Path](TSharedPtr<FBaseMaterialRow> const& R) { return R->AssetPath == Path; });
581   Объявляет — FBaseMaterialRow RowData = Existing ? **Existing : FBaseMaterialRow{};
582   Записывает в RowData.AssetPath значение Path
583   Если (FPerMaterialResult const* Result = PerMaterialResults.Find(Path))
585     Записывает в RowData.InstanceCount значение Result->InstanceCount
586     Записывает в RowData.ChangelistInstanceCount значение Result->ChangelistInstanceCount
587     Если (Mode == EValidationMode::Fast)
589       Записывает в RowData.FastShaderDelta значение Result->ShaderDelta
591     Иначе
593       Записывает в RowData.SlowShaderDelta значение Result->ShaderDelta
598   Объявляет — TSharedPtr<FBaseMaterialRow> Row = MakeShared<FBaseMaterialRow>(RowData);
599   Если (Existing)
601     Записывает в *Existing значение Row
603   Иначе
605     Вызывает BaseMaterialRows.Add(Row)
610 Объявляет — TSharedPtr<FBaseMaterialRow> Summary = MakeShared<FBaseMaterialRow>();
611 Записывает в Summary->bIsSummaryRow значение true
612 Перебор — for (TSharedPtr<FBaseMaterialRow> const& R : BaseMaterialRows)
614   Если (R->FastShaderDelta.IsSet())
616     Записывает в Summary->FastShaderDelta значение Summary->FastShaderDelta.Get(0) + *R->FastShaderDelta
618   Если (R->SlowShaderDelta.IsSet())
620     Записывает в Summary->SlowShaderDelta значение Summary->SlowShaderDelta.Get(0) + *R->SlowShaderDelta
623 Вызывает BaseMaterialRows.Add(Summary)
624 Вызывает BaseMaterialsList->RequestListRefresh()
627 Объявляет — TArray<FText> Notes;
628 Если (Collection.bHasFunctionFiles)
630   Вызывает Notes.Add(LOCTEXT("FunctionFilesNote", "Note: changelist contains material function(s). Base materials that reference these are not analyzed in slow mode."))
632 Если (Collection.SkippedAssets.Num() > 0)
634   Вызывает Notes.Add(FText::Format( LOCTEXT("SkippedAssetsFmt", "Could not load {0} asset(s): {1}"), FText::AsNumber(Collection.SkippedAssets.Num()), FText::FromString(FString::Join(Collection.SkippedAssets, TEXT(", ")))))
639 Вызывает NotesText->SetText(FText::Join(FText::FromString(TEXT("\n")), Notes))
```

<a id="sym-174195"></a>

## MaterialValidation::SChangelistsTab::UpdateResults::__anon5bf6f3a30d02

Plugins/Editor/MaterialValidation/Source/Private/MaterialValidationChangelistTab.cpp, строка 579 · function

```
MaterialValidation::SChangelistsTab::UpdateResults::__anon5bf6f3a30d02(TSharedPtr<FBaseMaterialRow> const& R)
```

Лямбда AST · строки 579–579

```
579 Захват лямбды — [&Path]
579 Возвращает R->AssetPath == Path
```

<a id="sym-174196"></a>

## MaterialValidation::SChangelistsTab::OnValidateClicked

Plugins/Editor/MaterialValidation/Source/Private/MaterialValidationChangelistTab.cpp, строка 643 · function

```
FReply MaterialValidation::SChangelistsTab::OnValidateClicked()
```

AST · строки 643–675

```
645 Если (!EnsureValidSelection())
647   Возвращает FReply::Handled()
650 Объявляет — TArray<UMaterialValidationGroup*> Groups;
651 Вызывает UMaterialValidationLibrary::GetAllGroups(Groups, /*bInSyncLoad*/true)
653 Объявляет — FValidateCollectionResult Collection;
654 Вызывает CollectFromChangelist(Groups, SelectedEntry->ChangelistState->GetFilesStates(), /*bExpandFunctions=*/true, Collection)
656 Объявляет — TMap<FSoftObjectPath, FPerMaterialResult> PerMaterialResults;
657 Перебор — for (UMaterial* BaseMaterial : Collection.BaseMaterials)
659   Объявляет — FSoftObjectPath const Path(BaseMaterial);
660   Если (UMaterialValidationGroup* Group = FindGroupForMaterial(Groups, BaseMaterial))
662     Объявляет — FMaterialDatabaseAssetHierarchyInfo HierarchyInfo;
663     Вызывает UMaterialValidationLibrary::GetMaterialHierarchyInfo(Group, Path, HierarchyInfo)
664     Объявляет — const int32 InstanceCount = FMath::Max(0, HierarchyInfo.MaterialPaths.Num() - 1);
665     Объявляет — const bool bForceLoadObjects = false;
666     Объявляет — const int32 Before = UMaterialValidationLibrary::GetShaderCount(Group, BaseMaterial);
667     Объявляет — const int32 After = UMaterialValidationLibrary::GetModifiedShaderCount(Group, BaseMaterial, Collection.ModifiedObjects, {}, bForceLoadObjects);
668     Объявляет — const int32 ChangelistCount = Collection.ChangelistInstanceCounts.FindRef(Path);
669     Вызывает PerMaterialResults.Add(Path, {InstanceCount, ChangelistCount, After - Before})
673 Вызывает UpdateResults(Collection, PerMaterialResults, EValidationMode::Fast)
674 Возвращает FReply::Handled()
```

<a id="sym-174197"></a>

## MaterialValidation::SChangelistsTab::OnValidateSlowClicked

Plugins/Editor/MaterialValidation/Source/Private/MaterialValidationChangelistTab.cpp, строка 682 · function

```
FReply MaterialValidation::SChangelistsTab::OnValidateSlowClicked()
```

AST · строки 682–749

```
684 Если (!EnsureValidSelection())
686   Возвращает FReply::Handled()
689 Объявляет — TArray<UMaterialValidationGroup*> Groups;
690 Вызывает UMaterialValidationLibrary::GetAllGroups(Groups, /*bInSyncLoad*/true)
692 Объявляет — FScopedSlowTask SlowTask(2.f, LOCTEXT("SlowValidating", "Running slow validation..."));
693 Вызывает SlowTask.MakeDialog(/*bShowCancelButton=*/true)
695 Вызывает SlowTask.EnterProgressFrame(1.f, LOCTEXT("SlowCollecting", "Collecting material assets..."))
696 Объявляет — FValidateCollectionResult Collection;
697 Вызывает CollectFromChangelist(Groups, SelectedEntry->ChangelistState->GetFilesStates(), /*bExpandFunctions=*/false, Collection)
699 Вызывает SlowTask.EnterProgressFrame(1.f, LOCTEXT("SlowFetchHistory", "Fetching revision history..."))
700 Вызывает FMaterialValidationHelpers::FetchRevisionHistory(Collection.ModifiedObjects)
701 Вызывает FMaterialValidationHelpers::LoadDepotVersions(Collection.ModifiedObjects, Collection.ReplacementObjects, Collection.DepotPackages)
703 Если (SlowTask.ShouldCancel())
705   Перебор — for (UPackage* DepotPackage : Collection.DepotPackages)
707     Вызывает DepotPackage->MarkAsGarbage()
709   Возвращает FReply::Handled()
712 Объявляет — TMap<FSoftObjectPath, FPerMaterialResult> PerMaterialResults;
714 Объявляет — FScopedSlowTask MaterialTask(Collection.BaseMaterials.Num(), LOCTEXT("SlowShaderCount", "Computing shader counts..."));
715 Перебор — for (UMaterial* BaseMaterial : Collection.BaseMaterials)
717   Вызывает MaterialTask.EnterProgressFrame(1.f, FText::FromName(BaseMaterial->GetFName()))
718   Если (MaterialTask.ShouldCancel())
720     Перебор — for (UPackage* DepotPackage : Collection.DepotPackages)
722       Вызывает DepotPackage->MarkAsGarbage()
724     Возвращает FReply::Handled()
726   Объявляет — FSoftObjectPath const Path(BaseMaterial);
727   Если (UMaterialValidationGroup* Group = FindGroupForMaterial(Groups, BaseMaterial))
729     Объявляет — FMaterialDatabaseAssetHierarchyInfo HierarchyInfo;
730     Вызывает UMaterialValidationLibrary::GetMaterialHierarchyInfo(Group, Path, HierarchyInfo)
731     Объявляет — const int32 InstanceCount = FMath::Max(0, HierarchyInfo.MaterialPaths.Num() - 1);
732     Объявляет — const bool bForceLoadObjects = true;
733     Объявляет — const int32 Before = UMaterialValidationLibrary::GetModifiedShaderCount(Group, BaseMaterial, Collection.ModifiedObjects, Collection.ReplacementObjects, bForceLoadObjects);
734     Объявляет — const int32 After = UMaterialValidationLibrary::GetModifiedShaderCount(Group, BaseMaterial, Collection.ModifiedObjects, {}, bForceLoadObjects);
735     Объявляет — const int32 ChangelistCount = Collection.ChangelistInstanceCounts.FindRef(Path);
736     Вызывает PerMaterialResults.Add(Path, {InstanceCount, ChangelistCount, After - Before})
742 Перебор — for (UPackage* DepotPackage : Collection.DepotPackages)
744   Вызывает DepotPackage->MarkAsGarbage()
747 Вызывает UpdateResults(Collection, PerMaterialResults, EValidationMode::Slow)
748 Возвращает FReply::Handled()
```

<a id="sym-174198"></a>

## MaterialValidation::SChangelistsTab::ChangelistHasMaterialAsset

Plugins/Editor/MaterialValidation/Source/Private/MaterialValidationChangelistTab.cpp, строка 752 · function

```
bool MaterialValidation::SChangelistsTab::ChangelistHasMaterialAsset(FSourceControlChangelistStateRef const & State)
```

AST · строки 752–778

```
754 Объявляет — IAssetRegistry* Registry = IAssetRegistry::Get();
755 Перебор — for (FSourceControlStateRef const& FileState : State->GetFilesStates())
757   Объявляет — FString PackageName;
758   Если (!FPackageName::TryConvertFilenameToLongPackageName(FileState->GetFilename(), PackageName))
760     Переходит к следующей итерации — continue;
763   Объявляет — TArray<FAssetData> Assets;
764   Вызывает Registry->GetAssetsByPackageName(*PackageName, Assets)
765   Перебор — for (FAssetData const& Asset : Assets)
767     Если (Asset.IsInstanceOf(UMaterial::StaticClass()) || Asset.IsInstanceOf(UMaterialInstanceConstant::StaticClass()) || Asset.IsInstanceOf(UMaterialFunction::StaticClass()) || Asset.IsInstanceOf(UMaterialFunctionInstance::StaticClass()) || Asset.IsInstanceOf(UMaterialFunctionMaterialLayer::StaticClass()))
773       Возвращает true
777 Возвращает false
```

<a id="sym-174199"></a>

## MaterialValidation::CreateChangelistTab

Plugins/Editor/MaterialValidation/Source/Private/MaterialValidationChangelistTab.cpp, строка 798 · function

```
TSharedRef<SWidget> MaterialValidation::CreateChangelistTab()
```

Возвращает результат SNew с аргументами SChangelistsTab. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 798–801

```
800 Возвращает SNew(SChangelistsTab)
```

<a id="sym-174200"></a>

## MaterialValidation::CreateChangelistTab

Plugins/Editor/MaterialValidation/Source/Private/MaterialValidationChangelistTab.h, строка 9 · prototype

```
TSharedRef<SWidget> MaterialValidation::CreateChangelistTab()
```

[Разбор связанной реализации](symbols-0175.md#sym-174199)

Комментарий исходника

```
Creates and returns the Changelists tab widget for the MaterialValidationToolkit.
```

<a id="sym-174201"></a>

## UMaterialValidationCommandlet::UMaterialValidationCommandlet

Plugins/Editor/MaterialValidation/Source/Private/MaterialValidationCommandlet.cpp, строка 15 · function

```
UMaterialValidationCommandlet::UMaterialValidationCommandlet(const FObjectInitializer & ObjectInitializer)
```

AST · строки 15–18

```
16 Инициализирует — : Super(ObjectInitializer)
17 Пустое тело функции.
```

<a id="sym-174202"></a>

## UMaterialValidationCommandlet::InitializePackageNames

Plugins/Editor/MaterialValidation/Source/Private/MaterialValidationCommandlet.cpp, строка 20 · function

```
void UMaterialValidationCommandlet::InitializePackageNames(const TArray<FString> & Tokens,TArray<FString> & MapPathNames,bool & bExplicitPackages)
```

AST · строки 20–56

```
23 Перебор — for (FString const& Switch : Switches)
25   Объявляет — int32 Value;
26   Если (FParse::Value(*Switch, TEXT("UpdateMaterials="), Value))
28     Записывает в bUpdateMaterials значение Value != 0
29     Вызывает UE_LOGF(LogMaterialValidation, Log, "UpdateMaterials: %d.", Value)
31   Иначе
31     Если (FParse::Value(*Switch, TEXT("UpdatePermutations="), Value))
33       Записывает в bUpdateMaterialPermutations значение Value != 0
34       Вызывает UE_LOGF(LogMaterialValidation, Log, "UpdatePermutations: %d.", Value)
39 Если (!bExplicitPackages)
41   Объявляет — TArray<UMaterialValidationGroup*> Groups;
42   Вызывает UMaterialValidationLibrary::GetAllGroups(Groups, /*bInSyncLoad*/true)
44   Перебор — for (UMaterialValidationGroup* Group : Groups)
46     Если (UPackage* Package = Group->GetPackage())
48       Вызывает MapPathNames.Add(Package->GetLoadedPath().GetLocalFullPath())
50       Вызывает UE_LOGF(LogMaterialValidation, Log, "Commandlet Adding Default Package: %ls.", *MapPathNames.Last())
54   Записывает в bExplicitPackages значение true
```

<a id="sym-174203"></a>

## UMaterialValidationCommandlet::ShouldSkipPackage

Plugins/Editor/MaterialValidation/Source/Private/MaterialValidationCommandlet.cpp, строка 58 · function

```
bool UMaterialValidationCommandlet::ShouldSkipPackage(const FString & Filename)
```

AST · строки 58–89

```
60 Если (Super::ShouldSkipPackage(Filename))
62   Возвращает true
66 Объявляет — FAssetRegistryModule& AssetRegistryModule = FModuleManager::LoadModuleChecked<FAssetRegistryModule>(TEXT("AssetRegistry"));
67 Объявляет — IAssetRegistry& AssetRegistry = AssetRegistryModule.Get();
69 Объявляет — FPackagePath PackagePath = FPackagePath::FromLocalPath(Filename);
70 Объявляет — FName PackageName = PackagePath.GetPackageFName();
72 Объявляет — TArray<FAssetData> PackageAssetDatas;
73 Если (!AssetRegistry.GetAssetsByPackageName(PackageName, PackageAssetDatas, /*bIncludeOnlyOnDiskAssets*/true))
75   Возвращает true
78 Объявляет — bool bHasValidationGroupAsset = false;
79 Перебор — for (const FAssetData& AssetData : PackageAssetDatas)
81   Если (AssetData.IsValid() && AssetData.IsInstanceOf(UMaterialValidationGroup::StaticClass()))
83     Записывает в bHasValidationGroupAsset значение true
84     Выходит из ближайшего цикла или switch — break;
88 Возвращает !bHasValidationGroupAsset
```

<a id="sym-174204"></a>

## UMaterialValidationCommandlet::PerformAdditionalOperations

Plugins/Editor/MaterialValidation/Source/Private/MaterialValidationCommandlet.cpp, строка 91 · function

```
void UMaterialValidationCommandlet::PerformAdditionalOperations(UObject * Object,bool & bSavePackage)
```

AST · строки 91–119

```
93 Объявляет — UMaterialValidationGroup* Group = Cast<UMaterialValidationGroup>(Object);
94 Если (Group == nullptr)
96   Завершает вызов без значения
99 Вызывает UE_LOGF(LogMaterialValidation, Display, "Commandlet Begin '%ls'", *Group->GetName())
101 Если (bUpdateMaterials)
103   Вызывает UE_LOGF(LogMaterialValidation, Display, "Removing Invalid Materials.")
104   Вызывает UMaterialValidationLibrary::RemoveInvalidMaterialsFromGroup(Group)
106   Вызывает UE_LOGF(LogMaterialValidation, Display, "Adding Missing Materials.")
107   Вызывает UMaterialValidationLibrary::AddMissingMaterialsToGroup(Group)
110 Если (bUpdateMaterialPermutations)
112   Вызывает UE_LOGF(LogMaterialValidation, Display, "Updating Material Permutations.")
113   Вызывает UMaterialValidationLibrary::UpdateMaterialPermutationsInGroup(Group)
116 Записывает в bSavePackage значение bSavePackage || bUpdateMaterials || bUpdateMaterialPermutations
118 Вызывает UE_LOGF(LogMaterialValidation, Display, "Commandlet End '%ls'", *Group->GetName())
```

<a id="sym-174205"></a>

## UMaterialValidationCommandlet::InitializePackageNames

Plugins/Editor/MaterialValidation/Source/Private/MaterialValidationCommandlet.h, строка 15 · prototype

```
void UMaterialValidationCommandlet::InitializePackageNames(const TArray<FString> & Tokens,TArray<FString> & MapPathNames,bool & bExplicitPackages)
```

[Разбор связанной реализации](symbols-0175.md#sym-174202)

Комментарий исходника

```
~ Begin UBaseIteratePackagesCommandlet Interface
```

<a id="sym-174206"></a>

## UMaterialValidationCommandlet::ShouldSkipPackage

Plugins/Editor/MaterialValidation/Source/Private/MaterialValidationCommandlet.h, строка 16 · prototype

```
bool UMaterialValidationCommandlet::ShouldSkipPackage(const FString & Filename)
```

[Разбор связанной реализации](symbols-0175.md#sym-174203)

<a id="sym-174207"></a>

## UMaterialValidationCommandlet::PerformAdditionalOperations

Plugins/Editor/MaterialValidation/Source/Private/MaterialValidationCommandlet.h, строка 17 · prototype

```
void UMaterialValidationCommandlet::PerformAdditionalOperations(class UObject * Object,bool & bSavePackage)
```

[Разбор связанной реализации](symbols-0175.md#sym-174204)

<a id="sym-174208"></a>

## UMaterialValidationConfig::UMaterialValidationConfig

Plugins/Editor/MaterialValidation/Source/Private/MaterialValidationConfig.cpp, строка 10 · function

```
UMaterialValidationConfig::UMaterialValidationConfig(const FObjectInitializer & ObjectInitializer)
```

AST · строки 10–13

```
11 Инициализирует — : Super(ObjectInitializer)
12 Пустое тело функции.
```

<a id="sym-174209"></a>

## FDataValidationSettingsCustomization::MakeInstance

Plugins/Editor/MaterialValidation/Source/Private/MaterialValidationConfig.cpp, строка 15 · function

```
TSharedRef<IDetailCustomization> FDataValidationSettingsCustomization::MakeInstance()
```

Возвращает результат MakeShareable с аргументами new FDataValidationSettingsCustomization. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 15–18

```
17 Возвращает MakeShareable(new FDataValidationSettingsCustomization)
```

<a id="sym-174210"></a>

## FDataValidationSettingsCustomization::CustomizeDetails

Plugins/Editor/MaterialValidation/Source/Private/MaterialValidationConfig.cpp, строка 20 · function

```
void FDataValidationSettingsCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 20–32

```
24 Объявляет — IDetailCategoryBuilder& BaseCategory = DetailBuilder.EditCategory(TEXT("Data Validation"));
25 Вызывает BaseCategory.SetSortOrder(0)
26 Объявляет — IDetailCategoryBuilder& ExtendedCategory = DetailBuilder.EditCategory(TEXT("Data Validation Extensions"));
27 Вызывает ExtendedCategory.SetSortOrder(1)
29 Объявляет — UObject* Config = GetMutableDefault<UMaterialValidationConfig>();
30 Объявляет — FAddPropertyParams AddPropertyParams;
31 Вызывает ExtendedCategory.AddExternalObjects({ Config }, EPropertyLocation::Default, AddPropertyParams.HideRootObjectNode(true))
```

<a id="sym-174211"></a>

## UMaterialValidationConfig::SupportsAutoRegistration

Plugins/Editor/MaterialValidation/Source/Private/MaterialValidationConfig.h, строка 19 · function

```
bool UMaterialValidationConfig::SupportsAutoRegistration() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 19–19

```
19 Возвращает false
```

<a id="sym-174212"></a>

## FDataValidationSettingsCustomization::CustomizeDetails

Plugins/Editor/MaterialValidation/Source/Private/MaterialValidationConfig.h, строка 45 · prototype

```
void FDataValidationSettingsCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-0175.md#sym-174210)

<a id="sym-174213"></a>

## FDataValidationSettingsCustomization::MakeInstance

Plugins/Editor/MaterialValidation/Source/Private/MaterialValidationConfig.h, строка 48 · prototype

```
TSharedRef<IDetailCustomization> FDataValidationSettingsCustomization::MakeInstance()
```

[Разбор связанной реализации](symbols-0175.md#sym-174209)

<a id="sym-174214"></a>

## FMaterialValidationGroupObjectVersion::FMaterialValidationGroupObjectVersion

Plugins/Editor/MaterialValidation/Source/Private/MaterialValidationGroup.cpp, строка 33 · prototype

```
FMaterialValidationGroupObjectVersion::FMaterialValidationGroupObjectVersion()
```

Явное объявление · строки 33–33

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-174215"></a>

## FStaticPermutationProperties::FStaticPermutationProperties

Plugins/Editor/MaterialValidation/Source/Private/MaterialValidationGroup.cpp, строка 39 · function

```
FStaticPermutationProperties::FStaticPermutationProperties()
```

AST · строки 39–52

```
40 Инициализирует — : TwoSided(0) , bIsThinSurface(0) , DitheredLODTransition(0) , bCastDynamicShadowAsMasked(0) , bOutputTranslucentVelocity(0) , bHasPixelAnimation(0) , bEnableTessellation(0) , BlendMode(BLEND_Opaque) , ShadingModel(MSM_DefaultLit) , OpacityMaskClipValue(.333333f) , UsageFlags(0)
51 Пустое тело функции.
```

<a id="sym-174216"></a>

## GetTypeHash

Plugins/Editor/MaterialValidation/Source/Private/MaterialValidationGroup.cpp, строка 54 · function

```
uint32 GetTypeHash(const FStaticPermutationProperties & Arg)
```

AST · строки 54–71

```
56 Объявляет — const uint8 PackedBools = (Arg.TwoSided ? 1 << 0 : 0) | (Arg.bIsThinSurface ? 1 << 1 : 0) | (Arg.DitheredLODTransition ? 1 << 2 : 0) | (Arg.bCastDynamicShadowAsMasked ? 1 << 3 : 0) | (Arg.bOutputTranslucentVelocity ? 1 << 4 : 0) | (Arg.bHasPixelAnimation ? 1 << 5 : 0) | (Arg.bEnableTessellation ? 1 << 6 : 0);
65 Объявляет — uint32 Hash = ::GetTypeHash(PackedBools);
66 Записывает в Hash значение HashCombineFast(Hash, ::GetTypeHash(Arg.OpacityMaskClipValue))
67 Записывает в Hash значение HashCombineFast(Hash, ::GetTypeHash(Arg.BlendMode))
68 Записывает в Hash значение HashCombineFast(Hash, ::GetTypeHash(Arg.ShadingModel))
69 Записывает в Hash значение HashCombineFast(Hash, ::GetTypeHash(Arg.UsageFlags))
70 Возвращает Hash
```

<a id="sym-174217"></a>

## FStaticPermutationPropertyOverrideFlags::FStaticPermutationPropertyOverrideFlags

Plugins/Editor/MaterialValidation/Source/Private/MaterialValidationGroup.cpp, строка 73 · function

```
FStaticPermutationPropertyOverrideFlags::FStaticPermutationPropertyOverrideFlags()
```

AST · строки 73–86

```
74 Инициализирует — : bOverride_OpacityMaskClipValue(0) , bOverride_BlendMode(0) , bOverride_ShadingModel(0) , bOverride_DitheredLODTransition(0) , bOverride_CastDynamicShadowAsMasked(0) , bOverride_TwoSided(0) , bOverride_bIsThinSurface(0) , bOverride_OutputTranslucentVelocity(0) , bOverride_bHasPixelAnimation(0) , bOverride_bEnableTessellation(0) , Override_UsageFlags(0)
85 Пустое тело функции.
```

<a id="sym-174218"></a>

## UMaterialValidationGroup::Serialize

Plugins/Editor/MaterialValidation/Source/Private/MaterialValidationGroup.cpp, строка 88 · function

```
void UMaterialValidationGroup::Serialize(FArchive & Ar)
```

AST · строки 88–98

```
90 Вызывает Super::Serialize(Ar)
91 Вызывает Ar.UsingCustomVersion(FMaterialValidationGroupObjectVersion::GUID)
93 Если (Ar.IsLoading() && Ar.CustomVer(FMaterialValidationGroupObjectVersion::GUID) < FMaterialValidationGroupObjectVersion::AddedAssetData)
96   Вызывает Materials.Reset()
```

<a id="sym-174219"></a>

## ConvertPaths

Plugins/Editor/MaterialValidation/Source/Private/MaterialValidationGroup.cpp, строка 101 · function

```
void ConvertPaths(TArrayView<FDirectoryPath> Paths)
```

AST · строки 101–111

```
103 Перебор — for (FDirectoryPath& Path : Paths)
105   Объявляет — FString PackagePath;
106   Если (FPackageName::TryConvertFilenameToLongPackageName(Path.Path, PackagePath))
108     Записывает в Path.Path значение PackagePath
```

<a id="sym-174220"></a>

## UMaterialValidationGroup::PostEditChangeProperty

Plugins/Editor/MaterialValidation/Source/Private/MaterialValidationGroup.cpp, строка 113 · function

```
void UMaterialValidationGroup::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 113–128

```
115 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
117 Если (PropertyChangedEvent.Property && PropertyChangedEvent.MemberProperty)
119   Если (PropertyChangedEvent.MemberProperty->GetFName() == GET_MEMBER_NAME_CHECKED(UMaterialValidationGroup, MaterialPaths))
121     Вызывает ConvertPaths(MaterialPaths)
123   Иначе
123     Если (PropertyChangedEvent.MemberProperty->GetFName() == GET_MEMBER_NAME_CHECKED(UMaterialValidationGroup, MaterialExcludePaths))
125       Вызывает ConvertPaths(MaterialExcludePaths)
```

<a id="sym-174221"></a>

## UMaterialValidationGroup::GetMaterialPaths

Plugins/Editor/MaterialValidation/Source/Private/MaterialValidationGroup.cpp, строка 130 · function

```
void UMaterialValidationGroup::GetMaterialPaths(TArray<FSoftObjectPath> & OutMaterialPaths) const
```

AST · строки 130–137

```
132 Вызывает OutMaterialPaths.Empty(Materials.Num())
133 Перебор — for (TPair<FString, FMaterialValidationDesc> const& It : Materials)
135   Вызывает OutMaterialPaths.Add(UMaterialValidationLibrary::ResolveAssetPath(It.Key))
```

<a id="sym-174222"></a>

## UMaterialValidationGroup::UpdateMaterials

Plugins/Editor/MaterialValidation/Source/Private/MaterialValidationGroup.cpp, строка 139 · function

```
void UMaterialValidationGroup::UpdateMaterials()
```

AST · строки 139–143

```
141 Вызывает UMaterialValidationLibrary::RemoveInvalidMaterialsFromGroup(this)
142 Вызывает UMaterialValidationLibrary::AddMissingMaterialsToGroup(this)
```

<a id="sym-174223"></a>

## UMaterialValidationGroup::UpdatePermutations

Plugins/Editor/MaterialValidation/Source/Private/MaterialValidationGroup.cpp, строка 145 · function

```
void UMaterialValidationGroup::UpdatePermutations()
```

Передаёт управление UMaterialValidationLibrary::UpdateMaterialPermutationsInGroup с аргументами this. Сам вызов записан как отдельная инструкция.

AST · строки 145–148

```
147 Вызывает UMaterialValidationLibrary::UpdateMaterialPermutationsInGroup(this)
```

<a id="sym-174224"></a>

## MaterialValidation::BuildPermutationHash

Plugins/Editor/MaterialValidation/Source/Private/MaterialValidationGroup.cpp, строка 151 · function

```
uint32 MaterialValidation::BuildPermutationHash(FStaticPermutationProperties const & InStaticProperties,TConstArrayView<uint32> InStaticSwitchValues,TConstArrayView<uint32> InComponentMaskValues,uint32 InMaterialLayerHash)
```

AST · строки 151–164

```
153 Объявляет — uint32 Hash = GetTypeHash(InStaticProperties);
154 Перебор — for (uint32 Value : InStaticSwitchValues)
156   Записывает в Hash значение HashCombineFast(Hash, GetTypeHash(Value))
158 Перебор — for (uint32 Value : InComponentMaskValues)
160   Записывает в Hash значение HashCombineFast(Hash, GetTypeHash(Value))
162 Записывает в Hash значение HashCombineFast(Hash, InMaterialLayerHash)
163 Возвращает Hash
```

<a id="sym-174225"></a>

## UMaterialValidationGroup::GetMaterialPaths

Plugins/Editor/MaterialValidation/Source/Private/MaterialValidationGroup.h, строка 72 · prototype

```
void UMaterialValidationGroup::GetMaterialPaths(TArray<FSoftObjectPath> & OutMaterialPaths) const
```

[Разбор связанной реализации](symbols-0175.md#sym-174221)

Комментарий исходника

```
Get UMaterial assets resolved to FSoftObjectPaths.
```

<a id="sym-174226"></a>

## UMaterialValidationGroup::UpdateMaterials

Plugins/Editor/MaterialValidation/Source/Private/MaterialValidationGroup.h, строка 79 · prototype

```
void UMaterialValidationGroup::UpdateMaterials()
```

[Разбор связанной реализации](symbols-0175.md#sym-174222)

Комментарий исходника

```
Add all Material assets found under the material search paths.
The new material assets will have empty permutation lists.
```

<a id="sym-174227"></a>

## UMaterialValidationGroup::UpdatePermutations

Plugins/Editor/MaterialValidation/Source/Private/MaterialValidationGroup.h, строка 86 · prototype

```
void UMaterialValidationGroup::UpdatePermutations()
```

[Разбор связанной реализации](symbols-0175.md#sym-174223)

Комментарий исходника

```
Update current state of all Materials.
For each material this will traverse the material instance hierarchy and add all existing permutations to the permutation list.
```

<a id="sym-174228"></a>

## UMaterialValidationGroup::Serialize

Plugins/Editor/MaterialValidation/Source/Private/MaterialValidationGroup.h, строка 89 · prototype

```
void UMaterialValidationGroup::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0175.md#sym-174218)

<a id="sym-174229"></a>

## UMaterialValidationGroup::PostEditChangeProperty

Plugins/Editor/MaterialValidation/Source/Private/MaterialValidationGroup.h, строка 90 · prototype

```
void UMaterialValidationGroup::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0175.md#sym-174220)

<a id="sym-174230"></a>

## MaterialValidation::BuildDiffRows

Plugins/Editor/MaterialValidation/Source/Private/MaterialValidationGroupDiff.cpp, строка 67 · function

```
TArray<TSharedPtr<FMaterialDiffStats>> MaterialValidation::BuildDiffRows(UMaterialValidationGroup const & InOldGroup,UMaterialValidationGroup const & InNewGroup)
```

AST · строки 67–133

```
69 Объявляет — TArray<TSharedPtr<FMaterialDiffStats>> Rows;
71 Объявляет — TSet<FString> AllPaths;
72 Перебор — for (auto const& Pair : InOldGroup.Materials)
74   Вызывает AllPaths.Add(Pair.Key)
76 Перебор — for (auto const& Pair : InNewGroup.Materials)
78   Вызывает AllPaths.Add(Pair.Key)
81 Перебор — for (FString const& PathStr : AllPaths)
83   Объявляет — FMaterialValidationDesc const* OldDesc = InOldGroup.Materials.Find(PathStr);
84   Объявляет — FMaterialValidationDesc const* NewDesc = InNewGroup.Materials.Find(PathStr);
86   Объявляет — TSharedPtr<FMaterialDiffStats> Row = MakeShared<FMaterialDiffStats>();
87   Записывает в Row->AssetPath значение UMaterialValidationLibrary::ResolveAssetPath(PathStr)
89   Если (OldDesc == nullptr)
91     Записывает в Row->ChangeType значение EMaterialInstanceDiffType::Added
92     Записывает в Row->NewInstanceCount значение NewDesc->MaterialInstances.Num()
93     Записывает в Row->NewShaderCount значение NewDesc->NumShadersTotal
94     Записывает в Row->NewPermutationCount значение NewDesc->PermutationHashes.Num() + 1
95     Записывает в Row->ShaderDelta значение Row->NewShaderCount
96     Записывает в Row->InstanceDelta значение Row->NewInstanceCount
97     Записывает в Row->PermutationDelta значение Row->NewPermutationCount
99   Иначе
99     Если (NewDesc == nullptr)
101       Записывает в Row->ChangeType значение EMaterialInstanceDiffType::Removed
102       Записывает в Row->OldInstanceCount значение OldDesc->MaterialInstances.Num()
103       Записывает в Row->OldShaderCount значение OldDesc->NumShadersTotal
104       Записывает в Row->OldPermutationCount значение OldDesc->PermutationHashes.Num() + 1
105       Записывает в Row->ShaderDelta значение -Row->OldShaderCount
106       Записывает в Row->InstanceDelta значение -Row->OldInstanceCount
107       Записывает в Row->PermutationDelta значение -Row->OldPermutationCount
109     Иначе
111       Записывает в Row->ChangeType значение EMaterialInstanceDiffType::Modified
112       Записывает в Row->OldInstanceCount значение OldDesc->MaterialInstances.Num()
113       Записывает в Row->NewInstanceCount значение NewDesc->MaterialInstances.Num()
114       Записывает в Row->OldShaderCount значение OldDesc->NumShadersTotal
115       Записывает в Row->NewShaderCount значение NewDesc->NumShadersTotal
116       Записывает в Row->OldPermutationCount значение OldDesc->PermutationHashes.Num() + 1
117       Записывает в Row->NewPermutationCount значение NewDesc->PermutationHashes.Num() + 1
118       Записывает в Row->InstanceDelta значение Row->NewInstanceCount - Row->OldInstanceCount
119       Записывает в Row->ShaderDelta значение Row->NewShaderCount - Row->OldShaderCount
120       Записывает в Row->PermutationDelta значение Row->NewPermutationCount - Row->OldPermutationCount
123       Если (Row->InstanceDelta == 0 && Row->ShaderDelta == 0 && Row->PermutationDelta == 0)
125         Переходит к следующей итерации — continue;
129   Вызывает Rows.Add(MoveTemp(Row))
132 Возвращает Rows
```

<a id="sym-174231"></a>

## MaterialValidation::SMaterialDiffTableRow::SLATE_BEGIN_ARGS

Plugins/Editor/MaterialValidation/Source/Private/MaterialValidationGroupDiff.cpp, строка 141 · function

```
MaterialValidation::SMaterialDiffTableRow::SLATE_BEGIN_ARGS(SMaterialDiffTableRow)
```

AST · строки 141–141

```
141 Пустое тело функции.
```

<a id="sym-174232"></a>

## MaterialValidation::SMaterialDiffTableRow::SLATE_ARGUMENT

Plugins/Editor/MaterialValidation/Source/Private/MaterialValidationGroupDiff.cpp, строка 142 · function

```
MaterialValidation::SMaterialDiffTableRow::SLATE_ARGUMENT(TSharedPtr<FMaterialDiffStats>,Item)
```

Границы Ctags · строки 142–149

```
147 Записывает в RowItem значение InArgs._Item
148 Вызывает SMultiColumnTableRow<TSharedPtr<FMaterialDiffStats>>::Construct(FSuperRowType::FArguments(), InOwnerTable)
```

<a id="sym-174233"></a>

## MaterialValidation::SMaterialDiffTableRow::GenerateWidgetForColumn

Plugins/Editor/MaterialValidation/Source/Private/MaterialValidationGroupDiff.cpp, строка 151 · function

```
TSharedRef<SWidget> MaterialValidation::SMaterialDiffTableRow::GenerateWidgetForColumn(const FName & ColumnName)
```

AST · строки 151–199

```
153 Если (!RowItem.IsValid())
155   Возвращает SNew(STextBlock).Text(GUnknownText)
158 Объявляет — const bool bAdded = RowItem->ChangeType == EMaterialInstanceDiffType::Added;
159 Объявляет — const bool bHasOld = !bAdded;
160 Объявляет — const bool bRemoved = RowItem->ChangeType == EMaterialInstanceDiffType::Removed;
161 Объявляет — const bool bHasNew = !bRemoved;
164 Объявляет — auto MakeNumericCell = [](int32 InValue, bool bShow) -> TSharedRef<SWidget> { return SNew(SBox).HAlign(HAlign_Center).VAlign(VAlign_Center) [ SNew(STextBlock).Text(bShow ? FText::AsNumber(InValue) : GEmptyText) ]; };
173 Объявляет — auto MakeDeltaCell = [](int32 InDelta, bool bBothSidesExist) -> TSharedRef<SWidget> { const FText DeltaText = bBothSidesExist ? GetTextSignedInt(InDelta) : GEmptyText; const FSlateColor Color = bBothSidesExist ? GetDeltaColor(InDelta) : GetDeltaColor(0); return SNew(SBox).HAlign(HAlign_Center).VAlign(VAlign_Center) [ SNew(STextBlock).Text(DeltaText).ColorAndOpacity(Color) ]; };
183 Если (ColumnName == FMaterialDiffStats::ColumnId_AssetPath)
185   Объявляет — const FSlateColor PathColor = bAdded ? GetDeltaColor(1) : bRemoved ? GetDeltaColor(-1) : GetDeltaColor(0);
186   Возвращает MaterialValidation::GenerateAssetPathWidget(RowItem->AssetPath, PathColor)
188 Если (ColumnName == FMaterialDiffStats::ColumnId_OldInstanceCount)
188   Возвращает MakeNumericCell(RowItem->OldInstanceCount, bHasOld)
189 Если (ColumnName == FMaterialDiffStats::ColumnId_NewInstanceCount)
189   Возвращает MakeNumericCell(RowItem->NewInstanceCount, bHasNew)
190 Если (ColumnName == FMaterialDiffStats::ColumnId_InstanceDelta)
190   Возвращает MakeDeltaCell(RowItem->InstanceDelta, bHasOld && bHasNew)
191 Если (ColumnName == FMaterialDiffStats::ColumnId_OldShaderCount)
191   Возвращает MakeNumericCell(RowItem->OldShaderCount, bHasOld)
192 Если (ColumnName == FMaterialDiffStats::ColumnId_NewShaderCount)
192   Возвращает MakeNumericCell(RowItem->NewShaderCount, bHasNew)
193 Если (ColumnName == FMaterialDiffStats::ColumnId_ShaderDelta)
193   Возвращает MakeDeltaCell(RowItem->ShaderDelta, bHasOld && bHasNew)
194 Если (ColumnName == FMaterialDiffStats::ColumnId_OldPermutationCount)
194   Возвращает MakeNumericCell(RowItem->OldPermutationCount, bHasOld)
195 Если (ColumnName == FMaterialDiffStats::ColumnId_NewPermutationCount)
195   Возвращает MakeNumericCell(RowItem->NewPermutationCount, bHasNew)
196 Если (ColumnName == FMaterialDiffStats::ColumnId_PermutationDelta)
196   Возвращает MakeDeltaCell(RowItem->PermutationDelta, bHasOld && bHasNew)
198 Возвращает SNew(STextBlock).Text(GUnknownText)
```

<a id="sym-174234"></a>

## MaterialValidation::SMaterialDiffTableRow::GenerateWidgetForColumn::__anon817a63100102

Plugins/Editor/MaterialValidation/Source/Private/MaterialValidationGroupDiff.cpp, строка 165 · function

```
TSharedRef<SWidget> MaterialValidation::SMaterialDiffTableRow::GenerateWidgetForColumn::__anon817a63100102(int32 InValue, bool bShow)
```

Лямбда AST · строки 165–170

```
164 Захват лямбды — []
166 Возвращает SNew(SBox).HAlign(HAlign_Center).VAlign(VAlign_Center) [ SNew(STextBlock).Text(bShow ? FText::AsNumber(InValue) : GEmptyText) ]
```

<a id="sym-174235"></a>

## MaterialValidation::SMaterialDiffTableRow::GenerateWidgetForColumn::__anon817a63100202

Plugins/Editor/MaterialValidation/Source/Private/MaterialValidationGroupDiff.cpp, строка 174 · function

```
TSharedRef<SWidget> MaterialValidation::SMaterialDiffTableRow::GenerateWidgetForColumn::__anon817a63100202(int32 InDelta, bool bBothSidesExist)
```

Лямбда AST · строки 174–181

```
173 Захват лямбды — []
175 Объявляет — const FText DeltaText = bBothSidesExist ? GetTextSignedInt(InDelta) : GEmptyText;
176 Объявляет — const FSlateColor Color = bBothSidesExist ? GetDeltaColor(InDelta) : GetDeltaColor(0);
177 Возвращает SNew(SBox).HAlign(HAlign_Center).VAlign(VAlign_Center) [ SNew(STextBlock).Text(DeltaText).ColorAndOpacity(Color) ]
```

<a id="sym-174236"></a>

## MaterialValidation::DECLARE_DELEGATE_OneParam

Plugins/Editor/MaterialValidation/Source/Private/MaterialValidationGroupDiff.cpp, строка 203 · prototype

```
MaterialValidation::DECLARE_DELEGATE_OneParam(FOnMaterialDiffRowSelected,TSharedPtr<FMaterialDiffStats>)
```

Явное объявление · строки 203–203

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnMaterialDiffRowSelected,TSharedPtr<FMaterialDiffStats>). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-174237"></a>

## MaterialValidation::SMaterialDiffTable::SLATE_BEGIN_ARGS

Plugins/Editor/MaterialValidation/Source/Private/MaterialValidationGroupDiff.cpp, строка 230 · function

```
MaterialValidation::SMaterialDiffTable::SLATE_BEGIN_ARGS(SMaterialDiffTable)
```

AST · строки 230–230

```
230 Пустое тело функции.
```

<a id="sym-174238"></a>

## MaterialValidation::SMaterialDiffTable::SLATE_ARGUMENT

Plugins/Editor/MaterialValidation/Source/Private/MaterialValidationGroupDiff.cpp, строка 231 · function

```
MaterialValidation::SMaterialDiffTable::SLATE_ARGUMENT(TArray<TSharedPtr<FMaterialDiffStats>>,InitialRows)
```

Границы Ctags · строки 231–271

```
238 Записывает в AllRows значение InArgs._InitialRows
239 Записывает в FilteredRows значение InArgs._InitialRows
240 Записывает в OnRowSelected значение InArgs._OnRowSelected
242 Записывает в SortColumnId значение FMaterialDiffStats::ColumnId_ShaderDelta
243 Записывает в SortMode значение EColumnSortMode::Descending
244 Вызывает UpdateSort()
246 Операция — ChildSlot [ SNew(SVerticalBox) + SVerticalBox::Slot().AutoHeight().Padding(2) [ SNew(SSearchBox) .HintText(LOCTEXT("DiffSearchHint", "Filter By Asset")) .OnTextChanged(this, &SMaterialDiffTable::OnSearchTextChanged) ] + SVerticalBox::Slot().FillHeight(1.f).Padding(2) [ SAssignNew(ListView, SListView<TSharedPtr<FMaterialDiffStats>>) .HeaderRow(BuildHeaderRow()) .ListItemsSource(&FilteredRows) .OnGenerateRow_Lambda([](TSharedPtr<FMaterialDiffStats> InItem, const TSharedRef<STableViewBase>& InOwnerTable) { return SNew(SMaterialDiffTableRow, InOwnerTable).Item(InItem); }) .SelectionMode(ESelectionMode::Single) .OnSelectionChanged_Lambda([this](TSharedPtr<FMaterialDiffStats> InItem, ESelectInfo::Type) { OnRowSelected.ExecuteIfBound(InItem); }) ] ]
```

<a id="sym-174239"></a>

## MaterialValidation::SMaterialDiffTable::SLATE_ARGUMENT::__anon817a63100302

Plugins/Editor/MaterialValidation/Source/Private/MaterialValidationGroupDiff.cpp, строка 261 · function

```
MaterialValidation::SMaterialDiffTable::SLATE_ARGUMENT::__anon817a63100302(TSharedPtr<FMaterialDiffStats> InItem, const TSharedRef<STableViewBase>& InOwnerTable)
```

Лямбда AST · строки 261–263

```
260 Захват лямбды — []
262 Возвращает SNew(SMaterialDiffTableRow, InOwnerTable).Item(InItem)
```

<a id="sym-174240"></a>

## MaterialValidation::SMaterialDiffTable::SLATE_ARGUMENT::__anon817a63100402

Plugins/Editor/MaterialValidation/Source/Private/MaterialValidationGroupDiff.cpp, строка 266 · function

```
MaterialValidation::SMaterialDiffTable::SLATE_ARGUMENT::__anon817a63100402(TSharedPtr<FMaterialDiffStats> InItem, ESelectInfo::Type)
```

Лямбда AST · строки 266–268

```
265 Захват лямбды — [this]
267 Вызывает OnRowSelected.ExecuteIfBound(InItem)
```

<a id="sym-174241"></a>

## MaterialValidation::SMaterialDiffTable::BuildHeaderRow

Plugins/Editor/MaterialValidation/Source/Private/MaterialValidationGroupDiff.cpp, строка 275 · function

```
TSharedRef<SHeaderRow> MaterialValidation::SMaterialDiffTable::BuildHeaderRow()
```

AST · строки 275–310

```
277 Объявляет — auto MakeSortableCol = [this](FName InId, FText InLabel) -> SHeaderRow::FColumn::FArguments { return SHeaderRow::Column(InId) .HAlignHeader(HAlign_Center) .HAlignCell(HAlign_Center) .DefaultLabel(InLabel) .OnSort(this, &SMaterialDiffTable::OnColumnSortModeChanged) .FixedWidth(140); };
287 Возвращает SNew(SHeaderRow) + SHeaderRow::Column(FMaterialDiffStats::ColumnId_AssetPath) .HAlignHeader(HAlign_Center).HAlignCell(HAlign_Left) .DefaultLabel(LOCTEXT("DiffAssetPath", "Asset Path")) .OnSort(this, &SMaterialDiffTable::OnColumnSortModeChanged) .ManualWidth(GAssetNameColumnWidth) .ManualWidth_Lambda([this]() { return GAssetNameColumnWidth; }) .OnWidthChanged_Lambda([this](float NewWidth) { GAssetNameColumnWidth = NewWidth; }) + MakeSortableCol(FMaterialDiffStats::ColumnId_ShaderDelta, LOCTEXT("ShaderDelta", "Shaders (Delta)")) + MakeSortableCol(FMaterialDiffStats::ColumnId_InstanceDelta, LOCTEXT("InstanceDelta", "Instances (Delta)")) + MakeSortableCol(FMaterialDiffStats::ColumnId_PermutationDelta, LOCTEXT("PermDelta", "Permutations (Delta)")) + MakeSortableCol(FMaterialDiffStats::ColumnId_OldShaderCount, LOCTEXT("OldShaders", "Shaders (Old)")) + MakeSortableCol(FMaterialDiffStats::ColumnId_NewShaderCount, LOCTEXT("NewShaders", "Shaders (New)")) + MakeSortableCol(FMaterialDiffStats::ColumnId_OldInstanceCount, LOCTEXT("OldInstances", "Instances (Old)")) + MakeSortableCol(FMaterialDiffStats::ColumnId_NewInstanceCount, LOCTEXT("NewInstances", "Instances (New)")) + MakeSortableCol(FMaterialDiffStats::ColumnId_OldPermutationCount, LOCTEXT("OldPermutations", "Permutations (Old)")) + MakeSortableCol(FMaterialDiffStats::ColumnId_NewPermutationCount, LOCTEXT("NewPermutations", "Permutations (New)"))
```

<a id="sym-174242"></a>

## MaterialValidation::SMaterialDiffTable::BuildHeaderRow::__anon817a63100502

Plugins/Editor/MaterialValidation/Source/Private/MaterialValidationGroupDiff.cpp, строка 278 · function

```
SHeaderRow::FColumn::FArguments MaterialValidation::SMaterialDiffTable::BuildHeaderRow::__anon817a63100502(FName InId, FText InLabel)
```

Лямбда AST · строки 278–285

```
277 Захват лямбды — [this]
279 Возвращает SHeaderRow::Column(InId) .HAlignHeader(HAlign_Center) .HAlignCell(HAlign_Center) .DefaultLabel(InLabel) .OnSort(this, &SMaterialDiffTable::OnColumnSortModeChanged) .FixedWidth(140)
```

<a id="sym-174243"></a>

## MaterialValidation::SMaterialDiffTable::BuildHeaderRow::__anon817a63100602

Plugins/Editor/MaterialValidation/Source/Private/MaterialValidationGroupDiff.cpp, строка 294 · function

```
MaterialValidation::SMaterialDiffTable::BuildHeaderRow::__anon817a63100602()
```

Лямбда AST · строки 294–296

```
293 Захват лямбды — [this]
295 Возвращает GAssetNameColumnWidth
```

<a id="sym-174244"></a>

## MaterialValidation::SMaterialDiffTable::BuildHeaderRow::__anon817a63100702

Plugins/Editor/MaterialValidation/Source/Private/MaterialValidationGroupDiff.cpp, строка 298 · function

```
MaterialValidation::SMaterialDiffTable::BuildHeaderRow::__anon817a63100702(float NewWidth)
```

Лямбда AST · строки 298–300

```
297 Захват лямбды — [this]
299 Записывает в GAssetNameColumnWidth значение NewWidth
```

<a id="sym-174245"></a>

## MaterialValidation::SMaterialDiffTable::OnSearchTextChanged

Plugins/Editor/MaterialValidation/Source/Private/MaterialValidationGroupDiff.cpp, строка 313 · function

```
void MaterialValidation::SMaterialDiffTable::OnSearchTextChanged(const FText & InText)
```

AST · строки 313–319

```
315 Записывает в SearchText значение InText.ToString()
316 Вызывает UpdateFilter()
317 Вызывает UpdateSort()
318 Вызывает ListView->RequestListRefresh()
```

<a id="sym-174246"></a>

## MaterialValidation::SMaterialDiffTable::OnColumnSortModeChanged

Plugins/Editor/MaterialValidation/Source/Private/MaterialValidationGroupDiff.cpp, строка 322 · function

```
void MaterialValidation::SMaterialDiffTable::OnColumnSortModeChanged(const EColumnSortPriority::Type,const FName & ColumnId,const EColumnSortMode::Type InSortMode)
```

AST · строки 322–335

```
324 Если (SortColumnId != ColumnId)
326   Записывает в SortMode значение (ColumnId == FMaterialDiffStats::ColumnId_AssetPath) ? EColumnSortMode::Ascending : EColumnSortMode::Descending
327   Записывает в SortColumnId значение ColumnId
329 Иначе
331   Записывает в SortMode значение (SortMode == EColumnSortMode::Descending) ? EColumnSortMode::Ascending : EColumnSortMode::Descending
333 Вызывает UpdateSort()
334 Вызывает ListView->RequestListRefresh()
```

<a id="sym-174247"></a>

## MaterialValidation::SMaterialDiffTable::UpdateFilter

Plugins/Editor/MaterialValidation/Source/Private/MaterialValidationGroupDiff.cpp, строка 338 · function

```
void MaterialValidation::SMaterialDiffTable::UpdateFilter()
```

AST · строки 338–352

```
340 Вызывает FilteredRows.Reset()
342 Объявляет — FTextFilterExpressionEvaluator Filter(ETextFilterExpressionEvaluatorMode::BasicString);
343 Вызывает Filter.SetFilterText(FText::FromString(SearchText))
345 Перебор — for (TSharedPtr<FMaterialDiffStats> const& Row : AllRows)
347   Если (SearchText.IsEmpty() || Filter.TestTextFilter(FBasicStringFilterExpressionContext(Row->AssetPath.ToString())))
349     Вызывает FilteredRows.Add(Row)
```

<a id="sym-174248"></a>

## MaterialValidation::SMaterialDiffTable::UpdateSort

Plugins/Editor/MaterialValidation/Source/Private/MaterialValidationGroupDiff.cpp, строка 355 · function

```
void MaterialValidation::SMaterialDiffTable::UpdateSort()
```

AST · строки 355–430

```
357 Объявляет — const bool bSortModifier = (SortMode == EColumnSortMode::Descending);
359 Если (SortColumnId == FMaterialDiffStats::ColumnId_AssetPath)
361   Вызывает FilteredRows.Sort([bSortModifier](auto const& A, auto const& B) { return bSortModifier ? A->AssetPath.LexicalLess(B->AssetPath) : B->AssetPath.LexicalLess(A->AssetPath); })
366 Иначе
369   Объявляет — auto GetSortKey = [](TSharedPtr<FMaterialDiffStats> const& R, FName ColumnId) -> int32 { if (ColumnId == FMaterialDiffStats::ColumnId_ShaderDelta) { return R->ShaderDelta; } if (ColumnId == FMaterialDiffStats::ColumnId_InstanceDelta) { return R->InstanceDelta; } if (ColumnId == FMaterialDiffStats::ColumnId_PermutationDelta) { return R->PermutationDelta; } if (ColumnId == FMaterialDiffStats::ColumnId_OldShaderCount) { return R->OldShaderCount; } if (ColumnId == FMaterialDiffStats::ColumnId_NewShaderCount) { return R->NewShaderCount; } if (ColumnId == FMaterialDiffStats::ColumnId_OldInstanceCount) { return R->OldInstanceCount; } if (ColumnId == FMaterialDiffStats::ColumnId_NewInstanceCount) { return R->NewInstanceCount; } if (ColumnId == FMaterialDiffStats::ColumnId_OldPermutationCount) { return R->OldPermutationCount; } if (ColumnId == FMaterialDiffStats::ColumnId_NewPermutationCount) { return R->NewPermutationCount; } return 0; };
386   Объявляет — auto IsBlankCell = [](TSharedPtr<FMaterialDiffStats> const& R, FName ColumnId) -> bool { const bool bAdded = R->ChangeType == EMaterialInstanceDiffType::Added; const bool bRemoved = R->ChangeType == EMaterialInstanceDiffType::Removed; if (!bAdded && !bRemoved) { return false; } if (ColumnId == FMaterialDiffStats::ColumnId_ShaderDelta || ColumnId == FMaterialDiffStats::ColumnId_InstanceDelta || ColumnId == FMaterialDiffStats::ColumnId_PermutationDelta) { return true; } if (bAdded) { return ColumnId == FMaterialDiffStats::ColumnId_OldShaderCount || ColumnId == FMaterialDiffStats::ColumnId_OldInstanceCount || ColumnId == FMaterialDiffStats::ColumnId_OldPermutationCount; } return ColumnId == FMaterialDiffStats::ColumnId_NewShaderCount || ColumnId == FMaterialDiffStats::ColumnId_NewInstanceCount || ColumnId == FMaterialDiffStats::ColumnId_NewPermutationCount; };
412   Объявляет — const FName ColId = SortColumnId;
413   Вызывает FilteredRows.Sort([bSortModifier, ColId, &GetSortKey, &IsBlankCell](auto const& A, auto const& B) { const bool bABlank = IsBlankCell(A, ColId); const bool bBBlank = IsBlankCell(B, ColId); if (bABlank != bBBlank) { // Blank cells always sort after real values, regardless of sort direction. return bBBlank; } if (bABlank && bBBlank) { // Both cells are blank — use asset path as a stable secondary sort. return A->AssetPath.LexicalLess(B->AssetPath); } return bSortModifier ? GetSortKey(A, ColId) > GetSortKey(B, ColId) : GetSortKey(A, ColId) < GetSortKey(B, ColId); })
```

<a id="sym-174249"></a>

## MaterialValidation::SMaterialDiffTable::UpdateSort::__anon817a63100802

Plugins/Editor/MaterialValidation/Source/Private/MaterialValidationGroupDiff.cpp, строка 362 · function

```
MaterialValidation::SMaterialDiffTable::UpdateSort::__anon817a63100802(auto const& A, auto const& B)
```

Лямбда AST · строки 362–364

```
361 Захват лямбды — [bSortModifier]
363 Возвращает bSortModifier ? A->AssetPath.LexicalLess(B->AssetPath) : B->AssetPath.LexicalLess(A->AssetPath)
```

<a id="sym-174250"></a>

## MaterialValidation::SMaterialDiffTable::UpdateSort::__anon817a63100902

Plugins/Editor/MaterialValidation/Source/Private/MaterialValidationGroupDiff.cpp, строка 370 · function

```
int32 MaterialValidation::SMaterialDiffTable::UpdateSort::__anon817a63100902(TSharedPtr<FMaterialDiffStats> const& R, FName ColumnId)
```

Лямбда AST · строки 370–381

```
369 Захват лямбды — []
371 Если (ColumnId == FMaterialDiffStats::ColumnId_ShaderDelta)
371   Возвращает R->ShaderDelta
372 Если (ColumnId == FMaterialDiffStats::ColumnId_InstanceDelta)
372   Возвращает R->InstanceDelta
373 Если (ColumnId == FMaterialDiffStats::ColumnId_PermutationDelta)
373   Возвращает R->PermutationDelta
374 Если (ColumnId == FMaterialDiffStats::ColumnId_OldShaderCount)
374   Возвращает R->OldShaderCount
375 Если (ColumnId == FMaterialDiffStats::ColumnId_NewShaderCount)
375   Возвращает R->NewShaderCount
376 Если (ColumnId == FMaterialDiffStats::ColumnId_OldInstanceCount)
376   Возвращает R->OldInstanceCount
377 Если (ColumnId == FMaterialDiffStats::ColumnId_NewInstanceCount)
377   Возвращает R->NewInstanceCount
378 Если (ColumnId == FMaterialDiffStats::ColumnId_OldPermutationCount)
378   Возвращает R->OldPermutationCount
379 Если (ColumnId == FMaterialDiffStats::ColumnId_NewPermutationCount)
379   Возвращает R->NewPermutationCount
380 Возвращает 0
```

<a id="sym-174251"></a>

## MaterialValidation::SMaterialDiffTable::UpdateSort::__anon817a63100a02

Plugins/Editor/MaterialValidation/Source/Private/MaterialValidationGroupDiff.cpp, строка 387 · function

```
bool MaterialValidation::SMaterialDiffTable::UpdateSort::__anon817a63100a02(TSharedPtr<FMaterialDiffStats> const& R, FName ColumnId)
```

Лямбда AST · строки 387–410

```
386 Захват лямбды — []
388 Объявляет — const bool bAdded = R->ChangeType == EMaterialInstanceDiffType::Added;
389 Объявляет — const bool bRemoved = R->ChangeType == EMaterialInstanceDiffType::Removed;
391 Если (!bAdded && !bRemoved)
393   Возвращает false
395 Если (ColumnId == FMaterialDiffStats::ColumnId_ShaderDelta || ColumnId == FMaterialDiffStats::ColumnId_InstanceDelta || ColumnId == FMaterialDiffStats::ColumnId_PermutationDelta)
399   Возвращает true
401 Если (bAdded)
403   Возвращает ColumnId == FMaterialDiffStats::ColumnId_OldShaderCount || ColumnId == FMaterialDiffStats::ColumnId_OldInstanceCount || ColumnId == FMaterialDiffStats::ColumnId_OldPermutationCount
407 Возвращает ColumnId == FMaterialDiffStats::ColumnId_NewShaderCount || ColumnId == FMaterialDiffStats::ColumnId_NewInstanceCount || ColumnId == FMaterialDiffStats::ColumnId_NewPermutationCount
```

<a id="sym-174252"></a>

## MaterialValidation::SMaterialDiffTable::UpdateSort::__anon817a63100b02

Plugins/Editor/MaterialValidation/Source/Private/MaterialValidationGroupDiff.cpp, строка 414 · function

```
MaterialValidation::SMaterialDiffTable::UpdateSort::__anon817a63100b02(auto const& A, auto const& B)
```

Лямбда AST · строки 414–428

```
413 Захват лямбды — [bSortModifier, ColId, &GetSortKey, &IsBlankCell]
415 Объявляет — const bool bABlank = IsBlankCell(A, ColId);
416 Объявляет — const bool bBBlank = IsBlankCell(B, ColId);
417 Если (bABlank != bBBlank)
420   Возвращает bBBlank
422 Если (bABlank && bBBlank)
425   Возвращает A->AssetPath.LexicalLess(B->AssetPath)
427 Возвращает bSortModifier ? GetSortKey(A, ColId) > GetSortKey(B, ColId) : GetSortKey(A, ColId) < GetSortKey(B, ColId)
```

<a id="sym-174253"></a>

## MaterialValidation::SMaterialInstanceDiffTreeRow::SLATE_BEGIN_ARGS

Plugins/Editor/MaterialValidation/Source/Private/MaterialValidationGroupDiff.cpp, строка 458 · function

```
MaterialValidation::SMaterialInstanceDiffTreeRow::SLATE_BEGIN_ARGS(SMaterialInstanceDiffTreeRow)
```

AST · строки 458–458

```
458 Пустое тело функции.
```

<a id="sym-174254"></a>

## MaterialValidation::SMaterialInstanceDiffTreeRow::SLATE_ARGUMENT

Plugins/Editor/MaterialValidation/Source/Private/MaterialValidationGroupDiff.cpp, строка 459 · function

```
MaterialValidation::SMaterialInstanceDiffTreeRow::SLATE_ARGUMENT(TSharedPtr<FMaterialDiffTreeNode>,Node)
```

Границы Ctags · строки 459–467

```
465 Записывает в Node значение InArgs._Node
466 Вызывает SMultiColumnTableRow<TSharedPtr<FMaterialDiffTreeNode>>::Construct(FSuperRowType::FArguments(), InOwnerTableView)
```

<a id="sym-174255"></a>

## MaterialValidation::SMaterialInstanceDiffTreeRow::GenerateWidgetForColumn

Plugins/Editor/MaterialValidation/Source/Private/MaterialValidationGroupDiff.cpp, строка 469 · function

```
TSharedRef<SWidget> MaterialValidation::SMaterialInstanceDiffTreeRow::GenerateWidgetForColumn(const FName & InColumnName)
```

AST · строки 469–530

```
471 Если (!Node.IsValid())
473   Возвращает SNullWidget::NullWidget
478 Если (Node->bIsPropertyNode)
480   Если (InColumnName == ColProperty)
482     Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot().FillWidth(1.f).HAlign(HAlign_Center).VAlign(VAlign_Center) [ SNew(STextBlock).Text(FText::FromName(Node->PropertyDiff.PropertyName)) ]
488   Если (InColumnName == ColOldValue)
490     Возвращает SNew(SBox).HAlign(HAlign_Center).VAlign(VAlign_Center) [ SNew(STextBlock).Text(FText::FromString(Node->PropertyDiff.OldValue)) ]
495   Если (InColumnName == ColNewValue)
497     Возвращает SNew(SBox).HAlign(HAlign_Center).VAlign(VAlign_Center) [ SNew(STextBlock).Text(FText::FromString(Node->PropertyDiff.NewValue)) ]
502   Возвращает SNullWidget::NullWidget
507 Если (InColumnName == ColAssetPath)
509   Объявляет — FSlateColor NodeColor = GetDeltaColor(0);
510   Если (Node->DiffResult.DiffType == EMaterialInstanceDiffType::Added)
512     Записывает в NodeColor значение GetDeltaColor(1)
514   Иначе
514     Если (Node->DiffResult.DiffType == EMaterialInstanceDiffType::Removed)
516       Записывает в NodeColor значение GetDeltaColor(-1)
518   Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot().AutoWidth().VAlign(VAlign_Center) [ SNew(SExpanderArrow, SharedThis(this)).IndentAmount(12) ] + SHorizontalBox::Slot().FillWidth(1.f) [ MaterialValidation::GenerateAssetPathWidget(Node->DiffResult.InstancePath, NodeColor) ]
529 Возвращает SNullWidget::NullWidget
```

<a id="sym-174256"></a>

## MaterialValidation::SMaterialInstanceDiffTree::SLATE_BEGIN_ARGS

Plugins/Editor/MaterialValidation/Source/Private/MaterialValidationGroupDiff.cpp, строка 568 · function

```
MaterialValidation::SMaterialInstanceDiffTree::SLATE_BEGIN_ARGS(SMaterialInstanceDiffTree)
```

AST · строки 568–568

```
568 Пустое тело функции.
```

<a id="sym-174257"></a>

## MaterialValidation::SMaterialInstanceDiffTree::SLATE_ARGUMENT

Plugins/Editor/MaterialValidation/Source/Private/MaterialValidationGroupDiff.cpp, строка 569 · function

```
MaterialValidation::SMaterialInstanceDiffTree::SLATE_ARGUMENT(UMaterialValidationGroup const *,OldGroup)
```

Границы Ctags · строки 569–656

```
576 Записывает в OldGroup значение InArgs._OldGroup
577 Записывает в NewGroup значение InArgs._NewGroup
579 Операция — ChildSlot [ SNew(SVerticalBox) + SVerticalBox::Slot().AutoHeight().Padding(2) [ SNew(SHorizontalBox) + SHorizontalBox::Slot().FillWidth(1.f).Padding(0, 0, 4, 0) [ SNew(SSearchBox) .HintText(LOCTEXT("InstanceSearchHint", "Filter By Instance Name")) .OnTextChanged(this, &SMaterialInstanceDiffTree::OnInstanceSearchChanged) ] + SHorizontalBox::Slot().FillWidth(1.f) [ SNew(SSearchBox) .HintText(LOCTEXT("PropertySearchHint", "Filter By Property Name")) .OnTextChanged(this, &SMaterialInstanceDiffTree::OnPropertySearchChanged) ] ] + SVerticalBox::Slot().FillHeight(1.f).Padding(2) [ SAssignNew(TreeView, STreeView<TSharedPtr<FMaterialDiffTreeNode>>) .SelectionMode(ESelectionMode::None) .TreeItemsSource(&FilteredRootNodes) .OnGenerateRow(this, &SMaterialInstanceDiffTree::OnGenerateRow) .OnGetChildren_Lambda([](TSharedPtr<FMaterialDiffTreeNode> InNode, TArray<TSharedPtr<FMaterialDiffTreeNode>>& OutChildren) { OutChildren = InNode->Children; }) .HeaderRow( SNew(SHeaderRow) + SHeaderRow::Column(SMaterialInstanceDiffTreeRow::ColAssetPath) .HAlignHeader(HAlign_Center) .ManualWidth(GAssetNameColumnWidth) .ManualWidth_Lambda([this]() { return GAssetNameColumnWidth; }) .OnWidthChanged_Lambda([this](float NewWidth) { GAssetNameColumnWidth = NewWidth; }) .HeaderContent() [ SNew(SBox) .WidthOverride(TAttribute<FOptionalSize>::CreateLambda([]() -> FOptionalSize { return GAssetNameColumnWidth; })) [ SNew(SButton) .ButtonStyle(FAppStyle::Get(), "NoBorder") .HAlign(HAlign_Center) .VAlign(VAlign_Center) .ToolTipText(LOCTEXT("AssetPathHeaderTooltip", "Click to expand or collapse all rows")) .OnClicked(this, &SMaterialInstanceDiffTree::OnToggleExpandAll) [ SNew(STextBlock) .Text(LOCTEXT("ColAssetPath", "Asset Path")) ] ] ] + SHeaderRow::Column(SMaterialInstanceDiffTreeRow::ColProperty) .HAlignHeader(HAlign_Center) .HAlignCell(HAlign_Center) .DefaultLabel(LOCTEXT("ColProperty", "Property")) .FixedWidth(150.f) + SHeaderRow::Column(SMaterialInstanceDiffTreeRow::ColOldValue) .HAlignHeader(HAlign_Center) .HAlignCell(HAlign_Center) .DefaultLabel(LOCTEXT("ColOldValue", "Old Value")) .FixedWidth(90.f) + SHeaderRow::Column(SMaterialInstanceDiffTreeRow::ColNewValue) .HAlignHeader(HAlign_Center) .HAlignCell(HAlign_Center) .DefaultLabel(LOCTEXT("ColNewValue", "New Value")) .FixedWidth(90.f) ) ] ]
```

<a id="sym-174258"></a>

## MaterialValidation::SMaterialInstanceDiffTree::SLATE_ARGUMENT::__anon817a63100c02

Plugins/Editor/MaterialValidation/Source/Private/MaterialValidationGroupDiff.cpp, строка 605 · function

```
MaterialValidation::SMaterialInstanceDiffTree::SLATE_ARGUMENT::__anon817a63100c02(TSharedPtr<FMaterialDiffTreeNode> InNode, TArray<TSharedPtr<FMaterialDiffTreeNode>>& OutChildren)
```

Лямбда AST · строки 605–607

```
604 Захват лямбды — []
606 Записывает в OutChildren значение InNode->Children
```

<a id="sym-174259"></a>

## MaterialValidation::SMaterialInstanceDiffTree::SLATE_ARGUMENT::__anon817a63100d02

Plugins/Editor/MaterialValidation/Source/Private/MaterialValidationGroupDiff.cpp, строка 614 · function

```
MaterialValidation::SMaterialInstanceDiffTree::SLATE_ARGUMENT::__anon817a63100d02()
```

Лямбда AST · строки 614–616

```
613 Захват лямбды — [this]
615 Возвращает GAssetNameColumnWidth
```

<a id="sym-174260"></a>

## MaterialValidation::SMaterialInstanceDiffTree::SLATE_ARGUMENT::__anon817a63100e02

Plugins/Editor/MaterialValidation/Source/Private/MaterialValidationGroupDiff.cpp, строка 618 · function

```
MaterialValidation::SMaterialInstanceDiffTree::SLATE_ARGUMENT::__anon817a63100e02(float NewWidth)
```

Лямбда AST · строки 618–620

```
617 Захват лямбды — [this]
619 Записывает в GAssetNameColumnWidth значение NewWidth
```

<a id="sym-174261"></a>

## MaterialValidation::SMaterialInstanceDiffTree::SLATE_ARGUMENT::__anon817a63100f02

Plugins/Editor/MaterialValidation/Source/Private/MaterialValidationGroupDiff.cpp, строка 624 · function

```
FOptionalSize MaterialValidation::SMaterialInstanceDiffTree::SLATE_ARGUMENT::__anon817a63100f02()
```

Лямбда AST · строки 624–624

```
624 Захват лямбды — []
624 Возвращает GAssetNameColumnWidth
```

<a id="sym-174262"></a>

## MaterialValidation::SMaterialInstanceDiffTree::SetMaterial

Plugins/Editor/MaterialValidation/Source/Private/MaterialValidationGroupDiff.cpp, строка 659 · function

```
void MaterialValidation::SMaterialInstanceDiffTree::SetMaterial(FSoftObjectPath const & InBaseMaterialPath)
```

AST · строки 659–663

```
661 Записывает в SelectedMaterialPath значение InBaseMaterialPath
662 Вызывает RebuildFromDiff()
```

<a id="sym-174263"></a>

## MaterialValidation::SMaterialInstanceDiffTree::RebuildFromDiff

Plugins/Editor/MaterialValidation/Source/Private/MaterialValidationGroupDiff.cpp, строка 667 · function

```
void MaterialValidation::SMaterialInstanceDiffTree::RebuildFromDiff()
```

AST · строки 667–700

```
669 Вызывает AllRootNodes.Reset()
671 Если (!OldGroup.IsValid() || !NewGroup.IsValid() || SelectedMaterialPath.IsNull())
673   Вызывает ApplyFilters()
674   Завершает вызов без значения
677 Объявляет — TArray<FMaterialInstanceDiffResult> Diffs;
678 Вызывает UMaterialValidationLibrary::GetMaterialValidationDescDiff(OldGroup.Get(), NewGroup.Get(), SelectedMaterialPath, /*bAllowAssetLoad=*/true, Diffs)
680 Перебор — for (FMaterialInstanceDiffResult const& Diff : Diffs)
682   Объявляет — TSharedPtr<FMaterialDiffTreeNode> Node = MakeShared<FMaterialDiffTreeNode>();
683   Записывает в Node->DiffResult значение Diff
685   Если (Diff.DiffType == EMaterialInstanceDiffType::Modified)
687     Перебор — for (FMaterialInstancePropertyDiff const& PropDiff : Diff.PropertyDiffs)
689       Объявляет — TSharedPtr<FMaterialDiffTreeNode> Child = MakeShared<FMaterialDiffTreeNode>();
690       Записывает в Child->bIsPropertyNode значение true
691       Записывает в Child->PropertyDiff значение PropDiff
692       Вызывает Node->Children.Add(Child)
696   Вызывает AllRootNodes.Add(MoveTemp(Node))
699 Вызывает ApplyFilters()
```

<a id="sym-174264"></a>

## MaterialValidation::SMaterialInstanceDiffTree::ApplyFilters

Plugins/Editor/MaterialValidation/Source/Private/MaterialValidationGroupDiff.cpp, строка 703 · function

```
void MaterialValidation::SMaterialInstanceDiffTree::ApplyFilters()
```

AST · строки 703–754

```
705 Вызывает FilteredRootNodes.Reset()
707 Объявляет — FTextFilterExpressionEvaluator AssetFilter(ETextFilterExpressionEvaluatorMode::BasicString);
708 Вызывает AssetFilter.SetFilterText(FText::FromString(InstanceSearchText))
710 Объявляет — FTextFilterExpressionEvaluator PropertyFilter(ETextFilterExpressionEvaluatorMode::BasicString);
711 Вызывает PropertyFilter.SetFilterText(FText::FromString(PropertySearchText))
713 Перебор — for (TSharedPtr<FMaterialDiffTreeNode> const& Node : AllRootNodes)
716   Если (!InstanceSearchText.IsEmpty() && !AssetFilter.TestTextFilter(FBasicStringFilterExpressionContext(Node->DiffResult.InstancePath.ToString())))
719     Переходит к следующей итерации — continue;
725   Если (!PropertySearchText.IsEmpty())
727     Если (Node->DiffResult.DiffType != EMaterialInstanceDiffType::Modified)
729       Переходит к следующей итерации — continue;
732     Объявляет — bool bHasAnyMatch = false;
733     Перебор — for (TSharedPtr<FMaterialDiffTreeNode> const& Child : Node->Children)
735       Если (PropertyFilter.TestTextFilter(FBasicStringFilterExpressionContext(Child->PropertyDiff.PropertyName.ToString())))
737         Записывает в bHasAnyMatch значение true
738         Выходит из ближайшего цикла или switch — break;
741     Если (!bHasAnyMatch)
743       Переходит к следующей итерации — continue;
747   Вызывает FilteredRootNodes.Add(Node)
750 Если (TreeView.IsValid())
752   Вызывает TreeView->RequestTreeRefresh()
```

<a id="sym-174265"></a>

## MaterialValidation::SMaterialInstanceDiffTree::OnGenerateRow

Plugins/Editor/MaterialValidation/Source/Private/MaterialValidationGroupDiff.cpp, строка 757 · function

```
TSharedRef<ITableRow> MaterialValidation::SMaterialInstanceDiffTree::OnGenerateRow(TSharedPtr<FMaterialDiffTreeNode> InNode,const TSharedRef<STableViewBase> & InOwnerTable)
```

AST · строки 757–760

```
759 Возвращает SNew(SMaterialInstanceDiffTreeRow, InOwnerTable).Node(InNode)
```

<a id="sym-174266"></a>

## MaterialValidation::SMaterialInstanceDiffTree::OnInstanceSearchChanged

Plugins/Editor/MaterialValidation/Source/Private/MaterialValidationGroupDiff.cpp, строка 763 · function

```
void MaterialValidation::SMaterialInstanceDiffTree::OnInstanceSearchChanged(const FText & InText)
```

AST · строки 763–767

```
765 Записывает в InstanceSearchText значение InText.ToString()
766 Вызывает ApplyFilters()
```

<a id="sym-174267"></a>

## MaterialValidation::SMaterialInstanceDiffTree::OnPropertySearchChanged

Plugins/Editor/MaterialValidation/Source/Private/MaterialValidationGroupDiff.cpp, строка 770 · function

```
void MaterialValidation::SMaterialInstanceDiffTree::OnPropertySearchChanged(const FText & InText)
```

AST · строки 770–774

```
772 Записывает в PropertySearchText значение InText.ToString()
773 Вызывает ApplyFilters()
```

<a id="sym-174268"></a>

## MaterialValidation::SMaterialInstanceDiffTree::OnToggleExpandAll

Plugins/Editor/MaterialValidation/Source/Private/MaterialValidationGroupDiff.cpp, строка 777 · function

```
FReply MaterialValidation::SMaterialInstanceDiffTree::OnToggleExpandAll()
```

AST · строки 777–785

```
779 Записывает в bAllExpanded значение !bAllExpanded
780 Перебор — for (TSharedPtr<FMaterialDiffTreeNode> const& Node : AllRootNodes)
782   Вызывает TreeView->SetItemExpansion(Node, bAllExpanded)
784 Возвращает FReply::Handled()
```

<a id="sym-174269"></a>

## SMaterialValidationGroupDiff::Construct

Plugins/Editor/MaterialValidation/Source/Private/MaterialValidationGroupDiff.cpp, строка 790 · function

```
void SMaterialValidationGroupDiff::Construct(const FArguments & InArgs)
```

AST · строки 790–835

```
792 Записывает в OldGroup значение InArgs._OldGroup
793 Записывает в NewGroup значение InArgs._NewGroup
795 Объявляет — TSharedPtr<MaterialValidation::SMaterialInstanceDiffTree> InstanceTree;
797 Объявляет — TArray<TSharedPtr<MaterialValidation::FMaterialDiffStats>> DiffRows;
798 Если (OldGroup.IsValid() && NewGroup.IsValid())
800   Записывает в DiffRows значение MaterialValidation::BuildDiffRows(*OldGroup.Get(), *NewGroup.Get())
803 Вызывает SAssignNew(InstanceTree, MaterialValidation::SMaterialInstanceDiffTree) .OldGroup(OldGroup.Get()) .NewGroup(NewGroup.Get())
807 Объявляет — TWeakPtr<MaterialValidation::SMaterialInstanceDiffTree> WeakInstanceTree = InstanceTree;
809 Операция — ChildSlot [ SNew(SSplitter) .Orientation(Orient_Vertical) + SSplitter::Slot() .Value(0.6f) [ SNew(MaterialValidation::SMaterialDiffTable) .InitialRows(DiffRows) .OnRowSelected_Lambda([WeakInstanceTree](TSharedPtr<MaterialValidation::FMaterialDiffStats> InRow) { if (TSharedPtr<MaterialValidation::SMaterialInstanceDiffTree> Tree = WeakInstanceTree.Pin()) { if (InRow.IsValid()) { Tree->SetMaterial(InRow->AssetPath); } } }) ] + SSplitter::Slot() .Value(0.4f) [ InstanceTree.ToSharedRef() ] ]
```

<a id="sym-174270"></a>

## SMaterialValidationGroupDiff::Construct::__anon817a63101002

Plugins/Editor/MaterialValidation/Source/Private/MaterialValidationGroupDiff.cpp, строка 819 · function

```
SMaterialValidationGroupDiff::Construct::__anon817a63101002(TSharedPtr<MaterialValidation::FMaterialDiffStats> InRow)
```

Лямбда AST · строки 819–827

```
818 Захват лямбды — [WeakInstanceTree]
820 Если (TSharedPtr<MaterialValidation::SMaterialInstanceDiffTree> Tree = WeakInstanceTree.Pin())
822   Если (InRow.IsValid())
824     Вызывает Tree->SetMaterial(InRow->AssetPath)
```

<a id="sym-174271"></a>

## SMaterialValidationGroupDiff::CreateDiffWindow

Plugins/Editor/MaterialValidation/Source/Private/MaterialValidationGroupDiff.cpp, строка 837 · function

```
TSharedPtr<SWindow> SMaterialValidationGroupDiff::CreateDiffWindow(UMaterialValidationGroup const * InOldGroup,UMaterialValidationGroup const * InNewGroup,FRevisionInfo const & InOldRevision,FRevisionInfo const & InNewRevision)
```

AST · строки 837–879

```
839 Объявляет — auto MakeRevisionLabel = [](FRevisionInfo const& Rev) -> FString { if (!Rev.Revision.IsEmpty()) { return Rev.Revision; } if (Rev.Changelist > 0) { return FString::FromInt(Rev.Changelist); } return TEXT("Unknown"); };
852 Объявляет — const FText WindowTitle = FText::Format( LOCTEXT("DiffWindowTitle", "Material Validation Group Diff: {0} -> {1}"), FText::FromString(MakeRevisionLabel(InOldRevision)), FText::FromString(MakeRevisionLabel(InNewRevision)));
857 Объявляет — TSharedPtr<SWindow> Window = SNew(SWindow) .Title(WindowTitle) .ClientSize(FVector2f(1400.f, 900.f));
861 Вызывает Window->SetContent( SNew(SMaterialValidationGroupDiff) .OldGroup(InOldGroup) .NewGroup(InNewGroup) .OldRevision(InOldRevision) .NewRevision(InNewRevision))
868 Объявляет — const TSharedPtr<SWindow> ActiveModal = FSlateApplication::Get().GetActiveModalWindow();
869 Если (ActiveModal.IsValid())
871   Вызывает FSlateApplication::Get().AddWindowAsNativeChild(Window.ToSharedRef(), ActiveModal.ToSharedRef())
873 Иначе
875   Вызывает FSlateApplication::Get().AddWindow(Window.ToSharedRef())
878 Возвращает Window
```

<a id="sym-174272"></a>

## SMaterialValidationGroupDiff::CreateDiffWindow::__anon817a63101102

Plugins/Editor/MaterialValidation/Source/Private/MaterialValidationGroupDiff.cpp, строка 840 · function

```
FString SMaterialValidationGroupDiff::CreateDiffWindow::__anon817a63101102(FRevisionInfo const& Rev)
```

Лямбда AST · строки 840–850

```
839 Захват лямбды — []
841 Если (!Rev.Revision.IsEmpty())
843   Возвращает Rev.Revision
845 Если (Rev.Changelist > 0)
847   Возвращает FString::FromInt(Rev.Changelist)
849 Возвращает TEXT("Unknown")
```

<a id="sym-174273"></a>

## SMaterialValidationGroupDiff::SLATE_BEGIN_ARGS

Plugins/Editor/MaterialValidation/Source/Private/MaterialValidationGroupDiff.h, строка 14 · function

```
SMaterialValidationGroupDiff::SLATE_BEGIN_ARGS(SMaterialValidationGroupDiff)
```

AST · строки 14–14

```
14 Пустое тело функции.
```

<a id="sym-174274"></a>

## SMaterialValidationGroupDiff::SLATE_ARGUMENT

Plugins/Editor/MaterialValidation/Source/Private/MaterialValidationGroupDiff.h, строка 15 · prototype

```
SMaterialValidationGroupDiff::SLATE_ARGUMENT(UMaterialValidationGroup const *,OldGroup)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-174275"></a>

## SMaterialValidationGroupDiff::CreateDiffWindow

Plugins/Editor/MaterialValidation/Source/Private/MaterialValidationGroupDiff.h, строка 25 · prototype

```
TSharedPtr<SWindow> SMaterialValidationGroupDiff::CreateDiffWindow(UMaterialValidationGroup const * InOldGroup,UMaterialValidationGroup const * InNewGroup,FRevisionInfo const & InOldRevision,FRevisionInfo const & InNewRevision)
```

[Разбор связанной реализации](symbols-0175.md#sym-174271)

Комментарий исходника

```
Create and display a standalone diff window.
```

<a id="sym-174276"></a>

## MaterialValidationLibrary::BuildPermutationData

Plugins/Editor/MaterialValidation/Source/Private/MaterialValidationLibrary.cpp, строка 40 · function

```
void MaterialValidationLibrary::BuildPermutationData(UMaterial const & InBaseMaterial,FMaterialPermutationData & OutPermutationData)
```

AST · строки 40–49

```
42 Объявляет — TArray<FGuid> StaticSwitchGuids;
43 Вызывает InBaseMaterial.GetAllStaticSwitchParameterInfo(OutPermutationData.StaticSwitchParameterInfo, StaticSwitchGuids)
45 Объявляет — TArray<FGuid> ComponentMaskGuids;
46 Вызывает InBaseMaterial.GetAllStaticComponentMaskParameterInfo(OutPermutationData.ComponentMaskParameterInfo, ComponentMaskGuids)
48 Записывает в OutPermutationData.StaticPropertyLayoutHash значение HashCombine(GetTypeHash(StaticSwitchGuids), GetTypeHash(ComponentMaskGuids))
```

<a id="sym-174277"></a>

## MaterialValidationLibrary::GetStaticPermutationProperties

Plugins/Editor/MaterialValidation/Source/Private/MaterialValidationLibrary.cpp, строка 52 · function

```
FStaticPermutationProperties MaterialValidationLibrary::GetStaticPermutationProperties(UMaterialInterface const & InMaterial)
```

AST · строки 52–67

```
54 Объявляет — FStaticPermutationProperties StaticProperties;
55 Записывает в StaticProperties.OpacityMaskClipValue значение InMaterial.GetOpacityMaskClipValue()
56 Записывает в StaticProperties.BlendMode значение InMaterial.GetBlendMode()
57 Записывает в StaticProperties.ShadingModel значение InMaterial.IsShadingModelFromMaterialExpression() ? MSM_FromMaterialExpression : InMaterial.GetShadingModels().GetFirstShadingModel()
58 Записывает в StaticProperties.DitheredLODTransition значение InMaterial.IsDitheredLODTransition()
59 Записывает в StaticProperties.bCastDynamicShadowAsMasked значение InMaterial.GetCastDynamicShadowAsMasked()
60 Записывает в StaticProperties.TwoSided значение InMaterial.IsTwoSided()
61 Записывает в StaticProperties.bIsThinSurface значение InMaterial.IsThinSurface()
62 Записывает в StaticProperties.bOutputTranslucentVelocity значение InMaterial.IsTranslucencyWritingVelocity()
63 Записывает в StaticProperties.bHasPixelAnimation значение InMaterial.HasPixelAnimation()
64 Записывает в StaticProperties.bEnableTessellation значение InMaterial.IsTessellationEnabled()
65 Записывает в StaticProperties.UsageFlags значение InMaterial.GetUsageFlags()
66 Возвращает StaticProperties
```

<a id="sym-174278"></a>

## MaterialValidationLibrary::GetStaticPermutationPropertyOverrides

Plugins/Editor/MaterialValidation/Source/Private/MaterialValidationLibrary.cpp, строка 70 · function

```
FStaticPermutationProperties MaterialValidationLibrary::GetStaticPermutationPropertyOverrides(UMaterialInstance const & InMaterialInstance)
```

AST · строки 70–85

```
72 Объявляет — FStaticPermutationProperties StaticProperties;
73 Записывает в StaticProperties.OpacityMaskClipValue значение InMaterialInstance.BasePropertyOverrides.OpacityMaskClipValue
74 Записывает в StaticProperties.BlendMode значение InMaterialInstance.BasePropertyOverrides.BlendMode
75 Записывает в StaticProperties.ShadingModel значение InMaterialInstance.BasePropertyOverrides.ShadingModel
76 Записывает в StaticProperties.DitheredLODTransition значение InMaterialInstance.BasePropertyOverrides.DitheredLODTransition
77 Записывает в StaticProperties.bCastDynamicShadowAsMasked значение InMaterialInstance.BasePropertyOverrides.bCastDynamicShadowAsMasked
78 Записывает в StaticProperties.TwoSided значение InMaterialInstance.BasePropertyOverrides.TwoSided
79 Записывает в StaticProperties.bIsThinSurface значение InMaterialInstance.BasePropertyOverrides.bIsThinSurface
80 Записывает в StaticProperties.bOutputTranslucentVelocity значение InMaterialInstance.BasePropertyOverrides.bOutputTranslucentVelocity
81 Записывает в StaticProperties.bHasPixelAnimation значение InMaterialInstance.BasePropertyOverrides.bHasPixelAnimation
82 Записывает в StaticProperties.bEnableTessellation значение InMaterialInstance.BasePropertyOverrides.bEnableTessellation
83 Записывает в StaticProperties.UsageFlags значение InMaterialInstance.BasePropertyOverrides.UsageFlags
84 Возвращает StaticProperties
```

<a id="sym-174279"></a>

## MaterialValidationLibrary::GetStaticPermutationPropertyOverrideFlags

Plugins/Editor/MaterialValidation/Source/Private/MaterialValidationLibrary.cpp, строка 88 · function

```
FStaticPermutationPropertyOverrideFlags MaterialValidationLibrary::GetStaticPermutationPropertyOverrideFlags(UMaterialInstance const & InMaterialInstance)
```

AST · строки 88–103

```
90 Объявляет — FStaticPermutationPropertyOverrideFlags OverrideFlags;
91 Записывает в OverrideFlags.bOverride_OpacityMaskClipValue значение InMaterialInstance.BasePropertyOverrides.bOverride_OpacityMaskClipValue
92 Записывает в OverrideFlags.bOverride_BlendMode значение InMaterialInstance.BasePropertyOverrides.bOverride_BlendMode
93 Записывает в OverrideFlags.bOverride_ShadingModel значение InMaterialInstance.BasePropertyOverrides.bOverride_ShadingModel
94 Записывает в OverrideFlags.bOverride_DitheredLODTransition значение InMaterialInstance.BasePropertyOverrides.bOverride_DitheredLODTransition
95 Записывает в OverrideFlags.bOverride_CastDynamicShadowAsMasked значение InMaterialInstance.BasePropertyOverrides.bOverride_CastDynamicShadowAsMasked
96 Записывает в OverrideFlags.bOverride_TwoSided значение InMaterialInstance.BasePropertyOverrides.bOverride_TwoSided
97 Записывает в OverrideFlags.bOverride_bIsThinSurface значение InMaterialInstance.BasePropertyOverrides.bOverride_bIsThinSurface
98 Записывает в OverrideFlags.bOverride_OutputTranslucentVelocity значение InMaterialInstance.BasePropertyOverrides.bOverride_OutputTranslucentVelocity
99 Записывает в OverrideFlags.bOverride_bHasPixelAnimation значение InMaterialInstance.BasePropertyOverrides.bOverride_bHasPixelAnimation
100 Записывает в OverrideFlags.bOverride_bEnableTessellation значение InMaterialInstance.BasePropertyOverrides.bOverride_bEnableTessellation
101 Записывает в OverrideFlags.Override_UsageFlags значение InMaterialInstance.BasePropertyOverrides.bOverride_UsageFlags
102 Возвращает OverrideFlags
```

<a id="sym-174280"></a>

## MaterialValidationLibrary::GetStaticPropertiesAsBasePropertyOverrides

Plugins/Editor/MaterialValidation/Source/Private/MaterialValidationLibrary.cpp, строка 106 · function

```
FMaterialInstanceBasePropertyOverrides MaterialValidationLibrary::GetStaticPropertiesAsBasePropertyOverrides(FStaticPermutationProperties const & InStaticProperties)
```

AST · строки 106–132

```
108 Объявляет — FMaterialInstanceBasePropertyOverrides BaseProperties;
109 Записывает в BaseProperties.bOverride_OpacityMaskClipValue значение true
110 Записывает в BaseProperties.OpacityMaskClipValue значение InStaticProperties.OpacityMaskClipValue
111 Записывает в BaseProperties.bOverride_BlendMode значение true
112 Записывает в BaseProperties.BlendMode значение InStaticProperties.BlendMode
113 Записывает в BaseProperties.bOverride_ShadingModel значение true
114 Записывает в BaseProperties.ShadingModel значение InStaticProperties.ShadingModel
115 Записывает в BaseProperties.bOverride_DitheredLODTransition значение true
116 Записывает в BaseProperties.DitheredLODTransition значение InStaticProperties.DitheredLODTransition
117 Записывает в BaseProperties.bOverride_CastDynamicShadowAsMasked значение true
118 Записывает в BaseProperties.bCastDynamicShadowAsMasked значение InStaticProperties.bCastDynamicShadowAsMasked
119 Записывает в BaseProperties.bOverride_TwoSided значение true
120 Записывает в BaseProperties.TwoSided значение InStaticProperties.TwoSided
121 Записывает в BaseProperties.bOverride_bIsThinSurface значение true
122 Записывает в BaseProperties.bIsThinSurface значение InStaticProperties.bIsThinSurface
123 Записывает в BaseProperties.bOverride_OutputTranslucentVelocity значение true
124 Записывает в BaseProperties.bOutputTranslucentVelocity значение InStaticProperties.bOutputTranslucentVelocity
125 Записывает в BaseProperties.bOverride_bHasPixelAnimation значение true
126 Записывает в BaseProperties.bHasPixelAnimation значение InStaticProperties.bHasPixelAnimation
127 Записывает в BaseProperties.bOverride_bEnableTessellation значение true
128 Записывает в BaseProperties.bEnableTessellation значение InStaticProperties.bEnableTessellation
129 Записывает в BaseProperties.bOverride_UsageFlags значение ~0u
130 Записывает в BaseProperties.UsageFlags значение InStaticProperties.UsageFlags
131 Возвращает BaseProperties
```

<a id="sym-174281"></a>

## MaterialValidationLibrary::BuildLayerHash

Plugins/Editor/MaterialValidation/Source/Private/MaterialValidationLibrary.cpp, строка 135 · function

```
uint32 MaterialValidationLibrary::BuildLayerHash(UMaterialInterface const & InMaterial)
```

AST · строки 135–143

```
137 Объявляет — FMaterialLayersFunctions MaterialLayers;
138 Если (InMaterial.GetMaterialLayers(MaterialLayers))
140   Возвращает GetTypeHash(MaterialLayers.GetStaticPermutationString())
142 Возвращает 0
```

<a id="sym-174282"></a>

## MaterialValidationLibrary::GetAssetData

Plugins/Editor/MaterialValidation/Source/Private/MaterialValidationLibrary.cpp, строка 146 · function

```
void MaterialValidationLibrary::GetAssetData(UMaterial const & InMaterial,FMaterialPermutationData const & InPermutationData,FMaterialValidationAssetData_Material & OutAssetData)
```

AST · строки 146–203

```
151 Записывает в OutAssetData значение {}
155 Объявляет — const uint32 StaticSwitchNum = InPermutationData.StaticSwitchParameterInfo.Num();
156 Объявляет — const uint32 StaticSwitchBitArrayDwordNum = (StaticSwitchNum + 31) / 32;
157 Вызывает OutAssetData.StaticSwitchValues.SetNumZeroed(StaticSwitchBitArrayDwordNum)
158 Записывает в OutAssetData.StaticSwitchNum значение StaticSwitchNum
160 Цикл — for (uint32 Index = 0; Index < StaticSwitchNum; ++Index)
162   Объявляет — FMaterialParameterMetadata Meta;
163   Объявляет — const bool bValid = InMaterial.GetParameterValue(EMaterialParameterType::StaticSwitch, InPermutationData.StaticSwitchParameterInfo[Index], Meta);
164   Объявляет — const bool bValue = bValid && Meta.Value.AsStaticSwitch();
165   Если (bValue)
167     Объявляет — const uint32 BitArrayIndex = Index / 32;
168     Объявляет — const uint32 BitIndex = Index % 32;
169     Обновляет OutAssetData.StaticSwitchValues[BitArrayIndex] операцией |= с 1 << BitIndex
176 Объявляет — const uint32 ComponentMaskNum = InPermutationData.ComponentMaskParameterInfo.Num();
177 Объявляет — const uint32 ComponentMaskBitArrayDwordNum = ((ComponentMaskNum * 4) + 31) / 32;
178 Вызывает OutAssetData.ComponentMaskValues.SetNumZeroed(ComponentMaskBitArrayDwordNum)
179 Записывает в OutAssetData.ComponentMaskNum значение ComponentMaskNum
181 Цикл — for (uint32 Index = 0; Index < ComponentMaskNum; ++Index)
183   Объявляет — FMaterialParameterMetadata Meta;
184   Объявляет — const bool bValid = InMaterial.GetParameterValue(EMaterialParameterType::StaticComponentMask, InPermutationData.ComponentMaskParameterInfo[Index], Meta);
185   Объявляет — const FStaticComponentMaskValue Value = bValid ? Meta.Value.AsStaticComponentMask() : FStaticComponentMaskValue();
186   Объявляет — const uint32 ValueMask = (Value.R ? 1 : 0) | (Value.G ? 2 : 0) | (Value.B ? 4 : 0) | (Value.A ? 8 : 0);
188   Если (ValueMask)
190     Объявляет — const uint32 BitArrayIndex = Index / 8;
191     Объявляет — const uint32 BitIndex = (Index * 4) % 32;
192     Обновляет OutAssetData.ComponentMaskValues[BitArrayIndex] операцией |= с ValueMask << BitIndex
197 Записывает в OutAssetData.StaticProperties значение GetStaticPermutationProperties(InMaterial)
199 Записывает в OutAssetData.MaterialLayerHash значение BuildLayerHash(InMaterial)
201 Записывает в OutAssetData.StaticPropertyLayoutHash значение InPermutationData.StaticPropertyLayoutHash
202 Записывает в OutAssetData.PermutationHash значение MaterialValidation::BuildPermutationHash(OutAssetData.StaticProperties, OutAssetData.StaticSwitchValues, OutAssetData.ComponentMaskValues, OutAssetData.MaterialLayerHash)
```

<a id="sym-174283"></a>

## MaterialValidationLibrary::GetAssetData

Plugins/Editor/MaterialValidation/Source/Private/MaterialValidationLibrary.cpp, строка 206 · function

```
void MaterialValidationLibrary::GetAssetData(UMaterialInstance const & InMaterialInstance,FMaterialPermutationData const & InPermutationData,FMaterialValidationAssetData_MaterialInstance & OutAssetData)
```

AST · строки 206–294

```
211 Записывает в OutAssetData значение {}
213 Объявляет — UMaterialInterface const* ParentMaterial = InMaterialInstance.Parent;
217 Объявляет — TArray<uint32> StaticSwitchValues;
218 Объявляет — TArray<uint32> ComponentMaskValues;
222 Объявляет — const uint32 StaticSwitchNum = InPermutationData.StaticSwitchParameterInfo.Num();
223 Объявляет — const uint32 StaticSwitchBitArrayDwordNum = (StaticSwitchNum + 31) / 32;
224 Вызывает OutAssetData.StaticSwitchOverrideMask.SetNumZeroed(StaticSwitchBitArrayDwordNum)
225 Вызывает OutAssetData.StaticSwitchOverrideValues.SetNumZeroed(StaticSwitchBitArrayDwordNum)
226 Вызывает StaticSwitchValues.SetNumZeroed(StaticSwitchBitArrayDwordNum)
228 Цикл — for (uint32 Index = 0; Index < StaticSwitchNum; ++Index)
230   Объявляет — FMaterialParameterMetadata InstanceMeta;
231   Объявляет — const bool bInstanceValid = InMaterialInstance.GetParameterValue(EMaterialParameterType::StaticSwitch, InPermutationData.StaticSwitchParameterInfo[Index], InstanceMeta);
232   Объявляет — const bool Value = bInstanceValid && InstanceMeta.Value.AsStaticSwitch();
234   Объявляет — FMaterialParameterMetadata ParentMeta;
235   Объявляет — const bool bParentValid = ParentMaterial->GetParameterValue(EMaterialParameterType::StaticSwitch, InPermutationData.StaticSwitchParameterInfo[Index], ParentMeta);
236   Объявляет — const bool ParentValue = bParentValid && ParentMeta.Value.AsStaticSwitch();
238   Объявляет — const uint32 BitArrayIndex = Index / 32;
239   Объявляет — const uint32 BitIndex = Index % 32;
241   Если (Value)
243     Обновляет StaticSwitchValues[BitArrayIndex] операцией |= с Value << BitIndex
245   Если (Value != ParentValue)
247     Обновляет OutAssetData.StaticSwitchOverrideMask[BitArrayIndex] операцией |= с 1 << BitIndex
248     Обновляет OutAssetData.StaticSwitchOverrideValues[BitArrayIndex] операцией |= с Value << BitIndex
255 Объявляет — const uint32 ComponentMaskNum = InPermutationData.ComponentMaskParameterInfo.Num();
256 Объявляет — const uint32 ComponentMaskBitValueArrayDwordNum = ((ComponentMaskNum * 4) + 31) / 32;
257 Вызывает OutAssetData.ComponentMaskOverrideValues.SetNumZeroed(ComponentMaskBitValueArrayDwordNum)
258 Вызывает OutAssetData.ComponentMaskOverrideMask.SetNumZeroed(ComponentMaskBitValueArrayDwordNum)
259 Вызывает ComponentMaskValues.SetNumZeroed(ComponentMaskBitValueArrayDwordNum)
261 Цикл — for (uint32 Index = 0; Index < ComponentMaskNum; ++Index)
263   Объявляет — FMaterialParameterMetadata InstanceMeta;
264   Объявляет — const bool bInstanceValid = InMaterialInstance.GetParameterValue(EMaterialParameterType::StaticComponentMask, InPermutationData.ComponentMaskParameterInfo[Index], InstanceMeta);
265   Объявляет — const FStaticComponentMaskValue Value = bInstanceValid ? InstanceMeta.Value.AsStaticComponentMask() : FStaticComponentMaskValue();
266   Объявляет — const uint32 ValueMask = (Value.R ? 1 : 0) | (Value.G ? 2 : 0) | (Value.B ? 4 : 0) | (Value.A ? 8 : 0);
268   Объявляет — FMaterialParameterMetadata ParentMeta;
269   Объявляет — const bool bParentValid = ParentMaterial->GetParameterValue(EMaterialParameterType::StaticComponentMask, InPermutationData.ComponentMaskParameterInfo[Index], ParentMeta);
270   Объявляет — const FStaticComponentMaskValue ParentValue = bParentValid ? ParentMeta.Value.AsStaticComponentMask() : FStaticComponentMaskValue();
272   Объявляет — const uint32 BitArrayIndex = Index / 8;
273   Объявляет — const uint32 BitIndex = (Index * 4) % 32;
275   Если (ValueMask)
277     Обновляет ComponentMaskValues[BitArrayIndex] операцией |= с ValueMask << BitIndex
279   Если (Value != ParentValue)
281     Обновляет OutAssetData.ComponentMaskOverrideMask[BitArrayIndex] операцией |= с 0xf << BitIndex
282     Обновляет OutAssetData.ComponentMaskOverrideValues[BitArrayIndex] операцией |= с ValueMask << BitIndex
287 Объявляет — FStaticPermutationProperties StaticProperties = GetStaticPermutationProperties(InMaterialInstance);
288 Записывает в OutAssetData.StaticProperties значение GetStaticPermutationPropertyOverrides(InMaterialInstance)
289 Записывает в OutAssetData.StaticPropertyOverrideFlags значение GetStaticPermutationPropertyOverrideFlags(InMaterialInstance)
291 Записывает в OutAssetData.MaterialLayerHash значение BuildLayerHash(InMaterialInstance)
293 Записывает в OutAssetData.PermutationHash значение MaterialValidation::BuildPermutationHash(StaticProperties, StaticSwitchValues, ComponentMaskValues, OutAssetData.MaterialLayerHash)
```

<a id="sym-174284"></a>

## MaterialValidationLibrary::BuildPermutationHash

Plugins/Editor/MaterialValidation/Source/Private/MaterialValidationLibrary.cpp, строка 297 · function

```
uint32 MaterialValidationLibrary::BuildPermutationHash(UMaterialInstanceConstant const & InMaterialInstance,UMaterial const & InBaseMaterial)
```

AST · строки 297–306

```
299 Объявляет — FMaterialPermutationData PermutationData;
300 Вызывает BuildPermutationData(InBaseMaterial, PermutationData)
302 Объявляет — FMaterialValidationAssetData_MaterialInstance InstanceAssetData;
303 Вызывает GetAssetData(InMaterialInstance, PermutationData, InstanceAssetData)
305 Возвращает InstanceAssetData.PermutationHash
```

<a id="sym-174285"></a>

## MaterialValidationLibrary::ApplyBitMaskOverrides

Plugins/Editor/MaterialValidation/Source/Private/MaterialValidationLibrary.cpp, строка 309 · function

```
void MaterialValidationLibrary::ApplyBitMaskOverrides(TConstArrayView<uint32> InParentValues,TConstArrayView<uint32> InChildOverridesMasks,TConstArrayView<uint32> InChildOverrideValues,TArray<uint32> & OutValues,TArray<uint32> & OutModified)
```

AST · строки 309–321

```
311 Объявляет — const int32 NumDwords = InParentValues.Num();
312 Вызывает check(NumDwords == InChildOverridesMasks.Num() && NumDwords == InChildOverrideValues.Num())
313 Вызывает OutValues.SetNumUninitialized(NumDwords)
314 Вызывает OutModified.SetNumUninitialized(NumDwords)
316 Цикл — for (int32 Index = 0; Index < NumDwords; ++Index)
318   Записывает в OutValues[Index] значение (InParentValues[Index] & ~InChildOverridesMasks[Index]) | (InChildOverridesMasks[Index] & InChildOverrideValues[Index])
319   Записывает в OutModified[Index] значение OutValues[Index] ^ InParentValues[Index]
```

<a id="sym-174286"></a>

## MaterialValidationLibrary::ApplyBasePropertyOverrides

Plugins/Editor/MaterialValidation/Source/Private/MaterialValidationLibrary.cpp, строка 324 · function

```
void MaterialValidationLibrary::ApplyBasePropertyOverrides(FStaticPermutationProperties const & InParentProperties,FStaticPermutationPropertyOverrideFlags const & InChildOverrideFlags,FStaticPermutationProperties const & InChildOverrideProperties,FStaticPermutationProperties & OutProperties,FStaticPermutationPropertyOverrideFlags & OutPropertiesModified)
```

AST · строки 324–356

```
331 Записывает в OutProperties.TwoSided значение InChildOverrideFlags.bOverride_TwoSided ? InChildOverrideProperties.TwoSided : InParentProperties.TwoSided
332 Записывает в OutProperties.bIsThinSurface значение InChildOverrideFlags.bOverride_bIsThinSurface ? InChildOverrideProperties.bIsThinSurface : InParentProperties.bIsThinSurface
333 Записывает в OutProperties.DitheredLODTransition значение InChildOverrideFlags.bOverride_DitheredLODTransition ? InChildOverrideProperties.DitheredLODTransition : InParentProperties.DitheredLODTransition
334 Записывает в OutProperties.bCastDynamicShadowAsMasked значение InChildOverrideFlags.bOverride_CastDynamicShadowAsMasked ? InChildOverrideProperties.bCastDynamicShadowAsMasked : InParentProperties.bCastDynamicShadowAsMasked
335 Записывает в OutProperties.bOutputTranslucentVelocity значение InChildOverrideFlags.bOverride_OutputTranslucentVelocity ? InChildOverrideProperties.bOutputTranslucentVelocity : InParentProperties.bOutputTranslucentVelocity
336 Записывает в OutProperties.bHasPixelAnimation значение InChildOverrideFlags.bOverride_bHasPixelAnimation ? InChildOverrideProperties.bHasPixelAnimation : InParentProperties.bHasPixelAnimation
337 Записывает в OutProperties.bEnableTessellation значение InChildOverrideFlags.bOverride_bEnableTessellation ? InChildOverrideProperties.bEnableTessellation : InParentProperties.bEnableTessellation
338 Записывает в OutProperties.BlendMode значение InChildOverrideFlags.bOverride_BlendMode ? InChildOverrideProperties.BlendMode : InParentProperties.BlendMode
340 Записывает в OutProperties.ShadingModel значение InChildOverrideFlags.bOverride_ShadingModel && InChildOverrideProperties.ShadingModel != MSM_FromMaterialExpression ? InChildOverrideProperties.ShadingModel : InParentProperties.ShadingModel
341 Записывает в OutProperties.OpacityMaskClipValue значение InChildOverrideFlags.bOverride_OpacityMaskClipValue ? InChildOverrideProperties.OpacityMaskClipValue : InParentProperties.OpacityMaskClipValue
342 Записывает в OutProperties.UsageFlags значение (InParentProperties.UsageFlags & ~InChildOverrideFlags.Override_UsageFlags) | (InChildOverrideFlags.Override_UsageFlags & InChildOverrideProperties.UsageFlags)
345 Записывает в OutPropertiesModified.bOverride_OpacityMaskClipValue значение OutProperties.OpacityMaskClipValue != InParentProperties.OpacityMaskClipValue
346 Записывает в OutPropertiesModified.bOverride_BlendMode значение OutProperties.BlendMode != InParentProperties.BlendMode
347 Записывает в OutPropertiesModified.bOverride_ShadingModel значение OutProperties.ShadingModel != InParentProperties.ShadingModel
348 Записывает в OutPropertiesModified.bOverride_DitheredLODTransition значение OutProperties.DitheredLODTransition != InParentProperties.DitheredLODTransition
349 Записывает в OutPropertiesModified.bOverride_CastDynamicShadowAsMasked значение OutProperties.bCastDynamicShadowAsMasked != InParentProperties.bCastDynamicShadowAsMasked
350 Записывает в OutPropertiesModified.bOverride_TwoSided значение OutProperties.TwoSided != InParentProperties.TwoSided
351 Записывает в OutPropertiesModified.bOverride_bIsThinSurface значение OutProperties.bIsThinSurface != InParentProperties.bIsThinSurface
352 Записывает в OutPropertiesModified.bOverride_OutputTranslucentVelocity значение OutProperties.bOutputTranslucentVelocity != InParentProperties.bOutputTranslucentVelocity
353 Записывает в OutPropertiesModified.bOverride_bHasPixelAnimation значение OutProperties.bHasPixelAnimation != InParentProperties.bHasPixelAnimation
354 Записывает в OutPropertiesModified.bOverride_bEnableTessellation значение OutProperties.bEnableTessellation != InParentProperties.bEnableTessellation
355 Записывает в OutPropertiesModified.Override_UsageFlags значение OutProperties.UsageFlags ^ InParentProperties.UsageFlags
```

<a id="sym-174287"></a>

## MaterialValidationLibrary::GetSearchPaths

Plugins/Editor/MaterialValidation/Source/Private/MaterialValidationLibrary.cpp, строка 359 · function

```
void MaterialValidationLibrary::GetSearchPaths(UMaterialValidationGroup const & InGroup,TArray<FString> & OutPaths,TArray<FString> & OutExcludePaths)
```

AST · строки 359–393

```
361 Перебор — for (FDirectoryPath Path : InGroup.MaterialPaths)
363   Вызывает OutPaths.Add(Path.Path)
366 Перебор — for (FDirectoryPath Path : InGroup.MaterialExcludePaths)
368   Вызывает OutExcludePaths.Add(Path.Path)
371 Если (InGroup.bAddProjectPath)
373   Вызывает OutPaths.Add(TEXT("/Game/"))
376   Вызывает OutExcludePaths.Add(TEXT("/Game/Developers/"))
379 Если (InGroup.bAddProjectPluginPaths)
381   Объявляет — IPluginManager& PluginManager = IPluginManager::Get();
382   Объявляет — TArray<TSharedRef<IPlugin>> Plugins = PluginManager.GetDiscoveredPlugins();
383   Перебор — for (TSharedRef<IPlugin> const& Plugin : Plugins)
385     Если (Plugin->GetLoadedFrom() == EPluginLoadedFrom::Project && Plugin->CanContainContent())
387       Объявляет — TStringBuilder<128> Builder;
388       Вызывает Builder.AppendChar(TEXT('/')).Append(Plugin->GetName()).AppendChar(TEXT('/'))
389       Вызывает OutPaths.Add(*Builder)
```

<a id="sym-174288"></a>

## MaterialValidationLibrary::IsPackageInPaths

Plugins/Editor/MaterialValidation/Source/Private/MaterialValidationLibrary.cpp, строка 396 · function

```
bool MaterialValidationLibrary::IsPackageInPaths(FString const & PackagePath,TConstArrayView<FString> InPaths)
```

AST · строки 396–406

```
398 Перебор — for (FString const& Path : InPaths)
400   Если (PackagePath.StartsWith(Path))
402     Возвращает true
405 Возвращает false
```

<a id="sym-174289"></a>

## MaterialValidationLibrary::GetAssetsFromSearchPaths

Plugins/Editor/MaterialValidation/Source/Private/MaterialValidationLibrary.cpp, строка 409 · function

```
void MaterialValidationLibrary::GetAssetsFromSearchPaths(UClass * InClass,TConstArrayView<FString> InSearchPaths,TConstArrayView<FString> InExcludePaths,TArray<FAssetData> & OutAssetDatas)
```

AST · строки 409–445

```
411 Объявляет — FAssetRegistryModule& AssetRegistryModule = FModuleManager::LoadModuleChecked<FAssetRegistryModule>("AssetRegistry");
413 Перебор — for (FString const& SearchPath : InSearchPaths)
415   Объявляет — FARFilter Filter;
416   Вызывает Filter.PackagePaths.Add(*SearchPath)
417   Вызывает Filter.ClassPaths.Add(InClass->GetClassPathName())
418   Записывает в Filter.bRecursivePaths значение true
420   Объявляет — const int32 BaseAddedIndex = OutAssetDatas.Num();
421   Вызывает AssetRegistryModule.Get().GetAssets(Filter, OutAssetDatas)
424   Объявляет — TArray<FString> RelevantExcludePaths;
425   Перебор — for (FString const& ExcludePath : InExcludePaths)
427     Если (ExcludePath.StartsWith(SearchPath))
429       Вызывает RelevantExcludePaths.Add(ExcludePath)
432   Если (RelevantExcludePaths.Num() > 0)
434     Цикл — for (int32 Index = OutAssetDatas.Num() - 1; Index >= BaseAddedIndex; --Index)
436       Объявляет — FAssetData const& AssetData = OutAssetDatas[Index];
437       Объявляет — FString PackagePath = AssetData.PackagePath.ToString();
438       Если (IsPackageInPaths(PackagePath, RelevantExcludePaths))
440         Вызывает OutAssetDatas.RemoveAtSwap(Index, 1, EAllowShrinking::No)
```

<a id="sym-174290"></a>

## MaterialValidationLibrary::ConvertStringPathToSoftObjectPath

Plugins/Editor/MaterialValidation/Source/Private/MaterialValidationLibrary.cpp, строка 448 · function

```
FSoftObjectPath MaterialValidationLibrary::ConvertStringPathToSoftObjectPath(FString const & InAssetPath)
```

AST · строки 448–479

```
450 Объявляет — FSoftObjectPath CurrentPath(InAssetPath);
452 Объявляет — FAssetRegistryModule& AssetRegistryModule = FModuleManager::LoadModuleChecked<FAssetRegistryModule>("AssetRegistry");
453 Объявляет — IAssetRegistry& AssetRegistry = AssetRegistryModule.Get();
455 Объявляет — const int32 MaxRedirects = 10;
456 Цикл — for (int32 RedirectDepth = 0; RedirectDepth < MaxRedirects; ++RedirectDepth)
458   Объявляет — FAssetData AssetData = AssetRegistry.GetAssetByObjectPath(CurrentPath);
459   Если (!AssetData.IsValid())
461     Выходит из ближайшего цикла или switch — break;
464   Если (!AssetData.IsRedirector())
466     Выходит из ближайшего цикла или switch — break;
469   Объявляет — FString RedirectedPath;
470   Если (!AssetData.GetTagValue("DestinationObject", RedirectedPath))
472     Выходит из ближайшего цикла или switch — break;
475   Записывает в CurrentPath значение FSoftObjectPath(RedirectedPath)
478 Возвращает CurrentPath
```

<a id="sym-174291"></a>

## MaterialValidationLibrary::FindMaterialDescFromSoftObjectPath

Plugins/Editor/MaterialValidation/Source/Private/MaterialValidationLibrary.cpp, строка 482 · function

```
FMaterialValidationDesc const * MaterialValidationLibrary::FindMaterialDescFromSoftObjectPath(UMaterialValidationGroup const & InGroup,FSoftObjectPath const & InSoftObjectPath)
```

AST · строки 482–501

```
485 Объявляет — FString ConvertedString = InSoftObjectPath.ToString();
486 Если (FMaterialValidationDesc const* MaterialDesc = InGroup.Materials.Find(ConvertedString))
488   Возвращает MaterialDesc
492 Перебор — for (TPair<FString, FMaterialValidationDesc> const& It : InGroup.Materials)
494   Если (MaterialValidationLibrary::ConvertStringPathToSoftObjectPath(It.Key) == InSoftObjectPath)
496     Возвращает & It.Value
500 Возвращает nullptr
```

<a id="sym-174292"></a>

## MaterialValidationLibrary::FindMaterialInstanceIndexFromSoftObjectPath

Plugins/Editor/MaterialValidation/Source/Private/MaterialValidationLibrary.cpp, строка 503 · function

```
bool MaterialValidationLibrary::FindMaterialInstanceIndexFromSoftObjectPath(FMaterialValidationDesc const & InMaterialDesc,FSoftObjectPath const & InSoftObjectPath,int32 & OutIndex)
```

AST · строки 503–524

```
506 Объявляет — FString ConvertedString = InSoftObjectPath.ToString();
507 Если (int32 const* IndexPtr = InMaterialDesc.MaterialInstances.Find(ConvertedString))
509   Записывает в OutIndex значение *IndexPtr
510   Возвращает true
514 Перебор — for (TPair<FString, int32> const& It : InMaterialDesc.MaterialInstances)
516   Если (MaterialValidationLibrary::ConvertStringPathToSoftObjectPath(It.Key) == InSoftObjectPath)
518     Записывает в OutIndex значение It.Value
519     Возвращает true
523 Возвращает false
```

<a id="sym-174293"></a>

## MaterialValidationLibrary::AddPackagePathExtension

Plugins/Editor/MaterialValidation/Source/Private/MaterialValidationLibrary.cpp, строка 530 · function

```
FString MaterialValidationLibrary::AddPackagePathExtension(FName InPackagePath)
```

AST · строки 530–553

```
532 Объявляет — FString PackagePath = InPackagePath.ToString();
534 Объявляет — int32 LastSlashIndex;
535 Если (!PackagePath.FindLastChar('/', LastSlashIndex))
537   Записывает в LastSlashIndex значение -1
540 Объявляет — int32 LastPeriodIndex;
541 Если (PackagePath.FindLastChar('.', LastPeriodIndex) && LastPeriodIndex > LastSlashIndex)
543   Возвращает PackagePath
546 Объявляет — FString AssetName = PackagePath.Mid(LastSlashIndex + 1);
547 Если (AssetName.IsEmpty())
549   Возвращает PackagePath
552 Возвращает FString::Printf(TEXT("%s.%s"), *PackagePath, *AssetName)
```

<a id="sym-174294"></a>

## MaterialValidationLibrary::GetMaterialInstanceHierarchy

Plugins/Editor/MaterialValidation/Source/Private/MaterialValidationLibrary.cpp, строка 559 · function

```
void MaterialValidationLibrary::GetMaterialInstanceHierarchy(UMaterial const & InMaterial,TConstArrayView<FString> InExcludePaths,TArray<FName> & OutPackageNames,TArray<int32> & OutHierarchyDepths)
```

AST · строки 559–640

```
561 Объявляет — FAssetRegistryModule& AssetRegistryModule = FModuleManager::LoadModuleChecked<FAssetRegistryModule>("AssetRegistry");
562 Объявляет — IAssetRegistry& AssetRegistry = AssetRegistryModule.Get();
564 Объявляет — const FAssetData MaterialAssetData = AssetRegistry.GetAssetByObjectPath(InMaterial.GetPathName());
565 Если (!MaterialAssetData.IsValid())
567   Завершает вызов без значения
571 Объявляет — TArray<FName> NameStack;
572 Вызывает NameStack.Push(MaterialAssetData.PackageName)
574 Объявляет — TArray<int32> DepthStack;
575 Вызывает DepthStack.Push(0)
577 Объявляет — TArray<bool> RedirectorStack;
578 Вызывает RedirectorStack.Push(false)
580 Объявляет — TArray<FName> DiscardedPackageNames;
582 Цикл с условием — while (!NameStack.IsEmpty())
585   Объявляет — const FName ParentPackageName = NameStack.Pop(EAllowShrinking::No);
586   Объявляет — const int32 ParentPackageDepth = DepthStack.Pop(EAllowShrinking::No);
587   Объявляет — const bool bParentIsRedirector = RedirectorStack.Pop(EAllowShrinking::No);
589   Если (bParentIsRedirector)
591     Вызывает DiscardedPackageNames.Add(ParentPackageName)
593   Иначе
595     Вызывает OutPackageNames.Add(ParentPackageName)
596     Вызывает OutHierarchyDepths.Add(ParentPackageDepth)
600   Объявляет — TArray<FName> ChildPackageNames;
601   Вызывает AssetRegistry.GetReferencers(ParentPackageName, ChildPackageNames)
603   Перебор — for (const FName& PackageName : ChildPackageNames)
605     Если (OutPackageNames.Contains(PackageName) || NameStack.Contains(PackageName) || DiscardedPackageNames.Contains(PackageName) || IsPackageInPaths(PackageName.ToString(), InExcludePaths))
607       Переходит к следующей итерации — continue;
610     Объявляет — TArray<FAssetData> AssetDatas;
611     Вызывает AssetRegistry.GetAssetsByPackageName(PackageName, AssetDatas, true)
613     Перебор — for (FAssetData const& AssetData : AssetDatas)
615       Если (!AssetData.IsValid())
617         Переходит к следующей итерации — continue;
620       Если (AssetData.IsRedirector())
622         Вызывает NameStack.Push(PackageName)
623         Вызывает DepthStack.Push(ParentPackageDepth)
624         Вызывает RedirectorStack.Push(true)
625         Выходит из ближайшего цикла или switch — break;
628       Если (AssetData.IsInstanceOf(UMaterialInstanceConstant::StaticClass()))
630         Вызывает NameStack.Push(PackageName)
631         Вызывает DepthStack.Push(ParentPackageDepth + 1)
632         Вызывает RedirectorStack.Push(false)
633         Выходит из ближайшего цикла или switch — break;
639 Вызывает UE_LOGF(LogMaterialValidation, Display, "Found %d material instances for %ls.", OutPackageNames.Num() - 1, *InMaterial.GetName())
```

<a id="sym-174295"></a>

## MaterialValidationLibrary::LoadMaterialInstances

Plugins/Editor/MaterialValidation/Source/Private/MaterialValidationLibrary.cpp, строка 647 · function

```
void MaterialValidationLibrary::LoadMaterialInstances(UMaterial const & InMaterial,TConstArrayView<FName> InPackageNames,TArray<UMaterialInstanceConstant * > & OutMaterialInstances)
```

AST · строки 647–683

```
649 Объявляет — FAssetRegistryModule& AssetRegistryModule = FModuleManager::LoadModuleChecked<FAssetRegistryModule>("AssetRegistry");
650 Объявляет — IAssetRegistry& AssetRegistry = AssetRegistryModule.Get();
652 Объявляет — FScopedSlowTask SlowTask(static_cast<float>(InPackageNames.Num()), LOCTEXT("LoadingMaterialInstances", "Loading Material Instances..."));
654 Вызывает OutMaterialInstances.SetNumZeroed(InPackageNames.Num())
656 Цикл — for (int32 PackageIndex = 0; PackageIndex < InPackageNames.Num(); ++PackageIndex)
658   Вызывает SlowTask.EnterProgressFrame()
661   Объявляет — TArray<FAssetData> AssetDatas;
662   Вызывает AssetRegistry.GetAssetsByPackageName(InPackageNames[PackageIndex], AssetDatas, true)
663   Перебор — for (FAssetData const& AssetData : AssetDatas)
665     Если (!AssetData.IsValid())
667       Переходит к следующей итерации — continue;
669     Если (!AssetData.IsInstanceOf(UMaterialInstanceConstant::StaticClass()))
671       Переходит к следующей итерации — continue;
673     Если (UMaterialInstanceConstant* MaterialInstance = Cast<UMaterialInstanceConstant>(AssetData.GetAsset()))
675       Если (MaterialInstance->GetMaterial() == &InMaterial)
677         Записывает в OutMaterialInstances[PackageIndex] значение MaterialInstance
678         Выходит из ближайшего цикла или switch — break;
```

<a id="sym-174296"></a>

## MaterialValidationLibrary::GetNumShaderTypes

Plugins/Editor/MaterialValidation/Source/Private/MaterialValidationLibrary.cpp, строка 689 · function

```
int32 MaterialValidationLibrary::GetNumShaderTypes(UMaterialInterface const & InMaterial)
```

AST · строки 689–693

```
692 Возвращает UMaterialEditingLibrary::GetNumShaderTypes(const_cast<UMaterialInterface*>(&InMaterial))
```

<a id="sym-174297"></a>

## MaterialValidationLibrary::UpdateValidMaterialInstances

Plugins/Editor/MaterialValidation/Source/Private/MaterialValidationLibrary.cpp, строка 700 · function

```
void MaterialValidationLibrary::UpdateValidMaterialInstances(UMaterial const & InMaterial,TConstArrayView<FString> InExcludePaths,FMaterialValidationDesc & OutMaterialDesc)
```

AST · строки 700–773

```
702 Записывает в OutMaterialDesc значение {}
705 Записывает в OutMaterialDesc.NumShadersBase значение GetNumShaderTypes(InMaterial)
706 Записывает в OutMaterialDesc.NumShadersTotal значение OutMaterialDesc.NumShadersBase
710 Объявляет — TArray<FName> PackageNames;
711 Объявляет — TArray<int32> HierarchyDepths;
712 Вызывает GetMaterialInstanceHierarchy(InMaterial, InExcludePaths, PackageNames, HierarchyDepths)
714 Если (PackageNames.Num() <= 1)
716   Завершает вызов без значения
720 Объявляет — TArray<UMaterialInstanceConstant*> MaterialInstances;
721 Вызывает LoadMaterialInstances(InMaterial, PackageNames, MaterialInstances)
724 Объявляет — FMaterialPermutationData PermutationData;
725 Вызывает BuildPermutationData(InMaterial, PermutationData)
726 Вызывает GetAssetData(InMaterial, PermutationData, OutMaterialDesc.AssetData)
730 Объявляет — TArray<uint32> PermutationHashStack;
731 Вызывает PermutationHashStack.Push(OutMaterialDesc.AssetData.PermutationHash)
733 Цикл — for (int32 Index = 1; Index < MaterialInstances.Num(); ++Index)
735   Объявляет — const int32 CurrentDepth = HierarchyDepths[Index];
736   Вызывает PermutationHashStack.SetNumZeroed(CurrentDepth + 1)
738   Объявляет — UMaterialInstance const* MaterialInstance = MaterialInstances[Index];
739   Если (MaterialInstance == nullptr)
741     Переходит к следующей итерации — continue;
745   Объявляет — const FSoftObjectPath SoftPackagePath(MaterialInstance);
746   Объявляет — const FString PackagePath = SoftPackagePath.ToString();
748   Объявляет — int32& AssetDataIndex = OutMaterialDesc.MaterialInstances.FindOrAdd(PackagePath);
749   Записывает в AssetDataIndex значение INDEX_NONE
752   Объявляет — FMaterialValidationAssetData_MaterialInstance MaterialInstanceAssetData;
753   Вызывает GetAssetData(*MaterialInstance, PermutationData, MaterialInstanceAssetData)
754   Объявляет — const uint32 Hash = MaterialInstanceAssetData.PermutationHash;
758   Если (Hash != PermutationHashStack[CurrentDepth - 1])
760     Записывает в AssetDataIndex значение OutMaterialDesc.MaterialInstanceAssetDatas.Add(MaterialInstanceAssetData)
764   Если (Hash != OutMaterialDesc.AssetData.PermutationHash && !OutMaterialDesc.PermutationHashes.Contains(Hash))
766     Вызывает UE_LOGF(LogMaterialValidation, Log, "Add material instance '%ls' to permutaton list.", *PackagePath)
767     Вызывает OutMaterialDesc.PermutationHashes.Add(Hash)
768     Обновляет OutMaterialDesc.NumShadersTotal операцией += с GetNumShaderTypes(*MaterialInstance)
771   Записывает в PermutationHashStack[CurrentDepth] значение Hash
```

<a id="sym-174298"></a>

## MaterialValidationLibrary::GetMaterialInstanceAssetData

Plugins/Editor/MaterialValidation/Source/Private/MaterialValidationLibrary.cpp, строка 782 · function

```
bool MaterialValidationLibrary::GetMaterialInstanceAssetData(FString const & InPackagePath,UMaterialInstanceConstant const * InMaterialInstance,FMaterialValidationDesc const * InMaterialDesc,FMaterialPermutationData const & InMaterialPermutationData,FMaterialValidationAssetData_MaterialInstance & OutAssetData)
```

AST · строки 782–822

```
790 Если (InMaterialInstance != nullptr)
792   Вызывает GetAssetData(*InMaterialInstance, InMaterialPermutationData, OutAssetData)
793   Возвращает true
797 Если (InMaterialDesc != nullptr)
799   Объявляет — int32 AssetDataIndex = INDEX_NONE;
800   Если (MaterialValidationLibrary::FindMaterialInstanceIndexFromSoftObjectPath(*InMaterialDesc, InPackagePath, AssetDataIndex))
802     Если (AssetDataIndex == INDEX_NONE)
805       Объявляет — const int32 StaticSwitchArrayNum = InMaterialDesc->AssetData.StaticSwitchValues.Num();
806       Вызывает OutAssetData.StaticSwitchOverrideMask.SetNumZeroed(StaticSwitchArrayNum)
807       Вызывает OutAssetData.StaticSwitchOverrideValues.SetNumZeroed(StaticSwitchArrayNum)
808       Объявляет — const int32 ComponentMaskArrayNum = InMaterialDesc->AssetData.ComponentMaskValues.Num();
809       Вызывает OutAssetData.ComponentMaskOverrideMask.SetNumZeroed(ComponentMaskArrayNum)
810       Вызывает OutAssetData.ComponentMaskOverrideValues.SetNumZeroed(ComponentMaskArrayNum)
811       Возвращает true
813     Иначе
813       Если (InMaterialDesc->MaterialInstanceAssetDatas.IsValidIndex(AssetDataIndex))
815         Записывает в OutAssetData значение InMaterialDesc->MaterialInstanceAssetDatas[AssetDataIndex]
816         Возвращает true
821 Возвращает false
```

<a id="sym-174299"></a>

## MaterialValidationLibrary::BuildStaticParamSetFromValidationAsset

Plugins/Editor/MaterialValidation/Source/Private/MaterialValidationLibrary.cpp, строка 824 · function

```
FStaticParameterSet MaterialValidationLibrary::BuildStaticParamSetFromValidationAsset(UMaterial & InBaseMaterial,FMaterialValidationAssetData_MaterialInstance const & InAssetData)
```

AST · строки 824–859

```
826 Объявляет — FStaticParameterSet StaticParameterSet;
829 Объявляет — TArray<FMaterialParameterInfo> StaticSwitchParameterInfo;
830 Объявляет — TArray<FGuid> StaticSwitchGuids;
831 Вызывает InBaseMaterial.GetAllStaticSwitchParameterInfo(StaticSwitchParameterInfo, StaticSwitchGuids)
833 Цикл — for (uint32 Index = 0; Index < (uint32)StaticSwitchParameterInfo.Num(); ++Index)
835   Объявляет — const bool bValue = (InAssetData.StaticSwitchOverrideValues[Index / 32] & (1 << Index)) != 0;
836   Объявляет — FMaterialParameterMetadata ParameterMetadata(bValue);
837   Записывает в ParameterMetadata.ExpressionGuid значение StaticSwitchGuids[Index]
838   Вызывает StaticParameterSet.SetParameterValue(StaticSwitchParameterInfo[Index], ParameterMetadata, EMaterialSetParameterValueFlags::None)
842 Объявляет — TArray<FMaterialParameterInfo> ComponentMaskParameterInfo;
843 Объявляет — TArray<FGuid> ComponentMaskGuids;
844 Вызывает InBaseMaterial.GetAllStaticComponentMaskParameterInfo(ComponentMaskParameterInfo, ComponentMaskGuids)
846 Цикл — for (uint32 Index = 0; Index < (uint32)ComponentMaskParameterInfo.Num(); ++Index)
848   Объявляет — const uint32 ValueMask = (InAssetData.ComponentMaskOverrideValues[Index / 8] >> ((Index % 8) * 4)) & 0xf;
849   Объявляет — const FStaticComponentMaskValue Value(ValueMask & 1, ValueMask & 2, ValueMask & 4, ValueMask & 8);
850   Объявляет — FMaterialParameterMetadata ParameterMetadata(Value);
851   Записывает в ParameterMetadata.ExpressionGuid значение ComponentMaskGuids[Index]
852   Вызывает StaticParameterSet.SetParameterValue(ComponentMaskParameterInfo[Index], ParameterMetadata, EMaterialSetParameterValueFlags::None)
858 Возвращает StaticParameterSet
```

<a id="sym-174300"></a>

## MaterialValidationLibrary::CreateMaterialInstance

Plugins/Editor/MaterialValidation/Source/Private/MaterialValidationLibrary.cpp, строка 867 · function

```
UMaterialInstanceConstant * MaterialValidationLibrary::CreateMaterialInstance(UMaterial & InBaseMaterial,FMaterialValidationAssetData_MaterialInstance const & InAssetData)
```

AST · строки 867–881

```
870 Объявляет — UMaterialInstanceConstant* MaterialInstance = NewObject<UMaterialInstanceConstant>();
871 Вызывает MaterialInstance->SetParentEditorOnly(&InBaseMaterial)
874 Объявляет — FMaterialInstanceBasePropertyOverrides BaseProperties = GetStaticPropertiesAsBasePropertyOverrides(InAssetData.StaticProperties);
876 Объявляет — FStaticParameterSet StaticParamSet = MaterialValidationLibrary::BuildStaticParamSetFromValidationAsset(InBaseMaterial, InAssetData);
877 Вызывает MaterialInstance->SetPermutationParameters(StaticParamSet, BaseProperties)
878 Записывает в MaterialInstance->bHasStaticPermutationResource значение true
880 Возвращает MaterialInstance
```

<a id="sym-174301"></a>

## UMaterialValidationLibrary::UMaterialValidationLibrary

Plugins/Editor/MaterialValidation/Source/Private/MaterialValidationLibrary.cpp, строка 885 · function

```
UMaterialValidationLibrary::UMaterialValidationLibrary(const FObjectInitializer & ObjectInitializer)
```

AST · строки 885–888

```
886 Инициализирует — : Super(ObjectInitializer)
887 Пустое тело функции.
```

<a id="sym-174302"></a>

## UMaterialValidationLibrary::GetAllGroups

Plugins/Editor/MaterialValidation/Source/Private/MaterialValidationLibrary.cpp, строка 890 · function

```
void UMaterialValidationLibrary::GetAllGroups(TArray<UMaterialValidationGroup * > & OutGroups,bool bInSyncLoad)
```

AST · строки 890–923

```
892 Объявляет — UMaterialValidationConfig const* Config = GetDefault<UMaterialValidationConfig>();
893 Если (!Config->bEnable)
895   Завершает вызов без значения
898 Перебор — for (TSoftObjectPtr<UMaterialValidationGroup> GroupSoftPtr : Config->Groups)
900   Если (bInSyncLoad)
902     Если (UMaterialValidationGroup* Group = GroupSoftPtr.LoadSynchronous())
904       Вызывает OutGroups.Add(Group)
907   Иначе
909     Если (GroupSoftPtr.IsValid())
911       Если (UMaterialValidationGroup* Group = GroupSoftPtr.Get())
913         Вызывает OutGroups.Add(Group)
916     Иначе
916       Если (!GroupSoftPtr.IsNull())
919         Вызывает GroupSoftPtr.LoadAsync({})
```

<a id="sym-174303"></a>

## UMaterialValidationLibrary::ResetGroup

Plugins/Editor/MaterialValidation/Source/Private/MaterialValidationLibrary.cpp, строка 925 · function

```
void UMaterialValidationLibrary::ResetGroup(UMaterialValidationGroup * InGroup)
```

AST · строки 925–931

```
927 Если (InGroup != nullptr)
929   Вызывает InGroup->Materials.Reset()
```

<a id="sym-174304"></a>

## UMaterialValidationLibrary::AddMissingMaterialsToGroup

Plugins/Editor/MaterialValidation/Source/Private/MaterialValidationLibrary.cpp, строка 933 · function

```
void UMaterialValidationLibrary::AddMissingMaterialsToGroup(UMaterialValidationGroup * InGroup)
```

AST · строки 933–968

```
935 Если (InGroup == nullptr)
937   Завершает вызов без значения
941 Объявляет — TArray<FString> SearchPaths;
942 Объявляет — TArray<FString> ExcludePaths;
943 Вызывает MaterialValidationLibrary::GetSearchPaths(*InGroup, SearchPaths, ExcludePaths)
945 Объявляет — TArray<FAssetData> AssetDatas;
946 Вызывает MaterialValidationLibrary::GetAssetsFromSearchPaths(UMaterial::StaticClass(), SearchPaths, ExcludePaths, AssetDatas)
948 Вызывает UE_LOGF(LogMaterialValidation, Display, "Found %d materials in %d directories.", AssetDatas.Num(), SearchPaths.Num())
951 Объявляет — int32 bNumAdded = 0;
952 Перебор — for (FAssetData const& AssetData : AssetDatas)
954   Объявляет — FString MaterialPath = AssetData.ToSoftObjectPath().ToString();
956   Если (!InGroup->Materials.Contains(MaterialPath))
958     Вызывает UE_LOGF(LogMaterialValidation, Log, "Adding material '%ls' to '%ls'.", *AssetData.AssetName.ToString(), *InGroup->GetName())
959     Вызывает InGroup->Materials.Add(MaterialPath)
960     Операция — bNumAdded++
964 Если (bNumAdded)
966   Вызывает InGroup->Modify()
```

<a id="sym-174305"></a>

## UMaterialValidationLibrary::RemoveInvalidMaterialsFromGroup

Plugins/Editor/MaterialValidation/Source/Private/MaterialValidationLibrary.cpp, строка 970 · function

```
void UMaterialValidationLibrary::RemoveInvalidMaterialsFromGroup(UMaterialValidationGroup * InGroup)
```

AST · строки 970–1024

```
972 Если (InGroup == nullptr)
974   Завершает вызов без значения
977 Объявляет — TArray<FString> SearchPaths;
978 Объявляет — TArray<FString> ExcludePaths;
979 Вызывает MaterialValidationLibrary::GetSearchPaths(*InGroup, SearchPaths, ExcludePaths)
981 Объявляет — TArray<FString> ToRemove;
982 Перебор — for (TPair<FString, FMaterialValidationDesc>& It : InGroup->Materials)
984   Объявляет — const FSoftObjectPath SoftPackagePath = MaterialValidationLibrary::ConvertStringPathToSoftObjectPath(It.Key);
986   Объявляет — FPackagePath PackagePath;
987   Если (!FPackagePath::TryFromPackageName(SoftPackagePath.GetLongPackageName(), PackagePath))
989     Вызывает ToRemove.Add(It.Key)
990     Переходит к следующей итерации — continue;
993   Если (!FPackageName::DoesPackageExist(PackagePath))
995     Вызывает ToRemove.Add(It.Key)
996     Переходит к следующей итерации — continue;
999   Объявляет — const FString PackageName = PackagePath.GetPackageName();
1000   Если (MaterialValidationLibrary::IsPackageInPaths(PackageName, ExcludePaths))
1002     Вызывает ToRemove.Add(It.Key)
1003     Переходит к следующей итерации — continue;
1006   Если (!MaterialValidationLibrary::IsPackageInPaths(PackageName, SearchPaths))
1008     Вызывает ToRemove.Add(It.Key)
1012 Вызывает UE_LOGF(LogMaterialValidation, Display, "Removing %d materials.", ToRemove.Num())
1014 Перебор — for (FString const& Material : ToRemove)
1016   Вызывает UE_LOGF(LogMaterialValidation, Log, "Removing material '%ls' from '%ls'.", *Material, *InGroup->GetName())
1017   Вызывает InGroup->Materials.Remove(Material)
1020 Если (ToRemove.Num() > 0)
1022   Вызывает InGroup->Modify()
```

<a id="sym-174306"></a>

## UMaterialValidationLibrary::UpdateMaterialPermutationsInGroup

Plugins/Editor/MaterialValidation/Source/Private/MaterialValidationLibrary.cpp, строка 1026 · function

```
void UMaterialValidationLibrary::UpdateMaterialPermutationsInGroup(UMaterialValidationGroup * InGroup)
```

AST · строки 1026–1053

```
1028 Если (InGroup == nullptr)
1030   Завершает вызов без значения
1033 Вызывает UE_LOGF(LogMaterialValidation, Display, "Updating %d materials.", InGroup->Materials.Num())
1035 Объявляет — TArray<FString> SearchPaths;
1036 Объявляет — TArray<FString> ExcludePaths;
1037 Вызывает MaterialValidationLibrary::GetSearchPaths(*InGroup, SearchPaths, ExcludePaths)
1039 Объявляет — FScopedSlowTask SlowTask(static_cast<float>(InGroup->Materials.Num()), LOCTEXT("UpdatingMaterials", "Updating Materials..."));
1041 Перебор — for (TPair<FString, FMaterialValidationDesc>& It : InGroup->Materials)
1043   Вызывает SlowTask.EnterProgressFrame()
1045   Объявляет — TSoftObjectPtr<UMaterial> MaterialSoftPtr(MaterialValidationLibrary::ConvertStringPathToSoftObjectPath(It.Key));
1046   Если (UMaterial const* Material = MaterialSoftPtr.LoadSynchronous())
1048     Вызывает MaterialValidationLibrary::UpdateValidMaterialInstances(*Material, ExcludePaths, It.Value)
1052 Вызывает InGroup->Modify()
```

<a id="sym-174307"></a>

## UMaterialValidationLibrary::ResolveAssetPath

Plugins/Editor/MaterialValidation/Source/Private/MaterialValidationLibrary.cpp, строка 1055 · function

```
FSoftObjectPath UMaterialValidationLibrary::ResolveAssetPath(FString const & InAssetPath)
```

Возвращает результат MaterialValidationLibrary::ConvertStringPathToSoftObjectPath с аргументами InAssetPath. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1055–1058

```
1057 Возвращает MaterialValidationLibrary::ConvertStringPathToSoftObjectPath(InAssetPath)
```

<a id="sym-174308"></a>

## UMaterialValidationLibrary::IsMaterialInGroup

Plugins/Editor/MaterialValidation/Source/Private/MaterialValidationLibrary.cpp, строка 1060 · function

```
void UMaterialValidationLibrary::IsMaterialInGroup(UMaterialValidationGroup const * InGroup,UMaterial * InMaterial,bool & bOutIsInGroupPath,bool & bOutIsInGroup)
```

AST · строки 1060–1090

```
1062 Записывает в bOutIsInGroupPath значение false
1063 Записывает в bOutIsInGroup значение false
1065 Если (InGroup == nullptr || InMaterial == nullptr)
1067   Завершает вызов без значения
1070 Объявляет — const FSoftObjectPath SoftPackagePath(InMaterial);
1071 Если (MaterialValidationLibrary::FindMaterialDescFromSoftObjectPath(*InGroup, SoftPackagePath) != nullptr)
1073   Записывает в bOutIsInGroup значение true
1076 Объявляет — TArray<FString> SearchPaths;
1077 Объявляет — TArray<FString> ExcludePaths;
1078 Вызывает MaterialValidationLibrary::GetSearchPaths(*InGroup, SearchPaths, ExcludePaths)
1080 Объявляет — const FString PackagePath = SoftPackagePath.ToString();
1081 Если (MaterialValidationLibrary::IsPackageInPaths(PackagePath, SearchPaths))
1083   Записывает в bOutIsInGroupPath значение true
1086 Если (bOutIsInGroupPath && MaterialValidationLibrary::IsPackageInPaths(PackagePath, ExcludePaths))
1088   Записывает в bOutIsInGroupPath значение false
```

<a id="sym-174309"></a>

## UMaterialValidationLibrary::IsMaterialInstanceInGroup

Plugins/Editor/MaterialValidation/Source/Private/MaterialValidationLibrary.cpp, строка 1092 · function

```
void UMaterialValidationLibrary::IsMaterialInstanceInGroup(UMaterialValidationGroup const * InGroup,UMaterialInstanceConstant * InMaterialInstance,bool & bOutMaterialInGroup,bool & bOutMaterialPermutationInGroup)
```

AST · строки 1092–1115

```
1094 Записывает в bOutMaterialInGroup значение false
1095 Записывает в bOutMaterialPermutationInGroup значение false
1097 Если (InGroup == nullptr || InMaterialInstance == nullptr)
1099   Завершает вызов без значения
1102 Объявляет — UMaterial const* Material = InMaterialInstance->GetMaterial();
1103 Объявляет — const FSoftObjectPath SoftPackagePath(Material);
1105 Объявляет — FMaterialValidationDesc const* MaterialDesc = MaterialValidationLibrary::FindMaterialDescFromSoftObjectPath(*InGroup, SoftPackagePath);
1106 Если (MaterialDesc == nullptr)
1108   Завершает вызов без значения
1111 Записывает в bOutMaterialInGroup значение true
1113 Объявляет — const uint32 Hash = MaterialValidationLibrary::BuildPermutationHash(*InMaterialInstance, *Material);
1114 Записывает в bOutMaterialPermutationInGroup значение Hash == MaterialDesc->AssetData.PermutationHash || MaterialDesc->PermutationHashes.Contains(Hash)
```

<a id="sym-174310"></a>

## UMaterialValidationLibrary::GetShaderCount

Plugins/Editor/MaterialValidation/Source/Private/MaterialValidationLibrary.cpp, строка 1117 · function

```
int32 UMaterialValidationLibrary::GetShaderCount(UMaterialValidationGroup const * InGroup,UMaterial * InBaseMaterial)
```

AST · строки 1117–1128

```
1119 Если (InGroup == nullptr || InBaseMaterial == nullptr)
1121   Возвращает 0
1124 Объявляет — const FSoftObjectPath SoftPackagePath(InBaseMaterial);
1126 Объявляет — FMaterialValidationDesc const* MaterialDesc = MaterialValidationLibrary::FindMaterialDescFromSoftObjectPath(*InGroup, SoftPackagePath);
1127 Возвращает MaterialDesc != nullptr ? MaterialDesc->NumShadersTotal : 0
```

<a id="sym-174311"></a>

## UMaterialValidationLibrary::GetModifiedShaderCount

Plugins/Editor/MaterialValidation/Source/Private/MaterialValidationLibrary.cpp, строка 1130 · function

```
int32 UMaterialValidationLibrary::GetModifiedShaderCount(UMaterialValidationGroup const * InGroup,UMaterial * InBaseMaterial,TArray<UMaterialInterface * > const & InModifiedObjects,TArray<UMaterialInterface * > const & InReplacementObjects,bool bForceLoadObjects)
```

AST с фрагментами · строки 1130–1295

```
1138 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UMaterialValidationLibrary::GetModifiedShaderCount)
1140 Если (InGroup == nullptr || InBaseMaterial == nullptr)
1142   Возвращает 0
1146 Объявляет — TMap<FSoftObjectPath, int32> ModifiedObjectPaths;
1147 Цикл — for (int32 Index = 0; Index < InModifiedObjects.Num(); ++Index)
1149   Вызывает ModifiedObjectPaths.Add(FSoftObjectPath(InModifiedObjects[Index]), Index)
1152 Объявляет — auto GetModifiedObject = [&](FSoftObjectPath const& InPath) -> UMaterialInterface* { if (int32 const* FoundIndex = ModifiedObjectPaths.Find(InPath)) { UMaterialInterface* ModifiedObject = InModifiedObjects.IsValidIndex(*FoundIndex) ? InModifiedObjects[*FoundIndex] : nullptr; UMaterialInterface* ReplacementObject = InReplacementObjects.IsValidIndex(*FoundIndex) ? InReplacementObjects[*FoundIndex] : nullptr; return ReplacementObject != nullptr ? ReplacementObject : ModifiedObject; } return nullptr; };
1163 Объявляет — UMaterial* BaseMaterial = InBaseMaterial;
1166 Объявляет — const int32 ModifiedObjectIndex = InModifiedObjects.Find(InBaseMaterial);
1167 Объявляет — const bool bIsBaseMaterialInModified = ModifiedObjectIndex != INDEX_NONE;
1168 Если (InReplacementObjects.IsValidIndex(ModifiedObjectIndex))
1170   Объявляет — UMaterial* Replacement = Cast<UMaterial>(InReplacementObjects[ModifiedObjectIndex]);
1171   Записывает в BaseMaterial значение Replacement != nullptr ? Replacement : BaseMaterial
1174 Объявляет — TArray<FString> SearchPaths;
1175 Объявляет — TArray<FString> ExcludePaths;
1176 Вызывает MaterialValidationLibrary::GetSearchPaths(*InGroup, SearchPaths, ExcludePaths)
1178 Объявляет — MaterialValidationLibrary::FMaterialPermutationData PermutationData;
1179 Вызывает BuildPermutationData(*BaseMaterial, PermutationData)
1181 Объявляет — FMaterialValidationAssetData_Material MaterialAssetDataFromObject;
1182 Вызывает GetAssetData(*BaseMaterial, PermutationData, MaterialAssetDataFromObject)
1186 Объявляет — const FSoftObjectPath BaseMaterialSoftObjectPath(InBaseMaterial);
1187 Объявляет — FMaterialValidationDesc const* MaterialDesc = MaterialValidationLibrary::FindMaterialDescFromSoftObjectPath(*InGroup, BaseMaterialSoftObjectPath);
1189 Объявляет — FMaterialValidationAssetData_Material MaterialAssetData;
1190 Если (MaterialDesc == nullptr || bIsBaseMaterialInModified || bForceLoadObjects)
1192   Записывает в MaterialAssetData значение MaterialAssetDataFromObject
1194 Иначе
1196   Записывает в MaterialAssetData значение MaterialDesc->AssetData
1202 Если (MaterialDesc != nullptr && MaterialDesc->AssetData.StaticPropertyLayoutHash != MaterialAssetDataFromObject.StaticPropertyLayoutHash)
1204   Объявляет — const int32 NumShadersBase = MaterialValidationLibrary::GetNumShaderTypes(*BaseMaterial);
1205   Возвращает MaterialDesc->NumShadersTotal + (NumShadersBase - MaterialDesc->NumShadersBase) * (1 + MaterialDesc->PermutationHashes.Num())
1209 Объявляет — TArray<FName> PackageNames;
1210 Объявляет — TArray<int32> HierarchyDepths;
1211 Вызывает MaterialValidationLibrary::GetMaterialInstanceHierarchy(*InBaseMaterial, ExcludePaths, PackageNames, HierarchyDepths)
1214 Объявляет — TArray<FMaterialValidationAssetData_MaterialInstance> AssetDataStack;
1218 Объявляет — FMaterialValidationAssetData_MaterialInstance& Root = AssetDataStack.AddDefaulted_GetRef();
1219 Записывает в Root.StaticSwitchOverrideValues значение MaterialAssetData.StaticSwitchValues
1220 Записывает в Root.ComponentMaskOverrideValues значение MaterialAssetData.ComponentMaskValues
1221 Записывает в Root.StaticProperties значение MaterialAssetData.StaticProperties
1222 Записывает в Root.MaterialLayerHash значение MaterialAssetData.MaterialLayerHash
1223 Записывает в Root.PermutationHash значение MaterialAssetData.PermutationHash
1227 Объявляет — int32 NumShaders = MaterialValidationLibrary::GetNumShaderTypes(*BaseMaterial);
1228 Объявляет — TArray<uint32> PermutationHashes;
1229 Вызывает PermutationHashes.Add(MaterialAssetData.PermutationHash)
1231 Объявляет — const bool bBaseHasMaterialLayers = BaseMaterial->GetCachedExpressionData().bHasMaterialLayers;
1233 Цикл — for (int32 Index = 1; Index < PackageNames.Num(); ++Index)
1235   Объявляет — const int32 CurrentDepth = HierarchyDepths[Index];
1236   Объявляет — FString PackagePath = MaterialValidationLibrary::AddPackagePathExtension(PackageNames[Index]);
1237   Объявляет — FSoftObjectPath SoftObjectPackagePath = MaterialValidationLibrary::ConvertStringPathToSoftObjectPath(PackagePath);
1238   Объявляет — UMaterialInstanceConstant* MaterialInstance = Cast<UMaterialInstanceConstant>(GetModifiedObject(SoftObjectPackagePath));
1240   Если (MaterialInstance == nullptr && bForceLoadObjects)
1242     Записывает в MaterialInstance значение TSoftObjectPtr<UMaterialInstanceConstant>(SoftObjectPackagePath).LoadSynchronous()
1245   Объявляет — FMaterialValidationAssetData_MaterialInstance AssetData;
1246   Объявляет — const bool bValidAssetData = MaterialValidationLibrary::GetMaterialInstanceAssetData(PackagePath, MaterialInstance, MaterialDesc, PermutationData, AssetData);
1248   Если (!bValidAssetData)
1251     Цикл с условием — while (Index < PackageNames.Num() - 1 && HierarchyDepths[Index + 1] > CurrentDepth)
1253       Операция — ++Index
1255     Переходит к следующей итерации — continue;
1259   Вызывает AssetDataStack.SetNum(CurrentDepth + 1)
1260   Объявляет — FMaterialValidationAssetData_MaterialInstance& Child = AssetDataStack[CurrentDepth];
1261   Объявляет — FMaterialValidationAssetData_MaterialInstance const& Parent = AssetDataStack[CurrentDepth - 1];
1263   Вызывает Child.StaticSwitchOverrideValues.SetNumZeroed(Parent.StaticSwitchOverrideValues.Num())
1264   Вызывает Child.ComponentMaskOverrideValues.SetNumZeroed(Parent.ComponentMaskOverrideValues.Num())
1265   Вызывает MaterialValidationLibrary::ApplyBitMaskOverrides(Parent.StaticSwitchOverrideValues, AssetData.StaticSwitchOverrideMask, AssetData.StaticSwitchOverrideValues, Child.StaticSwitchOverrideValues, Child.StaticSwitchOverrideMask)
1266   Вызывает MaterialValidationLibrary::ApplyBitMaskOverrides(Parent.ComponentMaskOverrideValues, AssetData.ComponentMaskOverrideMask, AssetData.ComponentMaskOverrideValues, Child.ComponentMaskOverrideValues, Child.ComponentMaskOverrideMask)
1267   Вызывает MaterialValidationLibrary::ApplyBasePropertyOverrides(Parent.StaticProperties, AssetData.StaticPropertyOverrideFlags, AssetData.StaticProperties, Child.StaticProperties, Child.StaticPropertyOverrideFlags)
1268   Записывает в Child.MaterialLayerHash значение AssetData.MaterialLayerHash ? AssetData.MaterialLayerHash : Parent.MaterialLayerHash
1271   Записывает в Child.PermutationHash значение MaterialValidation::BuildPermutationHash(Child.StaticProperties, Child.StaticSwitchOverrideValues, Child.ComponentMaskOverrideValues, Child.MaterialLayerHash)
1272   Если (!PermutationHashes.Contains(Child.PermutationHash))
1274     Объявляет — UMaterialInstanceConstant* DummyMI = MaterialValidationLibrary::CreateMaterialInstance(*BaseMaterial, Child);
1277     Если (bBaseHasMaterialLayers)
1279       Объявляет — TArray<FDebugShaderTypeInfo> ShaderTypeInfos;
1280       Вызывает DummyMI->GetShaderTypes(GMaxRHIShaderPlatform, nullptr, ShaderTypeInfos)
1281       Объявляет — const TArray<FDebugShaderInfo> ValidationShaderDebugInfo = UMaterialEditingLibrary::GetShaderInfoFromTypeInfo(ShaderTypeInfos);
1283       Обновляет NumShaders операцией += с ValidationShaderDebugInfo.Num()
1285     Иначе
1287       Обновляет NumShaders операцией += с MaterialValidationLibrary::GetNumShaderTypes(*DummyMI)
1290     Вызывает PermutationHashes.Add(Child.PermutationHash)
1294 Возвращает NumShaders
```

<a id="sym-174312"></a>

## UMaterialValidationLibrary::GetModifiedShaderCount::__anonf67748df0102

Plugins/Editor/MaterialValidation/Source/Private/MaterialValidationLibrary.cpp, строка 1153 · function

```
UMaterialInterface * UMaterialValidationLibrary::GetModifiedShaderCount::__anonf67748df0102(FSoftObjectPath const& InPath)
```

Лямбда AST · строки 1153–1161

```
1152 Захват лямбды — [&]
1154 Если (int32 const* FoundIndex = ModifiedObjectPaths.Find(InPath))
1156   Объявляет — UMaterialInterface* ModifiedObject = InModifiedObjects.IsValidIndex(*FoundIndex) ? InModifiedObjects[*FoundIndex] : nullptr;
1157   Объявляет — UMaterialInterface* ReplacementObject = InReplacementObjects.IsValidIndex(*FoundIndex) ? InReplacementObjects[*FoundIndex] : nullptr;
1158   Возвращает ReplacementObject != nullptr ? ReplacementObject : ModifiedObject
1160 Возвращает nullptr
```

<a id="sym-174313"></a>

## UMaterialValidationLibrary::GetMaterialHierarchyInfo

Plugins/Editor/MaterialValidation/Source/Private/MaterialValidationLibrary.cpp, строка 1301 · function

```
void UMaterialValidationLibrary::GetMaterialHierarchyInfo(UMaterialValidationGroup const * InGroup,FSoftObjectPath const & InBaseMaterialPath,FMaterialDatabaseAssetHierarchyInfo & OutInfo)
```

AST · строки 1301–1453

```
1303 Вызывает OutInfo.MaterialPaths.Reset()
1304 Вызывает OutInfo.MaterialAssetDatas.Reset()
1305 Вызывает OutInfo.StaticSwitchNames.Reset()
1306 Вызывает OutInfo.ComponentMaskNames.Reset()
1308 Если (InGroup == nullptr)
1310   Завершает вызов без значения
1313 Объявляет — const TSoftObjectPtr<UMaterial> BaseMaterialSoftPtr(InBaseMaterialPath);
1314 Объявляет — UMaterial const* BaseMaterial = BaseMaterialSoftPtr.LoadSynchronous();
1315 Если (BaseMaterial == nullptr)
1317   Завершает вызов без значения
1321 Объявляет — FMaterialValidationDesc const* MaterialDesc = MaterialValidationLibrary::FindMaterialDescFromSoftObjectPath(*InGroup, InBaseMaterialPath);
1322 Если (MaterialDesc == nullptr)
1324   Завершает вызов без значения
1326 Объявляет — const FMaterialValidationAssetData_Material MaterialAssetData = MaterialDesc->AssetData;
1329 Объявляет — MaterialValidationLibrary::FMaterialPermutationData PermutationData;
1330 Вызывает BuildPermutationData(*BaseMaterial, PermutationData)
1332 Объявляет — FMaterialValidationAssetData_Material MaterialAssetDataFromObject;
1333 Вызывает GetAssetData(*BaseMaterial, PermutationData, MaterialAssetDataFromObject)
1335 Вызывает OutInfo.StaticSwitchNames.SetNum(MaterialAssetData.StaticSwitchNum)
1336 Вызывает OutInfo.ComponentMaskNames.SetNum(MaterialAssetData.ComponentMaskNum)
1340 Если (MaterialAssetDataFromObject.StaticPropertyLayoutHash == MaterialAssetData.StaticPropertyLayoutHash && PermutationData.StaticSwitchParameterInfo.Num() == MaterialAssetData.StaticSwitchNum && PermutationData.ComponentMaskParameterInfo.Num() == MaterialAssetData.ComponentMaskNum)
1344   Цикл — for (int32 Index = 0; Index < MaterialAssetData.StaticSwitchNum; ++Index)
1346     Записывает в OutInfo.StaticSwitchNames[Index] значение PermutationData.StaticSwitchParameterInfo[Index].Name
1348   Цикл — for (int32 Index = 0; Index < MaterialAssetData.ComponentMaskNum; ++Index)
1350     Записывает в OutInfo.ComponentMaskNames[Index] значение PermutationData.ComponentMaskParameterInfo[Index].Name
1353 Иначе
1355   Цикл — for (int32 Index = 0; Index < MaterialAssetData.StaticSwitchNum; ++Index)
1357     Объявляет — static FName BaseName("StaticSwitch");
1358     Записывает в OutInfo.StaticSwitchNames[Index] значение FName(BaseName, Index)
1360   Цикл — for (int32 Index = 0; Index < MaterialAssetData.ComponentMaskNum; ++Index)
1362     Объявляет — static FName BaseName("ComponentMask");
1363     Записывает в OutInfo.ComponentMaskNames[Index] значение FName(BaseName, Index)
1368 Объявляет — TArray<FString> SearchPaths;
1369 Объявляет — TArray<FString> ExcludePaths;
1370 Вызывает MaterialValidationLibrary::GetSearchPaths(*InGroup, SearchPaths, ExcludePaths)
1372 Объявляет — TArray<FName> PackageNames;
1373 Объявляет — TArray<int32> HierarchyDepths;
1374 Вызывает MaterialValidationLibrary::GetMaterialInstanceHierarchy(*BaseMaterial, ExcludePaths, PackageNames, HierarchyDepths)
1377 Объявляет — TArray<FMaterialValidationAssetData_MaterialInstance> AssetDataStack;
1381 Объявляет — FMaterialValidationAssetData_MaterialInstance& Root = AssetDataStack.AddDefaulted_GetRef();
1382 Записывает в Root.StaticSwitchOverrideValues значение MaterialAssetData.StaticSwitchValues
1383 Вызывает Root.StaticSwitchOverrideMask.SetNumZeroed(MaterialAssetData.StaticSwitchValues.Num())
1384 Записывает в Root.ComponentMaskOverrideValues значение MaterialAssetData.ComponentMaskValues
1385 Вызывает Root.ComponentMaskOverrideMask.SetNumZeroed(MaterialAssetData.ComponentMaskValues.Num())
1386 Записывает в Root.StaticProperties значение MaterialAssetData.StaticProperties
1387 Записывает в Root.MaterialLayerHash значение MaterialAssetData.MaterialLayerHash
1388 Записывает в Root.PermutationHash значение MaterialAssetData.PermutationHash
1390 Вызывает OutInfo.MaterialPaths.Add(InBaseMaterialPath)
1391 Вызывает OutInfo.MaterialAssetDatas.Add(Root)
1394 Вызывает OutInfo.MaterialPaths.Reserve(PackageNames.Num() + 1)
1395 Вызывает OutInfo.MaterialAssetDatas.Reserve(PackageNames.Num() + 1)
1398 Цикл — for (int32 Index = 1; Index < PackageNames.Num(); ++Index)
1400   Объявляет — const int32 CurrentDepth = HierarchyDepths[Index];
1401   Объявляет — FString PackagePath = MaterialValidationLibrary::AddPackagePathExtension(PackageNames[Index]);
1403   Объявляет — bool bValidAssetData = false;
1404   Объявляет — FMaterialValidationAssetData_MaterialInstance AssetData;
1406   Объявляет — int32 AssetDataIndex = INDEX_NONE;
1407   Если (MaterialValidationLibrary::FindMaterialInstanceIndexFromSoftObjectPath(*MaterialDesc, PackagePath, AssetDataIndex))
1409     Если (AssetDataIndex == INDEX_NONE)
1412       Объявляет — const int32 StaticSwitchArrayNum = MaterialDesc->AssetData.StaticSwitchValues.Num();
1413       Вызывает AssetData.StaticSwitchOverrideMask.SetNumZeroed(StaticSwitchArrayNum)
1414       Вызывает AssetData.StaticSwitchOverrideValues.SetNumZeroed(StaticSwitchArrayNum)
1415       Объявляет — const int32 ComponentMaskArrayNum = MaterialDesc->AssetData.ComponentMaskValues.Num();
1416       Вызывает AssetData.ComponentMaskOverrideMask.SetNumZeroed(ComponentMaskArrayNum)
1417       Вызывает AssetData.ComponentMaskOverrideValues.SetNumZeroed(ComponentMaskArrayNum)
1418       Записывает в bValidAssetData значение true
1420     Иначе
1420       Если (MaterialDesc->MaterialInstanceAssetDatas.IsValidIndex(AssetDataIndex))
1422         Записывает в AssetData значение MaterialDesc->MaterialInstanceAssetDatas[AssetDataIndex]
1423         Записывает в bValidAssetData значение true
1427   Если (!bValidAssetData)
1430     Цикл с условием — while (Index < PackageNames.Num() - 1 && HierarchyDepths[Index + 1] > CurrentDepth)
1432       Операция — ++Index
1434     Переходит к следующей итерации — continue;
1438   Вызывает AssetDataStack.SetNum(CurrentDepth + 1)
1439   Объявляет — FMaterialValidationAssetData_MaterialInstance& Child = AssetDataStack[CurrentDepth];
1440   Объявляет — FMaterialValidationAssetData_MaterialInstance const& Parent = AssetDataStack[CurrentDepth - 1];
1442   Вызывает Child.StaticSwitchOverrideValues.SetNumZeroed(Parent.StaticSwitchOverrideValues.Num())
1443   Вызывает Child.ComponentMaskOverrideValues.SetNumZeroed(Parent.ComponentMaskOverrideValues.Num())
1444   Вызывает MaterialValidationLibrary::ApplyBitMaskOverrides(Parent.StaticSwitchOverrideValues, AssetData.StaticSwitchOverrideMask, AssetData.StaticSwitchOverrideValues, Child.StaticSwitchOverrideValues, Child.StaticSwitchOverrideMask)
1445   Вызывает MaterialValidationLibrary::ApplyBitMaskOverrides(Parent.ComponentMaskOverrideValues, AssetData.ComponentMaskOverrideMask, AssetData.ComponentMaskOverrideValues, Child.ComponentMaskOverrideValues, Child.ComponentMaskOverrideMask)
1446   Вызывает MaterialValidationLibrary::ApplyBasePropertyOverrides(Parent.StaticProperties, AssetData.StaticPropertyOverrideFlags, AssetData.StaticProperties, Child.StaticProperties, Child.StaticPropertyOverrideFlags)
1447   Записывает в Child.MaterialLayerHash значение AssetData.MaterialLayerHash
1448   Записывает в Child.PermutationHash значение MaterialValidation::BuildPermutationHash(Child.StaticProperties, Child.StaticSwitchOverrideValues, Child.ComponentMaskOverrideValues, Child.MaterialLayerHash)
1450   Вызывает OutInfo.MaterialPaths.Add(MaterialValidationLibrary::ConvertStringPathToSoftObjectPath(PackagePath))
1451   Вызывает OutInfo.MaterialAssetDatas.Add(Child)
```

<a id="sym-174314"></a>

## MaterialValidationLibrary::FMaterialInstanceStaticPropertyGetters::GetTwoSided

Plugins/Editor/MaterialValidation/Source/Private/MaterialValidationLibrary.cpp, строка 1478 · function

```
uint8 MaterialValidationLibrary::FMaterialInstanceStaticPropertyGetters::GetTwoSided(FStaticPermutationProperties const & P)
```

AST · строки 1478–1478

```
1478 Возвращает P.TwoSided
```

<a id="sym-174315"></a>

## MaterialValidationLibrary::FMaterialInstanceStaticPropertyGetters::GetIsThinSurface

Plugins/Editor/MaterialValidation/Source/Private/MaterialValidationLibrary.cpp, строка 1479 · function

```
uint8 MaterialValidationLibrary::FMaterialInstanceStaticPropertyGetters::GetIsThinSurface(FStaticPermutationProperties const & P)
```

AST · строки 1479–1479

```
1479 Возвращает P.bIsThinSurface
```

<a id="sym-174316"></a>

## MaterialValidationLibrary::FMaterialInstanceStaticPropertyGetters::GetDitheredLODTransition

Plugins/Editor/MaterialValidation/Source/Private/MaterialValidationLibrary.cpp, строка 1480 · function

```
uint8 MaterialValidationLibrary::FMaterialInstanceStaticPropertyGetters::GetDitheredLODTransition(FStaticPermutationProperties const & P)
```

AST · строки 1480–1480

```
1480 Возвращает P.DitheredLODTransition
```

<a id="sym-174317"></a>

## MaterialValidationLibrary::FMaterialInstanceStaticPropertyGetters::GetCastDynamicShadowAsMasked

Plugins/Editor/MaterialValidation/Source/Private/MaterialValidationLibrary.cpp, строка 1481 · function

```
uint8 MaterialValidationLibrary::FMaterialInstanceStaticPropertyGetters::GetCastDynamicShadowAsMasked(FStaticPermutationProperties const & P)
```

AST · строки 1481–1481

```
1481 Возвращает P.bCastDynamicShadowAsMasked
```

<a id="sym-174318"></a>

## MaterialValidationLibrary::FMaterialInstanceStaticPropertyGetters::GetOutputTranslucentVelocity

Plugins/Editor/MaterialValidation/Source/Private/MaterialValidationLibrary.cpp, строка 1482 · function

```
uint8 MaterialValidationLibrary::FMaterialInstanceStaticPropertyGetters::GetOutputTranslucentVelocity(FStaticPermutationProperties const & P)
```

AST · строки 1482–1482

```
1482 Возвращает P.bOutputTranslucentVelocity
```

<a id="sym-174319"></a>

## MaterialValidationLibrary::FMaterialInstanceStaticPropertyGetters::GetHasPixelAnimation

Plugins/Editor/MaterialValidation/Source/Private/MaterialValidationLibrary.cpp, строка 1483 · function

```
uint8 MaterialValidationLibrary::FMaterialInstanceStaticPropertyGetters::GetHasPixelAnimation(FStaticPermutationProperties const & P)
```

AST · строки 1483–1483

```
1483 Возвращает P.bHasPixelAnimation
```

<a id="sym-174320"></a>

## MaterialValidationLibrary::FMaterialInstanceStaticPropertyGetters::GetEnableTessellation

Plugins/Editor/MaterialValidation/Source/Private/MaterialValidationLibrary.cpp, строка 1484 · function

```
uint8 MaterialValidationLibrary::FMaterialInstanceStaticPropertyGetters::GetEnableTessellation(FStaticPermutationProperties const & P)
```

AST · строки 1484–1484

```
1484 Возвращает P.bEnableTessellation
```

<a id="sym-174321"></a>

## MaterialValidationLibrary::FMaterialInstanceStaticPropertyGetters::GetBlendMode

Plugins/Editor/MaterialValidation/Source/Private/MaterialValidationLibrary.cpp, строка 1485 · function

```
EBlendMode MaterialValidationLibrary::FMaterialInstanceStaticPropertyGetters::GetBlendMode(FStaticPermutationProperties const & P)
```

AST · строки 1485–1485

```
1485 Возвращает P.BlendMode
```

<a id="sym-174322"></a>

## MaterialValidationLibrary::FMaterialInstanceStaticPropertyGetters::GetShadingModel

Plugins/Editor/MaterialValidation/Source/Private/MaterialValidationLibrary.cpp, строка 1486 · function

```
EMaterialShadingModel MaterialValidationLibrary::FMaterialInstanceStaticPropertyGetters::GetShadingModel(FStaticPermutationProperties const & P)
```

AST · строки 1486–1486

```
1486 Возвращает P.ShadingModel
```

<a id="sym-174323"></a>

## MaterialValidationLibrary::FMaterialInstanceStaticPropertyGetters::GetOpacityMaskClipValue

Plugins/Editor/MaterialValidation/Source/Private/MaterialValidationLibrary.cpp, строка 1487 · function

```
float MaterialValidationLibrary::FMaterialInstanceStaticPropertyGetters::GetOpacityMaskClipValue(FStaticPermutationProperties const & P)
```

AST · строки 1487–1487

```
1487 Возвращает P.OpacityMaskClipValue
```

<a id="sym-174324"></a>

## MaterialValidationLibrary::FMaterialInstanceStaticPropertyModifiedGetters::GetTwoSidedModified

Plugins/Editor/MaterialValidation/Source/Private/MaterialValidationLibrary.cpp, строка 1492 · function

```
bool MaterialValidationLibrary::FMaterialInstanceStaticPropertyModifiedGetters::GetTwoSidedModified(FStaticPermutationPropertyOverrideFlags const & P)
```

AST · строки 1492–1492

```
1492 Возвращает P.bOverride_TwoSided
```

<a id="sym-174325"></a>

## MaterialValidationLibrary::FMaterialInstanceStaticPropertyModifiedGetters::GetIsThinSurfaceModified

Plugins/Editor/MaterialValidation/Source/Private/MaterialValidationLibrary.cpp, строка 1493 · function

```
bool MaterialValidationLibrary::FMaterialInstanceStaticPropertyModifiedGetters::GetIsThinSurfaceModified(FStaticPermutationPropertyOverrideFlags const & P)
```

AST · строки 1493–1493

```
1493 Возвращает P.bOverride_bIsThinSurface
```

<a id="sym-174326"></a>

## MaterialValidationLibrary::FMaterialInstanceStaticPropertyModifiedGetters::GetDitheredLODTransitionModified

Plugins/Editor/MaterialValidation/Source/Private/MaterialValidationLibrary.cpp, строка 1494 · function

```
bool MaterialValidationLibrary::FMaterialInstanceStaticPropertyModifiedGetters::GetDitheredLODTransitionModified(FStaticPermutationPropertyOverrideFlags const & P)
```

AST · строки 1494–1494

```
1494 Возвращает P.bOverride_DitheredLODTransition
```

<a id="sym-174327"></a>

## MaterialValidationLibrary::FMaterialInstanceStaticPropertyModifiedGetters::GetCastDynamicShadowAsMaskedModified

Plugins/Editor/MaterialValidation/Source/Private/MaterialValidationLibrary.cpp, строка 1495 · function

```
bool MaterialValidationLibrary::FMaterialInstanceStaticPropertyModifiedGetters::GetCastDynamicShadowAsMaskedModified(FStaticPermutationPropertyOverrideFlags const & P)
```

AST · строки 1495–1495

```
1495 Возвращает P.bOverride_CastDynamicShadowAsMasked
```

<a id="sym-174328"></a>

## MaterialValidationLibrary::FMaterialInstanceStaticPropertyModifiedGetters::GetOutputTranslucentVelocityModified

Plugins/Editor/MaterialValidation/Source/Private/MaterialValidationLibrary.cpp, строка 1496 · function

```
bool MaterialValidationLibrary::FMaterialInstanceStaticPropertyModifiedGetters::GetOutputTranslucentVelocityModified(FStaticPermutationPropertyOverrideFlags const & P)
```

AST · строки 1496–1496

```
1496 Возвращает P.bOverride_OutputTranslucentVelocity
```

<a id="sym-174329"></a>

## MaterialValidationLibrary::FMaterialInstanceStaticPropertyModifiedGetters::GetHasPixelAnimationModified

Plugins/Editor/MaterialValidation/Source/Private/MaterialValidationLibrary.cpp, строка 1497 · function

```
bool MaterialValidationLibrary::FMaterialInstanceStaticPropertyModifiedGetters::GetHasPixelAnimationModified(FStaticPermutationPropertyOverrideFlags const & P)
```

AST · строки 1497–1497

```
1497 Возвращает P.bOverride_bHasPixelAnimation
```

<a id="sym-174330"></a>

## MaterialValidationLibrary::FMaterialInstanceStaticPropertyModifiedGetters::GetEnableTessellationModified

Plugins/Editor/MaterialValidation/Source/Private/MaterialValidationLibrary.cpp, строка 1498 · function

```
bool MaterialValidationLibrary::FMaterialInstanceStaticPropertyModifiedGetters::GetEnableTessellationModified(FStaticPermutationPropertyOverrideFlags const & P)
```

AST · строки 1498–1498

```
1498 Возвращает P.bOverride_bEnableTessellation
```

<a id="sym-174331"></a>

## MaterialValidationLibrary::FMaterialInstanceStaticPropertyModifiedGetters::GetBlendModeModified

Plugins/Editor/MaterialValidation/Source/Private/MaterialValidationLibrary.cpp, строка 1499 · function

```
bool MaterialValidationLibrary::FMaterialInstanceStaticPropertyModifiedGetters::GetBlendModeModified(FStaticPermutationPropertyOverrideFlags const & P)
```

AST · строки 1499–1499

```
1499 Возвращает P.bOverride_BlendMode
```

<a id="sym-174332"></a>

## MaterialValidationLibrary::FMaterialInstanceStaticPropertyModifiedGetters::GetShadingModelModified

Plugins/Editor/MaterialValidation/Source/Private/MaterialValidationLibrary.cpp, строка 1500 · function

```
bool MaterialValidationLibrary::FMaterialInstanceStaticPropertyModifiedGetters::GetShadingModelModified(FStaticPermutationPropertyOverrideFlags const & P)
```

AST · строки 1500–1500

```
1500 Возвращает P.bOverride_ShadingModel
```

<a id="sym-174333"></a>

## MaterialValidationLibrary::FMaterialInstanceStaticPropertyModifiedGetters::GetOpacityMaskClipModified

Plugins/Editor/MaterialValidation/Source/Private/MaterialValidationLibrary.cpp, строка 1501 · function

```
bool MaterialValidationLibrary::FMaterialInstanceStaticPropertyModifiedGetters::GetOpacityMaskClipModified(FStaticPermutationPropertyOverrideFlags const & P)
```

AST · строки 1501–1501

```
1501 Возвращает P.bOverride_OpacityMaskClipValue
```

<a id="sym-174334"></a>

## MaterialValidationLibrary::GetStaticPropertyValueAsString

Plugins/Editor/MaterialValidation/Source/Private/MaterialValidationLibrary.cpp, строка 1505 · function

```
FString MaterialValidationLibrary::GetStaticPropertyValueAsString(FStaticPermutationProperties const & InProperties)
```

AST · строки 1505–1521

```
1507 Операция — using ReturnType = TInvokeResult_T<decltype(GetterPtr), FStaticPermutationProperties const&>;
1509 Если (TIsEnum<ReturnType>::Value)
1511   Возвращает UEnum::GetDisplayValueAsText((*GetterPtr)(InProperties)).ToString()
1513 Иначе
1513   Если (TIsFloatingPoint<ReturnType>::Value)
1515     Возвращает FString::Printf(TEXT("%g"), (*GetterPtr)(InProperties))
1517   Иначе
1519     Возвращает LexToString((*GetterPtr)(InProperties))
```

<a id="sym-174335"></a>

## MaterialValidationLibrary::UE_ARRAY_COUNT

Plugins/Editor/MaterialValidation/Source/Private/MaterialValidationLibrary.cpp, строка 1580 · prototype

```
static_assert (==MATUSAGE_MAX,"UsageFlagPropertyIds must match EMaterialUsage. Did you add a new MATUSAGE entry?") MaterialValidationLibrary::UE_ARRAY_COUNT(UsageFlagPropertyIds)
```

[Одноимённые определения макроса](macros.md#macro-1896)

Употребления имени в той же области · [строка 1584](symbols-0175.md#sym-174336)

<a id="sym-174336"></a>

## MaterialValidationLibrary::GetPropertyCount

Plugins/Editor/MaterialValidation/Source/Private/MaterialValidationLibrary.cpp, строка 1582 · function

```
int32 MaterialValidationLibrary::GetPropertyCount(FMaterialDatabaseAssetHierarchyInfo const & InInfo)
```

AST · строки 1582–1585

```
1584 Возвращает UE_ARRAY_COUNT(StaticPropertyInfos) + MATUSAGE_MAX + InInfo.StaticSwitchNames.Num() + InInfo.ComponentMaskNames.Num()
```

<a id="sym-174337"></a>

## MaterialValidationLibrary::GetPackedBit

Plugins/Editor/MaterialValidation/Source/Private/MaterialValidationLibrary.cpp, строка 1588 · function

```
bool MaterialValidationLibrary::GetPackedBit(TConstArrayView<uint32> InArray,int32 Index)
```

AST · строки 1588–1593

```
1590 Объявляет — const uint32 BitArrayIndex = (uint32)Index / 32;
1591 Объявляет — const uint32 BitIndex = (uint32)Index % 32;
1592 Возвращает InArray.IsValidIndex(BitArrayIndex) && (InArray[BitArrayIndex] & (1u << BitIndex)) != 0
```

<a id="sym-174338"></a>

## MaterialValidationLibrary::GetPackedNibble

Plugins/Editor/MaterialValidation/Source/Private/MaterialValidationLibrary.cpp, строка 1596 · function

```
uint32 MaterialValidationLibrary::GetPackedNibble(TConstArrayView<uint32> InArray,int32 Index)
```

AST · строки 1596–1601

```
1598 Объявляет — const uint32 BitArrayIndex = Index / 8;
1599 Объявляет — const uint32 BitIndex = (Index * 4) % 32;
1600 Возвращает InArray.IsValidIndex(BitArrayIndex) ? (InArray[BitArrayIndex] >> BitIndex) & 0xf : 0u
```

<a id="sym-174339"></a>

## MaterialValidationLibrary::FormatComponentMask

Plugins/Editor/MaterialValidation/Source/Private/MaterialValidationLibrary.cpp, строка 1604 · function

```
FString MaterialValidationLibrary::FormatComponentMask(uint32 InValue)
```

AST · строки 1604–1612

```
1606 Объявляет — TStringBuilder<8> RGBA;
1607 Вызывает RGBA.AppendChar(InValue & 1 ? 'R' : '_')
1608 Вызывает RGBA.AppendChar(InValue & 2 ? 'G' : '_')
1609 Вызывает RGBA.AppendChar(InValue & 4 ? 'B' : '_')
1610 Вызывает RGBA.AppendChar(InValue & 8 ? 'A' : '_')
1611 Возвращает *RGBA
```

<a id="sym-174340"></a>

## MaterialValidationLibrary::GetPropertyValuesFromAssetData

Plugins/Editor/MaterialValidation/Source/Private/MaterialValidationLibrary.cpp, строка 1616 · function

```
void MaterialValidationLibrary::GetPropertyValuesFromAssetData(FMaterialDatabaseAssetHierarchyInfo const & InInfo,FMaterialValidationAssetData_MaterialInstance const & AssetData,TArray<FMaterialDatabaseAssetPropertyValue> & OutValues)
```

AST · строки 1616–1673

```
1621 Объявляет — const int32 PropertyCount = MaterialValidationLibrary::GetPropertyCount(InInfo);
1622 Вызывает OutValues.Reset(PropertyCount)
1624 Перебор — for (FMaterialInstanceStaticPropertyInfo const& PropInfo : StaticPropertyInfos)
1626   Вызывает OutValues.Add({ .Value = PropInfo.GetPropertyValueAsStringFunction(AssetData.StaticProperties), .bIsModifiedFromParent = PropInfo.GetIsPropertyModifiedFunction(AssetData.StaticPropertyOverrideFlags) })
1631 Цикл — for (int32 Index = 0; Index < MATUSAGE_MAX; ++Index)
1633   Объявляет — const bool bValue = (AssetData.StaticProperties.UsageFlags & (1u << Index)) != 0;
1634   Объявляет — const bool bModified = (AssetData.StaticPropertyOverrideFlags.Override_UsageFlags & (1u << Index)) != 0;
1635   Вызывает OutValues.Add({ .Value = bValue ? TEXT("1") : TEXT("0"), .bIsModifiedFromParent = bModified })
1638 Цикл — for (int32 Index = 0; Index < InInfo.StaticSwitchNames.Num(); ++Index)
1640   Объявляет — const uint32 BitArrayIndex = (uint32)Index / 32;
1641   Объявляет — const uint32 BitIndex = (uint32)Index % 32;
1643   Если (ensure(AssetData.StaticSwitchOverrideValues.IsValidIndex(BitArrayIndex) && AssetData.StaticSwitchOverrideMask.IsValidIndex(BitArrayIndex)))
1645     Объявляет — const bool bValue = (AssetData.StaticSwitchOverrideValues[BitArrayIndex] & (1u << BitIndex)) != 0;
1646     Объявляет — const bool bModified = (AssetData.StaticSwitchOverrideMask[BitArrayIndex] & (1u << BitIndex)) != 0;
1647     Вызывает OutValues.Add({ .Value = bValue ? TEXT("1") : TEXT("0"), .bIsModifiedFromParent = bModified })
1649   Иначе
1652     Вызывает OutValues.Add({ .Value = TEXT("?"), .bIsModifiedFromParent = false })
1656 Цикл — for (int32 Index = 0; Index < InInfo.ComponentMaskNames.Num(); ++Index)
1658   Объявляет — const uint32 BitArrayIndex = Index / 8;
1659   Объявляет — const uint32 BitIndex = (Index * 4) % 32;
1661   Если (ensure(AssetData.ComponentMaskOverrideValues.IsValidIndex(BitArrayIndex) && AssetData.ComponentMaskOverrideMask.IsValidIndex(BitArrayIndex)))
1663     Объявляет — const uint32 Value = (AssetData.ComponentMaskOverrideValues[BitArrayIndex] >> BitIndex) & 0xf;
1664     Объявляет — const bool bModified = ((AssetData.ComponentMaskOverrideMask[BitArrayIndex] >> BitIndex) & 0xf) != 0;
1665     Вызывает OutValues.Add({ .Value = MaterialValidationLibrary::FormatComponentMask(Value), .bIsModifiedFromParent = bModified })
1667   Иначе
1670     Вызывает OutValues.Add({ .Value = TEXT("?"), .bIsModifiedFromParent = false })
```

<a id="sym-174341"></a>

## UMaterialValidationLibrary::GetMaterialProperties

Plugins/Editor/MaterialValidation/Source/Private/MaterialValidationLibrary.cpp, строка 1677 · function

```
void UMaterialValidationLibrary::GetMaterialProperties(FMaterialDatabaseAssetHierarchyInfo const & InInfo,TArray<FMaterialDatabaseAssetPropertyDesc> & OutProperties)
```

AST · строки 1677–1698

```
1679 Объявляет — const int32 PropertyCount = MaterialValidationLibrary::GetPropertyCount(InInfo);
1680 Вызывает OutProperties.Reset(PropertyCount)
1682 Перебор — for (MaterialValidationLibrary::FMaterialInstanceStaticPropertyInfo const& StaticPropertyInfo : MaterialValidationLibrary::StaticPropertyInfos)
1684   Вызывает OutProperties.Add({ .Id = StaticPropertyInfo.PropertyId, .Name = StaticPropertyInfo.PropertyName, .Category = EMaterialPropertyCategory::StaticProperty })
1686 Цикл — for (int32 Index = 0; Index < MATUSAGE_MAX; ++Index)
1688   Вызывает OutProperties.Add({ .Id = MaterialValidationLibrary::UsageFlagPropertyIds[Index], .Name = FName(*UMaterialInterface::GetUsageName((EMaterialUsage)Index)), .Category = EMaterialPropertyCategory::UsageFlag})
1690 Перебор — for (const FName Name : InInfo.StaticSwitchNames)
1692   Вызывает OutProperties.Add({ .Id = Name, .Name = Name, .Category = EMaterialPropertyCategory::StaticSwitch})
1694 Перебор — for (const FName Name : InInfo.ComponentMaskNames)
1696   Вызывает OutProperties.Add({ .Id = Name, .Name = Name, .Category = EMaterialPropertyCategory::ComponentMask })
```

<a id="sym-174342"></a>

## UMaterialValidationLibrary::GetMaterialPropertyValues

Plugins/Editor/MaterialValidation/Source/Private/MaterialValidationLibrary.cpp, строка 1700 · function

```
void UMaterialValidationLibrary::GetMaterialPropertyValues(FMaterialDatabaseAssetHierarchyInfo const & InInfo,int32 InMaterialIndex,TArray<FMaterialDatabaseAssetPropertyValue> & OutValues)
```

AST · строки 1700–1709

```
1702 Если (!ensure(InInfo.MaterialAssetDatas.IsValidIndex(InMaterialIndex)))
1704   Вызывает OutValues.Reset()
1705   Завершает вызов без значения
1708 Вызывает MaterialValidationLibrary::GetPropertyValuesFromAssetData(InInfo, InInfo.MaterialAssetDatas[InMaterialIndex], OutValues)
```

<a id="sym-174343"></a>

## UMaterialValidationLibrary::GetMaterialPropertyValues

Plugins/Editor/MaterialValidation/Source/Private/MaterialValidationLibrary.cpp, строка 1711 · function

```
void UMaterialValidationLibrary::GetMaterialPropertyValues(FMaterialDatabaseAssetHierarchyInfo const & InInfo,UMaterialInstanceConstant * InMaterialInstance,TArray<FMaterialDatabaseAssetPropertyValue> & OutValues)
```

AST · строки 1711–1733

```
1713 Вызывает OutValues.Reset()
1715 Если (InMaterialInstance == nullptr)
1717   Завершает вызов без значения
1720 Объявляет — UMaterial* const BaseMaterial = InMaterialInstance->GetMaterial();
1721 Если (BaseMaterial == nullptr)
1723   Завершает вызов без значения
1726 Объявляет — MaterialValidationLibrary::FMaterialPermutationData PermutationData;
1727 Вызывает MaterialValidationLibrary::BuildPermutationData(*BaseMaterial, PermutationData)
1729 Объявляет — FMaterialValidationAssetData_MaterialInstance AssetData;
1730 Вызывает MaterialValidationLibrary::GetAssetData(*InMaterialInstance, PermutationData, AssetData)
1732 Вызывает MaterialValidationLibrary::GetPropertyValuesFromAssetData(InInfo, AssetData, OutValues)
```

<a id="sym-174344"></a>

## MaterialValidationLibrary::AddDiffIfChanged

Plugins/Editor/MaterialValidation/Source/Private/MaterialValidationLibrary.cpp, строка 1741 · function

```
void MaterialValidationLibrary::AddDiffIfChanged(FName InName,EMaterialPropertyCategory InCategory,FString const & InOldValue,FString const & InNewValue,TArray<FMaterialInstancePropertyDiff> & InOutDiffs)
```

AST · строки 1741–1747

```
1743 Если (InOldValue != InNewValue)
1745   Вызывает InOutDiffs.Add({ .PropertyName = InName, .Category = InCategory, .OldValue = InOldValue, .NewValue = InNewValue })
```

<a id="sym-174345"></a>

## MaterialValidationLibrary::BuildStaticPropertyDiff

Plugins/Editor/MaterialValidation/Source/Private/MaterialValidationLibrary.cpp, строка 1750 · function

```
void MaterialValidationLibrary::BuildStaticPropertyDiff(FStaticPermutationProperties const & InOld,FStaticPermutationProperties const & InNew,TArray<FMaterialInstancePropertyDiff> & InOutDiffs)
```

AST · строки 1750–1764

```
1755 Перебор — for (MaterialValidationLibrary::FMaterialInstanceStaticPropertyInfo const& StaticPropertyInfo : StaticPropertyInfos)
1757   Вызывает AddDiffIfChanged( StaticPropertyInfo.PropertyName, EMaterialPropertyCategory::StaticProperty, StaticPropertyInfo.GetPropertyValueAsStringFunction(InOld), StaticPropertyInfo.GetPropertyValueAsStringFunction(InNew), InOutDiffs)
```

<a id="sym-174346"></a>

## MaterialValidationLibrary::BuildStaticPropertyDiff

Plugins/Editor/MaterialValidation/Source/Private/MaterialValidationLibrary.cpp, строка 1767 · function

```
void MaterialValidationLibrary::BuildStaticPropertyDiff(FStaticPermutationProperties const & InOld,FStaticPermutationProperties const & InNew,FStaticPermutationPropertyOverrideFlags const & InOldOverrideFlags,FStaticPermutationPropertyOverrideFlags const & InNewOverrideFlags,TArray<FMaterialInstancePropertyDiff> & InOutDiffs)
```

AST · строки 1767–1785

```
1774 Перебор — for (MaterialValidationLibrary::FMaterialInstanceStaticPropertyInfo const& StaticPropertyInfo : StaticPropertyInfos)
1776   Объявляет — const bool bOldInherited = !StaticPropertyInfo.GetIsPropertyModifiedFunction(InOldOverrideFlags);
1777   Объявляет — const bool bNewInherited = !StaticPropertyInfo.GetIsPropertyModifiedFunction(InNewOverrideFlags);
1778   Вызывает AddDiffIfChanged( StaticPropertyInfo.PropertyName, EMaterialPropertyCategory::StaticProperty, bOldInherited ? GInheritedValueString : StaticPropertyInfo.GetPropertyValueAsStringFunction(InOld), bNewInherited ? GInheritedValueString : StaticPropertyInfo.GetPropertyValueAsStringFunction(InNew), InOutDiffs)
```

<a id="sym-174347"></a>

## MaterialValidationLibrary::BuildUsageFlagDiff

Plugins/Editor/MaterialValidation/Source/Private/MaterialValidationLibrary.cpp, строка 1788 · function

```
void MaterialValidationLibrary::BuildUsageFlagDiff(FStaticPermutationProperties const & InOld,FStaticPermutationProperties const & InNew,TArray<FMaterialInstancePropertyDiff> & InOutDiffs)
```

AST · строки 1788–1800

```
1793 Цикл — for (int32 Index = 0; Index < MATUSAGE_MAX; ++Index)
1795   Объявляет — const FName UsageName(*UMaterialInterface::GetUsageName((EMaterialUsage)Index));
1796   Объявляет — const FString OldValue = (InOld.UsageFlags & (1u << Index)) != 0 ? TEXT("1") : TEXT("0");
1797   Объявляет — const FString NewValue = (InNew.UsageFlags & (1u << Index)) != 0 ? TEXT("1") : TEXT("0");
1798   Вызывает AddDiffIfChanged(UsageName, EMaterialPropertyCategory::UsageFlag, OldValue, NewValue, InOutDiffs)
```

<a id="sym-174348"></a>

## MaterialValidationLibrary::BuildUsageFlagDiff

Plugins/Editor/MaterialValidation/Source/Private/MaterialValidationLibrary.cpp, строка 1803 · function

```
void MaterialValidationLibrary::BuildUsageFlagDiff(FStaticPermutationProperties const & InOld,FStaticPermutationProperties const & InNew,FStaticPermutationPropertyOverrideFlags const & InOldOverrideFlags,FStaticPermutationPropertyOverrideFlags const & InNewOverrideFlags,TArray<FMaterialInstancePropertyDiff> & InOutDiffs)
```

AST · строки 1803–1817

```
1810 Цикл — for (int32 Index = 0; Index < MATUSAGE_MAX; ++Index)
1812   Объявляет — const FName UsageName(*UMaterialInterface::GetUsageName((EMaterialUsage)Index));
1813   Объявляет — const FString OldValue = !(InOldOverrideFlags.Override_UsageFlags & (1u << Index)) ? GInheritedValueString : (InOld.UsageFlags & (1u << Index)) != 0 ? TEXT("1") : TEXT("0");
1814   Объявляет — const FString NewValue = !(InNewOverrideFlags.Override_UsageFlags & (1u << Index)) ? GInheritedValueString : (InNew.UsageFlags & (1u << Index)) != 0 ? TEXT("1") : TEXT("0");
1815   Вызывает AddDiffIfChanged(UsageName, EMaterialPropertyCategory::UsageFlag, OldValue, NewValue, InOutDiffs)
```

<a id="sym-174349"></a>

## MaterialValidationLibrary::BuildStaticSwitchDiff

Plugins/Editor/MaterialValidation/Source/Private/MaterialValidationLibrary.cpp, строка 1820 · function

```
void MaterialValidationLibrary::BuildStaticSwitchDiff(TConstArrayView<uint32> InOld,TConstArrayView<uint32> InNew,TConstArrayView<FName> InStaticSwitchNames,TArray<FMaterialInstancePropertyDiff> & InOutDiffs)
```

AST · строки 1820–1832

```
1826 Цикл — for (int32 Index = 0; Index < InStaticSwitchNames.Num(); ++Index)
1828   Объявляет — const FString OldValue = GetPackedBit(InOld, Index) ? TEXT("1") : TEXT("0");
1829   Объявляет — const FString NewValue = GetPackedBit(InNew, Index) ? TEXT("1") : TEXT("0");
1830   Вызывает AddDiffIfChanged(InStaticSwitchNames[Index], EMaterialPropertyCategory::StaticSwitch, OldValue, NewValue, InOutDiffs)
```

<a id="sym-174350"></a>

## MaterialValidationLibrary::BuildStaticSwitchDiff

Plugins/Editor/MaterialValidation/Source/Private/MaterialValidationLibrary.cpp, строка 1835 · function

```
void MaterialValidationLibrary::BuildStaticSwitchDiff(TConstArrayView<uint32> InOld,TConstArrayView<uint32> InNew,TConstArrayView<uint32> InOldOverrideMask,TConstArrayView<uint32> InNewOverrideMask,TConstArrayView<FName> InStaticSwitchNames,TArray<FMaterialInstancePropertyDiff> & InOutDiffs)
```

AST · строки 1835–1849

```
1843 Цикл — for (int32 Index = 0; Index < InStaticSwitchNames.Num(); ++Index)
1845   Объявляет — const FString OldValue = !GetPackedBit(InOldOverrideMask, Index) ? GInheritedValueString : GetPackedBit(InOld, Index) ? TEXT("1") : TEXT("0");
1846   Объявляет — const FString NewValue = !GetPackedBit(InNewOverrideMask, Index) ? GInheritedValueString : GetPackedBit(InNew, Index) ? TEXT("1") : TEXT("0");
1847   Вызывает AddDiffIfChanged(InStaticSwitchNames[Index], EMaterialPropertyCategory::StaticSwitch, OldValue, NewValue, InOutDiffs)
```

<a id="sym-174351"></a>

## MaterialValidationLibrary::BuildComponentMaskDiff

Plugins/Editor/MaterialValidation/Source/Private/MaterialValidationLibrary.cpp, строка 1852 · function

```
void MaterialValidationLibrary::BuildComponentMaskDiff(TConstArrayView<uint32> InOld,TConstArrayView<uint32> InNew,TConstArrayView<FName> InComponentMaskNames,TArray<FMaterialInstancePropertyDiff> & InOutDiffs)
```

AST · строки 1852–1864

```
1858 Цикл — for (int32 Index = 0; Index < InComponentMaskNames.Num(); ++Index)
1860   Объявляет — const FString OldValue = FormatComponentMask(GetPackedNibble(InOld, Index));
1861   Объявляет — const FString NewValue = FormatComponentMask(GetPackedNibble(InNew, Index));
1862   Вызывает AddDiffIfChanged(InComponentMaskNames[Index], EMaterialPropertyCategory::ComponentMask, OldValue, NewValue, InOutDiffs)
```

<a id="sym-174352"></a>

## MaterialValidationLibrary::BuildComponentMaskDiff

Plugins/Editor/MaterialValidation/Source/Private/MaterialValidationLibrary.cpp, строка 1867 · function

```
void MaterialValidationLibrary::BuildComponentMaskDiff(TConstArrayView<uint32> InOld,TConstArrayView<uint32> InNew,TConstArrayView<uint32> InOldOverrideMask,TConstArrayView<uint32> InNewOverrideMask,TConstArrayView<FName> InComponentMaskNames,TArray<FMaterialInstancePropertyDiff> & InOutDiffs)
```

AST · строки 1867–1881

```
1875 Цикл — for (int32 Index = 0; Index < InComponentMaskNames.Num(); ++Index)
1877   Объявляет — const FString OldValue = !GetPackedNibble(InOldOverrideMask, Index) ? GInheritedValueString : FormatComponentMask(GetPackedNibble(InOld, Index));
1878   Объявляет — const FString NewValue = !GetPackedNibble(InNewOverrideMask, Index) ? GInheritedValueString : FormatComponentMask(GetPackedNibble(InNew, Index));
1879   Вызывает AddDiffIfChanged(InComponentMaskNames[Index], EMaterialPropertyCategory::ComponentMask, OldValue, NewValue, InOutDiffs)
```

<a id="sym-174353"></a>

## MaterialValidationLibrary::BuildBaseMaterialPropertyDiff

Plugins/Editor/MaterialValidation/Source/Private/MaterialValidationLibrary.cpp, строка 1884 · function

```
void MaterialValidationLibrary::BuildBaseMaterialPropertyDiff(FMaterialValidationAssetData_Material const & InOldData,FMaterialValidationAssetData_Material const & InNewData,TConstArrayView<FName> InStaticSwitchNames,TConstArrayView<FName> InComponentMaskNames,TArray<FMaterialInstancePropertyDiff> & OutDiffs)
```

AST · строки 1884–1916

```
1891 Вызывает BuildStaticPropertyDiff(InOldData.StaticProperties, InNewData.StaticProperties, OutDiffs)
1892 Вызывает BuildUsageFlagDiff(InOldData.StaticProperties, InNewData.StaticProperties, OutDiffs)
1895 Если (InOldData.StaticPropertyLayoutHash == InNewData.StaticPropertyLayoutHash)
1897   Вызывает BuildStaticSwitchDiff(InOldData.StaticSwitchValues, InNewData.StaticSwitchValues, InStaticSwitchNames, OutDiffs)
1898   Вызывает BuildComponentMaskDiff(InOldData.ComponentMaskValues, InNewData.ComponentMaskValues, InComponentMaskNames, OutDiffs)
1900 Иначе
1902   Вызывает OutDiffs.Add({ .PropertyName = "Static Parameter Layout", .OldValue = FString::Printf(TEXT("0x%08X"), InOldData.StaticPropertyLayoutHash), .NewValue = FString::Printf(TEXT("0x%08X"), InNewData.StaticPropertyLayoutHash) })
1909 Если (InOldData.MaterialLayerHash != InNewData.MaterialLayerHash)
1911   Вызывает OutDiffs.Add({ .PropertyName = "Material Layer", .OldValue = FString::Printf(TEXT("0x%08X"), InOldData.MaterialLayerHash), .NewValue = FString::Printf(TEXT("0x%08X"), InNewData.MaterialLayerHash) })
```

<a id="sym-174354"></a>

## MaterialValidationLibrary::BuildInstancePropertyDiff

Plugins/Editor/MaterialValidation/Source/Private/MaterialValidationLibrary.cpp, строка 1922 · function

```
void MaterialValidationLibrary::BuildInstancePropertyDiff(FMaterialValidationAssetData_MaterialInstance const & InOldData,FMaterialValidationAssetData_MaterialInstance const & InNewData,TConstArrayView<FName> InStaticSwitchNames,TConstArrayView<FName> InComponentMaskNames,bool bLayoutsMatch,TArray<FMaterialInstancePropertyDiff> & OutDiffs)
```

AST · строки 1922–1948

```
1931 Вызывает BuildStaticPropertyDiff(InOldData.StaticProperties, InNewData.StaticProperties, InOldData.StaticPropertyOverrideFlags, InNewData.StaticPropertyOverrideFlags, OutDiffs)
1932 Вызывает BuildUsageFlagDiff(InOldData.StaticProperties, InNewData.StaticProperties, InOldData.StaticPropertyOverrideFlags, InNewData.StaticPropertyOverrideFlags, OutDiffs)
1935 Если (bLayoutsMatch)
1937   Вызывает BuildStaticSwitchDiff(InOldData.StaticSwitchOverrideValues, InNewData.StaticSwitchOverrideValues, InOldData.StaticSwitchOverrideMask, InNewData.StaticSwitchOverrideMask, InStaticSwitchNames, OutDiffs)
1938   Вызывает BuildComponentMaskDiff(InOldData.ComponentMaskOverrideValues, InNewData.ComponentMaskOverrideValues, InOldData.ComponentMaskOverrideMask, InNewData.ComponentMaskOverrideMask, InComponentMaskNames, OutDiffs)
1942 Если (InOldData.MaterialLayerHash != InNewData.MaterialLayerHash)
1944   Вызывает OutDiffs.Add({ .PropertyName = "Material Layer", .OldValue = FString::Printf(TEXT("0x%08X"), InOldData.MaterialLayerHash), .NewValue = FString::Printf(TEXT("0x%08X"), InNewData.MaterialLayerHash) })
```

<a id="sym-174355"></a>

## UMaterialValidationLibrary::GetMaterialValidationDescDiff

Plugins/Editor/MaterialValidation/Source/Private/MaterialValidationLibrary.cpp, строка 1952 · function

```
void UMaterialValidationLibrary::GetMaterialValidationDescDiff(UMaterialValidationGroup const * InGroupOld,UMaterialValidationGroup const * InGroupNew,FSoftObjectPath const & InBaseMaterialPath,bool bAllowAssetLoad,TArray<FMaterialInstanceDiffResult> & OutDiffs)
```

AST · строки 1952–2109

```
1959 Вызывает OutDiffs.Reset()
1961 Объявляет — FMaterialValidationDesc const* OldDesc = InGroupOld != nullptr ? MaterialValidationLibrary::FindMaterialDescFromSoftObjectPath(*InGroupOld, InBaseMaterialPath) : nullptr;
1962 Объявляет — FMaterialValidationDesc const* NewDesc = InGroupNew != nullptr ? MaterialValidationLibrary::FindMaterialDescFromSoftObjectPath(*InGroupNew, InBaseMaterialPath) : nullptr;
1964 Если (OldDesc == nullptr && NewDesc == nullptr)
1966   Завершает вызов без значения
1968 Иначе
1968   Если (OldDesc == nullptr && NewDesc != nullptr)
1970     Вызывает OutDiffs.Add({ .InstancePath = InBaseMaterialPath, .DiffType = EMaterialInstanceDiffType::Added })
1971     Завершает вызов без значения
1973   Иначе
1973     Если (OldDesc != nullptr && NewDesc == nullptr)
1975       Вызывает OutDiffs.Add({ .InstancePath = InBaseMaterialPath, .DiffType = EMaterialInstanceDiffType::Removed })
1976       Завершает вызов без значения
1980 Объявляет — TArray<FName> SwitchNames;
1981 Объявляет — TArray<FName> ComponentMaskNames;
1983 Объявляет — TSoftObjectPtr<UMaterial> BaseMaterialSoftPtr(InBaseMaterialPath);
1984 Объявляет — bool bFoundParameterNames = false;
1985 Если (bAllowAssetLoad || BaseMaterialSoftPtr.IsValid())
1987   Если (UMaterial const* BaseMaterial = BaseMaterialSoftPtr.LoadSynchronous())
1989     Объявляет — MaterialValidationLibrary::FMaterialPermutationData PermutationData;
1990     Вызывает MaterialValidationLibrary::BuildPermutationData(*BaseMaterial, PermutationData)
1993     Если (PermutationData.StaticPropertyLayoutHash == NewDesc->AssetData.StaticPropertyLayoutHash)
1995       Перебор — for (FMaterialParameterInfo const& Info : PermutationData.StaticSwitchParameterInfo)
1997         Вызывает SwitchNames.Add(Info.Name)
1999       Перебор — for (FMaterialParameterInfo const& Info : PermutationData.ComponentMaskParameterInfo)
2001         Вызывает ComponentMaskNames.Add(Info.Name)
2004       Записывает в bFoundParameterNames значение true
2010 Если (!bFoundParameterNames)
2013   Объявляет — static FName BaseName("StaticSwitch");
2014   Объявляет — const int32 MaxSwitchNum = FMath::Max(OldDesc->AssetData.StaticSwitchNum, NewDesc->AssetData.StaticSwitchNum);
2015   Цикл — for (int32 Index = 0; Index < MaxSwitchNum; ++Index)
2017     Вызывает SwitchNames.Add(FName(BaseName, Index))
2021   Объявляет — static const FName BaseName("ComponentMask");
2022   Объявляет — const int32 MaxComponentMaskNum = FMath::Max(OldDesc->AssetData.ComponentMaskNum, NewDesc->AssetData.ComponentMaskNum);
2023   Цикл — for (int32 Index = 0; Index < MaxComponentMaskNum; ++Index)
2025     Вызывает ComponentMaskNames.Add(FName(BaseName, Index))
2031 Объявляет — FMaterialInstanceDiffResult BaseDiff;
2032 Записывает в BaseDiff.InstancePath значение InBaseMaterialPath
2033 Вызывает MaterialValidationLibrary::BuildBaseMaterialPropertyDiff(OldDesc->AssetData, NewDesc->AssetData, SwitchNames, ComponentMaskNames, BaseDiff.PropertyDiffs)
2034 Если (BaseDiff.PropertyDiffs.Num())
2036   Записывает в BaseDiff.DiffType значение EMaterialInstanceDiffType::Modified
2037   Вызывает OutDiffs.Add(MoveTemp(BaseDiff))
2041 Объявляет — const bool bLayoutsMatch = OldDesc->AssetData.StaticPropertyLayoutHash == NewDesc->AssetData.StaticPropertyLayoutHash;
2043 Объявляет — TSet<FString> AllInstancePaths;
2044 Перебор — for (TPair<FString, int32> const& It : OldDesc->MaterialInstances)
2046   Вызывает AllInstancePaths.Add(It.Key)
2048 Перебор — for (TPair<FString, int32> const& It : NewDesc->MaterialInstances)
2050   Вызывает AllInstancePaths.Add(It.Key)
2053 Перебор — for (FString const& PathStr : AllInstancePaths)
2055   Объявляет — FSoftObjectPath InstancePath = MaterialValidationLibrary::ConvertStringPathToSoftObjectPath(PathStr);
2057   Объявляет — int32 const* OldIndexPtr = OldDesc->MaterialInstances.Find(PathStr);
2058   Если (OldIndexPtr == nullptr)
2060     Вызывает OutDiffs.Add({ .InstancePath = InstancePath, .DiffType = EMaterialInstanceDiffType::Added })
2061     Переходит к следующей итерации — continue;
2064   Объявляет — int32 const* NewIndexPtr = NewDesc->MaterialInstances.Find(PathStr);
2065   Если (NewIndexPtr == nullptr)
2067     Вызывает OutDiffs.Add({ .InstancePath = InstancePath, .DiffType = EMaterialInstanceDiffType::Removed })
2068     Переходит к следующей итерации — continue;
2071   Объявляет — auto GetInstanceData = [](FMaterialValidationDesc const& Desc, int32 Index, int32 SwitchArrayNum, int32 MaskArrayNum) -> FMaterialValidationAssetData_MaterialInstance { if (Index == INDEX_NONE) { FMaterialValidationAssetData_MaterialInstance Default; Default.StaticSwitchOverrideMask.SetNumZeroed(SwitchArrayNum); Default.StaticSwitchOverrideValues.SetNumZeroed(SwitchArrayNum); Default.ComponentMaskOverrideMask.SetNumZeroed(MaskArrayNum); Default.ComponentMaskOverrideValues.SetNumZeroed(MaskArrayNum); return Default; } if (Desc.MaterialInstanceAssetDatas.IsValidIndex(Index)) { return Desc.MaterialInstanceAssetDatas[Index]; } return FMaterialValidationAssetData_MaterialInstance{}; };
2089   Объявляет — const FMaterialValidationAssetData_MaterialInstance OldData = GetInstanceData(*OldDesc, *OldIndexPtr, OldDesc->AssetData.StaticSwitchValues.Num(), OldDesc->AssetData.ComponentMaskValues.Num());
2090   Объявляет — const FMaterialValidationAssetData_MaterialInstance NewData = GetInstanceData(*NewDesc, *NewIndexPtr, NewDesc->AssetData.StaticSwitchValues.Num(), NewDesc->AssetData.ComponentMaskValues.Num());
2092   Объявляет — FMaterialInstanceDiffResult InstanceDiff;
2093   Записывает в InstanceDiff.InstancePath значение InstancePath
2094   Вызывает MaterialValidationLibrary::BuildInstancePropertyDiff(OldData, NewData, SwitchNames, ComponentMaskNames, bLayoutsMatch, InstanceDiff.PropertyDiffs)
2096   Если (InstanceDiff.PropertyDiffs.Num())
2098     Записывает в InstanceDiff.DiffType значение EMaterialInstanceDiffType::Modified
2099     Вызывает OutDiffs.Add(MoveTemp(InstanceDiff))
2105 Вызывает Algo::StableSort(OutDiffs, [](FMaterialInstanceDiffResult const& A, FMaterialInstanceDiffResult const& B) { return static_cast<uint8>(A.DiffType) < static_cast<uint8>(B.DiffType); })
```

<a id="sym-174356"></a>

## UMaterialValidationLibrary::GetMaterialValidationDescDiff::__anonf67748df0202

Plugins/Editor/MaterialValidation/Source/Private/MaterialValidationLibrary.cpp, строка 2072 · function

```
FMaterialValidationAssetData_MaterialInstance UMaterialValidationLibrary::GetMaterialValidationDescDiff::__anonf67748df0202(FMaterialValidationDesc const& Desc, int32 Index, int32 SwitchArrayNum, int32 MaskArrayNum)
```

Лямбда AST · строки 2072–2087

```
2071 Захват лямбды — []
2073 Если (Index == INDEX_NONE)
2075   Объявляет — FMaterialValidationAssetData_MaterialInstance Default;
2076   Вызывает Default.StaticSwitchOverrideMask.SetNumZeroed(SwitchArrayNum)
2077   Вызывает Default.StaticSwitchOverrideValues.SetNumZeroed(SwitchArrayNum)
2078   Вызывает Default.ComponentMaskOverrideMask.SetNumZeroed(MaskArrayNum)
2079   Вызывает Default.ComponentMaskOverrideValues.SetNumZeroed(MaskArrayNum)
2080   Возвращает Default
2082 Если (Desc.MaterialInstanceAssetDatas.IsValidIndex(Index))
2084   Возвращает Desc.MaterialInstanceAssetDatas[Index]
2086 Возвращает FMaterialValidationAssetData_MaterialInstance{}
```

<a id="sym-174357"></a>

## UMaterialValidationLibrary::GetMaterialValidationDescDiff::__anonf67748df0302

Plugins/Editor/MaterialValidation/Source/Private/MaterialValidationLibrary.cpp, строка 2106 · function

```
UMaterialValidationLibrary::GetMaterialValidationDescDiff::__anonf67748df0302(FMaterialInstanceDiffResult const& A, FMaterialInstanceDiffResult const& B)
```

Лямбда AST · строки 2106–2108

```
2105 Захват лямбды — []
2107 Возвращает static_cast<uint8>(A.DiffType) < static_cast<uint8>(B.DiffType)
```

<a id="sym-174358"></a>

## UMaterialValidationLibrary::GetAllGroups

Plugins/Editor/MaterialValidation/Source/Private/MaterialValidationLibrary.h, строка 32 · prototype

```
void UMaterialValidationLibrary::GetAllGroups(TArray<UMaterialValidationGroup * > & OutGroups,bool bInSyncLoad)
```

[Разбор связанной реализации](symbols-0175.md#sym-174302)

Комментарий исходника

```
Get all configured Material Validation Groups.

@param OutGroups		The returned array of groups.
@param bInSyncLoad	Whether to sync load the group assets. When false we don't return unloaded group objects, but we do trigger async loading for them.
```

<a id="sym-174359"></a>

## UMaterialValidationLibrary::ResetGroup

Plugins/Editor/MaterialValidation/Source/Private/MaterialValidationLibrary.h, строка 40 · prototype

```
void UMaterialValidationLibrary::ResetGroup(UMaterialValidationGroup * InGroup)
```

[Разбор связанной реализации](symbols-0175.md#sym-174303)

Комментарий исходника

```
Remove all UMaterials from a Material Validation Group.

@param InGroup	The group to reset.
```

<a id="sym-174360"></a>

## UMaterialValidationLibrary::AddMissingMaterialsToGroup

Plugins/Editor/MaterialValidation/Source/Private/MaterialValidationLibrary.h, строка 50 · prototype

```
void UMaterialValidationLibrary::AddMissingMaterialsToGroup(UMaterialValidationGroup * InGroup)
```

[Разбор связанной реализации](symbols-0175.md#sym-174304)

Комментарий исходника

```
Add all UMaterials to the Material Validation Group which are found in its material search directories.
This will only add materials, and not remove existing ones.
Materials are not updated with their permutations, so that newly found materials will have no approved permutations.

@param InGroup	The group to add materials to.
```

<a id="sym-174361"></a>

## UMaterialValidationLibrary::RemoveInvalidMaterialsFromGroup

Plugins/Editor/MaterialValidation/Source/Private/MaterialValidationLibrary.h, строка 58 · prototype

```
void UMaterialValidationLibrary::RemoveInvalidMaterialsFromGroup(UMaterialValidationGroup * InGroup)
```

[Разбор связанной реализации](symbols-0175.md#sym-174305)

Комментарий исходника

```
Remove all UMaterials that no longer exist on disk from the Material Validation Group.

@param InGroup	The group to update.
```

<a id="sym-174362"></a>

## UMaterialValidationLibrary::UpdateMaterialPermutationsInGroup

Plugins/Editor/MaterialValidation/Source/Private/MaterialValidationLibrary.h, строка 66 · prototype

```
void UMaterialValidationLibrary::UpdateMaterialPermutationsInGroup(UMaterialValidationGroup * InGroup)
```

[Разбор связанной реализации](symbols-0175.md#sym-174306)

Комментарий исходника

```
Recalculate and reregister all existing permutations for all the existing materials in a Material Validation Group (can be slow to load and analyze the tree of material instances).

@param InGroup	The group to update.
```

<a id="sym-174363"></a>

## UMaterialValidationLibrary::ResolveAssetPath

Plugins/Editor/MaterialValidation/Source/Private/MaterialValidationLibrary.h, строка 75 · prototype

```
FSoftObjectPath UMaterialValidationLibrary::ResolveAssetPath(FString const & InAssetPath)
```

[Разбор связанной реализации](symbols-0175.md#sym-174307)

Комментарий исходника

```
Resolve a asset path string to a FSoftObjectPath while handling asset redirectors.

@param	InAssetPath		A asset path.

@returns	The FSoftObjectPath of the resolved asset.
```

<a id="sym-174364"></a>

## UMaterialValidationLibrary::IsMaterialInGroup

Plugins/Editor/MaterialValidation/Source/Private/MaterialValidationLibrary.h, строка 86 · prototype

```
void UMaterialValidationLibrary::IsMaterialInGroup(UMaterialValidationGroup const * InGroup,UMaterial * InMaterial,bool & bOutIsInGroupPath,bool & bOutIsInGroup)
```

[Разбор связанной реализации](symbols-0175.md#sym-174308)

Комментарий исходника

```
Get whether a material belongs to a group.

@param	InGroup				The group to use.
@param	InMaterial			The material to validate.
@param	bOutIsInGroupPath	Returns true if the material is in the validation group search path.
@param	bOutIsInGroup		Returns true if the material is in the validation group material list.
```

<a id="sym-174365"></a>

## UMaterialValidationLibrary::IsMaterialInstanceInGroup

Plugins/Editor/MaterialValidation/Source/Private/MaterialValidationLibrary.h, строка 97 · prototype

```
void UMaterialValidationLibrary::IsMaterialInstanceInGroup(UMaterialValidationGroup const * InGroup,UMaterialInstanceConstant * InMaterialInstance,bool & bOutMaterialInGroup,bool & bOutMaterialPermutationInGroup)
```

[Разбор связанной реализации](symbols-0175.md#sym-174309)

Комментарий исходника

```
Get whether a material instance belongs to the group and whether it has a known permutation.

@param	InGroup							The group to use.
@param	InMaterialInstance				The material instance to validate.
@param	bOutMaterialInGroup				Returns true if the base material is in the validation group material list.
@param	bOutMaterialPermutationInGroup	Returns true if the material instance permutation is in the permutation list.
```

<a id="sym-174366"></a>

## UMaterialValidationLibrary::GetShaderCount

Plugins/Editor/MaterialValidation/Source/Private/MaterialValidationLibrary.h, строка 108 · prototype

```
int32 UMaterialValidationLibrary::GetShaderCount(UMaterialValidationGroup const * InGroup,UMaterial * InMaterial)
```

[Разбор связанной реализации](symbols-0175.md#sym-174310)

Комментарий исходника

```
Get the number of shaders used by all permutations of a base material using only the information stored in the group.

@param	InGroup					The group to use.
@param	InMaterial				The base material to evaluate.

@returns	The total number of shaders calculated at the last time we updated the group.
```

<a id="sym-174367"></a>

## UMaterialValidationLibrary::GetModifiedShaderCount

Plugins/Editor/MaterialValidation/Source/Private/MaterialValidationLibrary.h, строка 123 · prototype

```
int32 UMaterialValidationLibrary::GetModifiedShaderCount(UMaterialValidationGroup const * InGroup,UMaterial * InMaterial,TArray<UMaterialInterface * > const & InModifiedObjects,TArray<UMaterialInterface * > const & InReplacementObjects,bool bForceLoadObjects=false)
```

[Разбор связанной реализации](symbols-0175.md#sym-174311)

Комментарий исходника

```
Get the number of shaders used by all permutations of a base material taking into account local changes in the materials.

@param	InGroup					The group to use.
@param	InMaterial				The base material to evaluate.
@param	InModifiedObjects		An array of loaded material objects that should be used instead of the corresponding stored database values when evaluating permutations.
@param	InReplacementObjects	An array of loaded material objects in sync with InModifiedObjects. When the corresponding array item exists and is valid it is used to replace 
								the object in InModifiedObjects when evaluation permutations. This can be used to evaluate the impact of using a different object.
@param	bForceLoadObjects		When true, any hierarchy asset not already in memory is synchronously loaded from disk.

@returns	The total number of shaders. This value is the best estimate that we can give without triggering asset loads if bForceLoad=false.
```

<a id="sym-174368"></a>

## UMaterialValidationLibrary::GetMaterialHierarchyInfo

Plugins/Editor/MaterialValidation/Source/Private/MaterialValidationLibrary.h, строка 138 · prototype

```
void UMaterialValidationLibrary::GetMaterialHierarchyInfo(UMaterialValidationGroup const * InGroup,FSoftObjectPath const & InBaseMaterialPath,FMaterialDatabaseAssetHierarchyInfo & OutInfo)
```

[Разбор связанной реализации](symbols-0175.md#sym-174313)

Комментарий исходника

```
Get all of the material instance data for a single material hierarchy.

@param	InGroup				The group to use.
@param	InBaseMaterialPath	The path of the base material to evaluate.
@param	OutInfo				Returnsa an object containing all of the material instance data.
```

<a id="sym-174369"></a>

## UMaterialValidationLibrary::GetMaterialProperties

Plugins/Editor/MaterialValidation/Source/Private/MaterialValidationLibrary.h, строка 147 · prototype

```
void UMaterialValidationLibrary::GetMaterialProperties(FMaterialDatabaseAssetHierarchyInfo const & InInfo,TArray<FMaterialDatabaseAssetPropertyDesc> & OutProperties)
```

[Разбор связанной реализации](symbols-0175.md#sym-174341)

Комментарий исходника

```
Get all the material properties for a material hierarchy.

@param	InInfo			The full hierarchy info. This is typically resolved by first calling GetMaterialHierarchyInfo().
@param	OutProperties	Returns an array of property descriptions.
```

<a id="sym-174370"></a>

## UMaterialValidationLibrary::GetMaterialPropertyValues

Plugins/Editor/MaterialValidation/Source/Private/MaterialValidationLibrary.h, строка 157 · prototype

```
void UMaterialValidationLibrary::GetMaterialPropertyValues(FMaterialDatabaseAssetHierarchyInfo const & InInfo,int32 InMaterialIndex,TArray<FMaterialDatabaseAssetPropertyValue> & OutValues)
```

[Разбор связанной реализации](symbols-0175.md#sym-174342)

Комментарий исходника

```
Get all the material property values for a material instance in a material hierarchy.

@param	InInfo			The full hierarchy info. This is typically resolved by first calling GetMaterialHierarchyInfo().
@param	InMaterialIndex	The index of the material instance in the hierarchy. The instances are in the order defined by FMaterialDatabaseAssetHierarchyInfo::MaterialPaths.
@param	OutValues		Returns an array of property values, one for each of the material properties as returned by GetProperties().
```

<a id="sym-174371"></a>

## UMaterialValidationLibrary::GetMaterialPropertyValues

Plugins/Editor/MaterialValidation/Source/Private/MaterialValidationLibrary.h, строка 167 · prototype

```
void UMaterialValidationLibrary::GetMaterialPropertyValues(FMaterialDatabaseAssetHierarchyInfo const & InInfo,UMaterialInstanceConstant * InMaterialInstance,TArray<FMaterialDatabaseAssetPropertyValue> & OutValues)
```

[Разбор связанной реализации](symbols-0175.md#sym-174343)

Комментарий исходника

```
Get all the currently edited material property values for a live, possibly unsaved, material instance object.
The property layout (switch and mask names) is taken from InInfo and must be for the same base material.

@param	InInfo				The full hierarchy info for the base material (from GetMaterialHierarchyInfo()).
@param	InMaterialInstance	The material instance object to read values from.
@param	OutValues			Returns an array of property values, one for each of the material properties as returned by GetProperties().
```

<a id="sym-174372"></a>

## UMaterialValidationLibrary::GetMaterialValidationDescDiff

Plugins/Editor/MaterialValidation/Source/Private/MaterialValidationLibrary.h, строка 181 · prototype

```
void UMaterialValidationLibrary::GetMaterialValidationDescDiff(UMaterialValidationGroup const * InGroupOld,UMaterialValidationGroup const * InGroupNew,FSoftObjectPath const & InBaseMaterialPath,bool bAllowAssetLoad,TArray<FMaterialInstanceDiffResult> & OutDiffs)
```

[Разбор связанной реализации](symbols-0175.md#sym-174355)

Комментарий исходника

```
Get the diff between two versions of a UMaterialValidationGroup for a single base material.
Compares the raw stored data. There is no asset registry dependency and it works for deleted instances.
The first entry in OutDiffs always contains the base material entry if it changed.

@param	InGroupOld				The older version of the group for comparison.
@param	InGroupNew				The newer version of the group for comparison.
@param	InBaseMaterialPath		The path of the base material to find in the groups and diff.
@param	bAllowAssetLoad			If true then the base UMaterial is loaded to resolve static parameter names. If false then static parameters are given generic names.
@param	OutDiffs				Returns one entry per changed material instance. Empty if no differences found.
```

<a id="sym-174373"></a>

## DEFINE_LOG_CATEGORY

Plugins/Editor/MaterialValidation/Source/Private/MaterialValidationModule.cpp, строка 17 · prototype

```
DEFINE_LOG_CATEGORY(LogMaterialValidation)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-174374"></a>

## FMaterialValidationModule::StartupModule

Plugins/Editor/MaterialValidation/Source/Private/MaterialValidationModule.cpp, строка 19 · function

```
void FMaterialValidationModule::StartupModule()
```

AST · строки 19–34

```
21 Если (FModuleManager::Get().IsModuleLoaded("PropertyEditor"))
23   Объявляет — FPropertyEditorModule& Module = FModuleManager::GetModuleChecked<FPropertyEditorModule>("PropertyEditor");
24   Вызывает Module.RegisterCustomClassLayout( UDataValidationSettings::StaticClass()->GetFName(), FOnGetDetailCustomizationInstance::CreateStatic(&FDataValidationSettingsCustomization::MakeInstance))
32 Вызывает FEditorDelegates::OnEditorInitialized.AddRaw(this, &FMaterialValidationModule::OnEditorInitialized)
33 Вызывает FEditorDelegates::OnEditorPreExit.AddRaw(this, &FMaterialValidationModule::OnEditorPreExit)
```

<a id="sym-174375"></a>

## FMaterialValidationModule::OnEditorInitialized

Plugins/Editor/MaterialValidation/Source/Private/MaterialValidationModule.cpp, строка 36 · function

```
void FMaterialValidationModule::OnEditorInitialized(double Duration)
```

AST · строки 36–54

```
38 Если (GEditor != nullptr)
40   Если (UMaterialEditorValidationSubsystem* Subsystem = GEditor->GetEditorSubsystem<UMaterialEditorValidationSubsystem>())
42     Объявляет — UMaterialEditorValidatorBase* Validator = NewObject<UMaterialEditorValidator_Permutation>();
43     Вызывает Subsystem->AddValidator(Validator)
44     Вызывает MaterialEditorValidators.Add(Validator)
47   Если (UEditorValidatorSubsystem* Subsystem = GEditor->GetEditorSubsystem<UEditorValidatorSubsystem>())
49     Объявляет — UEditorValidatorBase* Validator = NewObject<UEditorValidator_MaterialPermutation>();
50     Вызывает Subsystem->AddValidator(Validator)
51     Вызывает EditorValidators.Add(Validator)
```

<a id="sym-174376"></a>

## FMaterialValidationModule::OnEditorPreExit

Plugins/Editor/MaterialValidation/Source/Private/MaterialValidationModule.cpp, строка 56 · function

```
void FMaterialValidationModule::OnEditorPreExit()
```

AST · строки 56–82

```
58 Если (GEditor != nullptr)
60   Если (UMaterialEditorValidationSubsystem* Subsystem = GEditor->GetEditorSubsystem<UMaterialEditorValidationSubsystem>())
62     Перебор — for (TWeakObjectPtr<UMaterialEditorValidatorBase>& Validator : MaterialEditorValidators)
64       Если (Validator.IsValid())
66         Вызывает Subsystem->RemoveValidator(Validator.Get())
71   Если (UEditorValidatorSubsystem* Subsystem = GEditor->GetEditorSubsystem<UEditorValidatorSubsystem>())
73     Перебор — for (TWeakObjectPtr<UEditorValidatorBase>& Validator : EditorValidators)
75       Если (Validator.IsValid())
77         Вызывает Subsystem->RemoveValidator(Validator.Get())
```

<a id="sym-174377"></a>

## FMaterialValidationModule::ShutdownModule

Plugins/Editor/MaterialValidation/Source/Private/MaterialValidationModule.cpp, строка 84 · function

```
void FMaterialValidationModule::ShutdownModule()
```

AST · строки 84–94

```
86 Если (FModuleManager::Get().IsModuleLoaded("PropertyEditor"))
88   Объявляет — FPropertyEditorModule& Module = FModuleManager::GetModuleChecked<FPropertyEditorModule>("PropertyEditor");
89   Вызывает Module.UnregisterCustomClassLayout(UDataValidationSettings::StaticClass()->GetFName())
92 Вызывает FEditorDelegates::OnEditorInitialized.RemoveAll(this)
93 Вызывает FEditorDelegates::OnEditorPreExit.RemoveAll(this)
```

<a id="sym-174378"></a>

## FMaterialValidationModule::OpenSimilarityBrowser

Plugins/Editor/MaterialValidation/Source/Private/MaterialValidationModule.cpp, строка 96 · function

```
TSharedPtr<SWindow> FMaterialValidationModule::OpenSimilarityBrowser(UMaterialInterface & MaterialInterface)
```

AST · строки 96–130

```
98 Объявляет — UMaterial* BaseMaterial = MaterialInterface.GetMaterial();
99 Если (!BaseMaterial)
101   Вызывает UE_LOGF(LogMaterialValidation, Error, "Unable to get Material from %ls", *MaterialInterface.GetName())
102   Возвращает TSharedPtr<SWindow>()
106 Объявляет — UMaterialValidationGroup* TargetGroup = nullptr;
108 Объявляет — TArray<UMaterialValidationGroup*> AllGroups;
109 Вызывает UMaterialValidationLibrary::GetAllGroups(AllGroups, /*bSyncLoad=*/true)
111 Перебор — for (UMaterialValidationGroup* Group : AllGroups)
113   Объявляет — bool bInGroupPath = false, bInGroup = false;
114   Вызывает UMaterialValidationLibrary::IsMaterialInGroup(Group, BaseMaterial, bInGroupPath, bInGroup)
115   Если (bInGroup)
117     Записывает в TargetGroup значение Group
118     Выходит из ближайшего цикла или switch — break;
123 Если (!TargetGroup)
125   Вызывает UE_LOGF(LogMaterialValidation, Error, "Unable to find a validation group for material %ls", *MaterialInterface.GetName())
126   Возвращает TSharedPtr<SWindow>()
129 Возвращает SMaterialInstanceSimilarityBrowser::CreateWindow(TargetGroup, FSoftObjectPath(BaseMaterial), Cast<UMaterialInstanceConstant>(&MaterialInterface))
```

<a id="sym-174379"></a>

## MaterialValidation::CollectChildren

Plugins/Editor/MaterialValidation/Source/Private/MaterialValidationSimilarityBrowser.cpp, строка 38 · function

```
void MaterialValidation::CollectChildren(FSoftObjectPath const & InParentPath,TSet<FSoftObjectPath> & OutPaths)
```

AST · строки 38–72

```
40 Объявляет — IAssetRegistry* const Registry = IAssetRegistry::Get();
41 Если (!Registry)
43   Завершает вызов без значения
46 Объявляет — TArray<FAssetIdentifier> Referencers;
47 Вызывает Registry->GetReferencers( FAssetIdentifier(FName(*InParentPath.GetLongPackageName())), Referencers, UE::AssetRegistry::EDependencyCategory::Package)
52 Перебор — for (FAssetIdentifier const& RefId : Referencers)
54   Объявляет — TArray<FAssetData> Assets;
55   Вызывает Registry->GetAssetsByPackageName(RefId.PackageName, Assets)
57   Перебор — for (FAssetData const& AssetData : Assets)
59     Если (AssetData.AssetClassPath != UMaterialInstanceConstant::StaticClass()->GetClassPathName())
61       Переходит к следующей итерации — continue;
64     Объявляет — bool bAlreadyInSet = false;
65     Вызывает OutPaths.Add(AssetData.GetSoftObjectPath(), &bAlreadyInSet)
66     Если (!bAlreadyInSet)
68       Вызывает CollectChildren(AssetData.GetSoftObjectPath(), OutPaths)
```

<a id="sym-174380"></a>

## MaterialValidation::FSimilarityBrowserSettingsCustomization::FSimilarityBrowserSettingsCustomization

Plugins/Editor/MaterialValidation/Source/Private/MaterialValidationSimilarityBrowser.cpp, строка 89 · function

```
MaterialValidation::FSimilarityBrowserSettingsCustomization::FSimilarityBrowserSettingsCustomization(TWeakObjectPtr<USimilarityBrowserSettings> InSettings)
```

AST · строки 89–91

```
90 Инициализирует — : WeakSettings(InSettings)
91 Пустое тело функции.
```

<a id="sym-174381"></a>

## MaterialValidation::FSimilarityBrowserSettingsCustomization::MakeInstance

Plugins/Editor/MaterialValidation/Source/Private/MaterialValidationSimilarityBrowser.cpp, строка 93 · function

```
TSharedRef<IDetailCustomization> MaterialValidation::FSimilarityBrowserSettingsCustomization::MakeInstance(TWeakObjectPtr<USimilarityBrowserSettings> InSettings)
```

AST · строки 93–96

```
95 Возвращает MakeShared<FSimilarityBrowserSettingsCustomization>(InSettings)
```

<a id="sym-174382"></a>

## MaterialValidation::FSimilarityBrowserSettingsCustomization::CustomizeDetails

Plugins/Editor/MaterialValidation/Source/Private/MaterialValidationSimilarityBrowser.cpp, строка 98 · function

```
void MaterialValidation::FSimilarityBrowserSettingsCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 98–121

```
100 Объявляет — TSharedRef<IPropertyHandle> BaseMaterialHandle = DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(USimilarityBrowserSettings, BaseMaterial));
101 Объявляет — TSharedRef<IPropertyHandle> InstanceHandle = DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(USimilarityBrowserSettings, CurrentInstance));
103 Объявляет — IDetailCategoryBuilder& SelectionCat = DetailBuilder.EditCategory("Selection");
104 Вызывает SelectionCat.AddProperty(BaseMaterialHandle)
105 Операция — SelectionCat.AddProperty(InstanceHandle).CustomWidget() .NameContent() [ InstanceHandle->CreatePropertyNameWidget() ] .ValueContent() [ SNew(SObjectPropertyEntryBox) .AllowedClass(UMaterialInstanceConstant::StaticClass()) .PropertyHandle(InstanceHandle) .ThumbnailPool(DetailBuilder.GetThumbnailPool()) .OnShouldFilterAsset_Lambda([this](FAssetData const& AssetData) -> bool { return ShouldFilterAsset(AssetData); }) ]
```

<a id="sym-174383"></a>

## MaterialValidation::FSimilarityBrowserSettingsCustomization::CustomizeDetails::__anonc93cc6d50102

Plugins/Editor/MaterialValidation/Source/Private/MaterialValidationSimilarityBrowser.cpp, строка 117 · function

```
bool MaterialValidation::FSimilarityBrowserSettingsCustomization::CustomizeDetails::__anonc93cc6d50102(FAssetData const& AssetData)
```

Лямбда AST · строки 117–119

```
116 Захват лямбды — [this]
118 Возвращает ShouldFilterAsset(AssetData)
```

<a id="sym-174384"></a>

## MaterialValidation::FSimilarityBrowserSettingsCustomization::ShouldFilterAsset

Plugins/Editor/MaterialValidation/Source/Private/MaterialValidationSimilarityBrowser.cpp, строка 124 · function

```
bool MaterialValidation::FSimilarityBrowserSettingsCustomization::ShouldFilterAsset(FAssetData const & InAssetData)
```

AST · строки 124–141

```
126 Объявляет — USimilarityBrowserSettings const* Settings = WeakSettings.Get();
127 Объявляет — const FSoftObjectPath CurrentBase = Settings ? Settings->BaseMaterial.ToSoftObjectPath() : FSoftObjectPath();
129 Если (CurrentBase != BaseMaterialPath)
131   Вызывает RebuildCache(CurrentBase)
135 Если (CachedMICPaths.IsEmpty())
137   Возвращает false
140 Возвращает !CachedMICPaths.Contains(InAssetData.GetSoftObjectPath())
```

<a id="sym-174385"></a>

## MaterialValidation::FSimilarityBrowserSettingsCustomization::RebuildCache

Plugins/Editor/MaterialValidation/Source/Private/MaterialValidationSimilarityBrowser.cpp, строка 144 · function

```
void MaterialValidation::FSimilarityBrowserSettingsCustomization::RebuildCache(FSoftObjectPath const & InBaseMaterialPath)
```

AST · строки 144–153

```
146 Записывает в BaseMaterialPath значение InBaseMaterialPath
147 Вызывает CachedMICPaths.Reset()
149 Если (!BaseMaterialPath.IsNull())
151   Вызывает CollectChildren(BaseMaterialPath, CachedMICPaths)
```

<a id="sym-174386"></a>

## MaterialValidation::GetCategoryDisplayName

Plugins/Editor/MaterialValidation/Source/Private/MaterialValidationSimilarityBrowser.cpp, строка 157 · function

```
FText MaterialValidation::GetCategoryDisplayName(EMaterialPropertyCategory InCategory)
```

AST · строки 157–168

```
159 Выбор ветви — switch (InCategory)
161   Ветка EMaterialPropertyCategory::Default
161     Возвращает LOCTEXT("Cat_Default", "Default")
162   Ветка EMaterialPropertyCategory::StaticProperty
162     Возвращает LOCTEXT("Cat_Static", "Static Property")
163   Ветка EMaterialPropertyCategory::UsageFlag
163     Возвращает LOCTEXT("Cat_Usage", "Usage Flag")
164   Ветка EMaterialPropertyCategory::StaticSwitch
164     Возвращает LOCTEXT("Cat_Switch", "Static Switch")
165   Ветка EMaterialPropertyCategory::ComponentMask
165     Возвращает LOCTEXT("Cat_Mask", "Component Mask")
166   Ветка default
166     Возвращает FText::GetEmpty()
```

<a id="sym-174387"></a>

## MaterialValidation::FSimilarityRow::GetColumnIdForCategory

Plugins/Editor/MaterialValidation/Source/Private/MaterialValidationSimilarityBrowser.cpp, строка 185 · function

```
FName MaterialValidation::FSimilarityRow::GetColumnIdForCategory(EMaterialPropertyCategory InCategory)
```

AST · строки 185–196

```
187 Выбор ветви — switch (InCategory)
189   Ветка EMaterialPropertyCategory::Default
189     Возвращает ColumnId_Cat_Default
190   Ветка EMaterialPropertyCategory::StaticProperty
190     Возвращает ColumnId_Cat_StaticProp
191   Ветка EMaterialPropertyCategory::UsageFlag
191     Возвращает ColumnId_Cat_UsageFlag
192   Ветка EMaterialPropertyCategory::StaticSwitch
192     Возвращает ColumnId_Cat_StaticSwitch
193   Ветка EMaterialPropertyCategory::ComponentMask
193     Возвращает ColumnId_Cat_ComponentMask
194   Ветка default
194     Возвращает NAME_None
```

<a id="sym-174388"></a>

## MaterialValidation::SSimilarityTableRow::SLATE_BEGIN_ARGS

Plugins/Editor/MaterialValidation/Source/Private/MaterialValidationSimilarityBrowser.cpp, строка 271 · function

```
MaterialValidation::SSimilarityTableRow::SLATE_BEGIN_ARGS(SSimilarityTableRow)
```

AST · строки 271–271

```
271 Пустое тело функции.
```

<a id="sym-174389"></a>

## MaterialValidation::SSimilarityTableRow::SLATE_ARGUMENT

Plugins/Editor/MaterialValidation/Source/Private/MaterialValidationSimilarityBrowser.cpp, строка 272 · function

```
MaterialValidation::SSimilarityTableRow::SLATE_ARGUMENT(TSharedPtr<FSimilarityRow>,Item)
```

Границы Ctags · строки 272–281

```
278 Записывает в Item значение InArgs._Item
279 Записывает в ThumbnailPool значение InArgs._ThumbnailPool
280 Вызывает SMultiColumnTableRow<TSharedPtr<FSimilarityRow>>::Construct(FSuperRowType::FArguments(), InOwnerTable)
```

<a id="sym-174390"></a>

## MaterialValidation::SSimilarityTableRow::GenerateWidgetForColumn

Plugins/Editor/MaterialValidation/Source/Private/MaterialValidationSimilarityBrowser.cpp, строка 283 · function

```
TSharedRef<SWidget> MaterialValidation::SSimilarityTableRow::GenerateWidgetForColumn(const FName & ColumnName)
```

AST · строки 283–331

```
285 Если (!Item.IsValid())
287   Возвращает SNew(STextBlock).Text(FText::GetEmpty())
290 Если (ColumnName == FSimilarityRow::ColumnId_Thumbnail)
292   Объявляет — const FAssetData AssetData = IAssetRegistry::Get()->GetAssetByObjectPath(Item->InstancePath);
293   Если (AssetData.IsValid() && ThumbnailPool.IsValid())
295     Объявляет — TSharedPtr<FAssetThumbnail> Thumbnail = MakeShared<FAssetThumbnail>(AssetData, 32, 32, ThumbnailPool);
296     Объявляет — FAssetThumbnailConfig ThumbnailConfig;
297     Возвращает SNew(SBox).WidthOverride(32.f).HeightOverride(32.f) [ Thumbnail->MakeThumbnailWidget(ThumbnailConfig) ]
302   Возвращает SNew(SBox).WidthOverride(32.f).HeightOverride(32.f)
304 Если (ColumnName == FSimilarityRow::ColumnId_AssetPath)
306   Возвращает GenerateAssetPathWidget(Item->InstancePath, FSlateColor::UseForeground())
308 Если (ColumnName == FSimilarityRow::ColumnId_Distance)
310   Объявляет — FNumberFormattingOptions Options;
311   Записывает в Options.MinimumFractionalDigits значение 0
312   Записывает в Options.MaximumFractionalDigits значение 2
313   Возвращает SNew(SBox).HAlign(HAlign_Center).VAlign(VAlign_Center) [ SNew(STextBlock).Text(FText::AsNumber(Item->Distance, &Options)) ]
319 Цикл — for (int32 Category = 0; Category < (int32)EMaterialPropertyCategory::Count; ++Category)
321   Если (ColumnName == FSimilarityRow::GetColumnIdForCategory((EMaterialPropertyCategory)Category))
323     Объявляет — const int32 Count = Item->CategoryCounts[Category];
324     Возвращает SNew(SBox).HAlign(HAlign_Center).VAlign(VAlign_Center) [ SNew(STextBlock).Text(Count > 0 ? FText::AsNumber(Count) : FText::GetEmpty()) ]
330 Возвращает SNew(STextBlock).Text(FText::GetEmpty())
```

<a id="sym-174391"></a>

## MaterialValidation::DECLARE_DELEGATE_TwoParams

Plugins/Editor/MaterialValidation/Source/Private/MaterialValidationSimilarityBrowser.cpp, строка 334 · prototype

```
MaterialValidation::DECLARE_DELEGATE_TwoParams(FOnExcludeProperty,FName,EMaterialPropertyCategory)
```

Явное объявление · строки 334–334

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnExcludeProperty,FName,EMaterialPropertyCategory). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-174392"></a>

## MaterialValidation::SDiffDetailTableRow::SLATE_BEGIN_ARGS

Plugins/Editor/MaterialValidation/Source/Private/MaterialValidationSimilarityBrowser.cpp, строка 345 · function

```
MaterialValidation::SDiffDetailTableRow::SLATE_BEGIN_ARGS(SDiffDetailTableRow)
```

AST · строки 345–345

```
345 Пустое тело функции.
```

<a id="sym-174393"></a>

## MaterialValidation::SDiffDetailTableRow::SLATE_ARGUMENT

Plugins/Editor/MaterialValidation/Source/Private/MaterialValidationSimilarityBrowser.cpp, строка 346 · function

```
MaterialValidation::SDiffDetailTableRow::SLATE_ARGUMENT(TSharedPtr<FDiffDetailRow>,Item)
```

Границы Ctags · строки 346–355

```
352 Записывает в Item значение InArgs._Item
353 Записывает в OnExclude значение InArgs._OnExclude
354 Вызывает SMultiColumnTableRow<TSharedPtr<FDiffDetailRow>>::Construct(FSuperRowType::FArguments(), InOwnerTable)
```

<a id="sym-174394"></a>

## MaterialValidation::SDiffDetailTableRow::GenerateWidgetForColumn

Plugins/Editor/MaterialValidation/Source/Private/MaterialValidationSimilarityBrowser.cpp, строка 357 · function

```
TSharedRef<SWidget> MaterialValidation::SDiffDetailTableRow::GenerateWidgetForColumn(const FName & ColumnName)
```

AST · строки 357–413

```
359 Если (!Item.IsValid())
361   Возвращает SNullWidget::NullWidget
363 Если (ColumnName == FDiffDetailRow::ColumnId_Property)
365   Возвращает SNew(SBox).HAlign(HAlign_Left).VAlign(VAlign_Center).Padding(4.f, 0.f) [ SNew(STextBlock).Text(FText::FromName(Item->PropertyName)) ]
370 Если (ColumnName == FDiffDetailRow::ColumnId_Category)
372   Возвращает SNew(SBox).HAlign(HAlign_Center).VAlign(VAlign_Center) [ SNew(STextBlock).Text(GetCategoryDisplayName(Item->Category)) ]
377 Если (ColumnName == FDiffDetailRow::ColumnId_CurrentValue)
379   Возвращает SNew(SBox).HAlign(HAlign_Center).VAlign(VAlign_Center) [ SNew(STextBlock).Text(FText::FromString(Item->CurrentValue)) ]
384 Если (ColumnName == FDiffDetailRow::ColumnId_ComparandValue)
386   Возвращает SNew(SBox).HAlign(HAlign_Center).VAlign(VAlign_Center) [ SNew(STextBlock).Text(FText::FromString(Item->ComparandValue)) ]
391 Если (ColumnName == FDiffDetailRow::ColumnId_Exclude)
393   Объявляет — const FName PropertyName = Item->PropertyName;
394   Объявляет — const EMaterialPropertyCategory Category = Item->Category;
395   Возвращает SNew(SBox).HAlign(HAlign_Center).VAlign(VAlign_Center) [ SNew(SButton) .ButtonStyle(FAppStyle::Get(), "SimpleButton") .ContentPadding(4.f) .ToolTipText(LOCTEXT("ExcludeTooltip", "Exclude this property from the similarity calculation.")) .OnClicked_Lambda([this, PropertyName, Category]() { OnExclude.ExecuteIfBound(PropertyName, Category); return FReply::Handled(); }) [ SNew(SImage) .Image(FAppStyle::GetBrush("Kismet.Interfaces.Remove")) ] ]
412 Возвращает SNullWidget::NullWidget
```

<a id="sym-174395"></a>

## MaterialValidation::SDiffDetailTableRow::GenerateWidgetForColumn::__anonc93cc6d50202

Plugins/Editor/MaterialValidation/Source/Private/MaterialValidationSimilarityBrowser.cpp, строка 402 · function

```
MaterialValidation::SDiffDetailTableRow::GenerateWidgetForColumn::__anonc93cc6d50202()
```

Лямбда AST · строки 402–405

```
401 Захват лямбды — [this, PropertyName, Category]
403 Вызывает OnExclude.ExecuteIfBound(PropertyName, Category)
404 Возвращает FReply::Handled()
```

<a id="sym-174396"></a>

## MaterialValidation::DECLARE_DELEGATE_OneParam

Plugins/Editor/MaterialValidation/Source/Private/MaterialValidationSimilarityBrowser.cpp, строка 416 · prototype

```
MaterialValidation::DECLARE_DELEGATE_OneParam(FOnRemoveExclusion,FName)
```

Явное объявление · строки 416–416

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnRemoveExclusion,FName). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-174397"></a>

## MaterialValidation::SExclusionTableRow::SLATE_BEGIN_ARGS

Plugins/Editor/MaterialValidation/Source/Private/MaterialValidationSimilarityBrowser.cpp, строка 427 · function

```
MaterialValidation::SExclusionTableRow::SLATE_BEGIN_ARGS(SExclusionTableRow)
```

AST · строки 427–427

```
427 Пустое тело функции.
```

<a id="sym-174398"></a>

## MaterialValidation::SExclusionTableRow::SLATE_ARGUMENT

Plugins/Editor/MaterialValidation/Source/Private/MaterialValidationSimilarityBrowser.cpp, строка 428 · function

```
MaterialValidation::SExclusionTableRow::SLATE_ARGUMENT(TSharedPtr<FExclusionRow>,Item)
```

Границы Ctags · строки 428–437

```
434 Записывает в Item значение InArgs._Item
435 Записывает в OnRemove значение InArgs._OnRemove
436 Вызывает SMultiColumnTableRow<TSharedPtr<FExclusionRow>>::Construct(FSuperRowType::FArguments(), InOwnerTable)
```

<a id="sym-174399"></a>

## MaterialValidation::SExclusionTableRow::GenerateWidgetForColumn

Plugins/Editor/MaterialValidation/Source/Private/MaterialValidationSimilarityBrowser.cpp, строка 439 · function

```
TSharedRef<SWidget> MaterialValidation::SExclusionTableRow::GenerateWidgetForColumn(const FName & ColumnName)
```

AST · строки 439–480

```
441 Если (!Item.IsValid())
443   Возвращает SNullWidget::NullWidget
445 Если (ColumnName == FExclusionRow::ColumnId_Property)
447   Возвращает SNew(SBox).HAlign(HAlign_Left).VAlign(VAlign_Center).Padding(4.f, 0.f) [ SNew(STextBlock).Text(FText::FromName(Item->PropertyName)) ]
452 Если (ColumnName == FExclusionRow::ColumnId_Category)
454   Возвращает SNew(SBox).HAlign(HAlign_Center).VAlign(VAlign_Center) [ SNew(STextBlock).Text(GetCategoryDisplayName(Item->Category)) ]
459 Если (ColumnName == FExclusionRow::ColumnId_Remove)
461   Объявляет — const FName PropertyName = Item->PropertyName;
462   Возвращает SNew(SBox).HAlign(HAlign_Center).VAlign(VAlign_Center) [ SNew(SButton) .ButtonStyle(FAppStyle::Get(), "SimpleButton") .ContentPadding(4.f) .ToolTipText(LOCTEXT("RemoveExcludeTooltip", "Re-include this property in the similarity distance calculation.")) .OnClicked_Lambda([this, PropertyName]() { OnRemove.ExecuteIfBound(PropertyName); return FReply::Handled(); }) [ SNew(SImage) .Image(FAppStyle::GetBrush("Icons.Delete")) ] ]
479 Возвращает SNullWidget::NullWidget
```

<a id="sym-174400"></a>

## MaterialValidation::SExclusionTableRow::GenerateWidgetForColumn::__anonc93cc6d50302

Plugins/Editor/MaterialValidation/Source/Private/MaterialValidationSimilarityBrowser.cpp, строка 469 · function

```
MaterialValidation::SExclusionTableRow::GenerateWidgetForColumn::__anonc93cc6d50302()
```

Лямбда AST · строки 469–472

```
468 Захват лямбды — [this, PropertyName]
470 Вызывает OnRemove.ExecuteIfBound(PropertyName)
471 Возвращает FReply::Handled()
```

<a id="sym-174401"></a>

## MaterialValidation::ComputeSimilarity

Plugins/Editor/MaterialValidation/Source/Private/MaterialValidationSimilarityBrowser.cpp, строка 488 · function

```
TArray<TSharedPtr<FSimilarityRow>> MaterialValidation::ComputeSimilarity(UMaterialValidationGroup const * InGroup,TMap<FName,EMaterialPropertyCategory> const & InExcludedProperties,USimilarityBrowserSettings const * InSettings)
```

AST · строки 488–602

```
493 Объявляет — TArray<TSharedPtr<FSimilarityRow>> Rows;
495 Если (!InGroup || !InSettings || !InSettings->CurrentInstance.Get())
497   Возвращает Rows
500 Объявляет — const FSoftObjectPath BaseMaterialPath = InSettings->BaseMaterial.ToSoftObjectPath();
501 Объявляет — UMaterialInstanceConstant* const CurrentInstance = InSettings->CurrentInstance.Get();
503 Объявляет — FMaterialDatabaseAssetHierarchyInfo HierarchyInfo;
504 Вызывает UMaterialValidationLibrary::GetMaterialHierarchyInfo(InGroup, BaseMaterialPath, HierarchyInfo)
506 Если (HierarchyInfo.MaterialPaths.IsEmpty())
508   Возвращает Rows
511 Объявляет — TArray<FMaterialDatabaseAssetPropertyDesc> Properties;
512 Вызывает UMaterialValidationLibrary::GetMaterialProperties(HierarchyInfo, Properties)
514 Объявляет — TArray<FMaterialDatabaseAssetPropertyValue> CurrentValues;
515 Вызывает UMaterialValidationLibrary::GetMaterialPropertyValues(HierarchyInfo, CurrentInstance, CurrentValues)
518 Объявляет — auto HashValues = [](TArray<FMaterialDatabaseAssetPropertyValue> const& InValues) -> uint32 { uint32 Hash = 0; for (FMaterialDatabaseAssetPropertyValue const& V : InValues) { Hash = HashCombineFast(Hash, GetTypeHash(V.Value)); } return Hash; };
528 Объявляет — const uint32 CurrentHash = HashValues(CurrentValues);
530 Объявляет — FSoftObjectPath const SelfPath(CurrentInstance);
532 Цикл — for (int32 i = 0; i < HierarchyInfo.MaterialPaths.Num(); ++i)
535   Если (HierarchyInfo.MaterialPaths[i] == SelfPath)
537     Переходит к следующей итерации — continue;
540   Объявляет — TArray<FMaterialDatabaseAssetPropertyValue> OtherValues;
541   Вызывает UMaterialValidationLibrary::GetMaterialPropertyValues(HierarchyInfo, i, OtherValues)
543   Объявляет — TSharedPtr<FSimilarityRow> Row = MakeShared<FSimilarityRow>();
544   Записывает в Row->InstancePath значение HierarchyInfo.MaterialPaths[i]
545   Записывает в Row->ValuesHash значение HashValues(OtherValues)
547   Объявляет — const int32 NumProperties = FMath::Min(Properties.Num(), FMath::Min(CurrentValues.Num(), OtherValues.Num()));
548   Объявляет — bool bFilteredByExclusion = false;
549   Цикл — for (int32 j = 0; j < NumProperties; ++j)
551     Если (InExcludedProperties.Contains(Properties[j].Name))
553       Если (CurrentValues[j].Value != OtherValues[j].Value)
555         Записывает в bFilteredByExclusion значение true
556         Выходит из ближайшего цикла или switch — break;
558       Переходит к следующей итерации — continue;
560     Если (CurrentValues[j].Value != OtherValues[j].Value)
562       Объявляет — const EMaterialPropertyCategory Category = Properties[j].Category;
563       Обновляет Row->Distance операцией += с InSettings->GetWeightForCategory(Category)
564       Операция — ++Row->CategoryCounts[(int32)Category]
565       Вызывает Row->Diffs.Add({ .PropertyName = Properties[j].Name, .Category = Category, .OldValue = OtherValues[j].Value, // comparand value .NewValue = CurrentValues[j].Value // current instance value })
574   Если (!bFilteredByExclusion && (!InSettings->bUseMaxDistance || Row->Distance <= InSettings->MaxDistance))
577     Вызывает Rows.Add(MoveTemp(Row))
581 Вызывает Rows.Sort([](TSharedPtr<FSimilarityRow> const& A, TSharedPtr<FSimilarityRow> const& B) { return A->Distance < B->Distance; })
588 Если (InSettings->bShowUniqueOnly)
590   Объявляет — TSet<uint32> SeenHashes;
591   Вызывает SeenHashes.Add(CurrentHash)
593   Записывает в Rows значение Rows.FilterByPredicate([&SeenHashes](TSharedPtr<FSimilarityRow> const& Row) { bool bAlreadySeen = false; SeenHashes.Add(Row->ValuesHash, &bAlreadySeen); return !bAlreadySeen; })
601 Возвращает Rows
```

<a id="sym-174402"></a>

## MaterialValidation::ComputeSimilarity::__anonc93cc6d50402

Plugins/Editor/MaterialValidation/Source/Private/MaterialValidationSimilarityBrowser.cpp, строка 519 · function

```
uint32 MaterialValidation::ComputeSimilarity::__anonc93cc6d50402(TArray<FMaterialDatabaseAssetPropertyValue> const& InValues)
```

Лямбда AST · строки 519–526

```
518 Захват лямбды — []
520 Объявляет — uint32 Hash = 0;
521 Перебор — for (FMaterialDatabaseAssetPropertyValue const& V : InValues)
523   Записывает в Hash значение HashCombineFast(Hash, GetTypeHash(V.Value))
525 Возвращает Hash
```

<a id="sym-174403"></a>

## MaterialValidation::ComputeSimilarity::__anonc93cc6d50502

Plugins/Editor/MaterialValidation/Source/Private/MaterialValidationSimilarityBrowser.cpp, строка 582 · function

```
MaterialValidation::ComputeSimilarity::__anonc93cc6d50502(TSharedPtr<FSimilarityRow> const& A, TSharedPtr<FSimilarityRow> const& B)
```

Лямбда AST · строки 582–584

```
581 Захват лямбды — []
583 Возвращает A->Distance < B->Distance
```

<a id="sym-174404"></a>

## MaterialValidation::ComputeSimilarity::__anonc93cc6d50602

Plugins/Editor/MaterialValidation/Source/Private/MaterialValidationSimilarityBrowser.cpp, строка 594 · function

```
MaterialValidation::ComputeSimilarity::__anonc93cc6d50602(TSharedPtr<FSimilarityRow> const& Row)
```

Лямбда AST · строки 594–598

```
593 Захват лямбды — [&SeenHashes]
595 Объявляет — bool bAlreadySeen = false;
596 Вызывает SeenHashes.Add(Row->ValuesHash, &bAlreadySeen)
597 Возвращает !bAlreadySeen
```

<a id="sym-174405"></a>

## MaterialValidation::SSimilarityBrowserWidget::SLATE_BEGIN_ARGS

Plugins/Editor/MaterialValidation/Source/Private/MaterialValidationSimilarityBrowser.cpp, строка 608 · function

```
MaterialValidation::SSimilarityBrowserWidget::SLATE_BEGIN_ARGS(SSimilarityBrowserWidget)
```

AST · строки 608–608

```
608 Пустое тело функции.
```

<a id="sym-174406"></a>

## MaterialValidation::SSimilarityBrowserWidget::SLATE_ARGUMENT

Plugins/Editor/MaterialValidation/Source/Private/MaterialValidationSimilarityBrowser.cpp, строка 609 · function

```
MaterialValidation::SSimilarityBrowserWidget::SLATE_ARGUMENT(UMaterialValidationGroup const *,Group)
```

Границы Ctags · строки 609–885

```
616 Записывает в Group значение InArgs._Group
618 Записывает в ThumbnailPool значение MakeShared<FAssetThumbnailPool>(64)
619 Записывает в Settings значение NewObject<USimilarityBrowserSettings>(GetTransientPackage())
620 Записывает в Settings->BaseMaterial значение TSoftObjectPtr<UMaterial>(InArgs._BaseMaterialPath)
621 Записывает в Settings->CurrentInstance значение InArgs._CurrentInstance
625 Объявляет — FPropertyEditorModule& PropertyEditor = FModuleManager::LoadModuleChecked<FPropertyEditorModule>("PropertyEditor");
626 Объявляет — FDetailsViewArgs Args;
627 Записывает в Args.bHideSelectionTip значение true
628 Записывает в Args.bAllowSearch значение false
629 Записывает в DetailsView значение PropertyEditor.CreateDetailView(Args)
630 Вызывает DetailsView->RegisterInstancedCustomPropertyLayout( USimilarityBrowserSettings::StaticClass(), FOnGetDetailCustomizationInstance::CreateSP( this, &SSimilarityBrowserWidget::CreateSettingsCustomization))
634 Вызывает DetailsView->SetObject(Settings)
635 Записывает в OnObjectPropertyChangedHandle значение FCoreUObjectDelegates::OnObjectPropertyChanged.AddSP( this, &SSimilarityBrowserWidget::HandleSettingsPropertyChanged)
639 Вызывает RecomputeSimilarity()
642 Записывает в OnObjectModifiedHandle значение FCoreUObjectDelegates::OnObjectModified.AddSP( SharedThis(this), &SSimilarityBrowserWidget::HandleObjectModified)
646 Операция — ChildSlot [ SNew(SSplitter) .Orientation(Orient_Horizontal) // Left: details panel + SSplitter::Slot() .Value(0.25f) [ DetailsView.ToSharedRef() ] // Right: main content + SSplitter::Slot() .Value(0.75f) [ SNew(SSplitter) .Orientation(Orient_Vertical) // Similarity list + SSplitter::Slot() .Value(0.5f) [ SAssignNew(SimilarityListView, SListView<TSharedPtr<FSimilarityRow>>) .HeaderRow( SNew(SHeaderRow) + SHeaderRow::Column(FSimilarityRow::ColumnId_Thumbnail) .DefaultLabel(FText::GetEmpty()) .FixedWidth(36.f) + SHeaderRow::Column(FSimilarityRow::ColumnId_AssetPath) .HAlignHeader(HAlign_Center).HAlignCell(HAlign_Left) .DefaultLabel(LOCTEXT("ColAssetPath", "Asset Path")) .ManualWidth_Lambda([]() { return GAssetNameColumnWidth; }) .OnWidthChanged_Lambda([](float W) { GAssetNameColumnWidth = W; }) + SHeaderRow::Column(FSimilarityRow::ColumnId_Distance) .HAlignHeader(HAlign_Center).HAlignCell(HAlign_Center) .DefaultLabel(LOCTEXT("ColDistance", "Distance")) .FixedWidth(80.f) + SHeaderRow::Column(FSimilarityRow::ColumnId_Cat_Default) .HAlignHeader(HAlign_Center).HAlignCell(HAlign_Center) .DefaultLabel(LOCTEXT("Cat_Default", "Default")) .FixedWidth(70.f) + SHeaderRow::Column(FSimilarityRow::ColumnId_Cat_StaticProp) .HAlignHeader(HAlign_Center).HAlignCell(HAlign_Center) .DefaultLabel(LOCTEXT("Cat_Static", "Static Property")) .FixedWidth(100.f) + SHeaderRow::Column(FSimilarityRow::ColumnId_Cat_UsageFlag) .HAlignHeader(HAlign_Center).HAlignCell(HAlign_Center) .DefaultLabel(LOCTEXT("Cat_Usage", "Usage Flag")) .FixedWidth(80.f) + SHeaderRow::Column(FSimilarityRow::ColumnId_Cat_StaticSwitch) .HAlignHeader(HAlign_Center).HAlignCell(HAlign_Center) .DefaultLabel(LOCTEXT("Cat_Switch", "Static Switch")) .FixedWidth(90.f) + SHeaderRow::Column(FSimilarityRow::ColumnId_Cat_ComponentMask) .HAlignHeader(HAlign_Center).HAlignCell(HAlign_Center) .DefaultLabel(LOCTEXT("Cat_Mask", "Component Mask")) .FixedWidth(110.f) ) .ListItemsSource(&SimilarityRows) .OnGenerateRow_Lambda([this](TSharedPtr<FSimilarityRow> Item, const TSharedRef<STableViewBase>& Owner) { return SNew(SSimilarityTableRow, Owner) .Item(Item) .ThumbnailPool(ThumbnailPool); }) .SelectionMode(ESelectionMode::Single) .OnSelectionChanged_Lambda([this](TSharedPtr<FSimilarityRow> Item, ESelectInfo::Type) { PopulateDiffPanel(Item); }) ] // Bottom panel: differences (left) + exclusions (right) + SSplitter::Slot() .Value(0.5f) [ SNew(SSplitter) .Orientation(Orient_Horizontal) // Differences list + SSplitter::Slot() .Value(0.7f) [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .Padding(4.f, 2.f) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(0.f, 0.f, 4.f, 0.f) [ SNew(SButton) .ButtonStyle(FAppStyle::Get(), "SimpleButton") .ContentPadding(4.f) .ToolTipText(LOCTEXT("OpenDiffTooltip", "Open the material diff window for these two instances.")) .Visibility_Lambda([this]() -> EVisibility { return SelectedSimilarityRow.IsValid() ? EVisibility::Visible : EVisibility::Collapsed; }) .OnClicked_Lambda([this]() { if (SelectedSimilarityRow.IsValid()) { UMaterialInstance* const Comparand = Cast<UMaterialInstance>(SelectedSimilarityRow->InstancePath.TryLoad()); UMaterialInstance* const Current = Cast<UMaterialInstance>(Settings->CurrentInstance.Get()); if (Comparand && Current) { const FText Title = FText::Format( LOCTEXT("DiffWindowTitleFmt", "Diff: {0} vs {1}"), FText::FromString(Comparand->GetName()), FText::FromString(Current->GetName())); SMaterialDiff::CreateDiffWindow(Title, Comparand, Current, FRevisionInfo(), FRevisionInfo()); } } return FReply::Handled(); }) [ SNew(SImage) .Image(FAppStyle::GetBrush("SourceControl.Actions.Diff")) ] ] + SHorizontalBox::Slot() .FillWidth(1.f) .VAlign(VAlign_Center) [ SAssignNew(DiffPanelTitle, STextBlock) .Text(LOCTEXT("SelectRowHint", "Select a row above to see per-property differences.")) ] ] + SVerticalBox::Slot() .FillHeight(1.f) [ SAssignNew(DiffDetailListView, SListView<TSharedPtr<FDiffDetailRow>>) .HeaderRow( SNew(SHeaderRow) + SHeaderRow::Column(FDiffDetailRow::ColumnId_Property) .HAlignHeader(HAlign_Left).HAlignCell(HAlign_Left) .DefaultLabel(LOCTEXT("ColProperty", "Property")) .FixedWidth(200.f) + SHeaderRow::Column(FDiffDetailRow::ColumnId_Category) .HAlignHeader(HAlign_Center).HAlignCell(HAlign_Center) .DefaultLabel(LOCTEXT("ColCategory", "Category")) .FixedWidth(80.f) + SHeaderRow::Column(FDiffDetailRow::ColumnId_CurrentValue) .HAlignHeader(HAlign_Center).HAlignCell(HAlign_Center) .DefaultLabel(LOCTEXT("ColCurrentValue", "Current")) .FixedWidth(120.f) + SHeaderRow::Column(FDiffDetailRow::ColumnId_ComparandValue) .HAlignHeader(HAlign_Center).HAlignCell(HAlign_Center) .DefaultLabel(LOCTEXT("ColComparandValue", "Comparand")) .FixedWidth(120.f) + SHeaderRow::Column(FDiffDetailRow::ColumnId_Exclude) .HAlignHeader(HAlign_Center).HAlignCell(HAlign_Center) .DefaultLabel(LOCTEXT("ColExclude", "Exclude")) .FixedWidth(56.f) ) .ListItemsSource(&DiffDetailRows) .OnGenerateRow_Lambda([this](TSharedPtr<FDiffDetailRow> Item, const TSharedRef<STableViewBase>& Owner) { return SNew(SDiffDetailTableRow, Owner) .Item(Item) .OnExclude(this, &SSimilarityBrowserWidget::OnExcludeProperty); }) .SelectionMode(ESelectionMode::None) ] ] // Right panel: excluded properties + SSplitter::Slot() .Value(0.3f) [ SNew(SVerticalBox) // Title + Clear All + SVerticalBox::Slot() .AutoHeight() .Padding(4.f, 6.f, 4.f, 2.f) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .FillWidth(1.f) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(LOCTEXT("ExcludedPropsTitle", "Excluded Properties")) ] + SHorizontalBox::Slot() .AutoWidth() [ SNew(SButton) .Text(LOCTEXT("ClearExclusions", "Clear All")) .ToolTipText(LOCTEXT("ClearExclusionsTooltip", "Remove all excluded properties.")) .Visibility_Lambda([this]() { return ExcludedProperties.IsEmpty() ? EVisibility::Collapsed : EVisibility::Visible; }) .OnClicked_Lambda([this]() { ExcludedProperties.Empty(); RebuildExclusionList(); RecomputeSimilarity(); return FReply::Handled(); }) ] ] + SVerticalBox::Slot() .FillHeight(1.f) [ SAssignNew(ExclusionListView, SListView<TSharedPtr<FExclusionRow>>) .HeaderRow( SNew(SHeaderRow) + SHeaderRow::Column(FExclusionRow::ColumnId_Property) .HAlignHeader(HAlign_Left).HAlignCell(HAlign_Left) .DefaultLabel(LOCTEXT("ColExclProperty", "Property")) .FixedWidth(200.f) + SHeaderRow::Column(FExclusionRow::ColumnId_Category) .HAlignHeader(HAlign_Center).HAlignCell(HAlign_Center) .DefaultLabel(LOCTEXT("ColExclCategory", "Category")) .FixedWidth(120.f) + SHeaderRow::Column(FExclusionRow::ColumnId_Remove) .HAlignHeader(HAlign_Center).HAlignCell(HAlign_Center) .DefaultLabel(LOCTEXT("ColRemove", "Remove")) .FixedWidth(56.f) ) .ListItemsSource(&ExclusionRows) .OnGenerateRow_Lambda([this](TSharedPtr<FExclusionRow> Item, const TSharedRef<STableViewBase>& Owner) { return SNew(SExclusionTableRow, Owner) .Item(Item) .OnRemove(this, &SSimilarityBrowserWidget::OnRemoveExcludedProperty); }) .SelectionMode(ESelectionMode::None) ] ] ] ] ]
```

<a id="sym-174407"></a>

## MaterialValidation::SSimilarityBrowserWidget::SLATE_ARGUMENT::__anonc93cc6d50702

Plugins/Editor/MaterialValidation/Source/Private/MaterialValidationSimilarityBrowser.cpp, строка 678 · function

```
MaterialValidation::SSimilarityBrowserWidget::SLATE_ARGUMENT::__anonc93cc6d50702()
```

Лямбда AST · строки 678–678

```
678 Захват лямбды — []
678 Возвращает GAssetNameColumnWidth
```

<a id="sym-174408"></a>

## MaterialValidation::SSimilarityBrowserWidget::SLATE_ARGUMENT::__anonc93cc6d50802

Plugins/Editor/MaterialValidation/Source/Private/MaterialValidationSimilarityBrowser.cpp, строка 679 · function

```
MaterialValidation::SSimilarityBrowserWidget::SLATE_ARGUMENT::__anonc93cc6d50802(float W)
```

Лямбда AST · строки 679–679

```
679 Захват лямбды — []
679 Записывает в GAssetNameColumnWidth значение W
```

<a id="sym-174409"></a>

## MaterialValidation::SSimilarityBrowserWidget::SLATE_ARGUMENT::__anonc93cc6d50902

Plugins/Editor/MaterialValidation/Source/Private/MaterialValidationSimilarityBrowser.cpp, строка 707 · function

```
MaterialValidation::SSimilarityBrowserWidget::SLATE_ARGUMENT::__anonc93cc6d50902(TSharedPtr<FSimilarityRow> Item, const TSharedRef<STableViewBase>& Owner)
```

Лямбда AST · строки 707–711

```
706 Захват лямбды — [this]
708 Возвращает SNew(SSimilarityTableRow, Owner) .Item(Item) .ThumbnailPool(ThumbnailPool)
```

<a id="sym-174410"></a>

## MaterialValidation::SSimilarityBrowserWidget::SLATE_ARGUMENT::__anonc93cc6d50a02

Plugins/Editor/MaterialValidation/Source/Private/MaterialValidationSimilarityBrowser.cpp, строка 714 · function

```
MaterialValidation::SSimilarityBrowserWidget::SLATE_ARGUMENT::__anonc93cc6d50a02(TSharedPtr<FSimilarityRow> Item, ESelectInfo::Type)
```

Лямбда AST · строки 714–716

```
713 Захват лямбды — [this]
715 Вызывает PopulateDiffPanel(Item)
```

<a id="sym-174411"></a>

## MaterialValidation::SSimilarityBrowserWidget::SLATE_ARGUMENT::__anonc93cc6d50b02

Plugins/Editor/MaterialValidation/Source/Private/MaterialValidationSimilarityBrowser.cpp, строка 746 · function

```
EVisibility MaterialValidation::SSimilarityBrowserWidget::SLATE_ARGUMENT::__anonc93cc6d50b02()
```

Лямбда AST · строки 746–748

```
745 Захват лямбды — [this]
747 Возвращает SelectedSimilarityRow.IsValid() ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-174412"></a>

## MaterialValidation::SSimilarityBrowserWidget::SLATE_ARGUMENT::__anonc93cc6d50c02

Plugins/Editor/MaterialValidation/Source/Private/MaterialValidationSimilarityBrowser.cpp, строка 750 · function

```
MaterialValidation::SSimilarityBrowserWidget::SLATE_ARGUMENT::__anonc93cc6d50c02()
```

Лямбда AST · строки 750–765

```
749 Захват лямбды — [this]
751 Если (SelectedSimilarityRow.IsValid())
753   Объявляет — UMaterialInstance* const Comparand = Cast<UMaterialInstance>(SelectedSimilarityRow->InstancePath.TryLoad());
754   Объявляет — UMaterialInstance* const Current = Cast<UMaterialInstance>(Settings->CurrentInstance.Get());
755   Если (Comparand && Current)
757     Объявляет — const FText Title = FText::Format( LOCTEXT("DiffWindowTitleFmt", "Diff: {0} vs {1}"), FText::FromString(Comparand->GetName()), FText::FromString(Current->GetName()));
761     Вызывает SMaterialDiff::CreateDiffWindow(Title, Comparand, Current, FRevisionInfo(), FRevisionInfo())
764 Возвращает FReply::Handled()
```

<a id="sym-174413"></a>

## MaterialValidation::SSimilarityBrowserWidget::SLATE_ARGUMENT::__anonc93cc6d50d02

Plugins/Editor/MaterialValidation/Source/Private/MaterialValidationSimilarityBrowser.cpp, строка 808 · function

```
MaterialValidation::SSimilarityBrowserWidget::SLATE_ARGUMENT::__anonc93cc6d50d02(TSharedPtr<FDiffDetailRow> Item, const TSharedRef<STableViewBase>& Owner)
```

Лямбда AST · строки 808–812

```
807 Захват лямбды — [this]
809 Возвращает SNew(SDiffDetailTableRow, Owner) .Item(Item) .OnExclude(this, &SSimilarityBrowserWidget::OnExcludeProperty)
```

<a id="sym-174414"></a>

## MaterialValidation::SSimilarityBrowserWidget::SLATE_ARGUMENT::__anonc93cc6d50e02

Plugins/Editor/MaterialValidation/Source/Private/MaterialValidationSimilarityBrowser.cpp, строка 842 · function

```
MaterialValidation::SSimilarityBrowserWidget::SLATE_ARGUMENT::__anonc93cc6d50e02()
```

Лямбда AST · строки 842–842

```
842 Захват лямбды — [this]
842 Возвращает ExcludedProperties.IsEmpty() ? EVisibility::Collapsed : EVisibility::Visible
```

<a id="sym-174415"></a>

## MaterialValidation::SSimilarityBrowserWidget::SLATE_ARGUMENT::__anonc93cc6d50f02

Plugins/Editor/MaterialValidation/Source/Private/MaterialValidationSimilarityBrowser.cpp, строка 844 · function

```
MaterialValidation::SSimilarityBrowserWidget::SLATE_ARGUMENT::__anonc93cc6d50f02()
```

Лямбда AST · строки 844–849

```
843 Захват лямбды — [this]
845 Вызывает ExcludedProperties.Empty()
846 Вызывает RebuildExclusionList()
847 Вызывает RecomputeSimilarity()
848 Возвращает FReply::Handled()
```

<a id="sym-174416"></a>

## MaterialValidation::SSimilarityBrowserWidget::SLATE_ARGUMENT::__anonc93cc6d51002

Plugins/Editor/MaterialValidation/Source/Private/MaterialValidationSimilarityBrowser.cpp, строка 873 · function

```
MaterialValidation::SSimilarityBrowserWidget::SLATE_ARGUMENT::__anonc93cc6d51002(TSharedPtr<FExclusionRow> Item, const TSharedRef<STableViewBase>& Owner)
```

Лямбда AST · строки 873–877

```
872 Захват лямбды — [this]
874 Возвращает SNew(SExclusionTableRow, Owner) .Item(Item) .OnRemove(this, &SSimilarityBrowserWidget::OnRemoveExcludedProperty)
```

<a id="sym-174417"></a>

## MaterialValidation::SSimilarityBrowserWidget::~SSimilarityBrowserWidget

Plugins/Editor/MaterialValidation/Source/Private/MaterialValidationSimilarityBrowser.cpp, строка 887 · function

```
MaterialValidation::SSimilarityBrowserWidget::~SSimilarityBrowserWidget()
```

AST · строки 887–891

```
889 Вызывает FCoreUObjectDelegates::OnObjectModified.Remove(OnObjectModifiedHandle)
890 Вызывает FCoreUObjectDelegates::OnObjectPropertyChanged.Remove(OnObjectPropertyChangedHandle)
```

<a id="sym-174418"></a>

## MaterialValidation::SSimilarityBrowserWidget::SetComparands

Plugins/Editor/MaterialValidation/Source/Private/MaterialValidationSimilarityBrowser.cpp, строка 894 · function

```
void MaterialValidation::SSimilarityBrowserWidget::SetComparands(UMaterialValidationGroup const * InGroup,FSoftObjectPath const & InBaseMaterialPath,UMaterialInstanceConstant * InCurrentInstance)
```

AST · строки 894–911

```
899 Записывает в Group значение InGroup
900 Записывает в Settings->BaseMaterial значение TSoftObjectPtr<UMaterial>(InBaseMaterialPath)
901 Записывает в Settings->CurrentInstance значение InCurrentInstance
903 Вызывает ExcludedProperties.Empty()
904 Вызывает RebuildExclusionList()
906 Если (DetailsView.IsValid())
908   Вызывает DetailsView->SetObject(Settings)
910 Вызывает RecomputeSimilarity()
```

<a id="sym-174419"></a>

## MaterialValidation::SSimilarityBrowserWidget::AddReferencedObjects

Plugins/Editor/MaterialValidation/Source/Private/MaterialValidationSimilarityBrowser.cpp, строка 914 · function

```
void MaterialValidation::SSimilarityBrowserWidget::AddReferencedObjects(FReferenceCollector & Collector)
```

Передаёт управление Collector.AddReferencedObject с аргументами Settings. Сам вызов записан как отдельная инструкция.

AST · строки 914–917

```
916 Вызывает Collector.AddReferencedObject(Settings)
```

<a id="sym-174420"></a>

## MaterialValidation::SSimilarityBrowserWidget::GetReferencerName

Plugins/Editor/MaterialValidation/Source/Private/MaterialValidationSimilarityBrowser.cpp, строка 918 · function

```
FString MaterialValidation::SSimilarityBrowserWidget::GetReferencerName() const
```

Возвращает результат TEXT с аргументами "SSimilarityBrowserWidget". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 918–921

```
920 Возвращает TEXT("SSimilarityBrowserWidget")
```

<a id="sym-174421"></a>

## MaterialValidation::SSimilarityBrowserWidget::AutoSelectFirstInstance

Plugins/Editor/MaterialValidation/Source/Private/MaterialValidationSimilarityBrowser.cpp, строка 924 · function

```
void MaterialValidation::SSimilarityBrowserWidget::AutoSelectFirstInstance()
```

AST · строки 924–932

```
926 Объявляет — TSet<FSoftObjectPath> Instances;
927 Вызывает CollectChildren(Settings->BaseMaterial.ToSoftObjectPath(), Instances)
929 Записывает в Settings->CurrentInstance значение Instances.IsEmpty() ? nullptr : Cast<UMaterialInstanceConstant>(Instances.begin()->TryLoad())
```

<a id="sym-174422"></a>

## MaterialValidation::SSimilarityBrowserWidget::HandleSettingsPropertyChanged

Plugins/Editor/MaterialValidation/Source/Private/MaterialValidationSimilarityBrowser.cpp, строка 935 · function

```
void MaterialValidation::SSimilarityBrowserWidget::HandleSettingsPropertyChanged(UObject * InObject,FPropertyChangedEvent & Event)
```

AST · строки 935–952

```
937 Если (InObject != Settings)
939   Завершает вызов без значения
942 Если (Event.Property && Event.Property->GetFName() == GET_MEMBER_NAME_CHECKED(USimilarityBrowserSettings, BaseMaterial))
944   Вызывает AutoSelectFirstInstance()
945   Если (DetailsView.IsValid())
947     Вызывает DetailsView->SetObject(Settings)
951 Вызывает RecomputeSimilarity()
```

<a id="sym-174423"></a>

## MaterialValidation::SSimilarityBrowserWidget::CreateSettingsCustomization

Plugins/Editor/MaterialValidation/Source/Private/MaterialValidationSimilarityBrowser.cpp, строка 954 · function

```
TSharedRef<IDetailCustomization> MaterialValidation::SSimilarityBrowserWidget::CreateSettingsCustomization()
```

Возвращает результат FSimilarityBrowserSettingsCustomization::MakeInstance с аргументами Settings. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 954–957

```
956 Возвращает FSimilarityBrowserSettingsCustomization::MakeInstance(Settings)
```

<a id="sym-174424"></a>

## MaterialValidation::SSimilarityBrowserWidget::RecomputeSimilarity

Plugins/Editor/MaterialValidation/Source/Private/MaterialValidationSimilarityBrowser.cpp, строка 960 · function

```
void MaterialValidation::SSimilarityBrowserWidget::RecomputeSimilarity()
```

AST · строки 960–972

```
962 Записывает в SimilarityRows значение ComputeSimilarity( Group.Get(), ExcludedProperties, Settings)
967 Если (SimilarityListView.IsValid())
969   Вызывает SimilarityListView->RequestListRefresh()
971 Вызывает PopulateDiffPanel(nullptr)
```

<a id="sym-174425"></a>

## MaterialValidation::SSimilarityBrowserWidget::PopulateDiffPanel

Plugins/Editor/MaterialValidation/Source/Private/MaterialValidationSimilarityBrowser.cpp, строка 975 · function

```
void MaterialValidation::SSimilarityBrowserWidget::PopulateDiffPanel(TSharedPtr<FSimilarityRow> InRow)
```

AST · строки 975–1009

```
977 Записывает в SelectedSimilarityRow значение InRow
978 Вызывает DiffDetailRows.Reset()
980 Если (InRow.IsValid())
982   Если (DiffPanelTitle.IsValid())
984     Вызывает DiffPanelTitle->SetText(FText::Format( LOCTEXT("DiffPanelTitleFmt", "{0} — {1} difference(s)"), FText::FromString(InRow->InstancePath.GetAssetName()), FText::AsNumber(InRow->Diffs.Num())))
990   Перебор — for (FMaterialInstancePropertyDiff const& Diff : InRow->Diffs)
992     Объявляет — TSharedPtr<FDiffDetailRow> DetailRow = MakeShared<FDiffDetailRow>();
993     Записывает в DetailRow->PropertyName значение Diff.PropertyName
994     Записывает в DetailRow->Category значение Diff.Category
995     Записывает в DetailRow->CurrentValue значение Diff.NewValue
996     Записывает в DetailRow->ComparandValue значение Diff.OldValue
997     Вызывает DiffDetailRows.Add(DetailRow)
1000 Иначе
1000   Если (DiffPanelTitle.IsValid())
1002     Вызывает DiffPanelTitle->SetText(LOCTEXT("SelectRowHint", "Select a row above to see per-property differences."))
1005 Если (DiffDetailListView.IsValid())
1007   Вызывает DiffDetailListView->RequestListRefresh()
```

<a id="sym-174426"></a>

## MaterialValidation::SSimilarityBrowserWidget::OnExcludeProperty

Plugins/Editor/MaterialValidation/Source/Private/MaterialValidationSimilarityBrowser.cpp, строка 1012 · function

```
void MaterialValidation::SSimilarityBrowserWidget::OnExcludeProperty(FName InPropertyName,EMaterialPropertyCategory InCategory)
```

AST · строки 1012–1017

```
1014 Вызывает ExcludedProperties.Add(InPropertyName, InCategory)
1015 Вызывает RebuildExclusionList()
1016 Вызывает RecomputeSimilarity()
```

<a id="sym-174427"></a>

## MaterialValidation::SSimilarityBrowserWidget::OnRemoveExcludedProperty

Plugins/Editor/MaterialValidation/Source/Private/MaterialValidationSimilarityBrowser.cpp, строка 1020 · function

```
void MaterialValidation::SSimilarityBrowserWidget::OnRemoveExcludedProperty(FName InPropertyName)
```

AST · строки 1020–1025

```
1022 Вызывает ExcludedProperties.Remove(InPropertyName)
1023 Вызывает RebuildExclusionList()
1024 Вызывает RecomputeSimilarity()
```

<a id="sym-174428"></a>

## MaterialValidation::SSimilarityBrowserWidget::HandleObjectModified

Plugins/Editor/MaterialValidation/Source/Private/MaterialValidationSimilarityBrowser.cpp, строка 1028 · function

```
void MaterialValidation::SSimilarityBrowserWidget::HandleObjectModified(UObject * InObject)
```

AST · строки 1028–1034

```
1030 Если (InObject == Settings->CurrentInstance.Get())
1032   Вызывает RecomputeSimilarity()
```

<a id="sym-174429"></a>

## MaterialValidation::SSimilarityBrowserWidget::RebuildExclusionList

Plugins/Editor/MaterialValidation/Source/Private/MaterialValidationSimilarityBrowser.cpp, строка 1037 · function

```
void MaterialValidation::SSimilarityBrowserWidget::RebuildExclusionList()
```

AST · строки 1037–1051

```
1039 Вызывает ExclusionRows.Reset()
1040 Перебор — for (auto const& [PropertyName, Category] : ExcludedProperties)
1042   Объявляет — TSharedPtr<FExclusionRow> Row = MakeShared<FExclusionRow>();
1043   Записывает в Row->PropertyName значение PropertyName
1044   Записывает в Row->Category значение Category
1045   Вызывает ExclusionRows.Add(MoveTemp(Row))
1047 Если (ExclusionListView.IsValid())
1049   Вызывает ExclusionListView->RequestListRefresh()
```

<a id="sym-174430"></a>

## USimilarityBrowserSettings::GetWeightForCategory

Plugins/Editor/MaterialValidation/Source/Private/MaterialValidationSimilarityBrowser.cpp, строка 1092 · function

```
float USimilarityBrowserSettings::GetWeightForCategory(EMaterialPropertyCategory InCategory) const
```

AST · строки 1092–1102

```
1094 Выбор ветви — switch (InCategory)
1096   Ветка EMaterialPropertyCategory::StaticProperty
1096     Возвращает StaticPropertyWeight
1097   Ветка EMaterialPropertyCategory::UsageFlag
1097     Возвращает UsageFlagWeight
1098   Ветка EMaterialPropertyCategory::StaticSwitch
1098     Возвращает StaticSwitchWeight
1099   Ветка EMaterialPropertyCategory::ComponentMask
1099     Возвращает ComponentMaskWeight
1100   Ветка default
1100     Возвращает 1.f
```

<a id="sym-174431"></a>

## SMaterialInstanceSimilarityBrowser::Construct

Plugins/Editor/MaterialValidation/Source/Private/MaterialValidationSimilarityBrowser.cpp, строка 1104 · function

```
void SMaterialInstanceSimilarityBrowser::Construct(const FArguments & InArgs)
```

AST · строки 1104–1113

```
1106 Операция — ChildSlot [ SAssignNew(BrowserWidget, MaterialValidation::SSimilarityBrowserWidget) .Group(InArgs._Group) .BaseMaterialPath(InArgs._BaseMaterialPath) .CurrentInstance(InArgs._CurrentInstance) ]
```

<a id="sym-174432"></a>

## SMaterialInstanceSimilarityBrowser::NavigateTo

Plugins/Editor/MaterialValidation/Source/Private/MaterialValidationSimilarityBrowser.cpp, строка 1115 · function

```
void SMaterialInstanceSimilarityBrowser::NavigateTo(UMaterialValidationGroup const * InGroup,FSoftObjectPath const & InBaseMaterialPath,UMaterialInstanceConstant * InCurrentInstance)
```

AST · строки 1115–1121

```
1117 Если (BrowserWidget.IsValid())
1119   Вызывает BrowserWidget->SetComparands(InGroup, InBaseMaterialPath, InCurrentInstance)
```

<a id="sym-174433"></a>

## SMaterialInstanceSimilarityBrowser::CreateWindow

Plugins/Editor/MaterialValidation/Source/Private/MaterialValidationSimilarityBrowser.cpp, строка 1123 · function

```
TSharedPtr<SWindow> SMaterialInstanceSimilarityBrowser::CreateWindow(UMaterialValidationGroup const * InGroup,FSoftObjectPath const & InBaseMaterialPath,UMaterialInstanceConstant * InCurrentInstance)
```

AST · строки 1123–1158

```
1126 Объявляет — static const FName BrowserWidgetType("SMaterialInstanceSimilarityBrowser");
1127 Перебор — for (TSharedRef<SWindow> const& TopLevel : FSlateApplication::Get().GetTopLevelWindows())
1129   Если (TopLevel->GetContent()->GetType() == BrowserWidgetType)
1131     Вызывает StaticCastSharedRef<SMaterialInstanceSimilarityBrowser>(TopLevel->GetContent())->NavigateTo(InGroup, InBaseMaterialPath, InCurrentInstance)
1132     Вызывает TopLevel->BringToFront()
1133     Возвращает TopLevel
1137 Объявляет — TSharedPtr<SWindow> Window = SNew(SWindow) .Title(LOCTEXT("WindowTitle", "Find Similar Material Instances")) .ClientSize(FVector2f(1200.f, 700.f));
1141 Вызывает Window->SetContent( SNew(SMaterialInstanceSimilarityBrowser) .Group(InGroup) .BaseMaterialPath(InBaseMaterialPath) .CurrentInstance(InCurrentInstance))
1147 Объявляет — const TSharedPtr<SWindow> ActiveModal = FSlateApplication::Get().GetActiveModalWindow();
1148 Если (ActiveModal.IsValid())
1150   Вызывает FSlateApplication::Get().AddWindowAsNativeChild(Window.ToSharedRef(), ActiveModal.ToSharedRef())
1152 Иначе
1154   Вызывает FSlateApplication::Get().AddWindow(Window.ToSharedRef())
1157 Возвращает Window
```

<a id="sym-174434"></a>

## USimilarityBrowserSettings::GetWeightForCategory

Plugins/Editor/MaterialValidation/Source/Private/MaterialValidationSimilarityBrowser.h, строка 51 · prototype

```
float USimilarityBrowserSettings::GetWeightForCategory(EMaterialPropertyCategory Cat) const
```

[Разбор связанной реализации](symbols-0175.md#sym-174430)

Комментарий исходника

```
Returns the distance weight for the given property category.
```

<a id="sym-174435"></a>

## SMaterialInstanceSimilarityBrowser::SLATE_BEGIN_ARGS

Plugins/Editor/MaterialValidation/Source/Private/MaterialValidationSimilarityBrowser.h, строка 61 · function

```
SMaterialInstanceSimilarityBrowser::SLATE_BEGIN_ARGS(SMaterialInstanceSimilarityBrowser)
```

AST · строки 61–61

```
61 Пустое тело функции.
```

<a id="sym-174436"></a>

## SMaterialInstanceSimilarityBrowser::SLATE_ARGUMENT

Plugins/Editor/MaterialValidation/Source/Private/MaterialValidationSimilarityBrowser.h, строка 62 · prototype

```
SMaterialInstanceSimilarityBrowser::SLATE_ARGUMENT(UMaterialValidationGroup const *,Group)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-174437"></a>

## SMaterialInstanceSimilarityBrowser::CreateWindow

Plugins/Editor/MaterialValidation/Source/Private/MaterialValidationSimilarityBrowser.h, строка 70 · prototype

```
TSharedPtr<SWindow> SMaterialInstanceSimilarityBrowser::CreateWindow(UMaterialValidationGroup const * InGroup,FSoftObjectPath const & InBaseMaterialPath,UMaterialInstanceConstant * InCurrentInstance)
```

[Разбор связанной реализации](symbols-0175.md#sym-174433)

Комментарий исходника

```
Create and display a standalone similarity browser window.
```

<a id="sym-174438"></a>

## SMaterialInstanceSimilarityBrowser::NavigateTo

Plugins/Editor/MaterialValidation/Source/Private/MaterialValidationSimilarityBrowser.h, строка 73 · prototype

```
void SMaterialInstanceSimilarityBrowser::NavigateTo(UMaterialValidationGroup const * InGroup,FSoftObjectPath const & InBaseMaterialPath,UMaterialInstanceConstant * InCurrentInstance)
```

[Разбор связанной реализации](symbols-0175.md#sym-174432)

Комментарий исходника

```
Update an existing browser to compare a different instance.
```

<a id="sym-174439"></a>

## MaterialValidation::GetDeltaColor

Plugins/Editor/MaterialValidation/Source/Private/MaterialValidationToolkit.cpp, строка 40 · function

```
FSlateColor MaterialValidation::GetDeltaColor(int32 InDelta)
```

AST · строки 40–51

```
42 Если (InDelta > 0)
44   Возвращает FSlateColor(FLinearColor(1.f, 0.4f, 0.4f))
46 Иначе
46   Если (InDelta < 0)
48     Возвращает FSlateColor(FLinearColor(0.4f, 1.f, 0.4f))
50 Возвращает FSlateColor::UseForeground()
```

<a id="sym-174440"></a>

## MaterialValidation::GetTextSignedInt

Plugins/Editor/MaterialValidation/Source/Private/MaterialValidationToolkit.cpp, строка 53 · function

```
FText MaterialValidation::GetTextSignedInt(int32 Value)
```

AST · строки 53–56

```
55 Возвращает (Value > 0) ? FText::Format(LOCTEXT("PositiveNumberFormat", "+{0}"), FText::AsNumber(Value)) : FText::AsNumber(Value)
```

<a id="sym-174441"></a>

## MaterialValidation::GenerateAssetPathWidget

Plugins/Editor/MaterialValidation/Source/Private/MaterialValidationToolkit.cpp, строка 58 · function

```
TSharedRef<SWidget> MaterialValidation::GenerateAssetPathWidget(FSoftObjectPath InAssetPath,FSlateColor InColor)
```

AST · строки 58–102

```
60 Объявляет — const FAssetData AssetData = IAssetRegistry::Get()->GetAssetByObjectPath(InAssetPath);
61 Объявляет — const EVisibility BrowseVisibility = AssetData.IsValid() ? EVisibility::Visible : EVisibility::Hidden;
63 Возвращает SNew(SBox) .HAlign(HAlign_Fill) .VAlign(VAlign_Center) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .FillWidth(1.0f) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(FText::FromString(InAssetPath.ToString())) .ToolTipText(FText::FromString(InAssetPath.ToString())) .ColorAndOpacity(InColor) ] + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(4.0f, 0.0f) [ SNew(SBox) .Visibility(BrowseVisibility) [ PropertyCustomizationHelpers::MakeBrowseButton( FSimpleDelegate::CreateLambda([AssetData]() { const FModifierKeysState KeyState = FSlateApplication::Get().GetModifierKeys(); if (KeyState.IsAltDown()) { GEditor->EditObject(AssetData.GetAsset()); } else { GEditor->SyncBrowserToObjects({ AssetData }); } }), LOCTEXT("BrowseTooltip", "Browse to Asset in Content Browser")) ] ] ]
```

<a id="sym-174442"></a>

## MaterialValidation::GenerateAssetPathWidget::__anon86d090d00102

Plugins/Editor/MaterialValidation/Source/Private/MaterialValidationToolkit.cpp, строка 87 · function

```
MaterialValidation::GenerateAssetPathWidget::__anon86d090d00102()
```

Лямбда AST · строки 87–97

```
86 Захват лямбды — [AssetData]
88 Объявляет — const FModifierKeysState KeyState = FSlateApplication::Get().GetModifierKeys();
89 Если (KeyState.IsAltDown())
91   Вызывает GEditor->EditObject(AssetData.GetAsset())
93 Иначе
95   Вызывает GEditor->SyncBrowserToObjects({ AssetData })
```

<a id="sym-174443"></a>

## MaterialValidation::FMaterialStats::FMaterialStats

Plugins/Editor/MaterialValidation/Source/Private/MaterialValidationToolkit.cpp, строка 122 · function

```
MaterialValidation::FMaterialStats::FMaterialStats(FSoftObjectPath const & InPath,int32 InInstanceCount,int32 InPermutationCount,int32 InShaderCount,int32 InStaticSwitchCount,int32 InComponentMaskCount)
```

AST · строки 122–130

```
123 Инициализирует — : AssetPath(InPath) , MaterialInstanceCount(InInstanceCount) , StaticPermutationCount(InPermutationCount) , ShaderCount(InShaderCount) , StaticSwitchCount(InStaticSwitchCount) , ComponentMaskCount(InComponentMaskCount)
129 Пустое тело функции.
```

<a id="sym-174444"></a>

## MaterialValidation::SExperimentTableRow::SLATE_BEGIN_ARGS

Plugins/Editor/MaterialValidation/Source/Private/MaterialValidationToolkit.cpp, строка 160 · function

```
MaterialValidation::SExperimentTableRow::SLATE_BEGIN_ARGS(SExperimentTableRow)
```

AST · строки 160–160

```
160 Пустое тело функции.
```

<a id="sym-174445"></a>

## MaterialValidation::SExperimentTableRow::SLATE_ARGUMENT

Plugins/Editor/MaterialValidation/Source/Private/MaterialValidationToolkit.cpp, строка 161 · function

```
MaterialValidation::SExperimentTableRow::SLATE_ARGUMENT(TSharedPtr<FExperimentData>,Item)
```

Границы Ctags · строки 161–168

```
166 Записывает в RowItem значение InArgs._Item
167 Вызывает SMultiColumnTableRow<TSharedPtr<FExperimentData>>::Construct(FSuperRowType::FArguments(), InOwnerTable)
```

<a id="sym-174446"></a>

## MaterialValidation::SExperimentTableRow::GenerateWidgetForColumn

Plugins/Editor/MaterialValidation/Source/Private/MaterialValidationToolkit.cpp, строка 170 · function

```
TSharedRef<SWidget> MaterialValidation::SExperimentTableRow::GenerateWidgetForColumn(const FName & ColumnName)
```

AST · строки 170–188

```
172 Если (RowItem.IsValid())
174   Если (ColumnName == FExperimentData::ColumnId_Name)
176     Возвращает SNew(STextBlock).Text(FText::FromString(RowItem->Name))
178   Если (ColumnName == FExperimentData::ColumnId_ReductionCount)
180     Возвращает SNew(STextBlock).Text(FText::AsNumber(RowItem->ReductionCount))
182   Если (ColumnName == FExperimentData::ColumnId_ReductionPercent)
184     Возвращает SNew(STextBlock).Text(FText::AsPercent(RowItem->ReductionPercent))
187 Возвращает SNew(STextBlock).Text(FText::FromString("?"))
```

<a id="sym-174447"></a>

## MaterialValidation::SExperimentsTable::SLATE_BEGIN_ARGS

Plugins/Editor/MaterialValidation/Source/Private/MaterialValidationToolkit.cpp, строка 199 · function

```
MaterialValidation::SExperimentsTable::SLATE_BEGIN_ARGS(SExperimentsTable)
```

AST · строки 199–199

```
199 Пустое тело функции.
```

<a id="sym-174448"></a>

## MaterialValidation::SExperimentsTable::SLATE_END_ARGS

Plugins/Editor/MaterialValidation/Source/Private/MaterialValidationToolkit.cpp, строка 200 · function

```
MaterialValidation::SExperimentsTable::SLATE_END_ARGS()
```

Границы Ctags · строки 200–239

```
204 Записывает в HeaderRow значение SNew(SHeaderRow) + SHeaderRow::Column(FExperimentData::ColumnId_Name) .HAlignHeader(HAlign_Center).HAlignCell(HAlign_Left) .DefaultLabel(LOCTEXT("ExperimentName", "Experiment")) .ManualWidth(NameColumnWidth) .ManualWidth_Lambda([this]() { return NameColumnWidth; }) .OnWidthChanged_Lambda([this](float NewWidth) { NameColumnWidth = NewWidth; }) + SHeaderRow::Column(FExperimentData::ColumnId_ReductionCount) .HAlignHeader(HAlign_Center).HAlignCell(HAlign_Center) .DefaultLabel(LOCTEXT("ExperimentReductionCount", "Reduction")) .FixedWidth(120) + SHeaderRow::Column(FExperimentData::ColumnId_ReductionPercent) .HAlignHeader(HAlign_Center).HAlignCell(HAlign_Center) .DefaultLabel(LOCTEXT("ExperimentReductionPercent", "Reduction %")) .FixedWidth(120)
220 Операция — ChildSlot [ SNew(SVerticalBox) +SVerticalBox::Slot().HAlign(HAlign_Fill).FillHeight(1.0f) [ SNew(SScrollBox) .Orientation(Orient_Horizontal) +SScrollBox::Slot() [ SAssignNew(ListView, SListView<TSharedPtr<FExperimentData>>) .HeaderRow(HeaderRow.ToSharedRef()) .ListItemsSource(&Rows) .OnGenerateRow_Lambda([this](TSharedPtr<FExperimentData> InItem, const TSharedRef<STableViewBase>& InOwnerTable) { return SNew(SExperimentTableRow, InOwnerTable).Item(InItem); }) ] ] ]
```

<a id="sym-174449"></a>

## MaterialValidation::SExperimentsTable::SLATE_END_ARGS::__anon86d090d00202

Plugins/Editor/MaterialValidation/Source/Private/MaterialValidationToolkit.cpp, строка 209 · function

```
MaterialValidation::SExperimentsTable::SLATE_END_ARGS::__anon86d090d00202()
```

Лямбда AST · строки 209–209

```
209 Захват лямбды — [this]
209 Возвращает NameColumnWidth
```

<a id="sym-174450"></a>

## MaterialValidation::SExperimentsTable::SLATE_END_ARGS::__anon86d090d00302

Plugins/Editor/MaterialValidation/Source/Private/MaterialValidationToolkit.cpp, строка 210 · function

```
MaterialValidation::SExperimentsTable::SLATE_END_ARGS::__anon86d090d00302(float NewWidth)
```

Лямбда AST · строки 210–210

```
210 Захват лямбды — [this]
210 Записывает в NameColumnWidth значение NewWidth
```

<a id="sym-174451"></a>

## MaterialValidation::SExperimentsTable::SLATE_END_ARGS::__anon86d090d00402

Plugins/Editor/MaterialValidation/Source/Private/MaterialValidationToolkit.cpp, строка 233 · function

```
MaterialValidation::SExperimentsTable::SLATE_END_ARGS::__anon86d090d00402(TSharedPtr<FExperimentData> InItem, const TSharedRef<STableViewBase>& InOwnerTable)
```

Лямбда AST · строки 233–235

```
232 Захват лямбды — [this]
234 Возвращает SNew(SExperimentTableRow, InOwnerTable).Item(InItem)
```

<a id="sym-174452"></a>

## MaterialValidation::SExperimentsTable::SetContent

Plugins/Editor/MaterialValidation/Source/Private/MaterialValidationToolkit.cpp, строка 242 · function

```
void MaterialValidation::SExperimentsTable::SetContent(TArray<TSharedPtr<FExperimentData>> const & InRows)
```

AST · строки 242–246

```
244 Записывает в Rows значение InRows
245 Вызывает ListView->RequestListRefresh()
```

<a id="sym-174453"></a>

## MaterialValidation::CreateExperimentsTable

Plugins/Editor/MaterialValidation/Source/Private/MaterialValidationToolkit.cpp, строка 249 · function

```
TSharedPtr<SExperimentsTable> MaterialValidation::CreateExperimentsTable()
```

Возвращает результат SNew с аргументами SExperimentsTable. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 249–252

```
251 Возвращает SNew(SExperimentsTable)
```

<a id="sym-174454"></a>

## MaterialValidation::SMaterialTableRow::SLATE_BEGIN_ARGS

Plugins/Editor/MaterialValidation/Source/Private/MaterialValidationToolkit.cpp, строка 261 · function

```
MaterialValidation::SMaterialTableRow::SLATE_BEGIN_ARGS(SMaterialTableRow)
```

AST · строки 261–261

```
261 Пустое тело функции.
```

<a id="sym-174455"></a>

## MaterialValidation::SMaterialTableRow::SLATE_ARGUMENT

Plugins/Editor/MaterialValidation/Source/Private/MaterialValidationToolkit.cpp, строка 262 · function

```
MaterialValidation::SMaterialTableRow::SLATE_ARGUMENT(TSharedPtr<FMaterialStats>,Item)
```

Границы Ctags · строки 262–270

```
268 Записывает в RowItem значение InArgs._Item
269 Вызывает SMultiColumnTableRow<TSharedPtr<FMaterialStats>>::Construct(FSuperRowType::FArguments(), InOwnerTable)
```

<a id="sym-174456"></a>

## MaterialValidation::SMaterialTableRow::GenerateWidgetForColumn

Plugins/Editor/MaterialValidation/Source/Private/MaterialValidationToolkit.cpp, строка 272 · function

```
TSharedRef<SWidget> MaterialValidation::SMaterialTableRow::GenerateWidgetForColumn(const FName & ColumnName)
```

AST · строки 272–302

```
274 Если (RowItem.IsValid())
276   Если (ColumnName == FMaterialStats::ColumnId_AssetPath)
278     Возвращает GenerateAssetPathWidget(RowItem->AssetPath, FSlateColor::UseForeground())
280   Если (ColumnName == FMaterialStats::ColumnId_MaterialInstanceCount)
282     Возвращает SNew(STextBlock).Text(FText::AsNumber(RowItem->MaterialInstanceCount))
284   Если (ColumnName == FMaterialStats::ColumnId_StaticPermutationCount)
286     Возвращает SNew(STextBlock).Text(FText::AsNumber(RowItem->StaticPermutationCount))
288   Если (ColumnName == FMaterialStats::ColumnId_ShaderCount)
290     Возвращает SNew(STextBlock).Text(FText::AsNumber(RowItem->ShaderCount))
292   Если (ColumnName == FMaterialStats::ColumnId_StaticSwitchCount)
294     Возвращает SNew(STextBlock).Text(FText::AsNumber(RowItem->StaticSwitchCount))
296   Если (ColumnName == FMaterialStats::ColumnId_ComponentMaskCount)
298     Возвращает SNew(STextBlock).Text(FText::AsNumber(RowItem->ComponentMaskCount))
301 Возвращает SNew(STextBlock).Text(FText::FromString("?"))
```

<a id="sym-174457"></a>

## MaterialValidation::DECLARE_DELEGATE_OneParam

Plugins/Editor/MaterialValidation/Source/Private/MaterialValidationToolkit.cpp, строка 306 · prototype

```
MaterialValidation::DECLARE_DELEGATE_OneParam(FOnRowItemSelect,TSharedPtr<FMaterialStats>)
```

Явное объявление · строки 306–306

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnRowItemSelect,TSharedPtr<FMaterialStats>). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-174458"></a>

## MaterialValidation::SMaterialTable::SLATE_BEGIN_ARGS

Plugins/Editor/MaterialValidation/Source/Private/MaterialValidationToolkit.cpp, строка 329 · function

```
MaterialValidation::SMaterialTable::SLATE_BEGIN_ARGS(SMaterialTable)
```

AST · строки 329–329

```
329 Пустое тело функции.
```

<a id="sym-174459"></a>

## MaterialValidation::SMaterialTable::SLATE_ARGUMENT

Plugins/Editor/MaterialValidation/Source/Private/MaterialValidationToolkit.cpp, строка 330 · function

```
MaterialValidation::SMaterialTable::SLATE_ARGUMENT(TArray<TSharedPtr<FMaterialStats>>,InitialRows)
```

Границы Ctags · строки 330–411

```
337 Записывает в AllRows значение InArgs._InitialRows
338 Записывает в FilteredRows значение InArgs._InitialRows
339 Записывает в OnRowItemSelect значение InArgs._OnRowItemSelect
341 Вызывает SearchText.Reset()
343 Записывает в SortColumnId значение FMaterialStats::ColumnId_StaticPermutationCount
344 Записывает в SortMode значение EColumnSortMode::Descending
345 Вызывает UpdateSort()
347 Операция — ChildSlot [ SNew(SVerticalBox) + SVerticalBox::Slot().AutoHeight().Padding(2) [ SNew(SSearchBox) .HintText(LOCTEXT("MaterialSearchHint", "Filter By Asset")) .OnTextChanged(this, &SMaterialTable::OnSearchTextChanged) ] + SVerticalBox::Slot().FillHeight(1.0f).Padding(2) .FillHeight(1.f) [ SAssignNew(ListView, SListView<TSharedPtr<FMaterialStats>>) .HeaderRow ( SNew(SHeaderRow) + SHeaderRow::Column(FMaterialStats::ColumnId_AssetPath) .HAlignHeader(HAlign_Center) .HAlignCell(HAlign_Left) .DefaultLabel(LOCTEXT("MaterialAssetPath", "Asset Path")) .OnSort(this, &SMaterialTable::OnColumnSortModeChanged) .ManualWidth(GAssetNameColumnWidth) .ManualWidth_Lambda([]() { return GAssetNameColumnWidth; }) .OnWidthChanged_Lambda([](float NewWidth) { GAssetNameColumnWidth = NewWidth; }) + SHeaderRow::Column(FMaterialStats::ColumnId_MaterialInstanceCount) .HAlignHeader(HAlign_Center) .HAlignCell(HAlign_Center) .DefaultLabel(LOCTEXT("MaterialInstanceCount", "Instance Count")) .OnSort(this, &SMaterialTable::OnColumnSortModeChanged) .FixedWidth(150) + SHeaderRow::Column(FMaterialStats::ColumnId_StaticPermutationCount) .HAlignHeader(HAlign_Center) .HAlignCell(HAlign_Center) .DefaultLabel(LOCTEXT("MaterialPermutationCount", "Permutation Count")) .OnSort(this, &SMaterialTable::OnColumnSortModeChanged) .FixedWidth(150) + SHeaderRow::Column(FMaterialStats::ColumnId_ShaderCount) .HAlignHeader(HAlign_Center) .HAlignCell(HAlign_Center) .DefaultLabel(LOCTEXT("MaterialShaderCount", "Shader Count")) .OnSort(this, &SMaterialTable::OnColumnSortModeChanged) .FixedWidth(150) + SHeaderRow::Column(FMaterialStats::ColumnId_StaticSwitchCount) .HAlignHeader(HAlign_Center) .HAlignCell(HAlign_Center) .DefaultLabel(LOCTEXT("MaterialStaticSwitchCount", "Static Switch Count")) .OnSort(this, &SMaterialTable::OnColumnSortModeChanged) .FixedWidth(150) + SHeaderRow::Column(FMaterialStats::ColumnId_ComponentMaskCount) .HAlignHeader(HAlign_Center) .HAlignCell(HAlign_Center) .DefaultLabel(LOCTEXT("MaterialComponentMaskCount", "Component Mask Count")) .OnSort(this, &SMaterialTable::OnColumnSortModeChanged) .FixedWidth(150) ) .ListItemsSource(&FilteredRows) .OnGenerateRow_Lambda([](TSharedPtr<FMaterialStats> InItem, const TSharedRef<STableViewBase>& InOwnerTable) { return SNew(SMaterialTableRow, InOwnerTable).Item(InItem); }) .SelectionMode(ESelectionMode::Single) .OnMouseButtonDoubleClick(OnRowItemSelect) ] ]
```

<a id="sym-174460"></a>

## MaterialValidation::SMaterialTable::SLATE_ARGUMENT::__anon86d090d00502

Plugins/Editor/MaterialValidation/Source/Private/MaterialValidationToolkit.cpp, строка 369 · function

```
MaterialValidation::SMaterialTable::SLATE_ARGUMENT::__anon86d090d00502()
```

Лямбда AST · строки 369–369

```
369 Захват лямбды — []
369 Возвращает GAssetNameColumnWidth
```

<a id="sym-174461"></a>

## MaterialValidation::SMaterialTable::SLATE_ARGUMENT::__anon86d090d00602

Plugins/Editor/MaterialValidation/Source/Private/MaterialValidationToolkit.cpp, строка 370 · function

```
MaterialValidation::SMaterialTable::SLATE_ARGUMENT::__anon86d090d00602(float NewWidth)
```

Лямбда AST · строки 370–370

```
370 Захват лямбды — []
370 Записывает в GAssetNameColumnWidth значение NewWidth
```

<a id="sym-174462"></a>

## MaterialValidation::SMaterialTable::SLATE_ARGUMENT::__anon86d090d00702

Plugins/Editor/MaterialValidation/Source/Private/MaterialValidationToolkit.cpp, строка 404 · function

```
MaterialValidation::SMaterialTable::SLATE_ARGUMENT::__anon86d090d00702(TSharedPtr<FMaterialStats> InItem, const TSharedRef<STableViewBase>& InOwnerTable)
```

Лямбда AST · строки 404–406

```
403 Захват лямбды — []
405 Возвращает SNew(SMaterialTableRow, InOwnerTable).Item(InItem)
```

<a id="sym-174463"></a>

## MaterialValidation::SMaterialTable::OnSearchTextChanged

Plugins/Editor/MaterialValidation/Source/Private/MaterialValidationToolkit.cpp, строка 414 · function

```
void MaterialValidation::SMaterialTable::OnSearchTextChanged(const FText & InText)
```

AST · строки 414–421

```
416 Записывает в SearchText значение InText.ToString()
418 Вызывает UpdateFilter()
419 Вызывает UpdateSort()
420 Вызывает UpdateListView()
```

<a id="sym-174464"></a>

## MaterialValidation::SMaterialTable::OnColumnSortModeChanged

Plugins/Editor/MaterialValidation/Source/Private/MaterialValidationToolkit.cpp, строка 424 · function

```
void MaterialValidation::SMaterialTable::OnColumnSortModeChanged(const EColumnSortPriority::Type SortPriority,const FName & ColumnId,const EColumnSortMode::Type InSortMode)
```

AST · строки 424–439

```
426 Если (SortColumnId != ColumnId)
429   Записывает в SortMode значение ColumnId == FMaterialStats::ColumnId_AssetPath ? EColumnSortMode::Ascending : EColumnSortMode::Descending
430   Записывает в SortColumnId значение ColumnId
432 Иначе
434   Записывает в SortMode значение SortMode == EColumnSortMode::Descending ? EColumnSortMode::Ascending : EColumnSortMode::Descending
437 Вызывает UpdateSort()
438 Вызывает UpdateListView()
```

<a id="sym-174465"></a>

## MaterialValidation::SMaterialTable::UpdateFilter

Plugins/Editor/MaterialValidation/Source/Private/MaterialValidationToolkit.cpp, строка 442 · function

```
void MaterialValidation::SMaterialTable::UpdateFilter()
```

AST · строки 442–456

```
444 Вызывает FilteredRows.Reset()
446 Объявляет — FTextFilterExpressionEvaluator Filter(ETextFilterExpressionEvaluatorMode::BasicString);
447 Вызывает Filter.SetFilterText(FText::FromString(SearchText))
449 Перебор — for (const TSharedPtr<FMaterialStats>& Row : AllRows)
451   Если (SearchText.IsEmpty() || Filter.TestTextFilter(FBasicStringFilterExpressionContext(Row->AssetPath.ToString())))
453     Вызывает FilteredRows.Add(Row)
```

<a id="sym-174466"></a>

## MaterialValidation::SMaterialTable::UpdateSort

Plugins/Editor/MaterialValidation/Source/Private/MaterialValidationToolkit.cpp, строка 459 · function

```
void MaterialValidation::SMaterialTable::UpdateSort()
```

AST · строки 459–505

```
461 Объявляет — const bool bSortModifier = SortMode == EColumnSortMode::Descending;
463 Если (SortColumnId == FMaterialStats::ColumnId_AssetPath)
465   Вызывает FilteredRows.Sort([bSortModifier](TSharedPtr<FMaterialStats> const& A, TSharedPtr<FMaterialStats> const& B) { return bSortModifier ? A->AssetPath.LexicalLess(B->AssetPath) : B->AssetPath.LexicalLess(A->AssetPath); })
470 Иначе
470   Если (SortColumnId == FMaterialStats::ColumnId_MaterialInstanceCount)
472     Вызывает FilteredRows.Sort([bSortModifier](TSharedPtr<FMaterialStats> const& A, TSharedPtr<FMaterialStats> const& B) { return bSortModifier ? (A->MaterialInstanceCount > B->MaterialInstanceCount) : (A->MaterialInstanceCount < B->MaterialInstanceCount); })
477   Иначе
477     Если (SortColumnId == FMaterialStats::ColumnId_StaticPermutationCount)
479       Вызывает FilteredRows.Sort([bSortModifier](TSharedPtr<FMaterialStats> const& A, TSharedPtr<FMaterialStats> const& B) { return bSortModifier ? (A->StaticPermutationCount > B->StaticPermutationCount) : (A->StaticPermutationCount < B->StaticPermutationCount); })
484     Иначе
484       Если (SortColumnId == FMaterialStats::ColumnId_ShaderCount)
486         Вызывает FilteredRows.Sort([bSortModifier](TSharedPtr<FMaterialStats> const& A, TSharedPtr<FMaterialStats> const& B) { return bSortModifier ? (A->ShaderCount > B->ShaderCount) : (A->ShaderCount < B->ShaderCount); })
491       Иначе
491         Если (SortColumnId == FMaterialStats::ColumnId_StaticSwitchCount)
493           Вызывает FilteredRows.Sort([bSortModifier](TSharedPtr<FMaterialStats> const& A, TSharedPtr<FMaterialStats> const& B) { return bSortModifier ? (A->StaticSwitchCount > B->StaticSwitchCount) : (A->StaticSwitchCount < B->StaticSwitchCount); })
498         Иначе
498           Если (SortColumnId == FMaterialStats::ColumnId_ComponentMaskCount)
500             Вызывает FilteredRows.Sort([bSortModifier](TSharedPtr<FMaterialStats> const& A, TSharedPtr<FMaterialStats> const& B) { return bSortModifier ? (A->ComponentMaskCount > B->ComponentMaskCount) : (A->ComponentMaskCount < B->ComponentMaskCount); })
```

<a id="sym-174467"></a>

## MaterialValidation::SMaterialTable::UpdateSort::__anon86d090d00802

Plugins/Editor/MaterialValidation/Source/Private/MaterialValidationToolkit.cpp, строка 466 · function

```
MaterialValidation::SMaterialTable::UpdateSort::__anon86d090d00802(TSharedPtr<FMaterialStats> const& A, TSharedPtr<FMaterialStats> const& B)
```

Лямбда AST · строки 466–468

```
465 Захват лямбды — [bSortModifier]
467 Возвращает bSortModifier ? A->AssetPath.LexicalLess(B->AssetPath) : B->AssetPath.LexicalLess(A->AssetPath)
```

<a id="sym-174468"></a>

## MaterialValidation::SMaterialTable::UpdateSort::__anon86d090d00902

Plugins/Editor/MaterialValidation/Source/Private/MaterialValidationToolkit.cpp, строка 473 · function

```
MaterialValidation::SMaterialTable::UpdateSort::__anon86d090d00902(TSharedPtr<FMaterialStats> const& A, TSharedPtr<FMaterialStats> const& B)
```

Лямбда AST · строки 473–475

```
472 Захват лямбды — [bSortModifier]
474 Возвращает bSortModifier ? (A->MaterialInstanceCount > B->MaterialInstanceCount) : (A->MaterialInstanceCount < B->MaterialInstanceCount)
```

<a id="sym-174469"></a>

## MaterialValidation::SMaterialTable::UpdateSort::__anon86d090d00a02

Plugins/Editor/MaterialValidation/Source/Private/MaterialValidationToolkit.cpp, строка 480 · function

```
MaterialValidation::SMaterialTable::UpdateSort::__anon86d090d00a02(TSharedPtr<FMaterialStats> const& A, TSharedPtr<FMaterialStats> const& B)
```

Лямбда AST · строки 480–482

```
479 Захват лямбды — [bSortModifier]
481 Возвращает bSortModifier ? (A->StaticPermutationCount > B->StaticPermutationCount) : (A->StaticPermutationCount < B->StaticPermutationCount)
```

<a id="sym-174470"></a>

## MaterialValidation::SMaterialTable::UpdateSort::__anon86d090d00b02

Plugins/Editor/MaterialValidation/Source/Private/MaterialValidationToolkit.cpp, строка 487 · function

```
MaterialValidation::SMaterialTable::UpdateSort::__anon86d090d00b02(TSharedPtr<FMaterialStats> const& A, TSharedPtr<FMaterialStats> const& B)
```

Лямбда AST · строки 487–489

```
486 Захват лямбды — [bSortModifier]
488 Возвращает bSortModifier ? (A->ShaderCount > B->ShaderCount) : (A->ShaderCount < B->ShaderCount)
```

<a id="sym-174471"></a>

## MaterialValidation::SMaterialTable::UpdateSort::__anon86d090d00c02

Plugins/Editor/MaterialValidation/Source/Private/MaterialValidationToolkit.cpp, строка 494 · function

```
MaterialValidation::SMaterialTable::UpdateSort::__anon86d090d00c02(TSharedPtr<FMaterialStats> const& A, TSharedPtr<FMaterialStats> const& B)
```

Лямбда AST · строки 494–496

```
493 Захват лямбды — [bSortModifier]
495 Возвращает bSortModifier ? (A->StaticSwitchCount > B->StaticSwitchCount) : (A->StaticSwitchCount < B->StaticSwitchCount)
```

<a id="sym-174472"></a>

## MaterialValidation::SMaterialTable::UpdateSort::__anon86d090d00d02

Plugins/Editor/MaterialValidation/Source/Private/MaterialValidationToolkit.cpp, строка 501 · function

```
MaterialValidation::SMaterialTable::UpdateSort::__anon86d090d00d02(TSharedPtr<FMaterialStats> const& A, TSharedPtr<FMaterialStats> const& B)
```

Лямбда AST · строки 501–503

```
500 Захват лямбды — [bSortModifier]
502 Возвращает bSortModifier ? (A->ComponentMaskCount > B->ComponentMaskCount) : (A->ComponentMaskCount < B->ComponentMaskCount)
```

<a id="sym-174473"></a>

## MaterialValidation::SMaterialTable::UpdateListView

Plugins/Editor/MaterialValidation/Source/Private/MaterialValidationToolkit.cpp, строка 508 · function

```
void MaterialValidation::SMaterialTable::UpdateListView()
```

AST · строки 508–514

```
510 Если (ListView.IsValid())
512   Вызывает ListView->RequestListRefresh()
```

<a id="sym-174474"></a>

## MaterialValidation::CreateMaterialTable

Plugins/Editor/MaterialValidation/Source/Private/MaterialValidationToolkit.cpp, строка 518 · function

```
TSharedPtr<SMaterialTable> MaterialValidation::CreateMaterialTable(UMaterialValidationGroup const * InGroup,FOnRowItemSelect OnRowItemSelect)
```

AST · строки 518–535

```
520 Объявляет — TArray<TSharedPtr<FMaterialStats>> Stats;
521 Если (InGroup != nullptr)
523   Перебор — for (TPair<FString, FMaterialValidationDesc> const& It : InGroup->Materials)
525     Вызывает Stats.Add(MakeShared<FMaterialStats>( UMaterialValidationLibrary::ResolveAssetPath(It.Key), It.Value.MaterialInstances.Num(), It.Value.PermutationHashes.Num() + 1, // PermutationHashes doesn't include hash for base material It.Value.NumShadersTotal, It.Value.AssetData.StaticSwitchNum, It.Value.AssetData.ComponentMaskNum))
534 Возвращает SNew(SMaterialTable).InitialRows(Stats).OnRowItemSelect(OnRowItemSelect)
```

<a id="sym-174475"></a>

## MaterialValidation::FMaterialInstanceColumnData::FMaterialInstanceColumnData

Plugins/Editor/MaterialValidation/Source/Private/MaterialValidationToolkit.cpp, строка 556 · function

```
MaterialValidation::FMaterialInstanceColumnData::FMaterialInstanceColumnData(FName const & InId,FText const & InLabel,EMaterialPropertyCategory InCategory)
```

AST · строки 556–561

```
557 Инициализирует — : Id(InId) , Label(InLabel) , Category(InCategory)
560 Пустое тело функции.
```

<a id="sym-174476"></a>

## MaterialValidation::GetNoUsageHash

Plugins/Editor/MaterialValidation/Source/Private/MaterialValidationToolkit.cpp, строка 564 · function

```
uint32 MaterialValidation::GetNoUsageHash(const FStaticPermutationProperties & Properties)
```

AST · строки 564–569

```
566 Объявляет — FStaticPermutationProperties NoUsageProperties = Properties;
567 Записывает в NoUsageProperties.UsageFlags значение 0
568 Возвращает GetTypeHash(NoUsageProperties)
```

<a id="sym-174477"></a>

## MaterialValidation::GetArrayHash

Plugins/Editor/MaterialValidation/Source/Private/MaterialValidationToolkit.cpp, строка 571 · function

```
uint32 MaterialValidation::GetArrayHash(const TArray<uint32> & Array)
```

AST · строки 571–575

```
573 Объявляет — FXxHash64 Hash = FXxHash64::HashBuffer(Array);
574 Возвращает (uint32)(Hash.Hash)
```

<a id="sym-174478"></a>

## MaterialValidation::FMaterialInstanceRowData::FMaterialInstanceRowData

Plugins/Editor/MaterialValidation/Source/Private/MaterialValidationToolkit.cpp, строка 590 · function

```
MaterialValidation::FMaterialInstanceRowData::FMaterialInstanceRowData(FSoftObjectPath const & InPath,int32 InHierarchyIndex,FMaterialValidationAssetData_MaterialInstance const & InAssetData)
```

AST · строки 590–599

```
591 Инициализирует — : AssetPath(InPath) , HierarchyIndex(InHierarchyIndex) , AssetData(InAssetData)
595 Записывает в PerCategoryHash[(int32)EMaterialPropertyCategory::StaticProperty] значение GetNoUsageHash(InAssetData.StaticProperties)
596 Записывает в PerCategoryHash[(int32)EMaterialPropertyCategory::UsageFlag] значение InAssetData.StaticProperties.UsageFlags
597 Записывает в PerCategoryHash[(int32)EMaterialPropertyCategory::StaticSwitch] значение GetArrayHash(InAssetData.StaticSwitchOverrideValues)
598 Записывает в PerCategoryHash[(int32)EMaterialPropertyCategory::ComponentMask] значение GetArrayHash(InAssetData.ComponentMaskOverrideValues)
```

<a id="sym-174479"></a>

## MaterialValidation::FMaterialInstanceStaticPropertyGetters::GetAssetPath

Plugins/Editor/MaterialValidation/Source/Private/MaterialValidationToolkit.cpp, строка 626 · function

```
FSoftObjectPath const & MaterialValidation::FMaterialInstanceStaticPropertyGetters::GetAssetPath(FMaterialInstanceRowData const & P)
```

Границы Ctags · строки 626–626

```
626 Возвращает P.AssetPath
```

<a id="sym-174480"></a>

## MaterialValidation::FMaterialInstanceStaticPropertyGetters::GetAssetPathIndex

Plugins/Editor/MaterialValidation/Source/Private/MaterialValidationToolkit.cpp, строка 627 · function

```
int32 MaterialValidation::FMaterialInstanceStaticPropertyGetters::GetAssetPathIndex(FMaterialInstanceRowData const & P)
```

AST · строки 627–627

```
627 Возвращает P.HierarchyIndex
```

<a id="sym-174481"></a>

## MaterialValidation::FMaterialInstanceStaticPropertyGetters::GetPermutationHash

Plugins/Editor/MaterialValidation/Source/Private/MaterialValidationToolkit.cpp, строка 628 · function

```
uint32 MaterialValidation::FMaterialInstanceStaticPropertyGetters::GetPermutationHash(FMaterialInstanceRowData const & P)
```

AST · строки 628–628

```
628 Возвращает P.AssetData.PermutationHash
```

<a id="sym-174482"></a>

## MaterialValidation::FMaterialInstanceStaticPropertyGetters::GetTwoSided

Plugins/Editor/MaterialValidation/Source/Private/MaterialValidationToolkit.cpp, строка 629 · function

```
uint8 MaterialValidation::FMaterialInstanceStaticPropertyGetters::GetTwoSided(FMaterialInstanceRowData const & P)
```

AST · строки 629–629

```
629 Возвращает P.AssetData.StaticProperties.TwoSided
```

<a id="sym-174483"></a>

## MaterialValidation::FMaterialInstanceStaticPropertyGetters::GetIsThinSurface

Plugins/Editor/MaterialValidation/Source/Private/MaterialValidationToolkit.cpp, строка 630 · function

```
uint8 MaterialValidation::FMaterialInstanceStaticPropertyGetters::GetIsThinSurface(FMaterialInstanceRowData const & P)
```

AST · строки 630–630

```
630 Возвращает P.AssetData.StaticProperties.bIsThinSurface
```

<a id="sym-174484"></a>

## MaterialValidation::FMaterialInstanceStaticPropertyGetters::GetDitheredLODTransition

Plugins/Editor/MaterialValidation/Source/Private/MaterialValidationToolkit.cpp, строка 631 · function

```
uint8 MaterialValidation::FMaterialInstanceStaticPropertyGetters::GetDitheredLODTransition(FMaterialInstanceRowData const & P)
```

AST · строки 631–631

```
631 Возвращает P.AssetData.StaticProperties.DitheredLODTransition
```

<a id="sym-174485"></a>

## MaterialValidation::FMaterialInstanceStaticPropertyGetters::GetCastDynamicShadowAsMasked

Plugins/Editor/MaterialValidation/Source/Private/MaterialValidationToolkit.cpp, строка 632 · function

```
uint8 MaterialValidation::FMaterialInstanceStaticPropertyGetters::GetCastDynamicShadowAsMasked(FMaterialInstanceRowData const & P)
```

AST · строки 632–632

```
632 Возвращает P.AssetData.StaticProperties.bCastDynamicShadowAsMasked
```

<a id="sym-174486"></a>

## MaterialValidation::FMaterialInstanceStaticPropertyGetters::GetOutputTranslucentVelocity

Plugins/Editor/MaterialValidation/Source/Private/MaterialValidationToolkit.cpp, строка 633 · function

```
uint8 MaterialValidation::FMaterialInstanceStaticPropertyGetters::GetOutputTranslucentVelocity(FMaterialInstanceRowData const & P)
```

AST · строки 633–633

```
633 Возвращает P.AssetData.StaticProperties.bOutputTranslucentVelocity
```

<a id="sym-174487"></a>

## MaterialValidation::FMaterialInstanceStaticPropertyGetters::GetHasPixelAnimation

Plugins/Editor/MaterialValidation/Source/Private/MaterialValidationToolkit.cpp, строка 634 · function

```
uint8 MaterialValidation::FMaterialInstanceStaticPropertyGetters::GetHasPixelAnimation(FMaterialInstanceRowData const & P)
```

AST · строки 634–634

```
634 Возвращает P.AssetData.StaticProperties.bHasPixelAnimation
```

<a id="sym-174488"></a>

## MaterialValidation::FMaterialInstanceStaticPropertyGetters::GetEnableTessellation

Plugins/Editor/MaterialValidation/Source/Private/MaterialValidationToolkit.cpp, строка 635 · function

```
uint8 MaterialValidation::FMaterialInstanceStaticPropertyGetters::GetEnableTessellation(FMaterialInstanceRowData const & P)
```

AST · строки 635–635

```
635 Возвращает P.AssetData.StaticProperties.bEnableTessellation
```

<a id="sym-174489"></a>

## MaterialValidation::FMaterialInstanceStaticPropertyGetters::GetBlendMode

Plugins/Editor/MaterialValidation/Source/Private/MaterialValidationToolkit.cpp, строка 636 · function

```
TEnumAsByte<EBlendMode> MaterialValidation::FMaterialInstanceStaticPropertyGetters::GetBlendMode(FMaterialInstanceRowData const & P)
```

AST · строки 636–636

```
636 Возвращает P.AssetData.StaticProperties.BlendMode
```

<a id="sym-174490"></a>

## MaterialValidation::FMaterialInstanceStaticPropertyGetters::GetShadingModel

Plugins/Editor/MaterialValidation/Source/Private/MaterialValidationToolkit.cpp, строка 637 · function

```
TEnumAsByte<EMaterialShadingModel> MaterialValidation::FMaterialInstanceStaticPropertyGetters::GetShadingModel(FMaterialInstanceRowData const & P)
```

AST · строки 637–637

```
637 Возвращает P.AssetData.StaticProperties.ShadingModel
```

<a id="sym-174491"></a>

## MaterialValidation::FMaterialInstanceStaticPropertyGetters::GetOpacityMaskClipValue

Plugins/Editor/MaterialValidation/Source/Private/MaterialValidationToolkit.cpp, строка 638 · function

```
float MaterialValidation::FMaterialInstanceStaticPropertyGetters::GetOpacityMaskClipValue(FMaterialInstanceRowData const & P)
```

AST · строки 638–638

```
638 Возвращает P.AssetData.StaticProperties.OpacityMaskClipValue
```

<a id="sym-174492"></a>

## MaterialValidation::FMaterialInstanceStaticPropertyModifiedGetters::GetAssetPathModified

Plugins/Editor/MaterialValidation/Source/Private/MaterialValidationToolkit.cpp, строка 643 · function

```
bool MaterialValidation::FMaterialInstanceStaticPropertyModifiedGetters::GetAssetPathModified(FMaterialInstanceRowData const & P)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 643–643

```
643 Возвращает false
```

<a id="sym-174493"></a>

## MaterialValidation::FMaterialInstanceStaticPropertyModifiedGetters::GetPermutationHashModified

Plugins/Editor/MaterialValidation/Source/Private/MaterialValidationToolkit.cpp, строка 644 · function

```
bool MaterialValidation::FMaterialInstanceStaticPropertyModifiedGetters::GetPermutationHashModified(FMaterialInstanceRowData const & P)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 644–644

```
644 Возвращает false
```

<a id="sym-174494"></a>

## MaterialValidation::FMaterialInstanceStaticPropertyModifiedGetters::GetTwoSidedModified

Plugins/Editor/MaterialValidation/Source/Private/MaterialValidationToolkit.cpp, строка 645 · function

```
bool MaterialValidation::FMaterialInstanceStaticPropertyModifiedGetters::GetTwoSidedModified(FMaterialInstanceRowData const & P)
```

AST · строки 645–645

```
645 Возвращает P.AssetData.StaticPropertyOverrideFlags.bOverride_TwoSided
```

<a id="sym-174495"></a>

## MaterialValidation::FMaterialInstanceStaticPropertyModifiedGetters::GetIsThinSurfaceModified

Plugins/Editor/MaterialValidation/Source/Private/MaterialValidationToolkit.cpp, строка 646 · function

```
bool MaterialValidation::FMaterialInstanceStaticPropertyModifiedGetters::GetIsThinSurfaceModified(FMaterialInstanceRowData const & P)
```

AST · строки 646–646

```
646 Возвращает P.AssetData.StaticPropertyOverrideFlags.bOverride_bIsThinSurface
```

<a id="sym-174496"></a>

## MaterialValidation::FMaterialInstanceStaticPropertyModifiedGetters::GetDitheredLODTransitionModified

Plugins/Editor/MaterialValidation/Source/Private/MaterialValidationToolkit.cpp, строка 647 · function

```
bool MaterialValidation::FMaterialInstanceStaticPropertyModifiedGetters::GetDitheredLODTransitionModified(FMaterialInstanceRowData const & P)
```

AST · строки 647–647

```
647 Возвращает P.AssetData.StaticPropertyOverrideFlags.bOverride_DitheredLODTransition
```

<a id="sym-174497"></a>

## MaterialValidation::FMaterialInstanceStaticPropertyModifiedGetters::GetCastDynamicShadowAsMaskedModified

Plugins/Editor/MaterialValidation/Source/Private/MaterialValidationToolkit.cpp, строка 648 · function

```
bool MaterialValidation::FMaterialInstanceStaticPropertyModifiedGetters::GetCastDynamicShadowAsMaskedModified(FMaterialInstanceRowData const & P)
```

AST · строки 648–648

```
648 Возвращает P.AssetData.StaticPropertyOverrideFlags.bOverride_CastDynamicShadowAsMasked
```

<a id="sym-174498"></a>

## MaterialValidation::FMaterialInstanceStaticPropertyModifiedGetters::GetOutputTranslucentVelocityModified

Plugins/Editor/MaterialValidation/Source/Private/MaterialValidationToolkit.cpp, строка 649 · function

```
bool MaterialValidation::FMaterialInstanceStaticPropertyModifiedGetters::GetOutputTranslucentVelocityModified(FMaterialInstanceRowData const & P)
```

AST · строки 649–649

```
649 Возвращает P.AssetData.StaticPropertyOverrideFlags.bOverride_OutputTranslucentVelocity
```

<a id="sym-174499"></a>

## MaterialValidation::FMaterialInstanceStaticPropertyModifiedGetters::GetHasPixelAnimationModified

Plugins/Editor/MaterialValidation/Source/Private/MaterialValidationToolkit.cpp, строка 650 · function

```
bool MaterialValidation::FMaterialInstanceStaticPropertyModifiedGetters::GetHasPixelAnimationModified(FMaterialInstanceRowData const & P)
```

AST · строки 650–650

```
650 Возвращает P.AssetData.StaticPropertyOverrideFlags.bOverride_bHasPixelAnimation
```

<a id="sym-174500"></a>

## MaterialValidation::FMaterialInstanceStaticPropertyModifiedGetters::GetEnableTessellationModified

Plugins/Editor/MaterialValidation/Source/Private/MaterialValidationToolkit.cpp, строка 651 · function

```
bool MaterialValidation::FMaterialInstanceStaticPropertyModifiedGetters::GetEnableTessellationModified(FMaterialInstanceRowData const & P)
```

AST · строки 651–651

```
651 Возвращает P.AssetData.StaticPropertyOverrideFlags.bOverride_bEnableTessellation
```

<a id="sym-174501"></a>

## MaterialValidation::FMaterialInstanceStaticPropertyModifiedGetters::GetBlendModeModified

Plugins/Editor/MaterialValidation/Source/Private/MaterialValidationToolkit.cpp, строка 652 · function

```
bool MaterialValidation::FMaterialInstanceStaticPropertyModifiedGetters::GetBlendModeModified(FMaterialInstanceRowData const & P)
```

AST · строки 652–652

```
652 Возвращает P.AssetData.StaticPropertyOverrideFlags.bOverride_BlendMode
```

<a id="sym-174502"></a>

## MaterialValidation::FMaterialInstanceStaticPropertyModifiedGetters::GetShadingModelModified

Plugins/Editor/MaterialValidation/Source/Private/MaterialValidationToolkit.cpp, строка 653 · function

```
bool MaterialValidation::FMaterialInstanceStaticPropertyModifiedGetters::GetShadingModelModified(FMaterialInstanceRowData const & P)
```

AST · строки 653–653

```
653 Возвращает P.AssetData.StaticPropertyOverrideFlags.bOverride_ShadingModel
```

<a id="sym-174503"></a>

## MaterialValidation::FMaterialInstanceStaticPropertyModifiedGetters::GetOpacityMaskClipModified

Plugins/Editor/MaterialValidation/Source/Private/MaterialValidationToolkit.cpp, строка 654 · function

```
bool MaterialValidation::FMaterialInstanceStaticPropertyModifiedGetters::GetOpacityMaskClipModified(FMaterialInstanceRowData const & P)
```

AST · строки 654–654

```
654 Возвращает P.AssetData.StaticPropertyOverrideFlags.bOverride_OpacityMaskClipValue
```

<a id="sym-174504"></a>

## MaterialValidation::SortByStaticProperty

Plugins/Editor/MaterialValidation/Source/Private/MaterialValidationToolkit.cpp, строка 659 · function

```
void MaterialValidation::SortByStaticProperty(TArray<TSharedPtr<FMaterialInstanceRowData>> & InArray,bool bInSortModifer)
```

AST · строки 659–669

```
661 Если (bInSortModifer)
663   Вызывает Algo::StableSort(InArray, [](TSharedPtr<FMaterialInstanceRowData> const& A, TSharedPtr<FMaterialInstanceRowData> const& B) { return (*GetterPtr)(*A) > (*GetterPtr)(*B); })
665 Иначе
667   Вызывает Algo::StableSort(InArray, [](TSharedPtr<FMaterialInstanceRowData> const& A, TSharedPtr<FMaterialInstanceRowData> const& B) { return (*GetterPtr)(*A) < (*GetterPtr)(*B); })
```

<a id="sym-174505"></a>

## MaterialValidation::SortByStaticProperty::__anon86d090d00e02

Plugins/Editor/MaterialValidation/Source/Private/MaterialValidationToolkit.cpp, строка 663 · function

```
MaterialValidation::SortByStaticProperty::__anon86d090d00e02(TSharedPtr<FMaterialInstanceRowData> const& A, TSharedPtr<FMaterialInstanceRowData> const& B)
```

Лямбда AST · строки 663–663

```
663 Захват лямбды — []
663 Возвращает (*GetterPtr)(*A) > (*GetterPtr)(*B)
```

<a id="sym-174506"></a>

## MaterialValidation::SortByStaticProperty::__anon86d090d00f02

Plugins/Editor/MaterialValidation/Source/Private/MaterialValidationToolkit.cpp, строка 667 · function

```
MaterialValidation::SortByStaticProperty::__anon86d090d00f02(TSharedPtr<FMaterialInstanceRowData> const& A, TSharedPtr<FMaterialInstanceRowData> const& B)
```

Лямбда AST · строки 667–667

```
667 Захват лямбды — []
667 Возвращает (*GetterPtr)(*A) < (*GetterPtr)(*B)
```

<a id="sym-174507"></a>

## MaterialValidation::GetColor

Plugins/Editor/MaterialValidation/Source/Private/MaterialValidationToolkit.cpp, строка 673 · function

```
FSlateColor MaterialValidation::GetColor(bool bModified)
```

AST · строки 673–676

```
675 Возвращает bModified ? FSlateColor(EStyleColor::AccentYellow) : FSlateColor(EStyleColor::Foreground)
```

<a id="sym-174508"></a>

## MaterialValidation::GenerateWidgetForStaticProperty

Plugins/Editor/MaterialValidation/Source/Private/MaterialValidationToolkit.cpp, строка 680 · function

```
TSharedRef<SWidget> MaterialValidation::GenerateWidgetForStaticProperty(TSharedPtr<FMaterialInstanceRowData> const & RowItem)
```

AST · строки 680–698

```
682 Операция — using ReturnType = TInvokeResult_T<decltype(GetterPtr), FMaterialInstanceRowData const&>;
684 Если (std::is_same<std::remove_cv_t<std::remove_reference_t<ReturnType>>, FSoftObjectPath>::value)
686   Возвращает GenerateAssetPathWidget((*GetterPtr)(*RowItem), FSlateColor::UseForeground())
688 Иначе
688   Если (TIsFloatingPoint<ReturnType>::Value)
690     Объявляет — static const FNumberFormattingOptions FormatOptions = FNumberFormattingOptions().SetMaximumFractionalDigits(6);
691     Возвращает SNew(STextBlock).Text(FText::AsNumber((*GetterPtr)(*RowItem), &FormatOptions)).ColorAndOpacity(GetColor((*ModifiedGetterPtr)(*RowItem)))
693   Иначе
695     Объявляет — static const FNumberFormattingOptions FormatOptions = FNumberFormattingOptions().SetUseGrouping(false);
696     Возвращает SNew(STextBlock).Text(FText::AsNumber((*GetterPtr)(*RowItem), &FormatOptions)).ColorAndOpacity(GetColor((*ModifiedGetterPtr)(*RowItem)))
```

<a id="sym-174509"></a>

## MaterialValidation::GetColumnIdFromStaticProperty

Plugins/Editor/MaterialValidation/Source/Private/MaterialValidationToolkit.cpp, строка 729 · function

```
FName MaterialValidation::GetColumnIdFromStaticProperty(EMaterialInstanceStaticProperties InProperty)
```

AST · строки 729–736

```
731 Если ((int32)InProperty >= 0 && (int32)InProperty < (int32)EMaterialInstanceStaticProperties::Count)
733   Возвращает StaticPropertyInfos[(int32)InProperty].ColumnId
735 Возвращает NAME_None
```

<a id="sym-174510"></a>

## MaterialValidation::GetStaticPropertyFromColumnId

Plugins/Editor/MaterialValidation/Source/Private/MaterialValidationToolkit.cpp, строка 739 · function

```
EMaterialInstanceStaticProperties MaterialValidation::GetStaticPropertyFromColumnId(FName InColumnId)
```

AST · строки 739–749

```
741 Цикл — for (int32 Index = 0; Index < (int32)EMaterialInstanceStaticProperties::Count; ++Index)
743   Если (StaticPropertyInfos[Index].ColumnId == InColumnId)
745     Возвращает (EMaterialInstanceStaticProperties)Index
748 Возвращает EMaterialInstanceStaticProperties::Count
```

<a id="sym-174511"></a>

## MaterialValidation::SortByStaticProperty

Plugins/Editor/MaterialValidation/Source/Private/MaterialValidationToolkit.cpp, строка 752 · function

```
void MaterialValidation::SortByStaticProperty(TArray<TSharedPtr<FMaterialInstanceRowData>> & InArray,EMaterialInstanceStaticProperties InKey,bool bInSortModifer)
```

AST · строки 752–758

```
754 Если (InKey != EMaterialInstanceStaticProperties::Count)
756   Вызывает StaticPropertyInfos[(uint8)InKey].SortFunction(InArray, bInSortModifer)
```

<a id="sym-174512"></a>

## MaterialValidation::GenerateWidgetForStaticProperty

Plugins/Editor/MaterialValidation/Source/Private/MaterialValidationToolkit.cpp, строка 761 · function

```
TSharedRef<SWidget> MaterialValidation::GenerateWidgetForStaticProperty(TSharedPtr<FMaterialInstanceRowData> const & RowItem,EMaterialInstanceStaticProperties InKey)
```

AST · строки 761–769

```
763 Если (InKey != EMaterialInstanceStaticProperties::Count)
765   Возвращает StaticPropertyInfos[(uint8)InKey].GenerateWidgetFunction(RowItem)
768 Возвращает SNew(STextBlock).Text(FText::FromString("?"))
```

<a id="sym-174513"></a>

## MaterialValidation::UE_ARRAY_COUNT

Plugins/Editor/MaterialValidation/Source/Private/MaterialValidationToolkit.cpp, строка 802 · prototype

```
static_assert (==MATUSAGE_MAX,"UsageColumnIds must match EMaterialUsage. Did you add a new MATUSAGE entry?") MaterialValidation::UE_ARRAY_COUNT(UsageColumnIds)
```

[Одноимённые определения макроса](macros.md#macro-1896)

<a id="sym-174514"></a>

## MaterialValidation::GetMaterialUsageFromColumnId

Plugins/Editor/MaterialValidation/Source/Private/MaterialValidationToolkit.cpp, строка 814 · function

```
EMaterialUsage MaterialValidation::GetMaterialUsageFromColumnId(FName InColumnId)
```

AST · строки 814–824

```
816 Цикл — for (int32 Index = 0; Index < MATUSAGE_MAX; ++Index)
818   Если (UsageColumnIds[Index] == InColumnId)
820     Возвращает (EMaterialUsage)Index
823 Возвращает MATUSAGE_MAX
```

<a id="sym-174515"></a>

## MaterialValidation::SortByUsage

Plugins/Editor/MaterialValidation/Source/Private/MaterialValidationToolkit.cpp, строка 827 · function

```
void MaterialValidation::SortByUsage(TArray<TSharedPtr<FMaterialInstanceRowData>> & InArray,EMaterialUsage InUsage,bool bInSortModifer)
```

AST · строки 827–846

```
829 Если (InUsage < MATUSAGE_MAX)
831   Если (bInSortModifer)
833     Вызывает Algo::StableSort(InArray, [InUsage](TSharedPtr<FMaterialInstanceRowData> const& A, TSharedPtr<FMaterialInstanceRowData> const& B) { return (A->AssetData.StaticProperties.UsageFlags & (1u << InUsage)) > (B->AssetData.StaticProperties.UsageFlags & (1u << InUsage)); })
838   Иначе
840     Вызывает Algo::StableSort(InArray, [InUsage](TSharedPtr<FMaterialInstanceRowData> const& A, TSharedPtr<FMaterialInstanceRowData> const& B) { return (A->AssetData.StaticProperties.UsageFlags & (1u << InUsage)) < (B->AssetData.StaticProperties.UsageFlags & (1u << InUsage)); })
```

<a id="sym-174516"></a>

## MaterialValidation::SortByUsage::__anon86d090d01002

Plugins/Editor/MaterialValidation/Source/Private/MaterialValidationToolkit.cpp, строка 834 · function

```
MaterialValidation::SortByUsage::__anon86d090d01002(TSharedPtr<FMaterialInstanceRowData> const& A, TSharedPtr<FMaterialInstanceRowData> const& B)
```

Лямбда AST · строки 834–836

```
833 Захват лямбды — [InUsage]
835 Возвращает (A->AssetData.StaticProperties.UsageFlags & (1u << InUsage)) > (B->AssetData.StaticProperties.UsageFlags & (1u << InUsage))
```

<a id="sym-174517"></a>

## MaterialValidation::SortByUsage::__anon86d090d01102

Plugins/Editor/MaterialValidation/Source/Private/MaterialValidationToolkit.cpp, строка 841 · function

```
MaterialValidation::SortByUsage::__anon86d090d01102(TSharedPtr<FMaterialInstanceRowData> const& A, TSharedPtr<FMaterialInstanceRowData> const& B)
```

Лямбда AST · строки 841–843

```
840 Захват лямбды — [InUsage]
842 Возвращает (A->AssetData.StaticProperties.UsageFlags & (1u << InUsage)) < (B->AssetData.StaticProperties.UsageFlags & (1u << InUsage))
```

<a id="sym-174518"></a>

## MaterialValidation::SortByColumnHash

Plugins/Editor/MaterialValidation/Source/Private/MaterialValidationToolkit.cpp, строка 849 · function

```
void MaterialValidation::SortByColumnHash(TArray<TSharedPtr<FMaterialInstanceRowData>> & InArray,int32 Index,bool bInSortModifer)
```

AST · строки 849–868

```
851 Если (Index < (int32)EMaterialPropertyCategory::Count)
853   Если (bInSortModifer)
855     Вызывает Algo::StableSort(InArray, [Index](TSharedPtr<FMaterialInstanceRowData> const& A, TSharedPtr<FMaterialInstanceRowData> const& B) { return (A->PerCategoryHash[Index]) > (B->PerCategoryHash[Index]); })
860   Иначе
862     Вызывает Algo::StableSort(InArray, [Index](TSharedPtr<FMaterialInstanceRowData> const& A, TSharedPtr<FMaterialInstanceRowData> const& B) { return (A->PerCategoryHash[Index]) < (B->PerCategoryHash[Index]); })
```

<a id="sym-174519"></a>

## MaterialValidation::SortByColumnHash::__anon86d090d01202

Plugins/Editor/MaterialValidation/Source/Private/MaterialValidationToolkit.cpp, строка 856 · function

```
MaterialValidation::SortByColumnHash::__anon86d090d01202(TSharedPtr<FMaterialInstanceRowData> const& A, TSharedPtr<FMaterialInstanceRowData> const& B)
```

Лямбда AST · строки 856–858

```
855 Захват лямбды — [Index]
857 Возвращает (A->PerCategoryHash[Index]) > (B->PerCategoryHash[Index])
```

<a id="sym-174520"></a>

## MaterialValidation::SortByColumnHash::__anon86d090d01302

Plugins/Editor/MaterialValidation/Source/Private/MaterialValidationToolkit.cpp, строка 863 · function

```
MaterialValidation::SortByColumnHash::__anon86d090d01302(TSharedPtr<FMaterialInstanceRowData> const& A, TSharedPtr<FMaterialInstanceRowData> const& B)
```

Лямбда AST · строки 863–865

```
862 Захват лямбды — [Index]
864 Возвращает (A->PerCategoryHash[Index]) < (B->PerCategoryHash[Index])
```

<a id="sym-174521"></a>

## MaterialValidation::GetStaticSwitchIndexFromColumnId

Plugins/Editor/MaterialValidation/Source/Private/MaterialValidationToolkit.cpp, строка 872 · function

```
int32 MaterialValidation::GetStaticSwitchIndexFromColumnId(FName InColumnId,FMaterialInstanceParameterNames const & InParameterNames)
```

AST · строки 872–876

```
874 Объявляет — int32 const* IndexPtr = InParameterNames.StaticSwitchNameToIndex.Find(InColumnId);
875 Возвращает IndexPtr != nullptr ? *IndexPtr : INDEX_NONE
```

<a id="sym-174522"></a>

## MaterialValidation::SortByStaticSwitch

Plugins/Editor/MaterialValidation/Source/Private/MaterialValidationToolkit.cpp, строка 879 · function

```
void MaterialValidation::SortByStaticSwitch(TArray<TSharedPtr<FMaterialInstanceRowData>> & InArray,int32 InIndex,bool bInSortModifer)
```

AST · строки 879–902

```
881 Если (InIndex < 0)
883   Завершает вызов без значения
886 Объявляет — const uint32 BitArrayIndex = (uint32)InIndex / 32;
887 Объявляет — const uint32 BitIndex = (uint32)InIndex % 32;
888 Если (bInSortModifer)
890   Вызывает Algo::StableSort(InArray, [BitArrayIndex, BitIndex](TSharedPtr<FMaterialInstanceRowData> const& A, TSharedPtr<FMaterialInstanceRowData> const& B) { return (A->AssetData.StaticSwitchOverrideValues[BitArrayIndex] & (1u << BitIndex)) > (B->AssetData.StaticSwitchOverrideValues[BitArrayIndex] & (1u << BitIndex)); })
895 Иначе
897   Вызывает Algo::StableSort(InArray, [BitArrayIndex, BitIndex](TSharedPtr<FMaterialInstanceRowData> const& A, TSharedPtr<FMaterialInstanceRowData> const& B) { return (A->AssetData.StaticSwitchOverrideValues[BitArrayIndex] & (1u << BitIndex)) < (B->AssetData.StaticSwitchOverrideValues[BitArrayIndex] & (1u << BitIndex)); })
```

<a id="sym-174523"></a>

## MaterialValidation::SortByStaticSwitch::__anon86d090d01402

Plugins/Editor/MaterialValidation/Source/Private/MaterialValidationToolkit.cpp, строка 891 · function

```
MaterialValidation::SortByStaticSwitch::__anon86d090d01402(TSharedPtr<FMaterialInstanceRowData> const& A, TSharedPtr<FMaterialInstanceRowData> const& B)
```

Лямбда AST · строки 891–893

```
890 Захват лямбды — [BitArrayIndex, BitIndex]
892 Возвращает (A->AssetData.StaticSwitchOverrideValues[BitArrayIndex] & (1u << BitIndex)) > (B->AssetData.StaticSwitchOverrideValues[BitArrayIndex] & (1u << BitIndex))
```

<a id="sym-174524"></a>

## MaterialValidation::SortByStaticSwitch::__anon86d090d01502

Plugins/Editor/MaterialValidation/Source/Private/MaterialValidationToolkit.cpp, строка 898 · function

```
MaterialValidation::SortByStaticSwitch::__anon86d090d01502(TSharedPtr<FMaterialInstanceRowData> const& A, TSharedPtr<FMaterialInstanceRowData> const& B)
```

Лямбда AST · строки 898–900

```
897 Захват лямбды — [BitArrayIndex, BitIndex]
899 Возвращает (A->AssetData.StaticSwitchOverrideValues[BitArrayIndex] & (1u << BitIndex)) < (B->AssetData.StaticSwitchOverrideValues[BitArrayIndex] & (1u << BitIndex))
```

<a id="sym-174525"></a>

## MaterialValidation::GetComponentMaskIndexFromColumnId

Plugins/Editor/MaterialValidation/Source/Private/MaterialValidationToolkit.cpp, строка 905 · function

```
int32 MaterialValidation::GetComponentMaskIndexFromColumnId(FName InColumnId,FMaterialInstanceParameterNames const & InParameterNames)
```

AST · строки 905–909

```
907 Объявляет — int32 const* IndexPtr = InParameterNames.ComponentMaskNameToIndex.Find(InColumnId);
908 Возвращает IndexPtr != nullptr ? *IndexPtr : INDEX_NONE
```

<a id="sym-174526"></a>

## MaterialValidation::SortByComponentMask

Plugins/Editor/MaterialValidation/Source/Private/MaterialValidationToolkit.cpp, строка 912 · function

```
void MaterialValidation::SortByComponentMask(TArray<TSharedPtr<FMaterialInstanceRowData>> & InArray,int32 InIndex,bool bInSortModifer)
```

AST · строки 912–935

```
914 Если (InIndex < 0)
916   Завершает вызов без значения
919 Объявляет — const uint32 BitArrayIndex = InIndex / 8;
920 Объявляет — const uint32 BitIndex = (InIndex * 4) % 32;
921 Если (bInSortModifer)
923   Вызывает Algo::StableSort(InArray, [BitArrayIndex, BitIndex](TSharedPtr<FMaterialInstanceRowData> const& A, TSharedPtr<FMaterialInstanceRowData> const& B) { return ((A->AssetData.ComponentMaskOverrideValues[BitArrayIndex] >> BitIndex) & 0xf) > ((B->AssetData.ComponentMaskOverrideValues[BitArrayIndex] >> BitIndex) & 0xf); })
928 Иначе
930   Вызывает Algo::StableSort(InArray, [BitArrayIndex, BitIndex](TSharedPtr<FMaterialInstanceRowData> const& A, TSharedPtr<FMaterialInstanceRowData> const& B) { return ((A->AssetData.ComponentMaskOverrideValues[BitArrayIndex] >> BitIndex) & 0xf) < ((B->AssetData.ComponentMaskOverrideValues[BitArrayIndex] >> BitIndex) & 0xf); })
```

<a id="sym-174527"></a>

## MaterialValidation::SortByComponentMask::__anon86d090d01602

Plugins/Editor/MaterialValidation/Source/Private/MaterialValidationToolkit.cpp, строка 924 · function

```
MaterialValidation::SortByComponentMask::__anon86d090d01602(TSharedPtr<FMaterialInstanceRowData> const& A, TSharedPtr<FMaterialInstanceRowData> const& B)
```

Лямбда AST · строки 924–926

```
923 Захват лямбды — [BitArrayIndex, BitIndex]
925 Возвращает ((A->AssetData.ComponentMaskOverrideValues[BitArrayIndex] >> BitIndex) & 0xf) > ((B->AssetData.ComponentMaskOverrideValues[BitArrayIndex] >> BitIndex) & 0xf)
```

<a id="sym-174528"></a>

## MaterialValidation::SortByComponentMask::__anon86d090d01702

Plugins/Editor/MaterialValidation/Source/Private/MaterialValidationToolkit.cpp, строка 931 · function

```
MaterialValidation::SortByComponentMask::__anon86d090d01702(TSharedPtr<FMaterialInstanceRowData> const& A, TSharedPtr<FMaterialInstanceRowData> const& B)
```

Лямбда AST · строки 931–933

```
930 Захват лямбды — [BitArrayIndex, BitIndex]
932 Возвращает ((A->AssetData.ComponentMaskOverrideValues[BitArrayIndex] >> BitIndex) & 0xf) < ((B->AssetData.ComponentMaskOverrideValues[BitArrayIndex] >> BitIndex) & 0xf)
```

<a id="sym-174529"></a>

## MaterialValidation::SMaterialInstanceTableRow::SLATE_BEGIN_ARGS

Plugins/Editor/MaterialValidation/Source/Private/MaterialValidationToolkit.cpp, строка 946 · function

```
MaterialValidation::SMaterialInstanceTableRow::SLATE_BEGIN_ARGS(SMaterialInstanceTableRow)
```

AST · строки 946–946

```
946 Пустое тело функции.
```

<a id="sym-174530"></a>

## MaterialValidation::SMaterialInstanceTableRow::SLATE_ARGUMENT

Plugins/Editor/MaterialValidation/Source/Private/MaterialValidationToolkit.cpp, строка 947 · function

```
MaterialValidation::SMaterialInstanceTableRow::SLATE_ARGUMENT(TSharedPtr<FMaterialInstanceParameterNames>,ParameterNames)
```

Границы Ctags · строки 947–957

```
954 Записывает в ParameterNames значение InArgs._ParameterNames
955 Записывает в RowItem значение InArgs._Item
956 Вызывает SMultiColumnTableRow<TSharedPtr<FMaterialInstanceRowData>>::Construct(FSuperRowType::FArguments(), InOwnerTable)
```

<a id="sym-174531"></a>

## MaterialValidation::SMaterialInstanceTableRow::GenerateWidgetForColumn

Plugins/Editor/MaterialValidation/Source/Private/MaterialValidationToolkit.cpp, строка 959 · function

```
TSharedRef<SWidget> MaterialValidation::SMaterialInstanceTableRow::GenerateWidgetForColumn(const FName & ColumnId)
```

AST · строки 959–1017

```
961 Если (RowItem.IsValid())
964   Объявляет — const EMaterialInstanceStaticProperties Property = GetStaticPropertyFromColumnId(ColumnId);
965   Если (Property != EMaterialInstanceStaticProperties::Count)
967     Возвращает GenerateWidgetForStaticProperty(RowItem, Property)
971   Объявляет — const EMaterialUsage Usage = GetMaterialUsageFromColumnId(ColumnId);
972   Если (Usage != MATUSAGE_MAX)
974     Объявляет — const bool bValue = (RowItem->AssetData.StaticProperties.UsageFlags & (1u << Usage)) != 0;
975     Объявляет — const bool bModified = (RowItem->AssetData.StaticPropertyOverrideFlags.Override_UsageFlags & (1u << Usage)) != 0;
976     Возвращает SNew(STextBlock).Text(FText::AsNumber(bValue ? 1 : 0)).ColorAndOpacity(GetColor(bModified))
980   Объявляет — const int32 StaticSwitchIndex = GetStaticSwitchIndexFromColumnId(ColumnId, *ParameterNames);
981   Если (StaticSwitchIndex != INDEX_NONE)
983     Объявляет — const uint32 BitArrayIndex = StaticSwitchIndex / 32;
984     Объявляет — const uint32 BitIndex = StaticSwitchIndex % 32;
985     Объявляет — const bool bValue = (RowItem->AssetData.StaticSwitchOverrideValues[BitArrayIndex] & (1 << BitIndex)) != 0;
986     Объявляет — const bool bModified = RowItem->AssetData.StaticSwitchOverrideMask.IsValidIndex(BitArrayIndex) ? (RowItem->AssetData.StaticSwitchOverrideMask[BitArrayIndex] & (1 << BitIndex)) != 0 : false;
987     Возвращает SNew(STextBlock).Text(FText::AsNumber(bValue ? 1 : 0)).ColorAndOpacity(GetColor(bModified))
991   Объявляет — const int32 ComponentMaskIndex = GetComponentMaskIndexFromColumnId(ColumnId, *ParameterNames);
992   Если (ComponentMaskIndex != INDEX_NONE)
994     Объявляет — const uint32 BitArrayIndex = ComponentMaskIndex / 8;
995     Объявляет — const uint32 BitIndex = (ComponentMaskIndex * 4) % 32;
996     Объявляет — const uint32 Value = RowItem->AssetData.ComponentMaskOverrideValues[BitArrayIndex] >> BitIndex;
997     Объявляет — const uint32 Modified = RowItem->AssetData.ComponentMaskOverrideMask.IsValidIndex(BitArrayIndex) ? (RowItem->AssetData.ComponentMaskOverrideMask[BitArrayIndex] >> BitIndex) & 0xF : 0;
998     Объявляет — TStringBuilder<8> RGBA;
999     Вызывает RGBA.AppendChar(Value & 1 ? 'R' : '_')
1000     Вызывает RGBA.AppendChar(Value & 2 ? 'G' : '_')
1001     Вызывает RGBA.AppendChar(Value & 4 ? 'B' : '_')
1002     Вызывает RGBA.AppendChar(Value & 8 ? 'A' : '_')
1003     Возвращает SNew(STextBlock).Text(FText::FromString(*RGBA)).ColorAndOpacity(GetColor(Modified != 0))
1007   Объявляет — static const FNumberFormattingOptions FormatOptions = FNumberFormattingOptions().SetUseGrouping(false);
1008   Цикл — for (int32 Index = 0; Index < (int32)EMaterialPropertyCategory::Count; ++Index)
1010     Если (ColumnId == CategoryHashIds[Index])
1012       Возвращает SNew(STextBlock).Text(FText::AsNumber(RowItem->PerCategoryHash[Index], &FormatOptions))
1016 Возвращает SNew(STextBlock).Text(FText::FromString("?"))
```

<a id="sym-174532"></a>

## MaterialValidation::SMaterialInstanceTable::SLATE_BEGIN_ARGS

Plugins/Editor/MaterialValidation/Source/Private/MaterialValidationToolkit.cpp, строка 1057 · function

```
MaterialValidation::SMaterialInstanceTable::SLATE_BEGIN_ARGS(SMaterialInstanceTable)
```

AST · строки 1057–1057

```
1057 Пустое тело функции.
```

<a id="sym-174533"></a>

## MaterialValidation::SMaterialInstanceTable::SLATE_ARGUMENT

Plugins/Editor/MaterialValidation/Source/Private/MaterialValidationToolkit.cpp, строка 1058 · function

```
MaterialValidation::SMaterialInstanceTable::SLATE_ARGUMENT(TArray<TSharedPtr<FMaterialInstanceColumnData>>,InitialColumns)
```

Границы Ctags · строки 1058–1137

```
1066 Записывает в AllColumns значение InArgs._InitialColumns
1067 Записывает в AllRows значение InArgs._InitialRows
1068 Записывает в FilteredRows значение InArgs._InitialRows
1070 Записывает в ParameterNames значение InArgs._InitialParameterNames
1072 Записывает в SelectedCategory значение EMaterialPropertyCategory::StaticProperty
1074 Вызывает RowSearchText.Reset()
1075 Вызывает ColumnSearchText.Reset()
1076 Записывает в bUniqueInstances значение false
1078 Записывает в SortColumnId значение GetColumnIdFromStaticProperty(EMaterialInstanceStaticProperties::PermutationHash)
1079 Записывает в SortMode значение EColumnSortMode::Descending
1081 Записывает в HeaderRow значение SNew(SHeaderRow)
1083 Операция — ChildSlot [ SNew(SVerticalBox) +SVerticalBox::Slot().AutoHeight() [ SNew(SHorizontalBox) + SHorizontalBox::Slot().FillWidth(0.2).Padding(2) [ SNew(SComboButton) .OnGetMenuContent(this, &SMaterialInstanceTable::OnGetCategoryContent) .ButtonContent() [ SNew(STextBlock) .Text(this, &SMaterialInstanceTable::GetSelectedCategoryText) ] ] + SHorizontalBox::Slot().FillWidth(0.1).Padding(2) [ SNew(SCheckBox) .OnCheckStateChanged(this, &SMaterialInstanceTable::OnUniqueCheckboxChanged) [ SNew(STextBlock) .Text(LOCTEXT("Toolbox_UniqueCheckbox", "Unique")) ] ] + SHorizontalBox::Slot().FillWidth(0.4).Padding(2) [ SNew(SSearchBox) .HintText(LOCTEXT("MaterialInstanceSearchHint", "Filter By Asset")) .OnTextChanged(this, &SMaterialInstanceTable::OnRowSearchTextChanged) ] +SHorizontalBox::Slot().FillWidth(0.4).Padding(2) [ SNew(SSearchBox) .HintText(LOCTEXT("ColumnSearchHint", "Filter Columns")) .OnTextChanged(this, &SMaterialInstanceTable::OnColumnSearchTextChanged) ] ] +SVerticalBox::Slot().HAlign(HAlign_Fill).FillHeight(1.0f) [ SNew(SScrollBox) .Orientation(Orient_Horizontal) +SScrollBox::Slot() [ SAssignNew(ListView, SListView<TSharedPtr<FMaterialInstanceRowData>>) .HeaderRow(HeaderRow.ToSharedRef()) .ListItemsSource(&FilteredRows) .OnGenerateRow_Lambda([this](TSharedPtr<FMaterialInstanceRowData> InItem, const TSharedRef<STableViewBase>& InOwnerTable) { return SNew(SMaterialInstanceTableRow, InOwnerTable).Item(InItem).ParameterNames(ParameterNames); }) ] ] ]
```

<a id="sym-174534"></a>

## MaterialValidation::SMaterialInstanceTable::SLATE_ARGUMENT::__anon86d090d01802

Plugins/Editor/MaterialValidation/Source/Private/MaterialValidationToolkit.cpp, строка 1131 · function

```
MaterialValidation::SMaterialInstanceTable::SLATE_ARGUMENT::__anon86d090d01802(TSharedPtr<FMaterialInstanceRowData> InItem, const TSharedRef<STableViewBase>& InOwnerTable)
```

Лямбда AST · строки 1131–1133

```
1130 Захват лямбды — [this]
1132 Возвращает SNew(SMaterialInstanceTableRow, InOwnerTable).Item(InItem).ParameterNames(ParameterNames)
```

<a id="sym-174535"></a>

## MaterialValidation::SMaterialInstanceTable::SetContent

Plugins/Editor/MaterialValidation/Source/Private/MaterialValidationToolkit.cpp, строка 1140 · function

```
void MaterialValidation::SMaterialInstanceTable::SetContent(TArray<TSharedPtr<FMaterialInstanceRowData>> const & InRows,TArray<TSharedPtr<FMaterialInstanceColumnData>> const & InColumns,TSharedPtr<FMaterialInstanceParameterNames> InParameterNames)
```

AST · строки 1140–1160

```
1145 Записывает в AllRows значение InRows
1146 Записывает в AllColumns значение InColumns
1147 Записывает в ParameterNames значение InParameterNames
1150 Если (FindColumnById(SortColumnId) == nullptr)
1152   Записывает в SortColumnId значение GetColumnIdFromStaticProperty(EMaterialInstanceStaticProperties::PermutationHash)
1155 Вызывает UpdateHeaderRow()
1156 Вызывает UpdateColumnFilter()
1157 Вызывает UpdateRowFilter()
1158 Вызывает UpdateSort()
1159 Вызывает UpdateListView()
```

<a id="sym-174536"></a>

## MaterialValidation::SMaterialInstanceTable::OnGetCategoryContent

Plugins/Editor/MaterialValidation/Source/Private/MaterialValidationToolkit.cpp, строка 1164 · function

```
TSharedRef<SWidget> MaterialValidation::SMaterialInstanceTable::OnGetCategoryContent()
```

AST · строки 1164–1174

```
1166 Объявляет — const UEnum* Enum = StaticEnum<EMaterialPropertyCategory>();
1167 Объявляет — FMenuBuilder MenuBuilder(true, NULL);
1168 Цикл — for (int32 Index = 1; Index < (int32)EMaterialPropertyCategory::Count; ++Index)
1170   Объявляет — FUIAction ItemAction(FExecuteAction::CreateSP(this, &SMaterialInstanceTable::OnSelectCategory, Index));
1171   Вызывает MenuBuilder.AddMenuEntry(Enum->GetDisplayNameTextByIndex(Index), TAttribute<FText>(), FSlateIcon(), ItemAction)
1173 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-174537"></a>

## MaterialValidation::SMaterialInstanceTable::GetSelectedCategoryText

Plugins/Editor/MaterialValidation/Source/Private/MaterialValidationToolkit.cpp, строка 1177 · function

```
FText MaterialValidation::SMaterialInstanceTable::GetSelectedCategoryText() const
```

AST · строки 1177–1181

```
1179 Объявляет — const UEnum* Enum = StaticEnum<EMaterialPropertyCategory>();
1180 Возвращает Enum->GetDisplayNameTextByIndex((int32)SelectedCategory)
```

<a id="sym-174538"></a>

## MaterialValidation::SMaterialInstanceTable::UpdateListView

Plugins/Editor/MaterialValidation/Source/Private/MaterialValidationToolkit.cpp, строка 1184 · function

```
void MaterialValidation::SMaterialInstanceTable::UpdateListView()
```

AST · строки 1184–1190

```
1186 Если (ListView.IsValid())
1188   Вызывает ListView->RebuildList()
```

<a id="sym-174539"></a>

## MaterialValidation::SMaterialInstanceTable::UpdateHeaderRow

Plugins/Editor/MaterialValidation/Source/Private/MaterialValidationToolkit.cpp, строка 1193 · function

```
void MaterialValidation::SMaterialInstanceTable::UpdateHeaderRow()
```

AST · строки 1193–1227

```
1196 Объявляет — TArray<SHeaderRow::FColumn::FArguments> AllArgs;
1197 Вызывает AllArgs.Reserve(AllColumns.Num())
1199 Цикл — for (int32 Index = 0; Index < AllColumns.Num(); ++Index)
1201   Объявляет — TSharedPtr<FMaterialInstanceColumnData> const& Column = AllColumns[Index];
1202   Объявляет — SHeaderRow::FColumn::FArguments& Args = AllArgs.Add_GetRef(SHeaderRow::Column(Column->Id));
1204   Если (Column->Id == GetColumnIdFromStaticProperty(EMaterialInstanceStaticProperties::AssetPath))
1206     Вызывает Args .HAlignCell(HAlign_Left) .ManualWidth(GAssetNameColumnWidth) .ManualWidth_Lambda([]() { return GAssetNameColumnWidth; }) .OnWidthChanged_Lambda([](float NewWidth) { GAssetNameColumnWidth = NewWidth; })
1212   Иначе
1214     Вызывает Args .HAlignCell(HAlign_Center) .FixedWidth(120)
1219   Вызывает Args .HAlignHeader(HAlign_Center) .DefaultLabel(Column->Label).OnSort(this, &SMaterialInstanceTable::OnColumnSortModeChanged) .ShouldGenerateWidget(TAttribute<bool>::Create(TAttribute<bool>::FGetter::CreateSP(this, &SMaterialInstanceTable::ShouldShowColumn, Column->Id)))
1225 Вызывает HeaderRow->ClearColumns()
1226 Вызывает HeaderRow->AddColumns(AllArgs)
```

<a id="sym-174540"></a>

## MaterialValidation::SMaterialInstanceTable::UpdateHeaderRow::__anon86d090d01902

Plugins/Editor/MaterialValidation/Source/Private/MaterialValidationToolkit.cpp, строка 1209 · function

```
MaterialValidation::SMaterialInstanceTable::UpdateHeaderRow::__anon86d090d01902()
```

Лямбда AST · строки 1209–1209

```
1209 Захват лямбды — []
1209 Возвращает GAssetNameColumnWidth
```

<a id="sym-174541"></a>

## MaterialValidation::SMaterialInstanceTable::UpdateHeaderRow::__anon86d090d01a02

Plugins/Editor/MaterialValidation/Source/Private/MaterialValidationToolkit.cpp, строка 1210 · function

```
MaterialValidation::SMaterialInstanceTable::UpdateHeaderRow::__anon86d090d01a02(float NewWidth)
```

Лямбда AST · строки 1210–1210

```
1210 Захват лямбды — []
1210 Записывает в GAssetNameColumnWidth значение NewWidth
```

<a id="sym-174542"></a>

## MaterialValidation::SMaterialInstanceTable::OnSelectCategory

Plugins/Editor/MaterialValidation/Source/Private/MaterialValidationToolkit.cpp, строка 1230 · function

```
void MaterialValidation::SMaterialInstanceTable::OnSelectCategory(int32 Index)
```

AST · строки 1230–1237

```
1232 Записывает в SelectedCategory значение (EMaterialPropertyCategory)Index
1234 Вызывает UpdateRowFilter()
1235 Вызывает UpdateColumnFilter()
1236 Вызывает UpdateListView()
```

<a id="sym-174543"></a>

## MaterialValidation::SMaterialInstanceTable::OnRowSearchTextChanged

Plugins/Editor/MaterialValidation/Source/Private/MaterialValidationToolkit.cpp, строка 1240 · function

```
void MaterialValidation::SMaterialInstanceTable::OnRowSearchTextChanged(const FText & InText)
```

AST · строки 1240–1247

```
1242 Записывает в RowSearchText значение InText.ToString()
1244 Вызывает UpdateRowFilter()
1245 Вызывает UpdateSort()
1246 Вызывает UpdateListView()
```

<a id="sym-174544"></a>

## MaterialValidation::SMaterialInstanceTable::OnUniqueCheckboxChanged

Plugins/Editor/MaterialValidation/Source/Private/MaterialValidationToolkit.cpp, строка 1250 · function

```
void MaterialValidation::SMaterialInstanceTable::OnUniqueCheckboxChanged(ECheckBoxState NewState)
```

AST · строки 1250–1257

```
1252 Записывает в bUniqueInstances значение (NewState == ECheckBoxState::Checked)
1254 Вызывает UpdateRowFilter()
1255 Вызывает UpdateSort()
1256 Вызывает UpdateListView()
```

<a id="sym-174545"></a>

## MaterialValidation::SMaterialInstanceTable::UpdateRowFilter

Plugins/Editor/MaterialValidation/Source/Private/MaterialValidationToolkit.cpp, строка 1260 · function

```
void MaterialValidation::SMaterialInstanceTable::UpdateRowFilter()
```

AST · строки 1260–1285

```
1262 Вызывает FilteredRows.Reset()
1264 Объявляет — TSet<uint32> PermutationHashesSeen;
1266 Объявляет — FTextFilterExpressionEvaluator Filter(ETextFilterExpressionEvaluatorMode::BasicString);
1267 Вызывает Filter.SetFilterText(FText::FromString(RowSearchText))
1269 Перебор — for (const TSharedPtr<FMaterialInstanceRowData>& Row : AllRows)
1271   Если (RowSearchText.IsEmpty() || Filter.TestTextFilter(FBasicStringFilterExpressionContext(Row->AssetPath.ToString())))
1273     Если (bUniqueInstances)
1275       Объявляет — bool bInSet = false;
1276       Вызывает PermutationHashesSeen.Add(Row->PerCategoryHash[(uint32)SelectedCategory], &bInSet)
1277       Если (bInSet)
1279         Переходит к следующей итерации — continue;
1282     Вызывает FilteredRows.Add(Row)
```

<a id="sym-174546"></a>

## MaterialValidation::SMaterialInstanceTable::OnColumnSearchTextChanged

Plugins/Editor/MaterialValidation/Source/Private/MaterialValidationToolkit.cpp, строка 1288 · function

```
void MaterialValidation::SMaterialInstanceTable::OnColumnSearchTextChanged(const FText & InText)
```

AST · строки 1288–1294

```
1290 Записывает в ColumnSearchText значение InText.ToString()
1292 Вызывает UpdateColumnFilter()
1293 Вызывает UpdateListView()
```

<a id="sym-174547"></a>

## MaterialValidation::SMaterialInstanceTable::UpdateColumnFilter

Plugins/Editor/MaterialValidation/Source/Private/MaterialValidationToolkit.cpp, строка 1297 · function

```
void MaterialValidation::SMaterialInstanceTable::UpdateColumnFilter()
```

AST · строки 1297–1321

```
1299 Вызывает HiddenColumns.Reset()
1301 Цикл — for (int32 Index = 0; Index < AllColumns.Num(); ++Index)
1303   Объявляет — const TSharedPtr<FMaterialInstanceColumnData>& Column = AllColumns[Index];
1305   Если (Column->Category == EMaterialPropertyCategory::Default)
1308     Переходит к следующей итерации — continue;
1311   Если (Column->Category == SelectedCategory && (ColumnSearchText.IsEmpty() || Column->Label.ToString().Contains(ColumnSearchText, ESearchCase::IgnoreCase)))
1314     Переходит к следующей итерации — continue;
1317   Вызывает HiddenColumns.Add(Column->Id)
1320 Вызывает HeaderRow->RefreshColumns()
```

<a id="sym-174548"></a>

## MaterialValidation::SMaterialInstanceTable::ShouldShowColumn

Plugins/Editor/MaterialValidation/Source/Private/MaterialValidationToolkit.cpp, строка 1324 · function

```
bool MaterialValidation::SMaterialInstanceTable::ShouldShowColumn(FName ColumnId)
```

AST · строки 1324–1327

```
1326 Возвращает !HiddenColumns.Contains(ColumnId)
```

<a id="sym-174549"></a>

## MaterialValidation::SMaterialInstanceTable::OnColumnSortModeChanged

Plugins/Editor/MaterialValidation/Source/Private/MaterialValidationToolkit.cpp, строка 1330 · function

```
void MaterialValidation::SMaterialInstanceTable::OnColumnSortModeChanged(const EColumnSortPriority::Type SortPriority,const FName & ColumnId,const EColumnSortMode::Type InSortMode)
```

AST · строки 1330–1345

```
1332 Если (SortColumnId != ColumnId)
1335   Записывает в SortMode значение ColumnId == GetColumnIdFromStaticProperty(EMaterialInstanceStaticProperties::AssetPath) ? EColumnSortMode::Ascending : EColumnSortMode::Descending
1336   Записывает в SortColumnId значение ColumnId
1338 Иначе
1340   Записывает в SortMode значение SortMode == EColumnSortMode::Descending ? EColumnSortMode::Ascending : EColumnSortMode::Descending
1343 Вызывает UpdateSort()
1344 Вызывает UpdateListView()
```

<a id="sym-174550"></a>

## MaterialValidation::SMaterialInstanceTable::FindColumnById

Plugins/Editor/MaterialValidation/Source/Private/MaterialValidationToolkit.cpp, строка 1348 · function

```
TSharedPtr<FMaterialInstanceColumnData> * MaterialValidation::SMaterialInstanceTable::FindColumnById(FName Id)
```

AST · строки 1348–1354

```
1350 Возвращает AllColumns.FindByPredicate([ColumnId = Id](TSharedPtr<FMaterialInstanceColumnData> const& ColumnData) { return ColumnData->Id == ColumnId; })
```

<a id="sym-174551"></a>

## MaterialValidation::SMaterialInstanceTable::FindColumnById::__anon86d090d01b02

Plugins/Editor/MaterialValidation/Source/Private/MaterialValidationToolkit.cpp, строка 1351 · function

```
MaterialValidation::SMaterialInstanceTable::FindColumnById::__anon86d090d01b02(TSharedPtr<FMaterialInstanceColumnData> const& ColumnData)
```

Лямбда AST · строки 1351–1353

```
1350 Захват лямбды — [ColumnId = Id]
1352 Возвращает ColumnData->Id == ColumnId
```

<a id="sym-174552"></a>

## MaterialValidation::SMaterialInstanceTable::UpdateSort

Plugins/Editor/MaterialValidation/Source/Private/MaterialValidationToolkit.cpp, строка 1357 · function

```
void MaterialValidation::SMaterialInstanceTable::UpdateSort()
```

AST · строки 1357–1407

```
1359 Если (AllColumns.IsEmpty() || AllRows.IsEmpty())
1362   Завершает вызов без значения
1365 Если (HiddenColumns.Contains(SortColumnId))
1368   Завершает вызов без значения
1371 Объявляет — TSharedPtr<FMaterialInstanceColumnData>* SortColumnData = FindColumnById(SortColumnId);
1372 Если (!ensure(SortColumnData != nullptr))
1374   Завершает вызов без значения
1378 Объявляет — const bool bSortModifier = SortMode == EColumnSortMode::Descending;
1379 Объявляет — const EMaterialPropertyCategory Category = (*SortColumnData)->Category;
1382 Цикл — for (int32 Index = 0; Index < (int32)EMaterialPropertyCategory::Count; ++Index)
1384   Если (CategoryHashIds[Index] == SortColumnId)
1386     Вызывает SortByColumnHash(FilteredRows, Index, bSortModifier)
1387     Завершает вызов без значения
1391 Выбор ветви — switch (Category)
1393   Ветка EMaterialPropertyCategory::Default
1394   Ветка EMaterialPropertyCategory::StaticProperty
1395     Вызывает SortByStaticProperty(FilteredRows, GetStaticPropertyFromColumnId(SortColumnId), bSortModifier)
1396     Выходит из ближайшего цикла или switch — break;
1397   Ветка EMaterialPropertyCategory::UsageFlag
1398     Вызывает SortByUsage(FilteredRows, GetMaterialUsageFromColumnId(SortColumnId), bSortModifier)
1399     Выходит из ближайшего цикла или switch — break;
1400   Ветка EMaterialPropertyCategory::StaticSwitch
1401     Вызывает SortByStaticSwitch(FilteredRows, GetStaticSwitchIndexFromColumnId(SortColumnId, *ParameterNames), bSortModifier)
1402     Выходит из ближайшего цикла или switch — break;
1403   Ветка EMaterialPropertyCategory::ComponentMask
1404     Вызывает SortByComponentMask(FilteredRows, GetComponentMaskIndexFromColumnId(SortColumnId, *ParameterNames), bSortModifier)
1405     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-174553"></a>

## MaterialValidation::CreateMaterialInstanceTable

Plugins/Editor/MaterialValidation/Source/Private/MaterialValidationToolkit.cpp, строка 1411 · function

```
TSharedPtr<SMaterialInstanceTable> MaterialValidation::CreateMaterialInstanceTable()
```

AST · строки 1411–1418

```
1413 Объявляет — TArray<TSharedPtr<FMaterialInstanceColumnData>> Columns;
1414 Объявляет — TArray<TSharedPtr<FMaterialInstanceRowData>> Rows;
1415 Объявляет — TSharedPtr<FMaterialInstanceParameterNames> ParameterNames = MakeShared<FMaterialInstanceParameterNames>();
1417 Возвращает SNew(SMaterialInstanceTable).InitialColumns(Columns).InitialRows(Rows).InitialParameterNames(ParameterNames)
```

<a id="sym-174554"></a>

## MaterialValidation::MakeExperimentKey

Plugins/Editor/MaterialValidation/Source/Private/MaterialValidationToolkit.cpp, строка 1428 · function

```
FExperimentKey MaterialValidation::MakeExperimentKey(FMaterialValidationAssetData_MaterialInstance const & AssetData)
```

AST · строки 1428–1431

```
1430 Возвращает { AssetData.StaticProperties, AssetData.StaticSwitchOverrideValues, AssetData.ComponentMaskOverrideValues, AssetData.MaterialLayerHash }
```

<a id="sym-174555"></a>

## MaterialValidation::HashExperimentKey

Plugins/Editor/MaterialValidation/Source/Private/MaterialValidationToolkit.cpp, строка 1433 · function

```
uint32 MaterialValidation::HashExperimentKey(FExperimentKey const & Key)
```

Возвращает результат MaterialValidation::BuildPermutationHash с аргументами Key.StaticProperties, Key.SwitchValues, Key.MaskValues, Key.MaterialLayerHash. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1433–1436

```
1435 Возвращает MaterialValidation::BuildPermutationHash(Key.StaticProperties, Key.SwitchValues, Key.MaskValues, Key.MaterialLayerHash)
```

<a id="sym-174556"></a>

## MaterialValidation::RunExperiment

Plugins/Editor/MaterialValidation/Source/Private/MaterialValidationToolkit.cpp, строка 1440 · function

```
void MaterialValidation::RunExperiment(FString const & Name,TArray<TSharedPtr<FMaterialInstanceRowData>> const & InstanceRows,int32 BaselineCount,TArray<TSharedPtr<FExperimentData>> & OutputRows,FExperimentKeyModifier Modifier)
```

AST · строки 1440–1466

```
1447 Если (BaselineCount > 0 && InstanceRows.Num())
1449   Объявляет — TSet<uint32> HypotheticalHashes;
1450   Перебор — for (auto const& Row : InstanceRows)
1452     Вызывает HypotheticalHashes.Add(HashExperimentKey(Modifier(MakeExperimentKey(Row->AssetData))))
1455   Объявляет — const uint32 Reduction = FMath::Max(0, BaselineCount - (int32)HypotheticalHashes.Num());
1457   Если (Reduction > 0)
1459     Объявляет — auto Result = MakeShared<FExperimentData>();
1460     Записывает в Result->Name значение Name
1461     Записывает в Result->ReductionCount значение Reduction
1462     Записывает в Result->ReductionPercent значение (float)Reduction / BaselineCount
1463     Вызывает OutputRows.Add(Result)
```

<a id="sym-174557"></a>

## MaterialValidation::UpdateMaterialInstanceTables

Plugins/Editor/MaterialValidation/Source/Private/MaterialValidationToolkit.cpp, строка 1469 · function

```
void MaterialValidation::UpdateMaterialInstanceTables(TSharedPtr<SMaterialInstanceTable> InMaterialTable,TSharedPtr<SExperimentsTable> InExperimentsTable,UMaterialValidationGroup const * InGroup,FSoftObjectPath const & InMaterialPath)
```

AST · строки 1469–1621

```
1476 Объявляет — FMaterialDatabaseAssetHierarchyInfo AssetInfo;
1477 Вызывает UMaterialValidationLibrary::GetMaterialHierarchyInfo(InGroup, InMaterialPath, AssetInfo)
1480 Объявляет — TArray<TSharedPtr<FMaterialInstanceRowData>> Rows;
1481 Объявляет — const int32 NumMaterialInstances = AssetInfo.MaterialPaths.Num();
1482 Цикл — for (int32 Index = 0; Index < NumMaterialInstances; ++Index)
1484   Вызывает Rows.Add(MakeShared<FMaterialInstanceRowData>(AssetInfo.MaterialPaths[Index], Index, AssetInfo.MaterialAssetDatas[Index]))
1488 Объявляет — TArray<TSharedPtr<FMaterialInstanceColumnData>> Columns;
1489 Если (Rows.Num())
1492   Цикл — for (int32 PropertyIndex = 0; PropertyIndex < 2; ++PropertyIndex)
1494     Вызывает Columns.Add(MakeShared<FMaterialInstanceColumnData>(StaticPropertyInfos[PropertyIndex].ColumnId, FText::FromString(StaticPropertyInfos[PropertyIndex].PropertyName), StaticPropertyInfos[PropertyIndex].Category))
1498   Вызывает Columns.Add(MakeShared<FMaterialInstanceColumnData>(CategoryHashIds[(int32)EMaterialPropertyCategory::StaticProperty], LOCTEXT("Toolkit_StaticPropertyHash","Static Property Hash"), EMaterialPropertyCategory::StaticProperty))
1499   Вызывает Columns.Add(MakeShared<FMaterialInstanceColumnData>(CategoryHashIds[(int32)EMaterialPropertyCategory::UsageFlag], LOCTEXT("Toolkit_UsageHash","Usage Hash"), EMaterialPropertyCategory::UsageFlag))
1500   Вызывает Columns.Add(MakeShared<FMaterialInstanceColumnData>(CategoryHashIds[(int32)EMaterialPropertyCategory::StaticSwitch], LOCTEXT("Toolkit_StaticSwitchHash","Static Switch Hash"), EMaterialPropertyCategory::StaticSwitch))
1501   Вызывает Columns.Add(MakeShared<FMaterialInstanceColumnData>(CategoryHashIds[(int32)EMaterialPropertyCategory::ComponentMask], LOCTEXT("Toolkit_ComponentMaskHash","Component Mask Hash"), EMaterialPropertyCategory::ComponentMask))
1504   Цикл — for (int32 PropertyIndex = 2; PropertyIndex < (int32)EMaterialInstanceStaticProperties::Count; ++PropertyIndex)
1506     Вызывает Columns.Add(MakeShared<FMaterialInstanceColumnData>(StaticPropertyInfos[PropertyIndex].ColumnId, FText::FromString(StaticPropertyInfos[PropertyIndex].PropertyName), StaticPropertyInfos[PropertyIndex].Category))
1508   Цикл — for (int32 UsageIndex = 0; UsageIndex < MATUSAGE_MAX; ++UsageIndex)
1510     Вызывает Columns.Add(MakeShared<FMaterialInstanceColumnData>(UsageColumnIds[UsageIndex], FText::FromString(UMaterialInterface::GetUsageName((EMaterialUsage)UsageIndex)), EMaterialPropertyCategory::UsageFlag))
1512   Перебор — for (FName& Name : AssetInfo.StaticSwitchNames)
1514     Вызывает Columns.Add(MakeShared<FMaterialInstanceColumnData>(Name, FText::FromName(Name), EMaterialPropertyCategory::StaticSwitch))
1516   Перебор — for (FName& Name : AssetInfo.ComponentMaskNames)
1518     Вызывает Columns.Add(MakeShared<FMaterialInstanceColumnData>(Name, FText::FromName(Name), EMaterialPropertyCategory::ComponentMask))
1523 Объявляет — TSharedPtr<FMaterialInstanceParameterNames> ParameterNames = MakeShared<FMaterialInstanceParameterNames>();
1525 Записывает в ParameterNames->StaticSwitches значение MoveTemp(AssetInfo.StaticSwitchNames)
1526 Записывает в ParameterNames->ComponentMasks значение MoveTemp(AssetInfo.ComponentMaskNames)
1528 Цикл — for (int32 Index = 0; Index < ParameterNames->StaticSwitches.Num(); ++Index)
1530   Вызывает ParameterNames->StaticSwitchNameToIndex.Add(ParameterNames->StaticSwitches[Index], Index)
1532 Цикл — for (int32 Index = 0; Index < ParameterNames->ComponentMasks.Num(); ++Index)
1534   Вызывает ParameterNames->ComponentMaskNameToIndex.Add(ParameterNames->ComponentMasks[Index], Index)
1538 Вызывает InMaterialTable->SetContent(Rows, Columns, ParameterNames)
1541 Объявляет — TArray<TSharedPtr<FExperimentData>> ExperimentRows;
1543 Если (Rows.Num())
1545   Объявляет — TSet<uint32> BaselineHashes;
1546   Перебор — for (auto const& Row : Rows)
1548     Вызывает BaselineHashes.Add(HashExperimentKey(MakeExperimentKey(Row->AssetData)))
1550   Объявляет — const int32 BaselineCount = BaselineHashes.Num();
1552   Вызывает RunExperiment(TEXT("No-op"), Rows, BaselineCount, ExperimentRows, [](FExperimentKey Key) { return Key; })
1556   Вызывает ensure(ExperimentRows.Num() == 0)
1558   Вызывает RunExperiment(TEXT("Normalize OpacityMaskClipValue"), Rows, BaselineCount, ExperimentRows, [](FExperimentKey Key) { Key.StaticProperties.OpacityMaskClipValue = 0.f; return Key; })
1561   Цикл — for (int32 SwitchIndex = 0; SwitchIndex < ParameterNames->StaticSwitches.Num(); ++SwitchIndex)
1563     Вызывает RunExperiment( FString::Printf(TEXT("Eliminate Switch %s"), *ParameterNames->StaticSwitches[SwitchIndex].ToString()), Rows, BaselineCount, ExperimentRows, [SwitchIndex](FExperimentKey Key) { const uint32 DwordIndex = SwitchIndex / 32; const uint32 BitIndex = SwitchIndex % 32; if (DwordIndex < (uint32)Key.SwitchValues.Num()) { Key.SwitchValues[DwordIndex] &= ~(1u << BitIndex); } return Key; })
1578   Если (!ParameterNames->ComponentMasks.IsEmpty())
1581     Объявляет — TArray<uint32> const& BaseMaskValues = Rows[0]->AssetData.ComponentMaskOverrideValues;
1582     Объявляет — const int32 NumMasks = ParameterNames->ComponentMasks.Num();
1584     Объявляет — TArray<uint32> SingleChannelClearMask;
1585     Вызывает SingleChannelClearMask.SetNumZeroed(BaseMaskValues.Num())
1587     Цикл — for (int32 Index = 0; Index < NumMasks; ++Index)
1589       Объявляет — const uint32 DwordIndex = Index / 8;
1590       Объявляет — const uint32 BitIndex = (Index * 4) % 32;
1591       Если (DwordIndex < (uint32)BaseMaskValues.Num())
1593         Объявляет — const uint32 Nibble = (BaseMaskValues[DwordIndex] >> BitIndex) & 0xf;
1594         Объявляет — const bool bSingleChannel = Nibble != 0 && (Nibble & (Nibble - 1)) == 0;
1595         Если (bSingleChannel)
1597           Обновляет SingleChannelClearMask[DwordIndex] операцией |= с (0xfu << BitIndex)
1602     Вызывает RunExperiment(TEXT("Single-channel Component Masks to ChannelMaskParameter"), Rows, BaselineCount, ExperimentRows, [SingleChannelClearMask](FExperimentKey Key) { for (int32 i = 0; i < Key.MaskValues.Num() && i < SingleChannelClearMask.Num(); ++i) { Key.MaskValues[i] &= ~SingleChannelClearMask[i]; } return Key; })
1615 Вызывает ExperimentRows.Sort([](TSharedPtr<FExperimentData> const& A, TSharedPtr<FExperimentData> const& B) { return A->ReductionPercent > B->ReductionPercent; })
1620 Вызывает InExperimentsTable->SetContent(ExperimentRows)
```

<a id="sym-174558"></a>

## MaterialValidation::UpdateMaterialInstanceTables::__anon86d090d01c02

Plugins/Editor/MaterialValidation/Source/Private/MaterialValidationToolkit.cpp, строка 1553 · function

```
MaterialValidation::UpdateMaterialInstanceTables::__anon86d090d01c02(FExperimentKey Key)
```

Лямбда AST · строки 1553–1553

```
1553 Захват лямбды — []
1553 Возвращает Key
```

<a id="sym-174559"></a>

## MaterialValidation::UpdateMaterialInstanceTables::__anon86d090d01d02

Plugins/Editor/MaterialValidation/Source/Private/MaterialValidationToolkit.cpp, строка 1559 · function

```
MaterialValidation::UpdateMaterialInstanceTables::__anon86d090d01d02(FExperimentKey Key)
```

Лямбда AST · строки 1559–1559

```
1559 Захват лямбды — []
1559 Записывает в Key.StaticProperties.OpacityMaskClipValue значение 0.f
1559 Возвращает Key
```

<a id="sym-174560"></a>

## MaterialValidation::UpdateMaterialInstanceTables::__anon86d090d01e02

Plugins/Editor/MaterialValidation/Source/Private/MaterialValidationToolkit.cpp, строка 1567 · function

```
MaterialValidation::UpdateMaterialInstanceTables::__anon86d090d01e02(FExperimentKey Key)
```

Лямбда AST · строки 1567–1575

```
1566 Захват лямбды — [SwitchIndex]
1568 Объявляет — const uint32 DwordIndex = SwitchIndex / 32;
1569 Объявляет — const uint32 BitIndex = SwitchIndex % 32;
1570 Если (DwordIndex < (uint32)Key.SwitchValues.Num())
1572   Обновляет Key.SwitchValues[DwordIndex] операцией &= с ~(1u << BitIndex)
1574 Возвращает Key
```

<a id="sym-174561"></a>

## MaterialValidation::UpdateMaterialInstanceTables::__anon86d090d01f02

Plugins/Editor/MaterialValidation/Source/Private/MaterialValidationToolkit.cpp, строка 1604 · function

```
MaterialValidation::UpdateMaterialInstanceTables::__anon86d090d01f02(FExperimentKey Key)
```

Лямбда AST · строки 1604–1610

```
1603 Захват лямбды — [SingleChannelClearMask]
1605 Цикл — for (int32 i = 0; i < Key.MaskValues.Num() && i < SingleChannelClearMask.Num(); ++i)
1607   Обновляет Key.MaskValues[i] операцией &= с ~SingleChannelClearMask[i]
1609 Возвращает Key
```

<a id="sym-174562"></a>

## MaterialValidation::UpdateMaterialInstanceTables::__anon86d090d02002

Plugins/Editor/MaterialValidation/Source/Private/MaterialValidationToolkit.cpp, строка 1616 · function

```
MaterialValidation::UpdateMaterialInstanceTables::__anon86d090d02002(TSharedPtr<FExperimentData> const& A, TSharedPtr<FExperimentData> const& B)
```

Лямбда AST · строки 1616–1618

```
1615 Захват лямбды — []
1617 Возвращает A->ReductionPercent > B->ReductionPercent
```

<a id="sym-174563"></a>

## FMaterialValidationToolkit::GetReferencerName

Plugins/Editor/MaterialValidation/Source/Private/MaterialValidationToolkit.cpp, строка 1657 · function

```
FString FMaterialValidationToolkit::GetReferencerName() const
```

Возвращает результат TEXT с аргументами "FMaterialValidationToolkit". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1657–1660

```
1659 Возвращает TEXT("FMaterialValidationToolkit")
```

<a id="sym-174564"></a>

## FMaterialValidationToolkit::AddReferencedObjects

Plugins/Editor/MaterialValidation/Source/Private/MaterialValidationToolkit.cpp, строка 1662 · function

```
void FMaterialValidationToolkit::AddReferencedObjects(FReferenceCollector & Collector)
```

Передаёт управление Collector.AddReferencedObject с аргументами EditGroup. Сам вызов записан как отдельная инструкция.

AST · строки 1662–1665

```
1664 Вызывает Collector.AddReferencedObject(EditGroup)
```

<a id="sym-174565"></a>

## FMaterialValidationToolkit::GetToolkitFName

Plugins/Editor/MaterialValidation/Source/Private/MaterialValidationToolkit.cpp, строка 1669 · function

```
FName FMaterialValidationToolkit::GetToolkitFName() const
```

Возвращает результат FName с аргументами "MaterialValidation". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1669–1672

```
1671 Возвращает FName("MaterialValidation")
```

<a id="sym-174566"></a>

## FMaterialValidationToolkit::GetBaseToolkitName

Plugins/Editor/MaterialValidation/Source/Private/MaterialValidationToolkit.cpp, строка 1674 · function

```
FText FMaterialValidationToolkit::GetBaseToolkitName() const
```

Возвращает результат LOCTEXT с аргументами "Toolkit_AppLabel", "MaterialValidation". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1674–1677

```
1676 Возвращает LOCTEXT("Toolkit_AppLabel", "MaterialValidation")
```

<a id="sym-174567"></a>

## FMaterialValidationToolkit::GetWorldCentricTabPrefix

Plugins/Editor/MaterialValidation/Source/Private/MaterialValidationToolkit.cpp, строка 1679 · function

```
FString FMaterialValidationToolkit::GetWorldCentricTabPrefix() const
```

AST · строки 1679–1682

```
1681 Возвращает LOCTEXT("Toolkit_TabPrefix", "MaterialValidation").ToString()
```

<a id="sym-174568"></a>

## FMaterialValidationToolkit::GetWorldCentricTabColorScale

Plugins/Editor/MaterialValidation/Source/Private/MaterialValidationToolkit.cpp, строка 1684 · function

```
FLinearColor FMaterialValidationToolkit::GetWorldCentricTabColorScale() const
```

Возвращает результат FLinearColor с аргументами 0.0f, 0.0f, 0.2f, 0.5f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1684–1687

```
1686 Возвращает FLinearColor(0.0f, 0.0f, 0.2f, 0.5f)
```

<a id="sym-174569"></a>

## FMaterialValidationToolkit::RegisterTabSpawners

Plugins/Editor/MaterialValidation/Source/Private/MaterialValidationToolkit.cpp, строка 1689 · function

```
void FMaterialValidationToolkit::RegisterTabSpawners(const TSharedRef<class FTabManager> & InTabManager)
```

AST · строки 1689–1717

```
1691 Записывает в WorkspaceMenuCategory значение InTabManager->AddLocalWorkspaceMenuCategory(LOCTEXT("Toolkit_WorkspaceMenuCatgory", "Material Validation"))
1693 Вызывает InTabManager->RegisterTabSpawner(TabId_Details, FOnSpawnTab::CreateSP(this, &FMaterialValidationToolkit::SpawnDetailsTab)) .SetDisplayName(LOCTEXT("Toolkit_DetailsTab_DisplayName", "Details")) .SetGroup(WorkspaceMenuCategory.ToSharedRef()) .SetIcon(FSlateIcon(FAppStyle::GetAppStyleSetName(), "LevelEditor.Tabs.Details"))
1698 Вызывает InTabManager->RegisterTabSpawner(TabId_Materials, FOnSpawnTab::CreateSP(this, &FMaterialValidationToolkit::SpawnMaterialsTab)) .SetDisplayName(LOCTEXT("Toolkit_MaterialsTab_DisplayName", "Materials")) .SetGroup(WorkspaceMenuCategory.ToSharedRef()) .SetIcon(FSlateIcon(FAppStyle::GetAppStyleSetName(), "LevelEditor.Tabs.StatsViewer"))
1703 Вызывает InTabManager->RegisterTabSpawner(TabId_MaterialInstances, FOnSpawnTab::CreateSP(this, &FMaterialValidationToolkit::SpawnMaterialInstancesTab)) .SetDisplayName(LOCTEXT("Toolkit_MaterialInstancesTab_DisplayName", "Material Instances")) .SetGroup(WorkspaceMenuCategory.ToSharedRef()) .SetIcon(FSlateIcon(FAppStyle::GetAppStyleSetName(), "LevelEditor.Tabs.StatsViewer"))
1708 Вызывает InTabManager->RegisterTabSpawner(TabId_Experiments, FOnSpawnTab::CreateSP(this, &FMaterialValidationToolkit::SpawnExperimentsTab)) .SetDisplayName(LOCTEXT("Toolkit_ExperimentsTab_DisplayName", "Experiments")) .SetGroup(WorkspaceMenuCategory.ToSharedRef()) .SetIcon(FSlateIcon(FAppStyle::GetAppStyleSetName(), "LevelEditor.Tabs.StatsViewer"))
1713 Вызывает InTabManager->RegisterTabSpawner(TabId_Changelists, FOnSpawnTab::CreateSP(this, &FMaterialValidationToolkit::SpawnChangelistsTab)) .SetDisplayName(LOCTEXT("Toolkit_ChangelistsTab_DisplayName", "Changelists")) .SetGroup(WorkspaceMenuCategory.ToSharedRef()) .SetIcon(FSlateIcon(FAppStyle::GetAppStyleSetName(), "LevelEditor.Tabs.StatsViewer"))
```

<a id="sym-174570"></a>

## FMaterialValidationToolkit::UnregisterTabSpawners

Plugins/Editor/MaterialValidation/Source/Private/MaterialValidationToolkit.cpp, строка 1719 · function

```
void FMaterialValidationToolkit::UnregisterTabSpawners(const TSharedRef<class FTabManager> & InTabManager)
```

AST · строки 1719–1727

```
1721 Вызывает FAssetEditorToolkit::UnregisterTabSpawners(InTabManager)
1722 Вызывает InTabManager->UnregisterTabSpawner(TabId_Details)
1723 Вызывает InTabManager->UnregisterTabSpawner(TabId_Materials)
1724 Вызывает InTabManager->UnregisterTabSpawner(TabId_MaterialInstances)
1725 Вызывает InTabManager->UnregisterTabSpawner(TabId_Experiments)
1726 Вызывает InTabManager->UnregisterTabSpawner(TabId_Changelists)
```

<a id="sym-174571"></a>

## FMaterialValidationToolkit::SpawnDetailsTab

Plugins/Editor/MaterialValidation/Source/Private/MaterialValidationToolkit.cpp, строка 1730 · function

```
TSharedRef<SDockTab> FMaterialValidationToolkit::SpawnDetailsTab(const FSpawnTabArgs & Args)
```

AST · строки 1730–1737

```
1732 Возвращает SNew(SDockTab) .Label(LOCTEXT("Toolkit_DetailsTab_Label", "Details")) [ DetailsView.ToSharedRef() ]
```

<a id="sym-174572"></a>

## FMaterialValidationToolkit::SpawnMaterialsTab

Plugins/Editor/MaterialValidation/Source/Private/MaterialValidationToolkit.cpp, строка 1739 · function

```
TSharedRef<SDockTab> FMaterialValidationToolkit::SpawnMaterialsTab(const FSpawnTabArgs & Args)
```

AST · строки 1739–1746

```
1741 Возвращает SNew(SDockTab) .Label(LOCTEXT("Toolkit_Materials_Label", "Materials")) [ MaterialTable.ToSharedRef() ]
```

<a id="sym-174573"></a>

## FMaterialValidationToolkit::SpawnExperimentsTab

Plugins/Editor/MaterialValidation/Source/Private/MaterialValidationToolkit.cpp, строка 1748 · function

```
TSharedRef<SDockTab> FMaterialValidationToolkit::SpawnExperimentsTab(const FSpawnTabArgs & Args)
```

AST · строки 1748–1755

```
1750 Возвращает SNew(SDockTab) .Label(LOCTEXT("Toolkit_Experiments_Label", "Experiments")) [ ExperimentsTable.ToSharedRef() ]
```

<a id="sym-174574"></a>

## FMaterialValidationToolkit::SpawnMaterialInstancesTab

Plugins/Editor/MaterialValidation/Source/Private/MaterialValidationToolkit.cpp, строка 1757 · function

```
TSharedRef<SDockTab> FMaterialValidationToolkit::SpawnMaterialInstancesTab(const FSpawnTabArgs & Args)
```

AST · строки 1757–1764

```
1759 Возвращает SNew(SDockTab) .Label(LOCTEXT("Toolkit_MaterialInstances_Label", "Material Instances")) [ MaterialInstanceTable.ToSharedRef() ]
```

<a id="sym-174575"></a>

## FMaterialValidationToolkit::SpawnChangelistsTab

Plugins/Editor/MaterialValidation/Source/Private/MaterialValidationToolkit.cpp, строка 1766 · function

```
TSharedRef<SDockTab> FMaterialValidationToolkit::SpawnChangelistsTab(FSpawnTabArgs const & Args)
```

AST · строки 1766–1773

```
1768 Возвращает SNew(SDockTab) .Label(LOCTEXT("Toolkit_Changelists_Label", "Changelists")) [ ChangelistsTab.ToSharedRef() ]
```

<a id="sym-174576"></a>

## FMaterialValidationToolkit::Initialize

Plugins/Editor/MaterialValidation/Source/Private/MaterialValidationToolkit.cpp, строка 1776 · function

```
void FMaterialValidationToolkit::Initialize(const EToolkitMode::Type Mode,const TSharedPtr<class IToolkitHost> & InitToolkitHost,UMaterialValidationGroup * InGroup)
```

AST · строки 1776–1814

```
1778 Записывает в EditGroup значение InGroup
1780 Объявляет — FPropertyEditorModule& PropertyEditorModule = FModuleManager::LoadModuleChecked<FPropertyEditorModule>("PropertyEditor");
1782 Объявляет — FDetailsViewArgs Args;
1783 Записывает в Args.bHideSelectionTip значение true
1784 Записывает в Args.NotifyHook значение this
1785 Записывает в DetailsView значение PropertyEditorModule.CreateDetailView(Args)
1786 Вызывает DetailsView->SetObject(EditGroup)
1788 Записывает в MaterialTable значение MaterialValidation::CreateMaterialTable(EditGroup, MaterialValidation::FOnRowItemSelect::CreateSP(this, &FMaterialValidationToolkit::OnRowItemSelect))
1790 Записывает в MaterialInstanceTable значение MaterialValidation::CreateMaterialInstanceTable()
1791 Записывает в ExperimentsTable значение MaterialValidation::CreateExperimentsTable()
1792 Записывает в ChangelistsTab значение MaterialValidation::CreateChangelistTab()
1794 Объявляет — const TSharedRef<FTabManager::FLayout> Layout = FTabManager::NewLayout("MaterialValidationGroupLayout_v7") ->AddArea ( FTabManager::NewPrimaryArea()->SetOrientation(Orient_Horizontal) ->Split ( FTabManager::NewSplitter()->SetOrientation(Orient_Vertical) ->Split(FTabManager::NewStack() ->AddTab(TabId_Details, ETabState::OpenedTab) ->SetForegroundTab(TabId_Details)) ->Split(FTabManager::NewStack() ->AddTab(TabId_Materials, ETabState::OpenedTab) ->AddTab(TabId_Changelists, ETabState::ClosedTab)) ->Split(FTabManager::NewStack() ->AddTab(TabId_MaterialInstances, ETabState::ClosedTab) ->AddTab(TabId_Experiments, ETabState::ClosedTab)) ) );
1813 Вызывает InitAssetEditor(Mode, InitToolkitHost, GetToolkitFName(), Layout, true /*bCreateDefaultStandaloneMenu*/, true /*bCreateDefaultToolbar*/, EditGroup)
```

<a id="sym-174577"></a>

## FMaterialValidationToolkit::OnRowItemSelect

Plugins/Editor/MaterialValidation/Source/Private/MaterialValidationToolkit.cpp, строка 1817 · function

```
void FMaterialValidationToolkit::OnRowItemSelect(TSharedPtr<MaterialValidation::FMaterialStats> InMaterialStats)
```

AST · строки 1817–1832

```
1819 Вызывает MaterialValidation::UpdateMaterialInstanceTables(MaterialInstanceTable, ExperimentsTable, EditGroup, InMaterialStats->AssetPath)
1821 Объявляет — TSharedPtr<SDockTab> InstancesTab = GetTabManager()->FindExistingLiveTab(TabId_MaterialInstances);
1822 Объявляет — TSharedPtr<SDockTab> ExperimentsTab = GetTabManager()->FindExistingLiveTab(TabId_Experiments);
1824 Объявляет — const bool bExperimentsForeground = ExperimentsTab.IsValid() && ExperimentsTab->IsForeground();
1827 Если (!InstancesTab.IsValid())
1827   Вызывает InvokeTab(TabId_MaterialInstances)
1828 Если (!ExperimentsTab.IsValid())
1828   Вызывает InvokeTab(TabId_Experiments)
1831 Вызывает InvokeTab(bExperimentsForeground ? TabId_Experiments : TabId_MaterialInstances)
```

<a id="sym-174578"></a>

## UAssetDefinition_MaterialValidationGroup::GetAssetDisplayName

Plugins/Editor/MaterialValidation/Source/Private/MaterialValidationToolkit.cpp, строка 1841 · function

```
FText UAssetDefinition_MaterialValidationGroup::GetAssetDisplayName() const
```

Возвращает результат LOCTEXT с аргументами "Asset_DisplayName", "Material Validation Group". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1841–1844

```
1843 Возвращает LOCTEXT("Asset_DisplayName", "Material Validation Group")
```

<a id="sym-174579"></a>

## UAssetDefinition_MaterialValidationGroup::GetAssetColor

Plugins/Editor/MaterialValidation/Source/Private/MaterialValidationToolkit.cpp, строка 1846 · function

```
FLinearColor UAssetDefinition_MaterialValidationGroup::GetAssetColor() const
```

AST · строки 1846–1849

```
1848 Возвращает FLinearColor::Gray
```

<a id="sym-174580"></a>

## UAssetDefinition_MaterialValidationGroup::GetAssetClass

Plugins/Editor/MaterialValidation/Source/Private/MaterialValidationToolkit.cpp, строка 1851 · function

```
TSoftClassPtr<UObject> UAssetDefinition_MaterialValidationGroup::GetAssetClass() const
```

Возвращает результат UMaterialValidationGroup::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1851–1854

```
1853 Возвращает UMaterialValidationGroup::StaticClass()
```

<a id="sym-174581"></a>

## UAssetDefinition_MaterialValidationGroup::GetAssetCategories

Plugins/Editor/MaterialValidation/Source/Private/MaterialValidationToolkit.cpp, строка 1856 · function

```
TConstArrayView<FAssetCategoryPath> UAssetDefinition_MaterialValidationGroup::GetAssetCategories() const
```

AST · строки 1856–1860

```
1858 Объявляет — static TArray<FAssetCategoryPath> Categories = { EAssetCategoryPaths::Material };
1859 Возвращает Categories
```

<a id="sym-174582"></a>

## UAssetDefinition_MaterialValidationGroup::OpenAssets

Plugins/Editor/MaterialValidation/Source/Private/MaterialValidationToolkit.cpp, строка 1862 · function

```
EAssetCommandResult UAssetDefinition_MaterialValidationGroup::OpenAssets(const FAssetOpenArgs & OpenArgs) const
```

AST · строки 1862–1871

```
1864 Перебор — for (UMaterialValidationGroup* Group : OpenArgs.LoadObjects<UMaterialValidationGroup>())
1866   Объявляет — TSharedRef<FMaterialValidationToolkit> NewToolkit(new FMaterialValidationToolkit());
1867   Вызывает NewToolkit->Initialize(OpenArgs.GetToolkitMode(), OpenArgs.ToolkitHost, Group)
1870 Возвращает EAssetCommandResult::Handled
```

<a id="sym-174583"></a>

## UAssetDefinition_MaterialValidationGroup::PerformAssetDiff

Plugins/Editor/MaterialValidation/Source/Private/MaterialValidationToolkit.cpp, строка 1873 · function

```
EAssetCommandResult UAssetDefinition_MaterialValidationGroup::PerformAssetDiff(const FAssetDiffArgs & DiffArgs) const
```

AST · строки 1873–1885

```
1875 Объявляет — UMaterialValidationGroup const* OldGroup = Cast<UMaterialValidationGroup>(DiffArgs.OldAsset);
1876 Объявляет — UMaterialValidationGroup const* NewGroup = Cast<UMaterialValidationGroup>(DiffArgs.NewAsset);
1878 Если (OldGroup == nullptr && NewGroup == nullptr)
1880   Возвращает EAssetCommandResult::Unhandled
1883 Вызывает SMaterialValidationGroupDiff::CreateDiffWindow(OldGroup, NewGroup, DiffArgs.OldRevision, DiffArgs.NewRevision)
1884 Возвращает EAssetCommandResult::Handled
```

<a id="sym-174584"></a>

## UAssetDefinition_MaterialValidationGroup::GetAssetDisplayName

Plugins/Editor/MaterialValidation/Source/Private/MaterialValidationToolkit.h, строка 14 · prototype

```
FText UAssetDefinition_MaterialValidationGroup::GetAssetDisplayName() const
```

[Разбор связанной реализации](symbols-0175.md#sym-174578)

<a id="sym-174585"></a>

## UAssetDefinition_MaterialValidationGroup::GetAssetColor

Plugins/Editor/MaterialValidation/Source/Private/MaterialValidationToolkit.h, строка 15 · prototype

```
FLinearColor UAssetDefinition_MaterialValidationGroup::GetAssetColor() const
```

[Разбор связанной реализации](symbols-0175.md#sym-174579)

<a id="sym-174586"></a>

## UAssetDefinition_MaterialValidationGroup::GetAssetClass

Plugins/Editor/MaterialValidation/Source/Private/MaterialValidationToolkit.h, строка 16 · prototype

```
TSoftClassPtr<UObject> UAssetDefinition_MaterialValidationGroup::GetAssetClass() const
```

[Разбор связанной реализации](symbols-0175.md#sym-174580)

<a id="sym-174587"></a>

## UAssetDefinition_MaterialValidationGroup::GetAssetCategories

Plugins/Editor/MaterialValidation/Source/Private/MaterialValidationToolkit.h, строка 17 · prototype

```
TConstArrayView<FAssetCategoryPath> UAssetDefinition_MaterialValidationGroup::GetAssetCategories() const
```

[Разбор связанной реализации](symbols-0175.md#sym-174581)

<a id="sym-174588"></a>

## UAssetDefinition_MaterialValidationGroup::OpenAssets

Plugins/Editor/MaterialValidation/Source/Private/MaterialValidationToolkit.h, строка 18 · prototype

```
EAssetCommandResult UAssetDefinition_MaterialValidationGroup::OpenAssets(const FAssetOpenArgs & OpenArgs) const
```

[Разбор связанной реализации](symbols-0175.md#sym-174582)

<a id="sym-174589"></a>

## UAssetDefinition_MaterialValidationGroup::PerformAssetDiff

Plugins/Editor/MaterialValidation/Source/Private/MaterialValidationToolkit.h, строка 19 · prototype

```
EAssetCommandResult UAssetDefinition_MaterialValidationGroup::PerformAssetDiff(const FAssetDiffArgs & DiffArgs) const
```

[Разбор связанной реализации](symbols-0175.md#sym-174583)

<a id="sym-174590"></a>

## MaterialValidation::GenerateAssetPathWidget

Plugins/Editor/MaterialValidation/Source/Private/MaterialValidationToolkitShared.h, строка 19 · prototype

```
TSharedRef<SWidget> MaterialValidation::GenerateAssetPathWidget(FSoftObjectPath InAssetPath,FSlateColor InColor)
```

[Разбор связанной реализации](symbols-0175.md#sym-174441)

Комментарий исходника

```
Creates a path display widget with a browse-to-asset button.
```

<a id="sym-174591"></a>

## MaterialValidation::GetDeltaColor

Plugins/Editor/MaterialValidation/Source/Private/MaterialValidationToolkitShared.h, строка 21 · prototype

```
FSlateColor MaterialValidation::GetDeltaColor(int32 InDelta)
```

[Разбор связанной реализации](symbols-0175.md#sym-174439)

Комментарий исходника

```
Get color to use according to whether cost delta is positive, negative or neutral.
```

<a id="sym-174592"></a>

## MaterialValidation::GetTextSignedInt

Plugins/Editor/MaterialValidation/Source/Private/MaterialValidationToolkitShared.h, строка 23 · prototype

```
FText MaterialValidation::GetTextSignedInt(int32 Value)
```

[Разбор связанной реализации](symbols-0175.md#sym-174440)

Комментарий исходника

```
Return FText that formats the number with a positive/negative sign.
```

<a id="sym-174593"></a>

## UEditorValidator_MaterialPermutation::CanValidateAsset_Implementation

Plugins/Editor/MaterialValidation/Source/Private/MaterialValidators.cpp, строка 29 · function

```
bool UEditorValidator_MaterialPermutation::CanValidateAsset_Implementation(const FAssetData & InAssetData,UObject * InAsset,FDataValidationContext & InContext) const
```

AST · строки 29–41

```
31 Объявляет — const EDataValidationUsecase Usecase = InContext.GetValidationUsecase();
32 Если (Usecase != EDataValidationUsecase::Commandlet && Usecase != EDataValidationUsecase::PreSubmit)
34   Возвращает false
36 Если (Cast<UMaterialInstanceConstant>(InAsset) == nullptr && Cast<UMaterial>(InAsset) == nullptr && Cast<UMaterialFunction>(InAsset) == nullptr)
38   Возвращает false
40 Возвращает true
```

<a id="sym-174594"></a>

## UEditorValidator_MaterialPermutation::ValidateLoadedAsset_Implementation

Plugins/Editor/MaterialValidation/Source/Private/MaterialValidators.cpp, строка 43 · function

```
EDataValidationResult UEditorValidator_MaterialPermutation::ValidateLoadedAsset_Implementation(const FAssetData & InAssetData,UObject * InAsset,FDataValidationContext & InContext)
```

AST · строки 43–126

```
45 Объявляет — UMaterial* Material = Cast<UMaterial>(InAsset);
46 Объявляет — UMaterialInstanceConstant* MaterialInstance = Cast<UMaterialInstanceConstant>(InAsset);
47 Объявляет — UMaterialFunction* MaterialFunction = Cast<UMaterialFunction>(InAsset);
49 Если (Material || MaterialInstance)
51   Объявляет — int32 NumShaders = 0;
53   Объявляет — TArray<UMaterialValidationGroup*> Groups;
54   Вызывает UMaterialValidationLibrary::GetAllGroups(Groups, /*bInSyncLoad*/true)
56   Перебор — for (UMaterialValidationGroup* Group : Groups)
58     Если (Material)
60       Объявляет — bool bIsInGroupPath = false;
61       Объявляет — bool bIsInGroup = false;
62       Вызывает UMaterialValidationLibrary::IsMaterialInGroup(Group, Material, bIsInGroupPath, bIsInGroup)
64       Если (bIsInGroupPath)
66         Вызывает BaseMaterials.AddUnique(Material)
67         Вызывает ModifiedObjects.Add(Material)
69         Если (!bIsInGroup)
71           Записывает в NumShaders значение UMaterialEditingLibrary::GetNumShaderTypes(Material)
73         Выходит из ближайшего цикла или switch — break;
77     Если (MaterialInstance && MaterialInstance->bHasStaticPermutationResource)
79       Объявляет — bool bMaterialInGroup = false;
80       Объявляет — bool bMaterialPermutationInGroup = false;
81       Вызывает UMaterialValidationLibrary::IsMaterialInstanceInGroup(Group, MaterialInstance, bMaterialInGroup, bMaterialPermutationInGroup)
83       Если (bMaterialInGroup)
85         Вызывает BaseMaterials.AddUnique(MaterialInstance->GetMaterial())
86         Вызывает ModifiedObjects.Add(MaterialInstance)
88         Если (!bMaterialPermutationInGroup)
90           Записывает в NumShaders значение UMaterialEditingLibrary::GetNumShaderTypes(MaterialInstance)
92         Выходит из ближайшего цикла или switch — break;
97   Если (NumShaders > 0)
99     Вызывает AssetMessage(EMessageSeverity::Info)->AddText(FText::Format(LOCTEXT("ShaderBudget_Info", "New permutation with {0} shaders"), FText::AsNumber(NumShaders)))
103 Если (MaterialFunction)
105   Записывает в bHasFunctionFiles значение true
109   Объявляет — TArray<FAssetData> MaterialAssetDatas;
110   Вызывает UMaterialEditingLibrary::GetMaterialsReferencingFunction(MaterialFunction, MaterialAssetDatas)
111   Перебор — for (FAssetData const& AssetData : MaterialAssetDatas)
113     Если (UMaterial* BaseMaterial = Cast<UMaterial>(AssetData.GetAsset()))
115       Вызывает BaseMaterials.AddUnique(BaseMaterial)
120 Если (GetValidationResult() != EDataValidationResult::Invalid)
122   Вызывает AssetPasses(InAsset)
125 Возвращает GetValidationResult()
```

<a id="sym-174595"></a>

## UEditorValidator_MaterialPermutation::PostAssetValidation

Plugins/Editor/MaterialValidation/Source/Private/MaterialValidators.cpp, строка 128 · function

```
void UEditorValidator_MaterialPermutation::PostAssetValidation(TArray<TSharedRef<FTokenizedMessage>> & OutMessages)
```

AST · строки 128–211

```
132 Объявляет — int32 NumShaders = 0;
134 Объявляет — UMaterialValidationConfig const* Config = GetDefault<UMaterialValidationConfig>();
135 Объявляет — const int32 ShowThreshold = Config->ShaderBudgetShowThreshold;
136 Объявляет — const int32 ApprovalThreshold = Config->ShaderBudgetApprovalThreshold;
139 Если (ShowThreshold > 0 || ApprovalThreshold > 0)
141   Объявляет — TArray<UMaterialValidationGroup*> Groups;
142   Вызывает UMaterialValidationLibrary::GetAllGroups(Groups, /*bInSyncLoad*/true)
145   Перебор — for (UMaterial* BaseMaterial : BaseMaterials)
147     Перебор — for (UMaterialValidationGroup* Group : Groups)
149       Объявляет — bool bIsInGroupPath = false;
150       Объявляет — bool bIsInGroup = false;
151       Вызывает UMaterialValidationLibrary::IsMaterialInGroup(Group, BaseMaterial, bIsInGroupPath, bIsInGroup)
153       Если (bIsInGroupPath)
155         Обновляет NumShaders операцией -= с UMaterialValidationLibrary::GetShaderCount(Group, BaseMaterial)
156         Обновляет NumShaders операцией += с UMaterialValidationLibrary::GetModifiedShaderCount(Group, BaseMaterial, MutableView(ModifiedObjects), {}, false /*bForceLoadObjects*/)
163   Если (ApprovalThreshold > 0 && NumShaders >= ApprovalThreshold && !bHasFunctionFiles && ISourceControlModule::Get().IsEnabled())
165     Вызывает FMaterialValidationHelpers::FetchRevisionHistory(MutableView(ModifiedObjects))
167     Объявляет — TArray<UMaterialInterface*> ReplacementObjects;
168     Объявляет — TArray<UPackage*> DepotPackages;
169     Вызывает FMaterialValidationHelpers::LoadDepotVersions(MutableView(ModifiedObjects), ReplacementObjects, DepotPackages)
171     Объявляет — int32 SlowNumShaders = 0;
172     Перебор — for (UMaterial* BaseMaterial : BaseMaterials)
174       Перебор — for (UMaterialValidationGroup* Group : Groups)
176         Объявляет — bool bIsInGroupPath = false;
177         Объявляет — bool bIsInGroup = false;
178         Вызывает UMaterialValidationLibrary::IsMaterialInGroup(Group, BaseMaterial, bIsInGroupPath, bIsInGroup)
179         Если (bIsInGroupPath)
181           Обновляет SlowNumShaders операцией -= с UMaterialValidationLibrary::GetModifiedShaderCount(Group, BaseMaterial, MutableView(ModifiedObjects), ReplacementObjects, true /*bForceLoadObjects*/)
182           Обновляет SlowNumShaders операцией += с UMaterialValidationLibrary::GetModifiedShaderCount(Group, BaseMaterial, MutableView(ModifiedObjects), {}, true /*bForceLoadObjects*/)
187     Перебор — for (UPackage* DepotPackage : DepotPackages)
189       Вызывает DepotPackage->MarkAsGarbage()
192     Записывает в NumShaders значение SlowNumShaders
196 Если (ShowThreshold > 0 && FMath::Abs(NumShaders) >= ShowThreshold)
198   Объявляет — FNumberFormattingOptions NumberFormat;
199   Записывает в NumberFormat.UseGrouping значение false
200   Вызывает OutMessages.Add(FTokenizedMessage::Create(EMessageSeverity::Info, FText::Format(INVTEXT("ShaderBudgetDelta: {0}"), FText::AsNumber(NumShaders, &NumberFormat))))
203 Если (ApprovalThreshold > 0 && NumShaders >= ApprovalThreshold)
205   Вызывает OutMessages.Add(FTokenizedMessage::Create(EMessageSeverity::Info, INVTEXT("ShaderBudgetIntegrationRequest")))
208 Вызывает BaseMaterials.Reset()
209 Вызывает ModifiedObjects.Reset()
210 Записывает в bHasFunctionFiles значение false
```

<a id="sym-174596"></a>

## UMaterialEditorValidator_Permutation::Validate

Plugins/Editor/MaterialValidation/Source/Private/MaterialValidators.cpp, строка 213 · function

```
bool UMaterialEditorValidator_Permutation::Validate(UMaterialInterface * InMaterial,FMaterialEditorValidatorContext & InContext) const
```

AST · строки 213–276

```
215 Если (UMaterialInstanceConstant* MaterialInstance = Cast<UMaterialInstanceConstant>(InMaterial))
217   Объявляет — TArray<UMaterialValidationGroup*> Groups;
218   Вызывает UMaterialValidationLibrary::GetAllGroups(Groups, /*bInSyncLoad*/false)
220   Перебор — for (UMaterialValidationGroup const* Group : Groups)
222     Объявляет — bool bIsMaterialInstanceInGroup = false;
223     Объявляет — bool bIsMaterialPermutationInGroup = false;
224     Вызывает UMaterialValidationLibrary::IsMaterialInstanceInGroup(Group, MaterialInstance, bIsMaterialInstanceInGroup, bIsMaterialPermutationInGroup)
226     Если (bIsMaterialPermutationInGroup)
228       Переходит к следующей итерации — continue;
231     Объявляет — UMaterial* BaseMaterial = MaterialInstance->GetMaterial();
233     Объявляет — bool bIsBaseMaterialInGroupPath = false;
234     Объявляет — bool bIsBaseMaterialInGroup = false;
235     Вызывает UMaterialValidationLibrary::IsMaterialInGroup(Group, BaseMaterial, bIsBaseMaterialInGroupPath, bIsBaseMaterialInGroup)
237     Если (!bIsBaseMaterialInGroupPath)
239       Переходит к следующей итерации — continue;
244     Объявляет — const bool bHasStaticPermutation = MaterialInstance->bHasStaticPermutationResource;
245     Если (!bHasStaticPermutation && bIsBaseMaterialInGroup)
247       Переходит к следующей итерации — continue;
252     Объявляет — const int32 NumShaders = bHasStaticPermutation ? UMaterialEditingLibrary::GetNumShaderTypes(MaterialInstance) : UMaterialEditingLibrary::GetNumShaderTypes(BaseMaterial);
254     Записывает в InContext.Message значение FText::Format( LOCTEXT("MaterialEditorValidation_Warn", "This material instance creates a new permutation of Base Material '{0}'. It generates {1} shaders. Can you use or match an existing permutation?"), FText::FromString(BaseMaterial->GetName()), FText::AsNumber(NumShaders))
259     Объявляет — TWeakObjectPtr<const UMaterialValidationGroup> WeakGroup(Group);
260     Объявляет — FSoftObjectPath BaseMaterialPath(BaseMaterial);
261     Объявляет — TWeakObjectPtr<UMaterialInstanceConstant> WeakInstance(MaterialInstance);
262     Записывает в InContext.HyperlinkText значение LOCTEXT("MaterialEditorValidation_FindSimilar", "Find similar instances...")
263     Записывает в InContext.HyperlinkAction значение FSimpleDelegate::CreateLambda([WeakGroup, BaseMaterialPath, WeakInstance]() { if (WeakGroup.IsValid() && WeakInstance.IsValid()) { SMaterialInstanceSimilarityBrowser::CreateWindow(WeakGroup.Get(), BaseMaterialPath, WeakInstance.Get()); } })
271     Возвращает false
275 Возвращает true
```

<a id="sym-174597"></a>

## UMaterialEditorValidator_Permutation::Validate::__anon3aa6f1b80102

Plugins/Editor/MaterialValidation/Source/Private/MaterialValidators.cpp, строка 264 · function

```
UMaterialEditorValidator_Permutation::Validate::__anon3aa6f1b80102()
```

Лямбда AST · строки 264–269

```
263 Захват лямбды — [WeakGroup, BaseMaterialPath, WeakInstance]
265 Если (WeakGroup.IsValid() && WeakInstance.IsValid())
267   Вызывает SMaterialInstanceSimilarityBrowser::CreateWindow(WeakGroup.Get(), BaseMaterialPath, WeakInstance.Get())
```

<a id="sym-174598"></a>

## FMaterialValidationHelpers::FetchRevisionHistory

Plugins/Editor/MaterialValidation/Source/Private/MaterialValidators.cpp, строка 278 · function

```
void FMaterialValidationHelpers::FetchRevisionHistory(TArray<UMaterialInterface * > const & InModifiedObjects)
```

AST · строки 278–303

```
280 Объявляет — TArray<FString> Filenames;
281 Вызывает Filenames.Reserve(InModifiedObjects.Num())
282 Перебор — for (UMaterialInterface const* Object : InModifiedObjects)
284   Если (Object != nullptr)
286     Объявляет — FString const PackageName = Object->GetOutermost()->GetName();
287     Объявляет — FString Filename;
288     Если (FPackageName::TryConvertLongPackageNameToFilename(PackageName, Filename, FPackageName::GetAssetPackageExtension()))
290       Вызывает Filenames.AddUnique(Filename)
295 Если (Filenames.IsEmpty())
297   Завершает вызов без значения
300 Объявляет — TSharedRef<FUpdateStatus> UpdateOp = ISourceControlOperation::Create<FUpdateStatus>();
301 Вызывает UpdateOp->SetUpdateHistory(true)
302 Вызывает ISourceControlModule::Get().GetProvider().Execute(UpdateOp, Filenames, EConcurrency::Synchronous)
```

<a id="sym-174599"></a>

## FMaterialValidationHelpers::LoadDepotVersions

Plugins/Editor/MaterialValidation/Source/Private/MaterialValidators.cpp, строка 305 · function

```
void FMaterialValidationHelpers::LoadDepotVersions(TArray<UMaterialInterface * > const & InModifiedObjects,TArray<UMaterialInterface * > & OutReplacementObjects,TArray<UPackage * > & OutDepotPackages)
```

AST · строки 305–340

```
307 Объявляет — ISourceControlProvider& Provider = ISourceControlModule::Get().GetProvider();
309 Вызывает OutReplacementObjects.Reset(InModifiedObjects.Num())
311 Перебор — for (UMaterialInterface const* Object : InModifiedObjects)
313   Объявляет — UMaterialInterface* DepotVersion = nullptr;
315   Если (Object != nullptr)
317     Объявляет — FString const PackageName = Object->GetOutermost()->GetName();
318     Объявляет — FString Filename;
319     Если (FPackageName::TryConvertLongPackageNameToFilename(PackageName, Filename, FPackageName::GetAssetPackageExtension()))
321       Объявляет — FSourceControlStatePtr HistoryState = Provider.GetState(Filename, EStateCacheUsage::Use);
322       Если (HistoryState.IsValid() && HistoryState->GetHistorySize() > 0)
324         Объявляет — TSharedPtr<ISourceControlRevision> Revision = HistoryState->GetHistoryItem(0);
325         Если (Revision.IsValid())
327           Объявляет — UPackage* DepotPackage = DiffUtils::LoadPackageForDiff(Revision);
328           Если (DepotPackage != nullptr)
330             Вызывает OutDepotPackages.Add(DepotPackage)
331             Записывает в DepotVersion значение Cast<UMaterialInterface>(DepotPackage->FindAssetInPackage())
338   Вызывает OutReplacementObjects.Add(DepotVersion)
```

<a id="sym-174600"></a>

## UEditorValidator_MaterialPermutation::CanValidateAsset_Implementation

Plugins/Editor/MaterialValidation/Source/Private/MaterialValidators.h, строка 20 · prototype

```
bool UEditorValidator_MaterialPermutation::CanValidateAsset_Implementation(const FAssetData & InAssetData,UObject * InAsset,FDataValidationContext & InContext) const
```

[Разбор связанной реализации](symbols-0175.md#sym-174593)

<a id="sym-174601"></a>

## UEditorValidator_MaterialPermutation::ValidateLoadedAsset_Implementation

Plugins/Editor/MaterialValidation/Source/Private/MaterialValidators.h, строка 21 · prototype

```
EDataValidationResult UEditorValidator_MaterialPermutation::ValidateLoadedAsset_Implementation(const FAssetData & InAssetData,UObject * InAsset,FDataValidationContext & InContext)
```

[Разбор связанной реализации](symbols-0175.md#sym-174594)

<a id="sym-174602"></a>

## UEditorValidator_MaterialPermutation::PostAssetValidation

Plugins/Editor/MaterialValidation/Source/Private/MaterialValidators.h, строка 22 · prototype

```
void UEditorValidator_MaterialPermutation::PostAssetValidation(TArray<TSharedRef<FTokenizedMessage>> & OutMessages)
```

[Разбор связанной реализации](symbols-0175.md#sym-174595)

<a id="sym-174603"></a>

## UMaterialEditorValidator_Permutation::Validate

Plugins/Editor/MaterialValidation/Source/Private/MaterialValidators.h, строка 41 · prototype

```
bool UMaterialEditorValidator_Permutation::Validate(UMaterialInterface * InMaterial,FMaterialEditorValidatorContext & InContext) const
```

[Разбор связанной реализации](symbols-0175.md#sym-174596)

<a id="sym-174604"></a>

## FMaterialValidationHelpers::FetchRevisionHistory

Plugins/Editor/MaterialValidation/Source/Private/MaterialValidators.h, строка 48 · prototype

```
void FMaterialValidationHelpers::FetchRevisionHistory(TArray<UMaterialInterface * > const & InModifiedObjects)
```

[Разбор связанной реализации](symbols-0175.md#sym-174598)

Комментарий исходника

```
Fetches source control revision history for the packages backing the given objects.
```

<a id="sym-174605"></a>

## FMaterialValidationHelpers::LoadDepotVersions

Plugins/Editor/MaterialValidation/Source/Private/MaterialValidators.h, строка 51 · prototype

```
void FMaterialValidationHelpers::LoadDepotVersions(TArray<UMaterialInterface * > const & InModifiedObjects,TArray<UMaterialInterface * > & OutReplacementObjects,TArray<UPackage * > & OutDepotPackages)
```

[Разбор связанной реализации](symbols-0175.md#sym-174599)

Комментарий исходника

```
Loads the depot HEAD revision for each object. OutReplacementObjects is aligned to InModifiedObjects (nullptr where unavailable).
```

<a id="sym-174606"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Editor/MaterialValidation/Source/Public/MaterialValidationModule.h, строка 9 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogMaterialValidation,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-174607"></a>

## FMaterialValidationModule::StartupModule

Plugins/Editor/MaterialValidation/Source/Public/MaterialValidationModule.h, строка 17 · prototype

```
void FMaterialValidationModule::StartupModule()
```

[Разбор связанной реализации](symbols-0175.md#sym-174374)

<a id="sym-174608"></a>

## FMaterialValidationModule::ShutdownModule

Plugins/Editor/MaterialValidation/Source/Public/MaterialValidationModule.h, строка 18 · prototype

```
void FMaterialValidationModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0175.md#sym-174377)

<a id="sym-174609"></a>

## FMaterialValidationModule::OpenSimilarityBrowser

Plugins/Editor/MaterialValidation/Source/Public/MaterialValidationModule.h, строка 26 · prototype

```
TSharedPtr<SWindow> FMaterialValidationModule::OpenSimilarityBrowser(UMaterialInterface & MaterialInterface)
```

[Разбор связанной реализации](symbols-0175.md#sym-174378)

Комментарий исходника

```
Open (or reuse) the similarity browser window for the given material hierarchy.

@param MaterialInterface the material (instance) used for similarity. The parent material will be picked automatically
```

<a id="sym-174610"></a>

## FMaterialValidationModule::OnEditorInitialized

Plugins/Editor/MaterialValidation/Source/Public/MaterialValidationModule.h, строка 29 · prototype

```
void FMaterialValidationModule::OnEditorInitialized(double Duration)
```

[Разбор связанной реализации](symbols-0175.md#sym-174375)

<a id="sym-174611"></a>

## FMaterialValidationModule::OnEditorPreExit

Plugins/Editor/MaterialValidation/Source/Public/MaterialValidationModule.h, строка 30 · prototype

```
void FMaterialValidationModule::OnEditorPreExit()
```

[Разбор связанной реализации](symbols-0175.md#sym-174376)

<a id="sym-174612"></a>

## FGenerateMeshLODGraph::SetSourceMesh

Plugins/Editor/MeshLODToolset/Source/MeshLODToolset/Private/Graphs/GenerateMeshLODGraph.cpp, строка 33 · function

```
void FGenerateMeshLODGraph::SetSourceMesh(const FDynamicMesh3 & SourceMeshIn)
```

AST · строки 33–36

```
35 Вызывает UpdateSourceNodeValue<FDynamicMeshSourceNode>(*Graph, MeshSourceNode, SourceMeshIn)
```

<a id="sym-174613"></a>

## FGenerateMeshLODGraph::UpdatePreFilterSettings

Plugins/Editor/MeshLODToolset/Source/MeshLODToolset/Private/Graphs/GenerateMeshLODGraph.cpp, строка 39 · function

```
void FGenerateMeshLODGraph::UpdatePreFilterSettings(const FMeshLODGraphPreFilterSettings & PreFilterSettings)
```

AST · строки 39–44

```
41 Объявляет — FName FilterGroupLayerName = { PreFilterSettings.FilterGroupLayerName };
42 Вызывает UpdateSourceNodeValue<FNameSourceNode>(*Graph, FilterGroupsLayerNameNode, FilterGroupLayerName)
43 Записывает в CurrentPreFilterSettings значение PreFilterSettings
```

<a id="sym-174614"></a>

## FGenerateMeshLODGraph::UpdateCoreMeshGeneratorMode

Plugins/Editor/MeshLODToolset/Source/MeshLODToolset/Private/Graphs/GenerateMeshLODGraph.cpp, строка 46 · function

```
void FGenerateMeshLODGraph::UpdateCoreMeshGeneratorMode(ECoreMeshGeneratorMode NewMode)
```

AST · строки 46–50

```
48 Вызывает UpdateSwitchNodeInputIndex<FMeshGeneratorSwitchNode>(*Graph, MeshGeneratorSwitchNode, static_cast<int32>(NewMode) )
49 Записывает в CurrentCoreMeshGeneratorMode значение NewMode
```

<a id="sym-174615"></a>

## FGenerateMeshLODGraph::UpdateSolidifySettings

Plugins/Editor/MeshLODToolset/Source/MeshLODToolset/Private/Graphs/GenerateMeshLODGraph.cpp, строка 53 · function

```
void FGenerateMeshLODGraph::UpdateSolidifySettings(const FMeshSolidifySettings & SolidifySettings)
```

AST · строки 53–57

```
55 Вызывает UpdateSettingsSourceNodeValue(*Graph, SolidifySettingsNode, SolidifySettings)
56 Записывает в CurrentSolidifySettings значение SolidifySettings
```

<a id="sym-174616"></a>

## FGenerateMeshLODGraph::UpdateMorphologySettings

Plugins/Editor/MeshLODToolset/Source/MeshLODToolset/Private/Graphs/GenerateMeshLODGraph.cpp, строка 59 · function

```
void FGenerateMeshLODGraph::UpdateMorphologySettings(const FVoxClosureSettings & MorphologySettings)
```

AST · строки 59–63

```
61 Вызывает UpdateSettingsSourceNodeValue(*Graph, MorphologySettingsNode, MorphologySettings)
62 Записывает в CurrentMorphologySettings значение MorphologySettings
```

<a id="sym-174617"></a>

## FGenerateMeshLODGraph::UpdateMeshCleaningSettings

Plugins/Editor/MeshLODToolset/Source/MeshLODToolset/Private/Graphs/GenerateMeshLODGraph.cpp, строка 65 · function

```
void FGenerateMeshLODGraph::UpdateMeshCleaningSettings(const FMeshMakeCleanGeometrySettings & CleaningSettings)
```

AST · строки 65–69

```
67 Вызывает UpdateSettingsSourceNodeValue(*Graph, CleanMeshSettingsNode, CleaningSettings)
68 Записывает в CurrentCleanMeshSettings значение CleaningSettings
```

<a id="sym-174618"></a>

## FGenerateMeshLODGraph::UpdateSimplifySettings

Plugins/Editor/MeshLODToolset/Source/MeshLODToolset/Private/Graphs/GenerateMeshLODGraph.cpp, строка 71 · function

```
void FGenerateMeshLODGraph::UpdateSimplifySettings(const FMeshSimplifySettings & SimplifySettings)
```

AST · строки 71–75

```
73 Вызывает UpdateSettingsSourceNodeValue(*Graph, SimplifySettingsNode, SimplifySettings)
74 Записывает в CurrentSimplifySettings значение SimplifySettings
```

<a id="sym-174619"></a>

## FGenerateMeshLODGraph::UpdateGenerateConvexHullMeshSettings

Plugins/Editor/MeshLODToolset/Source/MeshLODToolset/Private/Graphs/GenerateMeshLODGraph.cpp, строка 77 · function

```
void FGenerateMeshLODGraph::UpdateGenerateConvexHullMeshSettings(const FGenerateConvexHullMeshSettings & GenerateConvexHullMeshSettings)
```

AST · строки 77–81

```
79 Вызывает UpdateSettingsSourceNodeValue(*Graph, GenerateConvexHullMeshSettingsNode, GenerateConvexHullMeshSettings)
80 Записывает в CurrentGenerateConvexHullMeshSettings значение GenerateConvexHullMeshSettings
```

<a id="sym-174620"></a>

## FGenerateMeshLODGraph::UpdateNormalsSettings

Plugins/Editor/MeshLODToolset/Source/MeshLODToolset/Private/Graphs/GenerateMeshLODGraph.cpp, строка 83 · function

```
void FGenerateMeshLODGraph::UpdateNormalsSettings(const FMeshNormalsSettings & NormalsSettings)
```

AST · строки 83–87

```
85 Вызывает UpdateSettingsSourceNodeValue(*Graph, NormalsSettingsNode, NormalsSettings)
86 Записывает в CurrentNormalsSettings значение NormalsSettings
```

<a id="sym-174621"></a>

## FGenerateMeshLODGraph::UpdateAutoUVSettings

Plugins/Editor/MeshLODToolset/Source/MeshLODToolset/Private/Graphs/GenerateMeshLODGraph.cpp, строка 89 · function

```
void FGenerateMeshLODGraph::UpdateAutoUVSettings(const UE::GeometryFlow::FMeshAutoGenerateUVsSettings & AutoUVSettings)
```

AST · строки 89–93

```
91 Вызывает UpdateSettingsSourceNodeValue(*Graph, AutoUVSettingsNode, AutoUVSettings)
92 Записывает в CurrentAutoUVSettings значение AutoUVSettings
```

<a id="sym-174622"></a>

## FGenerateMeshLODGraph::UpdateBakeCacheSettings

Plugins/Editor/MeshLODToolset/Source/MeshLODToolset/Private/Graphs/GenerateMeshLODGraph.cpp, строка 95 · function

```
void FGenerateMeshLODGraph::UpdateBakeCacheSettings(const UE::GeometryFlow::FMeshMakeBakingCacheSettings & BakeCacheSettings)
```

AST · строки 95–99

```
97 Вызывает UpdateSettingsSourceNodeValue(*Graph, BakeCacheSettingsNode, BakeCacheSettings)
98 Записывает в CurrentBakeCacheSettings значение BakeCacheSettings
```

<a id="sym-174623"></a>

## FGenerateMeshLODGraph::UpdateGenerateSimpleCollisionSettings

Plugins/Editor/MeshLODToolset/Source/MeshLODToolset/Private/Graphs/GenerateMeshLODGraph.cpp, строка 102 · function

```
void FGenerateMeshLODGraph::UpdateGenerateSimpleCollisionSettings(const FGenerateSimpleCollisionSettings & GenSimpleCollisionSettings)
```

AST · строки 102–106

```
104 Вызывает UpdateSettingsSourceNodeValue(*Graph, GenerateSimpleCollisionSettingsNode, GenSimpleCollisionSettings)
105 Записывает в CurrentGenerateSimpleCollisionSettings значение GenSimpleCollisionSettings
```

<a id="sym-174624"></a>

## FGenerateMeshLODGraph::UpdateThickenWeightMap

Plugins/Editor/MeshLODToolset/Source/MeshLODToolset/Private/Graphs/GenerateMeshLODGraph.cpp, строка 108 · function

```
void FGenerateMeshLODGraph::UpdateThickenWeightMap(const TArray<float> & ThickenWeightMap)
```

AST · строки 108–113

```
110 Объявляет — FWeightMap WeightMap;
111 Записывает в WeightMap.Weights значение ThickenWeightMap
112 Вызывает UpdateSourceNodeValue<FWeightMapSourceNode>(*Graph, ThickenWeightMapNode, WeightMap)
```

<a id="sym-174625"></a>

## FGenerateMeshLODGraph::UpdateThickenSettings

Plugins/Editor/MeshLODToolset/Source/MeshLODToolset/Private/Graphs/GenerateMeshLODGraph.cpp, строка 115 · function

```
void FGenerateMeshLODGraph::UpdateThickenSettings(const UE::GeometryFlow::FMeshThickenSettings & ThickenSettings)
```

AST · строки 115–119

```
117 Вызывает UpdateSettingsSourceNodeValue(*Graph, ThickenSettingsNode, ThickenSettings)
118 Записывает в CurrentThickenSettings значение ThickenSettings
```

<a id="sym-174626"></a>

## FGenerateMeshLODGraph::UpdateCollisionGroupLayerName

Plugins/Editor/MeshLODToolset/Source/MeshLODToolset/Private/Graphs/GenerateMeshLODGraph.cpp, строка 121 · function

```
void FGenerateMeshLODGraph::UpdateCollisionGroupLayerName(const FName & NewCollisionGroupLayerName)
```

AST · строки 121–125

```
123 Записывает в CollisionGroupLayerName значение NewCollisionGroupLayerName
124 Вызывает UpdateSourceNodeValue<FNameSourceNode>(*Graph, GroupLayerNameNode, CollisionGroupLayerName)
```

<a id="sym-174627"></a>

## FGenerateMeshLODGraph::EvaluateResult

Plugins/Editor/MeshLODToolset/Source/MeshLODToolset/Private/Graphs/GenerateMeshLODGraph.cpp, строка 128 · function

```
void FGenerateMeshLODGraph::EvaluateResult(FDynamicMesh3 & ResultMesh,FMeshTangentsd & ResultTangents,FSimpleShapeSet3d & ResultCollision,UE::GeometryFlow::FNormalMapImage & NormalMap,TArray<TUniquePtr<UE::GeometryFlow::FTextureImage>> & TextureImages,UE::GeometryFlow::FTextureImage & MultiTextureImage,FProgressCancel * Progress)
```

AST · строки 128–267

```
139 Если (Progress && Progress->Cancelled())
141   Завершает вызов без значения
148 Записывает в NormalMap значение FNormalMapImage()
149 Объявляет — TUniquePtr<FEvaluationInfo> NormalMapEvalInfo = MakeUnique<FEvaluationInfo>();
150 Записывает в NormalMapEvalInfo->Progress значение Progress
151 Объявляет — EGeometryFlowResult NormalMapEvalResult = Graph->EvaluateResult(BakeNormalMapNode, FBakeMeshNormalMapNode::OutParamNormalMap(), NormalMap, (int)EMeshProcessingDataTypes::NormalMapImage, NormalMapEvalInfo, true);
154 Если (Progress && Progress->Cancelled())
156   Завершает вызов без значения
159 Вызывает ensure(NormalMapEvalResult == EGeometryFlowResult::Ok)
160 Вызывает UE_LOGF(LogMeshLODToolset, Display, "NormalMapPass - Evaluated %d Nodes, Recomputed %d", NormalMapEvalInfo->NumEvaluations(), NormalMapEvalInfo->NumComputes())
167 Перебор — for (FBakeTextureGraphInfo& TexBakeStep : BakeTextureNodes)
169   Объявляет — TUniquePtr<UE::GeometryFlow::FTextureImage> NewImage = MakeUnique<UE::GeometryFlow::FTextureImage>();
170   Объявляет — TUniquePtr<FEvaluationInfo> TexBakeEvalInfo = MakeUnique<FEvaluationInfo>();
171   Записывает в TexBakeEvalInfo->Progress значение Progress
172   Объявляет — EGeometryFlowResult TexBakeEvalResult = Graph->EvaluateResult(TexBakeStep.BakeNode, FBakeMeshTextureImageNode::OutParamTextureImage(), *NewImage, (int)EMeshProcessingDataTypes::TextureImage, TexBakeEvalInfo, true);
175   Если (Progress && Progress->Cancelled())
177     Завершает вызов без значения
180   Вызывает TextureImages.Add(MoveTemp(NewImage))
181   Вызывает ensure(TexBakeEvalResult == EGeometryFlowResult::Ok)
183   Вызывает UE_LOGF(LogMeshLODToolset, Display, "TextureBakePass %ls - Evaluated %d Nodes, Recomputed %d", *TexBakeStep.Identifier, TexBakeEvalInfo->NumEvaluations(), TexBakeEvalInfo->NumComputes())
191 Объявляет — TUniquePtr<FEvaluationInfo> MultiTextureBakeEvalInfo = MakeUnique<FEvaluationInfo>();
192 Записывает в MultiTextureBakeEvalInfo->Progress значение Progress
193 Объявляет — EGeometryFlowResult MultiTextureBakeEvalResult = Graph->EvaluateResult(BakeMultiTextureNode, FBakeMeshMultiTextureNode::OutParamTextureImage(), MultiTextureImage, (int)EMeshProcessingDataTypes::TextureImage, MultiTextureBakeEvalInfo, true);
196 Если (Progress && Progress->Cancelled())
198   Завершает вызов без значения
201 Вызывает ensure(MultiTextureBakeEvalResult == EGeometryFlowResult::Ok)
202 Вызывает UE_LOGF(LogMeshLODToolset, Display, "MultiTextureBake - Evaluated %d Nodes, Recomputed %d", MultiTextureBakeEvalInfo->NumEvaluations(), MultiTextureBakeEvalInfo->NumComputes())
209 Объявляет — bool bTakeResultTangents = false;
210 Записывает в ResultTangents значение FMeshTangentsd()
212 Объявляет — TUniquePtr<FEvaluationInfo> TangentsEvalInfo = MakeUnique<FEvaluationInfo>();
213 Записывает в TangentsEvalInfo->Progress значение Progress
214 Объявляет — EGeometryFlowResult TangentsEvalResult = Graph->EvaluateResult(TangentsOutputNode, FMeshTangentsTransferNode::OutParamValue(), ResultTangents, (int)EMeshProcessingDataTypes::MeshTangentSet, TangentsEvalInfo, bTakeResultTangents);
217 Если (Progress && Progress->Cancelled())
219   Завершает вызов без значения
222 Вызывает ensure(TangentsEvalResult == EGeometryFlowResult::Ok)
223 Вызывает UE_LOGF(LogMeshLODToolset, Display, "OutputTangentsPass - Evaluated %d Nodes, Recomputed %d", TangentsEvalInfo->NumEvaluations(), TangentsEvalInfo->NumComputes())
231 Объявляет — bool bTakeResultMesh = true;
232 Вызывает ResultMesh.Clear()
234 Объявляет — TUniquePtr<FEvaluationInfo> MeshEvalInfo = MakeUnique<FEvaluationInfo>();
235 Записывает в MeshEvalInfo->Progress значение Progress
236 Объявляет — EGeometryFlowResult EvalResult = Graph->EvaluateResult(MeshOutputNode, FDynamicMeshTransferNode::OutParamValue(), ResultMesh, (int32)EMeshProcessingDataTypes::DynamicMesh, MeshEvalInfo, bTakeResultMesh);
239 Если (Progress && Progress->Cancelled())
241   Завершает вызов без значения
244 Вызывает ensure(EvalResult == EGeometryFlowResult::Ok)
245 Вызывает UE_LOGF(LogMeshLODToolset, Display, "OutputMeshPass - Evaluated %d Nodes, Recomputed %d", MeshEvalInfo->NumEvaluations(), MeshEvalInfo->NumComputes())
251 Объявляет — bool bTakeResultCollision = false;
252 Записывает в ResultCollision значение FSimpleShapeSet3d()
254 Объявляет — TUniquePtr<FEvaluationInfo> CollisionEvalInfo = MakeUnique<FEvaluationInfo>();
255 Записывает в CollisionEvalInfo->Progress значение Progress
256 Объявляет — EGeometryFlowResult CollisionEvalResult = Graph->EvaluateResult(CollisionOutputNode, FCollisionGeometryTransferNode::OutParamValue(), ResultCollision, FCollisionGeometry::DataTypeIdentifier, CollisionEvalInfo, bTakeResultCollision);
259 Если (Progress && Progress->Cancelled())
261   Завершает вызов без значения
264 Вызывает ensure(CollisionEvalResult == EGeometryFlowResult::Ok)
265 Вызывает UE_LOGF(LogMeshLODToolset, Display, "OutputCollisionPass - Evaluated %d Nodes, Recomputed %d", CollisionEvalInfo->NumEvaluations(), CollisionEvalInfo->NumComputes())
```

<a id="sym-174628"></a>

## IsSingleMaterialMesh

Plugins/Editor/MeshLODToolset/Source/MeshLODToolset/Private/Graphs/GenerateMeshLODGraph.cpp, строка 271 · function

```
bool IsSingleMaterialMesh(const FDynamicMesh3 & Mesh,int32 & UniqueMaterialID)
```

AST · строки 271–293

```
273 Если (Mesh.HasAttributes() == false)
273   Возвращает true
274 Если (Mesh.Attributes()->HasMaterialID() == false)
274   Возвращает true
276 Объявляет — const FDynamicMeshMaterialAttribute* MaterialIDs = Mesh.Attributes()->GetMaterialID();
277 Записывает в UniqueMaterialID значение 0
278 Объявляет — bool bConstantInitialized = false;
279 Перебор — for (int32 TriangleID : Mesh.TriangleIndicesItr())
281   Объявляет — int32 MaterialID = MaterialIDs->GetValue(TriangleID);
282   Если (bConstantInitialized && MaterialID != UniqueMaterialID)
284     Возвращает false
286   Если (!bConstantInitialized)
288     Записывает в bConstantInitialized значение true
289     Записывает в UniqueMaterialID значение MaterialID
292 Возвращает true
```

<a id="sym-174629"></a>

## FGenerateMeshLODGraph::BuildGraph

Plugins/Editor/MeshLODToolset/Source/MeshLODToolset/Private/Graphs/GenerateMeshLODGraph.cpp, строка 297 · function

```
void FGenerateMeshLODGraph::BuildGraph(const FDynamicMesh3 * SourceMeshHint)
```

AST · строки 297–574

```
301 Вызывает UE::GeometryFlow::FCoreNodeRegistration::RegisterNodes()
302 Вызывает UE::GeometryFlow::FMeshProcessingNodeRegistration::RegisterNodes()
303 Вызывает UE::GeometryFlow::FMeshProcessingEditorNodeRegistration::RegisterNodes()
307 Объявляет — int32 UniqueMaterialID = 0;
308 Объявляет — bool bIsSingleMaterialMesh = (SourceMeshHint != nullptr) ? IsSingleMaterialMesh(*SourceMeshHint, UniqueMaterialID) : false;
310 Записывает в Graph значение MakeUnique<FGraph>()
312 Записывает в MeshSourceNode значение Graph->AddNodeOfType<FDynamicMeshSourceNode>(TEXT("SourceMesh"))
316 Объявляет — FGraph::FHandle FilterGroupsNode = Graph->AddNodeOfType<FIndexSetsSourceNode>(TEXT("FilterGroups"));
317 Записывает в FilterGroupsLayerNameNode значение Graph->AddNodeOfType<FNameSourceNode>(TEXT("FilterGroupsLayerNameSource"))
319 Объявляет — FGraph::FHandle MakeFilterTriangleSetsNode = Graph->AddNodeOfType<FMakeTriangleSetsFromGroupsNode>(TEXT("MakeFilterTriangles"));
320 Вызывает Graph->InferConnection(MeshSourceNode, MakeFilterTriangleSetsNode)
321 Вызывает Graph->InferConnection(FilterGroupsNode, MakeFilterTriangleSetsNode)
322 Вызывает Graph->InferConnection(FilterGroupsLayerNameNode, MakeFilterTriangleSetsNode)
324 Записывает в FilterTrianglesNode значение Graph->AddNodeOfType<FMeshDeleteTrianglesNode>(TEXT("FilterMesh"))
325 Вызывает Graph->InferConnection(MeshSourceNode, FilterTrianglesNode)
326 Вызывает Graph->InferConnection(MakeFilterTriangleSetsNode, FilterTrianglesNode)
331 Записывает в ThickenNode значение Graph->AddNodeOfType<FMeshThickenNode>(TEXT("Thicken"))
332 Записывает в ThickenWeightMapNode значение Graph->AddNodeOfType<FWeightMapSourceNode>(TEXT("ThickenWeightMapNode"))
333 Записывает в ThickenSettingsNode значение Graph->AddNodeOfType<FThickenSettingsSourceNode>(TEXT("ThickenSettingsSource"))
335 Вызывает Graph->InferConnection(ThickenWeightMapNode, ThickenNode)
336 Вызывает Graph->InferConnection(ThickenSettingsNode, ThickenNode)
337 Вызывает Graph->InferConnection(FilterTrianglesNode, ThickenNode)
339 Записывает в SolidifyNode значение Graph->AddNodeOfType<FSolidifyMeshNode>(TEXT("Solidify"))
340 Вызывает Graph->InferConnection(ThickenNode, SolidifyNode)
341 Записывает в SolidifySettingsNode значение Graph->AddNodeOfType<FSolidifySettingsSourceNode>(TEXT("SolidifySettings"))
342 Вызывает Graph->InferConnection(SolidifySettingsNode, SolidifyNode)
344 Записывает в MorphologyNode значение Graph->AddNodeOfType<FVoxClosureMeshNode>(TEXT("Closure"))
345 Вызывает Graph->InferConnection(SolidifyNode, MorphologyNode)
346 Записывает в MorphologySettingsNode значение Graph->AddNodeOfType<FVoxClosureSettingsSourceNode>(TEXT("ClosureSettings"))
347 Вызывает Graph->InferConnection(MorphologySettingsNode, MorphologyNode)
349 Записывает в CleanMeshNode значение Graph->AddNodeOfType<FMeshMakeCleanGeometryNode>(TEXT("Cleaner"))
350 Вызывает Graph->InferConnection(ThickenNode, CleanMeshNode)
351 Записывает в CleanMeshSettingsNode значение Graph->AddNodeOfType<FMeshMakeCleanGeometrySettingsSourceNode>(TEXT("CleanerSettings"))
352 Вызывает Graph->InferConnection(CleanMeshSettingsNode, CleanMeshNode)
354 Записывает в GenerateConvexHullMeshNode значение Graph->AddNodeOfType<FGenerateConvexHullMeshNode>(TEXT("ConvexHullMesh"))
355 Вызывает Graph->InferConnection(FilterTrianglesNode, GenerateConvexHullMeshNode)
356 Записывает в GenerateConvexHullMeshSettingsNode значение Graph->AddNodeOfType<FGenerateConvexHullMeshSettingsSourceNode>(TEXT("ConvexHullMeshSettings"))
357 Вызывает Graph->InferConnection(GenerateConvexHullMeshSettingsNode, GenerateConvexHullMeshNode)
361 Записывает в MeshGeneratorSwitchNode значение Graph->AddNodeOfType<FMeshGeneratorSwitchNode>(TEXT("MeshGeneratorSwitch"))
362 Вызывает Graph->AddConnection(SolidifyNode, FSolidifyMeshNode::OutParamResultMesh(), MeshGeneratorSwitchNode, FMeshGeneratorSwitchNode::InParamValue(0))
363 Вызывает Graph->AddConnection(MorphologyNode, FVoxClosureMeshNode::OutParamResultMesh(), MeshGeneratorSwitchNode, FMeshGeneratorSwitchNode::InParamValue(1))
364 Вызывает Graph->AddConnection(CleanMeshNode, FMeshMakeCleanGeometryNode::OutParamResultMesh(), MeshGeneratorSwitchNode, FMeshGeneratorSwitchNode::InParamValue(2))
365 Вызывает Graph->AddConnection(GenerateConvexHullMeshNode, FGenerateConvexHullMeshNode::OutParamResultMesh(), MeshGeneratorSwitchNode, FMeshGeneratorSwitchNode::InParamValue(3))
368 Объявляет — FGraph::FHandle FinalMeshOutputNode = MeshGeneratorSwitchNode;
371 Объявляет — FGraph::FHandle SimplifyPhaseInputNode = FinalMeshOutputNode;
372 Если (bIsSingleMaterialMesh == false)
374   Объявляет — FGraph::FHandle MatIDTransferNode = Graph->AddNodeOfType<FTransferMeshMaterialIDsNode>(TEXT("TransferMaterialIDs"));
375   Вызывает Graph->AddConnection(MeshSourceNode, FDynamicMeshSourceNode::OutParamValue(), MatIDTransferNode, FTransferMeshMaterialIDsNode::InParamMaterialSourceMesh())
376   Вызывает Graph->InferConnection(FinalMeshOutputNode, MatIDTransferNode)
377   Записывает в SimplifyPhaseInputNode значение MatIDTransferNode
382 Объявляет — FGraph::FHandle PerVertexNormalsNode = Graph->AddNodeOfType<FComputeMeshPerVertexNormalsNode>(TEXT("PerVertexNormals"));
383 Вызывает Graph->InferConnection(SimplifyPhaseInputNode, PerVertexNormalsNode)
385 Записывает в SimplifyNode значение Graph->AddNodeOfType<FSimplifyMeshNode>(TEXT("Simplify"))
386 Вызывает Graph->InferConnection(PerVertexNormalsNode, SimplifyNode)
387 Записывает в SimplifySettingsNode значение Graph->AddNodeOfType<FSimplifySettingsSourceNode>(TEXT("SimplifySettings"))
388 Вызывает Graph->InferConnection(SimplifySettingsNode, SimplifyNode)
390 Объявляет — FGraph::FHandle CompactNode = Graph->AddNodeOfType<FCompactMeshNode>(TEXT("Compact"));
391 Вызывает Graph->InferConnection(SimplifyNode, CompactNode)
393 Записывает в NormalsNode значение Graph->AddNodeOfType<FComputeMeshNormalsNode>(TEXT("Normals"))
394 Вызывает Graph->InferConnection(CompactNode, NormalsNode)
395 Записывает в NormalsSettingsNode значение Graph->AddNodeOfType<FNormalsSettingsSourceNode>(TEXT("NormalsSettings"))
396 Вызывает Graph->InferConnection(NormalsSettingsNode, NormalsNode)
400 Записывает в AutoUVNode значение Graph->AddNodeOfType<FMeshAutoGenerateUVsNode>(TEXT("AutoUV"))
401 Вызывает Graph->InferConnection(NormalsNode, AutoUVNode)
402 Записывает в AutoUVSettingsNode значение Graph->AddNodeOfType<FMeshAutoGenerateUVsSettingsSourceNode>(TEXT("AutoUVSettings"))
403 Вызывает Graph->InferConnection(AutoUVSettingsNode, AutoUVNode)
411 Записывает в RepackUVNode значение Graph->AddNodeOfType<FMeshRepackUVsNode>(TEXT("RepackUV"))
413 Вызывает Graph->InferConnection(AutoUVNode, RepackUVNode)
414 Записывает в RepackUVSettingsNode значение Graph->AddNodeOfType<FMeshRepackUVsSettingsSourceNode>(TEXT("RepackUVSettings"))
415 Вызывает Graph->InferConnection(RepackUVSettingsNode, RepackUVNode)
420 Записывает в MeshOutputNode значение Graph->AddNodeOfType<FDynamicMeshTransferNode>(TEXT("OutputMesh"))
421 Вызывает Graph->InferConnection(RepackUVNode, MeshOutputNode)
426 Записывает в TangentsNode значение Graph->AddNodeOfType<FComputeMeshTangentsNode>(TEXT("Tangents"))
427 Вызывает Graph->InferConnection(RepackUVNode, TangentsNode)
428 Записывает в TangentsSettingsNode значение Graph->AddNodeOfType<FTangentsSettingsSourceNode>(TEXT("TangentsSettings"))
429 Вызывает Graph->InferConnection(TangentsSettingsNode, TangentsNode)
432 Записывает в TangentsOutputNode значение Graph->AddNodeOfType<FMeshTangentsTransferNode>(TEXT("OutputTangents"))
433 Вызывает Graph->InferConnection(TangentsNode, TangentsOutputNode)
437 Записывает в BakeCacheNode значение Graph->AddNodeOfType<FMakeMeshBakingCacheNode>(TEXT("MakeBakeCache"))
438 Вызывает Graph->AddConnection(MeshSourceNode, FDynamicMeshSourceNode::OutParamValue(), BakeCacheNode, FMakeMeshBakingCacheNode::InParamDetailMesh())
439 Вызывает Graph->AddConnection(RepackUVNode, FMeshRepackUVsNode::OutParamResultMesh(), BakeCacheNode, FMakeMeshBakingCacheNode::InParamTargetMesh())
440 Записывает в BakeCacheSettingsNode значение Graph->AddNodeOfType<FMeshMakeBakingCacheSettingsSourceNode>(TEXT("BakeCacheSettings"))
441 Вызывает Graph->InferConnection(BakeCacheSettingsNode, BakeCacheNode)
445 Записывает в BakeNormalMapNode значение Graph->AddNodeOfType<FBakeMeshNormalMapNode>(TEXT("BakeNormalMap"))
446 Вызывает Graph->InferConnection(BakeCacheNode, BakeNormalMapNode)
447 Вызывает Graph->InferConnection(TangentsNode, BakeNormalMapNode)
448 Записывает в BakeNormalMapSettingsNode значение Graph->AddNodeOfType<FBakeMeshNormalMapSettingsSourceNode>(TEXT("BakeNormalMapSettings"))
449 Вызывает Graph->InferConnection(BakeNormalMapSettingsNode, BakeNormalMapNode)
454 Объявляет — FGraph::FHandle IgnoreGroupsForCollisionNode = Graph->AddNodeOfType<FIndexSetsSourceNode>(TEXT("CollisionIgnoreGroups"));
457 Записывает в DecomposeMeshForCollisionNode значение Graph->AddNodeOfType<FMakeTriangleSetsFromGroupsNode>(TEXT("Decompose"))
458 Вызывает Graph->InferConnection(FilterTrianglesNode, DecomposeMeshForCollisionNode)
459 Вызывает Graph->InferConnection(IgnoreGroupsForCollisionNode, DecomposeMeshForCollisionNode)
461 Записывает в GroupLayerNameNode значение Graph->AddNodeOfType<FNameSourceNode>(TEXT("GroupLayerNameNode"))
462 Вызывает Graph->AddConnection(GroupLayerNameNode, FNameSourceNode::OutParamValue(), DecomposeMeshForCollisionNode, FMakeTriangleSetsFromGroupsNode::InParamGroupLayer())
465 Записывает в GenerateSimpleCollisionNode значение Graph->AddNodeOfType<FGenerateSimpleCollisionNode>(TEXT("GenerateSimpleCollision"))
466 Вызывает Graph->InferConnection(FilterTrianglesNode, GenerateSimpleCollisionNode)
467 Вызывает Graph->InferConnection(DecomposeMeshForCollisionNode, GenerateSimpleCollisionNode)
468 Записывает в GenerateSimpleCollisionSettingsNode значение Graph->AddNodeOfType<FGenerateSimpleCollisionSettingsSourceNode>(TEXT("GenerateSimpleCollisionSettings"))
469 Вызывает Graph->InferConnection(GenerateSimpleCollisionSettingsNode, GenerateSimpleCollisionNode)
473 Записывает в CollisionOutputNode значение Graph->AddNodeOfType<FCollisionGeometryTransferNode>(TEXT("OutputCollision"))
474 Вызывает Graph->InferConnection(GenerateSimpleCollisionNode, CollisionOutputNode)
481 Записывает в CurrentCoreMeshGeneratorMode значение ECoreMeshGeneratorMode::SolidifyAndClose
482 Вызывает UpdateSwitchNodeInputIndex<FMeshGeneratorSwitchNode>(*Graph, MeshGeneratorSwitchNode, static_cast<int32>(CurrentCoreMeshGeneratorMode) )
484 Объявляет — FIndexSets IgnoreGroupsForDelete;
485 Вызывает IgnoreGroupsForDelete.AppendSet({ 0 })
486 Вызывает UpdateSettingsSourceNodeValue(*Graph, FilterGroupsNode, IgnoreGroupsForDelete)
488 Объявляет — FMeshLODGraphPreFilterSettings PreFilterSettings;
489 Записывает в PreFilterSettings.FilterGroupLayerName значение FName()
490 Вызывает UpdatePreFilterSettings(PreFilterSettings)
492 Объявляет — UE::GeometryFlow::FMeshThickenSettings MeshThickenSettings;
493 Записывает в MeshThickenSettings.ThickenAmount значение 10.0f
494 Вызывает UpdateThickenSettings(MeshThickenSettings)
496 Объявляет — FMeshSolidifySettings SolidifySettings;
497 Записывает в SolidifySettings.VoxelResolution значение 128
498 Вызывает UpdateSolidifySettings(SolidifySettings)
500 Объявляет — FVoxClosureSettings MorphologySettings;
501 Записывает в MorphologySettings.VoxelResolution значение SolidifySettings.VoxelResolution
502 Записывает в MorphologySettings.Distance значение 5.0
503 Вызывает UpdateMorphologySettings(MorphologySettings)
505 Объявляет — FMeshMakeCleanGeometrySettings CleanerSettings;
506 Записывает в CleanerSettings.bClearMaterialIDs значение bIsSingleMaterialMesh
507 Записывает в CleanerSettings.bOutputOverlayVertexNormals значение false
508 Вызывает UpdateMeshCleaningSettings(CleanerSettings)
511 Объявляет — FMeshSimplifySettings SimplifySettings;
512 Записывает в SimplifySettings.bDiscardAttributes значение false
513 Записывает в SimplifySettings.SimplifyType значение ToUEnum(EMeshSimplifyType::AttributeAware)
516 Записывает в SimplifySettings.TargetType значение ToUEnum(EMeshSimplifyTargetType::GeometricDeviation)
517 Записывает в SimplifySettings.GeometricTolerance значение 0.5
518 Записывает в SimplifySettings.TargetCount значение 500
519 Записывает в SimplifySettings.MaterialBorderConstraints значение ToUEnum(EEdgeRefineFlags::NoFlip)
520 Вызывает UpdateSimplifySettings(SimplifySettings)
522 Объявляет — FMeshNormalsSettings NormalsSettings;
523 Записывает в NormalsSettings.NormalsType значение ToUEnum(EComputeNormalsType::FromFaceAngleThreshold)
524 Записывает в NormalsSettings.AngleThresholdDeg значение 60.0
525 Вызывает UpdateNormalsSettings(NormalsSettings)
527 Объявляет — FMeshAutoGenerateUVsSettings AutoUVSettings;
528 Записывает в AutoUVSettings.Method значение ToUEnum(EAutoUVMethod::PatchBuilder)
529 Записывает в AutoUVSettings.UVAtlasNumCharts значение 20
530 Записывает в AutoUVSettings.UVAtlasStretch значение 0.1
531 Записывает в AutoUVSettings.XAtlasMaxIterations значение 1
532 Записывает в AutoUVSettings.NumInitialPatches значение 100
533 Записывает в AutoUVSettings.CurvatureAlignment значение 1.0
534 Записывает в AutoUVSettings.MergingThreshold значение 1.5
535 Записывает в AutoUVSettings.MaxAngleDeviationDeg значение 45.0
536 Записывает в AutoUVSettings.SmoothingSteps значение 5
537 Записывает в AutoUVSettings.SmoothingAlpha значение 0.25
538 Записывает в AutoUVSettings.bAutoPack значение false
539 Записывает в AutoUVSettings.PackingTargetWidth значение 512
540 Вызывает UpdateAutoUVSettings(AutoUVSettings)
545 Объявляет — FMeshRepackUVsSettings RepackUVSettings;
546 Вызывает UpdateSettingsSourceNodeValue(*Graph, RepackUVSettingsNode, RepackUVSettings)
549 Объявляет — FMeshTangentsSettings TangentsSettings;
550 Вызывает UpdateSettingsSourceNodeValue(*Graph, TangentsSettingsNode, TangentsSettings)
553 Объявляет — FMeshMakeBakingCacheSettings BakeCacheSettings;
554 Записывает в BakeCacheSettings.Dimensions значение FIntPoint(1024, 1024)
555 Записывает в BakeCacheSettings.Thickness значение 5.0
556 Вызывает UpdateBakeCacheSettings(BakeCacheSettings)
559 Объявляет — FBakeMeshNormalMapSettings NormalMapSettings;
560 Вызывает UpdateSettingsSourceNodeValue(*Graph, BakeNormalMapSettingsNode, NormalMapSettings)
562 Объявляет — FIndexSets IgnoreGroupsForCollision;
563 Вызывает IgnoreGroupsForCollision.AppendSet({ 0 })
564 Вызывает UpdateSettingsSourceNodeValue(*Graph, IgnoreGroupsForCollisionNode, IgnoreGroupsForCollision)
566 Вызывает UpdateCollisionGroupLayerName(CollisionGroupLayerName)
568 Объявляет — FGenerateSimpleCollisionSettings GenSimpleCollisionSettings;
569 Записывает в GenSimpleCollisionSettings.Type значение EGeometryFlow_SimpleCollisionGeometryType::AlignedBoxes
570 Вызывает UpdateGenerateSimpleCollisionSettings(GenSimpleCollisionSettings)
572 Объявляет — TArray<float> Weights;
573 Вызывает UpdateThickenWeightMap(Weights)
```

<a id="sym-174630"></a>

## FGenerateMeshLODGraph::AppendTextureBakeNode

Plugins/Editor/MeshLODToolset/Source/MeshLODToolset/Private/Graphs/GenerateMeshLODGraph.cpp, строка 579 · function

```
int32 FGenerateMeshLODGraph::AppendTextureBakeNode(const TImageBuilder<FVector4f> & SourceImage,const FString & Identifier)
```

AST · строки 579–602

```
581 Объявляет — FBakeTextureGraphInfo NewNode;
582 Записывает в NewNode.Index значение BakeTextureNodes.Num()
583 Записывает в NewNode.Identifier значение Identifier
586 Записывает в NewNode.TexSourceNode значение Graph->AddNodeOfType<FTextureImageSourceNode>(FString::Printf(TEXT("TextureSource%d_%s"), NewNode.Index, *NewNode.Identifier))
589 Записывает в NewNode.BakeNode значение Graph->AddNodeOfType<FBakeMeshTextureImageNode>(FString::Printf(TEXT("BakeTexImage%d_%s"), NewNode.Index, *NewNode.Identifier))
590 Вызывает ensure(Graph->InferConnection(BakeCacheNode, NewNode.BakeNode) == EGeometryFlowResult::Ok)
591 Вызывает ensure(Graph->InferConnection(NewNode.TexSourceNode, NewNode.BakeNode) == EGeometryFlowResult::Ok)
592 Объявляет — FGraph::FHandle BakeTextureImageSettingsNode = Graph->AddNodeOfType<FBakeMeshTextureImageSettingsSourceNode>(TEXT("BakeTextureImageSettings"));
593 Вызывает ensure(Graph->InferConnection(BakeTextureImageSettingsNode, NewNode.BakeNode) == EGeometryFlowResult::Ok)
595 Объявляет — FTextureImage InputTexImage;
596 Записывает в InputTexImage.Image значение SourceImage
597 Вызывает UpdateSourceNodeValue<FTextureImageSourceNode>(*Graph, NewNode.TexSourceNode, InputTexImage)
599 Вызывает BakeTextureNodes.Add(NewNode)
601 Возвращает NewNode.Index
```

<a id="sym-174631"></a>

## FGenerateMeshLODGraph::AppendMultiTextureBakeNode

Plugins/Editor/MeshLODToolset/Source/MeshLODToolset/Private/Graphs/GenerateMeshLODGraph.cpp, строка 605 · function

```
void FGenerateMeshLODGraph::AppendMultiTextureBakeNode(const TMap<int32,TSafeSharedPtr<TImageBuilder<FVector4f>>> & SourceMaterialImages)
```

AST · строки 605–621

```
608 Записывает в MaterialIDTextureSourceNode значение Graph->AddNodeOfType<FMaterialIDToTextureMapSourceNode>(FString::Printf(TEXT("MaterialIDTextureSource")))
611 Записывает в BakeMultiTextureNode значение Graph->AddNodeOfType<FBakeMeshMultiTextureNode>(FString::Printf(TEXT("BakeMultiTexture")))
612 Вызывает ensure(Graph->InferConnection(BakeCacheNode, BakeMultiTextureNode) == EGeometryFlowResult::Ok)
613 Вызывает ensure(Graph->InferConnection(MaterialIDTextureSourceNode, BakeMultiTextureNode) == EGeometryFlowResult::Ok)
614 Записывает в BakeMultiTextureSettingsNode значение Graph->AddNodeOfType<FBakeMeshMultiTextureSettingsSourceNode>(TEXT("BakeMultiTextureSettings"))
615 Вызывает ensure(Graph->InferConnection(BakeMultiTextureSettingsNode, BakeMultiTextureNode) == EGeometryFlowResult::Ok)
617 Объявляет — FMaterialIDToTextureMap InputMap;
618 Записывает в InputMap.MaterialIDTextureMap значение SourceMaterialImages
620 Вызывает UpdateSourceNodeValue<FMaterialIDToTextureMapSourceNode>(*Graph, MaterialIDTextureSourceNode, InputMap)
```

<a id="sym-174632"></a>

## GenerateStaticMeshLODProcessHelpers::AppendOrIncrementSuffix

Plugins/Editor/MeshLODToolset/Source/MeshLODToolset/Private/Graphs/GenerateStaticMeshLODProcess.cpp, строка 75 · function

```
void GenerateStaticMeshLODProcessHelpers::AppendOrIncrementSuffix(FString & S)
```

AST · строки 75–100

```
77 Объявляет — TArray<FString> Substrings;
78 Вызывает S.ParseIntoArray(Substrings, TEXT("_"))
79 Если ( Substrings.Num() <= 1 )
81   Обновляет S операцией += с TEXT("_1")
83 Иначе
85   Объявляет — FString LastSubstring = Substrings.Last();
86   Объявляет — int32 Num;
87   Объявляет — bool bParsed = LexTryParseString(Num, *LastSubstring);
88   Если (bParsed)
90     Операция — ++Num
91     Вызывает Substrings.RemoveAt(Substrings.Num() - 1)
92     Записывает в S значение FString::Join(Substrings, TEXT("_"))
93     Обновляет S операцией += с TEXT("_") + FString::FromInt(Num)
95   Иначе
97     Обновляет S операцией += с TEXT("_1")
```

<a id="sym-174633"></a>

## GenerateStaticMeshLODProcessHelpers::FindUnreferencedMaterials

Plugins/Editor/MeshLODToolset/Source/MeshLODToolset/Private/Graphs/GenerateStaticMeshLODProcess.cpp, строка 102 · function

```
TArray<int32> GenerateStaticMeshLODProcessHelpers::FindUnreferencedMaterials(UStaticMesh * StaticMesh,const FMeshDescription * MeshDescription)
```

AST · строки 102–162

```
104 Объявляет — const TArray<FStaticMaterial>& MaterialSet = StaticMesh->GetStaticMaterials();
105 Объявляет — const int32 NumMaterials = MaterialSet.Num();
107 Объявляет — auto IsValidMaterial = [&MaterialSet](int32 MaterialID) { return MaterialSet[MaterialID].MaterialInterface != nullptr; };
112 Объявляет — TArray<bool> MatUnusedFlags;
113 Вызывает MatUnusedFlags.SetNum(NumMaterials)
114 Объявляет — int32 NumMatUnused = 0;
115 Цикл — for (int32 MaterialID = 0; MaterialID < NumMaterials; ++MaterialID)
117   Записывает в MatUnusedFlags[MaterialID] значение IsValidMaterial(MaterialID)
118   Обновляет NumMatUnused операцией += с MatUnusedFlags[MaterialID]
121 Объявляет — TMap<FPolygonGroupID, int32> PolygonGroupToMaterialIndex;
122 Объявляет — const FStaticMeshConstAttributes Attributes(*MeshDescription);
123 Объявляет — TPolygonGroupAttributesConstRef<FName> PolygonGroupImportedMaterialSlotNames = Attributes.GetPolygonGroupMaterialSlotNames();
125 Перебор — for (FPolygonGroupID PolygonGroupID : MeshDescription->PolygonGroups().GetElementIDs())
127   Объявляет — int32 MaterialIndex = StaticMesh->GetMaterialIndexFromImportedMaterialSlotName(PolygonGroupImportedMaterialSlotNames[PolygonGroupID]);
128   Если (MaterialIndex == INDEX_NONE)
130     Записывает в MaterialIndex значение PolygonGroupID.GetValue()
132   Если (!MaterialSet.IsValidIndex(MaterialIndex))
134     Записывает в MaterialIndex значение 0
136   Вызывает PolygonGroupToMaterialIndex.Add(PolygonGroupID, MaterialIndex)
139 Перебор — for (const FTriangleID TriangleID : MeshDescription->Triangles().GetElementIDs())
141   Объявляет — const FPolygonGroupID PolygonGroupID = MeshDescription->GetTrianglePolygonGroup(TriangleID);
142   Объявляет — const int32 MaterialIndex = PolygonGroupToMaterialIndex[PolygonGroupID];
143   Объявляет — bool& bMatUnusedFlag = MatUnusedFlags[MaterialIndex];
144   Обновляет NumMatUnused операцией -= с static_cast<int32>(bMatUnusedFlag)
145   Записывает в bMatUnusedFlag значение false
146   Если (NumMatUnused == 0)
148     Выходит из ближайшего цикла или switch — break;
152 Объявляет — TArray<int32> UnreferencedMaterials;
153 Вызывает UnreferencedMaterials.Reserve(NumMatUnused)
154 Цикл — for (int32 MaterialID = 0; MaterialID < NumMaterials; ++MaterialID)
156   Если (MatUnusedFlags[MaterialID])
158     Вызывает UnreferencedMaterials.Emplace(MaterialID)
161 Возвращает UnreferencedMaterials
```

<a id="sym-174634"></a>

## GenerateStaticMeshLODProcessHelpers::FindUnreferencedMaterials::__anonf3379ce30202

Plugins/Editor/MeshLODToolset/Source/MeshLODToolset/Private/Graphs/GenerateStaticMeshLODProcess.cpp, строка 107 · function

```
GenerateStaticMeshLODProcessHelpers::FindUnreferencedMaterials::__anonf3379ce30202(int32 MaterialID)
```

Лямбда AST · строки 107–109

```
107 Захват лямбды — [&MaterialSet]
108 Возвращает MaterialSet[MaterialID].MaterialInterface != nullptr
```

<a id="sym-174635"></a>

## UGenerateStaticMeshLODProcess::Initialize

Plugins/Editor/MeshLODToolset/Source/MeshLODToolset/Private/Graphs/GenerateStaticMeshLODProcess.cpp, строка 165 · function

```
bool UGenerateStaticMeshLODProcess::Initialize(UStaticMesh * StaticMeshIn,FProgressCancel * Progress)
```

AST · строки 165–459

```
167 Если (!ensure(StaticMeshIn))
167   Возвращает false
168 Если (!ensure(StaticMeshIn->GetNumSourceModels() > 0))
168   Возвращает false
171 Вызывает FlushRenderingCommands()
173 Записывает в SourceStaticMesh значение StaticMeshIn
175 Записывает в bUsingHiResSource значение SourceStaticMesh->IsHiResMeshDescriptionValid()
176 Объявляет — const FMeshDescription* UseSourceMeshDescription = (bUsingHiResSource) ? SourceStaticMesh->GetHiResMeshDescription() : SourceStaticMesh->GetMeshDescription(0);
179 Если (!UseSourceMeshDescription)
181   Возвращает false
184 Записывает в SourceMeshDescription значение MakeShared<FMeshDescription>()
185 Записывает в *SourceMeshDescription значение *UseSourceMeshDescription
188 Если (bUsingHiResSource == false)
190   Вызывает UE::MeshDescription::InitializeAutoGeneratedAttributes(*SourceMeshDescription, SourceStaticMesh, 0)
194 Вызывает SourceMesh.Clear()
195 Объявляет — TFuture<void> ConvertMesh = Async(GenerateSMLODAsyncExecTarget, [&]() { FMeshDescriptionToDynamicMesh GetSourceMesh; GetSourceMesh.Convert(SourceMeshDescription.Get(), SourceMesh); });
202 Объявляет — const TArray<FStaticMaterial>& Materials = SourceStaticMesh->GetStaticMaterials();
205 Если (Progress)
207   Перебор — for (int32 UnusedMaterialIndex : GenerateStaticMeshLODProcessHelpers::FindUnreferencedMaterials(SourceStaticMesh, SourceMeshDescription.Get()))
209     Объявляет — const TObjectPtr<class UMaterialInterface> MaterialInterface = Materials[UnusedMaterialIndex].MaterialInterface;
210     Если (ensure(MaterialInterface != nullptr))
212       Объявляет — FText WarningText = FText::Format(LOCTEXT("UnusedMaterialWarning", "Found an unused material ({0}). Consider removing it before using this tool."), FText::FromName(MaterialInterface->GetFName()));
214       Вызывает UE_LOGF(LogMeshLODToolset, Warning, "%ls", *WarningText.ToString())
215       Вызывает Progress->AddWarning(WarningText, FProgressCancel::EMessageLevel::UserWarning)
221 Вызывает SourceMaterials.SetNum(Materials.Num())
222 Объявляет — TArray<FReadTextureJob> ReadJobs;
223 Цикл — for (int32 mi = 0; mi < Materials.Num(); ++mi)
225   Записывает в SourceMaterials[mi].SourceMaterial значение Materials[mi]
227   Объявляет — UMaterialInterface* MaterialInterface = Materials[mi].MaterialInterface;
228   Если (MaterialInterface == nullptr)
230     Переходит к следующей итерации — continue;
235   Объявляет — UMaterial* Material = Materials[mi].MaterialInterface->GetMaterial();
238   Объявляет — const UMaterialGraph* MatGraph = Material->MaterialGraph;
240   Если (MatGraph == nullptr)
242     Объявляет — UMaterialGraph* NewMatGraph = CastChecked<UMaterialGraph>(NewObject<UEdGraph>(Material, UMaterialGraph::StaticClass(), NAME_None, RF_Transient));
243     Записывает в NewMatGraph->Material значение Material
244     Вызывает NewMatGraph->RebuildGraph()
245     Записывает в MatGraph значение NewMatGraph
248   Объявляет — bool bFoundTextureNonParamExpession = false;
249   Объявляет — const TArray<TObjectPtr<class UEdGraphNode>>& Nodes = MatGraph->Nodes;
250   Перебор — for (const TObjectPtr<UEdGraphNode>& Node : Nodes)
252     Объявляет — const UMaterialGraphNode* GraphNode = Cast<UMaterialGraphNode>(Node);
253     Если (GraphNode)
255       Объявляет — const UMaterialExpressionTextureSampleParameter* TextureSampleParameterBase = Cast<UMaterialExpressionTextureSampleParameter>(GraphNode->MaterialExpression);
256       Если (!TextureSampleParameterBase)
258         Объявляет — const UMaterialExpressionTextureSample* TextureSampleBase = Cast<UMaterialExpressionTextureSample>(GraphNode->MaterialExpression);
259         Если (TextureSampleBase)
262           Записывает в bFoundTextureNonParamExpession значение true
263           Выходит из ближайшего цикла или switch — break;
269   Если (bFoundTextureNonParamExpession)
271     Объявляет — FText WarningText = FText::Format(LOCTEXT("NonParameterTextureWarning", "Non-parameter texture sampler detected in input material [{0}]. Output materials may have unexpected behaviour."), FText::FromString(Material->GetName()));
273     Вызывает UE_LOGF(LogMeshLODToolset, Warning, "%ls", *WarningText.ToString())
274     Если (Progress)
276       Вызывает Progress->AddWarning(WarningText, FProgressCancel::EMessageLevel::UserWarning)
281   Записывает в SourceMaterials[mi].bHasNormalMap значение false
282   Записывает в SourceMaterials[mi].bHasTexturesToBake значение false
284   Объявляет — TArray<FMaterialParameterInfo> ParameterInfo;
285   Объявляет — TArray<FGuid> ParameterIds;
286   Вызывает MaterialInterface->GetAllTextureParameterInfo(ParameterInfo, ParameterIds)
287   Цикл — for (int32 ti = 0; ti < ParameterInfo.Num(); ++ti)
289     Объявляет — FName ParamName = ParameterInfo[ti].Name;
291     Объявляет — UTexture* CurTexture = nullptr;
292     Объявляет — bool bFound = MaterialInterface->GetTextureParameterValue( FMemoryImageMaterialParameterInfo(ParameterInfo[ti]), CurTexture);
294     Если (ensure(bFound))
296       Если (Cast<UTexture2D>(CurTexture) != nullptr)
298         Объявляет — FTextureInfo TexInfo;
299         Записывает в TexInfo.Texture значение Cast<UTexture2D>(CurTexture)
300         Записывает в TexInfo.ParameterName значение ParamName
302         Записывает в TexInfo.bIsNormalMap значение TexInfo.Texture->IsNormalMap()
303         Обновляет SourceMaterials[mi].bHasNormalMap операцией |= с TexInfo.bIsNormalMap
305         Записывает в TexInfo.bIsDefaultTexture значение UEditorAssetLibrary::GetPathNameForLoadedAsset(TexInfo.Texture).StartsWith(TEXT("/Engine/"))
307         Записывает в TexInfo.bShouldBakeTexture значение (TexInfo.bIsNormalMap == false && TexInfo.bIsDefaultTexture == false)
308         Если (TexInfo.bShouldBakeTexture)
310           Вызывает ReadJobs.Add(FReadTextureJob{ mi, SourceMaterials[mi].SourceTextures.Num() })
312           Записывает в SourceMaterials[mi].bHasTexturesToBake значение true
315         Вызывает SourceMaterials[mi].SourceTextures.Add(TexInfo)
321   Записывает в SourceMaterials[mi].bIsReusable значение (SourceMaterials[mi].bHasNormalMap == false && SourceMaterials[mi].bHasTexturesToBake == false)
328 Если (bUsingHiResSource)
331   Вызывает ConvertMesh.Wait()
333   Объявляет — const FMeshDescription* LOD0MeshDescription = SourceStaticMesh->GetMeshDescription(0);
334   Объявляет — FMeshDescriptionToDynamicMesh GetLOD0Mesh;
335   Объявляет — FDynamicMesh3 LOD0Mesh;
336   Вызывает GetLOD0Mesh.Convert(LOD0MeshDescription, LOD0Mesh)
337   Объявляет — const FDynamicMeshMaterialAttribute* SourceMaterialIDs = SourceMesh.Attributes()->GetMaterialID();
338   Объявляет — const FDynamicMeshMaterialAttribute* LOD0MaterialIDs = LOD0Mesh.Attributes()->GetMaterialID();
339   Если (ensure(SourceMaterialIDs != nullptr && LOD0MaterialIDs != nullptr))
341     Объявляет — int32 NumMaterials = SourceMaterials.Num();
342     Объявляет — TArray<bool> IsBaseMaterial;
343     Вызывает IsBaseMaterial.Init(false, NumMaterials)
344     Объявляет — TArray<bool> IsLOD0Material;
345     Вызывает IsLOD0Material.Init(false, NumMaterials)
347     Перебор — for (int32 tid : SourceMesh.TriangleIndicesItr())
349       Объявляет — int32 MatIdx = SourceMaterialIDs->GetValue(tid);
350       Если (MatIdx >= 0 && MatIdx < NumMaterials)
352         Записывает в IsBaseMaterial[MatIdx] значение true
355     Перебор — for (int32 tid : LOD0Mesh.TriangleIndicesItr())
357       Объявляет — int32 MatIdx = LOD0MaterialIDs->GetValue(tid);
358       Если (MatIdx >= 0 && MatIdx < NumMaterials)
360         Записывает в IsLOD0Material[MatIdx] значение true
364     Цикл — for (int32 k = 0; k < NumMaterials; ++k)
366       Если (IsLOD0Material[k] == true && IsBaseMaterial[k] == false)
368         Записывает в SourceMaterials[k].bIsPreviouslyGeneratedMaterial значение true
369         Записывает в SourceMaterials[k].bHasTexturesToBake значение false
370         Записывает в SourceMaterials[k].bIsReusable значение false
392 Объявляет — TArray<UTexture2D*> UniqueTextures;
393 Объявляет — TArray<TImageBuilder<FVector4f>*> UniqueTextureImages;
394 Перебор — for (FReadTextureJob job : ReadJobs)
397   Объявляет — FSourceMaterialInfo& SourceMaterial = SourceMaterials[job.MatIndex];
398   Если (SourceMaterial.bIsPreviouslyGeneratedMaterial == false && SourceMaterial.bIsReusable == false)
400     Объявляет — FTextureInfo& TexInfo = SourceMaterials[job.MatIndex].SourceTextures[job.TexIndex];
401     Вызывает UE::AssetUtils::ReadTexture(TexInfo.Texture, TexInfo.Image)
402     Записывает в TexInfo.Dimensions значение TexInfo.Image.GetDimensions()
404     Вызывает UniqueTextures.AddUnique(TexInfo.Texture)
405     Вызывает UniqueTextureImages.Add(&TexInfo.Image)
414 Объявляет — TArray<bool> bIsSolidColor;
415 Вызывает bIsSolidColor.Init(false, UniqueTextures.Num())
416 Вызывает ParallelFor(UniqueTextures.Num(), [&](int32 ti) { bIsSolidColor[ti] = UniqueTextureImages[ti]->IsConstantValue(); })
420 Перебор — for (FSourceMaterialInfo& SourceMaterial : SourceMaterials)
422   Если (SourceMaterial.bHasTexturesToBake)
424     Объявляет — int StillToBakeCount = 0;
425     Перебор — for (FTextureInfo& TexInfo : SourceMaterial.SourceTextures)
427       Объявляет — int32 Index = UniqueTextures.IndexOfByKey(TexInfo.Texture);
428       Если (Index != INDEX_NONE && bIsSolidColor[Index])
430         Записывает в TexInfo.bShouldBakeTexture значение false
432       Иначе
434         Операция — StillToBakeCount++
437     Если (StillToBakeCount == 0)
440       Записывает в SourceMaterial.bHasTexturesToBake значение false
441       Записывает в SourceMaterial.bIsReusable значение (SourceMaterial.bHasNormalMap == false)
447 Вызывает ConvertMesh.Wait()
449 Объявляет — FString FullPathWithExtension = UEditorAssetLibrary::GetPathNameForLoadedAsset(SourceStaticMesh);
450 Записывает в SourceAssetPath значение FPaths::GetBaseFilename(FullPathWithExtension, false)
451 Записывает в SourceAssetFolder значение FPaths::GetPath(SourceAssetPath)
452 Записывает в SourceAssetName значение FPaths::GetBaseFilename(FullPathWithExtension, true)
454 Вызывает UpdateDerivedPathName(SourceAssetName, GetDefaultDerivedAssetSuffix())
456 Вызывает InitializeGenerator()
458 Возвращает true
```

<a id="sym-174636"></a>

## UGenerateStaticMeshLODProcess::Initialize::__anonf3379ce30302

Plugins/Editor/MeshLODToolset/Source/MeshLODToolset/Private/Graphs/GenerateStaticMeshLODProcess.cpp, строка 196 · function

```
UGenerateStaticMeshLODProcess::Initialize::__anonf3379ce30302()
```

Лямбда AST · строки 196–199

```
195 Захват лямбды — [&]
197 Объявляет — FMeshDescriptionToDynamicMesh GetSourceMesh;
198 Вызывает GetSourceMesh.Convert(SourceMeshDescription.Get(), SourceMesh)
```

<a id="sym-174637"></a>

## UGenerateStaticMeshLODProcess::Initialize::__anonf3379ce30402

Plugins/Editor/MeshLODToolset/Source/MeshLODToolset/Private/Graphs/GenerateStaticMeshLODProcess.cpp, строка 417 · function

```
UGenerateStaticMeshLODProcess::Initialize::__anonf3379ce30402(int32 ti)
```

Лямбда AST · строки 417–419

```
416 Захват лямбды — [&]
418 Записывает в bIsSolidColor[ti] значение UniqueTextureImages[ti]->IsConstantValue()
```

<a id="sym-174638"></a>

## UGenerateStaticMeshLODProcess::UpdateDerivedPathName

Plugins/Editor/MeshLODToolset/Source/MeshLODToolset/Private/Graphs/GenerateStaticMeshLODProcess.cpp, строка 462 · function

```
void UGenerateStaticMeshLODProcess::UpdateDerivedPathName(const FString & NewAssetBaseName,const FString & NewAssetSuffix)
```

AST · строки 462–479

```
464 Записывает в DerivedAssetNameNoSuffix значение FPaths::MakeValidFileName(NewAssetBaseName.Replace(TEXT(" "), TEXT("_")))
465 Если (DerivedAssetNameNoSuffix.Len() == 0)
467   Записывает в DerivedAssetNameNoSuffix значение SourceAssetName
470 Записывает в DerivedSuffix значение FPaths::MakeValidFileName(NewAssetSuffix.Replace(TEXT(" "), TEXT("_")))
471 Если (DerivedSuffix.Len() == 0)
473   Записывает в DerivedSuffix значение GetDefaultDerivedAssetSuffix()
476 Записывает в DerivedAssetName значение FString::Printf(TEXT("%s%s"), *DerivedAssetNameNoSuffix, *DerivedSuffix)
477 Записывает в DerivedAssetFolder значение SourceAssetFolder
478 Записывает в DerivedAssetPath значение FPaths::Combine(DerivedAssetFolder, DerivedAssetName)
```

<a id="sym-174639"></a>

## UGenerateStaticMeshLODProcess::SelectTextureToBake

Plugins/Editor/MeshLODToolset/Source/MeshLODToolset/Private/Graphs/GenerateStaticMeshLODProcess.cpp, строка 482 · function

```
int UGenerateStaticMeshLODProcess::SelectTextureToBake(const TArray<FTextureInfo> & TextureInfos) const
```

AST · строки 482–541

```
484 Объявляет — TArray<int> TextureVotes;
485 Вызывает TextureVotes.Init(0, TextureInfos.Num())
487 Цикл — for (int TextureIndex = 0; TextureIndex < TextureInfos.Num(); ++TextureIndex)
489   Объявляет — FTextureInfo Info = TextureInfos[TextureIndex];
491   Если (!Info.bIsNormalMap)
493     Операция — ++TextureVotes[TextureIndex]
496   Если (Info.ParameterName == "Diffuse" || Info.ParameterName == "Albedo" || Info.ParameterName == "BaseColor")
498     Операция — ++TextureVotes[TextureIndex]
501   Если (Info.Dimensions.GetWidth() > 0 && Info.Dimensions.GetHeight() > 0)
503     Операция — ++TextureVotes[TextureIndex]
506   Объявляет — UTexture2D* Tex2D = Info.Texture;
508   Если (Tex2D)
511     Если (Tex2D->SRGB != 0)
513       Операция — ++TextureVotes[TextureIndex]
516     Ветка препроцессора — #if WITH_EDITORONLY_DATA
518       Объявляет — ETextureSourceFormat Format = Tex2D->Source.GetFormat();
519       Если (Format == TSF_BGRA8 || Format == TSF_BGRE8 || Format == TSF_RGBA16 || Format == TSF_RGBA16F || Format == TSF_RGBA32F)
521         Операция — ++TextureVotes[TextureIndex]
529 Объявляет — int MaxIndex = -1;
530 Объявляет — int MaxVotes = -1;
531 Цикл — for (int TextureIndex = 0; TextureIndex < TextureInfos.Num(); ++TextureIndex)
533   Если (TextureVotes[TextureIndex] > MaxVotes)
535     Записывает в MaxIndex значение TextureIndex
536     Записывает в MaxVotes значение TextureVotes[TextureIndex]
540 Возвращает MaxIndex
```

<a id="sym-174640"></a>

## UGenerateStaticMeshLODProcess::InitializeGenerator

Plugins/Editor/MeshLODToolset/Source/MeshLODToolset/Private/Graphs/GenerateStaticMeshLODProcess.cpp, строка 545 · function

```
bool UGenerateStaticMeshLODProcess::InitializeGenerator()
```

AST · строки 545–648

```
547 Записывает в Generator значение MakeUnique<FGenerateMeshLODGraph>()
548 Вызывает Generator->BuildGraph( & this->SourceMesh )
551 Вызывает SourceTextureToDerivedTexIndex.Reset()
552 Перебор — for (const FSourceMaterialInfo& MatInfo : SourceMaterials)
554   Если ( MatInfo.bIsPreviouslyGeneratedMaterial == false && MatInfo.bIsReusable == false && MatInfo.bHasTexturesToBake)
556     Перебор — for (const FTextureInfo& TexInfo : MatInfo.SourceTextures)
558       Если (TexInfo.bShouldBakeTexture && (SourceTextureToDerivedTexIndex.Contains(TexInfo.Texture) == false))
561         Объявляет — int32 NewIndex = Generator->AppendTextureBakeNode(TexInfo.Image, TexInfo.Texture->GetName());
562         Вызывает SourceTextureToDerivedTexIndex.Add(TexInfo.Texture, NewIndex)
569 Объявляет — TMap<int32, TSafeSharedPtr<UE::Geometry::TImageBuilder<FVector4f>>> SourceMaterialImages;
572 Цикл — for (int32 MaterialID = 0; MaterialID < SourceMaterials.Num(); ++MaterialID)
574   Объявляет — FSourceMaterialInfo& MatInfo = SourceMaterials[MaterialID];
576   Если (MatInfo.bIsPreviouslyGeneratedMaterial == false && MatInfo.bIsReusable == false && MatInfo.bHasTexturesToBake)
578     Объявляет — int TexIndex = SelectTextureToBake(MatInfo.SourceTextures);
579     Если (TexIndex < 0)
581       Переходит к следующей итерации — continue;
584     Объявляет — FTextureInfo& TextureInfo = MatInfo.SourceTextures[TexIndex];
586     Вызывает MultiTextureParameterName.Add(MaterialID, TextureInfo.ParameterName)
588     Объявляет — TSafeSharedPtr<TImageBuilder<FVector4f>> ImagePtr = MakeSafeShared<TImageBuilder<FVector4f>>(TextureInfo.Image);
590     Вызывает SourceMaterialImages.Add(MaterialID, ImagePtr)
592     Записывает в TextureInfo.bIsUsedInMultiTextureBaking значение true
596 Вызывает Generator->AppendMultiTextureBakeNode(SourceMaterialImages)
600 Вызывает Generator->SetSourceMesh(this->SourceMesh)
605 Записывает в CurrentSettings_Preprocess.FilterGroupLayer значение Generator->GetCurrentPreFilterSettings().FilterGroupLayerName
606 Записывает в CurrentSettings_Preprocess.ThickenAmount значение Generator->GetCurrentThickenSettings().ThickenAmount
607 Записывает в CurrentSettings.MeshGenerator значение static_cast<EGenerateStaticMeshLODProcess_MeshGeneratorModes>(Generator->GetCurrentCoreMeshGeneratorMode())
609 Записывает в CurrentSettings.SolidifyVoxelResolution значение Generator->GetCurrentSolidifySettings().VoxelResolution
610 Записывает в CurrentSettings.WindingThreshold значение Generator->GetCurrentSolidifySettings().WindingThreshold
611 Записывает в CurrentSettings.ClosureDistance значение Generator->GetCurrentMorphologySettings().Distance
612 Записывает в CurrentSettings.bPrefilterVertices значение Generator->GetCurrentGenerateConvexHullMeshSettings().bPrefilterVertices
613 Записывает в CurrentSettings.PrefilterGridResolution значение Generator->GetCurrentGenerateConvexHullMeshSettings().PrefilterGridResolution
615 Записывает в CurrentSettings_Simplify.Method значение static_cast<EGenerateStaticMeshLODProcess_SimplifyMethod>(Generator->GetCurrentSimplifySettings().TargetType)
616 Записывает в CurrentSettings_Simplify.TargetCount значение Generator->GetCurrentSimplifySettings().TargetCount
617 Записывает в CurrentSettings_Simplify.TargetPercentage значение Generator->GetCurrentSimplifySettings().TargetFraction * 100.0f
618 Записывает в CurrentSettings_Simplify.Tolerance значение Generator->GetCurrentSimplifySettings().GeometricTolerance
620 Записывает в CurrentSettings_Normals.Method значение static_cast<EGenerateStaticMeshLODProcess_NormalsMethod>( FGenerateStaticMeshLODProcess_NormalsSettings::MapMethodType((int32)Generator->GetCurrentNormalsSettings().NormalsType, false))
622 Записывает в CurrentSettings_Normals.Angle значение Generator->GetCurrentNormalsSettings().AngleThresholdDeg
624 Записывает в CurrentSettings_Texture.BakeResolution значение (EGenerateStaticMeshLODBakeResolution)Generator->GetCurrentBakeCacheSettings().Dimensions.X
625 Записывает в CurrentSettings_Texture.BakeThickness значение Generator->GetCurrentBakeCacheSettings().Thickness
627 Записывает в CurrentSettings_UV.UVMethod значение static_cast<EGenerateStaticMeshLODProcess_AutoUVMethod>(Generator->GetCurrentAutoUVSettings().Method)
628 Записывает в CurrentSettings_UV.NumUVAtlasCharts значение Generator->GetCurrentAutoUVSettings().UVAtlasNumCharts
629 Записывает в CurrentSettings_UV.NumInitialPatches значение Generator->GetCurrentAutoUVSettings().NumInitialPatches
630 Записывает в CurrentSettings_UV.MergingThreshold значение Generator->GetCurrentAutoUVSettings().MergingThreshold
631 Записывает в CurrentSettings_UV.MaxAngleDeviation значение Generator->GetCurrentAutoUVSettings().MaxAngleDeviationDeg
632 Записывает в CurrentSettings_UV.PatchBuilder.CurvatureAlignment значение Generator->GetCurrentAutoUVSettings().CurvatureAlignment
633 Записывает в CurrentSettings_UV.PatchBuilder.SmoothingSteps значение Generator->GetCurrentAutoUVSettings().SmoothingSteps
634 Записывает в CurrentSettings_UV.PatchBuilder.SmoothingAlpha значение Generator->GetCurrentAutoUVSettings().SmoothingAlpha
636 Объявляет — const UE::GeometryFlow::FGenerateSimpleCollisionSettings& SimpleCollisionSettings = Generator->GetCurrentGenerateSimpleCollisionSettings();
637 Записывает в CurrentSettings_Collision.CollisionType значение static_cast<EGenerateStaticMeshLODSimpleCollisionGeometryType>(SimpleCollisionSettings.Type)
638 Записывает в CurrentSettings_Collision.ConvexTriangleCount значение SimpleCollisionSettings.ConvexHullSettings.SimplifyToTriangleCount
639 Записывает в CurrentSettings_Collision.bPrefilterVertices значение SimpleCollisionSettings.ConvexHullSettings.bPrefilterVertices
640 Записывает в CurrentSettings_Collision.PrefilterGridResolution значение SimpleCollisionSettings.ConvexHullSettings.PrefilterGridResolution
641 Записывает в CurrentSettings_Collision.bSimplifyPolygons значение SimpleCollisionSettings.SweptHullSettings.bSimplifyPolygons
642 Записывает в CurrentSettings_Collision.HullTolerance значение SimpleCollisionSettings.SweptHullSettings.HullTolerance
643 Объявляет — FMeshSimpleShapeApproximation::EProjectedHullAxisMode RHSMode = static_cast<FMeshSimpleShapeApproximation::EProjectedHullAxisMode>(SimpleCollisionSettings.SweptHullSettings.SweepAxis);
644 Записывает в CurrentSettings_Collision.SweepAxis значение static_cast<EGenerateStaticMeshLODProjectedHullAxisMode>(RHSMode)
647 Возвращает true
```

<a id="sym-174641"></a>

## UGenerateStaticMeshLODProcess::UpdateSettings

Plugins/Editor/MeshLODToolset/Source/MeshLODToolset/Private/Graphs/GenerateStaticMeshLODProcess.cpp, строка 651 · function

```
void UGenerateStaticMeshLODProcess::UpdateSettings(const FGenerateStaticMeshLODProcessSettings & NewCombinedSettings)
```

AST · строки 651–688

```
653 Если (NewCombinedSettings.MeshGenerator != CurrentSettings.MeshGenerator)
655   Вызывает Generator->UpdateCoreMeshGeneratorMode(static_cast<FGenerateMeshLODGraph::ECoreMeshGeneratorMode>(NewCombinedSettings.MeshGenerator))
658 Объявляет — bool bSharedVoxelResolutionChanged = (NewCombinedSettings.SolidifyVoxelResolution != CurrentSettings.SolidifyVoxelResolution);
659 Если ( bSharedVoxelResolutionChanged || (NewCombinedSettings.WindingThreshold != CurrentSettings.WindingThreshold))
662   Объявляет — UE::GeometryFlow::FMeshSolidifySettings NewSolidifySettings = Generator->GetCurrentSolidifySettings();
663   Записывает в NewSolidifySettings.VoxelResolution значение NewCombinedSettings.SolidifyVoxelResolution
664   Записывает в NewSolidifySettings.WindingThreshold значение NewCombinedSettings.WindingThreshold
665   Вызывает Generator->UpdateSolidifySettings(NewSolidifySettings)
669 Если ( bSharedVoxelResolutionChanged || (NewCombinedSettings.ClosureDistance != CurrentSettings.ClosureDistance))
672   Объявляет — UE::GeometryFlow::FVoxClosureSettings NewClosureSettings = Generator->GetCurrentMorphologySettings();
673   Записывает в NewClosureSettings.VoxelResolution значение NewCombinedSettings.SolidifyVoxelResolution
674   Записывает в NewClosureSettings.Distance значение NewCombinedSettings.ClosureDistance
675   Вызывает Generator->UpdateMorphologySettings(NewClosureSettings)
678 Если (NewCombinedSettings.bPrefilterVertices != CurrentSettings.bPrefilterVertices || NewCombinedSettings.PrefilterGridResolution != CurrentSettings.PrefilterGridResolution)
681   Объявляет — UE::GeometryFlow::FGenerateConvexHullMeshSettings NewConvexHullSettings = Generator->GetCurrentGenerateConvexHullMeshSettings();
682   Записывает в NewConvexHullSettings.bPrefilterVertices значение NewCombinedSettings.bPrefilterVertices
683   Записывает в NewConvexHullSettings.PrefilterGridResolution значение NewCombinedSettings.PrefilterGridResolution
684   Вызывает Generator->UpdateGenerateConvexHullMeshSettings(NewConvexHullSettings)
687 Записывает в CurrentSettings значение NewCombinedSettings
```

<a id="sym-174642"></a>

## UGenerateStaticMeshLODProcess::UpdatePreprocessSettings

Plugins/Editor/MeshLODToolset/Source/MeshLODToolset/Private/Graphs/GenerateStaticMeshLODProcess.cpp, строка 692 · function

```
void UGenerateStaticMeshLODProcess::UpdatePreprocessSettings(const FGenerateStaticMeshLODProcess_PreprocessSettings & NewCombinedSettings)
```

AST · строки 692–725

```
694 Если (NewCombinedSettings.FilterGroupLayer != CurrentSettings_Preprocess.FilterGroupLayer)
696   Объявляет — FMeshLODGraphPreFilterSettings NewPreFilterSettings = Generator->GetCurrentPreFilterSettings();
697   Записывает в NewPreFilterSettings.FilterGroupLayerName значение NewCombinedSettings.FilterGroupLayer
698   Вызывает Generator->UpdatePreFilterSettings(NewPreFilterSettings)
701 Если (NewCombinedSettings.ThickenAmount != CurrentSettings_Preprocess.ThickenAmount)
703   Объявляет — UE::GeometryFlow::FMeshThickenSettings NewThickenSettings = Generator->GetCurrentThickenSettings();
704   Записывает в NewThickenSettings.ThickenAmount значение NewCombinedSettings.ThickenAmount
705   Вызывает Generator->UpdateThickenSettings(NewThickenSettings)
708 Если (NewCombinedSettings.ThickenWeightMapName != CurrentSettings_Preprocess.ThickenWeightMapName)
710   Объявляет — FIndexedWeightMap1f WeightMap;
711   Объявляет — float DefaultValue = 0.0f;
712   Объявляет — bool bOK = UE::WeightMaps::GetVertexWeightMap(SourceMeshDescription.Get(), NewCombinedSettings.ThickenWeightMapName, WeightMap, DefaultValue);
714   Если (bOK)
716     Вызывает Generator->UpdateThickenWeightMap(WeightMap.Values)
718   Иначе
720     Вызывает Generator->UpdateThickenWeightMap(TArray<float>())
724 Записывает в CurrentSettings_Preprocess значение NewCombinedSettings
```

<a id="sym-174643"></a>

## UGenerateStaticMeshLODProcess::UpdateSimplifySettings

Plugins/Editor/MeshLODToolset/Source/MeshLODToolset/Private/Graphs/GenerateStaticMeshLODProcess.cpp, строка 729 · function

```
void UGenerateStaticMeshLODProcess::UpdateSimplifySettings(const FGenerateStaticMeshLODProcess_SimplifySettings & NewCombinedSettings)
```

AST · строки 729–745

```
731 Если (NewCombinedSettings.Method != CurrentSettings_Simplify.Method || NewCombinedSettings.TargetCount != CurrentSettings_Simplify.TargetCount || NewCombinedSettings.TargetPercentage != CurrentSettings_Simplify.TargetPercentage || NewCombinedSettings.Tolerance != CurrentSettings_Simplify.Tolerance )
736   Объявляет — UE::GeometryFlow::FMeshSimplifySettings NewSimplifySettings = Generator->GetCurrentSimplifySettings();
737   Записывает в NewSimplifySettings.TargetType значение ToUEnum(static_cast<UE::GeometryFlow::EMeshSimplifyTargetType>(NewCombinedSettings.Method))
738   Записывает в NewSimplifySettings.TargetCount значение NewCombinedSettings.TargetCount
739   Записывает в NewSimplifySettings.TargetFraction значение NewCombinedSettings.TargetPercentage / 100.0f
740   Записывает в NewSimplifySettings.GeometricTolerance значение NewCombinedSettings.Tolerance
741   Вызывает Generator->UpdateSimplifySettings(NewSimplifySettings)
744 Записывает в CurrentSettings_Simplify значение NewCombinedSettings
```

<a id="sym-174644"></a>

## FGenerateStaticMeshLODProcess_NormalsSettings::MapMethodType

Plugins/Editor/MeshLODToolset/Source/MeshLODToolset/Private/Graphs/GenerateStaticMeshLODProcess.cpp, строка 749 · function

```
int32 FGenerateStaticMeshLODProcess_NormalsSettings::MapMethodType(int32 From,bool bProcessToGraph)
```

AST · строки 749–771

```
751 Если (bProcessToGraph)
753   Выбор ветви — switch (static_cast<EGenerateStaticMeshLODProcess_NormalsMethod>(From))
755     Ветка default
756     Ветка EGenerateStaticMeshLODProcess_NormalsMethod::FromAngleThreshold
756       Возвращает (int32)UE::GeometryFlow::EComputeNormalsType::FromFaceAngleThreshold
757     Ветка EGenerateStaticMeshLODProcess_NormalsMethod::PerVertex
757       Возвращает (int32)UE::GeometryFlow::EComputeNormalsType::PerVertex
758     Ветка EGenerateStaticMeshLODProcess_NormalsMethod::PerTriangle
758       Возвращает (int32)UE::GeometryFlow::EComputeNormalsType::PerTriangle
761 Иначе
763   Выбор ветви — switch (static_cast<UE::GeometryFlow::EComputeNormalsType>(From))
765     Ветка default
766     Ветка UE::GeometryFlow::EComputeNormalsType::FromFaceAngleThreshold
766       Возвращает (int32)EGenerateStaticMeshLODProcess_NormalsMethod::FromAngleThreshold
767     Ветка UE::GeometryFlow::EComputeNormalsType::PerVertex
767       Возвращает (int32)EGenerateStaticMeshLODProcess_NormalsMethod::PerVertex
768     Ветка UE::GeometryFlow::EComputeNormalsType::PerTriangle
768       Возвращает (int32)EGenerateStaticMeshLODProcess_NormalsMethod::PerTriangle
```

<a id="sym-174645"></a>

## UGenerateStaticMeshLODProcess::UpdateNormalsSettings

Plugins/Editor/MeshLODToolset/Source/MeshLODToolset/Private/Graphs/GenerateStaticMeshLODProcess.cpp, строка 774 · function

```
void UGenerateStaticMeshLODProcess::UpdateNormalsSettings(const FGenerateStaticMeshLODProcess_NormalsSettings & NewCombinedSettings)
```

AST · строки 774–789

```
776 Если (NewCombinedSettings.Method != CurrentSettings_Normals.Method || NewCombinedSettings.Angle != CurrentSettings_Normals.Angle )
779   Объявляет — UE::GeometryFlow::FMeshNormalsSettings NewNormalsSettings = Generator->GetCurrentNormalsSettings();
781   Записывает в NewNormalsSettings.NormalsType значение ToUEnum(static_cast<UE::GeometryFlow::EComputeNormalsType>( FGenerateStaticMeshLODProcess_NormalsSettings::MapMethodType((int32)NewCombinedSettings.Method, true)))
783   Записывает в NewNormalsSettings.AngleThresholdDeg значение NewCombinedSettings.Angle
785   Вызывает Generator->UpdateNormalsSettings(NewNormalsSettings)
788 Записывает в CurrentSettings_Normals значение NewCombinedSettings
```

<a id="sym-174646"></a>

## UGenerateStaticMeshLODProcess::UpdateTextureSettings

Plugins/Editor/MeshLODToolset/Source/MeshLODToolset/Private/Graphs/GenerateStaticMeshLODProcess.cpp, строка 793 · function

```
void UGenerateStaticMeshLODProcess::UpdateTextureSettings(const FGenerateStaticMeshLODProcess_TextureSettings & NewCombinedSettings)
```

AST · строки 793–806

```
795 Если ( (NewCombinedSettings.BakeResolution != CurrentSettings_Texture.BakeResolution) || (NewCombinedSettings.BakeThickness != CurrentSettings_Texture.BakeThickness) || (NewCombinedSettings.bCombineTextures != CurrentSettings_Texture.bCombineTextures))
799   Объявляет — UE::GeometryFlow::FMeshMakeBakingCacheSettings NewBakeSettings = Generator->GetCurrentBakeCacheSettings();
800   Записывает в NewBakeSettings.Dimensions значение FIntPoint((int32)NewCombinedSettings.BakeResolution, (int32)NewCombinedSettings.BakeResolution)
801   Записывает в NewBakeSettings.Thickness значение NewCombinedSettings.BakeThickness
802   Вызывает Generator->UpdateBakeCacheSettings(NewBakeSettings)
805 Записывает в CurrentSettings_Texture значение NewCombinedSettings
```

<a id="sym-174647"></a>

## UGenerateStaticMeshLODProcess::UpdateUVSettings

Plugins/Editor/MeshLODToolset/Source/MeshLODToolset/Private/Graphs/GenerateStaticMeshLODProcess.cpp, строка 811 · function

```
void UGenerateStaticMeshLODProcess::UpdateUVSettings(const FGenerateStaticMeshLODProcess_UVSettings & NewCombinedSettings)
```

AST · строки 811–839

```
813 Если (NewCombinedSettings.UVMethod != CurrentSettings_UV.UVMethod || NewCombinedSettings.NumUVAtlasCharts != CurrentSettings_UV.NumUVAtlasCharts || NewCombinedSettings.NumInitialPatches != CurrentSettings_UV.NumInitialPatches || NewCombinedSettings.MergingThreshold != CurrentSettings_UV.MergingThreshold || NewCombinedSettings.MaxAngleDeviation != CurrentSettings_UV.MaxAngleDeviation || NewCombinedSettings.PatchBuilder.CurvatureAlignment != CurrentSettings_UV.PatchBuilder.CurvatureAlignment || NewCombinedSettings.PatchBuilder.SmoothingSteps != CurrentSettings_UV.PatchBuilder.SmoothingSteps || NewCombinedSettings.PatchBuilder.SmoothingAlpha != CurrentSettings_UV.PatchBuilder.SmoothingAlpha )
822   Объявляет — UE::GeometryFlow::FMeshAutoGenerateUVsSettings NewAutoUVSettings = Generator->GetCurrentAutoUVSettings();
823   Записывает в NewAutoUVSettings.Method значение ToUEnum( (EAutoUVMethod)(int)NewCombinedSettings.UVMethod)
825   Записывает в NewAutoUVSettings.UVAtlasNumCharts значение NewCombinedSettings.NumUVAtlasCharts
827   Записывает в NewAutoUVSettings.NumInitialPatches значение NewCombinedSettings.NumInitialPatches
828   Записывает в NewAutoUVSettings.CurvatureAlignment значение NewCombinedSettings.PatchBuilder.CurvatureAlignment
829   Записывает в NewAutoUVSettings.MergingThreshold значение NewCombinedSettings.MergingThreshold
830   Записывает в NewAutoUVSettings.MaxAngleDeviationDeg значение NewCombinedSettings.MaxAngleDeviation
831   Записывает в NewAutoUVSettings.SmoothingSteps значение NewCombinedSettings.PatchBuilder.SmoothingSteps
832   Записывает в NewAutoUVSettings.SmoothingAlpha значение NewCombinedSettings.PatchBuilder.SmoothingAlpha
835   Вызывает Generator->UpdateAutoUVSettings(NewAutoUVSettings)
838 Записывает в CurrentSettings_UV значение NewCombinedSettings
```

<a id="sym-174648"></a>

## UGenerateStaticMeshLODProcess::UpdateCollisionSettings

Plugins/Editor/MeshLODToolset/Source/MeshLODToolset/Private/Graphs/GenerateStaticMeshLODProcess.cpp, строка 844 · function

```
void UGenerateStaticMeshLODProcess::UpdateCollisionSettings(const FGenerateStaticMeshLODProcess_CollisionSettings & NewCombinedSettings)
```

AST · строки 844–871

```
846 Если (NewCombinedSettings.CollisionGroupLayerName != CurrentSettings_Collision.CollisionGroupLayerName)
848   Вызывает Generator->UpdateCollisionGroupLayerName(NewCombinedSettings.CollisionGroupLayerName)
851 Если (NewCombinedSettings.ConvexTriangleCount != CurrentSettings_Collision.ConvexTriangleCount || NewCombinedSettings.bPrefilterVertices != CurrentSettings_Collision.bPrefilterVertices || NewCombinedSettings.PrefilterGridResolution != CurrentSettings_Collision.PrefilterGridResolution || NewCombinedSettings.bSimplifyPolygons != CurrentSettings_Collision.bSimplifyPolygons || NewCombinedSettings.HullTolerance != CurrentSettings_Collision.HullTolerance || NewCombinedSettings.SweepAxis != CurrentSettings_Collision.SweepAxis || NewCombinedSettings.CollisionType != CurrentSettings_Collision.CollisionType)
859   Объявляет — UE::GeometryFlow::FGenerateSimpleCollisionSettings NewGenCollisionSettings = Generator->GetCurrentGenerateSimpleCollisionSettings();
860   Записывает в NewGenCollisionSettings.Type значение static_cast<EGeometryFlow_SimpleCollisionGeometryType>(NewCombinedSettings.CollisionType)
861   Записывает в NewGenCollisionSettings.ConvexHullSettings.SimplifyToTriangleCount значение NewCombinedSettings.ConvexTriangleCount
862   Записывает в NewGenCollisionSettings.ConvexHullSettings.bPrefilterVertices значение NewCombinedSettings.bPrefilterVertices
863   Записывает в NewGenCollisionSettings.ConvexHullSettings.PrefilterGridResolution значение NewCombinedSettings.PrefilterGridResolution
864   Записывает в NewGenCollisionSettings.SweptHullSettings.bSimplifyPolygons значение NewCombinedSettings.bSimplifyPolygons
865   Записывает в NewGenCollisionSettings.SweptHullSettings.HullTolerance значение NewCombinedSettings.HullTolerance
866   Записывает в NewGenCollisionSettings.SweptHullSettings.SweepAxis значение static_cast<EGeometryFlow_ProjectedHullAxisMode>(NewCombinedSettings.SweepAxis)
867   Вызывает Generator->UpdateGenerateSimpleCollisionSettings(NewGenCollisionSettings)
870 Записывает в CurrentSettings_Collision значение NewCombinedSettings
```

<a id="sym-174649"></a>

## UGenerateStaticMeshLODProcess::GetSourceBakeMaterials

Plugins/Editor/MeshLODToolset/Source/MeshLODToolset/Private/Graphs/GenerateStaticMeshLODProcess.cpp, строка 875 · function

```
TArray<UMaterialInterface * > UGenerateStaticMeshLODProcess::GetSourceBakeMaterials() const
```

AST · строки 875–886

```
877 Объявляет — TArray<UMaterialInterface*> UniqueMaterials;
878 Перебор — for (const FSourceMaterialInfo& MatInfo : SourceMaterials)
880   Если (MatInfo.bHasTexturesToBake)
882     Вызывает UniqueMaterials.AddUnique(MatInfo.SourceMaterial.MaterialInterface)
885 Возвращает UniqueMaterials
```

<a id="sym-174650"></a>

## UGenerateStaticMeshLODProcess::UpdateSourceBakeMaterialConstraint

Plugins/Editor/MeshLODToolset/Source/MeshLODToolset/Private/Graphs/GenerateStaticMeshLODProcess.cpp, строка 888 · function

```
void UGenerateStaticMeshLODProcess::UpdateSourceBakeMaterialConstraint(UMaterialInterface * Material,EMaterialBakingConstraint Constraint)
```

AST · строки 888–897

```
890 Перебор — for (FSourceMaterialInfo& MatInfo : SourceMaterials)
892   Если (MatInfo.SourceMaterial.MaterialInterface == Material)
894     Записывает в MatInfo.Constraint значение Constraint
```

<a id="sym-174651"></a>

## UGenerateStaticMeshLODProcess::GetSourceBakeTextures

Plugins/Editor/MeshLODToolset/Source/MeshLODToolset/Private/Graphs/GenerateStaticMeshLODProcess.cpp, строка 900 · function

```
TArray<UTexture2D * > UGenerateStaticMeshLODProcess::GetSourceBakeTextures() const
```

AST · строки 900–917

```
902 Объявляет — TArray<UTexture2D*> UniqueTextures;
903 Перебор — for (const FSourceMaterialInfo& MatInfo : SourceMaterials)
905   Если (MatInfo.bHasTexturesToBake)
907     Перебор — for (const FTextureInfo& TexInfo : MatInfo.SourceTextures)
909       Если (TexInfo.bShouldBakeTexture)
911         Вызывает UniqueTextures.AddUnique(TexInfo.Texture)
916 Возвращает UniqueTextures
```

<a id="sym-174652"></a>

## UGenerateStaticMeshLODProcess::UpdateSourceBakeTextureConstraint

Plugins/Editor/MeshLODToolset/Source/MeshLODToolset/Private/Graphs/GenerateStaticMeshLODProcess.cpp, строка 920 · function

```
void UGenerateStaticMeshLODProcess::UpdateSourceBakeTextureConstraint(UTexture2D * Texture,ETextureBakingConstraint Constraint)
```

AST · строки 920–935

```
922 Перебор — for (FSourceMaterialInfo& MatInfo : SourceMaterials)
924   Если (MatInfo.bHasTexturesToBake)
926     Перебор — for (FTextureInfo& TexInfo : MatInfo.SourceTextures)
928       Если (TexInfo.Texture == Texture)
930         Записывает в TexInfo.Constraint значение Constraint
```

<a id="sym-174653"></a>

## UGenerateStaticMeshLODProcess::ComputeDerivedSourceData

Plugins/Editor/MeshLODToolset/Source/MeshLODToolset/Private/Graphs/GenerateStaticMeshLODProcess.cpp, строка 941 · function

```
bool UGenerateStaticMeshLODProcess::ComputeDerivedSourceData(FProgressCancel * Progress)
```

AST · строки 941–1006

```
943 Если (Generator == nullptr)
945   Возвращает false
948 Вызывает DerivedTextureImages.Reset()
950 Вызывает Generator->EvaluateResult( this->DerivedLODMesh, this->DerivedLODMeshTangents, this->DerivedCollision, this->DerivedNormalMapImage, this->DerivedTextureImages, this->DerivedMultiTextureBakeImage, Progress)
959 Если (Progress && Progress->Cancelled())
961   Возвращает false
965 Объявляет — int32 NumMaterials = SourceMaterials.Num();
966 Вызывает DerivedMaterials.SetNum(NumMaterials)
967 Цикл — for (int32 mi = 0; mi < NumMaterials; ++mi)
969   Записывает в DerivedMaterials[mi].SourceMaterialIndex значение mi
970   Записывает в DerivedMaterials[mi].bUseSourceMaterialDirectly значение SourceMaterials[mi].bIsReusable || SourceMaterials[mi].bIsPreviouslyGeneratedMaterial || (SourceMaterials[mi].Constraint == EMaterialBakingConstraint::UseExistingMaterial)
975   Если (DerivedMaterials[mi].bUseSourceMaterialDirectly)
977     Записывает в DerivedMaterials[mi].DerivedMaterial значение SourceMaterials[mi].SourceMaterial
979   Иначе
982     Записывает в DerivedMaterials[mi].DerivedTextures значение SourceMaterials[mi].SourceTextures
987 Перебор — for (FDerivedMaterialInfo& MatInfo : DerivedMaterials)
989   Перебор — for (FTextureInfo& TexInfo : MatInfo.DerivedTextures)
991     Если (SourceTextureToDerivedTexIndex.Contains(TexInfo.Texture))
993       Объявляет — int32 BakedTexIndex = SourceTextureToDerivedTexIndex[TexInfo.Texture];
994       Объявляет — const TUniquePtr<UE::GeometryFlow::FTextureImage>& DerivedTex = DerivedTextureImages[BakedTexIndex];
995       Записывает в TexInfo.Dimensions значение DerivedTex->Image.GetDimensions()
1000       Записывает в TexInfo.Image значение DerivedTex->Image
1005 Возвращает true
```

<a id="sym-174654"></a>

## UGenerateStaticMeshLODProcess::GetDerivedMaterialsPreview

Plugins/Editor/MeshLODToolset/Source/MeshLODToolset/Private/Graphs/GenerateStaticMeshLODProcess.cpp, строка 1011 · function

```
void UGenerateStaticMeshLODProcess::GetDerivedMaterialsPreview(FPreviewMaterials & MaterialSetOut)
```

AST · строки 1011–1129

```
1014 Вызывает CollectGarbage(GARBAGE_COLLECTION_KEEPFLAGS)
1016 Объявляет — bool bAnyMaterialUsedGeneratedNormalMap = false;
1019 Объявляет — int32 NumMaterials = SourceMaterials.Num();
1020 Вызывает check(DerivedMaterials.Num() == NumMaterials)
1021 Объявляет — TMap<UTexture2D*, UTexture2D*> SourceToPreviewTexMap;
1022 Цикл — for (int32 mi = 0; mi < NumMaterials; ++mi)
1024   Объявляет — const FSourceMaterialInfo& SourceMaterialInfo = SourceMaterials[mi];
1025   Если (SourceMaterialInfo.bIsReusable || SourceMaterialInfo.bIsPreviouslyGeneratedMaterial || SourceMaterialInfo.Constraint == EMaterialBakingConstraint::UseExistingMaterial )
1029     Переходит к следующей итерации — continue;
1032   Если (SourceMaterialInfo.bHasNormalMap)
1034     Записывает в bAnyMaterialUsedGeneratedNormalMap значение true
1037   Объявляет — const FDerivedMaterialInfo& DerivedMaterialInfo = DerivedMaterials[mi];
1039   Объявляет — int32 NumTextures = SourceMaterialInfo.SourceTextures.Num();
1040   Вызывает check(DerivedMaterialInfo.DerivedTextures.Num() == NumTextures)
1041   Цикл — for (int32 ti = 0; ti < NumTextures; ++ti)
1043     Объявляет — const FTextureInfo& SourceTex = SourceMaterialInfo.SourceTextures[ti];
1045     Если (CurrentSettings_Texture.bCombineTextures && SourceTex.bIsUsedInMultiTextureBaking)
1047       Переходит к следующей итерации — continue;
1050     Объявляет — bool bConvertToSRGB = SourceTex.Texture->SRGB;
1051     Объявляет — const FTextureInfo& DerivedTex = DerivedMaterialInfo.DerivedTextures[ti];
1052     Если (DerivedTex.bShouldBakeTexture && SourceTex.Constraint != ETextureBakingConstraint::UseExistingTexture )
1055       Объявляет — FTexture2DBuilder TextureBuilder;
1056       Вызывает TextureBuilder.Initialize(FTexture2DBuilder::ETextureType::Color, DerivedTex.Dimensions)
1057       Записывает в TextureBuilder.GetTexture2D()->SRGB значение bConvertToSRGB
1058       Вызывает TextureBuilder.Copy(DerivedTex.Image, bConvertToSRGB)
1059       Вызывает TextureBuilder.Commit(false)
1060       Объявляет — UTexture2D* PreviewTex = TextureBuilder.GetTexture2D();
1061       Если (ensure(PreviewTex))
1063         Вызывает SourceToPreviewTexMap.Add(SourceTex.Texture, PreviewTex)
1064         Вызывает MaterialSetOut.Textures.Add(PreviewTex)
1071 Объявляет — UTexture2D* PreviewNormalMapTex = nullptr;
1072 Если (bAnyMaterialUsedGeneratedNormalMap)
1074   Объявляет — FTexture2DBuilder NormapMapBuilder;
1075   Вызывает NormapMapBuilder.Initialize(FTexture2DBuilder::ETextureType::NormalMap, DerivedNormalMapImage.Image.GetDimensions())
1076   Вызывает NormapMapBuilder.Copy(DerivedNormalMapImage.Image, false)
1077   Вызывает NormapMapBuilder.Commit(false)
1078   Записывает в PreviewNormalMapTex значение NormapMapBuilder.GetTexture2D()
1079   Вызывает MaterialSetOut.Textures.Add(PreviewNormalMapTex)
1083 Если (CurrentSettings_Texture.bCombineTextures)
1085   Объявляет — bool bConvertToSRGB = true;
1087   Объявляет — FTexture2DBuilder MultiTextureBuilder;
1088   Вызывает MultiTextureBuilder.Initialize(FTexture2DBuilder::ETextureType::Color, DerivedMultiTextureBakeImage.Image.GetDimensions())
1089   Записывает в MultiTextureBuilder.GetTexture2D()->SRGB значение bConvertToSRGB
1090   Вызывает MultiTextureBuilder.Copy(DerivedMultiTextureBakeImage.Image, bConvertToSRGB)
1091   Вызывает MultiTextureBuilder.Commit(false)
1093   Записывает в DerivedMultiTextureBakeResult значение MultiTextureBuilder.GetTexture2D()
1094   Вызывает MaterialSetOut.Textures.Add(DerivedMultiTextureBakeResult)
1099 Цикл — for (int32 mi = 0; mi < NumMaterials; ++mi)
1101   Объявляет — const FSourceMaterialInfo& SourceMaterialInfo = SourceMaterials[mi];
1102   Объявляет — UMaterialInterface* MaterialInterface = SourceMaterialInfo.SourceMaterial.MaterialInterface;
1104   Если (SourceMaterialInfo.bIsReusable || SourceMaterialInfo.bIsPreviouslyGeneratedMaterial || SourceMaterialInfo.Constraint == EMaterialBakingConstraint::UseExistingMaterial )
1108     Вызывает MaterialSetOut.Materials.Add(MaterialInterface)
1110   Иначе
1113     Объявляет — UMaterialInstanceDynamic* GeneratedMID = UMaterialInstanceDynamic::Create(MaterialInterface, NULL);
1116     Вызывает UpdateMaterialTextureParameters(GeneratedMID, SourceMaterialInfo, SourceToPreviewTexMap, PreviewNormalMapTex)
1118     Если (CurrentSettings_Texture.bCombineTextures && DerivedMultiTextureBakeResult && MultiTextureParameterName.Contains(mi))
1120       Объявляет — FMaterialParameterInfo ParamInfo(MultiTextureParameterName[mi]);
1121       Вызывает GeneratedMID->SetTextureParameterValueByInfo(ParamInfo, DerivedMultiTextureBakeResult)
1124     Вызывает MaterialSetOut.Materials.Add(GeneratedMID)
```

<a id="sym-174655"></a>

## UGenerateStaticMeshLODProcess::UpdateMaterialTextureParameters

Plugins/Editor/MeshLODToolset/Source/MeshLODToolset/Private/Graphs/GenerateStaticMeshLODProcess.cpp, строка 1132 · function

```
void UGenerateStaticMeshLODProcess::UpdateMaterialTextureParameters(UMaterialInstanceDynamic * Material,const FSourceMaterialInfo & SourceMaterialInfo,const TMap<UTexture2D *,UTexture2D * > & PreviewTextures,UTexture2D * PreviewNormalMap)
```

AST · строки 1132–1175

```
1138 Вызывает ensure((SourceMaterialInfo.bHasNormalMap == false) || (PreviewNormalMap != nullptr))
1140 Вызывает Material->Modify()
1141 Объявляет — int32 NumTextures = SourceMaterialInfo.SourceTextures.Num();
1142 Цикл — for (int32 ti = 0; ti < NumTextures; ++ti)
1144   Объявляет — const FTextureInfo& SourceTex = SourceMaterialInfo.SourceTextures[ti];
1146   Если (SourceTex.Constraint == ETextureBakingConstraint::UseExistingTexture)
1148     Объявляет — FMaterialParameterInfo ParamInfo(SourceTex.ParameterName);
1149     Вызывает Material->SetTextureParameterValueByInfo(ParamInfo, SourceTex.Texture)
1151   Иначе
1151     Если (SourceTex.bIsNormalMap)
1153       Если (PreviewNormalMap)
1155         Объявляет — FMaterialParameterInfo ParamInfo(SourceTex.ParameterName);
1156         Вызывает Material->SetTextureParameterValueByInfo(ParamInfo, PreviewNormalMap)
1159     Иначе
1159       Если (SourceTex.bShouldBakeTexture)
1161         Если (CurrentSettings_Texture.bCombineTextures && SourceTex.bIsUsedInMultiTextureBaking)
1163           Переходит к следующей итерации — continue;
1166         Объявляет — UTexture2D*const* FoundTexture = PreviewTextures.Find(SourceTex.Texture);
1167         Если (ensure(FoundTexture))
1169           Объявляет — FMaterialParameterInfo ParamInfo(SourceTex.ParameterName);
1170           Вызывает Material->SetTextureParameterValueByInfo(ParamInfo, *FoundTexture)
1174 Вызывает Material->PostEditChange()
```

<a id="sym-174656"></a>

## UGenerateStaticMeshLODProcess::WriteDerivedAssetData

Plugins/Editor/MeshLODToolset/Source/MeshLODToolset/Private/Graphs/GenerateStaticMeshLODProcess.cpp, строка 1181 · function

```
bool UGenerateStaticMeshLODProcess::WriteDerivedAssetData()
```

AST · строки 1181–1198

```
1183 Вызывает AllDerivedTextures.Reset()
1185 Объявляет — constexpr bool bCreatingNewStaticMeshAsset = true;
1186 Записывает в DerivedAssetGUIDKey значение FGuid::NewGuid().ToString(EGuidFormats::UniqueObjectGuid).ToUpper()
1188 Вызывает WriteDerivedTextures(bCreatingNewStaticMeshAsset)
1190 Вызывает WriteDerivedMaterials(bCreatingNewStaticMeshAsset)
1192 Вызывает WriteDerivedStaticMeshAsset()
1195 Вызывает AllDerivedTextures.Reset()
1197 Возвращает true
```

<a id="sym-174657"></a>

## UGenerateStaticMeshLODProcess::UpdateSourceAsset

Plugins/Editor/MeshLODToolset/Source/MeshLODToolset/Private/Graphs/GenerateStaticMeshLODProcess.cpp, строка 1201 · function

```
void UGenerateStaticMeshLODProcess::UpdateSourceAsset(bool bSetNewHDSourceAsset)
```

AST · строки 1201–1216

```
1203 Вызывает AllDerivedTextures.Reset()
1205 Объявляет — constexpr bool bCreatingNewStaticMeshAsset = false;
1206 Записывает в DerivedAssetGUIDKey значение FGuid::NewGuid().ToString(EGuidFormats::UniqueObjectGuid).ToUpper()
1208 Вызывает WriteDerivedTextures(bCreatingNewStaticMeshAsset)
1210 Вызывает WriteDerivedMaterials(bCreatingNewStaticMeshAsset)
1212 Вызывает UpdateSourceStaticMeshAsset(bSetNewHDSourceAsset)
1215 Вызывает AllDerivedTextures.Reset()
```

<a id="sym-174658"></a>

## UGenerateStaticMeshLODProcess::IsSourceAsset

Plugins/Editor/MeshLODToolset/Source/MeshLODToolset/Private/Graphs/GenerateStaticMeshLODProcess.cpp, строка 1220 · function

```
bool UGenerateStaticMeshLODProcess::IsSourceAsset(const FString & AssetPath) const
```

AST · строки 1220–1252

```
1222 Если (UEditorAssetLibrary::DoesAssetExist(AssetPath))
1224   Объявляет — const FAssetData AssetData = UEditorAssetLibrary::FindAssetData(AssetPath);
1226   Перебор — for (const FSourceMaterialInfo& MaterialInfo : SourceMaterials)
1228     Объявляет — UMaterialInterface* MaterialInterface = MaterialInfo.SourceMaterial.MaterialInterface;
1229     Если (MaterialInterface == nullptr)
1231       Переходит к следующей итерации — continue;
1234     Объявляет — FString SourceMaterialPath = UEditorAssetLibrary::GetPathNameForLoadedAsset(MaterialInterface);
1235     Если (UEditorAssetLibrary::FindAssetData(SourceMaterialPath) == AssetData)
1237       Возвращает true
1240     Перебор — for (const FTextureInfo& TextureInfo : MaterialInfo.SourceTextures)
1242       Объявляет — FString SourceTexturePath = UEditorAssetLibrary::GetPathNameForLoadedAsset(TextureInfo.Texture);
1243       Если (UEditorAssetLibrary::FindAssetData(SourceTexturePath) == AssetData)
1245         Возвращает true
1251 Возвращает false
```

<a id="sym-174659"></a>

## UGenerateStaticMeshLODProcess::WriteDerivedTextures

Plugins/Editor/MeshLODToolset/Source/MeshLODToolset/Private/Graphs/GenerateStaticMeshLODProcess.cpp, строка 1256 · function

```
void UGenerateStaticMeshLODProcess::WriteDerivedTextures(bool bCreatingNewStaticMeshAsset)
```

AST · строки 1256–1392

```
1258 Объявляет — IAssetTools& AssetTools = FModuleManager::Get().LoadModuleChecked<FAssetToolsModule>("AssetTools").Get();
1263 Объявляет — TMap<UTexture2D*, UTexture2D*> WrittenSourceToDerived;
1267 Объявляет — bool bAnyMaterialUsedGeneratedNormalMap = false;
1268 Объявляет — bool bAnyMaterialUsedMultiTexture = false;
1269 Объявляет — int32 NumMaterials = SourceMaterials.Num();
1270 Цикл — for (int32 mi = 0; mi < NumMaterials; ++mi)
1272   Объявляет — const FSourceMaterialInfo& SourceMaterialInfo = SourceMaterials[mi];
1273   Если (SourceMaterialInfo.bIsReusable || SourceMaterialInfo.bIsPreviouslyGeneratedMaterial || SourceMaterialInfo.Constraint == EMaterialBakingConstraint::UseExistingMaterial)
1277     Переходит к следующей итерации — continue;
1279   Если (SourceMaterialInfo.bHasNormalMap)
1281     Записывает в bAnyMaterialUsedGeneratedNormalMap значение true
1283   Если (CurrentSettings_Texture.bCombineTextures && MultiTextureParameterName.Contains(mi))
1285     Записывает в bAnyMaterialUsedMultiTexture значение true
1291 Вызывает check(DerivedMaterials.Num() == NumMaterials)
1292 Цикл — for (int32 mi = 0; mi < NumMaterials; ++mi)
1294   Объявляет — const FSourceMaterialInfo& SourceMaterialInfo = SourceMaterials[mi];
1295   Если (SourceMaterialInfo.bIsReusable || SourceMaterialInfo.bIsPreviouslyGeneratedMaterial || SourceMaterialInfo.Constraint == EMaterialBakingConstraint::UseExistingMaterial )
1299     Переходит к следующей итерации — continue;
1302   Объявляет — FDerivedMaterialInfo& DerivedMaterialInfo = DerivedMaterials[mi];
1304   Объявляет — int32 NumTextures = SourceMaterialInfo.SourceTextures.Num();
1305   Вызывает check(DerivedMaterialInfo.DerivedTextures.Num() == NumTextures)
1306   Цикл — for (int32 ti = 0; ti < NumTextures; ++ti)
1308     Объявляет — const FTextureInfo& SourceTex = SourceMaterialInfo.SourceTextures[ti];
1309     Объявляет — FTextureInfo& DerivedTex = DerivedMaterialInfo.DerivedTextures[ti];
1311     Если (WrittenSourceToDerived.Contains(SourceTex.Texture))
1314       Записывает в DerivedTex.Texture значение WrittenSourceToDerived[SourceTex.Texture]
1315       Переходит к следующей итерации — continue;
1318     Объявляет — bool bConvertToSRGB = SourceTex.Texture->SRGB;
1320     Если (DerivedTex.bShouldBakeTexture == false || DerivedTex.Constraint == ETextureBakingConstraint::UseExistingTexture)
1323       Переходит к следующей итерации — continue;
1326     Объявляет — FTexture2DBuilder TextureBuilder;
1327     Вызывает TextureBuilder.Initialize(FTexture2DBuilder::ETextureType::Color, DerivedTex.Dimensions)
1328     Записывает в TextureBuilder.GetTexture2D()->SRGB значение bConvertToSRGB
1329     Вызывает TextureBuilder.Copy(DerivedTex.Image, bConvertToSRGB)
1330     Вызывает TextureBuilder.Commit(false)
1332     Записывает в DerivedTex.Texture значение TextureBuilder.GetTexture2D()
1333     Если (ensure(DerivedTex.Texture))
1335       Вызывает AllDerivedTextures.Add(DerivedTex.Texture)
1337       Вызывает FTexture2DBuilder::CopyPlatformDataToSourceData(DerivedTex.Texture, FTexture2DBuilder::ETextureType::Color)
1340       Объявляет — bool bWriteOK = WriteDerivedTexture(SourceTex.Texture, DerivedTex.Texture, bCreatingNewStaticMeshAsset);
1341       Вызывает ensure(bWriteOK)
1343       Вызывает WrittenSourceToDerived.Add(SourceTex.Texture, DerivedTex.Texture)
1351 Если (bAnyMaterialUsedGeneratedNormalMap)
1353   Объявляет — FTexture2DBuilder NormapMapBuilder;
1354   Вызывает NormapMapBuilder.Initialize(FTexture2DBuilder::ETextureType::NormalMap, DerivedNormalMapImage.Image.GetDimensions())
1355   Вызывает NormapMapBuilder.Copy(DerivedNormalMapImage.Image, false)
1356   Вызывает NormapMapBuilder.Commit(false)
1358   Записывает в DerivedNormalMapTex значение NormapMapBuilder.GetTexture2D()
1359   Если (ensure(DerivedNormalMapTex))
1361     Вызывает FTexture2DBuilder::CopyPlatformDataToSourceData(DerivedNormalMapTex, FTexture2DBuilder::ETextureType::NormalMap)
1364     Объявляет — bool bWriteOK = WriteDerivedTexture(DerivedNormalMapTex, DerivedAssetNameNoSuffix + TEXT("_NormalMap"), bCreatingNewStaticMeshAsset);
1365     Вызывает ensure(bWriteOK)
1371 Если (CurrentSettings_Texture.bCombineTextures && bAnyMaterialUsedMultiTexture)
1373   Объявляет — bool bConvertToSRGB = true;
1375   Объявляет — FTexture2DBuilder MultiTextureBuilder;
1376   Вызывает MultiTextureBuilder.Initialize(FTexture2DBuilder::ETextureType::Color, DerivedMultiTextureBakeImage.Image.GetDimensions())
1377   Записывает в MultiTextureBuilder.GetTexture2D()->SRGB значение bConvertToSRGB
1378   Вызывает MultiTextureBuilder.Copy(DerivedMultiTextureBakeImage.Image, bConvertToSRGB)
1379   Вызывает MultiTextureBuilder.Commit(false)
1381   Записывает в DerivedMultiTextureBakeResult значение MultiTextureBuilder.GetTexture2D()
1382   Если (ensure(DerivedMultiTextureBakeResult))
1384     Вызывает FTexture2DBuilder::CopyPlatformDataToSourceData(DerivedMultiTextureBakeResult, FTexture2DBuilder::ETextureType::Color)
1387     Объявляет — bool bWriteOK = WriteDerivedTexture(DerivedMultiTextureBakeResult, DerivedAssetNameNoSuffix + TEXT("_MultiTexture"), bCreatingNewStaticMeshAsset);
1388     Вызывает ensure(bWriteOK)
```

<a id="sym-174660"></a>

## UGenerateStaticMeshLODProcess::WriteDerivedTexture

Plugins/Editor/MeshLODToolset/Source/MeshLODToolset/Private/Graphs/GenerateStaticMeshLODProcess.cpp, строка 1396 · function

```
bool UGenerateStaticMeshLODProcess::WriteDerivedTexture(UTexture2D * SourceTexture,UTexture2D * DerivedTexture,bool bCreatingNewStaticMeshAsset)
```

AST · строки 1396–1403

```
1398 Объявляет — IAssetTools& AssetTools = FModuleManager::Get().LoadModuleChecked<FAssetToolsModule>("AssetTools").Get();
1400 Объявляет — FString SourceTexPath = UEditorAssetLibrary::GetPathNameForLoadedAsset(SourceTexture);
1401 Объявляет — FString TexName = FPaths::GetBaseFilename(SourceTexPath, true);
1402 Возвращает WriteDerivedTexture(DerivedTexture, TexName, bCreatingNewStaticMeshAsset)
```

<a id="sym-174661"></a>

## UGenerateStaticMeshLODProcess::WriteDerivedTexture

Plugins/Editor/MeshLODToolset/Source/MeshLODToolset/Private/Graphs/GenerateStaticMeshLODProcess.cpp, строка 1407 · function

```
bool UGenerateStaticMeshLODProcess::WriteDerivedTexture(UTexture2D * DerivedTexture,FString BaseTexName,bool bCreatingNewStaticMeshAsset)
```

AST · строки 1407–1464

```
1409 Объявляет — IAssetTools& AssetTools = FModuleManager::Get().LoadModuleChecked<FAssetToolsModule>("AssetTools").Get();
1411 Объявляет — FString NewTexName = FString::Printf(TEXT("%s%s"), *BaseTexName, *DerivedSuffix);
1412 Объявляет — FString NewAssetPath = FPaths::Combine(DerivedAssetFolder, NewTexName);
1414 Объявляет — bool bNewAssetExistsInMemory = IsSourceAsset(NewAssetPath);
1416 Если (bCreatingNewStaticMeshAsset || bNewAssetExistsInMemory)
1419   Объявляет — bool bNewAssetExists = UEditorAssetLibrary::DoesAssetExist(NewAssetPath);
1420   Цикл с условием — while (bNewAssetExists)
1422     Вызывает GenerateStaticMeshLODProcessHelpers::AppendOrIncrementSuffix(NewTexName)
1423     Записывает в NewAssetPath значение FPaths::Combine(DerivedAssetFolder, NewTexName)
1424     Записывает в bNewAssetExists значение UEditorAssetLibrary::DoesAssetExist(NewAssetPath)
1427 Иначе
1430   Объявляет — bool bNewAssetExists = UEditorAssetLibrary::DoesAssetExist(NewAssetPath);
1431   Если (bNewAssetExists)
1433     Объявляет — bool bDeleteOK = UEditorAssetLibrary::DeleteAsset(NewAssetPath);
1434     Вызывает ensure(bDeleteOK)
1439 Объявляет — FString UniquePackageName, UniqueAssetName;
1440 Вызывает AssetTools.CreateUniqueAssetName(NewAssetPath, TEXT(""), UniquePackageName, UniqueAssetName)
1441 Объявляет — UPackage* AssetPackage = CreatePackage(*UniquePackageName);
1442 Вызывает check(AssetPackage)
1445 Вызывает DerivedTexture->Rename(*UniqueAssetName, AssetPackage, REN_None)
1447 Вызывает DerivedTexture->ClearFlags(RF_Transient)
1448 Вызывает DerivedTexture->SetFlags(RF_Public | RF_Standalone | RF_Transactional)
1450 Вызывает DerivedTexture->Modify()
1453 Вызывает DerivedTexture->GetPackage()->GetMetaData().SetValue(DerivedTexture, TEXT("StaticMeshLOD.IsBakedTexture"), TEXT("true"))
1454 Вызывает DerivedTexture->GetPackage()->GetMetaData().SetValue(DerivedTexture, TEXT("StaticMeshLOD.SourceAssetPath"), *GetSourceAssetPath())
1455 Вызывает DerivedTexture->GetPackage()->GetMetaData().SetValue(DerivedTexture, TEXT("StaticMeshLOD.GenerationGUID"), *DerivedAssetGUIDKey)
1457 Вызывает DerivedTexture->UpdateResource()
1458 Вызывает DerivedTexture->PostEditChange()
1459 Вызывает DerivedTexture->MarkPackageDirty()
1461 Вызывает FAssetRegistryModule::AssetCreated(DerivedTexture)
1463 Возвращает true
```

<a id="sym-174662"></a>

## UGenerateStaticMeshLODProcess::WriteDerivedMaterials

Plugins/Editor/MeshLODToolset/Source/MeshLODToolset/Private/Graphs/GenerateStaticMeshLODProcess.cpp, строка 1467 · function

```
void UGenerateStaticMeshLODProcess::WriteDerivedMaterials(bool bCreatingNewStaticMeshAsset)
```

AST · строки 1467–1571

```
1469 Объявляет — IAssetTools& AssetTools = FModuleManager::Get().LoadModuleChecked<FAssetToolsModule>("AssetTools").Get();
1471 Объявляет — int32 NumMaterials = SourceMaterials.Num();
1472 Вызывает check(DerivedMaterials.Num() == NumMaterials)
1473 Цикл — for (int32 mi = 0; mi < NumMaterials; ++mi)
1475   Объявляет — const FSourceMaterialInfo& SourceMaterialInfo = SourceMaterials[mi];
1476   Если (SourceMaterialInfo.bIsReusable || SourceMaterialInfo.bIsPreviouslyGeneratedMaterial || SourceMaterialInfo.Constraint == EMaterialBakingConstraint::UseExistingMaterial )
1480     Переходит к следующей итерации — continue;
1483   Объявляет — FDerivedMaterialInfo& DerivedMaterialInfo = DerivedMaterials[mi];
1485   Объявляет — UMaterialInterface* MaterialInterface = SourceMaterialInfo.SourceMaterial.MaterialInterface;
1486   Если (MaterialInterface == nullptr)
1488     Записывает в DerivedMaterialInfo.DerivedMaterial.MaterialInterface значение nullptr
1489     Переходит к следующей итерации — continue;
1491   Объявляет — bool bSourceIsMIC = (Cast<UMaterialInstanceConstant>(MaterialInterface) != nullptr);
1493   Объявляет — FString SourceMaterialPath = UEditorAssetLibrary::GetPathNameForLoadedAsset(MaterialInterface);
1494   Объявляет — FString MaterialName = FPaths::GetBaseFilename(SourceMaterialPath, true);
1495   Объявляет — FString NewMaterialName = FString::Printf(TEXT("%s%s"), *MaterialName, *DerivedSuffix);
1496   Объявляет — FString NewMaterialPath = FPaths::Combine(DerivedAssetFolder, NewMaterialName);
1497   Объявляет — bool bNewAssetExistsInMemory = IsSourceAsset(NewMaterialPath);
1499   Если (bCreatingNewStaticMeshAsset || bNewAssetExistsInMemory)
1502     Объявляет — bool bNewAssetExists = UEditorAssetLibrary::DoesAssetExist(NewMaterialPath);
1503     Цикл с условием — while (bNewAssetExists)
1505       Вызывает GenerateStaticMeshLODProcessHelpers::AppendOrIncrementSuffix(NewMaterialName)
1506       Записывает в NewMaterialPath значение FPaths::Combine(DerivedAssetFolder, NewMaterialName)
1507       Записывает в bNewAssetExists значение UEditorAssetLibrary::DoesAssetExist(NewMaterialPath)
1510   Иначе
1513     Объявляет — bool bNewAssetExists = UEditorAssetLibrary::DoesAssetExist(NewMaterialPath);
1514     Если (bNewAssetExists)
1516       Объявляет — bool bDeleteOK = UEditorAssetLibrary::DeleteAsset(NewMaterialPath);
1517       Вызывает ensure(bDeleteOK)
1524   Объявляет — UMaterialInstanceConstant* GeneratedMIC = nullptr;
1525   Если (bSourceIsMIC)
1527     Объявляет — UObject* DupeAsset = UEditorAssetLibrary::DuplicateAsset(SourceMaterialPath, NewMaterialPath);
1528     Записывает в GeneratedMIC значение Cast<UMaterialInstanceConstant>(DupeAsset)
1530   Иначе
1532     Объявляет — UMaterial* SourceMaterial = MaterialInterface->GetBaseMaterial();
1533     Если (ensure(SourceMaterial))
1535       Объявляет — UMaterialInstanceConstantFactoryNew* Factory = NewObject<UMaterialInstanceConstantFactoryNew>();
1536       Записывает в Factory->InitialParent значение SourceMaterial
1538       Объявляет — UObject* NewAsset = AssetTools.CreateAsset(NewMaterialName, FPackageName::GetLongPackagePath(NewMaterialPath), UMaterialInstanceConstant::StaticClass(), Factory);
1541       Записывает в GeneratedMIC значение Cast<UMaterialInstanceConstant>(NewAsset)
1545   Если (GeneratedMIC != nullptr)
1548     Вызывает GeneratedMIC->GetPackage()->GetMetaData().SetValue(GeneratedMIC, TEXT("StaticMeshLOD.IsGeneratedMaterial"), TEXT("true"))
1549     Вызывает GeneratedMIC->GetPackage()->GetMetaData().SetValue(GeneratedMIC, TEXT("StaticMeshLOD.SourceAssetPath"), *GetSourceAssetPath())
1550     Вызывает GeneratedMIC->GetPackage()->GetMetaData().SetValue(GeneratedMIC, TEXT("StaticMeshLOD.GenerationGUID"), *DerivedAssetGUIDKey)
1553     Вызывает UpdateMaterialTextureParameters(GeneratedMIC, DerivedMaterialInfo)
1557   Записывает в DerivedMaterialInfo.DerivedMaterial.MaterialInterface значение GeneratedMIC
1558   Записывает в DerivedMaterialInfo.DerivedMaterial.MaterialSlotName значение FName(FString::Printf(TEXT("GeneratedMat%d"), mi))
1559   Записывает в DerivedMaterialInfo.DerivedMaterial.ImportedMaterialSlotName значение DerivedMaterialInfo.DerivedMaterial.MaterialSlotName
1561   Если (GeneratedMIC != nullptr)
1563     Если (CurrentSettings_Texture.bCombineTextures && DerivedMultiTextureBakeResult && MultiTextureParameterName.Contains(mi))
1565       Объявляет — FMaterialParameterInfo ParamInfo(MultiTextureParameterName[mi]);
1566       Вызывает GeneratedMIC->SetTextureParameterValueEditorOnly(ParamInfo, DerivedMultiTextureBakeResult)
```

<a id="sym-174663"></a>

## UGenerateStaticMeshLODProcess::UpdateMaterialTextureParameters

Plugins/Editor/MeshLODToolset/Source/MeshLODToolset/Private/Graphs/GenerateStaticMeshLODProcess.cpp, строка 1575 · function

```
void UGenerateStaticMeshLODProcess::UpdateMaterialTextureParameters(UMaterialInstanceConstant * Material,FDerivedMaterialInfo & DerivedMaterialInfo)
```

AST · строки 1575–1610

```
1577 Вызывает Material->Modify()
1579 Объявляет — int32 NumTextures = DerivedMaterialInfo.DerivedTextures.Num();
1580 Цикл — for (int32 ti = 0; ti < NumTextures; ++ti)
1582   Объявляет — FTextureInfo& DerivedTex = DerivedMaterialInfo.DerivedTextures[ti];
1584   Если (DerivedTex.Constraint == ETextureBakingConstraint::UseExistingTexture)
1586     Объявляет — UTexture2D* SourceTexture = SourceMaterials[DerivedMaterialInfo.SourceMaterialIndex].SourceTextures[ti].Texture;
1587     Объявляет — FMaterialParameterInfo ParamInfo(DerivedTex.ParameterName);
1588     Вызывает Material->SetTextureParameterValueEditorOnly(ParamInfo, SourceTexture)
1590   Иначе
1590     Если (DerivedTex.bIsNormalMap)
1592       Если (ensure(DerivedNormalMapTex))
1594         Объявляет — FMaterialParameterInfo ParamInfo(DerivedTex.ParameterName);
1595         Вызывает Material->SetTextureParameterValueEditorOnly(ParamInfo, DerivedNormalMapTex)
1598     Иначе
1598       Если (DerivedTex.bShouldBakeTexture)
1600         Объявляет — UTexture2D* NewTexture = DerivedTex.Texture;
1601         Если (ensure(NewTexture))
1603           Объявляет — FMaterialParameterInfo ParamInfo(DerivedTex.ParameterName);
1604           Вызывает Material->SetTextureParameterValueEditorOnly(ParamInfo, NewTexture)
1609 Вызывает Material->PostEditChange()
```

<a id="sym-174664"></a>

## UGenerateStaticMeshLODProcess::WriteDerivedStaticMeshAsset

Plugins/Editor/MeshLODToolset/Source/MeshLODToolset/Private/Graphs/GenerateStaticMeshLODProcess.cpp, строка 1614 · function

```
void UGenerateStaticMeshLODProcess::WriteDerivedStaticMeshAsset()
```

AST · строки 1614–1701

```
1619 Объявляет — UStaticMesh* GeneratedStaticMesh = nullptr;
1620 Если (UEditorAssetLibrary::DoesAssetExist(DerivedAssetPath))
1622   Объявляет — UObject* LoadedAsset = UEditorAssetLibrary::LoadAsset(DerivedAssetPath);
1623   Записывает в GeneratedStaticMesh значение Cast<UStaticMesh>(LoadedAsset)
1625 Иначе
1627   Объявляет — UObject* DupeAsset = UEditorAssetLibrary::DuplicateAsset(SourceAssetPath, DerivedAssetPath);
1628   Записывает в GeneratedStaticMesh значение Cast<UStaticMesh>(DupeAsset)
1634 Если (!ensure(GeneratedStaticMesh))
1636   Завершает вызов без значения
1640 Вызывает GeneratedStaticMesh->SetFlags(RF_Transactional)
1641 Вызывает GeneratedStaticMesh->Modify()
1644 Вызывает GeneratedStaticMesh->SetNumSourceModels(1)
1645 Объявляет — FMeshDescription* MeshDescription = GeneratedStaticMesh->GetMeshDescription(0);
1646 Объявляет — FConversionToMeshDescriptionOptions ConversionOptions;
1647 Объявляет — FDynamicMeshToMeshDescription Converter(ConversionOptions);
1648 Вызывает Converter.Convert(&DerivedLODMesh, *MeshDescription)
1649 Вызывает GeneratedStaticMesh->CommitMeshDescription(0)
1652 Объявляет — TArray<FStaticMaterial> NewMaterials;
1653 Объявляет — int32 NumMaterials = SourceMaterials.Num();
1654 Цикл — for (int32 mi = 0; mi < NumMaterials; ++mi)
1656   Если (!SourceMaterials[mi].bIsPreviouslyGeneratedMaterial)
1658     Если (SourceMaterials[mi].bIsReusable || SourceMaterials[mi].Constraint == EMaterialBakingConstraint::UseExistingMaterial )
1660       Вызывает NewMaterials.Add(SourceMaterials[mi].SourceMaterial)
1662     Иначе
1664       Вызывает NewMaterials.Add(DerivedMaterials[mi].DerivedMaterial)
1670 Вызывает GeneratedStaticMesh->SetStaticMaterials(NewMaterials)
1673 Объявляет — FPhysicsDataCollection NewCollisionGeo;
1674 Записывает в NewCollisionGeo.Geometry значение DerivedCollision
1675 Вызывает NewCollisionGeo.CopyGeometryToAggregate()
1678 Объявляет — UBodySetup* BodySetup = GeneratedStaticMesh->GetBodySetup();
1680 Вызывает BodySetup->Modify()
1682 Вызывает BodySetup->InvalidatePhysicsData()
1683 Вызывает BodySetup->RemoveSimpleCollision()
1684 Записывает в BodySetup->AggGeom значение NewCollisionGeo.AggGeom
1686 Записывает в BodySetup->CollisionTraceFlag значение ECollisionTraceFlag::CTF_UseDefault
1688 Вызывает BodySetup->InvalidatePhysicsData()
1689 Вызывает BodySetup->CreatePhysicsMeshes()
1693 Вызывает GeneratedStaticMesh->RecreateNavCollision()
1695 Вызывает GeneratedStaticMesh->GetPackage()->GetMetaData().SetValue(GeneratedStaticMesh, TEXT("StaticMeshLOD.IsGeneratedMesh"), TEXT("true"))
1696 Вызывает GeneratedStaticMesh->GetPackage()->GetMetaData().SetValue(GeneratedStaticMesh, TEXT("StaticMeshLOD.SourceAssetPath"), *GetSourceAssetPath())
1697 Вызывает GeneratedStaticMesh->GetPackage()->GetMetaData().SetValue(GeneratedStaticMesh, TEXT("StaticMeshLOD.GenerationGUID"), *DerivedAssetGUIDKey)
1700 Вызывает GeneratedStaticMesh->PostEditChange()
```

<a id="sym-174665"></a>

## UGenerateStaticMeshLODProcess::UpdateSourceStaticMeshAsset

Plugins/Editor/MeshLODToolset/Source/MeshLODToolset/Private/Graphs/GenerateStaticMeshLODProcess.cpp, строка 1705 · function

```
void UGenerateStaticMeshLODProcess::UpdateSourceStaticMeshAsset(bool bSetNewHDSourceAsset)
```

AST · строки 1705–1896

```
1707 Вызывает GEditor->BeginTransaction(LOCTEXT("UpdateExistingAssetMessage", "Added Generated LOD"))
1710 Вызывает SourceStaticMesh->SetFlags(RF_Transactional)
1711 Вызывает SourceStaticMesh->Modify()
1713 Объявляет — FStaticMeshSourceModel& SrcModel = SourceStaticMesh->GetSourceModel(0);
1714 Вызывает SourceStaticMesh->ModifyMeshDescription(0)
1717 Если (bSetNewHDSourceAsset && bUsingHiResSource == false)
1719   Вызывает SourceStaticMesh->ModifyHiResMeshDescription()
1721   Объявляет — FMeshDescription* NewSourceMD = SourceStaticMesh->CreateHiResMeshDescription();
1722   Записывает в *NewSourceMD значение *SourceMeshDescription
1724   Объявляет — FStaticMeshSourceModel& HiResSrcModel = SourceStaticMesh->GetHiResSourceModel();
1726   Записывает в HiResSrcModel.BuildSettings значение SrcModel.BuildSettings
1728   Записывает в HiResSrcModel.BuildSettings.bRecomputeNormals значение false
1729   Записывает в HiResSrcModel.BuildSettings.bRecomputeTangents значение false
1732   Вызывает SourceStaticMesh->CommitHiResMeshDescription()
1747 Объявляет — int32 NumMaterials = SourceMaterials.Num();
1748 Объявляет — TArray<int32> DerivedMatSlotIndexMap;
1749 Вызывает DerivedMatSlotIndexMap.SetNum(NumMaterials)
1750 Объявляет — TArray<int32> DerivedMaterialsToAdd;
1751 Объявляет — int32 NewMaterialCount = 0;
1752 Цикл — for (int32 mi = 0; mi < NumMaterials; ++mi)
1754   Если (SourceMaterials[mi].bIsPreviouslyGeneratedMaterial)
1756     Записывает в DerivedMatSlotIndexMap[mi] значение -2
1758   Иначе
1758     Если (SourceMaterials[mi].bIsReusable || SourceMaterials[mi].Constraint == EMaterialBakingConstraint::UseExistingMaterial)
1761       Записывает в DerivedMatSlotIndexMap[mi] значение mi
1763     Иначе
1765       Записывает в DerivedMatSlotIndexMap[mi] значение -1
1766       Вызывает DerivedMaterialsToAdd.Add(mi)
1767       Операция — NewMaterialCount++
1770 Объявляет — int32 CurRemainingDerivedIdx = 0;
1775 Объявляет — TArray<FStaticMaterial> NewMaterialSet;
1776 Объявляет — TArray<int32> DerivedMaterialSlotIndices;
1777 Цикл — for (int32 k = 0; k < SourceMaterials.Num(); ++k)
1779   Если (SourceMaterials[k].bIsPreviouslyGeneratedMaterial == false)
1781     Вызывает NewMaterialSet.Add(SourceMaterials[k].SourceMaterial)
1783   Иначе
1783     Если (CurRemainingDerivedIdx < DerivedMaterialsToAdd.Num() )
1785       Объявляет — int32 DerivedIdx = DerivedMaterialsToAdd[CurRemainingDerivedIdx];
1786       Операция — CurRemainingDerivedIdx++
1787       Записывает в DerivedMatSlotIndexMap[DerivedIdx] значение NewMaterialSet.Num()
1788       Вызывает DerivedMaterialSlotIndices.Add(DerivedMatSlotIndexMap[DerivedIdx])
1789       Вызывает NewMaterialSet.Add(DerivedMaterials[DerivedIdx].DerivedMaterial)
1791     Иначе
1794       Вызывает ensure(false)
1795       Вызывает NewMaterialSet.Add(FStaticMaterial())
1800 Цикл с условием — while (CurRemainingDerivedIdx < DerivedMaterialsToAdd.Num())
1802   Объявляет — int32 DerivedIdx = DerivedMaterialsToAdd[CurRemainingDerivedIdx];
1803   Операция — CurRemainingDerivedIdx++
1804   Записывает в DerivedMatSlotIndexMap[DerivedIdx] значение NewMaterialSet.Num()
1805   Вызывает DerivedMaterialSlotIndices.Add(DerivedMatSlotIndexMap[DerivedIdx])
1806   Вызывает NewMaterialSet.Add(DerivedMaterials[DerivedIdx].DerivedMaterial)
1810 Вызывает DerivedLODMesh.Attributes()->EnableMaterialID()
1811 Объявляет — FDynamicMeshMaterialAttribute* MaterialIDs = DerivedLODMesh.Attributes()->GetMaterialID();
1812 Перебор — for (int32 tid : DerivedLODMesh.TriangleIndicesItr())
1814   Объявляет — int32 CurMaterialID = MaterialIDs->GetValue(tid);
1815   Объявляет — int32 NewMaterialID = DerivedMatSlotIndexMap[CurMaterialID];
1816   Если (ensure(NewMaterialID >= 0))
1818     Вызывает MaterialIDs->SetValue(tid, NewMaterialID)
1823 Вызывает SourceStaticMesh->SetStaticMaterials(NewMaterialSet)
1826 Вызывает SourceStaticMesh->SetNumSourceModels(1)
1827 Объявляет — FMeshDescription* MeshDescription = SourceStaticMesh->GetMeshDescription(0);
1828 Если (MeshDescription == nullptr)
1830   Записывает в MeshDescription значение SourceStaticMesh->CreateMeshDescription(0)
1832 Объявляет — FConversionToMeshDescriptionOptions ConversionOptions;
1833 Объявляет — FDynamicMeshToMeshDescription Converter(ConversionOptions);
1834 Вызывает Converter.Convert(&DerivedLODMesh, *MeshDescription)
1837 Вызывает Converter.UpdateTangents(&DerivedLODMesh, *MeshDescription, &DerivedLODMeshTangents)
1842 Объявляет — FStaticMeshAttributes Attributes(*MeshDescription);
1843 Объявляет — TPolygonGroupAttributesRef<FName> PolygonGroupImportedMaterialSlotNames = Attributes.GetPolygonGroupMaterialSlotNames();
1844 Перебор — for (int32 SlotIdx : DerivedMaterialSlotIndices)
1848   Если (SlotIdx < PolygonGroupImportedMaterialSlotNames.GetNumElements())
1850     Вызывает PolygonGroupImportedMaterialSlotNames.Set(SlotIdx, NewMaterialSet[SlotIdx].ImportedMaterialSlotName)
1855 Записывает в SrcModel.BuildSettings.bRecomputeNormals значение false
1856 Записывает в SrcModel.BuildSettings.bRecomputeTangents значение false
1859 Записывает в SrcModel.ReductionSettings.MaxDeviation значение 0.0f
1860 Записывает в SrcModel.ReductionSettings.PercentTriangles значение 1.0f
1861 Записывает в SrcModel.ReductionSettings.PercentVertices значение 1.0f
1864 Вызывает SourceStaticMesh->CommitMeshDescription(0)
1867 Объявляет — FPhysicsDataCollection NewCollisionGeo;
1868 Записывает в NewCollisionGeo.Geometry значение DerivedCollision
1869 Вызывает NewCollisionGeo.CopyGeometryToAggregate()
1872 Объявляет — UBodySetup* BodySetup = SourceStaticMesh->GetBodySetup();
1874 Вызывает BodySetup->Modify()
1876 Вызывает BodySetup->InvalidatePhysicsData()
1877 Вызывает BodySetup->RemoveSimpleCollision()
1878 Записывает в BodySetup->AggGeom значение NewCollisionGeo.AggGeom
1880 Записывает в BodySetup->CollisionTraceFlag значение ECollisionTraceFlag::CTF_UseDefault
1882 Вызывает BodySetup->InvalidatePhysicsData()
1883 Вызывает BodySetup->CreatePhysicsMeshes()
1887 Вызывает SourceStaticMesh->RecreateNavCollision()
1890 Вызывает SourceStaticMesh->GetPackage()->GetMetaData().SetValue(SourceStaticMesh, TEXT("StaticMeshLOD.GenerationGUID"), *DerivedAssetGUIDKey)
1892 Вызывает GEditor->EndTransaction()
1895 Вызывает SourceStaticMesh->PostEditChange()
```

<a id="sym-174666"></a>

## DEFINE_LOG_CATEGORY

Plugins/Editor/MeshLODToolset/Source/MeshLODToolset/Private/MeshLODToolsetModule.cpp, строка 13 · prototype

```
DEFINE_LOG_CATEGORY(LogMeshLODToolset)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-174667"></a>

## FMeshLODToolsetModule::StartupModule

Plugins/Editor/MeshLODToolset/Source/MeshLODToolset/Private/MeshLODToolsetModule.cpp, строка 16 · function

```
void FMeshLODToolsetModule::StartupModule()
```

AST · строки 16–19

```
18 Вызывает FCoreDelegates::GetOnPostEngineInit().AddRaw(this, &FMeshLODToolsetModule::OnPostEngineInit)
```

<a id="sym-174668"></a>

## FMeshLODToolsetModule::ShutdownModule

Plugins/Editor/MeshLODToolset/Source/MeshLODToolset/Private/MeshLODToolsetModule.cpp, строка 23 · function

```
void FMeshLODToolsetModule::ShutdownModule()
```

AST · строки 23–34

```
26 Объявляет — FPropertyEditorModule* PropertyEditorModule = FModuleManager::GetModulePtr<FPropertyEditorModule>("PropertyEditor");
27 Если (PropertyEditorModule)
29   Перебор — for (FName ClassName : ClassesToUnregisterOnShutdown)
31     Вызывает PropertyEditorModule->UnregisterCustomClassLayout(ClassName)
```

<a id="sym-174669"></a>

## FMeshLODToolsetModule::OnPostEngineInit

Plugins/Editor/MeshLODToolset/Source/MeshLODToolset/Private/MeshLODToolsetModule.cpp, строка 36 · function

```
void FMeshLODToolsetModule::OnPostEngineInit()
```

AST · строки 36–44

```
38 Вызывает ClassesToUnregisterOnShutdown.Reset()
40 Объявляет — FPropertyEditorModule& PropertyModule = FModuleManager::LoadModuleChecked<FPropertyEditorModule>("PropertyEditor");
42 Вызывает PropertyModule.RegisterCustomClassLayout("GenerateStaticMeshLODAssetToolProperties", FOnGetDetailCustomizationInstance::CreateStatic(&FAutoLODToolDetails::MakeInstance))
43 Вызывает ClassesToUnregisterOnShutdown.Add(UGenerateStaticMeshLODAssetToolProperties::StaticClass()->GetFName())
```

<a id="sym-174670"></a>

## FAutoLODToolDetails::MakeInstance

Plugins/Editor/MeshLODToolset/Source/MeshLODToolset/Private/Tools/DetailsCustomizations/AutoLODToolCustomizations.cpp, строка 12 · function

```
TSharedRef<IDetailCustomization> FAutoLODToolDetails::MakeInstance()
```

Возвращает результат MakeShareable с аргументами new FAutoLODToolDetails. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 12–15

```
14 Возвращает MakeShareable(new FAutoLODToolDetails)
```

<a id="sym-174671"></a>

## FAutoLODToolDetails::CustomizeDetails

Plugins/Editor/MeshLODToolset/Source/MeshLODToolset/Private/Tools/DetailsCustomizations/AutoLODToolCustomizations.cpp, строка 17 · function

```
void FAutoLODToolDetails::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 17–77

```
19 Объявляет — TSharedRef<IPropertyHandle> PreprocessingGroupSettings = DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UGenerateStaticMeshLODAssetToolProperties, Preprocessing), UGenerateStaticMeshLODAssetToolProperties::StaticClass());
26 Вызывает DetailBuilder.HideProperty(PreprocessingGroupSettings)
29 Объявляет — IDetailCategoryBuilder& ConfigCategory = DetailBuilder.EditCategory("Generator Configuration");
31 Объявляет — IDetailGroup& DetailGroup = ConfigCategory.AddGroup("Preprocessing", LOCTEXT("Preprocessing", "Preprocessing"));
33 Объявляет — TSharedPtr<IPropertyHandle> FilterGroupLayerHandle = PreprocessingGroupSettings->GetChildHandle(FName("FilterGroupLayer"));
34 Вызывает check(FilterGroupLayerHandle)
36 Операция — DetailGroup.AddWidgetRow() .NameContent() [ FilterGroupLayerHandle->CreatePropertyNameWidget(LOCTEXT("DetailFilterGroupLayerName", "Detail Filter Group Layer")) ] .ValueContent() .VAlign(VAlign_Center) [ SNew(SEditableTextBox) .Text(FText()) .HintText(LOCTEXT("DetailFilterGroupLayerValueHintText", "(e.g. PreFilterGroups)")) .OnTextCommitted_Lambda([FilterGroupLayerHandle](const FText& Val, ETextCommit::Type TextCommitType) { FilterGroupLayerHandle->SetValue(Val.ToString()); }) ]
53 Объявляет — TSharedPtr<IPropertyHandle> ThickenWeightMapNameHandle = PreprocessingGroupSettings->GetChildHandle(FName("ThickenWeightMapName"));
54 Вызывает check(ThickenWeightMapNameHandle)
56 Операция — DetailGroup.AddWidgetRow() .NameContent() [ ThickenWeightMapNameHandle->CreatePropertyNameWidget(LOCTEXT("ThickenWeightMapName", "Thicken Weight Map")) ] .ValueContent() .VAlign(VAlign_Center) [ SNew(SEditableTextBox) .Text(FText()) .HintText(LOCTEXT("ThickenWeightMapNameValueHintText", "(e.g. ThickenMap)")) .OnTextCommitted_Lambda([ThickenWeightMapNameHandle](const FText& Val, ETextCommit::Type TextCommitType) { ThickenWeightMapNameHandle->SetValue(Val.ToString()); }) ]
73 Объявляет — TSharedPtr<IPropertyHandle> ThickenAmountHandle = PreprocessingGroupSettings->GetChildHandle(FName("ThickenAmount"));
74 Вызывает check(ThickenAmountHandle)
76 Вызывает DetailGroup.AddPropertyRow(ThickenAmountHandle.ToSharedRef())
```

<a id="sym-174672"></a>

## FAutoLODToolDetails::CustomizeDetails::__anon1c6fc8940102

Plugins/Editor/MeshLODToolset/Source/MeshLODToolset/Private/Tools/DetailsCustomizations/AutoLODToolCustomizations.cpp, строка 48 · function

```
FAutoLODToolDetails::CustomizeDetails::__anon1c6fc8940102(const FText& Val, ETextCommit::Type TextCommitType)
```

Лямбда AST · строки 48–50

```
47 Захват лямбды — [FilterGroupLayerHandle]
49 Вызывает FilterGroupLayerHandle->SetValue(Val.ToString())
```

<a id="sym-174673"></a>

## FAutoLODToolDetails::CustomizeDetails::__anon1c6fc8940202

Plugins/Editor/MeshLODToolset/Source/MeshLODToolset/Private/Tools/DetailsCustomizations/AutoLODToolCustomizations.cpp, строка 68 · function

```
FAutoLODToolDetails::CustomizeDetails::__anon1c6fc8940202(const FText& Val, ETextCommit::Type TextCommitType)
```

Лямбда AST · строки 68–70

```
67 Захват лямбды — [ThickenWeightMapNameHandle]
69 Вызывает ThickenWeightMapNameHandle->SetValue(Val.ToString())
```

<a id="sym-174674"></a>

## GenerateStaticMeshLODAssetLocals::FGenerateStaticMeshLODAssetOperatorOp::AddReferencedObjects

Plugins/Editor/MeshLODToolset/Source/MeshLODToolset/Private/Tools/GenerateStaticMeshLODAssetTool.cpp, строка 80 · function

```
void GenerateStaticMeshLODAssetLocals::FGenerateStaticMeshLODAssetOperatorOp::AddReferencedObjects(FReferenceCollector & Collector)
```

Передаёт управление Collector.AddReferencedObject с аргументами GenerateProcess. Сам вызов записан как отдельная инструкция.

AST · строки 80–83

```
82 Вызывает Collector.AddReferencedObject(GenerateProcess)
```

<a id="sym-174675"></a>

## GenerateStaticMeshLODAssetLocals::FGenerateStaticMeshLODAssetOperatorOp::GetReferencerName

Plugins/Editor/MeshLODToolset/Source/MeshLODToolset/Private/Tools/GenerateStaticMeshLODAssetTool.cpp, строка 84 · function

```
FString GenerateStaticMeshLODAssetLocals::FGenerateStaticMeshLODAssetOperatorOp::GetReferencerName() const
```

Возвращает результат TEXT с аргументами "GenerateStaticMeshLODAssetLocals::FGenerateStaticMeshLODAssetOperatorOp". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 84–87

```
86 Возвращает TEXT("GenerateStaticMeshLODAssetLocals::FGenerateStaticMeshLODAssetOperatorOp")
```

<a id="sym-174676"></a>

## GenerateStaticMeshLODAssetLocals::FGenerateStaticMeshLODAssetOperatorOp::CalculateResult

Plugins/Editor/MeshLODToolset/Source/MeshLODToolset/Private/Tools/GenerateStaticMeshLODAssetTool.cpp, строка 89 · function

```
void GenerateStaticMeshLODAssetLocals::FGenerateStaticMeshLODAssetOperatorOp::CalculateResult(FProgressCancel * Progress)
```

AST · строки 89–140

```
91 Объявляет — auto DoCompute = [this](FProgressCancel* Progress) // bracket this computation with lock/unlock { if (Progress && Progress->Cancelled()) { return; } GenerateProcess->UpdatePreprocessSettings(GeneratorSettings_Preprocess); GenerateProcess->UpdateSettings(GeneratorSettings_MeshGeneration); GenerateProcess->UpdateSimplifySettings(GeneratorSettings_Simplify); GenerateProcess->UpdateNormalsSettings(GeneratorSettings_Normals); GenerateProcess->UpdateTextureSettings(GeneratorSettings_Texture); GenerateProcess->UpdateUVSettings(GeneratorSettings_UV); GenerateProcess->UpdateCollisionSettings(GeneratorSettings_Collision); for (TPair<UMaterialInterface*, UGenerateStaticMeshLODProcess::EMaterialBakingConstraint> MatConstraint : MaterialConstraints) { GenerateProcess->UpdateSourceBakeMaterialConstraint(MatConstraint.Key, MatConstraint.Value); } for (TPair<UTexture2D*, UGenerateStaticMeshLODProcess::ETextureBakingConstraint> TexConstraint : TextureConstraints) { GenerateProcess->UpdateSourceBakeTextureConstraint(TexConstraint.Key, TexConstraint.Value); } if (Progress && Progress->Cancelled()) { return; } GenerateProcess->ComputeDerivedSourceData(Progress); if (Progress && Progress->Cancelled()) { return; } *ResultMesh = GenerateProcess->GetDerivedLOD0Mesh(); ResultTangents = GenerateProcess->GetDerivedLOD0MeshTangents(); ResultCollision = GenerateProcess->GetDerivedCollision(); if (ResultMesh->HasAttributes() && ResultTangents.GetTangents().Num() > 0 && ResultTangents.GetBitangents().Num() > 0) { ResultMesh->Attributes()->SetNumNormalLayers(3); ensure(ResultTangents.CopyToOverlays(*ResultMesh)); } };
137 Вызывает GenerateProcess->GraphEvalCriticalSection.Lock()
138 Вызывает DoCompute(Progress)
139 Вызывает GenerateProcess->GraphEvalCriticalSection.Unlock()
```

<a id="sym-174677"></a>

## GenerateStaticMeshLODAssetLocals::FGenerateStaticMeshLODAssetOperatorOp::CalculateResult::__anonee4cf6ce0102

Plugins/Editor/MeshLODToolset/Source/MeshLODToolset/Private/Tools/GenerateStaticMeshLODAssetTool.cpp, строка 92 · function

```
GenerateStaticMeshLODAssetLocals::FGenerateStaticMeshLODAssetOperatorOp::CalculateResult::__anonee4cf6ce0102(FProgressCancel* Progress)
```

Лямбда AST · строки 92–135

```
91 Захват лямбды — [this]
93 Если (Progress && Progress->Cancelled())
95   Завершает вызов без значения
98 Вызывает GenerateProcess->UpdatePreprocessSettings(GeneratorSettings_Preprocess)
99 Вызывает GenerateProcess->UpdateSettings(GeneratorSettings_MeshGeneration)
100 Вызывает GenerateProcess->UpdateSimplifySettings(GeneratorSettings_Simplify)
101 Вызывает GenerateProcess->UpdateNormalsSettings(GeneratorSettings_Normals)
102 Вызывает GenerateProcess->UpdateTextureSettings(GeneratorSettings_Texture)
103 Вызывает GenerateProcess->UpdateUVSettings(GeneratorSettings_UV)
104 Вызывает GenerateProcess->UpdateCollisionSettings(GeneratorSettings_Collision)
105 Перебор — for (TPair<UMaterialInterface*, UGenerateStaticMeshLODProcess::EMaterialBakingConstraint> MatConstraint : MaterialConstraints)
107   Вызывает GenerateProcess->UpdateSourceBakeMaterialConstraint(MatConstraint.Key, MatConstraint.Value)
109 Перебор — for (TPair<UTexture2D*, UGenerateStaticMeshLODProcess::ETextureBakingConstraint> TexConstraint : TextureConstraints)
111   Вызывает GenerateProcess->UpdateSourceBakeTextureConstraint(TexConstraint.Key, TexConstraint.Value)
114 Если (Progress && Progress->Cancelled())
116   Завершает вызов без значения
119 Вызывает GenerateProcess->ComputeDerivedSourceData(Progress)
121 Если (Progress && Progress->Cancelled())
123   Завершает вызов без значения
126 Записывает в *ResultMesh значение GenerateProcess->GetDerivedLOD0Mesh()
127 Записывает в ResultTangents значение GenerateProcess->GetDerivedLOD0MeshTangents()
128 Записывает в ResultCollision значение GenerateProcess->GetDerivedCollision()
130 Если (ResultMesh->HasAttributes() && ResultTangents.GetTangents().Num() > 0 && ResultTangents.GetBitangents().Num() > 0)
132   Вызывает ResultMesh->Attributes()->SetNumNormalLayers(3)
133   Вызывает ensure(ResultTangents.CopyToOverlays(*ResultMesh))
```

<a id="sym-174678"></a>

## GenerateStaticMeshLODAssetLocals::FGenerateStaticMeshLODAssetOperatorFactory::FGenerateStaticMeshLODAssetOperatorFactory

Plugins/Editor/MeshLODToolset/Source/MeshLODToolset/Private/Tools/GenerateStaticMeshLODAssetTool.cpp, строка 148 · function

```
GenerateStaticMeshLODAssetLocals::FGenerateStaticMeshLODAssetOperatorFactory::FGenerateStaticMeshLODAssetOperatorFactory(UGenerateStaticMeshLODAssetTool * AutoLODTool,FTransformSRT3d ResultTransform)
```

AST · строки 148–151

```
148 Инициализирует — : AutoLODTool(AutoLODTool), ResultTransform(ResultTransform)
151 Пустое тело функции.
```

<a id="sym-174679"></a>

## GenerateStaticMeshLODAssetLocals::FGenerateStaticMeshLODAssetOperatorFactory::MakeNewOperator

Plugins/Editor/MeshLODToolset/Source/MeshLODToolset/Private/Tools/GenerateStaticMeshLODAssetTool.cpp, строка 154 · function

```
TUniquePtr<FDynamicMeshOperator> GenerateStaticMeshLODAssetLocals::FGenerateStaticMeshLODAssetOperatorFactory::MakeNewOperator()
```

AST · строки 154–183

```
156 Вызывает check(AutoLODTool)
157 Объявляет — TUniquePtr<FGenerateStaticMeshLODAssetOperatorOp> Op = MakeUnique<FGenerateStaticMeshLODAssetOperatorOp>();
158 Записывает в Op->GenerateProcess значение AutoLODTool->GenerateProcess
159 Записывает в Op->GeneratorSettings_Preprocess значение AutoLODTool->BasicProperties->Preprocessing
160 Записывает в Op->GeneratorSettings_MeshGeneration значение AutoLODTool->BasicProperties->MeshGeneration
161 Записывает в Op->GeneratorSettings_Simplify значение AutoLODTool->BasicProperties->Simplification
162 Записывает в Op->GeneratorSettings_Normals значение AutoLODTool->BasicProperties->Normals
163 Записывает в Op->GeneratorSettings_Texture значение AutoLODTool->BasicProperties->TextureBaking
164 Записывает в Op->GeneratorSettings_UV значение AutoLODTool->BasicProperties->UVGeneration
165 Записывает в Op->GeneratorSettings_Collision.CollisionGroupLayerName значение AutoLODTool->BasicProperties->CollisionGroupLayerName
166 Записывает в Op->GeneratorSettings_Collision значение AutoLODTool->BasicProperties->SimpleCollision
168 Вызывает Op->MaterialConstraints.Reset()
169 Перебор — for (const FGenerateStaticMeshLOD_MaterialConfig& MatConfig : AutoLODTool->TextureProperties->Materials)
171   Вызывает Op->MaterialConstraints.Add( TPair<UMaterialInterface*, UGenerateStaticMeshLODProcess::EMaterialBakingConstraint>( MatConfig.Material, static_cast<UGenerateStaticMeshLODProcess::EMaterialBakingConstraint>(MatConfig.Constraint) ) )
174 Вызывает Op->TextureConstraints.Reset()
175 Перебор — for (const FGenerateStaticMeshLOD_TextureConfig& TexConfig : AutoLODTool->TextureProperties->Textures)
177   Вызывает Op->TextureConstraints.Add( TPair<UTexture2D*, UGenerateStaticMeshLODProcess::ETextureBakingConstraint>( TexConfig.Texture, static_cast<UGenerateStaticMeshLODProcess::ETextureBakingConstraint>(TexConfig.Constraint) ) )
181 Вызывает Op->SetResultTransform(ResultTransform)
182 Возвращает Op
```

<a id="sym-174680"></a>

## GenerateStaticMeshLODAssetLocals::DisplayCriticalWarningMessage

Plugins/Editor/MeshLODToolset/Source/MeshLODToolset/Private/Tools/GenerateStaticMeshLODAssetTool.cpp, строка 189 · function

```
void GenerateStaticMeshLODAssetLocals::DisplayCriticalWarningMessage(const FString & Message)
```

AST · строки 189–196

```
191 Объявляет — FNotificationInfo Info(FText::FromString(Message));
192 Записывает в Info.ExpireDuration значение 5.0f
193 Вызывает FSlateNotificationManager::Get().AddNotification(Info)
195 Вызывает UE_LOGF(LogTemp, Warning, "%ls", *Message)
```

<a id="sym-174681"></a>

## UGenerateStaticMeshLODAssetToolBuilder::GetTargetRequirements

Plugins/Editor/MeshLODToolset/Source/MeshLODToolset/Private/Tools/GenerateStaticMeshLODAssetTool.cpp, строка 205 · function

```
const FToolTargetTypeRequirements & UGenerateStaticMeshLODAssetToolBuilder::GetTargetRequirements() const
```

Границы Ctags · строки 205–212

```
207 Объявляет — static FToolTargetTypeRequirements TypeRequirements({ UPrimitiveComponentBackedTarget::StaticClass(), UStaticMeshBackedTarget::StaticClass() });
211 Возвращает TypeRequirements
```

<a id="sym-174682"></a>

## UGenerateStaticMeshLODAssetToolBuilder::CanBuildTool

Plugins/Editor/MeshLODToolset/Source/MeshLODToolset/Private/Tools/GenerateStaticMeshLODAssetTool.cpp, строка 214 · function

```
bool UGenerateStaticMeshLODAssetToolBuilder::CanBuildTool(const FToolBuilderState & SceneState) const
```

AST · строки 214–238

```
217 Объявляет — const int NumTargets = SceneState.TargetManager->CountSelectedAndTargetable(SceneState, GetTargetRequirements());
218 Если (NumTargets == 1)
222   Объявляет — bool bValidTarget = false;
223   Вызывает SceneState.TargetManager->EnumerateSelectedAndTargetableComponents(SceneState, GetTargetRequirements(), [&bValidTarget](UActorComponent* Component) { if (const UStaticMeshComponent* StaticMeshComponent = Cast<UStaticMeshComponent>(Component)) { UStaticMesh* StaticMesh = StaticMeshComponent->GetStaticMesh(); if (IsValid(StaticMesh)) { bValidTarget = ObjectTools::IsObjectBrowsable(StaticMesh); } } })
235   Возвращает bValidTarget
237 Возвращает false
```

<a id="sym-174683"></a>

## UGenerateStaticMeshLODAssetToolBuilder::CanBuildTool::__anonee4cf6ce0202

Plugins/Editor/MeshLODToolset/Source/MeshLODToolset/Private/Tools/GenerateStaticMeshLODAssetTool.cpp, строка 225 · function

```
UGenerateStaticMeshLODAssetToolBuilder::CanBuildTool::__anonee4cf6ce0202(UActorComponent* Component)
```

Лямбда AST · строки 225–234

```
224 Захват лямбды — [&bValidTarget]
226 Если (const UStaticMeshComponent* StaticMeshComponent = Cast<UStaticMeshComponent>(Component))
228   Объявляет — UStaticMesh* StaticMesh = StaticMeshComponent->GetStaticMesh();
229   Если (IsValid(StaticMesh))
231     Записывает в bValidTarget значение ObjectTools::IsObjectBrowsable(StaticMesh)
```

<a id="sym-174684"></a>

## UGenerateStaticMeshLODAssetToolBuilder::CreateNewTool

Plugins/Editor/MeshLODToolset/Source/MeshLODToolset/Private/Tools/GenerateStaticMeshLODAssetTool.cpp, строка 240 · function

```
UMultiSelectionMeshEditingTool * UGenerateStaticMeshLODAssetToolBuilder::CreateNewTool(const FToolBuilderState & SceneState) const
```

AST · строки 240–246

```
242 Объявляет — UGenerateStaticMeshLODAssetTool* NewTool = NewObject<UGenerateStaticMeshLODAssetTool>(SceneState.ToolManager);
243 Вызывает NewTool->SetUseAssetEditorMode(bUseAssetEditorMode)
244 Вызывает NewTool->SetRestrictiveMode(bInRestrictiveMode)
245 Возвращает NewTool
```

<a id="sym-174685"></a>

## UGenerateStaticMeshLODAssetToolPresetProperties::PostAction

Plugins/Editor/MeshLODToolset/Source/MeshLODToolset/Private/Tools/GenerateStaticMeshLODAssetTool.cpp, строка 251 · function

```
void UGenerateStaticMeshLODAssetToolPresetProperties::PostAction(EGenerateLODAssetToolPresetAction Action)
```

AST · строки 251–257

```
253 Если (ParentTool.IsValid())
255   Вызывает ParentTool->RequestPresetAction(Action)
```

<a id="sym-174686"></a>

## UGenerateStaticMeshLODAssetTool::SetUseAssetEditorMode

Plugins/Editor/MeshLODToolset/Source/MeshLODToolset/Private/Tools/GenerateStaticMeshLODAssetTool.cpp, строка 265 · function

```
void UGenerateStaticMeshLODAssetTool::SetUseAssetEditorMode(bool bEnable)
```

Выполняет присваивание bIsInAssetEditorMode из bEnable. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 265–268

```
267 Записывает в bIsInAssetEditorMode значение bEnable
```

<a id="sym-174687"></a>

## UGenerateStaticMeshLODAssetTool::SetRestrictiveMode

Plugins/Editor/MeshLODToolset/Source/MeshLODToolset/Private/Tools/GenerateStaticMeshLODAssetTool.cpp, строка 271 · function

```
void UGenerateStaticMeshLODAssetTool::SetRestrictiveMode(bool bEnable)
```

Выполняет присваивание bRestrictiveMode из bEnable. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 271–274

```
273 Записывает в bRestrictiveMode значение bEnable
```

<a id="sym-174688"></a>

## UGenerateStaticMeshLODAssetTool::Setup

Plugins/Editor/MeshLODToolset/Source/MeshLODToolset/Private/Tools/GenerateStaticMeshLODAssetTool.cpp, строка 277 · function

```
void UGenerateStaticMeshLODAssetTool::Setup()
```

AST · строки 277–475

```
279 Объявляет — using GenerateStaticMeshLODAssetLocals::FGenerateStaticMeshLODAssetOperatorFactory;
281 Вызывает UInteractiveTool::Setup()
283 Вызывает SetToolDisplayName(LOCTEXT("ToolName", "AutoLOD"))
284 Вызывает GetToolManager()->DisplayMessage( LOCTEXT("OnStartStaticMeshLODAssetTool", "Create a new LOD asset"), EToolMessageLevel::UserNotification)
288 Записывает в GenerateProcess значение NewObject<UGenerateStaticMeshLODProcess>(this)
290 Объявляет — UStaticMeshComponent* StaticMeshComponent = CastChecked<UStaticMeshComponent>(UE::ToolTarget::GetTargetComponent(Targets[0]));
291 Объявляет — UStaticMesh* StaticMesh = StaticMeshComponent->GetStaticMesh();
293 Объявляет — FComponentMaterialSet ComponentMaterials = UE::ToolTarget::GetMaterialSet(Targets[0], false);
294 Объявляет — FComponentMaterialSet AssetMaterials = UE::ToolTarget::GetMaterialSet(Targets[0], true);
295 Если (ComponentMaterials != AssetMaterials)
297   Вызывает GetToolManager()->DisplayMessage( LOCTEXT("GenerateStaticMeshLODAssetTool_DifferentMaterials", "Selected Component and StaticMesh Asset have different Material Sets. Asset Materials will be used."), EToolMessageLevel::UserWarning)
303 Объявляет — FProgressCancel Progress;
304 Объявляет — FScopedSlowTask SlowTask(2, LOCTEXT("UGenerateStaticMeshLODAssetTool_Setup", "Initializing AutoLOD Generator ..."));
305 Вызывает SlowTask.MakeDialog()
307 Если (StaticMesh)
309   Вызывает SlowTask.EnterProgressFrame(1)
311   Объявляет — bool bInitializeOK = GenerateProcess->Initialize(StaticMesh, &Progress);
313   Если (Progress.Warnings.Num() > 0)
315     Объявляет — const FProgressCancel::FMessageInfo& Warning = Progress.Warnings[0];
316     Вызывает GetToolManager()->DisplayMessage(Warning.MessageText, (EToolMessageLevel)Warning.MessageLevel)
319   Если (!bInitializeOK)
321     Записывает в GenerateProcess значение nullptr
322     Вызывает GetToolManager()->DisplayMessage( LOCTEXT("GenerateStaticMeshLODAssetTool_ErrorInitializing", "Error initializing tool process: invalid Static Mesh input"), EToolMessageLevel::UserError)
325     Завершает вызов без значения
329 Иначе
331   Вызывает GetToolManager()->DisplayMessage( LOCTEXT("GenerateStaticMeshLODAssetTool_NoStaticMesh", "Could not find Static Mesh in selected input"), EToolMessageLevel::UserError)
334   Завершает вызов без значения
337 Объявляет — FString FullPathWithExtension = UEditorAssetLibrary::GetPathNameForLoadedAsset(StaticMesh);
338 Записывает в OutputProperties значение NewObject<UGenerateStaticMeshLODAssetToolOutputProperties>(this)
339 Вызывает AddToolPropertySource(OutputProperties)
340 Записывает в OutputProperties->NewAssetName значение FPaths::GetBaseFilename(FullPathWithExtension, true)
341 Записывает в OutputProperties->GeneratedSuffix значение TEXT("_AutoLOD")
342 Вызывает OutputProperties->RestoreProperties(this)
343 Записывает в OutputProperties->OutputMode значение (bIsInAssetEditorMode) ? EGenerateLODAssetOutputMode::UpdateExistingAsset : EGenerateLODAssetOutputMode::CreateNewAsset
344 Записывает в OutputProperties->bShowOutputMode значение !bIsInAssetEditorMode
346 Если (!bRestrictiveMode)
348   Записывает в PresetProperties значение NewObject<UGenerateStaticMeshLODAssetToolPresetProperties>(this)
349   Вызывает PresetProperties->RestoreProperties(this)
350   Вызывает PresetProperties->Initialize(this)
351   Вызывает AddToolPropertySource(PresetProperties)
352   Вызывает PresetProperties->WatchProperty(PresetProperties->Preset, [this](TWeakObjectPtr<UStaticMeshLODGenerationSettings>) { OnPresetSelectionChanged(); })
355 Вызывает SlowTask.EnterProgressFrame(1)
356 Записывает в BasicProperties значение NewObject<UGenerateStaticMeshLODAssetToolProperties>(this)
357 Вызывает AddToolPropertySource(BasicProperties)
358 Записывает в BasicProperties->Preprocessing значение GenerateProcess->GetCurrentPreprocessSettings()
359 Записывает в BasicProperties->MeshGeneration значение GenerateProcess->GetCurrentSettings()
360 Записывает в BasicProperties->Simplification значение GenerateProcess->GetCurrentSimplifySettings()
361 Записывает в BasicProperties->Normals значение GenerateProcess->GetCurrentNormalsSettings()
362 Записывает в BasicProperties->TextureBaking значение GenerateProcess->GetCurrentTextureSettings()
363 Записывает в BasicProperties->UVGeneration значение GenerateProcess->GetCurrentUVSettings()
364 Записывает в BasicProperties->SimpleCollision значение GenerateProcess->GetCurrentCollisionSettings()
366 Вызывает BasicProperties->RestoreProperties(this)
369 Вызывает BasicProperties->GetOnModified().AddLambda([this](UObject*, FProperty*) { OnSettingsModified(); })
372 Вызывает BasicProperties->WatchProperty(BasicProperties->CollisionGroupLayerName, [this](FName) { OnSettingsModified(); })
373 Вызывает BasicProperties->InitializeGroupLayers(&(GenerateProcess->GetSourceMesh()))
375 Записывает в TextureProperties значение NewObject<UGenerateStaticMeshLODAssetToolTextureProperties>(this)
376 Вызывает AddToolPropertySource(TextureProperties)
377 Перебор — for (UTexture2D* BakeTexture : GenerateProcess->GetSourceBakeTextures())
379   Вызывает TextureProperties->Textures.Add( FGenerateStaticMeshLOD_TextureConfig{ BakeTexture, EGenerateStaticMeshLOD_BakeConstraint::NoConstraint } )
381 Вызывает TextureProperties->WatchProperty(TextureProperties->Textures, [this](TArray<FGenerateStaticMeshLOD_TextureConfig> NewValues) { OnSettingsModified(); })
382 Перебор — for (UMaterialInterface* BakeMaterial : GenerateProcess->GetSourceBakeMaterials())
384   Вызывает TextureProperties->Materials.Add( FGenerateStaticMeshLOD_MaterialConfig{ BakeMaterial, EGenerateStaticMeshLOD_BakeConstraint::NoConstraint } )
386 Вызывает TextureProperties->WatchProperty(TextureProperties->Materials, [this](TArray<FGenerateStaticMeshLOD_MaterialConfig> NewValues) { OnSettingsModified(); })
389 Объявляет — FBoxSphereBounds Bounds = StaticMeshComponent->Bounds;
390 Объявляет — FTransformSRT3d PreviewTransform = UE::ToolTarget::GetLocalToWorldTransform(Targets[0]);
391 Вызывает PreviewTransform.SetTranslation(PreviewTransform.GetTranslation() + 2.5 * (double)Bounds.BoxExtent.Y * FVector3d::UnitY())
393 Записывает в this->OpFactory значение MakeUnique<FGenerateStaticMeshLODAssetOperatorFactory>(this, PreviewTransform)
394 Записывает в PreviewWithBackgroundCompute значение NewObject<UMeshOpPreviewWithBackgroundCompute>(this, "Preview")
395 Вызывает PreviewWithBackgroundCompute->Setup(GetTargetWorld(), this->OpFactory.Get())
396 Вызывает ToolSetupUtil::ApplyRenderingConfigurationToPreview(PreviewWithBackgroundCompute->PreviewMesh, nullptr)
397 Вызывает PreviewWithBackgroundCompute->PreviewMesh->SetTangentsMode(EDynamicMeshComponentTangentsMode::ExternallyProvided)
399 Вызывает PreviewWithBackgroundCompute->OnMeshUpdated.AddLambda([this](UMeshOpPreviewWithBackgroundCompute* Compute) { if (Compute->HaveEmptyResult()) { GetToolManager()->DisplayMessage(LOCTEXT("CannotCreateEmptyMesh", "WARNING: Tool doesn't allow creation of an empty mesh."), EToolMessageLevel::UserWarning); } // Don't clear the message area if we have a non-empty result })
411 Объявляет — FGridBoxMeshGenerator MeshGen;
412 Записывает в MeshGen.Box значение UE::Geometry::FOrientedBox3d((FVector3d)Bounds.Origin, (FVector3d)Bounds.BoxExtent)
413 Вызывает MeshGen.Generate()
414 Объявляет — FDynamicMesh3 BoxMesh(&MeshGen);
415 Вызывает PreviewWithBackgroundCompute->PreviewMesh->UpdatePreview(MoveTemp(BoxMesh))
416 Вызывает PreviewWithBackgroundCompute->PreviewMesh->SetTransform(FTransform(FVector(0, 2.5f * Bounds.BoxExtent.Y, 0)))
418 Вызывает PreviewWithBackgroundCompute->OnOpCompleted.AddLambda([this](const FDynamicMeshOperator* Op) { const GenerateStaticMeshLODAssetLocals::FGenerateStaticMeshLODAssetOperatorOp* GenerateLODOp = (const GenerateStaticMeshLODAssetLocals::FGenerateStaticMeshLODAssetOperatorOp*)(Op); check(GenerateLODOp); // Clear any previous collision geometry visualization CollisionPreview->RemoveAllLineSets(); // Must happen on main thread FPhysicsDataCollection PhysicsData; PhysicsData.Geometry = GenerateLODOp->ResultCollision; PhysicsData.CopyGeometryToAggregate(); UE::PhysicsTools::InitializeCollisionGeometryVisualization(CollisionPreview, CollisionVizSettings, PhysicsData, 0.f, 16); // Must happen on main thread, and GenerateProcess might be in use by an Op somewhere else GenerateProcess->GraphEvalCriticalSection.Lock(); UGenerateStaticMeshLODProcess::FPreviewMaterials PreviewMaterialSet; GenerateProcess->GetDerivedMaterialsPreview(PreviewMaterialSet); if (PreviewMaterialSet.Materials.Num() > 0) { PreviewTextures = PreviewMaterialSet.Textures; PreviewMaterials = PreviewMaterialSet.Materials; PreviewWithBackgroundCompute->PreviewMesh->SetMaterials(PreviewMaterials); TextureProperties->PreviewTextures = PreviewTextures; } GenerateProcess->GraphEvalCriticalSection.Unlock(); })
449 Вызывает PreviewWithBackgroundCompute->ConfigureMaterials( ToolSetupUtil::GetDefaultSculptMaterial(GetToolManager()), ToolSetupUtil::GetDefaultWorkingMaterial(GetToolManager()) )
454 Записывает в CollisionVizSettings значение NewObject<UCollisionGeometryVisualizationProperties>(this)
455 Вызывает CollisionVizSettings->RestoreProperties(this)
456 Вызывает AddToolPropertySource(CollisionVizSettings)
457 Вызывает CollisionVizSettings->Initialize(this)
459 Записывает в CollisionPreview значение NewObject<UPreviewGeometry>(this)
460 Вызывает CollisionPreview->CreateInWorld(GetTargetWorld(), (FTransform)PreviewTransform)
464 Вызывает OnPresetSelectionChanged()
467 Перебор — for ( const FProgressCancel::FMessageInfo& Warning : Progress.Warnings )
469   Объявляет — FNotificationInfo NotificationInfo(Warning.MessageText);
470   Записывает в NotificationInfo.ExpireDuration значение 6.0f
471   Записывает в NotificationInfo.Hyperlink значение FSimpleDelegate::CreateLambda([]() { FGlobalTabmanager::Get()->TryInvokeTab(FName("OutputLog")); })
472   Записывает в NotificationInfo.HyperlinkText значение LOCTEXT("ShowOutputLogHyperlink", "Show Output Log")
473   Вызывает FSlateNotificationManager::Get().AddNotification(NotificationInfo)->SetCompletionState(SNotificationItem::CS_Fail)
```

<a id="sym-174689"></a>

## UGenerateStaticMeshLODAssetTool::Setup::__anonee4cf6ce0302

Plugins/Editor/MeshLODToolset/Source/MeshLODToolset/Private/Tools/GenerateStaticMeshLODAssetTool.cpp, строка 352 · function

```
UGenerateStaticMeshLODAssetTool::Setup::__anonee4cf6ce0302(TWeakObjectPtr<UStaticMeshLODGenerationSettings>)
```

Лямбда AST · строки 352–352

```
352 Захват лямбды — [this]
352 Вызывает OnPresetSelectionChanged()
```

<a id="sym-174690"></a>

## UGenerateStaticMeshLODAssetTool::Setup::__anonee4cf6ce0402

Plugins/Editor/MeshLODToolset/Source/MeshLODToolset/Private/Tools/GenerateStaticMeshLODAssetTool.cpp, строка 369 · function

```
UGenerateStaticMeshLODAssetTool::Setup::__anonee4cf6ce0402(UObject*, FProperty*)
```

Лямбда AST · строки 369–369

```
369 Захват лямбды — [this]
369 Вызывает OnSettingsModified()
```

<a id="sym-174691"></a>

## UGenerateStaticMeshLODAssetTool::Setup::__anonee4cf6ce0502

Plugins/Editor/MeshLODToolset/Source/MeshLODToolset/Private/Tools/GenerateStaticMeshLODAssetTool.cpp, строка 372 · function

```
UGenerateStaticMeshLODAssetTool::Setup::__anonee4cf6ce0502(FName)
```

Лямбда AST · строки 372–372

```
372 Захват лямбды — [this]
372 Вызывает OnSettingsModified()
```

<a id="sym-174692"></a>

## UGenerateStaticMeshLODAssetTool::Setup::__anonee4cf6ce0602

Plugins/Editor/MeshLODToolset/Source/MeshLODToolset/Private/Tools/GenerateStaticMeshLODAssetTool.cpp, строка 381 · function

```
UGenerateStaticMeshLODAssetTool::Setup::__anonee4cf6ce0602(TArray<FGenerateStaticMeshLOD_TextureConfig> NewValues)
```

Лямбда AST · строки 381–381

```
381 Захват лямбды — [this]
381 Вызывает OnSettingsModified()
```

<a id="sym-174693"></a>

## UGenerateStaticMeshLODAssetTool::Setup::__anonee4cf6ce0702

Plugins/Editor/MeshLODToolset/Source/MeshLODToolset/Private/Tools/GenerateStaticMeshLODAssetTool.cpp, строка 386 · function

```
UGenerateStaticMeshLODAssetTool::Setup::__anonee4cf6ce0702(TArray<FGenerateStaticMeshLOD_MaterialConfig> NewValues)
```

Лямбда AST · строки 386–386

```
386 Захват лямбды — [this]
386 Вызывает OnSettingsModified()
```

<a id="sym-174694"></a>

## UGenerateStaticMeshLODAssetTool::Setup::__anonee4cf6ce0802

Plugins/Editor/MeshLODToolset/Source/MeshLODToolset/Private/Tools/GenerateStaticMeshLODAssetTool.cpp, строка 400 · function

```
UGenerateStaticMeshLODAssetTool::Setup::__anonee4cf6ce0802(UMeshOpPreviewWithBackgroundCompute* Compute)
```

Лямбда AST · строки 400–407

```
399 Захват лямбды — [this]
401 Если (Compute->HaveEmptyResult())
403   Вызывает GetToolManager()->DisplayMessage(LOCTEXT("CannotCreateEmptyMesh", "WARNING: Tool doesn't allow creation of an empty mesh."), EToolMessageLevel::UserWarning)
```

<a id="sym-174695"></a>

## UGenerateStaticMeshLODAssetTool::Setup::__anonee4cf6ce0902

Plugins/Editor/MeshLODToolset/Source/MeshLODToolset/Private/Tools/GenerateStaticMeshLODAssetTool.cpp, строка 419 · function

```
UGenerateStaticMeshLODAssetTool::Setup::__anonee4cf6ce0902(const FDynamicMeshOperator* Op)
```

Лямбда AST · строки 419–447

```
418 Захват лямбды — [this]
420 Объявляет — const GenerateStaticMeshLODAssetLocals::FGenerateStaticMeshLODAssetOperatorOp* GenerateLODOp = (const GenerateStaticMeshLODAssetLocals::FGenerateStaticMeshLODAssetOperatorOp*)(Op);
422 Вызывает check(GenerateLODOp)
425 Вызывает CollisionPreview->RemoveAllLineSets()
428 Объявляет — FPhysicsDataCollection PhysicsData;
429 Записывает в PhysicsData.Geometry значение GenerateLODOp->ResultCollision
430 Вызывает PhysicsData.CopyGeometryToAggregate()
431 Вызывает UE::PhysicsTools::InitializeCollisionGeometryVisualization(CollisionPreview, CollisionVizSettings, PhysicsData, 0.f, 16)
434 Вызывает GenerateProcess->GraphEvalCriticalSection.Lock()
436 Объявляет — UGenerateStaticMeshLODProcess::FPreviewMaterials PreviewMaterialSet;
437 Вызывает GenerateProcess->GetDerivedMaterialsPreview(PreviewMaterialSet)
438 Если (PreviewMaterialSet.Materials.Num() > 0)
440   Записывает в PreviewTextures значение PreviewMaterialSet.Textures
441   Записывает в PreviewMaterials значение PreviewMaterialSet.Materials
442   Вызывает PreviewWithBackgroundCompute->PreviewMesh->SetMaterials(PreviewMaterials)
443   Записывает в TextureProperties->PreviewTextures значение PreviewTextures
446 Вызывает GenerateProcess->GraphEvalCriticalSection.Unlock()
```

<a id="sym-174696"></a>

## UGenerateStaticMeshLODAssetTool::Setup::__anonee4cf6ce0a02

Plugins/Editor/MeshLODToolset/Source/MeshLODToolset/Private/Tools/GenerateStaticMeshLODAssetTool.cpp, строка 471 · function

```
UGenerateStaticMeshLODAssetTool::Setup::__anonee4cf6ce0a02()
```

Лямбда AST · строки 471–471

```
471 Захват лямбды — []
471 Вызывает FGlobalTabmanager::Get()->TryInvokeTab(FName("OutputLog"))
```

<a id="sym-174697"></a>

## UGenerateStaticMeshLODAssetTool::ValidateSettings

Plugins/Editor/MeshLODToolset/Source/MeshLODToolset/Private/Tools/GenerateStaticMeshLODAssetTool.cpp, строка 479 · function

```
bool UGenerateStaticMeshLODAssetTool::ValidateSettings() const
```

AST · строки 479–542

```
481 Если (!BasicProperties || !GenerateProcess)
483   Возвращает true
486 Объявляет — const FDynamicMesh3& Mesh = GenerateProcess->GetSourceMesh();
488 Объявляет — const FName& GroupName = BasicProperties->Preprocessing.FilterGroupLayer;
489 Если (!GroupName.IsNone())
491   Объявляет — bool bFound = false;
493   Если (Mesh.HasAttributes())
495     Цикл — for (int GroupLayerIndex = 0; GroupLayerIndex < Mesh.Attributes()->NumPolygroupLayers(); ++GroupLayerIndex)
497       Объявляет — const FDynamicMeshPolygroupAttribute* GroupAttribute = Mesh.Attributes()->GetPolygroupLayer(GroupLayerIndex);
498       Если (GroupAttribute->GetName() == GroupName)
500         Записывает в bFound значение true
501         Выходит из ближайшего цикла или switch — break;
506   Если (!bFound)
508     Объявляет — const FText Message = FText::Format(LOCTEXT("GroupNotFoundWarning", "Group {0} not found on input mesh"), FText::FromName(GroupName));
509     Вызывает GetToolManager()->DisplayMessage(Message, EToolMessageLevel::UserWarning)
510     Возвращает false
515 Объявляет — const FName& WeightMapName = BasicProperties->Preprocessing.ThickenWeightMapName;
516 Если (!WeightMapName.IsNone())
518   Объявляет — bool bFound = false;
520   Если (Mesh.HasAttributes())
522     Цикл — for (int WeightMapIndex = 0; WeightMapIndex < Mesh.Attributes()->NumWeightLayers(); ++WeightMapIndex)
524       Объявляет — const FDynamicMeshWeightAttribute* GroupAttribute = Mesh.Attributes()->GetWeightLayer(WeightMapIndex);
525       Если (GroupAttribute->GetName() == WeightMapName)
527         Записывает в bFound значение true
528         Выходит из ближайшего цикла или switch — break;
533   Если (!bFound)
535     Объявляет — const FText Message = FText::Format(LOCTEXT("WeightMapNotFoundWarning", "Weight Map {0} not found on input mesh"), FText::FromName(WeightMapName));
536     Вызывает GetToolManager()->DisplayMessage(Message, EToolMessageLevel::UserWarning)
537     Возвращает false
541 Возвращает true
```

<a id="sym-174698"></a>

## UGenerateStaticMeshLODAssetTool::OnSettingsModified

Plugins/Editor/MeshLODToolset/Source/MeshLODToolset/Private/Tools/GenerateStaticMeshLODAssetTool.cpp, строка 544 · function

```
void UGenerateStaticMeshLODAssetTool::OnSettingsModified()
```

AST · строки 544–561

```
546 Если (BasicProperties)
550   Записывает в BasicProperties->Preprocessing.bIsThickenAmountEnabled значение ( BasicProperties->Preprocessing.ThickenWeightMapName.IsNone() == false)
554 Объявляет — bool bOK = ValidateSettings();
555 Если (bOK)
557   Вызывает GetToolManager()->DisplayMessage({}, EToolMessageLevel::UserWarning)
560 Вызывает PreviewWithBackgroundCompute->InvalidateResult()
```

<a id="sym-174699"></a>

## UGenerateStaticMeshLODAssetTool::OnShutdown

Plugins/Editor/MeshLODToolset/Source/MeshLODToolset/Private/Tools/GenerateStaticMeshLODAssetTool.cpp, строка 565 · function

```
void UGenerateStaticMeshLODAssetTool::OnShutdown(EToolShutdownType ShutdownType)
```

AST · строки 565–611

```
567 Если (OutputProperties)
569   Вызывает OutputProperties->SaveProperties(this)
571 Если (BasicProperties)
573   Вызывает BasicProperties->SaveProperties(this)
575 Если (CollisionVizSettings)
577   Вызывает CollisionVizSettings->SaveProperties(this)
579 Если (PresetProperties)
581   Вызывает PresetProperties->SaveProperties(this)
583 Если (CollisionPreview)
585   Вызывает CollisionPreview->Disconnect()
586   Записывает в CollisionPreview значение nullptr
589 Если (ShutdownType == EToolShutdownType::Accept && GenerateProcess)
591   Если (OutputProperties->OutputMode == EGenerateLODAssetOutputMode::UpdateExistingAsset)
593     Вызывает UpdateExistingAsset()
595   Иначе
597     Вызывает CreateNewAsset()
601 Если (PreviewWithBackgroundCompute)
603   Вызывает PreviewWithBackgroundCompute->Shutdown()
604   Записывает в PreviewWithBackgroundCompute значение nullptr
607 Если (GenerateProcess)
609   Записывает в GenerateProcess значение nullptr
```

<a id="sym-174700"></a>

## UGenerateStaticMeshLODAssetTool::CanAccept

Plugins/Editor/MeshLODToolset/Source/MeshLODToolset/Private/Tools/GenerateStaticMeshLODAssetTool.cpp, строка 614 · function

```
bool UGenerateStaticMeshLODAssetTool::CanAccept() const
```

AST · строки 614–617

```
616 Возвращает (PreviewWithBackgroundCompute && PreviewWithBackgroundCompute->HaveValidNonEmptyResult())
```

<a id="sym-174701"></a>

## UGenerateStaticMeshLODAssetTool::OnTick

Plugins/Editor/MeshLODToolset/Source/MeshLODToolset/Private/Tools/GenerateStaticMeshLODAssetTool.cpp, строка 620 · function

```
void UGenerateStaticMeshLODAssetTool::OnTick(float DeltaTime)
```

AST · строки 620–628

```
622 Если (PreviewWithBackgroundCompute)
624   Вызывает PreviewWithBackgroundCompute->Tick(DeltaTime)
627 Вызывает UE::PhysicsTools::UpdateCollisionGeometryVisualization(CollisionPreview, CollisionVizSettings)
```

<a id="sym-174702"></a>

## UGenerateStaticMeshLODAssetTool::CreateNewAsset

Plugins/Editor/MeshLODToolset/Source/MeshLODToolset/Private/Tools/GenerateStaticMeshLODAssetTool.cpp, строка 632 · function

```
void UGenerateStaticMeshLODAssetTool::CreateNewAsset()
```

AST · строки 632–640

```
634 Вызывает check(PreviewWithBackgroundCompute->HaveValidResult())
635 Вызывает GenerateProcess->UpdateDerivedPathName(OutputProperties->NewAssetName, OutputProperties->GeneratedSuffix)
637 Вызывает check(GenerateProcess->GraphEvalCriticalSection.TryLock())
638 Вызывает GenerateProcess->WriteDerivedAssetData()
639 Вызывает GenerateProcess->GraphEvalCriticalSection.Unlock()
```

<a id="sym-174703"></a>

## UGenerateStaticMeshLODAssetTool::UpdateExistingAsset

Plugins/Editor/MeshLODToolset/Source/MeshLODToolset/Private/Tools/GenerateStaticMeshLODAssetTool.cpp, строка 644 · function

```
void UGenerateStaticMeshLODAssetTool::UpdateExistingAsset()
```

AST · строки 644–667

```
646 Вызывает check(PreviewWithBackgroundCompute->HaveValidResult())
648 Объявляет — const UStaticMesh* SourceStaticMesh = GenerateProcess->GetSourceStaticMesh();
649 Если (SourceStaticMesh->GetPathName().StartsWith(TEXT("/Engine/")))
651   Вызывает GenerateStaticMeshLODAssetLocals::DisplayCriticalWarningMessage(FString::Printf(TEXT("CANNOT MODIFY BUILT-IN ENGINE ASSET %s"), *SourceStaticMesh->GetPathName()))
652   Завершает вызов без значения
656 Вызывает GenerateProcess->UpdateDerivedPathName(OutputProperties->NewAssetName, OutputProperties->GeneratedSuffix)
658 Вызывает check(GenerateProcess->GraphEvalCriticalSection.TryLock())
661 Объявляет — bool bUpdateHDSource = OutputProperties->bSaveInputAsHiResSource && (GenerateProcess->GetSourceStaticMesh()->IsHiResMeshDescriptionValid() == false);
665 Вызывает GenerateProcess->UpdateSourceAsset(bUpdateHDSource)
666 Вызывает GenerateProcess->GraphEvalCriticalSection.Unlock()
```

<a id="sym-174704"></a>

## UGenerateStaticMeshLODAssetTool::RequestPresetAction

Plugins/Editor/MeshLODToolset/Source/MeshLODToolset/Private/Tools/GenerateStaticMeshLODAssetTool.cpp, строка 672 · function

```
void UGenerateStaticMeshLODAssetTool::RequestPresetAction(EGenerateLODAssetToolPresetAction ActionType)
```

AST · строки 672–721

```
674 Если (PresetProperties == nullptr)
676   Завершает вызов без значения
679 Объявляет — UStaticMeshLODGenerationSettings* CurrentPreset = PresetProperties->Preset.Get();
680 Если (CurrentPreset == nullptr)
682   Вызывает GetToolManager()->DisplayMessage( LOCTEXT("GenerateStaticMeshLODAssetTool_NoPresetSelected", "No Preset Asset is currently set in the Preset Settings"), EToolMessageLevel::UserError)
684   Завершает вызов без значения
687 Если (ActionType == EGenerateLODAssetToolPresetAction::ReadFromPreset)
689   Объявляет — UStaticMeshLODGenerationSettings* ApplyPreset = PresetProperties->Preset.Get();
690   Если (ApplyPreset)
692     Записывает в BasicProperties->Preprocessing значение ApplyPreset->Preprocessing
693     Записывает в BasicProperties->MeshGeneration значение ApplyPreset->MeshGeneration
694     Записывает в BasicProperties->Simplification значение ApplyPreset->Simplification
695     Записывает в BasicProperties->Normals значение ApplyPreset->Normals
696     Записывает в BasicProperties->TextureBaking значение ApplyPreset->TextureBaking
697     Записывает в BasicProperties->UVGeneration значение ApplyPreset->UVGeneration
698     Записывает в BasicProperties->SimpleCollision значение ApplyPreset->SimpleCollision
699     Вызывает OnSettingsModified()
702 Иначе
702   Если (ActionType == EGenerateLODAssetToolPresetAction::WriteToPreset)
704     Вызывает GetToolManager()->BeginUndoTransaction(LOCTEXT("WriteToPresetAction", "Write Preset"))
706     Вызывает CurrentPreset->SetFlags(RF_Transactional)
707     Вызывает CurrentPreset->Modify()
709     Записывает в CurrentPreset->Preprocessing значение BasicProperties->Preprocessing
710     Записывает в CurrentPreset->MeshGeneration значение BasicProperties->MeshGeneration
711     Записывает в CurrentPreset->Simplification значение BasicProperties->Simplification
712     Записывает в CurrentPreset->Normals значение BasicProperties->Normals
713     Записывает в CurrentPreset->TextureBaking значение BasicProperties->TextureBaking
714     Записывает в CurrentPreset->UVGeneration значение BasicProperties->UVGeneration
715     Записывает в CurrentPreset->SimpleCollision значение BasicProperties->SimpleCollision
717     Вызывает CurrentPreset->PostEditChange()
719     Вызывает GetToolManager()->EndUndoTransaction()
```

<a id="sym-174705"></a>

## UGenerateStaticMeshLODAssetTool::OnPresetSelectionChanged

Plugins/Editor/MeshLODToolset/Source/MeshLODToolset/Private/Tools/GenerateStaticMeshLODAssetTool.cpp, строка 724 · function

```
void UGenerateStaticMeshLODAssetTool::OnPresetSelectionChanged()
```

AST · строки 724–727

```
725 Пустое тело функции.
```

<a id="sym-174706"></a>

## UStaticMeshLODGenerationSettingsFactory::UStaticMeshLODGenerationSettingsFactory

Plugins/Editor/MeshLODToolset/Source/MeshLODToolset/Private/Tools/LODGenerationSettingsFactory.cpp, строка 11 · function

```
UStaticMeshLODGenerationSettingsFactory::UStaticMeshLODGenerationSettingsFactory(const FObjectInitializer & ObjectInitializer)
```

AST · строки 11–19

```
12 Инициализирует — : Super(ObjectInitializer)
14 Записывает в SupportedClass значение UStaticMeshLODGenerationSettings::StaticClass()
15 Записывает в bCreateNew значение true
16 Записывает в bText значение true
17 Записывает в bEditAfterNew значение true
18 Записывает в bEditorImport значение false
```

<a id="sym-174707"></a>

## UStaticMeshLODGenerationSettingsFactory::FactoryCreateNew

Plugins/Editor/MeshLODToolset/Source/MeshLODToolset/Private/Tools/LODGenerationSettingsFactory.cpp, строка 21 · function

```
UObject * UStaticMeshLODGenerationSettingsFactory::FactoryCreateNew(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

AST · строки 21–26

```
23 Объявляет — UStaticMeshLODGenerationSettings* NewSettings = NewObject<UStaticMeshLODGenerationSettings>(InParent, Class, Name, Flags);
24 Вызывает check(NewSettings)
25 Возвращает NewSettings
```

<a id="sym-174708"></a>

## UStaticMeshLODGenerationSettingsFactory::GetMenuCategories

Plugins/Editor/MeshLODToolset/Source/MeshLODToolset/Private/Tools/LODGenerationSettingsFactory.cpp, строка 29 · function

```
uint32 UStaticMeshLODGenerationSettingsFactory::GetMenuCategories() const
```

AST · строки 29–32

```
31 Возвращает EAssetTypeCategories::None
```

<a id="sym-174709"></a>

## UStaticMeshLODGenerationSettingsFactory::GetDisplayName

Plugins/Editor/MeshLODToolset/Source/MeshLODToolset/Private/Tools/LODGenerationSettingsFactory.cpp, строка 34 · function

```
FText UStaticMeshLODGenerationSettingsFactory::GetDisplayName() const
```

Возвращает результат LOCTEXT с аргументами "MenuEntry", "AutoLOD Settings". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 34–37

```
36 Возвращает LOCTEXT("MenuEntry", "AutoLOD Settings")
```

<a id="sym-174710"></a>

## UStaticMeshLODGenerationSettingsFactory::GetDefaultNewAssetName

Plugins/Editor/MeshLODToolset/Source/MeshLODToolset/Private/Tools/LODGenerationSettingsFactory.cpp, строка 39 · function

```
FString UStaticMeshLODGenerationSettingsFactory::GetDefaultNewAssetName() const
```

Возвращает результат TEXT с аргументами "AutoLODSettings". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 39–42

```
41 Возвращает TEXT("AutoLODSettings")
```

<a id="sym-174711"></a>

## ULODManagerToolBuilder::GetTargetRequirements

Plugins/Editor/MeshLODToolset/Source/MeshLODToolset/Private/Tools/LODManagerTool.cpp, строка 40 · function

```
const FToolTargetTypeRequirements & ULODManagerToolBuilder::GetTargetRequirements() const
```

Границы Ctags · строки 40–48

```
42 Объявляет — static FToolTargetTypeRequirements TypeRequirements({ UMaterialProvider::StaticClass(), UPrimitiveComponentBackedTarget::StaticClass(), UStaticMeshBackedTarget::StaticClass() });
47 Возвращает TypeRequirements
```

<a id="sym-174712"></a>

## ULODManagerToolBuilder::CanBuildTool

Plugins/Editor/MeshLODToolset/Source/MeshLODToolset/Private/Tools/LODManagerTool.cpp, строка 50 · function

```
bool ULODManagerToolBuilder::CanBuildTool(const FToolBuilderState & SceneState) const
```

AST · строки 50–54

```
53 Возвращает SceneState.TargetManager->CountSelectedAndTargetable(SceneState, GetTargetRequirements()) == 1
```

<a id="sym-174713"></a>

## ULODManagerToolBuilder::CreateNewTool

Plugins/Editor/MeshLODToolset/Source/MeshLODToolset/Private/Tools/LODManagerTool.cpp, строка 56 · function

```
UMultiSelectionMeshEditingTool * ULODManagerToolBuilder::CreateNewTool(const FToolBuilderState & SceneState) const
```

AST · строки 56–59

```
58 Возвращает NewObject<ULODManagerTool>(SceneState.ToolManager)
```

<a id="sym-174714"></a>

## ULODManagerActionPropertySet::PostAction

Plugins/Editor/MeshLODToolset/Source/MeshLODToolset/Private/Tools/LODManagerTool.cpp, строка 64 · function

```
void ULODManagerActionPropertySet::PostAction(ELODManagerToolActions Action)
```

AST · строки 64–70

```
66 Если (ParentTool.IsValid() && Cast<ULODManagerTool>(ParentTool))
68   Вызывает Cast<ULODManagerTool>(ParentTool)->RequestAction(Action)
```

<a id="sym-174715"></a>

## UE::Geometry::LODManagerHelper::FMeshLODUtils::HasImportedLOD

Plugins/Editor/MeshLODToolset/Source/MeshLODToolset/Private/Tools/LODManagerTool.cpp, строка 81 · function

```
bool UE::Geometry::LODManagerHelper::FMeshLODUtils::HasImportedLOD(const UStaticMesh & StaticMesh,int32 LODIndex)
```

AST · строки 81–85

```
83 Объявляет — const FMeshDescription* LODMesh = StaticMesh.GetMeshDescription(LODIndex);
84 Возвращает (LODMesh != nullptr)
```

<a id="sym-174716"></a>

## UE::Geometry::LODManagerHelper::FMeshLODUtils::GetImportedLOD

Plugins/Editor/MeshLODToolset/Source/MeshLODToolset/Private/Tools/LODManagerTool.cpp, строка 89 · function

```
TSharedPtr<FDynamicMesh3> UE::Geometry::LODManagerHelper::FMeshLODUtils::GetImportedLOD(const UStaticMesh & StaticMesh,int32 LODIndex)
```

AST · строки 89–104

```
91 Объявляет — TSharedPtr<FDynamicMesh3> Result;
92 Если (FMeshDescription* LODMeshDescription = StaticMesh.GetMeshDescription(LODIndex))
94   Записывает в Result значение MakeShared<FDynamicMesh3>()
96   Объявляет — FMeshBuildSettings LODBuildSettings = StaticMesh.GetSourceModel(LODIndex).BuildSettings;
97   Объявляет — FMeshDescription TmpMeshDescription(*LODMeshDescription);
98   Вызывает UE::MeshDescription::InitializeAutoGeneratedAttributes(TmpMeshDescription, &LODBuildSettings)
100   Объявляет — FMeshDescriptionToDynamicMesh Converter;
101   Вызывает Converter.Convert(&TmpMeshDescription, *Result, true)
103 Возвращает Result
```

<a id="sym-174717"></a>

## UE::Geometry::LODManagerHelper::FMeshLODUtils::HasRenderLOD

Plugins/Editor/MeshLODToolset/Source/MeshLODToolset/Private/Tools/LODManagerTool.cpp, строка 107 · function

```
bool UE::Geometry::LODManagerHelper::FMeshLODUtils::HasRenderLOD(const UStaticMesh & StaticMesh,int32 LODIndex)
```

AST · строки 107–115

```
109 Если (!StaticMesh.HasValidRenderData())
111   Возвращает false
113 Объявляет — const FStaticMeshRenderData* RenderData = StaticMesh.GetRenderData();
114 Возвращает RenderData->LODResources.IsValidIndex(LODIndex)
```

<a id="sym-174718"></a>

## UE::Geometry::LODManagerHelper::FMeshLODUtils::GetRenderLOD

Plugins/Editor/MeshLODToolset/Source/MeshLODToolset/Private/Tools/LODManagerTool.cpp, строка 119 · function

```
TSharedPtr<FDynamicMesh3> UE::Geometry::LODManagerHelper::FMeshLODUtils::GetRenderLOD(const UStaticMesh & StaticMesh,int32 LODIndex)
```

AST · строки 119–133

```
121 Объявляет — TSharedPtr<FDynamicMesh3> Result;
122 Если (!FMeshLODUtils::HasRenderLOD(StaticMesh, LODIndex))
124   Возвращает Result
127 Записывает в Result значение MakeShared<FDynamicMesh3>()
128 Объявляет — const FStaticMeshRenderData* RenderData = StaticMesh.GetRenderData();
129 Объявляет — const FStaticMeshLODResources& LODResource = RenderData->LODResources[LODIndex];
130 Вызывает UE::Conversion::RenderBuffersToDynamicMesh(LODResource.VertexBuffers, LODResource.IndexBuffer, LODResource.Sections, *Result)
132 Возвращает Result
```

<a id="sym-174719"></a>

## UE::Geometry::LODManagerHelper::FMeshLODUtils::HasHiResLOD

Plugins/Editor/MeshLODToolset/Source/MeshLODToolset/Private/Tools/LODManagerTool.cpp, строка 136 · function

```
bool UE::Geometry::LODManagerHelper::FMeshLODUtils::HasHiResLOD(const UStaticMesh & StaticMesh)
```

Возвращает результат StaticMesh.IsHiResMeshDescriptionValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 136–139

```
138 Возвращает StaticMesh.IsHiResMeshDescriptionValid()
```

<a id="sym-174720"></a>

## UE::Geometry::LODManagerHelper::FMeshLODUtils::GetHiResLOD

Plugins/Editor/MeshLODToolset/Source/MeshLODToolset/Private/Tools/LODManagerTool.cpp, строка 142 · function

```
TSharedPtr<FDynamicMesh3> UE::Geometry::LODManagerHelper::FMeshLODUtils::GetHiResLOD(const UStaticMesh & StaticMesh)
```

AST · строки 142–164

```
144 Объявляет — TSharedPtr<FDynamicMesh3> Result;
146 Если (HasHiResLOD(StaticMesh))
149   Если (FMeshDescription* HiResMeshDescription = StaticMesh.GetHiResMeshDescription())
152     Объявляет — FMeshBuildSettings HiResBuildSettings = StaticMesh.GetHiResSourceModel().BuildSettings;
153     Объявляет — FMeshDescription TmpMeshDescription(*HiResMeshDescription);
154     Вызывает UE::MeshDescription::InitializeAutoGeneratedAttributes(TmpMeshDescription, &HiResBuildSettings)
156     Записывает в Result значение MakeShared<FDynamicMesh3>()
157     Объявляет — FMeshDescriptionToDynamicMesh Converter;
158     Вызывает Converter.Convert(&TmpMeshDescription, *Result, true)
163 Возвращает Result
```

<a id="sym-174721"></a>

## UE::Geometry::LODManagerHelper::FMeshLODUtils::GetHiResLODAsRenderData

Plugins/Editor/MeshLODToolset/Source/MeshLODToolset/Private/Tools/LODManagerTool.cpp, строка 167 · function

```
TSharedPtr<FDynamicMesh3> UE::Geometry::LODManagerHelper::FMeshLODUtils::GetHiResLODAsRenderData(const UStaticMesh & StaticMesh,int32 & VertexCount,int32 & TriangleCount)
```

AST · строки 167–199

```
169 Записывает в VertexCount значение -1
170 Записывает в TriangleCount значение -1
172 Объявляет — TSharedPtr<FDynamicMesh3> Result;
174 Если (HasHiResLOD(StaticMesh))
176   Если (FMeshDescription* HiResMeshDescription = StaticMesh.GetHiResMeshDescription())
178     Объявляет — UStaticMesh* TmpStaticMesh = NewObject<UStaticMesh>(GetTransientPackage());
179     Вызывает TmpStaticMesh->AddSourceModel()
180     Если (FMeshDescription* LOD0MeshDescription = TmpStaticMesh->CreateMeshDescription(0))
182       Записывает в *LOD0MeshDescription значение *HiResMeshDescription
183       Вызывает TmpStaticMesh->CommitMeshDescription(0)
184       Вызывает TmpStaticMesh->PostEditChange()
186       Записывает в Result значение MakeShared<FDynamicMesh3>()
187       Объявляет — const FStaticMeshRenderData* RenderData = TmpStaticMesh->GetRenderData();
188       Объявляет — const FStaticMeshLODResources& LODResource = RenderData->LODResources[0];
190       Записывает в VertexCount значение LODResource.VertexBuffers.PositionVertexBuffer.GetNumVertices()
191       Записывает в TriangleCount значение LODResource.IndexBuffer.GetNumIndices() / 3
193       Вызывает UE::Conversion::RenderBuffersToDynamicMesh(LODResource.VertexBuffers, LODResource.IndexBuffer, LODResource.Sections, *Result)
198 Возвращает Result
```

<a id="sym-174722"></a>

## UE::Geometry::LODManagerHelper::FDynamicMeshLODCache::FMeshElementInfo::IsValid

Plugins/Editor/MeshLODToolset/Source/MeshLODToolset/Private/Tools/LODManagerTool.cpp, строка 213 · function

```
bool UE::Geometry::LODManagerHelper::FDynamicMeshLODCache::FMeshElementInfo::IsValid() const
```

AST · строки 213–213

```
213 Возвращает !(VertexCount == -1 || TriangleCount == -1)
```

<a id="sym-174723"></a>

## UE::Geometry::LODManagerHelper::FDynamicMeshLODCache::FDynamicMeshLODCache

Plugins/Editor/MeshLODToolset/Source/MeshLODToolset/Private/Tools/LODManagerTool.cpp, строка 217 · function

```
UE::Geometry::LODManagerHelper::FDynamicMeshLODCache::FDynamicMeshLODCache(UStaticMesh & StaticMeshIn)
```

AST · строки 217–222

```
218 Инициализирует — : StaticMesh(&StaticMeshIn)
220 Записывает в MaxLOD значение StaticMesh->GetNumSourceModels()
221 Вызывает ResetLODMeshInfo()
```

<a id="sym-174724"></a>

## UE::Geometry::LODManagerHelper::FDynamicMeshLODCache::ResetLODMeshInfo

Plugins/Editor/MeshLODToolset/Source/MeshLODToolset/Private/Tools/LODManagerTool.cpp, строка 225 · function

```
void UE::Geometry::LODManagerHelper::FDynamicMeshLODCache::ResetLODMeshInfo()
```

AST · строки 225–266

```
227 Вызывает LODToMeshInfo.Reset()
228 Вызывает RenderLODToMeshInfo.Reset()
231 Объявляет — int32 NumSourceModels = StaticMesh->GetNumSourceModels();
232 Цикл — for (int32 si = 0; si < NumSourceModels; ++si)
235   Если (FMeshDescription* LODMesh = StaticMesh->GetMeshDescription(si))
237     Объявляет — FMeshElementInfo LODMeshInfo = { LODMesh->Vertices().Num(), LODMesh->Triangles().Num() };
239     Объявляет — TTuple<int32, FMeshElementInfo> KeyValuePair = {si, LODMeshInfo};
240     Вызывает LODToMeshInfo.Add(KeyValuePair)
245 Если (StaticMesh->HasValidRenderData())
247   Объявляет — const FStaticMeshRenderData* RenderData = StaticMesh->GetRenderData();
248   Объявляет — int NumRenderLODs = RenderData->LODResources.Num();
249   Цикл — for (int32 ri = 0; ri < NumRenderLODs; ++ri)
251     Объявляет — const FStaticMeshLODResources& LODResource = RenderData->LODResources[ri];
253     Объявляет — FMeshElementInfo LODMeshInfo;
254     Записывает в LODMeshInfo.VertexCount значение LODResource.VertexBuffers.PositionVertexBuffer.GetNumVertices()
255     Записывает в LODMeshInfo.TriangleCount значение LODResource.IndexBuffer.GetNumIndices() / 3
256     Объявляет — TTuple<int32, FMeshElementInfo> KeyValuePair = { ri, LODMeshInfo };
257     Вызывает RenderLODToMeshInfo.Add(KeyValuePair)
261 Если (HasHiResLOD())
263   Объявляет — const FMeshDescription* HiResMesh = StaticMesh->GetHiResMeshDescription();
264   Записывает в HiResMeshInfo значение { HiResMesh->Vertices().Num(), HiResMesh->Triangles().Num() }
```

<a id="sym-174725"></a>

## UE::Geometry::LODManagerHelper::FDynamicMeshLODCache::HasImportedLOD

Plugins/Editor/MeshLODToolset/Source/MeshLODToolset/Private/Tools/LODManagerTool.cpp, строка 271 · function

```
bool UE::Geometry::LODManagerHelper::FDynamicMeshLODCache::HasImportedLOD(int32 LODIndex) const
```

Возвращает результат FMeshLODUtils::HasImportedLOD с аргументами *StaticMesh, LODIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 271–274

```
273 Возвращает FMeshLODUtils::HasImportedLOD(*StaticMesh, LODIndex)
```

<a id="sym-174726"></a>

## UE::Geometry::LODManagerHelper::FDynamicMeshLODCache::GetLODMeshElementInfo

Plugins/Editor/MeshLODToolset/Source/MeshLODToolset/Private/Tools/LODManagerTool.cpp, строка 276 · function

```
FMeshElementInfo UE::Geometry::LODManagerHelper::FDynamicMeshLODCache::GetLODMeshElementInfo(int32 LODIndex) const
```

AST · строки 276–283

```
278 Если (LODToMeshInfo.Contains(LODIndex))
280   Возвращает LODToMeshInfo[LODIndex]
282 Возвращает FMeshElementInfo()
```

<a id="sym-174727"></a>

## UE::Geometry::LODManagerHelper::FDynamicMeshLODCache::GetImportedLOD

Plugins/Editor/MeshLODToolset/Source/MeshLODToolset/Private/Tools/LODManagerTool.cpp, строка 287 · function

```
TSharedPtr<FDynamicMesh3> UE::Geometry::LODManagerHelper::FDynamicMeshLODCache::GetImportedLOD(int32 LODIndex)
```

AST · строки 287–311

```
289 Объявляет — TSharedPtr<FDynamicMesh3> Result;
290 Если (!HasImportedLOD(LODIndex))
292   Возвращает Result
295 Если (!LODToDynamicMesh.Contains(LODIndex))
298   Записывает в Result значение FMeshLODUtils::GetImportedLOD(*StaticMesh, LODIndex)
299   Если (Result.IsValid())
301     Вызывает LODToDynamicMesh.Add(LODIndex, Result)
305 Если (LODToDynamicMesh.Contains(LODIndex))
307   Записывает в Result значение LODToDynamicMesh[LODIndex]
310 Возвращает Result
```

<a id="sym-174728"></a>

## UE::Geometry::LODManagerHelper::FDynamicMeshLODCache::HasHiResLOD

Plugins/Editor/MeshLODToolset/Source/MeshLODToolset/Private/Tools/LODManagerTool.cpp, строка 314 · function

```
bool UE::Geometry::LODManagerHelper::FDynamicMeshLODCache::HasHiResLOD() const
```

Возвращает результат FMeshLODUtils::HasHiResLOD с аргументами *StaticMesh. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 314–317

```
316 Возвращает FMeshLODUtils::HasHiResLOD(*StaticMesh)
```

<a id="sym-174729"></a>

## UE::Geometry::LODManagerHelper::FDynamicMeshLODCache::GetHiResMeshInfo

Plugins/Editor/MeshLODToolset/Source/MeshLODToolset/Private/Tools/LODManagerTool.cpp, строка 319 · function

```
const FMeshElementInfo & UE::Geometry::LODManagerHelper::FDynamicMeshLODCache::GetHiResMeshInfo() const
```

Границы Ctags · строки 319–322

```
321 Возвращает HiResMeshInfo
```

<a id="sym-174730"></a>

## UE::Geometry::LODManagerHelper::FDynamicMeshLODCache::GetHiResLOD

Plugins/Editor/MeshLODToolset/Source/MeshLODToolset/Private/Tools/LODManagerTool.cpp, строка 324 · function

```
TSharedPtr<FDynamicMesh3> UE::Geometry::LODManagerHelper::FDynamicMeshLODCache::GetHiResLOD()
```

AST · строки 324–332

```
326 Если (!HiResDynamicMesh)
328   Записывает в HiResDynamicMesh значение FMeshLODUtils::GetHiResLOD(*StaticMesh)
331 Возвращает HiResDynamicMesh
```

<a id="sym-174731"></a>

## UE::Geometry::LODManagerHelper::FDynamicMeshLODCache::HasRenderLOD

Plugins/Editor/MeshLODToolset/Source/MeshLODToolset/Private/Tools/LODManagerTool.cpp, строка 335 · function

```
bool UE::Geometry::LODManagerHelper::FDynamicMeshLODCache::HasRenderLOD(int32 LODIndex) const
```

Возвращает результат FMeshLODUtils::HasRenderLOD с аргументами *StaticMesh, LODIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 335–338

```
337 Возвращает FMeshLODUtils::HasRenderLOD(*StaticMesh, LODIndex)
```

<a id="sym-174732"></a>

## UE::Geometry::LODManagerHelper::FDynamicMeshLODCache::GetRenderLODMeshInfo

Plugins/Editor/MeshLODToolset/Source/MeshLODToolset/Private/Tools/LODManagerTool.cpp, строка 341 · function

```
FMeshElementInfo UE::Geometry::LODManagerHelper::FDynamicMeshLODCache::GetRenderLODMeshInfo(int32 LODIndex) const
```

AST · строки 341–349

```
343 Если (RenderLODToMeshInfo.Contains(LODIndex))
345   Возвращает RenderLODToMeshInfo[LODIndex]
348 Возвращает FMeshElementInfo()
```

<a id="sym-174733"></a>

## UE::Geometry::LODManagerHelper::FDynamicMeshLODCache::GetRenderLOD

Plugins/Editor/MeshLODToolset/Source/MeshLODToolset/Private/Tools/LODManagerTool.cpp, строка 352 · function

```
TSharedPtr<FDynamicMesh3> UE::Geometry::LODManagerHelper::FDynamicMeshLODCache::GetRenderLOD(int32 LODIndex)
```

AST · строки 352–377

```
354 Объявляет — TSharedPtr<FDynamicMesh3> Result;
356 Если (!HasRenderLOD(LODIndex))
358   Возвращает Result
361 Если (!RenderLODToDynamicMesh.Contains(LODIndex))
363   Записывает в Result значение FMeshLODUtils::GetRenderLOD(*StaticMesh, LODIndex)
365   Если (Result.IsValid())
367     Вызывает RenderLODToDynamicMesh.Add(LODIndex, Result)
371 Если (RenderLODToDynamicMesh.Contains(LODIndex))
373   Записывает в Result значение RenderLODToDynamicMesh[LODIndex]
376 Возвращает Result
```

<a id="sym-174734"></a>

## UE::Geometry::LODManagerHelper::FDynamicMeshLODCache::GetHiResLODAsRenderData

Plugins/Editor/MeshLODToolset/Source/MeshLODToolset/Private/Tools/LODManagerTool.cpp, строка 381 · function

```
TSharedPtr<FDynamicMesh3> UE::Geometry::LODManagerHelper::FDynamicMeshLODCache::GetHiResLODAsRenderData()
```

AST · строки 381–389

```
383 Если (!HiResRenderDynamicMesh)
385   Записывает в HiResRenderDynamicMesh значение FMeshLODUtils::GetHiResLODAsRenderData(*StaticMesh, HiResRenderMeshInfo.VertexCount, HiResRenderMeshInfo.TriangleCount)
388 Возвращает HiResRenderDynamicMesh
```

<a id="sym-174735"></a>

## UE::Geometry::LODManagerHelper::FDynamicMeshLODCache::GetHiResLODAsRenderDataMeshInfo

Plugins/Editor/MeshLODToolset/Source/MeshLODToolset/Private/Tools/LODManagerTool.cpp, строка 392 · function

```
FMeshElementInfo UE::Geometry::LODManagerHelper::FDynamicMeshLODCache::GetHiResLODAsRenderDataMeshInfo()
```

AST · строки 392–401

```
394 Если (!HiResRenderMeshInfo.IsValid() && HasHiResLOD())
397   Вызывает GetHiResLODAsRenderData()
400 Возвращает HiResRenderMeshInfo
```

<a id="sym-174736"></a>

## UE::Geometry::LODManagerHelper::FProxyLODState::FImportedLODId::FImportedLODId

Plugins/Editor/MeshLODToolset/Source/MeshLODToolset/Private/Tools/LODManagerTool.cpp, строка 435 · function

```
UE::Geometry::LODManagerHelper::FProxyLODState::FImportedLODId::FImportedLODId()
```

AST · строки 435–435

```
435 Инициализирует — : SrcLODIndex(-2)
435 Пустое тело функции.
```

<a id="sym-174737"></a>

## UE::Geometry::LODManagerHelper::FProxyLODState::FImportedLODId::IsValid

Plugins/Editor/MeshLODToolset/Source/MeshLODToolset/Private/Tools/LODManagerTool.cpp, строка 439 · function

```
bool UE::Geometry::LODManagerHelper::FProxyLODState::FImportedLODId::IsValid() const
```

Результат определяет оператор > для левого операнда SrcLODIndex и правого операнда -2.

AST · строки 439–439

```
439 Возвращает SrcLODIndex > -2
```

<a id="sym-174738"></a>

## UE::Geometry::LODManagerHelper::FProxyLODState::FImportedLODId::IsHighRes

Plugins/Editor/MeshLODToolset/Source/MeshLODToolset/Private/Tools/LODManagerTool.cpp, строка 440 · function

```
bool UE::Geometry::LODManagerHelper::FProxyLODState::FImportedLODId::IsHighRes() const
```

Результат определяет оператор == для левого операнда SrcLODIndex и правого операнда -1.

AST · строки 440–440

```
440 Возвращает SrcLODIndex == -1
```

<a id="sym-174739"></a>

## UE::Geometry::LODManagerHelper::FProxyLODState::FImportedLODId::Reset

Plugins/Editor/MeshLODToolset/Source/MeshLODToolset/Private/Tools/LODManagerTool.cpp, строка 441 · function

```
void UE::Geometry::LODManagerHelper::FProxyLODState::FImportedLODId::Reset()
```

Выполняет присваивание SrcLODIndex из -2. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 441–444

```
443 Записывает в SrcLODIndex значение -2
```

<a id="sym-174740"></a>

## UE::Geometry::LODManagerHelper::FProxyLODState::FImportedLODId::operator ==

Plugins/Editor/MeshLODToolset/Source/MeshLODToolset/Private/Tools/LODManagerTool.cpp, строка 446 · function

```
bool UE::Geometry::LODManagerHelper::FProxyLODState::FImportedLODId::operator ==(const FImportedLODId & Other) const
```

AST · строки 446–449

```
448 Возвращает (SrcLODIndex == Other.SrcLODIndex)
```

<a id="sym-174741"></a>

## UE::Geometry::LODManagerHelper::FProxyLODState::FProxyLODState

Plugins/Editor/MeshLODToolset/Source/MeshLODToolset/Private/Tools/LODManagerTool.cpp, строка 453 · function

```
UE::Geometry::LODManagerHelper::FProxyLODState::FProxyLODState()
```

AST · строки 453–453

```
453 Пустое тело функции.
```

<a id="sym-174742"></a>

## UE::Geometry::LODManagerHelper::FProxyLODState::FProxyLODState

Plugins/Editor/MeshLODToolset/Source/MeshLODToolset/Private/Tools/LODManagerTool.cpp, строка 455 · function

```
UE::Geometry::LODManagerHelper::FProxyLODState::FProxyLODState(const UStaticMesh & StaticMesh)
```

Передаёт управление Reset с аргументами StaticMesh. Сам вызов записан как отдельная инструкция.

AST · строки 455–458

```
457 Вызывает Reset(StaticMesh)
```

<a id="sym-174743"></a>

## UE::Geometry::LODManagerHelper::FProxyLODState::Reset

Plugins/Editor/MeshLODToolset/Source/MeshLODToolset/Private/Tools/LODManagerTool.cpp, строка 461 · function

```
void UE::Geometry::LODManagerHelper::FProxyLODState::Reset()
```

AST · строки 461–465

```
463 Вызывает HiRes.Reset()
464 Вызывает LODs.Reset()
```

<a id="sym-174744"></a>

## UE::Geometry::LODManagerHelper::FProxyLODState::Reset

Plugins/Editor/MeshLODToolset/Source/MeshLODToolset/Private/Tools/LODManagerTool.cpp, строка 468 · function

```
void UE::Geometry::LODManagerHelper::FProxyLODState::Reset(const UStaticMesh & StaticMesh)
```

AST · строки 468–484

```
470 Вызывает Reset()
472 Если (StaticMesh.IsHiResMeshDescriptionValid())
474   Записывает в HiRes.SrcLODIndex значение -1
477 Объявляет — int32 NumSourceModels = StaticMesh.GetNumSourceModels();
478 Вызывает LODs.SetNum(NumSourceModels)
479 Цикл — for (int i = 0; i < NumSourceModels; ++i)
481   Объявляет — EMeshLODIdentifier LOD = (i < 8) ? static_cast<EMeshLODIdentifier>(i) : EMeshLODIdentifier::LOD7;
482   Записывает в LODs[i].SrcLODIndex значение i
```

<a id="sym-174745"></a>

## UE::Geometry::LODManagerHelper::FProxyLODState::DeleteHiResSourceModel

Plugins/Editor/MeshLODToolset/Source/MeshLODToolset/Private/Tools/LODManagerTool.cpp, строка 486 · function

```
void UE::Geometry::LODManagerHelper::FProxyLODState::DeleteHiResSourceModel()
```

Передаёт управление HiRes.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 486–489

```
488 Вызывает HiRes.Reset()
```

<a id="sym-174746"></a>

## UE::Geometry::LODManagerHelper::FProxyLODState::MoveHiResToLOD0

Plugins/Editor/MeshLODToolset/Source/MeshLODToolset/Private/Tools/LODManagerTool.cpp, строка 491 · function

```
void UE::Geometry::LODManagerHelper::FProxyLODState::MoveHiResToLOD0()
```

AST · строки 491–498

```
493 Если (HiRes.IsValid())
495   Записывает в LODs[0] значение HiRes
496   Вызывает HiRes.Reset()
```

<a id="sym-174747"></a>

## UE::Geometry::LODManagerHelper::FProxyLODState::HasHiResAsLOD0

Plugins/Editor/MeshLODToolset/Source/MeshLODToolset/Private/Tools/LODManagerTool.cpp, строка 500 · function

```
bool UE::Geometry::LODManagerHelper::FProxyLODState::HasHiResAsLOD0() const
```

AST · строки 500–503

```
502 Возвращает !HiRes.IsValid() && LODs.IsValidIndex(0) && LODs[0].IsHighRes()
```

<a id="sym-174748"></a>

## UE::Geometry::LODManagerHelper::FProxyLODState::IsInSync

Plugins/Editor/MeshLODToolset/Source/MeshLODToolset/Private/Tools/LODManagerTool.cpp, строка 507 · function

```
bool UE::Geometry::LODManagerHelper::FProxyLODState::IsInSync(const UStaticMesh & StaticMesh) const
```

AST · строки 507–524

```
509 Если (DeletedMaterialIndices.IsEmpty())
511   Если (StaticMesh.IsHiResMeshDescriptionValid() == HiRes.IsValid())
513     Объявляет — bool IsSame = true;
514     Объявляет — int32 NumSourceModels = StaticMesh.GetNumSourceModels();
515     Цикл — for (int i = 0; i < NumSourceModels; ++i)
517       Объявляет — EMeshLODIdentifier LOD = (i < 8) ? static_cast<EMeshLODIdentifier>(i) : EMeshLODIdentifier::LOD7;
518       Записывает в IsSame значение IsSame && (LODs[i].SrcLODIndex == i)
520     Возвращает IsSame
523 Возвращает false
```

<a id="sym-174749"></a>

## UE::Geometry::LODManagerHelper::FProxyLODState::ModifyStaticMesh

Plugins/Editor/MeshLODToolset/Source/MeshLODToolset/Private/Tools/LODManagerTool.cpp, строка 529 · function

```
bool UE::Geometry::LODManagerHelper::FProxyLODState::ModifyStaticMesh(UStaticMesh & StaticMesh)
```

AST · строки 529–626

```
531 Если (IsInSync(StaticMesh))
533   Возвращает false
536 Объявляет — const bool bDeleteMaterials = ( DeletedMaterialIndices.Num() > 0 );
537 Объявляет — bool bUpdatedLOD0 = false;
539 Объявляет — TArray<FStaticMaterial> NewMaterialSet;
540 Объявляет — TMap<FPolygonGroupID, FPolygonGroupID> RemapPolygonGroups;
542 Если (bDeleteMaterials)
544   Объявляет — const TArray<FStaticMaterial>& CurrentMaterialSet = StaticMesh.GetStaticMaterials();
545   Объявляет — const int32 NumMaterials = CurrentMaterialSet.Num();
546   Объявляет — TArray<int32> MaterialIDMap;
547   Вызывает MaterialIDMap.Init(-1, NumMaterials)
548   Цикл — for (int32 k = 0; k < NumMaterials; ++k)
550     Если (!DeletedMaterialIndices.Contains(k))
552       Записывает в MaterialIDMap[k] значение NewMaterialSet.Num()
553       Вызывает RemapPolygonGroups.Add(FPolygonGroupID(k), FPolygonGroupID(MaterialIDMap[k]))
554       Вызывает NewMaterialSet.Add(CurrentMaterialSet[k])
559 Вызывает StaticMesh.Modify()
562 Если (StaticMesh.IsHiResMeshDescriptionValid() && !HiRes.IsValid())
565   Вызывает StaticMesh.ModifyHiResMeshDescription()
567   Объявляет — bool bHiResMoved = (LODs[0].IsHighRes());
569   Если (bHiResMoved)
571     Объявляет — FMeshDescription* HiResMeshDescription = StaticMesh.GetHiResMeshDescription();
573     Вызывает StaticMesh.ModifyMeshDescription(0)
574     Объявляет — FMeshDescription* LOD0MeshDescription = StaticMesh.GetMeshDescription(0);
575     Записывает в *LOD0MeshDescription значение *HiResMeshDescription
576     Если (bDeleteMaterials)
578       Вызывает LOD0MeshDescription->RemapPolygonGroups(RemapPolygonGroups)
580     Вызывает StaticMesh.CommitMeshDescription(0)
582     Записывает в bUpdatedLOD0 значение true
585   Вызывает StaticMesh.ClearHiResMeshDescription()
586   Вызывает StaticMesh.CommitHiResMeshDescription()
590 Если (bDeleteMaterials)
593   Записывает в StaticMesh.GetStaticMaterials() значение NewMaterialSet
597   Если (HiRes.IsValid())
599     Вызывает StaticMesh.ModifyHiResMeshDescription()
600     Объявляет — FMeshDescription* HiResMeshDescription = StaticMesh.GetHiResMeshDescription();
601     Вызывает HiResMeshDescription->RemapPolygonGroups(RemapPolygonGroups)
602     Вызывает StaticMesh.CommitHiResMeshDescription()
605   Объявляет — const int32 kStart = (bUpdatedLOD0 == false) ? 0 : 1;
608   Цикл — for (int32 k = kStart; k < StaticMesh.GetNumSourceModels(); ++k)
610     Если (StaticMesh.IsSourceModelValid(k))
612       Если (FMeshDescription* Mesh = StaticMesh.GetMeshDescription(k))
614         Вызывает StaticMesh.ModifyMeshDescription(k)
615         Вызывает Mesh->RemapPolygonGroups(RemapPolygonGroups)
616         Вызывает StaticMesh.CommitMeshDescription(k)
623 Возвращает true
```

<a id="sym-174750"></a>

## UE::Geometry::LODManagerHelper::FLODManagerToolChange::FLODManagerToolChange

Plugins/Editor/MeshLODToolset/Source/MeshLODToolset/Private/Tools/LODManagerTool.cpp, строка 644 · function

```
UE::Geometry::LODManagerHelper::FLODManagerToolChange::FLODManagerToolChange(const FText & ChangeDescription)
```

AST · строки 644–646

```
645 Инициализирует — :Description(ChangeDescription)
646 Пустое тело функции.
```

<a id="sym-174751"></a>

## UE::Geometry::LODManagerHelper::FLODManagerToolChange::Apply

Plugins/Editor/MeshLODToolset/Source/MeshLODToolset/Private/Tools/LODManagerTool.cpp, строка 652 · function

```
void UE::Geometry::LODManagerHelper::FLODManagerToolChange::Apply(UObject * Object)
```

AST · строки 652–656

```
654 Объявляет — ULODManagerTool* ChangeTarget = CastChecked<ULODManagerTool>(Object);
655 Вызывает ChangeTarget->ApplyChange(this, false)
```

<a id="sym-174752"></a>

## UE::Geometry::LODManagerHelper::FLODManagerToolChange::Revert

Plugins/Editor/MeshLODToolset/Source/MeshLODToolset/Private/Tools/LODManagerTool.cpp, строка 659 · function

```
void UE::Geometry::LODManagerHelper::FLODManagerToolChange::Revert(UObject * Object)
```

AST · строки 659–663

```
661 Объявляет — ULODManagerTool* ChangeTarget = CastChecked<ULODManagerTool>(Object);
662 Вызывает ChangeTarget->ApplyChange(this, true)
```

<a id="sym-174753"></a>

## UE::Geometry::LODManagerHelper::FLODManagerToolChange::ToString

Plugins/Editor/MeshLODToolset/Source/MeshLODToolset/Private/Tools/LODManagerTool.cpp, строка 666 · function

```
FString UE::Geometry::LODManagerHelper::FLODManagerToolChange::ToString() const
```

AST · строки 666–669

```
668 Возвращает (Description.IsEmpty()) ? FString(TEXT("LODManager Change")) : Description.ToString()
```

<a id="sym-174754"></a>

## ULODManagerTool::ULODManagerTool

Plugins/Editor/MeshLODToolset/Source/MeshLODToolset/Private/Tools/LODManagerTool.cpp, строка 678 · function

```
ULODManagerTool::ULODManagerTool()
```

AST · строки 678–680

```
679 Пустое тело функции.
```

<a id="sym-174755"></a>

## ULODManagerTool::Setup

Plugins/Editor/MeshLODToolset/Source/MeshLODToolset/Private/Tools/LODManagerTool.cpp, строка 683 · function

```
void ULODManagerTool::Setup()
```

AST · строки 683–750

```
685 Вызывает UInteractiveTool::Setup()
687 Если (! ensure(Targets.Num() == 1) )
689   Завершает вызов без значения
692 Объявляет — UStaticMesh* StaticMesh = nullptr;
693 Если (UStaticMeshComponent* StaticMeshComponent = Cast<UStaticMeshComponent>(UE::ToolTarget::GetTargetComponent(Targets[0])))
695   Записывает в StaticMesh значение StaticMeshComponent->GetStaticMesh()
696   Если (StaticMesh)
698     Вызывает UE::ToolTarget::HideSourceObject(Targets[0])
700     Записывает в ProxyLODState значение MakeUnique<UE::Geometry::LODManagerHelper::FProxyLODState>(*StaticMesh)
701     Записывает в DynamicMeshCache значение MakeUnique<UE::Geometry::LODManagerHelper::FDynamicMeshLODCache>(*StaticMesh)
705 Объявляет — const bool bHasHiRes = (StaticMesh) ? StaticMesh->IsHiResMeshDescriptionValid() : false;
706 Записывает в LODPreviewProperties значение NewObject<ULODManagerPreviewLODProperties>(this)
707 Вызывает AddToolPropertySource(LODPreviewProperties)
709 Вызывает UpdateLODNames()
710 Объявляет — const int32 DefaultNameIndex = (bHasHiRes) ? 1 : 0;
712 Записывает в LODPreviewProperties->VisibleLOD значение LODPreviewProperties->LODNamesList[DefaultNameIndex]
713 Вызывает LODPreviewProperties->WatchProperty(LODPreviewProperties->VisibleLOD, [this](FString NewLOD) { bPreviewLODValid = false; })
714 Вызывает LODPreviewProperties->WatchProperty(LODPreviewProperties->bShowSeams, [this](bool bNewValue) { bPreviewLODValid = false; })
716 Записывает в LODPreview значение NewObject<UPreviewMesh>(this)
717 Вызывает LODPreview->CreateInWorld(GetTargetWorld(), (FTransform)UE::ToolTarget::GetLocalToWorldTransform(Targets[0]))
718 Вызывает LODPreview->SetTangentsMode(EDynamicMeshComponentTangentsMode::ExternallyProvided)
719 Вызывает LODPreview->SetVisible(false)
721 Записывает в LODPreviewLines значение NewObject<UPreviewGeometry>(this)
722 Вызывает LODPreviewLines->CreateInWorld(GetTargetWorld(), (FTransform)UE::ToolTarget::GetLocalToWorldTransform(Targets[0]))
724 Объявляет — FComponentMaterialSet MaterialSet = UE::ToolTarget::GetMaterialSet(Targets[0]);
725 Вызывает LODPreview->SetMaterials(MaterialSet.Materials)
727 Записывает в bLODInfoValid значение false
730 Если (bHasHiRes)
732   Записывает в HiResSourceModelActions значение NewObject<ULODManagerHiResSourceModelActions>(this)
733   Вызывает HiResSourceModelActions->Initialize(this)
734   Вызывает AddToolPropertySource(HiResSourceModelActions)
738 Записывает в MaterialActions значение NewObject<ULODManagerMaterialActions>(this)
739 Вызывает MaterialActions->Initialize(this)
740 Вызывает AddToolPropertySource(MaterialActions)
742 Записывает в LODInfoProperties значение NewObject<ULODManagerLODProperties>(this)
743 Вызывает AddToolPropertySource(LODInfoProperties)
744 Записывает в bLODInfoValid значение false
746 Вызывает SetToolDisplayName(LOCTEXT("ToolName", "Manage LODs"))
747 Вызывает GetToolManager()->DisplayMessage( LOCTEXT("OnStartTool", "Inspect and Modify LODs of a StaticMesh Asset"), EToolMessageLevel::UserNotification)
```

<a id="sym-174756"></a>

## ULODManagerTool::Setup::__anon653d35090102

Plugins/Editor/MeshLODToolset/Source/MeshLODToolset/Private/Tools/LODManagerTool.cpp, строка 713 · function

```
ULODManagerTool::Setup::__anon653d35090102(FString NewLOD)
```

Лямбда AST · строки 713–713

```
713 Захват лямбды — [this]
713 Записывает в bPreviewLODValid значение false
```

<a id="sym-174757"></a>

## ULODManagerTool::Setup::__anon653d35090202

Plugins/Editor/MeshLODToolset/Source/MeshLODToolset/Private/Tools/LODManagerTool.cpp, строка 714 · function

```
ULODManagerTool::Setup::__anon653d35090202(bool bNewValue)
```

Лямбда AST · строки 714–714

```
714 Захват лямбды — [this]
714 Записывает в bPreviewLODValid значение false
```

<a id="sym-174758"></a>

## ULODManagerTool::ApplyChange

Plugins/Editor/MeshLODToolset/Source/MeshLODToolset/Private/Tools/LODManagerTool.cpp, строка 753 · function

```
void ULODManagerTool::ApplyChange(const UE::Geometry::LODManagerHelper::FLODManagerToolChange * Change,bool bRevert)
```

AST с фрагментами · строки 753–764

```
755 Вызывает check(ProxyLODState)
756 Если (!bRevert)
758   Записывает в *ProxyLODState значение Change->NewMeshLODState
760 Иначе
762   Записывает в *ProxyLODState значение Change->OldMeshLODState
```

<a id="sym-174759"></a>

## ULODManagerTool::BeginChange

Plugins/Editor/MeshLODToolset/Source/MeshLODToolset/Private/Tools/LODManagerTool.cpp, строка 767 · function

```
void ULODManagerTool::BeginChange(FText TransactionName)
```

AST · строки 767–774

```
769 Если (!ActiveChange.IsValid())
771   Записывает в ActiveChange значение MakeUnique< UE::Geometry::LODManagerHelper::FLODManagerToolChange >(TransactionName)
772   Записывает в ActiveChange->OldMeshLODState значение *ProxyLODState
```

<a id="sym-174760"></a>

## ULODManagerTool::EndChange

Plugins/Editor/MeshLODToolset/Source/MeshLODToolset/Private/Tools/LODManagerTool.cpp, строка 777 · function

```
void ULODManagerTool::EndChange()
```

AST · строки 777–785

```
779 Если (ActiveChange.IsValid())
781   Записывает в ActiveChange->NewMeshLODState значение *ProxyLODState
782   Объявляет — const FText& TransactionName = ActiveChange->Description;
783   Вызывает GetToolManager()->EmitObjectChange(this, MoveTemp(ActiveChange), TransactionName)
```

<a id="sym-174761"></a>

## ULODManagerTool::OnShutdown

Plugins/Editor/MeshLODToolset/Source/MeshLODToolset/Private/Tools/LODManagerTool.cpp, строка 787 · function

```
void ULODManagerTool::OnShutdown(EToolShutdownType ShutdownType)
```

AST · строки 787–816

```
789 Если (LODPreview)
791   Вызывает LODPreview->Disconnect()
792   Вызывает LODPreviewLines->Disconnect()
795 Цикл — for (int32 ComponentIdx = 0; ComponentIdx < Targets.Num(); ComponentIdx++)
797   Вызывает UE::ToolTarget::ShowSourceObject(Targets[ComponentIdx])
800 Если (UStaticMesh* StaticMesh = GetSingleStaticMesh())
802   Если (ShutdownType == EToolShutdownType::Accept)
805     Вызывает GetToolManager()->BeginUndoTransaction(LOCTEXT("AcceptLODManager", "Accept LOD Manager"))
806     Объявляет — bool bModifiedMesh = ProxyLODState->ModifyStaticMesh(*StaticMesh);
809     Если (bModifiedMesh)
811       Вызывает StaticMesh->PostEditChange()
813     Вызывает GetToolManager()->EndUndoTransaction()
```

<a id="sym-174762"></a>

## ULODManagerTool::RequestAction

Plugins/Editor/MeshLODToolset/Source/MeshLODToolset/Private/Tools/LODManagerTool.cpp, строка 820 · function

```
void ULODManagerTool::RequestAction(ELODManagerToolActions ActionType)
```

AST · строки 820–826

```
822 Если (PendingAction == ELODManagerToolActions::NoAction)
824   Записывает в PendingAction значение ActionType
```

<a id="sym-174763"></a>

## ULODManagerTool::OnTick

Plugins/Editor/MeshLODToolset/Source/MeshLODToolset/Private/Tools/LODManagerTool.cpp, строка 830 · function

```
void ULODManagerTool::OnTick(float DeltaTime)
```

AST · строки 830–881

```
832 Выбор ветви — switch (PendingAction)
834   Ветка ELODManagerToolActions::DeleteHiResSourceModel
835     Вызывает DeleteHiResSourceModel()
836     Выходит из ближайшего цикла или switch — break;
838   Ветка ELODManagerToolActions::MoveHiResToLOD0
839     Вызывает MoveHiResToLOD0()
840     Выходит из ближайшего цикла или switch — break;
842   Ветка ELODManagerToolActions::RemoveUnreferencedMaterials
843     Вызывает RemoveUnreferencedMaterials()
844     Выходит из ближайшего цикла или switch — break;
846 Записывает в PendingAction значение ELODManagerToolActions::NoAction
849 Объявляет — bool IsLODInfoDirty = [&, this] { UStaticMesh* StaticMesh = GetSingleStaticMesh(); if (!StaticMesh || !LODInfoProperties || !ProxyLODState) { return false; } // have we changed the number of materials const int32 NumDeletedMaterials = ProxyLODState->DeletedMaterialIndices.Num(); const int32 CurrentNumMaterial = StaticMesh->GetStaticMaterials().Num() - NumDeletedMaterials; const int32 DisplayedNumMaterials = LODInfoProperties->Materials.Num(); bool bDirty = (DisplayedNumMaterials != CurrentNumMaterial); // what about hi-res mesh? bDirty = bDirty || (ProxyLODState->HiRes.IsValid() ? LODInfoProperties->HiResSource.Num() == 0 : LODInfoProperties->HiResSource.Num() != 0); return bDirty; }();
870 Записывает в bLODInfoValid значение bLODInfoValid && !IsLODInfoDirty
872 Если (bLODInfoValid == false)
874   Вызывает UpdateLODInfo()
877 Если (bPreviewLODValid == false)
879   Вызывает UpdatePreviewLOD()
```

<a id="sym-174764"></a>

## ULODManagerTool::OnTick::__anon653d35090302

Plugins/Editor/MeshLODToolset/Source/MeshLODToolset/Private/Tools/LODManagerTool.cpp, строка 850 · function

```
ULODManagerTool::OnTick::__anon653d35090302
```

Лямбда AST · строки 850–868

```
849 Захват лямбды — [&, this]
851 Объявляет — UStaticMesh* StaticMesh = GetSingleStaticMesh();
852 Если (!StaticMesh || !LODInfoProperties || !ProxyLODState)
854   Возвращает false
858 Объявляет — const int32 NumDeletedMaterials = ProxyLODState->DeletedMaterialIndices.Num();
859 Объявляет — const int32 CurrentNumMaterial = StaticMesh->GetStaticMaterials().Num() - NumDeletedMaterials;
860 Объявляет — const int32 DisplayedNumMaterials = LODInfoProperties->Materials.Num();
862 Объявляет — bool bDirty = (DisplayedNumMaterials != CurrentNumMaterial);
865 Записывает в bDirty значение bDirty || (ProxyLODState->HiRes.IsValid() ? LODInfoProperties->HiResSource.Num() == 0 : LODInfoProperties->HiResSource.Num() != 0)
867 Возвращает bDirty
```

<a id="sym-174765"></a>

## ULODManagerTool::GetSingleStaticMesh

Plugins/Editor/MeshLODToolset/Source/MeshLODToolset/Private/Tools/LODManagerTool.cpp, строка 885 · function

```
UStaticMesh * ULODManagerTool::GetSingleStaticMesh()
```

AST · строки 885–899

```
887 Если (Targets.Num() > 1)
889   Возвращает nullptr
891 Объявляет — UStaticMeshComponent* StaticMeshComponent = Cast<UStaticMeshComponent>(UE::ToolTarget::GetTargetComponent(Targets[0]));
893 Если (StaticMeshComponent == nullptr || StaticMeshComponent->GetStaticMesh() == nullptr)
895   Возвращает nullptr
897 Объявляет — UStaticMesh* StaticMesh = StaticMeshComponent->GetStaticMesh();
898 Возвращает StaticMesh
```

<a id="sym-174766"></a>

## ULODManagerTool::UpdateLODInfo

Plugins/Editor/MeshLODToolset/Source/MeshLODToolset/Private/Tools/LODManagerTool.cpp, строка 907 · function

```
void ULODManagerTool::UpdateLODInfo()
```

AST · строки 907–986

```
909 Объявляет — using namespace UE::Geometry::LODManagerHelper;
911 Объявляет — UStaticMesh* StaticMesh = GetSingleStaticMesh();
912 Если (bLODInfoValid == true || StaticMesh == nullptr)
914   Завершает вызов без значения
916 Записывает в bLODInfoValid значение true
919 Записывает в LODInfoProperties->bNaniteEnabled значение StaticMesh->IsNaniteEnabled()
920 Записывает в LODInfoProperties->KeepTrianglePercent значение StaticMesh->GetNaniteSettings().KeepPercentTriangles * 100
922 Объявляет — const TArray<FStaticMaterial>& OriginalMaterialSet = StaticMesh->GetStaticMaterials();
925 Вызывает LODInfoProperties->Materials.Reset()
926 Цикл — for (int32 mid = 0, NumMaterials = OriginalMaterialSet.Num(); mid < NumMaterials; ++mid )
928   Если (!ProxyLODState->DeletedMaterialIndices.Contains(mid))
930     Вызывает LODInfoProperties->Materials.Add(OriginalMaterialSet[mid])
936 Вызывает LODInfoProperties->SourceLODs.Reset()
937 Перебор — for (const FProxyLODState::FImportedLODId& ImportedLODInfo : ProxyLODState->LODs)
939   Если (ImportedLODInfo.IsValid())
941     Объявляет — const FDynamicMeshLODCache::FMeshElementInfo ElementCounts = (ImportedLODInfo.IsHighRes()) ? DynamicMeshCache->GetHiResMeshInfo() : DynamicMeshCache->GetLODMeshElementInfo(ImportedLODInfo.SrcLODIndex);
942     Объявляет — const FLODManagerLODInfo LODInfo = { ElementCounts.VertexCount, ElementCounts.TriangleCount };
943     Вызывает LODInfoProperties->SourceLODs.Add(LODInfo)
948 Вызывает LODInfoProperties->HiResSource.Reset()
949 Если (ProxyLODState->HiRes.IsValid() && ProxyLODState->HiRes.IsHighRes())
951   Объявляет — const FDynamicMeshLODCache::FMeshElementInfo& ElementCounts = DynamicMeshCache->GetHiResMeshInfo();
952   Объявляет — const FLODManagerLODInfo LODInfo = { ElementCounts.VertexCount, ElementCounts.TriangleCount };
953   Вызывает LODInfoProperties->HiResSource.Add(LODInfo)
957 Вызывает LODInfoProperties->RenderLODs.Reset()
958 Объявляет — const bool bHiResInLOD0 = ProxyLODState->LODs.IsValidIndex(0) && ProxyLODState->LODs[0].IsHighRes();
959 Если (StaticMesh->HasValidRenderData())
961   Объявляет — const FStaticMeshRenderData* RenderData = StaticMesh->GetRenderData();
962   Объявляет — const int32 NumRenderLODs = RenderData->LODResources.Num();
964   Если (bHiResInLOD0)
966     Объявляет — const FDynamicMeshLODCache::FMeshElementInfo ElementCounts = DynamicMeshCache->GetHiResLODAsRenderDataMeshInfo();
967     Объявляет — FLODManagerLODInfo LODInfo = {ElementCounts.VertexCount, ElementCounts.TriangleCount};
968     Вызывает LODInfoProperties->RenderLODs.Add(LODInfo)
972   Цикл — for (int32 i = (bHiResInLOD0)? 1: 0 ; i < NumRenderLODs; ++i)
974     Если (DynamicMeshCache->HasRenderLOD(i))
976       Объявляет — const FDynamicMeshLODCache::FMeshElementInfo ElementCounts = DynamicMeshCache->GetRenderLODMeshInfo(i);
977       Объявляет — FLODManagerLODInfo LODInfo = { ElementCounts.VertexCount, ElementCounts.TriangleCount };
983 Вызывает UpdateLODNames()
985 Записывает в bPreviewLODValid значение false
```

<a id="sym-174767"></a>

## ULODManagerTool::UpdateLODNames

Plugins/Editor/MeshLODToolset/Source/MeshLODToolset/Private/Tools/LODManagerTool.cpp, строка 990 · function

```
void ULODManagerTool::UpdateLODNames()
```

AST · строки 990–1059

```
992 Объявляет — UStaticMesh* StaticMesh = GetSingleStaticMesh();
993 Если (StaticMesh == nullptr || LODPreviewProperties == nullptr)
995   Завершает вызов без значения
998 Объявляет — TArray<FString>& UILODNames = LODPreviewProperties->LODNamesList;
999 Вызывает UILODNames.Reset()
1000 Вызывает ActiveLODNames.Reset()
1003 Если (ProxyLODState->HiRes.IsValid())
1005   Объявляет — FString LODName(TEXT("SourceModel HiRes"));
1006   Вызывает UILODNames.Add(LODName)
1007   Вызывает ActiveLODNames.Add(LODName, { -1, -1, 0 })
1011 Объявляет — int32 NumSourceModels = ProxyLODState->LODs.Num();
1012 Цикл — for (int32 si = 0; si < NumSourceModels; ++si)
1014   Объявляет — const UE::Geometry::LODManagerHelper::FProxyLODState::FImportedLODId& LODInfo = ProxyLODState->LODs[si];
1016   Если (LODInfo.IsValid())
1018     Объявляет — FString LODUIName = FString::Printf(TEXT("SourceModel LOD%d"), si);
1019     Вызывает UILODNames.Add(LODUIName)
1021     Если (LODInfo.IsHighRes())
1023       Вызывает ActiveLODNames.Add(LODUIName, { -1, -1, 0 })
1025     Иначе
1027       Вызывает ActiveLODNames.Add(LODUIName, { LODInfo.SrcLODIndex, -1, -1 })
1032 Объявляет — const bool bHiResAtLOD0 = ProxyLODState->HasHiResAsLOD0();
1034 Если (StaticMesh->HasValidRenderData())
1036   Объявляет — const FStaticMeshRenderData* RenderData = StaticMesh->GetRenderData();
1037   Объявляет — int32 Index = 0;
1038   Перебор — for (const FStaticMeshLODResources& LODResource : RenderData->LODResources)
1040     Объявляет — FString LODUIName = FString::Printf(TEXT("RenderData LOD%d"), Index);
1041     Вызывает UILODNames.Add(LODUIName)
1042     Если (Index == 0 && bHiResAtLOD0)
1044       Вызывает ActiveLODNames.Add(LODUIName, { -1, -1, 1 })
1046     Иначе
1048       Вызывает ActiveLODNames.Add(LODUIName, { -1, Index, -1 })
1050     Операция — Index++
1055 Если (!ActiveLODNames.Contains(LODPreviewProperties->VisibleLOD))
1057   Записывает в LODPreviewProperties->VisibleLOD значение UILODNames[0]
```

<a id="sym-174768"></a>

## ULODManagerTool::UpdatePreviewLines

Plugins/Editor/MeshLODToolset/Source/MeshLODToolset/Private/Tools/LODManagerTool.cpp, строка 1065 · function

```
void ULODManagerTool::UpdatePreviewLines(FLODMeshInfo & MeshInfo)
```

AST · строки 1065–1088

```
1068 Объявляет — float LineWidthMultiplier = 1.0f;
1069 Объявляет — FColor BoundaryEdgeColor(240, 15, 15);
1070 Объявляет — float BoundaryEdgeThickness = LineWidthMultiplier * 4.0f;
1071 Объявляет — float BoundaryEdgeDepthBias = 2.0f;
1073 Объявляет — ULineSetComponent* BoundaryLines = LODPreviewLines->FindLineSet(TEXT("BoundaryLines"));
1074 Если (BoundaryLines == nullptr)
1076   Записывает в BoundaryLines значение LODPreviewLines->AddLineSet(TEXT("BoundaryLines"))
1078 Если (BoundaryLines)
1080   Вызывает BoundaryLines->Clear()
1081   Перебор — for (int32 eid : MeshInfo.BoundaryEdges)
1083     Объявляет — FVector3d A, B;
1084     Вызывает MeshInfo.Mesh->GetEdgeV(eid, A, B)
1085     Вызывает BoundaryLines->AddLine((FVector)A, (FVector)B, BoundaryEdgeColor, BoundaryEdgeThickness, BoundaryEdgeDepthBias)
```

<a id="sym-174769"></a>

## ULODManagerTool::ClearPreviewLines

Plugins/Editor/MeshLODToolset/Source/MeshLODToolset/Private/Tools/LODManagerTool.cpp, строка 1091 · function

```
void ULODManagerTool::ClearPreviewLines()
```

AST · строки 1091–1098

```
1093 Объявляет — ULineSetComponent* BoundaryLines = LODPreviewLines->FindLineSet(TEXT("BoundaryLines"));
1094 Если (BoundaryLines)
1096   Вызывает BoundaryLines->Clear()
```

<a id="sym-174770"></a>

## ULODManagerTool::UpdatePreviewLOD

Plugins/Editor/MeshLODToolset/Source/MeshLODToolset/Private/Tools/LODManagerTool.cpp, строка 1101 · function

```
void ULODManagerTool::UpdatePreviewLOD()
```

AST · строки 1101–1128

```
1103 Объявляет — UStaticMesh* StaticMesh = GetSingleStaticMesh();
1104 Если (StaticMesh == nullptr || LODPreviewProperties == nullptr || bPreviewLODValid == true)
1106   Завершает вызов без значения
1108 Записывает в bPreviewLODValid значение true
1112 Объявляет — const FString SelectedLOD = LODPreviewProperties->VisibleLOD;
1115 Если (const FLODName* FoundName = ActiveLODNames.Find(SelectedLOD))
1117   Объявляет — TUniquePtr<FLODMeshInfo> MeshInfo = GetLODMeshInfo(*FoundName);
1119   Если (MeshInfo->Mesh.IsValid())
1121     Вызывает LODPreview->ReplaceMesh(*MeshInfo->Mesh)
1122     Вызывает LODPreview->SetVisible(true)
1123     Вызывает UpdatePreviewLines(*MeshInfo)
1124     Вызывает LODPreviewLines->SetAllVisible(LODPreviewProperties->bShowSeams)
```

<a id="sym-174771"></a>

## ULODManagerTool::GetLODMeshInfo

Plugins/Editor/MeshLODToolset/Source/MeshLODToolset/Private/Tools/LODManagerTool.cpp, строка 1133 · function

```
TUniquePtr<ULODManagerTool::FLODMeshInfo> ULODManagerTool::GetLODMeshInfo(const FLODName & LODName)
```

AST · строки 1133–1167

```
1135 Объявляет — TSharedPtr<FDynamicMesh3> AsDynamicMesh;
1137 Если (LODName.OtherIndex == 0)
1139   Записывает в AsDynamicMesh значение DynamicMeshCache->GetHiResLOD()
1141 Иначе
1141   Если (LODName.OtherIndex == 1)
1143     Записывает в AsDynamicMesh значение DynamicMeshCache->GetHiResLODAsRenderData()
1145   Иначе
1145     Если (LODName.SourceModelIndex >= 0)
1147       Записывает в AsDynamicMesh значение DynamicMeshCache->GetImportedLOD(LODName.SourceModelIndex)
1149     Иначе
1149       Если (LODName.RenderDataIndex >= 0)
1151         Записывает в AsDynamicMesh значение DynamicMeshCache->GetRenderLOD(LODName.RenderDataIndex)
1154 Объявляет — TUniquePtr<FLODMeshInfo> NewMeshInfo = MakeUnique<FLODMeshInfo>();
1155 Если (AsDynamicMesh)
1157   Записывает в NewMeshInfo->Mesh значение AsDynamicMesh
1158   Перебор — for (int32 eid : NewMeshInfo->Mesh->EdgeIndicesItr())
1160     Если (NewMeshInfo->Mesh->IsBoundaryEdge(eid))
1162       Вызывает NewMeshInfo->BoundaryEdges.Add(eid)
1166 Возвращает MoveTemp(NewMeshInfo)
```

<a id="sym-174772"></a>

## ULODManagerTool::DeleteHiResSourceModel

Plugins/Editor/MeshLODToolset/Source/MeshLODToolset/Private/Tools/LODManagerTool.cpp, строка 1170 · function

```
void ULODManagerTool::DeleteHiResSourceModel()
```

AST · строки 1170–1177

```
1172 Вызывает BeginChange(LOCTEXT("LODManagerDeleteHiRes", "Delete HiRes"))
1173 Вызывает ProxyLODState->DeleteHiResSourceModel()
1174 Вызывает EndChange()
1176 Записывает в bLODInfoValid значение false
```

<a id="sym-174773"></a>

## ULODManagerTool::MoveHiResToLOD0

Plugins/Editor/MeshLODToolset/Source/MeshLODToolset/Private/Tools/LODManagerTool.cpp, строка 1180 · function

```
void ULODManagerTool::MoveHiResToLOD0()
```

AST · строки 1180–1187

```
1182 Вызывает BeginChange(LOCTEXT("LODManagerMoveHiRes", "Move HiRes to LOD0"))
1183 Вызывает ProxyLODState->MoveHiResToLOD0()
1184 Вызывает EndChange()
1186 Записывает в bLODInfoValid значение false
```

<a id="sym-174774"></a>

## ULODManagerTool::RemoveUnreferencedMaterials

Plugins/Editor/MeshLODToolset/Source/MeshLODToolset/Private/Tools/LODManagerTool.cpp, строка 1190 · function

```
void ULODManagerTool::RemoveUnreferencedMaterials()
```

AST · строки 1190–1258

```
1193 Объявляет — const UStaticMesh* StaticMesh = GetSingleStaticMesh();
1196 Объявляет — const int32 NumMaterials = GetSingleStaticMesh()->GetStaticMaterials().Num();
1199 Объявляет — const TArray<bool> MatUsedFlags = [this, NumMaterials, StaticMesh] { TArray<bool> Used; Used.Init(false, NumMaterials); // review materials used on the mesh in the hi-res slot. if (ProxyLODState->HiRes.IsValid()) { const int32 SrcLODIndex = ProxyLODState->HiRes.SrcLODIndex; EMeshLODIdentifier LODIdentifier = (SrcLODIndex == -1) ? EMeshLODIdentifier::HiResSource : static_cast<EMeshLODIdentifier>(SrcLODIndex); const TArray<int32> SectionToMaterialIndex = UStaticMeshToolTarget::MapSectionToMaterialID(StaticMesh, LODIdentifier); for (int32 MaterialIndex : SectionToMaterialIndex) { if (Used.IsValidIndex(MaterialIndex)) { Used[MaterialIndex] = true; } } } // review materials in on the meshes in the regular lod array. for (const auto& LOD : ProxyLODState->LODs) { const int32 SrcLODIndex = LOD.SrcLODIndex; if (LOD.IsValid()) { EMeshLODIdentifier LODIdentifier = (SrcLODIndex == -1) ? EMeshLODIdentifier::HiResSource : static_cast<EMeshLODIdentifier>(SrcLODIndex); const TArray<int32> SectionToMaterialIndex = UStaticMeshToolTarget::MapSectionToMaterialID(StaticMesh, LODIdentifier); for (int32 MaterialIndex : SectionToMaterialIndex) { if (Used.IsValidIndex(MaterialIndex)) { Used[MaterialIndex] = true; } } } } return Used; }();
1243 Вызывает BeginChange(LOCTEXT("LODManagerRemoveMaterials", "Delete Unused Materials"))
1246 Вызывает ProxyLODState->DeletedMaterialIndices.Reset()
1247 Цикл — for (int32 i = 0; i < NumMaterials; ++i)
1249   Если (MatUsedFlags[i] == false)
1251     Вызывает ProxyLODState->DeletedMaterialIndices.Add(i)
1255 Вызывает EndChange()
1257 Записывает в bLODInfoValid значение false
```

<a id="sym-174775"></a>

## ULODManagerTool::RemoveUnreferencedMaterials::__anon653d35090402

Plugins/Editor/MeshLODToolset/Source/MeshLODToolset/Private/Tools/LODManagerTool.cpp, строка 1200 · function

```
ULODManagerTool::RemoveUnreferencedMaterials::__anon653d35090402
```

Лямбда AST · строки 1200–1239

```
1199 Захват лямбды — [this, NumMaterials, StaticMesh]
1201 Объявляет — TArray<bool> Used;
1202 Вызывает Used.Init(false, NumMaterials)
1205 Если (ProxyLODState->HiRes.IsValid())
1207   Объявляет — const int32 SrcLODIndex = ProxyLODState->HiRes.SrcLODIndex;
1209   Объявляет — EMeshLODIdentifier LODIdentifier = (SrcLODIndex == -1) ? EMeshLODIdentifier::HiResSource : static_cast<EMeshLODIdentifier>(SrcLODIndex);
1210   Объявляет — const TArray<int32> SectionToMaterialIndex = UStaticMeshToolTarget::MapSectionToMaterialID(StaticMesh, LODIdentifier);
1211   Перебор — for (int32 MaterialIndex : SectionToMaterialIndex)
1213     Если (Used.IsValidIndex(MaterialIndex))
1215       Записывает в Used[MaterialIndex] значение true
1221 Перебор — for (const auto& LOD : ProxyLODState->LODs)
1223   Объявляет — const int32 SrcLODIndex = LOD.SrcLODIndex;
1225   Если (LOD.IsValid())
1227     Объявляет — EMeshLODIdentifier LODIdentifier = (SrcLODIndex == -1) ? EMeshLODIdentifier::HiResSource : static_cast<EMeshLODIdentifier>(SrcLODIndex);
1228     Объявляет — const TArray<int32> SectionToMaterialIndex = UStaticMeshToolTarget::MapSectionToMaterialID(StaticMesh, LODIdentifier);
1229     Перебор — for (int32 MaterialIndex : SectionToMaterialIndex)
1231       Если (Used.IsValidIndex(MaterialIndex))
1233         Записывает в Used[MaterialIndex] значение true
1238 Возвращает Used
```

<a id="sym-174776"></a>

## UAssetDefinition_StaticMeshLODGenerationSettings::GetAssetDisplayName

Plugins/Editor/MeshLODToolset/Source/MeshLODToolset/Public/AssetDefinition_StaticMeshLODGenerationSettings.h, строка 18 · function

```
FText UAssetDefinition_StaticMeshLODGenerationSettings::GetAssetDisplayName() const
```

Возвращает результат NSLOCTEXT с аргументами "AssetTypeActions", "FAssetTypeActions_StaticMeshLODGenerationSettings", "AutoLOD Settings". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 18–18

```
18 Возвращает NSLOCTEXT("AssetTypeActions", "FAssetTypeActions_StaticMeshLODGenerationSettings", "AutoLOD Settings")
```

<a id="sym-174777"></a>

## UAssetDefinition_StaticMeshLODGenerationSettings::GetAssetColor

Plugins/Editor/MeshLODToolset/Source/MeshLODToolset/Public/AssetDefinition_StaticMeshLODGenerationSettings.h, строка 19 · function

```
FLinearColor UAssetDefinition_StaticMeshLODGenerationSettings::GetAssetColor() const
```

AST · строки 19–19

```
19 Возвращает FLinearColor(FColor(175, 0, 128))
```

<a id="sym-174778"></a>

## UAssetDefinition_StaticMeshLODGenerationSettings::GetAssetClass

Plugins/Editor/MeshLODToolset/Source/MeshLODToolset/Public/AssetDefinition_StaticMeshLODGenerationSettings.h, строка 20 · function

```
TSoftClassPtr<UObject> UAssetDefinition_StaticMeshLODGenerationSettings::GetAssetClass() const
```

Возвращает результат UStaticMeshLODGenerationSettings::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 20–20

```
20 Возвращает UStaticMeshLODGenerationSettings::StaticClass()
```

<a id="sym-174779"></a>

## UAssetDefinition_StaticMeshLODGenerationSettings::GetAssetCategories

Plugins/Editor/MeshLODToolset/Source/MeshLODToolset/Public/AssetDefinition_StaticMeshLODGenerationSettings.h, строка 21 · function

```
TConstArrayView<FAssetCategoryPath> UAssetDefinition_StaticMeshLODGenerationSettings::GetAssetCategories() const
```

AST · строки 21–25

```
23 Объявляет — static const auto Categories = { EAssetCategoryPaths::Misc };
24 Возвращает Categories
```

<a id="sym-174780"></a>

## UAssetDefinition_StaticMeshLODGenerationSettings::CanLocalize

Plugins/Editor/MeshLODToolset/Source/MeshLODToolset/Public/AssetDefinition_StaticMeshLODGenerationSettings.h, строка 26 · function

```
FAssetSupportResponse UAssetDefinition_StaticMeshLODGenerationSettings::CanLocalize(const FAssetData & InAsset) const
```

Возвращает результат FAssetSupportResponse::NotSupported без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 26–26

```
26 Возвращает FAssetSupportResponse::NotSupported()
```

<a id="sym-174781"></a>

## FGenerateMeshLODGraph::BuildGraph

Plugins/Editor/MeshLODToolset/Source/MeshLODToolset/Public/Graphs/GenerateMeshLODGraph.h, строка 37 · prototype

```
void FGenerateMeshLODGraph::BuildGraph(const FDynamicMesh3 * SourceMeshHint=nullptr)
```

[Разбор связанной реализации](symbols-0175.md#sym-174629)

Комментарий исходника

```
Initialize the LOD generation graph. 
@param SourceMesh if the SourceMesh is known, some optimizations can be made in the graph, but this is optional
```

<a id="sym-174782"></a>

## FGenerateMeshLODGraph::AppendTextureBakeNode

Plugins/Editor/MeshLODToolset/Source/MeshLODToolset/Public/Graphs/GenerateMeshLODGraph.h, строка 39 · prototype

```
int32 FGenerateMeshLODGraph::AppendTextureBakeNode(const UE::Geometry::TImageBuilder<FVector4f> & SourceImage,const FString & Identifier)
```

Реализация для этой записи пока не установлена.

<a id="sym-174783"></a>

## FGenerateMeshLODGraph::AppendMultiTextureBakeNode

Plugins/Editor/MeshLODToolset/Source/MeshLODToolset/Public/Graphs/GenerateMeshLODGraph.h, строка 41 · prototype

```
void FGenerateMeshLODGraph::AppendMultiTextureBakeNode(const TMap<int32,UE::GeometryFlow::TSafeSharedPtr<UE::Geometry::TImageBuilder<FVector4f>>> & SourceMaterialImages)
```

Реализация для этой записи пока не установлена.

<a id="sym-174784"></a>

## FGenerateMeshLODGraph::SetSourceMesh

Plugins/Editor/MeshLODToolset/Source/MeshLODToolset/Public/Graphs/GenerateMeshLODGraph.h, строка 43 · prototype

```
void FGenerateMeshLODGraph::SetSourceMesh(const FDynamicMesh3 & SourceMesh)
```

[Разбор связанной реализации](symbols-0175.md#sym-174612)

<a id="sym-174785"></a>

## FGenerateMeshLODGraph::UpdatePreFilterSettings

Plugins/Editor/MeshLODToolset/Source/MeshLODToolset/Public/Graphs/GenerateMeshLODGraph.h, строка 46 · prototype

```
void FGenerateMeshLODGraph::UpdatePreFilterSettings(const FMeshLODGraphPreFilterSettings & PreFilterSettings)
```

[Разбор связанной реализации](symbols-0175.md#sym-174613)

<a id="sym-174786"></a>

## FGenerateMeshLODGraph::GetCurrentPreFilterSettings

Plugins/Editor/MeshLODToolset/Source/MeshLODToolset/Public/Graphs/GenerateMeshLODGraph.h, строка 47 · function

```
const FMeshLODGraphPreFilterSettings & FGenerateMeshLODGraph::GetCurrentPreFilterSettings() const
```

Границы Ctags · строки 47–47

```
47 Возвращает CurrentPreFilterSettings
```

<a id="sym-174787"></a>

## FGenerateMeshLODGraph::UpdateCoreMeshGeneratorMode

Plugins/Editor/MeshLODToolset/Source/MeshLODToolset/Public/Graphs/GenerateMeshLODGraph.h, строка 57 · prototype

```
void FGenerateMeshLODGraph::UpdateCoreMeshGeneratorMode(ECoreMeshGeneratorMode NewMode)
```

[Разбор связанной реализации](symbols-0175.md#sym-174614)

<a id="sym-174788"></a>

## FGenerateMeshLODGraph::GetCurrentCoreMeshGeneratorMode

Plugins/Editor/MeshLODToolset/Source/MeshLODToolset/Public/Graphs/GenerateMeshLODGraph.h, строка 58 · function

```
ECoreMeshGeneratorMode FGenerateMeshLODGraph::GetCurrentCoreMeshGeneratorMode() const
```

AST · строки 58–58

```
58 Возвращает CurrentCoreMeshGeneratorMode
```

<a id="sym-174789"></a>

## FGenerateMeshLODGraph::UpdateSolidifySettings

Plugins/Editor/MeshLODToolset/Source/MeshLODToolset/Public/Graphs/GenerateMeshLODGraph.h, строка 60 · prototype

```
void FGenerateMeshLODGraph::UpdateSolidifySettings(const FMeshSolidifySettings & SolidifySettings)
```

[Разбор связанной реализации](symbols-0175.md#sym-174615)

<a id="sym-174790"></a>

## FGenerateMeshLODGraph::GetCurrentSolidifySettings

Plugins/Editor/MeshLODToolset/Source/MeshLODToolset/Public/Graphs/GenerateMeshLODGraph.h, строка 61 · function

```
const UE::GeometryFlow::FMeshSolidifySettings & FGenerateMeshLODGraph::GetCurrentSolidifySettings() const
```

Границы Ctags · строки 61–61

```
61 Возвращает CurrentSolidifySettings
```

<a id="sym-174791"></a>

## FGenerateMeshLODGraph::UpdateMorphologySettings

Plugins/Editor/MeshLODToolset/Source/MeshLODToolset/Public/Graphs/GenerateMeshLODGraph.h, строка 63 · prototype

```
void FGenerateMeshLODGraph::UpdateMorphologySettings(const UE::GeometryFlow::FVoxClosureSettings & MorphologySettings)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 503](symbols-0175.md#sym-174629)

<a id="sym-174792"></a>

## FGenerateMeshLODGraph::GetCurrentMorphologySettings

Plugins/Editor/MeshLODToolset/Source/MeshLODToolset/Public/Graphs/GenerateMeshLODGraph.h, строка 64 · function

```
const UE::GeometryFlow::FVoxClosureSettings & FGenerateMeshLODGraph::GetCurrentMorphologySettings() const
```

Границы Ctags · строки 64–64

```
64 Возвращает CurrentMorphologySettings
```

<a id="sym-174793"></a>

## FGenerateMeshLODGraph::UpdateMeshCleaningSettings

Plugins/Editor/MeshLODToolset/Source/MeshLODToolset/Public/Graphs/GenerateMeshLODGraph.h, строка 66 · prototype

```
void FGenerateMeshLODGraph::UpdateMeshCleaningSettings(const UE::GeometryFlow::FMeshMakeCleanGeometrySettings & CleaningSettings)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 508](symbols-0175.md#sym-174629)

<a id="sym-174794"></a>

## FGenerateMeshLODGraph::GetCurrentMeshCleaningSettings

Plugins/Editor/MeshLODToolset/Source/MeshLODToolset/Public/Graphs/GenerateMeshLODGraph.h, строка 67 · function

```
const UE::GeometryFlow::FMeshMakeCleanGeometrySettings & FGenerateMeshLODGraph::GetCurrentMeshCleaningSettings() const
```

Границы Ctags · строки 67–67

```
67 Возвращает CurrentCleanMeshSettings
```

<a id="sym-174795"></a>

## FGenerateMeshLODGraph::UpdateSimplifySettings

Plugins/Editor/MeshLODToolset/Source/MeshLODToolset/Public/Graphs/GenerateMeshLODGraph.h, строка 69 · prototype

```
void FGenerateMeshLODGraph::UpdateSimplifySettings(const UE::GeometryFlow::FMeshSimplifySettings & SimplifySettings)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 520](symbols-0175.md#sym-174629)

<a id="sym-174796"></a>

## FGenerateMeshLODGraph::GetCurrentSimplifySettings

Plugins/Editor/MeshLODToolset/Source/MeshLODToolset/Public/Graphs/GenerateMeshLODGraph.h, строка 70 · function

```
const UE::GeometryFlow::FMeshSimplifySettings & FGenerateMeshLODGraph::GetCurrentSimplifySettings() const
```

Границы Ctags · строки 70–70

```
70 Возвращает CurrentSimplifySettings
```

<a id="sym-174797"></a>

## FGenerateMeshLODGraph::UpdateGenerateConvexHullMeshSettings

Plugins/Editor/MeshLODToolset/Source/MeshLODToolset/Public/Graphs/GenerateMeshLODGraph.h, строка 72 · prototype

```
void FGenerateMeshLODGraph::UpdateGenerateConvexHullMeshSettings(const UE::GeometryFlow::FGenerateConvexHullMeshSettings & ConvexHullSettings)
```

Реализация для этой записи пока не установлена.

<a id="sym-174798"></a>

## FGenerateMeshLODGraph::GetCurrentGenerateConvexHullMeshSettings

Plugins/Editor/MeshLODToolset/Source/MeshLODToolset/Public/Graphs/GenerateMeshLODGraph.h, строка 73 · function

```
const UE::GeometryFlow::FGenerateConvexHullMeshSettings & FGenerateMeshLODGraph::GetCurrentGenerateConvexHullMeshSettings() const
```

Границы Ctags · строки 73–73

```
73 Возвращает CurrentGenerateConvexHullMeshSettings
```

<a id="sym-174799"></a>

## FGenerateMeshLODGraph::UpdateNormalsSettings

Plugins/Editor/MeshLODToolset/Source/MeshLODToolset/Public/Graphs/GenerateMeshLODGraph.h, строка 75 · prototype

```
void FGenerateMeshLODGraph::UpdateNormalsSettings(const UE::GeometryFlow::FMeshNormalsSettings & NormalsSettings)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 525](symbols-0175.md#sym-174629)

<a id="sym-174800"></a>

## FGenerateMeshLODGraph::GetCurrentNormalsSettings

Plugins/Editor/MeshLODToolset/Source/MeshLODToolset/Public/Graphs/GenerateMeshLODGraph.h, строка 76 · function

```
const UE::GeometryFlow::FMeshNormalsSettings & FGenerateMeshLODGraph::GetCurrentNormalsSettings() const
```

Границы Ctags · строки 76–76

```
76 Возвращает CurrentNormalsSettings
```

<a id="sym-174801"></a>

## FGenerateMeshLODGraph::UpdateAutoUVSettings

Plugins/Editor/MeshLODToolset/Source/MeshLODToolset/Public/Graphs/GenerateMeshLODGraph.h, строка 78 · prototype

```
void FGenerateMeshLODGraph::UpdateAutoUVSettings(const UE::GeometryFlow::FMeshAutoGenerateUVsSettings & AutoUVSettings)
```

[Разбор связанной реализации](symbols-0175.md#sym-174621)

<a id="sym-174802"></a>

## FGenerateMeshLODGraph::GetCurrentAutoUVSettings

Plugins/Editor/MeshLODToolset/Source/MeshLODToolset/Public/Graphs/GenerateMeshLODGraph.h, строка 79 · function

```
const UE::GeometryFlow::FMeshAutoGenerateUVsSettings & FGenerateMeshLODGraph::GetCurrentAutoUVSettings() const
```

Границы Ctags · строки 79–79

```
79 Возвращает CurrentAutoUVSettings
```

<a id="sym-174803"></a>

## FGenerateMeshLODGraph::UpdateBakeCacheSettings

Plugins/Editor/MeshLODToolset/Source/MeshLODToolset/Public/Graphs/GenerateMeshLODGraph.h, строка 81 · prototype

```
void FGenerateMeshLODGraph::UpdateBakeCacheSettings(const UE::GeometryFlow::FMeshMakeBakingCacheSettings & BakeCacheSettings)
```

[Разбор связанной реализации](symbols-0175.md#sym-174622)

<a id="sym-174804"></a>

## FGenerateMeshLODGraph::GetCurrentBakeCacheSettings

Plugins/Editor/MeshLODToolset/Source/MeshLODToolset/Public/Graphs/GenerateMeshLODGraph.h, строка 82 · function

```
const UE::GeometryFlow::FMeshMakeBakingCacheSettings & FGenerateMeshLODGraph::GetCurrentBakeCacheSettings() const
```

Границы Ctags · строки 82–82

```
82 Возвращает CurrentBakeCacheSettings
```

<a id="sym-174805"></a>

## FGenerateMeshLODGraph::UpdateGenerateSimpleCollisionSettings

Plugins/Editor/MeshLODToolset/Source/MeshLODToolset/Public/Graphs/GenerateMeshLODGraph.h, строка 84 · prototype

```
void FGenerateMeshLODGraph::UpdateGenerateSimpleCollisionSettings(const UE::GeometryFlow::FGenerateSimpleCollisionSettings & SimpleCollisionSettings)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 570](symbols-0175.md#sym-174629)

<a id="sym-174806"></a>

## FGenerateMeshLODGraph::GetCurrentGenerateSimpleCollisionSettings

Plugins/Editor/MeshLODToolset/Source/MeshLODToolset/Public/Graphs/GenerateMeshLODGraph.h, строка 85 · function

```
const UE::GeometryFlow::FGenerateSimpleCollisionSettings & FGenerateMeshLODGraph::GetCurrentGenerateSimpleCollisionSettings() const
```

Границы Ctags · строки 85–85

```
85 Возвращает CurrentGenerateSimpleCollisionSettings
```

<a id="sym-174807"></a>

## FGenerateMeshLODGraph::UpdateThickenWeightMap

Plugins/Editor/MeshLODToolset/Source/MeshLODToolset/Public/Graphs/GenerateMeshLODGraph.h, строка 87 · prototype

```
void FGenerateMeshLODGraph::UpdateThickenWeightMap(const TArray<float> & ThickenWeightMap)
```

[Разбор связанной реализации](symbols-0175.md#sym-174624)

<a id="sym-174808"></a>

## FGenerateMeshLODGraph::UpdateCollisionGroupLayerName

Plugins/Editor/MeshLODToolset/Source/MeshLODToolset/Public/Graphs/GenerateMeshLODGraph.h, строка 89 · prototype

```
void FGenerateMeshLODGraph::UpdateCollisionGroupLayerName(const FName & CollisionGroupLayerName)
```

[Разбор связанной реализации](symbols-0175.md#sym-174626)

<a id="sym-174809"></a>

## FGenerateMeshLODGraph::UpdateThickenSettings

Plugins/Editor/MeshLODToolset/Source/MeshLODToolset/Public/Graphs/GenerateMeshLODGraph.h, строка 91 · prototype

```
void FGenerateMeshLODGraph::UpdateThickenSettings(const UE::GeometryFlow::FMeshThickenSettings & ThickenSettings)
```

[Разбор связанной реализации](symbols-0175.md#sym-174625)

<a id="sym-174810"></a>

## FGenerateMeshLODGraph::GetCurrentThickenSettings

Plugins/Editor/MeshLODToolset/Source/MeshLODToolset/Public/Graphs/GenerateMeshLODGraph.h, строка 92 · function

```
const UE::GeometryFlow::FMeshThickenSettings & FGenerateMeshLODGraph::GetCurrentThickenSettings() const
```

Границы Ctags · строки 92–92

```
92 Возвращает CurrentThickenSettings
```

<a id="sym-174811"></a>

## FGenerateMeshLODGraph::EvaluateResult

Plugins/Editor/MeshLODToolset/Source/MeshLODToolset/Public/Graphs/GenerateMeshLODGraph.h, строка 94 · prototype

```
void FGenerateMeshLODGraph::EvaluateResult(FDynamicMesh3 & ResultMesh,UE::Geometry::FMeshTangentsd & ResultTangents,UE::Geometry::FSimpleShapeSet3d & ResultCollision,UE::GeometryFlow::FNormalMapImage & NormalMap,TArray<TUniquePtr<UE::GeometryFlow::FTextureImage>> & TextureImages,UE::GeometryFlow::FTextureImage & MultiTextureImage,FProgressCancel * Progress)
```

Реализация для этой записи пока не установлена.

<a id="sym-174812"></a>

## FGenerateStaticMeshLODProcess_NormalsSettings::MapMethodType

Plugins/Editor/MeshLODToolset/Source/MeshLODToolset/Public/Graphs/GenerateStaticMeshLODProcess.h, строка 194 · prototype

```
int32 FGenerateStaticMeshLODProcess_NormalsSettings::MapMethodType(int32 From,bool bProcessToGraph)
```

[Разбор связанной реализации](symbols-0175.md#sym-174644)

<a id="sym-174813"></a>

## UGenerateStaticMeshLODProcess::Initialize

Plugins/Editor/MeshLODToolset/Source/MeshLODToolset/Public/Graphs/GenerateStaticMeshLODProcess.h, строка 385 · prototype

```
bool UGenerateStaticMeshLODProcess::Initialize(UStaticMesh * SourceMesh,FProgressCancel * Progress=nullptr)
```

[Разбор связанной реализации](symbols-0175.md#sym-174635)

Комментарий исходника

```
Initialize the Process, this will:
 - read the Source Mesh, either LOD0 or the HiRes LOD if available
 - Extract all Materials and Textures from the Source Asset and determine what needs to be baked
 - Read all the Source Texture Images that need to be baked
 - call InitializeGenerator() to set up the compute graph
```

<a id="sym-174814"></a>

## UGenerateStaticMeshLODProcess::GetSourceStaticMesh

Plugins/Editor/MeshLODToolset/Source/MeshLODToolset/Public/Graphs/GenerateStaticMeshLODProcess.h, строка 389 · function

```
UStaticMesh * UGenerateStaticMeshLODProcess::GetSourceStaticMesh() const
```

AST · строки 389–389

```
389 Возвращает SourceStaticMesh
```

<a id="sym-174815"></a>

## UGenerateStaticMeshLODProcess::GetSourceMesh

Plugins/Editor/MeshLODToolset/Source/MeshLODToolset/Public/Graphs/GenerateStaticMeshLODProcess.h, строка 391 · function

```
const FDynamicMesh3 & UGenerateStaticMeshLODProcess::GetSourceMesh() const
```

Границы Ctags · строки 391–391

```
391 Возвращает SourceMesh
```

<a id="sym-174816"></a>

## UGenerateStaticMeshLODProcess::GetCurrentPreprocessSettings

Plugins/Editor/MeshLODToolset/Source/MeshLODToolset/Public/Graphs/GenerateStaticMeshLODProcess.h, строка 399 · function

```
const FGenerateStaticMeshLODProcess_PreprocessSettings & UGenerateStaticMeshLODProcess::GetCurrentPreprocessSettings() const
```

Границы Ctags · строки 399–399

```
399 Возвращает CurrentSettings_Preprocess
```

<a id="sym-174817"></a>

## UGenerateStaticMeshLODProcess::UpdatePreprocessSettings

Plugins/Editor/MeshLODToolset/Source/MeshLODToolset/Public/Graphs/GenerateStaticMeshLODProcess.h, строка 400 · prototype

```
void UGenerateStaticMeshLODProcess::UpdatePreprocessSettings(const FGenerateStaticMeshLODProcess_PreprocessSettings & NewSettings)
```

[Разбор связанной реализации](symbols-0175.md#sym-174642)

<a id="sym-174818"></a>

## UGenerateStaticMeshLODProcess::GetCurrentSettings

Plugins/Editor/MeshLODToolset/Source/MeshLODToolset/Public/Graphs/GenerateStaticMeshLODProcess.h, строка 402 · function

```
const FGenerateStaticMeshLODProcessSettings & UGenerateStaticMeshLODProcess::GetCurrentSettings() const
```

Границы Ctags · строки 402–402

```
402 Возвращает CurrentSettings
```

<a id="sym-174819"></a>

## UGenerateStaticMeshLODProcess::UpdateSettings

Plugins/Editor/MeshLODToolset/Source/MeshLODToolset/Public/Graphs/GenerateStaticMeshLODProcess.h, строка 403 · prototype

```
void UGenerateStaticMeshLODProcess::UpdateSettings(const FGenerateStaticMeshLODProcessSettings & NewSettings)
```

[Разбор связанной реализации](symbols-0175.md#sym-174641)

<a id="sym-174820"></a>

## UGenerateStaticMeshLODProcess::GetCurrentSimplifySettings

Plugins/Editor/MeshLODToolset/Source/MeshLODToolset/Public/Graphs/GenerateStaticMeshLODProcess.h, строка 405 · function

```
const FGenerateStaticMeshLODProcess_SimplifySettings & UGenerateStaticMeshLODProcess::GetCurrentSimplifySettings() const
```

Границы Ctags · строки 405–405

```
405 Возвращает CurrentSettings_Simplify
```

<a id="sym-174821"></a>

## UGenerateStaticMeshLODProcess::UpdateSimplifySettings

Plugins/Editor/MeshLODToolset/Source/MeshLODToolset/Public/Graphs/GenerateStaticMeshLODProcess.h, строка 406 · prototype

```
void UGenerateStaticMeshLODProcess::UpdateSimplifySettings(const FGenerateStaticMeshLODProcess_SimplifySettings & NewSettings)
```

[Разбор связанной реализации](symbols-0175.md#sym-174643)

<a id="sym-174822"></a>

## UGenerateStaticMeshLODProcess::GetCurrentNormalsSettings

Plugins/Editor/MeshLODToolset/Source/MeshLODToolset/Public/Graphs/GenerateStaticMeshLODProcess.h, строка 408 · function

```
const FGenerateStaticMeshLODProcess_NormalsSettings & UGenerateStaticMeshLODProcess::GetCurrentNormalsSettings() const
```

Границы Ctags · строки 408–408

```
408 Возвращает CurrentSettings_Normals
```

<a id="sym-174823"></a>

## UGenerateStaticMeshLODProcess::UpdateNormalsSettings

Plugins/Editor/MeshLODToolset/Source/MeshLODToolset/Public/Graphs/GenerateStaticMeshLODProcess.h, строка 409 · prototype

```
void UGenerateStaticMeshLODProcess::UpdateNormalsSettings(const FGenerateStaticMeshLODProcess_NormalsSettings & NewSettings)
```

[Разбор связанной реализации](symbols-0175.md#sym-174645)

<a id="sym-174824"></a>

## UGenerateStaticMeshLODProcess::GetCurrentTextureSettings

Plugins/Editor/MeshLODToolset/Source/MeshLODToolset/Public/Graphs/GenerateStaticMeshLODProcess.h, строка 411 · function

```
const FGenerateStaticMeshLODProcess_TextureSettings & UGenerateStaticMeshLODProcess::GetCurrentTextureSettings() const
```

Границы Ctags · строки 411–411

```
411 Возвращает CurrentSettings_Texture
```

<a id="sym-174825"></a>

## UGenerateStaticMeshLODProcess::UpdateTextureSettings

Plugins/Editor/MeshLODToolset/Source/MeshLODToolset/Public/Graphs/GenerateStaticMeshLODProcess.h, строка 412 · prototype

```
void UGenerateStaticMeshLODProcess::UpdateTextureSettings(const FGenerateStaticMeshLODProcess_TextureSettings & NewSettings)
```

[Разбор связанной реализации](symbols-0175.md#sym-174646)

<a id="sym-174826"></a>

## UGenerateStaticMeshLODProcess::GetCurrentUVSettings

Plugins/Editor/MeshLODToolset/Source/MeshLODToolset/Public/Graphs/GenerateStaticMeshLODProcess.h, строка 414 · function

```
const FGenerateStaticMeshLODProcess_UVSettings & UGenerateStaticMeshLODProcess::GetCurrentUVSettings() const
```

Границы Ctags · строки 414–414

```
414 Возвращает CurrentSettings_UV
```

<a id="sym-174827"></a>

## UGenerateStaticMeshLODProcess::UpdateUVSettings

Plugins/Editor/MeshLODToolset/Source/MeshLODToolset/Public/Graphs/GenerateStaticMeshLODProcess.h, строка 415 · prototype

```
void UGenerateStaticMeshLODProcess::UpdateUVSettings(const FGenerateStaticMeshLODProcess_UVSettings & NewSettings)
```

[Разбор связанной реализации](symbols-0175.md#sym-174647)

<a id="sym-174828"></a>

## UGenerateStaticMeshLODProcess::GetCurrentCollisionSettings

Plugins/Editor/MeshLODToolset/Source/MeshLODToolset/Public/Graphs/GenerateStaticMeshLODProcess.h, строка 417 · function

```
const FGenerateStaticMeshLODProcess_CollisionSettings & UGenerateStaticMeshLODProcess::GetCurrentCollisionSettings() const
```

Границы Ctags · строки 417–417

```
417 Возвращает CurrentSettings_Collision
```

<a id="sym-174829"></a>

## UGenerateStaticMeshLODProcess::UpdateCollisionSettings

Plugins/Editor/MeshLODToolset/Source/MeshLODToolset/Public/Graphs/GenerateStaticMeshLODProcess.h, строка 418 · prototype

```
void UGenerateStaticMeshLODProcess::UpdateCollisionSettings(const FGenerateStaticMeshLODProcess_CollisionSettings & NewSettings)
```

[Разбор связанной реализации](symbols-0175.md#sym-174648)

<a id="sym-174830"></a>

## UGenerateStaticMeshLODProcess::GetSourceBakeMaterials

Plugins/Editor/MeshLODToolset/Source/MeshLODToolset/Public/Graphs/GenerateStaticMeshLODProcess.h, строка 426 · prototype

```
TArray<UMaterialInterface * > UGenerateStaticMeshLODProcess::GetSourceBakeMaterials() const
```

[Разбор связанной реализации](symbols-0175.md#sym-174649)

Комментарий исходника

```
@return the set of Materials that were identified on the Source Asset
```

<a id="sym-174831"></a>

## UGenerateStaticMeshLODProcess::UpdateSourceBakeMaterialConstraint

Plugins/Editor/MeshLODToolset/Source/MeshLODToolset/Public/Graphs/GenerateStaticMeshLODProcess.h, строка 435 · prototype

```
void UGenerateStaticMeshLODProcess::UpdateSourceBakeMaterialConstraint(UMaterialInterface * Material,EMaterialBakingConstraint Constraint)
```

[Разбор связанной реализации](symbols-0175.md#sym-174650)

Комментарий исходника

```
Configure the constraint on the specified Source Material
```

<a id="sym-174832"></a>

## UGenerateStaticMeshLODProcess::GetSourceBakeTextures

Plugins/Editor/MeshLODToolset/Source/MeshLODToolset/Public/Graphs/GenerateStaticMeshLODProcess.h, строка 443 · prototype

```
TArray<UTexture2D * > UGenerateStaticMeshLODProcess::GetSourceBakeTextures() const
```

[Разбор связанной реализации](symbols-0175.md#sym-174651)

Комментарий исходника

```
@return the set of Textures that were identified as being parameters to the Source Materials, that are identified as potentially needing to be baked to the Derived Asset UVs
```

<a id="sym-174833"></a>

## UGenerateStaticMeshLODProcess::UpdateSourceBakeTextureConstraint

Plugins/Editor/MeshLODToolset/Source/MeshLODToolset/Public/Graphs/GenerateStaticMeshLODProcess.h, строка 453 · prototype

```
void UGenerateStaticMeshLODProcess::UpdateSourceBakeTextureConstraint(UTexture2D * Texture,ETextureBakingConstraint Constraint)
```

[Разбор связанной реализации](symbols-0175.md#sym-174652)

Комментарий исходника

```
Configure the constraint on the specified Source Texture
```

<a id="sym-174834"></a>

## UGenerateStaticMeshLODProcess::UpdateDerivedPathName

Plugins/Editor/MeshLODToolset/Source/MeshLODToolset/Public/Graphs/GenerateStaticMeshLODProcess.h, строка 464 · prototype

```
void UGenerateStaticMeshLODProcess::UpdateDerivedPathName(const FString & NewAssetBaseName,const FString & NewAssetSuffix)
```

[Разбор связанной реализации](symbols-0175.md#sym-174638)

Комментарий исходника

```
Configure the output Name and Suffix for the Mesh Asset. The various strings below will be
computed based on this input
```

<a id="sym-174835"></a>

## UGenerateStaticMeshLODProcess::GetSourceAssetPath

Plugins/Editor/MeshLODToolset/Source/MeshLODToolset/Public/Graphs/GenerateStaticMeshLODProcess.h, строка 467 · function

```
const FString & UGenerateStaticMeshLODProcess::GetSourceAssetPath() const
```

Границы Ctags · строки 467–467

```
467 Возвращает SourceAssetPath
```

<a id="sym-174836"></a>

## UGenerateStaticMeshLODProcess::GetSourceAssetFolder

Plugins/Editor/MeshLODToolset/Source/MeshLODToolset/Public/Graphs/GenerateStaticMeshLODProcess.h, строка 468 · function

```
const FString & UGenerateStaticMeshLODProcess::GetSourceAssetFolder() const
```

Границы Ctags · строки 468–468

```
468 Возвращает SourceAssetFolder
```

<a id="sym-174837"></a>

## UGenerateStaticMeshLODProcess::GetSourceAssetName

Plugins/Editor/MeshLODToolset/Source/MeshLODToolset/Public/Graphs/GenerateStaticMeshLODProcess.h, строка 469 · function

```
const FString & UGenerateStaticMeshLODProcess::GetSourceAssetName() const
```

Границы Ctags · строки 469–469

```
469 Возвращает SourceAssetName
```

<a id="sym-174838"></a>

## UGenerateStaticMeshLODProcess::GetDefaultDerivedAssetSuffix

Plugins/Editor/MeshLODToolset/Source/MeshLODToolset/Public/Graphs/GenerateStaticMeshLODProcess.h, строка 470 · function

```
FString UGenerateStaticMeshLODProcess::GetDefaultDerivedAssetSuffix()
```

Возвращает результат TEXT с аргументами "_AutoLOD". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 470–470

```
470 Возвращает TEXT("_AutoLOD")
```

<a id="sym-174839"></a>

## UGenerateStaticMeshLODProcess::GetDerivedAssetName

Plugins/Editor/MeshLODToolset/Source/MeshLODToolset/Public/Graphs/GenerateStaticMeshLODProcess.h, строка 471 · function

```
const FString & UGenerateStaticMeshLODProcess::GetDerivedAssetName() const
```

Границы Ctags · строки 471–471

```
471 Возвращает DerivedAssetName
```

<a id="sym-174840"></a>

## UGenerateStaticMeshLODProcess::ComputeDerivedSourceData

Plugins/Editor/MeshLODToolset/Source/MeshLODToolset/Public/Graphs/GenerateStaticMeshLODProcess.h, строка 478 · prototype

```
bool UGenerateStaticMeshLODProcess::ComputeDerivedSourceData(FProgressCancel * Progress)
```

[Разбор связанной реализации](symbols-0175.md#sym-174653)

<a id="sym-174841"></a>

## UGenerateStaticMeshLODProcess::GetDerivedLOD0Mesh

Plugins/Editor/MeshLODToolset/Source/MeshLODToolset/Public/Graphs/GenerateStaticMeshLODProcess.h, строка 481 · function

```
const FDynamicMesh3 & UGenerateStaticMeshLODProcess::GetDerivedLOD0Mesh() const
```

Границы Ctags · строки 481–481

```
481 Возвращает DerivedLODMesh
```

<a id="sym-174842"></a>

## UGenerateStaticMeshLODProcess::GetDerivedLOD0MeshTangents

Plugins/Editor/MeshLODToolset/Source/MeshLODToolset/Public/Graphs/GenerateStaticMeshLODProcess.h, строка 483 · function

```
const UE::Geometry::FMeshTangentsd & UGenerateStaticMeshLODProcess::GetDerivedLOD0MeshTangents() const
```

Границы Ctags · строки 483–483

```
483 Возвращает DerivedLODMeshTangents
```

<a id="sym-174843"></a>

## UGenerateStaticMeshLODProcess::GetDerivedCollision

Plugins/Editor/MeshLODToolset/Source/MeshLODToolset/Public/Graphs/GenerateStaticMeshLODProcess.h, строка 485 · function

```
const UE::Geometry::FSimpleShapeSet3d & UGenerateStaticMeshLODProcess::GetDerivedCollision() const
```

Границы Ctags · строки 485–485

```
485 Возвращает DerivedCollision
```

<a id="sym-174844"></a>

## UGenerateStaticMeshLODProcess::GetDerivedMaterialsPreview

Plugins/Editor/MeshLODToolset/Source/MeshLODToolset/Public/Graphs/GenerateStaticMeshLODProcess.h, строка 493 · prototype

```
void UGenerateStaticMeshLODProcess::GetDerivedMaterialsPreview(FPreviewMaterials & MaterialSetOut)
```

[Разбор связанной реализации](symbols-0175.md#sym-174654)

Комментарий исходника

```
Set of Materials and Textures to be applied to the Generated Mesh
```

<a id="sym-174845"></a>

## UGenerateStaticMeshLODProcess::WriteDerivedAssetData

Plugins/Editor/MeshLODToolset/Source/MeshLODToolset/Public/Graphs/GenerateStaticMeshLODProcess.h, строка 503 · prototype

```
bool UGenerateStaticMeshLODProcess::WriteDerivedAssetData()
```

[Разбор связанной реализации](symbols-0175.md#sym-174656)

Комментарий исходника

```
Creates new UStaticMesh Asset, Material Instances, and Textures
```

<a id="sym-174846"></a>

## UGenerateStaticMeshLODProcess::UpdateSourceAsset

Plugins/Editor/MeshLODToolset/Source/MeshLODToolset/Public/Graphs/GenerateStaticMeshLODProcess.h, строка 510 · prototype

```
void UGenerateStaticMeshLODProcess::UpdateSourceAsset(bool bSetNewHDSourceAsset=false)
```

[Разбор связанной реализации](symbols-0175.md#sym-174657)

Комментарий исходника

```
Update the input UStaticMesh Asset (ie the asset passed to Initialize)
@param bSetNewHDSourceAsset If true, the original source mesh copied to the UStaticMesh's HiRes SourceModel slot
```

<a id="sym-174847"></a>

## UGenerateStaticMeshLODProcess::SelectTextureToBake

Plugins/Editor/MeshLODToolset/Source/MeshLODToolset/Public/Graphs/GenerateStaticMeshLODProcess.h, строка 553 · prototype

```
int UGenerateStaticMeshLODProcess::SelectTextureToBake(const TArray<FTextureInfo> & TextureInfos) const
```

[Разбор связанной реализации](symbols-0175.md#sym-174639)

<a id="sym-174848"></a>

## UGenerateStaticMeshLODProcess::InitializeGenerator

Plugins/Editor/MeshLODToolset/Source/MeshLODToolset/Public/Graphs/GenerateStaticMeshLODProcess.h, строка 620 · prototype

```
bool UGenerateStaticMeshLODProcess::InitializeGenerator()
```

[Разбор связанной реализации](symbols-0175.md#sym-174640)

<a id="sym-174849"></a>

## UGenerateStaticMeshLODProcess::WriteDerivedTexture

Plugins/Editor/MeshLODToolset/Source/MeshLODToolset/Public/Graphs/GenerateStaticMeshLODProcess.h, строка 634 · prototype

```
bool UGenerateStaticMeshLODProcess::WriteDerivedTexture(UTexture2D * SourceTexture,UTexture2D * DerivedTexture,bool bCreatingNewStaticMeshAsset)
```

[Разбор связанной реализации](symbols-0175.md#sym-174660)

<a id="sym-174850"></a>

## UGenerateStaticMeshLODProcess::WriteDerivedTexture

Plugins/Editor/MeshLODToolset/Source/MeshLODToolset/Public/Graphs/GenerateStaticMeshLODProcess.h, строка 635 · prototype

```
bool UGenerateStaticMeshLODProcess::WriteDerivedTexture(UTexture2D * DerivedTexture,FString BaseTexName,bool bCreatingNewStaticMeshAsset)
```

[Разбор связанной реализации](symbols-0175.md#sym-174661)

<a id="sym-174851"></a>

## UGenerateStaticMeshLODProcess::WriteDerivedTextures

Plugins/Editor/MeshLODToolset/Source/MeshLODToolset/Public/Graphs/GenerateStaticMeshLODProcess.h, строка 636 · prototype

```
void UGenerateStaticMeshLODProcess::WriteDerivedTextures(bool bCreatingNewStaticMeshAsset)
```

[Разбор связанной реализации](symbols-0175.md#sym-174659)

<a id="sym-174852"></a>

## UGenerateStaticMeshLODProcess::WriteDerivedMaterials

Plugins/Editor/MeshLODToolset/Source/MeshLODToolset/Public/Graphs/GenerateStaticMeshLODProcess.h, строка 637 · prototype

```
void UGenerateStaticMeshLODProcess::WriteDerivedMaterials(bool bCreatingNewStaticMeshAsset)
```

[Разбор связанной реализации](symbols-0175.md#sym-174662)

<a id="sym-174853"></a>

## UGenerateStaticMeshLODProcess::UpdateMaterialTextureParameters

Plugins/Editor/MeshLODToolset/Source/MeshLODToolset/Public/Graphs/GenerateStaticMeshLODProcess.h, строка 638 · prototype

```
void UGenerateStaticMeshLODProcess::UpdateMaterialTextureParameters(UMaterialInstanceConstant * Material,FDerivedMaterialInfo & DerivedMaterialInfo)
```

[Разбор связанной реализации](symbols-0175.md#sym-174663)

<a id="sym-174854"></a>

## UGenerateStaticMeshLODProcess::WriteDerivedStaticMeshAsset

Plugins/Editor/MeshLODToolset/Source/MeshLODToolset/Public/Graphs/GenerateStaticMeshLODProcess.h, строка 639 · prototype

```
void UGenerateStaticMeshLODProcess::WriteDerivedStaticMeshAsset()
```

[Разбор связанной реализации](symbols-0175.md#sym-174664)

<a id="sym-174855"></a>

## UGenerateStaticMeshLODProcess::UpdateSourceStaticMeshAsset

Plugins/Editor/MeshLODToolset/Source/MeshLODToolset/Public/Graphs/GenerateStaticMeshLODProcess.h, строка 641 · prototype

```
void UGenerateStaticMeshLODProcess::UpdateSourceStaticMeshAsset(bool bSetNewHDSourceAsset)
```

[Разбор связанной реализации](symbols-0175.md#sym-174665)

<a id="sym-174856"></a>

## UGenerateStaticMeshLODProcess::UpdateMaterialTextureParameters

Plugins/Editor/MeshLODToolset/Source/MeshLODToolset/Public/Graphs/GenerateStaticMeshLODProcess.h, строка 643 · prototype

```
void UGenerateStaticMeshLODProcess::UpdateMaterialTextureParameters(UMaterialInstanceDynamic * Material,const FSourceMaterialInfo & SourceMaterialInfo,const TMap<UTexture2D *,UTexture2D * > & PreviewTextures,UTexture2D * PreviewNormalMap)
```

[Разбор связанной реализации](symbols-0175.md#sym-174655)

<a id="sym-174857"></a>

## UGenerateStaticMeshLODProcess::IsSourceAsset

Plugins/Editor/MeshLODToolset/Source/MeshLODToolset/Public/Graphs/GenerateStaticMeshLODProcess.h, строка 647 · prototype

```
bool UGenerateStaticMeshLODProcess::IsSourceAsset(const FString & AssetPath) const
```

[Разбор связанной реализации](symbols-0175.md#sym-174658)

Комментарий исходника

```
Return true if the given path corresponds to a material or texture in SourceMaterials
```

<a id="sym-174858"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Editor/MeshLODToolset/Source/MeshLODToolset/Public/MeshLODToolsetModule.h, строка 8 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogMeshLODToolset,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-174859"></a>

## FMeshLODToolsetModule::StartupModule

Plugins/Editor/MeshLODToolset/Source/MeshLODToolset/Public/MeshLODToolsetModule.h, строка 17 · prototype

```
void FMeshLODToolsetModule::StartupModule()
```

[Разбор связанной реализации](symbols-0175.md#sym-174667)

Комментарий исходника

```
IModuleInterface implementation
```

<a id="sym-174860"></a>

## FMeshLODToolsetModule::ShutdownModule

Plugins/Editor/MeshLODToolset/Source/MeshLODToolset/Public/MeshLODToolsetModule.h, строка 18 · prototype

```
void FMeshLODToolsetModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0175.md#sym-174668)

<a id="sym-174861"></a>

## FMeshLODToolsetModule::OnPostEngineInit

Plugins/Editor/MeshLODToolset/Source/MeshLODToolset/Public/MeshLODToolsetModule.h, строка 20 · prototype

```
void FMeshLODToolsetModule::OnPostEngineInit()
```

[Разбор связанной реализации](symbols-0175.md#sym-174669)

<a id="sym-174862"></a>

## FAutoLODToolDetails::MakeInstance

Plugins/Editor/MeshLODToolset/Source/MeshLODToolset/Public/Tools/DetailsCustomizations/AutoLODToolCustomizations.h, строка 14 · prototype

```
TSharedRef<IDetailCustomization> FAutoLODToolDetails::MakeInstance()
```

[Разбор связанной реализации](symbols-0175.md#sym-174670)

<a id="sym-174863"></a>

## FAutoLODToolDetails::CustomizeDetails

Plugins/Editor/MeshLODToolset/Source/MeshLODToolset/Public/Tools/DetailsCustomizations/AutoLODToolCustomizations.h, строка 15 · prototype

```
void FAutoLODToolDetails::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-0175.md#sym-174671)

<a id="sym-174864"></a>

## UGenerateStaticMeshLODAssetToolBuilder::CanBuildTool

Plugins/Editor/MeshLODToolset/Source/MeshLODToolset/Public/Tools/GenerateStaticMeshLODAssetTool.h, строка 49 · prototype

```
UE_API bool UGenerateStaticMeshLODAssetToolBuilder::CanBuildTool(const FToolBuilderState & SceneState) const
```

[Разбор связанной реализации](symbols-0175.md#sym-174682)

<a id="sym-174865"></a>

## UGenerateStaticMeshLODAssetToolBuilder::CreateNewTool

Plugins/Editor/MeshLODToolset/Source/MeshLODToolset/Public/Tools/GenerateStaticMeshLODAssetTool.h, строка 50 · prototype

```
UE_API UMultiSelectionMeshEditingTool * UGenerateStaticMeshLODAssetToolBuilder::CreateNewTool(const FToolBuilderState & SceneState) const
```

[Разбор связанной реализации](symbols-0175.md#sym-174684)

<a id="sym-174866"></a>

## UGenerateStaticMeshLODAssetToolBuilder::GetTargetRequirements

Plugins/Editor/MeshLODToolset/Source/MeshLODToolset/Public/Tools/GenerateStaticMeshLODAssetTool.h, строка 53 · prototype

```
UE_API const FToolTargetTypeRequirements & UGenerateStaticMeshLODAssetToolBuilder::GetTargetRequirements() const
```

[Разбор связанной реализации](symbols-0175.md#sym-174681)

<a id="sym-174867"></a>

## UGenerateStaticMeshLODAssetToolPresetProperties::Initialize

Plugins/Editor/MeshLODToolset/Source/MeshLODToolset/Public/Tools/GenerateStaticMeshLODAssetTool.h, строка 102 · function

```
void UGenerateStaticMeshLODAssetToolPresetProperties::Initialize(UGenerateStaticMeshLODAssetTool * ParentToolIn)
```

Выполняет присваивание ParentTool из ParentToolIn. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 102–102

```
102 Записывает в ParentTool значение ParentToolIn
```

<a id="sym-174868"></a>

## UGenerateStaticMeshLODAssetToolPresetProperties::PostAction

Plugins/Editor/MeshLODToolset/Source/MeshLODToolset/Public/Tools/GenerateStaticMeshLODAssetTool.h, строка 103 · prototype

```
UE_API void UGenerateStaticMeshLODAssetToolPresetProperties::PostAction(EGenerateLODAssetToolPresetAction Action)
```

[Разбор связанной реализации](symbols-0175.md#sym-174685)

<a id="sym-174869"></a>

## UGenerateStaticMeshLODAssetToolPresetProperties::ReadFromPreset

Plugins/Editor/MeshLODToolset/Source/MeshLODToolset/Public/Tools/GenerateStaticMeshLODAssetTool.h, строка 112 · function

```
void UGenerateStaticMeshLODAssetToolPresetProperties::ReadFromPreset()
```

Передаёт управление PostAction с аргументами EGenerateLODAssetToolPresetAction::ReadFromPreset. Сам вызов записан как отдельная инструкция.

AST · строки 112–115

```
114 Вызывает PostAction(EGenerateLODAssetToolPresetAction::ReadFromPreset)
```

<a id="sym-174870"></a>

## UGenerateStaticMeshLODAssetToolPresetProperties::WriteToPreset

Plugins/Editor/MeshLODToolset/Source/MeshLODToolset/Public/Tools/GenerateStaticMeshLODAssetTool.h, строка 119 · function

```
void UGenerateStaticMeshLODAssetToolPresetProperties::WriteToPreset()
```

Передаёт управление PostAction с аргументами EGenerateLODAssetToolPresetAction::WriteToPreset. Сам вызов записан как отдельная инструкция.

AST · строки 119–122

```
121 Вызывает PostAction(EGenerateLODAssetToolPresetAction::WriteToPreset)
```

<a id="sym-174871"></a>

## UGenerateStaticMeshLODAssetToolProperties::GetGroupLayersFunc

Plugins/Editor/MeshLODToolset/Source/MeshLODToolset/Public/Tools/GenerateStaticMeshLODAssetTool.h, строка 167 · function

```
TArray<FString> UGenerateStaticMeshLODAssetToolProperties::GetGroupLayersFunc()
```

AST · строки 167–170

```
169 Возвращает GroupLayersList
```

<a id="sym-174872"></a>

## UGenerateStaticMeshLODAssetToolProperties::InitializeGroupLayers

Plugins/Editor/MeshLODToolset/Source/MeshLODToolset/Public/Tools/GenerateStaticMeshLODAssetTool.h, строка 176 · function

```
void UGenerateStaticMeshLODAssetToolProperties::InitializeGroupLayers(const FDynamicMesh3 * Mesh)
```

AST · строки 176–193

```
178 Вызывает GroupLayersList.Reset()
179 Вызывает GroupLayersList.Add(TEXT("Default"))
180 Если (Mesh->Attributes())
182   Цикл — for (int32 k = 0; k < Mesh->Attributes()->NumPolygroupLayers(); k++)
184     Объявляет — FName Name = Mesh->Attributes()->GetPolygroupLayer(k)->GetName();
185     Вызывает GroupLayersList.Add(Name.ToString())
189 Если (GroupLayersList.Contains(CollisionGroupLayerName.ToString()) == false)
191   Записывает в CollisionGroupLayerName значение FName(GroupLayersList[0])
```

<a id="sym-174873"></a>

## FGenerateStaticMeshLOD_TextureConfig::operator ==

Plugins/Editor/MeshLODToolset/Source/MeshLODToolset/Public/Tools/GenerateStaticMeshLODAssetTool.h, строка 216 · function

```
bool FGenerateStaticMeshLOD_TextureConfig::operator ==(const FGenerateStaticMeshLOD_TextureConfig & Other) const
```

AST · строки 216–219

```
218 Возвращает Texture == Other.Texture && Constraint == Other.Constraint
```

<a id="sym-174874"></a>

## FGenerateStaticMeshLOD_MaterialConfig::operator ==

Plugins/Editor/MeshLODToolset/Source/MeshLODToolset/Public/Tools/GenerateStaticMeshLODAssetTool.h, строка 234 · function

```
bool FGenerateStaticMeshLOD_MaterialConfig::operator ==(const FGenerateStaticMeshLOD_MaterialConfig & Other) const
```

AST · строки 234–237

```
236 Возвращает Material == Other.Material && Constraint == Other.Constraint
```

<a id="sym-174875"></a>

## UGenerateStaticMeshLODAssetTool::SetUseAssetEditorMode

Plugins/Editor/MeshLODToolset/Source/MeshLODToolset/Public/Tools/GenerateStaticMeshLODAssetTool.h, строка 271 · prototype

```
UE_API void UGenerateStaticMeshLODAssetTool::SetUseAssetEditorMode(bool bEnable)
```

[Разбор связанной реализации](symbols-0175.md#sym-174686)

Комментарий исходника

```
Enable UI Customization for running this Tool in the Static Mesh Asset Editor. Must be called before Setup.
```

<a id="sym-174876"></a>

## UGenerateStaticMeshLODAssetTool::SetRestrictiveMode

Plugins/Editor/MeshLODToolset/Source/MeshLODToolset/Public/Tools/GenerateStaticMeshLODAssetTool.h, строка 274 · prototype

```
UE_API void UGenerateStaticMeshLODAssetTool::SetRestrictiveMode(bool bEnable)
```

[Разбор связанной реализации](symbols-0175.md#sym-174687)

Комментарий исходника

```
Enable restrictive mode. Must be called before Setup.
```

<a id="sym-174877"></a>

## UGenerateStaticMeshLODAssetTool::Setup

Plugins/Editor/MeshLODToolset/Source/MeshLODToolset/Public/Tools/GenerateStaticMeshLODAssetTool.h, строка 276 · prototype

```
UE_API void UGenerateStaticMeshLODAssetTool::Setup()
```

[Разбор связанной реализации](symbols-0175.md#sym-174688)

<a id="sym-174878"></a>

## UGenerateStaticMeshLODAssetTool::OnShutdown

Plugins/Editor/MeshLODToolset/Source/MeshLODToolset/Public/Tools/GenerateStaticMeshLODAssetTool.h, строка 277 · prototype

```
UE_API void UGenerateStaticMeshLODAssetTool::OnShutdown(EToolShutdownType ShutdownType)
```

[Разбор связанной реализации](symbols-0175.md#sym-174699)

<a id="sym-174879"></a>

## UGenerateStaticMeshLODAssetTool::OnTick

Plugins/Editor/MeshLODToolset/Source/MeshLODToolset/Public/Tools/GenerateStaticMeshLODAssetTool.h, строка 279 · prototype

```
UE_API void UGenerateStaticMeshLODAssetTool::OnTick(float DeltaTime)
```

[Разбор связанной реализации](symbols-0175.md#sym-174701)

<a id="sym-174880"></a>

## UGenerateStaticMeshLODAssetTool::HasCancel

Plugins/Editor/MeshLODToolset/Source/MeshLODToolset/Public/Tools/GenerateStaticMeshLODAssetTool.h, строка 281 · function

```
bool UGenerateStaticMeshLODAssetTool::HasCancel() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 281–281

```
281 Возвращает true
```

<a id="sym-174881"></a>

## UGenerateStaticMeshLODAssetTool::HasAccept

Plugins/Editor/MeshLODToolset/Source/MeshLODToolset/Public/Tools/GenerateStaticMeshLODAssetTool.h, строка 282 · function

```
bool UGenerateStaticMeshLODAssetTool::HasAccept() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 282–282

```
282 Возвращает true
```

<a id="sym-174882"></a>

## UGenerateStaticMeshLODAssetTool::CanAccept

Plugins/Editor/MeshLODToolset/Source/MeshLODToolset/Public/Tools/GenerateStaticMeshLODAssetTool.h, строка 283 · prototype

```
UE_API bool UGenerateStaticMeshLODAssetTool::CanAccept() const
```

[Разбор связанной реализации](symbols-0175.md#sym-174700)

<a id="sym-174883"></a>

## UGenerateStaticMeshLODAssetTool::RequestPresetAction

Plugins/Editor/MeshLODToolset/Source/MeshLODToolset/Public/Tools/GenerateStaticMeshLODAssetTool.h, строка 285 · prototype

```
UE_API void UGenerateStaticMeshLODAssetTool::RequestPresetAction(EGenerateLODAssetToolPresetAction ActionType)
```

[Разбор связанной реализации](symbols-0175.md#sym-174704)

<a id="sym-174884"></a>

## UGenerateStaticMeshLODAssetTool::OnSettingsModified

Plugins/Editor/MeshLODToolset/Source/MeshLODToolset/Public/Tools/GenerateStaticMeshLODAssetTool.h, строка 337 · prototype

```
UE_API void UGenerateStaticMeshLODAssetTool::OnSettingsModified()
```

[Разбор связанной реализации](symbols-0175.md#sym-174698)

<a id="sym-174885"></a>

## UGenerateStaticMeshLODAssetTool::CreateNewAsset

Plugins/Editor/MeshLODToolset/Source/MeshLODToolset/Public/Tools/GenerateStaticMeshLODAssetTool.h, строка 339 · prototype

```
UE_API void UGenerateStaticMeshLODAssetTool::CreateNewAsset()
```

[Разбор связанной реализации](symbols-0175.md#sym-174702)

<a id="sym-174886"></a>

## UGenerateStaticMeshLODAssetTool::UpdateExistingAsset

Plugins/Editor/MeshLODToolset/Source/MeshLODToolset/Public/Tools/GenerateStaticMeshLODAssetTool.h, строка 340 · prototype

```
UE_API void UGenerateStaticMeshLODAssetTool::UpdateExistingAsset()
```

[Разбор связанной реализации](symbols-0175.md#sym-174703)

<a id="sym-174887"></a>

## UGenerateStaticMeshLODAssetTool::OnPresetSelectionChanged

Plugins/Editor/MeshLODToolset/Source/MeshLODToolset/Public/Tools/GenerateStaticMeshLODAssetTool.h, строка 342 · prototype

```
UE_API void UGenerateStaticMeshLODAssetTool::OnPresetSelectionChanged()
```

[Разбор связанной реализации](symbols-0175.md#sym-174705)

<a id="sym-174888"></a>

## UGenerateStaticMeshLODAssetTool::ValidateSettings

Plugins/Editor/MeshLODToolset/Source/MeshLODToolset/Public/Tools/GenerateStaticMeshLODAssetTool.h, строка 344 · prototype

```
UE_API bool UGenerateStaticMeshLODAssetTool::ValidateSettings() const
```

[Разбор связанной реализации](symbols-0175.md#sym-174697)

<a id="sym-174889"></a>

## UStaticMeshLODGenerationSettingsFactory::FactoryCreateNew

Plugins/Editor/MeshLODToolset/Source/MeshLODToolset/Public/Tools/LODGenerationSettingsFactory.h, строка 18 · prototype

```
UObject * UStaticMeshLODGenerationSettingsFactory::FactoryCreateNew(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

[Разбор связанной реализации](symbols-0175.md#sym-174707)

Комментарий исходника

```
~ Begin UFactory Interface
```

<a id="sym-174890"></a>

## UStaticMeshLODGenerationSettingsFactory::GetMenuCategories

Plugins/Editor/MeshLODToolset/Source/MeshLODToolset/Public/Tools/LODGenerationSettingsFactory.h, строка 19 · prototype

```
uint32 UStaticMeshLODGenerationSettingsFactory::GetMenuCategories() const
```

[Разбор связанной реализации](symbols-0175.md#sym-174708)

<a id="sym-174891"></a>

## UStaticMeshLODGenerationSettingsFactory::GetDisplayName

Plugins/Editor/MeshLODToolset/Source/MeshLODToolset/Public/Tools/LODGenerationSettingsFactory.h, строка 20 · prototype

```
FText UStaticMeshLODGenerationSettingsFactory::GetDisplayName() const
```

[Разбор связанной реализации](symbols-0175.md#sym-174709)

<a id="sym-174892"></a>

## UStaticMeshLODGenerationSettingsFactory::GetDefaultNewAssetName

Plugins/Editor/MeshLODToolset/Source/MeshLODToolset/Public/Tools/LODGenerationSettingsFactory.h, строка 21 · prototype

```
FString UStaticMeshLODGenerationSettingsFactory::GetDefaultNewAssetName() const
```

[Разбор связанной реализации](symbols-0175.md#sym-174710)

<a id="sym-174893"></a>

## UStaticMeshLODGenerationSettingsFactory::ShouldShowInNewMenu

Plugins/Editor/MeshLODToolset/Source/MeshLODToolset/Public/Tools/LODGenerationSettingsFactory.h, строка 22 · function

```
bool UStaticMeshLODGenerationSettingsFactory::ShouldShowInNewMenu() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 22–22

```
22 Возвращает true
```

<a id="sym-174894"></a>

## ULODManagerToolBuilder::CanBuildTool

Plugins/Editor/MeshLODToolset/Source/MeshLODToolset/Public/Tools/LODManagerTool.h, строка 28 · prototype

```
UE_API bool ULODManagerToolBuilder::CanBuildTool(const FToolBuilderState & SceneState) const
```

[Разбор связанной реализации](symbols-0175.md#sym-174712)

<a id="sym-174895"></a>

## ULODManagerToolBuilder::CreateNewTool

Plugins/Editor/MeshLODToolset/Source/MeshLODToolset/Public/Tools/LODManagerTool.h, строка 29 · prototype

```
UE_API UMultiSelectionMeshEditingTool * ULODManagerToolBuilder::CreateNewTool(const FToolBuilderState & SceneState) const
```

[Разбор связанной реализации](symbols-0175.md#sym-174713)

<a id="sym-174896"></a>

## ULODManagerToolBuilder::GetTargetRequirements

Plugins/Editor/MeshLODToolset/Source/MeshLODToolset/Public/Tools/LODManagerTool.h, строка 32 · prototype

```
UE_API const FToolTargetTypeRequirements & ULODManagerToolBuilder::GetTargetRequirements() const
```

[Разбор связанной реализации](symbols-0175.md#sym-174711)

<a id="sym-174897"></a>

## ULODManagerPreviewLODProperties::GetLODNamesFunc

Plugins/Editor/MeshLODToolset/Source/MeshLODToolset/Public/Tools/LODManagerTool.h, строка 89 · function

```
const TArray<FString> & ULODManagerPreviewLODProperties::GetLODNamesFunc() const
```

Границы Ctags · строки 89–89

```
89 Возвращает LODNamesList
```

<a id="sym-174898"></a>

## ULODManagerActionPropertySet::Initialize

Plugins/Editor/MeshLODToolset/Source/MeshLODToolset/Public/Tools/LODManagerTool.h, строка 126 · function

```
void ULODManagerActionPropertySet::Initialize(ULODManagerTool * ParentToolIn)
```

Выполняет присваивание ParentTool из ParentToolIn. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 126–126

```
126 Записывает в ParentTool значение ParentToolIn
```

<a id="sym-174899"></a>

## ULODManagerActionPropertySet::PostAction

Plugins/Editor/MeshLODToolset/Source/MeshLODToolset/Public/Tools/LODManagerTool.h, строка 127 · prototype

```
UE_API void ULODManagerActionPropertySet::PostAction(ELODManagerToolActions Action)
```

[Разбор связанной реализации](symbols-0175.md#sym-174714)

<a id="sym-174900"></a>

## ULODManagerHiResSourceModelActions::MoveToLOD0

Plugins/Editor/MeshLODToolset/Source/MeshLODToolset/Public/Tools/LODManagerTool.h, строка 139 · function

```
void ULODManagerHiResSourceModelActions::MoveToLOD0()
```

Передаёт управление PostAction с аргументами ELODManagerToolActions::MoveHiResToLOD0. Сам вызов записан как отдельная инструкция.

AST · строки 139–142

```
141 Вызывает PostAction(ELODManagerToolActions::MoveHiResToLOD0)
```

<a id="sym-174901"></a>

## ULODManagerHiResSourceModelActions::Delete

Plugins/Editor/MeshLODToolset/Source/MeshLODToolset/Public/Tools/LODManagerTool.h, строка 146 · function

```
void ULODManagerHiResSourceModelActions::Delete()
```

Передаёт управление PostAction с аргументами ELODManagerToolActions::DeleteHiResSourceModel. Сам вызов записан как отдельная инструкция.

AST · строки 146–149

```
148 Вызывает PostAction(ELODManagerToolActions::DeleteHiResSourceModel)
```

<a id="sym-174902"></a>

## ULODManagerMaterialActions::CleanMaterials

Plugins/Editor/MeshLODToolset/Source/MeshLODToolset/Public/Tools/LODManagerTool.h, строка 160 · function

```
void ULODManagerMaterialActions::CleanMaterials()
```

Передаёт управление PostAction с аргументами ELODManagerToolActions::RemoveUnreferencedMaterials. Сам вызов записан как отдельная инструкция.

AST · строки 160–163

```
162 Вызывает PostAction(ELODManagerToolActions::RemoveUnreferencedMaterials)
```

<a id="sym-174903"></a>

## ILODManagerToolChangeTarget::ApplyChange

Plugins/Editor/MeshLODToolset/Source/MeshLODToolset/Public/Tools/LODManagerTool.h, строка 187 · prototype

```
void ILODManagerToolChangeTarget::ApplyChange(const UE::Geometry::LODManagerHelper::FLODManagerToolChange * Change,bool bRevert)
```

Явное объявление · строки 187–187

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-174904"></a>

## ULODManagerTool::ULODManagerTool

Plugins/Editor/MeshLODToolset/Source/MeshLODToolset/Public/Tools/LODManagerTool.h, строка 199 · prototype

```
UE_API ULODManagerTool::ULODManagerTool()
```

[Разбор связанной реализации](symbols-0175.md#sym-174754)

<a id="sym-174905"></a>

## ULODManagerTool::Setup

Plugins/Editor/MeshLODToolset/Source/MeshLODToolset/Public/Tools/LODManagerTool.h, строка 201 · prototype

```
UE_API void ULODManagerTool::Setup()
```

[Разбор связанной реализации](symbols-0175.md#sym-174755)

<a id="sym-174906"></a>

## ULODManagerTool::OnShutdown

Plugins/Editor/MeshLODToolset/Source/MeshLODToolset/Public/Tools/LODManagerTool.h, строка 202 · prototype

```
UE_API void ULODManagerTool::OnShutdown(EToolShutdownType ShutdownType)
```

[Разбор связанной реализации](symbols-0175.md#sym-174761)

<a id="sym-174907"></a>

## ULODManagerTool::OnTick

Plugins/Editor/MeshLODToolset/Source/MeshLODToolset/Public/Tools/LODManagerTool.h, строка 203 · prototype

```
UE_API void ULODManagerTool::OnTick(float DeltaTime)
```

[Разбор связанной реализации](symbols-0175.md#sym-174763)

<a id="sym-174908"></a>

## ULODManagerTool::HasCancel

Plugins/Editor/MeshLODToolset/Source/MeshLODToolset/Public/Tools/LODManagerTool.h, строка 205 · function

```
bool ULODManagerTool::HasCancel() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 205–205

```
205 Возвращает true
```

<a id="sym-174909"></a>

## ULODManagerTool::HasAccept

Plugins/Editor/MeshLODToolset/Source/MeshLODToolset/Public/Tools/LODManagerTool.h, строка 206 · function

```
bool ULODManagerTool::HasAccept() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 206–206

```
206 Возвращает true
```

<a id="sym-174910"></a>

## ULODManagerTool::RequestAction

Plugins/Editor/MeshLODToolset/Source/MeshLODToolset/Public/Tools/LODManagerTool.h, строка 208 · prototype

```
UE_API void ULODManagerTool::RequestAction(ELODManagerToolActions ActionType)
```

[Разбор связанной реализации](symbols-0175.md#sym-174762)

<a id="sym-174911"></a>

## ULODManagerTool::ApplyChange

Plugins/Editor/MeshLODToolset/Source/MeshLODToolset/Public/Tools/LODManagerTool.h, строка 210 · prototype

```
UE_API void ULODManagerTool::ApplyChange(const UE::Geometry::LODManagerHelper::FLODManagerToolChange * Change,bool bRevert)
```

[Разбор связанной реализации](symbols-0175.md#sym-174758)

<a id="sym-174912"></a>

## ULODManagerTool::DeleteHiResSourceModel

Plugins/Editor/MeshLODToolset/Source/MeshLODToolset/Public/Tools/LODManagerTool.h, строка 230 · prototype

```
UE_API void ULODManagerTool::DeleteHiResSourceModel()
```

[Разбор связанной реализации](symbols-0175.md#sym-174772)

<a id="sym-174913"></a>

## ULODManagerTool::MoveHiResToLOD0

Plugins/Editor/MeshLODToolset/Source/MeshLODToolset/Public/Tools/LODManagerTool.h, строка 233 · prototype

```
UE_API void ULODManagerTool::MoveHiResToLOD0()
```

[Разбор связанной реализации](symbols-0175.md#sym-174773)

<a id="sym-174914"></a>

## ULODManagerTool::RemoveUnreferencedMaterials

Plugins/Editor/MeshLODToolset/Source/MeshLODToolset/Public/Tools/LODManagerTool.h, строка 236 · prototype

```
UE_API void ULODManagerTool::RemoveUnreferencedMaterials()
```

[Разбор связанной реализации](symbols-0175.md#sym-174774)

<a id="sym-174915"></a>

## ULODManagerTool::FLODName::IsValid

Plugins/Editor/MeshLODToolset/Source/MeshLODToolset/Public/Tools/LODManagerTool.h, строка 244 · function

```
bool ULODManagerTool::FLODName::IsValid() const
```

AST · строки 244–244

```
244 Возвращает ! (SourceModelIndex == -1 && RenderDataIndex == -1 && OtherIndex == -1)
```

<a id="sym-174916"></a>

## ULODManagerTool::GetSingleStaticMesh

Plugins/Editor/MeshLODToolset/Source/MeshLODToolset/Public/Tools/LODManagerTool.h, строка 255 · prototype

```
UE_API UStaticMesh * ULODManagerTool::GetSingleStaticMesh()
```

[Разбор связанной реализации](symbols-0175.md#sym-174765)

<a id="sym-174917"></a>

## ULODManagerTool::UpdateLODInfo

Plugins/Editor/MeshLODToolset/Source/MeshLODToolset/Public/Tools/LODManagerTool.h, строка 262 · prototype

```
UE_API void ULODManagerTool::UpdateLODInfo()
```

[Разбор связанной реализации](symbols-0175.md#sym-174766)

Комментарий исходника

```
captures the material list and triangle and vertex counts for the current configuration of lods
```

<a id="sym-174918"></a>

## ULODManagerTool::UpdateLODNames

Plugins/Editor/MeshLODToolset/Source/MeshLODToolset/Public/Tools/LODManagerTool.h, строка 266 · prototype

```
UE_API void ULODManagerTool::UpdateLODNames()
```

[Разбор связанной реализации](symbols-0175.md#sym-174767)

<a id="sym-174919"></a>

## ULODManagerTool::UpdatePreviewLOD

Plugins/Editor/MeshLODToolset/Source/MeshLODToolset/Public/Tools/LODManagerTool.h, строка 275 · prototype

```
UE_API void ULODManagerTool::UpdatePreviewLOD()
```

[Разбор связанной реализации](symbols-0175.md#sym-174770)

<a id="sym-174920"></a>

## ULODManagerTool::UpdatePreviewLines

Plugins/Editor/MeshLODToolset/Source/MeshLODToolset/Public/Tools/LODManagerTool.h, строка 276 · prototype

```
UE_API void ULODManagerTool::UpdatePreviewLines(FLODMeshInfo & LODMeshInfo)
```

[Разбор связанной реализации](symbols-0175.md#sym-174768)

<a id="sym-174921"></a>

## ULODManagerTool::ClearPreviewLines

Plugins/Editor/MeshLODToolset/Source/MeshLODToolset/Public/Tools/LODManagerTool.h, строка 277 · prototype

```
UE_API void ULODManagerTool::ClearPreviewLines()
```

[Разбор связанной реализации](symbols-0175.md#sym-174769)

<a id="sym-174922"></a>

## ULODManagerTool::GetLODMeshInfo

Plugins/Editor/MeshLODToolset/Source/MeshLODToolset/Public/Tools/LODManagerTool.h, строка 280 · prototype

```
UE_API TUniquePtr<ULODManagerTool::FLODMeshInfo> ULODManagerTool::GetLODMeshInfo(const FLODName & LODName)
```

[Разбор связанной реализации](symbols-0175.md#sym-174771)

Комментарий исходника

```
returns the requested LOD as a dynamic mesh along with boundary edges.  Has internal cache
```

<a id="sym-174923"></a>

## ULODManagerTool::BeginChange

Plugins/Editor/MeshLODToolset/Source/MeshLODToolset/Public/Tools/LODManagerTool.h, строка 284 · prototype

```
UE_API void ULODManagerTool::BeginChange(FText TransactionName)
```

[Разбор связанной реализации](symbols-0175.md#sym-174759)

<a id="sym-174924"></a>

## ULODManagerTool::EndChange

Plugins/Editor/MeshLODToolset/Source/MeshLODToolset/Public/Tools/LODManagerTool.h, строка 285 · prototype

```
UE_API void ULODManagerTool::EndChange()
```

[Разбор связанной реализации](symbols-0175.md#sym-174760)

<a id="sym-174925"></a>

## FAndroidProfileWizard::GetName

Plugins/Editor/MobileLauncherProfileWizard/Source/MobileLauncherProfileWizard/Private/AndroidProfileWizard.cpp, строка 13 · function

```
FText FAndroidProfileWizard::GetName() const
```

Возвращает результат LOCTEXT с аргументами "AndroidWizardName", "Minimal Android APK + DLC...". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 13–16

```
15 Возвращает LOCTEXT("AndroidWizardName", "Minimal Android APK + DLC...")
```

<a id="sym-174926"></a>

## FAndroidProfileWizard::GetDescription

Plugins/Editor/MobileLauncherProfileWizard/Source/MobileLauncherProfileWizard/Private/AndroidProfileWizard.cpp, строка 18 · function

```
FText FAndroidProfileWizard::GetDescription() const
```

Возвращает результат LOCTEXT с аргументами "AndroidWizardDescription", "This wizard will help to create two launcher profiles, one for minimal Android APK and another for downloadable content.". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 18–21

```
20 Возвращает LOCTEXT("AndroidWizardDescription", "This wizard will help to create two launcher profiles, one for minimal Android APK and another for downloadable content.")
```

<a id="sym-174927"></a>

## SetupAndroidAppProfile

Plugins/Editor/MobileLauncherProfileWizard/Source/MobileLauncherProfileWizard/Private/AndroidProfileWizard.cpp, строка 32 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS void SetupAndroidAppProfile(ILauncherProfileRef & AppProfile,const FProfileParameters & Params,const FString & ProjectPath)
```

AST · строки 32–80

```
34 Вызывает AppProfile->SetProjectSpecified(true)
35 Вызывает AppProfile->SetProjectPath(ProjectPath)
37 Вызывает AppProfile->SetBuildUAT(true)
39 Вызывает AppProfile->SetBuildMode(ELauncherProfileBuildModes::Auto)
40 Вызывает AppProfile->SetBuildConfiguration(Params.BuildConfiguration)
43 Вызывает AppProfile->SetCookMode(ELauncherProfileCookModes::ByTheBook)
44 Вызывает AppProfile->SetCookConfiguration(Params.BuildConfiguration)
45 Перебор — for (const FString& MapName : Params.AppMaps)
47   Вызывает AppProfile->AddCookedMap(MapName)
49 Вызывает AppProfile->AddCookedPlatform(AndroidProfileConstants::AppPlatformName)
52 Вызывает AppProfile->SetCreateReleaseVersion(true)
53 Вызывает AppProfile->SetCreateReleaseVersionName(AndroidProfileConstants::AppReleaseName)
54 Вызывает AppProfile->SetIncrementalCooking(false)
55 Вызывает AppProfile->SetCompressed(false)
56 Вызывает AppProfile->SetDeployWithUnrealPak(true)
59 Вызывает AppProfile->SetPackagingMode(ELauncherProfilePackagingModes::Locally)
62 Вызывает AppProfile->SetArchive(true)
64 Объявляет — FString AppDir = Params.ArchiveDirectory / TEXT("App/") / AndroidProfileConstants::AppReleaseName;
65 Объявляет — IPlatformFile& PlatformFile = FPlatformFileManager::Get().GetPlatformFile();
67 Если (!PlatformFile.DirectoryExists(*AppDir))
69   Вызывает PlatformFile.CreateDirectoryTree(*AppDir)
72 Вызывает AppProfile->SetArchiveDirectory(AppDir)
76 Вызывает AppProfile->SetDeploymentMode(ELauncherProfileDeploymentModes::DoNotDeploy)
79 Вызывает AppProfile->SetLaunchMode(ELauncherProfileLaunchModes::DoNotLaunch)
```

<a id="sym-174928"></a>

## SetupAndroidDLCProfile

Plugins/Editor/MobileLauncherProfileWizard/Source/MobileLauncherProfileWizard/Private/AndroidProfileWizard.cpp, строка 82 · function

```
void SetupAndroidDLCProfile(ILauncherProfileRef & DLCProfile,const FProfileParameters & Params,const FString & ProjectPath)
```

AST · строки 82–139

```
84 Вызывает DLCProfile->SetProjectSpecified(true)
85 Вызывает DLCProfile->SetProjectPath(ProjectPath)
87 Вызывает DLCProfile->SetBuildUAT(true)
89 Вызывает DLCProfile->SetBuildMode(ELauncherProfileBuildModes::DoNotBuild)
90 Вызывает DLCProfile->SetBuildConfiguration(Params.BuildConfiguration)
93 Вызывает DLCProfile->SetCookMode(ELauncherProfileCookModes::ByTheBook)
94 Вызывает DLCProfile->SetCookConfiguration(Params.BuildConfiguration)
95 Перебор — for (const FString& MapName : Params.DLCMaps)
97   Вызывает DLCProfile->AddCookedMap(MapName)
100 Перебор — for (const FString& CookFlavor : Params.DLCCookFlavors)
102   Вызывает DLCProfile->AddCookedPlatform(CookFlavor)
106 Вызывает DLCProfile->SetCreateReleaseVersion(false)
107 Вызывает DLCProfile->SetBasedOnReleaseVersionName(AndroidProfileConstants::AppReleaseName)
108 Вызывает DLCProfile->SetCreateDLC(true)
109 Вызывает DLCProfile->SetDLCName(AndroidProfileConstants::DLCName)
110 Вызывает DLCProfile->SetDLCIncludeEngineContent(true)
112 Вызывает DLCProfile->SetIncrementalCooking(false)
113 Вызывает DLCProfile->SetCompressed(false)
114 Вызывает DLCProfile->SetDeployWithUnrealPak(true)
117 Вызывает DLCProfile->SetGenerateHttpChunkData(true)
118 Вызывает DLCProfile->SetHttpChunkDataReleaseName(AndroidProfileConstants::DLCName)
120 Объявляет — FString CloudDir = Params.ArchiveDirectory / TEXT("HTTPchunks/") / AndroidProfileConstants::DLCName;
121 Объявляет — IPlatformFile& PlatformFile = FPlatformFileManager::Get().GetPlatformFile();
123 Если (!PlatformFile.DirectoryExists(*CloudDir))
125   Вызывает PlatformFile.CreateDirectoryTree(*CloudDir)
128 Вызывает DLCProfile->SetHttpChunkDataDirectory(CloudDir)
132 Вызывает DLCProfile->SetPackagingMode(ELauncherProfilePackagingModes::DoNotPackage)
135 Вызывает DLCProfile->SetDeploymentMode(ELauncherProfileDeploymentModes::DoNotDeploy)
138 Вызывает DLCProfile->SetLaunchMode(ELauncherProfileLaunchModes::DoNotLaunch)
```

<a id="sym-174929"></a>

## CreateAndroidProfiles

Plugins/Editor/MobileLauncherProfileWizard/Source/MobileLauncherProfileWizard/Private/AndroidProfileWizard.cpp, строка 141 · function

```
void CreateAndroidProfiles(const FProfileParameters & Params,FString ProjectPath,ILauncherProfileManagerRef ProfileManager)
```

AST · строки 141–178

```
143 Объявляет — const FString ProjectName = FPaths::GetBaseFilename(ProjectPath);
144 Объявляет — const FString AppProfileName = ProjectName + TEXT(" - Android APK");
145 Объявляет — const FString DLCProfileName = ProjectName + TEXT(" - Android DLC");
148 Объявляет — FString AppProfileNameUnique = AppProfileName;
149 Объявляет — FString DLCProfileNameUnique = DLCProfileName;
150 Объявляет — int32 UniqueCounter = 1;
151 Цикл с условием — while (ProfileManager->FindProfile(AppProfileNameUnique).IsValid() || ProfileManager->FindProfile(DLCProfileNameUnique).IsValid())
154   Записывает в AppProfileNameUnique значение AppProfileName + FString::FromInt(UniqueCounter)
155   Записывает в DLCProfileNameUnique значение DLCProfileName + FString::FromInt(UniqueCounter)
156   Операция — UniqueCounter++
161 Объявляет — IPlatformFile& PlatformFile = FPlatformFileManager::Get().GetPlatformFile();
162 Если (!PlatformFile.DirectoryExists(*Params.ArchiveDirectory))
164   Вызывает PlatformFile.CreateDirectoryTree(*Params.ArchiveDirectory)
168 Объявляет — ILauncherProfileRef AppProfile = ProfileManager->AddNewProfile();
169 Вызывает SetupAndroidAppProfile(AppProfile, Params, ProjectPath)
170 Вызывает ProfileManager->ChangeProfileName(AppProfile, AppProfileNameUnique)
171 Вызывает ProfileManager->SaveJSONProfile(AppProfile)
174 Объявляет — ILauncherProfileRef DLCProfile = ProfileManager->AddNewProfile();
175 Вызывает SetupAndroidDLCProfile(DLCProfile, Params, ProjectPath)
176 Вызывает ProfileManager->ChangeProfileName(DLCProfile, DLCProfileNameUnique)
177 Вызывает ProfileManager->SaveJSONProfile(DLCProfile)
```

<a id="sym-174930"></a>

## FAndroidProfileWizard::HandleCreateLauncherProfile

Plugins/Editor/MobileLauncherProfileWizard/Source/MobileLauncherProfileWizard/Private/AndroidProfileWizard.cpp, строка 182 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS void FAndroidProfileWizard::HandleCreateLauncherProfile(const ILauncherProfileManagerRef & ProfileManager)
```

AST · строки 182–204

```
184 Объявляет — const FVector2D WindowSize = FVector2D(940, 540);
186 Объявляет — FText WindowTitle = LOCTEXT("CreateAndroidProfileWizardTitle", "Android APK + DLC");
187 Объявляет — FString ProjectPath = ProfileManager->GetProjectPath();
189 Объявляет — TSharedRef<SWindow> AddProfileWindow = SNew(SWindow) .Title(WindowTitle) .ClientSize(WindowSize) .SizingRule(ESizingRule::FixedSize) .SupportsMinimize(false).SupportsMaximize(false);
196 Объявляет — TSharedRef<SProfileWizardUI> ProfilesDialog = SNew(SProfileWizardUI) .ProfilePlatform(EProfilePlatform::Android) .ProjectPath(ProjectPath) .OnCreateProfileEvent(FCreateProfileEvent::CreateStatic(&CreateAndroidProfiles, ProjectPath, ProfileManager));
202 Вызывает AddProfileWindow->SetContent(ProfilesDialog)
203 Вызывает FSlateApplication::Get().AddWindow(AddProfileWindow)
```

<a id="sym-174931"></a>

## FAndroidProfileWizard::GetName

Plugins/Editor/MobileLauncherProfileWizard/Source/MobileLauncherProfileWizard/Private/AndroidProfileWizard.h, строка 9 · prototype

```
FText FAndroidProfileWizard::GetName() const
```

[Разбор связанной реализации](symbols-0175.md#sym-174925)

<a id="sym-174932"></a>

## FAndroidProfileWizard::GetDescription

Plugins/Editor/MobileLauncherProfileWizard/Source/MobileLauncherProfileWizard/Private/AndroidProfileWizard.h, строка 10 · prototype

```
FText FAndroidProfileWizard::GetDescription() const
```

[Разбор связанной реализации](symbols-0175.md#sym-174926)

<a id="sym-174933"></a>

## FAndroidProfileWizard::HandleCreateLauncherProfile

Plugins/Editor/MobileLauncherProfileWizard/Source/MobileLauncherProfileWizard/Private/AndroidProfileWizard.h, строка 11 · prototype

```
void FAndroidProfileWizard::HandleCreateLauncherProfile(const ILauncherProfileManagerRef & ProfileManager)
```

[Разбор связанной реализации](symbols-0175.md#sym-174930)

<a id="sym-174934"></a>

## FIOSProfileWizard::GetName

Plugins/Editor/MobileLauncherProfileWizard/Source/MobileLauncherProfileWizard/Private/IOSProfileWizard.cpp, строка 13 · function

```
FText FIOSProfileWizard::GetName() const
```

Возвращает результат LOCTEXT с аргументами "IOSWizardName", "Minimal IOS App + DLC...". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 13–16

```
15 Возвращает LOCTEXT("IOSWizardName", "Minimal IOS App + DLC...")
```

<a id="sym-174935"></a>

## FIOSProfileWizard::GetDescription

Plugins/Editor/MobileLauncherProfileWizard/Source/MobileLauncherProfileWizard/Private/IOSProfileWizard.cpp, строка 18 · function

```
FText FIOSProfileWizard::GetDescription() const
```

Возвращает результат LOCTEXT с аргументами "IOSWizardDescription", "This wizard will help to create two launcher profiles, one for minimal IOS App and another for downloadable content.". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 18–21

```
20 Возвращает LOCTEXT("IOSWizardDescription", "This wizard will help to create two launcher profiles, one for minimal IOS App and another for downloadable content.")
```

<a id="sym-174936"></a>

## SetupIOSAppProfile

Plugins/Editor/MobileLauncherProfileWizard/Source/MobileLauncherProfileWizard/Private/IOSProfileWizard.cpp, строка 32 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS void SetupIOSAppProfile(ILauncherProfileRef & AppProfile,const FProfileParameters & Params,const FString & ProjectPath)
```

AST · строки 32–80

```
34 Вызывает AppProfile->SetProjectSpecified(true)
35 Вызывает AppProfile->SetProjectPath(ProjectPath)
37 Вызывает AppProfile->SetBuildUAT(true)
39 Вызывает AppProfile->SetBuildMode(ELauncherProfileBuildModes::Auto)
40 Вызывает AppProfile->SetBuildConfiguration(Params.BuildConfiguration)
43 Вызывает AppProfile->SetCookMode(ELauncherProfileCookModes::ByTheBook)
44 Вызывает AppProfile->SetCookConfiguration(Params.BuildConfiguration)
45 Перебор — for (const FString& MapName : Params.AppMaps)
47   Вызывает AppProfile->AddCookedMap(MapName)
49 Вызывает AppProfile->AddCookedPlatform(IOSProfileConstants::AppPlatformName)
52 Вызывает AppProfile->SetCreateReleaseVersion(true)
53 Вызывает AppProfile->SetCreateReleaseVersionName(IOSProfileConstants::AppReleaseName)
54 Вызывает AppProfile->SetIncrementalCooking(false)
55 Вызывает AppProfile->SetCompressed(false)
56 Вызывает AppProfile->SetDeployWithUnrealPak(true)
59 Вызывает AppProfile->SetPackagingMode(ELauncherProfilePackagingModes::Locally)
62 Вызывает AppProfile->SetArchive(true)
64 Объявляет — FString AppDir = Params.ArchiveDirectory / TEXT("App/") / IOSProfileConstants::AppReleaseName;
65 Объявляет — IPlatformFile& PlatformFile = FPlatformFileManager::Get().GetPlatformFile();
67 Если (!PlatformFile.DirectoryExists(*AppDir))
69   Вызывает PlatformFile.CreateDirectoryTree(*AppDir)
72 Вызывает AppProfile->SetArchiveDirectory(AppDir)
76 Вызывает AppProfile->SetDeploymentMode(ELauncherProfileDeploymentModes::DoNotDeploy)
79 Вызывает AppProfile->SetLaunchMode(ELauncherProfileLaunchModes::DoNotLaunch)
```

<a id="sym-174937"></a>

## SetupIOSDLCProfile

Plugins/Editor/MobileLauncherProfileWizard/Source/MobileLauncherProfileWizard/Private/IOSProfileWizard.cpp, строка 82 · function

```
void SetupIOSDLCProfile(ILauncherProfileRef & DLCProfile,const FProfileParameters & Params,const FString & ProjectPath)
```

AST · строки 82–136

```
84 Вызывает DLCProfile->SetProjectSpecified(true)
85 Вызывает DLCProfile->SetProjectPath(ProjectPath)
87 Вызывает DLCProfile->SetBuildUAT(true)
89 Вызывает DLCProfile->SetBuildMode(ELauncherProfileBuildModes::DoNotBuild)
90 Вызывает DLCProfile->SetBuildConfiguration(Params.BuildConfiguration)
93 Вызывает DLCProfile->SetCookMode(ELauncherProfileCookModes::ByTheBook)
94 Вызывает DLCProfile->SetCookConfiguration(Params.BuildConfiguration)
95 Перебор — for (const FString& MapName : Params.DLCMaps)
97   Вызывает DLCProfile->AddCookedMap(MapName)
100 Вызывает DLCProfile->AddCookedPlatform(IOSProfileConstants::AppPlatformName)
103 Вызывает DLCProfile->SetCreateReleaseVersion(false)
104 Вызывает DLCProfile->SetBasedOnReleaseVersionName(IOSProfileConstants::AppReleaseName)
105 Вызывает DLCProfile->SetCreateDLC(true)
106 Вызывает DLCProfile->SetDLCName(IOSProfileConstants::DLCName)
107 Вызывает DLCProfile->SetDLCIncludeEngineContent(true)
109 Вызывает DLCProfile->SetIncrementalCooking(false)
110 Вызывает DLCProfile->SetCompressed(false)
111 Вызывает DLCProfile->SetDeployWithUnrealPak(true)
114 Вызывает DLCProfile->SetGenerateHttpChunkData(true)
115 Вызывает DLCProfile->SetHttpChunkDataReleaseName(IOSProfileConstants::DLCName)
117 Объявляет — FString CloudDir = Params.ArchiveDirectory / TEXT("HTTPchunks/") / IOSProfileConstants::DLCName;
118 Объявляет — IPlatformFile& PlatformFile = FPlatformFileManager::Get().GetPlatformFile();
120 Если (!PlatformFile.DirectoryExists(*CloudDir))
122   Вызывает PlatformFile.CreateDirectoryTree(*CloudDir)
125 Вызывает DLCProfile->SetHttpChunkDataDirectory(CloudDir)
129 Вызывает DLCProfile->SetPackagingMode(ELauncherProfilePackagingModes::DoNotPackage)
132 Вызывает DLCProfile->SetDeploymentMode(ELauncherProfileDeploymentModes::DoNotDeploy)
135 Вызывает DLCProfile->SetLaunchMode(ELauncherProfileLaunchModes::DoNotLaunch)
```

<a id="sym-174938"></a>

## CreateIOSProfiles

Plugins/Editor/MobileLauncherProfileWizard/Source/MobileLauncherProfileWizard/Private/IOSProfileWizard.cpp, строка 138 · function

```
void CreateIOSProfiles(const FProfileParameters & Params,FString ProjectPath,ILauncherProfileManagerRef ProfileManager)
```

AST · строки 138–174

```
140 Объявляет — const FString ProjectName = FPaths::GetBaseFilename(ProjectPath);
141 Объявляет — const FString AppProfileName = ProjectName + TEXT(" - IOS App");
142 Объявляет — const FString DLCProfileName = ProjectName + TEXT(" - IOS DLC");
145 Объявляет — FString AppProfileNameUnique = AppProfileName;
146 Объявляет — FString DLCProfileNameUnique = DLCProfileName;
147 Объявляет — int32 UniqueCounter = 1;
148 Цикл с условием — while (ProfileManager->FindProfile(AppProfileNameUnique).IsValid() || ProfileManager->FindProfile(DLCProfileNameUnique).IsValid())
151   Записывает в AppProfileNameUnique значение AppProfileName + FString::FromInt(UniqueCounter)
152   Записывает в DLCProfileNameUnique значение DLCProfileName + FString::FromInt(UniqueCounter)
153   Операция — UniqueCounter++
157 Объявляет — IPlatformFile& PlatformFile = FPlatformFileManager::Get().GetPlatformFile();
158 Если (!PlatformFile.DirectoryExists(*Params.ArchiveDirectory))
160   Вызывает PlatformFile.CreateDirectoryTree(*Params.ArchiveDirectory)
164 Объявляет — ILauncherProfileRef AppProfile = ProfileManager->AddNewProfile();
165 Вызывает SetupIOSAppProfile(AppProfile, Params, ProjectPath)
166 Вызывает ProfileManager->ChangeProfileName(AppProfile, AppProfileNameUnique)
167 Вызывает ProfileManager->SaveJSONProfile(AppProfile)
170 Объявляет — ILauncherProfileRef DLCProfile = ProfileManager->AddNewProfile();
171 Вызывает SetupIOSDLCProfile(DLCProfile, Params, ProjectPath)
172 Вызывает ProfileManager->ChangeProfileName(DLCProfile, DLCProfileNameUnique)
173 Вызывает ProfileManager->SaveJSONProfile(DLCProfile)
```

<a id="sym-174939"></a>

## FIOSProfileWizard::HandleCreateLauncherProfile

Plugins/Editor/MobileLauncherProfileWizard/Source/MobileLauncherProfileWizard/Private/IOSProfileWizard.cpp, строка 178 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS void FIOSProfileWizard::HandleCreateLauncherProfile(const ILauncherProfileManagerRef & ProfileManager)
```

AST · строки 178–200

```
180 Объявляет — const FVector2D WindowSize = FVector2D(940, 540);
182 Объявляет — FText WindowTitle = LOCTEXT("CreateIOSProfileWizardTitle", "IOS App + DLC");
183 Объявляет — FString ProjectPath = ProfileManager->GetProjectPath();
185 Объявляет — TSharedRef<SWindow> AddProfileWindow = SNew(SWindow) .Title(WindowTitle) .ClientSize(WindowSize) .SizingRule(ESizingRule::FixedSize) .SupportsMinimize(false).SupportsMaximize(false);
192 Объявляет — TSharedRef<SProfileWizardUI> ProfilesDialog = SNew(SProfileWizardUI) .ProfilePlatform(EProfilePlatform::IOS) .ProjectPath(ProjectPath) .OnCreateProfileEvent(FCreateProfileEvent::CreateStatic(&CreateIOSProfiles, ProjectPath, ProfileManager));
198 Вызывает AddProfileWindow->SetContent(ProfilesDialog)
199 Вызывает FSlateApplication::Get().AddWindow(AddProfileWindow)
```

<a id="sym-174940"></a>

## FIOSProfileWizard::GetName

Plugins/Editor/MobileLauncherProfileWizard/Source/MobileLauncherProfileWizard/Private/IOSProfileWizard.h, строка 9 · prototype

```
FText FIOSProfileWizard::GetName() const
```

[Разбор связанной реализации](symbols-0175.md#sym-174934)

<a id="sym-174941"></a>

## FIOSProfileWizard::GetDescription

Plugins/Editor/MobileLauncherProfileWizard/Source/MobileLauncherProfileWizard/Private/IOSProfileWizard.h, строка 10 · prototype

```
FText FIOSProfileWizard::GetDescription() const
```

[Разбор связанной реализации](symbols-0175.md#sym-174935)

<a id="sym-174942"></a>

## FIOSProfileWizard::HandleCreateLauncherProfile

Plugins/Editor/MobileLauncherProfileWizard/Source/MobileLauncherProfileWizard/Private/IOSProfileWizard.h, строка 11 · prototype

```
void FIOSProfileWizard::HandleCreateLauncherProfile(const ILauncherProfileManagerRef & ProfileManager)
```

[Разбор связанной реализации](symbols-0175.md#sym-174939)

<a id="sym-174943"></a>

## FMobileLauncherProfileWizardModule::StartupModule

Plugins/Editor/MobileLauncherProfileWizard/Source/MobileLauncherProfileWizard/Private/MobileLauncherProfileWizard.cpp, строка 13 · prototype

```
void FMobileLauncherProfileWizardModule::StartupModule()
```

Комментарий исходника

```
IModuleInterface implementation
```

<a id="sym-174944"></a>

## FMobileLauncherProfileWizardModule::ShutdownModule

Plugins/Editor/MobileLauncherProfileWizard/Source/MobileLauncherProfileWizard/Private/MobileLauncherProfileWizard.cpp, строка 14 · prototype

```
void FMobileLauncherProfileWizardModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0175.md#sym-174947)

<a id="sym-174945"></a>

## FMobileLauncherProfileWizardModule::OnProfileManagerInitialized

Plugins/Editor/MobileLauncherProfileWizard/Source/MobileLauncherProfileWizard/Private/MobileLauncherProfileWizard.cpp, строка 16 · prototype

```
void FMobileLauncherProfileWizardModule::OnProfileManagerInitialized(ILauncherProfileManager & ProfileManager)
```

[Разбор связанной реализации](symbols-0175.md#sym-174948)

<a id="sym-174946"></a>

## IMPLEMENT_MODULE

Plugins/Editor/MobileLauncherProfileWizard/Source/MobileLauncherProfileWizard/Private/MobileLauncherProfileWizard.cpp, строка 22 · function

```
IMPLEMENT_MODULE(FMobileLauncherProfileWizardModule,MobileLauncherProfileWizard)
```

Границы Ctags · строки 22–35

```
26 Вызывает ILauncherServicesModule::ProfileManagerInitializedDelegate.AddRaw(this, &FMobileLauncherProfileWizardModule::OnProfileManagerInitialized)
29 Объявляет — ILauncherServicesModule* LauncherServicesModule = FModuleManager::GetModulePtr<ILauncherServicesModule>("LauncherServices");
30 Если (LauncherServicesModule)
32   Объявляет — TSharedRef<ILauncherProfileManager> LauncherProfileManager = LauncherServicesModule->GetProfileManager();
33   Вызывает OnProfileManagerInitialized(LauncherProfileManager.Get())
```

<a id="sym-174947"></a>

## FMobileLauncherProfileWizardModule::ShutdownModule

Plugins/Editor/MobileLauncherProfileWizard/Source/MobileLauncherProfileWizard/Private/MobileLauncherProfileWizard.cpp, строка 37 · function

```
void FMobileLauncherProfileWizardModule::ShutdownModule()
```

AST · строки 37–48

```
39 Вызывает ILauncherServicesModule::ProfileManagerInitializedDelegate.RemoveAll(this)
41 Объявляет — ILauncherServicesModule* LauncherServicesModule = FModuleManager::GetModulePtr<ILauncherServicesModule>("LauncherServices");
42 Если (LauncherServicesModule)
44   Объявляет — TSharedRef<ILauncherProfileManager> LauncherProfileManager = LauncherServicesModule->GetProfileManager();
45   Вызывает LauncherProfileManager->UnregisterProfileWizard(AndroidWizardPtr)
46   Вызывает LauncherProfileManager->UnregisterProfileWizard(IOSWizardPtr)
```

<a id="sym-174948"></a>

## FMobileLauncherProfileWizardModule::OnProfileManagerInitialized

Plugins/Editor/MobileLauncherProfileWizard/Source/MobileLauncherProfileWizard/Private/MobileLauncherProfileWizard.cpp, строка 50 · function

```
void FMobileLauncherProfileWizardModule::OnProfileManagerInitialized(ILauncherProfileManager & ProfileManager)
```

AST · строки 50–57

```
52 Записывает в AndroidWizardPtr значение MakeShareable(new FAndroidProfileWizard())
53 Вызывает ProfileManager.RegisterProfileWizard(AndroidWizardPtr)
55 Записывает в IOSWizardPtr значение MakeShareable(new FIOSProfileWizard())
56 Вызывает ProfileManager.RegisterProfileWizard(IOSWizardPtr)
```

<a id="sym-174949"></a>

## SProfileWizardUI::SProfileWizardUI

Plugins/Editor/MobileLauncherProfileWizard/Source/MobileLauncherProfileWizard/Private/SProfileWizardUI.cpp, строка 31 · function

```
SProfileWizardUI::SProfileWizardUI()
```

AST · строки 31–35

```
32 Инициализирует — : ProfilePlatform(EProfilePlatform::Android) , BuildConfiguration(EBuildConfiguration::Development)
34 Пустое тело функции.
```

<a id="sym-174950"></a>

## SProfileWizardUI::Construct

Plugins/Editor/MobileLauncherProfileWizard/Source/MobileLauncherProfileWizard/Private/SProfileWizardUI.cpp, строка 38 · function

```
BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION void SProfileWizardUI::Construct(const FArguments & InArgs)
```

AST · строки 38–463

```
40 Записывает в ProfilePlatform значение InArgs._ProfilePlatform
41 Записывает в ProjectPath значение InArgs._ProjectPath
42 Записывает в OnCreateProfileEvent значение InArgs._OnCreateProfileEvent
45 Вызывает CacheProjectMapList()
46 Вызывает CacheCookFlavorsList()
48 Операция — ChildSlot [ SNew(SBorder) .Padding(18) .BorderImage(FAppStyle::GetBrush("Docking.Tab.ContentAreaBrush")) [ SNew(SVerticalBox) +SVerticalBox::Slot() [ SAssignNew(MainWizard, SWizard) .ShowPageList(false) .CanFinish(this, &SProfileWizardUI::CanFinish) .FinishButtonText(LOCTEXT("FinishButtonText", "Create Profile")) .FinishButtonToolTip(LOCTEXT("FinishButtonToolTip", "Creates the launcher profiles for packaging a simple application and downloadable content.")) .OnCanceled(this, &SProfileWizardUI::CancelClicked) .OnFinished(this, &SProfileWizardUI::FinishClicked) .PageFooter() [ SNew(SBorder) .Visibility(this, &SProfileWizardUI::GetGlobalErrorLabelVisibility) .BorderImage(FAppStyle::GetBrush("NewClassDialog.ErrorLabelBorder")) .Padding(FMargin(0, 5)) .Content() [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .VAlign(VAlign_Center) .Padding(2.f) .AutoWidth() [ SNew(SImage) .Image(FAppStyle::GetBrush("MessageLog.Warning")) ] +SHorizontalBox::Slot() .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(this, &SProfileWizardUI::GetGlobalErrorLabelText) .TextStyle(FAppStyle::Get(), "NewClassDialog.ErrorLabelFont") ] ] ] // // Destination page // +SWizard::Page() .CanShow(true) [ SNew(SVerticalBox) // Destination page title +SVerticalBox::Slot() .AutoHeight() .Padding(0) [ SNew(STextBlock) .TextStyle(FAppStyle::Get(), "NewClassDialog.PageTitle") .Text(this, &SProfileWizardUI::GetDestinationPageTitleText) ] // Title spacer +SVerticalBox::Slot() .AutoHeight() .Padding(0, 2, 0, 8) [ SNew(SSeparator) ] // Destination page description +SVerticalBox::Slot() .AutoHeight() .Padding(0, 10) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .FillWidth(1.f) .VAlign(VAlign_Center) [ SNew(STextBlock) .AutoWrapText(true) .Text(this, &SProfileWizardUI::GetDestinationPageDescriptionText) ] ] // Destination page settings +SVerticalBox::Slot() .AutoHeight() [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("ToolPanel.GroupBorder")) .Padding(8.0) [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() [ SNew(STextBlock) .Text(LOCTEXT("DestinationDirectoryTitle", "Specify a folder where the resulting executable and Cloud distribution content will be stored:")) ] + SVerticalBox::Slot() .AutoHeight() .Padding(0.0, 4.0, 0.0, 0.0) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .FillWidth(1.0) .Padding(0.0, 0.0, 0.0, 3.0) [ // archive path text box SNew(SEditableTextBox) .Text(this, &SProfileWizardUI::GetDestinationDirectoryText) .OnTextCommitted(this, &SProfileWizardUI::OnDestinationDirectoryTextCommitted) ] + SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Right) .Padding(4.0, 0.0, 0.0, 0.0) [ // browse button SNew(SButton) .ContentPadding(FMargin(6.0, 2.0)) .Text(LOCTEXT("BrowseButtonText", "Browse...")) .ToolTipText(LOCTEXT("BrowseButtonToolTip", "Browse for the directory")) .OnClicked(this, &SProfileWizardUI::HandleBrowseDestinationButtonClicked) ] ] ] ] ] // // Distributable App page // +SWizard::Page() .CanShow(this, &SProfileWizardUI::CanShowApplicationPage) [ SNew(SVerticalBox) // Application page title +SVerticalBox::Slot() .AutoHeight() .Padding(0) [ SNew(STextBlock) .TextStyle(FAppStyle::Get(), "NewClassDialog.PageTitle") .Text(this, &SProfileWizardUI::GetApplicationPageTitleText) ] // Title spacer +SVerticalBox::Slot() .AutoHeight() .Padding(0, 2, 0, 8) [ SNew(SSeparator) ] // Application page description +SVerticalBox::Slot() .AutoHeight() .Padding(0, 10) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .FillWidth(1.f) .VAlign(VAlign_Center) [ SNew(STextBlock) .AutoWrapText(true) .Text(this, &SProfileWizardUI::GetApplicationPageDescriptionText) ] ] // Application page build settings +SVerticalBox::Slot() .AutoHeight() .Padding(0, 10) [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("ToolPanel.GroupBorder")) .Padding(8.0) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(LOCTEXT("AppConfigurationComboBoxLabel", "Build Configuration:")) ] + SHorizontalBox::Slot() .AutoWidth() [ SNew(SComboButton) .VAlign(VAlign_Center) .ButtonContent() [ SNew(STextBlock) .Font(FCoreStyle::Get().GetFontStyle(TEXT("NormalFont"))) .Text(this, &SProfileWizardUI::GetBuildConfigurationSelectorText) ] .ContentPadding(FMargin(4.0f, 2.0f)) .MenuContent() [ MakeBuildConfigurationMenuContent() ] ] ] ] // Application page summary and map list +SVerticalBox::Slot() .FillHeight(1.0) [ SNew(SHorizontalBox) // Application page summary + SHorizontalBox::Slot() .FillWidth(0.5f) [ SNew(STextBlock) .AutoWrapText(true) .Text(this, &SProfileWizardUI::GetApplicationPageSummaryText) ] // Application map list + SHorizontalBox::Slot() .FillWidth(0.5f) [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("ToolPanel.GroupBorder")) .Padding(8.0f) [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() [ SNew(STextBlock) .Text(LOCTEXT("AppCookedMapsLabel", "Choose a map(s) to distribute with an application:")) ] + SVerticalBox::Slot() .FillHeight(1.0) .Padding(0.0f, 2.0f, 0.0f, 0.0f) [ SNew(SListView<TSharedPtr<FString>>) .ListItemsSource(&ProjectMapList) .OnGenerateRow(this, &SProfileWizardUI::HandleMapListViewGenerateRow, EProfileTarget::Application) .SelectionMode(ESelectionMode::None) ] ] ] ] ] // // Downloadable content page (DLC) // +SWizard::Page() .CanShow(this, &SProfileWizardUI::CanShowDLCPage) [ SNew(SVerticalBox) // DLC page title +SVerticalBox::Slot() .AutoHeight() .Padding(0) [ SNew(STextBlock) .TextStyle(FAppStyle::Get(), "NewClassDialog.PageTitle") .Text(this, &SProfileWizardUI::GetDLCPageTitleText) ] // Title spacer +SVerticalBox::Slot() .AutoHeight() .Padding(0, 2, 0, 8) [ SNew(SSeparator) ] // DLC page description +SVerticalBox::Slot() .AutoHeight() .Padding(0, 10) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .FillWidth(1.f) .VAlign(VAlign_Center) [ SNew(STextBlock) .AutoWrapText(true) .Text(this, &SProfileWizardUI::GetDLCPageDescriptionText) ] ] + SVerticalBox::Slot() .FillHeight(1.0) [ SNew(SHorizontalBox) // DLC cooked flavors + SHorizontalBox::Slot() .Padding(4.0f) [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("ToolPanel.GroupBorder")) .Padding(8.0f) [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() [ SNew(STextBlock) .Text(LOCTEXT("DLCCookedPlatformsLabel", "Choose a texture format for downloadable content:")) ] + SVerticalBox::Slot() .FillHeight(1.0) .Padding(0.0f, 2.0f, 0.0f, 0.0f) [ SNew(SListView<TSharedPtr<FString>>) .ListItemsSource(&DLCFlavorList) .OnGenerateRow(this, &SProfileWizardUI::HandleCookFlavorViewGenerateRow) .SelectionMode(ESelectionMode::None) .IsEnabled(this, &SProfileWizardUI::IsCookFlavorEnabled) ] ] ] // DLC maps + SHorizontalBox::Slot() .Padding(4.0f) [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("ToolPanel.GroupBorder")) .Padding(8.0f) [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() [ SNew(STextBlock) .Text(LOCTEXT("DLCCookedMapsLabel", "Choose a map(s) to include into downloadable content:")) ] + SVerticalBox::Slot() .FillHeight(1.0) .Padding(0.0f, 2.0f, 0.0f, 0.0f) [ SNew(SListView<TSharedPtr<FString>>) .ListItemsSource(&ProjectMapList) .OnGenerateRow(this, &SProfileWizardUI::HandleMapListViewGenerateRow, EProfileTarget::DLC) .SelectionMode(ESelectionMode::None) ] // Select All/No maps shortcuts + SVerticalBox::Slot() .AutoHeight() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .FillWidth(1.0f) .HAlign(HAlign_Right) [ SNew(STextBlock) .Text(LOCTEXT("SelectLabel", "Select:")) ] + SHorizontalBox::Slot() .AutoWidth() .Padding(8.0f, 0.0f) [ // all maps link SNew(SHyperlink) .OnNavigate(this, &SProfileWizardUI::HandleAllMapsButton, true, EProfileTarget::DLC) .Text(LOCTEXT("AllDLCCookedMapsButtonLabel", "All")) .ToolTipText(LOCTEXT("AllDLCCookedMapsButtonTooltip", "Select all maps.")) ] + SHorizontalBox::Slot() .AutoWidth() [ // no maps hyper link SNew(SHyperlink) .OnNavigate(this, &SProfileWizardUI::HandleAllMapsButton, false, EProfileTarget::DLC) .Text(LOCTEXT("NoDLCCookedMapsButtonLabel", "None")) .ToolTipText(LOCTEXT("NoDLCCookedMapsButtonTooltip", "Deselect all maps.")) ] ] ] ] ] ] ] ] ]
```

<a id="sym-174951"></a>

## SProfileWizardUI::MakeBuildConfigurationMenuContent

Plugins/Editor/MobileLauncherProfileWizard/Source/MobileLauncherProfileWizard/Private/SProfileWizardUI.cpp, строка 466 · function

```
END_SLATE_FUNCTION_BUILD_OPTIMIZATION TSharedRef<SWidget> SProfileWizardUI::MakeBuildConfigurationMenuContent()
```

AST · строки 466–497

```
468 Операция — struct FConfigInfo { FText ToolTip; EBuildConfiguration Configuration; }
474 Объявляет — const static FConfigInfo Configurations[] = { { LOCTEXT("DebugActionHint", "Debug configuration."), EBuildConfiguration::Debug }, { LOCTEXT("DebugGameActionHint", "DebugGame configuration."), EBuildConfiguration::DebugGame }, { LOCTEXT("DevelopmentActionHint", "Development configuration."), EBuildConfiguration::Development }, { LOCTEXT("ShippingActionHint", "Shipping configuration."), EBuildConfiguration::Shipping }, { LOCTEXT("TestActionHint", "Test configuration."), EBuildConfiguration::Test } };
484 Объявляет — FMenuBuilder MenuBuilder(true, NULL);
486 Перебор — for (const FConfigInfo& ConfigInfo : Configurations)
488   Если (FInstalledPlatformInfo::Get().IsValidConfiguration(ConfigInfo.Configuration))
490     Объявляет — FUIAction UIAction(FExecuteAction::CreateSP(this, &SProfileWizardUI::HandleBuildConfigurationMenuEntryClicked, ConfigInfo.Configuration));
491     Вызывает MenuBuilder.AddMenuEntry(EBuildConfigurations::ToText(ConfigInfo.Configuration), ConfigInfo.ToolTip, FSlateIcon(), UIAction)
496 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-174952"></a>

## SProfileWizardUI::HandleBuildConfigurationMenuEntryClicked

Plugins/Editor/MobileLauncherProfileWizard/Source/MobileLauncherProfileWizard/Private/SProfileWizardUI.cpp, строка 499 · function

```
void SProfileWizardUI::HandleBuildConfigurationMenuEntryClicked(EBuildConfiguration InConfiguration)
```

Выполняет присваивание BuildConfiguration из InConfiguration. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 499–502

```
501 Записывает в BuildConfiguration значение InConfiguration
```

<a id="sym-174953"></a>

## SProfileWizardUI::GetBuildConfigurationSelectorText

Plugins/Editor/MobileLauncherProfileWizard/Source/MobileLauncherProfileWizard/Private/SProfileWizardUI.cpp, строка 504 · function

```
FText SProfileWizardUI::GetBuildConfigurationSelectorText() const
```

Возвращает результат EBuildConfigurations::ToText с аргументами BuildConfiguration. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 504–507

```
506 Возвращает EBuildConfigurations::ToText(BuildConfiguration)
```

<a id="sym-174954"></a>

## SProfileWizardUI::HandleMapListViewGenerateRow

Plugins/Editor/MobileLauncherProfileWizard/Source/MobileLauncherProfileWizard/Private/SProfileWizardUI.cpp, строка 509 · function

```
TSharedRef<ITableRow> SProfileWizardUI::HandleMapListViewGenerateRow(TSharedPtr<FString> InItem,const TSharedRef<STableViewBase> & OwnerTable,EProfileTarget::Type InProfileTarget)
```

AST · строки 509–524

```
511 Возвращает SNew(STableRow<TSharedPtr<FString>>, OwnerTable) .Style(FAppStyle::Get(), "NewClassDialog.ParentClassListView.TableRow") [ SNew(SCheckBox) .IsChecked(this, &SProfileWizardUI::HandleMapListViewCheckBoxIsChecked, InItem, InProfileTarget) .OnCheckStateChanged(this, &SProfileWizardUI::HandleMapListViewCheckBoxCheckStateChanged, InItem, InProfileTarget) .Padding(FMargin(6.0, 2.0)) [ SNew(STextBlock) .Text(FText::FromString(*InItem)) ] ]
```

<a id="sym-174955"></a>

## SProfileWizardUI::HandleMapListViewCheckBoxIsChecked

Plugins/Editor/MobileLauncherProfileWizard/Source/MobileLauncherProfileWizard/Private/SProfileWizardUI.cpp, строка 526 · function

```
ECheckBoxState SProfileWizardUI::HandleMapListViewCheckBoxIsChecked(TSharedPtr<FString> InMapName,EProfileTarget::Type InProfileTarget) const
```

AST · строки 526–529

```
528 Возвращает SelectedMaps[InProfileTarget].Contains(*InMapName) ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-174956"></a>

## SProfileWizardUI::HandleMapListViewCheckBoxCheckStateChanged

Plugins/Editor/MobileLauncherProfileWizard/Source/MobileLauncherProfileWizard/Private/SProfileWizardUI.cpp, строка 531 · function

```
void SProfileWizardUI::HandleMapListViewCheckBoxCheckStateChanged(ECheckBoxState NewState,TSharedPtr<FString> InMapName,EProfileTarget::Type InProfileTarget)
```

AST · строки 531–541

```
533 Если (NewState == ECheckBoxState::Checked)
535   Вызывает SelectedMaps[InProfileTarget].Add(*InMapName)
537 Иначе
539   Вызывает SelectedMaps[InProfileTarget].Remove(*InMapName)
```

<a id="sym-174957"></a>

## SProfileWizardUI::CanShowApplicationPage

Plugins/Editor/MobileLauncherProfileWizard/Source/MobileLauncherProfileWizard/Private/SProfileWizardUI.cpp, строка 543 · function

```
bool SProfileWizardUI::CanShowApplicationPage() const
```

AST · строки 543–546

```
545 Возвращает !ArchiveDirectory.IsEmpty()
```

<a id="sym-174958"></a>

## SProfileWizardUI::CanShowDLCPage

Plugins/Editor/MobileLauncherProfileWizard/Source/MobileLauncherProfileWizard/Private/SProfileWizardUI.cpp, строка 548 · function

```
bool SProfileWizardUI::CanShowDLCPage() const
```

AST · строки 548–551

```
550 Возвращает SelectedMaps[EProfileTarget::Application].Num() > 0
```

<a id="sym-174959"></a>

## SProfileWizardUI::HandleCookFlavorViewGenerateRow

Plugins/Editor/MobileLauncherProfileWizard/Source/MobileLauncherProfileWizard/Private/SProfileWizardUI.cpp, строка 553 · function

```
TSharedRef<ITableRow> SProfileWizardUI::HandleCookFlavorViewGenerateRow(TSharedPtr<FString> InItem,const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 553–568

```
555 Возвращает SNew(STableRow<TSharedPtr<FString>>, OwnerTable) .Style(FAppStyle::Get(), "NewClassDialog.ParentClassListView.TableRow") [ SNew(SCheckBox) .IsChecked(this, &SProfileWizardUI::HandleCookFlavorViewCheckBoxIsChecked, InItem) .OnCheckStateChanged(this, &SProfileWizardUI::HandleCookFlavorViewCheckBoxCheckStateChanged, InItem) .Padding(FMargin(6.0, 2.0)) [ SNew(STextBlock) .Text(FText::FromString(*InItem)) ] ]
```

<a id="sym-174960"></a>

## SProfileWizardUI::HandleCookFlavorViewCheckBoxIsChecked

Plugins/Editor/MobileLauncherProfileWizard/Source/MobileLauncherProfileWizard/Private/SProfileWizardUI.cpp, строка 570 · function

```
ECheckBoxState SProfileWizardUI::HandleCookFlavorViewCheckBoxIsChecked(TSharedPtr<FString> InItem) const
```

AST · строки 570–573

```
572 Возвращает DLCSelectedFlavors.Contains(*InItem) ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-174961"></a>

## SProfileWizardUI::HandleCookFlavorViewCheckBoxCheckStateChanged

Plugins/Editor/MobileLauncherProfileWizard/Source/MobileLauncherProfileWizard/Private/SProfileWizardUI.cpp, строка 575 · function

```
void SProfileWizardUI::HandleCookFlavorViewCheckBoxCheckStateChanged(ECheckBoxState NewState,TSharedPtr<FString> InItem)
```

AST · строки 575–585

```
577 Если (NewState == ECheckBoxState::Checked)
579   Вызывает DLCSelectedFlavors.Add(*InItem)
581 Иначе
583   Вызывает DLCSelectedFlavors.Remove(*InItem)
```

<a id="sym-174962"></a>

## SProfileWizardUI::IsCookFlavorEnabled

Plugins/Editor/MobileLauncherProfileWizard/Source/MobileLauncherProfileWizard/Private/SProfileWizardUI.cpp, строка 587 · function

```
bool SProfileWizardUI::IsCookFlavorEnabled() const
```

AST · строки 587–590

```
589 Возвращает (DLCFlavorList.Num() > 1)
```

<a id="sym-174963"></a>

## SProfileWizardUI::HandleAllMapsButton

Plugins/Editor/MobileLauncherProfileWizard/Source/MobileLauncherProfileWizard/Private/SProfileWizardUI.cpp, строка 592 · function

```
void SProfileWizardUI::HandleAllMapsButton(bool bSelect,EProfileTarget::Type InProfileTarget)
```

AST · строки 592–605

```
594 Если (bSelect)
596   Перебор — for (const TSharedPtr<FString>& MapName : ProjectMapList)
598     Вызывает SelectedMaps[InProfileTarget].Add(*MapName)
601 Иначе
603   Вызывает SelectedMaps[InProfileTarget].Empty()
```

<a id="sym-174964"></a>

## SProfileWizardUI::GetApplicationPageTitleText

Plugins/Editor/MobileLauncherProfileWizard/Source/MobileLauncherProfileWizard/Private/SProfileWizardUI.cpp, строка 607 · function

```
FText SProfileWizardUI::GetApplicationPageTitleText() const
```

AST · строки 607–617

```
609 Если (ProfilePlatform == EProfilePlatform::Android)
611   Возвращает LOCTEXT("AppPageTitleAndroid", "Distributable APK")
613 Иначе
615   Возвращает LOCTEXT("AppPageTitleIOS", "Distributable Application")
```

<a id="sym-174965"></a>

## SProfileWizardUI::GetApplicationPageDescriptionText

Plugins/Editor/MobileLauncherProfileWizard/Source/MobileLauncherProfileWizard/Private/SProfileWizardUI.cpp, строка 619 · function

```
FText SProfileWizardUI::GetApplicationPageDescriptionText() const
```

Возвращает результат LOCTEXT с аргументами "AppPageDescription", "Creates a launcher profile for a minimal distributable application". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 619–622

```
621 Возвращает LOCTEXT("AppPageDescription", "Creates a launcher profile for a minimal distributable application")
```

<a id="sym-174966"></a>

## SProfileWizardUI::GetApplicationPageSummaryText

Plugins/Editor/MobileLauncherProfileWizard/Source/MobileLauncherProfileWizard/Private/SProfileWizardUI.cpp, строка 624 · function

```
FText SProfileWizardUI::GetApplicationPageSummaryText() const
```

AST · строки 624–630

```
626 Объявляет — FFormatNamedArguments Args;
627 Вызывает Args.Add(TEXT("PlatformStore"), ProfilePlatform == EProfilePlatform::Android ? ProfileWizardUI::PlatformStoreAndroid : ProfileWizardUI::PlatformStoreIOS)
629 Возвращает FText::Format(LOCTEXT("AppPageSummary", "Only the contents referenced by the map(s) you choose will be packaged into the application for upload to the {PlatformStore}. Typically you should choose only a single map which contains a Level Blueprint to kick off the BuildPatchServices code, and some UMG user interface to show the download progress and any error conditions."), Args)
```

<a id="sym-174967"></a>

## SProfileWizardUI::GetDLCPageTitleText

Plugins/Editor/MobileLauncherProfileWizard/Source/MobileLauncherProfileWizard/Private/SProfileWizardUI.cpp, строка 632 · function

```
FText SProfileWizardUI::GetDLCPageTitleText() const
```

Возвращает результат LOCTEXT с аргументами "DLCTitle", "Downloadable content". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 632–635

```
634 Возвращает LOCTEXT("DLCTitle", "Downloadable content")
```

<a id="sym-174968"></a>

## SProfileWizardUI::GetDLCPageDescriptionText

Plugins/Editor/MobileLauncherProfileWizard/Source/MobileLauncherProfileWizard/Private/SProfileWizardUI.cpp, строка 637 · function

```
FText SProfileWizardUI::GetDLCPageDescriptionText() const
```

AST · строки 637–647

```
639 Если (ProfilePlatform == EProfilePlatform::Android)
641   Возвращает LOCTEXT("DLCPageDesciptionAndroid", "Choose the texture formats you wish to support. The user's device will download the content in the most appropriate format for their device. Only the contents referenced by the map(s) you choose will be packaged into DLC.")
643 Иначе
645   Возвращает LOCTEXT("DLCPageDesciptionAndroidIOS", "Only the contents referenced by the map(s) you choose will be packaged into DLC.")
```

<a id="sym-174969"></a>

## SProfileWizardUI::GetNameErrorLabelVisibility

Plugins/Editor/MobileLauncherProfileWizard/Source/MobileLauncherProfileWizard/Private/SProfileWizardUI.cpp, строка 649 · function

```
EVisibility SProfileWizardUI::GetNameErrorLabelVisibility() const
```

AST · строки 649–652

```
651 Возвращает GetNameErrorLabelText().IsEmpty() ? EVisibility::Hidden : EVisibility::Visible
```

<a id="sym-174970"></a>

## SProfileWizardUI::GetNameErrorLabelText

Plugins/Editor/MobileLauncherProfileWizard/Source/MobileLauncherProfileWizard/Private/SProfileWizardUI.cpp, строка 654 · function

```
FText SProfileWizardUI::GetNameErrorLabelText() const
```

Возвращает результат FText::GetEmpty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 654–657

```
656 Возвращает FText::GetEmpty()
```

<a id="sym-174971"></a>

## SProfileWizardUI::GetGlobalErrorLabelVisibility

Plugins/Editor/MobileLauncherProfileWizard/Source/MobileLauncherProfileWizard/Private/SProfileWizardUI.cpp, строка 659 · function

```
EVisibility SProfileWizardUI::GetGlobalErrorLabelVisibility() const
```

AST · строки 659–662

```
661 Возвращает GetGlobalErrorLabelText().IsEmpty() ? EVisibility::Collapsed : EVisibility::Visible
```

<a id="sym-174972"></a>

## SProfileWizardUI::GetGlobalErrorLabelText

Plugins/Editor/MobileLauncherProfileWizard/Source/MobileLauncherProfileWizard/Private/SProfileWizardUI.cpp, строка 664 · function

```
FText SProfileWizardUI::GetGlobalErrorLabelText() const
```

Возвращает результат FText::GetEmpty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 664–667

```
666 Возвращает FText::GetEmpty()
```

<a id="sym-174973"></a>

## SProfileWizardUI::CancelClicked

Plugins/Editor/MobileLauncherProfileWizard/Source/MobileLauncherProfileWizard/Private/SProfileWizardUI.cpp, строка 669 · function

```
void SProfileWizardUI::CancelClicked()
```

Передаёт управление CloseContainingWindow без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 669–672

```
671 Вызывает CloseContainingWindow()
```

<a id="sym-174974"></a>

## SProfileWizardUI::CanFinish

Plugins/Editor/MobileLauncherProfileWizard/Source/MobileLauncherProfileWizard/Private/SProfileWizardUI.cpp, строка 674 · function

```
bool SProfileWizardUI::CanFinish() const
```

AST · строки 674–680

```
676 Объявляет — const bool bMapsSelected = (SelectedMaps[EProfileTarget::Application].Num() > 0 && SelectedMaps[EProfileTarget::DLC].Num() > 0);
677 Объявляет — const bool bCookFlavorSelected = (DLCSelectedFlavors.Num() > 0);
679 Возвращает bMapsSelected && bCookFlavorSelected
```

<a id="sym-174975"></a>

## SProfileWizardUI::FinishClicked

Plugins/Editor/MobileLauncherProfileWizard/Source/MobileLauncherProfileWizard/Private/SProfileWizardUI.cpp, строка 682 · function

```
void SProfileWizardUI::FinishClicked()
```

AST · строки 682–696

```
684 Вызывает check(CanFinish())
686 Объявляет — FProfileParameters Parameters;
687 Записывает в Parameters.BuildConfiguration значение BuildConfiguration
688 Записывает в Parameters.ArchiveDirectory значение ArchiveDirectory
689 Записывает в Parameters.AppMaps значение SelectedMaps[EProfileTarget::Application].Array()
690 Записывает в Parameters.DLCMaps значение SelectedMaps[EProfileTarget::DLC].Array()
691 Записывает в Parameters.DLCCookFlavors значение DLCSelectedFlavors.Array()
693 Вызывает OnCreateProfileEvent.Execute(Parameters)
695 Вызывает CloseContainingWindow()
```

<a id="sym-174976"></a>

## SProfileWizardUI::CacheProjectMapList

Plugins/Editor/MobileLauncherProfileWizard/Source/MobileLauncherProfileWizard/Private/SProfileWizardUI.cpp, строка 698 · function

```
void SProfileWizardUI::CacheProjectMapList()
```

AST · строки 698–709

```
700 Вызывает ProjectMapList.Reset()
702 Объявляет — FString BaseProjectPath = FPaths::GetPath(ProjectPath);
703 Объявляет — TArray<FString> AvailableMaps = FGameProjectHelper::GetAvailableMaps(BaseProjectPath, false, true);
705 Перебор — for (const FString& MapName : AvailableMaps)
707   Вызывает ProjectMapList.Add(MakeShareable(new FString(MapName)))
```

<a id="sym-174977"></a>

## SProfileWizardUI::CacheCookFlavorsList

Plugins/Editor/MobileLauncherProfileWizard/Source/MobileLauncherProfileWizard/Private/SProfileWizardUI.cpp, строка 711 · function

```
void SProfileWizardUI::CacheCookFlavorsList()
```

AST · строки 711–738

```
713 Объявляет — using namespace PlatformInfo;
715 Объявляет — static const FName AndroidVanillaName = FName("Android");
716 Объявляет — static const FName IOSVanillaName = FName("IOS");
717 Объявляет — const FName& TargetPlatformName = (ProfilePlatform == EProfilePlatform::Android ? AndroidVanillaName : IOSVanillaName);
719 Вызывает DLCFlavorList.Empty()
721 Объявляет — const PlatformInfo::FTargetPlatformInfo* Info = FindPlatformInfo(TargetPlatformName);
722 Перебор — for (const FTargetPlatformInfo* PlatformFlaworInfo : Info->Flavors)
724   Вызывает DLCFlavorList.Add(MakeShareable(new FString(PlatformFlaworInfo->Name.ToString())))
728 Если (DLCFlavorList.Num() == 0)
730   Вызывает DLCFlavorList.Add(MakeShareable(new FString(TargetPlatformName.ToString())))
734 Если (DLCFlavorList.Num() == 1)
736   Вызывает DLCSelectedFlavors.Add(*DLCFlavorList[0].Get())
```

<a id="sym-174978"></a>

## SProfileWizardUI::CloseContainingWindow

Plugins/Editor/MobileLauncherProfileWizard/Source/MobileLauncherProfileWizard/Private/SProfileWizardUI.cpp, строка 740 · function

```
void SProfileWizardUI::CloseContainingWindow()
```

AST · строки 740–748

```
742 Объявляет — TSharedPtr<SWindow> ContainingWindow = FSlateApplication::Get().FindWidgetWindow(AsShared());
744 Если (ContainingWindow.IsValid())
746   Вызывает ContainingWindow->RequestDestroyWindow()
```

<a id="sym-174979"></a>

## SProfileWizardUI::GetDestinationPageTitleText

Plugins/Editor/MobileLauncherProfileWizard/Source/MobileLauncherProfileWizard/Private/SProfileWizardUI.cpp, строка 750 · function

```
FText SProfileWizardUI::GetDestinationPageTitleText() const
```

AST · строки 750–760

```
752 Если (ProfilePlatform == EProfilePlatform::Android)
754   Возвращает LOCTEXT("AndroidDestinationPageTitle", "Minimal Android APK + DLC")
756 Иначе
758   Возвращает LOCTEXT("IOSDestinationPageTitle", "Minimal IOS App + DLC")
```

<a id="sym-174980"></a>

## SProfileWizardUI::GetDestinationPageDescriptionText

Plugins/Editor/MobileLauncherProfileWizard/Source/MobileLauncherProfileWizard/Private/SProfileWizardUI.cpp, строка 762 · function

```
FText SProfileWizardUI::GetDestinationPageDescriptionText() const
```

AST · строки 762–774

```
764 Объявляет — const static FText PlatformDLCIOS(LOCTEXT("PlatformDLCIOS", "The second profile packages the latest content and divides it to chunks files which should be uploaded to the Cloud"));
765 Объявляет — const static FText PlatformDLCAndroid(LOCTEXT("PlatformDLCAndroid", "The second profile packages the latest content for each texture format you want to support. The packaged data is divided into chunk files which should be uploaded to the Cloud"));
767 Объявляет — FFormatNamedArguments Args;
768 Вызывает Args.Add(TEXT("PlatformName"), ProfilePlatform == EProfilePlatform::Android ? ProfileWizardUI::PlatformNameAndroid : ProfileWizardUI::PlatformNameIOS)
769 Вызывает Args.Add(TEXT("PlatformStore"), ProfilePlatform == EProfilePlatform::Android ? ProfileWizardUI::PlatformStoreAndroid : ProfileWizardUI::PlatformStoreIOS)
770 Вызывает Args.Add(TEXT("PlatformDLC"), ProfilePlatform == EProfilePlatform::Android ? PlatformDLCAndroid : PlatformDLCIOS)
772 Возвращает FText::Format(LOCTEXT("DestinationPageDescription", "This wizard will create two Project Launcher profiles designed to help you package your {PlatformName} game so that the majority of the game's contents, and future content updates, can distributed to your users via HTTP from a Cloud provider or Content Distribution Network when the user launches your app. The first profile is used to generate a small {PlatformName} executable for distribution to the {PlatformStore}. This executable will contain Unreal Engine and your game code, but only the minimum assets required to display the download user interface to the user, while they download your game's latest content to their device. {PlatformDLC}.\n\nThe executable needs code added to use the BuildPatchServices module to download the only the necessary chunks to the user's device and reconstruct the contents file before launching your game."), Args)
```

<a id="sym-174981"></a>

## SProfileWizardUI::GetDestinationDirectoryText

Plugins/Editor/MobileLauncherProfileWizard/Source/MobileLauncherProfileWizard/Private/SProfileWizardUI.cpp, строка 776 · function

```
FText SProfileWizardUI::GetDestinationDirectoryText() const
```

Возвращает результат FText::FromString с аргументами ArchiveDirectory. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 776–779

```
778 Возвращает FText::FromString(ArchiveDirectory)
```

<a id="sym-174982"></a>

## SProfileWizardUI::OnDestinationDirectoryTextCommitted

Plugins/Editor/MobileLauncherProfileWizard/Source/MobileLauncherProfileWizard/Private/SProfileWizardUI.cpp, строка 781 · function

```
void SProfileWizardUI::OnDestinationDirectoryTextCommitted(const FText & InText,ETextCommit::Type CommitInfo)
```

AST · строки 781–784

```
783 Записывает в ArchiveDirectory значение InText.ToString()
```

<a id="sym-174983"></a>

## SProfileWizardUI::HandleBrowseDestinationButtonClicked

Plugins/Editor/MobileLauncherProfileWizard/Source/MobileLauncherProfileWizard/Private/SProfileWizardUI.cpp, строка 786 · function

```
FReply SProfileWizardUI::HandleBrowseDestinationButtonClicked()
```

AST · строки 786–814

```
788 Объявляет — IDesktopPlatform* DesktopPlatform = FDesktopPlatformModule::Get();
789 Если (DesktopPlatform)
791   Объявляет — TSharedPtr<SWindow> ParentWindow = FSlateApplication::Get().FindWidgetWindow(AsShared());
792   Объявляет — void* ParentWindowHandle = (ParentWindow.IsValid() && ParentWindow->GetNativeWindow().IsValid()) ? ParentWindow->GetNativeWindow()->GetOSWindowHandle() : nullptr;
794   Объявляет — FString FolderPath;
795   Объявляет — const bool bFolderSelected = DesktopPlatform->OpenDirectoryDialog( ParentWindowHandle, LOCTEXT("FolderDialogTitle", "Choose a directory").ToString(), ArchiveDirectory, FolderPath );
802   Если (bFolderSelected)
804     Если (!FolderPath.EndsWith(TEXT("/")))
806       Обновляет FolderPath операцией += с TEXT("/")
809     Записывает в ArchiveDirectory значение FolderPath
813 Возвращает FReply::Handled()
```

<a id="sym-174984"></a>

## DECLARE_DELEGATE_OneParam

Plugins/Editor/MobileLauncherProfileWizard/Source/MobileLauncherProfileWizard/Private/SProfileWizardUI.h, строка 44 · prototype

```
DECLARE_DELEGATE_OneParam(FCreateProfileEvent,const FProfileParameters &)
```

Явное объявление · строки 44–44

```
Объявляет одноадресный делегат. Аргументы объявления — (FCreateProfileEvent,const FProfileParameters &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-174985"></a>

## SProfileWizardUI::SProfileWizardUI

Plugins/Editor/MobileLauncherProfileWizard/Source/MobileLauncherProfileWizard/Private/SProfileWizardUI.h, строка 49 · prototype

```
SProfileWizardUI::SProfileWizardUI()
```

[Разбор связанной реализации](symbols-0175.md#sym-174949)

<a id="sym-174986"></a>

## SProfileWizardUI::SLATE_BEGIN_ARGS

Plugins/Editor/MobileLauncherProfileWizard/Source/MobileLauncherProfileWizard/Private/SProfileWizardUI.h, строка 51 · function

```
SProfileWizardUI::SLATE_BEGIN_ARGS(SProfileWizardUI)
```

AST · строки 51–52

```
52 Пустое тело функции.
```

<a id="sym-174987"></a>

## SProfileWizardUI::SLATE_ARGUMENT

Plugins/Editor/MobileLauncherProfileWizard/Source/MobileLauncherProfileWizard/Private/SProfileWizardUI.h, строка 55 · prototype

```
SProfileWizardUI::SLATE_ARGUMENT(EProfilePlatform::Type,ProfilePlatform)
```

[Одноимённые определения макроса](macros.md#macro-1803)

Комментарий исходника

```
** Platform we target */
```

<a id="sym-174988"></a>

## SProfileWizardUI::MakeBuildConfigurationMenuContent

Plugins/Editor/MobileLauncherProfileWizard/Source/MobileLauncherProfileWizard/Private/SProfileWizardUI.h, строка 70 · prototype

```
TSharedRef<SWidget> SProfileWizardUI::MakeBuildConfigurationMenuContent()
```

Комментарий исходника

```
Generate menu content for build configuration widget
```

<a id="sym-174989"></a>

## SProfileWizardUI::HandleBuildConfigurationMenuEntryClicked

Plugins/Editor/MobileLauncherProfileWizard/Source/MobileLauncherProfileWizard/Private/SProfileWizardUI.h, строка 73 · prototype

```
void SProfileWizardUI::HandleBuildConfigurationMenuEntryClicked(EBuildConfiguration Configuration)
```

[Разбор связанной реализации](symbols-0175.md#sym-174952)

Комментарий исходника

```
Handle build configuration selection
```

<a id="sym-174990"></a>

## SProfileWizardUI::GetBuildConfigurationSelectorText

Plugins/Editor/MobileLauncherProfileWizard/Source/MobileLauncherProfileWizard/Private/SProfileWizardUI.h, строка 76 · prototype

```
FText SProfileWizardUI::GetBuildConfigurationSelectorText() const
```

[Разбор связанной реализации](symbols-0175.md#sym-174953)

Комментарий исходника

```
Get a text for a selected build configuration
```

<a id="sym-174991"></a>

## SProfileWizardUI::HandleMapListViewGenerateRow

Plugins/Editor/MobileLauncherProfileWizard/Source/MobileLauncherProfileWizard/Private/SProfileWizardUI.h, строка 79 · prototype

```
TSharedRef<ITableRow> SProfileWizardUI::HandleMapListViewGenerateRow(TSharedPtr<FString> InItem,const TSharedRef<STableViewBase> & OwnerTable,EProfileTarget::Type InProfileTarget)
```

[Разбор связанной реализации](symbols-0175.md#sym-174954)

Комментарий исходника

```
Generate a widget for specified map
```

<a id="sym-174992"></a>

## SProfileWizardUI::HandleMapListViewCheckBoxIsChecked

Plugins/Editor/MobileLauncherProfileWizard/Source/MobileLauncherProfileWizard/Private/SProfileWizardUI.h, строка 82 · prototype

```
ECheckBoxState SProfileWizardUI::HandleMapListViewCheckBoxIsChecked(TSharedPtr<FString> InMapName,EProfileTarget::Type InProfileTarget) const
```

[Разбор связанной реализации](symbols-0175.md#sym-174955)

Комментарий исходника

```
Whether specified map is selected
```

<a id="sym-174993"></a>

## SProfileWizardUI::HandleMapListViewCheckBoxCheckStateChanged

Plugins/Editor/MobileLauncherProfileWizard/Source/MobileLauncherProfileWizard/Private/SProfileWizardUI.h, строка 85 · prototype

```
void SProfileWizardUI::HandleMapListViewCheckBoxCheckStateChanged(ECheckBoxState NewState,TSharedPtr<FString> InMapName,EProfileTarget::Type InProfileTarget)
```

[Разбор связанной реализации](symbols-0175.md#sym-174956)

Комментарий исходника

```
Handle specified map state
```

<a id="sym-174994"></a>

## SProfileWizardUI::HandleCookFlavorViewGenerateRow

Plugins/Editor/MobileLauncherProfileWizard/Source/MobileLauncherProfileWizard/Private/SProfileWizardUI.h, строка 88 · prototype

```
TSharedRef<ITableRow> SProfileWizardUI::HandleCookFlavorViewGenerateRow(TSharedPtr<FString> InItem,const TSharedRef<STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-0175.md#sym-174959)

Комментарий исходника

```
Generate a widget for specified cook flavor
```

<a id="sym-174995"></a>

## SProfileWizardUI::HandleCookFlavorViewCheckBoxIsChecked

Plugins/Editor/MobileLauncherProfileWizard/Source/MobileLauncherProfileWizard/Private/SProfileWizardUI.h, строка 91 · prototype

```
ECheckBoxState SProfileWizardUI::HandleCookFlavorViewCheckBoxIsChecked(TSharedPtr<FString> InItem) const
```

[Разбор связанной реализации](symbols-0175.md#sym-174960)

Комментарий исходника

```
Whether specified cook flavor is selected
```

<a id="sym-174996"></a>

## SProfileWizardUI::HandleCookFlavorViewCheckBoxCheckStateChanged

Plugins/Editor/MobileLauncherProfileWizard/Source/MobileLauncherProfileWizard/Private/SProfileWizardUI.h, строка 94 · prototype

```
void SProfileWizardUI::HandleCookFlavorViewCheckBoxCheckStateChanged(ECheckBoxState NewState,TSharedPtr<FString> InMapName)
```

[Разбор связанной реализации](symbols-0175.md#sym-174961)

Комментарий исходника

```
Handle specified cook flavor state
```

<a id="sym-174997"></a>

## SProfileWizardUI::IsCookFlavorEnabled

Plugins/Editor/MobileLauncherProfileWizard/Source/MobileLauncherProfileWizard/Private/SProfileWizardUI.h, строка 97 · prototype

```
bool SProfileWizardUI::IsCookFlavorEnabled() const
```

[Разбор связанной реализации](symbols-0175.md#sym-174962)

Комментарий исходника

```
Whether cook flavor list widget in enabled
```

<a id="sym-174998"></a>

## SProfileWizardUI::HandleAllMapsButton

Plugins/Editor/MobileLauncherProfileWizard/Source/MobileLauncherProfileWizard/Private/SProfileWizardUI.h, строка 100 · prototype

```
void SProfileWizardUI::HandleAllMapsButton(bool bSelect,EProfileTarget::Type InProfileTarget)
```

[Разбор связанной реализации](symbols-0175.md#sym-174963)

Комментарий исходника

```
Handle select all/no maps button
```

<a id="sym-174999"></a>

## SProfileWizardUI::CanShowApplicationPage

Plugins/Editor/MobileLauncherProfileWizard/Source/MobileLauncherProfileWizard/Private/SProfileWizardUI.h, строка 103 · prototype

```
bool SProfileWizardUI::CanShowApplicationPage() const
```

[Разбор связанной реализации](symbols-0175.md#sym-174957)

Комментарий исходника

```
Whether wizard can proceed to Application page
```

<a id="sym-175000"></a>

## SProfileWizardUI::CanShowDLCPage

Plugins/Editor/MobileLauncherProfileWizard/Source/MobileLauncherProfileWizard/Private/SProfileWizardUI.h, строка 106 · prototype

```
bool SProfileWizardUI::CanShowDLCPage() const
```

[Разбор связанной реализации](symbols-0175.md#sym-174958)

Комментарий исходника

```
Whether wizard can proceed to DLC page
```

