# Записи 979001–980000

[По модулям](README.md) · [Предыдущий том](symbols-0979.md) · [Следующий том](symbols-0981.md)

<a id="sym-979001"></a>

## UE::Insights::TimingProfiler::FStatsNode::UpdateAggregatedStatsInt64FromDouble

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/StatsNode.h, строка 234 · prototype

```
void UE::Insights::TimingProfiler::FStatsNode::UpdateAggregatedStatsInt64FromDouble()
```

[Разбор связанной реализации](symbols-0979.md#sym-978968)

<a id="sym-979002"></a>

## UE::Insights::TimingProfiler::FStatsNode::UpdateAggregatedStatsDoubleFromInt64

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/StatsNode.h, строка 235 · prototype

```
void UE::Insights::TimingProfiler::FStatsNode::UpdateAggregatedStatsDoubleFromInt64()
```

[Разбор связанной реализации](symbols-0979.md#sym-978969)

<a id="sym-979003"></a>

## UE::Insights::TimingProfiler::FStatsNode::FormatAggregatedStatsValue

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/StatsNode.h, строка 237 · prototype

```
const FText UE::Insights::TimingProfiler::FStatsNode::FormatAggregatedStatsValue(double ValueDbl,int64 ValueInt,bool bForTooltip=false) const
```

[Разбор связанной реализации](symbols-0979.md#sym-978970)

<a id="sym-979004"></a>

## UE::Insights::TimingProfiler::FStatsNode::GetTextForAggregatedStatsSum

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/StatsNode.h, строка 239 · prototype

```
const FText UE::Insights::TimingProfiler::FStatsNode::GetTextForAggregatedStatsSum(bool bForTooltip=false) const
```

[Разбор связанной реализации](symbols-0979.md#sym-978971)

<a id="sym-979005"></a>

## UE::Insights::TimingProfiler::FStatsNode::GetTextForAggregatedStatsMin

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/StatsNode.h, строка 240 · prototype

```
const FText UE::Insights::TimingProfiler::FStatsNode::GetTextForAggregatedStatsMin(bool bForTooltip=false) const
```

[Разбор связанной реализации](symbols-0979.md#sym-978972)

<a id="sym-979006"></a>

## UE::Insights::TimingProfiler::FStatsNode::GetTextForAggregatedStatsMax

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/StatsNode.h, строка 241 · prototype

```
const FText UE::Insights::TimingProfiler::FStatsNode::GetTextForAggregatedStatsMax(bool bForTooltip=false) const
```

[Разбор связанной реализации](symbols-0979.md#sym-978973)

<a id="sym-979007"></a>

## UE::Insights::TimingProfiler::FStatsNode::GetTextForAggregatedStatsAverage

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/StatsNode.h, строка 242 · prototype

```
const FText UE::Insights::TimingProfiler::FStatsNode::GetTextForAggregatedStatsAverage(bool bForTooltip=false) const
```

[Разбор связанной реализации](symbols-0979.md#sym-978974)

<a id="sym-979008"></a>

## UE::Insights::TimingProfiler::FStatsNode::GetTextForAggregatedStatsMedian

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/StatsNode.h, строка 243 · prototype

```
const FText UE::Insights::TimingProfiler::FStatsNode::GetTextForAggregatedStatsMedian(bool bForTooltip=false) const
```

[Разбор связанной реализации](symbols-0979.md#sym-978975)

<a id="sym-979009"></a>

## UE::Insights::TimingProfiler::FStatsNode::GetTextForAggregatedStatsLowerQuartile

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/StatsNode.h, строка 244 · prototype

```
const FText UE::Insights::TimingProfiler::FStatsNode::GetTextForAggregatedStatsLowerQuartile(bool bForTooltip=false) const
```

[Разбор связанной реализации](symbols-0979.md#sym-978976)

<a id="sym-979010"></a>

## UE::Insights::TimingProfiler::FStatsNode::GetTextForAggregatedStatsUpperQuartile

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/StatsNode.h, строка 245 · prototype

```
const FText UE::Insights::TimingProfiler::FStatsNode::GetTextForAggregatedStatsUpperQuartile(bool bForTooltip=false) const
```

[Разбор связанной реализации](symbols-0979.md#sym-978977)

<a id="sym-979011"></a>

## UE::Insights::TimingProfiler::FStatsNode::GetTextForAggregatedStatsDiff

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/StatsNode.h, строка 246 · prototype

```
const FText UE::Insights::TimingProfiler::FStatsNode::GetTextForAggregatedStatsDiff(bool bForTooltip=false) const
```

[Разбор связанной реализации](symbols-0979.md#sym-978978)

<a id="sym-979012"></a>

## UE::Insights::TimingProfiler::StatsNodeTypeHelper::ToText

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/StatsNodeHelper.cpp, строка 17 · function

```
FText UE::Insights::TimingProfiler::StatsNodeTypeHelper::ToText(const EStatsNodeType NodeType)
```

AST · строки 17–27

```
19 Операция — static_assert(static_cast<int>(EStatsNodeType::InvalidOrMax) == 3, "Not all cases are handled in switch below!?");
20 Выбор ветви — switch (NodeType)
22   Ветка EStatsNodeType::Counter
22     Возвращает LOCTEXT("Stats_Name_Counter", "Counter")
23   Ветка EStatsNodeType::Stat
23     Возвращает LOCTEXT("Stats_Name_Stat", "Stat")
24   Ветка EStatsNodeType::Group
24     Возвращает LOCTEXT("Stats_Name_Group", "Group")
25   Ветка default
25     Возвращает LOCTEXT("InvalidOrMax", "InvalidOrMax")
```

<a id="sym-979013"></a>

## UE::Insights::TimingProfiler::StatsNodeTypeHelper::ToDescription

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/StatsNodeHelper.cpp, строка 31 · function

```
FText UE::Insights::TimingProfiler::StatsNodeTypeHelper::ToDescription(const EStatsNodeType NodeType)
```

AST · строки 31–41

```
33 Операция — static_assert(static_cast<int>(EStatsNodeType::InvalidOrMax) == 3, "Not all cases are handled in switch below!?");
34 Выбор ветви — switch (NodeType)
36   Ветка EStatsNodeType::Counter
36     Возвращает LOCTEXT("Stats_Desc_Counter", "Counter node")
37   Ветка EStatsNodeType::Stat
37     Возвращает LOCTEXT("Stats_Desc_Stat", "Stat node")
38   Ветка EStatsNodeType::Group
38     Возвращает LOCTEXT("Stats_Desc_Group", "Group node")
39   Ветка default
39     Возвращает LOCTEXT("InvalidOrMax", "InvalidOrMax")
```

<a id="sym-979014"></a>

## UE::Insights::TimingProfiler::StatsNodeTypeHelper::GetIconForGroup

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/StatsNodeHelper.cpp, строка 45 · function

```
const FSlateBrush * UE::Insights::TimingProfiler::StatsNodeTypeHelper::GetIconForGroup()
```

Возвращает результат FInsightsStyle::GetBrush с аргументами "Icons.Group.TreeItem". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 45–48

```
47 Возвращает FInsightsStyle::GetBrush("Icons.Group.TreeItem")
```

<a id="sym-979015"></a>

## UE::Insights::TimingProfiler::StatsNodeTypeHelper::GetIcon

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/StatsNodeHelper.cpp, строка 52 · function

```
const FSlateBrush * UE::Insights::TimingProfiler::StatsNodeTypeHelper::GetIcon(const EStatsNodeType NodeType)
```

AST · строки 52–62

```
54 Операция — static_assert(static_cast<int>(EStatsNodeType::InvalidOrMax) == 3, "Not all cases are handled in switch below!?");
55 Выбор ветви — switch (NodeType)
57   Ветка EStatsNodeType::Counter
57     Возвращает FInsightsStyle::GetBrush("Icons.Counter.TreeItem")
58   Ветка EStatsNodeType::Stat
58     Возвращает FInsightsStyle::GetBrush("Icons.StatCounter.TreeItem")
59   Ветка EStatsNodeType::Group
59     Возвращает FInsightsStyle::GetBrush("Icons.Group.TreeItem")
60   Ветка default
60     Возвращает nullptr
```

<a id="sym-979016"></a>

## UE::Insights::TimingProfiler::StatsNodeDataTypeHelper::ToText

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/StatsNodeHelper.cpp, строка 68 · function

```
FText UE::Insights::TimingProfiler::StatsNodeDataTypeHelper::ToText(const EStatsNodeDataType DataType)
```

AST · строки 68–78

```
70 Операция — static_assert(static_cast<int>(EStatsNodeDataType::InvalidOrMax) == 3, "Not all cases are handled in switch below!?");
71 Выбор ветви — switch (DataType)
73   Ветка EStatsNodeDataType::Double
73     Возвращает LOCTEXT("Stats_Name_Double", "Double")
74   Ветка EStatsNodeDataType::Int64
74     Возвращает LOCTEXT("Stats_Name_Int64", "Int64")
75   Ветка EStatsNodeDataType::Undefined
75     Возвращает LOCTEXT("Stats_Name_Undefined", "Undefined")
76   Ветка default
76     Возвращает LOCTEXT("InvalidOrMax", "InvalidOrMax")
```

<a id="sym-979017"></a>

## UE::Insights::TimingProfiler::StatsNodeDataTypeHelper::ToDescription

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/StatsNodeHelper.cpp, строка 82 · function

```
FText UE::Insights::TimingProfiler::StatsNodeDataTypeHelper::ToDescription(const EStatsNodeDataType DataType)
```

AST · строки 82–92

```
84 Операция — static_assert(static_cast<int>(EStatsNodeDataType::InvalidOrMax) == 3, "Not all cases are handled in switch below!?");
85 Выбор ветви — switch (DataType)
87   Ветка EStatsNodeDataType::Double
87     Возвращает LOCTEXT("Stats_Desc_Double", "Data type for counter values is Double.")
88   Ветка EStatsNodeDataType::Int64
88     Возвращает LOCTEXT("Stats_Desc_Int64", "Data type for counter values is Int64.")
89   Ветка EStatsNodeDataType::Undefined
89     Возвращает LOCTEXT("Stats_Desc_Undefined", "Data type for counter values is undefined (ex.: a mix of Double and Int64).")
90   Ветка default
90     Возвращает LOCTEXT("InvalidOrMax", "InvalidOrMax")
```

<a id="sym-979018"></a>

## UE::Insights::TimingProfiler::StatsNodeDataTypeHelper::GetIcon

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/StatsNodeHelper.cpp, строка 96 · function

```
const FSlateBrush * UE::Insights::TimingProfiler::StatsNodeDataTypeHelper::GetIcon(const EStatsNodeDataType DataType)
```

AST · строки 96–106

```
98 Операция — static_assert(static_cast<int>(EStatsNodeDataType::InvalidOrMax) == 3, "Not all cases are handled in switch below!?");
99 Выбор ветви — switch (DataType)
101   Ветка EStatsNodeDataType::Double
101     Возвращает FInsightsStyle::GetBrush("Icons.DataTypeDouble.TreeItem")
102   Ветка EStatsNodeDataType::Int64
102     Возвращает FInsightsStyle::GetBrush("Icons.DataTypeInt64.TreeItem")
103   Ветка EStatsNodeDataType::Undefined
103     Возвращает FInsightsStyle::GetBrush("Icons.Leaf.TreeItem")
104   Ветка default
104     Возвращает nullptr
```

<a id="sym-979019"></a>

## UE::Insights::TimingProfiler::StatsNodeGroupingHelper::ToText

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/StatsNodeHelper.cpp, строка 112 · function

```
FText UE::Insights::TimingProfiler::StatsNodeGroupingHelper::ToText(const EStatsGroupingMode GroupingMode)
```

AST · строки 112–125

```
114 Операция — static_assert(static_cast<int>(EStatsGroupingMode::InvalidOrMax) == 6, "Not all cases are handled in switch below!?");
115 Выбор ветви — switch (GroupingMode)
117   Ветка EStatsGroupingMode::Flat
117     Возвращает LOCTEXT("Grouping_Name_Flat", "Flat")
118   Ветка EStatsGroupingMode::ByName
118     Возвращает LOCTEXT("Grouping_Name_ByName", "Stats Name")
119   Ветка EStatsGroupingMode::ByMetaGroupName
119     Возвращает LOCTEXT("Grouping_Name_MetaGroupName", "Meta Group Name")
120   Ветка EStatsGroupingMode::ByType
120     Возвращает LOCTEXT("Grouping_Name_Type", "Counter Type")
121   Ветка EStatsGroupingMode::ByDataType
121     Возвращает LOCTEXT("Grouping_Name_DataType", "Data Type")
122   Ветка EStatsGroupingMode::ByCount
122     Возвращает LOCTEXT("Grouping_Name_Count", "Count")
123   Ветка default
123     Возвращает LOCTEXT("InvalidOrMax", "InvalidOrMax")
```

<a id="sym-979020"></a>

## UE::Insights::TimingProfiler::StatsNodeGroupingHelper::ToDescription

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/StatsNodeHelper.cpp, строка 129 · function

```
FText UE::Insights::TimingProfiler::StatsNodeGroupingHelper::ToDescription(const EStatsGroupingMode GroupingMode)
```

AST · строки 129–142

```
131 Операция — static_assert(static_cast<int>(EStatsGroupingMode::InvalidOrMax) == 6, "Not all cases are handled in switch below!?");
132 Выбор ветви — switch (GroupingMode)
134   Ветка EStatsGroupingMode::Flat
134     Возвращает LOCTEXT("Grouping_Desc_Flat", "Creates a single group. Includes all counters.")
135   Ветка EStatsGroupingMode::ByName
135     Возвращает LOCTEXT("Grouping_Desc_ByName", "Creates one group for one letter.")
136   Ветка EStatsGroupingMode::ByMetaGroupName
136     Возвращает LOCTEXT("Grouping_Desc_MetaGroupName", "Creates groups based on metadata group names of counters.")
137   Ветка EStatsGroupingMode::ByType
137     Возвращает LOCTEXT("Grouping_Desc_Type", "Creates one group for each counter type.")
138   Ветка EStatsGroupingMode::ByDataType
138     Возвращает LOCTEXT("Grouping_Desc_DataType", "Creates one group for each data type.")
139   Ветка EStatsGroupingMode::ByCount
139     Возвращает LOCTEXT("Grouping_Desc_Count", "Creates one group for each logarithmic range ie. 0, [1 .. 10), [10 .. 100), [100 .. 1K), etc.")
140   Ветка default
140     Возвращает LOCTEXT("InvalidOrMax", "InvalidOrMax")
```

<a id="sym-979021"></a>

## UE::Insights::TimingProfiler::StatsNodeTypeHelper::ToText

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/StatsNodeHelper.h, строка 26 · prototype

```
FText UE::Insights::TimingProfiler::StatsNodeTypeHelper::ToText(const EStatsNodeType Type)
```

[Разбор связанной реализации](symbols-0980.md#sym-979012)

Комментарий исходника

```
@param Type - The value to get the text for.

@return text representation of the specified EStatsNodeType value.
```

<a id="sym-979022"></a>

## UE::Insights::TimingProfiler::StatsNodeTypeHelper::ToDescription

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/StatsNodeHelper.h, строка 33 · prototype

```
FText UE::Insights::TimingProfiler::StatsNodeTypeHelper::ToDescription(const EStatsNodeType Type)
```

[Разбор связанной реализации](symbols-0980.md#sym-979013)

Комментарий исходника

```
@param Type - The value to get the text for.

@return text representation with more detailed explanation of the specified EStatsNodeType value.
```

<a id="sym-979023"></a>

## UE::Insights::TimingProfiler::StatsNodeTypeHelper::GetIconForGroup

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/StatsNodeHelper.h, строка 35 · prototype

```
const FSlateBrush * UE::Insights::TimingProfiler::StatsNodeTypeHelper::GetIconForGroup()
```

[Разбор связанной реализации](symbols-0980.md#sym-979014)

<a id="sym-979024"></a>

## UE::Insights::TimingProfiler::StatsNodeTypeHelper::GetIcon

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/StatsNodeHelper.h, строка 36 · prototype

```
const FSlateBrush * UE::Insights::TimingProfiler::StatsNodeTypeHelper::GetIcon(const EStatsNodeType Type)
```

[Разбор связанной реализации](symbols-0980.md#sym-979015)

<a id="sym-979025"></a>

## UE::Insights::TimingProfiler::StatsNodeDataTypeHelper::ToText

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/StatsNodeHelper.h, строка 49 · prototype

```
FText UE::Insights::TimingProfiler::StatsNodeDataTypeHelper::ToText(const EStatsNodeDataType Type)
```

[Разбор связанной реализации](symbols-0980.md#sym-979016)

Комментарий исходника

```
@param Type - The value to get the text for.

@return text representation of the specified EStatsNodeDataType value.
```

<a id="sym-979026"></a>

## UE::Insights::TimingProfiler::StatsNodeDataTypeHelper::ToDescription

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/StatsNodeHelper.h, строка 56 · prototype

```
FText UE::Insights::TimingProfiler::StatsNodeDataTypeHelper::ToDescription(const EStatsNodeDataType Type)
```

[Разбор связанной реализации](symbols-0980.md#sym-979017)

Комментарий исходника

```
@param Type - The value to get the text for.

@return text representation with more detailed explanation of the specified EStatsNodeDataType value.
```

<a id="sym-979027"></a>

## UE::Insights::TimingProfiler::StatsNodeDataTypeHelper::GetIcon

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/StatsNodeHelper.h, строка 58 · prototype

```
const FSlateBrush * UE::Insights::TimingProfiler::StatsNodeDataTypeHelper::GetIcon(const EStatsNodeDataType Type)
```

[Разбор связанной реализации](symbols-0980.md#sym-979018)

<a id="sym-979028"></a>

## UE::Insights::TimingProfiler::StatsNodeGroupingHelper::ToText

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/StatsNodeHelper.h, строка 71 · prototype

```
FText UE::Insights::TimingProfiler::StatsNodeGroupingHelper::ToText(const EStatsGroupingMode StatsGroupingMode)
```

[Разбор связанной реализации](symbols-0980.md#sym-979019)

Комментарий исходника

```
@param StatsGroupingMode - The value to get the text for.

@return text representation of the specified EStatsGroupingMode value.
```

<a id="sym-979029"></a>

## UE::Insights::TimingProfiler::StatsNodeGroupingHelper::ToDescription

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/StatsNodeHelper.h, строка 78 · prototype

```
FText UE::Insights::TimingProfiler::StatsNodeGroupingHelper::ToDescription(const EStatsGroupingMode StatsGroupingMode)
```

[Разбор связанной реализации](symbols-0980.md#sym-979020)

Комментарий исходника

```
@param StatsGroupingMode - The value to get the text for.

@return text representation with more detailed explanation of the specified EStatsGroupingMode value.
```

<a id="sym-979030"></a>

## UE::Insights::TimingProfiler::FStatsViewColumnFactory::CreateStatsViewColumns

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/StatsViewColumnFactory.cpp, строка 39 · function

```
void UE::Insights::TimingProfiler::FStatsViewColumnFactory::CreateStatsViewColumns(TArray<TSharedRef<FTableColumn>> & Columns)
```

AST · строки 39–56

```
41 Вызывает Columns.Reset()
43 Вызывает Columns.Add(CreateNameColumn())
44 Вызывает Columns.Add(CreateMetaGroupNameColumn())
45 Вызывает Columns.Add(CreateTypeColumn())
46 Вызывает Columns.Add(CreateDataTypeColumn())
47 Вызывает Columns.Add(CreateCountColumn())
48 Вызывает Columns.Add(CreateSumColumn())
49 Вызывает Columns.Add(CreateMaxColumn())
51 Вызывает Columns.Add(CreateAverageColumn())
52 Вызывает Columns.Add(CreateMedianColumn())
54 Вызывает Columns.Add(CreateMinColumn())
55 Вызывает Columns.Add(CreateDiffColumn())
```

<a id="sym-979031"></a>

## UE::Insights::TimingProfiler::FStatsViewColumnFactory::CreateNameColumn

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/StatsViewColumnFactory.cpp, строка 60 · function

```
TSharedRef<FTableColumn> UE::Insights::TimingProfiler::FStatsViewColumnFactory::CreateNameColumn()
```

AST · строки 60–89

```
62 Объявляет — TSharedRef<FTableColumn> ColumnRef = MakeShared<FTableColumn>(FStatsViewColumns::NameColumnID);
63 Объявляет — FTableColumn& Column = *ColumnRef;
65 Вызывает Column.SetShortName(LOCTEXT("Name_ColumnName", "Name"))
66 Вызывает Column.SetTitleName(LOCTEXT("Name_ColumnTitle", "Counter or Group Name"))
67 Вызывает Column.SetDescription(LOCTEXT("Name_ColumnDesc", "Name of counter or group"))
69 Вызывает Column.SetFlags(ETableColumnFlags::ShouldBeVisible | ETableColumnFlags::CanBeFiltered | ETableColumnFlags::IsHierarchy)
73 Вызывает Column.SetHorizontalAlignment(HAlign_Left)
74 Вызывает Column.SetInitialWidth(206.0f)
75 Вызывает Column.SetMinWidth(42.0f)
77 Вызывает Column.SetDataType(ETableCellDataType::Text)
79 Объявляет — TSharedRef<ITableCellValueGetter> Getter = MakeShared<FDisplayNameValueGetter>();
80 Вызывает Column.SetValueGetter(Getter)
82 Объявляет — TSharedRef<ITableCellValueFormatter> Formatter = MakeShared<FTextValueFormatter>();
83 Вызывает Column.SetValueFormatter(Formatter)
85 Объявляет — TSharedRef<ITableCellValueSorter> Sorter = MakeShared<FSorterByName>(ColumnRef);
86 Вызывает Column.SetValueSorter(Sorter)
88 Возвращает ColumnRef
```

<a id="sym-979032"></a>

## UE::Insights::TimingProfiler::FStatsViewColumnFactory::CreateMetaGroupNameColumn

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/StatsViewColumnFactory.cpp, строка 93 · function

```
TSharedRef<FTableColumn> UE::Insights::TimingProfiler::FStatsViewColumnFactory::CreateMetaGroupNameColumn()
```

AST · строки 93–131

```
95 Объявляет — TSharedRef<FTableColumn> ColumnRef = MakeShared<FTableColumn>(FStatsViewColumns::MetaGroupNameColumnID);
96 Объявляет — FTableColumn& Column = *ColumnRef;
98 Вызывает Column.SetShortName(LOCTEXT("MetaGroupName_ColumnName", "Meta Group"))
99 Вызывает Column.SetTitleName(LOCTEXT("MetaGroupName_ColumnTitle", "Meta Group Name"))
100 Вызывает Column.SetDescription(LOCTEXT("MetaGroupName_ColumnDesc", "Name of meta group"))
102 Вызывает Column.SetFlags(ETableColumnFlags::CanBeHidden | //ETableColumnFlags::ShouldBeVisible | ETableColumnFlags::CanBeFiltered)
106 Вызывает Column.SetHorizontalAlignment(HAlign_Left)
107 Вызывает Column.SetInitialWidth(100.0f)
109 Вызывает Column.SetDataType(ETableCellDataType::Text)
111 Операция — class FMetaGroupNameValueGetter : public FTableCellValueGetter { public: virtual const TOptional<FTableCellValue> GetValue(const FTableColumn& Column, const FBaseTreeNode& Node) const { ensure(Column.GetId() == FStatsViewColumns::MetaGroupNameColumnID); const FStatsNode& StatsNode = static_cast<const FStatsNode&>(Node); return TOptional<FTableCellValue>(FTableCellValue(FText::FromName(StatsNode.GetMetaGroupName()))); } }
121 Объявляет — TSharedRef<ITableCellValueGetter> Getter = MakeShared<FMetaGroupNameValueGetter>();
122 Вызывает Column.SetValueGetter(Getter)
124 Объявляет — TSharedRef<ITableCellValueFormatter> Formatter = MakeShared<FTextValueFormatter>();
125 Вызывает Column.SetValueFormatter(Formatter)
127 Объявляет — TSharedRef<ITableCellValueSorter> Sorter = MakeShared<FSorterByTextValue>(ColumnRef);
128 Вызывает Column.SetValueSorter(Sorter)
130 Возвращает ColumnRef
```

<a id="sym-979033"></a>

## UE::Insights::TimingProfiler::FStatsViewColumnFactory::CreateMetaGroupNameColumn::FMetaGroupNameValueGetter::GetValue

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/StatsViewColumnFactory.cpp, строка 114 · function

```
const TOptional<FTableCellValue> UE::Insights::TimingProfiler::FStatsViewColumnFactory::CreateMetaGroupNameColumn::FMetaGroupNameValueGetter::GetValue(const FTableColumn & Column,const FBaseTreeNode & Node) const
```

AST · строки 114–119

```
116 Вызывает ensure(Column.GetId() == FStatsViewColumns::MetaGroupNameColumnID)
117 Объявляет — const FStatsNode& StatsNode = static_cast<const FStatsNode&>(Node);
118 Возвращает TOptional<FTableCellValue>(FTableCellValue(FText::FromName(StatsNode.GetMetaGroupName())))
```

<a id="sym-979034"></a>

## UE::Insights::TimingProfiler::FStatsViewColumnFactory::CreateTypeColumn

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/StatsViewColumnFactory.cpp, строка 135 · function

```
TSharedRef<FTableColumn> UE::Insights::TimingProfiler::FStatsViewColumnFactory::CreateTypeColumn()
```

AST · строки 135–174

```
137 Объявляет — TSharedRef<FTableColumn> ColumnRef = MakeShared<FTableColumn>(FStatsViewColumns::TypeColumnID);
138 Объявляет — FTableColumn& Column = *ColumnRef;
140 Вызывает Column.SetShortName(LOCTEXT("Type_ColumnName", "Type"))
141 Вызывает Column.SetTitleName(LOCTEXT("Type_ColumnTitle", "Type"))
142 Вызывает Column.SetDescription(LOCTEXT("Type_ColumnDesc", "Type of counter or group"))
144 Вызывает Column.SetFlags(ETableColumnFlags::CanBeHidden | //ETableColumnFlags::ShouldBeVisible | ETableColumnFlags::CanBeFiltered)
148 Вызывает Column.SetHorizontalAlignment(HAlign_Left)
149 Вызывает Column.SetInitialWidth(60.0f)
151 Вызывает Column.SetDataType(ETableCellDataType::Text)
153 Операция — class FStatsTypeValueGetter : public FTableCellValueGetter { public: virtual const TOptional<FTableCellValue> GetValue(const FTableColumn& Column, const FBaseTreeNode& Node) const { ensure(Column.GetId() == FStatsViewColumns::TypeColumnID); const FStatsNode& StatsNode = static_cast<const FStatsNode&>(Node); return TOptional<FTableCellValue>(FTableCellValue(StatsNodeTypeHelper::ToText(StatsNode.GetType()))); } }
163 Объявляет — TSharedRef<ITableCellValueGetter> Getter = MakeShared<FStatsTypeValueGetter>();
164 Вызывает Column.SetValueGetter(Getter)
166 Объявляет — TSharedRef<ITableCellValueFormatter> Formatter = MakeShared<FTextValueFormatter>();
167 Вызывает Column.SetValueFormatter(Formatter)
170 Объявляет — TSharedRef<ITableCellValueSorter> Sorter = MakeShared<FStatsNodeSortingByStatsType>(ColumnRef);
171 Вызывает Column.SetValueSorter(Sorter)
173 Возвращает ColumnRef
```

<a id="sym-979035"></a>

## UE::Insights::TimingProfiler::FStatsViewColumnFactory::CreateTypeColumn::FStatsTypeValueGetter::GetValue

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/StatsViewColumnFactory.cpp, строка 156 · function

```
const TOptional<FTableCellValue> UE::Insights::TimingProfiler::FStatsViewColumnFactory::CreateTypeColumn::FStatsTypeValueGetter::GetValue(const FTableColumn & Column,const FBaseTreeNode & Node) const
```

AST · строки 156–161

```
158 Вызывает ensure(Column.GetId() == FStatsViewColumns::TypeColumnID)
159 Объявляет — const FStatsNode& StatsNode = static_cast<const FStatsNode&>(Node);
160 Возвращает TOptional<FTableCellValue>(FTableCellValue(StatsNodeTypeHelper::ToText(StatsNode.GetType())))
```

<a id="sym-979036"></a>

## UE::Insights::TimingProfiler::FStatsViewColumnFactory::CreateDataTypeColumn

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/StatsViewColumnFactory.cpp, строка 178 · function

```
TSharedRef<FTableColumn> UE::Insights::TimingProfiler::FStatsViewColumnFactory::CreateDataTypeColumn()
```

AST · строки 178–217

```
180 Объявляет — TSharedRef<FTableColumn> ColumnRef = MakeShared<FTableColumn>(FStatsViewColumns::DataTypeColumnID);
181 Объявляет — FTableColumn& Column = *ColumnRef;
183 Вызывает Column.SetShortName(LOCTEXT("DataType_ColumnName", "DataType"))
184 Вызывает Column.SetTitleName(LOCTEXT("DataType_ColumnTitle", "Data Type"))
185 Вызывает Column.SetDescription(LOCTEXT("DataType_ColumnDesc", "Data type of counter values"))
187 Вызывает Column.SetFlags(ETableColumnFlags::CanBeHidden | //ETableColumnFlags::ShouldBeVisible | ETableColumnFlags::CanBeFiltered)
191 Вызывает Column.SetHorizontalAlignment(HAlign_Left)
192 Вызывает Column.SetInitialWidth(60.0f)
194 Вызывает Column.SetDataType(ETableCellDataType::Text)
196 Операция — class FStatsTypeValueGetter : public FTableCellValueGetter { public: virtual const TOptional<FTableCellValue> GetValue(const FTableColumn& Column, const FBaseTreeNode& Node) const { ensure(Column.GetId() == FStatsViewColumns::DataTypeColumnID); const FStatsNode& StatsNode = static_cast<const FStatsNode&>(Node); return TOptional<FTableCellValue>(FTableCellValue(StatsNodeDataTypeHelper::ToText(StatsNode.GetDataType()))); } }
206 Объявляет — TSharedRef<ITableCellValueGetter> Getter = MakeShared<FStatsTypeValueGetter>();
207 Вызывает Column.SetValueGetter(Getter)
209 Объявляет — TSharedRef<ITableCellValueFormatter> Formatter = MakeShared<FTextValueFormatter>();
210 Вызывает Column.SetValueFormatter(Formatter)
213 Объявляет — TSharedRef<ITableCellValueSorter> Sorter = MakeShared<FStatsNodeSortingByDataType>(ColumnRef);
214 Вызывает Column.SetValueSorter(Sorter)
216 Возвращает ColumnRef
```

<a id="sym-979037"></a>

## UE::Insights::TimingProfiler::FStatsViewColumnFactory::CreateDataTypeColumn::FStatsTypeValueGetter::GetValue

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/StatsViewColumnFactory.cpp, строка 199 · function

```
const TOptional<FTableCellValue> UE::Insights::TimingProfiler::FStatsViewColumnFactory::CreateDataTypeColumn::FStatsTypeValueGetter::GetValue(const FTableColumn & Column,const FBaseTreeNode & Node) const
```

AST · строки 199–204

```
201 Вызывает ensure(Column.GetId() == FStatsViewColumns::DataTypeColumnID)
202 Объявляет — const FStatsNode& StatsNode = static_cast<const FStatsNode&>(Node);
203 Возвращает TOptional<FTableCellValue>(FTableCellValue(StatsNodeDataTypeHelper::ToText(StatsNode.GetDataType())))
```

<a id="sym-979038"></a>

## UE::Insights::TimingProfiler::FStatsViewColumnFactory::CreateCountColumn

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/StatsViewColumnFactory.cpp, строка 221 · function

```
TSharedRef<FTableColumn> UE::Insights::TimingProfiler::FStatsViewColumnFactory::CreateCountColumn()
```

AST · строки 221–262

```
223 Объявляет — TSharedRef<FTableColumn> ColumnRef = MakeShared<FTableColumn>(FStatsViewColumns::CountColumnID);
224 Объявляет — FTableColumn& Column = *ColumnRef;
226 Вызывает Column.SetShortName(LOCTEXT("Count_ColumnName", "Count"))
227 Вызывает Column.SetTitleName(LOCTEXT("Count_ColumnTitle", "Sample Count"))
228 Вызывает Column.SetDescription(LOCTEXT("Count_ColumnDesc", "Number of selected samples"))
230 Вызывает Column.SetFlags(ETableColumnFlags::CanBeHidden | ETableColumnFlags::ShouldBeVisible | ETableColumnFlags::CanBeFiltered)
234 Вызывает Column.SetHorizontalAlignment(HAlign_Right)
235 Вызывает Column.SetInitialWidth(60.0f)
237 Вызывает Column.SetDataType(ETableCellDataType::Int64)
238 Вызывает Column.SetAggregation(ETableColumnAggregation::Sum)
240 Операция — class FCountValueGetter : public FTableCellValueGetter { public: virtual const TOptional<FTableCellValue> GetValue(const FTableColumn& Column, const FBaseTreeNode& Node) const { ensure(Column.GetId() == FStatsViewColumns::CountColumnID); const FStatsNode& StatsNode = static_cast<const FStatsNode&>(Node); return TOptional<FTableCellValue>(FTableCellValue(static_cast<int64>(StatsNode.GetAggregatedStats().Count))); } }
250 Объявляет — TSharedRef<ITableCellValueGetter> Getter = MakeShared<FCountValueGetter>();
251 Вызывает Column.SetValueGetter(Getter)
253 Объявляет — TSharedRef<ITableCellValueFormatter> Formatter = MakeShared<FInt64ValueFormatterAsNumber>();
254 Вызывает Column.SetValueFormatter(Formatter)
257 Объявляет — TSharedRef<ITableCellValueSorter> Sorter = MakeShared<FStatsNodeSortingByCount>(ColumnRef);
258 Вызывает Column.SetValueSorter(Sorter)
259 Вызывает Column.SetInitialSortMode(EColumnSortMode::Descending)
261 Возвращает ColumnRef
```

<a id="sym-979039"></a>

## UE::Insights::TimingProfiler::FStatsViewColumnFactory::CreateCountColumn::FCountValueGetter::GetValue

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/StatsViewColumnFactory.cpp, строка 243 · function

```
const TOptional<FTableCellValue> UE::Insights::TimingProfiler::FStatsViewColumnFactory::CreateCountColumn::FCountValueGetter::GetValue(const FTableColumn & Column,const FBaseTreeNode & Node) const
```

AST · строки 243–248

```
245 Вызывает ensure(Column.GetId() == FStatsViewColumns::CountColumnID)
246 Объявляет — const FStatsNode& StatsNode = static_cast<const FStatsNode&>(Node);
247 Возвращает TOptional<FTableCellValue>(FTableCellValue(static_cast<int64>(StatsNode.GetAggregatedStats().Count)))
```

<a id="sym-979040"></a>

## UE::Insights::TimingProfiler::FStatsViewColumnFactory::CreateSumColumn

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/StatsViewColumnFactory.cpp, строка 266 · function

```
TSharedRef<FTableColumn> UE::Insights::TimingProfiler::FStatsViewColumnFactory::CreateSumColumn()
```

AST · строки 266–318

```
268 Объявляет — TSharedRef<FTableColumn> ColumnRef = MakeShared<FTableColumn>(FStatsViewColumns::SumColumnID);
269 Объявляет — FTableColumn& Column = *ColumnRef;
271 Вызывает Column.SetShortName(LOCTEXT("Sum_ColumnName", "Sum"))
272 Вызывает Column.SetTitleName(LOCTEXT("Sum_ColumnTitle", "Sum"))
273 Вызывает Column.SetDescription(LOCTEXT("Sum_ColumnDesc", "Sum of selected samples"))
275 Вызывает Column.SetFlags(ETableColumnFlags::CanBeHidden | //ETableColumnFlags::ShouldBeVisible | ETableColumnFlags::CanBeFiltered)
279 Вызывает Column.SetHorizontalAlignment(HAlign_Right)
280 Вызывает Column.SetInitialWidth(AggregatedStatsColumnInitialWidth)
282 Вызывает Column.SetDataType(ETableCellDataType::Double)
283 Вызывает Column.SetAggregation(ETableColumnAggregation::Sum)
285 Операция — class FSumValueGetter : public FTableCellValueGetter { public: virtual const TOptional<FTableCellValue> GetValue(const FTableColumn& Column, const FBaseTreeNode& Node) const { ensure(Column.GetId() == FStatsViewColumns::SumColumnID); const FStatsNode& StatsNode = static_cast<const FStatsNode&>(Node); return TOptional<FTableCellValue>(FTableCellValue(StatsNode.GetAggregatedStats().DoubleStats.Sum)); } }
295 Объявляет — TSharedRef<ITableCellValueGetter> Getter = MakeShared<FSumValueGetter>();
296 Вызывает Column.SetValueGetter(Getter)
298 Операция — class FSumValueFormatter : public FTableCellValueFormatter { public: virtual FText FormatValue(const FTableColumn& Column, const FBaseTreeNode& Node) const override { ensure(Column.GetId() == FStatsViewColumns::SumColumnID); //check(Node.Is<FStatsNode>()); const FStatsNode& StatsNode = static_cast<const FStatsNode&>(Node); return StatsNode.GetTextForAggregatedStatsSum(); } }
309 Объявляет — TSharedRef<ITableCellValueFormatter> Formatter = MakeShared<FSumValueFormatter>();
310 Вызывает Column.SetValueFormatter(Formatter)
312 Объявляет — TSharedRef<ITableCellValueSorter> Sorter = MakeShared<FSorterByDoubleValue>(ColumnRef);
314 Вызывает Column.SetValueSorter(Sorter)
315 Вызывает Column.SetInitialSortMode(EColumnSortMode::Descending)
317 Возвращает ColumnRef
```

<a id="sym-979041"></a>

## UE::Insights::TimingProfiler::FStatsViewColumnFactory::CreateSumColumn::FSumValueGetter::GetValue

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/StatsViewColumnFactory.cpp, строка 288 · function

```
const TOptional<FTableCellValue> UE::Insights::TimingProfiler::FStatsViewColumnFactory::CreateSumColumn::FSumValueGetter::GetValue(const FTableColumn & Column,const FBaseTreeNode & Node) const
```

AST · строки 288–293

```
290 Вызывает ensure(Column.GetId() == FStatsViewColumns::SumColumnID)
291 Объявляет — const FStatsNode& StatsNode = static_cast<const FStatsNode&>(Node);
292 Возвращает TOptional<FTableCellValue>(FTableCellValue(StatsNode.GetAggregatedStats().DoubleStats.Sum))
```

<a id="sym-979042"></a>

## UE::Insights::TimingProfiler::FStatsViewColumnFactory::CreateSumColumn::FSumValueFormatter::FormatValue

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/StatsViewColumnFactory.cpp, строка 301 · function

```
FText UE::Insights::TimingProfiler::FStatsViewColumnFactory::CreateSumColumn::FSumValueFormatter::FormatValue(const FTableColumn & Column,const FBaseTreeNode & Node) const
```

AST · строки 301–307

```
303 Вызывает ensure(Column.GetId() == FStatsViewColumns::SumColumnID)
305 Объявляет — const FStatsNode& StatsNode = static_cast<const FStatsNode&>(Node);
306 Возвращает StatsNode.GetTextForAggregatedStatsSum()
```

<a id="sym-979043"></a>

## UE::Insights::TimingProfiler::FStatsViewColumnFactory::CreateMaxColumn

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/StatsViewColumnFactory.cpp, строка 322 · function

```
TSharedRef<FTableColumn> UE::Insights::TimingProfiler::FStatsViewColumnFactory::CreateMaxColumn()
```

AST · строки 322–374

```
324 Объявляет — TSharedRef<FTableColumn> ColumnRef = MakeShared<FTableColumn>(FStatsViewColumns::MaxColumnID);
325 Объявляет — FTableColumn& Column = *ColumnRef;
327 Вызывает Column.SetShortName(LOCTEXT("Max_ColumnName", "Max"))
328 Вызывает Column.SetTitleName(LOCTEXT("Max_ColumnTitle", "Maximum"))
329 Вызывает Column.SetDescription(LOCTEXT("Max_ColumnDesc", "Maximum of selected values"))
331 Вызывает Column.SetFlags(ETableColumnFlags::CanBeHidden | ETableColumnFlags::ShouldBeVisible | ETableColumnFlags::CanBeFiltered)
335 Вызывает Column.SetHorizontalAlignment(HAlign_Right)
336 Вызывает Column.SetInitialWidth(AggregatedStatsColumnInitialWidth)
338 Вызывает Column.SetDataType(ETableCellDataType::Double)
341 Операция — class FMaxValueGetter : public FTableCellValueGetter { public: virtual const TOptional<FTableCellValue> GetValue(const FTableColumn& Column, const FBaseTreeNode& Node) const { ensure(Column.GetId() == FStatsViewColumns::MaxColumnID); const FStatsNode& StatsNode = static_cast<const FStatsNode&>(Node); return TOptional<FTableCellValue>(FTableCellValue(StatsNode.GetAggregatedStats().DoubleStats.Max)); } }
351 Объявляет — TSharedRef<ITableCellValueGetter> Getter = MakeShared<FMaxValueGetter>();
352 Вызывает Column.SetValueGetter(Getter)
354 Операция — class FMaxValueFormatter : public FTableCellValueFormatter { public: virtual FText FormatValue(const FTableColumn& Column, const FBaseTreeNode& Node) const override { ensure(Column.GetId() == FStatsViewColumns::MaxColumnID); //check(Node.Is<FStatsNode>()); const FStatsNode& StatsNode = static_cast<const FStatsNode&>(Node); return StatsNode.GetTextForAggregatedStatsMax(); } }
365 Объявляет — TSharedRef<ITableCellValueFormatter> Formatter = MakeShared<FMaxValueFormatter>();
366 Вызывает Column.SetValueFormatter(Formatter)
368 Объявляет — TSharedRef<ITableCellValueSorter> Sorter = MakeShared<FSorterByDoubleValue>(ColumnRef);
370 Вызывает Column.SetValueSorter(Sorter)
371 Вызывает Column.SetInitialSortMode(EColumnSortMode::Descending)
373 Возвращает ColumnRef
```

<a id="sym-979044"></a>

## UE::Insights::TimingProfiler::FStatsViewColumnFactory::CreateMaxColumn::FMaxValueGetter::GetValue

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/StatsViewColumnFactory.cpp, строка 344 · function

```
const TOptional<FTableCellValue> UE::Insights::TimingProfiler::FStatsViewColumnFactory::CreateMaxColumn::FMaxValueGetter::GetValue(const FTableColumn & Column,const FBaseTreeNode & Node) const
```

AST · строки 344–349

```
346 Вызывает ensure(Column.GetId() == FStatsViewColumns::MaxColumnID)
347 Объявляет — const FStatsNode& StatsNode = static_cast<const FStatsNode&>(Node);
348 Возвращает TOptional<FTableCellValue>(FTableCellValue(StatsNode.GetAggregatedStats().DoubleStats.Max))
```

<a id="sym-979045"></a>

## UE::Insights::TimingProfiler::FStatsViewColumnFactory::CreateMaxColumn::FMaxValueFormatter::FormatValue

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/StatsViewColumnFactory.cpp, строка 357 · function

```
FText UE::Insights::TimingProfiler::FStatsViewColumnFactory::CreateMaxColumn::FMaxValueFormatter::FormatValue(const FTableColumn & Column,const FBaseTreeNode & Node) const
```

AST · строки 357–363

```
359 Вызывает ensure(Column.GetId() == FStatsViewColumns::MaxColumnID)
361 Объявляет — const FStatsNode& StatsNode = static_cast<const FStatsNode&>(Node);
362 Возвращает StatsNode.GetTextForAggregatedStatsMax()
```

<a id="sym-979046"></a>

## UE::Insights::TimingProfiler::FStatsViewColumnFactory::CreateUpperQuartileColumn

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/StatsViewColumnFactory.cpp, строка 378 · function

```
TSharedRef<FTableColumn> UE::Insights::TimingProfiler::FStatsViewColumnFactory::CreateUpperQuartileColumn()
```

AST · строки 378–430

```
380 Объявляет — TSharedRef<FTableColumn> ColumnRef = MakeShared<FTableColumn>(FStatsViewColumns::UpperQuartileColumnID);
381 Объявляет — FTableColumn& Column = *ColumnRef;
383 Вызывает Column.SetShortName(LOCTEXT("UpperQuartile_ColumnName", "Upper"))
384 Вызывает Column.SetTitleName(LOCTEXT("UpperQuartile_ColumnTitle", "Upper Quartile"))
385 Вызывает Column.SetDescription(LOCTEXT("UpperQuartile_ColumnDesc", "Upper quartile (Q3; third quartile; 75th percentile) of selected values"))
387 Вызывает Column.SetFlags(ETableColumnFlags::CanBeHidden | //ETableColumnFlags::ShouldBeVisible | ETableColumnFlags::CanBeFiltered)
391 Вызывает Column.SetHorizontalAlignment(HAlign_Right)
392 Вызывает Column.SetInitialWidth(AggregatedStatsColumnInitialWidth)
394 Вызывает Column.SetDataType(ETableCellDataType::Double)
397 Операция — class FUpperQuartileValueGetter : public FTableCellValueGetter { public: virtual const TOptional<FTableCellValue> GetValue(const FTableColumn& Column, const FBaseTreeNode& Node) const { ensure(Column.GetId() == FStatsViewColumns::UpperQuartileColumnID); const FStatsNode& StatsNode = static_cast<const FStatsNode&>(Node); return TOptional<FTableCellValue>(FTableCellValue(StatsNode.GetAggregatedStats().DoubleStats.UpperQuartile)); } }
407 Объявляет — TSharedRef<ITableCellValueGetter> Getter = MakeShared<FUpperQuartileValueGetter>();
408 Вызывает Column.SetValueGetter(Getter)
410 Операция — class FUpperQuartileValueFormatter : public FTableCellValueFormatter { public: virtual FText FormatValue(const FTableColumn& Column, const FBaseTreeNode& Node) const override { ensure(Column.GetId() == FStatsViewColumns::UpperQuartileColumnID); //check(Node.Is<FStatsNode>()); const FStatsNode& StatsNode = static_cast<const FStatsNode&>(Node); return StatsNode.GetTextForAggregatedStatsUpperQuartile(); } }
421 Объявляет — TSharedRef<ITableCellValueFormatter> Formatter = MakeShared<FUpperQuartileValueFormatter>();
422 Вызывает Column.SetValueFormatter(Formatter)
424 Объявляет — TSharedRef<ITableCellValueSorter> Sorter = MakeShared<FSorterByDoubleValue>(ColumnRef);
426 Вызывает Column.SetValueSorter(Sorter)
427 Вызывает Column.SetInitialSortMode(EColumnSortMode::Descending)
429 Возвращает ColumnRef
```

<a id="sym-979047"></a>

## UE::Insights::TimingProfiler::FStatsViewColumnFactory::CreateUpperQuartileColumn::FUpperQuartileValueGetter::GetValue

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/StatsViewColumnFactory.cpp, строка 400 · function

```
const TOptional<FTableCellValue> UE::Insights::TimingProfiler::FStatsViewColumnFactory::CreateUpperQuartileColumn::FUpperQuartileValueGetter::GetValue(const FTableColumn & Column,const FBaseTreeNode & Node) const
```

AST · строки 400–405

```
402 Вызывает ensure(Column.GetId() == FStatsViewColumns::UpperQuartileColumnID)
403 Объявляет — const FStatsNode& StatsNode = static_cast<const FStatsNode&>(Node);
404 Возвращает TOptional<FTableCellValue>(FTableCellValue(StatsNode.GetAggregatedStats().DoubleStats.UpperQuartile))
```

<a id="sym-979048"></a>

## UE::Insights::TimingProfiler::FStatsViewColumnFactory::CreateUpperQuartileColumn::FUpperQuartileValueFormatter::FormatValue

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/StatsViewColumnFactory.cpp, строка 413 · function

```
FText UE::Insights::TimingProfiler::FStatsViewColumnFactory::CreateUpperQuartileColumn::FUpperQuartileValueFormatter::FormatValue(const FTableColumn & Column,const FBaseTreeNode & Node) const
```

AST · строки 413–419

```
415 Вызывает ensure(Column.GetId() == FStatsViewColumns::UpperQuartileColumnID)
417 Объявляет — const FStatsNode& StatsNode = static_cast<const FStatsNode&>(Node);
418 Возвращает StatsNode.GetTextForAggregatedStatsUpperQuartile()
```

<a id="sym-979049"></a>

## UE::Insights::TimingProfiler::FStatsViewColumnFactory::CreateAverageColumn

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/StatsViewColumnFactory.cpp, строка 434 · function

```
TSharedRef<FTableColumn> UE::Insights::TimingProfiler::FStatsViewColumnFactory::CreateAverageColumn()
```

AST · строки 434–485

```
436 Объявляет — TSharedRef<FTableColumn> ColumnRef = MakeShared<FTableColumn>(FStatsViewColumns::AverageColumnID);
437 Объявляет — FTableColumn& Column = *ColumnRef;
439 Вызывает Column.SetShortName(LOCTEXT("Average_ColumnName", "Avg."))
440 Вызывает Column.SetTitleName(LOCTEXT("Average_ColumnTitle", "Average"))
441 Вызывает Column.SetDescription(LOCTEXT("Average_ColumnDesc", "Average (arithmetic mean) of selected values"))
443 Вызывает Column.SetFlags(ETableColumnFlags::CanBeHidden | //ETableColumnFlags::ShouldBeVisible | ETableColumnFlags::CanBeFiltered)
447 Вызывает Column.SetHorizontalAlignment(HAlign_Right)
448 Вызывает Column.SetInitialWidth(AggregatedStatsColumnInitialWidth)
450 Вызывает Column.SetDataType(ETableCellDataType::Double)
452 Операция — class FAverageValueGetter : public FTableCellValueGetter { public: virtual const TOptional<FTableCellValue> GetValue(const FTableColumn& Column, const FBaseTreeNode& Node) const { ensure(Column.GetId() == FStatsViewColumns::AverageColumnID); const FStatsNode& StatsNode = static_cast<const FStatsNode&>(Node); return TOptional<FTableCellValue>(FTableCellValue(StatsNode.GetAggregatedStats().DoubleStats.Average)); } }
462 Объявляет — TSharedRef<ITableCellValueGetter> Getter = MakeShared<FAverageValueGetter>();
463 Вызывает Column.SetValueGetter(Getter)
465 Операция — class FAverageValueFormatter : public FTableCellValueFormatter { public: virtual FText FormatValue(const FTableColumn& Column, const FBaseTreeNode& Node) const override { ensure(Column.GetId() == FStatsViewColumns::AverageColumnID); //check(Node.Is<FStatsNode>()); const FStatsNode& StatsNode = static_cast<const FStatsNode&>(Node); return StatsNode.GetTextForAggregatedStatsAverage(); } }
476 Объявляет — TSharedRef<ITableCellValueFormatter> Formatter = MakeShared<FAverageValueFormatter>();
477 Вызывает Column.SetValueFormatter(Formatter)
479 Объявляет — TSharedRef<ITableCellValueSorter> Sorter = MakeShared<FSorterByDoubleValue>(ColumnRef);
481 Вызывает Column.SetValueSorter(Sorter)
482 Вызывает Column.SetInitialSortMode(EColumnSortMode::Descending)
484 Возвращает ColumnRef
```

<a id="sym-979050"></a>

## UE::Insights::TimingProfiler::FStatsViewColumnFactory::CreateAverageColumn::FAverageValueGetter::GetValue

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/StatsViewColumnFactory.cpp, строка 455 · function

```
const TOptional<FTableCellValue> UE::Insights::TimingProfiler::FStatsViewColumnFactory::CreateAverageColumn::FAverageValueGetter::GetValue(const FTableColumn & Column,const FBaseTreeNode & Node) const
```

AST · строки 455–460

```
457 Вызывает ensure(Column.GetId() == FStatsViewColumns::AverageColumnID)
458 Объявляет — const FStatsNode& StatsNode = static_cast<const FStatsNode&>(Node);
459 Возвращает TOptional<FTableCellValue>(FTableCellValue(StatsNode.GetAggregatedStats().DoubleStats.Average))
```

<a id="sym-979051"></a>

## UE::Insights::TimingProfiler::FStatsViewColumnFactory::CreateAverageColumn::FAverageValueFormatter::FormatValue

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/StatsViewColumnFactory.cpp, строка 468 · function

```
FText UE::Insights::TimingProfiler::FStatsViewColumnFactory::CreateAverageColumn::FAverageValueFormatter::FormatValue(const FTableColumn & Column,const FBaseTreeNode & Node) const
```

AST · строки 468–474

```
470 Вызывает ensure(Column.GetId() == FStatsViewColumns::AverageColumnID)
472 Объявляет — const FStatsNode& StatsNode = static_cast<const FStatsNode&>(Node);
473 Возвращает StatsNode.GetTextForAggregatedStatsAverage()
```

<a id="sym-979052"></a>

## UE::Insights::TimingProfiler::FStatsViewColumnFactory::CreateMedianColumn

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/StatsViewColumnFactory.cpp, строка 489 · function

```
TSharedRef<FTableColumn> UE::Insights::TimingProfiler::FStatsViewColumnFactory::CreateMedianColumn()
```

AST · строки 489–540

```
491 Объявляет — TSharedRef<FTableColumn> ColumnRef = MakeShared<FTableColumn>(FStatsViewColumns::MedianColumnID);
492 Объявляет — FTableColumn& Column = *ColumnRef;
494 Вызывает Column.SetShortName(LOCTEXT("Median_ColumnName", "Med."))
495 Вызывает Column.SetTitleName(LOCTEXT("Median_ColumnTitle", "Median"))
496 Вызывает Column.SetDescription(LOCTEXT("Median_ColumnDesc", "Median (Q2; second quartile; 50th percentile) of selected values"))
498 Вызывает Column.SetFlags(ETableColumnFlags::CanBeHidden | //ETableColumnFlags::ShouldBeVisible | ETableColumnFlags::CanBeFiltered)
502 Вызывает Column.SetHorizontalAlignment(HAlign_Right)
503 Вызывает Column.SetInitialWidth(AggregatedStatsColumnInitialWidth)
505 Вызывает Column.SetDataType(ETableCellDataType::Double)
507 Операция — class FMedianValueGetter : public FTableCellValueGetter { public: virtual const TOptional<FTableCellValue> GetValue(const FTableColumn& Column, const FBaseTreeNode& Node) const { ensure(Column.GetId() == FStatsViewColumns::MedianColumnID); const FStatsNode& StatsNode = static_cast<const FStatsNode&>(Node); return TOptional<FTableCellValue>(FTableCellValue(StatsNode.GetAggregatedStats().DoubleStats.Median)); } }
517 Объявляет — TSharedRef<ITableCellValueGetter> Getter = MakeShared<FMedianValueGetter>();
518 Вызывает Column.SetValueGetter(Getter)
520 Операция — class FMedianValueFormatter : public FTableCellValueFormatter { public: virtual FText FormatValue(const FTableColumn& Column, const FBaseTreeNode& Node) const override { ensure(Column.GetId() == FStatsViewColumns::MedianColumnID); //check(Node.Is<FStatsNode>()); const FStatsNode& StatsNode = static_cast<const FStatsNode&>(Node); return StatsNode.GetTextForAggregatedStatsMedian(); } }
531 Объявляет — TSharedRef<ITableCellValueFormatter> Formatter = MakeShared<FMedianValueFormatter>();
532 Вызывает Column.SetValueFormatter(Formatter)
534 Объявляет — TSharedRef<ITableCellValueSorter> Sorter = MakeShared<FSorterByDoubleValue>(ColumnRef);
536 Вызывает Column.SetValueSorter(Sorter)
537 Вызывает Column.SetInitialSortMode(EColumnSortMode::Descending)
539 Возвращает ColumnRef
```

<a id="sym-979053"></a>

## UE::Insights::TimingProfiler::FStatsViewColumnFactory::CreateMedianColumn::FMedianValueGetter::GetValue

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/StatsViewColumnFactory.cpp, строка 510 · function

```
const TOptional<FTableCellValue> UE::Insights::TimingProfiler::FStatsViewColumnFactory::CreateMedianColumn::FMedianValueGetter::GetValue(const FTableColumn & Column,const FBaseTreeNode & Node) const
```

AST · строки 510–515

```
512 Вызывает ensure(Column.GetId() == FStatsViewColumns::MedianColumnID)
513 Объявляет — const FStatsNode& StatsNode = static_cast<const FStatsNode&>(Node);
514 Возвращает TOptional<FTableCellValue>(FTableCellValue(StatsNode.GetAggregatedStats().DoubleStats.Median))
```

<a id="sym-979054"></a>

## UE::Insights::TimingProfiler::FStatsViewColumnFactory::CreateMedianColumn::FMedianValueFormatter::FormatValue

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/StatsViewColumnFactory.cpp, строка 523 · function

```
FText UE::Insights::TimingProfiler::FStatsViewColumnFactory::CreateMedianColumn::FMedianValueFormatter::FormatValue(const FTableColumn & Column,const FBaseTreeNode & Node) const
```

AST · строки 523–529

```
525 Вызывает ensure(Column.GetId() == FStatsViewColumns::MedianColumnID)
527 Объявляет — const FStatsNode& StatsNode = static_cast<const FStatsNode&>(Node);
528 Возвращает StatsNode.GetTextForAggregatedStatsMedian()
```

<a id="sym-979055"></a>

## UE::Insights::TimingProfiler::FStatsViewColumnFactory::CreateLowerQuartileColumn

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/StatsViewColumnFactory.cpp, строка 544 · function

```
TSharedRef<FTableColumn> UE::Insights::TimingProfiler::FStatsViewColumnFactory::CreateLowerQuartileColumn()
```

AST · строки 544–596

```
546 Объявляет — TSharedRef<FTableColumn> ColumnRef = MakeShared<FTableColumn>(FStatsViewColumns::LowerQuartileColumnID);
547 Объявляет — FTableColumn& Column = *ColumnRef;
549 Вызывает Column.SetShortName(LOCTEXT("LowerQuartile_ColumnName", "Lower"))
550 Вызывает Column.SetTitleName(LOCTEXT("LowerQuartile_ColumnTitle", "Lower Quartile"))
551 Вызывает Column.SetDescription(LOCTEXT("LowerQuartile_ColumnDesc", "Lower quartile (Q1; first quartile; 25th percentile) of selected values"))
553 Вызывает Column.SetFlags(ETableColumnFlags::CanBeHidden | //ETableColumnFlags::ShouldBeVisible | ETableColumnFlags::CanBeFiltered)
557 Вызывает Column.SetHorizontalAlignment(HAlign_Right)
558 Вызывает Column.SetInitialWidth(AggregatedStatsColumnInitialWidth)
560 Вызывает Column.SetDataType(ETableCellDataType::Double)
563 Операция — class FLowerQuartileValueGetter : public FTableCellValueGetter { public: virtual const TOptional<FTableCellValue> GetValue(const FTableColumn& Column, const FBaseTreeNode& Node) const { ensure(Column.GetId() == FStatsViewColumns::LowerQuartileColumnID); const FStatsNode& StatsNode = static_cast<const FStatsNode&>(Node); return TOptional<FTableCellValue>(FTableCellValue(StatsNode.GetAggregatedStats().DoubleStats.LowerQuartile)); } }
573 Объявляет — TSharedRef<ITableCellValueGetter> Getter = MakeShared<FLowerQuartileValueGetter>();
574 Вызывает Column.SetValueGetter(Getter)
576 Операция — class FLowerQuartileValueFormatter : public FTableCellValueFormatter { public: virtual FText FormatValue(const FTableColumn& Column, const FBaseTreeNode& Node) const override { ensure(Column.GetId() == FStatsViewColumns::LowerQuartileColumnID); //check(Node.Is<FStatsNode>()); const FStatsNode& StatsNode = static_cast<const FStatsNode&>(Node); return StatsNode.GetTextForAggregatedStatsLowerQuartile(); } }
587 Объявляет — TSharedRef<ITableCellValueFormatter> Formatter = MakeShared<FLowerQuartileValueFormatter>();
588 Вызывает Column.SetValueFormatter(Formatter)
590 Объявляет — TSharedRef<ITableCellValueSorter> Sorter = MakeShared<FSorterByDoubleValue>(ColumnRef);
592 Вызывает Column.SetValueSorter(Sorter)
593 Вызывает Column.SetInitialSortMode(EColumnSortMode::Descending)
595 Возвращает ColumnRef
```

<a id="sym-979056"></a>

## UE::Insights::TimingProfiler::FStatsViewColumnFactory::CreateLowerQuartileColumn::FLowerQuartileValueGetter::GetValue

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/StatsViewColumnFactory.cpp, строка 566 · function

```
const TOptional<FTableCellValue> UE::Insights::TimingProfiler::FStatsViewColumnFactory::CreateLowerQuartileColumn::FLowerQuartileValueGetter::GetValue(const FTableColumn & Column,const FBaseTreeNode & Node) const
```

AST · строки 566–571

```
568 Вызывает ensure(Column.GetId() == FStatsViewColumns::LowerQuartileColumnID)
569 Объявляет — const FStatsNode& StatsNode = static_cast<const FStatsNode&>(Node);
570 Возвращает TOptional<FTableCellValue>(FTableCellValue(StatsNode.GetAggregatedStats().DoubleStats.LowerQuartile))
```

<a id="sym-979057"></a>

## UE::Insights::TimingProfiler::FStatsViewColumnFactory::CreateLowerQuartileColumn::FLowerQuartileValueFormatter::FormatValue

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/StatsViewColumnFactory.cpp, строка 579 · function

```
FText UE::Insights::TimingProfiler::FStatsViewColumnFactory::CreateLowerQuartileColumn::FLowerQuartileValueFormatter::FormatValue(const FTableColumn & Column,const FBaseTreeNode & Node) const
```

AST · строки 579–585

```
581 Вызывает ensure(Column.GetId() == FStatsViewColumns::LowerQuartileColumnID)
583 Объявляет — const FStatsNode& StatsNode = static_cast<const FStatsNode&>(Node);
584 Возвращает StatsNode.GetTextForAggregatedStatsLowerQuartile()
```

<a id="sym-979058"></a>

## UE::Insights::TimingProfiler::FStatsViewColumnFactory::CreateMinColumn

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/StatsViewColumnFactory.cpp, строка 600 · function

```
TSharedRef<FTableColumn> UE::Insights::TimingProfiler::FStatsViewColumnFactory::CreateMinColumn()
```

AST · строки 600–652

```
602 Объявляет — TSharedRef<FTableColumn> ColumnRef = MakeShared<FTableColumn>(FStatsViewColumns::MinColumnID);
603 Объявляет — FTableColumn& Column = *ColumnRef;
605 Вызывает Column.SetShortName(LOCTEXT("Min_ColumnName", "Min"))
606 Вызывает Column.SetTitleName(LOCTEXT("Min_ColumnTitle", "Minimum"))
607 Вызывает Column.SetDescription(LOCTEXT("Min_ColumnDesc", "Minimum of selected values"))
609 Вызывает Column.SetFlags(ETableColumnFlags::CanBeHidden | ETableColumnFlags::ShouldBeVisible | ETableColumnFlags::CanBeFiltered)
613 Вызывает Column.SetHorizontalAlignment(HAlign_Right)
614 Вызывает Column.SetInitialWidth(AggregatedStatsColumnInitialWidth)
616 Вызывает Column.SetDataType(ETableCellDataType::Double)
619 Операция — class FMinValueGetter : public FTableCellValueGetter { public: virtual const TOptional<FTableCellValue> GetValue(const FTableColumn& Column, const FBaseTreeNode& Node) const { ensure(Column.GetId() == FStatsViewColumns::MinColumnID); const FStatsNode& StatsNode = static_cast<const FStatsNode&>(Node); return TOptional<FTableCellValue>(FTableCellValue(StatsNode.GetAggregatedStats().DoubleStats.Min)); } }
629 Объявляет — TSharedRef<ITableCellValueGetter> Getter = MakeShared<FMinValueGetter>();
630 Вызывает Column.SetValueGetter(Getter)
632 Операция — class FMinValueFormatter : public FTableCellValueFormatter { public: virtual FText FormatValue(const FTableColumn& Column, const FBaseTreeNode& Node) const override { ensure(Column.GetId() == FStatsViewColumns::MinColumnID); //check(Node.Is<FStatsNode>()); const FStatsNode& StatsNode = static_cast<const FStatsNode&>(Node); return StatsNode.GetTextForAggregatedStatsMin(); } }
643 Объявляет — TSharedRef<ITableCellValueFormatter> Formatter = MakeShared<FMinValueFormatter>();
644 Вызывает Column.SetValueFormatter(Formatter)
646 Объявляет — TSharedRef<ITableCellValueSorter> Sorter = MakeShared<FSorterByDoubleValue>(ColumnRef);
648 Вызывает Column.SetValueSorter(Sorter)
649 Вызывает Column.SetInitialSortMode(EColumnSortMode::Descending)
651 Возвращает ColumnRef
```

<a id="sym-979059"></a>

## UE::Insights::TimingProfiler::FStatsViewColumnFactory::CreateMinColumn::FMinValueGetter::GetValue

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/StatsViewColumnFactory.cpp, строка 622 · function

```
const TOptional<FTableCellValue> UE::Insights::TimingProfiler::FStatsViewColumnFactory::CreateMinColumn::FMinValueGetter::GetValue(const FTableColumn & Column,const FBaseTreeNode & Node) const
```

AST · строки 622–627

```
624 Вызывает ensure(Column.GetId() == FStatsViewColumns::MinColumnID)
625 Объявляет — const FStatsNode& StatsNode = static_cast<const FStatsNode&>(Node);
626 Возвращает TOptional<FTableCellValue>(FTableCellValue(StatsNode.GetAggregatedStats().DoubleStats.Min))
```

<a id="sym-979060"></a>

## UE::Insights::TimingProfiler::FStatsViewColumnFactory::CreateMinColumn::FMinValueFormatter::FormatValue

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/StatsViewColumnFactory.cpp, строка 635 · function

```
FText UE::Insights::TimingProfiler::FStatsViewColumnFactory::CreateMinColumn::FMinValueFormatter::FormatValue(const FTableColumn & Column,const FBaseTreeNode & Node) const
```

AST · строки 635–641

```
637 Вызывает ensure(Column.GetId() == FStatsViewColumns::MinColumnID)
639 Объявляет — const FStatsNode& StatsNode = static_cast<const FStatsNode&>(Node);
640 Возвращает StatsNode.GetTextForAggregatedStatsMin()
```

<a id="sym-979061"></a>

## UE::Insights::TimingProfiler::FStatsViewColumnFactory::CreateDiffColumn

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/StatsViewColumnFactory.cpp, строка 656 · function

```
TSharedRef<FTableColumn> UE::Insights::TimingProfiler::FStatsViewColumnFactory::CreateDiffColumn()
```

AST · строки 656–704

```
658 Объявляет — TSharedRef<FTableColumn> ColumnRef = MakeShared<FTableColumn>(FStatsViewColumns::DiffColumnID);
659 Объявляет — FTableColumn& Column = *ColumnRef;
661 Вызывает Column.SetShortName(LOCTEXT("Diff_ColumnName", "Max - Min"))
662 Вызывает Column.SetTitleName(LOCTEXT("Diff_ColumnTitle", "Maximum - Minimum"))
663 Вызывает Column.SetDescription(LOCTEXT("Diff_ColumnDesc", "Maximum - Minimum of selected values"))
665 Вызывает Column.SetFlags(ETableColumnFlags::CanBeHidden | ETableColumnFlags::CanBeFiltered)
668 Вызывает Column.SetHorizontalAlignment(HAlign_Right)
669 Вызывает Column.SetInitialWidth(AggregatedStatsColumnInitialWidth)
671 Вызывает Column.SetDataType(ETableCellDataType::Double)
673 Операция — class FDiffValueGetter : public FTableCellValueGetter { public: virtual const TOptional<FTableCellValue> GetValue(const FTableColumn& Column, const FBaseTreeNode& Node) const { ensure(Column.GetId() == FStatsViewColumns::DiffColumnID); const FStatsNode& StatsNode = static_cast<const FStatsNode&>(Node); return TOptional<FTableCellValue>(FTableCellValue(StatsNode.GetAggregatedStats().DoubleStats.Max - StatsNode.GetAggregatedStats().DoubleStats.Min)); } }
683 Объявляет — TSharedRef<ITableCellValueGetter> Getter = MakeShared<FDiffValueGetter>();
684 Вызывает Column.SetValueGetter(Getter)
686 Операция — class FDiffValueFormatter : public FTableCellValueFormatter { public: virtual FText FormatValue(const FTableColumn& Column, const FBaseTreeNode& Node) const override { ensure(Column.GetId() == FStatsViewColumns::DiffColumnID); const FStatsNode& StatsNode = static_cast<const FStatsNode&>(Node); return StatsNode.GetTextForAggregatedStatsDiff(); } }
696 Объявляет — TSharedRef<ITableCellValueFormatter> Formatter = MakeShared<FDiffValueFormatter>();
697 Вызывает Column.SetValueFormatter(Formatter)
699 Объявляет — TSharedRef<ITableCellValueSorter> Sorter = MakeShared<FSorterByDoubleValue>(ColumnRef);
700 Вызывает Column.SetValueSorter(Sorter)
701 Вызывает Column.SetInitialSortMode(EColumnSortMode::Descending)
703 Возвращает ColumnRef
```

<a id="sym-979062"></a>

## UE::Insights::TimingProfiler::FStatsViewColumnFactory::CreateDiffColumn::FDiffValueGetter::GetValue

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/StatsViewColumnFactory.cpp, строка 676 · function

```
const TOptional<FTableCellValue> UE::Insights::TimingProfiler::FStatsViewColumnFactory::CreateDiffColumn::FDiffValueGetter::GetValue(const FTableColumn & Column,const FBaseTreeNode & Node) const
```

AST · строки 676–681

```
678 Вызывает ensure(Column.GetId() == FStatsViewColumns::DiffColumnID)
679 Объявляет — const FStatsNode& StatsNode = static_cast<const FStatsNode&>(Node);
680 Возвращает TOptional<FTableCellValue>(FTableCellValue(StatsNode.GetAggregatedStats().DoubleStats.Max - StatsNode.GetAggregatedStats().DoubleStats.Min))
```

<a id="sym-979063"></a>

## UE::Insights::TimingProfiler::FStatsViewColumnFactory::CreateDiffColumn::FDiffValueFormatter::FormatValue

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/StatsViewColumnFactory.cpp, строка 689 · function

```
FText UE::Insights::TimingProfiler::FStatsViewColumnFactory::CreateDiffColumn::FDiffValueFormatter::FormatValue(const FTableColumn & Column,const FBaseTreeNode & Node) const
```

AST · строки 689–694

```
691 Вызывает ensure(Column.GetId() == FStatsViewColumns::DiffColumnID)
692 Объявляет — const FStatsNode& StatsNode = static_cast<const FStatsNode&>(Node);
693 Возвращает StatsNode.GetTextForAggregatedStatsDiff()
```

<a id="sym-979064"></a>

## UE::Insights::TimingProfiler::FStatsViewColumnFactory::CreateStatsViewColumns

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/StatsViewColumnFactory.h, строка 37 · prototype

```
void UE::Insights::TimingProfiler::FStatsViewColumnFactory::CreateStatsViewColumns(TArray<TSharedRef<FTableColumn>> & Columns)
```

[Разбор связанной реализации](symbols-0980.md#sym-979030)

<a id="sym-979065"></a>

## UE::Insights::TimingProfiler::FStatsViewColumnFactory::CreateNameColumn

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/StatsViewColumnFactory.h, строка 39 · prototype

```
TSharedRef<FTableColumn> UE::Insights::TimingProfiler::FStatsViewColumnFactory::CreateNameColumn()
```

[Разбор связанной реализации](symbols-0980.md#sym-979031)

<a id="sym-979066"></a>

## UE::Insights::TimingProfiler::FStatsViewColumnFactory::CreateMetaGroupNameColumn

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/StatsViewColumnFactory.h, строка 40 · prototype

```
TSharedRef<FTableColumn> UE::Insights::TimingProfiler::FStatsViewColumnFactory::CreateMetaGroupNameColumn()
```

[Разбор связанной реализации](symbols-0980.md#sym-979032)

<a id="sym-979067"></a>

## UE::Insights::TimingProfiler::FStatsViewColumnFactory::CreateTypeColumn

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/StatsViewColumnFactory.h, строка 41 · prototype

```
TSharedRef<FTableColumn> UE::Insights::TimingProfiler::FStatsViewColumnFactory::CreateTypeColumn()
```

[Разбор связанной реализации](symbols-0980.md#sym-979034)

<a id="sym-979068"></a>

## UE::Insights::TimingProfiler::FStatsViewColumnFactory::CreateDataTypeColumn

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/StatsViewColumnFactory.h, строка 42 · prototype

```
TSharedRef<FTableColumn> UE::Insights::TimingProfiler::FStatsViewColumnFactory::CreateDataTypeColumn()
```

[Разбор связанной реализации](symbols-0980.md#sym-979036)

<a id="sym-979069"></a>

## UE::Insights::TimingProfiler::FStatsViewColumnFactory::CreateCountColumn

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/StatsViewColumnFactory.h, строка 43 · prototype

```
TSharedRef<FTableColumn> UE::Insights::TimingProfiler::FStatsViewColumnFactory::CreateCountColumn()
```

[Разбор связанной реализации](symbols-0980.md#sym-979038)

<a id="sym-979070"></a>

## UE::Insights::TimingProfiler::FStatsViewColumnFactory::CreateSumColumn

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/StatsViewColumnFactory.h, строка 44 · prototype

```
TSharedRef<FTableColumn> UE::Insights::TimingProfiler::FStatsViewColumnFactory::CreateSumColumn()
```

[Разбор связанной реализации](symbols-0980.md#sym-979040)

<a id="sym-979071"></a>

## UE::Insights::TimingProfiler::FStatsViewColumnFactory::CreateMaxColumn

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/StatsViewColumnFactory.h, строка 45 · prototype

```
TSharedRef<FTableColumn> UE::Insights::TimingProfiler::FStatsViewColumnFactory::CreateMaxColumn()
```

[Разбор связанной реализации](symbols-0980.md#sym-979043)

<a id="sym-979072"></a>

## UE::Insights::TimingProfiler::FStatsViewColumnFactory::CreateUpperQuartileColumn

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/StatsViewColumnFactory.h, строка 46 · prototype

```
TSharedRef<FTableColumn> UE::Insights::TimingProfiler::FStatsViewColumnFactory::CreateUpperQuartileColumn()
```

[Разбор связанной реализации](symbols-0980.md#sym-979046)

<a id="sym-979073"></a>

## UE::Insights::TimingProfiler::FStatsViewColumnFactory::CreateAverageColumn

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/StatsViewColumnFactory.h, строка 47 · prototype

```
TSharedRef<FTableColumn> UE::Insights::TimingProfiler::FStatsViewColumnFactory::CreateAverageColumn()
```

[Разбор связанной реализации](symbols-0980.md#sym-979049)

<a id="sym-979074"></a>

## UE::Insights::TimingProfiler::FStatsViewColumnFactory::CreateMedianColumn

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/StatsViewColumnFactory.h, строка 48 · prototype

```
TSharedRef<FTableColumn> UE::Insights::TimingProfiler::FStatsViewColumnFactory::CreateMedianColumn()
```

[Разбор связанной реализации](symbols-0980.md#sym-979052)

<a id="sym-979075"></a>

## UE::Insights::TimingProfiler::FStatsViewColumnFactory::CreateLowerQuartileColumn

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/StatsViewColumnFactory.h, строка 49 · prototype

```
TSharedRef<FTableColumn> UE::Insights::TimingProfiler::FStatsViewColumnFactory::CreateLowerQuartileColumn()
```

[Разбор связанной реализации](symbols-0980.md#sym-979055)

<a id="sym-979076"></a>

## UE::Insights::TimingProfiler::FStatsViewColumnFactory::CreateMinColumn

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/StatsViewColumnFactory.h, строка 50 · prototype

```
TSharedRef<FTableColumn> UE::Insights::TimingProfiler::FStatsViewColumnFactory::CreateMinColumn()
```

[Разбор связанной реализации](symbols-0980.md#sym-979058)

<a id="sym-979077"></a>

## UE::Insights::TimingProfiler::FStatsViewColumnFactory::CreateDiffColumn

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/StatsViewColumnFactory.h, строка 51 · prototype

```
TSharedRef<FTableColumn> UE::Insights::TimingProfiler::FStatsViewColumnFactory::CreateDiffColumn()
```

[Разбор связанной реализации](symbols-0980.md#sym-979061)

<a id="sym-979078"></a>

## UE::Insights::TimingProfiler::FThreadTimingViewCommands::FThreadTimingViewCommands

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/ThreadTimingSharedState.cpp, строка 44 · prototype

```
UE::Insights::TimingProfiler::FThreadTimingViewCommands::FThreadTimingViewCommands()
```

[Разбор связанной реализации](symbols-0980.md#sym-979081)

<a id="sym-979079"></a>

## UE::Insights::TimingProfiler::FThreadTimingViewCommands::~FThreadTimingViewCommands

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/ThreadTimingSharedState.cpp, строка 45 · function

```
UE::Insights::TimingProfiler::FThreadTimingViewCommands::~FThreadTimingViewCommands()
```

AST · строки 45–45

```
45 Пустое тело функции.
```

<a id="sym-979080"></a>

## UE::Insights::TimingProfiler::FThreadTimingViewCommands::RegisterCommands

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/ThreadTimingSharedState.cpp, строка 46 · prototype

```
void UE::Insights::TimingProfiler::FThreadTimingViewCommands::RegisterCommands()
```

Реализация для этой записи пока не установлена.

<a id="sym-979081"></a>

## UE::Insights::TimingProfiler::FThreadTimingViewCommands::FThreadTimingViewCommands

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/ThreadTimingSharedState.cpp, строка 85 · function

```
UE::Insights::TimingProfiler::FThreadTimingViewCommands::FThreadTimingViewCommands()
```

AST · строки 85–92

```
86 Инициализирует — : TCommands<FThreadTimingViewCommands>( TEXT("ThreadTimingViewCommands"), NSLOCTEXT("Contexts", "ThreadTimingViewCommands", "Insights - Timing View - Threads"), NAME_None, FInsightsStyle::GetStyleSetName())
91 Пустое тело функции.
```

<a id="sym-979082"></a>

## UE::Insights::TimingProfiler::FThreadTimingViewCommands::RegisterCommands

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/ThreadTimingSharedState.cpp, строка 98 · function

```
UE_DISABLE_OPTIMIZATION_SHIP void UE::Insights::TimingProfiler::FThreadTimingViewCommands::RegisterCommands()
```

AST · строки 98–165

```
100 Вызывает UI_COMMAND(ResetToDefaultValues, "Reset To Default", "Resets all track settings back to their default state.", EUserInterfaceActionType::Button, FInputChord())
106 Вызывает UI_COMMAND(ShowHideAllGpuTracks, "GPU Track(s)", "Shows/hides the GPU track(s).", EUserInterfaceActionType::ToggleButton, FInputChord(EKeys::Y))
112 Вызывает UI_COMMAND(Command_ShowWorkTracks, "Show GPU Work Track(s)", "Shows/hides the GPU Work header track(s).", EUserInterfaceActionType::ToggleButton, FInputChord())
118 Вызывает UI_COMMAND(Command_ShowGpuWorkOverlays, "Show GPU Work Overlays", "Extends the visualization of GPU work events over the GPU timing tracks.", EUserInterfaceActionType::ToggleButton, FInputChord())
124 Вызывает UI_COMMAND(Command_ShowGpuWorkExtendedLines, "Show GPU Work Extended Lines", "Shows/hides the extended vertical lines at the edges of each GPU work event.", EUserInterfaceActionType::ToggleButton, FInputChord())
130 Вызывает UI_COMMAND(Command_ShowGpuFenceRelations, "Show GPU Fences Relations", "If enabled, relations between signal and wait fences will be displayed when selecting a timing event in a GPU timing track.", EUserInterfaceActionType::ToggleButton, FInputChord())
136 Вызывает UI_COMMAND(Command_ShowGpuFencesTrack, "Show GPU Fences Track(s)", "Shows/hides the GPU fences header tracks.", EUserInterfaceActionType::ToggleButton, FInputChord())
142 Вызывает UI_COMMAND(Command_ShowGpuFencesExtendedLines, "Show GPU Fences Extended Lines", "Shows/hides the extended vertical lines at the location of GPU fences.", EUserInterfaceActionType::ToggleButton, FInputChord())
148 Вызывает UI_COMMAND(ShowHideAllVerseTracks, "Verse Sampling Track", "Shows/hides the Verse Sampling track.", EUserInterfaceActionType::ToggleButton, FInputChord(EKeys::V, EModifierKey::Shift))
154 Вызывает UI_COMMAND(ShowHideAllCpuTracks, "CPU Thread Tracks", "Shows/hides all CPU tracks (and all CPU thread groups).", EUserInterfaceActionType::ToggleButton, FInputChord(EKeys::U))
160 Вызывает UI_COMMAND(ShowHideAllCpuSamplingTracks, "CPU Stack Sampling Tracks", "Shows/hides all CPU Stack Sampling thread tracks.", EUserInterfaceActionType::ToggleButton, FInputChord())
```

<a id="sym-979083"></a>

## UE::Insights::TimingProfiler::FThreadTimingSharedState::FThreadTimingSharedState

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/ThreadTimingSharedState.cpp, строка 172 · function

```
UE_ENABLE_OPTIMIZATION_SHIP UE::Insights::TimingProfiler::FThreadTimingSharedState::FThreadTimingSharedState(STimingView * InTimingView)
```

AST · строки 172–177

```
173 Инициализирует — : TimingView(InTimingView) , TimingViewSettings(MakeShared<FTimingViewLocalSettings>())
176 Вызывает check(TimingView != nullptr)
```

<a id="sym-979084"></a>

## UE::Insights::TimingProfiler::FThreadTimingSharedState::GetGpuTrack

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/ThreadTimingSharedState.cpp, строка 181 · function

```
TSharedPtr<FGpuQueueTimingTrack> UE::Insights::TimingProfiler::FThreadTimingSharedState::GetGpuTrack(uint32 InQueueId)
```

AST · строки 181–185

```
183 Объявляет — TSharedPtr<FGpuQueueTimingTrack>* const TrackPtrPtr = GpuTracks.Find(InQueueId);
184 Возвращает TrackPtrPtr ? *TrackPtrPtr : nullptr
```

<a id="sym-979085"></a>

## UE::Insights::TimingProfiler::FThreadTimingSharedState::IsOldGpu1TrackVisible

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/ThreadTimingSharedState.cpp, строка 189 · function

```
bool UE::Insights::TimingProfiler::FThreadTimingSharedState::IsOldGpu1TrackVisible() const
```

AST · строки 189–192

```
191 Возвращает OldGpu1Track != nullptr && OldGpu1Track->IsVisible()
```

<a id="sym-979086"></a>

## UE::Insights::TimingProfiler::FThreadTimingSharedState::IsOldGpu2TrackVisible

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/ThreadTimingSharedState.cpp, строка 196 · function

```
bool UE::Insights::TimingProfiler::FThreadTimingSharedState::IsOldGpu2TrackVisible() const
```

AST · строки 196–199

```
198 Возвращает OldGpu2Track != nullptr && OldGpu2Track->IsVisible()
```

<a id="sym-979087"></a>

## UE::Insights::TimingProfiler::FThreadTimingSharedState::IsAnyGpuTrackVisible

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/ThreadTimingSharedState.cpp, строка 203 · function

```
bool UE::Insights::TimingProfiler::FThreadTimingSharedState::IsAnyGpuTrackVisible() const
```

AST · строки 203–217

```
205 Если (IsOldGpu1TrackVisible() || IsOldGpu2TrackVisible())
207   Возвращает true
209 Перебор — for (const auto& KV : GpuTracks)
211   Если (KV.Value->IsVisible())
213     Возвращает true
216 Возвращает false
```

<a id="sym-979088"></a>

## UE::Insights::TimingProfiler::FThreadTimingSharedState::IsGpuTrackVisible

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/ThreadTimingSharedState.cpp, строка 221 · function

```
bool UE::Insights::TimingProfiler::FThreadTimingSharedState::IsGpuTrackVisible(uint32 InQueueId) const
```

AST · строки 221–225

```
223 Объявляет — const TSharedPtr<FGpuQueueTimingTrack>* const TrackPtrPtr = GpuTracks.Find(InQueueId);
224 Возвращает TrackPtrPtr && (*TrackPtrPtr)->IsVisible()
```

<a id="sym-979089"></a>

## UE::Insights::TimingProfiler::FThreadTimingSharedState::IsVerseSamplingTrackVisible

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/ThreadTimingSharedState.cpp, строка 229 · function

```
bool UE::Insights::TimingProfiler::FThreadTimingSharedState::IsVerseSamplingTrackVisible() const
```

AST · строки 229–232

```
231 Возвращает VerseSamplingTrack != nullptr && VerseSamplingTrack->IsVisible()
```

<a id="sym-979090"></a>

## UE::Insights::TimingProfiler::FThreadTimingSharedState::GetVisibleGpuQueues

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/ThreadTimingSharedState.cpp, строка 236 · function

```
void UE::Insights::TimingProfiler::FThreadTimingSharedState::GetVisibleGpuQueues(TSet<uint32> & OutSet) const
```

AST · строки 236–247

```
238 Вызывает OutSet.Reset()
239 Перебор — for (const auto& KV : GpuTracks)
241   Объявляет — const FGpuQueueTimingTrack& Track = *KV.Value;
242   Если (Track.IsVisible())
244     Вызывает OutSet.Add(KV.Key)
```

<a id="sym-979091"></a>

## UE::Insights::TimingProfiler::FThreadTimingSharedState::GetCpuTrack

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/ThreadTimingSharedState.cpp, строка 251 · function

```
TSharedPtr<FCpuTimingTrack> UE::Insights::TimingProfiler::FThreadTimingSharedState::GetCpuTrack(uint32 InThreadId)
```

AST · строки 251–255

```
253 Объявляет — TSharedPtr<FCpuTimingTrack>* const TrackPtrPtr = CpuTracks.Find(InThreadId);
254 Возвращает TrackPtrPtr ? *TrackPtrPtr : nullptr
```

<a id="sym-979092"></a>

## UE::Insights::TimingProfiler::FThreadTimingSharedState::IsCpuTrackVisible

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/ThreadTimingSharedState.cpp, строка 259 · function

```
bool UE::Insights::TimingProfiler::FThreadTimingSharedState::IsCpuTrackVisible(uint32 InThreadId) const
```

AST · строки 259–263

```
261 Объявляет — const TSharedPtr<FCpuTimingTrack>* const TrackPtrPtr = CpuTracks.Find(InThreadId);
262 Возвращает TrackPtrPtr && (*TrackPtrPtr)->IsVisible()
```

<a id="sym-979093"></a>

## UE::Insights::TimingProfiler::FThreadTimingSharedState::GetVisibleCpuThreads

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/ThreadTimingSharedState.cpp, строка 267 · function

```
void UE::Insights::TimingProfiler::FThreadTimingSharedState::GetVisibleCpuThreads(TSet<uint32> & OutSet) const
```

AST · строки 267–278

```
269 Вызывает OutSet.Reset()
270 Перебор — for (const auto& KV : CpuTracks)
272   Объявляет — const FCpuTimingTrack& Track = *KV.Value;
273   Если (Track.IsVisible())
275     Вызывает OutSet.Add(KV.Key)
```

<a id="sym-979094"></a>

## UE::Insights::TimingProfiler::FThreadTimingSharedState::GetCpuSamplingTrack

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/ThreadTimingSharedState.cpp, строка 282 · function

```
TSharedPtr<FCpuStackSampleTimingTrack> UE::Insights::TimingProfiler::FThreadTimingSharedState::GetCpuSamplingTrack(uint32 InSystemThreadId)
```

AST · строки 282–286

```
284 Объявляет — TSharedPtr<FCpuStackSampleTimingTrack>* const TrackPtrPtr = CpuStackSampleTracks.Find(InSystemThreadId);
285 Возвращает TrackPtrPtr ? *TrackPtrPtr : nullptr
```

<a id="sym-979095"></a>

## UE::Insights::TimingProfiler::FThreadTimingSharedState::IsCpuSamplingTrackVisible

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/ThreadTimingSharedState.cpp, строка 290 · function

```
bool UE::Insights::TimingProfiler::FThreadTimingSharedState::IsCpuSamplingTrackVisible(uint32 InSystemThreadId) const
```

AST · строки 290–294

```
292 Объявляет — const TSharedPtr<FCpuStackSampleTimingTrack>* const TrackPtrPtr = CpuStackSampleTracks.Find(InSystemThreadId);
293 Возвращает TrackPtrPtr && (*TrackPtrPtr)->IsVisible()
```

<a id="sym-979096"></a>

## UE::Insights::TimingProfiler::FThreadTimingSharedState::GetVisibleCpuSamplingThreads

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/ThreadTimingSharedState.cpp, строка 298 · function

```
void UE::Insights::TimingProfiler::FThreadTimingSharedState::GetVisibleCpuSamplingThreads(TSet<uint32> & OutSet) const
```

AST · строки 298–309

```
300 Вызывает OutSet.Reset()
301 Перебор — for (const auto& KV : CpuStackSampleTracks)
303   Объявляет — const FCpuStackSampleTimingTrack& Track = *KV.Value;
304   Если (Track.IsVisible())
306     Вызывает OutSet.Add(KV.Key)
```

<a id="sym-979097"></a>

## UE::Insights::TimingProfiler::FThreadTimingSharedState::GetVisibleTimelineIndexes

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/ThreadTimingSharedState.cpp, строка 313 · function

```
void UE::Insights::TimingProfiler::FThreadTimingSharedState::GetVisibleTimelineIndexes(TSet<uint32> & OutSet) const
```

AST · строки 313–349

```
315 Вызывает OutSet.Reset()
317 Если (OldGpu1Track.IsValid() && OldGpu1Track->IsVisible())
319   Вызывает OutSet.Add(OldGpu1Track->GetTimelineIndex())
322 Если (OldGpu2Track.IsValid() && OldGpu2Track->IsVisible())
324   Вызывает OutSet.Add(OldGpu2Track->GetTimelineIndex())
327 Перебор — for (const auto& KV : GpuTracks)
329   Объявляет — const FGpuQueueTimingTrack& Track = *KV.Value;
330   Если (Track.IsVisible())
332     Вызывает OutSet.Add(Track.GetTimelineIndex())
336 Если (VerseSamplingTrack.IsValid() && VerseSamplingTrack->IsVisible())
338   Вызывает OutSet.Add(VerseSamplingTrack->GetTimelineIndex())
341 Перебор — for (const auto& KV : CpuTracks)
343   Объявляет — const FCpuTimingTrack& Track = *KV.Value;
344   Если (Track.IsVisible())
346     Вызывает OutSet.Add(Track.GetTimelineIndex())
```

<a id="sym-979098"></a>

## UE::Insights::TimingProfiler::FThreadTimingSharedState::ResetToDefaultValues

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/ThreadTimingSharedState.cpp, строка 353 · function

```
void UE::Insights::TimingProfiler::FThreadTimingSharedState::ResetToDefaultValues()
```

AST · строки 353–377

```
356 Вызывает TimingViewSettings->Reset()
358 Если (TimingView && TimingView->GetName() == FInsightsManagerTabs::TimingProfilerTabId)
361   Вызывает ShowAllGpuTracks()
362   Вызывает ShowAllVerseTracks()
363   Вызывает ShowAllCpuTracks()
364   Вызывает ShowAllCpuSamplingTracks()
366 Иначе
368   Вызывает HideAllGpuTracks()
369   Вызывает HideAllVerseTracks()
370   Вызывает HideAllCpuTracks()
371   Вызывает HideAllCpuSamplingTracks()
375 Вызывает SetGpuWorkTracksVisibility(AreGpuWorkTracksVisible())
376 Вызывает SetGpuFencesTracksVisibility(AreGpuFencesTracksVisible())
```

<a id="sym-979099"></a>

## UE::Insights::TimingProfiler::FThreadTimingSharedState::AreCpuSamplingTracksAvailable

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/ThreadTimingSharedState.cpp, строка 381 · function

```
bool UE::Insights::TimingProfiler::FThreadTimingSharedState::AreCpuSamplingTracksAvailable() const
```

Результат определяет оператор > для левого операнда CpuStackSamplingTimelineCount и правого операнда 0.

AST · строки 381–384

```
383 Возвращает CpuStackSamplingTimelineCount > 0
```

<a id="sym-979100"></a>

## UE::Insights::TimingProfiler::FThreadTimingSharedState::AreVerseTracksAvailable

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/ThreadTimingSharedState.cpp, строка 388 · function

```
bool UE::Insights::TimingProfiler::FThreadTimingSharedState::AreVerseTracksAvailable() const
```

AST · строки 388–402

```
390 Объявляет — TSharedPtr<const TraceServices::IAnalysisSession> Session = FInsightsManager::Get()->GetSession();
391 Если (Session.IsValid())
393   Объявляет — const TraceServices::ITimingProfilerProvider* TimingProfilerProvider = TraceServices::ReadTimingProfilerProvider(*Session.Get());
394   Если (TimingProfilerProvider)
396     Объявляет — TraceServices::FAnalysisSessionReadScope SessionReadScope(*Session.Get());
397     Возвращает TimingProfilerProvider->HasVerseTiming()
401 Возвращает false
```

<a id="sym-979101"></a>

## UE::Insights::TimingProfiler::FThreadTimingSharedState::OnBeginSession

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/ThreadTimingSharedState.cpp, строка 406 · function

```
void UE::Insights::TimingProfiler::FThreadTimingSharedState::OnBeginSession(Timing::ITimingViewSession & InSession)
```

AST · строки 406–443

```
408 Если (&InSession != TimingView)
410   Завершает вызов без значения
413 Если (TimingView && (TimingView->GetName() == FInsightsManagerTabs::TimingProfilerTabId || TimingView->GetName() == FInsightsManagerTabs::LoadingProfilerTabId || TimingView->GetName() == FInsightsManagerTabs::MemoryProfilerTabId))
418   Записывает в TimingViewSettings значение MakeShared<FTimingViewPersistentSettings>(TimingView->GetName())
420 Иначе
422   Записывает в TimingViewSettings значение MakeShared<FTimingViewLocalSettings>()
424   Вызывает TimingViewSettings->SetToggleOption(FTimingViewSettings::Option_ShowAllCpuTracks, false)
425   Вызывает TimingViewSettings->SetToggleOption(FTimingViewSettings::Option_ShowAllCpuSamplingTracks, false)
426   Вызывает TimingViewSettings->SetToggleOption(FTimingViewSettings::Option_ShowAllGpuTracks, false)
427   Вызывает TimingViewSettings->SetToggleOption(FTimingViewSettings::Option_ShowAllVerseTracks, false)
430 Записывает в OldGpu1Track значение nullptr
431 Записывает в OldGpu2Track значение nullptr
432 Вызывает GpuTracks.Reset()
433 Вызывает CpuTracks.Reset()
434 Вызывает ThreadGroups.Reset()
436 Записывает в TimingProfilerTimelineCount значение 0
437 Записывает в LoadTimeProfilerTimelineCount значение 0
439 Если (TimingView)
441   Вызывает TimingView->OnSelectedEventChanged().AddSP(this, &FThreadTimingSharedState::OnTimingEventSelected)
```

<a id="sym-979102"></a>

## UE::Insights::TimingProfiler::FThreadTimingSharedState::OnEndSession

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/ThreadTimingSharedState.cpp, строка 447 · function

```
void UE::Insights::TimingProfiler::FThreadTimingSharedState::OnEndSession(Timing::ITimingViewSession & InSession)
```

AST · строки 447–467

```
449 Если (&InSession != TimingView)
451   Завершает вызов без значения
454 Записывает в OldGpu1Track значение nullptr
455 Записывает в OldGpu2Track значение nullptr
456 Вызывает GpuTracks.Reset()
457 Вызывает CpuTracks.Reset()
458 Вызывает ThreadGroups.Reset()
460 Записывает в TimingProfilerTimelineCount значение 0
461 Записывает в LoadTimeProfilerTimelineCount значение 0
463 Если (TimingView)
465   Вызывает TimingView->OnSelectedEventChanged().RemoveAll(this)
```

<a id="sym-979103"></a>

## UE::Insights::TimingProfiler::FThreadTimingSharedState::Tick

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/ThreadTimingSharedState.cpp, строка 471 · function

```
void UE::Insights::TimingProfiler::FThreadTimingSharedState::Tick(Timing::ITimingViewSession & InSession,const TraceServices::IAnalysisSession & InAnalysisSession)
```

AST · строки 471–728

```
473 Если (&InSession != TimingView)
475   Завершает вызов без значения
478 Объявляет — bool bTracksOrderChanged = false;
480 Объявляет — const TraceServices::ITimingProfilerProvider* TimingProfilerProvider = TraceServices::ReadTimingProfilerProvider(InAnalysisSession);
481 Объявляет — const TraceServices::ILoadTimeProfilerProvider* LoadTimeProfilerProvider = TraceServices::ReadLoadTimeProfilerProvider(InAnalysisSession);
483 Если (TimingProfilerProvider)
485   Объявляет — TraceServices::FAnalysisSessionReadScope SessionReadScope(InAnalysisSession);
487   Объявляет — const uint32 CurrentTimingProfilerTimelineCount = TimingProfilerProvider->GetTimelineCount();
488   Объявляет — const uint32 CurrentLoadTimeProfilerTimelineCount = (LoadTimeProfilerProvider) ? LoadTimeProfilerProvider->GetTimelineCount() : 0;
490   Если (CurrentTimingProfilerTimelineCount != TimingProfilerTimelineCount || CurrentLoadTimeProfilerTimelineCount != LoadTimeProfilerTimelineCount)
493     Записывает в TimingProfilerTimelineCount значение CurrentTimingProfilerTimelineCount
494     Записывает в LoadTimeProfilerTimelineCount значение CurrentLoadTimeProfilerTimelineCount
496     Вызывает LLM_SCOPE_BYTAG(Insights)
498     Объявляет — const bool bShowAllGpuTracks = TimingViewSettings->IsToggleOptionEnabled(FTimingViewSettings::Option_ShowAllGpuTracks);
501     Если (!OldGpu1Track.IsValid())
503       Объявляет — uint32 GpuTimelineIndex;
504       Если (TimingProfilerProvider->GetGpuTimelineIndex(GpuTimelineIndex))
506         Записывает в OldGpu1Track значение MakeShared<FGpuTimingTrack>(*this, TEXT("GPU"), nullptr, GpuTimelineIndex, FGpuTimingTrack::Gpu1ThreadId)
507         Вызывает OldGpu1Track->SetOrder(FTimingTrackOrder::Gpu)
508         Вызывает OldGpu1Track->SetVisibilityFlag(bShowAllGpuTracks)
509         Вызывает InSession.AddScrollableTrack(OldGpu1Track)
512     Если (!OldGpu2Track.IsValid())
514       Объявляет — uint32 GpuTimelineIndex;
515       Если (TimingProfilerProvider->GetGpu2TimelineIndex(GpuTimelineIndex))
517         Записывает в OldGpu2Track значение MakeShared<FGpuTimingTrack>(*this, TEXT("GPU2"), nullptr, GpuTimelineIndex, FGpuTimingTrack::Gpu2ThreadId)
518         Вызывает OldGpu2Track->SetOrder(FTimingTrackOrder::Gpu + 1)
519         Вызывает OldGpu2Track->SetVisibilityFlag(bShowAllGpuTracks)
520         Вызывает InSession.AddScrollableTrack(OldGpu2Track)
524     Объявляет — int32 GpuTrackOrder = FTimingTrackOrder::Gpu + 100;
525     Объявляет — int32 CpuTrackOrder = FTimingTrackOrder::Cpu;
528     Вызывает TimingProfilerProvider->EnumerateGpuQueues( [this, bShowAllGpuTracks , &InSession, &bTracksOrderChanged, &GpuTrackOrder] (const TraceServices::FGpuQueueInfo& QueueInfo) { // Check if there is an available GPU track for this queue. TSharedPtr<FGpuQueueTimingTrack>* TrackPtrPtr = GpuTracks.Find(QueueInfo.Id); if (TrackPtrPtr == nullptr) { // Create new Timing Events track for the GPU Queue. TSharedPtr<FGpuQueueTimingTrack> Track = MakeShared<FGpuQueueTimingTrack>(*this, QueueInfo.GetDisplayName(), QueueInfo.TimelineIndex, QueueInfo.Id); Track->SetOrder(GpuTrackOrder); Track->SetVisibilityFlag(bShowAllGpuTracks); GpuTracks.Add(QueueInfo.Id, Track); InSession.AddScrollableTrack(Track); if (AreGpuWorkTracksVisible()) { // Create the GPU Work track and attach it to the GPU queue track. const FString WorkTrackName = FString::Printf(TEXT("GPU%u - %s %u - WORK"), QueueInfo.GPU, QueueInfo.Name, QueueInfo.Index); TSharedRef<FGpuQueueWorkTimingTrack> WorkTrack = MakeShared<FGpuQueueWorkTimingTrack>(*this, WorkTrackName, QueueInfo.WorkTimelineIndex, QueueInfo.Id); WorkTrack->SetLocation(Track->GetLocation()); WorkTrack->SetParentTrack(Track); Track->AddChildTrack(WorkTrack); } if (AreGpuFencesTracksVisible()) { const FString FencesTrackName = FString::Printf(TEXT("GPU%u - %s %u - Fences"), QueueInfo.GPU, QueueInfo.Name, QueueInfo.Index); TSharedRef<FGpuFencesTimingTrack> FencesTrack = MakeShared<FGpuFencesTimingTrack>(*this, FencesTrackName, QueueInfo.Id); FencesTrack->SetLocation(Track->GetLocation()); FencesTrack->SetParentTrack(Track); Track->AddChildTrack(FencesTrack); } } else { TSharedPtr<FGpuQueueTimingTrack> Track = *TrackPtrPtr; if (Track->GetOrder() != GpuTrackOrder) { Track->SetOrder(GpuTrackOrder); bTracksOrderChanged = true; } } GpuTrackOrder += 100; })
575     Если (!VerseSamplingTrack.IsValid())
577       Объявляет — uint32 VerseTimelineIndex;
578       Если (TimingProfilerProvider->GetVerseTimelineIndex(VerseTimelineIndex))
580         Записывает в VerseSamplingTrack значение MakeShared<FVerseTimingTrack>(*this, TEXT("Verse Sampling"), VerseTimelineIndex)
581         Вызывает VerseSamplingTrack->SetOrder(FTimingTrackOrder::Cpu - 100)
582         Объявляет — const bool bShowAllVerseTracks = TimingViewSettings->IsToggleOptionEnabled(FTimingViewSettings::Option_ShowAllVerseTracks);
583         Вызывает VerseSamplingTrack->SetVisibilityFlag(bShowAllVerseTracks)
584         Вызывает InSession.AddScrollableTrack(VerseSamplingTrack)
589     Объявляет — const TraceServices::IThreadProvider& ThreadProvider = TraceServices::ReadThreadProvider(InAnalysisSession);
590     Вызывает ThreadProvider.EnumerateThreads( [this, &InSession, &bTracksOrderChanged, &CpuTrackOrder, TimingProfilerProvider, LoadTimeProfilerProvider] (const TraceServices::FThreadInfo& ThreadInfo) { // Check if this thread is part of a group? const TCHAR* GroupName = ThreadInfo.GroupName; if (!GroupName || *GroupName == 0) { GroupName = ThreadInfo.Name; } if (!GroupName || *GroupName == 0) { GroupName = TEXT("Other Threads"); } if (!ThreadGroups.Contains(GroupName)) { // Note: The GroupName pointer should be valid for the duration of the session. ThreadGroups.Add(GroupName, { GroupName, 0, CpuTrackOrder }); } else { FThreadGroup& ThreadGroup = ThreadGroups[GroupName]; ThreadGroup.Order = CpuTrackOrder; } const bool bIsGroupVisible = TimingViewSettings->HasCpuThreadGroup(GroupName) ? TimingViewSettings->IsCpuThreadGroupVisible(GroupName) : TimingViewSettings->IsToggleOptionEnabled(FTimingViewSettings::Option_ShowAllCpuTracks); // Check if there is an available Asset Loading track for this thread. bool bIsLoadingThread = false; uint32 LoadingTimelineIndex; if (LoadTimeProfilerProvider && LoadTimeProfilerProvider->GetCpuThreadTimelineIndex(ThreadInfo.Id, LoadingTimelineIndex)) { bIsLoadingThread = true; } // Check if there is an available CPU track for this thread. uint32 CpuTimelineIndex; if (TimingProfilerProvider->GetCpuThreadTimelineIndex(ThreadInfo.Id, CpuTimelineIndex)) { TSharedPtr<FCpuTimingTrack>* TrackPtrPtr = CpuTracks.Find(ThreadInfo.Id); if (TrackPtrPtr == nullptr) { FString TrackName(ThreadInfo.Name && *ThreadInfo.Name ? ThreadInfo.Name : FString::Printf(TEXT("Thread %u"), ThreadInfo.Id)); // Create new Timing Events track for the CPU thread. TSharedPtr<FCpuTimingTrack> Track = MakeShared<FCpuTimingTrack>(*this, TrackName, GroupName, CpuTimelineIndex, ThreadInfo.Id); Track->SetOrder(CpuTrackOrder); CpuTracks.Add(ThreadInfo.Id, Track); FThreadGroup& ThreadGroup = ThreadGroups[GroupName]; ThreadGroup.NumTimelines++; if (bIsLoadingThread && TimingView && TimingView->GetName() == FInsightsManagerTabs::LoadingProfilerTabId) { Track->SetVisibilityFlag(true); } else { Track->SetVisibilityFlag(bIsGroupVisible); } InSession.AddScrollableTrack(Track); } else { TSharedPtr<FCpuTimingTrack> Track = *TrackPtrPtr; if (Track->GetOrder() != CpuTrackOrder) { Track->SetOrder(CpuTrackOrder); bTracksOrderChanged = true; } } } constexpr int32 OrderIncrement = FTimingTrackOrder::GroupRange / 1000; // distribute max 1000 tracks in the order group range static_assert(OrderIncrement >= 1, "Order group range too small"); CpuTrackOrder += OrderIncrement; })
675 Объявляет — const TraceServices::IStackSamplesProvider* StackSamplesProvider = TraceServices::ReadStackSamplesProvider(InAnalysisSession);
676 Если (StackSamplesProvider)
678   Объявляет — TraceServices::FProviderReadScopeLock _(*StackSamplesProvider);
680   Объявляет — const uint32 CurrentTimelineCount = StackSamplesProvider->GetTimelineCount();
682   Если (CurrentTimelineCount != CpuStackSamplingTimelineCount)
684     Записывает в CpuStackSamplingTimelineCount значение CurrentTimelineCount
686     Вызывает LLM_SCOPE_BYTAG(Insights)
688     Объявляет — int32 CpuStackSampleTrackOrder = FTimingTrackOrder::Cpu + FTimingTrackOrder::GroupRange;
690     Вызывает StackSamplesProvider->EnumerateTimelines( [this, &InSession, &bTracksOrderChanged, &CpuStackSampleTrackOrder] (const TraceServices::FStackSampleTimeline& Timeline, const TraceServices::FStackSampleThread& Thread) { const bool bIsAllCpuSamplingTracksEnabled = IsAllCpuSamplingTracksToggleOn(); TSharedPtr<FCpuStackSampleTimingTrack>* TrackPtrPtr = CpuStackSampleTracks.Find(Thread.SystemThreadId); if (TrackPtrPtr == nullptr) { FString TrackName(Thread.Name && *Thread.Name ? Thread.Name : FString::Printf(TEXT("Sampling Thread 0x%X"), Thread.SystemThreadId)); TSharedPtr<FCpuStackSampleTimingTrack> Track = MakeShared<FCpuStackSampleTimingTrack>(*this, TrackName, Thread.SystemThreadId); Track->SetOrder(CpuStackSampleTrackOrder); CpuStackSampleTracks.Add(Thread.SystemThreadId, Track); Track->SetVisibilityFlag(bIsAllCpuSamplingTracksEnabled); InSession.AddScrollableTrack(Track); } else { TSharedPtr<FCpuStackSampleTimingTrack> Track = *TrackPtrPtr; Track->SetVisibilityFlag(bIsAllCpuSamplingTracksEnabled); if (Track->GetOrder() != CpuStackSampleTrackOrder) { Track->SetOrder(CpuStackSampleTrackOrder); bTracksOrderChanged = true; } } constexpr int32 OrderIncrement = FTimingTrackOrder::GroupRange / 1000; // distribute max 1000 tracks in the order group range static_assert(OrderIncrement >= 1, "Order group range too small"); CpuStackSampleTrackOrder += OrderIncrement; })
724 Если (bTracksOrderChanged)
726   Вызывает InSession.InvalidateScrollableTracksOrder()
```

<a id="sym-979104"></a>

## UE::Insights::TimingProfiler::FThreadTimingSharedState::Tick::__anone2a876f40102

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/ThreadTimingSharedState.cpp, строка 531 · function

```
UE::Insights::TimingProfiler::FThreadTimingSharedState::Tick::__anone2a876f40102(const TraceServices::FGpuQueueInfo& QueueInfo)
```

Лямбда AST · строки 531–572

```
529 Захват лямбды — [this, bShowAllGpuTracks , &InSession, &bTracksOrderChanged, &GpuTrackOrder]
533 Объявляет — TSharedPtr<FGpuQueueTimingTrack>* TrackPtrPtr = GpuTracks.Find(QueueInfo.Id);
534 Если (TrackPtrPtr == nullptr)
537   Объявляет — TSharedPtr<FGpuQueueTimingTrack> Track = MakeShared<FGpuQueueTimingTrack>(*this, QueueInfo.GetDisplayName(), QueueInfo.TimelineIndex, QueueInfo.Id);
538   Вызывает Track->SetOrder(GpuTrackOrder)
539   Вызывает Track->SetVisibilityFlag(bShowAllGpuTracks)
540   Вызывает GpuTracks.Add(QueueInfo.Id, Track)
541   Вызывает InSession.AddScrollableTrack(Track)
543   Если (AreGpuWorkTracksVisible())
546     Объявляет — const FString WorkTrackName = FString::Printf(TEXT("GPU%u - %s %u - WORK"), QueueInfo.GPU, QueueInfo.Name, QueueInfo.Index);
547     Объявляет — TSharedRef<FGpuQueueWorkTimingTrack> WorkTrack = MakeShared<FGpuQueueWorkTimingTrack>(*this, WorkTrackName, QueueInfo.WorkTimelineIndex, QueueInfo.Id);
548     Вызывает WorkTrack->SetLocation(Track->GetLocation())
549     Вызывает WorkTrack->SetParentTrack(Track)
550     Вызывает Track->AddChildTrack(WorkTrack)
553   Если (AreGpuFencesTracksVisible())
555     Объявляет — const FString FencesTrackName = FString::Printf(TEXT("GPU%u - %s %u - Fences"), QueueInfo.GPU, QueueInfo.Name, QueueInfo.Index);
556     Объявляет — TSharedRef<FGpuFencesTimingTrack> FencesTrack = MakeShared<FGpuFencesTimingTrack>(*this, FencesTrackName, QueueInfo.Id);
557     Вызывает FencesTrack->SetLocation(Track->GetLocation())
558     Вызывает FencesTrack->SetParentTrack(Track)
559     Вызывает Track->AddChildTrack(FencesTrack)
562 Иначе
564   Объявляет — TSharedPtr<FGpuQueueTimingTrack> Track = *TrackPtrPtr;
565   Если (Track->GetOrder() != GpuTrackOrder)
567     Вызывает Track->SetOrder(GpuTrackOrder)
568     Записывает в bTracksOrderChanged значение true
571 Обновляет GpuTrackOrder операцией += с 100
```

<a id="sym-979105"></a>

## UE::Insights::TimingProfiler::FThreadTimingSharedState::Tick::__anone2a876f40202

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/ThreadTimingSharedState.cpp, строка 593 · function

```
UE::Insights::TimingProfiler::FThreadTimingSharedState::Tick::__anone2a876f40202(const TraceServices::FThreadInfo& ThreadInfo)
```

Лямбда AST · строки 593–671

```
591 Захват лямбды — [this, &InSession, &bTracksOrderChanged, &CpuTrackOrder, TimingProfilerProvider, LoadTimeProfilerProvider]
595 Объявляет — const TCHAR* GroupName = ThreadInfo.GroupName;
596 Если (!GroupName || *GroupName == 0)
598   Записывает в GroupName значение ThreadInfo.Name
600 Если (!GroupName || *GroupName == 0)
602   Записывает в GroupName значение TEXT("Other Threads")
604 Если (!ThreadGroups.Contains(GroupName))
607   Вызывает ThreadGroups.Add(GroupName, { GroupName, 0, CpuTrackOrder })
609 Иначе
611   Объявляет — FThreadGroup& ThreadGroup = ThreadGroups[GroupName];
612   Записывает в ThreadGroup.Order значение CpuTrackOrder
615 Объявляет — const bool bIsGroupVisible = TimingViewSettings->HasCpuThreadGroup(GroupName) ? TimingViewSettings->IsCpuThreadGroupVisible(GroupName) : TimingViewSettings->IsToggleOptionEnabled(FTimingViewSettings::Option_ShowAllCpuTracks);
620 Объявляет — bool bIsLoadingThread = false;
621 Объявляет — uint32 LoadingTimelineIndex;
622 Если (LoadTimeProfilerProvider && LoadTimeProfilerProvider->GetCpuThreadTimelineIndex(ThreadInfo.Id, LoadingTimelineIndex))
624   Записывает в bIsLoadingThread значение true
628 Объявляет — uint32 CpuTimelineIndex;
629 Если (TimingProfilerProvider->GetCpuThreadTimelineIndex(ThreadInfo.Id, CpuTimelineIndex))
631   Объявляет — TSharedPtr<FCpuTimingTrack>* TrackPtrPtr = CpuTracks.Find(ThreadInfo.Id);
632   Если (TrackPtrPtr == nullptr)
634     Объявляет — FString TrackName(ThreadInfo.Name && *ThreadInfo.Name ? ThreadInfo.Name : FString::Printf(TEXT("Thread %u"), ThreadInfo.Id));
637     Объявляет — TSharedPtr<FCpuTimingTrack> Track = MakeShared<FCpuTimingTrack>(*this, TrackName, GroupName, CpuTimelineIndex, ThreadInfo.Id);
638     Вызывает Track->SetOrder(CpuTrackOrder)
639     Вызывает CpuTracks.Add(ThreadInfo.Id, Track)
641     Объявляет — FThreadGroup& ThreadGroup = ThreadGroups[GroupName];
642     Операция — ThreadGroup.NumTimelines++
644     Если (bIsLoadingThread && TimingView && TimingView->GetName() == FInsightsManagerTabs::LoadingProfilerTabId)
648       Вызывает Track->SetVisibilityFlag(true)
650     Иначе
652       Вызывает Track->SetVisibilityFlag(bIsGroupVisible)
655     Вызывает InSession.AddScrollableTrack(Track)
657   Иначе
659     Объявляет — TSharedPtr<FCpuTimingTrack> Track = *TrackPtrPtr;
660     Если (Track->GetOrder() != CpuTrackOrder)
662       Вызывает Track->SetOrder(CpuTrackOrder)
663       Записывает в bTracksOrderChanged значение true
668 Объявляет — constexpr int32 OrderIncrement = FTimingTrackOrder::GroupRange / 1000;
669 Операция — static_assert(OrderIncrement >= 1, "Order group range too small");
670 Обновляет CpuTrackOrder операцией += с OrderIncrement
```

<a id="sym-979106"></a>

## UE::Insights::TimingProfiler::FThreadTimingSharedState::Tick::__anone2a876f40302

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/ThreadTimingSharedState.cpp, строка 693 · function

```
UE::Insights::TimingProfiler::FThreadTimingSharedState::Tick::__anone2a876f40302(const TraceServices::FStackSampleTimeline& Timeline, const TraceServices::FStackSampleThread& Thread)
```

Лямбда AST · строки 693–720

```
691 Захват лямбды — [this, &InSession, &bTracksOrderChanged, &CpuStackSampleTrackOrder]
694 Объявляет — const bool bIsAllCpuSamplingTracksEnabled = IsAllCpuSamplingTracksToggleOn();
695 Объявляет — TSharedPtr<FCpuStackSampleTimingTrack>* TrackPtrPtr = CpuStackSampleTracks.Find(Thread.SystemThreadId);
696 Если (TrackPtrPtr == nullptr)
698   Объявляет — FString TrackName(Thread.Name && *Thread.Name ? Thread.Name : FString::Printf(TEXT("Sampling Thread 0x%X"), Thread.SystemThreadId));
699   Объявляет — TSharedPtr<FCpuStackSampleTimingTrack> Track = MakeShared<FCpuStackSampleTimingTrack>(*this, TrackName, Thread.SystemThreadId);
700   Вызывает Track->SetOrder(CpuStackSampleTrackOrder)
701   Вызывает CpuStackSampleTracks.Add(Thread.SystemThreadId, Track)
702   Вызывает Track->SetVisibilityFlag(bIsAllCpuSamplingTracksEnabled)
703   Вызывает InSession.AddScrollableTrack(Track)
705 Иначе
707   Объявляет — TSharedPtr<FCpuStackSampleTimingTrack> Track = *TrackPtrPtr;
708   Вызывает Track->SetVisibilityFlag(bIsAllCpuSamplingTracksEnabled)
710   Если (Track->GetOrder() != CpuStackSampleTrackOrder)
712     Вызывает Track->SetOrder(CpuStackSampleTrackOrder)
713     Записывает в bTracksOrderChanged значение true
717 Объявляет — constexpr int32 OrderIncrement = FTimingTrackOrder::GroupRange / 1000;
718 Операция — static_assert(OrderIncrement >= 1, "Order group range too small");
719 Обновляет CpuStackSampleTrackOrder операцией += с OrderIncrement
```

<a id="sym-979107"></a>

## UE::Insights::TimingProfiler::FThreadTimingSharedState::ExtendGpuTracksFilterMenu

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/ThreadTimingSharedState.cpp, строка 732 · function

```
void UE::Insights::TimingProfiler::FThreadTimingSharedState::ExtendGpuTracksFilterMenu(Timing::ITimingViewSession & InSession,FMenuBuilder & InOutMenuBuilder)
```

AST · строки 732–750

```
734 Если (&InSession != TimingView)
736   Завершает вызов без значения
739 Вызывает InOutMenuBuilder.BeginSection("GpuTracks", LOCTEXT("ContextMenu_Section_GpuTracks", "GPU Tracks"))
741 Вызывает InOutMenuBuilder.AddMenuEntry(FThreadTimingViewCommands::Get().ShowHideAllGpuTracks)
742 Вызывает InOutMenuBuilder.AddMenuEntry(FThreadTimingViewCommands::Get().Command_ShowWorkTracks)
743 Вызывает InOutMenuBuilder.AddMenuEntry(FThreadTimingViewCommands::Get().Command_ShowGpuWorkOverlays)
744 Вызывает InOutMenuBuilder.AddMenuEntry(FThreadTimingViewCommands::Get().Command_ShowGpuWorkExtendedLines)
745 Вызывает InOutMenuBuilder.AddMenuEntry(FThreadTimingViewCommands::Get().Command_ShowGpuFenceRelations)
746 Вызывает InOutMenuBuilder.AddMenuEntry(FThreadTimingViewCommands::Get().Command_ShowGpuFencesTrack)
747 Вызывает InOutMenuBuilder.AddMenuEntry(FThreadTimingViewCommands::Get().Command_ShowGpuFencesExtendedLines)
749 Вызывает InOutMenuBuilder.EndSection()
```

<a id="sym-979108"></a>

## UE::Insights::TimingProfiler::FThreadTimingSharedState::ExtendCpuTracksFilterMenu

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/ThreadTimingSharedState.cpp, строка 754 · function

```
void UE::Insights::TimingProfiler::FThreadTimingSharedState::ExtendCpuTracksFilterMenu(Timing::ITimingViewSession & InSession,FMenuBuilder & InOutMenuBuilder)
```

AST · строки 754–788

```
756 Если (&InSession != TimingView)
758   Завершает вызов без значения
761 Вызывает InOutMenuBuilder.BeginSection("CpuSamplingTracks", LOCTEXT("ContextMenu_Section_CpuSamplingTracks", "CPU Sampling Tracks"))
763 Вызывает InOutMenuBuilder.AddMenuEntry(FThreadTimingViewCommands::Get().ShowHideAllCpuSamplingTracks)
765 Вызывает InOutMenuBuilder.EndSection()
767 Вызывает InOutMenuBuilder.BeginSection("VerseTracks", LOCTEXT("ContextMenu_Section_VerseTracks", "Verse Tracks"))
769 Вызывает InOutMenuBuilder.AddMenuEntry(FThreadTimingViewCommands::Get().ShowHideAllVerseTracks)
771 Вызывает InOutMenuBuilder.EndSection()
773 Вызывает InOutMenuBuilder.BeginSection("CpuTracks", LOCTEXT("ContextMenu_Section_CpuTracks", "CPU Tracks"))
775 Вызывает InOutMenuBuilder.AddMenuEntry(FThreadTimingViewCommands::Get().ShowHideAllCpuTracks)
777 Вызывает InOutMenuBuilder.EndSection()
779 Вызывает InOutMenuBuilder.BeginSection("CpuThreadGroups", LOCTEXT("ContextMenu_Section_CpuThreadGroups", "CPU Thread Groups"))
780 Вызывает CreateThreadGroupsMenu(InOutMenuBuilder)
781 Вызывает InOutMenuBuilder.EndSection()
783 Вызывает InOutMenuBuilder.BeginSection("Misc", LOCTEXT("ContextMenu_Section_Misc", "Misc Settings"))
785 Вызывает InOutMenuBuilder.AddMenuEntry(FThreadTimingViewCommands::Get().ResetToDefaultValues)
787 Вызывает InOutMenuBuilder.EndSection()
```

<a id="sym-979109"></a>

## UE::Insights::TimingProfiler::FThreadTimingSharedState::BindCommands

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/ThreadTimingSharedState.cpp, строка 792 · function

```
void UE::Insights::TimingProfiler::FThreadTimingSharedState::BindCommands()
```

AST · строки 792–867

```
794 Вызывает FThreadTimingViewCommands::Register()
796 Если (!TimingView)
798   Завершает вызов без значения
801 Объявляет — TSharedPtr<FUICommandList> CommandList = TimingView->GetCommandList();
802 Вызывает ensure(CommandList.IsValid())
804 Вызывает CommandList->MapAction( FThreadTimingViewCommands::Get().ResetToDefaultValues, FExecuteAction::CreateSP(this, &FThreadTimingSharedState::ResetToDefaultValues))
808 Вызывает CommandList->MapAction( FThreadTimingViewCommands::Get().ShowHideAllGpuTracks, FExecuteAction::CreateSP(this, &FThreadTimingSharedState::ShowHideAllGpuTracks), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &FThreadTimingSharedState::IsAllGpuTracksToggleOn))
814 Вызывает CommandList->MapAction( FThreadTimingViewCommands::Get().Command_ShowWorkTracks, FExecuteAction::CreateSP(this, &FThreadTimingSharedState::Command_ShowGpuWorkTracks_Execute), FCanExecuteAction::CreateSP(this, &FThreadTimingSharedState::Command_ShowGpuWorkTracks_CanExecute), FIsActionChecked::CreateSP(this, &FThreadTimingSharedState::Command_ShowGpuWorkTracks_IsChecked))
820 Вызывает CommandList->MapAction( FThreadTimingViewCommands::Get().Command_ShowGpuWorkOverlays, FExecuteAction::CreateSP(this, &FThreadTimingSharedState::Command_ShowGpuWorkOverlays_Execute), FCanExecuteAction::CreateSP(this, &FThreadTimingSharedState::Command_ShowGpuWorkOverlays_CanExecute), FIsActionChecked::CreateSP(this, &FThreadTimingSharedState::Command_ShowGpuWorkOverlays_IsChecked))
826 Вызывает CommandList->MapAction( FThreadTimingViewCommands::Get().Command_ShowGpuWorkExtendedLines, FExecuteAction::CreateSP(this, &FThreadTimingSharedState::Command_ShowGpuWorkExtendedLines_Execute), FCanExecuteAction::CreateSP(this, &FThreadTimingSharedState::Command_ShowGpuWorkExtendedLines_CanExecute), FIsActionChecked::CreateSP(this, &FThreadTimingSharedState::Command_ShowGpuWorkExtendedLines_IsChecked))
832 Вызывает CommandList->MapAction( FThreadTimingViewCommands::Get().Command_ShowGpuFencesTrack, FExecuteAction::CreateSP(this, &FThreadTimingSharedState::Command_ShowGpuFencesTracks_Execute), FCanExecuteAction::CreateSP(this, &FThreadTimingSharedState::Command_ShowGpuFencesTracks_CanExecute), FIsActionChecked::CreateSP(this, &FThreadTimingSharedState::Command_ShowGpuFencesTracks_IsChecked))
838 Вызывает CommandList->MapAction( FThreadTimingViewCommands::Get().Command_ShowGpuFencesExtendedLines, FExecuteAction::CreateSP(this, &FThreadTimingSharedState::Command_ShowGpuFencesExtendedLines_Execute), FCanExecuteAction::CreateSP(this, &FThreadTimingSharedState::Command_ShowGpuFencesExtendedLines_CanExecute), FIsActionChecked::CreateSP(this, &FThreadTimingSharedState::Command_ShowGpuFencesExtendedLines_IsChecked))
844 Вызывает CommandList->MapAction( FThreadTimingViewCommands::Get().Command_ShowGpuFenceRelations, FExecuteAction::CreateSP(this, &FThreadTimingSharedState::Command_ShowGpuFencesRelations_Execute), FCanExecuteAction::CreateSP(this, &FThreadTimingSharedState::Command_ShowGpuFencesRelations_CanExecute), FIsActionChecked::CreateSP(this, &FThreadTimingSharedState::Command_ShowGpuFencesRelations_IsChecked))
850 Вызывает CommandList->MapAction( FThreadTimingViewCommands::Get().ShowHideAllVerseTracks, FExecuteAction::CreateSP(this, &FThreadTimingSharedState::ShowHideAllVerseTracks), FCanExecuteAction::CreateSP(this, &FThreadTimingSharedState::AreVerseTracksAvailable), FIsActionChecked::CreateSP(this, &FThreadTimingSharedState::IsAllVerseTracksToggleOn))
856 Вызывает CommandList->MapAction( FThreadTimingViewCommands::Get().ShowHideAllCpuTracks, FExecuteAction::CreateSP(this, &FThreadTimingSharedState::ShowHideAllCpuTracks), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &FThreadTimingSharedState::IsAllCpuTracksToggleOn))
862 Вызывает CommandList->MapAction( FThreadTimingViewCommands::Get().ShowHideAllCpuSamplingTracks, FExecuteAction::CreateSP(this, &FThreadTimingSharedState::ShowHideAllCpuSamplingTracks), FCanExecuteAction::CreateSP(this, &FThreadTimingSharedState::AreCpuSamplingTracksAvailable), FIsActionChecked::CreateSP(this, &FThreadTimingSharedState::IsAllCpuSamplingTracksToggleOn))
```

<a id="sym-979110"></a>

## UE::Insights::TimingProfiler::FThreadTimingSharedState::CreateThreadGroupsMenu

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/ThreadTimingSharedState.cpp, строка 871 · function

```
void UE::Insights::TimingProfiler::FThreadTimingSharedState::CreateThreadGroupsMenu(FMenuBuilder & InOutMenuBuilder)
```

AST · строки 871–900

```
874 Объявляет — TArray<const FThreadGroup*> SortedThreadGroups;
875 Вызывает SortedThreadGroups.Reserve(ThreadGroups.Num())
876 Перебор — for (const auto& KV : ThreadGroups)
878   Вызывает SortedThreadGroups.Add(&KV.Value)
880 Вызывает Algo::SortBy(SortedThreadGroups, &FThreadGroup::GetOrder)
882 Перебор — for (const FThreadGroup* ThreadGroupPtr : SortedThreadGroups)
884   Объявляет — const FThreadGroup& ThreadGroup = *ThreadGroupPtr;
885   Если (ThreadGroup.NumTimelines > 0)
887     Вызывает InOutMenuBuilder.AddMenuEntry( //FText::FromString(ThreadGroup.Name), FText::Format(LOCTEXT("ThreadGroupFmt", "{0} ({1})"), FText::FromString(ThreadGroup.Name), ThreadGroup.NumTimelines), TAttribute<FText>(), // no tooltip FSlateIcon(), FUIAction(FExecuteAction::CreateSP(this, &FThreadTimingSharedState::ToggleTrackVisibilityByGroup_Execute, ThreadGroup.Name), FCanExecuteAction::CreateLambda([] { return true; }), FIsActionChecked::CreateSP(this, &FThreadTimingSharedState::ToggleTrackVisibilityByGroup_IsChecked, ThreadGroup.Name)), NAME_None, EUserInterfaceActionType::ToggleButton )
```

<a id="sym-979111"></a>

## UE::Insights::TimingProfiler::FThreadTimingSharedState::CreateThreadGroupsMenu::__anone2a876f40402

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/ThreadTimingSharedState.cpp, строка 893 · function

```
UE::Insights::TimingProfiler::FThreadTimingSharedState::CreateThreadGroupsMenu::__anone2a876f40402
```

Лямбда AST · строки 893–893

```
893 Захват лямбды — []
893 Возвращает true
```

<a id="sym-979112"></a>

## UE::Insights::TimingProfiler::FThreadTimingSharedState::SetAllVerseTracksToggle

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/ThreadTimingSharedState.cpp, строка 904 · function

```
void UE::Insights::TimingProfiler::FThreadTimingSharedState::SetAllVerseTracksToggle(bool bOnOff)
```

AST · строки 904–917

```
906 Вызывает TimingViewSettings->SetToggleOption(FTimingViewSettings::Option_ShowAllVerseTracks, bOnOff)
908 Если (VerseSamplingTrack.IsValid())
910   Вызывает VerseSamplingTrack->SetVisibilityFlag(bOnOff)
913 Если (TimingView)
915   Вызывает TimingView->HandleTrackVisibilityChanged()
```

<a id="sym-979113"></a>

## UE::Insights::TimingProfiler::FThreadTimingSharedState::SetAllCpuTracksToggle

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/ThreadTimingSharedState.cpp, строка 921 · function

```
void UE::Insights::TimingProfiler::FThreadTimingSharedState::SetAllCpuTracksToggle(bool bOnOff)
```

AST · строки 921–937

```
923 Вызывает TimingViewSettings->SetToggleOption(FTimingViewSettings::Option_ShowAllCpuTracks, bOnOff)
925 Перебор — for (const auto& KV : CpuTracks)
927   Объявляет — FCpuTimingTrack& Track = *KV.Value;
928   Вызывает Track.SetVisibilityFlag(bOnOff)
931 Вызывает TimingViewSettings->ResetCpuThreadGroups()
933 Если (TimingView)
935   Вызывает TimingView->HandleTrackVisibilityChanged()
```

<a id="sym-979114"></a>

## UE::Insights::TimingProfiler::FThreadTimingSharedState::SetAllCpuSamplingTracksToggle

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/ThreadTimingSharedState.cpp, строка 941 · function

```
void UE::Insights::TimingProfiler::FThreadTimingSharedState::SetAllCpuSamplingTracksToggle(bool bOnOff)
```

AST · строки 941–956

```
943 Вызывает TimingViewSettings->SetToggleOption(FTimingViewSettings::Option_ShowAllCpuSamplingTracks, bOnOff)
945 Перебор — for (const auto& KV : CpuStackSampleTracks)
947   Объявляет — FCpuStackSampleTimingTrack& Track = *KV.Value;
948   Вызывает Track.SetVisibilityFlag(bOnOff)
951 Если (TimingView)
953   Вызывает TimingView->HandleTrackVisibilityChanged()
```

<a id="sym-979115"></a>

## UE::Insights::TimingProfiler::FThreadTimingSharedState::SetAllGpuTracksToggle

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/ThreadTimingSharedState.cpp, строка 960 · function

```
void UE::Insights::TimingProfiler::FThreadTimingSharedState::SetAllGpuTracksToggle(bool bOnOff)
```

AST · строки 960–982

```
962 Вызывает TimingViewSettings->SetToggleOption(FTimingViewSettings::Option_ShowAllGpuTracks, bOnOff)
964 Если (OldGpu1Track.IsValid())
966   Вызывает OldGpu1Track->SetVisibilityFlag(bOnOff)
968 Если (OldGpu2Track.IsValid())
970   Вызывает OldGpu2Track->SetVisibilityFlag(bOnOff)
972 Перебор — for (const auto& KV : GpuTracks)
974   Объявляет — FGpuQueueTimingTrack& Track = *KV.Value;
975   Вызывает Track.SetVisibilityFlag(bOnOff)
978 Если (TimingView)
980   Вызывает TimingView->HandleTrackVisibilityChanged()
```

<a id="sym-979116"></a>

## UE::Insights::TimingProfiler::FThreadTimingSharedState::ToggleTrackVisibilityByGroup_IsChecked

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/ThreadTimingSharedState.cpp, строка 986 · function

```
bool UE::Insights::TimingProfiler::FThreadTimingSharedState::ToggleTrackVisibilityByGroup_IsChecked(const TCHAR * InGroupName) const
```

AST · строки 986–995

```
988 Если (ThreadGroups.Contains(InGroupName))
990   Возвращает TimingViewSettings->HasCpuThreadGroup(InGroupName) ? TimingViewSettings->IsCpuThreadGroupVisible(InGroupName) : TimingViewSettings->IsToggleOptionEnabled(FTimingViewSettings::Option_ShowAllCpuTracks)
994 Возвращает false
```

<a id="sym-979117"></a>

## UE::Insights::TimingProfiler::FThreadTimingSharedState::ToggleTrackVisibilityByGroup_Execute

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/ThreadTimingSharedState.cpp, строка 999 · function

```
void UE::Insights::TimingProfiler::FThreadTimingSharedState::ToggleTrackVisibilityByGroup_Execute(const TCHAR * InGroupName)
```

AST · строки 999–1031

```
1001 Если (ThreadGroups.Contains(InGroupName))
1003   Объявляет — bool bShowAllCpuTracks = TimingViewSettings->IsToggleOptionEnabled(FTimingViewSettings::Option_ShowAllCpuTracks);
1004   Объявляет — bool bNewVisibility = TimingViewSettings->HasCpuThreadGroup(InGroupName) ? !TimingViewSettings->IsCpuThreadGroupVisible(InGroupName) : !bShowAllCpuTracks;
1008   Если (bNewVisibility != bShowAllCpuTracks)
1010     Вызывает TimingViewSettings->AddCpuThreadGroup(InGroupName, bNewVisibility)
1012   Иначе
1014     Вызывает TimingViewSettings->RemoveCpuThreadGroup(InGroupName)
1017   Перебор — for (const auto& KV : CpuTracks)
1019     Объявляет — FCpuTimingTrack& Track = *KV.Value;
1020     Если (Track.GetGroupName() == InGroupName)
1022       Вызывает Track.SetVisibilityFlag(bNewVisibility)
1026   Если (TimingView)
1028     Вызывает TimingView->HandleTrackVisibilityChanged()
```

<a id="sym-979118"></a>

## UE::Insights::TimingProfiler::FThreadTimingSharedState::ToggleOptionState

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/ThreadTimingSharedState.cpp, строка 1035 · function

```
void UE::Insights::TimingProfiler::FThreadTimingSharedState::ToggleOptionState(const TCHAR * CommandName)
```

AST · строки 1035–1039

```
1037 Объявляет — const bool bIsEnabled = TimingViewSettings->IsToggleOptionEnabled(CommandName);
1038 Вызывает TimingViewSettings->SetToggleOption(CommandName, !bIsEnabled)
```

<a id="sym-979119"></a>

## UE::Insights::TimingProfiler::FThreadTimingSharedState::FindMaxEventInstance

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/ThreadTimingSharedState.cpp, строка 1043 · function

```
TSharedPtr<const ITimingEvent> UE::Insights::TimingProfiler::FThreadTimingSharedState::FindMaxEventInstance(uint32 TimerId,double StartTime,double EndTime,double MaxValidTime)
```

AST · строки 1043–1105

```
1045 Объявляет — auto CompareAndAssignEvent = [](TSharedPtr<const ITimingEvent>& TimingEvent, TSharedPtr<const ITimingEvent>& TrackEvent) { if (!TrackEvent.IsValid()) { return; } if (!TimingEvent.IsValid() || TrackEvent->GetDuration() > TimingEvent->GetDuration()) { TimingEvent = TrackEvent; } };
1059 Объявляет — TSharedPtr<const ITimingEvent> TimingEvent;
1060 Объявляет — TSharedPtr<const ITimingEvent> TrackEvent;
1062 Перебор — for (const auto& KV : CpuTracks)
1064   Объявляет — const FCpuTimingTrack& Track = *KV.Value;
1065   Если (Track.IsVisible())
1067     Записывает в TrackEvent значение Track.FindMaxEventInstance(TimerId, StartTime, EndTime, MaxValidTime)
1068     Вызывает CompareAndAssignEvent(TimingEvent, TrackEvent)
1072 Перебор — for (const auto& KV : CpuStackSampleTracks)
1074   Объявляет — const FCpuStackSampleTimingTrack& Track = *KV.Value;
1075   Если (Track.IsVisible())
1077     Записывает в TrackEvent значение Track.FindMaxEventInstance(TimerId, StartTime, EndTime, MaxValidTime)
1078     Вызывает CompareAndAssignEvent(TimingEvent, TrackEvent)
1082 Если (OldGpu1Track.IsValid() && OldGpu1Track->IsVisible())
1084   Записывает в TrackEvent значение OldGpu1Track->FindMaxEventInstance(TimerId, StartTime, EndTime, MaxValidTime)
1085   Вызывает CompareAndAssignEvent(TimingEvent, TrackEvent)
1088 Если (OldGpu2Track.IsValid() && OldGpu2Track->IsVisible())
1090   Записывает в TrackEvent значение OldGpu2Track->FindMaxEventInstance(TimerId, StartTime, EndTime, MaxValidTime)
1091   Вызывает CompareAndAssignEvent(TimingEvent, TrackEvent)
1094 Перебор — for (const auto& KV : GpuTracks)
1096   Объявляет — const FGpuQueueTimingTrack& Track = *KV.Value;
1097   Если (Track.IsVisible())
1099     Записывает в TrackEvent значение Track.FindMaxEventInstance(TimerId, StartTime, EndTime, MaxValidTime)
1100     Вызывает CompareAndAssignEvent(TimingEvent, TrackEvent)
1104 Возвращает TimingEvent
```

<a id="sym-979120"></a>

## UE::Insights::TimingProfiler::FThreadTimingSharedState::FindMaxEventInstance::__anone2a876f40502

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/ThreadTimingSharedState.cpp, строка 1047 · function

```
UE::Insights::TimingProfiler::FThreadTimingSharedState::FindMaxEventInstance::__anone2a876f40502(TSharedPtr<const ITimingEvent>& TimingEvent, TSharedPtr<const ITimingEvent>& TrackEvent)
```

Лямбда AST · строки 1047–1057

```
1046 Захват лямбды — []
1048 Если (!TrackEvent.IsValid())
1050   Завершает вызов без значения
1053 Если (!TimingEvent.IsValid() || TrackEvent->GetDuration() > TimingEvent->GetDuration())
1055   Записывает в TimingEvent значение TrackEvent
```

<a id="sym-979121"></a>

## UE::Insights::TimingProfiler::FThreadTimingSharedState::FindMinEventInstance

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/ThreadTimingSharedState.cpp, строка 1109 · function

```
TSharedPtr<const ITimingEvent> UE::Insights::TimingProfiler::FThreadTimingSharedState::FindMinEventInstance(uint32 TimerId,double StartTime,double EndTime,double MaxValidTime)
```

AST · строки 1109–1171

```
1111 Объявляет — auto CompareAndAssignEvent = [](TSharedPtr<const ITimingEvent>& TimingEvent, TSharedPtr<const ITimingEvent>& TrackEvent) { if (!TrackEvent.IsValid()) { return; } if (!TimingEvent.IsValid() || TrackEvent->GetDuration() < TimingEvent->GetDuration()) { TimingEvent = TrackEvent; } };
1125 Объявляет — TSharedPtr<const ITimingEvent> TimingEvent;
1126 Объявляет — TSharedPtr<const ITimingEvent> TrackEvent;
1128 Перебор — for (const auto& KV : CpuTracks)
1130   Объявляет — const FCpuTimingTrack& Track = *KV.Value;
1131   Если (Track.IsVisible())
1133     Записывает в TrackEvent значение Track.FindMinEventInstance(TimerId, StartTime, EndTime, MaxValidTime)
1134     Вызывает CompareAndAssignEvent(TimingEvent, TrackEvent)
1138 Перебор — for (const auto& KV : CpuStackSampleTracks)
1140   Объявляет — const FCpuStackSampleTimingTrack& Track = *KV.Value;
1141   Если (Track.IsVisible())
1143     Записывает в TrackEvent значение Track.FindMinEventInstance(TimerId, StartTime, EndTime, MaxValidTime)
1144     Вызывает CompareAndAssignEvent(TimingEvent, TrackEvent)
1148 Если (OldGpu1Track.IsValid() && OldGpu1Track->IsVisible())
1150   Записывает в TrackEvent значение OldGpu1Track->FindMinEventInstance(TimerId, StartTime, EndTime, MaxValidTime)
1151   Вызывает CompareAndAssignEvent(TimingEvent, TrackEvent)
1154 Если (OldGpu2Track.IsValid() && OldGpu2Track->IsVisible())
1156   Записывает в TrackEvent значение OldGpu2Track->FindMinEventInstance(TimerId, StartTime, EndTime, MaxValidTime)
1157   Вызывает CompareAndAssignEvent(TimingEvent, TrackEvent)
1160 Перебор — for (const auto& KV : GpuTracks)
1162   Объявляет — const FGpuQueueTimingTrack& Track = *KV.Value;
1163   Если (Track.IsVisible())
1165     Записывает в TrackEvent значение Track.FindMinEventInstance(TimerId, StartTime, EndTime, MaxValidTime)
1166     Вызывает CompareAndAssignEvent(TimingEvent, TrackEvent)
1170 Возвращает TimingEvent
```

<a id="sym-979122"></a>

## UE::Insights::TimingProfiler::FThreadTimingSharedState::FindMinEventInstance::__anone2a876f40602

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/ThreadTimingSharedState.cpp, строка 1113 · function

```
UE::Insights::TimingProfiler::FThreadTimingSharedState::FindMinEventInstance::__anone2a876f40602(TSharedPtr<const ITimingEvent>& TimingEvent, TSharedPtr<const ITimingEvent>& TrackEvent)
```

Лямбда AST · строки 1113–1123

```
1112 Захват лямбды — []
1114 Если (!TrackEvent.IsValid())
1116   Завершает вызов без значения
1119 Если (!TimingEvent.IsValid() || TrackEvent->GetDuration() < TimingEvent->GetDuration())
1121   Записывает в TimingEvent значение TrackEvent
```

<a id="sym-979123"></a>

## UE::Insights::TimingProfiler::FThreadTimingSharedState::SetGpuWorkTracksVisibility

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/ThreadTimingSharedState.cpp, строка 1175 · function

```
void UE::Insights::TimingProfiler::FThreadTimingSharedState::SetGpuWorkTracksVisibility(bool bOnOff)
```

AST · строки 1175–1187

```
1177 Вызывает TimingViewSettings->SetToggleOption(FTimingViewSettings::Option_ShowGpuWorkTracks, bOnOff)
1179 Если (bOnOff)
1181   Вызывает AddGpuWorkChildTracks()
1183 Иначе
1185   Вызывает RemoveGpuWorkChildTracks()
```

<a id="sym-979124"></a>

## UE::Insights::TimingProfiler::FThreadTimingSharedState::AddGpuWorkChildTracks

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/ThreadTimingSharedState.cpp, строка 1191 · function

```
void UE::Insights::TimingProfiler::FThreadTimingSharedState::AddGpuWorkChildTracks()
```

AST · строки 1191–1227

```
1193 Объявляет — TSharedPtr<const TraceServices::IAnalysisSession> Session = FInsightsManager::Get()->GetSession();
1194 Если (!Session.IsValid())
1196   Завершает вызов без значения
1199 Объявляет — const TraceServices::ITimingProfilerProvider* TimingProfilerProvider = TraceServices::ReadTimingProfilerProvider(*Session);
1200 Если (TimingProfilerProvider)
1202   Объявляет — TraceServices::FAnalysisSessionReadScope SessionReadScope(*Session);
1204   Вызывает TimingProfilerProvider->EnumerateGpuQueues( [this](const TraceServices::FGpuQueueInfo& QueueInfo) { // Check if there is an available GPU track for this queue. TSharedPtr<FGpuQueueTimingTrack>* TrackPtrPtr = GpuTracks.Find(QueueInfo.Id); if (TrackPtrPtr != nullptr) { const TSharedPtr<FGpuQueueTimingTrack>& QueueTrack = *TrackPtrPtr; check(QueueTrack.IsValid()); // Check if the Work child track is not already created. if (!QueueTrack->FindChildTrackOfType<FGpuQueueWorkTimingTrack>()) { // Create the GPU Work track and attach it to the GPU queue track. const FString WorkTrackName = FString::Printf(TEXT("GPU%u - %s %u - Work"), QueueInfo.GPU, QueueInfo.Name, QueueInfo.Index); TSharedRef<FGpuQueueWorkTimingTrack> WorkTrack = MakeShared<FGpuQueueWorkTimingTrack>(*this, WorkTrackName, QueueInfo.WorkTimelineIndex, QueueInfo.Id); WorkTrack->SetLocation(QueueTrack->GetLocation()); QueueTrack->AddChildTrack(WorkTrack, 0); WorkTrack->SetParentTrack(QueueTrack); } } })
```

<a id="sym-979125"></a>

## UE::Insights::TimingProfiler::FThreadTimingSharedState::AddGpuWorkChildTracks::__anone2a876f40702

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/ThreadTimingSharedState.cpp, строка 1206 · function

```
UE::Insights::TimingProfiler::FThreadTimingSharedState::AddGpuWorkChildTracks::__anone2a876f40702(const TraceServices::FGpuQueueInfo& QueueInfo)
```

Лямбда AST · строки 1206–1225

```
1205 Захват лямбды — [this]
1208 Объявляет — TSharedPtr<FGpuQueueTimingTrack>* TrackPtrPtr = GpuTracks.Find(QueueInfo.Id);
1209 Если (TrackPtrPtr != nullptr)
1211   Объявляет — const TSharedPtr<FGpuQueueTimingTrack>& QueueTrack = *TrackPtrPtr;
1212   Вызывает check(QueueTrack.IsValid())
1215   Если (!QueueTrack->FindChildTrackOfType<FGpuQueueWorkTimingTrack>())
1218     Объявляет — const FString WorkTrackName = FString::Printf(TEXT("GPU%u - %s %u - Work"), QueueInfo.GPU, QueueInfo.Name, QueueInfo.Index);
1219     Объявляет — TSharedRef<FGpuQueueWorkTimingTrack> WorkTrack = MakeShared<FGpuQueueWorkTimingTrack>(*this, WorkTrackName, QueueInfo.WorkTimelineIndex, QueueInfo.Id);
1220     Вызывает WorkTrack->SetLocation(QueueTrack->GetLocation())
1221     Вызывает QueueTrack->AddChildTrack(WorkTrack, 0)
1222     Вызывает WorkTrack->SetParentTrack(QueueTrack)
```

<a id="sym-979126"></a>

## UE::Insights::TimingProfiler::FThreadTimingSharedState::RemoveGpuWorkChildTracks

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/ThreadTimingSharedState.cpp, строка 1231 · function

```
void UE::Insights::TimingProfiler::FThreadTimingSharedState::RemoveGpuWorkChildTracks()
```

AST · строки 1231–1242

```
1233 Перебор — for (auto& Pair : GpuTracks)
1235   Объявляет — const TSharedPtr<FGpuQueueTimingTrack>& QueueTrack = Pair.Value;
1236   Вызывает check(QueueTrack.IsValid())
1237   Если (TSharedPtr<FGpuQueueWorkTimingTrack> WorkTrack = QueueTrack->FindChildTrackOfType<FGpuQueueWorkTimingTrack>())
1239     Вызывает QueueTrack->RemoveChildTrack(WorkTrack.ToSharedRef())
```

<a id="sym-979127"></a>

## UE::Insights::TimingProfiler::FThreadTimingSharedState::SetGpuFencesTracksVisibility

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/ThreadTimingSharedState.cpp, строка 1246 · function

```
void UE::Insights::TimingProfiler::FThreadTimingSharedState::SetGpuFencesTracksVisibility(bool bOnOff)
```

AST · строки 1246–1258

```
1248 Вызывает TimingViewSettings->SetToggleOption(FTimingViewSettings::Option_ShowGpuFencesTracks, bOnOff)
1250 Если (bOnOff)
1252   Вызывает AddGpuFencesChildTracks()
1254 Иначе
1256   Вызывает RemoveGpuFencesChildTracks()
```

<a id="sym-979128"></a>

## UE::Insights::TimingProfiler::FThreadTimingSharedState::AddGpuFencesChildTracks

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/ThreadTimingSharedState.cpp, строка 1262 · function

```
void UE::Insights::TimingProfiler::FThreadTimingSharedState::AddGpuFencesChildTracks()
```

AST · строки 1262–1298

```
1264 Объявляет — TSharedPtr<const TraceServices::IAnalysisSession> Session = FInsightsManager::Get()->GetSession();
1265 Если (!Session.IsValid())
1267   Завершает вызов без значения
1270 Объявляет — const TraceServices::ITimingProfilerProvider* TimingProfilerProvider = TraceServices::ReadTimingProfilerProvider(*Session);
1271 Если (TimingProfilerProvider)
1273   Объявляет — TraceServices::FAnalysisSessionReadScope SessionReadScope(*Session);
1275   Вызывает TimingProfilerProvider->EnumerateGpuQueues( [this](const TraceServices::FGpuQueueInfo& QueueInfo) { // Check if there is an available GPU track for this queue. TSharedPtr<FGpuQueueTimingTrack>* TrackPtrPtr = GpuTracks.Find(QueueInfo.Id); if (TrackPtrPtr != nullptr) { const TSharedPtr<FGpuQueueTimingTrack>& QueueTrack = *TrackPtrPtr; check(QueueTrack.IsValid()); // Check if the Fences child track is not already created. if (!QueueTrack->FindChildTrackOfType<FGpuFencesTimingTrack>()) { // Create the GPU Fences track and attach it to the GPU queue track. const FString FencesTrackName = FString::Printf(TEXT("GPU%u - %s %u - Fences"), QueueInfo.GPU, QueueInfo.Name, QueueInfo.Index); TSharedRef<FGpuFencesTimingTrack> FencesTrack = MakeShared<FGpuFencesTimingTrack>(*this, FencesTrackName, QueueInfo.Id); FencesTrack->SetLocation(QueueTrack->GetLocation()); QueueTrack->AddChildTrack(FencesTrack, QueueTrack->GetChildTracks().Num()); FencesTrack->SetParentTrack(QueueTrack); } } })
```

<a id="sym-979129"></a>

## UE::Insights::TimingProfiler::FThreadTimingSharedState::AddGpuFencesChildTracks::__anone2a876f40802

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/ThreadTimingSharedState.cpp, строка 1277 · function

```
UE::Insights::TimingProfiler::FThreadTimingSharedState::AddGpuFencesChildTracks::__anone2a876f40802(const TraceServices::FGpuQueueInfo& QueueInfo)
```

Лямбда AST · строки 1277–1296

```
1276 Захват лямбды — [this]
1279 Объявляет — TSharedPtr<FGpuQueueTimingTrack>* TrackPtrPtr = GpuTracks.Find(QueueInfo.Id);
1280 Если (TrackPtrPtr != nullptr)
1282   Объявляет — const TSharedPtr<FGpuQueueTimingTrack>& QueueTrack = *TrackPtrPtr;
1283   Вызывает check(QueueTrack.IsValid())
1286   Если (!QueueTrack->FindChildTrackOfType<FGpuFencesTimingTrack>())
1289     Объявляет — const FString FencesTrackName = FString::Printf(TEXT("GPU%u - %s %u - Fences"), QueueInfo.GPU, QueueInfo.Name, QueueInfo.Index);
1290     Объявляет — TSharedRef<FGpuFencesTimingTrack> FencesTrack = MakeShared<FGpuFencesTimingTrack>(*this, FencesTrackName, QueueInfo.Id);
1291     Вызывает FencesTrack->SetLocation(QueueTrack->GetLocation())
1292     Вызывает QueueTrack->AddChildTrack(FencesTrack, QueueTrack->GetChildTracks().Num())
1293     Вызывает FencesTrack->SetParentTrack(QueueTrack)
```

<a id="sym-979130"></a>

## UE::Insights::TimingProfiler::FThreadTimingSharedState::RemoveGpuFencesChildTracks

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/ThreadTimingSharedState.cpp, строка 1302 · function

```
void UE::Insights::TimingProfiler::FThreadTimingSharedState::RemoveGpuFencesChildTracks()
```

AST · строки 1302–1313

```
1304 Перебор — for (auto& Pair : GpuTracks)
1306   Объявляет — const TSharedPtr<FGpuQueueTimingTrack>& QueueTrack = Pair.Value;
1307   Вызывает check(QueueTrack.IsValid())
1308   Если (TSharedPtr<FGpuFencesTimingTrack> FencesTrack = QueueTrack->FindChildTrackOfType<FGpuFencesTimingTrack>())
1310     Вызывает QueueTrack->RemoveChildTrack(FencesTrack.ToSharedRef())
```

<a id="sym-979131"></a>

## UE::Insights::TimingProfiler::FThreadTimingSharedState::Command_ShowGpuFencesRelations_Execute

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/ThreadTimingSharedState.cpp, строка 1317 · function

```
void UE::Insights::TimingProfiler::FThreadTimingSharedState::Command_ShowGpuFencesRelations_Execute()
```

AST · строки 1317–1330

```
1319 Вызывает ToggleOptionState(FTimingViewSettings::Option_ShowGpuFencesRelations)
1321 Объявляет — bool bVisibility = TimingViewSettings->IsToggleOptionEnabled(FTimingViewSettings::Option_ShowGpuFencesRelations);
1322 Если (bVisibility == false && TimingView)
1324   Вызывает TimingView->EditCurrentRelations().RemoveAll( [](TUniquePtr<ITimingEventRelation>& Item) { return Item->Is<FGpuFenceRelation>(); })
```

<a id="sym-979132"></a>

## UE::Insights::TimingProfiler::FThreadTimingSharedState::Command_ShowGpuFencesRelations_Execute::__anone2a876f40902

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/ThreadTimingSharedState.cpp, строка 1326 · function

```
UE::Insights::TimingProfiler::FThreadTimingSharedState::Command_ShowGpuFencesRelations_Execute::__anone2a876f40902(TUniquePtr<ITimingEventRelation>& Item)
```

Лямбда AST · строки 1326–1328

```
1325 Захват лямбды — []
1327 Возвращает Item->Is<FGpuFenceRelation>()
```

<a id="sym-979133"></a>

## UE::Insights::TimingProfiler::FThreadTimingSharedState::OnTimingEventSelected

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/ThreadTimingSharedState.cpp, строка 1334 · function

```
void UE::Insights::TimingProfiler::FThreadTimingSharedState::OnTimingEventSelected(TSharedPtr<const ITimingEvent> InSelectedEvent)
```

AST · строки 1334–1456

```
1336 Если (!AreGpuFenceRelationsVisible())
1338   Завершает вызов без значения
1341 Если (TimingView)
1343   Вызывает TimingView->EditCurrentRelations().RemoveAll( [](TUniquePtr<ITimingEventRelation>& Item) { return Item->Is<FGpuFenceRelation>(); })
1350 Если (!InSelectedEvent.IsValid())
1352   Завершает вызов без значения
1355 Объявляет — TSharedRef<const FBaseTimingTrack> BaseTrack = InSelectedEvent->GetTrack();
1357 Объявляет — uint32 QueueId = 0;
1358 Если (BaseTrack->Is<FGpuQueueTimingTrack>())
1360   Объявляет — const FGpuQueueTimingTrack& GpuQueueTrack = BaseTrack->As<const FGpuQueueTimingTrack>();
1361   Записывает в QueueId значение GpuQueueTrack.GetThreadId()
1363 Иначе
1363   Если (BaseTrack->Is<FGpuQueueWorkTimingTrack>())
1365     Объявляет — const FGpuQueueWorkTimingTrack& GpuQueueWorkTrack = BaseTrack->As<const FGpuQueueWorkTimingTrack>();
1366     Записывает в QueueId значение GpuQueueWorkTrack.GetThreadId()
1368   Иначе
1370     Завершает вызов без значения
1373 Объявляет — TSharedPtr<const TraceServices::IAnalysisSession> Session = FInsightsManager::Get()->GetSession();
1374 Если (!Session.IsValid())
1376   Завершает вызов без значения
1379 Объявляет — const TraceServices::ITimingProfilerProvider* TimingProfilerProvider = TraceServices::ReadTimingProfilerProvider(*Session);
1380 Если (!TimingProfilerProvider)
1382   Завершает вызов без значения
1385 Объявляет — using namespace TraceServices;
1387 Объявляет — auto AddFenceRelation = [this, TimingProfilerProvider] (const FGpuSignalFence& SignalFence, const FGpuWaitFence& WaitFence, uint32 WaitFenceQueueId) { uint32 Index = 0; uint32 SignalFenceQueueId = WaitFence.QueueToWaitForId; bool Result = TimingProfilerProvider->GetGpuQueueTimelineIndex(SignalFenceQueueId, Index); if (!Result) { return; } int32 SourceDepth = 0; TimingProfilerProvider->ReadTimeline(Index, [SignalFence, &SourceDepth] (const TraceServices::ITimingProfilerProvider::Timeline& Timeline) { SourceDepth = Timeline.GetDepthAt(SignalFence.Timestamp) - 1; }); Result = TimingProfilerProvider->GetGpuQueueTimelineIndex(WaitFenceQueueId, Index); if (!Result) { return; } int32 TargetDepth = 0; TimingProfilerProvider->ReadTimeline(Index, [WaitFence, &TargetDepth] (const TraceServices::ITimingProfilerProvider::Timeline& Timeline) { TargetDepth = Timeline.GetDepthAt(WaitFence.Timestamp) - 1; }); TUniquePtr<ITimingEventRelation> RelationBase = MakeUnique<FGpuFenceRelation>(SignalFence.Timestamp, SignalFenceQueueId, WaitFence.Timestamp, WaitFenceQueueId); FGpuFenceRelation& Relation = RelationBase->As<FGpuFenceRelation>(); Relation.SetSourceDepth(SourceDepth); Relation.SetTargetDepth(TargetDepth); TSharedPtr<FGpuQueueTimingTrack>* Track = GpuTracks.Find(SignalFenceQueueId); if (Track == nullptr) { return; } Relation.SetSourceTrack(*Track); Track = GpuTracks.Find(WaitFenceQueueId); if (Track == nullptr) { return; } Relation.SetTargetTrack(*Track); if (TimingView) { TimingView->AddRelation(RelationBase); } };
1447 Объявляет — TraceServices::FAnalysisSessionReadScope SessionReadScope(*Session);
1449 Вызывает TimingProfilerProvider->EnumerateResolvedGpuFences(QueueId, InSelectedEvent->GetStartTime(), InSelectedEvent->GetEndTime(), [AddFenceRelation, TimingProfilerProvider, QueueId] (uint32 SignalFenceQueueId, const FGpuSignalFence& SignalFence, uint32 WaitFenceQueueId, const FGpuWaitFence& WaitFence) { AddFenceRelation(SignalFence, WaitFence, WaitFenceQueueId); return EEnumerateResult::Continue; })
```

<a id="sym-979134"></a>

## UE::Insights::TimingProfiler::FThreadTimingSharedState::OnTimingEventSelected::__anone2a876f40a02

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/ThreadTimingSharedState.cpp, строка 1345 · function

```
UE::Insights::TimingProfiler::FThreadTimingSharedState::OnTimingEventSelected::__anone2a876f40a02(TUniquePtr<ITimingEventRelation>& Item)
```

Лямбда AST · строки 1345–1347

```
1344 Захват лямбды — []
1346 Возвращает Item->Is<FGpuFenceRelation>()
```

<a id="sym-979135"></a>

## UE::Insights::TimingProfiler::FThreadTimingSharedState::OnTimingEventSelected::__anone2a876f40b02

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/ThreadTimingSharedState.cpp, строка 1390 · function

```
UE::Insights::TimingProfiler::FThreadTimingSharedState::OnTimingEventSelected::__anone2a876f40b02(const FGpuSignalFence& SignalFence, const FGpuWaitFence& WaitFence, uint32 WaitFenceQueueId)
```

Лямбда AST · строки 1390–1445

```
1388 Захват лямбды — [this, TimingProfilerProvider]
1391 Объявляет — uint32 Index = 0;
1392 Объявляет — uint32 SignalFenceQueueId = WaitFence.QueueToWaitForId;
1393 Объявляет — bool Result = TimingProfilerProvider->GetGpuQueueTimelineIndex(SignalFenceQueueId, Index);
1394 Если (!Result)
1396   Завершает вызов без значения
1399 Объявляет — int32 SourceDepth = 0;
1400 Вызывает TimingProfilerProvider->ReadTimeline(Index, [SignalFence, &SourceDepth] (const TraceServices::ITimingProfilerProvider::Timeline& Timeline) { SourceDepth = Timeline.GetDepthAt(SignalFence.Timestamp) - 1; })
1407 Записывает в Result значение TimingProfilerProvider->GetGpuQueueTimelineIndex(WaitFenceQueueId, Index)
1408 Если (!Result)
1410   Завершает вызов без значения
1413 Объявляет — int32 TargetDepth = 0;
1414 Вызывает TimingProfilerProvider->ReadTimeline(Index, [WaitFence, &TargetDepth] (const TraceServices::ITimingProfilerProvider::Timeline& Timeline) { TargetDepth = Timeline.GetDepthAt(WaitFence.Timestamp) - 1; })
1421 Объявляет — TUniquePtr<ITimingEventRelation> RelationBase = MakeUnique<FGpuFenceRelation>(SignalFence.Timestamp, SignalFenceQueueId, WaitFence.Timestamp, WaitFenceQueueId);
1422 Объявляет — FGpuFenceRelation& Relation = RelationBase->As<FGpuFenceRelation>();
1424 Вызывает Relation.SetSourceDepth(SourceDepth)
1425 Вызывает Relation.SetTargetDepth(TargetDepth)
1427 Объявляет — TSharedPtr<FGpuQueueTimingTrack>* Track = GpuTracks.Find(SignalFenceQueueId);
1428 Если (Track == nullptr)
1430   Завершает вызов без значения
1432 Вызывает Relation.SetSourceTrack(*Track)
1434 Записывает в Track значение GpuTracks.Find(WaitFenceQueueId)
1435 Если (Track == nullptr)
1437   Завершает вызов без значения
1439 Вызывает Relation.SetTargetTrack(*Track)
1441 Если (TimingView)
1443   Вызывает TimingView->AddRelation(RelationBase)
```

<a id="sym-979136"></a>

## UE::Insights::TimingProfiler::FThreadTimingSharedState::OnTimingEventSelected::__anone2a876f40b02::__anone2a876f40c02

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/ThreadTimingSharedState.cpp, строка 1403 · function

```
UE::Insights::TimingProfiler::FThreadTimingSharedState::OnTimingEventSelected::__anone2a876f40b02::__anone2a876f40c02(const TraceServices::ITimingProfilerProvider::Timeline& Timeline)
```

Лямбда AST · строки 1403–1405

```
1401 Захват лямбды — [SignalFence, &SourceDepth]
1404 Записывает в SourceDepth значение Timeline.GetDepthAt(SignalFence.Timestamp) - 1
```

<a id="sym-979137"></a>

## UE::Insights::TimingProfiler::FThreadTimingSharedState::OnTimingEventSelected::__anone2a876f40b02::__anone2a876f40d02

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/ThreadTimingSharedState.cpp, строка 1417 · function

```
UE::Insights::TimingProfiler::FThreadTimingSharedState::OnTimingEventSelected::__anone2a876f40b02::__anone2a876f40d02(const TraceServices::ITimingProfilerProvider::Timeline& Timeline)
```

Лямбда AST · строки 1417–1419

```
1415 Захват лямбды — [WaitFence, &TargetDepth]
1418 Записывает в TargetDepth значение Timeline.GetDepthAt(WaitFence.Timestamp) - 1
```

<a id="sym-979138"></a>

## UE::Insights::TimingProfiler::FThreadTimingSharedState::OnTimingEventSelected::__anone2a876f40e02

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/ThreadTimingSharedState.cpp, строка 1452 · function

```
UE::Insights::TimingProfiler::FThreadTimingSharedState::OnTimingEventSelected::__anone2a876f40e02(uint32 SignalFenceQueueId, const FGpuSignalFence& SignalFence, uint32 WaitFenceQueueId, const FGpuWaitFence& WaitFence)
```

Лямбда AST · строки 1452–1455

```
1450 Захват лямбды — [AddFenceRelation, TimingProfilerProvider, QueueId]
1453 Вызывает AddFenceRelation(SignalFence, WaitFence, WaitFenceQueueId)
1454 Возвращает EEnumerateResult::Continue
```

<a id="sym-979139"></a>

## UE::Insights::TimingProfiler::FThreadTimingSharedState::FThreadGroup::GetOrder

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/ThreadTimingSharedState.h, строка 44 · function

```
int32 UE::Insights::TimingProfiler::FThreadTimingSharedState::FThreadGroup::GetOrder() const
```

AST · строки 44–44

```
44 Возвращает Order
```

<a id="sym-979140"></a>

## UE::Insights::TimingProfiler::FThreadTimingSharedState::ITimingViewSettings::~ITimingViewSettings

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/ThreadTimingSharedState.h, строка 50 · prototype

```
UE::Insights::TimingProfiler::FThreadTimingSharedState::ITimingViewSettings::~ITimingViewSettings()
```

Явное объявление · строки 50–50

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-979141"></a>

## UE::Insights::TimingProfiler::FThreadTimingSharedState::ITimingViewSettings::IsToggleOptionEnabled

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/ThreadTimingSharedState.h, строка 52 · prototype

```
bool UE::Insights::TimingProfiler::FThreadTimingSharedState::ITimingViewSettings::IsToggleOptionEnabled(const TCHAR * Key) const
```

Явное объявление · строки 52–52

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-979142"></a>

## UE::Insights::TimingProfiler::FThreadTimingSharedState::ITimingViewSettings::SetToggleOption

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/ThreadTimingSharedState.h, строка 53 · prototype

```
void UE::Insights::TimingProfiler::FThreadTimingSharedState::ITimingViewSettings::SetToggleOption(const TCHAR * Key,bool Value)
```

Явное объявление · строки 53–53

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-979143"></a>

## UE::Insights::TimingProfiler::FThreadTimingSharedState::ITimingViewSettings::IsCpuThreadGroupVisible

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/ThreadTimingSharedState.h, строка 55 · prototype

```
bool UE::Insights::TimingProfiler::FThreadTimingSharedState::ITimingViewSettings::IsCpuThreadGroupVisible(const TCHAR * GroupName) const
```

Явное объявление · строки 55–55

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-979144"></a>

## UE::Insights::TimingProfiler::FThreadTimingSharedState::ITimingViewSettings::HasCpuThreadGroup

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/ThreadTimingSharedState.h, строка 56 · prototype

```
bool UE::Insights::TimingProfiler::FThreadTimingSharedState::ITimingViewSettings::HasCpuThreadGroup(const TCHAR * GroupName) const
```

Явное объявление · строки 56–56

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-979145"></a>

## UE::Insights::TimingProfiler::FThreadTimingSharedState::ITimingViewSettings::AddCpuThreadGroup

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/ThreadTimingSharedState.h, строка 57 · prototype

```
void UE::Insights::TimingProfiler::FThreadTimingSharedState::ITimingViewSettings::AddCpuThreadGroup(const TCHAR * GroupName,bool bIsVisible)
```

Явное объявление · строки 57–57

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-979146"></a>

## UE::Insights::TimingProfiler::FThreadTimingSharedState::ITimingViewSettings::RemoveCpuThreadGroup

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/ThreadTimingSharedState.h, строка 58 · prototype

```
void UE::Insights::TimingProfiler::FThreadTimingSharedState::ITimingViewSettings::RemoveCpuThreadGroup(const TCHAR * GroupName)
```

Явное объявление · строки 58–58

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-979147"></a>

## UE::Insights::TimingProfiler::FThreadTimingSharedState::ITimingViewSettings::ResetCpuThreadGroups

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/ThreadTimingSharedState.h, строка 59 · prototype

```
void UE::Insights::TimingProfiler::FThreadTimingSharedState::ITimingViewSettings::ResetCpuThreadGroups()
```

Явное объявление · строки 59–59

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-979148"></a>

## UE::Insights::TimingProfiler::FThreadTimingSharedState::ITimingViewSettings::Reset

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/ThreadTimingSharedState.h, строка 61 · prototype

```
void UE::Insights::TimingProfiler::FThreadTimingSharedState::ITimingViewSettings::Reset()
```

Явное объявление · строки 61–61

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-979149"></a>

## UE::Insights::TimingProfiler::FThreadTimingSharedState::FTimingViewPersistentSettings::FTimingViewPersistentSettings

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/ThreadTimingSharedState.h, строка 67 · function

```
UE::Insights::TimingProfiler::FThreadTimingSharedState::FTimingViewPersistentSettings::FTimingViewPersistentSettings(const FName & InTimingViewName)
```

AST · строки 67–70

```
68 Инициализирует — : Settings(GetInsightsSettings().GetOrCreateTimingViewSettings(InTimingViewName))
69 Пустое тело функции.
```

<a id="sym-979150"></a>

## UE::Insights::TimingProfiler::FThreadTimingSharedState::FTimingViewPersistentSettings::~FTimingViewPersistentSettings

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/ThreadTimingSharedState.h, строка 72 · prototype

```
UE::Insights::TimingProfiler::FThreadTimingSharedState::FTimingViewPersistentSettings::~FTimingViewPersistentSettings()
```

Явное объявление · строки 72–72

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-979151"></a>

## UE::Insights::TimingProfiler::FThreadTimingSharedState::FTimingViewPersistentSettings::GetName

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/ThreadTimingSharedState.h, строка 74 · function

```
const FName & UE::Insights::TimingProfiler::FThreadTimingSharedState::FTimingViewPersistentSettings::GetName() const
```

Возвращает результат Settings.GetName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 74–77

```
76 Возвращает Settings.GetName()
```

<a id="sym-979152"></a>

## UE::Insights::TimingProfiler::FThreadTimingSharedState::FTimingViewPersistentSettings::IsToggleOptionEnabled

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/ThreadTimingSharedState.h, строка 81 · function

```
bool UE::Insights::TimingProfiler::FThreadTimingSharedState::FTimingViewPersistentSettings::IsToggleOptionEnabled(const TCHAR * Key) const
```

Возвращает результат Settings.IsToggleOptionEnabled с аргументами Key. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 81–84

```
83 Возвращает Settings.IsToggleOptionEnabled(Key)
```

<a id="sym-979153"></a>

## UE::Insights::TimingProfiler::FThreadTimingSharedState::FTimingViewPersistentSettings::SetToggleOption

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/ThreadTimingSharedState.h, строка 85 · function

```
void UE::Insights::TimingProfiler::FThreadTimingSharedState::FTimingViewPersistentSettings::SetToggleOption(const TCHAR * Key,bool Value)
```

AST · строки 85–88

```
87 Вызывает GetInsightsSettings().SetAndSaveTimingViewToggleOption(GetName(), Key, Value)
```

<a id="sym-979154"></a>

## UE::Insights::TimingProfiler::FThreadTimingSharedState::FTimingViewPersistentSettings::IsCpuThreadGroupVisible

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/ThreadTimingSharedState.h, строка 92 · function

```
bool UE::Insights::TimingProfiler::FThreadTimingSharedState::FTimingViewPersistentSettings::IsCpuThreadGroupVisible(const TCHAR * GroupName) const
```

Возвращает результат Settings.IsCpuThreadGroupVisible с аргументами GroupName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 92–95

```
94 Возвращает Settings.IsCpuThreadGroupVisible(GroupName)
```

<a id="sym-979155"></a>

## UE::Insights::TimingProfiler::FThreadTimingSharedState::FTimingViewPersistentSettings::HasCpuThreadGroup

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/ThreadTimingSharedState.h, строка 96 · function

```
bool UE::Insights::TimingProfiler::FThreadTimingSharedState::FTimingViewPersistentSettings::HasCpuThreadGroup(const TCHAR * GroupName) const
```

Возвращает результат Settings.HasCpuThreadGroup с аргументами GroupName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 96–99

```
98 Возвращает Settings.HasCpuThreadGroup(GroupName)
```

<a id="sym-979156"></a>

## UE::Insights::TimingProfiler::FThreadTimingSharedState::FTimingViewPersistentSettings::AddCpuThreadGroup

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/ThreadTimingSharedState.h, строка 100 · function

```
void UE::Insights::TimingProfiler::FThreadTimingSharedState::FTimingViewPersistentSettings::AddCpuThreadGroup(const TCHAR * GroupName,bool Value)
```

AST · строки 100–103

```
102 Вызывает GetInsightsSettings().AddAndSaveTimingViewCpuThreadGroup(GetName(), GroupName, Value)
```

<a id="sym-979157"></a>

## UE::Insights::TimingProfiler::FThreadTimingSharedState::FTimingViewPersistentSettings::RemoveCpuThreadGroup

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/ThreadTimingSharedState.h, строка 104 · function

```
void UE::Insights::TimingProfiler::FThreadTimingSharedState::FTimingViewPersistentSettings::RemoveCpuThreadGroup(const TCHAR * GroupName)
```

AST · строки 104–107

```
106 Вызывает GetInsightsSettings().RemoveAndSaveTimingViewCpuThreadGroup(GetName(), GroupName)
```

<a id="sym-979158"></a>

## UE::Insights::TimingProfiler::FThreadTimingSharedState::FTimingViewPersistentSettings::ResetCpuThreadGroups

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/ThreadTimingSharedState.h, строка 108 · function

```
void UE::Insights::TimingProfiler::FThreadTimingSharedState::FTimingViewPersistentSettings::ResetCpuThreadGroups()
```

AST · строки 108–111

```
110 Вызывает GetInsightsSettings().ResetAndSaveTimingViewCpuThreadGroups(GetName())
```

<a id="sym-979159"></a>

## UE::Insights::TimingProfiler::FThreadTimingSharedState::FTimingViewPersistentSettings::Reset

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/ThreadTimingSharedState.h, строка 115 · function

```
void UE::Insights::TimingProfiler::FThreadTimingSharedState::FTimingViewPersistentSettings::Reset()
```

Передаёт управление Settings.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 115–118

```
117 Вызывает Settings.Reset()
```

<a id="sym-979160"></a>

## UE::Insights::TimingProfiler::FThreadTimingSharedState::FTimingViewPersistentSettings::GetInsightsSettings

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/ThreadTimingSharedState.h, строка 121 · function

```
FInsightsSettings & UE::Insights::TimingProfiler::FThreadTimingSharedState::FTimingViewPersistentSettings::GetInsightsSettings()
```

Границы Ctags · строки 121–124

```
123 Возвращает UE::Insights::FInsightsManager::Get()->GetSettings()
```

<a id="sym-979161"></a>

## UE::Insights::TimingProfiler::FThreadTimingSharedState::FTimingViewPersistentSettings::GetInsightsSettings

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/ThreadTimingSharedState.h, строка 125 · function

```
const FInsightsSettings & UE::Insights::TimingProfiler::FThreadTimingSharedState::FTimingViewPersistentSettings::GetInsightsSettings() const
```

Границы Ctags · строки 125–128

```
127 Возвращает UE::Insights::FInsightsManager::Get()->GetSettings()
```

<a id="sym-979162"></a>

## UE::Insights::TimingProfiler::FThreadTimingSharedState::FTimingViewLocalSettings::FTimingViewLocalSettings

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/ThreadTimingSharedState.h, строка 137 · function

```
UE::Insights::TimingProfiler::FThreadTimingSharedState::FTimingViewLocalSettings::FTimingViewLocalSettings()
```

AST · строки 137–137

```
137 Пустое тело функции.
```

<a id="sym-979163"></a>

## UE::Insights::TimingProfiler::FThreadTimingSharedState::FTimingViewLocalSettings::~FTimingViewLocalSettings

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/ThreadTimingSharedState.h, строка 138 · prototype

```
UE::Insights::TimingProfiler::FThreadTimingSharedState::FTimingViewLocalSettings::~FTimingViewLocalSettings()
```

Явное объявление · строки 138–138

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-979164"></a>

## UE::Insights::TimingProfiler::FThreadTimingSharedState::FTimingViewLocalSettings::IsToggleOptionEnabled

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/ThreadTimingSharedState.h, строка 140 · function

```
bool UE::Insights::TimingProfiler::FThreadTimingSharedState::FTimingViewLocalSettings::IsToggleOptionEnabled(const TCHAR * Key) const
```

Возвращает результат Settings.IsToggleOptionEnabled с аргументами Key. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 140–140

```
140 Возвращает Settings.IsToggleOptionEnabled(Key)
```

<a id="sym-979165"></a>

## UE::Insights::TimingProfiler::FThreadTimingSharedState::FTimingViewLocalSettings::SetToggleOption

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/ThreadTimingSharedState.h, строка 141 · function

```
void UE::Insights::TimingProfiler::FThreadTimingSharedState::FTimingViewLocalSettings::SetToggleOption(const TCHAR * Key,bool Value)
```

Передаёт управление Settings.SetToggleOption с аргументами Key, Value. Сам вызов записан как отдельная инструкция.

AST · строки 141–141

```
141 Вызывает Settings.SetToggleOption(Key, Value)
```

<a id="sym-979166"></a>

## UE::Insights::TimingProfiler::FThreadTimingSharedState::FTimingViewLocalSettings::IsCpuThreadGroupVisible

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/ThreadTimingSharedState.h, строка 142 · function

```
bool UE::Insights::TimingProfiler::FThreadTimingSharedState::FTimingViewLocalSettings::IsCpuThreadGroupVisible(const TCHAR * GroupName) const
```

Возвращает результат Settings.IsCpuThreadGroupVisible с аргументами GroupName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 142–142

```
142 Возвращает Settings.IsCpuThreadGroupVisible(GroupName)
```

<a id="sym-979167"></a>

## UE::Insights::TimingProfiler::FThreadTimingSharedState::FTimingViewLocalSettings::HasCpuThreadGroup

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/ThreadTimingSharedState.h, строка 143 · function

```
bool UE::Insights::TimingProfiler::FThreadTimingSharedState::FTimingViewLocalSettings::HasCpuThreadGroup(const TCHAR * GroupName) const
```

Возвращает результат Settings.HasCpuThreadGroup с аргументами GroupName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 143–143

```
143 Возвращает Settings.HasCpuThreadGroup(GroupName)
```

<a id="sym-979168"></a>

## UE::Insights::TimingProfiler::FThreadTimingSharedState::FTimingViewLocalSettings::AddCpuThreadGroup

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/ThreadTimingSharedState.h, строка 144 · function

```
void UE::Insights::TimingProfiler::FThreadTimingSharedState::FTimingViewLocalSettings::AddCpuThreadGroup(const TCHAR * GroupName,bool bIsVisible)
```

Передаёт управление Settings.AddCpuThreadGroup с аргументами GroupName, bIsVisible. Сам вызов записан как отдельная инструкция.

AST · строки 144–144

```
144 Вызывает Settings.AddCpuThreadGroup(GroupName, bIsVisible)
```

<a id="sym-979169"></a>

## UE::Insights::TimingProfiler::FThreadTimingSharedState::FTimingViewLocalSettings::RemoveCpuThreadGroup

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/ThreadTimingSharedState.h, строка 145 · function

```
void UE::Insights::TimingProfiler::FThreadTimingSharedState::FTimingViewLocalSettings::RemoveCpuThreadGroup(const TCHAR * GroupName)
```

Передаёт управление Settings.RemoveCpuThreadGroup с аргументами GroupName. Сам вызов записан как отдельная инструкция.

AST · строки 145–145

```
145 Вызывает Settings.RemoveCpuThreadGroup(GroupName)
```

<a id="sym-979170"></a>

## UE::Insights::TimingProfiler::FThreadTimingSharedState::FTimingViewLocalSettings::ResetCpuThreadGroups

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/ThreadTimingSharedState.h, строка 146 · function

```
void UE::Insights::TimingProfiler::FThreadTimingSharedState::FTimingViewLocalSettings::ResetCpuThreadGroups()
```

Передаёт управление Settings.ResetCpuThreadGroups без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 146–146

```
146 Вызывает Settings.ResetCpuThreadGroups()
```

<a id="sym-979171"></a>

## UE::Insights::TimingProfiler::FThreadTimingSharedState::FTimingViewLocalSettings::Reset

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/ThreadTimingSharedState.h, строка 147 · function

```
void UE::Insights::TimingProfiler::FThreadTimingSharedState::FTimingViewLocalSettings::Reset()
```

Передаёт управление Settings.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 147–147

```
147 Вызывает Settings.Reset()
```

<a id="sym-979172"></a>

## UE::Insights::TimingProfiler::FThreadTimingSharedState::FThreadTimingSharedState

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/ThreadTimingSharedState.h, строка 154 · prototype

```
UE::Insights::TimingProfiler::FThreadTimingSharedState::FThreadTimingSharedState(STimingView * InTimingView)
```

Реализация для этой записи пока не установлена.

<a id="sym-979173"></a>

## UE::Insights::TimingProfiler::FThreadTimingSharedState::~FThreadTimingSharedState

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/ThreadTimingSharedState.h, строка 155 · prototype

```
UE::Insights::TimingProfiler::FThreadTimingSharedState::~FThreadTimingSharedState()
```

Явное объявление · строки 155–155

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-979174"></a>

## UE::Insights::TimingProfiler::FThreadTimingSharedState::GetOldGpu1Track

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/ThreadTimingSharedState.h, строка 160 · function

```
TSharedPtr<FGpuTimingTrack> UE::Insights::TimingProfiler::FThreadTimingSharedState::GetOldGpu1Track()
```

AST · строки 160–160

```
160 Возвращает OldGpu1Track
```

<a id="sym-979175"></a>

## UE::Insights::TimingProfiler::FThreadTimingSharedState::GetOldGpu2Track

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/ThreadTimingSharedState.h, строка 161 · function

```
TSharedPtr<FGpuTimingTrack> UE::Insights::TimingProfiler::FThreadTimingSharedState::GetOldGpu2Track()
```

AST · строки 161–161

```
161 Возвращает OldGpu2Track
```

<a id="sym-979176"></a>

## UE::Insights::TimingProfiler::FThreadTimingSharedState::IsOldGpu1TrackVisible

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/ThreadTimingSharedState.h, строка 162 · prototype

```
bool UE::Insights::TimingProfiler::FThreadTimingSharedState::IsOldGpu1TrackVisible() const
```

[Разбор связанной реализации](symbols-0980.md#sym-979085)

<a id="sym-979177"></a>

## UE::Insights::TimingProfiler::FThreadTimingSharedState::IsOldGpu2TrackVisible

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/ThreadTimingSharedState.h, строка 163 · prototype

```
bool UE::Insights::TimingProfiler::FThreadTimingSharedState::IsOldGpu2TrackVisible() const
```

[Разбор связанной реализации](symbols-0980.md#sym-979086)

<a id="sym-979178"></a>

## UE::Insights::TimingProfiler::FThreadTimingSharedState::GetGpuTrack

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/ThreadTimingSharedState.h, строка 165 · prototype

```
TSharedPtr<FGpuQueueTimingTrack> UE::Insights::TimingProfiler::FThreadTimingSharedState::GetGpuTrack(uint32 InQueueId)
```

[Разбор связанной реализации](symbols-0980.md#sym-979084)

<a id="sym-979179"></a>

## UE::Insights::TimingProfiler::FThreadTimingSharedState::IsAnyGpuTrackVisible

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/ThreadTimingSharedState.h, строка 166 · prototype

```
bool UE::Insights::TimingProfiler::FThreadTimingSharedState::IsAnyGpuTrackVisible() const
```

[Разбор связанной реализации](symbols-0980.md#sym-979087)

<a id="sym-979180"></a>

## UE::Insights::TimingProfiler::FThreadTimingSharedState::IsGpuTrackVisible

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/ThreadTimingSharedState.h, строка 167 · prototype

```
bool UE::Insights::TimingProfiler::FThreadTimingSharedState::IsGpuTrackVisible(uint32 InQueueId) const
```

[Разбор связанной реализации](symbols-0980.md#sym-979088)

<a id="sym-979181"></a>

## UE::Insights::TimingProfiler::FThreadTimingSharedState::GetVisibleGpuQueues

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/ThreadTimingSharedState.h, строка 168 · prototype

```
void UE::Insights::TimingProfiler::FThreadTimingSharedState::GetVisibleGpuQueues(TSet<uint32> & OutSet) const
```

[Разбор связанной реализации](symbols-0980.md#sym-979090)

<a id="sym-979182"></a>

## UE::Insights::TimingProfiler::FThreadTimingSharedState::IsAllGpuTracksToggleOn

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/ThreadTimingSharedState.h, строка 170 · function

```
bool UE::Insights::TimingProfiler::FThreadTimingSharedState::IsAllGpuTracksToggleOn() const
```

Возвращает результат TimingViewSettings->IsToggleOptionEnabled с аргументами FTimingViewSettings::Option_ShowAllGpuTracks. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 170–170

```
170 Возвращает TimingViewSettings->IsToggleOptionEnabled(FTimingViewSettings::Option_ShowAllGpuTracks)
```

<a id="sym-979183"></a>

## UE::Insights::TimingProfiler::FThreadTimingSharedState::SetAllGpuTracksToggle

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/ThreadTimingSharedState.h, строка 171 · prototype

```
void UE::Insights::TimingProfiler::FThreadTimingSharedState::SetAllGpuTracksToggle(bool bOnOff)
```

[Разбор связанной реализации](symbols-0980.md#sym-979115)

<a id="sym-979184"></a>

## UE::Insights::TimingProfiler::FThreadTimingSharedState::ShowAllGpuTracks

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/ThreadTimingSharedState.h, строка 172 · function

```
void UE::Insights::TimingProfiler::FThreadTimingSharedState::ShowAllGpuTracks()
```

Передаёт управление SetAllGpuTracksToggle с аргументами true. Сам вызов записан как отдельная инструкция.

AST · строки 172–172

```
172 Вызывает SetAllGpuTracksToggle(true)
```

<a id="sym-979185"></a>

## UE::Insights::TimingProfiler::FThreadTimingSharedState::HideAllGpuTracks

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/ThreadTimingSharedState.h, строка 173 · function

```
void UE::Insights::TimingProfiler::FThreadTimingSharedState::HideAllGpuTracks()
```

Передаёт управление SetAllGpuTracksToggle с аргументами false. Сам вызов записан как отдельная инструкция.

AST · строки 173–173

```
173 Вызывает SetAllGpuTracksToggle(false)
```

<a id="sym-979186"></a>

## UE::Insights::TimingProfiler::FThreadTimingSharedState::ShowHideAllGpuTracks

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/ThreadTimingSharedState.h, строка 174 · function

```
void UE::Insights::TimingProfiler::FThreadTimingSharedState::ShowHideAllGpuTracks()
```

AST · строки 174–174

```
174 Вызывает SetAllGpuTracksToggle(!IsAllGpuTracksToggleOn())
```

<a id="sym-979187"></a>

## UE::Insights::TimingProfiler::FThreadTimingSharedState::AreOverlaysVisibleInGpuQueueTracks

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/ThreadTimingSharedState.h, строка 176 · function

```
bool UE::Insights::TimingProfiler::FThreadTimingSharedState::AreOverlaysVisibleInGpuQueueTracks() const
```

Возвращает результат TimingViewSettings->IsToggleOptionEnabled с аргументами FTimingViewSettings::Option_ShowGpuWorkOverlays. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 176–176

```
176 Возвращает TimingViewSettings->IsToggleOptionEnabled(FTimingViewSettings::Option_ShowGpuWorkOverlays)
```

<a id="sym-979188"></a>

## UE::Insights::TimingProfiler::FThreadTimingSharedState::AreExtendedLinesVisibleInGpuQueueTracks

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/ThreadTimingSharedState.h, строка 177 · function

```
bool UE::Insights::TimingProfiler::FThreadTimingSharedState::AreExtendedLinesVisibleInGpuQueueTracks() const
```

Возвращает результат TimingViewSettings->IsToggleOptionEnabled с аргументами FTimingViewSettings::Option_ShowGpuWorkExtendedLines. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 177–177

```
177 Возвращает TimingViewSettings->IsToggleOptionEnabled(FTimingViewSettings::Option_ShowGpuWorkExtendedLines)
```

<a id="sym-979189"></a>

## UE::Insights::TimingProfiler::FThreadTimingSharedState::AreGpuWorkTracksVisible

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/ThreadTimingSharedState.h, строка 179 · function

```
bool UE::Insights::TimingProfiler::FThreadTimingSharedState::AreGpuWorkTracksVisible() const
```

Возвращает результат TimingViewSettings->IsToggleOptionEnabled с аргументами FTimingViewSettings::Option_ShowGpuWorkTracks. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 179–179

```
179 Возвращает TimingViewSettings->IsToggleOptionEnabled(FTimingViewSettings::Option_ShowGpuWorkTracks)
```

<a id="sym-979190"></a>

## UE::Insights::TimingProfiler::FThreadTimingSharedState::SetGpuWorkTracksVisibility

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/ThreadTimingSharedState.h, строка 180 · prototype

```
void UE::Insights::TimingProfiler::FThreadTimingSharedState::SetGpuWorkTracksVisibility(bool bOnOff)
```

[Разбор связанной реализации](symbols-0980.md#sym-979123)

<a id="sym-979191"></a>

## UE::Insights::TimingProfiler::FThreadTimingSharedState::AreGpuFencesTracksVisible

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/ThreadTimingSharedState.h, строка 182 · function

```
bool UE::Insights::TimingProfiler::FThreadTimingSharedState::AreGpuFencesTracksVisible() const
```

Возвращает результат TimingViewSettings->IsToggleOptionEnabled с аргументами FTimingViewSettings::Option_ShowGpuFencesTracks. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 182–182

```
182 Возвращает TimingViewSettings->IsToggleOptionEnabled(FTimingViewSettings::Option_ShowGpuFencesTracks)
```

<a id="sym-979192"></a>

## UE::Insights::TimingProfiler::FThreadTimingSharedState::SetGpuFencesTracksVisibility

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/ThreadTimingSharedState.h, строка 183 · prototype

```
void UE::Insights::TimingProfiler::FThreadTimingSharedState::SetGpuFencesTracksVisibility(bool bOnOff)
```

[Разбор связанной реализации](symbols-0980.md#sym-979127)

<a id="sym-979193"></a>

## UE::Insights::TimingProfiler::FThreadTimingSharedState::AreGpuFencesExtendedLinesVisible

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/ThreadTimingSharedState.h, строка 185 · function

```
bool UE::Insights::TimingProfiler::FThreadTimingSharedState::AreGpuFencesExtendedLinesVisible() const
```

Возвращает результат TimingViewSettings->IsToggleOptionEnabled с аргументами FTimingViewSettings::Option_ShowGpuFencesExtendedLines. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 185–185

```
185 Возвращает TimingViewSettings->IsToggleOptionEnabled(FTimingViewSettings::Option_ShowGpuFencesExtendedLines)
```

<a id="sym-979194"></a>

## UE::Insights::TimingProfiler::FThreadTimingSharedState::AreGpuFenceRelationsVisible

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/ThreadTimingSharedState.h, строка 186 · function

```
bool UE::Insights::TimingProfiler::FThreadTimingSharedState::AreGpuFenceRelationsVisible() const
```

Возвращает результат TimingViewSettings->IsToggleOptionEnabled с аргументами FTimingViewSettings::Option_ShowGpuFencesRelations. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 186–186

```
186 Возвращает TimingViewSettings->IsToggleOptionEnabled(FTimingViewSettings::Option_ShowGpuFencesRelations)
```

<a id="sym-979195"></a>

## UE::Insights::TimingProfiler::FThreadTimingSharedState::AreVerseTracksAvailable

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/ThreadTimingSharedState.h, строка 191 · prototype

```
bool UE::Insights::TimingProfiler::FThreadTimingSharedState::AreVerseTracksAvailable() const
```

[Разбор связанной реализации](symbols-0980.md#sym-979100)

<a id="sym-979196"></a>

## UE::Insights::TimingProfiler::FThreadTimingSharedState::GetVerseSamplingTrack

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/ThreadTimingSharedState.h, строка 193 · function

```
TSharedPtr<FVerseTimingTrack> UE::Insights::TimingProfiler::FThreadTimingSharedState::GetVerseSamplingTrack()
```

AST · строки 193–193

```
193 Возвращает VerseSamplingTrack
```

<a id="sym-979197"></a>

## UE::Insights::TimingProfiler::FThreadTimingSharedState::IsVerseSamplingTrackVisible

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/ThreadTimingSharedState.h, строка 194 · prototype

```
bool UE::Insights::TimingProfiler::FThreadTimingSharedState::IsVerseSamplingTrackVisible() const
```

[Разбор связанной реализации](symbols-0980.md#sym-979089)

<a id="sym-979198"></a>

## UE::Insights::TimingProfiler::FThreadTimingSharedState::IsAllVerseTracksToggleOn

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/ThreadTimingSharedState.h, строка 196 · function

```
bool UE::Insights::TimingProfiler::FThreadTimingSharedState::IsAllVerseTracksToggleOn() const
```

Возвращает результат TimingViewSettings->IsToggleOptionEnabled с аргументами FTimingViewSettings::Option_ShowAllVerseTracks. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 196–196

```
196 Возвращает TimingViewSettings->IsToggleOptionEnabled(FTimingViewSettings::Option_ShowAllVerseTracks)
```

<a id="sym-979199"></a>

## UE::Insights::TimingProfiler::FThreadTimingSharedState::SetAllVerseTracksToggle

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/ThreadTimingSharedState.h, строка 197 · prototype

```
void UE::Insights::TimingProfiler::FThreadTimingSharedState::SetAllVerseTracksToggle(bool bOnOff)
```

[Разбор связанной реализации](symbols-0980.md#sym-979112)

<a id="sym-979200"></a>

## UE::Insights::TimingProfiler::FThreadTimingSharedState::ShowAllVerseTracks

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/ThreadTimingSharedState.h, строка 198 · function

```
void UE::Insights::TimingProfiler::FThreadTimingSharedState::ShowAllVerseTracks()
```

Передаёт управление SetAllVerseTracksToggle с аргументами true. Сам вызов записан как отдельная инструкция.

AST · строки 198–198

```
198 Вызывает SetAllVerseTracksToggle(true)
```

<a id="sym-979201"></a>

## UE::Insights::TimingProfiler::FThreadTimingSharedState::HideAllVerseTracks

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/ThreadTimingSharedState.h, строка 199 · function

```
void UE::Insights::TimingProfiler::FThreadTimingSharedState::HideAllVerseTracks()
```

Передаёт управление SetAllVerseTracksToggle с аргументами false. Сам вызов записан как отдельная инструкция.

AST · строки 199–199

```
199 Вызывает SetAllVerseTracksToggle(false)
```

<a id="sym-979202"></a>

## UE::Insights::TimingProfiler::FThreadTimingSharedState::ShowHideAllVerseTracks

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/ThreadTimingSharedState.h, строка 200 · function

```
void UE::Insights::TimingProfiler::FThreadTimingSharedState::ShowHideAllVerseTracks()
```

AST · строки 200–200

```
200 Вызывает SetAllVerseTracksToggle(!IsAllVerseTracksToggleOn())
```

<a id="sym-979203"></a>

## UE::Insights::TimingProfiler::FThreadTimingSharedState::GetCpuTrack

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/ThreadTimingSharedState.h, строка 205 · prototype

```
TSharedPtr<FCpuTimingTrack> UE::Insights::TimingProfiler::FThreadTimingSharedState::GetCpuTrack(uint32 InThreadId)
```

[Разбор связанной реализации](symbols-0980.md#sym-979091)

<a id="sym-979204"></a>

## UE::Insights::TimingProfiler::FThreadTimingSharedState::GetAllCpuTracks

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/ThreadTimingSharedState.h, строка 206 · function

```
const TMap<uint32,TSharedPtr<FCpuTimingTrack>> & UE::Insights::TimingProfiler::FThreadTimingSharedState::GetAllCpuTracks()
```

Границы Ctags · строки 206–206

```
206 Возвращает CpuTracks
```

<a id="sym-979205"></a>

## UE::Insights::TimingProfiler::FThreadTimingSharedState::IsCpuTrackVisible

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/ThreadTimingSharedState.h, строка 207 · prototype

```
bool UE::Insights::TimingProfiler::FThreadTimingSharedState::IsCpuTrackVisible(uint32 InThreadId) const
```

[Разбор связанной реализации](symbols-0980.md#sym-979092)

<a id="sym-979206"></a>

## UE::Insights::TimingProfiler::FThreadTimingSharedState::GetVisibleCpuThreads

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/ThreadTimingSharedState.h, строка 208 · prototype

```
void UE::Insights::TimingProfiler::FThreadTimingSharedState::GetVisibleCpuThreads(TSet<uint32> & OutSet) const
```

[Разбор связанной реализации](symbols-0980.md#sym-979093)

<a id="sym-979207"></a>

## UE::Insights::TimingProfiler::FThreadTimingSharedState::IsAllCpuTracksToggleOn

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/ThreadTimingSharedState.h, строка 210 · function

```
bool UE::Insights::TimingProfiler::FThreadTimingSharedState::IsAllCpuTracksToggleOn() const
```

Возвращает результат TimingViewSettings->IsToggleOptionEnabled с аргументами FTimingViewSettings::Option_ShowAllCpuTracks. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 210–210

```
210 Возвращает TimingViewSettings->IsToggleOptionEnabled(FTimingViewSettings::Option_ShowAllCpuTracks)
```

<a id="sym-979208"></a>

## UE::Insights::TimingProfiler::FThreadTimingSharedState::SetAllCpuTracksToggle

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/ThreadTimingSharedState.h, строка 211 · prototype

```
void UE::Insights::TimingProfiler::FThreadTimingSharedState::SetAllCpuTracksToggle(bool bOnOff)
```

[Разбор связанной реализации](symbols-0980.md#sym-979113)

<a id="sym-979209"></a>

## UE::Insights::TimingProfiler::FThreadTimingSharedState::ShowAllCpuTracks

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/ThreadTimingSharedState.h, строка 212 · function

```
void UE::Insights::TimingProfiler::FThreadTimingSharedState::ShowAllCpuTracks()
```

Передаёт управление SetAllCpuTracksToggle с аргументами true. Сам вызов записан как отдельная инструкция.

AST · строки 212–212

```
212 Вызывает SetAllCpuTracksToggle(true)
```

<a id="sym-979210"></a>

## UE::Insights::TimingProfiler::FThreadTimingSharedState::HideAllCpuTracks

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/ThreadTimingSharedState.h, строка 213 · function

```
void UE::Insights::TimingProfiler::FThreadTimingSharedState::HideAllCpuTracks()
```

Передаёт управление SetAllCpuTracksToggle с аргументами false. Сам вызов записан как отдельная инструкция.

AST · строки 213–213

```
213 Вызывает SetAllCpuTracksToggle(false)
```

<a id="sym-979211"></a>

## UE::Insights::TimingProfiler::FThreadTimingSharedState::ShowHideAllCpuTracks

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/ThreadTimingSharedState.h, строка 214 · function

```
void UE::Insights::TimingProfiler::FThreadTimingSharedState::ShowHideAllCpuTracks()
```

AST · строки 214–214

```
214 Вызывает SetAllCpuTracksToggle(!IsAllCpuTracksToggleOn())
```

<a id="sym-979212"></a>

## UE::Insights::TimingProfiler::FThreadTimingSharedState::AreCpuSamplingTracksAvailable

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/ThreadTimingSharedState.h, строка 219 · prototype

```
bool UE::Insights::TimingProfiler::FThreadTimingSharedState::AreCpuSamplingTracksAvailable() const
```

[Разбор связанной реализации](symbols-0980.md#sym-979099)

<a id="sym-979213"></a>

## UE::Insights::TimingProfiler::FThreadTimingSharedState::GetCpuSamplingTrack

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/ThreadTimingSharedState.h, строка 221 · prototype

```
TSharedPtr<FCpuStackSampleTimingTrack> UE::Insights::TimingProfiler::FThreadTimingSharedState::GetCpuSamplingTrack(uint32 InSystemThreadId)
```

[Разбор связанной реализации](symbols-0980.md#sym-979094)

<a id="sym-979214"></a>

## UE::Insights::TimingProfiler::FThreadTimingSharedState::GetAllCpuSamplingTracks

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/ThreadTimingSharedState.h, строка 222 · function

```
const TMap<uint32,TSharedPtr<FCpuStackSampleTimingTrack>> & UE::Insights::TimingProfiler::FThreadTimingSharedState::GetAllCpuSamplingTracks()
```

Границы Ctags · строки 222–222

```
222 Возвращает CpuStackSampleTracks
```

<a id="sym-979215"></a>

## UE::Insights::TimingProfiler::FThreadTimingSharedState::IsCpuSamplingTrackVisible

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/ThreadTimingSharedState.h, строка 223 · prototype

```
bool UE::Insights::TimingProfiler::FThreadTimingSharedState::IsCpuSamplingTrackVisible(uint32 InSystemThreadId) const
```

[Разбор связанной реализации](symbols-0980.md#sym-979095)

<a id="sym-979216"></a>

## UE::Insights::TimingProfiler::FThreadTimingSharedState::GetVisibleCpuSamplingThreads

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/ThreadTimingSharedState.h, строка 224 · prototype

```
void UE::Insights::TimingProfiler::FThreadTimingSharedState::GetVisibleCpuSamplingThreads(TSet<uint32> & OutSet) const
```

[Разбор связанной реализации](symbols-0980.md#sym-979096)

<a id="sym-979217"></a>

## UE::Insights::TimingProfiler::FThreadTimingSharedState::IsAllCpuSamplingTracksToggleOn

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/ThreadTimingSharedState.h, строка 226 · function

```
bool UE::Insights::TimingProfiler::FThreadTimingSharedState::IsAllCpuSamplingTracksToggleOn() const
```

Возвращает результат TimingViewSettings->IsToggleOptionEnabled с аргументами FTimingViewSettings::Option_ShowAllCpuSamplingTracks. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 226–226

```
226 Возвращает TimingViewSettings->IsToggleOptionEnabled(FTimingViewSettings::Option_ShowAllCpuSamplingTracks)
```

<a id="sym-979218"></a>

## UE::Insights::TimingProfiler::FThreadTimingSharedState::SetAllCpuSamplingTracksToggle

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/ThreadTimingSharedState.h, строка 227 · prototype

```
void UE::Insights::TimingProfiler::FThreadTimingSharedState::SetAllCpuSamplingTracksToggle(bool bOnOff)
```

[Разбор связанной реализации](symbols-0980.md#sym-979114)

<a id="sym-979219"></a>

## UE::Insights::TimingProfiler::FThreadTimingSharedState::ShowAllCpuSamplingTracks

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/ThreadTimingSharedState.h, строка 228 · function

```
void UE::Insights::TimingProfiler::FThreadTimingSharedState::ShowAllCpuSamplingTracks()
```

Передаёт управление SetAllCpuSamplingTracksToggle с аргументами true. Сам вызов записан как отдельная инструкция.

AST · строки 228–228

```
228 Вызывает SetAllCpuSamplingTracksToggle(true)
```

<a id="sym-979220"></a>

## UE::Insights::TimingProfiler::FThreadTimingSharedState::HideAllCpuSamplingTracks

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/ThreadTimingSharedState.h, строка 229 · function

```
void UE::Insights::TimingProfiler::FThreadTimingSharedState::HideAllCpuSamplingTracks()
```

Передаёт управление SetAllCpuSamplingTracksToggle с аргументами false. Сам вызов записан как отдельная инструкция.

AST · строки 229–229

```
229 Вызывает SetAllCpuSamplingTracksToggle(false)
```

<a id="sym-979221"></a>

## UE::Insights::TimingProfiler::FThreadTimingSharedState::ShowHideAllCpuSamplingTracks

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/ThreadTimingSharedState.h, строка 230 · function

```
void UE::Insights::TimingProfiler::FThreadTimingSharedState::ShowHideAllCpuSamplingTracks()
```

AST · строки 230–230

```
230 Вызывает SetAllCpuSamplingTracksToggle(!IsAllCpuSamplingTracksToggleOn())
```

<a id="sym-979222"></a>

## UE::Insights::TimingProfiler::FThreadTimingSharedState::OnBeginSession

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/ThreadTimingSharedState.h, строка 235 · prototype

```
void UE::Insights::TimingProfiler::FThreadTimingSharedState::OnBeginSession(Timing::ITimingViewSession & InSession)
```

[Разбор связанной реализации](symbols-0980.md#sym-979101)

<a id="sym-979223"></a>

## UE::Insights::TimingProfiler::FThreadTimingSharedState::OnEndSession

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/ThreadTimingSharedState.h, строка 236 · prototype

```
void UE::Insights::TimingProfiler::FThreadTimingSharedState::OnEndSession(Timing::ITimingViewSession & InSession)
```

[Разбор связанной реализации](symbols-0980.md#sym-979102)

<a id="sym-979224"></a>

## UE::Insights::TimingProfiler::FThreadTimingSharedState::Tick

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/ThreadTimingSharedState.h, строка 237 · prototype

```
void UE::Insights::TimingProfiler::FThreadTimingSharedState::Tick(Timing::ITimingViewSession & InSession,const TraceServices::IAnalysisSession & InAnalysisSession)
```

[Разбор связанной реализации](symbols-0980.md#sym-979103)

<a id="sym-979225"></a>

## UE::Insights::TimingProfiler::FThreadTimingSharedState::ExtendGpuTracksFilterMenu

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/ThreadTimingSharedState.h, строка 238 · prototype

```
void UE::Insights::TimingProfiler::FThreadTimingSharedState::ExtendGpuTracksFilterMenu(Timing::ITimingViewSession & InSession,FMenuBuilder & InMenuBuilder)
```

[Разбор связанной реализации](symbols-0980.md#sym-979107)

<a id="sym-979226"></a>

## UE::Insights::TimingProfiler::FThreadTimingSharedState::ExtendCpuTracksFilterMenu

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/ThreadTimingSharedState.h, строка 239 · prototype

```
void UE::Insights::TimingProfiler::FThreadTimingSharedState::ExtendCpuTracksFilterMenu(Timing::ITimingViewSession & InSession,FMenuBuilder & InMenuBuilder)
```

[Разбор связанной реализации](symbols-0980.md#sym-979108)

<a id="sym-979227"></a>

## UE::Insights::TimingProfiler::FThreadTimingSharedState::BindCommands

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/ThreadTimingSharedState.h, строка 243 · prototype

```
void UE::Insights::TimingProfiler::FThreadTimingSharedState::BindCommands()
```

[Разбор связанной реализации](symbols-0980.md#sym-979109)

<a id="sym-979228"></a>

## UE::Insights::TimingProfiler::FThreadTimingSharedState::ResetToDefaultValues

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/ThreadTimingSharedState.h, строка 245 · prototype

```
void UE::Insights::TimingProfiler::FThreadTimingSharedState::ResetToDefaultValues()
```

[Разбор связанной реализации](symbols-0980.md#sym-979098)

<a id="sym-979229"></a>

## UE::Insights::TimingProfiler::FThreadTimingSharedState::GetVisibleTimelineIndexes

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/ThreadTimingSharedState.h, строка 247 · prototype

```
void UE::Insights::TimingProfiler::FThreadTimingSharedState::GetVisibleTimelineIndexes(TSet<uint32> & OutSet) const
```

[Разбор связанной реализации](symbols-0980.md#sym-979097)

<a id="sym-979230"></a>

## UE::Insights::TimingProfiler::FThreadTimingSharedState::FindMaxEventInstance

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/ThreadTimingSharedState.h, строка 249 · prototype

```
TSharedPtr<const ITimingEvent> UE::Insights::TimingProfiler::FThreadTimingSharedState::FindMaxEventInstance(uint32 TimerId,double StartTime,double EndTime,double MaxValidTime)
```

[Разбор связанной реализации](symbols-0980.md#sym-979119)

<a id="sym-979231"></a>

## UE::Insights::TimingProfiler::FThreadTimingSharedState::FindMinEventInstance

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/ThreadTimingSharedState.h, строка 250 · prototype

```
TSharedPtr<const ITimingEvent> UE::Insights::TimingProfiler::FThreadTimingSharedState::FindMinEventInstance(uint32 TimerId,double StartTime,double EndTime,double MaxValidTime)
```

[Разбор связанной реализации](symbols-0980.md#sym-979121)

<a id="sym-979232"></a>

## UE::Insights::TimingProfiler::FThreadTimingSharedState::CreateThreadGroupsMenu

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/ThreadTimingSharedState.h, строка 253 · prototype

```
void UE::Insights::TimingProfiler::FThreadTimingSharedState::CreateThreadGroupsMenu(FMenuBuilder & MenuBuilder)
```

[Разбор связанной реализации](symbols-0980.md#sym-979110)

<a id="sym-979233"></a>

## UE::Insights::TimingProfiler::FThreadTimingSharedState::ToggleTrackVisibilityByGroup_IsChecked

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/ThreadTimingSharedState.h, строка 255 · prototype

```
bool UE::Insights::TimingProfiler::FThreadTimingSharedState::ToggleTrackVisibilityByGroup_IsChecked(const TCHAR * InGroupName) const
```

[Разбор связанной реализации](symbols-0980.md#sym-979116)

<a id="sym-979234"></a>

## UE::Insights::TimingProfiler::FThreadTimingSharedState::ToggleTrackVisibilityByGroup_Execute

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/ThreadTimingSharedState.h, строка 256 · prototype

```
void UE::Insights::TimingProfiler::FThreadTimingSharedState::ToggleTrackVisibilityByGroup_Execute(const TCHAR * InGroupName)
```

[Разбор связанной реализации](symbols-0980.md#sym-979117)

<a id="sym-979235"></a>

## UE::Insights::TimingProfiler::FThreadTimingSharedState::ToggleOptionState

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/ThreadTimingSharedState.h, строка 257 · prototype

```
void UE::Insights::TimingProfiler::FThreadTimingSharedState::ToggleOptionState(const TCHAR * CommandName)
```

[Разбор связанной реализации](symbols-0980.md#sym-979118)

<a id="sym-979236"></a>

## UE::Insights::TimingProfiler::FThreadTimingSharedState::Command_ShowGpuWorkTracks_Execute

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/ThreadTimingSharedState.h, строка 262 · function

```
void UE::Insights::TimingProfiler::FThreadTimingSharedState::Command_ShowGpuWorkTracks_Execute()
```

AST · строки 262–262

```
262 Вызывает SetGpuWorkTracksVisibility(!AreGpuWorkTracksVisible())
```

<a id="sym-979237"></a>

## UE::Insights::TimingProfiler::FThreadTimingSharedState::Command_ShowGpuWorkTracks_CanExecute

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/ThreadTimingSharedState.h, строка 263 · function

```
bool UE::Insights::TimingProfiler::FThreadTimingSharedState::Command_ShowGpuWorkTracks_CanExecute()
```

AST · строки 263–263

```
263 Возвращает GpuTracks.Num() > 0
```

<a id="sym-979238"></a>

## UE::Insights::TimingProfiler::FThreadTimingSharedState::Command_ShowGpuWorkTracks_IsChecked

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/ThreadTimingSharedState.h, строка 264 · function

```
bool UE::Insights::TimingProfiler::FThreadTimingSharedState::Command_ShowGpuWorkTracks_IsChecked()
```

Возвращает результат AreGpuWorkTracksVisible без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 264–264

```
264 Возвращает AreGpuWorkTracksVisible()
```

<a id="sym-979239"></a>

## UE::Insights::TimingProfiler::FThreadTimingSharedState::Command_ShowGpuWorkOverlays_Execute

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/ThreadTimingSharedState.h, строка 266 · function

```
void UE::Insights::TimingProfiler::FThreadTimingSharedState::Command_ShowGpuWorkOverlays_Execute()
```

Передаёт управление ToggleOptionState с аргументами FTimingViewSettings::Option_ShowGpuWorkOverlays. Сам вызов записан как отдельная инструкция.

AST · строки 266–266

```
266 Вызывает ToggleOptionState(FTimingViewSettings::Option_ShowGpuWorkOverlays)
```

<a id="sym-979240"></a>

## UE::Insights::TimingProfiler::FThreadTimingSharedState::Command_ShowGpuWorkOverlays_CanExecute

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/ThreadTimingSharedState.h, строка 267 · function

```
bool UE::Insights::TimingProfiler::FThreadTimingSharedState::Command_ShowGpuWorkOverlays_CanExecute()
```

AST · строки 267–267

```
267 Возвращает AreGpuWorkTracksVisible() && GpuTracks.Num() > 0
```

<a id="sym-979241"></a>

## UE::Insights::TimingProfiler::FThreadTimingSharedState::Command_ShowGpuWorkOverlays_IsChecked

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/ThreadTimingSharedState.h, строка 268 · function

```
bool UE::Insights::TimingProfiler::FThreadTimingSharedState::Command_ShowGpuWorkOverlays_IsChecked()
```

Возвращает результат AreOverlaysVisibleInGpuQueueTracks без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 268–268

```
268 Возвращает AreOverlaysVisibleInGpuQueueTracks()
```

<a id="sym-979242"></a>

## UE::Insights::TimingProfiler::FThreadTimingSharedState::Command_ShowGpuWorkExtendedLines_Execute

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/ThreadTimingSharedState.h, строка 270 · function

```
void UE::Insights::TimingProfiler::FThreadTimingSharedState::Command_ShowGpuWorkExtendedLines_Execute()
```

Передаёт управление ToggleOptionState с аргументами FTimingViewSettings::Option_ShowGpuWorkExtendedLines. Сам вызов записан как отдельная инструкция.

AST · строки 270–270

```
270 Вызывает ToggleOptionState(FTimingViewSettings::Option_ShowGpuWorkExtendedLines)
```

<a id="sym-979243"></a>

## UE::Insights::TimingProfiler::FThreadTimingSharedState::Command_ShowGpuWorkExtendedLines_CanExecute

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/ThreadTimingSharedState.h, строка 271 · function

```
bool UE::Insights::TimingProfiler::FThreadTimingSharedState::Command_ShowGpuWorkExtendedLines_CanExecute()
```

AST · строки 271–271

```
271 Возвращает AreGpuWorkTracksVisible() && GpuTracks.Num() > 0
```

<a id="sym-979244"></a>

## UE::Insights::TimingProfiler::FThreadTimingSharedState::Command_ShowGpuWorkExtendedLines_IsChecked

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/ThreadTimingSharedState.h, строка 272 · function

```
bool UE::Insights::TimingProfiler::FThreadTimingSharedState::Command_ShowGpuWorkExtendedLines_IsChecked()
```

Возвращает результат AreExtendedLinesVisibleInGpuQueueTracks без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 272–272

```
272 Возвращает AreExtendedLinesVisibleInGpuQueueTracks()
```

<a id="sym-979245"></a>

## UE::Insights::TimingProfiler::FThreadTimingSharedState::Command_ShowGpuFencesExtendedLines_Execute

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/ThreadTimingSharedState.h, строка 274 · function

```
void UE::Insights::TimingProfiler::FThreadTimingSharedState::Command_ShowGpuFencesExtendedLines_Execute()
```

Передаёт управление ToggleOptionState с аргументами FTimingViewSettings::Option_ShowGpuFencesExtendedLines. Сам вызов записан как отдельная инструкция.

AST · строки 274–274

```
274 Вызывает ToggleOptionState(FTimingViewSettings::Option_ShowGpuFencesExtendedLines)
```

<a id="sym-979246"></a>

## UE::Insights::TimingProfiler::FThreadTimingSharedState::Command_ShowGpuFencesExtendedLines_CanExecute

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/ThreadTimingSharedState.h, строка 275 · function

```
bool UE::Insights::TimingProfiler::FThreadTimingSharedState::Command_ShowGpuFencesExtendedLines_CanExecute()
```

AST · строки 275–275

```
275 Возвращает AreGpuFencesTracksVisible() && GpuTracks.Num() > 0
```

<a id="sym-979247"></a>

## UE::Insights::TimingProfiler::FThreadTimingSharedState::Command_ShowGpuFencesExtendedLines_IsChecked

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/ThreadTimingSharedState.h, строка 276 · function

```
bool UE::Insights::TimingProfiler::FThreadTimingSharedState::Command_ShowGpuFencesExtendedLines_IsChecked()
```

Возвращает результат AreGpuFencesExtendedLinesVisible без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 276–276

```
276 Возвращает AreGpuFencesExtendedLinesVisible()
```

<a id="sym-979248"></a>

## UE::Insights::TimingProfiler::FThreadTimingSharedState::Command_ShowGpuFencesRelations_Execute

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/ThreadTimingSharedState.h, строка 278 · prototype

```
void UE::Insights::TimingProfiler::FThreadTimingSharedState::Command_ShowGpuFencesRelations_Execute()
```

[Разбор связанной реализации](symbols-0980.md#sym-979131)

<a id="sym-979249"></a>

## UE::Insights::TimingProfiler::FThreadTimingSharedState::Command_ShowGpuFencesRelations_CanExecute

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/ThreadTimingSharedState.h, строка 279 · function

```
bool UE::Insights::TimingProfiler::FThreadTimingSharedState::Command_ShowGpuFencesRelations_CanExecute()
```

AST · строки 279–279

```
279 Возвращает GpuTracks.Num() > 0
```

<a id="sym-979250"></a>

## UE::Insights::TimingProfiler::FThreadTimingSharedState::Command_ShowGpuFencesRelations_IsChecked

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/ThreadTimingSharedState.h, строка 280 · function

```
bool UE::Insights::TimingProfiler::FThreadTimingSharedState::Command_ShowGpuFencesRelations_IsChecked()
```

Возвращает результат AreGpuFenceRelationsVisible без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 280–280

```
280 Возвращает AreGpuFenceRelationsVisible()
```

<a id="sym-979251"></a>

## UE::Insights::TimingProfiler::FThreadTimingSharedState::Command_ShowGpuFencesTracks_Execute

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/ThreadTimingSharedState.h, строка 282 · function

```
void UE::Insights::TimingProfiler::FThreadTimingSharedState::Command_ShowGpuFencesTracks_Execute()
```

AST · строки 282–282

```
282 Вызывает SetGpuFencesTracksVisibility(!AreGpuFencesTracksVisible())
```

<a id="sym-979252"></a>

## UE::Insights::TimingProfiler::FThreadTimingSharedState::Command_ShowGpuFencesTracks_CanExecute

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/ThreadTimingSharedState.h, строка 283 · function

```
bool UE::Insights::TimingProfiler::FThreadTimingSharedState::Command_ShowGpuFencesTracks_CanExecute()
```

AST · строки 283–283

```
283 Возвращает GpuTracks.Num() > 0
```

<a id="sym-979253"></a>

## UE::Insights::TimingProfiler::FThreadTimingSharedState::Command_ShowGpuFencesTracks_IsChecked

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/ThreadTimingSharedState.h, строка 284 · function

```
bool UE::Insights::TimingProfiler::FThreadTimingSharedState::Command_ShowGpuFencesTracks_IsChecked()
```

Возвращает результат AreGpuFencesTracksVisible без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 284–284

```
284 Возвращает AreGpuFencesTracksVisible()
```

<a id="sym-979254"></a>

## UE::Insights::TimingProfiler::FThreadTimingSharedState::AddGpuWorkChildTracks

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/ThreadTimingSharedState.h, строка 286 · prototype

```
void UE::Insights::TimingProfiler::FThreadTimingSharedState::AddGpuWorkChildTracks()
```

[Разбор связанной реализации](symbols-0980.md#sym-979124)

<a id="sym-979255"></a>

## UE::Insights::TimingProfiler::FThreadTimingSharedState::RemoveGpuWorkChildTracks

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/ThreadTimingSharedState.h, строка 287 · prototype

```
void UE::Insights::TimingProfiler::FThreadTimingSharedState::RemoveGpuWorkChildTracks()
```

[Разбор связанной реализации](symbols-0980.md#sym-979126)

<a id="sym-979256"></a>

## UE::Insights::TimingProfiler::FThreadTimingSharedState::AddGpuFencesChildTracks

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/ThreadTimingSharedState.h, строка 289 · prototype

```
void UE::Insights::TimingProfiler::FThreadTimingSharedState::AddGpuFencesChildTracks()
```

[Разбор связанной реализации](symbols-0980.md#sym-979128)

<a id="sym-979257"></a>

## UE::Insights::TimingProfiler::FThreadTimingSharedState::RemoveGpuFencesChildTracks

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/ThreadTimingSharedState.h, строка 290 · prototype

```
void UE::Insights::TimingProfiler::FThreadTimingSharedState::RemoveGpuFencesChildTracks()
```

[Разбор связанной реализации](symbols-0980.md#sym-979130)

<a id="sym-979258"></a>

## UE::Insights::TimingProfiler::FThreadTimingSharedState::OnTimingEventSelected

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/ThreadTimingSharedState.h, строка 294 · prototype

```
void UE::Insights::TimingProfiler::FThreadTimingSharedState::OnTimingEventSelected(TSharedPtr<const ITimingEvent> InSelectedEvent)
```

[Разбор связанной реализации](symbols-0980.md#sym-979133)

<a id="sym-979259"></a>

## UE::Insights::TimingProfiler::FTimeMarker::FTimeMarker

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/TimeMarker.h, строка 24 · function

```
UE::Insights::TimingProfiler::FTimeMarker::FTimeMarker()
```

AST · строки 24–24

```
24 Пустое тело функции.
```

<a id="sym-979260"></a>

## UE::Insights::TimingProfiler::FTimeMarker::~FTimeMarker

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/TimeMarker.h, строка 25 · prototype

```
UE::Insights::TimingProfiler::FTimeMarker::~FTimeMarker()
```

Явное объявление · строки 25–25

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-979261"></a>

## UE::Insights::TimingProfiler::FTimeMarker::GetTime

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/TimeMarker.h, строка 27 · function

```
double UE::Insights::TimingProfiler::FTimeMarker::GetTime() const
```

AST · строки 27–27

```
27 Возвращает Time
```

<a id="sym-979262"></a>

## UE::Insights::TimingProfiler::FTimeMarker::SetTime

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/TimeMarker.h, строка 28 · function

```
void UE::Insights::TimingProfiler::FTimeMarker::SetTime(const double InTime)
```

Выполняет присваивание Time из InTime. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 28–28

```
28 Записывает в Time значение InTime
```

<a id="sym-979263"></a>

## UE::Insights::TimingProfiler::FTimeMarker::GetName

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/TimeMarker.h, строка 30 · function

```
const FString & UE::Insights::TimingProfiler::FTimeMarker::GetName() const
```

Границы Ctags · строки 30–30

```
30 Возвращает Name
```

<a id="sym-979264"></a>

## UE::Insights::TimingProfiler::FTimeMarker::SetName

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/TimeMarker.h, строка 31 · function

```
void UE::Insights::TimingProfiler::FTimeMarker::SetName(const FString & InName)
```

Выполняет присваивание Name из InName. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 31–31

```
31 Записывает в Name значение InName
```

<a id="sym-979265"></a>

## UE::Insights::TimingProfiler::FTimeMarker::GetColor

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/TimeMarker.h, строка 33 · function

```
const FLinearColor & UE::Insights::TimingProfiler::FTimeMarker::GetColor() const
```

Границы Ctags · строки 33–33

```
33 Возвращает Color
```

<a id="sym-979266"></a>

## UE::Insights::TimingProfiler::FTimeMarker::SetColor

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/TimeMarker.h, строка 34 · function

```
void UE::Insights::TimingProfiler::FTimeMarker::SetColor(const FLinearColor & InColor)
```

Выполняет присваивание Color из InColor. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 34–34

```
34 Записывает в Color значение InColor
```

<a id="sym-979267"></a>

## UE::Insights::TimingProfiler::FTimeMarker::IsVisible

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/TimeMarker.h, строка 36 · function

```
bool UE::Insights::TimingProfiler::FTimeMarker::IsVisible() const
```

AST · строки 36–36

```
36 Возвращает bIsVisible
```

<a id="sym-979268"></a>

## UE::Insights::TimingProfiler::FTimeMarker::SetVisibility

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/TimeMarker.h, строка 37 · function

```
void UE::Insights::TimingProfiler::FTimeMarker::SetVisibility(bool bOnOff)
```

Выполняет присваивание bIsVisible из bOnOff. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 37–37

```
37 Записывает в bIsVisible значение bOnOff
```

<a id="sym-979269"></a>

## UE::Insights::TimingProfiler::FTimeMarker::IsHighlighted

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/TimeMarker.h, строка 39 · function

```
bool UE::Insights::TimingProfiler::FTimeMarker::IsHighlighted() const
```

AST · строки 39–39

```
39 Возвращает bIsHighlighted
```

<a id="sym-979270"></a>

## UE::Insights::TimingProfiler::FTimeMarker::SetHighlighted

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/TimeMarker.h, строка 40 · function

```
void UE::Insights::TimingProfiler::FTimeMarker::SetHighlighted(bool bOnOff)
```

Выполняет присваивание bIsHighlighted из bOnOff. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 40–40

```
40 Записывает в bIsHighlighted значение bOnOff
```

<a id="sym-979271"></a>

## UE::Insights::TimingProfiler::FTimeMarker::IsDragging

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/TimeMarker.h, строка 42 · function

```
bool UE::Insights::TimingProfiler::FTimeMarker::IsDragging() const
```

AST · строки 42–42

```
42 Возвращает bIsDragging
```

<a id="sym-979272"></a>

## UE::Insights::TimingProfiler::FTimeMarker::StartDragging

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/TimeMarker.h, строка 43 · function

```
void UE::Insights::TimingProfiler::FTimeMarker::StartDragging()
```

Выполняет присваивание bIsDragging из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 43–43

```
43 Записывает в bIsDragging значение true
```

<a id="sym-979273"></a>

## UE::Insights::TimingProfiler::FTimeMarker::StopDragging

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/TimeMarker.h, строка 44 · function

```
void UE::Insights::TimingProfiler::FTimeMarker::StopDragging()
```

Выполняет присваивание bIsDragging из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 44–44

```
44 Записывает в bIsDragging значение false
```

<a id="sym-979274"></a>

## UE::Insights::TimingProfiler::FTimeMarker::GetCrtTextWidth

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/TimeMarker.h, строка 46 · function

```
float UE::Insights::TimingProfiler::FTimeMarker::GetCrtTextWidth() const
```

AST · строки 46–46

```
46 Возвращает CrtTextWidth
```

<a id="sym-979275"></a>

## UE::Insights::TimingProfiler::FTimeMarker::SetCrtTextWidthAnimated

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/TimeMarker.h, строка 47 · function

```
void UE::Insights::TimingProfiler::FTimeMarker::SetCrtTextWidthAnimated(const float InTextWidth) const
```

AST · строки 47–47

```
47 Записывает в CrtTextWidth значение CrtTextWidth * 0.6f + InTextWidth * 0.4f
```

<a id="sym-979276"></a>

## UE::Insights::TimingProfiler::FTimerAggregationWorker::FTimerAggregationWorker

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/TimerAggregator.cpp, строка 45 · function

```
UE::Insights::TimingProfiler::FTimerAggregationWorker::FTimerAggregationWorker(TSharedPtr<const TraceServices::IAnalysisSession> InSession,const FTimerAggregationParams & InParams)
```

AST · строки 45–58

```
46 Инициализирует — : Session(InSession) , StartTime(InParams.StartTime) , EndTime(InParams.EndTime) , GpuQueues(InParams.GpuQueues) , bIncludeOldGpu1(InParams.bIncludeOldGpu1) , bIncludeOldGpu2(InParams.bIncludeOldGpu2) , bIncludeVerseSampling(InParams.bIncludeVerseSampling) , CpuThreads(InParams.CpuThreads) , CpuSamplingThreads(InParams.CpuSamplingThreads) , AggregationMode(InParams.AggregationMode) , ResultTable()
57 Пустое тело функции.
```

<a id="sym-979277"></a>

## UE::Insights::TimingProfiler::FTimerAggregationWorker::~FTimerAggregationWorker

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/TimerAggregator.cpp, строка 60 · function

```
UE::Insights::TimingProfiler::FTimerAggregationWorker::~FTimerAggregationWorker()
```

AST · строки 60–62

```
61 Пустое тело функции.
```

<a id="sym-979278"></a>

## UE::Insights::TimingProfiler::FTimerAggregationWorker::DoWork

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/TimerAggregator.cpp, строка 64 · prototype

```
void UE::Insights::TimingProfiler::FTimerAggregationWorker::DoWork(TSharedPtr<TraceServices::FCancellationToken> CancellationToken)
```

[Разбор связанной реализации](symbols-0980.md#sym-979282)

<a id="sym-979279"></a>

## UE::Insights::TimingProfiler::FTimerAggregationWorker::GetResultTable

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/TimerAggregator.cpp, строка 66 · function

```
TraceServices::ITable<TraceServices::FTimingProfilerAggregatedStats> * UE::Insights::TimingProfiler::FTimerAggregationWorker::GetResultTable() const
```

Возвращает результат ResultTable.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 66–69

```
68 Возвращает ResultTable.Get()
```

<a id="sym-979280"></a>

## UE::Insights::TimingProfiler::FTimerAggregationWorker::ResetResults

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/TimerAggregator.cpp, строка 71 · function

```
void UE::Insights::TimingProfiler::FTimerAggregationWorker::ResetResults()
```

Передаёт управление ResultTable.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 71–74

```
73 Вызывает ResultTable.Reset()
```

<a id="sym-979281"></a>

## UE::Insights::TimingProfiler::FTimerAggregationWorker::GetFrameType

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/TimerAggregator.cpp, строка 76 · function

```
ETraceFrameType UE::Insights::TimingProfiler::FTimerAggregationWorker::GetFrameType() const
```

AST · строки 76–89

```
78 Выбор ветви — switch (AggregationMode)
80   Ветка ETimerAggregationMode::Instance
81     Возвращает ETraceFrameType::TraceFrameType_Count
82   Ветка ETimerAggregationMode::GameFrame
83     Возвращает ETraceFrameType::TraceFrameType_Game
84   Ветка ETimerAggregationMode::RenderingFrame
85     Возвращает ETraceFrameType::TraceFrameType_Rendering
86   Ветка default
87     Возвращает ETraceFrameType::TraceFrameType_Count
```

<a id="sym-979282"></a>

## UE::Insights::TimingProfiler::FTimerAggregationWorker::DoWork

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/TimerAggregator.cpp, строка 107 · function

```
void UE::Insights::TimingProfiler::FTimerAggregationWorker::DoWork(TSharedPtr<TraceServices::FCancellationToken> CancellationToken)
```

AST · строки 107–160

```
109 Если (!Session.IsValid())
111   Завершает вызов без значения
114 Объявляет — const TraceServices::ITimingProfilerProvider* TimingProfilerProvider = TraceServices::ReadTimingProfilerProvider(*Session.Get());
115 Если (!TimingProfilerProvider)
117   Завершает вызов без значения
120 Объявляет — TraceServices::FCreateAggregationParams Params;
121 Записывает в Params.IntervalStart значение StartTime
122 Записывает в Params.IntervalEnd значение EndTime
123 Записывает в Params.GpuQueueFilter значение [this](uint32 QueueId) { return GpuQueues.Contains(QueueId); }
124 Записывает в Params.bIncludeOldGpu1 значение bIncludeOldGpu1
125 Записывает в Params.bIncludeOldGpu2 значение bIncludeOldGpu2
126 Записывает в Params.bIncludeVerseSampling значение bIncludeVerseSampling
127 Записывает в Params.CpuThreadFilter значение [this](uint32 ThreadId) { return CpuThreads.Contains(ThreadId); }
128 Записывает в Params.FrameType значение GetFrameType()
129 Записывает в Params.CancellationToken значение CancellationToken
131 Объявляет — bool bHasCpuSamplingTimelines = false;
132 Если (CpuSamplingThreads.Num() > 0)
134   Объявляет — const TraceServices::IStackSamplesProvider* StackSamplesProvider = TraceServices::ReadStackSamplesProvider(*Session.Get());
135   Если (StackSamplesProvider)
137     Объявляет — TraceServices::FProviderReadScopeLock _(*StackSamplesProvider);
138     Перебор — for (uint32 SystemThreadId : CpuSamplingThreads)
140       Объявляет — const TraceServices::FStackSampleTimeline* Timeline = StackSamplesProvider->GetTimeline(SystemThreadId);
141       Если (Timeline)
143         Вызывает Params.CustomTimelines.Add(Timeline)
144         Записывает в bHasCpuSamplingTimelines значение true
148     Если (bHasCpuSamplingTimelines)
150       Объявляет — TraceServices::FAnalysisSessionReadScope SessionReadScope(*Session.Get());
151       Вызывает ResultTable.Reset(TimingProfilerProvider->CreateAggregation(Params))
155 Если (!bHasCpuSamplingTimelines)
157   Объявляет — TraceServices::FAnalysisSessionReadScope SessionReadScope(*Session.Get());
158   Вызывает ResultTable.Reset(TimingProfilerProvider->CreateAggregation(Params))
```

<a id="sym-979283"></a>

## UE::Insights::TimingProfiler::FTimerAggregationWorker::DoWork::__anonf8a4c3000102

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/TimerAggregator.cpp, строка 123 · function

```
UE::Insights::TimingProfiler::FTimerAggregationWorker::DoWork::__anonf8a4c3000102(uint32 QueueId)
```

Лямбда AST · строки 123–123

```
123 Захват лямбды — [this]
123 Возвращает GpuQueues.Contains(QueueId)
```

<a id="sym-979284"></a>

## UE::Insights::TimingProfiler::FTimerAggregationWorker::DoWork::__anonf8a4c3000202

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/TimerAggregator.cpp, строка 127 · function

```
UE::Insights::TimingProfiler::FTimerAggregationWorker::DoWork::__anonf8a4c3000202(uint32 ThreadId)
```

Лямбда AST · строки 127–127

```
127 Захват лямбды — [this]
127 Возвращает CpuThreads.Contains(ThreadId)
```

<a id="sym-979285"></a>

## UE::Insights::TimingProfiler::FTimerAggregator::CreateWorker

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/TimerAggregator.cpp, строка 166 · function

```
IStatsAggregationWorker * UE::Insights::TimingProfiler::FTimerAggregator::CreateWorker(TSharedPtr<const TraceServices::IAnalysisSession> InSession)
```

AST · строки 166–194

```
168 Объявляет — FTimerAggregationParams Params;
170 Записывает в Params.StartTime значение GetIntervalStartTime()
171 Записывает в Params.EndTime значение GetIntervalEndTime()
172 Записывает в Params.AggregationMode значение GetAggregationMode()
174 Объявляет — TSharedPtr<STimingProfilerWindow> Wnd = FTimingProfilerManager::Get()->GetProfilerWindow();
175 Если (Wnd.IsValid())
177   Объявляет — TSharedPtr<STimingView> TimingView = Wnd->GetTimingView();
178   Если (TimingView.IsValid())
180     Объявляет — TSharedPtr<FThreadTimingSharedState> ThreadTimingSharedState = TimingView->GetThreadTimingSharedState();
181     Если (ThreadTimingSharedState.IsValid())
183       Вызывает ThreadTimingSharedState->GetVisibleGpuQueues(Params.GpuQueues)
184       Записывает в Params.bIncludeOldGpu1 значение ThreadTimingSharedState->IsOldGpu1TrackVisible()
185       Записывает в Params.bIncludeOldGpu2 значение ThreadTimingSharedState->IsOldGpu2TrackVisible()
186       Записывает в Params.bIncludeVerseSampling значение ThreadTimingSharedState->IsVerseSamplingTrackVisible()
187       Вызывает ThreadTimingSharedState->GetVisibleCpuThreads(Params.CpuThreads)
188       Вызывает ThreadTimingSharedState->GetVisibleCpuSamplingThreads(Params.CpuSamplingThreads)
193 Возвращает new FTimerAggregationWorker(InSession, Params)
```

<a id="sym-979286"></a>

## UE::Insights::TimingProfiler::FTimerAggregator::GetResultTable

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/TimerAggregator.cpp, строка 198 · function

```
TraceServices::ITable<TraceServices::FTimingProfilerAggregatedStats> * UE::Insights::TimingProfiler::FTimerAggregator::GetResultTable() const
```

AST · строки 198–207

```
201 Вызывает check(IsFinished())
203 Объявляет — FTimerAggregationWorker* Worker = (FTimerAggregationWorker*)GetWorker();
204 Вызывает check(Worker != nullptr)
206 Возвращает Worker->GetResultTable()
```

<a id="sym-979287"></a>

## UE::Insights::TimingProfiler::FTimerAggregator::ResetResults

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/TimerAggregator.cpp, строка 211 · function

```
void UE::Insights::TimingProfiler::FTimerAggregator::ResetResults()
```

AST · строки 211–220

```
214 Вызывает check(IsFinished())
216 Объявляет — FTimerAggregationWorker* Worker = (FTimerAggregationWorker*)GetWorker();
217 Вызывает check(Worker != nullptr)
219 Вызывает Worker->ResetResults()
```

<a id="sym-979288"></a>

## UE::Insights::TimingProfiler::FTimerAggregator::FTimerAggregator

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/TimerAggregator.h, строка 35 · function

```
UE::Insights::TimingProfiler::FTimerAggregator::FTimerAggregator()
```

AST · строки 35–35

```
35 Инициализирует — : FStatsAggregator(TEXT("Timers"))
35 Пустое тело функции.
```

<a id="sym-979289"></a>

## UE::Insights::TimingProfiler::FTimerAggregator::~FTimerAggregator

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/TimerAggregator.h, строка 36 · prototype

```
UE::Insights::TimingProfiler::FTimerAggregator::~FTimerAggregator()
```

Явное объявление · строки 36–36

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-979290"></a>

## UE::Insights::TimingProfiler::FTimerAggregator::GetResultTable

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/TimerAggregator.h, строка 38 · prototype

```
TraceServices::ITable<TraceServices::FTimingProfilerAggregatedStats> * UE::Insights::TimingProfiler::FTimerAggregator::GetResultTable() const
```

[Разбор связанной реализации](symbols-0980.md#sym-979286)

<a id="sym-979291"></a>

## UE::Insights::TimingProfiler::FTimerAggregator::ResetResults

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/TimerAggregator.h, строка 39 · prototype

```
void UE::Insights::TimingProfiler::FTimerAggregator::ResetResults()
```

[Разбор связанной реализации](symbols-0980.md#sym-979287)

<a id="sym-979292"></a>

## UE::Insights::TimingProfiler::FTimerAggregator::GetAggregationMode

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/TimerAggregator.h, строка 41 · function

```
ETimerAggregationMode UE::Insights::TimingProfiler::FTimerAggregator::GetAggregationMode() const
```

AST · строки 41–41

```
41 Возвращает AggregationMode
```

<a id="sym-979293"></a>

## UE::Insights::TimingProfiler::FTimerAggregator::SetAggregationMode

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/TimerAggregator.h, строка 42 · function

```
void UE::Insights::TimingProfiler::FTimerAggregator::SetAggregationMode(ETimerAggregationMode InMode)
```

Выполняет присваивание AggregationMode из InMode. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 42–42

```
42 Записывает в AggregationMode значение InMode
```

<a id="sym-979294"></a>

## UE::Insights::TimingProfiler::FTimerAggregator::CreateWorker

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/TimerAggregator.h, строка 45 · prototype

```
IStatsAggregationWorker * UE::Insights::TimingProfiler::FTimerAggregator::CreateWorker(TSharedPtr<const TraceServices::IAnalysisSession> InSession)
```

[Разбор связанной реализации](symbols-0980.md#sym-979285)

<a id="sym-979295"></a>

## UE::Insights::TimingProfiler::FTimerButterflyAggregationWorker::FTimerButterflyAggregationWorker

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/TimerButterflyAggregator.cpp, строка 43 · function

```
UE::Insights::TimingProfiler::FTimerButterflyAggregationWorker::FTimerButterflyAggregationWorker(TSharedPtr<const TraceServices::IAnalysisSession> InSession,const FTimerButterflyAggregationParams & InParams)
```

AST · строки 43–55

```
44 Инициализирует — : Session(InSession) , StartTime(InParams.StartTime) , EndTime(InParams.EndTime) , GpuQueues(InParams.GpuQueues) , bIncludeOldGpu1(InParams.bIncludeOldGpu1) , bIncludeOldGpu2(InParams.bIncludeOldGpu2) , bIncludeVerseSampling(InParams.bIncludeVerseSampling) , CpuThreads(InParams.CpuThreads) , CpuSamplingThreads(InParams.CpuSamplingThreads) , ResultButterfly()
54 Пустое тело функции.
```

<a id="sym-979296"></a>

## UE::Insights::TimingProfiler::FTimerButterflyAggregationWorker::~FTimerButterflyAggregationWorker

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/TimerButterflyAggregator.cpp, строка 57 · function

```
UE::Insights::TimingProfiler::FTimerButterflyAggregationWorker::~FTimerButterflyAggregationWorker()
```

AST · строки 57–57

```
57 Пустое тело функции.
```

<a id="sym-979297"></a>

## UE::Insights::TimingProfiler::FTimerButterflyAggregationWorker::DoWork

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/TimerButterflyAggregator.cpp, строка 59 · prototype

```
void UE::Insights::TimingProfiler::FTimerButterflyAggregationWorker::DoWork(TSharedPtr<TraceServices::FCancellationToken> CancellationToken)
```

[Разбор связанной реализации](symbols-0980.md#sym-979300)

<a id="sym-979298"></a>

## UE::Insights::TimingProfiler::FTimerButterflyAggregationWorker::GetResultButterfly

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/TimerButterflyAggregator.cpp, строка 61 · function

```
TraceServices::ITimingProfilerButterfly * UE::Insights::TimingProfiler::FTimerButterflyAggregationWorker::GetResultButterfly() const
```

Возвращает результат ResultButterfly.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 61–61

```
61 Возвращает ResultButterfly.Get()
```

<a id="sym-979299"></a>

## UE::Insights::TimingProfiler::FTimerButterflyAggregationWorker::ResetResults

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/TimerButterflyAggregator.cpp, строка 62 · function

```
void UE::Insights::TimingProfiler::FTimerButterflyAggregationWorker::ResetResults()
```

Передаёт управление ResultButterfly.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 62–62

```
62 Вызывает ResultButterfly.Reset()
```

<a id="sym-979300"></a>

## UE::Insights::TimingProfiler::FTimerButterflyAggregationWorker::DoWork

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/TimerButterflyAggregator.cpp, строка 79 · function

```
void UE::Insights::TimingProfiler::FTimerButterflyAggregationWorker::DoWork(TSharedPtr<TraceServices::FCancellationToken> CancellationToken)
```

AST · строки 79–149

```
81 Если (!Session.IsValid())
83   Завершает вызов без значения
86 Объявляет — const TraceServices::ITimingProfilerProvider* TimingProfilerProvider = TraceServices::ReadTimingProfilerProvider(*Session.Get());
87 Если (!TimingProfilerProvider)
89   Завершает вызов без значения
92 Объявляет — double SessionDuration = 0.0;
94 Объявляет — TraceServices::FAnalysisSessionReadScope SessionReadScope(*Session.Get());
95 Записывает в SessionDuration значение Session->GetDurationSeconds()
97 Объявляет — const double AdjustedEndTime = FMath::Min(SessionDuration, EndTime);
98 Если (StartTime <= AdjustedEndTime)
100   Объявляет — TraceServices::FCreateButterflyParams Params;
101   Записывает в Params.IntervalStart значение StartTime
102   Записывает в Params.IntervalEnd значение AdjustedEndTime
103   Записывает в Params.GpuQueueFilter значение [this](uint32 QueueId) { return GpuQueues.Contains(QueueId); }
104   Записывает в Params.bIncludeOldGpu1 значение bIncludeOldGpu1
105   Записывает в Params.bIncludeOldGpu2 значение bIncludeOldGpu2
106   Записывает в Params.bIncludeVerseSampling значение bIncludeVerseSampling
107   Записывает в Params.CpuThreadFilter значение [this](uint32 ThreadId) { return CpuThreads.Contains(ThreadId); }
109   Объявляет — bool bHasCpuSamplingTimelines = false;
110   Если (CpuSamplingThreads.Num() > 0)
112     Объявляет — const TraceServices::IStackSamplesProvider* StackSamplesProvider = TraceServices::ReadStackSamplesProvider(*Session.Get());
113     Если (StackSamplesProvider)
115       Объявляет — TraceServices::FProviderReadScopeLock _(*StackSamplesProvider);
116       Перебор — for (uint32 SystemThreadId : CpuSamplingThreads)
118         Объявляет — const TraceServices::FStackSampleTimeline* Timeline = StackSamplesProvider->GetTimeline(SystemThreadId);
119         Если (Timeline)
121           Вызывает Params.CustomTimelines.Add(Timeline)
122           Записывает в bHasCpuSamplingTimelines значение true
126       Если (bHasCpuSamplingTimelines)
128         Объявляет — TraceServices::FAnalysisSessionReadScope SessionReadScope(*Session.Get());
129         Вызывает ResultButterfly.Reset(TimingProfilerProvider->CreateButterfly(Params))
133   Если (!bHasCpuSamplingTimelines)
135     Объявляет — TraceServices::FAnalysisSessionReadScope SessionReadScope(*Session.Get());
136     Вызывает ResultButterfly.Reset(TimingProfilerProvider->CreateButterfly(Params))
139 Иначе
142   Объявляет — TraceServices::FCreateButterflyParams Params;
143   Записывает в Params.IntervalStart значение 0.0
144   Записывает в Params.IntervalEnd значение -1.0
146   Объявляет — TraceServices::FAnalysisSessionReadScope SessionReadScope(*Session.Get());
147   Вызывает ResultButterfly.Reset(TimingProfilerProvider->CreateButterfly(Params))
```

<a id="sym-979301"></a>

## UE::Insights::TimingProfiler::FTimerButterflyAggregationWorker::DoWork::__anon200cbe210102

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/TimerButterflyAggregator.cpp, строка 103 · function

```
UE::Insights::TimingProfiler::FTimerButterflyAggregationWorker::DoWork::__anon200cbe210102(uint32 QueueId)
```

Лямбда AST · строки 103–103

```
103 Захват лямбды — [this]
103 Возвращает GpuQueues.Contains(QueueId)
```

<a id="sym-979302"></a>

## UE::Insights::TimingProfiler::FTimerButterflyAggregationWorker::DoWork::__anon200cbe210202

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/TimerButterflyAggregator.cpp, строка 107 · function

```
UE::Insights::TimingProfiler::FTimerButterflyAggregationWorker::DoWork::__anon200cbe210202(uint32 ThreadId)
```

Лямбда AST · строки 107–107

```
107 Захват лямбды — [this]
107 Возвращает CpuThreads.Contains(ThreadId)
```

<a id="sym-979303"></a>

## UE::Insights::TimingProfiler::FTimerButterflyAggregator::CreateWorker

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/TimerButterflyAggregator.cpp, строка 155 · function

```
IStatsAggregationWorker * UE::Insights::TimingProfiler::FTimerButterflyAggregator::CreateWorker(TSharedPtr<const TraceServices::IAnalysisSession> InSession)
```

AST · строки 155–182

```
157 Объявляет — FTimerButterflyAggregationParams Params;
159 Записывает в Params.StartTime значение GetIntervalStartTime()
160 Записывает в Params.EndTime значение GetIntervalEndTime()
162 Объявляет — TSharedPtr<STimingProfilerWindow> Wnd = FTimingProfilerManager::Get()->GetProfilerWindow();
163 Если (Wnd.IsValid())
165   Объявляет — TSharedPtr<STimingView> TimingView = Wnd->GetTimingView();
166   Если (TimingView.IsValid())
168     Объявляет — TSharedPtr<FThreadTimingSharedState> ThreadTimingSharedState = TimingView->GetThreadTimingSharedState();
169     Если (ThreadTimingSharedState.IsValid())
171       Вызывает ThreadTimingSharedState->GetVisibleGpuQueues(Params.GpuQueues)
172       Записывает в Params.bIncludeOldGpu1 значение ThreadTimingSharedState->IsOldGpu1TrackVisible()
173       Записывает в Params.bIncludeOldGpu2 значение ThreadTimingSharedState->IsOldGpu2TrackVisible()
174       Записывает в Params.bIncludeVerseSampling значение ThreadTimingSharedState->IsVerseSamplingTrackVisible()
175       Вызывает ThreadTimingSharedState->GetVisibleCpuThreads(Params.CpuThreads)
176       Вызывает ThreadTimingSharedState->GetVisibleCpuSamplingThreads(Params.CpuSamplingThreads)
181 Возвращает new FTimerButterflyAggregationWorker(InSession, Params)
```

<a id="sym-979304"></a>

## UE::Insights::TimingProfiler::FTimerButterflyAggregator::GetResultButterfly

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/TimerButterflyAggregator.cpp, строка 186 · function

```
TraceServices::ITimingProfilerButterfly * UE::Insights::TimingProfiler::FTimerButterflyAggregator::GetResultButterfly() const
```

AST · строки 186–195

```
189 Вызывает check(IsFinished())
191 Объявляет — FTimerButterflyAggregationWorker* Worker = (FTimerButterflyAggregationWorker*)GetWorker();
192 Вызывает check(Worker != nullptr)
194 Возвращает Worker->GetResultButterfly()
```

<a id="sym-979305"></a>

## UE::Insights::TimingProfiler::FTimerButterflyAggregator::ResetResults

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/TimerButterflyAggregator.cpp, строка 199 · function

```
void UE::Insights::TimingProfiler::FTimerButterflyAggregator::ResetResults()
```

AST · строки 199–208

```
202 Вызывает check(IsFinished())
204 Объявляет — FTimerButterflyAggregationWorker* Worker = (FTimerButterflyAggregationWorker*)GetWorker();
205 Вызывает check(Worker != nullptr)
207 Вызывает Worker->ResetResults()
```

<a id="sym-979306"></a>

## UE::Insights::TimingProfiler::FTimerButterflyAggregator::FTimerButterflyAggregator

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/TimerButterflyAggregator.h, строка 25 · function

```
UE::Insights::TimingProfiler::FTimerButterflyAggregator::FTimerButterflyAggregator()
```

AST · строки 25–25

```
25 Инициализирует — : FStatsAggregator(TEXT("Butterfly"))
25 Пустое тело функции.
```

<a id="sym-979307"></a>

## UE::Insights::TimingProfiler::FTimerButterflyAggregator::~FTimerButterflyAggregator

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/TimerButterflyAggregator.h, строка 26 · prototype

```
UE::Insights::TimingProfiler::FTimerButterflyAggregator::~FTimerButterflyAggregator()
```

Явное объявление · строки 26–26

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-979308"></a>

## UE::Insights::TimingProfiler::FTimerButterflyAggregator::GetResultButterfly

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/TimerButterflyAggregator.h, строка 28 · prototype

```
TraceServices::ITimingProfilerButterfly * UE::Insights::TimingProfiler::FTimerButterflyAggregator::GetResultButterfly() const
```

[Разбор связанной реализации](symbols-0980.md#sym-979304)

<a id="sym-979309"></a>

## UE::Insights::TimingProfiler::FTimerButterflyAggregator::ResetResults

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/TimerButterflyAggregator.h, строка 29 · prototype

```
void UE::Insights::TimingProfiler::FTimerButterflyAggregator::ResetResults()
```

[Разбор связанной реализации](symbols-0980.md#sym-979305)

<a id="sym-979310"></a>

## UE::Insights::TimingProfiler::FTimerButterflyAggregator::CreateWorker

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/TimerButterflyAggregator.h, строка 32 · prototype

```
IStatsAggregationWorker * UE::Insights::TimingProfiler::FTimerButterflyAggregator::CreateWorker(TSharedPtr<const TraceServices::IAnalysisSession> InSession)
```

[Разбор связанной реализации](symbols-0980.md#sym-979303)

<a id="sym-979311"></a>

## UE::Insights::TimingProfiler::INSIGHTS_IMPLEMENT_RTTI

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/TimerFilters.cpp, строка 23 · function

```
FTimerNameFilterState UE::Insights::TimingProfiler::INSIGHTS_IMPLEMENT_RTTI(FTimerNameFilter)
```

Границы Ctags · строки 23–74

```
31 Если (FilterValue.IsEmpty() || !SelectedOperator.IsValid())
33   Завершает вызов без значения
36 Вызывает TimerIds.Empty()
38 Объявляет — TSharedPtr<const TraceServices::IAnalysisSession> Session = FInsightsManager::Get()->GetSession();
39 Если (!Session.IsValid())
41   Завершает вызов без значения
44 Объявляет — const TraceServices::ITimingProfilerProvider* TimingProfilerProvider = TraceServices::ReadTimingProfilerProvider(*Session.Get());
45 Если (TimingProfilerProvider)
47   Объявляет — TraceServices::FAnalysisSessionReadScope SessionReadScope(*Session.Get());
49   Объявляет — const TraceServices::ITimingProfilerTimerReader& TimerReader = TimingProfilerProvider->GetTimerReader();
51   Объявляет — uint32 TimerCount = TimerReader.GetTimerCount();
52   Цикл — for (uint32 TimerIndex = 0; TimerIndex < TimerCount; ++TimerIndex)
54     Объявляет — const TraceServices::FTimingProfilerTimer* Timer = TimerReader.GetTimer(TimerIndex);
55     Если (Timer && Timer->Name)
57       Если (SelectedOperator->GetKey() == EFilterOperator::Eq)
59         Если (FCString::Stricmp(Timer->Name, *FilterValue) == 0)
61           Вызывает TimerIds.Add(Timer->Id)
64       Иначе
64         Если (SelectedOperator->GetKey() == EFilterOperator::Contains)
66           Если (FCString::Stristr(Timer->Name, *FilterValue))
68             Вызывает TimerIds.Add(Timer->Id)
```

<a id="sym-979312"></a>

## UE::Insights::TimingProfiler::FTimerNameFilterState::ApplyFilter

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/TimerFilters.cpp, строка 78 · function

```
bool UE::Insights::TimingProfiler::FTimerNameFilterState::ApplyFilter(const FBaseFilterContext & Context) const
```

AST · строки 78–87

```
80 Если (!Context.HasData(Filter->GetKey()))
82   Возвращает Context.GetDefaultReturnValue()
85 Объявляет — uint32 TimerId = static_cast<uint32>(Context.GetDataAsInt64(Filter->GetKey()));
86 Возвращает TimerIds.Contains(TimerId)
```

<a id="sym-979313"></a>

## UE::Insights::TimingProfiler::FTimerNameFilterState::Equals

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/TimerFilters.cpp, строка 91 · function

```
bool UE::Insights::TimingProfiler::FTimerNameFilterState::Equals(const FFilterState & Other) const
```

AST · строки 91–100

```
93 Если (this->GetTypeName() != Other.GetTypeName())
95   Возвращает false
98 Объявляет — const FTimerNameFilterState& OtherTimerNameFilter = StaticCast<const FTimerNameFilterState&>(Other);
99 Возвращает FilterValue == OtherTimerNameFilter.FilterValue
```

<a id="sym-979314"></a>

## UE::Insights::TimingProfiler::FTimerNameFilterState::DeepCopy

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/TimerFilters.cpp, строка 104 · function

```
TSharedRef<FFilterState> UE::Insights::TimingProfiler::FTimerNameFilterState::DeepCopy() const
```

AST · строки 104–108

```
106 Объявляет — TSharedRef<FTimerNameFilterState> Copy = MakeShared<FTimerNameFilterState>(*this);
107 Возвращает Copy
```

<a id="sym-979315"></a>

## UE::Insights::TimingProfiler::FTimerNameFilter::FTimerNameFilter

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/TimerFilters.cpp, строка 114 · function

```
UE::Insights::TimingProfiler::FTimerNameFilter::FTimerNameFilter()
```

AST · строки 114–133

```
115 Инициализирует — : FFilterWithSuggestions( static_cast<int32>(EFilterField::TimerName), LOCTEXT("TimerName", "Timer Name"), LOCTEXT("TimerName", "Timer Name"), EFilterDataType::Custom, nullptr, nullptr)
123 Записывает в SupportedOperators значение MakeShared<TArray<TSharedPtr<IFilterOperator>>>()
124 Вызывает SupportedOperators->Add(StaticCastSharedRef<IFilterOperator>(MakeShared<FFilterOperator<int64>>( EFilterOperator::Eq, TEXT("IS"), [](int64 lhs, int64 rhs) { return lhs == rhs; })))
126 Вызывает SupportedOperators->Add(StaticCastSharedRef<IFilterOperator>(MakeShared<FFilterOperator<int64>>( EFilterOperator::Contains, TEXT("CONTAINS"), [](int64 lhs, int64 rhs) { return lhs == rhs; })))
129 Вызывает SetCallback([this](const FString& Text, TArray<FString>& OutSuggestions) { this->PopulateTimerNameSuggestionList(Text, OutSuggestions); })
```

<a id="sym-979316"></a>

## UE::Insights::TimingProfiler::FTimerNameFilter::FTimerNameFilter::__anon21c295d60102

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/TimerFilters.cpp, строка 125 · function

```
UE::Insights::TimingProfiler::FTimerNameFilter::FTimerNameFilter::__anon21c295d60102(int64 lhs, int64 rhs)
```

Лямбда AST · строки 125–125

```
125 Захват лямбды — []
125 Возвращает lhs == rhs
```

<a id="sym-979317"></a>

## UE::Insights::TimingProfiler::FTimerNameFilter::FTimerNameFilter::__anon21c295d60202

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/TimerFilters.cpp, строка 127 · function

```
UE::Insights::TimingProfiler::FTimerNameFilter::FTimerNameFilter::__anon21c295d60202(int64 lhs, int64 rhs)
```

Лямбда AST · строки 127–127

```
127 Захват лямбды — []
127 Возвращает lhs == rhs
```

<a id="sym-979318"></a>

## UE::Insights::TimingProfiler::FTimerNameFilter::FTimerNameFilter::__anon21c295d60302

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/TimerFilters.cpp, строка 130 · function

```
UE::Insights::TimingProfiler::FTimerNameFilter::FTimerNameFilter::__anon21c295d60302(const FString& Text, TArray<FString>& OutSuggestions)
```

Лямбда AST · строки 130–132

```
129 Захват лямбды — [this]
131 Вызывает this->PopulateTimerNameSuggestionList(Text, OutSuggestions)
```

<a id="sym-979319"></a>

## UE::Insights::TimingProfiler::FTimerNameFilter::PopulateTimerNameSuggestionList

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/TimerFilters.cpp, строка 137 · function

```
void UE::Insights::TimingProfiler::FTimerNameFilter::PopulateTimerNameSuggestionList(const FString & Text,TArray<FString> & OutSuggestions)
```

AST · строки 137–171

```
139 Объявляет — TSharedPtr<const TraceServices::IAnalysisSession> Session = FInsightsManager::Get()->GetSession();
140 Если (!Session.IsValid())
142   Завершает вызов без значения
145 Объявляет — const TraceServices::ITimingProfilerProvider* TimingProfilerProvider = TraceServices::ReadTimingProfilerProvider(*Session.Get());
146 Если (TimingProfilerProvider)
148   Объявляет — TraceServices::FAnalysisSessionReadScope SessionReadScope(*Session.Get());
150   Объявляет — const TraceServices::ITimingProfilerTimerReader& TimerReader = TimingProfilerProvider->GetTimerReader();
152   Объявляет — uint32 TimerCount = TimerReader.GetTimerCount();
153   Цикл — for (uint32 TimerIndex = 0; TimerIndex < TimerCount; ++TimerIndex)
155     Объявляет — const TraceServices::FTimingProfilerTimer* Timer = TimerReader.GetTimer(TimerIndex);
156     Если (Timer && Timer->Name)
158       Если (Text.IsEmpty())
160         Вызывает OutSuggestions.Add(Timer->Name)
161         Переходит к следующей итерации — continue;
163       Объявляет — const TCHAR* FoundString = FCString::Stristr(Timer->Name, *Text);
164       Если (FoundString)
166         Вызывает OutSuggestions.Add(Timer->Name)
```

<a id="sym-979320"></a>

## UE::Insights::TimingProfiler::INSIGHTS_IMPLEMENT_RTTI

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/TimerFilters.cpp, строка 177 · function

```
UE::Insights::TimingProfiler::INSIGHTS_IMPLEMENT_RTTI(FMetadataFilterState)
```

Границы Ctags · строки 177–191

```
182 Вызывает AvailableDataTypes.Add(MakeShared<FMetadataFilterDataTypeEntry>(EMetadataFilterDataType::Int, LOCTEXT("IntDataType", "Int")))
183 Вызывает AvailableDataTypes.Add(MakeShared<FMetadataFilterDataTypeEntry>(EMetadataFilterDataType::Double, LOCTEXT("DoubleDataType", "Double")))
184 Вызывает AvailableDataTypes.Add(MakeShared<FMetadataFilterDataTypeEntry>(EMetadataFilterDataType::Bool, LOCTEXT("BoolDataType", "Bool")))
185 Вызывает AvailableDataTypes.Add(MakeShared<FMetadataFilterDataTypeEntry>(EMetadataFilterDataType::String, LOCTEXT("StringDataType", "String")))
187 Записывает в SelectedDataType значение AvailableDataTypes[0]
188 Вызывает DataType_OnSelectionChanged(SelectedDataType, ESelectInfo::Type::Direct)
190 Вызывает BoolOperators.Add((MakeShared<FFilterOperator<bool>>(EFilterOperator::Eq, TEXT("IS"), [](bool lhs, bool rhs) { return lhs == rhs; })))
```

<a id="sym-979321"></a>

## UE::Insights::TimingProfiler::INSIGHTS_IMPLEMENT_RTTI::__anon21c295d60402

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/TimerFilters.cpp, строка 190 · function

```
UE::Insights::TimingProfiler::INSIGHTS_IMPLEMENT_RTTI::__anon21c295d60402(bool lhs, bool rhs)
```

Лямбда AST · строки 190–190

```
190 Захват лямбды — []
190 Возвращает lhs == rhs
```

<a id="sym-979322"></a>

## UE::Insights::TimingProfiler::FMetadataFilterState::AddCustomUI

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/TimerFilters.cpp, строка 195 · function

```
void UE::Insights::TimingProfiler::FMetadataFilterState::AddCustomUI(TSharedRef<SHorizontalBox> Box)
```

AST · строки 195–258

```
197 Операция — Box->AddSlot() .AutoWidth() .VAlign(VAlign_Center) .HAlign(HAlign_Left) .Padding(FMargin(4.0f, 0.0f, 4.0f, 0.0f)) [ SNew(SEditableTextBox) .MinDesiredWidth(50.0f) .OnTextCommitted(this, &FMetadataFilterState::OnKeyTextBoxValueCommitted) .Text(this, &FMetadataFilterState::GetKeyTextBoxValue) .ToolTipText(LOCTEXT("MetadataKeyTooltipText", "The key value for the metadata.")) .HintText(LOCTEXT("MetadataKeyHint", "The metadata field name")) ]
211 Операция — Box->AddSlot() .HAlign(HAlign_Left) .VAlign(VAlign_Center) .AutoWidth() .Padding(FMargin(0.0f, 2.0f)) [ SNew(SComboBox<TSharedPtr<FMetadataFilterDataTypeEntry>>) .OptionsSource(&AvailableDataTypes) .OnSelectionChanged(this, &FMetadataFilterState::DataType_OnSelectionChanged) .OnGenerateWidget(this, &FMetadataFilterState::DataType_OnGenerateWidget) [ SNew(STextBlock) .Text(this, &FMetadataFilterState::DataType_GetSelectionText) ] ]
227 Операция — Box->AddSlot() .HAlign(HAlign_Left) .VAlign(VAlign_Center) .FillWidth(1.0) .Padding(FMargin(4.0f, 0.0f, 0.0f, 0.0f)) .AutoWidth() [ SAssignNew(OperatorComboBox, SComboBox<TSharedPtr<IFilterOperator>>) .OptionsSource(&AvailableOperators) .OnSelectionChanged(this, &FMetadataFilterState::AvailableOperators_OnSelectionChanged) .OnGenerateWidget(this, &FMetadataFilterState::AvailableOperators_OnGenerateWidget) [ SNew(STextBlock) .Text(this, &FMetadataFilterState::AvailableOperators_GetSelectionText) ] ]
244 Операция — Box->AddSlot() .AutoWidth() .VAlign(VAlign_Center) .HAlign(HAlign_Left) .FillWidth(1.0) .Padding(FMargin(4.0f, 0.0f, 4.0f, 0.0f)) [ SNew(SEditableTextBox) .MinDesiredWidth(200.0f) .OnTextCommitted(this, &FMetadataFilterState::OnTermTextBoxValueCommitted) .Text(this, &FMetadataFilterState::GetTermTextBoxValue) .ToolTipText(LOCTEXT("MetadataValueTooltipText", "The value of the metadata field.")) .HintText(LOCTEXT("MetadataValueHint", "The value for the metadata field.")) ]
```

<a id="sym-979323"></a>

## UE::Insights::TimingProfiler::FMetadataFilterState::Update

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/TimerFilters.cpp, строка 262 · function

```
void UE::Insights::TimingProfiler::FMetadataFilterState::Update()
```

AST · строки 262–297

```
264 Записывает в bKeyAllowsAll значение false
265 Записывает в bTermAllowsAll значение false
267 Если (Key.Equals(TEXT("*")))
269   Записывает в bKeyAllowsAll значение true
271 Если (Term.Equals(TEXT("*")))
273   Записывает в bTermAllowsAll значение true
276 Записывает в ConvertedData значение ConvertedDataVariant()
278 Вызывает ensure(SelectedDataType.IsValid())
279 Выбор ветви — switch (SelectedDataType->Type)
281   Ветка EMetadataFilterDataType::Bool
283     Вызывает ConvertedData.Set<bool>(FCString::ToBool(*Term))
284     Выходит из ближайшего цикла или switch — break;
286   Ветка EMetadataFilterDataType::Int
288     Вызывает ConvertedData.Set<int64>(FCString::Atoi64(*Term))
289     Выходит из ближайшего цикла или switch — break;
291   Ветка EMetadataFilterDataType::Double
293     Вызывает ConvertedData.Set<double>(FCString::Atod(*Term))
294     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-979324"></a>

## UE::Insights::TimingProfiler::FMetadataFilterState::ApplyFilter

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/TimerFilters.cpp, строка 301 · function

```
bool UE::Insights::TimingProfiler::FMetadataFilterState::ApplyFilter(const FBaseFilterContext & Context) const
```

AST · строки 301–351

```
303 Если (!Context.HasData(Filter->GetKey()))
305   Возвращает Context.GetDefaultReturnValue()
308 Объявляет — uint32 TimerIndex = static_cast<uint32>(Context.GetDataAsInt64(Filter->GetKey()));
309 Если (static_cast<int32>(TimerIndex) >= 0)
311   Возвращает false
313 Иначе
313   Если (ShouldShowAllMetadataEvents())
315     Возвращает true
318 Объявляет — TSharedPtr<const TraceServices::IAnalysisSession> Session = FInsightsManager::Get()->GetSession();
319 Если (!Session.IsValid())
321   Возвращает false
324 Объявляет — const TraceServices::ITimingProfilerProvider* TimingProfilerProvider = TraceServices::ReadTimingProfilerProvider(*Session.Get());
325 Если (TimingProfilerProvider == nullptr)
327   Возвращает false
330 Объявляет — TraceServices::FAnalysisSessionReadScope SessionReadScope(*Session.Get());
331 Объявляет — const TraceServices::ITimingProfilerTimerReader& TimerReader = TimingProfilerProvider->GetTimerReader();
333 Объявляет — const TraceServices::FTimingProfilerTimer* Timer = TimerReader.GetTimer(TimerIndex);
334 Объявляет — TArrayView<const uint8> Metadata = TimerReader.GetMetadata(TimerIndex);
335 Если (Timer->HasValidMetadataSpecId())
337   Объявляет — const TraceServices::FMetadataSpec* MetadataSpec = nullptr;
338   Записывает в MetadataSpec значение TimingProfilerProvider->GetMetadataSpec(Timer->MetadataSpecId)
339   Если (MetadataSpec)
341     Возвращает ApplyFilterToMetadata(MetadataSpec, Metadata)
345 Если (Metadata.Num() > 0)
347   Возвращает ApplyFilterToMetadata(nullptr, Metadata)
350 Возвращает false
```

<a id="sym-979325"></a>

## UE::Insights::TimingProfiler::FMetadataFilterState::ApplyFilterToMetadata

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/TimerFilters.cpp, строка 355 · function

```
bool UE::Insights::TimingProfiler::FMetadataFilterState::ApplyFilterToMetadata(const TraceServices::FMetadataSpec * MetadataSpec,TArrayView<const uint8> & Metadata) const
```

AST · строки 355–582

```
357 Объявляет — FMemoryReaderView MemoryReader(Metadata);
358 Объявляет — FCborReader CborReader(&MemoryReader, ECborEndianness::StandardCompliant);
359 Объявляет — FCborContext Context;
361 Вызывает ensure(SelectedDataType)
367 Объявляет — bool bIsMap = false;
368 Объявляет — bool bHasReadFirstValue = false;
369 Если (MetadataSpec == nullptr)
371   Если (!CborReader.ReadNext(Context))
373     Возвращает false
376   Если (Context.MajorType() == ECborCode::Map)
378     Записывает в bIsMap значение true
380   Иначе
382     Записывает в bHasReadFirstValue значение true
386 Цикл — for (uint32 Index = 0; true; ++Index)
388   Объявляет — bool bKeyMatched = false;
389   Если (MetadataSpec)
391     Объявляет — TStringView<const TCHAR> CurrentKey;
392     Если (Index < static_cast<uint32>(MetadataSpec->FieldNames.Num()))
394       Записывает в CurrentKey значение MetadataSpec->FieldNames[Index]
397     Записывает в bKeyMatched значение CurrentKey.Equals(Key, ESearchCase::IgnoreCase)
399   Иначе
399     Если (bIsMap)
402       Если (!CborReader.ReadNext(Context) || !Context.IsString())
404         Выходит из ближайшего цикла или switch — break;
407       Объявляет — TStringView<const ANSICHAR> CurrentKey(Context.AsCString(), static_cast<int32>(Context.AsLength()));
408       Записывает в bKeyMatched значение CurrentKey.Equals(Key, ESearchCase::IgnoreCase)
410     Иначе
412       Записывает в bKeyMatched значение Key.IsEmpty()
415   Если (Index > 0 || !bHasReadFirstValue)
417     Если (!CborReader.ReadNext(Context))
419       Выходит из ближайшего цикла или switch — break;
423   Если (Context.MajorType() == ECborCode::Array)
425     Вызывает CborReader.SkipContainer(ECborCode::Array)
428   Если (!bKeyMatched && !bKeyAllowsAll)
430     Переходит к следующей итерации — continue;
433   Если (bTermAllowsAll)
435     Возвращает true
438   Выбор ветви — switch (Context.MajorType())
440     Ветка ECborCode::Int
441     Ветка ECborCode::Uint
443       Если (SelectedDataType->Type != EMetadataFilterDataType::Int)
445         Переходит к следующей итерации — continue;
447       Вызывает ensure(ConvertedData.IsType<int64>())
449       Объявляет — int64 MetadataValue = Context.AsInt();
450       Объявляет — int64 InputValue = ConvertedData.Get<int64>();
452       Операция — using FFilterOperatorInt64 = FFilterOperator<int64>;
453       Объявляет — FFilterOperatorInt64* Operator = (FFilterOperatorInt64*)SelectedOperator.Get();
454       Если (Operator->Apply(MetadataValue, InputValue))
456         Возвращает true
459       Переходит к следующей итерации — continue;
462     Ветка ECborCode::TextString
464       Если (SelectedDataType->Type != EMetadataFilterDataType::String)
466         Переходит к следующей итерации — continue;
469       Объявляет — FString Value = Context.AsString();
471       Операция — using FFilterOperatorString = FFilterOperator<FStringView>;
472       Объявляет — FFilterOperatorString* Operator = (FFilterOperatorString*)SelectedOperator.Get();
473       Если (Operator->Apply(Value, Term))
475         Возвращает true
478       Переходит к следующей итерации — continue;
481     Ветка ECborCode::ByteString
483       Если (SelectedDataType->Type != EMetadataFilterDataType::String)
485         Переходит к следующей итерации — continue;
488       Объявляет — FAnsiStringView Value(Context.AsCString(), static_cast<int32>(Context.AsLength()));
489       Объявляет — FString ValueStr(Value);
491       Операция — using FFilterOperatorString = FFilterOperator<FStringView>;
492       Объявляет — FFilterOperatorString* Operator = (FFilterOperatorString*)SelectedOperator.Get();
493       Если (Operator->Apply(ValueStr, Term))
495         Возвращает true
498       Переходит к следующей итерации — continue;
502   Если (Context.RawCode() == (ECborCode::Prim | ECborCode::Value_4Bytes))
504     Если (SelectedDataType->Type != EMetadataFilterDataType::Double)
506       Переходит к следующей итерации — continue;
508     Вызывает ensure(ConvertedData.IsType<double>())
510     Объявляет — double Value = static_cast<double>(Context.AsFloat());
511     Объявляет — double InputValue = ConvertedData.Get<double>();
513     Операция — using FFilterOperatorDouble = FFilterOperator<double>;
514     Объявляет — FFilterOperatorDouble* Operator = (FFilterOperatorDouble*)SelectedOperator.Get();
515     Если (Operator->Apply(Value, InputValue))
517       Возвращает true
520     Переходит к следующей итерации — continue;
523   Если (Context.RawCode() == (ECborCode::Prim | ECborCode::Value_8Bytes))
525     Если (SelectedDataType->Type != EMetadataFilterDataType::Double)
527       Переходит к следующей итерации — continue;
529     Вызывает ensure(ConvertedData.IsType<double>())
531     Объявляет — double Value = Context.AsDouble();
532     Объявляет — double InputValue = ConvertedData.Get<double>();
534     Операция — using FFilterOperatorDouble = FFilterOperator<double>;
535     Объявляет — FFilterOperatorDouble* Operator = (FFilterOperatorDouble*)SelectedOperator.Get();
536     Если (Operator->Apply(Value, InputValue))
538       Возвращает true
541     Переходит к следующей итерации — continue;
544   Если (Context.RawCode() == (ECborCode::Prim | ECborCode::False))
546     Если (SelectedDataType->Type != EMetadataFilterDataType::Bool)
548       Переходит к следующей итерации — continue;
550     Вызывает ensure(ConvertedData.IsType<bool>())
552     Операция — using FFilterOperatorBool = FFilterOperator<bool>;
553     Объявляет — FFilterOperatorBool* Operator = (FFilterOperatorBool*)SelectedOperator.Get();
554     Если (Operator->Apply(ConvertedData.Get<bool>(), false))
556       Возвращает true
559     Переходит к следующей итерации — continue;
562   Если (Context.RawCode() == (ECborCode::Prim | ECborCode::True))
564     Если (SelectedDataType->Type != EMetadataFilterDataType::Bool)
566       Переходит к следующей итерации — continue;
568     Вызывает ensure(ConvertedData.IsType<bool>())
570     Операция — using FFilterOperatorBool = FFilterOperator<bool>;
571     Объявляет — FFilterOperatorBool* Operator = (FFilterOperatorBool*)SelectedOperator.Get();
572     Если (Operator->Apply(ConvertedData.Get<bool>(), true))
574       Возвращает true
577     Переходит к следующей итерации — continue;
581 Возвращает false
```

<a id="sym-979326"></a>

## UE::Insights::TimingProfiler::FMetadataFilterState::GetKeyTextBoxValue

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/TimerFilters.cpp, строка 586 · function

```
FText UE::Insights::TimingProfiler::FMetadataFilterState::GetKeyTextBoxValue() const
```

Возвращает результат FText::FromString с аргументами Key. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 586–589

```
588 Возвращает FText::FromString(Key)
```

<a id="sym-979327"></a>

## UE::Insights::TimingProfiler::FMetadataFilterState::OnKeyTextBoxValueCommitted

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/TimerFilters.cpp, строка 593 · function

```
void UE::Insights::TimingProfiler::FMetadataFilterState::OnKeyTextBoxValueCommitted(const FText & InNewText,ETextCommit::Type InTextCommit)
```

AST · строки 593–596

```
595 Записывает в Key значение InNewText.ToString()
```

<a id="sym-979328"></a>

## UE::Insights::TimingProfiler::FMetadataFilterState::DataType_OnGenerateWidget

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/TimerFilters.cpp, строка 600 · function

```
TSharedRef<SWidget> UE::Insights::TimingProfiler::FMetadataFilterState::DataType_OnGenerateWidget(TSharedPtr<FMetadataFilterDataTypeEntry> InDataType)
```

AST · строки 600–612

```
602 Объявляет — TSharedRef<SHorizontalBox> Widget = SNew(SHorizontalBox);
603 Операция — Widget->AddSlot() .AutoWidth() [ SNew(STextBlock) .Text(InDataType->Name) .Margin(2.0f) ]
611 Возвращает Widget
```

<a id="sym-979329"></a>

## UE::Insights::TimingProfiler::FMetadataFilterState::DataType_OnSelectionChanged

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/TimerFilters.cpp, строка 616 · function

```
void UE::Insights::TimingProfiler::FMetadataFilterState::DataType_OnSelectionChanged(TSharedPtr<FMetadataFilterDataTypeEntry> InDataType,ESelectInfo::Type SelectInfo)
```

AST · строки 616–657

```
618 Записывает в SelectedDataType значение InDataType
620 Вызывает AvailableOperators.Empty()
621 Записывает в SelectedOperator значение nullptr
623 Выбор ветви — switch (SelectedDataType->Type)
625   Ветка EMetadataFilterDataType::Bool
627     Вызывает AvailableOperators.Insert(BoolOperators, 0)
628     Выходит из ближайшего цикла или switch — break;
630   Ветка EMetadataFilterDataType::Int
632     Вызывает AvailableOperators.Insert(*FFilterService::Get()->GetIntegerOperators(), 0)
633     Выходит из ближайшего цикла или switch — break;
635   Ветка EMetadataFilterDataType::Double
637     Вызывает AvailableOperators.Insert(*FFilterService::Get()->GetDoubleOperators(), 0)
638     Выходит из ближайшего цикла или switch — break;
640   Ветка EMetadataFilterDataType::String
642     Вызывает AvailableOperators.Insert(*FFilterService::Get()->GetStringOperators(), 0)
643     Выходит из ближайшего цикла или switch — break;
647 Если (AvailableOperators.Num() > 0)
649   Вызывает AvailableOperators_OnSelectionChanged(AvailableOperators[0], ESelectInfo::Type::Direct)
651   Если (OperatorComboBox.IsValid())
653     Вызывает OperatorComboBox->RefreshOptions()
654     Вызывает OperatorComboBox->SetSelectedItem(AvailableOperators[0])
```

<a id="sym-979330"></a>

## UE::Insights::TimingProfiler::FMetadataFilterState::DataType_GetSelectionText

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/TimerFilters.cpp, строка 661 · function

```
FText UE::Insights::TimingProfiler::FMetadataFilterState::DataType_GetSelectionText() const
```

AST · строки 661–664

```
663 Возвращает SelectedDataType->Name
```

<a id="sym-979331"></a>

## UE::Insights::TimingProfiler::FMetadataFilterState::AvailableOperators_OnGenerateWidget

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/TimerFilters.cpp, строка 668 · function

```
TSharedRef<SWidget> UE::Insights::TimingProfiler::FMetadataFilterState::AvailableOperators_OnGenerateWidget(TSharedPtr<IFilterOperator> InOperator)
```

AST · строки 668–680

```
670 Объявляет — TSharedRef<SHorizontalBox> Widget = SNew(SHorizontalBox);
671 Операция — Widget->AddSlot() .AutoWidth() [ SNew(STextBlock) .Text(FText::FromString(InOperator->GetName())) .Margin(2.0f) ]
679 Возвращает Widget
```

<a id="sym-979332"></a>

## UE::Insights::TimingProfiler::FMetadataFilterState::AvailableOperators_OnSelectionChanged

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/TimerFilters.cpp, строка 684 · function

```
void UE::Insights::TimingProfiler::FMetadataFilterState::AvailableOperators_OnSelectionChanged(TSharedPtr<IFilterOperator> InOperator,ESelectInfo::Type SelectInfo)
```

AST · строки 684–690

```
686 Если (InOperator)
688   Записывает в SelectedOperator значение InOperator
```

<a id="sym-979333"></a>

## UE::Insights::TimingProfiler::FMetadataFilterState::AvailableOperators_GetSelectionText

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/TimerFilters.cpp, строка 694 · function

```
FText UE::Insights::TimingProfiler::FMetadataFilterState::AvailableOperators_GetSelectionText() const
```

AST · строки 694–697

```
696 Возвращает FText::FromString(SelectedOperator.IsValid() ? SelectedOperator->GetName(): TEXT(""))
```

<a id="sym-979334"></a>

## UE::Insights::TimingProfiler::FMetadataFilterState::GetTermTextBoxValue

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/TimerFilters.cpp, строка 701 · function

```
FText UE::Insights::TimingProfiler::FMetadataFilterState::GetTermTextBoxValue() const
```

Возвращает результат FText::FromString с аргументами Term. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 701–704

```
703 Возвращает FText::FromString(Term)
```

<a id="sym-979335"></a>

## UE::Insights::TimingProfiler::FMetadataFilterState::OnTermTextBoxValueCommitted

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/TimerFilters.cpp, строка 708 · function

```
void UE::Insights::TimingProfiler::FMetadataFilterState::OnTermTextBoxValueCommitted(const FText & InNewText,ETextCommit::Type InTextCommit)
```

AST · строки 708–711

```
710 Записывает в Term значение InNewText.ToString()
```

<a id="sym-979336"></a>

## UE::Insights::TimingProfiler::FMetadataFilterState::Equals

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/TimerFilters.cpp, строка 715 · function

```
bool UE::Insights::TimingProfiler::FMetadataFilterState::Equals(const FFilterState & Other) const
```

AST · строки 715–731

```
717 Если (this->GetTypeName() != Other.GetTypeName())
719   Возвращает false
722 Объявляет — bool bIsEqual = true;
724 Объявляет — const FMetadataFilterState& OtherMetadataFilter = StaticCast<const FMetadataFilterState&>(Other);
726 Обновляет bIsEqual операцией &= с Key.Equals(OtherMetadataFilter.Key)
727 Обновляет bIsEqual операцией &= с Term.Equals(OtherMetadataFilter.Term)
728 Обновляет bIsEqual операцией &= с SelectedDataType == OtherMetadataFilter.SelectedDataType
730 Возвращает bIsEqual
```

<a id="sym-979337"></a>

## UE::Insights::TimingProfiler::FMetadataFilterState::DeepCopy

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/TimerFilters.cpp, строка 735 · function

```
TSharedRef<FFilterState> UE::Insights::TimingProfiler::FMetadataFilterState::DeepCopy() const
```

AST · строки 735–740

```
737 Объявляет — TSharedRef<FMetadataFilterState> Copy = MakeShared<FMetadataFilterState>(*this);
739 Возвращает Copy
```

<a id="sym-979338"></a>

## UE::Insights::TimingProfiler::INSIGHTS_IMPLEMENT_RTTI

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/TimerFilters.cpp, строка 746 · function

```
UE::Insights::TimingProfiler::INSIGHTS_IMPLEMENT_RTTI(FMetadataFilter)
```

Границы Ctags · строки 746–757

```
756 Записывает в SupportedOperators значение MakeShared<TArray<TSharedPtr<IFilterOperator>>>()
```

<a id="sym-979339"></a>

## UE::Insights::TimingProfiler::FTimerNameFilterState::FTimerNameFilterState

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/TimerFilters.h, строка 29 · function

```
UE::Insights::TimingProfiler::FTimerNameFilterState::FTimerNameFilterState(TSharedRef<FFilter> InFilter)
```

AST · строки 29–31

```
30 Инициализирует — : FFilterState(InFilter)
31 Пустое тело функции.
```

<a id="sym-979340"></a>

## UE::Insights::TimingProfiler::FTimerNameFilterState::FTimerNameFilterState

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/TimerFilters.h, строка 33 · function

```
UE::Insights::TimingProfiler::FTimerNameFilterState::FTimerNameFilterState(const FTimerNameFilterState & Other)
```

AST · строки 33–37

```
34 Инициализирует — : FFilterState(Other)
36 Записывает в FilterValue значение Other.FilterValue
```

<a id="sym-979341"></a>

## UE::Insights::TimingProfiler::FTimerNameFilterState::~FTimerNameFilterState

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/TimerFilters.h, строка 39 · prototype

```
UE::Insights::TimingProfiler::FTimerNameFilterState::~FTimerNameFilterState()
```

Явное объявление · строки 39–39

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-979342"></a>

## UE::Insights::TimingProfiler::FTimerNameFilterState::Update

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/TimerFilters.h, строка 41 · prototype

```
void UE::Insights::TimingProfiler::FTimerNameFilterState::Update()
```

Реализация для этой записи пока не установлена.

<a id="sym-979343"></a>

## UE::Insights::TimingProfiler::FTimerNameFilterState::ApplyFilter

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/TimerFilters.h, строка 43 · prototype

```
bool UE::Insights::TimingProfiler::FTimerNameFilterState::ApplyFilter(const FBaseFilterContext & Context) const
```

[Разбор связанной реализации](symbols-0980.md#sym-979312)

<a id="sym-979344"></a>

## UE::Insights::TimingProfiler::FTimerNameFilterState::SetFilterValue

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/TimerFilters.h, строка 45 · function

```
void UE::Insights::TimingProfiler::FTimerNameFilterState::SetFilterValue(FString InFilterValue)
```

Выполняет присваивание FilterValue из InFilterValue. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 45–45

```
45 Записывает в FilterValue значение InFilterValue
```

<a id="sym-979345"></a>

## UE::Insights::TimingProfiler::FTimerNameFilterState::Equals

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/TimerFilters.h, строка 47 · prototype

```
bool UE::Insights::TimingProfiler::FTimerNameFilterState::Equals(const FFilterState & Other) const
```

[Разбор связанной реализации](symbols-0980.md#sym-979313)

<a id="sym-979346"></a>

## UE::Insights::TimingProfiler::FTimerNameFilterState::DeepCopy

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/TimerFilters.h, строка 48 · prototype

```
TSharedRef<FFilterState> UE::Insights::TimingProfiler::FTimerNameFilterState::DeepCopy() const
```

[Разбор связанной реализации](symbols-0980.md#sym-979314)

<a id="sym-979347"></a>

## UE::Insights::TimingProfiler::FTimerNameFilter::FTimerNameFilter

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/TimerFilters.h, строка 62 · prototype

```
UE::Insights::TimingProfiler::FTimerNameFilter::FTimerNameFilter()
```

[Разбор связанной реализации](symbols-0980.md#sym-979315)

<a id="sym-979348"></a>

## UE::Insights::TimingProfiler::FTimerNameFilter::~FTimerNameFilter

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/TimerFilters.h, строка 64 · prototype

```
UE::Insights::TimingProfiler::FTimerNameFilter::~FTimerNameFilter()
```

Явное объявление · строки 64–64

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-979349"></a>

## UE::Insights::TimingProfiler::FTimerNameFilter::BuildFilterState

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/TimerFilters.h, строка 66 · function

```
TSharedRef<FFilterState> UE::Insights::TimingProfiler::FTimerNameFilter::BuildFilterState()
```

AST · строки 66–69

```
68 Возвращает MakeShared<FTimerNameFilterState>(SharedThis(this))
```

<a id="sym-979350"></a>

## UE::Insights::TimingProfiler::FTimerNameFilter::BuildFilterState

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/TimerFilters.h, строка 71 · function

```
TSharedRef<FFilterState> UE::Insights::TimingProfiler::FTimerNameFilter::BuildFilterState(const FFilterState & Other)
```

AST · строки 71–74

```
73 Возвращает MakeShared<FTimerNameFilterState>(static_cast<const FTimerNameFilterState&>(Other))
```

<a id="sym-979351"></a>

## UE::Insights::TimingProfiler::FTimerNameFilter::PopulateTimerNameSuggestionList

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/TimerFilters.h, строка 76 · prototype

```
void UE::Insights::TimingProfiler::FTimerNameFilter::PopulateTimerNameSuggestionList(const FString & Text,TArray<FString> & OutSuggestions)
```

[Разбор связанной реализации](symbols-0980.md#sym-979319)

<a id="sym-979352"></a>

## UE::Insights::TimingProfiler::FMetadataFilterDataTypeEntry::FMetadataFilterDataTypeEntry

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/TimerFilters.h, строка 93 · function

```
UE::Insights::TimingProfiler::FMetadataFilterDataTypeEntry::FMetadataFilterDataTypeEntry(EMetadataFilterDataType InType,FText InName)
```

AST · строки 93–97

```
95 Записывает в Type значение InType
96 Записывает в Name значение InName
```

<a id="sym-979353"></a>

## UE::Insights::TimingProfiler::FMetadataFilterState::FMetadataFilterState

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/TimerFilters.h, строка 110 · prototype

```
UE::Insights::TimingProfiler::FMetadataFilterState::FMetadataFilterState(TSharedRef<FFilter> InFilter)
```

Реализация для этой записи пока не установлена.

<a id="sym-979354"></a>

## UE::Insights::TimingProfiler::FMetadataFilterState::~FMetadataFilterState

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/TimerFilters.h, строка 112 · prototype

```
UE::Insights::TimingProfiler::FMetadataFilterState::~FMetadataFilterState()
```

Явное объявление · строки 112–112

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-979355"></a>

## UE::Insights::TimingProfiler::FMetadataFilterState::Update

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/TimerFilters.h, строка 114 · prototype

```
void UE::Insights::TimingProfiler::FMetadataFilterState::Update()
```

[Разбор связанной реализации](symbols-0980.md#sym-979323)

<a id="sym-979356"></a>

## UE::Insights::TimingProfiler::FMetadataFilterState::ApplyFilter

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/TimerFilters.h, строка 116 · prototype

```
bool UE::Insights::TimingProfiler::FMetadataFilterState::ApplyFilter(const FBaseFilterContext & Context) const
```

[Разбор связанной реализации](symbols-0980.md#sym-979324)

<a id="sym-979357"></a>

## UE::Insights::TimingProfiler::FMetadataFilterState::SetFilterValue

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/TimerFilters.h, строка 118 · function

```
void UE::Insights::TimingProfiler::FMetadataFilterState::SetFilterValue(FString InFilterValue)
```

AST · строки 118–118

```
118 Пустое тело функции.
```

<a id="sym-979358"></a>

## UE::Insights::TimingProfiler::FMetadataFilterState::HasCustomUI

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/TimerFilters.h, строка 120 · function

```
bool UE::Insights::TimingProfiler::FMetadataFilterState::HasCustomUI() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 120–120

```
120 Возвращает true
```

<a id="sym-979359"></a>

## UE::Insights::TimingProfiler::FMetadataFilterState::AddCustomUI

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/TimerFilters.h, строка 121 · prototype

```
void UE::Insights::TimingProfiler::FMetadataFilterState::AddCustomUI(TSharedRef<SHorizontalBox> LeftBox)
```

[Разбор связанной реализации](symbols-0980.md#sym-979322)

<a id="sym-979360"></a>

## UE::Insights::TimingProfiler::FMetadataFilterState::Equals

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/TimerFilters.h, строка 123 · prototype

```
bool UE::Insights::TimingProfiler::FMetadataFilterState::Equals(const FFilterState & Other) const
```

[Разбор связанной реализации](symbols-0980.md#sym-979336)

<a id="sym-979361"></a>

## UE::Insights::TimingProfiler::FMetadataFilterState::DeepCopy

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/TimerFilters.h, строка 124 · prototype

```
TSharedRef<FFilterState> UE::Insights::TimingProfiler::FMetadataFilterState::DeepCopy() const
```

[Разбор связанной реализации](symbols-0980.md#sym-979337)

<a id="sym-979362"></a>

## UE::Insights::TimingProfiler::FMetadataFilterState::GetKeyTextBoxValue

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/TimerFilters.h, строка 127 · prototype

```
FText UE::Insights::TimingProfiler::FMetadataFilterState::GetKeyTextBoxValue() const
```

[Разбор связанной реализации](symbols-0980.md#sym-979326)

<a id="sym-979363"></a>

## UE::Insights::TimingProfiler::FMetadataFilterState::OnKeyTextBoxValueCommitted

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/TimerFilters.h, строка 128 · prototype

```
void UE::Insights::TimingProfiler::FMetadataFilterState::OnKeyTextBoxValueCommitted(const FText & InNewText,ETextCommit::Type InTextCommit)
```

[Разбор связанной реализации](symbols-0980.md#sym-979327)

<a id="sym-979364"></a>

## UE::Insights::TimingProfiler::FMetadataFilterState::DataType_OnGenerateWidget

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/TimerFilters.h, строка 130 · prototype

```
TSharedRef<SWidget> UE::Insights::TimingProfiler::FMetadataFilterState::DataType_OnGenerateWidget(TSharedPtr<FMetadataFilterDataTypeEntry> InDataType)
```

[Разбор связанной реализации](symbols-0980.md#sym-979328)

<a id="sym-979365"></a>

## UE::Insights::TimingProfiler::FMetadataFilterState::DataType_OnSelectionChanged

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/TimerFilters.h, строка 131 · prototype

```
void UE::Insights::TimingProfiler::FMetadataFilterState::DataType_OnSelectionChanged(TSharedPtr<FMetadataFilterDataTypeEntry> InDataType,ESelectInfo::Type SelectInfo)
```

[Разбор связанной реализации](symbols-0980.md#sym-979329)

<a id="sym-979366"></a>

## UE::Insights::TimingProfiler::FMetadataFilterState::DataType_GetSelectionText

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/TimerFilters.h, строка 132 · prototype

```
FText UE::Insights::TimingProfiler::FMetadataFilterState::DataType_GetSelectionText() const
```

[Разбор связанной реализации](symbols-0980.md#sym-979330)

<a id="sym-979367"></a>

## UE::Insights::TimingProfiler::FMetadataFilterState::AvailableOperators_OnGenerateWidget

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/TimerFilters.h, строка 134 · prototype

```
TSharedRef<SWidget> UE::Insights::TimingProfiler::FMetadataFilterState::AvailableOperators_OnGenerateWidget(TSharedPtr<IFilterOperator> InOperator)
```

[Разбор связанной реализации](symbols-0980.md#sym-979331)

<a id="sym-979368"></a>

## UE::Insights::TimingProfiler::FMetadataFilterState::AvailableOperators_OnSelectionChanged

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/TimerFilters.h, строка 135 · prototype

```
void UE::Insights::TimingProfiler::FMetadataFilterState::AvailableOperators_OnSelectionChanged(TSharedPtr<IFilterOperator> InOperator,ESelectInfo::Type SelectInfo)
```

[Разбор связанной реализации](symbols-0980.md#sym-979332)

<a id="sym-979369"></a>

## UE::Insights::TimingProfiler::FMetadataFilterState::AvailableOperators_GetSelectionText

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/TimerFilters.h, строка 136 · prototype

```
FText UE::Insights::TimingProfiler::FMetadataFilterState::AvailableOperators_GetSelectionText() const
```

[Разбор связанной реализации](symbols-0980.md#sym-979333)

<a id="sym-979370"></a>

## UE::Insights::TimingProfiler::FMetadataFilterState::GetTermTextBoxValue

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/TimerFilters.h, строка 138 · prototype

```
FText UE::Insights::TimingProfiler::FMetadataFilterState::GetTermTextBoxValue() const
```

[Разбор связанной реализации](symbols-0980.md#sym-979334)

<a id="sym-979371"></a>

## UE::Insights::TimingProfiler::FMetadataFilterState::OnTermTextBoxValueCommitted

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/TimerFilters.h, строка 139 · prototype

```
void UE::Insights::TimingProfiler::FMetadataFilterState::OnTermTextBoxValueCommitted(const FText & InNewText,ETextCommit::Type InTextCommit)
```

[Разбор связанной реализации](symbols-0980.md#sym-979335)

<a id="sym-979372"></a>

## UE::Insights::TimingProfiler::FMetadataFilterState::ApplyFilterToMetadata

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/TimerFilters.h, строка 141 · prototype

```
bool UE::Insights::TimingProfiler::FMetadataFilterState::ApplyFilterToMetadata(const TraceServices::FMetadataSpec * MetadataSpec,TArrayView<const uint8> & Metadata) const
```

[Разбор связанной реализации](symbols-0980.md#sym-979325)

<a id="sym-979373"></a>

## UE::Insights::TimingProfiler::FMetadataFilterState::ShouldShowAllMetadataEvents

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/TimerFilters.h, строка 143 · function

```
bool UE::Insights::TimingProfiler::FMetadataFilterState::ShouldShowAllMetadataEvents() const
```

AST · строки 143–143

```
143 Возвращает bKeyAllowsAll && bTermAllowsAll
```

<a id="sym-979374"></a>

## UE::Insights::TimingProfiler::FMetadataFilter::FMetadataFilter

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/TimerFilters.h, строка 171 · prototype

```
UE::Insights::TimingProfiler::FMetadataFilter::FMetadataFilter()
```

Реализация для этой записи пока не установлена.

<a id="sym-979375"></a>

## UE::Insights::TimingProfiler::FMetadataFilter::~FMetadataFilter

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/TimerFilters.h, строка 173 · prototype

```
UE::Insights::TimingProfiler::FMetadataFilter::~FMetadataFilter()
```

Явное объявление · строки 173–173

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-979376"></a>

## UE::Insights::TimingProfiler::FMetadataFilter::BuildFilterState

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/TimerFilters.h, строка 175 · function

```
TSharedRef<FFilterState> UE::Insights::TimingProfiler::FMetadataFilter::BuildFilterState()
```

AST · строки 175–178

```
177 Возвращает MakeShared<FMetadataFilterState>(SharedThis(this))
```

<a id="sym-979377"></a>

## UE::Insights::TimingProfiler::FMetadataFilter::BuildFilterState

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/TimerFilters.h, строка 180 · function

```
TSharedRef<FFilterState> UE::Insights::TimingProfiler::FMetadataFilter::BuildFilterState(const FFilterState & Other)
```

AST · строки 180–183

```
182 Возвращает MakeShared<FMetadataFilterState>(static_cast<const FMetadataFilterState&>(Other))
```

<a id="sym-979378"></a>

## UE::Insights::TimingProfiler::FTimerNodeSortingByTimerType::FTimerNodeSortingByTimerType

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/TimerGroupingAndSorting.cpp, строка 27 · function

```
UE::Insights::TimingProfiler::FTimerNodeSortingByTimerType::FTimerNodeSortingByTimerType(TSharedRef<FTableColumn> InColumnRef)
```

AST · строки 27–35

```
28 Инициализирует — : FTableCellValueSorter( FName(TEXT("ByTimerType")), LOCTEXT("Sorting_ByTimerType_Name", "By Type"), LOCTEXT("Sorting_ByTimerType_Title", "Sort By Type"), LOCTEXT("Sorting_ByTimerType_Desc", "Sort by timer type."), InColumnRef)
34 Пустое тело функции.
```

<a id="sym-979379"></a>

## UE::Insights::TimingProfiler::FTimerNodeSortingByTimerType::Sort

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/TimerGroupingAndSorting.cpp, строка 39 · function

```
void UE::Insights::TimingProfiler::FTimerNodeSortingByTimerType::Sort(TArray<FBaseTreeNodePtr> & NodesToSort,ESortMode SortMode) const
```

AST с фрагментами · строки 39–83

```
41 Если (SortMode == ESortMode::Ascending)
43   Вызывает NodesToSort.Sort([](const FBaseTreeNodePtr& A, const FBaseTreeNodePtr& B) -> bool { INSIGHTS_ENSURE(A.IsValid() && A->GetTypeName() == FTimerNode::TypeName); const ETimerNodeType ValueA = reinterpret_cast<FTimerNode*>(A.Get())->GetType(); INSIGHTS_ENSURE(B.IsValid() && B->GetTypeName() == FTimerNode::TypeName); const ETimerNodeType ValueB = reinterpret_cast<FTimerNode*>(B.Get())->GetType(); if (ValueA == ValueB) { INSIGHTS_DEFAULT_SORTING_NODES(A, B) } else { // Sort by timer type (ascending). return ValueA < ValueB; } })
62 Иначе
64   Вызывает NodesToSort.Sort([](const FBaseTreeNodePtr& A, const FBaseTreeNodePtr& B) -> bool { INSIGHTS_ENSURE(A.IsValid() && A->GetTypeName() == FTimerNode::TypeName); const ETimerNodeType ValueA = reinterpret_cast<FTimerNode*>(A.Get())->GetType(); INSIGHTS_ENSURE(B.IsValid() && B->GetTypeName() == FTimerNode::TypeName); const ETimerNodeType ValueB = reinterpret_cast<FTimerNode*>(B.Get())->GetType(); if (ValueA == ValueB) { INSIGHTS_DEFAULT_SORTING_NODES(A, B) } else { // Sort by timer type (descending). return ValueB < ValueA; } })
```

<a id="sym-979380"></a>

## UE::Insights::TimingProfiler::FTimerNodeSortingByTimerType::Sort::__anon22b64f210102

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/TimerGroupingAndSorting.cpp, строка 44 · function

```
bool UE::Insights::TimingProfiler::FTimerNodeSortingByTimerType::Sort::__anon22b64f210102(const FBaseTreeNodePtr& A, const FBaseTreeNodePtr& B)
```

Лямбда AST с фрагментами · строки 44–60

```
43 Захват лямбды — []
45 Вызывает INSIGHTS_ENSURE(A.IsValid() && A->GetTypeName() == FTimerNode::TypeName)
46 Объявляет — const ETimerNodeType ValueA = reinterpret_cast<FTimerNode*>(A.Get())->GetType();
48 Вызывает INSIGHTS_ENSURE(B.IsValid() && B->GetTypeName() == FTimerNode::TypeName)
49 Объявляет — const ETimerNodeType ValueB = reinterpret_cast<FTimerNode*>(B.Get())->GetType();
51 Если (ValueA == ValueB)
53   Вызывает INSIGHTS_DEFAULT_SORTING_NODES(A, B)
55 Иначе
58   Возвращает ValueA < ValueB
```

<a id="sym-979381"></a>

## UE::Insights::TimingProfiler::FTimerNodeSortingByTimerType::Sort::__anon22b64f210202

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/TimerGroupingAndSorting.cpp, строка 65 · function

```
bool UE::Insights::TimingProfiler::FTimerNodeSortingByTimerType::Sort::__anon22b64f210202(const FBaseTreeNodePtr& A, const FBaseTreeNodePtr& B)
```

Лямбда AST с фрагментами · строки 65–81

```
64 Захват лямбды — []
66 Вызывает INSIGHTS_ENSURE(A.IsValid() && A->GetTypeName() == FTimerNode::TypeName)
67 Объявляет — const ETimerNodeType ValueA = reinterpret_cast<FTimerNode*>(A.Get())->GetType();
69 Вызывает INSIGHTS_ENSURE(B.IsValid() && B->GetTypeName() == FTimerNode::TypeName)
70 Объявляет — const ETimerNodeType ValueB = reinterpret_cast<FTimerNode*>(B.Get())->GetType();
72 Если (ValueA == ValueB)
74   Вызывает INSIGHTS_DEFAULT_SORTING_NODES(A, B)
76 Иначе
79   Возвращает ValueB < ValueA
```

<a id="sym-979382"></a>

## UE::Insights::TimingProfiler::FTimerNodeSortingByInstanceCount::FTimerNodeSortingByInstanceCount

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/TimerGroupingAndSorting.cpp, строка 89 · function

```
UE::Insights::TimingProfiler::FTimerNodeSortingByInstanceCount::FTimerNodeSortingByInstanceCount(TSharedRef<FTableColumn> InColumnRef)
```

AST · строки 89–97

```
90 Инициализирует — : FTableCellValueSorter( FName(TEXT("ByInstanceCount")), LOCTEXT("Sorting_ByInstanceCount_Name", "By Instance Count"), LOCTEXT("Sorting_ByInstanceCount_Title", "Sort By Instance Count"), LOCTEXT("Sorting_ByInstanceCount_Desc", "Sort by aggregated instance count."), InColumnRef)
96 Пустое тело функции.
```

<a id="sym-979383"></a>

## UE::Insights::TimingProfiler::FTimerNodeSortingByInstanceCount::Sort

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/TimerGroupingAndSorting.cpp, строка 101 · function

```
void UE::Insights::TimingProfiler::FTimerNodeSortingByInstanceCount::Sort(TArray<FBaseTreeNodePtr> & NodesToSort,ESortMode SortMode) const
```

AST с фрагментами · строки 101–145

```
103 Если (SortMode == ESortMode::Ascending)
105   Вызывает NodesToSort.Sort([](const FBaseTreeNodePtr& A, const FBaseTreeNodePtr& B) -> bool { INSIGHTS_ENSURE(A.IsValid() && A->GetTypeName() == FTimerNode::TypeName); const uint64 ValueA = reinterpret_cast<FTimerNode*>(A.Get())->GetAggregatedStats().InstanceCount; INSIGHTS_ENSURE(B.IsValid() && B->GetTypeName() == FTimerNode::TypeName); const uint64 ValueB = reinterpret_cast<FTimerNode*>(B.Get())->GetAggregatedStats().InstanceCount; if (ValueA == ValueB) { INSIGHTS_DEFAULT_SORTING_NODES(A, B) } else { // Sort by instance count (ascending). return ValueA < ValueB; } })
124 Иначе
126   Вызывает NodesToSort.Sort([](const FBaseTreeNodePtr& A, const FBaseTreeNodePtr& B) -> bool { INSIGHTS_ENSURE(A.IsValid() && A->GetTypeName() == FTimerNode::TypeName); const uint64 ValueA = reinterpret_cast<FTimerNode*>(A.Get())->GetAggregatedStats().InstanceCount; INSIGHTS_ENSURE(B.IsValid() && B->GetTypeName() == FTimerNode::TypeName); const uint64 ValueB = reinterpret_cast<FTimerNode*>(B.Get())->GetAggregatedStats().InstanceCount; if (ValueA == ValueB) { INSIGHTS_DEFAULT_SORTING_NODES(A, B) } else { // Sort by instance count (descending). return ValueB < ValueA; } })
```

<a id="sym-979384"></a>

## UE::Insights::TimingProfiler::FTimerNodeSortingByInstanceCount::Sort::__anon22b64f210302

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/TimerGroupingAndSorting.cpp, строка 106 · function

```
bool UE::Insights::TimingProfiler::FTimerNodeSortingByInstanceCount::Sort::__anon22b64f210302(const FBaseTreeNodePtr& A, const FBaseTreeNodePtr& B)
```

Лямбда AST с фрагментами · строки 106–122

```
105 Захват лямбды — []
107 Вызывает INSIGHTS_ENSURE(A.IsValid() && A->GetTypeName() == FTimerNode::TypeName)
108 Объявляет — const uint64 ValueA = reinterpret_cast<FTimerNode*>(A.Get())->GetAggregatedStats().InstanceCount;
110 Вызывает INSIGHTS_ENSURE(B.IsValid() && B->GetTypeName() == FTimerNode::TypeName)
111 Объявляет — const uint64 ValueB = reinterpret_cast<FTimerNode*>(B.Get())->GetAggregatedStats().InstanceCount;
113 Если (ValueA == ValueB)
115   Вызывает INSIGHTS_DEFAULT_SORTING_NODES(A, B)
117 Иначе
120   Возвращает ValueA < ValueB
```

<a id="sym-979385"></a>

## UE::Insights::TimingProfiler::FTimerNodeSortingByInstanceCount::Sort::__anon22b64f210402

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/TimerGroupingAndSorting.cpp, строка 127 · function

```
bool UE::Insights::TimingProfiler::FTimerNodeSortingByInstanceCount::Sort::__anon22b64f210402(const FBaseTreeNodePtr& A, const FBaseTreeNodePtr& B)
```

Лямбда AST с фрагментами · строки 127–143

```
126 Захват лямбды — []
128 Вызывает INSIGHTS_ENSURE(A.IsValid() && A->GetTypeName() == FTimerNode::TypeName)
129 Объявляет — const uint64 ValueA = reinterpret_cast<FTimerNode*>(A.Get())->GetAggregatedStats().InstanceCount;
131 Вызывает INSIGHTS_ENSURE(B.IsValid() && B->GetTypeName() == FTimerNode::TypeName)
132 Объявляет — const uint64 ValueB = reinterpret_cast<FTimerNode*>(B.Get())->GetAggregatedStats().InstanceCount;
134 Если (ValueA == ValueB)
136   Вызывает INSIGHTS_DEFAULT_SORTING_NODES(A, B)
138 Иначе
141   Возвращает ValueB < ValueA
```

<a id="sym-979386"></a>

## UE::Insights::TimingProfiler::FTimerNodeSortingByTotalInclusiveTime::FTimerNodeSortingByTotalInclusiveTime

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/TimerGroupingAndSorting.cpp, строка 151 · function

```
UE::Insights::TimingProfiler::FTimerNodeSortingByTotalInclusiveTime::FTimerNodeSortingByTotalInclusiveTime(TSharedRef<FTableColumn> InColumnRef)
```

AST · строки 151–159

```
152 Инициализирует — : FTableCellValueSorter( FName(TEXT("ByTotalInclusiveTime")), LOCTEXT("Sorting_ByTotalInclusiveTime_Name", "By Total Inclusive Time"), LOCTEXT("Sorting_ByTotalInclusiveTime_Title", "Sort By Total Inclusive Time"), LOCTEXT("Sorting_ByTotalInclusiveTime_Desc", "Sort by aggregated total inclusive time."), InColumnRef)
158 Пустое тело функции.
```

<a id="sym-979387"></a>

## UE::Insights::TimingProfiler::FTimerNodeSortingByTotalInclusiveTime::Sort

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/TimerGroupingAndSorting.cpp, строка 163 · function

```
void UE::Insights::TimingProfiler::FTimerNodeSortingByTotalInclusiveTime::Sort(TArray<FBaseTreeNodePtr> & NodesToSort,ESortMode SortMode) const
```

AST с фрагментами · строки 163–207

```
165 Если (SortMode == ESortMode::Ascending)
167   Вызывает NodesToSort.Sort([](const FBaseTreeNodePtr& A, const FBaseTreeNodePtr& B) -> bool { INSIGHTS_ENSURE(A.IsValid() && A->GetTypeName() == FTimerNode::TypeName); const double ValueA = reinterpret_cast<FTimerNode*>(A.Get())->GetAggregatedStats().TotalInclusiveTime; INSIGHTS_ENSURE(B.IsValid() && B->GetTypeName() == FTimerNode::TypeName); const double ValueB = reinterpret_cast<FTimerNode*>(B.Get())->GetAggregatedStats().TotalInclusiveTime; if (ValueA == ValueB) { INSIGHTS_DEFAULT_SORTING_NODES(A, B) } else { // Sort by total inclusive time (ascending). return ValueA < ValueB; } })
186 Иначе
188   Вызывает NodesToSort.Sort([](const FBaseTreeNodePtr& A, const FBaseTreeNodePtr& B) -> bool { INSIGHTS_ENSURE(A.IsValid() && A->GetTypeName() == FTimerNode::TypeName); const double ValueA = reinterpret_cast<FTimerNode*>(A.Get())->GetAggregatedStats().TotalInclusiveTime; INSIGHTS_ENSURE(B.IsValid() && B->GetTypeName() == FTimerNode::TypeName); const double ValueB = reinterpret_cast<FTimerNode*>(B.Get())->GetAggregatedStats().TotalInclusiveTime; if (ValueA == ValueB) { INSIGHTS_DEFAULT_SORTING_NODES(A, B) } else { // Sort by total inclusive time (descending). return ValueB < ValueA; } })
```

<a id="sym-979388"></a>

## UE::Insights::TimingProfiler::FTimerNodeSortingByTotalInclusiveTime::Sort::__anon22b64f210502

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/TimerGroupingAndSorting.cpp, строка 168 · function

```
bool UE::Insights::TimingProfiler::FTimerNodeSortingByTotalInclusiveTime::Sort::__anon22b64f210502(const FBaseTreeNodePtr& A, const FBaseTreeNodePtr& B)
```

Лямбда AST с фрагментами · строки 168–184

```
167 Захват лямбды — []
169 Вызывает INSIGHTS_ENSURE(A.IsValid() && A->GetTypeName() == FTimerNode::TypeName)
170 Объявляет — const double ValueA = reinterpret_cast<FTimerNode*>(A.Get())->GetAggregatedStats().TotalInclusiveTime;
172 Вызывает INSIGHTS_ENSURE(B.IsValid() && B->GetTypeName() == FTimerNode::TypeName)
173 Объявляет — const double ValueB = reinterpret_cast<FTimerNode*>(B.Get())->GetAggregatedStats().TotalInclusiveTime;
175 Если (ValueA == ValueB)
177   Вызывает INSIGHTS_DEFAULT_SORTING_NODES(A, B)
179 Иначе
182   Возвращает ValueA < ValueB
```

<a id="sym-979389"></a>

## UE::Insights::TimingProfiler::FTimerNodeSortingByTotalInclusiveTime::Sort::__anon22b64f210602

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/TimerGroupingAndSorting.cpp, строка 189 · function

```
bool UE::Insights::TimingProfiler::FTimerNodeSortingByTotalInclusiveTime::Sort::__anon22b64f210602(const FBaseTreeNodePtr& A, const FBaseTreeNodePtr& B)
```

Лямбда AST с фрагментами · строки 189–205

```
188 Захват лямбды — []
190 Вызывает INSIGHTS_ENSURE(A.IsValid() && A->GetTypeName() == FTimerNode::TypeName)
191 Объявляет — const double ValueA = reinterpret_cast<FTimerNode*>(A.Get())->GetAggregatedStats().TotalInclusiveTime;
193 Вызывает INSIGHTS_ENSURE(B.IsValid() && B->GetTypeName() == FTimerNode::TypeName)
194 Объявляет — const double ValueB = reinterpret_cast<FTimerNode*>(B.Get())->GetAggregatedStats().TotalInclusiveTime;
196 Если (ValueA == ValueB)
198   Вызывает INSIGHTS_DEFAULT_SORTING_NODES(A, B)
200 Иначе
203   Возвращает ValueB < ValueA
```

<a id="sym-979390"></a>

## UE::Insights::TimingProfiler::FTimerNodeSortingByTotalExclusiveTime::FTimerNodeSortingByTotalExclusiveTime

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/TimerGroupingAndSorting.cpp, строка 213 · function

```
UE::Insights::TimingProfiler::FTimerNodeSortingByTotalExclusiveTime::FTimerNodeSortingByTotalExclusiveTime(TSharedRef<FTableColumn> InColumnRef)
```

AST · строки 213–221

```
214 Инициализирует — : FTableCellValueSorter( FName(TEXT("ByTotalExclusiveTime")), LOCTEXT("Sorting_ByTotalExclusiveTime_Name", "By Total Exclusive Time"), LOCTEXT("Sorting_ByTotalExclusiveTime_Title", "Sort By Total Exclusive Time"), LOCTEXT("Sorting_ByTotalExclusiveTime_Desc", "Sort by aggregated total exclusive time."), InColumnRef)
220 Пустое тело функции.
```

<a id="sym-979391"></a>

## UE::Insights::TimingProfiler::FTimerNodeSortingByTotalExclusiveTime::Sort

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/TimerGroupingAndSorting.cpp, строка 225 · function

```
void UE::Insights::TimingProfiler::FTimerNodeSortingByTotalExclusiveTime::Sort(TArray<FBaseTreeNodePtr> & NodesToSort,ESortMode SortMode) const
```

AST с фрагментами · строки 225–269

```
227 Если (SortMode == ESortMode::Ascending)
229   Вызывает NodesToSort.Sort([](const FBaseTreeNodePtr& A, const FBaseTreeNodePtr& B) -> bool { INSIGHTS_ENSURE(A.IsValid() && A->GetTypeName() == FTimerNode::TypeName); const double ValueA = reinterpret_cast<FTimerNode*>(A.Get())->GetAggregatedStats().TotalExclusiveTime; INSIGHTS_ENSURE(B.IsValid() && B->GetTypeName() == FTimerNode::TypeName); const double ValueB = reinterpret_cast<FTimerNode*>(B.Get())->GetAggregatedStats().TotalExclusiveTime; if (ValueA == ValueB) { INSIGHTS_DEFAULT_SORTING_NODES(A, B) } else { // Sort by total exclusive time (ascending). return ValueA < ValueB; } })
248 Иначе
250   Вызывает NodesToSort.Sort([](const FBaseTreeNodePtr& A, const FBaseTreeNodePtr& B) -> bool { INSIGHTS_ENSURE(A.IsValid() && A->GetTypeName() == FTimerNode::TypeName); const double ValueA = reinterpret_cast<FTimerNode*>(A.Get())->GetAggregatedStats().TotalExclusiveTime; INSIGHTS_ENSURE(B.IsValid() && B->GetTypeName() == FTimerNode::TypeName); const double ValueB = reinterpret_cast<FTimerNode*>(B.Get())->GetAggregatedStats().TotalExclusiveTime; if (ValueA == ValueB) { INSIGHTS_DEFAULT_SORTING_NODES(A, B) } else { // Sort by total exclusive time (descending). return ValueB < ValueA; } })
```

<a id="sym-979392"></a>

## UE::Insights::TimingProfiler::FTimerNodeSortingByTotalExclusiveTime::Sort::__anon22b64f210702

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/TimerGroupingAndSorting.cpp, строка 230 · function

```
bool UE::Insights::TimingProfiler::FTimerNodeSortingByTotalExclusiveTime::Sort::__anon22b64f210702(const FBaseTreeNodePtr& A, const FBaseTreeNodePtr& B)
```

Лямбда AST с фрагментами · строки 230–246

```
229 Захват лямбды — []
231 Вызывает INSIGHTS_ENSURE(A.IsValid() && A->GetTypeName() == FTimerNode::TypeName)
232 Объявляет — const double ValueA = reinterpret_cast<FTimerNode*>(A.Get())->GetAggregatedStats().TotalExclusiveTime;
234 Вызывает INSIGHTS_ENSURE(B.IsValid() && B->GetTypeName() == FTimerNode::TypeName)
235 Объявляет — const double ValueB = reinterpret_cast<FTimerNode*>(B.Get())->GetAggregatedStats().TotalExclusiveTime;
237 Если (ValueA == ValueB)
239   Вызывает INSIGHTS_DEFAULT_SORTING_NODES(A, B)
241 Иначе
244   Возвращает ValueA < ValueB
```

<a id="sym-979393"></a>

## UE::Insights::TimingProfiler::FTimerNodeSortingByTotalExclusiveTime::Sort::__anon22b64f210802

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/TimerGroupingAndSorting.cpp, строка 251 · function

```
bool UE::Insights::TimingProfiler::FTimerNodeSortingByTotalExclusiveTime::Sort::__anon22b64f210802(const FBaseTreeNodePtr& A, const FBaseTreeNodePtr& B)
```

Лямбда AST с фрагментами · строки 251–267

```
250 Захват лямбды — []
252 Вызывает INSIGHTS_ENSURE(A.IsValid() && A->GetTypeName() == FTimerNode::TypeName)
253 Объявляет — const double ValueA = reinterpret_cast<FTimerNode*>(A.Get())->GetAggregatedStats().TotalExclusiveTime;
255 Вызывает INSIGHTS_ENSURE(B.IsValid() && B->GetTypeName() == FTimerNode::TypeName)
256 Объявляет — const double ValueB = reinterpret_cast<FTimerNode*>(B.Get())->GetAggregatedStats().TotalExclusiveTime;
258 Если (ValueA == ValueB)
260   Вызывает INSIGHTS_DEFAULT_SORTING_NODES(A, B)
262 Иначе
265   Возвращает ValueB < ValueA
```

<a id="sym-979394"></a>

## UE::Insights::TimingProfiler::FTimerNodeSortingByTimerType::FTimerNodeSortingByTimerType

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/TimerGroupingAndSorting.h, строка 25 · prototype

```
UE::Insights::TimingProfiler::FTimerNodeSortingByTimerType::FTimerNodeSortingByTimerType(TSharedRef<FTableColumn> InColumnRef)
```

[Разбор связанной реализации](symbols-0980.md#sym-979378)

<a id="sym-979395"></a>

## UE::Insights::TimingProfiler::FTimerNodeSortingByTimerType::Sort

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/TimerGroupingAndSorting.h, строка 27 · prototype

```
void UE::Insights::TimingProfiler::FTimerNodeSortingByTimerType::Sort(TArray<FBaseTreeNodePtr> & NodesToSort,ESortMode SortMode) const
```

[Разбор связанной реализации](symbols-0980.md#sym-979379)

<a id="sym-979396"></a>

## UE::Insights::TimingProfiler::FTimerNodeSortingByInstanceCount::FTimerNodeSortingByInstanceCount

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/TimerGroupingAndSorting.h, строка 35 · prototype

```
UE::Insights::TimingProfiler::FTimerNodeSortingByInstanceCount::FTimerNodeSortingByInstanceCount(TSharedRef<FTableColumn> InColumnRef)
```

[Разбор связанной реализации](symbols-0980.md#sym-979382)

<a id="sym-979397"></a>

## UE::Insights::TimingProfiler::FTimerNodeSortingByInstanceCount::Sort

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/TimerGroupingAndSorting.h, строка 37 · prototype

```
void UE::Insights::TimingProfiler::FTimerNodeSortingByInstanceCount::Sort(TArray<FBaseTreeNodePtr> & NodesToSort,ESortMode SortMode) const
```

[Разбор связанной реализации](symbols-0980.md#sym-979383)

<a id="sym-979398"></a>

## UE::Insights::TimingProfiler::FTimerNodeSortingByTotalInclusiveTime::FTimerNodeSortingByTotalInclusiveTime

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/TimerGroupingAndSorting.h, строка 45 · prototype

```
UE::Insights::TimingProfiler::FTimerNodeSortingByTotalInclusiveTime::FTimerNodeSortingByTotalInclusiveTime(TSharedRef<FTableColumn> InColumnRef)
```

[Разбор связанной реализации](symbols-0980.md#sym-979386)

<a id="sym-979399"></a>

## UE::Insights::TimingProfiler::FTimerNodeSortingByTotalInclusiveTime::Sort

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/TimerGroupingAndSorting.h, строка 47 · prototype

```
void UE::Insights::TimingProfiler::FTimerNodeSortingByTotalInclusiveTime::Sort(TArray<FBaseTreeNodePtr> & NodesToSort,ESortMode SortMode) const
```

[Разбор связанной реализации](symbols-0980.md#sym-979387)

<a id="sym-979400"></a>

## UE::Insights::TimingProfiler::FTimerNodeSortingByTotalExclusiveTime::FTimerNodeSortingByTotalExclusiveTime

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/TimerGroupingAndSorting.h, строка 55 · prototype

```
UE::Insights::TimingProfiler::FTimerNodeSortingByTotalExclusiveTime::FTimerNodeSortingByTotalExclusiveTime(TSharedRef<FTableColumn> InColumnRef)
```

[Разбор связанной реализации](symbols-0980.md#sym-979390)

<a id="sym-979401"></a>

## UE::Insights::TimingProfiler::FTimerNodeSortingByTotalExclusiveTime::Sort

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/TimerGroupingAndSorting.h, строка 57 · prototype

```
void UE::Insights::TimingProfiler::FTimerNodeSortingByTotalExclusiveTime::Sort(TArray<FBaseTreeNodePtr> & NodesToSort,ESortMode SortMode) const
```

[Разбор связанной реализации](symbols-0980.md#sym-979391)

<a id="sym-979402"></a>

## UE::Insights::TimingProfiler::FTimerNameFilterValueConverter::Convert

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/TimerNameFilterValueConverter.cpp, строка 18 · function

```
bool UE::Insights::TimingProfiler::FTimerNameFilterValueConverter::Convert(const FString & Input,int64 & Output,FText & OutError) const
```

AST · строки 18–48

```
20 Объявляет — TSharedPtr<const TraceServices::IAnalysisSession> Session = FInsightsManager::Get()->GetSession();
21 Если (Session.IsValid())
23   Объявляет — const TraceServices::ITimingProfilerProvider* TimingProfilerProvider = TraceServices::ReadTimingProfilerProvider(*Session.Get());
24   Если (TimingProfilerProvider)
26     Объявляет — TraceServices::FAnalysisSessionReadScope SessionReadScope(*Session.Get());
28     Объявляет — const TraceServices::ITimingProfilerTimerReader& TimerReader = TimingProfilerProvider->GetTimerReader();
30     Объявляет — uint32 TimerCount = TimerReader.GetTimerCount();
31     Цикл — for (uint32 TimerIndex = 0; TimerIndex < TimerCount; ++TimerIndex)
33       Объявляет — const TraceServices::FTimingProfilerTimer* Timer = TimerReader.GetTimer(TimerIndex);
34       Если (Timer && Timer->Name)
36         Если (FCString::Strcmp(Timer->Name, *Input) == 0)
38           Записывает в Output значение Timer->Id
39           Возвращает true
46 Записывает в OutError значение LOCTEXT("NoTimerFound", "No timer with this name was found!")
47 Возвращает false
```

<a id="sym-979403"></a>

## UE::Insights::TimingProfiler::FTimerNameFilterValueConverter::GetTooltipText

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/TimerNameFilterValueConverter.cpp, строка 52 · function

```
FText UE::Insights::TimingProfiler::FTimerNameFilterValueConverter::GetTooltipText() const
```

Возвращает результат LOCTEXT с аргументами "TooltipText", "Enter the exact name of the timer.". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 52–55

```
54 Возвращает LOCTEXT("TooltipText", "Enter the exact name of the timer.")
```

<a id="sym-979404"></a>

## UE::Insights::TimingProfiler::FTimerNameFilterValueConverter::GetHintText

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/TimerNameFilterValueConverter.cpp, строка 59 · function

```
FText UE::Insights::TimingProfiler::FTimerNameFilterValueConverter::GetHintText() const
```

AST · строки 59–63

```
62 Возвращает FText::FromString(TEXT("FEngineLoop"))
```

<a id="sym-979405"></a>

## UE::Insights::TimingProfiler::FTimerNameFilterValueConverter::Convert

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/TimerNameFilterValueConverter.h, строка 14 · prototype

```
bool UE::Insights::TimingProfiler::FTimerNameFilterValueConverter::Convert(const FString & Input,int64 & Output,FText & OutError) const
```

[Разбор связанной реализации](symbols-0980.md#sym-979402)

<a id="sym-979406"></a>

## UE::Insights::TimingProfiler::FTimerNameFilterValueConverter::GetTooltipText

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/TimerNameFilterValueConverter.h, строка 15 · prototype

```
FText UE::Insights::TimingProfiler::FTimerNameFilterValueConverter::GetTooltipText() const
```

[Разбор связанной реализации](symbols-0980.md#sym-979403)

<a id="sym-979407"></a>

## UE::Insights::TimingProfiler::FTimerNameFilterValueConverter::GetHintText

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/TimerNameFilterValueConverter.h, строка 16 · prototype

```
FText UE::Insights::TimingProfiler::FTimerNameFilterValueConverter::GetHintText() const
```

[Разбор связанной реализации](symbols-0980.md#sym-979404)

<a id="sym-979408"></a>

## UE::Insights::TimingProfiler::INSIGHTS_IMPLEMENT_RTTI

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/TimerNode.cpp, строка 20 · function

```
UE::Insights::TimingProfiler::INSIGHTS_IMPLEMENT_RTTI(FTimerNode)
```

Границы Ctags · строки 20–26

```
24 Объявляет — static FName Group(TEXT("GPU"));
25 Возвращает Group
```

<a id="sym-979409"></a>

## UE::Insights::TimingProfiler::GetVerseSamplingGroup

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/TimerNode.cpp, строка 28 · function

```
FName UE::Insights::TimingProfiler::GetVerseSamplingGroup()
```

AST · строки 28–32

```
30 Объявляет — static FName Group(TEXT("Verse"));
31 Возвращает Group
```

<a id="sym-979410"></a>

## UE::Insights::TimingProfiler::GetCpuScopeGroup

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/TimerNode.cpp, строка 34 · function

```
FName UE::Insights::TimingProfiler::GetCpuScopeGroup()
```

AST · строки 34–38

```
36 Объявляет — static FName Group(TEXT("CPU"));
37 Возвращает Group
```

<a id="sym-979411"></a>

## UE::Insights::TimingProfiler::GetCpuSamplingGroup

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/TimerNode.cpp, строка 40 · function

```
FName UE::Insights::TimingProfiler::GetCpuSamplingGroup()
```

AST · строки 40–44

```
42 Объявляет — static FName Group(TEXT("CPU Sampling"));
43 Возвращает Group
```

<a id="sym-979412"></a>

## UE::Insights::TimingProfiler::MakeSafeFName

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/TimerNode.cpp, строка 48 · function

```
FName UE::Insights::TimingProfiler::MakeSafeFName(const TCHAR * InName)
```

AST · строки 48–61

```
50 Если (!InName || *InName == TEXT('\0'))
52   Возвращает FName()
55 Объявляет — int32 Len = FCString::Strlen(InName);
56 Если (Len >= NAME_SIZE)
58   Возвращает FName(NAME_SIZE - 1, InName + (Len - NAME_SIZE + 1))
60 Возвращает FName(Len, InName)
```

<a id="sym-979413"></a>

## UE::Insights::TimingProfiler::FTimerNode::FTimerNode

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/TimerNode.cpp, строка 65 · function

```
UE::Insights::TimingProfiler::FTimerNode::FTimerNode(uint32 InTimerId,const TCHAR * InName,ETimerNodeType InType,bool bInIsGroup)
```

AST · строки 65–83

```
66 Инициализирует — : FBaseTreeNode(bInIsGroup) , DisplayName(FText::FromString(InName)) , TimerId(InTimerId) , MetaGroupName(InType == ETimerNodeType::GpuScope ? GetGpuScopeGroup() : InType == ETimerNodeType::VerseSampling ? GetVerseSamplingGroup() : InType == ETimerNodeType::CpuScope ? GetCpuScopeGroup() : InType == ETimerNodeType::CpuSampling ? GetCpuSamplingGroup() : NAME_None) , Type(InType)
76 Объявляет — uint32 Color32 = FTimingEvent::ComputeEventColor(InName);
77 Записывает в Color.R значение ((Color32 >> 16) & 0xFF) / 255.0f
78 Записывает в Color.G значение ((Color32 >> 8) & 0xFF) / 255.0f
79 Записывает в Color.B значение ((Color32 ) & 0xFF) / 255.0f
80 Записывает в Color.A значение 1.0f
82 Вызывает ResetAggregatedStats()
```

<a id="sym-979414"></a>

## UE::Insights::TimingProfiler::FTimerNode::FTimerNode

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/TimerNode.cpp, строка 87 · function

```
UE::Insights::TimingProfiler::FTimerNode::FTimerNode(const FText & InDisplayName)
```

AST · строки 87–95

```
88 Инициализирует — : FBaseTreeNode(true) , DisplayName(InDisplayName) , TimerId(InvalidTimerId) , Type(ETimerNodeType::Group) , Color(0.0f, 0.0f, 0.0f, 1.0f)
94 Вызывает ResetAggregatedStats()
```

<a id="sym-979415"></a>

## UE::Insights::TimingProfiler::FTimerNode::~FTimerNode

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/TimerNode.cpp, строка 99 · function

```
UE::Insights::TimingProfiler::FTimerNode::~FTimerNode()
```

AST · строки 99–101

```
100 Пустое тело функции.
```

<a id="sym-979416"></a>

## UE::Insights::TimingProfiler::FTimerNode::ResetAggregatedStats

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/TimerNode.cpp, строка 105 · function

```
void UE::Insights::TimingProfiler::FTimerNode::ResetAggregatedStats()
```

AST · строки 105–108

```
107 Записывает в AggregatedStats значение TraceServices::FTimingProfilerAggregatedStats()
```

<a id="sym-979417"></a>

## UE::Insights::TimingProfiler::FTimerNode::SetAggregatedStats

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/TimerNode.cpp, строка 112 · function

```
void UE::Insights::TimingProfiler::FTimerNode::SetAggregatedStats(const TraceServices::FTimingProfilerAggregatedStats & InAggregatedStats)
```

Выполняет присваивание AggregatedStats из InAggregatedStats. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 112–115

```
114 Записывает в AggregatedStats значение InAggregatedStats
```

<a id="sym-979418"></a>

## UE::Insights::TimingProfiler::FTimerNode::GetSourceFileAndLine

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/TimerNode.cpp, строка 119 · function

```
bool UE::Insights::TimingProfiler::FTimerNode::GetSourceFileAndLine(FString & OutFile,uint32 & OutLine) const
```

AST · строки 119–151

```
121 Объявляет — bool bIsSourceFileValid = false;
123 Если (GetTimerId() != FTimerNode::InvalidTimerId)
125   Объявляет — TSharedPtr<const TraceServices::IAnalysisSession> Session = FInsightsManager::Get()->GetSession();
126   Если (Session.IsValid())
128     Объявляет — const TraceServices::ITimingProfilerProvider* TimingProfilerProvider = TraceServices::ReadTimingProfilerProvider(*Session.Get());
129     Если (TimingProfilerProvider)
131       Объявляет — TraceServices::FAnalysisSessionReadScope SessionReadScope(*Session.Get());
133       Объявляет — const TraceServices::ITimingProfilerTimerReader& TimerReader = TimingProfilerProvider->GetTimerReader();
135       Объявляет — const TraceServices::FTimingProfilerTimer* Timer = TimerReader.GetTimer(GetTimerId());
136       Если (Timer && Timer->File)
138         Записывает в OutFile значение FString(Timer->File)
139         Записывает в OutLine значение Timer->Line
140         Записывает в bIsSourceFileValid значение true
145 Если (!bIsSourceFileValid)
147   Вызывает OutFile.Reset()
148   Записывает в OutLine значение 0
150 Возвращает bIsSourceFileValid
```

<a id="sym-979419"></a>

## UE::Insights::TimingProfiler::FTimerNode::FTimerNode

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/TimerNode.h, строка 69 · prototype

```
UE::Insights::TimingProfiler::FTimerNode::FTimerNode(uint32 InTimerId,const TCHAR * InName,ETimerNodeType InType,bool bInIsGroup)
```

[Разбор связанной реализации](symbols-0980.md#sym-979413)

Комментарий исходника

```
Initialization constructor for the timer node.
```

<a id="sym-979420"></a>

## UE::Insights::TimingProfiler::FTimerNode::FTimerNode

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/TimerNode.h, строка 72 · prototype

```
UE::Insights::TimingProfiler::FTimerNode::FTimerNode(const FText & InDisplayName)
```

[Разбор связанной реализации](symbols-0980.md#sym-979414)

Комментарий исходника

```
Initialization constructor for the group node.
```

<a id="sym-979421"></a>

## UE::Insights::TimingProfiler::FTimerNode::~FTimerNode

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/TimerNode.h, строка 74 · prototype

```
UE::Insights::TimingProfiler::FTimerNode::~FTimerNode()
```

[Разбор связанной реализации](symbols-0980.md#sym-979415)

<a id="sym-979422"></a>

## UE::Insights::TimingProfiler::FTimerNode::GetDisplayName

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/TimerNode.h, строка 76 · function

```
const FText UE::Insights::TimingProfiler::FTimerNode::GetDisplayName() const
```

AST · строки 76–79

```
78 Возвращает DisplayName
```

<a id="sym-979423"></a>

## UE::Insights::TimingProfiler::FTimerNode::GetTimerId

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/TimerNode.h, строка 84 · function

```
uint32 UE::Insights::TimingProfiler::FTimerNode::GetTimerId() const
```

AST · строки 84–84

```
84 Возвращает TimerId
```

<a id="sym-979424"></a>

## UE::Insights::TimingProfiler::FTimerNode::GetMetaGroupName

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/TimerNode.h, строка 89 · function

```
const FName & UE::Insights::TimingProfiler::FTimerNode::GetMetaGroupName() const
```

Границы Ctags · строки 89–89

```
89 Возвращает MetaGroupName
```

<a id="sym-979425"></a>

## UE::Insights::TimingProfiler::FTimerNode::GetType

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/TimerNode.h, строка 94 · function

```
ETimerNodeType UE::Insights::TimingProfiler::FTimerNode::GetType() const
```

AST · строки 94–94

```
94 Возвращает Type
```

<a id="sym-979426"></a>

## UE::Insights::TimingProfiler::FTimerNode::GetColor

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/TimerNode.h, строка 99 · function

```
FLinearColor UE::Insights::TimingProfiler::FTimerNode::GetColor() const
```

AST · строки 99–102

```
101 Возвращает Color
```

<a id="sym-979427"></a>

## UE::Insights::TimingProfiler::FTimerNode::SetColor

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/TimerNode.h, строка 104 · function

```
void UE::Insights::TimingProfiler::FTimerNode::SetColor(const FLinearColor & InColor)
```

Выполняет присваивание Color из InColor. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 104–107

```
106 Записывает в Color значение InColor
```

<a id="sym-979428"></a>

## UE::Insights::TimingProfiler::FTimerNode::GetDefaultSortOrder

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/TimerNode.h, строка 109 · function

```
uint32 UE::Insights::TimingProfiler::FTimerNode::GetDefaultSortOrder() const
```

AST · строки 109–112

```
111 Возвращает TimerId
```

<a id="sym-979429"></a>

## UE::Insights::TimingProfiler::FTimerNode::IsAddedToGraph

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/TimerNode.h, строка 114 · function

```
bool UE::Insights::TimingProfiler::FTimerNode::IsAddedToGraph() const
```

AST · строки 114–117

```
116 Возвращает bIsAddedToGraphs
```

<a id="sym-979430"></a>

## UE::Insights::TimingProfiler::FTimerNode::SetAddedToGraphsFlag

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/TimerNode.h, строка 119 · function

```
void UE::Insights::TimingProfiler::FTimerNode::SetAddedToGraphsFlag(bool bInIsAddedToGraphs)
```

Выполняет присваивание bIsAddedToGraphs из bInIsAddedToGraphs. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 119–122

```
121 Записывает в bIsAddedToGraphs значение bInIsAddedToGraphs
```

<a id="sym-979431"></a>

## UE::Insights::TimingProfiler::FTimerNode::GetAggregatedStats

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/TimerNode.h, строка 127 · function

```
const TraceServices::FTimingProfilerAggregatedStats & UE::Insights::TimingProfiler::FTimerNode::GetAggregatedStats() const
```

Границы Ctags · строки 127–127

```
127 Возвращает AggregatedStats
```

<a id="sym-979432"></a>

## UE::Insights::TimingProfiler::FTimerNode::GetAggregatedStats

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/TimerNode.h, строка 128 · function

```
TraceServices::FTimingProfilerAggregatedStats & UE::Insights::TimingProfiler::FTimerNode::GetAggregatedStats()
```

Границы Ctags · строки 128–128

```
128 Возвращает AggregatedStats
```

<a id="sym-979433"></a>

## UE::Insights::TimingProfiler::FTimerNode::ResetAggregatedStats

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/TimerNode.h, строка 130 · prototype

```
void UE::Insights::TimingProfiler::FTimerNode::ResetAggregatedStats()
```

[Разбор связанной реализации](symbols-0980.md#sym-979416)

<a id="sym-979434"></a>

## UE::Insights::TimingProfiler::FTimerNode::SetAggregatedStats

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/TimerNode.h, строка 131 · prototype

```
void UE::Insights::TimingProfiler::FTimerNode::SetAggregatedStats(const TraceServices::FTimingProfilerAggregatedStats & AggregatedStats)
```

[Разбор связанной реализации](symbols-0980.md#sym-979417)

<a id="sym-979435"></a>

## UE::Insights::TimingProfiler::FTimerNode::IsHotPath

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/TimerNode.h, строка 133 · function

```
bool UE::Insights::TimingProfiler::FTimerNode::IsHotPath() const
```

AST · строки 133–133

```
133 Возвращает bIsHotPath
```

<a id="sym-979436"></a>

## UE::Insights::TimingProfiler::FTimerNode::SetIsHotPath

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/TimerNode.h, строка 134 · function

```
void UE::Insights::TimingProfiler::FTimerNode::SetIsHotPath(bool bOnOff)
```

Выполняет присваивание bIsHotPath из bOnOff. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 134–134

```
134 Записывает в bIsHotPath значение bOnOff
```

<a id="sym-979437"></a>

## UE::Insights::TimingProfiler::FTimerNode::GetSourceFileAndLine

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/TimerNode.h, строка 136 · prototype

```
bool UE::Insights::TimingProfiler::FTimerNode::GetSourceFileAndLine(FString & OutFile,uint32 & OutLine) const
```

[Разбор связанной реализации](symbols-0980.md#sym-979418)

<a id="sym-979438"></a>

## UE::Insights::TimingProfiler::TimerNodeTypeHelper::ToText

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/TimerNodeHelper.cpp, строка 17 · function

```
FText UE::Insights::TimingProfiler::TimerNodeTypeHelper::ToText(const ETimerNodeType NodeType)
```

AST · строки 17–29

```
19 Операция — static_assert(static_cast<int>(ETimerNodeType::InvalidOrMax) == 5, "Not all cases are handled in switch below!?");
20 Выбор ветви — switch (NodeType)
22   Ветка ETimerNodeType::GpuScope
22     Возвращает LOCTEXT("Timer_Name_GpuScope", "GPU")
23   Ветка ETimerNodeType::VerseSampling
23     Возвращает LOCTEXT("Timer_Name_VerseSampling", "Verse")
24   Ветка ETimerNodeType::CpuScope
24     Возвращает LOCTEXT("Timer_Name_CpuScope", "CPU")
25   Ветка ETimerNodeType::CpuSampling
25     Возвращает LOCTEXT("Timer_Name_CpuSampling", "Sampling")
26   Ветка ETimerNodeType::Group
26     Возвращает LOCTEXT("Timer_Name_Group", "Group")
27   Ветка default
27     Возвращает LOCTEXT("InvalidOrMax", "InvalidOrMax")
```

<a id="sym-979439"></a>

## UE::Insights::TimingProfiler::TimerNodeTypeHelper::ToDescription

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/TimerNodeHelper.cpp, строка 33 · function

```
FText UE::Insights::TimingProfiler::TimerNodeTypeHelper::ToDescription(const ETimerNodeType NodeType)
```

AST · строки 33–45

```
35 Операция — static_assert(static_cast<int>(ETimerNodeType::InvalidOrMax) == 5, "Not all cases are handled in switch below!?");
36 Выбор ветви — switch (NodeType)
38   Ветка ETimerNodeType::GpuScope
38     Возвращает LOCTEXT("Timer_Desc_GpuScope", "GPU Scope timer")
39   Ветка ETimerNodeType::VerseSampling
39     Возвращает LOCTEXT("Timer_Desc_VerseSampling", "Verse Sampling timer")
40   Ветка ETimerNodeType::CpuScope
40     Возвращает LOCTEXT("Timer_Desc_CpuScope", "CPU Scope timer")
41   Ветка ETimerNodeType::CpuSampling
41     Возвращает LOCTEXT("Timer_Desc_CpuSampling", "CPU Sampling timer")
42   Ветка ETimerNodeType::Group
42     Возвращает LOCTEXT("Timer_Desc_Group", "Group timer node")
43   Ветка default
43     Возвращает LOCTEXT("InvalidOrMax", "InvalidOrMax")
```

<a id="sym-979440"></a>

## UE::Insights::TimingProfiler::TimerNodeTypeHelper::GetIconForGroup

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/TimerNodeHelper.cpp, строка 49 · function

```
const FSlateBrush * UE::Insights::TimingProfiler::TimerNodeTypeHelper::GetIconForGroup()
```

Возвращает результат FInsightsStyle::GetBrush с аргументами "Icons.Group.TreeItem". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 49–52

```
51 Возвращает FInsightsStyle::GetBrush("Icons.Group.TreeItem")
```

<a id="sym-979441"></a>

## UE::Insights::TimingProfiler::TimerNodeTypeHelper::GetIconForTimerNodeType

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/TimerNodeHelper.cpp, строка 56 · function

```
const FSlateBrush * UE::Insights::TimingProfiler::TimerNodeTypeHelper::GetIconForTimerNodeType(const ETimerNodeType NodeType)
```

AST · строки 56–68

```
58 Операция — static_assert(static_cast<int>(ETimerNodeType::InvalidOrMax) == 5, "Not all cases are handled in switch below!?");
59 Выбор ветви — switch (NodeType)
61   Ветка ETimerNodeType::GpuScope
61     Возвращает FInsightsStyle::GetBrush("Icons.GpuTimer.TreeItem")
62   Ветка ETimerNodeType::VerseSampling
62     Возвращает FInsightsStyle::GetBrush("Icons.CpuTimer.TreeItem")
63   Ветка ETimerNodeType::CpuScope
63     Возвращает FInsightsStyle::GetBrush("Icons.CpuTimer.TreeItem")
64   Ветка ETimerNodeType::CpuSampling
64     Возвращает FInsightsStyle::GetBrush("Icons.CpuTimer.TreeItem")
65   Ветка ETimerNodeType::Group
65     Возвращает FInsightsStyle::GetBrush("Icons.Group.TreeItem")
66   Ветка default
66     Возвращает nullptr
```

<a id="sym-979442"></a>

## UE::Insights::TimingProfiler::TimerNodeGroupingHelper::ToText

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/TimerNodeHelper.cpp, строка 74 · function

```
FText UE::Insights::TimingProfiler::TimerNodeGroupingHelper::ToText(const ETimerGroupingMode GroupingMode)
```

AST · строки 74–88

```
76 Операция — static_assert(static_cast<int>(ETimerGroupingMode::InvalidOrMax) == 7, "Not all cases are handled in switch below!?");
77 Выбор ветви — switch (GroupingMode)
79   Ветка ETimerGroupingMode::Flat
79     Возвращает LOCTEXT("Grouping_Name_Flat", "Flat")
80   Ветка ETimerGroupingMode::ByName
80     Возвращает LOCTEXT("Grouping_Name_ByName", "Timer Name")
81   Ветка ETimerGroupingMode::ByMetaGroupName
81     Возвращает LOCTEXT("Grouping_Name_MetaGroupName", "Meta Group Name")
82   Ветка ETimerGroupingMode::ByType
82     Возвращает LOCTEXT("Grouping_Name_Type", "Timer Type")
83   Ветка ETimerGroupingMode::ByInstanceCount
83     Возвращает LOCTEXT("Grouping_Name_InstanceCount", "Instance Count")
84   Ветка ETimerGroupingMode::ByTotalInclusiveTime
84     Возвращает LOCTEXT("Grouping_Name_TotalInclusiveTime", "Total Inclusive Time")
85   Ветка ETimerGroupingMode::ByTotalExclusiveTime
85     Возвращает LOCTEXT("Grouping_Name_TotalExclusiveTime", "Total Exclusive Time")
86   Ветка default
86     Возвращает LOCTEXT("InvalidOrMax", "InvalidOrMax")
```

<a id="sym-979443"></a>

## UE::Insights::TimingProfiler::TimerNodeGroupingHelper::ToDescription

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/TimerNodeHelper.cpp, строка 92 · function

```
FText UE::Insights::TimingProfiler::TimerNodeGroupingHelper::ToDescription(const ETimerGroupingMode GroupingMode)
```

AST · строки 92–106

```
94 Операция — static_assert(static_cast<int>(ETimerGroupingMode::InvalidOrMax) == 7, "Not all cases are handled in switch below!?");
95 Выбор ветви — switch (GroupingMode)
97   Ветка ETimerGroupingMode::Flat
97     Возвращает LOCTEXT("Grouping_Desc_Flat", "Creates a single group. Includes all timers.")
98   Ветка ETimerGroupingMode::ByName
98     Возвращает LOCTEXT("Grouping_Desc_ByName", "Creates one group for one letter.")
99   Ветка ETimerGroupingMode::ByMetaGroupName
99     Возвращает LOCTEXT("Grouping_Desc_MetaGroupName", "Creates groups based on metadata group names of timers.")
100   Ветка ETimerGroupingMode::ByType
100     Возвращает LOCTEXT("Grouping_Desc_Type", "Creates one group for each timer type.")
101   Ветка ETimerGroupingMode::ByInstanceCount
101     Возвращает LOCTEXT("Grouping_Desc_InstanceCount", "Creates one group for each logarithmic range ie. 0, [1 .. 10), [10 .. 100), [100 .. 1K), etc.")
102   Ветка ETimerGroupingMode::ByTotalInclusiveTime
102     Возвращает LOCTEXT("Grouping_Desc_TotalInclusiveTime", "Creates one group for each logarithmic range ie. 0.001 - 0.01, 0.01 - 0.1, 0.1 - 1.0, 1.0 - 10.0 etc")
103   Ветка ETimerGroupingMode::ByTotalExclusiveTime
103     Возвращает LOCTEXT("Grouping_Desc_TotalExclusiveTime", "Creates one group for each logarithmic range ie. 0.001 - 0.01, 0.01 - 0.1, 0.1 - 1.0, 1.0 - 10.0 etc")
104   Ветка default
104     Возвращает LOCTEXT("InvalidOrMax", "InvalidOrMax")
```

<a id="sym-979444"></a>

## UE::Insights::TimingProfiler::TimerNodeTypeHelper::ToText

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/TimerNodeHelper.h, строка 26 · prototype

```
FText UE::Insights::TimingProfiler::TimerNodeTypeHelper::ToText(const ETimerNodeType Type)
```

[Разбор связанной реализации](symbols-0980.md#sym-979438)

Комментарий исходника

```
@param Type - The value to get the text for.

@return text representation of the specified ETimerNodeType value.
```

<a id="sym-979445"></a>

## UE::Insights::TimingProfiler::TimerNodeTypeHelper::ToDescription

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/TimerNodeHelper.h, строка 33 · prototype

```
FText UE::Insights::TimingProfiler::TimerNodeTypeHelper::ToDescription(const ETimerNodeType Type)
```

[Разбор связанной реализации](symbols-0980.md#sym-979439)

Комментарий исходника

```
@param Type - The value to get the text for.

@return text representation with more detailed explanation of the specified ETimerNodeType value.
```

<a id="sym-979446"></a>

## UE::Insights::TimingProfiler::TimerNodeTypeHelper::GetIconForGroup

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/TimerNodeHelper.h, строка 35 · prototype

```
const FSlateBrush * UE::Insights::TimingProfiler::TimerNodeTypeHelper::GetIconForGroup()
```

[Разбор связанной реализации](symbols-0980.md#sym-979440)

<a id="sym-979447"></a>

## UE::Insights::TimingProfiler::TimerNodeTypeHelper::GetIconForTimerNodeType

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/TimerNodeHelper.h, строка 36 · prototype

```
const FSlateBrush * UE::Insights::TimingProfiler::TimerNodeTypeHelper::GetIconForTimerNodeType(const ETimerNodeType Type)
```

[Разбор связанной реализации](symbols-0980.md#sym-979441)

<a id="sym-979448"></a>

## UE::Insights::TimingProfiler::TimerNodeGroupingHelper::ToText

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/TimerNodeHelper.h, строка 49 · prototype

```
FText UE::Insights::TimingProfiler::TimerNodeGroupingHelper::ToText(const ETimerGroupingMode TimerGroupingMode)
```

[Разбор связанной реализации](symbols-0980.md#sym-979442)

Комментарий исходника

```
@param TimerGroupingMode - The value to get the text for.

@return text representation of the specified ETimerGroupingMode value.
```

<a id="sym-979449"></a>

## UE::Insights::TimingProfiler::TimerNodeGroupingHelper::ToDescription

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/TimerNodeHelper.h, строка 56 · prototype

```
FText UE::Insights::TimingProfiler::TimerNodeGroupingHelper::ToDescription(const ETimerGroupingMode TimerGroupingMode)
```

[Разбор связанной реализации](symbols-0980.md#sym-979443)

Комментарий исходника

```
@param TimerGroupingMode - The value to get the text for.

@return text representation with more detailed explanation of the specified ETimerGroupingMode value.
```

<a id="sym-979450"></a>

## UE::Insights::TimingProfiler::FTimersViewColumnFactory::CreateTimersViewColumns

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/TimersViewColumnFactory.cpp, строка 54 · function

```
void UE::Insights::TimingProfiler::FTimersViewColumnFactory::CreateTimersViewColumns(TArray<TSharedRef<FTableColumn>> & Columns)
```

AST · строки 54–77

```
56 Вызывает Columns.Reset()
58 Вызывает Columns.Add(CreateNameColumn())
59 Вызывает Columns.Add(CreateIdColumn())
60 Вызывает Columns.Add(CreateMetaGroupNameColumn())
61 Вызывает Columns.Add(CreateTypeColumn())
62 Вызывает Columns.Add(CreateInstanceCountColumn())
63 Вызывает Columns.Add(CreateAverageInstanceCountColumn())
65 Вызывает Columns.Add(CreateTotalInclusiveTimeColumn())
66 Вызывает Columns.Add(CreateMaxInclusiveTimeColumn())
67 Вызывает Columns.Add(CreateAverageInclusiveTimeColumn())
68 Вызывает Columns.Add(CreateMedianInclusiveTimeColumn())
69 Вызывает Columns.Add(CreateMinInclusiveTimeColumn())
71 Вызывает Columns.Add(CreateTotalExclusiveTimeColumn())
72 Вызывает Columns.Add(CreatePercentageExclusiveInclusiveTimeColumn())
73 Вызывает Columns.Add(CreateMaxExclusiveTimeColumn())
74 Вызывает Columns.Add(CreateAverageExclusiveTimeColumn())
75 Вызывает Columns.Add(CreateMedianExclusiveTimeColumn())
76 Вызывает Columns.Add(CreateMinExclusiveTimeColumn())
```

<a id="sym-979451"></a>

## UE::Insights::TimingProfiler::FTimersViewColumnFactory::CreateCallersViewColumns

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/TimersViewColumnFactory.cpp, строка 81 · function

```
void UE::Insights::TimingProfiler::FTimersViewColumnFactory::CreateCallersViewColumns(TArray<TSharedRef<FTableColumn>> & Columns)
```

AST · строки 81–97

```
83 Вызывает Columns.Reset()
85 Вызывает Columns.Add(CreateNameColumn())
86 Вызывает Columns.Add(CreateIdColumn())
87 Вызывает Columns.Add(CreateTypeColumn())
88 Вызывает Columns.Add(CreateInstanceCountColumn())
89 Вызывает Columns.Add(CreateChildInstanceCountColumn())
90 Вызывает Columns.Add(CreateTotalInclusiveTimeColumn())
91 Вызывает Columns.Add(CreateParentPercentageInclusiveTimeColumn())
92 Вызывает Columns.Add(CreateRootPercentageInclusiveTimeColumn())
93 Вызывает Columns.Add(CreateAverageInclusiveTimeColumn())
94 Вызывает Columns.Add(CreateTotalExclusiveTimeColumn())
95 Вызывает Columns.Add(CreatePercentageExclusiveInclusiveTimeColumn())
96 Вызывает Columns.Add(CreateAverageExclusiveTimeColumn())
```

<a id="sym-979452"></a>

## UE::Insights::TimingProfiler::FTimersViewColumnFactory::CreateCalleesViewColumns

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/TimersViewColumnFactory.cpp, строка 101 · function

```
void UE::Insights::TimingProfiler::FTimersViewColumnFactory::CreateCalleesViewColumns(TArray<TSharedRef<FTableColumn>> & Columns)
```

AST · строки 101–117

```
103 Вызывает Columns.Reset()
105 Вызывает Columns.Add(CreateNameColumn())
106 Вызывает Columns.Add(CreateIdColumn())
107 Вызывает Columns.Add(CreateTypeColumn())
108 Вызывает Columns.Add(CreateInstanceCountColumn())
109 Вызывает Columns.Add(CreateChildInstanceCountColumn())
110 Вызывает Columns.Add(CreateTotalInclusiveTimeColumn())
111 Вызывает Columns.Add(CreateParentPercentageInclusiveTimeColumn())
112 Вызывает Columns.Add(CreateRootPercentageInclusiveTimeColumn())
113 Вызывает Columns.Add(CreateAverageInclusiveTimeColumn())
114 Вызывает Columns.Add(CreateTotalExclusiveTimeColumn())
115 Вызывает Columns.Add(CreatePercentageExclusiveInclusiveTimeColumn())
116 Вызывает Columns.Add(CreateAverageExclusiveTimeColumn())
```

<a id="sym-979453"></a>

## UE::Insights::TimingProfiler::FTimersViewColumnFactory::CreateNameColumn

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/TimersViewColumnFactory.cpp, строка 121 · function

```
TSharedRef<FTableColumn> UE::Insights::TimingProfiler::FTimersViewColumnFactory::CreateNameColumn()
```

AST · строки 121–154

```
123 Объявляет — TSharedRef<FTimersTableColumn> ColumnRef = MakeShared<FTimersTableColumn>(FTimersViewColumns::NameColumnID);
124 Объявляет — FTimersTableColumn& Column = *ColumnRef;
126 Вызывает Column.SetShortName(LOCTEXT("Name_ColumnName", "Name"))
127 Вызывает Column.SetTitleName(LOCTEXT("Name_ColumnTitle", "Timer or Group Name"))
129 Объявляет — FText Description = LOCTEXT("Name_ColumnDesc", "Name of timer or group");
130 Вызывает Column.SetDescription(ETimerAggregationMode::Instance, Description)
131 Вызывает Column.SetDescription(ETimerAggregationMode::GameFrame, Description)
132 Вызывает Column.SetDescription(ETimerAggregationMode::RenderingFrame, Description)
134 Вызывает Column.SetFlags(ETableColumnFlags::ShouldBeVisible | ETableColumnFlags::CanBeFiltered | ETableColumnFlags::IsHierarchy)
138 Вызывает Column.SetHorizontalAlignment(HAlign_Left)
139 Вызывает Column.SetInitialWidth(246.0f)
140 Вызывает Column.SetMinWidth(42.0f)
142 Вызывает Column.SetDataType(ETableCellDataType::Text)
144 Объявляет — TSharedRef<ITableCellValueGetter> Getter = MakeShared<FDisplayNameValueGetter>();
145 Вызывает Column.SetValueGetter(Getter)
147 Объявляет — TSharedRef<ITableCellValueFormatter> Formatter = MakeShared<FTextValueFormatter>();
148 Вызывает Column.SetValueFormatter(Formatter)
150 Объявляет — TSharedRef<ITableCellValueSorter> Sorter = MakeShared<FSorterByName>(ColumnRef);
151 Вызывает Column.SetValueSorter(Sorter)
153 Возвращает ColumnRef
```

<a id="sym-979454"></a>

## UE::Insights::TimingProfiler::FTimersViewColumnFactory::CreateIdColumn

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/TimersViewColumnFactory.cpp, строка 158 · function

```
TSharedRef<FTableColumn> UE::Insights::TimingProfiler::FTimersViewColumnFactory::CreateIdColumn()
```

AST · строки 158–209

```
160 Объявляет — TSharedRef<FTimersTableColumn> ColumnRef = MakeShared<FTimersTableColumn>(FTimersViewColumns::IdColumnID);
161 Объявляет — FTimersTableColumn& Column = *ColumnRef;
163 Вызывает Column.SetShortName(LOCTEXT("Id_ColumnName", "Id"))
164 Вызывает Column.SetTitleName(LOCTEXT("Id_ColumnTitle", "Timer Id"))
166 Объявляет — FText Description = LOCTEXT("Id_ColumnDesc", "Temporary index/id assigned to timers during analysis");
167 Вызывает Column.SetDescription(ETimerAggregationMode::Instance, Description)
168 Вызывает Column.SetDescription(ETimerAggregationMode::GameFrame, Description)
169 Вызывает Column.SetDescription(ETimerAggregationMode::RenderingFrame, Description)
171 Вызывает Column.SetFlags(ETableColumnFlags::CanBeHidden | ETableColumnFlags::CanBeFiltered)
174 Вызывает Column.SetHorizontalAlignment(HAlign_Right)
175 Вызывает Column.SetInitialWidth(60.0f)
177 Вызывает Column.SetDataType(ETableCellDataType::Int64)
179 Операция — class FIdValueGetter : public FTableCellValueGetter { public: virtual const TOptional<FTableCellValue> GetValue(const FTableColumn& Column, const FBaseTreeNode& Node) const { ensure(Column.GetId() == FTimersViewColumns::IdColumnID); const FTimerNode& TimerNode = static_cast<const FTimerNode&>(Node); const uint32 TimerId = TimerNode.GetTimerId(); if (TimerId != FTimerNode::InvalidTimerId) { return TOptional<FTableCellValue>(FTableCellValue(static_cast<int64>(TimerId))); } else { return TOptional<FTableCellValue>(); } } }
198 Объявляет — TSharedRef<ITableCellValueGetter> Getter = MakeShared<FIdValueGetter>();
199 Вызывает Column.SetValueGetter(Getter)
201 Объявляет — TSharedRef<ITableCellValueFormatter> Formatter = MakeShared<FInt64ValueFormatterAsNumber>();
202 Вызывает Column.SetValueFormatter(Formatter)
204 Объявляет — TSharedRef<ITableCellValueSorter> Sorter = MakeShared<FSorterByInt64Value>(ColumnRef);
205 Вызывает Column.SetValueSorter(Sorter)
206 Вызывает Column.SetInitialSortMode(EColumnSortMode::Ascending)
208 Возвращает ColumnRef
```

<a id="sym-979455"></a>

## UE::Insights::TimingProfiler::FTimersViewColumnFactory::CreateIdColumn::FIdValueGetter::GetValue

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/TimersViewColumnFactory.cpp, строка 182 · function

```
const TOptional<FTableCellValue> UE::Insights::TimingProfiler::FTimersViewColumnFactory::CreateIdColumn::FIdValueGetter::GetValue(const FTableColumn & Column,const FBaseTreeNode & Node) const
```

AST · строки 182–195

```
184 Вызывает ensure(Column.GetId() == FTimersViewColumns::IdColumnID)
185 Объявляет — const FTimerNode& TimerNode = static_cast<const FTimerNode&>(Node);
186 Объявляет — const uint32 TimerId = TimerNode.GetTimerId();
187 Если (TimerId != FTimerNode::InvalidTimerId)
189   Возвращает TOptional<FTableCellValue>(FTableCellValue(static_cast<int64>(TimerId)))
191 Иначе
193   Возвращает TOptional<FTableCellValue>()
```

<a id="sym-979456"></a>

## UE::Insights::TimingProfiler::FTimersViewColumnFactory::CreateMetaGroupNameColumn

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/TimersViewColumnFactory.cpp, строка 213 · function

```
TSharedRef<FTableColumn> UE::Insights::TimingProfiler::FTimersViewColumnFactory::CreateMetaGroupNameColumn()
```

AST · строки 213–256

```
215 Объявляет — TSharedRef<FTimersTableColumn> ColumnRef = MakeShared<FTimersTableColumn>(FTimersViewColumns::MetaGroupNameColumnID);
216 Объявляет — FTimersTableColumn& Column = *ColumnRef;
218 Вызывает Column.SetShortName(LOCTEXT("MetaGroupName_ColumnName", "Meta Group"))
219 Вызывает Column.SetTitleName(LOCTEXT("MetaGroupName_ColumnTitle", "Meta Group Name"))
221 Объявляет — FText Description = LOCTEXT("MetaGroupName_ColumnDesc", "Name of the meta group");
222 Вызывает Column.SetDescription(ETimerAggregationMode::Instance, Description)
223 Вызывает Column.SetDescription(ETimerAggregationMode::GameFrame, Description)
224 Вызывает Column.SetDescription(ETimerAggregationMode::RenderingFrame, Description)
226 Вызывает Column.SetFlags(ETableColumnFlags::CanBeHidden | //ETableColumnFlags::ShouldBeVisible | ETableColumnFlags::CanBeFiltered)
230 Вызывает Column.SetHorizontalAlignment(HAlign_Left)
231 Вызывает Column.SetInitialWidth(100.0f)
233 Вызывает Column.SetDataType(ETableCellDataType::Text)
235 Операция — class FMetaGroupNameValueGetter : public FTableCellValueGetter { public: virtual const TOptional<FTableCellValue> GetValue(const FTableColumn& Column, const FBaseTreeNode& Node) const { ensure(Column.GetId() == FTimersViewColumns::MetaGroupNameColumnID); const FTimerNode& TimerNode = static_cast<const FTimerNode&>(Node); return TOptional<FTableCellValue>(FTableCellValue(FText::FromName(TimerNode.GetMetaGroupName()))); } }
246 Объявляет — TSharedRef<ITableCellValueGetter> Getter = MakeShared<FMetaGroupNameValueGetter>();
247 Вызывает Column.SetValueGetter(Getter)
249 Объявляет — TSharedRef<ITableCellValueFormatter> Formatter = MakeShared<FTextValueFormatter>();
250 Вызывает Column.SetValueFormatter(Formatter)
252 Объявляет — TSharedRef<ITableCellValueSorter> Sorter = MakeShared<FSorterByTextValue>(ColumnRef);
253 Вызывает Column.SetValueSorter(Sorter)
255 Возвращает ColumnRef
```

<a id="sym-979457"></a>

## UE::Insights::TimingProfiler::FTimersViewColumnFactory::CreateMetaGroupNameColumn::FMetaGroupNameValueGetter::GetValue

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/TimersViewColumnFactory.cpp, строка 238 · function

```
const TOptional<FTableCellValue> UE::Insights::TimingProfiler::FTimersViewColumnFactory::CreateMetaGroupNameColumn::FMetaGroupNameValueGetter::GetValue(const FTableColumn & Column,const FBaseTreeNode & Node) const
```

AST · строки 238–243

```
240 Вызывает ensure(Column.GetId() == FTimersViewColumns::MetaGroupNameColumnID)
241 Объявляет — const FTimerNode& TimerNode = static_cast<const FTimerNode&>(Node);
242 Возвращает TOptional<FTableCellValue>(FTableCellValue(FText::FromName(TimerNode.GetMetaGroupName())))
```

<a id="sym-979458"></a>

## UE::Insights::TimingProfiler::FTimersViewColumnFactory::CreateTypeColumn

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/TimersViewColumnFactory.cpp, строка 260 · function

```
TSharedRef<FTableColumn> UE::Insights::TimingProfiler::FTimersViewColumnFactory::CreateTypeColumn()
```

AST · строки 260–304

```
262 Объявляет — TSharedRef<FTimersTableColumn> ColumnRef = MakeShared<FTimersTableColumn>(FTimersViewColumns::TypeColumnID);
263 Объявляет — FTimersTableColumn& Column = *ColumnRef;
265 Вызывает Column.SetShortName(LOCTEXT("Type_ColumnName", "Type"))
266 Вызывает Column.SetTitleName(LOCTEXT("Type_ColumnTitle", "Type"))
268 Объявляет — FText Description = LOCTEXT("Type_ColumnDesc", "Type of timer or group");
269 Вызывает Column.SetDescription(ETimerAggregationMode::Instance, Description)
270 Вызывает Column.SetDescription(ETimerAggregationMode::GameFrame, Description)
271 Вызывает Column.SetDescription(ETimerAggregationMode::RenderingFrame, Description)
273 Вызывает Column.SetFlags(ETableColumnFlags::CanBeHidden | //ETableColumnFlags::ShouldBeVisible | ETableColumnFlags::CanBeFiltered)
277 Вызывает Column.SetHorizontalAlignment(HAlign_Left)
278 Вызывает Column.SetInitialWidth(60.0f)
280 Вызывает Column.SetDataType(ETableCellDataType::Text)
282 Операция — class FTimerTypeValueGetter : public FTableCellValueGetter { public: virtual const TOptional<FTableCellValue> GetValue(const FTableColumn& Column, const FBaseTreeNode& Node) const { ensure(Column.GetId() == FTimersViewColumns::TypeColumnID); const FTimerNode& TimerNode = static_cast<const FTimerNode&>(Node); return TOptional<FTableCellValue>(FTableCellValue(TimerNodeTypeHelper::ToText(TimerNode.GetType()))); } }
293 Объявляет — TSharedRef<ITableCellValueGetter> Getter = MakeShared<FTimerTypeValueGetter>();
294 Вызывает Column.SetValueGetter(Getter)
296 Объявляет — TSharedRef<ITableCellValueFormatter> Formatter = MakeShared<FTextValueFormatter>();
297 Вызывает Column.SetValueFormatter(Formatter)
300 Объявляет — TSharedRef<ITableCellValueSorter> Sorter = MakeShared<FTimerNodeSortingByTimerType>(ColumnRef);
301 Вызывает Column.SetValueSorter(Sorter)
303 Возвращает ColumnRef
```

<a id="sym-979459"></a>

## UE::Insights::TimingProfiler::FTimersViewColumnFactory::CreateTypeColumn::FTimerTypeValueGetter::GetValue

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/TimersViewColumnFactory.cpp, строка 285 · function

```
const TOptional<FTableCellValue> UE::Insights::TimingProfiler::FTimersViewColumnFactory::CreateTypeColumn::FTimerTypeValueGetter::GetValue(const FTableColumn & Column,const FBaseTreeNode & Node) const
```

AST · строки 285–290

```
287 Вызывает ensure(Column.GetId() == FTimersViewColumns::TypeColumnID)
288 Объявляет — const FTimerNode& TimerNode = static_cast<const FTimerNode&>(Node);
289 Возвращает TOptional<FTableCellValue>(FTableCellValue(TimerNodeTypeHelper::ToText(TimerNode.GetType())))
```

<a id="sym-979460"></a>

## UE::Insights::TimingProfiler::FTimersViewColumnFactory::CreateInstanceCountColumn

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/TimersViewColumnFactory.cpp, строка 308 · function

```
TSharedRef<FTableColumn> UE::Insights::TimingProfiler::FTimersViewColumnFactory::CreateInstanceCountColumn()
```

AST · строки 308–353

```
310 Объявляет — TSharedRef<FTimersTableColumn> ColumnRef = MakeShared<FTimersTableColumn>(FTimersViewColumns::InstanceCountColumnID);
311 Объявляет — FTimersTableColumn& Column = *ColumnRef;
313 Вызывает Column.SetShortName(LOCTEXT("InstanceCount_ColumnName", "Count"))
314 Вызывает Column.SetTitleName(LOCTEXT("InstanceCount_ColumnTitle", "Instance Count"))
316 Объявляет — FText Description = LOCTEXT("InstanceCount_ColumnDesc", "Number of timing event instances of the selected timer");
317 Вызывает Column.SetDescription(ETimerAggregationMode::Instance, Description)
318 Вызывает Column.SetDescription(ETimerAggregationMode::GameFrame, Description)
319 Вызывает Column.SetDescription(ETimerAggregationMode::RenderingFrame, Description)
321 Вызывает Column.SetFlags(ETableColumnFlags::CanBeHidden | ETableColumnFlags::ShouldBeVisible | ETableColumnFlags::CanBeFiltered)
325 Вызывает Column.SetHorizontalAlignment(HAlign_Right)
326 Вызывает Column.SetInitialWidth(60.0f)
328 Вызывает Column.SetDataType(ETableCellDataType::Int64)
330 Операция — class FInstanceCountValueGetter : public FTableCellValueGetter { public: virtual const TOptional<FTableCellValue> GetValue(const FTableColumn& Column, const FBaseTreeNode& Node) const { ensure(Column.GetId() == FTimersViewColumns::InstanceCountColumnID); const FTimerNode& TimerNode = static_cast<const FTimerNode&>(Node); return TOptional<FTableCellValue>(FTableCellValue(static_cast<int64>(TimerNode.GetAggregatedStats().InstanceCount))); } }
341 Объявляет — TSharedRef<ITableCellValueGetter> Getter = MakeShared<FInstanceCountValueGetter>();
342 Вызывает Column.SetValueGetter(Getter)
344 Объявляет — TSharedRef<ITableCellValueFormatter> Formatter = MakeShared<FInt64ValueFormatterAsNumber>();
345 Вызывает Column.SetValueFormatter(Formatter)
348 Объявляет — TSharedRef<ITableCellValueSorter> Sorter = MakeShared<FTimerNodeSortingByInstanceCount>(ColumnRef);
349 Вызывает Column.SetValueSorter(Sorter)
350 Вызывает Column.SetInitialSortMode(EColumnSortMode::Descending)
352 Возвращает ColumnRef
```

<a id="sym-979461"></a>

## UE::Insights::TimingProfiler::FTimersViewColumnFactory::CreateInstanceCountColumn::FInstanceCountValueGetter::GetValue

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/TimersViewColumnFactory.cpp, строка 333 · function

```
const TOptional<FTableCellValue> UE::Insights::TimingProfiler::FTimersViewColumnFactory::CreateInstanceCountColumn::FInstanceCountValueGetter::GetValue(const FTableColumn & Column,const FBaseTreeNode & Node) const
```

AST · строки 333–338

```
335 Вызывает ensure(Column.GetId() == FTimersViewColumns::InstanceCountColumnID)
336 Объявляет — const FTimerNode& TimerNode = static_cast<const FTimerNode&>(Node);
337 Возвращает TOptional<FTableCellValue>(FTableCellValue(static_cast<int64>(TimerNode.GetAggregatedStats().InstanceCount)))
```

<a id="sym-979462"></a>

## UE::Insights::TimingProfiler::FTimersViewColumnFactory::CreateChildInstanceCountColumn

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/TimersViewColumnFactory.cpp, строка 357 · function

```
TSharedRef<FTableColumn> UE::Insights::TimingProfiler::FTimersViewColumnFactory::CreateChildInstanceCountColumn()
```

AST · строки 357–405

```
359 Объявляет — TSharedRef<FTimersTableColumn> ColumnRef = MakeShared<FTimersTableColumn>(FTimersViewColumns::ChildInstanceCountColumnID);
360 Объявляет — FTimersTableColumn& Column = *ColumnRef;
362 Вызывает Column.SetShortName(LOCTEXT("ChildInstanceCount_ColumnName", "Child Count"))
363 Вызывает Column.SetTitleName(LOCTEXT("ChildInstanceCount_ColumnTitle", "Child Instance Count"))
365 Объявляет — FText Description = LOCTEXT("ChildInstanceCount_ColumnDesc", "Total number of timing event instances of the child timers (callers or callees)");
366 Вызывает Column.SetDescription(ETimerAggregationMode::Instance, Description)
367 Вызывает Column.SetDescription(ETimerAggregationMode::GameFrame, Description)
368 Вызывает Column.SetDescription(ETimerAggregationMode::RenderingFrame, Description)
370 Вызывает Column.SetFlags(ETableColumnFlags::CanBeHidden | ETableColumnFlags::CanBeFiltered)
372 Вызывает Column.SetHorizontalAlignment(HAlign_Right)
373 Вызывает Column.SetInitialWidth(60.0f)
375 Вызывает Column.SetDataType(ETableCellDataType::Int64)
377 Операция — class FInstanceCountValueGetter : public FTableCellValueGetter { public: virtual const TOptional<FTableCellValue> GetValue(const FTableColumn& Column, const FBaseTreeNode& Node) const { ensure(Column.GetId() == FTimersViewColumns::ChildInstanceCountColumnID); const FTimerNode& TimerNode = static_cast<const FTimerNode&>(Node); int64 TotalChildInstanceCount = 0; for (const auto& ChildNode : TimerNode.GetChildren()) { TotalChildInstanceCount += ChildNode->As<FTimerNode>().GetAggregatedStats().InstanceCount; } return TOptional<FTableCellValue>(FTableCellValue(TotalChildInstanceCount)); } }
393 Объявляет — TSharedRef<ITableCellValueGetter> Getter = MakeShared<FInstanceCountValueGetter>();
394 Вызывает Column.SetValueGetter(Getter)
396 Объявляет — TSharedRef<ITableCellValueFormatter> Formatter = MakeShared<FInt64ValueFormatterAsNumber>();
397 Вызывает Column.SetValueFormatter(Formatter)
400 Объявляет — TSharedRef<ITableCellValueSorter> Sorter = MakeShared<FTimerNodeSortingByInstanceCount>(ColumnRef);
401 Вызывает Column.SetValueSorter(Sorter)
402 Вызывает Column.SetInitialSortMode(EColumnSortMode::Descending)
404 Возвращает ColumnRef
```

<a id="sym-979463"></a>

## UE::Insights::TimingProfiler::FTimersViewColumnFactory::CreateChildInstanceCountColumn::FInstanceCountValueGetter::GetValue

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/TimersViewColumnFactory.cpp, строка 380 · function

```
const TOptional<FTableCellValue> UE::Insights::TimingProfiler::FTimersViewColumnFactory::CreateChildInstanceCountColumn::FInstanceCountValueGetter::GetValue(const FTableColumn & Column,const FBaseTreeNode & Node) const
```

AST · строки 380–390

```
382 Вызывает ensure(Column.GetId() == FTimersViewColumns::ChildInstanceCountColumnID)
383 Объявляет — const FTimerNode& TimerNode = static_cast<const FTimerNode&>(Node);
384 Объявляет — int64 TotalChildInstanceCount = 0;
385 Перебор — for (const auto& ChildNode : TimerNode.GetChildren())
387   Обновляет TotalChildInstanceCount операцией += с ChildNode->As<FTimerNode>().GetAggregatedStats().InstanceCount
389 Возвращает TOptional<FTableCellValue>(FTableCellValue(TotalChildInstanceCount))
```

<a id="sym-979464"></a>

## UE::Insights::TimingProfiler::FTimersViewColumnFactory::CreateAverageInstanceCountColumn

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/TimersViewColumnFactory.cpp, строка 409 · function

```
TSharedRef<FTableColumn> UE::Insights::TimingProfiler::FTimersViewColumnFactory::CreateAverageInstanceCountColumn()
```

AST · строки 409–460

```
411 Объявляет — TSharedRef<FTimersTableColumn> ColumnRef = MakeShared<FTimersTableColumn>(FTimersViewColumns::AverageInstanceCountColumnID);
412 Объявляет — FTimersTableColumn& Column = *ColumnRef;
414 Вызывает Column.SetShortName(LOCTEXT("AverageInstanceCount_ColumnName", "C.Avg"))
415 Вызывает Column.SetTitleName(LOCTEXT("AverageInstanceCount_ColumnTitle", "Average Instance Count"))
417 Вызывает Column.SetDescription(ETimerAggregationMode::Instance, LOCTEXT("AverageInstanceCount_ColumnDesc", "Total number of timing event instances of the selected timer in the selected range\n" "In Instance mode, this column has the same value as the Instance Count column."))
421 Вызывает Column.SetDescription(ETimerAggregationMode::GameFrame, LOCTEXT("AverageInstanceCount_GameFrameColumnDesc", "Game Frame Average Instance Count\n" "Average number of timing event instances of the selected timer per-frame."))
425 Вызывает Column.SetDescription(ETimerAggregationMode::RenderingFrame, LOCTEXT("AverageInstanceCount_RenderingFrameColumnDesc", "Rendering Frame Average Instance Count\n" "Average number of timing event instances of the selected timer per-frame."))
430 Вызывает Column.SetFlags(ETableColumnFlags::CanBeHidden | ETableColumnFlags::CanBeFiltered)
432 Вызывает Column.SetHorizontalAlignment(HAlign_Right)
433 Вызывает Column.SetInitialWidth(60.0f)
435 Вызывает Column.SetDataType(ETableCellDataType::Double)
437 Операция — class FAverageInstanceCountValueGetter : public FTableCellValueGetter { public: virtual const TOptional<FTableCellValue> GetValue(const FTableColumn& Column, const FBaseTreeNode& Node) const { ensure(Column.GetId() == FTimersViewColumns::AverageInstanceCountColumnID); const FTimerNode& TimerNode = static_cast<const FTimerNode&>(Node); return TOptional<FTableCellValue>(FTableCellValue(TimerNode.GetAggregatedStats().AverageInstanceCount)); } }
448 Объявляет — TSharedRef<ITableCellValueGetter> Getter = MakeShared<FAverageInstanceCountValueGetter>();
449 Вызывает Column.SetValueGetter(Getter)
451 Объявляет — TSharedRef<FDoubleValueFormatterAsCustomNumber> Formatter = MakeShared<FDoubleValueFormatterAsCustomNumber>();
452 Записывает в Formatter->GetFormattingOptions().MaximumFractionalDigits значение 2
453 Вызывает Column.SetValueFormatter(Formatter)
455 Объявляет — TSharedRef<ITableCellValueSorter> Sorter = MakeShared<FSorterByDoubleValue>(ColumnRef);
456 Вызывает Column.SetValueSorter(Sorter)
457 Вызывает Column.SetInitialSortMode(EColumnSortMode::Descending)
459 Возвращает ColumnRef
```

<a id="sym-979465"></a>

## UE::Insights::TimingProfiler::FTimersViewColumnFactory::CreateAverageInstanceCountColumn::FAverageInstanceCountValueGetter::GetValue

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/TimersViewColumnFactory.cpp, строка 440 · function

```
const TOptional<FTableCellValue> UE::Insights::TimingProfiler::FTimersViewColumnFactory::CreateAverageInstanceCountColumn::FAverageInstanceCountValueGetter::GetValue(const FTableColumn & Column,const FBaseTreeNode & Node) const
```

AST · строки 440–445

```
442 Вызывает ensure(Column.GetId() == FTimersViewColumns::AverageInstanceCountColumnID)
443 Объявляет — const FTimerNode& TimerNode = static_cast<const FTimerNode&>(Node);
444 Возвращает TOptional<FTableCellValue>(FTableCellValue(TimerNode.GetAggregatedStats().AverageInstanceCount))
```

<a id="sym-979466"></a>

## UE::Insights::TimingProfiler::FTimersViewColumnFactory::CreateTotalInclusiveTimeColumn

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/TimersViewColumnFactory.cpp, строка 466 · function

```
TSharedRef<FTableColumn> UE::Insights::TimingProfiler::FTimersViewColumnFactory::CreateTotalInclusiveTimeColumn()
```

AST · строки 466–512

```
468 Объявляет — TSharedRef<FTimersTableColumn> ColumnRef = MakeShared<FTimersTableColumn>(FTimersViewColumns::TotalInclusiveTimeColumnID);
469 Объявляет — FTimersTableColumn& Column = *ColumnRef;
471 Вызывает Column.SetShortName(LOCTEXT("TotalInclusiveTime_ColumnName", "Incl"))
472 Вызывает Column.SetTitleName(LOCTEXT("TotalInclusiveTime_ColumnTitle", "Total Inclusive Time"))
474 Объявляет — FText Description = LOCTEXT("TotalInclusiveTime_ColumnDesc", "Total inclusive duration of selected timer's instances");
475 Вызывает Column.SetDescription(ETimerAggregationMode::Instance, Description)
476 Вызывает Column.SetDescription(ETimerAggregationMode::GameFrame, Description)
477 Вызывает Column.SetDescription(ETimerAggregationMode::RenderingFrame, Description)
479 Вызывает Column.SetFlags(ETableColumnFlags::CanBeHidden | ETableColumnFlags::ShouldBeVisible | ETableColumnFlags::CanBeFiltered)
483 Вызывает Column.SetHorizontalAlignment(HAlign_Right)
484 Вызывает Column.SetInitialWidth(TotalTimeColumnInitialWidth)
486 Вызывает Column.SetDataType(ETableCellDataType::Double)
487 Вызывает Column.SetAggregation(ETableColumnAggregation::Sum)
489 Операция — class FTotalInclusiveTimeValueGetter : public FTableCellValueGetter { public: virtual const TOptional<FTableCellValue> GetValue(const FTableColumn& Column, const FBaseTreeNode& Node) const { ensure(Column.GetId() == FTimersViewColumns::TotalInclusiveTimeColumnID); const FTimerNode& TimerNode = static_cast<const FTimerNode&>(Node); return TOptional<FTableCellValue>(FTableCellValue(TimerNode.GetAggregatedStats().TotalInclusiveTime)); } }
500 Объявляет — TSharedRef<ITableCellValueGetter> Getter = MakeShared<FTotalInclusiveTimeValueGetter>();
501 Вызывает Column.SetValueGetter(Getter)
503 Объявляет — TSharedRef<ITableCellValueFormatter> Formatter = MakeShared<FDoubleValueFormatterAsTimeAuto>();
504 Вызывает Column.SetValueFormatter(Formatter)
507 Объявляет — TSharedRef<ITableCellValueSorter> Sorter = MakeShared<FTimerNodeSortingByTotalInclusiveTime>(ColumnRef);
508 Вызывает Column.SetValueSorter(Sorter)
509 Вызывает Column.SetInitialSortMode(EColumnSortMode::Descending)
511 Возвращает ColumnRef
```

<a id="sym-979467"></a>

## UE::Insights::TimingProfiler::FTimersViewColumnFactory::CreateTotalInclusiveTimeColumn::FTotalInclusiveTimeValueGetter::GetValue

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/TimersViewColumnFactory.cpp, строка 492 · function

```
const TOptional<FTableCellValue> UE::Insights::TimingProfiler::FTimersViewColumnFactory::CreateTotalInclusiveTimeColumn::FTotalInclusiveTimeValueGetter::GetValue(const FTableColumn & Column,const FBaseTreeNode & Node) const
```

AST · строки 492–497

```
494 Вызывает ensure(Column.GetId() == FTimersViewColumns::TotalInclusiveTimeColumnID)
495 Объявляет — const FTimerNode& TimerNode = static_cast<const FTimerNode&>(Node);
496 Возвращает TOptional<FTableCellValue>(FTableCellValue(TimerNode.GetAggregatedStats().TotalInclusiveTime))
```

<a id="sym-979468"></a>

## UE::Insights::TimingProfiler::FTimersViewColumnFactory::CreateParentPercentageInclusiveTimeColumn

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/TimersViewColumnFactory.cpp, строка 516 · function

```
TSharedRef<FTableColumn> UE::Insights::TimingProfiler::FTimersViewColumnFactory::CreateParentPercentageInclusiveTimeColumn()
```

AST · строки 516–575

```
518 Объявляет — TSharedRef<FTimersTableColumn> ColumnRef = MakeShared<FTimersTableColumn>(FTimersViewColumns::ParentPercentageInclusiveTimeColumnID);
519 Объявляет — FTimersTableColumn& Column = *ColumnRef;
521 Вызывает Column.SetShortName(LOCTEXT("ParentPercentageInclusiveTime_ColumnName", "% Parent"))
522 Вызывает Column.SetTitleName(LOCTEXT("ParentPercentageInclusiveTime_ColumnTitle", "Total Inclusive Time / Parent's Total Inclusive Time (%)"))
524 Объявляет — FText Description = LOCTEXT("ParentPercentageInclusiveTime_ColumnDesc", "Percentage of total inclusive duration (the selected timer relative to the parent timer)");
525 Вызывает Column.SetDescription(ETimerAggregationMode::Instance, Description)
526 Вызывает Column.SetDescription(ETimerAggregationMode::GameFrame, Description)
527 Вызывает Column.SetDescription(ETimerAggregationMode::RenderingFrame, Description)
529 Вызывает Column.SetFlags(ETableColumnFlags::CanBeHidden | ETableColumnFlags::ShouldBeVisible | ETableColumnFlags::CanBeFiltered)
533 Вызывает Column.SetHorizontalAlignment(HAlign_Right)
534 Вызывает Column.SetInitialWidth(PercentageColumnInitialWidth)
536 Вызывает Column.SetDataType(ETableCellDataType::Double)
537 Вызывает Column.SetAggregation(ETableColumnAggregation::Sum)
539 Операция — class FParentPercentageInclusiveTimeValueGetter : public FTableCellValueGetter { public: virtual const TOptional<FTableCellValue> GetValue(const FTableColumn& Column, const FBaseTreeNode& Node) const { ensure(Column.GetId() == FTimersViewColumns::ParentPercentageInclusiveTimeColumnID); if (Node.Is<FTimerNode>()) { const FTimerNode& TimerNode = Node.As<FTimerNode>(); FBaseTreeNodePtr ParentNode = TimerNode.GetParent(); if (ParentNode.IsValid() && ParentNode->Is<FTimerNode>()) { const double ParentTime = ParentNode->As<FTimerNode>().GetAggregatedStats().TotalInclusiveTime; if (ParentTime > 0.0) { const double Time = TimerNode.GetAggregatedStats().TotalInclusiveTime; return TOptional<FTableCellValue>(FTableCellValue(Time / ParentTime)); } } } return TOptional<FTableCellValue>(); } }
563 Объявляет — TSharedRef<ITableCellValueGetter> Getter = MakeShared<FParentPercentageInclusiveTimeValueGetter>();
564 Вызывает Column.SetValueGetter(Getter)
566 Объявляет — TSharedRef<ITableCellValueFormatter> Formatter = MakeShared<FDoubleValueFormatterAsPercent>();
567 Вызывает Column.SetValueFormatter(Formatter)
570 Объявляет — TSharedRef<ITableCellValueSorter> Sorter = MakeShared<FTimerNodeSortingByTotalInclusiveTime>(ColumnRef);
571 Вызывает Column.SetValueSorter(Sorter)
572 Вызывает Column.SetInitialSortMode(EColumnSortMode::Descending)
574 Возвращает ColumnRef
```

<a id="sym-979469"></a>

## UE::Insights::TimingProfiler::FTimersViewColumnFactory::CreateParentPercentageInclusiveTimeColumn::FParentPercentageInclusiveTimeValueGetter::GetValue

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/TimersViewColumnFactory.cpp, строка 542 · function

```
const TOptional<FTableCellValue> UE::Insights::TimingProfiler::FTimersViewColumnFactory::CreateParentPercentageInclusiveTimeColumn::FParentPercentageInclusiveTimeValueGetter::GetValue(const FTableColumn & Column,const FBaseTreeNode & Node) const
```

AST · строки 542–560

```
544 Вызывает ensure(Column.GetId() == FTimersViewColumns::ParentPercentageInclusiveTimeColumnID)
545 Если (Node.Is<FTimerNode>())
547   Объявляет — const FTimerNode& TimerNode = Node.As<FTimerNode>();
548   Объявляет — FBaseTreeNodePtr ParentNode = TimerNode.GetParent();
549   Если (ParentNode.IsValid() && ParentNode->Is<FTimerNode>())
551     Объявляет — const double ParentTime = ParentNode->As<FTimerNode>().GetAggregatedStats().TotalInclusiveTime;
552     Если (ParentTime > 0.0)
554       Объявляет — const double Time = TimerNode.GetAggregatedStats().TotalInclusiveTime;
555       Возвращает TOptional<FTableCellValue>(FTableCellValue(Time / ParentTime))
559 Возвращает TOptional<FTableCellValue>()
```

<a id="sym-979470"></a>

## UE::Insights::TimingProfiler::FTimersViewColumnFactory::CreateRootPercentageInclusiveTimeColumn

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/TimersViewColumnFactory.cpp, строка 579 · function

```
TSharedRef<FTableColumn> UE::Insights::TimingProfiler::FTimersViewColumnFactory::CreateRootPercentageInclusiveTimeColumn()
```

AST · строки 579–642

```
581 Объявляет — TSharedRef<FTimersTableColumn> ColumnRef = MakeShared<FTimersTableColumn>(FTimersViewColumns::RootPercentageInclusiveTimeColumnID);
582 Объявляет — FTimersTableColumn& Column = *ColumnRef;
584 Вызывает Column.SetShortName(LOCTEXT("RootPercentageInclusiveTime_ColumnName", "% Root"))
585 Вызывает Column.SetTitleName(LOCTEXT("RootPercentageInclusiveTime_ColumnTitle", "Total Inclusive Time / Root's Total Inclusive Time (%)"))
587 Объявляет — FText Description = LOCTEXT("RootPercentageInclusiveTime_ColumnDesc", "Percentage of total inclusive duration (the selected timer relative to the root timer)");
588 Вызывает Column.SetDescription(ETimerAggregationMode::Instance, Description)
589 Вызывает Column.SetDescription(ETimerAggregationMode::GameFrame, Description)
590 Вызывает Column.SetDescription(ETimerAggregationMode::RenderingFrame, Description)
592 Вызывает Column.SetFlags(ETableColumnFlags::CanBeHidden | ETableColumnFlags::ShouldBeVisible | ETableColumnFlags::CanBeFiltered)
596 Вызывает Column.SetHorizontalAlignment(HAlign_Right)
597 Вызывает Column.SetInitialWidth(PercentageColumnInitialWidth)
599 Вызывает Column.SetDataType(ETableCellDataType::Double)
600 Вызывает Column.SetAggregation(ETableColumnAggregation::Sum)
602 Операция — class FRootPercentageInclusiveTimeValueGetter : public FTableCellValueGetter { public: virtual const TOptional<FTableCellValue> GetValue(const FTableColumn& Column, const FBaseTreeNode& Node) const { ensure(Column.GetId() == FTimersViewColumns::RootPercentageInclusiveTimeColumnID); if (Node.Is<FTimerNode>()) { const FTimerNode& TimerNode = Node.As<FTimerNode>(); FBaseTreeNodePtr RootNode = TimerNode.GetParent(); while (RootNode.IsValid() && RootNode->GetParent().IsValid()) { RootNode = RootNode->GetParent(); } if (RootNode.IsValid() && RootNode->Is<FTimerNode>()) { const double RootTime = RootNode->As<FTimerNode>().GetAggregatedStats().TotalInclusiveTime; if (RootTime > 0.0) { const double Time = TimerNode.GetAggregatedStats().TotalInclusiveTime; return TOptional<FTableCellValue>(FTableCellValue(Time / RootTime)); } } } return TOptional<FTableCellValue>(); } }
630 Объявляет — TSharedRef<ITableCellValueGetter> Getter = MakeShared<FRootPercentageInclusiveTimeValueGetter>();
631 Вызывает Column.SetValueGetter(Getter)
633 Объявляет — TSharedRef<ITableCellValueFormatter> Formatter = MakeShared<FDoubleValueFormatterAsPercent>();
634 Вызывает Column.SetValueFormatter(Formatter)
637 Объявляет — TSharedRef<ITableCellValueSorter> Sorter = MakeShared<FTimerNodeSortingByTotalInclusiveTime>(ColumnRef);
638 Вызывает Column.SetValueSorter(Sorter)
639 Вызывает Column.SetInitialSortMode(EColumnSortMode::Descending)
641 Возвращает ColumnRef
```

<a id="sym-979471"></a>

## UE::Insights::TimingProfiler::FTimersViewColumnFactory::CreateRootPercentageInclusiveTimeColumn::FRootPercentageInclusiveTimeValueGetter::GetValue

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/TimersViewColumnFactory.cpp, строка 605 · function

```
const TOptional<FTableCellValue> UE::Insights::TimingProfiler::FTimersViewColumnFactory::CreateRootPercentageInclusiveTimeColumn::FRootPercentageInclusiveTimeValueGetter::GetValue(const FTableColumn & Column,const FBaseTreeNode & Node) const
```

AST · строки 605–627

```
607 Вызывает ensure(Column.GetId() == FTimersViewColumns::RootPercentageInclusiveTimeColumnID)
608 Если (Node.Is<FTimerNode>())
610   Объявляет — const FTimerNode& TimerNode = Node.As<FTimerNode>();
611   Объявляет — FBaseTreeNodePtr RootNode = TimerNode.GetParent();
612   Цикл с условием — while (RootNode.IsValid() && RootNode->GetParent().IsValid())
614     Записывает в RootNode значение RootNode->GetParent()
616   Если (RootNode.IsValid() && RootNode->Is<FTimerNode>())
618     Объявляет — const double RootTime = RootNode->As<FTimerNode>().GetAggregatedStats().TotalInclusiveTime;
619     Если (RootTime > 0.0)
621       Объявляет — const double Time = TimerNode.GetAggregatedStats().TotalInclusiveTime;
622       Возвращает TOptional<FTableCellValue>(FTableCellValue(Time / RootTime))
626 Возвращает TOptional<FTableCellValue>()
```

<a id="sym-979472"></a>

## UE::Insights::TimingProfiler::FTimersViewColumnFactory::CreateMaxInclusiveTimeColumn

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/TimersViewColumnFactory.cpp, строка 646 · function

```
TSharedRef<FTableColumn> UE::Insights::TimingProfiler::FTimersViewColumnFactory::CreateMaxInclusiveTimeColumn()
```

AST · строки 646–701

```
648 Объявляет — TSharedRef<FTimersTableColumn> ColumnRef = MakeShared<FTimersTableColumn>(FTimersViewColumns::MaxInclusiveTimeColumnID);
649 Объявляет — FTimersTableColumn& Column = *ColumnRef;
651 Вызывает Column.SetShortName(LOCTEXT("MaxInclusiveTime_ColumnName", "I.Max"))
652 Вызывает Column.SetTitleName(LOCTEXT("MaxInclusiveTime_ColumnTitle", "Max Inclusive Time (ms)"))
654 Вызывает Column.SetDescription(ETimerAggregationMode::Instance, LOCTEXT("MaxInclusiveTime_ColumnDesc", "Maximum inclusive duration of selected timer's instances, in milliseconds"))
657 Вызывает Column.SetDescription(ETimerAggregationMode::GameFrame, LOCTEXT("MaxInclusiveTime_GameFrameColumnDesc", "Game Frame Maximum Inclusive Duration\n" "Inclusive duration is computed for a single frame as the sum of inclusive duration of all instances of the timer in the respective frame.\n" "The maximum is selected from these per-frame inclusive durations.\n" "Unit is milliseconds."))
663 Вызывает Column.SetDescription(ETimerAggregationMode::RenderingFrame, LOCTEXT("MaxInclusiveTime_RenderingFrameColumnDesc", "Rendering Frame Maximum Inclusive Duration\n" "Inclusive duration is computed for a single frame as the sum of inclusive duration of all instances of the timer in the respective frame.\n" "The maximum is selected from these per-frame inclusive durations.\n" "Unit is milliseconds."))
670 Вызывает Column.SetFlags(ETableColumnFlags::CanBeHidden | //ETableColumnFlags::ShouldBeVisible | ETableColumnFlags::CanBeFiltered)
674 Вызывает Column.SetHorizontalAlignment(HAlign_Right)
675 Вызывает Column.SetInitialWidth(TimeMsColumnInitialWidth)
677 Вызывает Column.SetDataType(ETableCellDataType::Double)
679 Операция — class FMaxInclusiveTimeValueGetter : public FTableCellValueGetter { public: virtual const TOptional<FTableCellValue> GetValue(const FTableColumn& Column, const FBaseTreeNode& Node) const { ensure(Column.GetId() == FTimersViewColumns::MaxInclusiveTimeColumnID); const FTimerNode& TimerNode = static_cast<const FTimerNode&>(Node); return TOptional<FTableCellValue>(FTableCellValue(TimerNode.GetAggregatedStats().MaxInclusiveTime)); } }
690 Объявляет — TSharedRef<ITableCellValueGetter> Getter = MakeShared<FMaxInclusiveTimeValueGetter>();
691 Вызывает Column.SetValueGetter(Getter)
693 Объявляет — TSharedRef<ITableCellValueFormatter> Formatter = MakeShared<FDoubleValueFormatterAsTimeMs>();
694 Вызывает Column.SetValueFormatter(Formatter)
696 Объявляет — TSharedRef<ITableCellValueSorter> Sorter = MakeShared<FSorterByDoubleValue>(ColumnRef);
697 Вызывает Column.SetValueSorter(Sorter)
698 Вызывает Column.SetInitialSortMode(EColumnSortMode::Descending)
700 Возвращает ColumnRef
```

<a id="sym-979473"></a>

## UE::Insights::TimingProfiler::FTimersViewColumnFactory::CreateMaxInclusiveTimeColumn::FMaxInclusiveTimeValueGetter::GetValue

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/TimersViewColumnFactory.cpp, строка 682 · function

```
const TOptional<FTableCellValue> UE::Insights::TimingProfiler::FTimersViewColumnFactory::CreateMaxInclusiveTimeColumn::FMaxInclusiveTimeValueGetter::GetValue(const FTableColumn & Column,const FBaseTreeNode & Node) const
```

AST · строки 682–687

```
684 Вызывает ensure(Column.GetId() == FTimersViewColumns::MaxInclusiveTimeColumnID)
685 Объявляет — const FTimerNode& TimerNode = static_cast<const FTimerNode&>(Node);
686 Возвращает TOptional<FTableCellValue>(FTableCellValue(TimerNode.GetAggregatedStats().MaxInclusiveTime))
```

<a id="sym-979474"></a>

## UE::Insights::TimingProfiler::FTimersViewColumnFactory::CreateAverageInclusiveTimeColumn

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/TimersViewColumnFactory.cpp, строка 705 · function

```
TSharedRef<FTableColumn> UE::Insights::TimingProfiler::FTimersViewColumnFactory::CreateAverageInclusiveTimeColumn()
```

AST · строки 705–760

```
707 Объявляет — TSharedRef<FTimersTableColumn> ColumnRef = MakeShared<FTimersTableColumn>(FTimersViewColumns::AverageInclusiveTimeColumnID);
708 Объявляет — FTimersTableColumn& Column = *ColumnRef;
710 Вызывает Column.SetShortName(LOCTEXT("AvgInclusiveTime_ColumnName", "I.Avg"))
711 Вызывает Column.SetTitleName(LOCTEXT("AvgInclusiveTime_ColumnTitle", "Average Inclusive Time (ms)"))
713 Вызывает Column.SetDescription(ETimerAggregationMode::Instance, LOCTEXT("AvgInclusiveTime_ColumnDesc", "Average inclusive duration of selected timer's instances, in milliseconds"))
716 Вызывает Column.SetDescription(ETimerAggregationMode::GameFrame, LOCTEXT("AvgInclusiveTime_GameFrameColumnDesc", "Game Frame Average Inclusive Duration\n" "Inclusive duration is computed for a single frame as the sum of inclusive duration of all instances of the timer in the respective frame.\n" "The average is computed from these per-frame inclusive durations.\n" "Unit is milliseconds."))
722 Вызывает Column.SetDescription(ETimerAggregationMode::RenderingFrame, LOCTEXT("AvgInclusiveTime_RenderingFrameColumnDesc", "Rendering Frame Average Inclusive Duration\n" "Inclusive duration is computed for a single frame as the sum of inclusive duration of all instances of the timer in the respective frame.\n" "The average is computed from these per-frame inclusive durations.\n" "Unit is milliseconds."))
729 Вызывает Column.SetFlags(ETableColumnFlags::CanBeHidden | //ETableColumnFlags::ShouldBeVisible | ETableColumnFlags::CanBeFiltered)
733 Вызывает Column.SetHorizontalAlignment(HAlign_Right)
734 Вызывает Column.SetInitialWidth(TimeMsColumnInitialWidth)
736 Вызывает Column.SetDataType(ETableCellDataType::Double)
738 Операция — class FAverageInclusiveTimeValueGetter : public FTableCellValueGetter { public: virtual const TOptional<FTableCellValue> GetValue(const FTableColumn& Column, const FBaseTreeNode& Node) const { ensure(Column.GetId() == FTimersViewColumns::AverageInclusiveTimeColumnID); const FTimerNode& TimerNode = static_cast<const FTimerNode&>(Node); return TOptional<FTableCellValue>(FTableCellValue(TimerNode.GetAggregatedStats().AverageInclusiveTime)); } }
749 Объявляет — TSharedRef<ITableCellValueGetter> Getter = MakeShared<FAverageInclusiveTimeValueGetter>();
750 Вызывает Column.SetValueGetter(Getter)
752 Объявляет — TSharedRef<ITableCellValueFormatter> Formatter = MakeShared<FDoubleValueFormatterAsTimeMs>();
753 Вызывает Column.SetValueFormatter(Formatter)
755 Объявляет — TSharedRef<ITableCellValueSorter> Sorter = MakeShared<FSorterByDoubleValue>(ColumnRef);
756 Вызывает Column.SetValueSorter(Sorter)
757 Вызывает Column.SetInitialSortMode(EColumnSortMode::Descending)
759 Возвращает ColumnRef
```

<a id="sym-979475"></a>

## UE::Insights::TimingProfiler::FTimersViewColumnFactory::CreateAverageInclusiveTimeColumn::FAverageInclusiveTimeValueGetter::GetValue

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/TimersViewColumnFactory.cpp, строка 741 · function

```
const TOptional<FTableCellValue> UE::Insights::TimingProfiler::FTimersViewColumnFactory::CreateAverageInclusiveTimeColumn::FAverageInclusiveTimeValueGetter::GetValue(const FTableColumn & Column,const FBaseTreeNode & Node) const
```

AST · строки 741–746

```
743 Вызывает ensure(Column.GetId() == FTimersViewColumns::AverageInclusiveTimeColumnID)
744 Объявляет — const FTimerNode& TimerNode = static_cast<const FTimerNode&>(Node);
745 Возвращает TOptional<FTableCellValue>(FTableCellValue(TimerNode.GetAggregatedStats().AverageInclusiveTime))
```

<a id="sym-979476"></a>

## UE::Insights::TimingProfiler::FTimersViewColumnFactory::CreateMedianInclusiveTimeColumn

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/TimersViewColumnFactory.cpp, строка 764 · function

```
TSharedRef<FTableColumn> UE::Insights::TimingProfiler::FTimersViewColumnFactory::CreateMedianInclusiveTimeColumn()
```

AST · строки 764–819

```
766 Объявляет — TSharedRef<FTimersTableColumn> ColumnRef = MakeShared<FTimersTableColumn>(FTimersViewColumns::MedianInclusiveTimeColumnID);
767 Объявляет — FTimersTableColumn& Column = *ColumnRef;
769 Вызывает Column.SetShortName(LOCTEXT("MedInclusiveTime_ColumnName", "I.Med"))
770 Вызывает Column.SetTitleName(LOCTEXT("MedInclusiveTime_ColumnTitle", "Median Inclusive Time (ms)"))
772 Вызывает Column.SetDescription(ETimerAggregationMode::Instance, LOCTEXT("MedInclusiveTime_ColumnDesc", "Median inclusive duration of selected timer's instances, in milliseconds"))
775 Вызывает Column.SetDescription(ETimerAggregationMode::GameFrame, LOCTEXT("MedInclusiveTime_GameFrameColumnDesc", "Game Frame Median Inclusive Duration\n" "Inclusive duration is computed for a single frame as the sum of inclusive duration of all instances of the timer in the respective frame.\n" "The median is computed from these per-frame inclusive durations.\n" "Unit is milliseconds."))
781 Вызывает Column.SetDescription(ETimerAggregationMode::RenderingFrame, LOCTEXT("MedInclusiveTime_RenderingFrameColumnDesc", "Rendering Frame Median Inclusive Duration\n" "Inclusive duration is computed for a single frame as the sum of inclusive duration of all instances of the timer in the respective frame.\n" "The median is computed from these per-frame inclusive durations.\n" "Unit is milliseconds."))
788 Вызывает Column.SetFlags(ETableColumnFlags::CanBeHidden | //ETableColumnFlags::ShouldBeVisible | ETableColumnFlags::CanBeFiltered)
792 Вызывает Column.SetHorizontalAlignment(HAlign_Right)
793 Вызывает Column.SetInitialWidth(TimeMsColumnInitialWidth)
795 Вызывает Column.SetDataType(ETableCellDataType::Double)
797 Операция — class FMedianInclusiveTimeValueGetter : public FTableCellValueGetter { public: virtual const TOptional<FTableCellValue> GetValue(const FTableColumn& Column, const FBaseTreeNode& Node) const { ensure(Column.GetId() == FTimersViewColumns::MedianInclusiveTimeColumnID); const FTimerNode& TimerNode = static_cast<const FTimerNode&>(Node); return TOptional<FTableCellValue>(FTableCellValue(TimerNode.GetAggregatedStats().MedianInclusiveTime)); } }
808 Объявляет — TSharedRef<ITableCellValueGetter> Getter = MakeShared<FMedianInclusiveTimeValueGetter>();
809 Вызывает Column.SetValueGetter(Getter)
811 Объявляет — TSharedRef<ITableCellValueFormatter> Formatter = MakeShared<FDoubleValueFormatterAsTimeMs>();
812 Вызывает Column.SetValueFormatter(Formatter)
814 Объявляет — TSharedRef<ITableCellValueSorter> Sorter = MakeShared<FSorterByDoubleValue>(ColumnRef);
815 Вызывает Column.SetValueSorter(Sorter)
816 Вызывает Column.SetInitialSortMode(EColumnSortMode::Descending)
818 Возвращает ColumnRef
```

<a id="sym-979477"></a>

## UE::Insights::TimingProfiler::FTimersViewColumnFactory::CreateMedianInclusiveTimeColumn::FMedianInclusiveTimeValueGetter::GetValue

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/TimersViewColumnFactory.cpp, строка 800 · function

```
const TOptional<FTableCellValue> UE::Insights::TimingProfiler::FTimersViewColumnFactory::CreateMedianInclusiveTimeColumn::FMedianInclusiveTimeValueGetter::GetValue(const FTableColumn & Column,const FBaseTreeNode & Node) const
```

AST · строки 800–805

```
802 Вызывает ensure(Column.GetId() == FTimersViewColumns::MedianInclusiveTimeColumnID)
803 Объявляет — const FTimerNode& TimerNode = static_cast<const FTimerNode&>(Node);
804 Возвращает TOptional<FTableCellValue>(FTableCellValue(TimerNode.GetAggregatedStats().MedianInclusiveTime))
```

<a id="sym-979478"></a>

## UE::Insights::TimingProfiler::FTimersViewColumnFactory::CreateMinInclusiveTimeColumn

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/TimersViewColumnFactory.cpp, строка 823 · function

```
TSharedRef<FTableColumn> UE::Insights::TimingProfiler::FTimersViewColumnFactory::CreateMinInclusiveTimeColumn()
```

AST · строки 823–878

```
825 Объявляет — TSharedRef<FTimersTableColumn> ColumnRef = MakeShared<FTimersTableColumn>(FTimersViewColumns::MinInclusiveTimeColumnID);
826 Объявляет — FTimersTableColumn& Column = *ColumnRef;
828 Вызывает Column.SetShortName(LOCTEXT("MinInclusiveTime_ColumnName", "I.Min"))
829 Вызывает Column.SetTitleName(LOCTEXT("MinInclusiveTime_ColumnTitle", "Min Inclusive Time (ms)"))
831 Вызывает Column.SetDescription(ETimerAggregationMode::Instance, LOCTEXT("MinInclusiveTime_ColumnDesc", "Minimum inclusive duration of selected timer's instances, in milliseconds"))
834 Вызывает Column.SetDescription(ETimerAggregationMode::GameFrame, LOCTEXT("MinInclusiveTime_GameFrameColumnDesc", "Game Frame Minimum Inclusive Duration\n" "Inclusive duration is computed for a single frame as the sum of inclusive duration of all instances of the timer in the respective frame.\n" "The minimum is selected from these per-frame inclusive durations.\n" "Unit is milliseconds."))
840 Вызывает Column.SetDescription(ETimerAggregationMode::RenderingFrame, LOCTEXT("MinInclusiveTime_RenderingFrameColumnDesc", "Rendering Frame Minimum Inclusive Duration\n" "Inclusive duration is computed for a single frame as the sum of inclusive duration of all instances of the timer in the respective frame.\n" "The minimum is selected from these per-frame inclusive durations.\n" "Unit is milliseconds."))
847 Вызывает Column.SetFlags(ETableColumnFlags::CanBeHidden | //ETableColumnFlags::ShouldBeVisible | ETableColumnFlags::CanBeFiltered)
851 Вызывает Column.SetHorizontalAlignment(HAlign_Right)
852 Вызывает Column.SetInitialWidth(TimeMsColumnInitialWidth)
854 Вызывает Column.SetDataType(ETableCellDataType::Double)
856 Операция — class FMinInclusiveTimeValueGetter : public FTableCellValueGetter { public: virtual const TOptional<FTableCellValue> GetValue(const FTableColumn& Column, const FBaseTreeNode& Node) const { ensure(Column.GetId() == FTimersViewColumns::MinInclusiveTimeColumnID); const FTimerNode& TimerNode = static_cast<const FTimerNode&>(Node); return TOptional<FTableCellValue>(FTableCellValue(TimerNode.GetAggregatedStats().MinInclusiveTime)); } }
867 Объявляет — TSharedRef<ITableCellValueGetter> Getter = MakeShared<FMinInclusiveTimeValueGetter>();
868 Вызывает Column.SetValueGetter(Getter)
870 Объявляет — TSharedRef<ITableCellValueFormatter> Formatter = MakeShared<FDoubleValueFormatterAsTimeMs>();
871 Вызывает Column.SetValueFormatter(Formatter)
873 Объявляет — TSharedRef<ITableCellValueSorter> Sorter = MakeShared<FSorterByDoubleValue>(ColumnRef);
874 Вызывает Column.SetValueSorter(Sorter)
875 Вызывает Column.SetInitialSortMode(EColumnSortMode::Descending)
877 Возвращает ColumnRef
```

<a id="sym-979479"></a>

## UE::Insights::TimingProfiler::FTimersViewColumnFactory::CreateMinInclusiveTimeColumn::FMinInclusiveTimeValueGetter::GetValue

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/TimersViewColumnFactory.cpp, строка 859 · function

```
const TOptional<FTableCellValue> UE::Insights::TimingProfiler::FTimersViewColumnFactory::CreateMinInclusiveTimeColumn::FMinInclusiveTimeValueGetter::GetValue(const FTableColumn & Column,const FBaseTreeNode & Node) const
```

AST · строки 859–864

```
861 Вызывает ensure(Column.GetId() == FTimersViewColumns::MinInclusiveTimeColumnID)
862 Объявляет — const FTimerNode& TimerNode = static_cast<const FTimerNode&>(Node);
863 Возвращает TOptional<FTableCellValue>(FTableCellValue(TimerNode.GetAggregatedStats().MinInclusiveTime))
```

<a id="sym-979480"></a>

## UE::Insights::TimingProfiler::FTimersViewColumnFactory::CreateTotalExclusiveTimeColumn

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/TimersViewColumnFactory.cpp, строка 884 · function

```
TSharedRef<FTableColumn> UE::Insights::TimingProfiler::FTimersViewColumnFactory::CreateTotalExclusiveTimeColumn()
```

AST · строки 884–930

```
886 Объявляет — TSharedRef<FTimersTableColumn> ColumnRef = MakeShared<FTimersTableColumn>(FTimersViewColumns::TotalExclusiveTimeColumnID);
887 Объявляет — FTimersTableColumn& Column = *ColumnRef;
889 Вызывает Column.SetShortName(LOCTEXT("TotalExclusiveTime_ColumnName", "Excl"))
890 Вызывает Column.SetTitleName(LOCTEXT("TotalExclusiveTime_ColumnTitle", "Total Exclusive Time"))
892 Объявляет — FText Description = LOCTEXT("TotalExclusiveTime_ColumnDesc", "Total exclusive duration of selected timer's instances");
893 Вызывает Column.SetDescription(ETimerAggregationMode::Instance, Description)
894 Вызывает Column.SetDescription(ETimerAggregationMode::GameFrame, Description)
895 Вызывает Column.SetDescription(ETimerAggregationMode::RenderingFrame, Description)
897 Вызывает Column.SetFlags(ETableColumnFlags::CanBeHidden | ETableColumnFlags::ShouldBeVisible | ETableColumnFlags::CanBeFiltered)
901 Вызывает Column.SetHorizontalAlignment(HAlign_Right)
902 Вызывает Column.SetInitialWidth(TotalTimeColumnInitialWidth)
904 Вызывает Column.SetDataType(ETableCellDataType::Double)
905 Вызывает Column.SetAggregation(ETableColumnAggregation::Sum)
907 Операция — class FTotalExclusiveTimeValueGetter : public FTableCellValueGetter { public: virtual const TOptional<FTableCellValue> GetValue(const FTableColumn& Column, const FBaseTreeNode& Node) const { ensure(Column.GetId() == FTimersViewColumns::TotalExclusiveTimeColumnID); const FTimerNode& TimerNode = static_cast<const FTimerNode&>(Node); return TOptional<FTableCellValue>(FTableCellValue(TimerNode.GetAggregatedStats().TotalExclusiveTime)); } }
918 Объявляет — TSharedRef<ITableCellValueGetter> Getter = MakeShared<FTotalExclusiveTimeValueGetter>();
919 Вызывает Column.SetValueGetter(Getter)
921 Объявляет — TSharedRef<ITableCellValueFormatter> Formatter = MakeShared<FDoubleValueFormatterAsTimeAuto>();
922 Вызывает Column.SetValueFormatter(Formatter)
925 Объявляет — TSharedRef<ITableCellValueSorter> Sorter = MakeShared<FTimerNodeSortingByTotalExclusiveTime>(ColumnRef);
926 Вызывает Column.SetValueSorter(Sorter)
927 Вызывает Column.SetInitialSortMode(EColumnSortMode::Descending)
929 Возвращает ColumnRef
```

<a id="sym-979481"></a>

## UE::Insights::TimingProfiler::FTimersViewColumnFactory::CreateTotalExclusiveTimeColumn::FTotalExclusiveTimeValueGetter::GetValue

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/TimersViewColumnFactory.cpp, строка 910 · function

```
const TOptional<FTableCellValue> UE::Insights::TimingProfiler::FTimersViewColumnFactory::CreateTotalExclusiveTimeColumn::FTotalExclusiveTimeValueGetter::GetValue(const FTableColumn & Column,const FBaseTreeNode & Node) const
```

AST · строки 910–915

```
912 Вызывает ensure(Column.GetId() == FTimersViewColumns::TotalExclusiveTimeColumnID)
913 Объявляет — const FTimerNode& TimerNode = static_cast<const FTimerNode&>(Node);
914 Возвращает TOptional<FTableCellValue>(FTableCellValue(TimerNode.GetAggregatedStats().TotalExclusiveTime))
```

<a id="sym-979482"></a>

## UE::Insights::TimingProfiler::FTimersViewColumnFactory::CreatePercentageExclusiveInclusiveTimeColumn

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/TimersViewColumnFactory.cpp, строка 934 · function

```
TSharedRef<FTableColumn> UE::Insights::TimingProfiler::FTimersViewColumnFactory::CreatePercentageExclusiveInclusiveTimeColumn()
```

AST · строки 934–989

```
936 Объявляет — TSharedRef<FTimersTableColumn> ColumnRef = MakeShared<FTimersTableColumn>(FTimersViewColumns::PercentageExclusiveInclusiveTimeColumnID);
937 Объявляет — FTimersTableColumn& Column = *ColumnRef;
939 Вызывает Column.SetShortName(LOCTEXT("PercentageExclusiveInclusiveTime_ColumnName", "Excl/Incl"))
940 Вызывает Column.SetTitleName(LOCTEXT("PercentageExclusiveInclusiveTime_ColumnTitle", "Total Exclusive Time / Total Inclusive Time (%)"))
942 Объявляет — FText Description = LOCTEXT("PercentageExclusiveInclusiveTime_ColumnDesc", "Percentage of total exclusive duration from the total inclusive duration");
943 Вызывает Column.SetDescription(ETimerAggregationMode::Instance, Description)
944 Вызывает Column.SetDescription(ETimerAggregationMode::GameFrame, Description)
945 Вызывает Column.SetDescription(ETimerAggregationMode::RenderingFrame, Description)
947 Вызывает Column.SetFlags(ETableColumnFlags::CanBeHidden | //ETableColumnFlags::ShouldBeVisible | ETableColumnFlags::CanBeFiltered)
951 Вызывает Column.SetHorizontalAlignment(HAlign_Right)
952 Вызывает Column.SetInitialWidth(PercentageColumnInitialWidth)
954 Вызывает Column.SetDataType(ETableCellDataType::Double)
955 Вызывает Column.SetAggregation(ETableColumnAggregation::Sum)
957 Операция — class FPercentageExclusiveInclusiveTimeValueGetter : public FTableCellValueGetter { public: virtual const TOptional<FTableCellValue> GetValue(const FTableColumn& Column, const FBaseTreeNode& Node) const { ensure(Column.GetId() == FTimersViewColumns::PercentageExclusiveInclusiveTimeColumnID); if (Node.Is<FTimerNode>()) { const FTimerNode& TimerNode = Node.As<FTimerNode>(); const double InclTime = TimerNode.GetAggregatedStats().TotalInclusiveTime; if (InclTime > 0.0) { const double ExclTime = TimerNode.GetAggregatedStats().TotalExclusiveTime; return TOptional<FTableCellValue>(FTableCellValue(ExclTime / InclTime)); } } return TOptional<FTableCellValue>(); } }
977 Объявляет — TSharedRef<ITableCellValueGetter> Getter = MakeShared<FPercentageExclusiveInclusiveTimeValueGetter>();
978 Вызывает Column.SetValueGetter(Getter)
980 Объявляет — TSharedRef<ITableCellValueFormatter> Formatter = MakeShared<FDoubleValueFormatterAsPercent>();
981 Вызывает Column.SetValueFormatter(Formatter)
984 Объявляет — TSharedRef<ITableCellValueSorter> Sorter = MakeShared<FTimerNodeSortingByTotalExclusiveTime>(ColumnRef);
985 Вызывает Column.SetValueSorter(Sorter)
986 Вызывает Column.SetInitialSortMode(EColumnSortMode::Descending)
988 Возвращает ColumnRef
```

<a id="sym-979483"></a>

## UE::Insights::TimingProfiler::FTimersViewColumnFactory::CreatePercentageExclusiveInclusiveTimeColumn::FPercentageExclusiveInclusiveTimeValueGetter::GetValue

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/TimersViewColumnFactory.cpp, строка 960 · function

```
const TOptional<FTableCellValue> UE::Insights::TimingProfiler::FTimersViewColumnFactory::CreatePercentageExclusiveInclusiveTimeColumn::FPercentageExclusiveInclusiveTimeValueGetter::GetValue(const FTableColumn & Column,const FBaseTreeNode & Node) const
```

AST · строки 960–974

```
962 Вызывает ensure(Column.GetId() == FTimersViewColumns::PercentageExclusiveInclusiveTimeColumnID)
963 Если (Node.Is<FTimerNode>())
965   Объявляет — const FTimerNode& TimerNode = Node.As<FTimerNode>();
966   Объявляет — const double InclTime = TimerNode.GetAggregatedStats().TotalInclusiveTime;
967   Если (InclTime > 0.0)
969     Объявляет — const double ExclTime = TimerNode.GetAggregatedStats().TotalExclusiveTime;
970     Возвращает TOptional<FTableCellValue>(FTableCellValue(ExclTime / InclTime))
973 Возвращает TOptional<FTableCellValue>()
```

<a id="sym-979484"></a>

## UE::Insights::TimingProfiler::FTimersViewColumnFactory::CreateMaxExclusiveTimeColumn

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/TimersViewColumnFactory.cpp, строка 993 · function

```
TSharedRef<FTableColumn> UE::Insights::TimingProfiler::FTimersViewColumnFactory::CreateMaxExclusiveTimeColumn()
```

AST · строки 993–1048

```
995 Объявляет — TSharedRef<FTimersTableColumn> ColumnRef = MakeShared<FTimersTableColumn>(FTimersViewColumns::MaxExclusiveTimeColumnID);
996 Объявляет — FTimersTableColumn& Column = *ColumnRef;
998 Вызывает Column.SetShortName(LOCTEXT("MaxExclusiveTime_ColumnName", "E.Max"))
999 Вызывает Column.SetTitleName(LOCTEXT("MaxExclusiveTime_ColumnTitle", "Max Exclusive Time (ms)"))
1001 Вызывает Column.SetDescription(ETimerAggregationMode::Instance, LOCTEXT("MaxExclusiveTime_ColumnDesc", "Maximum exclusive duration of selected timer's instances, in milliseconds"))
1004 Вызывает Column.SetDescription(ETimerAggregationMode::GameFrame, LOCTEXT("MaxExclusiveTime_GameFrameColumnDesc", "Game Frame Maximum Exclusive Duration\n" "Exclusive duration is computed for a single frame as the sum of exclusive duration of all instances of the timer in the respective frame.\n" "The maximum is selected from these per-frame exclusive durations.\n" "Unit is milliseconds."))
1010 Вызывает Column.SetDescription(ETimerAggregationMode::RenderingFrame, LOCTEXT("MaxExclusiveTime_RenderingFrameColumnDesc", "Rendering Frame Maximum Exclusive Duration\n" "Exclusive duration is computed for a single frame as the sum of exclusive duration of all instances of the timer in the respective frame.\n" "The maximum is selected from these per-frame exclusive durations.\n" "Unit is milliseconds."))
1017 Вызывает Column.SetFlags(ETableColumnFlags::CanBeHidden | //ETableColumnFlags::ShouldBeVisible | ETableColumnFlags::CanBeFiltered)
1021 Вызывает Column.SetHorizontalAlignment(HAlign_Right)
1022 Вызывает Column.SetInitialWidth(TimeMsColumnInitialWidth)
1024 Вызывает Column.SetDataType(ETableCellDataType::Double)
1026 Операция — class FMaxExclusiveTimeValueGetter : public FTableCellValueGetter { public: virtual const TOptional<FTableCellValue> GetValue(const FTableColumn& Column, const FBaseTreeNode& Node) const { ensure(Column.GetId() == FTimersViewColumns::MaxExclusiveTimeColumnID); const FTimerNode& TimerNode = static_cast<const FTimerNode&>(Node); return TOptional<FTableCellValue>(FTableCellValue(TimerNode.GetAggregatedStats().MaxExclusiveTime)); } }
1037 Объявляет — TSharedRef<ITableCellValueGetter> Getter = MakeShared<FMaxExclusiveTimeValueGetter>();
1038 Вызывает Column.SetValueGetter(Getter)
1040 Объявляет — TSharedRef<ITableCellValueFormatter> Formatter = MakeShared<FDoubleValueFormatterAsTimeMs>();
1041 Вызывает Column.SetValueFormatter(Formatter)
1043 Объявляет — TSharedRef<ITableCellValueSorter> Sorter = MakeShared<FSorterByDoubleValue>(ColumnRef);
1044 Вызывает Column.SetValueSorter(Sorter)
1045 Вызывает Column.SetInitialSortMode(EColumnSortMode::Descending)
1047 Возвращает ColumnRef
```

<a id="sym-979485"></a>

## UE::Insights::TimingProfiler::FTimersViewColumnFactory::CreateMaxExclusiveTimeColumn::FMaxExclusiveTimeValueGetter::GetValue

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/TimersViewColumnFactory.cpp, строка 1029 · function

```
const TOptional<FTableCellValue> UE::Insights::TimingProfiler::FTimersViewColumnFactory::CreateMaxExclusiveTimeColumn::FMaxExclusiveTimeValueGetter::GetValue(const FTableColumn & Column,const FBaseTreeNode & Node) const
```

AST · строки 1029–1034

```
1031 Вызывает ensure(Column.GetId() == FTimersViewColumns::MaxExclusiveTimeColumnID)
1032 Объявляет — const FTimerNode& TimerNode = static_cast<const FTimerNode&>(Node);
1033 Возвращает TOptional<FTableCellValue>(FTableCellValue(TimerNode.GetAggregatedStats().MaxExclusiveTime))
```

<a id="sym-979486"></a>

## UE::Insights::TimingProfiler::FTimersViewColumnFactory::CreateAverageExclusiveTimeColumn

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/TimersViewColumnFactory.cpp, строка 1052 · function

```
TSharedRef<FTableColumn> UE::Insights::TimingProfiler::FTimersViewColumnFactory::CreateAverageExclusiveTimeColumn()
```

AST · строки 1052–1107

```
1054 Объявляет — TSharedRef<FTimersTableColumn> ColumnRef = MakeShared<FTimersTableColumn>(FTimersViewColumns::AverageExclusiveTimeColumnID);
1055 Объявляет — FTimersTableColumn& Column = *ColumnRef;
1057 Вызывает Column.SetShortName(LOCTEXT("AvgExclusiveTime_ColumnName", "E.Avg"))
1058 Вызывает Column.SetTitleName(LOCTEXT("AvgExclusiveTime_ColumnTitle", "Average Exclusive Time (ms)"))
1060 Вызывает Column.SetDescription(ETimerAggregationMode::Instance, LOCTEXT("AvgExclusiveTime_ColumnDesc", "Average exclusive duration of selected timer's instances, in milliseconds"))
1063 Вызывает Column.SetDescription(ETimerAggregationMode::GameFrame, LOCTEXT("AvgExclusiveTime_GameFrameColumnDesc", "Game Frame Average Exclusive Duration\n" "Exclusive duration is computed for a single frame as the sum of exclusive duration of all instances of the timer in the respective frame.\n" "The average is computed from these per-frame exclusive durations.\n" "Unit is milliseconds."))
1069 Вызывает Column.SetDescription(ETimerAggregationMode::RenderingFrame, LOCTEXT("AvgExclusiveTime_RenderingFrameColumnDesc", "Rendering Frame Average Exclusive Duration\n" "Exclusive duration is computed for a single frame as the sum of exclusive duration of all instances of the timer in the respective frame.\n" "The average is computed from these per-frame exclusive durations.\n" "Unit is milliseconds."))
1076 Вызывает Column.SetFlags(ETableColumnFlags::CanBeHidden | //ETableColumnFlags::ShouldBeVisible | ETableColumnFlags::CanBeFiltered)
1080 Вызывает Column.SetHorizontalAlignment(HAlign_Right)
1081 Вызывает Column.SetInitialWidth(TimeMsColumnInitialWidth)
1083 Вызывает Column.SetDataType(ETableCellDataType::Double)
1085 Операция — class FAverageExclusiveTimeValueGetter : public FTableCellValueGetter { public: virtual const TOptional<FTableCellValue> GetValue(const FTableColumn& Column, const FBaseTreeNode& Node) const { ensure(Column.GetId() == FTimersViewColumns::AverageExclusiveTimeColumnID); const FTimerNode& TimerNode = static_cast<const FTimerNode&>(Node); return TOptional<FTableCellValue>(FTableCellValue(TimerNode.GetAggregatedStats().AverageExclusiveTime)); } }
1096 Объявляет — TSharedRef<ITableCellValueGetter> Getter = MakeShared<FAverageExclusiveTimeValueGetter>();
1097 Вызывает Column.SetValueGetter(Getter)
1099 Объявляет — TSharedRef<ITableCellValueFormatter> Formatter = MakeShared<FDoubleValueFormatterAsTimeMs>();
1100 Вызывает Column.SetValueFormatter(Formatter)
1102 Объявляет — TSharedRef<ITableCellValueSorter> Sorter = MakeShared<FSorterByDoubleValue>(ColumnRef);
1103 Вызывает Column.SetValueSorter(Sorter)
1104 Вызывает Column.SetInitialSortMode(EColumnSortMode::Descending)
1106 Возвращает ColumnRef
```

<a id="sym-979487"></a>

## UE::Insights::TimingProfiler::FTimersViewColumnFactory::CreateAverageExclusiveTimeColumn::FAverageExclusiveTimeValueGetter::GetValue

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/TimersViewColumnFactory.cpp, строка 1088 · function

```
const TOptional<FTableCellValue> UE::Insights::TimingProfiler::FTimersViewColumnFactory::CreateAverageExclusiveTimeColumn::FAverageExclusiveTimeValueGetter::GetValue(const FTableColumn & Column,const FBaseTreeNode & Node) const
```

AST · строки 1088–1093

```
1090 Вызывает ensure(Column.GetId() == FTimersViewColumns::AverageExclusiveTimeColumnID)
1091 Объявляет — const FTimerNode& TimerNode = static_cast<const FTimerNode&>(Node);
1092 Возвращает TOptional<FTableCellValue>(FTableCellValue(TimerNode.GetAggregatedStats().AverageExclusiveTime))
```

<a id="sym-979488"></a>

## UE::Insights::TimingProfiler::FTimersViewColumnFactory::CreateMedianExclusiveTimeColumn

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/TimersViewColumnFactory.cpp, строка 1111 · function

```
TSharedRef<FTableColumn> UE::Insights::TimingProfiler::FTimersViewColumnFactory::CreateMedianExclusiveTimeColumn()
```

AST · строки 1111–1166

```
1113 Объявляет — TSharedRef<FTimersTableColumn> ColumnRef = MakeShared<FTimersTableColumn>(FTimersViewColumns::MedianExclusiveTimeColumnID);
1114 Объявляет — FTimersTableColumn& Column = *ColumnRef;
1116 Вызывает Column.SetShortName(LOCTEXT("MedExclusiveTime_ColumnName", "E.Med"))
1117 Вызывает Column.SetTitleName(LOCTEXT("MedExclusiveTime_ColumnTitle", "Median Exclusive Time (ms)"))
1119 Вызывает Column.SetDescription(ETimerAggregationMode::Instance, LOCTEXT("MedExclusiveTime_ColumnDesc", "Median exclusive duration of selected timer's instances, in milliseconds"))
1122 Вызывает Column.SetDescription(ETimerAggregationMode::GameFrame, LOCTEXT("MedExclusiveTime_GameFrameColumnDesc", "Game Frame Median Exclusive Duration\n" "Exclusive duration is computed for a single frame as the sum of exclusive duration of all instances of the timer in the respective frame.\n" "The median is computed from these per-frame exclusive durations.\n" "Unit is milliseconds."))
1128 Вызывает Column.SetDescription(ETimerAggregationMode::RenderingFrame, LOCTEXT("MedExclusiveTime_RenderingFrameColumnDesc", "Rendering Frame Median Exclusive Duration\n" "Exclusive duration is computed for a single frame as the sum of exclusive duration of all instances of the timer in the respective frame.\n" "The median is computed from these per-frame exclusive durations.\n" "Unit is milliseconds."))
1135 Вызывает Column.SetFlags(ETableColumnFlags::CanBeHidden | //ETableColumnFlags::ShouldBeVisible | ETableColumnFlags::CanBeFiltered)
1139 Вызывает Column.SetHorizontalAlignment(HAlign_Right)
1140 Вызывает Column.SetInitialWidth(TimeMsColumnInitialWidth)
1142 Вызывает Column.SetDataType(ETableCellDataType::Double)
1144 Операция — class FMedianExclusiveTimeValueGetter : public FTableCellValueGetter { public: virtual const TOptional<FTableCellValue> GetValue(const FTableColumn& Column, const FBaseTreeNode& Node) const { ensure(Column.GetId() == FTimersViewColumns::MedianExclusiveTimeColumnID); const FTimerNode& TimerNode = static_cast<const FTimerNode&>(Node); return TOptional<FTableCellValue>(FTableCellValue(TimerNode.GetAggregatedStats().MedianExclusiveTime)); } }
1155 Объявляет — TSharedRef<ITableCellValueGetter> Getter = MakeShared<FMedianExclusiveTimeValueGetter>();
1156 Вызывает Column.SetValueGetter(Getter)
1158 Объявляет — TSharedRef<ITableCellValueFormatter> Formatter = MakeShared<FDoubleValueFormatterAsTimeMs>();
1159 Вызывает Column.SetValueFormatter(Formatter)
1161 Объявляет — TSharedRef<ITableCellValueSorter> Sorter = MakeShared<FSorterByDoubleValue>(ColumnRef);
1162 Вызывает Column.SetValueSorter(Sorter)
1163 Вызывает Column.SetInitialSortMode(EColumnSortMode::Descending)
1165 Возвращает ColumnRef
```

<a id="sym-979489"></a>

## UE::Insights::TimingProfiler::FTimersViewColumnFactory::CreateMedianExclusiveTimeColumn::FMedianExclusiveTimeValueGetter::GetValue

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/TimersViewColumnFactory.cpp, строка 1147 · function

```
const TOptional<FTableCellValue> UE::Insights::TimingProfiler::FTimersViewColumnFactory::CreateMedianExclusiveTimeColumn::FMedianExclusiveTimeValueGetter::GetValue(const FTableColumn & Column,const FBaseTreeNode & Node) const
```

AST · строки 1147–1152

```
1149 Вызывает ensure(Column.GetId() == FTimersViewColumns::MedianExclusiveTimeColumnID)
1150 Объявляет — const FTimerNode& TimerNode = static_cast<const FTimerNode&>(Node);
1151 Возвращает TOptional<FTableCellValue>(FTableCellValue(TimerNode.GetAggregatedStats().MedianExclusiveTime))
```

<a id="sym-979490"></a>

## UE::Insights::TimingProfiler::FTimersViewColumnFactory::CreateMinExclusiveTimeColumn

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/TimersViewColumnFactory.cpp, строка 1170 · function

```
TSharedRef<FTableColumn> UE::Insights::TimingProfiler::FTimersViewColumnFactory::CreateMinExclusiveTimeColumn()
```

AST · строки 1170–1225

```
1172 Объявляет — TSharedRef<FTimersTableColumn> ColumnRef = MakeShared<FTimersTableColumn>(FTimersViewColumns::MinExclusiveTimeColumnID);
1173 Объявляет — FTimersTableColumn& Column = *ColumnRef;
1175 Вызывает Column.SetShortName(LOCTEXT("MinExclusiveTime_ColumnName", "E.Min"))
1176 Вызывает Column.SetTitleName(LOCTEXT("MinExclusiveTime_ColumnTitle", "Min Exclusive Time (ms)"))
1178 Вызывает Column.SetDescription(ETimerAggregationMode::Instance, LOCTEXT("MinExclusiveTime_ColumnDesc", "Minimum exclusive duration of selected timer's instances, in milliseconds"))
1181 Вызывает Column.SetDescription(ETimerAggregationMode::GameFrame, LOCTEXT("MinExclusiveTime_GameFrameColumnDesc", "Game Frame Minimum Exclusive Duration\n" "Exclusive duration is computed for a single frame as the sum of exclusive duration of all instances of the timer in the respective frame.\n" "The minimum is selected from these per-frame exclusive durations.\n" "Unit is milliseconds."))
1187 Вызывает Column.SetDescription(ETimerAggregationMode::RenderingFrame, LOCTEXT("MinExclusiveTime_RenderingFrameColumnDesc", "Rendering Frame Minimum Exclusive Duration\n" "Exclusive duration is computed for a single frame as the sum of exclusive duration of all instances of the timer in the respective frame.\n" "The minimum is selected from these per-frame exclusive durations.\n" "Unit is milliseconds."))
1194 Вызывает Column.SetFlags(ETableColumnFlags::CanBeHidden | //ETableColumnFlags::ShouldBeVisible | ETableColumnFlags::CanBeFiltered)
1198 Вызывает Column.SetHorizontalAlignment(HAlign_Right)
1199 Вызывает Column.SetInitialWidth(TimeMsColumnInitialWidth)
1201 Вызывает Column.SetDataType(ETableCellDataType::Double)
1203 Операция — class FMinExclusiveTimeValueGetter : public FTableCellValueGetter { public: virtual const TOptional<FTableCellValue> GetValue(const FTableColumn& Column, const FBaseTreeNode& Node) const { ensure(Column.GetId() == FTimersViewColumns::MinExclusiveTimeColumnID); const FTimerNode& TimerNode = static_cast<const FTimerNode&>(Node); return TOptional<FTableCellValue>(FTableCellValue(TimerNode.GetAggregatedStats().MinExclusiveTime)); } }
1214 Объявляет — TSharedRef<ITableCellValueGetter> Getter = MakeShared<FMinExclusiveTimeValueGetter>();
1215 Вызывает Column.SetValueGetter(Getter)
1217 Объявляет — TSharedRef<ITableCellValueFormatter> Formatter = MakeShared<FDoubleValueFormatterAsTimeMs>();
1218 Вызывает Column.SetValueFormatter(Formatter)
1220 Объявляет — TSharedRef<ITableCellValueSorter> Sorter = MakeShared<FSorterByDoubleValue>(ColumnRef);
1221 Вызывает Column.SetValueSorter(Sorter)
1222 Вызывает Column.SetInitialSortMode(EColumnSortMode::Descending)
1224 Возвращает ColumnRef
```

<a id="sym-979491"></a>

## UE::Insights::TimingProfiler::FTimersViewColumnFactory::CreateMinExclusiveTimeColumn::FMinExclusiveTimeValueGetter::GetValue

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/TimersViewColumnFactory.cpp, строка 1206 · function

```
const TOptional<FTableCellValue> UE::Insights::TimingProfiler::FTimersViewColumnFactory::CreateMinExclusiveTimeColumn::FMinExclusiveTimeValueGetter::GetValue(const FTableColumn & Column,const FBaseTreeNode & Node) const
```

AST · строки 1206–1211

```
1208 Вызывает ensure(Column.GetId() == FTimersViewColumns::MinExclusiveTimeColumnID)
1209 Объявляет — const FTimerNode& TimerNode = static_cast<const FTimerNode&>(Node);
1210 Возвращает TOptional<FTableCellValue>(FTableCellValue(TimerNode.GetAggregatedStats().MinExclusiveTime))
```

<a id="sym-979492"></a>

## UE::Insights::TimingProfiler::FTimersTableColumn::FTimersTableColumn

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/TimersViewColumnFactory.h, строка 60 · function

```
UE::Insights::TimingProfiler::FTimersTableColumn::FTimersTableColumn(const FName InId)
```

AST · строки 60–62

```
61 Инициализирует — : FTableColumn(InId)
62 Пустое тело функции.
```

<a id="sym-979493"></a>

## UE::Insights::TimingProfiler::FTimersTableColumn::GetDescription

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/TimersViewColumnFactory.h, строка 64 · function

```
FText UE::Insights::TimingProfiler::FTimersTableColumn::GetDescription(ETimerAggregationMode InAggregationMode) const
```

AST · строки 64–75

```
66 Выбор ветви — switch (InAggregationMode)
68   Ветка ETimerAggregationMode::GameFrame
69     Возвращает GameFrame_Description
70   Ветка ETimerAggregationMode::RenderingFrame
71     Возвращает RenderingFrame_Description
72   Ветка default
73     Возвращает FTableColumn::GetDescription()
```

<a id="sym-979494"></a>

## UE::Insights::TimingProfiler::FTimersTableColumn::SetDescription

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/TimersViewColumnFactory.h, строка 77 · function

```
void UE::Insights::TimingProfiler::FTimersTableColumn::SetDescription(ETimerAggregationMode InAggregationMode,FText InDescription)
```

AST · строки 77–93

```
79 Выбор ветви — switch (InAggregationMode)
81   Ветка ETimerAggregationMode::GameFrame
82     Записывает в GameFrame_Description значение InDescription
83     Выходит из ближайшего цикла или switch — break;
84   Ветка ETimerAggregationMode::RenderingFrame
85     Записывает в RenderingFrame_Description значение InDescription
86     Выходит из ближайшего цикла или switch — break;
87   Ветка ETimerAggregationMode::Instance
88     Вызывает FTableColumn::SetDescription(InDescription)
89     Выходит из ближайшего цикла или switch — break;
90   Ветка default
91     Вызывает ensure(0)
```

<a id="sym-979495"></a>

## UE::Insights::TimingProfiler::FTimersViewColumnFactory::CreateTimersViewColumns

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/TimersViewColumnFactory.h, строка 105 · prototype

```
void UE::Insights::TimingProfiler::FTimersViewColumnFactory::CreateTimersViewColumns(TArray<TSharedRef<FTableColumn>> & Columns)
```

[Разбор связанной реализации](symbols-0980.md#sym-979450)

<a id="sym-979496"></a>

## UE::Insights::TimingProfiler::FTimersViewColumnFactory::CreateCallersViewColumns

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/TimersViewColumnFactory.h, строка 106 · prototype

```
void UE::Insights::TimingProfiler::FTimersViewColumnFactory::CreateCallersViewColumns(TArray<TSharedRef<FTableColumn>> & Columns)
```

[Разбор связанной реализации](symbols-0980.md#sym-979451)

<a id="sym-979497"></a>

## UE::Insights::TimingProfiler::FTimersViewColumnFactory::CreateCalleesViewColumns

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/TimersViewColumnFactory.h, строка 107 · prototype

```
void UE::Insights::TimingProfiler::FTimersViewColumnFactory::CreateCalleesViewColumns(TArray<TSharedRef<FTableColumn>> & Columns)
```

[Разбор связанной реализации](symbols-0980.md#sym-979452)

<a id="sym-979498"></a>

## UE::Insights::TimingProfiler::FTimersViewColumnFactory::CreateNameColumn

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/TimersViewColumnFactory.h, строка 109 · prototype

```
TSharedRef<FTableColumn> UE::Insights::TimingProfiler::FTimersViewColumnFactory::CreateNameColumn()
```

[Разбор связанной реализации](symbols-0980.md#sym-979453)

<a id="sym-979499"></a>

## UE::Insights::TimingProfiler::FTimersViewColumnFactory::CreateIdColumn

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/TimersViewColumnFactory.h, строка 110 · prototype

```
TSharedRef<FTableColumn> UE::Insights::TimingProfiler::FTimersViewColumnFactory::CreateIdColumn()
```

[Разбор связанной реализации](symbols-0980.md#sym-979454)

<a id="sym-979500"></a>

## UE::Insights::TimingProfiler::FTimersViewColumnFactory::CreateMetaGroupNameColumn

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/TimersViewColumnFactory.h, строка 111 · prototype

```
TSharedRef<FTableColumn> UE::Insights::TimingProfiler::FTimersViewColumnFactory::CreateMetaGroupNameColumn()
```

[Разбор связанной реализации](symbols-0980.md#sym-979456)

<a id="sym-979501"></a>

## UE::Insights::TimingProfiler::FTimersViewColumnFactory::CreateTypeColumn

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/TimersViewColumnFactory.h, строка 112 · prototype

```
TSharedRef<FTableColumn> UE::Insights::TimingProfiler::FTimersViewColumnFactory::CreateTypeColumn()
```

[Разбор связанной реализации](symbols-0980.md#sym-979458)

<a id="sym-979502"></a>

## UE::Insights::TimingProfiler::FTimersViewColumnFactory::CreateInstanceCountColumn

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/TimersViewColumnFactory.h, строка 113 · prototype

```
TSharedRef<FTableColumn> UE::Insights::TimingProfiler::FTimersViewColumnFactory::CreateInstanceCountColumn()
```

[Разбор связанной реализации](symbols-0980.md#sym-979460)

<a id="sym-979503"></a>

## UE::Insights::TimingProfiler::FTimersViewColumnFactory::CreateChildInstanceCountColumn

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/TimersViewColumnFactory.h, строка 114 · prototype

```
TSharedRef<FTableColumn> UE::Insights::TimingProfiler::FTimersViewColumnFactory::CreateChildInstanceCountColumn()
```

[Разбор связанной реализации](symbols-0980.md#sym-979462)

<a id="sym-979504"></a>

## UE::Insights::TimingProfiler::FTimersViewColumnFactory::CreateAverageInstanceCountColumn

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/TimersViewColumnFactory.h, строка 115 · prototype

```
TSharedRef<FTableColumn> UE::Insights::TimingProfiler::FTimersViewColumnFactory::CreateAverageInstanceCountColumn()
```

[Разбор связанной реализации](symbols-0980.md#sym-979464)

<a id="sym-979505"></a>

## UE::Insights::TimingProfiler::FTimersViewColumnFactory::CreateTotalInclusiveTimeColumn

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/TimersViewColumnFactory.h, строка 117 · prototype

```
TSharedRef<FTableColumn> UE::Insights::TimingProfiler::FTimersViewColumnFactory::CreateTotalInclusiveTimeColumn()
```

[Разбор связанной реализации](symbols-0980.md#sym-979466)

<a id="sym-979506"></a>

## UE::Insights::TimingProfiler::FTimersViewColumnFactory::CreateParentPercentageInclusiveTimeColumn

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/TimersViewColumnFactory.h, строка 118 · prototype

```
TSharedRef<FTableColumn> UE::Insights::TimingProfiler::FTimersViewColumnFactory::CreateParentPercentageInclusiveTimeColumn()
```

[Разбор связанной реализации](symbols-0980.md#sym-979468)

<a id="sym-979507"></a>

## UE::Insights::TimingProfiler::FTimersViewColumnFactory::CreateRootPercentageInclusiveTimeColumn

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/TimersViewColumnFactory.h, строка 119 · prototype

```
TSharedRef<FTableColumn> UE::Insights::TimingProfiler::FTimersViewColumnFactory::CreateRootPercentageInclusiveTimeColumn()
```

[Разбор связанной реализации](symbols-0980.md#sym-979470)

<a id="sym-979508"></a>

## UE::Insights::TimingProfiler::FTimersViewColumnFactory::CreateMaxInclusiveTimeColumn

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/TimersViewColumnFactory.h, строка 120 · prototype

```
TSharedRef<FTableColumn> UE::Insights::TimingProfiler::FTimersViewColumnFactory::CreateMaxInclusiveTimeColumn()
```

[Разбор связанной реализации](symbols-0980.md#sym-979472)

<a id="sym-979509"></a>

## UE::Insights::TimingProfiler::FTimersViewColumnFactory::CreateAverageInclusiveTimeColumn

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/TimersViewColumnFactory.h, строка 121 · prototype

```
TSharedRef<FTableColumn> UE::Insights::TimingProfiler::FTimersViewColumnFactory::CreateAverageInclusiveTimeColumn()
```

[Разбор связанной реализации](symbols-0980.md#sym-979474)

<a id="sym-979510"></a>

## UE::Insights::TimingProfiler::FTimersViewColumnFactory::CreateMedianInclusiveTimeColumn

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/TimersViewColumnFactory.h, строка 122 · prototype

```
TSharedRef<FTableColumn> UE::Insights::TimingProfiler::FTimersViewColumnFactory::CreateMedianInclusiveTimeColumn()
```

[Разбор связанной реализации](symbols-0980.md#sym-979476)

<a id="sym-979511"></a>

## UE::Insights::TimingProfiler::FTimersViewColumnFactory::CreateMinInclusiveTimeColumn

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/TimersViewColumnFactory.h, строка 123 · prototype

```
TSharedRef<FTableColumn> UE::Insights::TimingProfiler::FTimersViewColumnFactory::CreateMinInclusiveTimeColumn()
```

[Разбор связанной реализации](symbols-0980.md#sym-979478)

<a id="sym-979512"></a>

## UE::Insights::TimingProfiler::FTimersViewColumnFactory::CreateTotalExclusiveTimeColumn

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/TimersViewColumnFactory.h, строка 125 · prototype

```
TSharedRef<FTableColumn> UE::Insights::TimingProfiler::FTimersViewColumnFactory::CreateTotalExclusiveTimeColumn()
```

[Разбор связанной реализации](symbols-0980.md#sym-979480)

<a id="sym-979513"></a>

## UE::Insights::TimingProfiler::FTimersViewColumnFactory::CreatePercentageExclusiveInclusiveTimeColumn

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/TimersViewColumnFactory.h, строка 126 · prototype

```
TSharedRef<FTableColumn> UE::Insights::TimingProfiler::FTimersViewColumnFactory::CreatePercentageExclusiveInclusiveTimeColumn()
```

[Разбор связанной реализации](symbols-0980.md#sym-979482)

<a id="sym-979514"></a>

## UE::Insights::TimingProfiler::FTimersViewColumnFactory::CreateMaxExclusiveTimeColumn

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/TimersViewColumnFactory.h, строка 127 · prototype

```
TSharedRef<FTableColumn> UE::Insights::TimingProfiler::FTimersViewColumnFactory::CreateMaxExclusiveTimeColumn()
```

[Разбор связанной реализации](symbols-0980.md#sym-979484)

<a id="sym-979515"></a>

## UE::Insights::TimingProfiler::FTimersViewColumnFactory::CreateAverageExclusiveTimeColumn

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/TimersViewColumnFactory.h, строка 128 · prototype

```
TSharedRef<FTableColumn> UE::Insights::TimingProfiler::FTimersViewColumnFactory::CreateAverageExclusiveTimeColumn()
```

[Разбор связанной реализации](symbols-0980.md#sym-979486)

<a id="sym-979516"></a>

## UE::Insights::TimingProfiler::FTimersViewColumnFactory::CreateMedianExclusiveTimeColumn

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/TimersViewColumnFactory.h, строка 129 · prototype

```
TSharedRef<FTableColumn> UE::Insights::TimingProfiler::FTimersViewColumnFactory::CreateMedianExclusiveTimeColumn()
```

[Разбор связанной реализации](symbols-0980.md#sym-979488)

<a id="sym-979517"></a>

## UE::Insights::TimingProfiler::FTimersViewColumnFactory::CreateMinExclusiveTimeColumn

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/TimersViewColumnFactory.h, строка 130 · prototype

```
TSharedRef<FTableColumn> UE::Insights::TimingProfiler::FTimersViewColumnFactory::CreateMinExclusiveTimeColumn()
```

[Разбор связанной реализации](symbols-0980.md#sym-979490)

<a id="sym-979518"></a>

## UE::Insights::TimingProfiler::FTimingExporter::FTimingExporter

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/TimingExporter.cpp, строка 38 · function

```
UE::Insights::TimingProfiler::FTimingExporter::FTimingExporter(const TraceServices::IAnalysisSession & InSession)
```

AST · строки 38–41

```
39 Инициализирует — : Session(InSession)
40 Пустое тело функции.
```

<a id="sym-979519"></a>

## UE::Insights::TimingProfiler::FTimingExporter::~FTimingExporter

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/TimingExporter.cpp, строка 45 · function

```
UE::Insights::TimingProfiler::FTimingExporter::~FTimingExporter()
```

AST · строки 45–47

```
46 Пустое тело функции.
```

<a id="sym-979520"></a>

## UE::Insights::TimingProfiler::FTimingExporter::OpenExportFile

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/TimingExporter.cpp, строка 51 · function

```
TUniquePtr<IFileHandle> UE::Insights::TimingProfiler::FTimingExporter::OpenExportFile(const TCHAR * InFilename) const
```

AST · строки 51–64

```
53 Объявляет — IPlatformFile& PlatformFile = FPlatformFileManager::Get().GetPlatformFile();
55 Объявляет — FString Path = FPaths::GetPath(InFilename);
56 Если (!PlatformFile.DirectoryExists(*Path))
58   Вызывает PlatformFile.CreateDirectoryTree(*Path)
61 Объявляет — TUniquePtr<IFileHandle> ExportFileHandle{ PlatformFile.OpenWrite(InFilename) };
63 Возвращает ExportFileHandle
```

<a id="sym-979521"></a>

## UE::Insights::TimingProfiler::FTimingExporter::Error

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/TimingExporter.cpp, строка 68 · function

```
void UE::Insights::TimingProfiler::FTimingExporter::Error(const TCHAR * InTitle,const TCHAR * InMessage) const
```

AST · строки 68–75

```
70 Объявляет — FName LogListingName = FTimingProfilerManager::Get()->GetLogListingName();
71 Объявляет — FMessageLog ReportMessageLog((LogListingName != NAME_None) ? LogListingName : TEXT("Insights"));
72 Вызывает ReportMessageLog.Error(FText::FromString(InTitle))
73 Вызывает ReportMessageLog.Error(FText::FromString(InMessage))
74 Вызывает ReportMessageLog.Notify()
```

<a id="sym-979522"></a>

## UE::Insights::TimingProfiler::FTimingExporter::ExportThreadsAsText

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/TimingExporter.cpp, строка 79 · function

```
int32 UE::Insights::TimingProfiler::FTimingExporter::ExportThreadsAsText(const FString & Filename,FExportThreadsParams & Params) const
```

AST · строки 79–212

```
81 Объявляет — const TCHAR* ErrorTitle = TEXT("Failed to export threads!");
83 Если (Params.Columns != nullptr)
85   Вызывает Error(ErrorTitle, TEXT("Custom list of columns is not yet supported!"))
86   Возвращает -1
89 Объявляет — FStopwatch Stopwatch;
90 Вызывает Stopwatch.Start()
92 Объявляет — TUniquePtr<IFileHandle> ExportFileHandle = OpenExportFile(*Filename);
93 Если (!ExportFileHandle)
95   Вызывает Error(ErrorTitle, *FString::Printf(TEXT("Cannot write the export file (\"%s\")."), *Filename))
96   Возвращает -1
98 Объявляет — bool bIsCSV = Filename.EndsWith(TEXT(".csv"));
99 Объявляет — FUtf8FileWriter Writer(ExportFileHandle.Get(), bIsCSV);
103 Вызывает Writer.Append(UTF8TEXTVIEW("Id"))
104 Вызывает Writer.AppendSeparator()
105 Вызывает Writer.Append(UTF8TEXTVIEW("Name"))
106 Вызывает Writer.AppendSeparator()
107 Вызывает Writer.Append(UTF8TEXTVIEW("Group"))
108 Вызывает Writer.AppendLineEnd()
111 Объявляет — int32 ThreadCount = 0;
117 Вызывает Writer.AppendValue(FGpuTimingTrack::Gpu1ThreadId)
118 Вызывает Writer.AppendSeparator()
119 Вызывает Writer.Append(UTF8TEXTVIEW("GPU1"))
120 Вызывает Writer.AppendSeparator()
121 Вызывает Writer.Append(UTF8TEXTVIEW("GPU"))
122 Вызывает Writer.AppendLineEnd()
123 Операция — ++ThreadCount
125 Вызывает Writer.AppendValue(FGpuTimingTrack::Gpu2ThreadId)
126 Вызывает Writer.AppendSeparator()
127 Вызывает Writer.Append(UTF8TEXTVIEW("GPU2"))
128 Вызывает Writer.AppendSeparator()
129 Вызывает Writer.Append(UTF8TEXTVIEW("GPU"))
130 Вызывает Writer.AppendLineEnd()
131 Операция — ++ThreadCount
136 Вызывает Writer.AppendValue(FVerseTimingTrack::VerseThreadId)
137 Вызывает Writer.AppendSeparator()
138 Вызывает Writer.Append(UTF8TEXTVIEW("VerseSampling"))
139 Вызывает Writer.AppendSeparator()
140 Вызывает Writer.Append(UTF8TEXTVIEW("Verse"))
141 Вызывает Writer.AppendLineEnd()
142 Операция — ++ThreadCount
147 Объявляет — TraceServices::FAnalysisSessionReadScope SessionReadScope(Session);
149 Объявляет — const TraceServices::IFrameProvider& FramesProvider = TraceServices::ReadFrameProvider(Session);
150 Цикл — for (uint32 FrameType = 0; FrameType < (uint32)ETraceFrameType::TraceFrameType_Count; ++FrameType)
152   Вызывает Writer.AppendValue(GetFrameTypeNonCollidingId(FrameType))
153   Вызывает Writer.AppendSeparator()
154   Вызывает Writer.Append(FFrameTimingTrack::GetFrameTrackName(FrameType))
155   Вызывает Writer.AppendSeparator()
156   Вызывает Writer.Append(UTF8TEXTVIEW("Frame Tracks"))
157   Вызывает Writer.AppendLineEnd()
158   Операция — ++ThreadCount
164 Объявляет — const TraceServices::ITimingProfilerProvider* TimingProfilerProvider = TraceServices::ReadTimingProfilerProvider(Session);
165 Если (TimingProfilerProvider)
167   Объявляет — TraceServices::FAnalysisSessionReadScope SessionReadScope(Session);
169   Вызывает TimingProfilerProvider->EnumerateGpuQueues( [&](const TraceServices::FGpuQueueInfo& QueueInfo) { Writer.AppendValue(GetNonCollidingId(QueueInfo.Id)); Writer.AppendSeparator(); Writer.AppendValue(QueueInfo.GetDisplayName()); Writer.AppendSeparator(); Writer.Append(UTF8TEXTVIEW("GPU")); Writer.AppendLineEnd(); ++ThreadCount; })
185 Объявляет — TraceServices::FAnalysisSessionReadScope SessionReadScope(Session);
187 Объявляет — const TraceServices::IThreadProvider& ThreadProvider = TraceServices::ReadThreadProvider(Session);
189 Вызывает ThreadProvider.EnumerateThreads( [&](const TraceServices::FThreadInfo& ThreadInfo) { Writer.AppendValue(ThreadInfo.Id); Writer.AppendSeparator(); Writer.AppendValue(ThreadInfo.Name); Writer.AppendSeparator(); Writer.AppendValue(ThreadInfo.GroupName); Writer.AppendLineEnd(); ++ThreadCount; })
203 Вызывает Writer.Flush()
204 Вызывает ExportFileHandle->Flush()
205 Вызывает ExportFileHandle.Reset()
207 Вызывает Stopwatch.Stop()
208 Объявляет — const double TotalTime = Stopwatch.GetAccumulatedTime();
209 Вызывает UE_LOGF(TraceInsights, Log, "Exported %d threads to file in %.3fs (\"%ls\").", ThreadCount, TotalTime, *Filename)
211 Возвращает ThreadCount
```

<a id="sym-979523"></a>

## UE::Insights::TimingProfiler::FTimingExporter::ExportThreadsAsText::__anon211efddd0102

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/TimingExporter.cpp, строка 171 · function

```
UE::Insights::TimingProfiler::FTimingExporter::ExportThreadsAsText::__anon211efddd0102(const TraceServices::FGpuQueueInfo& QueueInfo)
```

Лямбда AST · строки 171–179

```
170 Захват лямбды — [&]
172 Вызывает Writer.AppendValue(GetNonCollidingId(QueueInfo.Id))
173 Вызывает Writer.AppendSeparator()
174 Вызывает Writer.AppendValue(QueueInfo.GetDisplayName())
175 Вызывает Writer.AppendSeparator()
176 Вызывает Writer.Append(UTF8TEXTVIEW("GPU"))
177 Вызывает Writer.AppendLineEnd()
178 Операция — ++ThreadCount
```

<a id="sym-979524"></a>

## UE::Insights::TimingProfiler::FTimingExporter::ExportThreadsAsText::__anon211efddd0202

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/TimingExporter.cpp, строка 191 · function

```
UE::Insights::TimingProfiler::FTimingExporter::ExportThreadsAsText::__anon211efddd0202(const TraceServices::FThreadInfo& ThreadInfo)
```

Лямбда AST · строки 191–199

```
190 Захват лямбды — [&]
192 Вызывает Writer.AppendValue(ThreadInfo.Id)
193 Вызывает Writer.AppendSeparator()
194 Вызывает Writer.AppendValue(ThreadInfo.Name)
195 Вызывает Writer.AppendSeparator()
196 Вызывает Writer.AppendValue(ThreadInfo.GroupName)
197 Вызывает Writer.AppendLineEnd()
198 Операция — ++ThreadCount
```

<a id="sym-979525"></a>

## UE::Insights::TimingProfiler::FTimingExporter::ExportTimersAsText

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/TimingExporter.cpp, строка 216 · function

```
int32 UE::Insights::TimingProfiler::FTimingExporter::ExportTimersAsText(const FString & Filename,FExportTimersParams & Params) const
```

AST · строки 216–322

```
218 Объявляет — const TCHAR* ErrorTitle = TEXT("Failed to export timers!");
220 Если (Params.Columns != nullptr)
222   Вызывает Error(ErrorTitle, TEXT("Custom list of columns is not yet supported!"))
223   Возвращает -1
226 Объявляет — FStopwatch Stopwatch;
227 Вызывает Stopwatch.Start()
229 Объявляет — TUniquePtr<IFileHandle> ExportFileHandle = OpenExportFile(*Filename);
230 Если (!ExportFileHandle)
232   Вызывает Error(ErrorTitle, *FString::Printf(TEXT("Cannot write the export file (\"%s\")."), *Filename))
233   Возвращает -1
235 Объявляет — bool bIsCSV = Filename.EndsWith(TEXT(".csv"));
236 Объявляет — FUtf8FileWriter Writer(ExportFileHandle.Get(), bIsCSV);
240 Вызывает Writer.Append(UTF8TEXTVIEW("Id"))
241 Вызывает Writer.AppendSeparator()
242 Вызывает Writer.Append(UTF8TEXTVIEW("Type"))
243 Вызывает Writer.AppendSeparator()
244 Вызывает Writer.Append(UTF8TEXTVIEW("Name"))
245 Вызывает Writer.AppendSeparator()
246 Вызывает Writer.Append(UTF8TEXTVIEW("File"))
247 Вызывает Writer.AppendSeparator()
248 Вызывает Writer.Append(UTF8TEXTVIEW("Line"))
249 Вызывает Writer.AppendLineEnd()
252 Объявляет — const TraceServices::ITimingProfilerProvider* TimingProfilerProvider = TraceServices::ReadTimingProfilerProvider(Session);
253 Если (!TimingProfilerProvider)
255   Вызывает Error(ErrorTitle, TEXT("Unable to access TimingProfilerProvider."))
256   Возвращает -1
259 Объявляет — uint32 TimerCount = 0;
263 Объявляет — TraceServices::FAnalysisSessionReadScope SessionReadScope(Session);
265 Объявляет — const TraceServices::ITimingProfilerTimerReader& TimerReader = TimingProfilerProvider->GetTimerReader();
267 Записывает в TimerCount значение TimerReader.GetTimerCount()
268 Цикл — for (uint32 TimerIndex = 0; TimerIndex < TimerCount; ++TimerIndex)
270   Объявляет — const TraceServices::FTimingProfilerTimer& Timer = *(TimerReader.GetTimer(TimerIndex));
271   Вызывает Writer.AppendValue(Timer.Id)
272   Вызывает Writer.AppendSeparator()
273   Выбор ветви — switch (Timer.Type)
275     Ветка TraceServices::ETimingProfilerTimerType::GpuScope
276       Вызывает Writer.Append(UTF8TEXTVIEW("GPU"))
277       Выходит из ближайшего цикла или switch — break;
278     Ветка TraceServices::ETimingProfilerTimerType::CpuScope
279       Вызывает Writer.Append(UTF8TEXTVIEW("CPU"))
280       Выходит из ближайшего цикла или switch — break;
281     Ветка TraceServices::ETimingProfilerTimerType::CpuSampling
282       Вызывает Writer.Append(UTF8TEXTVIEW("CpuSampling"))
283       Выходит из ближайшего цикла или switch — break;
284     Ветка TraceServices::ETimingProfilerTimerType::VerseSampling
285       Вызывает Writer.Append(UTF8TEXTVIEW("VerseSampling"))
286       Выходит из ближайшего цикла или switch — break;
287     Ветка default
288       Вызывает Writer.Append(UTF8TEXTVIEW("Unknown"))
289       Выходит из ближайшего цикла или switch — break;
291   Вызывает Writer.AppendSeparator()
292   Если (Params.bShowFormatInTimerNames)
294     Объявляет — TStringBuilder<1024> NameStringBuilder;
295     Вызывает TimingProfilerProvider->MakeTimerDisplayName(Timer, NameStringBuilder)
296     Вызывает Writer.AppendValue(NameStringBuilder.ToView())
298   Иначе
300     Вызывает Writer.AppendValue(Timer.Name)
302   Вызывает Writer.AppendSeparator()
303   Если (Timer.File)
305     Вызывает Writer.AppendValue(Timer.File)
307   Вызывает Writer.AppendSeparator()
308   Вызывает Writer.AppendValue(Timer.Line)
309   Вызывает Writer.AppendLineEnd()
313 Вызывает Writer.Flush()
314 Вызывает ExportFileHandle->Flush()
315 Вызывает ExportFileHandle.Reset()
317 Вызывает Stopwatch.Stop()
318 Объявляет — const double TotalTime = Stopwatch.GetAccumulatedTime();
319 Вызывает UE_LOGF(TraceInsights, Log, "Exported %u timers to file in %.3fs (\"%ls\").", TimerCount, TotalTime, *Filename)
321 Возвращает int32(TimerCount)
```

<a id="sym-979526"></a>

## UE::Insights::TimingProfiler::FTimingExporter::ExportTimingEvents_InitColumns

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/TimingExporter.cpp, строка 337 · function

```
void UE::Insights::TimingProfiler::FTimingExporter::ExportTimingEvents_InitColumns() const
```

AST · строки 337–356

```
339 Если (ExportTimingEventsColumns.IsEmpty())
341   Вызывает ExportTimingEventsColumns.Add(ExportTimingEvents_ThreadIdColumn)
342   Вызывает ExportTimingEventsColumns.Add(ExportTimingEvents_ThreadNameColumn)
343   Вызывает ExportTimingEventsColumns.Add(ExportTimingEvents_TimerIdColumn)
344   Вызывает ExportTimingEventsColumns.Add(ExportTimingEvents_TimerNameColumn)
345   Вызывает ExportTimingEventsColumns.Add(ExportTimingEvents_StartTimeColumn)
346   Вызывает ExportTimingEventsColumns.Add(ExportTimingEvents_EndTimeColumn)
347   Вызывает ExportTimingEventsColumns.Add(ExportTimingEvents_DurationColumn)
348   Вызывает ExportTimingEventsColumns.Add(ExportTimingEvents_DepthColumn)
350   Вызывает ExportTimingEventsDefaultColumns.Add(ExportTimingEvents_ThreadIdColumn)
351   Вызывает ExportTimingEventsDefaultColumns.Add(ExportTimingEvents_TimerIdColumn)
352   Вызывает ExportTimingEventsDefaultColumns.Add(ExportTimingEvents_StartTimeColumn)
353   Вызывает ExportTimingEventsDefaultColumns.Add(ExportTimingEvents_EndTimeColumn)
354   Вызывает ExportTimingEventsDefaultColumns.Add(ExportTimingEvents_DepthColumn)
```

<a id="sym-979527"></a>

## UE::Insights::TimingProfiler::FTimingExporter::MakeExportTimingEventsColumnList

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/TimingExporter.cpp, строка 360 · function

```
void UE::Insights::TimingProfiler::FTimingExporter::MakeExportTimingEventsColumnList(const FString & InColumnsString,TArray<FName> & OutColumnList) const
```

AST · строки 360–385

```
362 Вызывает ExportTimingEvents_InitColumns()
364 Объявляет — TArray<FString> Columns;
365 Вызывает InColumnsString.ParseIntoArray(Columns, TEXT(","), true)
367 Перебор — for (const FString& ColumnWildcard : Columns)
369   Объявляет — FName ColumnName(*ColumnWildcard);
370   Если (ExportTimingEventsColumns.Contains(ColumnName))
372     Вызывает OutColumnList.Add(ColumnName)
374   Иначе
376     Перебор — for (const FName& Column : ExportTimingEventsColumns)
378       Если (Column.GetPlainNameString().MatchesWildcard(ColumnWildcard))
380         Вызывает OutColumnList.Add(Column)
```

<a id="sym-979528"></a>

## UE::Insights::TimingProfiler::FTimingExporter::ExportTimingEvents_WriteHeader

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/TimingExporter.cpp, строка 389 · function

```
void UE::Insights::TimingProfiler::FTimingExporter::ExportTimingEvents_WriteHeader(FExportTimingEventsInternalParams & Params) const
```

AST · строки 389–408

```
391 Объявляет — bool bFirst = true;
392 Перебор — for (const FName& Column : Params.Columns)
394   Если (ExportTimingEventsColumns.Contains(Column))
396     Если (bFirst)
398       Записывает в bFirst значение false
400     Иначе
402       Вызывает Params.Writer.AppendSeparator()
404     Вызывает Params.Writer.AppendValue(Column.GetPlainNameString())
407 Вызывает Params.Writer.AppendLineEnd()
```

<a id="sym-979529"></a>

## UE::Insights::TimingProfiler::FTimingExporter::ExportTimingEvents_WriteEvents

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/TimingExporter.cpp, строка 412 · function

```
int32 UE::Insights::TimingProfiler::FTimingExporter::ExportTimingEvents_WriteEvents(FExportTimingEventsInternalParams & Params) const
```

AST · строки 412–648

```
414 Объявляет — int32 TimingEventCount = 0;
416 Объявляет — const TraceServices::ITimingProfilerProvider* TimingProfilerProvider = TraceServices::ReadTimingProfilerProvider(Session);
417 Если (TimingProfilerProvider)
419   Объявляет — TraceServices::FAnalysisSessionReadScope SessionReadScope(Session);
421   Объявляет — const TraceServices::ITimingProfilerTimerReader& TimerReader = TimingProfilerProvider->GetTimerReader();
423   Объявляет — auto TimelineEnumerator = [&Params, &TimingEventCount, &TimerReader] (const TraceServices::ITimingProfilerProvider::Timeline& Timeline) { // Iterate timing events. Timeline.EnumerateEvents(Params.UserParams.IntervalStartTime, Params.UserParams.IntervalEndTime, [&Params, &TimingEventCount, &TimerReader] (double EventStartTime, double EventEndTime, uint32 EventDepth, const TraceServices::FTimingProfilerEvent& Event) { if (!Params.UserParams.TimingEventFilter || Params.UserParams.TimingEventFilter(EventStartTime, EventEndTime, EventDepth, Event, &TimerReader)) { bool bFirst = true; for (const FName& Column : Params.Columns) { if (Params.Exporter.ExportTimingEventsColumns.Contains(Column)) { if (bFirst) { bFirst = false; } else { Params.Writer.AppendSeparator(); } if (Column == ExportTimingEvents_ThreadIdColumn) { Params.Writer.AppendValue(Params.ThreadId); } else if (Column == ExportTimingEvents_ThreadNameColumn) { Params.Writer.AppendValue(Params.ThreadName); } else if (Column == ExportTimingEvents_TimerIdColumn) { uint32 TimerIndex = Event.TimerIndex; if (int32(TimerIndex) < 0) //-V547 { TimerIndex = TimerReader.GetOriginalTimerIdFromMetadata(TimerIndex); } Params.Writer.AppendValue(TimerIndex); } else if (Column == ExportTimingEvents_TimerNameColumn) { const TraceServices::FTimingProfilerTimer* Timer = TimerReader.GetTimer(Event.TimerIndex); if (Timer != nullptr) { Params.Writer.AppendValue(Timer->Name); } else { Params.Writer.GetStringBuilder().Appendf(UTF8TEXT("[0x%x]"), Event.TimerIndex); } } else if (Column == ExportTimingEvents_StartTimeColumn) { Params.Writer.AppendValueAsTimestamp(EventStartTime); } else if (Column == ExportTimingEvents_EndTimeColumn) { Params.Writer.AppendValueAsTimestamp(EventEndTime); } else if (Column == ExportTimingEvents_DurationColumn) { Params.Writer.AppendValueAsDuration(EventEndTime - EventStartTime); } else if (Column == ExportTimingEvents_DepthColumn) { Params.Writer.AppendValue(EventDepth); } } } Params.Writer.AppendLineEnd(); ++TimingEventCount; } return TraceServices::EEventEnumerate::Continue; } ); // EnumerateEvents };
505   Объявляет — auto FrameEnumerator = [&Params, &TimingEventCount] (const TraceServices::FFrame& Frame) { bool bFirst = true; for (const FName& Column : Params.Columns) { if (Params.Exporter.ExportTimingEventsColumns.Contains(Column)) { if (bFirst) { bFirst = false; } else { Params.Writer.AppendSeparator(); } if (Column == ExportTimingEvents_ThreadIdColumn) { Params.Writer.AppendValue(Params.ThreadId); } else if (Column == ExportTimingEvents_ThreadNameColumn) { Params.Writer.AppendValue(Params.ThreadName); } else if (Column == ExportTimingEvents_TimerIdColumn) { Params.Writer.AppendValue((uint32)Frame.Index); } else if (Column == ExportTimingEvents_TimerNameColumn) { Params.Writer.AppendValue(*FFrameTimingTrack::GetFrameName((uint32)Frame.FrameType, Frame.Index)); } else if (Column == ExportTimingEvents_StartTimeColumn) { Params.Writer.AppendValueAsTimestamp(Frame.StartTime); } else if (Column == ExportTimingEvents_EndTimeColumn) { Params.Writer.AppendValueAsTimestamp(Frame.EndTime); } else if (Column == ExportTimingEvents_DurationColumn) { Params.Writer.AppendValueAsDuration(Frame.EndTime - Frame.StartTime); } else if (Column == ExportTimingEvents_DepthColumn) { Params.Writer.Append(UTF8TEXTVIEW("1")); } } } Params.Writer.AppendLineEnd(); ++TimingEventCount; };
563   Если (!Params.UserParams.ThreadFilter || Params.UserParams.ThreadFilter(FGpuTimingTrack::Gpu1ThreadId))
565     Записывает в Params.ThreadId значение FGpuTimingTrack::Gpu1ThreadId
566     Записывает в Params.ThreadName значение TEXT("GPU1")
567     Объявляет — uint32 GpuTimelineIndex1 = 0;
568     Вызывает TimingProfilerProvider->GetGpuTimelineIndex(GpuTimelineIndex1)
569     Вызывает TimingProfilerProvider->ReadTimeline(GpuTimelineIndex1, TimelineEnumerator)
572   Если (!Params.UserParams.ThreadFilter || Params.UserParams.ThreadFilter(FGpuTimingTrack::Gpu2ThreadId))
574     Записывает в Params.ThreadId значение FGpuTimingTrack::Gpu2ThreadId
575     Записывает в Params.ThreadName значение TEXT("GPU2")
576     Объявляет — uint32 GpuTimelineIndex2 = 0;
577     Вызывает TimingProfilerProvider->GetGpu2TimelineIndex(GpuTimelineIndex2)
578     Вызывает TimingProfilerProvider->ReadTimeline(GpuTimelineIndex2, TimelineEnumerator)
584   Вызывает TimingProfilerProvider->EnumerateGpuQueues( [TimingProfilerProvider, &TimelineEnumerator, &Params] (const TraceServices::FGpuQueueInfo& QueueInfo) { if (!Params.UserParams.ThreadFilter || Params.UserParams.ThreadFilter(GetNonCollidingId(QueueInfo.Id))) { FString QueueName = QueueInfo.GetDisplayName(); Params.ThreadId = GetNonCollidingId(QueueInfo.Id); Params.ThreadName = *QueueName; TimingProfilerProvider->ReadTimeline(QueueInfo.TimelineIndex, TimelineEnumerator); Params.ThreadName = nullptr; // The pointer would no longer be valid outside this scope. } })
602   Если (!Params.UserParams.ThreadFilter || Params.UserParams.ThreadFilter(FVerseTimingTrack::VerseThreadId))
604     Записывает в Params.ThreadId значение FVerseTimingTrack::VerseThreadId
605     Записывает в Params.ThreadName значение TEXT("VerseSampling")
606     Объявляет — uint32 VerseTimelineIndex = 0;
607     Вызывает TimingProfilerProvider->GetVerseTimelineIndex(VerseTimelineIndex)
608     Вызывает TimingProfilerProvider->ReadTimeline(VerseTimelineIndex, TimelineEnumerator)
614   Объявляет — const TraceServices::IFrameProvider& FramesProvider = TraceServices::ReadFrameProvider(Session);
615   Цикл — for (uint32 FrameType = 0; FrameType < (uint32)ETraceFrameType::TraceFrameType_Count; ++FrameType)
617     Если (!Params.UserParams.ThreadFilter || Params.UserParams.ThreadFilter(GetFrameTypeNonCollidingId(FrameType)))
619       Объявляет — FString ThreadName = FFrameTimingTrack::GetFrameTrackName(FrameType);
620       Записывает в Params.ThreadId значение GetFrameTypeNonCollidingId(FrameType)
621       Записывает в Params.ThreadName значение *ThreadName
622       Вызывает FramesProvider.EnumerateFrames((ETraceFrameType) FrameType, Params.UserParams.IntervalStartTime, Params.UserParams.IntervalEndTime, FrameEnumerator)
623       Записывает в Params.ThreadName значение nullptr
630   Объявляет — const TraceServices::IThreadProvider& ThreadProvider = TraceServices::ReadThreadProvider(Session);
631   Вызывает ThreadProvider.EnumerateThreads( [&TimelineEnumerator, &Params, TimingProfilerProvider] (const TraceServices::FThreadInfo& ThreadInfo) { if (!Params.UserParams.ThreadFilter || Params.UserParams.ThreadFilter(ThreadInfo.Id)) { Params.ThreadId = ThreadInfo.Id; Params.ThreadName = ThreadInfo.Name; uint32 CpuTimelineIndex = 0; TimingProfilerProvider->GetCpuThreadTimelineIndex(ThreadInfo.Id, CpuTimelineIndex); TimingProfilerProvider->ReadTimeline(CpuTimelineIndex, TimelineEnumerator); } })
647 Возвращает TimingEventCount
```

<a id="sym-979530"></a>

## UE::Insights::TimingProfiler::FTimingExporter::ExportTimingEvents_WriteEvents::__anon211efddd0302

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/TimingExporter.cpp, строка 426 · function

```
UE::Insights::TimingProfiler::FTimingExporter::ExportTimingEvents_WriteEvents::__anon211efddd0302(const TraceServices::ITimingProfilerProvider::Timeline& Timeline)
```

Лямбда AST · строки 426–503

```
424 Захват лямбды — [&Params, &TimingEventCount, &TimerReader]
428 Вызывает Timeline.EnumerateEvents(Params.UserParams.IntervalStartTime, Params.UserParams.IntervalEndTime, [&Params, &TimingEventCount, &TimerReader] (double EventStartTime, double EventEndTime, uint32 EventDepth, const TraceServices::FTimingProfilerEvent& Event) { if (!Params.UserParams.TimingEventFilter || Params.UserParams.TimingEventFilter(EventStartTime, EventEndTime, EventDepth, Event, &TimerReader)) { bool bFirst = true; for (const FName& Column : Params.Columns) { if (Params.Exporter.ExportTimingEventsColumns.Contains(Column)) { if (bFirst) { bFirst = false; } else { Params.Writer.AppendSeparator(); } if (Column == ExportTimingEvents_ThreadIdColumn) { Params.Writer.AppendValue(Params.ThreadId); } else if (Column == ExportTimingEvents_ThreadNameColumn) { Params.Writer.AppendValue(Params.ThreadName); } else if (Column == ExportTimingEvents_TimerIdColumn) { uint32 TimerIndex = Event.TimerIndex; if (int32(TimerIndex) < 0) //-V547 { TimerIndex = TimerReader.GetOriginalTimerIdFromMetadata(TimerIndex); } Params.Writer.AppendValue(TimerIndex); } else if (Column == ExportTimingEvents_TimerNameColumn) { const TraceServices::FTimingProfilerTimer* Timer = TimerReader.GetTimer(Event.TimerIndex); if (Timer != nullptr) { Params.Writer.AppendValue(Timer->Name); } else { Params.Writer.GetStringBuilder().Appendf(UTF8TEXT("[0x%x]"), Event.TimerIndex); } } else if (Column == ExportTimingEvents_StartTimeColumn) { Params.Writer.AppendValueAsTimestamp(EventStartTime); } else if (Column == ExportTimingEvents_EndTimeColumn) { Params.Writer.AppendValueAsTimestamp(EventEndTime); } else if (Column == ExportTimingEvents_DurationColumn) { Params.Writer.AppendValueAsDuration(EventEndTime - EventStartTime); } else if (Column == ExportTimingEvents_DepthColumn) { Params.Writer.AppendValue(EventDepth); } } } Params.Writer.AppendLineEnd(); ++TimingEventCount; } return TraceServices::EEventEnumerate::Continue; } )
```

<a id="sym-979531"></a>

## UE::Insights::TimingProfiler::FTimingExporter::ExportTimingEvents_WriteEvents::__anon211efddd0302::__anon211efddd0402

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/TimingExporter.cpp, строка 431 · function

```
UE::Insights::TimingProfiler::FTimingExporter::ExportTimingEvents_WriteEvents::__anon211efddd0302::__anon211efddd0402(double EventStartTime, double EventEndTime, uint32 EventDepth, const TraceServices::FTimingProfilerEvent& Event)
```

Лямбда AST · строки 431–501

```
429 Захват лямбды — [&Params, &TimingEventCount, &TimerReader]
432 Если (!Params.UserParams.TimingEventFilter || Params.UserParams.TimingEventFilter(EventStartTime, EventEndTime, EventDepth, Event, &TimerReader))
434   Объявляет — bool bFirst = true;
435   Перебор — for (const FName& Column : Params.Columns)
437     Если (Params.Exporter.ExportTimingEventsColumns.Contains(Column))
439       Если (bFirst)
441         Записывает в bFirst значение false
443       Иначе
445         Вызывает Params.Writer.AppendSeparator()
448       Если (Column == ExportTimingEvents_ThreadIdColumn)
450         Вызывает Params.Writer.AppendValue(Params.ThreadId)
452       Иначе
452         Если (Column == ExportTimingEvents_ThreadNameColumn)
454           Вызывает Params.Writer.AppendValue(Params.ThreadName)
456         Иначе
456           Если (Column == ExportTimingEvents_TimerIdColumn)
458             Объявляет — uint32 TimerIndex = Event.TimerIndex;
459             Если (int32(TimerIndex) < 0)
461               Записывает в TimerIndex значение TimerReader.GetOriginalTimerIdFromMetadata(TimerIndex)
464             Вызывает Params.Writer.AppendValue(TimerIndex)
466           Иначе
466             Если (Column == ExportTimingEvents_TimerNameColumn)
468               Объявляет — const TraceServices::FTimingProfilerTimer* Timer = TimerReader.GetTimer(Event.TimerIndex);
469               Если (Timer != nullptr)
471                 Вызывает Params.Writer.AppendValue(Timer->Name)
473               Иначе
475                 Вызывает Params.Writer.GetStringBuilder().Appendf(UTF8TEXT("[0x%x]"), Event.TimerIndex)
478             Иначе
478               Если (Column == ExportTimingEvents_StartTimeColumn)
480                 Вызывает Params.Writer.AppendValueAsTimestamp(EventStartTime)
482               Иначе
482                 Если (Column == ExportTimingEvents_EndTimeColumn)
484                   Вызывает Params.Writer.AppendValueAsTimestamp(EventEndTime)
486                 Иначе
486                   Если (Column == ExportTimingEvents_DurationColumn)
488                     Вызывает Params.Writer.AppendValueAsDuration(EventEndTime - EventStartTime)
490                   Иначе
490                     Если (Column == ExportTimingEvents_DepthColumn)
492                       Вызывает Params.Writer.AppendValue(EventDepth)
496   Вызывает Params.Writer.AppendLineEnd()
497   Операция — ++TimingEventCount
500 Возвращает TraceServices::EEventEnumerate::Continue
```

<a id="sym-979532"></a>

## UE::Insights::TimingProfiler::FTimingExporter::ExportTimingEvents_WriteEvents::__anon211efddd0502

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/TimingExporter.cpp, строка 508 · function

```
UE::Insights::TimingProfiler::FTimingExporter::ExportTimingEvents_WriteEvents::__anon211efddd0502(const TraceServices::FFrame& Frame)
```

Лямбда AST · строки 508–559

```
506 Захват лямбды — [&Params, &TimingEventCount]
509 Объявляет — bool bFirst = true;
510 Перебор — for (const FName& Column : Params.Columns)
512   Если (Params.Exporter.ExportTimingEventsColumns.Contains(Column))
514     Если (bFirst)
516       Записывает в bFirst значение false
518     Иначе
520       Вызывает Params.Writer.AppendSeparator()
523     Если (Column == ExportTimingEvents_ThreadIdColumn)
525       Вызывает Params.Writer.AppendValue(Params.ThreadId)
527     Иначе
527       Если (Column == ExportTimingEvents_ThreadNameColumn)
529         Вызывает Params.Writer.AppendValue(Params.ThreadName)
531       Иначе
531         Если (Column == ExportTimingEvents_TimerIdColumn)
533           Вызывает Params.Writer.AppendValue((uint32)Frame.Index)
535         Иначе
535           Если (Column == ExportTimingEvents_TimerNameColumn)
537             Вызывает Params.Writer.AppendValue(*FFrameTimingTrack::GetFrameName((uint32)Frame.FrameType, Frame.Index))
539           Иначе
539             Если (Column == ExportTimingEvents_StartTimeColumn)
541               Вызывает Params.Writer.AppendValueAsTimestamp(Frame.StartTime)
543             Иначе
543               Если (Column == ExportTimingEvents_EndTimeColumn)
545                 Вызывает Params.Writer.AppendValueAsTimestamp(Frame.EndTime)
547               Иначе
547                 Если (Column == ExportTimingEvents_DurationColumn)
549                   Вызывает Params.Writer.AppendValueAsDuration(Frame.EndTime - Frame.StartTime)
551                 Иначе
551                   Если (Column == ExportTimingEvents_DepthColumn)
553                     Вызывает Params.Writer.Append(UTF8TEXTVIEW("1"))
557 Вызывает Params.Writer.AppendLineEnd()
558 Операция — ++TimingEventCount
```

<a id="sym-979533"></a>

## UE::Insights::TimingProfiler::FTimingExporter::ExportTimingEvents_WriteEvents::__anon211efddd0602

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/TimingExporter.cpp, строка 587 · function

```
UE::Insights::TimingProfiler::FTimingExporter::ExportTimingEvents_WriteEvents::__anon211efddd0602(const TraceServices::FGpuQueueInfo& QueueInfo)
```

Лямбда AST · строки 587–597

```
585 Захват лямбды — [TimingProfilerProvider, &TimelineEnumerator, &Params]
588 Если (!Params.UserParams.ThreadFilter || Params.UserParams.ThreadFilter(GetNonCollidingId(QueueInfo.Id)))
590   Объявляет — FString QueueName = QueueInfo.GetDisplayName();
591   Записывает в Params.ThreadId значение GetNonCollidingId(QueueInfo.Id)
592   Записывает в Params.ThreadName значение *QueueName
593   Вызывает TimingProfilerProvider->ReadTimeline(QueueInfo.TimelineIndex, TimelineEnumerator)
595   Записывает в Params.ThreadName значение nullptr
```

<a id="sym-979534"></a>

## UE::Insights::TimingProfiler::FTimingExporter::ExportTimingEvents_WriteEvents::__anon211efddd0702

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/TimingExporter.cpp, строка 634 · function

```
UE::Insights::TimingProfiler::FTimingExporter::ExportTimingEvents_WriteEvents::__anon211efddd0702(const TraceServices::FThreadInfo& ThreadInfo)
```

Лямбда AST · строки 634–643

```
632 Захват лямбды — [&TimelineEnumerator, &Params, TimingProfilerProvider]
635 Если (!Params.UserParams.ThreadFilter || Params.UserParams.ThreadFilter(ThreadInfo.Id))
637   Записывает в Params.ThreadId значение ThreadInfo.Id
638   Записывает в Params.ThreadName значение ThreadInfo.Name
639   Объявляет — uint32 CpuTimelineIndex = 0;
640   Вызывает TimingProfilerProvider->GetCpuThreadTimelineIndex(ThreadInfo.Id, CpuTimelineIndex)
641   Вызывает TimingProfilerProvider->ReadTimeline(CpuTimelineIndex, TimelineEnumerator)
```

<a id="sym-979535"></a>

## UE::Insights::TimingProfiler::FTimingExporter::ExportTimingEventsAsTextByRegions

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/TimingExporter.cpp, строка 652 · function

```
int32 UE::Insights::TimingProfiler::FTimingExporter::ExportTimingEventsAsTextByRegions(const FString & FilenamePattern,FExportTimingEventsParams & Params) const
```

AST · строки 652–685

```
654 Объявляет — const TCHAR* ErrorTitle = TEXT("Failed to export timing events (by regions)!");
656 Объявляет — TMap<FString, FTimeRegionGroup> RegionGroups;
657 Вызывает GetRegions(Params.Region, RegionGroups)
659 Если (RegionGroups.Num() == 0)
661   Вызывает Error(ErrorTitle, *FString::Printf(TEXT("Unable to find any region with name pattern '%s'."), *Params.Region))
662   Возвращает -1
665 Объявляет — FStopwatch Stopwatch;
666 Вызывает Stopwatch.Start()
669 Объявляет — FExportTimingEventsParams RegionParams = Params;
670 Вызывает RegionParams.Region.Reset()
671 Объявляет — int32 ExportedRegionCount = EnumerateRegions(RegionGroups, FilenamePattern, [this, &RegionParams] (const FString& Filename, const FString& RegionName, double IntervalStartTime, double IntervalEndTime) { RegionParams.IntervalStartTime = IntervalStartTime; RegionParams.IntervalEndTime = IntervalEndTime; UE_LOGF(TraceInsights, Display, "Exporting timing statistics for region '%ls' [%f .. %f] to '%ls'", *RegionName, RegionParams.IntervalStartTime, RegionParams.IntervalEndTime, *Filename); ExportTimingEventsAsText(Filename, RegionParams); });
681 Вызывает Stopwatch.Stop()
682 Объявляет — const double TotalTime = Stopwatch.GetAccumulatedTime();
683 Вызывает UE_LOGF(TraceInsights, Log, "Exported timing statistics for %d regions in %.3fs.", ExportedRegionCount, TotalTime)
684 Возвращает ExportedRegionCount
```

<a id="sym-979536"></a>

## UE::Insights::TimingProfiler::FTimingExporter::ExportTimingEventsAsTextByRegions::__anon211efddd0802

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/TimingExporter.cpp, строка 674 · function

```
UE::Insights::TimingProfiler::FTimingExporter::ExportTimingEventsAsTextByRegions::__anon211efddd0802(const FString& Filename, const FString& RegionName, double IntervalStartTime, double IntervalEndTime)
```

Лямбда AST · строки 674–679

```
672 Захват лямбды — [this, &RegionParams]
675 Записывает в RegionParams.IntervalStartTime значение IntervalStartTime
676 Записывает в RegionParams.IntervalEndTime значение IntervalEndTime
677 Вызывает UE_LOGF(TraceInsights, Display, "Exporting timing statistics for region '%ls' [%f .. %f] to '%ls'", *RegionName, RegionParams.IntervalStartTime, RegionParams.IntervalEndTime, *Filename)
678 Вызывает ExportTimingEventsAsText(Filename, RegionParams)
```

<a id="sym-979537"></a>

## UE::Insights::TimingProfiler::FTimingExporter::ExportTimingEventsAsText

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/TimingExporter.cpp, строка 689 · function

```
int32 UE::Insights::TimingProfiler::FTimingExporter::ExportTimingEventsAsText(const FString & Filename,FExportTimingEventsParams & Params) const
```

AST · строки 689–736

```
691 Объявляет — const TCHAR* ErrorTitle = TEXT("Failed to export timing events!");
693 Если (!Params.Region.IsEmpty())
695   Возвращает ExportTimingEventsAsTextByRegions(Filename, Params)
698 Если (Filename.Contains(TEXT("*")) || Filename.Contains(TEXT("{region}")))
700   Вызывает Error(ErrorTitle, TEXT("Filename contains \"{region}\" pattern, but no valid \"-region\" parameter is specified."))
701   Возвращает -1
704 Вызывает ExportTimingEvents_InitColumns()
705 Объявляет — const TArray<FName>& Columns = Params.Columns ? *Params.Columns : ExportTimingEventsDefaultColumns;
707 Объявляет — FStopwatch Stopwatch;
708 Вызывает Stopwatch.Start()
710 Объявляет — TUniquePtr<IFileHandle> ExportFileHandle = OpenExportFile(*Filename);
711 Если (!ExportFileHandle)
713   Вызывает Error(ErrorTitle, *FString::Printf(TEXT("Cannot write the export file (\"%s\")."), *Filename))
714   Возвращает -1
716 Объявляет — bool bIsCSV = Filename.EndsWith(TEXT(".csv"));
717 Объявляет — FUtf8FileWriter Writer(ExportFileHandle.Get(), bIsCSV);
719 Объявляет — FExportTimingEventsInternalParams InternalParams = { *this, Params, Columns, Writer, 0 };
722 Вызывает ExportTimingEvents_WriteHeader(InternalParams)
725 Объявляет — int32 TimingEventCount = ExportTimingEvents_WriteEvents(InternalParams);
727 Вызывает Writer.Flush()
728 Вызывает ExportFileHandle->Flush()
729 Вызывает ExportFileHandle.Reset()
731 Вызывает Stopwatch.Stop()
732 Объявляет — const double TotalTime = Stopwatch.GetAccumulatedTime();
733 Вызывает UE_LOGF(TraceInsights, Log, "Exported %d timing events to file in %.3fs (\"%ls\").", TimingEventCount, TotalTime, *Filename)
735 Возвращает TimingEventCount
```

<a id="sym-979538"></a>

## UE::Insights::TimingProfiler::FTimingExporter::GetRegions

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/TimingExporter.cpp, строка 740 · function

```
void UE::Insights::TimingProfiler::FTimingExporter::GetRegions(const FString & InRegionNamePattern,TMap<FString,FTimeRegionGroup> & OutRegionGroups) const
```

AST · строки 740–804

```
742 Операция — class FRegionNameSpec { public: FRegionNameSpec(const FString& InNamePatternList) { InNamePatternList.ParseIntoArray(NamePatterns, TEXT(","), true); } bool Match(const FString& InRegionName) { for (const FString& NamePattern : NamePatterns) { if (InRegionName.MatchesWildcard(NamePattern)) { return true; } } return false; } private: TArray<FString> NamePatterns; }
765 Объявляет — FRegionNameSpec RegionNameSpec(InRegionNamePattern);
768 Объявляет — int32 RegionCount = 0;
769 Объявляет — FStopwatch DetectRegionsStopwatch;
770 Вызывает DetectRegionsStopwatch.Start()
772 Объявляет — const TraceServices::IRegionProvider& RegionProvider = TraceServices::ReadRegionProvider(Session);
773 Объявляет — TraceServices::FProviderReadScopeLock RegionProviderScopedLock(RegionProvider);
775 Вызывает UE_LOGF(TraceInsights, Log, "Looking for regions: '%ls'", *InRegionNamePattern)
777 Вызывает RegionProvider.GetDefaultTimeline().EnumerateRegions(0.0, std::numeric_limits<double>::max(), [&RegionCount, &RegionNameSpec, &OutRegionGroups] (const TraceServices::FTimeRegion& InRegion) -> bool { if (InRegion.Timer == nullptr || InRegion.Timer->Name == nullptr) { return true; } const FString RegionName = InRegion.Timer->Name; if (RegionNameSpec.Match(RegionName)) { // Handle duplicate region names. Regions with same name may appear multiple times. // We append numbers to allow for unique export filenames. FTimeRegionGroup* ExistingRegionGroup = OutRegionGroups.Find(RegionName); if (!ExistingRegionGroup) { ExistingRegionGroup = &OutRegionGroups.Add(RegionName, FTimeRegionGroup{}); } ExistingRegionGroup->Intervals.Add(FTimeRegionInterval{ InRegion.BeginTime, InRegion.EndTime }); ++RegionCount; } return true; })
801 Вызывает DetectRegionsStopwatch.Stop()
802 Объявляет — const double DetectRegionsTime = DetectRegionsStopwatch.GetAccumulatedTime();
803 Вызывает UE_LOGF(TraceInsights, Display, "Detected %d regions in %.3fs.", RegionCount, DetectRegionsTime)
```

<a id="sym-979539"></a>

## UE::Insights::TimingProfiler::FTimingExporter::GetRegions::FRegionNameSpec::FRegionNameSpec

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/TimingExporter.cpp, строка 745 · function

```
UE::Insights::TimingProfiler::FTimingExporter::GetRegions::FRegionNameSpec::FRegionNameSpec(const FString & InNamePatternList)
```

AST · строки 745–748

```
747 Вызывает InNamePatternList.ParseIntoArray(NamePatterns, TEXT(","), true)
```

<a id="sym-979540"></a>

## UE::Insights::TimingProfiler::FTimingExporter::GetRegions::FRegionNameSpec::Match

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/TimingExporter.cpp, строка 750 · function

```
bool UE::Insights::TimingProfiler::FTimingExporter::GetRegions::FRegionNameSpec::Match(const FString & InRegionName)
```

AST · строки 750–760

```
752 Перебор — for (const FString& NamePattern : NamePatterns)
754   Если (InRegionName.MatchesWildcard(NamePattern))
756     Возвращает true
759 Возвращает false
```

<a id="sym-979541"></a>

## UE::Insights::TimingProfiler::FTimingExporter::GetRegions::__anon211efddd0902

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/TimingExporter.cpp, строка 780 · function

```
bool UE::Insights::TimingProfiler::FTimingExporter::GetRegions::__anon211efddd0902(const TraceServices::FTimeRegion& InRegion)
```

Лямбда AST · строки 780–799

```
778 Захват лямбды — [&RegionCount, &RegionNameSpec, &OutRegionGroups]
781 Если (InRegion.Timer == nullptr || InRegion.Timer->Name == nullptr)
783   Возвращает true
785 Объявляет — const FString RegionName = InRegion.Timer->Name;
786 Если (RegionNameSpec.Match(RegionName))
790   Объявляет — FTimeRegionGroup* ExistingRegionGroup = OutRegionGroups.Find(RegionName);
791   Если (!ExistingRegionGroup)
793     Записывает в ExistingRegionGroup значение &OutRegionGroups.Add(RegionName, FTimeRegionGroup{})
795   Вызывает ExistingRegionGroup->Intervals.Add(FTimeRegionInterval{ InRegion.BeginTime, InRegion.EndTime })
796   Операция — ++RegionCount
798 Возвращает true
```

<a id="sym-979542"></a>

## UE::Insights::TimingProfiler::FTimingExporter::EnumerateRegions

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/TimingExporter.cpp, строка 808 · function

```
int32 UE::Insights::TimingProfiler::FTimingExporter::EnumerateRegions(const TMap<FString,FTimeRegionGroup> & InRegionGroups,const FString & InFilenamePattern,TFunction<void (const FString &,const FString &,double,double)> InCallback) const
```

AST · строки 808–869

```
811 Объявляет — constexpr int32 MaxIntervalsPerRegion = 100;
812 Объявляет — constexpr int32 MaxExportedRegions = 10000;
813 Объявляет — int32 ExportedRegionCount = 0;
815 Перебор — for (auto& KV : InRegionGroups)
817   Объявляет — FString RegionName(KV.Key);
818   Объявляет — const FString InvalidFileSystemChars = FPaths::GetInvalidFileSystemChars();
819   Цикл — for (int32 CharIndex = 0; CharIndex < InvalidFileSystemChars.Len(); CharIndex++)
821     Объявляет — FString Char = FString().AppendChar(InvalidFileSystemChars[CharIndex]);
822     Вызывает RegionName.ReplaceInline(*Char, TEXT("_"))
824   Вызывает RegionName.TrimStartAndEndInline()
826   Объявляет — int32 IntervalIndex = 0;
827   Перебор — for (const FTimeRegionInterval& Interval : KV.Value.Intervals)
829     Объявляет — FString Filename(InFilenamePattern);
830     Если (IntervalIndex == 0)
832       Вызывает Filename.ReplaceInline(TEXT("*"), *RegionName)
833       Вызывает Filename.ReplaceInline(TEXT("{region}"), *RegionName)
835     Иначе
837       Объявляет — FString UniqueRegionName = FString::Printf(TEXT("%s_%d"), *RegionName, IntervalIndex);
838       Вызывает Filename.ReplaceInline(TEXT("*"), *UniqueRegionName)
839       Вызывает Filename.ReplaceInline(TEXT("{region}"), *UniqueRegionName)
841     Операция — ++IntervalIndex
843     Вызывает InCallback(Filename, KV.Key, Interval.StartTime, Interval.EndTime)
845     Операция — ++ExportedRegionCount
847     Объявляет — const TCHAR* ErrorTitle = TEXT("Failed to enumerate regions!");
850     Если (IntervalIndex >= MaxIntervalsPerRegion)
852       Вызывает Error(ErrorTitle, *FString::Printf(TEXT("Too many intervals for region '%s'! Exporting to separate file per interval for this region is not allowed to continue."), *KV.Key))
853       Выходит из ближайшего цикла или switch — break;
855     Если (ExportedRegionCount >= MaxExportedRegions)
857       Вызывает Error(ErrorTitle, TEXT("Too many regions! Exporting to separate file per region is not allowed to continue."))
858       Выходит из ближайшего цикла или switch — break;
862   Если (ExportedRegionCount >= MaxExportedRegions)
864     Выходит из ближайшего цикла или switch — break;
868 Возвращает ExportedRegionCount
```

<a id="sym-979543"></a>

## UE::Insights::TimingProfiler::FTimingExporter::ExportTimerStatisticsAsTextByRegions

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/TimingExporter.cpp, строка 873 · function

```
int32 UE::Insights::TimingProfiler::FTimingExporter::ExportTimerStatisticsAsTextByRegions(const FString & FilenamePattern,FExportTimerStatisticsParams & Params) const
```

AST · строки 873–906

```
875 Объявляет — const TCHAR* ErrorTitle = TEXT("Failed to export timing statistics (by regions)!");
877 Объявляет — TMap<FString, FTimeRegionGroup> RegionGroups;
878 Вызывает GetRegions(Params.Region, RegionGroups)
880 Если (RegionGroups.Num() == 0)
882   Вызывает Error(ErrorTitle, *FString::Printf(TEXT("Unable to find any region with name pattern '%s'."), *Params.Region))
883   Возвращает -1
886 Объявляет — FStopwatch Stopwatch;
887 Вызывает Stopwatch.Start()
890 Объявляет — FExportTimerStatisticsParams RegionParams = Params;
891 Вызывает RegionParams.Region.Reset()
892 Объявляет — int32 ExportedRegionCount = EnumerateRegions(RegionGroups, FilenamePattern, [this, &RegionParams] (const FString& Filename, const FString& RegionName, double IntervalStartTime, double IntervalEndTime) { RegionParams.IntervalStartTime = IntervalStartTime; RegionParams.IntervalEndTime = IntervalEndTime; UE_LOGF(TraceInsights, Display, "Exporting timing statistics for region '%ls' [%f .. %f] to '%ls'", *RegionName, RegionParams.IntervalStartTime, RegionParams.IntervalEndTime, *Filename); ExportTimerStatisticsAsText(Filename, RegionParams); });
902 Вызывает Stopwatch.Stop()
903 Объявляет — const double TotalTime = Stopwatch.GetAccumulatedTime();
904 Вызывает UE_LOGF(TraceInsights, Log, "Exported timing statistics for %d regions in %.3fs.", ExportedRegionCount, TotalTime)
905 Возвращает ExportedRegionCount
```

<a id="sym-979544"></a>

## UE::Insights::TimingProfiler::FTimingExporter::ExportTimerStatisticsAsTextByRegions::__anon211efddd0a02

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/TimingExporter.cpp, строка 895 · function

```
UE::Insights::TimingProfiler::FTimingExporter::ExportTimerStatisticsAsTextByRegions::__anon211efddd0a02(const FString& Filename, const FString& RegionName, double IntervalStartTime, double IntervalEndTime)
```

Лямбда AST · строки 895–900

```
893 Захват лямбды — [this, &RegionParams]
896 Записывает в RegionParams.IntervalStartTime значение IntervalStartTime
897 Записывает в RegionParams.IntervalEndTime значение IntervalEndTime
898 Вызывает UE_LOGF(TraceInsights, Display, "Exporting timing statistics for region '%ls' [%f .. %f] to '%ls'", *RegionName, RegionParams.IntervalStartTime, RegionParams.IntervalEndTime, *Filename)
899 Вызывает ExportTimerStatisticsAsText(Filename, RegionParams)
```

<a id="sym-979545"></a>

## UE::Insights::TimingProfiler::TimingExporter::MapTimerStatisticsParams

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/TimingExporter.cpp, строка 913 · function

```
TraceServices::FCreateAggregationParams::ESortBy UE::Insights::TimingProfiler::TimingExporter::MapTimerStatisticsParams(FTimingExporter::FExportTimerStatisticsParams::ESortBy Arg)
```

AST · строки 913–926

```
915 Выбор ветви — switch(Arg)
917   Ветка default
918     Вызывает ensureMsgf(false, TEXT("Unmapped FExportTimerStatisticsParams::ESortBy value %d"), static_cast<int32>(Arg))
920   Ветка FTimingExporter::FExportTimerStatisticsParams::ESortBy::DontSort
921     Возвращает TraceServices::FCreateAggregationParams::ESortBy::DontSort
923   Ветка FTimingExporter::FExportTimerStatisticsParams::ESortBy::TotalInclusiveTime
924     Возвращает TraceServices::FCreateAggregationParams::ESortBy::TotalInclusiveTime
```

<a id="sym-979546"></a>

## UE::Insights::TimingProfiler::TimingExporter::MapTimerStatisticsParams

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/TimingExporter.cpp, строка 928 · function

```
TraceServices::FCreateAggregationParams::ESortOrder UE::Insights::TimingProfiler::TimingExporter::MapTimerStatisticsParams(FTimingExporter::FExportTimerStatisticsParams::ESortOrder Arg)
```

AST · строки 928–944

```
930 Выбор ветви — switch (Arg)
932   Ветка default
933     Вызывает ensureMsgf(false, TEXT("Unmapped FExportTimerStatisticsParams::ESortOrder value %d"), static_cast<int32>(Arg))
935   Ветка FTimingExporter::FExportTimerStatisticsParams::ESortOrder::DontSort
936     Возвращает TraceServices::FCreateAggregationParams::ESortOrder::DontSort
938   Ветка FTimingExporter::FExportTimerStatisticsParams::ESortOrder::Descending
939     Возвращает TraceServices::FCreateAggregationParams::ESortOrder::Descending
941   Ветка FTimingExporter::FExportTimerStatisticsParams::ESortOrder::Ascending
942     Возвращает TraceServices::FCreateAggregationParams::ESortOrder::Ascending
```

<a id="sym-979547"></a>

## UE::Insights::TimingProfiler::FTimingExporter::ExportTimerStatisticsAsText

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/TimingExporter.cpp, строка 948 · function

```
int32 UE::Insights::TimingProfiler::FTimingExporter::ExportTimerStatisticsAsText(const FString & Filename,FExportTimerStatisticsParams & Params) const
```

AST · строки 948–1005

```
950 Объявляет — const TCHAR* ErrorTitle = TEXT("Failed to export timing statistics!");
952 Если (!Params.Region.IsEmpty())
954   Возвращает ExportTimerStatisticsAsTextByRegions(Filename, Params)
957 Если (Filename.Contains(TEXT("*")) || Filename.Contains(TEXT("{region}")))
959   Вызывает Error(ErrorTitle, TEXT("Filename contains \"{region}\" pattern, but no valid \"-region\" parameter is specified."))
960   Возвращает -1
963 Объявляет — const TraceServices::ITimingProfilerProvider* TimingProfilerProvider = TraceServices::ReadTimingProfilerProvider(Session);
964 Если (!TimingProfilerProvider)
966   Вызывает Error(ErrorTitle, TEXT("Unable to access TimingProfilerProvider."))
967   Возвращает -1
970 Объявляет — TraceServices::ITable<TraceServices::FTimingProfilerAggregatedStats>* StatsTable;
972 Объявляет — TraceServices::FAnalysisSessionReadScope SessionReadScope(Session);
974 Объявляет — TraceServices::FCreateAggregationParams CreateAggregationParams;
975 Записывает в CreateAggregationParams.IntervalStart значение Params.IntervalStartTime
976 Записывает в CreateAggregationParams.IntervalEnd значение Params.IntervalEndTime
977 Записывает в CreateAggregationParams.bIncludeOldGpu1 значение true
978 Записывает в CreateAggregationParams.bIncludeOldGpu2 значение true
979 Записывает в CreateAggregationParams.GpuQueueFilter значение [](uint32) { return true; }
980 Записывает в CreateAggregationParams.CpuThreadFilter значение Params.ThreadFilter
981 Записывает в CreateAggregationParams.SortBy значение TimingExporter::MapTimerStatisticsParams(Params.SortBy)
982 Записывает в CreateAggregationParams.SortOrder значение TimingExporter::MapTimerStatisticsParams(Params.SortOrder)
983 Записывает в CreateAggregationParams.TableEntryLimit значение Params.MaxExportedEvents
986 Записывает в StatsTable значение TimingProfilerProvider->CreateAggregation(CreateAggregationParams)
989 Объявляет — FStopwatch Stopwatch;
990 Вызывает Stopwatch.Start()
992 Объявляет — bool bSuccess = TraceServices::Table2Csv(*StatsTable, *Filename);
994 Если (!bSuccess)
996   Вызывает Error(ErrorTitle, *FString::Printf(TEXT("Failed to write the CSV file (\"%s\")!"), *Filename))
997   Возвращает -1
1000 Вызывает Stopwatch.Stop()
1001 Объявляет — const double TotalTime = Stopwatch.GetAccumulatedTime();
1003 Вызывает UE_LOGF(TraceInsights, Log, "Exported timing statistics to file in %.3fs (\"%ls\").", TotalTime, *Filename)
1004 Возвращает 1
```

<a id="sym-979548"></a>

## UE::Insights::TimingProfiler::FTimingExporter::ExportTimerStatisticsAsText::__anon211efddd0b02

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/TimingExporter.cpp, строка 979 · function

```
UE::Insights::TimingProfiler::FTimingExporter::ExportTimerStatisticsAsText::__anon211efddd0b02(uint32)
```

Лямбда AST · строки 979–979

```
979 Захват лямбды — []
979 Возвращает true
```

<a id="sym-979549"></a>

## UE::Insights::TimingProfiler::FTimingExporter::ExportTimerCalleesByRegions

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/TimingExporter.cpp, строка 1009 · function

```
int32 UE::Insights::TimingProfiler::FTimingExporter::ExportTimerCalleesByRegions(const FString & FilenamePattern,const FExportTimerCalleesParams & Params) const
```

AST · строки 1009–1042

```
1011 Объявляет — const TCHAR* ErrorTitle = TEXT("Failed to export timer callees (by regions)!");
1013 Объявляет — TMap<FString, FTimeRegionGroup> RegionGroups;
1014 Вызывает GetRegions(Params.Region, RegionGroups)
1016 Если (RegionGroups.Num() == 0)
1018   Вызывает Error(ErrorTitle, *FString::Printf(TEXT("Unable to find any region with name pattern '%s'."), *Params.Region))
1019   Возвращает -1
1022 Объявляет — FStopwatch Stopwatch;
1023 Вызывает Stopwatch.Start()
1026 Объявляет — FExportTimerCalleesParams RegionParams = Params;
1027 Вызывает RegionParams.Region.Reset()
1028 Объявляет — int32 ExportedRegionCount = EnumerateRegions(RegionGroups, FilenamePattern, [this, &RegionParams] (const FString& Filename, const FString& RegionName, double IntervalStartTime, double IntervalEndTime) { RegionParams.IntervalStartTime = IntervalStartTime; RegionParams.IntervalEndTime = IntervalEndTime; UE_LOGF(TraceInsights, Display, "Exporting timing callees for region '%ls' [%f .. %f] to '%ls'", *RegionName, RegionParams.IntervalStartTime, RegionParams.IntervalEndTime, *Filename); ExportTimerCalleesAsText(Filename, RegionParams); });
1038 Вызывает Stopwatch.Stop()
1039 Объявляет — const double TotalTime = Stopwatch.GetAccumulatedTime();
1040 Вызывает UE_LOGF(TraceInsights, Log, "Exported timing callees for %d regions in %.3fs.", ExportedRegionCount, TotalTime)
1041 Возвращает ExportedRegionCount
```

<a id="sym-979550"></a>

## UE::Insights::TimingProfiler::FTimingExporter::ExportTimerCalleesByRegions::__anon211efddd0c02

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/TimingExporter.cpp, строка 1031 · function

```
UE::Insights::TimingProfiler::FTimingExporter::ExportTimerCalleesByRegions::__anon211efddd0c02(const FString& Filename, const FString& RegionName, double IntervalStartTime, double IntervalEndTime)
```

Лямбда AST · строки 1031–1036

```
1029 Захват лямбды — [this, &RegionParams]
1032 Записывает в RegionParams.IntervalStartTime значение IntervalStartTime
1033 Записывает в RegionParams.IntervalEndTime значение IntervalEndTime
1034 Вызывает UE_LOGF(TraceInsights, Display, "Exporting timing callees for region '%ls' [%f .. %f] to '%ls'", *RegionName, RegionParams.IntervalStartTime, RegionParams.IntervalEndTime, *Filename)
1035 Вызывает ExportTimerCalleesAsText(Filename, RegionParams)
```

<a id="sym-979551"></a>

## UE::Insights::TimingProfiler::FTimingExporter::ExportTimerCalleesAsText

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/TimingExporter.cpp, строка 1046 · function

```
int32 UE::Insights::TimingProfiler::FTimingExporter::ExportTimerCalleesAsText(const FString & Filename,const FExportTimerCalleesParams & Params) const
```

AST · строки 1046–1196

```
1048 Объявляет — const TCHAR* ErrorTitle = TEXT("Failed to export timer callees!");
1050 Если (!Params.Region.IsEmpty())
1052   Возвращает ExportTimerCalleesByRegions(Filename, Params)
1055 Если (Filename.Contains(TEXT("*")) || Filename.Contains(TEXT("{region}")))
1057   Вызывает Error(ErrorTitle, TEXT("Filename contains \"{region}\" pattern, but no valid \"-region\" parameter is specified."))
1058   Возвращает -1
1061 Объявляет — const TraceServices::ITimingProfilerProvider* TimingProfilerProvider = TraceServices::ReadTimingProfilerProvider(Session);
1062 Если (!TimingProfilerProvider)
1064   Вызывает Error(ErrorTitle, TEXT("Unable to access TimingProfilerProvider."))
1065   Возвращает -1
1068 Объявляет — TUniquePtr<TraceServices::ITimingProfilerButterfly> Butterfly = [this, ErrorTitle, TimingProfilerProvider, &Params]() -> TUniquePtr<TraceServices::ITimingProfilerButterfly> { TraceServices::FAnalysisSessionReadScope SessionReadScope(Session); TraceServices::FCreateButterflyParams ButterflyParams; ButterflyParams.IntervalStart = Params.IntervalStartTime; // The region end interval may be inf if the capture ended before the region was closed. ButterflyParams.IntervalEnd = FMath::Min(Session.GetDurationSeconds(), Params.IntervalEndTime); ButterflyParams.GpuQueueFilter = [](uint32) { return true; }; ButterflyParams.bIncludeOldGpu1 = Params.ThreadFilter(FGpuTimingTrack::Gpu1ThreadId); ButterflyParams.bIncludeOldGpu2 = Params.ThreadFilter(FGpuTimingTrack::Gpu2ThreadId); ButterflyParams.bIncludeVerseSampling = Params.ThreadFilter(FVerseTimingTrack::VerseThreadId); ButterflyParams.CpuThreadFilter = Params.ThreadFilter; return TUniquePtr<TraceServices::ITimingProfilerButterfly>{ TimingProfilerProvider->CreateButterfly(ButterflyParams) }; }();
1084 Если (!Butterfly)
1086   Вызывает Error(ErrorTitle, *FString::Printf(TEXT("Cannot create Butterfly for region \"%s\" [%.6f-%.6f]"), *Params.Region, Params.IntervalStartTime, Params.IntervalEndTime))
1087   Возвращает -1
1090 Объявляет — TUniquePtr<IFileHandle> ExportFileHandle = OpenExportFile(*Filename);
1091 Если (!ExportFileHandle)
1093   Вызывает Error(ErrorTitle, *FString::Printf(TEXT("Cannot write the export file (\"%s\")."), *Filename))
1094   Возвращает -1
1097 Объявляет — const bool bIsCSV = Filename.EndsWith(TEXT(".csv"));
1098 Объявляет — FUtf8FileWriter Writer(ExportFileHandle.Get(), bIsCSV);
1102 Объявляет — TArray<FUtf8StringView> Columns { UTF8TEXTVIEW("TimerId"), UTF8TEXTVIEW("ParentId"), UTF8TEXTVIEW("TimerName"), UTF8TEXTVIEW("Count"), UTF8TEXTVIEW("Inc.Time"), UTF8TEXTVIEW("Exc.Time"), UTF8TEXTVIEW("NumFrames") };
1113 Объявляет — bool bFirst = true;
1114 Перебор — for (FUtf8StringView ColumnName : Columns)
1116   Если (bFirst)
1118     Записывает в bFirst значение false
1120   Иначе
1122     Вызывает Writer.AppendSeparator()
1124   Вызывает Writer.Append(ColumnName)
1126 Вызывает Writer.AppendLineEnd()
1130 Объявляет — uint64 NumFrames = 0;
1132 Объявляет — TraceServices::FAnalysisSessionReadScope SessionReadScope(Session);
1133 Объявляет — const TraceServices::IFrameProvider& FrameProvider = TraceServices::ReadFrameProvider(Session);
1134 Вызывает FrameProvider.EnumerateFrames(ETraceFrameType::TraceFrameType_Game, Params.IntervalStartTime, Params.IntervalEndTime, [&NumFrames] (const TraceServices::FFrame& Frame) { ++NumFrames; })
1144 Объявляет — TraceServices::FAnalysisSessionReadScope SessionReadScope(Session);
1145 Перебор — for (uint32 TimerId : Params.TimerIds)
1147   Объявляет — TArray<const TraceServices::FTimingProfilerButterflyNode*> NodesToVisit{ &Butterfly->GenerateCalleesTree(TimerId) };
1148   Цикл с условием — while (!NodesToVisit.IsEmpty())
1151     Объявляет — const TraceServices::FTimingProfilerButterflyNode* CurrentNode = NodesToVisit.Pop(EAllowShrinking::No);
1152     Если (!CurrentNode || !CurrentNode->Timer)
1154       Переходит к следующей итерации — continue;
1157     Вызывает NodesToVisit.Append(CurrentNode->Children)
1159     Вызывает Writer.AppendValue(CurrentNode->Timer->Id)
1160     Вызывает Writer.AppendSeparator()
1161     Если (CurrentNode->Parent)
1163       Вызывает Writer.AppendValue(CurrentNode->Parent->Timer->Id)
1165     Иначе
1167       Вызывает Writer.Append(UTF8TEXTVIEW("-1"))
1169     Вызывает Writer.AppendSeparator()
1170     Если (Params.bShowFormatInTimerNames)
1172       Объявляет — TStringBuilder<1024> NameStringBuilder;
1173       Вызывает TimingProfilerProvider->MakeTimerDisplayName(*CurrentNode->Timer, NameStringBuilder)
1174       Вызывает Writer.AppendValue(NameStringBuilder.ToView())
1176     Иначе
1178       Вызывает Writer.AppendValue(CurrentNode->Timer->Name)
1180     Вызывает Writer.AppendSeparator()
1181     Вызывает Writer.AppendValue(CurrentNode->Count)
1182     Вызывает Writer.AppendSeparator()
1183     Вызывает Writer.AppendValueAsDuration(CurrentNode->InclusiveTime)
1184     Вызывает Writer.AppendSeparator()
1185     Вызывает Writer.AppendValueAsDuration(CurrentNode->ExclusiveTime)
1186     Вызывает Writer.AppendSeparator()
1187     Вызывает Writer.AppendValue(NumFrames)
1188     Вызывает Writer.AppendLineEnd()
1193 Вызывает Writer.Flush()
1194 Вызывает ExportFileHandle->Flush()
1195 Возвращает 1
```

<a id="sym-979552"></a>

## UE::Insights::TimingProfiler::FTimingExporter::ExportTimerCalleesAsText::__anon211efddd0d02

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/TimingExporter.cpp, строка 1069 · function

```
TUniquePtr<TraceServices::ITimingProfilerButterfly> UE::Insights::TimingProfiler::FTimingExporter::ExportTimerCalleesAsText::__anon211efddd0d02()
```

Лямбда AST · строки 1069–1083

```
1068 Захват лямбды — [this, ErrorTitle, TimingProfilerProvider, &Params]
1070 Объявляет — TraceServices::FAnalysisSessionReadScope SessionReadScope(Session);
1072 Объявляет — TraceServices::FCreateButterflyParams ButterflyParams;
1073 Записывает в ButterflyParams.IntervalStart значение Params.IntervalStartTime
1075 Записывает в ButterflyParams.IntervalEnd значение FMath::Min(Session.GetDurationSeconds(), Params.IntervalEndTime)
1076 Записывает в ButterflyParams.GpuQueueFilter значение [](uint32) { return true; }
1077 Записывает в ButterflyParams.bIncludeOldGpu1 значение Params.ThreadFilter(FGpuTimingTrack::Gpu1ThreadId)
1078 Записывает в ButterflyParams.bIncludeOldGpu2 значение Params.ThreadFilter(FGpuTimingTrack::Gpu2ThreadId)
1079 Записывает в ButterflyParams.bIncludeVerseSampling значение Params.ThreadFilter(FVerseTimingTrack::VerseThreadId)
1080 Записывает в ButterflyParams.CpuThreadFilter значение Params.ThreadFilter
1082 Возвращает TUniquePtr<TraceServices::ITimingProfilerButterfly>{ TimingProfilerProvider->CreateButterfly(ButterflyParams) }
```

<a id="sym-979553"></a>

## UE::Insights::TimingProfiler::FTimingExporter::ExportTimerCalleesAsText::__anon211efddd0d02::__anon211efddd0e02

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/TimingExporter.cpp, строка 1076 · function

```
UE::Insights::TimingProfiler::FTimingExporter::ExportTimerCalleesAsText::__anon211efddd0d02::__anon211efddd0e02(uint32)
```

Лямбда AST · строки 1076–1076

```
1076 Захват лямбды — []
1076 Возвращает true
```

<a id="sym-979554"></a>

## UE::Insights::TimingProfiler::FTimingExporter::ExportTimerCalleesAsText::__anon211efddd0f02

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/TimingExporter.cpp, строка 1137 · function

```
UE::Insights::TimingProfiler::FTimingExporter::ExportTimerCalleesAsText::__anon211efddd0f02(const TraceServices::FFrame& Frame)
```

Лямбда AST · строки 1137–1139

```
1135 Захват лямбды — [&NumFrames]
1138 Операция — ++NumFrames
```

<a id="sym-979555"></a>

## UE::Insights::TimingProfiler::FTimingExporter::MakeThreadFilterInclusive

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/TimingExporter.cpp, строка 1200 · function

```
FTimingExporter::FThreadFilterFunc UE::Insights::TimingProfiler::FTimingExporter::MakeThreadFilterInclusive(const FString & InFilterString,TSet<uint32> & OutIncludedThreads) const
```

AST · строки 1200–1286

```
1202 Если (InFilterString.Len() == 1 && InFilterString[0] == TEXT('*'))
1204   Возвращает nullptr
1207 Вызывает OutIncludedThreads.Reset()
1209 Объявляет — TMap<FString, uint32> Threads;
1213 Вызывает Threads.Add(FString("GPU"), FGpuTimingTrack::Gpu1ThreadId)
1214 Вызывает Threads.Add(FString("GPU1"), FGpuTimingTrack::Gpu1ThreadId)
1215 Вызывает Threads.Add(FString("GPU2"), FGpuTimingTrack::Gpu2ThreadId)
1220 Объявляет — const TraceServices::ITimingProfilerProvider* TimingProfilerProvider = TraceServices::ReadTimingProfilerProvider(Session);
1221 Если (TimingProfilerProvider)
1223   Объявляет — TraceServices::FAnalysisSessionReadScope SessionReadScope(Session);
1225   Вызывает TimingProfilerProvider->EnumerateGpuQueues( [&Threads](const TraceServices::FGpuQueueInfo& QueueInfo) { Threads.Add(QueueInfo.GetDisplayName(), GetNonCollidingId(QueueInfo.Id)); })
1235 Вызывает Threads.Add(FString("VerseSampling"), FVerseTimingTrack::VerseThreadId)
1240 Объявляет — TraceServices::FAnalysisSessionReadScope SessionReadScope(Session);
1242 Объявляет — const TraceServices::IThreadProvider& ThreadProvider = TraceServices::ReadThreadProvider(Session);
1244 Вызывает ThreadProvider.EnumerateThreads( [&Threads](const TraceServices::FThreadInfo& ThreadInfo) { Threads.Add(FString(ThreadInfo.Name), ThreadInfo.Id); })
1253 Объявляет — TraceServices::FAnalysisSessionReadScope SessionReadScope(Session);
1255 Объявляет — const TraceServices::IFrameProvider& FramesProvider = TraceServices::ReadFrameProvider(Session);
1257 Цикл — for (uint32 FrameType = 0; FrameType < (uint32)ETraceFrameType::TraceFrameType_Count; ++FrameType)
1259   Вызывает Threads.Add(FFrameTimingTrack::GetFrameTrackName(FrameType), GetFrameTypeNonCollidingId(FrameType))
1263 Объявляет — TArray<FString> Filter;
1264 Вызывает InFilterString.ParseIntoArray(Filter, TEXT(","), true)
1266 Перебор — for (const FString& ThreadWildcard : Filter)
1268   Объявляет — const uint32* Id = Threads.Find(ThreadWildcard);
1269   Если (Id)
1271     Вызывает OutIncludedThreads.Add(*Id)
1273   Иначе
1275     Перебор — for (const auto& KeyValuePair : Threads)
1277       Если (KeyValuePair.Key.MatchesWildcard(ThreadWildcard))
1279         Вызывает OutIncludedThreads.Add(KeyValuePair.Value)
1285 Возвращает MakeThreadFilterInclusive(OutIncludedThreads)
```

<a id="sym-979556"></a>

## UE::Insights::TimingProfiler::FTimingExporter::MakeThreadFilterInclusive::__anon211efddd1002

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/TimingExporter.cpp, строка 1227 · function

```
UE::Insights::TimingProfiler::FTimingExporter::MakeThreadFilterInclusive::__anon211efddd1002(const TraceServices::FGpuQueueInfo& QueueInfo)
```

Лямбда AST · строки 1227–1229

```
1226 Захват лямбды — [&Threads]
1228 Вызывает Threads.Add(QueueInfo.GetDisplayName(), GetNonCollidingId(QueueInfo.Id))
```

<a id="sym-979557"></a>

## UE::Insights::TimingProfiler::FTimingExporter::MakeThreadFilterInclusive::__anon211efddd1102

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/TimingExporter.cpp, строка 1246 · function

```
UE::Insights::TimingProfiler::FTimingExporter::MakeThreadFilterInclusive::__anon211efddd1102(const TraceServices::FThreadInfo& ThreadInfo)
```

Лямбда AST · строки 1246–1248

```
1245 Захват лямбды — [&Threads]
1247 Вызывает Threads.Add(FString(ThreadInfo.Name), ThreadInfo.Id)
```

<a id="sym-979558"></a>

## UE::Insights::TimingProfiler::FTimingExporter::MakeThreadFilterInclusive

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/TimingExporter.cpp, строка 1290 · function

```
TFunction<bool (uint32)> UE::Insights::TimingProfiler::FTimingExporter::MakeThreadFilterInclusive(const TSet<uint32> & IncludedThreads)
```

AST · строки 1290–1313

```
1292 Если (IncludedThreads.Num() == 0)
1294   Возвращает [](uint32 ThreadId) -> bool { return false; }
1300 Если (IncludedThreads.Num() == 1)
1302   Объявляет — const uint32 IncludedThreadId = IncludedThreads[FSetElementId::FromInteger(0)];
1303   Возвращает [IncludedThreadId](uint32 ThreadId) -> bool { return ThreadId == IncludedThreadId; }
1309 Возвращает [&IncludedThreads](uint32 ThreadId) -> bool { return IncludedThreads.Contains(ThreadId); }
```

<a id="sym-979559"></a>

## UE::Insights::TimingProfiler::FTimingExporter::MakeThreadFilterInclusive::__anon211efddd1202

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/TimingExporter.cpp, строка 1295 · function

```
bool UE::Insights::TimingProfiler::FTimingExporter::MakeThreadFilterInclusive::__anon211efddd1202(uint32 ThreadId)
```

Лямбда AST · строки 1295–1297

```
1294 Захват лямбды — []
1296 Возвращает false
```

<a id="sym-979560"></a>

## UE::Insights::TimingProfiler::FTimingExporter::MakeThreadFilterInclusive::__anon211efddd1302

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/TimingExporter.cpp, строка 1304 · function

```
bool UE::Insights::TimingProfiler::FTimingExporter::MakeThreadFilterInclusive::__anon211efddd1302(uint32 ThreadId)
```

Лямбда AST · строки 1304–1306

```
1303 Захват лямбды — [IncludedThreadId]
1305 Возвращает ThreadId == IncludedThreadId
```

<a id="sym-979561"></a>

## UE::Insights::TimingProfiler::FTimingExporter::MakeThreadFilterInclusive::__anon211efddd1402

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/TimingExporter.cpp, строка 1310 · function

```
bool UE::Insights::TimingProfiler::FTimingExporter::MakeThreadFilterInclusive::__anon211efddd1402(uint32 ThreadId)
```

Лямбда AST · строки 1310–1312

```
1309 Захват лямбды — [&IncludedThreads]
1311 Возвращает IncludedThreads.Contains(ThreadId)
```

<a id="sym-979562"></a>

## UE::Insights::TimingProfiler::FTimingExporter::MakeThreadFilterExclusive

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/TimingExporter.cpp, строка 1317 · function

```
TFunction<bool (uint32)> UE::Insights::TimingProfiler::FTimingExporter::MakeThreadFilterExclusive(const TSet<uint32> & ExcludedThreads)
```

AST · строки 1317–1337

```
1319 Если (ExcludedThreads.Num() == 0)
1321   Возвращает nullptr
1324 Если (ExcludedThreads.Num() == 1)
1326   Объявляет — const uint32 ExcludedThreadId = ExcludedThreads[FSetElementId::FromInteger(0)];
1327   Возвращает [ExcludedThreadId](uint32 ThreadId) -> bool { return ThreadId != ExcludedThreadId; }
1333 Возвращает [&ExcludedThreads](uint32 ThreadId) -> bool { return !ExcludedThreads.Contains(ThreadId); }
```

<a id="sym-979563"></a>

## UE::Insights::TimingProfiler::FTimingExporter::MakeThreadFilterExclusive::__anon211efddd1502

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/TimingExporter.cpp, строка 1328 · function

```
bool UE::Insights::TimingProfiler::FTimingExporter::MakeThreadFilterExclusive::__anon211efddd1502(uint32 ThreadId)
```

Лямбда AST · строки 1328–1330

```
1327 Захват лямбды — [ExcludedThreadId]
1329 Возвращает ThreadId != ExcludedThreadId
```

<a id="sym-979564"></a>

## UE::Insights::TimingProfiler::FTimingExporter::MakeThreadFilterExclusive::__anon211efddd1602

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/TimingExporter.cpp, строка 1334 · function

```
bool UE::Insights::TimingProfiler::FTimingExporter::MakeThreadFilterExclusive::__anon211efddd1602(uint32 ThreadId)
```

Лямбда AST · строки 1334–1336

```
1333 Захват лямбды — [&ExcludedThreads]
1335 Возвращает !ExcludedThreads.Contains(ThreadId)
```

<a id="sym-979565"></a>

## UE::Insights::TimingProfiler::FTimingExporter::MakeTimingEventFilterByTimersInclusive

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/TimingExporter.cpp, строка 1341 · function

```
FTimingExporter::FTimingEventFilterFunc UE::Insights::TimingProfiler::FTimingExporter::MakeTimingEventFilterByTimersInclusive(const FString & InFilterString,TSet<uint32> & OutIncludedTimers) const
```

AST · строки 1341–1379

```
1343 Если (InFilterString.Len() == 1 && InFilterString[0] == TEXT('*'))
1345   Возвращает nullptr
1348 Вызывает OutIncludedTimers.Reset()
1350 Объявляет — TArray<FString> NamePatterns;
1351 Вызывает InFilterString.ParseIntoArray(NamePatterns, TEXT(","), true)
1354 Объявляет — const TraceServices::ITimingProfilerProvider* TimingProfilerProvider = TraceServices::ReadTimingProfilerProvider(Session);
1355 Если (TimingProfilerProvider)
1357   Объявляет — TraceServices::FAnalysisSessionReadScope SessionReadScope(Session);
1359   Объявляет — const TraceServices::ITimingProfilerTimerReader& TimerReader = TimingProfilerProvider->GetTimerReader();
1361   Объявляет — const uint32 TimerCount = TimerReader.GetTimerCount();
1362   Цикл — for (uint32 TimerIndex = 0; TimerIndex < TimerCount; ++TimerIndex)
1364     Объявляет — const TraceServices::FTimingProfilerTimer* Timer = TimerReader.GetTimer(TimerIndex);
1365     Вызывает check(Timer != nullptr)
1367     Объявляет — FString TimerName(Timer->Name);
1368     Перебор — for (const FString& Pattern : NamePatterns)
1370       Если (TimerName.MatchesWildcard(Pattern))
1372         Вызывает OutIncludedTimers.Add(Timer->Id)
1378 Возвращает MakeTimingEventFilterByTimersInclusive(OutIncludedTimers)
```

<a id="sym-979566"></a>

## UE::Insights::TimingProfiler::FTimingExporter::MakeTimingEventFilterByTimersInclusive

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/TimingExporter.cpp, строка 1383 · function

```
FTimingExporter::FTimingEventFilterFunc UE::Insights::TimingProfiler::FTimingExporter::MakeTimingEventFilterByTimersInclusive(const TSet<uint32> & IncludedTimers)
```

AST · строки 1383–1416

```
1385 Если (IncludedTimers.Num() == 0)
1387   Возвращает [](double EventStartTime, double EventEndTime, uint32 EventDepth, const TraceServices::FTimingProfilerEvent& Event, const TraceServices::ITimingProfilerTimerReader* TimerReader) -> bool { return false; }
1393 Если (IncludedTimers.Num() == 1)
1395   Объявляет — const uint32 IncludedTimerId = IncludedTimers[FSetElementId::FromInteger(0)];
1396   Возвращает [IncludedTimerId](double EventStartTime, double EventEndTime, uint32 EventDepth, const TraceServices::FTimingProfilerEvent& Event, const TraceServices::ITimingProfilerTimerReader* TimerReader) -> bool { uint32 TimerIndex = Event.TimerIndex; if ((int32)TimerIndex < 0) { TimerIndex = TimerReader->GetOriginalTimerIdFromMetadata(TimerIndex); } return TimerIndex == IncludedTimerId; }
1407 Возвращает [&IncludedTimers](double EventStartTime, double EventEndTime, uint32 EventDepth, const TraceServices::FTimingProfilerEvent& Event, const TraceServices::ITimingProfilerTimerReader* TimerReader) -> bool { uint32 TimerIndex = Event.TimerIndex; if ((int32)TimerIndex < 0) { TimerIndex = TimerReader->GetOriginalTimerIdFromMetadata(TimerIndex); } return IncludedTimers.Contains(TimerIndex); }
```

<a id="sym-979567"></a>

## UE::Insights::TimingProfiler::FTimingExporter::MakeTimingEventFilterByTimersInclusive::__anon211efddd1702

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/TimingExporter.cpp, строка 1388 · function

```
bool UE::Insights::TimingProfiler::FTimingExporter::MakeTimingEventFilterByTimersInclusive::__anon211efddd1702(double EventStartTime, double EventEndTime, uint32 EventDepth, const TraceServices::FTimingProfilerEvent& Event, const TraceServices::ITimingProfilerTimerReader* TimerReader)
```

Лямбда AST · строки 1388–1390

```
1387 Захват лямбды — []
1389 Возвращает false
```

<a id="sym-979568"></a>

## UE::Insights::TimingProfiler::FTimingExporter::MakeTimingEventFilterByTimersInclusive::__anon211efddd1802

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/TimingExporter.cpp, строка 1397 · function

```
bool UE::Insights::TimingProfiler::FTimingExporter::MakeTimingEventFilterByTimersInclusive::__anon211efddd1802(double EventStartTime, double EventEndTime, uint32 EventDepth, const TraceServices::FTimingProfilerEvent& Event, const TraceServices::ITimingProfilerTimerReader* TimerReader)
```

Лямбда AST · строки 1397–1404

```
1396 Захват лямбды — [IncludedTimerId]
1398 Объявляет — uint32 TimerIndex = Event.TimerIndex;
1399 Если ((int32)TimerIndex < 0)
1401   Записывает в TimerIndex значение TimerReader->GetOriginalTimerIdFromMetadata(TimerIndex)
1403 Возвращает TimerIndex == IncludedTimerId
```

<a id="sym-979569"></a>

## UE::Insights::TimingProfiler::FTimingExporter::MakeTimingEventFilterByTimersInclusive::__anon211efddd1902

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/TimingExporter.cpp, строка 1408 · function

```
bool UE::Insights::TimingProfiler::FTimingExporter::MakeTimingEventFilterByTimersInclusive::__anon211efddd1902(double EventStartTime, double EventEndTime, uint32 EventDepth, const TraceServices::FTimingProfilerEvent& Event, const TraceServices::ITimingProfilerTimerReader* TimerReader)
```

Лямбда AST · строки 1408–1415

```
1407 Захват лямбды — [&IncludedTimers]
1409 Объявляет — uint32 TimerIndex = Event.TimerIndex;
1410 Если ((int32)TimerIndex < 0)
1412   Записывает в TimerIndex значение TimerReader->GetOriginalTimerIdFromMetadata(TimerIndex)
1414 Возвращает IncludedTimers.Contains(TimerIndex)
```

<a id="sym-979570"></a>

## UE::Insights::TimingProfiler::FTimingExporter::MakeTimingEventFilterByTimersExclusive

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/TimingExporter.cpp, строка 1420 · function

```
FTimingExporter::FTimingEventFilterFunc UE::Insights::TimingProfiler::FTimingExporter::MakeTimingEventFilterByTimersExclusive(const TSet<uint32> & ExcludedTimers)
```

AST · строки 1420–1450

```
1422 Если (ExcludedTimers.Num() == 0)
1424   Возвращает nullptr
1427 Если (ExcludedTimers.Num() == 1)
1429   Объявляет — const uint32 ExcludedTimerId = ExcludedTimers[FSetElementId::FromInteger(0)];
1430   Возвращает [ExcludedTimerId](double EventStartTime, double EventEndTime, uint32 EventDepth, const TraceServices::FTimingProfilerEvent& Event, const TraceServices::ITimingProfilerTimerReader* TimerReader) -> bool { uint32 TimerIndex = Event.TimerIndex; if ((int32)TimerIndex < 0) { TimerIndex = TimerReader->GetOriginalTimerIdFromMetadata(TimerIndex); } return TimerIndex != ExcludedTimerId; }
1441 Возвращает [&ExcludedTimers](double EventStartTime, double EventEndTime, uint32 EventDepth, const TraceServices::FTimingProfilerEvent& Event, const TraceServices::ITimingProfilerTimerReader* TimerReader) -> bool { uint32 TimerIndex = Event.TimerIndex; if ((int32)TimerIndex < 0) { TimerIndex = TimerReader->GetOriginalTimerIdFromMetadata(TimerIndex); } return !ExcludedTimers.Contains(TimerIndex); }
```

<a id="sym-979571"></a>

## UE::Insights::TimingProfiler::FTimingExporter::MakeTimingEventFilterByTimersExclusive::__anon211efddd1a02

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/TimingExporter.cpp, строка 1431 · function

```
bool UE::Insights::TimingProfiler::FTimingExporter::MakeTimingEventFilterByTimersExclusive::__anon211efddd1a02(double EventStartTime, double EventEndTime, uint32 EventDepth, const TraceServices::FTimingProfilerEvent& Event, const TraceServices::ITimingProfilerTimerReader* TimerReader)
```

Лямбда AST · строки 1431–1438

```
1430 Захват лямбды — [ExcludedTimerId]
1432 Объявляет — uint32 TimerIndex = Event.TimerIndex;
1433 Если ((int32)TimerIndex < 0)
1435   Записывает в TimerIndex значение TimerReader->GetOriginalTimerIdFromMetadata(TimerIndex)
1437 Возвращает TimerIndex != ExcludedTimerId
```

<a id="sym-979572"></a>

## UE::Insights::TimingProfiler::FTimingExporter::MakeTimingEventFilterByTimersExclusive::__anon211efddd1b02

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/TimingExporter.cpp, строка 1442 · function

```
bool UE::Insights::TimingProfiler::FTimingExporter::MakeTimingEventFilterByTimersExclusive::__anon211efddd1b02(double EventStartTime, double EventEndTime, uint32 EventDepth, const TraceServices::FTimingProfilerEvent& Event, const TraceServices::ITimingProfilerTimerReader* TimerReader)
```

Лямбда AST · строки 1442–1449

```
1441 Захват лямбды — [&ExcludedTimers]
1443 Объявляет — uint32 TimerIndex = Event.TimerIndex;
1444 Если ((int32)TimerIndex < 0)
1446   Записывает в TimerIndex значение TimerReader->GetOriginalTimerIdFromMetadata(TimerIndex)
1448 Возвращает !ExcludedTimers.Contains(TimerIndex)
```

<a id="sym-979573"></a>

## UE::Insights::TimingProfiler::FTimingExporter::ExportCountersAsText

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/TimingExporter.cpp, строка 1454 · function

```
int32 UE::Insights::TimingProfiler::FTimingExporter::ExportCountersAsText(const FString & Filename,FExportCountersParams & Params) const
```

AST · строки 1454–1528

```
1456 Объявляет — const TCHAR* ErrorTitle = TEXT("Failed to export counters!");
1458 Если (Params.Columns != nullptr)
1460   Вызывает Error(ErrorTitle, TEXT("Custom list of columns is not yet supported!"))
1461   Возвращает -1
1464 Объявляет — FStopwatch Stopwatch;
1465 Вызывает Stopwatch.Start()
1467 Объявляет — TUniquePtr<IFileHandle> ExportFileHandle = OpenExportFile(*Filename);
1468 Если (!ExportFileHandle)
1470   Вызывает Error(ErrorTitle, *FString::Printf(TEXT("Cannot write the export file (\"%s\")."), *Filename))
1471   Возвращает -1
1473 Объявляет — bool bIsCSV = Filename.EndsWith(TEXT(".csv"));
1474 Объявляет — FUtf8FileWriter Writer(ExportFileHandle.Get(), bIsCSV);
1478 Вызывает Writer.Append(UTF8TEXTVIEW("Id"))
1479 Вызывает Writer.AppendSeparator()
1480 Вызывает Writer.Append(UTF8TEXTVIEW("Type"))
1481 Вызывает Writer.AppendSeparator()
1482 Вызывает Writer.Append(UTF8TEXTVIEW("Name"))
1483 Вызывает Writer.AppendLineEnd()
1486 Объявляет — int32 CounterCount = 0;
1489 Если (true)
1491   Объявляет — TraceServices::FAnalysisSessionReadScope SessionReadScope(Session);
1493   Объявляет — const TraceServices::ICounterProvider& CounterProvider = TraceServices::ReadCounterProvider(Session);
1495   Вызывает CounterProvider.EnumerateCounters( [&](uint32 CounterId, const TraceServices::ICounter& Counter) { Writer.AppendValue(CounterId); Writer.AppendSeparator(); if (Counter.IsFloatingPoint()) { Writer.Append(UTF8TEXTVIEW("Double")); } else { Writer.Append(UTF8TEXTVIEW("Int64")); } if (Counter.IsResetEveryFrame()) { Writer.Append(UTF8TEXTVIEW("|ResetEveryFrame")); } Writer.AppendSeparator(); Writer.AppendValue(Counter.GetName()); Writer.AppendLineEnd(); ++CounterCount; })
1519 Вызывает Writer.Flush()
1520 Вызывает ExportFileHandle->Flush()
1521 Вызывает ExportFileHandle.Reset()
1523 Вызывает Stopwatch.Stop()
1524 Объявляет — const double TotalTime = Stopwatch.GetAccumulatedTime();
1525 Вызывает UE_LOGF(TraceInsights, Log, "Exported %d counters to file in %.3fs (\"%ls\").", CounterCount, TotalTime, *Filename)
1527 Возвращает CounterCount
```

<a id="sym-979574"></a>

## UE::Insights::TimingProfiler::FTimingExporter::ExportCountersAsText::__anon211efddd1c02

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/TimingExporter.cpp, строка 1497 · function

```
UE::Insights::TimingProfiler::FTimingExporter::ExportCountersAsText::__anon211efddd1c02(uint32 CounterId, const TraceServices::ICounter& Counter)
```

Лямбда AST · строки 1497–1516

```
1496 Захват лямбды — [&]
1498 Вызывает Writer.AppendValue(CounterId)
1499 Вызывает Writer.AppendSeparator()
1500 Если (Counter.IsFloatingPoint())
1502   Вызывает Writer.Append(UTF8TEXTVIEW("Double"))
1504 Иначе
1506   Вызывает Writer.Append(UTF8TEXTVIEW("Int64"))
1508 Если (Counter.IsResetEveryFrame())
1510   Вызывает Writer.Append(UTF8TEXTVIEW("|ResetEveryFrame"))
1512 Вызывает Writer.AppendSeparator()
1513 Вызывает Writer.AppendValue(Counter.GetName())
1514 Вызывает Writer.AppendLineEnd()
1515 Операция — ++CounterCount
```

<a id="sym-979575"></a>

## UE::Insights::TimingProfiler::FTimingExporter::ExportCounterAsTextByRegions

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/TimingExporter.cpp, строка 1532 · function

```
int32 UE::Insights::TimingProfiler::FTimingExporter::ExportCounterAsTextByRegions(const FString & FilenamePattern,uint32 CounterId,FExportCounterParams & Params) const
```

AST · строки 1532–1565

```
1534 Объявляет — const TCHAR* ErrorTitle = TEXT("Failed to export counter (by regions)!");
1536 Объявляет — TMap<FString, FTimeRegionGroup> RegionGroups;
1537 Вызывает GetRegions(Params.Region, RegionGroups)
1539 Если (RegionGroups.Num() == 0)
1541   Вызывает Error(ErrorTitle, *FString::Printf(TEXT("Unable to find any region with name pattern '%s'."), *Params.Region))
1542   Возвращает -1
1545 Объявляет — FStopwatch Stopwatch;
1546 Вызывает Stopwatch.Start()
1549 Объявляет — FExportCounterParams RegionParams = Params;
1550 Вызывает RegionParams.Region.Reset()
1551 Объявляет — int32 ExportedRegionCount = EnumerateRegions(RegionGroups, FilenamePattern, [this, CounterId, &RegionParams] (const FString& Filename, const FString& RegionName, double IntervalStartTime, double IntervalEndTime) { RegionParams.IntervalStartTime = IntervalStartTime; RegionParams.IntervalEndTime = IntervalEndTime; UE_LOGF(TraceInsights, Display, "Exporting counter %u for region '%ls' [%f .. %f] to '%ls'", CounterId , *RegionName, RegionParams.IntervalStartTime, RegionParams.IntervalEndTime, *Filename); ExportCounterAsText(Filename, CounterId, RegionParams); });
1561 Вызывает Stopwatch.Stop()
1562 Объявляет — const double TotalTime = Stopwatch.GetAccumulatedTime();
1563 Вызывает UE_LOGF(TraceInsights, Log, "Exported counter values for %d regions in %.3fs.", ExportedRegionCount, TotalTime)
1564 Возвращает ExportedRegionCount
```

<a id="sym-979576"></a>

## UE::Insights::TimingProfiler::FTimingExporter::ExportCounterAsTextByRegions::__anon211efddd1d02

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/TimingExporter.cpp, строка 1554 · function

```
UE::Insights::TimingProfiler::FTimingExporter::ExportCounterAsTextByRegions::__anon211efddd1d02(const FString& Filename, const FString& RegionName, double IntervalStartTime, double IntervalEndTime)
```

Лямбда AST · строки 1554–1559

```
1552 Захват лямбды — [this, CounterId, &RegionParams]
1555 Записывает в RegionParams.IntervalStartTime значение IntervalStartTime
1556 Записывает в RegionParams.IntervalEndTime значение IntervalEndTime
1557 Вызывает UE_LOGF(TraceInsights, Display, "Exporting counter %u for region '%ls' [%f .. %f] to '%ls'", CounterId , *RegionName, RegionParams.IntervalStartTime, RegionParams.IntervalEndTime, *Filename)
1558 Вызывает ExportCounterAsText(Filename, CounterId, RegionParams)
```

<a id="sym-979577"></a>

## UE::Insights::TimingProfiler::FTimingExporter::ExportCounterAsText

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/TimingExporter.cpp, строка 1569 · function

```
int32 UE::Insights::TimingProfiler::FTimingExporter::ExportCounterAsText(const FString & FilenamePattern,uint32 CounterId,FExportCounterParams & Params) const
```

AST · строки 1569–1750

```
1571 Объявляет — const TCHAR* ErrorTitle = TEXT("Failed to export counter!");
1573 Если (Params.Columns != nullptr)
1575   Вызывает Error(ErrorTitle, TEXT("Custom list of columns is not yet supported!"))
1576   Возвращает -1
1579 Если (!Params.Region.IsEmpty())
1581   Возвращает ExportCounterAsTextByRegions(FilenamePattern, CounterId, Params)
1584 Объявляет — FStopwatch Stopwatch;
1585 Вызывает Stopwatch.Start()
1587 Объявляет — FString CounterName;
1589 Если (true)
1591   Объявляет — TraceServices::FAnalysisSessionReadScope SessionReadScope(Session);
1592   Объявляет — const TraceServices::ICounterProvider& CounterProvider = TraceServices::ReadCounterProvider(Session);
1593   Вызывает CounterProvider.ReadCounter(CounterId, [&](const TraceServices::ICounter& Counter) { CounterName = Counter.GetName(); })
1600 Если (CounterName.IsEmpty())
1602   Вызывает Error(ErrorTitle, TEXT("Invalid counter!"))
1603   Возвращает -1
1606 Объявляет — FString Filename(FilenamePattern);
1607 Если (Filename.Contains(TEXT("{counter}")))
1609   Объявляет — FString CounterFilename(CounterName);
1610   Объявляет — const FString InvalidFileSystemChars = FPaths::GetInvalidFileSystemChars();
1611   Цикл — for (int32 CharIndex = 0; CharIndex < InvalidFileSystemChars.Len(); CharIndex++)
1613     Объявляет — FString Char = FString().AppendChar(InvalidFileSystemChars[CharIndex]);
1614     Вызывает CounterFilename.ReplaceInline(*Char, TEXT("_"))
1616   Вызывает CounterFilename.TrimStartAndEndInline()
1617   Вызывает Filename.ReplaceInline(TEXT("{counter}"), *CounterFilename)
1620 Объявляет — TUniquePtr<IFileHandle> ExportFileHandle = OpenExportFile(*Filename);
1621 Если (!ExportFileHandle)
1623   Вызывает Error(ErrorTitle, *FString::Printf(TEXT("Cannot write the export file (\"%s\")."), *Filename))
1624   Возвращает -1
1626 Объявляет — bool bIsCSV = Filename.EndsWith(TEXT(".csv"));
1627 Объявляет — FUtf8FileWriter Writer(ExportFileHandle.Get(), bIsCSV);
1630 Если (Params.bExportOps)
1632   Вызывает Writer.Append(UTF8TEXTVIEW("Time"))
1633   Вызывает Writer.AppendSeparator()
1634   Вызывает Writer.Append(UTF8TEXTVIEW("Op"))
1635   Вызывает Writer.AppendSeparator()
1636   Вызывает Writer.Append(UTF8TEXTVIEW("Value"))
1637   Вызывает Writer.AppendLineEnd()
1639 Иначе
1641   Вызывает Writer.Append(UTF8TEXTVIEW("Time"))
1642   Вызывает Writer.AppendSeparator()
1643   Вызывает Writer.Append(UTF8TEXTVIEW("Value"))
1644   Вызывает Writer.AppendLineEnd()
1647 Объявляет — int32 ValueCount = 0;
1650 Если (true)
1652   Объявляет — TraceServices::FAnalysisSessionReadScope SessionReadScope(Session);
1654   Объявляет — const TraceServices::ICounterProvider& CounterProvider = TraceServices::ReadCounterProvider(Session);
1656   Вызывает CounterProvider.ReadCounter(CounterId, [&](const TraceServices::ICounter& Counter) { // Iterate the counter values. if (Params.bExportOps) { if (Counter.IsFloatingPoint()) { Counter.EnumerateFloatOps(Params.IntervalStartTime, Params.IntervalEndTime, false, [&](double Time, TraceServices::ECounterOpType Op, double Value) { Writer.AppendValueAsTimestamp(Time); Writer.AppendSeparator(); switch (Op) { case TraceServices::ECounterOpType::Set: Writer.Append(UTF8TEXTVIEW("Set")); break; case TraceServices::ECounterOpType::Add: Writer.Append(UTF8TEXTVIEW("Add")); break; default: Writer.AppendValue(int32(Op)); } Writer.AppendSeparator(); Writer.AppendValue(Value); Writer.AppendLineEnd(); ++ValueCount; }); } else { Counter.EnumerateOps(Params.IntervalStartTime, Params.IntervalEndTime, false, [&](double Time, TraceServices::ECounterOpType Op, int64 IntValue) { Writer.AppendValueAsTimestamp(Time); Writer.AppendSeparator(); switch (Op) { case TraceServices::ECounterOpType::Set: Writer.Append(UTF8TEXTVIEW("Set")); break; case TraceServices::ECounterOpType::Add: Writer.Append(UTF8TEXTVIEW("Add")); break; default: Writer.AppendValue(int32(Op)); } Writer.AppendSeparator(); Writer.AppendValue(IntValue); Writer.AppendLineEnd(); ++ValueCount; }); } } else { if (Counter.IsFloatingPoint()) { Counter.EnumerateFloatValues(Params.IntervalStartTime, Params.IntervalEndTime, false, [&](double Time, double Value) { Writer.AppendValueAsTimestamp(Time); Writer.AppendSeparator(); Writer.AppendValue(Value); Writer.AppendLineEnd(); ++ValueCount; }); } else { Counter.EnumerateValues(Params.IntervalStartTime, Params.IntervalEndTime, false, [&](double Time, int64 IntValue) { Writer.AppendValueAsTimestamp(Time); Writer.AppendSeparator(); Writer.AppendValue(IntValue); Writer.AppendLineEnd(); ++ValueCount; }); } } })
1741 Вызывает Writer.Flush()
1742 Вызывает ExportFileHandle->Flush()
1743 Вызывает ExportFileHandle.Reset()
1745 Вызывает Stopwatch.Stop()
1746 Объявляет — const double TotalTime = Stopwatch.GetAccumulatedTime();
1747 Вызывает UE_LOGF(TraceInsights, Log, "Exported counter %d (\"%ls\", %d values) to file in %.3fs (\"%ls\").", CounterId, *CounterName, ValueCount, TotalTime, *Filename)
1749 Возвращает 1
```

<a id="sym-979578"></a>

## UE::Insights::TimingProfiler::FTimingExporter::ExportCounterAsText::__anon211efddd1e02

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/TimingExporter.cpp, строка 1595 · function

```
UE::Insights::TimingProfiler::FTimingExporter::ExportCounterAsText::__anon211efddd1e02(const TraceServices::ICounter& Counter)
```

Лямбда AST · строки 1595–1597

```
1594 Захват лямбды — [&]
1596 Записывает в CounterName значение Counter.GetName()
```

<a id="sym-979579"></a>

## UE::Insights::TimingProfiler::FTimingExporter::ExportCounterAsText::__anon211efddd1f02

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/TimingExporter.cpp, строка 1658 · function

```
UE::Insights::TimingProfiler::FTimingExporter::ExportCounterAsText::__anon211efddd1f02(const TraceServices::ICounter& Counter)
```

Лямбда AST · строки 1658–1738

```
1657 Захват лямбды — [&]
1660 Если (Params.bExportOps)
1662   Если (Counter.IsFloatingPoint())
1664     Вызывает Counter.EnumerateFloatOps(Params.IntervalStartTime, Params.IntervalEndTime, false, [&](double Time, TraceServices::ECounterOpType Op, double Value) { Writer.AppendValueAsTimestamp(Time); Writer.AppendSeparator(); switch (Op) { case TraceServices::ECounterOpType::Set: Writer.Append(UTF8TEXTVIEW("Set")); break; case TraceServices::ECounterOpType::Add: Writer.Append(UTF8TEXTVIEW("Add")); break; default: Writer.AppendValue(int32(Op)); } Writer.AppendSeparator(); Writer.AppendValue(Value); Writer.AppendLineEnd(); ++ValueCount; })
1686   Иначе
1688     Вызывает Counter.EnumerateOps(Params.IntervalStartTime, Params.IntervalEndTime, false, [&](double Time, TraceServices::ECounterOpType Op, int64 IntValue) { Writer.AppendValueAsTimestamp(Time); Writer.AppendSeparator(); switch (Op) { case TraceServices::ECounterOpType::Set: Writer.Append(UTF8TEXTVIEW("Set")); break; case TraceServices::ECounterOpType::Add: Writer.Append(UTF8TEXTVIEW("Add")); break; default: Writer.AppendValue(int32(Op)); } Writer.AppendSeparator(); Writer.AppendValue(IntValue); Writer.AppendLineEnd(); ++ValueCount; })
1711 Иначе
1713   Если (Counter.IsFloatingPoint())
1715     Вызывает Counter.EnumerateFloatValues(Params.IntervalStartTime, Params.IntervalEndTime, false, [&](double Time, double Value) { Writer.AppendValueAsTimestamp(Time); Writer.AppendSeparator(); Writer.AppendValue(Value); Writer.AppendLineEnd(); ++ValueCount; })
1725   Иначе
1727     Вызывает Counter.EnumerateValues(Params.IntervalStartTime, Params.IntervalEndTime, false, [&](double Time, int64 IntValue) { Writer.AppendValueAsTimestamp(Time); Writer.AppendSeparator(); Writer.AppendValue(IntValue); Writer.AppendLineEnd(); ++ValueCount; })
```

<a id="sym-979580"></a>

## UE::Insights::TimingProfiler::FTimingExporter::ExportCounterAsText::__anon211efddd1f02::__anon211efddd2002

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/TimingExporter.cpp, строка 1666 · function

```
UE::Insights::TimingProfiler::FTimingExporter::ExportCounterAsText::__anon211efddd1f02::__anon211efddd2002(double Time, TraceServices::ECounterOpType Op, double Value)
```

Лямбда AST · строки 1666–1684

```
1665 Захват лямбды — [&]
1667 Вызывает Writer.AppendValueAsTimestamp(Time)
1668 Вызывает Writer.AppendSeparator()
1669 Выбор ветви — switch (Op)
1671   Ветка TraceServices::ECounterOpType::Set
1672     Вызывает Writer.Append(UTF8TEXTVIEW("Set"))
1673     Выходит из ближайшего цикла или switch — break;
1674   Ветка TraceServices::ECounterOpType::Add
1675     Вызывает Writer.Append(UTF8TEXTVIEW("Add"))
1676     Выходит из ближайшего цикла или switch — break;
1677   Ветка default
1678     Вызывает Writer.AppendValue(int32(Op))
1680 Вызывает Writer.AppendSeparator()
1681 Вызывает Writer.AppendValue(Value)
1682 Вызывает Writer.AppendLineEnd()
1683 Операция — ++ValueCount
```

<a id="sym-979581"></a>

## UE::Insights::TimingProfiler::FTimingExporter::ExportCounterAsText::__anon211efddd1f02::__anon211efddd2102

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/TimingExporter.cpp, строка 1690 · function

```
UE::Insights::TimingProfiler::FTimingExporter::ExportCounterAsText::__anon211efddd1f02::__anon211efddd2102(double Time, TraceServices::ECounterOpType Op, int64 IntValue)
```

Лямбда AST · строки 1690–1708

```
1689 Захват лямбды — [&]
1691 Вызывает Writer.AppendValueAsTimestamp(Time)
1692 Вызывает Writer.AppendSeparator()
1693 Выбор ветви — switch (Op)
1695   Ветка TraceServices::ECounterOpType::Set
1696     Вызывает Writer.Append(UTF8TEXTVIEW("Set"))
1697     Выходит из ближайшего цикла или switch — break;
1698   Ветка TraceServices::ECounterOpType::Add
1699     Вызывает Writer.Append(UTF8TEXTVIEW("Add"))
1700     Выходит из ближайшего цикла или switch — break;
1701   Ветка default
1702     Вызывает Writer.AppendValue(int32(Op))
1704 Вызывает Writer.AppendSeparator()
1705 Вызывает Writer.AppendValue(IntValue)
1706 Вызывает Writer.AppendLineEnd()
1707 Операция — ++ValueCount
```

<a id="sym-979582"></a>

## UE::Insights::TimingProfiler::FTimingExporter::ExportCounterAsText::__anon211efddd1f02::__anon211efddd2202

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/TimingExporter.cpp, строка 1717 · function

```
UE::Insights::TimingProfiler::FTimingExporter::ExportCounterAsText::__anon211efddd1f02::__anon211efddd2202(double Time, double Value)
```

Лямбда AST · строки 1717–1723

```
1716 Захват лямбды — [&]
1718 Вызывает Writer.AppendValueAsTimestamp(Time)
1719 Вызывает Writer.AppendSeparator()
1720 Вызывает Writer.AppendValue(Value)
1721 Вызывает Writer.AppendLineEnd()
1722 Операция — ++ValueCount
```

<a id="sym-979583"></a>

## UE::Insights::TimingProfiler::FTimingExporter::ExportCounterAsText::__anon211efddd1f02::__anon211efddd2302

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/TimingExporter.cpp, строка 1729 · function

```
UE::Insights::TimingProfiler::FTimingExporter::ExportCounterAsText::__anon211efddd1f02::__anon211efddd2302(double Time, int64 IntValue)
```

Лямбда AST · строки 1729–1735

```
1728 Захват лямбды — [&]
1730 Вызывает Writer.AppendValueAsTimestamp(Time)
1731 Вызывает Writer.AppendSeparator()
1732 Вызывает Writer.AppendValue(IntValue)
1733 Вызывает Writer.AppendLineEnd()
1734 Операция — ++ValueCount
```

<a id="sym-979584"></a>

## UE::Insights::TimingProfiler::FTimingExporter::GetNonCollidingId

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/TimingExporter.cpp, строка 1754 · function

```
uint32 UE::Insights::TimingProfiler::FTimingExporter::GetNonCollidingId(uint32 QueueId)
```

AST · строки 1754–1757

```
1756 Возвращает QueueId + (1 << 16)
```

<a id="sym-979585"></a>

## UE::Insights::TimingProfiler::FTimingExporter::GetFrameTypeNonCollidingId

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/TimingExporter.cpp, строка 1761 · function

```
uint32 UE::Insights::TimingProfiler::FTimingExporter::GetFrameTypeNonCollidingId(uint32 FrameType)
```

AST · строки 1761–1764

```
1763 Возвращает FrameType + (1 << 24)
```

<a id="sym-979586"></a>

## UE::Insights::TimingProfiler::FTimingExporter::FTimingExporter

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/TimingExporter.h, строка 219 · prototype

```
UE::Insights::TimingProfiler::FTimingExporter::FTimingExporter(const TraceServices::IAnalysisSession & InSession)
```

[Разбор связанной реализации](symbols-0980.md#sym-979518)

<a id="sym-979587"></a>

## UE::Insights::TimingProfiler::FTimingExporter::~FTimingExporter

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/TimingExporter.h, строка 220 · prototype

```
UE::Insights::TimingProfiler::FTimingExporter::~FTimingExporter()
```

[Разбор связанной реализации](symbols-0980.md#sym-979519)

<a id="sym-979588"></a>

## UE::Insights::TimingProfiler::FTimingExporter::ExportThreadsAsText

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/TimingExporter.h, строка 225 · prototype

```
int32 UE::Insights::TimingProfiler::FTimingExporter::ExportThreadsAsText(const FString & Filename,FExportThreadsParams & Params) const
```

[Разбор связанной реализации](symbols-0980.md#sym-979522)

<a id="sym-979589"></a>

## UE::Insights::TimingProfiler::FTimingExporter::ExportTimersAsText

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/TimingExporter.h, строка 227 · prototype

```
int32 UE::Insights::TimingProfiler::FTimingExporter::ExportTimersAsText(const FString & Filename,FExportTimersParams & Params) const
```

[Разбор связанной реализации](symbols-0980.md#sym-979525)

<a id="sym-979590"></a>

## UE::Insights::TimingProfiler::FTimingExporter::ExportTimingEventsAsText

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/TimingExporter.h, строка 229 · prototype

```
int32 UE::Insights::TimingProfiler::FTimingExporter::ExportTimingEventsAsText(const FString & Filename,FExportTimingEventsParams & Params) const
```

[Разбор связанной реализации](symbols-0980.md#sym-979537)

<a id="sym-979591"></a>

## UE::Insights::TimingProfiler::FTimingExporter::ExportTimerStatisticsAsText

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/TimingExporter.h, строка 236 · prototype

```
int32 UE::Insights::TimingProfiler::FTimingExporter::ExportTimerStatisticsAsText(const FString & Filename,FExportTimerStatisticsParams & Params) const
```

[Разбор связанной реализации](symbols-0980.md#sym-979547)

Комментарий исходника

```
Exports Timer Statistics (min,max, inclusive average, exclusive average, etc.).
Supports specifying a range to export via bookmarks, but does not support timer selection via -timers
or column selection via -columns yet
```

<a id="sym-979592"></a>

## UE::Insights::TimingProfiler::FTimingExporter::ExportTimerCalleesAsText

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/TimingExporter.h, строка 238 · prototype

```
int32 UE::Insights::TimingProfiler::FTimingExporter::ExportTimerCalleesAsText(const FString & Filename,const FExportTimerCalleesParams & Params) const
```

[Разбор связанной реализации](symbols-0980.md#sym-979551)

<a id="sym-979593"></a>

## UE::Insights::TimingProfiler::FTimingExporter::ExportCountersAsText

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/TimingExporter.h, строка 240 · prototype

```
int32 UE::Insights::TimingProfiler::FTimingExporter::ExportCountersAsText(const FString & Filename,FExportCountersParams & Params) const
```

[Разбор связанной реализации](symbols-0980.md#sym-979573)

<a id="sym-979594"></a>

## UE::Insights::TimingProfiler::FTimingExporter::ExportCounterAsText

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/TimingExporter.h, строка 242 · prototype

```
int32 UE::Insights::TimingProfiler::FTimingExporter::ExportCounterAsText(const FString & Filename,uint32 CounterId,FExportCounterParams & Params) const
```

[Разбор связанной реализации](symbols-0980.md#sym-979577)

<a id="sym-979595"></a>

## UE::Insights::TimingProfiler::FTimingExporter::MakeExportTimingEventsColumnList

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/TimingExporter.h, строка 247 · prototype

```
void UE::Insights::TimingProfiler::FTimingExporter::MakeExportTimingEventsColumnList(const FString & InColumnsString,TArray<FName> & OutColumnList) const
```

[Разбор связанной реализации](symbols-0980.md#sym-979527)

<a id="sym-979596"></a>

## UE::Insights::TimingProfiler::FTimingExporter::GetRegions

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/TimingExporter.h, строка 249 · prototype

```
void UE::Insights::TimingProfiler::FTimingExporter::GetRegions(const FString & InRegionNamePattern,TMap<FString,FTimeRegionGroup> & OutRegionGroups) const
```

[Разбор связанной реализации](symbols-0980.md#sym-979538)

<a id="sym-979597"></a>

## UE::Insights::TimingProfiler::FTimingExporter::EnumerateRegions

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/TimingExporter.h, строка 250 · prototype

```
int32 UE::Insights::TimingProfiler::FTimingExporter::EnumerateRegions(const TMap<FString,FTimeRegionGroup> & InRegionGroups,const FString & InFilenamePattern,TFunction<void (const FString &,const FString &,double,double)> InCallback) const
```

[Разбор связанной реализации](symbols-0980.md#sym-979542)

<a id="sym-979598"></a>

## UE::Insights::TimingProfiler::FTimingExporter::MakeThreadFilterInclusive

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/TimingExporter.h, строка 256 · prototype

```
FThreadFilterFunc UE::Insights::TimingProfiler::FTimingExporter::MakeThreadFilterInclusive(const FString & InFilterString,TSet<uint32> & OutIncludedThreads) const
```

[Разбор связанной реализации](symbols-0980.md#sym-979555)

<a id="sym-979599"></a>

## UE::Insights::TimingProfiler::FTimingExporter::MakeThreadFilterInclusive

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/TimingExporter.h, строка 264 · prototype

```
FThreadFilterFunc UE::Insights::TimingProfiler::FTimingExporter::MakeThreadFilterInclusive(const TSet<uint32> & IncludedThreads)
```

Комментарий исходника

```
Makes a FThreadFilterFunc using a set of included list of threads.
Note: The set is referenced in the returned function.
@param IncludedThreads The set of thread ids to be accepted by filter.
@return The FThreadFilterFunc function.
```

<a id="sym-979600"></a>

## UE::Insights::TimingProfiler::FTimingExporter::MakeThreadFilterExclusive

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/TimingExporter.h, строка 272 · prototype

```
FThreadFilterFunc UE::Insights::TimingProfiler::FTimingExporter::MakeThreadFilterExclusive(const TSet<uint32> & ExcludedThreads)
```

Комментарий исходника

```
Makes a FThreadFilterFunc using a set of excluded list of threads.
Note: The set is referenced in the returned function.
@param ExcludedThreads The set of thread ids to be rejected by filter.
@return The FThreadFilterFunc function.
```

<a id="sym-979601"></a>

## UE::Insights::TimingProfiler::FTimingExporter::MakeTimingEventFilterByTimersInclusive

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/TimingExporter.h, строка 277 · prototype

```
FTimingEventFilterFunc UE::Insights::TimingProfiler::FTimingExporter::MakeTimingEventFilterByTimersInclusive(const FString & InFilterString,TSet<uint32> & OutIncludedTimers) const
```

[Разбор связанной реализации](symbols-0980.md#sym-979565)

<a id="sym-979602"></a>

## UE::Insights::TimingProfiler::FTimingExporter::MakeTimingEventFilterByTimersInclusive

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/TimingExporter.h, строка 285 · prototype

```
FTimingEventFilterFunc UE::Insights::TimingProfiler::FTimingExporter::MakeTimingEventFilterByTimersInclusive(const TSet<uint32> & IncludedTimers)
```

[Разбор связанной реализации](symbols-0980.md#sym-979566)

Комментарий исходника

```
Makes a FTimingEventFilterFunc using a set of included list of timers.
Note: The set is referenced in the returned function.
@param IncludedTimers The set of timer ids to be accepted by filter.
@return The TimingEventFilter function.
```

<a id="sym-979603"></a>

## UE::Insights::TimingProfiler::FTimingExporter::MakeTimingEventFilterByTimersExclusive

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/TimingExporter.h, строка 293 · prototype

```
FTimingEventFilterFunc UE::Insights::TimingProfiler::FTimingExporter::MakeTimingEventFilterByTimersExclusive(const TSet<uint32> & ExcludedTimers)
```

[Разбор связанной реализации](symbols-0980.md#sym-979570)

Комментарий исходника

```
Makes a FTimingEventFilterFunc using a set of excluded list of timers.
Note: The set is referenced in the returned function.
@param ExcludedTimers The set of timer ids to be rejected by filter.
@return The TimingEventFilter function. Can be nullptr (i.e. no filter).
```

<a id="sym-979604"></a>

## UE::Insights::TimingProfiler::FTimingExporter::OpenExportFile

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/TimingExporter.h, строка 296 · prototype

```
TUniquePtr<IFileHandle> UE::Insights::TimingProfiler::FTimingExporter::OpenExportFile(const TCHAR * InFilename) const
```

[Разбор связанной реализации](symbols-0980.md#sym-979520)

<a id="sym-979605"></a>

## UE::Insights::TimingProfiler::FTimingExporter::Error

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/TimingExporter.h, строка 297 · prototype

```
void UE::Insights::TimingProfiler::FTimingExporter::Error(const TCHAR * InTitle,const TCHAR * InMessage) const
```

[Разбор связанной реализации](symbols-0980.md#sym-979521)

<a id="sym-979606"></a>

## UE::Insights::TimingProfiler::FTimingExporter::ExportTimingEvents_InitColumns

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/TimingExporter.h, строка 298 · prototype

```
void UE::Insights::TimingProfiler::FTimingExporter::ExportTimingEvents_InitColumns() const
```

[Разбор связанной реализации](symbols-0980.md#sym-979526)

<a id="sym-979607"></a>

## UE::Insights::TimingProfiler::FTimingExporter::ExportTimingEvents_WriteHeader

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/TimingExporter.h, строка 299 · prototype

```
void UE::Insights::TimingProfiler::FTimingExporter::ExportTimingEvents_WriteHeader(FExportTimingEventsInternalParams & Params) const
```

[Разбор связанной реализации](symbols-0980.md#sym-979528)

<a id="sym-979608"></a>

## UE::Insights::TimingProfiler::FTimingExporter::ExportTimingEvents_WriteEvents

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/TimingExporter.h, строка 300 · prototype

```
int32 UE::Insights::TimingProfiler::FTimingExporter::ExportTimingEvents_WriteEvents(FExportTimingEventsInternalParams & Params) const
```

[Разбор связанной реализации](symbols-0980.md#sym-979529)

<a id="sym-979609"></a>

## UE::Insights::TimingProfiler::FTimingExporter::ExportTimingEventsAsTextByRegions

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/TimingExporter.h, строка 301 · prototype

```
int32 UE::Insights::TimingProfiler::FTimingExporter::ExportTimingEventsAsTextByRegions(const FString & FilenamePattern,FExportTimingEventsParams & Params) const
```

[Разбор связанной реализации](symbols-0980.md#sym-979535)

<a id="sym-979610"></a>

## UE::Insights::TimingProfiler::FTimingExporter::ExportTimerStatisticsAsTextByRegions

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/TimingExporter.h, строка 302 · prototype

```
int32 UE::Insights::TimingProfiler::FTimingExporter::ExportTimerStatisticsAsTextByRegions(const FString & Filename,FExportTimerStatisticsParams & Params) const
```

[Разбор связанной реализации](symbols-0980.md#sym-979543)

<a id="sym-979611"></a>

## UE::Insights::TimingProfiler::FTimingExporter::ExportTimerCalleesByRegions

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/TimingExporter.h, строка 303 · prototype

```
int32 UE::Insights::TimingProfiler::FTimingExporter::ExportTimerCalleesByRegions(const FString & FilenamePattern,const FExportTimerCalleesParams & Params) const
```

[Разбор связанной реализации](symbols-0980.md#sym-979549)

<a id="sym-979612"></a>

## UE::Insights::TimingProfiler::FTimingExporter::ExportCounterAsTextByRegions

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/TimingExporter.h, строка 304 · prototype

```
int32 UE::Insights::TimingProfiler::FTimingExporter::ExportCounterAsTextByRegions(const FString & Filename,uint32 CounterId,FExportCounterParams & Params) const
```

[Разбор связанной реализации](symbols-0980.md#sym-979575)

<a id="sym-979613"></a>

## UE::Insights::TimingProfiler::FTimingExporter::GetNonCollidingId

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/TimingExporter.h, строка 305 · prototype

```
uint32 UE::Insights::TimingProfiler::FTimingExporter::GetNonCollidingId(uint32 QueueId)
```

[Разбор связанной реализации](symbols-0980.md#sym-979584)

<a id="sym-979614"></a>

## UE::Insights::TimingProfiler::FTimingExporter::GetFrameTypeNonCollidingId

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/TimingExporter.h, строка 306 · prototype

```
uint32 UE::Insights::TimingProfiler::FTimingExporter::GetFrameTypeNonCollidingId(uint32 FrameType)
```

[Разбор связанной реализации](symbols-0980.md#sym-979585)

<a id="sym-979615"></a>

## UE::Insights::TimingProfiler::FTimingRegionsViewCommands::FTimingRegionsViewCommands

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/TimingRegionsSharedState.cpp, строка 34 · prototype

```
UE::Insights::TimingProfiler::FTimingRegionsViewCommands::FTimingRegionsViewCommands()
```

[Разбор связанной реализации](symbols-0980.md#sym-979618)

<a id="sym-979616"></a>

## UE::Insights::TimingProfiler::FTimingRegionsViewCommands::~FTimingRegionsViewCommands

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/TimingRegionsSharedState.cpp, строка 35 · function

```
UE::Insights::TimingProfiler::FTimingRegionsViewCommands::~FTimingRegionsViewCommands()
```

AST · строки 35–35

```
35 Пустое тело функции.
```

<a id="sym-979617"></a>

## UE::Insights::TimingProfiler::FTimingRegionsViewCommands::RegisterCommands

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/TimingRegionsSharedState.cpp, строка 36 · prototype

```
void UE::Insights::TimingProfiler::FTimingRegionsViewCommands::RegisterCommands()
```

Реализация для этой записи пока не установлена.

<a id="sym-979618"></a>

## UE::Insights::TimingProfiler::FTimingRegionsViewCommands::FTimingRegionsViewCommands

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/TimingRegionsSharedState.cpp, строка 46 · function

```
UE::Insights::TimingProfiler::FTimingRegionsViewCommands::FTimingRegionsViewCommands()
```

AST · строки 46–53

```
47 Инициализирует — : TCommands<FTimingRegionsViewCommands>( TEXT("FTimingRegionsViewCommands"), NSLOCTEXT("Contexts", "FTimingRegionsViewCommands", "Insights - Timing View - Timing Regions"), NAME_None, FInsightsStyle::GetStyleSetName())
52 Пустое тело функции.
```

<a id="sym-979619"></a>

## UE::Insights::TimingProfiler::FTimingRegionsViewCommands::RegisterCommands

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/TimingRegionsSharedState.cpp, строка 59 · function

```
UE_DISABLE_OPTIMIZATION_SHIP void UE::Insights::TimingProfiler::FTimingRegionsViewCommands::RegisterCommands()
```

AST · строки 59–76

```
61 Вызывает UI_COMMAND(ShowHideTimingRegionsTrack, "Timing Regions Track", "Shows/hides the Timing Regions track(s).", EUserInterfaceActionType::ToggleButton, FInputChord(EModifierKey::Control, EKeys::R))
66 Вызывает UI_COMMAND(ColorTimingRegionsTrackByCategory, "Color Regions by Category", "Color Timing Regions by Category instead of by Name.", EUserInterfaceActionType::ToggleButton, FInputChord())
71 Вызывает UI_COMMAND(CreateRegionTracksByCategory, "Split Timing Regions into individual Tracks per Category", "Creates a Timing Regions track for each category instead of a single combined one.", EUserInterfaceActionType::ToggleButton, FInputChord())
```

<a id="sym-979620"></a>

## UE::Insights::TimingProfiler::FTimingRegionsSharedState::FTimingRegionsSharedState

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/TimingRegionsSharedState.cpp, строка 83 · function

```
UE_ENABLE_OPTIMIZATION_SHIP UE::Insights::TimingProfiler::FTimingRegionsSharedState::FTimingRegionsSharedState(STimingView * InTimingView)
```

AST · строки 83–87

```
84 Инициализирует — : TimingView(InTimingView)
86 Вызывает check(TimingView != nullptr)
```

<a id="sym-979621"></a>

## UE::Insights::TimingProfiler::FTimingRegionsSharedState::OnBeginSession

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/TimingRegionsSharedState.cpp, строка 91 · function

```
void UE::Insights::TimingProfiler::FTimingRegionsSharedState::OnBeginSession(Timing::ITimingViewSession & InSession)
```

AST · строки 91–100

```
93 Если (&InSession != TimingView)
95   Завершает вызов без значения
98 Вызывает AllRegionsTrack.Reset()
99 Вызывает TimingRegionTracksPerCategory.Reset()
```

<a id="sym-979622"></a>

## UE::Insights::TimingProfiler::FTimingRegionsSharedState::OnEndSession

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/TimingRegionsSharedState.cpp, строка 104 · function

```
void UE::Insights::TimingProfiler::FTimingRegionsSharedState::OnEndSession(Timing::ITimingViewSession & InSession)
```

AST · строки 104–113

```
106 Если (&InSession != TimingView)
108   Завершает вызов без значения
111 Вызывает AllRegionsTrack.Reset()
112 Вызывает TimingRegionTracksPerCategory.Reset()
```

<a id="sym-979623"></a>

## UE::Insights::TimingProfiler::FTimingRegionsSharedState::CreateRequiredTracks

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/TimingRegionsSharedState.cpp, строка 117 · function

```
void UE::Insights::TimingProfiler::FTimingRegionsSharedState::CreateRequiredTracks()
```

AST · строки 117–183

```
120 Если (!bShowHideRegionsTrack)
122   Если (AllRegionsTrack)
124     Вызывает TimingView->RemoveScrollableTrack(AllRegionsTrack)
125     Вызывает AllRegionsTrack.Reset()
128   Перебор — for (auto& KV : TimingRegionTracksPerCategory)
130     Вызывает TimingView->RemoveScrollableTrack(KV.Value)
132   Вызывает TimingRegionTracksPerCategory.Reset()
133   Завершает вызов без значения
136 Если (bCreateRegionTracksByCategory)
138   Если (AllRegionsTrack)
140     Вызывает TimingView->RemoveScrollableTrack(AllRegionsTrack)
141     Вызывает AllRegionsTrack.Reset()
144 Иначе
146   Если (!AllRegionsTrack)
148     Записывает в AllRegionsTrack значение MakeShared<FTimingRegionsTrack>(*this)
149     Вызывает AllRegionsTrack->SetOrder(FTimingTrackOrder::First + 100)
150     Вызывает AllRegionsTrack->SetVisibilityFlag(bShowHideRegionsTrack)
151     Вызывает TimingView->AddScrollableTrack(AllRegionsTrack)
155 Если (!bCreateRegionTracksByCategory)
157   Перебор — for (auto& KV : TimingRegionTracksPerCategory)
159     Вызывает TimingView->RemoveScrollableTrack(KV.Value)
161   Вызывает TimingRegionTracksPerCategory.Reset()
163 Иначе
166   Объявляет — TSharedPtr<const TraceServices::IAnalysisSession> Session = FInsightsManager::Get()->GetSession();
167   Объявляет — const TraceServices::IRegionProvider& RegionProvider = TraceServices::ReadRegionProvider(*Session);
168   Объявляет — TraceServices::FProviderReadScopeLock RegionProviderScopedLock(RegionProvider);
170   Вызывает RegionProvider.EnumerateTimelinesByCategory([this, &RegionProvider](const TraceServices::IRegionTimeline& Timeline, const TCHAR* Category) { if (!TimingRegionTracksPerCategory.Contains(Category)) { auto NewTrack = MakeShared<FTimingRegionsTrack>(*this); NewTrack->SetRegionsCategory(Category); NewTrack->SetOrder( Category == RegionProvider.GetUncategorizedRegionCategoryName() ? FTimingTrackOrder::First + 100 : FTimingTrackOrder::First + 101); NewTrack->SetVisibilityFlag(true); TimingView->AddScrollableTrack(NewTrack); TimingRegionTracksPerCategory.Add(Category, NewTrack); } })
```

<a id="sym-979624"></a>

## UE::Insights::TimingProfiler::FTimingRegionsSharedState::CreateRequiredTracks::__anona0a3b4530102

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/TimingRegionsSharedState.cpp, строка 171 · function

```
UE::Insights::TimingProfiler::FTimingRegionsSharedState::CreateRequiredTracks::__anona0a3b4530102(const TraceServices::IRegionTimeline& Timeline, const TCHAR* Category)
```

Лямбда AST · строки 171–181

```
170 Захват лямбды — [this, &RegionProvider]
172 Если (!TimingRegionTracksPerCategory.Contains(Category))
174   Объявляет — auto NewTrack = MakeShared<FTimingRegionsTrack>(*this);
175   Вызывает NewTrack->SetRegionsCategory(Category)
176   Вызывает NewTrack->SetOrder( Category == RegionProvider.GetUncategorizedRegionCategoryName() ? FTimingTrackOrder::First + 100 : FTimingTrackOrder::First + 101)
177   Вызывает NewTrack->SetVisibilityFlag(true)
178   Вызывает TimingView->AddScrollableTrack(NewTrack)
179   Вызывает TimingRegionTracksPerCategory.Add(Category, NewTrack)
```

<a id="sym-979625"></a>

## UE::Insights::TimingProfiler::FTimingRegionsSharedState::Tick

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/TimingRegionsSharedState.cpp, строка 185 · function

```
void UE::Insights::TimingProfiler::FTimingRegionsSharedState::Tick(Timing::ITimingViewSession & InSession,const TraceServices::IAnalysisSession & InAnalysisSession)
```

AST · строки 185–193

```
187 Если (&InSession != TimingView)
189   Завершает вызов без значения
192 Вызывает CreateRequiredTracks()
```

<a id="sym-979626"></a>

## UE::Insights::TimingProfiler::FTimingRegionsSharedState::ShowHideRegionsTrack

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/TimingRegionsSharedState.cpp, строка 197 · function

```
void UE::Insights::TimingProfiler::FTimingRegionsSharedState::ShowHideRegionsTrack()
```

AST · строки 197–207

```
199 Записывает в bShowHideRegionsTrack значение !bShowHideRegionsTrack
201 Вызывает CreateRequiredTracks()
203 Если (TimingView)
205   Вызывает TimingView->HandleTrackVisibilityChanged()
```

<a id="sym-979627"></a>

## UE::Insights::TimingProfiler::FTimingRegionsSharedState::ToggleColorRegionsByCategory

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/TimingRegionsSharedState.cpp, строка 209 · function

```
void UE::Insights::TimingProfiler::FTimingRegionsSharedState::ToggleColorRegionsByCategory()
```

AST · строки 209–221

```
211 Записывает в bColorRegionsByCategory значение !bColorRegionsByCategory
213 Если (AllRegionsTrack.IsValid())
215   Вызывает AllRegionsTrack->SetDirtyFlag()
217 Перебор — for (auto& KV : TimingRegionTracksPerCategory)
219   Вызывает KV.Value->SetDirtyFlag()
```

<a id="sym-979628"></a>

## UE::Insights::TimingProfiler::FTimingRegionsSharedState::ToggleShouldCreateRegionTracksByCategory

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/TimingRegionsSharedState.cpp, строка 223 · function

```
void UE::Insights::TimingProfiler::FTimingRegionsSharedState::ToggleShouldCreateRegionTracksByCategory()
```

AST · строки 223–233

```
225 Записывает в bCreateRegionTracksByCategory значение !bCreateRegionTracksByCategory
227 Вызывает CreateRequiredTracks()
229 Если (TimingView)
231   Вызывает TimingView->HandleTrackVisibilityChanged()
```

<a id="sym-979629"></a>

## UE::Insights::TimingProfiler::FTimingRegionsSharedState::ExtendOtherTracksFilterMenu

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/TimingRegionsSharedState.cpp, строка 237 · function

```
void UE::Insights::TimingProfiler::FTimingRegionsSharedState::ExtendOtherTracksFilterMenu(Timing::ITimingViewSession & InSession,FMenuBuilder & InOutMenuBuilder)
```

AST · строки 237–251

```
239 Если (&InSession != TimingView)
241   Завершает вызов без значения
244 Вызывает InOutMenuBuilder.BeginSection("Timing Regions", LOCTEXT("ContextMenu_Section_Regions", "Timing Regions"))
246 Вызывает InOutMenuBuilder.AddMenuEntry(FTimingRegionsViewCommands::Get().ShowHideTimingRegionsTrack)
247 Вызывает InOutMenuBuilder.AddMenuEntry(FTimingRegionsViewCommands::Get().ColorTimingRegionsTrackByCategory)
248 Вызывает InOutMenuBuilder.AddMenuEntry(FTimingRegionsViewCommands::Get().CreateRegionTracksByCategory)
250 Вызывает InOutMenuBuilder.EndSection()
```

<a id="sym-979630"></a>

## UE::Insights::TimingProfiler::FTimingRegionsSharedState::BindCommands

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/TimingRegionsSharedState.cpp, строка 255 · function

```
void UE::Insights::TimingProfiler::FTimingRegionsSharedState::BindCommands()
```

AST · строки 255–279

```
257 Вызывает FTimingRegionsViewCommands::Register()
259 Объявляет — TSharedPtr<FUICommandList> CommandList = TimingView->GetCommandList();
260 Вызывает ensure(CommandList.IsValid())
262 Вызывает CommandList->MapAction( FTimingRegionsViewCommands::Get().ShowHideTimingRegionsTrack, FExecuteAction::CreateSP(this, &FTimingRegionsSharedState::ShowHideRegionsTrack), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &FTimingRegionsSharedState::IsRegionsTrackVisible))
268 Вызывает CommandList->MapAction( FTimingRegionsViewCommands::Get().ColorTimingRegionsTrackByCategory, FExecuteAction::CreateSP(this, &FTimingRegionsSharedState::ToggleColorRegionsByCategory), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &FTimingRegionsSharedState::ShouldColorRegionsByCategory))
274 Вызывает CommandList->MapAction( FTimingRegionsViewCommands::Get().CreateRegionTracksByCategory, FExecuteAction::CreateSP(this, &FTimingRegionsSharedState::ToggleShouldCreateRegionTracksByCategory), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &FTimingRegionsSharedState::ShouldCreateRegionTracksByCategory))
```

<a id="sym-979631"></a>

## UE::Insights::TimingProfiler::FTimingRegionsSharedState::FTimingRegionsSharedState

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/TimingRegionsSharedState.h, строка 30 · prototype

```
UE::Insights::TimingProfiler::FTimingRegionsSharedState::FTimingRegionsSharedState(STimingView * InTimingView)
```

Реализация для этой записи пока не установлена.

<a id="sym-979632"></a>

## UE::Insights::TimingProfiler::FTimingRegionsSharedState::~FTimingRegionsSharedState

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/TimingRegionsSharedState.h, строка 31 · prototype

```
UE::Insights::TimingProfiler::FTimingRegionsSharedState::~FTimingRegionsSharedState()
```

Явное объявление · строки 31–31

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-979633"></a>

## UE::Insights::TimingProfiler::FTimingRegionsSharedState::OnBeginSession

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/TimingRegionsSharedState.h, строка 36 · prototype

```
void UE::Insights::TimingProfiler::FTimingRegionsSharedState::OnBeginSession(Timing::ITimingViewSession & InSession)
```

[Разбор связанной реализации](symbols-0980.md#sym-979621)

<a id="sym-979634"></a>

## UE::Insights::TimingProfiler::FTimingRegionsSharedState::OnEndSession

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/TimingRegionsSharedState.h, строка 37 · prototype

```
void UE::Insights::TimingProfiler::FTimingRegionsSharedState::OnEndSession(Timing::ITimingViewSession & InSession)
```

[Разбор связанной реализации](symbols-0980.md#sym-979622)

<a id="sym-979635"></a>

## UE::Insights::TimingProfiler::FTimingRegionsSharedState::Tick

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/TimingRegionsSharedState.h, строка 38 · prototype

```
void UE::Insights::TimingProfiler::FTimingRegionsSharedState::Tick(Timing::ITimingViewSession & InSession,const TraceServices::IAnalysisSession & InAnalysisSession)
```

[Разбор связанной реализации](symbols-0980.md#sym-979625)

<a id="sym-979636"></a>

## UE::Insights::TimingProfiler::FTimingRegionsSharedState::ExtendOtherTracksFilterMenu

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/TimingRegionsSharedState.h, строка 39 · prototype

```
void UE::Insights::TimingProfiler::FTimingRegionsSharedState::ExtendOtherTracksFilterMenu(Timing::ITimingViewSession & InSession,FMenuBuilder & InOutMenuBuilder)
```

[Разбор связанной реализации](symbols-0980.md#sym-979629)

<a id="sym-979637"></a>

## UE::Insights::TimingProfiler::FTimingRegionsSharedState::BindCommands

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/TimingRegionsSharedState.h, строка 43 · prototype

```
void UE::Insights::TimingProfiler::FTimingRegionsSharedState::BindCommands()
```

[Разбор связанной реализации](symbols-0980.md#sym-979630)

<a id="sym-979638"></a>

## UE::Insights::TimingProfiler::FTimingRegionsSharedState::IsRegionsTrackVisible

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/TimingRegionsSharedState.h, строка 45 · function

```
bool UE::Insights::TimingProfiler::FTimingRegionsSharedState::IsRegionsTrackVisible() const
```

AST · строки 45–45

```
45 Возвращает bShowHideRegionsTrack
```

<a id="sym-979639"></a>

## UE::Insights::TimingProfiler::FTimingRegionsSharedState::ShowHideRegionsTrack

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/TimingRegionsSharedState.h, строка 46 · prototype

```
void UE::Insights::TimingProfiler::FTimingRegionsSharedState::ShowHideRegionsTrack()
```

[Разбор связанной реализации](symbols-0980.md#sym-979626)

<a id="sym-979640"></a>

## UE::Insights::TimingProfiler::FTimingRegionsSharedState::ShouldColorRegionsByCategory

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/TimingRegionsSharedState.h, строка 47 · function

```
bool UE::Insights::TimingProfiler::FTimingRegionsSharedState::ShouldColorRegionsByCategory() const
```

AST · строки 47–47

```
47 Возвращает bColorRegionsByCategory
```

<a id="sym-979641"></a>

## UE::Insights::TimingProfiler::FTimingRegionsSharedState::ToggleColorRegionsByCategory

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/TimingRegionsSharedState.h, строка 48 · prototype

```
void UE::Insights::TimingProfiler::FTimingRegionsSharedState::ToggleColorRegionsByCategory()
```

[Разбор связанной реализации](symbols-0980.md#sym-979627)

<a id="sym-979642"></a>

## UE::Insights::TimingProfiler::FTimingRegionsSharedState::ShouldCreateRegionTracksByCategory

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/TimingRegionsSharedState.h, строка 49 · function

```
bool UE::Insights::TimingProfiler::FTimingRegionsSharedState::ShouldCreateRegionTracksByCategory() const
```

AST · строки 49–49

```
49 Возвращает bCreateRegionTracksByCategory
```

<a id="sym-979643"></a>

## UE::Insights::TimingProfiler::FTimingRegionsSharedState::ToggleShouldCreateRegionTracksByCategory

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/TimingRegionsSharedState.h, строка 50 · prototype

```
void UE::Insights::TimingProfiler::FTimingRegionsSharedState::ToggleShouldCreateRegionTracksByCategory()
```

[Разбор связанной реализации](symbols-0980.md#sym-979628)

<a id="sym-979644"></a>

## UE::Insights::TimingProfiler::FTimingRegionsSharedState::CreateRequiredTracks

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/ViewModels/TimingRegionsSharedState.h, строка 54 · prototype

```
void UE::Insights::TimingProfiler::FTimingRegionsSharedState::CreateRequiredTracks()
```

[Разбор связанной реализации](symbols-0980.md#sym-979623)

Комментарий исходника

```
creates/destroys AllRegions/per-category tracks to make sure they match with bCreateRegionTracksByCategory
```

<a id="sym-979645"></a>

## UE::Insights::TimingProfiler::SFrameTrack::SFrameTrack

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SFrameTrack.cpp, строка 59 · function

```
UE::Insights::TimingProfiler::SFrameTrack::SFrameTrack()
```

Передаёт управление Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 59–62

```
61 Вызывает Reset()
```

<a id="sym-979646"></a>

## UE::Insights::TimingProfiler::SFrameTrack::~SFrameTrack

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SFrameTrack.cpp, строка 66 · function

```
UE::Insights::TimingProfiler::SFrameTrack::~SFrameTrack()
```

AST · строки 66–97

```
68 Вызывает UnregisterTimingViewCallbacks()
70 Если (OnAnnotationStoreChangedHandle.IsValid())
72   Если (FTraceInsightsModule* Module = static_cast<FTraceInsightsModule*>( FModuleManager::GetModulePtr<IUnrealInsightsModule>("TraceInsights")))
75     Вызывает Module->GetUserAnnotationsExtender().GetOnAnnotationStoreChanged().Remove(OnAnnotationStoreChangedHandle)
79 Объявляет — TSharedPtr<FTimingProfilerManager> ProfilerManager = FTimingProfilerManager::Get();
80 Объявляет — TSharedPtr<STimingProfilerWindow> ProfilerWindow = ProfilerManager.IsValid() ? ProfilerManager->GetProfilerWindow() : nullptr;
81 Если (ProfilerWindow.IsValid())
83   Объявляет — TArray<uint32> TimerIds;
84   Перебор — for (TSharedPtr<FFrameTrackSeries>& Series : AllSeries)
86     Если (Series->Is<FTimerFrameStatsTrackSeries>())
88       Вызывает TimerIds.Add(Series->As<FTimerFrameStatsTrackSeries>().GetTimerId())
91   Вызывает AllSeries.Reset()
92   Перебор — for (uint32 TimerId : TimerIds)
94     Вызывает ProfilerWindow->OnTimerAddedToGraphsChanged(TimerId)
```

<a id="sym-979647"></a>

## UE::Insights::TimingProfiler::SFrameTrack::Reset

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SFrameTrack.cpp, строка 101 · function

```
void UE::Insights::TimingProfiler::SFrameTrack::Reset()
```

AST · строки 101–164

```
103 Объявляет — const FInsightsSettings& Settings = FInsightsManager::Get()->GetSettings();
105 Вызывает Viewport.Reset()
106 Объявляет — FAxisViewportInt32& ViewportX = Viewport.GetHorizontalAxisViewport();
107 Вызывает ViewportX.SetScaleLimits(0.0001f, 16.0f)
108 Вызывает ViewportX.SetScale(16.0f)
109 Объявляет — FAxisViewportDouble& ViewportY = Viewport.GetVerticalAxisViewport();
110 Вызывает ViewportY.SetScaleLimits(0.01, 1000000.0)
111 Вызывает ViewportY.SetScale(1500.0)
112 Записывает в bIsViewportDirty значение true
114 Записывает в bIsStateDirty значение true
116 Записывает в bIsAutoZoomEnabled значение true
117 Записывает в AutoZoomViewportPos значение ViewportX.GetPos()
118 Записывает в AutoZoomViewportScale значение ViewportX.GetScale()
119 Записывает в AutoZoomViewportSize значение 0.0f
121 Записывает в bZoomTimingViewOnFrameSelection значение Settings.IsAutoZoomOnFrameSelectionEnabled()
123 Записывает в AnalysisSyncNextTimestamp значение 0
125 Записывает в bShowUpperThresholdLine значение Settings.IsShowUpperThresholdLineEnabled()
126 Записывает в bShowLowerThresholdLine значение Settings.IsShowLowerThresholdLineEnabled()
128 Записывает в UpperThresholdTime значение FMath::Clamp(Settings.GetUpperThresholdTime(), MinThresholdTime, MaxThresholdTime)
129 Записывает в LowerThresholdTime значение FMath::Clamp(Settings.GetLowerThresholdTime(), MinThresholdTime, MaxThresholdTime)
131 Записывает в bShowUpperThresholdAsFps значение Settings.IsShowUpperThresholdAsFpsEnabled()
132 Записывает в bShowLowerThresholdAsFps значение Settings.IsShowLowerThresholdAsFpsEnabled()
134 Записывает в MousePosition значение FVector2D::ZeroVector
136 Записывает в MousePositionOnButtonDown значение FVector2D::ZeroVector
137 Записывает в ViewportPosXOnButtonDown значение 0.0f
139 Записывает в MousePositionOnButtonUp значение FVector2D::ZeroVector
141 Записывает в bIsLMB_Pressed значение false
142 Записывает в bIsRMB_Pressed значение false
144 Записывает в bIsScrolling значение false
146 Записывает в bDrawVerticalAxisLabelsOnLeftSide значение false
148 Вызывает HoveredSample.Reset()
149 Вызывает SelectedSample.Reset()
150 Записывает в TooltipOpacity значение 0.0f
151 Записывает в TooltipSizeX значение 70.0f
155 Записывает в CursorType значение ECursorType::Default
157 Записывает в NumUpdatedFrames значение 0
158 Вызывает UpdateDurationHistory.Reset()
159 Вызывает DrawDurationHistory.Reset()
160 Вызывает OnPaintDurationHistory.Reset()
161 Записывает в LastOnPaintTime значение FPlatformTime::Cycles64()
163 Вызывает AllSeries.Empty()
```

<a id="sym-979648"></a>

## UE::Insights::TimingProfiler::SFrameTrack::Construct

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SFrameTrack.cpp, строка 168 · function

```
void UE::Insights::TimingProfiler::SFrameTrack::Construct(const FArguments & InArgs)
```

AST · строки 168–202

```
170 Операция — ChildSlot [ SNew(SOverlay) .Visibility(EVisibility::SelfHitTestInvisible) + SOverlay::Slot() .VAlign(VAlign_Top) .Padding(FMargin(0, 0, 0, 0)) [ SAssignNew(HorizontalScrollBar, SScrollBar) .Orientation(Orient_Horizontal) .AlwaysShowScrollbar(false) .Visibility(EVisibility::Visible) .Thickness(FVector2D(5.0f, 5.0f)) .RenderOpacity(0.75) .OnUserScrolled(this, &SFrameTrack::HorizontalScrollBar_OnUserScrolled) ] ]
189 Вызывает UpdateHorizontalScrollBar()
191 Вызывает BindCommands()
194 Если (FTraceInsightsModule* Module = static_cast<FTraceInsightsModule*>( FModuleManager::GetModulePtr<IUnrealInsightsModule>("TraceInsights")))
197   Объявляет — FUserAnnotationsTimingViewExtender& Extender = Module->GetUserAnnotationsExtender();
198   Записывает в OnAnnotationStoreChangedHandle значение Extender.GetOnAnnotationStoreChanged().AddSP( this, &SFrameTrack::RefreshAnnotationStore)
200   Вызывает RefreshAnnotationStore()
```

<a id="sym-979649"></a>

## UE::Insights::TimingProfiler::SFrameTrack::RefreshAnnotationStore

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SFrameTrack.cpp, строка 206 · function

```
void UE::Insights::TimingProfiler::SFrameTrack::RefreshAnnotationStore()
```

AST · строки 206–217

```
208 Объявляет — FTraceInsightsModule* Module = static_cast<FTraceInsightsModule*>( FModuleManager::GetModulePtr<IUnrealInsightsModule>("TraceInsights"));
210 Если (!Module)
212   Вызывает AnnotationStoreWeak.Reset()
213   Завершает вызов без значения
216 Записывает в AnnotationStoreWeak значение Module->GetUserAnnotationsExtender().GetAnnotationStoreForCurrentSession()
```

<a id="sym-979650"></a>

## UE::Insights::TimingProfiler::SFrameTrack::RegisterTimingViewCallbacks

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SFrameTrack.cpp, строка 221 · function

```
void UE::Insights::TimingProfiler::SFrameTrack::RegisterTimingViewCallbacks()
```

AST · строки 221–252

```
223 Объявляет — TSharedPtr<STimingView> TimingView = TimingViewWeak.Pin();
224 Если (TimingView.IsValid())
226   Объявляет — auto OnTrackAddedRemovedLambda = [this](const TSharedPtr<const FBaseTimingTrack> Track) { if (Track->Is<FThreadTimingTrack>()) { // If there are more series than the default frame series. if (AllSeries.Num() > ETraceFrameType::TraceFrameType_Count) { bIsStateDirty = true; } } };
239   Записывает в OnTrackAddedHandle значение TimingView->OnTrackAdded().AddLambda(OnTrackAddedRemovedLambda)
240   Записывает в OnTrackRemovedHandle значение TimingView->OnTrackRemoved().AddLambda(OnTrackAddedRemovedLambda)
242   Записывает в OnTrackVisibilityChangedHandle значение TimingView->OnTrackVisibilityChanged().AddLambda( [this]() { // If there are more series than the default frame series. if (AllSeries.Num() > ETraceFrameType::TraceFrameType_Count) { bIsStateDirty = true; } })
```

<a id="sym-979651"></a>

## UE::Insights::TimingProfiler::SFrameTrack::RegisterTimingViewCallbacks::__anon3f4c9aa70102

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SFrameTrack.cpp, строка 228 · function

```
UE::Insights::TimingProfiler::SFrameTrack::RegisterTimingViewCallbacks::__anon3f4c9aa70102(const TSharedPtr<const FBaseTimingTrack> Track)
```

Лямбда AST · строки 228–237

```
227 Захват лямбды — [this]
229 Если (Track->Is<FThreadTimingTrack>())
232   Если (AllSeries.Num() > ETraceFrameType::TraceFrameType_Count)
234     Записывает в bIsStateDirty значение true
```

<a id="sym-979652"></a>

## UE::Insights::TimingProfiler::SFrameTrack::RegisterTimingViewCallbacks::__anon3f4c9aa70202

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SFrameTrack.cpp, строка 244 · function

```
UE::Insights::TimingProfiler::SFrameTrack::RegisterTimingViewCallbacks::__anon3f4c9aa70202()
```

Лямбда AST · строки 244–250

```
243 Захват лямбды — [this]
246 Если (AllSeries.Num() > ETraceFrameType::TraceFrameType_Count)
248   Записывает в bIsStateDirty значение true
```

<a id="sym-979653"></a>

## UE::Insights::TimingProfiler::SFrameTrack::UnregisterTimingViewCallbacks

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SFrameTrack.cpp, строка 256 · function

```
void UE::Insights::TimingProfiler::SFrameTrack::UnregisterTimingViewCallbacks()
```

AST · строки 256–269

```
258 Объявляет — TSharedPtr<STimingView> TimingView = TimingViewWeak.Pin();
259 Если (TimingView.IsValid())
261   Вызывает TimingView->OnTrackAdded().Remove(OnTrackAddedHandle)
262   Вызывает TimingView->OnTrackRemoved().Remove(OnTrackRemovedHandle)
263   Вызывает TimingView->OnTrackVisibilityChanged().Remove(OnTrackVisibilityChangedHandle)
266 Вызывает OnTrackAddedHandle.Reset()
267 Вызывает OnTrackRemovedHandle.Reset()
268 Вызывает OnTrackVisibilityChangedHandle.Reset()
```

<a id="sym-979654"></a>

## UE::Insights::TimingProfiler::SFrameTrack::Tick

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SFrameTrack.cpp, строка 273 · function

```
void UE::Insights::TimingProfiler::SFrameTrack::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 273–360

```
275 Объявляет — TSharedPtr<STimingView> OldTimingView = TimingViewWeak.Pin();
276 Объявляет — TSharedPtr<STimingView> NewTimingView = GetTimingView();
277 Если (OldTimingView.Get() != NewTimingView.Get())
279   Вызывает UnregisterTimingViewCallbacks()
280   Записывает в TimingViewWeak значение NewTimingView
281   Вызывает RegisterTimingViewCallbacks()
282   Записывает в bIsStateDirty значение true
285 Если (ThisGeometry != AllottedGeometry || bIsViewportDirty)
287   Записывает в bIsViewportDirty значение false
288   Объявляет — const float ViewWidth = static_cast<float>(AllottedGeometry.GetLocalSize().X);
289   Объявляет — const float ViewHeight = static_cast<float>(AllottedGeometry.GetLocalSize().Y);
290   Вызывает Viewport.SetSize(ViewWidth, ViewHeight)
291   Записывает в bIsStateDirty значение true
294 Записывает в ThisGeometry значение AllottedGeometry
296 Объявляет — FAxisViewportInt32& ViewportX = Viewport.GetHorizontalAxisViewport();
298 Если (!bIsScrolling)
301   Если (ViewportX.UpdatePosWithinLimits())
303     Записывает в bIsStateDirty значение true
308 Если (AutoZoomViewportPos != ViewportX.GetPos() || AutoZoomViewportScale != ViewportX.GetScale())
311   Записывает в bIsAutoZoomEnabled значение false
315 Объявляет — bool bAutoZoom = bIsAutoZoomEnabled && AutoZoomViewportSize != ViewportX.GetSize();
317 Объявляет — const uint64 Time = FPlatformTime::Cycles64();
318 Если (Time > AnalysisSyncNextTimestamp)
320   Объявляет — const uint64 WaitTime = static_cast<uint64>(0.1 / FPlatformTime::GetSecondsPerCycle64());
321   Записывает в AnalysisSyncNextTimestamp значение Time + WaitTime
323   Объявляет — TSharedPtr<const TraceServices::IAnalysisSession> Session = FInsightsManager::Get()->GetSession();
324   Если (Session.IsValid())
326     Объявляет — TraceServices::FAnalysisSessionReadScope SessionReadScope(*Session.Get());
328     Объявляет — const TraceServices::IFrameProvider& FramesProvider = TraceServices::ReadFrameProvider(*Session.Get());
330     Цикл — for (int32 FrameType = 0; FrameType < TraceFrameType_Count; ++FrameType)
332       Объявляет — TSharedPtr<FFrameTrackSeries> SeriesPtr = FindOrAddSeries(static_cast<ETraceFrameType>(FrameType));
334       Объявляет — int32 NumFrames = static_cast<int32>(FramesProvider.GetFrameCount(static_cast<ETraceFrameType>(FrameType)));
335       Если (NumFrames > ViewportX.GetMaxValue())
337         Вызывает ViewportX.SetMinMaxInterval(0, NumFrames)
338         Вызывает UpdateHorizontalScrollBar()
339         Записывает в bIsStateDirty значение true
341         Если (bIsAutoZoomEnabled)
343           Записывает в bAutoZoom значение true
350 Если (bAutoZoom)
352   Вызывает AutoZoom()
355 Если (bIsStateDirty)
357   Записывает в bIsStateDirty значение false
358   Вызывает UpdateState()
```

<a id="sym-979655"></a>

## UE::Insights::TimingProfiler::SFrameTrack::FindOrAddSeries

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SFrameTrack.cpp, строка 364 · function

```
TSharedRef<FFrameTrackSeries> UE::Insights::TimingProfiler::SFrameTrack::FindOrAddSeries(ETraceFrameType FrameType)
```

AST · строки 364–386

```
366 Объявляет — TSharedPtr<FFrameTrackSeries>* ExistingSeries = AllSeries.FindByPredicate( [FrameType] (TSharedPtr<FFrameTrackSeries> Series) { return !Series->Is<FTimerFrameStatsTrackSeries>() && Series->GetFrameType() == FrameType; });
374 Если (ExistingSeries != nullptr)
376   Возвращает ExistingSeries->ToSharedRef()
379 Вызывает LLM_SCOPE_BYTAG(Insights)
381 Объявляет — TSharedRef<FFrameTrackSeries> SeriesRef = MakeShared<FFrameTrackSeries>(FrameType);
382 Вызывает SeriesRef->SetColor(FFrameTrackDrawHelper::GetColorByFrameType(FrameType))
383 Вызывает SeriesRef->SetName(FFrameTrackDrawHelper::FrameTypeToText(FrameType))
384 Вызывает AllSeries.Add(SeriesRef)
385 Возвращает SeriesRef
```

<a id="sym-979656"></a>

## UE::Insights::TimingProfiler::SFrameTrack::FindOrAddSeries::__anon3f4c9aa70302

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SFrameTrack.cpp, строка 369 · function

```
UE::Insights::TimingProfiler::SFrameTrack::FindOrAddSeries::__anon3f4c9aa70302(TSharedPtr<FFrameTrackSeries> Series)
```

Лямбда AST · строки 369–372

```
367 Захват лямбды — [FrameType]
370 Возвращает !Series->Is<FTimerFrameStatsTrackSeries>() && Series->GetFrameType() == FrameType
```

<a id="sym-979657"></a>

## UE::Insights::TimingProfiler::SFrameTrack::FindSeries

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SFrameTrack.cpp, строка 390 · function

```
TSharedPtr<FFrameTrackSeries> UE::Insights::TimingProfiler::SFrameTrack::FindSeries(ETraceFrameType FrameType) const
```

AST · строки 390–406

```
392 Объявляет — const TSharedPtr<FFrameTrackSeries>* ExistingSeries = AllSeries.FindByPredicate( [FrameType] (TSharedPtr<FFrameTrackSeries> Series) { return !Series->Is<FTimerFrameStatsTrackSeries>() && Series->GetFrameType() == FrameType; });
400 Если (ExistingSeries != nullptr)
402   Возвращает *ExistingSeries
405 Возвращает nullptr
```

<a id="sym-979658"></a>

## UE::Insights::TimingProfiler::SFrameTrack::FindSeries::__anon3f4c9aa70402

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SFrameTrack.cpp, строка 395 · function

```
UE::Insights::TimingProfiler::SFrameTrack::FindSeries::__anon3f4c9aa70402(TSharedPtr<FFrameTrackSeries> Series)
```

Лямбда AST · строки 395–398

```
393 Захват лямбды — [FrameType]
396 Возвращает !Series->Is<FTimerFrameStatsTrackSeries>() && Series->GetFrameType() == FrameType
```

<a id="sym-979659"></a>

## UE::Insights::TimingProfiler::SFrameTrack::FindFrameStatsSeries

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SFrameTrack.cpp, строка 410 · function

```
TSharedPtr<FFrameTrackSeries> UE::Insights::TimingProfiler::SFrameTrack::FindFrameStatsSeries(ETraceFrameType FrameType,uint32 TimerId) const
```

AST · строки 410–427

```
412 Объявляет — const TSharedPtr<FFrameTrackSeries>* ExistingSeries = AllSeries.FindByPredicate( [FrameType, TimerId] (TSharedPtr<FFrameTrackSeries> Series) { return Series->Is<FTimerFrameStatsTrackSeries>() && Series->As<FTimerFrameStatsTrackSeries>().GetFrameType() == FrameType && Series->As<FTimerFrameStatsTrackSeries>().GetTimerId() == TimerId; });
421 Если (ExistingSeries)
423   Возвращает *ExistingSeries
426 Возвращает nullptr
```

<a id="sym-979660"></a>

## UE::Insights::TimingProfiler::SFrameTrack::FindFrameStatsSeries::__anon3f4c9aa70502

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SFrameTrack.cpp, строка 415 · function

```
UE::Insights::TimingProfiler::SFrameTrack::FindFrameStatsSeries::__anon3f4c9aa70502(TSharedPtr<FFrameTrackSeries> Series)
```

Лямбда AST · строки 415–419

```
413 Захват лямбды — [FrameType, TimerId]
416 Возвращает Series->Is<FTimerFrameStatsTrackSeries>() && Series->As<FTimerFrameStatsTrackSeries>().GetFrameType() == FrameType && Series->As<FTimerFrameStatsTrackSeries>().GetTimerId() == TimerId
```

<a id="sym-979661"></a>

## UE::Insights::TimingProfiler::SFrameTrack::UpdateState

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SFrameTrack.cpp, строка 431 · function

```
void UE::Insights::TimingProfiler::SFrameTrack::UpdateState()
```

AST · строки 431–558

```
433 Вызывает LLM_SCOPE_BYTAG(Insights)
435 Объявляет — FStopwatch Stopwatch;
436 Вызывает Stopwatch.Start()
439 Перебор — for (TSharedPtr<FFrameTrackSeries> Series : AllSeries)
441   Вызывает Series->SetNumAggregatedFrames(0)
443 Записывает в NumUpdatedFrames значение 0
445 Объявляет — TSharedPtr<const TraceServices::IAnalysisSession> Session = FInsightsManager::Get()->GetSession();
446 Если (Session.IsValid())
448   Объявляет — TraceServices::FAnalysisSessionReadScope SessionReadScope(*Session.Get());
450   Объявляет — const TraceServices::IFrameProvider& FramesProvider = TraceServices::ReadFrameProvider(*Session.Get());
452   Объявляет — const FAxisViewportInt32& ViewportX = Viewport.GetHorizontalAxisViewport();
454   Объявляет — const uint64 StartIndex = static_cast<uint64>(FMath::Max(0, ViewportX.GetValueAtOffset(0.0f)));
455   Объявляет — const uint64 EndIndex = static_cast<uint64>(ViewportX.GetValueAtOffset(ViewportX.GetSize()));
458   Цикл — for (int32 FrameType = 0; FrameType < TraceFrameType_Count; ++FrameType)
460     Объявляет — TSharedPtr<FFrameTrackSeries> SeriesPtr = FindOrAddSeries(static_cast<ETraceFrameType>(FrameType));
462     Объявляет — FFrameTrackSeriesBuilder Builder(*SeriesPtr, Viewport);
464     Вызывает FramesProvider.EnumerateFrames(static_cast<ETraceFrameType>(FrameType), StartIndex, EndIndex, [&Builder] (const TraceServices::FFrame& Frame) { Builder.AddFrame(Frame); })
471     Обновляет NumUpdatedFrames операцией += с Builder.GetNumAddedFrames()
475   Цикл — for (int32 Index = 0; Index < AllSeries.Num(); ++Index)
477     Объявляет — TSharedPtr<FFrameTrackSeries> Series = AllSeries[Index];
478     Если (!Series->Is<FTimerFrameStatsTrackSeries>())
480       Переходит к следующей итерации — continue;
482     Объявляет — const FTimerFrameStatsTrackSeries& TimerSeries = Series->As<FTimerFrameStatsTrackSeries>();
483     Объявляет — const uint32 TimerId = TimerSeries.GetTimerId();
485     Объявляет — FFrameTrackSeriesBuilder Builder(*Series, Viewport);
487     Объявляет — TArray<FFrameStatsCachedEvent> Frames;
488     Вызывает FramesProvider.EnumerateFrames(static_cast<ETraceFrameType>(Series->GetFrameType()), StartIndex, EndIndex, [&Frames] (const TraceServices::FFrame& Frame) { FFrameStatsCachedEvent Event; Event.FrameStartTime = Frame.StartTime; Event.FrameEndTime = Frame.EndTime; Event.Duration.store(0.0f); Frames.Add(Event); })
499     Если (Frames.Num() > 0)
501       Объявляет — TSharedPtr<STimingView> TimingView = GetTimingView();
502       Если (TimingView.IsValid())
505         Объявляет — TSet<uint32> VisibleTimelines;
506         Объявляет — TSet<uint32> VisibleCpuSamplingThreads;
507         Объявляет — TSharedPtr<FThreadTimingSharedState> ThreadSharedState = TimingView->GetThreadTimingSharedState();
508         Если (ThreadSharedState.IsValid())
510           Вызывает ThreadSharedState->GetVisibleTimelineIndexes(VisibleTimelines)
511           Вызывает ThreadSharedState->GetVisibleCpuSamplingThreads(VisibleCpuSamplingThreads)
515         Если (VisibleTimelines.Num() > 0)
517           Вызывает FFrameStatsHelper::ComputeFrameStatsForTimer(Frames, TimerId, VisibleTimelines)
521         Если (VisibleCpuSamplingThreads.Num() > 0)
523           Объявляет — const TraceServices::IStackSamplesProvider* StackSamplesProvider = TraceServices::ReadStackSamplesProvider(*Session.Get());
524           Если (StackSamplesProvider)
526             Перебор — for (uint32 ThreadId : VisibleCpuSamplingThreads)
528               Объявляет — TraceServices::FProviderReadScopeLock _(*StackSamplesProvider);
529               Объявляет — const TraceServices::ITimingProfilerProvider::Timeline& Timeline = *StackSamplesProvider->GetTimeline(ThreadId);
530               Вызывает FFrameStatsHelper::ComputeFrameStatsForTimer(Frames, TimerId, Timeline)
535       Иначе
538         Вызывает FFrameStatsHelper::ComputeFrameStatsForTimer(Frames, TimerId)
541       Объявляет — uint64 CurrentIndex = StartIndex;
542       Перебор — for (FFrameStatsCachedEvent& Event : Frames)
544         Объявляет — TraceServices::FFrame NewFrame;
545         Записывает в NewFrame.StartTime значение Event.FrameStartTime
546         Записывает в NewFrame.EndTime значение Event.FrameStartTime + Event.Duration.load()
547         Записывает в NewFrame.Index значение CurrentIndex++
548         Вызывает Builder.AddFrame(NewFrame)
552     Обновляет NumUpdatedFrames операцией += с Builder.GetNumAddedFrames()
556 Вызывает Stopwatch.Stop()
557 Вызывает UpdateDurationHistory.AddValue(Stopwatch.AccumulatedTime)
```

<a id="sym-979662"></a>

## UE::Insights::TimingProfiler::SFrameTrack::UpdateState::__anon3f4c9aa70602

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SFrameTrack.cpp, строка 467 · function

```
UE::Insights::TimingProfiler::SFrameTrack::UpdateState::__anon3f4c9aa70602(const TraceServices::FFrame& Frame)
```

Лямбда AST · строки 467–469

```
465 Захват лямбды — [&Builder]
468 Вызывает Builder.AddFrame(Frame)
```

<a id="sym-979663"></a>

## UE::Insights::TimingProfiler::SFrameTrack::UpdateState::__anon3f4c9aa70702

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SFrameTrack.cpp, строка 491 · function

```
UE::Insights::TimingProfiler::SFrameTrack::UpdateState::__anon3f4c9aa70702(const TraceServices::FFrame& Frame)
```

Лямбда AST · строки 491–497

```
489 Захват лямбды — [&Frames]
492 Объявляет — FFrameStatsCachedEvent Event;
493 Записывает в Event.FrameStartTime значение Frame.StartTime
494 Записывает в Event.FrameEndTime значение Frame.EndTime
495 Вызывает Event.Duration.store(0.0f)
496 Вызывает Frames.Add(Event)
```

<a id="sym-979664"></a>

## UE::Insights::TimingProfiler::SFrameTrack::GetSampleAtMousePosition

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SFrameTrack.cpp, строка 562 · function

```
FFrameTrackSampleRef UE::Insights::TimingProfiler::SFrameTrack::GetSampleAtMousePosition(double X,double Y)
```

AST · строки 562–622

```
564 Если (!bIsStateDirty)
566   Объявляет — float SampleW = Viewport.GetSampleWidth();
567   Объявляет — int32 SampleIndex = FMath::FloorToInt(static_cast<float>(X) / SampleW);
568   Если (SampleIndex >= 0)
570     Объявляет — const float MY = static_cast<float>(Y);
573     Цикл — for (int32 SeriesIndex = AllSeries.Num() - 1; SeriesIndex >= 0; --SeriesIndex)
575       Объявляет — TSharedPtr<FFrameTrackSeries> SeriesPtr = AllSeries[SeriesIndex];
577       Если (!SeriesPtr->IsVisible())
579         Переходит к следующей итерации — continue;
582       Если (SeriesPtr.IsValid())
584         Если (SeriesPtr->GetNumAggregatedFrames() > 0 && SampleIndex < SeriesPtr->GetNumSamples())
587           Объявляет — const FFrameTrackSample& Sample = SeriesPtr->GetSample(SampleIndex);
588           Если (Sample.NumFrames > 0)
590             Объявляет — const FAxisViewportDouble& ViewportY = Viewport.GetVerticalAxisViewport();
592             Объявляет — const float ViewHeight = FMath::RoundToFloat(Viewport.GetHeight());
593             Объявляет — const float BaselineY = FMath::RoundToFloat(ViewportY.GetOffsetForValue(0.0));
595             Объявляет — float ValueY;
596             Если (Sample.LargestFrameDuration == std::numeric_limits<double>::infinity())
598               Записывает в ValueY значение ViewHeight
600             Иначе
602               Записывает в ValueY значение FMath::RoundToFloat(ViewportY.GetOffsetForValue(Sample.LargestFrameDuration))
605             Объявляет — constexpr float ToleranceY = 3.0f;
607             Объявляет — const float BottomY = FMath::Min(ViewHeight, ViewHeight - BaselineY + ToleranceY);
608             Объявляет — const float TopY = FMath::Max(0.0f, ViewHeight - ValueY - ToleranceY);
610             Если (MY >= TopY && MY < BottomY)
612               Вызывает LLM_SCOPE_BYTAG(Insights)
613               Возвращает FFrameTrackSampleRef(SeriesPtr, MakeShared<FFrameTrackSample>(Sample))
621 Возвращает FFrameTrackSampleRef(nullptr, nullptr)
```

<a id="sym-979665"></a>

## UE::Insights::TimingProfiler::SFrameTrack::SelectFrameAtMousePosition

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SFrameTrack.cpp, строка 626 · function

```
void UE::Insights::TimingProfiler::SFrameTrack::SelectFrameAtMousePosition(double X,double Y,bool JoinCurrentSelection)
```

AST · строки 626–671

```
628 Объявляет — FFrameTrackSampleRef SampleRef = GetSampleAtMousePosition(X, Y);
629 Если (!SampleRef.IsValid())
631   Записывает в SampleRef значение GetSampleAtMousePosition(X - 1.0, Y)
633 Если (!SampleRef.IsValid())
635   Записывает в SampleRef значение GetSampleAtMousePosition(X + 1.0, Y)
638 Если (SampleRef.IsValid())
640   Объявляет — TSharedPtr<STimingView> TimingView = GetTimingView();
641   Если (TimingView.IsValid())
643     Объявляет — double StartTime = SampleRef.Sample->LargestFrameStartTime;
644     Объявляет — double Duration = SampleRef.Sample->LargestFrameDuration;
646     Если (JoinCurrentSelection)
648       Объявляет — double EndTime = StartTime + Duration;
649       Записывает в StartTime значение FMath::Min(StartTime, TimingView->GetSelectionStartTime())
650       Записывает в EndTime значение FMath::Max(EndTime, TimingView->GetSelectionEndTime())
651       Записывает в Duration значение EndTime - StartTime
654     Вызывает TimingView->SetAutoScroll(false)
656     Если (bZoomTimingViewOnFrameSelection)
658       Объявляет — const double EndTime = FMath::Min(StartTime + Duration, TimingView->GetViewport().GetMaxValidTime());
659       Объявляет — const double AdjustedDuration = EndTime - StartTime;
660       Вызывает TimingView->ZoomOnTimeInterval(StartTime - AdjustedDuration * 0.1, AdjustedDuration * 1.2)
662     Иначе
664       Вызывает TimingView->CenterOnTimeInterval(StartTime, Duration)
667     Вызывает TimingView->SelectTimeInterval(StartTime, Duration)
668     Вызывает FSlateApplication::Get().SetKeyboardFocus(TimingView)
```

<a id="sym-979666"></a>

## UE::Insights::TimingProfiler::SFrameTrack::OnPaint

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SFrameTrack.cpp, строка 675 · function

```
int32 UE::Insights::TimingProfiler::SFrameTrack::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

AST с фрагментами · строки 675–973

```
677 Объявляет — const bool bEnabled = ShouldBeEnabled(bParentEnabled);
678 Объявляет — const ESlateDrawEffect DrawEffects = bEnabled ? ESlateDrawEffect::None : ESlateDrawEffect::DisabledEffect;
679 Объявляет — FDrawContext DrawContext(AllottedGeometry, MyCullingRect, InWidgetStyle, DrawEffects, OutDrawElements, LayerId);
681 Объявляет — const TSharedRef<FSlateFontMeasure> FontMeasureService = FSlateApplication::Get().GetRenderer()->GetFontMeasureService();
682 Объявляет — FSlateFontInfo SummaryFont = FAppStyle::Get().GetFontStyle("SmallFont");
684 Объявляет — const FSlateBrush* WhiteBrush = FAppStyle::Get().GetBrush("WhiteBrush");
686 Объявляет — const float ViewWidth = static_cast<float>(AllottedGeometry.Size.X);
687 Объявляет — const float ViewHeight = static_cast<float>(AllottedGeometry.Size.Y);
689 Объявляет — int32 NumDrawSamples = 0;
693 Объявляет — FStopwatch Stopwatch;
694 Вызывает Stopwatch.Start()
696 Объявляет — FFrameTrackDrawHelper Helper(DrawContext, Viewport);
698 Вызывает Helper.SetThresholds(UpperThresholdTime, LowerThresholdTime)
700 Вызывает Helper.DrawBackground()
703 Вызывает DrawHorizontalAxisGrid(DrawContext, WhiteBrush, SummaryFont, true)
706 Перебор — for (TSharedPtr<FFrameTrackSeries> Series : AllSeries)
708   Если (!Series->IsVisible())
710     Переходит к следующей итерации — continue;
713   Если (Series.IsValid())
715     Вызывает Helper.DrawCached(*Series)
719 Записывает в NumDrawSamples значение Helper.GetNumDrawSamples()
721 Объявляет — TSharedPtr<FFrameTrackSeries> GameFrameSeries = FindSeries(TraceFrameType_Game);
722 Если (GameFrameSeries.IsValid())
724   Объявляет — TSharedPtr<STimingView> TimingView = GetTimingView();
725   Если (TimingView.IsValid())
728     Объявляет — const double StartTime = TimingView->GetViewport().GetStartTime();
729     Объявляет — const double EndTime = TimingView->GetViewport().GetEndTime();
730     Вызывает Helper.DrawHighlightedInterval(*GameFrameSeries, StartTime, EndTime)
736 Объявляет — TSharedPtr<FUserAnnotationStore> AnnotationStore = AnnotationStoreWeak.Pin();
737 Если (AnnotationStore.IsValid() && AnnotationStore->AreAnnotationsVisible())
739   Объявляет — const FAxisViewportInt32& ViewportX = Viewport.GetHorizontalAxisViewport();
740   Объявляет — constexpr float HeadW = 6.0f;
741   Объявляет — constexpr float HeadH = 10.0f;
742   Объявляет — constexpr float StemW = 1.0f;
744   Перебор — for (const FUserAnnotation& Annotation : AnnotationStore->GetAllAnnotations())
746     Если (!Annotation.bVisible || Annotation.GameFrameNumber == 0)
748       Переходит к следующей итерации — continue;
751     Объявляет — const float X = ViewportX.GetOffsetForValue(static_cast<int32>(Annotation.GameFrameNumber));
752     Если (X >= -HeadW && X <= ViewWidth + HeadW)
754       Объявляет — const FLinearColor HeadColor(Annotation.Color.R, Annotation.Color.G, Annotation.Color.B, 0.9f);
755       Объявляет — const FLinearColor StemColor(Annotation.Color.R, Annotation.Color.G, Annotation.Color.B, 0.5f);
757       Вызывает DrawContext.DrawBox(X - HeadW * 0.5f, 0.0f, HeadW, HeadH, WhiteBrush, HeadColor)
759       Вызывает DrawContext.DrawBox(X - StemW * 0.5f, HeadH, StemW, ViewHeight - HeadH, WhiteBrush, StemColor)
762   Операция — DrawContext.LayerId++
767 Вызывает DrawHorizontalAxisGrid(DrawContext, WhiteBrush, SummaryFont, false)
769 Если (bShowLowerThresholdLine)
771   Объявляет — const FLinearColor LineColor(0.1f, 0.7f, 0.1f, 1.0f);
772   Объявляет — const FAxisViewportDouble& ViewportY = Viewport.GetVerticalAxisViewport();
773   Объявляет — const float RoundedViewHeight = FMath::RoundToFloat(ViewportY.GetSize());
774   Объявляет — const float LineY = RoundedViewHeight - FMath::RoundToFloat(ViewportY.GetOffsetForValue(LowerThresholdTime));
775   Вызывает DrawContext.DrawBox(0.0, LineY, ViewWidth, 1.0, WhiteBrush, LineColor)
776   Операция — DrawContext.LayerId++
778 Если (bShowUpperThresholdLine)
780   Объявляет — const FLinearColor LineColor(1.0f, 0.1f, 0.1f, 1.0f);
781   Объявляет — const FAxisViewportDouble& ViewportY = Viewport.GetVerticalAxisViewport();
782   Объявляет — const float RoundedViewHeight = FMath::RoundToFloat(ViewportY.GetSize());
783   Объявляет — const float LineY = RoundedViewHeight - FMath::RoundToFloat(ViewportY.GetOffsetForValue(UpperThresholdTime));
784   Вызывает DrawContext.DrawBox(0.0, LineY, ViewWidth, 1.0, WhiteBrush, LineColor)
785   Операция — DrawContext.LayerId++
789 Вызывает DrawVerticalAxisGrid(DrawContext, WhiteBrush, SummaryFont)
792 Если (HoveredSample.IsValid())
794   Вызывает Helper.DrawHoveredSample(*HoveredSample.Sample)
798 Если (HoveredSample.IsValid())
800   Объявляет — constexpr float TooltipDesiredOpacity = 1.0f;
801   Если (TooltipOpacity < TooltipDesiredOpacity)
804     Записывает в TooltipOpacity значение TooltipOpacity * 0.9f + TooltipDesiredOpacity * 0.1f
806   Иначе
809     Записывает в TooltipOpacity значение TooltipOpacity * 0.75f + TooltipDesiredOpacity * 0.25f
813   Объявляет — TStringBuilder<512> StringBuilder;
815   Вызывает StringBuilder.Append(HoveredSample.Series->GetName().ToString())
816   Вызывает StringBuilder.Append(TEXT(" "))
817   Вызывает StringBuilder.Append(FText::AsNumber(HoveredSample.Sample->LargestFrameIndex).ToString())
818   Объявляет — const FString Text1(StringBuilder);
821   Вызывает StringBuilder.Reset()
822   Вызывает StringBuilder.Append(FormatTimeAuto(HoveredSample.Sample->LargestFrameStartTime, HoveredSample.Sample->LargestFrameStartTime > 60.0 ? 3 : 2))
823   Вызывает StringBuilder.Append(TEXT(" + "))
824   Вызывает StringBuilder.Append(FormatTimeAuto(HoveredSample.Sample->LargestFrameDuration, 2))
825   Вызывает StringBuilder.Appendf(TEXT(" (%.1f fps)"), 1.0 / HoveredSample.Sample->LargestFrameDuration)
826   Объявляет — const FString Text2(StringBuilder);
828   Объявляет — const float FontScale = DrawContext.Geometry.Scale;
829   Объявляет — const FVector2f TextSize1(FontMeasureService->Measure(Text1, SummaryFont, FontScale) / FontScale);
830   Объявляет — const FVector2f TextSize2(FontMeasureService->Measure(Text2, SummaryFont, FontScale) / FontScale);
832   Объявляет — const FAxisViewportInt32& ViewportX = Viewport.GetHorizontalAxisViewport();
834   Объявляет — const float FrameX = ViewportX.GetOffsetForValue(HoveredSample.Sample->LargestFrameIndex);
835   Объявляет — const float CX0 = FMath::RoundToFloat(FrameX + Viewport.GetSampleWidth() / 2.0f);
837   Объявляет — constexpr float DX = 3.0f;
838   Объявляет — const float DX1 = FMath::RoundToFloat(TextSize1.X / 2.0f);
839   Объявляет — const float DX2 = FMath::RoundToFloat(TextSize2.X / 2.0f);
840   Объявляет — const float TooltipDesiredSizeX = FMath::Max(DX1, DX2) + DX;
842   Если (TooltipSizeX != TooltipDesiredSizeX)
844     Записывает в TooltipSizeX значение TooltipSizeX * 0.75f + TooltipDesiredSizeX * 0.25f
846     Если (FMath::IsNearlyEqual(TooltipSizeX, TooltipDesiredSizeX))
848       Записывает в TooltipSizeX значение TooltipDesiredSizeX
852   Объявляет — float CX = CX0;
853   Если (CX > ViewportX.GetSize() - TooltipSizeX)
855     Записывает в CX значение FMath::RoundToFloat(ViewportX.GetSize() - TooltipSizeX)
857   Если (CX - TooltipSizeX < 0)
859     Записывает в CX значение TooltipSizeX
862   Объявляет — constexpr float BoxY = 11.0f;
863   Объявляет — constexpr float BoxH = 26.0f;
864   Объявляет — constexpr float LineDY = 12.0f;
866   Объявляет — const FLinearColor BackgroundColor(0.9f, 0.9f, 0.9f, TooltipOpacity);
867   Вызывает DrawContext.DrawBox(CX - TooltipSizeX, BoxY, 2 * TooltipSizeX, BoxH, WhiteBrush, BackgroundColor)
868   Объявляет — const int32 ArrowSize = 4;
869   Цикл — for (int32 ArrowY = 0; ArrowY < ArrowSize; ++ArrowY)
871     Объявляет — const int32 LineWidth = ArrowSize - ArrowY;
872     Вызывает DrawContext.DrawBox(CX0 - float(LineWidth), BoxY + BoxH + float(ArrowY), float(2 * LineWidth - 1), 1.0f, WhiteBrush, BackgroundColor)
874   Операция — DrawContext.LayerId++
876   Объявляет — const FLinearColor TextColor1 = HoveredSample.Series->GetFrameType() == TraceFrameType_Rendering ? FLinearColor(0.5f, 0.1f, 0.1f, TooltipOpacity) : HoveredSample.Series->GetFrameType() == TraceFrameType_Game ? FLinearColor(0.1f, 0.1f, 0.5f, TooltipOpacity) : FLinearColor(0.1f, 0.1f, 0.1f, TooltipOpacity);
882   Объявляет — const FLinearColor TextColor2(0.05f, 0.05f, 0.05f, TooltipOpacity);
883   Вызывает DrawContext.DrawText(CX - DX1, BoxY + 1.0f, Text1, SummaryFont, TextColor1)
884   Вызывает DrawContext.DrawText(CX - DX2, BoxY + LineDY + 1.0f, Text2, SummaryFont, TextColor2)
885   Операция — DrawContext.LayerId++
887 Иначе
889   Записывает в TooltipOpacity значение 0.0f
892 Вызывает Stopwatch.Stop()
893 Вызывает DrawDurationHistory.AddValue(Stopwatch.AccumulatedTime)
897 Объявляет — const bool bShouldDisplayDebugInfo = FInsightsManager::Get()->IsDebugInfoEnabled();
898 Если (bShouldDisplayDebugInfo)
900   Объявляет — const float FontScale = DrawContext.Geometry.Scale;
901   Объявляет — const float MaxFontCharHeight = static_cast<float>(FontMeasureService->Measure(TEXT("!"), SummaryFont, FontScale).Y / FontScale);
902   Объявляет — const float DbgDY = MaxFontCharHeight;
904   Объявляет — const float DbgW = 280.0f;
905   Объявляет — const float DbgH = DbgDY * 4 + 3.0f;
906   Объявляет — const float DbgX = ViewWidth - DbgW - 20.0f;
907   Объявляет — float DbgY = 7.0f;
909   Объявляет — const FLinearColor DbgBackgroundColor(1.0f, 1.0f, 1.0f, 0.9f);
910   Объявляет — const FLinearColor DbgTextColor(0.0f, 0.0f, 0.0f, 0.9f);
912   Операция — DrawContext.LayerId++
913   Вызывает DrawContext.DrawBox(DbgX - 2.0f, DbgY - 2.0f, DbgW, DbgH, WhiteBrush, DbgBackgroundColor)
914   Операция — DrawContext.LayerId++
917   Объявляет — const uint64 CurrentTime = FPlatformTime::Cycles64();
918   Объявляет — const uint64 OnPaintDuration = CurrentTime - LastOnPaintTime;
919   Записывает в LastOnPaintTime значение CurrentTime
920   Вызывает OnPaintDurationHistory.AddValue(OnPaintDuration)
921   Объявляет — const uint64 AvgOnPaintDuration = OnPaintDurationHistory.ComputeAverage();
922   Объявляет — const uint64 AvgOnPaintDurationMs = FStopwatch::Cycles64ToMilliseconds(AvgOnPaintDuration);
923   Объявляет — const double AvgOnPaintFps = AvgOnPaintDurationMs != 0 ? 1.0 / FStopwatch::Cycles64ToSeconds(AvgOnPaintDuration) : 0.0;
925   Объявляет — const uint64 AvgUpdateDurationMs = FStopwatch::Cycles64ToMilliseconds(UpdateDurationHistory.ComputeAverage());
926   Объявляет — const uint64 AvgDrawDurationMs = FStopwatch::Cycles64ToMilliseconds(DrawDurationHistory.ComputeAverage());
929   Вызывает DrawContext.DrawText ( DbgX, DbgY, FString::Printf(TEXT("U: %" UINT64_FMT " ms, D: %" UINT64_FMT " ms + %" UINT64_FMT " ms = %" UINT64_FMT " ms (%" INT64_FMT " fps)"), AvgUpdateDurationMs, // caching time AvgDrawDurationMs, // drawing time AvgOnPaintDurationMs - AvgDrawDurationMs, // other overhead to OnPaint calls AvgOnPaintDurationMs, // average time between two OnPaint calls FMath::RoundToInt(AvgOnPaintFps)), // framerate of OnPaint calls SummaryFont, DbgTextColor )
940   Обновляет DbgY операцией += с DbgDY
943   Вызывает DrawContext.DrawText ( DbgX, DbgY, FString::Printf(TEXT("U: %s frames, D: %s samples"), *FText::AsNumber(NumUpdatedFrames).ToString(), *FText::AsNumber(NumDrawSamples).ToString()), SummaryFont, DbgTextColor )
951   Обновляет DbgY операцией += с DbgDY
954   Вызывает DrawContext.DrawText ( DbgX, DbgY, Viewport.GetHorizontalAxisViewport().ToDebugString(TEXT("X"), TEXT("frame")), SummaryFont, DbgTextColor )
960   Обновляет DbgY операцией += с DbgDY
963   Вызывает DrawContext.DrawText ( DbgX, DbgY, Viewport.GetVerticalAxisViewport().ToDebugString(TEXT("Y")), SummaryFont, DbgTextColor )
969   Обновляет DbgY операцией += с DbgDY
972 Возвращает SCompoundWidget::OnPaint(Args, AllottedGeometry, MyCullingRect, OutDrawElements, LayerId, InWidgetStyle, bParentEnabled && IsEnabled())
```

<a id="sym-979667"></a>

## UE::Insights::TimingProfiler::SFrameTrack::DrawVerticalAxisGrid

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SFrameTrack.cpp, строка 977 · function

```
void UE::Insights::TimingProfiler::SFrameTrack::DrawVerticalAxisGrid(FDrawContext & DrawContext,const FSlateBrush * Brush,const FSlateFontInfo & Font) const
```

AST · строки 977–1113

```
979 Объявляет — const float ViewWidth = Viewport.GetWidth();
981 Объявляет — const FAxisViewportDouble& ViewportY = Viewport.GetVerticalAxisViewport();
982 Объявляет — const float RoundedViewHeight = FMath::RoundToFloat(ViewportY.GetSize());
984 Объявляет — const FLinearColor GridColor(0.0f, 0.0f, 0.0f, 0.1f);
985 Объявляет — const FLinearColor TextBgColor(0.05f, 0.05f, 0.05f, 1.0f);
987 Объявляет — const TSharedRef<FSlateFontMeasure> FontMeasureService = FSlateApplication::Get().GetRenderer()->GetFontMeasureService();
988 Объявляет — const float FontScale = DrawContext.Geometry.Scale;
991 Операция — struct FAxis { int32 Priority; // lower value means higher priority double Value; // time value }
996 Объявляет — const FAxis AvailableAxis[] = { { 0, 0.0 }, { 3, 0.001 }, // 1 ms (1000 fps) { 3, 0.002 }, // 2 ms (500 fps) { 3, 0.003 }, // 3 ms (333 fps) { 3, 0.004 }, // 4 ms (250 fps) { 2, 0.005 }, // 5 ms (200 fps) { 2, 1.0 / 150.0 }, // 6.6 ms (150 fps) { 1, 1.0 / 120.0 }, // 8.3 ms (120 fps) { 2, 1.0 / 100.0 }, // 10 ms (100 fps) { 3, 1.0 / 90.0 }, // 11.1 ms (90 fps) { 4, 1.0 / 80.0 }, // 12.5 ms (80 fps) { 4, 1.0 / 70.0 }, // 14.3 ms (70 fps) { 1, 1.0 / 60.0 }, // 16.7 ms (60 fps) { 2, 1.0 / 50.0 }, // 20 ms (50 fps) { 3, 1.0 / 40.0 }, // 25 ms (40 fps) { 1, 1.0 / 30.0 }, // 33.3 ms (30 fps) { 2, 1.0 / 20.0 }, // 50 ms (20 fps) { 3, 1.0 / 15.0 }, // 66.7 ms (15 fps) { 2, 1.0 / 10.0 }, // 100 ms (10 fps) { 3, 1.0 / 5.0 }, // 200 ms (5 fps) { 3, 1.0 }, // 1s { 3, 10.0 }, // 10s { 3, 60.0 }, // 1m { 3, 600.0 }, // 10m { 3, 3600.0 }, // 1h };
1024 Объявляет — constexpr int32 NumAvailableAxis = UE_ARRAY_COUNT(AvailableAxis);
1026 Операция — struct FVisibleAxis { double Value; float Y; float LabelY; }
1032 Объявляет — FVisibleAxis VisibleAxis[NumAvailableAxis];
1033 Объявляет — int32 NumVisibleAxis = 0;
1035 Объявляет — constexpr float TextH = 14.0f;
1036 Объявляет — constexpr float MinDY = 13.0f;
1038 Объявляет — int32 PreviousPriority = 0;
1039 Объявляет — float PreviousLabelY = -MinDY;
1040 Цикл — for (int32 Index = 0; Index < NumAvailableAxis; ++Index)
1042   Объявляет — const FAxis& Axis = AvailableAxis[Index];
1044   Объявляет — const float Y = RoundedViewHeight - FMath::RoundToFloat(ViewportY.GetOffsetForValue(Axis.Value));
1045   Объявляет — const float LabelY = FMath::Clamp(Y - TextH / 2, 0.0f, RoundedViewHeight - TextH);
1047   Если (Y < 0)
1049     Выходит из ближайшего цикла или switch — break;
1051   Если (Y > RoundedViewHeight + TextH)
1053     Переходит к следующей итерации — continue;
1057   Если (FMath::Abs(PreviousLabelY - LabelY) < MinDY)
1059     Если (Axis.Priority < PreviousPriority)
1061       Операция — --NumVisibleAxis
1063     Иначе
1065       Переходит к следующей итерации — continue;
1069   Записывает в PreviousPriority значение Axis.Priority
1070   Записывает в PreviousLabelY значение LabelY
1072   Объявляет — FVisibleAxis& CurrentVisibleAxis = VisibleAxis[NumVisibleAxis++];
1073   Записывает в CurrentVisibleAxis.Value значение Axis.Value
1074   Записывает в CurrentVisibleAxis.Y значение Y
1075   Записывает в CurrentVisibleAxis.LabelY значение LabelY
1078 Цикл — for (int32 Index = 0; Index < NumVisibleAxis; ++Index)
1080   Объявляет — const FVisibleAxis& Axis = VisibleAxis[Index];
1082   Объявляет — FLinearColor TextColor;
1083   Если (Axis.Value <= LowerThresholdTime)
1085     Записывает в TextColor значение FLinearColor(0.5f, 1.0f, 0.5f, 1.0f)
1087   Иначе
1087     Если (Axis.Value <= UpperThresholdTime)
1089       Записывает в TextColor значение FLinearColor(1.0f, 1.0f, 0.5f, 1.0f)
1091     Иначе
1093       Записывает в TextColor значение FLinearColor(1.0f, 0.5f, 0.5f, 1.0f)
1097   Вызывает DrawContext.DrawBox(0, Axis.Y, ViewWidth, 1.0f, Brush, GridColor)
1099   Объявляет — const FString LabelText = (Axis.Value == 0.0) ? TEXT("0") : (Axis.Value <= 1.0) ? FString::Printf(TEXT("%s (%.0f fps)"), *FormatTimeAuto(Axis.Value), 1.0 / Axis.Value) : FormatTimeAuto(Axis.Value);
1103   Объявляет — const float LabelTextWidth = static_cast<float>(FontMeasureService->Measure(LabelText, Font, FontScale).X / FontScale);
1104   Объявляет — const float LabelX = bDrawVerticalAxisLabelsOnLeftSide ? 0.0f : ViewWidth - LabelTextWidth - 4.0f;
1107   Вызывает DrawContext.DrawBox(LabelX, Axis.LabelY, LabelTextWidth + 4.0f, TextH, Brush, TextBgColor)
1110   Вызывает DrawContext.DrawText(LabelX + 2.0f, Axis.LabelY + 1.0f, LabelText, Font, TextColor)
1112 Операция — DrawContext.LayerId++
```

<a id="sym-979668"></a>

## UE::Insights::TimingProfiler::SFrameTrack::DrawHorizontalAxisGrid

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SFrameTrack.cpp, строка 1117 · function

```
void UE::Insights::TimingProfiler::SFrameTrack::DrawHorizontalAxisGrid(FDrawContext & DrawContext,const FSlateBrush * Brush,const FSlateFontInfo & Font,bool bDrawBackgroundLayer) const
```

AST · строки 1117–1190

```
1119 Объявляет — const FAxisViewportInt32& ViewportX = Viewport.GetHorizontalAxisViewport();
1121 Объявляет — const float RoundedViewWidth = FMath::RoundToFloat(ViewportX.GetSize());
1123 Объявляет — constexpr float MinDX = 125.0f;
1125 Объявляет — const int32 LeftIndex = ViewportX.GetValueAtOffset(0.0f);
1126 Объявляет — const int32 GridIndex = ViewportX.GetValueAtOffset(MinDX);
1127 Объявляет — const int32 RightIndex = ViewportX.GetValueAtOffset(RoundedViewWidth);
1128 Объявляет — const int32 Delta = GridIndex - LeftIndex;
1130 Если (Delta > 0)
1133   Объявляет — int32 Power10 = 1;
1134   Объявляет — int32 Delta10 = Delta;
1135   Цикл с условием — while (Delta10 > 0)
1137     Обновляет Delta10 операцией /= с 10
1138     Обновляет Power10 операцией *= с 10
1140   Если (Power10 >= 100)
1142     Обновляет Power10 операцией /= с 100
1144   Иначе
1146     Записывает в Power10 значение 1
1149   Объявляет — const int32 Grid = ((Delta + Power10 - 1) / Power10) * Power10;
1152   Объявляет — int32 StartIndex = ((LeftIndex + Grid - 1) / Grid) * Grid;
1153   Цикл с условием — while (StartIndex < 0)
1155     Обновляет StartIndex операцией += с Grid
1158   Если (bDrawBackgroundLayer)
1160     Объявляет — const float ViewHeight = Viewport.GetHeight();
1163     Объявляет — const FLinearColor GridColor(0.0f, 0.0f, 0.0f, 0.1f);
1164     Цикл — for (int32 Index = StartIndex; Index < RightIndex; Index += Grid)
1166       Объявляет — const float X = FMath::RoundToFloat(ViewportX.GetOffsetForValue(Index));
1167       Вызывает DrawContext.DrawBox(X, 0.0f, 1.0f, ViewHeight, Brush, GridColor)
1169     Операция — DrawContext.LayerId++
1171   Иначе
1173     Объявляет — const TSharedRef<FSlateFontMeasure> FontMeasureService = FSlateApplication::Get().GetRenderer()->GetFontMeasureService();
1174     Объявляет — const float FontScale = DrawContext.Geometry.Scale;
1177     Объявляет — const FLinearColor LabelBoxColor(0.05f, 0.05f, 0.05f, 1.0f);
1178     Объявляет — const FLinearColor LabelTextColor(1.0f, 1.0f, 1.0f, 0.7f);
1179     Цикл — for (int32 Index = StartIndex; Index < RightIndex; Index += Grid)
1181       Объявляет — const float X = FMath::RoundToFloat(ViewportX.GetOffsetForValue(Index));
1182       Объявляет — const FString LabelText = FText::AsNumber(Index).ToString();
1183       Объявляет — const float LabelTextWidth = static_cast<float>(FontMeasureService->Measure(LabelText, Font, FontScale).X / FontScale);
1184       Вызывает DrawContext.DrawBox(X, 10.0f, LabelTextWidth + 4.0f, 12.0f, Brush, LabelBoxColor)
1185       Вызывает DrawContext.DrawText(X + 2.0f, 10.0f, LabelText, Font, LabelTextColor)
1187     Операция — DrawContext.LayerId++
```

<a id="sym-979669"></a>

## UE::Insights::TimingProfiler::SFrameTrack::OnMouseButtonDown

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SFrameTrack.cpp, строка 1194 · function

```
FReply UE::Insights::TimingProfiler::SFrameTrack::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 1194–1217

```
1196 Объявляет — FReply Reply = FReply::Unhandled();
1198 Записывает в MousePositionOnButtonDown значение MyGeometry.AbsoluteToLocal(MouseEvent.GetScreenSpacePosition())
1199 Записывает в ViewportPosXOnButtonDown значение Viewport.GetHorizontalAxisViewport().GetPos()
1201 Если (MouseEvent.GetEffectingButton() == EKeys::LeftMouseButton)
1203   Записывает в bIsLMB_Pressed значение true
1206   Записывает в Reply значение FReply::Handled().CaptureMouse(SharedThis(this))
1208 Иначе
1208   Если (MouseEvent.GetEffectingButton() == EKeys::RightMouseButton)
1210     Записывает в bIsRMB_Pressed значение true
1213     Записывает в Reply значение FReply::Handled().CaptureMouse(SharedThis(this))
1216 Возвращает Reply
```

<a id="sym-979670"></a>

## UE::Insights::TimingProfiler::SFrameTrack::OnMouseButtonUp

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SFrameTrack.cpp, строка 1221 · function

```
FReply UE::Insights::TimingProfiler::SFrameTrack::OnMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 1221–1282

```
1223 Объявляет — FReply Reply = FReply::Unhandled();
1225 Записывает в MousePositionOnButtonUp значение MyGeometry.AbsoluteToLocal(MouseEvent.GetScreenSpacePosition())
1227 Объявляет — const bool bIsValidForMouseClick = MousePositionOnButtonUp.Equals(MousePositionOnButtonDown, MOUSE_SNAP_DISTANCE);
1229 Если (MouseEvent.GetEffectingButton() == EKeys::LeftMouseButton)
1231   Если (bIsLMB_Pressed)
1233     Если (bIsScrolling)
1235       Записывает в bIsScrolling значение false
1236       Записывает в CursorType значение ECursorType::Default
1238     Иначе
1238       Если (bIsValidForMouseClick)
1240         Объявляет — const bool JoinCurrentSelection = MouseEvent.IsShiftDown();
1242         Если (!JoinCurrentSelection)
1244           Записывает в SelectedSample значение HoveredSample
1247         Вызывает SelectFrameAtMousePosition( static_cast<float>(MousePositionOnButtonUp.X), static_cast<float>(MousePositionOnButtonUp.Y), JoinCurrentSelection)
1253     Записывает в bIsLMB_Pressed значение false
1256     Записывает в Reply значение FReply::Handled().ReleaseMouseCapture()
1259 Иначе
1259   Если (MouseEvent.GetEffectingButton() == EKeys::RightMouseButton)
1261     Если (bIsRMB_Pressed)
1263       Если (bIsScrolling)
1265         Записывает в bIsScrolling значение false
1266         Записывает в CursorType значение ECursorType::Default
1268       Иначе
1268         Если (bIsValidForMouseClick)
1270           Записывает в SelectedSample значение HoveredSample
1271           Вызывает ShowContextMenu(MouseEvent)
1274       Записывает в bIsRMB_Pressed значение false
1277       Записывает в Reply значение FReply::Handled().ReleaseMouseCapture()
1281 Возвращает Reply
```

<a id="sym-979671"></a>

## UE::Insights::TimingProfiler::SFrameTrack::OnMouseMove

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SFrameTrack.cpp, строка 1286 · function

```
FReply UE::Insights::TimingProfiler::SFrameTrack::OnMouseMove(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 1286–1348

```
1288 Объявляет — FReply Reply = FReply::Unhandled();
1290 Записывает в MousePosition значение MyGeometry.AbsoluteToLocal(MouseEvent.GetScreenSpacePosition())
1292 Если (!MouseEvent.GetCursorDelta().IsZero())
1294   Если (MouseEvent.IsMouseButtonDown(EKeys::LeftMouseButton) || MouseEvent.IsMouseButtonDown(EKeys::RightMouseButton))
1297     Если (HasMouseCapture())
1299       Если (!bIsScrolling)
1301         Записывает в bIsScrolling значение true
1302         Записывает в CursorType значение ECursorType::Hand
1304         Вызывает HoveredSample.Reset()
1307       Объявляет — FAxisViewportInt32& ViewportX = Viewport.GetHorizontalAxisViewport();
1308       Объявляет — const float PosX = ViewportPosXOnButtonDown + static_cast<float>(MousePositionOnButtonDown.X - MousePosition.X);
1309       Вызывает ViewportX.ScrollAtValue(ViewportX.GetValueAtPos(PosX))
1310       Вызывает UpdateHorizontalScrollBar()
1311       Записывает в bIsStateDirty значение true
1314   Иначе
1316     Если (!HoveredSample.IsValid())
1318       Записывает в TooltipOpacity значение 0.0f
1320     Записывает в HoveredSample значение GetSampleAtMousePosition(MousePosition.X, MousePosition.Y)
1321     Если (!HoveredSample.IsValid())
1323       Записывает в HoveredSample значение GetSampleAtMousePosition(MousePosition.X - 1.0, MousePosition.Y)
1325     Если (!HoveredSample.IsValid())
1327       Записывает в HoveredSample значение GetSampleAtMousePosition(MousePosition.X + 1.0, MousePosition.Y)
1329     Если (HoveredSample.IsValid())
1331       Объявляет — constexpr float VerticalAxisLabelAreaWidth = 100.0f;
1332       Объявляет — FAxisViewportInt32& ViewportX = Viewport.GetHorizontalAxisViewport();
1333       Если (MousePosition.X > ViewportX.GetSize() - VerticalAxisLabelAreaWidth)
1335         Записывает в bDrawVerticalAxisLabelsOnLeftSide значение true
1337       Иначе
1337         Если (MousePosition.X < VerticalAxisLabelAreaWidth)
1339           Записывает в bDrawVerticalAxisLabelsOnLeftSide значение false
1344   Записывает в Reply значение FReply::Handled()
1347 Возвращает Reply
```

<a id="sym-979672"></a>

## UE::Insights::TimingProfiler::SFrameTrack::OnMouseEnter

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SFrameTrack.cpp, строка 1352 · function

```
void UE::Insights::TimingProfiler::SFrameTrack::OnMouseEnter(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 1352–1354

```
1353 Пустое тело функции.
```

<a id="sym-979673"></a>

## UE::Insights::TimingProfiler::SFrameTrack::OnMouseLeave

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SFrameTrack.cpp, строка 1358 · function

```
void UE::Insights::TimingProfiler::SFrameTrack::OnMouseLeave(const FPointerEvent & MouseEvent)
```

AST · строки 1358–1369

```
1360 Если (!HasMouseCapture())
1362   Записывает в bIsLMB_Pressed значение false
1363   Записывает в bIsRMB_Pressed значение false
1365   Вызывает HoveredSample.Reset()
1367   Записывает в CursorType значение ECursorType::Default
```

<a id="sym-979674"></a>

## UE::Insights::TimingProfiler::SFrameTrack::OnMouseWheel

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SFrameTrack.cpp, строка 1373 · function

```
FReply UE::Insights::TimingProfiler::SFrameTrack::OnMouseWheel(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 1373–1406

```
1375 Записывает в MousePosition значение MyGeometry.AbsoluteToLocal(MouseEvent.GetScreenSpacePosition())
1377 Если (MouseEvent.GetModifierKeys().IsShiftDown())
1379   Объявляет — FAxisViewportDouble& ViewportY = Viewport.GetVerticalAxisViewport();
1382   Объявляет — const double Delta = MouseEvent.GetWheelDelta();
1383   Объявляет — constexpr double ZoomStep = 0.25;
1384   Объявляет — double ScaleY;
1386   Если (Delta > 0)
1388     Записывает в ScaleY значение ViewportY.GetScale() * FMath::Pow(1.0 + ZoomStep, Delta)
1390   Иначе
1392     Записывает в ScaleY значение ViewportY.GetScale() * FMath::Pow(1.0 / (1.0 + ZoomStep), -Delta)
1395   Вызывает ViewportY.SetScale(ScaleY)
1398 Иначе
1401   Объявляет — const float Delta = MouseEvent.GetWheelDelta();
1402   Вызывает ZoomHorizontally(Delta, static_cast<float>(MousePosition.X))
1405 Возвращает FReply::Handled()
```

<a id="sym-979675"></a>

## UE::Insights::TimingProfiler::SFrameTrack::ZoomHorizontally

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SFrameTrack.cpp, строка 1410 · function

```
void UE::Insights::TimingProfiler::SFrameTrack::ZoomHorizontally(const float Delta,const float X)
```

AST · строки 1410–1417

```
1412 Объявляет — FAxisViewportInt32& ViewportX = Viewport.GetHorizontalAxisViewport();
1413 Вызывает ViewportX.RelativeZoomWithFixedOffset(Delta, X)
1414 Вызывает ViewportX.ScrollAtValue(ViewportX.GetValueAtPos(ViewportX.GetPos()))
1415 Вызывает UpdateHorizontalScrollBar()
1416 Записывает в bIsStateDirty значение true
```

<a id="sym-979676"></a>

## UE::Insights::TimingProfiler::SFrameTrack::OnMouseButtonDoubleClick

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SFrameTrack.cpp, строка 1421 · function

```
FReply UE::Insights::TimingProfiler::SFrameTrack::OnMouseButtonDoubleClick(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

Возвращает результат FReply::Unhandled без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1421–1424

```
1423 Возвращает FReply::Unhandled()
```

<a id="sym-979677"></a>

## UE::Insights::TimingProfiler::SFrameTrack::OnCursorQuery

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SFrameTrack.cpp, строка 1428 · function

```
FCursorReply UE::Insights::TimingProfiler::SFrameTrack::OnCursorQuery(const FGeometry & MyGeometry,const FPointerEvent & CursorEvent) const
```

AST · строки 1428–1442

```
1430 Объявляет — FCursorReply CursorReply = FCursorReply::Unhandled();
1432 Если (CursorType == ECursorType::Arrow)
1434   Записывает в CursorReply значение FCursorReply::Cursor(EMouseCursor::ResizeLeftRight)
1436 Иначе
1436   Если (CursorType == ECursorType::Hand)
1438     Записывает в CursorReply значение FCursorReply::Cursor(EMouseCursor::GrabHand)
1441 Возвращает CursorReply
```

<a id="sym-979678"></a>

## UE::Insights::TimingProfiler::SFrameTrack::ShowContextMenu

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SFrameTrack.cpp, строка 1446 · function

```
void UE::Insights::TimingProfiler::SFrameTrack::ShowContextMenu(const FPointerEvent & MouseEvent)
```

AST · строки 1446–1597

```
1448 Объявляет — const bool bShouldCloseWindowAfterMenuSelection = true;
1449 Объявляет — FMenuBuilder MenuBuilder(bShouldCloseWindowAfterMenuSelection, NULL);
1451 Объявляет — auto CreateSeriesMenuWidget = [](FLinearColor InIconColor, FText InText) -> TSharedRef<SWidget> { return SNew(SHorizontalBox) + SHorizontalBox::Slot() .FillWidth(1.0f) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(InText) ] + SHorizontalBox::Slot() .Padding(FMargin(8.0f, 0.0f, 8.0f, 0.0f)) .AutoWidth() .VAlign(VAlign_Center) [ SNew(SImage) .Image(FAppStyle::GetBrush("Icons.FilledCircle")) .DesiredSizeOverride(FVector2D(12.0, 12.0)) .ColorAndOpacity(InIconColor) ]; };
1475 Вызывает MenuBuilder.BeginSection("Frames", LOCTEXT("ContextMenu_Section_Frames", "Frames"))
1477 Объявляет — FUIAction Action_ShowGameFrames ( FExecuteAction::CreateSP(this, &SFrameTrack::ContextMenu_ShowFrameSeries_Execute, TraceFrameType_Game), FCanExecuteAction::CreateSP(this, &SFrameTrack::ContextMenu_ShowFrameSeries_CanExecute, TraceFrameType_Game), FIsActionChecked::CreateSP(this, &SFrameTrack::ContextMenu_ShowFrameSeries_IsChecked, TraceFrameType_Game) );
1483 Вызывает MenuBuilder.AddMenuEntry ( Action_ShowGameFrames, CreateSeriesMenuWidget( FLinearColor(0.3f, 0.3f, 0.7f, 1.0f), LOCTEXT("ContextMenu_ShowGameFrames", "Game Frames")), NAME_None, LOCTEXT("ContextMenu_ShowGameFrames_Desc", "Shows/hides the Game frames."), EUserInterfaceActionType::ToggleButton )
1494 Объявляет — FUIAction Action_ShowRenderingFrames ( FExecuteAction::CreateSP(this, &SFrameTrack::ContextMenu_ShowFrameSeries_Execute, TraceFrameType_Rendering), FCanExecuteAction::CreateSP(this, &SFrameTrack::ContextMenu_ShowFrameSeries_CanExecute, TraceFrameType_Rendering), FIsActionChecked::CreateSP(this, &SFrameTrack::ContextMenu_ShowFrameSeries_IsChecked, TraceFrameType_Rendering) );
1500 Вызывает MenuBuilder.AddMenuEntry ( Action_ShowRenderingFrames, CreateSeriesMenuWidget( FLinearColor(0.7f, 0.3f, 0.3f, 1.0f), LOCTEXT("ContextMenu_ShowRenderingFrames", "Rendering Frames")), NAME_None, LOCTEXT("ContextMenu_ShowRenderingFrames_Desc", "Shows/hides the Rendering frames."), EUserInterfaceActionType::ToggleButton )
1511 Вызывает MenuBuilder.EndSection()
1513 Вызывает MenuBuilder.BeginSection("Timers", LOCTEXT("ContextMenu_Section_Timers", "Timers"))
1515 Перебор — for (TSharedPtr<FFrameTrackSeries> Series : AllSeries)
1517   Если (!Series->Is<FTimerFrameStatsTrackSeries>())
1519     Переходит к следующей итерации — continue;
1523   Объявляет — FTimerFrameStatsTrackSeries& TimerSeries = Series->As<FTimerFrameStatsTrackSeries>();
1524   Объявляет — ETraceFrameType FrameType = static_cast<ETraceFrameType>(TimerSeries.GetFrameType());
1525   Объявляет — FUIAction Action_ShowFrameStatsSeries ( FExecuteAction::CreateSP(this, &SFrameTrack::ContextMenu_ShowFrameStats_Execute, FrameType, TimerSeries.GetTimerId()), FCanExecuteAction::CreateSP(this, &SFrameTrack::ContextMenu_ShowFrameStats_CanExecute, FrameType, TimerSeries.GetTimerId()), FIsActionChecked::CreateSP(this, &SFrameTrack::ContextMenu_ShowFrameStats_IsChecked, FrameType, TimerSeries.GetTimerId()) );
1531   Вызывает MenuBuilder.AddMenuEntry ( Action_ShowFrameStatsSeries, CreateSeriesMenuWidget(TimerSeries.GetColor(), TimerSeries.GetName()), NAME_None, FText::Format(LOCTEXT("ContextMenu_ShowFrameStatsSeries_Desc", "Shows/hides the {0} timer series."), TimerSeries.GetName()), EUserInterfaceActionType::ToggleButton )
1541 Вызывает MenuBuilder.EndSection()
1543 Вызывает MenuBuilder.AddSeparator()
1545 Вызывает MenuBuilder.AddSubMenu ( LOCTEXT("ContextMenu_ThresholdsSubMenu", "Setup Thresholds"), LOCTEXT("ContextMenu_ThresholdsSubMenu_Desc", "Setup thresholds."), FNewMenuDelegate::CreateSP(this, &SFrameTrack::CreateThresholdsMenu), false, FSlateIcon() )
1554 Вызывает MenuBuilder.BeginSection("Zoom", LOCTEXT("ContextMenu_Section_Zoom", "Zoom"))
1556 Объявляет — FUIAction Action_AutoZoom ( FExecuteAction::CreateSP(this, &SFrameTrack::ContextMenu_AutoZoom_Execute), FCanExecuteAction::CreateSP(this, &SFrameTrack::ContextMenu_AutoZoom_CanExecute), FIsActionChecked::CreateSP(this, &SFrameTrack::ContextMenu_AutoZoom_IsChecked) );
1562 Вызывает MenuBuilder.AddMenuEntry ( LOCTEXT("ContextMenu_AutoZoom", "Auto Zoom"), LOCTEXT("ContextMenu_AutoZoom_Desc", "Enables auto zoom. Makes the entire session time range to fit into the Frames track's view."), FSlateIcon(), Action_AutoZoom, NAME_None, EUserInterfaceActionType::ToggleButton )
1572 Объявляет — FUIAction Action_ZoomTimingViewOnFrameSelection ( FExecuteAction::CreateSP(this, &SFrameTrack::ContextMenu_ZoomTimingViewOnFrameSelection_Execute), FCanExecuteAction::CreateSP(this, &SFrameTrack::ContextMenu_ZoomTimingViewOnFrameSelection_CanExecute), FIsActionChecked::CreateSP(this, &SFrameTrack::ContextMenu_ZoomTimingViewOnFrameSelection_IsChecked) );
1578 Вызывает MenuBuilder.AddMenuEntry ( LOCTEXT("ContextMenu_ZoomTimingViewOnFrameSelection", "Zoom Timing View on Frame Selection"), LOCTEXT("ContextMenu_ZoomTimingViewOnFrameSelection_Desc", "If enabled, the Timing view will also be zoomed when a frame is selected.\n(This option is persistent to the UnrealInsightsSettings.ini file.)"), FSlateIcon(), Action_ZoomTimingViewOnFrameSelection, NAME_None, EUserInterfaceActionType::ToggleButton )
1588 Вызывает MenuBuilder.EndSection()
1590 Вызывает CreateSelectedFrameMenu(MenuBuilder)
1592 Объявляет — TSharedRef<SWidget> MenuWidget = MenuBuilder.MakeWidget();
1594 Объявляет — FWidgetPath EventPath = MouseEvent.GetEventPath() != nullptr ? *MouseEvent.GetEventPath() : FWidgetPath();
1595 Объявляет — const FVector2D ScreenSpacePosition = MouseEvent.GetScreenSpacePosition();
1596 Вызывает FSlateApplication::Get().PushMenu(SharedThis(this), EventPath, MenuWidget, ScreenSpacePosition, FPopupTransitionEffect::ContextMenu)
```

<a id="sym-979679"></a>

## UE::Insights::TimingProfiler::SFrameTrack::ShowContextMenu::__anon3f4c9aa70802

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SFrameTrack.cpp, строка 1452 · function

```
TSharedRef<SWidget> UE::Insights::TimingProfiler::SFrameTrack::ShowContextMenu::__anon3f4c9aa70802(FLinearColor InIconColor, FText InText)
```

Лямбда AST · строки 1452–1473

```
1451 Захват лямбды — []
1453 Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot() .FillWidth(1.0f) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(InText) ] + SHorizontalBox::Slot() .Padding(FMargin(8.0f, 0.0f, 8.0f, 0.0f)) .AutoWidth() .VAlign(VAlign_Center) [ SNew(SImage) .Image(FAppStyle::GetBrush("Icons.FilledCircle")) .DesiredSizeOverride(FVector2D(12.0, 12.0)) .ColorAndOpacity(InIconColor) ]
```

<a id="sym-979680"></a>

## UE::Insights::TimingProfiler::SFrameTrack::CreateThresholdsMenu

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SFrameTrack.cpp, строка 1601 · function

```
void UE::Insights::TimingProfiler::SFrameTrack::CreateThresholdsMenu(FMenuBuilder & MenuBuilder)
```

AST · строки 1601–1687

```
1603 Вызывает MenuBuilder.BeginSection("Thresholds")
1605 Вызывает MenuBuilder.AddMenuEntry ( LOCTEXT("ContextMenu_ShowUpperThresholdLine", "Show Upper Threshold Line"), LOCTEXT("ContextMenu_ShowUpperThresholdLine_Desc", "Shows/hides the red horizontal line for the upper threshold."), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda( [this]() { bShowUpperThresholdLine = !bShowUpperThresholdLine; // Persistent option. Save it to the config file. FInsightsSettings& Settings = FInsightsManager::Get()->GetSettings(); Settings.SetAndSaveShowUpperThresholdLineEnabled(bShowUpperThresholdLine); }), FCanExecuteAction(), FIsActionChecked::CreateLambda( [this]() -> bool { return bShowUpperThresholdLine; })), NAME_None, EUserInterfaceActionType::ToggleButton )
1630 Вызывает MenuBuilder.AddMenuEntry ( LOCTEXT("ContextMenu_ShowLowerThresholdLine", "Show Lower Threshold Line"), LOCTEXT("ContextMenu_ShowLowerThresholdLine_Desc", "Shows/hides the green horizontal line for the lower threshold."), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda( [this]() { bShowLowerThresholdLine = !bShowLowerThresholdLine; // Persistent option. Save it to the config file. FInsightsSettings& Settings = FInsightsManager::Get()->GetSettings(); Settings.SetAndSaveShowLowerThresholdLineEnabled(bShowLowerThresholdLine); }), FCanExecuteAction(), FIsActionChecked::CreateLambda( [this]() -> bool { return bShowLowerThresholdLine; })), NAME_None, EUserInterfaceActionType::ToggleButton )
1655 Вызывает MenuBuilder.AddSeparator()
1657 Вызывает MenuBuilder.AddMenuEntry ( FUIAction(FExecuteAction(), FCanExecuteAction()), CreateUpperThresholdWidget(), NAME_None, LOCTEXT("UpperThresholdCustomTooltip", "Upper Threshold\nFrames with duration longer than this threshold will have a red color tint.\nCan be specified as a frame duration, in seconds [0.001 .. 1.0] or as a framerate [1 fps ... 1000 fps]."), EUserInterfaceActionType::None )
1666 Вызывает MenuBuilder.AddMenuEntry ( FUIAction(FExecuteAction(), FCanExecuteAction()), CreateLowerThresholdWidget(), NAME_None, LOCTEXT("LowerThresholdCustomTooltip", "Lower Threshold\nFrames with duration shorter than this threshold will have a green color tint.\nCan be specified as a frame duration, in seconds [0.001 .. 1.0] or as a framerate [1 fps ... 1000 fps]."), EUserInterfaceActionType::None )
1675 Вызывает MenuBuilder.AddSeparator()
1677 Вызывает MenuBuilder.AddMenuEntry ( FUIAction(FExecuteAction(), FCanExecuteAction()), CreateThresholdPresetsWidget(), NAME_None, LOCTEXT("ThresholdPresetsTooltip", "Threshold Presets"), EUserInterfaceActionType::None )
1686 Вызывает MenuBuilder.EndSection()
```

<a id="sym-979681"></a>

## UE::Insights::TimingProfiler::SFrameTrack::CreateThresholdsMenu::__anon3f4c9aa70902

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SFrameTrack.cpp, строка 1613 · function

```
UE::Insights::TimingProfiler::SFrameTrack::CreateThresholdsMenu::__anon3f4c9aa70902()
```

Лямбда AST · строки 1613–1619

```
1612 Захват лямбды — [this]
1614 Записывает в bShowUpperThresholdLine значение !bShowUpperThresholdLine
1617 Объявляет — FInsightsSettings& Settings = FInsightsManager::Get()->GetSettings();
1618 Вызывает Settings.SetAndSaveShowUpperThresholdLineEnabled(bShowUpperThresholdLine)
```

<a id="sym-979682"></a>

## UE::Insights::TimingProfiler::SFrameTrack::CreateThresholdsMenu::__anon3f4c9aa70a02

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SFrameTrack.cpp, строка 1623 · function

```
bool UE::Insights::TimingProfiler::SFrameTrack::CreateThresholdsMenu::__anon3f4c9aa70a02()
```

Лямбда AST · строки 1623–1625

```
1622 Захват лямбды — [this]
1624 Возвращает bShowUpperThresholdLine
```

<a id="sym-979683"></a>

## UE::Insights::TimingProfiler::SFrameTrack::CreateThresholdsMenu::__anon3f4c9aa70b02

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SFrameTrack.cpp, строка 1638 · function

```
UE::Insights::TimingProfiler::SFrameTrack::CreateThresholdsMenu::__anon3f4c9aa70b02()
```

Лямбда AST · строки 1638–1644

```
1637 Захват лямбды — [this]
1639 Записывает в bShowLowerThresholdLine значение !bShowLowerThresholdLine
1642 Объявляет — FInsightsSettings& Settings = FInsightsManager::Get()->GetSettings();
1643 Вызывает Settings.SetAndSaveShowLowerThresholdLineEnabled(bShowLowerThresholdLine)
```

<a id="sym-979684"></a>

## UE::Insights::TimingProfiler::SFrameTrack::CreateThresholdsMenu::__anon3f4c9aa70c02

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SFrameTrack.cpp, строка 1648 · function

```
bool UE::Insights::TimingProfiler::SFrameTrack::CreateThresholdsMenu::__anon3f4c9aa70c02()
```

Лямбда AST · строки 1648–1650

```
1647 Захват лямбды — [this]
1649 Возвращает bShowLowerThresholdLine
```

<a id="sym-979685"></a>

## UE::Insights::TimingProfiler::SFrameTrack::CreateUpperThresholdWidget

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SFrameTrack.cpp, строка 1691 · function

```
TSharedRef<SWidget> UE::Insights::TimingProfiler::SFrameTrack::CreateUpperThresholdWidget()
```

AST · строки 1691–1770

```
1693 Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot() .Padding(FMargin(0.0f, 0.0f, 0.0f, 0.0f)) .AutoWidth() .VAlign(VAlign_Center) [ SNew(STextBlock) .MinDesiredWidth(110.0f) .Text(LOCTEXT("UpperThresholdText", "Upper Threshold:")) ] + SHorizontalBox::Slot() .Padding(FMargin(0.0f, 0.0f, 0.0f, 0.0f)) .AutoWidth() .VAlign(VAlign_Center) [ SNew(SEditableTextBox) .MinDesiredWidth(50.0f) .HintText(LOCTEXT("UpperThresholdCustomHint", "30 fps")) .Text_Lambda([this] { if (bShowUpperThresholdAsFps) { return FText::FromString(FString::Printf(TEXT("%g fps"), 1.0 / UpperThresholdTime)); } else { return FText::FromString(FString::Printf(TEXT("%g"), UpperThresholdTime)); } }) .OnTextChanged_Lambda([this](const FText& InText) { FString ValueStr = InText.ToString().TrimStartAndEnd(); if (ValueStr.IsEmpty()) { ValueStr = TEXT("30 fps"); } if (ValueStr.EndsWith(TEXT("fps"))) { double FPS = FCString::Atof(*ValueStr); UpperThresholdTime = 1.0 / FMath::Clamp(FPS, 1.0 / MaxThresholdTime, 1.0 / MinThresholdTime); bShowUpperThresholdAsFps = true; } else { double Time = FCString::Atof(*ValueStr); UpperThresholdTime = FMath::Clamp(Time, MinThresholdTime, MaxThresholdTime); bShowUpperThresholdAsFps = false; } if (LowerThresholdTime > UpperThresholdTime) { LowerThresholdTime = UpperThresholdTime; } SaveThresholds(); }) ] + SHorizontalBox::Slot() .Padding(FMargin(8.0f, 0.0f, 12.0f, 0.0f)) .AutoWidth() .VAlign(VAlign_Center) [ SNew(STextBlock) .Text_Lambda([this] { FString ThresholdTimeStr = FormatTimeAuto(UpperThresholdTime, 2); if (bShowUpperThresholdAsFps) { return FText::FromString(FString::Printf(TEXT("%s"), *ThresholdTimeStr)); } else { return FText::FromString(FString::Printf(TEXT("%s (%.2f fps)"), *ThresholdTimeStr, 1.0 / UpperThresholdTime)); } }) ]
```

<a id="sym-979686"></a>

## UE::Insights::TimingProfiler::SFrameTrack::CreateUpperThresholdWidget::__anon3f4c9aa70d02

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SFrameTrack.cpp, строка 1714 · function

```
UE::Insights::TimingProfiler::SFrameTrack::CreateUpperThresholdWidget::__anon3f4c9aa70d02
```

Лямбда AST · строки 1714–1723

```
1713 Захват лямбды — [this]
1715 Если (bShowUpperThresholdAsFps)
1717   Возвращает FText::FromString(FString::Printf(TEXT("%g fps"), 1.0 / UpperThresholdTime))
1719 Иначе
1721   Возвращает FText::FromString(FString::Printf(TEXT("%g"), UpperThresholdTime))
```

<a id="sym-979687"></a>

## UE::Insights::TimingProfiler::SFrameTrack::CreateUpperThresholdWidget::__anon3f4c9aa70e02

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SFrameTrack.cpp, строка 1725 · function

```
UE::Insights::TimingProfiler::SFrameTrack::CreateUpperThresholdWidget::__anon3f4c9aa70e02(const FText& InText)
```

Лямбда AST · строки 1725–1748

```
1724 Захват лямбды — [this]
1726 Объявляет — FString ValueStr = InText.ToString().TrimStartAndEnd();
1727 Если (ValueStr.IsEmpty())
1729   Записывает в ValueStr значение TEXT("30 fps")
1731 Если (ValueStr.EndsWith(TEXT("fps")))
1733   Объявляет — double FPS = FCString::Atof(*ValueStr);
1734   Записывает в UpperThresholdTime значение 1.0 / FMath::Clamp(FPS, 1.0 / MaxThresholdTime, 1.0 / MinThresholdTime)
1735   Записывает в bShowUpperThresholdAsFps значение true
1737 Иначе
1739   Объявляет — double Time = FCString::Atof(*ValueStr);
1740   Записывает в UpperThresholdTime значение FMath::Clamp(Time, MinThresholdTime, MaxThresholdTime)
1741   Записывает в bShowUpperThresholdAsFps значение false
1743 Если (LowerThresholdTime > UpperThresholdTime)
1745   Записывает в LowerThresholdTime значение UpperThresholdTime
1747 Вызывает SaveThresholds()
```

<a id="sym-979688"></a>

## UE::Insights::TimingProfiler::SFrameTrack::CreateUpperThresholdWidget::__anon3f4c9aa70f02

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SFrameTrack.cpp, строка 1758 · function

```
UE::Insights::TimingProfiler::SFrameTrack::CreateUpperThresholdWidget::__anon3f4c9aa70f02
```

Лямбда AST · строки 1758–1768

```
1757 Захват лямбды — [this]
1759 Объявляет — FString ThresholdTimeStr = FormatTimeAuto(UpperThresholdTime, 2);
1760 Если (bShowUpperThresholdAsFps)
1762   Возвращает FText::FromString(FString::Printf(TEXT("%s"), *ThresholdTimeStr))
1764 Иначе
1766   Возвращает FText::FromString(FString::Printf(TEXT("%s (%.2f fps)"), *ThresholdTimeStr, 1.0 / UpperThresholdTime))
```

<a id="sym-979689"></a>

## UE::Insights::TimingProfiler::SFrameTrack::CreateLowerThresholdWidget

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SFrameTrack.cpp, строка 1774 · function

```
TSharedRef<SWidget> UE::Insights::TimingProfiler::SFrameTrack::CreateLowerThresholdWidget()
```

AST · строки 1774–1853

```
1776 Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot() .Padding(FMargin(0.0f, 0.0f, 0.0f, 0.0f)) .AutoWidth() .VAlign(VAlign_Center) [ SNew(STextBlock) .MinDesiredWidth(110.0f) .Text(LOCTEXT("LowerThresholdText", "Lower Threshold:")) ] + SHorizontalBox::Slot() .Padding(FMargin(0.0f, 0.0f, 0.0f, 0.0f)) .AutoWidth() .VAlign(VAlign_Center) [ SNew(SEditableTextBox) .MinDesiredWidth(50.0f) .HintText(LOCTEXT("LowerThresholdCustomHint", "60 fps")) .Text_Lambda([this] { if (bShowLowerThresholdAsFps) { return FText::FromString(FString::Printf(TEXT("%g fps"), 1.0 / LowerThresholdTime)); } else { return FText::FromString(FString::Printf(TEXT("%g"), LowerThresholdTime)); } }) .OnTextChanged_Lambda([this](const FText& InText) { FString ValueStr = InText.ToString().TrimStartAndEnd(); if (ValueStr.IsEmpty()) { ValueStr = TEXT("60 fps"); } if (ValueStr.EndsWith(TEXT("fps"))) { double FPS = FCString::Atof(*ValueStr); LowerThresholdTime = 1.0 / FMath::Clamp(FPS, 1.0 / MaxThresholdTime, 1.0 / MinThresholdTime); bShowLowerThresholdAsFps = true; } else { double Time = FCString::Atof(*ValueStr); LowerThresholdTime = FMath::Clamp(Time, MinThresholdTime, MaxThresholdTime); bShowLowerThresholdAsFps = false; } if (UpperThresholdTime < LowerThresholdTime) { UpperThresholdTime = LowerThresholdTime; } SaveThresholds(); }) ] + SHorizontalBox::Slot() .Padding(FMargin(8.0f, 0.0f, 12.0f, 0.0f)) .AutoWidth() .VAlign(VAlign_Center) [ SNew(STextBlock) .Text_Lambda([this] { FString ThresholdTimeStr = FormatTimeAuto(LowerThresholdTime, 2); if (bShowLowerThresholdAsFps) { return FText::FromString(FString::Printf(TEXT("%s"), *ThresholdTimeStr)); } else { return FText::FromString(FString::Printf(TEXT("%s (%.2f fps)"), *ThresholdTimeStr, 1.0 / LowerThresholdTime)); } }) ]
```

<a id="sym-979690"></a>

## UE::Insights::TimingProfiler::SFrameTrack::CreateLowerThresholdWidget::__anon3f4c9aa71002

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SFrameTrack.cpp, строка 1797 · function

```
UE::Insights::TimingProfiler::SFrameTrack::CreateLowerThresholdWidget::__anon3f4c9aa71002
```

Лямбда AST · строки 1797–1806

```
1796 Захват лямбды — [this]
1798 Если (bShowLowerThresholdAsFps)
1800   Возвращает FText::FromString(FString::Printf(TEXT("%g fps"), 1.0 / LowerThresholdTime))
1802 Иначе
1804   Возвращает FText::FromString(FString::Printf(TEXT("%g"), LowerThresholdTime))
```

<a id="sym-979691"></a>

## UE::Insights::TimingProfiler::SFrameTrack::CreateLowerThresholdWidget::__anon3f4c9aa71102

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SFrameTrack.cpp, строка 1808 · function

```
UE::Insights::TimingProfiler::SFrameTrack::CreateLowerThresholdWidget::__anon3f4c9aa71102(const FText& InText)
```

Лямбда AST · строки 1808–1831

```
1807 Захват лямбды — [this]
1809 Объявляет — FString ValueStr = InText.ToString().TrimStartAndEnd();
1810 Если (ValueStr.IsEmpty())
1812   Записывает в ValueStr значение TEXT("60 fps")
1814 Если (ValueStr.EndsWith(TEXT("fps")))
1816   Объявляет — double FPS = FCString::Atof(*ValueStr);
1817   Записывает в LowerThresholdTime значение 1.0 / FMath::Clamp(FPS, 1.0 / MaxThresholdTime, 1.0 / MinThresholdTime)
1818   Записывает в bShowLowerThresholdAsFps значение true
1820 Иначе
1822   Объявляет — double Time = FCString::Atof(*ValueStr);
1823   Записывает в LowerThresholdTime значение FMath::Clamp(Time, MinThresholdTime, MaxThresholdTime)
1824   Записывает в bShowLowerThresholdAsFps значение false
1826 Если (UpperThresholdTime < LowerThresholdTime)
1828   Записывает в UpperThresholdTime значение LowerThresholdTime
1830 Вызывает SaveThresholds()
```

<a id="sym-979692"></a>

## UE::Insights::TimingProfiler::SFrameTrack::CreateLowerThresholdWidget::__anon3f4c9aa71202

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SFrameTrack.cpp, строка 1841 · function

```
UE::Insights::TimingProfiler::SFrameTrack::CreateLowerThresholdWidget::__anon3f4c9aa71202
```

Лямбда AST · строки 1841–1851

```
1840 Захват лямбды — [this]
1842 Объявляет — FString ThresholdTimeStr = FormatTimeAuto(LowerThresholdTime, 2);
1843 Если (bShowLowerThresholdAsFps)
1845   Возвращает FText::FromString(FString::Printf(TEXT("%s"), *ThresholdTimeStr))
1847 Иначе
1849   Возвращает FText::FromString(FString::Printf(TEXT("%s (%.2f fps)"), *ThresholdTimeStr, 1.0 / LowerThresholdTime))
```

<a id="sym-979693"></a>

## UE::Insights::TimingProfiler::SFrameTrack::SaveThresholds

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SFrameTrack.cpp, строка 1857 · function

```
void UE::Insights::TimingProfiler::SFrameTrack::SaveThresholds()
```

AST · строки 1857–1862

```
1860 Объявляет — FInsightsSettings& Settings = FInsightsManager::Get()->GetSettings();
1861 Вызывает Settings.SetAndSaveThresholds(UpperThresholdTime, LowerThresholdTime, bShowUpperThresholdAsFps, bShowLowerThresholdAsFps)
```

<a id="sym-979694"></a>

## UE::Insights::TimingProfiler::SFrameTrack::SetThresholdsFPS

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SFrameTrack.cpp, строка 1866 · function

```
void UE::Insights::TimingProfiler::SFrameTrack::SetThresholdsFPS(double InUpperThresholdFPS,double InLowerThresholdFPS)
```

AST · строки 1866–1873

```
1868 Записывает в UpperThresholdTime значение 1.0 / InUpperThresholdFPS
1869 Записывает в LowerThresholdTime значение 1.0 / InLowerThresholdFPS
1870 Записывает в bShowUpperThresholdAsFps значение true
1871 Записывает в bShowLowerThresholdAsFps значение true
1872 Вызывает SaveThresholds()
```

<a id="sym-979695"></a>

## UE::Insights::TimingProfiler::SFrameTrack::CreateThresholdPresetsWidget

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SFrameTrack.cpp, строка 1877 · function

```
TSharedRef<SWidget> UE::Insights::TimingProfiler::SFrameTrack::CreateThresholdPresetsWidget()
```

AST · строки 1877–1940

```
1879 Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot() .Padding(FMargin(-30.0f, 0.0f, 0.0f, 0.0f)) .AutoWidth() .VAlign(VAlign_Center) [ SNew(SButton) .ContentPadding(FMargin(-6.0f, 0.0f, -6.0f, 0.0f)) .Text(LOCTEXT("ThresholdPreset20fps", "15/20 fps")) .OnClicked_Lambda([this]() -> FReply { SetThresholdsFPS(15.0, 20.0); return FReply::Handled(); }) ] + SHorizontalBox::Slot() .Padding(FMargin(4.0f, 0.0f, 0.0f, 0.0f)) .AutoWidth() .VAlign(VAlign_Center) [ SNew(SButton) .ContentPadding(FMargin(-6.0f, 0.0f, -6.0f, 0.0f)) .Text(LOCTEXT("ThresholdPreset30fps", "20/30 fps")) .OnClicked_Lambda([this]() -> FReply { SetThresholdsFPS(20.0, 30.0); return FReply::Handled(); }) ] + SHorizontalBox::Slot() .Padding(FMargin(4.0f, 0.0f, 0.0f, 0.0f)) .AutoWidth() .VAlign(VAlign_Center) [ SNew(SButton) .ContentPadding(FMargin(-6.0f, 0.0f, -6.0f, 0.0f)) .Text(LOCTEXT("ThresholdPreset60fps", "30/60 fps")) .OnClicked_Lambda([this]() -> FReply { SetThresholdsFPS(30.0, 60.0); return FReply::Handled(); }) ] + SHorizontalBox::Slot() .Padding(FMargin(4.0f, 0.0f, 9.0f, 0.0f)) .AutoWidth() .VAlign(VAlign_Center) [ SNew(SButton) .ContentPadding(FMargin(-6.0f, 0.0f, -6.0f, 0.0f)) .Text(LOCTEXT("ThresholdPreset120fps", "60/120 fps")) .OnClicked_Lambda([this]() -> FReply { SetThresholdsFPS(60.0, 120.0); return FReply::Handled(); }) ]
```

<a id="sym-979696"></a>

## UE::Insights::TimingProfiler::SFrameTrack::CreateThresholdPresetsWidget::__anon3f4c9aa71302

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SFrameTrack.cpp, строка 1890 · function

```
FReply UE::Insights::TimingProfiler::SFrameTrack::CreateThresholdPresetsWidget::__anon3f4c9aa71302()
```

Лямбда AST · строки 1890–1893

```
1889 Захват лямбды — [this]
1891 Вызывает SetThresholdsFPS(15.0, 20.0)
1892 Возвращает FReply::Handled()
```

<a id="sym-979697"></a>

## UE::Insights::TimingProfiler::SFrameTrack::CreateThresholdPresetsWidget::__anon3f4c9aa71402

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SFrameTrack.cpp, строка 1905 · function

```
FReply UE::Insights::TimingProfiler::SFrameTrack::CreateThresholdPresetsWidget::__anon3f4c9aa71402()
```

Лямбда AST · строки 1905–1908

```
1904 Захват лямбды — [this]
1906 Вызывает SetThresholdsFPS(20.0, 30.0)
1907 Возвращает FReply::Handled()
```

<a id="sym-979698"></a>

## UE::Insights::TimingProfiler::SFrameTrack::CreateThresholdPresetsWidget::__anon3f4c9aa71502

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SFrameTrack.cpp, строка 1920 · function

```
FReply UE::Insights::TimingProfiler::SFrameTrack::CreateThresholdPresetsWidget::__anon3f4c9aa71502()
```

Лямбда AST · строки 1920–1923

```
1919 Захват лямбды — [this]
1921 Вызывает SetThresholdsFPS(30.0, 60.0)
1922 Возвращает FReply::Handled()
```

<a id="sym-979699"></a>

## UE::Insights::TimingProfiler::SFrameTrack::CreateThresholdPresetsWidget::__anon3f4c9aa71602

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SFrameTrack.cpp, строка 1935 · function

```
FReply UE::Insights::TimingProfiler::SFrameTrack::CreateThresholdPresetsWidget::__anon3f4c9aa71602()
```

Лямбда AST · строки 1935–1938

```
1934 Захват лямбды — [this]
1936 Вызывает SetThresholdsFPS(60.0, 120.0)
1937 Возвращает FReply::Handled()
```

<a id="sym-979700"></a>

## UE::Insights::TimingProfiler::SFrameTrack::CreateSelectedFrameMenu

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SFrameTrack.cpp, строка 1944 · function

```
void UE::Insights::TimingProfiler::SFrameTrack::CreateSelectedFrameMenu(FMenuBuilder & MenuBuilder)
```

AST · строки 1944–1985

```
1946 Объявляет — FText SelectedFrameSectionName;
1947 Если (SelectedSample.IsValid())
1949   Записывает в SelectedFrameSectionName значение FText::Format(LOCTEXT("ContextMenu_Section_SelectedFrame_Fmt", "{0} {1}"), FFrameTrackDrawHelper::FrameTypeToText(SelectedSample.Series->GetFrameType()), FText::AsNumber(SelectedSample.Sample->LargestFrameIndex))
1953 Иначе
1955   Записывает в SelectedFrameSectionName значение LOCTEXT("ContextMenu_Section_NoFrameSelected", "No Frame Selected")
1957 Вызывает MenuBuilder.BeginSection("SelectedFrame", SelectedFrameSectionName)
1959 Объявляет — FUIAction Action_ScrollLogView ( FExecuteAction::CreateSP(this, &SFrameTrack::ContextMenu_ScrollLogView_Execute), FCanExecuteAction::CreateSP(this, &SFrameTrack::ContextMenu_ScrollLogView_CanExecute) );
1964 Объявляет — FText Label;
1965 Если (SelectedSample.IsValid())
1967   Объявляет — FText StartTimeText = FText::FromString(FormatTimeAuto(SelectedSample.Sample->LargestFrameStartTime, 2));
1968   Записывает в Label значение FText::Format(LOCTEXT("ContextMenu_ScrollLogView_Fmt", "Scroll Log View (\u2192 {0})"), StartTimeText)
1970 Иначе
1972   Записывает в Label значение LOCTEXT("ContextMenu_ScrollLogView", "Scroll Log View")
1974 Вызывает MenuBuilder.AddMenuEntry ( Label, LOCTEXT("ContextMenu_ScrollLogView_Desc", "Scrolls the Log View at the message with the closest timestamp to the start time of the selected frame."), FSlateIcon(FInsightsStyle::GetStyleSetName(), "Icons.LogView"), Action_ScrollLogView, NAME_None, EUserInterfaceActionType::Button )
1984 Вызывает MenuBuilder.EndSection()
```

<a id="sym-979701"></a>

## UE::Insights::TimingProfiler::SFrameTrack::ContextMenu_ShowFrameSeries_Execute

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SFrameTrack.cpp, строка 1989 · function

```
void UE::Insights::TimingProfiler::SFrameTrack::ContextMenu_ShowFrameSeries_Execute(ETraceFrameType FrameType)
```

AST · строки 1989–1996

```
1991 Объявляет — TSharedPtr<FFrameTrackSeries> Series = FindSeries(FrameType);
1992 Если (Series.IsValid())
1994   Вызывает Series->SetVisibility(!Series->IsVisible())
```

<a id="sym-979702"></a>

## UE::Insights::TimingProfiler::SFrameTrack::ContextMenu_ShowFrameSeries_CanExecute

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SFrameTrack.cpp, строка 2000 · function

```
bool UE::Insights::TimingProfiler::SFrameTrack::ContextMenu_ShowFrameSeries_CanExecute(ETraceFrameType FrameType) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 2000–2003

```
2002 Возвращает true
```

<a id="sym-979703"></a>

## UE::Insights::TimingProfiler::SFrameTrack::ContextMenu_ShowFrameSeries_IsChecked

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SFrameTrack.cpp, строка 2007 · function

```
bool UE::Insights::TimingProfiler::SFrameTrack::ContextMenu_ShowFrameSeries_IsChecked(ETraceFrameType FrameType) const
```

AST · строки 2007–2011

```
2009 Объявляет — TSharedPtr<FFrameTrackSeries> Series = FindSeries(FrameType);
2010 Возвращает Series.IsValid() ? Series->IsVisible() : false
```

<a id="sym-979704"></a>

## UE::Insights::TimingProfiler::SFrameTrack::ContextMenu_ShowFrameStats_Execute

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SFrameTrack.cpp, строка 2015 · function

```
void UE::Insights::TimingProfiler::SFrameTrack::ContextMenu_ShowFrameStats_Execute(ETraceFrameType FrameType,uint32 TimerId)
```

AST · строки 2015–2022

```
2017 Объявляет — TSharedPtr<FFrameTrackSeries> Series = FindFrameStatsSeries(FrameType, TimerId);
2018 Если (Series.IsValid())
2020   Вызывает Series->SetVisibility(!Series->IsVisible())
```

<a id="sym-979705"></a>

## UE::Insights::TimingProfiler::SFrameTrack::ContextMenu_ShowFrameStats_CanExecute

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SFrameTrack.cpp, строка 2026 · function

```
bool UE::Insights::TimingProfiler::SFrameTrack::ContextMenu_ShowFrameStats_CanExecute(ETraceFrameType FrameType,uint32 TimerId) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 2026–2029

```
2028 Возвращает true
```

<a id="sym-979706"></a>

## UE::Insights::TimingProfiler::SFrameTrack::ContextMenu_ShowFrameStats_IsChecked

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SFrameTrack.cpp, строка 2033 · function

```
bool UE::Insights::TimingProfiler::SFrameTrack::ContextMenu_ShowFrameStats_IsChecked(ETraceFrameType FrameType,uint32 TimerId) const
```

AST · строки 2033–2037

```
2035 Объявляет — TSharedPtr<FFrameTrackSeries> Series = FindFrameStatsSeries(FrameType, TimerId);
2036 Возвращает Series.IsValid() ? Series->IsVisible() : false
```

<a id="sym-979707"></a>

## UE::Insights::TimingProfiler::SFrameTrack::ContextMenu_AutoZoom_Execute

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SFrameTrack.cpp, строка 2041 · function

```
void UE::Insights::TimingProfiler::SFrameTrack::ContextMenu_AutoZoom_Execute()
```

AST · строки 2041–2049

```
2043 Записывает в bIsAutoZoomEnabled значение !bIsAutoZoomEnabled
2045 Если (bIsAutoZoomEnabled)
2047   Вызывает AutoZoom()
```

<a id="sym-979708"></a>

## UE::Insights::TimingProfiler::SFrameTrack::ContextMenu_AutoZoom_CanExecute

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SFrameTrack.cpp, строка 2053 · function

```
bool UE::Insights::TimingProfiler::SFrameTrack::ContextMenu_AutoZoom_CanExecute() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 2053–2056

```
2055 Возвращает true
```

<a id="sym-979709"></a>

## UE::Insights::TimingProfiler::SFrameTrack::ContextMenu_AutoZoom_IsChecked

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SFrameTrack.cpp, строка 2060 · function

```
bool UE::Insights::TimingProfiler::SFrameTrack::ContextMenu_AutoZoom_IsChecked() const
```

AST · строки 2060–2063

```
2062 Возвращает bIsAutoZoomEnabled
```

<a id="sym-979710"></a>

## UE::Insights::TimingProfiler::SFrameTrack::AutoZoom

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SFrameTrack.cpp, строка 2067 · function

```
void UE::Insights::TimingProfiler::SFrameTrack::AutoZoom()
```

AST · строки 2067–2112

```
2069 Объявляет — FAxisViewportInt32& ViewportX = Viewport.GetHorizontalAxisViewport();
2071 Записывает в AutoZoomViewportPos значение ViewportX.GetMinPos()
2072 Вызывает ViewportX.ScrollAtPos(AutoZoomViewportPos)
2074 Записывает в AutoZoomViewportSize значение ViewportX.GetSize()
2076 Если (AutoZoomViewportSize > 0.0f && ViewportX.GetMaxValue() - ViewportX.GetMinValue() > 0)
2079   Объявляет — float DX = ViewportX.GetMaxPos() - ViewportX.GetMinPos();
2082   Цикл с условием — while (DX < AutoZoomViewportSize)
2084     Объявляет — const float OldScale = ViewportX.GetScale();
2085     Вызывает ViewportX.RelativeZoomWithFixedOffset(+0.1f, 0.0f)
2086     Вызывает ViewportX.ScrollAtPos(AutoZoomViewportPos)
2087     Записывает в DX значение ViewportX.GetMaxPos() - ViewportX.GetMinPos()
2088     Если (OldScale == ViewportX.GetScale())
2090       Выходит из ближайшего цикла или switch — break;
2095   Цикл с условием — while (DX > AutoZoomViewportSize)
2097     Объявляет — const float OldScale = ViewportX.GetScale();
2098     Вызывает ViewportX.RelativeZoomWithFixedOffset(-0.1f, 0.0f)
2099     Вызывает ViewportX.ScrollAtPos(AutoZoomViewportPos)
2100     Записывает в DX значение ViewportX.GetMaxPos() - ViewportX.GetMinPos()
2101     Если (OldScale == ViewportX.GetScale())
2103       Выходит из ближайшего цикла или switch — break;
2108 Записывает в AutoZoomViewportScale значение ViewportX.GetScale()
2110 Вызывает UpdateHorizontalScrollBar()
2111 Записывает в bIsStateDirty значение true
```

<a id="sym-979711"></a>

## UE::Insights::TimingProfiler::SFrameTrack::ContextMenu_ZoomTimingViewOnFrameSelection_Execute

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SFrameTrack.cpp, строка 2116 · function

```
void UE::Insights::TimingProfiler::SFrameTrack::ContextMenu_ZoomTimingViewOnFrameSelection_Execute()
```

AST · строки 2116–2123

```
2118 Записывает в bZoomTimingViewOnFrameSelection значение !bZoomTimingViewOnFrameSelection
2121 Объявляет — FInsightsSettings& Settings = FInsightsManager::Get()->GetSettings();
2122 Вызывает Settings.SetAndSaveAutoZoomOnFrameSelection(bZoomTimingViewOnFrameSelection)
```

<a id="sym-979712"></a>

## UE::Insights::TimingProfiler::SFrameTrack::ContextMenu_ZoomTimingViewOnFrameSelection_CanExecute

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SFrameTrack.cpp, строка 2127 · function

```
bool UE::Insights::TimingProfiler::SFrameTrack::ContextMenu_ZoomTimingViewOnFrameSelection_CanExecute() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 2127–2130

```
2129 Возвращает true
```

<a id="sym-979713"></a>

## UE::Insights::TimingProfiler::SFrameTrack::ContextMenu_ZoomTimingViewOnFrameSelection_IsChecked

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SFrameTrack.cpp, строка 2134 · function

```
bool UE::Insights::TimingProfiler::SFrameTrack::ContextMenu_ZoomTimingViewOnFrameSelection_IsChecked() const
```

AST · строки 2134–2137

```
2136 Возвращает bZoomTimingViewOnFrameSelection
```

<a id="sym-979714"></a>

## UE::Insights::TimingProfiler::SFrameTrack::ContextMenu_ScrollLogView_Execute

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SFrameTrack.cpp, строка 2141 · function

```
void UE::Insights::TimingProfiler::SFrameTrack::ContextMenu_ScrollLogView_Execute()
```

AST · строки 2141–2161

```
2143 Если (!SelectedSample.IsValid())
2145   Завершает вызов без значения
2148 Объявляет — TSharedPtr<STimingProfilerWindow> TimingWindow = FTimingProfilerManager::Get()->GetProfilerWindow();
2149 Если (!TimingWindow.IsValid())
2151   Завершает вызов без значения
2154 Объявляет — TSharedPtr<SLogView> LogView = TimingWindow->GetLogView();
2155 Если (!LogView.IsValid())
2157   Завершает вызов без значения
2160 Вызывает LogView->SelectLogMessageByClosestTime(SelectedSample.Sample->LargestFrameStartTime)
```

<a id="sym-979715"></a>

## UE::Insights::TimingProfiler::SFrameTrack::ContextMenu_ScrollLogView_CanExecute

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SFrameTrack.cpp, строка 2165 · function

```
bool UE::Insights::TimingProfiler::SFrameTrack::ContextMenu_ScrollLogView_CanExecute() const
```

AST · строки 2165–2185

```
2167 Если (!SelectedSample.IsValid())
2169   Возвращает false
2172 Объявляет — TSharedPtr<STimingProfilerWindow> TimingWindow = FTimingProfilerManager::Get()->GetProfilerWindow();
2173 Если (!TimingWindow.IsValid())
2175   Возвращает false
2178 Объявляет — TSharedPtr<SLogView> LogView = TimingWindow->GetLogView();
2179 Если (!LogView.IsValid())
2181   Возвращает false
2184 Возвращает true
```

<a id="sym-979716"></a>

## UE::Insights::TimingProfiler::SFrameTrack::BindCommands

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SFrameTrack.cpp, строка 2189 · function

```
void UE::Insights::TimingProfiler::SFrameTrack::BindCommands()
```

AST · строки 2189–2191

```
2190 Пустое тело функции.
```

<a id="sym-979717"></a>

## UE::Insights::TimingProfiler::SFrameTrack::HorizontalScrollBar_OnUserScrolled

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SFrameTrack.cpp, строка 2195 · function

```
void UE::Insights::TimingProfiler::SFrameTrack::HorizontalScrollBar_OnUserScrolled(float ScrollOffset)
```

AST · строки 2195–2199

```
2197 Вызывает Viewport.GetHorizontalAxisViewport().OnUserScrolled(HorizontalScrollBar, ScrollOffset)
2198 Записывает в bIsStateDirty значение true
```

<a id="sym-979718"></a>

## UE::Insights::TimingProfiler::SFrameTrack::UpdateHorizontalScrollBar

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SFrameTrack.cpp, строка 2203 · function

```
void UE::Insights::TimingProfiler::SFrameTrack::UpdateHorizontalScrollBar()
```

AST · строки 2203–2206

```
2205 Вызывает Viewport.GetHorizontalAxisViewport().UpdateScrollBar(HorizontalScrollBar)
```

<a id="sym-979719"></a>

## UE::Insights::TimingProfiler::SFrameTrack::HasFrameStatSeries

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SFrameTrack.cpp, строка 2210 · function

```
bool UE::Insights::TimingProfiler::SFrameTrack::HasFrameStatSeries(ETraceFrameType FrameType,uint32 TimerId) const
```

AST · строки 2210–2220

```
2212 Объявляет — const TSharedPtr<FFrameTrackSeries>* ExistingSeries = AllSeries.FindByPredicate([FrameType, TimerId](TSharedPtr<FFrameTrackSeries> Series) { return Series->Is<FTimerFrameStatsTrackSeries>() && Series->As<FTimerFrameStatsTrackSeries>().GetFrameType() == FrameType && Series->As<FTimerFrameStatsTrackSeries>().GetTimerId() == TimerId; });
2219 Возвращает ExistingSeries != nullptr
```

<a id="sym-979720"></a>

## UE::Insights::TimingProfiler::SFrameTrack::HasFrameStatSeries::__anon3f4c9aa71702

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SFrameTrack.cpp, строка 2213 · function

```
UE::Insights::TimingProfiler::SFrameTrack::HasFrameStatSeries::__anon3f4c9aa71702(TSharedPtr<FFrameTrackSeries> Series)
```

Лямбда AST · строки 2213–2217

```
2212 Захват лямбды — [FrameType, TimerId]
2214 Возвращает Series->Is<FTimerFrameStatsTrackSeries>() && Series->As<FTimerFrameStatsTrackSeries>().GetFrameType() == FrameType && Series->As<FTimerFrameStatsTrackSeries>().GetTimerId() == TimerId
```

<a id="sym-979721"></a>

## UE::Insights::TimingProfiler::SFrameTrack::AddTimerFrameStatSeries

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SFrameTrack.cpp, строка 2224 · function

```
FTimerFrameStatsTrackSeries & UE::Insights::TimingProfiler::SFrameTrack::AddTimerFrameStatSeries(ETraceFrameType FrameType,uint32 TimerId,FLinearColor Color,FText Name)
```

Границы Ctags · строки 2224–2240

```
2226 Объявляет — TSharedPtr<FFrameTrackSeries> ExistingSeries = FindFrameStatsSeries(FrameType, TimerId);
2228 Если (ExistingSeries.IsValid())
2230   Возвращает ExistingSeries->As<FTimerFrameStatsTrackSeries>()
2232 Объявляет — TSharedRef<FTimerFrameStatsTrackSeries> SeriesRef = MakeShared<FTimerFrameStatsTrackSeries>(FrameType, TimerId);
2233 Вызывает SeriesRef->SetColor(Color)
2234 Вызывает SeriesRef->SetName(Name)
2235 Вызывает AllSeries.Add(SeriesRef)
2237 Записывает в bIsStateDirty значение true
2239 Возвращает *SeriesRef
```

<a id="sym-979722"></a>

## UE::Insights::TimingProfiler::SFrameTrack::RemoveTimerFrameStatSeries

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SFrameTrack.cpp, строка 2244 · function

```
bool UE::Insights::TimingProfiler::SFrameTrack::RemoveTimerFrameStatSeries(ETraceFrameType FrameType,uint32 TimerId)
```

AST · строки 2244–2258

```
2246 Объявляет — int32 NumRemoved = AllSeries.RemoveAll([FrameType, TimerId](TSharedPtr<FFrameTrackSeries> Series) { return Series->Is<FTimerFrameStatsTrackSeries>() && Series->As<FTimerFrameStatsTrackSeries>().GetFrameType() == FrameType && Series->As<FTimerFrameStatsTrackSeries>().GetTimerId() == TimerId; });
2253 Вызывает ensure(NumRemoved == 1)
2255 Записывает в bIsStateDirty значение true
2257 Возвращает NumRemoved >= 1
```

<a id="sym-979723"></a>

## UE::Insights::TimingProfiler::SFrameTrack::RemoveTimerFrameStatSeries::__anon3f4c9aa71802

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SFrameTrack.cpp, строка 2247 · function

```
UE::Insights::TimingProfiler::SFrameTrack::RemoveTimerFrameStatSeries::__anon3f4c9aa71802(TSharedPtr<FFrameTrackSeries> Series)
```

Лямбда AST · строки 2247–2251

```
2246 Захват лямбды — [FrameType, TimerId]
2248 Возвращает Series->Is<FTimerFrameStatsTrackSeries>() && Series->As<FTimerFrameStatsTrackSeries>().GetFrameType() == FrameType && Series->As<FTimerFrameStatsTrackSeries>().GetTimerId() == TimerId
```

<a id="sym-979724"></a>

## UE::Insights::TimingProfiler::SFrameTrack::HasAnySeriesForTimer

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SFrameTrack.cpp, строка 2262 · function

```
bool UE::Insights::TimingProfiler::SFrameTrack::HasAnySeriesForTimer(uint32 TimerId) const
```

AST · строки 2262–2276

```
2264 Перебор — for (const TSharedPtr<FFrameTrackSeries>& Series : AllSeries)
2266   Если (Series->Is<FTimerFrameStatsTrackSeries>())
2268     Если (Series->As<FTimerFrameStatsTrackSeries>().GetTimerId() == TimerId)
2270       Возвращает true
2275 Возвращает false
```

<a id="sym-979725"></a>

## UE::Insights::TimingProfiler::SFrameTrack::GetNumSeriesForTimer

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SFrameTrack.cpp, строка 2280 · function

```
uint32 UE::Insights::TimingProfiler::SFrameTrack::GetNumSeriesForTimer(uint32 TimerId) const
```

AST · строки 2280–2296

```
2282 Объявляет — uint32 NumSeries = 0;
2284 Перебор — for (const TSharedPtr<FFrameTrackSeries>& Series : AllSeries)
2286   Если (Series->Is<FTimerFrameStatsTrackSeries>())
2288     Если (Series->As<FTimerFrameStatsTrackSeries>().GetTimerId() == TimerId)
2290       Операция — ++NumSeries
2295 Возвращает NumSeries
```

<a id="sym-979726"></a>

## UE::Insights::TimingProfiler::SFrameTrack::GetTimingView

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SFrameTrack.cpp, строка 2300 · function

```
TSharedPtr<STimingView> UE::Insights::TimingProfiler::SFrameTrack::GetTimingView() const
```

AST · строки 2300–2304

```
2302 Объявляет — TSharedPtr<STimingProfilerWindow> Window = FTimingProfilerManager::Get()->GetProfilerWindow();
2303 Возвращает Window.IsValid() ? Window->GetTimingView() : nullptr
```

<a id="sym-979727"></a>

## UE::Insights::TimingProfiler::FFrameTrackSampleRef::FFrameTrackSampleRef

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SFrameTrack.h, строка 37 · function

```
UE::Insights::TimingProfiler::FFrameTrackSampleRef::FFrameTrackSampleRef()
```

AST · строки 37–40

```
38 Инициализирует — : Series(), Sample()
39 Пустое тело функции.
```

<a id="sym-979728"></a>

## UE::Insights::TimingProfiler::FFrameTrackSampleRef::FFrameTrackSampleRef

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SFrameTrack.h, строка 42 · function

```
UE::Insights::TimingProfiler::FFrameTrackSampleRef::FFrameTrackSampleRef(TSharedPtr<FFrameTrackSeries> InSeries,TSharedPtr<FFrameTrackSample> InSample)
```

AST · строки 42–45

```
43 Инициализирует — : Series(InSeries), Sample(InSample)
44 Пустое тело функции.
```

<a id="sym-979729"></a>

## UE::Insights::TimingProfiler::FFrameTrackSampleRef::FFrameTrackSampleRef

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SFrameTrack.h, строка 47 · function

```
UE::Insights::TimingProfiler::FFrameTrackSampleRef::FFrameTrackSampleRef(const FFrameTrackSampleRef & Other)
```

AST · строки 47–50

```
48 Инициализирует — : Series(Other.Series), Sample(Other.Sample)
49 Пустое тело функции.
```

<a id="sym-979730"></a>

## UE::Insights::TimingProfiler::FFrameTrackSampleRef::operator =

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SFrameTrack.h, строка 52 · function

```
FFrameTrackSampleRef & UE::Insights::TimingProfiler::FFrameTrackSampleRef::operator =(const FFrameTrackSampleRef & Other)
```

Границы Ctags · строки 52–57

```
54 Записывает в Series значение Other.Series
55 Записывает в Sample значение Other.Sample
56 Возвращает *this
```

<a id="sym-979731"></a>

## UE::Insights::TimingProfiler::FFrameTrackSampleRef::Reset

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SFrameTrack.h, строка 59 · function

```
void UE::Insights::TimingProfiler::FFrameTrackSampleRef::Reset()
```

AST · строки 59–63

```
61 Вызывает Series.Reset()
62 Вызывает Sample.Reset()
```

<a id="sym-979732"></a>

## UE::Insights::TimingProfiler::FFrameTrackSampleRef::IsValid

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SFrameTrack.h, строка 65 · function

```
bool UE::Insights::TimingProfiler::FFrameTrackSampleRef::IsValid() const
```

AST · строки 65–68

```
67 Возвращает Series.IsValid() && Sample.IsValid()
```

<a id="sym-979733"></a>

## UE::Insights::TimingProfiler::FFrameTrackSampleRef::Equals

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SFrameTrack.h, строка 70 · function

```
bool UE::Insights::TimingProfiler::FFrameTrackSampleRef::Equals(const FFrameTrackSampleRef & Other) const
```

AST · строки 70–74

```
72 Возвращает Series == Other.Series && ((Sample == Other.Sample) || (Sample.IsValid() && Other.Sample.IsValid() && Sample->Equals(*Other.Sample)))
```

<a id="sym-979734"></a>

## UE::Insights::TimingProfiler::FFrameTrackSampleRef::AreEquals

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SFrameTrack.h, строка 76 · function

```
bool UE::Insights::TimingProfiler::FFrameTrackSampleRef::AreEquals(const FFrameTrackSampleRef & A,const FFrameTrackSampleRef & B)
```

Возвращает результат A.Equals с аргументами B. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 76–79

```
78 Возвращает A.Equals(B)
```

<a id="sym-979735"></a>

## UE::Insights::TimingProfiler::SFrameTrack::SFrameTrack

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SFrameTrack.h, строка 101 · prototype

```
UE::Insights::TimingProfiler::SFrameTrack::SFrameTrack()
```

[Разбор связанной реализации](symbols-0980.md#sym-979645)

Комментарий исходника

```
Default constructor.
```

<a id="sym-979736"></a>

## UE::Insights::TimingProfiler::SFrameTrack::~SFrameTrack

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SFrameTrack.h, строка 104 · prototype

```
UE::Insights::TimingProfiler::SFrameTrack::~SFrameTrack()
```

[Разбор связанной реализации](symbols-0980.md#sym-979646)

Комментарий исходника

```
Virtual destructor.
```

<a id="sym-979737"></a>

## UE::Insights::TimingProfiler::SFrameTrack::Reset

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SFrameTrack.h, строка 107 · prototype

```
void UE::Insights::TimingProfiler::SFrameTrack::Reset()
```

[Разбор связанной реализации](symbols-0980.md#sym-979647)

Комментарий исходника

```
Resets internal widget's data to the default one.
```

<a id="sym-979738"></a>

## UE::Insights::TimingProfiler::SFrameTrack::SLATE_BEGIN_ARGS

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SFrameTrack.h, строка 109 · function

```
UE::Insights::TimingProfiler::SFrameTrack::SLATE_BEGIN_ARGS(SFrameTrack)
```

Выполняет присваивание _Clipping из EWidgetClipping::ClipToBounds. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 109–112

```
111 Записывает в _Clipping значение EWidgetClipping::ClipToBounds
```

<a id="sym-979739"></a>

## UE::Insights::TimingProfiler::SFrameTrack::SLATE_END_ARGS

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SFrameTrack.h, строка 113 · prototype

```
UE::Insights::TimingProfiler::SFrameTrack::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-979740"></a>

## UE::Insights::TimingProfiler::SFrameTrack::Tick

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SFrameTrack.h, строка 127 · prototype

```
void UE::Insights::TimingProfiler::SFrameTrack::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-0980.md#sym-979654)

Комментарий исходника

```
Ticks this widget. Override in derived classes, but always call the parent implementation.
@param  AllottedGeometry The space allotted for this widget
@param  InCurrentTime  Current absolute real time
@param  InDeltaTime  Real time passed since last tick
```

<a id="sym-979741"></a>

## UE::Insights::TimingProfiler::SFrameTrack::OnPaint

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SFrameTrack.h, строка 129 · prototype

```
int32 UE::Insights::TimingProfiler::SFrameTrack::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

[Разбор связанной реализации](symbols-0980.md#sym-979666)

<a id="sym-979742"></a>

## UE::Insights::TimingProfiler::SFrameTrack::OnMouseButtonDown

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SFrameTrack.h, строка 131 · prototype

```
FReply UE::Insights::TimingProfiler::SFrameTrack::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0980.md#sym-979669)

<a id="sym-979743"></a>

## UE::Insights::TimingProfiler::SFrameTrack::OnMouseButtonUp

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SFrameTrack.h, строка 132 · prototype

```
FReply UE::Insights::TimingProfiler::SFrameTrack::OnMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0980.md#sym-979670)

<a id="sym-979744"></a>

## UE::Insights::TimingProfiler::SFrameTrack::OnMouseMove

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SFrameTrack.h, строка 133 · prototype

```
FReply UE::Insights::TimingProfiler::SFrameTrack::OnMouseMove(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0980.md#sym-979671)

<a id="sym-979745"></a>

## UE::Insights::TimingProfiler::SFrameTrack::OnMouseEnter

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SFrameTrack.h, строка 134 · prototype

```
void UE::Insights::TimingProfiler::SFrameTrack::OnMouseEnter(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0980.md#sym-979672)

<a id="sym-979746"></a>

## UE::Insights::TimingProfiler::SFrameTrack::OnMouseLeave

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SFrameTrack.h, строка 135 · prototype

```
void UE::Insights::TimingProfiler::SFrameTrack::OnMouseLeave(const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0980.md#sym-979673)

<a id="sym-979747"></a>

## UE::Insights::TimingProfiler::SFrameTrack::OnMouseWheel

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SFrameTrack.h, строка 136 · prototype

```
FReply UE::Insights::TimingProfiler::SFrameTrack::OnMouseWheel(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0980.md#sym-979674)

<a id="sym-979748"></a>

## UE::Insights::TimingProfiler::SFrameTrack::OnMouseButtonDoubleClick

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SFrameTrack.h, строка 137 · prototype

```
FReply UE::Insights::TimingProfiler::SFrameTrack::OnMouseButtonDoubleClick(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0980.md#sym-979676)

<a id="sym-979749"></a>

## UE::Insights::TimingProfiler::SFrameTrack::OnCursorQuery

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SFrameTrack.h, строка 139 · prototype

```
FCursorReply UE::Insights::TimingProfiler::SFrameTrack::OnCursorQuery(const FGeometry & MyGeometry,const FPointerEvent & CursorEvent) const
```

[Разбор связанной реализации](symbols-0980.md#sym-979677)

<a id="sym-979750"></a>

## UE::Insights::TimingProfiler::SFrameTrack::HasFrameStatSeries

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SFrameTrack.h, строка 141 · prototype

```
bool UE::Insights::TimingProfiler::SFrameTrack::HasFrameStatSeries(ETraceFrameType FrameType,uint32 TimerId) const
```

[Разбор связанной реализации](symbols-0980.md#sym-979719)

<a id="sym-979751"></a>

## UE::Insights::TimingProfiler::SFrameTrack::AddTimerFrameStatSeries

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SFrameTrack.h, строка 142 · prototype

```
FTimerFrameStatsTrackSeries & UE::Insights::TimingProfiler::SFrameTrack::AddTimerFrameStatSeries(ETraceFrameType FrameType,uint32 TimerId,FLinearColor Color,FText Name)
```

[Разбор связанной реализации](symbols-0980.md#sym-979721)

<a id="sym-979752"></a>

## UE::Insights::TimingProfiler::SFrameTrack::RemoveTimerFrameStatSeries

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SFrameTrack.h, строка 143 · prototype

```
bool UE::Insights::TimingProfiler::SFrameTrack::RemoveTimerFrameStatSeries(ETraceFrameType FrameType,uint32 TimerId)
```

[Разбор связанной реализации](symbols-0980.md#sym-979722)

<a id="sym-979753"></a>

## UE::Insights::TimingProfiler::SFrameTrack::HasAnySeriesForTimer

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SFrameTrack.h, строка 145 · prototype

```
bool UE::Insights::TimingProfiler::SFrameTrack::HasAnySeriesForTimer(uint32 TimerId) const
```

[Разбор связанной реализации](symbols-0980.md#sym-979724)

<a id="sym-979754"></a>

## UE::Insights::TimingProfiler::SFrameTrack::GetNumSeriesForTimer

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SFrameTrack.h, строка 146 · prototype

```
uint32 UE::Insights::TimingProfiler::SFrameTrack::GetNumSeriesForTimer(uint32 TimerId) const
```

[Разбор связанной реализации](symbols-0980.md#sym-979725)

<a id="sym-979755"></a>

## UE::Insights::TimingProfiler::SFrameTrack::GetSeries

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SFrameTrack.h, строка 147 · function

```
TArray<TSharedPtr<FFrameTrackSeries>> & UE::Insights::TimingProfiler::SFrameTrack::GetSeries()
```

Границы Ctags · строки 147–147

```
147 Возвращает AllSeries
```

<a id="sym-979756"></a>

## UE::Insights::TimingProfiler::SFrameTrack::FindOrAddSeries

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SFrameTrack.h, строка 150 · prototype

```
TSharedRef<FFrameTrackSeries> UE::Insights::TimingProfiler::SFrameTrack::FindOrAddSeries(ETraceFrameType FrameType)
```

[Разбор связанной реализации](symbols-0980.md#sym-979655)

<a id="sym-979757"></a>

## UE::Insights::TimingProfiler::SFrameTrack::FindSeries

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SFrameTrack.h, строка 151 · prototype

```
TSharedPtr<FFrameTrackSeries> UE::Insights::TimingProfiler::SFrameTrack::FindSeries(ETraceFrameType FrameType) const
```

[Разбор связанной реализации](symbols-0980.md#sym-979657)

<a id="sym-979758"></a>

## UE::Insights::TimingProfiler::SFrameTrack::FindFrameStatsSeries

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SFrameTrack.h, строка 152 · prototype

```
TSharedPtr<FFrameTrackSeries> UE::Insights::TimingProfiler::SFrameTrack::FindFrameStatsSeries(ETraceFrameType FrameType,uint32 TimerId) const
```

[Разбор связанной реализации](symbols-0980.md#sym-979659)

<a id="sym-979759"></a>

## UE::Insights::TimingProfiler::SFrameTrack::UpdateState

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SFrameTrack.h, строка 153 · prototype

```
void UE::Insights::TimingProfiler::SFrameTrack::UpdateState()
```

[Разбор связанной реализации](symbols-0980.md#sym-979661)

<a id="sym-979760"></a>

## UE::Insights::TimingProfiler::SFrameTrack::DrawHorizontalAxisGrid

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SFrameTrack.h, строка 155 · prototype

```
void UE::Insights::TimingProfiler::SFrameTrack::DrawHorizontalAxisGrid(FDrawContext & DrawContext,const FSlateBrush * Brush,const FSlateFontInfo & Font,bool bDrawBackgroundLayer) const
```

[Разбор связанной реализации](symbols-0980.md#sym-979668)

<a id="sym-979761"></a>

## UE::Insights::TimingProfiler::SFrameTrack::DrawVerticalAxisGrid

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SFrameTrack.h, строка 156 · prototype

```
void UE::Insights::TimingProfiler::SFrameTrack::DrawVerticalAxisGrid(FDrawContext & DrawContext,const FSlateBrush * Brush,const FSlateFontInfo & Font) const
```

[Разбор связанной реализации](symbols-0980.md#sym-979667)

<a id="sym-979762"></a>

## UE::Insights::TimingProfiler::SFrameTrack::GetSampleAtMousePosition

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SFrameTrack.h, строка 158 · prototype

```
FFrameTrackSampleRef UE::Insights::TimingProfiler::SFrameTrack::GetSampleAtMousePosition(double X,double Y)
```

[Разбор связанной реализации](symbols-0980.md#sym-979664)

<a id="sym-979763"></a>

## UE::Insights::TimingProfiler::SFrameTrack::SelectFrameAtMousePosition

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SFrameTrack.h, строка 159 · prototype

```
void UE::Insights::TimingProfiler::SFrameTrack::SelectFrameAtMousePosition(double X,double Y,bool JoinCurrentSelection)
```

[Разбор связанной реализации](symbols-0980.md#sym-979665)

<a id="sym-979764"></a>

## UE::Insights::TimingProfiler::SFrameTrack::ShowContextMenu

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SFrameTrack.h, строка 161 · prototype

```
void UE::Insights::TimingProfiler::SFrameTrack::ShowContextMenu(const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0980.md#sym-979678)

<a id="sym-979765"></a>

## UE::Insights::TimingProfiler::SFrameTrack::CreateThresholdsMenu

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SFrameTrack.h, строка 162 · prototype

```
void UE::Insights::TimingProfiler::SFrameTrack::CreateThresholdsMenu(FMenuBuilder & MenuBuilder)
```

[Разбор связанной реализации](symbols-0980.md#sym-979680)

<a id="sym-979766"></a>

## UE::Insights::TimingProfiler::SFrameTrack::CreateUpperThresholdWidget

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SFrameTrack.h, строка 163 · prototype

```
TSharedRef<SWidget> UE::Insights::TimingProfiler::SFrameTrack::CreateUpperThresholdWidget()
```

[Разбор связанной реализации](symbols-0980.md#sym-979685)

<a id="sym-979767"></a>

## UE::Insights::TimingProfiler::SFrameTrack::CreateLowerThresholdWidget

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SFrameTrack.h, строка 164 · prototype

```
TSharedRef<SWidget> UE::Insights::TimingProfiler::SFrameTrack::CreateLowerThresholdWidget()
```

[Разбор связанной реализации](symbols-0980.md#sym-979689)

<a id="sym-979768"></a>

## UE::Insights::TimingProfiler::SFrameTrack::SaveThresholds

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SFrameTrack.h, строка 165 · prototype

```
void UE::Insights::TimingProfiler::SFrameTrack::SaveThresholds()
```

[Разбор связанной реализации](symbols-0980.md#sym-979693)

<a id="sym-979769"></a>

## UE::Insights::TimingProfiler::SFrameTrack::SetThresholdsFPS

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SFrameTrack.h, строка 166 · prototype

```
void UE::Insights::TimingProfiler::SFrameTrack::SetThresholdsFPS(double InUpperThresholdFPS,double InLowerThresholdFPS)
```

[Разбор связанной реализации](symbols-0980.md#sym-979694)

<a id="sym-979770"></a>

## UE::Insights::TimingProfiler::SFrameTrack::CreateThresholdPresetsWidget

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SFrameTrack.h, строка 167 · prototype

```
TSharedRef<SWidget> UE::Insights::TimingProfiler::SFrameTrack::CreateThresholdPresetsWidget()
```

[Разбор связанной реализации](symbols-0980.md#sym-979695)

<a id="sym-979771"></a>

## UE::Insights::TimingProfiler::SFrameTrack::CreateSelectedFrameMenu

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SFrameTrack.h, строка 168 · prototype

```
void UE::Insights::TimingProfiler::SFrameTrack::CreateSelectedFrameMenu(FMenuBuilder & MenuBuilder)
```

[Разбор связанной реализации](symbols-0980.md#sym-979700)

<a id="sym-979772"></a>

## UE::Insights::TimingProfiler::SFrameTrack::ContextMenu_ShowFrameSeries_Execute

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SFrameTrack.h, строка 170 · prototype

```
void UE::Insights::TimingProfiler::SFrameTrack::ContextMenu_ShowFrameSeries_Execute(ETraceFrameType FrameType)
```

[Разбор связанной реализации](symbols-0980.md#sym-979701)

<a id="sym-979773"></a>

## UE::Insights::TimingProfiler::SFrameTrack::ContextMenu_ShowFrameSeries_CanExecute

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SFrameTrack.h, строка 171 · prototype

```
bool UE::Insights::TimingProfiler::SFrameTrack::ContextMenu_ShowFrameSeries_CanExecute(ETraceFrameType FrameType) const
```

[Разбор связанной реализации](symbols-0980.md#sym-979702)

<a id="sym-979774"></a>

## UE::Insights::TimingProfiler::SFrameTrack::ContextMenu_ShowFrameSeries_IsChecked

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SFrameTrack.h, строка 172 · prototype

```
bool UE::Insights::TimingProfiler::SFrameTrack::ContextMenu_ShowFrameSeries_IsChecked(ETraceFrameType FrameType) const
```

[Разбор связанной реализации](symbols-0980.md#sym-979703)

<a id="sym-979775"></a>

## UE::Insights::TimingProfiler::SFrameTrack::ContextMenu_ShowFrameStats_Execute

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SFrameTrack.h, строка 174 · prototype

```
void UE::Insights::TimingProfiler::SFrameTrack::ContextMenu_ShowFrameStats_Execute(ETraceFrameType FrameType,uint32 TimerId)
```

[Разбор связанной реализации](symbols-0980.md#sym-979704)

<a id="sym-979776"></a>

## UE::Insights::TimingProfiler::SFrameTrack::ContextMenu_ShowFrameStats_CanExecute

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SFrameTrack.h, строка 175 · prototype

```
bool UE::Insights::TimingProfiler::SFrameTrack::ContextMenu_ShowFrameStats_CanExecute(ETraceFrameType FrameType,uint32 TimerId) const
```

[Разбор связанной реализации](symbols-0980.md#sym-979705)

<a id="sym-979777"></a>

## UE::Insights::TimingProfiler::SFrameTrack::ContextMenu_ShowFrameStats_IsChecked

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SFrameTrack.h, строка 176 · prototype

```
bool UE::Insights::TimingProfiler::SFrameTrack::ContextMenu_ShowFrameStats_IsChecked(ETraceFrameType FrameType,uint32 TimerId) const
```

[Разбор связанной реализации](symbols-0980.md#sym-979706)

<a id="sym-979778"></a>

## UE::Insights::TimingProfiler::SFrameTrack::ContextMenu_AutoZoom_Execute

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SFrameTrack.h, строка 178 · prototype

```
void UE::Insights::TimingProfiler::SFrameTrack::ContextMenu_AutoZoom_Execute()
```

[Разбор связанной реализации](symbols-0980.md#sym-979707)

<a id="sym-979779"></a>

## UE::Insights::TimingProfiler::SFrameTrack::ContextMenu_AutoZoom_CanExecute

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SFrameTrack.h, строка 179 · prototype

```
bool UE::Insights::TimingProfiler::SFrameTrack::ContextMenu_AutoZoom_CanExecute() const
```

[Разбор связанной реализации](symbols-0980.md#sym-979708)

<a id="sym-979780"></a>

## UE::Insights::TimingProfiler::SFrameTrack::ContextMenu_AutoZoom_IsChecked

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SFrameTrack.h, строка 180 · prototype

```
bool UE::Insights::TimingProfiler::SFrameTrack::ContextMenu_AutoZoom_IsChecked() const
```

[Разбор связанной реализации](symbols-0980.md#sym-979709)

<a id="sym-979781"></a>

## UE::Insights::TimingProfiler::SFrameTrack::AutoZoom

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SFrameTrack.h, строка 181 · prototype

```
void UE::Insights::TimingProfiler::SFrameTrack::AutoZoom()
```

[Разбор связанной реализации](symbols-0980.md#sym-979710)

<a id="sym-979782"></a>

## UE::Insights::TimingProfiler::SFrameTrack::ContextMenu_ZoomTimingViewOnFrameSelection_Execute

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SFrameTrack.h, строка 183 · prototype

```
void UE::Insights::TimingProfiler::SFrameTrack::ContextMenu_ZoomTimingViewOnFrameSelection_Execute()
```

[Разбор связанной реализации](symbols-0980.md#sym-979711)

<a id="sym-979783"></a>

## UE::Insights::TimingProfiler::SFrameTrack::ContextMenu_ZoomTimingViewOnFrameSelection_CanExecute

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SFrameTrack.h, строка 184 · prototype

```
bool UE::Insights::TimingProfiler::SFrameTrack::ContextMenu_ZoomTimingViewOnFrameSelection_CanExecute() const
```

[Разбор связанной реализации](symbols-0980.md#sym-979712)

<a id="sym-979784"></a>

## UE::Insights::TimingProfiler::SFrameTrack::ContextMenu_ZoomTimingViewOnFrameSelection_IsChecked

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SFrameTrack.h, строка 185 · prototype

```
bool UE::Insights::TimingProfiler::SFrameTrack::ContextMenu_ZoomTimingViewOnFrameSelection_IsChecked() const
```

[Разбор связанной реализации](symbols-0980.md#sym-979713)

<a id="sym-979785"></a>

## UE::Insights::TimingProfiler::SFrameTrack::ContextMenu_ScrollLogView_Execute

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SFrameTrack.h, строка 187 · prototype

```
void UE::Insights::TimingProfiler::SFrameTrack::ContextMenu_ScrollLogView_Execute()
```

[Разбор связанной реализации](symbols-0980.md#sym-979714)

<a id="sym-979786"></a>

## UE::Insights::TimingProfiler::SFrameTrack::ContextMenu_ScrollLogView_CanExecute

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SFrameTrack.h, строка 188 · prototype

```
bool UE::Insights::TimingProfiler::SFrameTrack::ContextMenu_ScrollLogView_CanExecute() const
```

[Разбор связанной реализации](symbols-0980.md#sym-979715)

<a id="sym-979787"></a>

## UE::Insights::TimingProfiler::SFrameTrack::BindCommands

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SFrameTrack.h, строка 191 · prototype

```
void UE::Insights::TimingProfiler::SFrameTrack::BindCommands()
```

[Разбор связанной реализации](symbols-0980.md#sym-979716)

Комментарий исходника

```
Binds our UI commands to delegates.
```

<a id="sym-979788"></a>

## UE::Insights::TimingProfiler::SFrameTrack::HorizontalScrollBar_OnUserScrolled

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SFrameTrack.h, строка 197 · prototype

```
void UE::Insights::TimingProfiler::SFrameTrack::HorizontalScrollBar_OnUserScrolled(float ScrollOffset)
```

[Разбор связанной реализации](symbols-0980.md#sym-979717)

Комментарий исходника

```
Called when the user scrolls the horizontal scrollbar.
@param ScrollOffset Scroll offset as a fraction between 0 and 1.
```

<a id="sym-979789"></a>

## UE::Insights::TimingProfiler::SFrameTrack::UpdateHorizontalScrollBar

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SFrameTrack.h, строка 198 · prototype

```
void UE::Insights::TimingProfiler::SFrameTrack::UpdateHorizontalScrollBar()
```

[Разбор связанной реализации](symbols-0980.md#sym-979718)

<a id="sym-979790"></a>

## UE::Insights::TimingProfiler::SFrameTrack::ZoomHorizontally

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SFrameTrack.h, строка 200 · prototype

```
void UE::Insights::TimingProfiler::SFrameTrack::ZoomHorizontally(const float Delta,const float X)
```

[Разбор связанной реализации](symbols-0980.md#sym-979675)

<a id="sym-979791"></a>

## UE::Insights::TimingProfiler::SFrameTrack::GetTimingView

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SFrameTrack.h, строка 202 · prototype

```
TSharedPtr<STimingView> UE::Insights::TimingProfiler::SFrameTrack::GetTimingView() const
```

[Разбор связанной реализации](symbols-0980.md#sym-979726)

<a id="sym-979792"></a>

## UE::Insights::TimingProfiler::SFrameTrack::RegisterTimingViewCallbacks

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SFrameTrack.h, строка 203 · prototype

```
void UE::Insights::TimingProfiler::SFrameTrack::RegisterTimingViewCallbacks()
```

[Разбор связанной реализации](symbols-0980.md#sym-979650)

<a id="sym-979793"></a>

## UE::Insights::TimingProfiler::SFrameTrack::UnregisterTimingViewCallbacks

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SFrameTrack.h, строка 204 · prototype

```
void UE::Insights::TimingProfiler::SFrameTrack::UnregisterTimingViewCallbacks()
```

[Разбор связанной реализации](symbols-0980.md#sym-979653)

<a id="sym-979794"></a>

## UE::Insights::TimingProfiler::SFrameTrack::RefreshAnnotationStore

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SFrameTrack.h, строка 301 · prototype

```
void UE::Insights::TimingProfiler::SFrameTrack::RefreshAnnotationStore()
```

[Разбор связанной реализации](symbols-0980.md#sym-979649)

Комментарий исходника

```
Refreshes AnnotationStoreWeak from the current session's store. Invoked on subscribe
 (catches the already-active session) and on the extender's broadcast (catches later
 session begin or store-sharing swaps).
```

<a id="sym-979795"></a>

## UE::Insights::TimingProfiler::SGoToFrameDialog::Construct

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SGoToFrameDialog.cpp, строка 29 · function

```
void UE::Insights::TimingProfiler::SGoToFrameDialog::Construct(const FArguments & InArgs)
```

AST · строки 29–168

```
31 Записывает в ParentWindowPtr значение InArgs._ParentWindow
32 Записывает в bSelectTimeRange значение InArgs._InitialSelectTimeRange
33 Записывает в bZoomTimingView значение InArgs._InitialZoomTimingView
34 Записывает в NavigateDelegate значение InArgs._OnNavigate
38 Вызывает FrameTypeOptions.Add(MakeShared<FString>(TEXT("Game Frame")))
39 Вызывает FrameTypeOptions.Add(MakeShared<FString>(TEXT("Render Frame")))
40 Операция — static_assert((int32)TraceFrameType_Game == 0 && (int32)TraceFrameType_Rendering == 1, "ETraceFrameType values must match FrameTypeOptions indices");
43 Объявляет — const int32 ClampedFrameType = FMath::Clamp((int32)InArgs._InitialFrameType, 0, FrameTypeOptions.Num() - 1);
45 Объявляет — const FString InitialFrameNumberStr = (InArgs._InitialFrameNumber >= 0) ? FString::Printf(TEXT("%lld"), InArgs._InitialFrameNumber) : FString();
48 Объявляет — TFunction<FReply(const FGeometry&, const FKeyEvent&)> CloseOnEscapeLambda = [this](const FGeometry&, const FKeyEvent& KeyEvent) -> FReply { if (KeyEvent.GetKey() == EKeys::Escape) { if (TSharedPtr<SWindow> ParentWindow = ParentWindowPtr.Pin()) { ParentWindow->RequestDestroyWindow(); } return FReply::Handled(); } return FReply::Unhandled(); };
61 Объявляет — constexpr float RowPadding = 4.0f;
62 Объявляет — constexpr float OuterPadding = 12.0f;
64 Операция — ChildSlot [ SNew(SBorder) .Padding(OuterPadding) [ SNew(SGridPanel) .FillColumn(1, 1.0f) // Row 0: Frame Type dropdown + SGridPanel::Slot(0, 0) .VAlign(VAlign_Center) .Padding(0.0f, 0.0f, 8.0f, RowPadding) [ SNew(STextBlock) .Text(LOCTEXT("FrameType", "Frame Type:")) ] + SGridPanel::Slot(1, 0) .Padding(0.0f, 0.0f, 0.0f, RowPadding) [ SNew(SBox) .MinDesiredWidth(160.0f) [ SAssignNew(FrameTypeCombo, STextComboBox) .OptionsSource(&FrameTypeOptions) .InitiallySelectedItem(FrameTypeOptions[ClampedFrameType]) ] ] // Row 1: Frame Number editable text + SGridPanel::Slot(0, 1) .VAlign(VAlign_Center) .Padding(0.0f, 0.0f, 8.0f, RowPadding) [ SNew(STextBlock) .Text(LOCTEXT("FrameNumber", "Frame Number:")) ] + SGridPanel::Slot(1, 1) .Padding(0.0f, 0.0f, 0.0f, RowPadding) [ SAssignNew(FrameNumberBox, SEditableTextBox) .ClearKeyboardFocusOnCommit(false) .SelectAllTextWhenFocused(true) .Text(FText::FromString(InitialFrameNumberStr)) .OnTextCommitted(this, &SGoToFrameDialog::OnFrameNumberTextCommitted) .OnKeyDownHandler_Lambda(CloseOnEscapeLambda) ] // Row 2: Select Time Range + SGridPanel::Slot(0, 2) .VAlign(VAlign_Center) .Padding(0.0f, 0.0f, 8.0f, RowPadding) [ SNew(STextBlock) .Text(LOCTEXT("SelectTimeRange", "Select Time Range:")) ] + SGridPanel::Slot(1, 2) .Padding(0.0f, 0.0f, 0.0f, RowPadding) [ SNew(SCheckBox) .IsChecked_Lambda([this]() { return bSelectTimeRange ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; }) .OnCheckStateChanged_Lambda([this](ECheckBoxState NewState) { bSelectTimeRange = (NewState == ECheckBoxState::Checked); }) ] // Row 3: Zoom timing view option + SGridPanel::Slot(0, 3) .VAlign(VAlign_Center) .Padding(0.0f, 0.0f, 8.0f, RowPadding) [ SNew(STextBlock) .Text(LOCTEXT("Zoom", "Zoom Timing View:")) ] + SGridPanel::Slot(1, 3) .Padding(0.0f, 0.0f, 0.0f, RowPadding) [ SNew(SCheckBox) .IsChecked_Lambda([this]() { return bZoomTimingView ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; }) .OnCheckStateChanged_Lambda([this](ECheckBoxState NewState) { bZoomTimingView = (NewState == ECheckBoxState::Checked); }) ] // Row 4: Navigate button + SGridPanel::Slot(0, 4) .ColumnSpan(2) .HAlign(HAlign_Fill) .Padding(0.0f, 4.0f, 0.0f, RowPadding) [ SNew(SButton) .HAlign(HAlign_Center) .Text(LOCTEXT("Navigate", "Navigate")) .OnClicked(this, &SGoToFrameDialog::OnNavigateClicked) ] // Row 5: Warning text + SGridPanel::Slot(0, 5) .ColumnSpan(2) .Padding(0.0f, 0.0f, 0.0f, 0.0f) [ SAssignNew(WarningText, STextBlock) .ColorAndOpacity(FLinearColor::Yellow) .AutoWrapText(true) .Visibility(EVisibility::Collapsed) ] ] ]
```

<a id="sym-979796"></a>

## UE::Insights::TimingProfiler::SGoToFrameDialog::Construct::__anon6921bfbb0102

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SGoToFrameDialog.cpp, строка 49 · function

```
FReply UE::Insights::TimingProfiler::SGoToFrameDialog::Construct::__anon6921bfbb0102(const FGeometry&, const FKeyEvent& KeyEvent)
```

Лямбда AST · строки 49–59

```
48 Захват лямбды — [this]
50 Если (KeyEvent.GetKey() == EKeys::Escape)
52   Если (TSharedPtr<SWindow> ParentWindow = ParentWindowPtr.Pin())
54     Вызывает ParentWindow->RequestDestroyWindow()
56   Возвращает FReply::Handled()
58 Возвращает FReply::Unhandled()
```

<a id="sym-979797"></a>

## UE::Insights::TimingProfiler::SGoToFrameDialog::Construct::__anon6921bfbb0202

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SGoToFrameDialog.cpp, строка 123 · function

```
UE::Insights::TimingProfiler::SGoToFrameDialog::Construct::__anon6921bfbb0202()
```

Лямбда AST · строки 123–123

```
123 Захват лямбды — [this]
123 Возвращает bSelectTimeRange ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-979798"></a>

## UE::Insights::TimingProfiler::SGoToFrameDialog::Construct::__anon6921bfbb0302

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SGoToFrameDialog.cpp, строка 124 · function

```
UE::Insights::TimingProfiler::SGoToFrameDialog::Construct::__anon6921bfbb0302(ECheckBoxState NewState)
```

Лямбда AST · строки 124–124

```
124 Захват лямбды — [this]
124 Записывает в bSelectTimeRange значение (NewState == ECheckBoxState::Checked)
```

<a id="sym-979799"></a>

## UE::Insights::TimingProfiler::SGoToFrameDialog::Construct::__anon6921bfbb0402

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SGoToFrameDialog.cpp, строка 139 · function

```
UE::Insights::TimingProfiler::SGoToFrameDialog::Construct::__anon6921bfbb0402()
```

Лямбда AST · строки 139–139

```
139 Захват лямбды — [this]
139 Возвращает bZoomTimingView ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-979800"></a>

## UE::Insights::TimingProfiler::SGoToFrameDialog::Construct::__anon6921bfbb0502

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SGoToFrameDialog.cpp, строка 140 · function

```
UE::Insights::TimingProfiler::SGoToFrameDialog::Construct::__anon6921bfbb0502(ECheckBoxState NewState)
```

Лямбда AST · строки 140–140

```
140 Захват лямбды — [this]
140 Записывает в bZoomTimingView значение (NewState == ECheckBoxState::Checked)
```

<a id="sym-979801"></a>

## UE::Insights::TimingProfiler::SGoToFrameDialog::OnFrameNumberTextCommitted

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SGoToFrameDialog.cpp, строка 172 · function

```
void UE::Insights::TimingProfiler::SGoToFrameDialog::OnFrameNumberTextCommitted(const FText & InText,ETextCommit::Type InCommitType)
```

AST · строки 172–179

```
175 Если (InCommitType == ETextCommit::OnEnter)
177   Вызывает ExecuteNavigation()
```

<a id="sym-979802"></a>

## UE::Insights::TimingProfiler::SGoToFrameDialog::OnNavigateClicked

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SGoToFrameDialog.cpp, строка 183 · function

```
FReply UE::Insights::TimingProfiler::SGoToFrameDialog::OnNavigateClicked()
```

AST · строки 183–187

```
185 Вызывает ExecuteNavigation()
186 Возвращает FReply::Handled()
```

<a id="sym-979803"></a>

## UE::Insights::TimingProfiler::SGoToFrameDialog::OnKeyDown

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SGoToFrameDialog.cpp, строка 191 · function

```
FReply UE::Insights::TimingProfiler::SGoToFrameDialog::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

AST · строки 191–202

```
193 Если (InKeyEvent.GetKey() == EKeys::Escape)
195   Если (TSharedPtr<SWindow> ParentWindow = ParentWindowPtr.Pin())
197     Вызывает ParentWindow->RequestDestroyWindow()
199   Возвращает FReply::Handled()
201 Возвращает SCompoundWidget::OnKeyDown(MyGeometry, InKeyEvent)
```

<a id="sym-979804"></a>

## UE::Insights::TimingProfiler::SGoToFrameDialog::ExecuteNavigation

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SGoToFrameDialog.cpp, строка 206 · function

```
void UE::Insights::TimingProfiler::SGoToFrameDialog::ExecuteNavigation()
```

AST · строки 206–281

```
208 Объявляет — const FString FrameNumberStr = FrameNumberBox->GetText().ToString();
209 Если (FrameNumberStr.IsEmpty())
211   Вызывает WarningText->SetText(LOCTEXT("EnterFrameNumber", "Enter a frame number"))
212   Вызывает WarningText->SetVisibility(EVisibility::Visible)
213   Вызывает FSlateApplication::Get().SetKeyboardFocus(FrameNumberBox, EFocusCause::SetDirectly)
214   Завершает вызов без значения
218 Если (!FrameNumberStr.IsNumeric())
220   Вызывает WarningText->SetText(LOCTEXT("InvalidFrameNumber", "Enter a valid frame number"))
221   Вызывает WarningText->SetVisibility(EVisibility::Visible)
222   Вызывает FSlateApplication::Get().SetKeyboardFocus(FrameNumberBox, EFocusCause::SetDirectly)
223   Завершает вызов без значения
227 Объявляет — const uint64 FrameNumber = (uint64)FMath::Max(0LL, FCString::Strtoi64(*FrameNumberStr, nullptr, 10));
230 Объявляет — ETraceFrameType FrameType = TraceFrameType_Game;
231 Если (FrameTypeCombo->GetSelectedItem().IsValid())
233   Объявляет — const int32 FrameTypeIndex = FrameTypeOptions.IndexOfByPredicate([this](const TSharedPtr<FString>& Item) { return Item == FrameTypeCombo->GetSelectedItem(); });
237   Если (FrameTypeIndex != INDEX_NONE)
239     Записывает в FrameType значение (ETraceFrameType)FrameTypeIndex
244 Объявляет — double FrameStartTime = 0.0;
245 Объявляет — double FrameEndTime = 0.0;
246 Объявляет — bool bFrameFound = false;
247 Объявляет — TSharedPtr<const TraceServices::IAnalysisSession> Session = FInsightsManager::Get()->GetSession();
248 Если (Session.IsValid())
250   Объявляет — TraceServices::FAnalysisSessionReadScope SessionReadScope(*Session.Get());
251   Объявляет — const TraceServices::IFrameProvider& FrameProvider = TraceServices::ReadFrameProvider(*Session.Get());
252   Объявляет — const TraceServices::FFrame* Frame = FrameProvider.GetFrame(FrameType, FrameNumber);
253   Если (Frame != nullptr)
255     Записывает в FrameStartTime значение Frame->StartTime
256     Записывает в FrameEndTime значение Frame->EndTime
257     Записывает в bFrameFound значение true
262 Если (!bFrameFound)
264   Объявляет — const FText TypeName = (FrameType == TraceFrameType_Game) ? LOCTEXT("FrameTypeGame", "Game") : LOCTEXT("FrameTypeRender", "Render");
265   Объявляет — const FText FrameNumberText = FText::AsNumber(FrameNumber, &FNumberFormattingOptions().SetUseGrouping(false));
266   Вызывает WarningText->SetText(FText::Format(LOCTEXT("FrameNotFound", "{0} Frame {1} was not found"), TypeName, FrameNumberText))
267   Вызывает WarningText->SetVisibility(EVisibility::Visible)
268   Вызывает FSlateApplication::Get().SetKeyboardFocus(FrameNumberBox, EFocusCause::SetDirectly)
269   Завершает вызов без значения
274 Вызывает NavigateDelegate.ExecuteIfBound(FrameStartTime, FrameEndTime, FrameNumber, bSelectTimeRange, bZoomTimingView, FrameType)
277 Если (TSharedPtr<SWindow> ParentWindow = ParentWindowPtr.Pin())
279   Вызывает ParentWindow->RequestDestroyWindow()
```

<a id="sym-979805"></a>

## UE::Insights::TimingProfiler::SGoToFrameDialog::ExecuteNavigation::__anon6921bfbb0602

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SGoToFrameDialog.cpp, строка 234 · function

```
UE::Insights::TimingProfiler::SGoToFrameDialog::ExecuteNavigation::__anon6921bfbb0602(const TSharedPtr<FString>& Item)
```

Лямбда AST · строки 234–236

```
233 Захват лямбды — [this]
235 Возвращает Item == FrameTypeCombo->GetSelectedItem()
```

<a id="sym-979806"></a>

## UE::Insights::TimingProfiler::DECLARE_DELEGATE_SixParams

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SGoToFrameDialog.h, строка 21 · prototype

```
UE::Insights::TimingProfiler::DECLARE_DELEGATE_SixParams(FOnGoToFrameNavigate,double,double,uint64,bool,bool,ETraceFrameType)
```

Явное объявление · строки 21–21

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnGoToFrameNavigate,double,double,uint64,bool,bool,ETraceFrameType). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:93  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type, Param4Type, Param5Type, Param6Type))
```

<a id="sym-979807"></a>

## UE::Insights::TimingProfiler::SGoToFrameDialog::SLATE_BEGIN_ARGS

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SGoToFrameDialog.h, строка 26 · function

```
UE::Insights::TimingProfiler::SGoToFrameDialog::SLATE_BEGIN_ARGS(SGoToFrameDialog)
```

AST · строки 26–32

```
27 Инициализирует — : _ParentWindow() , _InitialFrameType(TraceFrameType_Game) , _InitialFrameNumber(-1) , _InitialSelectTimeRange(true) , _InitialZoomTimingView(true)
32 Пустое тело функции.
```

<a id="sym-979808"></a>

## UE::Insights::TimingProfiler::SGoToFrameDialog::SLATE_ARGUMENT

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SGoToFrameDialog.h, строка 33 · prototype

```
UE::Insights::TimingProfiler::SGoToFrameDialog::SLATE_ARGUMENT(TSharedPtr<SWindow>,ParentWindow)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-979809"></a>

## UE::Insights::TimingProfiler::SGoToFrameDialog::SupportsKeyboardFocus

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SGoToFrameDialog.h, строка 43 · function

```
bool UE::Insights::TimingProfiler::SGoToFrameDialog::SupportsKeyboardFocus() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 43–43

```
43 Возвращает true
```

<a id="sym-979810"></a>

## UE::Insights::TimingProfiler::SGoToFrameDialog::OnKeyDown

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SGoToFrameDialog.h, строка 44 · prototype

```
FReply UE::Insights::TimingProfiler::SGoToFrameDialog::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

[Разбор связанной реализации](symbols-0980.md#sym-979803)

<a id="sym-979811"></a>

## UE::Insights::TimingProfiler::SGoToFrameDialog::GetFrameNumberBox

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SGoToFrameDialog.h, строка 46 · function

```
TSharedPtr<SEditableTextBox> UE::Insights::TimingProfiler::SGoToFrameDialog::GetFrameNumberBox() const
```

AST · строки 46–46

```
46 Возвращает FrameNumberBox
```

<a id="sym-979812"></a>

## UE::Insights::TimingProfiler::SGoToFrameDialog::OnNavigateClicked

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SGoToFrameDialog.h, строка 49 · prototype

```
FReply UE::Insights::TimingProfiler::SGoToFrameDialog::OnNavigateClicked()
```

[Разбор связанной реализации](symbols-0980.md#sym-979802)

<a id="sym-979813"></a>

## UE::Insights::TimingProfiler::SGoToFrameDialog::OnFrameNumberTextCommitted

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SGoToFrameDialog.h, строка 50 · prototype

```
void UE::Insights::TimingProfiler::SGoToFrameDialog::OnFrameNumberTextCommitted(const FText & InText,ETextCommit::Type InCommitType)
```

[Разбор связанной реализации](symbols-0980.md#sym-979801)

<a id="sym-979814"></a>

## UE::Insights::TimingProfiler::SGoToFrameDialog::ExecuteNavigation

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SGoToFrameDialog.h, строка 51 · prototype

```
void UE::Insights::TimingProfiler::SGoToFrameDialog::ExecuteNavigation()
```

[Разбор связанной реализации](symbols-0980.md#sym-979804)

<a id="sym-979815"></a>

## UE::Insights::TimingProfiler::SGoToTimeDialog::Construct

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SGoToTimeDialog.cpp, строка 26 · function

```
void UE::Insights::TimingProfiler::SGoToTimeDialog::Construct(const FArguments & InArgs)
```

AST · строки 26–169

```
28 Записывает в ParentWindowPtr значение InArgs._ParentWindow
29 Записывает в NavigateDelegate значение InArgs._OnNavigate
30 Записывает в bSelectTimeRange значение InArgs._InitialSelectTimeRange
31 Записывает в bZoomTimingView значение InArgs._InitialZoomTimingView
34 Объявляет — const FTimeFilterValueConverter TimeConverter;
36 Объявляет — const FString InitialTimeStr = (InArgs._InitialTime >= 0.0) ? FString::Printf(TEXT("%g"), InArgs._InitialTime) : FString();
38 Записывает в InitialTimeRangeDuration значение InArgs._InitialTimeRangeDuration
39 Объявляет — const FString InitialTimeRangeDurationStr = FString::Printf(TEXT("%g"), InitialTimeRangeDuration);
41 Объявляет — TFunction<FReply(const FGeometry&, const FKeyEvent&)> CloseOnEscapeLambda = [this](const FGeometry&, const FKeyEvent& KeyEvent) -> FReply { if (KeyEvent.GetKey() == EKeys::Escape) { if (TSharedPtr<SWindow> ParentWindow = ParentWindowPtr.Pin()) { ParentWindow->RequestDestroyWindow(); } return FReply::Handled(); } return FReply::Unhandled(); };
54 Объявляет — constexpr float RowPadding = 4.0f;
55 Объявляет — constexpr float OuterPadding = 12.0f;
56 Операция — ChildSlot [ SNew(SBorder) .Padding(OuterPadding) [ SNew(SGridPanel) .FillColumn(1, 1.0f) // Row 0: Time input + SGridPanel::Slot(0, 0) .VAlign(VAlign_Center) .Padding(0.0f, 0.0f, 8.0f, RowPadding) [ SNew(STextBlock) .Text(LOCTEXT("TimeLabel", "Time:")) ] + SGridPanel::Slot(1, 0) .Padding(0.0f, 0.0f, 0.0f, RowPadding) [ SNew(SBox) .MinDesiredWidth(160.0f) [ SAssignNew(TimeBox, SEditableTextBox) .ClearKeyboardFocusOnCommit(false) .SelectAllTextWhenFocused(true) .Text(FText::FromString(InitialTimeStr)) .HintText(TimeConverter.GetHintText()) .ToolTipText(TimeConverter.GetTooltipText()) .OnTextCommitted(this, &SGoToTimeDialog::OnTimeTextCommitted) .OnKeyDownHandler_Lambda(CloseOnEscapeLambda) ] ] // Row 1: Time Range Duration + SGridPanel::Slot(0, 1) .VAlign(VAlign_Center) .Padding(0.0f, 0.0f, 8.0f, RowPadding) [ SNew(STextBlock) .Text(LOCTEXT("TimeRangeDuration", "Time Range Duration:")) ] + SGridPanel::Slot(1, 1) .Padding(0.0f, 0.0f, 0.0f, RowPadding) [ SNew(SBox) .MinDesiredWidth(160.0f) [ SAssignNew(TimeRangeDurationBox, SEditableTextBox) .ClearKeyboardFocusOnCommit(false) .Text(FText::FromString(InitialTimeRangeDurationStr)) .HintText(TimeConverter.GetHintText()) .ToolTipText(TimeConverter.GetTooltipText()) .OnTextCommitted(this, &SGoToTimeDialog::OnTimeTextCommitted) .OnKeyDownHandler_Lambda(CloseOnEscapeLambda) ] ] // Row 2: Select Time Range + SGridPanel::Slot(0, 2) .VAlign(VAlign_Center) .Padding(0.0f, 0.0f, 8.0f, RowPadding) [ SNew(STextBlock) .Text(LOCTEXT("SelectTimeRange", "Select Time Range:")) ] + SGridPanel::Slot(1, 2) .Padding(0.0f, 0.0f, 0.0f, RowPadding) [ SNew(SCheckBox) .IsChecked_Lambda([this]() { return bSelectTimeRange ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; }) .OnCheckStateChanged_Lambda([this](ECheckBoxState NewState) { bSelectTimeRange = (NewState == ECheckBoxState::Checked); }) ] // Row 3: Zoom Timing View + SGridPanel::Slot(0, 3) .VAlign(VAlign_Center) .Padding(0.0f, 0.0f, 8.0f, RowPadding) [ SNew(STextBlock) .Text(LOCTEXT("Zoom", "Zoom Timing View:")) ] + SGridPanel::Slot(1, 3) .Padding(0.0f, 0.0f, 0.0f, RowPadding) [ SNew(SCheckBox) .IsChecked_Lambda([this]() { return bZoomTimingView ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; }) .OnCheckStateChanged_Lambda([this](ECheckBoxState NewState) { bZoomTimingView = (NewState == ECheckBoxState::Checked); }) ] // Row 4: Navigate button + SGridPanel::Slot(0, 4) .ColumnSpan(2) .HAlign(HAlign_Fill) .Padding(0.0f, 4.0f, 0.0f, RowPadding) [ SNew(SButton) .HAlign(HAlign_Center) .Text(LOCTEXT("Navigate", "Navigate")) .OnClicked(this, &SGoToTimeDialog::OnNavigateClicked) ] // Row 5: Warning text (shown when input is invalid) + SGridPanel::Slot(0, 5) .ColumnSpan(2) .Padding(0.0f, 0.0f, 0.0f, 0.0f) [ SAssignNew(WarningText, STextBlock) .ColorAndOpacity(FLinearColor::Yellow) .AutoWrapText(true) .Visibility(EVisibility::Collapsed) ] ] ]
```

<a id="sym-979816"></a>

## UE::Insights::TimingProfiler::SGoToTimeDialog::Construct::__anone241f63f0102

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SGoToTimeDialog.cpp, строка 42 · function

```
FReply UE::Insights::TimingProfiler::SGoToTimeDialog::Construct::__anone241f63f0102(const FGeometry&, const FKeyEvent& KeyEvent)
```

Лямбда AST · строки 42–52

```
41 Захват лямбды — [this]
43 Если (KeyEvent.GetKey() == EKeys::Escape)
45   Если (TSharedPtr<SWindow> ParentWindow = ParentWindowPtr.Pin())
47     Вызывает ParentWindow->RequestDestroyWindow()
49   Возвращает FReply::Handled()
51 Возвращает FReply::Unhandled()
```

<a id="sym-979817"></a>

## UE::Insights::TimingProfiler::SGoToTimeDialog::Construct::__anone241f63f0202

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SGoToTimeDialog.cpp, строка 125 · function

```
UE::Insights::TimingProfiler::SGoToTimeDialog::Construct::__anone241f63f0202()
```

Лямбда AST · строки 125–125

```
125 Захват лямбды — [this]
125 Возвращает bSelectTimeRange ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-979818"></a>

## UE::Insights::TimingProfiler::SGoToTimeDialog::Construct::__anone241f63f0302

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SGoToTimeDialog.cpp, строка 126 · function

```
UE::Insights::TimingProfiler::SGoToTimeDialog::Construct::__anone241f63f0302(ECheckBoxState NewState)
```

Лямбда AST · строки 126–126

```
126 Захват лямбды — [this]
126 Записывает в bSelectTimeRange значение (NewState == ECheckBoxState::Checked)
```

<a id="sym-979819"></a>

## UE::Insights::TimingProfiler::SGoToTimeDialog::Construct::__anone241f63f0402

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SGoToTimeDialog.cpp, строка 141 · function

```
UE::Insights::TimingProfiler::SGoToTimeDialog::Construct::__anone241f63f0402()
```

Лямбда AST · строки 141–141

```
141 Захват лямбды — [this]
141 Возвращает bZoomTimingView ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-979820"></a>

## UE::Insights::TimingProfiler::SGoToTimeDialog::Construct::__anone241f63f0502

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SGoToTimeDialog.cpp, строка 142 · function

```
UE::Insights::TimingProfiler::SGoToTimeDialog::Construct::__anone241f63f0502(ECheckBoxState NewState)
```

Лямбда AST · строки 142–142

```
142 Захват лямбды — [this]
142 Записывает в bZoomTimingView значение (NewState == ECheckBoxState::Checked)
```

<a id="sym-979821"></a>

## UE::Insights::TimingProfiler::SGoToTimeDialog::OnTimeTextCommitted

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SGoToTimeDialog.cpp, строка 173 · function

```
void UE::Insights::TimingProfiler::SGoToTimeDialog::OnTimeTextCommitted(const FText & InText,ETextCommit::Type InCommitType)
```

AST · строки 173–179

```
175 Если (InCommitType == ETextCommit::OnEnter)
177   Вызывает ExecuteNavigation()
```

<a id="sym-979822"></a>

## UE::Insights::TimingProfiler::SGoToTimeDialog::OnNavigateClicked

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SGoToTimeDialog.cpp, строка 183 · function

```
FReply UE::Insights::TimingProfiler::SGoToTimeDialog::OnNavigateClicked()
```

AST · строки 183–187

```
185 Вызывает ExecuteNavigation()
186 Возвращает FReply::Handled()
```

<a id="sym-979823"></a>

## UE::Insights::TimingProfiler::SGoToTimeDialog::OnKeyDown

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SGoToTimeDialog.cpp, строка 191 · function

```
FReply UE::Insights::TimingProfiler::SGoToTimeDialog::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

AST · строки 191–202

```
193 Если (InKeyEvent.GetKey() == EKeys::Escape)
195   Если (TSharedPtr<SWindow> ParentWindow = ParentWindowPtr.Pin())
197     Вызывает ParentWindow->RequestDestroyWindow()
199   Возвращает FReply::Handled()
201 Возвращает SCompoundWidget::OnKeyDown(MyGeometry, InKeyEvent)
```

<a id="sym-979824"></a>

## UE::Insights::TimingProfiler::SGoToTimeDialog::ExecuteNavigation

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SGoToTimeDialog.cpp, строка 206 · function

```
void UE::Insights::TimingProfiler::SGoToTimeDialog::ExecuteNavigation()
```

AST · строки 206–276

```
208 Объявляет — FString TimeStr = TimeBox->GetText().ToString();
209 Вызывает TimeStr.ReplaceInline(TEXT(","), TEXT("."))
210 Вызывает TimeStr.TrimStartAndEndInline()
212 Если (TimeStr.IsEmpty())
214   Вызывает WarningText->SetText(LOCTEXT("EnterTime", "Enter a time"))
215   Вызывает WarningText->SetVisibility(EVisibility::Visible)
216   Вызывает FSlateApplication::Get().SetKeyboardFocus(TimeBox, EFocusCause::SetDirectly)
217   Завершает вызов без значения
220 Объявляет — FString TimeRangeDurationStr = TimeRangeDurationBox->GetText().ToString();
221 Вызывает TimeRangeDurationStr.ReplaceInline(TEXT(","), TEXT("."))
222 Вызывает TimeRangeDurationStr.TrimStartAndEndInline()
224 Если ((bSelectTimeRange || bZoomTimingView) && TimeRangeDurationStr.IsEmpty())
226   Вызывает WarningText->SetText(LOCTEXT("EnterTimeRangeDuration", "Enter a time range duration"))
227   Вызывает WarningText->SetVisibility(EVisibility::Visible)
228   Вызывает FSlateApplication::Get().SetKeyboardFocus(TimeRangeDurationBox, EFocusCause::SetDirectly)
229   Завершает вызов без значения
232 Объявляет — const FTimeFilterValueConverter TimeConverter;
235 Объявляет — double TargetTime = 0.0;
236 Объявляет — FText TimeError;
237 Если (!TimeConverter.Convert(TimeStr, TargetTime, TimeError))
239   Вызывает WarningText->SetText(TimeError)
240   Вызывает WarningText->SetVisibility(EVisibility::Visible)
241   Вызывает FSlateApplication::Get().SetKeyboardFocus(TimeBox, EFocusCause::SetDirectly)
242   Завершает вызов без значения
246 Объявляет — double TimeRangeDuration = InitialTimeRangeDuration;
247 Объявляет — double ParsedTimeRangeDuration = 0.0;
248 Объявляет — FText TimeRangeDurationError;
249 Если (!TimeConverter.Convert(TimeRangeDurationStr, ParsedTimeRangeDuration, TimeRangeDurationError))
251   Если (bSelectTimeRange || bZoomTimingView)
253     Вызывает WarningText->SetText(TimeRangeDurationError)
254     Вызывает WarningText->SetVisibility(EVisibility::Visible)
255     Вызывает FSlateApplication::Get().SetKeyboardFocus(TimeRangeDurationBox, EFocusCause::SetDirectly)
256     Завершает вызов без значения
262 Иначе
265   Записывает в TimeRangeDuration значение FMath::Max(0.00001, ParsedTimeRangeDuration)
269 Вызывает NavigateDelegate.ExecuteIfBound(TargetTime, bSelectTimeRange, bZoomTimingView, TimeRangeDuration)
272 Если (TSharedPtr<SWindow> ParentWindow = ParentWindowPtr.Pin())
274   Вызывает ParentWindow->RequestDestroyWindow()
```

<a id="sym-979825"></a>

## UE::Insights::TimingProfiler::DECLARE_DELEGATE_FourParams

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SGoToTimeDialog.h, строка 17 · prototype

```
UE::Insights::TimingProfiler::DECLARE_DELEGATE_FourParams(FOnGoToTimeNavigate,double,bool,bool,double)
```

Явное объявление · строки 17–17

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnGoToTimeNavigate,double,bool,bool,double). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:75  UE_PRIVATE_DECLARE_DELEGATE( DelegateName, void(Param1Type, Param2Type, Param3Type, Param4Type))
```

<a id="sym-979826"></a>

## UE::Insights::TimingProfiler::SGoToTimeDialog::SLATE_BEGIN_ARGS

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SGoToTimeDialog.h, строка 22 · function

```
UE::Insights::TimingProfiler::SGoToTimeDialog::SLATE_BEGIN_ARGS(SGoToTimeDialog)
```

AST · строки 22–28

```
23 Инициализирует — : _ParentWindow() , _InitialTime(-1.0) , _InitialSelectTimeRange(true) , _InitialZoomTimingView(true) , _InitialTimeRangeDuration(1.0)
28 Пустое тело функции.
```

<a id="sym-979827"></a>

## UE::Insights::TimingProfiler::SGoToTimeDialog::SLATE_ARGUMENT

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SGoToTimeDialog.h, строка 29 · prototype

```
UE::Insights::TimingProfiler::SGoToTimeDialog::SLATE_ARGUMENT(TSharedPtr<SWindow>,ParentWindow)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-979828"></a>

## UE::Insights::TimingProfiler::SGoToTimeDialog::SupportsKeyboardFocus

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SGoToTimeDialog.h, строка 39 · function

```
bool UE::Insights::TimingProfiler::SGoToTimeDialog::SupportsKeyboardFocus() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 39–39

```
39 Возвращает true
```

<a id="sym-979829"></a>

## UE::Insights::TimingProfiler::SGoToTimeDialog::OnKeyDown

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SGoToTimeDialog.h, строка 40 · prototype

```
FReply UE::Insights::TimingProfiler::SGoToTimeDialog::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

[Разбор связанной реализации](symbols-0980.md#sym-979823)

<a id="sym-979830"></a>

## UE::Insights::TimingProfiler::SGoToTimeDialog::GetTimeBox

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SGoToTimeDialog.h, строка 42 · function

```
TSharedPtr<SEditableTextBox> UE::Insights::TimingProfiler::SGoToTimeDialog::GetTimeBox() const
```

AST · строки 42–42

```
42 Возвращает TimeBox
```

<a id="sym-979831"></a>

## UE::Insights::TimingProfiler::SGoToTimeDialog::OnNavigateClicked

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SGoToTimeDialog.h, строка 45 · prototype

```
FReply UE::Insights::TimingProfiler::SGoToTimeDialog::OnNavigateClicked()
```

[Разбор связанной реализации](symbols-0980.md#sym-979822)

<a id="sym-979832"></a>

## UE::Insights::TimingProfiler::SGoToTimeDialog::OnTimeTextCommitted

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SGoToTimeDialog.h, строка 46 · prototype

```
void UE::Insights::TimingProfiler::SGoToTimeDialog::OnTimeTextCommitted(const FText & InText,ETextCommit::Type InCommitType)
```

[Разбор связанной реализации](symbols-0980.md#sym-979821)

<a id="sym-979833"></a>

## UE::Insights::TimingProfiler::SGoToTimeDialog::ExecuteNavigation

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SGoToTimeDialog.h, строка 47 · prototype

```
void UE::Insights::TimingProfiler::SGoToTimeDialog::ExecuteNavigation()
```

[Разбор связанной реализации](symbols-0980.md#sym-979824)

<a id="sym-979834"></a>

## UE::Insights::TimingProfiler::SStatsTableCell::Construct

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SStatsTableCell.cpp, строка 31 · function

```
BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION void UE::Insights::TimingProfiler::SStatsTableCell::Construct(const FArguments & InArgs,const TSharedRef<ITableRow> & TableRow)
```

AST · строки 31–47

```
33 Записывает в TablePtr значение InArgs._TablePtr
34 Записывает в ColumnPtr значение InArgs._ColumnPtr
35 Записывает в StatsNodePtr значение InArgs._StatsNodePtr
37 Вызывает ensure(TablePtr.IsValid())
38 Вызывает ensure(ColumnPtr.IsValid())
39 Вызывает ensure(StatsNodePtr.IsValid())
41 Записывает в SetHoveredCellDelegate значение InArgs._OnSetHoveredCell
43 Операция — ChildSlot [ GenerateWidgetForColumn(InArgs, TableRow) ]
```

<a id="sym-979835"></a>

## UE::Insights::TimingProfiler::SStatsTableCell::GenerateWidgetForColumn

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SStatsTableCell.cpp, строка 51 · function

```
TSharedRef<SWidget> UE::Insights::TimingProfiler::SStatsTableCell::GenerateWidgetForColumn(const FArguments & InArgs,const TSharedRef<ITableRow> & TableRow)
```

AST · строки 51–61

```
53 Если (InArgs._IsNameColumn)
55   Возвращает GenerateWidgetForNameColumn(InArgs, TableRow)
57 Иначе
59   Возвращает GenerateWidgetForStatsColumn(InArgs, TableRow)
```

<a id="sym-979836"></a>

## UE::Insights::TimingProfiler::SStatsTableCell::GenerateWidgetForNameColumn

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SStatsTableCell.cpp, строка 65 · function

```
TSharedRef<SWidget> UE::Insights::TimingProfiler::SStatsTableCell::GenerateWidgetForNameColumn(const FArguments & InArgs,const TSharedRef<ITableRow> & TableRow)
```

AST · строки 65–139

```
67 Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Right) .VAlign(VAlign_Center) [ SNew(SExpanderArrow, TableRow) ] // Info icon + tooltip + SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ SNew(SImage) .Visibility(this, &SStatsTableCell::GetHintIconVisibility) .Image(FInsightsStyle::GetBrush("Icons.Hint.TreeItem")) .ToolTip(GetRowToolTip(TableRow)) ] // Color box + SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ SNew(SBox) .Visibility(this, &SStatsTableCell::GetBoxVisibility) .WidthOverride(14.0f) .HeightOverride(14.0f) [ SNew(SBorder) .BorderImage(FAppStyle::Get().GetBrush("WhiteBrush")) .BorderBackgroundColor(this, &SStatsTableCell::GetBoxColorAndOpacity) .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) ] ] // Name + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .HAlign(HAlign_Left) .Padding(FMargin(2.0f, 0.0f)) [ SNew(STextBlock) .Text(this, &SStatsTableCell::GetDisplayName) .HighlightText(InArgs._HighlightText) .TextStyle(FInsightsStyle::Get(), TEXT("TreeTable.Tooltip")) .ColorAndOpacity(this, &SStatsTableCell::GetColorAndOpacity) .ShadowColorAndOpacity(this, &SStatsTableCell::GetShadowColorAndOpacity) ] // Name Suffix + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .HAlign(HAlign_Left) .Padding(FMargin(2.0f, 0.0f)) [ SNew(STextBlock) .Visibility(this, &SStatsTableCell::HasExtraDisplayName) .Text(this, &SStatsTableCell::GetExtraDisplayName) .TextStyle(FInsightsStyle::Get(), TEXT("TreeTable.Tooltip")) .ColorAndOpacity(this, &SStatsTableCell::GetExtraColorAndOpacity) .ShadowColorAndOpacity(this, &SStatsTableCell::GetShadowColorAndOpacity) ]
```

<a id="sym-979837"></a>

## UE::Insights::TimingProfiler::SStatsTableCell::GetRowToolTip

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SStatsTableCell.cpp, строка 143 · function

```
TSharedPtr<IToolTip> UE::Insights::TimingProfiler::SStatsTableCell::GetRowToolTip(const TSharedRef<ITableRow> & TableRow) const
```

AST · строки 143–147

```
145 Объявляет — TSharedRef<SStatsTableRow> Row = StaticCastSharedRef<SStatsTableRow, ITableRow>(TableRow);
146 Возвращает Row->GetRowToolTip()
```

<a id="sym-979838"></a>

## UE::Insights::TimingProfiler::SStatsTableCell::GetValueAsText

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SStatsTableCell.cpp, строка 151 · function

```
FText UE::Insights::TimingProfiler::SStatsTableCell::GetValueAsText() const
```

Возвращает результат ColumnPtr->GetValueAsText с аргументами *StatsNodePtr. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 151–154

```
153 Возвращает ColumnPtr->GetValueAsText(*StatsNodePtr)
```

<a id="sym-979839"></a>

## UE::Insights::TimingProfiler::SStatsTableCell::GenerateWidgetForStatsColumn

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SStatsTableCell.cpp, строка 158 · function

```
TSharedRef<SWidget> UE::Insights::TimingProfiler::SStatsTableCell::GenerateWidgetForStatsColumn(const FArguments & InArgs,const TSharedRef<ITableRow> & TableRow)
```

AST · строки 158–177

```
160 Возвращает SNew(SHorizontalBox) // Value + SHorizontalBox::Slot() .FillWidth(1.0f) .VAlign(VAlign_Center) .HAlign(ColumnPtr->GetHorizontalAlignment()) .Padding(FMargin(2.0f, 0.0f)) [ SNew(STextBlock) .Text(this, &SStatsTableCell::GetValueAsText) .TextStyle(FInsightsStyle::Get(), TEXT("TreeTable.Tooltip")) .ColorAndOpacity(this, &SStatsTableCell::GetStatsColorAndOpacity) .ShadowColorAndOpacity(this, &SStatsTableCell::GetShadowColorAndOpacity) ]
```

<a id="sym-979840"></a>

## UE::Insights::TimingProfiler::DECLARE_DELEGATE_ThreeParams

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SStatsTableCell.h, строка 24 · prototype

```
UE::Insights::TimingProfiler::DECLARE_DELEGATE_ThreeParams(FSetHoveredStatsTableCell,TSharedPtr<FTable>,TSharedPtr<FTableColumn>,FStatsNodePtr)
```

Явное объявление · строки 24–24

```
Объявляет одноадресный делегат. Аргументы объявления — (FSetHoveredStatsTableCell,TSharedPtr<FTable>,TSharedPtr<FTableColumn>,FStatsNodePtr). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:66  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type))
```

<a id="sym-979841"></a>

## UE::Insights::TimingProfiler::SStatsTableCell::SLATE_BEGIN_ARGS

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SStatsTableCell.h, строка 29 · function

```
UE::Insights::TimingProfiler::SStatsTableCell::SLATE_BEGIN_ARGS(SStatsTableCell)
```

AST · строки 29–29

```
29 Пустое тело функции.
```

<a id="sym-979842"></a>

## UE::Insights::TimingProfiler::SStatsTableCell::SLATE_EVENT

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SStatsTableCell.h, строка 30 · prototype

```
UE::Insights::TimingProfiler::SStatsTableCell::SLATE_EVENT(FSetHoveredStatsTableCell,OnSetHoveredCell)
```

[Одноимённые определения макроса](macros.md#macro-1810)

<a id="sym-979843"></a>

## UE::Insights::TimingProfiler::SStatsTableCell::GenerateWidgetForColumn

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SStatsTableCell.h, строка 41 · prototype

```
TSharedRef<SWidget> UE::Insights::TimingProfiler::SStatsTableCell::GenerateWidgetForColumn(const FArguments & InArgs,const TSharedRef<ITableRow> & TableRow)
```

[Разбор связанной реализации](symbols-0980.md#sym-979835)

<a id="sym-979844"></a>

## UE::Insights::TimingProfiler::SStatsTableCell::GenerateWidgetForNameColumn

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SStatsTableCell.h, строка 42 · prototype

```
TSharedRef<SWidget> UE::Insights::TimingProfiler::SStatsTableCell::GenerateWidgetForNameColumn(const FArguments & InArgs,const TSharedRef<ITableRow> & TableRow)
```

[Разбор связанной реализации](symbols-0980.md#sym-979836)

<a id="sym-979845"></a>

## UE::Insights::TimingProfiler::SStatsTableCell::GenerateWidgetForStatsColumn

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SStatsTableCell.h, строка 43 · prototype

```
TSharedRef<SWidget> UE::Insights::TimingProfiler::SStatsTableCell::GenerateWidgetForStatsColumn(const FArguments & InArgs,const TSharedRef<ITableRow> & TableRow)
```

[Разбор связанной реализации](symbols-0980.md#sym-979839)

<a id="sym-979846"></a>

## UE::Insights::TimingProfiler::SStatsTableCell::OnMouseEnter

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SStatsTableCell.h, строка 51 · function

```
void UE::Insights::TimingProfiler::SStatsTableCell::OnMouseEnter(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 51–55

```
53 Вызывает SCompoundWidget::OnMouseEnter(MyGeometry, MouseEvent)
54 Вызывает SetHoveredCellDelegate.ExecuteIfBound(TablePtr, ColumnPtr, StatsNodePtr)
```

<a id="sym-979847"></a>

## UE::Insights::TimingProfiler::SStatsTableCell::OnMouseLeave

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SStatsTableCell.h, строка 62 · function

```
void UE::Insights::TimingProfiler::SStatsTableCell::OnMouseLeave(const FPointerEvent & MouseEvent)
```

AST · строки 62–66

```
64 Вызывает SCompoundWidget::OnMouseLeave(MouseEvent)
65 Вызывает SetHoveredCellDelegate.ExecuteIfBound(nullptr, nullptr, nullptr)
```

<a id="sym-979848"></a>

## UE::Insights::TimingProfiler::SStatsTableCell::OnDragEnter

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SStatsTableCell.h, строка 85 · function

```
void UE::Insights::TimingProfiler::SStatsTableCell::OnDragEnter(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

AST · строки 85–89

```
87 Вызывает SCompoundWidget::OnDragEnter(MyGeometry, DragDropEvent)
88 Вызывает SetHoveredCellDelegate.ExecuteIfBound(TablePtr, ColumnPtr, StatsNodePtr)
```

<a id="sym-979849"></a>

## UE::Insights::TimingProfiler::SStatsTableCell::OnDragLeave

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SStatsTableCell.h, строка 96 · function

```
void UE::Insights::TimingProfiler::SStatsTableCell::OnDragLeave(const FDragDropEvent & DragDropEvent)
```

AST · строки 96–100

```
98 Вызывает SCompoundWidget::OnDragLeave(DragDropEvent)
99 Вызывает SetHoveredCellDelegate.ExecuteIfBound(nullptr, nullptr, nullptr)
```

<a id="sym-979850"></a>

## UE::Insights::TimingProfiler::SStatsTableCell::GetBoxVisibility

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SStatsTableCell.h, строка 102 · function

```
EVisibility UE::Insights::TimingProfiler::SStatsTableCell::GetBoxVisibility() const
```

AST · строки 102–105

```
104 Возвращает StatsNodePtr->IsAddedToGraph() ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-979851"></a>

## UE::Insights::TimingProfiler::SStatsTableCell::GetHintIconVisibility

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SStatsTableCell.h, строка 107 · function

```
EVisibility UE::Insights::TimingProfiler::SStatsTableCell::GetHintIconVisibility() const
```

AST · строки 107–110

```
109 Возвращает IsHovered() ? EVisibility::Visible : EVisibility::Hidden
```

<a id="sym-979852"></a>

## UE::Insights::TimingProfiler::SStatsTableCell::GetRowToolTip

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SStatsTableCell.h, строка 112 · prototype

```
TSharedPtr<class IToolTip> UE::Insights::TimingProfiler::SStatsTableCell::GetRowToolTip(const TSharedRef<ITableRow> & TableRow) const
```

[Разбор связанной реализации](symbols-0980.md#sym-979837)

<a id="sym-979853"></a>

## UE::Insights::TimingProfiler::SStatsTableCell::GetDisplayName

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SStatsTableCell.h, строка 114 · function

```
FText UE::Insights::TimingProfiler::SStatsTableCell::GetDisplayName() const
```

Возвращает результат StatsNodePtr->GetDisplayName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 114–117

```
116 Возвращает StatsNodePtr->GetDisplayName()
```

<a id="sym-979854"></a>

## UE::Insights::TimingProfiler::SStatsTableCell::GetExtraDisplayName

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SStatsTableCell.h, строка 119 · function

```
FText UE::Insights::TimingProfiler::SStatsTableCell::GetExtraDisplayName() const
```

Возвращает результат StatsNodePtr->GetExtraDisplayName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 119–122

```
121 Возвращает StatsNodePtr->GetExtraDisplayName()
```

<a id="sym-979855"></a>

## UE::Insights::TimingProfiler::SStatsTableCell::HasExtraDisplayName

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SStatsTableCell.h, строка 124 · function

```
EVisibility UE::Insights::TimingProfiler::SStatsTableCell::HasExtraDisplayName() const
```

AST · строки 124–127

```
126 Возвращает StatsNodePtr->HasExtraDisplayName() ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-979856"></a>

## UE::Insights::TimingProfiler::SStatsTableCell::GetValueAsText

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SStatsTableCell.h, строка 129 · prototype

```
FText UE::Insights::TimingProfiler::SStatsTableCell::GetValueAsText() const
```

[Разбор связанной реализации](symbols-0980.md#sym-979838)

<a id="sym-979857"></a>

## UE::Insights::TimingProfiler::SStatsTableCell::GetColorAndOpacity

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SStatsTableCell.h, строка 131 · function

```
FSlateColor UE::Insights::TimingProfiler::SStatsTableCell::GetColorAndOpacity() const
```

AST · строки 131–138

```
133 Объявляет — const FLinearColor TextColor = StatsNodePtr->IsFiltered() ? FLinearColor(1.0f, 1.0f, 1.0f, 0.5f) : FLinearColor(1.0f, 1.0f, 1.0f, 1.0f);
137 Возвращает TextColor
```

<a id="sym-979858"></a>

## UE::Insights::TimingProfiler::SStatsTableCell::GetExtraColorAndOpacity

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SStatsTableCell.h, строка 140 · function

```
FSlateColor UE::Insights::TimingProfiler::SStatsTableCell::GetExtraColorAndOpacity() const
```

AST · строки 140–147

```
142 Объявляет — const FLinearColor TextColor = StatsNodePtr->IsFiltered() ? FLinearColor(0.5f, 0.5f, 0.5f, 0.5f) : FLinearColor(0.5f, 0.5f, 0.5f, 1.0f);
146 Возвращает TextColor
```

<a id="sym-979859"></a>

## UE::Insights::TimingProfiler::SStatsTableCell::GetStatsColorAndOpacity

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SStatsTableCell.h, строка 149 · function

```
FSlateColor UE::Insights::TimingProfiler::SStatsTableCell::GetStatsColorAndOpacity() const
```

AST · строки 149–158

```
151 Объявляет — const FLinearColor TextColor = StatsNodePtr->IsFiltered() ? FLinearColor(1.0f, 1.0f, 1.0f, 0.5f) : StatsNodePtr->GetAggregatedStats().Count == 0 ? FLinearColor(1.0f, 1.0f, 1.0f, 0.6f) : FLinearColor(1.0f, 1.0f, 1.0f, 1.0f);
157 Возвращает TextColor
```

<a id="sym-979860"></a>

## UE::Insights::TimingProfiler::SStatsTableCell::GetBoxColorAndOpacity

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SStatsTableCell.h, строка 160 · function

```
FSlateColor UE::Insights::TimingProfiler::SStatsTableCell::GetBoxColorAndOpacity() const
```

Возвращает результат StatsNodePtr->GetColor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 160–163

```
162 Возвращает StatsNodePtr->GetColor()
```

<a id="sym-979861"></a>

## UE::Insights::TimingProfiler::SStatsTableCell::GetShadowColorAndOpacity

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SStatsTableCell.h, строка 165 · function

```
FLinearColor UE::Insights::TimingProfiler::SStatsTableCell::GetShadowColorAndOpacity() const
```

AST · строки 165–172

```
167 Объявляет — const FLinearColor ShadowColor = StatsNodePtr->IsFiltered() ? FLinearColor(0.f, 0.f, 0.f, 0.25f) : FLinearColor(0.0f, 0.0f, 0.0f, 0.5f);
171 Возвращает ShadowColor
```

<a id="sym-979862"></a>

## UE::Insights::TimingProfiler::SStatsTableRow::Construct

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SStatsTableRow.cpp, строка 29 · function

```
BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION void UE::Insights::TimingProfiler::SStatsTableRow::Construct(const FArguments & InArgs,const TSharedRef<STableViewBase> & InOwnerTableView)
```

AST · строки 29–46

```
31 Записывает в OnShouldBeEnabled значение InArgs._OnShouldBeEnabled
32 Записывает в IsColumnVisibleDelegate значение InArgs._OnIsColumnVisible
33 Записывает в GetColumnOutlineHAlignmentDelegate значение InArgs._OnGetColumnOutlineHAlignmentDelegate
34 Записывает в SetHoveredCellDelegate значение InArgs._OnSetHoveredCell
36 Записывает в HighlightText значение InArgs._HighlightText
38 Записывает в TablePtr значение InArgs._TablePtr
39 Записывает в StatsNodePtr значение InArgs._StatsNodePtr
41 Записывает в RowToolTip значение MakeShared<SStatsCounterTableRowToolTip>(StatsNodePtr)
43 Вызывает SetEnabled(TAttribute<bool>(this, &SStatsTableRow::HandleShouldBeEnabled))
45 Вызывает SMultiColumnTableRow<FStatsNodePtr>::Construct(SMultiColumnTableRow<FStatsNodePtr>::FArguments(), InOwnerTableView)
```

<a id="sym-979863"></a>

## UE::Insights::TimingProfiler::SStatsTableRow::GenerateWidgetForColumn

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SStatsTableRow.cpp, строка 50 · function

```
TSharedRef<SWidget> UE::Insights::TimingProfiler::SStatsTableRow::GenerateWidgetForColumn(const FName & ColumnId)
```

AST · строки 50–85

```
52 Объявляет — TSharedPtr<FTableColumn> ColumnPtr = TablePtr->FindColumnChecked(ColumnId);
54 Возвращает SNew(SOverlay) .Visibility(EVisibility::SelfHitTestInvisible) +SOverlay::Slot() .Padding(0.0f) [ SNew(SImage) .Image(FInsightsStyle::GetBrush("TreeTable.RowBackground")) .ColorAndOpacity(this, &SStatsTableRow::GetBackgroundColorAndOpacity) ] +SOverlay::Slot() .Padding(0.0f) [ SNew(SImage) .Image(this, &SStatsTableRow::GetOutlineBrush, ColumnId) .ColorAndOpacity(this, &SStatsTableRow::GetOutlineColorAndOpacity) ] +SOverlay::Slot() [ SNew(SStatsTableCell, SharedThis(this)) .Visibility(this, &SStatsTableRow::IsColumnVisible, ColumnId) .TablePtr(TablePtr) .ColumnPtr(ColumnPtr) .StatsNodePtr(StatsNodePtr) .HighlightText(HighlightText) .IsNameColumn(ColumnPtr->IsHierarchy()) .OnSetHoveredCell(this, &SStatsTableRow::OnSetHoveredCell) ]
```

<a id="sym-979864"></a>

## UE::Insights::TimingProfiler::SStatsTableRow::OnDragDetected

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SStatsTableRow.cpp, строка 91 · function

```
END_SLATE_FUNCTION_BUILD_OPTIMIZATION FReply UE::Insights::TimingProfiler::SStatsTableRow::OnDragDetected(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 91–94

```
93 Возвращает SMultiColumnTableRow<FStatsNodePtr>::OnDragDetected(MyGeometry, MouseEvent)
```

<a id="sym-979865"></a>

## UE::Insights::TimingProfiler::SStatsTableRow::GetRowToolTip

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SStatsTableRow.cpp, строка 98 · function

```
TSharedRef<IToolTip> UE::Insights::TimingProfiler::SStatsTableRow::GetRowToolTip() const
```

Возвращает результат RowToolTip.ToSharedRef без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 98–101

```
100 Возвращает RowToolTip.ToSharedRef()
```

<a id="sym-979866"></a>

## UE::Insights::TimingProfiler::SStatsTableRow::InvalidateContent

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SStatsTableRow.cpp, строка 105 · function

```
void UE::Insights::TimingProfiler::SStatsTableRow::InvalidateContent()
```

Передаёт управление RowToolTip->InvalidateWidget без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 105–108

```
107 Вызывает RowToolTip->InvalidateWidget()
```

<a id="sym-979867"></a>

## UE::Insights::TimingProfiler::SStatsTableRow::GetBackgroundColorAndOpacity

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SStatsTableRow.cpp, строка 112 · function

```
FSlateColor UE::Insights::TimingProfiler::SStatsTableRow::GetBackgroundColorAndOpacity() const
```

AST · строки 112–127

```
114 Если (StatsNodePtr->GetType() == EStatsNodeType::Group)
116   Возвращает FLinearColor(0.0f, 0.0f, 0.5f, 1.0f)
118 Иначе
120   Выбор ветви — switch (StatsNodePtr->GetDataType())
122     Ветка EStatsNodeDataType::Double
122       Возвращает FLinearColor(0.05f, 0.05f, 0.0f, 1.0f)
123     Ветка EStatsNodeDataType::Int64
123       Возвращает FLinearColor(0.01f, 0.01f, 0.0f, 1.0f)
124     Ветка default
124       Возвращает FLinearColor(0.0f, 0.0f, 0.0f, 1.0f)
```

<a id="sym-979868"></a>

## UE::Insights::TimingProfiler::SStatsTableRow::GetBackgroundColorAndOpacity

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SStatsTableRow.cpp, строка 131 · function

```
FSlateColor UE::Insights::TimingProfiler::SStatsTableRow::GetBackgroundColorAndOpacity(double Time) const
```

AST · строки 131–138

```
133 Объявляет — const FLinearColor Color = Time > FTimeValue::Second ? FLinearColor(0.3f, 0.0f, 0.0f, 1.0f) : Time > FTimeValue::Millisecond ? FLinearColor(0.3f, 0.1f, 0.0f, 1.0f) : Time > FTimeValue::Microsecond ? FLinearColor(0.0f, 0.1f, 0.0f, 1.0f) : FLinearColor(0.0f, 0.0f, 0.0f, 1.0f);
137 Возвращает Color
```

<a id="sym-979869"></a>

## UE::Insights::TimingProfiler::SStatsTableRow::GetOutlineColorAndOpacity

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SStatsTableRow.cpp, строка 142 · function

```
FSlateColor UE::Insights::TimingProfiler::SStatsTableRow::GetOutlineColorAndOpacity() const
```

Возвращает результат FLinearColor с аргументами 0.0f, 0.0f, 0.0f, 0.0f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 142–145

```
144 Возвращает FLinearColor(0.0f, 0.0f, 0.0f, 0.0f)
```

<a id="sym-979870"></a>

## UE::Insights::TimingProfiler::SStatsTableRow::GetOutlineBrush

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SStatsTableRow.cpp, строка 149 · function

```
const FSlateBrush * UE::Insights::TimingProfiler::SStatsTableRow::GetOutlineBrush(const FName ColumnId) const
```

AST · строки 149–157

```
151 Объявляет — EHorizontalAlignment HAlign = HAlign_Center;
152 Если (GetColumnOutlineHAlignmentDelegate.IsBound())
154   Записывает в HAlign значение GetColumnOutlineHAlignmentDelegate.Execute(ColumnId)
156 Возвращает FInsightsStyle::GetOutlineBrush(HAlign)
```

<a id="sym-979871"></a>

## UE::Insights::TimingProfiler::SStatsTableRow::HandleShouldBeEnabled

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SStatsTableRow.cpp, строка 161 · function

```
bool UE::Insights::TimingProfiler::SStatsTableRow::HandleShouldBeEnabled() const
```

AST · строки 161–172

```
163 Если (StatsNodePtr->IsGroup())
165   Возвращает true
167 Если (OnShouldBeEnabled.IsBound())
169   Возвращает OnShouldBeEnabled.Execute(StatsNodePtr)
171 Возвращает false
```

<a id="sym-979872"></a>

## UE::Insights::TimingProfiler::SStatsTableRow::IsColumnVisible

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SStatsTableRow.cpp, строка 176 · function

```
EVisibility UE::Insights::TimingProfiler::SStatsTableRow::IsColumnVisible(const FName ColumnId) const
```

AST · строки 176–184

```
178 Объявляет — EVisibility Result = EVisibility::Collapsed;
179 Если (IsColumnVisibleDelegate.IsBound())
181   Записывает в Result значение IsColumnVisibleDelegate.Execute(ColumnId) ? EVisibility::Visible : EVisibility::Collapsed
183 Возвращает Result
```

<a id="sym-979873"></a>

## UE::Insights::TimingProfiler::SStatsTableRow::OnSetHoveredCell

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SStatsTableRow.cpp, строка 188 · function

```
void UE::Insights::TimingProfiler::SStatsTableRow::OnSetHoveredCell(TSharedPtr<FTable> InTablePtr,TSharedPtr<FTableColumn> InColumnPtr,FStatsNodePtr InStatsNodePtr)
```

Передаёт управление SetHoveredCellDelegate.ExecuteIfBound с аргументами InTablePtr, InColumnPtr, InStatsNodePtr. Сам вызов записан как отдельная инструкция.

AST · строки 188–191

```
190 Вызывает SetHoveredCellDelegate.ExecuteIfBound(InTablePtr, InColumnPtr, InStatsNodePtr)
```

<a id="sym-979874"></a>

## UE::Insights::TimingProfiler::DECLARE_DELEGATE_RetVal_OneParam

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SStatsTableRow.h, строка 29 · prototype

```
UE::Insights::TimingProfiler::DECLARE_DELEGATE_RetVal_OneParam(bool,FStatsNodeShouldBeEnabledDelegate,FStatsNodePtr)
```

Явное объявление · строки 29–29

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FStatsNodeShouldBeEnabledDelegate,FStatsNodePtr). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-979875"></a>

## UE::Insights::TimingProfiler::DECLARE_DELEGATE_RetVal_OneParam

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SStatsTableRow.h, строка 30 · prototype

```
UE::Insights::TimingProfiler::DECLARE_DELEGATE_RetVal_OneParam(bool,FIsColumnVisibleDelegate,const FName)
```

Явное объявление · строки 30–30

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FIsColumnVisibleDelegate,const FName). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-979876"></a>

## UE::Insights::TimingProfiler::DECLARE_DELEGATE_RetVal_OneParam

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SStatsTableRow.h, строка 31 · prototype

```
UE::Insights::TimingProfiler::DECLARE_DELEGATE_RetVal_OneParam(EHorizontalAlignment,FGetColumnOutlineHAlignmentDelegate,const FName)
```

Явное объявление · строки 31–31

```
Объявляет одноадресный делегат. Аргументы объявления — (EHorizontalAlignment,FGetColumnOutlineHAlignmentDelegate,const FName). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-979877"></a>

## UE::Insights::TimingProfiler::DECLARE_DELEGATE_ThreeParams

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SStatsTableRow.h, строка 32 · prototype

```
UE::Insights::TimingProfiler::DECLARE_DELEGATE_ThreeParams(FSetHoveredStatsTableCell,TSharedPtr<FTable>,TSharedPtr<FTableColumn>,FStatsNodePtr)
```

Явное объявление · строки 32–32

```
Объявляет одноадресный делегат. Аргументы объявления — (FSetHoveredStatsTableCell,TSharedPtr<FTable>,TSharedPtr<FTableColumn>,FStatsNodePtr). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:66  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type))
```

<a id="sym-979878"></a>

## UE::Insights::TimingProfiler::SStatsTableRow::SLATE_BEGIN_ARGS

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SStatsTableRow.h, строка 38 · function

```
UE::Insights::TimingProfiler::SStatsTableRow::SLATE_BEGIN_ARGS(SStatsTableRow)
```

AST · строки 38–38

```
38 Пустое тело функции.
```

<a id="sym-979879"></a>

## UE::Insights::TimingProfiler::SStatsTableRow::Construct

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SStatsTableRow.h, строка 49 · prototype

```
void UE::Insights::TimingProfiler::SStatsTableRow::Construct(const FArguments & InArgs,const TSharedRef<STableViewBase> & InOwnerTableView)
```

Реализация для этой записи пока не установлена.

<a id="sym-979880"></a>

## UE::Insights::TimingProfiler::SStatsTableRow::GenerateWidgetForColumn

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SStatsTableRow.h, строка 51 · prototype

```
TSharedRef<SWidget> UE::Insights::TimingProfiler::SStatsTableRow::GenerateWidgetForColumn(const FName & ColumnId)
```

[Разбор связанной реализации](symbols-0980.md#sym-979863)

<a id="sym-979881"></a>

## UE::Insights::TimingProfiler::SStatsTableRow::OnDragDetected

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SStatsTableRow.h, строка 67 · prototype

```
FReply UE::Insights::TimingProfiler::SStatsTableRow::OnDragDetected(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

Комментарий исходника

```
Called when Slate detects that a widget started to be dragged.
Usage:
A widget can ask Slate to detect a drag.
OnMouseDown() reply with FReply::Handled().DetectDrag(SharedThis(this)).
Slate will either send an OnDragDetected() event or do nothing.
If the user releases a mouse button or leaves the widget before
a drag is triggered (maybe user started at the very edge) then no event will be
sent.

@param  InMyGeometry  Widget geometry
@param  InMouseEvent  MouseMove that triggered the drag
```

<a id="sym-979882"></a>

## UE::Insights::TimingProfiler::SStatsTableRow::GetRowToolTip

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SStatsTableRow.h, строка 69 · prototype

```
TSharedRef<IToolTip> UE::Insights::TimingProfiler::SStatsTableRow::GetRowToolTip() const
```

[Разбор связанной реализации](symbols-0980.md#sym-979865)

<a id="sym-979883"></a>

## UE::Insights::TimingProfiler::SStatsTableRow::InvalidateContent

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SStatsTableRow.h, строка 70 · prototype

```
void UE::Insights::TimingProfiler::SStatsTableRow::InvalidateContent()
```

[Разбор связанной реализации](symbols-0980.md#sym-979866)

<a id="sym-979884"></a>

## UE::Insights::TimingProfiler::SStatsTableRow::GetBackgroundColorAndOpacity

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SStatsTableRow.h, строка 73 · prototype

```
FSlateColor UE::Insights::TimingProfiler::SStatsTableRow::GetBackgroundColorAndOpacity() const
```

[Разбор связанной реализации](symbols-0980.md#sym-979867)

<a id="sym-979885"></a>

## UE::Insights::TimingProfiler::SStatsTableRow::GetBackgroundColorAndOpacity

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SStatsTableRow.h, строка 74 · prototype

```
FSlateColor UE::Insights::TimingProfiler::SStatsTableRow::GetBackgroundColorAndOpacity(double Time) const
```

[Разбор связанной реализации](symbols-0980.md#sym-979868)

<a id="sym-979886"></a>

## UE::Insights::TimingProfiler::SStatsTableRow::GetOutlineColorAndOpacity

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SStatsTableRow.h, строка 75 · prototype

```
FSlateColor UE::Insights::TimingProfiler::SStatsTableRow::GetOutlineColorAndOpacity() const
```

[Разбор связанной реализации](symbols-0980.md#sym-979869)

<a id="sym-979887"></a>

## UE::Insights::TimingProfiler::SStatsTableRow::GetOutlineBrush

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SStatsTableRow.h, строка 76 · prototype

```
const FSlateBrush * UE::Insights::TimingProfiler::SStatsTableRow::GetOutlineBrush(const FName ColumnId) const
```

[Разбор связанной реализации](symbols-0980.md#sym-979870)

<a id="sym-979888"></a>

## UE::Insights::TimingProfiler::SStatsTableRow::HandleShouldBeEnabled

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SStatsTableRow.h, строка 77 · prototype

```
bool UE::Insights::TimingProfiler::SStatsTableRow::HandleShouldBeEnabled() const
```

[Разбор связанной реализации](symbols-0980.md#sym-979871)

<a id="sym-979889"></a>

## UE::Insights::TimingProfiler::SStatsTableRow::IsColumnVisible

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SStatsTableRow.h, строка 78 · prototype

```
EVisibility UE::Insights::TimingProfiler::SStatsTableRow::IsColumnVisible(const FName ColumnId) const
```

[Разбор связанной реализации](symbols-0980.md#sym-979872)

<a id="sym-979890"></a>

## UE::Insights::TimingProfiler::SStatsTableRow::OnSetHoveredCell

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SStatsTableRow.h, строка 79 · prototype

```
void UE::Insights::TimingProfiler::SStatsTableRow::OnSetHoveredCell(TSharedPtr<FTable> InTablePtr,TSharedPtr<FTableColumn> InColumnPtr,FStatsNodePtr InStatsNodePtr)
```

[Разбор связанной реализации](symbols-0980.md#sym-979873)

<a id="sym-979891"></a>

## UE::Insights::TimingProfiler::FStatsViewCommands::FStatsViewCommands

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SStatsView.cpp, строка 69 · function

```
UE::Insights::TimingProfiler::FStatsViewCommands::FStatsViewCommands()
```

AST · строки 69–76

```
70 Инициализирует — : TCommands<FStatsViewCommands>( TEXT("CountersViewCommands"), NSLOCTEXT("Contexts", "CountersViewCommands", "Insights - Counters View"), NAME_None, FInsightsStyle::GetStyleSetName())
75 Пустое тело функции.
```

<a id="sym-979892"></a>

## UE::Insights::TimingProfiler::FStatsViewCommands::~FStatsViewCommands

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SStatsView.cpp, строка 78 · function

```
UE::Insights::TimingProfiler::FStatsViewCommands::~FStatsViewCommands()
```

AST · строки 78–80

```
79 Пустое тело функции.
```

<a id="sym-979893"></a>

## UE::Insights::TimingProfiler::FStatsViewCommands::RegisterCommands

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SStatsView.cpp, строка 84 · function

```
UE_DISABLE_OPTIMIZATION_SHIP void UE::Insights::TimingProfiler::FStatsViewCommands::RegisterCommands()
```

AST · строки 84–133

```
86 Вызывает UI_COMMAND(Command_GenerateNewColor, "Generate New Color", "Generates a new random color for the selected counters.", EUserInterfaceActionType::Button, FInputChord())
92 Вызывает UI_COMMAND(Command_EditColor, "Edit Color...", "Changes color for the selected counters.", EUserInterfaceActionType::Button, FInputChord())
98 Вызывает UI_COMMAND(Command_CopyToClipboard, "Copy To Clipboard", "Copies the selection (counters and their aggregated statistics) to clipboard.", EUserInterfaceActionType::Button, FInputChord(EModifierKey::Control, EKeys::C))
104 Вызывает UI_COMMAND(Command_CopyNameToClipboard, "Copy Name To Clipboard", "Copies the name of the selected counter to the clipboard.", EUserInterfaceActionType::Button, FInputChord(EModifierKey::Control | EModifierKey::Shift, EKeys::C))
110 Вызывает UI_COMMAND(Command_Export, "Export...", "Exports the selection (counters and their aggregated statistics) to a text file (tab-separated values or comma-separated values).", EUserInterfaceActionType::Button, FInputChord(EModifierKey::Control, EKeys::S))
116 Вызывает UI_COMMAND(Command_ExportValues, "Export Values...", "Exports the values of the selected counter to a text file (tab-separated values or comma-separated values).\nExports the values only in the selected time region (if any) or the entire session if no time region is selected.", EUserInterfaceActionType::Button, FInputChord())
122 Вызывает UI_COMMAND(Command_ExportOps, "Export Operations...", "Exports the incremental operations/values of the selected counter to a text file (tab-separated values or comma-separated values).\nExports the ops/values only in the selected time region (if any) or the entire session if no time region is selected.", EUserInterfaceActionType::Button, FInputChord())
128 Вызывает UI_COMMAND(Command_ExportCounters, "Export Counters...", "Exports the list of counters to a text file (tab-separated values or comma-separated values).", EUserInterfaceActionType::Button, FInputChord())
```

<a id="sym-979894"></a>

## UE::Insights::TimingProfiler::SStatsView::SStatsView

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SStatsView.cpp, строка 150 · function

```
UE::Insights::TimingProfiler::SStatsView::SStatsView()
```

AST · строки 150–158

```
151 Инициализирует — : Table(MakeShared<FTable>()) , ColumnBeingSorted(GetDefaultColumnBeingSorted()) , ColumnSortMode(GetDefaultColumnSortMode()) , Aggregator(MakeShared<FCounterAggregator>())
156 Вызывает FMemory::Memset(FilterByNodeType, 1)
157 Вызывает FMemory::Memset(FilterByDataType, 1)
```

<a id="sym-979895"></a>

## UE::Insights::TimingProfiler::SStatsView::~SStatsView

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SStatsView.cpp, строка 162 · function

```
UE::Insights::TimingProfiler::SStatsView::~SStatsView()
```

AST · строки 162–174

```
165 Если (FInsightsManager::Get().IsValid())
167   Вызывает FInsightsManager::Get()->GetSessionChangedEvent().RemoveAll(this)
168   Вызывает FInsightsManager::Get()->GetSessionAnalysisCompletedEvent().RemoveAll(this)
171 Вызывает FStatsViewCommands::Unregister()
173 Вызывает Session.Reset()
```

<a id="sym-979896"></a>

## UE::Insights::TimingProfiler::SStatsView::InitCommandList

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SStatsView.cpp, строка 178 · function

```
void UE::Insights::TimingProfiler::SStatsView::InitCommandList()
```

AST · строки 178–190

```
180 Вызывает FStatsViewCommands::Register()
181 Записывает в CommandList значение MakeShared<FUICommandList>()
182 Вызывает CommandList->MapAction(FStatsViewCommands::Get().Command_GenerateNewColor, FExecuteAction::CreateSP(this, &SStatsView::ContextMenu_GenerateNewColor_Execute), FCanExecuteAction::CreateSP(this, &SStatsView::ContextMenu_GenerateNewColor_CanExecute))
183 Вызывает CommandList->MapAction(FStatsViewCommands::Get().Command_EditColor, FExecuteAction::CreateSP(this, &SStatsView::ContextMenu_EditColor_Execute), FCanExecuteAction::CreateSP(this, &SStatsView::ContextMenu_EditColor_CanExecute))
184 Вызывает CommandList->MapAction(FStatsViewCommands::Get().Command_CopyToClipboard, FExecuteAction::CreateSP(this, &SStatsView::ContextMenu_CopySelectedToClipboard_Execute), FCanExecuteAction::CreateSP(this, &SStatsView::ContextMenu_CopySelectedToClipboard_CanExecute))
185 Вызывает CommandList->MapAction(FStatsViewCommands::Get().Command_CopyNameToClipboard, FExecuteAction::CreateSP(this, &SStatsView::ContextMenu_CopySelectedNameToClipboard_Execute), FCanExecuteAction::CreateSP(this, &SStatsView::ContextMenu_CopySelectedNameToClipboard_CanExecute))
186 Вызывает CommandList->MapAction(FStatsViewCommands::Get().Command_Export, FExecuteAction::CreateSP(this, &SStatsView::ContextMenu_Export_Execute), FCanExecuteAction::CreateSP(this, &SStatsView::ContextMenu_Export_CanExecute))
187 Вызывает CommandList->MapAction(FStatsViewCommands::Get().Command_ExportValues, FExecuteAction::CreateSP(this, &SStatsView::ContextMenu_ExportValues_Execute), FCanExecuteAction::CreateSP(this, &SStatsView::ContextMenu_ExportValues_CanExecute))
188 Вызывает CommandList->MapAction(FStatsViewCommands::Get().Command_ExportOps, FExecuteAction::CreateSP(this, &SStatsView::ContextMenu_ExportOps_Execute), FCanExecuteAction::CreateSP(this, &SStatsView::ContextMenu_ExportOps_CanExecute))
189 Вызывает CommandList->MapAction(FStatsViewCommands::Get().Command_ExportCounters, FExecuteAction::CreateSP(this, &SStatsView::ContextMenu_ExportCounters_Execute), FCanExecuteAction::CreateSP(this, &SStatsView::ContextMenu_ExportCounters_CanExecute))
```

<a id="sym-979897"></a>

## UE::Insights::TimingProfiler::SStatsView::Construct

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SStatsView.cpp, строка 195 · function

```
BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION void UE::Insights::TimingProfiler::SStatsView::Construct(const FArguments & InArgs)
```

AST · строки 195–403

```
197 Вызывает SAssignNew(ExternalScrollbar, SScrollBar) .AlwaysShowScrollbar(true)
200 Операция — ChildSlot [ SNew(SVerticalBox) + SVerticalBox::Slot() .VAlign(VAlign_Center) .AutoHeight() .Padding(2.0f, 2.0f, 2.0f, 2.0f) [ SNew(SVerticalBox) + SVerticalBox::Slot() .VAlign(VAlign_Center) .Padding(2.0f) .AutoHeight() [ SNew(SHorizontalBox) // Search box + SHorizontalBox::Slot() .Padding(2.0f) .FillWidth(1.0f) .VAlign(VAlign_Center) [ SAssignNew(SearchBox, SSearchBox) .HintText(LOCTEXT("SearchBoxHint", "Search counters or groups")) .OnTextChanged(this, &SStatsView::SearchBox_OnTextChanged) .IsEnabled(this, &SStatsView::SearchBox_IsEnabled) .ToolTipText(LOCTEXT("FilterSearchHint", "Type here to search counter or group.")) ] // Filter by type (Int64) + SHorizontalBox::Slot() .Padding(4.0f, 0.0f, 4.0f, 0.0f) .AutoWidth() .VAlign(VAlign_Center) [ GetToggleButtonForDataType(EStatsNodeDataType::Int64) ] // Filter by type (Double) + SHorizontalBox::Slot() .Padding(4.0f, 0.0f, 4.0f, 0.0f) .AutoWidth() .VAlign(VAlign_Center) [ GetToggleButtonForDataType(EStatsNodeDataType::Double) ] // Filter out counters with zero instance count + SHorizontalBox::Slot() .Padding(2.0f) .AutoWidth() .VAlign(VAlign_Center) [ SNew(SCheckBox) .Style(FAppStyle::Get(), "ToggleButtonCheckbox") .HAlign(HAlign_Center) .Padding(3.0f) .OnCheckStateChanged(this, &SStatsView::FilterOutZeroCountStats_OnCheckStateChanged) .IsChecked(this, &SStatsView::FilterOutZeroCountStats_IsChecked) .ToolTipText(LOCTEXT("FilterOutZeroCountStats_Tooltip", "Filter out the counters having zero total instance count (aggregated stats).")) [ SNew(SImage) .Image(FInsightsStyle::Get().GetBrush("Icons.ZeroCountFilter")) ] ] ] // Group by + SVerticalBox::Slot() .VAlign(VAlign_Center) .Padding(2.0f) .AutoHeight() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .Padding(0.0f, 0.0f, 4.0f, 0.0f) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(LOCTEXT("GroupByText", "Group by")) ] + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(SBox) .MinDesiredWidth(128.0f) [ SAssignNew(GroupByComboBox, SComboBox<TSharedPtr<EStatsGroupingMode>>) .ToolTipText(this, &SStatsView::GroupBy_GetSelectedTooltipText) .OptionsSource(&GroupByOptionsSource) .OnSelectionChanged(this, &SStatsView::GroupBy_OnSelectionChanged) .OnGenerateWidget(this, &SStatsView::GroupBy_OnGenerateWidget) [ SNew(STextBlock) .Text(this, &SStatsView::GroupBy_GetSelectedText) ] ] ] ] ] // Tree view + SVerticalBox::Slot() .FillHeight(1.0f) .Padding(0.0f, 2.0f, 0.0f, 0.0f) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .FillWidth(1.0f) .Padding(0.0f) [ SNew(SOverlay) + SOverlay::Slot() .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) [ SAssignNew(TreeView, STreeView<FStatsNodePtr>) .ExternalScrollbar(ExternalScrollbar) .SelectionMode(ESelectionMode::Multi) .TreeItemsSource(&FilteredGroupNodes) .OnGetChildren(this, &SStatsView::TreeView_OnGetChildren) .OnGenerateRow(this, &SStatsView::TreeView_OnGenerateRow) .OnSelectionChanged(this, &SStatsView::TreeView_OnSelectionChanged) .OnMouseButtonDoubleClick(this, &SStatsView::TreeView_OnMouseButtonDoubleClick) .OnContextMenuOpening(FOnContextMenuOpening::CreateSP(this, &SStatsView::TreeView_GetMenuContent)) .HeaderRow ( SAssignNew(TreeViewHeaderRow, SHeaderRow) .Visibility(EVisibility::Visible) ) ] + SOverlay::Slot() .HAlign(HAlign_Right) .VAlign(VAlign_Bottom) .Padding(16.0f) [ SAssignNew(AsyncOperationStatus, SAsyncOperationStatus, Aggregator) ] ] + SHorizontalBox::Slot() .AutoWidth() .Padding(0.0f) [ SNew(SBox) .WidthOverride(FOptionalSize(13.0f)) [ ExternalScrollbar.ToSharedRef() ] ] ] // Status bar + SVerticalBox::Slot() .AutoHeight() .HAlign(HAlign_Fill) .Padding(0.0f) [ SNew(SBorder) .BorderImage(FAppStyle::Get().GetBrush("WhiteBrush")) .BorderBackgroundColor(FLinearColor(0.05f, 0.1f, 0.2f, 1.0f)) .HAlign(HAlign_Center) [ SNew(STextBlock) .Margin(FMargin(4.0f, 1.0f, 4.0f, 1.0f)) .Text(LOCTEXT("EmptyAggregationNote", "Please select a time range to update the aggregated statistics!")) .ColorAndOpacity(FLinearColor(1.0f, 0.75f, 0.5f, 1.0f)) .Visibility_Lambda([this]() { return Aggregator->IsEmptyTimeInterval() && !Aggregator->IsRunning() ? EVisibility::Visible : EVisibility::Collapsed; }) ] ] ]
385 Вызывает InitializeAndShowHeaderColumns()
388 Записывает в TextFilter значение MakeShared<FStatsNodeTextFilter>(FStatsNodeTextFilter::FItemToStringArray::CreateSP(this, &SStatsView::HandleItemToStringArray))
389 Записывает в Filters значение MakeShared<FStatsNodeFilterCollection>()
390 Вызывает Filters->Add(TextFilter)
392 Вызывает CreateGroupByOptionsSources()
393 Вызывает CreateSortings()
395 Вызывает InitCommandList()
398 Вызывает FInsightsManager::Get()->GetSessionChangedEvent().AddSP(this, &SStatsView::InsightsManager_OnSessionChanged)
399 Вызывает FInsightsManager::Get()->GetSessionAnalysisCompletedEvent().AddSP(this, &SStatsView::InsightsManager_OnSessionAnalysisCompleted)
402 Вызывает InsightsManager_OnSessionChanged()
```

<a id="sym-979898"></a>

## UE::Insights::TimingProfiler::SStatsView::Construct::__anon439e8f310102

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SStatsView.cpp, строка 377 · function

```
UE::Insights::TimingProfiler::SStatsView::Construct::__anon439e8f310102()
```

Лямбда AST · строки 377–380

```
376 Захват лямбды — [this]
378 Возвращает Aggregator->IsEmptyTimeInterval() && !Aggregator->IsRunning() ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-979899"></a>

## UE::Insights::TimingProfiler::SStatsView::TreeView_GetMenuContent

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SStatsView.cpp, строка 408 · function

```
END_SLATE_FUNCTION_BUILD_OPTIMIZATION TSharedPtr<SWidget> UE::Insights::TimingProfiler::SStatsView::TreeView_GetMenuContent()
```

AST · строки 408–598

```
410 Объявляет — int32 NumSelectedNodes = TreeView->GetNumItemsSelected();
411 Объявляет — FStatsNodePtr SingleSelectedNode;
412 Объявляет — bool bIsValidNode = false;
414 Если (NumSelectedNodes == 1)
416   Объявляет — TArray<FStatsNodePtr> SelectedNodes = TreeView->GetSelectedItems();
417   Вызывает check(SelectedNodes.Num() == 1)
418   Записывает в SingleSelectedNode значение SelectedNodes[0]
419   Если (SingleSelectedNode.IsValid())
421     Записывает в bIsValidNode значение (SingleSelectedNode->GetType() != EStatsNodeType::Group)
423   Иначе
425     Записывает в NumSelectedNodes значение 0
429 Объявляет — FText SelectionStr;
430 Если (NumSelectedNodes == 0)
432   Записывает в SelectionStr значение LOCTEXT("NothingSelected", "Nothing selected")
434 Иначе
434   Если (NumSelectedNodes == 1)
436     Вызывает check(SingleSelectedNode.IsValid())
437     Объявляет — FString ItemName = SingleSelectedNode->GetDisplayName().ToString();
438     Объявляет — const int32 MaxStringLen = 64;
439     Если (ItemName.Len() > MaxStringLen)
441       Записывает в ItemName значение ItemName.Left(MaxStringLen) + TEXT("...")
443     Записывает в SelectionStr значение FText::FromString(ItemName)
445   Иначе
447     Записывает в SelectionStr значение FText::Format(LOCTEXT("MultipleSelection_Fmt", "{0} selected items"), FText::AsNumber(NumSelectedNodes))
450 Объявляет — const bool bShouldCloseWindowAfterMenuSelection = true;
451 Объявляет — FMenuBuilder MenuBuilder(bShouldCloseWindowAfterMenuSelection, CommandList.ToSharedRef());
454 Вызывает MenuBuilder.BeginSection("Selection", LOCTEXT("ContextMenu_Section_Selection", "Selection"))
456 Операция — struct FLocal { static bool ReturnFalse() { return false; } }
464 Объявляет — FUIAction DummyUIAction;
465 Записывает в DummyUIAction.CanExecuteAction значение FCanExecuteAction::CreateStatic(&FLocal::ReturnFalse)
466 Вызывает MenuBuilder.AddMenuEntry ( SelectionStr, LOCTEXT("ContextMenu_Selection", "Currently selected items"), FSlateIcon(), DummyUIAction, NAME_None, EUserInterfaceActionType::Button )
476 Вызывает MenuBuilder.EndSection()
479 Вызывает MenuBuilder.BeginSection("CounterOptions", LOCTEXT("ContextMenu_Section_CounterOptions", "Counter Options"))
481 Объявляет — auto CanExecute = [this, bIsValidNode]() { return bIsValidNode && GetTimingView().IsValid(); };
488 Объявляет — FUIAction Action_ToggleCounterInGraphTrack;
489 Записывает в Action_ToggleCounterInGraphTrack.CanExecuteAction значение FCanExecuteAction::CreateLambda(CanExecute)
490 Записывает в Action_ToggleCounterInGraphTrack.ExecuteAction значение FExecuteAction::CreateSP(this, &SStatsView::ToggleTimingViewMainGraphEventSeries, SingleSelectedNode)
492 Если (bIsValidNode && IsSeriesInTimingViewMainGraph(SingleSelectedNode))
495   Вызывает MenuBuilder.AddMenuEntry ( LOCTEXT("ContextMenu_RemoveFromGraphTrack", "Remove series from graph track"), LOCTEXT("ContextMenu_RemoveFromGraphTrack_Desc", "Removes the series containing event instances of the selected counter from the Main Graph track."), FSlateIcon(FInsightsStyle::GetStyleSetName(), "Icons.RemoveGraphSeries"), Action_ToggleCounterInGraphTrack, NAME_None, EUserInterfaceActionType::Button )
505 Иначе
507   Вызывает MenuBuilder.AddMenuEntry ( LOCTEXT("ContextMenu_AddToGraphTrack", "Add series to graph track"), LOCTEXT("ContextMenu_AddToGraphTrack_Desc", "Adds a series containing event instances of the selected counter to the Main Graph track."), FSlateIcon(FInsightsStyle::GetStyleSetName(), "Icons.AddGraphSeries"), Action_ToggleCounterInGraphTrack, NAME_None, EUserInterfaceActionType::Button )
519 Вызывает MenuBuilder.AddMenuEntry ( FStatsViewCommands::Get().Command_GenerateNewColor, NAME_None, TAttribute<FText>(), TAttribute<FText>(), FSlateIcon(FAppStyle::Get().GetStyleSetName(), "Icons.Refresh") )
528 Вызывает MenuBuilder.AddMenuEntry ( FStatsViewCommands::Get().Command_EditColor, NAME_None, TAttribute<FText>(), TAttribute<FText>(), FSlateIcon(FAppStyle::Get().GetStyleSetName(), "Icons.EyeDropper") )
537 Вызывает MenuBuilder.EndSection()
539 Вызывает MenuBuilder.BeginSection("Misc", LOCTEXT("ContextMenu_Section_Misc", "Miscellaneous"))
541 Вызывает MenuBuilder.AddMenuEntry ( FStatsViewCommands::Get().Command_CopyToClipboard, NAME_None, TAttribute<FText>(), TAttribute<FText>(), FSlateIcon(FAppStyle::Get().GetStyleSetName(), "GenericCommands.Copy") )
550 Вызывает MenuBuilder.AddMenuEntry ( FStatsViewCommands::Get().Command_CopyNameToClipboard, NAME_None, TAttribute<FText>(), TAttribute<FText>(), FSlateIcon(FAppStyle::Get().GetStyleSetName(), "GenericCommands.Copy") )
559 Вызывает MenuBuilder.AddMenuEntry ( FStatsViewCommands::Get().Command_Export, NAME_None, TAttribute<FText>(), TAttribute<FText>(), FSlateIcon(FAppStyle::Get().GetStyleSetName(), "Icons.Save") )
568 Вызывает MenuBuilder.AddMenuEntry ( FStatsViewCommands::Get().Command_ExportValues, NAME_None, TAttribute<FText>(), TAttribute<FText>(), FSlateIcon(FAppStyle::Get().GetStyleSetName(), "Icons.Save") )
577 Вызывает MenuBuilder.AddMenuEntry ( FStatsViewCommands::Get().Command_ExportOps, NAME_None, TAttribute<FText>(), TAttribute<FText>(), FSlateIcon(FAppStyle::Get().GetStyleSetName(), "Icons.Save") )
586 Вызывает MenuBuilder.AddMenuEntry ( FStatsViewCommands::Get().Command_ExportCounters, NAME_None, TAttribute<FText>(), TAttribute<FText>(), FSlateIcon(FAppStyle::Get().GetStyleSetName(), "Icons.Save") )
595 Вызывает MenuBuilder.EndSection()
597 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-979900"></a>

## UE::Insights::TimingProfiler::SStatsView::TreeView_GetMenuContent::FLocal::ReturnFalse

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SStatsView.cpp, строка 458 · function

```
bool UE::Insights::TimingProfiler::SStatsView::TreeView_GetMenuContent::FLocal::ReturnFalse()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 458–461

```
460 Возвращает false
```

<a id="sym-979901"></a>

## UE::Insights::TimingProfiler::SStatsView::TreeView_GetMenuContent::__anon439e8f310202

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SStatsView.cpp, строка 482 · function

```
UE::Insights::TimingProfiler::SStatsView::TreeView_GetMenuContent::__anon439e8f310202()
```

Лямбда AST · строки 482–484

```
481 Захват лямбды — [this, bIsValidNode]
483 Возвращает bIsValidNode && GetTimingView().IsValid()
```

<a id="sym-979902"></a>

## UE::Insights::TimingProfiler::SStatsView::TreeView_BuildSortByMenu

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SStatsView.cpp, строка 602 · function

```
void UE::Insights::TimingProfiler::SStatsView::TreeView_BuildSortByMenu(FMenuBuilder & MenuBuilder)
```

AST · строки 602–667

```
604 Вызывает MenuBuilder.BeginSection("SortColumn", LOCTEXT("ContextMenu_Section_SortColumn", "Sort Column"))
606 Перебор — for (const TSharedRef<FTableColumn>& ColumnRef : Table->GetColumns())
608   Объявляет — const FTableColumn& Column = *ColumnRef;
610   Если (Column.IsVisible() && Column.CanBeSorted())
612     Объявляет — FUIAction Action_SortByColumn ( FExecuteAction::CreateSP(this, &SStatsView::ContextMenu_SortByColumn_Execute, Column.GetId()), FCanExecuteAction::CreateSP(this, &SStatsView::ContextMenu_SortByColumn_CanExecute, Column.GetId()), FIsActionChecked::CreateSP(this, &SStatsView::ContextMenu_SortByColumn_IsChecked, Column.GetId()) );
618     Вызывает MenuBuilder.AddMenuEntry ( Column.GetTitleName(), Column.GetDescription(), FSlateIcon(), Action_SortByColumn, NAME_None, EUserInterfaceActionType::RadioButton )
630 Вызывает MenuBuilder.EndSection()
632 Вызывает MenuBuilder.BeginSection("SortMode", LOCTEXT("ContextMenu_Section_SortMode", "Sort Mode"))
634 Объявляет — FUIAction Action_SortAscending ( FExecuteAction::CreateSP(this, &SStatsView::ContextMenu_SortMode_Execute, EColumnSortMode::Ascending), FCanExecuteAction::CreateSP(this, &SStatsView::ContextMenu_SortMode_CanExecute, EColumnSortMode::Ascending), FIsActionChecked::CreateSP(this, &SStatsView::ContextMenu_SortMode_IsChecked, EColumnSortMode::Ascending) );
640 Вызывает MenuBuilder.AddMenuEntry ( LOCTEXT("ContextMenu_SortAscending", "Sort Ascending"), LOCTEXT("ContextMenu_SortAscending_Desc", "Sorts ascending."), FSlateIcon(FAppStyle::Get().GetStyleSetName(), "Icons.SortUp"), Action_SortAscending, NAME_None, EUserInterfaceActionType::RadioButton )
650 Объявляет — FUIAction Action_SortDescending ( FExecuteAction::CreateSP(this, &SStatsView::ContextMenu_SortMode_Execute, EColumnSortMode::Descending), FCanExecuteAction::CreateSP(this, &SStatsView::ContextMenu_SortMode_CanExecute, EColumnSortMode::Descending), FIsActionChecked::CreateSP(this, &SStatsView::ContextMenu_SortMode_IsChecked, EColumnSortMode::Descending) );
656 Вызывает MenuBuilder.AddMenuEntry ( LOCTEXT("ContextMenu_SortDescending", "Sort Descending"), LOCTEXT("ContextMenu_SortDescending_Desc", "Sorts descending."), FSlateIcon(FAppStyle::Get().GetStyleSetName(), "Icons.SortDown"), Action_SortDescending, NAME_None, EUserInterfaceActionType::RadioButton )
666 Вызывает MenuBuilder.EndSection()
```

<a id="sym-979903"></a>

## UE::Insights::TimingProfiler::SStatsView::TreeView_BuildViewColumnMenu

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SStatsView.cpp, строка 671 · function

```
void UE::Insights::TimingProfiler::SStatsView::TreeView_BuildViewColumnMenu(FMenuBuilder & MenuBuilder)
```

AST · строки 671–697

```
673 Вызывает MenuBuilder.BeginSection("Columns", LOCTEXT("ContextMenu_Section_Columns", "Columns"))
675 Перебор — for (const TSharedRef<FTableColumn>& ColumnRef : Table->GetColumns())
677   Объявляет — const FTableColumn& Column = *ColumnRef;
679   Объявляет — FUIAction Action_ToggleColumn ( FExecuteAction::CreateSP(this, &SStatsView::ToggleColumnVisibility, Column.GetId()), FCanExecuteAction::CreateSP(this, &SStatsView::CanToggleColumnVisibility, Column.GetId()), FIsActionChecked::CreateSP(this, &SStatsView::IsColumnVisible, Column.GetId()) );
685   Вызывает MenuBuilder.AddMenuEntry ( Column.GetTitleName(), Column.GetDescription(), FSlateIcon(), Action_ToggleColumn, NAME_None, EUserInterfaceActionType::ToggleButton )
696 Вызывает MenuBuilder.EndSection()
```

<a id="sym-979904"></a>

## UE::Insights::TimingProfiler::SStatsView::InitializeAndShowHeaderColumns

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SStatsView.cpp, строка 701 · function

```
void UE::Insights::TimingProfiler::SStatsView::InitializeAndShowHeaderColumns()
```

AST · строки 701–716

```
704 Объявляет — TArray<TSharedRef<FTableColumn>> Columns;
705 Вызывает FStatsViewColumnFactory::CreateStatsViewColumns(Columns)
706 Вызывает Table->SetColumns(Columns)
709 Перебор — for (const TSharedRef<FTableColumn>& ColumnRef : Table->GetColumns())
711   Если (ColumnRef->ShouldBeVisible())
713     Вызывает ShowColumn(ColumnRef->GetId())
```

<a id="sym-979905"></a>

## UE::Insights::TimingProfiler::SStatsView::GetColumnHeaderText

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SStatsView.cpp, строка 720 · function

```
FText UE::Insights::TimingProfiler::SStatsView::GetColumnHeaderText(const FName ColumnId) const
```

AST · строки 720–724

```
722 Объявляет — const FTableColumn& Column = *Table->FindColumnChecked(ColumnId);
723 Возвращает Column.GetShortName()
```

<a id="sym-979906"></a>

## UE::Insights::TimingProfiler::SStatsView::TreeViewHeaderRow_GenerateColumnMenu

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SStatsView.cpp, строка 728 · function

```
TSharedRef<SWidget> UE::Insights::TimingProfiler::SStatsView::TreeViewHeaderRow_GenerateColumnMenu(const FTableColumn & Column)
```

AST · строки 728–858

```
730 Объявляет — const bool bShouldCloseWindowAfterMenuSelection = true;
731 Объявляет — FMenuBuilder MenuBuilder(bShouldCloseWindowAfterMenuSelection, NULL);
733 Вызывает MenuBuilder.BeginSection("Sorting", LOCTEXT("ContextMenu_Section_Sorting", "Sorting"))
735 Если (Column.CanBeSorted())
737   Объявляет — FUIAction Action_SortAscending ( FExecuteAction::CreateSP(this, &SStatsView::HeaderMenu_SortMode_Execute, Column.GetId(), EColumnSortMode::Ascending), FCanExecuteAction::CreateSP(this, &SStatsView::HeaderMenu_SortMode_CanExecute, Column.GetId(), EColumnSortMode::Ascending), FIsActionChecked::CreateSP(this, &SStatsView::HeaderMenu_SortMode_IsChecked, Column.GetId(), EColumnSortMode::Ascending) );
743   Вызывает MenuBuilder.AddMenuEntry ( FText::Format(LOCTEXT("ContextMenu_SortAscending_Fmt", "Sort Ascending (by {0})"), Column.GetTitleName()), FText::Format(LOCTEXT("ContextMenu_SortAscending_Desc_Fmt", "Sorts ascending by {0}."), Column.GetTitleName()), FSlateIcon(FAppStyle::Get().GetStyleSetName(), "Icons.SortUp"), Action_SortAscending, NAME_None, EUserInterfaceActionType::RadioButton )
753   Объявляет — FUIAction Action_SortDescending ( FExecuteAction::CreateSP(this, &SStatsView::HeaderMenu_SortMode_Execute, Column.GetId(), EColumnSortMode::Descending), FCanExecuteAction::CreateSP(this, &SStatsView::HeaderMenu_SortMode_CanExecute, Column.GetId(), EColumnSortMode::Descending), FIsActionChecked::CreateSP(this, &SStatsView::HeaderMenu_SortMode_IsChecked, Column.GetId(), EColumnSortMode::Descending) );
759   Вызывает MenuBuilder.AddMenuEntry ( FText::Format(LOCTEXT("ContextMenu_SortDescending_Fmt", "Sort Descending (by {0})"), Column.GetTitleName()), FText::Format(LOCTEXT("ContextMenu_SortDescending_Desc_Fmt", "Sorts descending by {0}."), Column.GetTitleName()), FSlateIcon(FAppStyle::Get().GetStyleSetName(), "Icons.SortDown"), Action_SortDescending, NAME_None, EUserInterfaceActionType::RadioButton )
770 Вызывает MenuBuilder.AddSubMenu ( LOCTEXT("ContextMenu_SortBy_SubMenu", "Sort By"), LOCTEXT("ContextMenu_SortBy_SubMenu_Desc", "Sorts by a column."), FNewMenuDelegate::CreateSP(this, &SStatsView::TreeView_BuildSortByMenu), false, FSlateIcon(FInsightsStyle::GetStyleSetName(), "Icons.SortBy") )
779 Вызывает MenuBuilder.EndSection()
781 Вызывает MenuBuilder.BeginSection("ColumnVisibility", LOCTEXT("ContextMenu_Section_ColumnVisibility", "Column Visibility"))
783 Если (Column.CanBeHidden())
785   Объявляет — FUIAction Action_HideColumn ( FExecuteAction::CreateSP(this, &SStatsView::HideColumn, Column.GetId()), FCanExecuteAction::CreateSP(this, &SStatsView::CanHideColumn, Column.GetId()) );
790   Вызывает MenuBuilder.AddMenuEntry ( LOCTEXT("ContextMenu_HideColumn", "Hide"), LOCTEXT("ContextMenu_HideColumn_Desc", "Hides the selected column."), FSlateIcon(), Action_HideColumn, NAME_None, EUserInterfaceActionType::Button )
801 Вызывает MenuBuilder.AddSubMenu ( LOCTEXT("ContextMenu_ViewColumn_SubMenu", "View Column"), LOCTEXT("ContextMenu_ViewColumn_SubMenu_Desc", "Hides or shows columns."), FNewMenuDelegate::CreateSP(this, &SStatsView::TreeView_BuildViewColumnMenu), false, FSlateIcon(FInsightsStyle::GetStyleSetName(), "Icons.ViewColumn") )
810 Объявляет — FUIAction Action_ShowAllColumns ( FExecuteAction::CreateSP(this, &SStatsView::ContextMenu_ShowAllColumns_Execute), FCanExecuteAction::CreateSP(this, &SStatsView::ContextMenu_ShowAllColumns_CanExecute) );
815 Вызывает MenuBuilder.AddMenuEntry ( LOCTEXT("ContextMenu_ShowAllColumns", "Show All Columns"), LOCTEXT("ContextMenu_ShowAllColumns_Desc", "Resets tree view to show all columns."), FSlateIcon(FInsightsStyle::GetStyleSetName(), "Icons.ResetColumn"), Action_ShowAllColumns, NAME_None, EUserInterfaceActionType::Button )
825 Объявляет — FUIAction Action_ShowMinMaxMedColumns ( FExecuteAction::CreateSP(this, &SStatsView::ContextMenu_ShowMinMaxMedColumns_Execute), FCanExecuteAction::CreateSP(this, &SStatsView::ContextMenu_ShowMinMaxMedColumns_CanExecute) );
830 Вызывает MenuBuilder.AddMenuEntry ( LOCTEXT("ContextMenu_ShowMinMaxMedColumns", "Reset Columns to Min/Max/Median Preset"), LOCTEXT("ContextMenu_ShowMinMaxMedColumns_Desc", "Resets columns to Min/Max/Median preset."), FSlateIcon(FInsightsStyle::GetStyleSetName(), "Icons.ResetColumn"), Action_ShowMinMaxMedColumns, NAME_None, EUserInterfaceActionType::Button )
840 Объявляет — FUIAction Action_ResetColumns ( FExecuteAction::CreateSP(this, &SStatsView::ContextMenu_ResetColumns_Execute), FCanExecuteAction::CreateSP(this, &SStatsView::ContextMenu_ResetColumns_CanExecute) );
845 Вызывает MenuBuilder.AddMenuEntry ( LOCTEXT("ContextMenu_ResetColumns", "Reset Columns to Default"), LOCTEXT("ContextMenu_ResetColumns_Desc", "Resets columns to default."), FSlateIcon(FInsightsStyle::GetStyleSetName(), "Icons.ResetColumn"), Action_ResetColumns, NAME_None, EUserInterfaceActionType::Button )
855 Вызывает MenuBuilder.EndSection()
857 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-979907"></a>

## UE::Insights::TimingProfiler::SStatsView::InsightsManager_OnSessionChanged

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SStatsView.cpp, строка 862 · function

```
void UE::Insights::TimingProfiler::SStatsView::InsightsManager_OnSessionChanged()
```

AST · строки 862–874

```
864 Объявляет — TSharedPtr<const TraceServices::IAnalysisSession> NewSession = FInsightsManager::Get()->GetSession();
865 Если (NewSession != Session)
867   Записывает в Session значение NewSession
868   Вызывает Reset()
870 Иначе
872   Вызывает UpdateTree()
```

<a id="sym-979908"></a>

## UE::Insights::TimingProfiler::SStatsView::InsightsManager_OnSessionAnalysisCompleted

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SStatsView.cpp, строка 878 · function

```
void UE::Insights::TimingProfiler::SStatsView::InsightsManager_OnSessionAnalysisCompleted()
```

AST · строки 878–903

```
881 Вызывает RebuildTree(true)
884 Если (Aggregator->IsEmptyTimeInterval() && !Aggregator->IsRunning())
886   Объявляет — TSharedPtr<FInsightsManager> InsightsManager = FInsightsManager::Get();
887   Вызывает InsightsManager->UpdateSessionDuration()
888   Объявляет — const double SessionDuration = InsightsManager->GetSessionDuration();
890   Объявляет — constexpr double Delta = 0.0;
892   Вызывает Aggregator->Cancel()
893   Вызывает Aggregator->SetTimeInterval(0.0 - Delta, SessionDuration + Delta)
894   Вызывает Aggregator->Start()
896   Если (ColumnBeingSorted == NAME_None)
899     Вызывает SetSortModeForColumn(GetDefaultColumnBeingSorted(), GetDefaultColumnSortMode())
900     Вызывает TreeView_Refresh()
```

<a id="sym-979909"></a>

## UE::Insights::TimingProfiler::SStatsView::UpdateTree

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SStatsView.cpp, строка 907 · function

```
void UE::Insights::TimingProfiler::SStatsView::UpdateTree()
```

AST · строки 907–912

```
909 Вызывает CreateGroups()
910 Вызывает SortTreeNodes()
911 Вызывает ApplyFiltering()
```

<a id="sym-979910"></a>

## UE::Insights::TimingProfiler::SStatsView::ApplyFiltering

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SStatsView.cpp, строка 916 · function

```
void UE::Insights::TimingProfiler::SStatsView::ApplyFiltering()
```

AST · строки 916–1076

```
918 Объявляет — FStopwatch Stopwatch;
919 Вызывает Stopwatch.Start()
921 Вызывает FilteredGroupNodes.Reset()
924 Объявляет — const int32 NumGroups = GroupNodes.Num();
925 Цикл — for (int32 GroupIndex = 0; GroupIndex < NumGroups; ++GroupIndex)
927   Объявляет — FStatsNodePtr& GroupPtr = GroupNodes[GroupIndex];
928   Вызывает GroupPtr->ClearFilteredChildren()
929   Объявляет — const bool bIsGroupVisible = Filters->PassesAllFilters(GroupPtr);
931   Объявляет — const TArray<FBaseTreeNodePtr>& GroupChildren = GroupPtr->GetChildren();
932   Объявляет — int32 NumVisibleChildren = 0;
933   Перебор — for (const FBaseTreeNodePtr& ChildPtr : GroupChildren)
935     Вызывает check(ChildPtr->Is<FStatsNode>())
936     Объявляет — const FStatsNodePtr& NodePtr = StaticCastSharedPtr<FStatsNode>(ChildPtr);
938     Объявляет — const bool bIsChildVisible = (!bFilterOutZeroCountStats || NodePtr->GetAggregatedStats().Count > 0) && FilterByNodeType[static_cast<int>(NodePtr->GetType())] && FilterByDataType[static_cast<int>(NodePtr->GetDataType())] && Filters->PassesAllFilters(NodePtr);
944     Если (bIsChildVisible)
947       Вызывает GroupPtr->AddFilteredChild(NodePtr)
948       Операция — NumVisibleChildren++
952   Если (bIsGroupVisible || NumVisibleChildren > 0)
955     Вызывает FilteredGroupNodes.Add(GroupPtr)
956     Вызывает GroupPtr->SetExpansion(true)
958   Иначе
960     Вызывает GroupPtr->SetExpansion(false)
965 Объявляет — const bool bNonEmptyTextFilter = !TextFilter->GetRawFilterText().IsEmpty();
966 Если (bNonEmptyTextFilter)
968   Если (!bExpansionSaved)
970     Вызывает ExpandedNodes.Empty()
971     Вызывает TreeView->GetExpandedItems(ExpandedNodes)
972     Записывает в bExpansionSaved значение true
975   Перебор — for (const FStatsNodePtr& GroupPtr : FilteredGroupNodes)
977     Вызывает TreeView->SetItemExpansion(GroupPtr, GroupPtr->IsExpanded())
980 Иначе
982   Если (bExpansionSaved)
985     Вызывает TreeView->ClearExpandedItems()
986     Цикл — for (auto It = ExpandedNodes.CreateConstIterator(); It; ++It)
988       Вызывает TreeView->SetItemExpansion(*It, true)
990     Записывает в bExpansionSaved значение false
995 Перебор — for (FStatsNodePtr& GroupPtr : FilteredGroupNodes)
997   Объявляет — FAggregatedStats& AggregatedStats = GroupPtr->GetAggregatedStats();
999   Вызывает GroupPtr->ResetAggregatedStats()
1001   Записывает в AggregatedStats.DoubleStats.Min значение std::numeric_limits<double>::max()
1002   Записывает в AggregatedStats.DoubleStats.Max значение std::numeric_limits<double>::lowest()
1003   Объявляет — constexpr double NotAvailableDoubleValue = std::numeric_limits<double>::quiet_NaN();
1004   Записывает в AggregatedStats.DoubleStats.Average значение NotAvailableDoubleValue
1005   Записывает в AggregatedStats.DoubleStats.Median значение NotAvailableDoubleValue
1006   Записывает в AggregatedStats.DoubleStats.LowerQuartile значение NotAvailableDoubleValue
1007   Записывает в AggregatedStats.DoubleStats.UpperQuartile значение NotAvailableDoubleValue
1009   Записывает в AggregatedStats.Int64Stats.Min значение std::numeric_limits<int64>::max()
1010   Записывает в AggregatedStats.Int64Stats.Max значение std::numeric_limits<int64>::lowest()
1011   Объявляет — constexpr int64 NotAvailableIntegerValue = 0;
1012   Записывает в AggregatedStats.Int64Stats.Average значение NotAvailableIntegerValue
1013   Записывает в AggregatedStats.Int64Stats.Median значение NotAvailableIntegerValue
1014   Записывает в AggregatedStats.Int64Stats.LowerQuartile значение NotAvailableIntegerValue
1015   Записывает в AggregatedStats.Int64Stats.UpperQuartile значение NotAvailableIntegerValue
1017   Объявляет — EStatsNodeDataType GroupDataType = EStatsNodeDataType::InvalidOrMax;
1019   Объявляет — const TArray<FBaseTreeNodePtr>& GroupChildren = GroupPtr->GetFilteredChildren();
1020   Перебор — for (const FBaseTreeNodePtr& ChildPtr : GroupChildren)
1022     Вызывает check(ChildPtr->Is<FStatsNode>())
1023     Объявляет — const FStatsNodePtr& NodePtr = StaticCastSharedPtr<FStatsNode>(ChildPtr);
1024     Объявляет — const FAggregatedStats& NodeAggregatedStats = NodePtr->GetAggregatedStats();
1026     Если (NodeAggregatedStats.Count > 0)
1028       Обновляет AggregatedStats.Count операцией += с NodeAggregatedStats.Count
1030       Обновляет AggregatedStats.DoubleStats.Sum операцией += с NodeAggregatedStats.DoubleStats.Sum
1031       Записывает в AggregatedStats.DoubleStats.Min значение FMath::Min(AggregatedStats.DoubleStats.Min, NodeAggregatedStats.DoubleStats.Min)
1032       Записывает в AggregatedStats.DoubleStats.Max значение FMath::Max(AggregatedStats.DoubleStats.Max, NodeAggregatedStats.DoubleStats.Max)
1034       Обновляет AggregatedStats.Int64Stats.Sum операцией += с NodeAggregatedStats.Int64Stats.Sum
1035       Записывает в AggregatedStats.Int64Stats.Min значение FMath::Min(AggregatedStats.Int64Stats.Min, NodeAggregatedStats.Int64Stats.Min)
1036       Записывает в AggregatedStats.Int64Stats.Max значение FMath::Max(AggregatedStats.Int64Stats.Max, NodeAggregatedStats.Int64Stats.Max)
1039     Если (GroupDataType == EStatsNodeDataType::InvalidOrMax)
1041       Записывает в GroupDataType значение NodePtr->GetDataType()
1043     Иначе
1045       Если (GroupDataType != NodePtr->GetDataType())
1047         Записывает в GroupDataType значение EStatsNodeDataType::Undefined
1053   Если (GroupDataType >= EStatsNodeDataType::Undefined)
1055     Записывает в AggregatedStats.DoubleStats.Sum значение NotAvailableDoubleValue
1056     Записывает в AggregatedStats.DoubleStats.Min значение NotAvailableDoubleValue
1057     Записывает в AggregatedStats.DoubleStats.Max значение NotAvailableDoubleValue
1059     Записывает в AggregatedStats.Int64Stats.Sum значение NotAvailableIntegerValue
1060     Записывает в AggregatedStats.Int64Stats.Min значение NotAvailableIntegerValue
1061     Записывает в AggregatedStats.Int64Stats.Max значение NotAvailableIntegerValue
1063   Вызывает GroupPtr->SetDataType(GroupDataType)
1067 Вызывает TreeView->RequestTreeRefresh()
1069 Вызывает Stopwatch.Stop()
1070 Объявляет — const double TotalTime = Stopwatch.GetAccumulatedTime();
1071 Если (TotalTime > 0.1)
1073   Вызывает UE_LOGF(LogTimingProfiler, Log, "[Counters] Tree view filtered in %.3fs (%d counters)", TotalTime, StatsNodes.Num())
```

<a id="sym-979911"></a>

## UE::Insights::TimingProfiler::SStatsView::HandleItemToStringArray

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SStatsView.cpp, строка 1080 · function

```
void UE::Insights::TimingProfiler::SStatsView::HandleItemToStringArray(const FStatsNodePtr & FStatsNodePtr,TArray<FString> & OutSearchStrings) const
```

AST · строки 1080–1083

```
1082 Вызывает OutSearchStrings.Add(FStatsNodePtr->GetDisplayName().ToString())
```

<a id="sym-979912"></a>

## UE::Insights::TimingProfiler::SStatsView::GetToggleButtonForNodeType

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SStatsView.cpp, строка 1087 · function

```
TSharedRef<SWidget> UE::Insights::TimingProfiler::SStatsView::GetToggleButtonForNodeType(const EStatsNodeType NodeType)
```

AST · строки 1087–1115

```
1089 Возвращает SNew(SCheckBox) .Style(FAppStyle::Get(), "ToggleButtonCheckbox") .Padding(FMargin(4.0f, 2.0f, 4.0f, 2.0f)) .HAlign(HAlign_Center) .OnCheckStateChanged(this, &SStatsView::FilterByStatsType_OnCheckStateChanged, NodeType) .IsChecked(this, &SStatsView::FilterByStatsType_IsChecked, NodeType) .ToolTipText(StatsNodeTypeHelper::ToDescription(NodeType)) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(0.0f, 0.0f, 2.0f, 0.0f) [ SNew(SImage) .Image(StatsNodeTypeHelper::GetIcon(NodeType)) ] + SHorizontalBox::Slot() .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(StatsNodeTypeHelper::ToText(NodeType)) ] ]
```

<a id="sym-979913"></a>

## UE::Insights::TimingProfiler::SStatsView::GetToggleButtonForDataType

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SStatsView.cpp, строка 1119 · function

```
TSharedRef<SWidget> UE::Insights::TimingProfiler::SStatsView::GetToggleButtonForDataType(const EStatsNodeDataType DataType)
```

AST · строки 1119–1147

```
1121 Возвращает SNew(SCheckBox) .Style(FAppStyle::Get(), "ToggleButtonCheckbox") .Padding(FMargin(4.0f, 2.0f, 4.0f, 2.0f)) .HAlign(HAlign_Center) .OnCheckStateChanged(this, &SStatsView::FilterByStatsDataType_OnCheckStateChanged, DataType) .IsChecked(this, &SStatsView::FilterByStatsDataType_IsChecked, DataType) .ToolTipText(StatsNodeDataTypeHelper::ToDescription(DataType)) [ SNew(SHorizontalBox) //+ SHorizontalBox::Slot() //.Padding(0.0f, 0.0f, 2.0f, 0.0f) //.AutoWidth() //.VAlign(VAlign_Center) //[ // SNew(SImage) // .Image(StatsNodeDataTypeHelper::GetIcon(DataType)) //] + SHorizontalBox::Slot() .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(StatsNodeDataTypeHelper::ToText(DataType)) ] ]
```

<a id="sym-979914"></a>

## UE::Insights::TimingProfiler::SStatsView::FilterOutZeroCountStats_OnCheckStateChanged

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SStatsView.cpp, строка 1151 · function

```
void UE::Insights::TimingProfiler::SStatsView::FilterOutZeroCountStats_OnCheckStateChanged(ECheckBoxState NewRadioState)
```

AST · строки 1151–1155

```
1153 Записывает в bFilterOutZeroCountStats значение (NewRadioState == ECheckBoxState::Checked)
1154 Вызывает ApplyFiltering()
```

<a id="sym-979915"></a>

## UE::Insights::TimingProfiler::SStatsView::FilterOutZeroCountStats_IsChecked

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SStatsView.cpp, строка 1159 · function

```
ECheckBoxState UE::Insights::TimingProfiler::SStatsView::FilterOutZeroCountStats_IsChecked() const
```

Выбирает возвращаемое выражение по условию bFilterOutZeroCountStats. При истинном условии вычисляется ECheckBoxState::Checked, при ложном — ECheckBoxState::Unchecked.

AST · строки 1159–1162

```
1161 Возвращает bFilterOutZeroCountStats ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-979916"></a>

## UE::Insights::TimingProfiler::SStatsView::FilterByStatsType_OnCheckStateChanged

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SStatsView.cpp, строка 1166 · function

```
void UE::Insights::TimingProfiler::SStatsView::FilterByStatsType_OnCheckStateChanged(ECheckBoxState NewRadioState,const EStatsNodeType InNodeType)
```

AST · строки 1166–1170

```
1168 Записывает в FilterByNodeType[static_cast<int>(InNodeType)] значение (NewRadioState == ECheckBoxState::Checked)
1169 Вызывает ApplyFiltering()
```

<a id="sym-979917"></a>

## UE::Insights::TimingProfiler::SStatsView::FilterByStatsType_IsChecked

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SStatsView.cpp, строка 1174 · function

```
ECheckBoxState UE::Insights::TimingProfiler::SStatsView::FilterByStatsType_IsChecked(const EStatsNodeType InNodeType) const
```

AST · строки 1174–1177

```
1176 Возвращает FilterByNodeType[static_cast<int>(InNodeType)] ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-979918"></a>

## UE::Insights::TimingProfiler::SStatsView::FilterByStatsDataType_OnCheckStateChanged

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SStatsView.cpp, строка 1181 · function

```
void UE::Insights::TimingProfiler::SStatsView::FilterByStatsDataType_OnCheckStateChanged(ECheckBoxState NewRadioState,const EStatsNodeDataType InDataType)
```

AST · строки 1181–1185

```
1183 Записывает в FilterByDataType[static_cast<int>(InDataType)] значение (NewRadioState == ECheckBoxState::Checked)
1184 Вызывает ApplyFiltering()
```

<a id="sym-979919"></a>

## UE::Insights::TimingProfiler::SStatsView::FilterByStatsDataType_IsChecked

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SStatsView.cpp, строка 1189 · function

```
ECheckBoxState UE::Insights::TimingProfiler::SStatsView::FilterByStatsDataType_IsChecked(const EStatsNodeDataType InDataType) const
```

AST · строки 1189–1192

```
1191 Возвращает FilterByDataType[static_cast<int>(InDataType)] ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-979920"></a>

## UE::Insights::TimingProfiler::SStatsView::TreeView_Refresh

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SStatsView.cpp, строка 1198 · function

```
void UE::Insights::TimingProfiler::SStatsView::TreeView_Refresh()
```

AST · строки 1198–1204

```
1200 Если (TreeView.IsValid())
1202   Вызывает TreeView->RequestTreeRefresh()
```

<a id="sym-979921"></a>

## UE::Insights::TimingProfiler::SStatsView::TreeView_OnSelectionChanged

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SStatsView.cpp, строка 1208 · function

```
void UE::Insights::TimingProfiler::SStatsView::TreeView_OnSelectionChanged(FStatsNodePtr SelectedItem,ESelectInfo::Type SelectInfo)
```

AST · строки 1208–1218

```
1210 Если (SelectInfo != ESelectInfo::Direct)
```

<a id="sym-979922"></a>

## UE::Insights::TimingProfiler::SStatsView::GetSingleSelectedStatsNode

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SStatsView.cpp, строка 1222 · function

```
FStatsNodePtr UE::Insights::TimingProfiler::SStatsView::GetSingleSelectedStatsNode() const
```

AST · строки 1222–1231

```
1224 Если (TreeView->GetNumItemsSelected() != 1)
1226   Возвращает nullptr
1228 Объявляет — TArray<FStatsNodePtr> SelectedNodes = TreeView->GetSelectedItems();
1229 Вызывает check(SelectedNodes.Num() == 1)
1230 Возвращает SelectedNodes[0]
```

<a id="sym-979923"></a>

## UE::Insights::TimingProfiler::SStatsView::TreeView_OnGetChildren

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SStatsView.cpp, строка 1235 · function

```
void UE::Insights::TimingProfiler::SStatsView::TreeView_OnGetChildren(FStatsNodePtr InParent,TArray<FStatsNodePtr> & OutChildren)
```

AST · строки 1235–1244

```
1237 Объявляет — const TArray<FBaseTreeNodePtr>& Children = InParent->GetFilteredChildren();
1238 Вызывает OutChildren.Reset(Children.Num())
1239 Перебор — for (const FBaseTreeNodePtr& Child : Children)
1241   Вызывает check(Child->Is<FStatsNode>())
1242   Вызывает OutChildren.Add(StaticCastSharedPtr<FStatsNode>(Child))
```

<a id="sym-979924"></a>

## UE::Insights::TimingProfiler::SStatsView::TreeView_OnMouseButtonDoubleClick

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SStatsView.cpp, строка 1248 · function

```
void UE::Insights::TimingProfiler::SStatsView::TreeView_OnMouseButtonDoubleClick(FStatsNodePtr NodePtr)
```

AST · строки 1248–1259

```
1250 Если (NodePtr->GetType() == EStatsNodeType::Group)
1252   Объявляет — const bool bIsGroupExpanded = TreeView->IsItemExpanded(NodePtr);
1253   Вызывает TreeView->SetItemExpansion(NodePtr, !bIsGroupExpanded)
1255 Иначе
1257   Вызывает ToggleTimingViewMainGraphEventSeries(NodePtr)
```

<a id="sym-979925"></a>

## UE::Insights::TimingProfiler::SStatsView::TreeView_OnGenerateRow

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SStatsView.cpp, строка 1265 · function

```
TSharedRef<ITableRow> UE::Insights::TimingProfiler::SStatsView::TreeView_OnGenerateRow(FStatsNodePtr NodePtr,const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 1265–1278

```
1267 Объявляет — TSharedRef<ITableRow> TableRow = SNew(SStatsTableRow, OwnerTable) .OnShouldBeEnabled(this, &SStatsView::TableRow_ShouldBeEnabled) .OnIsColumnVisible(this, &SStatsView::IsColumnVisible) .OnSetHoveredCell(this, &SStatsView::TableRow_SetHoveredCell) .OnGetColumnOutlineHAlignmentDelegate(this, &SStatsView::TableRow_GetColumnOutlineHAlignment) .HighlightText(this, &SStatsView::TableRow_GetHighlightText) .TablePtr(Table) .StatsNodePtr(NodePtr);
1277 Возвращает TableRow
```

<a id="sym-979926"></a>

## UE::Insights::TimingProfiler::SStatsView::TableRow_ShouldBeEnabled

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SStatsView.cpp, строка 1282 · function

```
bool UE::Insights::TimingProfiler::SStatsView::TableRow_ShouldBeEnabled(FStatsNodePtr NodePtr) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 1282–1285

```
1284 Возвращает true
```

<a id="sym-979927"></a>

## UE::Insights::TimingProfiler::SStatsView::TableRow_SetHoveredCell

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SStatsView.cpp, строка 1289 · function

```
void UE::Insights::TimingProfiler::SStatsView::TableRow_SetHoveredCell(TSharedPtr<FTable> InTablePtr,TSharedPtr<FTableColumn> InColumnPtr,FStatsNodePtr InNodePtr)
```

AST · строки 1289–1298

```
1291 Записывает в HoveredColumnId значение InColumnPtr ? InColumnPtr->GetId() : FName()
1293 Объявляет — const bool bIsAnyMenusVisible = FSlateApplication::Get().AnyMenusVisible();
1294 Если (!HasMouseCapture() && !bIsAnyMenusVisible)
1296   Записывает в HoveredNodePtr значение InNodePtr
```

<a id="sym-979928"></a>

## UE::Insights::TimingProfiler::SStatsView::TableRow_GetColumnOutlineHAlignment

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SStatsView.cpp, строка 1302 · function

```
EHorizontalAlignment UE::Insights::TimingProfiler::SStatsView::TableRow_GetColumnOutlineHAlignment(const FName ColumnId) const
```

AST · строки 1302–1321

```
1304 Объявляет — const TIndirectArray<SHeaderRow::FColumn>& Columns = TreeViewHeaderRow->GetColumns();
1307 Если (Columns.Num() == 0 || Columns[0].ColumnId == ColumnId)
1310   Возвращает HAlign_Left
1313 Иначе
1313   Если (Columns[Columns.Num() - 1].ColumnId == ColumnId)
1315     Возвращает HAlign_Right
1319 Возвращает HAlign_Center
```

<a id="sym-979929"></a>

## UE::Insights::TimingProfiler::SStatsView::TableRow_GetHighlightText

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SStatsView.cpp, строка 1325 · function

```
FText UE::Insights::TimingProfiler::SStatsView::TableRow_GetHighlightText() const
```

Возвращает результат SearchBox->GetText без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1325–1328

```
1327 Возвращает SearchBox->GetText()
```

<a id="sym-979930"></a>

## UE::Insights::TimingProfiler::SStatsView::SearchBox_OnTextChanged

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SStatsView.cpp, строка 1334 · function

```
void UE::Insights::TimingProfiler::SStatsView::SearchBox_OnTextChanged(const FText & InFilterText)
```

AST · строки 1334–1339

```
1336 Вызывает TextFilter->SetRawFilterText(InFilterText)
1337 Вызывает SearchBox->SetError(TextFilter->GetFilterErrorText())
1338 Вызывает ApplyFiltering()
```

<a id="sym-979931"></a>

## UE::Insights::TimingProfiler::SStatsView::SearchBox_IsEnabled

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SStatsView.cpp, строка 1343 · function

```
bool UE::Insights::TimingProfiler::SStatsView::SearchBox_IsEnabled() const
```

AST · строки 1343–1346

```
1345 Возвращает StatsNodes.Num() > 0
```

<a id="sym-979932"></a>

## UE::Insights::TimingProfiler::SStatsView::CreateGroups

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SStatsView.cpp, строка 1352 · function

```
void UE::Insights::TimingProfiler::SStatsView::CreateGroups()
```

AST · строки 1352–1496

```
1354 Объявляет — FStopwatch Stopwatch;
1355 Вызывает Stopwatch.Start()
1357 Если (GroupingMode == EStatsGroupingMode::Flat)
1359   Вызывает GroupNodes.Reset()
1361   Объявляет — FStatsNodePtr GroupPtr = MakeShared<FStatsNode>(LOCTEXT("GroupName_All", "All"));
1362   Вызывает GroupNodes.Add(GroupPtr)
1364   Перебор — for (const FStatsNodePtr& NodePtr : StatsNodes)
1366     Вызывает GroupPtr->AddChildAndSetParent(NodePtr)
1368   Вызывает TreeView->SetItemExpansion(GroupPtr, true)
1371 Иначе
1371   Если (GroupingMode == EStatsGroupingMode::ByMetaGroupName)
1373     Объявляет — TMap<FName, FStatsNodePtr> GroupNodeSet;
1374     Перебор — for (const FStatsNodePtr& NodePtr : StatsNodes)
1376       Объявляет — const FName GroupName = NodePtr->GetMetaGroupName();
1377       Объявляет — FStatsNodePtr GroupPtr = GroupNodeSet.FindRef(GroupName);
1378       Если (!GroupPtr)
1380         Объявляет — const FText DisplayName = FText::FromName(GroupName);
1381         Записывает в GroupPtr значение GroupNodeSet.Add(GroupName, MakeShared<FStatsNode>(DisplayName))
1383       Вызывает GroupPtr->AddChildAndSetParent(NodePtr)
1384       Вызывает TreeView->SetItemExpansion(GroupPtr, true)
1386     Вызывает GroupNodeSet.KeySort([](const FName& A, const FName& B) { return A.Compare(B) < 0; })
1387     Вызывает GroupNodeSet.GenerateValueArray(GroupNodes)
1390   Иначе
1390     Если (GroupingMode == EStatsGroupingMode::ByType)
1392       Объявляет — TMap<EStatsNodeType, FStatsNodePtr> GroupNodeSet;
1393       Перебор — for (const FStatsNodePtr& NodePtr : StatsNodes)
1395         Объявляет — const EStatsNodeType NodeType = NodePtr->GetType();
1396         Объявляет — FStatsNodePtr GroupPtr = GroupNodeSet.FindRef(NodeType);
1397         Если (!GroupPtr)
1399           Объявляет — const FText GroupName = StatsNodeTypeHelper::ToText(NodeType);
1400           Записывает в GroupPtr значение GroupNodeSet.Add(NodeType, MakeShared<FStatsNode>(GroupName))
1402         Вызывает GroupPtr->AddChildAndSetParent(NodePtr)
1403         Вызывает TreeView->SetItemExpansion(GroupPtr, true)
1405       Вызывает GroupNodeSet.KeySort([](const EStatsNodeType& A, const EStatsNodeType& B) { return A < B; })
1406       Вызывает GroupNodeSet.GenerateValueArray(GroupNodes)
1409     Иначе
1409       Если (GroupingMode == EStatsGroupingMode::ByDataType)
1411         Объявляет — TMap<EStatsNodeDataType, FStatsNodePtr> GroupNodeSet;
1412         Перебор — for (const FStatsNodePtr& NodePtr : StatsNodes)
1414           Объявляет — const EStatsNodeDataType DataType = NodePtr->GetDataType();
1415           Объявляет — FStatsNodePtr GroupPtr = GroupNodeSet.FindRef(DataType);
1416           Если (!GroupPtr)
1418             Объявляет — const FText GroupName = StatsNodeDataTypeHelper::ToText(DataType);
1419             Записывает в GroupPtr значение GroupNodeSet.Add(DataType, MakeShared<FStatsNode>(GroupName))
1421           Вызывает GroupPtr->AddChildAndSetParent(NodePtr)
1422           Вызывает TreeView->SetItemExpansion(GroupPtr, true)
1424         Вызывает GroupNodeSet.KeySort([](const EStatsNodeDataType& A, const EStatsNodeDataType& B) { return A < B; })
1425         Вызывает GroupNodeSet.GenerateValueArray(GroupNodes)
1428       Иначе
1428         Если (GroupingMode == EStatsGroupingMode::ByName)
1430           Объявляет — TMap<TCHAR, FStatsNodePtr> GroupNodeSet;
1431           Перебор — for (const FStatsNodePtr& NodePtr : StatsNodes)
1433             Объявляет — FString FirstLetterStr(NodePtr->GetDisplayName().ToString().Left(1).ToUpper());
1434             Объявляет — const TCHAR FirstLetter = FirstLetterStr.Len() > 0 ? FirstLetterStr[0] : TEXT('\0');
1435             Объявляет — FStatsNodePtr GroupPtr = GroupNodeSet.FindRef(FirstLetter);
1436             Если (!GroupPtr)
1438               Объявляет — const FText GroupName = FText::FromString(FirstLetterStr);
1439               Записывает в GroupPtr значение GroupNodeSet.Add(FirstLetter, MakeShared<FStatsNode>(GroupName))
1441             Вызывает GroupPtr->AddChildAndSetParent(NodePtr)
1443           Вызывает GroupNodeSet.KeySort([](const TCHAR& A, const TCHAR& B) { return A < B; })
1444           Вызывает GroupNodeSet.GenerateValueArray(GroupNodes)
1447         Иначе
1447           Если (GroupingMode == EStatsGroupingMode::ByCount)
1449             Объявляет — const TCHAR* Orders[] = { TEXT("1"), TEXT("10"), TEXT("100"), TEXT("1K"), TEXT("10K"), TEXT("100K"), TEXT("1M"), TEXT("10M"), TEXT("100M"), TEXT("1G"), TEXT("10G"), TEXT("100G"), TEXT("1T") };
1457             Объявляет — const uint32 MaxOrder = UE_ARRAY_COUNT(Orders);
1458             Объявляет — TMap<uint32, FStatsNodePtr> GroupNodeSet;
1459             Перебор — for (const FStatsNodePtr& NodePtr : StatsNodes)
1461               Объявляет — uint64 InstanceCount = NodePtr->GetAggregatedStats().Count;
1462               Объявляет — uint32 Order = 0;
1463               Цикл с условием — while (InstanceCount)
1465                 Обновляет InstanceCount операцией /= с 10
1466                 Операция — Order++
1468               Объявляет — FStatsNodePtr GroupPtr = GroupNodeSet.FindRef(Order);
1469               Если (!GroupPtr)
1471                 Объявляет — const FText GroupName = (Order == 0) ? LOCTEXT("GroupName_ZeroCount", "Count == 0") : (Order < MaxOrder) ? FText::Format(LOCTEXT("GroupName_CountFmt1", "Count: [{0} .. {1})"), FText::FromString(Orders[Order - 1]), FText::FromString(Orders[Order])) : FText::Format(LOCTEXT("GroupName_CountFmt2", "Count >= {0}"), FText::FromString(Orders[MaxOrder - 1]));
1477                 Записывает в GroupPtr значение GroupNodeSet.Add(Order, MakeShared<FStatsNode>(GroupName))
1479               Вызывает GroupPtr->AddChildAndSetParent(NodePtr)
1481             Вызывает GroupNodeSet.KeySort([](const uint32& A, const uint32& B) { return A > B; })
1482             Вызывает GroupNodeSet.GenerateValueArray(GroupNodes)
1484           Иначе
1486             Вызывает unimplemented()
1489 Вызывает Stopwatch.Stop()
1490 Объявляет — const double TotalTime = Stopwatch.GetAccumulatedTime();
1491 Если (TotalTime > 0.1)
1493   Вызывает UE_LOGF(LogTimingProfiler, Log, "[Counters] Tree view grouping updated in %.3fs (%d counters)", TotalTime, StatsNodes.Num())
```

<a id="sym-979933"></a>

## UE::Insights::TimingProfiler::SStatsView::CreateGroups::__anon439e8f310302

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SStatsView.cpp, строка 1386 · function

```
UE::Insights::TimingProfiler::SStatsView::CreateGroups::__anon439e8f310302(const FName& A, const FName& B)
```

Лямбда AST · строки 1386–1386

```
1386 Захват лямбды — []
1386 Возвращает A.Compare(B) < 0
```

<a id="sym-979934"></a>

## UE::Insights::TimingProfiler::SStatsView::CreateGroups::__anon439e8f310402

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SStatsView.cpp, строка 1405 · function

```
UE::Insights::TimingProfiler::SStatsView::CreateGroups::__anon439e8f310402(const EStatsNodeType& A, const EStatsNodeType& B)
```

Лямбда AST · строки 1405–1405

```
1405 Захват лямбды — []
1405 Возвращает A < B
```

<a id="sym-979935"></a>

## UE::Insights::TimingProfiler::SStatsView::CreateGroups::__anon439e8f310502

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SStatsView.cpp, строка 1424 · function

```
UE::Insights::TimingProfiler::SStatsView::CreateGroups::__anon439e8f310502(const EStatsNodeDataType& A, const EStatsNodeDataType& B)
```

Лямбда AST · строки 1424–1424

```
1424 Захват лямбды — []
1424 Возвращает A < B
```

<a id="sym-979936"></a>

## UE::Insights::TimingProfiler::SStatsView::CreateGroups::__anon439e8f310602

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SStatsView.cpp, строка 1443 · function

```
UE::Insights::TimingProfiler::SStatsView::CreateGroups::__anon439e8f310602(const TCHAR& A, const TCHAR& B)
```

Лямбда AST · строки 1443–1443

```
1443 Захват лямбды — []
1443 Возвращает A < B
```

<a id="sym-979937"></a>

## UE::Insights::TimingProfiler::SStatsView::CreateGroups::__anon439e8f310702

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SStatsView.cpp, строка 1481 · function

```
UE::Insights::TimingProfiler::SStatsView::CreateGroups::__anon439e8f310702(const uint32& A, const uint32& B)
```

Лямбда AST · строки 1481–1481

```
1481 Захват лямбды — []
1481 Возвращает A > B
```

<a id="sym-979938"></a>

## UE::Insights::TimingProfiler::SStatsView::CreateGroupByOptionsSources

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SStatsView.cpp, строка 1500 · function

```
void UE::Insights::TimingProfiler::SStatsView::CreateGroupByOptionsSources()
```

AST · строки 1500–1519

```
1502 Вызывает GroupByOptionsSource.Reset(3)
1505 Вызывает GroupByOptionsSource.Add(MakeShared<EStatsGroupingMode>(EStatsGroupingMode::Flat))
1506 Вызывает GroupByOptionsSource.Add(MakeShared<EStatsGroupingMode>(EStatsGroupingMode::ByName))
1507 Вызывает GroupByOptionsSource.Add(MakeShared<EStatsGroupingMode>(EStatsGroupingMode::ByMetaGroupName))
1508 Вызывает GroupByOptionsSource.Add(MakeShared<EStatsGroupingMode>(EStatsGroupingMode::ByType))
1509 Вызывает GroupByOptionsSource.Add(MakeShared<EStatsGroupingMode>(EStatsGroupingMode::ByDataType))
1510 Вызывает GroupByOptionsSource.Add(MakeShared<EStatsGroupingMode>(EStatsGroupingMode::ByCount))
1512 Объявляет — EStatsGroupingModePtr* GroupingModePtrPtr = GroupByOptionsSource.FindByPredicate([&](const EStatsGroupingModePtr InGroupingModePtr) { return *InGroupingModePtr == GroupingMode; });
1513 Если (GroupingModePtrPtr != nullptr)
1515   Вызывает GroupByComboBox->SetSelectedItem(*GroupingModePtrPtr)
1518 Вызывает GroupByComboBox->RefreshOptions()
```

<a id="sym-979939"></a>

## UE::Insights::TimingProfiler::SStatsView::CreateGroupByOptionsSources::__anon439e8f310802

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SStatsView.cpp, строка 1512 · function

```
UE::Insights::TimingProfiler::SStatsView::CreateGroupByOptionsSources::__anon439e8f310802(const EStatsGroupingModePtr InGroupingModePtr)
```

Лямбда AST · строки 1512–1512

```
1512 Захват лямбды — [&]
1512 Возвращает *InGroupingModePtr == GroupingMode
```

<a id="sym-979940"></a>

## UE::Insights::TimingProfiler::SStatsView::GroupBy_OnSelectionChanged

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SStatsView.cpp, строка 1523 · function

```
void UE::Insights::TimingProfiler::SStatsView::GroupBy_OnSelectionChanged(TSharedPtr<EStatsGroupingMode> NewGroupingMode,ESelectInfo::Type SelectInfo)
```

AST · строки 1523–1535

```
1525 Если (SelectInfo != ESelectInfo::Direct && NewGroupingMode.IsValid() && *NewGroupingMode != GroupingMode)
1529   Записывает в GroupingMode значение *NewGroupingMode
1531   Вызывает CreateGroups()
1532   Вызывает SortTreeNodes()
1533   Вызывает ApplyFiltering()
```

<a id="sym-979941"></a>

## UE::Insights::TimingProfiler::SStatsView::GroupBy_OnGenerateWidget

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SStatsView.cpp, строка 1539 · function

```
TSharedRef<SWidget> UE::Insights::TimingProfiler::SStatsView::GroupBy_OnGenerateWidget(TSharedPtr<EStatsGroupingMode> InGroupingMode) const
```

AST · строки 1539–1545

```
1541 Вызывает check(InGroupingMode.IsValid())
1542 Возвращает SNew(STextBlock) .Text(StatsNodeGroupingHelper::ToText(*InGroupingMode)) .ToolTipText(StatsNodeGroupingHelper::ToDescription(*InGroupingMode))
```

<a id="sym-979942"></a>

## UE::Insights::TimingProfiler::SStatsView::GroupBy_GetSelectedText

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SStatsView.cpp, строка 1549 · function

```
FText UE::Insights::TimingProfiler::SStatsView::GroupBy_GetSelectedText() const
```

Возвращает результат StatsNodeGroupingHelper::ToText с аргументами GroupingMode. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1549–1552

```
1551 Возвращает StatsNodeGroupingHelper::ToText(GroupingMode)
```

<a id="sym-979943"></a>

## UE::Insights::TimingProfiler::SStatsView::GroupBy_GetSelectedTooltipText

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SStatsView.cpp, строка 1556 · function

```
FText UE::Insights::TimingProfiler::SStatsView::GroupBy_GetSelectedTooltipText() const
```

Возвращает результат StatsNodeGroupingHelper::ToDescription с аргументами GroupingMode. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1556–1559

```
1558 Возвращает StatsNodeGroupingHelper::ToDescription(GroupingMode)
```

<a id="sym-979944"></a>

## UE::Insights::TimingProfiler::SStatsView::GetDefaultColumnBeingSorted

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SStatsView.cpp, строка 1565 · function

```
const FName UE::Insights::TimingProfiler::SStatsView::GetDefaultColumnBeingSorted()
```

AST · строки 1565–1568

```
1567 Возвращает FStatsViewColumns::NameColumnID
```

<a id="sym-979945"></a>

## UE::Insights::TimingProfiler::SStatsView::GetDefaultColumnSortMode

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SStatsView.cpp, строка 1572 · function

```
const EColumnSortMode::Type UE::Insights::TimingProfiler::SStatsView::GetDefaultColumnSortMode()
```

AST · строки 1572–1575

```
1574 Возвращает EColumnSortMode::Ascending
```

<a id="sym-979946"></a>

## UE::Insights::TimingProfiler::SStatsView::CreateSortings

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SStatsView.cpp, строка 1579 · function

```
void UE::Insights::TimingProfiler::SStatsView::CreateSortings()
```

AST · строки 1579–1597

```
1581 Вызывает AvailableSorters.Reset()
1582 Записывает в CurrentSorter значение nullptr
1584 Перебор — for (const TSharedRef<FTableColumn>& ColumnRef : Table->GetColumns())
1586   Если (ColumnRef->CanBeSorted())
1588     Объявляет — TSharedPtr<ITableCellValueSorter> SorterPtr = ColumnRef->GetValueSorter();
1589     Если (ensure(SorterPtr.IsValid()))
1591       Вызывает AvailableSorters.Add(SorterPtr)
1596 Вызывает UpdateCurrentSortingByColumn()
```

<a id="sym-979947"></a>

## UE::Insights::TimingProfiler::SStatsView::UpdateCurrentSortingByColumn

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SStatsView.cpp, строка 1601 · function

```
void UE::Insights::TimingProfiler::SStatsView::UpdateCurrentSortingByColumn()
```

AST · строки 1601–1605

```
1603 Объявляет — TSharedPtr<FTableColumn> ColumnPtr = Table->FindColumn(ColumnBeingSorted);
1604 Записывает в CurrentSorter значение ColumnPtr.IsValid() ? ColumnPtr->GetValueSorter() : nullptr
```

<a id="sym-979948"></a>

## UE::Insights::TimingProfiler::SStatsView::SortTreeNodes

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SStatsView.cpp, строка 1609 · function

```
void UE::Insights::TimingProfiler::SStatsView::SortTreeNodes()
```

AST · строки 1609–1631

```
1611 Объявляет — FStopwatch Stopwatch;
1612 Вызывает Stopwatch.Start()
1614 Если (CurrentSorter.IsValid())
1616   Перебор — for (FStatsNodePtr& Root : GroupNodes)
1618     Вызывает SortTreeNodesRec(*Root, *CurrentSorter)
1622 Вызывает Stopwatch.Stop()
1623 Объявляет — const double TotalTime = Stopwatch.GetAccumulatedTime();
1624 Если (TotalTime > 0.1)
1626   Вызывает UE_LOGF(LogTimingProfiler, Log, "[Counters] Tree view sorted (%ls, %c) in %.3fs (%d counters)", CurrentSorter.IsValid() ? *CurrentSorter->GetShortName().ToString() : TEXT("N/A"), (ColumnSortMode == EColumnSortMode::Type::Descending) ? TEXT('D') : TEXT('A'), TotalTime, StatsNodes.Num())
```

<a id="sym-979949"></a>

## UE::Insights::TimingProfiler::SStatsView::SortTreeNodesRec

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SStatsView.cpp, строка 1635 · function

```
void UE::Insights::TimingProfiler::SStatsView::SortTreeNodesRec(FStatsNode & Node,const ITableCellValueSorter & Sorter)
```

AST · строки 1635–1650

```
1637 Объявляет — ESortMode SortMode = (ColumnSortMode == EColumnSortMode::Type::Descending) ? ESortMode::Descending : ESortMode::Ascending;
1638 Вызывает Node.SortChildren(Sorter, SortMode)
1640 Ветка препроцессора — #if 0 // Current groupings creates only one level.
1641   Перебор — for (FBaseTreeNodePtr ChildPtr : Node.GetChildren())
1643     Если (ChildPtr->GetChildrenCount() > 0)
1645       Вызывает check(ChildPtr->Is<FStatsNode>())
1646       Вызывает SortTreeNodesRec(*StaticCastSharedPtr<FStatsNode>(ChildPtr), Sorter)
```

<a id="sym-979950"></a>

## UE::Insights::TimingProfiler::SStatsView::GetSortModeForColumn

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SStatsView.cpp, строка 1654 · function

```
EColumnSortMode::Type UE::Insights::TimingProfiler::SStatsView::GetSortModeForColumn(const FName ColumnId) const
```

AST · строки 1654–1662

```
1656 Если (ColumnBeingSorted != ColumnId)
1658   Возвращает EColumnSortMode::None
1661 Возвращает ColumnSortMode
```

<a id="sym-979951"></a>

## UE::Insights::TimingProfiler::SStatsView::SetSortModeForColumn

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SStatsView.cpp, строка 1666 · function

```
void UE::Insights::TimingProfiler::SStatsView::SetSortModeForColumn(const FName & ColumnId,const EColumnSortMode::Type SortMode)
```

AST · строки 1666–1674

```
1668 Записывает в ColumnBeingSorted значение ColumnId
1669 Записывает в ColumnSortMode значение SortMode
1670 Вызывает UpdateCurrentSortingByColumn()
1672 Вызывает SortTreeNodes()
1673 Вызывает ApplyFiltering()
```

<a id="sym-979952"></a>

## UE::Insights::TimingProfiler::SStatsView::OnSortModeChanged

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SStatsView.cpp, строка 1678 · function

```
void UE::Insights::TimingProfiler::SStatsView::OnSortModeChanged(const EColumnSortPriority::Type SortPriority,const FName & ColumnId,const EColumnSortMode::Type SortMode)
```

AST · строки 1678–1682

```
1680 Вызывает SetSortModeForColumn(ColumnId, SortMode)
1681 Вызывает TreeView_Refresh()
```

<a id="sym-979953"></a>

## UE::Insights::TimingProfiler::SStatsView::HeaderMenu_SortMode_IsChecked

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SStatsView.cpp, строка 1688 · function

```
bool UE::Insights::TimingProfiler::SStatsView::HeaderMenu_SortMode_IsChecked(const FName ColumnId,const EColumnSortMode::Type InSortMode)
```

AST · строки 1688–1691

```
1690 Возвращает ColumnBeingSorted == ColumnId && ColumnSortMode == InSortMode
```

<a id="sym-979954"></a>

## UE::Insights::TimingProfiler::SStatsView::HeaderMenu_SortMode_CanExecute

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SStatsView.cpp, строка 1695 · function

```
bool UE::Insights::TimingProfiler::SStatsView::HeaderMenu_SortMode_CanExecute(const FName ColumnId,const EColumnSortMode::Type InSortMode) const
```

AST · строки 1695–1699

```
1697 Объявляет — const FTableColumn& Column = *Table->FindColumnChecked(ColumnId);
1698 Возвращает Column.CanBeSorted()
```

<a id="sym-979955"></a>

## UE::Insights::TimingProfiler::SStatsView::HeaderMenu_SortMode_Execute

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SStatsView.cpp, строка 1703 · function

```
void UE::Insights::TimingProfiler::SStatsView::HeaderMenu_SortMode_Execute(const FName ColumnId,const EColumnSortMode::Type InSortMode)
```

AST · строки 1703–1707

```
1705 Вызывает SetSortModeForColumn(ColumnId, InSortMode)
1706 Вызывает TreeView_Refresh()
```

<a id="sym-979956"></a>

## UE::Insights::TimingProfiler::SStatsView::ContextMenu_SortMode_IsChecked

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SStatsView.cpp, строка 1713 · function

```
bool UE::Insights::TimingProfiler::SStatsView::ContextMenu_SortMode_IsChecked(const EColumnSortMode::Type InSortMode)
```

Результат определяет оператор == для левого операнда ColumnSortMode и правого операнда InSortMode.

AST · строки 1713–1716

```
1715 Возвращает ColumnSortMode == InSortMode
```

<a id="sym-979957"></a>

## UE::Insights::TimingProfiler::SStatsView::ContextMenu_SortMode_CanExecute

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SStatsView.cpp, строка 1720 · function

```
bool UE::Insights::TimingProfiler::SStatsView::ContextMenu_SortMode_CanExecute(const EColumnSortMode::Type InSortMode) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 1720–1723

```
1722 Возвращает true
```

<a id="sym-979958"></a>

## UE::Insights::TimingProfiler::SStatsView::ContextMenu_SortMode_Execute

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SStatsView.cpp, строка 1727 · function

```
void UE::Insights::TimingProfiler::SStatsView::ContextMenu_SortMode_Execute(const EColumnSortMode::Type InSortMode)
```

AST · строки 1727–1731

```
1729 Вызывает SetSortModeForColumn(ColumnBeingSorted, InSortMode)
1730 Вызывает TreeView_Refresh()
```

<a id="sym-979959"></a>

## UE::Insights::TimingProfiler::SStatsView::ContextMenu_SortByColumn_IsChecked

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SStatsView.cpp, строка 1737 · function

```
bool UE::Insights::TimingProfiler::SStatsView::ContextMenu_SortByColumn_IsChecked(const FName ColumnId)
```

Результат определяет оператор == для левого операнда ColumnId и правого операнда ColumnBeingSorted.

AST · строки 1737–1740

```
1739 Возвращает ColumnId == ColumnBeingSorted
```

<a id="sym-979960"></a>

## UE::Insights::TimingProfiler::SStatsView::ContextMenu_SortByColumn_CanExecute

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SStatsView.cpp, строка 1744 · function

```
bool UE::Insights::TimingProfiler::SStatsView::ContextMenu_SortByColumn_CanExecute(const FName ColumnId) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 1744–1747

```
1746 Возвращает true
```

<a id="sym-979961"></a>

## UE::Insights::TimingProfiler::SStatsView::ContextMenu_SortByColumn_Execute

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SStatsView.cpp, строка 1751 · function

```
void UE::Insights::TimingProfiler::SStatsView::ContextMenu_SortByColumn_Execute(const FName ColumnId)
```

AST · строки 1751–1755

```
1753 Вызывает SetSortModeForColumn(ColumnId, EColumnSortMode::Descending)
1754 Вызывает TreeView_Refresh()
```

<a id="sym-979962"></a>

## UE::Insights::TimingProfiler::SStatsView::CanShowColumn

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SStatsView.cpp, строка 1761 · function

```
bool UE::Insights::TimingProfiler::SStatsView::CanShowColumn(const FName ColumnId) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 1761–1764

```
1763 Возвращает true
```

<a id="sym-979963"></a>

## UE::Insights::TimingProfiler::SStatsView::ShowColumn

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SStatsView.cpp, строка 1768 · function

```
void UE::Insights::TimingProfiler::SStatsView::ShowColumn(const FName ColumnId)
```

AST · строки 1768–1817

```
1770 Объявляет — FTableColumn& Column = *Table->FindColumnChecked(ColumnId);
1771 Вызывает Column.Show()
1773 Объявляет — SHeaderRow::FColumn::FArguments ColumnArgs;
1774 Операция — ColumnArgs .ColumnId(Column.GetId()) .DefaultLabel(Column.GetShortName()) .ToolTip(SStatsViewTooltip::GetColumnTooltip(Column)) .HAlignHeader(Column.GetHorizontalAlignment()) .VAlignHeader(VAlign_Center) .HAlignCell(HAlign_Fill) .VAlignCell(VAlign_Fill) .InitialSortMode(Column.GetInitialSortMode()) .SortMode(this, &SStatsView::GetSortModeForColumn, Column.GetId()) .OnSort(this, &SStatsView::OnSortModeChanged) .FillWidth(Column.GetInitialWidth()) //.FixedWidth(Column.IsFixedWidth() ? Column.GetInitialWidth() : TOptional<float>()) .HeaderContent() [ SNew(SBox) .HeightOverride(24.0f) .Padding(FMargin(0.0f)) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(this, &SStatsView::GetColumnHeaderText, Column.GetId()) ] ] .MenuContent() [ TreeViewHeaderRow_GenerateColumnMenu(Column) ]
1803 Объявляет — int32 ColumnIndex = 0;
1804 Объявляет — const int32 NewColumnPosition = Table->GetColumnPositionIndex(ColumnId);
1805 Объявляет — const int32 NumColumns = TreeViewHeaderRow->GetColumns().Num();
1806 Цикл — for (; ColumnIndex < NumColumns; ColumnIndex++)
1808   Объявляет — const SHeaderRow::FColumn& CurrentColumn = TreeViewHeaderRow->GetColumns()[ColumnIndex];
1809   Объявляет — const int32 CurrentColumnPosition = Table->GetColumnPositionIndex(CurrentColumn.ColumnId);
1810   Если (NewColumnPosition < CurrentColumnPosition)
1812     Выходит из ближайшего цикла или switch — break;
1816 Вызывает TreeViewHeaderRow->InsertColumn(ColumnArgs, ColumnIndex)
```

<a id="sym-979964"></a>

## UE::Insights::TimingProfiler::SStatsView::CanHideColumn

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SStatsView.cpp, строка 1823 · function

```
bool UE::Insights::TimingProfiler::SStatsView::CanHideColumn(const FName ColumnId) const
```

AST · строки 1823–1827

```
1825 Объявляет — const FTableColumn& Column = *Table->FindColumnChecked(ColumnId);
1826 Возвращает Column.CanBeHidden()
```

<a id="sym-979965"></a>

## UE::Insights::TimingProfiler::SStatsView::HideColumn

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SStatsView.cpp, строка 1831 · function

```
void UE::Insights::TimingProfiler::SStatsView::HideColumn(const FName ColumnId)
```

AST · строки 1831–1837

```
1833 Объявляет — FTableColumn& Column = *Table->FindColumnChecked(ColumnId);
1834 Вызывает Column.Hide()
1836 Вызывает TreeViewHeaderRow->RemoveColumn(ColumnId)
```

<a id="sym-979966"></a>

## UE::Insights::TimingProfiler::SStatsView::IsColumnVisible

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SStatsView.cpp, строка 1843 · function

```
bool UE::Insights::TimingProfiler::SStatsView::IsColumnVisible(const FName ColumnId) const
```

AST · строки 1843–1847

```
1845 Объявляет — const FTableColumn& Column = *Table->FindColumnChecked(ColumnId);
1846 Возвращает Column.IsVisible()
```

<a id="sym-979967"></a>

## UE::Insights::TimingProfiler::SStatsView::CanToggleColumnVisibility

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SStatsView.cpp, строка 1851 · function

```
bool UE::Insights::TimingProfiler::SStatsView::CanToggleColumnVisibility(const FName ColumnId) const
```

AST · строки 1851–1855

```
1853 Объявляет — const FTableColumn& Column = *Table->FindColumnChecked(ColumnId);
1854 Возвращает !Column.IsVisible() || Column.CanBeHidden()
```

<a id="sym-979968"></a>

## UE::Insights::TimingProfiler::SStatsView::ToggleColumnVisibility

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SStatsView.cpp, строка 1859 · function

```
void UE::Insights::TimingProfiler::SStatsView::ToggleColumnVisibility(const FName ColumnId)
```

AST · строки 1859–1870

```
1861 Объявляет — const FTableColumn& Column = *Table->FindColumnChecked(ColumnId);
1862 Если (Column.IsVisible())
1864   Вызывает HideColumn(ColumnId)
1866 Иначе
1868   Вызывает ShowColumn(ColumnId)
```

<a id="sym-979969"></a>

## UE::Insights::TimingProfiler::SStatsView::ContextMenu_ShowAllColumns_CanExecute

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SStatsView.cpp, строка 1876 · function

```
bool UE::Insights::TimingProfiler::SStatsView::ContextMenu_ShowAllColumns_CanExecute() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 1876–1879

```
1878 Возвращает true
```

<a id="sym-979970"></a>

## UE::Insights::TimingProfiler::SStatsView::ContextMenu_ShowAllColumns_Execute

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SStatsView.cpp, строка 1883 · function

```
void UE::Insights::TimingProfiler::SStatsView::ContextMenu_ShowAllColumns_Execute()
```

AST · строки 1883–1898

```
1885 Записывает в ColumnBeingSorted значение GetDefaultColumnBeingSorted()
1886 Записывает в ColumnSortMode значение GetDefaultColumnSortMode()
1887 Вызывает UpdateCurrentSortingByColumn()
1889 Перебор — for (const TSharedRef<FTableColumn>& ColumnRef : Table->GetColumns())
1891   Объявляет — const FTableColumn& Column = *ColumnRef;
1893   Если (!Column.IsVisible())
1895     Вызывает ShowColumn(Column.GetId())
```

<a id="sym-979971"></a>

## UE::Insights::TimingProfiler::SStatsView::ContextMenu_ShowMinMaxMedColumns_CanExecute

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SStatsView.cpp, строка 1904 · function

```
bool UE::Insights::TimingProfiler::SStatsView::ContextMenu_ShowMinMaxMedColumns_CanExecute() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 1904–1907

```
1906 Возвращает true
```

<a id="sym-979972"></a>

## UE::Insights::TimingProfiler::SStatsView::ContextMenu_ShowMinMaxMedColumns_Execute

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SStatsView.cpp, строка 1911 · function

```
void UE::Insights::TimingProfiler::SStatsView::ContextMenu_ShowMinMaxMedColumns_Execute()
```

AST · строки 1911–1948

```
1913 Объявляет — TSet<FName> Preset = { FStatsViewColumns::NameColumnID, //FStatsViewColumns::MetaGroupNameColumnID, //FStatsViewColumns::TypeColumnID, FStatsViewColumns::CountColumnID, FStatsViewColumns::SumColumnID, FStatsViewColumns::MaxColumnID, FStatsViewColumns::UpperQuartileColumnID, //FStatsViewColumns::AverageColumnID, FStatsViewColumns::MedianColumnID, FStatsViewColumns::LowerQuartileColumnID, FStatsViewColumns::MinColumnID, FStatsViewColumns::DiffColumnID, };
1929 Записывает в ColumnBeingSorted значение FStatsViewColumns::CountColumnID
1930 Записывает в ColumnSortMode значение EColumnSortMode::Descending
1931 Вызывает UpdateCurrentSortingByColumn()
1933 Перебор — for (const TSharedRef<FTableColumn>& ColumnRef : Table->GetColumns())
1935   Объявляет — const FTableColumn& Column = *ColumnRef;
1937   Объявляет — const bool bShouldBeVisible = Preset.Contains(Column.GetId());
1939   Если (bShouldBeVisible && !Column.IsVisible())
1941     Вызывает ShowColumn(Column.GetId())
1943   Иначе
1943     Если (!bShouldBeVisible && Column.IsVisible())
1945       Вызывает HideColumn(Column.GetId())
```

<a id="sym-979973"></a>

## UE::Insights::TimingProfiler::SStatsView::ContextMenu_ResetColumns_CanExecute

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SStatsView.cpp, строка 1954 · function

```
bool UE::Insights::TimingProfiler::SStatsView::ContextMenu_ResetColumns_CanExecute() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 1954–1957

```
1956 Возвращает true
```

<a id="sym-979974"></a>

## UE::Insights::TimingProfiler::SStatsView::ContextMenu_ResetColumns_Execute

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SStatsView.cpp, строка 1961 · function

```
void UE::Insights::TimingProfiler::SStatsView::ContextMenu_ResetColumns_Execute()
```

AST · строки 1961–1980

```
1963 Записывает в ColumnBeingSorted значение GetDefaultColumnBeingSorted()
1964 Записывает в ColumnSortMode значение GetDefaultColumnSortMode()
1965 Вызывает UpdateCurrentSortingByColumn()
1967 Перебор — for (const TSharedRef<FTableColumn>& ColumnRef : Table->GetColumns())
1969   Объявляет — const FTableColumn& Column = *ColumnRef;
1971   Если (Column.ShouldBeVisible() && !Column.IsVisible())
1973     Вызывает ShowColumn(Column.GetId())
1975   Иначе
1975     Если (!Column.ShouldBeVisible() && Column.IsVisible())
1977       Вызывает HideColumn(Column.GetId())
```

<a id="sym-979975"></a>

## UE::Insights::TimingProfiler::SStatsView::Reset

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SStatsView.cpp, строка 1984 · function

```
void UE::Insights::TimingProfiler::SStatsView::Reset()
```

AST · строки 1984–1990

```
1986 Вызывает Aggregator->Cancel()
1987 Вызывает Aggregator->SetTimeInterval(0.0, 0.0)
1989 Вызывает RebuildTree(true)
```

<a id="sym-979976"></a>

## UE::Insights::TimingProfiler::SStatsView::Tick

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SStatsView.cpp, строка 1994 · function

```
void UE::Insights::TimingProfiler::SStatsView::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 1994–2012

```
1997 Объявляет — static uint64 NextTimestamp = 0;
1998 Объявляет — const uint64 Time = FPlatformTime::Cycles64();
1999 Если (Time > NextTimestamp)
2001   Вызывает RebuildTree(false)
2006   Объявляет — const double WaitTimeSec = 0.1 + StatsNodes.Num() / 20000.0;
2007   Объявляет — const uint64 WaitTime = static_cast<uint64>(WaitTimeSec / FPlatformTime::GetSecondsPerCycle64());
2008   Записывает в NextTimestamp значение Time + WaitTime
2011 Вызывает Aggregator->Tick(Session, InCurrentTime, InDeltaTime, [this]() { FinishAggregation(); })
```

<a id="sym-979977"></a>

## UE::Insights::TimingProfiler::SStatsView::Tick::__anon439e8f310902

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SStatsView.cpp, строка 2011 · function

```
UE::Insights::TimingProfiler::SStatsView::Tick::__anon439e8f310902()
```

Лямбда AST · строки 2011–2011

```
2011 Захват лямбды — [this]
2011 Вызывает FinishAggregation()
```

<a id="sym-979978"></a>

## UE::Insights::TimingProfiler::SStatsView::RebuildTree

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SStatsView.cpp, строка 2016 · function

```
void UE::Insights::TimingProfiler::SStatsView::RebuildTree(bool bResync)
```

AST · строки 2016–2141

```
2018 Объявляет — FStopwatch Stopwatch;
2019 Вызывает Stopwatch.Start()
2021 Объявляет — FStopwatch SyncStopwatch;
2022 Вызывает SyncStopwatch.Start()
2024 Если (bResync)
2026   Вызывает StatsNodes.Empty()
2027   Вызывает StatsNodesIdMap.Empty()
2030 Объявляет — uint32 AddedNodeCount = 0;
2032 Если (Session.IsValid())
2034   Объявляет — TraceServices::FAnalysisSessionReadScope SessionReadScope(*Session.Get());
2036   Объявляет — const TraceServices::ICounterProvider& CountersProvider = TraceServices::ReadCounterProvider(*Session.Get());
2038   Объявляет — const uint32 PreviousNodeCount = StatsNodes.Num();
2039   Объявляет — const uint32 CounterCount = static_cast<uint32>(CountersProvider.GetCounterCount());
2040   Если (CounterCount != PreviousNodeCount)
2042     Вызывает check(CounterCount > PreviousNodeCount)
2044     Вызывает StatsNodes.Reserve(CounterCount)
2045     Вызывает StatsNodesIdMap.Reserve(CounterCount)
2049     Объявляет — uint32 CounterIndex = PreviousNodeCount;
2050     Вызывает CountersProvider.EnumerateCounters( [this, &CounterIndex, &AddedNodeCount] (uint32 CounterId, const TraceServices::ICounter& Counter) { auto DeduceGroup = [](const TraceServices::ICounter& Counter) { static const FName MemoryGroup(TEXT("Memory")); static const FName BandwidthGroup(TEXT("Bandwidth")); static const FName PercentGroup(TEXT("Percent")); static const FName MiscFloatGroup(TEXT("Misc_double")); static const FName MiscInt64Group(TEXT("Misc_int64")); switch (Counter.GetDisplayHint()) { case TraceServices::CounterDisplayHint_Memory: return MemoryGroup; case TraceServices::CounterDisplayHint_Bandwidth: return BandwidthGroup; case TraceServices::CounterDisplayHint_Percent: return PercentGroup; } return Counter.IsFloatingPoint() ? MiscFloatGroup : MiscInt64Group; }; FStatsNodePtr NodePtr = StatsNodesIdMap.FindRef(CounterId); if (!NodePtr) { ++CounterIndex; const FText DisplayName = FText::FromName(Counter.GetName()); const FName Group = Counter.GetGroup() ? Counter.GetGroup() : DeduceGroup(Counter); const EStatsNodeType Type = EStatsNodeType::Counter; const EStatsNodeDataType DataType = Counter.IsFloatingPoint() ? EStatsNodeDataType::Double : EStatsNodeDataType::Int64; NodePtr = MakeShared<FStatsNode>(CounterId, DisplayName, Group, Type, DataType); UpdateNode(NodePtr); StatsNodes.Add(NodePtr); StatsNodesIdMap.Add(CounterId, NodePtr); ++AddedNodeCount; } })
2089     Вызывает check(AddedNodeCount == CounterIndex - PreviousNodeCount)
2090     Вызывает ensure(StatsNodes.Num() == CounterCount)
2094 Вызывает SyncStopwatch.Stop()
2096 Если (bResync || AddedNodeCount > 0)
2099   Если (StatsNodes.Num() > 10000)
2101     Записывает в ColumnBeingSorted значение NAME_None
2102     Записывает в ColumnSortMode значение GetDefaultColumnSortMode()
2103     Вызывает UpdateCurrentSortingByColumn()
2106   Вызывает UpdateTree()
2107   Вызывает Aggregator->Cancel()
2108   Вызывает Aggregator->Start()
2111   Объявляет — TArray<FStatsNodePtr> SelectedItems;
2112   Вызывает TreeView->GetSelectedItems(SelectedItems)
2114   Вызывает TreeView->RebuildList()
2117   Если (SelectedItems.Num() > 0)
2119     Вызывает TreeView->ClearSelection()
2120     Перебор — for (FStatsNodePtr& NodePtr : SelectedItems)
2122       Записывает в NodePtr значение GetCounterNode(NodePtr->GetCounterId())
2124     Вызывает SelectedItems.RemoveAll([](const FStatsNodePtr& NodePtr) { return !NodePtr.IsValid(); })
2125     Если (SelectedItems.Num() > 0)
2127       Вызывает TreeView->SetItemSelection(SelectedItems, true)
2128       Вызывает TreeView->RequestScrollIntoView(SelectedItems.Last())
2133 Вызывает Stopwatch.Stop()
2134 Объявляет — const double TotalTime = Stopwatch.GetAccumulatedTime();
2135 Если (TotalTime > 0.01)
2137   Объявляет — const double SyncTime = SyncStopwatch.GetAccumulatedTime();
2138   Вызывает UE_LOGF(LogTimingProfiler, Log, "[Counters] Tree view rebuilt in %.4fs (sync: %.4fs + update: %.4fs) --> %d counters (%d added)", TotalTime, SyncTime, TotalTime - SyncTime, StatsNodes.Num(), AddedNodeCount)
```

<a id="sym-979979"></a>

## UE::Insights::TimingProfiler::SStatsView::RebuildTree::__anon439e8f310a02

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SStatsView.cpp, строка 2053 · function

```
UE::Insights::TimingProfiler::SStatsView::RebuildTree::__anon439e8f310a02(uint32 CounterId, const TraceServices::ICounter& Counter)
```

Лямбда AST · строки 2053–2088

```
2051 Захват лямбды — [this, &CounterIndex, &AddedNodeCount]
2054 Объявляет — auto DeduceGroup = [](const TraceServices::ICounter& Counter) { static const FName MemoryGroup(TEXT("Memory")); static const FName BandwidthGroup(TEXT("Bandwidth")); static const FName PercentGroup(TEXT("Percent")); static const FName MiscFloatGroup(TEXT("Misc_double")); static const FName MiscInt64Group(TEXT("Misc_int64")); switch (Counter.GetDisplayHint()) { case TraceServices::CounterDisplayHint_Memory: return MemoryGroup; case TraceServices::CounterDisplayHint_Bandwidth: return BandwidthGroup; case TraceServices::CounterDisplayHint_Percent: return PercentGroup; } return Counter.IsFloatingPoint() ? MiscFloatGroup : MiscInt64Group; };
2074 Объявляет — FStatsNodePtr NodePtr = StatsNodesIdMap.FindRef(CounterId);
2075 Если (!NodePtr)
2077   Операция — ++CounterIndex
2078   Объявляет — const FText DisplayName = FText::FromName(Counter.GetName());
2079   Объявляет — const FName Group = Counter.GetGroup() ? Counter.GetGroup() : DeduceGroup(Counter);
2080   Объявляет — const EStatsNodeType Type = EStatsNodeType::Counter;
2081   Объявляет — const EStatsNodeDataType DataType = Counter.IsFloatingPoint() ? EStatsNodeDataType::Double : EStatsNodeDataType::Int64;
2082   Записывает в NodePtr значение MakeShared<FStatsNode>(CounterId, DisplayName, Group, Type, DataType)
2083   Вызывает UpdateNode(NodePtr)
2084   Вызывает StatsNodes.Add(NodePtr)
2085   Вызывает StatsNodesIdMap.Add(CounterId, NodePtr)
2086   Операция — ++AddedNodeCount
```

<a id="sym-979980"></a>

## UE::Insights::TimingProfiler::SStatsView::RebuildTree::__anon439e8f310a02::__anon439e8f310b02

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SStatsView.cpp, строка 2055 · function

```
UE::Insights::TimingProfiler::SStatsView::RebuildTree::__anon439e8f310a02::__anon439e8f310b02(const TraceServices::ICounter& Counter)
```

Лямбда AST · строки 2055–2072

```
2054 Захват лямбды — []
2056 Объявляет — static const FName MemoryGroup(TEXT("Memory"));
2057 Объявляет — static const FName BandwidthGroup(TEXT("Bandwidth"));
2058 Объявляет — static const FName PercentGroup(TEXT("Percent"));
2059 Объявляет — static const FName MiscFloatGroup(TEXT("Misc_double"));
2060 Объявляет — static const FName MiscInt64Group(TEXT("Misc_int64"));
2062 Выбор ветви — switch (Counter.GetDisplayHint())
2064   Ветка TraceServices::CounterDisplayHint_Memory
2065     Возвращает MemoryGroup
2066   Ветка TraceServices::CounterDisplayHint_Bandwidth
2067     Возвращает BandwidthGroup
2068   Ветка TraceServices::CounterDisplayHint_Percent
2069     Возвращает PercentGroup
2071 Возвращает Counter.IsFloatingPoint() ? MiscFloatGroup : MiscInt64Group
```

<a id="sym-979981"></a>

## UE::Insights::TimingProfiler::SStatsView::RebuildTree::__anon439e8f310c02

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SStatsView.cpp, строка 2124 · function

```
UE::Insights::TimingProfiler::SStatsView::RebuildTree::__anon439e8f310c02(const FStatsNodePtr& NodePtr)
```

Лямбда AST · строки 2124–2124

```
2124 Захват лямбды — []
2124 Возвращает !NodePtr.IsValid()
```

<a id="sym-979982"></a>

## UE::Insights::TimingProfiler::SStatsView::UpdateNode

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SStatsView.cpp, строка 2145 · function

```
void UE::Insights::TimingProfiler::SStatsView::UpdateNode(FStatsNodePtr NodePtr)
```

AST · строки 2145–2160

```
2147 Объявляет — bool bAddedToGraphFlag = false;
2149 Если (!NodePtr->IsGroup())
2151   Объявляет — TSharedPtr<FTimingGraphTrack> GraphTrack = GetTimingViewMainGraphTrack();
2152   Если (GraphTrack.IsValid())
2154     Объявляет — TSharedPtr<FTimingGraphSeries> Series = GraphTrack->GetStatsCounterSeries(NodePtr->GetCounterId());
2155     Записывает в bAddedToGraphFlag значение Series.IsValid()
2159 Вызывает NodePtr->SetAddedToGraphFlag(bAddedToGraphFlag)
```

<a id="sym-979983"></a>

## UE::Insights::TimingProfiler::SStatsView::ResetStats

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SStatsView.cpp, строка 2164 · function

```
void UE::Insights::TimingProfiler::SStatsView::ResetStats()
```

AST · строки 2164–2168

```
2166 Вызывает Aggregator->Cancel()
2167 Вызывает Aggregator->SetTimeInterval(0.0, 0.0)
```

<a id="sym-979984"></a>

## UE::Insights::TimingProfiler::SStatsView::UpdateStats

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SStatsView.cpp, строка 2172 · function

```
void UE::Insights::TimingProfiler::SStatsView::UpdateStats(double StartTime,double EndTime)
```

AST · строки 2172–2177

```
2174 Вызывает Aggregator->Cancel()
2175 Вызывает Aggregator->SetTimeInterval(StartTime, EndTime)
2176 Вызывает Aggregator->Start()
```

<a id="sym-979985"></a>

## UE::Insights::TimingProfiler::SStatsView::FinishAggregation

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SStatsView.cpp, строка 2181 · function

```
void UE::Insights::TimingProfiler::SStatsView::FinishAggregation()
```

AST · строки 2181–2210

```
2183 Перебор — for (const FStatsNodePtr& NodePtr : StatsNodes)
2185   Вызывает NodePtr->ResetAggregatedStats()
2188 Вызывает Aggregator->ApplyResultsTo(StatsNodesIdMap)
2189 Вызывает Aggregator->ResetResults()
2192 Перебор — for (const FStatsNodePtr& NodePtr : StatsNodes)
2194   Объявляет — TSharedPtr<ITableRow> TableRowPtr = TreeView->WidgetFromItem(NodePtr);
2195   Если (TableRowPtr.IsValid())
2197     Объявляет — TSharedPtr<SStatsTableRow> RowPtr = StaticCastSharedPtr<SStatsTableRow, ITableRow>(TableRowPtr);
2198     Вызывает RowPtr->InvalidateContent()
2202 Вызывает UpdateTree()
2205 Объявляет — TArray<FStatsNodePtr> SelectedNodes = TreeView->GetSelectedItems();
2206 Если (SelectedNodes.Num() > 0)
2208   Вызывает TreeView->RequestScrollIntoView(SelectedNodes.Last())
```

<a id="sym-979986"></a>

## UE::Insights::TimingProfiler::SStatsView::GetCounterNode

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SStatsView.cpp, строка 2214 · function

```
FStatsNodePtr UE::Insights::TimingProfiler::SStatsView::GetCounterNode(uint32 CounterId) const
```

Возвращает результат StatsNodesIdMap.FindRef с аргументами CounterId. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2214–2217

```
2216 Возвращает StatsNodesIdMap.FindRef(CounterId)
```

<a id="sym-979987"></a>

## UE::Insights::TimingProfiler::SStatsView::SelectCounterNode

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SStatsView.cpp, строка 2221 · function

```
void UE::Insights::TimingProfiler::SStatsView::SelectCounterNode(uint32 CounterId)
```

AST · строки 2221–2229

```
2223 Объявляет — FStatsNodePtr NodePtr = GetCounterNode(CounterId);
2224 Если (NodePtr)
2226   Вызывает TreeView->SetSelection(NodePtr)
2227   Вызывает TreeView->RequestScrollIntoView(NodePtr)
```

<a id="sym-979988"></a>

## UE::Insights::TimingProfiler::SStatsView::GetTimingViewMainGraphTrack

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SStatsView.cpp, строка 2233 · function

```
TSharedPtr<FTimingGraphTrack> UE::Insights::TimingProfiler::SStatsView::GetTimingViewMainGraphTrack() const
```

AST · строки 2233–2237

```
2235 Объявляет — TSharedPtr<STimingView> TimingView = GetTimingView();
2236 Возвращает TimingView.IsValid() ? TimingView->GetMainTimingGraphTrack() : nullptr
```

<a id="sym-979989"></a>

## UE::Insights::TimingProfiler::SStatsView::ToggleGraphSeries

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SStatsView.cpp, строка 2241 · function

```
void UE::Insights::TimingProfiler::SStatsView::ToggleGraphSeries(TSharedRef<FTimingGraphTrack> GraphTrack,FStatsNodeRef NodePtr) const
```

AST · строки 2241–2258

```
2243 Объявляет — const uint32 CounterId = NodePtr->GetCounterId();
2244 Объявляет — TSharedPtr<FTimingGraphSeries> Series = GraphTrack->GetStatsCounterSeries(CounterId);
2245 Если (Series.IsValid())
2247   Вызывает GraphTrack->RemoveStatsCounterSeries(CounterId)
2248   Вызывает GraphTrack->SetDirtyFlag()
2249   Вызывает NodePtr->SetAddedToGraphFlag(false)
2251 Иначе
2253   Вызывает GraphTrack->Show()
2254   Записывает в Series значение GraphTrack->AddStatsCounterSeries(CounterId, NodePtr->GetColor())
2255   Вызывает GraphTrack->SetDirtyFlag()
2256   Вызывает NodePtr->SetAddedToGraphFlag(true)
```

<a id="sym-979990"></a>

## UE::Insights::TimingProfiler::SStatsView::IsSeriesInTimingViewMainGraph

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SStatsView.cpp, строка 2262 · function

```
bool UE::Insights::TimingProfiler::SStatsView::IsSeriesInTimingViewMainGraph(FStatsNodePtr CounterNode) const
```

AST · строки 2262–2274

```
2264 Объявляет — TSharedPtr<FTimingGraphTrack> GraphTrack = GetTimingViewMainGraphTrack();
2265 Если (GraphTrack.IsValid())
2267   Объявляет — const uint32 CounterId = CounterNode->GetCounterId();
2268   Объявляет — TSharedPtr<FTimingGraphSeries> Series = GraphTrack->GetStatsCounterSeries(CounterId);
2270   Возвращает Series.IsValid()
2273 Возвращает false
```

<a id="sym-979991"></a>

## UE::Insights::TimingProfiler::SStatsView::ToggleTimingViewMainGraphEventSeries

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SStatsView.cpp, строка 2278 · function

```
void UE::Insights::TimingProfiler::SStatsView::ToggleTimingViewMainGraphEventSeries(FStatsNodePtr CounterNode) const
```

AST · строки 2278–2285

```
2280 Объявляет — TSharedPtr<FTimingGraphTrack> GraphTrack = GetTimingViewMainGraphTrack();
2281 Если (GraphTrack.IsValid())
2283   Вызывает ToggleGraphSeries(GraphTrack.ToSharedRef(), CounterNode.ToSharedRef())
```

<a id="sym-979992"></a>

## UE::Insights::TimingProfiler::SStatsView::ContextMenu_CopySelectedToClipboard_CanExecute

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SStatsView.cpp, строка 2291 · function

```
bool UE::Insights::TimingProfiler::SStatsView::ContextMenu_CopySelectedToClipboard_CanExecute() const
```

AST · строки 2291–2294

```
2293 Возвращает TreeView->GetNumItemsSelected() > 0
```

<a id="sym-979993"></a>

## UE::Insights::TimingProfiler::SStatsView::ContextMenu_CopySelectedToClipboard_Execute

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SStatsView.cpp, строка 2298 · function

```
void UE::Insights::TimingProfiler::SStatsView::ContextMenu_CopySelectedToClipboard_Execute()
```

AST · строки 2298–2305

```
2300 Если (Table->IsValid())
2302   Объявляет — const ESortMode SortMode = ColumnSortMode == EColumnSortMode::Ascending ? Insights::ESortMode::Ascending : Insights::ESortMode::Descending;
2303   Вызывает UE::Insights::CopyToClipboard(Table.ToSharedRef(), TreeView->GetSelectedItems(), CurrentSorter, SortMode)
```

<a id="sym-979994"></a>

## UE::Insights::TimingProfiler::SStatsView::ContextMenu_CopySelectedNameToClipboard_CanExecute

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SStatsView.cpp, строка 2309 · function

```
bool UE::Insights::TimingProfiler::SStatsView::ContextMenu_CopySelectedNameToClipboard_CanExecute() const
```

AST · строки 2309–2312

```
2311 Возвращает TreeView->GetNumItemsSelected() > 0
```

<a id="sym-979995"></a>

## UE::Insights::TimingProfiler::SStatsView::ContextMenu_CopySelectedNameToClipboard_Execute

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SStatsView.cpp, строка 2316 · function

```
void UE::Insights::TimingProfiler::SStatsView::ContextMenu_CopySelectedNameToClipboard_Execute()
```

AST · строки 2316–2323

```
2318 Если (Table->IsValid())
2320   Объявляет — const ESortMode SortMode = ColumnSortMode == EColumnSortMode::Ascending ? Insights::ESortMode::Ascending : Insights::ESortMode::Descending;
2321   Вызывает UE::Insights::CopyNameToClipboard(Table.ToSharedRef(), TreeView->GetSelectedItems(), CurrentSorter, SortMode)
```

<a id="sym-979996"></a>

## UE::Insights::TimingProfiler::SStatsView::ContextMenu_Export_CanExecute

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SStatsView.cpp, строка 2329 · function

```
bool UE::Insights::TimingProfiler::SStatsView::ContextMenu_Export_CanExecute() const
```

AST · строки 2329–2332

```
2331 Возвращает TreeView->GetNumItemsSelected() > 0
```

<a id="sym-979997"></a>

## UE::Insights::TimingProfiler::SStatsView::ContextMenu_Export_Execute

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SStatsView.cpp, строка 2336 · function

```
void UE::Insights::TimingProfiler::SStatsView::ContextMenu_Export_Execute()
```

AST · строки 2336–2433

```
2338 Если (!Table->IsValid())
2340   Завершает вызов без значения
2343 Объявляет — TArray<FStatsNodePtr> SelectedStatsNodes = TreeView->GetSelectedItems();
2344 Если (SelectedStatsNodes.Num() == 0)
2346   Завершает вызов без значения
2349 Объявляет — TArray<FBaseTreeNodePtr> SelectedNodes;
2350 Перебор — for (FStatsNodePtr Node : SelectedStatsNodes)
2352   Вызывает SelectedNodes.Add(Node)
2355 Объявляет — const FString DialogTitle = LOCTEXT("Export_Title", "Export Aggregated Counter Stats").ToString();
2356 Объявляет — const FString DefaultFile = TEXT("CounterStats.tsv");
2357 Объявляет — FString Filename;
2358 Если (!OpenSaveTextFileDialog(DialogTitle, DefaultFile, Filename))
2360   Завершает вызов без значения
2363 Объявляет — TUniquePtr<IFileHandle> ExportFileHandle{ OpenExportFile(*Filename) };
2364 Если (!ExportFileHandle)
2366   Завершает вызов без значения
2369 Объявляет — FStopwatch Stopwatch;
2370 Вызывает Stopwatch.Start()
2372 Объявляет — bool bIsCSV = Filename.EndsWith(TEXT(".csv"));
2373 Объявляет — FUtf8FileWriter Writer(ExportFileHandle.Get(), bIsCSV);
2375 Объявляет — TArray<TSharedRef<FTableColumn>> VisibleColumns;
2376 Вызывает Table->GetVisibleColumns(VisibleColumns)
2380 Объявляет — bool bIsFirstColumn = true;
2381 Перебор — for (const TSharedRef<FTableColumn>& ColumnRef : VisibleColumns)
2383   Если (bIsFirstColumn)
2385     Записывает в bIsFirstColumn значение false
2387   Иначе
2389     Вызывает Writer.AppendSeparator()
2392   Объявляет — FString ColumnName = ColumnRef->GetShortName().ToString();
2393   Вызывает Writer.AppendValue(ColumnName)
2395 Вызывает Writer.AppendLineEnd()
2398 Если (CurrentSorter.IsValid())
2400   Вызывает CurrentSorter->Sort(SelectedNodes, ColumnSortMode == EColumnSortMode::Ascending ? ESortMode::Ascending : ESortMode::Descending)
2403 Объявляет — const int32 NodeCount = SelectedNodes.Num();
2404 Цикл — for (int32 Index = 0; Index < NodeCount; Index++)
2406   Объявляет — const FBaseTreeNodePtr& Node = SelectedNodes[Index];
2408   Объявляет — bool bIsFirstColumn = true;
2409   Перебор — for (const TSharedRef<FTableColumn>& ColumnRef : VisibleColumns)
2411     Если (bIsFirstColumn)
2413       Записывает в bIsFirstColumn значение false
2415     Иначе
2417       Вызывает Writer.AppendSeparator()
2420     Объявляет — FString Value = ColumnRef->GetValueAsSerializableString(*Node);
2421     Вызывает Writer.AppendValue(Value)
2423   Вызывает Writer.AppendLineEnd()
2426 Вызывает Writer.Flush()
2427 Вызывает ExportFileHandle->Flush()
2428 Вызывает ExportFileHandle.Reset()
2430 Вызывает Stopwatch.Stop()
2431 Объявляет — const double TotalTime = Stopwatch.GetAccumulatedTime();
2432 Вызывает UE_LOGF(TraceInsights, Log, "Exported aggregated counter stats to file in %.3fs (\"%ls\").", TotalTime, *Filename)
```

<a id="sym-979998"></a>

## UE::Insights::TimingProfiler::SStatsView::ContextMenu_ExportValues_CanExecute

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SStatsView.cpp, строка 2437 · function

```
bool UE::Insights::TimingProfiler::SStatsView::ContextMenu_ExportValues_CanExecute() const
```

AST · строки 2437–2441

```
2439 Объявляет — FStatsNodePtr SelectedNode = GetSingleSelectedStatsNode();
2440 Возвращает SelectedNode.IsValid() && !SelectedNode->IsGroup()
```

<a id="sym-979999"></a>

## UE::Insights::TimingProfiler::SStatsView::ContextMenu_ExportValues_Execute

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SStatsView.cpp, строка 2445 · function

```
void UE::Insights::TimingProfiler::SStatsView::ContextMenu_ExportValues_Execute() const
```

AST · строки 2445–2502

```
2447 Если (!Session.IsValid())
2449   Завершает вызов без значения
2452 Объявляет — FStatsNodePtr SelectedNode = GetSingleSelectedStatsNode();
2453 Если (!SelectedNode.IsValid() || SelectedNode->IsGroup())
2455   Завершает вызов без значения
2458 Объявляет — const uint32 CounterId = SelectedNode->GetCounterId();
2459 Объявляет — FString CounterName = SelectedNode->GetDisplayName().ToString();
2461 Объявляет — const FString DialogTitle = LOCTEXT("ExportValues_Title", "Export Counter Values").ToString();
2463 Объявляет — FString DefaultFile = CounterName.Replace(TEXT("(1/frame)"), TEXT("(1 per frame)"));
2464 Вызывает DefaultFile.ReplaceCharInline(TEXT('.'), TEXT('_'))
2465 Записывает в DefaultFile значение FPaths::MakeValidFileName(DefaultFile, TCHAR('_'))
2466 Если (DefaultFile.IsEmpty() || DefaultFile[DefaultFile.Len() - 1] == TEXT(' '))
2468   Обновляет DefaultFile операцией += с TEXT('_')
2470 Записывает в DefaultFile значение TEXT("CounterValues ") + DefaultFile + TEXT(".tsv")
2472 Объявляет — FString Filename;
2473 Если (!OpenSaveTextFileDialog(DialogTitle, DefaultFile, Filename))
2475   Завершает вызов без значения
2478 Объявляет — FTimingExporter Exporter(*Session.Get());
2479 Объявляет — FTimingExporter::FExportCounterParams Params;
2484 Записывает в Params.IntervalStartTime значение -std::numeric_limits<double>::infinity()
2485 Записывает в Params.IntervalEndTime значение +std::numeric_limits<double>::infinity()
2487 Объявляет — TSharedPtr<STimingView> TimingView = GetTimingView();
2488 Если (TimingView.IsValid())
2490   Объявляет — const double SelectionStartTime = TimingView->GetSelectionStartTime();
2491   Объявляет — const double SelectionEndTime = TimingView->GetSelectionEndTime();
2492   Если (SelectionStartTime < SelectionEndTime)
2494     Записывает в Params.IntervalStartTime значение SelectionStartTime
2495     Записывает в Params.IntervalEndTime значение SelectionEndTime
2501 Вызывает Exporter.ExportCounterAsText(*Filename, CounterId, Params)
```

<a id="sym-980000"></a>

## UE::Insights::TimingProfiler::SStatsView::ContextMenu_ExportOps_CanExecute

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SStatsView.cpp, строка 2506 · function

```
bool UE::Insights::TimingProfiler::SStatsView::ContextMenu_ExportOps_CanExecute() const
```

AST · строки 2506–2510

```
2508 Объявляет — FStatsNodePtr SelectedNode = GetSingleSelectedStatsNode();
2509 Возвращает SelectedNode.IsValid() && !SelectedNode->IsGroup()
```

