# Записи 984001–985000

[По модулям](README.md) · [Предыдущий том](symbols-0984.md) · [Следующий том](symbols-0986.md)

<a id="sym-984001"></a>

## UE::Insights::SAdvancedFilter::Reset

Source/Developer/TraceInsightsCore/Public/InsightsCore/Filter/Widgets/SAdvancedFilter.h, строка 46 · prototype

```
UE_API void UE::Insights::SAdvancedFilter::Reset()
```

Реализация для этой записи пока не установлена.

<a id="sym-984002"></a>

## UE::Insights::SAdvancedFilter::SetParentTab

Source/Developer/TraceInsightsCore/Public/InsightsCore/Filter/Widgets/SAdvancedFilter.h, строка 48 · function

```
void UE::Insights::SAdvancedFilter::SetParentTab(const TSharedPtr<SDockTab> InTab)
```

Выполняет присваивание ParentTab из InTab. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 48–48

```
48 Записывает в ParentTab значение InTab
```

<a id="sym-984003"></a>

## UE::Insights::SAdvancedFilter::GetParentTab

Source/Developer/TraceInsightsCore/Public/InsightsCore/Filter/Widgets/SAdvancedFilter.h, строка 49 · function

```
const TWeakPtr<SDockTab> UE::Insights::SAdvancedFilter::GetParentTab()
```

AST · строки 49–49

```
49 Возвращает ParentTab
```

<a id="sym-984004"></a>

## UE::Insights::SAdvancedFilter::RequestClose

Source/Developer/TraceInsightsCore/Public/InsightsCore/Filter/Widgets/SAdvancedFilter.h, строка 51 · prototype

```
UE_API void UE::Insights::SAdvancedFilter::RequestClose()
```

[Разбор связанной реализации](symbols-0984.md#sym-983323)

<a id="sym-984005"></a>

## UE::Insights::SAdvancedFilter::InitCommandList

Source/Developer/TraceInsightsCore/Public/InsightsCore/Filter/Widgets/SAdvancedFilter.h, строка 54 · prototype

```
UE_API void UE::Insights::SAdvancedFilter::InitCommandList()
```

[Разбор связанной реализации](symbols-0984.md#sym-983319)

<a id="sym-984006"></a>

## UE::Insights::SAdvancedFilter::OK_OnClicked

Source/Developer/TraceInsightsCore/Public/InsightsCore/Filter/Widgets/SAdvancedFilter.h, строка 56 · prototype

```
UE_API FReply UE::Insights::SAdvancedFilter::OK_OnClicked()
```

Реализация для этой записи пока не установлена.

<a id="sym-984007"></a>

## UE::Insights::SAdvancedFilter::Cancel_OnClicked

Source/Developer/TraceInsightsCore/Public/InsightsCore/Filter/Widgets/SAdvancedFilter.h, строка 58 · prototype

```
UE_API FReply UE::Insights::SAdvancedFilter::Cancel_OnClicked()
```

[Разбор связанной реализации](symbols-0984.md#sym-983322)

<a id="sym-984008"></a>

## UE::Insights::SFilterConfigurator::SFilterConfigurator

Source/Developer/TraceInsightsCore/Public/InsightsCore/Filter/Widgets/SFilterConfigurator.h, строка 32 · prototype

```
UE_API UE::Insights::SFilterConfigurator::SFilterConfigurator()
```

[Разбор связанной реализации](symbols-0984.md#sym-983324)

Комментарий исходника

```
Default constructor.
```

<a id="sym-984009"></a>

## UE::Insights::SFilterConfigurator::~SFilterConfigurator

Source/Developer/TraceInsightsCore/Public/InsightsCore/Filter/Widgets/SFilterConfigurator.h, строка 35 · prototype

```
UE_API UE::Insights::SFilterConfigurator::~SFilterConfigurator()
```

[Разбор связанной реализации](symbols-0984.md#sym-983325)

Комментарий исходника

```
Virtual destructor.
```

<a id="sym-984010"></a>

## UE::Insights::SFilterConfigurator::SLATE_BEGIN_ARGS

Source/Developer/TraceInsightsCore/Public/InsightsCore/Filter/Widgets/SFilterConfigurator.h, строка 37 · function

```
UE::Insights::SFilterConfigurator::SLATE_BEGIN_ARGS(SFilterConfigurator)
```

AST · строки 37–37

```
37 Пустое тело функции.
```

<a id="sym-984011"></a>

## UE::Insights::SFilterConfigurator::SLATE_END_ARGS

Source/Developer/TraceInsightsCore/Public/InsightsCore/Filter/Widgets/SFilterConfigurator.h, строка 38 · prototype

```
UE::Insights::SFilterConfigurator::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-984012"></a>

## UE::Insights::SFilterConfigurator::Reset

Source/Developer/TraceInsightsCore/Public/InsightsCore/Filter/Widgets/SFilterConfigurator.h, строка 46 · prototype

```
UE_API void UE::Insights::SFilterConfigurator::Reset()
```

Реализация для этой записи пока не установлена.

<a id="sym-984013"></a>

## UE::Insights::SFilterConfigurator::TreeView_OnGetChildren

Source/Developer/TraceInsightsCore/Public/InsightsCore/Filter/Widgets/SFilterConfigurator.h, строка 53 · prototype

```
UE_API void UE::Insights::SFilterConfigurator::TreeView_OnGetChildren(FFilterConfiguratorNodePtr InParent,TArray<FFilterConfiguratorNodePtr> & OutChildren)
```

Комментарий исходника

```
Called by STreeView to retrieves the children for the specified parent item.
@param InParent    - The parent node to retrieve the children from.
@param OutChildren - List of children for the parent node.
```

<a id="sym-984014"></a>

## UE::Insights::SFilterConfigurator::TreeView_OnGenerateRow

Source/Developer/TraceInsightsCore/Public/InsightsCore/Filter/Widgets/SFilterConfigurator.h, строка 56 · prototype

```
UE_API TSharedRef<class ITableRow> UE::Insights::SFilterConfigurator::TreeView_OnGenerateRow(FFilterConfiguratorNodePtr TreeNode,const TSharedRef<class STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-0984.md#sym-983329)

Комментарий исходника

```
Called by STreeView to generate a table row for the specified item.
```

<a id="sym-984015"></a>

## UE::Insights::SFilterConfigurator::SetParentTab

Source/Developer/TraceInsightsCore/Public/InsightsCore/Filter/Widgets/SFilterConfigurator.h, строка 58 · function

```
void UE::Insights::SFilterConfigurator::SetParentTab(const TSharedPtr<SDockTab> InTab)
```

Выполняет присваивание ParentTab из InTab. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 58–58

```
58 Записывает в ParentTab значение InTab
```

<a id="sym-984016"></a>

## UE::Insights::SFilterConfigurator::GetParentTab

Source/Developer/TraceInsightsCore/Public/InsightsCore/Filter/Widgets/SFilterConfigurator.h, строка 59 · function

```
const TWeakPtr<SDockTab> UE::Insights::SFilterConfigurator::GetParentTab()
```

AST · строки 59–59

```
59 Возвращает ParentTab
```

<a id="sym-984017"></a>

## UE::Insights::SFilterConfigurator::RequestClose

Source/Developer/TraceInsightsCore/Public/InsightsCore/Filter/Widgets/SFilterConfigurator.h, строка 61 · prototype

```
UE_API void UE::Insights::SFilterConfigurator::RequestClose()
```

Реализация для этой записи пока не установлена.

<a id="sym-984018"></a>

## UE::Insights::SFilterConfigurator::InitCommandList

Source/Developer/TraceInsightsCore/Public/InsightsCore/Filter/Widgets/SFilterConfigurator.h, строка 64 · prototype

```
UE_API void UE::Insights::SFilterConfigurator::InitCommandList()
```

[Разбор связанной реализации](symbols-0984.md#sym-983326)

<a id="sym-984019"></a>

## UE::Insights::SFilterConfigurator::SetInitialExpansionRec

Source/Developer/TraceInsightsCore/Public/InsightsCore/Filter/Widgets/SFilterConfigurator.h, строка 66 · prototype

```
UE_API void UE::Insights::SFilterConfigurator::SetInitialExpansionRec(const FFilterConfiguratorNodePtr & Node,bool Value)
```

[Разбор связанной реализации](symbols-0984.md#sym-983330)

<a id="sym-984020"></a>

## UE::Insights::SFilterConfiguratorRow::SFilterConfiguratorRow

Source/Developer/TraceInsightsCore/Public/InsightsCore/Filter/Widgets/SFilterConfiguratorRow.h, строка 25 · function

```
UE::Insights::SFilterConfiguratorRow::SFilterConfiguratorRow()
```

AST · строки 25–25

```
25 Пустое тело функции.
```

<a id="sym-984021"></a>

## UE::Insights::SFilterConfiguratorRow::~SFilterConfiguratorRow

Source/Developer/TraceInsightsCore/Public/InsightsCore/Filter/Widgets/SFilterConfiguratorRow.h, строка 26 · prototype

```
UE::Insights::SFilterConfiguratorRow::~SFilterConfiguratorRow()
```

Явное объявление · строки 26–26

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-984022"></a>

## UE::Insights::SFilterConfiguratorRow::SLATE_BEGIN_ARGS

Source/Developer/TraceInsightsCore/Public/InsightsCore/Filter/Widgets/SFilterConfiguratorRow.h, строка 28 · function

```
UE::Insights::SFilterConfiguratorRow::SLATE_BEGIN_ARGS(SFilterConfiguratorRow)
```

AST · строки 28–28

```
28 Пустое тело функции.
```

<a id="sym-984023"></a>

## UE::Insights::SFilterConfiguratorRow::Construct

Source/Developer/TraceInsightsCore/Public/InsightsCore/Filter/Widgets/SFilterConfiguratorRow.h, строка 33 · prototype

```
UE_API void UE::Insights::SFilterConfiguratorRow::Construct(const FArguments & InArgs,const TSharedRef<STableViewBase> & InOwnerTableView)
```

Реализация для этой записи пока не установлена.

<a id="sym-984024"></a>

## UE::Insights::SFilterConfiguratorRow::GenerateWidgetForColumn

Source/Developer/TraceInsightsCore/Public/InsightsCore/Filter/Widgets/SFilterConfiguratorRow.h, строка 35 · prototype

```
UE_API TSharedRef<SWidget> UE::Insights::SFilterConfiguratorRow::GenerateWidgetForColumn(const FName & InColumnName)
```

[Разбор связанной реализации](symbols-0984.md#sym-983332)

<a id="sym-984025"></a>

## UE::Insights::SFilterConfiguratorRow::GetAvailableFilters

Source/Developer/TraceInsightsCore/Public/InsightsCore/Filter/Widgets/SFilterConfiguratorRow.h, строка 38 · prototype

```
UE_API const TArray<TSharedPtr<FFilter>> * UE::Insights::SFilterConfiguratorRow::GetAvailableFilters()
```

Реализация для этой записи пока не установлена.

<a id="sym-984026"></a>

## UE::Insights::SFilterConfiguratorRow::AvailableFilters_OnGenerateWidget

Source/Developer/TraceInsightsCore/Public/InsightsCore/Filter/Widgets/SFilterConfiguratorRow.h, строка 40 · prototype

```
UE_API TSharedRef<SWidget> UE::Insights::SFilterConfiguratorRow::AvailableFilters_OnGenerateWidget(TSharedPtr<FFilter> InFilter)
```

[Разбор связанной реализации](symbols-0984.md#sym-983333)

<a id="sym-984027"></a>

## UE::Insights::SFilterConfiguratorRow::AvailableFilters_OnSelectionChanged

Source/Developer/TraceInsightsCore/Public/InsightsCore/Filter/Widgets/SFilterConfiguratorRow.h, строка 42 · prototype

```
UE_API void UE::Insights::SFilterConfiguratorRow::AvailableFilters_OnSelectionChanged(TSharedPtr<FFilter> InFilter,ESelectInfo::Type SelectInfo)
```

[Разбор связанной реализации](symbols-0984.md#sym-983337)

<a id="sym-984028"></a>

## UE::Insights::SFilterConfiguratorRow::AvailableFilters_GetSelectionText

Source/Developer/TraceInsightsCore/Public/InsightsCore/Filter/Widgets/SFilterConfiguratorRow.h, строка 44 · prototype

```
UE_API FText UE::Insights::SFilterConfiguratorRow::AvailableFilters_GetSelectionText() const
```

[Разбор связанной реализации](symbols-0984.md#sym-983338)

<a id="sym-984029"></a>

## UE::Insights::SFilterConfiguratorRow::GetAvailableFilterOperators

Source/Developer/TraceInsightsCore/Public/InsightsCore/Filter/Widgets/SFilterConfiguratorRow.h, строка 46 · prototype

```
UE_API const TArray<TSharedPtr<IFilterOperator>> * UE::Insights::SFilterConfiguratorRow::GetAvailableFilterOperators()
```

[Разбор связанной реализации](symbols-0984.md#sym-983339)

<a id="sym-984030"></a>

## UE::Insights::SFilterConfiguratorRow::AvailableFilterOperators_OnGenerateWidget

Source/Developer/TraceInsightsCore/Public/InsightsCore/Filter/Widgets/SFilterConfiguratorRow.h, строка 48 · prototype

```
UE_API TSharedRef<SWidget> UE::Insights::SFilterConfiguratorRow::AvailableFilterOperators_OnGenerateWidget(TSharedPtr<IFilterOperator> InFilter)
```

[Разбор связанной реализации](symbols-0984.md#sym-983334)

<a id="sym-984031"></a>

## UE::Insights::SFilterConfiguratorRow::AvailableFilterOperators_OnSelectionChanged

Source/Developer/TraceInsightsCore/Public/InsightsCore/Filter/Widgets/SFilterConfiguratorRow.h, строка 50 · prototype

```
UE_API void UE::Insights::SFilterConfiguratorRow::AvailableFilterOperators_OnSelectionChanged(TSharedPtr<IFilterOperator> InFilter,ESelectInfo::Type SelectInfo)
```

[Разбор связанной реализации](symbols-0984.md#sym-983340)

<a id="sym-984032"></a>

## UE::Insights::SFilterConfiguratorRow::AvailableFilterOperators_GetSelectionText

Source/Developer/TraceInsightsCore/Public/InsightsCore/Filter/Widgets/SFilterConfiguratorRow.h, строка 52 · prototype

```
UE_API FText UE::Insights::SFilterConfiguratorRow::AvailableFilterOperators_GetSelectionText() const
```

[Разбор связанной реализации](symbols-0984.md#sym-983341)

<a id="sym-984033"></a>

## UE::Insights::SFilterConfiguratorRow::GetFilterGroupOperators

Source/Developer/TraceInsightsCore/Public/InsightsCore/Filter/Widgets/SFilterConfiguratorRow.h, строка 54 · prototype

```
UE_API const TArray<TSharedPtr<FFilterGroupOperator>> * UE::Insights::SFilterConfiguratorRow::GetFilterGroupOperators()
```

[Разбор связанной реализации](symbols-0984.md#sym-983342)

<a id="sym-984034"></a>

## UE::Insights::SFilterConfiguratorRow::FilterGroupOperators_OnGenerateWidget

Source/Developer/TraceInsightsCore/Public/InsightsCore/Filter/Widgets/SFilterConfiguratorRow.h, строка 56 · prototype

```
UE_API TSharedRef<SWidget> UE::Insights::SFilterConfiguratorRow::FilterGroupOperators_OnGenerateWidget(TSharedPtr<FFilterGroupOperator> InFilter)
```

[Разбор связанной реализации](symbols-0984.md#sym-983335)

<a id="sym-984035"></a>

## UE::Insights::SFilterConfiguratorRow::FilterGroupOperators_OnSelectionChanged

Source/Developer/TraceInsightsCore/Public/InsightsCore/Filter/Widgets/SFilterConfiguratorRow.h, строка 58 · prototype

```
UE_API void UE::Insights::SFilterConfiguratorRow::FilterGroupOperators_OnSelectionChanged(TSharedPtr<FFilterGroupOperator> InFilter,ESelectInfo::Type SelectInfo)
```

[Разбор связанной реализации](symbols-0984.md#sym-983343)

<a id="sym-984036"></a>

## UE::Insights::SFilterConfiguratorRow::FilterGroupOperators_GetSelectionText

Source/Developer/TraceInsightsCore/Public/InsightsCore/Filter/Widgets/SFilterConfiguratorRow.h, строка 60 · prototype

```
UE_API FText UE::Insights::SFilterConfiguratorRow::FilterGroupOperators_GetSelectionText() const
```

[Разбор связанной реализации](symbols-0984.md#sym-983344)

<a id="sym-984037"></a>

## UE::Insights::SFilterConfiguratorRow::AddFilter_OnClicked

Source/Developer/TraceInsightsCore/Public/InsightsCore/Filter/Widgets/SFilterConfiguratorRow.h, строка 62 · prototype

```
UE_API FReply UE::Insights::SFilterConfiguratorRow::AddFilter_OnClicked()
```

[Разбор связанной реализации](symbols-0984.md#sym-983345)

<a id="sym-984038"></a>

## UE::Insights::SFilterConfiguratorRow::DeleteFilter_OnClicked

Source/Developer/TraceInsightsCore/Public/InsightsCore/Filter/Widgets/SFilterConfiguratorRow.h, строка 63 · prototype

```
UE_API FReply UE::Insights::SFilterConfiguratorRow::DeleteFilter_OnClicked()
```

[Разбор связанной реализации](symbols-0984.md#sym-983346)

<a id="sym-984039"></a>

## UE::Insights::SFilterConfiguratorRow::AddGroup_OnClicked

Source/Developer/TraceInsightsCore/Public/InsightsCore/Filter/Widgets/SFilterConfiguratorRow.h, строка 65 · prototype

```
UE_API FReply UE::Insights::SFilterConfiguratorRow::AddGroup_OnClicked()
```

[Разбор связанной реализации](symbols-0984.md#sym-983347)

<a id="sym-984040"></a>

## UE::Insights::SFilterConfiguratorRow::DeleteGroup_OnClicked

Source/Developer/TraceInsightsCore/Public/InsightsCore/Filter/Widgets/SFilterConfiguratorRow.h, строка 66 · prototype

```
UE_API FReply UE::Insights::SFilterConfiguratorRow::DeleteGroup_OnClicked()
```

[Разбор связанной реализации](symbols-0984.md#sym-983348)

<a id="sym-984041"></a>

## UE::Insights::SFilterConfiguratorRow::GetTextBoxValue

Source/Developer/TraceInsightsCore/Public/InsightsCore/Filter/Widgets/SFilterConfiguratorRow.h, строка 68 · prototype

```
UE_API FText UE::Insights::SFilterConfiguratorRow::GetTextBoxValue() const
```

[Разбор связанной реализации](symbols-0984.md#sym-983349)

<a id="sym-984042"></a>

## UE::Insights::SFilterConfiguratorRow::OnTextBoxValueCommitted

Source/Developer/TraceInsightsCore/Public/InsightsCore/Filter/Widgets/SFilterConfiguratorRow.h, строка 69 · prototype

```
UE_API void UE::Insights::SFilterConfiguratorRow::OnTextBoxValueCommitted(const FText & InNewText,ETextCommit::Type InTextCommit)
```

[Разбор связанной реализации](symbols-0984.md#sym-983350)

<a id="sym-984043"></a>

## UE::Insights::SFilterConfiguratorRow::GetTextBoxTooltipText

Source/Developer/TraceInsightsCore/Public/InsightsCore/Filter/Widgets/SFilterConfiguratorRow.h, строка 71 · prototype

```
UE_API FText UE::Insights::SFilterConfiguratorRow::GetTextBoxTooltipText() const
```

[Разбор связанной реализации](symbols-0984.md#sym-983351)

<a id="sym-984044"></a>

## UE::Insights::SFilterConfiguratorRow::GetTextBoxHintText

Source/Developer/TraceInsightsCore/Public/InsightsCore/Filter/Widgets/SFilterConfiguratorRow.h, строка 72 · prototype

```
UE_API FText UE::Insights::SFilterConfiguratorRow::GetTextBoxHintText() const
```

[Разбор связанной реализации](symbols-0984.md#sym-983352)

<a id="sym-984045"></a>

## UE::Insights::SFilterConfiguratorRow::TextBox_OnVerifyTextChanged

Source/Developer/TraceInsightsCore/Public/InsightsCore/Filter/Widgets/SFilterConfiguratorRow.h, строка 73 · prototype

```
UE_API bool UE::Insights::SFilterConfiguratorRow::TextBox_OnVerifyTextChanged(const FText & InText,FText & OutErrorMessage)
```

[Разбор связанной реализации](symbols-0984.md#sym-983353)

<a id="sym-984046"></a>

## UE::Insights::SFilterConfiguratorRow::SuggestionTextBox_GetSuggestions

Source/Developer/TraceInsightsCore/Public/InsightsCore/Filter/Widgets/SFilterConfiguratorRow.h, строка 75 · prototype

```
UE_API void UE::Insights::SFilterConfiguratorRow::SuggestionTextBox_GetSuggestions(const FString & Text,TArray<FString> & Suggestions)
```

[Разбор связанной реализации](symbols-0984.md#sym-983354)

<a id="sym-984047"></a>

## UE::Insights::SFilterConfiguratorRow::SuggestionTextBox_GetHistory

Source/Developer/TraceInsightsCore/Public/InsightsCore/Filter/Widgets/SFilterConfiguratorRow.h, строка 76 · prototype

```
UE_API void UE::Insights::SFilterConfiguratorRow::SuggestionTextBox_GetHistory(TArray<FString> & Suggestions)
```

[Разбор связанной реализации](symbols-0984.md#sym-983355)

<a id="sym-984048"></a>

## UE::Insights::SFilterConfiguratorRow::SuggestionTextBox_OnValueChanged

Source/Developer/TraceInsightsCore/Public/InsightsCore/Filter/Widgets/SFilterConfiguratorRow.h, строка 78 · prototype

```
UE_API void UE::Insights::SFilterConfiguratorRow::SuggestionTextBox_OnValueChanged(const FText & InNewText)
```

[Разбор связанной реализации](symbols-0984.md#sym-983356)

<a id="sym-984049"></a>

## UE::Insights::SFilterConfiguratorRow::SuggestionTextBox_GetValue

Source/Developer/TraceInsightsCore/Public/InsightsCore/Filter/Widgets/SFilterConfiguratorRow.h, строка 79 · prototype

```
UE_API FText UE::Insights::SFilterConfiguratorRow::SuggestionTextBox_GetValue() const
```

[Разбор связанной реализации](symbols-0984.md#sym-983357)

<a id="sym-984050"></a>

## UE::Insights::SFilterConfiguratorRow::SuggestionTextBox_OnValueCommitted

Source/Developer/TraceInsightsCore/Public/InsightsCore/Filter/Widgets/SFilterConfiguratorRow.h, строка 80 · prototype

```
UE_API void UE::Insights::SFilterConfiguratorRow::SuggestionTextBox_OnValueCommitted(const FText & InNewText,ETextCommit::Type InTextCommit)
```

[Разбор связанной реализации](symbols-0984.md#sym-983358)

<a id="sym-984051"></a>

## ITraceInsightsCoreModule::~ITraceInsightsCoreModule

Source/Developer/TraceInsightsCore/Public/InsightsCore/ITraceInsightsCoreModule.h, строка 13 · prototype

```
ITraceInsightsCoreModule::~ITraceInsightsCoreModule()
```

Явное объявление · строки 13–13

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-984052"></a>

## UE::Insights::FBaseTreeNode::UE_NONCOPYABLE

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/ViewModels/BaseTreeNode.h, строка 70 · prototype

```
UE::Insights::FBaseTreeNode::UE_NONCOPYABLE(FBaseTreeNode)
```

[Одноимённые определения макроса](macros.md#macro-1969)

<a id="sym-984053"></a>

## UE::Insights::FBaseTreeNode::FBaseTreeNode

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/ViewModels/BaseTreeNode.h, строка 73 · function

```
UE::Insights::FBaseTreeNode::FBaseTreeNode(bool bInIsGroup)
```

AST · строки 73–76

```
74 Инициализирует — : GroupData(bInIsGroup ? new FGroupNodeData() : &DefaultGroupData)
75 Пустое тело функции.
```

<a id="sym-984054"></a>

## UE::Insights::FBaseTreeNode::FBaseTreeNode

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/ViewModels/BaseTreeNode.h, строка 80 · function

```
UE::Insights::FBaseTreeNode::FBaseTreeNode(const FName InName,bool bInIsGroup)
```

AST · строки 80–84

```
81 Инициализирует — : Name(InName) , GroupData(bInIsGroup ? new FGroupNodeData() : &DefaultGroupData)
83 Пустое тело функции.
```

<a id="sym-984055"></a>

## UE::Insights::FBaseTreeNode::~FBaseTreeNode

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/ViewModels/BaseTreeNode.h, строка 86 · function

```
UE::Insights::FBaseTreeNode::~FBaseTreeNode()
```

Передаёт управление RemoveGroupData без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 86–89

```
88 Вызывает RemoveGroupData()
```

<a id="sym-984056"></a>

## UE::Insights::FBaseTreeNode::GetName

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/ViewModels/BaseTreeNode.h, строка 95 · function

```
const FName & UE::Insights::FBaseTreeNode::GetName() const
```

Границы Ctags · строки 95–98

```
97 Возвращает Name
```

<a id="sym-984057"></a>

## UE::Insights::FBaseTreeNode::GetDisplayName

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/ViewModels/BaseTreeNode.h, строка 103 · prototype

```
UE_API const FText UE::Insights::FBaseTreeNode::GetDisplayName() const
```

[Разбор связанной реализации](symbols-0984.md#sym-983360)

Комментарий исходника

```
@returns a name of this node to display in tree view.
```

<a id="sym-984058"></a>

## UE::Insights::FBaseTreeNode::GetExtraDisplayName

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/ViewModels/BaseTreeNode.h, строка 108 · prototype

```
UE_API const FText UE::Insights::FBaseTreeNode::GetExtraDisplayName() const
```

[Разбор связанной реализации](symbols-0984.md#sym-983361)

Комментарий исходника

```
@returns a name suffix for this node to display in tree view. Ex.: group nodes may include additional info, like the number of visible / total children.
```

<a id="sym-984059"></a>

## UE::Insights::FBaseTreeNode::HasExtraDisplayName

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/ViewModels/BaseTreeNode.h, строка 113 · prototype

```
UE_API bool UE::Insights::FBaseTreeNode::HasExtraDisplayName() const
```

[Разбор связанной реализации](symbols-0984.md#sym-983362)

Комментарий исходника

```
@returns true if the node has an extra display name (a name suffix to display in tree view).
```

<a id="sym-984060"></a>

## UE::Insights::FBaseTreeNode::GetTooltipText

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/ViewModels/BaseTreeNode.h, строка 118 · function

```
const FText UE::Insights::FBaseTreeNode::GetTooltipText() const
```

Возвращает результат FText::GetEmpty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 118–121

```
120 Возвращает FText::GetEmpty()
```

<a id="sym-984061"></a>

## UE::Insights::FBaseTreeNode::GetDefaultIcon

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/ViewModels/BaseTreeNode.h, строка 126 · prototype

```
UE_API const FSlateBrush * UE::Insights::FBaseTreeNode::GetDefaultIcon(bool bIsGroupNode)
```

[Разбор связанной реализации](symbols-0984.md#sym-983363)

Комментарий исходника

```
@returns the default icon for a group/leaf node.
```

<a id="sym-984062"></a>

## UE::Insights::FBaseTreeNode::GetIcon

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/ViewModels/BaseTreeNode.h, строка 131 · function

```
const FSlateBrush * UE::Insights::FBaseTreeNode::GetIcon() const
```

AST · строки 131–134

```
133 Возвращает GetDefaultIcon(IsGroup())
```

<a id="sym-984063"></a>

## UE::Insights::FBaseTreeNode::GetDefaultIconColor

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/ViewModels/BaseTreeNode.h, строка 139 · prototype

```
UE_API FLinearColor UE::Insights::FBaseTreeNode::GetDefaultIconColor(bool bIsGroupNode)
```

[Разбор связанной реализации](symbols-0984.md#sym-983364)

Комментарий исходника

```
@returns the default color tint for a group or leaf node.
```

<a id="sym-984064"></a>

## UE::Insights::FBaseTreeNode::GetIconColor

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/ViewModels/BaseTreeNode.h, строка 144 · function

```
FLinearColor UE::Insights::FBaseTreeNode::GetIconColor() const
```

AST · строки 144–147

```
146 Возвращает GetDefaultIconColor(IsGroup())
```

<a id="sym-984065"></a>

## UE::Insights::FBaseTreeNode::GetDefaultColor

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/ViewModels/BaseTreeNode.h, строка 152 · prototype

```
UE_API FLinearColor UE::Insights::FBaseTreeNode::GetDefaultColor(bool bIsGroupNode)
```

[Разбор связанной реализации](symbols-0984.md#sym-983365)

Комментарий исходника

```
@returns the default color tint for a group or leaf node.
```

<a id="sym-984066"></a>

## UE::Insights::FBaseTreeNode::GetColor

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/ViewModels/BaseTreeNode.h, строка 157 · function

```
FLinearColor UE::Insights::FBaseTreeNode::GetColor() const
```

AST · строки 157–160

```
159 Возвращает GetDefaultColor(IsGroup())
```

<a id="sym-984067"></a>

## UE::Insights::FBaseTreeNode::GetParentWeak

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/ViewModels/BaseTreeNode.h, строка 168 · function

```
FBaseTreeNodeWeak UE::Insights::FBaseTreeNode::GetParentWeak() const
```

AST · строки 168–171

```
170 Возвращает Parent
```

<a id="sym-984068"></a>

## UE::Insights::FBaseTreeNode::GetParent

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/ViewModels/BaseTreeNode.h, строка 176 · function

```
FBaseTreeNodePtr UE::Insights::FBaseTreeNode::GetParent() const
```

Возвращает результат Parent.Pin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 176–179

```
178 Возвращает Parent.Pin()
```

<a id="sym-984069"></a>

## UE::Insights::FBaseTreeNode::IsGroup

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/ViewModels/BaseTreeNode.h, строка 187 · function

```
bool UE::Insights::FBaseTreeNode::IsGroup() const
```

AST · строки 187–190

```
189 Возвращает GroupData != &DefaultGroupData
```

<a id="sym-984070"></a>

## UE::Insights::FBaseTreeNode::InitGroupData

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/ViewModels/BaseTreeNode.h, строка 195 · function

```
void UE::Insights::FBaseTreeNode::InitGroupData()
```

AST · строки 195–201

```
197 Если (GroupData == &DefaultGroupData)
199   Записывает в GroupData значение new FGroupNodeData()
```

<a id="sym-984071"></a>

## UE::Insights::FBaseTreeNode::RemoveGroupData

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/ViewModels/BaseTreeNode.h, строка 203 · function

```
void UE::Insights::FBaseTreeNode::RemoveGroupData()
```

AST · строки 203–215

```
205 Если (GroupData != &DefaultGroupData)
207   Если (GroupData->FilteredChildrenPtr != &GroupData->Children)
209     Операция — delete GroupData->FilteredChildrenPtr
212   Операция — delete GroupData
213   Записывает в GroupData значение &DefaultGroupData
```

<a id="sym-984072"></a>

## UE::Insights::FBaseTreeNode::GetChildrenCount

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/ViewModels/BaseTreeNode.h, строка 223 · function

```
int32 UE::Insights::FBaseTreeNode::GetChildrenCount() const
```

Возвращает результат GroupData->Children.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 223–226

```
225 Возвращает GroupData->Children.Num()
```

<a id="sym-984073"></a>

## UE::Insights::FBaseTreeNode::EnumerateChildren

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/ViewModels/BaseTreeNode.h, строка 231 · function

```
void UE::Insights::FBaseTreeNode::EnumerateChildren(TFunction<bool (const FBaseTreeNodePtr &)> Callback) const
```

AST · строки 231–240

```
233 Перебор — for (const FBaseTreeNodePtr& ChildNode : GroupData->Children)
235   Если (!Callback(ChildNode))
237     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-984074"></a>

## UE::Insights::FBaseTreeNode::GetChildren

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/ViewModels/BaseTreeNode.h, строка 245 · function

```
const TArray<FBaseTreeNodePtr> & UE::Insights::FBaseTreeNode::GetChildren() const
```

Границы Ctags · строки 245–248

```
247 Возвращает GroupData->Children
```

<a id="sym-984075"></a>

## UE::Insights::FBaseTreeNode::SortChildren

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/ViewModels/BaseTreeNode.h, строка 250 · prototype

```
UE_API void UE::Insights::FBaseTreeNode::SortChildren(const ITableCellValueSorter & Sorter,ESortMode SortMode)
```

[Разбор связанной реализации](symbols-0984.md#sym-983366)

<a id="sym-984076"></a>

## UE::Insights::FBaseTreeNode::SortChildren

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/ViewModels/BaseTreeNode.h, строка 253 · function

```
void UE::Insights::FBaseTreeNode::SortChildren(PredicateType Predicate)
```

Передаёт управление GroupData->Children.Sort с аргументами Predicate. Сам вызов записан как отдельная инструкция.

AST · строки 253–256

```
255 Вызывает GroupData->Children.Sort(Predicate)
```

<a id="sym-984077"></a>

## UE::Insights::FBaseTreeNode::AddChild

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/ViewModels/BaseTreeNode.h, строка 259 · function

```
void UE::Insights::FBaseTreeNode::AddChild(const FBaseTreeNodePtr & ChildPtr)
```

Передаёт управление GroupData->Children.Add с аргументами ChildPtr. Сам вызов записан как отдельная инструкция.

AST · строки 259–262

```
261 Вызывает GroupData->Children.Add(ChildPtr)
```

<a id="sym-984078"></a>

## UE::Insights::FBaseTreeNode::AddChildAndSetParent

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/ViewModels/BaseTreeNode.h, строка 265 · function

```
void UE::Insights::FBaseTreeNode::AddChildAndSetParent(const FBaseTreeNodePtr & ChildPtr)
```

AST · строки 265–269

```
267 Записывает в ChildPtr->Parent значение AsWeak()
268 Вызывает GroupData->Children.Add(ChildPtr)
```

<a id="sym-984079"></a>

## UE::Insights::FBaseTreeNode::RemoveFromParent

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/ViewModels/BaseTreeNode.h, строка 272 · function

```
void UE::Insights::FBaseTreeNode::RemoveFromParent()
```

AST · строки 272–280

```
274 Объявляет — FBaseTreeNodePtr ParentNodePtr = Parent.Pin();
275 Если (ParentNodePtr.IsValid())
277   Вызывает ParentNodePtr->GroupData->Children.RemoveSingle(AsShared())
279 Вызывает Parent.Reset()
```

<a id="sym-984080"></a>

## UE::Insights::FBaseTreeNode::RemoveFromParentSwap

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/ViewModels/BaseTreeNode.h, строка 283 · function

```
void UE::Insights::FBaseTreeNode::RemoveFromParentSwap()
```

AST · строки 283–291

```
285 Объявляет — FBaseTreeNodePtr ParentNodePtr = Parent.Pin();
286 Если (ParentNodePtr.IsValid())
288   Вызывает ParentNodePtr->GroupData->Children.RemoveSwap(AsShared())
290 Вызывает Parent.Reset()
```

<a id="sym-984081"></a>

## UE::Insights::FBaseTreeNode::RemoveChild

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/ViewModels/BaseTreeNode.h, строка 294 · function

```
int32 UE::Insights::FBaseTreeNode::RemoveChild(const FBaseTreeNodePtr & ChildPtr)
```

AST · строки 294–302

```
296 Если (GroupData->Children.RemoveSingle(ChildPtr))
298   Вызывает ChildPtr->Parent.Reset()
299   Возвращает 1
301 Возвращает 0
```

<a id="sym-984082"></a>

## UE::Insights::FBaseTreeNode::RemoveChildSwap

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/ViewModels/BaseTreeNode.h, строка 305 · function

```
int32 UE::Insights::FBaseTreeNode::RemoveChildSwap(const FBaseTreeNodePtr & ChildPtr)
```

AST · строки 305–313

```
307 Если (GroupData->Children.RemoveSwap(ChildPtr))
309   Вызывает ChildPtr->Parent.Reset()
310   Возвращает 1
312 Возвращает 0
```

<a id="sym-984083"></a>

## UE::Insights::FBaseTreeNode::SetParent

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/ViewModels/BaseTreeNode.h, строка 315 · function

```
void UE::Insights::FBaseTreeNode::SetParent(const FBaseTreeNodeWeak & InParentWeak)
```

Выполняет присваивание Parent из InParentWeak. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 315–318

```
317 Записывает в Parent значение InParentWeak
```

<a id="sym-984084"></a>

## UE::Insights::FBaseTreeNode::SetParentForChildren

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/ViewModels/BaseTreeNode.h, строка 320 · function

```
void UE::Insights::FBaseTreeNode::SetParentForChildren()
```

AST · строки 320–327

```
322 Объявляет — FBaseTreeNodeWeak ThisNode = AsWeak();
323 Перебор — for (FBaseTreeNodePtr& NodePtr : GroupData->Children)
325   Записывает в NodePtr->Parent значение ThisNode
```

<a id="sym-984085"></a>

## UE::Insights::FBaseTreeNode::SetParentForChildrenRec

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/ViewModels/BaseTreeNode.h, строка 329 · function

```
void UE::Insights::FBaseTreeNode::SetParentForChildrenRec()
```

AST · строки 329–337

```
331 Объявляет — FBaseTreeNodeWeak ThisNode = AsWeak();
332 Перебор — for (FBaseTreeNodePtr& NodePtr : GroupData->Children)
334   Записывает в NodePtr->Parent значение ThisNode
335   Вызывает NodePtr->SetParentForChildrenRec()
```

<a id="sym-984086"></a>

## UE::Insights::FBaseTreeNode::ResetParentForChildren

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/ViewModels/BaseTreeNode.h, строка 339 · function

```
void UE::Insights::FBaseTreeNode::ResetParentForChildren()
```

AST · строки 339–345

```
341 Перебор — for (FBaseTreeNodePtr& NodePtr : GroupData->Children)
343   Вызывает NodePtr->Parent.Reset()
```

<a id="sym-984087"></a>

## UE::Insights::FBaseTreeNode::ResetParentForChildrenRec

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/ViewModels/BaseTreeNode.h, строка 347 · function

```
void UE::Insights::FBaseTreeNode::ResetParentForChildrenRec()
```

AST · строки 347–354

```
349 Перебор — for (FBaseTreeNodePtr& NodePtr : GroupData->Children)
351   Вызывает NodePtr->ResetParentForChildrenRec()
352   Вызывает NodePtr->Parent.Reset()
```

<a id="sym-984088"></a>

## UE::Insights::FBaseTreeNode::ClearChildren

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/ViewModels/BaseTreeNode.h, строка 357 · function

```
void UE::Insights::FBaseTreeNode::ClearChildren(int32 NewSize=0)
```

AST · строки 357–361

```
359 Вызывает ResetParentForChildren()
360 Вызывает GroupData->Children.Reset(NewSize)
```

<a id="sym-984089"></a>

## UE::Insights::FBaseTreeNode::SwapChildren

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/ViewModels/BaseTreeNode.h, строка 363 · function

```
void UE::Insights::FBaseTreeNode::SwapChildren(TArray<FBaseTreeNodePtr> & NewChildren)
```

AST · строки 363–368

```
365 Вызывает ResetParentForChildren()
366 Вызывает Swap(NewChildren, GroupData->Children)
367 Вызывает SetParentForChildren()
```

<a id="sym-984090"></a>

## UE::Insights::FBaseTreeNode::SwapChildrenFast

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/ViewModels/BaseTreeNode.h, строка 370 · function

```
void UE::Insights::FBaseTreeNode::SwapChildrenFast(TArray<FBaseTreeNodePtr> & NewChildren)
```

Передаёт управление Swap с аргументами NewChildren, GroupData->Children. Сам вызов записан как отдельная инструкция.

AST · строки 370–373

```
372 Вызывает Swap(NewChildren, GroupData->Children)
```

<a id="sym-984091"></a>

## UE::Insights::FBaseTreeNode::IsFiltered

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/ViewModels/BaseTreeNode.h, строка 378 · function

```
bool UE::Insights::FBaseTreeNode::IsFiltered() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 378–381

```
380 Возвращает false
```

<a id="sym-984092"></a>

## UE::Insights::FBaseTreeNode::GetFilteredChildrenCount

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/ViewModels/BaseTreeNode.h, строка 386 · function

```
int32 UE::Insights::FBaseTreeNode::GetFilteredChildrenCount() const
```

Возвращает результат GroupData->FilteredChildrenPtr->Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 386–389

```
388 Возвращает GroupData->FilteredChildrenPtr->Num()
```

<a id="sym-984093"></a>

## UE::Insights::FBaseTreeNode::GetFilteredChildNode

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/ViewModels/BaseTreeNode.h, строка 394 · function

```
const FBaseTreeNodePtr & UE::Insights::FBaseTreeNode::GetFilteredChildNode(int32 Index) const
```

Границы Ctags · строки 394–397

```
396 Возвращает (*GroupData->FilteredChildrenPtr)[Index]
```

<a id="sym-984094"></a>

## UE::Insights::FBaseTreeNode::GetFilteredChildNode

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/ViewModels/BaseTreeNode.h, строка 402 · function

```
FBaseTreeNodePtr & UE::Insights::FBaseTreeNode::GetFilteredChildNode(int32 Index)
```

Границы Ctags · строки 402–405

```
404 Возвращает (*GroupData->FilteredChildrenPtr)[Index]
```

<a id="sym-984095"></a>

## UE::Insights::FBaseTreeNode::EnumerateFilteredChildren

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/ViewModels/BaseTreeNode.h, строка 410 · function

```
void UE::Insights::FBaseTreeNode::EnumerateFilteredChildren(TFunction<bool (const FBaseTreeNodePtr &)> Callback) const
```

AST · строки 410–419

```
412 Перебор — for (const FBaseTreeNodePtr& ChildNode : *GroupData->FilteredChildrenPtr)
414   Если (!Callback(ChildNode))
416     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-984096"></a>

## UE::Insights::FBaseTreeNode::GetFilteredChildren

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/ViewModels/BaseTreeNode.h, строка 424 · function

```
const TArray<FBaseTreeNodePtr> & UE::Insights::FBaseTreeNode::GetFilteredChildren() const
```

Границы Ctags · строки 424–427

```
426 Возвращает *GroupData->FilteredChildrenPtr
```

<a id="sym-984097"></a>

## UE::Insights::FBaseTreeNode::SortFilteredChildren

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/ViewModels/BaseTreeNode.h, строка 429 · prototype

```
UE_API void UE::Insights::FBaseTreeNode::SortFilteredChildren(const ITableCellValueSorter & Sorter,ESortMode SortMode)
```

[Разбор связанной реализации](symbols-0984.md#sym-983367)

<a id="sym-984098"></a>

## UE::Insights::FBaseTreeNode::SortFilteredChildren

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/ViewModels/BaseTreeNode.h, строка 432 · function

```
void UE::Insights::FBaseTreeNode::SortFilteredChildren(PredicateType Predicate)
```

Передаёт управление GroupData->FilteredChildrenPtr->Sort с аргументами Predicate. Сам вызов записан как отдельная инструкция.

AST · строки 432–435

```
434 Вызывает GroupData->FilteredChildrenPtr->Sort(Predicate)
```

<a id="sym-984099"></a>

## UE::Insights::FBaseTreeNode::ClearFilteredChildren

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/ViewModels/BaseTreeNode.h, строка 438 · function

```
void UE::Insights::FBaseTreeNode::ClearFilteredChildren(int32 NewSize=0)
```

AST · строки 438–445

```
440 Если (GroupData->FilteredChildrenPtr == &GroupData->Children)
442   Записывает в GroupData->FilteredChildrenPtr значение new TArray<FBaseTreeNodePtr>()
444 Вызывает GroupData->FilteredChildrenPtr->Reset(NewSize)
```

<a id="sym-984100"></a>

## UE::Insights::FBaseTreeNode::AddFilteredChild

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/ViewModels/BaseTreeNode.h, строка 448 · function

```
void UE::Insights::FBaseTreeNode::AddFilteredChild(const FBaseTreeNodePtr & ChildPtr)
```

AST · строки 448–455

```
450 Если (GroupData->FilteredChildrenPtr == &GroupData->Children)
452   Записывает в GroupData->FilteredChildrenPtr значение new TArray<FBaseTreeNodePtr>()
454 Вызывает GroupData->FilteredChildrenPtr->Add(ChildPtr)
```

<a id="sym-984101"></a>

## UE::Insights::FBaseTreeNode::ResetFilteredChildren

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/ViewModels/BaseTreeNode.h, строка 461 · function

```
void UE::Insights::FBaseTreeNode::ResetFilteredChildren()
```

AST · строки 461–468

```
463 Если (GroupData->FilteredChildrenPtr != &GroupData->Children)
465   Операция — delete GroupData->FilteredChildrenPtr
466   Записывает в GroupData->FilteredChildrenPtr значение &GroupData->Children
```

<a id="sym-984102"></a>

## UE::Insights::FBaseTreeNode::ResetFilteredChildrenRec

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/ViewModels/BaseTreeNode.h, строка 474 · function

```
void UE::Insights::FBaseTreeNode::ResetFilteredChildrenRec()
```

AST · строки 474–481

```
476 Вызывает this->ResetFilteredChildren()
477 Перебор — for (FBaseTreeNodePtr Node : GroupData->Children)
479   Вызывает Node->ResetFilteredChildrenRec()
```

<a id="sym-984103"></a>

## UE::Insights::FBaseTreeNode::IsExpanded

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/ViewModels/BaseTreeNode.h, строка 485 · function

```
bool UE::Insights::FBaseTreeNode::IsExpanded() const
```

AST · строки 485–488

```
487 Возвращает ((uint32)GroupData->Flags & (uint32)EGroupNodeFlags::IsExpanded) != 0
```

<a id="sym-984104"></a>

## UE::Insights::FBaseTreeNode::SetExpansion

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/ViewModels/BaseTreeNode.h, строка 490 · function

```
void UE::Insights::FBaseTreeNode::SetExpansion(bool bOnOff)
```

AST · строки 490–503

```
492 Если (IsGroup())
494   Если (bOnOff)
496     Записывает в GroupData->Flags значение (EGroupNodeFlags)((uint32)GroupData->Flags | (uint32)EGroupNodeFlags::IsExpanded)
498   Иначе
500     Записывает в GroupData->Flags значение (EGroupNodeFlags)((uint32)GroupData->Flags & ~(uint32)EGroupNodeFlags::IsExpanded)
```

<a id="sym-984105"></a>

## UE::Insights::FBaseTreeNode::GetDefaultSortOrder

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/ViewModels/BaseTreeNode.h, строка 507 · function

```
uint32 UE::Insights::FBaseTreeNode::GetDefaultSortOrder() const
```

AST · строки 507–510

```
509 Возвращает DefaultSortOrder
```

<a id="sym-984106"></a>

## UE::Insights::FBaseTreeNode::SetDefaultSortOrder

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/ViewModels/BaseTreeNode.h, строка 513 · function

```
void UE::Insights::FBaseTreeNode::SetDefaultSortOrder(uint32 Order)
```

Выполняет присваивание DefaultSortOrder из Order. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 513–516

```
515 Записывает в DefaultSortOrder значение Order
```

<a id="sym-984107"></a>

## UE::Insights::FBaseTreeNode::GetChildrenMutable

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/ViewModels/BaseTreeNode.h, строка 522 · function

```
TArray<FBaseTreeNodePtr> & UE::Insights::FBaseTreeNode::GetChildrenMutable()
```

Границы Ctags · строки 522–525

```
524 Возвращает GroupData->Children
```

<a id="sym-984108"></a>

## UE::Insights::FTable::FTable

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/ViewModels/Table.h, строка 30 · prototype

```
UE_API UE::Insights::FTable::FTable()
```

[Разбор связанной реализации](symbols-0984.md#sym-983368)

<a id="sym-984109"></a>

## UE::Insights::FTable::~FTable

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/ViewModels/Table.h, строка 31 · prototype

```
UE_API UE::Insights::FTable::~FTable()
```

[Разбор связанной реализации](symbols-0984.md#sym-983369)

<a id="sym-984110"></a>

## UE::Insights::FTable::GetDisplayName

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/ViewModels/Table.h, строка 33 · function

```
const FText & UE::Insights::FTable::GetDisplayName() const
```

Границы Ctags · строки 33–33

```
33 Возвращает DisplayName
```

<a id="sym-984111"></a>

## UE::Insights::FTable::SetDisplayName

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/ViewModels/Table.h, строка 34 · function

```
void UE::Insights::FTable::SetDisplayName(const FText & InDisplayName)
```

Выполняет присваивание DisplayName из InDisplayName. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 34–34

```
34 Записывает в DisplayName значение InDisplayName
```

<a id="sym-984112"></a>

## UE::Insights::FTable::GetDescription

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/ViewModels/Table.h, строка 36 · function

```
const FText & UE::Insights::FTable::GetDescription() const
```

Границы Ctags · строки 36–36

```
36 Возвращает Description
```

<a id="sym-984113"></a>

## UE::Insights::FTable::SetDescription

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/ViewModels/Table.h, строка 37 · function

```
void UE::Insights::FTable::SetDescription(const FText & InDescription)
```

Выполняет присваивание Description из InDescription. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 37–37

```
37 Записывает в Description значение InDescription
```

<a id="sym-984114"></a>

## UE::Insights::FTable::Reset

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/ViewModels/Table.h, строка 39 · prototype

```
UE_API void UE::Insights::FTable::Reset()
```

[Разбор связанной реализации](symbols-0984.md#sym-983370)

<a id="sym-984115"></a>

## UE::Insights::FTable::GetColumnCount

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/ViewModels/Table.h, строка 41 · function

```
int32 UE::Insights::FTable::GetColumnCount() const
```

Возвращает результат Columns.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 41–41

```
41 Возвращает Columns.Num()
```

<a id="sym-984116"></a>

## UE::Insights::FTable::IsValid

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/ViewModels/Table.h, строка 42 · function

```
bool UE::Insights::FTable::IsValid() const
```

AST · строки 42–42

```
42 Возвращает Columns.Num() > 0
```

<a id="sym-984117"></a>

## UE::Insights::FTable::GetColumns

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/ViewModels/Table.h, строка 44 · function

```
const TArray<TSharedRef<FTableColumn>> & UE::Insights::FTable::GetColumns() const
```

Границы Ctags · строки 44–44

```
44 Возвращает Columns
```

<a id="sym-984118"></a>

## UE::Insights::FTable::SetColumns

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/ViewModels/Table.h, строка 45 · prototype

```
UE_API void UE::Insights::FTable::SetColumns(const TArray<TSharedRef<FTableColumn>> & InColumns)
```

[Разбор связанной реализации](symbols-0984.md#sym-983373)

<a id="sym-984119"></a>

## UE::Insights::FTable::GetVisibleColumns

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/ViewModels/Table.h, строка 47 · prototype

```
UE_API void UE::Insights::FTable::GetVisibleColumns(TArray<TSharedRef<FTableColumn>> & InArray) const
```

[Разбор связанной реализации](symbols-0984.md#sym-983377)

<a id="sym-984120"></a>

## UE::Insights::FTable::FindColumnChecked

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/ViewModels/Table.h, строка 49 · function

```
TSharedRef<FTableColumn> UE::Insights::FTable::FindColumnChecked(const FName & ColumnId) const
```

Возвращает результат ColumnIdToPtrMapping.FindChecked с аргументами ColumnId. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 49–52

```
51 Возвращает ColumnIdToPtrMapping.FindChecked(ColumnId)
```

<a id="sym-984121"></a>

## UE::Insights::FTable::FindColumn

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/ViewModels/Table.h, строка 54 · function

```
TSharedPtr<FTableColumn> UE::Insights::FTable::FindColumn(const FName & ColumnId) const
```

AST · строки 54–62

```
56 Объявляет — const TSharedRef<FTableColumn>* const ColumnRefPtr = ColumnIdToPtrMapping.Find(ColumnId);
57 Если (ColumnRefPtr != nullptr)
59   Возвращает *ColumnRefPtr
61 Возвращает nullptr
```

<a id="sym-984122"></a>

## UE::Insights::FTable::GetColumnPositionIndex

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/ViewModels/Table.h, строка 64 · prototype

```
UE_API int32 UE::Insights::FTable::GetColumnPositionIndex(const FName & ColumnId) const
```

[Разбор связанной реализации](symbols-0984.md#sym-983371)

<a id="sym-984123"></a>

## UE::Insights::FTable::GetVisibleColumnsData

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/ViewModels/Table.h, строка 66 · prototype

```
UE_API void UE::Insights::FTable::GetVisibleColumnsData(const TArray<TSharedPtr<FBaseTreeNode>> & InNodes,const FName & LogListingName,TCHAR Separator,bool bIncludeHeaders,FString & OutData) const
```

Реализация для этой записи пока не установлена.

<a id="sym-984124"></a>

## UE::Insights::FTable::GetHierarchyColumnId

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/ViewModels/Table.h, строка 68 · prototype

```
UE_API const FName UE::Insights::FTable::GetHierarchyColumnId()
```

[Разбор связанной реализации](symbols-0984.md#sym-983375)

<a id="sym-984125"></a>

## UE::Insights::FTable::ResetColumns

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/ViewModels/Table.h, строка 71 · function

```
void UE::Insights::FTable::ResetColumns()
```

Передаёт управление Columns.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 71–71

```
71 Вызывает Columns.Reset()
```

<a id="sym-984126"></a>

## UE::Insights::FTable::AddColumn

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/ViewModels/Table.h, строка 72 · prototype

```
UE_API void UE::Insights::FTable::AddColumn(TSharedRef<FTableColumn> Column)
```

[Разбор связанной реализации](symbols-0984.md#sym-983374)

<a id="sym-984127"></a>

## UE::Insights::FTable::AddHierarchyColumn

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/ViewModels/Table.h, строка 73 · prototype

```
UE_API void UE::Insights::FTable::AddHierarchyColumn(int32 ColumnIndex,const TCHAR * ColumnName)
```

[Разбор связанной реализации](symbols-0984.md#sym-983376)

<a id="sym-984128"></a>

## UE::Insights::ICustomTableCellValue::AsBool

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/ViewModels/TableCellValue.h, строка 42 · prototype

```
bool UE::Insights::ICustomTableCellValue::AsBool() const
```

Явное объявление · строки 42–42

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-984129"></a>

## UE::Insights::ICustomTableCellValue::AsInt64

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/ViewModels/TableCellValue.h, строка 43 · prototype

```
int64 UE::Insights::ICustomTableCellValue::AsInt64() const
```

Явное объявление · строки 43–43

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-984130"></a>

## UE::Insights::ICustomTableCellValue::AsDouble

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/ViewModels/TableCellValue.h, строка 44 · prototype

```
double UE::Insights::ICustomTableCellValue::AsDouble() const
```

Явное объявление · строки 44–44

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-984131"></a>

## UE::Insights::ICustomTableCellValue::AsText

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/ViewModels/TableCellValue.h, строка 45 · prototype

```
FText UE::Insights::ICustomTableCellValue::AsText() const
```

Явное объявление · строки 45–45

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-984132"></a>

## UE::Insights::FTextCustomTableCellValue::FTextCustomTableCellValue

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/ViewModels/TableCellValue.h, строка 53 · function

```
UE::Insights::FTextCustomTableCellValue::FTextCustomTableCellValue(const FText & InText)
```

AST · строки 53–53

```
53 Инициализирует — : Text(InText)
53 Пустое тело функции.
```

<a id="sym-984133"></a>

## UE::Insights::FTextCustomTableCellValue::~FTextCustomTableCellValue

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/ViewModels/TableCellValue.h, строка 54 · prototype

```
UE::Insights::FTextCustomTableCellValue::~FTextCustomTableCellValue()
```

Явное объявление · строки 54–54

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-984134"></a>

## UE::Insights::FTextCustomTableCellValue::AsBool

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/ViewModels/TableCellValue.h, строка 56 · function

```
bool UE::Insights::FTextCustomTableCellValue::AsBool() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 56–56

```
56 Возвращает false
```

<a id="sym-984135"></a>

## UE::Insights::FTextCustomTableCellValue::AsInt64

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/ViewModels/TableCellValue.h, строка 57 · function

```
int64 UE::Insights::FTextCustomTableCellValue::AsInt64() const
```

AST · строки 57–57

```
57 Возвращает 0
```

<a id="sym-984136"></a>

## UE::Insights::FTextCustomTableCellValue::AsDouble

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/ViewModels/TableCellValue.h, строка 58 · function

```
double UE::Insights::FTextCustomTableCellValue::AsDouble() const
```

AST · строки 58–58

```
58 Возвращает 0.0
```

<a id="sym-984137"></a>

## UE::Insights::FTextCustomTableCellValue::AsText

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/ViewModels/TableCellValue.h, строка 59 · function

```
FText UE::Insights::FTextCustomTableCellValue::AsText() const
```

AST · строки 59–59

```
59 Возвращает Text
```

<a id="sym-984138"></a>

## UE::Insights::FTextCustomTableCellValue::GetText

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/ViewModels/TableCellValue.h, строка 61 · function

```
const FText & UE::Insights::FTextCustomTableCellValue::GetText() const
```

Границы Ctags · строки 61–61

```
61 Возвращает Text
```

<a id="sym-984139"></a>

## UE::Insights::FTableCellValue::FTableCellValue

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/ViewModels/TableCellValue.h, строка 72 · function

```
UE::Insights::FTableCellValue::FTableCellValue()
```

AST · строки 72–72

```
72 Инициализирует — : DataType(ETableCellDataType::Unknown)
72 Пустое тело функции.
```

<a id="sym-984140"></a>

## UE::Insights::FTableCellValue::FTableCellValue

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/ViewModels/TableCellValue.h, строка 74 · function

```
UE::Insights::FTableCellValue::FTableCellValue(bool Value)
```

AST · строки 74–74

```
74 Инициализирует — : DataType(ETableCellDataType::Bool), Bool(Value)
74 Пустое тело функции.
```

<a id="sym-984141"></a>

## UE::Insights::FTableCellValue::FTableCellValue

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/ViewModels/TableCellValue.h, строка 75 · function

```
UE::Insights::FTableCellValue::FTableCellValue(int64 Value)
```

AST · строки 75–75

```
75 Инициализирует — : DataType(ETableCellDataType::Int64), Int64(Value)
75 Пустое тело функции.
```

<a id="sym-984142"></a>

## UE::Insights::FTableCellValue::FTableCellValue

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/ViewModels/TableCellValue.h, строка 76 · function

```
UE::Insights::FTableCellValue::FTableCellValue(float Value)
```

AST · строки 76–76

```
76 Инициализирует — : DataType(ETableCellDataType::Float), Float(Value)
76 Пустое тело функции.
```

<a id="sym-984143"></a>

## UE::Insights::FTableCellValue::FTableCellValue

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/ViewModels/TableCellValue.h, строка 77 · function

```
UE::Insights::FTableCellValue::FTableCellValue(double Value)
```

AST · строки 77–77

```
77 Инициализирует — : DataType(ETableCellDataType::Double), Double(Value)
77 Пустое тело функции.
```

<a id="sym-984144"></a>

## UE::Insights::FTableCellValue::FTableCellValue

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/ViewModels/TableCellValue.h, строка 78 · function

```
UE::Insights::FTableCellValue::FTableCellValue(const TCHAR * Value)
```

AST · строки 78–78

```
78 Инициализирует — : DataType(ETableCellDataType::CString), CString(Value)
78 Пустое тело функции.
```

<a id="sym-984145"></a>

## UE::Insights::FTableCellValue::FTableCellValue

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/ViewModels/TableCellValue.h, строка 79 · function

```
UE::Insights::FTableCellValue::FTableCellValue(TSharedPtr<ICustomTableCellValue> Value,uint64 Id=0)
```

AST · строки 79–79

```
79 Инициализирует — : DataType(ETableCellDataType::Custom), ValueId(Id), Custom(Value)
79 Пустое тело функции.
```

<a id="sym-984146"></a>

## UE::Insights::FTableCellValue::FTableCellValue

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/ViewModels/TableCellValue.h, строка 80 · function

```
UE::Insights::FTableCellValue::FTableCellValue(const FText & Value,uint64 Id=0)
```

AST · строки 80–80

```
80 Инициализирует — : DataType(ETableCellDataType::Text), ValueId(Id), Custom(MakeShared<FTextCustomTableCellValue>(Value))
80 Пустое тело функции.
```

<a id="sym-984147"></a>

## UE::Insights::FTableCellValue::AsBool

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/ViewModels/TableCellValue.h, строка 82 · function

```
bool UE::Insights::FTableCellValue::AsBool() const
```

AST · строки 82–94

```
84 Выбор ветви — switch (DataType)
86   Ветка ETableCellDataType::Unknown
86     Возвращает false
87   Ветка ETableCellDataType::Bool
87     Возвращает Bool
88   Ветка ETableCellDataType::Int64
88     Возвращает Int64 != 0
89   Ветка ETableCellDataType::Float
89     Возвращает Float != 0.0f
90   Ветка ETableCellDataType::Double
90     Возвращает Double != 0.0
91   Ветка ETableCellDataType::CString
91     Возвращает CString != nullptr
92   Ветка default
92     Возвращает Custom.IsValid() ? Custom->AsBool() : false
```

<a id="sym-984148"></a>

## UE::Insights::FTableCellValue::AsInt64

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/ViewModels/TableCellValue.h, строка 96 · function

```
int64 UE::Insights::FTableCellValue::AsInt64() const
```

AST · строки 96–108

```
98 Выбор ветви — switch (DataType)
100   Ветка ETableCellDataType::Unknown
100     Возвращает 0
101   Ветка ETableCellDataType::Bool
101     Возвращает Bool ? 1 : 0
102   Ветка ETableCellDataType::Int64
102     Возвращает Int64
103   Ветка ETableCellDataType::Float
103     Возвращает static_cast<int64>(Float)
104   Ветка ETableCellDataType::Double
104     Возвращает static_cast<int64>(Double)
105   Ветка ETableCellDataType::CString
105     Возвращает FCString::Atoi64(CString)
106   Ветка default
106     Возвращает Custom.IsValid() ? Custom->AsInt64() : 0
```

<a id="sym-984149"></a>

## UE::Insights::FTableCellValue::AsFloat

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/ViewModels/TableCellValue.h, строка 110 · function

```
float UE::Insights::FTableCellValue::AsFloat() const
```

AST · строки 110–122

```
112 Выбор ветви — switch (DataType)
114   Ветка ETableCellDataType::Unknown
114     Возвращает 0.0f
115   Ветка ETableCellDataType::Bool
115     Возвращает Bool ? 1.0f : 0.0f
116   Ветка ETableCellDataType::Int64
116     Возвращает static_cast<float>(Int64)
117   Ветка ETableCellDataType::Float
117     Возвращает Float
118   Ветка ETableCellDataType::Double
118     Возвращает static_cast<float>(Double)
119   Ветка ETableCellDataType::CString
119     Возвращает FCString::Atof(CString)
120   Ветка default
120     Возвращает Custom.IsValid() ? static_cast<float>(Custom->AsDouble()) : 0.0f
```

<a id="sym-984150"></a>

## UE::Insights::FTableCellValue::AsDouble

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/ViewModels/TableCellValue.h, строка 124 · function

```
double UE::Insights::FTableCellValue::AsDouble() const
```

AST · строки 124–136

```
126 Выбор ветви — switch (DataType)
128   Ветка ETableCellDataType::Unknown
128     Возвращает 0.0
129   Ветка ETableCellDataType::Bool
129     Возвращает Bool ? 1.0 : 0.0
130   Ветка ETableCellDataType::Int64
130     Возвращает static_cast<double>(Int64)
131   Ветка ETableCellDataType::Float
131     Возвращает static_cast<double>(Float)
132   Ветка ETableCellDataType::Double
132     Возвращает Double
133   Ветка ETableCellDataType::CString
133     Возвращает FCString::Atod(CString)
134   Ветка default
134     Возвращает Custom.IsValid() ? Custom->AsDouble() : 0.0
```

<a id="sym-984151"></a>

## UE::Insights::FTableCellValue::AsString

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/ViewModels/TableCellValue.h, строка 138 · function

```
FString UE::Insights::FTableCellValue::AsString() const
```

AST · строки 138–150

```
140 Выбор ветви — switch (DataType)
142   Ветка ETableCellDataType::Unknown
142     Возвращает FString()
143   Ветка ETableCellDataType::Bool
143     Возвращает Bool ? FString(TEXT("True")) : FString(TEXT("False"))
144   Ветка ETableCellDataType::Int64
144     Возвращает FString::Printf(TEXT("%lld"), Int64)
145   Ветка ETableCellDataType::Float
145     Возвращает FString::Printf(TEXT("%f"), Float)
146   Ветка ETableCellDataType::Double
146     Возвращает FString::Printf(TEXT("%f"), Double)
147   Ветка ETableCellDataType::CString
147     Возвращает FString(CString)
148   Ветка default
148     Возвращает Custom.IsValid() ? Custom->AsText().ToString() : FString()
```

<a id="sym-984152"></a>

## UE::Insights::FTableCellValue::AsText

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/ViewModels/TableCellValue.h, строка 152 · function

```
FText UE::Insights::FTableCellValue::AsText() const
```

AST · строки 152–164

```
154 Выбор ветви — switch (DataType)
156   Ветка ETableCellDataType::Unknown
156     Возвращает FText::GetEmpty()
157   Ветка ETableCellDataType::Bool
157     Возвращает Bool ? NSLOCTEXT("Table", "Bool_True", "True") : NSLOCTEXT("Table", "Bool_False", "False")
158   Ветка ETableCellDataType::Int64
158     Возвращает FText::AsNumber(Int64)
159   Ветка ETableCellDataType::Float
159     Возвращает FText::AsNumber(Float)
160   Ветка ETableCellDataType::Double
160     Возвращает FText::AsNumber(Double)
161   Ветка ETableCellDataType::CString
161     Возвращает FText::FromString(FString(CString))
162   Ветка default
162     Возвращает Custom.IsValid() ? Custom->AsText() : FText::GetEmpty()
```

<a id="sym-984153"></a>

## UE::Insights::FTableCellValue::GetText

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/ViewModels/TableCellValue.h, строка 166 · function

```
const FText & UE::Insights::FTableCellValue::GetText() const
```

Границы Ctags · строки 166–173

```
168 Если (DataType == ETableCellDataType::Text && Custom.IsValid())
170   Возвращает StaticCastSharedPtr<FTextCustomTableCellValue>(Custom)->GetText()
172 Возвращает FText::GetEmpty()
```

<a id="sym-984154"></a>

## UE::Insights::FTableCellValue::GetValueId

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/ViewModels/TableCellValue.h, строка 175 · function

```
uint64 UE::Insights::FTableCellValue::GetValueId() const
```

AST · строки 175–178

```
177 Возвращает ValueId
```

<a id="sym-984155"></a>

## UE::Insights::ITableCellValueFormatter::FormatValue

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/ViewModels/TableCellValueFormatter.h, строка 28 · prototype

```
FText UE::Insights::ITableCellValueFormatter::FormatValue(const TOptional<FTableCellValue> & InValue) const
```

Явное объявление · строки 28–28

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-984156"></a>

## UE::Insights::ITableCellValueFormatter::FormatValueForTooltip

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/ViewModels/TableCellValueFormatter.h, строка 29 · prototype

```
FText UE::Insights::ITableCellValueFormatter::FormatValueForTooltip(const TOptional<FTableCellValue> & InValue) const
```

Явное объявление · строки 29–29

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-984157"></a>

## UE::Insights::ITableCellValueFormatter::FormatValue

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/ViewModels/TableCellValueFormatter.h, строка 31 · prototype

```
FText UE::Insights::ITableCellValueFormatter::FormatValue(const FTableColumn & Column,const FBaseTreeNode & Node) const
```

Явное объявление · строки 31–31

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-984158"></a>

## UE::Insights::ITableCellValueFormatter::FormatValueForTooltip

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/ViewModels/TableCellValueFormatter.h, строка 32 · prototype

```
FText UE::Insights::ITableCellValueFormatter::FormatValueForTooltip(const FTableColumn & Column,const FBaseTreeNode & Node) const
```

Явное объявление · строки 32–32

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-984159"></a>

## UE::Insights::ITableCellValueFormatter::FormatValueForGrouping

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/ViewModels/TableCellValueFormatter.h, строка 33 · prototype

```
FText UE::Insights::ITableCellValueFormatter::FormatValueForGrouping(const FTableColumn & Column,const FBaseTreeNode & Node) const
```

Явное объявление · строки 33–33

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-984160"></a>

## UE::Insights::ITableCellValueFormatter::CopyValue

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/ViewModels/TableCellValueFormatter.h, строка 35 · prototype

```
FText UE::Insights::ITableCellValueFormatter::CopyValue(const FTableColumn & Column,const FBaseTreeNode & Node) const
```

Явное объявление · строки 35–35

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-984161"></a>

## UE::Insights::ITableCellValueFormatter::CopyTooltip

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/ViewModels/TableCellValueFormatter.h, строка 36 · prototype

```
FText UE::Insights::ITableCellValueFormatter::CopyTooltip(const FTableColumn & Column,const FBaseTreeNode & Node) const
```

Явное объявление · строки 36–36

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-984162"></a>

## UE::Insights::ITableCellValueFormatter::GenerateCustomWidget

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/ViewModels/TableCellValueFormatter.h, строка 38 · prototype

```
TSharedPtr<SWidget> UE::Insights::ITableCellValueFormatter::GenerateCustomWidget(const FTableColumn & Column,const FBaseTreeNode & Node) const
```

Явное объявление · строки 38–38

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-984163"></a>

## UE::Insights::ITableCellValueFormatter::GetCustomTooltip

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/ViewModels/TableCellValueFormatter.h, строка 39 · prototype

```
TSharedPtr<IToolTip> UE::Insights::ITableCellValueFormatter::GetCustomTooltip(const FTableColumn & Column,const FBaseTreeNode & Node) const
```

Явное объявление · строки 39–39

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-984164"></a>

## UE::Insights::FTableCellValueFormatter::FTableCellValueFormatter

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/ViewModels/TableCellValueFormatter.h, строка 47 · function

```
UE::Insights::FTableCellValueFormatter::FTableCellValueFormatter()
```

AST · строки 47–47

```
47 Пустое тело функции.
```

<a id="sym-984165"></a>

## UE::Insights::FTableCellValueFormatter::~FTableCellValueFormatter

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/ViewModels/TableCellValueFormatter.h, строка 48 · prototype

```
UE::Insights::FTableCellValueFormatter::~FTableCellValueFormatter()
```

Явное объявление · строки 48–48

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-984166"></a>

## UE::Insights::FTableCellValueFormatter::FormatValue

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/ViewModels/TableCellValueFormatter.h, строка 50 · function

```
FText UE::Insights::FTableCellValueFormatter::FormatValue(const TOptional<FTableCellValue> & InValue) const
```

Возвращает результат FText::GetEmpty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 50–50

```
50 Возвращает FText::GetEmpty()
```

<a id="sym-984167"></a>

## UE::Insights::FTableCellValueFormatter::FormatValueForTooltip

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/ViewModels/TableCellValueFormatter.h, строка 51 · function

```
FText UE::Insights::FTableCellValueFormatter::FormatValueForTooltip(const TOptional<FTableCellValue> & InValue) const
```

Возвращает результат FormatValue с аргументами InValue. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 51–51

```
51 Возвращает FormatValue(InValue)
```

<a id="sym-984168"></a>

## UE::Insights::FTableCellValueFormatter::FormatValue

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/ViewModels/TableCellValueFormatter.h, строка 53 · prototype

```
UE_API FText UE::Insights::FTableCellValueFormatter::FormatValue(const FTableColumn & Column,const FBaseTreeNode & Node) const
```

[Разбор связанной реализации](symbols-0984.md#sym-983379)

<a id="sym-984169"></a>

## UE::Insights::FTableCellValueFormatter::FormatValueForTooltip

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/ViewModels/TableCellValueFormatter.h, строка 54 · prototype

```
UE_API FText UE::Insights::FTableCellValueFormatter::FormatValueForTooltip(const FTableColumn & Column,const FBaseTreeNode & Node) const
```

[Разбор связанной реализации](symbols-0984.md#sym-983380)

<a id="sym-984170"></a>

## UE::Insights::FTableCellValueFormatter::FormatValueForGrouping

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/ViewModels/TableCellValueFormatter.h, строка 55 · prototype

```
UE_API FText UE::Insights::FTableCellValueFormatter::FormatValueForGrouping(const FTableColumn & Column,const FBaseTreeNode & Node) const
```

[Разбор связанной реализации](symbols-0984.md#sym-983381)

<a id="sym-984171"></a>

## UE::Insights::FTableCellValueFormatter::CopyValue

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/ViewModels/TableCellValueFormatter.h, строка 57 · prototype

```
UE_API FText UE::Insights::FTableCellValueFormatter::CopyValue(const FTableColumn & Column,const FBaseTreeNode & Node) const
```

[Разбор связанной реализации](symbols-0984.md#sym-983382)

<a id="sym-984172"></a>

## UE::Insights::FTableCellValueFormatter::CopyTooltip

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/ViewModels/TableCellValueFormatter.h, строка 58 · prototype

```
UE_API FText UE::Insights::FTableCellValueFormatter::CopyTooltip(const FTableColumn & Column,const FBaseTreeNode & Node) const
```

[Разбор связанной реализации](symbols-0984.md#sym-983383)

<a id="sym-984173"></a>

## UE::Insights::FTableCellValueFormatter::GenerateCustomWidget

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/ViewModels/TableCellValueFormatter.h, строка 60 · function

```
TSharedPtr<SWidget> UE::Insights::FTableCellValueFormatter::GenerateCustomWidget(const FTableColumn & Column,const FBaseTreeNode & Node) const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 60–60

```
60 Возвращает nullptr
```

<a id="sym-984174"></a>

## UE::Insights::FTableCellValueFormatter::GetCustomTooltip

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/ViewModels/TableCellValueFormatter.h, строка 61 · prototype

```
UE_API TSharedPtr<IToolTip> UE::Insights::FTableCellValueFormatter::GetCustomTooltip(const FTableColumn & Column,const FBaseTreeNode & Node) const
```

[Разбор связанной реализации](symbols-0984.md#sym-983384)

<a id="sym-984175"></a>

## UE::Insights::FTableCellValueFormatter::GetTooltipVisibility

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/ViewModels/TableCellValueFormatter.h, строка 63 · prototype

```
UE_API EVisibility UE::Insights::FTableCellValueFormatter::GetTooltipVisibility()
```

[Разбор связанной реализации](symbols-0984.md#sym-983386)

<a id="sym-984176"></a>

## UE::Insights::FTextValueFormatter::FormatValue

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/ViewModels/TableCellValueFormatter.h, строка 71 · function

```
FText UE::Insights::FTextValueFormatter::FormatValue(const TOptional<FTableCellValue> & InValue) const
```

AST · строки 71–78

```
73 Если (InValue.IsSet())
75   Возвращает InValue.GetValue().GetText()
77 Возвращает FText::GetEmpty()
```

<a id="sym-984177"></a>

## UE::Insights::FAsTextValueFormatter::FormatValue

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/ViewModels/TableCellValueFormatter.h, строка 86 · function

```
FText UE::Insights::FAsTextValueFormatter::FormatValue(const TOptional<FTableCellValue> & InValue) const
```

AST · строки 86–93

```
88 Если (InValue.IsSet())
90   Возвращает InValue.GetValue().AsText()
92 Возвращает FText::GetEmpty()
```

<a id="sym-984178"></a>

## UE::Insights::FBoolValueFormatterAsTrueFalse::FormatValue

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/ViewModels/TableCellValueFormatter.h, строка 101 · prototype

```
UE_API FText UE::Insights::FBoolValueFormatterAsTrueFalse::FormatValue(const TOptional<FTableCellValue> & InValue) const
```

[Разбор связанной реализации](symbols-0984.md#sym-983387)

<a id="sym-984179"></a>

## UE::Insights::FBoolValueFormatterAsOnOff::FormatValue

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/ViewModels/TableCellValueFormatter.h, строка 109 · prototype

```
UE_API FText UE::Insights::FBoolValueFormatterAsOnOff::FormatValue(const TOptional<FTableCellValue> & InValue) const
```

[Разбор связанной реализации](symbols-0984.md#sym-983388)

<a id="sym-984180"></a>

## UE::Insights::FInt64ValueFormatterAsNumber::FormatValue

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/ViewModels/TableCellValueFormatter.h, строка 117 · function

```
FText UE::Insights::FInt64ValueFormatterAsNumber::FormatValue(const TOptional<FTableCellValue> & InValue) const
```

AST · строки 117–120

```
119 Возвращает InValue.IsSet() ? FText::AsNumber(InValue.GetValue().Int64) : FText::GetEmpty()
```

<a id="sym-984181"></a>

## UE::Insights::FInt64ValueFormatterAsUInt32InfiniteNumber::FormatValue

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/ViewModels/TableCellValueFormatter.h, строка 128 · prototype

```
UE_API FText UE::Insights::FInt64ValueFormatterAsUInt32InfiniteNumber::FormatValue(const TOptional<FTableCellValue> & InValue) const
```

[Разбор связанной реализации](symbols-0984.md#sym-983389)

<a id="sym-984182"></a>

## UE::Insights::FInt64ValueFormatterAsUInt32InfiniteNumber::FormatValueForTooltip

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/ViewModels/TableCellValueFormatter.h, строка 129 · prototype

```
UE_API FText UE::Insights::FInt64ValueFormatterAsUInt32InfiniteNumber::FormatValueForTooltip(const TOptional<FTableCellValue> & InValue) const
```

[Разбор связанной реализации](symbols-0984.md#sym-983390)

<a id="sym-984183"></a>

## UE::Insights::FInt64ValueFormatterAsHex32::FormatValue

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/ViewModels/TableCellValueFormatter.h, строка 140 · function

```
FText UE::Insights::FInt64ValueFormatterAsHex32::FormatValue(const TOptional<FTableCellValue> & InValue) const
```

AST · строки 140–143

```
142 Возвращает InValue.IsSet() ? FText::FromString(FString::Printf(TEXT("0x%08X"), static_cast<uint32>(InValue.GetValue().Int64))) : FText::GetEmpty()
```

<a id="sym-984184"></a>

## UE::Insights::FInt64ValueFormatterAsHex64::FormatValue

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/ViewModels/TableCellValueFormatter.h, строка 151 · function

```
FText UE::Insights::FInt64ValueFormatterAsHex64::FormatValue(const TOptional<FTableCellValue> & InValue) const
```

AST · строки 151–154

```
153 Возвращает InValue.IsSet() ? FText::FromString(FString::Printf(TEXT("0x%016llX"), static_cast<uint64>(InValue.GetValue().Int64))) : FText::GetEmpty()
```

<a id="sym-984185"></a>

## UE::Insights::FInt64ValueFormatterAsMemory::FInt64ValueFormatterAsMemory

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/ViewModels/TableCellValueFormatter.h, строка 162 · function

```
UE::Insights::FInt64ValueFormatterAsMemory::FInt64ValueFormatterAsMemory()
```

Выполняет присваивание FormattingOptions.MaximumFractionalDigits из 1. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 162–165

```
164 Записывает в FormattingOptions.MaximumFractionalDigits значение 1
```

<a id="sym-984186"></a>

## UE::Insights::FInt64ValueFormatterAsMemory::~FInt64ValueFormatterAsMemory

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/ViewModels/TableCellValueFormatter.h, строка 166 · prototype

```
UE::Insights::FInt64ValueFormatterAsMemory::~FInt64ValueFormatterAsMemory()
```

Явное объявление · строки 166–166

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-984187"></a>

## UE::Insights::FInt64ValueFormatterAsMemory::GetFormattingOptions

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/ViewModels/TableCellValueFormatter.h, строка 168 · function

```
const FNumberFormattingOptions & UE::Insights::FInt64ValueFormatterAsMemory::GetFormattingOptions() const
```

Границы Ctags · строки 168–168

```
168 Возвращает FormattingOptions
```

<a id="sym-984188"></a>

## UE::Insights::FInt64ValueFormatterAsMemory::GetFormattingOptions

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/ViewModels/TableCellValueFormatter.h, строка 169 · function

```
FNumberFormattingOptions & UE::Insights::FInt64ValueFormatterAsMemory::GetFormattingOptions()
```

Границы Ctags · строки 169–169

```
169 Возвращает FormattingOptions
```

<a id="sym-984189"></a>

## UE::Insights::FInt64ValueFormatterAsMemory::FormatValue

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/ViewModels/TableCellValueFormatter.h, строка 171 · prototype

```
UE_API FText UE::Insights::FInt64ValueFormatterAsMemory::FormatValue(const TOptional<FTableCellValue> & InValue) const
```

[Разбор связанной реализации](symbols-0984.md#sym-983391)

<a id="sym-984190"></a>

## UE::Insights::FInt64ValueFormatterAsMemory::FormatValueForTooltip

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/ViewModels/TableCellValueFormatter.h, строка 172 · prototype

```
UE_API FText UE::Insights::FInt64ValueFormatterAsMemory::FormatValueForTooltip(const TOptional<FTableCellValue> & InValue) const
```

[Разбор связанной реализации](symbols-0984.md#sym-983392)

<a id="sym-984191"></a>

## UE::Insights::FInt64ValueFormatterAsMemory::FormatForTooltip

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/ViewModels/TableCellValueFormatter.h, строка 174 · prototype

```
UE_API FText UE::Insights::FInt64ValueFormatterAsMemory::FormatForTooltip(int64 InValue)
```

[Разбор связанной реализации](symbols-0984.md#sym-983393)

<a id="sym-984192"></a>

## UE::Insights::FFloatValueFormatterAsNumber::FormatValue

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/ViewModels/TableCellValueFormatter.h, строка 185 · prototype

```
UE_API FText UE::Insights::FFloatValueFormatterAsNumber::FormatValue(const TOptional<FTableCellValue> & InValue) const
```

[Разбор связанной реализации](symbols-0984.md#sym-983394)

<a id="sym-984193"></a>

## UE::Insights::FFloatValueFormatterAsTimeAuto::FormatValue

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/ViewModels/TableCellValueFormatter.h, строка 193 · prototype

```
UE_API FText UE::Insights::FFloatValueFormatterAsTimeAuto::FormatValue(const TOptional<FTableCellValue> & InValue) const
```

[Разбор связанной реализации](symbols-0984.md#sym-983395)

<a id="sym-984194"></a>

## UE::Insights::FFloatValueFormatterAsTimeAuto::FormatValueForTooltip

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/ViewModels/TableCellValueFormatter.h, строка 194 · prototype

```
UE_API FText UE::Insights::FFloatValueFormatterAsTimeAuto::FormatValueForTooltip(const TOptional<FTableCellValue> & InValue) const
```

[Разбор связанной реализации](symbols-0984.md#sym-983396)

<a id="sym-984195"></a>

## UE::Insights::FDoubleValueFormatterAsNumber::FormatValue

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/ViewModels/TableCellValueFormatter.h, строка 202 · prototype

```
UE_API FText UE::Insights::FDoubleValueFormatterAsNumber::FormatValue(const TOptional<FTableCellValue> & InValue) const
```

[Разбор связанной реализации](symbols-0984.md#sym-983397)

<a id="sym-984196"></a>

## UE::Insights::FDoubleValueFormatterAsCustomNumber::FDoubleValueFormatterAsCustomNumber

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/ViewModels/TableCellValueFormatter.h, строка 210 · function

```
UE::Insights::FDoubleValueFormatterAsCustomNumber::FDoubleValueFormatterAsCustomNumber()
```

Выполняет присваивание FormattingOptions.MaximumFractionalDigits из 2. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 210–213

```
212 Записывает в FormattingOptions.MaximumFractionalDigits значение 2
```

<a id="sym-984197"></a>

## UE::Insights::FDoubleValueFormatterAsCustomNumber::~FDoubleValueFormatterAsCustomNumber

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/ViewModels/TableCellValueFormatter.h, строка 214 · prototype

```
UE::Insights::FDoubleValueFormatterAsCustomNumber::~FDoubleValueFormatterAsCustomNumber()
```

Явное объявление · строки 214–214

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-984198"></a>

## UE::Insights::FDoubleValueFormatterAsCustomNumber::GetFormattingOptions

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/ViewModels/TableCellValueFormatter.h, строка 216 · function

```
const FNumberFormattingOptions & UE::Insights::FDoubleValueFormatterAsCustomNumber::GetFormattingOptions() const
```

Границы Ctags · строки 216–216

```
216 Возвращает FormattingOptions
```

<a id="sym-984199"></a>

## UE::Insights::FDoubleValueFormatterAsCustomNumber::GetFormattingOptions

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/ViewModels/TableCellValueFormatter.h, строка 217 · function

```
FNumberFormattingOptions & UE::Insights::FDoubleValueFormatterAsCustomNumber::GetFormattingOptions()
```

Границы Ctags · строки 217–217

```
217 Возвращает FormattingOptions
```

<a id="sym-984200"></a>

## UE::Insights::FDoubleValueFormatterAsCustomNumber::FormatValue

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/ViewModels/TableCellValueFormatter.h, строка 219 · prototype

```
UE_API FText UE::Insights::FDoubleValueFormatterAsCustomNumber::FormatValue(const TOptional<FTableCellValue> & InValue) const
```

[Разбор связанной реализации](symbols-0984.md#sym-983398)

<a id="sym-984201"></a>

## UE::Insights::FDoubleValueFormatterAsPercent::FDoubleValueFormatterAsPercent

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/ViewModels/TableCellValueFormatter.h, строка 230 · function

```
UE::Insights::FDoubleValueFormatterAsPercent::FDoubleValueFormatterAsPercent()
```

AST · строки 230–234

```
232 Записывает в FormattingOptions.MinimumFractionalDigits значение 2
233 Записывает в FormattingOptions.MaximumFractionalDigits значение 2
```

<a id="sym-984202"></a>

## UE::Insights::FDoubleValueFormatterAsPercent::~FDoubleValueFormatterAsPercent

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/ViewModels/TableCellValueFormatter.h, строка 235 · prototype

```
UE::Insights::FDoubleValueFormatterAsPercent::~FDoubleValueFormatterAsPercent()
```

Явное объявление · строки 235–235

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-984203"></a>

## UE::Insights::FDoubleValueFormatterAsPercent::GetFormattingOptions

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/ViewModels/TableCellValueFormatter.h, строка 237 · function

```
const FNumberFormattingOptions & UE::Insights::FDoubleValueFormatterAsPercent::GetFormattingOptions() const
```

Границы Ctags · строки 237–237

```
237 Возвращает FormattingOptions
```

<a id="sym-984204"></a>

## UE::Insights::FDoubleValueFormatterAsPercent::GetFormattingOptions

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/ViewModels/TableCellValueFormatter.h, строка 238 · function

```
FNumberFormattingOptions & UE::Insights::FDoubleValueFormatterAsPercent::GetFormattingOptions()
```

Границы Ctags · строки 238–238

```
238 Возвращает FormattingOptions
```

<a id="sym-984205"></a>

## UE::Insights::FDoubleValueFormatterAsPercent::FormatValue

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/ViewModels/TableCellValueFormatter.h, строка 240 · prototype

```
UE_API FText UE::Insights::FDoubleValueFormatterAsPercent::FormatValue(const TOptional<FTableCellValue> & InValue) const
```

[Разбор связанной реализации](symbols-0984.md#sym-983399)

<a id="sym-984206"></a>

## UE::Insights::FDoubleValueFormatterAsTimeAuto::FormatValue

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/ViewModels/TableCellValueFormatter.h, строка 251 · prototype

```
UE_API FText UE::Insights::FDoubleValueFormatterAsTimeAuto::FormatValue(const TOptional<FTableCellValue> & InValue) const
```

[Разбор связанной реализации](symbols-0984.md#sym-983400)

<a id="sym-984207"></a>

## UE::Insights::FDoubleValueFormatterAsTimeAuto::FormatValueForTooltip

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/ViewModels/TableCellValueFormatter.h, строка 252 · prototype

```
UE_API FText UE::Insights::FDoubleValueFormatterAsTimeAuto::FormatValueForTooltip(const TOptional<FTableCellValue> & InValue) const
```

[Разбор связанной реализации](symbols-0984.md#sym-983401)

<a id="sym-984208"></a>

## UE::Insights::FDoubleValueFormatterAsTimeMs::FormatValue

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/ViewModels/TableCellValueFormatter.h, строка 260 · prototype

```
UE_API FText UE::Insights::FDoubleValueFormatterAsTimeMs::FormatValue(const TOptional<FTableCellValue> & InValue) const
```

[Разбор связанной реализации](symbols-0984.md#sym-983402)

<a id="sym-984209"></a>

## UE::Insights::FDoubleValueFormatterAsTimeMs::FormatValueForTooltip

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/ViewModels/TableCellValueFormatter.h, строка 261 · prototype

```
UE_API FText UE::Insights::FDoubleValueFormatterAsTimeMs::FormatValueForTooltip(const TOptional<FTableCellValue> & InValue) const
```

[Разбор связанной реализации](symbols-0984.md#sym-983403)

<a id="sym-984210"></a>

## UE::Insights::FCStringValueFormatterAsText::FormatValue

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/ViewModels/TableCellValueFormatter.h, строка 269 · prototype

```
UE_API FText UE::Insights::FCStringValueFormatterAsText::FormatValue(const TOptional<FTableCellValue> & InValue) const
```

[Разбор связанной реализации](symbols-0984.md#sym-983404)

<a id="sym-984211"></a>

## UE::Insights::ITableCellValueGetter::GetValue

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/ViewModels/TableCellValueGetter.h, строка 24 · prototype

```
const TOptional<FTableCellValue> UE::Insights::ITableCellValueGetter::GetValue(const FTableColumn & Column,const FBaseTreeNode & Node) const
```

Явное объявление · строки 24–24

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-984212"></a>

## UE::Insights::ITableCellValueGetter::GetValueId

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/ViewModels/TableCellValueGetter.h, строка 25 · prototype

```
uint64 UE::Insights::ITableCellValueGetter::GetValueId(const FTableColumn & Column,const FBaseTreeNode & Node) const
```

Явное объявление · строки 25–25

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-984213"></a>

## UE::Insights::FTableCellValueGetter::FTableCellValueGetter

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/ViewModels/TableCellValueGetter.h, строка 33 · function

```
UE::Insights::FTableCellValueGetter::FTableCellValueGetter()
```

AST · строки 33–33

```
33 Пустое тело функции.
```

<a id="sym-984214"></a>

## UE::Insights::FTableCellValueGetter::~FTableCellValueGetter

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/ViewModels/TableCellValueGetter.h, строка 34 · prototype

```
UE::Insights::FTableCellValueGetter::~FTableCellValueGetter()
```

Явное объявление · строки 34–34

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-984215"></a>

## UE::Insights::FTableCellValueGetter::GetValue

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/ViewModels/TableCellValueGetter.h, строка 36 · function

```
const TOptional<FTableCellValue> UE::Insights::FTableCellValueGetter::GetValue(const FTableColumn & Column,const FBaseTreeNode & Node) const
```

AST · строки 36–36

```
36 Возвращает TOptional<FTableCellValue>()
```

<a id="sym-984216"></a>

## UE::Insights::FTableCellValueGetter::GetValueId

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/ViewModels/TableCellValueGetter.h, строка 37 · function

```
uint64 UE::Insights::FTableCellValueGetter::GetValueId(const FTableColumn & Column,const FBaseTreeNode & Node) const
```

AST · строки 37–37

```
37 Возвращает 0
```

<a id="sym-984217"></a>

## UE::Insights::FNameValueGetter::GetValue

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/ViewModels/TableCellValueGetter.h, строка 45 · prototype

```
UE_API const TOptional<FTableCellValue> UE::Insights::FNameValueGetter::GetValue(const FTableColumn & Column,const FBaseTreeNode & Node) const
```

[Разбор связанной реализации](symbols-0984.md#sym-983405)

<a id="sym-984218"></a>

## UE::Insights::FDisplayNameValueGetter::GetValue

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/ViewModels/TableCellValueGetter.h, строка 53 · prototype

```
UE_API const TOptional<FTableCellValue> UE::Insights::FDisplayNameValueGetter::GetValue(const FTableColumn & Column,const FBaseTreeNode & Node) const
```

[Разбор связанной реализации](symbols-0984.md#sym-983406)

<a id="sym-984219"></a>

## UE::Insights::ITableCellValueSorter::GetName

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/ViewModels/TableCellValueSorter.h, строка 36 · prototype

```
FName UE::Insights::ITableCellValueSorter::GetName() const
```

Явное объявление · строки 36–36

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-984220"></a>

## UE::Insights::ITableCellValueSorter::GetShortName

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/ViewModels/TableCellValueSorter.h, строка 37 · prototype

```
FText UE::Insights::ITableCellValueSorter::GetShortName() const
```

Явное объявление · строки 37–37

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-984221"></a>

## UE::Insights::ITableCellValueSorter::GetTitleName

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/ViewModels/TableCellValueSorter.h, строка 38 · prototype

```
FText UE::Insights::ITableCellValueSorter::GetTitleName() const
```

Явное объявление · строки 38–38

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-984222"></a>

## UE::Insights::ITableCellValueSorter::GetDescription

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/ViewModels/TableCellValueSorter.h, строка 39 · prototype

```
FText UE::Insights::ITableCellValueSorter::GetDescription() const
```

Явное объявление · строки 39–39

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-984223"></a>

## UE::Insights::ITableCellValueSorter::GetColumnId

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/ViewModels/TableCellValueSorter.h, строка 40 · prototype

```
FName UE::Insights::ITableCellValueSorter::GetColumnId() const
```

Явное объявление · строки 40–40

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-984224"></a>

## UE::Insights::ITableCellValueSorter::GetIcon

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/ViewModels/TableCellValueSorter.h, строка 42 · prototype

```
FSlateBrush * UE::Insights::ITableCellValueSorter::GetIcon(ESortMode SortMode) const
```

Явное объявление · строки 42–42

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-984225"></a>

## UE::Insights::ITableCellValueSorter::GetTreeNodeCompareDelegate

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/ViewModels/TableCellValueSorter.h, строка 44 · prototype

```
FTreeNodeCompareFunc UE::Insights::ITableCellValueSorter::GetTreeNodeCompareDelegate(ESortMode SortMode) const
```

Явное объявление · строки 44–44

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-984226"></a>

## UE::Insights::ITableCellValueSorter::Sort

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/ViewModels/TableCellValueSorter.h, строка 46 · prototype

```
void UE::Insights::ITableCellValueSorter::Sort(TArray<FBaseTreeNodePtr> & NodesToSort,ESortMode SortMode) const
```

Явное объявление · строки 46–46

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-984227"></a>

## UE::Insights::ITableCellValueSorter::SetAsyncOperationProgress

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/ViewModels/TableCellValueSorter.h, строка 48 · prototype

```
void UE::Insights::ITableCellValueSorter::SetAsyncOperationProgress(IAsyncOperationProgress * AsyncOperationProgress)
```

Явное объявление · строки 48–48

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-984228"></a>

## UE::Insights::FTableCellValueSorter::FTableCellValueSorter

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/ViewModels/TableCellValueSorter.h, строка 56 · prototype

```
UE_API UE::Insights::FTableCellValueSorter::FTableCellValueSorter(const FName InName,const FText & InShortName,const FText & InTitleName,const FText & InDescription,TSharedRef<FTableColumn> InColumnRef)
```

[Разбор связанной реализации](symbols-0984.md#sym-983407)

<a id="sym-984229"></a>

## UE::Insights::FTableCellValueSorter::~FTableCellValueSorter

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/ViewModels/TableCellValueSorter.h, строка 57 · prototype

```
UE::Insights::FTableCellValueSorter::~FTableCellValueSorter()
```

Явное объявление · строки 57–57

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-984230"></a>

## UE::Insights::FTableCellValueSorter::GetName

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/ViewModels/TableCellValueSorter.h, строка 59 · function

```
FName UE::Insights::FTableCellValueSorter::GetName() const
```

AST · строки 59–59

```
59 Возвращает Name
```

<a id="sym-984231"></a>

## UE::Insights::FTableCellValueSorter::GetShortName

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/ViewModels/TableCellValueSorter.h, строка 60 · function

```
FText UE::Insights::FTableCellValueSorter::GetShortName() const
```

AST · строки 60–60

```
60 Возвращает ShortName
```

<a id="sym-984232"></a>

## UE::Insights::FTableCellValueSorter::GetTitleName

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/ViewModels/TableCellValueSorter.h, строка 61 · function

```
FText UE::Insights::FTableCellValueSorter::GetTitleName() const
```

AST · строки 61–61

```
61 Возвращает TitleName
```

<a id="sym-984233"></a>

## UE::Insights::FTableCellValueSorter::GetDescription

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/ViewModels/TableCellValueSorter.h, строка 62 · function

```
FText UE::Insights::FTableCellValueSorter::GetDescription() const
```

AST · строки 62–62

```
62 Возвращает Description
```

<a id="sym-984234"></a>

## UE::Insights::FTableCellValueSorter::GetColumnId

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/ViewModels/TableCellValueSorter.h, строка 63 · function

```
FName UE::Insights::FTableCellValueSorter::GetColumnId() const
```

Возвращает результат ColumnRef->GetId без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 63–63

```
63 Возвращает ColumnRef->GetId()
```

<a id="sym-984235"></a>

## UE::Insights::FTableCellValueSorter::GetIcon

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/ViewModels/TableCellValueSorter.h, строка 65 · function

```
FSlateBrush * UE::Insights::FTableCellValueSorter::GetIcon(ESortMode SortMode) const
```

AST · строки 65–65

```
65 Возвращает SortMode == ESortMode::Ascending ? AscendingIcon : DescendingIcon
```

<a id="sym-984236"></a>

## UE::Insights::FTableCellValueSorter::GetTreeNodeCompareDelegate

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/ViewModels/TableCellValueSorter.h, строка 66 · function

```
FTreeNodeCompareFunc UE::Insights::FTableCellValueSorter::GetTreeNodeCompareDelegate(ESortMode SortMode) const
```

AST · строки 66–66

```
66 Возвращает SortMode == ESortMode::Ascending ? AscendingCompareDelegate : DescendingCompareDelegate
```

<a id="sym-984237"></a>

## UE::Insights::FTableCellValueSorter::Sort

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/ViewModels/TableCellValueSorter.h, строка 68 · prototype

```
UE_API void UE::Insights::FTableCellValueSorter::Sort(TArray<FBaseTreeNodePtr> & NodesToSort,ESortMode SortMode) const
```

[Разбор связанной реализации](symbols-0984.md#sym-983408)

<a id="sym-984238"></a>

## UE::Insights::FTableCellValueSorter::SetAsyncOperationProgress

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/ViewModels/TableCellValueSorter.h, строка 70 · function

```
void UE::Insights::FTableCellValueSorter::SetAsyncOperationProgress(IAsyncOperationProgress * InAsyncOperationProgress)
```

Выполняет присваивание AsyncOperationProgress из InAsyncOperationProgress. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 70–70

```
70 Записывает в AsyncOperationProgress значение InAsyncOperationProgress
```

<a id="sym-984239"></a>

## UE::Insights::FTableCellValueSorter::ShouldSortGroupsFirst

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/ViewModels/TableCellValueSorter.h, строка 72 · function

```
bool UE::Insights::FTableCellValueSorter::ShouldSortGroupsFirst() const
```

AST · строки 72–72

```
72 Возвращает bShouldSortGroupsFirst
```

<a id="sym-984240"></a>

## UE::Insights::FTableCellValueSorter::SetShouldSortGroupsFirst

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/ViewModels/TableCellValueSorter.h, строка 73 · function

```
void UE::Insights::FTableCellValueSorter::SetShouldSortGroupsFirst(bool bOnOff)
```

Выполняет присваивание bShouldSortGroupsFirst из bOnOff. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 73–73

```
73 Записывает в bShouldSortGroupsFirst значение bOnOff
```

<a id="sym-984241"></a>

## UE::Insights::FTableCellValueSorter::CancelSort

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/ViewModels/TableCellValueSorter.h, строка 77 · prototype

```
UE_API bool UE::Insights::FTableCellValueSorter::CancelSort() const
```

[Разбор связанной реализации](symbols-0984.md#sym-983409)

Комментарий исходника

```
Attempts to cancel the sort by throwing an exception. If exceptions are not available the return value is meant to be returned from sort predicates to speed up the sort.
```

<a id="sym-984242"></a>

## UE::Insights::FTableCellValueSorter::ShouldCancelSort

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/ViewModels/TableCellValueSorter.h, строка 78 · prototype

```
UE_API bool UE::Insights::FTableCellValueSorter::ShouldCancelSort() const
```

[Разбор связанной реализации](symbols-0984.md#sym-983410)

<a id="sym-984243"></a>

## UE::Insights::FBaseTableColumnSorter::FBaseTableColumnSorter

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/ViewModels/TableCellValueSorter.h, строка 104 · prototype

```
UE_API UE::Insights::FBaseTableColumnSorter::FBaseTableColumnSorter(TSharedRef<FTableColumn> InColumnRef)
```

[Разбор связанной реализации](symbols-0984.md#sym-983411)

<a id="sym-984244"></a>

## UE::Insights::FSorterByName::FSorterByName

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/ViewModels/TableCellValueSorter.h, строка 112 · prototype

```
UE_API UE::Insights::FSorterByName::FSorterByName(TSharedRef<FTableColumn> InColumnRef)
```

[Разбор связанной реализации](symbols-0984.md#sym-983412)

<a id="sym-984245"></a>

## UE::Insights::FSorterByTypeName::FSorterByTypeName

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/ViewModels/TableCellValueSorter.h, строка 120 · prototype

```
UE_API UE::Insights::FSorterByTypeName::FSorterByTypeName(TSharedRef<FTableColumn> InColumnRef)
```

[Разбор связанной реализации](symbols-0984.md#sym-983415)

<a id="sym-984246"></a>

## UE::Insights::FSorterByBoolValue::FSorterByBoolValue

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/ViewModels/TableCellValueSorter.h, строка 128 · prototype

```
UE_API UE::Insights::FSorterByBoolValue::FSorterByBoolValue(TSharedRef<FTableColumn> InColumnRef)
```

[Разбор связанной реализации](symbols-0984.md#sym-983418)

<a id="sym-984247"></a>

## UE::Insights::FSorterByInt64Value::FSorterByInt64Value

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/ViewModels/TableCellValueSorter.h, строка 136 · prototype

```
UE_API UE::Insights::FSorterByInt64Value::FSorterByInt64Value(TSharedRef<FTableColumn> InColumnRef)
```

[Разбор связанной реализации](symbols-0984.md#sym-983421)

<a id="sym-984248"></a>

## UE::Insights::FSorterByInt64Value::Sort

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/ViewModels/TableCellValueSorter.h, строка 138 · prototype

```
UE_API void UE::Insights::FSorterByInt64Value::Sort(TArray<FBaseTreeNodePtr> & NodesToSort,ESortMode SortMode) const
```

[Разбор связанной реализации](symbols-0984.md#sym-983422)

<a id="sym-984249"></a>

## UE::Insights::FSorterByFloatValue::FSorterByFloatValue

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/ViewModels/TableCellValueSorter.h, строка 146 · prototype

```
UE_API UE::Insights::FSorterByFloatValue::FSorterByFloatValue(TSharedRef<FTableColumn> InColumnRef)
```

[Разбор связанной реализации](symbols-0984.md#sym-983425)

<a id="sym-984250"></a>

## UE::Insights::FSorterByFloatValue::Sort

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/ViewModels/TableCellValueSorter.h, строка 148 · prototype

```
UE_API void UE::Insights::FSorterByFloatValue::Sort(TArray<FBaseTreeNodePtr> & NodesToSort,ESortMode SortMode) const
```

[Разбор связанной реализации](symbols-0984.md#sym-983426)

<a id="sym-984251"></a>

## UE::Insights::FSorterByDoubleValue::FSorterByDoubleValue

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/ViewModels/TableCellValueSorter.h, строка 156 · prototype

```
UE_API UE::Insights::FSorterByDoubleValue::FSorterByDoubleValue(TSharedRef<FTableColumn> InColumnRef)
```

[Разбор связанной реализации](symbols-0984.md#sym-983429)

<a id="sym-984252"></a>

## UE::Insights::FSorterByDoubleValue::Sort

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/ViewModels/TableCellValueSorter.h, строка 158 · prototype

```
UE_API void UE::Insights::FSorterByDoubleValue::Sort(TArray<FBaseTreeNodePtr> & NodesToSort,ESortMode SortMode) const
```

[Разбор связанной реализации](symbols-0984.md#sym-983430)

<a id="sym-984253"></a>

## UE::Insights::FSorterByCStringValue::FSorterByCStringValue

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/ViewModels/TableCellValueSorter.h, строка 166 · prototype

```
UE_API UE::Insights::FSorterByCStringValue::FSorterByCStringValue(TSharedRef<FTableColumn> InColumnRef)
```

[Разбор связанной реализации](symbols-0984.md#sym-983433)

<a id="sym-984254"></a>

## UE::Insights::FSorterByTextValue::FSorterByTextValue

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/ViewModels/TableCellValueSorter.h, строка 174 · prototype

```
UE_API UE::Insights::FSorterByTextValue::FSorterByTextValue(TSharedRef<FTableColumn> InColumnRef)
```

[Разбор связанной реализации](symbols-0984.md#sym-983436)

<a id="sym-984255"></a>

## UE::Insights::FSorterByTextValue::Sort

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/ViewModels/TableCellValueSorter.h, строка 176 · prototype

```
UE_API void UE::Insights::FSorterByTextValue::Sort(TArray<FBaseTreeNodePtr> & NodesToSort,ESortMode SortMode) const
```

[Разбор связанной реализации](symbols-0984.md#sym-983437)

<a id="sym-984256"></a>

## UE::Insights::FSorterByTextValueWithId::FSorterByTextValueWithId

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/ViewModels/TableCellValueSorter.h, строка 184 · prototype

```
UE_API UE::Insights::FSorterByTextValueWithId::FSorterByTextValueWithId(TSharedRef<FTableColumn> InColumnRef)
```

[Разбор связанной реализации](symbols-0984.md#sym-983440)

<a id="sym-984257"></a>

## UE::Insights::FSorterByTextValueWithId::Sort

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/ViewModels/TableCellValueSorter.h, строка 186 · prototype

```
UE_API void UE::Insights::FSorterByTextValueWithId::Sort(TArray<FBaseTreeNodePtr> & NodesToSort,ESortMode SortMode) const
```

[Разбор связанной реализации](symbols-0984.md#sym-983441)

<a id="sym-984258"></a>

## UE::Insights::ENUM_CLASS_FLAGS

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/ViewModels/TableColumn.h, строка 36 · prototype

```
UE::Insights::ENUM_CLASS_FLAGS(ETableColumnFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-984259"></a>

## UE::Insights::FTableColumn::FTableColumn

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/ViewModels/TableColumn.h, строка 58 · prototype

```
UE::Insights::FTableColumn::FTableColumn()
```

Явное объявление · строки 58–58

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-984260"></a>

## UE::Insights::FTableColumn::FTableColumn

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/ViewModels/TableColumn.h, строка 61 · function

```
UE::Insights::FTableColumn::FTableColumn(const FName InId)
```

AST · строки 61–81

```
62 Инициализирует — : Id(InId) , Index(-1) , ShortName() , TitleName() , Description() , bIsVisible(false) , Flags(ETableColumnFlags::None) , HorizontalAlignment(HAlign_Left) , InitialWidth(60.0f) , MinWidth(0.0f) , MaxWidth(FLT_MAX) , DataType(ETableCellDataType::Unknown) , Aggregation(ETableColumnAggregation::None) , ValueGetter(GetDefaultValueGetter()) , ValueFormatter(GetDefaultValueFormatter()) , ValueSorter(nullptr) , InitialSortMode(EColumnSortMode::Ascending) , ParentTable(nullptr)
80 Пустое тело функции.
```

<a id="sym-984261"></a>

## UE::Insights::FTableColumn::GetId

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/ViewModels/TableColumn.h, строка 85 · function

```
const FName & UE::Insights::FTableColumn::GetId() const
```

Границы Ctags · строки 85–85

```
85 Возвращает Id
```

<a id="sym-984262"></a>

## UE::Insights::FTableColumn::GetIndex

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/ViewModels/TableColumn.h, строка 87 · function

```
int32 UE::Insights::FTableColumn::GetIndex() const
```

AST · строки 87–87

```
87 Возвращает Index
```

<a id="sym-984263"></a>

## UE::Insights::FTableColumn::SetIndex

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/ViewModels/TableColumn.h, строка 88 · function

```
void UE::Insights::FTableColumn::SetIndex(int32 InIndex)
```

Выполняет присваивание Index из InIndex. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 88–88

```
88 Записывает в Index значение InIndex
```

<a id="sym-984264"></a>

## UE::Insights::FTableColumn::GetShortName

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/ViewModels/TableColumn.h, строка 93 · function

```
const FText & UE::Insights::FTableColumn::GetShortName() const
```

Границы Ctags · строки 93–93

```
93 Возвращает ShortName
```

<a id="sym-984265"></a>

## UE::Insights::FTableColumn::SetShortName

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/ViewModels/TableColumn.h, строка 94 · function

```
void UE::Insights::FTableColumn::SetShortName(const FText & InShortName)
```

Выполняет присваивание ShortName из InShortName. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 94–94

```
94 Записывает в ShortName значение InShortName
```

<a id="sym-984266"></a>

## UE::Insights::FTableColumn::GetTitleName

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/ViewModels/TableColumn.h, строка 96 · function

```
const FText & UE::Insights::FTableColumn::GetTitleName() const
```

Границы Ctags · строки 96–96

```
96 Возвращает TitleName
```

<a id="sym-984267"></a>

## UE::Insights::FTableColumn::SetTitleName

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/ViewModels/TableColumn.h, строка 97 · function

```
void UE::Insights::FTableColumn::SetTitleName(const FText & InTitleName)
```

Выполняет присваивание TitleName из InTitleName. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 97–97

```
97 Записывает в TitleName значение InTitleName
```

<a id="sym-984268"></a>

## UE::Insights::FTableColumn::GetDescription

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/ViewModels/TableColumn.h, строка 99 · function

```
const FText & UE::Insights::FTableColumn::GetDescription() const
```

Границы Ctags · строки 99–99

```
99 Возвращает Description
```

<a id="sym-984269"></a>

## UE::Insights::FTableColumn::SetDescription

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/ViewModels/TableColumn.h, строка 100 · function

```
void UE::Insights::FTableColumn::SetDescription(const FText & InDescription)
```

Выполняет присваивание Description из InDescription. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 100–100

```
100 Записывает в Description значение InDescription
```

<a id="sym-984270"></a>

## UE::Insights::FTableColumn::IsVisible

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/ViewModels/TableColumn.h, строка 105 · function

```
bool UE::Insights::FTableColumn::IsVisible() const
```

AST · строки 105–105

```
105 Возвращает bIsVisible
```

<a id="sym-984271"></a>

## UE::Insights::FTableColumn::Show

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/ViewModels/TableColumn.h, строка 106 · function

```
void UE::Insights::FTableColumn::Show()
```

AST · строки 106–106

```
106 Записывает в bIsVisible значение true
106 Вызывает OnVisibilityChanged()
```

<a id="sym-984272"></a>

## UE::Insights::FTableColumn::Hide

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/ViewModels/TableColumn.h, строка 107 · function

```
void UE::Insights::FTableColumn::Hide()
```

AST · строки 107–107

```
107 Записывает в bIsVisible значение false
107 Вызывает OnVisibilityChanged()
```

<a id="sym-984273"></a>

## UE::Insights::FTableColumn::ToggleVisibility

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/ViewModels/TableColumn.h, строка 108 · function

```
void UE::Insights::FTableColumn::ToggleVisibility()
```

AST · строки 108–108

```
108 Записывает в bIsVisible значение !bIsVisible
108 Вызывает OnVisibilityChanged()
```

<a id="sym-984274"></a>

## UE::Insights::FTableColumn::SetVisibilityFlag

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/ViewModels/TableColumn.h, строка 109 · function

```
void UE::Insights::FTableColumn::SetVisibilityFlag(bool bOnOff)
```

AST · строки 109–109

```
109 Записывает в bIsVisible значение bOnOff
109 Вызывает OnVisibilityChanged()
```

<a id="sym-984275"></a>

## UE::Insights::FTableColumn::OnVisibilityChanged

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/ViewModels/TableColumn.h, строка 110 · function

```
void UE::Insights::FTableColumn::OnVisibilityChanged()
```

AST · строки 110–110

```
110 Пустое тело функции.
```

<a id="sym-984276"></a>

## UE::Insights::FTableColumn::ShouldBeVisible

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/ViewModels/TableColumn.h, строка 113 · function

```
bool UE::Insights::FTableColumn::ShouldBeVisible() const
```

Возвращает результат EnumHasAnyFlags с аргументами Flags, ETableColumnFlags::ShouldBeVisible. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 113–113

```
113 Возвращает EnumHasAnyFlags(Flags, ETableColumnFlags::ShouldBeVisible)
```

<a id="sym-984277"></a>

## UE::Insights::FTableColumn::CanBeHidden

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/ViewModels/TableColumn.h, строка 116 · function

```
bool UE::Insights::FTableColumn::CanBeHidden() const
```

Возвращает результат EnumHasAnyFlags с аргументами Flags, ETableColumnFlags::CanBeHidden. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 116–116

```
116 Возвращает EnumHasAnyFlags(Flags, ETableColumnFlags::CanBeHidden)
```

<a id="sym-984278"></a>

## UE::Insights::FTableColumn::CanBeFiltered

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/ViewModels/TableColumn.h, строка 119 · function

```
bool UE::Insights::FTableColumn::CanBeFiltered() const
```

Возвращает результат EnumHasAnyFlags с аргументами Flags, ETableColumnFlags::CanBeFiltered. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 119–119

```
119 Возвращает EnumHasAnyFlags(Flags, ETableColumnFlags::CanBeFiltered)
```

<a id="sym-984279"></a>

## UE::Insights::FTableColumn::IsHierarchy

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/ViewModels/TableColumn.h, строка 122 · function

```
bool UE::Insights::FTableColumn::IsHierarchy() const
```

Возвращает результат EnumHasAnyFlags с аргументами Flags, ETableColumnFlags::IsHierarchy. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 122–122

```
122 Возвращает EnumHasAnyFlags(Flags, ETableColumnFlags::IsHierarchy)
```

<a id="sym-984280"></a>

## UE::Insights::FTableColumn::IsDynamic

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/ViewModels/TableColumn.h, строка 125 · function

```
bool UE::Insights::FTableColumn::IsDynamic() const
```

Возвращает результат EnumHasAnyFlags с аргументами Flags, ETableColumnFlags::IsDynamic. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 125–125

```
125 Возвращает EnumHasAnyFlags(Flags, ETableColumnFlags::IsDynamic)
```

<a id="sym-984281"></a>

## UE::Insights::FTableColumn::SetFlags

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/ViewModels/TableColumn.h, строка 127 · function

```
void UE::Insights::FTableColumn::SetFlags(ETableColumnFlags InFlags)
```

Выполняет присваивание Flags из InFlags. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 127–127

```
127 Записывает в Flags значение InFlags
```

<a id="sym-984282"></a>

## UE::Insights::FTableColumn::GetHorizontalAlignment

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/ViewModels/TableColumn.h, строка 132 · function

```
EHorizontalAlignment UE::Insights::FTableColumn::GetHorizontalAlignment() const
```

AST · строки 132–132

```
132 Возвращает HorizontalAlignment
```

<a id="sym-984283"></a>

## UE::Insights::FTableColumn::SetHorizontalAlignment

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/ViewModels/TableColumn.h, строка 133 · function

```
void UE::Insights::FTableColumn::SetHorizontalAlignment(EHorizontalAlignment InHorizontalAlignment)
```

Выполняет присваивание HorizontalAlignment из InHorizontalAlignment. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 133–133

```
133 Записывает в HorizontalAlignment значение InHorizontalAlignment
```

<a id="sym-984284"></a>

## UE::Insights::FTableColumn::GetInitialWidth

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/ViewModels/TableColumn.h, строка 135 · function

```
float UE::Insights::FTableColumn::GetInitialWidth() const
```

AST · строки 135–135

```
135 Возвращает InitialWidth
```

<a id="sym-984285"></a>

## UE::Insights::FTableColumn::SetInitialWidth

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/ViewModels/TableColumn.h, строка 136 · function

```
void UE::Insights::FTableColumn::SetInitialWidth(float InWidth)
```

Выполняет присваивание InitialWidth из InWidth. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 136–136

```
136 Записывает в InitialWidth значение InWidth
```

<a id="sym-984286"></a>

## UE::Insights::FTableColumn::GetMinWidth

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/ViewModels/TableColumn.h, строка 138 · function

```
float UE::Insights::FTableColumn::GetMinWidth() const
```

AST · строки 138–138

```
138 Возвращает MinWidth
```

<a id="sym-984287"></a>

## UE::Insights::FTableColumn::SetMinWidth

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/ViewModels/TableColumn.h, строка 139 · function

```
void UE::Insights::FTableColumn::SetMinWidth(float InWidth)
```

Выполняет присваивание MinWidth из InWidth. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 139–139

```
139 Записывает в MinWidth значение InWidth
```

<a id="sym-984288"></a>

## UE::Insights::FTableColumn::GetMaxWidth

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/ViewModels/TableColumn.h, строка 141 · function

```
float UE::Insights::FTableColumn::GetMaxWidth() const
```

AST · строки 141–141

```
141 Возвращает MaxWidth
```

<a id="sym-984289"></a>

## UE::Insights::FTableColumn::SetMaxWidth

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/ViewModels/TableColumn.h, строка 142 · function

```
void UE::Insights::FTableColumn::SetMaxWidth(float InWidth)
```

Выполняет присваивание MaxWidth из InWidth. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 142–142

```
142 Записывает в MaxWidth значение InWidth
```

<a id="sym-984290"></a>

## UE::Insights::FTableColumn::IsFixedWidth

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/ViewModels/TableColumn.h, строка 148 · function

```
bool UE::Insights::FTableColumn::IsFixedWidth() const
```

Результат определяет оператор == для левого операнда MinWidth и правого операнда MaxWidth.

AST · строки 148–148

```
148 Возвращает MinWidth == MaxWidth
```

<a id="sym-984291"></a>

## UE::Insights::FTableColumn::GetDataType

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/ViewModels/TableColumn.h, строка 153 · function

```
ETableCellDataType UE::Insights::FTableColumn::GetDataType() const
```

AST · строки 153–153

```
153 Возвращает DataType
```

<a id="sym-984292"></a>

## UE::Insights::FTableColumn::SetDataType

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/ViewModels/TableColumn.h, строка 154 · function

```
void UE::Insights::FTableColumn::SetDataType(ETableCellDataType InDataType)
```

Выполняет присваивание DataType из InDataType. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 154–154

```
154 Записывает в DataType значение InDataType
```

<a id="sym-984293"></a>

## UE::Insights::FTableColumn::GetAggregation

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/ViewModels/TableColumn.h, строка 159 · function

```
ETableColumnAggregation UE::Insights::FTableColumn::GetAggregation() const
```

AST · строки 159–159

```
159 Возвращает Aggregation
```

<a id="sym-984294"></a>

## UE::Insights::FTableColumn::SetAggregation

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/ViewModels/TableColumn.h, строка 160 · function

```
void UE::Insights::FTableColumn::SetAggregation(ETableColumnAggregation InAggregation)
```

Выполняет присваивание Aggregation из InAggregation. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 160–160

```
160 Записывает в Aggregation значение InAggregation
```

<a id="sym-984295"></a>

## UE::Insights::FTableColumn::GetDefaultValueGetter

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/ViewModels/TableColumn.h, строка 165 · prototype

```
UE_API TSharedRef<ITableCellValueGetter> UE::Insights::FTableColumn::GetDefaultValueGetter()
```

[Разбор связанной реализации](symbols-0984.md#sym-983444)

<a id="sym-984296"></a>

## UE::Insights::FTableColumn::GetValueGetter

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/ViewModels/TableColumn.h, строка 167 · function

```
TSharedRef<ITableCellValueGetter> UE::Insights::FTableColumn::GetValueGetter() const
```

AST · строки 167–167

```
167 Возвращает ValueGetter
```

<a id="sym-984297"></a>

## UE::Insights::FTableColumn::SetValueGetter

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/ViewModels/TableColumn.h, строка 168 · function

```
void UE::Insights::FTableColumn::SetValueGetter(TSharedRef<ITableCellValueGetter> InValueGetter)
```

Выполняет присваивание ValueGetter из InValueGetter. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 168–168

```
168 Записывает в ValueGetter значение InValueGetter
```

<a id="sym-984298"></a>

## UE::Insights::FTableColumn::GetValue

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/ViewModels/TableColumn.h, строка 170 · prototype

```
UE_API const TOptional<FTableCellValue> UE::Insights::FTableColumn::GetValue(const FBaseTreeNode & InNode) const
```

[Разбор связанной реализации](symbols-0984.md#sym-983445)

<a id="sym-984299"></a>

## UE::Insights::FTableColumn::GetValueId

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/ViewModels/TableColumn.h, строка 171 · prototype

```
UE_API uint64 UE::Insights::FTableColumn::GetValueId(const FBaseTreeNode & InNode) const
```

[Разбор связанной реализации](symbols-0984.md#sym-983446)

<a id="sym-984300"></a>

## UE::Insights::FTableColumn::GetDefaultValueFormatter

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/ViewModels/TableColumn.h, строка 176 · prototype

```
UE_API TSharedRef<ITableCellValueFormatter> UE::Insights::FTableColumn::GetDefaultValueFormatter()
```

[Разбор связанной реализации](symbols-0984.md#sym-983447)

<a id="sym-984301"></a>

## UE::Insights::FTableColumn::GetValueFormatter

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/ViewModels/TableColumn.h, строка 178 · function

```
TSharedRef<ITableCellValueFormatter> UE::Insights::FTableColumn::GetValueFormatter() const
```

AST · строки 178–178

```
178 Возвращает ValueFormatter
```

<a id="sym-984302"></a>

## UE::Insights::FTableColumn::SetValueFormatter

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/ViewModels/TableColumn.h, строка 179 · function

```
void UE::Insights::FTableColumn::SetValueFormatter(TSharedRef<ITableCellValueFormatter> InValueFormatter)
```

Выполняет присваивание ValueFormatter из InValueFormatter. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 179–179

```
179 Записывает в ValueFormatter значение InValueFormatter
```

<a id="sym-984303"></a>

## UE::Insights::FTableColumn::GetValueAsText

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/ViewModels/TableColumn.h, строка 181 · prototype

```
UE_API FText UE::Insights::FTableColumn::GetValueAsText(const FBaseTreeNode & InNode) const
```

[Разбор связанной реализации](symbols-0984.md#sym-983448)

<a id="sym-984304"></a>

## UE::Insights::FTableColumn::GetValueAsTooltipText

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/ViewModels/TableColumn.h, строка 182 · prototype

```
UE_API FText UE::Insights::FTableColumn::GetValueAsTooltipText(const FBaseTreeNode & InNode) const
```

[Разбор связанной реализации](symbols-0984.md#sym-983449)

<a id="sym-984305"></a>

## UE::Insights::FTableColumn::GetValueAsGroupingText

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/ViewModels/TableColumn.h, строка 183 · prototype

```
UE_API FText UE::Insights::FTableColumn::GetValueAsGroupingText(const FBaseTreeNode & InNode) const
```

[Разбор связанной реализации](symbols-0984.md#sym-983450)

<a id="sym-984306"></a>

## UE::Insights::FTableColumn::CopyValue

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/ViewModels/TableColumn.h, строка 185 · prototype

```
UE_API FText UE::Insights::FTableColumn::CopyValue(const FBaseTreeNode & InNode) const
```

[Разбор связанной реализации](symbols-0984.md#sym-983451)

<a id="sym-984307"></a>

## UE::Insights::FTableColumn::CopyTooltip

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/ViewModels/TableColumn.h, строка 186 · prototype

```
UE_API FText UE::Insights::FTableColumn::CopyTooltip(const FBaseTreeNode & InNode) const
```

[Разбор связанной реализации](symbols-0984.md#sym-983452)

<a id="sym-984308"></a>

## UE::Insights::FTableColumn::GetValueAsSerializableString

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/ViewModels/TableColumn.h, строка 188 · prototype

```
UE_API FString UE::Insights::FTableColumn::GetValueAsSerializableString(const FBaseTreeNode & InNode) const
```

[Разбор связанной реализации](symbols-0984.md#sym-983454)

<a id="sym-984309"></a>

## UE::Insights::FTableColumn::GetValueSorter

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/ViewModels/TableColumn.h, строка 193 · function

```
TSharedPtr<ITableCellValueSorter> UE::Insights::FTableColumn::GetValueSorter() const
```

AST · строки 193–193

```
193 Возвращает ValueSorter
```

<a id="sym-984310"></a>

## UE::Insights::FTableColumn::SetValueSorter

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/ViewModels/TableColumn.h, строка 194 · function

```
void UE::Insights::FTableColumn::SetValueSorter(TSharedPtr<ITableCellValueSorter> InValueSorter)
```

Выполняет присваивание ValueSorter из InValueSorter. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 194–194

```
194 Записывает в ValueSorter значение InValueSorter
```

<a id="sym-984311"></a>

## UE::Insights::FTableColumn::CanBeSorted

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/ViewModels/TableColumn.h, строка 197 · function

```
bool UE::Insights::FTableColumn::CanBeSorted() const
```

Возвращает результат ValueSorter.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 197–197

```
197 Возвращает ValueSorter.IsValid()
```

<a id="sym-984312"></a>

## UE::Insights::FTableColumn::GetInitialSortMode

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/ViewModels/TableColumn.h, строка 200 · function

```
EColumnSortMode::Type UE::Insights::FTableColumn::GetInitialSortMode() const
```

AST · строки 200–200

```
200 Возвращает InitialSortMode
```

<a id="sym-984313"></a>

## UE::Insights::FTableColumn::SetInitialSortMode

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/ViewModels/TableColumn.h, строка 203 · function

```
void UE::Insights::FTableColumn::SetInitialSortMode(EColumnSortMode::Type InMode)
```

Выполняет присваивание InitialSortMode из InMode. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 203–203

```
203 Записывает в InitialSortMode значение InMode
```

<a id="sym-984314"></a>

## UE::Insights::FTableColumn::GetValueConverter

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/ViewModels/TableColumn.h, строка 208 · function

```
TSharedPtr<IFilterValueConverter> UE::Insights::FTableColumn::GetValueConverter() const
```

AST · строки 208–208

```
208 Возвращает ValueConverter
```

<a id="sym-984315"></a>

## UE::Insights::FTableColumn::SetValueConverter

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/ViewModels/TableColumn.h, строка 209 · function

```
void UE::Insights::FTableColumn::SetValueConverter(TSharedPtr<IFilterValueConverter> InValueConverter)
```

Выполняет присваивание ValueConverter из InValueConverter. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 209–209

```
209 Записывает в ValueConverter значение InValueConverter
```

<a id="sym-984316"></a>

## UE::Insights::FTableColumn::GetParentTable

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/ViewModels/TableColumn.h, строка 213 · function

```
TWeakPtr<FTable> UE::Insights::FTableColumn::GetParentTable() const
```

AST · строки 213–213

```
213 Возвращает ParentTable
```

<a id="sym-984317"></a>

## UE::Insights::FTableColumn::SetParentTable

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/ViewModels/TableColumn.h, строка 214 · function

```
void UE::Insights::FTableColumn::SetParentTable(TWeakPtr<FTable> InParentTable)
```

Выполняет присваивание ParentTable из InParentTable. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 214–214

```
214 Записывает в ParentTable значение InParentTable
```

<a id="sym-984318"></a>

## UE::Insights::FTableImporter::FOpenTableTabData::operator ==

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/ViewModels/TableImporter.h, строка 36 · function

```
bool UE::Insights::FTableImporter::FOpenTableTabData::operator ==(const FOpenTableTabData & Other) const
```

AST · строки 36–39

```
38 Возвращает Tab == Other.Tab && TableTreeView == Other.TableTreeView
```

<a id="sym-984319"></a>

## UE::Insights::FTableImporter::FTableImporter

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/ViewModels/TableImporter.h, строка 43 · prototype

```
UE_API UE::Insights::FTableImporter::FTableImporter(FName InLogListingName)
```

[Разбор связанной реализации](symbols-0984.md#sym-983455)

<a id="sym-984320"></a>

## UE::Insights::FTableImporter::~FTableImporter

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/ViewModels/TableImporter.h, строка 44 · prototype

```
UE_API UE::Insights::FTableImporter::~FTableImporter()
```

[Разбор связанной реализации](symbols-0984.md#sym-983456)

<a id="sym-984321"></a>

## UE::Insights::FTableImporter::StartImportProcess

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/ViewModels/TableImporter.h, строка 46 · prototype

```
UE_API void UE::Insights::FTableImporter::StartImportProcess()
```

[Разбор связанной реализации](symbols-0984.md#sym-983457)

<a id="sym-984322"></a>

## UE::Insights::FTableImporter::ImportFile

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/ViewModels/TableImporter.h, строка 47 · prototype

```
UE_API void UE::Insights::FTableImporter::ImportFile(const FString & Filename)
```

[Разбор связанной реализации](symbols-0984.md#sym-983458)

<a id="sym-984323"></a>

## UE::Insights::FTableImporter::StartDiffProcess

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/ViewModels/TableImporter.h, строка 49 · prototype

```
UE_API void UE::Insights::FTableImporter::StartDiffProcess()
```

[Разбор связанной реализации](symbols-0984.md#sym-983460)

<a id="sym-984324"></a>

## UE::Insights::FTableImporter::DiffFiles

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/ViewModels/TableImporter.h, строка 50 · prototype

```
UE_API void UE::Insights::FTableImporter::DiffFiles(const FString & FilenameA,const FString & FilenameB)
```

[Разбор связанной реализации](symbols-0984.md#sym-983461)

<a id="sym-984325"></a>

## UE::Insights::FTableImporter::CloseAllOpenTabs

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/ViewModels/TableImporter.h, строка 52 · prototype

```
UE_API void UE::Insights::FTableImporter::CloseAllOpenTabs()
```

[Разбор связанной реализации](symbols-0984.md#sym-983471)

<a id="sym-984326"></a>

## UE::Insights::FTableImporter::SpawnTab_TableImportTreeView

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/ViewModels/TableImporter.h, строка 55 · prototype

```
UE_API TSharedRef<SDockTab> UE::Insights::FTableImporter::SpawnTab_TableImportTreeView(const FSpawnTabArgs & Args,FName TableViewID,FText InDisplayName)
```

Реализация для этой записи пока не установлена.

<a id="sym-984327"></a>

## UE::Insights::FTableImporter::SpawnTab_TableDiffTreeView

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/ViewModels/TableImporter.h, строка 56 · prototype

```
UE_API TSharedRef<SDockTab> UE::Insights::FTableImporter::SpawnTab_TableDiffTreeView(const FSpawnTabArgs & Args,FName TableViewID,FText InDisplayName)
```

Реализация для этой записи пока не установлена.

<a id="sym-984328"></a>

## UE::Insights::FTableImporter::OnTableImportTreeViewTabClosed

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/ViewModels/TableImporter.h, строка 57 · prototype

```
UE_API void UE::Insights::FTableImporter::OnTableImportTreeViewTabClosed(TSharedRef<SDockTab> TabBeingClosed)
```

Реализация для этой записи пока не установлена.

<a id="sym-984329"></a>

## UE::Insights::FTableImporter::DisplayImportTable

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/ViewModels/TableImporter.h, строка 59 · prototype

```
UE_API void UE::Insights::FTableImporter::DisplayImportTable(FName TableViewID)
```

[Разбор связанной реализации](symbols-0984.md#sym-983464)

<a id="sym-984330"></a>

## UE::Insights::FTableImporter::DisplayDiffTable

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/ViewModels/TableImporter.h, строка 60 · prototype

```
UE_API void UE::Insights::FTableImporter::DisplayDiffTable(FName TableViewID)
```

[Разбор связанной реализации](symbols-0984.md#sym-983465)

<a id="sym-984331"></a>

## UE::Insights::FTableImporter::TableImportServiceCallback

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/ViewModels/TableImporter.h, строка 61 · prototype

```
UE_API void UE::Insights::FTableImporter::TableImportServiceCallback(TSharedPtr<TraceServices::FTableImportCallbackParams> Params)
```

[Разбор связанной реализации](symbols-0984.md#sym-983466)

<a id="sym-984332"></a>

## UE::Insights::FTableImporter::GetTableID

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/ViewModels/TableImporter.h, строка 63 · prototype

```
UE_API FName UE::Insights::FTableImporter::GetTableID(const FString & Path)
```

[Разбор связанной реализации](symbols-0984.md#sym-983470)

<a id="sym-984333"></a>

## UE::Insights::FTableRowId::FTableRowId

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/ViewModels/TableTreeNode.h, строка 23 · function

```
UE::Insights::FTableRowId::FTableRowId(int32 InRowIndex)
```

AST · строки 23–23

```
23 Инициализирует — : RowIndex(InRowIndex)
23 Пустое тело функции.
```

<a id="sym-984334"></a>

## UE::Insights::FTableRowId::HasValidIndex

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/ViewModels/TableTreeNode.h, строка 25 · function

```
bool UE::Insights::FTableRowId::HasValidIndex() const
```

Результат определяет оператор >= для левого операнда RowIndex и правого операнда 0.

AST · строки 25–25

```
25 Возвращает RowIndex >= 0
```

<a id="sym-984335"></a>

## UE::Insights::FTableTreeNode::UE_NONCOPYABLE

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/ViewModels/TableTreeNode.h, строка 56 · prototype

```
UE::Insights::FTableTreeNode::UE_NONCOPYABLE(FTableTreeNode)
```

[Одноимённые определения макроса](macros.md#macro-1969)

<a id="sym-984336"></a>

## UE::Insights::FTableTreeNode::FTableTreeNode

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/ViewModels/TableTreeNode.h, строка 59 · function

```
UE::Insights::FTableTreeNode::FTableTreeNode(TWeakPtr<FTable> InParentTable,int32 InRowIndex,bool IsGroup=false)
```

AST · строки 59–64

```
60 Инициализирует — : FBaseTreeNode(IsGroup) , ParentTable(InParentTable) , RowId(InRowIndex)
63 Пустое тело функции.
```

<a id="sym-984337"></a>

## UE::Insights::FTableTreeNode::FTableTreeNode

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/ViewModels/TableTreeNode.h, строка 67 · function

```
UE::Insights::FTableTreeNode::FTableTreeNode(TWeakPtr<FTable> InParentTable)
```

AST · строки 67–72

```
68 Инициализирует — : FBaseTreeNode(true) , ParentTable(InParentTable) , RowId(FTableRowId::InvalidRowIndex)
71 Пустое тело функции.
```

<a id="sym-984338"></a>

## UE::Insights::FTableTreeNode::FTableTreeNode

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/ViewModels/TableTreeNode.h, строка 79 · prototype

```
UE_API UE::Insights::FTableTreeNode::FTableTreeNode(const FName InName,TWeakPtr<FTable> InParentTable,int32 InRowIndex)
```

Комментарий исходника

```
UE_DEPRECATED(5.8, "Use the constructor without FName.")
```

<a id="sym-984339"></a>

## UE::Insights::FTableTreeNode::FTableTreeNode

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/ViewModels/TableTreeNode.h, строка 83 · prototype

```
UE_API UE::Insights::FTableTreeNode::FTableTreeNode(const FName InGroupName,TWeakPtr<FTable> InParentTable)
```

[Разбор связанной реализации](symbols-0984.md#sym-983473)

Комментарий исходника

```
UE_DEPRECATED(5.8, "Use the constructor without FName.")
```

<a id="sym-984340"></a>

## UE::Insights::FTableTreeNode::FTableTreeNode

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/ViewModels/TableTreeNode.h, строка 87 · prototype

```
UE_API UE::Insights::FTableTreeNode::FTableTreeNode(const FName InName,TWeakPtr<FTable> InParentTable,int32 InRowIndex,bool IsGroup)
```

[Разбор связанной реализации](symbols-0984.md#sym-983474)

Комментарий исходника

```
UE_DEPRECATED(5.8, "Use the constructor without FName.")
```

<a id="sym-984341"></a>

## UE::Insights::FTableTreeNode::~FTableTreeNode

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/ViewModels/TableTreeNode.h, строка 91 · function

```
UE::Insights::FTableTreeNode::~FTableTreeNode()
```

Передаёт управление CleanupAggregatedValues без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 91–94

```
93 Вызывает CleanupAggregatedValues()
```

<a id="sym-984342"></a>

## UE::Insights::FTableTreeNode::GetParentTable

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/ViewModels/TableTreeNode.h, строка 96 · function

```
const TWeakPtr<FTable> & UE::Insights::FTableTreeNode::GetParentTable() const
```

Границы Ctags · строки 96–96

```
96 Возвращает ParentTable
```

<a id="sym-984343"></a>

## UE::Insights::FTableTreeNode::GetRowId

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/ViewModels/TableTreeNode.h, строка 97 · function

```
FTableRowId UE::Insights::FTableTreeNode::GetRowId() const
```

AST · строки 97–97

```
97 Возвращает RowId
```

<a id="sym-984344"></a>

## UE::Insights::FTableTreeNode::GetRowIndex

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/ViewModels/TableTreeNode.h, строка 98 · function

```
int32 UE::Insights::FTableTreeNode::GetRowIndex() const
```

AST · строки 98–98

```
98 Возвращает RowId.RowIndex
```

<a id="sym-984345"></a>

## UE::Insights::FTableTreeNode::GetDisplayName

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/ViewModels/TableTreeNode.h, строка 100 · prototype

```
UE_API const FText UE::Insights::FTableTreeNode::GetDisplayName() const
```

[Разбор связанной реализации](symbols-0984.md#sym-983475)

<a id="sym-984346"></a>

## UE::Insights::FTableTreeNode::InitAggregatedValues

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/ViewModels/TableTreeNode.h, строка 105 · function

```
void UE::Insights::FTableTreeNode::InitAggregatedValues()
```

AST · строки 105–111

```
107 Если (!AggregatedValues)
109   Записывает в AggregatedValues значение new TMap<FName, FTableCellValue>()
```

<a id="sym-984347"></a>

## UE::Insights::FTableTreeNode::CleanupAggregatedValues

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/ViewModels/TableTreeNode.h, строка 113 · function

```
void UE::Insights::FTableTreeNode::CleanupAggregatedValues()
```

AST · строки 113–120

```
115 Если (AggregatedValues)
117   Операция — delete AggregatedValues
118   Записывает в AggregatedValues значение nullptr
```

<a id="sym-984348"></a>

## UE::Insights::FTableTreeNode::ResetAggregatedValues

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/ViewModels/TableTreeNode.h, строка 122 · function

```
void UE::Insights::FTableTreeNode::ResetAggregatedValues()
```

Передаёт управление CleanupAggregatedValues без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 122–125

```
124 Вызывает CleanupAggregatedValues()
```

<a id="sym-984349"></a>

## UE::Insights::FTableTreeNode::ResetAggregatedValue

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/ViewModels/TableTreeNode.h, строка 127 · function

```
void UE::Insights::FTableTreeNode::ResetAggregatedValue(const FName & ColumnId)
```

AST · строки 127–133

```
129 Если (AggregatedValues)
131   Вызывает AggregatedValues->Remove(ColumnId)
```

<a id="sym-984350"></a>

## UE::Insights::FTableTreeNode::HasAggregatedValue

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/ViewModels/TableTreeNode.h, строка 135 · function

```
bool UE::Insights::FTableTreeNode::HasAggregatedValue(const FName & ColumnId) const
```

AST · строки 135–138

```
137 Возвращает AggregatedValues && AggregatedValues->Contains(ColumnId)
```

<a id="sym-984351"></a>

## UE::Insights::FTableTreeNode::FindAggregatedValue

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/ViewModels/TableTreeNode.h, строка 140 · function

```
const FTableCellValue * UE::Insights::FTableTreeNode::FindAggregatedValue(const FName & ColumnId) const
```

AST · строки 140–143

```
142 Возвращает AggregatedValues ? AggregatedValues->Find(ColumnId) : nullptr
```

<a id="sym-984352"></a>

## UE::Insights::FTableTreeNode::GetAggregatedValue

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/ViewModels/TableTreeNode.h, строка 145 · function

```
const FTableCellValue & UE::Insights::FTableTreeNode::GetAggregatedValue(const FName & ColumnId) const
```

Границы Ctags · строки 145–149

```
147 Вызывает checkSlow(AggregatedValues != nullptr)
148 Возвращает AggregatedValues->FindChecked(ColumnId)
```

<a id="sym-984353"></a>

## UE::Insights::FTableTreeNode::SetAggregatedValue

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/ViewModels/TableTreeNode.h, строка 151 · function

```
void UE::Insights::FTableTreeNode::SetAggregatedValue(const FName & ColumnId,const FTableCellValue & Value)
```

AST · строки 151–155

```
153 Вызывает InitAggregatedValues()
154 Вызывает AggregatedValues->Add(ColumnId, Value)
```

<a id="sym-984354"></a>

## UE::Insights::FTableTreeNode::GetDefaultSortOrder

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/ViewModels/TableTreeNode.h, строка 159 · function

```
uint32 UE::Insights::FTableTreeNode::GetDefaultSortOrder() const
```

Возвращает результат uint32 с аргументами RowId.RowIndex + 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 159–162

```
161 Возвращает uint32(RowId.RowIndex + 1)
```

<a id="sym-984355"></a>

## UE::Insights::FTableTreeNode::IsFiltered

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/ViewModels/TableTreeNode.h, строка 164 · function

```
bool UE::Insights::FTableTreeNode::IsFiltered() const
```

AST · строки 164–164

```
164 Возвращает bIsFiltered
```

<a id="sym-984356"></a>

## UE::Insights::FTableTreeNode::SetIsFiltered

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/ViewModels/TableTreeNode.h, строка 165 · function

```
void UE::Insights::FTableTreeNode::SetIsFiltered(bool InValue)
```

Выполняет присваивание bIsFiltered из InValue. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 165–165

```
165 Записывает в bIsFiltered значение InValue
```

<a id="sym-984357"></a>

## UE::Insights::FTableTreeNode::OnLazyCreateChildren

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/ViewModels/TableTreeNode.h, строка 167 · function

```
bool UE::Insights::FTableTreeNode::OnLazyCreateChildren(TSharedPtr<STableTreeView> InTableTreeView)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 167–167

```
167 Возвращает false
```

<a id="sym-984358"></a>

## UE::Insights::FTableTreeNode::GetAuthorGrouping

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/ViewModels/TableTreeNode.h, строка 174 · function

```
const FTreeNodeGrouping * UE::Insights::FTableTreeNode::GetAuthorGrouping() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 174–174

```
174 Возвращает nullptr
```

<a id="sym-984359"></a>

## UE::Insights::FCustomTableTreeNode::FCustomTableTreeNode

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/ViewModels/TableTreeNode.h, строка 191 · function

```
UE::Insights::FCustomTableTreeNode::FCustomTableTreeNode(TWeakPtr<FTable> InParentTable,int32 InRowIndex,const FText & InDisplayName,bool IsGroup)
```

AST · строки 191–198

```
192 Инициализирует — : FTableTreeNode(InParentTable, InRowIndex, IsGroup) , DisplayName(InDisplayName) , IconBrush(FBaseTreeNode::GetDefaultIcon(true)) , IconColor(FBaseTreeNode::GetDefaultIconColor(true)) , Color(FBaseTreeNode::GetDefaultColor(true))
197 Пустое тело функции.
```

<a id="sym-984360"></a>

## UE::Insights::FCustomTableTreeNode::FCustomTableTreeNode

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/ViewModels/TableTreeNode.h, строка 201 · function

```
UE::Insights::FCustomTableTreeNode::FCustomTableTreeNode(TWeakPtr<FTable> InParentTable,int32 InRowIndex,const FText & InDisplayName,const FSlateBrush * InIconBrush,FLinearColor InIconColor,FLinearColor InColor,bool IsGroup)
```

AST · строки 201–208

```
202 Инициализирует — : FTableTreeNode(InParentTable, InRowIndex, IsGroup) , DisplayName(InDisplayName) , IconBrush(InIconBrush) , IconColor(InIconColor) , Color(InColor)
207 Пустое тело функции.
```

<a id="sym-984361"></a>

## UE::Insights::FCustomTableTreeNode::FCustomTableTreeNode

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/ViewModels/TableTreeNode.h, строка 211 · function

```
UE::Insights::FCustomTableTreeNode::FCustomTableTreeNode(TWeakPtr<FTable> InParentTable,int32 InRowIndex,const FSlateBrush * InIconBrush,FLinearColor InIconColor,FLinearColor InColor,bool IsGroup)
```

AST · строки 211–218

```
212 Инициализирует — : FTableTreeNode(InParentTable, InRowIndex, IsGroup) , DisplayName() , IconBrush(InIconBrush) , IconColor(InIconColor) , Color(InColor)
217 Пустое тело функции.
```

<a id="sym-984362"></a>

## UE::Insights::FCustomTableTreeNode::FCustomTableTreeNode

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/ViewModels/TableTreeNode.h, строка 221 · function

```
UE::Insights::FCustomTableTreeNode::FCustomTableTreeNode(TWeakPtr<FTable> InParentTable,const FText & InDisplayName)
```

AST · строки 221–228

```
222 Инициализирует — : FTableTreeNode(InParentTable) , DisplayName(InDisplayName) , IconBrush(FBaseTreeNode::GetDefaultIcon(true)) , IconColor(FBaseTreeNode::GetDefaultIconColor(true)) , Color(FBaseTreeNode::GetDefaultColor(true))
227 Пустое тело функции.
```

<a id="sym-984363"></a>

## UE::Insights::FCustomTableTreeNode::FCustomTableTreeNode

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/ViewModels/TableTreeNode.h, строка 231 · function

```
UE::Insights::FCustomTableTreeNode::FCustomTableTreeNode(TWeakPtr<FTable> InParentTable,const FText & InDisplayName,const FSlateBrush * InIconBrush,FLinearColor InIconColor,FLinearColor InColor)
```

AST · строки 231–238

```
232 Инициализирует — : FTableTreeNode(InParentTable) , DisplayName(InDisplayName) , IconBrush(InIconBrush) , IconColor(InIconColor) , Color(InColor)
237 Пустое тело функции.
```

<a id="sym-984364"></a>

## UE::Insights::FCustomTableTreeNode::FCustomTableTreeNode

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/ViewModels/TableTreeNode.h, строка 241 · function

```
UE::Insights::FCustomTableTreeNode::FCustomTableTreeNode(TWeakPtr<FTable> InParentTable,const FSlateBrush * InIconBrush,FLinearColor InIconColor,FLinearColor InColor)
```

AST · строки 241–248

```
242 Инициализирует — : FTableTreeNode(InParentTable) , DisplayName() , IconBrush(InIconBrush) , IconColor(InIconColor) , Color(InColor)
247 Пустое тело функции.
```

<a id="sym-984365"></a>

## UE::Insights::FCustomTableTreeNode::FCustomTableTreeNode

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/ViewModels/TableTreeNode.h, строка 255 · prototype

```
UE_API UE::Insights::FCustomTableTreeNode::FCustomTableTreeNode(const FName InName,TWeakPtr<FTable> InParentTable,int32 InRowIndex,const FSlateBrush * InIconBrush,FLinearColor InColor,bool IsGroup)
```

[Разбор связанной реализации](symbols-0984.md#sym-983476)

Комментарий исходника

```
UE_DEPRECATED(5.8, "Use the constructor without FName. Set name using SetDisplayName().")
```

<a id="sym-984366"></a>

## UE::Insights::FCustomTableTreeNode::FCustomTableTreeNode

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/ViewModels/TableTreeNode.h, строка 259 · prototype

```
UE_API UE::Insights::FCustomTableTreeNode::FCustomTableTreeNode(const FName InName,TWeakPtr<FTable> InParentTable,int32 InRowIndex,const FSlateBrush * InIconBrush,FLinearColor InIconColor,FLinearColor InColor,bool IsGroup)
```

[Разбор связанной реализации](symbols-0984.md#sym-983477)

Комментарий исходника

```
UE_DEPRECATED(5.8, "Use the constructor without FName. Set name using SetDisplayName().")
```

<a id="sym-984367"></a>

## UE::Insights::FCustomTableTreeNode::FCustomTableTreeNode

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/ViewModels/TableTreeNode.h, строка 263 · prototype

```
UE_API UE::Insights::FCustomTableTreeNode::FCustomTableTreeNode(const FName InName,TWeakPtr<FTable> InParentTable,FLinearColor InColor)
```

[Разбор связанной реализации](symbols-0984.md#sym-983478)

Комментарий исходника

```
UE_DEPRECATED(5.8, "Use the constructor without FName. Set name using SetDisplayName().")
```

<a id="sym-984368"></a>

## UE::Insights::FCustomTableTreeNode::FCustomTableTreeNode

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/ViewModels/TableTreeNode.h, строка 267 · prototype

```
UE_API UE::Insights::FCustomTableTreeNode::FCustomTableTreeNode(const FName InName,TWeakPtr<FTable> InParentTable,const FSlateBrush * InIconBrush,FLinearColor InColor)
```

[Разбор связанной реализации](symbols-0984.md#sym-983479)

Комментарий исходника

```
UE_DEPRECATED(5.8, "Use the constructor without FName. Set name using SetDisplayName().")
```

<a id="sym-984369"></a>

## UE::Insights::FCustomTableTreeNode::FCustomTableTreeNode

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/ViewModels/TableTreeNode.h, строка 271 · prototype

```
UE_API UE::Insights::FCustomTableTreeNode::FCustomTableTreeNode(const FName InName,TWeakPtr<FTable> InParentTable,const FSlateBrush * InIconBrush,FLinearColor InIconColor,FLinearColor InColor)
```

[Разбор связанной реализации](symbols-0984.md#sym-983480)

Комментарий исходника

```
UE_DEPRECATED(5.8, "Use the constructor without FName. Set name using SetDisplayName().")
```

<a id="sym-984370"></a>

## UE::Insights::FCustomTableTreeNode::~FCustomTableTreeNode

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/ViewModels/TableTreeNode.h, строка 275 · prototype

```
UE::Insights::FCustomTableTreeNode::~FCustomTableTreeNode()
```

Явное объявление · строки 275–275

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-984371"></a>

## UE::Insights::FCustomTableTreeNode::GetDisplayName

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/ViewModels/TableTreeNode.h, строка 280 · function

```
const FText UE::Insights::FCustomTableTreeNode::GetDisplayName() const
```

AST · строки 280–283

```
282 Возвращает DisplayName
```

<a id="sym-984372"></a>

## UE::Insights::FCustomTableTreeNode::SetDisplayName

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/ViewModels/TableTreeNode.h, строка 288 · function

```
void UE::Insights::FCustomTableTreeNode::SetDisplayName(const FText & InDisplayName)
```

Выполняет присваивание DisplayName из InDisplayName. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 288–291

```
290 Записывает в DisplayName значение InDisplayName
```

<a id="sym-984373"></a>

## UE::Insights::FCustomTableTreeNode::SetDisplayName

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/ViewModels/TableTreeNode.h, строка 296 · function

```
void UE::Insights::FCustomTableTreeNode::SetDisplayName(FText && InDisplayName)
```

Выполняет присваивание DisplayName из InDisplayName. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 296–299

```
298 Записывает в DisplayName значение InDisplayName
```

<a id="sym-984374"></a>

## UE::Insights::FCustomTableTreeNode::GetIcon

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/ViewModels/TableTreeNode.h, строка 304 · function

```
const FSlateBrush * UE::Insights::FCustomTableTreeNode::GetIcon() const
```

AST · строки 304–307

```
306 Возвращает IconBrush
```

<a id="sym-984375"></a>

## UE::Insights::FCustomTableTreeNode::SetIcon

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/ViewModels/TableTreeNode.h, строка 312 · function

```
void UE::Insights::FCustomTableTreeNode::SetIcon(const FSlateBrush * InIconBrush)
```

Выполняет присваивание IconBrush из InIconBrush. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 312–315

```
314 Записывает в IconBrush значение InIconBrush
```

<a id="sym-984376"></a>

## UE::Insights::FCustomTableTreeNode::GetIconColor

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/ViewModels/TableTreeNode.h, строка 320 · function

```
FLinearColor UE::Insights::FCustomTableTreeNode::GetIconColor() const
```

AST · строки 320–323

```
322 Возвращает IconColor
```

<a id="sym-984377"></a>

## UE::Insights::FCustomTableTreeNode::SetIconColor

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/ViewModels/TableTreeNode.h, строка 328 · function

```
void UE::Insights::FCustomTableTreeNode::SetIconColor(const FLinearColor & InIconColor)
```

Выполняет присваивание IconColor из InIconColor. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 328–331

```
330 Записывает в IconColor значение InIconColor
```

<a id="sym-984378"></a>

## UE::Insights::FCustomTableTreeNode::GetColor

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/ViewModels/TableTreeNode.h, строка 336 · function

```
FLinearColor UE::Insights::FCustomTableTreeNode::GetColor() const
```

AST · строки 336–339

```
338 Возвращает Color
```

<a id="sym-984379"></a>

## UE::Insights::FCustomTableTreeNode::SetColor

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/ViewModels/TableTreeNode.h, строка 344 · function

```
void UE::Insights::FCustomTableTreeNode::SetColor(const FLinearColor & InColor)
```

Выполняет присваивание Color из InColor. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 344–347

```
346 Записывает в Color значение InColor
```

<a id="sym-984380"></a>

## UE::Insights::ITreeNodeGrouping::GetShortName

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/ViewModels/TreeNodeGrouping.h, строка 39 · prototype

```
FText UE::Insights::ITreeNodeGrouping::GetShortName() const
```

Явное объявление · строки 39–39

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-984381"></a>

## UE::Insights::ITreeNodeGrouping::GetTitleName

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/ViewModels/TreeNodeGrouping.h, строка 40 · prototype

```
FText UE::Insights::ITreeNodeGrouping::GetTitleName() const
```

Явное объявление · строки 40–40

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-984382"></a>

## UE::Insights::ITreeNodeGrouping::GetDescription

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/ViewModels/TreeNodeGrouping.h, строка 41 · prototype

```
FText UE::Insights::ITreeNodeGrouping::GetDescription() const
```

Явное объявление · строки 41–41

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-984383"></a>

## UE::Insights::ITreeNodeGrouping::GetIcon

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/ViewModels/TreeNodeGrouping.h, строка 43 · prototype

```
const FSlateBrush * UE::Insights::ITreeNodeGrouping::GetIcon() const
```

Явное объявление · строки 43–43

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-984384"></a>

## UE::Insights::ITreeNodeGrouping::GetColor

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/ViewModels/TreeNodeGrouping.h, строка 44 · prototype

```
const FLinearColor & UE::Insights::ITreeNodeGrouping::GetColor() const
```

Явное объявление · строки 44–44

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-984385"></a>

## UE::Insights::ITreeNodeGrouping::GetColumnId

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/ViewModels/TreeNodeGrouping.h, строка 46 · prototype

```
FName UE::Insights::ITreeNodeGrouping::GetColumnId() const
```

Явное объявление · строки 46–46

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-984386"></a>

## UE::Insights::FTreeNodeGroupInfo::FTreeNodeGroupInfo

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/ViewModels/TreeNodeGrouping.h, строка 54 · prototype

```
UE::Insights::FTreeNodeGroupInfo::FTreeNodeGroupInfo()
```

Явное объявление · строки 54–54

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-984387"></a>

## UE::Insights::FTreeNodeGroupInfo::FTreeNodeGroupInfo

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/ViewModels/TreeNodeGrouping.h, строка 56 · function

```
UE::Insights::FTreeNodeGroupInfo::FTreeNodeGroupInfo(const FName & InName,bool bInIsExpanded=false)
```

AST · строки 56–60

```
57 Инициализирует — : Name(InName) , bIsExpanded(bInIsExpanded)
59 Пустое тело функции.
```

<a id="sym-984388"></a>

## UE::Insights::FTreeNodeGroupInfo::FTreeNodeGroupInfo

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/ViewModels/TreeNodeGrouping.h, строка 62 · function

```
UE::Insights::FTreeNodeGroupInfo::FTreeNodeGroupInfo(const FName & InName,bool bInIsExpanded,const FLinearColor & InColor)
```

AST · строки 62–70

```
63 Инициализирует — : Name(InName) , bIsExpanded(bInIsExpanded) , bIsCustom(true) , Icon(nullptr) , IconColor(InColor) , Color(InColor)
69 Пустое тело функции.
```

<a id="sym-984389"></a>

## UE::Insights::FTreeNodeGroupInfo::FTreeNodeGroupInfo

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/ViewModels/TreeNodeGrouping.h, строка 72 · function

```
UE::Insights::FTreeNodeGroupInfo::FTreeNodeGroupInfo(const FName & InName,bool bInIsExpanded,const FSlateBrush * InIcon,const FLinearColor & InIconColor,const FLinearColor & InColor)
```

AST · строки 72–80

```
73 Инициализирует — : Name(InName) , bIsExpanded(bInIsExpanded) , bIsCustom(true) , Icon(InIcon) , IconColor(InIconColor) , Color(InColor)
79 Пустое тело функции.
```

<a id="sym-984390"></a>

## UE::Insights::FTreeNodeGroupInfo::GetName

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/ViewModels/TreeNodeGrouping.h, строка 82 · function

```
const FName & UE::Insights::FTreeNodeGroupInfo::GetName() const
```

Границы Ctags · строки 82–82

```
82 Возвращает Name
```

<a id="sym-984391"></a>

## UE::Insights::FTreeNodeGroupInfo::GetDisplayName

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/ViewModels/TreeNodeGrouping.h, строка 83 · function

```
FText UE::Insights::FTreeNodeGroupInfo::GetDisplayName() const
```

Возвращает результат FText::FromName с аргументами Name. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 83–83

```
83 Возвращает FText::FromName(Name)
```

<a id="sym-984392"></a>

## UE::Insights::FTreeNodeGroupInfo::IsExpanded

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/ViewModels/TreeNodeGrouping.h, строка 85 · function

```
bool UE::Insights::FTreeNodeGroupInfo::IsExpanded() const
```

AST · строки 85–85

```
85 Возвращает bIsExpanded
```

<a id="sym-984393"></a>

## UE::Insights::FTreeNodeGroupInfo::IsCustom

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/ViewModels/TreeNodeGrouping.h, строка 86 · function

```
bool UE::Insights::FTreeNodeGroupInfo::IsCustom() const
```

AST · строки 86–86

```
86 Возвращает bIsCustom
```

<a id="sym-984394"></a>

## UE::Insights::FTreeNodeGroupInfo::GetIcon

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/ViewModels/TreeNodeGrouping.h, строка 88 · function

```
const FSlateBrush * UE::Insights::FTreeNodeGroupInfo::GetIcon() const
```

AST · строки 88–88

```
88 Возвращает Icon
```

<a id="sym-984395"></a>

## UE::Insights::FTreeNodeGroupInfo::GetIconColor

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/ViewModels/TreeNodeGrouping.h, строка 89 · function

```
const FLinearColor & UE::Insights::FTreeNodeGroupInfo::GetIconColor() const
```

Границы Ctags · строки 89–89

```
89 Возвращает IconColor
```

<a id="sym-984396"></a>

## UE::Insights::FTreeNodeGroupInfo::GetColor

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/ViewModels/TreeNodeGrouping.h, строка 90 · function

```
const FLinearColor & UE::Insights::FTreeNodeGroupInfo::GetColor() const
```

Границы Ctags · строки 90–90

```
90 Возвращает Color
```

<a id="sym-984397"></a>

## UE::Insights::FTreeNodeGrouping::FTreeNodeGrouping

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/ViewModels/TreeNodeGrouping.h, строка 108 · prototype

```
UE_API UE::Insights::FTreeNodeGrouping::FTreeNodeGrouping()
```

Реализация для этой записи пока не установлена.

<a id="sym-984398"></a>

## UE::Insights::FTreeNodeGrouping::FTreeNodeGrouping

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/ViewModels/TreeNodeGrouping.h, строка 109 · prototype

```
UE_API UE::Insights::FTreeNodeGrouping::FTreeNodeGrouping(const FText & InShortName,const FText & InTitleName,const FText & InDescription,const FSlateBrush * InIcon)
```

[Разбор связанной реализации](symbols-0984.md#sym-983482)

<a id="sym-984399"></a>

## UE::Insights::FTreeNodeGrouping::FTreeNodeGrouping

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/ViewModels/TreeNodeGrouping.h, строка 111 · prototype

```
UE::Insights::FTreeNodeGrouping::FTreeNodeGrouping(const FTreeNodeGrouping &)
```

Явное объявление · строки 111–111

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-984400"></a>

## UE::Insights::FTreeNodeGrouping::operator =

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/ViewModels/TreeNodeGrouping.h, строка 112 · prototype

```
FTreeNodeGrouping & UE::Insights::FTreeNodeGrouping::operator =(FTreeNodeGrouping &)
```

Явное объявление · строки 112–112

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-984401"></a>

## UE::Insights::FTreeNodeGrouping::~FTreeNodeGrouping

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/ViewModels/TreeNodeGrouping.h, строка 114 · prototype

```
UE::Insights::FTreeNodeGrouping::~FTreeNodeGrouping()
```

Явное объявление · строки 114–114

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-984402"></a>

## UE::Insights::FTreeNodeGrouping::GetShortName

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/ViewModels/TreeNodeGrouping.h, строка 117 · function

```
FText UE::Insights::FTreeNodeGrouping::GetShortName() const
```

AST · строки 117–117

```
117 Возвращает ShortName
```

<a id="sym-984403"></a>

## UE::Insights::FTreeNodeGrouping::GetTitleName

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/ViewModels/TreeNodeGrouping.h, строка 118 · function

```
FText UE::Insights::FTreeNodeGrouping::GetTitleName() const
```

AST · строки 118–118

```
118 Возвращает TitleName
```

<a id="sym-984404"></a>

## UE::Insights::FTreeNodeGrouping::GetDescription

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/ViewModels/TreeNodeGrouping.h, строка 119 · function

```
FText UE::Insights::FTreeNodeGrouping::GetDescription() const
```

AST · строки 119–119

```
119 Возвращает Description
```

<a id="sym-984405"></a>

## UE::Insights::FTreeNodeGrouping::GetIcon

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/ViewModels/TreeNodeGrouping.h, строка 120 · function

```
const FSlateBrush * UE::Insights::FTreeNodeGrouping::GetIcon() const
```

AST · строки 120–120

```
120 Возвращает Icon
```

<a id="sym-984406"></a>

## UE::Insights::FTreeNodeGrouping::GetColor

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/ViewModels/TreeNodeGrouping.h, строка 121 · function

```
const FLinearColor & UE::Insights::FTreeNodeGrouping::GetColor() const
```

Границы Ctags · строки 121–121

```
121 Возвращает Color
```

<a id="sym-984407"></a>

## UE::Insights::FTreeNodeGrouping::GetColumnId

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/ViewModels/TreeNodeGrouping.h, строка 122 · function

```
FName UE::Insights::FTreeNodeGrouping::GetColumnId() const
```

AST · строки 122–122

```
122 Возвращает NAME_None
```

<a id="sym-984408"></a>

## UE::Insights::FTreeNodeGrouping::SetIcon

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/ViewModels/TreeNodeGrouping.h, строка 124 · function

```
void UE::Insights::FTreeNodeGrouping::SetIcon(const FSlateBrush * InIcon)
```

Выполняет присваивание Icon из InIcon. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 124–124

```
124 Записывает в Icon значение InIcon
```

<a id="sym-984409"></a>

## UE::Insights::FTreeNodeGrouping::SetColor

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/ViewModels/TreeNodeGrouping.h, строка 125 · function

```
void UE::Insights::FTreeNodeGrouping::SetColor(const FLinearColor & InColor)
```

Выполняет присваивание Color из InColor. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 125–125

```
125 Записывает в Color значение InColor
```

<a id="sym-984410"></a>

## UE::Insights::FTreeNodeGrouping::GetGroupForNode

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/ViewModels/TreeNodeGrouping.h, строка 127 · function

```
FTreeNodeGroupInfo UE::Insights::FTreeNodeGrouping::GetGroupForNode(const FBaseTreeNodePtr InNode) const
```

Возвращает результат FTreeNodeGroupInfo без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 127–127

```
127 Возвращает FTreeNodeGroupInfo()
```

<a id="sym-984411"></a>

## UE::Insights::FTreeNodeGrouping::GroupNodes

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/ViewModels/TreeNodeGrouping.h, строка 128 · prototype

```
UE_API void UE::Insights::FTreeNodeGrouping::GroupNodes(const TArray<FTableTreeNodePtr> & Nodes,FTableTreeNode & ParentGroup,TWeakPtr<FTable> InParentTable,IAsyncOperationProgress & InAsyncOperationProgress) const
```

[Разбор связанной реализации](symbols-0984.md#sym-983483)

<a id="sym-984412"></a>

## UE::Insights::FTreeNodeGrouping::MakeDistinctColor

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/ViewModels/TreeNodeGrouping.h, строка 130 · prototype

```
UE_API FLinearColor UE::Insights::FTreeNodeGrouping::MakeDistinctColor(const FName & InName)
```

[Разбор связанной реализации](symbols-0984.md#sym-983484)

<a id="sym-984413"></a>

## UE::Insights::FTreeNodeGroupingFlat::FTreeNodeGroupingFlat

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/ViewModels/TreeNodeGrouping.h, строка 148 · prototype

```
UE_API UE::Insights::FTreeNodeGroupingFlat::FTreeNodeGroupingFlat()
```

[Разбор связанной реализации](symbols-0984.md#sym-983485)

<a id="sym-984414"></a>

## UE::Insights::FTreeNodeGroupingFlat::~FTreeNodeGroupingFlat

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/ViewModels/TreeNodeGrouping.h, строка 149 · prototype

```
UE::Insights::FTreeNodeGroupingFlat::~FTreeNodeGroupingFlat()
```

Явное объявление · строки 149–149

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-984415"></a>

## UE::Insights::FTreeNodeGroupingFlat::GroupNodes

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/ViewModels/TreeNodeGrouping.h, строка 151 · prototype

```
UE_API void UE::Insights::FTreeNodeGroupingFlat::GroupNodes(const TArray<FTableTreeNodePtr> & Nodes,FTableTreeNode & ParentGroup,TWeakPtr<FTable> InParentTable,IAsyncOperationProgress & InAsyncOperationProgress) const
```

[Разбор связанной реализации](symbols-0984.md#sym-983486)

<a id="sym-984416"></a>

## UE::Insights::FTreeNodeGroupingByUniqueValue::INSIGHTS_DECLARE_RTTI

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/ViewModels/TreeNodeGrouping.h, строка 159 · prototype

```
UE::Insights::FTreeNodeGroupingByUniqueValue::INSIGHTS_DECLARE_RTTI(FTreeNodeGroupingByUniqueValue,FTreeNodeGrouping,UE_API)
```

[Одноимённые определения макроса](macros.md#macro-688)

<a id="sym-984417"></a>

## UE::Insights::FTreeNodeGroupingByUniqueValue::FTreeNodeGroupingByUniqueValue

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/ViewModels/TreeNodeGrouping.h, строка 162 · prototype

```
UE_API UE::Insights::FTreeNodeGroupingByUniqueValue::FTreeNodeGroupingByUniqueValue(TSharedRef<FTableColumn> InColumnRef)
```

[Разбор связанной реализации](symbols-0984.md#sym-983487)

<a id="sym-984418"></a>

## UE::Insights::FTreeNodeGroupingByUniqueValue::~FTreeNodeGroupingByUniqueValue

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/ViewModels/TreeNodeGrouping.h, строка 163 · prototype

```
UE::Insights::FTreeNodeGroupingByUniqueValue::~FTreeNodeGroupingByUniqueValue()
```

Явное объявление · строки 163–163

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-984419"></a>

## UE::Insights::FTreeNodeGroupingByUniqueValue::GetGroupForNode

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/ViewModels/TreeNodeGrouping.h, строка 165 · prototype

```
UE_API FTreeNodeGroupInfo UE::Insights::FTreeNodeGroupingByUniqueValue::GetGroupForNode(const FBaseTreeNodePtr InNode) const
```

[Разбор связанной реализации](symbols-0984.md#sym-983488)

<a id="sym-984420"></a>

## UE::Insights::FTreeNodeGroupingByUniqueValue::GetColumnId

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/ViewModels/TreeNodeGrouping.h, строка 167 · function

```
FName UE::Insights::FTreeNodeGroupingByUniqueValue::GetColumnId() const
```

Возвращает результат ColumnRef->GetId без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 167–167

```
167 Возвращает ColumnRef->GetId()
```

<a id="sym-984421"></a>

## UE::Insights::FTreeNodeGroupingByUniqueValue::GetColumn

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/ViewModels/TreeNodeGrouping.h, строка 168 · function

```
TSharedRef<FTableColumn> UE::Insights::FTreeNodeGroupingByUniqueValue::GetColumn() const
```

AST · строки 168–168

```
168 Возвращает ColumnRef
```

<a id="sym-984422"></a>

## UE::Insights::FTreeNodeGroupingByUniqueValue::CreateGroupNode

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/ViewModels/TreeNodeGrouping.h, строка 171 · prototype

```
TSharedRef<FCustomTableTreeNode> UE::Insights::FTreeNodeGroupingByUniqueValue::CreateGroupNode(TWeakPtr<FTable> InParentTable,const FText & InGroupName) const
```

[Разбор связанной реализации](symbols-0984.md#sym-983489)

<a id="sym-984423"></a>

## UE::Insights::FTreeNodeGroupingByUniqueValue::CreateUnsetGroupNode

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/ViewModels/TreeNodeGrouping.h, строка 172 · prototype

```
TSharedRef<FCustomTableTreeNode> UE::Insights::FTreeNodeGroupingByUniqueValue::CreateUnsetGroupNode(TWeakPtr<FTable> InParentTable) const
```

[Разбор связанной реализации](symbols-0984.md#sym-983490)

<a id="sym-984424"></a>

## UE::Insights::TTreeNodeGroupingByUniqueValue::TTreeNodeGroupingByUniqueValue

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/ViewModels/TreeNodeGrouping.h, строка 185 · function

```
UE::Insights::TTreeNodeGroupingByUniqueValue::TTreeNodeGroupingByUniqueValue(TSharedRef<FTableColumn> InColumnRef)
```

AST · строки 185–185

```
185 Инициализирует — : FTreeNodeGroupingByUniqueValue(InColumnRef)
185 Пустое тело функции.
```

<a id="sym-984425"></a>

## UE::Insights::TTreeNodeGroupingByUniqueValue::~TTreeNodeGroupingByUniqueValue

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/ViewModels/TreeNodeGrouping.h, строка 186 · prototype

```
UE::Insights::TTreeNodeGroupingByUniqueValue::~TTreeNodeGroupingByUniqueValue()
```

Явное объявление · строки 186–186

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-984426"></a>

## UE::Insights::TTreeNodeGroupingByUniqueValue::GroupNodes

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/ViewModels/TreeNodeGrouping.h, строка 188 · prototype

```
void UE::Insights::TTreeNodeGroupingByUniqueValue::GroupNodes(const TArray<FTableTreeNodePtr> & Nodes,FTableTreeNode & ParentGroup,TWeakPtr<FTable> InParentTable,IAsyncOperationProgress & InAsyncOperationProgress) const
```

[Разбор связанной реализации](symbols-0985.md#sym-984428)

<a id="sym-984427"></a>

## UE::Insights::TTreeNodeGroupingByUniqueValue::GetValue

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/ViewModels/TreeNodeGrouping.h, строка 191 · prototype

```
Type UE::Insights::TTreeNodeGroupingByUniqueValue::GetValue(const FTableCellValue & CellValue)
```

Реализация для этой записи пока не установлена.

<a id="sym-984428"></a>

## UE::Insights::TTreeNodeGroupingByUniqueValue::GroupNodes

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/ViewModels/TreeNodeGrouping.h, строка 195 · function

```
void UE::Insights::TTreeNodeGroupingByUniqueValue::GroupNodes(const TArray<FTableTreeNodePtr> & Nodes,FTableTreeNode & ParentGroup,TWeakPtr<FTable> InParentTable,IAsyncOperationProgress & InAsyncOperationProgress) const
```

AST · строки 195–248

```
197 Объявляет — TMap<Type, FTableTreeNodePtr> GroupMap;
198 Объявляет — FTableTreeNodePtr UnsetGroupPtr = nullptr;
200 Вызывает ParentGroup.ClearChildren()
202 Перебор — for (FTableTreeNodePtr NodePtr : Nodes)
204   Если (InAsyncOperationProgress.ShouldCancelAsyncOp())
206     Завершает вызов без значения
209   Если (NodePtr->IsGroup())
211     Вызывает ParentGroup.AddChildAndSetParent(NodePtr)
212     Переходит к следующей итерации — continue;
215   Объявляет — FTableTreeNodePtr GroupPtr = nullptr;
217   Объявляет — const FTableColumn& Column = *GetColumn();
218   Объявляет — const TOptional<FTableCellValue> CellValue = Column.GetValue(*NodePtr);
219   Если (CellValue.IsSet())
221     Объявляет — const Type Value = GetValue(CellValue.GetValue());
223     Объявляет — FTableTreeNodePtr* GroupPtrPtr = GroupMap.Find(Value);
224     Если (!GroupPtrPtr)
226       Объявляет — const FText GroupName = Column.GetValueAsGroupingText(*NodePtr);
227       Записывает в GroupPtr значение CreateGroupNode(InParentTable, GroupName)
228       Вызывает ParentGroup.AddChildAndSetParent(GroupPtr)
229       Вызывает GroupMap.Add(Value, GroupPtr)
231     Иначе
233       Записывает в GroupPtr значение *GroupPtrPtr
236   Иначе
238     Если (!UnsetGroupPtr)
240       Записывает в UnsetGroupPtr значение CreateUnsetGroupNode(InParentTable)
241       Вызывает ParentGroup.AddChildAndSetParent(UnsetGroupPtr)
243     Записывает в GroupPtr значение UnsetGroupPtr
246   Вызывает GroupPtr->AddChildAndSetParent(NodePtr)
```

<a id="sym-984429"></a>

## UE::Insights::FTreeNodeGroupingByUniqueValueCString::FTreeNodeGroupingByUniqueValueCString

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/ViewModels/TreeNodeGrouping.h, строка 261 · function

```
UE::Insights::FTreeNodeGroupingByUniqueValueCString::FTreeNodeGroupingByUniqueValueCString(TSharedRef<FTableColumn> InColumnRef)
```

AST · строки 261–261

```
261 Инициализирует — : FTreeNodeGroupingByUniqueValue(InColumnRef)
261 Пустое тело функции.
```

<a id="sym-984430"></a>

## UE::Insights::FTreeNodeGroupingByUniqueValueCString::~FTreeNodeGroupingByUniqueValueCString

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/ViewModels/TreeNodeGrouping.h, строка 262 · prototype

```
UE::Insights::FTreeNodeGroupingByUniqueValueCString::~FTreeNodeGroupingByUniqueValueCString()
```

Явное объявление · строки 262–262

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-984431"></a>

## UE::Insights::FTreeNodeGroupingByUniqueValueCString::GroupNodes

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/ViewModels/TreeNodeGrouping.h, строка 264 · prototype

```
UE_API void UE::Insights::FTreeNodeGroupingByUniqueValueCString::GroupNodes(const TArray<FTableTreeNodePtr> & Nodes,FTableTreeNode & ParentGroup,TWeakPtr<FTable> InParentTable,IAsyncOperationProgress & InAsyncOperationProgress) const
```

[Разбор связанной реализации](symbols-0984.md#sym-983496)

<a id="sym-984432"></a>

## UE::Insights::FTreeNodeGroupingByUniqueValueCString::GetGroupName

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/ViewModels/TreeNodeGrouping.h, строка 267 · prototype

```
UE_API FName UE::Insights::FTreeNodeGroupingByUniqueValueCString::GetGroupName(const TCHAR * Value)
```

[Разбор связанной реализации](symbols-0984.md#sym-983495)

<a id="sym-984433"></a>

## UE::Insights::FTreeNodeGroupingByNameFirstLetter::INSIGHTS_DECLARE_RTTI

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/ViewModels/TreeNodeGrouping.h, строка 275 · prototype

```
UE::Insights::FTreeNodeGroupingByNameFirstLetter::INSIGHTS_DECLARE_RTTI(FTreeNodeGroupingByNameFirstLetter,FTreeNodeGrouping,UE_API)
```

[Одноимённые определения макроса](macros.md#macro-688)

<a id="sym-984434"></a>

## UE::Insights::FTreeNodeGroupingByNameFirstLetter::FTreeNodeGroupingByNameFirstLetter

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/ViewModels/TreeNodeGrouping.h, строка 278 · prototype

```
UE_API UE::Insights::FTreeNodeGroupingByNameFirstLetter::FTreeNodeGroupingByNameFirstLetter()
```

[Разбор связанной реализации](symbols-0984.md#sym-983497)

<a id="sym-984435"></a>

## UE::Insights::FTreeNodeGroupingByNameFirstLetter::~FTreeNodeGroupingByNameFirstLetter

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/ViewModels/TreeNodeGrouping.h, строка 279 · prototype

```
UE::Insights::FTreeNodeGroupingByNameFirstLetter::~FTreeNodeGroupingByNameFirstLetter()
```

Явное объявление · строки 279–279

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-984436"></a>

## UE::Insights::FTreeNodeGroupingByNameFirstLetter::GetGroupForNode

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/ViewModels/TreeNodeGrouping.h, строка 281 · prototype

```
UE_API FTreeNodeGroupInfo UE::Insights::FTreeNodeGroupingByNameFirstLetter::GetGroupForNode(const FBaseTreeNodePtr InNode) const
```

[Разбор связанной реализации](symbols-0984.md#sym-983498)

<a id="sym-984437"></a>

## UE::Insights::FTreeNodeGroupingByType::INSIGHTS_DECLARE_RTTI

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/ViewModels/TreeNodeGrouping.h, строка 289 · prototype

```
UE::Insights::FTreeNodeGroupingByType::INSIGHTS_DECLARE_RTTI(FTreeNodeGroupingByType,FTreeNodeGrouping,UE_API)
```

[Одноимённые определения макроса](macros.md#macro-688)

<a id="sym-984438"></a>

## UE::Insights::FTreeNodeGroupingByType::FTreeNodeGroupingByType

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/ViewModels/TreeNodeGrouping.h, строка 292 · prototype

```
UE_API UE::Insights::FTreeNodeGroupingByType::FTreeNodeGroupingByType()
```

[Разбор связанной реализации](symbols-0984.md#sym-983499)

<a id="sym-984439"></a>

## UE::Insights::FTreeNodeGroupingByType::~FTreeNodeGroupingByType

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/ViewModels/TreeNodeGrouping.h, строка 293 · prototype

```
UE::Insights::FTreeNodeGroupingByType::~FTreeNodeGroupingByType()
```

Явное объявление · строки 293–293

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-984440"></a>

## UE::Insights::FTreeNodeGroupingByType::GetGroupForNode

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/ViewModels/TreeNodeGrouping.h, строка 295 · prototype

```
UE_API FTreeNodeGroupInfo UE::Insights::FTreeNodeGroupingByType::GetGroupForNode(const FBaseTreeNodePtr InNode) const
```

[Разбор связанной реализации](symbols-0984.md#sym-983500)

<a id="sym-984441"></a>

## UE::Insights::FTreeNodeGroupingByPathBreakdown::INSIGHTS_DECLARE_RTTI

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/ViewModels/TreeNodeGrouping.h, строка 303 · prototype

```
UE::Insights::FTreeNodeGroupingByPathBreakdown::INSIGHTS_DECLARE_RTTI(FTreeNodeGroupingByPathBreakdown,FTreeNodeGrouping,UE_API)
```

[Одноимённые определения макроса](macros.md#macro-688)

<a id="sym-984442"></a>

## UE::Insights::FTreeNodeGroupingByPathBreakdown::FTreeNodeGroupingByPathBreakdown

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/ViewModels/TreeNodeGrouping.h, строка 306 · prototype

```
UE_API UE::Insights::FTreeNodeGroupingByPathBreakdown::FTreeNodeGroupingByPathBreakdown(TSharedRef<FTableColumn> InColumnRef)
```

[Разбор связанной реализации](symbols-0984.md#sym-983501)

<a id="sym-984443"></a>

## UE::Insights::FTreeNodeGroupingByPathBreakdown::~FTreeNodeGroupingByPathBreakdown

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/ViewModels/TreeNodeGrouping.h, строка 307 · prototype

```
UE::Insights::FTreeNodeGroupingByPathBreakdown::~FTreeNodeGroupingByPathBreakdown()
```

Явное объявление · строки 307–307

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-984444"></a>

## UE::Insights::FTreeNodeGroupingByPathBreakdown::GroupNodes

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/ViewModels/TreeNodeGrouping.h, строка 309 · prototype

```
UE_API void UE::Insights::FTreeNodeGroupingByPathBreakdown::GroupNodes(const TArray<FTableTreeNodePtr> & Nodes,FTableTreeNode & ParentGroup,TWeakPtr<FTable> InParentTable,IAsyncOperationProgress & InAsyncOperationProgress) const
```

[Разбор связанной реализации](symbols-0984.md#sym-983502)

<a id="sym-984445"></a>

## UE::Insights::FTreeNodeGroupingByPathBreakdown::GetColumnId

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/ViewModels/TreeNodeGrouping.h, строка 311 · function

```
FName UE::Insights::FTreeNodeGroupingByPathBreakdown::GetColumnId() const
```

Возвращает результат ColumnRef->GetId без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 311–311

```
311 Возвращает ColumnRef->GetId()
```

<a id="sym-984446"></a>

## UE::Insights::FTreeNodeGroupingByPathBreakdown::GetColumn

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/ViewModels/TreeNodeGrouping.h, строка 312 · function

```
TSharedRef<FTableColumn> UE::Insights::FTreeNodeGroupingByPathBreakdown::GetColumn() const
```

AST · строки 312–312

```
312 Возвращает ColumnRef
```

<a id="sym-984447"></a>

## UE::Insights::FUntypedTable::FUntypedTable

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/ViewModels/UntypedTable.h, строка 29 · prototype

```
UE_API UE::Insights::FUntypedTable::FUntypedTable()
```

[Разбор связанной реализации](symbols-0984.md#sym-983507)

<a id="sym-984448"></a>

## UE::Insights::FUntypedTable::~FUntypedTable

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/ViewModels/UntypedTable.h, строка 30 · prototype

```
UE_API UE::Insights::FUntypedTable::~FUntypedTable()
```

[Разбор связанной реализации](symbols-0984.md#sym-983508)

<a id="sym-984449"></a>

## UE::Insights::FUntypedTable::Reset

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/ViewModels/UntypedTable.h, строка 32 · prototype

```
UE_API void UE::Insights::FUntypedTable::Reset()
```

[Разбор связанной реализации](symbols-0984.md#sym-983509)

<a id="sym-984450"></a>

## UE::Insights::FUntypedTable::GetSourceTable

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/ViewModels/UntypedTable.h, строка 34 · function

```
TSharedPtr<TraceServices::IUntypedTable> UE::Insights::FUntypedTable::GetSourceTable() const
```

AST · строки 34–34

```
34 Возвращает SourceTable
```

<a id="sym-984451"></a>

## UE::Insights::FUntypedTable::GetTableReader

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/ViewModels/UntypedTable.h, строка 35 · function

```
TSharedPtr<TraceServices::IUntypedTableReader> UE::Insights::FUntypedTable::GetTableReader() const
```

AST · строки 35–35

```
35 Возвращает TableReader
```

<a id="sym-984452"></a>

## UE::Insights::FUntypedTable::UpdateSourceTable

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/ViewModels/UntypedTable.h, строка 38 · prototype

```
UE_API bool UE::Insights::FUntypedTable::UpdateSourceTable(TSharedPtr<TraceServices::IUntypedTable> InSourceTable)
```

[Разбор связанной реализации](symbols-0984.md#sym-983511)

Комментарий исходника

```
Update table content. Returns true if the table layout has changed.
```

<a id="sym-984453"></a>

## UE::Insights::FUntypedTable::CreateColumns

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/ViewModels/UntypedTable.h, строка 41 · prototype

```
UE_API void UE::Insights::FUntypedTable::CreateColumns(const TraceServices::ITableLayout & TableLayout)
```

[Разбор связанной реализации](symbols-0984.md#sym-983512)

<a id="sym-984454"></a>

## UE::Insights::SAsyncOperationStatus::SLATE_BEGIN_ARGS

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/Widgets/SAsyncOperationStatus.h, строка 21 · function

```
UE::Insights::SAsyncOperationStatus::SLATE_BEGIN_ARGS(SAsyncOperationStatus)
```

AST · строки 21–21

```
21 Пустое тело функции.
```

<a id="sym-984455"></a>

## UE::Insights::SAsyncOperationStatus::SLATE_END_ARGS

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/Widgets/SAsyncOperationStatus.h, строка 23 · prototype

```
UE::Insights::SAsyncOperationStatus::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-984456"></a>

## UE::Insights::SAsyncOperationStatus::GetContentVisibility

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/Widgets/SAsyncOperationStatus.h, строка 28 · prototype

```
UE_API EVisibility UE::Insights::SAsyncOperationStatus::GetContentVisibility() const
```

[Разбор связанной реализации](symbols-0984.md#sym-983514)

<a id="sym-984457"></a>

## UE::Insights::SAsyncOperationStatus::GetBackgroundColorAndOpacity

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/Widgets/SAsyncOperationStatus.h, строка 30 · prototype

```
UE_API FSlateColor UE::Insights::SAsyncOperationStatus::GetBackgroundColorAndOpacity() const
```

[Разбор связанной реализации](symbols-0984.md#sym-983515)

<a id="sym-984458"></a>

## UE::Insights::SAsyncOperationStatus::GetTextColorAndOpacity

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/Widgets/SAsyncOperationStatus.h, строка 31 · prototype

```
UE_API FSlateColor UE::Insights::SAsyncOperationStatus::GetTextColorAndOpacity() const
```

[Разбор связанной реализации](symbols-0984.md#sym-983516)

<a id="sym-984459"></a>

## UE::Insights::SAsyncOperationStatus::ComputeOpacity

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/Widgets/SAsyncOperationStatus.h, строка 32 · prototype

```
UE_API float UE::Insights::SAsyncOperationStatus::ComputeOpacity() const
```

[Разбор связанной реализации](symbols-0984.md#sym-983517)

<a id="sym-984460"></a>

## UE::Insights::SAsyncOperationStatus::GetText

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/Widgets/SAsyncOperationStatus.h, строка 34 · prototype

```
UE_API FText UE::Insights::SAsyncOperationStatus::GetText() const
```

[Разбор связанной реализации](symbols-0984.md#sym-983518)

<a id="sym-984461"></a>

## UE::Insights::SAsyncOperationStatus::GetAnimatedText

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/Widgets/SAsyncOperationStatus.h, строка 35 · prototype

```
UE_API FText UE::Insights::SAsyncOperationStatus::GetAnimatedText() const
```

[Разбор связанной реализации](symbols-0984.md#sym-983519)

<a id="sym-984462"></a>

## UE::Insights::SAsyncOperationStatus::GetTooltipText

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/Widgets/SAsyncOperationStatus.h, строка 36 · prototype

```
UE_API FText UE::Insights::SAsyncOperationStatus::GetTooltipText() const
```

[Разбор связанной реализации](symbols-0984.md#sym-983520)

<a id="sym-984463"></a>

## UE::Insights::ENUM_CLASS_FLAGS

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/Widgets/STableTreeView.h, строка 62 · prototype

```
UE::Insights::ENUM_CLASS_FLAGS(EAsyncOperationType)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-984464"></a>

## UE::Insights::ITableTreeViewPreset::GetName

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/Widgets/STableTreeView.h, строка 76 · prototype

```
FText UE::Insights::ITableTreeViewPreset::GetName() const
```

Явное объявление · строки 76–76

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-984465"></a>

## UE::Insights::ITableTreeViewPreset::GetToolTip

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/Widgets/STableTreeView.h, строка 77 · prototype

```
FText UE::Insights::ITableTreeViewPreset::GetToolTip() const
```

Явное объявление · строки 77–77

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-984466"></a>

## UE::Insights::ITableTreeViewPreset::GetSortColumn

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/Widgets/STableTreeView.h, строка 78 · prototype

```
FName UE::Insights::ITableTreeViewPreset::GetSortColumn() const
```

Явное объявление · строки 78–78

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-984467"></a>

## UE::Insights::ITableTreeViewPreset::GetSortMode

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/Widgets/STableTreeView.h, строка 79 · prototype

```
EColumnSortMode::Type UE::Insights::ITableTreeViewPreset::GetSortMode() const
```

Явное объявление · строки 79–79

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-984468"></a>

## UE::Insights::ITableTreeViewPreset::SetCurrentGroupings

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/Widgets/STableTreeView.h, строка 80 · prototype

```
void UE::Insights::ITableTreeViewPreset::SetCurrentGroupings(const TArray<TSharedPtr<FTreeNodeGrouping>> & InAvailableGroupings,TArray<TSharedPtr<FTreeNodeGrouping>> & InOutCurrentGroupings) const
```

Явное объявление · строки 80–80

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-984469"></a>

## UE::Insights::ITableTreeViewPreset::GetColumnConfigSet

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/Widgets/STableTreeView.h, строка 81 · prototype

```
void UE::Insights::ITableTreeViewPreset::GetColumnConfigSet(TArray<FTableColumnConfig> & InOutConfigSet) const
```

Явное объявление · строки 81–81

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-984470"></a>

## UE::Insights::ITableTreeViewPreset::OnAppliedToView

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/Widgets/STableTreeView.h, строка 82 · function

```
void UE::Insights::ITableTreeViewPreset::OnAppliedToView(STableTreeView & TableTreeView) const
```

AST · строки 82–82

```
82 Пустое тело функции.
```

<a id="sym-984471"></a>

## UE::Insights::FTableTaskCancellationToken::FTableTaskCancellationToken

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/Widgets/STableTreeView.h, строка 88 · function

```
UE::Insights::FTableTaskCancellationToken::FTableTaskCancellationToken()
```

AST · строки 88–90

```
89 Инициализирует — : bCancel(false)
90 Пустое тело функции.
```

<a id="sym-984472"></a>

## UE::Insights::FTableTaskCancellationToken::ShouldCancel

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/Widgets/STableTreeView.h, строка 92 · function

```
bool UE::Insights::FTableTaskCancellationToken::ShouldCancel()
```

Возвращает результат bCancel.load без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 92–92

```
92 Возвращает bCancel.load()
```

<a id="sym-984473"></a>

## UE::Insights::FTableTaskCancellationToken::Cancel

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/Widgets/STableTreeView.h, строка 93 · function

```
void UE::Insights::FTableTaskCancellationToken::Cancel()
```

Передаёт управление bCancel.store с аргументами true. Сам вызов записан как отдельная инструкция.

AST · строки 93–93

```
93 Вызывает bCancel.store(true)
```

<a id="sym-984474"></a>

## UE::Insights::STableTreeView::STableTreeView

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/Widgets/STableTreeView.h, строка 128 · prototype

```
UE_API UE::Insights::STableTreeView::STableTreeView()
```

[Разбор связанной реализации](symbols-0984.md#sym-983524)

Комментарий исходника

```
Default constructor.
```

<a id="sym-984475"></a>

## UE::Insights::STableTreeView::~STableTreeView

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/Widgets/STableTreeView.h, строка 131 · prototype

```
UE_API UE::Insights::STableTreeView::~STableTreeView()
```

[Разбор связанной реализации](symbols-0984.md#sym-983525)

Комментарий исходника

```
Virtual destructor.
```

<a id="sym-984476"></a>

## UE::Insights::STableTreeView::SLATE_BEGIN_ARGS

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/Widgets/STableTreeView.h, строка 133 · function

```
UE::Insights::STableTreeView::SLATE_BEGIN_ARGS(STableTreeView)
```

AST · строки 133–133

```
133 Пустое тело функции.
```

<a id="sym-984477"></a>

## UE::Insights::STableTreeView::SLATE_END_ARGS

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/Widgets/STableTreeView.h, строка 134 · prototype

```
UE::Insights::STableTreeView::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-984478"></a>

## UE::Insights::STableTreeView::GetInnerTreeView

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/Widgets/STableTreeView.h, строка 142 · function

```
TSharedPtr<STreeView<FTableTreeNodePtr>> UE::Insights::STableTreeView::GetInnerTreeView() const
```

AST · строки 142–142

```
142 Возвращает TreeView
```

<a id="sym-984479"></a>

## UE::Insights::STableTreeView::GetTable

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/Widgets/STableTreeView.h, строка 144 · function

```
TSharedPtr<FTable> & UE::Insights::STableTreeView::GetTable()
```

Границы Ctags · строки 144–144

```
144 Возвращает Table
```

<a id="sym-984480"></a>

## UE::Insights::STableTreeView::GetTable

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/Widgets/STableTreeView.h, строка 145 · function

```
const TSharedPtr<FTable> & UE::Insights::STableTreeView::GetTable() const
```

Границы Ctags · строки 145–145

```
145 Возвращает Table
```

<a id="sym-984481"></a>

## UE::Insights::STableTreeView::Reset

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/Widgets/STableTreeView.h, строка 147 · prototype

```
UE_API void UE::Insights::STableTreeView::Reset()
```

[Разбор связанной реализации](symbols-0984.md#sym-983665)

<a id="sym-984482"></a>

## UE::Insights::STableTreeView::RebuildColumns

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/Widgets/STableTreeView.h, строка 149 · prototype

```
UE_API void UE::Insights::STableTreeView::RebuildColumns()
```

[Разбор связанной реализации](symbols-0984.md#sym-983544)

<a id="sym-984483"></a>

## UE::Insights::STableTreeView::Tick

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/Widgets/STableTreeView.h, строка 158 · prototype

```
UE_API void UE::Insights::STableTreeView::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-0984.md#sym-983547)

Комментарий исходника

```
Ticks this widget.  Override in derived classes, but always call the parent implementation.

@param  AllottedGeometry The space allotted for this widget
@param  InCurrentTime  Current absolute real time
@param  InDeltaTime  Real time passed since last tick
```

<a id="sym-984484"></a>

## UE::Insights::STableTreeView::RebuildTree

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/Widgets/STableTreeView.h, строка 164 · prototype

```
UE_API void UE::Insights::STableTreeView::RebuildTree(bool bResync)
```

[Разбор связанной реализации](symbols-0984.md#sym-983666)

Комментарий исходника

```
Rebuilds the tree (if necessary).
@param bResync - If true, it forces a resync even if the list did not changed since last sync.
```

<a id="sym-984485"></a>

## UE::Insights::STableTreeView::GetNodeByTableRowIndex

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/Widgets/STableTreeView.h, строка 166 · prototype

```
UE_API FTableTreeNodePtr UE::Insights::STableTreeView::GetNodeByTableRowIndex(int32 RowIndex) const
```

[Разбор связанной реализации](symbols-0984.md#sym-983667)

<a id="sym-984486"></a>

## UE::Insights::STableTreeView::SelectNodeByTableRowIndex

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/Widgets/STableTreeView.h, строка 167 · prototype

```
UE_API void UE::Insights::STableTreeView::SelectNodeByTableRowIndex(int32 RowIndex)
```

[Разбор связанной реализации](symbols-0984.md#sym-983668)

<a id="sym-984487"></a>

## UE::Insights::STableTreeView::IsRunningAsyncUpdate

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/Widgets/STableTreeView.h, строка 168 · function

```
bool UE::Insights::STableTreeView::IsRunningAsyncUpdate()
```

AST · строки 168–168

```
168 Возвращает bIsUpdateRunning
```

<a id="sym-984488"></a>

## UE::Insights::STableTreeView::OnClose

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/Widgets/STableTreeView.h, строка 170 · prototype

```
UE_API void UE::Insights::STableTreeView::OnClose()
```

[Разбор связанной реализации](symbols-0984.md#sym-983675)

<a id="sym-984489"></a>

## UE::Insights::STableTreeView::OnKeyDown

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/Widgets/STableTreeView.h, строка 172 · prototype

```
UE_API FReply UE::Insights::STableTreeView::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

[Разбор связанной реализации](symbols-0984.md#sym-983680)

<a id="sym-984490"></a>

## UE::Insights::STableTreeView::IsRunning

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/Widgets/STableTreeView.h, строка 177 · function

```
bool UE::Insights::STableTreeView::IsRunning() const
```

AST · строки 177–177

```
177 Возвращает bIsUpdateRunning
```

<a id="sym-984491"></a>

## UE::Insights::STableTreeView::GetAllOperationsDuration

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/Widgets/STableTreeView.h, строка 179 · prototype

```
UE_API double UE::Insights::STableTreeView::GetAllOperationsDuration()
```

[Разбор связанной реализации](symbols-0984.md#sym-983677)

<a id="sym-984492"></a>

## UE::Insights::STableTreeView::GetCurrentOperationDuration

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/Widgets/STableTreeView.h, строка 180 · function

```
double UE::Insights::STableTreeView::GetCurrentOperationDuration()
```

AST · строки 180–180

```
180 Возвращает 0.0
```

<a id="sym-984493"></a>

## UE::Insights::STableTreeView::GetOperationCount

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/Widgets/STableTreeView.h, строка 181 · function

```
uint32 UE::Insights::STableTreeView::GetOperationCount() const
```

AST · строки 181–181

```
181 Возвращает 1
```

<a id="sym-984494"></a>

## UE::Insights::STableTreeView::GetCurrentOperationName

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/Widgets/STableTreeView.h, строка 182 · prototype

```
UE_API FText UE::Insights::STableTreeView::GetCurrentOperationName() const
```

[Разбор связанной реализации](symbols-0984.md#sym-983676)

<a id="sym-984495"></a>

## UE::Insights::STableTreeView::SetLogListingName

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/Widgets/STableTreeView.h, строка 187 · function

```
void UE::Insights::STableTreeView::SetLogListingName(const FName & InLogListingName)
```

Выполняет присваивание LogListingName из InLogListingName. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 187–187

```
187 Записывает в LogListingName значение InLogListingName
```

<a id="sym-984496"></a>

## UE::Insights::STableTreeView::GetLogListingName

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/Widgets/STableTreeView.h, строка 188 · function

```
const FName & UE::Insights::STableTreeView::GetLogListingName()
```

Границы Ctags · строки 188–188

```
188 Возвращает LogListingName
```

<a id="sym-984497"></a>

## UE::Insights::STableTreeView::GetTableRowNodes

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/Widgets/STableTreeView.h, строка 191 · function

```
const TArray<FTableTreeNodePtr> & UE::Insights::STableTreeView::GetTableRowNodes() const
```

Границы Ctags · строки 191–191

```
191 Возвращает TableRowNodes
```

<a id="sym-984498"></a>

## UE::Insights::STableTreeView::GetAvailableGroupings

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/Widgets/STableTreeView.h, строка 194 · function

```
const TArray<TSharedPtr<FTreeNodeGrouping>> & UE::Insights::STableTreeView::GetAvailableGroupings() const
```

Границы Ctags · строки 194–194

```
194 Возвращает AvailableGroupings
```

<a id="sym-984499"></a>

## UE::Insights::STableTreeView::SetCurrentGroupings

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/Widgets/STableTreeView.h, строка 197 · prototype

```
UE_API void UE::Insights::STableTreeView::SetCurrentGroupings(TArray<TSharedPtr<FTreeNodeGrouping>> & InCurrentGroupings)
```

[Разбор связанной реализации](symbols-0984.md#sym-983526)

Комментарий исходника

```
Sets the current groupings.
```

<a id="sym-984500"></a>

## UE::Insights::STableTreeView::InitCommandList

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/Widgets/STableTreeView.h, строка 200 · prototype

```
UE_API void UE::Insights::STableTreeView::InitCommandList()
```

[Разбор связанной реализации](symbols-0984.md#sym-983527)

<a id="sym-984501"></a>

## UE::Insights::STableTreeView::ConstructWidget

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/Widgets/STableTreeView.h, строка 202 · prototype

```
UE_API void UE::Insights::STableTreeView::ConstructWidget(TSharedPtr<FTable> InTablePtr)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 220](symbols-0984.md#sym-983528)

<a id="sym-984502"></a>

## UE::Insights::STableTreeView::ConstructFilterToolbar

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/Widgets/STableTreeView.h, строка 203 · prototype

```
UE_API TSharedPtr<SWidget> UE::Insights::STableTreeView::ConstructFilterToolbar()
```

Реализация для этой записи пока не установлена.

<a id="sym-984503"></a>

## UE::Insights::STableTreeView::ConstructHierarchyBreadcrumbTrail

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/Widgets/STableTreeView.h, строка 204 · prototype

```
UE_API TSharedRef<SWidget> UE::Insights::STableTreeView::ConstructHierarchyBreadcrumbTrail()
```

Реализация для этой записи пока не установлена.

<a id="sym-984504"></a>

## UE::Insights::STableTreeView::ConstructToolbar

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/Widgets/STableTreeView.h, строка 205 · function

```
TSharedPtr<SWidget> UE::Insights::STableTreeView::ConstructToolbar()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 205–205

```
205 Возвращает nullptr
```

<a id="sym-984505"></a>

## UE::Insights::STableTreeView::ConstructExtraToolbar

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/Widgets/STableTreeView.h, строка 206 · function

```
TSharedPtr<SWidget> UE::Insights::STableTreeView::ConstructExtraToolbar()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 206–206

```
206 Возвращает nullptr
```

<a id="sym-984506"></a>

## UE::Insights::STableTreeView::ConstructFooter

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/Widgets/STableTreeView.h, строка 207 · function

```
TSharedPtr<SWidget> UE::Insights::STableTreeView::ConstructFooter()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 207–207

```
207 Возвращает nullptr
```

<a id="sym-984507"></a>

## UE::Insights::STableTreeView::ConstructHeaderArea

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/Widgets/STableTreeView.h, строка 208 · prototype

```
UE_API void UE::Insights::STableTreeView::ConstructHeaderArea(TSharedRef<SVerticalBox> InHostBox)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 238](symbols-0984.md#sym-983529)

<a id="sym-984508"></a>

## UE::Insights::STableTreeView::ConstructFooterArea

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/Widgets/STableTreeView.h, строка 209 · prototype

```
UE_API void UE::Insights::STableTreeView::ConstructFooterArea(TSharedRef<SVerticalBox> InHostBox)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 330](symbols-0984.md#sym-983529)

<a id="sym-984509"></a>

## UE::Insights::STableTreeView::UpdateTree

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/Widgets/STableTreeView.h, строка 211 · prototype

```
UE_API void UE::Insights::STableTreeView::UpdateTree()
```

[Разбор связанной реализации](symbols-0984.md#sym-983548)

<a id="sym-984510"></a>

## UE::Insights::STableTreeView::TreeView_GetMenuContent

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/Widgets/STableTreeView.h, строка 216 · prototype

```
UE_API TSharedPtr<SWidget> UE::Insights::STableTreeView::TreeView_GetMenuContent()
```

Реализация для этой записи пока не установлена.

<a id="sym-984511"></a>

## UE::Insights::STableTreeView::TreeView_BuildSortByMenu

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/Widgets/STableTreeView.h, строка 217 · prototype

```
UE_API void UE::Insights::STableTreeView::TreeView_BuildSortByMenu(FMenuBuilder & MenuBuilder)
```

[Разбор связанной реализации](symbols-0984.md#sym-983540)

<a id="sym-984512"></a>

## UE::Insights::STableTreeView::TreeView_BuildViewColumnMenu

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/Widgets/STableTreeView.h, строка 218 · prototype

```
UE_API void UE::Insights::STableTreeView::TreeView_BuildViewColumnMenu(FMenuBuilder & MenuBuilder)
```

[Разбор связанной реализации](symbols-0984.md#sym-983541)

<a id="sym-984513"></a>

## UE::Insights::STableTreeView::TreeView_BuildExportMenu

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/Widgets/STableTreeView.h, строка 219 · prototype

```
UE_API void UE::Insights::STableTreeView::TreeView_BuildExportMenu(FMenuBuilder & MenuBuilder)
```

[Разбор связанной реализации](symbols-0984.md#sym-983542)

<a id="sym-984514"></a>

## UE::Insights::STableTreeView::ContextMenu_CopySelectedToClipboard_CanExecute

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/Widgets/STableTreeView.h, строка 221 · prototype

```
UE_API bool UE::Insights::STableTreeView::ContextMenu_CopySelectedToClipboard_CanExecute() const
```

[Разбор связанной реализации](symbols-0984.md#sym-983681)

<a id="sym-984515"></a>

## UE::Insights::STableTreeView::ContextMenu_CopySelectedToClipboard_Execute

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/Widgets/STableTreeView.h, строка 222 · prototype

```
UE_API void UE::Insights::STableTreeView::ContextMenu_CopySelectedToClipboard_Execute()
```

[Разбор связанной реализации](symbols-0984.md#sym-983682)

<a id="sym-984516"></a>

## UE::Insights::STableTreeView::ContextMenu_CopyColumnToClipboard_CanExecute

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/Widgets/STableTreeView.h, строка 223 · prototype

```
UE_API bool UE::Insights::STableTreeView::ContextMenu_CopyColumnToClipboard_CanExecute() const
```

[Разбор связанной реализации](symbols-0984.md#sym-983683)

<a id="sym-984517"></a>

## UE::Insights::STableTreeView::ContextMenu_CopyColumnToClipboard_Execute

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/Widgets/STableTreeView.h, строка 224 · prototype

```
UE_API void UE::Insights::STableTreeView::ContextMenu_CopyColumnToClipboard_Execute()
```

[Разбор связанной реализации](symbols-0984.md#sym-983684)

<a id="sym-984518"></a>

## UE::Insights::STableTreeView::ContextMenu_CopyColumnTooltipToClipboard_CanExecute

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/Widgets/STableTreeView.h, строка 225 · prototype

```
UE_API bool UE::Insights::STableTreeView::ContextMenu_CopyColumnTooltipToClipboard_CanExecute() const
```

[Разбор связанной реализации](symbols-0984.md#sym-983685)

<a id="sym-984519"></a>

## UE::Insights::STableTreeView::ContextMenu_CopyColumnTooltipToClipboard_Execute

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/Widgets/STableTreeView.h, строка 226 · prototype

```
UE_API void UE::Insights::STableTreeView::ContextMenu_CopyColumnTooltipToClipboard_Execute()
```

[Разбор связанной реализации](symbols-0984.md#sym-983686)

<a id="sym-984520"></a>

## UE::Insights::STableTreeView::ContextMenu_ExpandSubtree_CanExecute

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/Widgets/STableTreeView.h, строка 227 · prototype

```
UE_API bool UE::Insights::STableTreeView::ContextMenu_ExpandSubtree_CanExecute() const
```

[Разбор связанной реализации](symbols-0984.md#sym-983687)

<a id="sym-984521"></a>

## UE::Insights::STableTreeView::ContextMenu_ExpandSubtree_Execute

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/Widgets/STableTreeView.h, строка 228 · prototype

```
UE_API void UE::Insights::STableTreeView::ContextMenu_ExpandSubtree_Execute()
```

[Разбор связанной реализации](symbols-0984.md#sym-983688)

<a id="sym-984522"></a>

## UE::Insights::STableTreeView::ContextMenu_ExpandCriticalPath_CanExecute

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/Widgets/STableTreeView.h, строка 229 · prototype

```
UE_API bool UE::Insights::STableTreeView::ContextMenu_ExpandCriticalPath_CanExecute() const
```

[Разбор связанной реализации](symbols-0984.md#sym-983691)

<a id="sym-984523"></a>

## UE::Insights::STableTreeView::ContextMenu_ExpandCriticalPath_Execute

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/Widgets/STableTreeView.h, строка 230 · prototype

```
UE_API void UE::Insights::STableTreeView::ContextMenu_ExpandCriticalPath_Execute()
```

[Разбор связанной реализации](symbols-0984.md#sym-983692)

<a id="sym-984524"></a>

## UE::Insights::STableTreeView::ContextMenu_CollapseSubtree_CanExecute

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/Widgets/STableTreeView.h, строка 231 · prototype

```
UE_API bool UE::Insights::STableTreeView::ContextMenu_CollapseSubtree_CanExecute() const
```

[Разбор связанной реализации](symbols-0984.md#sym-983689)

<a id="sym-984525"></a>

## UE::Insights::STableTreeView::ContextMenu_CollapseSubtree_Execute

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/Widgets/STableTreeView.h, строка 232 · prototype

```
UE_API void UE::Insights::STableTreeView::ContextMenu_CollapseSubtree_Execute()
```

[Разбор связанной реализации](symbols-0984.md#sym-983690)

<a id="sym-984526"></a>

## UE::Insights::STableTreeView::ContextMenu_ExportToFile_CanExecute

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/Widgets/STableTreeView.h, строка 233 · prototype

```
UE_API bool UE::Insights::STableTreeView::ContextMenu_ExportToFile_CanExecute() const
```

[Разбор связанной реализации](symbols-0984.md#sym-983693)

<a id="sym-984527"></a>

## UE::Insights::STableTreeView::ContextMenu_ExportToFile_Execute

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/Widgets/STableTreeView.h, строка 234 · prototype

```
UE_API void UE::Insights::STableTreeView::ContextMenu_ExportToFile_Execute(bool bInExportCollapsed,bool InExportLeafs)
```

[Разбор связанной реализации](symbols-0984.md#sym-983694)

<a id="sym-984528"></a>

## UE::Insights::STableTreeView::InitializeAndShowHeaderColumns

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/Widgets/STableTreeView.h, строка 239 · prototype

```
UE_API void UE::Insights::STableTreeView::InitializeAndShowHeaderColumns()
```

[Разбор связанной реализации](symbols-0984.md#sym-983543)

<a id="sym-984529"></a>

## UE::Insights::STableTreeView::GetColumnHeaderText

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/Widgets/STableTreeView.h, строка 241 · prototype

```
UE_API FText UE::Insights::STableTreeView::GetColumnHeaderText(const FName ColumnId) const
```

[Разбор связанной реализации](symbols-0984.md#sym-983545)

<a id="sym-984530"></a>

## UE::Insights::STableTreeView::TreeViewHeaderRow_GenerateColumnMenu

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/Widgets/STableTreeView.h, строка 243 · prototype

```
UE_API TSharedRef<SWidget> UE::Insights::STableTreeView::TreeViewHeaderRow_GenerateColumnMenu(const FTableColumn & Column)
```

[Разбор связанной реализации](symbols-0984.md#sym-983546)

<a id="sym-984531"></a>

## UE::Insights::STableTreeView::TreeView_Refresh

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/Widgets/STableTreeView.h, строка 248 · prototype

```
UE_API void UE::Insights::STableTreeView::TreeView_Refresh()
```

[Разбор связанной реализации](symbols-0984.md#sym-983573)

<a id="sym-984532"></a>

## UE::Insights::STableTreeView::TreeView_OnGetChildren

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/Widgets/STableTreeView.h, строка 255 · prototype

```
UE_API void UE::Insights::STableTreeView::TreeView_OnGetChildren(FTableTreeNodePtr InParent,TArray<FTableTreeNodePtr> & OutChildren)
```

[Разбор связанной реализации](symbols-0984.md#sym-983576)

Комментарий исходника

```
Called by STreeView to retrieves the children for the specified parent item.
@param InParent    - The parent node to retrieve the children from.
@param OutChildren - List of children for the parent node.
```

<a id="sym-984533"></a>

## UE::Insights::STableTreeView::TreeView_OnSelectionChanged

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/Widgets/STableTreeView.h, строка 258 · prototype

```
UE_API void UE::Insights::STableTreeView::TreeView_OnSelectionChanged(FTableTreeNodePtr SelectedItem,ESelectInfo::Type SelectInfo)
```

[Разбор связанной реализации](symbols-0984.md#sym-983574)

Комментарий исходника

```
Called by STreeView when selection has changed.
```

<a id="sym-984534"></a>

## UE::Insights::STableTreeView::TreeView_OnExpansionChanged

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/Widgets/STableTreeView.h, строка 261 · prototype

```
UE_API void UE::Insights::STableTreeView::TreeView_OnExpansionChanged(FTableTreeNodePtr TreeNode,bool bShouldBeExpanded)
```

[Разбор связанной реализации](symbols-0984.md#sym-983575)

Комментарий исходника

```
Called by STreeView when a tree node is expanded or collapsed.
```

<a id="sym-984535"></a>

## UE::Insights::STableTreeView::TreeView_OnMouseButtonDoubleClick

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/Widgets/STableTreeView.h, строка 264 · prototype

```
UE_API void UE::Insights::STableTreeView::TreeView_OnMouseButtonDoubleClick(FTableTreeNodePtr TreeNode)
```

[Разбор связанной реализации](symbols-0984.md#sym-983577)

Комментарий исходника

```
Called by STreeView when a tree item is double clicked.
```

<a id="sym-984536"></a>

## UE::Insights::STableTreeView::TreeView_OnGenerateRow

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/Widgets/STableTreeView.h, строка 270 · prototype

```
UE_API TSharedRef<ITableRow> UE::Insights::STableTreeView::TreeView_OnGenerateRow(FTableTreeNodePtr TreeNode,const TSharedRef<STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-0984.md#sym-983578)

Комментарий исходника

```
Called by STreeView to generate a table row for the specified item.
```

<a id="sym-984537"></a>

## UE::Insights::STableTreeView::TableRow_ShouldBeEnabled

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/Widgets/STableTreeView.h, строка 272 · prototype

```
UE_API bool UE::Insights::STableTreeView::TableRow_ShouldBeEnabled(FTableTreeNodePtr NodePtr) const
```

[Разбор связанной реализации](symbols-0984.md#sym-983579)

<a id="sym-984538"></a>

## UE::Insights::STableTreeView::TableRow_SetHoveredCell

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/Widgets/STableTreeView.h, строка 274 · prototype

```
UE_API void UE::Insights::STableTreeView::TableRow_SetHoveredCell(TSharedPtr<FTable> TablePtr,TSharedPtr<FTableColumn> ColumnPtr,FTableTreeNodePtr NodePtr)
```

[Разбор связанной реализации](symbols-0984.md#sym-983580)

<a id="sym-984539"></a>

## UE::Insights::STableTreeView::TableRow_GetColumnOutlineHAlignment

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/Widgets/STableTreeView.h, строка 275 · prototype

```
UE_API EHorizontalAlignment UE::Insights::STableTreeView::TableRow_GetColumnOutlineHAlignment(const FName ColumnId) const
```

[Разбор связанной реализации](symbols-0984.md#sym-983581)

<a id="sym-984540"></a>

## UE::Insights::STableTreeView::TableRow_GetHighlightText

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/Widgets/STableTreeView.h, строка 277 · prototype

```
UE_API FText UE::Insights::STableTreeView::TableRow_GetHighlightText() const
```

[Разбор связанной реализации](symbols-0984.md#sym-983582)

<a id="sym-984541"></a>

## UE::Insights::STableTreeView::InitNodeFiltering

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/Widgets/STableTreeView.h, строка 282 · prototype

```
UE_API void UE::Insights::STableTreeView::InitNodeFiltering()
```

[Разбор связанной реализации](symbols-0984.md#sym-983549)

<a id="sym-984542"></a>

## UE::Insights::STableTreeView::OnNodeFilteringChanged

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/Widgets/STableTreeView.h, строка 284 · prototype

```
UE_API void UE::Insights::STableTreeView::OnNodeFilteringChanged()
```

[Разбор связанной реализации](symbols-0984.md#sym-983550)

<a id="sym-984543"></a>

## UE::Insights::STableTreeView::ScheduleNodeFilteringAsyncOperationIfNeeded

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/Widgets/STableTreeView.h, строка 285 · prototype

```
UE_API bool UE::Insights::STableTreeView::ScheduleNodeFilteringAsyncOperationIfNeeded()
```

[Разбор связанной реализации](symbols-0984.md#sym-983551)

<a id="sym-984544"></a>

## UE::Insights::STableTreeView::ScheduleNodeFilteringAsyncOperation

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/Widgets/STableTreeView.h, строка 286 · prototype

```
UE_API void UE::Insights::STableTreeView::ScheduleNodeFilteringAsyncOperation()
```

[Разбор связанной реализации](symbols-0984.md#sym-983552)

<a id="sym-984545"></a>

## UE::Insights::STableTreeView::StartNodeFilteringTask

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/Widgets/STableTreeView.h, строка 287 · prototype

```
UE_API FGraphEventRef UE::Insights::STableTreeView::StartNodeFilteringTask(FGraphEventRef Prerequisite=nullptr)
```

[Разбор связанной реализации](symbols-0984.md#sym-983553)

<a id="sym-984546"></a>

## UE::Insights::STableTreeView::ApplyNodeFiltering

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/Widgets/STableTreeView.h, строка 289 · prototype

```
UE_API void UE::Insights::STableTreeView::ApplyNodeFiltering()
```

[Разбор связанной реализации](symbols-0984.md#sym-983554)

<a id="sym-984547"></a>

## UE::Insights::STableTreeView::HasCustomNodeFilter

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/Widgets/STableTreeView.h, строка 291 · function

```
bool UE::Insights::STableTreeView::HasCustomNodeFilter() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 291–291

```
291 Возвращает false
```

<a id="sym-984548"></a>

## UE::Insights::STableTreeView::FilterNodeCustom

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/Widgets/STableTreeView.h, строка 292 · function

```
bool UE::Insights::STableTreeView::FilterNodeCustom(const FTableTreeNode & InNode) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 292–292

```
292 Возвращает true
```

<a id="sym-984549"></a>

## UE::Insights::STableTreeView::FilterNode

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/Widgets/STableTreeView.h, строка 294 · prototype

```
UE_API bool UE::Insights::STableTreeView::FilterNode(const FFilterConfigurator & InFilterConfigurator,const FTableTreeNode & InNode) const
```

[Разбор связанной реализации](symbols-0984.md#sym-983555)

<a id="sym-984550"></a>

## UE::Insights::STableTreeView::InitFilterConfigurator

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/Widgets/STableTreeView.h, строка 296 · prototype

```
UE_API void UE::Insights::STableTreeView::InitFilterConfigurator(FFilterConfigurator & InOutFilterConfigurator)
```

[Разбор связанной реализации](symbols-0984.md#sym-983556)

<a id="sym-984551"></a>

## UE::Insights::STableTreeView::UpdateFilterContext

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/Widgets/STableTreeView.h, строка 297 · prototype

```
UE_API void UE::Insights::STableTreeView::UpdateFilterContext(const FFilterConfigurator & InFilterConfigurator,const FTableTreeNode & InNode) const
```

[Разбор связанной реализации](symbols-0984.md#sym-983557)

<a id="sym-984552"></a>

## UE::Insights::STableTreeView::ConstructFilterConfiguratorButton

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/Widgets/STableTreeView.h, строка 299 · prototype

```
UE_API TSharedRef<SWidget> UE::Insights::STableTreeView::ConstructFilterConfiguratorButton()
```

Реализация для этой записи пока не установлена.

<a id="sym-984553"></a>

## UE::Insights::STableTreeView::FilterConfigurator_OnClicked

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/Widgets/STableTreeView.h, строка 300 · prototype

```
UE_API FReply UE::Insights::STableTreeView::FilterConfigurator_OnClicked()
```

Реализация для этой записи пока не установлена.

<a id="sym-984554"></a>

## UE::Insights::STableTreeView::InitHierarchyFiltering

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/Widgets/STableTreeView.h, строка 305 · prototype

```
UE_API void UE::Insights::STableTreeView::InitHierarchyFiltering()
```

[Разбор связанной реализации](symbols-0984.md#sym-983561)

<a id="sym-984555"></a>

## UE::Insights::STableTreeView::HandleItemToStringArray

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/Widgets/STableTreeView.h, строка 313 · prototype

```
UE_API void UE::Insights::STableTreeView::HandleItemToStringArray(const FTableTreeNodePtr & GroupOrStatNodePtr,TArray<FString> & OutSearchStrings)
```

[Разбор связанной реализации](symbols-0984.md#sym-983562)

Комментарий исходника

```
Populates OutSearchStrings with the strings that should be used in searching.

@param GroupOrStatNodePtr - the group and stat node to get a text description from.
@param OutSearchStrings   - an array of strings to use in searching.
```

<a id="sym-984556"></a>

## UE::Insights::STableTreeView::OnHierarchyFilteringChanged

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/Widgets/STableTreeView.h, строка 315 · prototype

```
UE_API void UE::Insights::STableTreeView::OnHierarchyFilteringChanged()
```

[Разбор связанной реализации](symbols-0984.md#sym-983563)

<a id="sym-984557"></a>

## UE::Insights::STableTreeView::ScheduleHierarchyFilteringAsyncOperationIfNeeded

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/Widgets/STableTreeView.h, строка 316 · prototype

```
UE_API bool UE::Insights::STableTreeView::ScheduleHierarchyFilteringAsyncOperationIfNeeded()
```

[Разбор связанной реализации](symbols-0984.md#sym-983564)

<a id="sym-984558"></a>

## UE::Insights::STableTreeView::ScheduleHierarchyFilteringAsyncOperation

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/Widgets/STableTreeView.h, строка 317 · prototype

```
UE_API void UE::Insights::STableTreeView::ScheduleHierarchyFilteringAsyncOperation()
```

[Разбор связанной реализации](symbols-0984.md#sym-983565)

<a id="sym-984559"></a>

## UE::Insights::STableTreeView::StartHierarchyFilteringTask

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/Widgets/STableTreeView.h, строка 318 · prototype

```
UE_API FGraphEventRef UE::Insights::STableTreeView::StartHierarchyFilteringTask(FGraphEventRef Prerequisite=nullptr)
```

[Разбор связанной реализации](symbols-0984.md#sym-983566)

<a id="sym-984560"></a>

## UE::Insights::STableTreeView::ApplyHierarchyFiltering

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/Widgets/STableTreeView.h, строка 320 · prototype

```
UE_API void UE::Insights::STableTreeView::ApplyHierarchyFiltering()
```

[Разбор связанной реализации](symbols-0984.md#sym-983567)

<a id="sym-984561"></a>

## UE::Insights::STableTreeView::ApplyEmptyHierarchyFilteringRec

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/Widgets/STableTreeView.h, строка 321 · prototype

```
UE_API void UE::Insights::STableTreeView::ApplyEmptyHierarchyFilteringRec(FTableTreeNodePtr NodePtr)
```

[Разбор связанной реализации](symbols-0984.md#sym-983568)

<a id="sym-984562"></a>

## UE::Insights::STableTreeView::ApplyHierarchyFilteringRec

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/Widgets/STableTreeView.h, строка 322 · prototype

```
UE_API bool UE::Insights::STableTreeView::ApplyHierarchyFilteringRec(FTableTreeNodePtr NodePtr)
```

[Разбор связанной реализации](symbols-0984.md#sym-983569)

<a id="sym-984563"></a>

## UE::Insights::STableTreeView::MakeSubtreeVisible

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/Widgets/STableTreeView.h, строка 325 · prototype

```
UE_API bool UE::Insights::STableTreeView::MakeSubtreeVisible(FTableTreeNodePtr NodePtr,bool bFilterIsEmpty)
```

[Разбор связанной реализации](symbols-0984.md#sym-983570)

Комментарий исходника

```
Set all the nodes belonging to a subtree as visible. Returns true if the caller node should be expanded.
```

<a id="sym-984564"></a>

## UE::Insights::STableTreeView::ConstructSearchBox

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/Widgets/STableTreeView.h, строка 327 · prototype

```
UE_API TSharedRef<SWidget> UE::Insights::STableTreeView::ConstructSearchBox()
```

Реализация для этой записи пока не установлена.

<a id="sym-984565"></a>

## UE::Insights::STableTreeView::SearchBox_OnTextChanged

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/Widgets/STableTreeView.h, строка 328 · prototype

```
UE_API void UE::Insights::STableTreeView::SearchBox_OnTextChanged(const FText & InFilterText)
```

Реализация для этой записи пока не установлена.

<a id="sym-984566"></a>

## UE::Insights::STableTreeView::CreateGroupings

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/Widgets/STableTreeView.h, строка 333 · prototype

```
UE_API void UE::Insights::STableTreeView::CreateGroupings()
```

[Разбор связанной реализации](symbols-0984.md#sym-983590)

<a id="sym-984567"></a>

## UE::Insights::STableTreeView::InternalCreateGroupings

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/Widgets/STableTreeView.h, строка 334 · prototype

```
UE_API void UE::Insights::STableTreeView::InternalCreateGroupings()
```

[Разбор связанной реализации](symbols-0984.md#sym-983591)

<a id="sym-984568"></a>

## UE::Insights::STableTreeView::OnGroupingChanged

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/Widgets/STableTreeView.h, строка 336 · prototype

```
UE_API void UE::Insights::STableTreeView::OnGroupingChanged()
```

[Разбор связанной реализации](symbols-0984.md#sym-983583)

<a id="sym-984569"></a>

## UE::Insights::STableTreeView::ScheduleGroupingAsyncOperationIfNeeded

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/Widgets/STableTreeView.h, строка 337 · prototype

```
UE_API bool UE::Insights::STableTreeView::ScheduleGroupingAsyncOperationIfNeeded()
```

[Разбор связанной реализации](symbols-0984.md#sym-983584)

<a id="sym-984570"></a>

## UE::Insights::STableTreeView::ScheduleGroupingAsyncOperation

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/Widgets/STableTreeView.h, строка 338 · prototype

```
UE_API void UE::Insights::STableTreeView::ScheduleGroupingAsyncOperation()
```

[Разбор связанной реализации](symbols-0984.md#sym-983585)

<a id="sym-984571"></a>

## UE::Insights::STableTreeView::StartGroupingTask

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/Widgets/STableTreeView.h, строка 339 · prototype

```
UE_API FGraphEventRef UE::Insights::STableTreeView::StartGroupingTask(FGraphEventRef Prerequisite=nullptr)
```

[Разбор связанной реализации](symbols-0984.md#sym-983586)

<a id="sym-984572"></a>

## UE::Insights::STableTreeView::ApplyGrouping

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/Widgets/STableTreeView.h, строка 340 · prototype

```
UE_API void UE::Insights::STableTreeView::ApplyGrouping()
```

[Разбор связанной реализации](symbols-0984.md#sym-983587)

<a id="sym-984573"></a>

## UE::Insights::STableTreeView::CreateGroups

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/Widgets/STableTreeView.h, строка 341 · prototype

```
UE_API void UE::Insights::STableTreeView::CreateGroups(const TArray<TSharedPtr<FTreeNodeGrouping>> & Groupings)
```

[Разбор связанной реализации](symbols-0984.md#sym-983588)

<a id="sym-984574"></a>

## UE::Insights::STableTreeView::GroupNodesRec

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/Widgets/STableTreeView.h, строка 342 · prototype

```
UE_API void UE::Insights::STableTreeView::GroupNodesRec(const TArray<FTableTreeNodePtr> & Nodes,FTableTreeNode & ParentGroup,int32 GroupingDepth,const TArray<TSharedPtr<FTreeNodeGrouping>> & Groupings)
```

[Разбор связанной реализации](symbols-0984.md#sym-983589)

<a id="sym-984575"></a>

## UE::Insights::STableTreeView::RebuildGroupingCrumbs

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/Widgets/STableTreeView.h, строка 344 · prototype

```
UE_API void UE::Insights::STableTreeView::RebuildGroupingCrumbs()
```

[Разбор связанной реализации](symbols-0984.md#sym-983594)

<a id="sym-984576"></a>

## UE::Insights::STableTreeView::GetGroupingCrumbButtonContent

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/Widgets/STableTreeView.h, строка 345 · prototype

```
UE_API TSharedRef<SWidget> UE::Insights::STableTreeView::GetGroupingCrumbButtonContent(const TSharedPtr<FTreeNodeGrouping> & CrumbGrouping,const FTextBlockStyle * InTextStyle)
```

[Разбор связанной реализации](symbols-0984.md#sym-983604)

<a id="sym-984577"></a>

## UE::Insights::STableTreeView::OnGroupingCrumbClicked

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/Widgets/STableTreeView.h, строка 346 · prototype

```
UE_API void UE::Insights::STableTreeView::OnGroupingCrumbClicked(const TSharedPtr<FTreeNodeGrouping> & InEntry)
```

[Разбор связанной реализации](symbols-0984.md#sym-983596)

<a id="sym-984578"></a>

## UE::Insights::STableTreeView::CreateGroupingMenuWidget

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/Widgets/STableTreeView.h, строка 347 · prototype

```
UE_API TSharedRef<SWidget> UE::Insights::STableTreeView::CreateGroupingMenuWidget(const FTreeNodeGrouping & Grouping) const
```

[Разбор связанной реализации](symbols-0984.md#sym-983597)

<a id="sym-984579"></a>

## UE::Insights::STableTreeView::AddGroupingMenuEntries

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/Widgets/STableTreeView.h, строка 348 · prototype

```
UE_API void UE::Insights::STableTreeView::AddGroupingMenuEntries(FMenuBuilder & MenuBuilder,EGroupingMenuType MenuType,const TSharedPtr<FTreeNodeGrouping> CrumbGrouping,TFunction<bool (const FTreeNodeGrouping &)> FilterFunc)
```

[Разбор связанной реализации](symbols-0984.md#sym-983598)

<a id="sym-984580"></a>

## UE::Insights::STableTreeView::BuildGroupingSubMenu

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/Widgets/STableTreeView.h, строка 349 · prototype

```
UE_API void UE::Insights::STableTreeView::BuildGroupingSubMenu(FMenuBuilder & MenuBuilder,EGroupingMenuType MenuType,const TSharedPtr<FTreeNodeGrouping> CrumbGrouping)
```

[Разбор связанной реализации](symbols-0984.md#sym-983599)

<a id="sym-984581"></a>

## UE::Insights::STableTreeView::GetGroupingCrumbMenuContent

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/Widgets/STableTreeView.h, строка 350 · prototype

```
UE_API TSharedRef<SWidget> UE::Insights::STableTreeView::GetGroupingCrumbMenuContent(const TSharedPtr<FTreeNodeGrouping> & CrumbGrouping)
```

[Разбор связанной реализации](symbols-0984.md#sym-983605)

<a id="sym-984582"></a>

## UE::Insights::STableTreeView::PreChangeGroupings

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/Widgets/STableTreeView.h, строка 352 · prototype

```
UE_API void UE::Insights::STableTreeView::PreChangeGroupings()
```

[Разбор связанной реализации](symbols-0984.md#sym-983592)

<a id="sym-984583"></a>

## UE::Insights::STableTreeView::PostChangeGroupings

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/Widgets/STableTreeView.h, строка 353 · prototype

```
UE_API void UE::Insights::STableTreeView::PostChangeGroupings()
```

[Разбор связанной реализации](symbols-0984.md#sym-983593)

<a id="sym-984584"></a>

## UE::Insights::STableTreeView::GetGroupingDepth

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/Widgets/STableTreeView.h, строка 354 · prototype

```
UE_API int32 UE::Insights::STableTreeView::GetGroupingDepth(const TSharedPtr<FTreeNodeGrouping> & Grouping) const
```

[Разбор связанной реализации](symbols-0984.md#sym-983595)

<a id="sym-984585"></a>

## UE::Insights::STableTreeView::GroupingCrumbMenu_Reset_Execute

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/Widgets/STableTreeView.h, строка 356 · prototype

```
UE_API void UE::Insights::STableTreeView::GroupingCrumbMenu_Reset_Execute()
```

[Разбор связанной реализации](symbols-0984.md#sym-983607)

<a id="sym-984586"></a>

## UE::Insights::STableTreeView::GroupingCrumbMenu_Remove_Execute

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/Widgets/STableTreeView.h, строка 357 · prototype

```
UE_API void UE::Insights::STableTreeView::GroupingCrumbMenu_Remove_Execute(const TSharedPtr<FTreeNodeGrouping> Grouping)
```

[Разбор связанной реализации](symbols-0984.md#sym-983608)

<a id="sym-984587"></a>

## UE::Insights::STableTreeView::GroupingCrumbMenu_MoveLeft_Execute

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/Widgets/STableTreeView.h, строка 358 · prototype

```
UE_API void UE::Insights::STableTreeView::GroupingCrumbMenu_MoveLeft_Execute(const TSharedPtr<FTreeNodeGrouping> Grouping)
```

[Разбор связанной реализации](symbols-0984.md#sym-983609)

<a id="sym-984588"></a>

## UE::Insights::STableTreeView::GroupingCrumbMenu_MoveRight_Execute

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/Widgets/STableTreeView.h, строка 359 · prototype

```
UE_API void UE::Insights::STableTreeView::GroupingCrumbMenu_MoveRight_Execute(const TSharedPtr<FTreeNodeGrouping> Grouping)
```

[Разбор связанной реализации](symbols-0984.md#sym-983610)

<a id="sym-984589"></a>

## UE::Insights::STableTreeView::GroupingCrumbMenu_Change_Execute

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/Widgets/STableTreeView.h, строка 360 · prototype

```
UE_API void UE::Insights::STableTreeView::GroupingCrumbMenu_Change_Execute(const TSharedPtr<FTreeNodeGrouping> OldGrouping,const TSharedPtr<FTreeNodeGrouping> NewGrouping)
```

[Разбор связанной реализации](symbols-0984.md#sym-983611)

<a id="sym-984590"></a>

## UE::Insights::STableTreeView::GroupingCrumbMenu_Change_CanExecute

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/Widgets/STableTreeView.h, строка 361 · prototype

```
UE_API bool UE::Insights::STableTreeView::GroupingCrumbMenu_Change_CanExecute(const TSharedPtr<FTreeNodeGrouping> OldGrouping,const TSharedPtr<FTreeNodeGrouping> NewGrouping) const
```

[Разбор связанной реализации](symbols-0984.md#sym-983612)

<a id="sym-984591"></a>

## UE::Insights::STableTreeView::GroupingCrumbMenu_Add_Execute

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/Widgets/STableTreeView.h, строка 362 · prototype

```
UE_API void UE::Insights::STableTreeView::GroupingCrumbMenu_Add_Execute(const TSharedPtr<FTreeNodeGrouping> Grouping,const TSharedPtr<FTreeNodeGrouping> AfterGrouping)
```

[Разбор связанной реализации](symbols-0984.md#sym-983613)

<a id="sym-984592"></a>

## UE::Insights::STableTreeView::GroupingCrumbMenu_Add_CanExecute

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/Widgets/STableTreeView.h, строка 363 · prototype

```
UE_API bool UE::Insights::STableTreeView::GroupingCrumbMenu_Add_CanExecute(const TSharedPtr<FTreeNodeGrouping> Grouping,const TSharedPtr<FTreeNodeGrouping> AfterGrouping) const
```

[Разбор связанной реализации](symbols-0984.md#sym-983614)

<a id="sym-984593"></a>

## UE::Insights::STableTreeView::UpdateCStringSameValueAggregationSingleNode

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/Widgets/STableTreeView.h, строка 368 · prototype

```
UE_API void UE::Insights::STableTreeView::UpdateCStringSameValueAggregationSingleNode(const FTableColumn & InColumn,FTableTreeNode & GroupNode)
```

[Разбор связанной реализации](symbols-0984.md#sym-983615)

<a id="sym-984594"></a>

## UE::Insights::STableTreeView::UpdateCStringSameValueAggregationRec

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/Widgets/STableTreeView.h, строка 369 · prototype

```
UE_API void UE::Insights::STableTreeView::UpdateCStringSameValueAggregationRec(const FTableColumn & InColumn,FTableTreeNode & GroupNode)
```

[Разбор связанной реализации](symbols-0984.md#sym-983616)

<a id="sym-984595"></a>

## UE::Insights::STableTreeView::UpdateAggregation

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/Widgets/STableTreeView.h, строка 372 · prototype

```
void UE::Insights::STableTreeView::UpdateAggregation(const FTableColumn & InColumn,FTableTreeNode & InOutGroupNode,const T InitialAggregatedValue,TFunctionRef<T (T,const FTableCellValue &)> ValueGetterFunc)
```

[Разбор связанной реализации](symbols-0984.md#sym-983617)

<a id="sym-984596"></a>

## UE::Insights::STableTreeView::UpdateAggregatedValues

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/Widgets/STableTreeView.h, строка 375 · prototype

```
void UE::Insights::STableTreeView::UpdateAggregatedValues(TSharedPtr<FTable> InTable,FTableTreeNode & InOutGroupNode)
```

[Разбор связанной реализации](symbols-0984.md#sym-983618)

<a id="sym-984597"></a>

## UE::Insights::STableTreeView::UpdateAggregatedValuesSingleNode

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/Widgets/STableTreeView.h, строка 377 · prototype

```
UE_API void UE::Insights::STableTreeView::UpdateAggregatedValuesSingleNode(FTableTreeNode & GroupNode)
```

[Разбор связанной реализации](symbols-0984.md#sym-983625)

<a id="sym-984598"></a>

## UE::Insights::STableTreeView::UpdateAggregatedValuesRec

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/Widgets/STableTreeView.h, строка 378 · prototype

```
UE_API void UE::Insights::STableTreeView::UpdateAggregatedValuesRec(FTableTreeNode & GroupNode)
```

[Разбор связанной реализации](symbols-0984.md#sym-983626)

<a id="sym-984599"></a>

## UE::Insights::STableTreeView::GetDefaultColumnSortMode

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/Widgets/STableTreeView.h, строка 383 · prototype

```
UE_API const EColumnSortMode::Type UE::Insights::STableTreeView::GetDefaultColumnSortMode()
```

[Разбор связанной реализации](symbols-0984.md#sym-983627)

<a id="sym-984600"></a>

## UE::Insights::STableTreeView::GetDefaultColumnBeingSorted

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/Widgets/STableTreeView.h, строка 384 · prototype

```
UE_API const FName UE::Insights::STableTreeView::GetDefaultColumnBeingSorted()
```

[Разбор связанной реализации](symbols-0984.md#sym-983628)

<a id="sym-984601"></a>

## UE::Insights::STableTreeView::CreateSortings

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/Widgets/STableTreeView.h, строка 386 · prototype

```
UE_API void UE::Insights::STableTreeView::CreateSortings()
```

[Разбор связанной реализации](symbols-0984.md#sym-983629)

<a id="sym-984602"></a>

## UE::Insights::STableTreeView::UpdateCurrentSortingByColumn

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/Widgets/STableTreeView.h, строка 387 · prototype

```
UE_API void UE::Insights::STableTreeView::UpdateCurrentSortingByColumn()
```

[Разбор связанной реализации](symbols-0984.md#sym-983630)

<a id="sym-984603"></a>

## UE::Insights::STableTreeView::OnSortingChanged

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/Widgets/STableTreeView.h, строка 389 · prototype

```
UE_API void UE::Insights::STableTreeView::OnSortingChanged()
```

[Разбор связанной реализации](symbols-0984.md#sym-983631)

<a id="sym-984604"></a>

## UE::Insights::STableTreeView::ScheduleSortingAsyncOperationIfNeeded

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/Widgets/STableTreeView.h, строка 390 · prototype

```
UE_API bool UE::Insights::STableTreeView::ScheduleSortingAsyncOperationIfNeeded()
```

[Разбор связанной реализации](symbols-0984.md#sym-983632)

<a id="sym-984605"></a>

## UE::Insights::STableTreeView::ScheduleSortingAsyncOperation

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/Widgets/STableTreeView.h, строка 391 · prototype

```
UE_API void UE::Insights::STableTreeView::ScheduleSortingAsyncOperation()
```

[Разбор связанной реализации](symbols-0984.md#sym-983633)

<a id="sym-984606"></a>

## UE::Insights::STableTreeView::StartSortingTask

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/Widgets/STableTreeView.h, строка 392 · prototype

```
UE_API FGraphEventRef UE::Insights::STableTreeView::StartSortingTask(FGraphEventRef Prerequisite=nullptr)
```

[Разбор связанной реализации](symbols-0984.md#sym-983634)

<a id="sym-984607"></a>

## UE::Insights::STableTreeView::ApplySorting

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/Widgets/STableTreeView.h, строка 393 · prototype

```
UE_API void UE::Insights::STableTreeView::ApplySorting()
```

[Разбор связанной реализации](symbols-0984.md#sym-983635)

<a id="sym-984608"></a>

## UE::Insights::STableTreeView::SortTreeNodes

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/Widgets/STableTreeView.h, строка 394 · prototype

```
UE_API void UE::Insights::STableTreeView::SortTreeNodes(ITableCellValueSorter * InSorter,EColumnSortMode::Type InColumnSortMode)
```

[Разбор связанной реализации](symbols-0984.md#sym-983636)

<a id="sym-984609"></a>

## UE::Insights::STableTreeView::SortTreeNodesRec

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/Widgets/STableTreeView.h, строка 395 · prototype

```
UE_API void UE::Insights::STableTreeView::SortTreeNodesRec(FTableTreeNode & GroupNode,const ITableCellValueSorter & Sorter,EColumnSortMode::Type InColumnSortMode)
```

[Разбор связанной реализации](symbols-0984.md#sym-983637)

<a id="sym-984610"></a>

## UE::Insights::STableTreeView::GetSortModeForColumn

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/Widgets/STableTreeView.h, строка 397 · prototype

```
UE_API EColumnSortMode::Type UE::Insights::STableTreeView::GetSortModeForColumn(const FName ColumnId) const
```

[Разбор связанной реализации](symbols-0984.md#sym-983638)

<a id="sym-984611"></a>

## UE::Insights::STableTreeView::SetSortModeForColumn

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/Widgets/STableTreeView.h, строка 398 · prototype

```
UE_API void UE::Insights::STableTreeView::SetSortModeForColumn(const FName & ColumnId,EColumnSortMode::Type SortMode)
```

[Разбор связанной реализации](symbols-0984.md#sym-983639)

<a id="sym-984612"></a>

## UE::Insights::STableTreeView::OnSortModeChanged

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/Widgets/STableTreeView.h, строка 399 · prototype

```
UE_API void UE::Insights::STableTreeView::OnSortModeChanged(const EColumnSortPriority::Type SortPriority,const FName & ColumnId,const EColumnSortMode::Type SortMode)
```

[Разбор связанной реализации](symbols-0984.md#sym-983640)

<a id="sym-984613"></a>

## UE::Insights::STableTreeView::HeaderMenu_SortMode_IsChecked

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/Widgets/STableTreeView.h, строка 405 · prototype

```
UE_API bool UE::Insights::STableTreeView::HeaderMenu_SortMode_IsChecked(const FName ColumnId,const EColumnSortMode::Type InSortMode)
```

[Разбор связанной реализации](symbols-0984.md#sym-983641)

Комментарий исходника

```
SortMode (HeaderMenu)
```

<a id="sym-984614"></a>

## UE::Insights::STableTreeView::HeaderMenu_SortMode_CanExecute

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/Widgets/STableTreeView.h, строка 406 · prototype

```
UE_API bool UE::Insights::STableTreeView::HeaderMenu_SortMode_CanExecute(const FName ColumnId,const EColumnSortMode::Type InSortMode) const
```

[Разбор связанной реализации](symbols-0984.md#sym-983642)

<a id="sym-984615"></a>

## UE::Insights::STableTreeView::HeaderMenu_SortMode_Execute

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/Widgets/STableTreeView.h, строка 407 · prototype

```
UE_API void UE::Insights::STableTreeView::HeaderMenu_SortMode_Execute(const FName ColumnId,const EColumnSortMode::Type InSortMode)
```

[Разбор связанной реализации](symbols-0984.md#sym-983643)

<a id="sym-984616"></a>

## UE::Insights::STableTreeView::ContextMenu_SortMode_IsChecked

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/Widgets/STableTreeView.h, строка 410 · prototype

```
UE_API bool UE::Insights::STableTreeView::ContextMenu_SortMode_IsChecked(const EColumnSortMode::Type InSortMode)
```

[Разбор связанной реализации](symbols-0984.md#sym-983644)

Комментарий исходника

```
SortMode (ContextMenu)
```

<a id="sym-984617"></a>

## UE::Insights::STableTreeView::ContextMenu_SortMode_CanExecute

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/Widgets/STableTreeView.h, строка 411 · prototype

```
UE_API bool UE::Insights::STableTreeView::ContextMenu_SortMode_CanExecute(const EColumnSortMode::Type InSortMode) const
```

[Разбор связанной реализации](symbols-0984.md#sym-983645)

<a id="sym-984618"></a>

## UE::Insights::STableTreeView::ContextMenu_SortMode_Execute

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/Widgets/STableTreeView.h, строка 412 · prototype

```
UE_API void UE::Insights::STableTreeView::ContextMenu_SortMode_Execute(const EColumnSortMode::Type InSortMode)
```

[Разбор связанной реализации](symbols-0984.md#sym-983646)

<a id="sym-984619"></a>

## UE::Insights::STableTreeView::ContextMenu_SortByColumn_IsChecked

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/Widgets/STableTreeView.h, строка 415 · prototype

```
UE_API bool UE::Insights::STableTreeView::ContextMenu_SortByColumn_IsChecked(const FName ColumnId)
```

[Разбор связанной реализации](symbols-0984.md#sym-983647)

Комментарий исходника

```
SortByColumn (ContextMenu)
```

<a id="sym-984620"></a>

## UE::Insights::STableTreeView::ContextMenu_SortByColumn_CanExecute

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/Widgets/STableTreeView.h, строка 416 · prototype

```
UE_API bool UE::Insights::STableTreeView::ContextMenu_SortByColumn_CanExecute(const FName ColumnId) const
```

[Разбор связанной реализации](symbols-0984.md#sym-983648)

<a id="sym-984621"></a>

## UE::Insights::STableTreeView::ContextMenu_SortByColumn_Execute

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/Widgets/STableTreeView.h, строка 417 · prototype

```
UE_API void UE::Insights::STableTreeView::ContextMenu_SortByColumn_Execute(const FName ColumnId)
```

[Разбор связанной реализации](symbols-0984.md#sym-983649)

<a id="sym-984622"></a>

## UE::Insights::STableTreeView::CanShowColumn

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/Widgets/STableTreeView.h, строка 423 · prototype

```
UE_API bool UE::Insights::STableTreeView::CanShowColumn(const FName ColumnId) const
```

[Разбор связанной реализации](symbols-0984.md#sym-983650)

Комментарий исходника

```
ShowColumn
```

<a id="sym-984623"></a>

## UE::Insights::STableTreeView::ShowColumn

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/Widgets/STableTreeView.h, строка 424 · prototype

```
UE_API void UE::Insights::STableTreeView::ShowColumn(const FName ColumnId)
```

[Разбор связанной реализации](symbols-0984.md#sym-983651)

<a id="sym-984624"></a>

## UE::Insights::STableTreeView::ShowColumn

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/Widgets/STableTreeView.h, строка 425 · prototype

```
UE_API void UE::Insights::STableTreeView::ShowColumn(FTableColumn & Column)
```

[Разбор связанной реализации](symbols-0984.md#sym-983652)

<a id="sym-984625"></a>

## UE::Insights::STableTreeView::CanHideColumn

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/Widgets/STableTreeView.h, строка 428 · prototype

```
UE_API bool UE::Insights::STableTreeView::CanHideColumn(const FName ColumnId) const
```

[Разбор связанной реализации](symbols-0984.md#sym-983653)

Комментарий исходника

```
HideColumn
```

<a id="sym-984626"></a>

## UE::Insights::STableTreeView::HideColumn

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/Widgets/STableTreeView.h, строка 429 · prototype

```
UE_API void UE::Insights::STableTreeView::HideColumn(const FName ColumnId)
```

[Разбор связанной реализации](symbols-0984.md#sym-983654)

<a id="sym-984627"></a>

## UE::Insights::STableTreeView::HideColumn

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/Widgets/STableTreeView.h, строка 430 · prototype

```
UE_API void UE::Insights::STableTreeView::HideColumn(FTableColumn & Column)
```

[Разбор связанной реализации](symbols-0984.md#sym-983655)

<a id="sym-984628"></a>

## UE::Insights::STableTreeView::IsColumnVisible

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/Widgets/STableTreeView.h, строка 433 · prototype

```
UE_API bool UE::Insights::STableTreeView::IsColumnVisible(const FName ColumnId)
```

[Разбор связанной реализации](symbols-0984.md#sym-983656)

Комментарий исходника

```
ToggleColumnVisibility
```

<a id="sym-984629"></a>

## UE::Insights::STableTreeView::CanToggleColumnVisibility

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/Widgets/STableTreeView.h, строка 434 · prototype

```
UE_API bool UE::Insights::STableTreeView::CanToggleColumnVisibility(const FName ColumnId) const
```

[Разбор связанной реализации](symbols-0984.md#sym-983657)

<a id="sym-984630"></a>

## UE::Insights::STableTreeView::ToggleColumnVisibility

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/Widgets/STableTreeView.h, строка 435 · prototype

```
UE_API void UE::Insights::STableTreeView::ToggleColumnVisibility(const FName ColumnId)
```

[Разбор связанной реализации](symbols-0984.md#sym-983658)

<a id="sym-984631"></a>

## UE::Insights::STableTreeView::ContextMenu_ShowAllColumns_CanExecute

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/Widgets/STableTreeView.h, строка 438 · prototype

```
UE_API bool UE::Insights::STableTreeView::ContextMenu_ShowAllColumns_CanExecute() const
```

[Разбор связанной реализации](symbols-0984.md#sym-983659)

Комментарий исходника

```
ShowAllColumns (ContextMenu)
```

<a id="sym-984632"></a>

## UE::Insights::STableTreeView::ContextMenu_ShowAllColumns_Execute

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/Widgets/STableTreeView.h, строка 439 · prototype

```
UE_API void UE::Insights::STableTreeView::ContextMenu_ShowAllColumns_Execute()
```

[Разбор связанной реализации](symbols-0984.md#sym-983660)

<a id="sym-984633"></a>

## UE::Insights::STableTreeView::ContextMenu_ResetColumns_CanExecute

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/Widgets/STableTreeView.h, строка 442 · prototype

```
UE_API bool UE::Insights::STableTreeView::ContextMenu_ResetColumns_CanExecute() const
```

[Разбор связанной реализации](symbols-0984.md#sym-983661)

Комментарий исходника

```
ResetColumns (ContextMenu)
```

<a id="sym-984634"></a>

## UE::Insights::STableTreeView::ContextMenu_ResetColumns_Execute

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/Widgets/STableTreeView.h, строка 443 · prototype

```
UE_API void UE::Insights::STableTreeView::ContextMenu_ResetColumns_Execute()
```

[Разбор связанной реализации](symbols-0984.md#sym-983662)

<a id="sym-984635"></a>

## UE::Insights::STableTreeView::ContextMenu_HideAllColumns_CanExecute

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/Widgets/STableTreeView.h, строка 446 · prototype

```
UE_API bool UE::Insights::STableTreeView::ContextMenu_HideAllColumns_CanExecute() const
```

[Разбор связанной реализации](symbols-0984.md#sym-983663)

Комментарий исходника

```
HideAllColumns (ContextMenu)
```

<a id="sym-984636"></a>

## UE::Insights::STableTreeView::ContextMenu_HideAllColumns_Execute

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/Widgets/STableTreeView.h, строка 447 · prototype

```
UE_API void UE::Insights::STableTreeView::ContextMenu_HideAllColumns_Execute()
```

[Разбор связанной реализации](symbols-0984.md#sym-983664)

<a id="sym-984637"></a>

## UE::Insights::STableTreeView::OnPreAsyncUpdate

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/Widgets/STableTreeView.h, строка 452 · prototype

```
UE_API void UE::Insights::STableTreeView::OnPreAsyncUpdate()
```

[Разбор связанной реализации](symbols-0984.md#sym-983669)

<a id="sym-984638"></a>

## UE::Insights::STableTreeView::OnPostAsyncUpdate

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/Widgets/STableTreeView.h, строка 453 · prototype

```
UE_API void UE::Insights::STableTreeView::OnPostAsyncUpdate()
```

[Разбор связанной реализации](symbols-0984.md#sym-983670)

<a id="sym-984639"></a>

## UE::Insights::STableTreeView::AddPendingAsyncOperation

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/Widgets/STableTreeView.h, строка 455 · function

```
void UE::Insights::STableTreeView::AddPendingAsyncOperation(EAsyncOperationType InType)
```

Передаёт управление EnumAddFlags с аргументами PendingAsyncOperations, InType. Сам вызов записан как отдельная инструкция.

AST · строки 455–455

```
455 Вызывает EnumAddFlags(PendingAsyncOperations, InType)
```

<a id="sym-984640"></a>

## UE::Insights::STableTreeView::HasPendingAsyncOperation

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/Widgets/STableTreeView.h, строка 456 · function

```
bool UE::Insights::STableTreeView::HasPendingAsyncOperation(EAsyncOperationType InType) const
```

Возвращает результат EnumHasAnyFlags с аргументами PendingAsyncOperations, InType. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 456–456

```
456 Возвращает EnumHasAnyFlags(PendingAsyncOperations, InType)
```

<a id="sym-984641"></a>

## UE::Insights::STableTreeView::ClearPendingAsyncOperation

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/Widgets/STableTreeView.h, строка 457 · function

```
void UE::Insights::STableTreeView::ClearPendingAsyncOperation(EAsyncOperationType InType)
```

Передаёт управление EnumRemoveFlags с аргументами PendingAsyncOperations, InType. Сам вызов записан как отдельная инструкция.

AST · строки 457–457

```
457 Вызывает EnumRemoveFlags(PendingAsyncOperations, InType)
```

<a id="sym-984642"></a>

## UE::Insights::STableTreeView::ClearPendingAsyncOperations

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/Widgets/STableTreeView.h, строка 458 · function

```
void UE::Insights::STableTreeView::ClearPendingAsyncOperations()
```

AST · строки 458–458

```
458 Записывает в PendingAsyncOperations значение static_cast<EAsyncOperationType>(0)
```

<a id="sym-984643"></a>

## UE::Insights::STableTreeView::AddInProgressAsyncOperation

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/Widgets/STableTreeView.h, строка 460 · function

```
void UE::Insights::STableTreeView::AddInProgressAsyncOperation(EAsyncOperationType InType)
```

Передаёт управление EnumAddFlags с аргументами InProgressAsyncOperations, InType. Сам вызов записан как отдельная инструкция.

AST · строки 460–460

```
460 Вызывает EnumAddFlags(InProgressAsyncOperations, InType)
```

<a id="sym-984644"></a>

## UE::Insights::STableTreeView::HasInProgressAsyncOperation

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/Widgets/STableTreeView.h, строка 461 · function

```
bool UE::Insights::STableTreeView::HasInProgressAsyncOperation(EAsyncOperationType InType) const
```

Возвращает результат EnumHasAnyFlags с аргументами InProgressAsyncOperations, InType. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 461–461

```
461 Возвращает EnumHasAnyFlags(InProgressAsyncOperations, InType)
```

<a id="sym-984645"></a>

## UE::Insights::STableTreeView::ClearInProgressAsyncOperations

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/Widgets/STableTreeView.h, строка 462 · function

```
void UE::Insights::STableTreeView::ClearInProgressAsyncOperations()
```

AST · строки 462–462

```
462 Записывает в InProgressAsyncOperations значение static_cast<EAsyncOperationType>(0)
```

<a id="sym-984646"></a>

## UE::Insights::STableTreeView::StartPendingAsyncOperations

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/Widgets/STableTreeView.h, строка 464 · prototype

```
UE_API void UE::Insights::STableTreeView::StartPendingAsyncOperations()
```

[Разбор связанной реализации](symbols-0984.md#sym-983678)

<a id="sym-984647"></a>

## UE::Insights::STableTreeView::CancelCurrentAsyncOp

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/Widgets/STableTreeView.h, строка 466 · prototype

```
UE_API void UE::Insights::STableTreeView::CancelCurrentAsyncOp()
```

[Разбор связанной реализации](symbols-0984.md#sym-983679)

<a id="sym-984648"></a>

## UE::Insights::STableTreeView::CountNumNodesPerDepthRec

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/Widgets/STableTreeView.h, строка 470 · prototype

```
UE_API void UE::Insights::STableTreeView::CountNumNodesPerDepthRec(FBaseTreeNode * InRoot,TArray<int32> & InOutNumNodesPerDepth,int32 InDepth,int32 InMaxDepth,int32 InMaxNodes) const
```

[Разбор связанной реализации](symbols-0984.md#sym-983671)

<a id="sym-984649"></a>

## UE::Insights::STableTreeView::ApplyNodeExpansion

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/Widgets/STableTreeView.h, строка 471 · prototype

```
UE_API void UE::Insights::STableTreeView::ApplyNodeExpansion(const FTableTreeNodePtr & InNode)
```

[Разбор связанной реализации](symbols-0984.md#sym-983672)

<a id="sym-984650"></a>

## UE::Insights::STableTreeView::SetExpandValueForChildGroups

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/Widgets/STableTreeView.h, строка 472 · prototype

```
UE_API void UE::Insights::STableTreeView::SetExpandValueForChildGroups(FBaseTreeNode * InRoot,int32 InMaxExpandedNodes,int32 MaxDepthToExpand,bool InValue)
```

[Разбор связанной реализации](symbols-0984.md#sym-983673)

<a id="sym-984651"></a>

## UE::Insights::STableTreeView::SetExpandValueForChildGroupsRec

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/Widgets/STableTreeView.h, строка 473 · prototype

```
UE_API void UE::Insights::STableTreeView::SetExpandValueForChildGroupsRec(FBaseTreeNode * InRoot,int32 InDepth,int32 InMaxDepth,bool InValue)
```

[Разбор связанной реализации](symbols-0984.md#sym-983674)

<a id="sym-984652"></a>

## UE::Insights::STableTreeView::ExtendMenu

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/Widgets/STableTreeView.h, строка 475 · function

```
void UE::Insights::STableTreeView::ExtendMenu(TSharedRef<FExtender> Extender)
```

AST · строки 475–475

```
475 Пустое тело функции.
```

<a id="sym-984653"></a>

## UE::Insights::STableTreeView::ExtendMenu

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/Widgets/STableTreeView.h, строка 476 · function

```
void UE::Insights::STableTreeView::ExtendMenu(FMenuBuilder & Menu)
```

AST · строки 476–476

```
476 Пустое тело функции.
```

<a id="sym-984654"></a>

## UE::Insights::STableTreeView::ExportToFileRec

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/Widgets/STableTreeView.h, строка 479 · prototype

```
UE_API void UE::Insights::STableTreeView::ExportToFileRec(const FBaseTreeNodePtr & InGroupNode,TArray<FBaseTreeNodePtr> & InNodes,bool bInExportCollapsed,bool InExportLeafs,WriteToFileCallback Callback)
```

[Разбор связанной реализации](symbols-0984.md#sym-983696)

<a id="sym-984655"></a>

## UE::Insights::STableTreeView::GetTreeViewBannerText

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/Widgets/STableTreeView.h, строка 481 · function

```
FText UE::Insights::STableTreeView::GetTreeViewBannerText() const
```

AST · строки 481–481

```
481 Возвращает TreeViewBannerText
```

<a id="sym-984656"></a>

## UE::Insights::STableTreeView::UpdateBannerText

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/Widgets/STableTreeView.h, строка 482 · prototype

```
UE_API void UE::Insights::STableTreeView::UpdateBannerText()
```

[Разбор связанной реализации](symbols-0984.md#sym-983697)

<a id="sym-984657"></a>

## UE::Insights::STableTreeView::InitAvailableViewPresets

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/Widgets/STableTreeView.h, строка 487 · function

```
void UE::Insights::STableTreeView::InitAvailableViewPresets()
```

AST · строки 487–487

```
487 Пустое тело функции.
```

<a id="sym-984658"></a>

## UE::Insights::STableTreeView::GetAvailableViewPresets

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/Widgets/STableTreeView.h, строка 488 · function

```
const TArray<TSharedRef<ITableTreeViewPreset>> * UE::Insights::STableTreeView::GetAvailableViewPresets() const
```

Применяет унарный оператор & к AvailableViewPresets и возвращает результат.

AST · строки 488–488

```
488 Возвращает &AvailableViewPresets
```

<a id="sym-984659"></a>

## UE::Insights::STableTreeView::GetSelectedViewPreset

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/Widgets/STableTreeView.h, строка 489 · prototype

```
UE_API TSharedPtr<ITableTreeViewPreset> UE::Insights::STableTreeView::GetSelectedViewPreset() const
```

[Разбор связанной реализации](symbols-0984.md#sym-983698)

<a id="sym-984660"></a>

## UE::Insights::STableTreeView::SelectViewPreset

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/Widgets/STableTreeView.h, строка 490 · prototype

```
UE_API void UE::Insights::STableTreeView::SelectViewPreset(TSharedPtr<ITableTreeViewPreset> InPreset)
```

[Разбор связанной реализации](symbols-0984.md#sym-983699)

<a id="sym-984661"></a>

## UE::Insights::STableTreeView::ApplyViewPreset

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/Widgets/STableTreeView.h, строка 491 · prototype

```
UE_API void UE::Insights::STableTreeView::ApplyViewPreset(const ITableTreeViewPreset & InPreset)
```

[Разбор связанной реализации](symbols-0984.md#sym-983700)

<a id="sym-984662"></a>

## UE::Insights::STableTreeView::ApplyColumnConfig

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/Widgets/STableTreeView.h, строка 492 · prototype

```
UE_API void UE::Insights::STableTreeView::ApplyColumnConfig(const TArrayView<FTableColumnConfig> & InTableConfig)
```

[Разбор связанной реализации](symbols-0984.md#sym-983701)

<a id="sym-984663"></a>

## UE::Insights::STableTreeView::ViewPreset_OnSelectionChanged

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/Widgets/STableTreeView.h, строка 493 · prototype

```
UE_API void UE::Insights::STableTreeView::ViewPreset_OnSelectionChanged(TSharedPtr<ITableTreeViewPreset> InPreset,ESelectInfo::Type SelectInfo)
```

[Разбор связанной реализации](symbols-0984.md#sym-983703)

<a id="sym-984664"></a>

## UE::Insights::STableTreeView::ViewPreset_OnGenerateWidget

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/Widgets/STableTreeView.h, строка 494 · prototype

```
UE_API TSharedRef<SWidget> UE::Insights::STableTreeView::ViewPreset_OnGenerateWidget(TSharedRef<ITableTreeViewPreset> InPreset)
```

Реализация для этой записи пока не установлена.

<a id="sym-984665"></a>

## UE::Insights::STableTreeView::ViewPreset_GetSelectedText

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/Widgets/STableTreeView.h, строка 495 · prototype

```
UE_API FText UE::Insights::STableTreeView::ViewPreset_GetSelectedText() const
```

Реализация для этой записи пока не установлена.

<a id="sym-984666"></a>

## UE::Insights::STableTreeView::ViewPreset_GetSelectedToolTipText

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/Widgets/STableTreeView.h, строка 496 · prototype

```
UE_API FText UE::Insights::STableTreeView::ViewPreset_GetSelectedToolTipText() const
```

[Разбор связанной реализации](symbols-0984.md#sym-983706)

<a id="sym-984667"></a>

## UE::Insights::STableTreeView::ConstructViewPreset

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/Widgets/STableTreeView.h, строка 497 · prototype

```
UE_API void UE::Insights::STableTreeView::ConstructViewPreset(TSharedPtr<SHorizontalBox> InHorizontalBox,float InMinDesiredWidth=50.0f)
```

Реализация для этой записи пока не установлена.

<a id="sym-984668"></a>

## UE::Insights::STableTreeView::SearchForItem

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/Widgets/STableTreeView.h, строка 501 · function

```
void UE::Insights::STableTreeView::SearchForItem(TSharedPtr<FTableTaskCancellationToken> CancellationToken)
```

Границы Ctags · строки 501–501

```
501 Пустое тело функции.
```

<a id="sym-984669"></a>

## UE::Insights::STableTreeView::StartTableDataTask

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/Widgets/STableTreeView.h, строка 506 · function

```
TSharedPtr<FTableTaskInfo> UE::Insights::STableTreeView::StartTableDataTask(TArgs &&...Args)
```

AST · строки 506–513

```
508 Объявляет — TSharedPtr<FTableTaskInfo> Info = MakeShared<FTableTaskInfo>();
509 Записывает в Info->CancellationToken значение MakeShared<FTableTaskCancellationToken>()
510 Записывает в Info->Event значение TGraphTask<T>::CreateTask().ConstructAndDispatchWhenReady(Info->CancellationToken, Forward<TArgs>(Args)...)
511 Вызывает DataTaskInfos.Add(Info)
512 Возвращает Info
```

<a id="sym-984670"></a>

## UE::Insights::STableTreeView::StopAllTableDataTasks

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/Widgets/STableTreeView.h, строка 515 · prototype

```
UE_API void UE::Insights::STableTreeView::StopAllTableDataTasks(bool bWait=true)
```

Реализация для этой записи пока не установлена.

<a id="sym-984671"></a>

## UE::Insights::FTableTreeViewNodeFilteringAsyncTask::FTableTreeViewNodeFilteringAsyncTask

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/Widgets/STableTreeView.h, строка 668 · function

```
UE::Insights::FTableTreeViewNodeFilteringAsyncTask::FTableTreeViewNodeFilteringAsyncTask(STableTreeView * InPtr)
```

AST · строки 668–671

```
669 Инициализирует — : TableTreeViewPtr(InPtr)
670 Пустое тело функции.
```

<a id="sym-984672"></a>

## UE::Insights::FTableTreeViewNodeFilteringAsyncTask::GetStatId

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/Widgets/STableTreeView.h, строка 673 · function

```
TStatId UE::Insights::FTableTreeViewNodeFilteringAsyncTask::GetStatId() const
```

Передаёт управление RETURN_QUICK_DECLARE_CYCLE_STAT с аргументами FTableTreeViewNodeFilteringAsyncTask, STATGROUP_TaskGraphTasks. Сам вызов записан как отдельная инструкция.

AST · строки 673–673

```
673 Вызывает RETURN_QUICK_DECLARE_CYCLE_STAT(FTableTreeViewNodeFilteringAsyncTask, STATGROUP_TaskGraphTasks)
```

<a id="sym-984673"></a>

## UE::Insights::FTableTreeViewNodeFilteringAsyncTask::GetDesiredThread

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/Widgets/STableTreeView.h, строка 674 · function

```
ENamedThreads::Type UE::Insights::FTableTreeViewNodeFilteringAsyncTask::GetDesiredThread()
```

AST · строки 674–674

```
674 Возвращает ENamedThreads::Type::AnyThread
```

<a id="sym-984674"></a>

## UE::Insights::FTableTreeViewNodeFilteringAsyncTask::GetSubsequentsMode

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/Widgets/STableTreeView.h, строка 675 · function

```
ESubsequentsMode::Type UE::Insights::FTableTreeViewNodeFilteringAsyncTask::GetSubsequentsMode()
```

AST · строки 675–675

```
675 Возвращает ESubsequentsMode::TrackSubsequents
```

<a id="sym-984675"></a>

## UE::Insights::FTableTreeViewNodeFilteringAsyncTask::DoTask

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/Widgets/STableTreeView.h, строка 677 · function

```
void UE::Insights::FTableTreeViewNodeFilteringAsyncTask::DoTask(ENamedThreads::Type CurrentThread,const FGraphEventRef & MyCompletionGraphEvent)
```

AST · строки 677–683

```
679 Если (TableTreeViewPtr)
681   Вызывает TableTreeViewPtr->ApplyNodeFiltering()
```

<a id="sym-984676"></a>

## UE::Insights::FTableTreeViewHierarchyFilteringAsyncTask::FTableTreeViewHierarchyFilteringAsyncTask

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/Widgets/STableTreeView.h, строка 694 · function

```
UE::Insights::FTableTreeViewHierarchyFilteringAsyncTask::FTableTreeViewHierarchyFilteringAsyncTask(STableTreeView * InPtr)
```

AST · строки 694–697

```
695 Инициализирует — : TableTreeViewPtr(InPtr)
696 Пустое тело функции.
```

<a id="sym-984677"></a>

## UE::Insights::FTableTreeViewHierarchyFilteringAsyncTask::GetStatId

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/Widgets/STableTreeView.h, строка 699 · function

```
TStatId UE::Insights::FTableTreeViewHierarchyFilteringAsyncTask::GetStatId() const
```

Передаёт управление RETURN_QUICK_DECLARE_CYCLE_STAT с аргументами FTableTreeViewHierarchyFilteringAsyncTask, STATGROUP_TaskGraphTasks. Сам вызов записан как отдельная инструкция.

AST · строки 699–699

```
699 Вызывает RETURN_QUICK_DECLARE_CYCLE_STAT(FTableTreeViewHierarchyFilteringAsyncTask, STATGROUP_TaskGraphTasks)
```

<a id="sym-984678"></a>

## UE::Insights::FTableTreeViewHierarchyFilteringAsyncTask::GetDesiredThread

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/Widgets/STableTreeView.h, строка 700 · function

```
ENamedThreads::Type UE::Insights::FTableTreeViewHierarchyFilteringAsyncTask::GetDesiredThread()
```

AST · строки 700–700

```
700 Возвращает ENamedThreads::Type::AnyThread
```

<a id="sym-984679"></a>

## UE::Insights::FTableTreeViewHierarchyFilteringAsyncTask::GetSubsequentsMode

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/Widgets/STableTreeView.h, строка 701 · function

```
ESubsequentsMode::Type UE::Insights::FTableTreeViewHierarchyFilteringAsyncTask::GetSubsequentsMode()
```

AST · строки 701–701

```
701 Возвращает ESubsequentsMode::TrackSubsequents
```

<a id="sym-984680"></a>

## UE::Insights::FTableTreeViewHierarchyFilteringAsyncTask::DoTask

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/Widgets/STableTreeView.h, строка 703 · function

```
void UE::Insights::FTableTreeViewHierarchyFilteringAsyncTask::DoTask(ENamedThreads::Type CurrentThread,const FGraphEventRef & MyCompletionGraphEvent)
```

AST · строки 703–709

```
705 Если (TableTreeViewPtr)
707   Вызывает TableTreeViewPtr->ApplyHierarchyFiltering()
```

<a id="sym-984681"></a>

## UE::Insights::FTableTreeViewSortingAsyncTask::FTableTreeViewSortingAsyncTask

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/Widgets/STableTreeView.h, строка 720 · function

```
UE::Insights::FTableTreeViewSortingAsyncTask::FTableTreeViewSortingAsyncTask(STableTreeView * InPtr,ITableCellValueSorter * InSorter,EColumnSortMode::Type InColumnSortMode)
```

AST · строки 720–725

```
721 Инициализирует — : TableTreeViewPtr(InPtr) , Sorter(InSorter) , ColumnSortMode(InColumnSortMode)
724 Пустое тело функции.
```

<a id="sym-984682"></a>

## UE::Insights::FTableTreeViewSortingAsyncTask::GetStatId

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/Widgets/STableTreeView.h, строка 727 · function

```
TStatId UE::Insights::FTableTreeViewSortingAsyncTask::GetStatId() const
```

Передаёт управление RETURN_QUICK_DECLARE_CYCLE_STAT с аргументами FTableTreeViewSortingAsyncTask, STATGROUP_TaskGraphTasks. Сам вызов записан как отдельная инструкция.

AST · строки 727–727

```
727 Вызывает RETURN_QUICK_DECLARE_CYCLE_STAT(FTableTreeViewSortingAsyncTask, STATGROUP_TaskGraphTasks)
```

<a id="sym-984683"></a>

## UE::Insights::FTableTreeViewSortingAsyncTask::GetDesiredThread

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/Widgets/STableTreeView.h, строка 728 · function

```
ENamedThreads::Type UE::Insights::FTableTreeViewSortingAsyncTask::GetDesiredThread()
```

AST · строки 728–728

```
728 Возвращает ENamedThreads::Type::AnyThread
```

<a id="sym-984684"></a>

## UE::Insights::FTableTreeViewSortingAsyncTask::GetSubsequentsMode

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/Widgets/STableTreeView.h, строка 729 · function

```
ESubsequentsMode::Type UE::Insights::FTableTreeViewSortingAsyncTask::GetSubsequentsMode()
```

AST · строки 729–729

```
729 Возвращает ESubsequentsMode::TrackSubsequents
```

<a id="sym-984685"></a>

## UE::Insights::FTableTreeViewSortingAsyncTask::DoTask

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/Widgets/STableTreeView.h, строка 731 · function

```
void UE::Insights::FTableTreeViewSortingAsyncTask::DoTask(ENamedThreads::Type CurrentThread,const FGraphEventRef & MyCompletionGraphEvent)
```

AST · строки 731–737

```
733 Если (TableTreeViewPtr)
735   Вызывает TableTreeViewPtr->SortTreeNodes(Sorter, ColumnSortMode)
```

<a id="sym-984686"></a>

## UE::Insights::FTableTreeViewGroupingAsyncTask::FTableTreeViewGroupingAsyncTask

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/Widgets/STableTreeView.h, строка 750 · function

```
UE::Insights::FTableTreeViewGroupingAsyncTask::FTableTreeViewGroupingAsyncTask(STableTreeView * InPtr,TArray<TSharedPtr<FTreeNodeGrouping>> * InGroupings)
```

AST · строки 750–754

```
751 Инициализирует — : TableTreeViewPtr(InPtr) , Groupings(InGroupings)
753 Пустое тело функции.
```

<a id="sym-984687"></a>

## UE::Insights::FTableTreeViewGroupingAsyncTask::GetStatId

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/Widgets/STableTreeView.h, строка 756 · function

```
TStatId UE::Insights::FTableTreeViewGroupingAsyncTask::GetStatId() const
```

Передаёт управление RETURN_QUICK_DECLARE_CYCLE_STAT с аргументами FTableTreeViewGroupingAsyncTask, STATGROUP_TaskGraphTasks. Сам вызов записан как отдельная инструкция.

AST · строки 756–756

```
756 Вызывает RETURN_QUICK_DECLARE_CYCLE_STAT(FTableTreeViewGroupingAsyncTask, STATGROUP_TaskGraphTasks)
```

<a id="sym-984688"></a>

## UE::Insights::FTableTreeViewGroupingAsyncTask::GetDesiredThread

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/Widgets/STableTreeView.h, строка 757 · function

```
ENamedThreads::Type UE::Insights::FTableTreeViewGroupingAsyncTask::GetDesiredThread()
```

AST · строки 757–757

```
757 Возвращает ENamedThreads::Type::AnyThread
```

<a id="sym-984689"></a>

## UE::Insights::FTableTreeViewGroupingAsyncTask::GetSubsequentsMode

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/Widgets/STableTreeView.h, строка 758 · function

```
ESubsequentsMode::Type UE::Insights::FTableTreeViewGroupingAsyncTask::GetSubsequentsMode()
```

AST · строки 758–758

```
758 Возвращает ESubsequentsMode::TrackSubsequents
```

<a id="sym-984690"></a>

## UE::Insights::FTableTreeViewGroupingAsyncTask::DoTask

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/Widgets/STableTreeView.h, строка 760 · function

```
void UE::Insights::FTableTreeViewGroupingAsyncTask::DoTask(ENamedThreads::Type CurrentThread,const FGraphEventRef & MyCompletionGraphEvent)
```

AST · строки 760–766

```
762 Если (TableTreeViewPtr)
764   Вызывает TableTreeViewPtr->CreateGroups(*Groupings)
```

<a id="sym-984691"></a>

## UE::Insights::FSearchForItemToSelectTask::FSearchForItemToSelectTask

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/Widgets/STableTreeView.h, строка 778 · function

```
UE::Insights::FSearchForItemToSelectTask::FSearchForItemToSelectTask(TSharedPtr<FTableTaskCancellationToken> InToken,TSharedPtr<STableTreeView> InPtr)
```

AST · строки 778–782

```
779 Инициализирует — : CancellationToken(InToken) , TableTreeViewPtr(InPtr)
781 Пустое тело функции.
```

<a id="sym-984692"></a>

## UE::Insights::FSearchForItemToSelectTask::GetStatId

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/Widgets/STableTreeView.h, строка 784 · function

```
TStatId UE::Insights::FSearchForItemToSelectTask::GetStatId() const
```

Передаёт управление RETURN_QUICK_DECLARE_CYCLE_STAT с аргументами FSearchForItemToSelectTask, STATGROUP_TaskGraphTasks. Сам вызов записан как отдельная инструкция.

AST · строки 784–784

```
784 Вызывает RETURN_QUICK_DECLARE_CYCLE_STAT(FSearchForItemToSelectTask, STATGROUP_TaskGraphTasks)
```

<a id="sym-984693"></a>

## UE::Insights::FSearchForItemToSelectTask::GetDesiredThread

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/Widgets/STableTreeView.h, строка 785 · function

```
ENamedThreads::Type UE::Insights::FSearchForItemToSelectTask::GetDesiredThread()
```

AST · строки 785–785

```
785 Возвращает ENamedThreads::Type::AnyThread
```

<a id="sym-984694"></a>

## UE::Insights::FSearchForItemToSelectTask::GetSubsequentsMode

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/Widgets/STableTreeView.h, строка 786 · function

```
ESubsequentsMode::Type UE::Insights::FSearchForItemToSelectTask::GetSubsequentsMode()
```

AST · строки 786–786

```
786 Возвращает ESubsequentsMode::TrackSubsequents
```

<a id="sym-984695"></a>

## UE::Insights::FSearchForItemToSelectTask::DoTask

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/Widgets/STableTreeView.h, строка 788 · function

```
void UE::Insights::FSearchForItemToSelectTask::DoTask(ENamedThreads::Type CurrentThread,const FGraphEventRef & MyCompletionGraphEvent)
```

AST · строки 788–797

```
790 Если (!CancellationToken.IsValid() || !CancellationToken->ShouldCancel())
792   Если (TableTreeViewPtr.IsValid())
794     Вызывает TableTreeViewPtr->SearchForItem(CancellationToken)
```

<a id="sym-984696"></a>

## UE::Insights::FSelectNodeByTableRowIndexTask::FSelectNodeByTableRowIndexTask

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/Widgets/STableTreeView.h, строка 809 · function

```
UE::Insights::FSelectNodeByTableRowIndexTask::FSelectNodeByTableRowIndexTask(TSharedPtr<FTableTaskCancellationToken> InToken,TSharedPtr<STableTreeView> InPtr,uint32 InRowIndex)
```

AST · строки 809–814

```
810 Инициализирует — : CancellationToken(InToken) , TableTreeViewPtr(InPtr) , RowIndex(InRowIndex)
813 Пустое тело функции.
```

<a id="sym-984697"></a>

## UE::Insights::FSelectNodeByTableRowIndexTask::GetStatId

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/Widgets/STableTreeView.h, строка 816 · function

```
TStatId UE::Insights::FSelectNodeByTableRowIndexTask::GetStatId() const
```

Передаёт управление RETURN_QUICK_DECLARE_CYCLE_STAT с аргументами FSelectNodeByTableRowIndexTask, STATGROUP_TaskGraphTasks. Сам вызов записан как отдельная инструкция.

AST · строки 816–816

```
816 Вызывает RETURN_QUICK_DECLARE_CYCLE_STAT(FSelectNodeByTableRowIndexTask, STATGROUP_TaskGraphTasks)
```

<a id="sym-984698"></a>

## UE::Insights::FSelectNodeByTableRowIndexTask::GetDesiredThread

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/Widgets/STableTreeView.h, строка 817 · function

```
ENamedThreads::Type UE::Insights::FSelectNodeByTableRowIndexTask::GetDesiredThread()
```

AST · строки 817–817

```
817 Возвращает ENamedThreads::Type::GameThread
```

<a id="sym-984699"></a>

## UE::Insights::FSelectNodeByTableRowIndexTask::GetSubsequentsMode

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/Widgets/STableTreeView.h, строка 818 · function

```
ESubsequentsMode::Type UE::Insights::FSelectNodeByTableRowIndexTask::GetSubsequentsMode()
```

AST · строки 818–818

```
818 Возвращает ESubsequentsMode::TrackSubsequents
```

<a id="sym-984700"></a>

## UE::Insights::FSelectNodeByTableRowIndexTask::DoTask

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/Widgets/STableTreeView.h, строка 820 · function

```
void UE::Insights::FSelectNodeByTableRowIndexTask::DoTask(ENamedThreads::Type CurrentThread,const FGraphEventRef & MyCompletionGraphEvent)
```

AST · строки 820–829

```
822 Если (!CancellationToken.IsValid() || !CancellationToken->ShouldCancel())
824   Если (TableTreeViewPtr.IsValid())
826     Вызывает TableTreeViewPtr->SelectNodeByTableRowIndex(RowIndex)
```

<a id="sym-984701"></a>

## UE::Insights::DECLARE_DELEGATE_ThreeParams

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/Widgets/STableTreeViewCell.h, строка 24 · prototype

```
UE::Insights::DECLARE_DELEGATE_ThreeParams(FSetHoveredTableTreeViewCell,TSharedPtr<FTable>,TSharedPtr<FTableColumn>,FTableTreeNodePtr)
```

Явное объявление · строки 24–24

```
Объявляет одноадресный делегат. Аргументы объявления — (FSetHoveredTableTreeViewCell,TSharedPtr<FTable>,TSharedPtr<FTableColumn>,FTableTreeNodePtr). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:66  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type))
```

<a id="sym-984702"></a>

## UE::Insights::STableTreeViewCell::SLATE_BEGIN_ARGS

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/Widgets/STableTreeViewCell.h, строка 29 · function

```
UE::Insights::STableTreeViewCell::SLATE_BEGIN_ARGS(STableTreeViewCell)
```

AST · строки 29–29

```
29 Пустое тело функции.
```

<a id="sym-984703"></a>

## UE::Insights::STableTreeViewCell::SLATE_EVENT

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/Widgets/STableTreeViewCell.h, строка 30 · prototype

```
UE::Insights::STableTreeViewCell::SLATE_EVENT(FSetHoveredTableTreeViewCell,OnSetHoveredCell)
```

[Одноимённые определения макроса](macros.md#macro-1810)

<a id="sym-984704"></a>

## UE::Insights::STableTreeViewCell::GenerateWidgetForColumn

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/Widgets/STableTreeViewCell.h, строка 40 · prototype

```
UE_API TSharedRef<SWidget> UE::Insights::STableTreeViewCell::GenerateWidgetForColumn(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-0984.md#sym-983711)

<a id="sym-984705"></a>

## UE::Insights::STableTreeViewCell::GenerateWidgetForNameColumn

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/Widgets/STableTreeViewCell.h, строка 41 · prototype

```
UE_API TSharedRef<SWidget> UE::Insights::STableTreeViewCell::GenerateWidgetForNameColumn(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-0984.md#sym-983712)

<a id="sym-984706"></a>

## UE::Insights::STableTreeViewCell::GenerateWidgetForTableColumn

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/Widgets/STableTreeViewCell.h, строка 42 · prototype

```
UE_API TSharedRef<SWidget> UE::Insights::STableTreeViewCell::GenerateWidgetForTableColumn(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-0984.md#sym-983714)

<a id="sym-984707"></a>

## UE::Insights::STableTreeViewCell::OnMouseEnter

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/Widgets/STableTreeViewCell.h, строка 50 · function

```
void UE::Insights::STableTreeViewCell::OnMouseEnter(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 50–54

```
52 Вызывает SCompoundWidget::OnMouseEnter(MyGeometry, MouseEvent)
53 Вызывает SetHoveredCellDelegate.ExecuteIfBound(TablePtr, ColumnPtr, TableTreeNodePtr)
```

<a id="sym-984708"></a>

## UE::Insights::STableTreeViewCell::OnMouseLeave

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/Widgets/STableTreeViewCell.h, строка 61 · function

```
void UE::Insights::STableTreeViewCell::OnMouseLeave(const FPointerEvent & MouseEvent)
```

AST · строки 61–65

```
63 Вызывает SCompoundWidget::OnMouseLeave(MouseEvent)
64 Вызывает SetHoveredCellDelegate.ExecuteIfBound(nullptr, nullptr, nullptr)
```

<a id="sym-984709"></a>

## UE::Insights::STableTreeViewCell::OnDragEnter

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/Widgets/STableTreeViewCell.h, строка 84 · function

```
void UE::Insights::STableTreeViewCell::OnDragEnter(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

AST · строки 84–88

```
86 Вызывает SCompoundWidget::OnDragEnter(MyGeometry, DragDropEvent)
87 Вызывает SetHoveredCellDelegate.ExecuteIfBound(TablePtr, ColumnPtr, TableTreeNodePtr)
```

<a id="sym-984710"></a>

## UE::Insights::STableTreeViewCell::OnDragLeave

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/Widgets/STableTreeViewCell.h, строка 95 · function

```
void UE::Insights::STableTreeViewCell::OnDragLeave(const FDragDropEvent & DragDropEvent)
```

AST · строки 95–99

```
97 Вызывает SCompoundWidget::OnDragLeave(DragDropEvent)
98 Вызывает SetHoveredCellDelegate.ExecuteIfBound(nullptr, nullptr, nullptr)
```

<a id="sym-984711"></a>

## UE::Insights::STableTreeViewCell::GetHintIconVisibility

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/Widgets/STableTreeViewCell.h, строка 101 · function

```
EVisibility UE::Insights::STableTreeViewCell::GetHintIconVisibility() const
```

AST · строки 101–104

```
103 Возвращает IsHovered() ? EVisibility::Visible : EVisibility::Hidden
```

<a id="sym-984712"></a>

## UE::Insights::STableTreeViewCell::IsSelected

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/Widgets/STableTreeViewCell.h, строка 106 · prototype

```
UE_API bool UE::Insights::STableTreeViewCell::IsSelected() const
```

Реализация для этой записи пока не установлена.

<a id="sym-984713"></a>

## UE::Insights::STableTreeViewCell::GetIcon

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/Widgets/STableTreeViewCell.h, строка 108 · function

```
const FSlateBrush * UE::Insights::STableTreeViewCell::GetIcon() const
```

Возвращает результат TableTreeNodePtr->GetIcon без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 108–111

```
110 Возвращает TableTreeNodePtr->GetIcon()
```

<a id="sym-984714"></a>

## UE::Insights::STableTreeViewCell::GetDisplayName

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/Widgets/STableTreeViewCell.h, строка 113 · function

```
FText UE::Insights::STableTreeViewCell::GetDisplayName() const
```

Возвращает результат TableTreeNodePtr->GetDisplayName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 113–116

```
115 Возвращает TableTreeNodePtr->GetDisplayName()
```

<a id="sym-984715"></a>

## UE::Insights::STableTreeViewCell::GetExtraDisplayName

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/Widgets/STableTreeViewCell.h, строка 118 · function

```
FText UE::Insights::STableTreeViewCell::GetExtraDisplayName() const
```

Возвращает результат TableTreeNodePtr->GetExtraDisplayName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 118–121

```
120 Возвращает TableTreeNodePtr->GetExtraDisplayName()
```

<a id="sym-984716"></a>

## UE::Insights::STableTreeViewCell::HasExtraDisplayName

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/Widgets/STableTreeViewCell.h, строка 123 · function

```
EVisibility UE::Insights::STableTreeViewCell::HasExtraDisplayName() const
```

AST · строки 123–126

```
125 Возвращает TableTreeNodePtr->HasExtraDisplayName() ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-984717"></a>

## UE::Insights::STableTreeViewCell::GetValueAsText

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/Widgets/STableTreeViewCell.h, строка 128 · prototype

```
UE_API FText UE::Insights::STableTreeViewCell::GetValueAsText() const
```

[Разбор связанной реализации](symbols-0984.md#sym-983713)

<a id="sym-984718"></a>

## UE::Insights::STableTreeViewCell::GetIconColorAndOpacity

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/Widgets/STableTreeViewCell.h, строка 130 · prototype

```
UE_API FSlateColor UE::Insights::STableTreeViewCell::GetIconColorAndOpacity() const
```

[Разбор связанной реализации](symbols-0984.md#sym-983716)

<a id="sym-984719"></a>

## UE::Insights::STableTreeViewCell::GetDisplayNameColorAndOpacity

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/Widgets/STableTreeViewCell.h, строка 131 · prototype

```
UE_API FSlateColor UE::Insights::STableTreeViewCell::GetDisplayNameColorAndOpacity() const
```

[Разбор связанной реализации](symbols-0984.md#sym-983717)

<a id="sym-984720"></a>

## UE::Insights::STableTreeViewCell::GetExtraDisplayNameColorAndOpacity

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/Widgets/STableTreeViewCell.h, строка 132 · prototype

```
UE_API FSlateColor UE::Insights::STableTreeViewCell::GetExtraDisplayNameColorAndOpacity() const
```

[Разбор связанной реализации](symbols-0984.md#sym-983718)

<a id="sym-984721"></a>

## UE::Insights::STableTreeViewCell::GetNormalTextColorAndOpacity

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/Widgets/STableTreeViewCell.h, строка 133 · prototype

```
UE_API FSlateColor UE::Insights::STableTreeViewCell::GetNormalTextColorAndOpacity() const
```

[Разбор связанной реализации](symbols-0984.md#sym-983719)

<a id="sym-984722"></a>

## UE::Insights::STableTreeViewCell::GetShadowColorAndOpacity

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/Widgets/STableTreeViewCell.h, строка 134 · prototype

```
UE_API FLinearColor UE::Insights::STableTreeViewCell::GetShadowColorAndOpacity() const
```

[Разбор связанной реализации](symbols-0984.md#sym-983720)

<a id="sym-984723"></a>

## UE::Insights::DECLARE_DELEGATE_RetVal_OneParam

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/Widgets/STableTreeViewRow.h, строка 26 · prototype

```
UE::Insights::DECLARE_DELEGATE_RetVal_OneParam(bool,FTableTreeNodeShouldBeEnabledDelegate,FTableTreeNodePtr)
```

Явное объявление · строки 26–26

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FTableTreeNodeShouldBeEnabledDelegate,FTableTreeNodePtr). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-984724"></a>

## UE::Insights::DECLARE_DELEGATE_RetVal_OneParam

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/Widgets/STableTreeViewRow.h, строка 27 · prototype

```
UE::Insights::DECLARE_DELEGATE_RetVal_OneParam(bool,FIsColumnVisibleDelegate,const FName)
```

Явное объявление · строки 27–27

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FIsColumnVisibleDelegate,const FName). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-984725"></a>

## UE::Insights::DECLARE_DELEGATE_RetVal_OneParam

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/Widgets/STableTreeViewRow.h, строка 28 · prototype

```
UE::Insights::DECLARE_DELEGATE_RetVal_OneParam(EHorizontalAlignment,FGetColumnOutlineHAlignmentDelegate,const FName)
```

Явное объявление · строки 28–28

```
Объявляет одноадресный делегат. Аргументы объявления — (EHorizontalAlignment,FGetColumnOutlineHAlignmentDelegate,const FName). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-984726"></a>

## UE::Insights::DECLARE_DELEGATE_ThreeParams

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/Widgets/STableTreeViewRow.h, строка 29 · prototype

```
UE::Insights::DECLARE_DELEGATE_ThreeParams(FSetHoveredTableTreeViewCell,TSharedPtr<FTable>,TSharedPtr<FTableColumn>,FTableTreeNodePtr)
```

Явное объявление · строки 29–29

```
Объявляет одноадресный делегат. Аргументы объявления — (FSetHoveredTableTreeViewCell,TSharedPtr<FTable>,TSharedPtr<FTableColumn>,FTableTreeNodePtr). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:66  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type))
```

<a id="sym-984727"></a>

## UE::Insights::STableTreeViewRow::SLATE_BEGIN_ARGS

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/Widgets/STableTreeViewRow.h, строка 35 · function

```
UE::Insights::STableTreeViewRow::SLATE_BEGIN_ARGS(STableTreeViewRow)
```

AST · строки 35–35

```
35 Пустое тело функции.
```

<a id="sym-984728"></a>

## UE::Insights::STableTreeViewRow::Construct

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/Widgets/STableTreeViewRow.h, строка 46 · prototype

```
UE_API void UE::Insights::STableTreeViewRow::Construct(const FArguments & InArgs,const TSharedRef<STableViewBase> & InOwnerTableView)
```

[Разбор связанной реализации](symbols-0984.md#sym-983721)

<a id="sym-984729"></a>

## UE::Insights::STableTreeViewRow::GenerateWidgetForColumn

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/Widgets/STableTreeViewRow.h, строка 48 · prototype

```
UE_API TSharedRef<SWidget> UE::Insights::STableTreeViewRow::GenerateWidgetForColumn(const FName & ColumnId)
```

Реализация для этой записи пока не установлена.

<a id="sym-984730"></a>

## UE::Insights::STableTreeViewRow::OnDragDetected

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/Widgets/STableTreeViewRow.h, строка 64 · prototype

```
UE_API FReply UE::Insights::STableTreeViewRow::OnDragDetected(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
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

<a id="sym-984731"></a>

## UE::Insights::STableTreeViewRow::GetRowToolTip

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/Widgets/STableTreeViewRow.h, строка 66 · prototype

```
UE_API TSharedRef<IToolTip> UE::Insights::STableTreeViewRow::GetRowToolTip() const
```

[Разбор связанной реализации](symbols-0984.md#sym-983725)

<a id="sym-984732"></a>

## UE::Insights::STableTreeViewRow::InvalidateContent

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/Widgets/STableTreeViewRow.h, строка 67 · prototype

```
UE_API void UE::Insights::STableTreeViewRow::InvalidateContent()
```

[Разбор связанной реализации](symbols-0984.md#sym-983726)

<a id="sym-984733"></a>

## UE::Insights::STableTreeViewRow::CreateCellWidget

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/Widgets/STableTreeViewRow.h, строка 70 · prototype

```
UE_API TSharedRef<SWidget> UE::Insights::STableTreeViewRow::CreateCellWidget(FName ColumnId)
```

Реализация для этой записи пока не установлена.

<a id="sym-984734"></a>

## UE::Insights::STableTreeViewRow::GetBackgroundColorAndOpacity

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/Widgets/STableTreeViewRow.h, строка 71 · prototype

```
UE_API FSlateColor UE::Insights::STableTreeViewRow::GetBackgroundColorAndOpacity() const
```

[Разбор связанной реализации](symbols-0984.md#sym-983727)

<a id="sym-984735"></a>

## UE::Insights::STableTreeViewRow::GetBackgroundColorAndOpacity

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/Widgets/STableTreeViewRow.h, строка 72 · prototype

```
UE_API FSlateColor UE::Insights::STableTreeViewRow::GetBackgroundColorAndOpacity(double Time) const
```

[Разбор связанной реализации](symbols-0984.md#sym-983728)

<a id="sym-984736"></a>

## UE::Insights::STableTreeViewRow::GetOutlineColorAndOpacity

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/Widgets/STableTreeViewRow.h, строка 73 · prototype

```
UE_API FSlateColor UE::Insights::STableTreeViewRow::GetOutlineColorAndOpacity() const
```

[Разбор связанной реализации](symbols-0984.md#sym-983729)

<a id="sym-984737"></a>

## UE::Insights::STableTreeViewRow::GetOutlineBrush

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/Widgets/STableTreeViewRow.h, строка 74 · prototype

```
UE_API const FSlateBrush * UE::Insights::STableTreeViewRow::GetOutlineBrush(const FName ColumnId) const
```

[Разбор связанной реализации](symbols-0984.md#sym-983730)

<a id="sym-984738"></a>

## UE::Insights::STableTreeViewRow::HandleShouldBeEnabled

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/Widgets/STableTreeViewRow.h, строка 75 · prototype

```
UE_API bool UE::Insights::STableTreeViewRow::HandleShouldBeEnabled() const
```

[Разбор связанной реализации](symbols-0984.md#sym-983731)

<a id="sym-984739"></a>

## UE::Insights::STableTreeViewRow::IsColumnVisible

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/Widgets/STableTreeViewRow.h, строка 76 · prototype

```
UE_API EVisibility UE::Insights::STableTreeViewRow::IsColumnVisible(const FName ColumnId) const
```

[Разбор связанной реализации](symbols-0984.md#sym-983732)

<a id="sym-984740"></a>

## UE::Insights::STableTreeViewRow::OnSetHoveredCell

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/Widgets/STableTreeViewRow.h, строка 77 · prototype

```
UE_API void UE::Insights::STableTreeViewRow::OnSetHoveredCell(TSharedPtr<FTable> InTablePtr,TSharedPtr<FTableColumn> InColumnPtr,FTableTreeNodePtr InTreeNodePtr)
```

[Разбор связанной реализации](symbols-0984.md#sym-983733)

<a id="sym-984741"></a>

## UE::Insights::STableTreeViewTooltip::STableTreeViewTooltip

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/Widgets/STableTreeViewTooltip.h, строка 26 · prototype

```
UE::Insights::STableTreeViewTooltip::STableTreeViewTooltip()
```

Явное объявление · строки 26–26

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-984742"></a>

## UE::Insights::STableTreeViewTooltip::GetTableTooltip

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/Widgets/STableTreeViewTooltip.h, строка 28 · prototype

```
UE_API TSharedPtr<SToolTip> UE::Insights::STableTreeViewTooltip::GetTableTooltip(const FTable & Table)
```

Реализация для этой записи пока не установлена.

<a id="sym-984743"></a>

## UE::Insights::STableTreeViewTooltip::GetColumnTooltip

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/Widgets/STableTreeViewTooltip.h, строка 29 · prototype

```
UE_API TSharedPtr<SToolTip> UE::Insights::STableTreeViewTooltip::GetColumnTooltip(const FTableColumn & Column)
```

[Разбор связанной реализации](symbols-0984.md#sym-983737)

<a id="sym-984744"></a>

## UE::Insights::STableTreeViewTooltip::GetRowTooltip

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/Widgets/STableTreeViewTooltip.h, строка 30 · prototype

```
UE_API TSharedPtr<SToolTip> UE::Insights::STableTreeViewTooltip::GetRowTooltip(const TSharedPtr<FTableTreeNode> TreeNodePtr)
```

[Разбор связанной реализации](symbols-0984.md#sym-983738)

<a id="sym-984745"></a>

## UE::Insights::STableTreeViewTooltip::AddGridRow

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/Widgets/STableTreeViewTooltip.h, строка 33 · prototype

```
UE_API void UE::Insights::STableTreeViewTooltip::AddGridRow(TSharedPtr<SGridPanel> Grid,int32 & Row,const FText & Name,const FText & Value)
```

[Разбор связанной реализации](symbols-0984.md#sym-983739)

<a id="sym-984746"></a>

## UE::Insights::STableTreeRowToolTip::STableTreeRowToolTip

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/Widgets/STableTreeViewTooltip.h, строка 41 · function

```
UE::Insights::STableTreeRowToolTip::STableTreeRowToolTip(const TSharedPtr<FTableTreeNode> InTreeNodePtr)
```

AST · строки 41–41

```
41 Инициализирует — : TreeNodePtr(InTreeNodePtr)
41 Пустое тело функции.
```

<a id="sym-984747"></a>

## UE::Insights::STableTreeRowToolTip::~STableTreeRowToolTip

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/Widgets/STableTreeViewTooltip.h, строка 42 · prototype

```
UE::Insights::STableTreeRowToolTip::~STableTreeRowToolTip()
```

Явное объявление · строки 42–42

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-984748"></a>

## UE::Insights::STableTreeRowToolTip::AsWidget

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/Widgets/STableTreeViewTooltip.h, строка 44 · function

```
TSharedRef<SWidget> UE::Insights::STableTreeRowToolTip::AsWidget()
```

AST · строки 44–48

```
46 Вызывает CreateToolTipWidget()
47 Возвращает ToolTipWidget.ToSharedRef()
```

<a id="sym-984749"></a>

## UE::Insights::STableTreeRowToolTip::GetContentWidget

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/Widgets/STableTreeViewTooltip.h, строка 50 · function

```
TSharedRef<SWidget> UE::Insights::STableTreeRowToolTip::GetContentWidget()
```

AST · строки 50–54

```
52 Вызывает CreateToolTipWidget()
53 Возвращает ToolTipWidget->GetContentWidget()
```

<a id="sym-984750"></a>

## UE::Insights::STableTreeRowToolTip::SetContentWidget

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/Widgets/STableTreeViewTooltip.h, строка 56 · function

```
void UE::Insights::STableTreeRowToolTip::SetContentWidget(const TSharedRef<SWidget> & InContentWidget)
```

AST · строки 56–60

```
58 Вызывает CreateToolTipWidget()
59 Вызывает ToolTipWidget->SetContentWidget(InContentWidget)
```

<a id="sym-984751"></a>

## UE::Insights::STableTreeRowToolTip::InvalidateWidget

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/Widgets/STableTreeViewTooltip.h, строка 62 · function

```
void UE::Insights::STableTreeRowToolTip::InvalidateWidget()
```

Передаёт управление ToolTipWidget.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 62–65

```
64 Вызывает ToolTipWidget.Reset()
```

<a id="sym-984752"></a>

## UE::Insights::STableTreeRowToolTip::IsEmpty

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/Widgets/STableTreeViewTooltip.h, строка 67 · function

```
bool UE::Insights::STableTreeRowToolTip::IsEmpty() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 67–67

```
67 Возвращает false
```

<a id="sym-984753"></a>

## UE::Insights::STableTreeRowToolTip::IsInteractive

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/Widgets/STableTreeViewTooltip.h, строка 68 · function

```
bool UE::Insights::STableTreeRowToolTip::IsInteractive() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 68–68

```
68 Возвращает false
```

<a id="sym-984754"></a>

## UE::Insights::STableTreeRowToolTip::OnOpening

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/Widgets/STableTreeViewTooltip.h, строка 69 · function

```
void UE::Insights::STableTreeRowToolTip::OnOpening()
```

AST · строки 69–69

```
69 Пустое тело функции.
```

<a id="sym-984755"></a>

## UE::Insights::STableTreeRowToolTip::OnClosed

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/Widgets/STableTreeViewTooltip.h, строка 70 · function

```
void UE::Insights::STableTreeRowToolTip::OnClosed()
```

AST · строки 70–70

```
70 Пустое тело функции.
```

<a id="sym-984756"></a>

## UE::Insights::STableTreeRowToolTip::CreateToolTipWidget

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/Widgets/STableTreeViewTooltip.h, строка 73 · function

```
void UE::Insights::STableTreeRowToolTip::CreateToolTipWidget()
```

AST · строки 73–80

```
75 Если (!ToolTipWidget.IsValid())
77   Записывает в ToolTipWidget значение STableTreeViewTooltip::GetRowTooltip(TreeNodePtr)
78   Вызывает check(ToolTipWidget.IsValid())
```

<a id="sym-984757"></a>

## UE::Insights::SUntypedDiffTableTreeView::UpdateSourceTableA

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/Widgets/SUntypedDiffTableTreeView.h, строка 25 · prototype

```
UE_API void UE::Insights::SUntypedDiffTableTreeView::UpdateSourceTableA(const FString & Name,TSharedPtr<TraceServices::IUntypedTable> SourceTable)
```

[Разбор связанной реализации](symbols-0984.md#sym-983740)

<a id="sym-984758"></a>

## UE::Insights::SUntypedDiffTableTreeView::UpdateSourceTableB

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/Widgets/SUntypedDiffTableTreeView.h, строка 26 · prototype

```
UE_API void UE::Insights::SUntypedDiffTableTreeView::UpdateSourceTableB(const FString & Name,TSharedPtr<TraceServices::IUntypedTable> SourceTable)
```

[Разбор связанной реализации](symbols-0984.md#sym-983741)

<a id="sym-984759"></a>

## UE::Insights::SUntypedDiffTableTreeView::SwapTables_OnClicked

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/Widgets/SUntypedDiffTableTreeView.h, строка 29 · prototype

```
UE_API FReply UE::Insights::SUntypedDiffTableTreeView::SwapTables_OnClicked()
```

[Разбор связанной реализации](symbols-0984.md#sym-983742)

<a id="sym-984760"></a>

## UE::Insights::SUntypedDiffTableTreeView::GetSwapButtonText

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/Widgets/SUntypedDiffTableTreeView.h, строка 30 · prototype

```
UE_API FText UE::Insights::SUntypedDiffTableTreeView::GetSwapButtonText() const
```

[Разбор связанной реализации](symbols-0984.md#sym-983743)

<a id="sym-984761"></a>

## UE::Insights::SUntypedDiffTableTreeView::ConstructToolbar

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/Widgets/SUntypedDiffTableTreeView.h, строка 32 · prototype

```
UE_API TSharedPtr<SWidget> UE::Insights::SUntypedDiffTableTreeView::ConstructToolbar()
```

Реализация для этой записи пока не установлена.

<a id="sym-984762"></a>

## UE::Insights::SUntypedDiffTableTreeView::RequestMergeTables

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/Widgets/SUntypedDiffTableTreeView.h, строка 34 · prototype

```
UE_API void UE::Insights::SUntypedDiffTableTreeView::RequestMergeTables()
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 25](symbols-0984.md#sym-983740) · [строка 38](symbols-0984.md#sym-983741) · [строка 51](symbols-0984.md#sym-983742)

<a id="sym-984763"></a>

## UE::Insights::SUntypedTableTreeView::SUntypedTableTreeView

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/Widgets/SUntypedTableTreeView.h, строка 31 · prototype

```
UE_API UE::Insights::SUntypedTableTreeView::SUntypedTableTreeView()
```

[Разбор связанной реализации](symbols-0984.md#sym-983747)

<a id="sym-984764"></a>

## UE::Insights::SUntypedTableTreeView::~SUntypedTableTreeView

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/Widgets/SUntypedTableTreeView.h, строка 32 · prototype

```
UE_API UE::Insights::SUntypedTableTreeView::~SUntypedTableTreeView()
```

[Разбор связанной реализации](symbols-0984.md#sym-983748)

<a id="sym-984765"></a>

## UE::Insights::SUntypedTableTreeView::SLATE_BEGIN_ARGS

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/Widgets/SUntypedTableTreeView.h, строка 34 · function

```
UE::Insights::SUntypedTableTreeView::SLATE_BEGIN_ARGS(SUntypedTableTreeView)
```

AST · строки 34–36

```
35 Инициализирует — : _RunInAsyncMode(false)
36 Пустое тело функции.
```

<a id="sym-984766"></a>

## UE::Insights::SUntypedTableTreeView::SLATE_ARGUMENT

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/Widgets/SUntypedTableTreeView.h, строка 37 · prototype

```
UE::Insights::SUntypedTableTreeView::SLATE_ARGUMENT(bool,RunInAsyncMode)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-984767"></a>

## UE::Insights::SUntypedTableTreeView::GetUntypedTable

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/Widgets/SUntypedTableTreeView.h, строка 46 · function

```
TSharedPtr<FUntypedTable> UE::Insights::SUntypedTableTreeView::GetUntypedTable() const
```

AST · строки 46–46

```
46 Возвращает StaticCastSharedPtr<FUntypedTable>(GetTable())
```

<a id="sym-984768"></a>

## UE::Insights::SUntypedTableTreeView::UpdateSourceTable

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/Widgets/SUntypedTableTreeView.h, строка 48 · prototype

```
UE_API void UE::Insights::SUntypedTableTreeView::UpdateSourceTable(TSharedPtr<TraceServices::IUntypedTable> SourceTable)
```

[Разбор связанной реализации](symbols-0984.md#sym-983751)

<a id="sym-984769"></a>

## UE::Insights::SUntypedTableTreeView::Reset

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/Widgets/SUntypedTableTreeView.h, строка 50 · prototype

```
UE_API void UE::Insights::SUntypedTableTreeView::Reset()
```

[Разбор связанной реализации](symbols-0984.md#sym-983750)

<a id="sym-984770"></a>

## UE::Insights::SUntypedTableTreeView::IsRunning

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/Widgets/SUntypedTableTreeView.h, строка 55 · prototype

```
UE_API bool UE::Insights::SUntypedTableTreeView::IsRunning() const
```

[Разбор связанной реализации](symbols-0984.md#sym-983754)

<a id="sym-984771"></a>

## UE::Insights::SUntypedTableTreeView::GetAllOperationsDuration

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/Widgets/SUntypedTableTreeView.h, строка 56 · prototype

```
UE_API double UE::Insights::SUntypedTableTreeView::GetAllOperationsDuration()
```

[Разбор связанной реализации](symbols-0984.md#sym-983755)

<a id="sym-984772"></a>

## UE::Insights::SUntypedTableTreeView::GetCurrentOperationDuration

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/Widgets/SUntypedTableTreeView.h, строка 57 · function

```
double UE::Insights::SUntypedTableTreeView::GetCurrentOperationDuration()
```

AST · строки 57–57

```
57 Возвращает 0.0
```

<a id="sym-984773"></a>

## UE::Insights::SUntypedTableTreeView::GetOperationCount

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/Widgets/SUntypedTableTreeView.h, строка 58 · function

```
uint32 UE::Insights::SUntypedTableTreeView::GetOperationCount() const
```

AST · строки 58–58

```
58 Возвращает 1
```

<a id="sym-984774"></a>

## UE::Insights::SUntypedTableTreeView::GetCurrentOperationName

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/Widgets/SUntypedTableTreeView.h, строка 59 · prototype

```
UE_API FText UE::Insights::SUntypedTableTreeView::GetCurrentOperationName() const
```

[Разбор связанной реализации](symbols-0984.md#sym-983756)

<a id="sym-984775"></a>

## UE::Insights::SUntypedTableTreeView::SetCurrentOperationNameOverride

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/Widgets/SUntypedTableTreeView.h, строка 63 · prototype

```
UE_API void UE::Insights::SUntypedTableTreeView::SetCurrentOperationNameOverride(const FText & InOperationName)
```

[Разбор связанной реализации](symbols-0984.md#sym-983757)

<a id="sym-984776"></a>

## UE::Insights::SUntypedTableTreeView::ClearCurrentOperationNameOverride

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/Widgets/SUntypedTableTreeView.h, строка 64 · prototype

```
UE_API void UE::Insights::SUntypedTableTreeView::ClearCurrentOperationNameOverride()
```

[Разбор связанной реализации](symbols-0984.md#sym-983758)

<a id="sym-984777"></a>

## UE::Insights::SUntypedTableTreeView::RebuildTree

Source/Developer/TraceInsightsCore/Public/InsightsCore/Table/Widgets/SUntypedTableTreeView.h, строка 70 · prototype

```
UE_API void UE::Insights::SUntypedTableTreeView::RebuildTree(bool bResync)
```

[Разбор связанной реализации](symbols-0984.md#sym-983752)

Комментарий исходника

```
Rebuilds the tree (if necessary).
@param bResync - If true, it forces a resync even if the list did not changed since last sync.
```

<a id="sym-984778"></a>

## UE::Insights::IBarGraphSegment::~IBarGraphSegment

Source/Developer/TraceInsightsCore/Public/InsightsCore/ViewModels/IBarGraphSegment.h, строка 17 · prototype

```
UE::Insights::IBarGraphSegment::~IBarGraphSegment()
```

Явное объявление · строки 17–17

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-984779"></a>

## UE::Insights::IBarGraphSegment::GetSize

Source/Developer/TraceInsightsCore/Public/InsightsCore/ViewModels/IBarGraphSegment.h, строка 22 · prototype

```
double UE::Insights::IBarGraphSegment::GetSize() const
```

Явное объявление · строки 22–22

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-984780"></a>

## UE::Insights::IBarGraphSegment::GetText

Source/Developer/TraceInsightsCore/Public/InsightsCore/ViewModels/IBarGraphSegment.h, строка 27 · prototype

```
FText UE::Insights::IBarGraphSegment::GetText() const
```

Явное объявление · строки 27–27

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-984781"></a>

## UE::Insights::IBarGraphSegment::GetToolTipText

Source/Developer/TraceInsightsCore/Public/InsightsCore/ViewModels/IBarGraphSegment.h, строка 32 · prototype

```
FText UE::Insights::IBarGraphSegment::GetToolTipText() const
```

Явное объявление · строки 32–32

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-984782"></a>

## UE::Insights::IBarGraphSegment::GetColor

Source/Developer/TraceInsightsCore/Public/InsightsCore/ViewModels/IBarGraphSegment.h, строка 37 · prototype

```
FLinearColor UE::Insights::IBarGraphSegment::GetColor() const
```

Явное объявление · строки 37–37

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-984783"></a>

## UE::Insights::IBarGraphSegment::GetTextColor

Source/Developer/TraceInsightsCore/Public/InsightsCore/ViewModels/IBarGraphSegment.h, строка 42 · prototype

```
FLinearColor UE::Insights::IBarGraphSegment::GetTextColor() const
```

Явное объявление · строки 42–42

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-984784"></a>

## ILazyToolTipCreator::CreateTooltip

Source/Developer/TraceInsightsCore/Public/InsightsCore/Widgets/SLazyToolTip.h, строка 14 · prototype

```
TSharedPtr<SToolTip> ILazyToolTipCreator::CreateTooltip() const
```

Явное объявление · строки 14–14

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-984785"></a>

## SLazyToolTip::SLATE_BEGIN_ARGS

Source/Developer/TraceInsightsCore/Public/InsightsCore/Widgets/SLazyToolTip.h, строка 19 · function

```
SLazyToolTip::SLATE_BEGIN_ARGS(SLazyToolTip)
```

AST · строки 19–19

```
19 Пустое тело функции.
```

<a id="sym-984786"></a>

## SLazyToolTip::Construct

Source/Developer/TraceInsightsCore/Public/InsightsCore/Widgets/SLazyToolTip.h, строка 23 · function

```
void SLazyToolTip::Construct(const FArguments & InArgs,TSharedPtr<const ILazyToolTipCreator> InCreator)
```

AST · строки 23–26

```
25 Записывает в WeakCreator значение InCreator.ToWeakPtr()
```

<a id="sym-984787"></a>

## SLazyToolTip::AsWidget

Source/Developer/TraceInsightsCore/Public/InsightsCore/Widgets/SLazyToolTip.h, строка 28 · function

```
TSharedRef<SWidget> SLazyToolTip::AsWidget()
```

AST · строки 28–32

```
30 Вызывает CreateToolTipWidget()
31 Возвращает ToolTipWidget.ToSharedRef()
```

<a id="sym-984788"></a>

## SLazyToolTip::GetContentWidget

Source/Developer/TraceInsightsCore/Public/InsightsCore/Widgets/SLazyToolTip.h, строка 34 · function

```
TSharedRef<SWidget> SLazyToolTip::GetContentWidget()
```

AST · строки 34–38

```
36 Вызывает CreateToolTipWidget()
37 Возвращает ToolTipWidget->GetContentWidget()
```

<a id="sym-984789"></a>

## SLazyToolTip::SetContentWidget

Source/Developer/TraceInsightsCore/Public/InsightsCore/Widgets/SLazyToolTip.h, строка 40 · function

```
void SLazyToolTip::SetContentWidget(const TSharedRef<SWidget> & InContentWidget)
```

AST · строки 40–44

```
42 Вызывает CreateToolTipWidget()
43 Вызывает ToolTipWidget->SetContentWidget(InContentWidget)
```

<a id="sym-984790"></a>

## SLazyToolTip::InvalidateWidget

Source/Developer/TraceInsightsCore/Public/InsightsCore/Widgets/SLazyToolTip.h, строка 46 · function

```
void SLazyToolTip::InvalidateWidget()
```

Передаёт управление ToolTipWidget.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 46–49

```
48 Вызывает ToolTipWidget.Reset()
```

<a id="sym-984791"></a>

## SLazyToolTip::IsEmpty

Source/Developer/TraceInsightsCore/Public/InsightsCore/Widgets/SLazyToolTip.h, строка 51 · function

```
bool SLazyToolTip::IsEmpty() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 51–51

```
51 Возвращает false
```

<a id="sym-984792"></a>

## SLazyToolTip::IsInteractive

Source/Developer/TraceInsightsCore/Public/InsightsCore/Widgets/SLazyToolTip.h, строка 52 · function

```
bool SLazyToolTip::IsInteractive() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 52–52

```
52 Возвращает false
```

<a id="sym-984793"></a>

## SLazyToolTip::OnOpening

Source/Developer/TraceInsightsCore/Public/InsightsCore/Widgets/SLazyToolTip.h, строка 53 · function

```
void SLazyToolTip::OnOpening()
```

AST · строки 53–53

```
53 Пустое тело функции.
```

<a id="sym-984794"></a>

## SLazyToolTip::OnClosed

Source/Developer/TraceInsightsCore/Public/InsightsCore/Widgets/SLazyToolTip.h, строка 54 · function

```
void SLazyToolTip::OnClosed()
```

AST · строки 54–54

```
54 Пустое тело функции.
```

<a id="sym-984795"></a>

## SLazyToolTip::CreateToolTipWidget

Source/Developer/TraceInsightsCore/Public/InsightsCore/Widgets/SLazyToolTip.h, строка 57 · function

```
void SLazyToolTip::CreateToolTipWidget()
```

AST · строки 57–72

```
59 Если (!ToolTipWidget.IsValid())
61   Объявляет — TSharedPtr<const ILazyToolTipCreator> Creator = WeakCreator.Pin();
62   Если (Creator.IsValid())
64     Записывает в ToolTipWidget значение Creator->CreateTooltip()
66   Иначе
68     Записывает в ToolTipWidget значение SNew(SToolTip)
70   Вызывает check(ToolTipWidget.IsValid())
```

<a id="sym-984796"></a>

## UE::Insights::FObservableSegmentArrayPointer::FObservableSegmentArrayPointer

Source/Developer/TraceInsightsCore/Public/InsightsCore/Widgets/SSegmentedBarGraph.h, строка 31 · function

```
UE::Insights::FObservableSegmentArrayPointer::FObservableSegmentArrayPointer(TSharedRef<WidgetType> InGraphWidget,UE::Slate::Containers::TObservableArray<SegmentType> * InSegmentsSource)
```

AST · строки 31–36

```
32 Инициализирует — : SegmentsSource(InSegmentsSource) , GraphWidgetOwner(InGraphWidget.ToWeakPtr())
35 Записывает в ArrayChangedHandle значение InSegmentsSource->OnArrayChanged().AddRaw(this, &FObservableSegmentArrayPointer::HandleArrayChanged)
```

<a id="sym-984797"></a>

## UE::Insights::FObservableSegmentArrayPointer::~FObservableSegmentArrayPointer

Source/Developer/TraceInsightsCore/Public/InsightsCore/Widgets/SSegmentedBarGraph.h, строка 38 · function

```
UE::Insights::FObservableSegmentArrayPointer::~FObservableSegmentArrayPointer()
```

AST · строки 38–43

```
41 Вызывает checkf(GraphWidgetOwner.IsValid(), TEXT("The widget has a source needed to be released to prevent bad memory access."))
42 Вызывает SegmentsSource->OnArrayChanged().Remove(ArrayChangedHandle)
```

<a id="sym-984798"></a>

## UE::Insights::FObservableSegmentArrayPointer::GetItems

Source/Developer/TraceInsightsCore/Public/InsightsCore/Widgets/SSegmentedBarGraph.h, строка 45 · function

```
const TArrayView<const SegmentType> UE::Insights::FObservableSegmentArrayPointer::GetItems() const
```

AST · строки 45–48

```
47 Возвращает TArrayView<const SegmentType>(SegmentsSource->GetData(), SegmentsSource->Num())
```

<a id="sym-984799"></a>

## UE::Insights::FObservableSegmentArrayPointer::IsSame

Source/Developer/TraceInsightsCore/Public/InsightsCore/Widgets/SSegmentedBarGraph.h, строка 50 · function

```
bool UE::Insights::FObservableSegmentArrayPointer::IsSame(const void * RawPointer) const
```

AST · строки 50–53

```
52 Возвращает RawPointer == reinterpret_cast<const void*>(&SegmentsSource)
```

<a id="sym-984800"></a>

## UE::Insights::FObservableSegmentArrayPointer::HandleArrayChanged

Source/Developer/TraceInsightsCore/Public/InsightsCore/Widgets/SSegmentedBarGraph.h, строка 56 · prototype

```
void UE::Insights::FObservableSegmentArrayPointer::HandleArrayChanged(typename UE::Slate::Containers::TObservableArray<SegmentType>::ObservableArrayChangedArgsType Args)
```

Реализация для этой записи пока не установлена.

<a id="sym-984801"></a>

## UE::Insights::FSharedObservableSegmentArray::FSharedObservableSegmentArray

Source/Developer/TraceInsightsCore/Public/InsightsCore/Widgets/SSegmentedBarGraph.h, строка 72 · function

```
UE::Insights::FSharedObservableSegmentArray::FSharedObservableSegmentArray(TSharedRef<WidgetType> InGraphWidget,TSharedRef<UE::Slate::Containers::TObservableArray<SegmentType>> InSegmentsSource)
```

AST · строки 72–77

```
73 Инициализирует — : SegmentsSource(InSegmentsSource) , GraphWidgetOwner(InGraphWidget.ToWeakPtr())
76 Записывает в ArrayChangedHandle значение InSegmentsSource->OnArrayChanged().AddRaw(this, &FSharedObservableSegmentArray::HandleArrayChanged)
```

<a id="sym-984802"></a>

## UE::Insights::FSharedObservableSegmentArray::~FSharedObservableSegmentArray

Source/Developer/TraceInsightsCore/Public/InsightsCore/Widgets/SSegmentedBarGraph.h, строка 79 · function

```
UE::Insights::FSharedObservableSegmentArray::~FSharedObservableSegmentArray()
```

AST · строки 79–82

```
81 Вызывает SegmentsSource->OnArrayChanged().Remove(ArrayChangedHandle)
```

<a id="sym-984803"></a>

## UE::Insights::FSharedObservableSegmentArray::GetItems

Source/Developer/TraceInsightsCore/Public/InsightsCore/Widgets/SSegmentedBarGraph.h, строка 84 · function

```
const TArrayView<const SegmentType> UE::Insights::FSharedObservableSegmentArray::GetItems() const
```

AST · строки 84–87

```
86 Возвращает TArrayView<const SegmentType>(SegmentsSource->GetData(), SegmentsSource->Num())
```

<a id="sym-984804"></a>

## UE::Insights::FSharedObservableSegmentArray::IsSame

Source/Developer/TraceInsightsCore/Public/InsightsCore/Widgets/SSegmentedBarGraph.h, строка 89 · function

```
bool UE::Insights::FSharedObservableSegmentArray::IsSame(const void * RawPointer) const
```

AST · строки 89–93

```
91 Объявляет — UE::Slate::Containers::TObservableArray<SegmentType>* ValueToTest = &(SegmentsSource.Get());
92 Возвращает RawPointer == reinterpret_cast<const void*>(ValueToTest)
```

<a id="sym-984805"></a>

## UE::Insights::FSharedObservableSegmentArray::HandleArrayChanged

Source/Developer/TraceInsightsCore/Public/InsightsCore/Widgets/SSegmentedBarGraph.h, строка 96 · prototype

```
void UE::Insights::FSharedObservableSegmentArray::HandleArrayChanged(typename UE::Slate::Containers::TObservableArray<SegmentType>::ObservableArrayChangedArgsType Args)
```

Реализация для этой записи пока не установлена.

<a id="sym-984806"></a>

## UE::Insights::SSegmentedBarGraph::SSegmentedBarGraph

Source/Developer/TraceInsightsCore/Public/InsightsCore/Widgets/SSegmentedBarGraph.h, строка 116 · prototype

```
UE_API UE::Insights::SSegmentedBarGraph::SSegmentedBarGraph()
```

[Разбор связанной реализации](symbols-0984.md#sym-983767)

Комментарий исходника

```
Default constructor.
```

<a id="sym-984807"></a>

## UE::Insights::SSegmentedBarGraph::~SSegmentedBarGraph

Source/Developer/TraceInsightsCore/Public/InsightsCore/Widgets/SSegmentedBarGraph.h, строка 119 · prototype

```
UE_API UE::Insights::SSegmentedBarGraph::~SSegmentedBarGraph()
```

[Разбор связанной реализации](symbols-0984.md#sym-983768)

Комментарий исходника

```
Virtual destructor.
```

<a id="sym-984808"></a>

## UE::Insights::SSegmentedBarGraph::SLATE_BEGIN_ARGS

Source/Developer/TraceInsightsCore/Public/InsightsCore/Widgets/SSegmentedBarGraph.h, строка 121 · function

```
UE::Insights::SSegmentedBarGraph::SLATE_BEGIN_ARGS(SSegmentedBarGraph)
```

AST · строки 121–121

```
121 Пустое тело функции.
```

<a id="sym-984809"></a>

## UE::Insights::SSegmentedBarGraph::SLATE_ITEMS_SOURCE_ARGUMENT

Source/Developer/TraceInsightsCore/Public/InsightsCore/Widgets/SSegmentedBarGraph.h, строка 122 · function

```
UE::Insights::SSegmentedBarGraph::SLATE_ITEMS_SOURCE_ARGUMENT(SegmentType,SegmentsSource)
```

Границы Ctags · строки 122–138

```
125 Если (_SegmentsSource_ArrayPointer)
127   Возвращает MakeUnique<UE::Slate::ItemsSource::FArrayPointer<SegmentType>>(_SegmentsSource_ArrayPointer)
129 Иначе
129   Если (_SegmentsSource_ObservableArrayPointer)
131     Возвращает MakeUnique<FObservableSegmentArrayPointer>(InWidget, _SegmentsSource_ObservableArrayPointer)
133   Иначе
133     Если (_SegmentsSource_SharedObservableArray)
135       Возвращает MakeUnique<FSharedObservableSegmentArray>(InWidget, _SegmentsSource_SharedObservableArray.ToSharedRef())
137 Возвращает TUniquePtr<SegmentSourceType>()
```

<a id="sym-984810"></a>

## UE::Insights::SSegmentedBarGraph::SLATE_END_ARGS

Source/Developer/TraceInsightsCore/Public/InsightsCore/Widgets/SSegmentedBarGraph.h, строка 139 · prototype

```
UE::Insights::SSegmentedBarGraph::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-984811"></a>

## UE::Insights::SSegmentedBarGraph::RequestGraphRefresh

Source/Developer/TraceInsightsCore/Public/InsightsCore/Widgets/SSegmentedBarGraph.h, строка 147 · prototype

```
UE_API void UE::Insights::SSegmentedBarGraph::RequestGraphRefresh()
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 70](symbols-0984.md#sym-983769) · [строка 180](symbols-0985.md#sym-984814)

<a id="sym-984812"></a>

## UE::Insights::SSegmentedBarGraph::SetSegmentsSource

Source/Developer/TraceInsightsCore/Public/InsightsCore/Widgets/SSegmentedBarGraph.h, строка 153 · function

```
void UE::Insights::SSegmentedBarGraph::SetSegmentsSource(const TArray<SegmentType> * InSegmentsSource)
```

AST · строки 153–167

```
155 Вызывает ensureMsgf(InSegmentsSource, TEXT("The SegmentsSource is invalid."))
156 Если (SegmentsSource == nullptr || !SegmentsSource->IsSame(reinterpret_cast<const void*>(InSegmentsSource)))
158   Если (InSegmentsSource)
160     Вызывает SetSegmentsSource(MakeUnique<UE::Slate::ItemsSource::FArrayPointer<SegmentType>>(InSegmentsSource))
162   Иначе
164     Вызывает ClearSegmentsSource()
```

<a id="sym-984813"></a>

## UE::Insights::SSegmentedBarGraph::SetSegmentsSource

Source/Developer/TraceInsightsCore/Public/InsightsCore/Widgets/SSegmentedBarGraph.h, строка 169 · function

```
void UE::Insights::SSegmentedBarGraph::SetSegmentsSource(TSharedRef<UE::Slate::Containers::TObservableArray<SegmentType>> InSegmentsSource)
```

AST · строки 169–175

```
171 Если (SegmentsSource == nullptr || !SegmentsSource->IsSame(reinterpret_cast<const void*>(&InSegmentsSource.Get())))
173   Вызывает SetSegmentsSource(MakeUnique<FSharedObservableSegmentArray>(this->SharedThis(this), MoveTemp(InSegmentsSource)))
```

<a id="sym-984814"></a>

## UE::Insights::SSegmentedBarGraph::SetSegmentsSource

Source/Developer/TraceInsightsCore/Public/InsightsCore/Widgets/SSegmentedBarGraph.h, строка 177 · function

```
void UE::Insights::SSegmentedBarGraph::SetSegmentsSource(TUniquePtr<SegmentSourceType> Provider)
```

AST · строки 177–181

```
179 Записывает в SegmentsSource значение MoveTemp(Provider)
180 Вызывает RequestGraphRefresh()
```

<a id="sym-984815"></a>

## UE::Insights::SSegmentedBarGraph::ClearSegmentsSource

Source/Developer/TraceInsightsCore/Public/InsightsCore/Widgets/SSegmentedBarGraph.h, строка 183 · function

```
void UE::Insights::SSegmentedBarGraph::ClearSegmentsSource()
```

AST · строки 183–186

```
185 Вызывает SetSegmentsSource(TUniquePtr<SegmentSourceType>())
```

<a id="sym-984816"></a>

## UE::Insights::SSegmentedBarGraph::HasValidSegmentsSource

Source/Developer/TraceInsightsCore/Public/InsightsCore/Widgets/SSegmentedBarGraph.h, строка 188 · function

```
bool UE::Insights::SSegmentedBarGraph::HasValidSegmentsSource() const
```

Результат определяет оператор != для левого операнда SegmentsSource и правого операнда nullptr.

AST · строки 188–191

```
190 Возвращает SegmentsSource != nullptr
```

<a id="sym-984817"></a>

## UE::Insights::SSegmentedBarGraph::GetSegments

Source/Developer/TraceInsightsCore/Public/InsightsCore/Widgets/SSegmentedBarGraph.h, строка 193 · function

```
TArrayView<const SegmentType> UE::Insights::SSegmentedBarGraph::GetSegments() const
```

AST · строки 193–196

```
195 Возвращает SegmentsSource ? SegmentsSource->GetItems() : TArrayView<const SegmentType>()
```

<a id="sym-984818"></a>

## UE::Insights::SSegmentedBarGraph::AddHorizontalSegment

Source/Developer/TraceInsightsCore/Public/InsightsCore/Widgets/SSegmentedBarGraph.h, строка 199 · prototype

```
void UE::Insights::SSegmentedBarGraph::AddHorizontalSegment(TSharedRef<SHorizontalBox> Box,int32 SegmentIndex)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 85](symbols-0984.md#sym-983770)

<a id="sym-984819"></a>

## UE::Insights::SSegmentedBarGraph::GetSegmentSize

Source/Developer/TraceInsightsCore/Public/InsightsCore/Widgets/SSegmentedBarGraph.h, строка 200 · prototype

```
float UE::Insights::SSegmentedBarGraph::GetSegmentSize(int32 SegmentIndex) const
```

Реализация для этой записи пока не установлена.

<a id="sym-984820"></a>

## UE::Insights::SSegmentedBarGraph::GetSegmentText

Source/Developer/TraceInsightsCore/Public/InsightsCore/Widgets/SSegmentedBarGraph.h, строка 201 · prototype

```
FText UE::Insights::SSegmentedBarGraph::GetSegmentText(int32 SegmentIndex) const
```

[Разбор связанной реализации](symbols-0984.md#sym-983773)

<a id="sym-984821"></a>

## UE::Insights::SSegmentedBarGraph::GetSegmentToolTipText

Source/Developer/TraceInsightsCore/Public/InsightsCore/Widgets/SSegmentedBarGraph.h, строка 202 · prototype

```
FText UE::Insights::SSegmentedBarGraph::GetSegmentToolTipText(int32 SegmentIndex) const
```

[Разбор связанной реализации](symbols-0984.md#sym-983774)

<a id="sym-984822"></a>

## UE::Insights::SSegmentedBarGraph::GetSegmentColor

Source/Developer/TraceInsightsCore/Public/InsightsCore/Widgets/SSegmentedBarGraph.h, строка 203 · prototype

```
FSlateColor UE::Insights::SSegmentedBarGraph::GetSegmentColor(int32 SegmentIndex) const
```

[Разбор связанной реализации](symbols-0984.md#sym-983775)

<a id="sym-984823"></a>

## UE::Insights::SSegmentedBarGraph::GetSegmentTextColor

Source/Developer/TraceInsightsCore/Public/InsightsCore/Widgets/SSegmentedBarGraph.h, строка 204 · prototype

```
FSlateColor UE::Insights::SSegmentedBarGraph::GetSegmentTextColor(int32 SegmentIndex) const
```

[Разбор связанной реализации](symbols-0984.md#sym-983776)

<a id="sym-984824"></a>

## DEFINE_LOG_CATEGORY

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Common/InsightsAutomationController.cpp, строка 23 · prototype

```
DEFINE_LOG_CATEGORY(InsightsAutomationController)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-984825"></a>

## UE::Insights::FInsightsAutomationController::RunTests

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Common/InsightsAutomationController.cpp, строка 36 · function

```
void UE::Insights::FInsightsAutomationController::RunTests(const FString & InCmd)
```

AST · строки 36–57

```
38 Ветка препроцессора — #if INSIGHTS_ENABLE_AUTOMATION
39   Объявляет — FString ActualCmd = InCmd.Replace(TEXT("\""), TEXT(""));
40   Если (!ActualCmd.StartsWith(TEXT("Automation RunTests")))
42     Вызывает UE_LOGF(InsightsAutomationController, Warning, "[FInsightsAutomationController] Command %ls does not start with Automation RunTests. Command will be ignored.", *InCmd)
43     Завершает вызов без значения
46   Объявляет — IAutomationControllerModule& AutomationControllerModule = FModuleManager::LoadModuleChecked<IAutomationControllerModule>(TEXT("AutomationController"));
47   Объявляет — IAutomationControllerManagerRef AutomationControllerManager = AutomationControllerModule.GetAutomationController();
49   Вызывает AutomationControllerManager->OnTestsComplete().AddLambda([this]() { RunningTestsState = ETestsState::Finished; })
54   Записывает в RunningTestsState значение ETestsState::Running
55   Вызывает StaticExec(NULL, *ActualCmd)
```

<a id="sym-984826"></a>

## UE::Insights::FInsightsAutomationController::RunTests::__anonc175c53a0102

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Common/InsightsAutomationController.cpp, строка 50 · function

```
UE::Insights::FInsightsAutomationController::RunTests::__anonc175c53a0102()
```

Лямбда AST · строки 50–52

```
49 Захват лямбды — [this]
51 Записывает в RunningTestsState значение ETestsState::Finished
```

<a id="sym-984827"></a>

## UE::Insights::FInsightsAutomationController::Initialize

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Common/InsightsAutomationController.cpp, строка 61 · function

```
void UE::Insights::FInsightsAutomationController::Initialize()
```

AST · строки 61–84

```
63 Ветка препроцессора — #if INSIGHTS_ENABLE_AUTOMATION
64   Вызывает FApp::SetSessionName(TEXT("UnrealInsights"))
65   Объявляет — ISessionServicesModule& SessionServicesModule = FModuleManager::LoadModuleChecked<ISessionServicesModule>("SessionServices");
66   Объявляет — auto SessionService = SessionServicesModule.GetSessionService();
67   Вызывает SessionService->Start()
70   Вызывает SessionServicesModule.GetSessionManager()
72   Объявляет — IAutomationControllerModule& AutomationControllerModule = FModuleManager::LoadModuleChecked<IAutomationControllerModule>(TEXT("AutomationController"));
73   Вызывает AutomationControllerModule.Init()
76   Вызывает GetTargetPlatformManager()
77   Вызывает FModuleManager::Get().LoadModule("AutomationWindow")
78   Вызывает FModuleManager::Get().LoadModule("AutomationWorker")
81   Записывает в OnTick значение FTickerDelegate::CreateSP(this, &FInsightsAutomationController::Tick)
82   Записывает в OnTickHandle значение FTSTicker::GetCoreTicker().AddTicker(OnTick, 1.0f)
```

<a id="sym-984828"></a>

## UE::Insights::FInsightsAutomationController::~FInsightsAutomationController

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Common/InsightsAutomationController.cpp, строка 88 · function

```
UE::Insights::FInsightsAutomationController::~FInsightsAutomationController()
```

AST · строки 88–93

```
90 Ветка препроцессора — #if INSIGHTS_ENABLE_AUTOMATION
91   Вызывает FTSTicker::RemoveTicker(OnTickHandle)
```

<a id="sym-984829"></a>

## UE::Insights::FInsightsAutomationController::Tick

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Common/InsightsAutomationController.cpp, строка 97 · function

```
bool UE::Insights::FInsightsAutomationController::Tick(float DeltaTime)
```

AST · строки 97–113

```
99 Ветка препроцессора — #if INSIGHTS_ENABLE_AUTOMATION
100   Если (bAutoQuit && RunningTestsState == ETestsState::Finished)
102     Вызывает RequestEngineExit(AutoQuitMsgOnComplete)
105   Объявляет — IAutomationWorkerModule& AutomationWorkerModule = FModuleManager::LoadModuleChecked<IAutomationWorkerModule>("AutomationWorker");
106   Объявляет — IAutomationControllerModule& AutomationControllerModule = FModuleManager::LoadModuleChecked<IAutomationControllerModule>(TEXT("AutomationController"));
108   Вызывает AutomationControllerModule.Tick()
109   Вызывает AutomationWorkerModule.Tick()
112 Возвращает true
```

<a id="sym-984830"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Common/InsightsAutomationController.h, строка 13 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(InsightsAutomationController,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-984831"></a>

## UE::Insights::FInsightsAutomationController::~FInsightsAutomationController

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Common/InsightsAutomationController.h, строка 28 · prototype

```
UE_API UE::Insights::FInsightsAutomationController::~FInsightsAutomationController()
```

[Разбор связанной реализации](symbols-0985.md#sym-984828)

<a id="sym-984832"></a>

## UE::Insights::FInsightsAutomationController::Initialize

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Common/InsightsAutomationController.h, строка 30 · prototype

```
UE_API void UE::Insights::FInsightsAutomationController::Initialize()
```

[Разбор связанной реализации](symbols-0985.md#sym-984827)

<a id="sym-984833"></a>

## UE::Insights::FInsightsAutomationController::Tick

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Common/InsightsAutomationController.h, строка 32 · prototype

```
UE_API bool UE::Insights::FInsightsAutomationController::Tick(float DeltaTime)
```

[Разбор связанной реализации](symbols-0985.md#sym-984829)

<a id="sym-984834"></a>

## UE::Insights::FInsightsAutomationController::SetAutoQuit

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Common/InsightsAutomationController.h, строка 34 · function

```
void UE::Insights::FInsightsAutomationController::SetAutoQuit(bool InAutoQuit)
```

Выполняет присваивание bAutoQuit из InAutoQuit. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 34–34

```
34 Записывает в bAutoQuit значение InAutoQuit
```

<a id="sym-984835"></a>

## UE::Insights::FInsightsAutomationController::GetAutoQuit

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Common/InsightsAutomationController.h, строка 35 · function

```
bool UE::Insights::FInsightsAutomationController::GetAutoQuit() const
```

AST · строки 35–35

```
35 Возвращает bAutoQuit
```

<a id="sym-984836"></a>

## UE::Insights::FInsightsAutomationController::RunTests

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Common/InsightsAutomationController.h, строка 37 · prototype

```
UE_API void UE::Insights::FInsightsAutomationController::RunTests(const FString & InCmd)
```

[Разбор связанной реализации](symbols-0985.md#sym-984825)

<a id="sym-984837"></a>

## UE::Insights::FInsightsFrontendStyle::Get

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Common/InsightsFrontendStyle.cpp, строка 25 · function

```
const ISlateStyle & UE::Insights::FInsightsFrontendStyle::Get()
```

Границы Ctags · строки 25–28

```
27 Возвращает *StyleInstance
```

<a id="sym-984838"></a>

## UE::Insights::FInsightsFrontendStyle::Initialize

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Common/InsightsFrontendStyle.cpp, строка 32 · function

```
void UE::Insights::FInsightsFrontendStyle::Initialize()
```

AST · строки 32–48

```
34 Вызывает LLM_SCOPE_BYNAME(TEXT("Insights/Frontend/Style"))
37 Ветка препроцессора — #if WITH_EDITOR
38   Вызывает check(FStarshipCoreStyle::IsInitialized())
39   Ветка препроцессора — #else
40     Вызывает FSlateApplication::InitializeCoreStyle()
43 Если (!StyleInstance.IsValid())
45   Записывает в StyleInstance значение Create()
46   Вызывает FSlateStyleRegistry::RegisterSlateStyle(*StyleInstance)
```

<a id="sym-984839"></a>

## UE::Insights::FInsightsFrontendStyle::Create

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Common/InsightsFrontendStyle.cpp, строка 52 · function

```
TSharedRef<FInsightsFrontendStyle::FStyle> UE::Insights::FInsightsFrontendStyle::Create()
```

AST · строки 52–57

```
54 Объявляет — TSharedRef<class FInsightsFrontendStyle::FStyle> NewStyle = MakeShareable(new FInsightsFrontendStyle::FStyle(FInsightsFrontendStyle::GetStyleSetName()));
55 Вызывает NewStyle->Initialize()
56 Возвращает NewStyle
```

<a id="sym-984840"></a>

## UE::Insights::FInsightsFrontendStyle::Shutdown

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Common/InsightsFrontendStyle.cpp, строка 61 · function

```
void UE::Insights::FInsightsFrontendStyle::Shutdown()
```

AST · строки 61–66

```
63 Вызывает FSlateStyleRegistry::UnRegisterSlateStyle(*StyleInstance)
64 Вызывает ensure(StyleInstance.IsUnique())
65 Вызывает StyleInstance.Reset()
```

<a id="sym-984841"></a>

## UE::Insights::FInsightsFrontendStyle::GetStyleSetName

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Common/InsightsFrontendStyle.cpp, строка 70 · function

```
FName UE::Insights::FInsightsFrontendStyle::GetStyleSetName()
```

AST · строки 70–74

```
72 Объявляет — static FName StyleSetName(TEXT("InsightsFrontendStyle"));
73 Возвращает StyleSetName
```

<a id="sym-984842"></a>

## UE::Insights::FInsightsFrontendStyle::FStyle::FStyle

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Common/InsightsFrontendStyle.cpp, строка 80 · function

```
UE::Insights::FInsightsFrontendStyle::FStyle::FStyle(const FName & InStyleSetName)
```

Границы Ctags · строки 80–83

```
82 Пустое тело функции.
```

<a id="sym-984843"></a>

## UE::Insights::FInsightsFrontendStyle::FStyle::SyncParentStyles

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Common/InsightsFrontendStyle.cpp, строка 87 · function

```
void UE::Insights::FInsightsFrontendStyle::FStyle::SyncParentStyles()
```

Границы Ctags · строки 87–98

```
89 Объявляет — const ISlateStyle* ParentStyle = GetParentStyle();
91 Записывает в NormalText значение ParentStyle->GetWidgetStyle<FTextBlockStyle>("NormalText")
92 Записывает в Button значение ParentStyle->GetWidgetStyle<FButtonStyle>("Button")
94 Записывает в SelectorColor значение ParentStyle->GetSlateColor("SelectorColor")
95 Записывает в SelectionColor значение ParentStyle->GetSlateColor("SelectionColor")
96 Записывает в SelectionColor_Inactive значение ParentStyle->GetSlateColor("SelectionColor_Inactive")
97 Записывает в SelectionColor_Pressed значение ParentStyle->GetSlateColor("SelectionColor_Pressed")
```

<a id="sym-984844"></a>

## UE::Insights::FInsightsFrontendStyle::FStyle::Initialize

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Common/InsightsFrontendStyle.cpp, строка 108 · function

```
void UE::Insights::FInsightsFrontendStyle::FStyle::Initialize()
```

Границы Ctags · строки 108–156

```
110 Вызывает SetParentStyleName("InsightsCoreStyle")
113 Вызывает SyncParentStyles()
115 Вызывает SetContentRoot(FPaths::EngineContentDir() / TEXT("Slate/Starship/Insights"))
116 Вызывает SetCoreContentRoot(FPaths::EngineContentDir() / TEXT("Slate"))
118 Объявляет — const FVector2D Icon12x12(12.0f, 12.0f);
119 Объявляет — const FVector2D Icon16x16(16.0f, 16.0f);
120 Объявляет — const FVector2D Icon20x20(20.0f, 20.0f);
122 Вызывает Set("AppIcon", new IMAGE_BRUSH_SVG("UnrealInsights", FVector2D(45.0f, 45.0f)))
123 Вызывает Set("AppIconPadding", FMargin(5.0f, 5.0f, 5.0f, 5.0f))
125 Вызывает Set("AppIcon.Small", new IMAGE_BRUSH_SVG("UnrealInsights", FVector2D(24.0f, 24.0f)))
126 Вызывает Set("AppIconPadding.Small", FMargin(4.0f, 4.0f, 0.0f, 0.0f))
131 Вызывает Set("Icons.TraceStore", new IMAGE_BRUSH_SVG("TraceStore", Icon16x16))
133 Вызывает Set("Icons.Expand", new CORE_IMAGE_BRUSH_SVG("Starship/Common/chevron-right", Icon16x16))
134 Вызывает Set("Icons.Expanded", new CORE_IMAGE_BRUSH_SVG("Starship/Common/chevron-down", Icon16x16))
136 Вызывает Set("Icons.AddWatchDir", new CORE_IMAGE_BRUSH_SVG("Starship/Common/folder-plus", Icon16x16))
137 Вызывает Set("Icons.RemoveWatchDir", new CORE_IMAGE_BRUSH_SVG("Starship/Common/delete", Icon16x16))
139 Вызывает Set("Icons.Online", new CORE_IMAGE_BRUSH_SVG("Starship/Common/check-circle", Icon16x16, FStyleColors::AccentGreen))
140 Вызывает Set("Icons.Offline", new CORE_IMAGE_BRUSH_SVG("Starship/Common/alert-triangle", Icon16x16, FStyleColors::Warning))
142 Вызывает Set("Icons.UTrace", new IMAGE_BRUSH_SVG("UTrace", Icon16x16))
143 Вызывает Set("Icons.UTraceStack", new IMAGE_BRUSH_SVG("UTrace", Icon16x16))
145 Вызывает Set("Icons.TraceServerStart", new CORE_IMAGE_BRUSH_SVG("Starship/Common/play", Icon16x16, FStyleColors::AccentGreen))
146 Вызывает Set("Icons.TraceServerStop", new CORE_IMAGE_BRUSH_SVG("Starship/Common/close", Icon16x16, FStyleColors::AccentRed))
148 Вызывает Set("Icons.Console", new CORE_IMAGE_BRUSH_SVG("Starship/Common/Console", Icon16x16))
153 Вызывает Set("Icons.Connection", new IMAGE_BRUSH_SVG("Connection", Icon16x16))
```

<a id="sym-984845"></a>

## DEFINE_LOG_CATEGORY

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Common/Log.cpp, строка 5 · prototype

```
DEFINE_LOG_CATEGORY(LogInsightsFrontend)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-984846"></a>

## LLM_DEFINE_TAG

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Common/Log.cpp, строка 7 · prototype

```
LLM_DEFINE_TAG(InsightsFrontend)
```

[Одноимённые определения макроса](macros.md#macro-1525)

<a id="sym-984847"></a>

## UE::Insights::FInsightsFrontendSettings::Defaults

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/InsightsFrontendSettings.cpp, строка 8 · prototype

```
FInsightsFrontendSettings UE::Insights::FInsightsFrontendSettings::Defaults(true)
```

Реализация для этой записи пока не установлена.

<a id="sym-984848"></a>

## UE::Insights::FInsightsFrontendSettings::FInsightsFrontendSettings

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/InsightsFrontendSettings.h, строка 17 · function

```
UE::Insights::FInsightsFrontendSettings::FInsightsFrontendSettings(bool bInIsDefault=false)
```

AST · строки 17–27

```
18 Инициализирует — : bIsEditing(false) , bIsDefault(bInIsDefault) , bAutoConnect(true) , bAutoStartAnalysis(false)
23 Если (!bIsDefault)
25   Вызывает LoadFromConfig()
```

<a id="sym-984849"></a>

## UE::Insights::FInsightsFrontendSettings::~FInsightsFrontendSettings

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/InsightsFrontendSettings.h, строка 29 · prototype

```
UE::Insights::FInsightsFrontendSettings::~FInsightsFrontendSettings()
```

Явное объявление · строки 29–29

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-984850"></a>

## UE::Insights::FInsightsFrontendSettings::LoadFromConfig

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/InsightsFrontendSettings.h, строка 31 · function

```
void UE::Insights::FInsightsFrontendSettings::LoadFromConfig()
```

AST · строки 31–42

```
33 Если (!FConfigContext::ReadIntoGConfig().Load(TEXT("UnrealInsightsFrontendSettings"), SettingsIni))
35   Завершает вызов без значения
38 Вызывает GConfig->GetBool(TEXT("Insights.SessionBrowser"), TEXT("AutoConnect"), bAutoConnect, SettingsIni)
39 Вызывает GConfig->GetBool(TEXT("Insights.SessionBrowser"), TEXT("AutoStartAnalysis"), bAutoStartAnalysis, SettingsIni)
40 Вызывает GConfig->GetString(TEXT("Insights.SessionBrowser"), TEXT("AutoStartAnalysisPlatform"), AutoStartAnalysisPlatform, SettingsIni)
41 Вызывает GConfig->GetString(TEXT("Insights.SessionBrowser"), TEXT("AutoStartAnalysisAppName"), AutoStartAnalysisAppName, SettingsIni)
```

<a id="sym-984851"></a>

## UE::Insights::FInsightsFrontendSettings::SaveToConfig

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/InsightsFrontendSettings.h, строка 44 · function

```
void UE::Insights::FInsightsFrontendSettings::SaveToConfig()
```

AST · строки 44–52

```
46 Вызывает GConfig->SetBool(TEXT("Insights.SessionBrowser"), TEXT("AutoConnect"), bAutoConnect, SettingsIni)
47 Вызывает GConfig->SetBool(TEXT("Insights.SessionBrowser"), TEXT("AutoStartAnalysis"), bAutoStartAnalysis, SettingsIni)
48 Вызывает GConfig->SetString(TEXT("Insights.SessionBrowser"), TEXT("AutoStartAnalysisPlatform"), *AutoStartAnalysisPlatform, SettingsIni)
49 Вызывает GConfig->SetString(TEXT("Insights.SessionBrowser"), TEXT("AutoStartAnalysisAppName"), *AutoStartAnalysisAppName, SettingsIni)
51 Вызывает GConfig->Flush(false, SettingsIni)
```

<a id="sym-984852"></a>

## UE::Insights::FInsightsFrontendSettings::EnterEditMode

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/InsightsFrontendSettings.h, строка 54 · function

```
void UE::Insights::FInsightsFrontendSettings::EnterEditMode()
```

Выполняет присваивание bIsEditing из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 54–57

```
56 Записывает в bIsEditing значение true
```

<a id="sym-984853"></a>

## UE::Insights::FInsightsFrontendSettings::ExitEditMode

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/InsightsFrontendSettings.h, строка 59 · function

```
void UE::Insights::FInsightsFrontendSettings::ExitEditMode()
```

Выполняет присваивание bIsEditing из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 59–62

```
61 Записывает в bIsEditing значение false
```

<a id="sym-984854"></a>

## UE::Insights::FInsightsFrontendSettings::IsEditing

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/InsightsFrontendSettings.h, строка 64 · function

```
const bool UE::Insights::FInsightsFrontendSettings::IsEditing() const
```

AST · строки 64–67

```
66 Возвращает bIsEditing
```

<a id="sym-984855"></a>

## UE::Insights::FInsightsFrontendSettings::GetDefaults

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/InsightsFrontendSettings.h, строка 69 · function

```
const FInsightsFrontendSettings & UE::Insights::FInsightsFrontendSettings::GetDefaults() const
```

Границы Ctags · строки 69–72

```
71 Возвращает Defaults
```

<a id="sym-984856"></a>

## UE::Insights::FInsightsFrontendSettings::ResetToDefaults

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/InsightsFrontendSettings.h, строка 74 · function

```
void UE::Insights::FInsightsFrontendSettings::ResetToDefaults()
```

Выполняет присваивание bAutoConnect из Defaults.bAutoConnect. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 74–77

```
76 Записывает в bAutoConnect значение Defaults.bAutoConnect
```

<a id="sym-984857"></a>

## UE::Insights::FInsightsFrontendSettings::IsAutoConnectEnabled

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/InsightsFrontendSettings.h, строка 81 · function

```
bool UE::Insights::FInsightsFrontendSettings::IsAutoConnectEnabled() const
```

AST · строки 81–81

```
81 Возвращает bAutoConnect
```

<a id="sym-984858"></a>

## UE::Insights::FInsightsFrontendSettings::SetAutoConnect

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/InsightsFrontendSettings.h, строка 82 · function

```
void UE::Insights::FInsightsFrontendSettings::SetAutoConnect(bool bOnOff)
```

Выполняет присваивание bAutoConnect из bOnOff. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 82–82

```
82 Записывает в bAutoConnect значение bOnOff
```

<a id="sym-984859"></a>

## UE::Insights::FInsightsFrontendSettings::SetAndSaveAutoConnect

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/InsightsFrontendSettings.h, строка 83 · function

```
void UE::Insights::FInsightsFrontendSettings::SetAndSaveAutoConnect(bool bOnOff)
```

Передаёт управление SET_AND_SAVE с аргументами bAutoConnect, bOnOff. Сам вызов записан как отдельная инструкция.

AST · строки 83–83

```
83 Вызывает SET_AND_SAVE(bAutoConnect, bOnOff)
```

<a id="sym-984860"></a>

## UE::Insights::FInsightsFrontendSettings::IsAutoStartAnalysisEnabled

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/InsightsFrontendSettings.h, строка 85 · function

```
bool UE::Insights::FInsightsFrontendSettings::IsAutoStartAnalysisEnabled() const
```

AST · строки 85–85

```
85 Возвращает bAutoStartAnalysis
```

<a id="sym-984861"></a>

## UE::Insights::FInsightsFrontendSettings::SetAutoStartAnalysis

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/InsightsFrontendSettings.h, строка 86 · function

```
void UE::Insights::FInsightsFrontendSettings::SetAutoStartAnalysis(bool bOnOff)
```

Выполняет присваивание bAutoStartAnalysis из bOnOff. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 86–86

```
86 Записывает в bAutoStartAnalysis значение bOnOff
```

<a id="sym-984862"></a>

## UE::Insights::FInsightsFrontendSettings::SetAndSaveAutoStartAnalysis

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/InsightsFrontendSettings.h, строка 87 · function

```
void UE::Insights::FInsightsFrontendSettings::SetAndSaveAutoStartAnalysis(bool bOnOff)
```

Передаёт управление SET_AND_SAVE с аргументами bAutoStartAnalysis, bOnOff. Сам вызов записан как отдельная инструкция.

AST · строки 87–87

```
87 Вызывает SET_AND_SAVE(bAutoStartAnalysis, bOnOff)
```

<a id="sym-984863"></a>

## UE::Insights::FInsightsFrontendSettings::GetAutoStartAnalysisPlatform

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/InsightsFrontendSettings.h, строка 89 · function

```
FString UE::Insights::FInsightsFrontendSettings::GetAutoStartAnalysisPlatform() const
```

AST · строки 89–89

```
89 Возвращает AutoStartAnalysisPlatform
```

<a id="sym-984864"></a>

## UE::Insights::FInsightsFrontendSettings::SetAutoStartAnalysisPlatform

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/InsightsFrontendSettings.h, строка 90 · function

```
void UE::Insights::FInsightsFrontendSettings::SetAutoStartAnalysisPlatform(const FString & Value)
```

Выполняет присваивание AutoStartAnalysisPlatform из Value. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 90–90

```
90 Записывает в AutoStartAnalysisPlatform значение Value
```

<a id="sym-984865"></a>

## UE::Insights::FInsightsFrontendSettings::SetAndSaveAutoStartAnalysisPlatform

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/InsightsFrontendSettings.h, строка 91 · function

```
void UE::Insights::FInsightsFrontendSettings::SetAndSaveAutoStartAnalysisPlatform(const FString & Value)
```

Передаёт управление SET_AND_SAVE с аргументами AutoStartAnalysisPlatform, Value. Сам вызов записан как отдельная инструкция.

AST · строки 91–91

```
91 Вызывает SET_AND_SAVE(AutoStartAnalysisPlatform, Value)
```

<a id="sym-984866"></a>

## UE::Insights::FInsightsFrontendSettings::GetAutoStartAnalysisAppName

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/InsightsFrontendSettings.h, строка 93 · function

```
FString UE::Insights::FInsightsFrontendSettings::GetAutoStartAnalysisAppName() const
```

AST · строки 93–93

```
93 Возвращает AutoStartAnalysisAppName
```

<a id="sym-984867"></a>

## UE::Insights::FInsightsFrontendSettings::SetAutoStartAnalysisAppName

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/InsightsFrontendSettings.h, строка 94 · function

```
void UE::Insights::FInsightsFrontendSettings::SetAutoStartAnalysisAppName(const FString & Value)
```

Выполняет присваивание AutoStartAnalysisAppName из Value. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 94–94

```
94 Записывает в AutoStartAnalysisAppName значение Value
```

<a id="sym-984868"></a>

## UE::Insights::FInsightsFrontendSettings::SetAndSaveAutoStartAnalysisAppName

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/InsightsFrontendSettings.h, строка 95 · function

```
void UE::Insights::FInsightsFrontendSettings::SetAndSaveAutoStartAnalysisAppName(const FString & Value)
```

Передаёт управление SET_AND_SAVE с аргументами AutoStartAnalysisAppName, Value. Сам вызов записан как отдельная инструкция.

AST · строки 95–95

```
95 Вызывает SET_AND_SAVE(AutoStartAnalysisAppName, Value)
```

<a id="sym-984869"></a>

## UE::Insights::FDiagnosticsSessionAnalyzer::OnAnalysisBegin

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/StoreService/DiagnosticsSessionAnalyzer.cpp, строка 13 · function

```
void UE::Insights::FDiagnosticsSessionAnalyzer::OnAnalysisBegin(const FOnAnalysisContext & Context)
```

AST · строки 13–19

```
15 Объявляет — auto& Builder = Context.InterfaceBuilder;
17 Вызывает Builder.RouteEvent(RouteId_Session, "Diagnostics", "Session")
18 Вызывает Builder.RouteEvent(RouteId_Session2, "Diagnostics", "Session2")
```

<a id="sym-984870"></a>

## UE::Insights::FDiagnosticsSessionAnalyzer::OnEvent

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/StoreService/DiagnosticsSessionAnalyzer.cpp, строка 21 · function

```
bool UE::Insights::FDiagnosticsSessionAnalyzer::OnEvent(uint16 RouteId,EStyle,const FOnEventContext & Context)
```

AST · строки 21–73

```
23 Вызывает LLM_SCOPE_BYNAME(TEXT("Insights/FDiagnosticsSessionAnalyzer"))
25 Объявляет — const FEventData& EventData = Context.EventData;
27 Выбор ветви — switch (RouteId)
29   Ветка RouteId_Session
31     Объявляет — const uint8* Attachment = EventData.GetAttachment();
32     Если (Attachment == nullptr)
34       Возвращает false
37     Объявляет — uint8 AppNameOffset = EventData.GetValue<uint8>("AppNameOffset");
38     Объявляет — uint8 CommandLineOffset = EventData.GetValue<uint8>("CommandLineOffset");
40     Записывает в Platform значение FString::ConstructFromPtrSize((const ANSICHAR*)Attachment, AppNameOffset)
42     Обновляет Attachment операцией += с AppNameOffset
43     Объявляет — int32 AppNameLength = CommandLineOffset - AppNameOffset;
44     Записывает в AppName значение FString::ConstructFromPtrSize((const ANSICHAR*)Attachment, AppNameLength)
46     Обновляет Attachment операцией += с AppNameLength
47     Объявляет — int32 CommandLineLength = EventData.GetAttachmentSize() - CommandLineOffset;
48     Записывает в CommandLine значение FString::ConstructFromPtrSize((const ANSICHAR*)Attachment, CommandLineLength)
50     Записывает в ConfigurationType значение (EBuildConfiguration) EventData.GetValue<uint8>("ConfigurationType")
51     Записывает в TargetType значение (EBuildTargetType) EventData.GetValue<uint8>("TargetType")
53     Возвращает false
55   Ветка RouteId_Session2
57     Вызывает EventData.GetString("Platform", Platform)
58     Вызывает EventData.GetString("AppName", AppName)
59     Вызывает EventData.GetString("ProjectName", ProjectName)
60     Вызывает EventData.GetString("BuildVersion", BuildVersion)
61     Вызывает EventData.GetString("Branch", Branch)
62     Вызывает EventData.GetString("EngineVersion", EngineVersion)
63     Вызывает EventData.GetString("CommandLine", CommandLine)
64     Вызывает EventData.GetString("VFSPaths", VFSPaths)
65     Записывает в Changelist значение EventData.GetValue<uint32>("Changelist", 0)
66     Записывает в ConfigurationType значение (EBuildConfiguration)EventData.GetValue<uint8>("ConfigurationType")
67     Записывает в TargetType значение (EBuildTargetType)EventData.GetValue<uint8>("TargetType")
68     Возвращает false
72 Возвращает true
```

<a id="sym-984871"></a>

## UE::Insights::FDiagnosticsSessionAnalyzer::OnAnalysisBegin

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/StoreService/DiagnosticsSessionAnalyzer.h, строка 15 · prototype

```
void UE::Insights::FDiagnosticsSessionAnalyzer::OnAnalysisBegin(const FOnAnalysisContext & Context)
```

[Разбор связанной реализации](symbols-0985.md#sym-984869)

<a id="sym-984872"></a>

## UE::Insights::FDiagnosticsSessionAnalyzer::OnEvent

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/StoreService/DiagnosticsSessionAnalyzer.h, строка 16 · prototype

```
bool UE::Insights::FDiagnosticsSessionAnalyzer::OnEvent(uint16 RouteId,EStyle,const FOnEventContext & Context)
```

[Разбор связанной реализации](symbols-0985.md#sym-984870)

<a id="sym-984873"></a>

## UE::Insights::FStoreBrowser::FStoreBrowser

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/StoreService/StoreBrowser.cpp, строка 27 · function

```
UE::Insights::FStoreBrowser::FStoreBrowser(TSharedRef<UE::Trace::FStoreConnection> InTraceStoreConnection)
```

AST · строки 27–32

```
28 Инициализирует — : TraceStoreConnection(InTraceStoreConnection)
30 Записывает в bRunning значение true
31 Записывает в Thread значение FRunnableThread::Create(this, TEXT("StoreBrowser"))
```

<a id="sym-984874"></a>

## UE::Insights::FStoreBrowser::~FStoreBrowser

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/StoreService/StoreBrowser.cpp, строка 36 · function

```
UE::Insights::FStoreBrowser::~FStoreBrowser()
```

AST · строки 36–45

```
38 Вызывает Stop()
40 Если (Thread)
42   Вызывает Thread->Kill(true)
43   Записывает в Thread значение nullptr
```

<a id="sym-984875"></a>

## UE::Insights::FStoreBrowser::Init

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/StoreService/StoreBrowser.cpp, строка 49 · function

```
bool UE::Insights::FStoreBrowser::Init()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 49–52

```
51 Возвращает true
```

<a id="sym-984876"></a>

## UE::Insights::FStoreBrowser::Run

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/StoreService/StoreBrowser.cpp, строка 56 · function

```
uint32 UE::Insights::FStoreBrowser::Run()
```

AST · строки 56–64

```
58 Цикл с условием — while (bRunning)
60   Вызывает FPlatformProcess::SleepNoStats(0.5f)
61   Вызывает UpdateTraces()
63 Возвращает 0
```

<a id="sym-984877"></a>

## UE::Insights::FStoreBrowser::Stop

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/StoreService/StoreBrowser.cpp, строка 68 · function

```
void UE::Insights::FStoreBrowser::Stop()
```

Выполняет присваивание bRunning из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 68–71

```
70 Записывает в bRunning значение false
```

<a id="sym-984878"></a>

## UE::Insights::FStoreBrowser::Exit

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/StoreService/StoreBrowser.cpp, строка 75 · function

```
void UE::Insights::FStoreBrowser::Exit()
```

Передаёт управление ResetTraces без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 75–78

```
77 Вызывает ResetTraces()
```

<a id="sym-984879"></a>

## UE::Insights::FStoreBrowser::Refresh

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/StoreService/StoreBrowser.cpp, строка 82 · function

```
void UE::Insights::FStoreBrowser::Refresh()
```

AST · строки 82–112

```
84 Если (AreSettingsLocked() || AreTracesLocked())
86   Завершает вызов без значения
89 Записывает в StoreChangeSerial значение 0
90 Записывает в StoreSettingsChangeSerial значение 0
93 Объявляет — FScopeLock Lock(&SettingsCriticalSection);
94 Записывает в SettingsChangeSerial значение 0
95 Вызывает Host.Reset()
96 Вызывает Version.Reset()
97 Вызывает StoreDirectory.Reset()
98 Вызывает WatchDirectories.Reset()
102 Объявляет — FScopeLock Lock(&TracesCriticalSection);
103 Записывает в TracesChangeSerial значение 0
104 Перебор — for (const TSharedPtr<FStoreBrowserTraceInfo>& Trace : Traces)
106   Записывает в Trace->MetadataUpdateCount значение 0
108 Вызывает Traces.Reset()
109 Вызывает TraceMap.Reset()
110 Вызывает LiveTraceMap.Reset()
```

<a id="sym-984880"></a>

## UE::Insights::FStoreBrowser::UpdateTraces

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/StoreService/StoreBrowser.cpp, строка 116 · function

```
void UE::Insights::FStoreBrowser::UpdateTraces()
```

AST · строки 116–518

```
118 Объявляет — UE::Trace::FStoreClient* StoreClient = TraceStoreConnection->GetStoreClient();
119 Если (!StoreClient)
121   Вызывает ResetTraces()
122   Завершает вызов без значения
125 Объявляет — UE::Insights::FStopwatch StopwatchTotal;
126 Вызывает StopwatchTotal.Start()
129 Если (Host.IsEmpty())
131   Объявляет — FScopeLock Lock(&SettingsCriticalSection);
132   Операция — SettingsChangeSerial++
133   Записывает в Host значение TraceStoreConnection->GetLastStoreHost()
139 Объявляет — EConnectionStatus PreviousConnectionStatus = ConnectionStatus;
141 Объявляет — bool bIsValid = StoreClient->IsValid();
142 Цикл с условием — while (!bIsValid && bRunning) // TODO: Perhaps a max reconnection attempts is needed?
144   Объявляет — constexpr EConnectionStatus ReconnectionFrequency = static_cast<EConnectionStatus>(5);
145   Объявляет — uint32 SecondsToSleep = static_cast<uint32>(ReconnectionFrequency);
146   Тело цикла — do
148     Вызывает FPlatformProcess::Sleep(1.0f)
149     Вызывает ConnectionStatus.store(static_cast<EConnectionStatus>(--SecondsToSleep))
146   Условие продолжения — (SecondsToSleep)
153   Записывает в bIsValid значение TraceStoreConnection->ReconnectToStore()
155   Если (bIsValid)
158     Вызывает Refresh()
161 Вызывает ConnectionStatus.store(bIsValid ? EConnectionStatus::Connected : EConnectionStatus::Connecting)
163 Если (!bIsValid)
166   Завершает вызов без значения
169 Если (ConnectionStatus == EConnectionStatus::Connected && (PreviousConnectionStatus != EConnectionStatus::Connected || StoreChangeSerial == 0))
173   Объявляет — FString StoreVersion;
175   Объявляет — FScopeLock StoreClientLock(&TraceStoreConnection->GetStoreClientCriticalSection());
176   Объявляет — const auto VersionResult = StoreClient->GetVersion();
178   Если (VersionResult)
180     Объявляет — TStringBuilder<128> VersionString;
181     Операция — VersionString << VersionResult->GetMajorVersion() << TEXT(".") << VersionResult->GetMinorVersion()
182     Если (!VersionResult->GetConfiguration().Equals("Release"))
184       Операция — VersionString << TEXT(" (") << VersionResult->GetConfiguration() << TEXT(")")
186     Записывает в StoreVersion значение VersionString.ToString()
188   Иначе
190     Записывает в StoreVersion значение TEXT("Unknown")
196   Объявляет — FScopeLock Lock(&SettingsCriticalSection);
197   Операция — SettingsChangeSerial++
198   Записывает в Host значение TraceStoreConnection->GetLastStoreHost()
199   Записывает в Version значение StoreVersion
206 Объявляет — uint32 NewStoreChangeSerial = 0;
207 Объявляет — uint32 NewStoreSettingsChangeSerial = 0;
208 Объявляет — FString NewStoreDirectory;
209 Объявляет — TArray<FString> NewWatchDirectories;
210 Объявляет — TOptional<uint32> NewStorePort, NewRecorderPort;
214 Объявляет — FScopeLock StoreClientLock(&TraceStoreConnection->GetStoreClientCriticalSection());
215 Объявляет — const UE::Trace::FStoreClient::FStatus* Status = StoreClient->GetStatus();
216 Если (Status)
218   Записывает в NewStoreChangeSerial значение Status->GetChangeSerial()
219   Записывает в NewStoreSettingsChangeSerial значение Status->GetSettingsSerial()
220   Если (StoreSettingsChangeSerial != NewStoreSettingsChangeSerial)
222     Записывает в NewStoreDirectory значение FString(Status->GetStoreDir())
223     Вызывает Status->GetWatchDirectories(NewWatchDirectories)
224     Записывает в NewStorePort значение Status->GetStorePort()
225     Записывает в NewRecorderPort значение Status->GetRecorderPort()
230 Если (StoreSettingsChangeSerial != NewStoreSettingsChangeSerial)
232   Записывает в StoreSettingsChangeSerial значение NewStoreSettingsChangeSerial
235   Объявляет — FScopeLock Lock(&SettingsCriticalSection);
236   Операция — SettingsChangeSerial++
237   Записывает в StoreDirectory значение NewStoreDirectory
238   Вызывает WatchDirectories.Empty()
239   Записывает в WatchDirectories значение NewWatchDirectories
240   Записывает в StorePort значение NewStorePort.Get(StorePort)
241   Записывает в RecorderPort значение NewRecorderPort.Get(RecorderPort)
244 Если (StoreChangeSerial != NewStoreChangeSerial)
246   Записывает в StoreChangeSerial значение NewStoreChangeSerial
250   Объявляет — TSet<uint32, DefaultKeyFuncs<uint32>, TInlineSetAllocator<4>> RemovedTraces;
251   Перебор — for (const TSharedPtr<FStoreBrowserTraceInfo>& Trace : Traces)
253     Объявляет — FScopeLock StoreClientLock(&TraceStoreConnection->GetStoreClientCriticalSection());
254     Объявляет — const UE::Trace::FStoreClient::FTraceInfo* TraceInfo = StoreClient->GetTraceInfoById(Trace->TraceId);
255     Если (TraceInfo == nullptr)
257       Вызывает RemovedTraces.Add(Trace->TraceId)
260   Если (RemovedTraces.Num() > 0)
262     Объявляет — FScopeLock Lock(&TracesCriticalSection);
263     Операция — TracesChangeSerial++
264     Вызывает Traces.RemoveAllSwap([&RemovedTraces](const TSharedPtr<FStoreBrowserTraceInfo>& Trace) { return RemovedTraces.Contains(Trace->TraceId); })
265     Перебор — for (const uint32& TraceId : RemovedTraces)
267       Вызывает TraceMap.Remove(TraceId)
274   Объявляет — TArray<TSharedPtr<FStoreBrowserTraceInfo>, TInlineAllocator<8>> AddedTraces;
275   Объявляет — int32 TraceCount = 0;
277   Объявляет — FScopeLock StoreClientLock(&TraceStoreConnection->GetStoreClientCriticalSection());
278   Записывает в TraceCount значение StoreClient->GetTraceCount()
280   Цикл — for (int32 TraceIndex = 0; TraceIndex < TraceCount; ++TraceIndex)
282     Объявляет — FScopeLock StoreClientLock(&TraceStoreConnection->GetStoreClientCriticalSection());
283     Объявляет — const UE::Trace::FStoreClient::FTraceInfo* TraceInfo = StoreClient->GetTraceInfo(TraceIndex);
284     Если (TraceInfo != nullptr)
286       Объявляет — const uint32 TraceId = TraceInfo->GetId();
287       Если (!TraceMap.Find(TraceId))
289         Объявляет — TSharedPtr<FStoreBrowserTraceInfo> TracePtr = MakeShared<FStoreBrowserTraceInfo>();
290         Объявляет — FStoreBrowserTraceInfo& Trace = *TracePtr;
292         Записывает в Trace.TraceId значение TraceId
294         Объявляет — const FUtf8StringView Utf8NameView = TraceInfo->GetName();
295         Записывает в Trace.Name значение FString(Utf8NameView)
296         Объявляет — FUtf8StringView Uri = TraceInfo->GetUri();
297         Если (Uri.Len() > 0)
299           Записывает в Trace.Uri значение FString(Uri)
301         Иначе
304           Записывает в Trace.Uri значение FPaths::SetExtension(FPaths::Combine(StoreDirectory, Trace.Name), TEXT(".utrace"))
305           Вызывает FPaths::MakePlatformFilename(Trace.Uri)
308         Записывает в Trace.Timestamp значение FStoreBrowserTraceInfo::ConvertTimestamp(TraceInfo->GetTimestamp())
309         Записывает в Trace.Size значение TraceInfo->GetSize()
311         Вызывает AddedTraces.Add(TracePtr)
314         Если (AddedTraces.Num() > 5)
316           Вызывает StoreClientLock.Unlock()
317           Объявляет — FScopeLock Lock(&TracesCriticalSection);
318           Операция — TracesChangeSerial++
319           Перебор — for (const TSharedPtr<FStoreBrowserTraceInfo>& AddedTracePtr : AddedTraces)
321             Вызывает Traces.Add(AddedTracePtr)
322             Вызывает TraceMap.Add(AddedTracePtr->TraceId, AddedTracePtr)
324           Вызывает AddedTraces.Reset()
329   Если (AddedTraces.Num() > 0)
331     Объявляет — FScopeLock Lock(&TracesCriticalSection);
332     Операция — TracesChangeSerial++
333     Перебор — for (TSharedPtr<FStoreBrowserTraceInfo> AddedTracePtr : AddedTraces)
335       Вызывает Traces.Add(AddedTracePtr)
336       Вызывает TraceMap.Add(AddedTracePtr->TraceId, AddedTracePtr)
343 Вызывает StopwatchTotal.Update()
344 Объявляет — const uint64 Step1 = StopwatchTotal.GetAccumulatedTimeMs();
348 Объявляет — TArray<uint32> NotLiveTraces;
350 Перебор — for (const auto& KV : LiveTraceMap)
352   Объявляет — const uint32 TraceId = KV.Key;
353   Объявляет — FStoreBrowserTraceInfo& Trace = *KV.Value;
355   Объявляет — FDateTime Timestamp(0);
356   Объявляет — uint64 Size = 0;
357   Вызывает ensure(Trace.bIsLive)
358   Объявляет — bool bIsLive = true;
359   Объявляет — uint32 IpAddress = 0;
361   Объявляет — FScopeLock StoreClientLock(&TraceStoreConnection->GetStoreClientCriticalSection());
363   Объявляет — const UE::Trace::FStoreClient::FTraceInfo* TraceInfo = StoreClient->GetTraceInfoById(TraceId);
364   Если (TraceInfo != nullptr)
366     Записывает в Timestamp значение FStoreBrowserTraceInfo::ConvertTimestamp(TraceInfo->GetTimestamp())
367     Записывает в Size значение TraceInfo->GetSize()
370   Объявляет — const UE::Trace::FStoreClient::FSessionInfo* SessionInfo = StoreClient->GetSessionInfoByTraceId(TraceId);
371   Если (SessionInfo != nullptr)
373     Записывает в bIsLive значение true
374     Записывает в IpAddress значение SessionInfo->GetIpAddress()
376   Иначе
378     Записывает в bIsLive значение false
381   Вызывает StoreClientLock.Unlock()
383   Если (!bIsLive || IpAddress != Trace.IpAddress || Timestamp != Trace.Timestamp || Size != Trace.Size)
385     Вызывает StoreClientLock.Unlock()
387     Объявляет — FScopeLock Lock(&TracesCriticalSection);
388     Операция — TracesChangeSerial++
389     Операция — Trace.ChangeSerial++
390     Записывает в Trace.Timestamp значение Timestamp
391     Записывает в Trace.Size значение Size
392     Записывает в Trace.bIsLive значение bIsLive
393     Записывает в Trace.IpAddress значение IpAddress
396   Если (!bIsLive)
398     Вызывает NotLiveTraces.Add(TraceId)
402 Перебор — for (const uint32 TraceId : NotLiveTraces)
404   Вызывает LiveTraceMap.Remove(TraceId)
408 Вызывает StopwatchTotal.Update()
409 Объявляет — const uint64 Step2 = StopwatchTotal.GetAccumulatedTimeMs();
413 Объявляет — uint32 SessionCount = 0;
415 Объявляет — FScopeLock StoreClientLock(&TraceStoreConnection->GetStoreClientCriticalSection());
416 Записывает в SessionCount значение StoreClient->GetSessionCount()
418 Цикл — for (uint32 SessionIndex = 0; SessionIndex < SessionCount; ++SessionIndex)
420   Объявляет — FScopeLock StoreClientLock(&TraceStoreConnection->GetStoreClientCriticalSection());
421   Объявляет — const UE::Trace::FStoreClient::FSessionInfo* SessionInfo = StoreClient->GetSessionInfo(SessionIndex);
422   Если (SessionInfo != nullptr)
424     Объявляет — const uint32 TraceId = SessionInfo->GetTraceId();
425     Если (!LiveTraceMap.Find(TraceId))
427       Объявляет — TSharedPtr<FStoreBrowserTraceInfo>* TracePtrPtr = TraceMap.Find(TraceId);
428       Если (TracePtrPtr)
431         Вызывает LiveTraceMap.Add(TraceId, *TracePtrPtr)
433         Объявляет — const uint32 IpAddress = SessionInfo->GetIpAddress();
435         Объявляет — FDateTime Timestamp(0);
436         Объявляет — uint64 Size = 0;
437         Объявляет — const UE::Trace::FStoreClient::FTraceInfo* TraceInfo = StoreClient->GetTraceInfoById(TraceId);
438         Если (TraceInfo != nullptr)
440           Записывает в Timestamp значение FStoreBrowserTraceInfo::ConvertTimestamp(TraceInfo->GetTimestamp())
441           Записывает в Size значение TraceInfo->GetSize()
444         Объявляет — FStoreBrowserTraceInfo& Trace = **TracePtrPtr;
446         Вызывает StoreClientLock.Unlock()
447         Объявляет — FScopeLock Lock(&TracesCriticalSection);
448         Операция — TracesChangeSerial++
449         Операция — Trace.ChangeSerial++
450         Записывает в Trace.Timestamp значение Timestamp
451         Записывает в Trace.Size значение Size
452         Записывает в Trace.bIsLive значение true
453         Записывает в Trace.IpAddress значение IpAddress
460 Вызывает StopwatchTotal.Update()
461 Объявляет — const uint64 Step3 = StopwatchTotal.GetAccumulatedTimeMs();
465 Объявляет — UE::Insights::FStopwatch Stopwatch;
466 Вызывает Stopwatch.Start()
468 Объявляет — TArray<TSharedPtr<FStoreBrowserTraceInfo>> TracesToUpdate;
470 Перебор — for (const TSharedPtr<FStoreBrowserTraceInfo>& TraceInfo : Traces)
472   Если (TraceInfo->MetadataUpdateCount > 0)
474     Вызывает TracesToUpdate.Add(TraceInfo)
479 Вызывает TracesToUpdate.Sort([](const TSharedPtr<FStoreBrowserTraceInfo>& A, const TSharedPtr<FStoreBrowserTraceInfo>& B) { return A->Timestamp.GetTicks() > B->Timestamp.GetTicks(); })
484 Ветка препроцессора — #if 0
485   Перебор — for (TSharedPtr<FStoreBrowserTraceInfo>& Trace : TracesToUpdate)
487     Вызывает UpdateMetadata(Trace)
489   Ветка препроцессора — #else
490     Если (TracesToUpdate.Num() > 0)
492       Вызывает UE_LOGF(LogInsightsFrontend, Log, "[StoreBrowser] Starting metadata update for %d trace(s).", TracesToUpdate.Num())
493       Вызывает ParallelFor(TracesToUpdate.Num(), [this, &TracesToUpdate](uint32 Index) { UpdateMetadata(TracesToUpdate[Index]); }, EParallelForFlags::BackgroundPriority)
501 Вызывает Stopwatch.Stop()
502 Если (TracesToUpdate.Num() > 0)
504   Вызывает UE_LOGF(LogInsightsFrontend, Log, "[StoreBrowser] Metadata updated in %llu ms for %d trace(s) (~%llu ms/trace).", Stopwatch.GetAccumulatedTimeMs(), TracesToUpdate.Num(), Stopwatch.GetAccumulatedTimeMs() / TracesToUpdate.Num())
511 Вызывает StopwatchTotal.Stop()
512 Объявляет — const uint64 TotalTime = StopwatchTotal.GetAccumulatedTimeMs();
513 Если (TotalTime > 100)
515   Вызывает UE_LOGF(LogInsightsFrontend, Log, "[StoreBrowser] Updated in %llu ms (%llu + %llu + %llu + %llu).", TotalTime, Step1, Step2 - Step1, Step3 - Step2, TotalTime - Step3)
```

<a id="sym-984881"></a>

## UE::Insights::FStoreBrowser::UpdateTraces::__anon5f21e3120102

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/StoreService/StoreBrowser.cpp, строка 264 · function

```
UE::Insights::FStoreBrowser::UpdateTraces::__anon5f21e3120102(const TSharedPtr<FStoreBrowserTraceInfo>& Trace)
```

Лямбда AST · строки 264–264

```
264 Захват лямбды — [&RemovedTraces]
264 Возвращает RemovedTraces.Contains(Trace->TraceId)
```

<a id="sym-984882"></a>

## UE::Insights::FStoreBrowser::UpdateTraces::__anon5f21e3120202

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/StoreService/StoreBrowser.cpp, строка 480 · function

```
UE::Insights::FStoreBrowser::UpdateTraces::__anon5f21e3120202(const TSharedPtr<FStoreBrowserTraceInfo>& A, const TSharedPtr<FStoreBrowserTraceInfo>& B)
```

Лямбда AST · строки 480–482

```
479 Захват лямбды — []
481 Возвращает A->Timestamp.GetTicks() > B->Timestamp.GetTicks()
```

<a id="sym-984883"></a>

## UE::Insights::FStoreBrowser::UpdateTraces::__anon5f21e3120302

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/StoreService/StoreBrowser.cpp, строка 494 · function

```
UE::Insights::FStoreBrowser::UpdateTraces::__anon5f21e3120302(uint32 Index)
```

Лямбда AST · строки 494–496

```
493 Захват лямбды — [this, &TracesToUpdate]
495 Вызывает UpdateMetadata(TracesToUpdate[Index])
```

<a id="sym-984884"></a>

## UE::Insights::FStoreBrowser::ResetTraces

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/StoreService/StoreBrowser.cpp, строка 522 · function

```
void UE::Insights::FStoreBrowser::ResetTraces()
```

AST · строки 522–535

```
524 Если (Traces.Num() > 0)
526   Объявляет — FScopeLock Lock(&TracesCriticalSection);
527   Операция — TracesChangeSerial++
528   Перебор — for (const TSharedPtr<FStoreBrowserTraceInfo>& Trace : Traces)
530     Записывает в Trace->MetadataUpdateCount значение 0
532   Вызывает Traces.Reset()
533   Вызывает TraceMap.Reset()
```

<a id="sym-984885"></a>

## UE::Insights::FStoreBrowser::UpdateMetadata

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/StoreService/StoreBrowser.cpp, строка 539 · function

```
void UE::Insights::FStoreBrowser::UpdateMetadata(TSharedPtr<FStoreBrowserTraceInfo> TraceInfoPtr)
```

AST · строки 539–667

```
541 Объявляет — FStoreBrowserTraceInfo& Trace = *TraceInfoPtr;
542 Если (Trace.MetadataUpdateCount == 0)
544   Завершает вызов без значения
547 Объявляет — UE::Trace::FStoreClient* StoreClient = TraceStoreConnection->GetStoreClient();
548 Если (!StoreClient)
550   Завершает вызов без значения
553 Вызывает FPlatformProcess::SleepNoStats(0.0f)
555 Объявляет — FScopeLock StoreClientLock(&TraceStoreConnection->GetStoreClientCriticalSection());
556 Объявляет — UE::Trace::FStoreClient::FTraceData TraceData = StoreClient->ReadTrace(Trace.TraceId);
557 Вызывает StoreClientLock.Unlock()
558 Если (!TraceData)
560   Завершает вызов без значения
563 Операция — struct FDataStream : public UE::Trace::IInDataStream { enum class EReadStatus { Ready = 0, StoppedByReadSizeLimit, StoppedByTimeLimit, Cancelled }; virtual int32 Read(void* Data, uint32 Size) override { if (BytesRead >= 1024 * 1024) { Status = EReadStatus::StoppedByReadSizeLimit; return 0; } if (Trace->MetadataUpdateCount == 0) { Status = EReadStatus::Cancelled; return 0; } Stopwatch.Update(); if (Stopwatch.GetAccumulatedTime() > TimeLimit) { Status = EReadStatus::StoppedByTimeLimit; return 0; } const int32 InnerBytesRead = Inner->Read(Data, Size); BytesRead += InnerBytesRead; return InnerBytesRead; } virtual void Close() override { Inner->Close(); } UE::Trace::IInDataStream* Inner; FStoreBrowserTraceInfo* Trace; double TimeLimit = 1.0; // [seconds] UE::Insights::FStopwatch Stopwatch; int32 BytesRead = 0; EReadStatus Status = EReadStatus::Ready; }
613 Объявляет — FDataStream DataStream;
614 Записывает в DataStream.Inner значение TraceData.Get()
615 Записывает в DataStream.Trace значение &Trace
616 Записывает в DataStream.TimeLimit значение 1.0 + (double)(Trace.MetadataUpdateCount - 1) * 2.0
617 Вызывает DataStream.Stopwatch.Start()
619 Объявляет — FDiagnosticsSessionAnalyzer Analyzer;
620 Объявляет — UE::Trace::FAnalysisContext Context;
621 Вызывает Context.AddAnalyzer(Analyzer)
622 Вызывает Context.Process(DataStream).Wait()
624 Вызывает TraceData.Reset()
625 Записывает в DataStream.Inner значение nullptr
628 Если (Trace.MetadataUpdateCount != 0)
630   Объявляет — FScopeLock Lock(&TracesCriticalSection);
632   Если (Analyzer.Platform.Len() != 0)
634     Операция — TracesChangeSerial++
635     Операция — Trace.ChangeSerial++
636     Записывает в Trace.Platform значение Analyzer.Platform
637     Записывает в Trace.AppName значение Analyzer.AppName
638     Записывает в Trace.ProjectName значение Analyzer.ProjectName
639     Записывает в Trace.ConfigurationType значение static_cast<EBuildConfiguration>(Analyzer.ConfigurationType)
640     Записывает в Trace.TargetType значение static_cast<EBuildTargetType>(Analyzer.TargetType)
641     Записывает в Trace.BuildVersion значение Analyzer.BuildVersion
642     Записывает в Trace.Branch значение Analyzer.Branch
643     Записывает в Trace.Changelist значение Analyzer.Changelist
644     Записывает в Trace.EngineVersion значение Analyzer.EngineVersion
645     Записывает в Trace.CommandLine значение Analyzer.CommandLine
646     Записывает в Trace.VFSPaths значение Analyzer.VFSPaths
649   Если (DataStream.Status == FDataStream::EReadStatus::StoppedByTimeLimit)
652     Операция — ++Trace.MetadataUpdateCount
653     Если (Trace.MetadataUpdateCount > 5)
655       Записывает в Trace.MetadataUpdateCount значение 0
658   Иначе
660     Записывает в Trace.MetadataUpdateCount значение 0
664 Вызывает DataStream.Stopwatch.Stop()
665 Вызывает UE_LOGF(LogInsightsFrontend, Log, "[StoreBrowser] Metadata updated in %llu ms for trace \"%ls\"", DataStream.Stopwatch.GetAccumulatedTimeMs(), *Trace.Name)
```

<a id="sym-984886"></a>

## UE::Insights::FStoreBrowser::UpdateMetadata::FDataStream::Read

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/StoreService/StoreBrowser.cpp, строка 573 · function

```
int32 UE::Insights::FStoreBrowser::UpdateMetadata::FDataStream::Read(void * Data,uint32 Size)
```

AST · строки 573–598

```
575 Если (BytesRead >= 1024 * 1024)
577   Записывает в Status значение EReadStatus::StoppedByReadSizeLimit
578   Возвращает 0
581 Если (Trace->MetadataUpdateCount == 0)
583   Записывает в Status значение EReadStatus::Cancelled
584   Возвращает 0
587 Вызывает Stopwatch.Update()
588 Если (Stopwatch.GetAccumulatedTime() > TimeLimit)
590   Записывает в Status значение EReadStatus::StoppedByTimeLimit
591   Возвращает 0
594 Объявляет — const int32 InnerBytesRead = Inner->Read(Data, Size);
595 Обновляет BytesRead операцией += с InnerBytesRead
597 Возвращает InnerBytesRead
```

<a id="sym-984887"></a>

## UE::Insights::FStoreBrowser::UpdateMetadata::FDataStream::Close

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/StoreService/StoreBrowser.cpp, строка 600 · function

```
void UE::Insights::FStoreBrowser::UpdateMetadata::FDataStream::Close()
```

Передаёт управление Inner->Close без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 600–603

```
602 Вызывает Inner->Close()
```

<a id="sym-984888"></a>

## UE::Insights::FStoreBrowserTraceInfo::FStoreBrowserTraceInfo

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/StoreService/StoreBrowser.h, строка 52 · prototype

```
UE::Insights::FStoreBrowserTraceInfo::FStoreBrowserTraceInfo()
```

Явное объявление · строки 52–52

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-984889"></a>

## UE::Insights::FStoreBrowserTraceInfo::ConvertTimestamp

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/StoreService/StoreBrowser.h, строка 54 · function

```
FDateTime UE::Insights::FStoreBrowserTraceInfo::ConvertTimestamp(uint64 InTimestamp)
```

AST · строки 54–57

```
56 Возвращает FDateTime(static_cast<int64>(InTimestamp))
```

<a id="sym-984890"></a>

## UE::Insights::FStoreBrowser::FStoreBrowser

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/StoreService/StoreBrowser.h, строка 67 · prototype

```
UE::Insights::FStoreBrowser::FStoreBrowser(TSharedRef<UE::Trace::FStoreConnection> InTraceStoreConnection)
```

[Разбор связанной реализации](symbols-0985.md#sym-984873)

<a id="sym-984891"></a>

## UE::Insights::FStoreBrowser::~FStoreBrowser

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/StoreService/StoreBrowser.h, строка 68 · prototype

```
UE::Insights::FStoreBrowser::~FStoreBrowser()
```

[Разбор связанной реализации](symbols-0985.md#sym-984874)

<a id="sym-984892"></a>

## UE::Insights::FStoreBrowser::Init

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/StoreService/StoreBrowser.h, строка 73 · prototype

```
bool UE::Insights::FStoreBrowser::Init()
```

[Разбор связанной реализации](symbols-0985.md#sym-984875)

<a id="sym-984893"></a>

## UE::Insights::FStoreBrowser::Run

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/StoreService/StoreBrowser.h, строка 74 · prototype

```
uint32 UE::Insights::FStoreBrowser::Run()
```

[Разбор связанной реализации](symbols-0985.md#sym-984876)

<a id="sym-984894"></a>

## UE::Insights::FStoreBrowser::Stop

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/StoreService/StoreBrowser.h, строка 75 · prototype

```
void UE::Insights::FStoreBrowser::Stop()
```

[Разбор связанной реализации](symbols-0985.md#sym-984877)

<a id="sym-984895"></a>

## UE::Insights::FStoreBrowser::Exit

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/StoreService/StoreBrowser.h, строка 76 · prototype

```
void UE::Insights::FStoreBrowser::Exit()
```

[Разбор связанной реализации](symbols-0985.md#sym-984878)

<a id="sym-984896"></a>

## UE::Insights::FStoreBrowser::IsRunning

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/StoreService/StoreBrowser.h, строка 95 · function

```
bool UE::Insights::FStoreBrowser::IsRunning() const
```

AST · строки 95–95

```
95 Возвращает bRunning
```

<a id="sym-984897"></a>

## UE::Insights::FStoreBrowser::GetConnectionStatus

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/StoreService/StoreBrowser.h, строка 96 · function

```
EConnectionStatus UE::Insights::FStoreBrowser::GetConnectionStatus() const
```

AST · строки 96–96

```
96 Возвращает ConnectionStatus
```

<a id="sym-984898"></a>

## UE::Insights::FStoreBrowser::AreSettingsLocked

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/StoreService/StoreBrowser.h, строка 98 · function

```
bool UE::Insights::FStoreBrowser::AreSettingsLocked() const
```

AST · строки 98–98

```
98 Возвращает bSettingsLocked
```

<a id="sym-984899"></a>

## UE::Insights::FStoreBrowser::LockSettings

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/StoreService/StoreBrowser.h, строка 99 · function

```
void UE::Insights::FStoreBrowser::LockSettings()
```

AST · строки 99–99

```
99 Вызывает check(!bSettingsLocked)
99 Записывает в bSettingsLocked значение true
99 Вызывает SettingsCriticalSection.Lock()
```

<a id="sym-984900"></a>

## UE::Insights::FStoreBrowser::UnlockSettings

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/StoreService/StoreBrowser.h, строка 100 · function

```
void UE::Insights::FStoreBrowser::UnlockSettings()
```

AST · строки 100–100

```
100 Вызывает check(bSettingsLocked)
100 Записывает в bSettingsLocked значение false
100 Вызывает SettingsCriticalSection.Unlock()
```

<a id="sym-984901"></a>

## UE::Insights::FStoreBrowser::GetSettingsChangeSerial

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/StoreService/StoreBrowser.h, строка 101 · function

```
uint32 UE::Insights::FStoreBrowser::GetSettingsChangeSerial() const
```

AST · строки 101–101

```
101 Вызывает check(bSettingsLocked)
101 Возвращает SettingsChangeSerial
```

<a id="sym-984902"></a>

## UE::Insights::FStoreBrowser::GetHost

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/StoreService/StoreBrowser.h, строка 102 · function

```
const FString & UE::Insights::FStoreBrowser::GetHost() const
```

Границы Ctags · строки 102–102

```
102 Вызывает check(bSettingsLocked)
102 Возвращает Host
```

<a id="sym-984903"></a>

## UE::Insights::FStoreBrowser::GetVersion

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/StoreService/StoreBrowser.h, строка 103 · function

```
const FString & UE::Insights::FStoreBrowser::GetVersion() const
```

Границы Ctags · строки 103–103

```
103 Вызывает check(bSettingsLocked)
103 Возвращает Version
```

<a id="sym-984904"></a>

## UE::Insights::FStoreBrowser::GetRecorderPort

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/StoreService/StoreBrowser.h, строка 104 · function

```
uint32 UE::Insights::FStoreBrowser::GetRecorderPort() const
```

AST · строки 104–104

```
104 Вызывает check(bSettingsLocked)
104 Возвращает RecorderPort
```

<a id="sym-984905"></a>

## UE::Insights::FStoreBrowser::GetStorePort

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/StoreService/StoreBrowser.h, строка 105 · function

```
uint32 UE::Insights::FStoreBrowser::GetStorePort() const
```

AST · строки 105–105

```
105 Вызывает check(bSettingsLocked)
105 Возвращает StorePort
```

<a id="sym-984906"></a>

## UE::Insights::FStoreBrowser::GetStoreDirectory

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/StoreService/StoreBrowser.h, строка 106 · function

```
const FString & UE::Insights::FStoreBrowser::GetStoreDirectory() const
```

Границы Ctags · строки 106–106

```
106 Вызывает check(bSettingsLocked)
106 Возвращает StoreDirectory
```

<a id="sym-984907"></a>

## UE::Insights::FStoreBrowser::GetWatchDirectories

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/StoreService/StoreBrowser.h, строка 107 · function

```
const TArray<FString> & UE::Insights::FStoreBrowser::GetWatchDirectories() const
```

Границы Ctags · строки 107–107

```
107 Вызывает check(bSettingsLocked)
107 Возвращает WatchDirectories
```

<a id="sym-984908"></a>

## UE::Insights::FStoreBrowser::AreTracesLocked

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/StoreService/StoreBrowser.h, строка 109 · function

```
bool UE::Insights::FStoreBrowser::AreTracesLocked() const
```

AST · строки 109–109

```
109 Возвращает bTracesLocked
```

<a id="sym-984909"></a>

## UE::Insights::FStoreBrowser::LockTraces

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/StoreService/StoreBrowser.h, строка 110 · function

```
void UE::Insights::FStoreBrowser::LockTraces()
```

AST · строки 110–110

```
110 Вызывает check(!bTracesLocked)
110 Записывает в bTracesLocked значение true
110 Вызывает TracesCriticalSection.Lock()
```

<a id="sym-984910"></a>

## UE::Insights::FStoreBrowser::UnlockTraces

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/StoreService/StoreBrowser.h, строка 111 · function

```
void UE::Insights::FStoreBrowser::UnlockTraces()
```

AST · строки 111–111

```
111 Вызывает check(bTracesLocked)
111 Записывает в bTracesLocked значение false
111 Вызывает TracesCriticalSection.Unlock()
```

<a id="sym-984911"></a>

## UE::Insights::FStoreBrowser::GetTracesChangeSerial

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/StoreService/StoreBrowser.h, строка 112 · function

```
uint32 UE::Insights::FStoreBrowser::GetTracesChangeSerial() const
```

AST · строки 112–112

```
112 Вызывает check(bTracesLocked)
112 Возвращает TracesChangeSerial
```

<a id="sym-984912"></a>

## UE::Insights::FStoreBrowser::GetTraces

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/StoreService/StoreBrowser.h, строка 113 · function

```
const TArray<TSharedPtr<FStoreBrowserTraceInfo>> & UE::Insights::FStoreBrowser::GetTraces() const
```

Границы Ctags · строки 113–113

```
113 Вызывает check(bTracesLocked)
113 Возвращает Traces
```

<a id="sym-984913"></a>

## UE::Insights::FStoreBrowser::GetTraceMap

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/StoreService/StoreBrowser.h, строка 114 · function

```
const TMap<uint32,TSharedPtr<FStoreBrowserTraceInfo>> & UE::Insights::FStoreBrowser::GetTraceMap() const
```

Границы Ctags · строки 114–114

```
114 Вызывает check(bTracesLocked)
114 Возвращает TraceMap
```

<a id="sym-984914"></a>

## UE::Insights::FStoreBrowser::Refresh

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/StoreService/StoreBrowser.h, строка 116 · prototype

```
void UE::Insights::FStoreBrowser::Refresh()
```

[Разбор связанной реализации](symbols-0985.md#sym-984879)

<a id="sym-984915"></a>

## UE::Insights::FStoreBrowser::UpdateTraces

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/StoreService/StoreBrowser.h, строка 119 · prototype

```
void UE::Insights::FStoreBrowser::UpdateTraces()
```

[Разбор связанной реализации](symbols-0985.md#sym-984880)

<a id="sym-984916"></a>

## UE::Insights::FStoreBrowser::ResetTraces

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/StoreService/StoreBrowser.h, строка 120 · prototype

```
void UE::Insights::FStoreBrowser::ResetTraces()
```

[Разбор связанной реализации](symbols-0985.md#sym-984884)

<a id="sym-984917"></a>

## UE::Insights::FStoreBrowser::UpdateMetadata

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/StoreService/StoreBrowser.h, строка 122 · prototype

```
void UE::Insights::FStoreBrowser::UpdateMetadata(TSharedPtr<FStoreBrowserTraceInfo> TraceInfoPtr)
```

[Разбор связанной реализации](symbols-0985.md#sym-984885)

<a id="sym-984918"></a>

## UE::Insights::FTraceServerControl::FTraceServerControl

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/StoreService/TraceServerControl.cpp, строка 32 · function

```
UE::Insights::FTraceServerControl::FTraceServerControl(const TCHAR * InHost,uint32 InPort,FName InStyleSet)
```

AST · строки 32–38

```
33 Инициализирует — : Host(InHost) , Port(InPort) , StyleSet(InStyleSet)
37 Записывает в bIsLocalHost значение Host.Equals(TEXT("127.0.0.1")) || Host.Equals(TEXT("localhost"))
```

<a id="sym-984919"></a>

## UE::Insights::FTraceServerControl::~FTraceServerControl

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/StoreService/TraceServerControl.cpp, строка 42 · function

```
UE::Insights::FTraceServerControl::~FTraceServerControl()
```

AST · строки 42–46

```
44 Записывает в bIsCancelRequested значение true
45 Объявляет — FScopeLock _(&AsyncTaskLock);
```

<a id="sym-984920"></a>

## UE::Insights::FTraceServerControl::MakeMenu

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/StoreService/TraceServerControl.cpp, строка 52 · function

```
BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION void UE::Insights::FTraceServerControl::MakeMenu(FMenuBuilder & Builder)
```

AST · строки 52–126

```
55 Если (!Client)
57   Записывает в Client значение (UE::Trace::FStoreClient::Create(*Host, Port))
58   Если (Client)
60     Вызывает ChangeState(EState::NotConnected, EState::Connected)
65 Если (State.load(std::memory_order_relaxed) == EState::Connected)
67   Вызывает TriggerStatusUpdate()
70 Если (bIsLocalHost)
72   Вызывает Builder.BeginSection("LocalTraceServer", LOCTEXT("Section_LocalServer", "Local Trace Server"))
74 Иначе
76   Вызывает Builder.BeginSection("TraceServer", FText::Format(LOCTEXT("Section_RemoteServer", "Remote Trace Server '{0}'"), FText::FromString(Host)))
78 Вызывает Builder.AddMenuEntry( TAttribute<FText>::CreateLambda([this] { FScopeLock _(&StringsLock); return FText::FromString(StatusString.IsEmpty() ? TEXT("Not running") : StatusString); }), FText::GetEmpty(), FSlateIcon(), FUIAction(FExecuteAction(), FCanExecuteAction::CreateLambda([]() { return false; })), NAME_None, EUserInterfaceActionType::Button )
86 Если (bIsLocalHost)
88   Вызывает Builder.AddMenuEntry( LOCTEXT("ServerControlSponsoredLabel", "Sponsored Mode"), LOCTEXT("ServerControlSponsoredTooltip", "In sponsored mode the server only runs as long as local processes that uses it are alive."), FSlateIcon(), //? FUIAction( FExecuteAction::CreateRaw(this, &FTraceServerControl::OnSponsored_Changed), FCanExecuteAction::CreateRaw(this, &FTraceServerControl::AreControlsEnabled), FGetActionCheckState::CreateLambda([this](){ return IsSponsored() ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; }) ), NAME_None, EUserInterfaceActionType::ToggleButton )
101   Вызывает Builder.AddMenuEntry( LOCTEXT("ServerControlStartLabel", "Start"), LOCTEXT("ServerControlStartTooltip", "Starts the Trace Server"), FSlateIcon(StyleSet, "Icons.TraceServerStart"), FUIAction( FExecuteAction::CreateRaw(this, &FTraceServerControl::OnStart_Clicked), FCanExecuteAction::CreateRaw(this, &FTraceServerControl::CanServerBeStarted) ), NAME_None, EUserInterfaceActionType::Button )
113   Вызывает Builder.AddMenuEntry( LOCTEXT("ServerControlStopLabel", "Stop"), LOCTEXT("ServerControlStopTooltip", "Stops the Trace Server. Any running traces will be canceled."), FSlateIcon(StyleSet, "Icons.TraceServerStop"), FUIAction( FExecuteAction::CreateRaw(this, &FTraceServerControl::OnStop_Clicked), FCanExecuteAction::CreateRaw(this, &FTraceServerControl::CanServerBeStopped) ), NAME_None, EUserInterfaceActionType::Button )
125 Вызывает Builder.EndSection()
```

<a id="sym-984921"></a>

## UE::Insights::FTraceServerControl::MakeMenu::__anone226b1680102

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/StoreService/TraceServerControl.cpp, строка 79 · function

```
UE::Insights::FTraceServerControl::MakeMenu::__anone226b1680102
```

Лямбда AST · строки 79–79

```
79 Захват лямбды — [this]
79 Объявляет — FScopeLock _(&StringsLock);
79 Возвращает FText::FromString(StatusString.IsEmpty() ? TEXT("Not running") : StatusString)
```

<a id="sym-984922"></a>

## UE::Insights::FTraceServerControl::MakeMenu::__anone226b1680202

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/StoreService/TraceServerControl.cpp, строка 82 · function

```
UE::Insights::FTraceServerControl::MakeMenu::__anone226b1680202()
```

Лямбда AST · строки 82–82

```
82 Захват лямбды — []
82 Возвращает false
```

<a id="sym-984923"></a>

## UE::Insights::FTraceServerControl::MakeMenu::__anone226b1680302

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/StoreService/TraceServerControl.cpp, строка 95 · function

```
UE::Insights::FTraceServerControl::MakeMenu::__anone226b1680302()
```

Лямбда AST · строки 95–95

```
95 Захват лямбды — [this]
95 Возвращает IsSponsored() ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-984924"></a>

## UE::Insights::LexState

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/StoreService/TraceServerControl.cpp, строка 132 · function

```
END_SLATE_FUNCTION_BUILD_OPTIMIZATION const TCHAR * UE::Insights::LexState(FTraceServerControl::EState state)
```

AST · строки 132–143

```
134 Выбор ветви — switch (state)
136   Ветка FTraceServerControl::EState::NotConnected
136     Возвращает TEXT("NotConnected")
137   Ветка FTraceServerControl::EState::Connecting
137     Возвращает TEXT("Connecting")
138   Ветка FTraceServerControl::EState::Connected
138     Возвращает TEXT("Connected")
139   Ветка FTraceServerControl::EState::CheckStatus
139     Возвращает TEXT("CheckStatus")
140   Ветка FTraceServerControl::EState::Command
140     Возвращает TEXT("Command")
141   Ветка default
141     Возвращает TEXT("Unknown")
```

<a id="sym-984925"></a>

## UE::Insights::FTraceServerControl::ChangeState

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/StoreService/TraceServerControl.cpp, строка 147 · function

```
bool UE::Insights::FTraceServerControl::ChangeState(EState Expected,EState ChangeTo,uint32 Attempts)
```

AST с фрагментами · строки 147–161

```
149 Цикл с условием — while (Attempts-- > 0)
151   Объявляет — const bool bChanged = State.compare_exchange_strong(Expected, ChangeTo);
152   Если (bChanged)
154     Вызывает UE_LOGF(LogInsights, VeryVerbose, "Changing state from '%ls' -> '%ls'", LexState(Expected), LexState(ChangeTo))
155     Возвращает true
157   Вызывает UE_LOGF(LogInsights, VeryVerbose, "Busy wait for '%ls'...", LexState(Expected))
158   Вызывает FPlatformProcess::Sleep(0.25)
160 Возвращает false
```

<a id="sym-984926"></a>

## UE::Insights::FTraceServerControl::TriggerStatusUpdate

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/StoreService/TraceServerControl.cpp, строка 165 · function

```
void UE::Insights::FTraceServerControl::TriggerStatusUpdate()
```

AST · строки 165–181

```
167 Объявляет — FGraphEventRef CheckStatusTask = FFunctionGraphTask::CreateAndDispatchWhenReady([this] { if (bIsCancelRequested) { return; } FScopeLock _(&AsyncTaskLock); if (ChangeState(EState::Connected, EState::CheckStatus, GStateChangeRetries)) { UpdateStatus(); ChangeState(EState::CheckStatus, EState::Connected); } });
```

<a id="sym-984927"></a>

## UE::Insights::FTraceServerControl::TriggerStatusUpdate::__anone226b1680402

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/StoreService/TraceServerControl.cpp, строка 168 · function

```
UE::Insights::FTraceServerControl::TriggerStatusUpdate::__anone226b1680402
```

Лямбда AST · строки 168–180

```
167 Захват лямбды — [this]
169 Если (bIsCancelRequested)
171   Завершает вызов без значения
173 Объявляет — FScopeLock _(&AsyncTaskLock);
175 Если (ChangeState(EState::Connected, EState::CheckStatus, GStateChangeRetries))
177   Вызывает UpdateStatus()
178   Вызывает ChangeState(EState::CheckStatus, EState::Connected)
```

<a id="sym-984928"></a>

## UE::Insights::FTraceServerControl::UpdateStatus

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/StoreService/TraceServerControl.cpp, строка 185 · function

```
void UE::Insights::FTraceServerControl::UpdateStatus()
```

AST · строки 185–230

```
187 Объявляет — const UE::Trace::FStoreClient::FStatus* Status = Client->GetStatus();
190 Объявляет — const bool bServerIsRunning = Status != nullptr;
191 Вызывает bCanServerBeStarted.store(!bServerIsRunning, std::memory_order_relaxed)
192 Вызывает bCanServerBeStopped.store(bServerIsRunning, std::memory_order_relaxed)
194 Если (!bServerIsRunning)
196   Вызывает ResetStatus()
197   Вызывает Client.Reset()
198   Вызывает ChangeState(EState::CheckStatus, EState::NotConnected)
199   Завершает вызов без значения
202 Объявляет — TStringBuilder<64> PortsStringBuilder;
203 Если (Status)
205   Вызывает bSponsored.store(Status->GetSponsored())
206   Операция — PortsStringBuilder << TEXT("Recorder Port: ") << Status->GetRecorderPort() << TEXT(", Store Port: ") << Status->GetStorePort()
211 Если (StatusString.IsEmpty())
213   Объявляет — const UE::Trace::FStoreClient::FVersion* Version = Client->GetVersion();
214   Если (Version)
216     Объявляет — TStringBuilder<64> StatusStringBuilder;
217     Операция — StatusStringBuilder << TEXT("Version: ") << Version->GetMajorVersion() << TEXT(".") << Version->GetMinorVersion()
219     Если (!Version->GetConfiguration().Equals(UTF8TEXT("Release")))
221       Операция — StatusStringBuilder << TEXT(" (") << Version->GetConfiguration() << TEXT(")")
223     Операция — StatusStringBuilder << TEXT(", ") << PortsStringBuilder
225     Объявляет — FScopeLock Lock(&StringsLock);
226     Записывает в StatusString значение StatusStringBuilder.ToString()
```

<a id="sym-984929"></a>

## UE::Insights::FTraceServerControl::ResetStatus

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/StoreService/TraceServerControl.cpp, строка 234 · function

```
void UE::Insights::FTraceServerControl::ResetStatus()
```

AST · строки 234–238

```
236 Объявляет — FScopeLock Lock(&StringsLock);
237 Вызывает StatusString.Empty()
```

<a id="sym-984930"></a>

## UE::Insights::FTraceServerControl::OnStart_Clicked

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/StoreService/TraceServerControl.cpp, строка 242 · function

```
void UE::Insights::FTraceServerControl::OnStart_Clicked()
```

AST · строки 242–292

```
244 Объявляет — FGraphEventRef CommandTask = FFunctionGraphTask::CreateAndDispatchWhenReady([this] { if (bIsCancelRequested) { return; } FScopeLock _(&AsyncTaskLock); if (ChangeState(EState::NotConnected, EState::Command, GStateChangeRetries)) { #if UE_TRACE_SERVER_CONTROLS_ENABLED FTraceServerControls::Start(); #endif ChangeState(EState::Command, EState::Connecting); if (!Client) { for (uint32 Attempts = 0; Attempts < GStartConnectAttempts; ++Attempts) { if (bIsCancelRequested) { break; } Client = UE::Trace::FStoreClient::Create(TEXT("127.0.0.1")); if (Client) { break; } FPlatformProcess::Sleep(GStartConnectFrequencySeconds); } } if (Client) { ChangeState(EState::Connecting, EState::Connected); } else { ChangeState(EState::Connecting, EState::NotConnected); UE_LOGF(LogInsights, Warning, "Failed to connect to store."); } } else { UE_LOGF(LogInsights, Warning, "Failed to start server."); } });
```

<a id="sym-984931"></a>

## UE::Insights::FTraceServerControl::OnStart_Clicked::__anone226b1680502

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/StoreService/TraceServerControl.cpp, строка 245 · function

```
UE::Insights::FTraceServerControl::OnStart_Clicked::__anone226b1680502
```

Лямбда AST · строки 245–291

```
244 Захват лямбды — [this]
246 Если (bIsCancelRequested)
248   Завершает вызов без значения
250 Объявляет — FScopeLock _(&AsyncTaskLock);
252 Если (ChangeState(EState::NotConnected, EState::Command, GStateChangeRetries))
254   Ветка препроцессора — #if UE_TRACE_SERVER_CONTROLS_ENABLED
255     Вызывает FTraceServerControls::Start()
257   Вызывает ChangeState(EState::Command, EState::Connecting)
259   Если (!Client)
261     Цикл — for (uint32 Attempts = 0; Attempts < GStartConnectAttempts; ++Attempts)
263       Если (bIsCancelRequested)
265         Выходит из ближайшего цикла или switch — break;
268       Записывает в Client значение UE::Trace::FStoreClient::Create(TEXT("127.0.0.1"))
269       Если (Client)
271         Выходит из ближайшего цикла или switch — break;
273       Вызывает FPlatformProcess::Sleep(GStartConnectFrequencySeconds)
277   Если (Client)
279     Вызывает ChangeState(EState::Connecting, EState::Connected)
281   Иначе
283     Вызывает ChangeState(EState::Connecting, EState::NotConnected)
284     Вызывает UE_LOGF(LogInsights, Warning, "Failed to connect to store.")
287 Иначе
289   Вызывает UE_LOGF(LogInsights, Warning, "Failed to start server.")
```

<a id="sym-984932"></a>

## UE::Insights::FTraceServerControl::OnStop_Clicked

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/StoreService/TraceServerControl.cpp, строка 296 · function

```
void UE::Insights::FTraceServerControl::OnStop_Clicked()
```

AST · строки 296–320

```
298 Объявляет — FGraphEventRef CommandTask = FFunctionGraphTask::CreateAndDispatchWhenReady([this] { if (bIsCancelRequested) { return; } FScopeLock _(&AsyncTaskLock); if (ChangeState(EState::Connected, EState::Command, GStateChangeRetries)) { #if UE_TRACE_SERVER_CONTROLS_ENABLED FTraceServerControls::Stop(); #endif Client.Reset(); ResetStatus(); ChangeState(EState::Command, EState::NotConnected); } else { UE_LOGF(LogInsights, Warning, "Failed to stop server."); } });
```

<a id="sym-984933"></a>

## UE::Insights::FTraceServerControl::OnStop_Clicked::__anone226b1680602

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/StoreService/TraceServerControl.cpp, строка 299 · function

```
UE::Insights::FTraceServerControl::OnStop_Clicked::__anone226b1680602
```

Лямбда AST · строки 299–319

```
298 Захват лямбды — [this]
300 Если (bIsCancelRequested)
302   Завершает вызов без значения
304 Объявляет — FScopeLock _(&AsyncTaskLock);
306 Если (ChangeState(EState::Connected, EState::Command, GStateChangeRetries))
308   Ветка препроцессора — #if UE_TRACE_SERVER_CONTROLS_ENABLED
309     Вызывает FTraceServerControls::Stop()
311   Вызывает Client.Reset()
312   Вызывает ResetStatus()
313   Вызывает ChangeState(EState::Command, EState::NotConnected)
315 Иначе
317   Вызывает UE_LOGF(LogInsights, Warning, "Failed to stop server.")
```

<a id="sym-984934"></a>

## UE::Insights::FTraceServerControl::OnSponsored_Changed

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/StoreService/TraceServerControl.cpp, строка 324 · function

```
void UE::Insights::FTraceServerControl::OnSponsored_Changed()
```

AST · строки 324–348

```
326 Объявляет — FGraphEventRef CommandTask = FFunctionGraphTask::CreateAndDispatchWhenReady([this] { if (bIsCancelRequested) { return; } FScopeLock _(&AsyncTaskLock); if (ChangeState(EState::Connected, EState::Command, GStateChangeRetries)) { const bool Success = Client->SetSponsored(!IsSponsored()); ChangeState(EState::Command, EState::Connected); if (Success) { TriggerStatusUpdate(); } } else { UE_LOGF(LogInsights, Warning, "Failed to set sponsored mode."); } });
```

<a id="sym-984935"></a>

## UE::Insights::FTraceServerControl::OnSponsored_Changed::__anone226b1680702

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/StoreService/TraceServerControl.cpp, строка 327 · function

```
UE::Insights::FTraceServerControl::OnSponsored_Changed::__anone226b1680702
```

Лямбда AST · строки 327–347

```
326 Захват лямбды — [this]
328 Если (bIsCancelRequested)
330   Завершает вызов без значения
332 Объявляет — FScopeLock _(&AsyncTaskLock);
334 Если (ChangeState(EState::Connected, EState::Command, GStateChangeRetries))
336   Объявляет — const bool Success = Client->SetSponsored(!IsSponsored());
337   Вызывает ChangeState(EState::Command, EState::Connected)
338   Если (Success)
340     Вызывает TriggerStatusUpdate()
343 Иначе
345   Вызывает UE_LOGF(LogInsights, Warning, "Failed to set sponsored mode.")
```

<a id="sym-984936"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Tests/FunctionalTests/MemoryInsightsTests.cpp, строка 22 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(MemoryInsightsTests,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-984937"></a>

## END_DEFINE_SPEC

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Tests/FunctionalTests/MemoryInsightsTests.cpp, строка 29 · function

```
END_DEFINE_SPEC(FAutomationDriverUnrealInsightsHubMemoryInsightsTest)
```

Границы Ctags · строки 29–154

```
32 Вызывает BeforeEach([this]() { AutomationWindow = FSlateApplication::Get().GetActiveTopLevelWindow(); const FString AutomationWindowName = TEXT("Automation"); if (AutomationWindow && AutomationWindow->GetTitle().ToString().Contains(AutomationWindowName)) { AutomationWindow->Minimize(); } ITraceInsightsFrontendModule& TraceInsightsFrontendModule = FModuleManager::LoadModuleChecked<ITraceInsightsFrontendModule>("TraceInsightsFrontend"); if (IAutomationDriverModule::Get().IsEnabled()) { IAutomationDriverModule::Get().Disable(); } IAutomationDriverModule::Get().Enable(); Driver = IAutomationDriverModule::Get().CreateDriver(); })
52 Вызывает Describe("XMLReportsUpload", [this]() { It("should verify that user can upload xml reports in Memory Insights tab", EAsyncExecution::ThreadPool, FTimespan::FromSeconds(120), [this]() { UE::Insights::FTestUtils Utils(this); ITraceInsightsFrontendModule& TraceInsightsFrontendModule = FModuleManager::LoadModuleChecked<ITraceInsightsFrontendModule>("TraceInsightsFrontend"); TSharedPtr<UE::Insights::STraceStoreWindow> TraceStoreWindow = TraceInsightsFrontendModule.GetTraceStoreWindow(); if (!TraceStoreWindow.IsValid()) { AddError("TraceStoreWindow should not be null"); return; } if (!TraceStoreWindow->HasValidTraceStoreConnection()) { AddError("TraceStoreWindow should be created"); return; } UE::Trace::FStoreConnection& TraceStoreConnection = TraceStoreWindow->GetTraceStoreConnection(); // Start tracing editor instance, not Lyra. There is no difference between them in this test. FString UEPath = FPlatformProcess::GenerateApplicationPath("UnrealEditor", EBuildConfiguration::Development); FString Parameters = TEXT("-trace=Bookmark,Memory -tracehost=127.0.0.1"); constexpr bool bLaunchDetached = true; constexpr bool bLaunchHidden = false; constexpr bool bLaunchReallyHidden = false; uint32 ProcessID = 0; const int32 PriorityModifier = 0; const TCHAR* OptionalWorkingDirectory = nullptr; void* PipeWriteChild = nullptr; void* PipeReadChild = nullptr; FProcHandle EditorHandle = FPlatformProcess::CreateProc(*UEPath, *Parameters, bLaunchDetached, bLaunchHidden, bLaunchReallyHidden, &ProcessID, PriorityModifier, OptionalWorkingDirectory, PipeWriteChild, PipeReadChild); if (!EditorHandle.IsValid()) { AddError("Editor should be started"); return; } // Verify that LIVE trace appeared int Index = 0; auto TraceWaiter = [Driver = Driver, &Index](void) -> bool { auto Elements = Driver->FindElements(By::Id("TraceStatusColumnList"))->GetElements(); for (int ElementIndex = 0; ElementIndex < Elements.Num(); ++ElementIndex) { if (Elements[ElementIndex]->GetText().ToString() == TEXT("LIVE")) { Index = ElementIndex; return true; } } return false; }; if (!Driver->Wait(Until::Condition(TraceWaiter, FWaitTimeout::InSeconds(30)))) { AddError("Live trace should appear"); FPlatformProcess::TerminateProc(EditorHandle); return; } FDriverElementRef TraceElement = Driver->FindElements(By::Id("TraceList"))->GetElements()[Index]; const FString TraceName = TraceElement->GetText().ToString(); const FString StoreDir = TraceStoreConnection.GetStoreDir(); const FString ProjectDir = FPaths::ProjectDir(); const FString StoreTracePath = StoreDir / FString::Printf(TEXT("%s.utrace"), *TraceName); const FString StoreCachePath = StoreDir / FString::Printf(TEXT("%s.ucache"), *TraceName); const FString LogDirPath = ProjectDir / TEXT("TestResults"); const FString TestLogPath = ProjectDir / TEXT("TestResults/Log.txt"); const FString SuccessTestResult = TEXT("Test Completed. Result={Success}"); // Test live trace FString TraceParameters = FString::Printf(TEXT("-InsightsTest -ABSLOG=\"%s\" -AutoQuit -ExecOnAnalysisCompleteCmd=\"Automation RunTests System.Insights.Trace.Analysis.MemoryInsights.UploadMemoryInsightsLLMXMLReportsTrace\" -OpenTraceFile=\"%s\""), *TestLogPath, *StoreTracePath); UE::Insights::FMiscUtils::OpenUnrealInsights(*TraceParameters); bool bLineFound = Utils.FileContainsString(TestLogPath, SuccessTestResult, 120.0f); TestTrue("Test for live trace should pass", bLineFound); IFileManager::Get().DeleteDirectory(*LogDirPath, false, true); FPlatformProcess::TerminateProc(EditorHandle); // Test stopped trace UE::Insights::FMiscUtils::OpenUnrealInsights(*TraceParameters); bLineFound = Utils.FileContainsString(TestLogPath, SuccessTestResult, 120.0f); TestTrue("Test for stopped trace should pass", bLineFound); IFileManager::Get().DeleteDirectory(*LogDirPath, false, true); IFileManager::Get().Delete(*StoreTracePath); IFileManager::Get().Delete(*StoreCachePath); }); })
144 Вызывает AfterEach([this]() { Driver.Reset(); IAutomationDriverModule::Get().Disable(); if (AutomationWindow) { AutomationWindow->Restore(); AutomationWindow.Reset(); } })
```

<a id="sym-984938"></a>

## END_DEFINE_SPEC::__anon9d51a4200102

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Tests/FunctionalTests/MemoryInsightsTests.cpp, строка 33 · function

```
END_DEFINE_SPEC::__anon9d51a4200102()
```

Лямбда AST · строки 33–50

```
32 Захват лямбды — [this]
34 Записывает в AutomationWindow значение FSlateApplication::Get().GetActiveTopLevelWindow()
35 Объявляет — const FString AutomationWindowName = TEXT("Automation");
36 Если (AutomationWindow && AutomationWindow->GetTitle().ToString().Contains(AutomationWindowName))
38   Вызывает AutomationWindow->Minimize()
41 Объявляет — ITraceInsightsFrontendModule& TraceInsightsFrontendModule = FModuleManager::LoadModuleChecked<ITraceInsightsFrontendModule>("TraceInsightsFrontend");
43 Если (IAutomationDriverModule::Get().IsEnabled())
45   Вызывает IAutomationDriverModule::Get().Disable()
47 Вызывает IAutomationDriverModule::Get().Enable()
49 Записывает в Driver значение IAutomationDriverModule::Get().CreateDriver()
```

<a id="sym-984939"></a>

## END_DEFINE_SPEC::__anon9d51a4200202

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Tests/FunctionalTests/MemoryInsightsTests.cpp, строка 53 · function

```
END_DEFINE_SPEC::__anon9d51a4200202()
```

Лямбда AST · строки 53–143

```
52 Захват лямбды — [this]
54 Вызывает It("should verify that user can upload xml reports in Memory Insights tab", EAsyncExecution::ThreadPool, FTimespan::FromSeconds(120), [this]() { UE::Insights::FTestUtils Utils(this); ITraceInsightsFrontendModule& TraceInsightsFrontendModule = FModuleManager::LoadModuleChecked<ITraceInsightsFrontendModule>("TraceInsightsFrontend"); TSharedPtr<UE::Insights::STraceStoreWindow> TraceStoreWindow = TraceInsightsFrontendModule.GetTraceStoreWindow(); if (!TraceStoreWindow.IsValid()) { AddError("TraceStoreWindow should not be null"); return; } if (!TraceStoreWindow->HasValidTraceStoreConnection()) { AddError("TraceStoreWindow should be created"); return; } UE::Trace::FStoreConnection& TraceStoreConnection = TraceStoreWindow->GetTraceStoreConnection(); // Start tracing editor instance, not Lyra. There is no difference between them in this test. FString UEPath = FPlatformProcess::GenerateApplicationPath("UnrealEditor", EBuildConfiguration::Development); FString Parameters = TEXT("-trace=Bookmark,Memory -tracehost=127.0.0.1"); constexpr bool bLaunchDetached = true; constexpr bool bLaunchHidden = false; constexpr bool bLaunchReallyHidden = false; uint32 ProcessID = 0; const int32 PriorityModifier = 0; const TCHAR* OptionalWorkingDirectory = nullptr; void* PipeWriteChild = nullptr; void* PipeReadChild = nullptr; FProcHandle EditorHandle = FPlatformProcess::CreateProc(*UEPath, *Parameters, bLaunchDetached, bLaunchHidden, bLaunchReallyHidden, &ProcessID, PriorityModifier, OptionalWorkingDirectory, PipeWriteChild, PipeReadChild); if (!EditorHandle.IsValid()) { AddError("Editor should be started"); return; } // Verify that LIVE trace appeared int Index = 0; auto TraceWaiter = [Driver = Driver, &Index](void) -> bool { auto Elements = Driver->FindElements(By::Id("TraceStatusColumnList"))->GetElements(); for (int ElementIndex = 0; ElementIndex < Elements.Num(); ++ElementIndex) { if (Elements[ElementIndex]->GetText().ToString() == TEXT("LIVE")) { Index = ElementIndex; return true; } } return false; }; if (!Driver->Wait(Until::Condition(TraceWaiter, FWaitTimeout::InSeconds(30)))) { AddError("Live trace should appear"); FPlatformProcess::TerminateProc(EditorHandle); return; } FDriverElementRef TraceElement = Driver->FindElements(By::Id("TraceList"))->GetElements()[Index]; const FString TraceName = TraceElement->GetText().ToString(); const FString StoreDir = TraceStoreConnection.GetStoreDir(); const FString ProjectDir = FPaths::ProjectDir(); const FString StoreTracePath = StoreDir / FString::Printf(TEXT("%s.utrace"), *TraceName); const FString StoreCachePath = StoreDir / FString::Printf(TEXT("%s.ucache"), *TraceName); const FString LogDirPath = ProjectDir / TEXT("TestResults"); const FString TestLogPath = ProjectDir / TEXT("TestResults/Log.txt"); const FString SuccessTestResult = TEXT("Test Completed. Result={Success}"); // Test live trace FString TraceParameters = FString::Printf(TEXT("-InsightsTest -ABSLOG=\"%s\" -AutoQuit -ExecOnAnalysisCompleteCmd=\"Automation RunTests System.Insights.Trace.Analysis.MemoryInsights.UploadMemoryInsightsLLMXMLReportsTrace\" -OpenTraceFile=\"%s\""), *TestLogPath, *StoreTracePath); UE::Insights::FMiscUtils::OpenUnrealInsights(*TraceParameters); bool bLineFound = Utils.FileContainsString(TestLogPath, SuccessTestResult, 120.0f); TestTrue("Test for live trace should pass", bLineFound); IFileManager::Get().DeleteDirectory(*LogDirPath, false, true); FPlatformProcess::TerminateProc(EditorHandle); // Test stopped trace UE::Insights::FMiscUtils::OpenUnrealInsights(*TraceParameters); bLineFound = Utils.FileContainsString(TestLogPath, SuccessTestResult, 120.0f); TestTrue("Test for stopped trace should pass", bLineFound); IFileManager::Get().DeleteDirectory(*LogDirPath, false, true); IFileManager::Get().Delete(*StoreTracePath); IFileManager::Get().Delete(*StoreCachePath); })
```

<a id="sym-984940"></a>

## END_DEFINE_SPEC::__anon9d51a4200202::__anon9d51a4200302

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Tests/FunctionalTests/MemoryInsightsTests.cpp, строка 55 · function

```
END_DEFINE_SPEC::__anon9d51a4200202::__anon9d51a4200302()
```

Лямбда AST · строки 55–142

```
54 Захват лямбды — [this]
56 Объявляет — UE::Insights::FTestUtils Utils(this);
58 Объявляет — ITraceInsightsFrontendModule& TraceInsightsFrontendModule = FModuleManager::LoadModuleChecked<ITraceInsightsFrontendModule>("TraceInsightsFrontend");
60 Объявляет — TSharedPtr<UE::Insights::STraceStoreWindow> TraceStoreWindow = TraceInsightsFrontendModule.GetTraceStoreWindow();
61 Если (!TraceStoreWindow.IsValid())
63   Вызывает AddError("TraceStoreWindow should not be null")
64   Завершает вызов без значения
66 Если (!TraceStoreWindow->HasValidTraceStoreConnection())
68   Вызывает AddError("TraceStoreWindow should be created")
69   Завершает вызов без значения
71 Объявляет — UE::Trace::FStoreConnection& TraceStoreConnection = TraceStoreWindow->GetTraceStoreConnection();
74 Объявляет — FString UEPath = FPlatformProcess::GenerateApplicationPath("UnrealEditor", EBuildConfiguration::Development);
75 Объявляет — FString Parameters = TEXT("-trace=Bookmark,Memory -tracehost=127.0.0.1");
76 Объявляет — constexpr bool bLaunchDetached = true;
77 Объявляет — constexpr bool bLaunchHidden = false;
78 Объявляет — constexpr bool bLaunchReallyHidden = false;
79 Объявляет — uint32 ProcessID = 0;
80 Объявляет — const int32 PriorityModifier = 0;
81 Объявляет — const TCHAR* OptionalWorkingDirectory = nullptr;
82 Объявляет — void* PipeWriteChild = nullptr;
83 Объявляет — void* PipeReadChild = nullptr;
84 Объявляет — FProcHandle EditorHandle = FPlatformProcess::CreateProc(*UEPath, *Parameters, bLaunchDetached, bLaunchHidden, bLaunchReallyHidden, &ProcessID, PriorityModifier, OptionalWorkingDirectory, PipeWriteChild, PipeReadChild);
85 Если (!EditorHandle.IsValid())
87   Вызывает AddError("Editor should be started")
88   Завершает вызов без значения
92 Объявляет — int Index = 0;
93 Объявляет — auto TraceWaiter = [Driver = Driver, &Index](void) -> bool { auto Elements = Driver->FindElements(By::Id("TraceStatusColumnList"))->GetElements(); for (int ElementIndex = 0; ElementIndex < Elements.Num(); ++ElementIndex) { if (Elements[ElementIndex]->GetText().ToString() == TEXT("LIVE")) { Index = ElementIndex; return true; } } return false; };
107 Если (!Driver->Wait(Until::Condition(TraceWaiter, FWaitTimeout::InSeconds(30))))
109   Вызывает AddError("Live trace should appear")
110   Вызывает FPlatformProcess::TerminateProc(EditorHandle)
111   Завершает вызов без значения
114 Объявляет — FDriverElementRef TraceElement = Driver->FindElements(By::Id("TraceList"))->GetElements()[Index];
115 Объявляет — const FString TraceName = TraceElement->GetText().ToString();
117 Объявляет — const FString StoreDir = TraceStoreConnection.GetStoreDir();
118 Объявляет — const FString ProjectDir = FPaths::ProjectDir();
119 Объявляет — const FString StoreTracePath = StoreDir / FString::Printf(TEXT("%s.utrace"), *TraceName);
120 Объявляет — const FString StoreCachePath = StoreDir / FString::Printf(TEXT("%s.ucache"), *TraceName);
121 Объявляет — const FString LogDirPath = ProjectDir / TEXT("TestResults");
122 Объявляет — const FString TestLogPath = ProjectDir / TEXT("TestResults/Log.txt");
123 Объявляет — const FString SuccessTestResult = TEXT("Test Completed. Result={Success}");
126 Объявляет — FString TraceParameters = FString::Printf(TEXT("-InsightsTest -ABSLOG=\"%s\" -AutoQuit -ExecOnAnalysisCompleteCmd=\"Automation RunTests System.Insights.Trace.Analysis.MemoryInsights.UploadMemoryInsightsLLMXMLReportsTrace\" -OpenTraceFile=\"%s\""), *TestLogPath, *StoreTracePath);
127 Вызывает UE::Insights::FMiscUtils::OpenUnrealInsights(*TraceParameters)
128 Объявляет — bool bLineFound = Utils.FileContainsString(TestLogPath, SuccessTestResult, 120.0f);
129 Вызывает TestTrue("Test for live trace should pass", bLineFound)
131 Вызывает IFileManager::Get().DeleteDirectory(*LogDirPath, false, true)
132 Вызывает FPlatformProcess::TerminateProc(EditorHandle)
135 Вызывает UE::Insights::FMiscUtils::OpenUnrealInsights(*TraceParameters)
136 Записывает в bLineFound значение Utils.FileContainsString(TestLogPath, SuccessTestResult, 120.0f)
137 Вызывает TestTrue("Test for stopped trace should pass", bLineFound)
139 Вызывает IFileManager::Get().DeleteDirectory(*LogDirPath, false, true)
140 Вызывает IFileManager::Get().Delete(*StoreTracePath)
141 Вызывает IFileManager::Get().Delete(*StoreCachePath)
```

<a id="sym-984941"></a>

## END_DEFINE_SPEC::__anon9d51a4200202::__anon9d51a4200302::__anon9d51a4200402

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Tests/FunctionalTests/MemoryInsightsTests.cpp, строка 94 · function

```
bool END_DEFINE_SPEC::__anon9d51a4200202::__anon9d51a4200302::__anon9d51a4200402(void)
```

Лямбда AST · строки 94–105

```
93 Захват лямбды — [Driver = Driver, &Index]
95 Объявляет — auto Elements = Driver->FindElements(By::Id("TraceStatusColumnList"))->GetElements();
96 Цикл — for (int ElementIndex = 0; ElementIndex < Elements.Num(); ++ElementIndex)
98   Если (Elements[ElementIndex]->GetText().ToString() == TEXT("LIVE"))
100     Записывает в Index значение ElementIndex
101     Возвращает true
104 Возвращает false
```

<a id="sym-984942"></a>

## END_DEFINE_SPEC::__anon9d51a4200502

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Tests/FunctionalTests/MemoryInsightsTests.cpp, строка 145 · function

```
END_DEFINE_SPEC::__anon9d51a4200502()
```

Лямбда AST · строки 145–153

```
144 Захват лямбды — [this]
146 Вызывает Driver.Reset()
147 Вызывает IAutomationDriverModule::Get().Disable()
148 Если (AutomationWindow)
150   Вызывает AutomationWindow->Restore()
151   Вызывает AutomationWindow.Reset()
```

<a id="sym-984943"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Tests/FunctionalTests/TraceStoreWindowTests.cpp, строка 18 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(UnrealInsightsHubTests,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-984944"></a>

## END_DEFINE_SPEC

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Tests/FunctionalTests/TraceStoreWindowTests.cpp, строка 25 · function

```
END_DEFINE_SPEC(FAutomationDriverUnrealInsightsSessionBrowserTest)
```

Границы Ctags · строки 25–170

```
28 Вызывает BeforeEach([this]() { AutomationWindow = FSlateApplication::Get().GetActiveTopLevelWindow(); const FString AutomationWindowName = TEXT("Automation"); if (AutomationWindow && AutomationWindow->GetTitle().ToString().Contains(AutomationWindowName)) { AutomationWindow->Minimize(); } ITraceInsightsFrontendModule& TraceInsightsFrontendModule = FModuleManager::LoadModuleChecked<ITraceInsightsFrontendModule>("TraceInsightsFrontend"); if (IAutomationDriverModule::Get().IsEnabled()) { IAutomationDriverModule::Get().Disable(); } IAutomationDriverModule::Get().Enable(); Driver = IAutomationDriverModule::Get().CreateDriver(); })
48 Вызывает Describe("Trace Files", [this]() { It("should verify that user copy, rename and delete traces", EAsyncExecution::ThreadPool, [this]() { ITraceInsightsFrontendModule& TraceInsightsFrontendModule = FModuleManager::LoadModuleChecked<ITraceInsightsFrontendModule>("TraceInsightsFrontend"); TSharedPtr<UE::Insights::STraceStoreWindow> TraceStoreWindow = TraceInsightsFrontendModule.GetTraceStoreWindow(); TestTrue("TraceStoreWindow should not be null", TraceStoreWindow.IsValid()); TestTrue("TraceStoreWindow should be created", TraceStoreWindow->HasValidTraceStoreConnection()); UE::Trace::FStoreConnection& TraceStoreConnection = TraceStoreWindow->GetTraceStoreConnection(); TraceStoreWindow->SetDeleteTraceConfirmationWindowVisibility(false); const FString StoreDir = TraceStoreConnection.GetStoreDir(); const FString ProjectDir = FPaths::ProjectDir(); const FString SourceTestTracePath = FPaths::RootDir() / TEXT("EngineTest/SourceAssets/Utrace/Test.utrace"); const FString SourceTestCachePath = FPaths::RootDir() / TEXT("EngineTest/SourceAssets/Utrace/Test.ucache"); FString StoreTestTracePath = StoreDir / TEXT("Test.utrace"); FString StoreTestCachePath = StoreDir / TEXT("Test.ucache"); IPlatformFile& PlatformFile = FPlatformFileManager::Get().GetPlatformFile(); TestTrue("Trace in project exists", PlatformFile.FileExists(*SourceTestTracePath)); TestTrue("Cache in project exists", PlatformFile.FileExists(*SourceTestCachePath)); TestFalse("Trace in store should not exist before copy", PlatformFile.FileExists(*StoreTestTracePath)); TestFalse("Cache in store should not exist before copy", PlatformFile.FileExists(*StoreTestCachePath)); // Copy trace PlatformFile.CopyFile(*StoreTestTracePath, *SourceTestTracePath); PlatformFile.CopyFile(*StoreTestCachePath, *SourceTestCachePath); TestTrue("Trace copied", PlatformFile.FileExists(*StoreTestTracePath)); TestTrue("Cache copied", PlatformFile.FileExists(*StoreTestCachePath)); StoreTestTracePath = StoreDir / TEXT("TestUcacheRenaming.utrace"); StoreTestCachePath = StoreDir / TEXT("TestUcacheRenaming.ucache"); TestFalse("Renamed trace should not exist before renaming", PlatformFile.FileExists(*StoreTestTracePath)); TestFalse("Renamed cache should not exist before renaming", PlatformFile.FileExists(*StoreTestCachePath)); // Rename int Index = 0; auto TraceWaiter = [Driver = Driver, &Index](void) -> bool { auto Elements = Driver->FindElements(By::Id("TraceList"))->GetElements(); for (int i = 0; i < Elements.Num(); ++i) { if (Elements[i]->GetText().ToString() == TEXT("Test")) { Index = i; return true; } } return false; }; bool bTestTraceExists = Driver->Wait(Until::Condition(TraceWaiter, FWaitTimeout::InSeconds(10))); if (!bTestTraceExists) { AddError("Trace should exists in Session Browser"); return; } FDriverElementRef TraceElement = Driver->FindElements(By::Id("TraceList"))->GetElements()[Index]; FDriverSequenceRef Sequence = Driver->CreateSequence(); Sequence->Actions() .Click(TraceElement) .Type(EKeys::F2) .Type(TEXT("UcacheRenaming")) .Type(EKeys::Enter); TestTrue("Trace renamed", Sequence->Perform()); TestTrue("Renamed trace should exists", PlatformFile.FileExists(*StoreTestTracePath)); TestTrue("Renamed cache should exists", PlatformFile.FileExists(*StoreTestCachePath)); // Delete FDriverElementRef OpenTraceButton = Driver->FindElement(By::Id("OpenTraceButton")); Driver->Wait(Until::ElementIsInteractable(OpenTraceButton, FWaitTimeout::InSeconds(10))); TraceElement = Driver->FindElements(By::Id("TraceList"))->GetElements()[0]; TraceElement->Type(EKeys::Delete); TestFalse("Renamed trace should be deleted", PlatformFile.FileExists(*StoreTestTracePath)); TestFalse("Renamed cache should be deleted", PlatformFile.FileExists(*StoreTestCachePath)); }); AfterEach([this]() { ITraceInsightsFrontendModule& TraceInsightsFrontendModule = FModuleManager::LoadModuleChecked<ITraceInsightsFrontendModule>("TraceInsightsFrontend"); TSharedPtr<UE::Insights::STraceStoreWindow> TraceStoreWindow = TraceInsightsFrontendModule.GetTraceStoreWindow(); if (TraceStoreWindow.IsValid() && TraceStoreWindow->HasValidTraceStoreConnection()) { UE::Trace::FStoreConnection& TraceStoreConnection = TraceStoreWindow->GetTraceStoreConnection(); const FString StoreDir = TraceStoreConnection.GetStoreDir(); const FString StoreTestTracePath = StoreDir / TEXT("Test.utrace"); const FString StoreTestCachePath = StoreDir / TEXT("Test.ucache"); IFileManager::Get().Delete(*StoreTestTracePath, false, true); IFileManager::Get().Delete(*StoreTestCachePath, false, true); } }); })
160 Вызывает AfterEach([this]() { Driver.Reset(); IAutomationDriverModule::Get().Disable(); if (AutomationWindow) { AutomationWindow->Restore(); AutomationWindow.Reset(); } })
```

<a id="sym-984945"></a>

## END_DEFINE_SPEC::__anon7701e4f20102

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Tests/FunctionalTests/TraceStoreWindowTests.cpp, строка 29 · function

```
END_DEFINE_SPEC::__anon7701e4f20102()
```

Лямбда AST · строки 29–46

```
28 Захват лямбды — [this]
30 Записывает в AutomationWindow значение FSlateApplication::Get().GetActiveTopLevelWindow()
31 Объявляет — const FString AutomationWindowName = TEXT("Automation");
32 Если (AutomationWindow && AutomationWindow->GetTitle().ToString().Contains(AutomationWindowName))
34   Вызывает AutomationWindow->Minimize()
37 Объявляет — ITraceInsightsFrontendModule& TraceInsightsFrontendModule = FModuleManager::LoadModuleChecked<ITraceInsightsFrontendModule>("TraceInsightsFrontend");
39 Если (IAutomationDriverModule::Get().IsEnabled())
41   Вызывает IAutomationDriverModule::Get().Disable()
43 Вызывает IAutomationDriverModule::Get().Enable()
45 Записывает в Driver значение IAutomationDriverModule::Get().CreateDriver()
```

<a id="sym-984946"></a>

## END_DEFINE_SPEC::__anon7701e4f20202

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Tests/FunctionalTests/TraceStoreWindowTests.cpp, строка 49 · function

```
END_DEFINE_SPEC::__anon7701e4f20202()
```

Лямбда AST · строки 49–156

```
48 Захват лямбды — [this]
50 Вызывает It("should verify that user copy, rename and delete traces", EAsyncExecution::ThreadPool, [this]() { ITraceInsightsFrontendModule& TraceInsightsFrontendModule = FModuleManager::LoadModuleChecked<ITraceInsightsFrontendModule>("TraceInsightsFrontend"); TSharedPtr<UE::Insights::STraceStoreWindow> TraceStoreWindow = TraceInsightsFrontendModule.GetTraceStoreWindow(); TestTrue("TraceStoreWindow should not be null", TraceStoreWindow.IsValid()); TestTrue("TraceStoreWindow should be created", TraceStoreWindow->HasValidTraceStoreConnection()); UE::Trace::FStoreConnection& TraceStoreConnection = TraceStoreWindow->GetTraceStoreConnection(); TraceStoreWindow->SetDeleteTraceConfirmationWindowVisibility(false); const FString StoreDir = TraceStoreConnection.GetStoreDir(); const FString ProjectDir = FPaths::ProjectDir(); const FString SourceTestTracePath = FPaths::RootDir() / TEXT("EngineTest/SourceAssets/Utrace/Test.utrace"); const FString SourceTestCachePath = FPaths::RootDir() / TEXT("EngineTest/SourceAssets/Utrace/Test.ucache"); FString StoreTestTracePath = StoreDir / TEXT("Test.utrace"); FString StoreTestCachePath = StoreDir / TEXT("Test.ucache"); IPlatformFile& PlatformFile = FPlatformFileManager::Get().GetPlatformFile(); TestTrue("Trace in project exists", PlatformFile.FileExists(*SourceTestTracePath)); TestTrue("Cache in project exists", PlatformFile.FileExists(*SourceTestCachePath)); TestFalse("Trace in store should not exist before copy", PlatformFile.FileExists(*StoreTestTracePath)); TestFalse("Cache in store should not exist before copy", PlatformFile.FileExists(*StoreTestCachePath)); // Copy trace PlatformFile.CopyFile(*StoreTestTracePath, *SourceTestTracePath); PlatformFile.CopyFile(*StoreTestCachePath, *SourceTestCachePath); TestTrue("Trace copied", PlatformFile.FileExists(*StoreTestTracePath)); TestTrue("Cache copied", PlatformFile.FileExists(*StoreTestCachePath)); StoreTestTracePath = StoreDir / TEXT("TestUcacheRenaming.utrace"); StoreTestCachePath = StoreDir / TEXT("TestUcacheRenaming.ucache"); TestFalse("Renamed trace should not exist before renaming", PlatformFile.FileExists(*StoreTestTracePath)); TestFalse("Renamed cache should not exist before renaming", PlatformFile.FileExists(*StoreTestCachePath)); // Rename int Index = 0; auto TraceWaiter = [Driver = Driver, &Index](void) -> bool { auto Elements = Driver->FindElements(By::Id("TraceList"))->GetElements(); for (int i = 0; i < Elements.Num(); ++i) { if (Elements[i]->GetText().ToString() == TEXT("Test")) { Index = i; return true; } } return false; }; bool bTestTraceExists = Driver->Wait(Until::Condition(TraceWaiter, FWaitTimeout::InSeconds(10))); if (!bTestTraceExists) { AddError("Trace should exists in Session Browser"); return; } FDriverElementRef TraceElement = Driver->FindElements(By::Id("TraceList"))->GetElements()[Index]; FDriverSequenceRef Sequence = Driver->CreateSequence(); Sequence->Actions() .Click(TraceElement) .Type(EKeys::F2) .Type(TEXT("UcacheRenaming")) .Type(EKeys::Enter); TestTrue("Trace renamed", Sequence->Perform()); TestTrue("Renamed trace should exists", PlatformFile.FileExists(*StoreTestTracePath)); TestTrue("Renamed cache should exists", PlatformFile.FileExists(*StoreTestCachePath)); // Delete FDriverElementRef OpenTraceButton = Driver->FindElement(By::Id("OpenTraceButton")); Driver->Wait(Until::ElementIsInteractable(OpenTraceButton, FWaitTimeout::InSeconds(10))); TraceElement = Driver->FindElements(By::Id("TraceList"))->GetElements()[0]; TraceElement->Type(EKeys::Delete); TestFalse("Renamed trace should be deleted", PlatformFile.FileExists(*StoreTestTracePath)); TestFalse("Renamed cache should be deleted", PlatformFile.FileExists(*StoreTestCachePath)); })
140 Вызывает AfterEach([this]() { ITraceInsightsFrontendModule& TraceInsightsFrontendModule = FModuleManager::LoadModuleChecked<ITraceInsightsFrontendModule>("TraceInsightsFrontend"); TSharedPtr<UE::Insights::STraceStoreWindow> TraceStoreWindow = TraceInsightsFrontendModule.GetTraceStoreWindow(); if (TraceStoreWindow.IsValid() && TraceStoreWindow->HasValidTraceStoreConnection()) { UE::Trace::FStoreConnection& TraceStoreConnection = TraceStoreWindow->GetTraceStoreConnection(); const FString StoreDir = TraceStoreConnection.GetStoreDir(); const FString StoreTestTracePath = StoreDir / TEXT("Test.utrace"); const FString StoreTestCachePath = StoreDir / TEXT("Test.ucache"); IFileManager::Get().Delete(*StoreTestTracePath, false, true); IFileManager::Get().Delete(*StoreTestCachePath, false, true); } })
```

<a id="sym-984947"></a>

## END_DEFINE_SPEC::__anon7701e4f20202::__anon7701e4f20302

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Tests/FunctionalTests/TraceStoreWindowTests.cpp, строка 51 · function

```
END_DEFINE_SPEC::__anon7701e4f20202::__anon7701e4f20302()
```

Лямбда AST · строки 51–138

```
50 Захват лямбды — [this]
52 Объявляет — ITraceInsightsFrontendModule& TraceInsightsFrontendModule = FModuleManager::LoadModuleChecked<ITraceInsightsFrontendModule>("TraceInsightsFrontend");
54 Объявляет — TSharedPtr<UE::Insights::STraceStoreWindow> TraceStoreWindow = TraceInsightsFrontendModule.GetTraceStoreWindow();
55 Вызывает TestTrue("TraceStoreWindow should not be null", TraceStoreWindow.IsValid())
56 Вызывает TestTrue("TraceStoreWindow should be created", TraceStoreWindow->HasValidTraceStoreConnection())
58 Объявляет — UE::Trace::FStoreConnection& TraceStoreConnection = TraceStoreWindow->GetTraceStoreConnection();
60 Вызывает TraceStoreWindow->SetDeleteTraceConfirmationWindowVisibility(false)
62 Объявляет — const FString StoreDir = TraceStoreConnection.GetStoreDir();
63 Объявляет — const FString ProjectDir = FPaths::ProjectDir();
65 Объявляет — const FString SourceTestTracePath = FPaths::RootDir() / TEXT("EngineTest/SourceAssets/Utrace/Test.utrace");
66 Объявляет — const FString SourceTestCachePath = FPaths::RootDir() / TEXT("EngineTest/SourceAssets/Utrace/Test.ucache");
68 Объявляет — FString StoreTestTracePath = StoreDir / TEXT("Test.utrace");
69 Объявляет — FString StoreTestCachePath = StoreDir / TEXT("Test.ucache");
71 Объявляет — IPlatformFile& PlatformFile = FPlatformFileManager::Get().GetPlatformFile();
73 Вызывает TestTrue("Trace in project exists", PlatformFile.FileExists(*SourceTestTracePath))
74 Вызывает TestTrue("Cache in project exists", PlatformFile.FileExists(*SourceTestCachePath))
76 Вызывает TestFalse("Trace in store should not exist before copy", PlatformFile.FileExists(*StoreTestTracePath))
77 Вызывает TestFalse("Cache in store should not exist before copy", PlatformFile.FileExists(*StoreTestCachePath))
80 Вызывает PlatformFile.CopyFile(*StoreTestTracePath, *SourceTestTracePath)
81 Вызывает PlatformFile.CopyFile(*StoreTestCachePath, *SourceTestCachePath)
83 Вызывает TestTrue("Trace copied", PlatformFile.FileExists(*StoreTestTracePath))
84 Вызывает TestTrue("Cache copied", PlatformFile.FileExists(*StoreTestCachePath))
86 Записывает в StoreTestTracePath значение StoreDir / TEXT("TestUcacheRenaming.utrace")
87 Записывает в StoreTestCachePath значение StoreDir / TEXT("TestUcacheRenaming.ucache")
89 Вызывает TestFalse("Renamed trace should not exist before renaming", PlatformFile.FileExists(*StoreTestTracePath))
90 Вызывает TestFalse("Renamed cache should not exist before renaming", PlatformFile.FileExists(*StoreTestCachePath))
93 Объявляет — int Index = 0;
94 Объявляет — auto TraceWaiter = [Driver = Driver, &Index](void) -> bool { auto Elements = Driver->FindElements(By::Id("TraceList"))->GetElements(); for (int i = 0; i < Elements.Num(); ++i) { if (Elements[i]->GetText().ToString() == TEXT("Test")) { Index = i; return true; } } return false; };
108 Объявляет — bool bTestTraceExists = Driver->Wait(Until::Condition(TraceWaiter, FWaitTimeout::InSeconds(10)));
109 Если (!bTestTraceExists)
111   Вызывает AddError("Trace should exists in Session Browser")
112   Завершает вызов без значения
115 Объявляет — FDriverElementRef TraceElement = Driver->FindElements(By::Id("TraceList"))->GetElements()[Index];
117 Объявляет — FDriverSequenceRef Sequence = Driver->CreateSequence();
118 Вызывает Sequence->Actions() .Click(TraceElement) .Type(EKeys::F2) .Type(TEXT("UcacheRenaming")) .Type(EKeys::Enter)
124 Вызывает TestTrue("Trace renamed", Sequence->Perform())
126 Вызывает TestTrue("Renamed trace should exists", PlatformFile.FileExists(*StoreTestTracePath))
127 Вызывает TestTrue("Renamed cache should exists", PlatformFile.FileExists(*StoreTestCachePath))
130 Объявляет — FDriverElementRef OpenTraceButton = Driver->FindElement(By::Id("OpenTraceButton"));
131 Вызывает Driver->Wait(Until::ElementIsInteractable(OpenTraceButton, FWaitTimeout::InSeconds(10)))
133 Записывает в TraceElement значение Driver->FindElements(By::Id("TraceList"))->GetElements()[0]
134 Вызывает TraceElement->Type(EKeys::Delete)
136 Вызывает TestFalse("Renamed trace should be deleted", PlatformFile.FileExists(*StoreTestTracePath))
137 Вызывает TestFalse("Renamed cache should be deleted", PlatformFile.FileExists(*StoreTestCachePath))
```

<a id="sym-984948"></a>

## END_DEFINE_SPEC::__anon7701e4f20202::__anon7701e4f20302::__anon7701e4f20402

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Tests/FunctionalTests/TraceStoreWindowTests.cpp, строка 95 · function

```
bool END_DEFINE_SPEC::__anon7701e4f20202::__anon7701e4f20302::__anon7701e4f20402(void)
```

Лямбда AST · строки 95–106

```
94 Захват лямбды — [Driver = Driver, &Index]
96 Объявляет — auto Elements = Driver->FindElements(By::Id("TraceList"))->GetElements();
97 Цикл — for (int i = 0; i < Elements.Num(); ++i)
99   Если (Elements[i]->GetText().ToString() == TEXT("Test"))
101     Записывает в Index значение i
102     Возвращает true
105 Возвращает false
```

<a id="sym-984949"></a>

## END_DEFINE_SPEC::__anon7701e4f20202::__anon7701e4f20502

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Tests/FunctionalTests/TraceStoreWindowTests.cpp, строка 141 · function

```
END_DEFINE_SPEC::__anon7701e4f20202::__anon7701e4f20502()
```

Лямбда AST · строки 141–155

```
140 Захват лямбды — [this]
142 Объявляет — ITraceInsightsFrontendModule& TraceInsightsFrontendModule = FModuleManager::LoadModuleChecked<ITraceInsightsFrontendModule>("TraceInsightsFrontend");
144 Объявляет — TSharedPtr<UE::Insights::STraceStoreWindow> TraceStoreWindow = TraceInsightsFrontendModule.GetTraceStoreWindow();
145 Если (TraceStoreWindow.IsValid() && TraceStoreWindow->HasValidTraceStoreConnection())
147   Объявляет — UE::Trace::FStoreConnection& TraceStoreConnection = TraceStoreWindow->GetTraceStoreConnection();
149   Объявляет — const FString StoreDir = TraceStoreConnection.GetStoreDir();
150   Объявляет — const FString StoreTestTracePath = StoreDir / TEXT("Test.utrace");
151   Объявляет — const FString StoreTestCachePath = StoreDir / TEXT("Test.ucache");
152   Вызывает IFileManager::Get().Delete(*StoreTestTracePath, false, true)
153   Вызывает IFileManager::Get().Delete(*StoreTestCachePath, false, true)
```

<a id="sym-984950"></a>

## END_DEFINE_SPEC::__anon7701e4f20602

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Tests/FunctionalTests/TraceStoreWindowTests.cpp, строка 161 · function

```
END_DEFINE_SPEC::__anon7701e4f20602()
```

Лямбда AST · строки 161–169

```
160 Захват лямбды — [this]
162 Вызывает Driver.Reset()
163 Вызывает IAutomationDriverModule::Get().Disable()
164 Если (AutomationWindow)
166   Вызывает AutomationWindow->Restore()
167   Вызывает AutomationWindow.Reset()
```

<a id="sym-984951"></a>

## FUnrealTraceServerStartingTest::RunTest

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Tests/FunctionalTests/UnrealTraceServerTests.cpp, строка 21 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FUnrealTraceServerStartingTest,"System.Insights.Hub.UnrealTraceServer.Starting",EAutomationTestFlags::ProgramContext|EAutomationTestFlags::EngineFilter)bool FUnrealTraceServerStartingTest::RunTest(const FString & Parameters)
```

AST · строки 21–123

```
23 Объявляет — const FString UnrealTraceServerName = TEXT("UnrealTraceServer");
24 Объявляет — double Timeout = 10.0;
26 Объявляет — auto WaitForUTSProcess = [](const FString& ProcessName, double Timeout, const bool bExpectedStatus) -> bool { double StartTime = FPlatformTime::Seconds(); while (FPlatformTime::Seconds() - StartTime < Timeout) { if (FPlatformProcess::IsApplicationRunning(*ProcessName) == bExpectedStatus) { return bExpectedStatus; } FPlatformProcess::Sleep(0.1f); } return !bExpectedStatus; };
40 Объявляет — auto WaitForConnectionIconStatus = [](UE::Trace::FStoreConnection& TraceStoreConnection, double Timeout, const bool bExpectedStatus) -> bool { double StartTime = FPlatformTime::Seconds(); while (FPlatformTime::Seconds() - StartTime < Timeout) { bool bIsConnected = (TraceStoreConnection.GetStoreClient() != nullptr); if (bIsConnected == bExpectedStatus) { return bExpectedStatus; } FPlatformProcess::Sleep(0.1f); } return !bExpectedStatus; };
55 Объявляет — ITraceInsightsFrontendModule& TraceInsightsFrontendModule = FModuleManager::LoadModuleChecked<ITraceInsightsFrontendModule>("TraceInsightsFrontend");
57 Объявляет — TSharedPtr<UE::Insights::STraceStoreWindow> TraceStoreWindow = TraceInsightsFrontendModule.GetTraceStoreWindow();
58 Вызывает TestTrue("TraceStoreWindow should not be null", TraceStoreWindow.IsValid())
59 Вызывает TestTrue("TraceStoreWindow should be created", TraceStoreWindow->HasValidTraceStoreConnection())
61 Объявляет — UE::Trace::FStoreConnection& TraceStoreConnection = TraceStoreWindow->GetTraceStoreConnection();
63 Объявляет — bool bIsUnrealTraceServerRunning = WaitForUTSProcess(UnrealTraceServerName, Timeout, true);
64 Вызывает TestTrue("UnrealTraceServer should be in processes", bIsUnrealTraceServerRunning)
66 Объявляет — bool bConnectionStatus = WaitForConnectionIconStatus(TraceStoreConnection, Timeout, true);
67 Вызывает TestTrue("Connection status should be true", bConnectionStatus)
69 Ветка препроцессора — #if PLATFORM_WINDOWS
70   Объявляет — FString Command = FString::Printf(TEXT("/F /IM \"%s.exe\""), *UnrealTraceServerName);
71   Вызывает FPlatformProcess::ExecProcess(TEXT("taskkill"), *Command, nullptr, nullptr, nullptr)
72   Ветка препроцессора — #elif PLATFORM_MAC || PLATFORM_LINUX
73     Объявляет — FString Command = FString::Printf(TEXT("killall \"%s\""), *UnrealTraceServerName);
74     Вызывает FPlatformProcess::ExecProcess(TEXT("/bin/sh"), *Command, nullptr, nullptr, nullptr)
77 Записывает в bIsUnrealTraceServerRunning значение WaitForUTSProcess(UnrealTraceServerName, Timeout, false)
78 Вызывает TestFalse("UnrealTraceServer should not be in processes", bIsUnrealTraceServerRunning)
80 Записывает в bConnectionStatus значение WaitForConnectionIconStatus(TraceStoreConnection, Timeout, true)
81 Вызывает TestTrue("Connection status should be true", bConnectionStatus)
83 Объявляет — FString UEPath = FPlatformProcess::GenerateApplicationPath("UnrealEditor", EBuildConfiguration::Development);
84 Объявляет — FString UEParameters = TEXT("");
85 Объявляет — constexpr bool bLaunchDetached = true;
86 Объявляет — constexpr bool bLaunchHidden = false;
87 Объявляет — constexpr bool bLaunchReallyHidden = false;
88 Объявляет — uint32 ProcessID = 0;
89 Объявляет — const int32 PriorityModifier = 0;
90 Объявляет — const TCHAR* OptionalWorkingDirectory = nullptr;
91 Объявляет — void* PipeWriteChild = nullptr;
92 Объявляет — void* PipeReadChild = nullptr;
93 Объявляет — FProcHandle EditorHandle = FPlatformProcess::CreateProc(*UEPath, *UEParameters, bLaunchDetached, bLaunchHidden, bLaunchReallyHidden, &ProcessID, PriorityModifier, OptionalWorkingDirectory, PipeWriteChild, PipeReadChild);
94 Если (!EditorHandle.IsValid())
96   Вызывает AddError("Editor should be started")
97   Возвращает true
100 Записывает в bIsUnrealTraceServerRunning значение WaitForUTSProcess(UnrealTraceServerName, Timeout, true)
101 Вызывает TestTrue("UnrealTraceServer should be in processes", bIsUnrealTraceServerRunning)
103 Записывает в bConnectionStatus значение WaitForConnectionIconStatus(TraceStoreConnection, Timeout, true)
104 Вызывает TestTrue("Connection status should be true", bConnectionStatus)
106 Вызывает FPlatformProcess::TerminateProc(EditorHandle)
108 Ветка препроцессора — #if PLATFORM_WINDOWS
109   Вызывает FPlatformProcess::ExecProcess(TEXT("taskkill"), *Command, nullptr, nullptr, nullptr)
110   Ветка препроцессора — #elif PLATFORM_MAC || PLATFORM_LINUX
111     Вызывает FPlatformProcess::ExecProcess(TEXT("/bin/sh"), *Command, nullptr, nullptr, nullptr)
114 Записывает в bIsUnrealTraceServerRunning значение WaitForUTSProcess(UnrealTraceServerName, Timeout, false)
115 Вызывает TestFalse("UnrealTraceServer should not be in processes", bIsUnrealTraceServerRunning)
117 Объявляет — FString Path = FPaths::RootDir() / TEXT("EngineTest/SourceAssets/Utrace/r423_win64_game_10478456.utrace");
118 Вызывает UE::Insights::FMiscUtils::OpenUnrealInsights(*(FString::Printf(TEXT("-InsightsTest -AutoQuit -NoUI -OpenTraceFile=\"%s\""), *Path)))
119 Записывает в bIsUnrealTraceServerRunning значение WaitForUTSProcess(UnrealTraceServerName, Timeout, true)
120 Вызывает TestTrue("UnrealTraceServer should be in processes", bIsUnrealTraceServerRunning)
122 Возвращает true
```

<a id="sym-984952"></a>

## FUnrealTraceServerStartingTest::RunTest::__anon4252c4ab0102

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Tests/FunctionalTests/UnrealTraceServerTests.cpp, строка 27 · function

```
bool FUnrealTraceServerStartingTest::RunTest::__anon4252c4ab0102(const FString& ProcessName, double Timeout, const bool bExpectedStatus)
```

Лямбда AST · строки 27–38

```
26 Захват лямбды — []
28 Объявляет — double StartTime = FPlatformTime::Seconds();
29 Цикл с условием — while (FPlatformTime::Seconds() - StartTime < Timeout)
31   Если (FPlatformProcess::IsApplicationRunning(*ProcessName) == bExpectedStatus)
33     Возвращает bExpectedStatus
35   Вызывает FPlatformProcess::Sleep(0.1f)
37 Возвращает !bExpectedStatus
```

<a id="sym-984953"></a>

## FUnrealTraceServerStartingTest::RunTest::__anon4252c4ab0202

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Tests/FunctionalTests/UnrealTraceServerTests.cpp, строка 41 · function

```
bool FUnrealTraceServerStartingTest::RunTest::__anon4252c4ab0202(UE::Trace::FStoreConnection& TraceStoreConnection, double Timeout, const bool bExpectedStatus)
```

Лямбда AST · строки 41–53

```
40 Захват лямбды — []
42 Объявляет — double StartTime = FPlatformTime::Seconds();
43 Цикл с условием — while (FPlatformTime::Seconds() - StartTime < Timeout)
45   Объявляет — bool bIsConnected = (TraceStoreConnection.GetStoreClient() != nullptr);
46   Если (bIsConnected == bExpectedStatus)
48     Возвращает bExpectedStatus
50   Вызывает FPlatformProcess::Sleep(0.1f)
52 Возвращает !bExpectedStatus
```

<a id="sym-984954"></a>

## UE::Insights::FTestUtils::FTestUtils

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Tests/TestUtils.cpp, строка 17 · function

```
UE::Insights::FTestUtils::FTestUtils(FAutomationTestBase * InTest)
```

AST · строки 17–20

```
17 Инициализирует — : Test(InTest)
19 Пустое тело функции.
```

<a id="sym-984955"></a>

## UE::Insights::FTestUtils::FileContainsString

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Tests/TestUtils.cpp, строка 24 · function

```
bool UE::Insights::FTestUtils::FileContainsString(const FString & PathToFile,const FString & ExpectedString,double Timeout) const
```

AST · строки 24–56

```
26 Объявляет — double StartTime = FPlatformTime::Seconds();
27 Цикл с условием — while (FPlatformTime::Seconds() - StartTime < Timeout)
29   Если (!FPaths::FileExists(PathToFile))
31     Вызывает Test->AddInfo("Unable to find EngineTest.log at " + PathToFile)
32     Вызывает FPlatformProcess::Sleep(0.1f)
34   Иначе
36     Объявляет — FString LogFileContents;
37     Объявляет — IPlatformFile& PlatformFile = FPlatformFileManager::Get().GetPlatformFile();
38     Объявляет — TUniquePtr<IFileHandle> FileHandle(PlatformFile.OpenRead(*PathToFile, true));
39     Если (FileHandle)
41       Объявляет — TArray<uint8> FileData;
42       Вызывает FileData.SetNumUninitialized(static_cast<int32>(FileHandle->Size()))
43       Вызывает FileHandle->Read(FileData.GetData(), FileData.Num())
44       Вызывает FFileHelper::BufferToString(LogFileContents, FileData.GetData(), FileData.Num())
46       Если (LogFileContents.Contains(ExpectedString))
48         Возвращает true
51     Вызывает FPlatformProcess::Sleep(0.1f)
55 Возвращает false
```

<a id="sym-984956"></a>

## UE::Insights::FTestUtils::FTestUtils

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Tests/TestUtils.h, строка 18 · prototype

```
UE::Insights::FTestUtils::FTestUtils(FAutomationTestBase * Test)
```

[Разбор связанной реализации](symbols-0985.md#sym-984954)

<a id="sym-984957"></a>

## UE::Insights::FTestUtils::FileContainsString

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Tests/TestUtils.h, строка 20 · prototype

```
bool UE::Insights::FTestUtils::FileContainsString(const FString & PathToFile,const FString & ExpectedString,double Timeout) const
```

[Разбор связанной реализации](symbols-0985.md#sym-984955)

<a id="sym-984958"></a>

## FTraceInsightsFrontendUnitTest::RunTest

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Tests/UnitTests.cpp, строка 8 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FTraceInsightsFrontendUnitTest,"System.Insights.Frontend.UnitTest",EAutomationTestFlags_ApplicationContextMask|EAutomationTestFlags::SmokeFilter)bool FTraceInsightsFrontendUnitTest::RunTest(const FString & Parameters)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 8–11

```
10 Возвращает true
```

<a id="sym-984959"></a>

## UE::Insights::IMPLEMENT_MODULE

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/TraceInsightsFrontendModule.cpp, строка 41 · prototype

```
UE::Insights::IMPLEMENT_MODULE(FTraceInsightsFrontendModule,TraceInsightsFrontend)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-984960"></a>

## UE::Insights::FTraceInsightsFrontendModule::StartupModule

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/TraceInsightsFrontendModule.cpp, строка 47 · function

```
void UE::Insights::FTraceInsightsFrontendModule::StartupModule()
```

AST · строки 47–61

```
49 Вызывает LLM_SCOPE_BYTAG(Insights)
51 Объявляет — ITraceInsightsCoreModule& TraceInsightsCoreModule = FModuleManager::LoadModuleChecked<ITraceInsightsCoreModule>("TraceInsightsCore");
53 Вызывает FInsightsFrontendStyle::Initialize()
54 Ветка препроцессора — #if !WITH_EDITOR
55   Вызывает FAppStyle::SetAppStyleSet(FInsightsFrontendStyle::Get())
58 Вызывает RegisterTabSpawners()
60 Записывает в LayoutIni значение GConfig->GetConfigFilename(TEXT("UnrealInsightsFrontendLayout"))
```

<a id="sym-984961"></a>

## UE::Insights::FTraceInsightsFrontendModule::ShutdownModule

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/TraceInsightsFrontendModule.cpp, строка 65 · function

```
void UE::Insights::FTraceInsightsFrontendModule::ShutdownModule()
```

AST · строки 65–81

```
67 Если (PersistentLayout.IsValid())
70   Вызывает FLayoutSaveRestore::SaveToConfig(LayoutIni, PersistentLayout.ToSharedRef())
71   Вызывает GConfig->Flush(false, LayoutIni)
74 Вызывает UnregisterTabSpawners()
76 Вызывает FInsightsFrontendStyle::Shutdown()
78 Вызывает TraceStoreConnection.Reset()
80 Вызывает InsightsAutomationController.Reset()
```

<a id="sym-984962"></a>

## UE::Insights::FTraceInsightsFrontendModule::ConnectToStore

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/TraceInsightsFrontendModule.cpp, строка 85 · function

```
bool UE::Insights::FTraceInsightsFrontendModule::ConnectToStore(const TCHAR * InStoreHost,uint32 InStorePort)
```

AST · строки 85–93

```
87 Если (!TraceStoreConnection.IsValid())
89   Записывает в TraceStoreConnection значение MakeShared<UE::Trace::FStoreConnection>()
92 Возвращает TraceStoreConnection->ConnectToStore(InStoreHost, InStorePort)
```

<a id="sym-984963"></a>

## UE::Insights::FTraceInsightsFrontendModule::RegisterTabSpawners

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/TraceInsightsFrontendModule.cpp, строка 97 · function

```
void UE::Insights::FTraceInsightsFrontendModule::RegisterTabSpawners()
```

AST · строки 97–137

```
99 Объявляет — using namespace UE::Insights;
105 Объявляет — FTabSpawnerEntry& TabSpawnerEntry = FGlobalTabmanager::Get()->RegisterNomadTabSpawner(FInsightsFrontendTabs::TraceStoreTabId, FOnSpawnTab::CreateRaw(this, &FTraceInsightsFrontendModule::SpawnTraceStoreTab)) .SetDisplayName(/*TraceStoreConfig.TabLabel.IsSet() ? TraceStoreConfig.TabLabel.GetValue() :*/ LOCTEXT("TraceStoreTabTitle", "Trace Store")) .SetTooltipText(/*TraceStoreConfig.TabTooltip.IsSet() ? TraceStoreConfig.TabTooltip.GetValue() :*/ LOCTEXT("TraceStoreTooltipText", "Open the Trace Store Browser.")) .SetIcon(/*TraceStoreConfig.TabIcon.IsSet() ? TraceStoreConfig.TabIcon.GetValue() :*/ FSlateIcon(FInsightsFrontendStyle::GetStyleSetName(), "Icons.TraceStore"));
111 Объявляет — TSharedRef<FWorkspaceItem> Group = /*TraceStoreConfig.WorkspaceGroup.IsValid() ? TraceStoreConfig.WorkspaceGroup.ToSharedRef() : */ WorkspaceMenu::GetMenuStructure().GetDeveloperToolsProfilingCategory();
114 Вызывает TabSpawnerEntry.SetGroup(Group)
121 Объявляет — FTabSpawnerEntry& TabSpawnerEntry = FGlobalTabmanager::Get()->RegisterNomadTabSpawner(FInsightsFrontendTabs::ConnectionTabId, FOnSpawnTab::CreateRaw(this, &FTraceInsightsFrontendModule::SpawnConnectionTab)) .SetDisplayName(/*ConnectionConfig.TabLabel.IsSet() ? ConnectionConfig.TabLabel.GetValue() :*/ LOCTEXT("ConnectionTabTitle", "Connection")) .SetTooltipText(/*ConnectionConfig.TabTooltip.IsSet() ? ConnectionConfig.TabTooltip.GetValue() :*/ LOCTEXT("ConnectionTooltipText", "Open the Connection tab.")) .SetIcon(/*ConnectionConfig.TabIcon.IsSet() ? ConnectionConfig.TabIcon.GetValue() : */ FSlateIcon(FInsightsFrontendStyle::GetStyleSetName(), "Icons.Connection"));
127 Объявляет — TSharedRef<FWorkspaceItem> Group = /*ConnectionConfig.WorkspaceGroup.IsValid() ? ConnectionConfig.WorkspaceGroup.ToSharedRef() :*/ WorkspaceMenu::GetMenuStructure().GetDeveloperToolsProfilingCategory();
130 Вызывает TabSpawnerEntry.SetGroup(Group)
133 Записывает в InsightsAutomationController значение MakeShared<FInsightsAutomationController>()
135 Вызывает InsightsAutomationController->Initialize()
136 Вызывает InsightsAutomationController->SetAutoQuit(CreateWindowParams.bAutoQuit)
```

<a id="sym-984964"></a>

## UE::Insights::FTraceInsightsFrontendModule::UnregisterTabSpawners

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/TraceInsightsFrontendModule.cpp, строка 141 · function

```
void UE::Insights::FTraceInsightsFrontendModule::UnregisterTabSpawners()
```

AST · строки 141–145

```
143 Вызывает FGlobalTabmanager::Get()->UnregisterNomadTabSpawner(FInsightsFrontendTabs::ConnectionTabId)
144 Вызывает FGlobalTabmanager::Get()->UnregisterNomadTabSpawner(FInsightsFrontendTabs::TraceStoreTabId)
```

<a id="sym-984965"></a>

## UE::Insights::FTraceInsightsFrontendModule::CreateFrontendWindow

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/TraceInsightsFrontendModule.cpp, строка 149 · function

```
void UE::Insights::FTraceInsightsFrontendModule::CreateFrontendWindow(const FCreateFrontendWindowParams & InParams)
```

AST · строки 149–264

```
151 Записывает в CreateWindowParams значение InParams
153 Вызывает RegisterTabSpawners()
158 Объявляет — const bool bEmbedTitleAreaContent = false;
161 Объявляет — FDisplayMetrics DisplayMetrics;
162 Вызывает FSlateApplication::Get().GetDisplayMetrics(DisplayMetrics)
163 Объявляет — const float DPIScaleFactor = FPlatformApplicationMisc::GetDPIScaleFactorAtPoint( static_cast<float>(DisplayMetrics.PrimaryDisplayWorkAreaRect.Left), static_cast<float>(DisplayMetrics.PrimaryDisplayWorkAreaRect.Top));
167 Объявляет — const FVector2D ClientSize(1280.0f * DPIScaleFactor, 720.0f * DPIScaleFactor);
169 Объявляет — TSharedRef<SWindow> RootWindow = SNew(SWindow) .Title(NSLOCTEXT("TraceInsightsModule", "UnrealInsightsBrowserAppName", "Unreal Insights Frontend")) .CreateTitleBar(!bEmbedTitleAreaContent) .SupportsMaximize(true) .SupportsMinimize(true) .IsInitiallyMaximized(false) .IsInitiallyMinimized(false) .SizingRule(ESizingRule::UserSized) .AutoCenter(EAutoCenter::PreferredWorkArea) .ClientSize(ClientSize) .AdjustInitialSizeAndPositionForDPIScale(false);
183 Объявляет — const bool bShowRootWindowImmediately = false;
184 Вызывает FSlateApplication::Get().AddWindow(RootWindow, bShowRootWindowImmediately)
186 Вызывает FGlobalTabmanager::Get()->SetRootWindow(RootWindow)
187 Вызывает FGlobalTabmanager::Get()->SetAllowWindowMenuBar(true)
189 Вызывает FSlateNotificationManager::Get().SetRootWindow(RootWindow)
194 Объявляет — TSharedRef<FTabManager::FLayout> DefaultLayout = FTabManager::NewLayout("UnrealInsightsFrontend_v1.0");
195 Вызывает DefaultLayout->AddArea ( FTabManager::NewPrimaryArea() ->Split ( FTabManager::NewStack() ->AddTab(FInsightsFrontendTabs::TraceStoreTabId, ETabState::OpenedTab) ->AddTab(FInsightsFrontendTabs::ConnectionTabId, ETabState::OpenedTab) ->AddTab(FName("SessionFrontend"), ETabState::OpenedTab) ->SetForegroundTab(FInsightsFrontendTabs::TraceStoreTabId) ) )
209 Вызывает DefaultLayout->AddArea ( FTabManager::NewArea(800.0f * DPIScaleFactor, 400.0f * DPIScaleFactor) ->SetWindow(FVector2D(10.0f * DPIScaleFactor, 10.0f * DPIScaleFactor), false) ->Split ( FTabManager::NewStack()->AddTab(FTabId("WidgetReflector"), InParams.bAllowDebugTools ? ETabState::OpenedTab : ETabState::ClosedTab) ) )
220 Записывает в PersistentLayout значение FLayoutSaveRestore::LoadFromConfig(LayoutIni, DefaultLayout)
223 Объявляет — const EOutputCanBeNullptr OutputCanBeNullptr = EOutputCanBeNullptr::Never;
224 Объявляет — TSharedPtr<SWidget> Content = FGlobalTabmanager::Get()->RestoreFrom(PersistentLayout.ToSharedRef(), RootWindow, bEmbedTitleAreaContent, OutputCanBeNullptr);
226 Вызывает RootWindow->SetContent( SNew(SOverlay) + SOverlay::Slot() .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) [ Content.ToSharedRef() ] + SOverlay::Slot() .HAlign(HAlign_Right) .VAlign(VAlign_Top) .Padding(0.0f, 15.0f, 4.0f, 0.0f) [ VersionWidgetVM->CreateWidget() ] )
249 Вызывает RootWindow->ShowWindow()
250 Объявляет — const bool bForceWindowToFront = true;
251 Вызывает RootWindow->BringToFront(bForceWindowToFront)
256 Объявляет — TSharedPtr<STraceStoreWindow> TraceStoreWnd = GetTraceStoreWindow();
257 Если (TraceStoreWnd.IsValid())
259   Вызывает TraceStoreWnd->SetEnableAutomaticTesting(InParams.bInitializeTesting)
260   Вызывает TraceStoreWnd->SetEnableDebugTools(InParams.bAllowDebugTools)
261   Вызывает TraceStoreWnd->SetStartProcessWithStompMalloc(InParams.bStartProcessWithStompMalloc)
262   Вызывает TraceStoreWnd->SetDisableFramerateThrottle(InParams.bDisableFramerateThrottle)
```

<a id="sym-984966"></a>

## UE::Insights::SLockedTab::OnDragDetected

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/TraceInsightsFrontendModule.cpp, строка 273 · function

```
FReply UE::Insights::SLockedTab::OnDragDetected(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

Возвращает результат FReply::Handled без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 273–276

```
275 Возвращает FReply::Handled()
```

<a id="sym-984967"></a>

## UE::Insights::FTraceInsightsFrontendModule::SpawnTraceStoreTab

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/TraceInsightsFrontendModule.cpp, строка 281 · function

```
TSharedRef<SDockTab> UE::Insights::FTraceInsightsFrontendModule::SpawnTraceStoreTab(const FSpawnTabArgs & Args)
```

AST · строки 281–305

```
283 Объявляет — const TSharedRef<SDockTab> DockTab = SNew(SLockedTab) .TabRole(ETabRole::MajorTab);
286 Вызывает DockTab->SetOnTabClosed(SDockTab::FOnTabClosedCallback::CreateRaw(this, &FTraceInsightsFrontendModule::OnTraceStoreTabClosed))
288 Если (!TraceStoreConnection.IsValid())
290   Записывает в TraceStoreConnection значение MakeShared<UE::Trace::FStoreConnection>()
293 Объявляет — TSharedRef<STraceStoreWindow> Window = SNew(STraceStoreWindow, TraceStoreConnection.ToSharedRef());
294 Вызывает DockTab->SetContent(Window)
296 Записывает в TraceStoreWindow значение Window
298 Если (!bIsMainTabSet)
300   Вызывает FGlobalTabmanager::Get()->SetMainTab(DockTab)
301   Записывает в bIsMainTabSet значение true
304 Возвращает DockTab
```

<a id="sym-984968"></a>

## UE::Insights::FTraceInsightsFrontendModule::OnTraceStoreTabClosed

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/TraceInsightsFrontendModule.cpp, строка 309 · function

```
void UE::Insights::FTraceInsightsFrontendModule::OnTraceStoreTabClosed(TSharedRef<SDockTab> TabBeingClosed)
```

AST · строки 309–315

```
311 Вызывает TraceStoreWindow.Reset()
314 Вызывает TabBeingClosed->SetOnTabClosed(SDockTab::FOnTabClosedCallback())
```

<a id="sym-984969"></a>

## UE::Insights::FTraceInsightsFrontendModule::SpawnConnectionTab

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/TraceInsightsFrontendModule.cpp, строка 319 · function

```
TSharedRef<SDockTab> UE::Insights::FTraceInsightsFrontendModule::SpawnConnectionTab(const FSpawnTabArgs & Args)
```

AST · строки 319–339

```
321 Объявляет — const TSharedRef<SDockTab> DockTab = SNew(SLockedTab) .TabRole(ETabRole::MajorTab) .CanEverClose(false) .OnCanCloseTab_Lambda([]() { return false; });
326 Вызывает DockTab->SetOnTabClosed(SDockTab::FOnTabClosedCallback::CreateRaw(this, &FTraceInsightsFrontendModule::OnConnectionTabClosed))
328 Если (!TraceStoreConnection.IsValid())
330   Записывает в TraceStoreConnection значение MakeShared<UE::Trace::FStoreConnection>()
333 Объявляет — TSharedRef<SConnectionWindow> Window = SNew(SConnectionWindow, TraceStoreConnection.ToSharedRef());
334 Вызывает DockTab->SetContent(Window)
336 Записывает в ConnectionWindow значение Window
338 Возвращает DockTab
```

<a id="sym-984970"></a>

## UE::Insights::FTraceInsightsFrontendModule::SpawnConnectionTab::__anon7f9be6f20102

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/TraceInsightsFrontendModule.cpp, строка 324 · function

```
UE::Insights::FTraceInsightsFrontendModule::SpawnConnectionTab::__anon7f9be6f20102()
```

Лямбда AST · строки 324–324

```
324 Захват лямбды — []
324 Возвращает false
```

<a id="sym-984971"></a>

## UE::Insights::FTraceInsightsFrontendModule::OnConnectionTabClosed

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/TraceInsightsFrontendModule.cpp, строка 343 · function

```
void UE::Insights::FTraceInsightsFrontendModule::OnConnectionTabClosed(TSharedRef<SDockTab> TabBeingClosed)
```

AST · строки 343–349

```
345 Вызывает ConnectionWindow.Reset()
348 Вызывает TabBeingClosed->SetOnTabClosed(SDockTab::FOnTabClosedCallback())
```

<a id="sym-984972"></a>

## UE::Insights::FTraceInsightsFrontendModule::GetSettings

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/TraceInsightsFrontendModule.cpp, строка 353 · function

```
FInsightsFrontendSettings & UE::Insights::FTraceInsightsFrontendModule::GetSettings()
```

Границы Ctags · строки 353–361

```
355 Если (!Settings.IsValid())
357   Записывает в Settings значение MakeShared<FInsightsFrontendSettings>()
360 Возвращает *Settings
```

<a id="sym-984973"></a>

## UE::Insights::FTraceInsightsFrontendModule::RunAutomationTests

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/TraceInsightsFrontendModule.cpp, строка 365 · function

```
void UE::Insights::FTraceInsightsFrontendModule::RunAutomationTests(const FString & InCmd)
```

AST · строки 365–380

```
367 Ветка препроцессора — #if INSIGHTS_ENABLE_AUTOMATION
369   Объявляет — FString ActualCmd = InCmd;
370   Вызывает ActualCmd.TrimCharInline(TEXT('\"'), nullptr)
371   Вызывает ActualCmd.TrimCharInline(TEXT('\''), nullptr)
373   Если (ActualCmd.StartsWith(TEXT("Automation RunTests")))
375     Вызывает InsightsAutomationController->RunTests(InCmd)
377   Ветка препроцессора — #else
378     Вызывает UE_LOGF(LogInsightsFrontend, Error, "Automated test could not execute because INSIGHTS_ENABLE_AUTOMATION is disabled.")
```

<a id="sym-984974"></a>

## UE::Insights::FTraceInsightsFrontendModule::FTraceInsightsFrontendModule

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/TraceInsightsFrontendModule.h, строка 29 · function

```
UE::Insights::FTraceInsightsFrontendModule::FTraceInsightsFrontendModule()
```

AST · строки 29–32

```
30 Инициализирует — : VersionWidgetVM(MakeShared<FVersionWidget>())
31 Пустое тело функции.
```

<a id="sym-984975"></a>

## UE::Insights::FTraceInsightsFrontendModule::~FTraceInsightsFrontendModule

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/TraceInsightsFrontendModule.h, строка 33 · prototype

```
UE::Insights::FTraceInsightsFrontendModule::~FTraceInsightsFrontendModule()
```

Явное объявление · строки 33–33

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-984976"></a>

## UE::Insights::FTraceInsightsFrontendModule::StartupModule

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/TraceInsightsFrontendModule.h, строка 38 · prototype

```
void UE::Insights::FTraceInsightsFrontendModule::StartupModule()
```

[Разбор связанной реализации](symbols-0985.md#sym-984960)

<a id="sym-984977"></a>

## UE::Insights::FTraceInsightsFrontendModule::ShutdownModule

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/TraceInsightsFrontendModule.h, строка 39 · prototype

```
void UE::Insights::FTraceInsightsFrontendModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0985.md#sym-984961)

<a id="sym-984978"></a>

## UE::Insights::FTraceInsightsFrontendModule::SupportsDynamicReloading

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/TraceInsightsFrontendModule.h, строка 41 · function

```
bool UE::Insights::FTraceInsightsFrontendModule::SupportsDynamicReloading()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 41–44

```
43 Возвращает false
```

<a id="sym-984979"></a>

## UE::Insights::FTraceInsightsFrontendModule::ConnectToStore

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/TraceInsightsFrontendModule.h, строка 49 · prototype

```
bool UE::Insights::FTraceInsightsFrontendModule::ConnectToStore(const TCHAR * InStoreHost,uint32 InStorePort=0)
```

[Разбор связанной реализации](symbols-0985.md#sym-984962)

<a id="sym-984980"></a>

## UE::Insights::FTraceInsightsFrontendModule::CreateFrontendWindow

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/TraceInsightsFrontendModule.h, строка 51 · prototype

```
void UE::Insights::FTraceInsightsFrontendModule::CreateFrontendWindow(const FCreateFrontendWindowParams & Params)
```

[Разбор связанной реализации](symbols-0985.md#sym-984965)

<a id="sym-984981"></a>

## UE::Insights::FTraceInsightsFrontendModule::GetTraceStoreWindow

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/TraceInsightsFrontendModule.h, строка 53 · function

```
TSharedPtr<STraceStoreWindow> UE::Insights::FTraceInsightsFrontendModule::GetTraceStoreWindow() const
```

Возвращает результат TraceStoreWindow.Pin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 53–53

```
53 Возвращает TraceStoreWindow.Pin()
```

<a id="sym-984982"></a>

## UE::Insights::FTraceInsightsFrontendModule::GetConnectionWindow

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/TraceInsightsFrontendModule.h, строка 54 · function

```
TSharedPtr<SConnectionWindow> UE::Insights::FTraceInsightsFrontendModule::GetConnectionWindow() const
```

Возвращает результат ConnectionWindow.Pin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 54–54

```
54 Возвращает ConnectionWindow.Pin()
```

<a id="sym-984983"></a>

## UE::Insights::FTraceInsightsFrontendModule::RunAutomationTests

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/TraceInsightsFrontendModule.h, строка 56 · prototype

```
void UE::Insights::FTraceInsightsFrontendModule::RunAutomationTests(const FString & InCmd)
```

[Разбор связанной реализации](symbols-0985.md#sym-984973)

<a id="sym-984984"></a>

## UE::Insights::FTraceInsightsFrontendModule::GetSettings

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/TraceInsightsFrontendModule.h, строка 60 · prototype

```
FInsightsFrontendSettings & UE::Insights::FTraceInsightsFrontendModule::GetSettings()
```

[Разбор связанной реализации](symbols-0985.md#sym-984972)

<a id="sym-984985"></a>

## UE::Insights::FTraceInsightsFrontendModule::RegisterTabSpawners

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/TraceInsightsFrontendModule.h, строка 63 · prototype

```
void UE::Insights::FTraceInsightsFrontendModule::RegisterTabSpawners()
```

[Разбор связанной реализации](symbols-0985.md#sym-984963)

<a id="sym-984986"></a>

## UE::Insights::FTraceInsightsFrontendModule::UnregisterTabSpawners

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/TraceInsightsFrontendModule.h, строка 64 · prototype

```
void UE::Insights::FTraceInsightsFrontendModule::UnregisterTabSpawners()
```

[Разбор связанной реализации](symbols-0985.md#sym-984964)

<a id="sym-984987"></a>

## UE::Insights::FTraceInsightsFrontendModule::SpawnTraceStoreTab

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/TraceInsightsFrontendModule.h, строка 67 · prototype

```
TSharedRef<SDockTab> UE::Insights::FTraceInsightsFrontendModule::SpawnTraceStoreTab(const FSpawnTabArgs & Args)
```

[Разбор связанной реализации](symbols-0985.md#sym-984967)

Комментарий исходника

```
Called to spawn the Trace Store major tab.
```

<a id="sym-984988"></a>

## UE::Insights::FTraceInsightsFrontendModule::OnTraceStoreTabClosed

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/TraceInsightsFrontendModule.h, строка 70 · prototype

```
void UE::Insights::FTraceInsightsFrontendModule::OnTraceStoreTabClosed(TSharedRef<SDockTab> TabBeingClosed)
```

[Разбор связанной реализации](symbols-0985.md#sym-984968)

Комментарий исходника

```
Callback called when the Trace Store major tab is closed.
```

<a id="sym-984989"></a>

## UE::Insights::FTraceInsightsFrontendModule::SpawnConnectionTab

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/TraceInsightsFrontendModule.h, строка 73 · prototype

```
TSharedRef<SDockTab> UE::Insights::FTraceInsightsFrontendModule::SpawnConnectionTab(const FSpawnTabArgs & Args)
```

[Разбор связанной реализации](symbols-0985.md#sym-984969)

Комментарий исходника

```
Called to spawn the Connection major tab.
```

<a id="sym-984990"></a>

## UE::Insights::FTraceInsightsFrontendModule::OnConnectionTabClosed

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/TraceInsightsFrontendModule.h, строка 76 · prototype

```
void UE::Insights::FTraceInsightsFrontendModule::OnConnectionTabClosed(TSharedRef<SDockTab> TabBeingClosed)
```

[Разбор связанной реализации](symbols-0985.md#sym-984971)

Комментарий исходника

```
Callback called when the Connection major tab is closed.
```

<a id="sym-984991"></a>

## UE::Insights::TTraceSetFilter::BuildMenu

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/ViewModels/TraceSetFilter.cpp, строка 21 · function

```
void UE::Insights::TTraceSetFilter::BuildMenu(FMenuBuilder & InMenuBuilder,STraceStoreWindow & Window)
```

AST · строки 21–109

```
25 Объявляет — FUIAction Action;
26 Записывает в Action.ExecuteAction значение FExecuteAction::CreateLambda([this, &Window]() { if (FilterSet.IsEmpty()) { FilterSet.Reset(); for (const TSharedPtr<FTraceViewModel>& Trace : Window.GetAllAvailableTraces()) { FilterSet.Add(GetFilterValueForTrace(*Trace)); } } else { FilterSet.Reset(); } Window.OnFilterChanged(); })
42 Записывает в Action.GetActionCheckState значение FGetActionCheckState::CreateLambda([this]() { return FilterSet.IsEmpty() ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; })
47 Вызывает InMenuBuilder.AddMenuEntry( ToggleAllActionLabel, ToggleAllActionTooltip.IsEmpty() ? TAttribute<FText>() : ToggleAllActionTooltip, FSlateIcon(), Action, NAME_None, EUserInterfaceActionType::ToggleButton)
56 Вызывает InMenuBuilder.AddSeparator()
58 Объявляет — TArray<TSetType> DefaultValues;
59 Вызывает AddDefaultValues(DefaultValues)
61 Объявляет — TMap<TSetType, uint32> AllUniqueValues;
62 Перебор — for (const TSetType& Value : DefaultValues)
64   Вызывает AllUniqueValues.Add(Value, 0)
66 Перебор — for (const TSharedPtr<FTraceViewModel>& Trace : Window.GetAllAvailableTraces())
68   Объявляет — TSetType Value = GetFilterValueForTrace(*Trace);
69   Если (AllUniqueValues.Contains(Value))
71     Операция — AllUniqueValues[Value]++
73   Иначе
75     Вызывает AllUniqueValues.Add(Value, 1)
78 Вызывает AllUniqueValues.KeySort([](const TSetType& A, const TSetType& B) { return A < B; })
80 Перебор — for (const auto& Pair : AllUniqueValues)
82   Объявляет — const TSetType& Value = Pair.Key;
83   Объявляет — FUIAction Action;
84   Записывает в Action.ExecuteAction значение FExecuteAction::CreateLambda([this, Value, &Window]() { if (FilterSet.Contains(Value)) { FilterSet.Remove(Value); } else { FilterSet.Add(Value); } Window.OnFilterChanged(); })
96   Записывает в Action.GetActionCheckState значение FGetActionCheckState::CreateLambda([this, Value]() { return FilterSet.Contains(Value) ? ECheckBoxState::Unchecked : ECheckBoxState::Checked; })
101   Вызывает InMenuBuilder.AddMenuEntry( FText::Format(LOCTEXT("FilterValue_Fmt", "{0} ({1})"), ValueToText(Value), FText::AsNumber(Pair.Value)), TAttribute<FText>(), // no tooltip FSlateIcon(), Action, NAME_None, EUserInterfaceActionType::ToggleButton)
```

<a id="sym-984992"></a>

## UE::Insights::TTraceSetFilter::BuildMenu::__anon7fe27e630102

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/ViewModels/TraceSetFilter.cpp, строка 27 · function

```
UE::Insights::TTraceSetFilter::BuildMenu::__anon7fe27e630102()
```

Лямбда AST · строки 27–41

```
26 Захват лямбды — [this, &Window]
28 Если (FilterSet.IsEmpty())
30   Вызывает FilterSet.Reset()
31   Перебор — for (const TSharedPtr<FTraceViewModel>& Trace : Window.GetAllAvailableTraces())
33     Вызывает FilterSet.Add(GetFilterValueForTrace(*Trace))
36 Иначе
38   Вызывает FilterSet.Reset()
40 Вызывает Window.OnFilterChanged()
```

<a id="sym-984993"></a>

## UE::Insights::TTraceSetFilter::BuildMenu::__anon7fe27e630202

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/ViewModels/TraceSetFilter.cpp, строка 43 · function

```
UE::Insights::TTraceSetFilter::BuildMenu::__anon7fe27e630202()
```

Лямбда AST · строки 43–45

```
42 Захват лямбды — [this]
44 Возвращает FilterSet.IsEmpty() ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-984994"></a>

## UE::Insights::TTraceSetFilter::BuildMenu::__anon7fe27e630302

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/ViewModels/TraceSetFilter.cpp, строка 78 · function

```
UE::Insights::TTraceSetFilter::BuildMenu::__anon7fe27e630302(const TSetType& A, const TSetType& B)
```

Лямбда AST · строки 78–78

```
78 Захват лямбды — []
78 Возвращает A < B
```

<a id="sym-984995"></a>

## UE::Insights::TTraceSetFilter::BuildMenu::__anon7fe27e630402

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/ViewModels/TraceSetFilter.cpp, строка 85 · function

```
UE::Insights::TTraceSetFilter::BuildMenu::__anon7fe27e630402()
```

Лямбда AST · строки 85–95

```
84 Захват лямбды — [this, Value, &Window]
86 Если (FilterSet.Contains(Value))
88   Вызывает FilterSet.Remove(Value)
90 Иначе
92   Вызывает FilterSet.Add(Value)
94 Вызывает Window.OnFilterChanged()
```

<a id="sym-984996"></a>

## UE::Insights::TTraceSetFilter::BuildMenu::__anon7fe27e630502

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/ViewModels/TraceSetFilter.cpp, строка 97 · function

```
UE::Insights::TTraceSetFilter::BuildMenu::__anon7fe27e630502()
```

Лямбда AST · строки 97–99

```
96 Захват лямбды — [this, Value]
98 Возвращает FilterSet.Contains(Value) ? ECheckBoxState::Unchecked : ECheckBoxState::Checked
```

<a id="sym-984997"></a>

## UE::Insights::TTraceSetFilter::TTraceSetFilter

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/ViewModels/TraceSetFilter.cpp, строка 114 · function

```
UE::Insights::TTraceSetFilter::TTraceSetFilter()
```

AST · строки 114–118

```
116 Записывает в ToggleAllActionLabel значение LOCTEXT("ToggleAll_Label", "Show/Hide All")
117 Записывает в UndefinedValueLabel значение LOCTEXT("UndefinedValueLabel", "N/A")
```

<a id="sym-984998"></a>

## UE::Insights::FTraceFilterByPlatform::FTraceFilterByPlatform

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/ViewModels/TraceSetFilter.cpp, строка 124 · function

```
UE::Insights::FTraceFilterByPlatform::FTraceFilterByPlatform()
```

AST · строки 124–127

```
126 Записывает в ToggleAllActionTooltip значение LOCTEXT("FilterByPlatform_ToggleAll_Tooltip", "Shows or hides traces for all platforms.")
```

<a id="sym-984999"></a>

## UE::Insights::FTraceFilterByAppName::FTraceFilterByAppName

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/ViewModels/TraceSetFilter.cpp, строка 131 · function

```
UE::Insights::FTraceFilterByAppName::FTraceFilterByAppName()
```

AST · строки 131–134

```
133 Записывает в ToggleAllActionTooltip значение LOCTEXT("FilterByAppName_ToggleAll_Tooltip", "Shows or hides traces for all app names.")
```

<a id="sym-985000"></a>

## UE::Insights::FTraceFilterByBuildConfig::FTraceFilterByBuildConfig

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/ViewModels/TraceSetFilter.cpp, строка 138 · function

```
UE::Insights::FTraceFilterByBuildConfig::FTraceFilterByBuildConfig()
```

AST · строки 138–141

```
140 Записывает в ToggleAllActionTooltip значение LOCTEXT("FilterByBuildConfig_ToggleAll_Tooltip", "Shows or hides traces for all build configurations.")
```

