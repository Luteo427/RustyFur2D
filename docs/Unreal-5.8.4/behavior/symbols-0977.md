# Записи 976001–977000

[По модулям](README.md) · [Предыдущий том](symbols-0976.md) · [Следующий том](symbols-0978.md)

<a id="sym-976001"></a>

## UE::Insights::NetworkingProfiler::SNetStatsView::GroupBy_GetSelectedText

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsView.h, строка 198 · prototype

```
FText UE::Insights::NetworkingProfiler::SNetStatsView::GroupBy_GetSelectedText() const
```

[Разбор связанной реализации](symbols-0976.md#sym-975915)

<a id="sym-976002"></a>

## UE::Insights::NetworkingProfiler::SNetStatsView::GroupBy_GetSelectedTooltipText

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsView.h, строка 200 · prototype

```
FText UE::Insights::NetworkingProfiler::SNetStatsView::GroupBy_GetSelectedTooltipText() const
```

[Разбор связанной реализации](symbols-0976.md#sym-975916)

<a id="sym-976003"></a>

## UE::Insights::NetworkingProfiler::SNetStatsView::GetDefaultColumnBeingSorted

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsView.h, строка 205 · prototype

```
const FName UE::Insights::NetworkingProfiler::SNetStatsView::GetDefaultColumnBeingSorted()
```

[Разбор связанной реализации](symbols-0976.md#sym-975917)

<a id="sym-976004"></a>

## UE::Insights::NetworkingProfiler::SNetStatsView::GetDefaultColumnSortMode

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsView.h, строка 206 · prototype

```
const EColumnSortMode::Type UE::Insights::NetworkingProfiler::SNetStatsView::GetDefaultColumnSortMode()
```

[Разбор связанной реализации](symbols-0976.md#sym-975918)

<a id="sym-976005"></a>

## UE::Insights::NetworkingProfiler::SNetStatsView::CreateSortings

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsView.h, строка 208 · prototype

```
void UE::Insights::NetworkingProfiler::SNetStatsView::CreateSortings()
```

[Разбор связанной реализации](symbols-0976.md#sym-975919)

<a id="sym-976006"></a>

## UE::Insights::NetworkingProfiler::SNetStatsView::UpdateCurrentSortingByColumn

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsView.h, строка 210 · prototype

```
void UE::Insights::NetworkingProfiler::SNetStatsView::UpdateCurrentSortingByColumn()
```

[Разбор связанной реализации](symbols-0976.md#sym-975920)

<a id="sym-976007"></a>

## UE::Insights::NetworkingProfiler::SNetStatsView::SortTreeNodes

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsView.h, строка 211 · prototype

```
void UE::Insights::NetworkingProfiler::SNetStatsView::SortTreeNodes()
```

[Разбор связанной реализации](symbols-0976.md#sym-975921)

<a id="sym-976008"></a>

## UE::Insights::NetworkingProfiler::SNetStatsView::SortTreeNodesRec

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsView.h, строка 212 · prototype

```
void UE::Insights::NetworkingProfiler::SNetStatsView::SortTreeNodesRec(FNetEventNode & Node,const ITableCellValueSorter & Sorter)
```

[Разбор связанной реализации](symbols-0976.md#sym-975922)

<a id="sym-976009"></a>

## UE::Insights::NetworkingProfiler::SNetStatsView::GetSortModeForColumn

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsView.h, строка 214 · prototype

```
EColumnSortMode::Type UE::Insights::NetworkingProfiler::SNetStatsView::GetSortModeForColumn(const FName ColumnId) const
```

[Разбор связанной реализации](symbols-0976.md#sym-975923)

<a id="sym-976010"></a>

## UE::Insights::NetworkingProfiler::SNetStatsView::SetSortModeForColumn

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsView.h, строка 215 · prototype

```
void UE::Insights::NetworkingProfiler::SNetStatsView::SetSortModeForColumn(const FName & ColumnId,EColumnSortMode::Type SortMode)
```

[Разбор связанной реализации](symbols-0976.md#sym-975924)

<a id="sym-976011"></a>

## UE::Insights::NetworkingProfiler::SNetStatsView::OnSortModeChanged

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsView.h, строка 216 · prototype

```
void UE::Insights::NetworkingProfiler::SNetStatsView::OnSortModeChanged(const EColumnSortPriority::Type SortPriority,const FName & ColumnId,const EColumnSortMode::Type SortMode)
```

[Разбор связанной реализации](symbols-0976.md#sym-975925)

<a id="sym-976012"></a>

## UE::Insights::NetworkingProfiler::SNetStatsView::HeaderMenu_SortMode_IsChecked

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsView.h, строка 222 · prototype

```
bool UE::Insights::NetworkingProfiler::SNetStatsView::HeaderMenu_SortMode_IsChecked(const FName ColumnId,const EColumnSortMode::Type InSortMode)
```

[Разбор связанной реализации](symbols-0976.md#sym-975926)

Комментарий исходника

```
SortMode (HeaderMenu)
```

<a id="sym-976013"></a>

## UE::Insights::NetworkingProfiler::SNetStatsView::HeaderMenu_SortMode_CanExecute

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsView.h, строка 223 · prototype

```
bool UE::Insights::NetworkingProfiler::SNetStatsView::HeaderMenu_SortMode_CanExecute(const FName ColumnId,const EColumnSortMode::Type InSortMode) const
```

[Разбор связанной реализации](symbols-0976.md#sym-975927)

<a id="sym-976014"></a>

## UE::Insights::NetworkingProfiler::SNetStatsView::HeaderMenu_SortMode_Execute

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsView.h, строка 224 · prototype

```
void UE::Insights::NetworkingProfiler::SNetStatsView::HeaderMenu_SortMode_Execute(const FName ColumnId,const EColumnSortMode::Type InSortMode)
```

[Разбор связанной реализации](symbols-0976.md#sym-975928)

<a id="sym-976015"></a>

## UE::Insights::NetworkingProfiler::SNetStatsView::ContextMenu_SortMode_IsChecked

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsView.h, строка 227 · prototype

```
bool UE::Insights::NetworkingProfiler::SNetStatsView::ContextMenu_SortMode_IsChecked(const EColumnSortMode::Type InSortMode)
```

[Разбор связанной реализации](symbols-0976.md#sym-975929)

Комментарий исходника

```
SortMode (ContextMenu)
```

<a id="sym-976016"></a>

## UE::Insights::NetworkingProfiler::SNetStatsView::ContextMenu_SortMode_CanExecute

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsView.h, строка 228 · prototype

```
bool UE::Insights::NetworkingProfiler::SNetStatsView::ContextMenu_SortMode_CanExecute(const EColumnSortMode::Type InSortMode) const
```

[Разбор связанной реализации](symbols-0976.md#sym-975930)

<a id="sym-976017"></a>

## UE::Insights::NetworkingProfiler::SNetStatsView::ContextMenu_SortMode_Execute

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsView.h, строка 229 · prototype

```
void UE::Insights::NetworkingProfiler::SNetStatsView::ContextMenu_SortMode_Execute(const EColumnSortMode::Type InSortMode)
```

[Разбор связанной реализации](symbols-0976.md#sym-975931)

<a id="sym-976018"></a>

## UE::Insights::NetworkingProfiler::SNetStatsView::ContextMenu_SortByColumn_IsChecked

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsView.h, строка 232 · prototype

```
bool UE::Insights::NetworkingProfiler::SNetStatsView::ContextMenu_SortByColumn_IsChecked(const FName ColumnId)
```

[Разбор связанной реализации](symbols-0976.md#sym-975932)

Комментарий исходника

```
SortByColumn (ContextMenu)
```

<a id="sym-976019"></a>

## UE::Insights::NetworkingProfiler::SNetStatsView::ContextMenu_SortByColumn_CanExecute

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsView.h, строка 233 · prototype

```
bool UE::Insights::NetworkingProfiler::SNetStatsView::ContextMenu_SortByColumn_CanExecute(const FName ColumnId) const
```

[Разбор связанной реализации](symbols-0976.md#sym-975933)

<a id="sym-976020"></a>

## UE::Insights::NetworkingProfiler::SNetStatsView::ContextMenu_SortByColumn_Execute

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsView.h, строка 234 · prototype

```
void UE::Insights::NetworkingProfiler::SNetStatsView::ContextMenu_SortByColumn_Execute(const FName ColumnId)
```

[Разбор связанной реализации](symbols-0976.md#sym-975934)

<a id="sym-976021"></a>

## UE::Insights::NetworkingProfiler::SNetStatsView::CanShowColumn

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsView.h, строка 240 · prototype

```
bool UE::Insights::NetworkingProfiler::SNetStatsView::CanShowColumn(const FName ColumnId) const
```

[Разбор связанной реализации](symbols-0976.md#sym-975935)

Комментарий исходника

```
ShowColumn
```

<a id="sym-976022"></a>

## UE::Insights::NetworkingProfiler::SNetStatsView::ShowColumn

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsView.h, строка 241 · prototype

```
void UE::Insights::NetworkingProfiler::SNetStatsView::ShowColumn(const FName ColumnId)
```

[Разбор связанной реализации](symbols-0976.md#sym-975936)

<a id="sym-976023"></a>

## UE::Insights::NetworkingProfiler::SNetStatsView::CanHideColumn

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsView.h, строка 244 · prototype

```
bool UE::Insights::NetworkingProfiler::SNetStatsView::CanHideColumn(const FName ColumnId) const
```

[Разбор связанной реализации](symbols-0976.md#sym-975937)

Комментарий исходника

```
HideColumn
```

<a id="sym-976024"></a>

## UE::Insights::NetworkingProfiler::SNetStatsView::HideColumn

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsView.h, строка 245 · prototype

```
void UE::Insights::NetworkingProfiler::SNetStatsView::HideColumn(const FName ColumnId)
```

[Разбор связанной реализации](symbols-0976.md#sym-975938)

<a id="sym-976025"></a>

## UE::Insights::NetworkingProfiler::SNetStatsView::IsColumnVisible

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsView.h, строка 248 · prototype

```
bool UE::Insights::NetworkingProfiler::SNetStatsView::IsColumnVisible(const FName ColumnId) const
```

[Разбор связанной реализации](symbols-0976.md#sym-975939)

Комментарий исходника

```
ToggleColumnVisibility
```

<a id="sym-976026"></a>

## UE::Insights::NetworkingProfiler::SNetStatsView::CanToggleColumnVisibility

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsView.h, строка 249 · prototype

```
bool UE::Insights::NetworkingProfiler::SNetStatsView::CanToggleColumnVisibility(const FName ColumnId) const
```

[Разбор связанной реализации](symbols-0976.md#sym-975940)

<a id="sym-976027"></a>

## UE::Insights::NetworkingProfiler::SNetStatsView::ToggleColumnVisibility

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsView.h, строка 250 · prototype

```
void UE::Insights::NetworkingProfiler::SNetStatsView::ToggleColumnVisibility(const FName ColumnId)
```

[Разбор связанной реализации](symbols-0976.md#sym-975941)

<a id="sym-976028"></a>

## UE::Insights::NetworkingProfiler::SNetStatsView::ContextMenu_ShowAllColumns_CanExecute

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsView.h, строка 253 · prototype

```
bool UE::Insights::NetworkingProfiler::SNetStatsView::ContextMenu_ShowAllColumns_CanExecute() const
```

[Разбор связанной реализации](symbols-0976.md#sym-975942)

Комментарий исходника

```
ShowAllColumns (ContextMenu)
```

<a id="sym-976029"></a>

## UE::Insights::NetworkingProfiler::SNetStatsView::ContextMenu_ShowAllColumns_Execute

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsView.h, строка 254 · prototype

```
void UE::Insights::NetworkingProfiler::SNetStatsView::ContextMenu_ShowAllColumns_Execute()
```

[Разбор связанной реализации](symbols-0976.md#sym-975943)

<a id="sym-976030"></a>

## UE::Insights::NetworkingProfiler::SNetStatsView::ContextMenu_ShowMinMaxMedColumns_CanExecute

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsView.h, строка 257 · prototype

```
bool UE::Insights::NetworkingProfiler::SNetStatsView::ContextMenu_ShowMinMaxMedColumns_CanExecute() const
```

Комментарий исходника

```
MinMaxMedColumns (ContextMenu)
```

<a id="sym-976031"></a>

## UE::Insights::NetworkingProfiler::SNetStatsView::ContextMenu_ShowMinMaxMedColumns_Execute

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsView.h, строка 258 · prototype

```
void UE::Insights::NetworkingProfiler::SNetStatsView::ContextMenu_ShowMinMaxMedColumns_Execute()
```

Реализация для этой записи пока не установлена.

<a id="sym-976032"></a>

## UE::Insights::NetworkingProfiler::SNetStatsView::ContextMenu_ResetColumns_CanExecute

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsView.h, строка 261 · prototype

```
bool UE::Insights::NetworkingProfiler::SNetStatsView::ContextMenu_ResetColumns_CanExecute() const
```

[Разбор связанной реализации](symbols-0976.md#sym-975944)

Комментарий исходника

```
ResetColumns (ContextMenu)
```

<a id="sym-976033"></a>

## UE::Insights::NetworkingProfiler::SNetStatsView::ContextMenu_ResetColumns_Execute

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsView.h, строка 262 · prototype

```
void UE::Insights::NetworkingProfiler::SNetStatsView::ContextMenu_ResetColumns_Execute()
```

[Разбор связанной реализации](symbols-0976.md#sym-975945)

<a id="sym-976034"></a>

## UE::Insights::NetworkingProfiler::SNetStatsViewTooltip::GetTableTooltip

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsViewTooltip.cpp, строка 35 · function

```
BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION TSharedPtr<SToolTip> UE::Insights::NetworkingProfiler::SNetStatsViewTooltip::GetTableTooltip(const FTable & Table)
```

AST · строки 35–62

```
37 Объявляет — TSharedPtr<SToolTip> ColumnTooltip = SNew(SToolTip) [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .Padding(2.0f) [ SNew(STextBlock) .Text(Table.GetDisplayName()) .TextStyle(FInsightsStyle::Get(), TEXT("TreeTable.TooltipBold")) ] + SVerticalBox::Slot() .AutoHeight() .Padding(2.0f) [ SNew(STextBlock) .Text(Table.GetDescription()) .TextStyle(FInsightsStyle::Get(), TEXT("TreeTable.Tooltip")) ] ];
61 Возвращает ColumnTooltip
```

<a id="sym-976035"></a>

## UE::Insights::NetworkingProfiler::SNetStatsViewTooltip::GetColumnTooltip

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsViewTooltip.cpp, строка 66 · function

```
TSharedPtr<SToolTip> UE::Insights::NetworkingProfiler::SNetStatsViewTooltip::GetColumnTooltip(const FTableColumn & Column)
```

AST · строки 66–93

```
68 Объявляет — TSharedPtr<SToolTip> ColumnTooltip = SNew(SToolTip) [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .Padding(2.0f) [ SNew(STextBlock) .Text(Column.GetTitleName()) .TextStyle(FInsightsStyle::Get(), TEXT("TreeTable.TooltipBold")) ] + SVerticalBox::Slot() .AutoHeight() .Padding(2.0f) [ SNew(STextBlock) .Text(Column.GetDescription()) .TextStyle(FInsightsStyle::Get(), TEXT("TreeTable.Tooltip")) ] ];
92 Возвращает ColumnTooltip
```

<a id="sym-976036"></a>

## UE::Insights::NetworkingProfiler::SNetStatsViewTooltip::GetRowTooltip

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsViewTooltip.cpp, строка 97 · function

```
TSharedPtr<SToolTip> UE::Insights::NetworkingProfiler::SNetStatsViewTooltip::GetRowTooltip(const TSharedPtr<FNetEventNode> NetEventNodePtr)
```

AST · строки 97–288

```
99 Объявляет — const TraceServices::FNetProfilerAggregatedStats& Stats = NetEventNodePtr->GetAggregatedStats();
101 Объявляет — const FText InstanceCountText = FText::AsNumber(Stats.InstanceCount);
103 Объявляет — const FText TotalInclusiveSizeText = FText::AsNumber(Stats.TotalInclusive);
104 Объявляет — const FText MaxInclusiveSizeText = FText::AsNumber(Stats.MaxInclusive);
105 Объявляет — const FText AvgInclusiveSizeText = FText::AsNumber(Stats.AverageInclusive);
107 Объявляет — const FText TotalExclusiveSizeText = FText::AsNumber(Stats.TotalExclusive);
108 Объявляет — const FText MaxExclusiveSizeText = FText::AsNumber(Stats.MaxExclusive);
110 Объявляет — const FText AvgExclusiveSizeText;
112 Объявляет — TSharedPtr<SGridPanel> GridPanel;
113 Объявляет — TSharedPtr<SHorizontalBox> HBox;
115 Объявляет — TSharedPtr<SToolTip> TableCellTooltip = SNew(SToolTip) [ SAssignNew(HBox, SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .Padding(2.0f) [ SNew(SSeparator) .Orientation(Orient_Horizontal) ] + SVerticalBox::Slot() .AutoHeight() .Padding(2.0f) [ SNew(SGridPanel) // Event Type Index: [Index] + SGridPanel::Slot(0, 0) .Padding(2.0f) [ SNew(STextBlock) .Text(LOCTEXT("TT_Id", "Event Type Index:")) .TextStyle(FInsightsStyle::Get(), TEXT("TreeTable.TooltipBold")) ] + SGridPanel::Slot(1, 0) .Padding(2.0f) [ SNew(STextBlock) .Text(FText::AsNumber(NetEventNodePtr->GetEventTypeIndex())) .TextStyle(FInsightsStyle::Get(), TEXT("TreeTable.Tooltip")) ] // Name: [Name] + SGridPanel::Slot(0, 1) .Padding(2.0f) [ SNew(STextBlock) .Text(LOCTEXT("TT_Name", "Name:")) .TextStyle(FInsightsStyle::Get(), TEXT("TreeTable.TooltipBold")) ] + SGridPanel::Slot(1, 1) .Padding(2.0f) [ SNew(STextBlock) .WrapTextAt(512.0f) .WrappingPolicy(ETextWrappingPolicy::AllowPerCharacterWrapping) .Text(FText::FromName(NetEventNodePtr->GetName())) .TextStyle(FInsightsStyle::Get(), TEXT("TreeTable.Tooltip")) ] //// Group: [MetaGroupName] //+ SGridPanel::Slot(0, 2) //.Padding(2.0f) //[ // SNew(STextBlock) // .Text(LOCTEXT("TT_Group", "Group:")) // .TextStyle(FInsightsStyle::Get(), TEXT("TreeTable.TooltipBold")) //] //+ SGridPanel::Slot(1, 2) //.Padding(2.0f) //[ // SNew(STextBlock) // .WrapTextAt(512.0f) // .WrappingPolicy(ETextWrappingPolicy::AllowPerCharacterWrapping) // .Text(FText::FromName(NetEventNodePtr->GetMetaGroupName())) // .TextStyle(FInsightsStyle::Get(), TEXT("TreeTable.Tooltip")) //] // Net Event Type: [Type] + SGridPanel::Slot(0, 3) .Padding(2.0f) [ SNew(STextBlock) .Text(LOCTEXT("TT_Type", "Type:")) .TextStyle(FInsightsStyle::Get(), TEXT("TreeTable.TooltipBold")) ] + SGridPanel::Slot(1, 3) .Padding(2.0f) [ SNew(STextBlock) .Text(NetEventNodeTypeHelper::ToText(NetEventNodePtr->GetType())) .TextStyle(FInsightsStyle::Get(), TEXT("TreeTable.Tooltip")) ] ] + SVerticalBox::Slot() .AutoHeight() .Padding(2.0f) [ SNew(SSeparator) .Orientation(Orient_Horizontal) ] + SVerticalBox::Slot() .AutoHeight() .Padding(2.0f) [ SNew(SGridPanel) + SGridPanel::Slot(0, 0) .Padding(2.0f) [ SNew(STextBlock) .Text(LOCTEXT("TT_NumInstances", "Num Instances:")) .TextStyle(FInsightsStyle::Get(), TEXT("TreeTable.TooltipBold")) ] + SGridPanel::Slot(1, 0) .Padding(2.0f) [ SNew(STextBlock) .Text(InstanceCountText) .TextStyle(FInsightsStyle::Get(), TEXT("TreeTable.Tooltip")) ] ] + SVerticalBox::Slot() .AutoHeight() .Padding(2.0f) [ SNew(SSeparator) .Orientation(Orient_Horizontal) ] + SVerticalBox::Slot() .AutoHeight() .Padding(2.0f) [ SAssignNew(GridPanel, SGridPanel) + SGridPanel::Slot(1, 0) .Padding(2.0f) .HAlign(HAlign_Right) [ SNew(STextBlock) .Text(LOCTEXT("TT_InclusiveSize", "Inclusive")) .TextStyle(FInsightsStyle::Get(), TEXT("TreeTable.TooltipBold")) ] + SGridPanel::Slot(2, 0) .Padding(FMargin(8.0f, 2.0f, 2.0f, 2.0f)) .HAlign(HAlign_Right) [ SNew(STextBlock) .Text(LOCTEXT("TT_ExclusiveSize", "Exclusive")) .TextStyle(FInsightsStyle::Get(), TEXT("TreeTable.TooltipBold")) ] // Stats are added here. ] + SVerticalBox::Slot() .AutoHeight() .Padding(2.0f) [ SNew(SSeparator) .Orientation(Orient_Horizontal) ] ] ];
282 Объявляет — int32 Row = 1;
283 Вызывает AddStatsRow(GridPanel, Row, LOCTEXT("TT_TotalSize", "Total Size:"), TotalInclusiveSizeText, TotalExclusiveSizeText)
284 Вызывает AddStatsRow(GridPanel, Row, LOCTEXT("TT_MaxSize", "Max Size:"), MaxInclusiveSizeText, MaxExclusiveSizeText)
285 Вызывает AddStatsRow(GridPanel, Row, LOCTEXT("TT_AverageSize", "Average Size:"), AvgInclusiveSizeText, AvgExclusiveSizeText)
287 Возвращает TableCellTooltip
```

<a id="sym-976037"></a>

## UE::Insights::NetworkingProfiler::SNetStatsViewTooltip::AddStatsRow

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsViewTooltip.cpp, строка 292 · function

```
void UE::Insights::NetworkingProfiler::SNetStatsViewTooltip::AddStatsRow(TSharedPtr<SGridPanel> Grid,int32 & Row,const FText & Name,const FText & Value1,const FText & Value2)
```

AST · строки 292–321

```
294 Операция — Grid->AddSlot(0, Row) .Padding(2.0f) [ SNew(STextBlock) .Text(Name) .TextStyle(FInsightsStyle::Get(), TEXT("TreeTable.TooltipBold")) ]
302 Операция — Grid->AddSlot(1, Row) .Padding(2.0f) .HAlign(HAlign_Right) [ SNew(STextBlock) .Text(Value1) .TextStyle(FInsightsStyle::Get(), TEXT("TreeTable.Tooltip")) ]
311 Операция — Grid->AddSlot(2, Row) .Padding(FMargin(8.0f, 2.0f, 2.0f, 2.0f)) .HAlign(HAlign_Right) [ SNew(STextBlock) .Text(Value2) .TextStyle(FInsightsStyle::Get(), TEXT("TreeTable.Tooltip")) ]
320 Операция — Row++
```

<a id="sym-976038"></a>

## UE::Insights::NetworkingProfiler::SNetStatsViewTooltip::SNetStatsViewTooltip

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsViewTooltip.h, строка 28 · prototype

```
UE::Insights::NetworkingProfiler::SNetStatsViewTooltip::SNetStatsViewTooltip()
```

Явное объявление · строки 28–28

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-976039"></a>

## UE::Insights::NetworkingProfiler::SNetStatsViewTooltip::GetTableTooltip

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsViewTooltip.h, строка 30 · prototype

```
TSharedPtr<SToolTip> UE::Insights::NetworkingProfiler::SNetStatsViewTooltip::GetTableTooltip(const FTable & Table)
```

Реализация для этой записи пока не установлена.

<a id="sym-976040"></a>

## UE::Insights::NetworkingProfiler::SNetStatsViewTooltip::GetColumnTooltip

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsViewTooltip.h, строка 31 · prototype

```
TSharedPtr<SToolTip> UE::Insights::NetworkingProfiler::SNetStatsViewTooltip::GetColumnTooltip(const FTableColumn & Column)
```

[Разбор связанной реализации](symbols-0977.md#sym-976035)

<a id="sym-976041"></a>

## UE::Insights::NetworkingProfiler::SNetStatsViewTooltip::GetRowTooltip

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsViewTooltip.h, строка 32 · prototype

```
TSharedPtr<SToolTip> UE::Insights::NetworkingProfiler::SNetStatsViewTooltip::GetRowTooltip(const TSharedPtr<FNetEventNode> TreeNodePtr)
```

[Разбор связанной реализации](symbols-0977.md#sym-976036)

<a id="sym-976042"></a>

## UE::Insights::NetworkingProfiler::SNetStatsViewTooltip::AddStatsRow

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsViewTooltip.h, строка 35 · prototype

```
void UE::Insights::NetworkingProfiler::SNetStatsViewTooltip::AddStatsRow(TSharedPtr<SGridPanel> Grid,int32 & Row,const FText & Name,const FText & Value1,const FText & Value2)
```

[Разбор связанной реализации](symbols-0977.md#sym-976037)

<a id="sym-976043"></a>

## UE::Insights::NetworkingProfiler::SNetEventTableRowToolTip::SNetEventTableRowToolTip

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsViewTooltip.h, строка 43 · function

```
UE::Insights::NetworkingProfiler::SNetEventTableRowToolTip::SNetEventTableRowToolTip(const TSharedPtr<FNetEventNode> InTreeNodePtr)
```

AST · строки 43–43

```
43 Инициализирует — : TreeNodePtr(InTreeNodePtr)
43 Пустое тело функции.
```

<a id="sym-976044"></a>

## UE::Insights::NetworkingProfiler::SNetEventTableRowToolTip::~SNetEventTableRowToolTip

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsViewTooltip.h, строка 44 · prototype

```
UE::Insights::NetworkingProfiler::SNetEventTableRowToolTip::~SNetEventTableRowToolTip()
```

Явное объявление · строки 44–44

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-976045"></a>

## UE::Insights::NetworkingProfiler::SNetEventTableRowToolTip::AsWidget

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsViewTooltip.h, строка 46 · function

```
TSharedRef<class SWidget> UE::Insights::NetworkingProfiler::SNetEventTableRowToolTip::AsWidget()
```

AST · строки 46–50

```
48 Вызывает CreateToolTipWidget()
49 Возвращает ToolTipWidget.ToSharedRef()
```

<a id="sym-976046"></a>

## UE::Insights::NetworkingProfiler::SNetEventTableRowToolTip::GetContentWidget

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsViewTooltip.h, строка 52 · function

```
TSharedRef<SWidget> UE::Insights::NetworkingProfiler::SNetEventTableRowToolTip::GetContentWidget()
```

AST · строки 52–56

```
54 Вызывает CreateToolTipWidget()
55 Возвращает ToolTipWidget->GetContentWidget()
```

<a id="sym-976047"></a>

## UE::Insights::NetworkingProfiler::SNetEventTableRowToolTip::SetContentWidget

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsViewTooltip.h, строка 58 · function

```
void UE::Insights::NetworkingProfiler::SNetEventTableRowToolTip::SetContentWidget(const TSharedRef<SWidget> & InContentWidget)
```

AST · строки 58–62

```
60 Вызывает CreateToolTipWidget()
61 Вызывает ToolTipWidget->SetContentWidget(InContentWidget)
```

<a id="sym-976048"></a>

## UE::Insights::NetworkingProfiler::SNetEventTableRowToolTip::InvalidateWidget

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsViewTooltip.h, строка 64 · function

```
void UE::Insights::NetworkingProfiler::SNetEventTableRowToolTip::InvalidateWidget()
```

Передаёт управление ToolTipWidget.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 64–67

```
66 Вызывает ToolTipWidget.Reset()
```

<a id="sym-976049"></a>

## UE::Insights::NetworkingProfiler::SNetEventTableRowToolTip::IsEmpty

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsViewTooltip.h, строка 69 · function

```
bool UE::Insights::NetworkingProfiler::SNetEventTableRowToolTip::IsEmpty() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 69–69

```
69 Возвращает false
```

<a id="sym-976050"></a>

## UE::Insights::NetworkingProfiler::SNetEventTableRowToolTip::IsInteractive

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsViewTooltip.h, строка 70 · function

```
bool UE::Insights::NetworkingProfiler::SNetEventTableRowToolTip::IsInteractive() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 70–70

```
70 Возвращает false
```

<a id="sym-976051"></a>

## UE::Insights::NetworkingProfiler::SNetEventTableRowToolTip::OnOpening

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsViewTooltip.h, строка 71 · function

```
void UE::Insights::NetworkingProfiler::SNetEventTableRowToolTip::OnOpening()
```

AST · строки 71–71

```
71 Пустое тело функции.
```

<a id="sym-976052"></a>

## UE::Insights::NetworkingProfiler::SNetEventTableRowToolTip::OnClosed

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsViewTooltip.h, строка 72 · function

```
void UE::Insights::NetworkingProfiler::SNetEventTableRowToolTip::OnClosed()
```

AST · строки 72–72

```
72 Пустое тело функции.
```

<a id="sym-976053"></a>

## UE::Insights::NetworkingProfiler::SNetEventTableRowToolTip::CreateToolTipWidget

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsViewTooltip.h, строка 75 · function

```
void UE::Insights::NetworkingProfiler::SNetEventTableRowToolTip::CreateToolTipWidget()
```

AST · строки 75–81

```
77 Если (!ToolTipWidget.IsValid())
79   Записывает в ToolTipWidget значение SNetStatsViewTooltip::GetRowTooltip(TreeNodePtr)
```

<a id="sym-976054"></a>

## UE::Insights::NetworkingProfiler::SNetworkingProfilerToolbar::SNetworkingProfilerToolbar

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetworkingProfilerToolbar.cpp, строка 25 · function

```
UE::Insights::NetworkingProfiler::SNetworkingProfilerToolbar::SNetworkingProfilerToolbar()
```

AST · строки 25–27

```
26 Пустое тело функции.
```

<a id="sym-976055"></a>

## UE::Insights::NetworkingProfiler::SNetworkingProfilerToolbar::~SNetworkingProfilerToolbar

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetworkingProfilerToolbar.cpp, строка 31 · function

```
UE::Insights::NetworkingProfiler::SNetworkingProfilerToolbar::~SNetworkingProfilerToolbar()
```

AST · строки 31–33

```
32 Пустое тело функции.
```

<a id="sym-976056"></a>

## UE::Insights::NetworkingProfiler::SNetworkingProfilerToolbar::Construct

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetworkingProfilerToolbar.cpp, строка 37 · function

```
void UE::Insights::NetworkingProfiler::SNetworkingProfilerToolbar::Construct(const FArguments & InArgs,TSharedRef<SNetworkingProfilerWindow> InProfilerWindow,const FInsightsMajorTabConfig & Config)
```

AST · строки 37–149

```
39 Операция — struct Local { static void FillViewToolbar(FToolBarBuilder& ToolbarBuilder, const FArguments &InArgs, TSharedRef<SNetworkingProfilerWindow> ProfilerWindow, const FInsightsMajorTabConfig& Config) { ToolbarBuilder.BeginSection("View"); { if (Config.ShouldRegisterMinorTab(FNetworkingProfilerTabs::PacketViewID)) { ToolbarBuilder.AddToolBarButton(FNetworkingProfilerCommands::Get().TogglePacketViewVisibility, NAME_None, TAttribute<FText>(), TAttribute<FText>(), FSlateIcon(FInsightsStyle::GetStyleSetName(), "Icons.PacketView.ToolBar")); } if (Config.ShouldRegisterMinorTab(FNetworkingProfilerTabs::PacketContentViewID)) { ToolbarBuilder.AddToolBarButton(FNetworkingProfilerCommands::Get().TogglePacketContentViewVisibility, NAME_None, TAttribute<FText>(), TAttribute<FText>(), FSlateIcon(FInsightsStyle::GetStyleSetName(), "Icons.PacketContentView.ToolBar")); } if (Config.ShouldRegisterMinorTab(FNetworkingProfilerTabs::NetStatsViewID)) { ToolbarBuilder.AddToolBarButton(FNetworkingProfilerCommands::Get().ToggleNetStatsViewVisibility, NAME_None, TAttribute<FText>(), TAttribute<FText>(), FSlateIcon(FInsightsStyle::GetStyleSetName(), "Icons.NetStatsView.ToolBar")); } if (Config.ShouldRegisterMinorTab(FNetworkingProfilerTabs::NetStatsCountersViewID)) { ToolbarBuilder.AddToolBarButton(FNetworkingProfilerCommands::Get().ToggleNetStatsCountersViewVisibility, NAME_None, TAttribute<FText>(), TAttribute<FText>(), FSlateIcon(FInsightsStyle::GetStyleSetName(), "Icons.NetStatsView.ToolBar")); } } ToolbarBuilder.EndSection(); ToolbarBuilder.BeginSection("Connection"); { TSharedRef<SWidget> GameInstanceWidget = ProfilerWindow->CreateGameInstanceComboBox(); ToolbarBuilder.AddWidget(GameInstanceWidget); TSharedRef<SWidget> ConnectionWidget = ProfilerWindow->CreateConnectionComboBox(); ToolbarBuilder.AddWidget(ConnectionWidget); TSharedRef<SWidget> ConnectionModeWidget = ProfilerWindow->CreateConnectionModeComboBox(); ToolbarBuilder.AddWidget(ConnectionModeWidget); } ToolbarBuilder.EndSection(); //ToolbarBuilder.BeginSection("New"); //{ // //TODO: ToolbarBuilder.AddToolBarButton(FNetworkingProfilerCommands::Get().OpenNewWindow, // NAME_None, TAttribute<FText>(), TAttribute<FText>(), // FSlateIcon(FInsightsStyle::GetStyleSetName(), "NewNetworkingInsights.Icon")); //} //ToolbarBuilder.EndSection(); if (InArgs._ToolbarExtender.IsValid()) { InArgs._ToolbarExtender->Apply("MainToolbar", EExtensionHook::First, ToolbarBuilder); } } static void FillRightSideToolbar(FToolBarBuilder& ToolbarBuilder, const FArguments &InArgs) { ToolbarBuilder.BeginSection("Debug"); { ToolbarBuilder.AddToolBarButton(FInsightsCommands::Get().ToggleDebugInfo, NAME_None, FText(), TAttribute<FText>(), FSlateIcon(FInsightsStyle::GetStyleSetName(), "Icons.Debug.ToolBar")); } ToolbarBuilder.EndSection(); if (InArgs._ToolbarExtender.IsValid()) { InArgs._ToolbarExtender->Apply("RightSideToolbar", EExtensionHook::First, ToolbarBuilder); } } }
117 Объявляет — const TSharedPtr<FUICommandList> CommandList = InProfilerWindow->GetCommandList();
119 Объявляет — FSlimHorizontalToolBarBuilder ToolbarBuilder(CommandList.ToSharedRef(), FMultiBoxCustomization::None);
120 Вызывает ToolbarBuilder.SetStyle(&FInsightsStyle::Get(), "PrimaryToolbar")
121 Вызывает Local::FillViewToolbar(ToolbarBuilder, InArgs, InProfilerWindow, Config)
123 Объявляет — FSlimHorizontalToolBarBuilder RightSideToolbarBuilder(CommandList.ToSharedRef(), FMultiBoxCustomization::None);
124 Вызывает RightSideToolbarBuilder.SetStyle(&FInsightsStyle::Get(), "PrimaryToolbar")
125 Вызывает Local::FillRightSideToolbar(RightSideToolbarBuilder, InArgs)
127 Операция — ChildSlot [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .HAlign(HAlign_Fill) .VAlign(VAlign_Center) .FillWidth(1.0) .Padding(0.0f) [ ToolbarBuilder.MakeWidget() ] + SHorizontalBox::Slot() .HAlign(HAlign_Right) .VAlign(VAlign_Center) .AutoWidth() .Padding(0.0f) [ RightSideToolbarBuilder.MakeWidget() ] ]
```

<a id="sym-976057"></a>

## UE::Insights::NetworkingProfiler::SNetworkingProfilerToolbar::Construct::Local::FillViewToolbar

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetworkingProfilerToolbar.cpp, строка 41 · function

```
void UE::Insights::NetworkingProfiler::SNetworkingProfilerToolbar::Construct::Local::FillViewToolbar(FToolBarBuilder & ToolbarBuilder,const FArguments & InArgs,TSharedRef<SNetworkingProfilerWindow> ProfilerWindow,const FInsightsMajorTabConfig & Config)
```

AST · строки 41–98

```
43 Вызывает ToolbarBuilder.BeginSection("View")
45 Если (Config.ShouldRegisterMinorTab(FNetworkingProfilerTabs::PacketViewID))
47   Вызывает ToolbarBuilder.AddToolBarButton(FNetworkingProfilerCommands::Get().TogglePacketViewVisibility, NAME_None, TAttribute<FText>(), TAttribute<FText>(), FSlateIcon(FInsightsStyle::GetStyleSetName(), "Icons.PacketView.ToolBar"))
52 Если (Config.ShouldRegisterMinorTab(FNetworkingProfilerTabs::PacketContentViewID))
54   Вызывает ToolbarBuilder.AddToolBarButton(FNetworkingProfilerCommands::Get().TogglePacketContentViewVisibility, NAME_None, TAttribute<FText>(), TAttribute<FText>(), FSlateIcon(FInsightsStyle::GetStyleSetName(), "Icons.PacketContentView.ToolBar"))
59 Если (Config.ShouldRegisterMinorTab(FNetworkingProfilerTabs::NetStatsViewID))
61   Вызывает ToolbarBuilder.AddToolBarButton(FNetworkingProfilerCommands::Get().ToggleNetStatsViewVisibility, NAME_None, TAttribute<FText>(), TAttribute<FText>(), FSlateIcon(FInsightsStyle::GetStyleSetName(), "Icons.NetStatsView.ToolBar"))
66 Если (Config.ShouldRegisterMinorTab(FNetworkingProfilerTabs::NetStatsCountersViewID))
68   Вызывает ToolbarBuilder.AddToolBarButton(FNetworkingProfilerCommands::Get().ToggleNetStatsCountersViewVisibility, NAME_None, TAttribute<FText>(), TAttribute<FText>(), FSlateIcon(FInsightsStyle::GetStyleSetName(), "Icons.NetStatsView.ToolBar"))
73 Вызывает ToolbarBuilder.EndSection()
74 Вызывает ToolbarBuilder.BeginSection("Connection")
76 Объявляет — TSharedRef<SWidget> GameInstanceWidget = ProfilerWindow->CreateGameInstanceComboBox();
77 Вызывает ToolbarBuilder.AddWidget(GameInstanceWidget)
79 Объявляет — TSharedRef<SWidget> ConnectionWidget = ProfilerWindow->CreateConnectionComboBox();
80 Вызывает ToolbarBuilder.AddWidget(ConnectionWidget)
82 Объявляет — TSharedRef<SWidget> ConnectionModeWidget = ProfilerWindow->CreateConnectionModeComboBox();
83 Вызывает ToolbarBuilder.AddWidget(ConnectionModeWidget)
85 Вызывает ToolbarBuilder.EndSection()
94 Если (InArgs._ToolbarExtender.IsValid())
96   Вызывает InArgs._ToolbarExtender->Apply("MainToolbar", EExtensionHook::First, ToolbarBuilder)
```

<a id="sym-976058"></a>

## UE::Insights::NetworkingProfiler::SNetworkingProfilerToolbar::Construct::Local::FillRightSideToolbar

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetworkingProfilerToolbar.cpp, строка 100 · function

```
void UE::Insights::NetworkingProfiler::SNetworkingProfilerToolbar::Construct::Local::FillRightSideToolbar(FToolBarBuilder & ToolbarBuilder,const FArguments & InArgs)
```

AST · строки 100–114

```
102 Вызывает ToolbarBuilder.BeginSection("Debug")
104 Вызывает ToolbarBuilder.AddToolBarButton(FInsightsCommands::Get().ToggleDebugInfo, NAME_None, FText(), TAttribute<FText>(), FSlateIcon(FInsightsStyle::GetStyleSetName(), "Icons.Debug.ToolBar"))
108 Вызывает ToolbarBuilder.EndSection()
110 Если (InArgs._ToolbarExtender.IsValid())
112   Вызывает InArgs._ToolbarExtender->Apply("RightSideToolbar", EExtensionHook::First, ToolbarBuilder)
```

<a id="sym-976059"></a>

## UE::Insights::NetworkingProfiler::SNetworkingProfilerToolbar::SNetworkingProfilerToolbar

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetworkingProfilerToolbar.h, строка 20 · prototype

```
UE::Insights::NetworkingProfiler::SNetworkingProfilerToolbar::SNetworkingProfilerToolbar()
```

[Разбор связанной реализации](symbols-0977.md#sym-976054)

Комментарий исходника

```
Default constructor.
```

<a id="sym-976060"></a>

## UE::Insights::NetworkingProfiler::SNetworkingProfilerToolbar::~SNetworkingProfilerToolbar

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetworkingProfilerToolbar.h, строка 23 · prototype

```
UE::Insights::NetworkingProfiler::SNetworkingProfilerToolbar::~SNetworkingProfilerToolbar()
```

[Разбор связанной реализации](symbols-0977.md#sym-976055)

Комментарий исходника

```
Virtual destructor.
```

<a id="sym-976061"></a>

## UE::Insights::NetworkingProfiler::SNetworkingProfilerToolbar::SLATE_BEGIN_ARGS

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetworkingProfilerToolbar.h, строка 25 · function

```
UE::Insights::NetworkingProfiler::SNetworkingProfilerToolbar::SLATE_BEGIN_ARGS(SNetworkingProfilerToolbar)
```

AST · строки 25–25

```
25 Пустое тело функции.
```

<a id="sym-976062"></a>

## UE::Insights::NetworkingProfiler::SNetworkingProfilerToolbar::SLATE_ARGUMENT

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetworkingProfilerToolbar.h, строка 26 · prototype

```
UE::Insights::NetworkingProfiler::SNetworkingProfilerToolbar::SLATE_ARGUMENT(TSharedPtr<FExtender>,ToolbarExtender)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-976063"></a>

## UE::Insights::NetworkingProfiler::SNetworkingProfilerToolbar::SLATE_END_ARGS

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetworkingProfilerToolbar.h, строка 27 · prototype

```
UE::Insights::NetworkingProfiler::SNetworkingProfilerToolbar::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-976064"></a>

## UE::Insights::NetworkingProfiler::SNetworkingProfilerWindow::SNetworkingProfilerWindow

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetworkingProfilerWindow.cpp, строка 40 · function

```
UE::Insights::NetworkingProfiler::SNetworkingProfilerWindow::SNetworkingProfilerWindow()
```

AST · строки 40–50

```
41 Инициализирует — : SMajorTabWindow(FInsightsManagerTabs::NetworkingProfilerTabId) , SelectedPacketStartIndex(0) , SelectedPacketEndIndex(0) , SelectionStartPosition(0) , SelectionEndPosition(0) , SelectedEventTypeIndex(InvalidEventTypeIndex) , OldGameInstanceChangeCount(0U) , OldConnectionChangeCount(0U)
49 Пустое тело функции.
```

<a id="sym-976065"></a>

## UE::Insights::NetworkingProfiler::SNetworkingProfilerWindow::~SNetworkingProfilerWindow

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetworkingProfilerWindow.cpp, строка 54 · function

```
UE::Insights::NetworkingProfiler::SNetworkingProfilerWindow::~SNetworkingProfilerWindow()
```

AST · строки 54–62

```
56 Вызывает CloseAllOpenTabs()
58 Вызывает check(NetStatsView == nullptr)
59 Вызывает check(NetStatsCountersView == nullptr)
60 Вызывает check(PacketContentView == nullptr)
61 Вызывает check(PacketView == nullptr)
```

<a id="sym-976066"></a>

## UE::Insights::NetworkingProfiler::SNetworkingProfilerWindow::GetAnalyticsEventName

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetworkingProfilerWindow.cpp, строка 67 · function

```
const TCHAR * UE::Insights::NetworkingProfiler::SNetworkingProfilerWindow::GetAnalyticsEventName() const
```

Возвращает результат TEXT с аргументами "Insights.Usage.NetworkingProfiler". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 67–70

```
69 Возвращает TEXT("Insights.Usage.NetworkingProfiler")
```

<a id="sym-976067"></a>

## UE::Insights::NetworkingProfiler::SNetworkingProfilerWindow::Reset

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetworkingProfilerWindow.cpp, строка 74 · function

```
void UE::Insights::NetworkingProfiler::SNetworkingProfilerWindow::Reset()
```

AST · строки 74–109

```
76 Если (PacketView)
78   Вызывает PacketView->Reset()
81 Если (PacketContentView)
83   Вызывает PacketContentView->Reset()
86 Если (NetStatsView)
88   Вызывает NetStatsView->Reset()
91 Если (NetStatsCountersView)
93   Вызывает NetStatsCountersView->Reset()
96 Вызывает AvailableGameInstances.Reset()
97 Вызывает SelectedGameInstance.Reset()
98 Вызывает AvailableConnections.Reset()
99 Вызывает SelectedConnection.Reset()
100 Вызывает AvailableConnectionModes.Reset()
101 Вызывает SelectedConnectionMode.Reset()
103 Записывает в SelectedPacketStartIndex значение 0
104 Записывает в SelectedPacketEndIndex значение 0
105 Записывает в SelectionStartPosition значение 0
106 Записывает в SelectionEndPosition значение 0
108 Записывает в SelectedEventTypeIndex значение InvalidEventTypeIndex
```

<a id="sym-976068"></a>

## UE::Insights::NetworkingProfiler::SNetworkingProfilerWindow::SpawnTab_PacketView

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetworkingProfilerWindow.cpp, строка 114 · function

```
BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION TSharedRef<SDockTab> UE::Insights::NetworkingProfiler::SNetworkingProfilerWindow::SpawnTab_PacketView(const FSpawnTabArgs & Args)
```

AST · строки 114–127

```
116 Объявляет — const TSharedRef<SDockTab> DockTab = SNew(SDockTab) .ShouldAutosize(false) .TabRole(ETabRole::PanelTab) [ SAssignNew(PacketView, SPacketView, SharedThis(this)) ];
123 Вызывает DockTab->SetOnTabClosed(SDockTab::FOnTabClosedCallback::CreateRaw(this, &SNetworkingProfilerWindow::OnPacketViewTabClosed))
124 Вызывает AddOpenTab(DockTab)
126 Возвращает DockTab
```

<a id="sym-976069"></a>

## UE::Insights::NetworkingProfiler::SNetworkingProfilerWindow::OnPacketViewTabClosed

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetworkingProfilerWindow.cpp, строка 132 · function

```
END_SLATE_FUNCTION_BUILD_OPTIMIZATION void UE::Insights::NetworkingProfiler::SNetworkingProfilerWindow::OnPacketViewTabClosed(TSharedRef<SDockTab> TabBeingClosed)
```

AST · строки 132–137

```
134 Записывает в PacketView значение nullptr
136 Вызывает RemoveOpenTab(TabBeingClosed)
```

<a id="sym-976070"></a>

## UE::Insights::NetworkingProfiler::SNetworkingProfilerWindow::SpawnTab_PacketContentView

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetworkingProfilerWindow.cpp, строка 142 · function

```
BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION TSharedRef<SDockTab> UE::Insights::NetworkingProfiler::SNetworkingProfilerWindow::SpawnTab_PacketContentView(const FSpawnTabArgs & Args)
```

AST · строки 142–155

```
144 Объявляет — const TSharedRef<SDockTab> DockTab = SNew(SDockTab) .ShouldAutosize(false) .TabRole(ETabRole::PanelTab) [ SAssignNew(PacketContentView, SPacketContentView, SharedThis(this)) ];
151 Вызывает DockTab->SetOnTabClosed(SDockTab::FOnTabClosedCallback::CreateRaw(this, &SNetworkingProfilerWindow::OnPacketContentViewTabClosed))
152 Вызывает AddOpenTab(DockTab)
154 Возвращает DockTab
```

<a id="sym-976071"></a>

## UE::Insights::NetworkingProfiler::SNetworkingProfilerWindow::OnPacketContentViewTabClosed

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetworkingProfilerWindow.cpp, строка 160 · function

```
END_SLATE_FUNCTION_BUILD_OPTIMIZATION void UE::Insights::NetworkingProfiler::SNetworkingProfilerWindow::OnPacketContentViewTabClosed(TSharedRef<SDockTab> TabBeingClosed)
```

AST · строки 160–165

```
162 Записывает в PacketContentView значение nullptr
164 Вызывает RemoveOpenTab(TabBeingClosed)
```

<a id="sym-976072"></a>

## UE::Insights::NetworkingProfiler::SNetworkingProfilerWindow::SpawnTab_NetStatsView

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetworkingProfilerWindow.cpp, строка 170 · function

```
BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION TSharedRef<SDockTab> UE::Insights::NetworkingProfiler::SNetworkingProfilerWindow::SpawnTab_NetStatsView(const FSpawnTabArgs & Args)
```

AST · строки 170–183

```
172 Объявляет — const TSharedRef<SDockTab> DockTab = SNew(SDockTab) .ShouldAutosize(false) .TabRole(ETabRole::PanelTab) [ SAssignNew(NetStatsView, SNetStatsView, SharedThis(this)) ];
179 Вызывает DockTab->SetOnTabClosed(SDockTab::FOnTabClosedCallback::CreateRaw(this, &SNetworkingProfilerWindow::OnNetStatsViewTabClosed))
180 Вызывает AddOpenTab(DockTab)
182 Возвращает DockTab
```

<a id="sym-976073"></a>

## UE::Insights::NetworkingProfiler::SNetworkingProfilerWindow::OnNetStatsViewTabClosed

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetworkingProfilerWindow.cpp, строка 188 · function

```
END_SLATE_FUNCTION_BUILD_OPTIMIZATION void UE::Insights::NetworkingProfiler::SNetworkingProfilerWindow::OnNetStatsViewTabClosed(TSharedRef<SDockTab> TabBeingClosed)
```

AST · строки 188–193

```
190 Записывает в NetStatsView значение nullptr
192 Вызывает RemoveOpenTab(TabBeingClosed)
```

<a id="sym-976074"></a>

## UE::Insights::NetworkingProfiler::SNetworkingProfilerWindow::SpawnTab_NetStatsCountersView

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetworkingProfilerWindow.cpp, строка 198 · function

```
BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION TSharedRef<SDockTab> UE::Insights::NetworkingProfiler::SNetworkingProfilerWindow::SpawnTab_NetStatsCountersView(const FSpawnTabArgs & Args)
```

AST · строки 198–211

```
200 Объявляет — const TSharedRef<SDockTab> DockTab = SNew(SDockTab) .ShouldAutosize(false) .TabRole(ETabRole::PanelTab) [ SAssignNew(NetStatsCountersView, SNetStatsCountersView, SharedThis(this)) ];
207 Вызывает DockTab->SetOnTabClosed(SDockTab::FOnTabClosedCallback::CreateRaw(this, &SNetworkingProfilerWindow::OnNetStatsCountersViewTabClosed))
208 Вызывает AddOpenTab(DockTab)
210 Возвращает DockTab
```

<a id="sym-976075"></a>

## UE::Insights::NetworkingProfiler::SNetworkingProfilerWindow::OnNetStatsCountersViewTabClosed

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetworkingProfilerWindow.cpp, строка 216 · function

```
END_SLATE_FUNCTION_BUILD_OPTIMIZATION void UE::Insights::NetworkingProfiler::SNetworkingProfilerWindow::OnNetStatsCountersViewTabClosed(TSharedRef<SDockTab> TabBeingClosed)
```

AST · строки 216–221

```
218 Записывает в NetStatsCountersView значение nullptr
220 Вызывает RemoveOpenTab(TabBeingClosed)
```

<a id="sym-976076"></a>

## UE::Insights::NetworkingProfiler::SNetworkingProfilerWindow::Construct

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetworkingProfilerWindow.cpp, строка 225 · function

```
void UE::Insights::NetworkingProfiler::SNetworkingProfilerWindow::Construct(const FArguments & InArgs,const TSharedRef<SDockTab> & ConstructUnderMajorTab,const TSharedPtr<SWindow> & ConstructUnderWindow)
```

AST · строки 225–235

```
227 Объявляет — TSharedPtr<FNetworkingProfilerManager> NetworkingProfilerManager = FNetworkingProfilerManager::Get();
228 Вызывает ensure(NetworkingProfilerManager.IsValid())
230 Вызывает SetCommandList(MakeShared<FUICommandList>())
231 Вызывает BindCommands()
233 Объявляет — SMajorTabWindow::FArguments Args;
234 Вызывает SMajorTabWindow::Construct(Args, ConstructUnderMajorTab, ConstructUnderWindow)
```

<a id="sym-976077"></a>

## UE::Insights::NetworkingProfiler::SNetworkingProfilerWindow::CreateWorkspaceMenuGroup

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetworkingProfilerWindow.cpp, строка 239 · function

```
TSharedRef<FWorkspaceItem> UE::Insights::NetworkingProfiler::SNetworkingProfilerWindow::CreateWorkspaceMenuGroup()
```

AST · строки 239–242

```
241 Возвращает GetTabManager()->AddLocalWorkspaceMenuCategory(LOCTEXT("NetworkingProfilerMenuGroupName", "Networking Insights"))
```

<a id="sym-976078"></a>

## UE::Insights::NetworkingProfiler::SNetworkingProfilerWindow::RegisterTabSpawners

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetworkingProfilerWindow.cpp, строка 246 · function

```
void UE::Insights::NetworkingProfiler::SNetworkingProfilerWindow::RegisterTabSpawners()
```

AST · строки 246–287

```
248 Вызывает check(GetTabManager().IsValid())
249 Объявляет — FTabManager* TabManagerPtr = GetTabManager().Get();
250 Вызывает check(GetWorkspaceMenuGroup().IsValid())
251 Объявляет — const TSharedRef<FWorkspaceItem> Group = GetWorkspaceMenuGroup().ToSharedRef();
253 Объявляет — IUnrealInsightsModule& InsightsModule = FModuleManager::LoadModuleChecked<IUnrealInsightsModule>("TraceInsights");
254 Объявляет — const FInsightsMajorTabConfig& Config = InsightsModule.FindMajorTabConfig(FInsightsManagerTabs::NetworkingProfilerTabId);
256 Если (Config.ShouldRegisterMinorTab(FNetworkingProfilerTabs::PacketViewID))
258   Вызывает TabManagerPtr->RegisterTabSpawner(FNetworkingProfilerTabs::PacketViewID, FOnSpawnTab::CreateRaw(this, &SNetworkingProfilerWindow::SpawnTab_PacketView)) .SetDisplayName(LOCTEXT("PacketViewTabTitle", "Packet View")) .SetIcon(FSlateIcon(FInsightsStyle::GetStyleSetName(), "Icons.PacketView")) .SetGroup(Group)
264 Если (Config.ShouldRegisterMinorTab(FNetworkingProfilerTabs::PacketContentViewID))
266   Вызывает TabManagerPtr->RegisterTabSpawner(FNetworkingProfilerTabs::PacketContentViewID, FOnSpawnTab::CreateRaw(this, &SNetworkingProfilerWindow::SpawnTab_PacketContentView)) .SetDisplayName(LOCTEXT("PacketContentViewTabTitle", "Packet Content")) .SetIcon(FSlateIcon(FInsightsStyle::GetStyleSetName(), "Icons.PacketContentView")) .SetGroup(Group)
272 Если (Config.ShouldRegisterMinorTab(FNetworkingProfilerTabs::NetStatsViewID))
274   Вызывает TabManagerPtr->RegisterTabSpawner(FNetworkingProfilerTabs::NetStatsViewID, FOnSpawnTab::CreateRaw(this, &SNetworkingProfilerWindow::SpawnTab_NetStatsView)) .SetDisplayName(LOCTEXT("NetStatsViewTabTitle", "Net Stats")) .SetIcon(FSlateIcon(FInsightsStyle::GetStyleSetName(), "Icons.NetStatsView")) .SetGroup(Group)
280 Если (Config.ShouldRegisterMinorTab(FNetworkingProfilerTabs::NetStatsCountersViewID))
282   Вызывает TabManagerPtr->RegisterTabSpawner(FNetworkingProfilerTabs::NetStatsCountersViewID, FOnSpawnTab::CreateRaw(this, &SNetworkingProfilerWindow::SpawnTab_NetStatsCountersView)) .SetDisplayName(LOCTEXT("NetworkingProfiler.NetStatsCountersViewTabTitle", "NetStatsCounters")) .SetIcon(FSlateIcon(FInsightsStyle::GetStyleSetName(), "Icons.NetStatsView")) .SetGroup(Group)
```

<a id="sym-976079"></a>

## UE::Insights::NetworkingProfiler::SNetworkingProfilerWindow::CreateDefaultTabLayout

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetworkingProfilerWindow.cpp, строка 293 · function

```
BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION TSharedRef<FTabManager::FLayout> UE::Insights::NetworkingProfiler::SNetworkingProfilerWindow::CreateDefaultTabLayout() const
```

AST · строки 293–329

```
295 Возвращает FTabManager::NewLayout("InsightsNetworkingProfilerLayout_v1.4") ->AddArea ( FTabManager::NewPrimaryArea() ->SetOrientation(Orient_Horizontal) ->Split ( FTabManager::NewSplitter() ->SetOrientation(Orient_Vertical) ->SetSizeCoefficient(0.65f) ->Split ( FTabManager::NewStack() ->SetSizeCoefficient(0.35f) ->AddTab(FNetworkingProfilerTabs::PacketViewID, ETabState::OpenedTab) ->SetHideTabWell(true) ) ->Split ( FTabManager::NewStack() ->SetSizeCoefficient(0.65f) ->AddTab(FNetworkingProfilerTabs::PacketContentViewID, ETabState::OpenedTab) ->SetHideTabWell(true) ) ) ->Split ( FTabManager::NewStack() ->SetSizeCoefficient(0.35f) ->AddTab(FNetworkingProfilerTabs::NetStatsViewID, ETabState::OpenedTab) ->AddTab(FNetworkingProfilerTabs::NetStatsCountersViewID, ETabState::OpenedTab) ->SetForegroundTab(FNetworkingProfilerTabs::NetStatsViewID) ) )
```

<a id="sym-976080"></a>

## UE::Insights::NetworkingProfiler::SNetworkingProfilerWindow::CreateToolbar

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetworkingProfilerWindow.cpp, строка 334 · function

```
END_SLATE_FUNCTION_BUILD_OPTIMIZATION TSharedRef<SWidget> UE::Insights::NetworkingProfiler::SNetworkingProfilerWindow::CreateToolbar(TSharedPtr<FExtender> Extender)
```

AST · строки 334–341

```
336 Объявляет — IUnrealInsightsModule& InsightsModule = FModuleManager::LoadModuleChecked<IUnrealInsightsModule>("TraceInsights");
337 Объявляет — const FInsightsMajorTabConfig& Config = InsightsModule.FindMajorTabConfig(FInsightsManagerTabs::NetworkingProfilerTabId);
339 Возвращает SNew(SNetworkingProfilerToolbar, SharedThis(this), Config) .ToolbarExtender(Extender)
```

<a id="sym-976081"></a>

## UE::Insights::NetworkingProfiler::SNetworkingProfilerWindow::GetCommands

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetworkingProfilerWindow.cpp, строка 345 · function

```
const FNetworkingProfilerCommands & UE::Insights::NetworkingProfiler::SNetworkingProfilerWindow::GetCommands() const
```

Возвращает результат FNetworkingProfilerManager::GetCommands без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 345–348

```
347 Возвращает FNetworkingProfilerManager::GetCommands()
```

<a id="sym-976082"></a>

## UE::Insights::NetworkingProfiler::SNetworkingProfilerWindow::BindCommands

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetworkingProfilerWindow.cpp, строка 352 · function

```
void UE::Insights::NetworkingProfiler::SNetworkingProfilerWindow::BindCommands()
```

AST · строки 352–362

```
354 Вызывает check(GetCommandList().IsValid())
356 Вызывает Map_TogglePacketViewVisibility()
357 Вызывает Map_TogglePacketContentViewVisibility()
358 Вызывает Map_ToggleNetStatsViewVisibility()
359 Вызывает Map_ToggleNetStatsCountersViewVisibility()
361 Вызывает GetCommandList()->MapAction(FInsightsCommands::Get().ToggleDebugInfo, FInsightsManager::GetActionManager().GetAction_ToggleDebugInfo())
```

<a id="sym-976083"></a>

## UE::Insights::NetworkingProfiler::INSIGHTS_IMPLEMENT_TOGGLE_COMMAND

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetworkingProfilerWindow.cpp, строка 368 · function

```
UE::Insights::NetworkingProfiler::INSIGHTS_IMPLEMENT_TOGGLE_COMMAND(SNetworkingProfilerWindow,this,TogglePacketViewVisibility,IsPacketViewVisible,ShowOrHidePacketView)
```

Границы Ctags · строки 368–414

```
377 Объявляет — TSharedPtr<const TraceServices::IAnalysisSession> Session = FInsightsManager::Get()->GetSession();
379 Объявляет — uint32 GameInstanceChangeCount = 0;
380 Объявляет — uint32 ConnectionChangeCount = 0;
381 Если (Session.IsValid())
383   Объявляет — TraceServices::FAnalysisSessionReadScope SessionReadScope(*Session.Get());
384   Объявляет — const TraceServices::INetProfilerProvider* NetProfilerProvider = TraceServices::ReadNetProfilerProvider(*Session.Get());
385   Если (NetProfilerProvider)
387     Записывает в GameInstanceChangeCount значение NetProfilerProvider->GetGameInstanceChangeCount()
388     Записывает в ConnectionChangeCount значение NetProfilerProvider->GetConnectionChangeCount()
392 Если (GameInstanceChangeCount != OldGameInstanceChangeCount || ConnectionChangeCount != OldConnectionChangeCount)
394   Записывает в OldGameInstanceChangeCount значение GameInstanceChangeCount
395   Записывает в OldConnectionChangeCount значение ConnectionChangeCount
396   Вызывает UpdateAvailableGameInstances()
399 Объявляет — uint32 ConnectionCount = 0;
400 Если (Session.IsValid() && SelectedGameInstance.IsValid())
402   Объявляет — TraceServices::FAnalysisSessionReadScope SessionReadScope(*Session.Get());
403   Объявляет — const TraceServices::INetProfilerProvider* NetProfilerProvider = TraceServices::ReadNetProfilerProvider(*Session.Get());
404   Если (NetProfilerProvider)
406     Записывает в ConnectionCount значение NetProfilerProvider->GetConnectionCount(SelectedGameInstance->GetIndex())
410 Если (ConnectionCount != AvailableConnections.Num())
412   Вызывает UpdateAvailableConnections()
```

<a id="sym-976084"></a>

## UE::Insights::NetworkingProfiler::SNetworkingProfilerWindow::UpdateAvailableGameInstances

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetworkingProfilerWindow.cpp, строка 418 · function

```
void UE::Insights::NetworkingProfiler::SNetworkingProfilerWindow::UpdateAvailableGameInstances()
```

AST · строки 418–465

```
420 Объявляет — uint32 CurrentSelectedGameInstanceIndex = 0;
421 Объявляет — bool bIsInstanceSelected = false;
422 Если (GameInstanceComboBox.IsValid())
424   Объявляет — TSharedPtr<FGameInstanceItem> CurrentSelectedGameInstance = GameInstanceComboBox->GetSelectedItem();
425   Если (CurrentSelectedGameInstance.IsValid())
427     Записывает в CurrentSelectedGameInstanceIndex значение CurrentSelectedGameInstance->GetIndex()
428     Записывает в bIsInstanceSelected значение true
432 Вызывает AvailableGameInstances.Reset()
434 Объявляет — TSharedPtr<const TraceServices::IAnalysisSession> Session = FInsightsManager::Get()->GetSession();
435 Если (Session.IsValid())
437   Объявляет — TraceServices::FAnalysisSessionReadScope SessionReadScope(*Session.Get());
438   Объявляет — const TraceServices::INetProfilerProvider* NetProfilerProvider = TraceServices::ReadNetProfilerProvider(*Session.Get());
439   Если (NetProfilerProvider)
441     Вызывает NetProfilerProvider->ReadGameInstances([this, NetProfilerProvider](const TraceServices::FNetProfilerGameInstance& GameInstance) { if (NetProfilerProvider->GetConnectionCount(GameInstance.GameInstanceIndex) > 0) { AvailableGameInstances.Add(MakeShared<FGameInstanceItem>(GameInstance)); } })
451 Если (GameInstanceComboBox.IsValid())
453   Объявляет — const uint32 AvailableGameInstanceCount = AvailableGameInstances.Num();
454   Если (bIsInstanceSelected && AvailableGameInstanceCount > CurrentSelectedGameInstanceIndex)
456     Вызывает GameInstanceComboBox->SetSelectedItem(AvailableGameInstances[CurrentSelectedGameInstanceIndex])
458   Иначе
460     Вызывает GameInstanceComboBox->SetSelectedItem(AvailableGameInstances.Num() > 0 ? AvailableGameInstances[0] : nullptr)
464 Вызывает UpdateAvailableConnections()
```

<a id="sym-976085"></a>

## UE::Insights::NetworkingProfiler::SNetworkingProfilerWindow::UpdateAvailableGameInstances::__anon2d28f04a0102

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetworkingProfilerWindow.cpp, строка 442 · function

```
UE::Insights::NetworkingProfiler::SNetworkingProfilerWindow::UpdateAvailableGameInstances::__anon2d28f04a0102(const TraceServices::FNetProfilerGameInstance& GameInstance)
```

Лямбда AST · строки 442–447

```
441 Захват лямбды — [this, NetProfilerProvider]
443 Если (NetProfilerProvider->GetConnectionCount(GameInstance.GameInstanceIndex) > 0)
445   Вызывает AvailableGameInstances.Add(MakeShared<FGameInstanceItem>(GameInstance))
```

<a id="sym-976086"></a>

## UE::Insights::NetworkingProfiler::SNetworkingProfilerWindow::UpdateAvailableConnections

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetworkingProfilerWindow.cpp, строка 469 · function

```
void UE::Insights::NetworkingProfiler::SNetworkingProfilerWindow::UpdateAvailableConnections()
```

AST · строки 469–513

```
471 Объявляет — uint32 CurrentSelectedConnectionIndex = 0;
472 Объявляет — bool bIsConnectionSelected = false;
473 Если (ConnectionComboBox.IsValid())
475   Объявляет — TSharedPtr<FConnectionItem> CurrentSelectedConnection = ConnectionComboBox->GetSelectedItem();
476   Если (CurrentSelectedConnection.IsValid())
478     Записывает в CurrentSelectedConnectionIndex значение CurrentSelectedConnection->GetIndex()
479     Записывает в bIsConnectionSelected значение true
483 Вызывает AvailableConnections.Reset()
485 Объявляет — TSharedPtr<const TraceServices::IAnalysisSession> Session = FInsightsManager::Get()->GetSession();
486 Если (Session.IsValid() && SelectedGameInstance.IsValid())
488   Объявляет — TraceServices::FAnalysisSessionReadScope SessionReadScope(*Session.Get());
489   Объявляет — const TraceServices::INetProfilerProvider* NetProfilerProvider = TraceServices::ReadNetProfilerProvider(*Session.Get());
490   Если (NetProfilerProvider)
492     Вызывает NetProfilerProvider->ReadConnections(SelectedGameInstance->GetIndex(), [this](const TraceServices::FNetProfilerConnection& Connection) { AvailableConnections.Add(MakeShared<FConnectionItem>(Connection)); })
499 Если (ConnectionComboBox.IsValid())
501   Объявляет — const uint32 AvailableConnectionCount = AvailableConnections.Num();
502   Если (bIsConnectionSelected && AvailableConnectionCount > CurrentSelectedConnectionIndex)
504     Вызывает ConnectionComboBox->SetSelectedItem(AvailableConnections[CurrentSelectedConnectionIndex])
506   Иначе
508     Вызывает ConnectionComboBox->SetSelectedItem(AvailableConnections.Num() > 0 ? AvailableConnections[0] : nullptr)
512 Вызывает UpdateAvailableConnectionModes()
```

<a id="sym-976087"></a>

## UE::Insights::NetworkingProfiler::SNetworkingProfilerWindow::UpdateAvailableConnections::__anon2d28f04a0202

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetworkingProfilerWindow.cpp, строка 493 · function

```
UE::Insights::NetworkingProfiler::SNetworkingProfilerWindow::UpdateAvailableConnections::__anon2d28f04a0202(const TraceServices::FNetProfilerConnection& Connection)
```

Лямбда AST · строки 493–495

```
492 Захват лямбды — [this]
494 Вызывает AvailableConnections.Add(MakeShared<FConnectionItem>(Connection))
```

<a id="sym-976088"></a>

## UE::Insights::NetworkingProfiler::SNetworkingProfilerWindow::UpdateAvailableConnectionModes

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetworkingProfilerWindow.cpp, строка 517 · function

```
void UE::Insights::NetworkingProfiler::SNetworkingProfilerWindow::UpdateAvailableConnectionModes()
```

AST · строки 517–564

```
519 Объявляет — bool bIsConnectionModeSelected = false;
520 Объявляет — TraceServices::ENetProfilerConnectionMode CurrentSelectedConnectionModeChoice = TraceServices::ENetProfilerConnectionMode::Incoming;
521 Если (ConnectionModeComboBox.IsValid())
523   Объявляет — TSharedPtr<FConnectionModeItem> CurrentSelectedConnectionMode = ConnectionModeComboBox->GetSelectedItem();
524   Если (CurrentSelectedConnectionMode.IsValid())
526     Записывает в CurrentSelectedConnectionModeChoice значение CurrentSelectedConnectionMode->Mode
527     Записывает в bIsConnectionModeSelected значение true
531 Вызывает AvailableConnectionModes.Reset()
533 Если (SelectedConnection.IsValid())
535   Если (SelectedConnection->Connection.bHasIncomingData)
537     Вызывает AvailableConnectionModes.Add(MakeShared<FConnectionModeItem>(TraceServices::ENetProfilerConnectionMode::Incoming))
539   Если (SelectedConnection->Connection.bHasOutgoingData)
541     Вызывает AvailableConnectionModes.Add(MakeShared<FConnectionModeItem>(TraceServices::ENetProfilerConnectionMode::Outgoing))
545 Если (ConnectionModeComboBox.IsValid())
547   Объявляет — const uint32 AvailableConnectionModeCount = AvailableConnectionModes.Num();
548   Если (bIsConnectionModeSelected && AvailableConnectionModeCount == 2)
550     Если (CurrentSelectedConnectionModeChoice == TraceServices::ENetProfilerConnectionMode::Outgoing)
552       Вызывает ConnectionModeComboBox->SetSelectedItem(AvailableConnectionModes[1])
554     Иначе
556       Вызывает ConnectionModeComboBox->SetSelectedItem(AvailableConnectionModes[0])
559   Иначе
561     Вызывает ConnectionModeComboBox->SetSelectedItem(AvailableConnectionModes.Num() > 0 ? AvailableConnectionModes[0] : nullptr)
```

<a id="sym-976089"></a>

## UE::Insights::NetworkingProfiler::SNetworkingProfilerWindow::FGameInstanceItem::GetText

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetworkingProfilerWindow.cpp, строка 568 · function

```
FText UE::Insights::NetworkingProfiler::SNetworkingProfilerWindow::FGameInstanceItem::GetText() const
```

Границы Ctags · строки 568–579

```
570 Если (IsInstanceNameSet())
572   Возвращает FText::Format(LOCTEXT("GameInstanceItemFmt0", "Game Instance {0} [{1}]"), FText::AsNumber(GetIndex()), IsServer() ? FText::FromString("Server") : FText::FromString("Client"))
575 Иначе
577   Возвращает FText::Format(LOCTEXT("GameInstanceItemFmt1", "Game Instance {0}"), FText::AsNumber(GetIndex()))
```

<a id="sym-976090"></a>

## UE::Insights::NetworkingProfiler::SNetworkingProfilerWindow::FGameInstanceItem::GetTooltipText

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetworkingProfilerWindow.cpp, строка 583 · function

```
FText UE::Insights::NetworkingProfiler::SNetworkingProfilerWindow::FGameInstanceItem::GetTooltipText() const
```

Границы Ctags · строки 583–594

```
585 Если (IsInstanceNameSet())
587   Возвращает FText::Format(LOCTEXT("GameInstanceItemTooltipFmt0", "{0} Game Instance {1} [{2}]"), FText::FromString(GetInstanceName()), FText::AsNumber(GetIndex()), IsServer() ? FText::FromString("Server") : FText::FromString("Client"))
590 Иначе
592   Возвращает FText::Format(LOCTEXT("GameInstanceItemTooltipFmt1", "Game Instance {0}"), FText::AsNumber(GetIndex()))
```

<a id="sym-976091"></a>

## UE::Insights::NetworkingProfiler::SNetworkingProfilerWindow::FConnectionItem::GetText

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetworkingProfilerWindow.cpp, строка 598 · function

```
FText UE::Insights::NetworkingProfiler::SNetworkingProfilerWindow::FConnectionItem::GetText() const
```

Границы Ctags · строки 598–609

```
600 Если (IsConnectionAddressSet())
602   Возвращает FText::Format(LOCTEXT("ConnectionItemFmt1", "Connection {0} to {1}"), FText::AsNumber(GetIndex()), FText::FromString(GetConnectionAddress()))
605 Иначе
607   Возвращает FText::Format(LOCTEXT("ConnectionItemFmt2", "Connection {0}"), FText::AsNumber(GetIndex()))
```

<a id="sym-976092"></a>

## UE::Insights::NetworkingProfiler::SNetworkingProfilerWindow::FConnectionItem::GetTooltipText

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetworkingProfilerWindow.cpp, строка 613 · function

```
FText UE::Insights::NetworkingProfiler::SNetworkingProfilerWindow::FConnectionItem::GetTooltipText() const
```

Границы Ctags · строки 613–640

```
615 Если (IsConnectionNameSet())
617   Если (IsConnectionAddressSet())
619     Возвращает FText::Format(LOCTEXT("ConnectionItemFmt3", "Connection {0} ({1}) to {2}"), FText::AsNumber(GetIndex()), FText::FromString(GetConnectionName()), FText::FromString(GetConnectionAddress()))
622   Иначе
624     Возвращает FText::Format(LOCTEXT("ConnectionItemFmt4", "Connection {0} ({1})"), FText::AsNumber(GetIndex()), FText::FromString(GetConnectionName()))
627 Иначе
629   Если (IsConnectionAddressSet())
631     Возвращает FText::Format(LOCTEXT("ConnectionItemFmt1", "Connection {0} to {1}"), FText::AsNumber(GetIndex()), FText::FromString(GetConnectionAddress()))
634   Иначе
636     Возвращает FText::Format(LOCTEXT("ConnectionItemFmt2", "Connection {0}"), FText::AsNumber(GetIndex()))
```

<a id="sym-976093"></a>

## UE::Insights::NetworkingProfiler::SNetworkingProfilerWindow::FConnectionModeItem::GetText

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetworkingProfilerWindow.cpp, строка 644 · function

```
FText UE::Insights::NetworkingProfiler::SNetworkingProfilerWindow::FConnectionModeItem::GetText() const
```

Границы Ctags · строки 644–657

```
646 Выбор ветви — switch (Mode)
648   Ветка TraceServices::ENetProfilerConnectionMode::Outgoing
649     Возвращает LOCTEXT("ConnectionMode_Outgoing", "Outgoing")
651   Ветка TraceServices::ENetProfilerConnectionMode::Incoming
652     Возвращает LOCTEXT("ConnectionMode_Incoming", "Incoming")
654   Ветка default
655     Возвращает LOCTEXT("ConnectionMode_Unknown", "Unknown")
```

<a id="sym-976094"></a>

## UE::Insights::NetworkingProfiler::SNetworkingProfilerWindow::FConnectionModeItem::GetTooltipText

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetworkingProfilerWindow.cpp, строка 661 · function

```
FText UE::Insights::NetworkingProfiler::SNetworkingProfilerWindow::FConnectionModeItem::GetTooltipText() const
```

Возвращает результат GetText без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 661–664

```
663 Возвращает GetText()
```

<a id="sym-976095"></a>

## UE::Insights::NetworkingProfiler::SNetworkingProfilerWindow::CreateGameInstanceComboBox

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetworkingProfilerWindow.cpp, строка 669 · function

```
BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION TSharedRef<SWidget> UE::Insights::NetworkingProfiler::SNetworkingProfilerWindow::CreateGameInstanceComboBox()
```

AST · строки 669–686

```
671 Записывает в GameInstanceComboBox значение SNew(SComboBox<TSharedPtr<FGameInstanceItem>>) .ToolTipText(this, &SNetworkingProfilerWindow::GameInstance_GetSelectedTooltipText) .OptionsSource(&AvailableGameInstances) .OnSelectionChanged(this, &SNetworkingProfilerWindow::GameInstance_OnSelectionChanged) .OnGenerateWidget(this, &SNetworkingProfilerWindow::GameInstance_OnGenerateWidget) .OnComboBoxOpening(this, &SNetworkingProfilerWindow::UpdateAvailableGameInstances) [ SNew(STextBlock) .Text(this, &SNetworkingProfilerWindow::GameInstance_GetSelectedText) ]
681 Возвращает SNew(SBox) .Padding(FMargin(4.0f, 0.0f, 2.0f, 0.0f)) [ GameInstanceComboBox.ToSharedRef() ]
```

<a id="sym-976096"></a>

## UE::Insights::NetworkingProfiler::SNetworkingProfilerWindow::GameInstance_OnGenerateWidget

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetworkingProfilerWindow.cpp, строка 692 · function

```
END_SLATE_FUNCTION_BUILD_OPTIMIZATION BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION TSharedRef<SWidget> UE::Insights::NetworkingProfiler::SNetworkingProfilerWindow::GameInstance_OnGenerateWidget(TSharedPtr<FGameInstanceItem> InGameInstance) const
```

AST · строки 692–697

```
694 Возвращает SNew(STextBlock) .Text(InGameInstance->GetText()) .ToolTipText(InGameInstance->GetTooltipText())
```

<a id="sym-976097"></a>

## UE::Insights::NetworkingProfiler::SNetworkingProfilerWindow::GameInstance_OnSelectionChanged

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetworkingProfilerWindow.cpp, строка 702 · function

```
END_SLATE_FUNCTION_BUILD_OPTIMIZATION void UE::Insights::NetworkingProfiler::SNetworkingProfilerWindow::GameInstance_OnSelectionChanged(TSharedPtr<FGameInstanceItem> NewGameInstance,ESelectInfo::Type SelectInfo)
```

AST · строки 702–719

```
704 Объявляет — const bool bSameValue = (!SelectedGameInstance.IsValid() && !NewGameInstance.IsValid()) || (SelectedGameInstance.IsValid() && NewGameInstance.IsValid() && SelectedGameInstance->GetIndex() == NewGameInstance->GetIndex());
708 Записывает в SelectedGameInstance значение NewGameInstance
710 Если (!bSameValue)
712   Вызывает UpdateAvailableConnections()
713   Если (PacketView.IsValid())
715     Вызывает PacketView->SetConnection(GetSelectedGameInstanceIndex(), GetSelectedConnectionIndex(), GetSelectedConnectionMode())
717   Вызывает UpdateAggregatedNetStats()
```

<a id="sym-976098"></a>

## UE::Insights::NetworkingProfiler::SNetworkingProfilerWindow::GameInstance_GetSelectedText

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetworkingProfilerWindow.cpp, строка 723 · function

```
FText UE::Insights::NetworkingProfiler::SNetworkingProfilerWindow::GameInstance_GetSelectedText() const
```

AST · строки 723–726

```
725 Возвращает SelectedGameInstance.IsValid() ? SelectedGameInstance->GetText() : LOCTEXT("NoGameInstanceText", "Game Instance N/A")
```

<a id="sym-976099"></a>

## UE::Insights::NetworkingProfiler::SNetworkingProfilerWindow::GameInstance_GetSelectedTooltipText

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetworkingProfilerWindow.cpp, строка 730 · function

```
FText UE::Insights::NetworkingProfiler::SNetworkingProfilerWindow::GameInstance_GetSelectedTooltipText() const
```

AST · строки 730–733

```
732 Возвращает SelectedGameInstance.IsValid() ? SelectedGameInstance->GetTooltipText() : FText()
```

<a id="sym-976100"></a>

## UE::Insights::NetworkingProfiler::SNetworkingProfilerWindow::CreateConnectionComboBox

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetworkingProfilerWindow.cpp, строка 738 · function

```
BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION TSharedRef<SWidget> UE::Insights::NetworkingProfiler::SNetworkingProfilerWindow::CreateConnectionComboBox()
```

AST · строки 738–754

```
740 Записывает в ConnectionComboBox значение SNew(SComboBox<TSharedPtr<FConnectionItem>>) .ToolTipText(this, &SNetworkingProfilerWindow::Connection_GetSelectedTooltipText) .OptionsSource(&AvailableConnections) .OnSelectionChanged(this, &SNetworkingProfilerWindow::Connection_OnSelectionChanged) .OnGenerateWidget(this, &SNetworkingProfilerWindow::Connection_OnGenerateWidget) [ SNew(STextBlock) .Text(this, &SNetworkingProfilerWindow::Connection_GetSelectedText) ]
749 Возвращает SNew(SBox) .Padding(FMargin(2.0f, 0.0f, 2.0f, 0.0f)) [ ConnectionComboBox.ToSharedRef() ]
```

<a id="sym-976101"></a>

## UE::Insights::NetworkingProfiler::SNetworkingProfilerWindow::Connection_OnGenerateWidget

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetworkingProfilerWindow.cpp, строка 760 · function

```
END_SLATE_FUNCTION_BUILD_OPTIMIZATION BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION TSharedRef<SWidget> UE::Insights::NetworkingProfiler::SNetworkingProfilerWindow::Connection_OnGenerateWidget(TSharedPtr<FConnectionItem> InConnection) const
```

AST · строки 760–765

```
762 Возвращает SNew(STextBlock) .Text(InConnection->GetText()) .ToolTipText(InConnection->GetTooltipText())
```

<a id="sym-976102"></a>

## UE::Insights::NetworkingProfiler::SNetworkingProfilerWindow::Connection_OnSelectionChanged

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetworkingProfilerWindow.cpp, строка 770 · function

```
END_SLATE_FUNCTION_BUILD_OPTIMIZATION void UE::Insights::NetworkingProfiler::SNetworkingProfilerWindow::Connection_OnSelectionChanged(TSharedPtr<FConnectionItem> NewConnection,ESelectInfo::Type SelectInfo)
```

AST · строки 770–787

```
772 Объявляет — const bool bSameValue = (!SelectedConnection.IsValid() && !NewConnection.IsValid()) || (SelectedConnection.IsValid() && NewConnection.IsValid() && SelectedConnection->GetIndex() == NewConnection->GetIndex());
776 Записывает в SelectedConnection значение NewConnection
778 Если (!bSameValue)
780   Вызывает UpdateAvailableConnectionModes()
781   Если (PacketView.IsValid())
783     Вызывает PacketView->SetConnection(GetSelectedGameInstanceIndex(), GetSelectedConnectionIndex(), GetSelectedConnectionMode())
785   Вызывает UpdateAggregatedNetStats()
```

<a id="sym-976103"></a>

## UE::Insights::NetworkingProfiler::SNetworkingProfilerWindow::Connection_GetSelectedText

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetworkingProfilerWindow.cpp, строка 791 · function

```
FText UE::Insights::NetworkingProfiler::SNetworkingProfilerWindow::Connection_GetSelectedText() const
```

AST · строки 791–794

```
793 Возвращает SelectedConnection.IsValid() ? SelectedConnection->GetText() : LOCTEXT("NoConnectionText", "Connection N/A")
```

<a id="sym-976104"></a>

## UE::Insights::NetworkingProfiler::SNetworkingProfilerWindow::Connection_GetSelectedTooltipText

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetworkingProfilerWindow.cpp, строка 798 · function

```
FText UE::Insights::NetworkingProfiler::SNetworkingProfilerWindow::Connection_GetSelectedTooltipText() const
```

AST · строки 798–801

```
800 Возвращает SelectedConnection.IsValid() ? SelectedConnection->GetTooltipText() : FText()
```

<a id="sym-976105"></a>

## UE::Insights::NetworkingProfiler::SNetworkingProfilerWindow::CreateConnectionModeComboBox

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetworkingProfilerWindow.cpp, строка 806 · function

```
BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION TSharedRef<SWidget> UE::Insights::NetworkingProfiler::SNetworkingProfilerWindow::CreateConnectionModeComboBox()
```

AST · строки 806–823

```
808 Записывает в ConnectionModeComboBox значение SNew(SComboBox<TSharedPtr<FConnectionModeItem>>) .ToolTipText(this, &SNetworkingProfilerWindow::ConnectionMode_GetSelectedTooltipText) .OptionsSource(&AvailableConnectionModes) .OnSelectionChanged(this, &SNetworkingProfilerWindow::ConnectionMode_OnSelectionChanged) .OnGenerateWidget(this, &SNetworkingProfilerWindow::ConnectionMode_OnGenerateWidget) [ SNew(STextBlock) .Text(this, &SNetworkingProfilerWindow::ConnectionMode_GetSelectedText) ]
818 Возвращает SNew(SBox) .Padding(FMargin(2.0f, 0.0f, 4.0f, 0.0f)) [ ConnectionModeComboBox.ToSharedRef() ]
```

<a id="sym-976106"></a>

## UE::Insights::NetworkingProfiler::SNetworkingProfilerWindow::ConnectionMode_OnGenerateWidget

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetworkingProfilerWindow.cpp, строка 829 · function

```
END_SLATE_FUNCTION_BUILD_OPTIMIZATION BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION TSharedRef<SWidget> UE::Insights::NetworkingProfiler::SNetworkingProfilerWindow::ConnectionMode_OnGenerateWidget(TSharedPtr<FConnectionModeItem> InConnectionMode) const
```

AST · строки 829–834

```
831 Возвращает SNew(STextBlock) .Text(InConnectionMode->GetText()) .ToolTipText(InConnectionMode->GetTooltipText())
```

<a id="sym-976107"></a>

## UE::Insights::NetworkingProfiler::SNetworkingProfilerWindow::ConnectionMode_OnSelectionChanged

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetworkingProfilerWindow.cpp, строка 839 · function

```
END_SLATE_FUNCTION_BUILD_OPTIMIZATION void UE::Insights::NetworkingProfiler::SNetworkingProfilerWindow::ConnectionMode_OnSelectionChanged(TSharedPtr<FConnectionModeItem> NewConnectionMode,ESelectInfo::Type SelectInfo)
```

AST · строки 839–855

```
841 Объявляет — const bool bSameValue = (!SelectedConnectionMode.IsValid() && !NewConnectionMode.IsValid()) || (SelectedConnectionMode.IsValid() && NewConnectionMode.IsValid() && SelectedConnectionMode->Mode == NewConnectionMode->Mode);
845 Записывает в SelectedConnectionMode значение NewConnectionMode
847 Если (!bSameValue)
849   Если (PacketView.IsValid())
851     Вызывает PacketView->SetConnection(GetSelectedGameInstanceIndex(), GetSelectedConnectionIndex(), GetSelectedConnectionMode())
853   Вызывает UpdateAggregatedNetStats()
```

<a id="sym-976108"></a>

## UE::Insights::NetworkingProfiler::SNetworkingProfilerWindow::ConnectionMode_GetSelectedText

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetworkingProfilerWindow.cpp, строка 859 · function

```
FText UE::Insights::NetworkingProfiler::SNetworkingProfilerWindow::ConnectionMode_GetSelectedText() const
```

AST · строки 859–862

```
861 Возвращает SelectedConnectionMode.IsValid() ? SelectedConnectionMode->GetText() : LOCTEXT("NoConnectionModeText", "N/A")
```

<a id="sym-976109"></a>

## UE::Insights::NetworkingProfiler::SNetworkingProfilerWindow::ConnectionMode_GetSelectedTooltipText

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetworkingProfilerWindow.cpp, строка 866 · function

```
FText UE::Insights::NetworkingProfiler::SNetworkingProfilerWindow::ConnectionMode_GetSelectedTooltipText() const
```

AST · строки 866–869

```
868 Возвращает SelectedConnectionMode.IsValid() ? SelectedConnectionMode->GetTooltipText() : FText()
```

<a id="sym-976110"></a>

## UE::Insights::NetworkingProfiler::SNetworkingProfilerWindow::SetSelectedPacket

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetworkingProfilerWindow.cpp, строка 873 · function

```
void UE::Insights::NetworkingProfiler::SNetworkingProfilerWindow::SetSelectedPacket(uint32 StartIndex,uint32 EndIndex,uint32 SinglePacketBitSize)
```

AST · строки 873–901

```
875 Если (StartIndex != SelectedPacketStartIndex || EndIndex != SelectedPacketEndIndex)
877   Записывает в SelectedPacketStartIndex значение StartIndex
878   Записывает в SelectedPacketEndIndex значение EndIndex
880   Вызывает UpdateAggregatedNetStats()
882   Если (PacketContentView.IsValid())
884     Если (SelectedPacketEndIndex == SelectedPacketStartIndex + 1 && // only one packet selected SelectedGameInstance.IsValid() && SelectedConnection.IsValid() && SelectedConnectionMode.IsValid())
889       Вызывает PacketContentView->SetPacket(SelectedGameInstance->GetIndex(), SelectedConnection->GetIndex(), SelectedConnectionMode->Mode, SelectedPacketStartIndex, SinglePacketBitSize)
895     Иначе
897       Вызывает PacketContentView->ResetPacket()
```

<a id="sym-976111"></a>

## UE::Insights::NetworkingProfiler::SNetworkingProfilerWindow::SetSelectedBitRange

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetworkingProfilerWindow.cpp, строка 905 · function

```
void UE::Insights::NetworkingProfiler::SNetworkingProfilerWindow::SetSelectedBitRange(uint32 StartPos,uint32 EndPos)
```

AST · строки 905–913

```
907 Если (StartPos != SelectionStartPosition || EndPos != SelectionEndPosition)
909   Записывает в SelectionStartPosition значение StartPos
910   Записывает в SelectionEndPosition значение EndPos
911   Вызывает UpdateAggregatedNetStats()
```

<a id="sym-976112"></a>

## UE::Insights::NetworkingProfiler::SNetworkingProfilerWindow::SetSelectedEventTypeIndex

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetworkingProfilerWindow.cpp, строка 917 · function

```
void UE::Insights::NetworkingProfiler::SNetworkingProfilerWindow::SetSelectedEventTypeIndex(const uint32 InEventTypeIndex)
```

AST · строки 917–931

```
919 Если (InEventTypeIndex != SelectedEventTypeIndex)
921   Записывает в SelectedEventTypeIndex значение InEventTypeIndex
923   Если (SelectedEventTypeIndex != InvalidEventTypeIndex)
925     Если (NetStatsView)
927       Вызывает NetStatsView->SelectNetEventNode(SelectedEventTypeIndex)
```

<a id="sym-976113"></a>

## UE::Insights::NetworkingProfiler::SNetworkingProfilerWindow::UpdateAggregatedNetStats

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetworkingProfilerWindow.cpp, строка 935 · function

```
void UE::Insights::NetworkingProfiler::SNetworkingProfilerWindow::UpdateAggregatedNetStats()
```

AST · строки 935–976

```
937 Если (NetStatsView || NetStatsCountersView)
939   Если (SelectedGameInstance.IsValid() && SelectedConnection.IsValid() && SelectedConnectionMode.IsValid() && (SelectedPacketStartIndex < SelectedPacketEndIndex) && (SelectedPacketStartIndex + 1 != SelectedPacketEndIndex || SelectionStartPosition < SelectionEndPosition))
945     Если (NetStatsView)
947       Вызывает NetStatsView->UpdateStats(SelectedGameInstance->GetIndex(), SelectedConnection->GetIndex(), SelectedConnectionMode->Mode, SelectedPacketStartIndex, SelectedPacketEndIndex, SelectionStartPosition, SelectionEndPosition)
955     Если (NetStatsCountersView)
957       Вызывает NetStatsCountersView->UpdateStats(SelectedGameInstance->GetIndex(), SelectedConnection->GetIndex(), SelectedConnectionMode->Mode, SelectedPacketStartIndex, SelectedPacketEndIndex)
964   Иначе
966     Если (NetStatsView)
968       Вызывает NetStatsView->ResetStats()
970     Если (NetStatsCountersView)
972       Вызывает NetStatsCountersView->ResetStats()
```

<a id="sym-976114"></a>

## UE::Insights::NetworkingProfiler::SNetworkingProfilerWindow::FGameInstanceItem::FGameInstanceItem

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetworkingProfilerWindow.h, строка 35 · function

```
UE::Insights::NetworkingProfiler::SNetworkingProfilerWindow::FGameInstanceItem::FGameInstanceItem(const TraceServices::FNetProfilerGameInstance & InGameInstance)
```

AST · строки 35–37

```
36 Инициализирует — : GameInstance(InGameInstance)
37 Пустое тело функции.
```

<a id="sym-976115"></a>

## UE::Insights::NetworkingProfiler::SNetworkingProfilerWindow::FGameInstanceItem::GetIndex

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetworkingProfilerWindow.h, строка 39 · function

```
uint32 UE::Insights::NetworkingProfiler::SNetworkingProfilerWindow::FGameInstanceItem::GetIndex() const
```

AST · строки 39–39

```
39 Возвращает GameInstance.GameInstanceIndex
```

<a id="sym-976116"></a>

## UE::Insights::NetworkingProfiler::SNetworkingProfilerWindow::FGameInstanceItem::IsInstanceNameSet

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetworkingProfilerWindow.h, строка 40 · function

```
bool UE::Insights::NetworkingProfiler::SNetworkingProfilerWindow::FGameInstanceItem::IsInstanceNameSet() const
```

Результат определяет оператор != для левого операнда GameInstance.InstanceName и правого операнда nullptr.

AST · строки 40–40

```
40 Возвращает GameInstance.InstanceName != nullptr
```

<a id="sym-976117"></a>

## UE::Insights::NetworkingProfiler::SNetworkingProfilerWindow::FGameInstanceItem::GetInstanceName

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetworkingProfilerWindow.h, строка 41 · function

```
const TCHAR * UE::Insights::NetworkingProfiler::SNetworkingProfilerWindow::FGameInstanceItem::GetInstanceName() const
```

AST · строки 41–41

```
41 Возвращает GameInstance.InstanceName
```

<a id="sym-976118"></a>

## UE::Insights::NetworkingProfiler::SNetworkingProfilerWindow::FGameInstanceItem::IsServer

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetworkingProfilerWindow.h, строка 42 · function

```
bool UE::Insights::NetworkingProfiler::SNetworkingProfilerWindow::FGameInstanceItem::IsServer() const
```

AST · строки 42–42

```
42 Возвращает GameInstance.bIsServer
```

<a id="sym-976119"></a>

## UE::Insights::NetworkingProfiler::SNetworkingProfilerWindow::FGameInstanceItem::GetText

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetworkingProfilerWindow.h, строка 43 · prototype

```
FText UE::Insights::NetworkingProfiler::SNetworkingProfilerWindow::FGameInstanceItem::GetText() const
```

[Разбор связанной реализации](symbols-0977.md#sym-976089)

<a id="sym-976120"></a>

## UE::Insights::NetworkingProfiler::SNetworkingProfilerWindow::FGameInstanceItem::GetTooltipText

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetworkingProfilerWindow.h, строка 44 · prototype

```
FText UE::Insights::NetworkingProfiler::SNetworkingProfilerWindow::FGameInstanceItem::GetTooltipText() const
```

[Разбор связанной реализации](symbols-0977.md#sym-976090)

<a id="sym-976121"></a>

## UE::Insights::NetworkingProfiler::SNetworkingProfilerWindow::FConnectionItem::FConnectionItem

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetworkingProfilerWindow.h, строка 52 · function

```
UE::Insights::NetworkingProfiler::SNetworkingProfilerWindow::FConnectionItem::FConnectionItem(const TraceServices::FNetProfilerConnection & InConnection)
```

AST · строки 52–54

```
53 Инициализирует — : Connection(InConnection)
54 Пустое тело функции.
```

<a id="sym-976122"></a>

## UE::Insights::NetworkingProfiler::SNetworkingProfilerWindow::FConnectionItem::GetIndex

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetworkingProfilerWindow.h, строка 56 · function

```
uint32 UE::Insights::NetworkingProfiler::SNetworkingProfilerWindow::FConnectionItem::GetIndex() const
```

AST · строки 56–56

```
56 Возвращает Connection.ConnectionIndex
```

<a id="sym-976123"></a>

## UE::Insights::NetworkingProfiler::SNetworkingProfilerWindow::FConnectionItem::IsConnectionNameSet

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetworkingProfilerWindow.h, строка 57 · function

```
bool UE::Insights::NetworkingProfiler::SNetworkingProfilerWindow::FConnectionItem::IsConnectionNameSet() const
```

Результат определяет оператор != для левого операнда Connection.Name и правого операнда nullptr.

AST · строки 57–57

```
57 Возвращает Connection.Name != nullptr
```

<a id="sym-976124"></a>

## UE::Insights::NetworkingProfiler::SNetworkingProfilerWindow::FConnectionItem::IsConnectionAddressSet

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetworkingProfilerWindow.h, строка 58 · function

```
bool UE::Insights::NetworkingProfiler::SNetworkingProfilerWindow::FConnectionItem::IsConnectionAddressSet() const
```

Результат определяет оператор != для левого операнда Connection.AddressString и правого операнда nullptr.

AST · строки 58–58

```
58 Возвращает Connection.AddressString != nullptr
```

<a id="sym-976125"></a>

## UE::Insights::NetworkingProfiler::SNetworkingProfilerWindow::FConnectionItem::GetConnectionName

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetworkingProfilerWindow.h, строка 59 · function

```
const TCHAR * UE::Insights::NetworkingProfiler::SNetworkingProfilerWindow::FConnectionItem::GetConnectionName() const
```

AST · строки 59–59

```
59 Возвращает Connection.Name
```

<a id="sym-976126"></a>

## UE::Insights::NetworkingProfiler::SNetworkingProfilerWindow::FConnectionItem::GetConnectionAddress

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetworkingProfilerWindow.h, строка 60 · function

```
const TCHAR * UE::Insights::NetworkingProfiler::SNetworkingProfilerWindow::FConnectionItem::GetConnectionAddress() const
```

AST · строки 60–60

```
60 Возвращает Connection.AddressString
```

<a id="sym-976127"></a>

## UE::Insights::NetworkingProfiler::SNetworkingProfilerWindow::FConnectionItem::GetText

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetworkingProfilerWindow.h, строка 61 · prototype

```
FText UE::Insights::NetworkingProfiler::SNetworkingProfilerWindow::FConnectionItem::GetText() const
```

[Разбор связанной реализации](symbols-0977.md#sym-976091)

<a id="sym-976128"></a>

## UE::Insights::NetworkingProfiler::SNetworkingProfilerWindow::FConnectionItem::GetTooltipText

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetworkingProfilerWindow.h, строка 62 · prototype

```
FText UE::Insights::NetworkingProfiler::SNetworkingProfilerWindow::FConnectionItem::GetTooltipText() const
```

[Разбор связанной реализации](symbols-0977.md#sym-976092)

<a id="sym-976129"></a>

## UE::Insights::NetworkingProfiler::SNetworkingProfilerWindow::FConnectionModeItem::FConnectionModeItem

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetworkingProfilerWindow.h, строка 70 · function

```
UE::Insights::NetworkingProfiler::SNetworkingProfilerWindow::FConnectionModeItem::FConnectionModeItem(const TraceServices::ENetProfilerConnectionMode & InMode)
```

AST · строки 70–72

```
71 Инициализирует — : Mode(InMode)
72 Пустое тело функции.
```

<a id="sym-976130"></a>

## UE::Insights::NetworkingProfiler::SNetworkingProfilerWindow::FConnectionModeItem::GetText

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetworkingProfilerWindow.h, строка 74 · prototype

```
FText UE::Insights::NetworkingProfiler::SNetworkingProfilerWindow::FConnectionModeItem::GetText() const
```

[Разбор связанной реализации](symbols-0977.md#sym-976093)

<a id="sym-976131"></a>

## UE::Insights::NetworkingProfiler::SNetworkingProfilerWindow::FConnectionModeItem::GetTooltipText

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetworkingProfilerWindow.h, строка 75 · prototype

```
FText UE::Insights::NetworkingProfiler::SNetworkingProfilerWindow::FConnectionModeItem::GetTooltipText() const
```

[Разбор связанной реализации](symbols-0977.md#sym-976094)

<a id="sym-976132"></a>

## UE::Insights::NetworkingProfiler::SNetworkingProfilerWindow::SNetworkingProfilerWindow

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetworkingProfilerWindow.h, строка 82 · prototype

```
UE::Insights::NetworkingProfiler::SNetworkingProfilerWindow::SNetworkingProfilerWindow()
```

[Разбор связанной реализации](symbols-0977.md#sym-976064)

Комментарий исходника

```
Default constructor.
```

<a id="sym-976133"></a>

## UE::Insights::NetworkingProfiler::SNetworkingProfilerWindow::~SNetworkingProfilerWindow

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetworkingProfilerWindow.h, строка 85 · prototype

```
UE::Insights::NetworkingProfiler::SNetworkingProfilerWindow::~SNetworkingProfilerWindow()
```

[Разбор связанной реализации](symbols-0977.md#sym-976065)

Комментарий исходника

```
Virtual destructor.
```

<a id="sym-976134"></a>

## UE::Insights::NetworkingProfiler::SNetworkingProfilerWindow::SLATE_BEGIN_ARGS

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetworkingProfilerWindow.h, строка 87 · function

```
UE::Insights::NetworkingProfiler::SNetworkingProfilerWindow::SLATE_BEGIN_ARGS(SNetworkingProfilerWindow)
```

AST · строки 87–87

```
87 Пустое тело функции.
```

<a id="sym-976135"></a>

## UE::Insights::NetworkingProfiler::SNetworkingProfilerWindow::SLATE_END_ARGS

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetworkingProfilerWindow.h, строка 88 · prototype

```
UE::Insights::NetworkingProfiler::SNetworkingProfilerWindow::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-976136"></a>

## UE::Insights::NetworkingProfiler::SNetworkingProfilerWindow::Construct

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetworkingProfilerWindow.h, строка 93 · prototype

```
void UE::Insights::NetworkingProfiler::SNetworkingProfilerWindow::Construct(const FArguments & InArgs,const TSharedRef<SDockTab> & ConstructUnderMajorTab,const TSharedPtr<SWindow> & ConstructUnderWindow)
```

[Разбор связанной реализации](symbols-0977.md#sym-976076)

Комментарий исходника

```
Constructs this widget.
```

<a id="sym-976137"></a>

## UE::Insights::NetworkingProfiler::SNetworkingProfilerWindow::GetPacketView

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetworkingProfilerWindow.h, строка 95 · function

```
TSharedPtr<SPacketView> UE::Insights::NetworkingProfiler::SNetworkingProfilerWindow::GetPacketView() const
```

AST · строки 95–95

```
95 Возвращает PacketView
```

<a id="sym-976138"></a>

## UE::Insights::NetworkingProfiler::SNetworkingProfilerWindow::IsPacketViewVisible

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetworkingProfilerWindow.h, строка 96 · function

```
const bool UE::Insights::NetworkingProfiler::SNetworkingProfilerWindow::IsPacketViewVisible() const
```

Возвращает результат PacketView.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 96–96

```
96 Возвращает PacketView.IsValid()
```

<a id="sym-976139"></a>

## UE::Insights::NetworkingProfiler::SNetworkingProfilerWindow::ShowOrHidePacketView

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetworkingProfilerWindow.h, строка 97 · function

```
void UE::Insights::NetworkingProfiler::SNetworkingProfilerWindow::ShowOrHidePacketView(const bool bVisibleState)
```

Передаёт управление ShowHideTab с аргументами FNetworkingProfilerTabs::PacketViewID, bVisibleState. Сам вызов записан как отдельная инструкция.

AST · строки 97–97

```
97 Вызывает ShowHideTab(FNetworkingProfilerTabs::PacketViewID, bVisibleState)
```

<a id="sym-976140"></a>

## UE::Insights::NetworkingProfiler::SNetworkingProfilerWindow::GetPacketContentView

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetworkingProfilerWindow.h, строка 99 · function

```
TSharedPtr<SPacketContentView> UE::Insights::NetworkingProfiler::SNetworkingProfilerWindow::GetPacketContentView() const
```

AST · строки 99–99

```
99 Возвращает PacketContentView
```

<a id="sym-976141"></a>

## UE::Insights::NetworkingProfiler::SNetworkingProfilerWindow::IsPacketContentViewVisible

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetworkingProfilerWindow.h, строка 100 · function

```
const bool UE::Insights::NetworkingProfiler::SNetworkingProfilerWindow::IsPacketContentViewVisible() const
```

Возвращает результат PacketContentView.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 100–100

```
100 Возвращает PacketContentView.IsValid()
```

<a id="sym-976142"></a>

## UE::Insights::NetworkingProfiler::SNetworkingProfilerWindow::ShowOrHidePacketContentView

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetworkingProfilerWindow.h, строка 101 · function

```
void UE::Insights::NetworkingProfiler::SNetworkingProfilerWindow::ShowOrHidePacketContentView(const bool bVisibleState)
```

Передаёт управление ShowHideTab с аргументами FNetworkingProfilerTabs::PacketContentViewID, bVisibleState. Сам вызов записан как отдельная инструкция.

AST · строки 101–101

```
101 Вызывает ShowHideTab(FNetworkingProfilerTabs::PacketContentViewID, bVisibleState)
```

<a id="sym-976143"></a>

## UE::Insights::NetworkingProfiler::SNetworkingProfilerWindow::GetNetStatsView

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetworkingProfilerWindow.h, строка 103 · function

```
TSharedPtr<SNetStatsView> UE::Insights::NetworkingProfiler::SNetworkingProfilerWindow::GetNetStatsView() const
```

AST · строки 103–103

```
103 Возвращает NetStatsView
```

<a id="sym-976144"></a>

## UE::Insights::NetworkingProfiler::SNetworkingProfilerWindow::IsNetStatsViewVisible

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetworkingProfilerWindow.h, строка 104 · function

```
const bool UE::Insights::NetworkingProfiler::SNetworkingProfilerWindow::IsNetStatsViewVisible() const
```

Возвращает результат NetStatsView.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 104–104

```
104 Возвращает NetStatsView.IsValid()
```

<a id="sym-976145"></a>

## UE::Insights::NetworkingProfiler::SNetworkingProfilerWindow::ShowOrHideNetStatsView

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetworkingProfilerWindow.h, строка 105 · function

```
void UE::Insights::NetworkingProfiler::SNetworkingProfilerWindow::ShowOrHideNetStatsView(const bool bVisibleState)
```

Передаёт управление ShowHideTab с аргументами FNetworkingProfilerTabs::NetStatsViewID, bVisibleState. Сам вызов записан как отдельная инструкция.

AST · строки 105–105

```
105 Вызывает ShowHideTab(FNetworkingProfilerTabs::NetStatsViewID, bVisibleState)
```

<a id="sym-976146"></a>

## UE::Insights::NetworkingProfiler::SNetworkingProfilerWindow::GetNetStatsCountersView

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetworkingProfilerWindow.h, строка 107 · function

```
TSharedPtr<SNetStatsCountersView> UE::Insights::NetworkingProfiler::SNetworkingProfilerWindow::GetNetStatsCountersView() const
```

AST · строки 107–107

```
107 Возвращает NetStatsCountersView
```

<a id="sym-976147"></a>

## UE::Insights::NetworkingProfiler::SNetworkingProfilerWindow::IsNetStatsCountersViewVisible

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetworkingProfilerWindow.h, строка 108 · function

```
const bool UE::Insights::NetworkingProfiler::SNetworkingProfilerWindow::IsNetStatsCountersViewVisible() const
```

Возвращает результат NetStatsCountersView.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 108–108

```
108 Возвращает NetStatsCountersView.IsValid()
```

<a id="sym-976148"></a>

## UE::Insights::NetworkingProfiler::SNetworkingProfilerWindow::ShowOrHideNetStatsCountersView

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetworkingProfilerWindow.h, строка 109 · function

```
void UE::Insights::NetworkingProfiler::SNetworkingProfilerWindow::ShowOrHideNetStatsCountersView(const bool bVisibleState)
```

Передаёт управление ShowHideTab с аргументами FNetworkingProfilerTabs::NetStatsCountersViewID, bVisibleState. Сам вызов записан как отдельная инструкция.

AST · строки 109–109

```
109 Вызывает ShowHideTab(FNetworkingProfilerTabs::NetStatsCountersViewID, bVisibleState)
```

<a id="sym-976149"></a>

## UE::Insights::NetworkingProfiler::SNetworkingProfilerWindow::GetSelectedGameInstance

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetworkingProfilerWindow.h, строка 111 · function

```
const TraceServices::FNetProfilerGameInstance * UE::Insights::NetworkingProfiler::SNetworkingProfilerWindow::GetSelectedGameInstance() const
```

AST · строки 111–111

```
111 Возвращает SelectedGameInstance ? &SelectedGameInstance->GameInstance : nullptr
```

<a id="sym-976150"></a>

## UE::Insights::NetworkingProfiler::SNetworkingProfilerWindow::GetSelectedGameInstanceIndex

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetworkingProfilerWindow.h, строка 112 · function

```
uint32 UE::Insights::NetworkingProfiler::SNetworkingProfilerWindow::GetSelectedGameInstanceIndex() const
```

AST · строки 112–112

```
112 Возвращает SelectedGameInstance ? SelectedGameInstance->GetIndex() : 0
```

<a id="sym-976151"></a>

## UE::Insights::NetworkingProfiler::SNetworkingProfilerWindow::GetSelectedConnection

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetworkingProfilerWindow.h, строка 113 · function

```
const TraceServices::FNetProfilerConnection * UE::Insights::NetworkingProfiler::SNetworkingProfilerWindow::GetSelectedConnection() const
```

AST · строки 113–113

```
113 Возвращает SelectedConnection ? &SelectedConnection->Connection : nullptr
```

<a id="sym-976152"></a>

## UE::Insights::NetworkingProfiler::SNetworkingProfilerWindow::GetSelectedConnectionIndex

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetworkingProfilerWindow.h, строка 114 · function

```
uint32 UE::Insights::NetworkingProfiler::SNetworkingProfilerWindow::GetSelectedConnectionIndex() const
```

AST · строки 114–114

```
114 Возвращает SelectedConnection ? SelectedConnection->GetIndex() : 0
```

<a id="sym-976153"></a>

## UE::Insights::NetworkingProfiler::SNetworkingProfilerWindow::GetSelectedConnectionMode

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetworkingProfilerWindow.h, строка 115 · function

```
TraceServices::ENetProfilerConnectionMode UE::Insights::NetworkingProfiler::SNetworkingProfilerWindow::GetSelectedConnectionMode() const
```

Выбирает возвращаемое выражение по условию SelectedConnectionMode. При истинном условии вычисляется SelectedConnectionMode->Mode, при ложном — TraceServices::ENetProfilerConnectionMode::Outgoing.

AST · строки 115–115

```
115 Возвращает SelectedConnectionMode ? SelectedConnectionMode->Mode : TraceServices::ENetProfilerConnectionMode::Outgoing
```

<a id="sym-976154"></a>

## UE::Insights::NetworkingProfiler::SNetworkingProfilerWindow::CreateGameInstanceComboBox

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetworkingProfilerWindow.h, строка 117 · prototype

```
TSharedRef<SWidget> UE::Insights::NetworkingProfiler::SNetworkingProfilerWindow::CreateGameInstanceComboBox()
```

Реализация для этой записи пока не установлена.

<a id="sym-976155"></a>

## UE::Insights::NetworkingProfiler::SNetworkingProfilerWindow::CreateConnectionComboBox

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetworkingProfilerWindow.h, строка 118 · prototype

```
TSharedRef<SWidget> UE::Insights::NetworkingProfiler::SNetworkingProfilerWindow::CreateConnectionComboBox()
```

Реализация для этой записи пока не установлена.

<a id="sym-976156"></a>

## UE::Insights::NetworkingProfiler::SNetworkingProfilerWindow::CreateConnectionModeComboBox

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetworkingProfilerWindow.h, строка 119 · prototype

```
TSharedRef<SWidget> UE::Insights::NetworkingProfiler::SNetworkingProfilerWindow::CreateConnectionModeComboBox()
```

Реализация для этой записи пока не установлена.

<a id="sym-976157"></a>

## UE::Insights::NetworkingProfiler::SNetworkingProfilerWindow::SetSelectedPacket

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetworkingProfilerWindow.h, строка 121 · prototype

```
void UE::Insights::NetworkingProfiler::SNetworkingProfilerWindow::SetSelectedPacket(uint32 StartIndex,uint32 EndIndex,uint32 SinglePacketBitSize=0)
```

[Разбор связанной реализации](symbols-0977.md#sym-976110)

<a id="sym-976158"></a>

## UE::Insights::NetworkingProfiler::SNetworkingProfilerWindow::SetSelectedBitRange

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetworkingProfilerWindow.h, строка 122 · prototype

```
void UE::Insights::NetworkingProfiler::SNetworkingProfilerWindow::SetSelectedBitRange(uint32 StartPos,uint32 EndPos)
```

[Разбор связанной реализации](symbols-0977.md#sym-976111)

<a id="sym-976159"></a>

## UE::Insights::NetworkingProfiler::SNetworkingProfilerWindow::SetSelectedEventTypeIndex

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetworkingProfilerWindow.h, строка 123 · prototype

```
void UE::Insights::NetworkingProfiler::SNetworkingProfilerWindow::SetSelectedEventTypeIndex(uint32 InEventTypeIndex)
```

[Разбор связанной реализации](symbols-0977.md#sym-976112)

<a id="sym-976160"></a>

## UE::Insights::NetworkingProfiler::SNetworkingProfilerWindow::GetAnalyticsEventName

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetworkingProfilerWindow.h, строка 126 · prototype

```
const TCHAR * UE::Insights::NetworkingProfiler::SNetworkingProfilerWindow::GetAnalyticsEventName() const
```

[Разбор связанной реализации](symbols-0977.md#sym-976066)

<a id="sym-976161"></a>

## UE::Insights::NetworkingProfiler::SNetworkingProfilerWindow::CreateWorkspaceMenuGroup

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetworkingProfilerWindow.h, строка 127 · prototype

```
TSharedRef<FWorkspaceItem> UE::Insights::NetworkingProfiler::SNetworkingProfilerWindow::CreateWorkspaceMenuGroup()
```

[Разбор связанной реализации](symbols-0977.md#sym-976077)

<a id="sym-976162"></a>

## UE::Insights::NetworkingProfiler::SNetworkingProfilerWindow::RegisterTabSpawners

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetworkingProfilerWindow.h, строка 128 · prototype

```
void UE::Insights::NetworkingProfiler::SNetworkingProfilerWindow::RegisterTabSpawners()
```

[Разбор связанной реализации](symbols-0977.md#sym-976078)

<a id="sym-976163"></a>

## UE::Insights::NetworkingProfiler::SNetworkingProfilerWindow::CreateDefaultTabLayout

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetworkingProfilerWindow.h, строка 129 · prototype

```
TSharedRef<FTabManager::FLayout> UE::Insights::NetworkingProfiler::SNetworkingProfilerWindow::CreateDefaultTabLayout() const
```

Реализация для этой записи пока не установлена.

<a id="sym-976164"></a>

## UE::Insights::NetworkingProfiler::SNetworkingProfilerWindow::CreateToolbar

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetworkingProfilerWindow.h, строка 130 · prototype

```
TSharedRef<SWidget> UE::Insights::NetworkingProfiler::SNetworkingProfilerWindow::CreateToolbar(TSharedPtr<FExtender> Extender)
```

Реализация для этой записи пока не установлена.

<a id="sym-976165"></a>

## UE::Insights::NetworkingProfiler::SNetworkingProfilerWindow::SpawnTab_PacketView

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetworkingProfilerWindow.h, строка 133 · prototype

```
TSharedRef<SDockTab> UE::Insights::NetworkingProfiler::SNetworkingProfilerWindow::SpawnTab_PacketView(const FSpawnTabArgs & Args)
```

Реализация для этой записи пока не установлена.

<a id="sym-976166"></a>

## UE::Insights::NetworkingProfiler::SNetworkingProfilerWindow::OnPacketViewTabClosed

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetworkingProfilerWindow.h, строка 134 · prototype

```
void UE::Insights::NetworkingProfiler::SNetworkingProfilerWindow::OnPacketViewTabClosed(TSharedRef<SDockTab> TabBeingClosed)
```

Реализация для этой записи пока не установлена.

<a id="sym-976167"></a>

## UE::Insights::NetworkingProfiler::SNetworkingProfilerWindow::SpawnTab_PacketContentView

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetworkingProfilerWindow.h, строка 136 · prototype

```
TSharedRef<SDockTab> UE::Insights::NetworkingProfiler::SNetworkingProfilerWindow::SpawnTab_PacketContentView(const FSpawnTabArgs & Args)
```

Реализация для этой записи пока не установлена.

<a id="sym-976168"></a>

## UE::Insights::NetworkingProfiler::SNetworkingProfilerWindow::OnPacketContentViewTabClosed

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetworkingProfilerWindow.h, строка 137 · prototype

```
void UE::Insights::NetworkingProfiler::SNetworkingProfilerWindow::OnPacketContentViewTabClosed(TSharedRef<SDockTab> TabBeingClosed)
```

Реализация для этой записи пока не установлена.

<a id="sym-976169"></a>

## UE::Insights::NetworkingProfiler::SNetworkingProfilerWindow::SpawnTab_NetStatsView

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetworkingProfilerWindow.h, строка 139 · prototype

```
TSharedRef<SDockTab> UE::Insights::NetworkingProfiler::SNetworkingProfilerWindow::SpawnTab_NetStatsView(const FSpawnTabArgs & Args)
```

Реализация для этой записи пока не установлена.

<a id="sym-976170"></a>

## UE::Insights::NetworkingProfiler::SNetworkingProfilerWindow::OnNetStatsViewTabClosed

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetworkingProfilerWindow.h, строка 140 · prototype

```
void UE::Insights::NetworkingProfiler::SNetworkingProfilerWindow::OnNetStatsViewTabClosed(TSharedRef<SDockTab> TabBeingClosed)
```

Реализация для этой записи пока не установлена.

<a id="sym-976171"></a>

## UE::Insights::NetworkingProfiler::SNetworkingProfilerWindow::SpawnTab_NetStatsCountersView

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetworkingProfilerWindow.h, строка 142 · prototype

```
TSharedRef<SDockTab> UE::Insights::NetworkingProfiler::SNetworkingProfilerWindow::SpawnTab_NetStatsCountersView(const FSpawnTabArgs & Args)
```

Реализация для этой записи пока не установлена.

<a id="sym-976172"></a>

## UE::Insights::NetworkingProfiler::SNetworkingProfilerWindow::OnNetStatsCountersViewTabClosed

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetworkingProfilerWindow.h, строка 143 · prototype

```
void UE::Insights::NetworkingProfiler::SNetworkingProfilerWindow::OnNetStatsCountersViewTabClosed(TSharedRef<SDockTab> TabBeingClosed)
```

Реализация для этой записи пока не установлена.

<a id="sym-976173"></a>

## UE::Insights::NetworkingProfiler::SNetworkingProfilerWindow::GetCommands

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetworkingProfilerWindow.h, строка 147 · prototype

```
const FNetworkingProfilerCommands & UE::Insights::NetworkingProfiler::SNetworkingProfilerWindow::GetCommands() const
```

[Разбор связанной реализации](symbols-0977.md#sym-976081)

<a id="sym-976174"></a>

## UE::Insights::NetworkingProfiler::SNetworkingProfilerWindow::BindCommands

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetworkingProfilerWindow.h, строка 148 · prototype

```
void UE::Insights::NetworkingProfiler::SNetworkingProfilerWindow::BindCommands()
```

[Разбор связанной реализации](symbols-0977.md#sym-976082)

<a id="sym-976175"></a>

## UE::Insights::NetworkingProfiler::SNetworkingProfilerWindow::INSIGHTS_DECLARE_TOGGLE_COMMAND

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetworkingProfilerWindow.h, строка 154 · prototype

```
TogglePacketViewVisibility UE::Insights::NetworkingProfiler::SNetworkingProfilerWindow::INSIGHTS_DECLARE_TOGGLE_COMMAND(TogglePacketContentViewVisibility)
```

[Одноимённые определения макроса](macros.md#macro-690)

<a id="sym-976176"></a>

## UE::Insights::NetworkingProfiler::SNetworkingProfilerWindow::Tick

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetworkingProfilerWindow.h, строка 171 · prototype

```
void UE::Insights::NetworkingProfiler::SNetworkingProfilerWindow::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

Комментарий исходника

```
Ticks this widget. Override in derived classes, but always call the parent implementation.

@param  AllottedGeometry The space allotted for this widget
@param  InCurrentTime  Current absolute real time
@param  InDeltaTime  Real time passed since last tick
```

<a id="sym-976177"></a>

## UE::Insights::NetworkingProfiler::SNetworkingProfilerWindow::UpdateAvailableGameInstances

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetworkingProfilerWindow.h, строка 175 · prototype

```
void UE::Insights::NetworkingProfiler::SNetworkingProfilerWindow::UpdateAvailableGameInstances()
```

[Разбор связанной реализации](symbols-0977.md#sym-976084)

<a id="sym-976178"></a>

## UE::Insights::NetworkingProfiler::SNetworkingProfilerWindow::UpdateAvailableConnections

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetworkingProfilerWindow.h, строка 176 · prototype

```
void UE::Insights::NetworkingProfiler::SNetworkingProfilerWindow::UpdateAvailableConnections()
```

[Разбор связанной реализации](symbols-0977.md#sym-976086)

<a id="sym-976179"></a>

## UE::Insights::NetworkingProfiler::SNetworkingProfilerWindow::UpdateAvailableConnectionModes

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetworkingProfilerWindow.h, строка 177 · prototype

```
void UE::Insights::NetworkingProfiler::SNetworkingProfilerWindow::UpdateAvailableConnectionModes()
```

[Разбор связанной реализации](symbols-0977.md#sym-976088)

<a id="sym-976180"></a>

## UE::Insights::NetworkingProfiler::SNetworkingProfilerWindow::GameInstance_OnGenerateWidget

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetworkingProfilerWindow.h, строка 179 · prototype

```
TSharedRef<SWidget> UE::Insights::NetworkingProfiler::SNetworkingProfilerWindow::GameInstance_OnGenerateWidget(TSharedPtr<FGameInstanceItem> InGameInstance) const
```

Реализация для этой записи пока не установлена.

<a id="sym-976181"></a>

## UE::Insights::NetworkingProfiler::SNetworkingProfilerWindow::GameInstance_OnSelectionChanged

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetworkingProfilerWindow.h, строка 180 · prototype

```
void UE::Insights::NetworkingProfiler::SNetworkingProfilerWindow::GameInstance_OnSelectionChanged(TSharedPtr<FGameInstanceItem> NewGameInstance,ESelectInfo::Type SelectInfo)
```

Реализация для этой записи пока не установлена.

<a id="sym-976182"></a>

## UE::Insights::NetworkingProfiler::SNetworkingProfilerWindow::GameInstance_GetSelectedText

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetworkingProfilerWindow.h, строка 181 · prototype

```
FText UE::Insights::NetworkingProfiler::SNetworkingProfilerWindow::GameInstance_GetSelectedText() const
```

[Разбор связанной реализации](symbols-0977.md#sym-976098)

<a id="sym-976183"></a>

## UE::Insights::NetworkingProfiler::SNetworkingProfilerWindow::GameInstance_GetSelectedTooltipText

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetworkingProfilerWindow.h, строка 182 · prototype

```
FText UE::Insights::NetworkingProfiler::SNetworkingProfilerWindow::GameInstance_GetSelectedTooltipText() const
```

[Разбор связанной реализации](symbols-0977.md#sym-976099)

<a id="sym-976184"></a>

## UE::Insights::NetworkingProfiler::SNetworkingProfilerWindow::Connection_OnGenerateWidget

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetworkingProfilerWindow.h, строка 184 · prototype

```
TSharedRef<SWidget> UE::Insights::NetworkingProfiler::SNetworkingProfilerWindow::Connection_OnGenerateWidget(TSharedPtr<FConnectionItem> InConnection) const
```

Реализация для этой записи пока не установлена.

<a id="sym-976185"></a>

## UE::Insights::NetworkingProfiler::SNetworkingProfilerWindow::Connection_OnSelectionChanged

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetworkingProfilerWindow.h, строка 185 · prototype

```
void UE::Insights::NetworkingProfiler::SNetworkingProfilerWindow::Connection_OnSelectionChanged(TSharedPtr<FConnectionItem> NewConnection,ESelectInfo::Type SelectInfo)
```

Реализация для этой записи пока не установлена.

<a id="sym-976186"></a>

## UE::Insights::NetworkingProfiler::SNetworkingProfilerWindow::Connection_GetSelectedText

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetworkingProfilerWindow.h, строка 186 · prototype

```
FText UE::Insights::NetworkingProfiler::SNetworkingProfilerWindow::Connection_GetSelectedText() const
```

[Разбор связанной реализации](symbols-0977.md#sym-976103)

<a id="sym-976187"></a>

## UE::Insights::NetworkingProfiler::SNetworkingProfilerWindow::Connection_GetSelectedTooltipText

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetworkingProfilerWindow.h, строка 187 · prototype

```
FText UE::Insights::NetworkingProfiler::SNetworkingProfilerWindow::Connection_GetSelectedTooltipText() const
```

[Разбор связанной реализации](symbols-0977.md#sym-976104)

<a id="sym-976188"></a>

## UE::Insights::NetworkingProfiler::SNetworkingProfilerWindow::ConnectionMode_OnGenerateWidget

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetworkingProfilerWindow.h, строка 189 · prototype

```
TSharedRef<SWidget> UE::Insights::NetworkingProfiler::SNetworkingProfilerWindow::ConnectionMode_OnGenerateWidget(TSharedPtr<FConnectionModeItem> InConnectionMode) const
```

Реализация для этой записи пока не установлена.

<a id="sym-976189"></a>

## UE::Insights::NetworkingProfiler::SNetworkingProfilerWindow::ConnectionMode_OnSelectionChanged

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetworkingProfilerWindow.h, строка 190 · prototype

```
void UE::Insights::NetworkingProfiler::SNetworkingProfilerWindow::ConnectionMode_OnSelectionChanged(TSharedPtr<FConnectionModeItem> NewConnectionMode,ESelectInfo::Type SelectInfo)
```

Реализация для этой записи пока не установлена.

<a id="sym-976190"></a>

## UE::Insights::NetworkingProfiler::SNetworkingProfilerWindow::ConnectionMode_GetSelectedText

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetworkingProfilerWindow.h, строка 191 · prototype

```
FText UE::Insights::NetworkingProfiler::SNetworkingProfilerWindow::ConnectionMode_GetSelectedText() const
```

[Разбор связанной реализации](symbols-0977.md#sym-976108)

<a id="sym-976191"></a>

## UE::Insights::NetworkingProfiler::SNetworkingProfilerWindow::ConnectionMode_GetSelectedTooltipText

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetworkingProfilerWindow.h, строка 192 · prototype

```
FText UE::Insights::NetworkingProfiler::SNetworkingProfilerWindow::ConnectionMode_GetSelectedTooltipText() const
```

[Разбор связанной реализации](symbols-0977.md#sym-976109)

<a id="sym-976192"></a>

## UE::Insights::NetworkingProfiler::SPacketContentView::SPacketContentView

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SPacketContentView.cpp, строка 43 · function

```
UE::Insights::NetworkingProfiler::SPacketContentView::SPacketContentView()
```

AST · строки 43–51

```
44 Инициализирует — : ProfilerWindowWeakPtr() , DrawState(MakeShared<FPacketContentViewDrawState>()) , FilteredDrawState(MakeShared<FPacketContentViewDrawState>()) , AvailableAggregationModes() , SelectedAggregationMode(nullptr)
50 Вызывает Reset()
```

<a id="sym-976193"></a>

## UE::Insights::NetworkingProfiler::SPacketContentView::~SPacketContentView

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SPacketContentView.cpp, строка 55 · function

```
UE::Insights::NetworkingProfiler::SPacketContentView::~SPacketContentView()
```

AST · строки 55–57

```
56 Пустое тело функции.
```

<a id="sym-976194"></a>

## UE::Insights::NetworkingProfiler::SPacketContentView::Reset

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SPacketContentView.cpp, строка 61 · function

```
void UE::Insights::NetworkingProfiler::SPacketContentView::Reset()
```

AST · строки 61–115

```
65 Вызывает Viewport.Reset()
69 Записывает в bIsViewportDirty значение true
71 Записывает в GameInstanceIndex значение 0
72 Записывает в ConnectionIndex значение 0
73 Записывает в ConnectionMode значение TraceServices::ENetProfilerConnectionMode::Outgoing
74 Записывает в PacketIndex значение 0
75 Записывает в PacketSequence значение 0
76 Записывает в PacketBitSize значение 0
78 Записывает в bFilterByEventType значение false
79 Записывает в FilterEventTypeIndex значение 0
80 Записывает в FilterEventName значение FText::GetEmpty()
82 Записывает в bFilterByNetId значение false
83 Записывает в FilterNetId значение 0
85 Записывает в bHighlightFilteredEvents значение false
87 Вызывает DrawState->Reset()
88 Вызывает FilteredDrawState->Reset()
89 Записывает в bIsStateDirty значение true
91 Записывает в MousePosition значение FVector2D::ZeroVector
93 Записывает в MousePositionOnButtonDown значение FVector2D::ZeroVector
94 Записывает в ViewportPosXOnButtonDown значение 0.0f
96 Записывает в MousePositionOnButtonUp значение FVector2D::ZeroVector
98 Записывает в bIsLMB_Pressed значение false
99 Записывает в bIsRMB_Pressed значение false
101 Записывает в bIsScrolling значение false
103 Вызывает HoveredEvent.Reset()
104 Вызывает SelectedEvent.Reset()
105 Вызывает Tooltip.Reset()
109 Записывает в CursorType значение ECursorType::Default
111 Вызывает UpdateDurationHistory.Reset()
112 Вызывает DrawDurationHistory.Reset()
113 Вызывает OnPaintDurationHistory.Reset()
114 Записывает в LastOnPaintTime значение FPlatformTime::Cycles64()
```

<a id="sym-976195"></a>

## UE::Insights::NetworkingProfiler::SPacketContentView::AggregationMode_OnGenerateWidget

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SPacketContentView.cpp, строка 120 · function

```
BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION TSharedRef<SWidget> UE::Insights::NetworkingProfiler::SPacketContentView::AggregationMode_OnGenerateWidget(TSharedPtr<FAggregationModeItem> InAggregationMode) const
```

AST · строки 120–125

```
122 Возвращает SNew(STextBlock) .Text(InAggregationMode->GetText()) .ToolTipText(InAggregationMode->GetTooltipText())
```

<a id="sym-976196"></a>

## UE::Insights::NetworkingProfiler::SPacketContentView::AggregationMode_OnSelectionChanged

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SPacketContentView.cpp, строка 130 · function

```
END_SLATE_FUNCTION_BUILD_OPTIMIZATION void UE::Insights::NetworkingProfiler::SPacketContentView::AggregationMode_OnSelectionChanged(TSharedPtr<FAggregationModeItem> NewAggregationMode,ESelectInfo::Type SelectInfo)
```

AST · строки 130–151

```
132 Объявляет — const bool bSameValue = (!SelectedAggregationMode.IsValid() && !NewAggregationMode.IsValid()) || (SelectedAggregationMode.IsValid() && NewAggregationMode.IsValid() && SelectedAggregationMode->Mode == NewAggregationMode->Mode);
136 Записывает в SelectedAggregationMode значение NewAggregationMode
139 Если (!bSameValue)
141   Объявляет — TSharedPtr<SNetworkingProfilerWindow> ProfilerWindow = ProfilerWindowWeakPtr.Pin();
142   Если (ProfilerWindow.IsValid())
144     Объявляет — const TSharedPtr<SPacketView> PacketView = ProfilerWindow->GetPacketView();
145     Если (PacketView.IsValid())
147       Вызывает PacketView->InvalidateState()
```

<a id="sym-976197"></a>

## UE::Insights::NetworkingProfiler::SPacketContentView::AggregationMode_GetSelectedText

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SPacketContentView.cpp, строка 155 · function

```
FText UE::Insights::NetworkingProfiler::SPacketContentView::AggregationMode_GetSelectedText() const
```

AST · строки 155–158

```
157 Возвращает SelectedAggregationMode.IsValid() ? SelectedAggregationMode->GetText() : LOCTEXT("NoAggregationModeText", "None")
```

<a id="sym-976198"></a>

## UE::Insights::NetworkingProfiler::SPacketContentView::AggregationMode_GetSelectedTooltipText

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SPacketContentView.cpp, строка 162 · function

```
FText UE::Insights::NetworkingProfiler::SPacketContentView::AggregationMode_GetSelectedTooltipText() const
```

AST · строки 162–165

```
164 Возвращает SelectedAggregationMode.IsValid() ? SelectedAggregationMode->GetTooltipText() : FText()
```

<a id="sym-976199"></a>

## UE::Insights::NetworkingProfiler::SPacketContentView::FAggregationModeItem::GetText

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SPacketContentView.cpp, строка 169 · function

```
FText UE::Insights::NetworkingProfiler::SPacketContentView::FAggregationModeItem::GetText() const
```

Границы Ctags · строки 169–182

```
171 Выбор ветви — switch (Mode)
173   Ветка TraceServices::ENetProfilerAggregationMode::Aggregate
174     Возвращает LOCTEXT("AggregationMode_Aggregate", "Aggregate")
176   Ветка TraceServices::ENetProfilerAggregationMode::InstanceMax
177     Возвращает LOCTEXT("AggregationMode_InstanceMax", "InstanceMax")
179   Ветка default
180     Возвращает LOCTEXT("AggregationMode_None", "None")
```

<a id="sym-976200"></a>

## UE::Insights::NetworkingProfiler::SPacketContentView::FAggregationModeItem::GetTooltipText

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SPacketContentView.cpp, строка 186 · function

```
FText UE::Insights::NetworkingProfiler::SPacketContentView::FAggregationModeItem::GetTooltipText() const
```

Возвращает результат GetText без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 186–189

```
188 Возвращает GetText()
```

<a id="sym-976201"></a>

## UE::Insights::NetworkingProfiler::SPacketContentView::CreateAggregationModeComboBox

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SPacketContentView.cpp, строка 194 · function

```
BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION TSharedRef<SWidget> UE::Insights::NetworkingProfiler::SPacketContentView::CreateAggregationModeComboBox()
```

AST · строки 194–207

```
196 Записывает в AggregationModeComboBox значение SNew(SComboBox<TSharedPtr<FAggregationModeItem>>) .ToolTipText(this, &SPacketContentView::AggregationMode_GetSelectedTooltipText) .OptionsSource(&AvailableAggregationModes) .OnSelectionChanged(this, &SPacketContentView::AggregationMode_OnSelectionChanged) .OnGenerateWidget(this, &SPacketContentView::AggregationMode_OnGenerateWidget) [ SNew(STextBlock) .Text(this, &SPacketContentView::AggregationMode_GetSelectedText) ]
206 Возвращает AggregationModeComboBox.ToSharedRef()
```

<a id="sym-976202"></a>

## UE::Insights::NetworkingProfiler::SPacketContentView::Construct

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SPacketContentView.cpp, строка 210 · function

```
END_SLATE_FUNCTION_BUILD_OPTIMIZATION void UE::Insights::NetworkingProfiler::SPacketContentView::Construct(const FArguments & InArgs,TSharedRef<SNetworkingProfilerWindow> InProfilerWindow)
```

AST · строки 210–457

```
212 Записывает в ProfilerWindowWeakPtr значение InProfilerWindow
214 Вызывает AvailableAggregationModes.Add(MakeShared<FAggregationModeItem>(TraceServices::ENetProfilerAggregationMode::None))
215 Вызывает AvailableAggregationModes.Add(MakeShared<FAggregationModeItem>(TraceServices::ENetProfilerAggregationMode::Aggregate))
216 Вызывает AvailableAggregationModes.Add(MakeShared<FAggregationModeItem>(TraceServices::ENetProfilerAggregationMode::InstanceMax))
217 Записывает в SelectedAggregationMode значение AvailableAggregationModes[1]
219 Объявляет — TSharedRef<SWidget> AggregationModeWidget = CreateAggregationModeComboBox();
221 Объявляет — FSlimHorizontalToolBarBuilder ToolbarBuilder(TSharedPtr<const FUICommandList>(), FMultiBoxCustomization::None);
222 Вызывает ToolbarBuilder.SetStyle(&FInsightsStyle::Get(), "SecondaryToolbar2")
224 Вызывает ToolbarBuilder.BeginSection("FindPacket")
226 Вызывает ToolbarBuilder.AddWidget( SNew(SBox) .VAlign(VAlign_Center) .Padding(FMargin(4.0f, 0.0f, 2.0f, 0.0f)) [ SNew(STextBlock) .Text(LOCTEXT("FindPacketText", "Find Packet:")) ] )
236 Вызывает ToolbarBuilder.AddToolBarButton( FUIAction(FExecuteAction::CreateSP(this, &SPacketContentView::FindPreviousPacket)), NAME_None, TAttribute<FText>(), LOCTEXT("PreviousPacketToolTip", "Previous Packet"), FSlateIcon(FInsightsStyle::GetStyleSetName(), "Icons.FindPrevious.ToolBar"), EUserInterfaceActionType::Button )
245 Вызывает ToolbarBuilder.AddWidget( SNew(SBox) .Padding(FMargin(0.0f, 0.0f, 0.0f, 0.0f)) .VAlign(VAlign_Center) [ SNew(SEditableTextBox) .RevertTextOnEscape(true) .SelectAllTextWhenFocused(true) .Text(this, &SPacketContentView::GetPacketText) .ToolTipText(LOCTEXT("SequenceNumber_Tooltip", "Sequence Number")) .OnTextCommitted(this, &SPacketContentView::Packet_OnTextCommitted) .MinDesiredWidth(40.0f) ] )
260 Вызывает ToolbarBuilder.AddToolBarButton( FUIAction(FExecuteAction::CreateSP(this, &SPacketContentView::FindNextPacket)), NAME_None, TAttribute<FText>(), LOCTEXT("NextPacketToolTip", "Next Packet"), FSlateIcon(FInsightsStyle::GetStyleSetName(), "Icons.FindNext.ToolBar"), EUserInterfaceActionType::Button )
269 Вызывает ToolbarBuilder.EndSection()
271 Вызывает ToolbarBuilder.BeginSection("FindEvent")
273 Вызывает ToolbarBuilder.AddWidget( SNew(SBox) .VAlign(VAlign_Center) .Padding(FMargin(4.0f, 0.0f, 2.0f, 0.0f)) [ SNew(STextBlock) .Text(LOCTEXT("FindEventText", "Find Event:")) ] )
283 Вызывает ToolbarBuilder.AddToolBarButton( FUIAction(FExecuteAction::CreateSP(this, &SPacketContentView::FindFirstEvent)), NAME_None, TAttribute<FText>(), LOCTEXT("FindFirstEventToolTip", "First Event"), FSlateIcon(FInsightsStyle::GetStyleSetName(), "Icons.FindFirst.ToolBar"), EUserInterfaceActionType::Button )
292 Вызывает ToolbarBuilder.AddToolBarButton( FUIAction(FExecuteAction::CreateSP(this, &SPacketContentView::FindPreviousEvent, EEventNavigationType::AnyLevel)), NAME_None, TAttribute<FText>(), LOCTEXT("FindPreviousEventToolTip", "Previous Event"), FSlateIcon(FInsightsStyle::GetStyleSetName(), "Icons.FindPrevious.ToolBar"), EUserInterfaceActionType::Button )
301 Вызывает ToolbarBuilder.AddToolBarButton( FUIAction(FExecuteAction::CreateSP(this, &SPacketContentView::FindNextEvent, EEventNavigationType::AnyLevel)), NAME_None, TAttribute<FText>(), LOCTEXT("FindNextEventToolTip", "Next Event"), FSlateIcon(FInsightsStyle::GetStyleSetName(), "Icons.FindNext.ToolBar"), EUserInterfaceActionType::Button )
310 Вызывает ToolbarBuilder.AddToolBarButton( FUIAction(FExecuteAction::CreateSP(this, &SPacketContentView::FindLastEvent)), NAME_None, TAttribute<FText>(), LOCTEXT("FindLastEventToolTip", "Last Event"), FSlateIcon(FInsightsStyle::GetStyleSetName(), "Icons.FindLast.ToolBar"), EUserInterfaceActionType::Button )
319 Вызывает ToolbarBuilder.EndSection()
321 Вызывает ToolbarBuilder.BeginSection("FilterByNetId")
323 Вызывает ToolbarBuilder.AddWidget( SNew(SHorizontalBox) + SHorizontalBox::Slot() .Padding(FMargin(4.0f, 0.0f, 2.0f, 0.0f)) .AutoWidth() [ SNew(SCheckBox) .ToolTipText(LOCTEXT("FilterByNetId_Tooltip", "Filter events that have the specified NetId.")) .IsChecked(this, &SPacketContentView::FilterByNetId_IsChecked) .OnCheckStateChanged(this, &SPacketContentView::FilterByNetId_OnCheckStateChanged) [ SNew(SBox) .Padding(FMargin(2.0f, 0.0f, 0.0f, 0.0f)) [ SNew(STextBlock) .Text(LOCTEXT("FilterByNetId_Text", "By NetId:")) ] ] ] + SHorizontalBox::Slot() .Padding(FMargin(2.0f, 0.0f, 4.0f, 0.0f)) .AutoWidth() .VAlign(VAlign_Center) [ SNew(SEditableTextBox) .RevertTextOnEscape(true) .SelectAllTextWhenFocused(true) .Text(this, &SPacketContentView::GetFilterNetIdText) .ToolTipText(LOCTEXT("NetId_Tooltip", "NetId")) .OnTextCommitted(this, &SPacketContentView::FilterNetId_OnTextCommitted) .MinDesiredWidth(40.0f) ] )
357 Вызывает ToolbarBuilder.EndSection()
359 Вызывает ToolbarBuilder.BeginSection("FilterByEventType")
361 Вызывает ToolbarBuilder.AddWidget( SNew(SHorizontalBox) + SHorizontalBox::Slot() .Padding(FMargin(4.0f, 0.0f, 2.0f, 0.0f)) .AutoWidth() [ SNew(SCheckBox) .ToolTipText(LOCTEXT("FilterByEventType_Tooltip", "Filter events that have the specified type.\n\nTo set the event type:\n\tdouble click either an event in the Packet Content view\n\tor an event type in the NetStats tree view.")) .IsChecked(this, &SPacketContentView::FilterByEventType_IsChecked) .OnCheckStateChanged(this, &SPacketContentView::FilterByEventType_OnCheckStateChanged) [ SNew(SBox) .Padding(FMargin(2.0f, 0.0f, 0.0f, 0.0f)) [ SNew(STextBlock) .Text(LOCTEXT("FilterByEventType_Text", "By Type:")) ] ] ] + SHorizontalBox::Slot() .Padding(FMargin(2.0f, 0.0f, 4.0f, 0.0f)) .AutoWidth() .VAlign(VAlign_Center) [ SNew(SEditableTextBox) .Text(this, &SPacketContentView::GetFilterEventTypeText) .ToolTipText(LOCTEXT("EventType_Tooltip", "Event Type\n\nTo set the event type:\n\tdouble click either an event in the Packet Content view\n\tor an event type in the NetStats tree view.")) .IsReadOnly(true) .MinDesiredWidth(120.0f) ] )
393 Вызывает ToolbarBuilder.EndSection()
395 Вызывает ToolbarBuilder.BeginSection("HighlightFilteredEvents")
397 Вызывает ToolbarBuilder.AddWidget( SNew(SBox) .Padding(FMargin(4.0f, 0.0f, 4.0f, 0.0f)) [ SNew(SCheckBox) .ToolTipText(LOCTEXT("HighlightFilteredEvents_Tooltip", "Highlight filtered events.")) .IsChecked(this, &SPacketContentView::HighlightFilteredEvents_IsChecked) .OnCheckStateChanged(this, &SPacketContentView::HighlightFilteredEvents_OnCheckStateChanged) [ SNew(SBox) .Padding(FMargin(4.0f, 0.0f, 4.0f, 0.0f)) [ SNew(STextBlock) .Text(LOCTEXT("HighlightFilteredEvents_Text", "Highlight")) ] ] ] )
416 Вызывает ToolbarBuilder.EndSection()
417 Вызывает ToolbarBuilder.BeginSection("AggregationType")
419 Вызывает ToolbarBuilder.AddWidget( SNew(SBox) .Padding(FMargin(12.0f, 0.0f, 0.0f, 0.0f)) [ AggregationModeWidget ] )
427 Вызывает ToolbarBuilder.EndSection()
429 Операция — ChildSlot [ SNew(SOverlay) .Visibility(EVisibility::SelfHitTestInvisible) + SOverlay::Slot() .HAlign(HAlign_Fill) .VAlign(VAlign_Top) .Padding(FMargin(0.0f)) [ ToolbarBuilder.MakeWidget() ] + SOverlay::Slot() .VAlign(VAlign_Bottom) .Padding(FMargin(0.0f)) [ SAssignNew(HorizontalScrollBar, SScrollBar) .Orientation(Orient_Horizontal) .AlwaysShowScrollbar(false) .Visibility(EVisibility::Visible) .OnUserScrolled(this, &SPacketContentView::HorizontalScrollBar_OnUserScrolled) ] ]
454 Вызывает UpdateHorizontalScrollBar()
456 Вызывает BindCommands()
```

<a id="sym-976203"></a>

## UE::Insights::NetworkingProfiler::SPacketContentView::FindPreviousPacket

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SPacketContentView.cpp, строка 461 · function

```
void UE::Insights::NetworkingProfiler::SPacketContentView::FindPreviousPacket()
```

AST · строки 461–472

```
463 Объявляет — TSharedPtr<SNetworkingProfilerWindow> ProfilerWindow = ProfilerWindowWeakPtr.Pin();
464 Если (ProfilerWindow.IsValid())
466   Объявляет — TSharedPtr<SPacketView> PacketView = ProfilerWindow->GetPacketView();
467   Если (PacketView.IsValid())
469     Вызывает PacketView->SelectPreviousPacket()
```

<a id="sym-976204"></a>

## UE::Insights::NetworkingProfiler::SPacketContentView::FindNextPacket

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SPacketContentView.cpp, строка 476 · function

```
void UE::Insights::NetworkingProfiler::SPacketContentView::FindNextPacket()
```

AST · строки 476–487

```
478 Объявляет — TSharedPtr<SNetworkingProfilerWindow> ProfilerWindow = ProfilerWindowWeakPtr.Pin();
479 Если (ProfilerWindow.IsValid())
481   Объявляет — TSharedPtr<SPacketView> PacketView = ProfilerWindow->GetPacketView();
482   Если (PacketView.IsValid())
484     Вызывает PacketView->SelectNextPacket()
```

<a id="sym-976205"></a>

## UE::Insights::NetworkingProfiler::SPacketContentView::GetPacketText

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SPacketContentView.cpp, строка 491 · function

```
FText UE::Insights::NetworkingProfiler::SPacketContentView::GetPacketText() const
```

Возвращает результат FText::AsNumber с аргументами PacketSequence. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 491–494

```
493 Возвращает FText::AsNumber(PacketSequence)
```

<a id="sym-976206"></a>

## UE::Insights::NetworkingProfiler::SPacketContentView::Packet_OnTextCommitted

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SPacketContentView.cpp, строка 498 · function

```
void UE::Insights::NetworkingProfiler::SPacketContentView::Packet_OnTextCommitted(const FText & InNewText,ETextCommit::Type InTextCommit)
```

AST · строки 498–515

```
500 Если (InNewText.IsNumeric())
502   Объявляет — uint32 NewPacketSequence = 0;
503   Вызывает TTypeFromString<uint32>::FromString(NewPacketSequence, *InNewText.ToString())
505   Объявляет — TSharedPtr<SNetworkingProfilerWindow> ProfilerWindow = ProfilerWindowWeakPtr.Pin();
506   Если (ProfilerWindow.IsValid())
508     Объявляет — TSharedPtr<SPacketView> PacketView = ProfilerWindow->GetPacketView();
509     Если (PacketView.IsValid())
511       Вызывает PacketView->SelectPacketBySequenceNumber(NewPacketSequence)
```

<a id="sym-976207"></a>

## UE::Insights::NetworkingProfiler::SPacketContentView::FindFirstEvent

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SPacketContentView.cpp, строка 519 · function

```
void UE::Insights::NetworkingProfiler::SPacketContentView::FindFirstEvent()
```

AST · строки 519–533

```
521 Если (FilteredDrawState->Events.Num() > 0)
523   Вызывает SelectedEvent.Set(FilteredDrawState->Events[0])
524   Вызывает OnSelectedEventChanged()
525   Вызывает BringEventIntoView(SelectedEvent)
527 Иначе
529   Объявляет — FMessageLog ReportMessageLog(FNetworkingProfilerManager::Get()->GetLogListingName());
530   Вызывает ReportMessageLog.Error(LOCTEXT("NoEventFound", "No event found!"))
531   Вызывает ReportMessageLog.Notify()
```

<a id="sym-976208"></a>

## UE::Insights::NetworkingProfiler::SPacketContentView::FindPreviousEvent

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SPacketContentView.cpp, строка 537 · function

```
void UE::Insights::NetworkingProfiler::SPacketContentView::FindPreviousEvent(EEventNavigationType NavigationType)
```

AST · строки 537–598

```
539 Если (!SelectedEvent.IsValid())
541   Вызывает FindFirstEvent()
542   Завершает вызов без значения
545 Объявляет — FNetworkPacketEventRef PreviousSelectedEvent = SelectedEvent;
547 Объявляет — const int32 EventCount = FilteredDrawState->Events.Num();
548 Цикл — for (int32 EventIndex = EventCount - 1; EventIndex >= 0; --EventIndex)
550   Объявляет — const FNetworkPacketEvent& Event = FilteredDrawState->Events[EventIndex];
551   Если (Event.Equals(SelectedEvent.Event))
553     Если (EventIndex > 0)
555       Выбор ветви — switch (NavigationType)
557         Ветка EEventNavigationType::AnyLevel
558           Вызывает SelectedEvent.Set(FilteredDrawState->Events[EventIndex - 1])
559           Вызывает OnSelectedEventChanged()
560           Выходит из ближайшего цикла или switch — break;
561         Ветка EEventNavigationType::SameLevel
562           Цикл — for (int32 PrevEventIndex = EventIndex - 1; PrevEventIndex >= 0; --PrevEventIndex)
564             Объявляет — const FNetworkPacketEvent& PrevEvent = FilteredDrawState->Events[PrevEventIndex];
565             Если (Event.Level == PrevEvent.Level)
567               Вызывает SelectedEvent.Set(FilteredDrawState->Events[PrevEventIndex])
568               Вызывает OnSelectedEventChanged()
569               Выходит из ближайшего цикла или switch — break;
572           Выходит из ближайшего цикла или switch — break;
573         Ветка default
574           Выходит из ближайшего цикла или switch — break;
576       Выходит из ближайшего цикла или switch — break;
579   Иначе
579     Если (Event.BitOffset <= SelectedEvent.Event.BitOffset)
581       Если (Event.BitOffset < SelectedEvent.Event.BitOffset || Event.Level < SelectedEvent.Event.Level)
583         Вызывает SelectedEvent.Set(Event)
584         Вызывает OnSelectedEventChanged()
585         Выходит из ближайшего цикла или switch — break;
590 Вызывает BringEventIntoView(SelectedEvent)
592 Если (PreviousSelectedEvent.Equals(SelectedEvent))
594   Объявляет — FMessageLog ReportMessageLog(FNetworkingProfilerManager::Get()->GetLogListingName());
595   Вызывает ReportMessageLog.Error(LOCTEXT("NoEventFound", "No event found!"))
596   Вызывает ReportMessageLog.Notify()
```

<a id="sym-976209"></a>

## UE::Insights::NetworkingProfiler::SPacketContentView::FindNextEvent

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SPacketContentView.cpp, строка 602 · function

```
void UE::Insights::NetworkingProfiler::SPacketContentView::FindNextEvent(EEventNavigationType NavigationType)
```

AST · строки 602–663

```
604 Если (!SelectedEvent.IsValid())
606   Вызывает FindLastEvent()
607   Завершает вызов без значения
610 Объявляет — FNetworkPacketEventRef PreviousSelectedEvent = SelectedEvent;
612 Объявляет — const int32 EventCount = FilteredDrawState->Events.Num();
613 Цикл — for (int32 EventIndex = 0; EventIndex < EventCount; ++EventIndex)
615   Объявляет — const FNetworkPacketEvent& Event = FilteredDrawState->Events[EventIndex];
616   Если (Event.Equals(SelectedEvent.Event))
618     Если (EventIndex < EventCount - 1)
620       Выбор ветви — switch (NavigationType)
622         Ветка EEventNavigationType::AnyLevel
623           Вызывает SelectedEvent.Set(FilteredDrawState->Events[EventIndex + 1])
624           Вызывает OnSelectedEventChanged()
625           Выходит из ближайшего цикла или switch — break;
626         Ветка EEventNavigationType::SameLevel
627           Цикл — for (int32 NextEventIndex = EventIndex + 1; NextEventIndex <= EventCount - 1; ++NextEventIndex)
629             Объявляет — const FNetworkPacketEvent& NextEvent = FilteredDrawState->Events[NextEventIndex];
630             Если (Event.Level == NextEvent.Level)
632               Вызывает SelectedEvent.Set(FilteredDrawState->Events[NextEventIndex])
633               Вызывает OnSelectedEventChanged()
634               Выходит из ближайшего цикла или switch — break;
637           Выходит из ближайшего цикла или switch — break;
638         Ветка default
639           Выходит из ближайшего цикла или switch — break;
641       Выходит из ближайшего цикла или switch — break;
644   Иначе
644     Если (Event.BitOffset >= SelectedEvent.Event.BitOffset)
646       Если (Event.BitOffset > SelectedEvent.Event.BitOffset || Event.Level > SelectedEvent.Event.Level)
648         Вызывает SelectedEvent.Set(Event)
649         Вызывает OnSelectedEventChanged()
650         Выходит из ближайшего цикла или switch — break;
655 Вызывает BringEventIntoView(SelectedEvent)
657 Если (PreviousSelectedEvent.Equals(SelectedEvent))
659   Объявляет — FMessageLog ReportMessageLog(FNetworkingProfilerManager::Get()->GetLogListingName());
660   Вызывает ReportMessageLog.Error(LOCTEXT("NoEventFound", "No event found!"))
661   Вызывает ReportMessageLog.Notify()
```

<a id="sym-976210"></a>

## UE::Insights::NetworkingProfiler::SPacketContentView::FindLastEvent

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SPacketContentView.cpp, строка 667 · function

```
void UE::Insights::NetworkingProfiler::SPacketContentView::FindLastEvent()
```

AST · строки 667–681

```
669 Если (FilteredDrawState->Events.Num() > 0)
671   Вызывает SelectedEvent.Set(FilteredDrawState->Events.Last())
672   Вызывает OnSelectedEventChanged()
673   Вызывает BringEventIntoView(SelectedEvent)
675 Иначе
677   Объявляет — FMessageLog ReportMessageLog(FNetworkingProfilerManager::Get()->GetLogListingName());
678   Вызывает ReportMessageLog.Error(LOCTEXT("NoEventFound", "No event found!"))
679   Вызывает ReportMessageLog.Notify()
```

<a id="sym-976211"></a>

## UE::Insights::NetworkingProfiler::SPacketContentView::FindPreviousLevel

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SPacketContentView.cpp, строка 685 · function

```
void UE::Insights::NetworkingProfiler::SPacketContentView::FindPreviousLevel()
```

AST · строки 685–716

```
687 Если (!SelectedEvent.IsValid())
689   Вызывает FindFirstEvent()
690   Завершает вызов без значения
693 Объявляет — const int32 EventCount = FilteredDrawState->Events.Num();
694 Цикл — for (int32 EventIndex = 0; EventIndex < EventCount; ++EventIndex)
696   Объявляет — const FNetworkPacketEvent& Event = FilteredDrawState->Events[EventIndex];
697   Если (Event.Equals(SelectedEvent.Event))
699     Цикл — for (int32 PrevEventIndex = EventIndex - 1; PrevEventIndex > 0; --PrevEventIndex)
701       Объявляет — const FNetworkPacketEvent& PrevEvent = FilteredDrawState->Events[PrevEventIndex];
702       Если (PrevEvent.Level < Event.Level && PrevEvent.BitOffset <= Event.BitOffset && PrevEvent.BitSize + PrevEvent.BitOffset >= Event.BitSize + Event.BitOffset)
706         Вызывает SelectedEvent.Set(FilteredDrawState->Events[PrevEventIndex])
707         Вызывает OnSelectedEventChanged()
708         Выходит из ближайшего цикла или switch — break;
711     Выходит из ближайшего цикла или switch — break;
715 Вызывает BringEventIntoView(SelectedEvent)
```

<a id="sym-976212"></a>

## UE::Insights::NetworkingProfiler::SPacketContentView::FindNextLevel

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SPacketContentView.cpp, строка 720 · function

```
void UE::Insights::NetworkingProfiler::SPacketContentView::FindNextLevel()
```

AST · строки 720–751

```
722 Если (!SelectedEvent.IsValid())
724   Вызывает FindLastEvent()
725   Завершает вызов без значения
728 Объявляет — const int32 EventCount = FilteredDrawState->Events.Num();
729 Цикл — for (int32 EventIndex = 0; EventIndex < EventCount; ++EventIndex)
731   Объявляет — const FNetworkPacketEvent& Event = FilteredDrawState->Events[EventIndex];
732   Если (Event.Equals(SelectedEvent.Event))
734     Цикл — for (int32 NextEventIndex = EventIndex + 1; NextEventIndex < EventCount; ++NextEventIndex)
736       Объявляет — const FNetworkPacketEvent& NextEvent = FilteredDrawState->Events[NextEventIndex];
737       Если (NextEvent.Level > Event.Level && NextEvent.BitOffset >= Event.BitOffset && NextEvent.BitSize + NextEvent.BitOffset <= Event.BitSize + Event.BitOffset)
741         Вызывает SelectedEvent.Set(FilteredDrawState->Events[NextEventIndex])
742         Вызывает OnSelectedEventChanged()
743         Выходит из ближайшего цикла или switch — break;
746     Выходит из ближайшего цикла или switch — break;
750 Вызывает BringEventIntoView(SelectedEvent)
```

<a id="sym-976213"></a>

## UE::Insights::NetworkingProfiler::SPacketContentView::FilterByNetId_IsChecked

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SPacketContentView.cpp, строка 755 · function

```
ECheckBoxState UE::Insights::NetworkingProfiler::SPacketContentView::FilterByNetId_IsChecked() const
```

Выбирает возвращаемое выражение по условию bFilterByNetId. При истинном условии вычисляется ECheckBoxState::Checked, при ложном — ECheckBoxState::Unchecked.

AST · строки 755–758

```
757 Возвращает bFilterByNetId ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-976214"></a>

## UE::Insights::NetworkingProfiler::SPacketContentView::FilterByNetId_OnCheckStateChanged

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SPacketContentView.cpp, строка 762 · function

```
void UE::Insights::NetworkingProfiler::SPacketContentView::FilterByNetId_OnCheckStateChanged(ECheckBoxState NewState)
```

AST · строки 762–776

```
764 Записывает в bFilterByNetId значение (NewState == ECheckBoxState::Checked)
765 Записывает в bIsStateDirty значение true
767 Объявляет — TSharedPtr<SNetworkingProfilerWindow> ProfilerWindow = ProfilerWindowWeakPtr.Pin();
768 Если (ProfilerWindow.IsValid())
770   Объявляет — TSharedPtr<SPacketView> PacketView = ProfilerWindow->GetPacketView();
771   Если (PacketView.IsValid())
773     Вызывает PacketView->InvalidateState()
```

<a id="sym-976215"></a>

## UE::Insights::NetworkingProfiler::SPacketContentView::GetFilterNetIdText

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SPacketContentView.cpp, строка 780 · function

```
FText UE::Insights::NetworkingProfiler::SPacketContentView::GetFilterNetIdText() const
```

Возвращает результат FText::AsNumber с аргументами FilterNetId. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 780–783

```
782 Возвращает FText::AsNumber(FilterNetId)
```

<a id="sym-976216"></a>

## UE::Insights::NetworkingProfiler::SPacketContentView::FilterNetId_OnTextCommitted

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SPacketContentView.cpp, строка 787 · function

```
void UE::Insights::NetworkingProfiler::SPacketContentView::FilterNetId_OnTextCommitted(const FText & InNewText,ETextCommit::Type InTextCommit)
```

AST · строки 787–795

```
789 Если (InNewText.IsNumeric())
791   Объявляет — uint64 NewNetId = 0;
792   Вызывает TTypeFromString<uint64>::FromString(NewNetId, *InNewText.ToString())
793   Вызывает SetFilterNetId(NewNetId)
```

<a id="sym-976217"></a>

## UE::Insights::NetworkingProfiler::SPacketContentView::FilterByEventType_IsChecked

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SPacketContentView.cpp, строка 799 · function

```
ECheckBoxState UE::Insights::NetworkingProfiler::SPacketContentView::FilterByEventType_IsChecked() const
```

Выбирает возвращаемое выражение по условию bFilterByEventType. При истинном условии вычисляется ECheckBoxState::Checked, при ложном — ECheckBoxState::Unchecked.

AST · строки 799–802

```
801 Возвращает bFilterByEventType ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-976218"></a>

## UE::Insights::NetworkingProfiler::SPacketContentView::FilterByEventType_OnCheckStateChanged

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SPacketContentView.cpp, строка 806 · function

```
void UE::Insights::NetworkingProfiler::SPacketContentView::FilterByEventType_OnCheckStateChanged(ECheckBoxState NewState)
```

AST · строки 806–820

```
808 Записывает в bFilterByEventType значение (NewState == ECheckBoxState::Checked)
809 Записывает в bIsStateDirty значение true
811 Объявляет — TSharedPtr<SNetworkingProfilerWindow> ProfilerWindow = ProfilerWindowWeakPtr.Pin();
812 Если (ProfilerWindow.IsValid())
814   Объявляет — TSharedPtr<SPacketView> PacketView = ProfilerWindow->GetPacketView();
815   Если (PacketView.IsValid())
817     Вызывает PacketView->InvalidateState()
```

<a id="sym-976219"></a>

## UE::Insights::NetworkingProfiler::SPacketContentView::HighlightFilteredEvents_IsChecked

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SPacketContentView.cpp, строка 824 · function

```
ECheckBoxState UE::Insights::NetworkingProfiler::SPacketContentView::HighlightFilteredEvents_IsChecked() const
```

Выбирает возвращаемое выражение по условию bHighlightFilteredEvents. При истинном условии вычисляется ECheckBoxState::Checked, при ложном — ECheckBoxState::Unchecked.

AST · строки 824–827

```
826 Возвращает bHighlightFilteredEvents ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-976220"></a>

## UE::Insights::NetworkingProfiler::SPacketContentView::HighlightFilteredEvents_OnCheckStateChanged

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SPacketContentView.cpp, строка 831 · function

```
void UE::Insights::NetworkingProfiler::SPacketContentView::HighlightFilteredEvents_OnCheckStateChanged(ECheckBoxState NewState)
```

AST · строки 831–835

```
833 Записывает в bHighlightFilteredEvents значение (NewState == ECheckBoxState::Checked)
834 Записывает в bIsStateDirty значение true
```

<a id="sym-976221"></a>

## UE::Insights::NetworkingProfiler::SPacketContentView::Tick

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SPacketContentView.cpp, строка 839 · function

```
void UE::Insights::NetworkingProfiler::SPacketContentView::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 839–878

```
841 Если (ThisGeometry != AllottedGeometry || bIsViewportDirty)
843   Записывает в bIsViewportDirty значение false
844   Объявляет — const float ViewWidth = static_cast<float>(AllottedGeometry.GetLocalSize().X);
845   Объявляет — const float ViewHeight = static_cast<float>(AllottedGeometry.GetLocalSize().Y);
846   Вызывает Viewport.SetSize(ViewWidth, ViewHeight)
847   Записывает в bIsStateDirty значение true
850 Записывает в ThisGeometry значение AllottedGeometry
852 Объявляет — const float FontScale = AllottedGeometry.Scale;
853 Вызывает Tooltip.SetFontScale(FontScale)
855 Объявляет — FAxisViewportDouble& ViewportX = Viewport.GetHorizontalAxisViewport();
857 Если (!bIsScrolling)
860   Если (ViewportX.UpdatePosWithinLimits())
862     Записывает в bIsStateDirty значение true
866 Если (bIsStateDirty)
868   Записывает в bIsStateDirty значение false
869   Вызывает UpdateState(FontScale)
870   Вызывает AdjustForSplitContent()
873 Вызывает Tooltip.Update()
874 Если (!MousePosition.IsZero())
876   Вызывает Tooltip.SetPosition(MousePosition, 0.0f, Viewport.GetWidth(), 0.0f, Viewport.GetHeight() - 12.0f)
```

<a id="sym-976222"></a>

## UE::Insights::NetworkingProfiler::SPacketContentView::ResetPacket

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SPacketContentView.cpp, строка 882 · function

```
void UE::Insights::NetworkingProfiler::SPacketContentView::ResetPacket()
```

AST · строки 882–902

```
884 Записывает в GameInstanceIndex значение 0
885 Записывает в ConnectionIndex значение 0
886 Записывает в ConnectionMode значение TraceServices::ENetProfilerConnectionMode::Outgoing
887 Записывает в PacketIndex значение 0
888 Записывает в PacketSequence значение 0
889 Записывает в PacketBitSize значение 0
891 Объявляет — FAxisViewportDouble& ViewportX = Viewport.GetHorizontalAxisViewport();
892 Вызывает ViewportX.SetMinMaxValueInterval(0.0, 0.0)
893 Вызывает ViewportX.CenterOnValue(0.0)
894 Вызывает UpdateHorizontalScrollBar()
896 Вызывает DrawState->Reset()
897 Вызывает FilteredDrawState->Reset()
898 Записывает в bIsStateDirty значение true
900 Вызывает HoveredEvent.Reset()
901 Вызывает SelectedEvent.Reset()
```

<a id="sym-976223"></a>

## UE::Insights::NetworkingProfiler::SPacketContentView::SetPacket

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SPacketContentView.cpp, строка 906 · function

```
void UE::Insights::NetworkingProfiler::SPacketContentView::SetPacket(uint32 InGameInstanceIndex,uint32 InConnectionIndex,TraceServices::ENetProfilerConnectionMode InConnectionMode,uint32 InPacketIndex,int64 InPacketBitSize)
```

AST · строки 906–926

```
908 Записывает в GameInstanceIndex значение InGameInstanceIndex
909 Записывает в ConnectionIndex значение InConnectionIndex
910 Записывает в ConnectionMode значение InConnectionMode
911 Записывает в PacketIndex значение InPacketIndex
912 Записывает в PacketSequence значение GetPacketSequence(InPacketIndex)
913 Записывает в PacketBitSize значение InPacketBitSize
915 Объявляет — FAxisViewportDouble& ViewportX = Viewport.GetHorizontalAxisViewport();
916 Вызывает ViewportX.SetMinMaxValueInterval(0.0, static_cast<double>(InPacketBitSize))
917 Вызывает ViewportX.CenterOnValueInterval(0.0, static_cast<double>(InPacketBitSize))
918 Вызывает UpdateHorizontalScrollBar()
920 Вызывает DrawState->Reset()
921 Вызывает FilteredDrawState->Reset()
922 Записывает в bIsStateDirty значение true
924 Вызывает HoveredEvent.Reset()
925 Вызывает SelectedEvent.Reset()
```

<a id="sym-976224"></a>

## UE::Insights::NetworkingProfiler::SPacketContentView::SetFilterNetId

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SPacketContentView.cpp, строка 930 · function

```
void UE::Insights::NetworkingProfiler::SPacketContentView::SetFilterNetId(const uint64 InNetId)
```

AST · строки 930–948

```
932 Записывает в FilterNetId значение InNetId
934 Если (bFilterByNetId)
936   Записывает в bIsStateDirty значение true
938   Объявляет — TSharedPtr<SNetworkingProfilerWindow> ProfilerWindow = ProfilerWindowWeakPtr.Pin();
939   Если (ProfilerWindow.IsValid())
941     Объявляет — TSharedPtr<SPacketView> PacketView = ProfilerWindow->GetPacketView();
942     Если (PacketView.IsValid())
944       Вызывает PacketView->InvalidateState()
```

<a id="sym-976225"></a>

## UE::Insights::NetworkingProfiler::SPacketContentView::SetFilterEventType

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SPacketContentView.cpp, строка 952 · function

```
void UE::Insights::NetworkingProfiler::SPacketContentView::SetFilterEventType(const uint32 InEventTypeIndex,const FText & InEventName)
```

AST · строки 952–971

```
954 Записывает в FilterEventTypeIndex значение InEventTypeIndex
955 Записывает в FilterEventName значение InEventName
957 Если (bFilterByEventType)
959   Записывает в bIsStateDirty значение true
961   Объявляет — TSharedPtr<SNetworkingProfilerWindow> ProfilerWindow = ProfilerWindowWeakPtr.Pin();
962   Если (ProfilerWindow.IsValid())
964     Объявляет — TSharedPtr<SPacketView> PacketView = ProfilerWindow->GetPacketView();
965     Если (PacketView.IsValid())
967       Вызывает PacketView->InvalidateState()
```

<a id="sym-976226"></a>

## UE::Insights::NetworkingProfiler::SPacketContentView::EnableFilterEventType

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SPacketContentView.cpp, строка 975 · function

```
void UE::Insights::NetworkingProfiler::SPacketContentView::EnableFilterEventType(const uint32 InEventTypeIndex)
```

AST · строки 975–997

```
977 Объявляет — FText EventName;
979 Объявляет — TSharedPtr<const TraceServices::IAnalysisSession> Session = FInsightsManager::Get()->GetSession();
980 Если (Session.IsValid())
982   Объявляет — TraceServices::FAnalysisSessionReadScope SessionReadScope(*Session.Get());
983   Объявляет — const TraceServices::INetProfilerProvider* NetProfilerProvider = TraceServices::ReadNetProfilerProvider(*Session.Get());
984   Если (NetProfilerProvider)
986     Вызывает NetProfilerProvider->ReadEventType(InEventTypeIndex, [&EventName](const TraceServices::FNetProfilerEventType& EventType) { EventName = FText::FromString(EventType.Name); })
993 Записывает в bFilterByEventType значение true
994 Вызывает SetFilterEventType(InEventTypeIndex, EventName)
995 Записывает в bHighlightFilteredEvents значение true
996 Записывает в bIsStateDirty значение true
```

<a id="sym-976227"></a>

## UE::Insights::NetworkingProfiler::SPacketContentView::EnableFilterEventType::__anond17e25150102

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SPacketContentView.cpp, строка 987 · function

```
UE::Insights::NetworkingProfiler::SPacketContentView::EnableFilterEventType::__anond17e25150102(const TraceServices::FNetProfilerEventType& EventType)
```

Лямбда AST · строки 987–989

```
986 Захват лямбды — [&EventName]
988 Записывает в EventName значение FText::FromString(EventType.Name)
```

<a id="sym-976228"></a>

## UE::Insights::NetworkingProfiler::SPacketContentView::GetPacketSequence

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SPacketContentView.cpp, строка 1001 · function

```
uint32 UE::Insights::NetworkingProfiler::SPacketContentView::GetPacketSequence(int32 InPacketIndex) const
```

AST · строки 1001–1020

```
1003 Объявляет — uint32 NewSequenceNumber = 0U;
1005 Объявляет — TSharedPtr<const TraceServices::IAnalysisSession> Session = FInsightsManager::Get()->GetSession();
1006 Если (Session.IsValid())
1008   Объявляет — TraceServices::FAnalysisSessionReadScope SessionReadScope(*Session.Get());
1009   Объявляет — const TraceServices::INetProfilerProvider* NetProfilerProvider = TraceServices::ReadNetProfilerProvider(*Session.Get());
1010   Если (NetProfilerProvider)
1012     Вызывает NetProfilerProvider->EnumeratePackets(ConnectionIndex, ConnectionMode, InPacketIndex, InPacketIndex, [&NewSequenceNumber](const TraceServices::FNetProfilerPacket& Packet) { NewSequenceNumber = Packet.SequenceNumber; })
1019 Возвращает NewSequenceNumber
```

<a id="sym-976229"></a>

## UE::Insights::NetworkingProfiler::SPacketContentView::GetPacketSequence::__anond17e25150202

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SPacketContentView.cpp, строка 1013 · function

```
UE::Insights::NetworkingProfiler::SPacketContentView::GetPacketSequence::__anond17e25150202(const TraceServices::FNetProfilerPacket& Packet)
```

Лямбда AST · строки 1013–1015

```
1012 Захват лямбды — [&NewSequenceNumber]
1014 Записывает в NewSequenceNumber значение Packet.SequenceNumber
```

<a id="sym-976230"></a>

## UE::Insights::NetworkingProfiler::SPacketContentView::DisableFilterEventType

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SPacketContentView.cpp, строка 1024 · function

```
void UE::Insights::NetworkingProfiler::SPacketContentView::DisableFilterEventType()
```

AST · строки 1024–1029

```
1026 Записывает в bFilterByEventType значение false
1027 Записывает в bHighlightFilteredEvents значение false
1028 Записывает в bIsStateDirty значение true
```

<a id="sym-976231"></a>

## UE::Insights::NetworkingProfiler::SPacketContentView::UpdateState

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SPacketContentView.cpp, строка 1033 · function

```
void UE::Insights::NetworkingProfiler::SPacketContentView::UpdateState(float FontScale)
```

AST · строки 1033–1133

```
1035 Объявляет — FStopwatch Stopwatch;
1036 Вызывает Stopwatch.Start()
1038 Если (PacketBitSize > 0)
1040   Объявляет — FPacketContentViewDrawStateBuilder Builder(*DrawState, Viewport, FontScale);
1041   Объявляет — FPacketContentViewDrawStateBuilder FilteredDrawStateBuilder(*FilteredDrawState, Viewport, FontScale);
1043   Объявляет — TSharedPtr<const TraceServices::IAnalysisSession> Session = FInsightsManager::Get()->GetSession();
1044   Если (Session.IsValid())
1046     Объявляет — TraceServices::FAnalysisSessionReadScope SessionReadScope(*Session.Get());
1047     Объявляет — const TraceServices::INetProfilerProvider* NetProfilerProvider = TraceServices::ReadNetProfilerProvider(*Session.Get());
1048     Если (NetProfilerProvider)
1051       Объявляет — const uint32 StartPos = 0U;
1052       Объявляет — const uint32 EndPos = ~0U;
1053       Объявляет — uint32 EndNetIdMatchPos = ~0U;
1054       Объявляет — uint32 EndEventTypeMatchPos = ~0U;
1055       Объявляет — uint32 HighestEndPos = 0;
1057       Вызывает NetProfilerProvider->EnumeratePacketContentEventsByPosition(ConnectionIndex, ConnectionMode, PacketIndex, StartPos, EndPos, [this, &Builder, &FilteredDrawStateBuilder, NetProfilerProvider, &EndNetIdMatchPos, &EndEventTypeMatchPos, &HighestEndPos](const TraceServices::FNetProfilerContentEvent& Event) { const TCHAR* Name = nullptr; if (Event.EndPos > HighestEndPos) { HighestEndPos = Event.EndPos; } uint32 NameIndex = Event.NameIndex; uint64 NetId = 0; if (Event.ObjectInstanceIndex != 0) { NetProfilerProvider->ReadObject(GameInstanceIndex, Event.ObjectInstanceIndex, [&NetId, &NameIndex](const TraceServices::FNetProfilerObjectInstance& ObjectInstance) { NameIndex = ObjectInstance.NameIndex; NetId = ObjectInstance.NetObjectId; }); } NetProfilerProvider->ReadName(NameIndex, [&Name](const TraceServices::FNetProfilerName& NetProfilerName) { Name = NetProfilerName.Name; }); Builder.AddEvent(Event, Name, NetId); // Include events and sub-events matching event type if (bFilterByEventType) { if (Event.EndPos > EndEventTypeMatchPos) { EndEventTypeMatchPos = ~0U; } if (EndEventTypeMatchPos == ~0U && FilterEventTypeIndex == Event.EventTypeIndex) { EndEventTypeMatchPos = Event.EndPos; } } // Include events and sub-events matching net id if (bFilterByNetId) { if (Event.EndPos > EndNetIdMatchPos) { EndNetIdMatchPos = ~0U; } if (EndNetIdMatchPos == ~0U && (Event.ObjectInstanceIndex != 0 && FilterNetId == NetId)) { EndNetIdMatchPos = Event.EndPos; } } if ((!bFilterByNetId || EndNetIdMatchPos != ~0U) && (!bFilterByEventType || EndEventTypeMatchPos != ~0U)) { FilteredDrawStateBuilder.AddEvent(Event, Name, NetId); } })
1116       Объявляет — FAxisViewportDouble& ViewportX = Viewport.GetHorizontalAxisViewport();
1117       Если (HighestEndPos > ViewportX.GetMaxValue())
1119         Записывает в PacketBitSize значение HighestEndPos
1120         Вызывает ViewportX.SetMinMaxValueInterval(0.0, static_cast<double>(PacketBitSize))
1121         Вызывает ViewportX.CenterOnValueInterval(0.0, static_cast<double>(PacketBitSize))
1122         Вызывает UpdateHorizontalScrollBar()
1127   Вызывает Builder.Flush()
1128   Вызывает FilteredDrawStateBuilder.Flush()
1131 Вызывает Stopwatch.Stop()
1132 Вызывает UpdateDurationHistory.AddValue(Stopwatch.AccumulatedTime)
```

<a id="sym-976232"></a>

## UE::Insights::NetworkingProfiler::SPacketContentView::UpdateState::__anond17e25150302

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SPacketContentView.cpp, строка 1058 · function

```
UE::Insights::NetworkingProfiler::SPacketContentView::UpdateState::__anond17e25150302(const TraceServices::FNetProfilerContentEvent& Event)
```

Лямбда AST · строки 1058–1114

```
1057 Захват лямбды — [this, &Builder, &FilteredDrawStateBuilder, NetProfilerProvider, &EndNetIdMatchPos, &EndEventTypeMatchPos, &HighestEndPos]
1059 Объявляет — const TCHAR* Name = nullptr;
1061 Если (Event.EndPos > HighestEndPos)
1063   Записывает в HighestEndPos значение Event.EndPos
1066 Объявляет — uint32 NameIndex = Event.NameIndex;
1067 Объявляет — uint64 NetId = 0;
1068 Если (Event.ObjectInstanceIndex != 0)
1070   Вызывает NetProfilerProvider->ReadObject(GameInstanceIndex, Event.ObjectInstanceIndex, [&NetId, &NameIndex](const TraceServices::FNetProfilerObjectInstance& ObjectInstance) { NameIndex = ObjectInstance.NameIndex; NetId = ObjectInstance.NetObjectId; })
1077 Вызывает NetProfilerProvider->ReadName(NameIndex, [&Name](const TraceServices::FNetProfilerName& NetProfilerName) { Name = NetProfilerName.Name; })
1082 Вызывает Builder.AddEvent(Event, Name, NetId)
1085 Если (bFilterByEventType)
1087   Если (Event.EndPos > EndEventTypeMatchPos)
1089     Записывает в EndEventTypeMatchPos значение ~0U
1091   Если (EndEventTypeMatchPos == ~0U && FilterEventTypeIndex == Event.EventTypeIndex)
1093     Записывает в EndEventTypeMatchPos значение Event.EndPos
1098 Если (bFilterByNetId)
1100   Если (Event.EndPos > EndNetIdMatchPos)
1102     Записывает в EndNetIdMatchPos значение ~0U
1104   Если (EndNetIdMatchPos == ~0U && (Event.ObjectInstanceIndex != 0 && FilterNetId == NetId))
1106     Записывает в EndNetIdMatchPos значение Event.EndPos
1110 Если ((!bFilterByNetId || EndNetIdMatchPos != ~0U) && (!bFilterByEventType || EndEventTypeMatchPos != ~0U))
1112   Вызывает FilteredDrawStateBuilder.AddEvent(Event, Name, NetId)
```

<a id="sym-976233"></a>

## UE::Insights::NetworkingProfiler::SPacketContentView::UpdateState::__anond17e25150302::__anond17e25150402

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SPacketContentView.cpp, строка 1071 · function

```
UE::Insights::NetworkingProfiler::SPacketContentView::UpdateState::__anond17e25150302::__anond17e25150402(const TraceServices::FNetProfilerObjectInstance& ObjectInstance)
```

Лямбда AST · строки 1071–1074

```
1070 Захват лямбды — [&NetId, &NameIndex]
1072 Записывает в NameIndex значение ObjectInstance.NameIndex
1073 Записывает в NetId значение ObjectInstance.NetObjectId
```

<a id="sym-976234"></a>

## UE::Insights::NetworkingProfiler::SPacketContentView::UpdateState::__anond17e25150302::__anond17e25150502

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SPacketContentView.cpp, строка 1078 · function

```
UE::Insights::NetworkingProfiler::SPacketContentView::UpdateState::__anond17e25150302::__anond17e25150502(const TraceServices::FNetProfilerName& NetProfilerName)
```

Лямбда AST · строки 1078–1080

```
1077 Захват лямбды — [&Name]
1079 Записывает в Name значение NetProfilerName.Name
```

<a id="sym-976235"></a>

## UE::Insights::NetworkingProfiler::SPacketContentView::UpdateHoveredEvent

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SPacketContentView.cpp, строка 1137 · function

```
void UE::Insights::NetworkingProfiler::SPacketContentView::UpdateHoveredEvent()
```

AST с фрагментами · строки 1137–1216

```
1139 Записывает в HoveredEvent значение GetEventAtMousePosition(static_cast<float>(MousePosition.X), static_cast<float>(MousePosition.Y))
1149 Если (HoveredEvent.IsValid())
1152   Вызывает Tooltip.ResetContent()
1154   Объявляет — const FNetworkPacketEvent& Event = HoveredEvent.Event;
1155   Объявляет — FString Name(TEXT("?"));
1156   Объявляет — TraceServices::FNetProfilerEventType EventType;
1157   Объявляет — TraceServices::FNetProfilerObjectInstance ObjectInstance;
1159   Объявляет — TSharedPtr<const TraceServices::IAnalysisSession> Session = FInsightsManager::Get()->GetSession();
1160   Если (Session.IsValid())
1162     Объявляет — TraceServices::FAnalysisSessionReadScope SessionReadScope(*Session.Get());
1163     Объявляет — const TraceServices::INetProfilerProvider* NetProfilerProvider = TraceServices::ReadNetProfilerProvider(*Session.Get());
1164     Если (NetProfilerProvider)
1166       Вызывает NetProfilerProvider->ReadEventType(Event.EventTypeIndex, [&EventType](const TraceServices::FNetProfilerEventType& InEventType) { EventType = InEventType; })
1171       Вызывает NetProfilerProvider->ReadName(EventType.NameIndex, [&Name](const TraceServices::FNetProfilerName& NetProfilerName) { Name = NetProfilerName.Name; })
1176       Если (Event.ObjectInstanceIndex != 0)
1178         Вызывает NetProfilerProvider->ReadObject(GameInstanceIndex, Event.ObjectInstanceIndex, [&ObjectInstance](const TraceServices::FNetProfilerObjectInstance& InObjectInstance) { ObjectInstance = InObjectInstance; })
1186   Вызывает Tooltip.AddTitle(Name)
1188   Если (Event.ObjectInstanceIndex != 0)
1190     Вызывает Tooltip.AddNameValueTextLine(TEXT("Net Id:"), FText::AsNumber(ObjectInstance.NetObjectId).ToString())
1191     Вызывает Tooltip.AddNameValueTextLine(TEXT("Type Id:"), FString::Printf(TEXT("0x%016" UINT64_x_FMT), ObjectInstance.TypeId))
1192     Вызывает Tooltip.AddNameValueTextLine(TEXT("Obj. LifeTime:"), FString::Format(TEXT("from {0} to {1}"), { FormatTimeAuto(ObjectInstance.LifeTime.Begin), FormatTimeAuto(ObjectInstance.LifeTime.End)}))
1196   Вызывает Tooltip.AddNameValueTextLine(TEXT("Offset:"), FString::Format(TEXT("bit {0}"), { FText::AsNumber(Event.BitOffset).ToString() }))
1197   Если (Event.BitSize == 1)
1199     Вызывает Tooltip.AddNameValueTextLine(TEXT("Size:"), TEXT("1 bit"))
1201   Иначе
1203     Вызывает Tooltip.AddNameValueTextLine(TEXT("Size:"), FString::Format(TEXT("{0} bits"), { FText::AsNumber(Event.BitSize).ToString() }))
1206   Вызывает Tooltip.AddNameValueTextLine(TEXT("Level:"), FText::AsNumber(Event.Level).ToString())
1208   Вызывает Tooltip.UpdateLayout()
1210   Вызывает Tooltip.SetDesiredOpacity(1.0f)
1212 Иначе
1214   Вызывает Tooltip.SetDesiredOpacity(0.0f)
```

<a id="sym-976236"></a>

## UE::Insights::NetworkingProfiler::SPacketContentView::UpdateHoveredEvent::__anond17e25150602

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SPacketContentView.cpp, строка 1167 · function

```
UE::Insights::NetworkingProfiler::SPacketContentView::UpdateHoveredEvent::__anond17e25150602(const TraceServices::FNetProfilerEventType& InEventType)
```

Лямбда AST · строки 1167–1169

```
1166 Захват лямбды — [&EventType]
1168 Записывает в EventType значение InEventType
```

<a id="sym-976237"></a>

## UE::Insights::NetworkingProfiler::SPacketContentView::UpdateHoveredEvent::__anond17e25150702

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SPacketContentView.cpp, строка 1172 · function

```
UE::Insights::NetworkingProfiler::SPacketContentView::UpdateHoveredEvent::__anond17e25150702(const TraceServices::FNetProfilerName& NetProfilerName)
```

Лямбда AST · строки 1172–1174

```
1171 Захват лямбды — [&Name]
1173 Записывает в Name значение NetProfilerName.Name
```

<a id="sym-976238"></a>

## UE::Insights::NetworkingProfiler::SPacketContentView::UpdateHoveredEvent::__anond17e25150802

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SPacketContentView.cpp, строка 1179 · function

```
UE::Insights::NetworkingProfiler::SPacketContentView::UpdateHoveredEvent::__anond17e25150802(const TraceServices::FNetProfilerObjectInstance& InObjectInstance)
```

Лямбда AST · строки 1179–1181

```
1178 Захват лямбды — [&ObjectInstance]
1180 Записывает в ObjectInstance значение InObjectInstance
```

<a id="sym-976239"></a>

## UE::Insights::NetworkingProfiler::SPacketContentView::OnSelectedEventChanged

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SPacketContentView.cpp, строка 1220 · function

```
void UE::Insights::NetworkingProfiler::SPacketContentView::OnSelectedEventChanged()
```

AST · строки 1220–1231

```
1222 Объявляет — TSharedPtr<SNetworkingProfilerWindow> ProfilerWindow = ProfilerWindowWeakPtr.Pin();
1223 Если (ProfilerWindow.IsValid())
1225   Если (SelectedEvent.IsValid())
1228     Вызывает ProfilerWindow->SetSelectedEventTypeIndex(SelectedEvent.Event.EventTypeIndex)
```

<a id="sym-976240"></a>

## UE::Insights::NetworkingProfiler::SPacketContentView::SelectHoveredEvent

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SPacketContentView.cpp, строка 1235 · function

```
void UE::Insights::NetworkingProfiler::SPacketContentView::SelectHoveredEvent()
```

AST · строки 1235–1240

```
1237 Записывает в SelectedEvent значение HoveredEvent
1238 Вызывает OnSelectedEventChanged()
1239 Вызывает BringEventIntoView(SelectedEvent)
```

<a id="sym-976241"></a>

## UE::Insights::NetworkingProfiler::SPacketContentView::GetEventAtMousePosition

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SPacketContentView.cpp, строка 1244 · function

```
FNetworkPacketEventRef UE::Insights::NetworkingProfiler::SPacketContentView::GetEventAtMousePosition(float X,float Y)
```

AST · строки 1244–1267

```
1246 Если (!bIsStateDirty)
1248   Перебор — for (const FNetworkPacketEvent& Event : DrawState->Events)
1250     Объявляет — const FAxisViewportDouble& ViewportX = Viewport.GetHorizontalAxisViewport();
1252     Объявляет — const float EventX1 = ViewportX.GetRoundedOffsetForValue(static_cast<double>(Event.BitOffset));
1253     Объявляет — const float EventX2 = ViewportX.GetRoundedOffsetForValue(static_cast<double>(Event.BitOffset + Event.BitSize));
1255     Объявляет — const float EventY = Viewport.GetTopEventPosY() + (Viewport.GetEventHeight() + Viewport.GetEventDY()) * static_cast<float>(Event.Level);
1257     Объявляет — constexpr float ToleranceX = 1.0f;
1259     Если (X >= EventX1 - ToleranceX && X <= EventX2 && Y >= EventY - Viewport.GetEventDY() / 2 && Y < EventY + Viewport.GetEventHeight() + Viewport.GetEventDY() / 2)
1262       Возвращает FNetworkPacketEventRef(Event)
1266 Возвращает FNetworkPacketEventRef()
```

<a id="sym-976242"></a>

## UE::Insights::NetworkingProfiler::SPacketContentView::OnPaint

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SPacketContentView.cpp, строка 1271 · function

```
int32 UE::Insights::NetworkingProfiler::SPacketContentView::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

AST с фрагментами · строки 1271–1427

```
1273 Объявляет — const bool bEnabled = ShouldBeEnabled(bParentEnabled);
1274 Объявляет — const ESlateDrawEffect DrawEffects = bEnabled ? ESlateDrawEffect::None : ESlateDrawEffect::DisabledEffect;
1275 Объявляет — FDrawContext DrawContext(AllottedGeometry, MyCullingRect, InWidgetStyle, DrawEffects, OutDrawElements, LayerId);
1277 Объявляет — const float ViewWidth = static_cast<float>(AllottedGeometry.Size.X);
1278 Объявляет — const float ViewHeight = static_cast<float>(AllottedGeometry.Size.Y);
1282 Объявляет — FStopwatch Stopwatch;
1283 Вызывает Stopwatch.Start()
1285 Объявляет — FPacketContentViewDrawHelper Helper(DrawContext, Viewport);
1287 Вызывает Helper.DrawBackground()
1289 Если (bHighlightFilteredEvents && (bFilterByNetId || bFilterByEventType))
1291   Вызывает Helper.Draw(*DrawState, 0.1f)
1292   Вызывает Helper.Draw(*FilteredDrawState)
1294 Иначе
1297   Вызывает Helper.Draw(*DrawState)
1300 Если (!FNetworkPacketEventRef::AreEquals(SelectedEvent, HoveredEvent))
1303   Если (SelectedEvent.IsValid())
1305     Вызывает Helper.DrawEventHighlight(SelectedEvent.Event, FPacketContentViewDrawHelper::EHighlightMode::Selected)
1309   Если (HoveredEvent.IsValid())
1311     Вызывает Helper.DrawEventHighlight(HoveredEvent.Event, FPacketContentViewDrawHelper::EHighlightMode::Hovered)
1314 Иначе
1317   Если (SelectedEvent.IsValid())
1319     Вызывает Helper.DrawEventHighlight(SelectedEvent.Event, FPacketContentViewDrawHelper::EHighlightMode::SelectedAndHovered)
1324 Вызывает Tooltip.Draw(DrawContext)
1326 Вызывает Stopwatch.Stop()
1327 Вызывает DrawDurationHistory.AddValue(Stopwatch.AccumulatedTime)
1331 Объявляет — const bool bShouldDisplayDebugInfo = FInsightsManager::Get()->IsDebugInfoEnabled();
1332 Если (bShouldDisplayDebugInfo)
1334   Объявляет — const FSlateBrush* WhiteBrush = FAppStyle::Get().GetBrush("WhiteBrush");
1335   Объявляет — FSlateFontInfo SummaryFont = FAppStyle::Get().GetFontStyle("SmallFont");
1337   Объявляет — const TSharedRef<FSlateFontMeasure> FontMeasureService = FSlateApplication::Get().GetRenderer()->GetFontMeasureService();
1338   Объявляет — const float FontScale = DrawContext.Geometry.Scale;
1339   Объявляет — const float MaxFontCharHeight = static_cast<float>(FontMeasureService->Measure(TEXT("!"), SummaryFont, FontScale).Y / FontScale);
1340   Объявляет — const float DbgDY = MaxFontCharHeight;
1342   Объявляет — const float DbgW = 280.0f;
1343   Объявляет — const float DbgH = DbgDY * 5 + 3.0f;
1344   Объявляет — const float DbgX = ViewWidth - DbgW - 20.0f;
1345   Объявляет — float DbgY = 7.0f;
1347   Операция — DrawContext.LayerId++
1349   Вызывает DrawContext.DrawBox(DbgX - 2.0f, DbgY - 2.0f, DbgW, DbgH, WhiteBrush, FLinearColor(1.0f, 1.0f, 1.0f, 0.9f))
1350   Операция — DrawContext.LayerId++
1352   Объявляет — FLinearColor DbgTextColor(0.0f, 0.0f, 0.0f, 0.9f);
1355   Объявляет — const uint64 CurrentTime = FPlatformTime::Cycles64();
1356   Объявляет — const uint64 OnPaintDuration = CurrentTime - LastOnPaintTime;
1357   Записывает в LastOnPaintTime значение CurrentTime
1358   Вызывает OnPaintDurationHistory.AddValue(OnPaintDuration)
1359   Объявляет — const uint64 AvgOnPaintDuration = OnPaintDurationHistory.ComputeAverage();
1360   Объявляет — const uint64 AvgOnPaintDurationMs = FStopwatch::Cycles64ToMilliseconds(AvgOnPaintDuration);
1361   Объявляет — const double AvgOnPaintFps = AvgOnPaintDurationMs != 0 ? 1.0 / FStopwatch::Cycles64ToSeconds(AvgOnPaintDuration) : 0.0;
1363   Объявляет — const uint64 AvgUpdateDurationMs = FStopwatch::Cycles64ToMilliseconds(UpdateDurationHistory.ComputeAverage());
1364   Объявляет — const uint64 AvgDrawDurationMs = FStopwatch::Cycles64ToMilliseconds(DrawDurationHistory.ComputeAverage());
1367   Вызывает DrawContext.DrawText ( DbgX, DbgY, FString::Printf(TEXT("U: %" UINT64_FMT " ms    D: %" UINT64_FMT " ms + %" UINT64_FMT " ms = %" UINT64_FMT " ms (%" INT64_FMT " fps)"), AvgUpdateDurationMs, // average duration of UpdateState calls AvgDrawDurationMs, // drawing time AvgOnPaintDurationMs - AvgDrawDurationMs, // other overhead to OnPaint calls AvgOnPaintDurationMs, // average time between two OnPaint calls FMath::RoundToInt(AvgOnPaintFps)), // framerate of OnPaint calls SummaryFont, DbgTextColor )
1378   Обновляет DbgY операцией += с DbgDY
1381   Вызывает DrawContext.DrawText ( DbgX, DbgY, FString::Printf(TEXT("U: %s events"), *FText::AsNumber(DrawState->Events.Num()).ToString()), SummaryFont, DbgTextColor )
1388   Обновляет DbgY операцией += с DbgDY
1391   Вызывает DrawContext.DrawText ( DbgX, DbgY, FString::Printf(TEXT("D: %s boxes, %s borders (%s merged), %s texts"), *FText::AsNumber(DrawState->Boxes.Num()).ToString(), *FText::AsNumber(DrawState->Borders.Num()).ToString(), *FText::AsNumber(DrawState->GetNumMergedBoxes()).ToString(), *FText::AsNumber(DrawState->Texts.Num()).ToString()), SummaryFont, DbgTextColor )
1401   Обновляет DbgY операцией += с DbgDY
1404   Вызывает DrawContext.DrawText ( DbgX, DbgY, Viewport.GetHorizontalAxisViewport().ToDebugString(TEXT("X")), SummaryFont, DbgTextColor )
1410   Обновляет DbgY операцией += с DbgDY
1413   Вызывает DrawContext.DrawText ( DbgX, DbgY, FString::Printf(TEXT("Game Instance %d, Connection %d (%s), Packet %d"), GameInstanceIndex, ConnectionIndex, (ConnectionMode == TraceServices::ENetProfilerConnectionMode::Outgoing) ? TEXT("Outgoing") : TEXT("Incoming"), PacketIndex), SummaryFont, DbgTextColor )
1423   Обновляет DbgY операцией += с DbgDY
1426 Возвращает SCompoundWidget::OnPaint(Args, AllottedGeometry, MyCullingRect, OutDrawElements, LayerId, InWidgetStyle, bParentEnabled && IsEnabled())
```

<a id="sym-976243"></a>

## UE::Insights::NetworkingProfiler::SPacketContentView::OnMouseButtonDown

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SPacketContentView.cpp, строка 1431 · function

```
FReply UE::Insights::NetworkingProfiler::SPacketContentView::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 1431–1456

```
1433 Объявляет — FReply Reply = FReply::Unhandled();
1435 Записывает в MousePosition значение MyGeometry.AbsoluteToLocal(MouseEvent.GetScreenSpacePosition())
1436 Записывает в MousePositionOnButtonDown значение MousePosition
1438 Записывает в ViewportPosXOnButtonDown значение Viewport.GetHorizontalAxisViewport().GetPos()
1440 Если (MouseEvent.GetEffectingButton() == EKeys::LeftMouseButton)
1442   Записывает в bIsLMB_Pressed значение true
1445   Записывает в Reply значение FReply::Handled().CaptureMouse(SharedThis(this))
1447 Иначе
1447   Если (MouseEvent.GetEffectingButton() == EKeys::RightMouseButton)
1449     Записывает в bIsRMB_Pressed значение true
1452     Записывает в Reply значение FReply::Handled().CaptureMouse(SharedThis(this))
1455 Возвращает Reply
```

<a id="sym-976244"></a>

## UE::Insights::NetworkingProfiler::SPacketContentView::OnMouseButtonUp

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SPacketContentView.cpp, строка 1460 · function

```
FReply UE::Insights::NetworkingProfiler::SPacketContentView::OnMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 1460–1513

```
1462 Объявляет — FReply Reply = FReply::Unhandled();
1464 Записывает в MousePosition значение MyGeometry.AbsoluteToLocal(MouseEvent.GetScreenSpacePosition())
1465 Записывает в MousePositionOnButtonUp значение MousePosition
1467 Объявляет — const bool bIsValidForMouseClick = MousePositionOnButtonUp.Equals(MousePositionOnButtonDown, MOUSE_SNAP_DISTANCE);
1469 Если (MouseEvent.GetEffectingButton() == EKeys::LeftMouseButton)
1471   Если (bIsLMB_Pressed)
1473     Если (bIsScrolling)
1475       Записывает в bIsScrolling значение false
1476       Записывает в CursorType значение ECursorType::Default
1478     Иначе
1478       Если (bIsValidForMouseClick)
1481         Вызывает UpdateHoveredEvent()
1482         Вызывает SelectHoveredEvent()
1486     Записывает в Reply значение FReply::Handled().ReleaseMouseCapture()
1488     Записывает в bIsLMB_Pressed значение false
1491 Иначе
1491   Если (MouseEvent.GetEffectingButton() == EKeys::RightMouseButton)
1493     Если (bIsRMB_Pressed)
1495       Если (bIsScrolling)
1497         Записывает в bIsScrolling значение false
1498         Записывает в CursorType значение ECursorType::Default
1500       Иначе
1500         Если (bIsValidForMouseClick)
1506       Записывает в Reply значение FReply::Handled().ReleaseMouseCapture()
1508       Записывает в bIsRMB_Pressed значение false
1512 Возвращает Reply
```

<a id="sym-976245"></a>

## UE::Insights::NetworkingProfiler::SPacketContentView::OnMouseMove

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SPacketContentView.cpp, строка 1517 · function

```
FReply UE::Insights::NetworkingProfiler::SPacketContentView::OnMouseMove(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 1517–1555

```
1519 Объявляет — FReply Reply = FReply::Unhandled();
1521 Записывает в MousePosition значение MyGeometry.AbsoluteToLocal(MouseEvent.GetScreenSpacePosition())
1523 Если (!MouseEvent.GetCursorDelta().IsZero())
1525   Если (MouseEvent.IsMouseButtonDown(EKeys::LeftMouseButton) || MouseEvent.IsMouseButtonDown(EKeys::RightMouseButton))
1528     Если (HasMouseCapture())
1530       Если (!bIsScrolling)
1532         Записывает в bIsScrolling значение true
1533         Записывает в CursorType значение ECursorType::Hand
1535         Вызывает HoveredEvent.Reset()
1536         Вызывает Tooltip.SetDesiredOpacity(0.0f)
1539       Объявляет — FAxisViewportDouble& ViewportX = Viewport.GetHorizontalAxisViewport();
1540       Объявляет — const float PosX = ViewportPosXOnButtonDown + static_cast<float>(MousePositionOnButtonDown.X - MousePosition.X);
1541       Вызывает ViewportX.ScrollAtPos(PosX)
1542       Вызывает UpdateHorizontalScrollBar()
1543       Записывает в bIsStateDirty значение true
1546   Иначе
1548     Вызывает UpdateHoveredEvent()
1551   Записывает в Reply значение FReply::Handled()
1554 Возвращает Reply
```

<a id="sym-976246"></a>

## UE::Insights::NetworkingProfiler::SPacketContentView::OnMouseEnter

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SPacketContentView.cpp, строка 1559 · function

```
void UE::Insights::NetworkingProfiler::SPacketContentView::OnMouseEnter(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 1559–1561

```
1560 Пустое тело функции.
```

<a id="sym-976247"></a>

## UE::Insights::NetworkingProfiler::SPacketContentView::OnMouseLeave

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SPacketContentView.cpp, строка 1565 · function

```
void UE::Insights::NetworkingProfiler::SPacketContentView::OnMouseLeave(const FPointerEvent & MouseEvent)
```

AST · строки 1565–1582

```
1567 Если (!HasMouseCapture())
1570   Записывает в bIsScrolling значение false
1572   Записывает в bIsLMB_Pressed значение false
1573   Записывает в bIsRMB_Pressed значение false
1575   Записывает в MousePosition значение FVector2D::ZeroVector
1577   Вызывает HoveredEvent.Reset()
1578   Вызывает Tooltip.SetDesiredOpacity(0.0f)
1580   Записывает в CursorType значение ECursorType::Default
```

<a id="sym-976248"></a>

## UE::Insights::NetworkingProfiler::SPacketContentView::OnMouseWheel

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SPacketContentView.cpp, строка 1586 · function

```
FReply UE::Insights::NetworkingProfiler::SPacketContentView::OnMouseWheel(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 1586–1601

```
1588 Записывает в MousePosition значение MyGeometry.AbsoluteToLocal(MouseEvent.GetScreenSpacePosition())
1596 Объявляет — const float Delta = MouseEvent.GetWheelDelta();
1597 Вызывает ZoomHorizontally(Delta, static_cast<float>(MousePosition.X))
1600 Возвращает FReply::Handled()
```

<a id="sym-976249"></a>

## UE::Insights::NetworkingProfiler::SPacketContentView::OnMouseButtonDoubleClick

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SPacketContentView.cpp, строка 1605 · function

```
FReply UE::Insights::NetworkingProfiler::SPacketContentView::OnMouseButtonDoubleClick(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 1605–1621

```
1608 Вызывает UpdateHoveredEvent()
1609 Вызывает SelectHoveredEvent()
1611 Если (SelectedEvent.IsValid())
1613   Вызывает EnableFilterEventType(SelectedEvent.Event.EventTypeIndex)
1615 Иначе
1617   Вызывает DisableFilterEventType()
1620 Возвращает FReply::Handled()
```

<a id="sym-976250"></a>

## UE::Insights::NetworkingProfiler::SPacketContentView::OnCursorQuery

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SPacketContentView.cpp, строка 1625 · function

```
FCursorReply UE::Insights::NetworkingProfiler::SPacketContentView::OnCursorQuery(const FGeometry & MyGeometry,const FPointerEvent & CursorEvent) const
```

AST · строки 1625–1639

```
1627 Объявляет — FCursorReply CursorReply = FCursorReply::Unhandled();
1629 Если (CursorType == ECursorType::Arrow)
1631   Записывает в CursorReply значение FCursorReply::Cursor(EMouseCursor::ResizeLeftRight)
1633 Иначе
1633   Если (CursorType == ECursorType::Hand)
1635     Записывает в CursorReply значение FCursorReply::Cursor(EMouseCursor::GrabHand)
1638 Возвращает CursorReply
```

<a id="sym-976251"></a>

## UE::Insights::NetworkingProfiler::SPacketContentView::OnKeyDown

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SPacketContentView.cpp, строка 1643 · function

```
FReply UE::Insights::NetworkingProfiler::SPacketContentView::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

AST · строки 1643–1719

```
1645 Если (InKeyEvent.GetKey() == EKeys::Left)
1647   Если (InKeyEvent.GetModifierKeys().IsShiftDown())
1649     Вызывает FindFirstEvent()
1651   Иначе
1651     Если (InKeyEvent.GetModifierKeys().IsControlDown() || InKeyEvent.GetModifierKeys().IsCommandDown())
1654       Объявляет — TSharedPtr<SNetworkingProfilerWindow> ProfilerWindow = ProfilerWindowWeakPtr.Pin();
1655       Если (ProfilerWindow.IsValid())
1657         Объявляет — const TSharedPtr<SPacketView> PacketView = ProfilerWindow->GetPacketView();
1658         Если (PacketView.IsValid())
1660           Вызывает PacketView->SelectPreviousPacket()
1664     Иначе
1666       Вызывает FindPreviousEvent(EEventNavigationType::SameLevel)
1668   Возвращает FReply::Handled()
1670 Иначе
1670   Если (InKeyEvent.GetKey() == EKeys::Right)
1672     Если (InKeyEvent.GetModifierKeys().IsShiftDown())
1674       Вызывает FindLastEvent()
1676     Иначе
1676       Если (InKeyEvent.GetModifierKeys().IsControlDown() || InKeyEvent.GetModifierKeys().IsCommandDown())
1679         Объявляет — TSharedPtr<SNetworkingProfilerWindow> ProfilerWindow = ProfilerWindowWeakPtr.Pin();
1680         Если (ProfilerWindow.IsValid())
1682           Объявляет — const TSharedPtr<SPacketView> PacketView = ProfilerWindow->GetPacketView();
1683           Если (PacketView.IsValid())
1685             Вызывает PacketView->SelectNextPacket()
1689       Иначе
1691         Вызывает FindNextEvent(EEventNavigationType::SameLevel)
1693     Возвращает FReply::Handled()
1695   Иначе
1695     Если (InKeyEvent.GetKey() == EKeys::Up)
1697       Вызывает FindPreviousLevel()
1698       Возвращает FReply::Handled()
1700     Иначе
1700       Если (InKeyEvent.GetKey() == EKeys::Down)
1702         Вызывает FindNextLevel()
1703         Возвращает FReply::Handled()
1705       Иначе
1705         Если (InKeyEvent.GetKey() == EKeys::Equals || InKeyEvent.GetKey() == EKeys::Add)
1708           Вызывает ZoomHorizontally(1.0f, static_cast<float>(MousePosition.X))
1709           Возвращает FReply::Handled()
1711         Иначе
1711           Если (InKeyEvent.GetKey() == EKeys::Hyphen || InKeyEvent.GetKey() == EKeys::Subtract)
1714             Вызывает ZoomHorizontally(-1.0f, static_cast<float>(MousePosition.X))
1715             Возвращает FReply::Handled()
1718 Возвращает SCompoundWidget::OnKeyDown(MyGeometry, InKeyEvent)
```

<a id="sym-976252"></a>

## UE::Insights::NetworkingProfiler::SPacketContentView::BindCommands

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SPacketContentView.cpp, строка 1723 · function

```
void UE::Insights::NetworkingProfiler::SPacketContentView::BindCommands()
```

AST · строки 1723–1725

```
1724 Пустое тело функции.
```

<a id="sym-976253"></a>

## UE::Insights::NetworkingProfiler::SPacketContentView::HorizontalScrollBar_OnUserScrolled

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SPacketContentView.cpp, строка 1729 · function

```
void UE::Insights::NetworkingProfiler::SPacketContentView::HorizontalScrollBar_OnUserScrolled(float ScrollOffset)
```

AST · строки 1729–1734

```
1731 Объявляет — FAxisViewportDouble& ViewportX = Viewport.GetHorizontalAxisViewport();
1732 Вызывает ViewportX.OnUserScrolled(HorizontalScrollBar, ScrollOffset)
1733 Записывает в bIsStateDirty значение true
```

<a id="sym-976254"></a>

## UE::Insights::NetworkingProfiler::SPacketContentView::UpdateHorizontalScrollBar

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SPacketContentView.cpp, строка 1738 · function

```
void UE::Insights::NetworkingProfiler::SPacketContentView::UpdateHorizontalScrollBar()
```

AST · строки 1738–1742

```
1740 Объявляет — FAxisViewportDouble& ViewportX = Viewport.GetHorizontalAxisViewport();
1741 Вызывает ViewportX.UpdateScrollBar(HorizontalScrollBar)
```

<a id="sym-976255"></a>

## UE::Insights::NetworkingProfiler::SPacketContentView::ZoomHorizontally

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SPacketContentView.cpp, строка 1746 · function

```
void UE::Insights::NetworkingProfiler::SPacketContentView::ZoomHorizontally(const float Delta,const float X)
```

AST · строки 1746–1752

```
1748 Объявляет — FAxisViewportDouble& ViewportX = Viewport.GetHorizontalAxisViewport();
1749 Вызывает ViewportX.RelativeZoomWithFixedOffset(Delta, X)
1750 Вызывает UpdateHorizontalScrollBar()
1751 Записывает в bIsStateDirty значение true
```

<a id="sym-976256"></a>

## UE::Insights::NetworkingProfiler::SPacketContentView::BringIntoView

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SPacketContentView.cpp, строка 1756 · function

```
void UE::Insights::NetworkingProfiler::SPacketContentView::BringIntoView(const float X1,const float X2)
```

AST · строки 1756–1783

```
1758 Объявляет — FAxisViewportDouble& ViewportX = Viewport.GetHorizontalAxisViewport();
1761 Объявляет — const float DX = ViewportX.GetSize() * 0.08f;
1763 Объявляет — float NewPos = ViewportX.GetPos();
1765 Объявляет — const float MinPos = X2 + DX - ViewportX.GetSize();
1766 Если (NewPos < MinPos)
1768   Записывает в NewPos значение MinPos
1771 Объявляет — const float MaxPos = X1 - DX;
1772 Если (NewPos > MaxPos)
1774   Записывает в NewPos значение MaxPos
1777 Если (NewPos != ViewportX.GetPos())
1779   Вызывает ViewportX.ScrollAtPos(NewPos)
1780   Вызывает UpdateHorizontalScrollBar()
1781   Записывает в bIsStateDirty значение true
```

<a id="sym-976257"></a>

## UE::Insights::NetworkingProfiler::SPacketContentView::BringEventIntoView

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SPacketContentView.cpp, строка 1787 · function

```
void UE::Insights::NetworkingProfiler::SPacketContentView::BringEventIntoView(const FNetworkPacketEventRef & EventRef)
```

AST · строки 1787–1796

```
1789 Если (EventRef.IsValid())
1791   Объявляет — const FAxisViewportDouble& ViewportX = Viewport.GetHorizontalAxisViewport();
1792   Объявляет — const float X1 = ViewportX.GetPosForValue(static_cast<double>(EventRef.Event.BitOffset));
1793   Объявляет — const float X2 = ViewportX.GetPosForValue(static_cast<double>(EventRef.Event.BitOffset + SelectedEvent.Event.BitSize));
1794   Вызывает BringIntoView(X1, X2)
```

<a id="sym-976258"></a>

## UE::Insights::NetworkingProfiler::SPacketContentView::AdjustForSplitContent

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SPacketContentView.cpp, строка 1800 · function

```
void UE::Insights::NetworkingProfiler::SPacketContentView::AdjustForSplitContent()
```

AST · строки 1800–1815

```
1802 Если (FilteredDrawState->Events.Num() > 0)
1804   Объявляет — FAxisViewportDouble& ViewportX = Viewport.GetHorizontalAxisViewport();
1805   Объявляет — const FNetworkPacketEvent& LastEvent = FilteredDrawState->Events.Last();
1806   Объявляет — const uint32 LastBit = LastEvent.BitOffset + LastEvent.BitSize;
1807   Если (LastBit > PacketBitSize)
1809     Записывает в PacketBitSize значение LastBit
1810     Вызывает ViewportX.SetMinMaxValueInterval(0.0, static_cast<double>(PacketBitSize))
1811     Вызывает ViewportX.CenterOnValueInterval(0.0, static_cast<double>(PacketBitSize))
1812     Вызывает UpdateHorizontalScrollBar()
```

<a id="sym-976259"></a>

## UE::Insights::NetworkingProfiler::FNetworkPacketEventRef::FNetworkPacketEventRef

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SPacketContentView.h, строка 41 · function

```
UE::Insights::NetworkingProfiler::FNetworkPacketEventRef::FNetworkPacketEventRef()
```

AST · строки 41–45

```
42 Инициализирует — : Event() , bIsValid(false)
44 Пустое тело функции.
```

<a id="sym-976260"></a>

## UE::Insights::NetworkingProfiler::FNetworkPacketEventRef::FNetworkPacketEventRef

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SPacketContentView.h, строка 47 · function

```
UE::Insights::NetworkingProfiler::FNetworkPacketEventRef::FNetworkPacketEventRef(const FNetworkPacketEvent & InEvent)
```

AST · строки 47–51

```
48 Инициализирует — : Event(InEvent) , bIsValid(true)
50 Пустое тело функции.
```

<a id="sym-976261"></a>

## UE::Insights::NetworkingProfiler::FNetworkPacketEventRef::FNetworkPacketEventRef

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SPacketContentView.h, строка 53 · function

```
UE::Insights::NetworkingProfiler::FNetworkPacketEventRef::FNetworkPacketEventRef(const FNetworkPacketEventRef & Other)
```

AST · строки 53–57

```
54 Инициализирует — : Event(Other.Event) , bIsValid(Other.bIsValid)
56 Пустое тело функции.
```

<a id="sym-976262"></a>

## UE::Insights::NetworkingProfiler::FNetworkPacketEventRef::operator =

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SPacketContentView.h, строка 59 · function

```
FNetworkPacketEventRef & UE::Insights::NetworkingProfiler::FNetworkPacketEventRef::operator =(const FNetworkPacketEventRef & Other)
```

Границы Ctags · строки 59–64

```
61 Записывает в Event значение Other.Event
62 Записывает в bIsValid значение Other.bIsValid
63 Возвращает *this
```

<a id="sym-976263"></a>

## UE::Insights::NetworkingProfiler::FNetworkPacketEventRef::Set

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SPacketContentView.h, строка 66 · function

```
void UE::Insights::NetworkingProfiler::FNetworkPacketEventRef::Set(const FNetworkPacketEvent & InEvent)
```

AST · строки 66–70

```
68 Записывает в Event значение InEvent
69 Записывает в bIsValid значение true
```

<a id="sym-976264"></a>

## UE::Insights::NetworkingProfiler::FNetworkPacketEventRef::Reset

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SPacketContentView.h, строка 72 · function

```
void UE::Insights::NetworkingProfiler::FNetworkPacketEventRef::Reset()
```

Выполняет присваивание bIsValid из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 72–75

```
74 Записывает в bIsValid значение false
```

<a id="sym-976265"></a>

## UE::Insights::NetworkingProfiler::FNetworkPacketEventRef::IsValid

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SPacketContentView.h, строка 77 · function

```
bool UE::Insights::NetworkingProfiler::FNetworkPacketEventRef::IsValid() const
```

AST · строки 77–80

```
79 Возвращает bIsValid
```

<a id="sym-976266"></a>

## UE::Insights::NetworkingProfiler::FNetworkPacketEventRef::Equals

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SPacketContentView.h, строка 82 · function

```
bool UE::Insights::NetworkingProfiler::FNetworkPacketEventRef::Equals(const FNetworkPacketEventRef & Other) const
```

AST · строки 82–85

```
84 Возвращает bIsValid == Other.bIsValid && Event.Equals(Other.Event)
```

<a id="sym-976267"></a>

## UE::Insights::NetworkingProfiler::FNetworkPacketEventRef::AreEquals

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SPacketContentView.h, строка 87 · function

```
bool UE::Insights::NetworkingProfiler::FNetworkPacketEventRef::AreEquals(const FNetworkPacketEventRef & A,const FNetworkPacketEventRef & B)
```

Возвращает результат A.Equals с аргументами B. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 87–90

```
89 Возвращает A.Equals(B)
```

<a id="sym-976268"></a>

## UE::Insights::NetworkingProfiler::SPacketContentView::FAggregationModeItem::FAggregationModeItem

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SPacketContentView.h, строка 103 · function

```
UE::Insights::NetworkingProfiler::SPacketContentView::FAggregationModeItem::FAggregationModeItem(const TraceServices::ENetProfilerAggregationMode & InMode)
```

AST · строки 103–105

```
104 Инициализирует — : Mode(InMode)
105 Пустое тело функции.
```

<a id="sym-976269"></a>

## UE::Insights::NetworkingProfiler::SPacketContentView::FAggregationModeItem::GetText

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SPacketContentView.h, строка 107 · prototype

```
FText UE::Insights::NetworkingProfiler::SPacketContentView::FAggregationModeItem::GetText() const
```

[Разбор связанной реализации](symbols-0977.md#sym-976199)

<a id="sym-976270"></a>

## UE::Insights::NetworkingProfiler::SPacketContentView::FAggregationModeItem::GetTooltipText

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SPacketContentView.h, строка 108 · prototype

```
FText UE::Insights::NetworkingProfiler::SPacketContentView::FAggregationModeItem::GetTooltipText() const
```

[Разбор связанной реализации](symbols-0977.md#sym-976200)

<a id="sym-976271"></a>

## UE::Insights::NetworkingProfiler::SPacketContentView::SPacketContentView

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SPacketContentView.h, строка 128 · prototype

```
UE::Insights::NetworkingProfiler::SPacketContentView::SPacketContentView()
```

[Разбор связанной реализации](symbols-0977.md#sym-976192)

Комментарий исходника

```
Default constructor.
```

<a id="sym-976272"></a>

## UE::Insights::NetworkingProfiler::SPacketContentView::~SPacketContentView

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SPacketContentView.h, строка 131 · prototype

```
UE::Insights::NetworkingProfiler::SPacketContentView::~SPacketContentView()
```

[Разбор связанной реализации](symbols-0977.md#sym-976193)

Комментарий исходника

```
Virtual destructor.
```

<a id="sym-976273"></a>

## UE::Insights::NetworkingProfiler::SPacketContentView::Reset

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SPacketContentView.h, строка 134 · prototype

```
void UE::Insights::NetworkingProfiler::SPacketContentView::Reset()
```

[Разбор связанной реализации](symbols-0977.md#sym-976194)

Комментарий исходника

```
Resets internal widget's data to the default one.
```

<a id="sym-976274"></a>

## UE::Insights::NetworkingProfiler::SPacketContentView::SLATE_BEGIN_ARGS

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SPacketContentView.h, строка 136 · function

```
UE::Insights::NetworkingProfiler::SPacketContentView::SLATE_BEGIN_ARGS(SPacketContentView)
```

AST · строки 136–136

```
136 Пустое тело функции.
```

<a id="sym-976275"></a>

## UE::Insights::NetworkingProfiler::SPacketContentView::SLATE_END_ARGS

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SPacketContentView.h, строка 137 · prototype

```
UE::Insights::NetworkingProfiler::SPacketContentView::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-976276"></a>

## UE::Insights::NetworkingProfiler::SPacketContentView::Tick

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SPacketContentView.h, строка 147 · prototype

```
void UE::Insights::NetworkingProfiler::SPacketContentView::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-0977.md#sym-976221)

Комментарий исходника

```
Ticks this widget. Override in derived classes, but always call the parent implementation.
@param  AllottedGeometry The space allotted for this widget
@param  InCurrentTime  Current absolute real time
@param  InDeltaTime  Real time passed since last tick
```

<a id="sym-976277"></a>

## UE::Insights::NetworkingProfiler::SPacketContentView::OnPaint

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SPacketContentView.h, строка 149 · prototype

```
int32 UE::Insights::NetworkingProfiler::SPacketContentView::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

[Разбор связанной реализации](symbols-0977.md#sym-976242)

<a id="sym-976278"></a>

## UE::Insights::NetworkingProfiler::SPacketContentView::OnMouseButtonDown

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SPacketContentView.h, строка 151 · prototype

```
FReply UE::Insights::NetworkingProfiler::SPacketContentView::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0977.md#sym-976243)

<a id="sym-976279"></a>

## UE::Insights::NetworkingProfiler::SPacketContentView::OnMouseButtonUp

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SPacketContentView.h, строка 152 · prototype

```
FReply UE::Insights::NetworkingProfiler::SPacketContentView::OnMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0977.md#sym-976244)

<a id="sym-976280"></a>

## UE::Insights::NetworkingProfiler::SPacketContentView::OnMouseMove

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SPacketContentView.h, строка 153 · prototype

```
FReply UE::Insights::NetworkingProfiler::SPacketContentView::OnMouseMove(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0977.md#sym-976245)

<a id="sym-976281"></a>

## UE::Insights::NetworkingProfiler::SPacketContentView::OnMouseEnter

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SPacketContentView.h, строка 154 · prototype

```
void UE::Insights::NetworkingProfiler::SPacketContentView::OnMouseEnter(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0977.md#sym-976246)

<a id="sym-976282"></a>

## UE::Insights::NetworkingProfiler::SPacketContentView::OnMouseLeave

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SPacketContentView.h, строка 155 · prototype

```
void UE::Insights::NetworkingProfiler::SPacketContentView::OnMouseLeave(const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0977.md#sym-976247)

<a id="sym-976283"></a>

## UE::Insights::NetworkingProfiler::SPacketContentView::OnMouseWheel

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SPacketContentView.h, строка 156 · prototype

```
FReply UE::Insights::NetworkingProfiler::SPacketContentView::OnMouseWheel(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0977.md#sym-976248)

<a id="sym-976284"></a>

## UE::Insights::NetworkingProfiler::SPacketContentView::OnMouseButtonDoubleClick

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SPacketContentView.h, строка 157 · prototype

```
FReply UE::Insights::NetworkingProfiler::SPacketContentView::OnMouseButtonDoubleClick(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0977.md#sym-976249)

<a id="sym-976285"></a>

## UE::Insights::NetworkingProfiler::SPacketContentView::OnCursorQuery

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SPacketContentView.h, строка 159 · prototype

```
FCursorReply UE::Insights::NetworkingProfiler::SPacketContentView::OnCursorQuery(const FGeometry & MyGeometry,const FPointerEvent & CursorEvent) const
```

[Разбор связанной реализации](symbols-0977.md#sym-976250)

<a id="sym-976286"></a>

## UE::Insights::NetworkingProfiler::SPacketContentView::SupportsKeyboardFocus

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SPacketContentView.h, строка 161 · function

```
bool UE::Insights::NetworkingProfiler::SPacketContentView::SupportsKeyboardFocus() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 161–161

```
161 Возвращает true
```

<a id="sym-976287"></a>

## UE::Insights::NetworkingProfiler::SPacketContentView::OnKeyDown

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SPacketContentView.h, строка 162 · prototype

```
FReply UE::Insights::NetworkingProfiler::SPacketContentView::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

[Разбор связанной реализации](symbols-0977.md#sym-976251)

<a id="sym-976288"></a>

## UE::Insights::NetworkingProfiler::SPacketContentView::ResetPacket

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SPacketContentView.h, строка 165 · prototype

```
void UE::Insights::NetworkingProfiler::SPacketContentView::ResetPacket()
```

[Разбор связанной реализации](symbols-0977.md#sym-976222)

<a id="sym-976289"></a>

## UE::Insights::NetworkingProfiler::SPacketContentView::SetPacket

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SPacketContentView.h, строка 166 · prototype

```
void UE::Insights::NetworkingProfiler::SPacketContentView::SetPacket(uint32 InGameInstanceIndex,uint32 InConnectionIndex,TraceServices::ENetProfilerConnectionMode InConnectionMode,uint32 InPacketIndex,int64 InPacketBitSize)
```

[Разбор связанной реализации](symbols-0977.md#sym-976223)

<a id="sym-976290"></a>

## UE::Insights::NetworkingProfiler::SPacketContentView::IsFilterByNetIdEnabled

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SPacketContentView.h, строка 168 · function

```
bool UE::Insights::NetworkingProfiler::SPacketContentView::IsFilterByNetIdEnabled() const
```

AST · строки 168–168

```
168 Возвращает bFilterByNetId
```

<a id="sym-976291"></a>

## UE::Insights::NetworkingProfiler::SPacketContentView::GetFilterNetId

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SPacketContentView.h, строка 169 · function

```
uint64 UE::Insights::NetworkingProfiler::SPacketContentView::GetFilterNetId() const
```

AST · строки 169–169

```
169 Возвращает FilterNetId
```

<a id="sym-976292"></a>

## UE::Insights::NetworkingProfiler::SPacketContentView::SetFilterNetId

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SPacketContentView.h, строка 170 · prototype

```
void UE::Insights::NetworkingProfiler::SPacketContentView::SetFilterNetId(const uint64 InNetId)
```

[Разбор связанной реализации](symbols-0977.md#sym-976224)

<a id="sym-976293"></a>

## UE::Insights::NetworkingProfiler::SPacketContentView::IsFilterByEventTypeEnabled

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SPacketContentView.h, строка 172 · function

```
bool UE::Insights::NetworkingProfiler::SPacketContentView::IsFilterByEventTypeEnabled() const
```

AST · строки 172–172

```
172 Возвращает bFilterByEventType
```

<a id="sym-976294"></a>

## UE::Insights::NetworkingProfiler::SPacketContentView::GetFilterEventTypeIndex

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SPacketContentView.h, строка 173 · function

```
uint32 UE::Insights::NetworkingProfiler::SPacketContentView::GetFilterEventTypeIndex() const
```

AST · строки 173–173

```
173 Возвращает FilterEventTypeIndex
```

<a id="sym-976295"></a>

## UE::Insights::NetworkingProfiler::SPacketContentView::GetFilterEventName

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SPacketContentView.h, строка 174 · function

```
const FText & UE::Insights::NetworkingProfiler::SPacketContentView::GetFilterEventName() const
```

Границы Ctags · строки 174–174

```
174 Возвращает FilterEventName
```

<a id="sym-976296"></a>

## UE::Insights::NetworkingProfiler::SPacketContentView::SetFilterEventType

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SPacketContentView.h, строка 175 · prototype

```
void UE::Insights::NetworkingProfiler::SPacketContentView::SetFilterEventType(const uint32 InEventTypeIndex,const FText & InEventName)
```

[Разбор связанной реализации](symbols-0977.md#sym-976225)

<a id="sym-976297"></a>

## UE::Insights::NetworkingProfiler::SPacketContentView::EnableFilterEventType

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SPacketContentView.h, строка 176 · prototype

```
void UE::Insights::NetworkingProfiler::SPacketContentView::EnableFilterEventType(const uint32 InEventTypeIndex)
```

[Разбор связанной реализации](symbols-0977.md#sym-976226)

<a id="sym-976298"></a>

## UE::Insights::NetworkingProfiler::SPacketContentView::DisableFilterEventType

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SPacketContentView.h, строка 177 · prototype

```
void UE::Insights::NetworkingProfiler::SPacketContentView::DisableFilterEventType()
```

[Разбор связанной реализации](symbols-0977.md#sym-976230)

<a id="sym-976299"></a>

## UE::Insights::NetworkingProfiler::SPacketContentView::GetSelectedFilterEventAggregationMode

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SPacketContentView.h, строка 179 · function

```
TraceServices::ENetProfilerAggregationMode UE::Insights::NetworkingProfiler::SPacketContentView::GetSelectedFilterEventAggregationMode() const
```

Выбирает возвращаемое выражение по условию SelectedAggregationMode. При истинном условии вычисляется SelectedAggregationMode->Mode, при ложном — TraceServices::ENetProfilerAggregationMode::Aggregate.

AST · строки 179–179

```
179 Возвращает SelectedAggregationMode ? SelectedAggregationMode->Mode : TraceServices::ENetProfilerAggregationMode::Aggregate
```

<a id="sym-976300"></a>

## UE::Insights::NetworkingProfiler::SPacketContentView::FindFirstEvent

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SPacketContentView.h, строка 181 · prototype

```
void UE::Insights::NetworkingProfiler::SPacketContentView::FindFirstEvent()
```

[Разбор связанной реализации](symbols-0977.md#sym-976207)

<a id="sym-976301"></a>

## UE::Insights::NetworkingProfiler::SPacketContentView::FindPreviousEvent

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SPacketContentView.h, строка 182 · prototype

```
void UE::Insights::NetworkingProfiler::SPacketContentView::FindPreviousEvent(EEventNavigationType NavigationType)
```

[Разбор связанной реализации](symbols-0977.md#sym-976208)

<a id="sym-976302"></a>

## UE::Insights::NetworkingProfiler::SPacketContentView::FindNextEvent

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SPacketContentView.h, строка 183 · prototype

```
void UE::Insights::NetworkingProfiler::SPacketContentView::FindNextEvent(EEventNavigationType NavigationType)
```

[Разбор связанной реализации](symbols-0977.md#sym-976209)

<a id="sym-976303"></a>

## UE::Insights::NetworkingProfiler::SPacketContentView::FindLastEvent

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SPacketContentView.h, строка 184 · prototype

```
void UE::Insights::NetworkingProfiler::SPacketContentView::FindLastEvent()
```

[Разбор связанной реализации](symbols-0977.md#sym-976210)

<a id="sym-976304"></a>

## UE::Insights::NetworkingProfiler::SPacketContentView::FindPreviousLevel

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SPacketContentView.h, строка 185 · prototype

```
void UE::Insights::NetworkingProfiler::SPacketContentView::FindPreviousLevel()
```

[Разбор связанной реализации](symbols-0977.md#sym-976211)

<a id="sym-976305"></a>

## UE::Insights::NetworkingProfiler::SPacketContentView::FindNextLevel

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SPacketContentView.h, строка 186 · prototype

```
void UE::Insights::NetworkingProfiler::SPacketContentView::FindNextLevel()
```

[Разбор связанной реализации](symbols-0977.md#sym-976212)

<a id="sym-976306"></a>

## UE::Insights::NetworkingProfiler::SPacketContentView::FindPreviousPacket

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SPacketContentView.h, строка 189 · prototype

```
void UE::Insights::NetworkingProfiler::SPacketContentView::FindPreviousPacket()
```

[Разбор связанной реализации](symbols-0977.md#sym-976203)

<a id="sym-976307"></a>

## UE::Insights::NetworkingProfiler::SPacketContentView::FindNextPacket

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SPacketContentView.h, строка 190 · prototype

```
void UE::Insights::NetworkingProfiler::SPacketContentView::FindNextPacket()
```

[Разбор связанной реализации](symbols-0977.md#sym-976204)

<a id="sym-976308"></a>

## UE::Insights::NetworkingProfiler::SPacketContentView::GetPacketText

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SPacketContentView.h, строка 192 · prototype

```
FText UE::Insights::NetworkingProfiler::SPacketContentView::GetPacketText() const
```

[Разбор связанной реализации](symbols-0977.md#sym-976205)

<a id="sym-976309"></a>

## UE::Insights::NetworkingProfiler::SPacketContentView::Packet_OnTextCommitted

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SPacketContentView.h, строка 193 · prototype

```
void UE::Insights::NetworkingProfiler::SPacketContentView::Packet_OnTextCommitted(const FText & InNewText,ETextCommit::Type InTextCommit)
```

[Разбор связанной реализации](symbols-0977.md#sym-976206)

<a id="sym-976310"></a>

## UE::Insights::NetworkingProfiler::SPacketContentView::FilterByNetId_IsChecked

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SPacketContentView.h, строка 195 · prototype

```
ECheckBoxState UE::Insights::NetworkingProfiler::SPacketContentView::FilterByNetId_IsChecked() const
```

[Разбор связанной реализации](symbols-0977.md#sym-976213)

<a id="sym-976311"></a>

## UE::Insights::NetworkingProfiler::SPacketContentView::FilterByNetId_OnCheckStateChanged

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SPacketContentView.h, строка 196 · prototype

```
void UE::Insights::NetworkingProfiler::SPacketContentView::FilterByNetId_OnCheckStateChanged(ECheckBoxState NewState)
```

[Разбор связанной реализации](symbols-0977.md#sym-976214)

<a id="sym-976312"></a>

## UE::Insights::NetworkingProfiler::SPacketContentView::GetFilterNetIdText

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SPacketContentView.h, строка 197 · prototype

```
FText UE::Insights::NetworkingProfiler::SPacketContentView::GetFilterNetIdText() const
```

[Разбор связанной реализации](symbols-0977.md#sym-976215)

<a id="sym-976313"></a>

## UE::Insights::NetworkingProfiler::SPacketContentView::FilterNetId_OnTextCommitted

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SPacketContentView.h, строка 198 · prototype

```
void UE::Insights::NetworkingProfiler::SPacketContentView::FilterNetId_OnTextCommitted(const FText & InNewText,ETextCommit::Type InTextCommit)
```

[Разбор связанной реализации](symbols-0977.md#sym-976216)

<a id="sym-976314"></a>

## UE::Insights::NetworkingProfiler::SPacketContentView::FilterByEventType_IsChecked

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SPacketContentView.h, строка 200 · prototype

```
ECheckBoxState UE::Insights::NetworkingProfiler::SPacketContentView::FilterByEventType_IsChecked() const
```

[Разбор связанной реализации](symbols-0977.md#sym-976217)

<a id="sym-976315"></a>

## UE::Insights::NetworkingProfiler::SPacketContentView::FilterByEventType_OnCheckStateChanged

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SPacketContentView.h, строка 201 · prototype

```
void UE::Insights::NetworkingProfiler::SPacketContentView::FilterByEventType_OnCheckStateChanged(ECheckBoxState NewState)
```

[Разбор связанной реализации](symbols-0977.md#sym-976218)

<a id="sym-976316"></a>

## UE::Insights::NetworkingProfiler::SPacketContentView::GetFilterEventTypeText

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SPacketContentView.h, строка 202 · function

```
FText UE::Insights::NetworkingProfiler::SPacketContentView::GetFilterEventTypeText() const
```

AST · строки 202–202

```
202 Возвращает FilterEventName
```

<a id="sym-976317"></a>

## UE::Insights::NetworkingProfiler::SPacketContentView::HighlightFilteredEvents_IsChecked

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SPacketContentView.h, строка 204 · prototype

```
ECheckBoxState UE::Insights::NetworkingProfiler::SPacketContentView::HighlightFilteredEvents_IsChecked() const
```

[Разбор связанной реализации](symbols-0977.md#sym-976219)

<a id="sym-976318"></a>

## UE::Insights::NetworkingProfiler::SPacketContentView::HighlightFilteredEvents_OnCheckStateChanged

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SPacketContentView.h, строка 205 · prototype

```
void UE::Insights::NetworkingProfiler::SPacketContentView::HighlightFilteredEvents_OnCheckStateChanged(ECheckBoxState NewState)
```

[Разбор связанной реализации](symbols-0977.md#sym-976220)

<a id="sym-976319"></a>

## UE::Insights::NetworkingProfiler::SPacketContentView::BindCommands

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SPacketContentView.h, строка 210 · prototype

```
void UE::Insights::NetworkingProfiler::SPacketContentView::BindCommands()
```

[Разбор связанной реализации](symbols-0977.md#sym-976252)

Комментарий исходника

```
Binds our UI commands to delegates.
```

<a id="sym-976320"></a>

## UE::Insights::NetworkingProfiler::SPacketContentView::HorizontalScrollBar_OnUserScrolled

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SPacketContentView.h, строка 218 · prototype

```
void UE::Insights::NetworkingProfiler::SPacketContentView::HorizontalScrollBar_OnUserScrolled(float ScrollOffset)
```

[Разбор связанной реализации](symbols-0977.md#sym-976253)

Комментарий исходника

```
Called when the user scrolls the horizontal scrollbar.
@param ScrollOffset Scroll offset as a fraction between 0 and 1.
```

<a id="sym-976321"></a>

## UE::Insights::NetworkingProfiler::SPacketContentView::UpdateHorizontalScrollBar

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SPacketContentView.h, строка 219 · prototype

```
void UE::Insights::NetworkingProfiler::SPacketContentView::UpdateHorizontalScrollBar()
```

[Разбор связанной реализации](symbols-0977.md#sym-976254)

<a id="sym-976322"></a>

## UE::Insights::NetworkingProfiler::SPacketContentView::ZoomHorizontally

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SPacketContentView.h, строка 221 · prototype

```
void UE::Insights::NetworkingProfiler::SPacketContentView::ZoomHorizontally(const float Delta,const float X)
```

[Разбор связанной реализации](symbols-0977.md#sym-976255)

<a id="sym-976323"></a>

## UE::Insights::NetworkingProfiler::SPacketContentView::BringIntoView

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SPacketContentView.h, строка 222 · prototype

```
void UE::Insights::NetworkingProfiler::SPacketContentView::BringIntoView(const float X1,const float X2)
```

[Разбор связанной реализации](symbols-0977.md#sym-976256)

<a id="sym-976324"></a>

## UE::Insights::NetworkingProfiler::SPacketContentView::BringEventIntoView

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SPacketContentView.h, строка 223 · prototype

```
void UE::Insights::NetworkingProfiler::SPacketContentView::BringEventIntoView(const FNetworkPacketEventRef & EventRef)
```

[Разбор связанной реализации](symbols-0977.md#sym-976257)

<a id="sym-976325"></a>

## UE::Insights::NetworkingProfiler::SPacketContentView::GetPacketSequence

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SPacketContentView.h, строка 227 · prototype

```
uint32 UE::Insights::NetworkingProfiler::SPacketContentView::GetPacketSequence(int32 PacketIndex) const
```

[Разбор связанной реализации](symbols-0977.md#sym-976228)

<a id="sym-976326"></a>

## UE::Insights::NetworkingProfiler::SPacketContentView::UpdateState

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SPacketContentView.h, строка 229 · prototype

```
void UE::Insights::NetworkingProfiler::SPacketContentView::UpdateState(float FontScale)
```

[Разбор связанной реализации](symbols-0977.md#sym-976231)

<a id="sym-976327"></a>

## UE::Insights::NetworkingProfiler::SPacketContentView::UpdateHoveredEvent

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SPacketContentView.h, строка 231 · prototype

```
void UE::Insights::NetworkingProfiler::SPacketContentView::UpdateHoveredEvent()
```

[Разбор связанной реализации](symbols-0977.md#sym-976235)

<a id="sym-976328"></a>

## UE::Insights::NetworkingProfiler::SPacketContentView::GetEventAtMousePosition

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SPacketContentView.h, строка 232 · prototype

```
FNetworkPacketEventRef UE::Insights::NetworkingProfiler::SPacketContentView::GetEventAtMousePosition(float X,float Y)
```

[Разбор связанной реализации](symbols-0977.md#sym-976241)

<a id="sym-976329"></a>

## UE::Insights::NetworkingProfiler::SPacketContentView::OnSelectedEventChanged

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SPacketContentView.h, строка 234 · prototype

```
void UE::Insights::NetworkingProfiler::SPacketContentView::OnSelectedEventChanged()
```

[Разбор связанной реализации](symbols-0977.md#sym-976239)

<a id="sym-976330"></a>

## UE::Insights::NetworkingProfiler::SPacketContentView::SelectHoveredEvent

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SPacketContentView.h, строка 235 · prototype

```
void UE::Insights::NetworkingProfiler::SPacketContentView::SelectHoveredEvent()
```

[Разбор связанной реализации](symbols-0977.md#sym-976240)

<a id="sym-976331"></a>

## UE::Insights::NetworkingProfiler::SPacketContentView::AdjustForSplitContent

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SPacketContentView.h, строка 237 · prototype

```
void UE::Insights::NetworkingProfiler::SPacketContentView::AdjustForSplitContent()
```

[Разбор связанной реализации](symbols-0977.md#sym-976258)

<a id="sym-976332"></a>

## UE::Insights::NetworkingProfiler::SPacketContentView::CreateAggregationModeComboBox

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SPacketContentView.h, строка 239 · prototype

```
TSharedRef<SWidget> UE::Insights::NetworkingProfiler::SPacketContentView::CreateAggregationModeComboBox()
```

Реализация для этой записи пока не установлена.

<a id="sym-976333"></a>

## UE::Insights::NetworkingProfiler::SPacketContentView::AggregationMode_OnGenerateWidget

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SPacketContentView.h, строка 240 · prototype

```
TSharedRef<SWidget> UE::Insights::NetworkingProfiler::SPacketContentView::AggregationMode_OnGenerateWidget(TSharedPtr<FAggregationModeItem> InAggregationMode) const
```

Реализация для этой записи пока не установлена.

<a id="sym-976334"></a>

## UE::Insights::NetworkingProfiler::SPacketContentView::AggregationMode_OnSelectionChanged

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SPacketContentView.h, строка 241 · prototype

```
void UE::Insights::NetworkingProfiler::SPacketContentView::AggregationMode_OnSelectionChanged(TSharedPtr<FAggregationModeItem> NewAggregationMode,ESelectInfo::Type SelectInfo)
```

Реализация для этой записи пока не установлена.

<a id="sym-976335"></a>

## UE::Insights::NetworkingProfiler::SPacketContentView::AggregationMode_GetSelectedText

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SPacketContentView.h, строка 242 · prototype

```
FText UE::Insights::NetworkingProfiler::SPacketContentView::AggregationMode_GetSelectedText() const
```

[Разбор связанной реализации](symbols-0977.md#sym-976197)

<a id="sym-976336"></a>

## UE::Insights::NetworkingProfiler::SPacketContentView::AggregationMode_GetSelectedTooltipText

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SPacketContentView.h, строка 243 · prototype

```
FText UE::Insights::NetworkingProfiler::SPacketContentView::AggregationMode_GetSelectedTooltipText() const
```

[Разбор связанной реализации](symbols-0977.md#sym-976198)

<a id="sym-976337"></a>

## UE::Insights::NetworkingProfiler::SPacketView::SPacketView

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SPacketView.cpp, строка 41 · function

```
UE::Insights::NetworkingProfiler::SPacketView::SPacketView()
```

AST · строки 41–46

```
42 Инициализирует — : ProfilerWindowWeakPtr() , PacketSeries(MakeShared<FNetworkPacketSeries>())
45 Вызывает Reset()
```

<a id="sym-976338"></a>

## UE::Insights::NetworkingProfiler::SPacketView::~SPacketView

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SPacketView.cpp, строка 50 · function

```
UE::Insights::NetworkingProfiler::SPacketView::~SPacketView()
```

AST · строки 50–52

```
51 Пустое тело функции.
```

<a id="sym-976339"></a>

## UE::Insights::NetworkingProfiler::SPacketView::Reset

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SPacketView.cpp, строка 56 · function

```
void UE::Insights::NetworkingProfiler::SPacketView::Reset()
```

AST · строки 56–122

```
60 Записывает в GameInstanceIndex значение 0
61 Записывает в ConnectionIndex значение 0
62 Записывает в ConnectionMode значение TraceServices::ENetProfilerConnectionMode::Outgoing
64 Вызывает Viewport.Reset()
65 Объявляет — FAxisViewportInt32& ViewportX = Viewport.GetHorizontalAxisViewport();
66 Вызывает ViewportX.SetScaleLimits(0.0001f, 16.0f)
67 Вызывает ViewportX.SetScale(5.0f)
68 Объявляет — FAxisViewportDouble& ViewportY = Viewport.GetVerticalAxisViewport();
69 Вызывает ViewportY.SetScaleLimits(0.0001, 50.0)
70 Вызывает ViewportY.SetScale(0.02)
71 Записывает в bIsViewportDirty значение true
73 Вызывает PacketSeries->Reset()
75 Записывает в bIsStateDirty значение true
77 Записывает в bIsAutoZoomEnabled значение true
78 Записывает в AutoZoomViewportPos значение ViewportX.GetPos()
79 Записывает в AutoZoomViewportScale значение ViewportX.GetScale()
80 Записывает в AutoZoomViewportSize значение 0.0f
82 Записывает в AnalysisSyncNextTimestamp значение 0
83 Записывает в ConnectionChangeCount значение 0
85 Записывает в MousePosition значение FVector2D::ZeroVector
87 Записывает в MousePositionOnButtonDown значение FVector2D::ZeroVector
88 Записывает в ViewportPosXOnButtonDown значение 0.0f
90 Записывает в MousePositionOnButtonUp значение FVector2D::ZeroVector
92 Записывает в bIsLMB_Pressed значение false
93 Записывает в bIsRMB_Pressed значение false
95 Записывает в bIsScrolling значение false
97 Записывает в SelectionStartPacketIndex значение 0
98 Записывает в SelectionEndPacketIndex значение 0
99 Записывает в LastSelectedPacketIndex значение 0
100 Записывает в SelectedTimeSpan значение 0.0
102 Вызывает SelectedSample.Reset()
103 Вызывает HoveredSample.Reset()
104 Записывает в TooltipDesiredOpacity значение 0.9f
105 Записывает в TooltipOpacity значение 0.0f
109 Записывает в CursorType значение ECursorType::Default
111 Записывает в NumUpdatedPackets значение 0
112 Вызывает UpdateDurationHistory.Reset()
113 Вызывает DrawDurationHistory.Reset()
114 Вызывает OnPaintDurationHistory.Reset()
115 Записывает в LastOnPaintTime значение FPlatformTime::Cycles64()
117 Объявляет — TSharedPtr<SNetworkingProfilerWindow> ProfilerWindow = ProfilerWindowWeakPtr.Pin();
118 Если (ProfilerWindow.IsValid())
120   Вызывает SetConnection(ProfilerWindow->GetSelectedGameInstanceIndex(), ProfilerWindow->GetSelectedConnectionIndex(), ProfilerWindow->GetSelectedConnectionMode())
```

<a id="sym-976340"></a>

## UE::Insights::NetworkingProfiler::SPacketView::SetConnection

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SPacketView.cpp, строка 126 · function

```
void UE::Insights::NetworkingProfiler::SPacketView::SetConnection(uint32 InGameInstanceIndex,uint32 InConnectionIndex,TraceServices::ENetProfilerConnectionMode InConnectionMode)
```

AST · строки 126–141

```
128 Записывает в GameInstanceIndex значение InGameInstanceIndex
129 Записывает в ConnectionIndex значение InConnectionIndex
130 Записывает в ConnectionMode значение InConnectionMode
132 Вызывает HoveredSample.Reset()
134 Вызывает SelectedSample.Reset()
135 Записывает в SelectionStartPacketIndex значение 0
136 Записывает в SelectionEndPacketIndex значение 0
137 Записывает в LastSelectedPacketIndex значение 0
138 Вызывает OnSelectionChanged()
140 Записывает в bIsStateDirty значение true
```

<a id="sym-976341"></a>

## UE::Insights::NetworkingProfiler::SPacketView::Construct

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SPacketView.cpp, строка 145 · function

```
void UE::Insights::NetworkingProfiler::SPacketView::Construct(const FArguments & InArgs,TSharedRef<SNetworkingProfilerWindow> InProfilerWindow)
```

AST · строки 145–173

```
147 Записывает в ProfilerWindowWeakPtr значение InProfilerWindow
149 Операция — ChildSlot [ SNew(SOverlay) .Visibility(EVisibility::SelfHitTestInvisible) + SOverlay::Slot() .VAlign(VAlign_Top) .Padding(FMargin(0, 0, 0, 0)) [ SAssignNew(HorizontalScrollBar, SScrollBar) .Orientation(Orient_Horizontal) .AlwaysShowScrollbar(false) .Visibility(EVisibility::Visible) .Thickness(FVector2D(5.0f, 5.0f)) .RenderOpacity(0.75) .OnUserScrolled(this, &SPacketView::HorizontalScrollBar_OnUserScrolled) ] ]
168 Вызывает UpdateHorizontalScrollBar()
170 Вызывает BindCommands()
172 Вызывает Reset()
```

<a id="sym-976342"></a>

## UE::Insights::NetworkingProfiler::SPacketView::Tick

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SPacketView.cpp, строка 177 · function

```
void UE::Insights::NetworkingProfiler::SPacketView::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 177–249

```
179 Если (ThisGeometry != AllottedGeometry || bIsViewportDirty)
181   Записывает в bIsViewportDirty значение false
182   Объявляет — const float ViewWidth = static_cast<float>(AllottedGeometry.GetLocalSize().X);
183   Объявляет — const float ViewHeight = static_cast<float>(AllottedGeometry.GetLocalSize().Y);
184   Вызывает Viewport.SetSize(ViewWidth, ViewHeight)
185   Записывает в bIsStateDirty значение true
188 Записывает в ThisGeometry значение AllottedGeometry
190 Объявляет — FAxisViewportInt32& ViewportX = Viewport.GetHorizontalAxisViewport();
192 Если (!bIsScrolling)
195   Если (ViewportX.UpdatePosWithinLimits())
197     Записывает в bIsStateDirty значение true
202 Если (AutoZoomViewportPos != ViewportX.GetPos() || AutoZoomViewportScale != ViewportX.GetScale())
205   Записывает в bIsAutoZoomEnabled значение false
209 Объявляет — bool bAutoZoom = bIsAutoZoomEnabled && AutoZoomViewportSize != ViewportX.GetSize();
211 Объявляет — const uint64 Time = FPlatformTime::Cycles64();
212 Если (Time > AnalysisSyncNextTimestamp)
214   Объявляет — const uint64 WaitTime = static_cast<uint64>(0.1 / FPlatformTime::GetSecondsPerCycle64());
215   Записывает в AnalysisSyncNextTimestamp значение Time + WaitTime
217   Объявляет — TSharedPtr<const TraceServices::IAnalysisSession> Session = FInsightsManager::Get()->GetSession();
218   Если (Session.IsValid())
220     Объявляет — TraceServices::FAnalysisSessionReadScope SessionReadScope(*Session.Get());
221     Объявляет — const TraceServices::INetProfilerProvider* NetProfilerProvider = TraceServices::ReadNetProfilerProvider(*Session.Get());
222     Если (NetProfilerProvider)
224       Объявляет — const uint32 NewConnectionChangeCount = NetProfilerProvider->GetConnectionChangeCount();
225       Если (NewConnectionChangeCount != ConnectionChangeCount)
227         Записывает в ConnectionChangeCount значение NewConnectionChangeCount
228         Записывает в bIsStateDirty значение true
230         Если (bIsAutoZoomEnabled)
232           Записывает в bAutoZoom значение true
239 Если (bAutoZoom)
241   Вызывает AutoZoom()
244 Если (bIsStateDirty)
246   Записывает в bIsStateDirty значение false
247   Вызывает UpdateState()
```

<a id="sym-976343"></a>

## UE::Insights::NetworkingProfiler::SPacketView::IsConnectionValid

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SPacketView.cpp, строка 253 · function

```
bool UE::Insights::NetworkingProfiler::SPacketView::IsConnectionValid(const TraceServices::INetProfilerProvider & NetProfilerProvider,const uint32 InGameInstanceIndex,const uint32 InConnectionIndex,const TraceServices::ENetProfilerConnectionMode InConnectionMode)
```

AST · строки 253–276

```
257 Объявляет — const uint32 GameInstanceCount = NetProfilerProvider.GetGameInstanceCount();
258 Если (InGameInstanceIndex >= GameInstanceCount)
260   Возвращает false
263 Объявляет — bool bIsValidConnection = false;
264 Вызывает NetProfilerProvider.ReadConnections(InGameInstanceIndex, [InConnectionIndex, InConnectionMode, &bIsValidConnection](const TraceServices::FNetProfilerConnection& Connection) { if (InConnectionIndex == Connection.ConnectionIndex) { if ((InConnectionMode == TraceServices::ENetProfilerConnectionMode::Outgoing && Connection.bHasOutgoingData) || (InConnectionMode == TraceServices::ENetProfilerConnectionMode::Incoming && Connection.bHasIncomingData)) { bIsValidConnection = true; } } })
275 Возвращает bIsValidConnection
```

<a id="sym-976344"></a>

## UE::Insights::NetworkingProfiler::SPacketView::IsConnectionValid::__anon623175da0102

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SPacketView.cpp, строка 265 · function

```
UE::Insights::NetworkingProfiler::SPacketView::IsConnectionValid::__anon623175da0102(const TraceServices::FNetProfilerConnection& Connection)
```

Лямбда AST · строки 265–274

```
264 Захват лямбды — [InConnectionIndex, InConnectionMode, &bIsValidConnection]
266 Если (InConnectionIndex == Connection.ConnectionIndex)
268   Если ((InConnectionMode == TraceServices::ENetProfilerConnectionMode::Outgoing && Connection.bHasOutgoingData) || (InConnectionMode == TraceServices::ENetProfilerConnectionMode::Incoming && Connection.bHasIncomingData))
271     Записывает в bIsValidConnection значение true
```

<a id="sym-976345"></a>

## UE::Insights::NetworkingProfiler::SPacketView::UpdateState

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SPacketView.cpp, строка 280 · function

```
void UE::Insights::NetworkingProfiler::SPacketView::UpdateState()
```

AST · строки 280–505

```
282 Объявляет — FStopwatch Stopwatch;
283 Вызывает Stopwatch.Start()
287 Операция — struct FPacketFilter { bool bByNetId = false; uint64 NetId = 0; bool bByEventType = false; uint32 EventTypeIndex = 0; TraceServices::ENetProfilerAggregationMode AggregationMode = TraceServices::ENetProfilerAggregationMode::None; }
296 Объявляет — FPacketFilter Filter;
298 Объявляет — TSharedPtr<SNetworkingProfilerWindow> ProfilerWindow = ProfilerWindowWeakPtr.Pin();
299 Если (ProfilerWindow)
301   Объявляет — TSharedPtr<SPacketContentView> PacketContentView = ProfilerWindow->GetPacketContentView();
302   Если (PacketContentView)
304     Записывает в Filter.bByNetId значение PacketContentView->IsFilterByNetIdEnabled()
305     Записывает в Filter.NetId значение PacketContentView->GetFilterNetId()
307     Записывает в Filter.bByEventType значение PacketContentView->IsFilterByEventTypeEnabled()
308     Записывает в Filter.EventTypeIndex значение PacketContentView->GetFilterEventTypeIndex()
309     Записывает в Filter.AggregationMode значение PacketContentView->GetSelectedFilterEventAggregationMode()
315 Объявляет — FAxisViewportInt32& ViewportX = Viewport.GetHorizontalAxisViewport();
317 Объявляет — const int32 PreviousMaxValue = ViewportX.GetMaxValue();
318 Вызывает ViewportX.SetMinMaxInterval(0, 0)
321 Записывает в PacketSeries->NumAggregatedPackets значение 0
322 Записывает в NumUpdatedPackets значение 0
324 Объявляет — FNetworkPacketSeriesBuilder Builder(*PacketSeries, Viewport);
326 Объявляет — TSharedPtr<const TraceServices::IAnalysisSession> Session = FInsightsManager::Get()->GetSession();
327 Если (Session.IsValid())
329   Объявляет — TraceServices::FAnalysisSessionReadScope SessionReadScope(*Session.Get());
330   Объявляет — const TraceServices::INetProfilerProvider* NetProfilerProvider = TraceServices::ReadNetProfilerProvider(*Session.Get());
331   Если (NetProfilerProvider && IsConnectionValid(*NetProfilerProvider, GameInstanceIndex, ConnectionIndex, ConnectionMode))
333     Объявляет — const uint32 NumPackets = NetProfilerProvider->GetPacketCount(ConnectionIndex, ConnectionMode);
335     Вызывает ViewportX.SetMinMaxInterval(0, NumPackets)
337     Если (NumPackets > 0)
339       Объявляет — const int32 MinIndex = ViewportX.GetValueAtOffset(0.0f);
340       Объявляет — const int32 MaxIndex = ViewportX.GetValueAtOffset(ViewportX.GetSize());
342       Объявляет — const uint32 PacketStartIndex = static_cast<uint32>(FMath::Max(0, MinIndex));
343       Объявляет — const uint32 PacketEndIndex = FMath::Min(NumPackets - 1, static_cast<uint32>(FMath::Max(0, MaxIndex)));
345       Если (PacketStartIndex <= PacketEndIndex)
347         Объявляет — int32 PacketIndex = PacketStartIndex;
348         Объявляет — int32 FilterMatchEventTypeIndex = -1;
349         Вызывает NetProfilerProvider->EnumeratePackets(ConnectionIndex, ConnectionMode, PacketStartIndex, PacketEndIndex, [this, &Builder, &PacketIndex, &Filter, NetProfilerProvider, &FilterMatchEventTypeIndex](const TraceServices::FNetProfilerPacket& Packet) { FNetworkPacketAggregatedSample* SamplePtr = Builder.AddPacket(PacketIndex++, Packet); if (SamplePtr) { if (SamplePtr->NumPackets == 1) { SamplePtr->bAtLeastOnePacketMatchesFilter = !Filter.bByNetId && !Filter.bByEventType; } if ((!SamplePtr->bAtLeastOnePacketMatchesFilter || Filter.AggregationMode != TraceServices::ENetProfilerAggregationMode::None) && (Filter.bByNetId || Filter.bByEventType)) { bool bFilterMatch = false; bool bOldEventMatchesFilter = false; uint32 FilterMatchAggregatedEventSizeInBits = 0U; uint32 FilterMatchMaxEventSizeBits = 0U; // Filter all events in packet, including split data const uint32 StartPos = 0; const uint32 EndPos = ~0U; uint32 EndNetIdMatchPos = ~0U; uint32 EndEventTypeMatchPos = ~0U; uint32 LastMatchingLevel = ~0U; NetProfilerProvider->EnumeratePacketContentEventsByPosition(ConnectionIndex, ConnectionMode, PacketIndex - 1, StartPos, EndPos, [this, &LastMatchingLevel, &bFilterMatch, &bOldEventMatchesFilter, &Filter, NetProfilerProvider, &FilterMatchAggregatedEventSizeInBits,&FilterMatchMaxEventSizeBits, &FilterMatchEventTypeIndex, &EndNetIdMatchPos, &EndEventTypeMatchPos](const TraceServices::FNetProfilerContentEvent& Event) { if (!bFilterMatch || (Filter.AggregationMode != TraceServices::ENetProfilerAggregationMode::None)) { // Include events and sub-events matching event type if (Filter.bByEventType) { if (Event.EndPos > EndEventTypeMatchPos) { EndEventTypeMatchPos = ~0U; } if (EndEventTypeMatchPos == ~0U && Filter.EventTypeIndex == Event.EventTypeIndex) { EndEventTypeMatchPos = Event.EndPos; } } // Include events and sub-events matching net id if (Filter.bByNetId) { uint64 NetId = uint64(-1); if (Event.ObjectInstanceIndex != 0) { NetProfilerProvider->ReadObject(GameInstanceIndex, Event.ObjectInstanceIndex, [&NetId](const TraceServices::FNetProfilerObjectInstance& ObjectInstance) { NetId = ObjectInstance.NetObjectId; }); } if (Event.EndPos > EndNetIdMatchPos) { EndNetIdMatchPos = ~0U; } if (EndNetIdMatchPos == ~0U && (Event.ObjectInstanceIndex != 0 && Filter.NetId == NetId)) { EndNetIdMatchPos = Event.EndPos; } } // Check if all conditions are fulfilled but only aggregate stats for top-level event. const bool bEventMatchesFilter = (!Filter.bByNetId || EndNetIdMatchPos != ~0U) && (!Filter.bByEventType || EndEventTypeMatchPos != ~0U); if (bEventMatchesFilter && (!bOldEventMatchesFilter || LastMatchingLevel == Event.Level)) { const uint32 EventSize = static_cast<uint32>(Event.EndPos - Event.StartPos); FilterMatchAggregatedEventSizeInBits += EventSize; FilterMatchMaxEventSizeBits = FMath::Max(FilterMatchMaxEventSizeBits, EventSize); LastMatchingLevel = Event.Level; if (!bFilterMatch) { FilterMatchEventTypeIndex = Event.NameIndex; bFilterMatch = true; } } bOldEventMatchesFilter = bEventMatchesFilter; } }); if (bFilterMatch) { if (Filter.AggregationMode == TraceServices::ENetProfilerAggregationMode::Aggregate) { SamplePtr->FilterMatchHighlightSizeInBits = FMath::Max(SamplePtr->FilterMatchHighlightSizeInBits, FilterMatchAggregatedEventSizeInBits); } else if (Filter.AggregationMode == TraceServices::ENetProfilerAggregationMode::InstanceMax) { SamplePtr->FilterMatchHighlightSizeInBits = FMath::Max(SamplePtr->FilterMatchHighlightSizeInBits, FilterMatchMaxEventSizeBits); } SamplePtr->bAtLeastOnePacketMatchesFilter = true; } } } })
450         Вызывает Builder.SetHighlightEventTypeIndex(FilterMatchEventTypeIndex)
457 Ветка препроцессора — #if 0
459   Объявляет — constexpr int32 NumPackets = 100000;
461   Вызывает ViewportX.SetMinMaxInterval(0, NumPackets)
463   Объявляет — const int32 StartIndex = FMath::Max(0, ViewportX.GetValueAtOffset(0.0f));
464   Объявляет — const int32 EndIndex = FMath::Min(NumPackets, ViewportX.GetValueAtOffset(ViewportX.GetSize()));
466   Цикл — for (int32 PacketIndex = StartIndex; PacketIndex < EndIndex; ++PacketIndex)
468     Объявляет — FRandomStream RandomStream((PacketIndex * PacketIndex * PacketIndex) ^ 0x2c2c57ed);
469     Объявляет — const uint32 Size = static_cast<uint32>(RandomStream.RandRange(0, 2000));
471     Объявляет — TraceServices::ENetProfilerDeliveryStatus Status = TraceServices::ENetProfilerDeliveryStatus::Unknown;
472     Объявляет — const float Fraction = RandomStream.GetFraction();
473     Если (Fraction < 0.01)
475       Записывает в Status значение TraceServices::ENetProfilerDeliveryStatus::Dropped
477     Иначе
477       Если (Fraction < 0.05)
479         Записывает в Status значение TraceServices::ENetProfilerDeliveryStatus::Delivered
482     Объявляет — const double Timestamp = ((double)PacketIndex * 100.0) / (double)NumPackets + RandomStream.GetFraction() * 0.1;
484     Объявляет — TraceServices::FNetProfilerPacket Packet;
485     Записывает в Packet.TimeStamp значение static_cast<TraceServices::FNetProfilerTimeStamp>(Timestamp)
486     Записывает в Packet.SequenceNumber значение PacketIndex
487     Записывает в Packet.ContentSizeInBits значение Size
488     Записывает в Packet.TotalPacketSizeInBytes значение (Size + 7) / 8
489     Записывает в Packet.DeliveryStatus значение Status
490     Вызывает Builder.AddPacket(PacketIndex, Packet)
495 Обновляет NumUpdatedPackets операцией += с Builder.GetNumAddedPackets()
497 Если (bIsAutoZoomEnabled && ViewportX.GetMaxValue() != PreviousMaxValue)
500   Записывает в AutoZoomViewportSize значение 0.0f
503 Вызывает Stopwatch.Stop()
504 Вызывает UpdateDurationHistory.AddValue(Stopwatch.AccumulatedTime)
```

<a id="sym-976346"></a>

## UE::Insights::NetworkingProfiler::SPacketView::UpdateState::__anon623175da0202

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SPacketView.cpp, строка 350 · function

```
UE::Insights::NetworkingProfiler::SPacketView::UpdateState::__anon623175da0202(const TraceServices::FNetProfilerPacket& Packet)
```

Лямбда AST · строки 350–448

```
349 Захват лямбды — [this, &Builder, &PacketIndex, &Filter, NetProfilerProvider, &FilterMatchEventTypeIndex]
351 Объявляет — FNetworkPacketAggregatedSample* SamplePtr = Builder.AddPacket(PacketIndex++, Packet);
353 Если (SamplePtr)
355   Если (SamplePtr->NumPackets == 1)
357     Записывает в SamplePtr->bAtLeastOnePacketMatchesFilter значение !Filter.bByNetId && !Filter.bByEventType
360   Если ((!SamplePtr->bAtLeastOnePacketMatchesFilter || Filter.AggregationMode != TraceServices::ENetProfilerAggregationMode::None) && (Filter.bByNetId || Filter.bByEventType))
362     Объявляет — bool bFilterMatch = false;
363     Объявляет — bool bOldEventMatchesFilter = false;
364     Объявляет — uint32 FilterMatchAggregatedEventSizeInBits = 0U;
365     Объявляет — uint32 FilterMatchMaxEventSizeBits = 0U;
368     Объявляет — const uint32 StartPos = 0;
369     Объявляет — const uint32 EndPos = ~0U;
370     Объявляет — uint32 EndNetIdMatchPos = ~0U;
371     Объявляет — uint32 EndEventTypeMatchPos = ~0U;
372     Объявляет — uint32 LastMatchingLevel = ~0U;
374     Вызывает NetProfilerProvider->EnumeratePacketContentEventsByPosition(ConnectionIndex, ConnectionMode, PacketIndex - 1, StartPos, EndPos, [this, &LastMatchingLevel, &bFilterMatch, &bOldEventMatchesFilter, &Filter, NetProfilerProvider, &FilterMatchAggregatedEventSizeInBits,&FilterMatchMaxEventSizeBits, &FilterMatchEventTypeIndex, &EndNetIdMatchPos, &EndEventTypeMatchPos](const TraceServices::FNetProfilerContentEvent& Event) { if (!bFilterMatch || (Filter.AggregationMode != TraceServices::ENetProfilerAggregationMode::None)) { // Include events and sub-events matching event type if (Filter.bByEventType) { if (Event.EndPos > EndEventTypeMatchPos) { EndEventTypeMatchPos = ~0U; } if (EndEventTypeMatchPos == ~0U && Filter.EventTypeIndex == Event.EventTypeIndex) { EndEventTypeMatchPos = Event.EndPos; } } // Include events and sub-events matching net id if (Filter.bByNetId) { uint64 NetId = uint64(-1); if (Event.ObjectInstanceIndex != 0) { NetProfilerProvider->ReadObject(GameInstanceIndex, Event.ObjectInstanceIndex, [&NetId](const TraceServices::FNetProfilerObjectInstance& ObjectInstance) { NetId = ObjectInstance.NetObjectId; }); } if (Event.EndPos > EndNetIdMatchPos) { EndNetIdMatchPos = ~0U; } if (EndNetIdMatchPos == ~0U && (Event.ObjectInstanceIndex != 0 && Filter.NetId == NetId)) { EndNetIdMatchPos = Event.EndPos; } } // Check if all conditions are fulfilled but only aggregate stats for top-level event. const bool bEventMatchesFilter = (!Filter.bByNetId || EndNetIdMatchPos != ~0U) && (!Filter.bByEventType || EndEventTypeMatchPos != ~0U); if (bEventMatchesFilter && (!bOldEventMatchesFilter || LastMatchingLevel == Event.Level)) { const uint32 EventSize = static_cast<uint32>(Event.EndPos - Event.StartPos); FilterMatchAggregatedEventSizeInBits += EventSize; FilterMatchMaxEventSizeBits = FMath::Max(FilterMatchMaxEventSizeBits, EventSize); LastMatchingLevel = Event.Level; if (!bFilterMatch) { FilterMatchEventTypeIndex = Event.NameIndex; bFilterMatch = true; } } bOldEventMatchesFilter = bEventMatchesFilter; } })
433     Если (bFilterMatch)
435       Если (Filter.AggregationMode == TraceServices::ENetProfilerAggregationMode::Aggregate)
437         Записывает в SamplePtr->FilterMatchHighlightSizeInBits значение FMath::Max(SamplePtr->FilterMatchHighlightSizeInBits, FilterMatchAggregatedEventSizeInBits)
439       Иначе
439         Если (Filter.AggregationMode == TraceServices::ENetProfilerAggregationMode::InstanceMax)
441           Записывает в SamplePtr->FilterMatchHighlightSizeInBits значение FMath::Max(SamplePtr->FilterMatchHighlightSizeInBits, FilterMatchMaxEventSizeBits)
444       Записывает в SamplePtr->bAtLeastOnePacketMatchesFilter значение true
```

<a id="sym-976347"></a>

## UE::Insights::NetworkingProfiler::SPacketView::UpdateState::__anon623175da0202::__anon623175da0302

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SPacketView.cpp, строка 375 · function

```
UE::Insights::NetworkingProfiler::SPacketView::UpdateState::__anon623175da0202::__anon623175da0302(const TraceServices::FNetProfilerContentEvent& Event)
```

Лямбда AST · строки 375–431

```
374 Захват лямбды — [this, &LastMatchingLevel, &bFilterMatch, &bOldEventMatchesFilter, &Filter, NetProfilerProvider, &FilterMatchAggregatedEventSizeInBits,&FilterMatchMaxEventSizeBits, &FilterMatchEventTypeIndex, &EndNetIdMatchPos, &EndEventTypeMatchPos]
376 Если (!bFilterMatch || (Filter.AggregationMode != TraceServices::ENetProfilerAggregationMode::None))
379   Если (Filter.bByEventType)
381     Если (Event.EndPos > EndEventTypeMatchPos)
383       Записывает в EndEventTypeMatchPos значение ~0U
385     Если (EndEventTypeMatchPos == ~0U && Filter.EventTypeIndex == Event.EventTypeIndex)
387       Записывает в EndEventTypeMatchPos значение Event.EndPos
392   Если (Filter.bByNetId)
394     Объявляет — uint64 NetId = uint64(-1);
395     Если (Event.ObjectInstanceIndex != 0)
397       Вызывает NetProfilerProvider->ReadObject(GameInstanceIndex, Event.ObjectInstanceIndex, [&NetId](const TraceServices::FNetProfilerObjectInstance& ObjectInstance) { NetId = ObjectInstance.NetObjectId; })
403     Если (Event.EndPos > EndNetIdMatchPos)
405       Записывает в EndNetIdMatchPos значение ~0U
407     Если (EndNetIdMatchPos == ~0U && (Event.ObjectInstanceIndex != 0 && Filter.NetId == NetId))
409       Записывает в EndNetIdMatchPos значение Event.EndPos
414   Объявляет — const bool bEventMatchesFilter = (!Filter.bByNetId || EndNetIdMatchPos != ~0U) && (!Filter.bByEventType || EndEventTypeMatchPos != ~0U);
415   Если (bEventMatchesFilter && (!bOldEventMatchesFilter || LastMatchingLevel == Event.Level))
417     Объявляет — const uint32 EventSize = static_cast<uint32>(Event.EndPos - Event.StartPos);
418     Обновляет FilterMatchAggregatedEventSizeInBits операцией += с EventSize
419     Записывает в FilterMatchMaxEventSizeBits значение FMath::Max(FilterMatchMaxEventSizeBits, EventSize)
420     Записывает в LastMatchingLevel значение Event.Level
422     Если (!bFilterMatch)
424       Записывает в FilterMatchEventTypeIndex значение Event.NameIndex
425       Записывает в bFilterMatch значение true
428   Записывает в bOldEventMatchesFilter значение bEventMatchesFilter
```

<a id="sym-976348"></a>

## UE::Insights::NetworkingProfiler::SPacketView::UpdateState::__anon623175da0202::__anon623175da0302::__anon623175da0402

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SPacketView.cpp, строка 398 · function

```
UE::Insights::NetworkingProfiler::SPacketView::UpdateState::__anon623175da0202::__anon623175da0302::__anon623175da0402(const TraceServices::FNetProfilerObjectInstance& ObjectInstance)
```

Лямбда AST · строки 398–400

```
397 Захват лямбды — [&NetId]
399 Записывает в NetId значение ObjectInstance.NetObjectId
```

<a id="sym-976349"></a>

## UE::Insights::NetworkingProfiler::SPacketView::GetSample

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SPacketView.cpp, строка 509 · function

```
FNetworkPacketSampleRef UE::Insights::NetworkingProfiler::SPacketView::GetSample(const int32 InPacketIndex)
```

AST · строки 509–534

```
511 Объявляет — FNetworkPacketSampleRef SampleRef;
512 Записывает в SampleRef.Series значение PacketSeries
514 Объявляет — TSharedPtr<const TraceServices::IAnalysisSession> Session = FInsightsManager::Get()->GetSession();
515 Если (Session.IsValid())
517   Объявляет — TraceServices::FAnalysisSessionReadScope SessionReadScope(*Session.Get());
518   Объявляет — const TraceServices::INetProfilerProvider* NetProfilerProvider = TraceServices::ReadNetProfilerProvider(*Session.Get());
519   Если (NetProfilerProvider && IsConnectionValid(*NetProfilerProvider, GameInstanceIndex, ConnectionIndex, ConnectionMode))
521     Объявляет — const uint32 NumPackets = NetProfilerProvider->GetPacketCount(ConnectionIndex, ConnectionMode);
522     Если (InPacketIndex >= 0 && InPacketIndex < static_cast<int32>(NumPackets))
524       Вызывает NetProfilerProvider->EnumeratePackets(ConnectionIndex, ConnectionMode, InPacketIndex, InPacketIndex, [InPacketIndex, &SampleRef](const TraceServices::FNetProfilerPacket& Packet) { SampleRef.Sample = MakeShared<FNetworkPacketAggregatedSample>(); SampleRef.Sample->AddPacket(InPacketIndex, Packet); })
533 Возвращает SampleRef
```

<a id="sym-976350"></a>

## UE::Insights::NetworkingProfiler::SPacketView::GetSample::__anon623175da0502

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SPacketView.cpp, строка 525 · function

```
UE::Insights::NetworkingProfiler::SPacketView::GetSample::__anon623175da0502(const TraceServices::FNetProfilerPacket& Packet)
```

Лямбда AST · строки 525–528

```
524 Захват лямбды — [InPacketIndex, &SampleRef]
526 Записывает в SampleRef.Sample значение MakeShared<FNetworkPacketAggregatedSample>()
527 Вызывает SampleRef.Sample->AddPacket(InPacketIndex, Packet)
```

<a id="sym-976351"></a>

## UE::Insights::NetworkingProfiler::SPacketView::UpdateSelectedTimeSpan

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SPacketView.cpp, строка 536 · function

```
void UE::Insights::NetworkingProfiler::SPacketView::UpdateSelectedTimeSpan()
```

AST · строки 536–575

```
538 Записывает в SelectedTimeSpan значение 0.0
540 Если (SelectionEndPacketIndex == SelectionStartPacketIndex + 1)
542   Завершает вызов без значения
545 Объявляет — TSharedPtr<const TraceServices::IAnalysisSession> Session = FInsightsManager::Get()->GetSession();
546 Если (Session.IsValid())
548   Объявляет — TraceServices::FAnalysisSessionReadScope SessionReadScope(*Session.Get());
549   Объявляет — const TraceServices::INetProfilerProvider* NetProfilerProvider = TraceServices::ReadNetProfilerProvider(*Session.Get());
550   Если (NetProfilerProvider && IsConnectionValid(*NetProfilerProvider, GameInstanceIndex, ConnectionIndex, ConnectionMode))
552     Объявляет — double StartTimeStamp = 0.0f;
553     Объявляет — double EndTimeStamp = 0.0f;
555     Объявляет — const int32 LastPacketIndex = SelectionEndPacketIndex - 1;
557     Объявляет — const uint32 NumPackets = NetProfilerProvider->GetPacketCount(ConnectionIndex, ConnectionMode);
558     Если (SelectionStartPacketIndex >= 0 && SelectionStartPacketIndex < static_cast<int32>(NumPackets) && LastPacketIndex >= 0 && LastPacketIndex < static_cast<int32>(NumPackets))
561       Вызывает NetProfilerProvider->EnumeratePackets(ConnectionIndex, ConnectionMode, SelectionStartPacketIndex, SelectionStartPacketIndex, [&StartTimeStamp](const TraceServices::FNetProfilerPacket& Packet) { StartTimeStamp = Packet.TimeStamp; })
565       Вызывает NetProfilerProvider->EnumeratePackets(ConnectionIndex, ConnectionMode, LastPacketIndex, LastPacketIndex, [&EndTimeStamp](const TraceServices::FNetProfilerPacket& Packet) { EndTimeStamp = Packet.TimeStamp; })
570       Записывает в SelectedTimeSpan значение FMath::Max(0.0, EndTimeStamp - StartTimeStamp)
```

<a id="sym-976352"></a>

## UE::Insights::NetworkingProfiler::SPacketView::UpdateSelectedTimeSpan::__anon623175da0602

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SPacketView.cpp, строка 562 · function

```
UE::Insights::NetworkingProfiler::SPacketView::UpdateSelectedTimeSpan::__anon623175da0602(const TraceServices::FNetProfilerPacket& Packet)
```

Лямбда AST · строки 562–564

```
561 Захват лямбды — [&StartTimeStamp]
563 Записывает в StartTimeStamp значение Packet.TimeStamp
```

<a id="sym-976353"></a>

## UE::Insights::NetworkingProfiler::SPacketView::UpdateSelectedTimeSpan::__anon623175da0702

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SPacketView.cpp, строка 566 · function

```
UE::Insights::NetworkingProfiler::SPacketView::UpdateSelectedTimeSpan::__anon623175da0702(const TraceServices::FNetProfilerPacket& Packet)
```

Лямбда AST · строки 566–568

```
565 Захват лямбды — [&EndTimeStamp]
567 Записывает в EndTimeStamp значение Packet.TimeStamp
```

<a id="sym-976354"></a>

## UE::Insights::NetworkingProfiler::SPacketView::GetSampleAtMousePosition

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SPacketView.cpp, строка 579 · function

```
FNetworkPacketSampleRef UE::Insights::NetworkingProfiler::SPacketView::GetSampleAtMousePosition(double X,double Y)
```

AST · строки 579–617

```
581 Если (!bIsStateDirty)
583   Объявляет — float SampleW = Viewport.GetSampleWidth();
584   Объявляет — int32 SampleIndex = FMath::FloorToInt(static_cast<float>(X) / SampleW);
585   Если (SampleIndex >= 0)
587     Если (PacketSeries->NumAggregatedPackets > 0 && SampleIndex < PacketSeries->Samples.Num())
590       Объявляет — const FNetworkPacketAggregatedSample& Sample = PacketSeries->Samples[SampleIndex];
591       Если (Sample.NumPackets > 0)
593         Объявляет — const FAxisViewportDouble& ViewportY = Viewport.GetVerticalAxisViewport();
595         Объявляет — const float ViewHeight = FMath::RoundToFloat(Viewport.GetHeight());
596         Объявляет — const float BaselineY = FMath::RoundToFloat(ViewportY.GetOffsetForValue(0.0));
599         Объявляет — const float ValueY = FMath::RoundToFloat(ViewportY.GetOffsetForValue(static_cast<double>(Sample.LargestPacket.TotalSizeInBytes * 8)));
601         Объявляет — constexpr float ToleranceY = 3.0f;
603         Объявляет — const float BottomY = FMath::Min(ViewHeight, ViewHeight - BaselineY + ToleranceY);
604         Объявляет — const float TopY = FMath::Max(0.0f, ViewHeight - ValueY - ToleranceY);
606         Объявляет — const float MY = static_cast<float>(Y);
608         Если (MY >= TopY && MY < BottomY)
610           Возвращает FNetworkPacketSampleRef(PacketSeries, MakeShared<FNetworkPacketAggregatedSample>(Sample))
616 Возвращает FNetworkPacketSampleRef(nullptr, nullptr)
```

<a id="sym-976355"></a>

## UE::Insights::NetworkingProfiler::SPacketView::SelectSampleAtMousePosition

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SPacketView.cpp, строка 621 · function

```
void UE::Insights::NetworkingProfiler::SPacketView::SelectSampleAtMousePosition(double X,double Y,const FPointerEvent & MouseEvent)
```

AST · строки 621–705

```
623 Объявляет — FNetworkPacketSampleRef SampleRef = GetSampleAtMousePosition(X, Y);
624 Если (!SampleRef.IsValid())
626   Записывает в SampleRef значение GetSampleAtMousePosition(X - 1.0, Y)
628 Если (!SampleRef.IsValid())
630   Записывает в SampleRef значение GetSampleAtMousePosition(X + 1.0, Y)
633 Объявляет — bool bRaiseSelectionChanged = false;
635 Если (SampleRef.IsValid())
637   Объявляет — const int32 SelectedPacketIndex = SampleRef.Sample->LargestPacket.Index;
639   Если (MouseEvent.GetModifierKeys().IsShiftDown())
641     Если (SelectedPacketIndex >= LastSelectedPacketIndex)
644       Если (SelectionStartPacketIndex != LastSelectedPacketIndex || SelectionEndPacketIndex != SelectedPacketIndex + 1)
647         Записывает в SelectionStartPacketIndex значение LastSelectedPacketIndex
648         Записывает в SelectionEndPacketIndex значение SelectedPacketIndex + 1
649         Записывает в bRaiseSelectionChanged значение true
651       Записывает в LastSelectedPacketIndex значение SelectionStartPacketIndex
653     Иначе
656       Если (SelectionEndPacketIndex != SelectedPacketIndex + 1)
658         Записывает в SelectionStartPacketIndex значение SelectedPacketIndex
659         Записывает в SelectionEndPacketIndex значение LastSelectedPacketIndex + 1
660         Записывает в bRaiseSelectionChanged значение true
662       Записывает в LastSelectedPacketIndex значение SelectionEndPacketIndex - 1
665   Иначе
667     Если (SelectionStartPacketIndex != SelectedPacketIndex || SelectionEndPacketIndex != SelectedPacketIndex + 1)
670       Записывает в SelectionStartPacketIndex значение SelectedPacketIndex
671       Записывает в SelectionEndPacketIndex значение SelectedPacketIndex + 1
672       Записывает в bRaiseSelectionChanged значение true
674     Записывает в LastSelectedPacketIndex значение SelectedPacketIndex
677 Иначе
679   Если (SelectionStartPacketIndex != 0 || SelectionEndPacketIndex != 0)
682     Записывает в SelectionStartPacketIndex значение 0
683     Записывает в SelectionEndPacketIndex значение 0
684     Записывает в LastSelectedPacketIndex значение 0
685     Записывает в bRaiseSelectionChanged значение true
689 Если (SelectionEndPacketIndex == SelectionStartPacketIndex + 1)
691   Если (!SelectedSample.Equals(SampleRef))
693     Записывает в SelectedSample значение SampleRef
696 Иначе
698   Вызывает SelectedSample.Reset()
701 Если (bRaiseSelectionChanged)
703   Вызывает OnSelectionChanged()
```

<a id="sym-976356"></a>

## UE::Insights::NetworkingProfiler::SPacketView::OnSelectionChanged

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SPacketView.cpp, строка 709 · function

```
void UE::Insights::NetworkingProfiler::SPacketView::OnSelectionChanged()
```

AST · строки 709–729

```
711 Объявляет — TSharedPtr<SNetworkingProfilerWindow> ProfilerWindow = ProfilerWindowWeakPtr.Pin();
712 Если (ProfilerWindow.IsValid())
715   Вызывает UpdateSelectedTimeSpan()
717   Если (SelectedSample.IsValid())
719     Объявляет — const uint32 BitSize = SelectedSample.Sample->LargestPacket.TotalSizeInBytes * 8;
720     Вызывает ProfilerWindow->SetSelectedPacket(SelectedSample.Sample->LargestPacket.Index, SelectedSample.Sample->LargestPacket.Index + 1, BitSize)
721     Вызывает ProfilerWindow->SetSelectedBitRange(0, BitSize)
723   Иначе
725     Вызывает ProfilerWindow->SetSelectedPacket(SelectionStartPacketIndex, SelectionEndPacketIndex)
726     Вызывает ProfilerWindow->SetSelectedBitRange(0, 0)
```

<a id="sym-976357"></a>

## UE::Insights::NetworkingProfiler::StatusToString

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SPacketView.cpp, строка 733 · function

```
const TCHAR * UE::Insights::NetworkingProfiler::StatusToString(TraceServices::ENetProfilerDeliveryStatus Status)
```

AST · строки 733–742

```
735 Выбор ветви — switch (Status)
737   Ветка TraceServices::ENetProfilerDeliveryStatus::Delivered
737     Возвращает TEXT("Delivered")
738   Ветка TraceServices::ENetProfilerDeliveryStatus::Dropped
738     Возвращает TEXT("Dropped")
739   Ветка TraceServices::ENetProfilerDeliveryStatus::Unknown
740   Ветка default
740     Возвращает TEXT("Unknown")
741 Операция — ;
```

<a id="sym-976358"></a>

## UE::Insights::NetworkingProfiler::AggregatedStatusToString

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SPacketView.cpp, строка 744 · function

```
const TCHAR * UE::Insights::NetworkingProfiler::AggregatedStatusToString(TraceServices::ENetProfilerDeliveryStatus Status)
```

AST · строки 744–753

```
746 Выбор ветви — switch (Status)
748   Ветка TraceServices::ENetProfilerDeliveryStatus::Delivered
748     Возвращает TEXT("all packets are Delivered")
749   Ветка TraceServices::ENetProfilerDeliveryStatus::Dropped
749     Возвращает TEXT("at least one Dropped packet")
750   Ветка TraceServices::ENetProfilerDeliveryStatus::Unknown
751   Ветка default
751     Возвращает TEXT("Unknown")
```

<a id="sym-976359"></a>

## UE::Insights::NetworkingProfiler::SPacketView::OnPaint

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SPacketView.cpp, строка 757 · function

```
int32 UE::Insights::NetworkingProfiler::SPacketView::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

AST с фрагментами · строки 757–1003

```
759 Объявляет — const bool bEnabled = ShouldBeEnabled(bParentEnabled);
760 Объявляет — const ESlateDrawEffect DrawEffects = bEnabled ? ESlateDrawEffect::None : ESlateDrawEffect::DisabledEffect;
761 Объявляет — FDrawContext DrawContext(AllottedGeometry, MyCullingRect, InWidgetStyle, DrawEffects, OutDrawElements, LayerId);
763 Объявляет — const TSharedRef<FSlateFontMeasure> FontMeasureService = FSlateApplication::Get().GetRenderer()->GetFontMeasureService();
764 Объявляет — FSlateFontInfo SummaryFont = FAppStyle::Get().GetFontStyle("SmallFont");
765 Объявляет — const float FontScale = AllottedGeometry.Scale;
767 Объявляет — const FSlateBrush* WhiteBrush = FAppStyle::Get().GetBrush("WhiteBrush");
769 Объявляет — const float ViewWidth = static_cast<float>(AllottedGeometry.Size.X);
770 Объявляет — const float ViewHeight = static_cast<float>(AllottedGeometry.Size.Y);
772 Объявляет — int32 NumDrawSamples = 0;
776 Объявляет — FStopwatch Stopwatch;
777 Вызывает Stopwatch.Start()
779 Объявляет — FPacketViewDrawHelper Helper(DrawContext, Viewport);
781 Вызывает Helper.DrawBackground()
784 Вызывает DrawHorizontalAxisGrid(DrawContext, WhiteBrush, SummaryFont)
786 Вызывает Helper.DrawCached(*PacketSeries)
788 Записывает в NumDrawSamples значение Helper.GetNumDrawSamples()
791 Объявляет — bool bIsSelectedAndHovered = SelectedSample.Equals(HoveredSample);
792 Если (SelectedSample.IsValid())
794   Вызывает Helper.DrawSampleHighlight(*SelectedSample.Sample, bIsSelectedAndHovered ? FPacketViewDrawHelper::EHighlightMode::SelectedAndHovered : FPacketViewDrawHelper::EHighlightMode::Selected)
796 Если (HoveredSample.IsValid() && !bIsSelectedAndHovered)
798   Вызывает Helper.DrawSampleHighlight(*HoveredSample.Sample, FPacketViewDrawHelper::EHighlightMode::Hovered)
800 Если (SelectionEndPacketIndex > SelectionStartPacketIndex + 1)
803   Вызывает Helper.DrawSelection(SelectionStartPacketIndex, SelectionEndPacketIndex, SelectedTimeSpan)
807 Вызывает DrawVerticalAxisGrid(DrawContext, WhiteBrush, SummaryFont)
810 Если (HoveredSample.IsValid())
812   Если (TooltipOpacity < TooltipDesiredOpacity)
814     Записывает в TooltipOpacity значение TooltipOpacity * 0.9f + TooltipDesiredOpacity * 0.1f
816   Иначе
818     Записывает в TooltipOpacity значение TooltipDesiredOpacity
821   Объявляет — const double Precision = 0.01;
822   Объявляет — int NumLines;
823   Объявляет — FString Text;
824   Объявляет — uint32 UnusedBits = HoveredSample.Sample->LargestPacket.TotalSizeInBytes * 8 - HoveredSample.Sample->LargestPacket.ContentSizeInBits;
825   Объявляет — TSharedPtr<const TraceServices::IAnalysisSession> Session = FInsightsManager::Get()->GetSession();
826   Объявляет — uint64 EngineFrameNumber = 0;
827   Если (Session.IsValid())
829     Объявляет — TraceServices::FAnalysisSessionReadScope SessionReadScope(*Session.Get());
830     Объявляет — const TraceServices::IFrameProvider& FrameProvider = TraceServices::ReadFrameProvider(*Session.Get());
831     Записывает в EngineFrameNumber значение FrameProvider.GetFrameNumberForTimestamp(ETraceFrameType::TraceFrameType_Game, HoveredSample.Sample->LargestPacket.TimeStamp)
833   Если (HoveredSample.Sample->NumPackets == 1)
835     Записывает в NumLines значение 7
836     Записывает в Text значение FString::Format(TEXT("Sequence Number: {0}\n" "Content Size: {1} bits\n" "Total Size: {2} bytes ({3} unused bits)\n" "Timestamp: {4}\n" "Status: {5}\n" "Connection State: {6}\n" "Engine Frame Number: {7}"), { FText::AsNumber(HoveredSample.Sample->LargestPacket.SequenceNumber).ToString(), FText::AsNumber(HoveredSample.Sample->LargestPacket.ContentSizeInBits).ToString(), FText::AsNumber(HoveredSample.Sample->LargestPacket.TotalSizeInBytes).ToString(), FText::AsNumber(UnusedBits).ToString(), FormatTimeHMS(HoveredSample.Sample->LargestPacket.TimeStamp, Precision), StatusToString(HoveredSample.Sample->LargestPacket.Status), LexToString(HoveredSample.Sample->LargestPacket.ConnectionState), EngineFrameNumber > 0 ? FText::AsNumber(EngineFrameNumber).ToString() : TEXT("N/A") })
856   Иначе
858     Записывает в NumLines значение 10
859     Записывает в Text значение FString::Format(TEXT("{0} network packets\n" "({1})\n" "Largest Packet\n" "    Sequence Number: {2}\n" "    Content Size: {3} bits\n" "    Total Size: {4} bytes ({5} unused bits)\n" "    Timestamp: {6}\n" "    Status: {7}\n" "    Connection State: {8}\n" "    Engine Frame Number: {9}"), { HoveredSample.Sample->NumPackets, AggregatedStatusToString(HoveredSample.Sample->AggregatedStatus), FText::AsNumber(HoveredSample.Sample->LargestPacket.SequenceNumber).ToString(), FText::AsNumber(HoveredSample.Sample->LargestPacket.ContentSizeInBits).ToString(), FText::AsNumber(HoveredSample.Sample->LargestPacket.TotalSizeInBytes).ToString(), FText::AsNumber(UnusedBits).ToString(), FormatTimeHMS(HoveredSample.Sample->LargestPacket.TimeStamp, Precision), StatusToString(HoveredSample.Sample->LargestPacket.Status), LexToString(HoveredSample.Sample->LargestPacket.ConnectionState), EngineFrameNumber > 0 ? FText::AsNumber(EngineFrameNumber).ToString() : TEXT("N/A") })
885   Объявляет — const FVector2D TextSize = FontMeasureService->Measure(Text, SummaryFont, FontScale) / FontScale;
887   Объявляет — const float DX = 2.0f;
888   Объявляет — const float W2 = static_cast<float>(TextSize.X) / 2 + DX;
890   Объявляет — const FAxisViewportInt32& ViewportX = Viewport.GetHorizontalAxisViewport();
892   Объявляет — float X1 = ViewportX.GetOffsetForValue(HoveredSample.Sample->LargestPacket.Index);
893   Объявляет — float CX = X1 + FMath::RoundToFloat(Viewport.GetSampleWidth() / 2);
894   Если (CX + W2 > ViewportX.GetSize())
896     Записывает в CX значение FMath::RoundToFloat(ViewportX.GetSize() - W2)
898   Если (CX - W2 < 0)
900     Записывает в CX значение W2
903   Объявляет — const float Y = 10.0f;
904   Объявляет — const float H = 2.0f + 13.0f * static_cast<float>(NumLines);
905   Вызывает DrawContext.DrawBox(CX - W2, Y, 2 * W2, H, WhiteBrush, FLinearColor(0.7f, 0.7f, 0.7f, TooltipOpacity))
906   Операция — DrawContext.LayerId++
907   Вызывает DrawContext.DrawText(CX - W2 + DX, Y + 1.0f, Text, SummaryFont, FLinearColor(0.0f, 0.0f, 0.0f, TooltipOpacity))
908   Операция — DrawContext.LayerId++
911 Вызывает Stopwatch.Stop()
912 Вызывает DrawDurationHistory.AddValue(Stopwatch.AccumulatedTime)
916 Объявляет — const bool bShouldDisplayDebugInfo = FInsightsManager::Get()->IsDebugInfoEnabled();
917 Если (bShouldDisplayDebugInfo)
919   Объявляет — const float MaxFontCharHeight = static_cast<float>(FontMeasureService->Measure(TEXT("!"), SummaryFont, FontScale).Y / FontScale);
920   Объявляет — const float DbgDY = MaxFontCharHeight;
922   Объявляет — const float DbgW = 280.0f;
923   Объявляет — const float DbgH = DbgDY * 5 + 3.0f;
924   Объявляет — const float DbgX = ViewWidth - DbgW - 20.0f;
925   Объявляет — float DbgY = 7.0f;
927   Операция — DrawContext.LayerId++
929   Вызывает DrawContext.DrawBox(DbgX - 2.0f, DbgY - 2.0f, DbgW, DbgH, WhiteBrush, FLinearColor(1.0f, 1.0f, 1.0f, 0.9f))
930   Операция — DrawContext.LayerId++
932   Объявляет — FLinearColor DbgTextColor(0.0f, 0.0f, 0.0f, 0.9f);
935   Объявляет — const uint64 CurrentTime = FPlatformTime::Cycles64();
936   Объявляет — const uint64 OnPaintDuration = CurrentTime - LastOnPaintTime;
937   Записывает в LastOnPaintTime значение CurrentTime
938   Вызывает OnPaintDurationHistory.AddValue(OnPaintDuration)
939   Объявляет — const uint64 AvgOnPaintDuration = OnPaintDurationHistory.ComputeAverage();
940   Объявляет — const uint64 AvgOnPaintDurationMs = FStopwatch::Cycles64ToMilliseconds(AvgOnPaintDuration);
941   Объявляет — const double AvgOnPaintFps = AvgOnPaintDurationMs != 0 ? 1.0 / FStopwatch::Cycles64ToSeconds(AvgOnPaintDuration) : 0.0;
943   Объявляет — const uint64 AvgUpdateDurationMs = FStopwatch::Cycles64ToMilliseconds(UpdateDurationHistory.ComputeAverage());
944   Объявляет — const uint64 AvgDrawDurationMs = FStopwatch::Cycles64ToMilliseconds(DrawDurationHistory.ComputeAverage());
947   Вызывает DrawContext.DrawText ( DbgX, DbgY, FString::Printf(TEXT("U: %" UINT64_FMT " ms, D: %" UINT64_FMT " ms + %" UINT64_FMT " ms = %" UINT64_FMT " ms (%" INT64_FMT " fps)"), AvgUpdateDurationMs, // caching time AvgDrawDurationMs, // drawing time AvgOnPaintDurationMs - AvgDrawDurationMs, // other overhead to OnPaint calls AvgOnPaintDurationMs, // average time between two OnPaint calls FMath::RoundToInt(AvgOnPaintFps)), // framerate of OnPaint calls SummaryFont, DbgTextColor )
958   Обновляет DbgY операцией += с DbgDY
961   Вызывает DrawContext.DrawText ( DbgX, DbgY, FString::Printf(TEXT("U: %s packets, D: %s samples"), *FText::AsNumber(NumUpdatedPackets).ToString(), *FText::AsNumber(NumDrawSamples).ToString()), SummaryFont, DbgTextColor )
969   Обновляет DbgY операцией += с DbgDY
972   Вызывает DrawContext.DrawText ( DbgX, DbgY, Viewport.GetHorizontalAxisViewport().ToDebugString(TEXT("X"), TEXT("packet")), SummaryFont, DbgTextColor )
978   Обновляет DbgY операцией += с DbgDY
981   Вызывает DrawContext.DrawText ( DbgX, DbgY, Viewport.GetVerticalAxisViewport().ToDebugString(TEXT("Y")), SummaryFont, DbgTextColor )
987   Обновляет DbgY операцией += с DbgDY
990   Вызывает DrawContext.DrawText ( DbgX, DbgY, FString::Printf(TEXT("Game Instance %d, Connection %d (%s)"), GameInstanceIndex, ConnectionIndex, (ConnectionMode == TraceServices::ENetProfilerConnectionMode::Outgoing) ? TEXT("Outgoing") : TEXT("Incoming")), SummaryFont, DbgTextColor )
999   Обновляет DbgY операцией += с DbgDY
1002 Возвращает SCompoundWidget::OnPaint(Args, AllottedGeometry, MyCullingRect, OutDrawElements, LayerId, InWidgetStyle, bParentEnabled && IsEnabled())
```

<a id="sym-976360"></a>

## UE::Insights::NetworkingProfiler::SPacketView::DrawVerticalAxisGrid

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SPacketView.cpp, строка 1007 · function

```
void UE::Insights::NetworkingProfiler::SPacketView::DrawVerticalAxisGrid(FDrawContext & DrawContext,const FSlateBrush * Brush,const FSlateFontInfo & Font) const
```

AST · строки 1007–1079

```
1009 Объявляет — const FAxisViewportDouble& ViewportY = Viewport.GetVerticalAxisViewport();
1011 Объявляет — const float RoundedViewHeight = FMath::RoundToFloat(ViewportY.GetSize());
1013 Объявляет — constexpr float MinDY = 32.0f;
1015 Объявляет — const double TopValue = ViewportY.GetValueAtOffset(RoundedViewHeight);
1016 Объявляет — const double GridValue = ViewportY.GetValueAtOffset(MinDY);
1017 Объявляет — const double BottomValue = ViewportY.GetValueAtOffset(0.0f);
1018 Объявляет — const double Delta = GridValue - BottomValue;
1020 Если (Delta > 0.0)
1022   Объявляет — int64 DeltaBits = static_cast<int64>(Delta);
1023   Если (DeltaBits <= 0)
1025     Записывает в DeltaBits значение 1
1029   Объявляет — int64 Power10 = 1;
1030   Объявляет — int64 Delta10 = DeltaBits;
1031   Цикл с условием — while (Delta10 > 0)
1033     Обновляет Delta10 операцией /= с 10
1034     Обновляет Power10 операцией *= с 10
1036   Если (Power10 >= 100)
1038     Обновляет Power10 операцией /= с 100
1040   Иначе
1042     Записывает в Power10 значение 1
1045   Объявляет — const double Grid = static_cast<double>(((DeltaBits + Power10 - 1) / Power10) * Power10);
1047   Объявляет — const double StartValue = FMath::GridSnap(BottomValue, Grid);
1049   Объявляет — const float ViewWidth = Viewport.GetWidth();
1051   Объявляет — const FLinearColor GridColor(0.0f, 0.0f, 0.0f, 0.1f);
1052   Объявляет — const FLinearColor TextBgColor(0.05f, 0.05f, 0.05f, 1.0f);
1053   Объявляет — const FLinearColor TextColor(1.0f, 1.0f, 1.0f, 1.0f);
1055   Объявляет — const TSharedRef<FSlateFontMeasure> FontMeasureService = FSlateApplication::Get().GetRenderer()->GetFontMeasureService();
1056   Объявляет — const float FontScale = DrawContext.Geometry.Scale;
1058   Цикл — for (double Value = StartValue; Value < TopValue; Value += Grid)
1060     Объявляет — const float Y = RoundedViewHeight - FMath::RoundToFloat(ViewportY.GetOffsetForValue(Value));
1063     Вызывает DrawContext.DrawBox(0, Y, ViewWidth, 1, Brush, GridColor)
1065     Объявляет — const int64 ValueBits = static_cast<int64>(Value);
1066     Объявляет — const FString Text = (ValueBits == 0) ? TEXT("0") : FString::Format(TEXT("{0} bits"), { FText::AsNumber(ValueBits).ToString() });
1067     Объявляет — const FVector2D TextSize = FontMeasureService->Measure(Text, Font, FontScale) / FontScale;
1068     Объявляет — const float TextW = static_cast<float>(TextSize.X);
1069     Объявляет — constexpr float TextH = 14.0f;
1072     Вызывает DrawContext.DrawBox(ViewWidth - TextW - 4.0f, Y - TextH, TextW + 4.0f, TextH, Brush, TextBgColor)
1075     Вызывает DrawContext.DrawText(ViewWidth - TextW - 2.0f, Y - TextH + 1.0f, Text, Font, TextColor)
1077   Операция — DrawContext.LayerId++
```

<a id="sym-976361"></a>

## UE::Insights::NetworkingProfiler::SPacketView::DrawHorizontalAxisGrid

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SPacketView.cpp, строка 1083 · function

```
void UE::Insights::NetworkingProfiler::SPacketView::DrawHorizontalAxisGrid(FDrawContext & DrawContext,const FSlateBrush * Brush,const FSlateFontInfo & Font) const
```

AST · строки 1083–1155

```
1085 Объявляет — const FAxisViewportInt32& ViewportX = Viewport.GetHorizontalAxisViewport();
1087 Объявляет — const float RoundedViewWidth = FMath::RoundToFloat(ViewportX.GetSize());
1089 Объявляет — constexpr float MinDX = 100.0f;
1091 Объявляет — const int32 LeftIndex = ViewportX.GetValueAtOffset(0.0f);
1092 Объявляет — const int32 GridIndex = ViewportX.GetValueAtOffset(MinDX);
1093 Объявляет — const int32 RightIndex = ViewportX.GetValueAtOffset(RoundedViewWidth);
1094 Объявляет — const int32 Delta = GridIndex - LeftIndex;
1096 Если (Delta > 0)
1099   Объявляет — int32 Power10 = 1;
1100   Объявляет — int32 Delta10 = Delta;
1101   Цикл с условием — while (Delta10 > 0)
1103     Обновляет Delta10 операцией /= с 10
1104     Обновляет Power10 операцией *= с 10
1106   Если (Power10 >= 100)
1108     Обновляет Power10 операцией /= с 100
1110   Иначе
1112     Записывает в Power10 значение 1
1115   Объявляет — const int32 Grid = ((Delta + Power10 - 1) / Power10) * Power10;
1118   Объявляет — int32 StartIndex = ((LeftIndex + Grid - 1) / Grid) * Grid;
1119   Цикл с условием — while (StartIndex < 0)
1121     Обновляет StartIndex операцией += с Grid
1124   Объявляет — const float ViewHeight = Viewport.GetHeight();
1126   Объявляет — const FLinearColor GridColor(0.0f, 0.0f, 0.0f, 0.1f);
1129   Объявляет — const FLinearColor TopTextColor(1.0f, 1.0f, 1.0f, 0.7f);
1134   Цикл — for (int32 Index = StartIndex; Index < RightIndex; Index += Grid)
1136     Объявляет — const float X = FMath::RoundToFloat(ViewportX.GetOffsetForValue(Index));
1139     Вызывает DrawContext.DrawBox(X, 0, 1, ViewHeight, Brush, GridColor)
1141     Объявляет — const FString Text = FText::AsNumber(Index).ToString();
1151     Вызывает DrawContext.DrawText(X + 2.0f, 10.0f, Text, Font, TopTextColor)
1153   Операция — DrawContext.LayerId++
```

<a id="sym-976362"></a>

## UE::Insights::NetworkingProfiler::SPacketView::OnMouseButtonDown

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SPacketView.cpp, строка 1159 · function

```
FReply UE::Insights::NetworkingProfiler::SPacketView::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 1159–1182

```
1161 Объявляет — FReply Reply = FReply::Unhandled();
1163 Записывает в MousePositionOnButtonDown значение MyGeometry.AbsoluteToLocal(MouseEvent.GetScreenSpacePosition())
1164 Записывает в ViewportPosXOnButtonDown значение Viewport.GetHorizontalAxisViewport().GetPos()
1166 Если (MouseEvent.GetEffectingButton() == EKeys::LeftMouseButton)
1168   Записывает в bIsLMB_Pressed значение true
1171   Записывает в Reply значение FReply::Handled().CaptureMouse(SharedThis(this))
1173 Иначе
1173   Если (MouseEvent.GetEffectingButton() == EKeys::RightMouseButton)
1175     Записывает в bIsRMB_Pressed значение true
1178     Записывает в Reply значение FReply::Handled().CaptureMouse(SharedThis(this))
1181 Возвращает Reply
```

<a id="sym-976363"></a>

## UE::Insights::NetworkingProfiler::SPacketView::OnMouseButtonUp

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SPacketView.cpp, строка 1186 · function

```
FReply UE::Insights::NetworkingProfiler::SPacketView::OnMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 1186–1236

```
1188 Объявляет — FReply Reply = FReply::Unhandled();
1190 Записывает в MousePositionOnButtonUp значение MyGeometry.AbsoluteToLocal(MouseEvent.GetScreenSpacePosition())
1192 Объявляет — const bool bIsValidForMouseClick = MousePositionOnButtonUp.Equals(MousePositionOnButtonDown, MOUSE_SNAP_DISTANCE);
1194 Если (MouseEvent.GetEffectingButton() == EKeys::LeftMouseButton)
1196   Если (bIsLMB_Pressed)
1198     Если (bIsScrolling)
1200       Записывает в bIsScrolling значение false
1201       Записывает в CursorType значение ECursorType::Default
1203     Иначе
1203       Если (bIsValidForMouseClick)
1205         Вызывает SelectSampleAtMousePosition(static_cast<float>(MousePositionOnButtonUp.X), static_cast<float>(MousePositionOnButtonUp.Y), MouseEvent)
1208     Записывает в bIsLMB_Pressed значение false
1211     Записывает в Reply значение FReply::Handled().ReleaseMouseCapture()
1214 Иначе
1214   Если (MouseEvent.GetEffectingButton() == EKeys::RightMouseButton)
1216     Если (bIsRMB_Pressed)
1218       Если (bIsScrolling)
1220         Записывает в bIsScrolling значение false
1221         Записывает в CursorType значение ECursorType::Default
1223       Иначе
1223         Если (bIsValidForMouseClick)
1225           Вызывает ShowContextMenu(MouseEvent)
1228       Записывает в bIsRMB_Pressed значение false
1231       Записывает в Reply значение FReply::Handled().ReleaseMouseCapture()
1235 Возвращает Reply
```

<a id="sym-976364"></a>

## UE::Insights::NetworkingProfiler::SPacketView::OnMouseMove

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SPacketView.cpp, строка 1240 · function

```
FReply UE::Insights::NetworkingProfiler::SPacketView::OnMouseMove(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 1240–1289

```
1242 Объявляет — FReply Reply = FReply::Unhandled();
1244 Записывает в MousePosition значение MyGeometry.AbsoluteToLocal(MouseEvent.GetScreenSpacePosition())
1246 Если (!MouseEvent.GetCursorDelta().IsZero())
1248   Если (MouseEvent.IsMouseButtonDown(EKeys::LeftMouseButton) || MouseEvent.IsMouseButtonDown(EKeys::RightMouseButton))
1251     Если (HasMouseCapture())
1253       Если (!bIsScrolling)
1255         Записывает в bIsScrolling значение true
1256         Записывает в CursorType значение ECursorType::Hand
1258         Вызывает HoveredSample.Reset()
1261       Объявляет — FAxisViewportInt32& ViewportX = Viewport.GetHorizontalAxisViewport();
1262       Объявляет — const float PosX = ViewportPosXOnButtonDown + static_cast<float>(MousePositionOnButtonDown.X - MousePosition.X);
1263       Вызывает ViewportX.ScrollAtValue(ViewportX.GetValueAtPos(PosX))
1264       Вызывает UpdateHorizontalScrollBar()
1265       Записывает в bIsStateDirty значение true
1268   Иначе
1270     Если (!HoveredSample.IsValid())
1272       Записывает в TooltipOpacity значение 0.0f
1274     Записывает в HoveredSample значение GetSampleAtMousePosition(MousePosition.X, MousePosition.Y)
1275     Если (!HoveredSample.IsValid())
1277       Записывает в HoveredSample значение GetSampleAtMousePosition(MousePosition.X - 1.0, MousePosition.Y)
1279     Если (!HoveredSample.IsValid())
1281       Записывает в HoveredSample значение GetSampleAtMousePosition(MousePosition.X + 1.0, MousePosition.Y)
1285   Записывает в Reply значение FReply::Handled()
1288 Возвращает Reply
```

<a id="sym-976365"></a>

## UE::Insights::NetworkingProfiler::SPacketView::OnMouseEnter

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SPacketView.cpp, строка 1293 · function

```
void UE::Insights::NetworkingProfiler::SPacketView::OnMouseEnter(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 1293–1295

```
1294 Пустое тело функции.
```

<a id="sym-976366"></a>

## UE::Insights::NetworkingProfiler::SPacketView::OnMouseLeave

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SPacketView.cpp, строка 1299 · function

```
void UE::Insights::NetworkingProfiler::SPacketView::OnMouseLeave(const FPointerEvent & MouseEvent)
```

AST · строки 1299–1310

```
1301 Если (!HasMouseCapture())
1303   Записывает в bIsLMB_Pressed значение false
1304   Записывает в bIsRMB_Pressed значение false
1306   Вызывает HoveredSample.Reset()
1308   Записывает в CursorType значение ECursorType::Default
```

<a id="sym-976367"></a>

## UE::Insights::NetworkingProfiler::SPacketView::OnMouseWheel

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SPacketView.cpp, строка 1314 · function

```
FReply UE::Insights::NetworkingProfiler::SPacketView::OnMouseWheel(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 1314–1347

```
1316 Записывает в MousePosition значение MyGeometry.AbsoluteToLocal(MouseEvent.GetScreenSpacePosition())
1318 Если (MouseEvent.GetModifierKeys().IsShiftDown())
1320   Объявляет — FAxisViewportDouble& ViewportY = Viewport.GetVerticalAxisViewport();
1323   Объявляет — const double Delta = MouseEvent.GetWheelDelta();
1324   Объявляет — constexpr double ZoomStep = 0.25;
1325   Объявляет — double ScaleY;
1327   Если (Delta > 0)
1329     Записывает в ScaleY значение ViewportY.GetScale() * FMath::Pow(1.0 + ZoomStep, Delta)
1331   Иначе
1333     Записывает в ScaleY значение ViewportY.GetScale() * FMath::Pow(1.0 / (1.0 + ZoomStep), -Delta)
1336   Вызывает ViewportY.SetScale(ScaleY)
1339 Иначе
1342   Объявляет — const float Delta = MouseEvent.GetWheelDelta();
1343   Вызывает ZoomHorizontally(Delta, static_cast<float>(MousePosition.X))
1346 Возвращает FReply::Handled()
```

<a id="sym-976368"></a>

## UE::Insights::NetworkingProfiler::SPacketView::OnMouseButtonDoubleClick

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SPacketView.cpp, строка 1351 · function

```
FReply UE::Insights::NetworkingProfiler::SPacketView::OnMouseButtonDoubleClick(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

Возвращает результат FReply::Unhandled без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1351–1354

```
1353 Возвращает FReply::Unhandled()
```

<a id="sym-976369"></a>

## UE::Insights::NetworkingProfiler::SPacketView::OnCursorQuery

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SPacketView.cpp, строка 1358 · function

```
FCursorReply UE::Insights::NetworkingProfiler::SPacketView::OnCursorQuery(const FGeometry & MyGeometry,const FPointerEvent & CursorEvent) const
```

AST · строки 1358–1372

```
1360 Объявляет — FCursorReply CursorReply = FCursorReply::Unhandled();
1362 Если (CursorType == ECursorType::Arrow)
1364   Записывает в CursorReply значение FCursorReply::Cursor(EMouseCursor::ResizeLeftRight)
1366 Иначе
1366   Если (CursorType == ECursorType::Hand)
1368     Записывает в CursorReply значение FCursorReply::Cursor(EMouseCursor::GrabHand)
1371 Возвращает CursorReply
```

<a id="sym-976370"></a>

## UE::Insights::NetworkingProfiler::SPacketView::OnKeyDown

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SPacketView.cpp, строка 1376 · function

```
FReply UE::Insights::NetworkingProfiler::SPacketView::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

AST · строки 1376–1471

```
1378 Если (InKeyEvent.GetKey() == EKeys::A)
1380   Если (InKeyEvent.GetModifierKeys().IsControlDown())
1382     Объявляет — const FAxisViewportInt32& ViewportX = Viewport.GetHorizontalAxisViewport();
1383     Объявляет — const int32 LastPacketIndex = ViewportX.GetMaxValue();
1386     Записывает в SelectionStartPacketIndex значение 0
1387     Записывает в SelectionEndPacketIndex значение LastPacketIndex
1389     Записывает в LastSelectedPacketIndex значение 0
1391     Вызывает SelectedSample.Reset()
1392     Если (SelectionEndPacketIndex == SelectionStartPacketIndex + 1)
1394       Записывает в SelectedSample значение GetSample(SelectionStartPacketIndex)
1396     Вызывает OnSelectionChanged()
1398     Возвращает FReply::Handled()
1401 Иначе
1401   Если (InKeyEvent.GetKey() == EKeys::Left)
1403     Если (InKeyEvent.GetModifierKeys().IsShiftDown())
1405       Если (InKeyEvent.GetModifierKeys().IsControlDown())
1407         Вызывает ShrinkRightSideOfSelectedInterval()
1409       Иначе
1411         Вызывает ExtendLeftSideOfSelectedInterval()
1414     Иначе
1416       Вызывает SelectPreviousPacket()
1418     Возвращает FReply::Handled()
1420   Иначе
1420     Если (InKeyEvent.GetKey() == EKeys::Right)
1422       Если (InKeyEvent.GetModifierKeys().IsShiftDown())
1424         Если (InKeyEvent.GetModifierKeys().IsControlDown())
1426           Вызывает ShrinkLeftSideOfSelectedInterval()
1428         Иначе
1430           Вызывает ExtendRightSideOfSelectedInterval()
1433       Иначе
1435         Вызывает SelectNextPacket()
1437       Возвращает FReply::Handled()
1439     Иначе
1439       Если (InKeyEvent.GetKey() == EKeys::Equals || InKeyEvent.GetKey() == EKeys::Add)
1442         Если (InKeyEvent.GetModifierKeys().IsShiftDown())
1444           Объявляет — FAxisViewportDouble& ViewportY = Viewport.GetVerticalAxisViewport();
1445           Объявляет — const double ScaleY = ViewportY.GetScale() * 1.25;
1446           Вызывает ViewportY.SetScale(ScaleY)
1448         Иначе
1450           Вызывает ZoomHorizontally(1.0f, static_cast<float>(MousePosition.X))
1452         Возвращает FReply::Handled()
1454       Иначе
1454         Если (InKeyEvent.GetKey() == EKeys::Hyphen || InKeyEvent.GetKey() == EKeys::Subtract)
1457           Если (InKeyEvent.GetModifierKeys().IsShiftDown())
1459             Объявляет — FAxisViewportDouble& ViewportY = Viewport.GetVerticalAxisViewport();
1460             Объявляет — const double ScaleY = ViewportY.GetScale() * 0.8;
1461             Вызывает ViewportY.SetScale(ScaleY)
1463           Иначе
1465             Вызывает ZoomHorizontally(-1.0f, static_cast<float>(MousePosition.X))
1467           Возвращает FReply::Handled()
1470 Возвращает SCompoundWidget::OnKeyDown(MyGeometry, InKeyEvent)
```

<a id="sym-976371"></a>

## UE::Insights::NetworkingProfiler::SPacketView::EnsurePacketIsVisible

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SPacketView.cpp, строка 1475 · function

```
void UE::Insights::NetworkingProfiler::SPacketView::EnsurePacketIsVisible(const int InPacketIndex)
```

AST · строки 1475–1495

```
1477 Объявляет — FAxisViewportInt32& ViewportX = Viewport.GetHorizontalAxisViewport();
1478 Объявляет — const float LeftX = ViewportX.GetPosForValue(InPacketIndex);
1479 Объявляет — const float RightX = LeftX + ViewportX.GetSampleSize();
1481 Если (RightX > ViewportX.GetPos() + ViewportX.GetSize())
1483   Объявляет — const int32 VisibleSampleCount = FMath::FloorToInt(ViewportX.GetSize() / ViewportX.GetSampleSize());
1484   Вызывает ViewportX.ScrollAtValue(InPacketIndex - VisibleSampleCount + 1)
1485   Вызывает UpdateHorizontalScrollBar()
1486   Записывает в bIsStateDirty значение true
1489 Если (LeftX < ViewportX.GetPos())
1491   Вызывает ViewportX.ScrollAtValue(InPacketIndex)
1492   Вызывает UpdateHorizontalScrollBar()
1493   Записывает в bIsStateDirty значение true
```

<a id="sym-976372"></a>

## UE::Insights::NetworkingProfiler::SPacketView::SetSelectedPacket

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SPacketView.cpp, строка 1499 · function

```
void UE::Insights::NetworkingProfiler::SPacketView::SetSelectedPacket(const int32 InPacketIndex)
```

AST · строки 1499–1512

```
1501 Объявляет — const FAxisViewportInt32& ViewportX = Viewport.GetHorizontalAxisViewport();
1502 Объявляет — const int32 PacketCount = ViewportX.GetMaxValue();
1503 Если (PacketCount > 0)
1505   Объявляет — const int32 PacketIndex = FMath::Min(FMath::Max(0, InPacketIndex), PacketCount - 1);
1506   Записывает в SelectionStartPacketIndex значение PacketIndex
1507   Записывает в SelectionEndPacketIndex значение PacketIndex + 1
1508   Записывает в LastSelectedPacketIndex значение PacketIndex
1509   Вызывает EnsurePacketIsVisible(LastSelectedPacketIndex)
1510   Вызывает UpdateSelectedSample()
```

<a id="sym-976373"></a>

## UE::Insights::NetworkingProfiler::SPacketView::SelectPacketBySequenceNumber

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SPacketView.cpp, строка 1516 · function

```
void UE::Insights::NetworkingProfiler::SPacketView::SelectPacketBySequenceNumber(const uint32 InSequenceNumber)
```

AST · строки 1516–1533

```
1519 Объявляет — TSharedPtr<const TraceServices::IAnalysisSession> Session = FInsightsManager::Get()->GetSession();
1520 Если (Session.IsValid())
1522   Объявляет — TraceServices::FAnalysisSessionReadScope SessionReadScope(*Session.Get());
1523   Объявляет — const TraceServices::INetProfilerProvider* NetProfilerProvider = TraceServices::ReadNetProfilerProvider(*Session.Get());
1524   Если (NetProfilerProvider)
1526     Объявляет — const int32 PacketId = NetProfilerProvider->FindPacketIndexFromPacketSequence(ConnectionIndex, ConnectionMode, InSequenceNumber);
1527     Если (PacketId != -1)
1529       Вызывает SetSelectedPacket(PacketId)
```

<a id="sym-976374"></a>

## UE::Insights::NetworkingProfiler::SPacketView::SelectPreviousPacket

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SPacketView.cpp, строка 1537 · function

```
void UE::Insights::NetworkingProfiler::SPacketView::SelectPreviousPacket()
```

AST · строки 1537–1564

```
1539 Объявляет — const FAxisViewportInt32& ViewportX = Viewport.GetHorizontalAxisViewport();
1540 Объявляет — const int32 PacketCount = ViewportX.GetMaxValue();
1542 Если (PacketCount > 0)
1544   Если (SelectionStartPacketIndex >= SelectionEndPacketIndex)
1547     Записывает в SelectionStartPacketIndex значение 0
1548     Записывает в SelectionEndPacketIndex значение 1
1550   Иначе
1552     Если (SelectionStartPacketIndex > 0)
1555       Операция — SelectionStartPacketIndex--
1557     Записывает в SelectionEndPacketIndex значение SelectionStartPacketIndex + 1
1560   Записывает в LastSelectedPacketIndex значение SelectionStartPacketIndex
1561   Вызывает EnsurePacketIsVisible(LastSelectedPacketIndex)
1562   Вызывает UpdateSelectedSample()
```

<a id="sym-976375"></a>

## UE::Insights::NetworkingProfiler::SPacketView::SelectNextPacket

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SPacketView.cpp, строка 1568 · function

```
void UE::Insights::NetworkingProfiler::SPacketView::SelectNextPacket()
```

AST · строки 1568–1595

```
1570 Объявляет — const FAxisViewportInt32& ViewportX = Viewport.GetHorizontalAxisViewport();
1571 Объявляет — const int32 PacketCount = ViewportX.GetMaxValue();
1573 Если (PacketCount > 0)
1575   Если (SelectionStartPacketIndex >= SelectionEndPacketIndex)
1578     Записывает в SelectionStartPacketIndex значение PacketCount - 1
1579     Записывает в SelectionEndPacketIndex значение PacketCount
1581   Иначе
1583     Если (SelectionEndPacketIndex < PacketCount)
1586       Операция — SelectionEndPacketIndex++
1588     Записывает в SelectionStartPacketIndex значение SelectionEndPacketIndex - 1
1591   Записывает в LastSelectedPacketIndex значение SelectionStartPacketIndex
1592   Вызывает EnsurePacketIsVisible(LastSelectedPacketIndex)
1593   Вызывает UpdateSelectedSample()
```

<a id="sym-976376"></a>

## UE::Insights::NetworkingProfiler::SPacketView::ExtendLeftSideOfSelectedInterval

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SPacketView.cpp, строка 1599 · function

```
void UE::Insights::NetworkingProfiler::SPacketView::ExtendLeftSideOfSelectedInterval()
```

AST · строки 1599–1632

```
1601 Объявляет — const FAxisViewportInt32& ViewportX = Viewport.GetHorizontalAxisViewport();
1602 Объявляет — const int32 PacketCount = ViewportX.GetMaxValue();
1604 Если (PacketCount > 0)
1606   Объявляет — bool bSelectionChanged = false;
1608   Если (SelectionStartPacketIndex >= SelectionEndPacketIndex)
1611     Записывает в SelectionStartPacketIndex значение 0
1612     Записывает в SelectionEndPacketIndex значение 1
1613     Записывает в bSelectionChanged значение true
1615   Иначе
1617     Если (SelectionStartPacketIndex > 0)
1620       Операция — SelectionStartPacketIndex--
1621       Записывает в bSelectionChanged значение true
1625   Если (bSelectionChanged)
1627     Записывает в LastSelectedPacketIndex значение SelectionStartPacketIndex
1628     Вызывает EnsurePacketIsVisible(LastSelectedPacketIndex)
1629     Вызывает UpdateSelectedSample()
```

<a id="sym-976377"></a>

## UE::Insights::NetworkingProfiler::SPacketView::ShrinkLeftSideOfSelectedInterval

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SPacketView.cpp, строка 1636 · function

```
void UE::Insights::NetworkingProfiler::SPacketView::ShrinkLeftSideOfSelectedInterval()
```

AST · строки 1636–1653

```
1638 Объявляет — const FAxisViewportInt32& ViewportX = Viewport.GetHorizontalAxisViewport();
1639 Объявляет — const int32 PacketCount = ViewportX.GetMaxValue();
1641 Если (PacketCount > 0)
1643   Если (SelectionStartPacketIndex + 1 < SelectionEndPacketIndex)
1646     Операция — SelectionStartPacketIndex++
1648     Записывает в LastSelectedPacketIndex значение SelectionStartPacketIndex
1649     Вызывает EnsurePacketIsVisible(LastSelectedPacketIndex)
1650     Вызывает UpdateSelectedSample()
```

<a id="sym-976378"></a>

## UE::Insights::NetworkingProfiler::SPacketView::ExtendRightSideOfSelectedInterval

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SPacketView.cpp, строка 1657 · function

```
void UE::Insights::NetworkingProfiler::SPacketView::ExtendRightSideOfSelectedInterval()
```

AST · строки 1657–1690

```
1659 Объявляет — const FAxisViewportInt32& ViewportX = Viewport.GetHorizontalAxisViewport();
1660 Объявляет — const int32 PacketCount = ViewportX.GetMaxValue();
1662 Если (PacketCount > 0)
1664   Объявляет — bool bSelectionChanged = false;
1666   Если (SelectionStartPacketIndex >= SelectionEndPacketIndex)
1669     Записывает в SelectionStartPacketIndex значение PacketCount - 1
1670     Записывает в SelectionEndPacketIndex значение PacketCount
1671     Записывает в bSelectionChanged значение true
1673   Иначе
1675     Если (SelectionEndPacketIndex < PacketCount)
1678       Операция — SelectionEndPacketIndex++
1679       Записывает в bSelectionChanged значение true
1683   Если (bSelectionChanged)
1685     Записывает в LastSelectedPacketIndex значение SelectionEndPacketIndex - 1
1686     Вызывает EnsurePacketIsVisible(LastSelectedPacketIndex)
1687     Вызывает UpdateSelectedSample()
```

<a id="sym-976379"></a>

## UE::Insights::NetworkingProfiler::SPacketView::ShrinkRightSideOfSelectedInterval

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SPacketView.cpp, строка 1694 · function

```
void UE::Insights::NetworkingProfiler::SPacketView::ShrinkRightSideOfSelectedInterval()
```

AST · строки 1694–1711

```
1696 Объявляет — const FAxisViewportInt32& ViewportX = Viewport.GetHorizontalAxisViewport();
1697 Объявляет — const int32 PacketCount = ViewportX.GetMaxValue();
1699 Если (PacketCount > 0)
1701   Если (SelectionEndPacketIndex - 1 > SelectionStartPacketIndex)
1704     Операция — SelectionEndPacketIndex--
1706     Записывает в LastSelectedPacketIndex значение SelectionEndPacketIndex - 1
1707     Вызывает EnsurePacketIsVisible(LastSelectedPacketIndex)
1708     Вызывает UpdateSelectedSample()
```

<a id="sym-976380"></a>

## UE::Insights::NetworkingProfiler::SPacketView::UpdateSelectedSample

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SPacketView.cpp, строка 1715 · function

```
void UE::Insights::NetworkingProfiler::SPacketView::UpdateSelectedSample()
```

AST · строки 1715–1723

```
1717 Вызывает SelectedSample.Reset()
1718 Если (SelectionEndPacketIndex == SelectionStartPacketIndex + 1)
1720   Записывает в SelectedSample значение GetSample(SelectionStartPacketIndex)
1722 Вызывает OnSelectionChanged()
```

<a id="sym-976381"></a>

## UE::Insights::NetworkingProfiler::SPacketView::ShowContextMenu

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SPacketView.cpp, строка 1727 · function

```
void UE::Insights::NetworkingProfiler::SPacketView::ShowContextMenu(const FPointerEvent & MouseEvent)
```

AST · строки 1727–1757

```
1729 Объявляет — const bool bShouldCloseWindowAfterMenuSelection = true;
1730 Объявляет — FMenuBuilder MenuBuilder(bShouldCloseWindowAfterMenuSelection, NULL);
1732 Вызывает MenuBuilder.BeginSection("Misc")
1734 Объявляет — FUIAction Action_AutoZoom ( FExecuteAction::CreateSP(this, &SPacketView::ContextMenu_AutoZoom_Execute), FCanExecuteAction::CreateSP(this, &SPacketView::ContextMenu_AutoZoom_CanExecute), FIsActionChecked::CreateSP(this, &SPacketView::ContextMenu_AutoZoom_IsChecked) );
1740 Вызывает MenuBuilder.AddMenuEntry ( LOCTEXT("ContextMenu_AutoZoom", "Auto Zoom"), LOCTEXT("ContextMenu_AutoZoom_Desc", "Enable auto zoom. Makes entire graph series to fit into view."), FSlateIcon(), Action_AutoZoom, NAME_None, EUserInterfaceActionType::ToggleButton )
1750 Вызывает MenuBuilder.EndSection()
1752 Объявляет — TSharedRef<SWidget> MenuWidget = MenuBuilder.MakeWidget();
1754 Объявляет — FWidgetPath EventPath = MouseEvent.GetEventPath() != nullptr ? *MouseEvent.GetEventPath() : FWidgetPath();
1755 Объявляет — const FVector2D ScreenSpacePosition = MouseEvent.GetScreenSpacePosition();
1756 Вызывает FSlateApplication::Get().PushMenu(SharedThis(this), EventPath, MenuWidget, ScreenSpacePosition, FPopupTransitionEffect::ContextMenu)
```

<a id="sym-976382"></a>

## UE::Insights::NetworkingProfiler::SPacketView::ContextMenu_AutoZoom_Execute

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SPacketView.cpp, строка 1761 · function

```
void UE::Insights::NetworkingProfiler::SPacketView::ContextMenu_AutoZoom_Execute()
```

AST · строки 1761–1769

```
1763 Записывает в bIsAutoZoomEnabled значение !bIsAutoZoomEnabled
1765 Если (bIsAutoZoomEnabled)
1767   Вызывает AutoZoom()
```

<a id="sym-976383"></a>

## UE::Insights::NetworkingProfiler::SPacketView::ContextMenu_AutoZoom_CanExecute

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SPacketView.cpp, строка 1773 · function

```
bool UE::Insights::NetworkingProfiler::SPacketView::ContextMenu_AutoZoom_CanExecute()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 1773–1776

```
1775 Возвращает true
```

<a id="sym-976384"></a>

## UE::Insights::NetworkingProfiler::SPacketView::ContextMenu_AutoZoom_IsChecked

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SPacketView.cpp, строка 1780 · function

```
bool UE::Insights::NetworkingProfiler::SPacketView::ContextMenu_AutoZoom_IsChecked()
```

AST · строки 1780–1783

```
1782 Возвращает bIsAutoZoomEnabled
```

<a id="sym-976385"></a>

## UE::Insights::NetworkingProfiler::SPacketView::AutoZoom

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SPacketView.cpp, строка 1787 · function

```
void UE::Insights::NetworkingProfiler::SPacketView::AutoZoom()
```

AST · строки 1787–1832

```
1789 Объявляет — FAxisViewportInt32& ViewportX = Viewport.GetHorizontalAxisViewport();
1791 Записывает в AutoZoomViewportPos значение ViewportX.GetMinPos()
1792 Вызывает ViewportX.ScrollAtPos(AutoZoomViewportPos)
1794 Записывает в AutoZoomViewportSize значение ViewportX.GetSize()
1796 Если (AutoZoomViewportSize > 0.0f && ViewportX.GetMaxValue() - ViewportX.GetMinValue() > 0)
1799   Объявляет — float DX = ViewportX.GetMaxPos() - ViewportX.GetMinPos();
1802   Цикл с условием — while (DX < AutoZoomViewportSize)
1804     Объявляет — const float OldScale = ViewportX.GetScale();
1805     Вызывает ViewportX.RelativeZoomWithFixedOffset(+0.1f, 0.0f)
1806     Вызывает ViewportX.ScrollAtPos(AutoZoomViewportPos)
1807     Записывает в DX значение ViewportX.GetMaxPos() - ViewportX.GetMinPos()
1808     Если (OldScale == ViewportX.GetScale())
1810       Выходит из ближайшего цикла или switch — break;
1815   Цикл с условием — while (DX > AutoZoomViewportSize)
1817     Объявляет — const float OldScale = ViewportX.GetScale();
1818     Вызывает ViewportX.RelativeZoomWithFixedOffset(-0.1f, 0.0f)
1819     Вызывает ViewportX.ScrollAtPos(AutoZoomViewportPos)
1820     Записывает в DX значение ViewportX.GetMaxPos() - ViewportX.GetMinPos()
1821     Если (OldScale == ViewportX.GetScale())
1823       Выходит из ближайшего цикла или switch — break;
1828 Записывает в AutoZoomViewportScale значение ViewportX.GetScale()
1830 Вызывает UpdateHorizontalScrollBar()
1831 Записывает в bIsStateDirty значение true
```

<a id="sym-976386"></a>

## UE::Insights::NetworkingProfiler::SPacketView::BindCommands

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SPacketView.cpp, строка 1836 · function

```
void UE::Insights::NetworkingProfiler::SPacketView::BindCommands()
```

AST · строки 1836–1838

```
1837 Пустое тело функции.
```

<a id="sym-976387"></a>

## UE::Insights::NetworkingProfiler::SPacketView::HorizontalScrollBar_OnUserScrolled

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SPacketView.cpp, строка 1842 · function

```
void UE::Insights::NetworkingProfiler::SPacketView::HorizontalScrollBar_OnUserScrolled(float ScrollOffset)
```

AST · строки 1842–1847

```
1844 Объявляет — FAxisViewportInt32& ViewportX = Viewport.GetHorizontalAxisViewport();
1845 Вызывает ViewportX.OnUserScrolled(HorizontalScrollBar, ScrollOffset)
1846 Записывает в bIsStateDirty значение true
```

<a id="sym-976388"></a>

## UE::Insights::NetworkingProfiler::SPacketView::UpdateHorizontalScrollBar

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SPacketView.cpp, строка 1851 · function

```
void UE::Insights::NetworkingProfiler::SPacketView::UpdateHorizontalScrollBar()
```

AST · строки 1851–1855

```
1853 Объявляет — FAxisViewportInt32& ViewportX = Viewport.GetHorizontalAxisViewport();
1854 Вызывает ViewportX.UpdateScrollBar(HorizontalScrollBar)
```

<a id="sym-976389"></a>

## UE::Insights::NetworkingProfiler::SPacketView::ZoomHorizontally

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SPacketView.cpp, строка 1859 · function

```
void UE::Insights::NetworkingProfiler::SPacketView::ZoomHorizontally(const float Delta,const float X)
```

AST · строки 1859–1866

```
1861 Объявляет — FAxisViewportInt32& ViewportX = Viewport.GetHorizontalAxisViewport();
1862 Вызывает ViewportX.RelativeZoomWithFixedOffset(Delta, X)
1863 Вызывает ViewportX.ScrollAtValue(ViewportX.GetValueAtPos(ViewportX.GetPos()))
1864 Вызывает UpdateHorizontalScrollBar()
1865 Записывает в bIsStateDirty значение true
```

<a id="sym-976390"></a>

## UE::Insights::NetworkingProfiler::FNetworkPacketSampleRef::FNetworkPacketSampleRef

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SPacketView.h, строка 38 · function

```
UE::Insights::NetworkingProfiler::FNetworkPacketSampleRef::FNetworkPacketSampleRef()
```

AST · строки 38–41

```
39 Инициализирует — : Series(), Sample()
40 Пустое тело функции.
```

<a id="sym-976391"></a>

## UE::Insights::NetworkingProfiler::FNetworkPacketSampleRef::FNetworkPacketSampleRef

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SPacketView.h, строка 43 · function

```
UE::Insights::NetworkingProfiler::FNetworkPacketSampleRef::FNetworkPacketSampleRef(TSharedPtr<FNetworkPacketSeries> InSeries,TSharedPtr<FNetworkPacketAggregatedSample> InSample)
```

AST · строки 43–46

```
44 Инициализирует — : Series(InSeries), Sample(InSample)
45 Пустое тело функции.
```

<a id="sym-976392"></a>

## UE::Insights::NetworkingProfiler::FNetworkPacketSampleRef::FNetworkPacketSampleRef

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SPacketView.h, строка 48 · function

```
UE::Insights::NetworkingProfiler::FNetworkPacketSampleRef::FNetworkPacketSampleRef(const FNetworkPacketSampleRef & Other)
```

AST · строки 48–51

```
49 Инициализирует — : Series(Other.Series), Sample(Other.Sample)
50 Пустое тело функции.
```

<a id="sym-976393"></a>

## UE::Insights::NetworkingProfiler::FNetworkPacketSampleRef::operator =

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SPacketView.h, строка 53 · function

```
FNetworkPacketSampleRef & UE::Insights::NetworkingProfiler::FNetworkPacketSampleRef::operator =(const FNetworkPacketSampleRef & Other)
```

Границы Ctags · строки 53–58

```
55 Записывает в Series значение Other.Series
56 Записывает в Sample значение Other.Sample
57 Возвращает *this
```

<a id="sym-976394"></a>

## UE::Insights::NetworkingProfiler::FNetworkPacketSampleRef::Reset

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SPacketView.h, строка 60 · function

```
void UE::Insights::NetworkingProfiler::FNetworkPacketSampleRef::Reset()
```

AST · строки 60–64

```
62 Вызывает Series.Reset()
63 Вызывает Sample.Reset()
```

<a id="sym-976395"></a>

## UE::Insights::NetworkingProfiler::FNetworkPacketSampleRef::IsValid

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SPacketView.h, строка 66 · function

```
bool UE::Insights::NetworkingProfiler::FNetworkPacketSampleRef::IsValid() const
```

AST · строки 66–69

```
68 Возвращает Series.IsValid() && Sample.IsValid()
```

<a id="sym-976396"></a>

## UE::Insights::NetworkingProfiler::FNetworkPacketSampleRef::Equals

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SPacketView.h, строка 71 · function

```
bool UE::Insights::NetworkingProfiler::FNetworkPacketSampleRef::Equals(const FNetworkPacketSampleRef & Other) const
```

AST · строки 71–75

```
73 Возвращает Series == Other.Series && ((Sample == Other.Sample) || (Sample.IsValid() && Other.Sample.IsValid() && Sample->Equals(*Other.Sample)))
```

<a id="sym-976397"></a>

## UE::Insights::NetworkingProfiler::FNetworkPacketSampleRef::AreEquals

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SPacketView.h, строка 77 · function

```
bool UE::Insights::NetworkingProfiler::FNetworkPacketSampleRef::AreEquals(const FNetworkPacketSampleRef & A,const FNetworkPacketSampleRef & B)
```

Возвращает результат A.Equals с аргументами B. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 77–80

```
79 Возвращает A.Equals(B)
```

<a id="sym-976398"></a>

## UE::Insights::NetworkingProfiler::SPacketView::SPacketView

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SPacketView.h, строка 102 · prototype

```
UE::Insights::NetworkingProfiler::SPacketView::SPacketView()
```

[Разбор связанной реализации](symbols-0977.md#sym-976337)

Комментарий исходника

```
Default constructor.
```

<a id="sym-976399"></a>

## UE::Insights::NetworkingProfiler::SPacketView::~SPacketView

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SPacketView.h, строка 105 · prototype

```
UE::Insights::NetworkingProfiler::SPacketView::~SPacketView()
```

[Разбор связанной реализации](symbols-0977.md#sym-976338)

Комментарий исходника

```
Virtual destructor.
```

<a id="sym-976400"></a>

## UE::Insights::NetworkingProfiler::SPacketView::Reset

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SPacketView.h, строка 108 · prototype

```
void UE::Insights::NetworkingProfiler::SPacketView::Reset()
```

[Разбор связанной реализации](symbols-0977.md#sym-976339)

Комментарий исходника

```
Resets internal widget's data to the default one.
```

<a id="sym-976401"></a>

## UE::Insights::NetworkingProfiler::SPacketView::SetConnection

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SPacketView.h, строка 110 · prototype

```
void UE::Insights::NetworkingProfiler::SPacketView::SetConnection(uint32 GameInstanceIndex,uint32 ConnectionIndex,TraceServices::ENetProfilerConnectionMode ConnectionMode)
```

[Разбор связанной реализации](symbols-0977.md#sym-976340)

<a id="sym-976402"></a>

## UE::Insights::NetworkingProfiler::SPacketView::SLATE_BEGIN_ARGS

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SPacketView.h, строка 112 · function

```
UE::Insights::NetworkingProfiler::SPacketView::SLATE_BEGIN_ARGS(SPacketView)
```

Выполняет присваивание _Clipping из EWidgetClipping::ClipToBounds. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 112–115

```
114 Записывает в _Clipping значение EWidgetClipping::ClipToBounds
```

<a id="sym-976403"></a>

## UE::Insights::NetworkingProfiler::SPacketView::SLATE_END_ARGS

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SPacketView.h, строка 116 · prototype

```
UE::Insights::NetworkingProfiler::SPacketView::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-976404"></a>

## UE::Insights::NetworkingProfiler::SPacketView::Tick

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SPacketView.h, строка 126 · prototype

```
void UE::Insights::NetworkingProfiler::SPacketView::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-0977.md#sym-976342)

Комментарий исходника

```
Ticks this widget. Override in derived classes, but always call the parent implementation.
@param  AllottedGeometry The space allotted for this widget
@param  InCurrentTime  Current absolute real time
@param  InDeltaTime  Real time passed since last tick
```

<a id="sym-976405"></a>

## UE::Insights::NetworkingProfiler::SPacketView::OnPaint

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SPacketView.h, строка 128 · prototype

```
int32 UE::Insights::NetworkingProfiler::SPacketView::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

[Разбор связанной реализации](symbols-0977.md#sym-976359)

<a id="sym-976406"></a>

## UE::Insights::NetworkingProfiler::SPacketView::OnMouseButtonDown

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SPacketView.h, строка 130 · prototype

```
FReply UE::Insights::NetworkingProfiler::SPacketView::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0977.md#sym-976362)

<a id="sym-976407"></a>

## UE::Insights::NetworkingProfiler::SPacketView::OnMouseButtonUp

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SPacketView.h, строка 131 · prototype

```
FReply UE::Insights::NetworkingProfiler::SPacketView::OnMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0977.md#sym-976363)

<a id="sym-976408"></a>

## UE::Insights::NetworkingProfiler::SPacketView::OnMouseMove

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SPacketView.h, строка 132 · prototype

```
FReply UE::Insights::NetworkingProfiler::SPacketView::OnMouseMove(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0977.md#sym-976364)

<a id="sym-976409"></a>

## UE::Insights::NetworkingProfiler::SPacketView::OnMouseEnter

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SPacketView.h, строка 133 · prototype

```
void UE::Insights::NetworkingProfiler::SPacketView::OnMouseEnter(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0977.md#sym-976365)

<a id="sym-976410"></a>

## UE::Insights::NetworkingProfiler::SPacketView::OnMouseLeave

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SPacketView.h, строка 134 · prototype

```
void UE::Insights::NetworkingProfiler::SPacketView::OnMouseLeave(const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0977.md#sym-976366)

<a id="sym-976411"></a>

## UE::Insights::NetworkingProfiler::SPacketView::OnMouseWheel

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SPacketView.h, строка 135 · prototype

```
FReply UE::Insights::NetworkingProfiler::SPacketView::OnMouseWheel(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0977.md#sym-976367)

<a id="sym-976412"></a>

## UE::Insights::NetworkingProfiler::SPacketView::OnMouseButtonDoubleClick

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SPacketView.h, строка 136 · prototype

```
FReply UE::Insights::NetworkingProfiler::SPacketView::OnMouseButtonDoubleClick(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0977.md#sym-976368)

<a id="sym-976413"></a>

## UE::Insights::NetworkingProfiler::SPacketView::OnCursorQuery

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SPacketView.h, строка 138 · prototype

```
FCursorReply UE::Insights::NetworkingProfiler::SPacketView::OnCursorQuery(const FGeometry & MyGeometry,const FPointerEvent & CursorEvent) const
```

[Разбор связанной реализации](symbols-0977.md#sym-976369)

<a id="sym-976414"></a>

## UE::Insights::NetworkingProfiler::SPacketView::SupportsKeyboardFocus

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SPacketView.h, строка 140 · function

```
bool UE::Insights::NetworkingProfiler::SPacketView::SupportsKeyboardFocus() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 140–140

```
140 Возвращает true
```

<a id="sym-976415"></a>

## UE::Insights::NetworkingProfiler::SPacketView::OnKeyDown

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SPacketView.h, строка 141 · prototype

```
FReply UE::Insights::NetworkingProfiler::SPacketView::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

[Разбор связанной реализации](symbols-0977.md#sym-976370)

<a id="sym-976416"></a>

## UE::Insights::NetworkingProfiler::SPacketView::EnsurePacketIsVisible

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SPacketView.h, строка 144 · prototype

```
void UE::Insights::NetworkingProfiler::SPacketView::EnsurePacketIsVisible(const int InPacketIndex)
```

[Разбор связанной реализации](symbols-0977.md#sym-976371)

<a id="sym-976417"></a>

## UE::Insights::NetworkingProfiler::SPacketView::SetSelectedPacket

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SPacketView.h, строка 145 · prototype

```
void UE::Insights::NetworkingProfiler::SPacketView::SetSelectedPacket(const int32 InPacketIndex)
```

[Разбор связанной реализации](symbols-0977.md#sym-976372)

<a id="sym-976418"></a>

## UE::Insights::NetworkingProfiler::SPacketView::SelectPacketBySequenceNumber

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SPacketView.h, строка 146 · prototype

```
void UE::Insights::NetworkingProfiler::SPacketView::SelectPacketBySequenceNumber(const uint32 InSequenceNumber)
```

[Разбор связанной реализации](symbols-0977.md#sym-976373)

<a id="sym-976419"></a>

## UE::Insights::NetworkingProfiler::SPacketView::SelectPreviousPacket

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SPacketView.h, строка 147 · prototype

```
void UE::Insights::NetworkingProfiler::SPacketView::SelectPreviousPacket()
```

[Разбор связанной реализации](symbols-0977.md#sym-976374)

<a id="sym-976420"></a>

## UE::Insights::NetworkingProfiler::SPacketView::SelectNextPacket

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SPacketView.h, строка 148 · prototype

```
void UE::Insights::NetworkingProfiler::SPacketView::SelectNextPacket()
```

[Разбор связанной реализации](symbols-0977.md#sym-976375)

<a id="sym-976421"></a>

## UE::Insights::NetworkingProfiler::SPacketView::ExtendLeftSideOfSelectedInterval

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SPacketView.h, строка 149 · prototype

```
void UE::Insights::NetworkingProfiler::SPacketView::ExtendLeftSideOfSelectedInterval()
```

[Разбор связанной реализации](symbols-0977.md#sym-976376)

<a id="sym-976422"></a>

## UE::Insights::NetworkingProfiler::SPacketView::ShrinkLeftSideOfSelectedInterval

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SPacketView.h, строка 150 · prototype

```
void UE::Insights::NetworkingProfiler::SPacketView::ShrinkLeftSideOfSelectedInterval()
```

[Разбор связанной реализации](symbols-0977.md#sym-976377)

<a id="sym-976423"></a>

## UE::Insights::NetworkingProfiler::SPacketView::ExtendRightSideOfSelectedInterval

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SPacketView.h, строка 151 · prototype

```
void UE::Insights::NetworkingProfiler::SPacketView::ExtendRightSideOfSelectedInterval()
```

[Разбор связанной реализации](symbols-0977.md#sym-976378)

<a id="sym-976424"></a>

## UE::Insights::NetworkingProfiler::SPacketView::ShrinkRightSideOfSelectedInterval

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SPacketView.h, строка 152 · prototype

```
void UE::Insights::NetworkingProfiler::SPacketView::ShrinkRightSideOfSelectedInterval()
```

[Разбор связанной реализации](symbols-0977.md#sym-976379)

<a id="sym-976425"></a>

## UE::Insights::NetworkingProfiler::SPacketView::InvalidateState

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SPacketView.h, строка 154 · function

```
void UE::Insights::NetworkingProfiler::SPacketView::InvalidateState()
```

Выполняет присваивание bIsStateDirty из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 154–154

```
154 Записывает в bIsStateDirty значение true
```

<a id="sym-976426"></a>

## UE::Insights::NetworkingProfiler::SPacketView::UpdateSelectedSample

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SPacketView.h, строка 157 · prototype

```
void UE::Insights::NetworkingProfiler::SPacketView::UpdateSelectedSample()
```

[Разбор связанной реализации](symbols-0977.md#sym-976380)

<a id="sym-976427"></a>

## UE::Insights::NetworkingProfiler::SPacketView::IsConnectionValid

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SPacketView.h, строка 159 · prototype

```
bool UE::Insights::NetworkingProfiler::SPacketView::IsConnectionValid(const TraceServices::INetProfilerProvider & NetProfilerProvider,const uint32 InGameInstanceIndex,const uint32 InConnectionIndex,const TraceServices::ENetProfilerConnectionMode InConnectionMode)
```

[Разбор связанной реализации](symbols-0977.md#sym-976343)

<a id="sym-976428"></a>

## UE::Insights::NetworkingProfiler::SPacketView::UpdateState

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SPacketView.h, строка 160 · prototype

```
void UE::Insights::NetworkingProfiler::SPacketView::UpdateState()
```

[Разбор связанной реализации](symbols-0977.md#sym-976345)

<a id="sym-976429"></a>

## UE::Insights::NetworkingProfiler::SPacketView::DrawHorizontalAxisGrid

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SPacketView.h, строка 162 · prototype

```
void UE::Insights::NetworkingProfiler::SPacketView::DrawHorizontalAxisGrid(FDrawContext & DrawContext,const FSlateBrush * Brush,const FSlateFontInfo & Font) const
```

[Разбор связанной реализации](symbols-0977.md#sym-976361)

<a id="sym-976430"></a>

## UE::Insights::NetworkingProfiler::SPacketView::DrawVerticalAxisGrid

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SPacketView.h, строка 163 · prototype

```
void UE::Insights::NetworkingProfiler::SPacketView::DrawVerticalAxisGrid(FDrawContext & DrawContext,const FSlateBrush * Brush,const FSlateFontInfo & Font) const
```

[Разбор связанной реализации](symbols-0977.md#sym-976360)

<a id="sym-976431"></a>

## UE::Insights::NetworkingProfiler::SPacketView::GetSample

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SPacketView.h, строка 165 · prototype

```
FNetworkPacketSampleRef UE::Insights::NetworkingProfiler::SPacketView::GetSample(const int32 InPacketIndex)
```

[Разбор связанной реализации](symbols-0977.md#sym-976349)

<a id="sym-976432"></a>

## UE::Insights::NetworkingProfiler::SPacketView::GetSampleAtMousePosition

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SPacketView.h, строка 166 · prototype

```
FNetworkPacketSampleRef UE::Insights::NetworkingProfiler::SPacketView::GetSampleAtMousePosition(double X,double Y)
```

[Разбор связанной реализации](symbols-0977.md#sym-976354)

<a id="sym-976433"></a>

## UE::Insights::NetworkingProfiler::SPacketView::SelectSampleAtMousePosition

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SPacketView.h, строка 167 · prototype

```
void UE::Insights::NetworkingProfiler::SPacketView::SelectSampleAtMousePosition(double X,double Y,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0977.md#sym-976355)

<a id="sym-976434"></a>

## UE::Insights::NetworkingProfiler::SPacketView::OnSelectionChanged

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SPacketView.h, строка 168 · prototype

```
void UE::Insights::NetworkingProfiler::SPacketView::OnSelectionChanged()
```

[Разбор связанной реализации](symbols-0977.md#sym-976356)

<a id="sym-976435"></a>

## UE::Insights::NetworkingProfiler::SPacketView::ShowContextMenu

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SPacketView.h, строка 170 · prototype

```
void UE::Insights::NetworkingProfiler::SPacketView::ShowContextMenu(const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0977.md#sym-976381)

<a id="sym-976436"></a>

## UE::Insights::NetworkingProfiler::SPacketView::ContextMenu_AutoZoom_Execute

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SPacketView.h, строка 172 · prototype

```
void UE::Insights::NetworkingProfiler::SPacketView::ContextMenu_AutoZoom_Execute()
```

[Разбор связанной реализации](symbols-0977.md#sym-976382)

<a id="sym-976437"></a>

## UE::Insights::NetworkingProfiler::SPacketView::ContextMenu_AutoZoom_CanExecute

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SPacketView.h, строка 173 · prototype

```
bool UE::Insights::NetworkingProfiler::SPacketView::ContextMenu_AutoZoom_CanExecute()
```

[Разбор связанной реализации](symbols-0977.md#sym-976383)

<a id="sym-976438"></a>

## UE::Insights::NetworkingProfiler::SPacketView::ContextMenu_AutoZoom_IsChecked

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SPacketView.h, строка 174 · prototype

```
bool UE::Insights::NetworkingProfiler::SPacketView::ContextMenu_AutoZoom_IsChecked()
```

[Разбор связанной реализации](symbols-0977.md#sym-976384)

<a id="sym-976439"></a>

## UE::Insights::NetworkingProfiler::SPacketView::AutoZoom

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SPacketView.h, строка 175 · prototype

```
void UE::Insights::NetworkingProfiler::SPacketView::AutoZoom()
```

[Разбор связанной реализации](symbols-0977.md#sym-976385)

<a id="sym-976440"></a>

## UE::Insights::NetworkingProfiler::SPacketView::BindCommands

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SPacketView.h, строка 178 · prototype

```
void UE::Insights::NetworkingProfiler::SPacketView::BindCommands()
```

[Разбор связанной реализации](symbols-0977.md#sym-976386)

Комментарий исходника

```
Binds our UI commands to delegates.
```

<a id="sym-976441"></a>

## UE::Insights::NetworkingProfiler::SPacketView::HorizontalScrollBar_OnUserScrolled

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SPacketView.h, строка 184 · prototype

```
void UE::Insights::NetworkingProfiler::SPacketView::HorizontalScrollBar_OnUserScrolled(float ScrollOffset)
```

[Разбор связанной реализации](symbols-0977.md#sym-976387)

Комментарий исходника

```
Called when the user scrolls the horizontal scrollbar.
@param ScrollOffset Scroll offset as a fraction between 0 and 1.
```

<a id="sym-976442"></a>

## UE::Insights::NetworkingProfiler::SPacketView::UpdateHorizontalScrollBar

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SPacketView.h, строка 185 · prototype

```
void UE::Insights::NetworkingProfiler::SPacketView::UpdateHorizontalScrollBar()
```

[Разбор связанной реализации](symbols-0977.md#sym-976388)

<a id="sym-976443"></a>

## UE::Insights::NetworkingProfiler::SPacketView::ZoomHorizontally

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SPacketView.h, строка 187 · prototype

```
void UE::Insights::NetworkingProfiler::SPacketView::ZoomHorizontally(const float Delta,const float X)
```

[Разбор связанной реализации](symbols-0977.md#sym-976389)

<a id="sym-976444"></a>

## UE::Insights::NetworkingProfiler::SPacketView::UpdateSelectedTimeSpan

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SPacketView.h, строка 190 · prototype

```
void UE::Insights::NetworkingProfiler::SPacketView::UpdateSelectedTimeSpan()
```

[Разбор связанной реализации](symbols-0977.md#sym-976351)

<a id="sym-976445"></a>

## UE::Insights::ObjectProfiler::FAssetInfoProvider::FAssetInfoProvider

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/AssetInfoProvider.cpp, строка 19 · function

```
UE::Insights::ObjectProfiler::FAssetInfoProvider::FAssetInfoProvider()
```

Передаёт управление InitCategories без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 19–22

```
21 Вызывает InitCategories()
```

<a id="sym-976446"></a>

## UE::Insights::ObjectProfiler::FAssetInfoProvider::~FAssetInfoProvider

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/AssetInfoProvider.cpp, строка 26 · function

```
UE::Insights::ObjectProfiler::FAssetInfoProvider::~FAssetInfoProvider()
```

Передаёт управление ReleaseCategories без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 26–29

```
28 Вызывает ReleaseCategories()
```

<a id="sym-976447"></a>

## UE::Insights::ObjectProfiler::FAssetInfoProvider::AddCategory

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/AssetInfoProvider.cpp, строка 33 · function

```
FAssetInfoProvider::FAssetInfoCategory * UE::Insights::ObjectProfiler::FAssetInfoProvider::AddCategory(const FAssetInfoCategory * InParentCategory,const FName & InClassName,const FText & InDisplayName,const FLinearColor & InColor,const FSlateBrush * InIcon)
```

AST · строки 33–59

```
40 Объявляет — FAssetInfoCategory* Category = new FAssetInfoCategory();
42 Записывает в Category->ClassName значение InClassName
43 Записывает в Category->DisplayName значение InDisplayName
45 Записывает в Category->Color значение InColor
46 Если (InColor.A == 0.0f)
48   Объявляет — uint32 Seed = InParentCategory ? GetTypeHash(InParentCategory->GetClassName()) : 0;
49   Записывает в Category->Color значение FLinearColor(static_cast<float>(Seed % 3600) / 10.0f, 0.7f, 1.0f, 1.0f).HSVToLinearRGB()
52 Записывает в Category->Icon значение InIcon ? InIcon : InParentCategory ? InParentCategory->GetIcon() : nullptr
53 Записывает в Category->ParentCategory значение InParentCategory
55 Вызывает Categories.Add(Category)
56 Вызывает Classes.Add(InClassName, Category)
58 Возвращает Category
```

<a id="sym-976448"></a>

## UE::Insights::ObjectProfiler::FAssetInfoProvider::AddCategory

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/AssetInfoProvider.cpp, строка 63 · function

```
FAssetInfoProvider::FAssetInfoCategory * UE::Insights::ObjectProfiler::FAssetInfoProvider::AddCategory(const UTF8CHAR * InParentCategoryClassName,const UTF8CHAR * InCategoryClassName,const UTF8CHAR * InCategoryDisplayName,FColor InCategoryColor,const UTF8CHAR * InCategoryIcon)
```

AST · строки 63–82

```
70 Объявляет — const FAssetInfoCategory* ParentCategory = nullptr;
71 Если (InParentCategoryClassName)
73   Записывает в ParentCategory значение Classes.FindRef(FName(InParentCategoryClassName))
74   Если (!ParentCategory)
76     Вызывает UE_LOGF(LogObjectProfiler, Warning, "[Obj] Unknown parent category (%s) -- when adding class (%s) and category (%s)!", InParentCategoryClassName, InCategoryClassName, InCategoryDisplayName)
80 Объявляет — const FSlateBrush* IconBrush = InCategoryIcon ? FInsightsStyle::GetBrush(FName(InCategoryIcon)) : nullptr;
81 Возвращает AddCategory(ParentCategory, FName(InCategoryClassName), FText::FromString(InCategoryDisplayName), InCategoryColor, IconBrush)
```

<a id="sym-976449"></a>

## UE::Insights::ObjectProfiler::FAssetInfoProvider::AddCategory

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/AssetInfoProvider.cpp, строка 86 · function

```
FAssetInfoProvider::FAssetInfoCategory * UE::Insights::ObjectProfiler::FAssetInfoProvider::AddCategory(const ANSICHAR * InParentCategoryClassName,const ANSICHAR * InCategoryClassName,const ANSICHAR * InCategoryDisplayName,FColor InCategoryColor,const ANSICHAR * InCategoryIcon)
```

AST · строки 86–105

```
93 Объявляет — const FAssetInfoCategory* ParentCategory = nullptr;
94 Если (InParentCategoryClassName)
96   Записывает в ParentCategory значение Classes.FindRef(FName(InParentCategoryClassName))
97   Если (!ParentCategory)
99     Вызывает UE_LOGF(LogObjectProfiler, Warning, "[Obj] Unknown parent category (%s) -- when adding class (%s) and category (%s)!", InParentCategoryClassName, InCategoryClassName, InCategoryDisplayName)
103 Объявляет — const FSlateBrush* IconBrush = InCategoryIcon ? FInsightsStyle::GetBrush(FName(InCategoryIcon)) : nullptr;
104 Возвращает AddCategory(ParentCategory, FName(InCategoryClassName), FText::FromString(InCategoryDisplayName), InCategoryColor, IconBrush)
```

<a id="sym-976450"></a>

## UE::Insights::ObjectProfiler::FAssetInfoProvider::AddClass

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/AssetInfoProvider.cpp, строка 109 · function

```
void UE::Insights::ObjectProfiler::FAssetInfoProvider::AddClass(const FAssetInfoProvider::FAssetInfoCategory * InCategory,const FName & InClassName)
```

Передаёт управление Classes.Add с аргументами InClassName, InCategory. Сам вызов записан как отдельная инструкция.

AST · строки 109–112

```
111 Вызывает Classes.Add(InClassName, InCategory)
```

<a id="sym-976451"></a>

## UE::Insights::ObjectProfiler::FAssetInfoProvider::AddClass

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/AssetInfoProvider.cpp, строка 116 · function

```
void UE::Insights::ObjectProfiler::FAssetInfoProvider::AddClass(const UTF8CHAR * InCategoryClassName,const UTF8CHAR * InClassName)
```

AST · строки 116–128

```
118 Объявляет — const FAssetInfoCategory* Category = Classes.FindRef(FName(InCategoryClassName));
119 Если (Category)
121   Вызывает Classes.Add(FName(InClassName), Category)
123 Иначе
125   Вызывает UE_LOGF(LogObjectProfiler, Warning, "[Obj] Unknown category (%s) -- when adding class (%s)!", InCategoryClassName, InClassName)
```

<a id="sym-976452"></a>

## UE::Insights::ObjectProfiler::FAssetInfoProvider::AddClass

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/AssetInfoProvider.cpp, строка 132 · function

```
void UE::Insights::ObjectProfiler::FAssetInfoProvider::AddClass(const ANSICHAR * InCategoryClassName,const ANSICHAR * InClassName)
```

AST · строки 132–144

```
134 Объявляет — const FAssetInfoCategory* Category = Classes.FindRef(FName(InCategoryClassName));
135 Если (Category)
137   Вызывает Classes.Add(FName(InClassName), Category)
139 Иначе
141   Вызывает UE_LOGF(LogObjectProfiler, Warning, "[Obj] Unknown category (%s) -- when adding class (%s)!", InCategoryClassName, InClassName)
```

<a id="sym-976453"></a>

## UE::Insights::ObjectProfiler::FAssetInfoProvider::InitCategories

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/AssetInfoProvider.cpp, строка 148 · function

```
void UE::Insights::ObjectProfiler::FAssetInfoProvider::InitCategories()
```

AST · строки 148–361

```
150 Записывает в DefaultCategory.Color значение FLinearColor(0.9f, 0.6f, 0.2f, 1.0f)
152 Вызывает AddCategory(nullptr, "Actor", "Actor", FColor::Green, "Icons.AActor.TreeItem")
153 Вызывает AddCategory(nullptr, "ActorComponent", "Actor Component", FColor::Green, "Icons.AActor.TreeItem")
155 Вызывает AddCategory(nullptr, "AI", "Artificial Intelligence", FColor::White, nullptr)
156 Вызывает AddClass("AI", "LearningAgentsNeuralNetwork")
158 Вызывает AddCategory(nullptr, "Animation", "Animation", FColor(80, 123, 72), nullptr)
159 Вызывает AddClass("Animation", "AnimBoneCompressionSettings")
160 Вызывает AddClass("Animation", "AnimCurveCompressionSettings")
161 Вызывает AddClass("Animation", "VariableFrameStrippingSettings")
162 Вызывает AddClass("Animation", "AnimInstance")
163 Вызывает AddClass("Animation", "AnimationAsset")
165 Вызывает AddCategory(nullptr, "Audio", "Audio", FColor(128, 255, 128), nullptr)
166 Вызывает AddClass("Audio", "SoundBase")
167 Вызывает AddCategory("Audio", "MetaSoundSource", "MetaSound Source", FColor(64, 255, 64), nullptr)
168 Вызывает AddCategory("Audio", "SoundWave", "Sound Wave", FColor(128, 255, 64), nullptr)
169 Вызывает AddCategory("Audio", "SoundAttenuation", "Sound Attenuation", FColor(64, 255, 128), nullptr)
171 Вызывает AddCategory(nullptr, "Basic", "Basic", FColor::White, nullptr)
173 Вызывает AddCategory(nullptr, "Blueprint", "Blueprint", FColor(63, 127, 255), nullptr)
174 Вызывает AddCategory("Blueprint", "BlueprintGeneratedClass", "Blueprint Generated Class", FColor(133, 173, 255), nullptr)
175 Вызывает AddCategory("Blueprint", "CompiledBlueprintClass", "Compiled Blueprint Class", FColor(133, 173, 255), nullptr)
177 Вызывает AddCategory(nullptr, "BodySetup", "Body Setup", FColor::White, nullptr)
178 Вызывает AddCategory(nullptr, "Cinematics", "Cinematics", FColor::White, nullptr)
179 Вызывает AddCategory(nullptr, "Engine", "Engine", FColor::White, nullptr)
180 Вызывает AddCategory(nullptr, "Foliage", "Foliage", FColor::White, nullptr)
182 Вызывает AddCategory(nullptr, "Font", "Font", FColor::White, nullptr)
183 Вызывает AddCategory("Font", "FontFace", "FontFace", FColor::White, nullptr)
185 Вызывает AddCategory(nullptr, "Mass", "Mass", FColor::White, nullptr)
186 Вызывает AddClass("Mass", "MassProcessor")
187 Вызывает AddClass("Mass", "MassEntitySubsystem")
188 Вызывает AddClass("Mass", "MassEntitySettings")
190 Вызывает AddCategory(nullptr, "FX", "FX", FColor::White, nullptr)
191 Вызывает AddCategory("FX", "ParticleSystem", "Particle System", FColor::White, nullptr)
192 Вызывает AddCategory("FX", "Niagara", "Niagara", FColor::White, nullptr)
193 Вызывает AddClass("Niagara", "NiagaraScript")
194 Вызывает AddClass("Niagara", "NiagaraSystem")
195 Вызывает AddClass("Niagara", "NiagaraEmitter")
196 Вызывает AddClass("Niagara", "NiagaraRendererProperties")
197 Вызывает AddClass("Niagara", "NiagaraParameterCollection")
198 Вызывает AddClass("Niagara", "NiagaraNotifyOnChanged")
199 Вызывает AddClass("Niagara", "NiagaraDataChannelAsset")
201 Вызывает AddCategory(nullptr, "Gameplay", "Gameplay", FColor::White, nullptr)
202 Вызывает AddClass("Gameplay", "GameplayAbility")
203 Вызывает AddClass("Gameplay", "GameplayEffect")
204 Вызывает AddClass("Gameplay", "GameplayTagsManager")
205 Вызывает AddClass("Gameplay", "GameplayTagsList")
206 Вызывает AddClass("Gameplay", "GameplayTagsSettings")
207 Вызывает AddClass("Gameplay", "RestrictedGameplayTagsList")
208 Вызывает AddClass("Gameplay", "EditableGameplayTagQuery")
209 Вызывает AddClass("Gameplay", "EditableGameplayTagQueryExpression")
211 Вызывает AddCategory(nullptr, "Input", "Input", FColor::White, nullptr)
213 Вызывает AddCategory(nullptr, "Material", "Material", FColor(0, 172, 172), "Icons.UMaterial.TreeItem")
214 Вызывает AddClass("Material", "MaterialInterface")
215 Вызывает AddClass("Material", "MaterialExpression")
216 Вызывает AddClass("Material", "MaterialParameterCollection")
217 Вызывает AddCategory("Material", "MaterialFunction", "Material Function", FColor(0, 172, 172), nullptr)
218 Вызывает AddClass("MaterialFunction", "MaterialFunctionInterface")
219 Вызывает AddCategory("Material", "MaterialInstance", "Material Instance", FColor(0, 172, 172), nullptr)
220 Вызывает AddClass("MaterialInstance", "MaterialInstanceConstant")
221 Вызывает AddClass("MaterialInstance", "MaterialInstanceDynamic")
222 Вызывает AddClass("MaterialInstance", "LandscapeMaterialInstanceConstant")
224 Вызывает AddCategory(nullptr, "Media", "Media", FColor::White, nullptr)
225 Вызывает AddClass("Media", "MovieSceneSignedObject")
230 Вызывает AddCategory(nullptr, "Misc", "Miscellaneous", FColor::Red, nullptr)
232 Вызывает AddCategory("Misc", "Field", "Field", FColor::White, "Icons.UField.TreeItem")
233 Вызывает AddCategory("Misc", "Enum", "Enum", FColor::White, "Icons.UEnum.TreeItem")
234 Вызывает AddCategory("Misc", "Property", "Property", FColor::White, "Icons.UProperty.TreeItem")
235 Вызывает AddCategory("Misc", "Struct", "Struct", FColor::White, "Icons.UStruct.TreeItem")
236 Вызывает AddCategory("Misc", "Class", "Class", FColor::White, "Icons.UClass.TreeItem")
238 Вызывает AddCategory("Misc", "Curve", "Curve", FColor(100, 172, 172), nullptr)
239 Вызывает AddClass("Curve", "CurveBase")
240 Вызывает AddClass("Curve", "LinearColorRamp")
241 Вызывает AddClass("Curve", "CurveTable")
242 Вызывает AddClass("Curve", "CompositeCurveTable")
243 Вызывает AddClass("Curve", "CurveLinearColor")
244 Вызывает AddClass("Curve", "CurveFloat")
245 Вызывает AddClass("Curve", "CurveVector")
247 Вызывает AddCategory("Misc", "DeveloperSettings", "Developer Settings", FColor(64, 192, 255), nullptr)
248 Вызывает AddCategory("Misc", "DeletedObjectPlaceholder", "Deleted Object Placeholder", FColor::Red, nullptr)
249 Вызывает AddCategory("Misc", "DataAsset", "Data Asset", FColor(195, 28, 82), nullptr)
250 Вызывает AddCategory("Misc", "DataTable", "Data Table", FColor(102, 64, 192), nullptr)
251 Вызывает AddCategory("Misc", "DeviceProfile", "Device Profile", FColor::Cyan, nullptr)
252 Вызывает AddCategory("Misc", "EntityPrefab", "Entity Prefab", FColor(102, 64, 192), nullptr)
254 Вызывает AddCategory("Misc", "Function", "Function", FColor(64, 192, 64), "Icons.UFunction.TreeItem")
255 Вызывает AddCategory("Function", "DelegateFunction", "Delegate Function", FColor(64, 192, 64), nullptr)
257 Вызывает AddCategory("Misc", "Interface", "Interface", FColor(255, 192, 255), nullptr)
259 Вызывает AddCategory("Misc", "ScriptStruct", "Script Struct", FColor::Cyan, nullptr)
260 Вызывает AddClass("ScriptStruct", "PropertyBag")
262 Вызывает AddCategory("Misc", "Python", "Python", FColor::Green, nullptr)
263 Вызывает AddClass("Python", "PythonCallableForDelegate")
267 Вызывает AddCategory(nullptr, "SkeletalMesh", "Skeletal Mesh", FColor::White, "Icons.USkeletalMesh.TreeItem")
268 Вызывает AddCategory(nullptr, "StaticMesh", "Static Mesh", FColor::White, "Icons.UStaticMesh.TreeItem")
270 Вызывает AddCategory(nullptr, "NavCollision", "Collision System", FColor::White, nullptr)
271 Вызывает AddClass("NavCollision", "NavCollisionBase")
272 Вызывает AddClass("NavCollision", "NavCollisionBox")
273 Вызывает AddClass("NavCollision", "NavCollisionCylinder")
275 Вызывает AddCategory(nullptr, "Physics", "Physics", FColor(200, 162, 108), nullptr)
276 Вызывает AddClass("Physics", "PhysicalMaterialMask")
277 Вызывает AddClass("Physics", "PhysicsAsset")
279 Вызывает AddCategory(nullptr, "PCG", "PCG", FColor(0, 204, 172), nullptr)
280 Вызывает AddClass("PCG", "PCGGraphInterface")
281 Вызывает AddClass("PCG", "PCGData")
283 Вызывает AddCategory(nullptr, "RigVM", "RigVM", FColor(192, 192, 255), nullptr)
284 Вызывает AddClass("RigVM", "RigVMActionStack")
285 Вызывает AddClass("RigVM", "RigVMBuildData")
286 Вызывает AddClass("RigVM", "RigVMCompiler")
287 Вызывает AddClass("RigVM", "RigVMController")
288 Вызывает AddClass("RigVM", "RigVMControllerSettings")
289 Вызывает AddClass("RigVM", "RigVMEditorAsset")
290 Вызывает AddClass("RigVM", "RigVMGraph")
291 Вызывает AddClass("RigVM", "RigVMInjectionInfo")
292 Вызывает AddClass("RigVM", "RigVMLink")
293 Вызывает AddClass("RigVM", "RigVMNode")
294 Вызывает AddClass("RigVM", "RigVMPin")
295 Вызывает AddClass("RigVM", "RigVMSchema")
296 Вызывает AddClass("RigVM", "RigVMUserWorkflowRegistry")
301 Вызывает AddCategory(nullptr, "Texture", "Texture", FColor(255, 64, 64), "Icons.UTexture.TreeItem")
302 Вызывает AddClass("Texture", "VirtualTextureAdapter")
303 Вызывает AddClass("Texture", "MaterialCacheVirtualTexture")
305 Вызывает AddCategory("Texture", "Texture2D", "Texture 2D", FColor(255, 64, 64), nullptr)
306 Вызывает AddClass("Texture2D", "CurveLinearColorAtlas")
307 Вызывает AddClass("Texture2D", "LightMapTexture2D")
308 Вызывает AddClass("Texture2D", "ShadowMapTexture2D")
309 Вызывает AddClass("Texture2D", "TextureLightProfile")
310 Вызывает AddClass("Texture2D", "LightMapVirtualTexture2D")
311 Вызывает AddClass("Texture2D", "MeshPaintVirtualTexture")
312 Вызывает AddClass("Texture2D", "RuntimeVirtualTextureStreamingProxy")
313 Вызывает AddClass("Texture2D", "VirtualTexture2D")
315 Вызывает AddCategory("Texture", "TextureRenderTarget", "Texture Render Target", FColor(255, 128, 64), nullptr)
316 Вызывает AddClass("TextureRenderTarget", "CanvasRenderTarget2D")
317 Вызывает AddClass("TextureRenderTarget", "TextureRenderTarget2D")
318 Вызывает AddClass("TextureRenderTarget", "TextureRenderTarget2DArray")
319 Вызывает AddClass("TextureRenderTarget", "TextureRenderTargetCube")
320 Вызывает AddClass("TextureRenderTarget", "TextureRenderTargetVolume")
322 Вызывает AddCategory("Texture", "Texture2DArray", "Texture 2D Array", FColor(255, 64, 64), nullptr)
323 Вызывает AddCategory("Texture", "Texture2DDynamic", "Texture 2D Dynamic", FColor(255, 64, 64), nullptr)
324 Вызывает AddCategory("Texture", "TextureCube", "Texture Cube", FColor(255, 64, 128), nullptr)
325 Вызывает AddCategory("Texture", "TextureCubeArray", "Texture Cube Array", FColor(255, 64, 128), nullptr)
326 Вызывает AddCategory("Texture", "VolumeTexture", "Volume Texture", FColor(255, 64, 128), nullptr)
327 Вызывает AddCategory("Texture", "SparseVolumeTexture", "Sparse Volume Texture", FColor(255, 64, 128), nullptr)
328 Вызывает AddCategory("Texture", "TextureLODSettings", "Texture LOD Settings", FColor(255, 64, 64), nullptr)
333 Вызывает AddCategory(nullptr, "UI", "User Interface", FColor::Cyan, nullptr)
335 Вызывает AddCategory("UI", "Visual", "Visual", FColor::Cyan, nullptr)
336 Вызывает AddClass("Visual", "Widget")
337 Вызывает AddClass("Visual", "PanelSlot")
339 Вызывает AddClass("UI", "ToolMenus")
340 Вызывает AddClass("UI", "WidgetBlueprint")
341 Вызывает AddClass("UI", "WidgetBlueprintGeneratedClass")
342 Вызывает AddClass("UI", "EditorUtilityWidgetBlueprint")
346 Вызывает AddCategory(nullptr, "VectorField", "Vector Field", FColor(255, 128, 128), nullptr)
347 Вызывает AddClass("VectorField", "VectorFieldAnimated")
348 Вызывает AddClass("VectorField", "VectorFieldStatic")
350 Вызывает AddCategory(nullptr, "Verse", "Verse", FColor(255, 255, 64), nullptr)
351 Вызывает AddClass("Verse", "VerseDebugData")
352 Вызывает AddClass("Verse", "VerseDigest")
353 Вызывает AddClass("Verse", "VerseClass")
354 Вызывает AddClass("Verse", "VerseStruct")
355 Вызывает AddClass("Verse", "VersePersistentVarWeakMapKey")
356 Вызывает AddClass("Verse", "VerseMovableObjectBase")
357 Вызывает AddClass("Verse", "VerseAsset")
359 Вызывает AddCategory(nullptr, "World", "World", FColor(192, 208, 255), "Icons.UWorld.TreeItem")
360 Вызывает AddCategory(nullptr, "Level", "Level", FColor(246, 150, 0), "Icons.ULevel.TreeItem")
```

<a id="sym-976454"></a>

## UE::Insights::ObjectProfiler::FAssetInfoProvider::ReleaseCategories

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/AssetInfoProvider.cpp, строка 365 · function

```
void UE::Insights::ObjectProfiler::FAssetInfoProvider::ReleaseCategories()
```

AST · строки 365–373

```
367 Перебор — for (FAssetInfoCategory* Category : Categories)
369   Операция — delete Category
371 Вызывает Categories.Reset()
372 Вызывает Classes.Reset()
```

<a id="sym-976455"></a>

## UE::Insights::ObjectProfiler::FAssetInfoProvider::GetClassCategory

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/AssetInfoProvider.cpp, строка 377 · function

```
const IAssetInfoCategory & UE::Insights::ObjectProfiler::FAssetInfoProvider::GetClassCategory(const FName InClassName) const
```

Границы Ctags · строки 377–385

```
379 Объявляет — const FAssetInfoCategory* FoundCategory = Classes.FindRef(InClassName);
380 Если (FoundCategory)
382   Возвращает *FoundCategory
384 Возвращает DefaultCategory
```

<a id="sym-976456"></a>

## UE::Insights::ObjectProfiler::FAssetInfoProvider::GetObjectCategory

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/AssetInfoProvider.cpp, строка 389 · function

```
const IAssetInfoCategory & UE::Insights::ObjectProfiler::FAssetInfoProvider::GetObjectCategory(const FName InClassName,const TCHAR * InObjectName,const TCHAR * InObjectPath) const
```

Возвращает результат GetClassCategory с аргументами InClassName. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 389–392

```
391 Возвращает GetClassCategory(InClassName)
```

<a id="sym-976457"></a>

## UE::Insights::ObjectProfiler::FAssetInfoProvider::GetDisplayName

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/AssetInfoProvider.cpp, строка 396 · function

```
FText UE::Insights::ObjectProfiler::FAssetInfoProvider::GetDisplayName(const FAssetData & InAssetData,const FName InClassName) const
```

AST · строки 396–399

```
398 Возвращает GetClassCategory(InClassName).GetDisplayName()
```

<a id="sym-976458"></a>

## UE::Insights::ObjectProfiler::FAssetInfoProvider::GetColor

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/AssetInfoProvider.cpp, строка 403 · function

```
FLinearColor UE::Insights::ObjectProfiler::FAssetInfoProvider::GetColor(const FAssetData & InAssetData,const FName InClassName) const
```

AST · строки 403–406

```
405 Возвращает GetClassCategory(InClassName).GetColor()
```

<a id="sym-976459"></a>

## UE::Insights::ObjectProfiler::FAssetInfoProvider::GetIcon

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/AssetInfoProvider.cpp, строка 410 · function

```
const FSlateBrush * UE::Insights::ObjectProfiler::FAssetInfoProvider::GetIcon(const FAssetData & InAssetData,const FName InClassName) const
```

AST · строки 410–413

```
412 Возвращает GetClassCategory(InClassName).GetIcon()
```

<a id="sym-976460"></a>

## UE::Insights::ObjectProfiler::FAssetInfoProvider::GetThumbnail

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/AssetInfoProvider.cpp, строка 417 · function

```
const FSlateBrush * UE::Insights::ObjectProfiler::FAssetInfoProvider::GetThumbnail(const FAssetData & InAssetData,const FName InClassName) const
```

AST · строки 417–420

```
419 Возвращает GetClassCategory(InClassName).GetIcon()
```

<a id="sym-976461"></a>

## UE::Insights::ObjectProfiler::FAssetInfoProvider::FAssetInfoCategory::FAssetInfoCategory

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/AssetInfoProvider.h, строка 30 · function

```
UE::Insights::ObjectProfiler::FAssetInfoProvider::FAssetInfoCategory::FAssetInfoCategory()
```

AST · строки 30–30

```
30 Пустое тело функции.
```

<a id="sym-976462"></a>

## UE::Insights::ObjectProfiler::FAssetInfoProvider::FAssetInfoCategory::~FAssetInfoCategory

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/AssetInfoProvider.h, строка 31 · prototype

```
UE::Insights::ObjectProfiler::FAssetInfoProvider::FAssetInfoCategory::~FAssetInfoCategory()
```

Явное объявление · строки 31–31

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-976463"></a>

## UE::Insights::ObjectProfiler::FAssetInfoProvider::FAssetInfoCategory::GetId

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/AssetInfoProvider.h, строка 33 · function

```
uint32 UE::Insights::ObjectProfiler::FAssetInfoProvider::FAssetInfoCategory::GetId() const
```

AST · строки 33–33

```
33 Возвращает ClassName.GetComparisonIndex().ToUnstableInt()
```

<a id="sym-976464"></a>

## UE::Insights::ObjectProfiler::FAssetInfoProvider::FAssetInfoCategory::GetDisplayName

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/AssetInfoProvider.h, строка 34 · function

```
FText UE::Insights::ObjectProfiler::FAssetInfoProvider::FAssetInfoCategory::GetDisplayName() const
```

AST · строки 34–34

```
34 Возвращает DisplayName
```

<a id="sym-976465"></a>

## UE::Insights::ObjectProfiler::FAssetInfoProvider::FAssetInfoCategory::GetColor

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/AssetInfoProvider.h, строка 35 · function

```
FLinearColor UE::Insights::ObjectProfiler::FAssetInfoProvider::FAssetInfoCategory::GetColor() const
```

AST · строки 35–35

```
35 Возвращает Color
```

<a id="sym-976466"></a>

## UE::Insights::ObjectProfiler::FAssetInfoProvider::FAssetInfoCategory::GetIcon

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/AssetInfoProvider.h, строка 36 · function

```
const FSlateBrush * UE::Insights::ObjectProfiler::FAssetInfoProvider::FAssetInfoCategory::GetIcon() const
```

AST · строки 36–36

```
36 Возвращает Icon
```

<a id="sym-976467"></a>

## UE::Insights::ObjectProfiler::FAssetInfoProvider::FAssetInfoCategory::GetClassName

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/AssetInfoProvider.h, строка 38 · function

```
const FName & UE::Insights::ObjectProfiler::FAssetInfoProvider::FAssetInfoCategory::GetClassName() const
```

Границы Ctags · строки 38–38

```
38 Возвращает ClassName
```

<a id="sym-976468"></a>

## UE::Insights::ObjectProfiler::FAssetInfoProvider::FAssetInfoCategory::GetParentCategory

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/AssetInfoProvider.h, строка 39 · function

```
const FAssetInfoCategory * UE::Insights::ObjectProfiler::FAssetInfoProvider::FAssetInfoCategory::GetParentCategory() const
```

AST · строки 39–39

```
39 Возвращает ParentCategory
```

<a id="sym-976469"></a>

## UE::Insights::ObjectProfiler::FAssetInfoProvider::FAssetInfoProvider

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/AssetInfoProvider.h, строка 50 · prototype

```
UE::Insights::ObjectProfiler::FAssetInfoProvider::FAssetInfoProvider()
```

[Разбор связанной реализации](symbols-0977.md#sym-976445)

<a id="sym-976470"></a>

## UE::Insights::ObjectProfiler::FAssetInfoProvider::~FAssetInfoProvider

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/AssetInfoProvider.h, строка 51 · prototype

```
UE::Insights::ObjectProfiler::FAssetInfoProvider::~FAssetInfoProvider()
```

[Разбор связанной реализации](symbols-0977.md#sym-976446)

<a id="sym-976471"></a>

## UE::Insights::ObjectProfiler::FAssetInfoProvider::GetClassCategory

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/AssetInfoProvider.h, строка 53 · prototype

```
const IAssetInfoCategory & UE::Insights::ObjectProfiler::FAssetInfoProvider::GetClassCategory(const FName InClassName) const
```

[Разбор связанной реализации](symbols-0977.md#sym-976455)

<a id="sym-976472"></a>

## UE::Insights::ObjectProfiler::FAssetInfoProvider::GetObjectCategory

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/AssetInfoProvider.h, строка 54 · prototype

```
const IAssetInfoCategory & UE::Insights::ObjectProfiler::FAssetInfoProvider::GetObjectCategory(const FName InClassName,const TCHAR * InObjectName,const TCHAR * InObjectPath=nullptr) const
```

[Разбор связанной реализации](symbols-0977.md#sym-976456)

<a id="sym-976473"></a>

## UE::Insights::ObjectProfiler::FAssetInfoProvider::GetDisplayName

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/AssetInfoProvider.h, строка 56 · prototype

```
FText UE::Insights::ObjectProfiler::FAssetInfoProvider::GetDisplayName(const FAssetData & InAssetData,const FName InClassName) const
```

[Разбор связанной реализации](symbols-0977.md#sym-976457)

<a id="sym-976474"></a>

## UE::Insights::ObjectProfiler::FAssetInfoProvider::GetColor

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/AssetInfoProvider.h, строка 57 · prototype

```
FLinearColor UE::Insights::ObjectProfiler::FAssetInfoProvider::GetColor(const FAssetData & InAssetData,const FName InClassName) const
```

[Разбор связанной реализации](symbols-0977.md#sym-976458)

<a id="sym-976475"></a>

## UE::Insights::ObjectProfiler::FAssetInfoProvider::GetIcon

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/AssetInfoProvider.h, строка 58 · prototype

```
const FSlateBrush * UE::Insights::ObjectProfiler::FAssetInfoProvider::GetIcon(const FAssetData & InAssetData,const FName InClassName) const
```

[Разбор связанной реализации](symbols-0977.md#sym-976459)

<a id="sym-976476"></a>

## UE::Insights::ObjectProfiler::FAssetInfoProvider::GetThumbnail

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/AssetInfoProvider.h, строка 59 · prototype

```
const FSlateBrush * UE::Insights::ObjectProfiler::FAssetInfoProvider::GetThumbnail(const FAssetData & InAssetData,const FName InClassName) const
```

[Разбор связанной реализации](symbols-0977.md#sym-976460)

<a id="sym-976477"></a>

## UE::Insights::ObjectProfiler::FAssetInfoProvider::AddCategory

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/AssetInfoProvider.h, строка 62 · prototype

```
FAssetInfoCategory * UE::Insights::ObjectProfiler::FAssetInfoProvider::AddCategory(const FAssetInfoCategory * InParentCategory,const FName & InClassName,const FText & InDisplayName,const FLinearColor & InColor,const FSlateBrush * InIcon)
```

[Разбор связанной реализации](symbols-0977.md#sym-976447)

<a id="sym-976478"></a>

## UE::Insights::ObjectProfiler::FAssetInfoProvider::AddCategory

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/AssetInfoProvider.h, строка 69 · prototype

```
FAssetInfoCategory * UE::Insights::ObjectProfiler::FAssetInfoProvider::AddCategory(const UTF8CHAR * InParentCategoryClassName,const UTF8CHAR * InCategoryClassName,const UTF8CHAR * InCategoryDisplayName,FColor InCategoryColor,const UTF8CHAR * InCategoryIcon)
```

[Разбор связанной реализации](symbols-0977.md#sym-976448)

<a id="sym-976479"></a>

## UE::Insights::ObjectProfiler::FAssetInfoProvider::AddCategory

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/AssetInfoProvider.h, строка 76 · prototype

```
FAssetInfoCategory * UE::Insights::ObjectProfiler::FAssetInfoProvider::AddCategory(const ANSICHAR * InParentCategoryClassName,const ANSICHAR * InCategoryClassName,const ANSICHAR * InCategoryDisplayName,FColor InCategoryColor,const ANSICHAR * InCategoryIcon)
```

[Разбор связанной реализации](symbols-0977.md#sym-976449)

<a id="sym-976480"></a>

## UE::Insights::ObjectProfiler::FAssetInfoProvider::AddClass

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/AssetInfoProvider.h, строка 83 · prototype

```
void UE::Insights::ObjectProfiler::FAssetInfoProvider::AddClass(const FAssetInfoCategory * InCategory,const FName & InClassName)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 156](symbols-0977.md#sym-976453)

<a id="sym-976481"></a>

## UE::Insights::ObjectProfiler::FAssetInfoProvider::AddClass

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/AssetInfoProvider.h, строка 84 · prototype

```
void UE::Insights::ObjectProfiler::FAssetInfoProvider::AddClass(const UTF8CHAR * InCategoryClassName,const UTF8CHAR * InClassName)
```

[Разбор связанной реализации](symbols-0977.md#sym-976451)

<a id="sym-976482"></a>

## UE::Insights::ObjectProfiler::FAssetInfoProvider::AddClass

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/AssetInfoProvider.h, строка 85 · prototype

```
void UE::Insights::ObjectProfiler::FAssetInfoProvider::AddClass(const ANSICHAR * InCategoryClassName,const ANSICHAR * InClassName)
```

[Разбор связанной реализации](symbols-0977.md#sym-976452)

<a id="sym-976483"></a>

## UE::Insights::ObjectProfiler::FAssetInfoProvider::InitCategories

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/AssetInfoProvider.h, строка 87 · prototype

```
void UE::Insights::ObjectProfiler::FAssetInfoProvider::InitCategories()
```

[Разбор связанной реализации](symbols-0977.md#sym-976453)

<a id="sym-976484"></a>

## UE::Insights::ObjectProfiler::FAssetInfoProvider::ReleaseCategories

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/AssetInfoProvider.h, строка 88 · prototype

```
void UE::Insights::ObjectProfiler::FAssetInfoProvider::ReleaseCategories()
```

[Разбор связанной реализации](symbols-0977.md#sym-976454)

<a id="sym-976485"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/Common/ObjectToActorResolver.cpp, строка 29 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogObjectToActorResolver,Warning,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-976486"></a>

## UE::Insights::ObjectProfiler::FBuildPackageDependencyMapBuilder::FBuildPackageDependencyMapBuilder

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/Common/ObjectToActorResolver.cpp, строка 50 · function

```
UE::Insights::ObjectProfiler::FBuildPackageDependencyMapBuilder::FBuildPackageDependencyMapBuilder(TSoftObjectPtr<UWorld> InRootPackage,const TArray<FName> & InTargetPackageNames)
```

AST · строки 50–62

```
51 Инициализирует — : RootPackage(InRootPackage) , TargetPackageNames(InTargetPackageNames) , AssetRegistry(IAssetRegistry::GetChecked()) , NumTargetPackages(InTargetPackageNames.Num())
56 Вызывает TargetPackageActorInfos.SetNum(NumTargetPackages)
57 Вызывает TargetPackageIndices.Reserve(NumTargetPackages)
58 Цикл — for (int32 Index = 0; Index < NumTargetPackages; ++Index)
60   Вызывает TargetPackageIndices.Add(InTargetPackageNames[Index], Index)
```

<a id="sym-976487"></a>

## UE::Insights::ObjectProfiler::FBuildPackageDependencyMapBuilder::ScanChainForExternalActors

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/Common/ObjectToActorResolver.cpp, строка 64 · function

```
FActorScanResult UE::Insights::ObjectProfiler::FBuildPackageDependencyMapBuilder::ScanChainForExternalActors()
```

AST · строки 64–107

```
66 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(ScanChainForExternalActors)
68 Цикл — for (int32 ChainIndex = 1; ChainIndex < Stack.Num(); ++ChainIndex)
70   Объявляет — const FAssetIdentifier& Ident = Stack[ChainIndex].AssetId;
71   Объявляет — FDependencyChainActorInfo& ElemInfo = Stack[ChainIndex].ActorInfo;
72   Если (!EnumHasAnyFlags(ElemInfo.ScanState, EScanState::AssetRegistry))
75     Если (FNameBuilder(Ident.PackageName).ToView().Contains(ExternalActorsFolderName, ESearchCase::IgnoreCase))
77       Вызывает Assets.Reset()
78       Вызывает AssetRegistry.GetAssetsByPackageName(Ident.PackageName, Assets, true)
79       Перебор — for (const FAssetData& AssetData : Assets)
81         Объявляет — FSoftObjectPath ActorPath = AssetData.GetSoftObjectPath();
82         Объявляет — FGuid ActorGuid;
83         Ветка препроцессора — #if WITH_EDITOR
84           Если (const TUniquePtr<FWorldPartitionActorDesc> ActorDesc = FWorldPartitionActorDescUtils::GetActorDescriptorFromAssetData(AssetData))
87             Записывает в ActorGuid значение ActorDesc->GetGuid()
90         Объявляет — const int32 ActorIdx = InternActorInfo(FActorInfo(MoveTemp(ActorPath), MoveTemp(ActorGuid)));
91         Вызывает ElemInfo.Info.AddUnique(ActorIdx)
94     Обновляет ElemInfo.ScanState операцией |= с EScanState::AssetRegistry
96   Если (!ElemInfo.Info.IsEmpty())
98     Вызывает UE_LOGFMT(LogObjectToActorResolver, VeryVerbose, "Found {NumActors} external actor(s) at chain index {ChainIndex}, package {PackageName}", ElemInfo.Info.Num(), ChainIndex, Ident)
103     Возвращает { .SourceChainIndex = ChainIndex, .ActorRefs = ElemInfo.Info }
106 Возвращает {}
```

<a id="sym-976488"></a>

## UE::Insights::ObjectProfiler::FBuildPackageDependencyMapBuilder::ScanChainForInternalActors

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/Common/ObjectToActorResolver.cpp, строка 109 · function

```
FActorScanResult UE::Insights::ObjectProfiler::FBuildPackageDependencyMapBuilder::ScanChainForInternalActors()
```

AST · строки 109–181

```
111 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(ScanChainForInternalActors)
113 Цикл — for (int32 ChainIndex = 1; ChainIndex < Stack.Num(); ++ChainIndex)
115   Объявляет — const FAssetIdentifier& Ident = Stack[ChainIndex].AssetId;
116   Объявляет — FDependencyChainActorInfo& ElemInfo = Stack[ChainIndex].ActorInfo;
117   Если (!EnumHasAnyFlags(ElemInfo.ScanState, EScanState::ReferenceChainSearch))
119     Вызывает Assets.Reset()
120     Вызывает AssetRegistry.GetAssetsByPackageName(Ident.PackageName, Assets, true)
121     Вызывает AssetObjects.Reset()
122     Перебор — for (const FAssetData& AssetData : Assets)
124       Если (UObject* Obj = AssetData.FastGetAsset())
126         Вызывает AssetObjects.Add(Obj)
129     Вызывает UE_LOGFMT(LogObjectToActorResolver, Verbose, "Performing FReferenceChainSearch for package {PackageName} (chain index {ChainIndex}, {NumAssets} assets)", Ident.PackageName, ChainIndex, AssetObjects.Num())
134     Объявляет — FReferenceChainSearch Search(AssetObjects, EReferenceChainSearchMode::Default);
135     Объявляет — const int32 NumChains = Search.GetReferenceChains().Num();
136     Вызывает UE_LOGFMT(LogObjectToActorResolver, VeryVerbose, "FReferenceChainSearch completed: {NumChains} reference chains found", NumChains)
139     Перебор — for (const FReferenceChainSearch::FReferenceChain* RefChain : Search.GetReferenceChains())
143       Объявляет — bool bFoundWorld = false;
144       Цикл — for (int32 Node = RefChain->Num() - 1; Node >= 0; --Node)
146         Объявляет — const FReferenceChainSearch::FGraphNode* Link = RefChain->GetNode(Node);
147         Если (UObject* Obj = Link->ObjectInfo->TryResolveObject())
149           Если (!bFoundWorld)
151             Записывает в bFoundWorld значение (Obj == RootWorld)
152             Переходит к следующей итерации — continue;
154           Если (AActor* Actor = Cast<AActor>(Obj))
156             Объявляет — FSoftObjectPath ActorPath = Obj;
157             Объявляет — FGuid ActorGuid;
158             Ветка препроцессора — #if WITH_EDITOR
159               Записывает в ActorGuid значение Actor->GetActorGuid()
161             Объявляет — const int32 ActorIdx = InternActorInfo(FActorInfo(MoveTemp(ActorPath), MoveTemp(ActorGuid)));
162             Вызывает ElemInfo.Info.AddUnique(ActorIdx)
163             Выходит из ближайшего цикла или switch — break;
168     Обновляет ElemInfo.ScanState операцией |= с EScanState::ReferenceChainSearch
170   Если (!ElemInfo.Info.IsEmpty())
172     Вызывает UE_LOGFMT(LogObjectToActorResolver, VeryVerbose, "Found {NumActors} internal actor(s) at chain index {ChainIndex}, package {PackageName}", ElemInfo.Info.Num(), ChainIndex, Ident)
177     Возвращает { .SourceChainIndex = ChainIndex, .ActorRefs = ElemInfo.Info }
180 Возвращает {}
```

<a id="sym-976489"></a>

## UE::Insights::ObjectProfiler::FBuildPackageDependencyMapBuilder::ScanChainForActors

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/Common/ObjectToActorResolver.cpp, строка 183 · function

```
FActorScanResult UE::Insights::ObjectProfiler::FBuildPackageDependencyMapBuilder::ScanChainForActors()
```

AST · строки 183–194

```
185 Объявляет — FActorScanResult Result = ScanChainForExternalActors();
186 Если (Result.ActorRefs.IsEmpty() && GPerformInternalActorSearchDuringDFS)
188   Вызывает UE_LOGFMT(LogObjectToActorResolver, Verbose, "No external actors found, starting internal reference chain search (chain depth: {ChainDepth})", Stack.Num() - 1)
191   Записывает в Result значение ScanChainForInternalActors()
193 Возвращает Result
```

<a id="sym-976490"></a>

## UE::Insights::ObjectProfiler::FBuildPackageDependencyMapBuilder::InternActorInfo

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/Common/ObjectToActorResolver.cpp, строка 196 · function

```
int32 UE::Insights::ObjectProfiler::FBuildPackageDependencyMapBuilder::InternActorInfo(FActorInfo Info)
```

AST · строки 196–205

```
198 Если (const int32* Existing = ActorInfoToIndex.Find(Info))
200   Возвращает *Existing
202 Объявляет — const int32 Idx = ActorInfoPool.Add(Info);
203 Вызывает ActorInfoToIndex.Add(MoveTemp(Info), Idx)
204 Возвращает Idx
```

<a id="sym-976491"></a>

## UE::Insights::ObjectProfiler::FBuildPackageDependencyMapBuilder::TryExtractActorFromChain

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/Common/ObjectToActorResolver.cpp, строка 214 · function

```
TOptional<FActorInfo> UE::Insights::ObjectProfiler::FBuildPackageDependencyMapBuilder::TryExtractActorFromChain(const FReferenceChainSearch::FReferenceChain & RefChain,const UWorld * RootWorld)
```

AST · строки 214–250

```
216 Если (RefChain.Num() == 0)
218   Возвращает NullOpt
222 Объявляет — bool bFoundWorld = false;
223 Цикл — for (int32 Node = RefChain.Num() - 1; Node >= 0; --Node)
225   Объявляет — const FReferenceChainSearch::FGraphNode* Link = RefChain.GetNode(Node);
226   Объявляет — UObject* Obj = Link->ObjectInfo ? Link->ObjectInfo->TryResolveObject() : nullptr;
227   Если (!Obj)
229     Переходит к следующей итерации — continue;
232   Если (!bFoundWorld)
234     Записывает в bFoundWorld значение (Obj == RootWorld)
235     Переходит к следующей итерации — continue;
238   Если (const AActor* Actor = Cast<AActor>(Obj))
240     Объявляет — FSoftObjectPath ActorPath = Actor;
241     Объявляет — FGuid ActorGuid;
242     Ветка препроцессора — #if WITH_EDITOR
243       Записывает в ActorGuid значение Actor->GetActorGuid()
245     Возвращает FActorInfo(MoveTemp(ActorPath), MoveTemp(ActorGuid))
249 Возвращает NullOpt
```

<a id="sym-976492"></a>

## UE::Insights::ObjectProfiler::FBuildPackageDependencyMapBuilder::PerformBatchedReferenceChainSearch

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/Common/ObjectToActorResolver.cpp, строка 256 · function

```
void UE::Insights::ObjectProfiler::FBuildPackageDependencyMapBuilder::PerformBatchedReferenceChainSearch(TSet<int32> & TargetIndicesNeedingSearch)
```

AST · строки 256–387

```
258 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(PerformBatchedReferenceChainSearch)
260 Объявляет — const int32 InitialTargetsNeedingSearch = TargetIndicesNeedingSearch.Num();
263 Объявляет — TArray<UObject*> TargetPackageObjects;
264 Вызывает TargetPackageObjects.Reserve(TargetIndicesNeedingSearch.Num())
266 Объявляет — int32 NumPackagesNotFound = 0;
268 Перебор — for (int32 TargetIndex : TargetIndicesNeedingSearch)
271   Объявляет — const FName PackageName = TargetPackageNames[TargetIndex];
272   Если (UPackage* Package = FindObjectFast<UPackage>(nullptr, PackageName))
274     Вызывает TargetPackageObjects.Add(Package)
276   Иначе
278     Операция — ++NumPackagesNotFound
279     Вызывает UE_LOGFMT(LogObjectToActorResolver, Verbose, "Package not found for internal actor search: {PackageName}", PackageName)
285 Вызывает UE_CLOGFMT(NumPackagesNotFound > 0, LogObjectToActorResolver, Log, "Could not find {NumNotFound}/{NumTotal} package(s) for internal actor search", NumPackagesNotFound, TargetIndicesNeedingSearch.Num())
290 Если (TargetPackageObjects.IsEmpty())
292   Завершает вызов без значения
295 Объявляет — const EReferenceChainSearchMode SearchMode = static_cast<EReferenceChainSearchMode>(GReferenceChainSearchMode);
296 Вызывает UE_LOGFMT(LogObjectToActorResolver, Verbose, "Starting FReferenceChainSearch with {NumPackages} package object(s), search mode: {SearchMode}", TargetPackageObjects.Num(), GReferenceChainSearchMode)
301 Объявляет — FReferenceChainSearch Search(TargetPackageObjects, SearchMode);
302 Объявляет — const int32 NumChains = Search.GetReferenceChains().Num();
304 Вызывает UE_LOGFMT(LogObjectToActorResolver, VeryVerbose, "FReferenceChainSearch completed: {NumChains} reference chain(s) found", NumChains)
309 Объявляет — FScopedSlowTask ChainProcessingTask(static_cast<float>(NumChains), FText::FormatOrdered(NSLOCTEXT("ObjectToAssetResolver", "PerformBatchedReferenceChainSearch_SlowTask", "Processing {0} reference chains"), FText::AsNumber(NumChains)));
311 Вызывает ChainProcessingTask.MakeDialog(true)
313 Объявляет — int32 LastProgressUpdate = 0;
316 Цикл — for (auto RefChainIter = Search.GetReferenceChains().CreateConstIterator(); RefChainIter; ++RefChainIter)
318   Объявляет — const int32 ChainIndex = RefChainIter.GetIndex();
321   Если ((ChainIndex - LastProgressUpdate) >= 1000)
323     Объявляет — const float WorkDone = static_cast<float>(ChainIndex - LastProgressUpdate);
324     Вызывает ChainProcessingTask.EnterProgressFrame(WorkDone)
325     Записывает в LastProgressUpdate значение ChainIndex
328   Если (ChainProcessingTask.ShouldCancel())
330     Вызывает UE_LOGFMT(LogObjectToActorResolver, Warning, "Internal actor search cancelled by user")
331     Выходит из ближайшего цикла или switch — break;
334   Если (TargetIndicesNeedingSearch.IsEmpty())
336     Вызывает UE_LOGFMT(LogObjectToActorResolver, VeryVerbose, "Early termination: Found actors for all targets")
337     Выходит из ближайшего цикла или switch — break;
340   Объявляет — const FReferenceChainSearch::FReferenceChain* RefChain = *RefChainIter;
341   Если (!RefChain || RefChain->Num() == 0)
343     Переходит к следующей итерации — continue;
346   Объявляет — const FReferenceChainSearch::FGraphNode* TargetNode = RefChain->GetNode(0);
347   Если (!TargetNode || !TargetNode->ObjectInfo)
349     Переходит к следующей итерации — continue;
352   Объявляет — const FName TargetPackageName = TargetNode->ObjectInfo->GetName();
353   Объявляет — const int32* TargetPackageIndexPtr = TargetPackageIndices.Find(TargetPackageName);
354   Если (!TargetPackageIndexPtr)
356     Переходит к следующей итерации — continue;
360   Объявляет — const int32 TargetIndex = *TargetPackageIndexPtr;
361   Если (!TargetIndicesNeedingSearch.Contains(TargetIndex))
363     Переходит к следующей итерации — continue;
367   Если (TOptional<FActorInfo> ActorInfo = TryExtractActorFromChain(*RefChain, RootWorld))
369     Вызывает TargetPackageActorInfos[TargetIndex].Add(InternActorInfo(MoveTemp(*ActorInfo)))
372     Вызывает TargetIndicesNeedingSearch.Remove(TargetIndex)
377 Объявляет — const float RemainingWork = ChainProcessingTask.TotalAmountOfWork - ChainProcessingTask.CompletedWork - ChainProcessingTask.CurrentFrameScope;
378 Если (RemainingWork > 0.0f)
380   Вызывает ChainProcessingTask.EnterProgressFrame(RemainingWork)
383 Вызывает UE_LOGFMT(LogObjectToActorResolver, Verbose, "Batched internal search found actors for {NumTargetsFound}/{NumTargetsSearched} target(s)", InitialTargetsNeedingSearch - TargetIndicesNeedingSearch.Num(), InitialTargetsNeedingSearch)
```

<a id="sym-976493"></a>

## UE::Insights::ObjectProfiler::FBuildPackageDependencyMapBuilder::FindOrCreateHitMaskIndex

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/Common/ObjectToActorResolver.cpp, строка 389 · function

```
int32 UE::Insights::ObjectProfiler::FBuildPackageDependencyMapBuilder::FindOrCreateHitMaskIndex(const FTargetHitMask & HitMask)
```

AST · строки 389–406

```
391 Объявляет — uint32 HitMaskHash = GetTypeHash(HitMask.Num());
392 Перебор — for (int32 Bit : HitMask)
394   Записывает в HitMaskHash значение HashCombine(HitMaskHash, GetTypeHash(Bit))
397 Объявляет — TArray<int32>& Bucket = TargetHitMaskHashBuckets.FindOrAdd(HitMaskHash);
398 Перебор — for (int32 HitMaskIndex : Bucket)
400   Если (TargetHitMasksCache[HitMaskIndex] == HitMask)
402     Возвращает HitMaskIndex
405 Возвращает Bucket.Add_GetRef(TargetHitMasksCache.Add(HitMask))
```

<a id="sym-976494"></a>

## UE::Insights::ObjectProfiler::FBuildPackageDependencyMapBuilder::Execute

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/Common/ObjectToActorResolver.cpp, строка 408 · function

```
TMap<FName,TSet<FActorInfo>> UE::Insights::ObjectProfiler::FBuildPackageDependencyMapBuilder::Execute()
```

AST · строки 408–639

```
410 Объявляет — const FAssetIdentifier RootAssetIdentifier(RootPackage.GetLongPackageFName());
412 Вызывает TargetPackageIndices.Remove(RootAssetIdentifier.PackageName)
414 Вызывает UE_LOGFMT(LogObjectToActorResolver, Verbose, "Starting dependency map build: Root={RootPackage}, NumTargets={NumTargets}", RootPackage.ToSoftObjectPath(), NumTargetPackages)
419 Объявляет — FScopedSlowTask ParentTask(2.0f);
420 Вызывает ParentTask.MakeDialog(/*bShowCancelButton=*/true)
422 Вызывает ParentTask.EnterProgressFrame(1.0f, NSLOCTEXT("ObjectToActorResolver", "BuildPackageDependencyMap_SlowTask", "Collecting package dependency information"))
423 Объявляет — TOptional<FScopedSlowTask> SlowTask;
424 Вызывает SlowTask.Emplace(0.0f)
428 Объявляет — const int32 StartDepsIndex = Dependencies.Num();
430 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(GetDependencies)
431 Вызывает AssetRegistry.GetDependencies(RootAssetIdentifier, Dependencies)
433 Объявляет — const int32 EndDepsIndex = Dependencies.Num();
434 Вызывает Stack.Push({ .AssetId = RootAssetIdentifier, .StartIndex = StartDepsIndex, .CurrIndex = StartDepsIndex, .EndIndex = EndDepsIndex, .TargetHitMask = {}, })
441 Вызывает CurrentPath.Add(RootAssetIdentifier)
442 Обновляет SlowTask->TotalAmountOfWork операцией += с static_cast<float>(EndDepsIndex - StartDepsIndex)
445 Записывает в RootWorld значение RootPackage.Get()
446 Если (!RootWorld)
448   Вызывает UE_LOGFMT(LogObjectToActorResolver, Warning, "Root world package {PackageName} not loaded, actor references may be incomplete", RootPackage.ToSoftObjectPath())
453 Цикл с условием — while (!Stack.IsEmpty())
455   Объявляет — FPackageDependencyStackFrame& Frame = Stack.Last();
458   Если (const int32* TargetPackageIndex = TargetPackageIndices.Find(Frame.AssetId.PackageName))
461     Записывает в Frame.bHit значение true
462     Вызывает Frame.TargetHitMask.Add(*TargetPackageIndex)
464     Объявляет — const FActorScanResult Scan = ScanChainForActors();
465     Если (!Scan.ActorRefs.IsEmpty())
467       Объявляет — FDependencyChainActorInfo& Source = Stack[Scan.SourceChainIndex].ActorInfo;
470       Объявляет — bool bAlreadyContributed = false;
471       Вызывает Source.ContributedTargets.Add(*TargetPackageIndex, &bAlreadyContributed)
472       Если (!bAlreadyContributed)
474         Объявляет — TSet<int32>& TargetSet = TargetPackageActorInfos[*TargetPackageIndex];
475         Перебор — for (int32 ActorIdx : Scan.ActorRefs)
477           Вызывает TargetSet.Add(ActorIdx)
484   Если (Frame.CurrIndex >= Frame.EndIndex || SlowTask->ShouldCancel())
486     Вызывает VisitedNodes.Add(Frame.AssetId, Frame.bHit ? FindOrCreateHitMaskIndex(Frame.TargetHitMask) : INDEX_NONE)
487     Если (Frame.bHit && Stack.Num() > 1)
490       Объявляет — FPackageDependencyStackFrame& ParentFrame = Stack.Last(1);
491       Записывает в ParentFrame.bHit значение true
492       Вызывает ParentFrame.TargetHitMask.Append(Frame.TargetHitMask)
494     Вызывает Dependencies.SetNum(Frame.StartIndex, EAllowShrinking::No)
495     Вызывает CurrentPath.Remove(Frame.AssetId)
496     Вызывает Stack.RemoveAt(Stack.Num() - 1, EAllowShrinking::No)
497     Переходит к следующей итерации — continue;
500   Обновляет SlowTask->CompletedWork операцией += с 1.0f
501   Вызывает SlowTask->TickProgress()
502   Объявляет — const FAssetIdentifier& Node = Dependencies[Frame.CurrIndex++];
503   Объявляет — const uint32 NodeHash = GetTypeHash(Node);
506   Если (CurrentPath.ContainsByHash(NodeHash, Node))
508     Переходит к следующей итерации — continue;
512   Если (const int32* HitMaskIndex = VisitedNodes.FindByHash(NodeHash, Node))
515     Если (TargetHitMasksCache.IsValidIndex(*HitMaskIndex))
517       Объявляет — const FTargetHitMask& CachedHitMask = TargetHitMasksCache[*HitMaskIndex];
520       Записывает в Frame.bHit значение true
521       Вызывает Frame.TargetHitMask.Append(CachedHitMask)
527       Объявляет — const FActorScanResult Scan = ScanChainForActors();
528       Если (!Scan.ActorRefs.IsEmpty())
530         Объявляет — FDependencyChainActorInfo& Source = Stack[Scan.SourceChainIndex].ActorInfo;
531         Перебор — for (int32 TargetIndex : CachedHitMask)
533           Объявляет — bool bAlreadyContributed = false;
534           Вызывает Source.ContributedTargets.Add(TargetIndex, &bAlreadyContributed)
535           Если (bAlreadyContributed)
537             Переходит к следующей итерации — continue;
539           Объявляет — TSet<int32>& TargetSet = TargetPackageActorInfos[TargetIndex];
540           Перебор — for (int32 ActorIdx : Scan.ActorRefs)
542             Вызывает TargetSet.Add(ActorIdx)
547     Переходит к следующей итерации — continue;
551   Объявляет — const int32 StartDepsIndex = Dependencies.Num();
553   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(GetDependencies)
554   Вызывает AssetRegistry.GetDependencies(Node, Dependencies)
556   Объявляет — const int32 EndDepsIndex = Dependencies.Num();
557   Вызывает Stack.Add({ .AssetId = Node, .StartIndex = StartDepsIndex, .CurrIndex = StartDepsIndex, .EndIndex = EndDepsIndex, .TargetHitMask = {}, })
564   Вызывает CurrentPath.Add(Node)
565   Обновляет SlowTask->TotalAmountOfWork операцией += с static_cast<float>(EndDepsIndex - StartDepsIndex)
568 Вызывает SlowTask.Reset()
570 Вызывает ParentTask.EnterProgressFrame(1.0f, NSLOCTEXT("ObjectToActorResolver", "SearchingReferenceChains_SlowTask", "Searching for reference chains"))
573 Объявляет — TSet<int32> TargetIndicesNeedingSearch;
574 Перебор — for (const TPair<FName, int32>& Pair : TargetPackageIndices)
576   Если (TargetPackageActorInfos[Pair.Value].IsEmpty())
578     Вызывает TargetIndicesNeedingSearch.Add(Pair.Value)
582 Если (ParentTask.ShouldCancel())
584   Вызывает UE_LOGFMT(LogObjectToActorResolver, Log, "Skipping internal actor search for {NumTargets} target(s) (cancelled by user)", TargetIndicesNeedingSearch.Num())
588 Иначе
588   Если (!TargetIndicesNeedingSearch.IsEmpty())
590     Если (GPerformInternalActorSearch)
592       Вызывает UE_LOGFMT(LogObjectToActorResolver, Verbose, "Performing internal actor search for {NumTargets} target(s) without external actors", TargetIndicesNeedingSearch.Num())
596       Вызывает PerformBatchedReferenceChainSearch(TargetIndicesNeedingSearch)
598     Иначе
600       Вызывает UE_LOGFMT(LogObjectToActorResolver, Log, "Skipping internal actor search for {NumTargets} target(s) (disabled by GPerformInternalActorSearch)", TargetIndicesNeedingSearch.Num())
606 Объявляет — TMap<FName, TSet<FActorInfo>> PackageToActorInfos;
607 Вызывает PackageToActorInfos.Reserve(TargetPackageIndices.Num())
608 Объявляет — int32 NumTargetsWithActors = 0;
609 Объявляет — int32 NumTargetsWithoutActors = 0;
610 Перебор — for (const TPair<FName, int32>& Pair : TargetPackageIndices)
612   Объявляет — const TSet<int32>& ActorIndices = TargetPackageActorInfos[Pair.Value];
613   Если (!ActorIndices.IsEmpty())
615     Операция — ++NumTargetsWithActors
617   Иначе
619     Операция — ++NumTargetsWithoutActors
623   Объявляет — TSet<FActorInfo> OutActors;
624   Вызывает OutActors.Reserve(ActorIndices.Num())
625   Перебор — for (int32 ActorIdx : ActorIndices)
627     Вызывает OutActors.Emplace(ActorInfoPool[ActorIdx])
629   Вызывает PackageToActorInfos.Add(Pair.Key, MoveTemp(OutActors))
632 Вызывает UE_LOGFMT(LogObjectToActorResolver, Verbose, "Completed dependency map build: {NumTargetsWithActors}/{NumTotalTargets} targets found actors, {NumTargetsWithoutActors} without actors", NumTargetsWithActors, TargetPackageIndices.Num(), NumTargetsWithoutActors)
638 Возвращает PackageToActorInfos
```

<a id="sym-976495"></a>

## UE::Insights::ObjectProfiler::ENUM_CLASS_FLAGS

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/Common/ObjectToActorResolver.h, строка 25 · prototype

```
UE::Insights::ObjectProfiler::ENUM_CLASS_FLAGS(EScanState)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-976496"></a>

## UE::Insights::ObjectProfiler::FDependencyChainActorInfo::Reset

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/Common/ObjectToActorResolver.h, строка 36 · function

```
void UE::Insights::ObjectProfiler::FDependencyChainActorInfo::Reset()
```

AST · строки 36–41

```
38 Записывает в ScanState значение EScanState::None
39 Вызывает Info.Reset()
40 Вызывает ContributedTargets.Empty()
```

<a id="sym-976497"></a>

## UE::Insights::ObjectProfiler::FBuildPackageDependencyMapBuilder::FBuildPackageDependencyMapBuilder

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/Common/ObjectToActorResolver.h, строка 69 · prototype

```
UE::Insights::ObjectProfiler::FBuildPackageDependencyMapBuilder::FBuildPackageDependencyMapBuilder(TSoftObjectPtr<UWorld> InRootPackage,const TArray<FName> & InTargetPackageNames)
```

[Разбор связанной реализации](symbols-0977.md#sym-976486)

<a id="sym-976498"></a>

## UE::Insights::ObjectProfiler::FBuildPackageDependencyMapBuilder::Execute

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/Common/ObjectToActorResolver.h, строка 71 · prototype

```
TMap<FName,TSet<FActorInfo>> UE::Insights::ObjectProfiler::FBuildPackageDependencyMapBuilder::Execute()
```

[Разбор связанной реализации](symbols-0977.md#sym-976494)

<a id="sym-976499"></a>

## UE::Insights::ObjectProfiler::FBuildPackageDependencyMapBuilder::ScanChainForExternalActors

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/Common/ObjectToActorResolver.h, строка 105 · prototype

```
FActorScanResult UE::Insights::ObjectProfiler::FBuildPackageDependencyMapBuilder::ScanChainForExternalActors()
```

[Разбор связанной реализации](symbols-0977.md#sym-976487)

<a id="sym-976500"></a>

## UE::Insights::ObjectProfiler::FBuildPackageDependencyMapBuilder::ScanChainForInternalActors

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/Common/ObjectToActorResolver.h, строка 107 · prototype

```
FActorScanResult UE::Insights::ObjectProfiler::FBuildPackageDependencyMapBuilder::ScanChainForInternalActors()
```

[Разбор связанной реализации](symbols-0977.md#sym-976488)

<a id="sym-976501"></a>

## UE::Insights::ObjectProfiler::FBuildPackageDependencyMapBuilder::ScanChainForActors

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/Common/ObjectToActorResolver.h, строка 109 · prototype

```
FActorScanResult UE::Insights::ObjectProfiler::FBuildPackageDependencyMapBuilder::ScanChainForActors()
```

[Разбор связанной реализации](symbols-0977.md#sym-976489)

<a id="sym-976502"></a>

## UE::Insights::ObjectProfiler::FBuildPackageDependencyMapBuilder::InternActorInfo

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/Common/ObjectToActorResolver.h, строка 112 · prototype

```
int32 UE::Insights::ObjectProfiler::FBuildPackageDependencyMapBuilder::InternActorInfo(FActorInfo Info)
```

[Разбор связанной реализации](symbols-0977.md#sym-976490)

Комментарий исходника

```
Returns an interned index for the actor (existing if previously seen; else newly added to ActorInfoPool).
```

<a id="sym-976503"></a>

## UE::Insights::ObjectProfiler::FBuildPackageDependencyMapBuilder::TryExtractActorFromChain

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/Common/ObjectToActorResolver.h, строка 121 · prototype

```
TOptional<FActorInfo> UE::Insights::ObjectProfiler::FBuildPackageDependencyMapBuilder::TryExtractActorFromChain(const FReferenceChainSearch::FReferenceChain & RefChain,const UWorld * RootWorld)
```

[Разбор связанной реализации](symbols-0977.md#sym-976491)

Комментарий исходника

```
Attempts to extract an actor from a reference chain.
Walks the chain from root to target, looking for RootWorld followed by an Actor.
@param RefChain The reference chain to process
@param RootWorld The world to search within
@return Actor info if found, empty optional otherwise
```

<a id="sym-976504"></a>

## UE::Insights::ObjectProfiler::FBuildPackageDependencyMapBuilder::PerformBatchedReferenceChainSearch

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/Common/ObjectToActorResolver.h, строка 127 · prototype

```
void UE::Insights::ObjectProfiler::FBuildPackageDependencyMapBuilder::PerformBatchedReferenceChainSearch(TSet<int32> & TargetIndicesNeedingSearch)
```

[Разбор связанной реализации](symbols-0977.md#sym-976492)

Комментарий исходника

```
Performs batched internal actor search using FReferenceChainSearch for all targets without actors.
This builds a complete reference graph and searches backwards from target packages to find actor references.
```

<a id="sym-976505"></a>

## UE::Insights::ObjectProfiler::FBuildPackageDependencyMapBuilder::FindOrCreateHitMaskIndex

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/Common/ObjectToActorResolver.h, строка 129 · prototype

```
int32 UE::Insights::ObjectProfiler::FBuildPackageDependencyMapBuilder::FindOrCreateHitMaskIndex(const FTargetHitMask & HitMask)
```

[Разбор связанной реализации](symbols-0977.md#sym-976493)

<a id="sym-976506"></a>

## UE::Insights::ObjectProfiler::FEditorAssetInfoProvider::FEditorAssetInfoCategory::FEditorAssetInfoCategory

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/EditorAssetInfoProvider.cpp, строка 45 · function

```
UE::Insights::ObjectProfiler::FEditorAssetInfoProvider::FEditorAssetInfoCategory::FEditorAssetInfoCategory()
```

Границы Ctags · строки 45–47

```
46 Пустое тело функции.
```

<a id="sym-976507"></a>

## UE::Insights::ObjectProfiler::FEditorAssetInfoProvider::FEditorAssetInfoCategory::GetDisplayName

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/EditorAssetInfoProvider.cpp, строка 51 · function

```
FText UE::Insights::ObjectProfiler::FEditorAssetInfoProvider::FEditorAssetInfoCategory::GetDisplayName() const
```

Границы Ctags · строки 51–54

```
53 Возвращает Def ? Def->GetAssetDisplayName() : FText::GetEmpty()
```

<a id="sym-976508"></a>

## UE::Insights::ObjectProfiler::FEditorAssetInfoProvider::FEditorAssetInfoCategory::GetColor

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/EditorAssetInfoProvider.cpp, строка 58 · function

```
FLinearColor UE::Insights::ObjectProfiler::FEditorAssetInfoProvider::FEditorAssetInfoCategory::GetColor() const
```

Границы Ctags · строки 58–61

```
60 Возвращает Def ? Def->GetAssetColor() : FLinearColor(1.0f, 1.0f, 1.0f, 1.0f)
```

<a id="sym-976509"></a>

## UE::Insights::ObjectProfiler::FEditorAssetInfoProvider::FEditorAssetInfoCategory::GetIcon

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/EditorAssetInfoProvider.cpp, строка 65 · function

```
const FSlateBrush * UE::Insights::ObjectProfiler::FEditorAssetInfoProvider::FEditorAssetInfoCategory::GetIcon() const
```

Границы Ctags · строки 65–68

```
67 Возвращает Icon
```

<a id="sym-976510"></a>

## UE::Insights::ObjectProfiler::FEditorAssetInfoProvider::FEditorAssetInfoProvider

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/EditorAssetInfoProvider.cpp, строка 74 · function

```
UE::Insights::ObjectProfiler::FEditorAssetInfoProvider::FEditorAssetInfoProvider()
```

AST · строки 74–77

```
75 Инициализирует — : AssetRegistryModule(FModuleManager::Get().LoadModuleChecked<FAssetRegistryModule>("AssetRegistry"))
76 Пустое тело функции.
```

<a id="sym-976511"></a>

## UE::Insights::ObjectProfiler::FEditorAssetInfoProvider::~FEditorAssetInfoProvider

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/EditorAssetInfoProvider.cpp, строка 81 · function

```
UE::Insights::ObjectProfiler::FEditorAssetInfoProvider::~FEditorAssetInfoProvider()
```

AST · строки 81–83

```
82 Пустое тело функции.
```

<a id="sym-976512"></a>

## UE::Insights::ObjectProfiler::FEditorAssetInfoProvider::GetClassCategory

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/EditorAssetInfoProvider.cpp, строка 87 · function

```
const IAssetInfoCategory & UE::Insights::ObjectProfiler::FEditorAssetInfoProvider::GetClassCategory(FName InClassName) const
```

Границы Ctags · строки 87–118

```
89 Если (uint32* FoundIndex = CategoryByClassName.Find(InClassName))
91   Возвращает *FoundIndex < uint32(Categories.Num()) ? Categories[*FoundIndex] : DefaultCategory
94 Объявляет — const UClass* Class = FindFirstObject<UClass>(InClassName.ToString());
95 Объявляет — const UAssetDefinition* Def = Class ? UAssetDefinitionRegistry::Get()->GetAssetDefinitionForClass(Class) : nullptr;
96 Если (!Def)
98   Вызывает CategoryByClassName.Add(InClassName, ~0u)
99   Возвращает DefaultCategory
102 Если (uint32* FoundIndex = CategoriesByDef.Find(Def))
104   Вызывает CategoryByClassName.Add(InClassName, *FoundIndex)
105   Возвращает Categories[*FoundIndex]
108 Объявляет — const uint32 CategoryIndex = uint32(Categories.Num());
109 Вызывает CategoriesByDef.Add(Def, CategoryIndex)
111 Объявляет — FEditorAssetInfoCategory& Category = Categories.AddDefaulted_GetRef();
112 Записывает в Category.Id значение CategoryIndex
113 Записывает в Category.Def значение Def
114 Записывает в Category.Icon значение FSlateIconFinder::FindIconBrushForClass(Class)
116 Вызывает CategoryByClassName.Add(InClassName, CategoryIndex)
117 Возвращает Category
```

<a id="sym-976513"></a>

## UE::Insights::ObjectProfiler::FEditorAssetInfoProvider::GetObjectCategory

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/EditorAssetInfoProvider.cpp, строка 122 · function

```
const IAssetInfoCategory & UE::Insights::ObjectProfiler::FEditorAssetInfoProvider::GetObjectCategory(const FName InClassName,const TCHAR * InObjectName,const TCHAR * InObjectPath) const
```

Возвращает результат GetClassCategory с аргументами InClassName. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 122–125

```
124 Возвращает GetClassCategory(InClassName)
```

<a id="sym-976514"></a>

## UE::Insights::ObjectProfiler::FEditorAssetInfoProvider::GetDisplayName

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/EditorAssetInfoProvider.cpp, строка 129 · function

```
FText UE::Insights::ObjectProfiler::FEditorAssetInfoProvider::GetDisplayName(const FAssetData & InAssetData,const FName InClassName) const
```

AST · строки 129–132

```
131 Возвращает GetClassCategory(InClassName).GetDisplayName()
```

<a id="sym-976515"></a>

## UE::Insights::ObjectProfiler::FEditorAssetInfoProvider::GetColor

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/EditorAssetInfoProvider.cpp, строка 136 · function

```
FLinearColor UE::Insights::ObjectProfiler::FEditorAssetInfoProvider::GetColor(const FAssetData & InAssetData,const FName InClassName) const
```

AST · строки 136–139

```
138 Возвращает GetClassCategory(InClassName).GetColor()
```

<a id="sym-976516"></a>

## UE::Insights::ObjectProfiler::FEditorAssetInfoProvider::GetIcon

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/EditorAssetInfoProvider.cpp, строка 143 · function

```
const FSlateBrush * UE::Insights::ObjectProfiler::FEditorAssetInfoProvider::GetIcon(const FAssetData & InAssetData,const FName InClassName) const
```

AST · строки 143–151

```
145 Объявляет — const FEditorAssetInfoCategory& Category = static_cast<const FEditorAssetInfoCategory&>(GetClassCategory(InClassName));
146 Если (Category.Def)
148   Возвращает Category.Def->GetIconBrush(InAssetData, InClassName)
150 Возвращает nullptr
```

<a id="sym-976517"></a>

## UE::Insights::ObjectProfiler::FEditorAssetInfoProvider::GetThumbnail

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/EditorAssetInfoProvider.cpp, строка 155 · function

```
const FSlateBrush * UE::Insights::ObjectProfiler::FEditorAssetInfoProvider::GetThumbnail(const FAssetData & InAssetData,const FName InClassName) const
```

AST · строки 155–188

```
157 Объявляет — const FSlateBrush* Brush = nullptr;
159 Объявляет — const FEditorAssetInfoCategory& Category = static_cast<const FEditorAssetInfoCategory&>(GetClassCategory(InClassName));
160 Если (Category.Def)
163   Записывает в Brush значение Category.Def->GetThumbnailBrush(InAssetData, InClassName)
164   Если (!Brush)
166     Объявляет — const FName AssetClassName = InAssetData.AssetClassPath.GetAssetName();
167     Если (!AssetClassName.IsNone() && AssetClassName != InClassName)
169       Записывает в Brush значение Category.Def->GetThumbnailBrush(InAssetData, AssetClassName)
174 Если (!Brush)
177   Если (const UClass* Class = FindFirstObject<UClass>(InClassName.ToString()))
179     Записывает в Brush значение FSlateIconFinder::FindIconBrushForClass(Class)
181   Если (!Brush && Category.Def && Category.Def->GetClass())
183     Записывает в Brush значение FSlateIconFinder::FindIconBrushForClass(Category.Def->GetClass())
187 Возвращает Brush
```

<a id="sym-976518"></a>

## UE::Insights::ObjectProfiler::FEditorAssetInfoProvider::GetAssetData

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/EditorAssetInfoProvider.cpp, строка 192 · function

```
bool UE::Insights::ObjectProfiler::FEditorAssetInfoProvider::GetAssetData(const FObjectNode & InObjectNode,FAssetData & OutAsset) const
```

AST · строки 192–208

```
194 Если (FCString::Strncmp(InObjectNode.GetObjectName(), TEXT("Default__"), 9) == 0)
197   Возвращает false
199 Объявляет — FString PathStr = InObjectNode.GetObjectPath();
200 Объявляет — FSoftObjectPath SoftObjectPath(PathStr);
201 Записывает в OutAsset значение AssetRegistryModule.Get().GetAssetByObjectPath(SoftObjectPath, false, false)
202 Объявляет — TSharedPtr<FObjectNode> ClassNode = InObjectNode.GetClass();
203 Если (ClassNode)
205   Вызывает OutAsset.AssetClassPath.TrySetPath(ClassNode->GetObjectPath())
207 Возвращает OutAsset.IsValid()
```

<a id="sym-976519"></a>

## UE::Insights::ObjectProfiler::FEditorAssetInfoProvider::FindMatchedAsset

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/EditorAssetInfoProvider.cpp, строка 212 · function

```
bool UE::Insights::ObjectProfiler::FEditorAssetInfoProvider::FindMatchedAsset(const TArray<FTableTreeNodePtr> & InSelectedNodes,FAssetData & OutAsset) const
```

AST · строки 212–226

```
214 Перебор — for (const FTableTreeNodePtr& SelectedNode : InSelectedNodes)
216   Если (SelectedNode->Is<FObjectNode>())
218     Объявляет — const FObjectNode& ObjectNode = SelectedNode->As<FObjectNode>();
219     Если (GetAssetData(ObjectNode, OutAsset))
221       Возвращает true
225 Возвращает false
```

<a id="sym-976520"></a>

## UE::Insights::ObjectProfiler::FEditorAssetInfoProvider::BrowseToAsset

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/EditorAssetInfoProvider.cpp, строка 253 · function

```
bool UE::Insights::ObjectProfiler::FEditorAssetInfoProvider::BrowseToAsset(const FAssetInfoNode & InAssetInfo) const
```

AST · строки 253–264

```
255 Если (InAssetInfo.AssetData.IsValid())
257   Если (FContentBrowserModule* ContentBrowserModule = FModuleManager::GetModulePtr<FContentBrowserModule>("ContentBrowser"))
259     Вызывает ContentBrowserModule->Get().SyncBrowserToAssets({ InAssetInfo.AssetData })
260     Возвращает true
263 Возвращает false
```

<a id="sym-976521"></a>

## UE::Insights::ObjectProfiler::FEditorAssetInfoProvider::BrowseToActor

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/EditorAssetInfoProvider.cpp, строка 268 · function

```
bool UE::Insights::ObjectProfiler::FEditorAssetInfoProvider::BrowseToActor(const FAssetInfoNode & InAssetInfo) const
```

AST · строки 268–290

```
270 Объявляет — const FSoftObjectPath& ActorPath = InAssetInfo.Actor.GetPath();
271 Если (ActorPath.IsValid())
273   Объявляет — UObject* Obj = ActorPath.ResolveObject();
274   Если (!Obj)
276     Записывает в Obj значение ActorPath.TryLoad()
278   Если (AActor* AsActor = Cast<AActor>(Obj))
280     Вызывает GEditor->SelectNone(false, true)
281     Вызывает GEditor->SelectActor(AsActor, /*InSelected=*/true, /*bNotify=*/false, /*bSelectEvenIfHidden=*/true)
282     Вызывает GEditor->NoteSelectionChange()
283     Вызывает GEditor->MoveViewportCamerasToActor(*AsActor, false)
284     Вызывает GUnrealEd->ShowActorProperties()
285     Вызывает GUnrealEd->UpdateFloatingPropertyWindows()
286     Возвращает true
289 Возвращает false
```

<a id="sym-976522"></a>

## UE::Insights::ObjectProfiler::FEditorAssetInfoProvider::MatchNamesToActors

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/EditorAssetInfoProvider.cpp, строка 294 · function

```
TMap<FName,TSharedRef<FActorSet>> UE::Insights::ObjectProfiler::FEditorAssetInfoProvider::MatchNamesToActors(const TArray<FName> & PackageNames) const
```

AST · строки 294–310

```
296 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FEditorAssetInfoProvider::MatchNamesToActors)
298 Объявляет — FBuildPackageDependencyMapBuilder Builder(GEditor->GetEditorWorldContext().World(), PackageNames);
299 Объявляет — TMap<FName, TSet<FActorInfo>> RawMap = Builder.Execute();
301 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(MatchNamesToActors_BuildMap)
303 Объявляет — TMap<FName, TSharedRef<FActorSet>> SharedMap;
304 Вызывает SharedMap.Reserve(RawMap.Num())
305 Перебор — for (TPair<FName, TSet<FActorInfo>>& Pair : RawMap)
307   Вызывает SharedMap.Add(Pair.Key, MakeShared<FActorSet>(MoveTemp(Pair.Value)))
309 Возвращает SharedMap
```

<a id="sym-976523"></a>

## UE::Insights::ObjectProfiler::FEditorAssetInfoProvider::ConvertRuntimePathToEditorPath

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/EditorAssetInfoProvider.cpp, строка 314 · function

```
void UE::Insights::ObjectProfiler::FEditorAssetInfoProvider::ConvertRuntimePathToEditorPath(FString & ObjectPath) const
```

AST · строки 314–338

```
325 Объявляет — const FStringView PathView = ObjectPath;
326 Если (int32 GeneratedPos = PathView.Find(TEXTVIEW("/_Generated_/"), 0); GeneratedPos != INDEX_NONE)
328   Если (int32 NextDotPos = PathView.Find(TEXTVIEW("."), GeneratedPos); NextDotPos != INDEX_NONE)
330     Если (int32 NextColonPos = PathView.Find(TEXTVIEW(":"), NextDotPos); NextColonPos != INDEX_NONE)
332       Вызывает ObjectPath.RemoveAt(GeneratedPos, NextDotPos - GeneratedPos)
337 Вызывает RemapObjectPluginPath(ObjectPath)
```

<a id="sym-976524"></a>

## UE::Insights::ObjectProfiler::FEditorAssetInfoProvider::FEditorAssetInfoCategory::FEditorAssetInfoCategory

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/EditorAssetInfoProvider.h, строка 38 · prototype

```
UE::Insights::ObjectProfiler::FEditorAssetInfoProvider::FEditorAssetInfoCategory::FEditorAssetInfoCategory()
```

[Разбор связанной реализации](symbols-0977.md#sym-976506)

<a id="sym-976525"></a>

## UE::Insights::ObjectProfiler::FEditorAssetInfoProvider::FEditorAssetInfoCategory::~FEditorAssetInfoCategory

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/EditorAssetInfoProvider.h, строка 39 · prototype

```
UE::Insights::ObjectProfiler::FEditorAssetInfoProvider::FEditorAssetInfoCategory::~FEditorAssetInfoCategory()
```

Явное объявление · строки 39–39

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-976526"></a>

## UE::Insights::ObjectProfiler::FEditorAssetInfoProvider::FEditorAssetInfoCategory::GetId

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/EditorAssetInfoProvider.h, строка 41 · function

```
uint32 UE::Insights::ObjectProfiler::FEditorAssetInfoProvider::FEditorAssetInfoCategory::GetId() const
```

AST · строки 41–41

```
41 Возвращает Id
```

<a id="sym-976527"></a>

## UE::Insights::ObjectProfiler::FEditorAssetInfoProvider::FEditorAssetInfoCategory::GetDisplayName

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/EditorAssetInfoProvider.h, строка 43 · prototype

```
FText UE::Insights::ObjectProfiler::FEditorAssetInfoProvider::FEditorAssetInfoCategory::GetDisplayName() const
```

[Разбор связанной реализации](symbols-0977.md#sym-976507)

<a id="sym-976528"></a>

## UE::Insights::ObjectProfiler::FEditorAssetInfoProvider::FEditorAssetInfoCategory::GetColor

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/EditorAssetInfoProvider.h, строка 44 · prototype

```
FLinearColor UE::Insights::ObjectProfiler::FEditorAssetInfoProvider::FEditorAssetInfoCategory::GetColor() const
```

[Разбор связанной реализации](symbols-0977.md#sym-976508)

<a id="sym-976529"></a>

## UE::Insights::ObjectProfiler::FEditorAssetInfoProvider::FEditorAssetInfoCategory::GetIcon

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/EditorAssetInfoProvider.h, строка 45 · prototype

```
const FSlateBrush * UE::Insights::ObjectProfiler::FEditorAssetInfoProvider::FEditorAssetInfoCategory::GetIcon() const
```

[Разбор связанной реализации](symbols-0977.md#sym-976509)

<a id="sym-976530"></a>

## UE::Insights::ObjectProfiler::FEditorAssetInfoProvider::FEditorAssetInfoProvider

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/EditorAssetInfoProvider.h, строка 54 · prototype

```
UE_API UE::Insights::ObjectProfiler::FEditorAssetInfoProvider::FEditorAssetInfoProvider()
```

[Разбор связанной реализации](symbols-0977.md#sym-976510)

<a id="sym-976531"></a>

## UE::Insights::ObjectProfiler::FEditorAssetInfoProvider::~FEditorAssetInfoProvider

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/EditorAssetInfoProvider.h, строка 55 · prototype

```
UE_API UE::Insights::ObjectProfiler::FEditorAssetInfoProvider::~FEditorAssetInfoProvider()
```

[Разбор связанной реализации](symbols-0977.md#sym-976511)

<a id="sym-976532"></a>

## UE::Insights::ObjectProfiler::FEditorAssetInfoProvider::GetClassCategory

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/EditorAssetInfoProvider.h, строка 57 · prototype

```
UE_API const IAssetInfoCategory & UE::Insights::ObjectProfiler::FEditorAssetInfoProvider::GetClassCategory(const FName InClassName) const
```

[Разбор связанной реализации](symbols-0977.md#sym-976512)

<a id="sym-976533"></a>

## UE::Insights::ObjectProfiler::FEditorAssetInfoProvider::GetObjectCategory

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/EditorAssetInfoProvider.h, строка 58 · prototype

```
UE_API const IAssetInfoCategory & UE::Insights::ObjectProfiler::FEditorAssetInfoProvider::GetObjectCategory(const FName InClassName,const TCHAR * InObjectName,const TCHAR * InObjectPath=nullptr) const
```

[Разбор связанной реализации](symbols-0977.md#sym-976513)

<a id="sym-976534"></a>

## UE::Insights::ObjectProfiler::FEditorAssetInfoProvider::GetDisplayName

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/EditorAssetInfoProvider.h, строка 60 · prototype

```
UE_API FText UE::Insights::ObjectProfiler::FEditorAssetInfoProvider::GetDisplayName(const FAssetData & InAssetData,const FName InClassName) const
```

[Разбор связанной реализации](symbols-0977.md#sym-976514)

<a id="sym-976535"></a>

## UE::Insights::ObjectProfiler::FEditorAssetInfoProvider::GetColor

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/EditorAssetInfoProvider.h, строка 61 · prototype

```
UE_API FLinearColor UE::Insights::ObjectProfiler::FEditorAssetInfoProvider::GetColor(const FAssetData & InAssetData,const FName InClassName) const
```

[Разбор связанной реализации](symbols-0977.md#sym-976515)

<a id="sym-976536"></a>

## UE::Insights::ObjectProfiler::FEditorAssetInfoProvider::GetIcon

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/EditorAssetInfoProvider.h, строка 62 · prototype

```
UE_API const FSlateBrush * UE::Insights::ObjectProfiler::FEditorAssetInfoProvider::GetIcon(const FAssetData & InAssetData,const FName InClassName) const
```

[Разбор связанной реализации](symbols-0977.md#sym-976516)

<a id="sym-976537"></a>

## UE::Insights::ObjectProfiler::FEditorAssetInfoProvider::GetThumbnail

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/EditorAssetInfoProvider.h, строка 63 · prototype

```
UE_API const FSlateBrush * UE::Insights::ObjectProfiler::FEditorAssetInfoProvider::GetThumbnail(const FAssetData & InAssetData,const FName InClassName) const
```

[Разбор связанной реализации](symbols-0977.md#sym-976517)

<a id="sym-976538"></a>

## UE::Insights::ObjectProfiler::FEditorAssetInfoProvider::GetAssetData

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/EditorAssetInfoProvider.h, строка 65 · prototype

```
UE_API bool UE::Insights::ObjectProfiler::FEditorAssetInfoProvider::GetAssetData(const FObjectNode & InObjectNode,FAssetData & OutAsset) const
```

[Разбор связанной реализации](symbols-0977.md#sym-976518)

<a id="sym-976539"></a>

## UE::Insights::ObjectProfiler::FEditorAssetInfoProvider::FindMatchedAsset

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/EditorAssetInfoProvider.h, строка 66 · prototype

```
UE_API bool UE::Insights::ObjectProfiler::FEditorAssetInfoProvider::FindMatchedAsset(const TArray<TSharedPtr<FTableTreeNode>> & InSelectedNodes,FAssetData & OutAsset) const
```

Реализация для этой записи пока не установлена.

<a id="sym-976540"></a>

## UE::Insights::ObjectProfiler::FEditorAssetInfoProvider::MatchNamesToActors

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/EditorAssetInfoProvider.h, строка 67 · prototype

```
UE_API TMap<FName,TSharedRef<FActorSet>> UE::Insights::ObjectProfiler::FEditorAssetInfoProvider::MatchNamesToActors(const TArray<FName> & PackageNames) const
```

[Разбор связанной реализации](symbols-0977.md#sym-976522)

<a id="sym-976541"></a>

## UE::Insights::ObjectProfiler::FEditorAssetInfoProvider::GetActors

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/EditorAssetInfoProvider.h, строка 69 · function

```
bool UE::Insights::ObjectProfiler::FEditorAssetInfoProvider::GetActors(const FAssetData & InAssetData,TArray<FSoftObjectPath> & OutActors) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 69–69

```
69 Возвращает false
```

<a id="sym-976542"></a>

## UE::Insights::ObjectProfiler::FEditorAssetInfoProvider::BrowseToAsset

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/EditorAssetInfoProvider.h, строка 70 · prototype

```
UE_API bool UE::Insights::ObjectProfiler::FEditorAssetInfoProvider::BrowseToAsset(const FAssetInfoNode & InAssetInfo) const
```

[Разбор связанной реализации](symbols-0977.md#sym-976520)

<a id="sym-976543"></a>

## UE::Insights::ObjectProfiler::FEditorAssetInfoProvider::BrowseToActor

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/EditorAssetInfoProvider.h, строка 71 · prototype

```
UE_API bool UE::Insights::ObjectProfiler::FEditorAssetInfoProvider::BrowseToActor(const FAssetInfoNode & InAssetInfo) const
```

[Разбор связанной реализации](symbols-0977.md#sym-976521)

<a id="sym-976544"></a>

## UE::Insights::ObjectProfiler::FEditorAssetInfoProvider::RemapObjectPluginPath

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/EditorAssetInfoProvider.h, строка 78 · function

```
bool UE::Insights::ObjectProfiler::FEditorAssetInfoProvider::RemapObjectPluginPath(FString & InOutPath) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 78–78

```
78 Возвращает false
```

<a id="sym-976545"></a>

## UE::Insights::ObjectProfiler::FEditorAssetInfoProvider::ConvertRuntimePathToEditorPath

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/EditorAssetInfoProvider.h, строка 80 · prototype

```
UE_API void UE::Insights::ObjectProfiler::FEditorAssetInfoProvider::ConvertRuntimePathToEditorPath(FString & ObjectPath) const
```

[Разбор связанной реализации](symbols-0977.md#sym-976523)

<a id="sym-976546"></a>

## UE::Insights::ObjectProfiler::FObjectProfilerCommands::FObjectProfilerCommands

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/ObjectProfilerCommands.cpp, строка 24 · function

```
UE::Insights::ObjectProfiler::FObjectProfilerCommands::FObjectProfilerCommands()
```

AST · строки 24–31

```
25 Инициализирует — : TCommands<FObjectProfilerCommands>( TEXT("ObjectProfilerCommands"), NSLOCTEXT("Contexts", "ObjectProfilerCommands", "Insights - Object Insights"), NAME_None, FInsightsStyle::GetStyleSetName())
30 Пустое тело функции.
```

<a id="sym-976547"></a>

## UE::Insights::ObjectProfiler::FObjectProfilerCommands::~FObjectProfilerCommands

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/ObjectProfilerCommands.cpp, строка 35 · function

```
UE::Insights::ObjectProfiler::FObjectProfilerCommands::~FObjectProfilerCommands()
```

AST · строки 35–37

```
36 Пустое тело функции.
```

<a id="sym-976548"></a>

## UE::Insights::ObjectProfiler::FObjectProfilerCommands::RegisterCommands

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/ObjectProfilerCommands.cpp, строка 43 · function

```
UE_DISABLE_OPTIMIZATION_SHIP void UE::Insights::ObjectProfiler::FObjectProfilerCommands::RegisterCommands()
```

AST · строки 43–56

```
45 Вызывает UI_COMMAND(ToggleObjectTableTreeViewVisibility, "Objects", "Toggles the visibility of the main Objects table/tree view.", EUserInterfaceActionType::ToggleButton, FInputChord())
51 Вызывает UI_COMMAND(ToggleObjectDetailsViewVisibility, "Object Details", "Toggles the visibility of the Object Details view.", EUserInterfaceActionType::ToggleButton, FInputChord())
```

<a id="sym-976549"></a>

## UE::Insights::ObjectProfiler::FObjectProfilerCommands::FObjectProfilerCommands

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/ObjectProfilerCommands.h, строка 23 · prototype

```
UE::Insights::ObjectProfiler::FObjectProfilerCommands::FObjectProfilerCommands()
```

[Разбор связанной реализации](symbols-0977.md#sym-976546)

<a id="sym-976550"></a>

## UE::Insights::ObjectProfiler::FObjectProfilerCommands::~FObjectProfilerCommands

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/ObjectProfilerCommands.h, строка 24 · prototype

```
UE::Insights::ObjectProfiler::FObjectProfilerCommands::~FObjectProfilerCommands()
```

[Разбор связанной реализации](symbols-0977.md#sym-976547)

<a id="sym-976551"></a>

## UE::Insights::ObjectProfiler::FObjectProfilerCommands::RegisterCommands

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/ObjectProfilerCommands.h, строка 25 · prototype

```
void UE::Insights::ObjectProfiler::FObjectProfilerCommands::RegisterCommands()
```

Реализация для этой записи пока не установлена.

<a id="sym-976552"></a>

## UE::Insights::ObjectProfiler::FObjectProfilerActionManager::FObjectProfilerActionManager

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/ObjectProfilerCommands.h, строка 46 · function

```
UE::Insights::ObjectProfiler::FObjectProfilerActionManager::FObjectProfilerActionManager(class FObjectProfilerManager * Instance)
```

AST · строки 46–48

```
47 Инициализирует — : This(Instance)
48 Пустое тело функции.
```

<a id="sym-976553"></a>

## UE::Insights::ObjectProfiler::DEFINE_LOG_CATEGORY

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/ObjectProfilerManager.cpp, строка 41 · prototype

```
UE::Insights::ObjectProfiler::DEFINE_LOG_CATEGORY(LogObjectProfiler)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-976554"></a>

## UE::Insights::ObjectProfiler::FObjectProfilerManager::Get

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/ObjectProfilerManager.cpp, строка 47 · function

```
TSharedPtr<FObjectProfilerManager> UE::Insights::ObjectProfiler::FObjectProfilerManager::Get()
```

AST · строки 47–50

```
49 Возвращает FObjectProfilerManager::Instance
```

<a id="sym-976555"></a>

## UE::Insights::ObjectProfiler::FObjectProfilerManager::CreateInstance

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/ObjectProfilerManager.cpp, строка 54 · function

```
TSharedPtr<FObjectProfilerManager> UE::Insights::ObjectProfiler::FObjectProfilerManager::CreateInstance()
```

AST · строки 54–65

```
56 Вызывает ensure(!FObjectProfilerManager::Instance.IsValid())
57 Если (FObjectProfilerManager::Instance.IsValid())
59   Вызывает FObjectProfilerManager::Instance.Reset()
62 Записывает в FObjectProfilerManager::Instance значение MakeShared<FObjectProfilerManager>(FInsightsManager::Get()->GetCommandList())
64 Возвращает FObjectProfilerManager::Instance
```

<a id="sym-976556"></a>

## UE::Insights::ObjectProfiler::FObjectProfilerManager::FObjectProfilerManager

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/ObjectProfilerManager.cpp, строка 69 · function

```
UE::Insights::ObjectProfiler::FObjectProfilerManager::FObjectProfilerManager(TSharedRef<FUICommandList> InCommandList)
```

AST · строки 69–75

```
70 Инициализирует — : CommandList(InCommandList) , ActionManager(this) , MajorTabId(ObjectProfilerTabId) , LogListingName("ObjectInsights")
74 Пустое тело функции.
```

<a id="sym-976557"></a>

## UE::Insights::ObjectProfiler::FObjectProfilerManager::Initialize

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/ObjectProfilerManager.cpp, строка 79 · function

```
void UE::Insights::ObjectProfiler::FObjectProfilerManager::Initialize(IUnrealInsightsModule & InsightsModule)
```

AST · строки 79–101

```
81 Вызывает ensure(!bIsInitialized)
82 Если (bIsInitialized)
84   Завершает вызов без значения
86 Записывает в bIsInitialized значение true
88 Вызывает UE_LOGF(LogObjectProfiler, Log, "Initialize")
91 Записывает в OnTick значение FTickerDelegate::CreateSP(this, &FObjectProfilerManager::Tick)
92 Записывает в OnTickHandle значение FTSTicker::GetCoreTicker().AddTicker(OnTick, 0.0f)
94 Вызывает FObjectProfilerCommands::Register()
95 Вызывает BindCommands()
97 Вызывает InsightsModule.OnRegisterMajorTabExtension(MajorTabId)
99 Вызывает FInsightsManager::Get()->GetSessionChangedEvent().AddSP(this, &FObjectProfilerManager::OnSessionChanged)
100 Вызывает OnSessionChanged()
```

<a id="sym-976558"></a>

## UE::Insights::ObjectProfiler::FObjectProfilerManager::Shutdown

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/ObjectProfilerManager.cpp, строка 105 · function

```
void UE::Insights::ObjectProfiler::FObjectProfilerManager::Shutdown()
```

AST · строки 105–133

```
107 Если (!bIsInitialized)
109   Завершает вызов без значения
111 Записывает в bIsInitialized значение false
114 Если (FModuleManager::Get().IsModuleLoaded("MessageLog"))
116   Объявляет — FMessageLogModule& MessageLogModule = FModuleManager::LoadModuleChecked<FMessageLogModule>("MessageLog");
117   Если (MessageLogModule.IsRegisteredLogListing(GetLogListingName()))
119     Вызывает MessageLogModule.UnregisterLogListing(GetLogListingName())
123 Вызывает FInsightsManager::Get()->GetSessionChangedEvent().RemoveAll(this)
125 Вызывает FObjectProfilerCommands::Unregister()
128 Вызывает FTSTicker::RemoveTicker(OnTickHandle)
130 Вызывает FObjectProfilerManager::Instance.Reset()
132 Вызывает UE_LOGF(LogObjectProfiler, Log, "Shutdown")
```

<a id="sym-976559"></a>

## UE::Insights::ObjectProfiler::FObjectProfilerManager::~FObjectProfilerManager

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/ObjectProfilerManager.cpp, строка 137 · function

```
UE::Insights::ObjectProfiler::FObjectProfilerManager::~FObjectProfilerManager()
```

Передаёт управление ensure с аргументами !bIsInitialized. Сам вызов записан как отдельная инструкция.

AST · строки 137–140

```
139 Вызывает ensure(!bIsInitialized)
```

<a id="sym-976560"></a>

## UE::Insights::ObjectProfiler::FObjectProfilerManager::BindCommands

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/ObjectProfilerManager.cpp, строка 144 · function

```
void UE::Insights::ObjectProfiler::FObjectProfilerManager::BindCommands()
```

AST · строки 144–148

```
146 Вызывает ActionManager.Map_ToggleObjectTableTreeViewVisibility()
147 Вызывает ActionManager.Map_ToggleObjectDetailsViewVisibility()
```

<a id="sym-976561"></a>

## UE::Insights::ObjectProfiler::FObjectProfilerManager::RegisterMajorTabs

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/ObjectProfilerManager.cpp, строка 152 · function

```
void UE::Insights::ObjectProfiler::FObjectProfilerManager::RegisterMajorTabs(IUnrealInsightsModule & InsightsModule)
```

AST · строки 152–190

```
154 Объявляет — bool bShouldRegister = true;
156 Ветка препроцессора — #if WITH_EDITOR
157   Записывает в bShouldRegister значение GEnableObjectInsightsInEditor
160 Если (!bIsTabRegistered && bShouldRegister)
162   Записывает в bIsTabRegistered значение true
163   Объявляет — ETabSpawnerMenuType::Type MenuType = ETabSpawnerMenuType::Enabled;
164   Если (IConsoleVariable* CVar = IConsoleManager::Get().FindConsoleVariable(TEXT("Insights.EnableUEFNMode")))
166     Если (CVar->GetBool())
168       Записывает в MenuType значение ETabSpawnerMenuType::Hidden
171   Объявляет — const FInsightsMajorTabConfig& Config = InsightsModule.FindMajorTabConfig(MajorTabId);
172   Если (Config.bIsAvailable)
175     Объявляет — FTabSpawnerEntry& TabSpawnerEntry = FGlobalTabmanager::Get()->RegisterNomadTabSpawner(MajorTabId, FOnSpawnTab::CreateRaw(this, &FObjectProfilerManager::SpawnTab), FCanSpawnTab::CreateRaw(this, &FObjectProfilerManager::CanSpawnTab)) .SetDisplayName(Config.TabLabel.IsSet() ? Config.TabLabel.GetValue() : LOCTEXT("ObjectProfilerTabTitle", "Object Insights")) .SetTooltipText(Config.TabTooltip.IsSet() ? Config.TabTooltip.GetValue() : LOCTEXT("ObjectProfilerTooltipText", "Open the Object Insights tab.")) .SetIcon(Config.TabIcon.IsSet() ? Config.TabIcon.GetValue() : FSlateIcon(FInsightsStyle::GetStyleSetName(), "Icons.ObjectProfiler")) .SetMenuType(MenuType);
183     Если (MenuType != ETabSpawnerMenuType::Hidden)
185       Объявляет — TSharedRef<FWorkspaceItem> Group = Config.WorkspaceGroup.IsValid() ? Config.WorkspaceGroup.ToSharedRef() : FInsightsManager::Get()->GetInsightsMenuBuilder()->GetInsightsToolsGroup();
186       Вызывает TabSpawnerEntry.SetGroup(Group)
```

<a id="sym-976562"></a>

## UE::Insights::ObjectProfiler::FObjectProfilerManager::UnregisterMajorTabs

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/ObjectProfilerManager.cpp, строка 194 · function

```
void UE::Insights::ObjectProfiler::FObjectProfilerManager::UnregisterMajorTabs()
```

AST · строки 194–198

```
196 Вызывает FGlobalTabmanager::Get()->UnregisterNomadTabSpawner(MajorTabId)
197 Записывает в bIsTabRegistered значение false
```

<a id="sym-976563"></a>

## UE::Insights::ObjectProfiler::FObjectProfilerManager::SpawnTab

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/ObjectProfilerManager.cpp, строка 202 · function

```
TSharedRef<SDockTab> UE::Insights::ObjectProfiler::FObjectProfilerManager::SpawnTab(const FSpawnTabArgs & Args)
```

AST · строки 202–232

```
204 Объявляет — const TSharedRef<SDockTab> DockTab = SNew(SDockTab) .TabRole(ETabRole::NomadTab);
208 Вызывает DockTab->SetOnTabClosed(SDockTab::FOnTabClosedCallback::CreateRaw(this, &FObjectProfilerManager::OnTabClosed))
211 Объявляет — TSharedRef<SObjectProfilerWindow> Window = SNew(SObjectProfilerWindow, DockTab, Args.GetOwnerWindow());
212 Вызывает DockTab->SetContent(Window)
214 Вызывает AssignProfilerWindow(Window)
217 Объявляет — IUnrealInsightsModule& InsightsModule = FModuleManager::GetModuleChecked<IUnrealInsightsModule>("TraceInsights");
218 Записывает в AssetInfoProvider значение InsightsModule.GetAssetInfoProvider()
220 Если (!AssetInfoProvider)
222   Ветка препроцессора — #if WITH_EDITOR
223     Записывает в AssetInfoProvider значение MakeShared<FEditorAssetInfoProvider>()
224     Ветка препроцессора — #else
225       Записывает в AssetInfoProvider значение MakeShared<FAssetInfoProvider>()
229 Вызывает Window->SetAssetInfoProvider(AssetInfoProvider)
231 Возвращает DockTab
```

<a id="sym-976564"></a>

## UE::Insights::ObjectProfiler::FObjectProfilerManager::CanSpawnTab

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/ObjectProfilerManager.cpp, строка 236 · function

```
bool UE::Insights::ObjectProfiler::FObjectProfilerManager::CanSpawnTab(const FSpawnTabArgs & Args) const
```

AST · строки 236–243

```
238 Ветка препроцессора — #if WITH_EDITOR
239   Возвращает true
240   Ветка препроцессора — #else
241     Возвращает bIsAvailable
```

<a id="sym-976565"></a>

## UE::Insights::ObjectProfiler::FObjectProfilerManager::OnTabClosed

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/ObjectProfilerManager.cpp, строка 247 · function

```
void UE::Insights::ObjectProfiler::FObjectProfilerManager::OnTabClosed(TSharedRef<SDockTab> TabBeingClosed)
```

AST · строки 247–255

```
249 Вызывает OnWindowClosedEvent()
251 Вызывает RemoveProfilerWindow()
254 Вызывает TabBeingClosed->SetOnTabClosed(SDockTab::FOnTabClosedCallback())
```

<a id="sym-976566"></a>

## UE::Insights::ObjectProfiler::FObjectProfilerManager::GetCommandList

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/ObjectProfilerManager.cpp, строка 259 · function

```
const TSharedRef<FUICommandList> UE::Insights::ObjectProfiler::FObjectProfilerManager::GetCommandList() const
```

AST · строки 259–262

```
261 Возвращает CommandList
```

<a id="sym-976567"></a>

## UE::Insights::ObjectProfiler::FObjectProfilerManager::GetCommands

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/ObjectProfilerManager.cpp, строка 266 · function

```
const FObjectProfilerCommands & UE::Insights::ObjectProfiler::FObjectProfilerManager::GetCommands()
```

Возвращает результат FObjectProfilerCommands::Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 266–269

```
268 Возвращает FObjectProfilerCommands::Get()
```

<a id="sym-976568"></a>

## UE::Insights::ObjectProfiler::FObjectProfilerManager::GetActionManager

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/ObjectProfilerManager.cpp, строка 273 · function

```
FObjectProfilerActionManager & UE::Insights::ObjectProfiler::FObjectProfilerManager::GetActionManager()
```

Границы Ctags · строки 273–276

```
275 Возвращает FObjectProfilerManager::Instance->ActionManager
```

<a id="sym-976569"></a>

## UE::Insights::ObjectProfiler::FObjectProfilerManager::Tick

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/ObjectProfilerManager.cpp, строка 280 · function

```
bool UE::Insights::ObjectProfiler::FObjectProfilerManager::Tick(float DeltaTime)
```

AST · строки 280–345

```
282 Ветка препроцессора — #if WITH_EDITOR
283   Если (!bIsTabRegistered && GEnableObjectInsightsInEditor)
285     Объявляет — IUnrealInsightsModule& TraceInsightsModule = FModuleManager::LoadModuleChecked<IUnrealInsightsModule>("TraceInsights");
286     Вызывает RegisterMajorTabs(TraceInsightsModule)
291 Если (!bIsAvailable && AvailabilityCheck.Tick())
293   Объявляет — bool bShouldBeAvailable = false;
295   Объявляет — TSharedPtr<FInsightsManager> InsightsManager = FInsightsManager::Get();
296   Вызывает check(InsightsManager.IsValid())
298   Объявляет — TSharedPtr<const TraceServices::IAnalysisSession> Session = InsightsManager->GetSession();
299   Если (Session.IsValid())
302     Объявляет — TraceServices::FAnalysisSessionReadScope SessionReadScope(*Session.Get());
303     Если (Session->IsAnalysisComplete())
306       Вызывает AvailabilityCheck.Disable()
310     Объявляет — const TraceServices::IObjectProvider* ObjectProvider = TraceServices::ReadObjectProvider(*Session.Get());
311     Если (ObjectProvider)
313       Объявляет — TraceServices::FProviderReadScopeLock ProviderReadScope(*ObjectProvider);
314       Если (ObjectProvider->GetNumSnapshots() > 0)
316         Записывает в bShouldBeAvailable значение true
320   Иначе
323     Вызывает AvailabilityCheck.Disable()
326   Если (bShouldBeAvailable)
328     Записывает в bIsAvailable значение true
330     Объявляет — FMessageLogModule& MessageLogModule = FModuleManager::LoadModuleChecked<FMessageLogModule>("MessageLog");
331     Вызывает MessageLogModule.RegisterLogListing(GetLogListingName(), LOCTEXT("ObjectInsights", "Object Insights"))
332     Вызывает MessageLogModule.EnableMessageLogDisplay(true)
334     Ветка препроцессора — #if !WITH_EDITOR
335       Если (FGlobalTabmanager::Get()->HasTabSpawner(MajorTabId))
337         Вызывает UE_LOGF(LogObjectProfiler, Log, "Opening the \"Object Insights\" tab...")
338         Вызывает FGlobalTabmanager::Get()->TryInvokeTab(MajorTabId)
344 Возвращает true
```

<a id="sym-976570"></a>

## UE::Insights::ObjectProfiler::FObjectProfilerManager::OnSessionChanged

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/ObjectProfilerManager.cpp, строка 349 · function

```
void UE::Insights::ObjectProfiler::FObjectProfilerManager::OnSessionChanged()
```

AST · строки 349–368

```
351 Вызывает UE_LOGF(LogObjectProfiler, Log, "OnSessionChanged")
353 Записывает в bIsAvailable значение false
354 Если (FInsightsManager::Get()->GetSession().IsValid())
356   Вызывает AvailabilityCheck.Enable(0.5)
358 Иначе
360   Вызывает AvailabilityCheck.Disable()
363 Объявляет — TSharedPtr<SObjectProfilerWindow> Wnd = GetProfilerWindow();
364 Если (Wnd)
366   Вызывает Wnd->Reset()
```

<a id="sym-976571"></a>

## UE::Insights::ObjectProfiler::FObjectProfilerManager::ShowHideObjectTableTreeView

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/ObjectProfilerManager.cpp, строка 372 · function

```
void UE::Insights::ObjectProfiler::FObjectProfilerManager::ShowHideObjectTableTreeView(bool bIsVisible)
```

AST · строки 372–381

```
374 Записывает в bIsObjectTableTreeViewVisible значение bIsVisible
376 Объявляет — TSharedPtr<SObjectProfilerWindow> Wnd = GetProfilerWindow();
377 Если (Wnd)
379   Вызывает Wnd->ShowHideTab(FObjectProfilerTabs::ObjectTableTreeViewId, bIsVisible)
```

<a id="sym-976572"></a>

## UE::Insights::ObjectProfiler::FObjectProfilerManager::ShowHideObjectDetailsView

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/ObjectProfilerManager.cpp, строка 385 · function

```
void UE::Insights::ObjectProfiler::FObjectProfilerManager::ShowHideObjectDetailsView(bool bIsVisible)
```

AST · строки 385–394

```
387 Записывает в bIsObjectDetailsViewVisible значение bIsVisible
389 Объявляет — TSharedPtr<SObjectProfilerWindow> Wnd = GetProfilerWindow();
390 Если (Wnd)
392   Вызывает Wnd->ShowHideTab(FObjectProfilerTabs::ObjectDetailsViewId, bIsVisible)
```

<a id="sym-976573"></a>

## UE::Insights::ObjectProfiler::FObjectProfilerManager::ShowHideSegmentedBarGraph

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/ObjectProfilerManager.cpp, строка 398 · function

```
void UE::Insights::ObjectProfiler::FObjectProfilerManager::ShowHideSegmentedBarGraph(bool bIsVisible)
```

AST · строки 398–407

```
400 Записывает в bIsSegmentedBarGraphVisible значение bIsVisible
402 Объявляет — TSharedPtr<SObjectProfilerWindow> Wnd = GetProfilerWindow();
403 Если (Wnd)
405   Вызывает Wnd->ShowHideSegmentedBarGraph(bIsVisible)
```

<a id="sym-976574"></a>

## UE::Insights::ObjectProfiler::FObjectProfilerManager::OnWindowClosedEvent

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/ObjectProfilerManager.cpp, строка 411 · function

```
void UE::Insights::ObjectProfiler::FObjectProfilerManager::OnWindowClosedEvent()
```

AST · строки 411–413

```
412 Пустое тело функции.
```

<a id="sym-976575"></a>

## UE::Insights::ObjectProfiler::FObjectProfilerManager::Exec

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/ObjectProfilerManager.cpp, строка 417 · function

```
bool UE::Insights::ObjectProfiler::FObjectProfilerManager::Exec(const TCHAR * Cmd,FOutputDevice & Ar)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 417–420

```
419 Возвращает false
```

<a id="sym-976576"></a>

## UE::Insights::ObjectProfiler::DECLARE_LOG_CATEGORY_EXTERN

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/ObjectProfilerManager.h, строка 25 · prototype

```
UE::Insights::ObjectProfiler::DECLARE_LOG_CATEGORY_EXTERN(LogObjectProfiler,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-976577"></a>

## UE::Insights::ObjectProfiler::FObjectProfilerManager::FObjectProfilerManager

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/ObjectProfilerManager.h, строка 37 · prototype

```
UE::Insights::ObjectProfiler::FObjectProfilerManager::FObjectProfilerManager(TSharedRef<FUICommandList> InCommandList)
```

[Разбор связанной реализации](symbols-0977.md#sym-976556)

Комментарий исходника

```
Creates the Object Profiler manager, only one instance can exist.
```

<a id="sym-976578"></a>

## UE::Insights::ObjectProfiler::FObjectProfilerManager::~FObjectProfilerManager

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/ObjectProfilerManager.h, строка 40 · prototype

```
UE::Insights::ObjectProfiler::FObjectProfilerManager::~FObjectProfilerManager()
```

[Разбор связанной реализации](symbols-0977.md#sym-976559)

Комментарий исходника

```
Virtual destructor.
```

<a id="sym-976579"></a>

## UE::Insights::ObjectProfiler::FObjectProfilerManager::CreateInstance

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/ObjectProfilerManager.h, строка 43 · prototype

```
TSharedPtr<FObjectProfilerManager> UE::Insights::ObjectProfiler::FObjectProfilerManager::CreateInstance()
```

[Разбор связанной реализации](symbols-0977.md#sym-976555)

Комментарий исходника

```
Creates an instance of the Object Profiler manager.
```

<a id="sym-976580"></a>

## UE::Insights::ObjectProfiler::FObjectProfilerManager::Get

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/ObjectProfilerManager.h, строка 52 · prototype

```
TSharedPtr<FObjectProfilerManager> UE::Insights::ObjectProfiler::FObjectProfilerManager::Get()
```

[Разбор связанной реализации](symbols-0977.md#sym-976554)

Комментарий исходника

```
@return the global instance of the Object Profiler manager.
This is an internal singleton and cannot be used outside TraceInsights.
For external use:
    IUnrealInsightsModule& Module = FModuleManager::Get().LoadModuleChecked<IUnrealInsightsModule>("TraceInsights");
    Module.GetObjectProfilerManager();
```

<a id="sym-976581"></a>

## UE::Insights::ObjectProfiler::FObjectProfilerManager::IsAvailable

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/ObjectProfilerManager.h, строка 54 · function

```
bool UE::Insights::ObjectProfiler::FObjectProfilerManager::IsAvailable() const
```

AST · строки 54–54

```
54 Возвращает bIsAvailable
```

<a id="sym-976582"></a>

## UE::Insights::ObjectProfiler::FObjectProfilerManager::Initialize

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/ObjectProfilerManager.h, строка 59 · prototype

```
void UE::Insights::ObjectProfiler::FObjectProfilerManager::Initialize(IUnrealInsightsModule & InsightsModule)
```

[Разбор связанной реализации](symbols-0977.md#sym-976557)

<a id="sym-976583"></a>

## UE::Insights::ObjectProfiler::FObjectProfilerManager::Shutdown

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/ObjectProfilerManager.h, строка 60 · prototype

```
void UE::Insights::ObjectProfiler::FObjectProfilerManager::Shutdown()
```

[Разбор связанной реализации](symbols-0977.md#sym-976558)

<a id="sym-976584"></a>

## UE::Insights::ObjectProfiler::FObjectProfilerManager::RegisterMajorTabs

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/ObjectProfilerManager.h, строка 61 · prototype

```
void UE::Insights::ObjectProfiler::FObjectProfilerManager::RegisterMajorTabs(IUnrealInsightsModule & InsightsModule)
```

[Разбор связанной реализации](symbols-0977.md#sym-976561)

<a id="sym-976585"></a>

## UE::Insights::ObjectProfiler::FObjectProfilerManager::UnregisterMajorTabs

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/ObjectProfilerManager.h, строка 62 · prototype

```
void UE::Insights::ObjectProfiler::FObjectProfilerManager::UnregisterMajorTabs()
```

[Разбор связанной реализации](symbols-0977.md#sym-976562)

<a id="sym-976586"></a>

## UE::Insights::ObjectProfiler::FObjectProfilerManager::OnWindowClosedEvent

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/ObjectProfilerManager.h, строка 63 · prototype

```
void UE::Insights::ObjectProfiler::FObjectProfilerManager::OnWindowClosedEvent()
```

[Разбор связанной реализации](symbols-0977.md#sym-976574)

<a id="sym-976587"></a>

## UE::Insights::ObjectProfiler::FObjectProfilerManager::Exec

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/ObjectProfilerManager.h, строка 64 · prototype

```
bool UE::Insights::ObjectProfiler::FObjectProfilerManager::Exec(const TCHAR * Cmd,FOutputDevice & Ar)
```

[Разбор связанной реализации](symbols-0977.md#sym-976575)

<a id="sym-976588"></a>

## UE::Insights::ObjectProfiler::FObjectProfilerManager::GetCommandList

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/ObjectProfilerManager.h, строка 69 · prototype

```
const TSharedRef<FUICommandList> UE::Insights::ObjectProfiler::FObjectProfilerManager::GetCommandList() const
```

[Разбор связанной реализации](symbols-0977.md#sym-976566)

Комментарий исходника

```
@return UI command list for the Object Profiler manager.
```

<a id="sym-976589"></a>

## UE::Insights::ObjectProfiler::FObjectProfilerManager::GetCommands

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/ObjectProfilerManager.h, строка 72 · prototype

```
const FObjectProfilerCommands & UE::Insights::ObjectProfiler::FObjectProfilerManager::GetCommands()
```

[Разбор связанной реализации](symbols-0977.md#sym-976567)

Комментарий исходника

```
@return an instance of the Object Profiler commands.
```

<a id="sym-976590"></a>

## UE::Insights::ObjectProfiler::FObjectProfilerManager::GetActionManager

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/ObjectProfilerManager.h, строка 75 · prototype

```
FObjectProfilerActionManager & UE::Insights::ObjectProfiler::FObjectProfilerManager::GetActionManager()
```

[Разбор связанной реализации](symbols-0977.md#sym-976568)

Комментарий исходника

```
@return an instance of the Object Profiler action manager.
```

<a id="sym-976591"></a>

## UE::Insights::ObjectProfiler::FObjectProfilerManager::GetProfilerWindow

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/ObjectProfilerManager.h, строка 81 · function

```
TSharedPtr<SObjectProfilerWindow> UE::Insights::ObjectProfiler::FObjectProfilerManager::GetProfilerWindow() const
```

Возвращает результат ProfilerWindowWeakPtr.Pin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 81–84

```
83 Возвращает ProfilerWindowWeakPtr.Pin()
```

<a id="sym-976592"></a>

## UE::Insights::ObjectProfiler::FObjectProfilerManager::GetMajorTabId

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/ObjectProfilerManager.h, строка 86 · function

```
const FName & UE::Insights::ObjectProfiler::FObjectProfilerManager::GetMajorTabId() const
```

Границы Ctags · строки 86–86

```
86 Возвращает MajorTabId
```

<a id="sym-976593"></a>

## UE::Insights::ObjectProfiler::FObjectProfilerManager::GetLogListingName

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/ObjectProfilerManager.h, строка 87 · function

```
const FName & UE::Insights::ObjectProfiler::FObjectProfilerManager::GetLogListingName() const
```

Границы Ctags · строки 87–87

```
87 Возвращает LogListingName
```

<a id="sym-976594"></a>

## UE::Insights::ObjectProfiler::FObjectProfilerManager::IsObjectTableTreeViewVisible

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/ObjectProfilerManager.h, строка 93 · function

```
bool UE::Insights::ObjectProfiler::FObjectProfilerManager::IsObjectTableTreeViewVisible() const
```

AST · строки 93–93

```
93 Возвращает bIsObjectTableTreeViewVisible
```

<a id="sym-976595"></a>

## UE::Insights::ObjectProfiler::FObjectProfilerManager::SetObjectTableTreeViewVisible

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/ObjectProfilerManager.h, строка 94 · function

```
void UE::Insights::ObjectProfiler::FObjectProfilerManager::SetObjectTableTreeViewVisible(bool bIsVisible)
```

Выполняет присваивание bIsObjectTableTreeViewVisible из bIsVisible. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 94–94

```
94 Записывает в bIsObjectTableTreeViewVisible значение bIsVisible
```

<a id="sym-976596"></a>

## UE::Insights::ObjectProfiler::FObjectProfilerManager::ShowHideObjectTableTreeView

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/ObjectProfilerManager.h, строка 95 · prototype

```
void UE::Insights::ObjectProfiler::FObjectProfilerManager::ShowHideObjectTableTreeView(bool bIsVisible)
```

[Разбор связанной реализации](symbols-0977.md#sym-976571)

<a id="sym-976597"></a>

## UE::Insights::ObjectProfiler::FObjectProfilerManager::IsObjectDetailsViewVisible

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/ObjectProfilerManager.h, строка 98 · function

```
bool UE::Insights::ObjectProfiler::FObjectProfilerManager::IsObjectDetailsViewVisible() const
```

AST · строки 98–98

```
98 Возвращает bIsObjectDetailsViewVisible
```

<a id="sym-976598"></a>

## UE::Insights::ObjectProfiler::FObjectProfilerManager::SetObjectDetailsViewVisible

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/ObjectProfilerManager.h, строка 99 · function

```
void UE::Insights::ObjectProfiler::FObjectProfilerManager::SetObjectDetailsViewVisible(bool bIsVisible)
```

Выполняет присваивание bIsObjectDetailsViewVisible из bIsVisible. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 99–99

```
99 Записывает в bIsObjectDetailsViewVisible значение bIsVisible
```

<a id="sym-976599"></a>

## UE::Insights::ObjectProfiler::FObjectProfilerManager::ShowHideObjectDetailsView

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/ObjectProfilerManager.h, строка 100 · prototype

```
void UE::Insights::ObjectProfiler::FObjectProfilerManager::ShowHideObjectDetailsView(bool bIsVisible)
```

[Разбор связанной реализации](symbols-0977.md#sym-976572)

<a id="sym-976600"></a>

## UE::Insights::ObjectProfiler::FObjectProfilerManager::IsSegmentedBarGraphVisible

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/ObjectProfilerManager.h, строка 103 · function

```
bool UE::Insights::ObjectProfiler::FObjectProfilerManager::IsSegmentedBarGraphVisible() const
```

AST · строки 103–103

```
103 Возвращает bIsSegmentedBarGraphVisible
```

<a id="sym-976601"></a>

## UE::Insights::ObjectProfiler::FObjectProfilerManager::SetSegmentedBarGraphVisible

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/ObjectProfilerManager.h, строка 104 · function

```
void UE::Insights::ObjectProfiler::FObjectProfilerManager::SetSegmentedBarGraphVisible(bool bIsVisible)
```

Выполняет присваивание bIsSegmentedBarGraphVisible из bIsVisible. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 104–104

```
104 Записывает в bIsSegmentedBarGraphVisible значение bIsVisible
```

<a id="sym-976602"></a>

## UE::Insights::ObjectProfiler::FObjectProfilerManager::ShowHideSegmentedBarGraph

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/ObjectProfilerManager.h, строка 105 · prototype

```
void UE::Insights::ObjectProfiler::FObjectProfilerManager::ShowHideSegmentedBarGraph(bool bIsVisible)
```

[Разбор связанной реализации](symbols-0977.md#sym-976573)

<a id="sym-976603"></a>

## UE::Insights::ObjectProfiler::FObjectProfilerManager::OnSessionChanged

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/ObjectProfilerManager.h, строка 109 · prototype

```
void UE::Insights::ObjectProfiler::FObjectProfilerManager::OnSessionChanged()
```

[Разбор связанной реализации](symbols-0977.md#sym-976570)

<a id="sym-976604"></a>

## UE::Insights::ObjectProfiler::FObjectProfilerManager::BindCommands

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/ObjectProfilerManager.h, строка 113 · prototype

```
void UE::Insights::ObjectProfiler::FObjectProfilerManager::BindCommands()
```

[Разбор связанной реализации](symbols-0977.md#sym-976560)

Комментарий исходника

```
Binds our UI commands to delegates.
```

<a id="sym-976605"></a>

## UE::Insights::ObjectProfiler::FObjectProfilerManager::SpawnTab

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/ObjectProfilerManager.h, строка 116 · prototype

```
TSharedRef<SDockTab> UE::Insights::ObjectProfiler::FObjectProfilerManager::SpawnTab(const FSpawnTabArgs & Args)
```

[Разбор связанной реализации](symbols-0977.md#sym-976563)

Комментарий исходника

```
Called to spawn the Object Profiler major tab.
```

<a id="sym-976606"></a>

## UE::Insights::ObjectProfiler::FObjectProfilerManager::CanSpawnTab

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/ObjectProfilerManager.h, строка 118 · prototype

```
bool UE::Insights::ObjectProfiler::FObjectProfilerManager::CanSpawnTab(const FSpawnTabArgs & Args) const
```

[Разбор связанной реализации](symbols-0977.md#sym-976564)

<a id="sym-976607"></a>

## UE::Insights::ObjectProfiler::FObjectProfilerManager::OnTabClosed

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/ObjectProfilerManager.h, строка 121 · prototype

```
void UE::Insights::ObjectProfiler::FObjectProfilerManager::OnTabClosed(TSharedRef<SDockTab> TabBeingClosed)
```

[Разбор связанной реализации](symbols-0977.md#sym-976565)

Комментарий исходника

```
Callback called when the Object Profiler major tab is closed.
```

<a id="sym-976608"></a>

## UE::Insights::ObjectProfiler::FObjectProfilerManager::Tick

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/ObjectProfilerManager.h, строка 124 · prototype

```
bool UE::Insights::ObjectProfiler::FObjectProfilerManager::Tick(float DeltaTime)
```

[Разбор связанной реализации](symbols-0977.md#sym-976569)

Комментарий исходника

```
Updates this manager, done through FCoreTicker.
```

<a id="sym-976609"></a>

## UE::Insights::ObjectProfiler::FObjectProfilerManager::AssignProfilerWindow

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/ObjectProfilerManager.h, строка 126 · function

```
void UE::Insights::ObjectProfiler::FObjectProfilerManager::AssignProfilerWindow(const TSharedRef<SObjectProfilerWindow> & InProfilerWindow)
```

Выполняет присваивание ProfilerWindowWeakPtr из InProfilerWindow. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 126–129

```
128 Записывает в ProfilerWindowWeakPtr значение InProfilerWindow
```

<a id="sym-976610"></a>

## UE::Insights::ObjectProfiler::FObjectProfilerManager::RemoveProfilerWindow

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/ObjectProfilerManager.h, строка 131 · function

```
void UE::Insights::ObjectProfiler::FObjectProfilerManager::RemoveProfilerWindow()
```

Передаёт управление ProfilerWindowWeakPtr.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 131–134

```
133 Вызывает ProfilerWindowWeakPtr.Reset()
```

<a id="sym-976611"></a>

## UE::Insights::ObjectProfiler::FObjClassBarGraphSegment::FObjClassBarGraphSegment

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/ViewModels/ObjectGroupingByClassCategory.cpp, строка 33 · function

```
UE::Insights::ObjectProfiler::FObjClassBarGraphSegment::FObjClassBarGraphSegment()
```

AST · строки 33–33

```
33 Пустое тело функции.
```

<a id="sym-976612"></a>

## UE::Insights::ObjectProfiler::FObjClassBarGraphSegment::~FObjClassBarGraphSegment

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/ViewModels/ObjectGroupingByClassCategory.cpp, строка 34 · function

```
UE::Insights::ObjectProfiler::FObjClassBarGraphSegment::~FObjClassBarGraphSegment()
```

AST · строки 34–34

```
34 Пустое тело функции.
```

<a id="sym-976613"></a>

## UE::Insights::ObjectProfiler::FObjClassBarGraphSegment::GetSize

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/ViewModels/ObjectGroupingByClassCategory.cpp, строка 36 · function

```
double UE::Insights::ObjectProfiler::FObjClassBarGraphSegment::GetSize() const
```

AST · строки 36–36

```
36 Возвращает Size
```

<a id="sym-976614"></a>

## UE::Insights::ObjectProfiler::FObjClassBarGraphSegment::GetText

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/ViewModels/ObjectGroupingByClassCategory.cpp, строка 37 · function

```
FText UE::Insights::ObjectProfiler::FObjClassBarGraphSegment::GetText() const
```

AST · строки 37–37

```
37 Возвращает Text
```

<a id="sym-976615"></a>

## UE::Insights::ObjectProfiler::FObjClassBarGraphSegment::GetToolTipText

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/ViewModels/ObjectGroupingByClassCategory.cpp, строка 38 · function

```
FText UE::Insights::ObjectProfiler::FObjClassBarGraphSegment::GetToolTipText() const
```

AST · строки 38–38

```
38 Возвращает ToolTipText
```

<a id="sym-976616"></a>

## UE::Insights::ObjectProfiler::FObjClassBarGraphSegment::GetColor

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/ViewModels/ObjectGroupingByClassCategory.cpp, строка 39 · function

```
FLinearColor UE::Insights::ObjectProfiler::FObjClassBarGraphSegment::GetColor() const
```

AST · строки 39–39

```
39 Возвращает Color
```

<a id="sym-976617"></a>

## UE::Insights::ObjectProfiler::FObjClassBarGraphSegment::GetTextColor

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/ViewModels/ObjectGroupingByClassCategory.cpp, строка 40 · function

```
FLinearColor UE::Insights::ObjectProfiler::FObjClassBarGraphSegment::GetTextColor() const
```

AST · строки 40–40

```
40 Возвращает TextColor
```

<a id="sym-976618"></a>

## UE::Insights::ObjectProfiler::INSIGHTS_IMPLEMENT_RTTI

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/ViewModels/ObjectGroupingByClassCategory.cpp, строка 54 · function

```
UE::Insights::ObjectProfiler::INSIGHTS_IMPLEMENT_RTTI(FClassObjectGroupNode)
```

Границы Ctags · строки 54–62

```
61 Пустое тело функции.
```

<a id="sym-976619"></a>

## UE::Insights::ObjectProfiler::FClassObjectGroupNode::~FClassObjectGroupNode

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/ViewModels/ObjectGroupingByClassCategory.cpp, строка 66 · function

```
UE::Insights::ObjectProfiler::FClassObjectGroupNode::~FClassObjectGroupNode()
```

AST · строки 66–68

```
67 Пустое тело функции.
```

<a id="sym-976620"></a>

## UE::Insights::ObjectProfiler::FClassObjectGroupNode::UpdateEstimatedMemory

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/ViewModels/ObjectGroupingByClassCategory.cpp, строка 72 · function

```
void UE::Insights::ObjectProfiler::FClassObjectGroupNode::UpdateEstimatedMemory(int64 TotalMemorySize,bool bUseTotalEstimatedMemory)
```

AST · строки 72–113

```
74 Если (bIsUpdated)
76   Завершает вызов без значения
78 Записывает в bIsUpdated значение true
80 Записывает в SystemMemorySize значение 0
81 Записывает в VideoMemorySize значение 0
82 Записывает в Impact значение 0.0
84 Перебор — for (const auto& Child : GetChildren())
86   Если (Child->Is<FObjectNode>())
88     Объявляет — FObjectNode& ObjNode = Child->As<FObjectNode>();
89     Если (bUseTotalEstimatedMemory)
91       Обновляет SystemMemorySize операцией += с ObjNode.GetTotalSystemMemorySize()
92       Обновляет VideoMemorySize операцией += с ObjNode.GetTotalVideoMemorySize()
94     Иначе
96       Обновляет SystemMemorySize операцией += с ObjNode.GetSystemMemorySize()
97       Обновляет VideoMemorySize операцией += с ObjNode.GetVideoMemorySize()
100   Иначе
100     Если (Child->Is<FClassObjectGroupNode>())
102       Объявляет — FClassObjectGroupNode& ObjClassGroupNode = Child->As<FClassObjectGroupNode>();
103       Вызывает ObjClassGroupNode.UpdateEstimatedMemory(TotalMemorySize, bUseTotalEstimatedMemory)
104       Обновляет SystemMemorySize операцией += с ObjClassGroupNode.GetSystemMemorySize()
105       Обновляет VideoMemorySize операцией += с ObjClassGroupNode.GetVideoMemorySize()
109 Если (TotalMemorySize > 0)
111   Записывает в Impact значение double(SystemMemorySize + VideoMemorySize) / double(TotalMemorySize)
```

<a id="sym-976621"></a>

## UE::Insights::ObjectProfiler::FObjectGroupingByClassImpl::FObjectGroupingByClassImpl

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/ViewModels/ObjectGroupingByClassCategory.cpp, строка 124 · function

```
UE::Insights::ObjectProfiler::FObjectGroupingByClassImpl::FObjectGroupingByClassImpl(FTableTreeNode & InParentGroup,TWeakPtr<FTable> InParentTable,TSharedPtr<SObjectTableTreeView> InObjectTableTreeView)
```

AST · строки 124–134

```
125 Инициализирует — : ParentGroup(InParentGroup) , ParentTable(InParentTable) , ObjectTableTreeView(InObjectTableTreeView)
129 Если (ObjectTableTreeView)
131   Записывает в AssetInfoProvider значение ObjectTableTreeView->GetAssetInfoProvider()
132   Записывает в bUseTotalEstimatedMemory значение ObjectTableTreeView->HasTotalEstimatedMemory()
```

<a id="sym-976622"></a>

## UE::Insights::ObjectProfiler::FObjectGroupingByClassImpl::~FObjectGroupingByClassImpl

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/ViewModels/ObjectGroupingByClassCategory.cpp, строка 135 · function

```
UE::Insights::ObjectProfiler::FObjectGroupingByClassImpl::~FObjectGroupingByClassImpl()
```

AST · строки 135–135

```
135 Пустое тело функции.
```

<a id="sym-976623"></a>

## UE::Insights::ObjectProfiler::FObjectGroupingByClassImpl::AddObject

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/ViewModels/ObjectGroupingByClassCategory.cpp, строка 137 · prototype

```
void UE::Insights::ObjectProfiler::FObjectGroupingByClassImpl::AddObject(FObjectNode & ObjNode)
```

[Разбор связанной реализации](symbols-0977.md#sym-976627)

<a id="sym-976624"></a>

## UE::Insights::ObjectProfiler::FObjectGroupingByClassImpl::GetParentGroupNode

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/ViewModels/ObjectGroupingByClassCategory.cpp, строка 138 · prototype

```
FTableTreeNode & UE::Insights::ObjectProfiler::FObjectGroupingByClassImpl::GetParentGroupNode(uint32 ClassId,TSharedPtr<FObjectNode> ClassNode)
```

[Разбор связанной реализации](symbols-0977.md#sym-976629)

<a id="sym-976625"></a>

## UE::Insights::ObjectProfiler::FObjectGroupingByClassImpl::UpdateEstimatedMemory

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/ViewModels/ObjectGroupingByClassCategory.cpp, строка 139 · prototype

```
void UE::Insights::ObjectProfiler::FObjectGroupingByClassImpl::UpdateEstimatedMemory()
```

[Разбор связанной реализации](symbols-0977.md#sym-976630)

<a id="sym-976626"></a>

## UE::Insights::ObjectProfiler::FObjectGroupingByClassImpl::GetCategoryFromClassNode

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/ViewModels/ObjectGroupingByClassCategory.cpp, строка 142 · prototype

```
const IAssetInfoCategory & UE::Insights::ObjectProfiler::FObjectGroupingByClassImpl::GetCategoryFromClassNode(const FObjectNode & ClassNode)
```

[Разбор связанной реализации](symbols-0977.md#sym-976628)

<a id="sym-976627"></a>

## UE::Insights::ObjectProfiler::FObjectGroupingByClassImpl::AddObject

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/ViewModels/ObjectGroupingByClassCategory.cpp, строка 162 · function

```
void UE::Insights::ObjectProfiler::FObjectGroupingByClassImpl::AddObject(FObjectNode & ObjNode)
```

AST · строки 162–174

```
164 Если (bUseTotalEstimatedMemory)
166   Обновляет TotalSystemMemorySize операцией += с ObjNode.GetTotalSystemMemorySize()
167   Обновляет TotalVideoMemorySize операцией += с ObjNode.GetTotalVideoMemorySize()
169 Иначе
171   Обновляет TotalSystemMemorySize операцией += с ObjNode.GetSystemMemorySize()
172   Обновляет TotalVideoMemorySize операцией += с ObjNode.GetVideoMemorySize()
```

<a id="sym-976628"></a>

## UE::Insights::ObjectProfiler::FObjectGroupingByClassImpl::GetCategoryFromClassNode

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/ViewModels/ObjectGroupingByClassCategory.cpp, строка 178 · function

```
const IAssetInfoCategory & UE::Insights::ObjectProfiler::FObjectGroupingByClassImpl::GetCategoryFromClassNode(const FObjectNode & ClassNode)
```

Границы Ctags · строки 178–201

```
180 Вызывает checkSlow(AssetInfoProvider)
182 Объявляет — const FName ClassName(ClassNode.GetDisplayName().ToString());
183 Объявляет — const IAssetInfoCategory* Category = &AssetInfoProvider->GetClassCategory(ClassName);
185 Если (Category->GetDisplayName().IsEmpty() && ClassNode.Is<FClassObjectNode>() && ensure(ObjectTableTreeView))
189   Объявляет — const FClassObjectNode& Class = ClassNode.As<FClassObjectNode>();
190   Если (Class.GetSuperId() != FObjectNode::InvalidObjectId)
192     Объявляет — TSharedPtr<FObjectNode> SuperClassNode = ObjectTableTreeView->GetObjectNode(Class.GetSuperId());
193     Если (SuperClassNode.IsValid())
195       Возвращает GetCategoryFromClassNode(*SuperClassNode)
200 Возвращает *Category
```

<a id="sym-976629"></a>

## UE::Insights::ObjectProfiler::FObjectGroupingByClassImpl::GetParentGroupNode

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/ViewModels/ObjectGroupingByClassCategory.cpp, строка 205 · function

```
FTableTreeNode & UE::Insights::ObjectProfiler::FObjectGroupingByClassImpl::GetParentGroupNode(uint32 ClassId,TSharedPtr<FObjectNode> ClassNode)
```

Границы Ctags · строки 205–324

```
207 Если (TSharedPtr<FClassObjectGroupNode>* FoundClassGroupNode = AddedClasses.Find(ClassId))
209   Возвращает **FoundClassGroupNode
212 Если (!ClassNode)
214   Если (!InvalidClassGroupNode)
216     Объявляет — const FText InvalidClassDisplayName = LOCTEXT("InvalidClassDisplayName", "<Invalid>");
217     Записывает в InvalidClassGroupNode значение MakeShared<FClassObjectGroupNode>(ParentTable, InvalidClassDisplayName, FObjectNode::InvalidObjectId)
218     Вызывает InvalidClassGroupNode->SetColor(FLinearColor(0.7f, 0.7f, 0.7f, 1.0f))
219     Вызывает ParentGroup.AddChildAndSetParent(InvalidClassGroupNode)
220     Вызывает AddedClasses.Add(FObjectNode::InvalidObjectId, InvalidClassGroupNode)
222   Если (ClassId != FObjectNode::InvalidObjectId)
224     Вызывает AddedClasses.Add(ClassId, InvalidClassGroupNode)
226   Возвращает *InvalidClassGroupNode
229 Если (bShouldCreateCategoryGroups)
233   Если (AssetInfoProvider)
235     Объявляет — auto& Category = GetCategoryFromClassNode(*ClassNode);
236     Если (TSharedPtr<FClassObjectGroupNode>* FoundCategoryGroupNode = AddedCategories.Find(Category.GetId()))
238       Возвращает **FoundCategoryGroupNode
241     Если (Category.GetDisplayName().IsEmpty())
243       Если (!UncategorizedGroupNode)
245         Объявляет — const FText UncategorizedDisplayName = LOCTEXT("UncategorizedDisplayName", "<Uncategorized>");
246         Записывает в UncategorizedGroupNode значение MakeShared<FClassObjectGroupNode>(ParentTable, UncategorizedDisplayName, FObjectNode::InvalidObjectId)
247         Вызывает UncategorizedGroupNode->SetColor(FLinearColor(0.7f, 0.7f, 0.7f, 1.0f))
248         Вызывает ParentGroup.AddChildAndSetParent(UncategorizedGroupNode)
250       Вызывает AddedCategories.Add(Category.GetId(), UncategorizedGroupNode)
251       Вызывает AddedClasses.Add(ClassId, UncategorizedGroupNode)
252       Возвращает *UncategorizedGroupNode
255     Объявляет — TSharedRef<FClassObjectGroupNode> ClassGroupNode = MakeShared<FClassObjectGroupNode>(ParentTable, Category.GetDisplayName(), ClassId);
256     Вызывает ClassGroupNode->SetColor(FLinearColor(1.0f, 1.0f, 1.0f, 1.0f))
257     Вызывает ClassGroupNode->SetIconColor(Category.GetColor())
258     Если (Category.GetIcon())
260       Вызывает ClassGroupNode->SetIcon(Category.GetIcon())
263     Вызывает ParentGroup.AddChildAndSetParent(ClassGroupNode)
264     Вызывает AddedCategories.Add(Category.GetId(), ClassGroupNode)
265     Вызывает AddedClasses.Add(ClassId, ClassGroupNode)
266     Возвращает *ClassGroupNode
268   Иначе
271     Объявляет — TSharedPtr<FClassObjectGroupNode> ClassGroupNode = MakeShared<FClassObjectGroupNode>(ParentTable, ClassNode->GetDisplayName(), ClassId);
272     Вызывает ClassGroupNode->SetColor(FLinearColor(1.0f, 1.0f, 1.0f, 1.0f))
273     Вызывает ParentGroup.AddChildAndSetParent(ClassGroupNode)
274     Вызывает AddedClasses.Add(ClassId, ClassGroupNode)
275     Возвращает *ClassGroupNode
278 Иначе
282   Если (bShouldHideObjectBaseClass)
285     Если (FCString::Strcmp(ClassNode->GetObjectName(), TEXT("Object")) == 0)
287       Возвращает ParentGroup
291   Объявляет — FTableTreeNode* ParentGroupPtr = &ParentGroup;
293   Если (ensure(ClassNode->Is<FClassObjectNode>()))
296     Объявляет — FClassObjectNode& ClassObjectNode = ClassNode->As<FClassObjectNode>();
297     Если (ClassObjectNode.GetSuperId() != FObjectNode::InvalidObjectId)
299       Если (ensure(ObjectTableTreeView))
301         Объявляет — TSharedPtr<FObjectNode> SuperClassNode = ObjectTableTreeView->GetObjectNode(ClassObjectNode.GetSuperId());
302         Записывает в ParentGroupPtr значение &GetParentGroupNode(ClassObjectNode.GetSuperId(), SuperClassNode)
307   Объявляет — TSharedRef<FClassObjectGroupNode> ClassGroupNode = MakeShared<FClassObjectGroupNode>(ParentTable, ClassNode->GetDisplayName(), ClassId);
308   Вызывает ClassGroupNode->SetColor(FLinearColor(1.0f, 1.0f, 0.3f, 1.0f))
310   Если (AssetInfoProvider)
312     Объявляет — auto& Category = GetCategoryFromClassNode(*ClassNode);
313     Вызывает ClassGroupNode->SetIconColor(Category.GetColor())
314     Если (Category.GetIcon())
316       Вызывает ClassGroupNode->SetIcon(Category.GetIcon())
320   Вызывает ParentGroupPtr->AddChildAndSetParent(ClassGroupNode)
321   Вызывает AddedClasses.Add(ClassId, ClassGroupNode)
322   Возвращает *ClassGroupNode
```

<a id="sym-976630"></a>

## UE::Insights::ObjectProfiler::FObjectGroupingByClassImpl::UpdateEstimatedMemory

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/ViewModels/ObjectGroupingByClassCategory.cpp, строка 328 · function

```
void UE::Insights::ObjectProfiler::FObjectGroupingByClassImpl::UpdateEstimatedMemory()
```

AST · строки 328–337

```
331 Объявляет — const int64 TotalMemorySize = TotalSystemMemorySize + TotalVideoMemorySize;
332 Перебор — for (auto& KV : AddedClasses)
334   Объявляет — FClassObjectGroupNode& ClassGroupNode = *KV.Value;
335   Вызывает ClassGroupNode.UpdateEstimatedMemory(TotalMemorySize, bUseTotalEstimatedMemory)
```

<a id="sym-976631"></a>

## UE::Insights::ObjectProfiler::INSIGHTS_IMPLEMENT_RTTI

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/ViewModels/ObjectGroupingByClassCategory.cpp, строка 343 · function

```
UE::Insights::ObjectProfiler::INSIGHTS_IMPLEMENT_RTTI(FObjectGroupingByClass)
```

Границы Ctags · строки 343–352

```
351 Вызывает SetColor(FLinearColor(1.0f, 1.0f, 0.3f, 1.0f))
```

<a id="sym-976632"></a>

## UE::Insights::ObjectProfiler::FObjectGroupingByClass::~FObjectGroupingByClass

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/ViewModels/ObjectGroupingByClassCategory.cpp, строка 356 · function

```
UE::Insights::ObjectProfiler::FObjectGroupingByClass::~FObjectGroupingByClass()
```

AST · строки 356–358

```
357 Пустое тело функции.
```

<a id="sym-976633"></a>

## UE::Insights::ObjectProfiler::FObjectGroupingByClass::GroupNodes

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/ViewModels/ObjectGroupingByClassCategory.cpp, строка 362 · function

```
void UE::Insights::ObjectProfiler::FObjectGroupingByClass::GroupNodes(const TArray<FTableTreeNodePtr> & Nodes,FTableTreeNode & ParentGroup,TWeakPtr<FTable> InParentTable,IAsyncOperationProgress & InAsyncOperationProgress) const
```

AST · строки 362–406

```
368 Вызывает ParentGroup.ClearChildren()
370 Объявляет — FObjectGroupingByClassImpl Impl(ParentGroup, InParentTable, WeakObjectTableTreeView.Pin());
371 Записывает в Impl.bShouldCreateCategoryGroups значение IsCategoryGrouping()
372 Записывает в Impl.bShouldHideObjectBaseClass значение bShouldHideObjectBaseClass
374 Перебор — for (FTableTreeNodePtr NodePtr : Nodes)
376   Если (InAsyncOperationProgress.ShouldCancelAsyncOp())
378     Завершает вызов без значения
381   Если (!NodePtr->Is<FObjectNode>())
383     Вызывает ParentGroup.AddChildAndSetParent(NodePtr)
384     Переходит к следующей итерации — continue;
387   Объявляет — FObjectNode& ObjNode = NodePtr->As<FObjectNode>();
388   Если (ObjNode.GetObjectId() == FObjectNode::InvalidObjectId)
390     Вызывает ParentGroup.AddChildAndSetParent(NodePtr)
391     Переходит к следующей итерации — continue;
394   Вызывает Impl.AddObject(ObjNode)
396   Объявляет — FTableTreeNode& ParentGroupNode = Impl.GetParentGroupNode(ObjNode.GetClassId(), ObjNode.GetClass());
397   Вызывает ParentGroupNode.AddChildAndSetParent(NodePtr)
400 Вызывает Impl.UpdateEstimatedMemory()
402 Если (bShouldUpdateSegmentedBarGraph)
404   Вызывает UpdateSegmentedBarGraph(ParentGroup)
```

<a id="sym-976634"></a>

## UE::Insights::ObjectProfiler::FObjectGroupingByClass::UpdateSegmentedBarGraph

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/ViewModels/ObjectGroupingByClassCategory.cpp, строка 410 · function

```
void UE::Insights::ObjectProfiler::FObjectGroupingByClass::UpdateSegmentedBarGraph(FTableTreeNode & ParentGroup) const
```

AST · строки 410–485

```
412 Если (ParentGroup.GetDisplayName().CompareTo(LOCTEXT("GroupName_All", "All")) != 0)
414   Завершает вызов без значения
417 Объявляет — TSharedPtr<FObjectProfilerManager> ObjectProfilerManager = FObjectProfilerManager::Get();
418 Если (!ObjectProfilerManager)
420   Завершает вызов без значения
423 Объявляет — TSharedPtr<SObjectProfilerWindow> Window = ObjectProfilerManager->GetProfilerWindow();
424 Если (!Window)
426   Завершает вызов без значения
429 Объявляет — TArray<TSharedPtr<IBarGraphSegment>>& Segments = Window->GetSegments();
430 Вызывает Segments.Reset()
432 Объявляет — uint32 NumOtherGroups = 0;
433 Объявляет — double TotalImpact = 0.0;
434 Перебор — for (const auto& Child : ParentGroup.GetChildren())
436   Если (Child->Is<FClassObjectGroupNode>())
438     Объявляет — FClassObjectGroupNode& ObjClassGroupNode = Child->As<FClassObjectGroupNode>();
439     Объявляет — double Impact = ObjClassGroupNode.GetEstimatedMemoryImpact();
440     Если (Impact >= 0.01)
442       Обновляет TotalImpact операцией += с Impact
444       Объявляет — auto Segment = MakeShared<FObjClassBarGraphSegment>();
445       Записывает в Segment->Size значение Impact * 100.0
446       Записывает в Segment->Text значение ObjClassGroupNode.GetDisplayName()
447       Записывает в Segment->ToolTipText значение FText::Format(LOCTEXT("BarGraphSegmentToolTipFmt", "{0} ({1}) -- {2}"), ObjClassGroupNode.GetDisplayName(), FText::AsMemory(ObjClassGroupNode.GetEstimatedMemorySize()), FText::AsPercent(Impact))
451       Записывает в Segment->Color значение ObjClassGroupNode.GetIconColor()
452       Объявляет — const bool bIsDarkColor = (Segment->Color.GetLuminance() < 0.4f);
453       Записывает в Segment->TextColor значение bIsDarkColor ? FLinearColor(1.0f, 1.0f, 1.0f, 1.0f) : FLinearColor(0.0f, 0.0f, 0.0f, 1.0f)
455       Вызывает Segments.Add(Segment)
457     Иначе
459       Операция — ++NumOtherGroups
464 Вызывает Segments.Sort([](const TSharedPtr<IBarGraphSegment>& A, const TSharedPtr<IBarGraphSegment>& B) { return A->GetSize() > B->GetSize(); })
466 Если (TotalImpact < 1.0)
468   Объявляет — auto Segment = MakeShared<FObjClassBarGraphSegment>();
469   Записывает в Segment->Size значение (1.0 - TotalImpact) * 100.0
470   Записывает в Segment->Text значение LOCTEXT("Other", "Other")
471   Записывает в Segment->ToolTipText значение FText::Format(LOCTEXT("OtherTootTipFmt", "Other Object Categories ({0} categories) -- {1}"), FText::AsNumber(NumOtherGroups), FText::AsPercent(1.0 - TotalImpact))
474   Записывает в Segment->Color значение FLinearColor(0.3f, 0.3f, 0.3f, 1.0f)
475   Записывает в Segment->TextColor значение FLinearColor(1.0f, 1.0f, 1.0f, 1.0f)
477   Вызывает Segments.Add(Segment)
480 Объявляет — TSharedPtr<SSegmentedBarGraph> SegmentedBarGraph = Window->GetSegmentedBarGraph();
481 Если (SegmentedBarGraph)
483   Вызывает ExecuteOnGameThread(TEXT("RefreshSegmentedBarGraph"), [SegmentedBarGraph]() { SegmentedBarGraph->RequestGraphRefresh(); })
```

<a id="sym-976635"></a>

## UE::Insights::ObjectProfiler::FObjectGroupingByClass::UpdateSegmentedBarGraph::__anon6b86bd1c0102

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/ViewModels/ObjectGroupingByClassCategory.cpp, строка 464 · function

```
UE::Insights::ObjectProfiler::FObjectGroupingByClass::UpdateSegmentedBarGraph::__anon6b86bd1c0102(const TSharedPtr<IBarGraphSegment>& A, const TSharedPtr<IBarGraphSegment>& B)
```

Лямбда AST · строки 464–464

```
464 Захват лямбды — []
464 Возвращает A->GetSize() > B->GetSize()
```

<a id="sym-976636"></a>

## UE::Insights::ObjectProfiler::FObjectGroupingByClass::UpdateSegmentedBarGraph::__anon6b86bd1c0202

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/ViewModels/ObjectGroupingByClassCategory.cpp, строка 483 · function

```
UE::Insights::ObjectProfiler::FObjectGroupingByClass::UpdateSegmentedBarGraph::__anon6b86bd1c0202()
```

Лямбда AST · строки 483–483

```
483 Захват лямбды — [SegmentedBarGraph]
483 Вызывает SegmentedBarGraph->RequestGraphRefresh()
```

<a id="sym-976637"></a>

## UE::Insights::ObjectProfiler::INSIGHTS_IMPLEMENT_RTTI

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/ViewModels/ObjectGroupingByClassCategory.cpp, строка 491 · function

```
UE::Insights::ObjectProfiler::INSIGHTS_IMPLEMENT_RTTI(FObjectGroupingByClassCategory)
```

Границы Ctags · строки 491–501

```
498 Записывает в ShortName значение LOCTEXT("Grouping_ByClassCategory_ShortName", "Class Category")
499 Записывает в TitleName значение LOCTEXT("Grouping_ByClassCategory_TitleName", "By Class Category")
500 Записывает в Description значение LOCTEXT("Grouping_ByClassCategory_Desc", "Creates a tree based on registered class categories.")
```

<a id="sym-976638"></a>

## UE::Insights::ObjectProfiler::FObjectGroupingByClassCategory::~FObjectGroupingByClassCategory

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/ViewModels/ObjectGroupingByClassCategory.cpp, строка 505 · function

```
UE::Insights::ObjectProfiler::FObjectGroupingByClassCategory::~FObjectGroupingByClassCategory()
```

AST · строки 505–507

```
506 Пустое тело функции.
```

<a id="sym-976639"></a>

## UE::Insights::ObjectProfiler::INSIGHTS_IMPLEMENT_RTTI

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/ViewModels/ObjectGroupingByClassCategory.cpp, строка 513 · function

```
UE::Insights::ObjectProfiler::INSIGHTS_IMPLEMENT_RTTI(FObjectGroupingByClassHierarchy)
```

Границы Ctags · строки 513–523

```
520 Записывает в ShortName значение LOCTEXT("Grouping_ByClassHierarchy_ShortName", "Class Hierarchy")
521 Записывает в TitleName значение LOCTEXT("Grouping_ByClassHierarchy_TitleName", "By Class Hierarchy")
522 Записывает в Description значение LOCTEXT("Grouping_ByClassHierarchy_Desc", "Creates a tree based on object's class hierarchy.")
```

<a id="sym-976640"></a>

## UE::Insights::ObjectProfiler::FObjectGroupingByClassHierarchy::~FObjectGroupingByClassHierarchy

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/ViewModels/ObjectGroupingByClassCategory.cpp, строка 527 · function

```
UE::Insights::ObjectProfiler::FObjectGroupingByClassHierarchy::~FObjectGroupingByClassHierarchy()
```

AST · строки 527–529

```
528 Пустое тело функции.
```

<a id="sym-976641"></a>

## UE::Insights::ObjectProfiler::FObjectGroupingByClass::FObjectGroupingByClass

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/ViewModels/ObjectGroupingByClassCategory.h, строка 23 · prototype

```
UE::Insights::ObjectProfiler::FObjectGroupingByClass::FObjectGroupingByClass(TWeakPtr<SObjectTableTreeView> InTreeView)
```

Реализация для этой записи пока не установлена.

<a id="sym-976642"></a>

## UE::Insights::ObjectProfiler::FObjectGroupingByClass::IsCategoryGrouping

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/ViewModels/ObjectGroupingByClassCategory.h, строка 26 · prototype

```
bool UE::Insights::ObjectProfiler::FObjectGroupingByClass::IsCategoryGrouping() const
```

Явное объявление · строки 26–26

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-976643"></a>

## UE::Insights::ObjectProfiler::FObjectGroupingByClass::ShouldHideObjectBaseClass

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/ViewModels/ObjectGroupingByClassCategory.h, строка 28 · function

```
bool UE::Insights::ObjectProfiler::FObjectGroupingByClass::ShouldHideObjectBaseClass() const
```

AST · строки 28–28

```
28 Возвращает bShouldHideObjectBaseClass
```

<a id="sym-976644"></a>

## UE::Insights::ObjectProfiler::FObjectGroupingByClass::SetShouldHideObjectBaseClass

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/ViewModels/ObjectGroupingByClassCategory.h, строка 29 · function

```
void UE::Insights::ObjectProfiler::FObjectGroupingByClass::SetShouldHideObjectBaseClass(bool bOnOff)
```

Выполняет присваивание bShouldHideObjectBaseClass из bOnOff. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 29–29

```
29 Записывает в bShouldHideObjectBaseClass значение bOnOff
```

<a id="sym-976645"></a>

## UE::Insights::ObjectProfiler::FObjectGroupingByClass::ShouldUpdateSegmentedBarGraph

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/ViewModels/ObjectGroupingByClassCategory.h, строка 31 · function

```
bool UE::Insights::ObjectProfiler::FObjectGroupingByClass::ShouldUpdateSegmentedBarGraph() const
```

AST · строки 31–31

```
31 Возвращает bShouldUpdateSegmentedBarGraph
```

<a id="sym-976646"></a>

## UE::Insights::ObjectProfiler::FObjectGroupingByClass::SetShouldUpdateSegmentedBarGraph

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/ViewModels/ObjectGroupingByClassCategory.h, строка 32 · function

```
void UE::Insights::ObjectProfiler::FObjectGroupingByClass::SetShouldUpdateSegmentedBarGraph(bool bOnOff)
```

Выполняет присваивание bShouldUpdateSegmentedBarGraph из bOnOff. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 32–32

```
32 Записывает в bShouldUpdateSegmentedBarGraph значение bOnOff
```

<a id="sym-976647"></a>

## UE::Insights::ObjectProfiler::FObjectGroupingByClass::GroupNodes

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/ViewModels/ObjectGroupingByClassCategory.h, строка 34 · prototype

```
void UE::Insights::ObjectProfiler::FObjectGroupingByClass::GroupNodes(const TArray<FTableTreeNodePtr> & Nodes,FTableTreeNode & ParentGroup,TWeakPtr<FTable> InParentTable,IAsyncOperationProgress & InAsyncOperationProgress) const
```

[Разбор связанной реализации](symbols-0977.md#sym-976633)

<a id="sym-976648"></a>

## UE::Insights::ObjectProfiler::FObjectGroupingByClass::UpdateSegmentedBarGraph

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/ViewModels/ObjectGroupingByClassCategory.h, строка 37 · prototype

```
void UE::Insights::ObjectProfiler::FObjectGroupingByClass::UpdateSegmentedBarGraph(FTableTreeNode & ParentGroup) const
```

[Разбор связанной реализации](symbols-0977.md#sym-976634)

<a id="sym-976649"></a>

## UE::Insights::ObjectProfiler::FObjectGroupingByClassCategory::FObjectGroupingByClassCategory

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/ViewModels/ObjectGroupingByClassCategory.h, строка 50 · prototype

```
UE::Insights::ObjectProfiler::FObjectGroupingByClassCategory::FObjectGroupingByClassCategory(TWeakPtr<SObjectTableTreeView> InTreeView)
```

Реализация для этой записи пока не установлена.

<a id="sym-976650"></a>

## UE::Insights::ObjectProfiler::FObjectGroupingByClassCategory::IsCategoryGrouping

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/ViewModels/ObjectGroupingByClassCategory.h, строка 53 · function

```
bool UE::Insights::ObjectProfiler::FObjectGroupingByClassCategory::IsCategoryGrouping() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 53–53

```
53 Возвращает true
```

<a id="sym-976651"></a>

## UE::Insights::ObjectProfiler::FObjectGroupingByClassHierarchy::FObjectGroupingByClassHierarchy

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/ViewModels/ObjectGroupingByClassCategory.h, строка 63 · prototype

```
UE::Insights::ObjectProfiler::FObjectGroupingByClassHierarchy::FObjectGroupingByClassHierarchy(TWeakPtr<SObjectTableTreeView> InTreeView)
```

Реализация для этой записи пока не установлена.

<a id="sym-976652"></a>

## UE::Insights::ObjectProfiler::FObjectGroupingByClassHierarchy::IsCategoryGrouping

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/ViewModels/ObjectGroupingByClassCategory.h, строка 66 · function

```
bool UE::Insights::ObjectProfiler::FObjectGroupingByClassHierarchy::IsCategoryGrouping() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 66–66

```
66 Возвращает false
```

<a id="sym-976653"></a>

## UE::Insights::ObjectProfiler::FClassObjectGroupNode::FClassObjectGroupNode

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/ViewModels/ObjectGroupingByClassCategory.h, строка 78 · prototype

```
UE::Insights::ObjectProfiler::FClassObjectGroupNode::FClassObjectGroupNode(TWeakPtr<FTable> InParentTable,const FText & InDisplayName,uint32 InClassId)
```

Реализация для этой записи пока не установлена.

<a id="sym-976654"></a>

## UE::Insights::ObjectProfiler::FClassObjectGroupNode::GetSystemMemorySize

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/ViewModels/ObjectGroupingByClassCategory.h, строка 81 · function

```
int64 UE::Insights::ObjectProfiler::FClassObjectGroupNode::GetSystemMemorySize() const
```

AST · строки 81–81

```
81 Возвращает SystemMemorySize
```

<a id="sym-976655"></a>

## UE::Insights::ObjectProfiler::FClassObjectGroupNode::GetVideoMemorySize

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/ViewModels/ObjectGroupingByClassCategory.h, строка 82 · function

```
int64 UE::Insights::ObjectProfiler::FClassObjectGroupNode::GetVideoMemorySize() const
```

AST · строки 82–82

```
82 Возвращает VideoMemorySize
```

<a id="sym-976656"></a>

## UE::Insights::ObjectProfiler::FClassObjectGroupNode::GetEstimatedMemorySize

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/ViewModels/ObjectGroupingByClassCategory.h, строка 83 · function

```
int64 UE::Insights::ObjectProfiler::FClassObjectGroupNode::GetEstimatedMemorySize() const
```

AST · строки 83–83

```
83 Возвращает SystemMemorySize + VideoMemorySize
```

<a id="sym-976657"></a>

## UE::Insights::ObjectProfiler::FClassObjectGroupNode::GetEstimatedMemoryImpact

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/ViewModels/ObjectGroupingByClassCategory.h, строка 84 · function

```
double UE::Insights::ObjectProfiler::FClassObjectGroupNode::GetEstimatedMemoryImpact() const
```

AST · строки 84–84

```
84 Возвращает Impact
```

<a id="sym-976658"></a>

## UE::Insights::ObjectProfiler::FClassObjectGroupNode::UpdateEstimatedMemory

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/ViewModels/ObjectGroupingByClassCategory.h, строка 86 · prototype

```
void UE::Insights::ObjectProfiler::FClassObjectGroupNode::UpdateEstimatedMemory(int64 TotalMemorySize,bool bUseTotalEstimatedMemory)
```

[Разбор связанной реализации](symbols-0977.md#sym-976620)

<a id="sym-976659"></a>

## UE::Insights::ObjectProfiler::INSIGHTS_IMPLEMENT_RTTI

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/ViewModels/ObjectGroupingByObjectName.cpp, строка 19 · function

```
UE::Insights::ObjectProfiler::INSIGHTS_IMPLEMENT_RTTI(FObjectGroupingByObjectName)
```

Границы Ctags · строки 19–31

```
30 Вызывает SetColor(FLinearColor(1.0f, 0.45f, 0.6f, 1.0f))
```

<a id="sym-976660"></a>

## UE::Insights::ObjectProfiler::FObjectGroupingByObjectName::~FObjectGroupingByObjectName

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/ViewModels/ObjectGroupingByObjectName.cpp, строка 35 · function

```
UE::Insights::ObjectProfiler::FObjectGroupingByObjectName::~FObjectGroupingByObjectName()
```

AST · строки 35–37

```
36 Пустое тело функции.
```

<a id="sym-976661"></a>

## UE::Insights::ObjectProfiler::FObjectGroupingByObjectName::GroupNodes

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/ViewModels/ObjectGroupingByObjectName.cpp, строка 41 · function

```
void UE::Insights::ObjectProfiler::FObjectGroupingByObjectName::GroupNodes(const TArray<FTableTreeNodePtr> & Nodes,FTableTreeNode & ParentGroup,TWeakPtr<FTable> InParentTable,IAsyncOperationProgress & InAsyncOperationProgress) const
```

AST · строки 41–121

```
47 Вызывает ParentGroup.ClearChildren()
49 Объявляет — TArray<TSharedPtr<FObjectNode>> ObjectNodes;
51 Перебор — for (FTableTreeNodePtr NodePtr : Nodes)
53   Если (InAsyncOperationProgress.ShouldCancelAsyncOp())
55     Выходит из ближайшего цикла или switch — break;
58   Если (!NodePtr->Is<FObjectNode>())
60     Вызывает ParentGroup.AddChildAndSetParent(NodePtr)
61     Переходит к следующей итерации — continue;
64   Объявляет — FObjectNode& ObjNode = NodePtr->As<FObjectNode>();
65   Если (ObjNode.GetObjectId() == FObjectNode::InvalidObjectId)
67     Вызывает ParentGroup.AddChildAndSetParent(NodePtr)
68     Переходит к следующей итерации — continue;
71   Вызывает ObjectNodes.Add(StaticCastSharedPtr<FObjectNode>(NodePtr))
74 Вызывает ObjectNodes.Sort([](const TSharedPtr<FObjectNode>& A, const TSharedPtr<FObjectNode>& B) { return FCString::Strcmp(A->GetObjectName(), B->GetObjectName()) < 0; })
79 Объявляет — int32 ObjIndex = 0;
80 Цикл с условием — while (ObjIndex < ObjectNodes.Num())
82   Если (InAsyncOperationProgress.ShouldCancelAsyncOp())
84     Выходит из ближайшего цикла или switch — break;
87   Объявляет — TSharedPtr<FObjectNode>& ObjNode = ObjectNodes[ObjIndex];
89   Объявляет — int32 ObjEndIndex = ObjIndex + 1;
90   Цикл с условием — while (ObjEndIndex < ObjectNodes.Num() && FCString::Strcmp(ObjNode->GetObjectName(), ObjectNodes[ObjEndIndex]->GetObjectName()) == 0)
93     Если (InAsyncOperationProgress.ShouldCancelAsyncOp())
95       Выходит из ближайшего цикла или switch — break;
97     Операция — ++ObjEndIndex
100   Если (ObjEndIndex - ObjIndex > 1)
102     Объявляет — const FText DisplayName = ObjNode->GetDisplayName();
103     Объявляет — auto ObjectGroupNode = MakeShared<FCustomTableTreeNode>(ObjNode->GetParentTable(), DisplayName);
104     Вызывает ObjectGroupNode->SetColor(FBaseTreeNode::GetDefaultIconColor(false))
105     Вызывает ObjectGroupNode->SetIconColor(FBaseTreeNode::GetDefaultIconColor(true))
106     Вызывает ObjectGroupNode->SetIcon(FInsightsStyle::GetBrush("Icons.UObject.Group.TreeItem"))
108     Цикл — for (int32 Index = ObjIndex; Index < ObjEndIndex; ++Index)
110       Вызывает ObjectGroupNode->AddChildAndSetParent(ObjectNodes[Index])
112     Вызывает ParentGroup.AddChildAndSetParent(ObjectGroupNode)
114   Иначе
116     Вызывает ParentGroup.AddChildAndSetParent(ObjNode)
119   Записывает в ObjIndex значение ObjEndIndex
```

<a id="sym-976662"></a>

## UE::Insights::ObjectProfiler::FObjectGroupingByObjectName::GroupNodes::__anoncb4c19e00102

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/ViewModels/ObjectGroupingByObjectName.cpp, строка 75 · function

```
UE::Insights::ObjectProfiler::FObjectGroupingByObjectName::GroupNodes::__anoncb4c19e00102(const TSharedPtr<FObjectNode>& A, const TSharedPtr<FObjectNode>& B)
```

Лямбда AST · строки 75–77

```
74 Захват лямбды — []
76 Возвращает FCString::Strcmp(A->GetObjectName(), B->GetObjectName()) < 0
```

<a id="sym-976663"></a>

## UE::Insights::ObjectProfiler::FObjectGroupingByObjectName::FObjectGroupingByObjectName

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/ViewModels/ObjectGroupingByObjectName.h, строка 22 · prototype

```
UE::Insights::ObjectProfiler::FObjectGroupingByObjectName::FObjectGroupingByObjectName()
```

Реализация для этой записи пока не установлена.

<a id="sym-976664"></a>

## UE::Insights::ObjectProfiler::FObjectGroupingByObjectName::GroupNodes

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/ViewModels/ObjectGroupingByObjectName.h, строка 25 · prototype

```
void UE::Insights::ObjectProfiler::FObjectGroupingByObjectName::GroupNodes(const TArray<FTableTreeNodePtr> & Nodes,FTableTreeNode & ParentGroup,TWeakPtr<FTable> InParentTable,IAsyncOperationProgress & InAsyncOperationProgress) const
```

[Разбор связанной реализации](symbols-0977.md#sym-976661)

<a id="sym-976665"></a>

## UE::Insights::ObjectProfiler::INSIGHTS_IMPLEMENT_RTTI

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/ViewModels/ObjectGroupingByOuter.cpp, строка 19 · function

```
UE::Insights::ObjectProfiler::INSIGHTS_IMPLEMENT_RTTI(FObjectGroupingByOuter)
```

Границы Ctags · строки 19–31

```
30 Вызывает SetColor(FLinearColor(1.0f, 0.45f, 0.6f, 1.0f))
```

<a id="sym-976666"></a>

## UE::Insights::ObjectProfiler::FObjectGroupingByOuter::~FObjectGroupingByOuter

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/ViewModels/ObjectGroupingByOuter.cpp, строка 35 · function

```
UE::Insights::ObjectProfiler::FObjectGroupingByOuter::~FObjectGroupingByOuter()
```

AST · строки 35–37

```
36 Пустое тело функции.
```

<a id="sym-976667"></a>

## UE::Insights::ObjectProfiler::FObjectGroupingByOuter::GroupNodes

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/ViewModels/ObjectGroupingByOuter.cpp, строка 41 · function

```
void UE::Insights::ObjectProfiler::FObjectGroupingByOuter::GroupNodes(const TArray<FTableTreeNodePtr> & Nodes,FTableTreeNode & ParentGroup,TWeakPtr<FTable> InParentTable,IAsyncOperationProgress & InAsyncOperationProgress) const
```

AST · строки 41–75

```
47 Вызывает ParentGroup.ClearChildren()
48 Записывает в ParentGroupPtr значение &ParentGroup
50 Перебор — for (FTableTreeNodePtr NodePtr : Nodes)
52   Если (InAsyncOperationProgress.ShouldCancelAsyncOp())
54     Выходит из ближайшего цикла или switch — break;
57   Если (!NodePtr->Is<FObjectNode>())
59     Вызывает ParentGroup.AddChildAndSetParent(NodePtr)
60     Переходит к следующей итерации — continue;
63   Объявляет — FObjectNode& ObjNode = NodePtr->As<FObjectNode>();
64   Если (ObjNode.GetObjectId() == FObjectNode::InvalidObjectId)
66     Вызывает ParentGroup.AddChildAndSetParent(NodePtr)
67     Переходит к следующей итерации — continue;
70   Объявляет — TSharedPtr<FObjectNode> NewNode = AddObject(ObjNode);
71   Вызывает NewNode->ResetIsMissing()
74 Вызывает ObjectNodes.Reset()
```

<a id="sym-976668"></a>

## UE::Insights::ObjectProfiler::FObjectGroupingByOuter::AddObject

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/ViewModels/ObjectGroupingByOuter.cpp, строка 79 · function

```
TSharedPtr<FObjectNode> UE::Insights::ObjectProfiler::FObjectGroupingByOuter::AddObject(FObjectNode & ObjNode) const
```

AST · строки 79–140

```
81 Объявляет — const uint32 ObjId = ObjNode.GetObjectId();
82 Если (ObjId >= uint32(ObjectNodes.Num()))
84   Вызывает ObjectNodes.AddDefaulted(ObjId - ObjectNodes.Num() + 1)
86 Если (ObjectNodes[ObjId].IsValid())
88   Возвращает ObjectNodes[ObjId]
91 Объявляет — TSharedPtr<FObjectNode> NewNode = FObjectNode::Clone(ObjNode);
92 Вызывает NewNode->SetIsMissing()
93 Записывает в ObjectNodes[ObjId] значение NewNode
95 Если (bCreateChildrenSubGroups)
97   Объявляет — TSharedPtr<FObjectNode> Outer = ObjNode.GetOuter();
98   Если (!Outer.IsValid())
101     Объявляет — auto ObjectGroupNode = CreateObjectGroupNode(ObjNode);
102     Вызывает ObjectGroupNode->AddChildAndSetParent(NewNode)
103     Вызывает ParentGroupPtr->AddChildAndSetParent(ObjectGroupNode)
104     Возвращает NewNode
108   Объявляет — TSharedPtr<FObjectNode> OuterClone = AddObject(*Outer);
109   Объявляет — auto OuterParentGroup = OuterClone->GetParent();
110   Вызывает check(OuterParentGroup.IsValid() && OuterParentGroup->Is<FCustomTableTreeNode>())
111   Если (OuterParentGroup->GetChildrenCount() == 1)
113     Объявляет — auto ChildrenGroupNode = MakeShared<FCustomTableTreeNode>(ObjNode.GetParentTable(), LOCTEXT("GroupName_Children", "Children"));
114     Вызывает OuterParentGroup->AddChildAndSetParent(ChildrenGroupNode)
116   Вызывает check(OuterParentGroup->GetChildrenCount() > 1)
117   Объявляет — auto ChildrenGroupNode = OuterParentGroup->GetChildren()[1];
118   Вызывает check(ChildrenGroupNode->Is<FCustomTableTreeNode>())
121   Объявляет — auto ObjectGroupNode = CreateObjectGroupNode(ObjNode);
122   Вызывает ObjectGroupNode->AddChildAndSetParent(NewNode)
123   Вызывает ChildrenGroupNode->AddChildAndSetParent(ObjectGroupNode)
124   Возвращает NewNode
126 Иначе
128   Объявляет — TSharedPtr<FObjectNode> Outer = ObjNode.GetOuter();
129   Если (!Outer.IsValid())
131     Вызывает ParentGroupPtr->AddChildAndSetParent(NewNode)
132     Возвращает NewNode
135   Объявляет — TSharedPtr<FObjectNode> OuterClone = AddObject(*Outer);
136   Вызывает OuterClone->InitGroupData()
137   Вызывает OuterClone->AddChildAndSetParent(NewNode)
138   Возвращает NewNode
```

<a id="sym-976669"></a>

## UE::Insights::ObjectProfiler::FObjectGroupingByOuter::CreateObjectGroupNode

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/ViewModels/ObjectGroupingByOuter.cpp, строка 144 · function

```
TSharedPtr<FCustomTableTreeNode> UE::Insights::ObjectProfiler::FObjectGroupingByOuter::CreateObjectGroupNode(FObjectNode & ObjNode) const
```

AST · строки 144–150

```
146 Объявляет — const FText DisplayName = ObjNode.GetDisplayName();
147 Объявляет — auto ObjectGroupNode = MakeShared<FCustomTableTreeNode>(ObjNode.GetParentTable(), DisplayName);
148 Вызывает ObjectGroupNode->SetColor(FLinearColor(0.9f, 0.9f, 1.0f, 1.0f))
149 Возвращает ObjectGroupNode
```

<a id="sym-976670"></a>

## UE::Insights::ObjectProfiler::FObjectGroupingByOuter::FObjectGroupingByOuter

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/ViewModels/ObjectGroupingByOuter.h, строка 22 · prototype

```
UE::Insights::ObjectProfiler::FObjectGroupingByOuter::FObjectGroupingByOuter()
```

Реализация для этой записи пока не установлена.

<a id="sym-976671"></a>

## UE::Insights::ObjectProfiler::FObjectGroupingByOuter::GroupNodes

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/ViewModels/ObjectGroupingByOuter.h, строка 25 · prototype

```
void UE::Insights::ObjectProfiler::FObjectGroupingByOuter::GroupNodes(const TArray<FTableTreeNodePtr> & Nodes,FTableTreeNode & ParentGroup,TWeakPtr<FTable> InParentTable,IAsyncOperationProgress & InAsyncOperationProgress) const
```

[Разбор связанной реализации](symbols-0977.md#sym-976667)

<a id="sym-976672"></a>

## UE::Insights::ObjectProfiler::FObjectGroupingByOuter::AddObject

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/ViewModels/ObjectGroupingByOuter.h, строка 28 · prototype

```
TSharedPtr<FObjectNode> UE::Insights::ObjectProfiler::FObjectGroupingByOuter::AddObject(FObjectNode & ObjNode) const
```

[Разбор связанной реализации](symbols-0977.md#sym-976668)

<a id="sym-976673"></a>

## UE::Insights::ObjectProfiler::FObjectGroupingByOuter::CreateObjectGroupNode

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/ViewModels/ObjectGroupingByOuter.h, строка 29 · prototype

```
TSharedPtr<FCustomTableTreeNode> UE::Insights::ObjectProfiler::FObjectGroupingByOuter::CreateObjectGroupNode(FObjectNode & ObjNode) const
```

[Разбор связанной реализации](symbols-0977.md#sym-976669)

<a id="sym-976674"></a>

## UE::Insights::ObjectProfiler::INSIGHTS_IMPLEMENT_RTTI

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/ViewModels/ObjectNode.cpp, строка 17 · function

```
FObjectNode UE::Insights::ObjectProfiler::INSIGHTS_IMPLEMENT_RTTI(FFieldObjectNode)
```

Границы Ctags · строки 17–40

```
39 Пустое тело функции.
```

<a id="sym-976675"></a>

## UE::Insights::ObjectProfiler::FObjectNode::FObjectNode

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/ViewModels/ObjectNode.cpp, строка 44 · function

```
UE::Insights::ObjectProfiler::FObjectNode::FObjectNode(const FObjectNode & Clone)
```

AST · строки 44–66

```
45 Инициализирует — : FTableTreeNode(Clone.GetParentTable(), int32(Clone.ObjectId)) , ObjectId(Clone.ObjectId) , ClassId(Clone.ClassId) , OuterId(Clone.OuterId) , ObjectFlags(Clone.ObjectFlags) , ClassName(Clone.ClassName) , Class(Clone.Class) , Outer(Clone.Outer) , ObjectName(Clone.ObjectName) , VersePath(Clone.VersePath) , ObjectPath(Clone.ObjectPath) , SystemMemorySize(Clone.SystemMemorySize) , VideoMemorySize(Clone.VideoMemorySize) , TotalSystemMemorySize(Clone.TotalSystemMemorySize) , TotalVideoMemorySize(Clone.TotalVideoMemorySize) , InternalFlags(Clone.InternalFlags) , MatchedAsset(Clone.MatchedAsset) , MatchedActors(Clone.MatchedActors) , bIdentityMasked(Clone.bIdentityMasked) , bIsOwnedByCurrentProject(Clone.bIsOwnedByCurrentProject)
65 Пустое тело функции.
```

<a id="sym-976676"></a>

## UE::Insights::ObjectProfiler::FObjectNode::FObjectNode

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/ViewModels/ObjectNode.cpp, строка 70 · function

```
UE::Insights::ObjectProfiler::FObjectNode::FObjectNode(TWeakPtr<FObjectTable> InParentTable)
```

AST · строки 70–73

```
71 Инициализирует — : FTableTreeNode(InParentTable)
72 Пустое тело функции.
```

<a id="sym-976677"></a>

## UE::Insights::ObjectProfiler::FObjectNode::GetDisplayName

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/ViewModels/ObjectNode.cpp, строка 77 · function

```
const FText UE::Insights::ObjectProfiler::FObjectNode::GetDisplayName() const
```

AST · строки 77–84

```
79 Если (bIdentityMasked)
81   Возвращает NSLOCTEXT("UE::Insights::ObjectProfiler", "MaskedFortniteAsset", "Fortnite Asset")
83 Возвращает FText::FromString(ObjectName)
```

<a id="sym-976678"></a>

## UE::Insights::ObjectProfiler::FObjectNode::GetExtraDisplayName

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/ViewModels/ObjectNode.cpp, строка 88 · function

```
const FText UE::Insights::ObjectProfiler::FObjectNode::GetExtraDisplayName() const
```

Возвращает результат FText::GetEmpty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 88–91

```
90 Возвращает FText::GetEmpty()
```

<a id="sym-976679"></a>

## UE::Insights::ObjectProfiler::FObjectNode::HasExtraDisplayName

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/ViewModels/ObjectNode.cpp, строка 95 · function

```
bool UE::Insights::ObjectProfiler::FObjectNode::HasExtraDisplayName() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 95–98

```
97 Возвращает false
```

<a id="sym-976680"></a>

## UE::Insights::ObjectProfiler::FObjectNode::GetTooltipText

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/ViewModels/ObjectNode.cpp, строка 102 · function

```
const FText UE::Insights::ObjectProfiler::FObjectNode::GetTooltipText() const
```

Возвращает результат FText::GetEmpty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 102–105

```
104 Возвращает FText::GetEmpty()
```

<a id="sym-976681"></a>

## UE::Insights::ObjectProfiler::FObjectNode::GetIcon

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/ViewModels/ObjectNode.cpp, строка 109 · function

```
const FSlateBrush * UE::Insights::ObjectProfiler::FObjectNode::GetIcon() const
```

Возвращает результат FInsightsStyle::GetBrush с аргументами "Icons.UObject.TreeItem". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 109–112

```
111 Возвращает FInsightsStyle::GetBrush("Icons.UObject.TreeItem")
```

<a id="sym-976682"></a>

## UE::Insights::ObjectProfiler::FObjectNode::GetIconColor

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/ViewModels/ObjectNode.cpp, строка 116 · function

```
FLinearColor UE::Insights::ObjectProfiler::FObjectNode::GetIconColor() const
```

AST · строки 116–119

```
118 Возвращает GetDefaultColor(IsGroup())
```

<a id="sym-976683"></a>

## UE::Insights::ObjectProfiler::FObjectNode::GetColor

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/ViewModels/ObjectNode.cpp, строка 123 · function

```
FLinearColor UE::Insights::ObjectProfiler::FObjectNode::GetColor() const
```

AST · строки 123–137

```
125 Если (ObjectId == InvalidObjectId)
127   Возвращает GetDefaultIconColor(true)
129 Иначе
129   Если (IsMissing())
131     Возвращает FLinearColor(1.0f, 0.7f, 0.7f, 1.0f)
133   Иначе
135     Возвращает GetDefaultIconColor(false)
```

<a id="sym-976684"></a>

## UE::Insights::ObjectProfiler::FObjectNode::GetPackage

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/ViewModels/ObjectNode.cpp, строка 141 · function

```
TSharedPtr<FObjectNode> UE::Insights::ObjectProfiler::FObjectNode::GetPackage() const
```

AST · строки 141–149

```
143 Объявляет — TSharedPtr<FObjectNode> Package = GetOuter();
144 Если (Package.IsValid())
146   Возвращает Package->IsPackage() ? Package : Package->GetPackage()
148 Возвращает nullptr
```

<a id="sym-976685"></a>

## UE::Insights::ObjectProfiler::FObjectNode::InitObjectPath

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/ViewModels/ObjectNode.cpp, строка 153 · function

```
void UE::Insights::ObjectProfiler::FObjectNode::InitObjectPath()
```

AST · строки 153–213

```
155 Если (!ObjectPath.IsEmpty())
157   Завершает вызов без значения
160 Объявляет — auto GetResolvedObjectPath = [](const FObjectNode* Node) { return Node->GetSourcePackageName() ? Node->GetSourcePackageName() : Node->GetObjectName(); };
165 Объявляет — TSharedPtr<FObjectNode> ObjectOuter = GetOuter();
168 Если (!ObjectOuter)
171   Записывает в ObjectPath значение GetResolvedObjectPath(this)
172   Завершает вызов без значения
176 Если (!ObjectOuter->GetOuter())
179   Объявляет — TStringBuilder<1024> Path;
180   Вызывает Path.Append(GetResolvedObjectPath(ObjectOuter.Get()))
181   Вызывает Path.AppendChar(TEXT('.'))
182   Вызывает Path.Append(GetObjectName())
183   Записывает в ObjectPath значение Path.ToView()
184   Завершает вызов без значения
188 Объявляет — TArray<const TCHAR*, TInlineAllocator<64>> SubObjectPath;
190 Объявляет — const FObjectNode* CurrentObject = this;
191 Объявляет — const FObjectNode* CurrentObjectOuter = ObjectOuter.Get();
193 Цикл с условием — while (CurrentObjectOuter->GetOuter())
195   Вызывает SubObjectPath.Push(CurrentObject->GetObjectName())
196   Записывает в CurrentObject значение CurrentObjectOuter
197   Записывает в CurrentObjectOuter значение CurrentObject->GetOuter().Get()
200 Объявляет — TStringBuilder<1024> Path;
201 Вызывает Path.Append(GetResolvedObjectPath(CurrentObjectOuter))
202 Вызывает Path.AppendChar(TEXT('.'))
203 Вызывает Path.Append(CurrentObject->GetObjectName())
204 Вызывает Path.AppendChar(TEXT(':'))
205 Цикл с условием — while (!SubObjectPath.IsEmpty())
207   Объявляет — const TCHAR* ObjName = SubObjectPath.Pop(EAllowShrinking::No);
208   Вызывает Path.Append(ObjName)
209   Вызывает Path.AppendChar(TEXT('.'))
211 Вызывает Path.RemoveSuffix(1)
212 Записывает в ObjectPath значение Path.ToView()
```

<a id="sym-976686"></a>

## UE::Insights::ObjectProfiler::FObjectNode::InitObjectPath::__anon8472d4a80102

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/ViewModels/ObjectNode.cpp, строка 161 · function

```
UE::Insights::ObjectProfiler::FObjectNode::InitObjectPath::__anon8472d4a80102(const FObjectNode* Node)
```

Лямбда AST · строки 161–163

```
160 Захват лямбды — []
162 Возвращает Node->GetSourcePackageName() ? Node->GetSourcePackageName() : Node->GetObjectName()
```

<a id="sym-976687"></a>

## UE::Insights::ObjectProfiler::FObjectNode::ConvertObjectPath

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/ViewModels/ObjectNode.cpp, строка 217 · function

```
void UE::Insights::ObjectProfiler::FObjectNode::ConvertObjectPath(const TSharedPtr<IAssetInfoProvider> & Provider)
```

Передаёт управление Provider->ConvertRuntimePathToEditorPath с аргументами ObjectPath. Сам вызов записан как отдельная инструкция.

AST · строки 217–220

```
219 Вызывает Provider->ConvertRuntimePathToEditorPath(ObjectPath)
```

<a id="sym-976688"></a>

## UE::Insights::ObjectProfiler::FObjectNode::GetEstimatedMemorySize

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/ViewModels/ObjectNode.cpp, строка 223 · function

```
int64 UE::Insights::ObjectProfiler::FObjectNode::GetEstimatedMemorySize(const FBaseTreeNode & Node)
```

AST · строки 223–244

```
225 Если (Node.Is<FObjectNode>())
227   Возвращает Node.As<FObjectNode>().GetEstimatedMemorySize()
230 Если (Node.IsGroup() && Node.Is<FTableTreeNode>())
232   Объявляет — const FTableTreeNode& TableNode = Node.As<FTableTreeNode>();
233   Если (TableNode.HasAggregatedValue(FObjectTableColumns::EstimatedSizeColumnId))
235     Объявляет — const FTableCellValue& Size = TableNode.GetAggregatedValue(FObjectTableColumns::EstimatedSizeColumnId);
236     Если (Size.DataType == ETableCellDataType::Int64)
238       Возвращает Size.Int64
243 Возвращает 0
```

<a id="sym-976689"></a>

## UE::Insights::ObjectProfiler::FObjectNode::GetTotalEstimatedMemorySize

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/ViewModels/ObjectNode.cpp, строка 249 · function

```
int64 UE::Insights::ObjectProfiler::FObjectNode::GetTotalEstimatedMemorySize(const FBaseTreeNode & Node)
```

AST · строки 249–270

```
251 Если (Node.Is<FObjectNode>())
253   Возвращает Node.As<FObjectNode>().GetTotalEstimatedMemorySize()
256 Если (Node.IsGroup() && Node.Is<FTableTreeNode>())
258   Объявляет — const FTableTreeNode& TableNode = Node.As<FTableTreeNode>();
259   Если (TableNode.HasAggregatedValue(FObjectTableColumns::TotalEstimatedSizeColumnId))
261     Объявляет — const FTableCellValue& Size = TableNode.GetAggregatedValue(FObjectTableColumns::TotalEstimatedSizeColumnId);
262     Если (Size.DataType == ETableCellDataType::Int64)
264       Возвращает Size.Int64
269 Возвращает 0
```

<a id="sym-976690"></a>

## UE::Insights::ObjectProfiler::FObjectNode::GetEstimatedMemoryImpact

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/ViewModels/ObjectNode.cpp, строка 275 · function

```
TOptional<double> UE::Insights::ObjectProfiler::FObjectNode::GetEstimatedMemoryImpact(const FBaseTreeNode & Node)
```

AST · строки 275–303

```
277 Объявляет — const int64 EstimatedSize = FObjectNode::GetEstimatedMemorySize(Node);
278 Если (EstimatedSize > 0)
280   Объявляет — TSharedPtr<FBaseTreeNode> ParentNode = Node.GetParent();
281   Если (ParentNode.IsValid())
284     Цикл с условием — while (true)
286       Объявляет — TSharedPtr<FBaseTreeNode> ParentParentNode = ParentNode->GetParent();
287       Если (!ParentParentNode.IsValid())
289         Выходит из ближайшего цикла или switch — break;
291       Записывает в ParentNode значение ParentParentNode
294     Объявляет — const int64 ParentEstimatedMemSize = FObjectNode::GetEstimatedMemorySize(*ParentNode);
295     Если (ParentEstimatedMemSize > 0)
297       Объявляет — const double Ratio = double(EstimatedSize) / double(ParentEstimatedMemSize);
298       Возвращает Ratio
302 Возвращает TOptional<double>()
```

<a id="sym-976691"></a>

## UE::Insights::ObjectProfiler::FObjectNode::GetEstimatedMemoryImpact

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/ViewModels/ObjectNode.cpp, строка 307 · function

```
double UE::Insights::ObjectProfiler::FObjectNode::GetEstimatedMemoryImpact() const
```

AST · строки 307–334

```
309 Объявляет — const int64 EstimatedMemSize = GetEstimatedMemorySize();
310 Если (EstimatedMemSize > 0)
312   Объявляет — TSharedPtr<FBaseTreeNode> ParentNode = GetParent();
313   Если (ParentNode.IsValid())
316     Цикл с условием — while (true)
318       Объявляет — TSharedPtr<FBaseTreeNode> ParentParentNode = ParentNode->GetParent();
319       Если (!ParentParentNode.IsValid())
321         Выходит из ближайшего цикла или switch — break;
323       Записывает в ParentNode значение ParentParentNode
326     Объявляет — const int64 ParentEstimatedMemSize = FObjectNode::GetEstimatedMemorySize(*ParentNode);
327     Если (ParentEstimatedMemSize > 0)
329       Возвращает double(EstimatedMemSize) / double(ParentEstimatedMemSize)
333 Возвращает 0.0
```

<a id="sym-976692"></a>

## UE::Insights::ObjectProfiler::FObjectNode::GetTotalEstimatedMemoryImpact

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/ViewModels/ObjectNode.cpp, строка 339 · function

```
TOptional<double> UE::Insights::ObjectProfiler::FObjectNode::GetTotalEstimatedMemoryImpact(const FBaseTreeNode & Node)
```

AST · строки 339–367

```
341 Объявляет — const int64 EstimatedSize = FObjectNode::GetTotalEstimatedMemorySize(Node);
342 Если (EstimatedSize > 0)
344   Объявляет — TSharedPtr<FBaseTreeNode> ParentNode = Node.GetParent();
345   Если (ParentNode.IsValid())
348     Цикл с условием — while (true)
350       Объявляет — TSharedPtr<FBaseTreeNode> ParentParentNode = ParentNode->GetParent();
351       Если (!ParentParentNode.IsValid())
353         Выходит из ближайшего цикла или switch — break;
355       Записывает в ParentNode значение ParentParentNode
358     Объявляет — const int64 ParentEstimatedMemSize = FObjectNode::GetTotalEstimatedMemorySize(*ParentNode);
359     Если (ParentEstimatedMemSize > 0)
361       Объявляет — const double Ratio = double(EstimatedSize) / double(ParentEstimatedMemSize);
362       Возвращает Ratio
366 Возвращает TOptional<double>()
```

<a id="sym-976693"></a>

## UE::Insights::ObjectProfiler::FObjectNode::GetTotalEstimatedMemoryImpact

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/ViewModels/ObjectNode.cpp, строка 371 · function

```
double UE::Insights::ObjectProfiler::FObjectNode::GetTotalEstimatedMemoryImpact() const
```

AST · строки 371–398

```
373 Объявляет — const int64 EstimatedMemSize = GetTotalEstimatedMemorySize();
374 Если (EstimatedMemSize > 0)
376   Объявляет — TSharedPtr<FBaseTreeNode> ParentNode = GetParent();
377   Если (ParentNode.IsValid())
380     Цикл с условием — while (true)
382       Объявляет — TSharedPtr<FBaseTreeNode> ParentParentNode = ParentNode->GetParent();
383       Если (!ParentParentNode.IsValid())
385         Выходит из ближайшего цикла или switch — break;
387       Записывает в ParentNode значение ParentParentNode
390     Объявляет — const int64 ParentEstimatedMemSize = FObjectNode::GetTotalEstimatedMemorySize(*ParentNode);
391     Если (ParentEstimatedMemSize > 0)
393       Возвращает double(EstimatedMemSize) / double(ParentEstimatedMemSize)
397 Возвращает 0.0
```

<a id="sym-976694"></a>

## UE::Insights::ObjectProfiler::FObjectNode::GetNumReferences

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/ViewModels/ObjectNode.cpp, строка 403 · function

```
uint32 UE::Insights::ObjectProfiler::FObjectNode::GetNumReferences(const FBaseTreeNode & Node)
```

AST · строки 403–424

```
405 Если (Node.Is<FObjectNode>())
407   Возвращает Node.As<FObjectNode>().GetNumReferences()
410 Если (Node.IsGroup() && Node.Is<FTableTreeNode>())
412   Объявляет — const FTableTreeNode& TableNode = Node.As<FTableTreeNode>();
413   Если (TableNode.HasAggregatedValue(FObjectTableColumns::ReferencesColumnId))
415     Объявляет — const FTableCellValue& NumRefs = TableNode.GetAggregatedValue(FObjectTableColumns::ReferencesColumnId);
416     Если (NumRefs.DataType == ETableCellDataType::Int64)
418       Возвращает uint32(NumRefs.Int64)
423 Возвращает 0
```

<a id="sym-976695"></a>

## UE::Insights::ObjectProfiler::FObjectNode::MakeAssetData

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/ViewModels/ObjectNode.cpp, строка 428 · function

```
FAssetData UE::Insights::ObjectProfiler::FObjectNode::MakeAssetData()
```

AST · строки 428–452

```
430 Объявляет — FString LongPackageName;
431 Объявляет — TSharedPtr<FObjectNode> Package = GetPackage();
432 Если (Package.IsValid())
434   Записывает в LongPackageName значение Package->GetObjectPath()
437 Объявляет — FName AssetClassPackageName;
438 Объявляет — FName AssetClassName;
439 Объявляет — TSharedPtr<FObjectNode> ClassObject = GetClass();
440 Если (ClassObject.IsValid())
442   Объявляет — TSharedPtr<FObjectNode> ClassPackage = ClassObject->GetPackage();
443   Если (ClassPackage)
445     Записывает в AssetClassPackageName значение ClassPackage->GetObjectName()
447   Записывает в AssetClassName значение ClassObject->GetObjectName()
449 Объявляет — FTopLevelAssetPath AssetClassPathName{ AssetClassPackageName , AssetClassName };
451 Возвращает FAssetData(LongPackageName, ObjectPath, AssetClassPathName)
```

<a id="sym-976696"></a>

## UE::Insights::ObjectProfiler::FObjectNode::Clone

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/ViewModels/ObjectNode.cpp, строка 457 · function

```
TSharedRef<FObjectNode> UE::Insights::ObjectProfiler::FObjectNode::Clone(FObjectNode & InNode)
```

AST · строки 457–480

```
459 Если (InNode.Is<FPackageObjectNode>())
461   Возвращает MakeShared<FPackageObjectNode>(InNode.As<FPackageObjectNode>())
463 Если (InNode.Is<FFunctionObjectNode>())
465   Возвращает MakeShared<FFunctionObjectNode>(InNode.As<FFunctionObjectNode>())
467 Если (InNode.Is<FClassObjectNode>())
469   Возвращает MakeShared<FClassObjectNode>(InNode.As<FClassObjectNode>())
471 Если (InNode.Is<FStructObjectNode>())
473   Возвращает MakeShared<FStructObjectNode>(InNode.As<FStructObjectNode>())
475 Если (InNode.Is<FFieldObjectNode>())
477   Возвращает MakeShared<FFieldObjectNode>(InNode.As<FFieldObjectNode>())
479 Возвращает MakeShared<FObjectNode>(InNode)
```

<a id="sym-976697"></a>

## UE::Insights::ObjectProfiler::FFieldObjectNode::FFieldObjectNode

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/ViewModels/ObjectNode.cpp, строка 486 · function

```
UE::Insights::ObjectProfiler::FFieldObjectNode::FFieldObjectNode(TWeakPtr<FObjectTable> InParentTable,const TraceServices::FObjectInfo & ObjectInfo)
```

AST · строки 486–490

```
487 Инициализирует — : FObjectNode(InParentTable, ObjectInfo)
489 Вызывает ensure(EnumHasAnyFlags(ObjectInfo.FlagsEx, TraceServices::EObjectInfoFlags::IsField))
```

<a id="sym-976698"></a>

## UE::Insights::ObjectProfiler::FFieldObjectNode::FFieldObjectNode

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/ViewModels/ObjectNode.cpp, строка 494 · function

```
UE::Insights::ObjectProfiler::FFieldObjectNode::FFieldObjectNode(const FFieldObjectNode & Clone)
```

AST · строки 494–497

```
495 Инициализирует — : FObjectNode(Clone)
496 Пустое тело функции.
```

<a id="sym-976699"></a>

## UE::Insights::ObjectProfiler::FFieldObjectNode::GetIcon

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/ViewModels/ObjectNode.cpp, строка 501 · function

```
const FSlateBrush * UE::Insights::ObjectProfiler::FFieldObjectNode::GetIcon() const
```

Возвращает результат FInsightsStyle::GetBrush с аргументами "Icons.UField.TreeItem". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 501–504

```
503 Возвращает FInsightsStyle::GetBrush("Icons.UField.TreeItem")
```

<a id="sym-976700"></a>

## UE::Insights::ObjectProfiler::FFieldObjectNode::GetIconColor

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/ViewModels/ObjectNode.cpp, строка 508 · function

```
FLinearColor UE::Insights::ObjectProfiler::FFieldObjectNode::GetIconColor() const
```

Возвращает результат FLinearColor с аргументами 0.7f, 1.0f, 1.0f, 1.0f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 508–511

```
510 Возвращает FLinearColor(0.7f, 1.0f, 1.0f, 1.0f)
```

<a id="sym-976701"></a>

## UE::Insights::ObjectProfiler::FStructObjectNode::FStructObjectNode

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/ViewModels/ObjectNode.cpp, строка 517 · function

```
UE::Insights::ObjectProfiler::FStructObjectNode::FStructObjectNode(TWeakPtr<FObjectTable> InParentTable,const TraceServices::FObjectInfo & ObjectInfo)
```

AST · строки 517–524

```
518 Инициализирует — : FFieldObjectNode(InParentTable, ObjectInfo) , SuperId(ObjectInfo.SuperId) , InheritanceSuperId(ObjectInfo.InheritanceSuperId) , StructureSize(ObjectInfo.StructureSize)
523 Вызывает ensure(EnumHasAnyFlags(ObjectInfo.FlagsEx, TraceServices::EObjectInfoFlags::IsStruct))
```

<a id="sym-976702"></a>

## UE::Insights::ObjectProfiler::FStructObjectNode::FStructObjectNode

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/ViewModels/ObjectNode.cpp, строка 528 · function

```
UE::Insights::ObjectProfiler::FStructObjectNode::FStructObjectNode(const FStructObjectNode & Clone)
```

AST · строки 528–534

```
529 Инициализирует — : FFieldObjectNode(Clone) , SuperId(Clone.SuperId) , InheritanceSuperId(Clone.InheritanceSuperId) , StructureSize(Clone.StructureSize)
533 Пустое тело функции.
```

<a id="sym-976703"></a>

## UE::Insights::ObjectProfiler::FStructObjectNode::GetIcon

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/ViewModels/ObjectNode.cpp, строка 538 · function

```
const FSlateBrush * UE::Insights::ObjectProfiler::FStructObjectNode::GetIcon() const
```

Возвращает результат FInsightsStyle::GetBrush с аргументами "Icons.UStruct.TreeItem". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 538–541

```
540 Возвращает FInsightsStyle::GetBrush("Icons.UStruct.TreeItem")
```

<a id="sym-976704"></a>

## UE::Insights::ObjectProfiler::FStructObjectNode::GetIconColor

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/ViewModels/ObjectNode.cpp, строка 545 · function

```
FLinearColor UE::Insights::ObjectProfiler::FStructObjectNode::GetIconColor() const
```

Возвращает результат FLinearColor с аргументами 0.6f, 1.0f, 1.0f, 1.0f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 545–548

```
547 Возвращает FLinearColor(0.6f, 1.0f, 1.0f, 1.0f)
```

<a id="sym-976705"></a>

## UE::Insights::ObjectProfiler::FClassObjectNode::FClassObjectNode

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/ViewModels/ObjectNode.cpp, строка 554 · function

```
UE::Insights::ObjectProfiler::FClassObjectNode::FClassObjectNode(TWeakPtr<FObjectTable> InParentTable,const TraceServices::FObjectInfo & ObjectInfo)
```

AST · строки 554–558

```
555 Инициализирует — : FStructObjectNode(InParentTable, ObjectInfo)
557 Вызывает ensure(EnumHasAnyFlags(ObjectInfo.FlagsEx, TraceServices::EObjectInfoFlags::IsClass))
```

<a id="sym-976706"></a>

## UE::Insights::ObjectProfiler::FClassObjectNode::FClassObjectNode

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/ViewModels/ObjectNode.cpp, строка 562 · function

```
UE::Insights::ObjectProfiler::FClassObjectNode::FClassObjectNode(const FClassObjectNode & Clone)
```

AST · строки 562–565

```
563 Инициализирует — : FStructObjectNode(Clone)
564 Пустое тело функции.
```

<a id="sym-976707"></a>

## UE::Insights::ObjectProfiler::FClassObjectNode::GetIcon

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/ViewModels/ObjectNode.cpp, строка 569 · function

```
const FSlateBrush * UE::Insights::ObjectProfiler::FClassObjectNode::GetIcon() const
```

Возвращает результат FInsightsStyle::GetBrush с аргументами "Icons.UClass.TreeItem". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 569–572

```
571 Возвращает FInsightsStyle::GetBrush("Icons.UClass.TreeItem")
```

<a id="sym-976708"></a>

## UE::Insights::ObjectProfiler::FClassObjectNode::GetIconColor

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/ViewModels/ObjectNode.cpp, строка 576 · function

```
FLinearColor UE::Insights::ObjectProfiler::FClassObjectNode::GetIconColor() const
```

Возвращает результат FLinearColor с аргументами 0.5f, 1.0f, 1.0f, 1.0f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 576–579

```
578 Возвращает FLinearColor(0.5f, 1.0f, 1.0f, 1.0f)
```

<a id="sym-976709"></a>

## UE::Insights::ObjectProfiler::FFunctionObjectNode::FFunctionObjectNode

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/ViewModels/ObjectNode.cpp, строка 585 · function

```
UE::Insights::ObjectProfiler::FFunctionObjectNode::FFunctionObjectNode(TWeakPtr<FObjectTable> InParentTable,const TraceServices::FObjectInfo & ObjectInfo)
```

AST · строки 585–592

```
586 Инициализирует — : FStructObjectNode(InParentTable, ObjectInfo) , FunctionFlags(ObjectInfo.FunctionFlags) , FunctionNumParms(ObjectInfo.FunctionNumParms) , FunctionParmsSize(ObjectInfo.FunctionParmsSize)
591 Вызывает ensure(EnumHasAnyFlags(ObjectInfo.FlagsEx, TraceServices::EObjectInfoFlags::IsFunction))
```

<a id="sym-976710"></a>

## UE::Insights::ObjectProfiler::FFunctionObjectNode::FFunctionObjectNode

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/ViewModels/ObjectNode.cpp, строка 596 · function

```
UE::Insights::ObjectProfiler::FFunctionObjectNode::FFunctionObjectNode(const FFunctionObjectNode & Clone)
```

AST · строки 596–602

```
597 Инициализирует — : FStructObjectNode(Clone) , FunctionFlags(Clone.FunctionFlags) , FunctionNumParms(Clone.FunctionNumParms) , FunctionParmsSize(Clone.FunctionParmsSize)
601 Пустое тело функции.
```

<a id="sym-976711"></a>

## UE::Insights::ObjectProfiler::FFunctionObjectNode::GetIcon

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/ViewModels/ObjectNode.cpp, строка 606 · function

```
const FSlateBrush * UE::Insights::ObjectProfiler::FFunctionObjectNode::GetIcon() const
```

Возвращает результат FInsightsStyle::GetBrush с аргументами "Icons.UFunction.TreeItem". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 606–609

```
608 Возвращает FInsightsStyle::GetBrush("Icons.UFunction.TreeItem")
```

<a id="sym-976712"></a>

## UE::Insights::ObjectProfiler::FFunctionObjectNode::GetIconColor

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/ViewModels/ObjectNode.cpp, строка 613 · function

```
FLinearColor UE::Insights::ObjectProfiler::FFunctionObjectNode::GetIconColor() const
```

Возвращает результат FLinearColor с аргументами 0.7f, 0.7f, 1.0f, 1.0f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 613–616

```
615 Возвращает FLinearColor(0.7f, 0.7f, 1.0f, 1.0f)
```

<a id="sym-976713"></a>

## UE::Insights::ObjectProfiler::FPackageObjectNode::FPackageObjectNode

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/ViewModels/ObjectNode.cpp, строка 622 · function

```
UE::Insights::ObjectProfiler::FPackageObjectNode::FPackageObjectNode(TWeakPtr<FObjectTable> InParentTable,const TraceServices::FObjectInfo & ObjectInfo)
```

AST · строки 622–629

```
623 Инициализирует — : FObjectNode(InParentTable, ObjectInfo) , PackageId(ObjectInfo.PackageId) , Path(ObjectInfo.PackagePath) , SourcePackageName(ObjectInfo.SourcePackageName)
628 Вызывает ensure(EnumHasAnyFlags(ObjectInfo.FlagsEx, TraceServices::EObjectInfoFlags::IsPackage))
```

<a id="sym-976714"></a>

## UE::Insights::ObjectProfiler::FPackageObjectNode::FPackageObjectNode

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/ViewModels/ObjectNode.cpp, строка 633 · function

```
UE::Insights::ObjectProfiler::FPackageObjectNode::FPackageObjectNode(const FPackageObjectNode & Clone)
```

AST · строки 633–639

```
634 Инициализирует — : FObjectNode(Clone) , PackageId(Clone.PackageId) , Path(Clone.Path) , SourcePackageName(Clone.SourcePackageName)
638 Пустое тело функции.
```

<a id="sym-976715"></a>

## UE::Insights::ObjectProfiler::FPackageObjectNode::GetIcon

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/ViewModels/ObjectNode.cpp, строка 643 · function

```
const FSlateBrush * UE::Insights::ObjectProfiler::FPackageObjectNode::GetIcon() const
```

Возвращает результат FInsightsStyle::GetBrush с аргументами "Icons.UPackage.TreeItem". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 643–646

```
645 Возвращает FInsightsStyle::GetBrush("Icons.UPackage.TreeItem")
```

<a id="sym-976716"></a>

## UE::Insights::ObjectProfiler::FPackageObjectNode::GetIconColor

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/ViewModels/ObjectNode.cpp, строка 650 · function

```
FLinearColor UE::Insights::ObjectProfiler::FPackageObjectNode::GetIconColor() const
```

Возвращает результат FLinearColor с аргументами 1.0f, 1.0f, 0.5f, 1.0f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 650–653

```
652 Возвращает FLinearColor(1.0f, 1.0f, 0.5f, 1.0f)
```

<a id="sym-976717"></a>

## UE::Insights::ObjectProfiler::FObjectNode::FObjectNode

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/ViewModels/ObjectNode.h, строка 50 · prototype

```
UE::Insights::ObjectProfiler::FObjectNode::FObjectNode(TWeakPtr<FObjectTable> InParentTable,const TraceServices::FObjectInfo & ObjectInfo)
```

Комментарий исходника

```
Initialization constructor for the UObject node.
```

<a id="sym-976718"></a>

## UE::Insights::ObjectProfiler::FObjectNode::FObjectNode

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/ViewModels/ObjectNode.h, строка 52 · prototype

```
UE::Insights::ObjectProfiler::FObjectNode::FObjectNode(const FObjectNode & Clone)
```

[Разбор связанной реализации](symbols-0977.md#sym-976675)

<a id="sym-976719"></a>

## UE::Insights::ObjectProfiler::FObjectNode::FObjectNode

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/ViewModels/ObjectNode.h, строка 55 · prototype

```
UE::Insights::ObjectProfiler::FObjectNode::FObjectNode(TWeakPtr<FObjectTable> InParentTable)
```

[Разбор связанной реализации](symbols-0977.md#sym-976676)

Комментарий исходника

```
Initialization constructor for the group node.
```

<a id="sym-976720"></a>

## UE::Insights::ObjectProfiler::FObjectNode::GetDisplayName

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/ViewModels/ObjectNode.h, строка 57 · prototype

```
const FText UE::Insights::ObjectProfiler::FObjectNode::GetDisplayName() const
```

[Разбор связанной реализации](symbols-0977.md#sym-976677)

<a id="sym-976721"></a>

## UE::Insights::ObjectProfiler::FObjectNode::GetExtraDisplayName

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/ViewModels/ObjectNode.h, строка 58 · prototype

```
const FText UE::Insights::ObjectProfiler::FObjectNode::GetExtraDisplayName() const
```

[Разбор связанной реализации](symbols-0977.md#sym-976678)

<a id="sym-976722"></a>

## UE::Insights::ObjectProfiler::FObjectNode::HasExtraDisplayName

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/ViewModels/ObjectNode.h, строка 59 · prototype

```
bool UE::Insights::ObjectProfiler::FObjectNode::HasExtraDisplayName() const
```

[Разбор связанной реализации](symbols-0977.md#sym-976679)

<a id="sym-976723"></a>

## UE::Insights::ObjectProfiler::FObjectNode::GetTooltipText

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/ViewModels/ObjectNode.h, строка 60 · prototype

```
const FText UE::Insights::ObjectProfiler::FObjectNode::GetTooltipText() const
```

[Разбор связанной реализации](symbols-0977.md#sym-976680)

<a id="sym-976724"></a>

## UE::Insights::ObjectProfiler::FObjectNode::GetIcon

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/ViewModels/ObjectNode.h, строка 62 · prototype

```
const FSlateBrush * UE::Insights::ObjectProfiler::FObjectNode::GetIcon() const
```

[Разбор связанной реализации](symbols-0977.md#sym-976681)

<a id="sym-976725"></a>

## UE::Insights::ObjectProfiler::FObjectNode::GetIconColor

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/ViewModels/ObjectNode.h, строка 63 · prototype

```
FLinearColor UE::Insights::ObjectProfiler::FObjectNode::GetIconColor() const
```

[Разбор связанной реализации](symbols-0977.md#sym-976682)

<a id="sym-976726"></a>

## UE::Insights::ObjectProfiler::FObjectNode::GetColor

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/ViewModels/ObjectNode.h, строка 64 · prototype

```
FLinearColor UE::Insights::ObjectProfiler::FObjectNode::GetColor() const
```

[Разбор связанной реализации](symbols-0977.md#sym-976683)

<a id="sym-976727"></a>

## UE::Insights::ObjectProfiler::FObjectNode::GetObjectId

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/ViewModels/ObjectNode.h, строка 66 · function

```
uint32 UE::Insights::ObjectProfiler::FObjectNode::GetObjectId() const
```

AST · строки 66–66

```
66 Возвращает ObjectId
```

<a id="sym-976728"></a>

## UE::Insights::ObjectProfiler::FObjectNode::GetClassId

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/ViewModels/ObjectNode.h, строка 68 · function

```
uint32 UE::Insights::ObjectProfiler::FObjectNode::GetClassId() const
```

AST · строки 68–68

```
68 Возвращает ClassId
```

<a id="sym-976729"></a>

## UE::Insights::ObjectProfiler::FObjectNode::GetOuterId

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/ViewModels/ObjectNode.h, строка 69 · function

```
uint32 UE::Insights::ObjectProfiler::FObjectNode::GetOuterId() const
```

AST · строки 69–69

```
69 Возвращает OuterId
```

<a id="sym-976730"></a>

## UE::Insights::ObjectProfiler::FObjectNode::GetObjectFlags

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/ViewModels/ObjectNode.h, строка 71 · function

```
uint32 UE::Insights::ObjectProfiler::FObjectNode::GetObjectFlags() const
```

AST · строки 71–71

```
71 Возвращает ObjectFlags
```

<a id="sym-976731"></a>

## UE::Insights::ObjectProfiler::FObjectNode::GetClass

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/ViewModels/ObjectNode.h, строка 73 · function

```
TSharedPtr<FObjectNode> UE::Insights::ObjectProfiler::FObjectNode::GetClass() const
```

Возвращает результат Class.Pin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 73–73

```
73 Возвращает Class.Pin()
```

<a id="sym-976732"></a>

## UE::Insights::ObjectProfiler::FObjectNode::GetOuter

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/ViewModels/ObjectNode.h, строка 74 · function

```
TSharedPtr<FObjectNode> UE::Insights::ObjectProfiler::FObjectNode::GetOuter() const
```

Возвращает результат Outer.Pin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 74–74

```
74 Возвращает Outer.Pin()
```

<a id="sym-976733"></a>

## UE::Insights::ObjectProfiler::FObjectNode::GetClassName

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/ViewModels/ObjectNode.h, строка 76 · function

```
FName UE::Insights::ObjectProfiler::FObjectNode::GetClassName() const
```

AST · строки 76–76

```
76 Возвращает ClassName
```

<a id="sym-976734"></a>

## UE::Insights::ObjectProfiler::FObjectNode::GetPackage

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/ViewModels/ObjectNode.h, строка 78 · prototype

```
TSharedPtr<FObjectNode> UE::Insights::ObjectProfiler::FObjectNode::GetPackage() const
```

[Разбор связанной реализации](symbols-0977.md#sym-976684)

<a id="sym-976735"></a>

## UE::Insights::ObjectProfiler::FObjectNode::GetObjectName

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/ViewModels/ObjectNode.h, строка 80 · function

```
const TCHAR * UE::Insights::ObjectProfiler::FObjectNode::GetObjectName() const
```

AST · строки 80–80

```
80 Возвращает ObjectName
```

<a id="sym-976736"></a>

## UE::Insights::ObjectProfiler::FObjectNode::InitObjectPath

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/ViewModels/ObjectNode.h, строка 82 · prototype

```
void UE::Insights::ObjectProfiler::FObjectNode::InitObjectPath()
```

[Разбор связанной реализации](symbols-0977.md#sym-976685)

<a id="sym-976737"></a>

## UE::Insights::ObjectProfiler::FObjectNode::ConvertObjectPath

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/ViewModels/ObjectNode.h, строка 83 · prototype

```
void UE::Insights::ObjectProfiler::FObjectNode::ConvertObjectPath(const TSharedPtr<IAssetInfoProvider> & Provider)
```

[Разбор связанной реализации](symbols-0977.md#sym-976687)

<a id="sym-976738"></a>

## UE::Insights::ObjectProfiler::FObjectNode::GetObjectPath

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/ViewModels/ObjectNode.h, строка 84 · function

```
const FString & UE::Insights::ObjectProfiler::FObjectNode::GetObjectPath() const
```

Границы Ctags · строки 84–84

```
84 Возвращает ObjectPath
```

<a id="sym-976739"></a>

## UE::Insights::ObjectProfiler::FObjectNode::GetVersePath

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/ViewModels/ObjectNode.h, строка 86 · function

```
const TCHAR * UE::Insights::ObjectProfiler::FObjectNode::GetVersePath() const
```

AST · строки 86–86

```
86 Возвращает VersePath
```

<a id="sym-976740"></a>

## UE::Insights::ObjectProfiler::FObjectNode::GetStructureSize

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/ViewModels/ObjectNode.h, строка 88 · function

```
int32 UE::Insights::ObjectProfiler::FObjectNode::GetStructureSize() const
```

AST · строки 88–88

```
88 Возвращает 0
```

<a id="sym-976741"></a>

## UE::Insights::ObjectProfiler::FObjectNode::GetSystemMemorySize

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/ViewModels/ObjectNode.h, строка 94 · function

```
int64 UE::Insights::ObjectProfiler::FObjectNode::GetSystemMemorySize() const
```

AST · строки 94–94

```
94 Возвращает SystemMemorySize
```

<a id="sym-976742"></a>

## UE::Insights::ObjectProfiler::FObjectNode::GetVideoMemorySize

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/ViewModels/ObjectNode.h, строка 95 · function

```
int64 UE::Insights::ObjectProfiler::FObjectNode::GetVideoMemorySize() const
```

AST · строки 95–95

```
95 Возвращает VideoMemorySize
```

<a id="sym-976743"></a>

## UE::Insights::ObjectProfiler::FObjectNode::GetEstimatedMemorySize

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/ViewModels/ObjectNode.h, строка 97 · prototype

```
int64 UE::Insights::ObjectProfiler::FObjectNode::GetEstimatedMemorySize(const FBaseTreeNode & Node)
```

[Разбор связанной реализации](symbols-0977.md#sym-976688)

<a id="sym-976744"></a>

## UE::Insights::ObjectProfiler::FObjectNode::GetEstimatedMemorySize

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/ViewModels/ObjectNode.h, строка 98 · function

```
int64 UE::Insights::ObjectProfiler::FObjectNode::GetEstimatedMemorySize() const
```

AST · строки 98–98

```
98 Возвращает SystemMemorySize + VideoMemorySize
```

<a id="sym-976745"></a>

## UE::Insights::ObjectProfiler::FObjectNode::GetEstimatedMemoryImpact

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/ViewModels/ObjectNode.h, строка 100 · prototype

```
TOptional<double> UE::Insights::ObjectProfiler::FObjectNode::GetEstimatedMemoryImpact(const FBaseTreeNode & Node)
```

[Разбор связанной реализации](symbols-0977.md#sym-976690)

<a id="sym-976746"></a>

## UE::Insights::ObjectProfiler::FObjectNode::GetEstimatedMemoryImpact

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/ViewModels/ObjectNode.h, строка 101 · prototype

```
double UE::Insights::ObjectProfiler::FObjectNode::GetEstimatedMemoryImpact() const
```

[Разбор связанной реализации](symbols-0977.md#sym-976691)

<a id="sym-976747"></a>

## UE::Insights::ObjectProfiler::FObjectNode::GetTotalSystemMemorySize

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/ViewModels/ObjectNode.h, строка 107 · function

```
int64 UE::Insights::ObjectProfiler::FObjectNode::GetTotalSystemMemorySize() const
```

AST · строки 107–107

```
107 Возвращает TotalSystemMemorySize
```

<a id="sym-976748"></a>

## UE::Insights::ObjectProfiler::FObjectNode::GetTotalVideoMemorySize

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/ViewModels/ObjectNode.h, строка 108 · function

```
int64 UE::Insights::ObjectProfiler::FObjectNode::GetTotalVideoMemorySize() const
```

AST · строки 108–108

```
108 Возвращает TotalVideoMemorySize
```

<a id="sym-976749"></a>

## UE::Insights::ObjectProfiler::FObjectNode::GetTotalEstimatedMemorySize

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/ViewModels/ObjectNode.h, строка 110 · prototype

```
int64 UE::Insights::ObjectProfiler::FObjectNode::GetTotalEstimatedMemorySize(const FBaseTreeNode & Node)
```

[Разбор связанной реализации](symbols-0977.md#sym-976689)

<a id="sym-976750"></a>

## UE::Insights::ObjectProfiler::FObjectNode::GetTotalEstimatedMemorySize

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/ViewModels/ObjectNode.h, строка 111 · function

```
int64 UE::Insights::ObjectProfiler::FObjectNode::GetTotalEstimatedMemorySize() const
```

AST · строки 111–111

```
111 Возвращает TotalSystemMemorySize + TotalVideoMemorySize
```

<a id="sym-976751"></a>

## UE::Insights::ObjectProfiler::FObjectNode::GetTotalEstimatedMemoryImpact

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/ViewModels/ObjectNode.h, строка 113 · prototype

```
TOptional<double> UE::Insights::ObjectProfiler::FObjectNode::GetTotalEstimatedMemoryImpact(const FBaseTreeNode & Node)
```

[Разбор связанной реализации](symbols-0977.md#sym-976692)

<a id="sym-976752"></a>

## UE::Insights::ObjectProfiler::FObjectNode::GetTotalEstimatedMemoryImpact

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/ViewModels/ObjectNode.h, строка 114 · prototype

```
double UE::Insights::ObjectProfiler::FObjectNode::GetTotalEstimatedMemoryImpact() const
```

[Разбор связанной реализации](symbols-0977.md#sym-976693)

<a id="sym-976753"></a>

## UE::Insights::ObjectProfiler::FObjectNode::GetNumReferences

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/ViewModels/ObjectNode.h, строка 118 · prototype

```
uint32 UE::Insights::ObjectProfiler::FObjectNode::GetNumReferences(const FBaseTreeNode & Node)
```

[Разбор связанной реализации](symbols-0977.md#sym-976694)

<a id="sym-976754"></a>

## UE::Insights::ObjectProfiler::FObjectNode::GetNumReferences

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/ViewModels/ObjectNode.h, строка 119 · function

```
uint32 UE::Insights::ObjectProfiler::FObjectNode::GetNumReferences() const
```

AST · строки 119–119

```
119 Возвращает MatchedActors.IsValid() ? MatchedActors->Num() : 0
```

<a id="sym-976755"></a>

## UE::Insights::ObjectProfiler::FObjectNode::IsMissing

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/ViewModels/ObjectNode.h, строка 121 · function

```
bool UE::Insights::ObjectProfiler::FObjectNode::IsMissing() const
```

AST · строки 121–121

```
121 Возвращает (uint32(InternalFlags) & uint32(EInternalFlags::IsMissing)) != 0
```

<a id="sym-976756"></a>

## UE::Insights::ObjectProfiler::FObjectNode::IsField

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/ViewModels/ObjectNode.h, строка 123 · function

```
bool UE::Insights::ObjectProfiler::FObjectNode::IsField() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 123–123

```
123 Возвращает false
```

<a id="sym-976757"></a>

## UE::Insights::ObjectProfiler::FObjectNode::IsStruct

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/ViewModels/ObjectNode.h, строка 124 · function

```
bool UE::Insights::ObjectProfiler::FObjectNode::IsStruct() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 124–124

```
124 Возвращает false
```

<a id="sym-976758"></a>

## UE::Insights::ObjectProfiler::FObjectNode::IsClass

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/ViewModels/ObjectNode.h, строка 125 · function

```
bool UE::Insights::ObjectProfiler::FObjectNode::IsClass() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 125–125

```
125 Возвращает false
```

<a id="sym-976759"></a>

## UE::Insights::ObjectProfiler::FObjectNode::IsFunction

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/ViewModels/ObjectNode.h, строка 126 · function

```
bool UE::Insights::ObjectProfiler::FObjectNode::IsFunction() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 126–126

```
126 Возвращает false
```

<a id="sym-976760"></a>

## UE::Insights::ObjectProfiler::FObjectNode::IsPackage

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/ViewModels/ObjectNode.h, строка 127 · function

```
bool UE::Insights::ObjectProfiler::FObjectNode::IsPackage() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 127–127

```
127 Возвращает false
```

<a id="sym-976761"></a>

## UE::Insights::ObjectProfiler::FObjectNode::MakeAssetData

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/ViewModels/ObjectNode.h, строка 129 · prototype

```
FAssetData UE::Insights::ObjectProfiler::FObjectNode::MakeAssetData()
```

[Разбор связанной реализации](symbols-0977.md#sym-976695)

<a id="sym-976762"></a>

## UE::Insights::ObjectProfiler::FObjectNode::SetMatchedAsset

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/ViewModels/ObjectNode.h, строка 131 · function

```
void UE::Insights::ObjectProfiler::FObjectNode::SetMatchedAsset(FAssetData && InMatchedAsset)
```

AST · строки 131–131

```
131 Записывает в MatchedAsset значение MoveTemp(InMatchedAsset)
```

<a id="sym-976763"></a>

## UE::Insights::ObjectProfiler::FObjectNode::GetMatchedAsset

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/ViewModels/ObjectNode.h, строка 132 · function

```
const FAssetData & UE::Insights::ObjectProfiler::FObjectNode::GetMatchedAsset() const
```

Границы Ctags · строки 132–132

```
132 Возвращает MatchedAsset
```

<a id="sym-976764"></a>

## UE::Insights::ObjectProfiler::FObjectNode::SetMatchedActors

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/ViewModels/ObjectNode.h, строка 134 · function

```
void UE::Insights::ObjectProfiler::FObjectNode::SetMatchedActors(const TSharedRef<FActorSet> & InMatchedActors)
```

Выполняет присваивание MatchedActors из InMatchedActors. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 134–134

```
134 Записывает в MatchedActors значение InMatchedActors
```

<a id="sym-976765"></a>

## UE::Insights::ObjectProfiler::FObjectNode::GetMatchedActors

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/ViewModels/ObjectNode.h, строка 135 · function

```
const FActorSet * UE::Insights::ObjectProfiler::FObjectNode::GetMatchedActors() const
```

Возвращает результат MatchedActors.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 135–135

```
135 Возвращает MatchedActors.Get()
```

<a id="sym-976766"></a>

## UE::Insights::ObjectProfiler::FObjectNode::IsIdentityMasked

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/ViewModels/ObjectNode.h, строка 137 · function

```
bool UE::Insights::ObjectProfiler::FObjectNode::IsIdentityMasked() const
```

AST · строки 137–137

```
137 Возвращает bIdentityMasked
```

<a id="sym-976767"></a>

## UE::Insights::ObjectProfiler::FObjectNode::SetIdentityMasked

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/ViewModels/ObjectNode.h, строка 138 · function

```
void UE::Insights::ObjectProfiler::FObjectNode::SetIdentityMasked(bool bInIdentityMasked)
```

Выполняет присваивание bIdentityMasked из bInIdentityMasked. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 138–138

```
138 Записывает в bIdentityMasked значение bInIdentityMasked
```

<a id="sym-976768"></a>

## UE::Insights::ObjectProfiler::FObjectNode::IsOwnedByCurrentProject

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/ViewModels/ObjectNode.h, строка 140 · function

```
bool UE::Insights::ObjectProfiler::FObjectNode::IsOwnedByCurrentProject() const
```

AST · строки 140–140

```
140 Возвращает bIsOwnedByCurrentProject
```

<a id="sym-976769"></a>

## UE::Insights::ObjectProfiler::FObjectNode::SetOwnedByCurrentProject

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/ViewModels/ObjectNode.h, строка 141 · function

```
void UE::Insights::ObjectProfiler::FObjectNode::SetOwnedByCurrentProject(bool bInOwnedByCurrentProject)
```

Выполняет присваивание bIsOwnedByCurrentProject из bInOwnedByCurrentProject. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 141–141

```
141 Записывает в bIsOwnedByCurrentProject значение bInOwnedByCurrentProject
```

<a id="sym-976770"></a>

## UE::Insights::ObjectProfiler::FObjectNode::GetSourcePackageName

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/ViewModels/ObjectNode.h, строка 143 · function

```
const TCHAR * UE::Insights::ObjectProfiler::FObjectNode::GetSourcePackageName() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 143–143

```
143 Возвращает nullptr
```

<a id="sym-976771"></a>

## UE::Insights::ObjectProfiler::FObjectNode::Clone

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/ViewModels/ObjectNode.h, строка 145 · prototype

```
TSharedRef<FObjectNode> UE::Insights::ObjectProfiler::FObjectNode::Clone(FObjectNode & InNode)
```

[Разбор связанной реализации](symbols-0977.md#sym-976696)

<a id="sym-976772"></a>

## UE::Insights::ObjectProfiler::FObjectNode::SetIsMissing

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/ViewModels/ObjectNode.h, строка 148 · function

```
void UE::Insights::ObjectProfiler::FObjectNode::SetIsMissing()
```

AST · строки 148–151

```
150 Записывает в InternalFlags значение EInternalFlags(uint32(InternalFlags) | uint32(EInternalFlags::IsMissing))
```

<a id="sym-976773"></a>

## UE::Insights::ObjectProfiler::FObjectNode::ResetIsMissing

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/ViewModels/ObjectNode.h, строка 153 · function

```
void UE::Insights::ObjectProfiler::FObjectNode::ResetIsMissing()
```

AST · строки 153–156

```
155 Записывает в InternalFlags значение EInternalFlags(uint32(InternalFlags) & ~uint32(EInternalFlags::IsMissing))
```

<a id="sym-976774"></a>

## UE::Insights::ObjectProfiler::FObjectNode::SetClass

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/ViewModels/ObjectNode.h, строка 158 · function

```
void UE::Insights::ObjectProfiler::FObjectNode::SetClass(TWeakPtr<FObjectNode> InClass)
```

AST · строки 158–163

```
160 Записывает в Class значение InClass
161 Объявляет — TSharedPtr<FObjectNode> ClassPtr = InClass.Pin();
162 Записывает в ClassName значение ClassPtr ? FName(ClassPtr->GetObjectName()) : NAME_None
```

<a id="sym-976775"></a>

## UE::Insights::ObjectProfiler::FObjectNode::SetOuter

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/ViewModels/ObjectNode.h, строка 165 · function

```
void UE::Insights::ObjectProfiler::FObjectNode::SetOuter(TWeakPtr<FObjectNode> InOuter)
```

Выполняет присваивание Outer из InOuter. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 165–168

```
167 Записывает в Outer значение InOuter
```

<a id="sym-976776"></a>

## UE::Insights::ObjectProfiler::FFieldObjectNode::FFieldObjectNode

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/ViewModels/ObjectNode.h, строка 213 · prototype

```
UE::Insights::ObjectProfiler::FFieldObjectNode::FFieldObjectNode(TWeakPtr<FObjectTable> InParentTable,const TraceServices::FObjectInfo & ObjectInfo)
```

[Разбор связанной реализации](symbols-0977.md#sym-976697)

Комментарий исходника

```
Initialization constructor for the UField node.
```

<a id="sym-976777"></a>

## UE::Insights::ObjectProfiler::FFieldObjectNode::FFieldObjectNode

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/ViewModels/ObjectNode.h, строка 215 · prototype

```
UE::Insights::ObjectProfiler::FFieldObjectNode::FFieldObjectNode(const FFieldObjectNode & Clone)
```

[Разбор связанной реализации](symbols-0977.md#sym-976698)

<a id="sym-976778"></a>

## UE::Insights::ObjectProfiler::FFieldObjectNode::GetIcon

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/ViewModels/ObjectNode.h, строка 217 · prototype

```
const FSlateBrush * UE::Insights::ObjectProfiler::FFieldObjectNode::GetIcon() const
```

[Разбор связанной реализации](symbols-0977.md#sym-976699)

<a id="sym-976779"></a>

## UE::Insights::ObjectProfiler::FFieldObjectNode::GetIconColor

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/ViewModels/ObjectNode.h, строка 218 · prototype

```
FLinearColor UE::Insights::ObjectProfiler::FFieldObjectNode::GetIconColor() const
```

[Разбор связанной реализации](symbols-0977.md#sym-976700)

<a id="sym-976780"></a>

## UE::Insights::ObjectProfiler::FFieldObjectNode::IsField

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/ViewModels/ObjectNode.h, строка 220 · function

```
bool UE::Insights::ObjectProfiler::FFieldObjectNode::IsField() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 220–220

```
220 Возвращает true
```

<a id="sym-976781"></a>

## UE::Insights::ObjectProfiler::FStructObjectNode::FStructObjectNode

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/ViewModels/ObjectNode.h, строка 233 · prototype

```
UE::Insights::ObjectProfiler::FStructObjectNode::FStructObjectNode(TWeakPtr<FObjectTable> InParentTable,const TraceServices::FObjectInfo & ObjectInfo)
```

[Разбор связанной реализации](symbols-0977.md#sym-976701)

Комментарий исходника

```
Initialization constructor for the UStruct node.
```

<a id="sym-976782"></a>

## UE::Insights::ObjectProfiler::FStructObjectNode::FStructObjectNode

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/ViewModels/ObjectNode.h, строка 235 · prototype

```
UE::Insights::ObjectProfiler::FStructObjectNode::FStructObjectNode(const FStructObjectNode & Clone)
```

[Разбор связанной реализации](symbols-0977.md#sym-976702)

<a id="sym-976783"></a>

## UE::Insights::ObjectProfiler::FStructObjectNode::GetIcon

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/ViewModels/ObjectNode.h, строка 237 · prototype

```
const FSlateBrush * UE::Insights::ObjectProfiler::FStructObjectNode::GetIcon() const
```

[Разбор связанной реализации](symbols-0977.md#sym-976703)

<a id="sym-976784"></a>

## UE::Insights::ObjectProfiler::FStructObjectNode::GetIconColor

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/ViewModels/ObjectNode.h, строка 238 · prototype

```
FLinearColor UE::Insights::ObjectProfiler::FStructObjectNode::GetIconColor() const
```

[Разбор связанной реализации](symbols-0977.md#sym-976704)

<a id="sym-976785"></a>

## UE::Insights::ObjectProfiler::FStructObjectNode::IsStruct

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/ViewModels/ObjectNode.h, строка 240 · function

```
bool UE::Insights::ObjectProfiler::FStructObjectNode::IsStruct() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 240–240

```
240 Возвращает true
```

<a id="sym-976786"></a>

## UE::Insights::ObjectProfiler::FStructObjectNode::GetSuperId

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/ViewModels/ObjectNode.h, строка 242 · function

```
uint32 UE::Insights::ObjectProfiler::FStructObjectNode::GetSuperId() const
```

AST · строки 242–242

```
242 Возвращает SuperId
```

<a id="sym-976787"></a>

## UE::Insights::ObjectProfiler::FStructObjectNode::GetInheritanceSuperId

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/ViewModels/ObjectNode.h, строка 243 · function

```
uint32 UE::Insights::ObjectProfiler::FStructObjectNode::GetInheritanceSuperId() const
```

AST · строки 243–243

```
243 Возвращает InheritanceSuperId
```

<a id="sym-976788"></a>

## UE::Insights::ObjectProfiler::FStructObjectNode::GetStructureSize

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/ViewModels/ObjectNode.h, строка 244 · function

```
int32 UE::Insights::ObjectProfiler::FStructObjectNode::GetStructureSize() const
```

AST · строки 244–244

```
244 Возвращает StructureSize
```

<a id="sym-976789"></a>

## UE::Insights::ObjectProfiler::FClassObjectNode::INSIGHTS_DECLARE_RTTI

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/ViewModels/ObjectNode.h, строка 258 · prototype

```
UE::Insights::ObjectProfiler::FClassObjectNode::INSIGHTS_DECLARE_RTTI(FClassObjectNode,FStructObjectNode) const
```

[Одноимённые определения макроса](macros.md#macro-688)

<a id="sym-976790"></a>

## UE::Insights::ObjectProfiler::FClassObjectNode::GetIconColor

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/ViewModels/ObjectNode.h, строка 261 · prototype

```
FLinearColor UE::Insights::ObjectProfiler::FClassObjectNode::GetIconColor() const
```

[Разбор связанной реализации](symbols-0977.md#sym-976708)

<a id="sym-976791"></a>

## UE::Insights::ObjectProfiler::FClassObjectNode::IsClass

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/ViewModels/ObjectNode.h, строка 263 · function

```
bool UE::Insights::ObjectProfiler::FClassObjectNode::IsClass() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 263–263

```
263 Возвращает true
```

<a id="sym-976792"></a>

## UE::Insights::ObjectProfiler::FClassObjectNode::FClassObjectNode

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/ViewModels/ObjectNode.h, строка 267 · prototype

```
UE::Insights::ObjectProfiler::FClassObjectNode::FClassObjectNode(TWeakPtr<FObjectTable> InParentTable,const TraceServices::FObjectInfo & ObjectInfo)
```

[Разбор связанной реализации](symbols-0977.md#sym-976705)

Комментарий исходника

```
Initialization constructor for the UClass node.
```

<a id="sym-976793"></a>

## UE::Insights::ObjectProfiler::FClassObjectNode::FClassObjectNode

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/ViewModels/ObjectNode.h, строка 269 · prototype

```
UE::Insights::ObjectProfiler::FClassObjectNode::FClassObjectNode(const FClassObjectNode & Clone)
```

[Разбор связанной реализации](symbols-0977.md#sym-976706)

<a id="sym-976794"></a>

## UE::Insights::ObjectProfiler::FFunctionObjectNode::INSIGHTS_DECLARE_RTTI

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/ViewModels/ObjectNode.h, строка 278 · prototype

```
UE::Insights::ObjectProfiler::FFunctionObjectNode::INSIGHTS_DECLARE_RTTI(FFunctionObjectNode,FStructObjectNode) const
```

[Одноимённые определения макроса](macros.md#macro-688)

<a id="sym-976795"></a>

## UE::Insights::ObjectProfiler::FFunctionObjectNode::GetIconColor

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/ViewModels/ObjectNode.h, строка 281 · prototype

```
FLinearColor UE::Insights::ObjectProfiler::FFunctionObjectNode::GetIconColor() const
```

[Разбор связанной реализации](symbols-0977.md#sym-976712)

<a id="sym-976796"></a>

## UE::Insights::ObjectProfiler::FFunctionObjectNode::IsFunction

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/ViewModels/ObjectNode.h, строка 283 · function

```
bool UE::Insights::ObjectProfiler::FFunctionObjectNode::IsFunction() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 283–283

```
283 Возвращает true
```

<a id="sym-976797"></a>

## UE::Insights::ObjectProfiler::FFunctionObjectNode::GetFunctionFlags

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/ViewModels/ObjectNode.h, строка 285 · function

```
uint32 UE::Insights::ObjectProfiler::FFunctionObjectNode::GetFunctionFlags() const
```

AST · строки 285–285

```
285 Возвращает FunctionFlags
```

<a id="sym-976798"></a>

## UE::Insights::ObjectProfiler::FFunctionObjectNode::GetFunctionNumParms

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/ViewModels/ObjectNode.h, строка 286 · function

```
uint32 UE::Insights::ObjectProfiler::FFunctionObjectNode::GetFunctionNumParms() const
```

Возвращает результат uint32 с аргументами FunctionNumParms. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 286–286

```
286 Возвращает uint32(FunctionNumParms)
```

<a id="sym-976799"></a>

## UE::Insights::ObjectProfiler::FFunctionObjectNode::GetFunctionParmsSize

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/ViewModels/ObjectNode.h, строка 287 · function

```
uint32 UE::Insights::ObjectProfiler::FFunctionObjectNode::GetFunctionParmsSize() const
```

Возвращает результат uint32 с аргументами FunctionParmsSize. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 287–287

```
287 Возвращает uint32(FunctionParmsSize)
```

<a id="sym-976800"></a>

## UE::Insights::ObjectProfiler::FFunctionObjectNode::FFunctionObjectNode

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/ViewModels/ObjectNode.h, строка 291 · prototype

```
UE::Insights::ObjectProfiler::FFunctionObjectNode::FFunctionObjectNode(TWeakPtr<FObjectTable> InParentTable,const TraceServices::FObjectInfo & ObjectInfo)
```

[Разбор связанной реализации](symbols-0977.md#sym-976709)

Комментарий исходника

```
Initialization constructor for the UFunction node.
```

<a id="sym-976801"></a>

## UE::Insights::ObjectProfiler::FFunctionObjectNode::FFunctionObjectNode

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/ViewModels/ObjectNode.h, строка 293 · prototype

```
UE::Insights::ObjectProfiler::FFunctionObjectNode::FFunctionObjectNode(const FFunctionObjectNode & Clone)
```

[Разбор связанной реализации](symbols-0977.md#sym-976710)

<a id="sym-976802"></a>

## UE::Insights::ObjectProfiler::FPackageObjectNode::FPackageObjectNode

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/ViewModels/ObjectNode.h, строка 311 · prototype

```
UE::Insights::ObjectProfiler::FPackageObjectNode::FPackageObjectNode(TWeakPtr<FObjectTable> InParentTable,const TraceServices::FObjectInfo & ObjectInfo)
```

[Разбор связанной реализации](symbols-0977.md#sym-976713)

Комментарий исходника

```
Initialization constructor for the UPackage node.
```

<a id="sym-976803"></a>

## UE::Insights::ObjectProfiler::FPackageObjectNode::FPackageObjectNode

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/ViewModels/ObjectNode.h, строка 313 · prototype

```
UE::Insights::ObjectProfiler::FPackageObjectNode::FPackageObjectNode(const FPackageObjectNode & Clone)
```

[Разбор связанной реализации](symbols-0977.md#sym-976714)

<a id="sym-976804"></a>

## UE::Insights::ObjectProfiler::FPackageObjectNode::GetIcon

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/ViewModels/ObjectNode.h, строка 315 · prototype

```
const FSlateBrush * UE::Insights::ObjectProfiler::FPackageObjectNode::GetIcon() const
```

[Разбор связанной реализации](symbols-0977.md#sym-976715)

<a id="sym-976805"></a>

## UE::Insights::ObjectProfiler::FPackageObjectNode::GetIconColor

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/ViewModels/ObjectNode.h, строка 316 · prototype

```
FLinearColor UE::Insights::ObjectProfiler::FPackageObjectNode::GetIconColor() const
```

[Разбор связанной реализации](symbols-0977.md#sym-976716)

<a id="sym-976806"></a>

## UE::Insights::ObjectProfiler::FPackageObjectNode::IsPackage

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/ViewModels/ObjectNode.h, строка 318 · function

```
bool UE::Insights::ObjectProfiler::FPackageObjectNode::IsPackage() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 318–318

```
318 Возвращает true
```

<a id="sym-976807"></a>

## UE::Insights::ObjectProfiler::FPackageObjectNode::GetPackageId

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/ViewModels/ObjectNode.h, строка 320 · function

```
uint64 UE::Insights::ObjectProfiler::FPackageObjectNode::GetPackageId() const
```

AST · строки 320–320

```
320 Возвращает PackageId
```

<a id="sym-976808"></a>

## UE::Insights::ObjectProfiler::FPackageObjectNode::GetPath

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/ViewModels/ObjectNode.h, строка 321 · function

```
const TCHAR * UE::Insights::ObjectProfiler::FPackageObjectNode::GetPath() const
```

AST · строки 321–321

```
321 Возвращает Path
```

<a id="sym-976809"></a>

## UE::Insights::ObjectProfiler::FPackageObjectNode::GetSourcePackageName

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/ViewModels/ObjectNode.h, строка 322 · function

```
const TCHAR * UE::Insights::ObjectProfiler::FPackageObjectNode::GetSourcePackageName() const
```

AST · строки 322–322

```
322 Возвращает SourcePackageName
```

<a id="sym-976810"></a>

## UE::Insights::ObjectProfiler::FObjectTable::FObjectTable

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/ViewModels/ObjectTable.cpp, строка 61 · function

```
UE::Insights::ObjectProfiler::FObjectTable::FObjectTable(bool bInIsSimplifiedMode,bool bInCanShowReferencingActors)
```

AST · строки 61–65

```
62 Инициализирует — : bIsSimplifiedMode(bInIsSimplifiedMode) , bCanShowReferencingActors(bInCanShowReferencingActors)
64 Пустое тело функции.
```

<a id="sym-976811"></a>

## UE::Insights::ObjectProfiler::FObjectTable::~FObjectTable

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/ViewModels/ObjectTable.cpp, строка 69 · function

```
UE::Insights::ObjectProfiler::FObjectTable::~FObjectTable()
```

AST · строки 69–71

```
70 Пустое тело функции.
```

<a id="sym-976812"></a>

## UE::Insights::ObjectProfiler::FObjectTable::Reset

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/ViewModels/ObjectTable.cpp, строка 75 · function

```
void UE::Insights::ObjectProfiler::FObjectTable::Reset()
```

AST · строки 75–80

```
77 Вызывает FTable::Reset()
79 Вызывает AddDefaultColumns()
```

<a id="sym-976813"></a>

## UE::Insights::ObjectProfiler::FObjectTable::AddDefaultColumns

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/ViewModels/ObjectTable.cpp, строка 84 · function

```
void UE::Insights::ObjectProfiler::FObjectTable::AddDefaultColumns()
```

AST · строки 84–1761

```
86 Операция — class FAggregatedValueGetter : public FTableCellValueGetter { public: virtual const TOptional<FTableCellValue> GetNodeValue(const FBaseTreeNode& Node) const { return TOptional<FTableCellValue>(); } virtual const TOptional<FTableCellValue> GetValue(const FTableColumn& Column, const FBaseTreeNode& Node) const override { if (Node.Is<FObjectNode>()) { return GetNodeValue(Node); } if (Node.IsGroup() && Node.Is<FTableTreeNode>()) { const FTableTreeNode& TableTreeNode = Node.As<FTableTreeNode>(); if (TableTreeNode.HasAggregatedValue(Column.GetId())) { return TableTreeNode.GetAggregatedValue(Column.GetId()); } } return GetNodeValue(Node); } }
116 Объявляет — const int32 HierarchyColumnIndex = -1;
117 Объявляет — const TCHAR* HierarchyColumnName = nullptr;
118 Вызывает AddHierarchyColumn(HierarchyColumnIndex, HierarchyColumnName)
120 Объявляет — FTableColumn& HierarchyColumn = *GetColumns()[0];
121 Вызывает HierarchyColumn.SetInitialWidth(200.0f)
122 Вызывает HierarchyColumn.SetShortName(LOCTEXT("HierarchyColumnName", "Hierarchy"))
123 Вызывает HierarchyColumn.SetTitleName(LOCTEXT("HierarchyColumnTitle", "UObject Hierarchy"))
124 Вызывает HierarchyColumn.SetDescription(LOCTEXT("HierarchyColumnDesc", "Hierarchy of the UObject's tree"))
127 Объявляет — int32 ColumnIndex = 0;
132 Если (!bIsSimplifiedMode)
134   Объявляет — TSharedRef<FTableColumn> ColumnRef = MakeShared<FTableColumn>(FObjectTableColumns::ObjectCountColumnId);
135   Объявляет — FTableColumn& Column = *ColumnRef;
137   Вызывает Column.SetIndex(ColumnIndex++)
139   Вызывает Column.SetShortName(LOCTEXT("ObjectCountColumnName", "Count"))
140   Вызывает Column.SetTitleName(LOCTEXT("ObjectCountColumnTitle", "Object Count"))
141   Вызывает Column.SetDescription(LOCTEXT("ObjectCountColumnDesc", "The number of the UObject instances"))
143   Вызывает Column.SetFlags(ETableColumnFlags::CanBeHidden | ETableColumnFlags::CanBeFiltered)
146   Вызывает Column.SetHorizontalAlignment(HAlign_Right)
147   Вызывает Column.SetInitialWidth(60.0f)
149   Вызывает Column.SetDataType(ETableCellDataType::Int64)
151   Операция — class FValueGetter : public FAggregatedValueGetter { public: virtual const TOptional<FTableCellValue> GetNodeValue(const FBaseTreeNode& Node) const override { if (Node.IsGroup() && Node.Is<FTableTreeNode>()) { const FTableTreeNode& TableTreeNode = Node.As<FTableTreeNode>(); if (TableTreeNode.HasAggregatedValue(FObjectTableColumns::ObjectCountColumnId)) { return TableTreeNode.GetAggregatedValue(FObjectTableColumns::ObjectCountColumnId); } } if (Node.Is<FObjectNode>()) { return FTableCellValue(static_cast<int64>(1)); } return TOptional<FTableCellValue>(); } }
171   Объявляет — TSharedRef<ITableCellValueGetter> Getter = MakeShared<FValueGetter>();
172   Вызывает Column.SetValueGetter(Getter)
174   Объявляет — TSharedRef<ITableCellValueFormatter> Formatter = MakeShared<FInt64ValueFormatterAsNumber>();
175   Вызывает Column.SetValueFormatter(Formatter)
177   Объявляет — TSharedRef<ITableCellValueSorter> Sorter = MakeShared<FSorterByInt64Value>(ColumnRef);
178   Вызывает Column.SetValueSorter(Sorter)
179   Вызывает Column.SetInitialSortMode(EColumnSortMode::Descending)
181   Вызывает Column.SetAggregation(ETableColumnAggregation::Sum)
183   Вызывает AddColumn(ColumnRef)
188 Если (!bIsSimplifiedMode)
190   Объявляет — TSharedRef<FTableColumn> ColumnRef = MakeShared<FTableColumn>(FObjectTableColumns::ObjectNameColumnId);
191   Объявляет — FTableColumn& Column = *ColumnRef;
193   Вызывает Column.SetIndex(ColumnIndex++)
195   Вызывает Column.SetShortName(LOCTEXT("ObjectNameColumnName", "Name"))
196   Вызывает Column.SetTitleName(LOCTEXT("ObjectNameColumnTitle", "Object Name"))
197   Вызывает Column.SetDescription(LOCTEXT("ObjectNameColumnDesc", "The name of the UObject instance"))
199   Вызывает Column.SetFlags(ETableColumnFlags::CanBeHidden | ETableColumnFlags::CanBeFiltered)
202   Вызывает Column.SetHorizontalAlignment(HAlign_Left)
203   Вызывает Column.SetInitialWidth(120.0f)
205   Вызывает Column.SetDataType(ETableCellDataType::CString)
207   Операция — class FValueGetter : public FAggregatedValueGetter { public: virtual const TOptional<FTableCellValue> GetNodeValue(const FBaseTreeNode& Node) const override { if (Node.Is<FObjectNode>()) { const FObjectNode& ObjectNode = Node.As<FObjectNode>(); return FTableCellValue(ObjectNode.GetObjectName()); } return TOptional<FTableCellValue>(); } }
220   Объявляет — TSharedRef<ITableCellValueGetter> Getter = MakeShared<FValueGetter>();
221   Вызывает Column.SetValueGetter(Getter)
223   Объявляет — TSharedRef<ITableCellValueFormatter> Formatter = MakeShared<FCStringValueFormatterAsText>();
224   Вызывает Column.SetValueFormatter(Formatter)
226   Объявляет — TSharedRef<ITableCellValueSorter> Sorter = MakeShared<FSorterByCStringValue>(ColumnRef);
227   Вызывает Column.SetValueSorter(Sorter)
229   Вызывает Column.SetAggregation(ETableColumnAggregation::SameValue)
231   Вызывает AddColumn(ColumnRef)
240 Если (!bIsSimplifiedMode)
242   Объявляет — TSharedRef<FTableColumn> ColumnRef = MakeShared<FTableColumn>(FObjectTableColumns::ObjectIdColumnId);
243   Объявляет — FTableColumn& Column = *ColumnRef;
245   Вызывает Column.SetIndex(ColumnIndex++)
247   Вызывает Column.SetShortName(LOCTEXT("ObjectIdColumnName", "Object Id"))
248   Вызывает Column.SetTitleName(LOCTEXT("ObjectIdColumnTitle", "Object Id"))
249   Вызывает Column.SetDescription(LOCTEXT("ObjectIdColumnDesc", "The id of the UObject instance"))
251   Вызывает Column.SetFlags(ETableColumnFlags::ShouldBeVisible | ETableColumnFlags::CanBeHidden | ETableColumnFlags::CanBeFiltered)
255   Вызывает Column.SetHorizontalAlignment(HAlign_Left)
256   Вызывает Column.SetInitialWidth(60.0f)
258   Вызывает Column.SetDataType(ETableCellDataType::Int64)
260   Операция — class FValueGetter : public FAggregatedValueGetter { public: virtual const TOptional<FTableCellValue> GetNodeValue(const FBaseTreeNode& Node) const override { if (Node.Is<FObjectNode>()) { const FObjectNode& ObjectNode = Node.As<FObjectNode>(); const uint32 Id = ObjectNode.GetObjectId(); if (Id != uint32(-1)) { return FTableCellValue(int64(Id)); } } return TOptional<FTableCellValue>(); } }
277   Объявляет — TSharedRef<ITableCellValueGetter> Getter = MakeShared<FValueGetter>();
278   Вызывает Column.SetValueGetter(Getter)
280   Объявляет — TSharedRef<ITableCellValueFormatter> Formatter = MakeShared<FInt64ValueFormatterAsNumber>();
281   Вызывает Column.SetValueFormatter(Formatter)
283   Объявляет — TSharedRef<ITableCellValueSorter> Sorter = MakeShared<FSorterByInt64Value>(ColumnRef);
284   Вызывает Column.SetValueSorter(Sorter)
285   Вызывает Column.SetInitialSortMode(EColumnSortMode::Descending)
290   Вызывает Column.SetAggregation(ETableColumnAggregation::None)
292   Вызывает AddColumn(ColumnRef)
297 Если (!bIsSimplifiedMode)
299   Объявляет — TSharedRef<FTableColumn> ColumnRef = MakeShared<FTableColumn>(FObjectTableColumns::ClassNameColumnId);
300   Объявляет — FTableColumn& Column = *ColumnRef;
302   Вызывает Column.SetIndex(ColumnIndex++)
304   Вызывает Column.SetShortName(LOCTEXT("ClassNameColumnName", "Class"))
305   Вызывает Column.SetTitleName(LOCTEXT("ClassNameColumnTitle", "Class Name"))
306   Вызывает Column.SetDescription(LOCTEXT("ClassNameColumnDesc", "The name of the UClass of the current UObject instance"))
308   Вызывает Column.SetFlags(ETableColumnFlags::ShouldBeVisible | ETableColumnFlags::CanBeHidden | ETableColumnFlags::CanBeFiltered)
312   Вызывает Column.SetHorizontalAlignment(HAlign_Left)
313   Вызывает Column.SetInitialWidth(120.0f)
315   Вызывает Column.SetDataType(ETableCellDataType::CString)
317   Операция — class FValueGetter : public FAggregatedValueGetter { public: virtual const TOptional<FTableCellValue> GetNodeValue(const FBaseTreeNode& Node) const override { if (Node.Is<FObjectNode>()) { const FObjectNode& ObjectNode = Node.As<FObjectNode>(); TSharedPtr<FObjectNode> ClassNode = ObjectNode.GetClass(); if (ClassNode.IsValid()) { return FTableCellValue(ClassNode->GetObjectName()); } } return TOptional<FTableCellValue>(); } }
334   Объявляет — TSharedRef<ITableCellValueGetter> Getter = MakeShared<FValueGetter>();
335   Вызывает Column.SetValueGetter(Getter)
337   Объявляет — TSharedRef<ITableCellValueFormatter> Formatter = MakeShared<FCStringValueFormatterAsText>();
338   Вызывает Column.SetValueFormatter(Formatter)
340   Объявляет — TSharedRef<ITableCellValueSorter> Sorter = MakeShared<FSorterByCStringValue>(ColumnRef);
341   Вызывает Column.SetValueSorter(Sorter)
343   Вызывает Column.SetAggregation(ETableColumnAggregation::SameValue)
345   Вызывает AddColumn(ColumnRef)
350 Если (!bIsSimplifiedMode)
352   Объявляет — TSharedRef<FTableColumn> ColumnRef = MakeShared<FTableColumn>(FObjectTableColumns::ClassIdColumnId);
353   Объявляет — FTableColumn& Column = *ColumnRef;
355   Вызывает Column.SetIndex(ColumnIndex++)
357   Вызывает Column.SetShortName(LOCTEXT("ClassIdColumnName", "Class Id"))
358   Вызывает Column.SetTitleName(LOCTEXT("ClassIdColumnTitle", "Class Id"))
359   Вызывает Column.SetDescription(LOCTEXT("ClassIdColumnDesc", "The id of the UClass of the current UObject instance"))
361   Вызывает Column.SetFlags(ETableColumnFlags::CanBeHidden | ETableColumnFlags::CanBeFiltered)
364   Вызывает Column.SetHorizontalAlignment(HAlign_Left)
365   Вызывает Column.SetInitialWidth(60.0f)
367   Вызывает Column.SetDataType(ETableCellDataType::Int64)
369   Операция — class FValueGetter : public FAggregatedValueGetter { public: virtual const TOptional<FTableCellValue> GetNodeValue(const FBaseTreeNode& Node) const override { if (Node.Is<FObjectNode>()) { const FObjectNode& ObjectNode = Node.As<FObjectNode>(); const uint32 Id = ObjectNode.GetClassId(); if (Id != uint32(-1)) { return FTableCellValue(int64(Id)); } } return TOptional<FTableCellValue>(); } }
386   Объявляет — TSharedRef<ITableCellValueGetter> Getter = MakeShared<FValueGetter>();
387   Вызывает Column.SetValueGetter(Getter)
389   Объявляет — TSharedRef<ITableCellValueFormatter> Formatter = MakeShared<FInt64ValueFormatterAsNumber>();
390   Вызывает Column.SetValueFormatter(Formatter)
392   Объявляет — TSharedRef<ITableCellValueSorter> Sorter = MakeShared<FSorterByInt64Value>(ColumnRef);
393   Вызывает Column.SetValueSorter(Sorter)
394   Вызывает Column.SetInitialSortMode(EColumnSortMode::Descending)
399   Вызывает Column.SetAggregation(ETableColumnAggregation::SameValue)
401   Вызывает AddColumn(ColumnRef)
406 Если (!bIsSimplifiedMode)
408   Объявляет — TSharedRef<FTableColumn> ColumnRef = MakeShared<FTableColumn>(FObjectTableColumns::OuterNameColumnId);
409   Объявляет — FTableColumn& Column = *ColumnRef;
411   Вызывает Column.SetIndex(ColumnIndex++)
413   Вызывает Column.SetShortName(LOCTEXT("OuterNameColumnName", "Outer"))
414   Вызывает Column.SetTitleName(LOCTEXT("OuterNameColumnTitle", "Outer Object Name"))
415   Вызывает Column.SetDescription(LOCTEXT("OuterNameColumnDesc", "The name of the outer UObject of the current UObject instance"))
417   Вызывает Column.SetFlags(ETableColumnFlags::ShouldBeVisible | ETableColumnFlags::CanBeHidden | ETableColumnFlags::CanBeFiltered)
421   Вызывает Column.SetHorizontalAlignment(HAlign_Left)
422   Вызывает Column.SetInitialWidth(120.0f)
424   Вызывает Column.SetDataType(ETableCellDataType::CString)
426   Операция — class FValueGetter : public FAggregatedValueGetter { public: virtual const TOptional<FTableCellValue> GetNodeValue(const FBaseTreeNode& Node) const override { if (Node.Is<FObjectNode>()) { const FObjectNode& ObjectNode = Node.As<FObjectNode>(); TSharedPtr<FObjectNode> OuterNode = ObjectNode.GetOuter(); if (OuterNode.IsValid()) { return FTableCellValue(OuterNode->GetObjectName()); } } return TOptional<FTableCellValue>(); } }
443   Объявляет — TSharedRef<ITableCellValueGetter> Getter = MakeShared<FValueGetter>();
444   Вызывает Column.SetValueGetter(Getter)
446   Объявляет — TSharedRef<ITableCellValueFormatter> Formatter = MakeShared<FCStringValueFormatterAsText>();
447   Вызывает Column.SetValueFormatter(Formatter)
449   Объявляет — TSharedRef<ITableCellValueSorter> Sorter = MakeShared<FSorterByCStringValue>(ColumnRef);
450   Вызывает Column.SetValueSorter(Sorter)
452   Вызывает Column.SetAggregation(ETableColumnAggregation::SameValue)
454   Вызывает AddColumn(ColumnRef)
459 Если (!bIsSimplifiedMode)
461   Объявляет — TSharedRef<FTableColumn> ColumnRef = MakeShared<FTableColumn>(FObjectTableColumns::OuterIdColumnId);
462   Объявляет — FTableColumn& Column = *ColumnRef;
464   Вызывает Column.SetIndex(ColumnIndex++)
466   Вызывает Column.SetShortName(LOCTEXT("OuterIdColumnName", "Outer Id"))
467   Вызывает Column.SetTitleName(LOCTEXT("OuterIdColumnTitle", "Outer Id"))
468   Вызывает Column.SetDescription(LOCTEXT("OuterIdColumnDesc", "The id of the outer UObject of current UObject instance"))
470   Вызывает Column.SetFlags(ETableColumnFlags::CanBeHidden | ETableColumnFlags::CanBeFiltered)
473   Вызывает Column.SetHorizontalAlignment(HAlign_Left)
474   Вызывает Column.SetInitialWidth(60.0f)
476   Вызывает Column.SetDataType(ETableCellDataType::Int64)
478   Операция — class FValueGetter : public FAggregatedValueGetter { public: virtual const TOptional<FTableCellValue> GetNodeValue(const FBaseTreeNode& Node) const override { if (Node.Is<FObjectNode>()) { const FObjectNode& ObjectNode = Node.As<FObjectNode>(); const uint32 Id = ObjectNode.GetOuterId(); if (Id != uint32(-1)) { return FTableCellValue(int64(Id)); } } return TOptional<FTableCellValue>(); } }
495   Объявляет — TSharedRef<ITableCellValueGetter> Getter = MakeShared<FValueGetter>();
496   Вызывает Column.SetValueGetter(Getter)
498   Объявляет — TSharedRef<ITableCellValueFormatter> Formatter = MakeShared<FInt64ValueFormatterAsNumber>();
499   Вызывает Column.SetValueFormatter(Formatter)
501   Объявляет — TSharedRef<ITableCellValueSorter> Sorter = MakeShared<FSorterByInt64Value>(ColumnRef);
502   Вызывает Column.SetValueSorter(Sorter)
503   Вызывает Column.SetInitialSortMode(EColumnSortMode::Descending)
508   Вызывает Column.SetAggregation(ETableColumnAggregation::SameValue)
510   Вызывает AddColumn(ColumnRef)
515 Если (!bIsSimplifiedMode)
517   Объявляет — TSharedRef<FTableColumn> ColumnRef = MakeShared<FTableColumn>(FObjectTableColumns::PackageNameColumnId);
518   Объявляет — FTableColumn& Column = *ColumnRef;
520   Вызывает Column.SetIndex(ColumnIndex++)
522   Вызывает Column.SetShortName(LOCTEXT("PackageNameColumnName", "Package"))
523   Вызывает Column.SetTitleName(LOCTEXT("PackageNameColumnTitle", "Package Name"))
524   Вызывает Column.SetDescription(LOCTEXT("PackageNameColumnDesc", "The name of the UPackage of the current UObject instance"))
526   Вызывает Column.SetFlags(ETableColumnFlags::ShouldBeVisible | ETableColumnFlags::CanBeHidden | ETableColumnFlags::CanBeFiltered)
530   Вызывает Column.SetHorizontalAlignment(HAlign_Left)
531   Вызывает Column.SetInitialWidth(120.0f)
533   Вызывает Column.SetDataType(ETableCellDataType::CString)
535   Операция — class FValueGetter : public FAggregatedValueGetter { public: virtual const TOptional<FTableCellValue> GetNodeValue(const FBaseTreeNode& Node) const override { if (Node.Is<FObjectNode>()) { const FObjectNode& ObjectNode = Node.As<FObjectNode>(); TSharedPtr<FObjectNode> PackageNode = ObjectNode.GetPackage(); if (PackageNode.IsValid()) { return FTableCellValue(PackageNode->GetObjectName()); } } return TOptional<FTableCellValue>(); } }
552   Объявляет — TSharedRef<ITableCellValueGetter> Getter = MakeShared<FValueGetter>();
553   Вызывает Column.SetValueGetter(Getter)
555   Объявляет — TSharedRef<ITableCellValueFormatter> Formatter = MakeShared<FCStringValueFormatterAsText>();
556   Вызывает Column.SetValueFormatter(Formatter)
558   Объявляет — TSharedRef<ITableCellValueSorter> Sorter = MakeShared<FSorterByCStringValue>(ColumnRef);
559   Вызывает Column.SetValueSorter(Sorter)
561   Вызывает Column.SetAggregation(ETableColumnAggregation::SameValue)
563   Вызывает AddColumn(ColumnRef)
568 Если (!bIsSimplifiedMode)
570   Объявляет — TSharedRef<FTableColumn> ColumnRef = MakeShared<FTableColumn>(FObjectTableColumns::PackageIdColumnId);
571   Объявляет — FTableColumn& Column = *ColumnRef;
573   Вызывает Column.SetIndex(ColumnIndex++)
575   Вызывает Column.SetShortName(LOCTEXT("PackageIdColumnName", "Package Id"))
576   Вызывает Column.SetTitleName(LOCTEXT("PackageIdColumnTitle", "Package Object Id"))
577   Вызывает Column.SetDescription(LOCTEXT("PackageIdColumnDesc", "The object id of the outer package of the current object instance"))
579   Вызывает Column.SetFlags(ETableColumnFlags::CanBeHidden | ETableColumnFlags::CanBeFiltered)
582   Вызывает Column.SetHorizontalAlignment(HAlign_Left)
583   Вызывает Column.SetInitialWidth(60.0f)
585   Вызывает Column.SetDataType(ETableCellDataType::Int64)
587   Операция — class FValueGetter : public FAggregatedValueGetter { public: virtual const TOptional<FTableCellValue> GetNodeValue(const FBaseTreeNode& Node) const override { if (Node.Is<FObjectNode>()) { const FObjectNode& ObjectNode = Node.As<FObjectNode>(); TSharedPtr<FObjectNode> Package = ObjectNode.GetPackage(); if (Package.IsValid() && Package->GetObjectId() != uint32(-1)) { return FTableCellValue(int64(Package->GetObjectId())); } } return TOptional<FTableCellValue>(); } }
604   Объявляет — TSharedRef<ITableCellValueGetter> Getter = MakeShared<FValueGetter>();
605   Вызывает Column.SetValueGetter(Getter)
607   Объявляет — TSharedRef<ITableCellValueFormatter> Formatter = MakeShared<FInt64ValueFormatterAsNumber>();
608   Вызывает Column.SetValueFormatter(Formatter)
610   Объявляет — TSharedRef<ITableCellValueSorter> Sorter = MakeShared<FSorterByInt64Value>(ColumnRef);
611   Вызывает Column.SetValueSorter(Sorter)
612   Вызывает Column.SetInitialSortMode(EColumnSortMode::Descending)
617   Вызывает Column.SetAggregation(ETableColumnAggregation::SameValue)
619   Вызывает AddColumn(ColumnRef)
624 Если (!bIsSimplifiedMode)
626   Объявляет — TSharedRef<FTableColumn> ColumnRef = MakeShared<FTableColumn>(FObjectTableColumns::PackageUniqueIdColumnId);
627   Объявляет — FTableColumn& Column = *ColumnRef;
629   Вызывает Column.SetIndex(ColumnIndex++)
631   Вызывает Column.SetShortName(LOCTEXT("PackageUniqueIdColumnName", "Package UId"))
632   Вызывает Column.SetTitleName(LOCTEXT("PackageUniqueIdColumnTitle", "Package Unique Id"))
633   Вызывает Column.SetDescription(LOCTEXT("PackageUniqueIdColumnDesc", "The unique id of a UPackage object"))
635   Вызывает Column.SetFlags(ETableColumnFlags::CanBeHidden | ETableColumnFlags::CanBeFiltered)
638   Вызывает Column.SetHorizontalAlignment(HAlign_Left)
639   Вызывает Column.SetInitialWidth(60.0f)
641   Вызывает Column.SetDataType(ETableCellDataType::Int64)
643   Операция — class FValueGetter : public FAggregatedValueGetter { public: virtual const TOptional<FTableCellValue> GetNodeValue(const FBaseTreeNode& Node) const override { if (Node.Is<FPackageObjectNode>()) { const FPackageObjectNode& PackageNode = Node.As<FPackageObjectNode>(); const uint64 PackageUniqueId = PackageNode.GetPackageId(); return FTableCellValue(int64(PackageUniqueId)); } return TOptional<FTableCellValue>(); } }
657   Объявляет — TSharedRef<ITableCellValueGetter> Getter = MakeShared<FValueGetter>();
658   Вызывает Column.SetValueGetter(Getter)
660   Операция — class FValueFormatter : public FTableCellValueFormatter { public: virtual FText FormatValue(const TOptional<FTableCellValue>& InValue) const override { return InValue.IsSet() ? FText::FromString(FString::Printf(TEXT("0x%llX"), static_cast<uint64>(InValue.GetValue().Int64))) : FText::GetEmpty(); } }
670   Объявляет — TSharedRef<ITableCellValueFormatter> Formatter = MakeShared<FValueFormatter>();
671   Вызывает Column.SetValueFormatter(Formatter)
673   Объявляет — TSharedRef<ITableCellValueSorter> Sorter = MakeShared<FSorterByInt64Value>(ColumnRef);
674   Вызывает Column.SetValueSorter(Sorter)
675   Вызывает Column.SetInitialSortMode(EColumnSortMode::Descending)
680   Вызывает Column.SetAggregation(ETableColumnAggregation::None)
682   Вызывает AddColumn(ColumnRef)
687 Если (!bIsSimplifiedMode)
689   Объявляет — TSharedRef<FTableColumn> ColumnRef = MakeShared<FTableColumn>(FObjectTableColumns::PackagePathColumnId);
690   Объявляет — FTableColumn& Column = *ColumnRef;
692   Вызывает Column.SetIndex(ColumnIndex++)
694   Вызывает Column.SetShortName(LOCTEXT("PackagePathColumnName", "Package Path"))
695   Вызывает Column.SetTitleName(LOCTEXT("PackagePathColumnTitle", "Package Path"))
696   Вызывает Column.SetDescription(LOCTEXT("PackagePathColumnDesc", "The path of a UPackage object"))
698   Вызывает Column.SetFlags(ETableColumnFlags::CanBeHidden | ETableColumnFlags::CanBeFiltered)
701   Вызывает Column.SetHorizontalAlignment(HAlign_Left)
702   Вызывает Column.SetInitialWidth(120.0f)
704   Вызывает Column.SetDataType(ETableCellDataType::CString)
706   Операция — class FValueGetter : public FAggregatedValueGetter { public: virtual const TOptional<FTableCellValue> GetNodeValue(const FBaseTreeNode& Node) const override { if (Node.Is<FPackageObjectNode>()) { const FPackageObjectNode& PackageNode = Node.As<FPackageObjectNode>(); if (PackageNode.GetPath()) { return FTableCellValue(PackageNode.GetPath()); } } return TOptional<FTableCellValue>(); } }
722   Объявляет — TSharedRef<ITableCellValueGetter> Getter = MakeShared<FValueGetter>();
723   Вызывает Column.SetValueGetter(Getter)
725   Объявляет — TSharedRef<ITableCellValueFormatter> Formatter = MakeShared<FCStringValueFormatterAsText>();
726   Вызывает Column.SetValueFormatter(Formatter)
728   Объявляет — TSharedRef<ITableCellValueSorter> Sorter = MakeShared<FSorterByCStringValue>(ColumnRef);
729   Вызывает Column.SetValueSorter(Sorter)
731   Вызывает Column.SetAggregation(ETableColumnAggregation::SameValue)
733   Вызывает AddColumn(ColumnRef)
737 Если (!bIsSimplifiedMode)
739   Объявляет — TSharedRef<FTableColumn> ColumnRef = MakeShared<FTableColumn>(FObjectTableColumns::SourcePackageNameColumnId);
740   Объявляет — FTableColumn& Column = *ColumnRef;
742   Вызывает Column.SetIndex(ColumnIndex++)
744   Вызывает Column.SetShortName(LOCTEXT("SourcePackageNameColumnName", "Source Pkg"))
745   Вызывает Column.SetTitleName(LOCTEXT("SourcePackageNameColumnTitle", "Source Package Name"))
746   Вызывает Column.SetDescription(LOCTEXT("SourcePackageNameColumnDesc", "The editor source package name; differs from the object path for streamed/instanced level packages"))
748   Вызывает Column.SetFlags(ETableColumnFlags::CanBeHidden | ETableColumnFlags::CanBeFiltered)
751   Вызывает Column.SetHorizontalAlignment(HAlign_Left)
752   Вызывает Column.SetInitialWidth(200.0f)
754   Вызывает Column.SetDataType(ETableCellDataType::CString)
756   Операция — class FValueGetter : public FAggregatedValueGetter { public: virtual const TOptional<FTableCellValue> GetNodeValue(const FBaseTreeNode& Node) const override { if (Node.Is<FPackageObjectNode>()) { const FPackageObjectNode& PackageNode = Node.As<FPackageObjectNode>(); if (PackageNode.IsIdentityMasked()) { return FTableCellValue(TEXT("")); } if (PackageNode.GetSourcePackageName()) { return FTableCellValue(PackageNode.GetSourcePackageName()); } } return TOptional<FTableCellValue>(); } }
776   Объявляет — TSharedRef<ITableCellValueGetter> Getter = MakeShared<FValueGetter>();
777   Вызывает Column.SetValueGetter(Getter)
779   Объявляет — TSharedRef<ITableCellValueFormatter> Formatter = MakeShared<FCStringValueFormatterAsText>();
780   Вызывает Column.SetValueFormatter(Formatter)
782   Объявляет — TSharedRef<ITableCellValueSorter> Sorter = MakeShared<FSorterByCStringValue>(ColumnRef);
783   Вызывает Column.SetValueSorter(Sorter)
785   Вызывает Column.SetAggregation(ETableColumnAggregation::SameValue)
787   Вызывает AddColumn(ColumnRef)
792 Если (!bIsSimplifiedMode)
794   Объявляет — TSharedRef<FTableColumn> ColumnRef = MakeShared<FTableColumn>(FObjectTableColumns::ObjectFlagsColumnId);
795   Объявляет — FTableColumn& Column = *ColumnRef;
797   Вызывает Column.SetIndex(ColumnIndex++)
799   Вызывает Column.SetShortName(LOCTEXT("ObjectFlagsColumnName", "Flags"))
800   Вызывает Column.SetTitleName(LOCTEXT("ObjectFlagsColumnTitle", "Flags"))
801   Вызывает Column.SetDescription(LOCTEXT("ObjectFlagsColumnDesc", "The flags of the UObject instance"))
803   Вызывает Column.SetFlags(ETableColumnFlags::ShouldBeVisible | ETableColumnFlags::CanBeHidden | ETableColumnFlags::CanBeFiltered)
807   Вызывает Column.SetHorizontalAlignment(HAlign_Left)
808   Вызывает Column.SetInitialWidth(140.0f)
810   Вызывает Column.SetDataType(ETableCellDataType::Text)
812   Операция — class FValueGetter : public FAggregatedValueGetter { public: virtual const TOptional<FTableCellValue> GetNodeValue(const FBaseTreeNode& Node) const override { if (Node.Is<FObjectNode>()) { const FObjectNode& ObjectNode = Node.As<FObjectNode>(); FString FlagsStr = LexToString(EObjectFlags(ObjectNode.GetObjectFlags())); return FTableCellValue(FText::FromString(FlagsStr)); } return TOptional<FTableCellValue>(); } virtual uint64 GetValueId(const FTableColumn& Column, const FBaseTreeNode& Node) const override { if (Node.Is<FObjectNode>()) { const FObjectNode& ObjectNode = Node.As<FObjectNode>(); return uint64(ObjectNode.GetObjectFlags()); } return 0; } }
835   Объявляет — TSharedRef<ITableCellValueGetter> Getter = MakeShared<FValueGetter>();
836   Вызывает Column.SetValueGetter(Getter)
838   Объявляет — TSharedRef<ITableCellValueFormatter> Formatter = MakeShared<FTextValueFormatter>();
839   Вызывает Column.SetValueFormatter(Formatter)
841   Объявляет — TSharedRef<ITableCellValueSorter> Sorter = MakeShared<FSorterByTextValueWithId>(ColumnRef);
842   Вызывает Column.SetValueSorter(Sorter)
843   Вызывает Column.SetInitialSortMode(EColumnSortMode::Descending)
848   Вызывает Column.SetAggregation(ETableColumnAggregation::SameValue)
850   Вызывает AddColumn(ColumnRef)
855 Если (!bIsSimplifiedMode)
857   Объявляет — TSharedRef<FTableColumn> ColumnRef = MakeShared<FTableColumn>(FObjectTableColumns::ObjectPathColumnId);
858   Объявляет — FTableColumn& Column = *ColumnRef;
860   Вызывает Column.SetIndex(ColumnIndex++)
862   Вызывает Column.SetShortName(LOCTEXT("ObjectPathColumnName", "Path"))
863   Вызывает Column.SetTitleName(LOCTEXT("ObjectPathColumnTitle", "Object Path"))
864   Вызывает Column.SetDescription(LOCTEXT("ObjectPathColumnDesc", "The path of the UObject instance"))
866   Вызывает Column.SetFlags(ETableColumnFlags::CanBeHidden | ETableColumnFlags::CanBeFiltered)
869   Вызывает Column.SetHorizontalAlignment(HAlign_Left)
870   Вызывает Column.SetInitialWidth(200.0f)
872   Вызывает Column.SetDataType(ETableCellDataType::CString)
874   Операция — class FValueGetter : public FAggregatedValueGetter { public: virtual const TOptional<FTableCellValue> GetNodeValue(const FBaseTreeNode& Node) const override { if (Node.Is<FObjectNode>()) { const FObjectNode& ObjectNode = Node.As<FObjectNode>(); return FTableCellValue(*ObjectNode.GetObjectPath()); } return TOptional<FTableCellValue>(); } }
887   Объявляет — TSharedRef<ITableCellValueGetter> Getter = MakeShared<FValueGetter>();
888   Вызывает Column.SetValueGetter(Getter)
890   Объявляет — TSharedRef<ITableCellValueFormatter> Formatter = MakeShared<FCStringValueFormatterAsText>();
891   Вызывает Column.SetValueFormatter(Formatter)
893   Объявляет — TSharedRef<ITableCellValueSorter> Sorter = MakeShared<FSorterByCStringValue>(ColumnRef);
894   Вызывает Column.SetValueSorter(Sorter)
896   Вызывает Column.SetAggregation(ETableColumnAggregation::SameValue)
898   Вызывает AddColumn(ColumnRef)
903 Если (!bIsSimplifiedMode)
905   Объявляет — TSharedRef<FTableColumn> ColumnRef = MakeShared<FTableColumn>(FObjectTableColumns::VersePathColumnId);
906   Объявляет — FTableColumn& Column = *ColumnRef;
908   Вызывает Column.SetIndex(ColumnIndex++)
910   Вызывает Column.SetShortName(LOCTEXT("VersePathColumnName", "Verse Path"))
911   Вызывает Column.SetTitleName(LOCTEXT("VersePathColumnTitle", "Verse Path"))
912   Вызывает Column.SetDescription(LOCTEXT("VersePathColumnDesc", "The Verse path of the UObject instance"))
914   Вызывает Column.SetFlags(ETableColumnFlags::CanBeHidden | ETableColumnFlags::CanBeFiltered)
917   Вызывает Column.SetHorizontalAlignment(HAlign_Left)
918   Вызывает Column.SetInitialWidth(200.0f)
920   Вызывает Column.SetDataType(ETableCellDataType::CString)
922   Операция — class FValueGetter : public FAggregatedValueGetter { public: virtual const TOptional<FTableCellValue> GetNodeValue(const FBaseTreeNode& Node) const override { if (Node.Is<FObjectNode>()) { const FObjectNode& ObjectNode = Node.As<FObjectNode>(); return FTableCellValue(ObjectNode.GetVersePath()); } return TOptional<FTableCellValue>(); } }
935   Объявляет — TSharedRef<ITableCellValueGetter> Getter = MakeShared<FValueGetter>();
936   Вызывает Column.SetValueGetter(Getter)
938   Объявляет — TSharedRef<ITableCellValueFormatter> Formatter = MakeShared<FCStringValueFormatterAsText>();
939   Вызывает Column.SetValueFormatter(Formatter)
941   Объявляет — TSharedRef<ITableCellValueSorter> Sorter = MakeShared<FSorterByCStringValue>(ColumnRef);
942   Вызывает Column.SetValueSorter(Sorter)
944   Вызывает Column.SetAggregation(ETableColumnAggregation::SameValue)
946   Вызывает AddColumn(ColumnRef)
951 Если (!bIsSimplifiedMode)
953   Объявляет — TSharedRef<FTableColumn> ColumnRef = MakeShared<FTableColumn>(FObjectTableColumns::SuperIdColumnId);
954   Объявляет — FTableColumn& Column = *ColumnRef;
956   Вызывает Column.SetIndex(ColumnIndex++)
958   Вызывает Column.SetShortName(LOCTEXT("SuperIdColumnName", "Super Id"))
959   Вызывает Column.SetTitleName(LOCTEXT("SuperIdColumnTitle", "Super Id"))
960   Вызывает Column.SetDescription(LOCTEXT("SuperIdColumnDesc", "The id of the super class/struct"))
962   Вызывает Column.SetFlags(ETableColumnFlags::CanBeHidden | ETableColumnFlags::CanBeFiltered)
965   Вызывает Column.SetHorizontalAlignment(HAlign_Left)
966   Вызывает Column.SetInitialWidth(60.0f)
968   Вызывает Column.SetDataType(ETableCellDataType::Int64)
970   Операция — class FValueGetter : public FAggregatedValueGetter { public: virtual const TOptional<FTableCellValue> GetNodeValue(const FBaseTreeNode& Node) const override { if (Node.Is<FStructObjectNode>()) { const FStructObjectNode& StructNode = Node.As<FStructObjectNode>(); const uint32 Id = StructNode.GetSuperId(); if (Id != uint32(-1)) { return FTableCellValue(int64(Id)); } } return TOptional<FTableCellValue>(); } }
987   Объявляет — TSharedRef<ITableCellValueGetter> Getter = MakeShared<FValueGetter>();
988   Вызывает Column.SetValueGetter(Getter)
990   Объявляет — TSharedRef<ITableCellValueFormatter> Formatter = MakeShared<FInt64ValueFormatterAsNumber>();
991   Вызывает Column.SetValueFormatter(Formatter)
993   Объявляет — TSharedRef<ITableCellValueSorter> Sorter = MakeShared<FSorterByInt64Value>(ColumnRef);
994   Вызывает Column.SetValueSorter(Sorter)
995   Вызывает Column.SetInitialSortMode(EColumnSortMode::Descending)
1000   Вызывает Column.SetAggregation(ETableColumnAggregation::SameValue)
1002   Вызывает AddColumn(ColumnRef)
1007 Если (!bIsSimplifiedMode)
1009   Объявляет — TSharedRef<FTableColumn> ColumnRef = MakeShared<FTableColumn>(FObjectTableColumns::InheritanceSuperIdColumnId);
1010   Объявляет — FTableColumn& Column = *ColumnRef;
1012   Вызывает Column.SetIndex(ColumnIndex++)
1014   Вызывает Column.SetShortName(LOCTEXT("InheritanceSuperIdColumnName", "Inheritance"))
1015   Вызывает Column.SetTitleName(LOCTEXT("InheritanceSuperIdColumnTitle", "Inheritance Super Id"))
1016   Вызывает Column.SetDescription(LOCTEXT("InheritanceSuperIdColumnDesc", "The id of the super class/struct (inheritance)"))
1018   Вызывает Column.SetFlags(ETableColumnFlags::CanBeHidden | ETableColumnFlags::CanBeFiltered)
1021   Вызывает Column.SetHorizontalAlignment(HAlign_Left)
1022   Вызывает Column.SetInitialWidth(60.0f)
1024   Вызывает Column.SetDataType(ETableCellDataType::Int64)
1026   Операция — class FValueGetter : public FAggregatedValueGetter { public: virtual const TOptional<FTableCellValue> GetNodeValue(const FBaseTreeNode& Node) const override { if (Node.Is<FStructObjectNode>()) { const FStructObjectNode& StructNode = Node.As<FStructObjectNode>(); const uint32 Id = StructNode.GetInheritanceSuperId(); if (Id != uint32(-1)) { return FTableCellValue(int64(Id)); } } return TOptional<FTableCellValue>(); } }
1043   Объявляет — TSharedRef<ITableCellValueGetter> Getter = MakeShared<FValueGetter>();
1044   Вызывает Column.SetValueGetter(Getter)
1046   Объявляет — TSharedRef<ITableCellValueFormatter> Formatter = MakeShared<FInt64ValueFormatterAsNumber>();
1047   Вызывает Column.SetValueFormatter(Formatter)
1049   Объявляет — TSharedRef<ITableCellValueSorter> Sorter = MakeShared<FSorterByInt64Value>(ColumnRef);
1050   Вызывает Column.SetValueSorter(Sorter)
1051   Вызывает Column.SetInitialSortMode(EColumnSortMode::Descending)
1056   Вызывает Column.SetAggregation(ETableColumnAggregation::SameValue)
1058   Вызывает AddColumn(ColumnRef)
1063 Если (!bIsSimplifiedMode)
1065   Объявляет — TSharedRef<FTableColumn> ColumnRef = MakeShared<FTableColumn>(FObjectTableColumns::StructureSizeColumnId);
1066   Объявляет — FTableColumn& Column = *ColumnRef;
1068   Вызывает Column.SetIndex(ColumnIndex++)
1070   Вызывает Column.SetShortName(LOCTEXT("StructureSizeColumnName", "Structure Size"))
1071   Вызывает Column.SetTitleName(LOCTEXT("StructureSizeColumnTitle", "Structure Size"))
1072   Вызывает Column.SetDescription(LOCTEXT("StructureSizeColumnDesc", "The estimated structure size (bytes) of the UStruct instance"))
1074   Вызывает Column.SetFlags(ETableColumnFlags::ShouldBeVisible | ETableColumnFlags::CanBeHidden | ETableColumnFlags::CanBeFiltered)
1078   Вызывает Column.SetHorizontalAlignment(HAlign_Right)
1079   Вызывает Column.SetInitialWidth(100.0f)
1081   Вызывает Column.SetDataType(ETableCellDataType::Int64)
1083   Операция — class FValueGetter : public FAggregatedValueGetter { public: virtual const TOptional<FTableCellValue> GetNodeValue(const FBaseTreeNode& Node) const override { if (Node.Is<FStructObjectNode>()) { const FStructObjectNode& StructNode = Node.As<FStructObjectNode>(); return FTableCellValue(int64(StructNode.GetStructureSize())); } return TOptional<FTableCellValue>(); } }
1096   Объявляет — TSharedRef<ITableCellValueGetter> Getter = MakeShared<FValueGetter>();
1097   Вызывает Column.SetValueGetter(Getter)
1099   Объявляет — TSharedRef<ITableCellValueFormatter> Formatter = MakeShared<FInt64ValueFormatterAsMemory>();
1100   Вызывает Column.SetValueFormatter(Formatter)
1102   Объявляет — TSharedRef<FSorterByInt64Value> Sorter = MakeShared<FSorterByInt64Value>(ColumnRef);
1103   Вызывает Sorter->SetShouldSortGroupsFirst(false)
1104   Вызывает Column.SetValueSorter(Sorter)
1105   Вызывает Column.SetInitialSortMode(EColumnSortMode::Descending)
1110   Вызывает Column.SetAggregation(ETableColumnAggregation::Sum)
1112   Вызывает AddColumn(ColumnRef)
1117 Объявляет — TSharedRef<FTableColumn> ColumnRef = MakeShared<FTableColumn>(FObjectTableColumns::SystemMemorySizeColumnId);
1118 Объявляет — FTableColumn& Column = *ColumnRef;
1120 Вызывает Column.SetIndex(ColumnIndex++)
1122 Вызывает Column.SetShortName(LOCTEXT("SystemMemorySizeColumnName", "System Mem"))
1123 Вызывает Column.SetTitleName(LOCTEXT("SystemMemorySizeColumnTitle", "System Memory Size"))
1124 Вызывает Column.SetDescription(LOCTEXT("SystemMemorySizeColumnDesc", "The estimated system memory size (bytes) of the UObject instance"))
1126 Если (bIsSimplifiedMode)
1128   Вызывает Column.SetFlags(ETableColumnFlags::CanBeHidden | ETableColumnFlags::CanBeFiltered)
1131 Иначе
1133   Вызывает Column.SetFlags(ETableColumnFlags::ShouldBeVisible | ETableColumnFlags::CanBeHidden | ETableColumnFlags::CanBeFiltered)
1138 Вызывает Column.SetHorizontalAlignment(HAlign_Right)
1139 Вызывает Column.SetInitialWidth(100.0f)
1141 Вызывает Column.SetDataType(ETableCellDataType::Int64)
1143 Операция — class FValueGetter : public FAggregatedValueGetter { public: virtual const TOptional<FTableCellValue> GetNodeValue(const FBaseTreeNode& Node) const override { if (Node.Is<FObjectNode>()) { const FObjectNode& ObjectNode = Node.As<FObjectNode>(); return FTableCellValue(int64(ObjectNode.GetSystemMemorySize())); } return TOptional<FTableCellValue>(); } }
1156 Объявляет — TSharedRef<ITableCellValueGetter> Getter = MakeShared<FValueGetter>();
1157 Вызывает Column.SetValueGetter(Getter)
1159 Объявляет — TSharedRef<ITableCellValueFormatter> Formatter = MakeShared<FInt64ValueFormatterAsMemory>();
1160 Вызывает Column.SetValueFormatter(Formatter)
1162 Объявляет — TSharedRef<FSorterByInt64Value> Sorter = MakeShared<FSorterByInt64Value>(ColumnRef);
1163 Вызывает Sorter->SetShouldSortGroupsFirst(false)
1164 Вызывает Column.SetValueSorter(Sorter)
1165 Вызывает Column.SetInitialSortMode(EColumnSortMode::Descending)
1170 Вызывает Column.SetAggregation(ETableColumnAggregation::Sum)
1172 Вызывает AddColumn(ColumnRef)
1177 Объявляет — TSharedRef<FTableColumn> ColumnRef = MakeShared<FTableColumn>(FObjectTableColumns::VideoMemorySizeColumnId);
1178 Объявляет — FTableColumn& Column = *ColumnRef;
1180 Вызывает Column.SetIndex(ColumnIndex++)
1182 Вызывает Column.SetShortName(LOCTEXT("VideoMemorySizeColumnName", "Video Mem"))
1183 Вызывает Column.SetTitleName(LOCTEXT("VideoMemorySizeColumnTitle", "Video Memory Size"))
1184 Вызывает Column.SetDescription(LOCTEXT("VideoMemorySizeColumnDesc", "The estimated video memory size (bytes) of the UObject instance"))
1186 Если (bIsSimplifiedMode)
1188   Вызывает Column.SetFlags(ETableColumnFlags::CanBeHidden | ETableColumnFlags::CanBeFiltered)
1191 Иначе
1193   Вызывает Column.SetFlags(ETableColumnFlags::ShouldBeVisible | ETableColumnFlags::CanBeHidden | ETableColumnFlags::CanBeFiltered)
1198 Вызывает Column.SetHorizontalAlignment(HAlign_Right)
1199 Вызывает Column.SetInitialWidth(100.0f)
1201 Вызывает Column.SetDataType(ETableCellDataType::Int64)
1203 Операция — class FValueGetter : public FAggregatedValueGetter { public: virtual const TOptional<FTableCellValue> GetNodeValue(const FBaseTreeNode& Node) const override { if (Node.Is<FObjectNode>()) { const FObjectNode& ObjectNode = Node.As<FObjectNode>(); return FTableCellValue(int64(ObjectNode.GetVideoMemorySize())); } return TOptional<FTableCellValue>(); } }
1216 Объявляет — TSharedRef<ITableCellValueGetter> Getter = MakeShared<FValueGetter>();
1217 Вызывает Column.SetValueGetter(Getter)
1219 Объявляет — TSharedRef<ITableCellValueFormatter> Formatter = MakeShared<FInt64ValueFormatterAsMemory>();
1220 Вызывает Column.SetValueFormatter(Formatter)
1222 Объявляет — TSharedRef<FSorterByInt64Value> Sorter = MakeShared<FSorterByInt64Value>(ColumnRef);
1223 Вызывает Sorter->SetShouldSortGroupsFirst(false)
1224 Вызывает Column.SetValueSorter(Sorter)
1225 Вызывает Column.SetInitialSortMode(EColumnSortMode::Descending)
1230 Вызывает Column.SetAggregation(ETableColumnAggregation::Sum)
1232 Вызывает AddColumn(ColumnRef)
1237 Объявляет — TSharedRef<FTableColumn> ColumnRef = MakeShared<FTableColumn>(FObjectTableColumns::EstimatedSizeColumnId);
1238 Объявляет — FTableColumn& Column = *ColumnRef;
1240 Вызывает Column.SetIndex(ColumnIndex++)
1242 Вызывает Column.SetShortName(LOCTEXT("EstimatedSizeColumnName", "Estimated Size"))
1243 Вызывает Column.SetTitleName(LOCTEXT("EstimatedSizeColumnTitle", "Estimated Size (MiB)"))
1244 Вызывает Column.SetDescription(LOCTEXT("EstimatedSizeColumnDesc", "The estimated memory size (system memory + video memory), in MiB"))
1246 Если (bIsSimplifiedMode)
1248   Вызывает Column.SetFlags(ETableColumnFlags::ShouldBeVisible | ETableColumnFlags::CanBeHidden | ETableColumnFlags::CanBeFiltered | ETableColumnFlags::IsDynamic)
1253 Иначе
1255   Вызывает Column.SetFlags(ETableColumnFlags::CanBeHidden | ETableColumnFlags::CanBeFiltered | ETableColumnFlags::IsDynamic)
1260 Вызывает Column.SetHorizontalAlignment(HAlign_Right)
1261 Вызывает Column.SetInitialWidth(100.0f)
1263 Вызывает Column.SetDataType(ETableCellDataType::Int64)
1265 Операция — class FValueGetter : public FAggregatedValueGetter { public: virtual const TOptional<FTableCellValue> GetNodeValue(const FBaseTreeNode& Node) const override { if (Node.Is<FObjectNode>()) { const FObjectNode& ObjectNode = Node.As<FObjectNode>(); return FTableCellValue(static_cast<int64>(ObjectNode.GetEstimatedMemorySize())); } return TOptional<FTableCellValue>(); } }
1278 Объявляет — TSharedRef<ITableCellValueGetter> Getter = MakeShared<FValueGetter>();
1279 Вызывает Column.SetValueGetter(Getter)
1281 Операция — class FEstimatedSizeFormatter : public FTableCellValueFormatter { public: virtual FText FormatValue(const TOptional<FTableCellValue>& InValue) const override { if (InValue.IsSet()) { const int64 Size = InValue.GetValue().Int64; if (Size > 0) { int64 SizeMB = Size / (1024 * 1024); if (SizeMB == 0) { return LOCTEXT("LessThan1MB", "< 1 MiB"); } return FText::Format(LOCTEXT("EstimatedSizeFmt", "{0} MiB"), FText::AsNumber(SizeMB)); } } return FText::GetEmpty(); } virtual FText FormatValueForTooltip(const TOptional<FTableCellValue>& InValue) const override { if (InValue.IsSet()) { const int64 Size = InValue.GetValue().Int64; if (Size == 0) { return FText::GetEmpty(); // LOCTEXT("ZeroMB", "0"); } FNumberFormattingOptions Options; Options.MaximumFractionalDigits = 2; return FText::Format(LOCTEXT("EstimatedSizeTooltipFmt", "{0} ({1} bytes)"), FText::AsMemory(Size, &Options), FText::AsNumber(Size)); } return FText::GetEmpty(); } }
1320 Объявляет — TSharedRef<ITableCellValueFormatter> Formatter = MakeShared<FEstimatedSizeFormatter>();
1321 Вызывает Column.SetValueFormatter(Formatter)
1323 Объявляет — TSharedRef<FSorterByInt64Value> Sorter = MakeShared<FSorterByInt64Value>(ColumnRef);
1324 Вызывает Sorter->SetShouldSortGroupsFirst(false)
1325 Вызывает Column.SetValueSorter(Sorter)
1326 Вызывает Column.SetInitialSortMode(EColumnSortMode::Descending)
1328 Вызывает Column.SetAggregation(ETableColumnAggregation::Sum)
1330 Вызывает AddColumn(ColumnRef)
1335 Объявляет — TSharedRef<FTableColumn> ColumnRef = MakeShared<FTableColumn>(FObjectTableColumns::ImpactColumnId);
1336 Объявляет — FTableColumn& Column = *ColumnRef;
1338 Вызывает Column.SetIndex(ColumnIndex++)
1340 Вызывает Column.SetShortName(LOCTEXT("ImpactColumnName", "Impact"))
1341 Вызывает Column.SetTitleName(LOCTEXT("ImpactColumnTitle", "Impact (%)"))
1342 Вызывает Column.SetDescription(LOCTEXT("ImpactColumnDesc", "The impact (percentage) of estimated memory size"))
1344 Если (bIsSimplifiedMode)
1346   Вызывает Column.SetFlags(ETableColumnFlags::ShouldBeVisible | ETableColumnFlags::CanBeHidden | ETableColumnFlags::CanBeFiltered | ETableColumnFlags::IsDynamic)
1351 Иначе
1353   Вызывает Column.SetFlags(ETableColumnFlags::CanBeHidden | ETableColumnFlags::CanBeFiltered | ETableColumnFlags::IsDynamic)
1358 Вызывает Column.SetHorizontalAlignment(HAlign_Right)
1359 Вызывает Column.SetInitialWidth(60.0f)
1361 Вызывает Column.SetDataType(ETableCellDataType::Double)
1363 Операция — class FValueGetter : public FTableCellValueGetter { public: virtual const TOptional<FTableCellValue> GetValue(const FTableColumn& Column, const FBaseTreeNode& Node) const override { TOptional<double> Impact = FObjectNode::GetEstimatedMemoryImpact(Node); if (Impact.IsSet()) { return FTableCellValue(static_cast<double>(Impact.GetValue())); } return TOptional<FTableCellValue>(); } }
1376 Объявляет — TSharedRef<ITableCellValueGetter> Getter = MakeShared<FValueGetter>();
1377 Вызывает Column.SetValueGetter(Getter)
1379 Операция — class FImpactFormatter : public FTableCellValueFormatter { public: virtual FText FormatValue(const TOptional<FTableCellValue>& InValue) const override { if (InValue.IsSet()) { const double Ratio = InValue.GetValue().Double; int64 Percent = FMath::RoundToInt(Ratio * 100.0); return FText::Format(LOCTEXT("ImpactFmt", "{0}%"), FText::AsNumber(Percent)); } return FText::GetEmpty(); } virtual FText FormatValueForTooltip(const TOptional<FTableCellValue>& InValue) const override { if (InValue.IsSet()) { const double Ratio = InValue.GetValue().Double; FNumberFormattingOptions Options; Options.MaximumFractionalDigits = 2; return FText::Format(LOCTEXT("ImpactTooltipFmt", "{0}"), FText::AsPercent(Ratio, &Options)); } return FText::GetEmpty(); } }
1404 Объявляет — TSharedRef<ITableCellValueFormatter> Formatter = MakeShared<FImpactFormatter>();
1405 Вызывает Column.SetValueFormatter(Formatter)
1407 Объявляет — TSharedRef<FSorterByDoubleValue> Sorter = MakeShared<FSorterByDoubleValue>(ColumnRef);
1408 Вызывает Sorter->SetShouldSortGroupsFirst(false)
1409 Вызывает Column.SetValueSorter(Sorter)
1410 Вызывает Column.SetInitialSortMode(EColumnSortMode::Descending)
1412 Вызывает Column.SetAggregation(ETableColumnAggregation::None)
1414 Вызывает AddColumn(ColumnRef)
1419 Объявляет — TSharedRef<FTableColumn> ColumnRef = MakeShared<FTableColumn>(FObjectTableColumns::TotalSystemMemorySizeColumnId);
1420 Объявляет — FTableColumn& Column = *ColumnRef;
1422 Вызывает Column.SetIndex(ColumnIndex++)
1424 Вызывает Column.SetShortName(LOCTEXT("TotalSystemMemorySizeColumnName", "Total System Mem"))
1425 Вызывает Column.SetTitleName(LOCTEXT("TotalSystemMemorySizeColumnTitle", "Total System Memory Size"))
1426 Вызывает Column.SetDescription(LOCTEXT("TotalSystemMemorySizeColumnDesc", "The total estimated system memory size (bytes) of the UObject instance (including sub-objects)"))
1428 Вызывает Column.SetFlags(ETableColumnFlags::CanBeHidden | ETableColumnFlags::CanBeFiltered)
1431 Вызывает Column.SetHorizontalAlignment(HAlign_Right)
1432 Вызывает Column.SetInitialWidth(100.0f)
1434 Вызывает Column.SetDataType(ETableCellDataType::Int64)
1436 Операция — class FValueGetter : public FAggregatedValueGetter { public: virtual const TOptional<FTableCellValue> GetNodeValue(const FBaseTreeNode& Node) const override { if (Node.Is<FObjectNode>()) { const FObjectNode& ObjectNode = Node.As<FObjectNode>(); return FTableCellValue(int64(ObjectNode.GetTotalSystemMemorySize())); } return TOptional<FTableCellValue>(); } }
1449 Объявляет — TSharedRef<ITableCellValueGetter> Getter = MakeShared<FValueGetter>();
1450 Вызывает Column.SetValueGetter(Getter)
1452 Объявляет — TSharedRef<ITableCellValueFormatter> Formatter = MakeShared<FInt64ValueFormatterAsMemory>();
1453 Вызывает Column.SetValueFormatter(Formatter)
1455 Объявляет — TSharedRef<FSorterByInt64Value> Sorter = MakeShared<FSorterByInt64Value>(ColumnRef);
1456 Вызывает Sorter->SetShouldSortGroupsFirst(false)
1457 Вызывает Column.SetValueSorter(Sorter)
1458 Вызывает Column.SetInitialSortMode(EColumnSortMode::Descending)
1463 Вызывает Column.SetAggregation(ETableColumnAggregation::Sum)
1465 Вызывает AddColumn(ColumnRef)
1470 Объявляет — TSharedRef<FTableColumn> ColumnRef = MakeShared<FTableColumn>(FObjectTableColumns::TotalVideoMemorySizeColumnId);
1471 Объявляет — FTableColumn& Column = *ColumnRef;
1473 Вызывает Column.SetIndex(ColumnIndex++)
1475 Вызывает Column.SetShortName(LOCTEXT("TotalVideoMemorySizeColumnName", "Total Video Mem"))
1476 Вызывает Column.SetTitleName(LOCTEXT("TotalVideoMemorySizeColumnTitle", "Total Video Memory Size"))
1477 Вызывает Column.SetDescription(LOCTEXT("TotalVideoMemorySizeColumnDesc", "The total estimated video memory size (bytes) of the UObject instance (including references)"))
1479 Вызывает Column.SetFlags(ETableColumnFlags::CanBeHidden | ETableColumnFlags::CanBeFiltered)
1482 Вызывает Column.SetHorizontalAlignment(HAlign_Right)
1483 Вызывает Column.SetInitialWidth(100.0f)
1485 Вызывает Column.SetDataType(ETableCellDataType::Int64)
1487 Операция — class FValueGetter : public FAggregatedValueGetter { public: virtual const TOptional<FTableCellValue> GetNodeValue(const FBaseTreeNode& Node) const override { if (Node.Is<FObjectNode>()) { const FObjectNode& ObjectNode = Node.As<FObjectNode>(); return FTableCellValue(int64(ObjectNode.GetTotalVideoMemorySize())); } return TOptional<FTableCellValue>(); } }
1500 Объявляет — TSharedRef<ITableCellValueGetter> Getter = MakeShared<FValueGetter>();
1501 Вызывает Column.SetValueGetter(Getter)
1503 Объявляет — TSharedRef<ITableCellValueFormatter> Formatter = MakeShared<FInt64ValueFormatterAsMemory>();
1504 Вызывает Column.SetValueFormatter(Formatter)
1506 Объявляет — TSharedRef<FSorterByInt64Value> Sorter = MakeShared<FSorterByInt64Value>(ColumnRef);
1507 Вызывает Sorter->SetShouldSortGroupsFirst(false)
1508 Вызывает Column.SetValueSorter(Sorter)
1509 Вызывает Column.SetInitialSortMode(EColumnSortMode::Descending)
1514 Вызывает Column.SetAggregation(ETableColumnAggregation::Sum)
1516 Вызывает AddColumn(ColumnRef)
1521 Объявляет — TSharedRef<FTableColumn> ColumnRef = MakeShared<FTableColumn>(FObjectTableColumns::TotalEstimatedSizeColumnId);
1522 Объявляет — FTableColumn& Column = *ColumnRef;
1524 Вызывает Column.SetIndex(ColumnIndex++)
1526 Вызывает Column.SetShortName(LOCTEXT("TotalEstimatedSizeColumnName", "Total Estimated Size"))
1527 Вызывает Column.SetTitleName(LOCTEXT("TotalEstimatedSizeColumnTitle", "Total Estimated Size (MiB)"))
1528 Вызывает Column.SetDescription(LOCTEXT("TotalEstimatedSizeColumnDesc", "The total estimated memory size (system memory + video memory, including sub-objects), in MiB"))
1530 Если (bIsSimplifiedMode)
1532   Вызывает Column.SetFlags(ETableColumnFlags::ShouldBeVisible | ETableColumnFlags::CanBeHidden | ETableColumnFlags::CanBeFiltered | ETableColumnFlags::IsDynamic)
1537 Иначе
1539   Вызывает Column.SetFlags(ETableColumnFlags::CanBeHidden | ETableColumnFlags::CanBeFiltered | ETableColumnFlags::IsDynamic)
1544 Вызывает Column.SetHorizontalAlignment(HAlign_Right)
1545 Вызывает Column.SetInitialWidth(100.0f)
1547 Вызывает Column.SetDataType(ETableCellDataType::Int64)
1549 Операция — class FValueGetter : public FAggregatedValueGetter { public: virtual const TOptional<FTableCellValue> GetNodeValue(const FBaseTreeNode& Node) const override { if (Node.Is<FObjectNode>()) { const FObjectNode& ObjectNode = Node.As<FObjectNode>(); return FTableCellValue(static_cast<int64>(ObjectNode.GetTotalEstimatedMemorySize())); } return TOptional<FTableCellValue>(); } }
1562 Объявляет — TSharedRef<ITableCellValueGetter> Getter = MakeShared<FValueGetter>();
1563 Вызывает Column.SetValueGetter(Getter)
1565 Операция — class FEstimatedSizeFormatter : public FTableCellValueFormatter { public: virtual FText FormatValue(const TOptional<FTableCellValue>& InValue) const override { if (InValue.IsSet()) { const int64 Size = InValue.GetValue().Int64; if (Size > 0) { int64 SizeMB = Size / (1024 * 1024); if (SizeMB == 0) { return LOCTEXT("LessThan1MB", "< 1 MiB"); } return FText::Format(LOCTEXT("EstimatedSizeFmt", "{0} MiB"), FText::AsNumber(SizeMB)); } } return FText::GetEmpty(); } virtual FText FormatValueForTooltip(const TOptional<FTableCellValue>& InValue) const override { if (InValue.IsSet()) { const int64 Size = InValue.GetValue().Int64; if (Size == 0) { return FText::GetEmpty(); // LOCTEXT("ZeroMB", "0"); } FNumberFormattingOptions Options; Options.MaximumFractionalDigits = 2; return FText::Format(LOCTEXT("EstimatedSizeTooltipFmt", "{0} ({1} bytes)"), FText::AsMemory(Size, &Options), FText::AsNumber(Size)); } return FText::GetEmpty(); } }
1604 Объявляет — TSharedRef<ITableCellValueFormatter> Formatter = MakeShared<FEstimatedSizeFormatter>();
1605 Вызывает Column.SetValueFormatter(Formatter)
1607 Объявляет — TSharedRef<FSorterByInt64Value> Sorter = MakeShared<FSorterByInt64Value>(ColumnRef);
1608 Вызывает Sorter->SetShouldSortGroupsFirst(false)
1609 Вызывает Column.SetValueSorter(Sorter)
1610 Вызывает Column.SetInitialSortMode(EColumnSortMode::Descending)
1612 Вызывает Column.SetAggregation(ETableColumnAggregation::Sum)
1614 Вызывает AddColumn(ColumnRef)
1619 Объявляет — TSharedRef<FTableColumn> ColumnRef = MakeShared<FTableColumn>(FObjectTableColumns::TotalImpactColumnId);
1620 Объявляет — FTableColumn& Column = *ColumnRef;
1622 Вызывает Column.SetIndex(ColumnIndex++)
1624 Вызывает Column.SetShortName(LOCTEXT("TotalImpactColumnName", "Total Impact"))
1625 Вызывает Column.SetTitleName(LOCTEXT("TotalImpactColumnTitle", "Total Impact (%)"))
1626 Вызывает Column.SetDescription(LOCTEXT("TotalImpactColumnDesc", "The impact (percentage) of total estimated memory size"))
1628 Если (bIsSimplifiedMode)
1630   Вызывает Column.SetFlags(ETableColumnFlags::ShouldBeVisible | ETableColumnFlags::CanBeHidden | ETableColumnFlags::CanBeFiltered | ETableColumnFlags::IsDynamic)
1635 Иначе
1637   Вызывает Column.SetFlags(ETableColumnFlags::CanBeHidden | ETableColumnFlags::CanBeFiltered | ETableColumnFlags::IsDynamic)
1642 Вызывает Column.SetHorizontalAlignment(HAlign_Right)
1643 Вызывает Column.SetInitialWidth(60.0f)
1645 Вызывает Column.SetDataType(ETableCellDataType::Double)
1647 Операция — class FValueGetter : public FTableCellValueGetter { public: virtual const TOptional<FTableCellValue> GetValue(const FTableColumn& Column, const FBaseTreeNode& Node) const override { TOptional<double> Impact = FObjectNode::GetTotalEstimatedMemoryImpact(Node); if (Impact.IsSet()) { return FTableCellValue(static_cast<double>(Impact.GetValue())); } return TOptional<FTableCellValue>(); } }
1660 Объявляет — TSharedRef<ITableCellValueGetter> Getter = MakeShared<FValueGetter>();
1661 Вызывает Column.SetValueGetter(Getter)
1663 Операция — class FImpactFormatter : public FTableCellValueFormatter { public: virtual FText FormatValue(const TOptional<FTableCellValue>& InValue) const override { if (InValue.IsSet()) { const double Ratio = InValue.GetValue().Double; int64 Percent = FMath::RoundToInt(Ratio * 100.0); return FText::Format(LOCTEXT("ImpactFmt", "{0}%"), FText::AsNumber(Percent)); } return FText::GetEmpty(); } virtual FText FormatValueForTooltip(const TOptional<FTableCellValue>& InValue) const override { if (InValue.IsSet()) { const double Ratio = InValue.GetValue().Double; FNumberFormattingOptions Options; Options.MaximumFractionalDigits = 2; return FText::Format(LOCTEXT("ImpactTooltipFmt", "{0}"), FText::AsPercent(Ratio, &Options)); } return FText::GetEmpty(); } }
1688 Объявляет — TSharedRef<ITableCellValueFormatter> Formatter = MakeShared<FImpactFormatter>();
1689 Вызывает Column.SetValueFormatter(Formatter)
1691 Объявляет — TSharedRef<FSorterByDoubleValue> Sorter = MakeShared<FSorterByDoubleValue>(ColumnRef);
1692 Вызывает Sorter->SetShouldSortGroupsFirst(false)
1693 Вызывает Column.SetValueSorter(Sorter)
1694 Вызывает Column.SetInitialSortMode(EColumnSortMode::Descending)
1696 Вызывает Column.SetAggregation(ETableColumnAggregation::None)
1698 Вызывает AddColumn(ColumnRef)
1703 Если (bCanShowReferencingActors)
1705   Объявляет — TSharedRef<FTableColumn> ColumnRef = MakeShared<FTableColumn>(FObjectTableColumns::ReferencesColumnId);
1706   Объявляет — FTableColumn& Column = *ColumnRef;
1708   Вызывает Column.SetIndex(ColumnIndex++)
1710   Вызывает Column.SetShortName(LOCTEXT("ReferencesColumnName", "References"))
1711   Вызывает Column.SetTitleName(LOCTEXT("ReferencesColumnTitle", "References"))
1712   Вызывает Column.SetDescription(LOCTEXT("ReferencesColumnDesc", "The number of asset references"))
1714   Если (bIsSimplifiedMode)
1716     Вызывает Column.SetFlags(ETableColumnFlags::ShouldBeVisible | ETableColumnFlags::CanBeHidden | ETableColumnFlags::CanBeFiltered)
1720   Иначе
1722     Вызывает Column.SetFlags(ETableColumnFlags::CanBeHidden | ETableColumnFlags::CanBeFiltered)
1726   Вызывает Column.SetHorizontalAlignment(HAlign_Right)
1727   Вызывает Column.SetInitialWidth(60.0f)
1729   Вызывает Column.SetDataType(ETableCellDataType::Int64)
1731   Операция — class FValueGetter : public FAggregatedValueGetter { public: virtual const TOptional<FTableCellValue> GetNodeValue(const FBaseTreeNode& Node) const override { if (Node.Is<FObjectNode>()) { const FObjectNode& ObjectNode = Node.As<FObjectNode>(); const uint32 NumReferences = ObjectNode.GetNumReferences(); return FTableCellValue(static_cast<int64>(NumReferences)); } return TOptional<FTableCellValue>(); } }
1745   Объявляет — TSharedRef<ITableCellValueGetter> Getter = MakeShared<FValueGetter>();
1746   Вызывает Column.SetValueGetter(Getter)
1748   Объявляет — TSharedRef<ITableCellValueFormatter> Formatter = MakeShared<FInt64ValueFormatterAsNumber>();
1749   Вызывает Column.SetValueFormatter(Formatter)
1751   Объявляет — TSharedRef<FSorterByInt64Value> Sorter = MakeShared<FSorterByInt64Value>(ColumnRef);
1752   Вызывает Sorter->SetShouldSortGroupsFirst(false)
1753   Вызывает Column.SetValueSorter(Sorter)
1754   Вызывает Column.SetInitialSortMode(EColumnSortMode::Descending)
1756   Вызывает Column.SetAggregation(ETableColumnAggregation::None)
1758   Вызывает AddColumn(ColumnRef)
```

<a id="sym-976814"></a>

## UE::Insights::ObjectProfiler::FObjectTable::AddDefaultColumns::FAggregatedValueGetter::GetNodeValue

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/ViewModels/ObjectTable.cpp, строка 89 · function

```
const TOptional<FTableCellValue> UE::Insights::ObjectProfiler::FObjectTable::AddDefaultColumns::FAggregatedValueGetter::GetNodeValue(const FBaseTreeNode & Node) const
```

AST · строки 89–92

```
91 Возвращает TOptional<FTableCellValue>()
```

<a id="sym-976815"></a>

## UE::Insights::ObjectProfiler::FObjectTable::AddDefaultColumns::FAggregatedValueGetter::GetValue

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/ViewModels/ObjectTable.cpp, строка 94 · function

```
const TOptional<FTableCellValue> UE::Insights::ObjectProfiler::FObjectTable::AddDefaultColumns::FAggregatedValueGetter::GetValue(const FTableColumn & Column,const FBaseTreeNode & Node) const
```

AST · строки 94–109

```
96 Если (Node.Is<FObjectNode>())
98   Возвращает GetNodeValue(Node)
100 Если (Node.IsGroup() && Node.Is<FTableTreeNode>())
102   Объявляет — const FTableTreeNode& TableTreeNode = Node.As<FTableTreeNode>();
103   Если (TableTreeNode.HasAggregatedValue(Column.GetId()))
105     Возвращает TableTreeNode.GetAggregatedValue(Column.GetId())
108 Возвращает GetNodeValue(Node)
```

<a id="sym-976816"></a>

## UE::Insights::ObjectProfiler::FObjectTable::AddDefaultColumns::FValueGetter::GetNodeValue

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/ViewModels/ObjectTable.cpp, строка 154 · function

```
const TOptional<FTableCellValue> UE::Insights::ObjectProfiler::FObjectTable::AddDefaultColumns::FValueGetter::GetNodeValue(const FBaseTreeNode & Node) const
```

AST · строки 154–169

```
156 Если (Node.IsGroup() && Node.Is<FTableTreeNode>())
158   Объявляет — const FTableTreeNode& TableTreeNode = Node.As<FTableTreeNode>();
159   Если (TableTreeNode.HasAggregatedValue(FObjectTableColumns::ObjectCountColumnId))
161     Возвращает TableTreeNode.GetAggregatedValue(FObjectTableColumns::ObjectCountColumnId)
164 Если (Node.Is<FObjectNode>())
166   Возвращает FTableCellValue(static_cast<int64>(1))
168 Возвращает TOptional<FTableCellValue>()
```

<a id="sym-976817"></a>

## UE::Insights::ObjectProfiler::FObjectTable::AddDefaultColumns::FValueGetter::GetNodeValue

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/ViewModels/ObjectTable.cpp, строка 210 · function

```
const TOptional<FTableCellValue> UE::Insights::ObjectProfiler::FObjectTable::AddDefaultColumns::FValueGetter::GetNodeValue(const FBaseTreeNode & Node) const
```

AST · строки 210–218

```
212 Если (Node.Is<FObjectNode>())
214   Объявляет — const FObjectNode& ObjectNode = Node.As<FObjectNode>();
215   Возвращает FTableCellValue(ObjectNode.GetObjectName())
217 Возвращает TOptional<FTableCellValue>()
```

<a id="sym-976818"></a>

## UE::Insights::ObjectProfiler::FObjectTable::AddDefaultColumns::FValueGetter::GetNodeValue

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/ViewModels/ObjectTable.cpp, строка 263 · function

```
const TOptional<FTableCellValue> UE::Insights::ObjectProfiler::FObjectTable::AddDefaultColumns::FValueGetter::GetNodeValue(const FBaseTreeNode & Node) const
```

AST · строки 263–275

```
265 Если (Node.Is<FObjectNode>())
267   Объявляет — const FObjectNode& ObjectNode = Node.As<FObjectNode>();
268   Объявляет — const uint32 Id = ObjectNode.GetObjectId();
269   Если (Id != uint32(-1))
271     Возвращает FTableCellValue(int64(Id))
274 Возвращает TOptional<FTableCellValue>()
```

<a id="sym-976819"></a>

## UE::Insights::ObjectProfiler::FObjectTable::AddDefaultColumns::FValueGetter::GetNodeValue

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/ViewModels/ObjectTable.cpp, строка 320 · function

```
const TOptional<FTableCellValue> UE::Insights::ObjectProfiler::FObjectTable::AddDefaultColumns::FValueGetter::GetNodeValue(const FBaseTreeNode & Node) const
```

AST · строки 320–332

```
322 Если (Node.Is<FObjectNode>())
324   Объявляет — const FObjectNode& ObjectNode = Node.As<FObjectNode>();
325   Объявляет — TSharedPtr<FObjectNode> ClassNode = ObjectNode.GetClass();
326   Если (ClassNode.IsValid())
328     Возвращает FTableCellValue(ClassNode->GetObjectName())
331 Возвращает TOptional<FTableCellValue>()
```

<a id="sym-976820"></a>

## UE::Insights::ObjectProfiler::FObjectTable::AddDefaultColumns::FValueGetter::GetNodeValue

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/ViewModels/ObjectTable.cpp, строка 372 · function

```
const TOptional<FTableCellValue> UE::Insights::ObjectProfiler::FObjectTable::AddDefaultColumns::FValueGetter::GetNodeValue(const FBaseTreeNode & Node) const
```

AST · строки 372–384

```
374 Если (Node.Is<FObjectNode>())
376   Объявляет — const FObjectNode& ObjectNode = Node.As<FObjectNode>();
377   Объявляет — const uint32 Id = ObjectNode.GetClassId();
378   Если (Id != uint32(-1))
380     Возвращает FTableCellValue(int64(Id))
383 Возвращает TOptional<FTableCellValue>()
```

<a id="sym-976821"></a>

## UE::Insights::ObjectProfiler::FObjectTable::AddDefaultColumns::FValueGetter::GetNodeValue

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/ViewModels/ObjectTable.cpp, строка 429 · function

```
const TOptional<FTableCellValue> UE::Insights::ObjectProfiler::FObjectTable::AddDefaultColumns::FValueGetter::GetNodeValue(const FBaseTreeNode & Node) const
```

AST · строки 429–441

```
431 Если (Node.Is<FObjectNode>())
433   Объявляет — const FObjectNode& ObjectNode = Node.As<FObjectNode>();
434   Объявляет — TSharedPtr<FObjectNode> OuterNode = ObjectNode.GetOuter();
435   Если (OuterNode.IsValid())
437     Возвращает FTableCellValue(OuterNode->GetObjectName())
440 Возвращает TOptional<FTableCellValue>()
```

<a id="sym-976822"></a>

## UE::Insights::ObjectProfiler::FObjectTable::AddDefaultColumns::FValueGetter::GetNodeValue

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/ViewModels/ObjectTable.cpp, строка 481 · function

```
const TOptional<FTableCellValue> UE::Insights::ObjectProfiler::FObjectTable::AddDefaultColumns::FValueGetter::GetNodeValue(const FBaseTreeNode & Node) const
```

AST · строки 481–493

```
483 Если (Node.Is<FObjectNode>())
485   Объявляет — const FObjectNode& ObjectNode = Node.As<FObjectNode>();
486   Объявляет — const uint32 Id = ObjectNode.GetOuterId();
487   Если (Id != uint32(-1))
489     Возвращает FTableCellValue(int64(Id))
492 Возвращает TOptional<FTableCellValue>()
```

<a id="sym-976823"></a>

## UE::Insights::ObjectProfiler::FObjectTable::AddDefaultColumns::FValueGetter::GetNodeValue

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/ViewModels/ObjectTable.cpp, строка 538 · function

```
const TOptional<FTableCellValue> UE::Insights::ObjectProfiler::FObjectTable::AddDefaultColumns::FValueGetter::GetNodeValue(const FBaseTreeNode & Node) const
```

AST · строки 538–550

```
540 Если (Node.Is<FObjectNode>())
542   Объявляет — const FObjectNode& ObjectNode = Node.As<FObjectNode>();
543   Объявляет — TSharedPtr<FObjectNode> PackageNode = ObjectNode.GetPackage();
544   Если (PackageNode.IsValid())
546     Возвращает FTableCellValue(PackageNode->GetObjectName())
549 Возвращает TOptional<FTableCellValue>()
```

<a id="sym-976824"></a>

## UE::Insights::ObjectProfiler::FObjectTable::AddDefaultColumns::FValueGetter::GetNodeValue

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/ViewModels/ObjectTable.cpp, строка 590 · function

```
const TOptional<FTableCellValue> UE::Insights::ObjectProfiler::FObjectTable::AddDefaultColumns::FValueGetter::GetNodeValue(const FBaseTreeNode & Node) const
```

AST · строки 590–602

```
592 Если (Node.Is<FObjectNode>())
594   Объявляет — const FObjectNode& ObjectNode = Node.As<FObjectNode>();
595   Объявляет — TSharedPtr<FObjectNode> Package = ObjectNode.GetPackage();
596   Если (Package.IsValid() && Package->GetObjectId() != uint32(-1))
598     Возвращает FTableCellValue(int64(Package->GetObjectId()))
601 Возвращает TOptional<FTableCellValue>()
```

<a id="sym-976825"></a>

## UE::Insights::ObjectProfiler::FObjectTable::AddDefaultColumns::FValueGetter::GetNodeValue

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/ViewModels/ObjectTable.cpp, строка 646 · function

```
const TOptional<FTableCellValue> UE::Insights::ObjectProfiler::FObjectTable::AddDefaultColumns::FValueGetter::GetNodeValue(const FBaseTreeNode & Node) const
```

AST · строки 646–655

```
648 Если (Node.Is<FPackageObjectNode>())
650   Объявляет — const FPackageObjectNode& PackageNode = Node.As<FPackageObjectNode>();
651   Объявляет — const uint64 PackageUniqueId = PackageNode.GetPackageId();
652   Возвращает FTableCellValue(int64(PackageUniqueId))
654 Возвращает TOptional<FTableCellValue>()
```

<a id="sym-976826"></a>

## UE::Insights::ObjectProfiler::FObjectTable::AddDefaultColumns::FValueFormatter::FormatValue

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/ViewModels/ObjectTable.cpp, строка 663 · function

```
FText UE::Insights::ObjectProfiler::FObjectTable::AddDefaultColumns::FValueFormatter::FormatValue(const TOptional<FTableCellValue> & InValue) const
```

AST · строки 663–668

```
665 Возвращает InValue.IsSet() ? FText::FromString(FString::Printf(TEXT("0x%llX"), static_cast<uint64>(InValue.GetValue().Int64))) : FText::GetEmpty()
```

<a id="sym-976827"></a>

## UE::Insights::ObjectProfiler::FObjectTable::AddDefaultColumns::FValueGetter::GetNodeValue

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/ViewModels/ObjectTable.cpp, строка 709 · function

```
const TOptional<FTableCellValue> UE::Insights::ObjectProfiler::FObjectTable::AddDefaultColumns::FValueGetter::GetNodeValue(const FBaseTreeNode & Node) const
```

AST · строки 709–720

```
711 Если (Node.Is<FPackageObjectNode>())
713   Объявляет — const FPackageObjectNode& PackageNode = Node.As<FPackageObjectNode>();
714   Если (PackageNode.GetPath())
716     Возвращает FTableCellValue(PackageNode.GetPath())
719 Возвращает TOptional<FTableCellValue>()
```

<a id="sym-976828"></a>

## UE::Insights::ObjectProfiler::FObjectTable::AddDefaultColumns::FValueGetter::GetNodeValue

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/ViewModels/ObjectTable.cpp, строка 759 · function

```
const TOptional<FTableCellValue> UE::Insights::ObjectProfiler::FObjectTable::AddDefaultColumns::FValueGetter::GetNodeValue(const FBaseTreeNode & Node) const
```

AST · строки 759–774

```
761 Если (Node.Is<FPackageObjectNode>())
763   Объявляет — const FPackageObjectNode& PackageNode = Node.As<FPackageObjectNode>();
764   Если (PackageNode.IsIdentityMasked())
766     Возвращает FTableCellValue(TEXT(""))
768   Если (PackageNode.GetSourcePackageName())
770     Возвращает FTableCellValue(PackageNode.GetSourcePackageName())
773 Возвращает TOptional<FTableCellValue>()
```

<a id="sym-976829"></a>

## UE::Insights::ObjectProfiler::FObjectTable::AddDefaultColumns::FValueGetter::GetNodeValue

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/ViewModels/ObjectTable.cpp, строка 815 · function

```
const TOptional<FTableCellValue> UE::Insights::ObjectProfiler::FObjectTable::AddDefaultColumns::FValueGetter::GetNodeValue(const FBaseTreeNode & Node) const
```

AST · строки 815–824

```
817 Если (Node.Is<FObjectNode>())
819   Объявляет — const FObjectNode& ObjectNode = Node.As<FObjectNode>();
820   Объявляет — FString FlagsStr = LexToString(EObjectFlags(ObjectNode.GetObjectFlags()));
821   Возвращает FTableCellValue(FText::FromString(FlagsStr))
823 Возвращает TOptional<FTableCellValue>()
```

<a id="sym-976830"></a>

## UE::Insights::ObjectProfiler::FObjectTable::AddDefaultColumns::FValueGetter::GetValueId

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/ViewModels/ObjectTable.cpp, строка 825 · function

```
uint64 UE::Insights::ObjectProfiler::FObjectTable::AddDefaultColumns::FValueGetter::GetValueId(const FTableColumn & Column,const FBaseTreeNode & Node) const
```

AST · строки 825–833

```
827 Если (Node.Is<FObjectNode>())
829   Объявляет — const FObjectNode& ObjectNode = Node.As<FObjectNode>();
830   Возвращает uint64(ObjectNode.GetObjectFlags())
832 Возвращает 0
```

<a id="sym-976831"></a>

## UE::Insights::ObjectProfiler::FObjectTable::AddDefaultColumns::FValueGetter::GetNodeValue

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/ViewModels/ObjectTable.cpp, строка 877 · function

```
const TOptional<FTableCellValue> UE::Insights::ObjectProfiler::FObjectTable::AddDefaultColumns::FValueGetter::GetNodeValue(const FBaseTreeNode & Node) const
```

AST · строки 877–885

```
879 Если (Node.Is<FObjectNode>())
881   Объявляет — const FObjectNode& ObjectNode = Node.As<FObjectNode>();
882   Возвращает FTableCellValue(*ObjectNode.GetObjectPath())
884 Возвращает TOptional<FTableCellValue>()
```

<a id="sym-976832"></a>

## UE::Insights::ObjectProfiler::FObjectTable::AddDefaultColumns::FValueGetter::GetNodeValue

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/ViewModels/ObjectTable.cpp, строка 925 · function

```
const TOptional<FTableCellValue> UE::Insights::ObjectProfiler::FObjectTable::AddDefaultColumns::FValueGetter::GetNodeValue(const FBaseTreeNode & Node) const
```

AST · строки 925–933

```
927 Если (Node.Is<FObjectNode>())
929   Объявляет — const FObjectNode& ObjectNode = Node.As<FObjectNode>();
930   Возвращает FTableCellValue(ObjectNode.GetVersePath())
932 Возвращает TOptional<FTableCellValue>()
```

<a id="sym-976833"></a>

## UE::Insights::ObjectProfiler::FObjectTable::AddDefaultColumns::FValueGetter::GetNodeValue

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/ViewModels/ObjectTable.cpp, строка 973 · function

```
const TOptional<FTableCellValue> UE::Insights::ObjectProfiler::FObjectTable::AddDefaultColumns::FValueGetter::GetNodeValue(const FBaseTreeNode & Node) const
```

AST · строки 973–985

```
975 Если (Node.Is<FStructObjectNode>())
977   Объявляет — const FStructObjectNode& StructNode = Node.As<FStructObjectNode>();
978   Объявляет — const uint32 Id = StructNode.GetSuperId();
979   Если (Id != uint32(-1))
981     Возвращает FTableCellValue(int64(Id))
984 Возвращает TOptional<FTableCellValue>()
```

<a id="sym-976834"></a>

## UE::Insights::ObjectProfiler::FObjectTable::AddDefaultColumns::FValueGetter::GetNodeValue

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/ViewModels/ObjectTable.cpp, строка 1029 · function

```
const TOptional<FTableCellValue> UE::Insights::ObjectProfiler::FObjectTable::AddDefaultColumns::FValueGetter::GetNodeValue(const FBaseTreeNode & Node) const
```

AST · строки 1029–1041

```
1031 Если (Node.Is<FStructObjectNode>())
1033   Объявляет — const FStructObjectNode& StructNode = Node.As<FStructObjectNode>();
1034   Объявляет — const uint32 Id = StructNode.GetInheritanceSuperId();
1035   Если (Id != uint32(-1))
1037     Возвращает FTableCellValue(int64(Id))
1040 Возвращает TOptional<FTableCellValue>()
```

<a id="sym-976835"></a>

## UE::Insights::ObjectProfiler::FObjectTable::AddDefaultColumns::FValueGetter::GetNodeValue

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/ViewModels/ObjectTable.cpp, строка 1086 · function

```
const TOptional<FTableCellValue> UE::Insights::ObjectProfiler::FObjectTable::AddDefaultColumns::FValueGetter::GetNodeValue(const FBaseTreeNode & Node) const
```

AST · строки 1086–1094

```
1088 Если (Node.Is<FStructObjectNode>())
1090   Объявляет — const FStructObjectNode& StructNode = Node.As<FStructObjectNode>();
1091   Возвращает FTableCellValue(int64(StructNode.GetStructureSize()))
1093 Возвращает TOptional<FTableCellValue>()
```

<a id="sym-976836"></a>

## UE::Insights::ObjectProfiler::FObjectTable::AddDefaultColumns::FValueGetter::GetNodeValue

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/ViewModels/ObjectTable.cpp, строка 1146 · function

```
const TOptional<FTableCellValue> UE::Insights::ObjectProfiler::FObjectTable::AddDefaultColumns::FValueGetter::GetNodeValue(const FBaseTreeNode & Node) const
```

AST · строки 1146–1154

```
1148 Если (Node.Is<FObjectNode>())
1150   Объявляет — const FObjectNode& ObjectNode = Node.As<FObjectNode>();
1151   Возвращает FTableCellValue(int64(ObjectNode.GetSystemMemorySize()))
1153 Возвращает TOptional<FTableCellValue>()
```

<a id="sym-976837"></a>

## UE::Insights::ObjectProfiler::FObjectTable::AddDefaultColumns::FValueGetter::GetNodeValue

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/ViewModels/ObjectTable.cpp, строка 1206 · function

```
const TOptional<FTableCellValue> UE::Insights::ObjectProfiler::FObjectTable::AddDefaultColumns::FValueGetter::GetNodeValue(const FBaseTreeNode & Node) const
```

AST · строки 1206–1214

```
1208 Если (Node.Is<FObjectNode>())
1210   Объявляет — const FObjectNode& ObjectNode = Node.As<FObjectNode>();
1211   Возвращает FTableCellValue(int64(ObjectNode.GetVideoMemorySize()))
1213 Возвращает TOptional<FTableCellValue>()
```

<a id="sym-976838"></a>

## UE::Insights::ObjectProfiler::FObjectTable::AddDefaultColumns::FValueGetter::GetNodeValue

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/ViewModels/ObjectTable.cpp, строка 1268 · function

```
const TOptional<FTableCellValue> UE::Insights::ObjectProfiler::FObjectTable::AddDefaultColumns::FValueGetter::GetNodeValue(const FBaseTreeNode & Node) const
```

AST · строки 1268–1276

```
1270 Если (Node.Is<FObjectNode>())
1272   Объявляет — const FObjectNode& ObjectNode = Node.As<FObjectNode>();
1273   Возвращает FTableCellValue(static_cast<int64>(ObjectNode.GetEstimatedMemorySize()))
1275 Возвращает TOptional<FTableCellValue>()
```

<a id="sym-976839"></a>

## UE::Insights::ObjectProfiler::FObjectTable::AddDefaultColumns::FEstimatedSizeFormatter::FormatValue

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/ViewModels/ObjectTable.cpp, строка 1284 · function

```
FText UE::Insights::ObjectProfiler::FObjectTable::AddDefaultColumns::FEstimatedSizeFormatter::FormatValue(const TOptional<FTableCellValue> & InValue) const
```

AST · строки 1284–1300

```
1286 Если (InValue.IsSet())
1288   Объявляет — const int64 Size = InValue.GetValue().Int64;
1289   Если (Size > 0)
1291     Объявляет — int64 SizeMB = Size / (1024 * 1024);
1292     Если (SizeMB == 0)
1294       Возвращает LOCTEXT("LessThan1MB", "< 1 MiB")
1296     Возвращает FText::Format(LOCTEXT("EstimatedSizeFmt", "{0} MiB"), FText::AsNumber(SizeMB))
1299 Возвращает FText::GetEmpty()
```

<a id="sym-976840"></a>

## UE::Insights::ObjectProfiler::FObjectTable::AddDefaultColumns::FEstimatedSizeFormatter::FormatValueForTooltip

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/ViewModels/ObjectTable.cpp, строка 1301 · function

```
FText UE::Insights::ObjectProfiler::FObjectTable::AddDefaultColumns::FEstimatedSizeFormatter::FormatValueForTooltip(const TOptional<FTableCellValue> & InValue) const
```

AST · строки 1301–1317

```
1303 Если (InValue.IsSet())
1305   Объявляет — const int64 Size = InValue.GetValue().Int64;
1306   Если (Size == 0)
1308     Возвращает FText::GetEmpty()
1310   Объявляет — FNumberFormattingOptions Options;
1311   Записывает в Options.MaximumFractionalDigits значение 2
1312   Возвращает FText::Format(LOCTEXT("EstimatedSizeTooltipFmt", "{0} ({1} bytes)"), FText::AsMemory(Size, &Options), FText::AsNumber(Size))
1316 Возвращает FText::GetEmpty()
```

<a id="sym-976841"></a>

## UE::Insights::ObjectProfiler::FObjectTable::AddDefaultColumns::FValueGetter::GetValue

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/ViewModels/ObjectTable.cpp, строка 1366 · function

```
const TOptional<FTableCellValue> UE::Insights::ObjectProfiler::FObjectTable::AddDefaultColumns::FValueGetter::GetValue(const FTableColumn & Column,const FBaseTreeNode & Node) const
```

AST · строки 1366–1374

```
1368 Объявляет — TOptional<double> Impact = FObjectNode::GetEstimatedMemoryImpact(Node);
1369 Если (Impact.IsSet())
1371   Возвращает FTableCellValue(static_cast<double>(Impact.GetValue()))
1373 Возвращает TOptional<FTableCellValue>()
```

<a id="sym-976842"></a>

## UE::Insights::ObjectProfiler::FObjectTable::AddDefaultColumns::FImpactFormatter::FormatValue

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/ViewModels/ObjectTable.cpp, строка 1382 · function

```
FText UE::Insights::ObjectProfiler::FObjectTable::AddDefaultColumns::FImpactFormatter::FormatValue(const TOptional<FTableCellValue> & InValue) const
```

AST · строки 1382–1391

```
1384 Если (InValue.IsSet())
1386   Объявляет — const double Ratio = InValue.GetValue().Double;
1387   Объявляет — int64 Percent = FMath::RoundToInt(Ratio * 100.0);
1388   Возвращает FText::Format(LOCTEXT("ImpactFmt", "{0}%"), FText::AsNumber(Percent))
1390 Возвращает FText::GetEmpty()
```

<a id="sym-976843"></a>

## UE::Insights::ObjectProfiler::FObjectTable::AddDefaultColumns::FImpactFormatter::FormatValueForTooltip

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/ViewModels/ObjectTable.cpp, строка 1392 · function

```
FText UE::Insights::ObjectProfiler::FObjectTable::AddDefaultColumns::FImpactFormatter::FormatValueForTooltip(const TOptional<FTableCellValue> & InValue) const
```

AST · строки 1392–1402

```
1394 Если (InValue.IsSet())
1396   Объявляет — const double Ratio = InValue.GetValue().Double;
1397   Объявляет — FNumberFormattingOptions Options;
1398   Записывает в Options.MaximumFractionalDigits значение 2
1399   Возвращает FText::Format(LOCTEXT("ImpactTooltipFmt", "{0}"), FText::AsPercent(Ratio, &Options))
1401 Возвращает FText::GetEmpty()
```

<a id="sym-976844"></a>

## UE::Insights::ObjectProfiler::FObjectTable::AddDefaultColumns::FValueGetter::GetNodeValue

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/ViewModels/ObjectTable.cpp, строка 1439 · function

```
const TOptional<FTableCellValue> UE::Insights::ObjectProfiler::FObjectTable::AddDefaultColumns::FValueGetter::GetNodeValue(const FBaseTreeNode & Node) const
```

AST · строки 1439–1447

```
1441 Если (Node.Is<FObjectNode>())
1443   Объявляет — const FObjectNode& ObjectNode = Node.As<FObjectNode>();
1444   Возвращает FTableCellValue(int64(ObjectNode.GetTotalSystemMemorySize()))
1446 Возвращает TOptional<FTableCellValue>()
```

<a id="sym-976845"></a>

## UE::Insights::ObjectProfiler::FObjectTable::AddDefaultColumns::FValueGetter::GetNodeValue

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/ViewModels/ObjectTable.cpp, строка 1490 · function

```
const TOptional<FTableCellValue> UE::Insights::ObjectProfiler::FObjectTable::AddDefaultColumns::FValueGetter::GetNodeValue(const FBaseTreeNode & Node) const
```

AST · строки 1490–1498

```
1492 Если (Node.Is<FObjectNode>())
1494   Объявляет — const FObjectNode& ObjectNode = Node.As<FObjectNode>();
1495   Возвращает FTableCellValue(int64(ObjectNode.GetTotalVideoMemorySize()))
1497 Возвращает TOptional<FTableCellValue>()
```

<a id="sym-976846"></a>

## UE::Insights::ObjectProfiler::FObjectTable::AddDefaultColumns::FValueGetter::GetNodeValue

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/ViewModels/ObjectTable.cpp, строка 1552 · function

```
const TOptional<FTableCellValue> UE::Insights::ObjectProfiler::FObjectTable::AddDefaultColumns::FValueGetter::GetNodeValue(const FBaseTreeNode & Node) const
```

AST · строки 1552–1560

```
1554 Если (Node.Is<FObjectNode>())
1556   Объявляет — const FObjectNode& ObjectNode = Node.As<FObjectNode>();
1557   Возвращает FTableCellValue(static_cast<int64>(ObjectNode.GetTotalEstimatedMemorySize()))
1559 Возвращает TOptional<FTableCellValue>()
```

<a id="sym-976847"></a>

## UE::Insights::ObjectProfiler::FObjectTable::AddDefaultColumns::FEstimatedSizeFormatter::FormatValue

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/ViewModels/ObjectTable.cpp, строка 1568 · function

```
FText UE::Insights::ObjectProfiler::FObjectTable::AddDefaultColumns::FEstimatedSizeFormatter::FormatValue(const TOptional<FTableCellValue> & InValue) const
```

AST · строки 1568–1584

```
1570 Если (InValue.IsSet())
1572   Объявляет — const int64 Size = InValue.GetValue().Int64;
1573   Если (Size > 0)
1575     Объявляет — int64 SizeMB = Size / (1024 * 1024);
1576     Если (SizeMB == 0)
1578       Возвращает LOCTEXT("LessThan1MB", "< 1 MiB")
1580     Возвращает FText::Format(LOCTEXT("EstimatedSizeFmt", "{0} MiB"), FText::AsNumber(SizeMB))
1583 Возвращает FText::GetEmpty()
```

<a id="sym-976848"></a>

## UE::Insights::ObjectProfiler::FObjectTable::AddDefaultColumns::FEstimatedSizeFormatter::FormatValueForTooltip

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/ViewModels/ObjectTable.cpp, строка 1585 · function

```
FText UE::Insights::ObjectProfiler::FObjectTable::AddDefaultColumns::FEstimatedSizeFormatter::FormatValueForTooltip(const TOptional<FTableCellValue> & InValue) const
```

AST · строки 1585–1601

```
1587 Если (InValue.IsSet())
1589   Объявляет — const int64 Size = InValue.GetValue().Int64;
1590   Если (Size == 0)
1592     Возвращает FText::GetEmpty()
1594   Объявляет — FNumberFormattingOptions Options;
1595   Записывает в Options.MaximumFractionalDigits значение 2
1596   Возвращает FText::Format(LOCTEXT("EstimatedSizeTooltipFmt", "{0} ({1} bytes)"), FText::AsMemory(Size, &Options), FText::AsNumber(Size))
1600 Возвращает FText::GetEmpty()
```

<a id="sym-976849"></a>

## UE::Insights::ObjectProfiler::FObjectTable::AddDefaultColumns::FValueGetter::GetValue

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/ViewModels/ObjectTable.cpp, строка 1650 · function

```
const TOptional<FTableCellValue> UE::Insights::ObjectProfiler::FObjectTable::AddDefaultColumns::FValueGetter::GetValue(const FTableColumn & Column,const FBaseTreeNode & Node) const
```

AST · строки 1650–1658

```
1652 Объявляет — TOptional<double> Impact = FObjectNode::GetTotalEstimatedMemoryImpact(Node);
1653 Если (Impact.IsSet())
1655   Возвращает FTableCellValue(static_cast<double>(Impact.GetValue()))
1657 Возвращает TOptional<FTableCellValue>()
```

<a id="sym-976850"></a>

## UE::Insights::ObjectProfiler::FObjectTable::AddDefaultColumns::FImpactFormatter::FormatValue

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/ViewModels/ObjectTable.cpp, строка 1666 · function

```
FText UE::Insights::ObjectProfiler::FObjectTable::AddDefaultColumns::FImpactFormatter::FormatValue(const TOptional<FTableCellValue> & InValue) const
```

AST · строки 1666–1675

```
1668 Если (InValue.IsSet())
1670   Объявляет — const double Ratio = InValue.GetValue().Double;
1671   Объявляет — int64 Percent = FMath::RoundToInt(Ratio * 100.0);
1672   Возвращает FText::Format(LOCTEXT("ImpactFmt", "{0}%"), FText::AsNumber(Percent))
1674 Возвращает FText::GetEmpty()
```

<a id="sym-976851"></a>

## UE::Insights::ObjectProfiler::FObjectTable::AddDefaultColumns::FImpactFormatter::FormatValueForTooltip

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/ViewModels/ObjectTable.cpp, строка 1676 · function

```
FText UE::Insights::ObjectProfiler::FObjectTable::AddDefaultColumns::FImpactFormatter::FormatValueForTooltip(const TOptional<FTableCellValue> & InValue) const
```

AST · строки 1676–1686

```
1678 Если (InValue.IsSet())
1680   Объявляет — const double Ratio = InValue.GetValue().Double;
1681   Объявляет — FNumberFormattingOptions Options;
1682   Записывает в Options.MaximumFractionalDigits значение 2
1683   Возвращает FText::Format(LOCTEXT("ImpactTooltipFmt", "{0}"), FText::AsPercent(Ratio, &Options))
1685 Возвращает FText::GetEmpty()
```

<a id="sym-976852"></a>

## UE::Insights::ObjectProfiler::FObjectTable::AddDefaultColumns::FValueGetter::GetNodeValue

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/ViewModels/ObjectTable.cpp, строка 1734 · function

```
const TOptional<FTableCellValue> UE::Insights::ObjectProfiler::FObjectTable::AddDefaultColumns::FValueGetter::GetNodeValue(const FBaseTreeNode & Node) const
```

AST · строки 1734–1743

```
1736 Если (Node.Is<FObjectNode>())
1738   Объявляет — const FObjectNode& ObjectNode = Node.As<FObjectNode>();
1739   Объявляет — const uint32 NumReferences = ObjectNode.GetNumReferences();
1740   Возвращает FTableCellValue(static_cast<int64>(NumReferences))
1742 Возвращает TOptional<FTableCellValue>()
```

<a id="sym-976853"></a>

## UE::Insights::ObjectProfiler::FObjectTable::FObjectTable

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/ViewModels/ObjectTable.h, строка 60 · prototype

```
UE::Insights::ObjectProfiler::FObjectTable::FObjectTable(bool bInIsSimplifiedMode=false,bool bInCanShowReferencingActors=true)
```

[Разбор связанной реализации](symbols-0977.md#sym-976810)

<a id="sym-976854"></a>

## UE::Insights::ObjectProfiler::FObjectTable::~FObjectTable

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/ViewModels/ObjectTable.h, строка 61 · prototype

```
UE::Insights::ObjectProfiler::FObjectTable::~FObjectTable()
```

[Разбор связанной реализации](symbols-0977.md#sym-976811)

<a id="sym-976855"></a>

## UE::Insights::ObjectProfiler::FObjectTable::Reset

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/ViewModels/ObjectTable.h, строка 63 · prototype

```
void UE::Insights::ObjectProfiler::FObjectTable::Reset()
```

[Разбор связанной реализации](symbols-0977.md#sym-976812)

<a id="sym-976856"></a>

## UE::Insights::ObjectProfiler::FObjectTable::AddDefaultColumns

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/ViewModels/ObjectTable.h, строка 66 · prototype

```
void UE::Insights::ObjectProfiler::FObjectTable::AddDefaultColumns()
```

[Разбор связанной реализации](symbols-0977.md#sym-976813)

<a id="sym-976857"></a>

## UE::Insights::ObjectProfiler::FObjectTableViewPresets::CreateAssetViewPreset

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/ViewModels/ObjectTableViewPresets.cpp, строка 21 · function

```
TSharedRef<ITableTreeViewPreset> UE::Insights::ObjectProfiler::FObjectTableViewPresets::CreateAssetViewPreset(SObjectTableTreeView & TableTreeView)
```

AST · строки 21–103

```
23 Операция — class FAssetViewPreset : public ITableTreeViewPreset { public: virtual FText GetName() const override { return LOCTEXT("Assets_PresetName", "Assets"); } virtual FText GetToolTip() const override { return LOCTEXT("Assets_PresetToolTip", "Assets View\nConfigure the tree view to show memory estimations for assets."); } virtual FName GetSortColumn() const override { return FObjectTableColumns::EstimatedSizeColumnId; } virtual EColumnSortMode::Type GetSortMode() const override { return EColumnSortMode::Type::Descending; } virtual void SetCurrentGroupings(const TArray<TSharedPtr<FTreeNodeGrouping>>& InAvailableGroupings, TArray<TSharedPtr<FTreeNodeGrouping>>& InOutCurrentGroupings) const override { InOutCurrentGroupings.Reset(); check(InAvailableGroupings.Num() > 0); check(InAvailableGroupings[0]->Is<FTreeNodeGroupingFlat>()); InOutCurrentGroupings.Add(InAvailableGroupings[0]); auto GroupingByClassCategory = InAvailableGroupings.FindByPredicate( [](TSharedPtr<FTreeNodeGrouping>& Grouping) { return Grouping->Is<FObjectGroupingByClassCategory>(); }); if (GroupingByClassCategory) { InOutCurrentGroupings.Add(*GroupingByClassCategory); } auto GroupingByObjectName = InAvailableGroupings.FindByPredicate( [](TSharedPtr<FTreeNodeGrouping>& Grouping) { return Grouping->Is<FObjectGroupingByObjectName>(); }); if (GroupingByObjectName) { InOutCurrentGroupings.Add(*GroupingByObjectName); } } virtual void GetColumnConfigSet(TArray<FTableColumnConfig>& InOutConfigSet) const override { InOutConfigSet.Add({ FTable::GetHierarchyColumnId(), true, 300.0f }); InOutConfigSet.Add({ FObjectTableColumns::ObjectCountColumnId, !true, 60.0f }); InOutConfigSet.Add({ FObjectTableColumns::ObjectNameColumnId, !true, 120.0f }); InOutConfigSet.Add({ FObjectTableColumns::ObjectIdColumnId, !true, 60.0f }); InOutConfigSet.Add({ FObjectTableColumns::ClassNameColumnId, !true, 120.0f }); InOutConfigSet.Add({ FObjectTableColumns::ClassIdColumnId, !true, 60.0f }); InOutConfigSet.Add({ FObjectTableColumns::OuterNameColumnId, !true, 120.0f }); InOutConfigSet.Add({ FObjectTableColumns::OuterIdColumnId, !true, 60.0f }); InOutConfigSet.Add({ FObjectTableColumns::PackageNameColumnId, !true, 120.0f }); InOutConfigSet.Add({ FObjectTableColumns::PackageIdColumnId, !true, 60.0f }); InOutConfigSet.Add({ FObjectTableColumns::ObjectFlagsColumnId, !true, 140.0f }); InOutConfigSet.Add({ FObjectTableColumns::ObjectPathColumnId, !true, 200.0f }); InOutConfigSet.Add({ FObjectTableColumns::VersePathColumnId, !true, 200.0f }); InOutConfigSet.Add({ FObjectTableColumns::StructureSizeColumnId, !true, 100.0f }); InOutConfigSet.Add({ FObjectTableColumns::SystemMemorySizeColumnId, !true, 100.0f }); InOutConfigSet.Add({ FObjectTableColumns::VideoMemorySizeColumnId, !true, 100.0f }); InOutConfigSet.Add({ FObjectTableColumns::EstimatedSizeColumnId, true, 100.0f }); InOutConfigSet.Add({ FObjectTableColumns::ImpactColumnId, true, 60.0f }); InOutConfigSet.Add({ FObjectTableColumns::TotalSystemMemorySizeColumnId, !true, 100.0f }); InOutConfigSet.Add({ FObjectTableColumns::TotalVideoMemorySizeColumnId, !true, 100.0f }); InOutConfigSet.Add({ FObjectTableColumns::TotalEstimatedSizeColumnId, true, 100.0f }); InOutConfigSet.Add({ FObjectTableColumns::TotalImpactColumnId, true, 60.0f }); InOutConfigSet.Add({ FObjectTableColumns::ReferencesColumnId, true, 60.0f }); } virtual void OnAppliedToView(STableTreeView& TableTreeView) const override { SObjectTableTreeView& ObjectTreeView = (SObjectTableTreeView&)TableTreeView; ObjectTreeView.PostApplyAssetsViewPreset(); } }
102 Возвращает MakeShared<FAssetViewPreset>()
```

<a id="sym-976858"></a>

## UE::Insights::ObjectProfiler::FObjectTableViewPresets::CreateAssetViewPreset::FAssetViewPreset::GetName

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/ViewModels/ObjectTableViewPresets.cpp, строка 26 · function

```
FText UE::Insights::ObjectProfiler::FObjectTableViewPresets::CreateAssetViewPreset::FAssetViewPreset::GetName() const
```

Возвращает результат LOCTEXT с аргументами "Assets_PresetName", "Assets". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 26–29

```
28 Возвращает LOCTEXT("Assets_PresetName", "Assets")
```

<a id="sym-976859"></a>

## UE::Insights::ObjectProfiler::FObjectTableViewPresets::CreateAssetViewPreset::FAssetViewPreset::GetToolTip

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/ViewModels/ObjectTableViewPresets.cpp, строка 30 · function

```
FText UE::Insights::ObjectProfiler::FObjectTableViewPresets::CreateAssetViewPreset::FAssetViewPreset::GetToolTip() const
```

Возвращает результат LOCTEXT с аргументами "Assets_PresetToolTip", "Assets View\nConfigure the tree view to show memory estimations for assets.". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 30–33

```
32 Возвращает LOCTEXT("Assets_PresetToolTip", "Assets View\nConfigure the tree view to show memory estimations for assets.")
```

<a id="sym-976860"></a>

## UE::Insights::ObjectProfiler::FObjectTableViewPresets::CreateAssetViewPreset::FAssetViewPreset::GetSortColumn

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/ViewModels/ObjectTableViewPresets.cpp, строка 34 · function

```
FName UE::Insights::ObjectProfiler::FObjectTableViewPresets::CreateAssetViewPreset::FAssetViewPreset::GetSortColumn() const
```

AST · строки 34–37

```
36 Возвращает FObjectTableColumns::EstimatedSizeColumnId
```

<a id="sym-976861"></a>

## UE::Insights::ObjectProfiler::FObjectTableViewPresets::CreateAssetViewPreset::FAssetViewPreset::GetSortMode

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/ViewModels/ObjectTableViewPresets.cpp, строка 38 · function

```
EColumnSortMode::Type UE::Insights::ObjectProfiler::FObjectTableViewPresets::CreateAssetViewPreset::FAssetViewPreset::GetSortMode() const
```

AST · строки 38–41

```
40 Возвращает EColumnSortMode::Type::Descending
```

<a id="sym-976862"></a>

## UE::Insights::ObjectProfiler::FObjectTableViewPresets::CreateAssetViewPreset::FAssetViewPreset::SetCurrentGroupings

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/ViewModels/ObjectTableViewPresets.cpp, строка 42 · function

```
void UE::Insights::ObjectProfiler::FObjectTableViewPresets::CreateAssetViewPreset::FAssetViewPreset::SetCurrentGroupings(const TArray<TSharedPtr<FTreeNodeGrouping>> & InAvailableGroupings,TArray<TSharedPtr<FTreeNodeGrouping>> & InOutCurrentGroupings) const
```

AST · строки 42–69

```
44 Вызывает InOutCurrentGroupings.Reset()
46 Вызывает check(InAvailableGroupings.Num() > 0)
47 Вызывает check(InAvailableGroupings[0]->Is<FTreeNodeGroupingFlat>())
48 Вызывает InOutCurrentGroupings.Add(InAvailableGroupings[0])
50 Объявляет — auto GroupingByClassCategory = InAvailableGroupings.FindByPredicate( [](TSharedPtr<FTreeNodeGrouping>& Grouping) { return Grouping->Is<FObjectGroupingByClassCategory>(); });
55 Если (GroupingByClassCategory)
57   Вызывает InOutCurrentGroupings.Add(*GroupingByClassCategory)
60 Объявляет — auto GroupingByObjectName = InAvailableGroupings.FindByPredicate( [](TSharedPtr<FTreeNodeGrouping>& Grouping) { return Grouping->Is<FObjectGroupingByObjectName>(); });
65 Если (GroupingByObjectName)
67   Вызывает InOutCurrentGroupings.Add(*GroupingByObjectName)
```

<a id="sym-976863"></a>

## UE::Insights::ObjectProfiler::FObjectTableViewPresets::CreateAssetViewPreset::FAssetViewPreset::SetCurrentGroupings::__anone26a41cb0102

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/ViewModels/ObjectTableViewPresets.cpp, строка 52 · function

```
UE::Insights::ObjectProfiler::FObjectTableViewPresets::CreateAssetViewPreset::FAssetViewPreset::SetCurrentGroupings::__anone26a41cb0102(TSharedPtr<FTreeNodeGrouping>& Grouping)
```

Лямбда AST · строки 52–54

```
51 Захват лямбды — []
53 Возвращает Grouping->Is<FObjectGroupingByClassCategory>()
```

<a id="sym-976864"></a>

## UE::Insights::ObjectProfiler::FObjectTableViewPresets::CreateAssetViewPreset::FAssetViewPreset::SetCurrentGroupings::__anone26a41cb0202

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/ViewModels/ObjectTableViewPresets.cpp, строка 62 · function

```
UE::Insights::ObjectProfiler::FObjectTableViewPresets::CreateAssetViewPreset::FAssetViewPreset::SetCurrentGroupings::__anone26a41cb0202(TSharedPtr<FTreeNodeGrouping>& Grouping)
```

Лямбда AST · строки 62–64

```
61 Захват лямбды — []
63 Возвращает Grouping->Is<FObjectGroupingByObjectName>()
```

<a id="sym-976865"></a>

## UE::Insights::ObjectProfiler::FObjectTableViewPresets::CreateAssetViewPreset::FAssetViewPreset::GetColumnConfigSet

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/ViewModels/ObjectTableViewPresets.cpp, строка 70 · function

```
void UE::Insights::ObjectProfiler::FObjectTableViewPresets::CreateAssetViewPreset::FAssetViewPreset::GetColumnConfigSet(TArray<FTableColumnConfig> & InOutConfigSet) const
```

AST · строки 70–95

```
72 Вызывает InOutConfigSet.Add({ FTable::GetHierarchyColumnId(), true, 300.0f })
73 Вызывает InOutConfigSet.Add({ FObjectTableColumns::ObjectCountColumnId, !true, 60.0f })
74 Вызывает InOutConfigSet.Add({ FObjectTableColumns::ObjectNameColumnId, !true, 120.0f })
75 Вызывает InOutConfigSet.Add({ FObjectTableColumns::ObjectIdColumnId, !true, 60.0f })
76 Вызывает InOutConfigSet.Add({ FObjectTableColumns::ClassNameColumnId, !true, 120.0f })
77 Вызывает InOutConfigSet.Add({ FObjectTableColumns::ClassIdColumnId, !true, 60.0f })
78 Вызывает InOutConfigSet.Add({ FObjectTableColumns::OuterNameColumnId, !true, 120.0f })
79 Вызывает InOutConfigSet.Add({ FObjectTableColumns::OuterIdColumnId, !true, 60.0f })
80 Вызывает InOutConfigSet.Add({ FObjectTableColumns::PackageNameColumnId, !true, 120.0f })
81 Вызывает InOutConfigSet.Add({ FObjectTableColumns::PackageIdColumnId, !true, 60.0f })
82 Вызывает InOutConfigSet.Add({ FObjectTableColumns::ObjectFlagsColumnId, !true, 140.0f })
83 Вызывает InOutConfigSet.Add({ FObjectTableColumns::ObjectPathColumnId, !true, 200.0f })
84 Вызывает InOutConfigSet.Add({ FObjectTableColumns::VersePathColumnId, !true, 200.0f })
85 Вызывает InOutConfigSet.Add({ FObjectTableColumns::StructureSizeColumnId, !true, 100.0f })
86 Вызывает InOutConfigSet.Add({ FObjectTableColumns::SystemMemorySizeColumnId, !true, 100.0f })
87 Вызывает InOutConfigSet.Add({ FObjectTableColumns::VideoMemorySizeColumnId, !true, 100.0f })
88 Вызывает InOutConfigSet.Add({ FObjectTableColumns::EstimatedSizeColumnId, true, 100.0f })
89 Вызывает InOutConfigSet.Add({ FObjectTableColumns::ImpactColumnId, true, 60.0f })
90 Вызывает InOutConfigSet.Add({ FObjectTableColumns::TotalSystemMemorySizeColumnId, !true, 100.0f })
91 Вызывает InOutConfigSet.Add({ FObjectTableColumns::TotalVideoMemorySizeColumnId, !true, 100.0f })
92 Вызывает InOutConfigSet.Add({ FObjectTableColumns::TotalEstimatedSizeColumnId, true, 100.0f })
93 Вызывает InOutConfigSet.Add({ FObjectTableColumns::TotalImpactColumnId, true, 60.0f })
94 Вызывает InOutConfigSet.Add({ FObjectTableColumns::ReferencesColumnId, true, 60.0f })
```

<a id="sym-976866"></a>

## UE::Insights::ObjectProfiler::FObjectTableViewPresets::CreateAssetViewPreset::FAssetViewPreset::OnAppliedToView

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/ViewModels/ObjectTableViewPresets.cpp, строка 96 · function

```
void UE::Insights::ObjectProfiler::FObjectTableViewPresets::CreateAssetViewPreset::FAssetViewPreset::OnAppliedToView(STableTreeView & TableTreeView) const
```

AST · строки 96–100

```
98 Объявляет — SObjectTableTreeView& ObjectTreeView = (SObjectTableTreeView&)TableTreeView;
99 Вызывает ObjectTreeView.PostApplyAssetsViewPreset()
```

<a id="sym-976867"></a>

## UE::Insights::ObjectProfiler::FObjectTableViewPresets::CreateObjectViewPreset

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/ViewModels/ObjectTableViewPresets.cpp, строка 108 · function

```
TSharedRef<ITableTreeViewPreset> UE::Insights::ObjectProfiler::FObjectTableViewPresets::CreateObjectViewPreset(SObjectTableTreeView & TableTreeView)
```

AST · строки 108–169

```
110 Операция — class FObjectViewPreset : public ITableTreeViewPreset { public: virtual FText GetName() const override { return LOCTEXT("Objects_PresetName", "Objects"); } virtual FText GetToolTip() const override { return LOCTEXT("Objects_PresetToolTip", "Objects View\nConfigure the tree view to show the all UObject instances."); } virtual FName GetSortColumn() const override { return FObjectTableColumns::ObjectIdColumnId; } virtual EColumnSortMode::Type GetSortMode() const override { return EColumnSortMode::Type::Ascending; } virtual void SetCurrentGroupings(const TArray<TSharedPtr<FTreeNodeGrouping>>& InAvailableGroupings, TArray<TSharedPtr<FTreeNodeGrouping>>& InOutCurrentGroupings) const override { InOutCurrentGroupings.Reset(); check(InAvailableGroupings.Num() > 0); check(InAvailableGroupings[0]->Is<FTreeNodeGroupingFlat>()); InOutCurrentGroupings.Add(InAvailableGroupings[0]); } virtual void GetColumnConfigSet(TArray<FTableColumnConfig>& InOutConfigSet) const override { InOutConfigSet.Add({ FTable::GetHierarchyColumnId(), true, 400.0f }); InOutConfigSet.Add({ FObjectTableColumns::ObjectCountColumnId, true, 60.0f }); InOutConfigSet.Add({ FObjectTableColumns::ObjectNameColumnId, !true, 120.0f }); InOutConfigSet.Add({ FObjectTableColumns::ObjectIdColumnId, !true, 60.0f }); InOutConfigSet.Add({ FObjectTableColumns::ClassNameColumnId, true, 120.0f }); InOutConfigSet.Add({ FObjectTableColumns::ClassIdColumnId, !true, 60.0f }); InOutConfigSet.Add({ FObjectTableColumns::OuterNameColumnId, !true, 120.0f }); InOutConfigSet.Add({ FObjectTableColumns::OuterIdColumnId, !true, 60.0f }); InOutConfigSet.Add({ FObjectTableColumns::PackageNameColumnId, !true, 120.0f }); InOutConfigSet.Add({ FObjectTableColumns::PackageIdColumnId, !true, 60.0f }); InOutConfigSet.Add({ FObjectTableColumns::ObjectFlagsColumnId, true, 140.0f }); InOutConfigSet.Add({ FObjectTableColumns::ObjectPathColumnId, true, 200.0f }); InOutConfigSet.Add({ FObjectTableColumns::VersePathColumnId, !true, 200.0f }); InOutConfigSet.Add({ FObjectTableColumns::StructureSizeColumnId, true, 100.0f }); InOutConfigSet.Add({ FObjectTableColumns::SystemMemorySizeColumnId, true, 100.0f }); InOutConfigSet.Add({ FObjectTableColumns::VideoMemorySizeColumnId, true, 100.0f }); InOutConfigSet.Add({ FObjectTableColumns::EstimatedSizeColumnId, !true, 100.0f }); InOutConfigSet.Add({ FObjectTableColumns::ImpactColumnId, !true, 60.0f }); InOutConfigSet.Add({ FObjectTableColumns::TotalSystemMemorySizeColumnId, true, 100.0f }); InOutConfigSet.Add({ FObjectTableColumns::TotalVideoMemorySizeColumnId, true, 100.0f }); InOutConfigSet.Add({ FObjectTableColumns::TotalEstimatedSizeColumnId, !true, 100.0f }); InOutConfigSet.Add({ FObjectTableColumns::TotalImpactColumnId, !true, 60.0f }); InOutConfigSet.Add({ FObjectTableColumns::ReferencesColumnId, !true, 80.0f }); } virtual void OnAppliedToView(STableTreeView& TableTreeView) const override { //SObjectTableTreeView& ObjectTreeView = (SObjectTableTreeView&)TableTreeView; } }
168 Возвращает MakeShared<FObjectViewPreset>()
```

<a id="sym-976868"></a>

## UE::Insights::ObjectProfiler::FObjectTableViewPresets::CreateObjectViewPreset::FObjectViewPreset::GetName

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/ViewModels/ObjectTableViewPresets.cpp, строка 113 · function

```
FText UE::Insights::ObjectProfiler::FObjectTableViewPresets::CreateObjectViewPreset::FObjectViewPreset::GetName() const
```

Возвращает результат LOCTEXT с аргументами "Objects_PresetName", "Objects". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 113–116

```
115 Возвращает LOCTEXT("Objects_PresetName", "Objects")
```

<a id="sym-976869"></a>

## UE::Insights::ObjectProfiler::FObjectTableViewPresets::CreateObjectViewPreset::FObjectViewPreset::GetToolTip

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/ViewModels/ObjectTableViewPresets.cpp, строка 117 · function

```
FText UE::Insights::ObjectProfiler::FObjectTableViewPresets::CreateObjectViewPreset::FObjectViewPreset::GetToolTip() const
```

Возвращает результат LOCTEXT с аргументами "Objects_PresetToolTip", "Objects View\nConfigure the tree view to show the all UObject instances.". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 117–120

```
119 Возвращает LOCTEXT("Objects_PresetToolTip", "Objects View\nConfigure the tree view to show the all UObject instances.")
```

<a id="sym-976870"></a>

## UE::Insights::ObjectProfiler::FObjectTableViewPresets::CreateObjectViewPreset::FObjectViewPreset::GetSortColumn

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/ViewModels/ObjectTableViewPresets.cpp, строка 121 · function

```
FName UE::Insights::ObjectProfiler::FObjectTableViewPresets::CreateObjectViewPreset::FObjectViewPreset::GetSortColumn() const
```

AST · строки 121–124

```
123 Возвращает FObjectTableColumns::ObjectIdColumnId
```

<a id="sym-976871"></a>

## UE::Insights::ObjectProfiler::FObjectTableViewPresets::CreateObjectViewPreset::FObjectViewPreset::GetSortMode

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/ViewModels/ObjectTableViewPresets.cpp, строка 125 · function

```
EColumnSortMode::Type UE::Insights::ObjectProfiler::FObjectTableViewPresets::CreateObjectViewPreset::FObjectViewPreset::GetSortMode() const
```

AST · строки 125–128

```
127 Возвращает EColumnSortMode::Type::Ascending
```

<a id="sym-976872"></a>

## UE::Insights::ObjectProfiler::FObjectTableViewPresets::CreateObjectViewPreset::FObjectViewPreset::SetCurrentGroupings

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/ViewModels/ObjectTableViewPresets.cpp, строка 129 · function

```
void UE::Insights::ObjectProfiler::FObjectTableViewPresets::CreateObjectViewPreset::FObjectViewPreset::SetCurrentGroupings(const TArray<TSharedPtr<FTreeNodeGrouping>> & InAvailableGroupings,TArray<TSharedPtr<FTreeNodeGrouping>> & InOutCurrentGroupings) const
```

AST · строки 129–136

```
131 Вызывает InOutCurrentGroupings.Reset()
133 Вызывает check(InAvailableGroupings.Num() > 0)
134 Вызывает check(InAvailableGroupings[0]->Is<FTreeNodeGroupingFlat>())
135 Вызывает InOutCurrentGroupings.Add(InAvailableGroupings[0])
```

<a id="sym-976873"></a>

## UE::Insights::ObjectProfiler::FObjectTableViewPresets::CreateObjectViewPreset::FObjectViewPreset::GetColumnConfigSet

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/ViewModels/ObjectTableViewPresets.cpp, строка 137 · function

```
void UE::Insights::ObjectProfiler::FObjectTableViewPresets::CreateObjectViewPreset::FObjectViewPreset::GetColumnConfigSet(TArray<FTableColumnConfig> & InOutConfigSet) const
```

AST · строки 137–162

```
139 Вызывает InOutConfigSet.Add({ FTable::GetHierarchyColumnId(), true, 400.0f })
140 Вызывает InOutConfigSet.Add({ FObjectTableColumns::ObjectCountColumnId, true, 60.0f })
141 Вызывает InOutConfigSet.Add({ FObjectTableColumns::ObjectNameColumnId, !true, 120.0f })
142 Вызывает InOutConfigSet.Add({ FObjectTableColumns::ObjectIdColumnId, !true, 60.0f })
143 Вызывает InOutConfigSet.Add({ FObjectTableColumns::ClassNameColumnId, true, 120.0f })
144 Вызывает InOutConfigSet.Add({ FObjectTableColumns::ClassIdColumnId, !true, 60.0f })
145 Вызывает InOutConfigSet.Add({ FObjectTableColumns::OuterNameColumnId, !true, 120.0f })
146 Вызывает InOutConfigSet.Add({ FObjectTableColumns::OuterIdColumnId, !true, 60.0f })
147 Вызывает InOutConfigSet.Add({ FObjectTableColumns::PackageNameColumnId, !true, 120.0f })
148 Вызывает InOutConfigSet.Add({ FObjectTableColumns::PackageIdColumnId, !true, 60.0f })
149 Вызывает InOutConfigSet.Add({ FObjectTableColumns::ObjectFlagsColumnId, true, 140.0f })
150 Вызывает InOutConfigSet.Add({ FObjectTableColumns::ObjectPathColumnId, true, 200.0f })
151 Вызывает InOutConfigSet.Add({ FObjectTableColumns::VersePathColumnId, !true, 200.0f })
152 Вызывает InOutConfigSet.Add({ FObjectTableColumns::StructureSizeColumnId, true, 100.0f })
153 Вызывает InOutConfigSet.Add({ FObjectTableColumns::SystemMemorySizeColumnId, true, 100.0f })
154 Вызывает InOutConfigSet.Add({ FObjectTableColumns::VideoMemorySizeColumnId, true, 100.0f })
155 Вызывает InOutConfigSet.Add({ FObjectTableColumns::EstimatedSizeColumnId, !true, 100.0f })
156 Вызывает InOutConfigSet.Add({ FObjectTableColumns::ImpactColumnId, !true, 60.0f })
157 Вызывает InOutConfigSet.Add({ FObjectTableColumns::TotalSystemMemorySizeColumnId, true, 100.0f })
158 Вызывает InOutConfigSet.Add({ FObjectTableColumns::TotalVideoMemorySizeColumnId, true, 100.0f })
159 Вызывает InOutConfigSet.Add({ FObjectTableColumns::TotalEstimatedSizeColumnId, !true, 100.0f })
160 Вызывает InOutConfigSet.Add({ FObjectTableColumns::TotalImpactColumnId, !true, 60.0f })
161 Вызывает InOutConfigSet.Add({ FObjectTableColumns::ReferencesColumnId, !true, 80.0f })
```

<a id="sym-976874"></a>

## UE::Insights::ObjectProfiler::FObjectTableViewPresets::CreateObjectViewPreset::FObjectViewPreset::OnAppliedToView

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/ViewModels/ObjectTableViewPresets.cpp, строка 163 · function

```
void UE::Insights::ObjectProfiler::FObjectTableViewPresets::CreateObjectViewPreset::FObjectViewPreset::OnAppliedToView(STableTreeView & TableTreeView) const
```

AST · строки 163–166

```
164 Пустое тело функции.
```

<a id="sym-976875"></a>

## UE::Insights::ObjectProfiler::FObjectTableViewPresets::CreateClassViewPreset

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/ViewModels/ObjectTableViewPresets.cpp, строка 174 · function

```
TSharedRef<ITableTreeViewPreset> UE::Insights::ObjectProfiler::FObjectTableViewPresets::CreateClassViewPreset(SObjectTableTreeView & TableTreeView)
```

AST · строки 174–255

```
176 Операция — class FClassViewPreset : public ITableTreeViewPreset { public: virtual FText GetName() const override { return LOCTEXT("Class_PresetName", "Classes"); } virtual FText GetToolTip() const override { return LOCTEXT("Class_PresetToolTip", "Classes View\nConfigure the tree view to show the all UClass instances."); } virtual FName GetSortColumn() const override { return FObjectTableColumns::ObjectCountColumnId; } virtual EColumnSortMode::Type GetSortMode() const override { return EColumnSortMode::Type::Descending; } virtual void SetCurrentGroupings(const TArray<TSharedPtr<FTreeNodeGrouping>>& InAvailableGroupings, TArray<TSharedPtr<FTreeNodeGrouping>>& InOutCurrentGroupings) const override { InOutCurrentGroupings.Reset(); check(InAvailableGroupings.Num() > 0); check(InAvailableGroupings[0]->Is<FTreeNodeGroupingFlat>()); InOutCurrentGroupings.Add(InAvailableGroupings[0]); auto GroupingByClassHierarchy = InAvailableGroupings.FindByPredicate( [](TSharedPtr<FTreeNodeGrouping>& Grouping) { return Grouping->Is<FObjectGroupingByClassHierarchy>(); }); if (GroupingByClassHierarchy) { InOutCurrentGroupings.Add(*GroupingByClassHierarchy); } auto GroupingByObjectName = InAvailableGroupings.FindByPredicate( [](TSharedPtr<FTreeNodeGrouping>& Grouping) { return Grouping->Is<FObjectGroupingByObjectName>(); }); if (GroupingByObjectName) { InOutCurrentGroupings.Add(*GroupingByObjectName); } } virtual void GetColumnConfigSet(TArray<FTableColumnConfig>& InOutConfigSet) const override { InOutConfigSet.Add({ FTable::GetHierarchyColumnId(), true, 400.0f }); InOutConfigSet.Add({ FObjectTableColumns::ObjectCountColumnId, true, 60.0f }); InOutConfigSet.Add({ FObjectTableColumns::ObjectNameColumnId, !true, 120.0f }); InOutConfigSet.Add({ FObjectTableColumns::ObjectIdColumnId, !true, 60.0f }); InOutConfigSet.Add({ FObjectTableColumns::ClassNameColumnId, !true, 120.0f }); InOutConfigSet.Add({ FObjectTableColumns::ClassIdColumnId, !true, 60.0f }); InOutConfigSet.Add({ FObjectTableColumns::OuterNameColumnId, !true, 120.0f }); InOutConfigSet.Add({ FObjectTableColumns::OuterIdColumnId, !true, 60.0f }); InOutConfigSet.Add({ FObjectTableColumns::PackageNameColumnId, !true, 120.0f }); InOutConfigSet.Add({ FObjectTableColumns::PackageIdColumnId, !true, 60.0f }); InOutConfigSet.Add({ FObjectTableColumns::ObjectFlagsColumnId, true, 140.0f }); InOutConfigSet.Add({ FObjectTableColumns::ObjectPathColumnId, true, 200.0f }); InOutConfigSet.Add({ FObjectTableColumns::VersePathColumnId, !true, 200.0f }); InOutConfigSet.Add({ FObjectTableColumns::StructureSizeColumnId, true, 100.0f }); InOutConfigSet.Add({ FObjectTableColumns::SystemMemorySizeColumnId, true, 100.0f }); InOutConfigSet.Add({ FObjectTableColumns::VideoMemorySizeColumnId, true, 100.0f }); InOutConfigSet.Add({ FObjectTableColumns::EstimatedSizeColumnId, !true, 100.0f }); InOutConfigSet.Add({ FObjectTableColumns::ImpactColumnId, !true, 60.0f }); InOutConfigSet.Add({ FObjectTableColumns::TotalSystemMemorySizeColumnId, true, 100.0f }); InOutConfigSet.Add({ FObjectTableColumns::TotalVideoMemorySizeColumnId, true, 100.0f }); InOutConfigSet.Add({ FObjectTableColumns::TotalEstimatedSizeColumnId, !true, 100.0f }); InOutConfigSet.Add({ FObjectTableColumns::TotalImpactColumnId, !true, 60.0f }); InOutConfigSet.Add({ FObjectTableColumns::ReferencesColumnId, !true, 80.0f }); } virtual void OnAppliedToView(STableTreeView& TableTreeView) const override { //SObjectTableTreeView& ObjectTreeView = (SObjectTableTreeView&)TableTreeView; } }
254 Возвращает MakeShared<FClassViewPreset>()
```

<a id="sym-976876"></a>

## UE::Insights::ObjectProfiler::FObjectTableViewPresets::CreateClassViewPreset::FClassViewPreset::GetName

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/ViewModels/ObjectTableViewPresets.cpp, строка 179 · function

```
FText UE::Insights::ObjectProfiler::FObjectTableViewPresets::CreateClassViewPreset::FClassViewPreset::GetName() const
```

Возвращает результат LOCTEXT с аргументами "Class_PresetName", "Classes". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 179–182

```
181 Возвращает LOCTEXT("Class_PresetName", "Classes")
```

<a id="sym-976877"></a>

## UE::Insights::ObjectProfiler::FObjectTableViewPresets::CreateClassViewPreset::FClassViewPreset::GetToolTip

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/ViewModels/ObjectTableViewPresets.cpp, строка 183 · function

```
FText UE::Insights::ObjectProfiler::FObjectTableViewPresets::CreateClassViewPreset::FClassViewPreset::GetToolTip() const
```

Возвращает результат LOCTEXT с аргументами "Class_PresetToolTip", "Classes View\nConfigure the tree view to show the all UClass instances.". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 183–186

```
185 Возвращает LOCTEXT("Class_PresetToolTip", "Classes View\nConfigure the tree view to show the all UClass instances.")
```

<a id="sym-976878"></a>

## UE::Insights::ObjectProfiler::FObjectTableViewPresets::CreateClassViewPreset::FClassViewPreset::GetSortColumn

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/ViewModels/ObjectTableViewPresets.cpp, строка 187 · function

```
FName UE::Insights::ObjectProfiler::FObjectTableViewPresets::CreateClassViewPreset::FClassViewPreset::GetSortColumn() const
```

AST · строки 187–190

```
189 Возвращает FObjectTableColumns::ObjectCountColumnId
```

<a id="sym-976879"></a>

## UE::Insights::ObjectProfiler::FObjectTableViewPresets::CreateClassViewPreset::FClassViewPreset::GetSortMode

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/ViewModels/ObjectTableViewPresets.cpp, строка 191 · function

```
EColumnSortMode::Type UE::Insights::ObjectProfiler::FObjectTableViewPresets::CreateClassViewPreset::FClassViewPreset::GetSortMode() const
```

AST · строки 191–194

```
193 Возвращает EColumnSortMode::Type::Descending
```

<a id="sym-976880"></a>

## UE::Insights::ObjectProfiler::FObjectTableViewPresets::CreateClassViewPreset::FClassViewPreset::SetCurrentGroupings

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/ViewModels/ObjectTableViewPresets.cpp, строка 195 · function

```
void UE::Insights::ObjectProfiler::FObjectTableViewPresets::CreateClassViewPreset::FClassViewPreset::SetCurrentGroupings(const TArray<TSharedPtr<FTreeNodeGrouping>> & InAvailableGroupings,TArray<TSharedPtr<FTreeNodeGrouping>> & InOutCurrentGroupings) const
```

AST · строки 195–222

```
197 Вызывает InOutCurrentGroupings.Reset()
199 Вызывает check(InAvailableGroupings.Num() > 0)
200 Вызывает check(InAvailableGroupings[0]->Is<FTreeNodeGroupingFlat>())
201 Вызывает InOutCurrentGroupings.Add(InAvailableGroupings[0])
203 Объявляет — auto GroupingByClassHierarchy = InAvailableGroupings.FindByPredicate( [](TSharedPtr<FTreeNodeGrouping>& Grouping) { return Grouping->Is<FObjectGroupingByClassHierarchy>(); });
208 Если (GroupingByClassHierarchy)
210   Вызывает InOutCurrentGroupings.Add(*GroupingByClassHierarchy)
213 Объявляет — auto GroupingByObjectName = InAvailableGroupings.FindByPredicate( [](TSharedPtr<FTreeNodeGrouping>& Grouping) { return Grouping->Is<FObjectGroupingByObjectName>(); });
218 Если (GroupingByObjectName)
220   Вызывает InOutCurrentGroupings.Add(*GroupingByObjectName)
```

<a id="sym-976881"></a>

## UE::Insights::ObjectProfiler::FObjectTableViewPresets::CreateClassViewPreset::FClassViewPreset::SetCurrentGroupings::__anone26a41cb0302

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/ViewModels/ObjectTableViewPresets.cpp, строка 205 · function

```
UE::Insights::ObjectProfiler::FObjectTableViewPresets::CreateClassViewPreset::FClassViewPreset::SetCurrentGroupings::__anone26a41cb0302(TSharedPtr<FTreeNodeGrouping>& Grouping)
```

Лямбда AST · строки 205–207

```
204 Захват лямбды — []
206 Возвращает Grouping->Is<FObjectGroupingByClassHierarchy>()
```

<a id="sym-976882"></a>

## UE::Insights::ObjectProfiler::FObjectTableViewPresets::CreateClassViewPreset::FClassViewPreset::SetCurrentGroupings::__anone26a41cb0402

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/ViewModels/ObjectTableViewPresets.cpp, строка 215 · function

```
UE::Insights::ObjectProfiler::FObjectTableViewPresets::CreateClassViewPreset::FClassViewPreset::SetCurrentGroupings::__anone26a41cb0402(TSharedPtr<FTreeNodeGrouping>& Grouping)
```

Лямбда AST · строки 215–217

```
214 Захват лямбды — []
216 Возвращает Grouping->Is<FObjectGroupingByObjectName>()
```

<a id="sym-976883"></a>

## UE::Insights::ObjectProfiler::FObjectTableViewPresets::CreateClassViewPreset::FClassViewPreset::GetColumnConfigSet

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/ViewModels/ObjectTableViewPresets.cpp, строка 223 · function

```
void UE::Insights::ObjectProfiler::FObjectTableViewPresets::CreateClassViewPreset::FClassViewPreset::GetColumnConfigSet(TArray<FTableColumnConfig> & InOutConfigSet) const
```

AST · строки 223–248

```
225 Вызывает InOutConfigSet.Add({ FTable::GetHierarchyColumnId(), true, 400.0f })
226 Вызывает InOutConfigSet.Add({ FObjectTableColumns::ObjectCountColumnId, true, 60.0f })
227 Вызывает InOutConfigSet.Add({ FObjectTableColumns::ObjectNameColumnId, !true, 120.0f })
228 Вызывает InOutConfigSet.Add({ FObjectTableColumns::ObjectIdColumnId, !true, 60.0f })
229 Вызывает InOutConfigSet.Add({ FObjectTableColumns::ClassNameColumnId, !true, 120.0f })
230 Вызывает InOutConfigSet.Add({ FObjectTableColumns::ClassIdColumnId, !true, 60.0f })
231 Вызывает InOutConfigSet.Add({ FObjectTableColumns::OuterNameColumnId, !true, 120.0f })
232 Вызывает InOutConfigSet.Add({ FObjectTableColumns::OuterIdColumnId, !true, 60.0f })
233 Вызывает InOutConfigSet.Add({ FObjectTableColumns::PackageNameColumnId, !true, 120.0f })
234 Вызывает InOutConfigSet.Add({ FObjectTableColumns::PackageIdColumnId, !true, 60.0f })
235 Вызывает InOutConfigSet.Add({ FObjectTableColumns::ObjectFlagsColumnId, true, 140.0f })
236 Вызывает InOutConfigSet.Add({ FObjectTableColumns::ObjectPathColumnId, true, 200.0f })
237 Вызывает InOutConfigSet.Add({ FObjectTableColumns::VersePathColumnId, !true, 200.0f })
238 Вызывает InOutConfigSet.Add({ FObjectTableColumns::StructureSizeColumnId, true, 100.0f })
239 Вызывает InOutConfigSet.Add({ FObjectTableColumns::SystemMemorySizeColumnId, true, 100.0f })
240 Вызывает InOutConfigSet.Add({ FObjectTableColumns::VideoMemorySizeColumnId, true, 100.0f })
241 Вызывает InOutConfigSet.Add({ FObjectTableColumns::EstimatedSizeColumnId, !true, 100.0f })
242 Вызывает InOutConfigSet.Add({ FObjectTableColumns::ImpactColumnId, !true, 60.0f })
243 Вызывает InOutConfigSet.Add({ FObjectTableColumns::TotalSystemMemorySizeColumnId, true, 100.0f })
244 Вызывает InOutConfigSet.Add({ FObjectTableColumns::TotalVideoMemorySizeColumnId, true, 100.0f })
245 Вызывает InOutConfigSet.Add({ FObjectTableColumns::TotalEstimatedSizeColumnId, !true, 100.0f })
246 Вызывает InOutConfigSet.Add({ FObjectTableColumns::TotalImpactColumnId, !true, 60.0f })
247 Вызывает InOutConfigSet.Add({ FObjectTableColumns::ReferencesColumnId, !true, 80.0f })
```

<a id="sym-976884"></a>

## UE::Insights::ObjectProfiler::FObjectTableViewPresets::CreateClassViewPreset::FClassViewPreset::OnAppliedToView

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/ViewModels/ObjectTableViewPresets.cpp, строка 249 · function

```
void UE::Insights::ObjectProfiler::FObjectTableViewPresets::CreateClassViewPreset::FClassViewPreset::OnAppliedToView(STableTreeView & TableTreeView) const
```

AST · строки 249–252

```
250 Пустое тело функции.
```

<a id="sym-976885"></a>

## UE::Insights::ObjectProfiler::FObjectTableViewPresets::CreateOuterViewPreset

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/ViewModels/ObjectTableViewPresets.cpp, строка 260 · function

```
TSharedRef<ITableTreeViewPreset> UE::Insights::ObjectProfiler::FObjectTableViewPresets::CreateOuterViewPreset(SObjectTableTreeView & TableTreeView)
```

AST · строки 260–331

```
262 Операция — class FOuterViewPreset : public ITableTreeViewPreset { public: virtual FText GetName() const override { return LOCTEXT("Outer_PresetName", "Object Hierarchy"); } virtual FText GetToolTip() const override { return LOCTEXT("Outer_PresetToolTip", "Object Hierarchy View\nConfigure the tree view to show the all UObject instances in a hierarchical view."); } virtual FName GetSortColumn() const override { return FObjectTableColumns::ObjectNameColumnId; } virtual EColumnSortMode::Type GetSortMode() const override { return EColumnSortMode::Type::Ascending; } virtual void SetCurrentGroupings(const TArray<TSharedPtr<FTreeNodeGrouping>>& InAvailableGroupings, TArray<TSharedPtr<FTreeNodeGrouping>>& InOutCurrentGroupings) const override { InOutCurrentGroupings.Reset(); check(InAvailableGroupings.Num() > 0); check(InAvailableGroupings[0]->Is<FTreeNodeGroupingFlat>()); InOutCurrentGroupings.Add(InAvailableGroupings[0]); auto GroupingByOuter = InAvailableGroupings.FindByPredicate( [](TSharedPtr<FTreeNodeGrouping>& Grouping) { return Grouping->Is<FObjectGroupingByOuter>(); }); if (GroupingByOuter) { InOutCurrentGroupings.Add(*GroupingByOuter); } } virtual void GetColumnConfigSet(TArray<FTableColumnConfig>& InOutConfigSet) const override { InOutConfigSet.Add({ FTable::GetHierarchyColumnId(), true, 400.0f }); InOutConfigSet.Add({ FObjectTableColumns::ObjectCountColumnId, true, 60.0f }); InOutConfigSet.Add({ FObjectTableColumns::ObjectNameColumnId, !true, 120.0f }); InOutConfigSet.Add({ FObjectTableColumns::ObjectIdColumnId, !true, 60.0f }); InOutConfigSet.Add({ FObjectTableColumns::ClassNameColumnId, true, 120.0f }); InOutConfigSet.Add({ FObjectTableColumns::ClassIdColumnId, !true, 60.0f }); InOutConfigSet.Add({ FObjectTableColumns::OuterNameColumnId, !true, 120.0f }); InOutConfigSet.Add({ FObjectTableColumns::OuterIdColumnId, !true, 60.0f }); InOutConfigSet.Add({ FObjectTableColumns::PackageNameColumnId, !true, 120.0f }); InOutConfigSet.Add({ FObjectTableColumns::PackageIdColumnId, !true, 60.0f }); InOutConfigSet.Add({ FObjectTableColumns::ObjectFlagsColumnId, true, 140.0f }); InOutConfigSet.Add({ FObjectTableColumns::ObjectPathColumnId, true, 200.0f }); InOutConfigSet.Add({ FObjectTableColumns::VersePathColumnId, !true, 200.0f }); InOutConfigSet.Add({ FObjectTableColumns::StructureSizeColumnId, true, 100.0f }); InOutConfigSet.Add({ FObjectTableColumns::SystemMemorySizeColumnId, true, 100.0f }); InOutConfigSet.Add({ FObjectTableColumns::VideoMemorySizeColumnId, true, 100.0f }); InOutConfigSet.Add({ FObjectTableColumns::EstimatedSizeColumnId, !true, 100.0f }); InOutConfigSet.Add({ FObjectTableColumns::ImpactColumnId, !true, 60.0f }); InOutConfigSet.Add({ FObjectTableColumns::TotalSystemMemorySizeColumnId, true, 100.0f }); InOutConfigSet.Add({ FObjectTableColumns::TotalVideoMemorySizeColumnId, true, 100.0f }); InOutConfigSet.Add({ FObjectTableColumns::TotalEstimatedSizeColumnId, !true, 100.0f }); InOutConfigSet.Add({ FObjectTableColumns::TotalImpactColumnId, !true, 60.0f }); InOutConfigSet.Add({ FObjectTableColumns::ReferencesColumnId, !true, 80.0f }); } virtual void OnAppliedToView(STableTreeView& TableTreeView) const override { //SObjectTableTreeView& ObjectTreeView = (SObjectTableTreeView&)TableTreeView; } }
330 Возвращает MakeShared<FOuterViewPreset>()
```

<a id="sym-976886"></a>

## UE::Insights::ObjectProfiler::FObjectTableViewPresets::CreateOuterViewPreset::FOuterViewPreset::GetName

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/ViewModels/ObjectTableViewPresets.cpp, строка 265 · function

```
FText UE::Insights::ObjectProfiler::FObjectTableViewPresets::CreateOuterViewPreset::FOuterViewPreset::GetName() const
```

Возвращает результат LOCTEXT с аргументами "Outer_PresetName", "Object Hierarchy". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 265–268

```
267 Возвращает LOCTEXT("Outer_PresetName", "Object Hierarchy")
```

<a id="sym-976887"></a>

## UE::Insights::ObjectProfiler::FObjectTableViewPresets::CreateOuterViewPreset::FOuterViewPreset::GetToolTip

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/ViewModels/ObjectTableViewPresets.cpp, строка 269 · function

```
FText UE::Insights::ObjectProfiler::FObjectTableViewPresets::CreateOuterViewPreset::FOuterViewPreset::GetToolTip() const
```

Возвращает результат LOCTEXT с аргументами "Outer_PresetToolTip", "Object Hierarchy View\nConfigure the tree view to show the all UObject instances in a hierarchical view.". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 269–272

```
271 Возвращает LOCTEXT("Outer_PresetToolTip", "Object Hierarchy View\nConfigure the tree view to show the all UObject instances in a hierarchical view.")
```

<a id="sym-976888"></a>

## UE::Insights::ObjectProfiler::FObjectTableViewPresets::CreateOuterViewPreset::FOuterViewPreset::GetSortColumn

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/ViewModels/ObjectTableViewPresets.cpp, строка 273 · function

```
FName UE::Insights::ObjectProfiler::FObjectTableViewPresets::CreateOuterViewPreset::FOuterViewPreset::GetSortColumn() const
```

AST · строки 273–276

```
275 Возвращает FObjectTableColumns::ObjectNameColumnId
```

<a id="sym-976889"></a>

## UE::Insights::ObjectProfiler::FObjectTableViewPresets::CreateOuterViewPreset::FOuterViewPreset::GetSortMode

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/ViewModels/ObjectTableViewPresets.cpp, строка 277 · function

```
EColumnSortMode::Type UE::Insights::ObjectProfiler::FObjectTableViewPresets::CreateOuterViewPreset::FOuterViewPreset::GetSortMode() const
```

AST · строки 277–280

```
279 Возвращает EColumnSortMode::Type::Ascending
```

<a id="sym-976890"></a>

## UE::Insights::ObjectProfiler::FObjectTableViewPresets::CreateOuterViewPreset::FOuterViewPreset::SetCurrentGroupings

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/ViewModels/ObjectTableViewPresets.cpp, строка 281 · function

```
void UE::Insights::ObjectProfiler::FObjectTableViewPresets::CreateOuterViewPreset::FOuterViewPreset::SetCurrentGroupings(const TArray<TSharedPtr<FTreeNodeGrouping>> & InAvailableGroupings,TArray<TSharedPtr<FTreeNodeGrouping>> & InOutCurrentGroupings) const
```

AST · строки 281–298

```
283 Вызывает InOutCurrentGroupings.Reset()
285 Вызывает check(InAvailableGroupings.Num() > 0)
286 Вызывает check(InAvailableGroupings[0]->Is<FTreeNodeGroupingFlat>())
287 Вызывает InOutCurrentGroupings.Add(InAvailableGroupings[0])
289 Объявляет — auto GroupingByOuter = InAvailableGroupings.FindByPredicate( [](TSharedPtr<FTreeNodeGrouping>& Grouping) { return Grouping->Is<FObjectGroupingByOuter>(); });
294 Если (GroupingByOuter)
296   Вызывает InOutCurrentGroupings.Add(*GroupingByOuter)
```

<a id="sym-976891"></a>

## UE::Insights::ObjectProfiler::FObjectTableViewPresets::CreateOuterViewPreset::FOuterViewPreset::SetCurrentGroupings::__anone26a41cb0502

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/ViewModels/ObjectTableViewPresets.cpp, строка 291 · function

```
UE::Insights::ObjectProfiler::FObjectTableViewPresets::CreateOuterViewPreset::FOuterViewPreset::SetCurrentGroupings::__anone26a41cb0502(TSharedPtr<FTreeNodeGrouping>& Grouping)
```

Лямбда AST · строки 291–293

```
290 Захват лямбды — []
292 Возвращает Grouping->Is<FObjectGroupingByOuter>()
```

<a id="sym-976892"></a>

## UE::Insights::ObjectProfiler::FObjectTableViewPresets::CreateOuterViewPreset::FOuterViewPreset::GetColumnConfigSet

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/ViewModels/ObjectTableViewPresets.cpp, строка 299 · function

```
void UE::Insights::ObjectProfiler::FObjectTableViewPresets::CreateOuterViewPreset::FOuterViewPreset::GetColumnConfigSet(TArray<FTableColumnConfig> & InOutConfigSet) const
```

AST · строки 299–324

```
301 Вызывает InOutConfigSet.Add({ FTable::GetHierarchyColumnId(), true, 400.0f })
302 Вызывает InOutConfigSet.Add({ FObjectTableColumns::ObjectCountColumnId, true, 60.0f })
303 Вызывает InOutConfigSet.Add({ FObjectTableColumns::ObjectNameColumnId, !true, 120.0f })
304 Вызывает InOutConfigSet.Add({ FObjectTableColumns::ObjectIdColumnId, !true, 60.0f })
305 Вызывает InOutConfigSet.Add({ FObjectTableColumns::ClassNameColumnId, true, 120.0f })
306 Вызывает InOutConfigSet.Add({ FObjectTableColumns::ClassIdColumnId, !true, 60.0f })
307 Вызывает InOutConfigSet.Add({ FObjectTableColumns::OuterNameColumnId, !true, 120.0f })
308 Вызывает InOutConfigSet.Add({ FObjectTableColumns::OuterIdColumnId, !true, 60.0f })
309 Вызывает InOutConfigSet.Add({ FObjectTableColumns::PackageNameColumnId, !true, 120.0f })
310 Вызывает InOutConfigSet.Add({ FObjectTableColumns::PackageIdColumnId, !true, 60.0f })
311 Вызывает InOutConfigSet.Add({ FObjectTableColumns::ObjectFlagsColumnId, true, 140.0f })
312 Вызывает InOutConfigSet.Add({ FObjectTableColumns::ObjectPathColumnId, true, 200.0f })
313 Вызывает InOutConfigSet.Add({ FObjectTableColumns::VersePathColumnId, !true, 200.0f })
314 Вызывает InOutConfigSet.Add({ FObjectTableColumns::StructureSizeColumnId, true, 100.0f })
315 Вызывает InOutConfigSet.Add({ FObjectTableColumns::SystemMemorySizeColumnId, true, 100.0f })
316 Вызывает InOutConfigSet.Add({ FObjectTableColumns::VideoMemorySizeColumnId, true, 100.0f })
317 Вызывает InOutConfigSet.Add({ FObjectTableColumns::EstimatedSizeColumnId, !true, 100.0f })
318 Вызывает InOutConfigSet.Add({ FObjectTableColumns::ImpactColumnId, !true, 60.0f })
319 Вызывает InOutConfigSet.Add({ FObjectTableColumns::TotalSystemMemorySizeColumnId, true, 100.0f })
320 Вызывает InOutConfigSet.Add({ FObjectTableColumns::TotalVideoMemorySizeColumnId, true, 100.0f })
321 Вызывает InOutConfigSet.Add({ FObjectTableColumns::TotalEstimatedSizeColumnId, !true, 100.0f })
322 Вызывает InOutConfigSet.Add({ FObjectTableColumns::TotalImpactColumnId, !true, 60.0f })
323 Вызывает InOutConfigSet.Add({ FObjectTableColumns::ReferencesColumnId, !true, 80.0f })
```

<a id="sym-976893"></a>

## UE::Insights::ObjectProfiler::FObjectTableViewPresets::CreateOuterViewPreset::FOuterViewPreset::OnAppliedToView

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/ViewModels/ObjectTableViewPresets.cpp, строка 325 · function

```
void UE::Insights::ObjectProfiler::FObjectTableViewPresets::CreateOuterViewPreset::FOuterViewPreset::OnAppliedToView(STableTreeView & TableTreeView) const
```

AST · строки 325–328

```
326 Пустое тело функции.
```

<a id="sym-976894"></a>

## UE::Insights::ObjectProfiler::FObjectTableViewPresets::CreateAssetViewPreset

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/ViewModels/ObjectTableViewPresets.h, строка 19 · prototype

```
TSharedRef<ITableTreeViewPreset> UE::Insights::ObjectProfiler::FObjectTableViewPresets::CreateAssetViewPreset(SObjectTableTreeView & TableTreeView)
```

[Разбор связанной реализации](symbols-0977.md#sym-976857)

<a id="sym-976895"></a>

## UE::Insights::ObjectProfiler::FObjectTableViewPresets::CreateObjectViewPreset

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/ViewModels/ObjectTableViewPresets.h, строка 20 · prototype

```
TSharedRef<ITableTreeViewPreset> UE::Insights::ObjectProfiler::FObjectTableViewPresets::CreateObjectViewPreset(SObjectTableTreeView & TableTreeView)
```

[Разбор связанной реализации](symbols-0977.md#sym-976867)

<a id="sym-976896"></a>

## UE::Insights::ObjectProfiler::FObjectTableViewPresets::CreateClassViewPreset

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/ViewModels/ObjectTableViewPresets.h, строка 21 · prototype

```
TSharedRef<ITableTreeViewPreset> UE::Insights::ObjectProfiler::FObjectTableViewPresets::CreateClassViewPreset(SObjectTableTreeView & TableTreeView)
```

[Разбор связанной реализации](symbols-0977.md#sym-976875)

<a id="sym-976897"></a>

## UE::Insights::ObjectProfiler::FObjectTableViewPresets::CreateOuterViewPreset

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/ViewModels/ObjectTableViewPresets.h, строка 22 · prototype

```
TSharedRef<ITableTreeViewPreset> UE::Insights::ObjectProfiler::FObjectTableViewPresets::CreateOuterViewPreset(SObjectTableTreeView & TableTreeView)
```

[Разбор связанной реализации](symbols-0977.md#sym-976885)

<a id="sym-976898"></a>

## UE::Insights::ObjectProfiler::SObjectDetailsViewRow::SLATE_BEGIN_ARGS

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/Widgets/SObjectDetailsView.cpp, строка 50 · function

```
UE::Insights::ObjectProfiler::SObjectDetailsViewRow::SLATE_BEGIN_ARGS(SObjectDetailsViewRow)
```

AST · строки 50–50

```
50 Пустое тело функции.
```

<a id="sym-976899"></a>

## UE::Insights::ObjectProfiler::SObjectDetailsViewRow::Construct

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/Widgets/SObjectDetailsView.cpp, строка 54 · function

```
void UE::Insights::ObjectProfiler::SObjectDetailsViewRow::Construct(const FArguments & InArgs,TSharedPtr<FAssetInfoNode> InItem,const TSharedRef<STableViewBase> & InOwnerTableView,TWeakPtr<IAssetInfoProvider> InWeakAssetInfoProvider)
```

AST · строки 54–126

```
56 Объявляет — static const FSlateNoResource NoBrush;
57 Объявляет — static const FTableRowStyle NoBackgroundRowStyle = FTableRowStyle() .SetEvenRowBackgroundBrush(NoBrush) .SetEvenRowBackgroundHoveredBrush(NoBrush) .SetOddRowBackgroundBrush(NoBrush) .SetOddRowBackgroundHoveredBrush(NoBrush) .SetSelectorFocusedBrush(NoBrush) .SetActiveBrush(NoBrush) .SetActiveHoveredBrush(NoBrush) .SetInactiveBrush(NoBrush) .SetInactiveHoveredBrush(NoBrush);
68 Записывает в WeakAssetInfoProvider значение InWeakAssetInfoProvider
70 Записывает в WeakItem значение MoveTemp(InItem)
71 Записывает в bActorNameCached значение false
72 Записывает в CachedActorName значение FText::GetEmpty()
73 Вызывает STableRow<TSharedPtr<FAssetInfoNode>>::Construct( STableRow<TSharedPtr<FAssetInfoNode>>::FArguments() .Style(&NoBackgroundRowStyle) .Content() [ SNew(SBox) .Padding(FMargin(4.0f, 3.0f)) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .FillWidth(1.0f) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(this, &SObjectDetailsViewRow::GetAssetNameText) .ToolTipText(this, &SObjectDetailsViewRow::GetAssetTooltipText) ] //+ SHorizontalBox::Slot() //.AutoWidth() //.VAlign(VAlign_Center) //.Padding(4.0f, 0.0f, 0.0f, 0.0f) //[ // SNew(SButton) // .ButtonStyle(FAppStyle::Get(), "SimpleButton") // .ToolTipText(LOCTEXT("BrowseToAssetTooltip", "Browse to asset in Content Browser")) // .OnClicked(this, &SObjectDetailsViewRow::OnBrowseToAssetClicked) // .IsEnabled(this, &SObjectDetailsViewRow::IsBrowseToAssetEnabled) // [ // SNew(SImage) // .Image(FAppStyle::Get().GetBrush("Icons.BrowseContent")) // ] //] + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(4.0f, 0.0f, 0.0f, 0.0f) [ SNew(SButton) .ButtonStyle(FAppStyle::Get(), "SimpleButton") .ToolTipText(LOCTEXT("BrowseToActorTooltip", "Browse to Actor")) .OnClicked(this, &SObjectDetailsViewRow::OnBrowseToActorClicked) .IsEnabled(this, &SObjectDetailsViewRow::IsBrowseToActorEnabled) [ SNew(SImage) .Image(FAppStyle::Get().GetBrush("Icons.BrowseContent")) ] ] ] ], InOwnerTableView)
```

<a id="sym-976900"></a>

## UE::Insights::ObjectProfiler::SObjectDetailsViewRow::GetAssetNameText

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/Widgets/SObjectDetailsView.cpp, строка 129 · function

```
FText UE::Insights::ObjectProfiler::SObjectDetailsViewRow::GetAssetNameText() const
```

AST · строки 129–165

```
131 Если (!bActorNameCached)
133   Объявляет — TSharedPtr<FAssetInfoNode> Item = WeakItem.Pin();
134   Если (Item.IsValid())
136     Записывает в bActorNameCached значение true
137     Объявляет — FString Name;
138     Ветка препроцессора — #if WITH_EDITOR
139       Если (UObject* Obj = Item->Actor.GetPath().ResolveObject())
141         Если (AActor* Actor = Cast<AActor>(Obj))
143           Записывает в Name значение Actor->GetActorLabel()
147     Если (Name.IsEmpty())
150       Объявляет — FString SubPath = Item->Actor.GetPath().GetSubPathString();
151       Объявляет — int32 LastDotIndex;
152       Если (SubPath.FindLastChar(TEXT('.'), LastDotIndex))
154         Записывает в Name значение SubPath.Mid(LastDotIndex + 1)
156       Иначе
158         Записывает в Name значение MoveTemp(SubPath)
161     Записывает в CachedActorName значение FText::FromString(MoveTemp(Name))
164 Возвращает CachedActorName
```

<a id="sym-976901"></a>

## UE::Insights::ObjectProfiler::SObjectDetailsViewRow::GetAssetTooltipText

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/Widgets/SObjectDetailsView.cpp, строка 167 · function

```
FText UE::Insights::ObjectProfiler::SObjectDetailsViewRow::GetAssetTooltipText() const
```

AST · строки 167–181

```
169 Объявляет — TSharedPtr<FAssetInfoNode> Item = WeakItem.Pin();
170 Если (!Item.IsValid())
172   Возвращает FText::GetEmpty()
175 Объявляет — const FSoftObjectPath& ActorPath = Item->Actor.GetPath();
176 Объявляет — const FString SubPath = ActorPath.GetSubPathString();
177 Объявляет — const FString Path = SubPath.IsEmpty() ? ActorPath.GetAssetPathString() : ActorPath.GetAssetPathString() + TEXT(".") + SubPath;
180 Возвращает FText::FromString(Path)
```

<a id="sym-976902"></a>

## UE::Insights::ObjectProfiler::SObjectDetailsViewRow::IsBrowseToAssetEnabled

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/Widgets/SObjectDetailsView.cpp, строка 183 · function

```
bool UE::Insights::ObjectProfiler::SObjectDetailsViewRow::IsBrowseToAssetEnabled() const
```

AST · строки 183–187

```
185 Объявляет — TSharedPtr<FAssetInfoNode> Item = WeakItem.Pin();
186 Возвращает Item.IsValid() && Item->AssetData.IsValid()
```

<a id="sym-976903"></a>

## UE::Insights::ObjectProfiler::SObjectDetailsViewRow::OnBrowseToAssetClicked

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/Widgets/SObjectDetailsView.cpp, строка 189 · function

```
FReply UE::Insights::ObjectProfiler::SObjectDetailsViewRow::OnBrowseToAssetClicked()
```

AST · строки 189–201

```
191 Объявляет — auto AssetInfoProvider = WeakAssetInfoProvider.Pin();
192 Если (AssetInfoProvider)
194   Объявляет — TSharedPtr<FAssetInfoNode> Item = WeakItem.Pin();
195   Если (Item)
197     Вызывает AssetInfoProvider->BrowseToAsset(*Item)
200 Возвращает FReply::Handled()
```

<a id="sym-976904"></a>

## UE::Insights::ObjectProfiler::SObjectDetailsViewRow::IsBrowseToActorEnabled

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/Widgets/SObjectDetailsView.cpp, строка 203 · function

```
bool UE::Insights::ObjectProfiler::SObjectDetailsViewRow::IsBrowseToActorEnabled() const
```

AST · строки 203–207

```
205 Объявляет — TSharedPtr<FAssetInfoNode> Item = WeakItem.Pin();
206 Возвращает Item.IsValid() && Item->Actor.GetPath().IsValid()
```

<a id="sym-976905"></a>

## UE::Insights::ObjectProfiler::SObjectDetailsViewRow::OnBrowseToActorClicked

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/Widgets/SObjectDetailsView.cpp, строка 209 · function

```
FReply UE::Insights::ObjectProfiler::SObjectDetailsViewRow::OnBrowseToActorClicked()
```

AST · строки 209–221

```
211 Объявляет — auto AssetInfoProvider = WeakAssetInfoProvider.Pin();
212 Если (AssetInfoProvider)
214   Объявляет — TSharedPtr<FAssetInfoNode> Item = WeakItem.Pin();
215   Если (Item)
217     Вызывает AssetInfoProvider->BrowseToActor(*Item)
220 Возвращает FReply::Handled()
```

<a id="sym-976906"></a>

## UE::Insights::ObjectProfiler::SObjectDetailsView::SObjectDetailsView

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/Widgets/SObjectDetailsView.cpp, строка 234 · function

```
UE::Insights::ObjectProfiler::SObjectDetailsView::SObjectDetailsView()
```

AST · строки 234–236

```
235 Пустое тело функции.
```

<a id="sym-976907"></a>

## UE::Insights::ObjectProfiler::SObjectDetailsView::~SObjectDetailsView

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/Widgets/SObjectDetailsView.cpp, строка 240 · function

```
UE::Insights::ObjectProfiler::SObjectDetailsView::~SObjectDetailsView()
```

AST · строки 240–242

```
241 Пустое тело функции.
```

<a id="sym-976908"></a>

## UE::Insights::ObjectProfiler::SObjectDetailsView::OnClose

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/Widgets/SObjectDetailsView.cpp, строка 246 · function

```
void UE::Insights::ObjectProfiler::SObjectDetailsView::OnClose()
```

AST · строки 246–252

```
248 Ветка препроцессора — #if WITH_EDITOR
249   Вызывает AssetThumbnail.Reset()
250   Вызывает AssetThumbnailPool.Reset()
```

<a id="sym-976909"></a>

## UE::Insights::ObjectProfiler::SObjectDetailsView::Construct

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/Widgets/SObjectDetailsView.cpp, строка 257 · function

```
BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION void UE::Insights::ObjectProfiler::SObjectDetailsView::Construct(const FArguments & InArgs)
```

AST · строки 257–392

```
259 Вызывает SAssignNew(ExternalScrollbar, SScrollBar) .AlwaysShowScrollbar(true)
262 Объявляет — TSharedPtr<SWidget> ThumbnailWidget;
263 Объявляет — constexpr uint32 ThumbnailSize = 64;
264 Ветка препроцессора — #if WITH_EDITOR
265   Записывает в AssetThumbnailPool значение UThumbnailManager::Get().GetSharedThumbnailPool()
266   Если (AssetThumbnailPool.IsValid())
268     Записывает в AssetThumbnail значение MakeShared<FAssetThumbnail>(FAssetData(), ThumbnailSize, ThumbnailSize, AssetThumbnailPool)
270     Объявляет — FAssetThumbnailConfig ThumbnailConfig;
271     Записывает в ThumbnailConfig.GenericThumbnailSize значение (int32)ThumbnailSize
272     Записывает в ThumbnailConfig.bAllowFadeIn значение true
273     Записывает в ThumbnailConfig.bAllowHintText значение false
274     Записывает в ThumbnailConfig.ShowAssetColor значение false
275     Записывает в ThumbnailConfig.ShowAssetBorder значение false
276     Записывает в ThumbnailConfig.ThumbnailLabel значение EThumbnailLabel::NoLabel
278     Записывает в ThumbnailWidget значение AssetThumbnail->MakeThumbnailWidget(ThumbnailConfig)
282 Если (!ThumbnailWidget.IsValid())
284   Записывает в ThumbnailWidget значение SNew(SBorder) .BorderBackgroundColor(FSlateColor::UseForeground()) [ SNew(SImage) .Image(this, &SObjectDetailsView::GetThumbnail) ]
292 Операция — ChildSlot [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .Padding(FMargin(8.0f, 8.0f, 8.0f, 12.0f)) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(FMargin(8.0f, 0.0f, 0.0f, 0.0f)) [ SNew(SBox) .Visibility(this, &SObjectDetailsView::GetThumbnailVisibility) .WidthOverride((float) ThumbnailSize) .HeightOverride((float) ThumbnailSize) .ToolTipText(this, &SObjectDetailsView::GetThumbnailToolTipText) [ ThumbnailWidget.ToSharedRef() ] ] + SHorizontalBox::Slot() .FillWidth(1.0f) .VAlign(VAlign_Center) .Padding(FMargin(8.0f, 0.0f, 0.0f, 0.0f)) [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() [ SNew(STextBlock) .Font(FAppStyle::Get().GetFontStyle("Font.Large")) .ColorAndOpacity(this, &SObjectDetailsView::GetTitleColor) .Text(this, &SObjectDetailsView::GetTitleText) .ToolTipText(this, &SObjectDetailsView::GetTitleToolTipText) .OverflowPolicy(ETextOverflowPolicy::Ellipsis) ] + SVerticalBox::Slot() .AutoHeight() .Padding(0.0f, 2.0f, 0, 0) [ SNew(STextBlock) .Text(this, &SObjectDetailsView::GetSubTitleText) .ToolTipText(this, &SObjectDetailsView::GetSubTitleToolTipText) .OverflowPolicy(ETextOverflowPolicy::Ellipsis) ] ] ] + SVerticalBox::Slot() .AutoHeight() [ SNew(SSeparator) .Orientation(EOrientation::Orient_Horizontal) ] + SVerticalBox::Slot() .AutoHeight() .HAlign(HAlign_Left) .Padding(FMargin(8.0f, 12.0f, 8.0f, 8.0f)) [ SNew(STextBlock) .Visibility(this, &SObjectDetailsView::GetActorsVisibility) .Font(FAppStyle::Get().GetFontStyle("NormalFontBold")) .Text(LOCTEXT("RefBy", "Referenced by")) ] + SVerticalBox::Slot() .FillHeight(1.0f) [ SNew(SHorizontalBox) .Visibility(this, &SObjectDetailsView::GetActorsVisibility) + SHorizontalBox::Slot() .FillWidth(1.0f) .Padding(FMargin(5.0f, 0.0f, 0.0f, 0.0f)) .VAlign(VAlign_Fill) [ SAssignNew(ListView, SListView<TSharedPtr<FAssetInfoNode>>) .ListViewStyle(&FInsightsStyle::Get().GetWidgetStyle<FTableViewStyle>("ObjectDetailsView.ListView")) .ExternalScrollbar(ExternalScrollbar) .SelectionMode(ESelectionMode::Single) .ListItemsSource(&AssetEntries) .OnGenerateRow(this, &SObjectDetailsView::OnGenerateRow) ] + SHorizontalBox::Slot() .AutoWidth() .Padding(0.0f) [ ExternalScrollbar.ToSharedRef() ] ] ]
```

<a id="sym-976910"></a>

## UE::Insights::ObjectProfiler::SObjectDetailsView::OnGenerateRow

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/Widgets/SObjectDetailsView.cpp, строка 397 · function

```
END_SLATE_FUNCTION_BUILD_OPTIMIZATION TSharedRef<ITableRow> UE::Insights::ObjectProfiler::SObjectDetailsView::OnGenerateRow(TSharedPtr<FAssetInfoNode> InItem,const TSharedRef<STableViewBase> & OwnerTable)
```

Возвращает результат SNew с аргументами SObjectDetailsViewRow, InItem, OwnerTable, WeakAssetInfoProvider. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 397–400

```
399 Возвращает SNew(SObjectDetailsViewRow, InItem, OwnerTable, WeakAssetInfoProvider)
```

<a id="sym-976911"></a>

## UE::Insights::ObjectProfiler::SObjectDetailsView::GetSelectedObjectDetailedToolTip

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/Widgets/SObjectDetailsView.cpp, строка 404 · function

```
FText UE::Insights::ObjectProfiler::SObjectDetailsView::GetSelectedObjectDetailedToolTip() const
```

AST · строки 404–500

```
406 Объявляет — TSharedPtr<SObjectTableTreeView> ObjectTableTreeView = WeakObjectTableTreeView.Pin();
407 Объявляет — const bool bHasTotalEstimatedMemory = (ObjectTableTreeView && ObjectTableTreeView->HasTotalEstimatedMemory());
409 Объявляет — const FText SystemMemoryText = bHasTotalEstimatedMemory ? LOCTEXT("TotalEstimatedSystemMemory", "Total Estimated System Memory") : LOCTEXT("EstimatedSystemMemory", "Estimated System Memory");
413 Объявляет — const FText VideoMemoryText = bHasTotalEstimatedMemory ? LOCTEXT("TotalEstimatedVideoMemory", "Total Estimated Video Memory") : LOCTEXT("EstimatedVideoMemory", "Estimated Video Memory");
417 Объявляет — FNumberFormattingOptions FormattingOptionsMem;
418 Записывает в FormattingOptionsMem.MaximumFractionalDigits значение 2
420 Если (SelectedObjectNode.IsValid())
422   Объявляет — TUtf8StringBuilder<1024> Str;
424   Объявляет — const FString DisplayName = SelectedObjectNode->GetDisplayName().ToString();
425   Вызывает Str.Append(*DisplayName)
427   Вызывает Str.Appendf("\nId: %u", SelectedObjectNode->GetObjectId())
429   Если (TSharedPtr<FObjectNode> ClassNode = SelectedObjectNode->GetClass())
431     Вызывает Str.Append("\nClass: ")
432     Вызывает Str.Append(ClassNode->GetObjectName())
435   Если (TSharedPtr<FObjectNode> OuterNode = SelectedObjectNode->GetOuter())
437     Вызывает Str.Append("\nOuter: ")
438     Вызывает Str.Append(OuterNode->GetDisplayName().ToString())
441   Объявляет — const uint64 SystemMemorySize = bHasTotalEstimatedMemory ? SelectedObjectNode->GetTotalSystemMemorySize() : SelectedObjectNode->GetSystemMemorySize();
444   Объявляет — const uint64 VideoMemorySize = bHasTotalEstimatedMemory ? SelectedObjectNode->GetTotalVideoMemorySize() : SelectedObjectNode->GetVideoMemorySize();
448   Если (SystemMemorySize > 0)
450     Вызывает Str.Append("\n")
451     Вызывает Str.Append(SystemMemoryText.ToString())
452     Вызывает Str.Append(": ")
453     Вызывает Str.Append(FText::AsMemory(SystemMemorySize, &FormattingOptionsMem).ToString())
455   Если (VideoMemorySize > 0)
457     Вызывает Str.Append("\n")
458     Вызывает Str.Append(VideoMemoryText.ToString())
459     Вызывает Str.Append(": ")
460     Вызывает Str.Append(FText::AsMemory(VideoMemorySize, &FormattingOptionsMem).ToString())
463   Возвращает FText::FromString(Str.ToString())
466 Если (SelectedObjectNodes.Num() > 0)
468   Объявляет — uint64 SystemMemorySize = 0;
469   Объявляет — uint64 VideoMemorySize = 0;
471   Если (bHasTotalEstimatedMemory)
473     Перебор — for (const TSharedPtr<FObjectNode>& Node : SelectedObjectNodes)
475       Обновляет SystemMemorySize операцией += с Node->GetTotalSystemMemorySize()
476       Обновляет VideoMemorySize операцией += с Node->GetTotalVideoMemorySize()
479   Иначе
481     Перебор — for (const TSharedPtr<FObjectNode>& Node : SelectedObjectNodes)
483       Обновляет SystemMemorySize операцией += с Node->GetSystemMemorySize()
484       Обновляет VideoMemorySize операцией += с Node->GetVideoMemorySize()
488   Объявляет — TUtf8StringBuilder<1024> Str;
489   Вызывает Str.Append(SystemMemoryText.ToString())
490   Вызывает Str.Append(": ")
491   Вызывает Str.Append(FText::AsMemory(SystemMemorySize, &FormattingOptionsMem).ToString())
492   Вызывает Str.Append("\n")
493   Вызывает Str.Append(VideoMemoryText.ToString())
494   Вызывает Str.Append(": ")
495   Вызывает Str.Append(FText::AsMemory(VideoMemorySize, &FormattingOptionsMem).ToString())
496   Возвращает FText::FromString(Str.ToString())
499 Возвращает FText::GetEmpty()
```

<a id="sym-976912"></a>

## UE::Insights::ObjectProfiler::SObjectDetailsView::GetTitleColor

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/Widgets/SObjectDetailsView.cpp, строка 504 · function

```
FSlateColor UE::Insights::ObjectProfiler::SObjectDetailsView::GetTitleColor() const
```

AST · строки 504–517

```
506 Если (SelectedObjectNode.IsValid())
508   Возвращает FSlateColor::UseForeground()
511 Если (SelectedNodes.Num() > 0)
513   Возвращает FSlateColor(EStyleColor::AccentFolder)
516 Возвращает FSlateColor(EStyleColor::White25)
```

<a id="sym-976913"></a>

## UE::Insights::ObjectProfiler::SObjectDetailsView::GetTitleText

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/Widgets/SObjectDetailsView.cpp, строка 521 · function

```
FText UE::Insights::ObjectProfiler::SObjectDetailsView::GetTitleText() const
```

AST · строки 521–536

```
523 Если (SelectedObjectNode.IsValid())
525   Возвращает SelectedObjectNode->GetDisplayName()
528 Если (SelectedNodes.Num() > 0)
530   Возвращает FText::Format(LOCTEXT("MultipleItemsSelected", "{0} {0}|plural(one=Node,other=Nodes) Selected ({1} {1}|plural(one=Object,other=Objects))"), FText::AsNumber(SelectedNodes.Num()), FText::AsNumber(SelectedObjectNodes.Num()))
535 Возвращает LOCTEXT("NoObjectSelected", "No Object Selected")
```

<a id="sym-976914"></a>

## UE::Insights::ObjectProfiler::SObjectDetailsView::GetTitleToolTipText

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/Widgets/SObjectDetailsView.cpp, строка 540 · function

```
FText UE::Insights::ObjectProfiler::SObjectDetailsView::GetTitleToolTipText() const
```

AST · строки 540–552

```
542 Если (SelectedObjectNode.IsValid())
544   Если (SelectedObjectNode->IsIdentityMasked())
546     Возвращает LOCTEXT("MaskedObjectTooltip", "This object is internal to Fortnite.")
548   Возвращает FText::FromString(SelectedObjectNode->GetObjectPath())
551 Возвращает FText::GetEmpty()
```

<a id="sym-976915"></a>

## UE::Insights::ObjectProfiler::SObjectDetailsView::GetSubTitleText

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/Widgets/SObjectDetailsView.cpp, строка 556 · function

```
FText UE::Insights::ObjectProfiler::SObjectDetailsView::GetSubTitleText() const
```

AST · строки 556–584

```
558 Если (SelectedObjectNodes.Num() > 0)
560   Объявляет — FNumberFormattingOptions FormattingOptionsMem;
561   Записывает в FormattingOptionsMem.MaximumFractionalDigits значение 2
563   Объявляет — TSharedPtr<SObjectTableTreeView> ObjectTableTreeView = WeakObjectTableTreeView.Pin();
564   Если (ObjectTableTreeView && ObjectTableTreeView->HasTotalEstimatedMemory())
566     Объявляет — uint64 TotalEstimatedMemorySize = 0;
567     Перебор — for (const TSharedPtr<FObjectNode>& Node : SelectedObjectNodes)
569       Обновляет TotalEstimatedMemorySize операцией += с Node->GetTotalEstimatedMemorySize()
571     Возвращает FText::Format(LOCTEXT("TotalSizeFmt", "Total Estimated Size: {0}"), FText::AsMemory(TotalEstimatedMemorySize, &FormattingOptionsMem))
573   Иначе
575     Объявляет — uint64 EstimatedMemorySize = 0;
576     Перебор — for (const TSharedPtr<FObjectNode>& Node : SelectedObjectNodes)
578       Обновляет EstimatedMemorySize операцией += с Node->GetEstimatedMemorySize()
580     Возвращает FText::Format(LOCTEXT("SizeFmt", "Estimated Size: {0}"), FText::AsMemory(EstimatedMemorySize, &FormattingOptionsMem))
583 Возвращает FText::GetEmpty()
```

<a id="sym-976916"></a>

## UE::Insights::ObjectProfiler::SObjectDetailsView::GetSubTitleToolTipText

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/Widgets/SObjectDetailsView.cpp, строка 588 · function

```
FText UE::Insights::ObjectProfiler::SObjectDetailsView::GetSubTitleToolTipText() const
```

Возвращает результат GetSelectedObjectDetailedToolTip без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 588–591

```
590 Возвращает GetSelectedObjectDetailedToolTip()
```

<a id="sym-976917"></a>

## UE::Insights::ObjectProfiler::SObjectDetailsView::GetThumbnailVisibility

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/Widgets/SObjectDetailsView.cpp, строка 595 · function

```
EVisibility UE::Insights::ObjectProfiler::SObjectDetailsView::GetThumbnailVisibility() const
```

AST · строки 595–598

```
597 Возвращает SelectedObjectNode.IsValid() ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-976918"></a>

## UE::Insights::ObjectProfiler::SObjectDetailsView::GetThumbnailToolTipText

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/Widgets/SObjectDetailsView.cpp, строка 602 · function

```
FText UE::Insights::ObjectProfiler::SObjectDetailsView::GetThumbnailToolTipText() const
```

Возвращает результат GetSelectedObjectDetailedToolTip без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 602–605

```
604 Возвращает GetSelectedObjectDetailedToolTip()
```

<a id="sym-976919"></a>

## UE::Insights::ObjectProfiler::SObjectDetailsView::GetThumbnail

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/Widgets/SObjectDetailsView.cpp, строка 609 · function

```
const FSlateBrush * UE::Insights::ObjectProfiler::SObjectDetailsView::GetThumbnail() const
```

AST · строки 609–627

```
611 Если (SelectedObjectNode.IsValid() && SelectedAssetData.IsValid() && SelectedAssetClassName != NAME_None)
615   Объявляет — auto AssetInfoProvider = WeakAssetInfoProvider.Pin();
616   Если (AssetInfoProvider)
618     Объявляет — const FSlateBrush* Brush = AssetInfoProvider->GetThumbnail(SelectedAssetData, SelectedAssetClassName);
619     Если (Brush)
621       Возвращает Brush
623     Возвращает AssetInfoProvider->GetIcon(SelectedAssetData, SelectedAssetClassName)
626 Возвращает nullptr
```

<a id="sym-976920"></a>

## UE::Insights::ObjectProfiler::SObjectDetailsView::GetActorsVisibility

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/Widgets/SObjectDetailsView.cpp, строка 631 · function

```
EVisibility UE::Insights::ObjectProfiler::SObjectDetailsView::GetActorsVisibility() const
```

AST · строки 631–634

```
633 Возвращает AssetEntries.Num() > 0 ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-976921"></a>

## UE::Insights::ObjectProfiler::SObjectDetailsView::SetSelectedNodes

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/Widgets/SObjectDetailsView.cpp, строка 638 · function

```
void UE::Insights::ObjectProfiler::SObjectDetailsView::SetSelectedNodes(const TArray<TSharedPtr<FTableTreeNode>> & InSelectedNodes)
```

AST с фрагментами · строки 638–745

```
640 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(SObjectDetailsView::SetSelectedNodes)
642 Объявляет — FStopwatch Stopwatch;
643 Вызывает Stopwatch.Start()
645 Записывает в SelectedNodes значение InSelectedNodes
646 Вызывает SelectedObjectNodes.Reset()
648 Записывает в SelectedObjectNode значение nullptr
649 Записывает в SelectedAssetData значение FAssetData()
650 Записывает в SelectedAssetClassName значение NAME_None
651 Вызывает AssetEntries.Reset()
653 Объявляет — int32 UniqueActorSetCount = 0;
654 Вызывает UniqueActorSets.Reset()
657 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(SetSelectedNodes_GatherObjectNodes)
659 Перебор — for (const TSharedPtr<FTableTreeNode>& SelectedNode : SelectedNodes)
661   Вызывает GatherObjectNodesRec(SelectedNode)
666 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(SetSelectedNodes_MergeActorSets)
668 Операция — struct FKeyFuncs : public BaseKeyFuncs<const FActorInfo*, const FActorInfo*> { FORCEINLINE static const FActorInfo* GetSetKey(const FActorInfo* Element) { return Element; } FORCEINLINE static uint32 GetKeyHash(const FActorInfo* Key) { return GetTypeHash(*Key); } FORCEINLINE static bool Matches(const FActorInfo* A, const FActorInfo* B) { return *A == *B; } }
685 Объявляет — TSet<const FActorInfo*, FKeyFuncs> UniqueActors;
687 Перебор — for (const FActorSet* ActorSet : UniqueActorSets)
689   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(SetSelectedNodes_MergeActorSet)
691   Перебор — for (const FActorInfo& Actor : ActorSet->GetActors())
693     Объявляет — bool bIsAlreadyInSet = false;
694     Вызывает UniqueActors.Add(&Actor, &bIsAlreadyInSet)
695     Если (!bIsAlreadyInSet)
697       Объявляет — auto Entry = MakeShared<FAssetInfoNode>();
698       Записывает в Entry->Actor значение Actor
699       Вызывает AssetEntries.Add(Entry)
706 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(SetSelectedNodes_Sort)
708 Вызывает AssetEntries.Sort( [](const TSharedPtr<FAssetInfoNode>& A, const TSharedPtr<FAssetInfoNode>& B) { return A->Actor.GetPath().LexicalLess(B->Actor.GetPath()); })
715 Если (SelectedObjectNodes.Num() == 1)
717   Записывает в SelectedObjectNode значение SelectedObjectNodes[0]
719   Объявляет — TSharedPtr<FObjectNode> ClassNode = SelectedObjectNode->GetClass();
720   Записывает в SelectedAssetClassName значение ClassNode ? FName(ClassNode->GetObjectName()) : NAME_None
723 Иначе
723   Если (SelectedObjectNodes.Num() > 1)
726     Записывает в SelectedAssetData значение FAssetData()
729 Ветка препроцессора — #if WITH_EDITOR
730   Если (AssetThumbnail.IsValid())
732     Вызывает AssetThumbnail->SetAsset(SelectedAssetData)
736 Вызывает ListView->RequestListRefresh()
738 Вызывает Stopwatch.Stop()
739 Объявляет — const double Duration = Stopwatch.GetAccumulatedTime();
740 Если (Duration > 0.1)
742   Вызывает UE_LOGF(LogObjectProfiler, Log, "[Obj] Selected %d nodes (%d object nodes, %d actor sets --> %d reference assets) in %.4fs.", InSelectedNodes.Num(), SelectedObjectNodes.Num(), UniqueActorSets.Num(), AssetEntries.Num(), Duration)
```

<a id="sym-976922"></a>

## UE::Insights::ObjectProfiler::SObjectDetailsView::SetSelectedNodes::FKeyFuncs::GetSetKey

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/Widgets/SObjectDetailsView.cpp, строка 670 · function

```
const FActorInfo * UE::Insights::ObjectProfiler::SObjectDetailsView::SetSelectedNodes::FKeyFuncs::GetSetKey(const FActorInfo * Element)
```

AST · строки 670–673

```
672 Возвращает Element
```

<a id="sym-976923"></a>

## UE::Insights::ObjectProfiler::SObjectDetailsView::SetSelectedNodes::FKeyFuncs::GetKeyHash

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/Widgets/SObjectDetailsView.cpp, строка 675 · function

```
uint32 UE::Insights::ObjectProfiler::SObjectDetailsView::SetSelectedNodes::FKeyFuncs::GetKeyHash(const FActorInfo * Key)
```

Возвращает результат GetTypeHash с аргументами *Key. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 675–678

```
677 Возвращает GetTypeHash(*Key)
```

<a id="sym-976924"></a>

## UE::Insights::ObjectProfiler::SObjectDetailsView::SetSelectedNodes::FKeyFuncs::Matches

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/Widgets/SObjectDetailsView.cpp, строка 680 · function

```
bool UE::Insights::ObjectProfiler::SObjectDetailsView::SetSelectedNodes::FKeyFuncs::Matches(const FActorInfo * A,const FActorInfo * B)
```

AST · строки 680–683

```
682 Возвращает *A == *B
```

<a id="sym-976925"></a>

## UE::Insights::ObjectProfiler::SObjectDetailsView::SetSelectedNodes::__anonba0c718e0102

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/Widgets/SObjectDetailsView.cpp, строка 710 · function

```
UE::Insights::ObjectProfiler::SObjectDetailsView::SetSelectedNodes::__anonba0c718e0102(const TSharedPtr<FAssetInfoNode>& A, const TSharedPtr<FAssetInfoNode>& B)
```

Лямбда AST · строки 710–712

```
709 Захват лямбды — []
711 Возвращает A->Actor.GetPath().LexicalLess(B->Actor.GetPath())
```

<a id="sym-976926"></a>

## UE::Insights::ObjectProfiler::SObjectDetailsView::GatherObjectNodesRec

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/Widgets/SObjectDetailsView.cpp, строка 749 · function

```
void UE::Insights::ObjectProfiler::SObjectDetailsView::GatherObjectNodesRec(TSharedPtr<FBaseTreeNode> Node)
```

AST · строки 749–761

```
751 Если (Node->Is<FObjectNode>())
753   Объявляет — TSharedPtr<FObjectNode> ObjectNode = StaticCastSharedPtr<FObjectNode>(Node);
754   Вызывает AddObjectNode(ObjectNode)
757 Перебор — for (FBaseTreeNodePtr ChildPtr : Node->GetChildren())
759   Вызывает GatherObjectNodesRec(ChildPtr)
```

<a id="sym-976927"></a>

## UE::Insights::ObjectProfiler::SObjectDetailsView::AddObjectNode

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/Widgets/SObjectDetailsView.cpp, строка 765 · function

```
void UE::Insights::ObjectProfiler::SObjectDetailsView::AddObjectNode(TSharedPtr<FObjectNode> InObjectNode)
```

AST · строки 765–782

```
767 Вызывает SelectedObjectNodes.Add(InObjectNode)
769 Объявляет — auto AssetInfoProvider = WeakAssetInfoProvider.Pin();
770 Если (!AssetInfoProvider)
772   Завершает вызов без значения
775 Вызывает AssetInfoProvider->GetAssetData(*InObjectNode.Get(), SelectedAssetData)
777 Объявляет — const FActorSet* ActorSet = InObjectNode->GetMatchedActors();
778 Если (ActorSet)
780   Вызывает UniqueActorSets.Add(ActorSet)
```

<a id="sym-976928"></a>

## UE::Insights::ObjectProfiler::SObjectDetailsView::SObjectDetailsView

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/Widgets/SObjectDetailsView.h, строка 40 · prototype

```
UE::Insights::ObjectProfiler::SObjectDetailsView::SObjectDetailsView()
```

[Разбор связанной реализации](symbols-0977.md#sym-976906)

Комментарий исходника

```
Default constructor.
```

<a id="sym-976929"></a>

## UE::Insights::ObjectProfiler::SObjectDetailsView::~SObjectDetailsView

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/Widgets/SObjectDetailsView.h, строка 43 · prototype

```
UE::Insights::ObjectProfiler::SObjectDetailsView::~SObjectDetailsView()
```

[Разбор связанной реализации](symbols-0977.md#sym-976907)

Комментарий исходника

```
Virtual destructor.
```

<a id="sym-976930"></a>

## UE::Insights::ObjectProfiler::SObjectDetailsView::SLATE_BEGIN_ARGS

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/Widgets/SObjectDetailsView.h, строка 45 · function

```
UE::Insights::ObjectProfiler::SObjectDetailsView::SLATE_BEGIN_ARGS(SObjectDetailsView)
```

AST · строки 45–45

```
45 Пустое тело функции.
```

<a id="sym-976931"></a>

## UE::Insights::ObjectProfiler::SObjectDetailsView::SLATE_END_ARGS

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/Widgets/SObjectDetailsView.h, строка 46 · prototype

```
UE::Insights::ObjectProfiler::SObjectDetailsView::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-976932"></a>

## UE::Insights::ObjectProfiler::SObjectDetailsView::Reset

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/Widgets/SObjectDetailsView.h, строка 50 · function

```
void UE::Insights::ObjectProfiler::SObjectDetailsView::Reset()
```

AST · строки 50–50

```
50 Пустое тело функции.
```

<a id="sym-976933"></a>

## UE::Insights::ObjectProfiler::SObjectDetailsView::OnClose

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/Widgets/SObjectDetailsView.h, строка 52 · prototype

```
void UE::Insights::ObjectProfiler::SObjectDetailsView::OnClose()
```

[Разбор связанной реализации](symbols-0977.md#sym-976908)

<a id="sym-976934"></a>

## UE::Insights::ObjectProfiler::SObjectDetailsView::SetAssetInfoProvider

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/Widgets/SObjectDetailsView.h, строка 54 · function

```
void UE::Insights::ObjectProfiler::SObjectDetailsView::SetAssetInfoProvider(TSharedPtr<IAssetInfoProvider> InAssetInfoProvider)
```

AST · строки 54–57

```
56 Записывает в WeakAssetInfoProvider значение InAssetInfoProvider.ToWeakPtr()
```

<a id="sym-976935"></a>

## UE::Insights::ObjectProfiler::SObjectDetailsView::SetTableTreeView

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/Widgets/SObjectDetailsView.h, строка 59 · function

```
void UE::Insights::ObjectProfiler::SObjectDetailsView::SetTableTreeView(TSharedPtr<SObjectTableTreeView> InTableTreeView)
```

AST · строки 59–62

```
61 Записывает в WeakObjectTableTreeView значение InTableTreeView.ToWeakPtr()
```

<a id="sym-976936"></a>

## UE::Insights::ObjectProfiler::SObjectDetailsView::SetSelectedNodes

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/Widgets/SObjectDetailsView.h, строка 64 · prototype

```
void UE::Insights::ObjectProfiler::SObjectDetailsView::SetSelectedNodes(const TArray<TSharedPtr<FTableTreeNode>> & InSelectedNodes)
```

[Разбор связанной реализации](symbols-0977.md#sym-976921)

<a id="sym-976937"></a>

## UE::Insights::ObjectProfiler::SObjectDetailsView::OnGenerateRow

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/Widgets/SObjectDetailsView.h, строка 67 · prototype

```
TSharedRef<ITableRow> UE::Insights::ObjectProfiler::SObjectDetailsView::OnGenerateRow(TSharedPtr<FAssetInfoNode> InItem,const TSharedRef<STableViewBase> & OwnerTable)
```

Реализация для этой записи пока не установлена.

<a id="sym-976938"></a>

## UE::Insights::ObjectProfiler::SObjectDetailsView::GetSelectedObjectDetailedToolTip

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/Widgets/SObjectDetailsView.h, строка 69 · prototype

```
FText UE::Insights::ObjectProfiler::SObjectDetailsView::GetSelectedObjectDetailedToolTip() const
```

[Разбор связанной реализации](symbols-0977.md#sym-976911)

<a id="sym-976939"></a>

## UE::Insights::ObjectProfiler::SObjectDetailsView::GetTitleColor

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/Widgets/SObjectDetailsView.h, строка 71 · prototype

```
FSlateColor UE::Insights::ObjectProfiler::SObjectDetailsView::GetTitleColor() const
```

[Разбор связанной реализации](symbols-0977.md#sym-976912)

<a id="sym-976940"></a>

## UE::Insights::ObjectProfiler::SObjectDetailsView::GetTitleText

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/Widgets/SObjectDetailsView.h, строка 72 · prototype

```
FText UE::Insights::ObjectProfiler::SObjectDetailsView::GetTitleText() const
```

[Разбор связанной реализации](symbols-0977.md#sym-976913)

<a id="sym-976941"></a>

## UE::Insights::ObjectProfiler::SObjectDetailsView::GetTitleToolTipText

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/Widgets/SObjectDetailsView.h, строка 73 · prototype

```
FText UE::Insights::ObjectProfiler::SObjectDetailsView::GetTitleToolTipText() const
```

[Разбор связанной реализации](symbols-0977.md#sym-976914)

<a id="sym-976942"></a>

## UE::Insights::ObjectProfiler::SObjectDetailsView::GetSubTitleText

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/Widgets/SObjectDetailsView.h, строка 75 · prototype

```
FText UE::Insights::ObjectProfiler::SObjectDetailsView::GetSubTitleText() const
```

[Разбор связанной реализации](symbols-0977.md#sym-976915)

<a id="sym-976943"></a>

## UE::Insights::ObjectProfiler::SObjectDetailsView::GetSubTitleToolTipText

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/Widgets/SObjectDetailsView.h, строка 76 · prototype

```
FText UE::Insights::ObjectProfiler::SObjectDetailsView::GetSubTitleToolTipText() const
```

[Разбор связанной реализации](symbols-0977.md#sym-976916)

<a id="sym-976944"></a>

## UE::Insights::ObjectProfiler::SObjectDetailsView::GetThumbnailVisibility

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/Widgets/SObjectDetailsView.h, строка 78 · prototype

```
EVisibility UE::Insights::ObjectProfiler::SObjectDetailsView::GetThumbnailVisibility() const
```

[Разбор связанной реализации](symbols-0977.md#sym-976917)

<a id="sym-976945"></a>

## UE::Insights::ObjectProfiler::SObjectDetailsView::GetThumbnailToolTipText

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/Widgets/SObjectDetailsView.h, строка 79 · prototype

```
FText UE::Insights::ObjectProfiler::SObjectDetailsView::GetThumbnailToolTipText() const
```

[Разбор связанной реализации](symbols-0977.md#sym-976918)

<a id="sym-976946"></a>

## UE::Insights::ObjectProfiler::SObjectDetailsView::GetThumbnail

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/Widgets/SObjectDetailsView.h, строка 80 · prototype

```
const FSlateBrush * UE::Insights::ObjectProfiler::SObjectDetailsView::GetThumbnail() const
```

[Разбор связанной реализации](symbols-0977.md#sym-976919)

<a id="sym-976947"></a>

## UE::Insights::ObjectProfiler::SObjectDetailsView::GetActorsVisibility

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/Widgets/SObjectDetailsView.h, строка 82 · prototype

```
EVisibility UE::Insights::ObjectProfiler::SObjectDetailsView::GetActorsVisibility() const
```

[Разбор связанной реализации](symbols-0977.md#sym-976920)

<a id="sym-976948"></a>

## UE::Insights::ObjectProfiler::SObjectDetailsView::GatherObjectNodesRec

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/Widgets/SObjectDetailsView.h, строка 84 · prototype

```
void UE::Insights::ObjectProfiler::SObjectDetailsView::GatherObjectNodesRec(TSharedPtr<FBaseTreeNode> Node)
```

[Разбор связанной реализации](symbols-0977.md#sym-976926)

<a id="sym-976949"></a>

## UE::Insights::ObjectProfiler::SObjectDetailsView::AddObjectNode

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/Widgets/SObjectDetailsView.h, строка 85 · prototype

```
void UE::Insights::ObjectProfiler::SObjectDetailsView::AddObjectNode(TSharedPtr<FObjectNode> InObjectNode)
```

[Разбор связанной реализации](symbols-0977.md#sym-976927)

<a id="sym-976950"></a>

## UE::Insights::ObjectProfiler::SObjectProfilerToolbar::SObjectProfilerToolbar

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/Widgets/SObjectProfilerToolbar.cpp, строка 27 · function

```
UE::Insights::ObjectProfiler::SObjectProfilerToolbar::SObjectProfilerToolbar()
```

AST · строки 27–29

```
28 Пустое тело функции.
```

<a id="sym-976951"></a>

## UE::Insights::ObjectProfiler::SObjectProfilerToolbar::~SObjectProfilerToolbar

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/Widgets/SObjectProfilerToolbar.cpp, строка 33 · function

```
UE::Insights::ObjectProfiler::SObjectProfilerToolbar::~SObjectProfilerToolbar()
```

AST · строки 33–35

```
34 Пустое тело функции.
```

<a id="sym-976952"></a>

## UE::Insights::ObjectProfiler::SObjectProfilerToolbar::Construct

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/Widgets/SObjectProfilerToolbar.cpp, строка 39 · function

```
void UE::Insights::ObjectProfiler::SObjectProfilerToolbar::Construct(const FArguments & InArgs,const FInsightsMajorTabConfig & Config)
```

AST · строки 39–83

```
41 Объявляет — const FName ToolBarName = FName("ObjectProfiler.MainToolBar");
42 Объявляет — const FName RightSideToolBarName = FName("ObjectProfiler.RightToolBar");
43 Объявляет — const UToolMenus* ToolMenus = UToolMenus::Get();
46 Объявляет — FToolMenuOwnerScoped OwnerScoped(UE_MODULE_NAME);
47 Если (!ToolMenus->IsMenuRegistered(ToolBarName))
49   Объявляет — UToolMenu* MainToolBar = UToolMenus::Get()->RegisterMenu(ToolBarName, NAME_None, EMultiBoxType::SlimHorizontalToolBar);
50   Вызывает MainToolBar->AddSection(FName("Main"))
52 Если (!ToolMenus->IsMenuRegistered(RightSideToolBarName))
54   Объявляет — UToolMenu* RightSideToolBar = UToolMenus::Get()->RegisterMenu(RightSideToolBarName, NAME_None, EMultiBoxType::SlimHorizontalToolBar);
55   Вызывает RightSideToolBar->AddSection(FName("SnapshotInfo"))
59 Объявляет — FToolMenuContext MenuContext(nullptr);
61 Операция — ChildSlot [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .HAlign(HAlign_Fill) .VAlign(VAlign_Center) .FillWidth(1.0) .Padding(0.0f) [ UToolMenus::Get()->GenerateWidget(ToolBarName, MenuContext) ] + SHorizontalBox::Slot() .HAlign(HAlign_Right) .VAlign(VAlign_Center) .AutoWidth() .Padding(0.0f) [ UToolMenus::Get()->GenerateWidget(RightSideToolBarName, MenuContext) ] ]
```

<a id="sym-976953"></a>

## UE::Insights::ObjectProfiler::SObjectProfilerToolbar::SObjectProfilerToolbar

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/Widgets/SObjectProfilerToolbar.h, строка 21 · prototype

```
UE::Insights::ObjectProfiler::SObjectProfilerToolbar::SObjectProfilerToolbar()
```

[Разбор связанной реализации](symbols-0977.md#sym-976950)

Комментарий исходника

```
Default constructor.
```

<a id="sym-976954"></a>

## UE::Insights::ObjectProfiler::SObjectProfilerToolbar::~SObjectProfilerToolbar

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/Widgets/SObjectProfilerToolbar.h, строка 24 · prototype

```
UE::Insights::ObjectProfiler::SObjectProfilerToolbar::~SObjectProfilerToolbar()
```

[Разбор связанной реализации](symbols-0977.md#sym-976951)

Комментарий исходника

```
Virtual destructor.
```

<a id="sym-976955"></a>

## UE::Insights::ObjectProfiler::SObjectProfilerToolbar::SLATE_BEGIN_ARGS

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/Widgets/SObjectProfilerToolbar.h, строка 26 · function

```
UE::Insights::ObjectProfiler::SObjectProfilerToolbar::SLATE_BEGIN_ARGS(SObjectProfilerToolbar)
```

AST · строки 26–26

```
26 Пустое тело функции.
```

<a id="sym-976956"></a>

## UE::Insights::ObjectProfiler::SObjectProfilerToolbar::SLATE_END_ARGS

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/Widgets/SObjectProfilerToolbar.h, строка 27 · prototype

```
UE::Insights::ObjectProfiler::SObjectProfilerToolbar::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-976957"></a>

## UE::Insights::ObjectProfiler::SObjectProfilerWindow::SObjectProfilerWindow

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/Widgets/SObjectProfilerWindow.cpp, строка 37 · function

```
UE::Insights::ObjectProfiler::SObjectProfilerWindow::SObjectProfilerWindow()
```

AST · строки 37–40

```
38 Инициализирует — : SMajorTabWindow(ObjectProfilerTabId)
39 Пустое тело функции.
```

<a id="sym-976958"></a>

## UE::Insights::ObjectProfiler::SObjectProfilerWindow::~SObjectProfilerWindow

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/Widgets/SObjectProfilerWindow.cpp, строка 44 · function

```
UE::Insights::ObjectProfiler::SObjectProfilerWindow::~SObjectProfilerWindow()
```

AST · строки 44–50

```
46 Вызывает CloseAllOpenTabs()
48 Вызывает check(ObjectTableTreeView == nullptr)
49 Вызывает check(ObjectDetailsView == nullptr)
```

<a id="sym-976959"></a>

## UE::Insights::ObjectProfiler::SObjectProfilerWindow::GetAnalyticsEventName

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/Widgets/SObjectProfilerWindow.cpp, строка 54 · function

```
const TCHAR * UE::Insights::ObjectProfiler::SObjectProfilerWindow::GetAnalyticsEventName() const
```

Возвращает результат TEXT с аргументами "Insights.Usage.ObjectProfiler". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 54–57

```
56 Возвращает TEXT("Insights.Usage.ObjectProfiler")
```

<a id="sym-976960"></a>

## UE::Insights::ObjectProfiler::SObjectProfilerWindow::Reset

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/Widgets/SObjectProfilerWindow.cpp, строка 61 · function

```
void UE::Insights::ObjectProfiler::SObjectProfilerWindow::Reset()
```

AST · строки 61–72

```
63 Если (ObjectTableTreeView)
65   Вызывает ObjectTableTreeView->Reset()
68 Если (ObjectDetailsView)
70   Вызывает ObjectDetailsView->Reset()
```

<a id="sym-976961"></a>

## UE::Insights::ObjectProfiler::SObjectProfilerWindow::SetAssetInfoProvider

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/Widgets/SObjectProfilerWindow.cpp, строка 76 · function

```
void UE::Insights::ObjectProfiler::SObjectProfilerWindow::SetAssetInfoProvider(TSharedPtr<IAssetInfoProvider> InAssetInfoProvider)
```

AST · строки 76–92

```
78 Записывает в AssetInfoProvider значение InAssetInfoProvider
80 Если (AssetInfoProvider)
82   Если (ObjectTableTreeView)
84     Вызывает ObjectTableTreeView->SetAssetInfoProvider(AssetInfoProvider)
87   Если (ObjectDetailsView)
89     Вызывает ObjectDetailsView->SetAssetInfoProvider(AssetInfoProvider)
```

<a id="sym-976962"></a>

## UE::Insights::ObjectProfiler::SObjectProfilerWindow::SpawnTab_ObjectTableTreeView

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/Widgets/SObjectProfilerWindow.cpp, строка 97 · function

```
BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION TSharedRef<SDockTab> UE::Insights::ObjectProfiler::SObjectProfilerWindow::SpawnTab_ObjectTableTreeView(const FSpawnTabArgs & Args)
```

AST · строки 97–128

```
99 Вызывает FObjectProfilerManager::Get()->SetObjectTableTreeViewVisible(true)
101 Вызывает check(ObjectTableTreeView == nullptr)
102 Объявляет — const TSharedRef<SDockTab> DockTab = SNew(SDockTab) .ShouldAutosize(false) .TabRole(ETabRole::PanelTab) [ SAssignNew(ObjectTableTreeView, SObjectTableTreeView) ];
108 Вызывает check(ObjectTableTreeView != nullptr)
110 Вызывает ObjectTableTreeView->SetLogListingName(FObjectProfilerManager::Get()->GetLogListingName())
112 Если (AssetInfoProvider)
114   Вызывает ObjectTableTreeView->SetAssetInfoProvider(AssetInfoProvider)
117 Если (ObjectDetailsView)
119   Вызывает ObjectTableTreeView->SetObjectDetailsView(ObjectDetailsView)
124 Вызывает DockTab->SetOnTabClosed(SDockTab::FOnTabClosedCallback::CreateRaw(this, &SObjectProfilerWindow::OnTabClosed_ObjectTableTreeView))
125 Вызывает AddOpenTab(DockTab)
127 Возвращает DockTab
```

<a id="sym-976963"></a>

## UE::Insights::ObjectProfiler::SObjectProfilerWindow::OnTabClosed_ObjectTableTreeView

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/Widgets/SObjectProfilerWindow.cpp, строка 133 · function

```
END_SLATE_FUNCTION_BUILD_OPTIMIZATION void UE::Insights::ObjectProfiler::SObjectProfilerWindow::OnTabClosed_ObjectTableTreeView(TSharedRef<SDockTab> TabBeingClosed)
```

AST · строки 133–143

```
135 Вызывает FObjectProfilerManager::Get()->SetObjectTableTreeViewVisible(false)
137 Если (ObjectTableTreeView)
139   Записывает в ObjectTableTreeView значение nullptr
142 Вызывает RemoveOpenTab(TabBeingClosed)
```

<a id="sym-976964"></a>

## UE::Insights::ObjectProfiler::SObjectProfilerWindow::SpawnTab_ObjectDetailsView

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/Widgets/SObjectProfilerWindow.cpp, строка 148 · function

```
BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION TSharedRef<SDockTab> UE::Insights::ObjectProfiler::SObjectProfilerWindow::SpawnTab_ObjectDetailsView(const FSpawnTabArgs & Args)
```

AST · строки 148–175

```
150 Вызывает FObjectProfilerManager::Get()->SetObjectDetailsViewVisible(true)
152 Вызывает check(ObjectDetailsView == nullptr)
153 Объявляет — const TSharedRef<SDockTab> DockTab = SNew(SDockTab) .ShouldAutosize(false) .TabRole(ETabRole::PanelTab) [ SAssignNew(ObjectDetailsView, SObjectDetailsView) ];
159 Вызывает check(ObjectDetailsView != nullptr)
161 Если (AssetInfoProvider)
163   Вызывает ObjectDetailsView->SetAssetInfoProvider(AssetInfoProvider)
166 Если (ObjectTableTreeView)
168   Вызывает ObjectTableTreeView->SetObjectDetailsView(ObjectDetailsView)
171 Вызывает DockTab->SetOnTabClosed(SDockTab::FOnTabClosedCallback::CreateRaw(this, &SObjectProfilerWindow::OnTabClosed_ObjectDetailsView))
172 Вызывает AddOpenTab(DockTab)
174 Возвращает DockTab
```

<a id="sym-976965"></a>

## UE::Insights::ObjectProfiler::SObjectProfilerWindow::OnTabClosed_ObjectDetailsView

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/Widgets/SObjectProfilerWindow.cpp, строка 180 · function

```
END_SLATE_FUNCTION_BUILD_OPTIMIZATION void UE::Insights::ObjectProfiler::SObjectProfilerWindow::OnTabClosed_ObjectDetailsView(TSharedRef<SDockTab> TabBeingClosed)
```

AST · строки 180–194

```
182 Вызывает FObjectProfilerManager::Get()->SetObjectDetailsViewVisible(false)
184 Если (ObjectDetailsView)
186   Записывает в ObjectDetailsView значение nullptr
188 Если (ObjectTableTreeView)
190   Вызывает ObjectTableTreeView->SetObjectDetailsView(nullptr)
193 Вызывает RemoveOpenTab(TabBeingClosed)
```

<a id="sym-976966"></a>

## UE::Insights::ObjectProfiler::SObjectProfilerWindow::Construct

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/Widgets/SObjectProfilerWindow.cpp, строка 198 · function

```
void UE::Insights::ObjectProfiler::SObjectProfilerWindow::Construct(const FArguments & InArgs,const TSharedRef<SDockTab> & ConstructUnderMajorTab,const TSharedPtr<SWindow> & ConstructUnderWindow)
```

AST · строки 198–207

```
200 Объявляет — TSharedPtr<FObjectProfilerManager> ObjectProfilerManager = FObjectProfilerManager::Get();
201 Вызывает ensure(ObjectProfilerManager.IsValid())
203 Вызывает SetCommandList(ObjectProfilerManager->GetCommandList())
205 Объявляет — SMajorTabWindow::FArguments Args;
206 Вызывает SMajorTabWindow::Construct(Args, ConstructUnderMajorTab, ConstructUnderWindow)
```

<a id="sym-976967"></a>

## UE::Insights::ObjectProfiler::SObjectProfilerWindow::CreateWorkspaceMenuGroup

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/Widgets/SObjectProfilerWindow.cpp, строка 211 · function

```
TSharedRef<FWorkspaceItem> UE::Insights::ObjectProfiler::SObjectProfilerWindow::CreateWorkspaceMenuGroup()
```

AST · строки 211–214

```
213 Возвращает GetTabManager()->AddLocalWorkspaceMenuCategory(LOCTEXT("ObjectProfilerMenuGroupName", "Object Insights"))
```

<a id="sym-976968"></a>

## UE::Insights::ObjectProfiler::SObjectProfilerWindow::RegisterTabSpawners

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/Widgets/SObjectProfilerWindow.cpp, строка 218 · function

```
void UE::Insights::ObjectProfiler::SObjectProfilerWindow::RegisterTabSpawners()
```

AST · строки 218–249

```
220 Объявляет — auto TabManagerPtr = GetTabManager();
221 Вызывает check(TabManagerPtr.IsValid())
222 Объявляет — FTabManager& TabManagerRef = *TabManagerPtr.Get();
224 Вызывает check(GetWorkspaceMenuGroup().IsValid())
225 Объявляет — const TSharedRef<FWorkspaceItem> Group = GetWorkspaceMenuGroup().ToSharedRef();
227 Объявляет — IUnrealInsightsModule& InsightsModule = FModuleManager::LoadModuleChecked<IUnrealInsightsModule>("TraceInsights");
228 Объявляет — const FInsightsMajorTabConfig& Config = InsightsModule.FindMajorTabConfig(ObjectProfilerTabId);
230 Если (Config.ShouldRegisterMinorTab(FObjectProfilerTabs::ObjectTableTreeViewId))
232   Вызывает TabManagerRef.RegisterTabSpawner(FObjectProfilerTabs::ObjectTableTreeViewId, FOnSpawnTab::CreateRaw(this, &SObjectProfilerWindow::SpawnTab_ObjectTableTreeView)) .SetDisplayName(LOCTEXT("ObjectTableTreeViewTabTitle", "Objects")) .SetIcon(FSlateIcon(FInsightsStyle::GetStyleSetName(), "Icons.ObjectTableTreeView")) .SetTooltipText(LOCTEXT("ObjectTableTreeViewTabToolTip", "Opens the Objects table/tree view.")) .SetGroup(Group)
240 Если (Config.ShouldRegisterMinorTab(FObjectProfilerTabs::ObjectDetailsViewId))
242   Вызывает TabManagerRef.RegisterTabSpawner(FObjectProfilerTabs::ObjectDetailsViewId, FOnSpawnTab::CreateRaw(this, &SObjectProfilerWindow::SpawnTab_ObjectDetailsView)) .SetDisplayName(LOCTEXT("ObjectDetailsViewTabTitle", "Object Details")) .SetIcon(FSlateIcon(FInsightsStyle::GetStyleSetName(), "Icons.ObjectDetailsView")) .SetTooltipText(LOCTEXT("ObjectDetailsViewTabToolTip", "Opens the Object Details panel.")) .SetGroup(Group)
```

<a id="sym-976969"></a>

## UE::Insights::ObjectProfiler::SObjectProfilerWindow::CreateDefaultTabLayout

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/Widgets/SObjectProfilerWindow.cpp, строка 254 · function

```
BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION TSharedRef<FTabManager::FLayout> UE::Insights::ObjectProfiler::SObjectProfilerWindow::CreateDefaultTabLayout() const
```

AST · строки 254–276

```
256 Возвращает FTabManager::NewLayout("InsightsObjectProfilerLayout_v1.0") ->AddArea ( FTabManager::NewPrimaryArea() ->SetOrientation(Orient_Horizontal) ->Split ( FTabManager::NewStack() ->SetSizeCoefficient(0.65f) ->SetHideTabWell(true) ->AddTab(FObjectProfilerTabs::ObjectTableTreeViewId, ETabState::OpenedTab) ) ->Split ( FTabManager::NewStack() ->SetSizeCoefficient(0.35f) ->SetHideTabWell(true) ->AddTab(FObjectProfilerTabs::ObjectDetailsViewId, ETabState::OpenedTab) ) )
```

<a id="sym-976970"></a>

## UE::Insights::ObjectProfiler::SObjectProfilerWindow::CreateToolbar

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/Widgets/SObjectProfilerWindow.cpp, строка 281 · function

```
END_SLATE_FUNCTION_BUILD_OPTIMIZATION TSharedRef<SWidget> UE::Insights::ObjectProfiler::SObjectProfilerWindow::CreateToolbar(TSharedPtr<FExtender> Extender)
```

AST · строки 281–343

```
283 Объявляет — IUnrealInsightsModule& InsightsModule = FModuleManager::LoadModuleChecked<IUnrealInsightsModule>("TraceInsights");
284 Объявляет — const FInsightsMajorTabConfig& Config = InsightsModule.FindMajorTabConfig(ObjectProfilerTabId);
286 Ветка препроцессора — #if 0 // debug code
287   Объявляет — auto Segment1 = MakeShared<FCustomBarGraphSegment>();
288   Записывает в Segment1->Size значение 50.0
289   Записывает в Segment1->Text значение LOCTEXT("Segment1", "Textures")
290   Записывает в Segment1->ToolTipText значение LOCTEXT("Segment1_TT", "Textures...")
291   Записывает в Segment1->Color значение FLinearColor(0.4f, 0.0f, 0.1f, 1.0f)
292   Записывает в Segment1->TextColor значение FLinearColor(1.0f, 1.0f, 1.0f, 1.0f)
293   Вызывает Segments.Add(Segment1)
295   Объявляет — auto Segment2 = MakeShared<FCustomBarGraphSegment>();
296   Записывает в Segment2->Size значение 30.0
297   Записывает в Segment2->Text значение LOCTEXT("Segment2", "Materials")
298   Записывает в Segment2->ToolTipText значение LOCTEXT("Segment2_TT", "Materials...")
299   Записывает в Segment2->Color значение FLinearColor(0.0f, 0.2f, 0.0f, 1.0f)
300   Записывает в Segment2->TextColor значение FLinearColor(1.0f, 1.0f, 1.0f, 1.0f)
301   Вызывает Segments.Add(Segment2)
303   Объявляет — auto Segment3 = MakeShared<FCustomBarGraphSegment>();
304   Записывает в Segment3->Size значение 20.0
305   Записывает в Segment3->Text значение LOCTEXT("Segment3_Verse", "Verse")
306   Записывает в Segment3->ToolTipText значение LOCTEXT("Segment3_TT", "Verse objects")
307   Записывает в Segment3->Color значение FLinearColor(0.1f, 0.0f, 0.4f, 1.0f)
308   Записывает в Segment3->TextColor значение FLinearColor(1.0f, 1.0f, 1.0f, 1.0f)
309   Вызывает Segments.Add(Segment3)
312 Возвращает SNew(SBorder) .BorderImage(FAppStyle::Get().GetBrush("WhiteBrush")) .BorderBackgroundColor(FLinearColor(0.014f, 0.014f, 0.014f, 1.0f)) [ SNew(SVerticalBox) + SVerticalBox::Slot() .Padding(FMargin(4.0f, 4.0f, 4.0f, 0.0f)) .AutoHeight() [ SNew(SObjectProfilerToolbar, Config) ] + SVerticalBox::Slot() .Padding(FMargin(4.0f, 4.0f, 4.0f, 0.0f)) [ SNew(STextBlock) .Text(LOCTEXT("SegmentedBarGraphTitle", "Estimated Memory Breakdown")) ] + SVerticalBox::Slot() .Padding(FMargin(4.0f, 2.0f, 4.0f, 4.0f)) [ SNew(SBox) .HeightOverride(22.0f) [ SAssignNew(SegmentedBarGraph, SSegmentedBarGraph) .SegmentsSource(&Segments) ] ] ]
```

<a id="sym-976971"></a>

## UE::Insights::ObjectProfiler::SObjectProfilerWindow::Tick

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/Widgets/SObjectProfilerWindow.cpp, строка 347 · function

```
void UE::Insights::ObjectProfiler::SObjectProfilerWindow::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 347–360

```
349 Объявляет — TArray<IObjectProfilerExtender*> Extenders = IModularFeatures::Get().GetModularFeatureImplementations<IObjectProfilerExtender>(ObjectProfilerExtenderFeatureName);
350 Перебор — for (IObjectProfilerExtender* Extender : Extenders)
352   Если (Extender)
354     Объявляет — FObjectProfilerExtenderTickParams Params(FInsightsManager::Get()->GetSession().Get());
355     Записывает в Params.CurrentTime значение InCurrentTime
356     Записывает в Params.DeltaTime значение InDeltaTime
357     Вызывает Extender->Tick(Params)
```

<a id="sym-976972"></a>

## UE::Insights::ObjectProfiler::FCustomBarGraphSegment::FCustomBarGraphSegment

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/Widgets/SObjectProfilerWindow.h, строка 43 · function

```
UE::Insights::ObjectProfiler::FCustomBarGraphSegment::FCustomBarGraphSegment()
```

AST · строки 43–43

```
43 Пустое тело функции.
```

<a id="sym-976973"></a>

## UE::Insights::ObjectProfiler::FCustomBarGraphSegment::~FCustomBarGraphSegment

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/Widgets/SObjectProfilerWindow.h, строка 44 · function

```
UE::Insights::ObjectProfiler::FCustomBarGraphSegment::~FCustomBarGraphSegment()
```

AST · строки 44–44

```
44 Пустое тело функции.
```

<a id="sym-976974"></a>

## UE::Insights::ObjectProfiler::FCustomBarGraphSegment::GetSize

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/Widgets/SObjectProfilerWindow.h, строка 46 · function

```
double UE::Insights::ObjectProfiler::FCustomBarGraphSegment::GetSize() const
```

AST · строки 46–46

```
46 Возвращает Size
```

<a id="sym-976975"></a>

## UE::Insights::ObjectProfiler::FCustomBarGraphSegment::GetText

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/Widgets/SObjectProfilerWindow.h, строка 47 · function

```
FText UE::Insights::ObjectProfiler::FCustomBarGraphSegment::GetText() const
```

AST · строки 47–47

```
47 Возвращает Text
```

<a id="sym-976976"></a>

## UE::Insights::ObjectProfiler::FCustomBarGraphSegment::GetToolTipText

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/Widgets/SObjectProfilerWindow.h, строка 48 · function

```
FText UE::Insights::ObjectProfiler::FCustomBarGraphSegment::GetToolTipText() const
```

AST · строки 48–48

```
48 Возвращает ToolTipText
```

<a id="sym-976977"></a>

## UE::Insights::ObjectProfiler::FCustomBarGraphSegment::GetColor

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/Widgets/SObjectProfilerWindow.h, строка 49 · function

```
FLinearColor UE::Insights::ObjectProfiler::FCustomBarGraphSegment::GetColor() const
```

AST · строки 49–49

```
49 Возвращает Color
```

<a id="sym-976978"></a>

## UE::Insights::ObjectProfiler::FCustomBarGraphSegment::GetTextColor

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/Widgets/SObjectProfilerWindow.h, строка 50 · function

```
FLinearColor UE::Insights::ObjectProfiler::FCustomBarGraphSegment::GetTextColor() const
```

AST · строки 50–50

```
50 Возвращает TextColor
```

<a id="sym-976979"></a>

## UE::Insights::ObjectProfiler::SObjectProfilerWindow::SObjectProfilerWindow

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/Widgets/SObjectProfilerWindow.h, строка 68 · prototype

```
UE::Insights::ObjectProfiler::SObjectProfilerWindow::SObjectProfilerWindow()
```

[Разбор связанной реализации](symbols-0977.md#sym-976957)

Комментарий исходника

```
Default constructor.
```

<a id="sym-976980"></a>

## UE::Insights::ObjectProfiler::SObjectProfilerWindow::~SObjectProfilerWindow

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/Widgets/SObjectProfilerWindow.h, строка 71 · prototype

```
UE::Insights::ObjectProfiler::SObjectProfilerWindow::~SObjectProfilerWindow()
```

[Разбор связанной реализации](symbols-0977.md#sym-976958)

Комментарий исходника

```
Virtual destructor.
```

<a id="sym-976981"></a>

## UE::Insights::ObjectProfiler::SObjectProfilerWindow::SLATE_BEGIN_ARGS

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/Widgets/SObjectProfilerWindow.h, строка 73 · function

```
UE::Insights::ObjectProfiler::SObjectProfilerWindow::SLATE_BEGIN_ARGS(SObjectProfilerWindow)
```

AST · строки 73–73

```
73 Пустое тело функции.
```

<a id="sym-976982"></a>

## UE::Insights::ObjectProfiler::SObjectProfilerWindow::SLATE_END_ARGS

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/Widgets/SObjectProfilerWindow.h, строка 74 · prototype

```
UE::Insights::ObjectProfiler::SObjectProfilerWindow::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-976983"></a>

## UE::Insights::ObjectProfiler::SObjectProfilerWindow::Construct

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/Widgets/SObjectProfilerWindow.h, строка 79 · prototype

```
void UE::Insights::ObjectProfiler::SObjectProfilerWindow::Construct(const FArguments & InArgs,const TSharedRef<SDockTab> & ConstructUnderMajorTab,const TSharedPtr<SWindow> & ConstructUnderWindow)
```

[Разбор связанной реализации](symbols-0977.md#sym-976966)

Комментарий исходника

```
Constructs this widget.
```

<a id="sym-976984"></a>

## UE::Insights::ObjectProfiler::SObjectProfilerWindow::SetAssetInfoProvider

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/Widgets/SObjectProfilerWindow.h, строка 81 · prototype

```
void UE::Insights::ObjectProfiler::SObjectProfilerWindow::SetAssetInfoProvider(TSharedPtr<IAssetInfoProvider> InAssetInfoProvider)
```

[Разбор связанной реализации](symbols-0977.md#sym-976961)

<a id="sym-976985"></a>

## UE::Insights::ObjectProfiler::SObjectProfilerWindow::GetObjectTableTreeView

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/Widgets/SObjectProfilerWindow.h, строка 83 · function

```
TSharedPtr<SObjectTableTreeView> UE::Insights::ObjectProfiler::SObjectProfilerWindow::GetObjectTableTreeView() const
```

AST · строки 83–83

```
83 Возвращает ObjectTableTreeView
```

<a id="sym-976986"></a>

## UE::Insights::ObjectProfiler::SObjectProfilerWindow::GetObjectDetailsView

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/Widgets/SObjectProfilerWindow.h, строка 84 · function

```
TSharedPtr<SObjectDetailsView> UE::Insights::ObjectProfiler::SObjectProfilerWindow::GetObjectDetailsView() const
```

AST · строки 84–84

```
84 Возвращает ObjectDetailsView
```

<a id="sym-976987"></a>

## UE::Insights::ObjectProfiler::SObjectProfilerWindow::ShowHideSegmentedBarGraph

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/Widgets/SObjectProfilerWindow.h, строка 86 · function

```
void UE::Insights::ObjectProfiler::SObjectProfilerWindow::ShowHideSegmentedBarGraph(bool bOnOff)
```

AST · строки 86–86

```
86 Пустое тело функции.
```

<a id="sym-976988"></a>

## UE::Insights::ObjectProfiler::SObjectProfilerWindow::GetSegments

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/Widgets/SObjectProfilerWindow.h, строка 88 · function

```
TArray<TSharedPtr<IBarGraphSegment>> & UE::Insights::ObjectProfiler::SObjectProfilerWindow::GetSegments()
```

Границы Ctags · строки 88–88

```
88 Возвращает Segments
```

<a id="sym-976989"></a>

## UE::Insights::ObjectProfiler::SObjectProfilerWindow::GetSegments

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/Widgets/SObjectProfilerWindow.h, строка 89 · function

```
const TArray<TSharedPtr<IBarGraphSegment>> & UE::Insights::ObjectProfiler::SObjectProfilerWindow::GetSegments() const
```

Границы Ctags · строки 89–89

```
89 Возвращает Segments
```

<a id="sym-976990"></a>

## UE::Insights::ObjectProfiler::SObjectProfilerWindow::GetSegmentedBarGraph

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/Widgets/SObjectProfilerWindow.h, строка 90 · function

```
TSharedPtr<SSegmentedBarGraph> UE::Insights::ObjectProfiler::SObjectProfilerWindow::GetSegmentedBarGraph() const
```

AST · строки 90–90

```
90 Возвращает SegmentedBarGraph
```

<a id="sym-976991"></a>

## UE::Insights::ObjectProfiler::SObjectProfilerWindow::GetLogListingName

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/Widgets/SObjectProfilerWindow.h, строка 92 · function

```
const FName & UE::Insights::ObjectProfiler::SObjectProfilerWindow::GetLogListingName() const
```

Границы Ctags · строки 92–92

```
92 Возвращает LogListingName
```

<a id="sym-976992"></a>

## UE::Insights::ObjectProfiler::SObjectProfilerWindow::GetWidget

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/Widgets/SObjectProfilerWindow.h, строка 94 · function

```
TSharedRef<SWidget> UE::Insights::ObjectProfiler::SObjectProfilerWindow::GetWidget()
```

Возвращает результат SharedThis с аргументами this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 94–94

```
94 Возвращает SharedThis(this)
```

<a id="sym-976993"></a>

## UE::Insights::ObjectProfiler::SObjectProfilerWindow::Tick

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/Widgets/SObjectProfilerWindow.h, строка 96 · prototype

```
void UE::Insights::ObjectProfiler::SObjectProfilerWindow::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-0977.md#sym-976971)

<a id="sym-976994"></a>

## UE::Insights::ObjectProfiler::SObjectProfilerWindow::GetAnalyticsEventName

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/Widgets/SObjectProfilerWindow.h, строка 99 · prototype

```
const TCHAR * UE::Insights::ObjectProfiler::SObjectProfilerWindow::GetAnalyticsEventName() const
```

[Разбор связанной реализации](symbols-0977.md#sym-976959)

<a id="sym-976995"></a>

## UE::Insights::ObjectProfiler::SObjectProfilerWindow::CreateWorkspaceMenuGroup

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/Widgets/SObjectProfilerWindow.h, строка 100 · prototype

```
TSharedRef<FWorkspaceItem> UE::Insights::ObjectProfiler::SObjectProfilerWindow::CreateWorkspaceMenuGroup()
```

[Разбор связанной реализации](symbols-0977.md#sym-976967)

<a id="sym-976996"></a>

## UE::Insights::ObjectProfiler::SObjectProfilerWindow::RegisterTabSpawners

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/Widgets/SObjectProfilerWindow.h, строка 101 · prototype

```
void UE::Insights::ObjectProfiler::SObjectProfilerWindow::RegisterTabSpawners()
```

[Разбор связанной реализации](symbols-0977.md#sym-976968)

<a id="sym-976997"></a>

## UE::Insights::ObjectProfiler::SObjectProfilerWindow::CreateDefaultTabLayout

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/Widgets/SObjectProfilerWindow.h, строка 102 · prototype

```
TSharedRef<FTabManager::FLayout> UE::Insights::ObjectProfiler::SObjectProfilerWindow::CreateDefaultTabLayout() const
```

Реализация для этой записи пока не установлена.

<a id="sym-976998"></a>

## UE::Insights::ObjectProfiler::SObjectProfilerWindow::CreateToolbar

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/Widgets/SObjectProfilerWindow.h, строка 103 · prototype

```
TSharedRef<SWidget> UE::Insights::ObjectProfiler::SObjectProfilerWindow::CreateToolbar(TSharedPtr<FExtender> Extender)
```

Реализация для этой записи пока не установлена.

<a id="sym-976999"></a>

## UE::Insights::ObjectProfiler::SObjectProfilerWindow::SpawnTab_ObjectTableTreeView

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/Widgets/SObjectProfilerWindow.h, строка 106 · prototype

```
TSharedRef<SDockTab> UE::Insights::ObjectProfiler::SObjectProfilerWindow::SpawnTab_ObjectTableTreeView(const FSpawnTabArgs & Args)
```

Реализация для этой записи пока не установлена.

<a id="sym-977000"></a>

## UE::Insights::ObjectProfiler::SObjectProfilerWindow::OnTabClosed_ObjectTableTreeView

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/Widgets/SObjectProfilerWindow.h, строка 107 · prototype

```
void UE::Insights::ObjectProfiler::SObjectProfilerWindow::OnTabClosed_ObjectTableTreeView(TSharedRef<SDockTab> TabBeingClosed)
```

Реализация для этой записи пока не установлена.

