# Записи 975001–976000

[По модулям](README.md) · [Предыдущий том](symbols-0975.md) · [Следующий том](symbols-0977.md)

<a id="sym-975001"></a>

## UE::Insights::MemoryProfiler::SMemTagTreeView::TagSet_OnGenerateWidget

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemTagTreeView.cpp, строка 576 · function

```
TSharedRef<SWidget> UE::Insights::MemoryProfiler::SMemTagTreeView::TagSet_OnGenerateWidget(TSharedPtr<FMemoryTagSetId> InTagSet) const
```

AST · строки 576–600

```
578 Объявляет — FText TagSetName;
579 Если (InTagSet.IsValid())
581   Объявляет — TSharedPtr<SMemoryProfilerWindow> ProfilerWindow = GetProfilerWindow();
582   Если (ProfilerWindow.IsValid())
584     Объявляет — FMemorySharedState& SharedState = ProfilerWindow->GetSharedState();
585     Объявляет — const FMemoryTagSet* TagSet = SharedState.GetTagSetById(*InTagSet);
586     Если (TagSet)
588       Записывает в TagSetName значение FText::FromString(TagSet->GetName())
592   Если (TagSetName.IsEmpty())
594     Записывает в TagSetName значение FText::AsNumber((int64)(*InTagSet))
598 Возвращает SNew(STextBlock) .Text(TagSetName)
```

<a id="sym-975002"></a>

## UE::Insights::MemoryProfiler::SMemTagTreeView::TagSet_GetSelectedText

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemTagTreeView.cpp, строка 604 · function

```
FText UE::Insights::MemoryProfiler::SMemTagTreeView::TagSet_GetSelectedText() const
```

AST · строки 604–617

```
606 Объявляет — TSharedPtr<SMemoryProfilerWindow> ProfilerWindow = GetProfilerWindow();
607 Если (ProfilerWindow.IsValid())
609   Объявляет — FMemorySharedState& SharedState = ProfilerWindow->GetSharedState();
610   Объявляет — const FMemoryTagSet* TagSet = SharedState.GetTagSetById(TagSetFilter);
611   Если (TagSet)
613     Возвращает FText::FromString(TagSet->GetName())
616 Возвращает FText::GetEmpty()
```

<a id="sym-975003"></a>

## UE::Insights::MemoryProfiler::SMemTagTreeView::ConstructHideAllButton

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemTagTreeView.cpp, строка 622 · function

```
BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION TSharedRef<SButton> UE::Insights::MemoryProfiler::SMemTagTreeView::ConstructHideAllButton()
```

AST · строки 622–639

```
624 Возвращает SNew(SButton) .ButtonStyle(&FAppStyle::Get().GetWidgetStyle<FButtonStyle>("SimpleButton")) .ToolTipText(LOCTEXT("RemoveAllGraphTracks_ToolTip", "Remove memory graph tracks (LLM graph series) for all memory tags.")) .OnClicked(this, &SMemTagTreeView::HideAllTracks_OnClicked) .ContentPadding(FMargin(2.0f, 2.0f, 2.0f, 2.0f)) [ SNew(SBox) .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ SNew(SImage) .ColorAndOpacity(FSlateColor::UseForeground()) .Image(FInsightsStyle::Get().GetBrush("Icons.RemoveMemTagGraphs")) ] ]
```

<a id="sym-975004"></a>

## UE::Insights::MemoryProfiler::SMemTagTreeView::ConstructShowSelectedButton

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemTagTreeView.cpp, строка 645 · function

```
END_SLATE_FUNCTION_BUILD_OPTIMIZATION BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION TSharedRef<SButton> UE::Insights::MemoryProfiler::SMemTagTreeView::ConstructShowSelectedButton()
```

AST · строки 645–663

```
647 Возвращает SNew(SButton) .ButtonStyle(&FAppStyle::Get().GetWidgetStyle<FButtonStyle>("SimpleButton")) .ToolTipText(LOCTEXT("CreateGraphTracksForSelectedMemTags_ToolTip", "Create memory graph tracks (LLM graph series) for the selected memory tags.")) .OnClicked(this, &SMemTagTreeView::ShowSelectedTracks_OnClicked) .IsEnabled(this, &SMemTagTreeView::CanCreateGraphTracksForSelectedMemTags) .ContentPadding(FMargin(2.0f, 2.0f, 2.0f, 2.0f)) [ SNew(SBox) .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ SNew(SImage) .ColorAndOpacity(FSlateColor::UseForeground()) .Image(FInsightsStyle::Get().GetBrush("Icons.AddMemTagGraphs")) ] ]
```

<a id="sym-975005"></a>

## UE::Insights::MemoryProfiler::SMemTagTreeView::ConstructTrackHeightControls

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemTagTreeView.cpp, строка 669 · function

```
END_SLATE_FUNCTION_BUILD_OPTIMIZATION BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION TSharedRef<SWidget> UE::Insights::MemoryProfiler::SMemTagTreeView::ConstructTrackHeightControls()
```

AST · строки 669–703

```
671 Возвращает SNew(SSegmentedControl<uint32>) .OnValueChanged_Lambda([this](uint32 InValue) { TSharedPtr<SMemoryProfilerWindow> ProfilerWindow = GetProfilerWindow(); if (ProfilerWindow.IsValid()) { FMemorySharedState& SharedState = ProfilerWindow->GetSharedState(); SharedState.SetTrackHeightMode((EMemoryTrackHeightMode)InValue); } }) .Value_Lambda([this] { TSharedPtr<SMemoryProfilerWindow> ProfilerWindow = GetProfilerWindow(); if (ProfilerWindow.IsValid()) { FMemorySharedState& SharedState = ProfilerWindow->GetSharedState(); return (uint32)SharedState.GetTrackHeightMode(); } return (uint32)EMemoryTrackHeightMode::Medium; }) + SSegmentedControl<uint32>::Slot((uint32)EMemoryTrackHeightMode::Small) .Icon(FInsightsStyle::GetBrush("Icons.SizeSmall")) .ToolTip(LOCTEXT("SmallHeight_ToolTip", "Change height of all LLM Tag graph tracks to Small.")) + SSegmentedControl<uint32>::Slot((uint32)EMemoryTrackHeightMode::Medium) .Icon(FInsightsStyle::GetBrush("Icons.SizeMedium")) .ToolTip(LOCTEXT("MediumHeight_ToolTip", "Change height of all LLM Tag graph tracks to Medium.")) + SSegmentedControl<uint32>::Slot((uint32)EMemoryTrackHeightMode::Large) .Icon(FInsightsStyle::GetBrush("Icons.SizeLarge")) .ToolTip(LOCTEXT("LargeHeight_ToolTip", "Change height of all LLM Tag graph tracks to Large."))
```

<a id="sym-975006"></a>

## UE::Insights::MemoryProfiler::SMemTagTreeView::ConstructTrackHeightControls::__anon66f095de0a02

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemTagTreeView.cpp, строка 673 · function

```
UE::Insights::MemoryProfiler::SMemTagTreeView::ConstructTrackHeightControls::__anon66f095de0a02(uint32 InValue)
```

Лямбда AST · строки 673–680

```
672 Захват лямбды — [this]
674 Объявляет — TSharedPtr<SMemoryProfilerWindow> ProfilerWindow = GetProfilerWindow();
675 Если (ProfilerWindow.IsValid())
677   Объявляет — FMemorySharedState& SharedState = ProfilerWindow->GetSharedState();
678   Вызывает SharedState.SetTrackHeightMode((EMemoryTrackHeightMode)InValue)
```

<a id="sym-975007"></a>

## UE::Insights::MemoryProfiler::SMemTagTreeView::ConstructTrackHeightControls::__anon66f095de0b02

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemTagTreeView.cpp, строка 682 · function

```
UE::Insights::MemoryProfiler::SMemTagTreeView::ConstructTrackHeightControls::__anon66f095de0b02
```

Лямбда AST · строки 682–690

```
681 Захват лямбды — [this]
683 Объявляет — TSharedPtr<SMemoryProfilerWindow> ProfilerWindow = GetProfilerWindow();
684 Если (ProfilerWindow.IsValid())
686   Объявляет — FMemorySharedState& SharedState = ProfilerWindow->GetSharedState();
687   Возвращает (uint32)SharedState.GetTrackHeightMode()
689 Возвращает (uint32)EMemoryTrackHeightMode::Medium
```

<a id="sym-975008"></a>

## UE::Insights::MemoryProfiler::SMemTagTreeView::ConstructBudgetSettings

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemTagTreeView.cpp, строка 709 · function

```
END_SLATE_FUNCTION_BUILD_OPTIMIZATION BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION TSharedRef<SWidget> UE::Insights::MemoryProfiler::SMemTagTreeView::ConstructBudgetSettings()
```

AST · строки 709–737

```
711 Возвращает SNew(SComboButton) .ComboButtonStyle(FAppStyle::Get(), "SimpleComboButton") .OnGetMenuContent(this, &SMemTagTreeView::MakeBudgetSettingsMenu) .ToolTipText(LOCTEXT("BudgetSettingsToolTip", "Budget Settings")) .ContentPadding(FMargin(0.0f, 1.0f)) .ButtonContent() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .Padding(0.0f, 0.0f, 0.0f, 0.0f) [ SNew(SImage) .Image(FInsightsStyle::GetBrush("Icons.BudgetSettings")) .ColorAndOpacity(FSlateColor::UseForeground()) ] + SHorizontalBox::Slot() .AutoWidth() .Padding(4.0f, 0.0f, 0.0f, 0.0f) [ SNew(STextBlock) .Text(LOCTEXT("BudgetSettingsText", "Budget")) ] ]
```

<a id="sym-975009"></a>

## UE::Insights::MemoryProfiler::SMemTagTreeView::ConstructFooter

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemTagTreeView.cpp, строка 743 · function

```
END_SLATE_FUNCTION_BUILD_OPTIMIZATION BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION TSharedPtr<SWidget> UE::Insights::MemoryProfiler::SMemTagTreeView::ConstructFooter()
```

AST · строки 743–858

```
745 Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .Padding(4.0f, -2.0f, 0.0f, 2.0f) .VAlign(VAlign_Top) [ ConstructShowSelectedButton() ] + SHorizontalBox::Slot() .AutoWidth() .Padding(2.0f, -2.0f, 0.0f, 2.0f) .VAlign(VAlign_Top) [ ConstructHideAllButton() ] + SHorizontalBox::Slot() .AutoWidth() .Padding(4.0f, -3.0f, 0.0f, 3.0f) .VAlign(VAlign_Top) [ ConstructTrackHeightControls() ] + SHorizontalBox::Slot() .FillWidth(1.0f) + SHorizontalBox::Slot() .AutoWidth() .Padding(0.0f, 2.0f, 0.0f, 2.0f) [ SNew(STextBlock) .Text(this, &SMemTagTreeView::GetNumSelectedTagsText) ] + SHorizontalBox::Slot() .AutoWidth() .Padding(4.0f, 2.0f, 0.0f, 2.0f) [ SNew(STextBlock) .Text(this, &SMemTagTreeView::GetSelectedTagsText) .ColorAndOpacity(FSlateColor(EStyleColor::White25)) ] + SHorizontalBox::Slot() .AutoWidth() .Padding(0.0f, 2.0f, 0.0f, 2.0f) [ SNew(STextBlock) .Text(FText::FromString(TEXT(" (A: "))) .ColorAndOpacity(FSlateColor(EStyleColor::White25)) .Visibility_Lambda([this]() { return !NumSelectedTagsText.IsEmpty() ? EVisibility::Visible : EVisibility::Collapsed; }) ] + SHorizontalBox::Slot() .AutoWidth() .Padding(0.0f, 2.0f, 0.0f, 2.0f) [ SNew(STextBlock) .Text(this, &SMemTagTreeView::GetSelectionSizeAText) ] + SHorizontalBox::Slot() .AutoWidth() .Padding(0.0f, 2.0f, 0.0f, 2.0f) [ SNew(STextBlock) .Text(FText::FromString(TEXT(", B: "))) .ColorAndOpacity(FSlateColor(EStyleColor::White25)) .Visibility_Lambda([this]() { return !NumSelectedTagsText.IsEmpty() ? EVisibility::Visible : EVisibility::Collapsed; }) ] + SHorizontalBox::Slot() .AutoWidth() .Padding(0.0f, 2.0f, 0.0f, 2.0f) [ SNew(STextBlock) .Text(this, &SMemTagTreeView::GetSelectionSizeBText) ] + SHorizontalBox::Slot() .AutoWidth() .Padding(0.0f, 2.0f, 0.0f, 2.0f) [ SNew(STextBlock) .Text(FText::FromString(TEXT(", B-A: "))) .ColorAndOpacity(FSlateColor(EStyleColor::White25)) .Visibility_Lambda([this]() { return !NumSelectedTagsText.IsEmpty() ? EVisibility::Visible : EVisibility::Collapsed; }) ] + SHorizontalBox::Slot() .AutoWidth() .Padding(0.0f, 2.0f, 0.0f, 2.0f) [ SNew(STextBlock) .Text(this, &SMemTagTreeView::GetSelectionDiffText) ] + SHorizontalBox::Slot() .AutoWidth() .Padding(0.0f, 2.0f, 0.0f, 2.0f) [ SNew(STextBlock) .Text(FText::FromString(TEXT(")"))) .ColorAndOpacity(FSlateColor(EStyleColor::White25)) .Visibility_Lambda([this]() { return !NumSelectedTagsText.IsEmpty() ? EVisibility::Visible : EVisibility::Collapsed; }) ] + SHorizontalBox::Slot() .FillWidth(1.0f)
```

<a id="sym-975010"></a>

## UE::Insights::MemoryProfiler::SMemTagTreeView::ConstructFooter::__anon66f095de0c02

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemTagTreeView.cpp, строка 799 · function

```
UE::Insights::MemoryProfiler::SMemTagTreeView::ConstructFooter::__anon66f095de0c02()
```

Лямбда AST · строки 799–799

```
799 Захват лямбды — [this]
799 Возвращает !NumSelectedTagsText.IsEmpty() ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-975011"></a>

## UE::Insights::MemoryProfiler::SMemTagTreeView::ConstructFooter::__anon66f095de0d02

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemTagTreeView.cpp, строка 817 · function

```
UE::Insights::MemoryProfiler::SMemTagTreeView::ConstructFooter::__anon66f095de0d02()
```

Лямбда AST · строки 817–817

```
817 Захват лямбды — [this]
817 Возвращает !NumSelectedTagsText.IsEmpty() ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-975012"></a>

## UE::Insights::MemoryProfiler::SMemTagTreeView::ConstructFooter::__anon66f095de0e02

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemTagTreeView.cpp, строка 835 · function

```
UE::Insights::MemoryProfiler::SMemTagTreeView::ConstructFooter::__anon66f095de0e02()
```

Лямбда AST · строки 835–835

```
835 Захват лямбды — [this]
835 Возвращает !NumSelectedTagsText.IsEmpty() ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-975013"></a>

## UE::Insights::MemoryProfiler::SMemTagTreeView::ConstructFooter::__anon66f095de0f02

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemTagTreeView.cpp, строка 853 · function

```
UE::Insights::MemoryProfiler::SMemTagTreeView::ConstructFooter::__anon66f095de0f02()
```

Лямбда AST · строки 853–853

```
853 Захват лямбды — [this]
853 Возвращает !NumSelectedTagsText.IsEmpty() ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-975014"></a>

## UE::Insights::MemoryProfiler::SMemTagTreeView::UpdateSelectionStatsText

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemTagTreeView.cpp, строка 863 · function

```
END_SLATE_FUNCTION_BUILD_OPTIMIZATION void UE::Insights::MemoryProfiler::SMemTagTreeView::UpdateSelectionStatsText()
```

AST · строки 863–901

```
865 Объявляет — TArray<FTableTreeNodePtr> SelectedNodes;
866 Объявляет — const int32 NumSelectedNodes = TreeView->GetSelectedItems(SelectedNodes);
868 Если (NumSelectedNodes > 0)
870   Объявляет — int64 TotalCount = 0;
871   Объявляет — int64 TotalSizeA = 0;
872   Объявляет — int64 TotalSizeB = 0;
873   Перебор — for (const FTableTreeNodePtr& SelectedNode : SelectedNodes)
875     Если (SelectedNode->Is<FMemTagNode>())
877       Объявляет — const FMemTagNode& MemTagNode = SelectedNode->As<FMemTagNode>();
878       Операция — ++TotalCount
879       Обновляет TotalSizeA операцией += с MemTagNode.GetStats().SizeA
880       Обновляет TotalSizeB операцией += с MemTagNode.GetStats().SizeB
884   Объявляет — FNumberFormattingOptions FormattingOptionsMem;
885   Записывает в FormattingOptionsMem.MaximumFractionalDigits значение 2
887   Записывает в NumSelectedTagsText значение FText::AsNumber(TotalCount)
888   Записывает в SelectedTagsText значение FText::Format(LOCTEXT("SelectionStatsFmt", "selected {0}|plural(one=tag,other=tags)"), FText::AsNumber(TotalCount))
889   Записывает в SelectionSizeAText значение TotalSizeA == 0 ? FText::FromString(TEXT("0")) : FText::AsMemory(TotalSizeA, &FormattingOptionsMem)
890   Записывает в SelectionSizeBText значение TotalSizeB == 0 ? FText::FromString(TEXT("0")) : FText::AsMemory(TotalSizeB, &FormattingOptionsMem)
891   Записывает в SelectionDiffText значение TotalSizeA == TotalSizeB ? FText::FromString(TEXT("0")) : FText::AsMemory(TotalSizeB - TotalSizeA, &FormattingOptionsMem)
893 Иначе
895   Записывает в NumSelectedTagsText значение FText::GetEmpty()
896   Записывает в SelectedTagsText значение LOCTEXT("NoSelectionStats", "No memory tag selected")
897   Записывает в SelectionSizeAText значение FText::GetEmpty()
898   Записывает в SelectionSizeBText значение FText::GetEmpty()
899   Записывает в SelectionDiffText значение FText::GetEmpty()
```

<a id="sym-975015"></a>

## UE::Insights::MemoryProfiler::SMemTagTreeView::TreeView_OnSelectionChanged

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemTagTreeView.cpp, строка 905 · function

```
void UE::Insights::MemoryProfiler::SMemTagTreeView::TreeView_OnSelectionChanged(FTableTreeNodePtr SelectedItem,ESelectInfo::Type SelectInfo)
```

Передаёт управление UpdateSelectionStatsText без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 905–908

```
907 Вызывает UpdateSelectionStatsText()
```

<a id="sym-975016"></a>

## UE::Insights::MemoryProfiler::SMemTagTreeView::TreeView_OnMouseButtonDoubleClick

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemTagTreeView.cpp, строка 912 · function

```
void UE::Insights::MemoryProfiler::SMemTagTreeView::TreeView_OnMouseButtonDoubleClick(FTableTreeNodePtr NodePtr)
```

AST · строки 912–946

```
914 Если (NodePtr->IsGroup())
916   Объявляет — const bool bIsGroupExpanded = TreeView->IsItemExpanded(NodePtr);
917   Вызывает TreeView->SetItemExpansion(NodePtr, !bIsGroupExpanded)
919 Иначе
919   Если (NodePtr->Is<FMemTagNode>())
921     Объявляет — FMemTagNode& MemTagNode = NodePtr->As<FMemTagNode>();
922     Если (MemTagNode.IsValidMemTag())
924       Объявляет — TSharedPtr<SMemoryProfilerWindow> ProfilerWindow = GetProfilerWindow();
925       Если (ProfilerWindow.IsValid())
927         Объявляет — FMemorySharedState& SharedState = ProfilerWindow->GetSharedState();
928         Объявляет — const FMemoryTrackerId MemTrackerId = MemTagNode.GetMemTrackerId();
929         Объявляет — const FMemoryTagId MemTagId = MemTagNode.GetMemTagId();
930         Объявляет — TSharedPtr<FMemoryGraphTrack> GraphTrack = SharedState.GetMemTagGraphTrack(MemTrackerId, MemTagId);
931         Если (!GraphTrack.IsValid())
933           Записывает в GraphTrack значение SharedState.CreateMemTagGraphTrack(MemTrackerId, MemTagId)
934           Если (GraphTrack.IsValid())
936             Вызывает UpdateHighThreshold(MemTagNode, *GraphTrack)
939         Иначе
941           Вызывает SharedState.RemoveMemTagGraphTrack(MemTrackerId, MemTagId)
```

<a id="sym-975017"></a>

## UE::Insights::MemoryProfiler::SMemTagTreeView::InternalCreateGroupings

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemTagTreeView.cpp, строка 952 · function

```
void UE::Insights::MemoryProfiler::SMemTagTreeView::InternalCreateGroupings()
```

AST с фрагментами · строки 952–1009

```
954 Вызывает STableTreeView::InternalCreateGroupings()
956 Вызывает AvailableGroupings.RemoveAll( [](TSharedPtr<FTreeNodeGrouping>& Grouping) { if (Grouping->Is<FTreeNodeGroupingByUniqueValue>()) { const FName ColumnId = Grouping->As<FTreeNodeGroupingByUniqueValue>().GetColumnId(); return (ColumnId != FMemTagTableColumns::SampleCountColumnId && ColumnId != FMemTagTableColumns::TrackerColumnId); } else if (Grouping->Is<FTreeNodeGroupingByPathBreakdown>()) { const FName ColumnId = Grouping->As<FTreeNodeGroupingByPathBreakdown>().GetColumnId(); return (ColumnId != FMemTagTableColumns::TagNameColumnId); } return false; })
973 Объявляет — TSharedPtr<FTreeNodeGrouping>* BySampleCountUnique = AvailableGroupings.FindByPredicate([](TSharedPtr<FTreeNodeGrouping>& Grouping) { return Grouping->Is<FTreeNodeGroupingByUniqueValue>() && Grouping->As<FTreeNodeGroupingByUniqueValue>().GetColumnId() == FMemTagTableColumns::SampleCountColumnId; });
978 Если (BySampleCountUnique != nullptr)
980   Вызывает (*BySampleCountUnique)->SetColor(FLinearColor(0.6f, 0.5f, 0.1f, 1.0f))
983 Объявляет — int32 Index = 1;
985 Вызывает AvailableGroupings.Insert(MakeShared<FMemTagBudgetNodeGrouping>(SharedThis(this)), Index++)
987 Ветка препроцессора — #if 0
989   Операция — class FMemTagGroupingByHierarchy : public { { TMap<FName, FMemTagNodePtr> GroupNodeSet; for (const FMemTagNodePtr& NodePtr : MemTagNodes) { const FName GroupName = NodePtr->GetParentTagNode() ? NodePtr->GetParentTagNode()->GetName() : FName(TEXT("<LLM>")); FMemTagNodePtr GroupPtr = GroupNodeSet.FindRef(GroupName); if (!GroupPtr) { GroupPtr = GroupNodeSet.Add(GroupName, MakeShared<FMemTagNode>(GroupName)); } GroupPtr->AddChildAndSetParent(NodePtr); TreeView->SetItemExpansion(GroupPtr, true); } GroupNodeSet.GenerateValueArray(GroupNodes); }
1006   Фрагмент с неоднозначным синтаксисом — }
1007   Вызывает AvailableGroupings.Insert(MakeShared<FMemTagGroupingByHierarchy>(), Index++)
```

<a id="sym-975018"></a>

## UE::Insights::MemoryProfiler::SMemTagTreeView::InternalCreateGroupings::__anon66f095de1002

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemTagTreeView.cpp, строка 958 · function

```
UE::Insights::MemoryProfiler::SMemTagTreeView::InternalCreateGroupings::__anon66f095de1002(TSharedPtr<FTreeNodeGrouping>& Grouping)
```

Лямбда AST · строки 958–971

```
957 Захват лямбды — []
959 Если (Grouping->Is<FTreeNodeGroupingByUniqueValue>())
961   Объявляет — const FName ColumnId = Grouping->As<FTreeNodeGroupingByUniqueValue>().GetColumnId();
962   Возвращает (ColumnId != FMemTagTableColumns::SampleCountColumnId && ColumnId != FMemTagTableColumns::TrackerColumnId)
965 Иначе
965   Если (Grouping->Is<FTreeNodeGroupingByPathBreakdown>())
967     Объявляет — const FName ColumnId = Grouping->As<FTreeNodeGroupingByPathBreakdown>().GetColumnId();
968     Возвращает (ColumnId != FMemTagTableColumns::TagNameColumnId)
970 Возвращает false
```

<a id="sym-975019"></a>

## UE::Insights::MemoryProfiler::SMemTagTreeView::InternalCreateGroupings::__anon66f095de1102

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemTagTreeView.cpp, строка 974 · function

```
UE::Insights::MemoryProfiler::SMemTagTreeView::InternalCreateGroupings::__anon66f095de1102(TSharedPtr<FTreeNodeGrouping>& Grouping)
```

Лямбда AST · строки 974–977

```
973 Захват лямбды — []
975 Возвращает Grouping->Is<FTreeNodeGroupingByUniqueValue>() && Grouping->As<FTreeNodeGroupingByUniqueValue>().GetColumnId() == FMemTagTableColumns::SampleCountColumnId
```

<a id="sym-975020"></a>

## UE::Insights::MemoryProfiler::SMemTagTreeView::InitAvailableViewPresets

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemTagTreeView.cpp, строка 1013 · function

```
void UE::Insights::MemoryProfiler::SMemTagTreeView::InitAvailableViewPresets()
```

AST · строки 1013–1020

```
1015 Вызывает AvailableViewPresets.Add(FMemTagTableViewPresets::CreateDefaultViewPreset(*this))
1016 Вызывает AvailableViewPresets.Add(FMemTagTableViewPresets::CreateDiffViewPreset(*this))
1017 Вызывает AvailableViewPresets.Add(FMemTagTableViewPresets::CreateTimeRangeViewPreset(*this))
1019 Записывает в SelectedViewPreset значение AvailableViewPresets[0]
```

<a id="sym-975021"></a>

## UE::Insights::MemoryProfiler::SMemTagTreeView::Reset

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemTagTreeView.cpp, строка 1024 · function

```
void UE::Insights::MemoryProfiler::SMemTagTreeView::Reset()
```

AST · строки 1024–1030

```
1026 Записывает в StatsStartTime значение 0.0
1027 Записывает в StatsEndTime значение 0.0
1029 Вызывает STableTreeView::Reset()
```

<a id="sym-975022"></a>

## UE::Insights::MemoryProfiler::SMemTagTreeView::Tick

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemTagTreeView.cpp, строка 1034 · function

```
void UE::Insights::MemoryProfiler::SMemTagTreeView::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 1034–1067

```
1036 Вызывает STableTreeView::Tick(AllottedGeometry, InCurrentTime, InDeltaTime)
1040 Объявляет — static uint64 NextTimestamp = 0;
1041 Объявляет — uint64 Time = FPlatformTime::Cycles64();
1042 Если (Time > NextTimestamp && !bIsUpdateRunning)
1044   Вызывает RebuildTree(false)
1046   Объявляет — const int32 NumTags = GetTableRowNodes().Num();
1050   Объявляет — const double WaitTimeSec = 0.1 + (double)NumTags / 10000.0;
1051   Объявляет — const uint64 WaitTime = static_cast<uint64>(WaitTimeSec / FPlatformTime::GetSecondsPerCycle64());
1052   Записывает в NextTimestamp значение Time + WaitTime
1055 Записывает в bShouldUpdateStats значение CheckIfShouldUpdateStats()
1056 Если (bShouldUpdateStats)
1058   Записывает в bShouldUpdateStats значение false
1059   Вызывает UpdateStats()
1062 Если (bShouldUpdateBudgets)
1064   Записывает в bShouldUpdateBudgets значение false
1065   Вызывает ApplyBudgetToNodes()
```

<a id="sym-975023"></a>

## UE::Insights::MemoryProfiler::SMemTagTreeView::RebuildTree

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemTagTreeView.cpp, строка 1071 · function

```
void UE::Insights::MemoryProfiler::SMemTagTreeView::RebuildTree(bool bResync)
```

AST · строки 1071–1211

```
1073 Объявляет — FStopwatch Stopwatch;
1074 Вызывает Stopwatch.Start()
1076 Объявляет — FStopwatch SyncStopwatch;
1077 Вызывает SyncStopwatch.Start()
1079 Объявляет — bool bListHasChanged = false;
1081 Если (bResync)
1083   Вызывает TableRowNodes.Empty()
1084   Записывает в LastMemoryTagListSerialNumber значение 0
1085   Вызывает MemTagNodesIdMap.Empty()
1086   Записывает в bListHasChanged значение true
1089 Объявляет — const int32 PreviousNodeCount = TableRowNodes.Num();
1091 Объявляет — TSharedPtr<SMemoryProfilerWindow> ProfilerWindow = GetProfilerWindow();
1092 Если (ProfilerWindow.IsValid())
1094   Объявляет — FMemorySharedState& SharedState = ProfilerWindow->GetSharedState();
1095   Объявляет — const FMemoryTagList& TagList = SharedState.GetTagList();
1097   Если (LastMemoryTagListSerialNumber != TagList.GetSerialNumber())
1099     Записывает в LastMemoryTagListSerialNumber значение TagList.GetSerialNumber()
1101     Объявляет — const TArray<FMemoryTag*>& MemTags = TagList.GetTags();
1102     Объявляет — const int32 MemTagCount = MemTags.Num();
1106     Вызывает TableRowNodes.Empty(MemTagCount)
1107     Вызывает MemTagNodesIdMap.Empty(MemTagCount)
1108     Записывает в bListHasChanged значение true
1110     Объявляет — TSharedPtr<FMemTagTable> ParentMemTagTable = GetMemTagTable();
1112     Перебор — for (FMemoryTag* MemTagPtr : MemTags)
1114       Вызывает check(MemTagPtr)
1115       Объявляет — TSharedPtr<FMemTagNode> MemTagNodePtr;
1116       Если (MemTagPtr->GetTagSetId() == SystemsTagSet)
1118         Записывает в MemTagNodePtr значение MakeShared<FSystemMemTagNode>(ParentMemTagTable, *MemTagPtr)
1120       Иначе
1120         Если (MemTagPtr->GetTagSetId() == AssetsTagSet)
1122           Записывает в MemTagNodePtr значение MakeShared<FAssetMemTagNode>(ParentMemTagTable, *MemTagPtr)
1124         Иначе
1124           Если (MemTagPtr->GetTagSetId() == AssetClassesTagSet)
1126             Записывает в MemTagNodePtr значение MakeShared<FClassMemTagNode>(ParentMemTagTable, *MemTagPtr)
1128           Иначе
1130             Записывает в MemTagNodePtr значение MakeShared<FMemTagNode>(ParentMemTagTable, *MemTagPtr)
1132       Вызывает TableRowNodes.Add(MemTagNodePtr)
1133       Вызывает MemTagNodesIdMap.Add(MemTagPtr->GetId(), MemTagNodePtr)
1138     Перебор — for (FTableTreeNodePtr& NodePtr : TableRowNodes)
1140       Если (NodePtr->Is<FSystemMemTagNode>())
1142         Объявляет — FSystemMemTagNode& MemTagNode = NodePtr->As<FSystemMemTagNode>();
1143         Вызывает check(MemTagNode.GetMemTag() != nullptr)
1144         Объявляет — FMemoryTag& MemTag = *MemTagNode.GetMemTag();
1145         Объявляет — TSharedPtr<FMemTagNode> ParentNodePtr = MemTagNodesIdMap.FindRef(MemTag.GetParentId());
1146         Если (ParentNodePtr)
1148           Вызывает check(ParentNodePtr != NodePtr)
1149           Вызывает MemTagNode.SetParentTagNode(ParentNodePtr)
1154     Записывает в bShouldUpdateBudgets значение true
1157   Если (AvailableTagSets.Num() != SharedState.GetNumTagSets())
1159     Вызывает AvailableTagSets.Reset()
1160     Вызывает SharedState.EnumerateTagSets([this](const FMemoryTagSet& InTagSet) { AvailableTagSets.Add(MakeShared<FMemoryTagSetId>(InTagSet.GetId())); })
1164     Вызывает UpdateAvailableTagSets()
1168 Вызывает SyncStopwatch.Stop()
1170 Если (bListHasChanged)
1173   Объявляет — TArray<FTableTreeNodePtr> SelectedItems;
1174   Вызывает TreeView->GetSelectedItems(SelectedItems)
1176   Вызывает UpdateTree()
1177   Вызывает UpdateStats()
1179   Вызывает TreeView->RebuildList()
1182   Если (SelectedItems.Num() > 0)
1184     Вызывает TreeView->ClearSelection()
1185     Перебор — for (FTableTreeNodePtr& NodePtr : SelectedItems)
1187       Если (!NodePtr->Is<FMemTagNode>())
1189         Вызывает NodePtr.Reset()
1190         Переходит к следующей итерации — continue;
1192       Записывает в NodePtr значение GetMemTagNode(NodePtr->As<FMemTagNode>().GetMemTagId())
1194     Вызывает SelectedItems.RemoveAll([](const FTableTreeNodePtr& NodePtr) { return !NodePtr.IsValid(); })
1195     Если (SelectedItems.Num() > 0)
1197       Вызывает TreeView->SetItemSelection(SelectedItems, true)
1198       Вызывает TreeView->RequestScrollIntoView(SelectedItems.Last())
1203 Вызывает Stopwatch.Stop()
1204 Объявляет — const double TotalTime = Stopwatch.GetAccumulatedTime();
1205 Если (TotalTime > 0.01)
1207   Объявляет — const double SyncTime = SyncStopwatch.GetAccumulatedTime();
1208   Вызывает UE_LOGF(LogMemoryProfiler, Log, "[MemTags] Tree view rebuilt in %.4fs (sync: %.4fs + update: %.4fs) --> %d tags (%d added)", TotalTime, SyncTime, TotalTime - SyncTime, TableRowNodes.Num(), TableRowNodes.Num() - PreviousNodeCount)
```

<a id="sym-975024"></a>

## UE::Insights::MemoryProfiler::SMemTagTreeView::RebuildTree::__anon66f095de1202

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemTagTreeView.cpp, строка 1161 · function

```
UE::Insights::MemoryProfiler::SMemTagTreeView::RebuildTree::__anon66f095de1202(const FMemoryTagSet& InTagSet)
```

Лямбда AST · строки 1161–1163

```
1160 Захват лямбды — [this]
1162 Вызывает AvailableTagSets.Add(MakeShared<FMemoryTagSetId>(InTagSet.GetId()))
```

<a id="sym-975025"></a>

## UE::Insights::MemoryProfiler::SMemTagTreeView::RebuildTree::__anon66f095de1302

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemTagTreeView.cpp, строка 1194 · function

```
UE::Insights::MemoryProfiler::SMemTagTreeView::RebuildTree::__anon66f095de1302(const FTableTreeNodePtr& NodePtr)
```

Лямбда AST · строки 1194–1194

```
1194 Захват лямбды — []
1194 Возвращает !NodePtr.IsValid()
```

<a id="sym-975026"></a>

## UE::Insights::MemoryProfiler::SMemTagTreeView::CheckIfShouldUpdateStats

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemTagTreeView.cpp, строка 1215 · function

```
bool UE::Insights::MemoryProfiler::SMemTagTreeView::CheckIfShouldUpdateStats() const
```

AST · строки 1215–1277

```
1217 Если (bShouldUpdateStats)
1219   Возвращает true
1222 Объявляет — TSharedPtr<SMemoryProfilerWindow> ProfilerWindow = GetProfilerWindow();
1223 Если (!ProfilerWindow.IsValid())
1225   Возвращает false
1227 Объявляет — FMemorySharedState& SharedState = ProfilerWindow->GetSharedState();
1229 Объявляет — bool bUpdateWhileDragging = true;
1232 Если (Session.IsValid())
1234   Объявляет — const TraceServices::IMemoryProvider* MemoryProvider = TraceServices::ReadMemoryProvider(*Session.Get());
1235   Если (MemoryProvider && !MemoryProvider->IsCompleted())
1237     Записывает в bUpdateWhileDragging значение false
1242 Если (TagSetFilter != FMemoryTagSet::DefaultTagSetId)
1244   Записывает в bUpdateWhileDragging значение false
1247 Объявляет — const TSharedRef<TimingProfiler::FTimeMarker>& MarkerA = ProfilerWindow->GetCustomTimeMarker(0);
1248 Объявляет — const TSharedRef<TimingProfiler::FTimeMarker>& MarkerB = ProfilerWindow->GetCustomTimeMarker(1);
1249 Объявляет — const bool bIsDragging = MarkerA->IsDragging() || MarkerB->IsDragging();
1251 Если (bUpdateWhileDragging || !bIsDragging)
1253   Если (StatsTimeA != MarkerA->GetTime() || StatsTimeB != MarkerB->GetTime())
1256     Возвращает true
1260 Объявляет — TSharedPtr<TimingProfiler::STimingView> TimingView = ProfilerWindow->GetTimingView();
1261 Если (TimingView && (bUpdateWhileDragging || !TimingView->IsSelecting()))
1264   Объявляет — double SelectionStartTime = TimingView->GetSelectionStartTime();
1265   Объявляет — double SelectionEndTime = TimingView->GetSelectionEndTime();
1266   Если (SelectionStartTime < SelectionEndTime)
1268     Если (StatsStartTime != SelectionStartTime || StatsEndTime != SelectionEndTime)
1271       Возвращает true
1276 Возвращает false
```

<a id="sym-975027"></a>

## UE::Insights::MemoryProfiler::SMemTagTreeView::UpdateStats

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemTagTreeView.cpp, строка 1281 · function

```
void UE::Insights::MemoryProfiler::SMemTagTreeView::UpdateStats()
```

AST · строки 1281–1322

```
1283 Объявляет — TSharedPtr<SMemoryProfilerWindow> ProfilerWindow = GetProfilerWindow();
1284 Если (ProfilerWindow.IsValid())
1286   Объявляет — const TSharedRef<TimingProfiler::FTimeMarker>& MarkerA = ProfilerWindow->GetCustomTimeMarker(0);
1287   Записывает в StatsTimeA значение MarkerA->GetTime()
1289   Объявляет — const TSharedRef<TimingProfiler::FTimeMarker>& MarkerB = ProfilerWindow->GetCustomTimeMarker(1);
1290   Записывает в StatsTimeB значение MarkerB->GetTime()
1292   Объявляет — TSharedPtr<TimingProfiler::STimingView> TimingView = ProfilerWindow->GetTimingView();
1293   Если (TimingView)
1295     Объявляет — double SelectionStartTime = TimingView->GetSelectionStartTime();
1296     Объявляет — double SelectionEndTime = TimingView->GetSelectionEndTime();
1297     Если (SelectionStartTime < SelectionEndTime)
1299       Записывает в StatsStartTime значение SelectionStartTime
1300       Записывает в StatsEndTime значение SelectionEndTime
1305 Объявляет — FStopwatch Stopwatch;
1306 Вызывает Stopwatch.Start()
1308 Вызывает UpdateStatsInternal()
1310 Объявляет — bool bShouldUpdateTreeWithStats = false;
1311 Если (bShouldUpdateTreeWithStats)
1313   Вызывает UpdateTree()
1316 Вызывает Stopwatch.Stop()
1317 Объявляет — const double TotalTime = Stopwatch.GetAccumulatedTime();
1318 Если (TotalTime > 0.01)
1320   Вызывает UE_LOGF(LogMemoryProfiler, Log, "[MemTags] Aggregated stats updated in %.4fs", TotalTime)
```

<a id="sym-975028"></a>

## UE::Insights::MemoryProfiler::SMemTagTreeView::UpdateStatsInternal

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemTagTreeView.cpp, строка 1326 · function

```
void UE::Insights::MemoryProfiler::SMemTagTreeView::UpdateStatsInternal()
```

AST · строки 1326–1432

```
1328 Если (!Session)
1330   Завершает вызов без значения
1333 Объявляет — const TraceServices::IMemoryProvider* MemoryProvider = TraceServices::ReadMemoryProvider(*Session.Get());
1334 Если (MemoryProvider)
1336   Объявляет — TraceServices::FProviderReadScopeLock _(*MemoryProvider);
1338   Перебор — for (const FTableTreeNodePtr& NodePtr : TableRowNodes)
1340     Если (!NodePtr->Is<FMemTagNode>())
1342       Переходит к следующей итерации — continue;
1344     Объявляет — FMemTagNode& MemTagNode = NodePtr->As<FMemTagNode>();
1346     Объявляет — FMemoryTag* MemTag = MemTagNode.GetMemTag();
1347     Если (!MemTag)
1349       Вызывает MemTagNode.ResetAggregatedStats()
1350       Переходит к следующей итерации — continue;
1353     Если (MemTagNode.GetMemTagSetId() != TagSetFilter)
1355       Переходит к следующей итерации — continue;
1358     Объявляет — FMemTagStats CurrentStats;
1360     Записывает в CurrentStats.SizeA значение std::numeric_limits<int64>::max()
1361     Вызывает MemoryProvider->EnumerateTagSamples(MemTag->GetTrackerId(), MemTag->GetId(), StatsTimeA, StatsTimeA, true, [&CurrentStats](double Time, double Duration, const TraceServices::FMemoryTagSample& Sample) { if (CurrentStats.SizeA == std::numeric_limits<int64>::max()) { CurrentStats.SizeA = Sample.Value; } })
1369     Если (CurrentStats.SizeA != std::numeric_limits<int64>::max())
1371       Записывает в MemTagNode.GetStats().SizeA значение CurrentStats.SizeA
1373     Иначе
1375       Записывает в MemTagNode.GetStats().SizeA значение 0
1378     Записывает в CurrentStats.SizeB значение std::numeric_limits<int64>::max()
1379     Вызывает MemoryProvider->EnumerateTagSamples(MemTag->GetTrackerId(), MemTag->GetId(), StatsTimeB, StatsTimeB, true, [&CurrentStats](double Time, double Duration, const TraceServices::FMemoryTagSample& Sample) { if (CurrentStats.SizeB == std::numeric_limits<int64>::max()) { CurrentStats.SizeB = Sample.Value; } })
1387     Если (CurrentStats.SizeB != std::numeric_limits<int64>::max())
1389       Записывает в MemTagNode.GetStats().SizeB значение CurrentStats.SizeB
1391     Иначе
1393       Записывает в MemTagNode.GetStats().SizeB значение 0
1396     Записывает в CurrentStats.SampleCount значение 0
1397     Записывает в CurrentStats.SizeMin значение std::numeric_limits<int64>::max()
1398     Записывает в CurrentStats.SizeMax значение std::numeric_limits<int64>::min()
1399     Вызывает MemoryProvider->EnumerateTagSamples(MemTag->GetTrackerId(), MemTag->GetId(), StatsStartTime, StatsEndTime, false, [&CurrentStats](double Time, double Duration, const TraceServices::FMemoryTagSample& Sample) { CurrentStats.SampleCount++; if (Sample.Value < CurrentStats.SizeMin) { CurrentStats.SizeMin = Sample.Value; } if (Sample.Value > CurrentStats.SizeMax) { CurrentStats.SizeMax = Sample.Value; } CurrentStats.SizeAverage += Sample.Value; })
1413     Если (CurrentStats.SampleCount != 0)
1415       Записывает в MemTagNode.GetStats().SampleCount значение CurrentStats.SampleCount
1416       Записывает в MemTagNode.GetStats().SizeMin значение CurrentStats.SizeMin
1417       Записывает в MemTagNode.GetStats().SizeMax значение CurrentStats.SizeMax
1418       Записывает в MemTagNode.GetStats().SizeAverage значение CurrentStats.SizeAverage / CurrentStats.SampleCount
1420     Иначе
1422       Записывает в MemTagNode.GetStats().SampleCount значение 0
1423       Записывает в MemTagNode.GetStats().SizeMin значение 0
1424       Записывает в MemTagNode.GetStats().SizeMax значение 0
1425       Записывает в MemTagNode.GetStats().SizeAverage значение 0
1430 Вызывает UpdateSelectionStatsText()
1431 Вызывает UpdateAggregatedValuesRec(*Root)
```

<a id="sym-975029"></a>

## UE::Insights::MemoryProfiler::SMemTagTreeView::UpdateStatsInternal::__anon66f095de1402

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemTagTreeView.cpp, строка 1363 · function

```
UE::Insights::MemoryProfiler::SMemTagTreeView::UpdateStatsInternal::__anon66f095de1402(double Time, double Duration, const TraceServices::FMemoryTagSample& Sample)
```

Лямбда AST · строки 1363–1368

```
1362 Захват лямбды — [&CurrentStats]
1364 Если (CurrentStats.SizeA == std::numeric_limits<int64>::max())
1366   Записывает в CurrentStats.SizeA значение Sample.Value
```

<a id="sym-975030"></a>

## UE::Insights::MemoryProfiler::SMemTagTreeView::UpdateStatsInternal::__anon66f095de1502

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemTagTreeView.cpp, строка 1381 · function

```
UE::Insights::MemoryProfiler::SMemTagTreeView::UpdateStatsInternal::__anon66f095de1502(double Time, double Duration, const TraceServices::FMemoryTagSample& Sample)
```

Лямбда AST · строки 1381–1386

```
1380 Захват лямбды — [&CurrentStats]
1382 Если (CurrentStats.SizeB == std::numeric_limits<int64>::max())
1384   Записывает в CurrentStats.SizeB значение Sample.Value
```

<a id="sym-975031"></a>

## UE::Insights::MemoryProfiler::SMemTagTreeView::UpdateStatsInternal::__anon66f095de1602

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemTagTreeView.cpp, строка 1401 · function

```
UE::Insights::MemoryProfiler::SMemTagTreeView::UpdateStatsInternal::__anon66f095de1602(double Time, double Duration, const TraceServices::FMemoryTagSample& Sample)
```

Лямбда AST · строки 1401–1412

```
1400 Захват лямбды — [&CurrentStats]
1402 Операция — CurrentStats.SampleCount++
1403 Если (Sample.Value < CurrentStats.SizeMin)
1405   Записывает в CurrentStats.SizeMin значение Sample.Value
1407 Если (Sample.Value > CurrentStats.SizeMax)
1409   Записывает в CurrentStats.SizeMax значение Sample.Value
1411 Обновляет CurrentStats.SizeAverage операцией += с Sample.Value
```

<a id="sym-975032"></a>

## UE::Insights::MemoryProfiler::SMemTagTreeView::ExtendMenu

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemTagTreeView.cpp, строка 1436 · function

```
void UE::Insights::MemoryProfiler::SMemTagTreeView::ExtendMenu(TSharedRef<FExtender> Extender)
```

AST · строки 1436–1440

```
1438 Вызывает Extender->AddMenuExtension("Misc", EExtensionHook::Before, nullptr, FMenuExtensionDelegate::CreateSP(this, &SMemTagTreeView::ExtendMenuBeforeMisc))
1439 Вызывает Extender->AddMenuExtension("Misc", EExtensionHook::After, nullptr, FMenuExtensionDelegate::CreateSP(this, &SMemTagTreeView::ExtendMenuAfterMisc))
```

<a id="sym-975033"></a>

## UE::Insights::MemoryProfiler::SMemTagTreeView::ExtendMenuBeforeMisc

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemTagTreeView.cpp, строка 1444 · function

```
void UE::Insights::MemoryProfiler::SMemTagTreeView::ExtendMenuBeforeMisc(FMenuBuilder & MenuBuilder)
```

AST · строки 1444–1497

```
1446 Вызывает MenuBuilder.BeginSection("Memory Tag", LOCTEXT("ContextMenu_Section_MemoryTag", "Memory Tag"))
1448 Вызывает MenuBuilder.AddSubMenu ( LOCTEXT("ContextMenu_CreateGraphTracks_SubMenu", "Create Graph Tracks"), LOCTEXT("ContextMenu_CreateGraphTracks_SubMenu_Desc", "Creates memory graph tracks (LLM graph series)."), FNewMenuDelegate::CreateSP(this, &SMemTagTreeView::ExtendMenuCreateGraphTracks), false, FSlateIcon(FInsightsStyle::GetStyleSetName(), "Icons.AddMemTagGraphs") )
1457 Вызывает MenuBuilder.AddSubMenu ( LOCTEXT("ContextMenu_RemoveGraphTracks_SubMenu", "Remove Graph Tracks"), LOCTEXT("ContextMenu_RemoveGraphTracks_SubMenu_Desc", "Removes memory graph tracks (LLM graph series)."), FNewMenuDelegate::CreateSP(this, &SMemTagTreeView::ExtendMenuRemoveGraphTracks), false, FSlateIcon(FInsightsStyle::GetStyleSetName(), "Icons.RemoveMemTagGraphs") )
1466 Объявляет — FUIAction Action_GenerateColorForSelectedMemTags ( FExecuteAction::CreateSP(this, &SMemTagTreeView::GenerateColorForSelectedMemTags), FCanExecuteAction::CreateSP(this, &SMemTagTreeView::CanGenerateColorForSelectedMemTags) );
1471 Вызывает MenuBuilder.AddMenuEntry ( LOCTEXT("ContextMenu_GenerateColorForSelectedMemTags", "Generate New Color"), LOCTEXT("ContextMenu_GenerateColorForSelectedMemTags_Desc", "Generates a new random color for the selected memory tags."), FSlateIcon(FAppStyle::Get().GetStyleSetName(), "Icons.Refresh"), Action_GenerateColorForSelectedMemTags, NAME_None, EUserInterfaceActionType::Button )
1481 Объявляет — FUIAction Action_EditColorForSelectedMemTags ( FExecuteAction::CreateSP(this, &SMemTagTreeView::EditColorForSelectedMemTags), FCanExecuteAction::CreateSP(this, &SMemTagTreeView::CanEditColorForSelectedMemTags) );
1486 Вызывает MenuBuilder.AddMenuEntry ( LOCTEXT("ContextMenu_EditColorForSelectedMemTags", "Edit Color..."), LOCTEXT("ContextMenu_EditColorForSelectedMemTags_Desc", "Changes color for the selected memory tags."), FSlateIcon(FAppStyle::Get().GetStyleSetName(), "Icons.EyeDropper"), Action_EditColorForSelectedMemTags, NAME_None, EUserInterfaceActionType::Button )
1496 Вызывает MenuBuilder.EndSection()
```

<a id="sym-975034"></a>

## UE::Insights::MemoryProfiler::SMemTagTreeView::ExtendMenuCreateGraphTracks

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemTagTreeView.cpp, строка 1501 · function

```
void UE::Insights::MemoryProfiler::SMemTagTreeView::ExtendMenuCreateGraphTracks(FMenuBuilder & MenuBuilder)
```

AST · строки 1501–1556

```
1503 Вызывает MenuBuilder.SetSearchable(false)
1505 Вызывает MenuBuilder.BeginSection("CreateGraphTracks")
1508 Объявляет — FUIAction Action_CreateGraphTracksForSelectedMemTags ( FExecuteAction::CreateSP(this, &SMemTagTreeView::CreateGraphTracksForSelectedMemTags), FCanExecuteAction::CreateSP(this, &SMemTagTreeView::CanCreateGraphTracksForSelectedMemTags) );
1513 Вызывает MenuBuilder.AddMenuEntry ( LOCTEXT("ContextMenu_CreateGraphTracksForSelectedMemTags", "Selected"), LOCTEXT("ContextMenu_CreateGraphTracksForSelectedMemTags_Desc", "Creates memory graph tracks (LLM graph series) for the selected memory tags."), FSlateIcon(), Action_CreateGraphTracksForSelectedMemTags, NAME_None, EUserInterfaceActionType::Button )
1524 Объявляет — FUIAction Action_CreateGraphTracksForVisibleMemTags ( FExecuteAction::CreateSP(this, &SMemTagTreeView::CreateGraphTracksForVisibleMemTags), FCanExecuteAction::CreateSP(this, &SMemTagTreeView::CanCreateGraphTracksForVisibleMemTags) );
1529 Вызывает MenuBuilder.AddMenuEntry ( LOCTEXT("ContextMenu_CreateGraphTracksForVisibleMemTags", "Visible"), LOCTEXT("ContextMenu_CreateGraphTracksForVisibleMemTags_Desc", "Creates memory graph tracks (LLM graph series) for the visible memory tags."), FSlateIcon(), Action_CreateGraphTracksForVisibleMemTags, NAME_None, EUserInterfaceActionType::Button )
1540 Объявляет — FUIAction Action_CreateAllGraphTracks ( FExecuteAction::CreateSP(this, &SMemTagTreeView::CreateAllGraphTracks), FCanExecuteAction::CreateSP(this, &SMemTagTreeView::CanCreateAllGraphTracks) );
1545 Вызывает MenuBuilder.AddMenuEntry ( LOCTEXT("ContextMenu_CreateAllGraphTracks", "All"), LOCTEXT("ContextMenu_CreateAllGraphTracks_Desc", "Creates memory graph tracks (LLM graph series) for all memory tags."), FSlateIcon(), Action_CreateAllGraphTracks, NAME_None, EUserInterfaceActionType::Button )
1555 Вызывает MenuBuilder.EndSection()
```

<a id="sym-975035"></a>

## UE::Insights::MemoryProfiler::SMemTagTreeView::ExtendMenuRemoveGraphTracks

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemTagTreeView.cpp, строка 1560 · function

```
void UE::Insights::MemoryProfiler::SMemTagTreeView::ExtendMenuRemoveGraphTracks(FMenuBuilder & MenuBuilder)
```

AST · строки 1560–1599

```
1562 Вызывает MenuBuilder.SetSearchable(false)
1564 Вызывает MenuBuilder.BeginSection("RemoveGraphTracks")
1567 Объявляет — FUIAction Action_RemoveGraphTracksForSelectedMemTags ( FExecuteAction::CreateSP(this, &SMemTagTreeView::RemoveGraphTracksForSelectedMemTags), FCanExecuteAction::CreateSP(this, &SMemTagTreeView::CanRemoveGraphTracksForSelectedMemTags) );
1572 Вызывает MenuBuilder.AddMenuEntry ( LOCTEXT("ContextMenu_RemoveGraphTracksForSelectedMemTags", "Selected"), LOCTEXT("ContextMenu_RemoveGraphTracksForSelectedMemTags_Desc", "Removes memory graph tracks (LLM graph series) for the selected memory tags."), FSlateIcon(), Action_RemoveGraphTracksForSelectedMemTags, NAME_None, EUserInterfaceActionType::Button )
1583 Объявляет — FUIAction Action_RemoveAllGraphTracks ( FExecuteAction::CreateSP(this, &SMemTagTreeView::RemoveAllGraphTracks), FCanExecuteAction::CreateSP(this, &SMemTagTreeView::CanRemoveAllGraphTracks) );
1588 Вызывает MenuBuilder.AddMenuEntry ( LOCTEXT("ContextMenu_RemoveAllGraphTracks", "All"), LOCTEXT("ContextMenu_RemoveAllGraphTracks_Desc", "Removes memory graph tracks (LLM graph series) for all memory tags."), FSlateIcon(), Action_RemoveAllGraphTracks, NAME_None, EUserInterfaceActionType::Button )
1598 Вызывает MenuBuilder.EndSection()
```

<a id="sym-975036"></a>

## UE::Insights::MemoryProfiler::SMemTagTreeView::ExtendMenuAfterMisc

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemTagTreeView.cpp, строка 1603 · function

```
void UE::Insights::MemoryProfiler::SMemTagTreeView::ExtendMenuAfterMisc(FMenuBuilder & MenuBuilder)
```

AST · строки 1603–1619

```
1605 Объявляет — FUIAction Action_LoadReportXML ( FExecuteAction::CreateSP(this, &SMemTagTreeView::LoadReportXML), FCanExecuteAction::CreateSP(this, &SMemTagTreeView::CanLoadReportXML) );
1610 Вызывает MenuBuilder.AddMenuEntry ( LOCTEXT("ContextMenu_LoadReportXML", "Load Report XML..."), LOCTEXT("ContextMenu_LoadReportXML_Desc", "Loads a report specification file (LLMReportTypes.xml)"), FSlateIcon(FAppStyle::Get().GetStyleSetName(), "Icons.FolderOpen"), Action_LoadReportXML, NAME_None, EUserInterfaceActionType::Button )
```

<a id="sym-975037"></a>

## UE::Insights::MemoryProfiler::SMemTagTreeView::HasCustomNodeFilter

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemTagTreeView.cpp, строка 1623 · function

```
bool UE::Insights::MemoryProfiler::SMemTagTreeView::HasCustomNodeFilter() const
```

AST · строки 1623–1627

```
1625 Возвращает TrackersFilter != uint64(-1) || TagSetFilter != FMemoryTagSet::InvalidTagSetId
```

<a id="sym-975038"></a>

## UE::Insights::MemoryProfiler::SMemTagTreeView::FilterNodeCustom

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemTagTreeView.cpp, строка 1631 · function

```
bool UE::Insights::MemoryProfiler::SMemTagTreeView::FilterNodeCustom(const FTableTreeNode & InNode) const
```

AST · строки 1631–1647

```
1633 Если (InNode.Is<FMemTagNode>())
1635   Объявляет — const FMemTagNode& MemTagNode = InNode.As<FMemTagNode>();
1636   Если (FMemoryTracker::IsValidTrackerId(MemTagNode.GetMemTrackerId()) && ((FMemoryTracker::AsFlag(MemTagNode.GetMemTrackerId()) & TrackersFilter) == 0))
1639     Возвращает false
1641   Если (MemTagNode.GetMemTagSetId() != TagSetFilter)
1643     Возвращает false
1646 Возвращает true
```

<a id="sym-975039"></a>

## UE::Insights::MemoryProfiler::SMemTagTreeView::SelectMemTagNode

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemTagTreeView.cpp, строка 1651 · function

```
void UE::Insights::MemoryProfiler::SMemTagTreeView::SelectMemTagNode(FMemoryTagId MemTagId)
```

AST · строки 1651–1659

```
1653 Объявляет — TSharedPtr<FMemTagNode> NodePtr = GetMemTagNode(MemTagId);
1654 Если (NodePtr)
1656   Вызывает TreeView->SetSelection(NodePtr)
1657   Вызывает TreeView->RequestScrollIntoView(NodePtr)
```

<a id="sym-975040"></a>

## UE::Insights::MemoryProfiler::SMemTagTreeView::CanLoadReportXML

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemTagTreeView.cpp, строка 1665 · function

```
bool UE::Insights::MemoryProfiler::SMemTagTreeView::CanLoadReportXML() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 1665–1668

```
1667 Возвращает true
```

<a id="sym-975041"></a>

## UE::Insights::MemoryProfiler::SMemTagTreeView::LoadReportXML

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemTagTreeView.cpp, строка 1672 · function

```
void UE::Insights::MemoryProfiler::SMemTagTreeView::LoadReportXML()
```

AST · строки 1672–1712

```
1674 Объявляет — TSharedPtr<SMemoryProfilerWindow> ProfilerWindow = GetProfilerWindow();
1675 Если (!ProfilerWindow.IsValid())
1677   Завершает вызов без значения
1680 Объявляет — IDesktopPlatform* DesktopPlatform = FDesktopPlatformModule::Get();
1681 Если (!DesktopPlatform)
1683   Завершает вызов без значения
1686 Вызывает FSlateApplication::Get().CloseToolTip()
1688 Объявляет — const FString DefaultPath(FPaths::RootDir() / TEXT("Engine/Binaries/DotNET/CsvTools"));
1689 Объявляет — const FString DefaultFile(TEXT("LLMReportTypes.xml"));
1691 Объявляет — TArray<FString> Files;
1692 Если (!DesktopPlatform->OpenFileDialog( FSlateApplication::Get().FindBestParentWindowHandleForDialogs(nullptr), LOCTEXT("LoadReportXML_FileDesc", "Open the LLMReportTypes.xml file...").ToString(), DefaultPath, DefaultFile, // Not actually used. See FDesktopPlatformWindows::FileDialogShared implementation. :( LOCTEXT("LoadReportXML_FileFilter", "XML files (*.xml)|*.xml|All files (*.*)|*.*").ToString(), EFileDialogFlags::None, Files))
1701   Завершает вызов без значения
1704 Если (Files.Num() != 1)
1706   Завершает вызов без значения
1709 Объявляет — FMemorySharedState& SharedState = ProfilerWindow->GetSharedState();
1710 Вызывает SharedState.RemoveAllMemTagGraphTracks()
1711 Вызывает SharedState.CreateTracksFromReport(Files[0])
```

<a id="sym-975042"></a>

## UE::Insights::MemoryProfiler::SMemTagTreeView::ShowSelectedTracks_OnClicked

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemTagTreeView.cpp, строка 1718 · function

```
FReply UE::Insights::MemoryProfiler::SMemTagTreeView::ShowSelectedTracks_OnClicked()
```

AST · строки 1718–1722

```
1720 Вызывает CreateGraphTracksForSelectedMemTags()
1721 Возвращает FReply::Handled()
```

<a id="sym-975043"></a>

## UE::Insights::MemoryProfiler::SMemTagTreeView::HideAllTracks_OnClicked

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemTagTreeView.cpp, строка 1726 · function

```
FReply UE::Insights::MemoryProfiler::SMemTagTreeView::HideAllTracks_OnClicked()
```

AST · строки 1726–1730

```
1728 Вызывает RemoveAllGraphTracks()
1729 Возвращает FReply::Handled()
```

<a id="sym-975044"></a>

## UE::Insights::MemoryProfiler::SMemTagTreeView::TryCreateGraphTrackForNode

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemTagTreeView.cpp, строка 1734 · function

```
void UE::Insights::MemoryProfiler::SMemTagTreeView::TryCreateGraphTrackForNode(FMemorySharedState & SharedState,const FBaseTreeNode & Node) const
```

AST · строки 1734–1746

```
1736 Если (Node.Is<FMemTagNode>())
1738   Объявляет — const FMemTagNode& MemTagNode = Node.As<FMemTagNode>();
1739   Если (MemTagNode.IsValidMemTag())
1741     Объявляет — const FMemoryTrackerId MemTrackerId = MemTagNode.GetMemTrackerId();
1742     Объявляет — const FMemoryTagId MemTagId = MemTagNode.GetMemTagId();
1743     Вызывает SharedState.CreateMemTagGraphTrack(MemTrackerId, MemTagId)
```

<a id="sym-975045"></a>

## UE::Insights::MemoryProfiler::SMemTagTreeView::TryRemoveGraphTrackForNode

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemTagTreeView.cpp, строка 1750 · function

```
void UE::Insights::MemoryProfiler::SMemTagTreeView::TryRemoveGraphTrackForNode(FMemorySharedState & SharedState,const FBaseTreeNode & Node) const
```

AST · строки 1750–1762

```
1752 Если (Node.Is<FMemTagNode>())
1754   Объявляет — const FMemTagNode& MemTagNode = Node.As<FMemTagNode>();
1755   Если (MemTagNode.IsValidMemTag())
1757     Объявляет — const FMemoryTrackerId MemTrackerId = MemTagNode.GetMemTrackerId();
1758     Объявляет — const FMemoryTagId MemTagId = MemTagNode.GetMemTagId();
1759     Вызывает SharedState.RemoveMemTagGraphTrack(MemTrackerId, MemTagId)
```

<a id="sym-975046"></a>

## UE::Insights::MemoryProfiler::SMemTagTreeView::CanCreateGraphTracksForSelectedMemTags

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemTagTreeView.cpp, строка 1768 · function

```
bool UE::Insights::MemoryProfiler::SMemTagTreeView::CanCreateGraphTracksForSelectedMemTags() const
```

AST · строки 1768–1772

```
1770 Объявляет — TSharedPtr<SMemoryProfilerWindow> ProfilerWindow = GetProfilerWindow();
1771 Возвращает ProfilerWindow.IsValid() && TreeView->GetNumItemsSelected() > 0
```

<a id="sym-975047"></a>

## UE::Insights::MemoryProfiler::SMemTagTreeView::CreateGraphTracksForSelectedMemTags

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemTagTreeView.cpp, строка 1776 · function

```
void UE::Insights::MemoryProfiler::SMemTagTreeView::CreateGraphTracksForSelectedMemTags()
```

AST · строки 1776–1798

```
1778 Объявляет — TSharedPtr<SMemoryProfilerWindow> ProfilerWindow = GetProfilerWindow();
1779 Если (ProfilerWindow.IsValid())
1781   Объявляет — FMemorySharedState& SharedState = ProfilerWindow->GetSharedState();
1783   Объявляет — const TArray<FTableTreeNodePtr> SelectedNodes = TreeView->GetSelectedItems();
1784   Перебор — for (const FTableTreeNodePtr& SelectedNode : SelectedNodes)
1786     Вызывает TryCreateGraphTrackForNode(SharedState, *SelectedNode)
1788     Если (SelectedNode->IsGroup())
1790       Объявляет — const TArray<FBaseTreeNodePtr>& Children = SelectedNode->GetFilteredChildren();
1791       Перебор — for (const FBaseTreeNodePtr& Child : Children)
1793         Вызывает TryCreateGraphTrackForNode(SharedState, *Child)
```

<a id="sym-975048"></a>

## UE::Insights::MemoryProfiler::SMemTagTreeView::CanCreateGraphTracksForVisibleMemTags

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemTagTreeView.cpp, строка 1804 · function

```
bool UE::Insights::MemoryProfiler::SMemTagTreeView::CanCreateGraphTracksForVisibleMemTags() const
```

AST · строки 1804–1807

```
1806 Возвращает FilteredNodesPtr->Num() > 0 && FilteredGroupNodes.Num() > 0
```

<a id="sym-975049"></a>

## UE::Insights::MemoryProfiler::SMemTagTreeView::CreateGraphTracksForVisibleMemTags

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemTagTreeView.cpp, строка 1811 · function

```
void UE::Insights::MemoryProfiler::SMemTagTreeView::CreateGraphTracksForVisibleMemTags()
```

AST · строки 1811–1823

```
1813 Объявляет — TSharedPtr<SMemoryProfilerWindow> ProfilerWindow = GetProfilerWindow();
1814 Если (ProfilerWindow.IsValid())
1816   Объявляет — FMemorySharedState& SharedState = ProfilerWindow->GetSharedState();
1818   Перебор — for (const FTableTreeNodePtr& GroupNode : FilteredGroupNodes)
1820     Вызывает CreateGraphTracksRec(SharedState, *GroupNode)
```

<a id="sym-975050"></a>

## UE::Insights::MemoryProfiler::SMemTagTreeView::CreateGraphTracksRec

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemTagTreeView.cpp, строка 1827 · function

```
void UE::Insights::MemoryProfiler::SMemTagTreeView::CreateGraphTracksRec(FMemorySharedState & SharedState,const FBaseTreeNode & Node)
```

AST · строки 1827–1843

```
1829 Если (Node.Is<FMemTagNode>())
1831   Объявляет — const FMemTagNode& MemTagNode = Node.As<FMemTagNode>();
1832   Вызывает TryCreateGraphTrackForNode(SharedState, MemTagNode)
1835 Если (Node.IsGroup())
1837   Объявляет — const TArray<FBaseTreeNodePtr>& Children = Node.GetFilteredChildren();
1838   Перебор — for (const FBaseTreeNodePtr& Child : Children)
1840     Вызывает CreateGraphTracksRec(SharedState, *Child)
```

<a id="sym-975051"></a>

## UE::Insights::MemoryProfiler::SMemTagTreeView::CanCreateAllGraphTracks

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemTagTreeView.cpp, строка 1849 · function

```
bool UE::Insights::MemoryProfiler::SMemTagTreeView::CanCreateAllGraphTracks() const
```

AST · строки 1849–1853

```
1851 Объявляет — TSharedPtr<SMemoryProfilerWindow> ProfilerWindow = GetProfilerWindow();
1852 Возвращает ProfilerWindow.IsValid() && TagSetFilter == SystemsTagSet
```

<a id="sym-975052"></a>

## UE::Insights::MemoryProfiler::SMemTagTreeView::CreateAllGraphTracks

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemTagTreeView.cpp, строка 1857 · function

```
void UE::Insights::MemoryProfiler::SMemTagTreeView::CreateAllGraphTracks()
```

AST · строки 1857–1879

```
1859 Объявляет — TSharedPtr<SMemoryProfilerWindow> ProfilerWindow = GetProfilerWindow();
1860 Если (ProfilerWindow.IsValid())
1862   Объявляет — FMemorySharedState& SharedState = ProfilerWindow->GetSharedState();
1864   Перебор — for (const FTableTreeNodePtr& NodePtr : TableRowNodes)
1867     Если (NodePtr->Is<FMemTagNode>())
1869       Объявляет — const FMemTagNode& MemTagNode = NodePtr->As<FMemTagNode>();
1870       Если (MemTagNode.GetMemTagSetId() != TagSetFilter)
1872         Переходит к следующей итерации — continue;
1876     Вызывает TryCreateGraphTrackForNode(SharedState, *NodePtr)
```

<a id="sym-975053"></a>

## UE::Insights::MemoryProfiler::SMemTagTreeView::CanRemoveGraphTracksForSelectedMemTags

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemTagTreeView.cpp, строка 1885 · function

```
bool UE::Insights::MemoryProfiler::SMemTagTreeView::CanRemoveGraphTracksForSelectedMemTags() const
```

AST · строки 1885–1889

```
1887 Объявляет — TSharedPtr<SMemoryProfilerWindow> ProfilerWindow = GetProfilerWindow();
1888 Возвращает ProfilerWindow.IsValid() && TreeView->GetNumItemsSelected() > 0
```

<a id="sym-975054"></a>

## UE::Insights::MemoryProfiler::SMemTagTreeView::RemoveGraphTracksForSelectedMemTags

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemTagTreeView.cpp, строка 1893 · function

```
void UE::Insights::MemoryProfiler::SMemTagTreeView::RemoveGraphTracksForSelectedMemTags()
```

AST · строки 1893–1915

```
1895 Объявляет — TSharedPtr<SMemoryProfilerWindow> ProfilerWindow = GetProfilerWindow();
1896 Если (ProfilerWindow.IsValid())
1898   Объявляет — FMemorySharedState& SharedState = ProfilerWindow->GetSharedState();
1900   Объявляет — const TArray<FTableTreeNodePtr> SelectedNodes = TreeView->GetSelectedItems();
1901   Перебор — for (const FTableTreeNodePtr& SelectedNode : SelectedNodes)
1903     Вызывает TryRemoveGraphTrackForNode(SharedState, *SelectedNode)
1905     Если (SelectedNode->IsGroup())
1907       Объявляет — const TArray<FBaseTreeNodePtr>& Children = SelectedNode->GetFilteredChildren();
1908       Перебор — for (const FBaseTreeNodePtr& Child : Children)
1910         Вызывает TryRemoveGraphTrackForNode(SharedState, *Child)
```

<a id="sym-975055"></a>

## UE::Insights::MemoryProfiler::SMemTagTreeView::CanRemoveAllGraphTracks

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemTagTreeView.cpp, строка 1921 · function

```
bool UE::Insights::MemoryProfiler::SMemTagTreeView::CanRemoveAllGraphTracks() const
```

AST · строки 1921–1925

```
1923 Объявляет — TSharedPtr<SMemoryProfilerWindow> ProfilerWindow = GetProfilerWindow();
1924 Возвращает ProfilerWindow.IsValid()
```

<a id="sym-975056"></a>

## UE::Insights::MemoryProfiler::SMemTagTreeView::RemoveAllGraphTracks

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemTagTreeView.cpp, строка 1929 · function

```
void UE::Insights::MemoryProfiler::SMemTagTreeView::RemoveAllGraphTracks()
```

AST · строки 1929–1937

```
1931 Объявляет — TSharedPtr<SMemoryProfilerWindow> ProfilerWindow = GetProfilerWindow();
1932 Если (ProfilerWindow.IsValid())
1934   Объявляет — FMemorySharedState& SharedState = ProfilerWindow->GetSharedState();
1935   Вызывает SharedState.RemoveAllMemTagGraphTracks()
```

<a id="sym-975057"></a>

## UE::Insights::MemoryProfiler::SMemTagTreeView::CanGenerateColorForSelectedMemTags

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemTagTreeView.cpp, строка 1943 · function

```
bool UE::Insights::MemoryProfiler::SMemTagTreeView::CanGenerateColorForSelectedMemTags() const
```

AST · строки 1943–1947

```
1945 Объявляет — TSharedPtr<SMemoryProfilerWindow> ProfilerWindow = GetProfilerWindow();
1946 Возвращает ProfilerWindow.IsValid() && TreeView->GetNumItemsSelected() > 0
```

<a id="sym-975058"></a>

## UE::Insights::MemoryProfiler::SMemTagTreeView::GenerateColorForSelectedMemTags

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemTagTreeView.cpp, строка 1951 · function

```
void UE::Insights::MemoryProfiler::SMemTagTreeView::GenerateColorForSelectedMemTags() const
```

AST · строки 1951–1966

```
1953 Объявляет — TSharedPtr<SMemoryProfilerWindow> ProfilerWindow = GetProfilerWindow();
1954 Если (ProfilerWindow.IsValid())
1956   Объявляет — const TArray<FTableTreeNodePtr> SelectedNodes = TreeView->GetSelectedItems();
1957   Перебор — for (const FTableTreeNodePtr& SelectedNode : SelectedNodes)
1959     Если (SelectedNode->Is<FMemTagNode>())
1961       Объявляет — FMemTagNode& MemTagNode = SelectedNode->As<FMemTagNode>();
1962       Вызывает SetRandomColorToNode(MemTagNode)
```

<a id="sym-975059"></a>

## UE::Insights::MemoryProfiler::SMemTagTreeView::SetColorToNode

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemTagTreeView.cpp, строка 1970 · function

```
void UE::Insights::MemoryProfiler::SMemTagTreeView::SetColorToNode(FMemTagNode & MemTagNode,FLinearColor Color) const
```

AST · строки 1970–2022

```
1972 Если (MemTagNode.IsGroup())
1974   Объявляет — const TArray<FBaseTreeNodePtr>& Children = MemTagNode.GetFilteredChildren();
1975   Перебор — for (const FBaseTreeNodePtr& Child : Children)
1977     Если (Child->Is<FMemTagNode>())
1979       Объявляет — FMemTagNode& ChildMemTagNode = Child->As<FMemTagNode>();
1980       Вызывает SetColorToNode(ChildMemTagNode, Color)
1983   Завершает вызов без значения
1986 Объявляет — FMemoryTag* MemTag = MemTagNode.GetMemTag();
1987 Если (!MemTag)
1989   Завершает вызов без значения
1992 Вызывает MemTag->SetColor(Color)
1993 Объявляет — const FLinearColor BorderColor(FMath::Min(Color.R + 0.4f, 1.0f), FMath::Min(Color.G + 0.4f, 1.0f), FMath::Min(Color.B + 0.4f, 1.0f), 1.0f);
1995 Объявляет — const FMemoryTrackerId MemTrackerId = MemTagNode.GetMemTrackerId();
1996 Объявляет — const FMemoryTagSetId MemTagSetId = MemTagNode.GetMemTagSetId();
1997 Объявляет — const FMemoryTagId MemTagId = MemTagNode.GetMemTagId();
1999 Объявляет — TSharedPtr<FMemoryGraphTrack> MainGraphTrack;
2000 Объявляет — TSharedPtr<SMemoryProfilerWindow> ProfilerWindow = GetProfilerWindow();
2001 Если (ProfilerWindow.IsValid())
2003   Объявляет — FMemorySharedState& SharedState = ProfilerWindow->GetSharedState();
2004   Записывает в MainGraphTrack значение SharedState.GetMainGraphTrack()
2007 Перебор — for (const TSharedPtr<FMemoryGraphTrack>& GraphTrack : MemTag->GetGraphTracks())
2009   Объявляет — TSharedPtr<FMemTagGraphSeries> MemTagSeries = GraphTrack->GetMemTagSeries(MemTrackerId, MemTagSetId, MemTagId);
2010   Если (MemTagSeries)
2012     Если (GraphTrack == MainGraphTrack)
2014       Вызывает MemTagSeries->SetColor(Color, BorderColor, Color.CopyWithNewOpacity(0.1f))
2016     Иначе
2018       Вызывает MemTagSeries->SetColor(Color, BorderColor)
```

<a id="sym-975060"></a>

## UE::Insights::MemoryProfiler::SMemTagTreeView::SetRandomColorToNode

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemTagTreeView.cpp, строка 2026 · function

```
void UE::Insights::MemoryProfiler::SMemTagTreeView::SetRandomColorToNode(FMemTagNode & MemTagNode) const
```

AST · строки 2026–2080

```
2028 Если (MemTagNode.IsGroup())
2030   Объявляет — const TArray<FBaseTreeNodePtr>& Children = MemTagNode.GetFilteredChildren();
2031   Перебор — for (const FBaseTreeNodePtr& Child : Children)
2033     Если (Child->Is<FMemTagNode>())
2035       Объявляет — FMemTagNode& ChildMemTagNode = Child->As<FMemTagNode>();
2036       Вызывает SetRandomColorToNode(ChildMemTagNode)
2039   Завершает вызов без значения
2042 Объявляет — FMemoryTag* MemTag = MemTagNode.GetMemTag();
2043 Если (!MemTag)
2045   Завершает вызов без значения
2048 Вызывает MemTag->SetRandomColor()
2049 Объявляет — FLinearColor Color = MemTag->GetColor();
2051 Объявляет — const FLinearColor BorderColor(FMath::Min(Color.R + 0.4f, 1.0f), FMath::Min(Color.G + 0.4f, 1.0f), FMath::Min(Color.B + 0.4f, 1.0f), 1.0f);
2053 Объявляет — const FMemoryTrackerId MemTrackerId = MemTagNode.GetMemTrackerId();
2054 Объявляет — const FMemoryTagSetId MemTagSetId = MemTagNode.GetMemTagSetId();
2055 Объявляет — const FMemoryTagId MemTagId = MemTagNode.GetMemTagId();
2057 Объявляет — TSharedPtr<FMemoryGraphTrack> MainGraphTrack;
2058 Объявляет — TSharedPtr<SMemoryProfilerWindow> ProfilerWindow = GetProfilerWindow();
2059 Если (ProfilerWindow.IsValid())
2061   Объявляет — FMemorySharedState& SharedState = ProfilerWindow->GetSharedState();
2062   Записывает в MainGraphTrack значение SharedState.GetMainGraphTrack()
2065 Перебор — for (const TSharedPtr<FMemoryGraphTrack>& GraphTrack : MemTag->GetGraphTracks())
2067   Объявляет — TSharedPtr<FMemTagGraphSeries> MemTagSeries = GraphTrack->GetMemTagSeries(MemTrackerId, MemTagSetId, MemTagId);
2068   Если (MemTagSeries)
2070     Если (GraphTrack == MainGraphTrack)
2072       Вызывает MemTagSeries->SetColor(Color, BorderColor, Color.CopyWithNewOpacity(0.1f))
2074     Иначе
2076       Вызывает MemTagSeries->SetColor(Color, BorderColor)
```

<a id="sym-975061"></a>

## UE::Insights::MemoryProfiler::SMemTagTreeView::CanEditColorForSelectedMemTags

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemTagTreeView.cpp, строка 2086 · function

```
bool UE::Insights::MemoryProfiler::SMemTagTreeView::CanEditColorForSelectedMemTags() const
```

AST · строки 2086–2090

```
2088 Объявляет — TSharedPtr<SMemoryProfilerWindow> ProfilerWindow = GetProfilerWindow();
2089 Возвращает ProfilerWindow.IsValid() && TreeView->GetNumItemsSelected() > 0
```

<a id="sym-975062"></a>

## UE::Insights::MemoryProfiler::SMemTagTreeView::EditColorForSelectedMemTags

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemTagTreeView.cpp, строка 2094 · function

```
void UE::Insights::MemoryProfiler::SMemTagTreeView::EditColorForSelectedMemTags()
```

AST · строки 2094–2129

```
2096 Объявляет — TSharedPtr<SMemoryProfilerWindow> ProfilerWindow = GetProfilerWindow();
2097 Если (ProfilerWindow.IsValid())
2099   Записывает в EditableColorValue значение FLinearColor(0.5f, 0.5f, 0.5f, 1.0f)
2100   Объявляет — const TArray<FTableTreeNodePtr> SelectedNodes = TreeView->GetSelectedItems();
2101   Перебор — for (const FTableTreeNodePtr& SelectedNode : SelectedNodes)
2103     Если (SelectedNode->Is<FMemTagNode>())
2105       Объявляет — FMemTagNode& MemTagNode = SelectedNode->As<FMemTagNode>();
2106       Записывает в EditableColorValue значение MemTagNode.GetMemTag()->GetColor()
2107       Выходит из ближайшего цикла или switch — break;
2111   Объявляет — FColorPickerArgs PickerArgs;
2113   Записывает в PickerArgs.bUseAlpha значение true
2114   Записывает в PickerArgs.bOnlyRefreshOnMouseUp значение false
2115   Записывает в PickerArgs.bOnlyRefreshOnOk значение false
2116   Записывает в PickerArgs.bExpandAdvancedSection значение false
2118   Записывает в PickerArgs.OnColorCommitted значение FOnLinearColorValueChanged::CreateSP(this, &SMemTagTreeView::SetEditableColor)
2119   Записывает в PickerArgs.OnColorPickerCancelled значение FOnColorPickerCancelled::CreateSP(this, &SMemTagTreeView::ColorPickerCancelled)
2123   Записывает в PickerArgs.InitialColor значение EditableColorValue
2124   Записывает в PickerArgs.ParentWidget значение SharedThis(this)
2127   Вызывает OpenColorPicker(PickerArgs)
```

<a id="sym-975063"></a>

## UE::Insights::MemoryProfiler::SMemTagTreeView::GetEditableColor

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemTagTreeView.cpp, строка 2133 · function

```
FLinearColor UE::Insights::MemoryProfiler::SMemTagTreeView::GetEditableColor() const
```

AST · строки 2133–2136

```
2135 Возвращает EditableColorValue
```

<a id="sym-975064"></a>

## UE::Insights::MemoryProfiler::SMemTagTreeView::SetEditableColor

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemTagTreeView.cpp, строка 2140 · function

```
void UE::Insights::MemoryProfiler::SMemTagTreeView::SetEditableColor(FLinearColor NewColor)
```

AST · строки 2140–2153

```
2142 Записывает в EditableColorValue значение NewColor
2144 Объявляет — const TArray<FTableTreeNodePtr> SelectedNodes = TreeView->GetSelectedItems();
2145 Перебор — for (const FTableTreeNodePtr& SelectedNode : SelectedNodes)
2147   Если (SelectedNode->Is<FMemTagNode>())
2149     Объявляет — FMemTagNode& MemTagNode = SelectedNode->As<FMemTagNode>();
2150     Вызывает SetColorToNode(MemTagNode, EditableColorValue)
```

<a id="sym-975065"></a>

## UE::Insights::MemoryProfiler::SMemTagTreeView::ColorPickerCancelled

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemTagTreeView.cpp, строка 2157 · function

```
void UE::Insights::MemoryProfiler::SMemTagTreeView::ColorPickerCancelled(FLinearColor OriginalColor)
```

Передаёт управление SetEditableColor с аргументами OriginalColor. Сам вызов записан как отдельная инструкция.

AST · строки 2157–2160

```
2159 Вызывает SetEditableColor(OriginalColor)
```

<a id="sym-975066"></a>

## UE::Insights::MemoryProfiler::SMemTagTreeView::MakeBudgetSettingsMenu

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemTagTreeView.cpp, строка 2166 · function

```
TSharedRef<SWidget> UE::Insights::MemoryProfiler::SMemTagTreeView::MakeBudgetSettingsMenu()
```

AST · строки 2166–2230

```
2168 Объявляет — FMenuBuilder MenuBuilder(/*bInShouldCloseWindowAfterMenuSelection=*/true, nullptr);
2169 Вызывает MenuBuilder.SetSearchable(false)
2171 Вызывает MenuBuilder.BeginSection("File", LOCTEXT("BudgetSettingsMenu_Section_File", "File"))
2172 Перебор — for (const auto& BudgetFile : AvailableBudgetFiles)
2174   Объявляет — FText Label = FText::FromString(FString::Printf(TEXT("%s (%s)"), *BudgetFile->Name, *BudgetFile->FileName));
2175   Вызывает MenuBuilder.AddMenuEntry( Label, TAttribute<FText>(), FSlateIcon(), FUIAction( FExecuteAction::CreateSP(this, &SMemTagTreeView::SelectBudgetFile, BudgetFile), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &SMemTagTreeView::IsBudgetFileSelected, BudgetFile)), NAME_None, EUserInterfaceActionType::Check)
2186 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("OpenBudgetFile_Text", "Open File..."), LOCTEXT("OpenBudgetFile_ToolTip", "Choose budget file..."), FSlateIcon(), FUIAction( FExecuteAction::CreateSP(this, &SMemTagTreeView::OpenAndSelectBudgetFile), FCanExecuteAction()), NAME_None, EUserInterfaceActionType::Button)
2195 Вызывает MenuBuilder.EndSection()
2197 Вызывает MenuBuilder.BeginSection("BudgetMode", LOCTEXT("BudgetSettingsMenu_Section_Budget", "Budget"))
2198 Перебор — for (const auto& BudgetMode : AvailableBudgetModes)
2200   Вызывает MenuBuilder.AddMenuEntry( FText::FromString(BudgetMode->Name), TAttribute<FText>(), FSlateIcon(), FUIAction( FExecuteAction::CreateSP(this, &SMemTagTreeView::SelectBudgetMode, BudgetMode), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &SMemTagTreeView::IsBudgetModeSelected, BudgetMode)), NAME_None, EUserInterfaceActionType::Check)
2211 Вызывает MenuBuilder.EndSection()
2213 Вызывает MenuBuilder.BeginSection("BudgetPlatform", LOCTEXT("BudgetSettingsMenu_Section_Platform", "Platform"))
2214 Перебор — for (const auto& BudgetPlatform : AvailableBudgetPlatforms)
2216   Вызывает MenuBuilder.AddMenuEntry( FText::FromString(BudgetPlatform->Name), TAttribute<FText>(), FSlateIcon(), FUIAction( FExecuteAction::CreateSP(this, &SMemTagTreeView::SelectBudgetPlatform, BudgetPlatform), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &SMemTagTreeView::IsBudgetPlatformSelected, BudgetPlatform)), NAME_None, EUserInterfaceActionType::Check)
2227 Вызывает MenuBuilder.EndSection()
2229 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-975067"></a>

## UE::Insights::MemoryProfiler::SMemTagTreeView::OpenAndSelectBudgetFile

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemTagTreeView.cpp, строка 2234 · function

```
void UE::Insights::MemoryProfiler::SMemTagTreeView::OpenAndSelectBudgetFile()
```

AST · строки 2234–2241

```
2236 Объявляет — TSharedPtr<FMemTagBudgetFileDesc> BudgetFile = OpenBudgetFile();
2237 Если (BudgetFile)
2239   Вызывает SelectBudgetFile(BudgetFile)
```

<a id="sym-975068"></a>

## UE::Insights::MemoryProfiler::SMemTagTreeView::OpenBudgetFile

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemTagTreeView.cpp, строка 2245 · function

```
TSharedPtr<FMemTagBudgetFileDesc> UE::Insights::MemoryProfiler::SMemTagTreeView::OpenBudgetFile()
```

AST · строки 2245–2290

```
2247 Объявляет — IDesktopPlatform* DesktopPlatform = FDesktopPlatformModule::Get();
2248 Если (!DesktopPlatform)
2250   Возвращает nullptr
2253 Вызывает FSlateApplication::Get().CloseToolTip()
2255 Объявляет — const FString DefaultPath(FPaths::RootDir() / TEXT("Engine/Programs/UnrealInsights/Config"));
2257 Объявляет — TArray<FString> Files;
2258 Если (!DesktopPlatform->OpenFileDialog( FSlateApplication::Get().FindBestParentWindowHandleForDialogs(nullptr), LOCTEXT("LoadBudgetFile_FileDesc", "Open the Memory Budget .xml file...").ToString(), DefaultPath, FString(), LOCTEXT("LoadBudgetFile_FileFilter", "XML files (*.xml)|*.xml|All files (*.*)|*.*").ToString(), EFileDialogFlags::None, Files))
2267   Возвращает nullptr
2270 Если (Files.Num() != 1)
2272   Возвращает nullptr
2275 Объявляет — const FString& FileName = Files[0];
2276 Объявляет — FString Name = FPaths::GetCleanFilename(FileName);
2278 Перебор — for (TSharedPtr<FMemTagBudgetFileDesc>& BudgetFile : AvailableBudgetFiles)
2280   Если (Name.Equals(BudgetFile->Name, ESearchCase::IgnoreCase) && FileName.Equals(BudgetFile->FileName, ESearchCase::IgnoreCase))
2283     Возвращает BudgetFile
2287 Объявляет — TSharedPtr<FMemTagBudgetFileDesc> NewBudgetFile = MakeShared<FMemTagBudgetFileDesc>(Name, FileName);
2288 Вызывает AvailableBudgetFiles.Add(NewBudgetFile)
2289 Возвращает NewBudgetFile
```

<a id="sym-975069"></a>

## UE::Insights::MemoryProfiler::SMemTagTreeView::SelectBudgetFile

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemTagTreeView.cpp, строка 2294 · function

```
void UE::Insights::MemoryProfiler::SMemTagTreeView::SelectBudgetFile(TSharedPtr<FMemTagBudgetFileDesc> InBudgetFile)
```

AST · строки 2294–2321

```
2296 Если (InBudgetFile.IsValid())
2298   Если (!SelectedBudgetFile.IsValid() || *SelectedBudgetFile != *InBudgetFile)
2300     Записывает в SelectedBudgetFile значение InBudgetFile
2301     Записывает в CurrentBudget значение nullptr
2302     Если (Session.IsValid())
2304       Объявляет — TraceServices::IStringStore* StringStore = &const_cast<TraceServices::IAnalysisSession*>(Session.Get())->GetStringStore();
2305       Записывает в CurrentBudget значение MakeShared<FMemTagBudget>(StringStore)
2306       Вызывает CurrentBudget->SetName(InBudgetFile->Name)
2307       Если (!CurrentBudget->LoadFromFile(InBudgetFile->FileName))
2312     Вызывает OnBudgetChanged()
2315 Иначе
2315   Если (SelectedBudgetFile.IsValid())
2317     Записывает в SelectedBudgetFile значение nullptr
2318     Записывает в CurrentBudget значение nullptr
2319     Вызывает OnBudgetChanged()
```

<a id="sym-975070"></a>

## UE::Insights::MemoryProfiler::SMemTagTreeView::IsBudgetFileSelected

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemTagTreeView.cpp, строка 2325 · function

```
bool UE::Insights::MemoryProfiler::SMemTagTreeView::IsBudgetFileSelected(TSharedPtr<FMemTagBudgetFileDesc> InBudgetFile) const
```

AST · строки 2325–2328

```
2327 Возвращает SelectedBudgetFile.IsValid () && *InBudgetFile == *SelectedBudgetFile
```

<a id="sym-975071"></a>

## UE::Insights::MemoryProfiler::SMemTagTreeView::SelectBudgetMode

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemTagTreeView.cpp, строка 2332 · function

```
void UE::Insights::MemoryProfiler::SMemTagTreeView::SelectBudgetMode(TSharedPtr<FMemTagBudgetModeDesc> InBudgetMode)
```

AST · строки 2332–2351

```
2334 Если (InBudgetMode.IsValid())
2336   Если (!SelectedBudgetMode.IsValid() || !SelectedBudgetMode->Name.Equals(InBudgetMode->Name, ESearchCase::IgnoreCase))
2339     Записывает в SelectedBudgetMode значение InBudgetMode
2340     Записывает в bShouldUpdateBudgets значение true
2343 Иначе
2345   Если (SelectedBudgetMode.IsValid())
2347     Записывает в SelectedBudgetMode значение nullptr
2348     Записывает в bShouldUpdateBudgets значение true
```

<a id="sym-975072"></a>

## UE::Insights::MemoryProfiler::SMemTagTreeView::IsBudgetModeSelected

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemTagTreeView.cpp, строка 2355 · function

```
bool UE::Insights::MemoryProfiler::SMemTagTreeView::IsBudgetModeSelected(TSharedPtr<FMemTagBudgetModeDesc> InBudgetMode) const
```

AST · строки 2355–2358

```
2357 Возвращает SelectedBudgetMode.IsValid() && *InBudgetMode == *SelectedBudgetMode
```

<a id="sym-975073"></a>

## UE::Insights::MemoryProfiler::SMemTagTreeView::SelectBudgetPlatform

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemTagTreeView.cpp, строка 2362 · function

```
void UE::Insights::MemoryProfiler::SMemTagTreeView::SelectBudgetPlatform(TSharedPtr<FMemTagBudgetPlatformDesc> InBudgetPlatform)
```

AST · строки 2362–2380

```
2364 Если (InBudgetPlatform.IsValid())
2366   Если (!SelectedBudgetPlatform.IsValid() || !SelectedBudgetPlatform->Name.Equals(InBudgetPlatform->Name, ESearchCase::IgnoreCase))
2368     Записывает в SelectedBudgetPlatform значение InBudgetPlatform
2369     Записывает в bShouldUpdateBudgets значение true
2372 Иначе
2374   Если (SelectedBudgetPlatform.IsValid())
2376     Записывает в SelectedBudgetPlatform значение nullptr
2377     Записывает в bShouldUpdateBudgets значение true
```

<a id="sym-975074"></a>

## UE::Insights::MemoryProfiler::SMemTagTreeView::IsBudgetPlatformSelected

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemTagTreeView.cpp, строка 2384 · function

```
bool UE::Insights::MemoryProfiler::SMemTagTreeView::IsBudgetPlatformSelected(TSharedPtr<FMemTagBudgetPlatformDesc> InBudgetPlatform) const
```

AST · строки 2384–2387

```
2386 Возвращает SelectedBudgetPlatform.IsValid() && *InBudgetPlatform == *SelectedBudgetPlatform
```

<a id="sym-975075"></a>

## UE::Insights::MemoryProfiler::SMemTagTreeView::GetTagSetFilterBudgetCachedName

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemTagTreeView.cpp, строка 2391 · function

```
const TCHAR * UE::Insights::MemoryProfiler::SMemTagTreeView::GetTagSetFilterBudgetCachedName() const
```

AST · строки 2391–2412

```
2393 Если (!CurrentBudget.IsValid())
2395   Возвращает nullptr
2398 Если (TagSetFilter == SystemsTagSet)
2400   Возвращает CurrentBudget->FindString(TEXTVIEW("Systems"))
2402 Если (TagSetFilter == AssetsTagSet)
2404   Возвращает CurrentBudget->FindString(TEXTVIEW("Assets"))
2406 Если (TagSetFilter == AssetClassesTagSet)
2408   Возвращает CurrentBudget->FindString(TEXTVIEW("AssetClasses"))
2411 Возвращает nullptr
```

<a id="sym-975076"></a>

## UE::Insights::MemoryProfiler::SMemTagTreeView::GetSelectedBudgetPlatformCachedName

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemTagTreeView.cpp, строка 2416 · function

```
const TCHAR * UE::Insights::MemoryProfiler::SMemTagTreeView::GetSelectedBudgetPlatformCachedName() const
```

AST · строки 2416–2420

```
2418 Возвращает CurrentBudget.IsValid() && SelectedBudgetPlatform.IsValid() ? CurrentBudget->FindString(SelectedBudgetPlatform->Name) : nullptr
```

<a id="sym-975077"></a>

## UE::Insights::MemoryProfiler::SMemTagTreeView::GetSelectedBudgetMode

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemTagTreeView.cpp, строка 2424 · function

```
const FMemTagBudgetMode * UE::Insights::MemoryProfiler::SMemTagTreeView::GetSelectedBudgetMode() const
```

AST · строки 2424–2428

```
2426 Возвращает CurrentBudget.IsValid() && SelectedBudgetMode.IsValid() ? CurrentBudget->FindMode(SelectedBudgetMode->Name) : nullptr
```

<a id="sym-975078"></a>

## UE::Insights::MemoryProfiler::SMemTagTreeView::GetBudgetGrouping

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemTagTreeView.cpp, строка 2432 · function

```
void UE::Insights::MemoryProfiler::SMemTagTreeView::GetBudgetGrouping(const FMemTagBudgetGrouping * & OutGrouping,const FMemTagBudgetGrouping * & OutGroupingOverride) const
```

AST · строки 2432–2471

```
2434 Записывает в OutGrouping значение nullptr
2435 Записывает в OutGroupingOverride значение nullptr
2437 Объявляет — const FMemTagBudgetMode* BudgetMode = GetSelectedBudgetMode();
2438 Если (!BudgetMode)
2440   Завершает вызов без значения
2443 Объявляет — const TCHAR* CachedTagSetName = GetTagSetFilterBudgetCachedName();
2444 Если (!CachedTagSetName)
2446   Завершает вызов без значения
2449 Объявляет — const FMemTagBudgetPlatform& DefaultPlatform = BudgetMode->GetDefaultPlatform();
2450 Объявляет — const FMemTagBudgetTagSet* TagSet = DefaultPlatform.FindTagSet(CachedTagSetName);
2451 Если (!TagSet)
2453   Завершает вызов без значения
2456 Записывает в OutGrouping значение TagSet->GetGrouping()
2458 Объявляет — const TCHAR* CachedPlatformName = GetSelectedBudgetPlatformCachedName();
2459 Если (CachedPlatformName)
2461   Объявляет — const FMemTagBudgetPlatform* PlatformOverride = BudgetMode->FindPlatformOverride(CachedPlatformName);
2462   Если (PlatformOverride)
2464     Объявляет — const FMemTagBudgetTagSet* TagSetOverride = PlatformOverride->FindTagSet(CachedTagSetName);
2465     Если (TagSetOverride)
2467       Записывает в OutGroupingOverride значение TagSetOverride->GetGrouping()
```

<a id="sym-975079"></a>

## UE::Insights::MemoryProfiler::SMemTagTreeView::InitBudgetOptions

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemTagTreeView.cpp, строка 2475 · function

```
void UE::Insights::MemoryProfiler::SMemTagTreeView::InitBudgetOptions()
```

AST · строки 2475–2528

```
2477 Вызывает CurrentBudget.Reset()
2479 Вызывает AvailableBudgetFiles.Reset()
2481 Объявляет — FConfigFile* Settings = GConfig->FindConfigFileWithBaseName(TEXT("UnrealInsightsSettings"));
2482 Если (Settings != nullptr)
2484   Объявляет — const FConfigSection* Section = Settings->FindSection(TEXT("Insights.MemoryProfiler"));
2485   Если (Section != nullptr)
2487     Объявляет — FName KeyName(TEXT("BudgetFilePath"));
2488     Цикл — for (FConfigSection::TConstKeyIterator It(*Section, KeyName); It; ++It)
2490       Объявляет — const FString& ValueString = It.Value().GetValue();
2492       Объявляет — FString Label;
2493       Вызывает FParse::Value(*ValueString, TEXT("Label="), Label)
2495       Объявляет — FString Path;
2496       Вызывает FParse::Value(*ValueString, TEXT("Path="), Path)
2498       Объявляет — FString FullPath = FPaths::Combine(*FPaths::RootDir(), Path);
2499       Если (FPaths::FileExists(FullPath))
2501         Вызывает AvailableBudgetFiles.Insert(MakeShared<FMemTagBudgetFileDesc>(Label, FullPath), 0)
2502         Вызывает UE_LOGF(LogMemoryProfiler, Log, "[MemTags] Budget file found (Label=\"%ls\", Path=\"%ls\")", *Label, *FullPath)
2504       Иначе
2506         Вызывает UE_LOGF(LogMemoryProfiler, Warning, "[MemTags] Budget file not found (Label=\"%ls\", Path=\"%ls\")", *Label, *FullPath)
2510   Иначе
2512     Вызывает UE_LOGF(LogMemoryProfiler, Log, "[MemTags] Couldn't find Insights.MemoryProfiler config section")
2515 Иначе
2517   Вызывает UE_LOGF(LogMemoryProfiler, Log, "[MemTags] Couldn't find UnrealInsightsSettings config")
2520 Вызывает AvailableBudgetModes.Reset()
2521 Вызывает AvailableBudgetPlatforms.Reset()
2522 Вызывает AvailablePlatforms.Reset()
2524 Если (AvailableBudgetFiles.Num() > 0)
2526   Вызывает SelectBudgetFile(AvailableBudgetFiles[0])
```

<a id="sym-975080"></a>

## UE::Insights::MemoryProfiler::SMemTagTreeView::OnBudgetChanged

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemTagTreeView.cpp, строка 2532 · function

```
void UE::Insights::MemoryProfiler::SMemTagTreeView::OnBudgetChanged()
```

AST · строки 2532–2637

```
2534 Записывает в bIsLoadingBudget значение true
2537 Объявляет — TSharedPtr<FMemTagBudgetModeDesc> PrevSelectedBudgetMode = SelectedBudgetMode;
2540 Объявляет — TSharedPtr<FMemTagBudgetPlatformDesc> PrevSelectedBudgetPlatform = SelectedBudgetPlatform;
2542 Вызывает AvailableBudgetModes.Reset()
2543 Вызывает AvailableBudgetPlatforms.Reset()
2544 Вызывает AvailablePlatforms.Reset()
2546 Если (CurrentBudget.IsValid())
2549   Вызывает AvailableBudgetPlatforms.Add(MakeShared<FMemTagBudgetPlatformDesc>(TEXT("Default")))
2550   Вызывает AvailablePlatforms.Add(AvailableBudgetPlatforms[0]->Name)
2553   Вызывает CurrentBudget->EnumerateModes([this](const TCHAR* CachedModeName, const FMemTagBudgetMode& BudgetMode) { FString ModeName(CachedModeName); AvailableBudgetModes.Add(MakeShared<FMemTagBudgetModeDesc>(ModeName)); BudgetMode.EnumeratePlatforms([this](const TCHAR* CachedPlatformName, const FMemTagBudgetPlatform& Platform) { FString PlatformName(CachedPlatformName); bool bIsAlreadyInSet = false; AvailablePlatforms.Add(PlatformName, &bIsAlreadyInSet); if (!bIsAlreadyInSet) { AvailableBudgetPlatforms.Add(MakeShared<FMemTagBudgetPlatformDesc>(PlatformName)); } }); })
2572 Если (PrevSelectedBudgetMode.IsValid())
2574   Объявляет — bool bFound = false;
2575   Перебор — for (const auto& BudgetMode : AvailableBudgetModes)
2577     Если (PrevSelectedBudgetMode->Name.Equals(BudgetMode->Name, ESearchCase::CaseSensitive))
2579       Вызывает SelectBudgetMode(BudgetMode)
2580       Записывает в bFound значение true
2581       Выходит из ближайшего цикла или switch — break;
2584   Если (!bFound)
2586     Если (AvailableBudgetModes.Num() > 0)
2589       Вызывает SelectBudgetMode(AvailableBudgetModes[0])
2591     Иначе
2593       Вызывает SelectBudgetMode(nullptr)
2597 Если (!SelectedBudgetMode.IsValid() && AvailableBudgetModes.Num() > 0)
2600   Вызывает SelectBudgetMode(AvailableBudgetModes[0])
2604 Если (PrevSelectedBudgetPlatform.IsValid())
2606   Объявляет — bool bFound = false;
2607   Перебор — for (const auto& BudgetPlatform : AvailableBudgetPlatforms)
2609     Если (PrevSelectedBudgetPlatform->Name.Equals(BudgetPlatform->Name, ESearchCase::CaseSensitive))
2611       Вызывает SelectBudgetPlatform(BudgetPlatform)
2612       Записывает в bFound значение true
2613       Выходит из ближайшего цикла или switch — break;
2616   Если (!bFound)
2618     Если (AvailableBudgetPlatforms.Num() > 0)
2621       Вызывает SelectBudgetPlatform(AvailableBudgetPlatforms[0])
2623     Иначе
2625       Вызывает SelectBudgetPlatform(nullptr)
2629 Если (!SelectedBudgetPlatform.IsValid() && AvailableBudgetPlatforms.Num() > 0)
2632   Вызывает SelectBudgetPlatform(AvailableBudgetPlatforms[0])
2635 Записывает в bIsLoadingBudget значение false
2636 Записывает в bShouldUpdateBudgets значение true
```

<a id="sym-975081"></a>

## UE::Insights::MemoryProfiler::SMemTagTreeView::OnBudgetChanged::__anon66f095de1702

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemTagTreeView.cpp, строка 2554 · function

```
UE::Insights::MemoryProfiler::SMemTagTreeView::OnBudgetChanged::__anon66f095de1702(const TCHAR* CachedModeName, const FMemTagBudgetMode& BudgetMode)
```

Лямбда AST · строки 2554–2568

```
2553 Захват лямбды — [this]
2555 Объявляет — FString ModeName(CachedModeName);
2556 Вызывает AvailableBudgetModes.Add(MakeShared<FMemTagBudgetModeDesc>(ModeName))
2558 Вызывает BudgetMode.EnumeratePlatforms([this](const TCHAR* CachedPlatformName, const FMemTagBudgetPlatform& Platform) { FString PlatformName(CachedPlatformName); bool bIsAlreadyInSet = false; AvailablePlatforms.Add(PlatformName, &bIsAlreadyInSet); if (!bIsAlreadyInSet) { AvailableBudgetPlatforms.Add(MakeShared<FMemTagBudgetPlatformDesc>(PlatformName)); } })
```

<a id="sym-975082"></a>

## UE::Insights::MemoryProfiler::SMemTagTreeView::OnBudgetChanged::__anon66f095de1702::__anon66f095de1802

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemTagTreeView.cpp, строка 2559 · function

```
UE::Insights::MemoryProfiler::SMemTagTreeView::OnBudgetChanged::__anon66f095de1702::__anon66f095de1802(const TCHAR* CachedPlatformName, const FMemTagBudgetPlatform& Platform)
```

Лямбда AST · строки 2559–2567

```
2558 Захват лямбды — [this]
2560 Объявляет — FString PlatformName(CachedPlatformName);
2561 Объявляет — bool bIsAlreadyInSet = false;
2562 Вызывает AvailablePlatforms.Add(PlatformName, &bIsAlreadyInSet)
2563 Если (!bIsAlreadyInSet)
2565   Вызывает AvailableBudgetPlatforms.Add(MakeShared<FMemTagBudgetPlatformDesc>(PlatformName))
```

<a id="sym-975083"></a>

## UE::Insights::MemoryProfiler::SMemTagTreeView::ApplyBudgetToNodes

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemTagTreeView.cpp, строка 2641 · function

```
void UE::Insights::MemoryProfiler::SMemTagTreeView::ApplyBudgetToNodes()
```

AST · строки 2641–2772

```
2643 Если (bIsLoadingBudget)
2645   Завершает вызов без значения
2648 Объявляет — FStopwatch Stopwatch;
2649 Вызывает Stopwatch.Start()
2651 Объявляет — TSharedPtr<SMemoryProfilerWindow> ProfilerWindow = GetProfilerWindow();
2652 Если (!ProfilerWindow.IsValid())
2654   Завершает вызов без значения
2656 Объявляет — FMemorySharedState& SharedState = ProfilerWindow->GetSharedState();
2658 Если (!CurrentBudget.IsValid())
2660   Вызывает ResetBudgetForAllNodes()
2661   Завершает вызов без значения
2664 Объявляет — const FMemTagBudgetMode* BudgetMode = GetSelectedBudgetMode();
2665 Если (!BudgetMode)
2667   Вызывает ResetBudgetForAllNodes()
2668   Завершает вызов без значения
2671 Объявляет — const TCHAR* CachedTagSetName = GetTagSetFilterBudgetCachedName();
2672 Объявляет — const FMemTagBudgetPlatform& DefaultPlatform = BudgetMode->GetDefaultPlatform();
2673 Объявляет — const FMemTagBudgetTagSet* TagSet = DefaultPlatform.FindTagSet(CachedTagSetName);
2674 Если (!TagSet)
2676   Вызывает ResetBudgetForAllNodes()
2677   Завершает вызов без значения
2680 Объявляет — const FMemTagBudgetGrouping* BudgetGrouping = TagSet->GetGrouping();
2681 Объявляет — const FMemTagBudgetGrouping* BudgetGroupingOverride = nullptr;
2683 Объявляет — const TCHAR* CachedDefaultTrackerName = CurrentBudget->FindString(TEXTVIEW("Default"));
2684 Объявляет — const TCHAR* CachedPlatformTrackerName = CurrentBudget->FindString(TEXTVIEW("Platform"));
2686 Объявляет — const FMemTagBudgetTracker* DefaultTracker = TagSet->FindTracker(CachedDefaultTrackerName);
2687 Объявляет — const FMemTagBudgetTracker* PlatformTracker = TagSet->FindTracker(CachedPlatformTrackerName);
2689 Объявляет — const FMemTagBudgetTracker* DefaultTrackerOverride = nullptr;
2690 Объявляет — const FMemTagBudgetTracker* PlatformTrackerOverride = nullptr;
2691 Объявляет — const TCHAR* CachedPlatformName = GetSelectedBudgetPlatformCachedName();
2692 Если (CachedPlatformName)
2694   Объявляет — const FMemTagBudgetPlatform* PlatformOverride = BudgetMode->FindPlatformOverride(CachedPlatformName);
2695   Если (PlatformOverride)
2697     Объявляет — const FMemTagBudgetTagSet* TagSetOverride = PlatformOverride->FindTagSet(CachedTagSetName);
2698     Если (TagSetOverride)
2700       Записывает в BudgetGroupingOverride значение TagSetOverride->GetGrouping()
2701       Записывает в DefaultTrackerOverride значение TagSetOverride->FindTracker(CachedDefaultTrackerName)
2702       Записывает в PlatformTrackerOverride значение TagSetOverride->FindTracker(CachedPlatformTrackerName)
2707 Если (BudgetGrouping)
2709   Вызывает UpdateBudgetGroupsRec(BudgetGrouping, BudgetGroupingOverride, Root)
2712 Перебор — for (const FTableTreeNodePtr& NodePtr : TableRowNodes)
2714   Если (!NodePtr->Is<FMemTagNode>())
2716     Переходит к следующей итерации — continue;
2719   Объявляет — FMemTagNode& MemTagNode = NodePtr->As<FMemTagNode>();
2720   Объявляет — FMemoryTag* MemoryTag = MemTagNode.GetMemTag();
2721   Если (!MemoryTag)
2723     Переходит к следующей итерации — continue;
2726   Если (MemTagNode.GetMemTagSetId() != TagSetFilter)
2728     Переходит к следующей итерации — continue;
2731   Объявляет — int32 TagSetIndex = (int32)MemoryTag->GetTagSetId();
2732   Вызывает check(TagSetIndex >= 0 && TagSetIndex < 3)
2734   Объявляет — const TCHAR* CachedTagName = CurrentBudget->FindString(MemoryTag->GetStatFullName());
2736   Объявляет — bool bIsDefaultTracker = MemoryTag->GetTrackerId() == SharedState.GetDefaultTrackerId();
2738   Объявляет — const FMemTagBudgetTracker* BudgetTrackerOverride = bIsDefaultTracker ? DefaultTrackerOverride : PlatformTrackerOverride;
2739   Если (BudgetTrackerOverride)
2741     Объявляет — const int64* ValuePtr = BudgetTrackerOverride->FindValue(CachedTagName);
2742     Если (ValuePtr)
2744       Вызывает MemTagNode.SetSizeBudget(*ValuePtr)
2745       Вызывает UpdateHighThreshold(MemTagNode, SharedState)
2746       Переходит к следующей итерации — continue;
2750   Объявляет — const FMemTagBudgetTracker* BudgetTracker = bIsDefaultTracker ? DefaultTracker : PlatformTracker;
2751   Если (BudgetTracker)
2753     Объявляет — const int64* ValuePtr = BudgetTracker->FindValue(CachedTagName);
2754     Если (ValuePtr)
2756       Вызывает MemTagNode.SetSizeBudget(*ValuePtr)
2757       Вызывает UpdateHighThreshold(MemTagNode, SharedState)
2758       Переходит к следующей итерации — continue;
2762   Вызывает MemTagNode.ResetSizeBudget()
2763   Вызывает UpdateHighThreshold(MemTagNode, SharedState)
2766 Вызывает Stopwatch.Stop()
2767 Объявляет — const double TotalTime = Stopwatch.GetAccumulatedTime();
2768 Если (TotalTime > 0.01)
2770   Вызывает UE_LOGF(LogMemoryProfiler, Log, "[MemTags] Budgets updated in %.4fs", TotalTime)
```

<a id="sym-975084"></a>

## UE::Insights::MemoryProfiler::SMemTagTreeView::UpdateBudgetGroupsRec

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemTagTreeView.cpp, строка 2776 · function

```
void UE::Insights::MemoryProfiler::SMemTagTreeView::UpdateBudgetGroupsRec(const FMemTagBudgetGrouping * BudgetGrouping,const FMemTagBudgetGrouping * BudgetGroupingOverride,const FBaseTreeNodePtr & GroupPtr)
```

AST · строки 2776–2802

```
2778 Перебор — for (const FBaseTreeNodePtr& NodePtr : GroupPtr->GetChildren())
2780   Если (NodePtr->Is<FMemTagBudgetGroupNode>())
2782     Объявляет — FMemTagBudgetGroupNode& GroupNode = NodePtr->As<FMemTagBudgetGroupNode>();
2783     Объявляет — const FMemTagBudgetGroup* BudgetGroup = nullptr;
2784     Если (BudgetGroupingOverride)
2786       Записывает в BudgetGroup значение BudgetGroupingOverride->FindGroup(GroupNode.GetBudgetGroupName())
2788     Если (!BudgetGroup)
2790       Записывает в BudgetGroup значение BudgetGrouping->FindGroup(GroupNode.GetBudgetGroupName())
2792     Если (BudgetGroup)
2794       Вызывает GroupNode.SetSizeBudget(BudgetGroup->GetMemMax())
2797   Иначе
2797     Если (NodePtr->IsGroup())
2799       Вызывает UpdateBudgetGroupsRec(BudgetGrouping, BudgetGroupingOverride, NodePtr)
```

<a id="sym-975085"></a>

## UE::Insights::MemoryProfiler::SMemTagTreeView::ResetBudgetForAllNodes

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemTagTreeView.cpp, строка 2806 · function

```
void UE::Insights::MemoryProfiler::SMemTagTreeView::ResetBudgetForAllNodes()
```

AST · строки 2806–2831

```
2808 Объявляет — TSharedPtr<SMemoryProfilerWindow> ProfilerWindow = GetProfilerWindow();
2809 Если (!ProfilerWindow.IsValid())
2811   Завершает вызов без значения
2813 Объявляет — FMemorySharedState& SharedState = ProfilerWindow->GetSharedState();
2815 Вызывает ResetBudgetGroupsRec(Root)
2817 Перебор — for (const FTableTreeNodePtr& NodePtr : TableRowNodes)
2819   Если (NodePtr->Is<FMemTagNode>())
2821     Объявляет — FMemTagNode& MemTagNode = NodePtr->As<FMemTagNode>();
2822     Вызывает MemTagNode.ResetSizeBudget()
2823     Вызывает UpdateHighThreshold(MemTagNode, SharedState)
2825   Иначе
2825     Если (NodePtr->Is<FMemTagBudgetGroupNode>())
2827       Объявляет — FMemTagBudgetGroupNode& GroupNode = NodePtr->As<FMemTagBudgetGroupNode>();
2828       Вызывает GroupNode.ResetSizeBudget()
```

<a id="sym-975086"></a>

## UE::Insights::MemoryProfiler::SMemTagTreeView::ResetBudgetGroupsRec

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemTagTreeView.cpp, строка 2835 · function

```
void UE::Insights::MemoryProfiler::SMemTagTreeView::ResetBudgetGroupsRec(const FBaseTreeNodePtr & GroupPtr)
```

AST · строки 2835–2849

```
2837 Перебор — for (const FBaseTreeNodePtr& NodePtr : GroupPtr->GetChildren())
2839   Если (NodePtr->Is<FMemTagBudgetGroupNode>())
2841     Объявляет — FMemTagBudgetGroupNode& GroupNode = NodePtr->As<FMemTagBudgetGroupNode>();
2842     Вызывает GroupNode.ResetSizeBudget()
2844   Иначе
2844     Если (NodePtr->IsGroup())
2846       Вызывает ResetBudgetGroupsRec(NodePtr)
```

<a id="sym-975087"></a>

## UE::Insights::MemoryProfiler::SMemTagTreeView::UpdateHighThreshold

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemTagTreeView.cpp, строка 2853 · function

```
void UE::Insights::MemoryProfiler::SMemTagTreeView::UpdateHighThreshold(const FMemTagNode & MemTagNode,FMemorySharedState & SharedState)
```

AST · строки 2853–2860

```
2855 Объявляет — TSharedPtr<FMemoryGraphTrack> GraphTrack = SharedState.GetMemTagGraphTrack(MemTagNode.GetMemTrackerId(), MemTagNode.GetMemTagId());
2856 Если (GraphTrack.IsValid())
2858   Вызывает UpdateHighThreshold(MemTagNode, *GraphTrack)
```

<a id="sym-975088"></a>

## UE::Insights::MemoryProfiler::SMemTagTreeView::UpdateHighThreshold

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemTagTreeView.cpp, строка 2864 · function

```
void UE::Insights::MemoryProfiler::SMemTagTreeView::UpdateHighThreshold(const FMemTagNode & MemTagNode,FMemoryGraphTrack & GraphTrack)
```

AST · строки 2864–2885

```
2866 Перебор — for (TSharedPtr<FGraphSeries>& Series : GraphTrack.GetSeries())
2868   Если (Series->Is<FMemTagGraphSeries>())
2870     Объявляет — FMemTagGraphSeries& MemTagGraphSeries = Series->As<FMemTagGraphSeries>();
2871     Если (MemTagGraphSeries.GetTrackerId() == MemTagNode.GetMemTrackerId() && MemTagGraphSeries.GetTagId() == MemTagNode.GetMemTagId())
2874       Если (MemTagNode.HasSizeBudget())
2876         Вызывает MemTagGraphSeries.SetHighThresholdValue((double)MemTagNode.GetSizeBudget())
2878       Иначе
2880         Вызывает MemTagGraphSeries.ResetHighThresholdValue()
```

<a id="sym-975089"></a>

## UE::Insights::MemoryProfiler::FMemTagBudgetFileDesc::FMemTagBudgetFileDesc

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemTagTreeView.h, строка 28 · function

```
UE::Insights::MemoryProfiler::FMemTagBudgetFileDesc::FMemTagBudgetFileDesc(const FString & InName,const FString & InFileName)
```

AST · строки 28–32

```
29 Инициализирует — : Name(InName) , FileName(InFileName)
31 Пустое тело функции.
```

<a id="sym-975090"></a>

## UE::Insights::MemoryProfiler::FMemTagBudgetFileDesc::operator ==

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemTagTreeView.h, строка 34 · function

```
bool UE::Insights::MemoryProfiler::FMemTagBudgetFileDesc::operator ==(const FMemTagBudgetFileDesc & Other) const
```

AST · строки 34–38

```
36 Возвращает Name.Equals(Other.Name, ESearchCase::IgnoreCase) && FileName.Equals(Other.FileName, ESearchCase::IgnoreCase)
```

<a id="sym-975091"></a>

## UE::Insights::MemoryProfiler::FMemTagBudgetFileDesc::operator !=

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemTagTreeView.h, строка 40 · function

```
bool UE::Insights::MemoryProfiler::FMemTagBudgetFileDesc::operator !=(const FMemTagBudgetFileDesc & Other) const
```

AST · строки 40–43

```
42 Возвращает !(*this == Other)
```

<a id="sym-975092"></a>

## UE::Insights::MemoryProfiler::FMemTagBudgetModeDesc::FMemTagBudgetModeDesc

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemTagTreeView.h, строка 53 · function

```
UE::Insights::MemoryProfiler::FMemTagBudgetModeDesc::FMemTagBudgetModeDesc()
```

AST · строки 53–53

```
53 Пустое тело функции.
```

<a id="sym-975093"></a>

## UE::Insights::MemoryProfiler::FMemTagBudgetModeDesc::FMemTagBudgetModeDesc

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemTagTreeView.h, строка 54 · function

```
UE::Insights::MemoryProfiler::FMemTagBudgetModeDesc::FMemTagBudgetModeDesc(const FString & InName)
```

AST · строки 54–54

```
54 Инициализирует — : Name(InName)
54 Пустое тело функции.
```

<a id="sym-975094"></a>

## UE::Insights::MemoryProfiler::FMemTagBudgetModeDesc::operator ==

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemTagTreeView.h, строка 56 · function

```
bool UE::Insights::MemoryProfiler::FMemTagBudgetModeDesc::operator ==(const FMemTagBudgetModeDesc & Other) const
```

Возвращает результат Name.Equals с аргументами Other.Name, ESearchCase::IgnoreCase. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 56–59

```
58 Возвращает Name.Equals(Other.Name, ESearchCase::IgnoreCase)
```

<a id="sym-975095"></a>

## UE::Insights::MemoryProfiler::FMemTagBudgetModeDesc::operator !=

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemTagTreeView.h, строка 61 · function

```
bool UE::Insights::MemoryProfiler::FMemTagBudgetModeDesc::operator !=(const FMemTagBudgetModeDesc & Other) const
```

AST · строки 61–64

```
63 Возвращает !(*this == Other)
```

<a id="sym-975096"></a>

## UE::Insights::MemoryProfiler::FMemTagBudgetPlatformDesc::FMemTagBudgetPlatformDesc

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemTagTreeView.h, строка 73 · function

```
UE::Insights::MemoryProfiler::FMemTagBudgetPlatformDesc::FMemTagBudgetPlatformDesc()
```

AST · строки 73–73

```
73 Пустое тело функции.
```

<a id="sym-975097"></a>

## UE::Insights::MemoryProfiler::FMemTagBudgetPlatformDesc::FMemTagBudgetPlatformDesc

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemTagTreeView.h, строка 74 · function

```
UE::Insights::MemoryProfiler::FMemTagBudgetPlatformDesc::FMemTagBudgetPlatformDesc(const FString & InName)
```

AST · строки 74–74

```
74 Инициализирует — : Name(InName)
74 Пустое тело функции.
```

<a id="sym-975098"></a>

## UE::Insights::MemoryProfiler::FMemTagBudgetPlatformDesc::operator ==

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemTagTreeView.h, строка 76 · function

```
bool UE::Insights::MemoryProfiler::FMemTagBudgetPlatformDesc::operator ==(const FMemTagBudgetPlatformDesc & Other) const
```

Возвращает результат Name.Equals с аргументами Other.Name, ESearchCase::IgnoreCase. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 76–79

```
78 Возвращает Name.Equals(Other.Name, ESearchCase::IgnoreCase)
```

<a id="sym-975099"></a>

## UE::Insights::MemoryProfiler::FMemTagBudgetPlatformDesc::operator !=

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemTagTreeView.h, строка 81 · function

```
bool UE::Insights::MemoryProfiler::FMemTagBudgetPlatformDesc::operator !=(const FMemTagBudgetPlatformDesc & Other) const
```

AST · строки 81–84

```
83 Возвращает !(*this == Other)
```

<a id="sym-975100"></a>

## UE::Insights::MemoryProfiler::SMemTagTreeView::SMemTagTreeView

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemTagTreeView.h, строка 107 · prototype

```
UE::Insights::MemoryProfiler::SMemTagTreeView::SMemTagTreeView()
```

[Разбор связанной реализации](symbols-0975.md#sym-974974)

Комментарий исходника

```
Default constructor.
```

<a id="sym-975101"></a>

## UE::Insights::MemoryProfiler::SMemTagTreeView::~SMemTagTreeView

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemTagTreeView.h, строка 110 · prototype

```
UE::Insights::MemoryProfiler::SMemTagTreeView::~SMemTagTreeView()
```

[Разбор связанной реализации](symbols-0975.md#sym-974975)

Комментарий исходника

```
Virtual destructor.
```

<a id="sym-975102"></a>

## UE::Insights::MemoryProfiler::SMemTagTreeView::SLATE_BEGIN_ARGS

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemTagTreeView.h, строка 112 · function

```
UE::Insights::MemoryProfiler::SMemTagTreeView::SLATE_BEGIN_ARGS(SMemTagTreeView)
```

AST · строки 112–112

```
112 Пустое тело функции.
```

<a id="sym-975103"></a>

## UE::Insights::MemoryProfiler::SMemTagTreeView::SLATE_END_ARGS

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemTagTreeView.h, строка 113 · function

```
UE::Insights::MemoryProfiler::SMemTagTreeView::SLATE_END_ARGS()
```

Возвращает результат ProfilerWindowWeakPtr.Pin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 113–122

```
121 Возвращает ProfilerWindowWeakPtr.Pin()
```

<a id="sym-975104"></a>

## UE::Insights::MemoryProfiler::SMemTagTreeView::Construct

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemTagTreeView.h, строка 128 · prototype

```
void UE::Insights::MemoryProfiler::SMemTagTreeView::Construct(const FArguments & InArgs,TSharedPtr<SMemoryProfilerWindow> InProfilerWindow)
```

[Разбор связанной реализации](symbols-0975.md#sym-974976)

Комментарий исходника

```
Construct this widget
@param InArgs - The declaration data for this widget
```

<a id="sym-975105"></a>

## UE::Insights::MemoryProfiler::SMemTagTreeView::ConstructHeaderArea

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemTagTreeView.h, строка 130 · prototype

```
void UE::Insights::MemoryProfiler::SMemTagTreeView::ConstructHeaderArea(TSharedRef<SVerticalBox> InHostBox)
```

[Разбор связанной реализации](symbols-0975.md#sym-974977)

<a id="sym-975106"></a>

## UE::Insights::MemoryProfiler::SMemTagTreeView::ConstructFooterArea

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemTagTreeView.h, строка 131 · prototype

```
void UE::Insights::MemoryProfiler::SMemTagTreeView::ConstructFooterArea(TSharedRef<SVerticalBox> InHostBox)
```

[Разбор связанной реализации](symbols-0975.md#sym-974979)

<a id="sym-975107"></a>

## UE::Insights::MemoryProfiler::SMemTagTreeView::ConstructFilterToolbar

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemTagTreeView.h, строка 132 · prototype

```
TSharedPtr<SWidget> UE::Insights::MemoryProfiler::SMemTagTreeView::ConstructFilterToolbar()
```

Реализация для этой записи пока не установлена.

<a id="sym-975108"></a>

## UE::Insights::MemoryProfiler::SMemTagTreeView::ConstructToolbar

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemTagTreeView.h, строка 133 · prototype

```
TSharedPtr<SWidget> UE::Insights::MemoryProfiler::SMemTagTreeView::ConstructToolbar()
```

Реализация для этой записи пока не установлена.

<a id="sym-975109"></a>

## UE::Insights::MemoryProfiler::SMemTagTreeView::ConstructFooter

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemTagTreeView.h, строка 134 · prototype

```
TSharedPtr<SWidget> UE::Insights::MemoryProfiler::SMemTagTreeView::ConstructFooter()
```

Реализация для этой записи пока не установлена.

<a id="sym-975110"></a>

## UE::Insights::MemoryProfiler::SMemTagTreeView::GetMemTagTable

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemTagTreeView.h, строка 136 · function

```
TSharedPtr<FMemTagTable> UE::Insights::MemoryProfiler::SMemTagTreeView::GetMemTagTable()
```

AST · строки 136–139

```
138 Возвращает StaticCastSharedPtr<FMemTagTable>(GetTable())
```

<a id="sym-975111"></a>

## UE::Insights::MemoryProfiler::SMemTagTreeView::GetMemTagTable

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemTagTreeView.h, строка 141 · function

```
TSharedPtr<const FMemTagTable> UE::Insights::MemoryProfiler::SMemTagTreeView::GetMemTagTable() const
```

AST · строки 141–144

```
143 Возвращает StaticCastSharedPtr<const FMemTagTable>(GetTable())
```

<a id="sym-975112"></a>

## UE::Insights::MemoryProfiler::SMemTagTreeView::Reset

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemTagTreeView.h, строка 146 · prototype

```
void UE::Insights::MemoryProfiler::SMemTagTreeView::Reset()
```

[Разбор связанной реализации](symbols-0976.md#sym-975021)

<a id="sym-975113"></a>

## UE::Insights::MemoryProfiler::SMemTagTreeView::Tick

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemTagTreeView.h, строка 155 · prototype

```
void UE::Insights::MemoryProfiler::SMemTagTreeView::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-0976.md#sym-975022)

Комментарий исходника

```
Ticks this widget.  Override in derived classes, but always call the parent implementation.

@param  AllottedGeometry The space allotted for this widget
@param  InCurrentTime  Current absolute real time
@param  InDeltaTime  Real time passed since last tick
```

<a id="sym-975114"></a>

## UE::Insights::MemoryProfiler::SMemTagTreeView::RebuildTree

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemTagTreeView.h, строка 161 · prototype

```
void UE::Insights::MemoryProfiler::SMemTagTreeView::RebuildTree(bool bResync)
```

[Разбор связанной реализации](symbols-0976.md#sym-975023)

Комментарий исходника

```
Rebuilds the tree (if necessary).
@param bResync - If true, it forces a resync with list of LLM tags from Analysis, even if the list did not changed since last sync.
```

<a id="sym-975115"></a>

## UE::Insights::MemoryProfiler::SMemTagTreeView::CheckIfShouldUpdateStats

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemTagTreeView.h, строка 163 · prototype

```
bool UE::Insights::MemoryProfiler::SMemTagTreeView::CheckIfShouldUpdateStats() const
```

[Разбор связанной реализации](symbols-0976.md#sym-975026)

<a id="sym-975116"></a>

## UE::Insights::MemoryProfiler::SMemTagTreeView::UpdateStats

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemTagTreeView.h, строка 164 · prototype

```
void UE::Insights::MemoryProfiler::SMemTagTreeView::UpdateStats()
```

[Разбор связанной реализации](symbols-0976.md#sym-975027)

<a id="sym-975117"></a>

## UE::Insights::MemoryProfiler::SMemTagTreeView::GetMemTagNode

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemTagTreeView.h, строка 168 · function

```
TSharedPtr<FMemTagNode> UE::Insights::MemoryProfiler::SMemTagTreeView::GetMemTagNode(FMemoryTagId MemTagId) const
```

Возвращает результат MemTagNodesIdMap.FindRef с аргументами MemTagId. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 168–171

```
170 Возвращает MemTagNodesIdMap.FindRef(MemTagId)
```

<a id="sym-975118"></a>

## UE::Insights::MemoryProfiler::SMemTagTreeView::SelectMemTagNode

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemTagTreeView.h, строка 172 · prototype

```
void UE::Insights::MemoryProfiler::SMemTagTreeView::SelectMemTagNode(FMemoryTagId MemTagId)
```

[Разбор связанной реализации](symbols-0976.md#sym-975039)

<a id="sym-975119"></a>

## UE::Insights::MemoryProfiler::SMemTagTreeView::GetBudget

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemTagTreeView.h, строка 176 · function

```
TSharedPtr<FMemTagBudget> UE::Insights::MemoryProfiler::SMemTagTreeView::GetBudget() const
```

AST · строки 176–176

```
176 Возвращает CurrentBudget
```

<a id="sym-975120"></a>

## UE::Insights::MemoryProfiler::SMemTagTreeView::GetBudgetGrouping

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemTagTreeView.h, строка 177 · prototype

```
void UE::Insights::MemoryProfiler::SMemTagTreeView::GetBudgetGrouping(const FMemTagBudgetGrouping * & OutGrouping,const FMemTagBudgetGrouping * & OutGroupingOverride) const
```

[Разбор связанной реализации](symbols-0976.md#sym-975078)

<a id="sym-975121"></a>

## UE::Insights::MemoryProfiler::SMemTagTreeView::GetTagSet

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemTagTreeView.h, строка 179 · function

```
FMemoryTagSetId UE::Insights::MemoryProfiler::SMemTagTreeView::GetTagSet() const
```

AST · строки 179–179

```
179 Возвращает TagSetFilter
```

<a id="sym-975122"></a>

## UE::Insights::MemoryProfiler::SMemTagTreeView::IsSystemsTagSet

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemTagTreeView.h, строка 180 · function

```
bool UE::Insights::MemoryProfiler::SMemTagTreeView::IsSystemsTagSet() const
```

Результат определяет оператор == для левого операнда TagSetFilter и правого операнда SystemsTagSet.

AST · строки 180–180

```
180 Возвращает TagSetFilter == SystemsTagSet
```

<a id="sym-975123"></a>

## UE::Insights::MemoryProfiler::SMemTagTreeView::IsAssetsTagSet

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemTagTreeView.h, строка 181 · function

```
bool UE::Insights::MemoryProfiler::SMemTagTreeView::IsAssetsTagSet() const
```

Результат определяет оператор == для левого операнда TagSetFilter и правого операнда AssetsTagSet.

AST · строки 181–181

```
181 Возвращает TagSetFilter == AssetsTagSet
```

<a id="sym-975124"></a>

## UE::Insights::MemoryProfiler::SMemTagTreeView::IsAssetClassesTagSet

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemTagTreeView.h, строка 182 · function

```
bool UE::Insights::MemoryProfiler::SMemTagTreeView::IsAssetClassesTagSet() const
```

Результат определяет оператор == для левого операнда TagSetFilter и правого операнда AssetClassesTagSet.

AST · строки 182–182

```
182 Возвращает TagSetFilter == AssetClassesTagSet
```

<a id="sym-975125"></a>

## UE::Insights::MemoryProfiler::SMemTagTreeView::GetTagSetFilterBudgetCachedName

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemTagTreeView.h, строка 185 · prototype

```
const TCHAR * UE::Insights::MemoryProfiler::SMemTagTreeView::GetTagSetFilterBudgetCachedName() const
```

[Разбор связанной реализации](symbols-0976.md#sym-975075)

<a id="sym-975126"></a>

## UE::Insights::MemoryProfiler::SMemTagTreeView::GetSelectedBudgetPlatformCachedName

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemTagTreeView.h, строка 186 · prototype

```
const TCHAR * UE::Insights::MemoryProfiler::SMemTagTreeView::GetSelectedBudgetPlatformCachedName() const
```

[Разбор связанной реализации](symbols-0976.md#sym-975076)

<a id="sym-975127"></a>

## UE::Insights::MemoryProfiler::SMemTagTreeView::GetSelectedBudgetMode

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemTagTreeView.h, строка 187 · prototype

```
const FMemTagBudgetMode * UE::Insights::MemoryProfiler::SMemTagTreeView::GetSelectedBudgetMode() const
```

[Разбор связанной реализации](symbols-0976.md#sym-975077)

<a id="sym-975128"></a>

## UE::Insights::MemoryProfiler::SMemTagTreeView::InternalCreateGroupings

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemTagTreeView.h, строка 189 · prototype

```
void UE::Insights::MemoryProfiler::SMemTagTreeView::InternalCreateGroupings()
```

[Разбор связанной реализации](symbols-0976.md#sym-975017)

<a id="sym-975129"></a>

## UE::Insights::MemoryProfiler::SMemTagTreeView::ExtendMenu

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemTagTreeView.h, строка 191 · prototype

```
void UE::Insights::MemoryProfiler::SMemTagTreeView::ExtendMenu(TSharedRef<FExtender> Extender)
```

[Разбор связанной реализации](symbols-0976.md#sym-975032)

<a id="sym-975130"></a>

## UE::Insights::MemoryProfiler::SMemTagTreeView::HasCustomNodeFilter

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemTagTreeView.h, строка 193 · prototype

```
bool UE::Insights::MemoryProfiler::SMemTagTreeView::HasCustomNodeFilter() const
```

[Разбор связанной реализации](symbols-0976.md#sym-975037)

<a id="sym-975131"></a>

## UE::Insights::MemoryProfiler::SMemTagTreeView::FilterNodeCustom

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemTagTreeView.h, строка 194 · prototype

```
bool UE::Insights::MemoryProfiler::SMemTagTreeView::FilterNodeCustom(const FTableTreeNode & InNode) const
```

[Разбор связанной реализации](symbols-0976.md#sym-975038)

<a id="sym-975132"></a>

## UE::Insights::MemoryProfiler::SMemTagTreeView::TreeView_OnMouseButtonDoubleClick

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemTagTreeView.h, строка 196 · prototype

```
void UE::Insights::MemoryProfiler::SMemTagTreeView::TreeView_OnMouseButtonDoubleClick(FTableTreeNodePtr NodePtr)
```

[Разбор связанной реализации](symbols-0976.md#sym-975016)

<a id="sym-975133"></a>

## UE::Insights::MemoryProfiler::SMemTagTreeView::TreeView_OnSelectionChanged

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemTagTreeView.h, строка 197 · prototype

```
void UE::Insights::MemoryProfiler::SMemTagTreeView::TreeView_OnSelectionChanged(FTableTreeNodePtr SelectedItem,ESelectInfo::Type SelectInfo)
```

[Разбор связанной реализации](symbols-0976.md#sym-975015)

<a id="sym-975134"></a>

## UE::Insights::MemoryProfiler::SMemTagTreeView::ConstructTopSettings

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemTagTreeView.h, строка 200 · prototype

```
TSharedPtr<SWidget> UE::Insights::MemoryProfiler::SMemTagTreeView::ConstructTopSettings()
```

Реализация для этой записи пока не установлена.

<a id="sym-975135"></a>

## UE::Insights::MemoryProfiler::SMemTagTreeView::ConstructTagSetAndViewPreset

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemTagTreeView.h, строка 201 · prototype

```
TSharedPtr<SWidget> UE::Insights::MemoryProfiler::SMemTagTreeView::ConstructTagSetAndViewPreset()
```

Реализация для этой записи пока не установлена.

<a id="sym-975136"></a>

## UE::Insights::MemoryProfiler::SMemTagTreeView::ConstructHideAllButton

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemTagTreeView.h, строка 202 · prototype

```
TSharedRef<SButton> UE::Insights::MemoryProfiler::SMemTagTreeView::ConstructHideAllButton()
```

Реализация для этой записи пока не установлена.

<a id="sym-975137"></a>

## UE::Insights::MemoryProfiler::SMemTagTreeView::ConstructShowSelectedButton

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemTagTreeView.h, строка 203 · prototype

```
TSharedRef<SButton> UE::Insights::MemoryProfiler::SMemTagTreeView::ConstructShowSelectedButton()
```

Реализация для этой записи пока не установлена.

<a id="sym-975138"></a>

## UE::Insights::MemoryProfiler::SMemTagTreeView::ConstructTrackHeightControls

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemTagTreeView.h, строка 204 · prototype

```
TSharedRef<SWidget> UE::Insights::MemoryProfiler::SMemTagTreeView::ConstructTrackHeightControls()
```

Реализация для этой записи пока не установлена.

<a id="sym-975139"></a>

## UE::Insights::MemoryProfiler::SMemTagTreeView::ConstructBudgetSettings

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemTagTreeView.h, строка 205 · prototype

```
TSharedRef<SWidget> UE::Insights::MemoryProfiler::SMemTagTreeView::ConstructBudgetSettings()
```

Реализация для этой записи пока не установлена.

<a id="sym-975140"></a>

## UE::Insights::MemoryProfiler::SMemTagTreeView::ConstructTimeMarkers

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemTagTreeView.h, строка 206 · prototype

```
TSharedPtr<SWidget> UE::Insights::MemoryProfiler::SMemTagTreeView::ConstructTimeMarkers()
```

Реализация для этой записи пока не установлена.

<a id="sym-975141"></a>

## UE::Insights::MemoryProfiler::SMemTagTreeView::ConstructTimeMarkerA

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemTagTreeView.h, строка 207 · prototype

```
TSharedPtr<SWidget> UE::Insights::MemoryProfiler::SMemTagTreeView::ConstructTimeMarkerA()
```

Реализация для этой записи пока не установлена.

<a id="sym-975142"></a>

## UE::Insights::MemoryProfiler::SMemTagTreeView::ConstructTimeMarkerB

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemTagTreeView.h, строка 208 · prototype

```
TSharedPtr<SWidget> UE::Insights::MemoryProfiler::SMemTagTreeView::ConstructTimeMarkerB()
```

Реализация для этой записи пока не установлена.

<a id="sym-975143"></a>

## UE::Insights::MemoryProfiler::SMemTagTreeView::UpdateSelectionStatsText

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemTagTreeView.h, строка 210 · prototype

```
void UE::Insights::MemoryProfiler::SMemTagTreeView::UpdateSelectionStatsText()
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 74](symbols-0975.md#sym-974976) · [строка 907](symbols-0976.md#sym-975015) · [строка 1430](symbols-0976.md#sym-975028)

<a id="sym-975144"></a>

## UE::Insights::MemoryProfiler::SMemTagTreeView::GetNumSelectedTagsText

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemTagTreeView.h, строка 211 · function

```
FText UE::Insights::MemoryProfiler::SMemTagTreeView::GetNumSelectedTagsText() const
```

AST · строки 211–211

```
211 Возвращает NumSelectedTagsText
```

<a id="sym-975145"></a>

## UE::Insights::MemoryProfiler::SMemTagTreeView::GetSelectedTagsText

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemTagTreeView.h, строка 212 · function

```
FText UE::Insights::MemoryProfiler::SMemTagTreeView::GetSelectedTagsText() const
```

AST · строки 212–212

```
212 Возвращает SelectedTagsText
```

<a id="sym-975146"></a>

## UE::Insights::MemoryProfiler::SMemTagTreeView::GetSelectionSizeAText

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemTagTreeView.h, строка 213 · function

```
FText UE::Insights::MemoryProfiler::SMemTagTreeView::GetSelectionSizeAText() const
```

AST · строки 213–213

```
213 Возвращает SelectionSizeAText
```

<a id="sym-975147"></a>

## UE::Insights::MemoryProfiler::SMemTagTreeView::GetSelectionSizeBText

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemTagTreeView.h, строка 214 · function

```
FText UE::Insights::MemoryProfiler::SMemTagTreeView::GetSelectionSizeBText() const
```

AST · строки 214–214

```
214 Возвращает SelectionSizeBText
```

<a id="sym-975148"></a>

## UE::Insights::MemoryProfiler::SMemTagTreeView::GetSelectionDiffText

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemTagTreeView.h, строка 215 · function

```
FText UE::Insights::MemoryProfiler::SMemTagTreeView::GetSelectionDiffText() const
```

AST · строки 215–215

```
215 Возвращает SelectionDiffText
```

<a id="sym-975149"></a>

## UE::Insights::MemoryProfiler::SMemTagTreeView::InitAvailableViewPresets

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemTagTreeView.h, строка 217 · prototype

```
void UE::Insights::MemoryProfiler::SMemTagTreeView::InitAvailableViewPresets()
```

[Разбор связанной реализации](symbols-0976.md#sym-975020)

<a id="sym-975150"></a>

## UE::Insights::MemoryProfiler::SMemTagTreeView::UpdateStatsInternal

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemTagTreeView.h, строка 219 · prototype

```
void UE::Insights::MemoryProfiler::SMemTagTreeView::UpdateStatsInternal()
```

[Разбор связанной реализации](symbols-0976.md#sym-975028)

<a id="sym-975151"></a>

## UE::Insights::MemoryProfiler::SMemTagTreeView::ExtendMenuBeforeMisc

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemTagTreeView.h, строка 224 · prototype

```
void UE::Insights::MemoryProfiler::SMemTagTreeView::ExtendMenuBeforeMisc(FMenuBuilder & MenuBuilder)
```

[Разбор связанной реализации](symbols-0976.md#sym-975033)

<a id="sym-975152"></a>

## UE::Insights::MemoryProfiler::SMemTagTreeView::ExtendMenuCreateGraphTracks

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemTagTreeView.h, строка 225 · prototype

```
void UE::Insights::MemoryProfiler::SMemTagTreeView::ExtendMenuCreateGraphTracks(FMenuBuilder & MenuBuilder)
```

[Разбор связанной реализации](symbols-0976.md#sym-975034)

<a id="sym-975153"></a>

## UE::Insights::MemoryProfiler::SMemTagTreeView::ExtendMenuRemoveGraphTracks

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemTagTreeView.h, строка 226 · prototype

```
void UE::Insights::MemoryProfiler::SMemTagTreeView::ExtendMenuRemoveGraphTracks(FMenuBuilder & MenuBuilder)
```

[Разбор связанной реализации](symbols-0976.md#sym-975035)

<a id="sym-975154"></a>

## UE::Insights::MemoryProfiler::SMemTagTreeView::ExtendMenuAfterMisc

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemTagTreeView.h, строка 227 · prototype

```
void UE::Insights::MemoryProfiler::SMemTagTreeView::ExtendMenuAfterMisc(FMenuBuilder & MenuBuilder)
```

[Разбор связанной реализации](symbols-0976.md#sym-975036)

<a id="sym-975155"></a>

## UE::Insights::MemoryProfiler::SMemTagTreeView::MakeTrackersMenu

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemTagTreeView.h, строка 232 · prototype

```
TSharedRef<SWidget> UE::Insights::MemoryProfiler::SMemTagTreeView::MakeTrackersMenu()
```

Реализация для этой записи пока не установлена.

<a id="sym-975156"></a>

## UE::Insights::MemoryProfiler::SMemTagTreeView::CreateTrackersMenuSection

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemTagTreeView.h, строка 233 · prototype

```
void UE::Insights::MemoryProfiler::SMemTagTreeView::CreateTrackersMenuSection(FMenuBuilder & MenuBuilder)
```

[Разбор связанной реализации](symbols-0975.md#sym-974997)

<a id="sym-975157"></a>

## UE::Insights::MemoryProfiler::SMemTagTreeView::ToggleTracker

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemTagTreeView.h, строка 235 · prototype

```
void UE::Insights::MemoryProfiler::SMemTagTreeView::ToggleTracker(FMemoryTrackerId InTrackerId)
```

[Разбор связанной реализации](symbols-0975.md#sym-974998)

<a id="sym-975158"></a>

## UE::Insights::MemoryProfiler::SMemTagTreeView::IsTrackerChecked

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemTagTreeView.h, строка 236 · prototype

```
bool UE::Insights::MemoryProfiler::SMemTagTreeView::IsTrackerChecked(FMemoryTrackerId InTrackerId) const
```

[Разбор связанной реализации](symbols-0975.md#sym-974999)

<a id="sym-975159"></a>

## UE::Insights::MemoryProfiler::SMemTagTreeView::UpdateAvailableTagSets

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemTagTreeView.h, строка 241 · prototype

```
void UE::Insights::MemoryProfiler::SMemTagTreeView::UpdateAvailableTagSets()
```

[Разбор связанной реализации](symbols-0975.md#sym-974984)

<a id="sym-975160"></a>

## UE::Insights::MemoryProfiler::SMemTagTreeView::TagSet_OnSelectionChanged

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemTagTreeView.h, строка 242 · prototype

```
void UE::Insights::MemoryProfiler::SMemTagTreeView::TagSet_OnSelectionChanged(TSharedPtr<FMemoryTagSetId> NewTagSet,ESelectInfo::Type SelectInfo)
```

[Разбор связанной реализации](symbols-0975.md#sym-975000)

<a id="sym-975161"></a>

## UE::Insights::MemoryProfiler::SMemTagTreeView::TagSet_OnGenerateWidget

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemTagTreeView.h, строка 243 · prototype

```
TSharedRef<SWidget> UE::Insights::MemoryProfiler::SMemTagTreeView::TagSet_OnGenerateWidget(TSharedPtr<FMemoryTagSetId> InTagSet) const
```

[Разбор связанной реализации](symbols-0976.md#sym-975001)

<a id="sym-975162"></a>

## UE::Insights::MemoryProfiler::SMemTagTreeView::TagSet_GetSelectedText

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemTagTreeView.h, строка 244 · prototype

```
FText UE::Insights::MemoryProfiler::SMemTagTreeView::TagSet_GetSelectedText() const
```

[Разбор связанной реализации](symbols-0976.md#sym-975002)

<a id="sym-975163"></a>

## UE::Insights::MemoryProfiler::SMemTagTreeView::CanLoadReportXML

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemTagTreeView.h, строка 249 · prototype

```
bool UE::Insights::MemoryProfiler::SMemTagTreeView::CanLoadReportXML() const
```

[Разбор связанной реализации](symbols-0976.md#sym-975040)

<a id="sym-975164"></a>

## UE::Insights::MemoryProfiler::SMemTagTreeView::LoadReportXML

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemTagTreeView.h, строка 250 · prototype

```
void UE::Insights::MemoryProfiler::SMemTagTreeView::LoadReportXML()
```

[Разбор связанной реализации](symbols-0976.md#sym-975041)

<a id="sym-975165"></a>

## UE::Insights::MemoryProfiler::SMemTagTreeView::ShowSelectedTracks_OnClicked

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemTagTreeView.h, строка 252 · prototype

```
FReply UE::Insights::MemoryProfiler::SMemTagTreeView::ShowSelectedTracks_OnClicked()
```

[Разбор связанной реализации](symbols-0976.md#sym-975042)

<a id="sym-975166"></a>

## UE::Insights::MemoryProfiler::SMemTagTreeView::HideAllTracks_OnClicked

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemTagTreeView.h, строка 253 · prototype

```
FReply UE::Insights::MemoryProfiler::SMemTagTreeView::HideAllTracks_OnClicked()
```

[Разбор связанной реализации](symbols-0976.md#sym-975043)

<a id="sym-975167"></a>

## UE::Insights::MemoryProfiler::SMemTagTreeView::TryCreateGraphTrackForNode

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemTagTreeView.h, строка 255 · prototype

```
void UE::Insights::MemoryProfiler::SMemTagTreeView::TryCreateGraphTrackForNode(FMemorySharedState & SharedState,const FBaseTreeNode & Node) const
```

[Разбор связанной реализации](symbols-0976.md#sym-975044)

<a id="sym-975168"></a>

## UE::Insights::MemoryProfiler::SMemTagTreeView::TryRemoveGraphTrackForNode

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemTagTreeView.h, строка 256 · prototype

```
void UE::Insights::MemoryProfiler::SMemTagTreeView::TryRemoveGraphTrackForNode(FMemorySharedState & SharedState,const FBaseTreeNode & Node) const
```

[Разбор связанной реализации](symbols-0976.md#sym-975045)

<a id="sym-975169"></a>

## UE::Insights::MemoryProfiler::SMemTagTreeView::CanCreateGraphTracksForSelectedMemTags

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemTagTreeView.h, строка 259 · prototype

```
bool UE::Insights::MemoryProfiler::SMemTagTreeView::CanCreateGraphTracksForSelectedMemTags() const
```

[Разбор связанной реализации](symbols-0976.md#sym-975046)

Комментарий исходника

```
Create memory graph tracks for the selected LLM tags
```

<a id="sym-975170"></a>

## UE::Insights::MemoryProfiler::SMemTagTreeView::CreateGraphTracksForSelectedMemTags

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemTagTreeView.h, строка 260 · prototype

```
void UE::Insights::MemoryProfiler::SMemTagTreeView::CreateGraphTracksForSelectedMemTags()
```

[Разбор связанной реализации](symbols-0976.md#sym-975047)

<a id="sym-975171"></a>

## UE::Insights::MemoryProfiler::SMemTagTreeView::CanCreateGraphTracksForVisibleMemTags

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemTagTreeView.h, строка 263 · prototype

```
bool UE::Insights::MemoryProfiler::SMemTagTreeView::CanCreateGraphTracksForVisibleMemTags() const
```

[Разбор связанной реализации](symbols-0976.md#sym-975048)

Комментарий исходника

```
Create memory graph tracks for the visible LLM tags
```

<a id="sym-975172"></a>

## UE::Insights::MemoryProfiler::SMemTagTreeView::CreateGraphTracksForVisibleMemTags

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemTagTreeView.h, строка 264 · prototype

```
void UE::Insights::MemoryProfiler::SMemTagTreeView::CreateGraphTracksForVisibleMemTags()
```

[Разбор связанной реализации](symbols-0976.md#sym-975049)

<a id="sym-975173"></a>

## UE::Insights::MemoryProfiler::SMemTagTreeView::CreateGraphTracksRec

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemTagTreeView.h, строка 265 · prototype

```
void UE::Insights::MemoryProfiler::SMemTagTreeView::CreateGraphTracksRec(FMemorySharedState & SharedState,const FBaseTreeNode & Node)
```

[Разбор связанной реализации](symbols-0976.md#sym-975050)

<a id="sym-975174"></a>

## UE::Insights::MemoryProfiler::SMemTagTreeView::CanCreateAllGraphTracks

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemTagTreeView.h, строка 268 · prototype

```
bool UE::Insights::MemoryProfiler::SMemTagTreeView::CanCreateAllGraphTracks() const
```

[Разбор связанной реализации](symbols-0976.md#sym-975051)

Комментарий исходника

```
Create all memory graph tracks
```

<a id="sym-975175"></a>

## UE::Insights::MemoryProfiler::SMemTagTreeView::CreateAllGraphTracks

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemTagTreeView.h, строка 269 · prototype

```
void UE::Insights::MemoryProfiler::SMemTagTreeView::CreateAllGraphTracks()
```

[Разбор связанной реализации](symbols-0976.md#sym-975052)

<a id="sym-975176"></a>

## UE::Insights::MemoryProfiler::SMemTagTreeView::CanRemoveGraphTracksForSelectedMemTags

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemTagTreeView.h, строка 272 · prototype

```
bool UE::Insights::MemoryProfiler::SMemTagTreeView::CanRemoveGraphTracksForSelectedMemTags() const
```

[Разбор связанной реализации](symbols-0976.md#sym-975053)

Комментарий исходника

```
Remove memory graph tracks for the selected LLM tags
```

<a id="sym-975177"></a>

## UE::Insights::MemoryProfiler::SMemTagTreeView::RemoveGraphTracksForSelectedMemTags

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemTagTreeView.h, строка 273 · prototype

```
void UE::Insights::MemoryProfiler::SMemTagTreeView::RemoveGraphTracksForSelectedMemTags()
```

[Разбор связанной реализации](symbols-0976.md#sym-975054)

<a id="sym-975178"></a>

## UE::Insights::MemoryProfiler::SMemTagTreeView::CanRemoveAllGraphTracks

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemTagTreeView.h, строка 276 · prototype

```
bool UE::Insights::MemoryProfiler::SMemTagTreeView::CanRemoveAllGraphTracks() const
```

[Разбор связанной реализации](symbols-0976.md#sym-975055)

Комментарий исходника

```
Remove all memory graph tracks
```

<a id="sym-975179"></a>

## UE::Insights::MemoryProfiler::SMemTagTreeView::RemoveAllGraphTracks

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemTagTreeView.h, строка 277 · prototype

```
void UE::Insights::MemoryProfiler::SMemTagTreeView::RemoveAllGraphTracks()
```

[Разбор связанной реализации](symbols-0976.md#sym-975056)

<a id="sym-975180"></a>

## UE::Insights::MemoryProfiler::SMemTagTreeView::CanGenerateColorForSelectedMemTags

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemTagTreeView.h, строка 280 · prototype

```
bool UE::Insights::MemoryProfiler::SMemTagTreeView::CanGenerateColorForSelectedMemTags() const
```

[Разбор связанной реализации](symbols-0976.md#sym-975057)

Комментарий исходника

```
Generate new color for the selected LLM tags
```

<a id="sym-975181"></a>

## UE::Insights::MemoryProfiler::SMemTagTreeView::GenerateColorForSelectedMemTags

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemTagTreeView.h, строка 281 · prototype

```
void UE::Insights::MemoryProfiler::SMemTagTreeView::GenerateColorForSelectedMemTags() const
```

[Разбор связанной реализации](symbols-0976.md#sym-975058)

<a id="sym-975182"></a>

## UE::Insights::MemoryProfiler::SMemTagTreeView::CanEditColorForSelectedMemTags

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemTagTreeView.h, строка 284 · prototype

```
bool UE::Insights::MemoryProfiler::SMemTagTreeView::CanEditColorForSelectedMemTags() const
```

[Разбор связанной реализации](symbols-0976.md#sym-975061)

Комментарий исходника

```
Edit color for the selected LLM tags
```

<a id="sym-975183"></a>

## UE::Insights::MemoryProfiler::SMemTagTreeView::EditColorForSelectedMemTags

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemTagTreeView.h, строка 285 · prototype

```
void UE::Insights::MemoryProfiler::SMemTagTreeView::EditColorForSelectedMemTags()
```

[Разбор связанной реализации](symbols-0976.md#sym-975062)

<a id="sym-975184"></a>

## UE::Insights::MemoryProfiler::SMemTagTreeView::SetColorToNode

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemTagTreeView.h, строка 287 · prototype

```
void UE::Insights::MemoryProfiler::SMemTagTreeView::SetColorToNode(FMemTagNode & MemTagNode,FLinearColor CustomColor) const
```

[Разбор связанной реализации](symbols-0976.md#sym-975059)

<a id="sym-975185"></a>

## UE::Insights::MemoryProfiler::SMemTagTreeView::SetRandomColorToNode

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemTagTreeView.h, строка 288 · prototype

```
void UE::Insights::MemoryProfiler::SMemTagTreeView::SetRandomColorToNode(FMemTagNode & MemTagNode) const
```

[Разбор связанной реализации](symbols-0976.md#sym-975060)

<a id="sym-975186"></a>

## UE::Insights::MemoryProfiler::SMemTagTreeView::GetEditableColor

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemTagTreeView.h, строка 289 · prototype

```
FLinearColor UE::Insights::MemoryProfiler::SMemTagTreeView::GetEditableColor() const
```

[Разбор связанной реализации](symbols-0976.md#sym-975063)

<a id="sym-975187"></a>

## UE::Insights::MemoryProfiler::SMemTagTreeView::SetEditableColor

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemTagTreeView.h, строка 290 · prototype

```
void UE::Insights::MemoryProfiler::SMemTagTreeView::SetEditableColor(FLinearColor NewColor)
```

[Разбор связанной реализации](symbols-0976.md#sym-975064)

<a id="sym-975188"></a>

## UE::Insights::MemoryProfiler::SMemTagTreeView::ColorPickerCancelled

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemTagTreeView.h, строка 291 · prototype

```
void UE::Insights::MemoryProfiler::SMemTagTreeView::ColorPickerCancelled(FLinearColor OriginalColor)
```

[Разбор связанной реализации](symbols-0976.md#sym-975065)

<a id="sym-975189"></a>

## UE::Insights::MemoryProfiler::SMemTagTreeView::MakeBudgetSettingsMenu

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemTagTreeView.h, строка 296 · prototype

```
TSharedRef<SWidget> UE::Insights::MemoryProfiler::SMemTagTreeView::MakeBudgetSettingsMenu()
```

[Разбор связанной реализации](symbols-0976.md#sym-975066)

<a id="sym-975190"></a>

## UE::Insights::MemoryProfiler::SMemTagTreeView::OpenBudgetFile

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemTagTreeView.h, строка 298 · prototype

```
TSharedPtr<FMemTagBudgetFileDesc> UE::Insights::MemoryProfiler::SMemTagTreeView::OpenBudgetFile()
```

[Разбор связанной реализации](symbols-0976.md#sym-975068)

<a id="sym-975191"></a>

## UE::Insights::MemoryProfiler::SMemTagTreeView::OpenAndSelectBudgetFile

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemTagTreeView.h, строка 300 · prototype

```
void UE::Insights::MemoryProfiler::SMemTagTreeView::OpenAndSelectBudgetFile()
```

[Разбор связанной реализации](symbols-0976.md#sym-975067)

<a id="sym-975192"></a>

## UE::Insights::MemoryProfiler::SMemTagTreeView::SelectBudgetFile

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemTagTreeView.h, строка 301 · prototype

```
void UE::Insights::MemoryProfiler::SMemTagTreeView::SelectBudgetFile(TSharedPtr<FMemTagBudgetFileDesc> InBudgetFile)
```

[Разбор связанной реализации](symbols-0976.md#sym-975069)

<a id="sym-975193"></a>

## UE::Insights::MemoryProfiler::SMemTagTreeView::IsBudgetFileSelected

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemTagTreeView.h, строка 302 · prototype

```
bool UE::Insights::MemoryProfiler::SMemTagTreeView::IsBudgetFileSelected(TSharedPtr<FMemTagBudgetFileDesc> InBudgetFile) const
```

[Разбор связанной реализации](symbols-0976.md#sym-975070)

<a id="sym-975194"></a>

## UE::Insights::MemoryProfiler::SMemTagTreeView::SelectBudgetMode

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemTagTreeView.h, строка 303 · prototype

```
void UE::Insights::MemoryProfiler::SMemTagTreeView::SelectBudgetMode(TSharedPtr<FMemTagBudgetModeDesc> InBudgetMode)
```

[Разбор связанной реализации](symbols-0976.md#sym-975071)

<a id="sym-975195"></a>

## UE::Insights::MemoryProfiler::SMemTagTreeView::IsBudgetModeSelected

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemTagTreeView.h, строка 304 · prototype

```
bool UE::Insights::MemoryProfiler::SMemTagTreeView::IsBudgetModeSelected(TSharedPtr<FMemTagBudgetModeDesc> InBudgetMode) const
```

[Разбор связанной реализации](symbols-0976.md#sym-975072)

<a id="sym-975196"></a>

## UE::Insights::MemoryProfiler::SMemTagTreeView::SelectBudgetPlatform

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemTagTreeView.h, строка 305 · prototype

```
void UE::Insights::MemoryProfiler::SMemTagTreeView::SelectBudgetPlatform(TSharedPtr<FMemTagBudgetPlatformDesc> InBudgetPlatform)
```

[Разбор связанной реализации](symbols-0976.md#sym-975073)

<a id="sym-975197"></a>

## UE::Insights::MemoryProfiler::SMemTagTreeView::IsBudgetPlatformSelected

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemTagTreeView.h, строка 306 · prototype

```
bool UE::Insights::MemoryProfiler::SMemTagTreeView::IsBudgetPlatformSelected(TSharedPtr<FMemTagBudgetPlatformDesc> InBudgetPlatform) const
```

[Разбор связанной реализации](symbols-0976.md#sym-975074)

<a id="sym-975198"></a>

## UE::Insights::MemoryProfiler::SMemTagTreeView::InitBudgetOptions

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemTagTreeView.h, строка 308 · prototype

```
void UE::Insights::MemoryProfiler::SMemTagTreeView::InitBudgetOptions()
```

[Разбор связанной реализации](symbols-0976.md#sym-975079)

<a id="sym-975199"></a>

## UE::Insights::MemoryProfiler::SMemTagTreeView::OnBudgetChanged

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemTagTreeView.h, строка 309 · prototype

```
void UE::Insights::MemoryProfiler::SMemTagTreeView::OnBudgetChanged()
```

[Разбор связанной реализации](symbols-0976.md#sym-975080)

<a id="sym-975200"></a>

## UE::Insights::MemoryProfiler::SMemTagTreeView::ApplyBudgetToNodes

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemTagTreeView.h, строка 310 · prototype

```
void UE::Insights::MemoryProfiler::SMemTagTreeView::ApplyBudgetToNodes()
```

[Разбор связанной реализации](symbols-0976.md#sym-975083)

<a id="sym-975201"></a>

## UE::Insights::MemoryProfiler::SMemTagTreeView::UpdateBudgetGroupsRec

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemTagTreeView.h, строка 311 · prototype

```
void UE::Insights::MemoryProfiler::SMemTagTreeView::UpdateBudgetGroupsRec(const FMemTagBudgetGrouping * BudgetGrouping,const FMemTagBudgetGrouping * BudgetGroupingOverride,const FBaseTreeNodePtr & GroupPtr)
```

[Разбор связанной реализации](symbols-0976.md#sym-975084)

<a id="sym-975202"></a>

## UE::Insights::MemoryProfiler::SMemTagTreeView::ResetBudgetForAllNodes

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemTagTreeView.h, строка 312 · prototype

```
void UE::Insights::MemoryProfiler::SMemTagTreeView::ResetBudgetForAllNodes()
```

[Разбор связанной реализации](symbols-0976.md#sym-975085)

<a id="sym-975203"></a>

## UE::Insights::MemoryProfiler::SMemTagTreeView::ResetBudgetGroupsRec

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemTagTreeView.h, строка 313 · prototype

```
void UE::Insights::MemoryProfiler::SMemTagTreeView::ResetBudgetGroupsRec(const FBaseTreeNodePtr & GroupPtr)
```

[Разбор связанной реализации](symbols-0976.md#sym-975086)

<a id="sym-975204"></a>

## UE::Insights::MemoryProfiler::SMemTagTreeView::UpdateHighThreshold

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemTagTreeView.h, строка 314 · prototype

```
void UE::Insights::MemoryProfiler::SMemTagTreeView::UpdateHighThreshold(const FMemTagNode & MemTagNode,FMemorySharedState & SharedState)
```

[Разбор связанной реализации](symbols-0976.md#sym-975087)

<a id="sym-975205"></a>

## UE::Insights::MemoryProfiler::SMemTagTreeView::UpdateHighThreshold

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemTagTreeView.h, строка 315 · prototype

```
void UE::Insights::MemoryProfiler::SMemTagTreeView::UpdateHighThreshold(const FMemTagNode & MemTagNode,FMemoryGraphTrack & GraphTrack)
```

[Разбор связанной реализации](symbols-0976.md#sym-975088)

<a id="sym-975206"></a>

## UE::Insights::MemoryProfiler::SMemoryProfilerToolbar::SMemoryProfilerToolbar

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemoryProfilerToolbar.cpp, строка 24 · function

```
UE::Insights::MemoryProfiler::SMemoryProfilerToolbar::SMemoryProfilerToolbar()
```

AST · строки 24–26

```
25 Пустое тело функции.
```

<a id="sym-975207"></a>

## UE::Insights::MemoryProfiler::SMemoryProfilerToolbar::~SMemoryProfilerToolbar

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemoryProfilerToolbar.cpp, строка 30 · function

```
UE::Insights::MemoryProfiler::SMemoryProfilerToolbar::~SMemoryProfilerToolbar()
```

AST · строки 30–32

```
31 Пустое тело функции.
```

<a id="sym-975208"></a>

## UE::Insights::MemoryProfiler::SMemoryProfilerToolbar::Construct

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemoryProfilerToolbar.cpp, строка 36 · function

```
void UE::Insights::MemoryProfiler::SMemoryProfilerToolbar::Construct(const FArguments & InArgs,const FInsightsMajorTabConfig & Config)
```

AST · строки 36–126

```
38 Операция — struct Local { static void FillViewToolbar(FToolBarBuilder& ToolbarBuilder, const FArguments &InArgs, const FInsightsMajorTabConfig& Config) { ToolbarBuilder.BeginSection("View"); { if (Config.ShouldRegisterMinorTab(FMemoryProfilerTabs::TimingViewID)) { ToolbarBuilder.AddToolBarButton(FMemoryProfilerCommands::Get().ToggleTimingViewVisibility, NAME_None, TAttribute<FText>(), TAttribute<FText>(), FSlateIcon(FInsightsStyle::GetStyleSetName(), "Icons.TimingView.ToolBar")); } if (Config.ShouldRegisterMinorTab(FMemoryProfilerTabs::MemInvestigationViewID)) { ToolbarBuilder.AddToolBarButton(FMemoryProfilerCommands::Get().ToggleMemInvestigationViewVisibility, NAME_None, TAttribute<FText>(), TAttribute<FText>(), FSlateIcon(FInsightsStyle::GetStyleSetName(), "Icons.MemInvestigationView.ToolBar")); } if (Config.ShouldRegisterMinorTab(FMemoryProfilerTabs::MemTagTreeViewID)) { ToolbarBuilder.AddToolBarButton(FMemoryProfilerCommands::Get().ToggleMemTagTreeViewVisibility, NAME_None, TAttribute<FText>(), TAttribute<FText>(), FSlateIcon(FInsightsStyle::GetStyleSetName(), "Icons.MemTagTreeView.ToolBar")); } if (Config.ShouldRegisterMinorTab(FMemoryProfilerTabs::ModulesViewID)) { ToolbarBuilder.AddToolBarButton(FMemoryProfilerCommands::Get().ToggleModulesViewVisibility, NAME_None, TAttribute<FText>(), TAttribute<FText>(), FSlateIcon(FInsightsStyle::GetStyleSetName(), "Icons.ModulesView.ToolBar")); } } ToolbarBuilder.EndSection(); if (InArgs._ToolbarExtender.IsValid()) { InArgs._ToolbarExtender->Apply("MainToolbar", EExtensionHook::First, ToolbarBuilder); } } static void FillRightSideToolbar(FToolBarBuilder& ToolbarBuilder, const FArguments &InArgs) { ToolbarBuilder.BeginSection("Debug"); { ToolbarBuilder.AddToolBarButton(FInsightsCommands::Get().ToggleDebugInfo, NAME_None, FText(), TAttribute<FText>(), FSlateIcon(FInsightsStyle::GetStyleSetName(), "Icons.Debug.ToolBar")); } ToolbarBuilder.EndSection(); if (InArgs._ToolbarExtender.IsValid()) { InArgs._ToolbarExtender->Apply("RightSideToolbar", EExtensionHook::First, ToolbarBuilder); } } }
94 Объявляет — TSharedPtr<FUICommandList> CommandList = FInsightsManager::Get()->GetCommandList();
96 Объявляет — FSlimHorizontalToolBarBuilder ToolbarBuilder(CommandList.ToSharedRef(), FMultiBoxCustomization::None);
97 Вызывает ToolbarBuilder.SetStyle(&FInsightsStyle::Get(), "PrimaryToolbar")
98 Вызывает Local::FillViewToolbar(ToolbarBuilder, InArgs, Config)
100 Объявляет — FSlimHorizontalToolBarBuilder RightSideToolbarBuilder(CommandList.ToSharedRef(), FMultiBoxCustomization::None);
101 Вызывает RightSideToolbarBuilder.SetStyle(&FInsightsStyle::Get(), "PrimaryToolbar")
102 Вызывает Local::FillRightSideToolbar(RightSideToolbarBuilder, InArgs)
104 Операция — ChildSlot [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .HAlign(HAlign_Fill) .VAlign(VAlign_Center) .FillWidth(1.0) .Padding(0.0f) [ ToolbarBuilder.MakeWidget() ] + SHorizontalBox::Slot() .HAlign(HAlign_Right) .VAlign(VAlign_Center) .AutoWidth() .Padding(0.0f) [ RightSideToolbarBuilder.MakeWidget() ] ]
```

<a id="sym-975209"></a>

## UE::Insights::MemoryProfiler::SMemoryProfilerToolbar::Construct::Local::FillViewToolbar

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemoryProfilerToolbar.cpp, строка 40 · function

```
void UE::Insights::MemoryProfiler::SMemoryProfilerToolbar::Construct::Local::FillViewToolbar(FToolBarBuilder & ToolbarBuilder,const FArguments & InArgs,const FInsightsMajorTabConfig & Config)
```

AST · строки 40–75

```
42 Вызывает ToolbarBuilder.BeginSection("View")
44 Если (Config.ShouldRegisterMinorTab(FMemoryProfilerTabs::TimingViewID))
46   Вызывает ToolbarBuilder.AddToolBarButton(FMemoryProfilerCommands::Get().ToggleTimingViewVisibility, NAME_None, TAttribute<FText>(), TAttribute<FText>(), FSlateIcon(FInsightsStyle::GetStyleSetName(), "Icons.TimingView.ToolBar"))
50 Если (Config.ShouldRegisterMinorTab(FMemoryProfilerTabs::MemInvestigationViewID))
52   Вызывает ToolbarBuilder.AddToolBarButton(FMemoryProfilerCommands::Get().ToggleMemInvestigationViewVisibility, NAME_None, TAttribute<FText>(), TAttribute<FText>(), FSlateIcon(FInsightsStyle::GetStyleSetName(), "Icons.MemInvestigationView.ToolBar"))
56 Если (Config.ShouldRegisterMinorTab(FMemoryProfilerTabs::MemTagTreeViewID))
58   Вызывает ToolbarBuilder.AddToolBarButton(FMemoryProfilerCommands::Get().ToggleMemTagTreeViewVisibility, NAME_None, TAttribute<FText>(), TAttribute<FText>(), FSlateIcon(FInsightsStyle::GetStyleSetName(), "Icons.MemTagTreeView.ToolBar"))
62 Если (Config.ShouldRegisterMinorTab(FMemoryProfilerTabs::ModulesViewID))
64   Вызывает ToolbarBuilder.AddToolBarButton(FMemoryProfilerCommands::Get().ToggleModulesViewVisibility, NAME_None, TAttribute<FText>(), TAttribute<FText>(), FSlateIcon(FInsightsStyle::GetStyleSetName(), "Icons.ModulesView.ToolBar"))
69 Вызывает ToolbarBuilder.EndSection()
71 Если (InArgs._ToolbarExtender.IsValid())
73   Вызывает InArgs._ToolbarExtender->Apply("MainToolbar", EExtensionHook::First, ToolbarBuilder)
```

<a id="sym-975210"></a>

## UE::Insights::MemoryProfiler::SMemoryProfilerToolbar::Construct::Local::FillRightSideToolbar

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemoryProfilerToolbar.cpp, строка 77 · function

```
void UE::Insights::MemoryProfiler::SMemoryProfilerToolbar::Construct::Local::FillRightSideToolbar(FToolBarBuilder & ToolbarBuilder,const FArguments & InArgs)
```

AST · строки 77–91

```
79 Вызывает ToolbarBuilder.BeginSection("Debug")
81 Вызывает ToolbarBuilder.AddToolBarButton(FInsightsCommands::Get().ToggleDebugInfo, NAME_None, FText(), TAttribute<FText>(), FSlateIcon(FInsightsStyle::GetStyleSetName(), "Icons.Debug.ToolBar"))
85 Вызывает ToolbarBuilder.EndSection()
87 Если (InArgs._ToolbarExtender.IsValid())
89   Вызывает InArgs._ToolbarExtender->Apply("RightSideToolbar", EExtensionHook::First, ToolbarBuilder)
```

<a id="sym-975211"></a>

## UE::Insights::MemoryProfiler::SMemoryProfilerToolbar::SMemoryProfilerToolbar

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemoryProfilerToolbar.h, строка 19 · prototype

```
UE::Insights::MemoryProfiler::SMemoryProfilerToolbar::SMemoryProfilerToolbar()
```

[Разбор связанной реализации](symbols-0976.md#sym-975206)

Комментарий исходника

```
Default constructor.
```

<a id="sym-975212"></a>

## UE::Insights::MemoryProfiler::SMemoryProfilerToolbar::~SMemoryProfilerToolbar

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemoryProfilerToolbar.h, строка 22 · prototype

```
UE::Insights::MemoryProfiler::SMemoryProfilerToolbar::~SMemoryProfilerToolbar()
```

[Разбор связанной реализации](symbols-0976.md#sym-975207)

Комментарий исходника

```
Virtual destructor.
```

<a id="sym-975213"></a>

## UE::Insights::MemoryProfiler::SMemoryProfilerToolbar::SLATE_BEGIN_ARGS

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemoryProfilerToolbar.h, строка 24 · function

```
UE::Insights::MemoryProfiler::SMemoryProfilerToolbar::SLATE_BEGIN_ARGS(SMemoryProfilerToolbar)
```

AST · строки 24–24

```
24 Пустое тело функции.
```

<a id="sym-975214"></a>

## UE::Insights::MemoryProfiler::SMemoryProfilerToolbar::SLATE_ARGUMENT

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemoryProfilerToolbar.h, строка 25 · prototype

```
UE::Insights::MemoryProfiler::SMemoryProfilerToolbar::SLATE_ARGUMENT(TSharedPtr<FExtender>,ToolbarExtender)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-975215"></a>

## UE::Insights::MemoryProfiler::SMemoryProfilerToolbar::SLATE_END_ARGS

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemoryProfilerToolbar.h, строка 26 · prototype

```
UE::Insights::MemoryProfiler::SMemoryProfilerToolbar::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-975216"></a>

## UE::Insights::MemoryProfiler::SMemoryProfilerWindow::SMemoryProfilerWindow

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemoryProfilerWindow.cpp, строка 42 · function

```
UE::Insights::MemoryProfiler::SMemoryProfilerWindow::SMemoryProfilerWindow()
```

AST · строки 42–49

```
43 Инициализирует — : SMajorTabWindow(FInsightsManagerTabs::MemoryProfilerTabId) , SharedState(MakeShared<FMemorySharedState>())
46 Вызывает CreateTimingViewMarkers()
48 Вызывает IModularFeatures::Get().RegisterModularFeature(Timing::TimingViewExtenderFeatureName, &SharedState.Get())
```

<a id="sym-975217"></a>

## UE::Insights::MemoryProfiler::SMemoryProfilerWindow::~SMemoryProfilerWindow

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemoryProfilerWindow.cpp, строка 53 · function

```
UE::Insights::MemoryProfiler::SMemoryProfilerWindow::~SMemoryProfilerWindow()
```

AST · строки 53–63

```
55 Вызывает CloseAllOpenTabs()
57 Вызывает IModularFeatures::Get().UnregisterModularFeature(Timing::TimingViewExtenderFeatureName, &SharedState.Get())
59 Вызывает check(ModulesView == nullptr)
60 Вызывает check(MemTagTreeView == nullptr)
61 Вызывает check(MemInvestigationView == nullptr)
62 Вызывает check(TimingView == nullptr)
```

<a id="sym-975218"></a>

## UE::Insights::MemoryProfiler::SMemoryProfilerWindow::GetAnalyticsEventName

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemoryProfilerWindow.cpp, строка 67 · function

```
const TCHAR * UE::Insights::MemoryProfiler::SMemoryProfilerWindow::GetAnalyticsEventName() const
```

Возвращает результат TEXT с аргументами "Insights.Usage.MemoryProfiler". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 67–70

```
69 Возвращает TEXT("Insights.Usage.MemoryProfiler")
```

<a id="sym-975219"></a>

## UE::Insights::MemoryProfiler::SMemoryProfilerWindow::Reset

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemoryProfilerWindow.cpp, строка 74 · function

```
void UE::Insights::MemoryProfiler::SMemoryProfilerWindow::Reset()
```

AST · строки 74–98

```
76 Вызывает SharedState->ResetMemoryTags()
78 Если (TimingView)
80   Вызывает TimingView->Reset()
81   Вызывает ResetTimingViewMarkers()
84 Если (MemInvestigationView)
86   Вызывает MemInvestigationView->Reset()
89 Если (MemTagTreeView)
91   Вызывает MemTagTreeView->Reset()
94 Если (ModulesView)
96   Вызывает ModulesView->Reset()
```

<a id="sym-975220"></a>

## UE::Insights::MemoryProfiler::SMemoryProfilerWindow::SpawnTab_TimingView

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemoryProfilerWindow.cpp, строка 103 · function

```
BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION TSharedRef<SDockTab> UE::Insights::MemoryProfiler::SMemoryProfilerWindow::SpawnTab_TimingView(const FSpawnTabArgs & Args)
```

AST · строки 103–127

```
105 Вызывает FMemoryProfilerManager::Get()->SetTimingViewVisible(true)
107 Объявляет — const TSharedRef<SDockTab> DockTab = SNew(SDockTab) .ShouldAutosize(false) .TabRole(ETabRole::PanelTab) [ SAssignNew(TimingView, TimingProfiler::STimingView, FInsightsManagerTabs::MemoryProfilerTabId) ];
114 Вызывает SharedState->SetTimingView(TimingView)
115 Вызывает SharedState->BindCommands()
117 Вызывает TimingView->Reset(true)
118 Вызывает TimingView->OnSelectionChanged().AddSP(this, &SMemoryProfilerWindow::OnTimeSelectionChanged)
119 Вызывает TimingView->OnCustomTimeMarkerChanged().AddSP(this, &SMemoryProfilerWindow::OnTimeMarkerChanged)
120 Вызывает ResetTimingViewMarkers()
121 Вызывает TimingView->HideAllDefaultTracks()
123 Вызывает DockTab->SetOnTabClosed(SDockTab::FOnTabClosedCallback::CreateRaw(this, &SMemoryProfilerWindow::OnTimingViewTabClosed))
124 Вызывает AddOpenTab(DockTab)
126 Возвращает DockTab
```

<a id="sym-975221"></a>

## UE::Insights::MemoryProfiler::SMemoryProfilerWindow::OnTimingViewTabClosed

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemoryProfilerWindow.cpp, строка 132 · function

```
END_SLATE_FUNCTION_BUILD_OPTIMIZATION void UE::Insights::MemoryProfiler::SMemoryProfilerWindow::OnTimingViewTabClosed(TSharedRef<SDockTab> TabBeingClosed)
```

AST · строки 132–146

```
134 Вызывает FMemoryProfilerManager::Get()->SetTimingViewVisible(false)
136 Если (TimingView)
138   Вызывает TimingView->OnSelectionChanged().RemoveAll(this)
139   Вызывает TimingView->OnCustomTimeMarkerChanged().RemoveAll(this)
140   Записывает в TimingView значение nullptr
143 Вызывает SharedState->SetTimingView(nullptr)
145 Вызывает RemoveOpenTab(TabBeingClosed)
```

<a id="sym-975222"></a>

## UE::Insights::MemoryProfiler::SMemoryProfilerWindow::SpawnTab_MemInvestigationView

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemoryProfilerWindow.cpp, строка 151 · function

```
BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION TSharedRef<SDockTab> UE::Insights::MemoryProfiler::SMemoryProfilerWindow::SpawnTab_MemInvestigationView(const FSpawnTabArgs & Args)
```

AST · строки 151–166

```
153 Вызывает FMemoryProfilerManager::Get()->SetMemInvestigationViewVisible(true)
155 Объявляет — const TSharedRef<SDockTab> DockTab = SNew(SDockTab) .ShouldAutosize(false) .TabRole(ETabRole::PanelTab) [ SAssignNew(MemInvestigationView, SMemInvestigationView, SharedThis(this)) ];
162 Вызывает DockTab->SetOnTabClosed(SDockTab::FOnTabClosedCallback::CreateRaw(this, &SMemoryProfilerWindow::OnMemInvestigationViewTabClosed))
163 Вызывает AddOpenTab(DockTab)
165 Возвращает DockTab
```

<a id="sym-975223"></a>

## UE::Insights::MemoryProfiler::SMemoryProfilerWindow::OnMemInvestigationViewTabClosed

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemoryProfilerWindow.cpp, строка 171 · function

```
END_SLATE_FUNCTION_BUILD_OPTIMIZATION void UE::Insights::MemoryProfiler::SMemoryProfilerWindow::OnMemInvestigationViewTabClosed(TSharedRef<SDockTab> TabBeingClosed)
```

AST · строки 171–177

```
173 Вызывает FMemoryProfilerManager::Get()->SetMemInvestigationViewVisible(false)
174 Записывает в MemInvestigationView значение nullptr
176 Вызывает RemoveOpenTab(TabBeingClosed)
```

<a id="sym-975224"></a>

## UE::Insights::MemoryProfiler::SMemoryProfilerWindow::SpawnTab_MemTagTreeView

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemoryProfilerWindow.cpp, строка 182 · function

```
BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION TSharedRef<SDockTab> UE::Insights::MemoryProfiler::SMemoryProfilerWindow::SpawnTab_MemTagTreeView(const FSpawnTabArgs & Args)
```

AST · строки 182–197

```
184 Вызывает FMemoryProfilerManager::Get()->SetMemTagTreeViewVisible(true)
186 Объявляет — const TSharedRef<SDockTab> DockTab = SNew(SDockTab) .ShouldAutosize(false) .TabRole(ETabRole::PanelTab) [ SAssignNew(MemTagTreeView, SMemTagTreeView, SharedThis(this)) ];
193 Вызывает DockTab->SetOnTabClosed(SDockTab::FOnTabClosedCallback::CreateRaw(this, &SMemoryProfilerWindow::OnMemTagTreeViewTabClosed))
194 Вызывает AddOpenTab(DockTab)
196 Возвращает DockTab
```

<a id="sym-975225"></a>

## UE::Insights::MemoryProfiler::SMemoryProfilerWindow::OnMemTagTreeViewTabClosed

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemoryProfilerWindow.cpp, строка 202 · function

```
END_SLATE_FUNCTION_BUILD_OPTIMIZATION void UE::Insights::MemoryProfiler::SMemoryProfilerWindow::OnMemTagTreeViewTabClosed(TSharedRef<SDockTab> TabBeingClosed)
```

AST · строки 202–208

```
204 Вызывает FMemoryProfilerManager::Get()->SetMemTagTreeViewVisible(false)
205 Записывает в MemTagTreeView значение nullptr
207 Вызывает RemoveOpenTab(TabBeingClosed)
```

<a id="sym-975226"></a>

## UE::Insights::MemoryProfiler::SMemoryProfilerWindow::SpawnTab_MemAllocTableTreeView

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemoryProfilerWindow.cpp, строка 213 · function

```
BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION TSharedRef<SDockTab> UE::Insights::MemoryProfiler::SMemoryProfilerWindow::SpawnTab_MemAllocTableTreeView(const FSpawnTabArgs & Args,int32 TabIndex)
```

AST · строки 213–238

```
217 Объявляет — TSharedRef<FMemAllocTable> MemAllocTable = MakeShared<FMemAllocTable>();
218 Вызывает MemAllocTable->Reset()
219 Вызывает MemAllocTable->SetDisplayName(FText::FromString(TEXT("MemAllocs")))
221 Объявляет — TSharedPtr<SMemAllocTableTreeView> MemAllocTableTreeView;
223 Объявляет — const TSharedRef<SDockTab> DockTab = SNew(SDockTab) .ShouldAutosize(false) .TabRole(ETabRole::PanelTab) [ SAssignNew(MemAllocTableTreeView, SMemAllocTableTreeView, MemAllocTable) ];
230 Вызывает MemAllocTableTreeView->SetLogListingName(FMemoryProfilerManager::Get()->GetLogListingName())
231 Вызывает MemAllocTableTreeView->SetTabIndex(TabIndex)
232 Вызывает MemAllocTableTreeViews.Add(MemAllocTableTreeView)
234 Вызывает DockTab->SetOnTabClosed(SDockTab::FOnTabClosedCallback::CreateRaw(this, &SMemoryProfilerWindow::OnMemAllocTableTreeViewTabClosed))
235 Вызывает AddOpenTab(DockTab)
237 Возвращает DockTab
```

<a id="sym-975227"></a>

## UE::Insights::MemoryProfiler::SMemoryProfilerWindow::OnMemAllocTableTreeViewTabClosed

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemoryProfilerWindow.cpp, строка 243 · function

```
END_SLATE_FUNCTION_BUILD_OPTIMIZATION void UE::Insights::MemoryProfiler::SMemoryProfilerWindow::OnMemAllocTableTreeViewTabClosed(TSharedRef<SDockTab> TabBeingClosed)
```

AST · строки 243–282

```
245 Объявляет — TSharedRef<SMemAllocTableTreeView> MemAllocTableTreeView = StaticCastSharedRef<SMemAllocTableTreeView>(TabBeingClosed->GetContent());
247 Объявляет — FName ClosingTabId = FMemoryProfilerTabs::MemAllocTableTreeViewID;
248 Вызывает ClosingTabId.SetNumber(MemAllocTableTreeView->GetTabIndex())
250 Объявляет — TSharedPtr<FQueryTargetWindowSpec> TargetToDelete;
251 Объявляет — const TArray<TSharedPtr<FQueryTargetWindowSpec>>& Targets = SharedState->GetQueryTargets();
252 Цикл — for (int32 Index = 0; Index < Targets.Num(); ++Index)
254   Если (Targets[Index]->GetName() == ClosingTabId)
256     Записывает в TargetToDelete значение Targets[Index]
257     Выходит из ближайшего цикла или switch — break;
261 Если (TargetToDelete.IsValid())
263   Вызывает SharedState->RemoveQueryTarget(TargetToDelete)
266 Если (Targets.Num() > 0)
268   Объявляет — TSharedPtr<FQueryTargetWindowSpec> NewSelection = Targets[0];
269   Вызывает SharedState->SetCurrentQueryTarget(NewSelection)
270   Если (MemInvestigationView.IsValid())
272     Вызывает MemInvestigationView->QueryTarget_OnSelectionChanged(NewSelection, ESelectInfo::Type::Direct)
276 Вызывает GetTabManager()->UnregisterTabSpawner(ClosingTabId)
278 Вызывает MemAllocTableTreeView->OnClose()
279 Вызывает MemAllocTableTreeViews.Remove(MemAllocTableTreeView)
281 Вызывает RemoveOpenTab(TabBeingClosed)
```

<a id="sym-975228"></a>

## UE::Insights::MemoryProfiler::SMemoryProfilerWindow::CloseMemAllocTableTreeTabs

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemoryProfilerWindow.cpp, строка 286 · function

```
void UE::Insights::MemoryProfiler::SMemoryProfilerWindow::CloseMemAllocTableTreeTabs()
```

AST · строки 286–299

```
288 Объявляет — const TArray<TSharedPtr<FQueryTargetWindowSpec>>& Targets = SharedState->GetQueryTargets();
289 Цикл с условием — while (Targets.Num() > 0)
291   Объявляет — FName Name = Targets[0]->GetName();
292   Вызывает SharedState->RemoveQueryTarget(Targets[0])
294   Если (Name != FQueryTargetWindowSpec::NewWindow)
296     Вызывает HideTab(Name)
```

<a id="sym-975229"></a>

## UE::Insights::MemoryProfiler::SMemoryProfilerWindow::ShowMemAllocTableTreeViewTab

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemoryProfilerWindow.cpp, строка 304 · function

```
BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION TSharedPtr<SMemAllocTableTreeView> UE::Insights::MemoryProfiler::SMemoryProfilerWindow::ShowMemAllocTableTreeViewTab()
```

AST · строки 304–350

```
306 Если (!GetTabManager().IsValid())
308   Возвращает nullptr
310 Объявляет — FTabManager* TabManagerPtr = GetTabManager().Get();
312 Если (SharedState->GetCurrentQueryTarget()->GetName() == FQueryTargetWindowSpec::NewWindow)
314   Операция — ++LastMemAllocTableTreeViewIndex
315   Объявляет — FName TabId = FMemoryProfilerTabs::MemAllocTableTreeViewID;
316   Вызывает TabId.SetNumber(LastMemAllocTableTreeViewIndex)
318   Вызывает check(GetWorkspaceMenuGroup().IsValid())
319   Объявляет — const TSharedRef<FWorkspaceItem> Group = GetWorkspaceMenuGroup().ToSharedRef();
321   Объявляет — FText MemAllocTableTreeViewTabDisplayName = FText::Format(LOCTEXT("MemoryProfiler.MemAllocTableTreeViewTabTitle", "Allocs Table {0}"), FText::AsNumber(LastMemAllocTableTreeViewIndex));
322   Вызывает TabManagerPtr->RegisterTabSpawner(TabId, FOnSpawnTab::CreateRaw(this, &SMemoryProfilerWindow::SpawnTab_MemAllocTableTreeView, LastMemAllocTableTreeViewIndex)) .SetDisplayName(MemAllocTableTreeViewTabDisplayName) .SetIcon(FSlateIcon(FInsightsStyle::GetStyleSetName(), "Icons.MemAllocTableTreeView")) .SetGroup(Group)
327   Объявляет — TSharedPtr<FQueryTargetWindowSpec> NewTarget = MakeShared<FQueryTargetWindowSpec>(TabId, MemAllocTableTreeViewTabDisplayName);
328   Вызывает SharedState->AddQueryTarget(NewTarget)
329   Вызывает SharedState->SetCurrentQueryTarget(NewTarget)
330   Вызывает MemInvestigationView->QueryTarget_OnSelectionChanged(NewTarget, ESelectInfo::Type::Direct)
333 Объявляет — FName TabId = SharedState->GetCurrentQueryTarget()->GetName();
334 Если (TabManagerPtr->HasTabSpawner(TabId))
336   Объявляет — TSharedPtr<SDockTab> Tab = TabManagerPtr->TryInvokeTab(TabId);
337   Если (Tab)
339     Объявляет — TSharedRef<SMemAllocTableTreeView> MemAllocTableTreeView = StaticCastSharedRef<SMemAllocTableTreeView>(Tab->GetContent());
341     Если (SharedState->GetCurrentQueryTarget()->GetName() == FQueryTargetWindowSpec::NewWindow)
343       Вызывает Tab->SetOnTabClosed(SDockTab::FOnTabClosedCallback::CreateRaw(this, &SMemoryProfilerWindow::OnMemAllocTableTreeViewTabClosed))
345     Возвращает MemAllocTableTreeView
349 Возвращает nullptr
```

<a id="sym-975230"></a>

## UE::Insights::MemoryProfiler::SMemoryProfilerWindow::OpenNewMemAllocTableTreeViewTab

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemoryProfilerWindow.cpp, строка 356 · function

```
END_SLATE_FUNCTION_BUILD_OPTIMIZATION BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION TSharedPtr<SMemAllocTableTreeView> UE::Insights::MemoryProfiler::SMemoryProfilerWindow::OpenNewMemAllocTableTreeViewTab(const FText & InTabDisplayName)
```

AST · строки 356–383

```
358 Если (!GetTabManager().IsValid())
360   Возвращает nullptr
362 Объявляет — FTabManager* TabManagerPtr = GetTabManager().Get();
364 Операция — ++LastMemAllocTableTreeViewIndex
365 Объявляет — FName TabId = FMemoryProfilerTabs::MemAllocTableTreeViewID;
366 Вызывает TabId.SetNumber(LastMemAllocTableTreeViewIndex)
368 Вызывает check(GetWorkspaceMenuGroup().IsValid())
369 Объявляет — const TSharedRef<FWorkspaceItem> Group = GetWorkspaceMenuGroup().ToSharedRef();
371 Вызывает TabManagerPtr->RegisterTabSpawner(TabId, FOnSpawnTab::CreateRaw(this, &SMemoryProfilerWindow::SpawnTab_MemAllocTableTreeView, LastMemAllocTableTreeViewIndex)) .SetDisplayName(InTabDisplayName) .SetIcon(FSlateIcon(FInsightsStyle::GetStyleSetName(), "Icons.MemAllocTableTreeView")) .SetGroup(Group)
376 Объявляет — TSharedPtr<SDockTab> Tab = TabManagerPtr->TryInvokeTab(TabId);
377 Если (!Tab.IsValid())
379   Возвращает nullptr
382 Возвращает StaticCastSharedRef<SMemAllocTableTreeView>(Tab->GetContent())
```

<a id="sym-975231"></a>

## UE::Insights::MemoryProfiler::SMemoryProfilerWindow::SpawnTab_ModulesView

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemoryProfilerWindow.cpp, строка 389 · function

```
END_SLATE_FUNCTION_BUILD_OPTIMIZATION BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION TSharedRef<SDockTab> UE::Insights::MemoryProfiler::SMemoryProfilerWindow::SpawnTab_ModulesView(const FSpawnTabArgs & Args)
```

AST · строки 389–404

```
391 Вызывает FMemoryProfilerManager::Get()->SetModulesViewVisible(true)
393 Объявляет — const TSharedRef<SDockTab> DockTab = SNew(SDockTab) .ShouldAutosize(false) .TabRole(ETabRole::PanelTab) [ SAssignNew(ModulesView, SModulesView) ];
400 Вызывает DockTab->SetOnTabClosed(SDockTab::FOnTabClosedCallback::CreateRaw(this, &SMemoryProfilerWindow::OnModulesViewClosed))
401 Вызывает AddOpenTab(DockTab)
403 Возвращает DockTab
```

<a id="sym-975232"></a>

## UE::Insights::MemoryProfiler::SMemoryProfilerWindow::OnModulesViewClosed

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemoryProfilerWindow.cpp, строка 409 · function

```
END_SLATE_FUNCTION_BUILD_OPTIMIZATION void UE::Insights::MemoryProfiler::SMemoryProfilerWindow::OnModulesViewClosed(TSharedRef<SDockTab> TabBeingClosed)
```

AST · строки 409–415

```
411 Вызывает FMemoryProfilerManager::Get()->SetModulesViewVisible(false)
412 Записывает в ModulesView значение nullptr
414 Вызывает RemoveOpenTab(TabBeingClosed)
```

<a id="sym-975233"></a>

## UE::Insights::MemoryProfiler::SMemoryProfilerWindow::SpawnTab_UserAnnotations

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemoryProfilerWindow.cpp, строка 420 · function

```
BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION TSharedRef<SDockTab> UE::Insights::MemoryProfiler::SMemoryProfilerWindow::SpawnTab_UserAnnotations(const FSpawnTabArgs & Args)
```

AST · строки 420–434

```
422 Объявляет — const TSharedRef<SDockTab> DockTab = SNew(SDockTab) .ShouldAutosize(false) .TabRole(ETabRole::PanelTab) [ SAssignNew(UserAnnotationsPanel, TimingProfiler::SUserAnnotationsPanel) .HostTimingView(TimingView) ];
430 Вызывает DockTab->SetOnTabClosed(SDockTab::FOnTabClosedCallback::CreateRaw(this, &SMemoryProfilerWindow::OnUserAnnotationsTabClosed))
431 Вызывает AddOpenTab(DockTab)
433 Возвращает DockTab
```

<a id="sym-975234"></a>

## UE::Insights::MemoryProfiler::SMemoryProfilerWindow::OnUserAnnotationsTabClosed

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemoryProfilerWindow.cpp, строка 439 · function

```
END_SLATE_FUNCTION_BUILD_OPTIMIZATION void UE::Insights::MemoryProfiler::SMemoryProfilerWindow::OnUserAnnotationsTabClosed(TSharedRef<SDockTab> TabBeingClosed)
```

AST · строки 439–444

```
441 Записывает в UserAnnotationsPanel значение nullptr
443 Вызывает RemoveOpenTab(TabBeingClosed)
```

<a id="sym-975235"></a>

## UE::Insights::MemoryProfiler::SMemoryProfilerWindow::Construct

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemoryProfilerWindow.cpp, строка 448 · function

```
void UE::Insights::MemoryProfiler::SMemoryProfilerWindow::Construct(const FArguments & InArgs,const TSharedRef<SDockTab> & ConstructUnderMajorTab,const TSharedPtr<SWindow> & ConstructUnderWindow)
```

AST · строки 448–457

```
450 Объявляет — TSharedPtr<FMemoryProfilerManager> MemoryProfilerManager = FMemoryProfilerManager::Get();
451 Вызывает ensure(MemoryProfilerManager.IsValid())
453 Вызывает SetCommandList(MemoryProfilerManager->GetCommandList())
455 Объявляет — SMajorTabWindow::FArguments Args;
456 Вызывает SMajorTabWindow::Construct(Args, ConstructUnderMajorTab, ConstructUnderWindow)
```

<a id="sym-975236"></a>

## UE::Insights::MemoryProfiler::SMemoryProfilerWindow::CreateWorkspaceMenuGroup

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemoryProfilerWindow.cpp, строка 461 · function

```
TSharedRef<FWorkspaceItem> UE::Insights::MemoryProfiler::SMemoryProfilerWindow::CreateWorkspaceMenuGroup()
```

AST · строки 461–464

```
463 Возвращает GetTabManager()->AddLocalWorkspaceMenuCategory(LOCTEXT("MemoryProfilerMenuGroupName", "Memory Insights"))
```

<a id="sym-975237"></a>

## UE::Insights::MemoryProfiler::SMemoryProfilerWindow::RegisterTabSpawners

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemoryProfilerWindow.cpp, строка 468 · function

```
void UE::Insights::MemoryProfiler::SMemoryProfilerWindow::RegisterTabSpawners()
```

AST · строки 468–521

```
470 Вызывает check(GetTabManager().IsValid())
471 Объявляет — FTabManager* TabManagerPtr = GetTabManager().Get();
472 Вызывает check(GetWorkspaceMenuGroup().IsValid())
473 Объявляет — const TSharedRef<FWorkspaceItem> Group = GetWorkspaceMenuGroup().ToSharedRef();
475 Объявляет — IUnrealInsightsModule& InsightsModule = FModuleManager::LoadModuleChecked<IUnrealInsightsModule>("TraceInsights");
476 Объявляет — const FInsightsMajorTabConfig& Config = InsightsModule.FindMajorTabConfig(FInsightsManagerTabs::MemoryProfilerTabId);
478 Если (Config.ShouldRegisterMinorTab(FMemoryProfilerTabs::TimingViewID))
480   Вызывает TabManagerPtr->RegisterTabSpawner(FMemoryProfilerTabs::TimingViewID, FOnSpawnTab::CreateRaw(this, &SMemoryProfilerWindow::SpawnTab_TimingView)) .SetDisplayName(LOCTEXT("TimingViewTabTitle", "Timing View")) .SetIcon(FSlateIcon(FInsightsStyle::GetStyleSetName(), "Icons.TimingView")) .SetTooltipText(LOCTEXT("TimingViewTabToolTip", "Opens the Timing View.")) .SetGroup(Group)
487 Если (Config.ShouldRegisterMinorTab(FMemoryProfilerTabs::MemInvestigationViewID))
489   Вызывает TabManagerPtr->RegisterTabSpawner(FMemoryProfilerTabs::MemInvestigationViewID, FOnSpawnTab::CreateRaw(this, &SMemoryProfilerWindow::SpawnTab_MemInvestigationView)) .SetDisplayName(LOCTEXT("MemInvestigationViewTabTitle", "Investigation")) .SetIcon(FSlateIcon(FInsightsStyle::GetStyleSetName(), "Icons.MemInvestigationView")) .SetTooltipText(LOCTEXT("MemInvestigationViewTabToolTip", "Opens the Memory Investigation panel.\n\nIt analyses the detailed trace data about memory allocations.\nSee documentation about \"-trace=memalloc\" or \"-trace=memory\".")) .SetGroup(Group)
496 Если (Config.ShouldRegisterMinorTab(FMemoryProfilerTabs::MemTagTreeViewID))
498   Вызывает TabManagerPtr->RegisterTabSpawner(FMemoryProfilerTabs::MemTagTreeViewID, FOnSpawnTab::CreateRaw(this, &SMemoryProfilerWindow::SpawnTab_MemTagTreeView)) .SetDisplayName(LOCTEXT("MemTagTreeViewTabTitle", "Memory Tags")) .SetIcon(FSlateIcon(FInsightsStyle::GetStyleSetName(), "Icons.MemTagTreeView")) .SetTooltipText(LOCTEXT("MemTagTreeViewTabToolTip", "Opens the Memory Tags (LLM) panel.\n\nIt analyses the per-frame trace data emitted by the Low-Level Memory Tracker system (LLM).\nSee documentation \nabout \"-llm -llmtagsets=assets,assetclasses\" command line parameters.")) .SetGroup(Group)
505 Если (Config.ShouldRegisterMinorTab(FMemoryProfilerTabs::ModulesViewID))
507   Вызывает TabManagerPtr->RegisterTabSpawner(FMemoryProfilerTabs::ModulesViewID, FOnSpawnTab::CreateRaw(this, &SMemoryProfilerWindow::SpawnTab_ModulesView)) .SetDisplayName(LOCTEXT("ModulesViewTabTitle", "Modules")) .SetIcon(FSlateIcon(FInsightsStyle::GetStyleSetName(), "Icons.ModulesView")) .SetTooltipText(LOCTEXT("ModulesViewTabToolTip", "Opens the Modules panel.")) .SetGroup(Group)
514 Если (Config.ShouldRegisterMinorTab(FMemoryProfilerTabs::UserAnnotationsID))
516   Вызывает TabManagerPtr->RegisterTabSpawner(FMemoryProfilerTabs::UserAnnotationsID, FOnSpawnTab::CreateRaw(this, &SMemoryProfilerWindow::SpawnTab_UserAnnotations)) .SetDisplayName(LOCTEXT("UserAnnotationsTabTitle", "Annotations")) .SetIcon(FSlateIcon(FInsightsStyle::GetStyleSetName(), "Icons.Annotation")) .SetGroup(Group)
```

<a id="sym-975238"></a>

## UE::Insights::MemoryProfiler::SMemoryProfilerWindow::CreateDefaultTabLayout

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemoryProfilerWindow.cpp, строка 526 · function

```
BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION TSharedRef<FTabManager::FLayout> UE::Insights::MemoryProfiler::SMemoryProfilerWindow::CreateDefaultTabLayout() const
```

AST · строки 526–551

```
528 Возвращает FTabManager::NewLayout("InsightsMemoryProfilerLayout_v1.4") ->AddArea ( FTabManager::NewPrimaryArea() ->SetOrientation(Orient_Horizontal) ->Split ( FTabManager::NewStack() ->SetSizeCoefficient(0.65f) ->SetHideTabWell(true) ->AddTab(FMemoryProfilerTabs::TimingViewID, ETabState::OpenedTab) ) ->Split ( FTabManager::NewStack() ->SetSizeCoefficient(0.35f) ->AddTab(FMemoryProfilerTabs::MemInvestigationViewID, ETabState::OpenedTab) ->AddTab(FMemoryProfilerTabs::MemTagTreeViewID, ETabState::OpenedTab) ->AddTab(FMemoryProfilerTabs::ModulesViewID, ETabState::OpenedTab) ->AddTab(FMemoryProfilerTabs::UserAnnotationsID, ETabState::OpenedTab) ->SetForegroundTab(FMemoryProfilerTabs::MemInvestigationViewID) ) )
```

<a id="sym-975239"></a>

## UE::Insights::MemoryProfiler::SMemoryProfilerWindow::CreateToolbar

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemoryProfilerWindow.cpp, строка 556 · function

```
END_SLATE_FUNCTION_BUILD_OPTIMIZATION TSharedRef<SWidget> UE::Insights::MemoryProfiler::SMemoryProfilerWindow::CreateToolbar(TSharedPtr<FExtender> Extender)
```

AST · строки 556–562

```
558 Объявляет — IUnrealInsightsModule& InsightsModule = FModuleManager::LoadModuleChecked<IUnrealInsightsModule>("TraceInsights");
559 Объявляет — const FInsightsMajorTabConfig& Config = InsightsModule.FindMajorTabConfig(FInsightsManagerTabs::MemoryProfilerTabId);
561 Возвращает SNew(SMemoryProfilerToolbar, Config).ToolbarExtender(Extender)
```

<a id="sym-975240"></a>

## UE::Insights::MemoryProfiler::SMemoryProfilerWindow::OnTimeSelectionChanged

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemoryProfilerWindow.cpp, строка 566 · function

```
void UE::Insights::MemoryProfiler::SMemoryProfilerWindow::OnTimeSelectionChanged(Timing::ETimeChangedFlags InFlags,double InStartTime,double InEndTime)
```

AST · строки 566–597

```
568 Если (InFlags != Timing::ETimeChangedFlags::Interactive)
570   Если (InStartTime < InEndTime)
572     Объявляет — const uint32 NumTimeMarkers = CustomTimeMarkers.Num();
573     Если (NumTimeMarkers >= 1)
575       Вызывает CustomTimeMarkers[0]->SetTime(InStartTime)
577     Если (NumTimeMarkers >= 2)
579       Вызывает CustomTimeMarkers[1]->SetTime(InEndTime)
582     Объявляет — double Time = InEndTime;
583     Цикл — for (uint32 Index = 2; Index < NumTimeMarkers; ++Index)
585       Объявляет — const double TimeMarkerTime = CustomTimeMarkers[Index]->GetTime();
586       Если (TimeMarkerTime < Time)
588         Вызывает CustomTimeMarkers[Index]->SetTime(Time)
590       Иначе
592         Записывает в Time значение TimeMarkerTime
```

<a id="sym-975241"></a>

## UE::Insights::MemoryProfiler::SMemoryProfilerWindow::CreateTimingViewMarkers

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemoryProfilerWindow.cpp, строка 601 · function

```
void UE::Insights::MemoryProfiler::SMemoryProfilerWindow::CreateTimingViewMarkers()
```

AST · строки 601–629

```
603 Вызывает check(CustomTimeMarkers.Num() == 0)
605 Объявляет — constexpr uint32 MaxNumTimeMarkers = 5;
607 Объявляет — TCHAR TimeMarkerName[2];
608 Записывает в TimeMarkerName[1] значение 0
610 Цикл — for (uint32 Index = 0; Index < MaxNumTimeMarkers; ++Index)
612   Объявляет — TSharedRef<TimingProfiler::FTimeMarker> TimeMarker = MakeShared<TimingProfiler::FTimeMarker>();
614   Записывает в TimeMarkerName[0] значение static_cast<TCHAR>(TEXT('A') + Index)
615   Вызывает TimeMarker->SetName(TimeMarkerName)
617   Объявляет — const uint32 HueStep = 256 / MaxNumTimeMarkers;
618   Объявляет — const uint8 H = uint8(HueStep * Index);
619   Объявляет — const uint8 S = 192;
620   Объявляет — const uint8 V = 255;
621   Объявляет — const FLinearColor Color = FLinearColor::MakeFromHSV8(H, S, V);
622   Вызывает TimeMarker->SetColor(Color)
624   Вызывает TimeMarker->SetTime((Index + 1) * 10.0)
625   Вызывает TimeMarker->SetVisibility(false)
627   Вызывает CustomTimeMarkers.Add(TimeMarker)
```

<a id="sym-975242"></a>

## UE::Insights::MemoryProfiler::SMemoryProfilerWindow::ResetTimingViewMarkers

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemoryProfilerWindow.cpp, строка 633 · function

```
void UE::Insights::MemoryProfiler::SMemoryProfilerWindow::ResetTimingViewMarkers()
```

AST · строки 633–652

```
635 Объявляет — TSharedRef<TimingProfiler::FTimeRulerTrack> TimeRulerTrack = TimingView->GetTimeRulerTrack();
637 Вызывает TimeRulerTrack->RemoveAllTimeMarkers()
640 Объявляет — TSharedRef<TimingProfiler::FTimeMarker> DefaultTimeMarker = TimingView->GetDefaultTimeMarker();
641 Вызывает DefaultTimeMarker->SetVisibility(false)
643 Объявляет — const uint32 NumTimeMarkers = CustomTimeMarkers.Num();
644 Цикл — for (uint32 Index = 0; Index < NumTimeMarkers; ++Index)
646   Объявляет — TSharedRef<TimingProfiler::FTimeMarker>& TimeMarker = CustomTimeMarkers[Index];
647   Вызывает TimeMarker->SetTime((Index + 1) * 10.0)
648   Вызывает TimeRulerTrack->AddTimeMarker(TimeMarker)
651 Вызывает UpdateTimingViewMarkers()
```

<a id="sym-975243"></a>

## UE::Insights::MemoryProfiler::SMemoryProfilerWindow::OnMemoryRuleChanged

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemoryProfilerWindow.cpp, строка 656 · function

```
void UE::Insights::MemoryProfiler::SMemoryProfilerWindow::OnMemoryRuleChanged()
```

Передаёт управление UpdateTimingViewMarkers без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 656–659

```
658 Вызывает UpdateTimingViewMarkers()
```

<a id="sym-975244"></a>

## UE::Insights::MemoryProfiler::SMemoryProfilerWindow::UpdateTimingViewMarkers

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemoryProfilerWindow.cpp, строка 663 · function

```
void UE::Insights::MemoryProfiler::SMemoryProfilerWindow::UpdateTimingViewMarkers()
```

AST · строки 663–683

```
665 Объявляет — TSharedPtr<FMemoryRuleSpec> Rule = SharedState->GetCurrentMemoryRule();
666 Объявляет — const uint32 NumVisibleTimeMarkers = Rule ? Rule->GetNumTimeMarkers() : 0;
668 Объявляет — const uint32 NumTimeMarkers = CustomTimeMarkers.Num();
669 Вызывает ensure(NumVisibleTimeMarkers <= NumTimeMarkers)
671 Цикл — for (uint32 Index = 0; Index < NumTimeMarkers; ++Index)
673   Объявляет — TSharedRef<TimingProfiler::FTimeMarker>& TimeMarker = CustomTimeMarkers[Index];
674   Если (Index < NumVisibleTimeMarkers)
676     Вызывает TimeMarker->SetVisibility(true)
678   Иначе
680     Вызывает TimeMarker->SetVisibility(false)
```

<a id="sym-975245"></a>

## UE::Insights::MemoryProfiler::SMemoryProfilerWindow::OnTimeMarkerChanged

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemoryProfilerWindow.cpp, строка 687 · function

```
void UE::Insights::MemoryProfiler::SMemoryProfilerWindow::OnTimeMarkerChanged(Timing::ETimeChangedFlags InFlags,TSharedRef<Timing::ITimeMarker> InTimeMarker)
```

AST · строки 687–734

```
689 Объявляет — const int32 NumTimeMarkers = CustomTimeMarkers.Num();
692 Объявляет — int32 ChangedTimeMarkerIndex = -1;
693 Цикл — for (int32 Index = 0; Index < NumTimeMarkers; ++Index)
695   Объявляет — TSharedRef<TimingProfiler::FTimeMarker>& TimeMarker = CustomTimeMarkers[Index];
696   Если (TimeMarker == InTimeMarker)
698     Записывает в ChangedTimeMarkerIndex значение Index
699     Выходит из ближайшего цикла или switch — break;
704 Если (ChangedTimeMarkerIndex < 0 && NumTimeMarkers > 0 && TimingView.IsValid() && InTimeMarker == TimingView->GetDefaultTimeMarker())
709   Объявляет — TSharedRef<TimingProfiler::FTimeMarker>& TimeMarkerA = CustomTimeMarkers[0];
710   Вызывает TimeMarkerA->SetTime(InTimeMarker->GetTime())
711   Записывает в ChangedTimeMarkerIndex значение 0
715 Если (ChangedTimeMarkerIndex >= 0)
717   Цикл — for (int32 Index = 0; Index < ChangedTimeMarkerIndex; ++Index)
719     Объявляет — TSharedRef<TimingProfiler::FTimeMarker>& TimeMarker = CustomTimeMarkers[Index];
720     Если (TimeMarker->GetTime() > InTimeMarker->GetTime())
722       Вызывает TimeMarker->SetTime(InTimeMarker->GetTime())
725   Цикл — for (int32 Index = ChangedTimeMarkerIndex + 1; Index < NumTimeMarkers; ++Index)
727     Объявляет — TSharedRef<TimingProfiler::FTimeMarker>& TimeMarker = CustomTimeMarkers[Index];
728     Если (TimeMarker->GetTime() < InTimeMarker->GetTime())
730       Вызывает TimeMarker->SetTime(InTimeMarker->GetTime())
```

<a id="sym-975246"></a>

## UE::Insights::MemoryProfiler::SMemoryProfilerWindow::SMemoryProfilerWindow

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemoryProfilerWindow.h, строка 41 · prototype

```
UE::Insights::MemoryProfiler::SMemoryProfilerWindow::SMemoryProfilerWindow()
```

[Разбор связанной реализации](symbols-0976.md#sym-975216)

Комментарий исходника

```
Default constructor.
```

<a id="sym-975247"></a>

## UE::Insights::MemoryProfiler::SMemoryProfilerWindow::~SMemoryProfilerWindow

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemoryProfilerWindow.h, строка 44 · prototype

```
UE::Insights::MemoryProfiler::SMemoryProfilerWindow::~SMemoryProfilerWindow()
```

[Разбор связанной реализации](symbols-0976.md#sym-975217)

Комментарий исходника

```
Virtual destructor.
```

<a id="sym-975248"></a>

## UE::Insights::MemoryProfiler::SMemoryProfilerWindow::SLATE_BEGIN_ARGS

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemoryProfilerWindow.h, строка 46 · function

```
UE::Insights::MemoryProfiler::SMemoryProfilerWindow::SLATE_BEGIN_ARGS(SMemoryProfilerWindow)
```

AST · строки 46–46

```
46 Пустое тело функции.
```

<a id="sym-975249"></a>

## UE::Insights::MemoryProfiler::SMemoryProfilerWindow::SLATE_END_ARGS

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemoryProfilerWindow.h, строка 47 · prototype

```
UE::Insights::MemoryProfiler::SMemoryProfilerWindow::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-975250"></a>

## UE::Insights::MemoryProfiler::SMemoryProfilerWindow::Construct

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemoryProfilerWindow.h, строка 52 · prototype

```
void UE::Insights::MemoryProfiler::SMemoryProfilerWindow::Construct(const FArguments & InArgs,const TSharedRef<SDockTab> & ConstructUnderMajorTab,const TSharedPtr<SWindow> & ConstructUnderWindow)
```

[Разбор связанной реализации](symbols-0976.md#sym-975235)

Комментарий исходника

```
Constructs this widget.
```

<a id="sym-975251"></a>

## UE::Insights::MemoryProfiler::SMemoryProfilerWindow::GetTimingView

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemoryProfilerWindow.h, строка 54 · function

```
TSharedPtr<TimingProfiler::STimingView> UE::Insights::MemoryProfiler::SMemoryProfilerWindow::GetTimingView() const
```

AST · строки 54–54

```
54 Возвращает TimingView
```

<a id="sym-975252"></a>

## UE::Insights::MemoryProfiler::SMemoryProfilerWindow::GetMemInvestigationView

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemoryProfilerWindow.h, строка 55 · function

```
TSharedPtr<SMemInvestigationView> UE::Insights::MemoryProfiler::SMemoryProfilerWindow::GetMemInvestigationView() const
```

AST · строки 55–55

```
55 Возвращает MemInvestigationView
```

<a id="sym-975253"></a>

## UE::Insights::MemoryProfiler::SMemoryProfilerWindow::GetMemTagTreeView

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemoryProfilerWindow.h, строка 56 · function

```
TSharedPtr<SMemTagTreeView> UE::Insights::MemoryProfiler::SMemoryProfilerWindow::GetMemTagTreeView() const
```

AST · строки 56–56

```
56 Возвращает MemTagTreeView
```

<a id="sym-975254"></a>

## UE::Insights::MemoryProfiler::SMemoryProfilerWindow::CloseMemAllocTableTreeTabs

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemoryProfilerWindow.h, строка 58 · prototype

```
void UE::Insights::MemoryProfiler::SMemoryProfilerWindow::CloseMemAllocTableTreeTabs()
```

[Разбор связанной реализации](symbols-0976.md#sym-975228)

<a id="sym-975255"></a>

## UE::Insights::MemoryProfiler::SMemoryProfilerWindow::ShowMemAllocTableTreeViewTab

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemoryProfilerWindow.h, строка 59 · prototype

```
TSharedPtr<SMemAllocTableTreeView> UE::Insights::MemoryProfiler::SMemoryProfilerWindow::ShowMemAllocTableTreeViewTab()
```

Реализация для этой записи пока не установлена.

<a id="sym-975256"></a>

## UE::Insights::MemoryProfiler::SMemoryProfilerWindow::OpenNewMemAllocTableTreeViewTab

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemoryProfilerWindow.h, строка 60 · prototype

```
TSharedPtr<SMemAllocTableTreeView> UE::Insights::MemoryProfiler::SMemoryProfilerWindow::OpenNewMemAllocTableTreeViewTab(const FText & InTabDisplayName)
```

Реализация для этой записи пока не установлена.

<a id="sym-975257"></a>

## UE::Insights::MemoryProfiler::SMemoryProfilerWindow::GetNumCustomTimeMarkers

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemoryProfilerWindow.h, строка 62 · function

```
uint32 UE::Insights::MemoryProfiler::SMemoryProfilerWindow::GetNumCustomTimeMarkers() const
```

AST · строки 62–62

```
62 Возвращает (uint32)CustomTimeMarkers.Num()
```

<a id="sym-975258"></a>

## UE::Insights::MemoryProfiler::SMemoryProfilerWindow::GetCustomTimeMarker

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemoryProfilerWindow.h, строка 63 · function

```
const TSharedRef<TimingProfiler::FTimeMarker> & UE::Insights::MemoryProfiler::SMemoryProfilerWindow::GetCustomTimeMarker(uint32 Index) const
```

Возвращает результат индексирования CustomTimeMarkers значением Index. Проверка допустимости индекса внутри оператора [] зависит от типа CustomTimeMarkers.

Границы Ctags · строки 63–63

```
63 Возвращает CustomTimeMarkers[Index]
```

<a id="sym-975259"></a>

## UE::Insights::MemoryProfiler::SMemoryProfilerWindow::GetCustomTimeMarkers

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemoryProfilerWindow.h, строка 64 · function

```
const TArray<TSharedRef<TimingProfiler::FTimeMarker>> & UE::Insights::MemoryProfiler::SMemoryProfilerWindow::GetCustomTimeMarkers() const
```

Границы Ctags · строки 64–64

```
64 Возвращает CustomTimeMarkers
```

<a id="sym-975260"></a>

## UE::Insights::MemoryProfiler::SMemoryProfilerWindow::GetSharedState

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemoryProfilerWindow.h, строка 66 · function

```
FMemorySharedState & UE::Insights::MemoryProfiler::SMemoryProfilerWindow::GetSharedState()
```

Границы Ctags · строки 66–66

```
66 Возвращает *SharedState
```

<a id="sym-975261"></a>

## UE::Insights::MemoryProfiler::SMemoryProfilerWindow::GetSharedState

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemoryProfilerWindow.h, строка 67 · function

```
const FMemorySharedState & UE::Insights::MemoryProfiler::SMemoryProfilerWindow::GetSharedState() const
```

Границы Ctags · строки 67–67

```
67 Возвращает *SharedState
```

<a id="sym-975262"></a>

## UE::Insights::MemoryProfiler::SMemoryProfilerWindow::OnMemoryRuleChanged

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemoryProfilerWindow.h, строка 69 · prototype

```
void UE::Insights::MemoryProfiler::SMemoryProfilerWindow::OnMemoryRuleChanged()
```

[Разбор связанной реализации](symbols-0976.md#sym-975243)

<a id="sym-975263"></a>

## UE::Insights::MemoryProfiler::SMemoryProfilerWindow::OnTimeMarkerChanged

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemoryProfilerWindow.h, строка 70 · prototype

```
void UE::Insights::MemoryProfiler::SMemoryProfilerWindow::OnTimeMarkerChanged(Timing::ETimeChangedFlags InFlags,TSharedRef<Timing::ITimeMarker> InTimeMarker)
```

[Разбор связанной реализации](symbols-0976.md#sym-975245)

<a id="sym-975264"></a>

## UE::Insights::MemoryProfiler::SMemoryProfilerWindow::GetAnalyticsEventName

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemoryProfilerWindow.h, строка 73 · prototype

```
const TCHAR * UE::Insights::MemoryProfiler::SMemoryProfilerWindow::GetAnalyticsEventName() const
```

[Разбор связанной реализации](symbols-0976.md#sym-975218)

<a id="sym-975265"></a>

## UE::Insights::MemoryProfiler::SMemoryProfilerWindow::CreateWorkspaceMenuGroup

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemoryProfilerWindow.h, строка 74 · prototype

```
TSharedRef<FWorkspaceItem> UE::Insights::MemoryProfiler::SMemoryProfilerWindow::CreateWorkspaceMenuGroup()
```

[Разбор связанной реализации](symbols-0976.md#sym-975236)

<a id="sym-975266"></a>

## UE::Insights::MemoryProfiler::SMemoryProfilerWindow::RegisterTabSpawners

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemoryProfilerWindow.h, строка 75 · prototype

```
void UE::Insights::MemoryProfiler::SMemoryProfilerWindow::RegisterTabSpawners()
```

[Разбор связанной реализации](symbols-0976.md#sym-975237)

<a id="sym-975267"></a>

## UE::Insights::MemoryProfiler::SMemoryProfilerWindow::CreateDefaultTabLayout

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemoryProfilerWindow.h, строка 76 · prototype

```
TSharedRef<FTabManager::FLayout> UE::Insights::MemoryProfiler::SMemoryProfilerWindow::CreateDefaultTabLayout() const
```

Реализация для этой записи пока не установлена.

<a id="sym-975268"></a>

## UE::Insights::MemoryProfiler::SMemoryProfilerWindow::CreateToolbar

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemoryProfilerWindow.h, строка 77 · prototype

```
TSharedRef<SWidget> UE::Insights::MemoryProfiler::SMemoryProfilerWindow::CreateToolbar(TSharedPtr<FExtender> Extender)
```

Реализация для этой записи пока не установлена.

<a id="sym-975269"></a>

## UE::Insights::MemoryProfiler::SMemoryProfilerWindow::SpawnTab_TimingView

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemoryProfilerWindow.h, строка 80 · prototype

```
TSharedRef<SDockTab> UE::Insights::MemoryProfiler::SMemoryProfilerWindow::SpawnTab_TimingView(const FSpawnTabArgs & Args)
```

Реализация для этой записи пока не установлена.

<a id="sym-975270"></a>

## UE::Insights::MemoryProfiler::SMemoryProfilerWindow::OnTimingViewTabClosed

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemoryProfilerWindow.h, строка 81 · prototype

```
void UE::Insights::MemoryProfiler::SMemoryProfilerWindow::OnTimingViewTabClosed(TSharedRef<SDockTab> TabBeingClosed)
```

Реализация для этой записи пока не установлена.

<a id="sym-975271"></a>

## UE::Insights::MemoryProfiler::SMemoryProfilerWindow::SpawnTab_MemInvestigationView

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemoryProfilerWindow.h, строка 83 · prototype

```
TSharedRef<SDockTab> UE::Insights::MemoryProfiler::SMemoryProfilerWindow::SpawnTab_MemInvestigationView(const FSpawnTabArgs & Args)
```

Реализация для этой записи пока не установлена.

<a id="sym-975272"></a>

## UE::Insights::MemoryProfiler::SMemoryProfilerWindow::OnMemInvestigationViewTabClosed

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemoryProfilerWindow.h, строка 84 · prototype

```
void UE::Insights::MemoryProfiler::SMemoryProfilerWindow::OnMemInvestigationViewTabClosed(TSharedRef<SDockTab> TabBeingClosed)
```

Реализация для этой записи пока не установлена.

<a id="sym-975273"></a>

## UE::Insights::MemoryProfiler::SMemoryProfilerWindow::SpawnTab_MemTagTreeView

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemoryProfilerWindow.h, строка 86 · prototype

```
TSharedRef<SDockTab> UE::Insights::MemoryProfiler::SMemoryProfilerWindow::SpawnTab_MemTagTreeView(const FSpawnTabArgs & Args)
```

Реализация для этой записи пока не установлена.

<a id="sym-975274"></a>

## UE::Insights::MemoryProfiler::SMemoryProfilerWindow::OnMemTagTreeViewTabClosed

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemoryProfilerWindow.h, строка 87 · prototype

```
void UE::Insights::MemoryProfiler::SMemoryProfilerWindow::OnMemTagTreeViewTabClosed(TSharedRef<SDockTab> TabBeingClosed)
```

Реализация для этой записи пока не установлена.

<a id="sym-975275"></a>

## UE::Insights::MemoryProfiler::SMemoryProfilerWindow::SpawnTab_MemAllocTableTreeView

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemoryProfilerWindow.h, строка 89 · prototype

```
TSharedRef<SDockTab> UE::Insights::MemoryProfiler::SMemoryProfilerWindow::SpawnTab_MemAllocTableTreeView(const FSpawnTabArgs & Args,int32 TabIndex)
```

Реализация для этой записи пока не установлена.

<a id="sym-975276"></a>

## UE::Insights::MemoryProfiler::SMemoryProfilerWindow::OnMemAllocTableTreeViewTabClosed

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemoryProfilerWindow.h, строка 90 · prototype

```
void UE::Insights::MemoryProfiler::SMemoryProfilerWindow::OnMemAllocTableTreeViewTabClosed(TSharedRef<SDockTab> TabBeingClosed)
```

Реализация для этой записи пока не установлена.

<a id="sym-975277"></a>

## UE::Insights::MemoryProfiler::SMemoryProfilerWindow::SpawnTab_ModulesView

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemoryProfilerWindow.h, строка 92 · prototype

```
TSharedRef<SDockTab> UE::Insights::MemoryProfiler::SMemoryProfilerWindow::SpawnTab_ModulesView(const FSpawnTabArgs & Args)
```

Реализация для этой записи пока не установлена.

<a id="sym-975278"></a>

## UE::Insights::MemoryProfiler::SMemoryProfilerWindow::OnModulesViewClosed

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemoryProfilerWindow.h, строка 93 · prototype

```
void UE::Insights::MemoryProfiler::SMemoryProfilerWindow::OnModulesViewClosed(TSharedRef<SDockTab> TabBeingClosed)
```

Реализация для этой записи пока не установлена.

<a id="sym-975279"></a>

## UE::Insights::MemoryProfiler::SMemoryProfilerWindow::SpawnTab_UserAnnotations

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemoryProfilerWindow.h, строка 95 · prototype

```
TSharedRef<SDockTab> UE::Insights::MemoryProfiler::SMemoryProfilerWindow::SpawnTab_UserAnnotations(const FSpawnTabArgs & Args)
```

Реализация для этой записи пока не установлена.

<a id="sym-975280"></a>

## UE::Insights::MemoryProfiler::SMemoryProfilerWindow::OnUserAnnotationsTabClosed

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemoryProfilerWindow.h, строка 96 · prototype

```
void UE::Insights::MemoryProfiler::SMemoryProfilerWindow::OnUserAnnotationsTabClosed(TSharedRef<SDockTab> TabBeingClosed)
```

Реализация для этой записи пока не установлена.

<a id="sym-975281"></a>

## UE::Insights::MemoryProfiler::SMemoryProfilerWindow::OnTimeSelectionChanged

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemoryProfilerWindow.h, строка 98 · prototype

```
void UE::Insights::MemoryProfiler::SMemoryProfilerWindow::OnTimeSelectionChanged(Timing::ETimeChangedFlags InFlags,double InStartTime,double InEndTime)
```

[Разбор связанной реализации](symbols-0976.md#sym-975240)

<a id="sym-975282"></a>

## UE::Insights::MemoryProfiler::SMemoryProfilerWindow::CreateTimingViewMarkers

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemoryProfilerWindow.h, строка 100 · prototype

```
void UE::Insights::MemoryProfiler::SMemoryProfilerWindow::CreateTimingViewMarkers()
```

[Разбор связанной реализации](symbols-0976.md#sym-975241)

<a id="sym-975283"></a>

## UE::Insights::MemoryProfiler::SMemoryProfilerWindow::ResetTimingViewMarkers

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemoryProfilerWindow.h, строка 101 · prototype

```
void UE::Insights::MemoryProfiler::SMemoryProfilerWindow::ResetTimingViewMarkers()
```

[Разбор связанной реализации](symbols-0976.md#sym-975242)

<a id="sym-975284"></a>

## UE::Insights::MemoryProfiler::SMemoryProfilerWindow::UpdateTimingViewMarkers

Source/Developer/TraceInsights/Private/Insights/MemoryProfiler/Widgets/SMemoryProfilerWindow.h, строка 102 · prototype

```
void UE::Insights::MemoryProfiler::SMemoryProfilerWindow::UpdateTimingViewMarkers()
```

[Разбор связанной реализации](symbols-0976.md#sym-975244)

<a id="sym-975285"></a>

## UE::Insights::NetworkingProfiler::FNetworkingProfilerCommands::FNetworkingProfilerCommands

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/NetworkingProfilerCommands.cpp, строка 24 · function

```
UE::Insights::NetworkingProfiler::FNetworkingProfilerCommands::FNetworkingProfilerCommands()
```

AST · строки 24–31

```
25 Инициализирует — : TCommands<FNetworkingProfilerCommands>( TEXT("NetworkingProfilerCommands"), NSLOCTEXT("Contexts", "NetworkingProfilerCommands", "Insights - Networking Insights"), NAME_None, FInsightsStyle::GetStyleSetName())
30 Пустое тело функции.
```

<a id="sym-975286"></a>

## UE::Insights::NetworkingProfiler::FNetworkingProfilerCommands::RegisterCommands

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/NetworkingProfilerCommands.cpp, строка 37 · function

```
UE_DISABLE_OPTIMIZATION_SHIP void UE::Insights::NetworkingProfiler::FNetworkingProfilerCommands::RegisterCommands()
```

AST · строки 37–62

```
39 Вызывает UI_COMMAND(TogglePacketViewVisibility, "Packets", "Toggles the visibility of the Packets view.", EUserInterfaceActionType::ToggleButton, FInputChord())
45 Вызывает UI_COMMAND(TogglePacketContentViewVisibility, "Packet Content", "Toggles the visibility of the Packet Content view.", EUserInterfaceActionType::ToggleButton, FInputChord())
51 Вызывает UI_COMMAND(ToggleNetStatsViewVisibility, "Net Stats", "Toggles the visibility of the Net Stats view.", EUserInterfaceActionType::ToggleButton, FInputChord())
57 Вызывает UI_COMMAND(ToggleNetStatsCountersViewVisibility, "Net Stats Counters", "Toggles the visibility of the Net Stats view.", EUserInterfaceActionType::ToggleButton, FInputChord())
```

<a id="sym-975287"></a>

## UE::Insights::NetworkingProfiler::FNetworkingProfilerCommands::FNetworkingProfilerCommands

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/NetworkingProfilerCommands.h, строка 24 · prototype

```
UE::Insights::NetworkingProfiler::FNetworkingProfilerCommands::FNetworkingProfilerCommands()
```

[Разбор связанной реализации](symbols-0976.md#sym-975285)

Комментарий исходника

```
Default constructor.
```

<a id="sym-975288"></a>

## UE::Insights::NetworkingProfiler::FNetworkingProfilerCommands::RegisterCommands

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/NetworkingProfilerCommands.h, строка 27 · prototype

```
void UE::Insights::NetworkingProfiler::FNetworkingProfilerCommands::RegisterCommands()
```

Комментарий исходника

```
Initialize commands.
```

<a id="sym-975289"></a>

## UE::Insights::NetworkingProfiler::FNetworkingProfilerActionManager::FNetworkingProfilerActionManager

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/NetworkingProfilerCommands.h, строка 54 · function

```
UE::Insights::NetworkingProfiler::FNetworkingProfilerActionManager::FNetworkingProfilerActionManager(class FNetworkingProfilerManager * Instance)
```

AST · строки 54–56

```
55 Инициализирует — : This(Instance)
56 Пустое тело функции.
```

<a id="sym-975290"></a>

## UE::Insights::NetworkingProfiler::DEFINE_LOG_CATEGORY

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/NetworkingProfilerManager.cpp, строка 22 · prototype

```
UE::Insights::NetworkingProfiler::DEFINE_LOG_CATEGORY(LogNetworkingProfiler)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-975291"></a>

## UE::Insights::NetworkingProfiler::FNetworkingProfilerManager::Get

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/NetworkingProfilerManager.cpp, строка 28 · function

```
TSharedPtr<FNetworkingProfilerManager> UE::Insights::NetworkingProfiler::FNetworkingProfilerManager::Get()
```

AST · строки 28–31

```
30 Возвращает FNetworkingProfilerManager::Instance
```

<a id="sym-975292"></a>

## UE::Insights::NetworkingProfiler::FNetworkingProfilerManager::CreateInstance

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/NetworkingProfilerManager.cpp, строка 35 · function

```
TSharedPtr<FNetworkingProfilerManager> UE::Insights::NetworkingProfiler::FNetworkingProfilerManager::CreateInstance()
```

AST · строки 35–46

```
37 Вызывает ensure(!FNetworkingProfilerManager::Instance.IsValid())
38 Если (FNetworkingProfilerManager::Instance.IsValid())
40   Вызывает FNetworkingProfilerManager::Instance.Reset()
43 Записывает в FNetworkingProfilerManager::Instance значение MakeShared<FNetworkingProfilerManager>(FInsightsManager::Get()->GetCommandList())
45 Возвращает FNetworkingProfilerManager::Instance
```

<a id="sym-975293"></a>

## UE::Insights::NetworkingProfiler::FNetworkingProfilerManager::FNetworkingProfilerManager

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/NetworkingProfilerManager.cpp, строка 50 · function

```
UE::Insights::NetworkingProfiler::FNetworkingProfilerManager::FNetworkingProfilerManager(TSharedRef<FUICommandList> InCommandList)
```

AST · строки 50–56

```
51 Инициализирует — : CommandList(InCommandList) , ActionManager(this) , MajorTabId(FInsightsManagerTabs::NetworkingProfilerTabId) , LogListingName("NetworkingInsights")
55 Пустое тело функции.
```

<a id="sym-975294"></a>

## UE::Insights::NetworkingProfiler::FNetworkingProfilerManager::Initialize

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/NetworkingProfilerManager.cpp, строка 60 · function

```
void UE::Insights::NetworkingProfiler::FNetworkingProfilerManager::Initialize(IUnrealInsightsModule & InsightsModule)
```

AST · строки 60–80

```
62 Вызывает ensure(!bIsInitialized)
63 Если (bIsInitialized)
65   Завершает вызов без значения
67 Записывает в bIsInitialized значение true
69 Вызывает UE_LOGF(LogNetworkingProfiler, Log, "Initialize")
72 Записывает в OnTick значение FTickerDelegate::CreateSP(this, &FNetworkingProfilerManager::Tick)
73 Записывает в OnTickHandle значение FTSTicker::GetCoreTicker().AddTicker(OnTick, 0.0f)
75 Вызывает FNetworkingProfilerCommands::Register()
76 Вызывает BindCommands()
78 Вызывает FInsightsManager::Get()->GetSessionChangedEvent().AddSP(this, &FNetworkingProfilerManager::OnSessionChanged)
79 Вызывает OnSessionChanged()
```

<a id="sym-975295"></a>

## UE::Insights::NetworkingProfiler::FNetworkingProfilerManager::Shutdown

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/NetworkingProfilerManager.cpp, строка 84 · function

```
void UE::Insights::NetworkingProfiler::FNetworkingProfilerManager::Shutdown()
```

AST · строки 84–112

```
86 Если (!bIsInitialized)
88   Завершает вызов без значения
90 Записывает в bIsInitialized значение false
93 Если (FModuleManager::Get().IsModuleLoaded("MessageLog"))
95   Объявляет — FMessageLogModule& MessageLogModule = FModuleManager::LoadModuleChecked<FMessageLogModule>("MessageLog");
96   Если (MessageLogModule.IsRegisteredLogListing(GetLogListingName()))
98     Вызывает MessageLogModule.UnregisterLogListing(GetLogListingName())
102 Вызывает FInsightsManager::Get()->GetSessionChangedEvent().RemoveAll(this)
104 Вызывает FNetworkingProfilerCommands::Unregister()
107 Вызывает FTSTicker::RemoveTicker(OnTickHandle)
109 Вызывает FNetworkingProfilerManager::Instance.Reset()
111 Вызывает UE_LOGF(LogNetworkingProfiler, Log, "Shutdown")
```

<a id="sym-975296"></a>

## UE::Insights::NetworkingProfiler::FNetworkingProfilerManager::~FNetworkingProfilerManager

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/NetworkingProfilerManager.cpp, строка 116 · function

```
UE::Insights::NetworkingProfiler::FNetworkingProfilerManager::~FNetworkingProfilerManager()
```

Передаёт управление ensure с аргументами !bIsInitialized. Сам вызов записан как отдельная инструкция.

AST · строки 116–119

```
118 Вызывает ensure(!bIsInitialized)
```

<a id="sym-975297"></a>

## UE::Insights::NetworkingProfiler::FNetworkingProfilerManager::BindCommands

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/NetworkingProfilerManager.cpp, строка 123 · function

```
void UE::Insights::NetworkingProfiler::FNetworkingProfilerManager::BindCommands()
```

AST · строки 123–125

```
124 Пустое тело функции.
```

<a id="sym-975298"></a>

## UE::Insights::NetworkingProfiler::NeverReuse

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/NetworkingProfilerManager.cpp, строка 129 · function

```
TSharedPtr<SDockTab> UE::Insights::NetworkingProfiler::NeverReuse(const FTabId &)
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 129–132

```
131 Возвращает nullptr
```

<a id="sym-975299"></a>

## UE::Insights::NetworkingProfiler::FNetworkingProfilerManager::RegisterMajorTabs

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/NetworkingProfilerManager.cpp, строка 134 · function

```
void UE::Insights::NetworkingProfiler::FNetworkingProfilerManager::RegisterMajorTabs(IUnrealInsightsModule & InsightsModule)
```

AST · строки 134–155

```
136 Если (!bIsTabRegistered)
138   Записывает в bIsTabRegistered значение true
139   Объявляет — const FInsightsMajorTabConfig& Config = InsightsModule.FindMajorTabConfig(MajorTabId);
140   Если (Config.bIsAvailable)
143     Объявляет — FTabSpawnerEntry& TabSpawnerEntry = FGlobalTabmanager::Get()->RegisterNomadTabSpawner(MajorTabId, FOnSpawnTab::CreateRaw(this, &FNetworkingProfilerManager::SpawnTab), FCanSpawnTab::CreateRaw(this, &FNetworkingProfilerManager::CanSpawnTab)) .SetReuseTabMethod(FOnFindTabToReuse::CreateStatic(&NeverReuse)) .SetDisplayName(Config.TabLabel.IsSet() ? Config.TabLabel.GetValue() : LOCTEXT("NetworkingProfilerTabTitle", "Networking Insights")) .SetTooltipText(Config.TabTooltip.IsSet() ? Config.TabTooltip.GetValue() : LOCTEXT("NetworkingProfilerTooltipText", "Open the Networking Insights tab.")) .SetIcon(Config.TabIcon.IsSet() ? Config.TabIcon.GetValue() : FSlateIcon(FInsightsStyle::GetStyleSetName(), "Icons.NetworkingProfiler"));
151     Объявляет — TSharedRef<FWorkspaceItem> Group = Config.WorkspaceGroup.IsValid() ? Config.WorkspaceGroup.ToSharedRef() : FInsightsManager::Get()->GetInsightsMenuBuilder()->GetInsightsToolsGroup();
152     Вызывает TabSpawnerEntry.SetGroup(Group)
```

<a id="sym-975300"></a>

## UE::Insights::NetworkingProfiler::FNetworkingProfilerManager::UnregisterMajorTabs

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/NetworkingProfilerManager.cpp, строка 159 · function

```
void UE::Insights::NetworkingProfiler::FNetworkingProfilerManager::UnregisterMajorTabs()
```

AST · строки 159–163

```
161 Вызывает FGlobalTabmanager::Get()->UnregisterNomadTabSpawner(MajorTabId)
162 Записывает в bIsTabRegistered значение false
```

<a id="sym-975301"></a>

## UE::Insights::NetworkingProfiler::FNetworkingProfilerManager::SpawnTab

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/NetworkingProfilerManager.cpp, строка 167 · function

```
TSharedRef<SDockTab> UE::Insights::NetworkingProfiler::FNetworkingProfilerManager::SpawnTab(const FSpawnTabArgs & Args)
```

AST · строки 167–182

```
169 Объявляет — const TSharedRef<SDockTab> DockTab = SNew(SDockTab) .TabRole(ETabRole::NomadTab);
173 Вызывает DockTab->SetOnTabClosed(SDockTab::FOnTabClosedCallback::CreateRaw(this, &FNetworkingProfilerManager::OnTabClosed))
176 Объявляет — TSharedRef<SNetworkingProfilerWindow> Window = SNew(SNetworkingProfilerWindow, DockTab, Args.GetOwnerWindow());
177 Вызывает DockTab->SetContent(Window)
179 Вызывает AddProfilerWindow(Window)
181 Возвращает DockTab
```

<a id="sym-975302"></a>

## UE::Insights::NetworkingProfiler::FNetworkingProfilerManager::CanSpawnTab

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/NetworkingProfilerManager.cpp, строка 186 · function

```
bool UE::Insights::NetworkingProfiler::FNetworkingProfilerManager::CanSpawnTab(const FSpawnTabArgs & Args) const
```

AST · строки 186–189

```
188 Возвращает bIsAvailable
```

<a id="sym-975303"></a>

## UE::Insights::NetworkingProfiler::FNetworkingProfilerManager::OnTabClosed

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/NetworkingProfilerManager.cpp, строка 193 · function

```
void UE::Insights::NetworkingProfiler::FNetworkingProfilerManager::OnTabClosed(TSharedRef<SDockTab> TabBeingClosed)
```

AST · строки 193–201

```
195 Объявляет — TSharedRef<SNetworkingProfilerWindow> Window = StaticCastSharedRef<SNetworkingProfilerWindow>(TabBeingClosed->GetContent());
197 Вызывает RemoveProfilerWindow(Window)
200 Вызывает TabBeingClosed->SetOnTabClosed(SDockTab::FOnTabClosedCallback())
```

<a id="sym-975304"></a>

## UE::Insights::NetworkingProfiler::FNetworkingProfilerManager::GetCommandList

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/NetworkingProfilerManager.cpp, строка 205 · function

```
const TSharedRef<FUICommandList> UE::Insights::NetworkingProfiler::FNetworkingProfilerManager::GetCommandList() const
```

AST · строки 205–208

```
207 Возвращает CommandList
```

<a id="sym-975305"></a>

## UE::Insights::NetworkingProfiler::FNetworkingProfilerManager::GetCommands

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/NetworkingProfilerManager.cpp, строка 212 · function

```
const FNetworkingProfilerCommands & UE::Insights::NetworkingProfiler::FNetworkingProfilerManager::GetCommands()
```

Возвращает результат FNetworkingProfilerCommands::Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 212–215

```
214 Возвращает FNetworkingProfilerCommands::Get()
```

<a id="sym-975306"></a>

## UE::Insights::NetworkingProfiler::FNetworkingProfilerManager::GetActionManager

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/NetworkingProfilerManager.cpp, строка 219 · function

```
FNetworkingProfilerActionManager & UE::Insights::NetworkingProfiler::FNetworkingProfilerManager::GetActionManager()
```

Границы Ctags · строки 219–222

```
221 Возвращает FNetworkingProfilerManager::Instance->ActionManager
```

<a id="sym-975307"></a>

## UE::Insights::NetworkingProfiler::FNetworkingProfilerManager::Tick

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/NetworkingProfilerManager.cpp, строка 226 · function

```
bool UE::Insights::NetworkingProfiler::FNetworkingProfilerManager::Tick(float DeltaTime)
```

AST · строки 226–278

```
229 Если (!bIsAvailable && AvailabilityCheck.Tick())
231   Объявляет — uint32 NetTraceVersion = 0;
233   Объявляет — TSharedPtr<FInsightsManager> InsightsManager = FInsightsManager::Get();
234   Вызывает check(InsightsManager.IsValid())
236   Объявляет — TSharedPtr<const TraceServices::IAnalysisSession> Session = InsightsManager->GetSession();
237   Если (Session.IsValid())
239     Объявляет — TraceServices::FAnalysisSessionReadScope SessionReadScope(*Session.Get());
241     Если (Session->IsAnalysisComplete())
244       Вызывает AvailabilityCheck.Disable()
247     Объявляет — const TraceServices::INetProfilerProvider* NetProfilerProvider = TraceServices::ReadNetProfilerProvider(*Session.Get());
248     Если (NetProfilerProvider)
250       Записывает в NetTraceVersion значение NetProfilerProvider->GetNetTraceVersion()
253   Иначе
256     Вызывает AvailabilityCheck.Disable()
259   Если (NetTraceVersion > 0)
261     Записывает в bIsAvailable значение true
263     Объявляет — FMessageLogModule& MessageLogModule = FModuleManager::LoadModuleChecked<FMessageLogModule>("MessageLog");
264     Вызывает MessageLogModule.RegisterLogListing(GetLogListingName(), LOCTEXT("NetworkingInsights", "Networking Insights"))
265     Вызывает MessageLogModule.EnableMessageLogDisplay(true)
267     Если (FGlobalTabmanager::Get()->HasTabSpawner(MajorTabId))
270       Вызывает UE_LOGF(LogNetworkingProfiler, Log, "Opening the \"Networking Insights\" tabs...")
271       Вызывает FGlobalTabmanager::Get()->TryInvokeTab(MajorTabId)
272       Вызывает FGlobalTabmanager::Get()->TryInvokeTab(MajorTabId)
277 Возвращает true
```

<a id="sym-975308"></a>

## UE::Insights::NetworkingProfiler::FNetworkingProfilerManager::OnSessionChanged

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/NetworkingProfilerManager.cpp, строка 282 · function

```
void UE::Insights::NetworkingProfiler::FNetworkingProfilerManager::OnSessionChanged()
```

AST · строки 282–304

```
284 Вызывает UE_LOGF(LogNetworkingProfiler, Log, "OnSessionChanged")
286 Записывает в bIsAvailable значение false
287 Если (FInsightsManager::Get()->GetSession().IsValid())
289   Вызывает AvailabilityCheck.Enable(1.0)
291 Иначе
293   Вызывает AvailabilityCheck.Disable()
296 Перебор — for (TWeakPtr<SNetworkingProfilerWindow> WndWeakPtr : ProfilerWindows)
298   Объявляет — TSharedPtr<SNetworkingProfilerWindow> Wnd = WndWeakPtr.Pin();
299   Если (Wnd)
301     Вызывает Wnd->Reset()
```

<a id="sym-975309"></a>

## UE::Insights::NetworkingProfiler::DECLARE_LOG_CATEGORY_EXTERN

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/NetworkingProfilerManager.h, строка 24 · prototype

```
UE::Insights::NetworkingProfiler::DECLARE_LOG_CATEGORY_EXTERN(LogNetworkingProfiler,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-975310"></a>

## UE::Insights::NetworkingProfiler::FNetworkingProfilerManager::FNetworkingProfilerManager

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/NetworkingProfilerManager.h, строка 36 · prototype

```
UE::Insights::NetworkingProfiler::FNetworkingProfilerManager::FNetworkingProfilerManager(TSharedRef<FUICommandList> InCommandList)
```

[Разбор связанной реализации](symbols-0976.md#sym-975293)

Комментарий исходника

```
Creates the Networking Profiler manager, only one instance can exist.
```

<a id="sym-975311"></a>

## UE::Insights::NetworkingProfiler::FNetworkingProfilerManager::~FNetworkingProfilerManager

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/NetworkingProfilerManager.h, строка 39 · prototype

```
UE::Insights::NetworkingProfiler::FNetworkingProfilerManager::~FNetworkingProfilerManager()
```

[Разбор связанной реализации](symbols-0976.md#sym-975296)

Комментарий исходника

```
Virtual destructor.
```

<a id="sym-975312"></a>

## UE::Insights::NetworkingProfiler::FNetworkingProfilerManager::CreateInstance

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/NetworkingProfilerManager.h, строка 42 · prototype

```
TSharedPtr<FNetworkingProfilerManager> UE::Insights::NetworkingProfiler::FNetworkingProfilerManager::CreateInstance()
```

[Разбор связанной реализации](symbols-0976.md#sym-975292)

Комментарий исходника

```
Creates an instance of the Networking Profiler manager.
```

<a id="sym-975313"></a>

## UE::Insights::NetworkingProfiler::FNetworkingProfilerManager::Get

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/NetworkingProfilerManager.h, строка 51 · prototype

```
TSharedPtr<FNetworkingProfilerManager> UE::Insights::NetworkingProfiler::FNetworkingProfilerManager::Get()
```

[Разбор связанной реализации](symbols-0976.md#sym-975291)

Комментарий исходника

```
@return the global instance of the Networking Profiler manager.
This is an internal singleton and cannot be used outside TraceInsights.
For external use:
    IUnrealInsightsModule& Module = FModuleManager::Get().LoadModuleChecked<IUnrealInsightsModule>("TraceInsights");
    Module.GetNetworkingProfilerManager();
```

<a id="sym-975314"></a>

## UE::Insights::NetworkingProfiler::FNetworkingProfilerManager::IsAvailable

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/NetworkingProfilerManager.h, строка 53 · function

```
bool UE::Insights::NetworkingProfiler::FNetworkingProfilerManager::IsAvailable() const
```

AST · строки 53–53

```
53 Возвращает bIsAvailable
```

<a id="sym-975315"></a>

## UE::Insights::NetworkingProfiler::FNetworkingProfilerManager::Initialize

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/NetworkingProfilerManager.h, строка 58 · prototype

```
void UE::Insights::NetworkingProfiler::FNetworkingProfilerManager::Initialize(IUnrealInsightsModule & InsightsModule)
```

[Разбор связанной реализации](symbols-0976.md#sym-975294)

<a id="sym-975316"></a>

## UE::Insights::NetworkingProfiler::FNetworkingProfilerManager::Shutdown

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/NetworkingProfilerManager.h, строка 59 · prototype

```
void UE::Insights::NetworkingProfiler::FNetworkingProfilerManager::Shutdown()
```

[Разбор связанной реализации](symbols-0976.md#sym-975295)

<a id="sym-975317"></a>

## UE::Insights::NetworkingProfiler::FNetworkingProfilerManager::RegisterMajorTabs

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/NetworkingProfilerManager.h, строка 60 · prototype

```
void UE::Insights::NetworkingProfiler::FNetworkingProfilerManager::RegisterMajorTabs(IUnrealInsightsModule & InsightsModule)
```

[Разбор связанной реализации](symbols-0976.md#sym-975299)

<a id="sym-975318"></a>

## UE::Insights::NetworkingProfiler::FNetworkingProfilerManager::UnregisterMajorTabs

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/NetworkingProfilerManager.h, строка 61 · prototype

```
void UE::Insights::NetworkingProfiler::FNetworkingProfilerManager::UnregisterMajorTabs()
```

[Разбор связанной реализации](symbols-0976.md#sym-975300)

<a id="sym-975319"></a>

## UE::Insights::NetworkingProfiler::FNetworkingProfilerManager::GetCommandList

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/NetworkingProfilerManager.h, строка 66 · prototype

```
const TSharedRef<FUICommandList> UE::Insights::NetworkingProfiler::FNetworkingProfilerManager::GetCommandList() const
```

[Разбор связанной реализации](symbols-0976.md#sym-975304)

Комментарий исходника

```
@return UI command list for the Networking Profiler manager.
```

<a id="sym-975320"></a>

## UE::Insights::NetworkingProfiler::FNetworkingProfilerManager::GetCommands

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/NetworkingProfilerManager.h, строка 69 · prototype

```
const FNetworkingProfilerCommands & UE::Insights::NetworkingProfiler::FNetworkingProfilerManager::GetCommands()
```

[Разбор связанной реализации](symbols-0976.md#sym-975305)

Комментарий исходника

```
@return an instance of the Networking Profiler commands.
```

<a id="sym-975321"></a>

## UE::Insights::NetworkingProfiler::FNetworkingProfilerManager::GetActionManager

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/NetworkingProfilerManager.h, строка 72 · prototype

```
FNetworkingProfilerActionManager & UE::Insights::NetworkingProfiler::FNetworkingProfilerManager::GetActionManager()
```

[Разбор связанной реализации](symbols-0976.md#sym-975306)

Комментарий исходника

```
@return an instance of the Networking Profiler action manager.
```

<a id="sym-975322"></a>

## UE::Insights::NetworkingProfiler::FNetworkingProfilerManager::GetNumProfilerWindows

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/NetworkingProfilerManager.h, строка 75 · function

```
int32 UE::Insights::NetworkingProfiler::FNetworkingProfilerManager::GetNumProfilerWindows() const
```

Возвращает результат ProfilerWindows.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 75–78

```
77 Возвращает ProfilerWindows.Num()
```

<a id="sym-975323"></a>

## UE::Insights::NetworkingProfiler::FNetworkingProfilerManager::GetProfilerWindow

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/NetworkingProfilerManager.h, строка 84 · function

```
TSharedPtr<SNetworkingProfilerWindow> UE::Insights::NetworkingProfiler::FNetworkingProfilerManager::GetProfilerWindow(int32 Index) const
```

AST · строки 84–87

```
86 Возвращает (Index >= 0 && Index < ProfilerWindows.Num()) ? ProfilerWindows[Index].Pin() : nullptr
```

<a id="sym-975324"></a>

## UE::Insights::NetworkingProfiler::FNetworkingProfilerManager::GetProfilerWindowChecked

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/NetworkingProfilerManager.h, строка 88 · function

```
TSharedPtr<SNetworkingProfilerWindow> UE::Insights::NetworkingProfiler::FNetworkingProfilerManager::GetProfilerWindowChecked(int32 Index) const
```

AST · строки 88–91

```
90 Возвращает ProfilerWindows[Index].Pin()
```

<a id="sym-975325"></a>

## UE::Insights::NetworkingProfiler::FNetworkingProfilerManager::GetMajorTabId

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/NetworkingProfilerManager.h, строка 93 · function

```
const FName & UE::Insights::NetworkingProfiler::FNetworkingProfilerManager::GetMajorTabId() const
```

Границы Ctags · строки 93–93

```
93 Возвращает MajorTabId
```

<a id="sym-975326"></a>

## UE::Insights::NetworkingProfiler::FNetworkingProfilerManager::GetLogListingName

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/NetworkingProfilerManager.h, строка 94 · function

```
const FName & UE::Insights::NetworkingProfiler::FNetworkingProfilerManager::GetLogListingName() const
```

Границы Ctags · строки 94–94

```
94 Возвращает LogListingName
```

<a id="sym-975327"></a>

## UE::Insights::NetworkingProfiler::FNetworkingProfilerManager::OnSessionChanged

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/NetworkingProfilerManager.h, строка 96 · prototype

```
void UE::Insights::NetworkingProfiler::FNetworkingProfilerManager::OnSessionChanged()
```

[Разбор связанной реализации](symbols-0976.md#sym-975308)

<a id="sym-975328"></a>

## UE::Insights::NetworkingProfiler::FNetworkingProfilerManager::BindCommands

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/NetworkingProfilerManager.h, строка 100 · prototype

```
void UE::Insights::NetworkingProfiler::FNetworkingProfilerManager::BindCommands()
```

[Разбор связанной реализации](symbols-0976.md#sym-975297)

Комментарий исходника

```
Binds our UI commands to delegates.
```

<a id="sym-975329"></a>

## UE::Insights::NetworkingProfiler::FNetworkingProfilerManager::SpawnTab

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/NetworkingProfilerManager.h, строка 103 · prototype

```
TSharedRef<SDockTab> UE::Insights::NetworkingProfiler::FNetworkingProfilerManager::SpawnTab(const FSpawnTabArgs & Args)
```

[Разбор связанной реализации](symbols-0976.md#sym-975301)

Комментарий исходника

```
Called to spawn the Networking Profiler major tab.
```

<a id="sym-975330"></a>

## UE::Insights::NetworkingProfiler::FNetworkingProfilerManager::CanSpawnTab

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/NetworkingProfilerManager.h, строка 105 · prototype

```
bool UE::Insights::NetworkingProfiler::FNetworkingProfilerManager::CanSpawnTab(const FSpawnTabArgs & Args) const
```

[Разбор связанной реализации](symbols-0976.md#sym-975302)

<a id="sym-975331"></a>

## UE::Insights::NetworkingProfiler::FNetworkingProfilerManager::OnTabClosed

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/NetworkingProfilerManager.h, строка 108 · prototype

```
void UE::Insights::NetworkingProfiler::FNetworkingProfilerManager::OnTabClosed(TSharedRef<SDockTab> TabBeingClosed)
```

[Разбор связанной реализации](symbols-0976.md#sym-975303)

Комментарий исходника

```
Callback called when the Networking Profiler major tab is closed.
```

<a id="sym-975332"></a>

## UE::Insights::NetworkingProfiler::FNetworkingProfilerManager::Tick

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/NetworkingProfilerManager.h, строка 111 · prototype

```
bool UE::Insights::NetworkingProfiler::FNetworkingProfilerManager::Tick(float DeltaTime)
```

[Разбор связанной реализации](symbols-0976.md#sym-975307)

Комментарий исходника

```
Updates this manager, done through FCoreTicker.
```

<a id="sym-975333"></a>

## UE::Insights::NetworkingProfiler::FNetworkingProfilerManager::AddProfilerWindow

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/NetworkingProfilerManager.h, строка 113 · function

```
void UE::Insights::NetworkingProfiler::FNetworkingProfilerManager::AddProfilerWindow(const TSharedRef<SNetworkingProfilerWindow> & InProfilerWindow)
```

Передаёт управление ProfilerWindows.Add с аргументами InProfilerWindow. Сам вызов записан как отдельная инструкция.

AST · строки 113–116

```
115 Вызывает ProfilerWindows.Add(InProfilerWindow)
```

<a id="sym-975334"></a>

## UE::Insights::NetworkingProfiler::FNetworkingProfilerManager::RemoveProfilerWindow

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/NetworkingProfilerManager.h, строка 118 · function

```
void UE::Insights::NetworkingProfiler::FNetworkingProfilerManager::RemoveProfilerWindow(const TSharedRef<SNetworkingProfilerWindow> & InProfilerWindow)
```

Передаёт управление ProfilerWindows.Remove с аргументами InProfilerWindow. Сам вызов записан как отдельная инструкция.

AST · строки 118–121

```
120 Вызывает ProfilerWindows.Remove(InProfilerWindow)
```

<a id="sym-975335"></a>

## UE::Insights::NetworkingProfiler::FNetEventNodeSortingByEventType::FNetEventNodeSortingByEventType

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/ViewModels/NetEventGroupingAndSorting.cpp, строка 27 · function

```
UE::Insights::NetworkingProfiler::FNetEventNodeSortingByEventType::FNetEventNodeSortingByEventType(TSharedRef<FTableColumn> InColumnRef)
```

AST · строки 27–35

```
28 Инициализирует — : FTableCellValueSorter( FName(TEXT("ByEventType")), LOCTEXT("Sorting_ByEventType_Name", "By Type"), LOCTEXT("Sorting_ByEventType_Title", "Sort By Type"), LOCTEXT("Sorting_ByEventType_Desc", "Sort by event type."), InColumnRef)
34 Пустое тело функции.
```

<a id="sym-975336"></a>

## UE::Insights::NetworkingProfiler::FNetEventNodeSortingByEventType::Sort

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/ViewModels/NetEventGroupingAndSorting.cpp, строка 39 · function

```
void UE::Insights::NetworkingProfiler::FNetEventNodeSortingByEventType::Sort(TArray<FBaseTreeNodePtr> & NodesToSort,ESortMode SortMode) const
```

AST с фрагментами · строки 39–83

```
41 Если (SortMode == ESortMode::Ascending)
43   Вызывает NodesToSort.Sort([](const FBaseTreeNodePtr& A, const FBaseTreeNodePtr& B) -> bool { INSIGHTS_ENSURE(A.IsValid() && A->Is<FNetEventNode>()); const FNetEventNodePtr NetEventNodeA = StaticCastSharedPtr<FNetEventNode, FBaseTreeNode>(A); INSIGHTS_ENSURE(B.IsValid() && B->Is<FNetEventNode>()); const FNetEventNodePtr NetEventNodeB = StaticCastSharedPtr<FNetEventNode, FBaseTreeNode>(B); if (NetEventNodeA->GetType() == NetEventNodeB->GetType()) { INSIGHTS_DEFAULT_SORTING_NODES(A, B) } else { // Sort by net event type (ascending). return NetEventNodeA->GetType() < NetEventNodeB->GetType(); } })
62 Иначе
64   Вызывает NodesToSort.Sort([](const FBaseTreeNodePtr& A, const FBaseTreeNodePtr& B) -> bool { INSIGHTS_ENSURE(A.IsValid() && A->Is<FNetEventNode>()); const FNetEventNodePtr NetEventNodeA = StaticCastSharedPtr<FNetEventNode, FBaseTreeNode>(A); INSIGHTS_ENSURE(B.IsValid() && B->Is<FNetEventNode>()); const FNetEventNodePtr NetEventNodeB = StaticCastSharedPtr<FNetEventNode, FBaseTreeNode>(B); if (NetEventNodeA->GetType() == NetEventNodeB->GetType()) { INSIGHTS_DEFAULT_SORTING_NODES(A, B) } else { // Sort by net event type (descending). return NetEventNodeB->GetType() < NetEventNodeA->GetType(); } })
```

<a id="sym-975337"></a>

## UE::Insights::NetworkingProfiler::FNetEventNodeSortingByEventType::Sort::__anon21b4e6c90102

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/ViewModels/NetEventGroupingAndSorting.cpp, строка 44 · function

```
bool UE::Insights::NetworkingProfiler::FNetEventNodeSortingByEventType::Sort::__anon21b4e6c90102(const FBaseTreeNodePtr& A, const FBaseTreeNodePtr& B)
```

Лямбда AST с фрагментами · строки 44–60

```
43 Захват лямбды — []
45 Вызывает INSIGHTS_ENSURE(A.IsValid() && A->Is<FNetEventNode>())
46 Объявляет — const FNetEventNodePtr NetEventNodeA = StaticCastSharedPtr<FNetEventNode, FBaseTreeNode>(A);
48 Вызывает INSIGHTS_ENSURE(B.IsValid() && B->Is<FNetEventNode>())
49 Объявляет — const FNetEventNodePtr NetEventNodeB = StaticCastSharedPtr<FNetEventNode, FBaseTreeNode>(B);
51 Если (NetEventNodeA->GetType() == NetEventNodeB->GetType())
53   Вызывает INSIGHTS_DEFAULT_SORTING_NODES(A, B)
55 Иначе
58   Возвращает NetEventNodeA->GetType() < NetEventNodeB->GetType()
```

<a id="sym-975338"></a>

## UE::Insights::NetworkingProfiler::FNetEventNodeSortingByEventType::Sort::__anon21b4e6c90202

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/ViewModels/NetEventGroupingAndSorting.cpp, строка 65 · function

```
bool UE::Insights::NetworkingProfiler::FNetEventNodeSortingByEventType::Sort::__anon21b4e6c90202(const FBaseTreeNodePtr& A, const FBaseTreeNodePtr& B)
```

Лямбда AST с фрагментами · строки 65–81

```
64 Захват лямбды — []
66 Вызывает INSIGHTS_ENSURE(A.IsValid() && A->Is<FNetEventNode>())
67 Объявляет — const FNetEventNodePtr NetEventNodeA = StaticCastSharedPtr<FNetEventNode, FBaseTreeNode>(A);
69 Вызывает INSIGHTS_ENSURE(B.IsValid() && B->Is<FNetEventNode>())
70 Объявляет — const FNetEventNodePtr NetEventNodeB = StaticCastSharedPtr<FNetEventNode, FBaseTreeNode>(B);
72 Если (NetEventNodeA->GetType() == NetEventNodeB->GetType())
74   Вызывает INSIGHTS_DEFAULT_SORTING_NODES(A, B)
76 Иначе
79   Возвращает NetEventNodeB->GetType() < NetEventNodeA->GetType()
```

<a id="sym-975339"></a>

## UE::Insights::NetworkingProfiler::FNetEventNodeSortingByInstanceCount::FNetEventNodeSortingByInstanceCount

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/ViewModels/NetEventGroupingAndSorting.cpp, строка 89 · function

```
UE::Insights::NetworkingProfiler::FNetEventNodeSortingByInstanceCount::FNetEventNodeSortingByInstanceCount(TSharedRef<FTableColumn> InColumnRef)
```

AST · строки 89–97

```
90 Инициализирует — : FTableCellValueSorter( FName(TEXT("ByInstanceCount")), LOCTEXT("Sorting_ByInstanceCount_Name", "By Instance Count"), LOCTEXT("Sorting_ByInstanceCount_Title", "Sort By Instance Count"), LOCTEXT("Sorting_ByInstanceCount_Desc", "Sort by aggregated instance count."), InColumnRef)
96 Пустое тело функции.
```

<a id="sym-975340"></a>

## UE::Insights::NetworkingProfiler::FNetEventNodeSortingByInstanceCount::Sort

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/ViewModels/NetEventGroupingAndSorting.cpp, строка 101 · function

```
void UE::Insights::NetworkingProfiler::FNetEventNodeSortingByInstanceCount::Sort(TArray<FBaseTreeNodePtr> & NodesToSort,ESortMode SortMode) const
```

AST с фрагментами · строки 101–149

```
103 Если (SortMode == ESortMode::Ascending)
105   Вызывает NodesToSort.Sort([](const FBaseTreeNodePtr& A, const FBaseTreeNodePtr& B) -> bool { INSIGHTS_ENSURE(A.IsValid() && A->Is<FNetEventNode>()); const FNetEventNodePtr NetEventNodeA = StaticCastSharedPtr<FNetEventNode, FBaseTreeNode>(A); const uint64 ValueA = NetEventNodeA->GetAggregatedStats().InstanceCount; INSIGHTS_ENSURE(B.IsValid() && B->Is<FNetEventNode>()); const FNetEventNodePtr NetEventNodeB = StaticCastSharedPtr<FNetEventNode, FBaseTreeNode>(B); const uint64 ValueB = NetEventNodeB->GetAggregatedStats().InstanceCount; if (ValueA == ValueB) { INSIGHTS_DEFAULT_SORTING_NODES(A, B) } else { // Sort by instance count (ascending). return ValueA < ValueB; } })
126 Иначе
128   Вызывает NodesToSort.Sort([](const FBaseTreeNodePtr& A, const FBaseTreeNodePtr& B) -> bool { INSIGHTS_ENSURE(A.IsValid() && A->Is<FNetEventNode>()); const FNetEventNodePtr NetEventNodeA = StaticCastSharedPtr<FNetEventNode, FBaseTreeNode>(A); const uint64 ValueA = NetEventNodeA->GetAggregatedStats().InstanceCount; INSIGHTS_ENSURE(B.IsValid() && B->Is<FNetEventNode>()); const FNetEventNodePtr NetEventNodeB = StaticCastSharedPtr<FNetEventNode, FBaseTreeNode>(B); const uint64 ValueB = NetEventNodeB->GetAggregatedStats().InstanceCount; if (ValueA == ValueB) { INSIGHTS_DEFAULT_SORTING_NODES(A, B) } else { // Sort by instance count (descending). return ValueB < ValueA; } })
```

<a id="sym-975341"></a>

## UE::Insights::NetworkingProfiler::FNetEventNodeSortingByInstanceCount::Sort::__anon21b4e6c90302

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/ViewModels/NetEventGroupingAndSorting.cpp, строка 106 · function

```
bool UE::Insights::NetworkingProfiler::FNetEventNodeSortingByInstanceCount::Sort::__anon21b4e6c90302(const FBaseTreeNodePtr& A, const FBaseTreeNodePtr& B)
```

Лямбда AST с фрагментами · строки 106–124

```
105 Захват лямбды — []
107 Вызывает INSIGHTS_ENSURE(A.IsValid() && A->Is<FNetEventNode>())
108 Объявляет — const FNetEventNodePtr NetEventNodeA = StaticCastSharedPtr<FNetEventNode, FBaseTreeNode>(A);
109 Объявляет — const uint64 ValueA = NetEventNodeA->GetAggregatedStats().InstanceCount;
111 Вызывает INSIGHTS_ENSURE(B.IsValid() && B->Is<FNetEventNode>())
112 Объявляет — const FNetEventNodePtr NetEventNodeB = StaticCastSharedPtr<FNetEventNode, FBaseTreeNode>(B);
113 Объявляет — const uint64 ValueB = NetEventNodeB->GetAggregatedStats().InstanceCount;
115 Если (ValueA == ValueB)
117   Вызывает INSIGHTS_DEFAULT_SORTING_NODES(A, B)
119 Иначе
122   Возвращает ValueA < ValueB
```

<a id="sym-975342"></a>

## UE::Insights::NetworkingProfiler::FNetEventNodeSortingByInstanceCount::Sort::__anon21b4e6c90402

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/ViewModels/NetEventGroupingAndSorting.cpp, строка 129 · function

```
bool UE::Insights::NetworkingProfiler::FNetEventNodeSortingByInstanceCount::Sort::__anon21b4e6c90402(const FBaseTreeNodePtr& A, const FBaseTreeNodePtr& B)
```

Лямбда AST с фрагментами · строки 129–147

```
128 Захват лямбды — []
130 Вызывает INSIGHTS_ENSURE(A.IsValid() && A->Is<FNetEventNode>())
131 Объявляет — const FNetEventNodePtr NetEventNodeA = StaticCastSharedPtr<FNetEventNode, FBaseTreeNode>(A);
132 Объявляет — const uint64 ValueA = NetEventNodeA->GetAggregatedStats().InstanceCount;
134 Вызывает INSIGHTS_ENSURE(B.IsValid() && B->Is<FNetEventNode>())
135 Объявляет — const FNetEventNodePtr NetEventNodeB = StaticCastSharedPtr<FNetEventNode, FBaseTreeNode>(B);
136 Объявляет — const uint64 ValueB = NetEventNodeB->GetAggregatedStats().InstanceCount;
138 Если (ValueA == ValueB)
140   Вызывает INSIGHTS_DEFAULT_SORTING_NODES(A, B)
142 Иначе
145   Возвращает ValueB < ValueA
```

<a id="sym-975343"></a>

## UE::Insights::NetworkingProfiler::FNetEventNodeSortingByTotalInclusiveSize::FNetEventNodeSortingByTotalInclusiveSize

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/ViewModels/NetEventGroupingAndSorting.cpp, строка 155 · function

```
UE::Insights::NetworkingProfiler::FNetEventNodeSortingByTotalInclusiveSize::FNetEventNodeSortingByTotalInclusiveSize(TSharedRef<FTableColumn> InColumnRef)
```

AST · строки 155–163

```
156 Инициализирует — : FTableCellValueSorter( FName(TEXT("ByTotalInclusiveSize")), LOCTEXT("Sorting_ByTotalInclusiveSize_Name", "By Total Inclusive Size"), LOCTEXT("Sorting_ByTotalInclusiveSize_Title", "Sort By Total Inclusive Size"), LOCTEXT("Sorting_ByTotalInclusiveSize_Desc", "Sort by aggregated total inclusive size."), InColumnRef)
162 Пустое тело функции.
```

<a id="sym-975344"></a>

## UE::Insights::NetworkingProfiler::FNetEventNodeSortingByTotalInclusiveSize::Sort

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/ViewModels/NetEventGroupingAndSorting.cpp, строка 167 · function

```
void UE::Insights::NetworkingProfiler::FNetEventNodeSortingByTotalInclusiveSize::Sort(TArray<FBaseTreeNodePtr> & NodesToSort,ESortMode SortMode) const
```

AST с фрагментами · строки 167–215

```
169 Если (SortMode == ESortMode::Ascending)
171   Вызывает NodesToSort.Sort([](const FBaseTreeNodePtr& A, const FBaseTreeNodePtr& B) -> bool { INSIGHTS_ENSURE(A.IsValid() && A->Is<FNetEventNode>()); const FNetEventNodePtr NetEventNodeA = StaticCastSharedPtr<FNetEventNode, FBaseTreeNode>(A); const uint32 ValueA = NetEventNodeA->GetAggregatedStats().TotalInclusive; INSIGHTS_ENSURE(B.IsValid() && B->Is<FNetEventNode>()); const FNetEventNodePtr NetEventNodeB = StaticCastSharedPtr<FNetEventNode, FBaseTreeNode>(B); const uint32 ValueB = NetEventNodeB->GetAggregatedStats().TotalInclusive; if (ValueA == ValueB) { INSIGHTS_DEFAULT_SORTING_NODES(A, B) } else { // Sort by total inclusive size (ascending). return ValueA < ValueB; } })
192 Иначе
194   Вызывает NodesToSort.Sort([](const FBaseTreeNodePtr& A, const FBaseTreeNodePtr& B) -> bool { INSIGHTS_ENSURE(A.IsValid() && A->Is<FNetEventNode>()); const FNetEventNodePtr NetEventNodeA = StaticCastSharedPtr<FNetEventNode, FBaseTreeNode>(A); const uint32 ValueA = NetEventNodeA->GetAggregatedStats().TotalInclusive; INSIGHTS_ENSURE(B.IsValid() && B->Is<FNetEventNode>()); const FNetEventNodePtr NetEventNodeB = StaticCastSharedPtr<FNetEventNode, FBaseTreeNode>(B); const uint32 ValueB = NetEventNodeB->GetAggregatedStats().TotalInclusive; if (ValueA == ValueB) { INSIGHTS_DEFAULT_SORTING_NODES(A, B) } else { // Sort by total inclusive size (descending). return ValueB < ValueA; } })
```

<a id="sym-975345"></a>

## UE::Insights::NetworkingProfiler::FNetEventNodeSortingByTotalInclusiveSize::Sort::__anon21b4e6c90502

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/ViewModels/NetEventGroupingAndSorting.cpp, строка 172 · function

```
bool UE::Insights::NetworkingProfiler::FNetEventNodeSortingByTotalInclusiveSize::Sort::__anon21b4e6c90502(const FBaseTreeNodePtr& A, const FBaseTreeNodePtr& B)
```

Лямбда AST с фрагментами · строки 172–190

```
171 Захват лямбды — []
173 Вызывает INSIGHTS_ENSURE(A.IsValid() && A->Is<FNetEventNode>())
174 Объявляет — const FNetEventNodePtr NetEventNodeA = StaticCastSharedPtr<FNetEventNode, FBaseTreeNode>(A);
175 Объявляет — const uint32 ValueA = NetEventNodeA->GetAggregatedStats().TotalInclusive;
177 Вызывает INSIGHTS_ENSURE(B.IsValid() && B->Is<FNetEventNode>())
178 Объявляет — const FNetEventNodePtr NetEventNodeB = StaticCastSharedPtr<FNetEventNode, FBaseTreeNode>(B);
179 Объявляет — const uint32 ValueB = NetEventNodeB->GetAggregatedStats().TotalInclusive;
181 Если (ValueA == ValueB)
183   Вызывает INSIGHTS_DEFAULT_SORTING_NODES(A, B)
185 Иначе
188   Возвращает ValueA < ValueB
```

<a id="sym-975346"></a>

## UE::Insights::NetworkingProfiler::FNetEventNodeSortingByTotalInclusiveSize::Sort::__anon21b4e6c90602

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/ViewModels/NetEventGroupingAndSorting.cpp, строка 195 · function

```
bool UE::Insights::NetworkingProfiler::FNetEventNodeSortingByTotalInclusiveSize::Sort::__anon21b4e6c90602(const FBaseTreeNodePtr& A, const FBaseTreeNodePtr& B)
```

Лямбда AST с фрагментами · строки 195–213

```
194 Захват лямбды — []
196 Вызывает INSIGHTS_ENSURE(A.IsValid() && A->Is<FNetEventNode>())
197 Объявляет — const FNetEventNodePtr NetEventNodeA = StaticCastSharedPtr<FNetEventNode, FBaseTreeNode>(A);
198 Объявляет — const uint32 ValueA = NetEventNodeA->GetAggregatedStats().TotalInclusive;
200 Вызывает INSIGHTS_ENSURE(B.IsValid() && B->Is<FNetEventNode>())
201 Объявляет — const FNetEventNodePtr NetEventNodeB = StaticCastSharedPtr<FNetEventNode, FBaseTreeNode>(B);
202 Объявляет — const uint32 ValueB = NetEventNodeB->GetAggregatedStats().TotalInclusive;
204 Если (ValueA == ValueB)
206   Вызывает INSIGHTS_DEFAULT_SORTING_NODES(A, B)
208 Иначе
211   Возвращает ValueB < ValueA
```

<a id="sym-975347"></a>

## UE::Insights::NetworkingProfiler::FNetEventNodeSortingByTotalExclusiveSize::FNetEventNodeSortingByTotalExclusiveSize

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/ViewModels/NetEventGroupingAndSorting.cpp, строка 221 · function

```
UE::Insights::NetworkingProfiler::FNetEventNodeSortingByTotalExclusiveSize::FNetEventNodeSortingByTotalExclusiveSize(TSharedRef<FTableColumn> InColumnRef)
```

AST · строки 221–229

```
222 Инициализирует — : FTableCellValueSorter( FName(TEXT("ByTotalExclusiveSize")), LOCTEXT("Sorting_ByTotalExclusiveSize_Name", "By Total Exclusive Size"), LOCTEXT("Sorting_ByTotalExclusiveSize_Title", "Sort By Total Exclusive Size"), LOCTEXT("Sorting_ByTotalExclusiveSize_Desc", "Sort by aggregated total exclusive size."), InColumnRef)
228 Пустое тело функции.
```

<a id="sym-975348"></a>

## UE::Insights::NetworkingProfiler::FNetEventNodeSortingByTotalExclusiveSize::Sort

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/ViewModels/NetEventGroupingAndSorting.cpp, строка 233 · function

```
void UE::Insights::NetworkingProfiler::FNetEventNodeSortingByTotalExclusiveSize::Sort(TArray<FBaseTreeNodePtr> & NodesToSort,ESortMode SortMode) const
```

AST с фрагментами · строки 233–281

```
235 Если (SortMode == ESortMode::Ascending)
237   Вызывает NodesToSort.Sort([](const FBaseTreeNodePtr& A, const FBaseTreeNodePtr& B) -> bool { INSIGHTS_ENSURE(A.IsValid() && A->Is<FNetEventNode>()); const FNetEventNodePtr NetEventNodeA = StaticCastSharedPtr<FNetEventNode, FBaseTreeNode>(A); const uint32 ValueA = NetEventNodeA->GetAggregatedStats().TotalExclusive; INSIGHTS_ENSURE(B.IsValid() && B->Is<FNetEventNode>()); const FNetEventNodePtr NetEventNodeB = StaticCastSharedPtr<FNetEventNode, FBaseTreeNode>(B); const uint32 ValueB = NetEventNodeB->GetAggregatedStats().TotalExclusive; if (ValueA == ValueB) { INSIGHTS_DEFAULT_SORTING_NODES(A, B) } else { // Sort by total exclusive size (ascending). return ValueA < ValueB; } })
258 Иначе
260   Вызывает NodesToSort.Sort([](const FBaseTreeNodePtr& A, const FBaseTreeNodePtr& B) -> bool { INSIGHTS_ENSURE(A.IsValid() && A->Is<FNetEventNode>()); const FNetEventNodePtr NetEventNodeA = StaticCastSharedPtr<FNetEventNode, FBaseTreeNode>(A); const uint32 ValueA = NetEventNodeA->GetAggregatedStats().TotalExclusive; INSIGHTS_ENSURE(B.IsValid() && B->Is<FNetEventNode>()); const FNetEventNodePtr NetEventNodeB = StaticCastSharedPtr<FNetEventNode, FBaseTreeNode>(B); const uint32 ValueB = NetEventNodeB->GetAggregatedStats().TotalExclusive; if (ValueA == ValueB) { INSIGHTS_DEFAULT_SORTING_NODES(A, B) } else { // Sort by total exclusive size (descending). return ValueB < ValueA; } })
```

<a id="sym-975349"></a>

## UE::Insights::NetworkingProfiler::FNetEventNodeSortingByTotalExclusiveSize::Sort::__anon21b4e6c90702

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/ViewModels/NetEventGroupingAndSorting.cpp, строка 238 · function

```
bool UE::Insights::NetworkingProfiler::FNetEventNodeSortingByTotalExclusiveSize::Sort::__anon21b4e6c90702(const FBaseTreeNodePtr& A, const FBaseTreeNodePtr& B)
```

Лямбда AST с фрагментами · строки 238–256

```
237 Захват лямбды — []
239 Вызывает INSIGHTS_ENSURE(A.IsValid() && A->Is<FNetEventNode>())
240 Объявляет — const FNetEventNodePtr NetEventNodeA = StaticCastSharedPtr<FNetEventNode, FBaseTreeNode>(A);
241 Объявляет — const uint32 ValueA = NetEventNodeA->GetAggregatedStats().TotalExclusive;
243 Вызывает INSIGHTS_ENSURE(B.IsValid() && B->Is<FNetEventNode>())
244 Объявляет — const FNetEventNodePtr NetEventNodeB = StaticCastSharedPtr<FNetEventNode, FBaseTreeNode>(B);
245 Объявляет — const uint32 ValueB = NetEventNodeB->GetAggregatedStats().TotalExclusive;
247 Если (ValueA == ValueB)
249   Вызывает INSIGHTS_DEFAULT_SORTING_NODES(A, B)
251 Иначе
254   Возвращает ValueA < ValueB
```

<a id="sym-975350"></a>

## UE::Insights::NetworkingProfiler::FNetEventNodeSortingByTotalExclusiveSize::Sort::__anon21b4e6c90802

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/ViewModels/NetEventGroupingAndSorting.cpp, строка 261 · function

```
bool UE::Insights::NetworkingProfiler::FNetEventNodeSortingByTotalExclusiveSize::Sort::__anon21b4e6c90802(const FBaseTreeNodePtr& A, const FBaseTreeNodePtr& B)
```

Лямбда AST с фрагментами · строки 261–279

```
260 Захват лямбды — []
262 Вызывает INSIGHTS_ENSURE(A.IsValid() && A->Is<FNetEventNode>())
263 Объявляет — const FNetEventNodePtr NetEventNodeA = StaticCastSharedPtr<FNetEventNode, FBaseTreeNode>(A);
264 Объявляет — const uint32 ValueA = NetEventNodeA->GetAggregatedStats().TotalExclusive;
266 Вызывает INSIGHTS_ENSURE(B.IsValid() && B->Is<FNetEventNode>())
267 Объявляет — const FNetEventNodePtr NetEventNodeB = StaticCastSharedPtr<FNetEventNode, FBaseTreeNode>(B);
268 Объявляет — const uint32 ValueB = NetEventNodeB->GetAggregatedStats().TotalExclusive;
270 Если (ValueA == ValueB)
272   Вызывает INSIGHTS_DEFAULT_SORTING_NODES(A, B)
274 Иначе
277   Возвращает ValueB < ValueA
```

<a id="sym-975351"></a>

## UE::Insights::NetworkingProfiler::FNetEventNodeSortingByEventType::FNetEventNodeSortingByEventType

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/ViewModels/NetEventGroupingAndSorting.h, строка 25 · prototype

```
UE::Insights::NetworkingProfiler::FNetEventNodeSortingByEventType::FNetEventNodeSortingByEventType(TSharedRef<FTableColumn> InColumnRef)
```

[Разбор связанной реализации](symbols-0976.md#sym-975335)

<a id="sym-975352"></a>

## UE::Insights::NetworkingProfiler::FNetEventNodeSortingByEventType::Sort

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/ViewModels/NetEventGroupingAndSorting.h, строка 27 · prototype

```
void UE::Insights::NetworkingProfiler::FNetEventNodeSortingByEventType::Sort(TArray<FBaseTreeNodePtr> & NodesToSort,ESortMode SortMode) const
```

[Разбор связанной реализации](symbols-0976.md#sym-975336)

<a id="sym-975353"></a>

## UE::Insights::NetworkingProfiler::FNetEventNodeSortingByInstanceCount::FNetEventNodeSortingByInstanceCount

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/ViewModels/NetEventGroupingAndSorting.h, строка 35 · prototype

```
UE::Insights::NetworkingProfiler::FNetEventNodeSortingByInstanceCount::FNetEventNodeSortingByInstanceCount(TSharedRef<FTableColumn> InColumnRef)
```

[Разбор связанной реализации](symbols-0976.md#sym-975339)

<a id="sym-975354"></a>

## UE::Insights::NetworkingProfiler::FNetEventNodeSortingByInstanceCount::Sort

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/ViewModels/NetEventGroupingAndSorting.h, строка 37 · prototype

```
void UE::Insights::NetworkingProfiler::FNetEventNodeSortingByInstanceCount::Sort(TArray<FBaseTreeNodePtr> & NodesToSort,ESortMode SortMode) const
```

[Разбор связанной реализации](symbols-0976.md#sym-975340)

<a id="sym-975355"></a>

## UE::Insights::NetworkingProfiler::FNetEventNodeSortingByTotalInclusiveSize::FNetEventNodeSortingByTotalInclusiveSize

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/ViewModels/NetEventGroupingAndSorting.h, строка 45 · prototype

```
UE::Insights::NetworkingProfiler::FNetEventNodeSortingByTotalInclusiveSize::FNetEventNodeSortingByTotalInclusiveSize(TSharedRef<FTableColumn> InColumnRef)
```

[Разбор связанной реализации](symbols-0976.md#sym-975343)

<a id="sym-975356"></a>

## UE::Insights::NetworkingProfiler::FNetEventNodeSortingByTotalInclusiveSize::Sort

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/ViewModels/NetEventGroupingAndSorting.h, строка 47 · prototype

```
void UE::Insights::NetworkingProfiler::FNetEventNodeSortingByTotalInclusiveSize::Sort(TArray<FBaseTreeNodePtr> & NodesToSort,ESortMode SortMode) const
```

[Разбор связанной реализации](symbols-0976.md#sym-975344)

<a id="sym-975357"></a>

## UE::Insights::NetworkingProfiler::FNetEventNodeSortingByTotalExclusiveSize::FNetEventNodeSortingByTotalExclusiveSize

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/ViewModels/NetEventGroupingAndSorting.h, строка 55 · prototype

```
UE::Insights::NetworkingProfiler::FNetEventNodeSortingByTotalExclusiveSize::FNetEventNodeSortingByTotalExclusiveSize(TSharedRef<FTableColumn> InColumnRef)
```

[Разбор связанной реализации](symbols-0976.md#sym-975347)

<a id="sym-975358"></a>

## UE::Insights::NetworkingProfiler::FNetEventNodeSortingByTotalExclusiveSize::Sort

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/ViewModels/NetEventGroupingAndSorting.h, строка 57 · prototype

```
void UE::Insights::NetworkingProfiler::FNetEventNodeSortingByTotalExclusiveSize::Sort(TArray<FBaseTreeNodePtr> & NodesToSort,ESortMode SortMode) const
```

[Разбор связанной реализации](symbols-0976.md#sym-975348)

<a id="sym-975359"></a>

## UE::Insights::NetworkingProfiler::INSIGHTS_IMPLEMENT_RTTI

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/ViewModels/NetEventNode.cpp, строка 10 · function

```
UE::Insights::NetworkingProfiler::INSIGHTS_IMPLEMENT_RTTI(FNetEventNode)
```

Границы Ctags · строки 10–17

```
16 Записывает в AggregatedStats значение TraceServices::FNetProfilerAggregatedStats()
```

<a id="sym-975360"></a>

## UE::Insights::NetworkingProfiler::FNetEventNode::SetAggregatedStats

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/ViewModels/NetEventNode.cpp, строка 21 · function

```
void UE::Insights::NetworkingProfiler::FNetEventNode::SetAggregatedStats(const TraceServices::FNetProfilerAggregatedStats & InAggregatedStats)
```

Выполняет присваивание AggregatedStats из InAggregatedStats. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 21–24

```
23 Записывает в AggregatedStats значение InAggregatedStats
```

<a id="sym-975361"></a>

## UE::Insights::NetworkingProfiler::FNetEventNode::FNetEventNode

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/ViewModels/NetEventNode.h, строка 62 · function

```
UE::Insights::NetworkingProfiler::FNetEventNode::FNetEventNode(uint32 InEventTypeIndex,const FName InName,ENetEventNodeType InType,uint32 InLevel)
```

AST · строки 62–69

```
63 Инициализирует — : FBaseTreeNode(InName, InType == ENetEventNodeType::Group) , EventTypeIndex(InEventTypeIndex) , Type(InType) , Level(InLevel)
68 Вызывает ResetAggregatedStats()
```

<a id="sym-975362"></a>

## UE::Insights::NetworkingProfiler::FNetEventNode::FNetEventNode

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/ViewModels/NetEventNode.h, строка 72 · function

```
UE::Insights::NetworkingProfiler::FNetEventNode::FNetEventNode(const FName InGroupName)
```

AST · строки 72–79

```
73 Инициализирует — : FBaseTreeNode(InGroupName, true) , EventTypeIndex(InvalidEventTypeIndex) , Type(ENetEventNodeType::Group) , Level(0)
78 Вызывает ResetAggregatedStats()
```

<a id="sym-975363"></a>

## UE::Insights::NetworkingProfiler::FNetEventNode::GetEventTypeIndex

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/ViewModels/NetEventNode.h, строка 81 · function

```
uint32 UE::Insights::NetworkingProfiler::FNetEventNode::GetEventTypeIndex() const
```

AST · строки 81–81

```
81 Возвращает EventTypeIndex
```

<a id="sym-975364"></a>

## UE::Insights::NetworkingProfiler::FNetEventNode::GetType

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/ViewModels/NetEventNode.h, строка 86 · function

```
ENetEventNodeType UE::Insights::NetworkingProfiler::FNetEventNode::GetType() const
```

AST · строки 86–86

```
86 Возвращает Type
```

<a id="sym-975365"></a>

## UE::Insights::NetworkingProfiler::FNetEventNode::SetLevel

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/ViewModels/NetEventNode.h, строка 88 · function

```
void UE::Insights::NetworkingProfiler::FNetEventNode::SetLevel(uint32 InLevel) const
```

AST · строки 88–88

```
88 Завершает вызов без значения
```

<a id="sym-975366"></a>

## UE::Insights::NetworkingProfiler::FNetEventNode::GetLevel

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/ViewModels/NetEventNode.h, строка 89 · function

```
uint32 UE::Insights::NetworkingProfiler::FNetEventNode::GetLevel() const
```

AST · строки 89–89

```
89 Возвращает Level
```

<a id="sym-975367"></a>

## UE::Insights::NetworkingProfiler::FNetEventNode::GetAggregatedStats

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/ViewModels/NetEventNode.h, строка 94 · function

```
const TraceServices::FNetProfilerAggregatedStats & UE::Insights::NetworkingProfiler::FNetEventNode::GetAggregatedStats() const
```

Границы Ctags · строки 94–94

```
94 Возвращает AggregatedStats
```

<a id="sym-975368"></a>

## UE::Insights::NetworkingProfiler::FNetEventNode::ResetAggregatedStats

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/ViewModels/NetEventNode.h, строка 96 · prototype

```
void UE::Insights::NetworkingProfiler::FNetEventNode::ResetAggregatedStats()
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 68](symbols-0976.md#sym-975361) · [строка 78](symbols-0976.md#sym-975362)

<a id="sym-975369"></a>

## UE::Insights::NetworkingProfiler::FNetEventNode::SetAggregatedStats

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/ViewModels/NetEventNode.h, строка 97 · prototype

```
void UE::Insights::NetworkingProfiler::FNetEventNode::SetAggregatedStats(const TraceServices::FNetProfilerAggregatedStats & AggregatedStats)
```

[Разбор связанной реализации](symbols-0976.md#sym-975360)

<a id="sym-975370"></a>

## UE::Insights::NetworkingProfiler::NetEventNodeTypeHelper::ToText

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/ViewModels/NetEventNodeHelper.cpp, строка 17 · function

```
FText UE::Insights::NetworkingProfiler::NetEventNodeTypeHelper::ToText(const ENetEventNodeType NodeType)
```

AST · строки 17–26

```
19 Операция — static_assert(static_cast<int>(ENetEventNodeType::InvalidOrMax) == 2, "Not all cases are handled in switch below!?");
20 Выбор ветви — switch (NodeType)
22   Ветка ENetEventNodeType::NetEvent
22     Возвращает LOCTEXT("Type_Name_NetEvent", "Net Event")
23   Ветка ENetEventNodeType::Group
23     Возвращает LOCTEXT("Type_Name_Group", "Group")
24   Ветка default
24     Возвращает LOCTEXT("InvalidOrMax", "InvalidOrMax")
```

<a id="sym-975371"></a>

## UE::Insights::NetworkingProfiler::NetEventNodeTypeHelper::ToDescription

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/ViewModels/NetEventNodeHelper.cpp, строка 30 · function

```
FText UE::Insights::NetworkingProfiler::NetEventNodeTypeHelper::ToDescription(const ENetEventNodeType NodeType)
```

AST · строки 30–39

```
32 Операция — static_assert(static_cast<int>(ENetEventNodeType::InvalidOrMax) == 2, "Not all cases are handled in switch below!?");
33 Выбор ветви — switch (NodeType)
35   Ветка ENetEventNodeType::NetEvent
35     Возвращает LOCTEXT("Type_Desc_NetEvent", "Net event")
36   Ветка ENetEventNodeType::Group
36     Возвращает LOCTEXT("Type_Desc_Group", "Group node")
37   Ветка default
37     Возвращает LOCTEXT("InvalidOrMax", "InvalidOrMax")
```

<a id="sym-975372"></a>

## UE::Insights::NetworkingProfiler::NetEventNodeTypeHelper::GetIconForGroup

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/ViewModels/NetEventNodeHelper.cpp, строка 43 · function

```
const FSlateBrush * UE::Insights::NetworkingProfiler::NetEventNodeTypeHelper::GetIconForGroup()
```

Возвращает результат FInsightsStyle::GetBrush с аргументами "Icons.Group.TreeItem". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 43–46

```
45 Возвращает FInsightsStyle::GetBrush("Icons.Group.TreeItem")
```

<a id="sym-975373"></a>

## UE::Insights::NetworkingProfiler::NetEventNodeTypeHelper::GetIconForNetEventNodeType

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/ViewModels/NetEventNodeHelper.cpp, строка 50 · function

```
const FSlateBrush * UE::Insights::NetworkingProfiler::NetEventNodeTypeHelper::GetIconForNetEventNodeType(const ENetEventNodeType NodeType)
```

AST · строки 50–59

```
52 Операция — static_assert(static_cast<int>(ENetEventNodeType::InvalidOrMax) == 2, "Not all cases are handled in switch below!?");
53 Выбор ветви — switch (NodeType)
55   Ветка ENetEventNodeType::NetEvent
55     Возвращает FInsightsStyle::GetBrush("Icons.NetEvent.TreeItem")
56   Ветка ENetEventNodeType::Group
56     Возвращает FInsightsStyle::GetBrush("Icons.Group.TreeItem")
57   Ветка default
57     Возвращает nullptr
```

<a id="sym-975374"></a>

## UE::Insights::NetworkingProfiler::NetEventNodeGroupingHelper::ToText

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/ViewModels/NetEventNodeHelper.cpp, строка 65 · function

```
FText UE::Insights::NetworkingProfiler::NetEventNodeGroupingHelper::ToText(const ENetEventGroupingMode GroupingMode)
```

AST · строки 65–76

```
67 Операция — static_assert(static_cast<int>(ENetEventGroupingMode::InvalidOrMax) == 4, "Not all cases are handled in switch below!?");
68 Выбор ветви — switch (GroupingMode)
70   Ветка ENetEventGroupingMode::Flat
70     Возвращает LOCTEXT("Grouping_Name_Flat", "Flat")
71   Ветка ENetEventGroupingMode::ByName
71     Возвращает LOCTEXT("Grouping_Name_ByName", "Name")
72   Ветка ENetEventGroupingMode::ByType
72     Возвращает LOCTEXT("Grouping_Name_ByType", "Event Type")
73   Ветка ENetEventGroupingMode::ByLevel
73     Возвращает LOCTEXT("Grouping_Name_ByLevel", "Level")
74   Ветка default
74     Возвращает LOCTEXT("InvalidOrMax", "InvalidOrMax")
```

<a id="sym-975375"></a>

## UE::Insights::NetworkingProfiler::NetEventNodeGroupingHelper::ToDescription

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/ViewModels/NetEventNodeHelper.cpp, строка 80 · function

```
FText UE::Insights::NetworkingProfiler::NetEventNodeGroupingHelper::ToDescription(const ENetEventGroupingMode GroupingMode)
```

AST · строки 80–91

```
82 Операция — static_assert(static_cast<int>(ENetEventGroupingMode::InvalidOrMax) == 4, "Not all cases are handled in switch below!?");
83 Выбор ветви — switch (GroupingMode)
85   Ветка ENetEventGroupingMode::Flat
85     Возвращает LOCTEXT("Grouping_Desc_Flat", "Creates a single group. Includes all net events.")
86   Ветка ENetEventGroupingMode::ByName
86     Возвращает LOCTEXT("Grouping_Desc_ByName", "Creates one group for one letter.")
87   Ветка ENetEventGroupingMode::ByType
87     Возвращает LOCTEXT("Grouping_Desc_ByType", "Creates one group for each net event type.")
88   Ветка ENetEventGroupingMode::ByLevel
88     Возвращает LOCTEXT("Grouping_Desc_ByLevel", "Creates one group for each level.")
89   Ветка default
89     Возвращает LOCTEXT("InvalidOrMax", "InvalidOrMax")
```

<a id="sym-975376"></a>

## UE::Insights::NetworkingProfiler::NetEventNodeTypeHelper::ToText

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/ViewModels/NetEventNodeHelper.h, строка 26 · prototype

```
FText UE::Insights::NetworkingProfiler::NetEventNodeTypeHelper::ToText(const ENetEventNodeType Type)
```

[Разбор связанной реализации](symbols-0976.md#sym-975370)

Комментарий исходника

```
@param Type - The value to get the text for.

@return text representation of the specified ENetEventNodeType value.
```

<a id="sym-975377"></a>

## UE::Insights::NetworkingProfiler::NetEventNodeTypeHelper::ToDescription

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/ViewModels/NetEventNodeHelper.h, строка 33 · prototype

```
FText UE::Insights::NetworkingProfiler::NetEventNodeTypeHelper::ToDescription(const ENetEventNodeType Type)
```

[Разбор связанной реализации](symbols-0976.md#sym-975371)

Комментарий исходника

```
@param Type - The value to get the text for.

@return text representation with more detailed explanation of the specified ENetEventNodeType value.
```

<a id="sym-975378"></a>

## UE::Insights::NetworkingProfiler::NetEventNodeTypeHelper::GetIconForGroup

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/ViewModels/NetEventNodeHelper.h, строка 35 · prototype

```
const FSlateBrush * UE::Insights::NetworkingProfiler::NetEventNodeTypeHelper::GetIconForGroup()
```

[Разбор связанной реализации](symbols-0976.md#sym-975372)

<a id="sym-975379"></a>

## UE::Insights::NetworkingProfiler::NetEventNodeTypeHelper::GetIconForNetEventNodeType

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/ViewModels/NetEventNodeHelper.h, строка 36 · prototype

```
const FSlateBrush * UE::Insights::NetworkingProfiler::NetEventNodeTypeHelper::GetIconForNetEventNodeType(const ENetEventNodeType Type)
```

[Разбор связанной реализации](symbols-0976.md#sym-975373)

<a id="sym-975380"></a>

## UE::Insights::NetworkingProfiler::NetEventNodeGroupingHelper::ToText

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/ViewModels/NetEventNodeHelper.h, строка 49 · prototype

```
FText UE::Insights::NetworkingProfiler::NetEventNodeGroupingHelper::ToText(const ENetEventGroupingMode NetEventGroupingMode)
```

[Разбор связанной реализации](symbols-0976.md#sym-975374)

Комментарий исходника

```
@param NetEventGroupingMode - The value to get the text for.

@return text representation of the specified ENetEventGroupingMode value.
```

<a id="sym-975381"></a>

## UE::Insights::NetworkingProfiler::NetEventNodeGroupingHelper::ToDescription

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/ViewModels/NetEventNodeHelper.h, строка 56 · prototype

```
FText UE::Insights::NetworkingProfiler::NetEventNodeGroupingHelper::ToDescription(const ENetEventGroupingMode NetEventGroupingMode)
```

[Разбор связанной реализации](symbols-0976.md#sym-975375)

Комментарий исходника

```
@param NetEventGroupingMode - The value to get the text for.

@return text representation with more detailed explanation of the specified ENetEventGroupingMode value.
```

<a id="sym-975382"></a>

## UE::Insights::NetworkingProfiler::FNetStatsCounterNodeSortingByEventType::FNetStatsCounterNodeSortingByEventType

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/ViewModels/NetStatsCounterGroupingAndSorting.cpp, строка 23 · function

```
UE::Insights::NetworkingProfiler::FNetStatsCounterNodeSortingByEventType::FNetStatsCounterNodeSortingByEventType(TSharedRef<FTableColumn> InColumnRef)
```

AST · строки 23–31

```
24 Инициализирует — : FTableCellValueSorter( FName(TEXT("ByEventType")), LOCTEXT("Sorting_ByEventType_Name", "By Type"), LOCTEXT("Sorting_ByEventType_Title", "Sort By Type"), LOCTEXT("Sorting_ByEventType_Desc", "Sort by event type."), InColumnRef)
30 Пустое тело функции.
```

<a id="sym-975383"></a>

## UE::Insights::NetworkingProfiler::FNetStatsCounterNodeSortingByEventType::Sort

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/ViewModels/NetStatsCounterGroupingAndSorting.cpp, строка 35 · function

```
void UE::Insights::NetworkingProfiler::FNetStatsCounterNodeSortingByEventType::Sort(TArray<FBaseTreeNodePtr> & NodesToSort,ESortMode SortMode) const
```

AST с фрагментами · строки 35–79

```
37 Если (SortMode == ESortMode::Ascending)
39   Вызывает NodesToSort.Sort([](const FBaseTreeNodePtr& A, const FBaseTreeNodePtr& B) -> bool { ensure(A.IsValid() && A->Is<FNetStatsCounterNode>()); const FNetStatsCounterNodePtr NetStatsCounterNodeA = StaticCastSharedPtr<FNetStatsCounterNode, FBaseTreeNode>(A); ensure(B.IsValid() && B->Is<FNetStatsCounterNode>()); const FNetStatsCounterNodePtr NetStatsCounterNodeB = StaticCastSharedPtr<FNetStatsCounterNode, FBaseTreeNode>(B); if (NetStatsCounterNodeA->GetType() == NetStatsCounterNodeB->GetType()) { INSIGHTS_DEFAULT_SORTING_NODES(A, B) } else { // Sort by net event type (ascending). return NetStatsCounterNodeA->GetType() < NetStatsCounterNodeB->GetType(); } })
58 Иначе
60   Вызывает NodesToSort.Sort([](const FBaseTreeNodePtr& A, const FBaseTreeNodePtr& B) -> bool { ensure(A.IsValid() && A->Is<FNetStatsCounterNode>()); const FNetStatsCounterNodePtr NetStatsCounterNodeA = StaticCastSharedPtr<FNetStatsCounterNode, FBaseTreeNode>(A); ensure(B.IsValid() && B->Is<FNetStatsCounterNode>()); const FNetStatsCounterNodePtr NetStatsCounterNodeB = StaticCastSharedPtr<FNetStatsCounterNode, FBaseTreeNode>(B); if (NetStatsCounterNodeA->GetType() == NetStatsCounterNodeB->GetType()) { INSIGHTS_DEFAULT_SORTING_NODES(A, B) } else { // Sort by net event type (descending). return NetStatsCounterNodeB->GetType() < NetStatsCounterNodeA->GetType(); } })
```

<a id="sym-975384"></a>

## UE::Insights::NetworkingProfiler::FNetStatsCounterNodeSortingByEventType::Sort::__anon5d4009560102

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/ViewModels/NetStatsCounterGroupingAndSorting.cpp, строка 40 · function

```
bool UE::Insights::NetworkingProfiler::FNetStatsCounterNodeSortingByEventType::Sort::__anon5d4009560102(const FBaseTreeNodePtr& A, const FBaseTreeNodePtr& B)
```

Лямбда AST с фрагментами · строки 40–56

```
39 Захват лямбды — []
41 Вызывает ensure(A.IsValid() && A->Is<FNetStatsCounterNode>())
42 Объявляет — const FNetStatsCounterNodePtr NetStatsCounterNodeA = StaticCastSharedPtr<FNetStatsCounterNode, FBaseTreeNode>(A);
44 Вызывает ensure(B.IsValid() && B->Is<FNetStatsCounterNode>())
45 Объявляет — const FNetStatsCounterNodePtr NetStatsCounterNodeB = StaticCastSharedPtr<FNetStatsCounterNode, FBaseTreeNode>(B);
47 Если (NetStatsCounterNodeA->GetType() == NetStatsCounterNodeB->GetType())
49   Вызывает INSIGHTS_DEFAULT_SORTING_NODES(A, B)
51 Иначе
54   Возвращает NetStatsCounterNodeA->GetType() < NetStatsCounterNodeB->GetType()
```

<a id="sym-975385"></a>

## UE::Insights::NetworkingProfiler::FNetStatsCounterNodeSortingByEventType::Sort::__anon5d4009560202

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/ViewModels/NetStatsCounterGroupingAndSorting.cpp, строка 61 · function

```
bool UE::Insights::NetworkingProfiler::FNetStatsCounterNodeSortingByEventType::Sort::__anon5d4009560202(const FBaseTreeNodePtr& A, const FBaseTreeNodePtr& B)
```

Лямбда AST с фрагментами · строки 61–77

```
60 Захват лямбды — []
62 Вызывает ensure(A.IsValid() && A->Is<FNetStatsCounterNode>())
63 Объявляет — const FNetStatsCounterNodePtr NetStatsCounterNodeA = StaticCastSharedPtr<FNetStatsCounterNode, FBaseTreeNode>(A);
65 Вызывает ensure(B.IsValid() && B->Is<FNetStatsCounterNode>())
66 Объявляет — const FNetStatsCounterNodePtr NetStatsCounterNodeB = StaticCastSharedPtr<FNetStatsCounterNode, FBaseTreeNode>(B);
68 Если (NetStatsCounterNodeA->GetType() == NetStatsCounterNodeB->GetType())
70   Вызывает INSIGHTS_DEFAULT_SORTING_NODES(A, B)
72 Иначе
75   Возвращает NetStatsCounterNodeB->GetType() < NetStatsCounterNodeA->GetType()
```

<a id="sym-975386"></a>

## UE::Insights::NetworkingProfiler::FNetStatsCounterNodeSortingBySum::FNetStatsCounterNodeSortingBySum

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/ViewModels/NetStatsCounterGroupingAndSorting.cpp, строка 85 · function

```
UE::Insights::NetworkingProfiler::FNetStatsCounterNodeSortingBySum::FNetStatsCounterNodeSortingBySum(TSharedRef<FTableColumn> InColumnRef)
```

AST · строки 85–93

```
86 Инициализирует — : FTableCellValueSorter( FName(TEXT("BySum")), LOCTEXT("Sorting_BySum_Name", "By Sum"), LOCTEXT("Sorting_BySum_Title", "Sort By Sum"), LOCTEXT("Sorting_BySum_Desc", "Sort by aggregated Sum."), InColumnRef)
92 Пустое тело функции.
```

<a id="sym-975387"></a>

## UE::Insights::NetworkingProfiler::FNetStatsCounterNodeSortingBySum::Sort

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/ViewModels/NetStatsCounterGroupingAndSorting.cpp, строка 97 · function

```
void UE::Insights::NetworkingProfiler::FNetStatsCounterNodeSortingBySum::Sort(TArray<FBaseTreeNodePtr> & NodesToSort,ESortMode SortMode) const
```

AST с фрагментами · строки 97–145

```
99 Если (SortMode == ESortMode::Ascending)
101   Вызывает NodesToSort.Sort([](const FBaseTreeNodePtr& A, const FBaseTreeNodePtr& B) -> bool { ensure(A.IsValid() && A->Is<FNetStatsCounterNode>()); const FNetStatsCounterNodePtr NetStatsCounterNodeA = StaticCastSharedPtr<FNetStatsCounterNode, FBaseTreeNode>(A); const uint32 ValueA = NetStatsCounterNodeA->GetAggregatedStats().Sum; ensure(B.IsValid() && B->Is<FNetStatsCounterNode>()); const FNetStatsCounterNodePtr NetStatsCounterNodeB = StaticCastSharedPtr<FNetStatsCounterNode, FBaseTreeNode>(B); const uint32 ValueB = NetStatsCounterNodeB->GetAggregatedStats().Sum; if (ValueA == ValueB) { INSIGHTS_DEFAULT_SORTING_NODES(A, B) } else { // Sort by Sum (ascending). return ValueA < ValueB; } })
122 Иначе
124   Вызывает NodesToSort.Sort([](const FBaseTreeNodePtr& A, const FBaseTreeNodePtr& B) -> bool { ensure(A.IsValid() && A->Is<FNetStatsCounterNode>()); const FNetStatsCounterNodePtr NetStatsCounterNodeA = StaticCastSharedPtr<FNetStatsCounterNode, FBaseTreeNode>(A); const uint32 ValueA = NetStatsCounterNodeA->GetAggregatedStats().Sum; ensure(B.IsValid() && B->Is<FNetStatsCounterNode>()); const FNetStatsCounterNodePtr NetStatsCounterNodeB = StaticCastSharedPtr<FNetStatsCounterNode, FBaseTreeNode>(B); const uint32 ValueB = NetStatsCounterNodeB->GetAggregatedStats().Sum; if (ValueA == ValueB) { INSIGHTS_DEFAULT_SORTING_NODES(A, B) } else { // Sort by Sum (descending). return ValueB < ValueA; } })
```

<a id="sym-975388"></a>

## UE::Insights::NetworkingProfiler::FNetStatsCounterNodeSortingBySum::Sort::__anon5d4009560302

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/ViewModels/NetStatsCounterGroupingAndSorting.cpp, строка 102 · function

```
bool UE::Insights::NetworkingProfiler::FNetStatsCounterNodeSortingBySum::Sort::__anon5d4009560302(const FBaseTreeNodePtr& A, const FBaseTreeNodePtr& B)
```

Лямбда AST с фрагментами · строки 102–120

```
101 Захват лямбды — []
103 Вызывает ensure(A.IsValid() && A->Is<FNetStatsCounterNode>())
104 Объявляет — const FNetStatsCounterNodePtr NetStatsCounterNodeA = StaticCastSharedPtr<FNetStatsCounterNode, FBaseTreeNode>(A);
105 Объявляет — const uint32 ValueA = NetStatsCounterNodeA->GetAggregatedStats().Sum;
107 Вызывает ensure(B.IsValid() && B->Is<FNetStatsCounterNode>())
108 Объявляет — const FNetStatsCounterNodePtr NetStatsCounterNodeB = StaticCastSharedPtr<FNetStatsCounterNode, FBaseTreeNode>(B);
109 Объявляет — const uint32 ValueB = NetStatsCounterNodeB->GetAggregatedStats().Sum;
111 Если (ValueA == ValueB)
113   Вызывает INSIGHTS_DEFAULT_SORTING_NODES(A, B)
115 Иначе
118   Возвращает ValueA < ValueB
```

<a id="sym-975389"></a>

## UE::Insights::NetworkingProfiler::FNetStatsCounterNodeSortingBySum::Sort::__anon5d4009560402

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/ViewModels/NetStatsCounterGroupingAndSorting.cpp, строка 125 · function

```
bool UE::Insights::NetworkingProfiler::FNetStatsCounterNodeSortingBySum::Sort::__anon5d4009560402(const FBaseTreeNodePtr& A, const FBaseTreeNodePtr& B)
```

Лямбда AST с фрагментами · строки 125–143

```
124 Захват лямбды — []
126 Вызывает ensure(A.IsValid() && A->Is<FNetStatsCounterNode>())
127 Объявляет — const FNetStatsCounterNodePtr NetStatsCounterNodeA = StaticCastSharedPtr<FNetStatsCounterNode, FBaseTreeNode>(A);
128 Объявляет — const uint32 ValueA = NetStatsCounterNodeA->GetAggregatedStats().Sum;
130 Вызывает ensure(B.IsValid() && B->Is<FNetStatsCounterNode>())
131 Объявляет — const FNetStatsCounterNodePtr NetStatsCounterNodeB = StaticCastSharedPtr<FNetStatsCounterNode, FBaseTreeNode>(B);
132 Объявляет — const uint32 ValueB = NetStatsCounterNodeB->GetAggregatedStats().Sum;
134 Если (ValueA == ValueB)
136   Вызывает INSIGHTS_DEFAULT_SORTING_NODES(A, B)
138 Иначе
141   Возвращает ValueB < ValueA
```

<a id="sym-975390"></a>

## UE::Insights::NetworkingProfiler::FNetStatsCounterNodeSortingByEventType::FNetStatsCounterNodeSortingByEventType

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/ViewModels/NetStatsCounterGroupingAndSorting.h, строка 25 · prototype

```
UE::Insights::NetworkingProfiler::FNetStatsCounterNodeSortingByEventType::FNetStatsCounterNodeSortingByEventType(TSharedRef<FTableColumn> InColumnRef)
```

[Разбор связанной реализации](symbols-0976.md#sym-975382)

<a id="sym-975391"></a>

## UE::Insights::NetworkingProfiler::FNetStatsCounterNodeSortingByEventType::Sort

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/ViewModels/NetStatsCounterGroupingAndSorting.h, строка 27 · prototype

```
void UE::Insights::NetworkingProfiler::FNetStatsCounterNodeSortingByEventType::Sort(TArray<FBaseTreeNodePtr> & NodesToSort,ESortMode SortMode) const
```

[Разбор связанной реализации](symbols-0976.md#sym-975383)

<a id="sym-975392"></a>

## UE::Insights::NetworkingProfiler::FNetStatsCounterNodeSortingBySum::FNetStatsCounterNodeSortingBySum

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/ViewModels/NetStatsCounterGroupingAndSorting.h, строка 35 · prototype

```
UE::Insights::NetworkingProfiler::FNetStatsCounterNodeSortingBySum::FNetStatsCounterNodeSortingBySum(TSharedRef<FTableColumn> InColumnRef)
```

[Разбор связанной реализации](symbols-0976.md#sym-975386)

<a id="sym-975393"></a>

## UE::Insights::NetworkingProfiler::FNetStatsCounterNodeSortingBySum::Sort

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/ViewModels/NetStatsCounterGroupingAndSorting.h, строка 37 · prototype

```
void UE::Insights::NetworkingProfiler::FNetStatsCounterNodeSortingBySum::Sort(TArray<FBaseTreeNodePtr> & NodesToSort,ESortMode SortMode) const
```

[Разбор связанной реализации](symbols-0976.md#sym-975387)

<a id="sym-975394"></a>

## UE::Insights::NetworkingProfiler::INSIGHTS_IMPLEMENT_RTTI

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/ViewModels/NetStatsCounterNode.cpp, строка 13 · function

```
UE::Insights::NetworkingProfiler::INSIGHTS_IMPLEMENT_RTTI(FNetStatsCounterNode)
```

Передаёт управление AggregatedStats.Reset без аргументов. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 13–20

```
19 Вызывает AggregatedStats.Reset()
```

<a id="sym-975395"></a>

## UE::Insights::NetworkingProfiler::FNetStatsCounterNode::FormatAggregatedStatsValue

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/ViewModels/NetStatsCounterNode.cpp, строка 24 · function

```
const FText UE::Insights::NetworkingProfiler::FNetStatsCounterNode::FormatAggregatedStatsValue(uint32 Value) const
```

AST · строки 24–32

```
26 Если (AggregatedStats.Count > 0)
28   Возвращает FText::AsNumber(Value)
31 Возвращает LOCTEXT("AggregatedStatsNA", "N/A")
```

<a id="sym-975396"></a>

## UE::Insights::NetworkingProfiler::FNetStatsCounterNode::GetTextForAggregatedStatsSum

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/ViewModels/NetStatsCounterNode.cpp, строка 36 · function

```
const FText UE::Insights::NetworkingProfiler::FNetStatsCounterNode::GetTextForAggregatedStatsSum(bool bForTooltip) const
```

Возвращает результат FormatAggregatedStatsValue с аргументами AggregatedStats.Sum. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 36–39

```
38 Возвращает FormatAggregatedStatsValue(AggregatedStats.Sum)
```

<a id="sym-975397"></a>

## UE::Insights::NetworkingProfiler::FNetStatsCounterNode::GetTextForAggregatedStatsMin

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/ViewModels/NetStatsCounterNode.cpp, строка 43 · function

```
const FText UE::Insights::NetworkingProfiler::FNetStatsCounterNode::GetTextForAggregatedStatsMin(bool bForTooltip) const
```

Возвращает результат FormatAggregatedStatsValue с аргументами AggregatedStats.Min. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 43–46

```
45 Возвращает FormatAggregatedStatsValue(AggregatedStats.Min)
```

<a id="sym-975398"></a>

## UE::Insights::NetworkingProfiler::FNetStatsCounterNode::GetTextForAggregatedStatsMax

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/ViewModels/NetStatsCounterNode.cpp, строка 50 · function

```
const FText UE::Insights::NetworkingProfiler::FNetStatsCounterNode::GetTextForAggregatedStatsMax(bool bForTooltip) const
```

Возвращает результат FormatAggregatedStatsValue с аргументами AggregatedStats.Max. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 50–53

```
52 Возвращает FormatAggregatedStatsValue(AggregatedStats.Max)
```

<a id="sym-975399"></a>

## UE::Insights::NetworkingProfiler::FNetStatsCounterNode::GetTextForAggregatedStatsAverage

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/ViewModels/NetStatsCounterNode.cpp, строка 57 · function

```
const FText UE::Insights::NetworkingProfiler::FNetStatsCounterNode::GetTextForAggregatedStatsAverage(bool bForTooltip) const
```

Возвращает результат FormatAggregatedStatsValue с аргументами AggregatedStats.Average. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 57–60

```
59 Возвращает FormatAggregatedStatsValue(AggregatedStats.Average)
```

<a id="sym-975400"></a>

## UE::Insights::NetworkingProfiler::FNetStatsCounterNode::SetAggregatedStats

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/ViewModels/NetStatsCounterNode.cpp, строка 64 · function

```
void UE::Insights::NetworkingProfiler::FNetStatsCounterNode::SetAggregatedStats(const FNetProfilerAggregatedStatsCounterStats & InAggregatedStats)
```

AST · строки 64–68

```
66 Вызывает ensure(InAggregatedStats.StatsCounterTypeIndex == AggregatedStats.StatsCounterTypeIndex)
67 Записывает в AggregatedStats значение InAggregatedStats
```

<a id="sym-975401"></a>

## UE::Insights::NetworkingProfiler::FNetStatsCounterNode::FNetStatsCounterNode

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/ViewModels/NetStatsCounterNode.h, строка 66 · function

```
UE::Insights::NetworkingProfiler::FNetStatsCounterNode::FNetStatsCounterNode(uint32 InStatsCounterTypeIndex,const FName InName,ENetProfilerStatsCounterType CounterType)
```

AST · строки 66–72

```
67 Инициализирует — : FBaseTreeNode(InName, false) , Type(CounterType == ENetProfilerStatsCounterType::Packet ? ENetStatsCounterNodeType::PacketStats : ENetStatsCounterNodeType::FrameStats)
70 Записывает в AggregatedStats.StatsCounterTypeIndex значение InStatsCounterTypeIndex
71 Вызывает ResetAggregatedStats()
```

<a id="sym-975402"></a>

## UE::Insights::NetworkingProfiler::FNetStatsCounterNode::FNetStatsCounterNode

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/ViewModels/NetStatsCounterNode.h, строка 75 · function

```
UE::Insights::NetworkingProfiler::FNetStatsCounterNode::FNetStatsCounterNode(const FName InGroupName)
```

AST · строки 75–81

```
76 Инициализирует — : FBaseTreeNode(InGroupName, true) , Type(ENetStatsCounterNodeType::Group)
79 Записывает в AggregatedStats.StatsCounterTypeIndex значение InvalidCounterIndex
80 Вызывает ResetAggregatedStats()
```

<a id="sym-975403"></a>

## UE::Insights::NetworkingProfiler::FNetStatsCounterNode::GetCounterTypeIndex

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/ViewModels/NetStatsCounterNode.h, строка 86 · function

```
uint32 UE::Insights::NetworkingProfiler::FNetStatsCounterNode::GetCounterTypeIndex() const
```

AST · строки 86–86

```
86 Возвращает AggregatedStats.StatsCounterTypeIndex
```

<a id="sym-975404"></a>

## UE::Insights::NetworkingProfiler::FNetStatsCounterNode::GetType

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/ViewModels/NetStatsCounterNode.h, строка 91 · function

```
ENetStatsCounterNodeType UE::Insights::NetworkingProfiler::FNetStatsCounterNode::GetType() const
```

AST · строки 91–91

```
91 Возвращает Type
```

<a id="sym-975405"></a>

## UE::Insights::NetworkingProfiler::FNetStatsCounterNode::GetAggregatedStats

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/ViewModels/NetStatsCounterNode.h, строка 96 · function

```
const FNetProfilerAggregatedStatsCounterStats & UE::Insights::NetworkingProfiler::FNetStatsCounterNode::GetAggregatedStats() const
```

Границы Ctags · строки 96–96

```
96 Возвращает AggregatedStats
```

<a id="sym-975406"></a>

## UE::Insights::NetworkingProfiler::FNetStatsCounterNode::GetAggregatedStats

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/ViewModels/NetStatsCounterNode.h, строка 97 · function

```
FNetProfilerAggregatedStatsCounterStats & UE::Insights::NetworkingProfiler::FNetStatsCounterNode::GetAggregatedStats()
```

Границы Ctags · строки 97–97

```
97 Возвращает AggregatedStats
```

<a id="sym-975407"></a>

## UE::Insights::NetworkingProfiler::FNetStatsCounterNode::ResetAggregatedStats

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/ViewModels/NetStatsCounterNode.h, строка 99 · prototype

```
void UE::Insights::NetworkingProfiler::FNetStatsCounterNode::ResetAggregatedStats()
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 71](symbols-0976.md#sym-975401) · [строка 80](symbols-0976.md#sym-975402)

<a id="sym-975408"></a>

## UE::Insights::NetworkingProfiler::FNetStatsCounterNode::SetAggregatedStats

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/ViewModels/NetStatsCounterNode.h, строка 101 · prototype

```
void UE::Insights::NetworkingProfiler::FNetStatsCounterNode::SetAggregatedStats(const FNetProfilerAggregatedStatsCounterStats & AggregatedStats)
```

[Разбор связанной реализации](symbols-0976.md#sym-975400)

<a id="sym-975409"></a>

## UE::Insights::NetworkingProfiler::FNetStatsCounterNode::GetTextForAggregatedStatsSum

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/ViewModels/NetStatsCounterNode.h, строка 103 · prototype

```
const FText UE::Insights::NetworkingProfiler::FNetStatsCounterNode::GetTextForAggregatedStatsSum(bool bForTooltip=false) const
```

[Разбор связанной реализации](symbols-0976.md#sym-975396)

<a id="sym-975410"></a>

## UE::Insights::NetworkingProfiler::FNetStatsCounterNode::GetTextForAggregatedStatsMin

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/ViewModels/NetStatsCounterNode.h, строка 104 · prototype

```
const FText UE::Insights::NetworkingProfiler::FNetStatsCounterNode::GetTextForAggregatedStatsMin(bool bForTooltip=false) const
```

[Разбор связанной реализации](symbols-0976.md#sym-975397)

<a id="sym-975411"></a>

## UE::Insights::NetworkingProfiler::FNetStatsCounterNode::GetTextForAggregatedStatsMax

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/ViewModels/NetStatsCounterNode.h, строка 105 · prototype

```
const FText UE::Insights::NetworkingProfiler::FNetStatsCounterNode::GetTextForAggregatedStatsMax(bool bForTooltip=false) const
```

[Разбор связанной реализации](symbols-0976.md#sym-975398)

<a id="sym-975412"></a>

## UE::Insights::NetworkingProfiler::FNetStatsCounterNode::GetTextForAggregatedStatsAverage

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/ViewModels/NetStatsCounterNode.h, строка 106 · prototype

```
const FText UE::Insights::NetworkingProfiler::FNetStatsCounterNode::GetTextForAggregatedStatsAverage(bool bForTooltip=false) const
```

[Разбор связанной реализации](symbols-0976.md#sym-975399)

<a id="sym-975413"></a>

## UE::Insights::NetworkingProfiler::FNetStatsCounterNode::FormatAggregatedStatsValue

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/ViewModels/NetStatsCounterNode.h, строка 109 · prototype

```
const FText UE::Insights::NetworkingProfiler::FNetStatsCounterNode::FormatAggregatedStatsValue(uint32 Value) const
```

[Разбор связанной реализации](symbols-0976.md#sym-975395)

<a id="sym-975414"></a>

## UE::Insights::NetworkingProfiler::NetStatsCounterNodeTypeHelper::ToText

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/ViewModels/NetStatsCounterNodeHelper.cpp, строка 17 · function

```
FText UE::Insights::NetworkingProfiler::NetStatsCounterNodeTypeHelper::ToText(const ENetStatsCounterNodeType NodeType)
```

AST · строки 17–27

```
19 Операция — static_assert(static_cast<int>(ENetStatsCounterNodeType::InvalidOrMax) == 3, "Not all cases are handled in switch below!?");
20 Выбор ветви — switch (NodeType)
22   Ветка ENetStatsCounterNodeType::FrameStats
22     Возвращает LOCTEXT("Stats_Name_FrameStats", "FrameStats")
23   Ветка ENetStatsCounterNodeType::PacketStats
23     Возвращает LOCTEXT("Stats_Name_PacketStats", "PacketStats")
24   Ветка ENetStatsCounterNodeType::Group
24     Возвращает LOCTEXT("Stats_Name_Group", "Group")
25   Ветка default
25     Возвращает LOCTEXT("InvalidOrMax", "InvalidOrMax")
```

<a id="sym-975415"></a>

## UE::Insights::NetworkingProfiler::NetStatsCounterNodeTypeHelper::ToDescription

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/ViewModels/NetStatsCounterNodeHelper.cpp, строка 31 · function

```
FText UE::Insights::NetworkingProfiler::NetStatsCounterNodeTypeHelper::ToDescription(const ENetStatsCounterNodeType NodeType)
```

AST · строки 31–41

```
33 Операция — static_assert(static_cast<int>(ENetStatsCounterNodeType::InvalidOrMax) == 3, "Not all cases are handled in switch below!?");
34 Выбор ветви — switch (NodeType)
36   Ветка ENetStatsCounterNodeType::FrameStats
36     Возвращает LOCTEXT("Stats_Desc_FrameStats", "FrameStats node")
37   Ветка ENetStatsCounterNodeType::PacketStats
37     Возвращает LOCTEXT("Stats_Desc_PacketStats", "PacketStats node")
38   Ветка ENetStatsCounterNodeType::Group
38     Возвращает LOCTEXT("Stats_Desc_Group", "Group node")
39   Ветка default
39     Возвращает LOCTEXT("InvalidOrMax", "InvalidOrMax")
```

<a id="sym-975416"></a>

## UE::Insights::NetworkingProfiler::NetStatsCounterNodeTypeHelper::ToBrushName

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/ViewModels/NetStatsCounterNodeHelper.cpp, строка 45 · function

```
FName UE::Insights::NetworkingProfiler::NetStatsCounterNodeTypeHelper::ToBrushName(const ENetStatsCounterNodeType NodeType)
```

AST · строки 45–58

```
47 Операция — static_assert(static_cast<int>(ENetStatsCounterNodeType::InvalidOrMax) == 3, "Not all cases are handled in switch below!?");
48 Выбор ветви — switch (NodeType)
50   Ветка ENetStatsCounterNodeType::FrameStats
51   Ветка ENetStatsCounterNodeType::PacketStats
52     Возвращает TEXT("Profiler.FiltersAndPresets.StatTypeIcon")
53   Ветка ENetStatsCounterNodeType::Group
54     Возвращает TEXT("Profiler.Misc.GenericGroup")
55   Ветка default
56     Возвращает NAME_None
```

<a id="sym-975417"></a>

## UE::Insights::NetworkingProfiler::NetStatsCounterNodeTypeHelper::GetIconForGroup

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/ViewModels/NetStatsCounterNodeHelper.cpp, строка 62 · function

```
const FSlateBrush * UE::Insights::NetworkingProfiler::NetStatsCounterNodeTypeHelper::GetIconForGroup()
```

AST · строки 62–65

```
64 Возвращает FInsightsStyle::GetBrush(TEXT("Icons.Group.TreeItem"))
```

<a id="sym-975418"></a>

## UE::Insights::NetworkingProfiler::NetStatsCounterNodeTypeHelper::GetIcon

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/ViewModels/NetStatsCounterNodeHelper.cpp, строка 69 · function

```
const FSlateBrush * UE::Insights::NetworkingProfiler::NetStatsCounterNodeTypeHelper::GetIcon(const ENetStatsCounterNodeType NodeType)
```

AST · строки 69–82

```
71 Операция — static_assert(static_cast<int>(ENetStatsCounterNodeType::InvalidOrMax) == 3, "Not all cases are handled in switch below!?");
72 Выбор ветви — switch (NodeType)
74   Ветка ENetStatsCounterNodeType::FrameStats
75   Ветка ENetStatsCounterNodeType::PacketStats
76     Возвращает FInsightsStyle::GetBrush(TEXT("Icons.NetEvent.TreeItem"))
77   Ветка ENetStatsCounterNodeType::Group
78     Возвращает FInsightsStyle::GetBrush(TEXT("Icons.Group.TreeItem"))
79   Ветка default
80     Возвращает nullptr
```

<a id="sym-975419"></a>

## UE::Insights::NetworkingProfiler::NetStatsCounterNodeGroupingHelper::ToText

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/ViewModels/NetStatsCounterNodeHelper.cpp, строка 88 · function

```
FText UE::Insights::NetworkingProfiler::NetStatsCounterNodeGroupingHelper::ToText(const ENetStatsCounterGroupingMode GroupingMode)
```

AST · строки 88–98

```
90 Операция — static_assert(static_cast<int>(ENetStatsCounterGroupingMode::InvalidOrMax) == 3, "Not all cases are handled in switch below!?");
91 Выбор ветви — switch (GroupingMode)
93   Ветка ENetStatsCounterGroupingMode::Flat
93     Возвращает LOCTEXT("Grouping_Name_Flat", "Flat")
94   Ветка ENetStatsCounterGroupingMode::ByName
94     Возвращает LOCTEXT("Grouping_Name_ByName", "Name")
95   Ветка ENetStatsCounterGroupingMode::ByType
95     Возвращает LOCTEXT("Grouping_Name_ByType", "Event Type")
96   Ветка default
96     Возвращает LOCTEXT("InvalidOrMax", "InvalidOrMax")
```

<a id="sym-975420"></a>

## UE::Insights::NetworkingProfiler::NetStatsCounterNodeGroupingHelper::ToDescription

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/ViewModels/NetStatsCounterNodeHelper.cpp, строка 102 · function

```
FText UE::Insights::NetworkingProfiler::NetStatsCounterNodeGroupingHelper::ToDescription(const ENetStatsCounterGroupingMode GroupingMode)
```

AST · строки 102–112

```
104 Операция — static_assert(static_cast<int>(ENetStatsCounterGroupingMode::InvalidOrMax) == 3, "Not all cases are handled in switch below!?");
105 Выбор ветви — switch (GroupingMode)
107   Ветка ENetStatsCounterGroupingMode::Flat
107     Возвращает LOCTEXT("Grouping_Desc_Flat", "Creates a single group. Includes all counters.")
108   Ветка ENetStatsCounterGroupingMode::ByName
108     Возвращает LOCTEXT("Grouping_Desc_ByName", "Creates one group for one letter.")
109   Ветка ENetStatsCounterGroupingMode::ByType
109     Возвращает LOCTEXT("Grouping_Desc_ByType", "Creates one group for each net event type.")
110   Ветка default
110     Возвращает LOCTEXT("InvalidOrMax", "InvalidOrMax")
```

<a id="sym-975421"></a>

## UE::Insights::NetworkingProfiler::NetStatsCounterNodeGroupingHelper::ToBrushName

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/ViewModels/NetStatsCounterNodeHelper.cpp, строка 116 · function

```
FName UE::Insights::NetworkingProfiler::NetStatsCounterNodeGroupingHelper::ToBrushName(const ENetStatsCounterGroupingMode GroupingMode)
```

AST · строки 116–126

```
118 Операция — static_assert(static_cast<int>(ENetStatsCounterGroupingMode::InvalidOrMax) == 3, "Not all cases are handled in switch below!?");
119 Выбор ветви — switch (GroupingMode)
121   Ветка ENetStatsCounterGroupingMode::Flat
121     Возвращает TEXT("Profiler.FiltersAndPresets.GroupNameIcon")
122   Ветка ENetStatsCounterGroupingMode::ByName
122     Возвращает TEXT("Profiler.FiltersAndPresets.GroupNameIcon")
123   Ветка ENetStatsCounterGroupingMode::ByType
123     Возвращает TEXT("Profiler.FiltersAndPresets.StatTypeIcon")
124   Ветка default
124     Возвращает NAME_None
```

<a id="sym-975422"></a>

## UE::Insights::NetworkingProfiler::NetStatsCounterNodeTypeHelper::ToText

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/ViewModels/NetStatsCounterNodeHelper.h, строка 26 · prototype

```
FText UE::Insights::NetworkingProfiler::NetStatsCounterNodeTypeHelper::ToText(const ENetStatsCounterNodeType Type)
```

[Разбор связанной реализации](symbols-0976.md#sym-975414)

Комментарий исходника

```
@param Type - The value to get the text for.

@return text representation of the specified EStatsNodeType value.
```

<a id="sym-975423"></a>

## UE::Insights::NetworkingProfiler::NetStatsCounterNodeTypeHelper::ToDescription

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/ViewModels/NetStatsCounterNodeHelper.h, строка 33 · prototype

```
FText UE::Insights::NetworkingProfiler::NetStatsCounterNodeTypeHelper::ToDescription(const ENetStatsCounterNodeType Type)
```

[Разбор связанной реализации](symbols-0976.md#sym-975415)

Комментарий исходника

```
@param Type - The value to get the text for.

@return text representation with more detailed explanation of the specified EStatsNodeType value.
```

<a id="sym-975424"></a>

## UE::Insights::NetworkingProfiler::NetStatsCounterNodeTypeHelper::ToBrushName

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/ViewModels/NetStatsCounterNodeHelper.h, строка 40 · prototype

```
FName UE::Insights::NetworkingProfiler::NetStatsCounterNodeTypeHelper::ToBrushName(const ENetStatsCounterNodeType Type)
```

[Разбор связанной реализации](symbols-0976.md#sym-975416)

Комментарий исходника

```
@param Type - The value to get the brush name for.

@return brush name of the specified EStatsNodeType value.
```

<a id="sym-975425"></a>

## UE::Insights::NetworkingProfiler::NetStatsCounterNodeTypeHelper::GetIconForGroup

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/ViewModels/NetStatsCounterNodeHelper.h, строка 42 · prototype

```
const FSlateBrush * UE::Insights::NetworkingProfiler::NetStatsCounterNodeTypeHelper::GetIconForGroup()
```

[Разбор связанной реализации](symbols-0976.md#sym-975417)

<a id="sym-975426"></a>

## UE::Insights::NetworkingProfiler::NetStatsCounterNodeTypeHelper::GetIcon

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/ViewModels/NetStatsCounterNodeHelper.h, строка 43 · prototype

```
const FSlateBrush * UE::Insights::NetworkingProfiler::NetStatsCounterNodeTypeHelper::GetIcon(const ENetStatsCounterNodeType Type)
```

[Разбор связанной реализации](symbols-0976.md#sym-975418)

<a id="sym-975427"></a>

## UE::Insights::NetworkingProfiler::NetStatsCounterNodeGroupingHelper::ToText

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/ViewModels/NetStatsCounterNodeHelper.h, строка 54 · prototype

```
FText UE::Insights::NetworkingProfiler::NetStatsCounterNodeGroupingHelper::ToText(const ENetStatsCounterGroupingMode NetEventGroupingMode)
```

[Разбор связанной реализации](symbols-0976.md#sym-975419)

Комментарий исходника

```
@param NetEventGroupingMode - The value to get the text for.

@return text representation of the specified ENetStatsCounterGroupingMode value.
```

<a id="sym-975428"></a>

## UE::Insights::NetworkingProfiler::NetStatsCounterNodeGroupingHelper::ToDescription

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/ViewModels/NetStatsCounterNodeHelper.h, строка 61 · prototype

```
FText UE::Insights::NetworkingProfiler::NetStatsCounterNodeGroupingHelper::ToDescription(const ENetStatsCounterGroupingMode NetEventGroupingMode)
```

[Разбор связанной реализации](symbols-0976.md#sym-975420)

Комментарий исходника

```
@param NetEventGroupingMode - The value to get the text for.

@return text representation with more detailed explanation of the specified ENetStatsCounterGroupingMode value.
```

<a id="sym-975429"></a>

## UE::Insights::NetworkingProfiler::NetStatsCounterNodeGroupingHelper::ToBrushName

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/ViewModels/NetStatsCounterNodeHelper.h, строка 68 · prototype

```
FName UE::Insights::NetworkingProfiler::NetStatsCounterNodeGroupingHelper::ToBrushName(const ENetStatsCounterGroupingMode NetEventGroupingMode)
```

[Разбор связанной реализации](symbols-0976.md#sym-975421)

Комментарий исходника

```
@param NetEventGroupingMode - The value to get the brush name for.

@return brush name of the specified ENetStatsCounterGroupingMode value.
```

<a id="sym-975430"></a>

## UE::Insights::NetworkingProfiler::FNetStatsCountersViewColumnFactory::CreateNetStatsCountersViewColumns

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/ViewModels/NetStatsCountersViewColumnFactory.cpp, строка 32 · function

```
void UE::Insights::NetworkingProfiler::FNetStatsCountersViewColumnFactory::CreateNetStatsCountersViewColumns(TArray<TSharedRef<FTableColumn>> & Columns)
```

AST · строки 32–43

```
34 Вызывает Columns.Reset()
36 Вызывает Columns.Add(CreateNameColumn())
37 Вызывает Columns.Add(CreateTypeColumn())
38 Вызывает Columns.Add(CreateInstanceCountColumn())
40 Вызывает Columns.Add(CreateSumColumn())
41 Вызывает Columns.Add(CreateMaxCountColumn())
42 Вызывает Columns.Add(CreateAverageCountColumn())
```

<a id="sym-975431"></a>

## UE::Insights::NetworkingProfiler::FNetStatsCountersViewColumnFactory::CreateNameColumn

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/ViewModels/NetStatsCountersViewColumnFactory.cpp, строка 47 · function

```
TSharedRef<FTableColumn> UE::Insights::NetworkingProfiler::FNetStatsCountersViewColumnFactory::CreateNameColumn()
```

AST · строки 47–76

```
49 Объявляет — TSharedRef<FTableColumn> ColumnRef = MakeShared<FTableColumn>(FNetStatsCountersViewColumns::NameColumnID);
50 Объявляет — FTableColumn& Column = *ColumnRef;
52 Вызывает Column.SetShortName(LOCTEXT("Name_ColumnName", "Name"))
53 Вызывает Column.SetTitleName(LOCTEXT("Name_ColumnTitle", "NetStatsCounter or Group Name"))
54 Вызывает Column.SetDescription(LOCTEXT("Name_ColumnDesc", "Name of the timer or group"))
56 Вызывает Column.SetFlags(ETableColumnFlags::ShouldBeVisible | ETableColumnFlags::CanBeFiltered | ETableColumnFlags::IsHierarchy)
60 Вызывает Column.SetHorizontalAlignment(HAlign_Left)
61 Вызывает Column.SetInitialWidth(206.0f)
62 Вызывает Column.SetMinWidth(42.0f)
64 Вызывает Column.SetDataType(ETableCellDataType::Text)
66 Объявляет — TSharedRef<ITableCellValueGetter> Getter = MakeShared<FDisplayNameValueGetter>();
67 Вызывает Column.SetValueGetter(Getter)
69 Объявляет — TSharedRef<ITableCellValueFormatter> Formatter = MakeShared<FTextValueFormatter>();
70 Вызывает Column.SetValueFormatter(Formatter)
72 Объявляет — TSharedRef<ITableCellValueSorter> Sorter = MakeShared<FSorterByName>(ColumnRef);
73 Вызывает Column.SetValueSorter(Sorter)
75 Возвращает ColumnRef
```

<a id="sym-975432"></a>

## UE::Insights::NetworkingProfiler::FNetStatsCountersViewColumnFactory::CreateTypeColumn

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/ViewModels/NetStatsCountersViewColumnFactory.cpp, строка 80 · function

```
TSharedRef<FTableColumn> UE::Insights::NetworkingProfiler::FNetStatsCountersViewColumnFactory::CreateTypeColumn()
```

AST · строки 80–118

```
82 Объявляет — TSharedRef<FTableColumn> ColumnRef = MakeShared<FTableColumn>(FNetStatsCountersViewColumns::TypeColumnID);
83 Объявляет — FTableColumn& Column = *ColumnRef;
85 Вызывает Column.SetShortName(LOCTEXT("Type_ColumnName", "Type"))
86 Вызывает Column.SetTitleName(LOCTEXT("Type_ColumnTitle", "Type"))
87 Вызывает Column.SetDescription(LOCTEXT("Type_ColumnDesc", "Type of counter or group"))
89 Вызывает Column.SetFlags(ETableColumnFlags::CanBeHidden | ETableColumnFlags::CanBeFiltered)
92 Вызывает Column.SetHorizontalAlignment(HAlign_Left)
93 Вызывает Column.SetInitialWidth(60.0f)
95 Вызывает Column.SetDataType(ETableCellDataType::Text)
97 Операция — class FNetStatsCounterTypeValueGetter : public FTableCellValueGetter { public: virtual const TOptional<FTableCellValue> GetValue(const FTableColumn& Column, const FBaseTreeNode& Node) const { ensure(Column.GetId() == FNetStatsCountersViewColumns::TypeColumnID); const FNetStatsCounterNode& NetStatsCounterNode = static_cast<const FNetStatsCounterNode&>(Node); return TOptional<FTableCellValue>(FTableCellValue(NetStatsCounterNodeTypeHelper::ToText(NetStatsCounterNode.GetType()))); } }
108 Объявляет — TSharedRef<ITableCellValueGetter> Getter = MakeShared<FNetStatsCounterTypeValueGetter>();
109 Вызывает Column.SetValueGetter(Getter)
111 Объявляет — TSharedRef<ITableCellValueFormatter> Formatter = MakeShared<FTextValueFormatter>();
112 Вызывает Column.SetValueFormatter(Formatter)
114 Объявляет — TSharedRef<ITableCellValueSorter> Sorter = MakeShared<FNetStatsCounterNodeSortingByEventType>(ColumnRef);
115 Вызывает Column.SetValueSorter(Sorter)
117 Возвращает ColumnRef
```

<a id="sym-975433"></a>

## UE::Insights::NetworkingProfiler::FNetStatsCountersViewColumnFactory::CreateTypeColumn::FNetStatsCounterTypeValueGetter::GetValue

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/ViewModels/NetStatsCountersViewColumnFactory.cpp, строка 100 · function

```
const TOptional<FTableCellValue> UE::Insights::NetworkingProfiler::FNetStatsCountersViewColumnFactory::CreateTypeColumn::FNetStatsCounterTypeValueGetter::GetValue(const FTableColumn & Column,const FBaseTreeNode & Node) const
```

AST · строки 100–105

```
102 Вызывает ensure(Column.GetId() == FNetStatsCountersViewColumns::TypeColumnID)
103 Объявляет — const FNetStatsCounterNode& NetStatsCounterNode = static_cast<const FNetStatsCounterNode&>(Node);
104 Возвращает TOptional<FTableCellValue>(FTableCellValue(NetStatsCounterNodeTypeHelper::ToText(NetStatsCounterNode.GetType())))
```

<a id="sym-975434"></a>

## UE::Insights::NetworkingProfiler::FNetStatsCountersViewColumnFactory::CreateInstanceCountColumn

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/ViewModels/NetStatsCountersViewColumnFactory.cpp, строка 122 · function

```
TSharedRef<FTableColumn> UE::Insights::NetworkingProfiler::FNetStatsCountersViewColumnFactory::CreateInstanceCountColumn()
```

AST · строки 122–158

```
124 Объявляет — TSharedRef<FTableColumn> ColumnRef = MakeShared<FTableColumn>(FNetStatsCountersViewColumns::InstanceCountColumnID);
125 Объявляет — FTableColumn& Column = *ColumnRef;
127 Вызывает Column.SetShortName(LOCTEXT("InstanceCount_ColumnName", "Count"))
128 Вызывает Column.SetTitleName(LOCTEXT("InstanceCount_ColumnTitle", "Count"))
129 Вызывает Column.SetDescription(LOCTEXT("InstanceCount_ColumnDesc", "Number of counters in the selected range"))
131 Вызывает Column.SetFlags(ETableColumnFlags::CanBeHidden | // ETableColumnFlags::ShouldBeVisible | ETableColumnFlags::CanBeFiltered)
135 Вызывает Column.SetHorizontalAlignment(HAlign_Right)
136 Вызывает Column.SetInitialWidth(60.0f)
138 Вызывает Column.SetDataType(ETableCellDataType::Int64)
140 Операция — class FInstanceCountValueGetter : public FTableCellValueGetter { public: virtual const TOptional<FTableCellValue> GetValue(const FTableColumn& Column, const FBaseTreeNode& Node) const { ensure(Column.GetId() == FNetStatsCountersViewColumns::InstanceCountColumnID); const FNetStatsCounterNode& NetStatsCounterNode = static_cast<const FNetStatsCounterNode&>(Node); return TOptional<FTableCellValue>(FTableCellValue(static_cast<int64>(NetStatsCounterNode.GetAggregatedStats().Count))); } }
151 Объявляет — TSharedRef<ITableCellValueGetter> Getter = MakeShared<FInstanceCountValueGetter>();
152 Вызывает Column.SetValueGetter(Getter)
154 Объявляет — TSharedRef<ITableCellValueFormatter> Formatter = MakeShared<FInt64ValueFormatterAsNumber>();
155 Вызывает Column.SetValueFormatter(Formatter)
157 Возвращает ColumnRef
```

<a id="sym-975435"></a>

## UE::Insights::NetworkingProfiler::FNetStatsCountersViewColumnFactory::CreateInstanceCountColumn::FInstanceCountValueGetter::GetValue

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/ViewModels/NetStatsCountersViewColumnFactory.cpp, строка 143 · function

```
const TOptional<FTableCellValue> UE::Insights::NetworkingProfiler::FNetStatsCountersViewColumnFactory::CreateInstanceCountColumn::FInstanceCountValueGetter::GetValue(const FTableColumn & Column,const FBaseTreeNode & Node) const
```

AST · строки 143–148

```
145 Вызывает ensure(Column.GetId() == FNetStatsCountersViewColumns::InstanceCountColumnID)
146 Объявляет — const FNetStatsCounterNode& NetStatsCounterNode = static_cast<const FNetStatsCounterNode&>(Node);
147 Возвращает TOptional<FTableCellValue>(FTableCellValue(static_cast<int64>(NetStatsCounterNode.GetAggregatedStats().Count)))
```

<a id="sym-975436"></a>

## UE::Insights::NetworkingProfiler::FNetStatsCountersViewColumnFactory::CreateSumColumn

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/ViewModels/NetStatsCountersViewColumnFactory.cpp, строка 164 · function

```
TSharedRef<FTableColumn> UE::Insights::NetworkingProfiler::FNetStatsCountersViewColumnFactory::CreateSumColumn()
```

AST · строки 164–214

```
166 Объявляет — TSharedRef<FTableColumn> ColumnRef = MakeShared<FTableColumn>(FNetStatsCountersViewColumns::SumColumnID);
167 Объявляет — FTableColumn& Column = *ColumnRef;
169 Вызывает Column.SetShortName(LOCTEXT("Sum_ColumnName", "Sum"))
170 Вызывает Column.SetTitleName(LOCTEXT("Sum_ColumnTitle", "Sum"))
171 Вызывает Column.SetDescription(LOCTEXT("Sum_ColumnDesc", "Total sum of selected NetStatsCounters"))
173 Вызывает Column.SetFlags(ETableColumnFlags::CanBeHidden | ETableColumnFlags::ShouldBeVisible | ETableColumnFlags::CanBeFiltered)
177 Вызывает Column.SetHorizontalAlignment(HAlign_Right)
178 Вызывает Column.SetInitialWidth(SumColumnInitialWidth)
180 Вызывает Column.SetDataType(ETableCellDataType::Int64)
181 Вызывает Column.SetAggregation(ETableColumnAggregation::Sum)
183 Операция — class FSumValueGetter : public FTableCellValueGetter { public: virtual const TOptional<FTableCellValue> GetValue(const FTableColumn& Column, const FBaseTreeNode& Node) const { ensure(Column.GetId() == FNetStatsCountersViewColumns::SumColumnID); const FNetStatsCounterNode& NetStatsCounterNode = static_cast<const FNetStatsCounterNode&>(Node); return TOptional<FTableCellValue>(FTableCellValue(static_cast<int64>(NetStatsCounterNode.GetAggregatedStats().Sum))); } }
194 Объявляет — TSharedRef<ITableCellValueGetter> Getter = MakeShared<FSumValueGetter>();
195 Вызывает Column.SetValueGetter(Getter)
197 Операция — class FSumFormatter : public FTableCellValueFormatter { public: virtual FText FormatValue(const FTableColumn& Column, const FBaseTreeNode& Node) const override { ensure(Column.GetId() == FNetStatsCountersViewColumns::SumColumnID); const FNetStatsCounterNode& NetStatsCounterNode = static_cast<const FNetStatsCounterNode&>(Node); return NetStatsCounterNode.GetTextForAggregatedStatsSum(); } }
207 Объявляет — TSharedRef<ITableCellValueFormatter> Formatter = MakeShared<FSumFormatter>();
208 Вызывает Column.SetValueFormatter(Formatter)
210 Объявляет — TSharedRef<ITableCellValueSorter> Sorter = MakeShared<FNetStatsCounterNodeSortingBySum>(ColumnRef);
211 Вызывает Column.SetValueSorter(Sorter)
213 Возвращает ColumnRef
```

<a id="sym-975437"></a>

## UE::Insights::NetworkingProfiler::FNetStatsCountersViewColumnFactory::CreateSumColumn::FSumValueGetter::GetValue

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/ViewModels/NetStatsCountersViewColumnFactory.cpp, строка 186 · function

```
const TOptional<FTableCellValue> UE::Insights::NetworkingProfiler::FNetStatsCountersViewColumnFactory::CreateSumColumn::FSumValueGetter::GetValue(const FTableColumn & Column,const FBaseTreeNode & Node) const
```

AST · строки 186–191

```
188 Вызывает ensure(Column.GetId() == FNetStatsCountersViewColumns::SumColumnID)
189 Объявляет — const FNetStatsCounterNode& NetStatsCounterNode = static_cast<const FNetStatsCounterNode&>(Node);
190 Возвращает TOptional<FTableCellValue>(FTableCellValue(static_cast<int64>(NetStatsCounterNode.GetAggregatedStats().Sum)))
```

<a id="sym-975438"></a>

## UE::Insights::NetworkingProfiler::FNetStatsCountersViewColumnFactory::CreateSumColumn::FSumFormatter::FormatValue

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/ViewModels/NetStatsCountersViewColumnFactory.cpp, строка 200 · function

```
FText UE::Insights::NetworkingProfiler::FNetStatsCountersViewColumnFactory::CreateSumColumn::FSumFormatter::FormatValue(const FTableColumn & Column,const FBaseTreeNode & Node) const
```

AST · строки 200–205

```
202 Вызывает ensure(Column.GetId() == FNetStatsCountersViewColumns::SumColumnID)
203 Объявляет — const FNetStatsCounterNode& NetStatsCounterNode = static_cast<const FNetStatsCounterNode&>(Node);
204 Возвращает NetStatsCounterNode.GetTextForAggregatedStatsSum()
```

<a id="sym-975439"></a>

## UE::Insights::NetworkingProfiler::FNetStatsCountersViewColumnFactory::CreateMaxCountColumn

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/ViewModels/NetStatsCountersViewColumnFactory.cpp, строка 218 · function

```
TSharedRef<FTableColumn> UE::Insights::NetworkingProfiler::FNetStatsCountersViewColumnFactory::CreateMaxCountColumn()
```

AST · строки 218–267

```
220 Объявляет — TSharedRef<FTableColumn> ColumnRef = MakeShared<FTableColumn>(FNetStatsCountersViewColumns::MaxCountColumnID);
221 Объявляет — FTableColumn& Column = *ColumnRef;
223 Вызывает Column.SetShortName(LOCTEXT("MaxCount_ColumnName", "Max"))
224 Вызывает Column.SetTitleName(LOCTEXT("MaxCount_ColumnTitle", "Max Count"))
225 Вызывает Column.SetDescription(LOCTEXT("MaxCount_ColumnDesc", "Maximum count of NetStatsCounters in the selected range"))
227 Вызывает Column.SetFlags(ETableColumnFlags::CanBeHidden | ETableColumnFlags::ShouldBeVisible | ETableColumnFlags::CanBeFiltered)
231 Вызывает Column.SetHorizontalAlignment(HAlign_Right)
232 Вызывает Column.SetInitialWidth(CountColumnInitialWidth)
234 Вызывает Column.SetDataType(ETableCellDataType::Int64)
236 Операция — class FMaxCountValueGetter : public FTableCellValueGetter { public: virtual const TOptional<FTableCellValue> GetValue(const FTableColumn& Column, const FBaseTreeNode& Node) const { ensure(Column.GetId() == FNetStatsCountersViewColumns::MaxCountColumnID); const FNetStatsCounterNode& NetStatsCounterNode = static_cast<const FNetStatsCounterNode&>(Node); return TOptional<FTableCellValue>(FTableCellValue(static_cast<int64>(NetStatsCounterNode.GetAggregatedStats().Max))); } }
247 Объявляет — TSharedRef<ITableCellValueGetter> Getter = MakeShared<FMaxCountValueGetter>();
248 Вызывает Column.SetValueGetter(Getter)
250 Операция — class FMaxCountFormatter : public FTableCellValueFormatter { public: virtual FText FormatValue(const FTableColumn& Column, const FBaseTreeNode& Node) const override { ensure(Column.GetId() == FNetStatsCountersViewColumns::MaxCountColumnID); const FNetStatsCounterNode& NetStatsCounterNode = static_cast<const FNetStatsCounterNode&>(Node); return NetStatsCounterNode.GetTextForAggregatedStatsMax(); } }
260 Объявляет — TSharedRef<ITableCellValueFormatter> Formatter = MakeShared<FMaxCountFormatter>();
261 Вызывает Column.SetValueFormatter(Formatter)
263 Объявляет — TSharedRef<ITableCellValueSorter> Sorter = MakeShared<FSorterByInt64Value>(ColumnRef);
264 Вызывает Column.SetValueSorter(Sorter)
266 Возвращает ColumnRef
```

<a id="sym-975440"></a>

## UE::Insights::NetworkingProfiler::FNetStatsCountersViewColumnFactory::CreateMaxCountColumn::FMaxCountValueGetter::GetValue

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/ViewModels/NetStatsCountersViewColumnFactory.cpp, строка 239 · function

```
const TOptional<FTableCellValue> UE::Insights::NetworkingProfiler::FNetStatsCountersViewColumnFactory::CreateMaxCountColumn::FMaxCountValueGetter::GetValue(const FTableColumn & Column,const FBaseTreeNode & Node) const
```

AST · строки 239–244

```
241 Вызывает ensure(Column.GetId() == FNetStatsCountersViewColumns::MaxCountColumnID)
242 Объявляет — const FNetStatsCounterNode& NetStatsCounterNode = static_cast<const FNetStatsCounterNode&>(Node);
243 Возвращает TOptional<FTableCellValue>(FTableCellValue(static_cast<int64>(NetStatsCounterNode.GetAggregatedStats().Max)))
```

<a id="sym-975441"></a>

## UE::Insights::NetworkingProfiler::FNetStatsCountersViewColumnFactory::CreateMaxCountColumn::FMaxCountFormatter::FormatValue

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/ViewModels/NetStatsCountersViewColumnFactory.cpp, строка 253 · function

```
FText UE::Insights::NetworkingProfiler::FNetStatsCountersViewColumnFactory::CreateMaxCountColumn::FMaxCountFormatter::FormatValue(const FTableColumn & Column,const FBaseTreeNode & Node) const
```

AST · строки 253–258

```
255 Вызывает ensure(Column.GetId() == FNetStatsCountersViewColumns::MaxCountColumnID)
256 Объявляет — const FNetStatsCounterNode& NetStatsCounterNode = static_cast<const FNetStatsCounterNode&>(Node);
257 Возвращает NetStatsCounterNode.GetTextForAggregatedStatsMax()
```

<a id="sym-975442"></a>

## UE::Insights::NetworkingProfiler::FNetStatsCountersViewColumnFactory::CreateAverageCountColumn

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/ViewModels/NetStatsCountersViewColumnFactory.cpp, строка 271 · function

```
TSharedRef<FTableColumn> UE::Insights::NetworkingProfiler::FNetStatsCountersViewColumnFactory::CreateAverageCountColumn()
```

AST · строки 271–320

```
273 Объявляет — TSharedRef<FTableColumn> ColumnRef = MakeShared<FTableColumn>(FNetStatsCountersViewColumns::AverageCountColumnID);
274 Объявляет — FTableColumn& Column = *ColumnRef;
276 Вызывает Column.SetShortName(LOCTEXT("AvgInclusive_ColumnName", "Avg"))
277 Вызывает Column.SetTitleName(LOCTEXT("AvgInclusive_ColumnTitle", "Average count"))
278 Вызывает Column.SetDescription(LOCTEXT("AvgInclusive_ColumnDesc", "Average count in selected range"))
280 Вызывает Column.SetFlags(ETableColumnFlags::CanBeHidden | ETableColumnFlags::ShouldBeVisible | ETableColumnFlags::CanBeFiltered)
284 Вызывает Column.SetHorizontalAlignment(HAlign_Right)
285 Вызывает Column.SetInitialWidth(CountColumnInitialWidth)
287 Вызывает Column.SetDataType(ETableCellDataType::Int64)
289 Операция — class FAverageCountValueGetter : public FTableCellValueGetter { public: virtual const TOptional<FTableCellValue> GetValue(const FTableColumn& Column, const FBaseTreeNode& Node) const { ensure(Column.GetId() == FNetStatsCountersViewColumns::AverageCountColumnID); const FNetStatsCounterNode& NetStatsCounterNode = static_cast<const FNetStatsCounterNode&>(Node); return TOptional<FTableCellValue>(FTableCellValue(static_cast<int64>(NetStatsCounterNode.GetAggregatedStats().Average))); } }
300 Объявляет — TSharedRef<ITableCellValueGetter> Getter = MakeShared<FAverageCountValueGetter>();
301 Вызывает Column.SetValueGetter(Getter)
303 Операция — class FAverageCountFormatter : public FTableCellValueFormatter { public: virtual FText FormatValue(const FTableColumn& Column, const FBaseTreeNode& Node) const override { ensure(Column.GetId() == FNetStatsCountersViewColumns::AverageCountColumnID); const FNetStatsCounterNode& NetStatsCounterNode = static_cast<const FNetStatsCounterNode&>(Node); return NetStatsCounterNode.GetTextForAggregatedStatsAverage(); } }
313 Объявляет — TSharedRef<ITableCellValueFormatter> Formatter = MakeShared<FAverageCountFormatter>();
314 Вызывает Column.SetValueFormatter(Formatter)
316 Объявляет — TSharedRef<ITableCellValueSorter> Sorter = MakeShared<FSorterByInt64Value>(ColumnRef);
317 Вызывает Column.SetValueSorter(Sorter)
319 Возвращает ColumnRef
```

<a id="sym-975443"></a>

## UE::Insights::NetworkingProfiler::FNetStatsCountersViewColumnFactory::CreateAverageCountColumn::FAverageCountValueGetter::GetValue

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/ViewModels/NetStatsCountersViewColumnFactory.cpp, строка 292 · function

```
const TOptional<FTableCellValue> UE::Insights::NetworkingProfiler::FNetStatsCountersViewColumnFactory::CreateAverageCountColumn::FAverageCountValueGetter::GetValue(const FTableColumn & Column,const FBaseTreeNode & Node) const
```

AST · строки 292–297

```
294 Вызывает ensure(Column.GetId() == FNetStatsCountersViewColumns::AverageCountColumnID)
295 Объявляет — const FNetStatsCounterNode& NetStatsCounterNode = static_cast<const FNetStatsCounterNode&>(Node);
296 Возвращает TOptional<FTableCellValue>(FTableCellValue(static_cast<int64>(NetStatsCounterNode.GetAggregatedStats().Average)))
```

<a id="sym-975444"></a>

## UE::Insights::NetworkingProfiler::FNetStatsCountersViewColumnFactory::CreateAverageCountColumn::FAverageCountFormatter::FormatValue

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/ViewModels/NetStatsCountersViewColumnFactory.cpp, строка 306 · function

```
FText UE::Insights::NetworkingProfiler::FNetStatsCountersViewColumnFactory::CreateAverageCountColumn::FAverageCountFormatter::FormatValue(const FTableColumn & Column,const FBaseTreeNode & Node) const
```

AST · строки 306–311

```
308 Вызывает ensure(Column.GetId() == FNetStatsCountersViewColumns::AverageCountColumnID)
309 Объявляет — const FNetStatsCounterNode& NetStatsCounterNode = static_cast<const FNetStatsCounterNode&>(Node);
310 Возвращает NetStatsCounterNode.GetTextForAggregatedStatsAverage()
```

<a id="sym-975445"></a>

## UE::Insights::NetworkingProfiler::FNetStatsCountersViewColumnFactory::CreateNetStatsCountersViewColumns

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/ViewModels/NetStatsCountersViewColumnFactory.h, строка 30 · prototype

```
void UE::Insights::NetworkingProfiler::FNetStatsCountersViewColumnFactory::CreateNetStatsCountersViewColumns(TArray<TSharedRef<FTableColumn>> & Columns)
```

[Разбор связанной реализации](symbols-0976.md#sym-975430)

<a id="sym-975446"></a>

## UE::Insights::NetworkingProfiler::FNetStatsCountersViewColumnFactory::CreateNameColumn

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/ViewModels/NetStatsCountersViewColumnFactory.h, строка 32 · prototype

```
TSharedRef<FTableColumn> UE::Insights::NetworkingProfiler::FNetStatsCountersViewColumnFactory::CreateNameColumn()
```

[Разбор связанной реализации](symbols-0976.md#sym-975431)

<a id="sym-975447"></a>

## UE::Insights::NetworkingProfiler::FNetStatsCountersViewColumnFactory::CreateTypeColumn

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/ViewModels/NetStatsCountersViewColumnFactory.h, строка 33 · prototype

```
TSharedRef<FTableColumn> UE::Insights::NetworkingProfiler::FNetStatsCountersViewColumnFactory::CreateTypeColumn()
```

[Разбор связанной реализации](symbols-0976.md#sym-975432)

<a id="sym-975448"></a>

## UE::Insights::NetworkingProfiler::FNetStatsCountersViewColumnFactory::CreateInstanceCountColumn

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/ViewModels/NetStatsCountersViewColumnFactory.h, строка 34 · prototype

```
TSharedRef<FTableColumn> UE::Insights::NetworkingProfiler::FNetStatsCountersViewColumnFactory::CreateInstanceCountColumn()
```

[Разбор связанной реализации](symbols-0976.md#sym-975434)

<a id="sym-975449"></a>

## UE::Insights::NetworkingProfiler::FNetStatsCountersViewColumnFactory::CreateSumColumn

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/ViewModels/NetStatsCountersViewColumnFactory.h, строка 35 · prototype

```
TSharedRef<FTableColumn> UE::Insights::NetworkingProfiler::FNetStatsCountersViewColumnFactory::CreateSumColumn()
```

[Разбор связанной реализации](symbols-0976.md#sym-975436)

<a id="sym-975450"></a>

## UE::Insights::NetworkingProfiler::FNetStatsCountersViewColumnFactory::CreateMaxCountColumn

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/ViewModels/NetStatsCountersViewColumnFactory.h, строка 36 · prototype

```
TSharedRef<FTableColumn> UE::Insights::NetworkingProfiler::FNetStatsCountersViewColumnFactory::CreateMaxCountColumn()
```

[Разбор связанной реализации](symbols-0976.md#sym-975439)

<a id="sym-975451"></a>

## UE::Insights::NetworkingProfiler::FNetStatsCountersViewColumnFactory::CreateAverageCountColumn

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/ViewModels/NetStatsCountersViewColumnFactory.h, строка 37 · prototype

```
TSharedRef<FTableColumn> UE::Insights::NetworkingProfiler::FNetStatsCountersViewColumnFactory::CreateAverageCountColumn()
```

[Разбор связанной реализации](symbols-0976.md#sym-975442)

<a id="sym-975452"></a>

## UE::Insights::NetworkingProfiler::FNetStatsViewColumnFactory::CreateNetStatsViewColumns

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/ViewModels/NetStatsViewColumnFactory.cpp, строка 39 · function

```
void UE::Insights::NetworkingProfiler::FNetStatsViewColumnFactory::CreateNetStatsViewColumns(TArray<TSharedRef<FTableColumn>> & Columns)
```

AST · строки 39–55

```
41 Вызывает Columns.Reset()
43 Вызывает Columns.Add(CreateNameColumn())
44 Вызывает Columns.Add(CreateTypeColumn())
45 Вызывает Columns.Add(CreateLevelColumn())
46 Вызывает Columns.Add(CreateInstanceCountColumn())
48 Вызывает Columns.Add(CreateTotalInclusiveSizeColumn())
49 Вызывает Columns.Add(CreateMaxInclusiveSizeColumn())
50 Вызывает Columns.Add(CreateAverageInclusiveSizeColumn())
52 Вызывает Columns.Add(CreateTotalExclusiveSizeColumn())
53 Вызывает Columns.Add(CreateMaxExclusiveSizeColumn())
```

<a id="sym-975453"></a>

## UE::Insights::NetworkingProfiler::FNetStatsViewColumnFactory::CreateNameColumn

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/ViewModels/NetStatsViewColumnFactory.cpp, строка 59 · function

```
TSharedRef<FTableColumn> UE::Insights::NetworkingProfiler::FNetStatsViewColumnFactory::CreateNameColumn()
```

AST · строки 59–88

```
61 Объявляет — TSharedRef<FTableColumn> ColumnRef = MakeShared<FTableColumn>(FNetStatsViewColumns::NameColumnID);
62 Объявляет — FTableColumn& Column = *ColumnRef;
64 Вызывает Column.SetShortName(LOCTEXT("Name_ColumnName", "Name"))
65 Вызывает Column.SetTitleName(LOCTEXT("Name_ColumnTitle", "NetEvent or Group Name"))
66 Вызывает Column.SetDescription(LOCTEXT("Name_ColumnDesc", "Name of the timer or group"))
68 Вызывает Column.SetFlags(ETableColumnFlags::ShouldBeVisible | ETableColumnFlags::CanBeFiltered | ETableColumnFlags::IsHierarchy)
72 Вызывает Column.SetHorizontalAlignment(HAlign_Left)
73 Вызывает Column.SetInitialWidth(206.0f)
74 Вызывает Column.SetMinWidth(42.0f)
76 Вызывает Column.SetDataType(ETableCellDataType::Text)
78 Объявляет — TSharedRef<ITableCellValueGetter> Getter = MakeShared<FDisplayNameValueGetter>();
79 Вызывает Column.SetValueGetter(Getter)
81 Объявляет — TSharedRef<ITableCellValueFormatter> Formatter = MakeShared<FTextValueFormatter>();
82 Вызывает Column.SetValueFormatter(Formatter)
84 Объявляет — TSharedRef<ITableCellValueSorter> Sorter = MakeShared<FSorterByName>(ColumnRef);
85 Вызывает Column.SetValueSorter(Sorter)
87 Возвращает ColumnRef
```

<a id="sym-975454"></a>

## UE::Insights::NetworkingProfiler::FNetStatsViewColumnFactory::CreateTypeColumn

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/ViewModels/NetStatsViewColumnFactory.cpp, строка 92 · function

```
TSharedRef<FTableColumn> UE::Insights::NetworkingProfiler::FNetStatsViewColumnFactory::CreateTypeColumn()
```

AST · строки 92–132

```
94 Объявляет — TSharedRef<FTableColumn> ColumnRef = MakeShared<FTableColumn>(FNetStatsViewColumns::TypeColumnID);
95 Объявляет — FTableColumn& Column = *ColumnRef;
97 Вызывает Column.SetShortName(LOCTEXT("Type_ColumnName", "Type"))
98 Вызывает Column.SetTitleName(LOCTEXT("Type_ColumnTitle", "Type"))
99 Вызывает Column.SetDescription(LOCTEXT("Type_ColumnDesc", "Type of timer or group"))
101 Вызывает Column.SetFlags(ETableColumnFlags::CanBeHidden | //ETableColumnFlags::ShouldBeVisible | ETableColumnFlags::CanBeFiltered)
105 Вызывает Column.SetHorizontalAlignment(HAlign_Left)
106 Вызывает Column.SetInitialWidth(60.0f)
108 Вызывает Column.SetDataType(ETableCellDataType::Text)
110 Операция — class FNetEventTypeValueGetter : public FTableCellValueGetter { public: virtual const TOptional<FTableCellValue> GetValue(const FTableColumn& Column, const FBaseTreeNode& Node) const { ensure(Column.GetId() == FNetStatsViewColumns::TypeColumnID); const FNetEventNode& NetEventNode = static_cast<const FNetEventNode&>(Node); return TOptional<FTableCellValue>(FTableCellValue(NetEventNodeTypeHelper::ToText(NetEventNode.GetType()))); } }
121 Объявляет — TSharedRef<ITableCellValueGetter> Getter = MakeShared<FNetEventTypeValueGetter>();
122 Вызывает Column.SetValueGetter(Getter)
124 Объявляет — TSharedRef<ITableCellValueFormatter> Formatter = MakeShared<FTextValueFormatter>();
125 Вызывает Column.SetValueFormatter(Formatter)
128 Объявляет — TSharedRef<ITableCellValueSorter> Sorter = MakeShared<FNetEventNodeSortingByEventType>(ColumnRef);
129 Вызывает Column.SetValueSorter(Sorter)
131 Возвращает ColumnRef
```

<a id="sym-975455"></a>

## UE::Insights::NetworkingProfiler::FNetStatsViewColumnFactory::CreateTypeColumn::FNetEventTypeValueGetter::GetValue

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/ViewModels/NetStatsViewColumnFactory.cpp, строка 113 · function

```
const TOptional<FTableCellValue> UE::Insights::NetworkingProfiler::FNetStatsViewColumnFactory::CreateTypeColumn::FNetEventTypeValueGetter::GetValue(const FTableColumn & Column,const FBaseTreeNode & Node) const
```

AST · строки 113–118

```
115 Вызывает ensure(Column.GetId() == FNetStatsViewColumns::TypeColumnID)
116 Объявляет — const FNetEventNode& NetEventNode = static_cast<const FNetEventNode&>(Node);
117 Возвращает TOptional<FTableCellValue>(FTableCellValue(NetEventNodeTypeHelper::ToText(NetEventNode.GetType())))
```

<a id="sym-975456"></a>

## UE::Insights::NetworkingProfiler::FNetStatsViewColumnFactory::CreateLevelColumn

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/ViewModels/NetStatsViewColumnFactory.cpp, строка 136 · function

```
TSharedRef<FTableColumn> UE::Insights::NetworkingProfiler::FNetStatsViewColumnFactory::CreateLevelColumn()
```

AST · строки 136–175

```
138 Объявляет — TSharedRef<FTableColumn> ColumnRef = MakeShared<FTableColumn>(FNetStatsViewColumns::LevelColumnID);
139 Объявляет — FTableColumn& Column = *ColumnRef;
141 Вызывает Column.SetShortName(LOCTEXT("Level_ColumnName", "Level"))
142 Вызывает Column.SetTitleName(LOCTEXT("Level_ColumnTitle", "Level"))
143 Вызывает Column.SetDescription(LOCTEXT("Level_ColumnDesc", "Level of net event instances"))
145 Вызывает Column.SetFlags(ETableColumnFlags::CanBeHidden | //ETableColumnFlags::ShouldBeVisible | ETableColumnFlags::CanBeFiltered)
149 Вызывает Column.SetHorizontalAlignment(HAlign_Right)
150 Вызывает Column.SetInitialWidth(40.0f)
152 Вызывает Column.SetDataType(ETableCellDataType::Int64)
154 Операция — class FLevelValueGetter : public FTableCellValueGetter { public: virtual const TOptional<FTableCellValue> GetValue(const FTableColumn& Column, const FBaseTreeNode& Node) const { ensure(Column.GetId() == FNetStatsViewColumns::LevelColumnID); const FNetEventNode& NetEventNode = static_cast<const FNetEventNode&>(Node); return TOptional<FTableCellValue>(FTableCellValue(static_cast<int64>(NetEventNode.GetLevel()))); } }
165 Объявляет — TSharedRef<ITableCellValueGetter> Getter = MakeShared<FLevelValueGetter>();
166 Вызывает Column.SetValueGetter(Getter)
168 Объявляет — TSharedRef<ITableCellValueFormatter> Formatter = MakeShared<FInt64ValueFormatterAsNumber>();
169 Вызывает Column.SetValueFormatter(Formatter)
171 Объявляет — TSharedRef<ITableCellValueSorter> Sorter = MakeShared<FSorterByInt64Value>(ColumnRef);
172 Вызывает Column.SetValueSorter(Sorter)
174 Возвращает ColumnRef
```

<a id="sym-975457"></a>

## UE::Insights::NetworkingProfiler::FNetStatsViewColumnFactory::CreateLevelColumn::FLevelValueGetter::GetValue

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/ViewModels/NetStatsViewColumnFactory.cpp, строка 157 · function

```
const TOptional<FTableCellValue> UE::Insights::NetworkingProfiler::FNetStatsViewColumnFactory::CreateLevelColumn::FLevelValueGetter::GetValue(const FTableColumn & Column,const FBaseTreeNode & Node) const
```

AST · строки 157–162

```
159 Вызывает ensure(Column.GetId() == FNetStatsViewColumns::LevelColumnID)
160 Объявляет — const FNetEventNode& NetEventNode = static_cast<const FNetEventNode&>(Node);
161 Возвращает TOptional<FTableCellValue>(FTableCellValue(static_cast<int64>(NetEventNode.GetLevel())))
```

<a id="sym-975458"></a>

## UE::Insights::NetworkingProfiler::FNetStatsViewColumnFactory::CreateInstanceCountColumn

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/ViewModels/NetStatsViewColumnFactory.cpp, строка 179 · function

```
TSharedRef<FTableColumn> UE::Insights::NetworkingProfiler::FNetStatsViewColumnFactory::CreateInstanceCountColumn()
```

AST · строки 179–220

```
181 Объявляет — TSharedRef<FTableColumn> ColumnRef = MakeShared<FTableColumn>(FNetStatsViewColumns::InstanceCountColumnID);
182 Объявляет — FTableColumn& Column = *ColumnRef;
184 Вызывает Column.SetShortName(LOCTEXT("InstanceCount_ColumnName", "Count"))
185 Вызывает Column.SetTitleName(LOCTEXT("InstanceCount_ColumnTitle", "Instance Count"))
186 Вызывает Column.SetDescription(LOCTEXT("InstanceCount_ColumnDesc", "Number of net event instances"))
188 Вызывает Column.SetFlags(ETableColumnFlags::CanBeHidden | ETableColumnFlags::ShouldBeVisible | ETableColumnFlags::CanBeFiltered)
192 Вызывает Column.SetHorizontalAlignment(HAlign_Right)
193 Вызывает Column.SetInitialWidth(60.0f)
195 Вызывает Column.SetDataType(ETableCellDataType::Int64)
197 Операция — class FInstanceCountValueGetter : public FTableCellValueGetter { public: virtual const TOptional<FTableCellValue> GetValue(const FTableColumn& Column, const FBaseTreeNode& Node) const { ensure(Column.GetId() == FNetStatsViewColumns::InstanceCountColumnID); const FNetEventNode& NetEventNode = static_cast<const FNetEventNode&>(Node); return TOptional<FTableCellValue>(FTableCellValue(static_cast<int64>(NetEventNode.GetAggregatedStats().InstanceCount))); } }
208 Объявляет — TSharedRef<ITableCellValueGetter> Getter = MakeShared<FInstanceCountValueGetter>();
209 Вызывает Column.SetValueGetter(Getter)
211 Объявляет — TSharedRef<ITableCellValueFormatter> Formatter = MakeShared<FInt64ValueFormatterAsNumber>();
212 Вызывает Column.SetValueFormatter(Formatter)
215 Объявляет — TSharedRef<ITableCellValueSorter> Sorter = MakeShared<FNetEventNodeSortingByInstanceCount>(ColumnRef);
216 Вызывает Column.SetValueSorter(Sorter)
217 Вызывает Column.SetInitialSortMode(EColumnSortMode::Descending)
219 Возвращает ColumnRef
```

<a id="sym-975459"></a>

## UE::Insights::NetworkingProfiler::FNetStatsViewColumnFactory::CreateInstanceCountColumn::FInstanceCountValueGetter::GetValue

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/ViewModels/NetStatsViewColumnFactory.cpp, строка 200 · function

```
const TOptional<FTableCellValue> UE::Insights::NetworkingProfiler::FNetStatsViewColumnFactory::CreateInstanceCountColumn::FInstanceCountValueGetter::GetValue(const FTableColumn & Column,const FBaseTreeNode & Node) const
```

AST · строки 200–205

```
202 Вызывает ensure(Column.GetId() == FNetStatsViewColumns::InstanceCountColumnID)
203 Объявляет — const FNetEventNode& NetEventNode = static_cast<const FNetEventNode&>(Node);
204 Возвращает TOptional<FTableCellValue>(FTableCellValue(static_cast<int64>(NetEventNode.GetAggregatedStats().InstanceCount)))
```

<a id="sym-975460"></a>

## UE::Insights::NetworkingProfiler::FNetStatsViewColumnFactory::CreateTotalInclusiveSizeColumn

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/ViewModels/NetStatsViewColumnFactory.cpp, строка 226 · function

```
TSharedRef<FTableColumn> UE::Insights::NetworkingProfiler::FNetStatsViewColumnFactory::CreateTotalInclusiveSizeColumn()
```

AST · строки 226–268

```
228 Объявляет — TSharedRef<FTableColumn> ColumnRef = MakeShared<FTableColumn>(FNetStatsViewColumns::TotalInclusiveSizeColumnID);
229 Объявляет — FTableColumn& Column = *ColumnRef;
231 Вызывает Column.SetShortName(LOCTEXT("TotalInclusive_ColumnName", "Incl"))
232 Вызывает Column.SetTitleName(LOCTEXT("TotalInclusive_ColumnTitle", "Total Inclusive Size"))
233 Вызывает Column.SetDescription(LOCTEXT("TotalInclusive_ColumnDesc", "Total inclusive size (bits) of selected net event instances"))
235 Вызывает Column.SetFlags(ETableColumnFlags::CanBeHidden | ETableColumnFlags::ShouldBeVisible | ETableColumnFlags::CanBeFiltered)
239 Вызывает Column.SetHorizontalAlignment(HAlign_Right)
240 Вызывает Column.SetInitialWidth(TotalSizeColumnInitialWidth)
242 Вызывает Column.SetDataType(ETableCellDataType::Int64)
243 Вызывает Column.SetAggregation(ETableColumnAggregation::Sum)
245 Операция — class FTotalInclusiveValueGetter : public FTableCellValueGetter { public: virtual const TOptional<FTableCellValue> GetValue(const FTableColumn& Column, const FBaseTreeNode& Node) const { ensure(Column.GetId() == FNetStatsViewColumns::TotalInclusiveSizeColumnID); const FNetEventNode& NetEventNode = static_cast<const FNetEventNode&>(Node); return TOptional<FTableCellValue>(FTableCellValue(static_cast<int64>(NetEventNode.GetAggregatedStats().TotalInclusive))); } }
256 Объявляет — TSharedRef<ITableCellValueGetter> Getter = MakeShared<FTotalInclusiveValueGetter>();
257 Вызывает Column.SetValueGetter(Getter)
259 Объявляет — TSharedRef<ITableCellValueFormatter> Formatter = MakeShared<FInt64ValueFormatterAsNumber>();
260 Вызывает Column.SetValueFormatter(Formatter)
263 Объявляет — TSharedRef<ITableCellValueSorter> Sorter = MakeShared<FNetEventNodeSortingByTotalInclusiveSize>(ColumnRef);
264 Вызывает Column.SetValueSorter(Sorter)
265 Вызывает Column.SetInitialSortMode(EColumnSortMode::Descending)
267 Возвращает ColumnRef
```

<a id="sym-975461"></a>

## UE::Insights::NetworkingProfiler::FNetStatsViewColumnFactory::CreateTotalInclusiveSizeColumn::FTotalInclusiveValueGetter::GetValue

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/ViewModels/NetStatsViewColumnFactory.cpp, строка 248 · function

```
const TOptional<FTableCellValue> UE::Insights::NetworkingProfiler::FNetStatsViewColumnFactory::CreateTotalInclusiveSizeColumn::FTotalInclusiveValueGetter::GetValue(const FTableColumn & Column,const FBaseTreeNode & Node) const
```

AST · строки 248–253

```
250 Вызывает ensure(Column.GetId() == FNetStatsViewColumns::TotalInclusiveSizeColumnID)
251 Объявляет — const FNetEventNode& NetEventNode = static_cast<const FNetEventNode&>(Node);
252 Возвращает TOptional<FTableCellValue>(FTableCellValue(static_cast<int64>(NetEventNode.GetAggregatedStats().TotalInclusive)))
```

<a id="sym-975462"></a>

## UE::Insights::NetworkingProfiler::FNetStatsViewColumnFactory::CreateMaxInclusiveSizeColumn

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/ViewModels/NetStatsViewColumnFactory.cpp, строка 272 · function

```
TSharedRef<FTableColumn> UE::Insights::NetworkingProfiler::FNetStatsViewColumnFactory::CreateMaxInclusiveSizeColumn()
```

AST · строки 272–312

```
274 Объявляет — TSharedRef<FTableColumn> ColumnRef = MakeShared<FTableColumn>(FNetStatsViewColumns::MaxInclusiveSizeColumnID);
275 Объявляет — FTableColumn& Column = *ColumnRef;
277 Вызывает Column.SetShortName(LOCTEXT("MaxInclusive_ColumnName", "I.Max"))
278 Вызывает Column.SetTitleName(LOCTEXT("MaxInclusive_ColumnTitle", "Max Inclusive Size"))
279 Вызывает Column.SetDescription(LOCTEXT("MaxInclusive_ColumnDesc", "Maximum inclusive size (bits) of selected net event instances"))
281 Вызывает Column.SetFlags(ETableColumnFlags::CanBeHidden | ETableColumnFlags::ShouldBeVisible | ETableColumnFlags::CanBeFiltered)
285 Вызывает Column.SetHorizontalAlignment(HAlign_Right)
286 Вызывает Column.SetInitialWidth(SizeColumnInitialWidth)
288 Вызывает Column.SetDataType(ETableCellDataType::Int64)
290 Операция — class FMaxInclusiveValueGetter : public FTableCellValueGetter { public: virtual const TOptional<FTableCellValue> GetValue(const FTableColumn& Column, const FBaseTreeNode& Node) const { ensure(Column.GetId() == FNetStatsViewColumns::MaxInclusiveSizeColumnID); const FNetEventNode& NetEventNode = static_cast<const FNetEventNode&>(Node); return TOptional<FTableCellValue>(FTableCellValue(static_cast<int64>(NetEventNode.GetAggregatedStats().MaxInclusive))); } }
301 Объявляет — TSharedRef<ITableCellValueGetter> Getter = MakeShared<FMaxInclusiveValueGetter>();
302 Вызывает Column.SetValueGetter(Getter)
304 Объявляет — TSharedRef<ITableCellValueFormatter> Formatter = MakeShared<FInt64ValueFormatterAsNumber>();
305 Вызывает Column.SetValueFormatter(Formatter)
307 Объявляет — TSharedRef<ITableCellValueSorter> Sorter = MakeShared<FSorterByInt64Value>(ColumnRef);
308 Вызывает Column.SetValueSorter(Sorter)
309 Вызывает Column.SetInitialSortMode(EColumnSortMode::Descending)
311 Возвращает ColumnRef
```

<a id="sym-975463"></a>

## UE::Insights::NetworkingProfiler::FNetStatsViewColumnFactory::CreateMaxInclusiveSizeColumn::FMaxInclusiveValueGetter::GetValue

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/ViewModels/NetStatsViewColumnFactory.cpp, строка 293 · function

```
const TOptional<FTableCellValue> UE::Insights::NetworkingProfiler::FNetStatsViewColumnFactory::CreateMaxInclusiveSizeColumn::FMaxInclusiveValueGetter::GetValue(const FTableColumn & Column,const FBaseTreeNode & Node) const
```

AST · строки 293–298

```
295 Вызывает ensure(Column.GetId() == FNetStatsViewColumns::MaxInclusiveSizeColumnID)
296 Объявляет — const FNetEventNode& NetEventNode = static_cast<const FNetEventNode&>(Node);
297 Возвращает TOptional<FTableCellValue>(FTableCellValue(static_cast<int64>(NetEventNode.GetAggregatedStats().MaxInclusive)))
```

<a id="sym-975464"></a>

## UE::Insights::NetworkingProfiler::FNetStatsViewColumnFactory::CreateAverageInclusiveSizeColumn

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/ViewModels/NetStatsViewColumnFactory.cpp, строка 316 · function

```
TSharedRef<FTableColumn> UE::Insights::NetworkingProfiler::FNetStatsViewColumnFactory::CreateAverageInclusiveSizeColumn()
```

AST · строки 316–356

```
318 Объявляет — TSharedRef<FTableColumn> ColumnRef = MakeShared<FTableColumn>(FNetStatsViewColumns::AverageInclusiveSizeColumnID);
319 Объявляет — FTableColumn& Column = *ColumnRef;
321 Вызывает Column.SetShortName(LOCTEXT("AvgInclusive_ColumnName", "I.Avg"))
322 Вызывает Column.SetTitleName(LOCTEXT("AvgInclusive_ColumnTitle", "Average Inclusive Size"))
323 Вызывает Column.SetDescription(LOCTEXT("AvgInclusive_ColumnDesc", "Average inclusive size (bits) of selected net event instances"))
325 Вызывает Column.SetFlags(ETableColumnFlags::CanBeHidden | ETableColumnFlags::ShouldBeVisible | ETableColumnFlags::CanBeFiltered)
329 Вызывает Column.SetHorizontalAlignment(HAlign_Right)
330 Вызывает Column.SetInitialWidth(SizeColumnInitialWidth)
332 Вызывает Column.SetDataType(ETableCellDataType::Int64)
334 Операция — class FAverageInclusiveValueGetter : public FTableCellValueGetter { public: virtual const TOptional<FTableCellValue> GetValue(const FTableColumn& Column, const FBaseTreeNode& Node) const { ensure(Column.GetId() == FNetStatsViewColumns::AverageInclusiveSizeColumnID); const FNetEventNode& NetEventNode = static_cast<const FNetEventNode&>(Node); return TOptional<FTableCellValue>(FTableCellValue(static_cast<int64>(NetEventNode.GetAggregatedStats().AverageInclusive))); } }
345 Объявляет — TSharedRef<ITableCellValueGetter> Getter = MakeShared<FAverageInclusiveValueGetter>();
346 Вызывает Column.SetValueGetter(Getter)
348 Объявляет — TSharedRef<ITableCellValueFormatter> Formatter = MakeShared<FInt64ValueFormatterAsNumber>();
349 Вызывает Column.SetValueFormatter(Formatter)
351 Объявляет — TSharedRef<ITableCellValueSorter> Sorter = MakeShared<FSorterByInt64Value>(ColumnRef);
352 Вызывает Column.SetValueSorter(Sorter)
353 Вызывает Column.SetInitialSortMode(EColumnSortMode::Descending)
355 Возвращает ColumnRef
```

<a id="sym-975465"></a>

## UE::Insights::NetworkingProfiler::FNetStatsViewColumnFactory::CreateAverageInclusiveSizeColumn::FAverageInclusiveValueGetter::GetValue

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/ViewModels/NetStatsViewColumnFactory.cpp, строка 337 · function

```
const TOptional<FTableCellValue> UE::Insights::NetworkingProfiler::FNetStatsViewColumnFactory::CreateAverageInclusiveSizeColumn::FAverageInclusiveValueGetter::GetValue(const FTableColumn & Column,const FBaseTreeNode & Node) const
```

AST · строки 337–342

```
339 Вызывает ensure(Column.GetId() == FNetStatsViewColumns::AverageInclusiveSizeColumnID)
340 Объявляет — const FNetEventNode& NetEventNode = static_cast<const FNetEventNode&>(Node);
341 Возвращает TOptional<FTableCellValue>(FTableCellValue(static_cast<int64>(NetEventNode.GetAggregatedStats().AverageInclusive)))
```

<a id="sym-975466"></a>

## UE::Insights::NetworkingProfiler::FNetStatsViewColumnFactory::CreateTotalExclusiveSizeColumn

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/ViewModels/NetStatsViewColumnFactory.cpp, строка 362 · function

```
TSharedRef<FTableColumn> UE::Insights::NetworkingProfiler::FNetStatsViewColumnFactory::CreateTotalExclusiveSizeColumn()
```

AST · строки 362–404

```
364 Объявляет — TSharedRef<FTableColumn> ColumnRef = MakeShared<FTableColumn>(FNetStatsViewColumns::TotalExclusiveSizeColumnID);
365 Объявляет — FTableColumn& Column = *ColumnRef;
367 Вызывает Column.SetShortName(LOCTEXT("TotalExclusive_ColumnName", "Excl"))
368 Вызывает Column.SetTitleName(LOCTEXT("TotalExclusive_ColumnTitle", "Total Exclusive Size"))
369 Вызывает Column.SetDescription(LOCTEXT("TotalExclusive_ColumnDesc", "Total exclusive size (bits) of selected net event instances"))
371 Вызывает Column.SetFlags(ETableColumnFlags::CanBeHidden | ETableColumnFlags::ShouldBeVisible | ETableColumnFlags::CanBeFiltered)
375 Вызывает Column.SetHorizontalAlignment(HAlign_Right)
376 Вызывает Column.SetInitialWidth(TotalSizeColumnInitialWidth)
378 Вызывает Column.SetDataType(ETableCellDataType::Int64)
379 Вызывает Column.SetAggregation(ETableColumnAggregation::Sum)
381 Операция — class FTotalExclusiveValueGetter : public FTableCellValueGetter { public: virtual const TOptional<FTableCellValue> GetValue(const FTableColumn& Column, const FBaseTreeNode& Node) const { ensure(Column.GetId() == FNetStatsViewColumns::TotalExclusiveSizeColumnID); const FNetEventNode& NetEventNode = static_cast<const FNetEventNode&>(Node); return TOptional<FTableCellValue>(FTableCellValue(static_cast<int64>(NetEventNode.GetAggregatedStats().TotalExclusive))); } }
392 Объявляет — TSharedRef<ITableCellValueGetter> Getter = MakeShared<FTotalExclusiveValueGetter>();
393 Вызывает Column.SetValueGetter(Getter)
395 Объявляет — TSharedRef<ITableCellValueFormatter> Formatter = MakeShared<FInt64ValueFormatterAsNumber>();
396 Вызывает Column.SetValueFormatter(Formatter)
399 Объявляет — TSharedRef<ITableCellValueSorter> Sorter = MakeShared<FNetEventNodeSortingByTotalExclusiveSize>(ColumnRef);
400 Вызывает Column.SetValueSorter(Sorter)
401 Вызывает Column.SetInitialSortMode(EColumnSortMode::Descending)
403 Возвращает ColumnRef
```

<a id="sym-975467"></a>

## UE::Insights::NetworkingProfiler::FNetStatsViewColumnFactory::CreateTotalExclusiveSizeColumn::FTotalExclusiveValueGetter::GetValue

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/ViewModels/NetStatsViewColumnFactory.cpp, строка 384 · function

```
const TOptional<FTableCellValue> UE::Insights::NetworkingProfiler::FNetStatsViewColumnFactory::CreateTotalExclusiveSizeColumn::FTotalExclusiveValueGetter::GetValue(const FTableColumn & Column,const FBaseTreeNode & Node) const
```

AST · строки 384–389

```
386 Вызывает ensure(Column.GetId() == FNetStatsViewColumns::TotalExclusiveSizeColumnID)
387 Объявляет — const FNetEventNode& NetEventNode = static_cast<const FNetEventNode&>(Node);
388 Возвращает TOptional<FTableCellValue>(FTableCellValue(static_cast<int64>(NetEventNode.GetAggregatedStats().TotalExclusive)))
```

<a id="sym-975468"></a>

## UE::Insights::NetworkingProfiler::FNetStatsViewColumnFactory::CreateMaxExclusiveSizeColumn

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/ViewModels/NetStatsViewColumnFactory.cpp, строка 408 · function

```
TSharedRef<FTableColumn> UE::Insights::NetworkingProfiler::FNetStatsViewColumnFactory::CreateMaxExclusiveSizeColumn()
```

AST · строки 408–448

```
410 Объявляет — TSharedRef<FTableColumn> ColumnRef = MakeShared<FTableColumn>(FNetStatsViewColumns::MaxExclusiveSizeColumnID);
411 Объявляет — FTableColumn& Column = *ColumnRef;
413 Вызывает Column.SetShortName(LOCTEXT("MaxExclusive_ColumnName", "E.Max"))
414 Вызывает Column.SetTitleName(LOCTEXT("MaxExclusive_ColumnTitle", "Max Exclusive Size"))
415 Вызывает Column.SetDescription(LOCTEXT("MaxExclusive_ColumnDesc", "Maximum exclusive size (bits) of selected net event instances"))
417 Вызывает Column.SetFlags(ETableColumnFlags::CanBeHidden | ETableColumnFlags::ShouldBeVisible | ETableColumnFlags::CanBeFiltered)
421 Вызывает Column.SetHorizontalAlignment(HAlign_Right)
422 Вызывает Column.SetInitialWidth(SizeColumnInitialWidth)
424 Вызывает Column.SetDataType(ETableCellDataType::Int64)
426 Операция — class FMaxExclusiveValueGetter : public FTableCellValueGetter { public: virtual const TOptional<FTableCellValue> GetValue(const FTableColumn& Column, const FBaseTreeNode& Node) const { ensure(Column.GetId() == FNetStatsViewColumns::MaxExclusiveSizeColumnID); const FNetEventNode& NetEventNode = static_cast<const FNetEventNode&>(Node); return TOptional<FTableCellValue>(FTableCellValue(static_cast<int64>(NetEventNode.GetAggregatedStats().MaxExclusive))); } }
437 Объявляет — TSharedRef<ITableCellValueGetter> Getter = MakeShared<FMaxExclusiveValueGetter>();
438 Вызывает Column.SetValueGetter(Getter)
440 Объявляет — TSharedRef<ITableCellValueFormatter> Formatter = MakeShared<FInt64ValueFormatterAsNumber>();
441 Вызывает Column.SetValueFormatter(Formatter)
443 Объявляет — TSharedRef<ITableCellValueSorter> Sorter = MakeShared<FSorterByInt64Value>(ColumnRef);
444 Вызывает Column.SetValueSorter(Sorter)
445 Вызывает Column.SetInitialSortMode(EColumnSortMode::Descending)
447 Возвращает ColumnRef
```

<a id="sym-975469"></a>

## UE::Insights::NetworkingProfiler::FNetStatsViewColumnFactory::CreateMaxExclusiveSizeColumn::FMaxExclusiveValueGetter::GetValue

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/ViewModels/NetStatsViewColumnFactory.cpp, строка 429 · function

```
const TOptional<FTableCellValue> UE::Insights::NetworkingProfiler::FNetStatsViewColumnFactory::CreateMaxExclusiveSizeColumn::FMaxExclusiveValueGetter::GetValue(const FTableColumn & Column,const FBaseTreeNode & Node) const
```

AST · строки 429–434

```
431 Вызывает ensure(Column.GetId() == FNetStatsViewColumns::MaxExclusiveSizeColumnID)
432 Объявляет — const FNetEventNode& NetEventNode = static_cast<const FNetEventNode&>(Node);
433 Возвращает TOptional<FTableCellValue>(FTableCellValue(static_cast<int64>(NetEventNode.GetAggregatedStats().MaxExclusive)))
```

<a id="sym-975470"></a>

## UE::Insights::NetworkingProfiler::FNetStatsViewColumnFactory::CreateAverageExclusiveSizeColumn

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/ViewModels/NetStatsViewColumnFactory.cpp, строка 452 · function

```
TSharedRef<FTableColumn> UE::Insights::NetworkingProfiler::FNetStatsViewColumnFactory::CreateAverageExclusiveSizeColumn()
```

AST · строки 452–493

```
454 Объявляет — TSharedRef<FTableColumn> ColumnRef = MakeShared<FTableColumn>(FNetStatsViewColumns::AverageExclusiveSizeColumnID);
455 Объявляет — FTableColumn& Column = *ColumnRef;
457 Вызывает Column.SetShortName(LOCTEXT("AvgExclusive_ColumnName", "E.Avg"))
458 Вызывает Column.SetTitleName(LOCTEXT("AvgExclusive_ColumnTitle", "Average Exclusive Size)"))
459 Вызывает Column.SetDescription(LOCTEXT("AvgExclusive_ColumnDesc", "Average exclusive size (bits) of selected net event instances"))
461 Вызывает Column.SetFlags(ETableColumnFlags::CanBeHidden | //ETableColumnFlags::ShouldBeVisible | ETableColumnFlags::CanBeFiltered)
465 Вызывает Column.SetHorizontalAlignment(HAlign_Right)
466 Вызывает Column.SetInitialWidth(SizeColumnInitialWidth)
468 Вызывает Column.SetDataType(ETableCellDataType::Int64)
470 Операция — class FAverageExclusiveValueGetter : public FTableCellValueGetter { public: virtual const TOptional<FTableCellValue> GetValue(const FTableColumn& Column, const FBaseTreeNode& Node) const { ensure(Column.GetId() == FNetStatsViewColumns::AverageExclusiveSizeColumnID); const FNetEventNode& NetEventNode = static_cast<const FNetEventNode&>(Node); //return TOptional<FTableCellValue>(FTableCellValue(static_cast<int64>(NetEventNode.GetAggregatedStats().AverageExclusive))); return TOptional<FTableCellValue>(FTableCellValue(int64(0))); } }
482 Объявляет — TSharedRef<ITableCellValueGetter> Getter = MakeShared<FAverageExclusiveValueGetter>();
483 Вызывает Column.SetValueGetter(Getter)
485 Объявляет — TSharedRef<ITableCellValueFormatter> Formatter = MakeShared<FInt64ValueFormatterAsNumber>();
486 Вызывает Column.SetValueFormatter(Formatter)
488 Объявляет — TSharedRef<ITableCellValueSorter> Sorter = MakeShared<FSorterByInt64Value>(ColumnRef);
489 Вызывает Column.SetValueSorter(Sorter)
490 Вызывает Column.SetInitialSortMode(EColumnSortMode::Descending)
492 Возвращает ColumnRef
```

<a id="sym-975471"></a>

## UE::Insights::NetworkingProfiler::FNetStatsViewColumnFactory::CreateAverageExclusiveSizeColumn::FAverageExclusiveValueGetter::GetValue

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/ViewModels/NetStatsViewColumnFactory.cpp, строка 473 · function

```
const TOptional<FTableCellValue> UE::Insights::NetworkingProfiler::FNetStatsViewColumnFactory::CreateAverageExclusiveSizeColumn::FAverageExclusiveValueGetter::GetValue(const FTableColumn & Column,const FBaseTreeNode & Node) const
```

AST · строки 473–479

```
475 Вызывает ensure(Column.GetId() == FNetStatsViewColumns::AverageExclusiveSizeColumnID)
476 Объявляет — const FNetEventNode& NetEventNode = static_cast<const FNetEventNode&>(Node);
478 Возвращает TOptional<FTableCellValue>(FTableCellValue(int64(0)))
```

<a id="sym-975472"></a>

## UE::Insights::NetworkingProfiler::FNetStatsViewColumnFactory::CreateNetStatsViewColumns

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/ViewModels/NetStatsViewColumnFactory.h, строка 37 · prototype

```
void UE::Insights::NetworkingProfiler::FNetStatsViewColumnFactory::CreateNetStatsViewColumns(TArray<TSharedRef<FTableColumn>> & Columns)
```

[Разбор связанной реализации](symbols-0976.md#sym-975452)

<a id="sym-975473"></a>

## UE::Insights::NetworkingProfiler::FNetStatsViewColumnFactory::CreateNameColumn

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/ViewModels/NetStatsViewColumnFactory.h, строка 39 · prototype

```
TSharedRef<FTableColumn> UE::Insights::NetworkingProfiler::FNetStatsViewColumnFactory::CreateNameColumn()
```

[Разбор связанной реализации](symbols-0976.md#sym-975453)

<a id="sym-975474"></a>

## UE::Insights::NetworkingProfiler::FNetStatsViewColumnFactory::CreateTypeColumn

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/ViewModels/NetStatsViewColumnFactory.h, строка 40 · prototype

```
TSharedRef<FTableColumn> UE::Insights::NetworkingProfiler::FNetStatsViewColumnFactory::CreateTypeColumn()
```

[Разбор связанной реализации](symbols-0976.md#sym-975454)

<a id="sym-975475"></a>

## UE::Insights::NetworkingProfiler::FNetStatsViewColumnFactory::CreateLevelColumn

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/ViewModels/NetStatsViewColumnFactory.h, строка 41 · prototype

```
TSharedRef<FTableColumn> UE::Insights::NetworkingProfiler::FNetStatsViewColumnFactory::CreateLevelColumn()
```

[Разбор связанной реализации](symbols-0976.md#sym-975456)

<a id="sym-975476"></a>

## UE::Insights::NetworkingProfiler::FNetStatsViewColumnFactory::CreateInstanceCountColumn

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/ViewModels/NetStatsViewColumnFactory.h, строка 42 · prototype

```
TSharedRef<FTableColumn> UE::Insights::NetworkingProfiler::FNetStatsViewColumnFactory::CreateInstanceCountColumn()
```

[Разбор связанной реализации](symbols-0976.md#sym-975458)

<a id="sym-975477"></a>

## UE::Insights::NetworkingProfiler::FNetStatsViewColumnFactory::CreateTotalInclusiveSizeColumn

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/ViewModels/NetStatsViewColumnFactory.h, строка 44 · prototype

```
TSharedRef<FTableColumn> UE::Insights::NetworkingProfiler::FNetStatsViewColumnFactory::CreateTotalInclusiveSizeColumn()
```

[Разбор связанной реализации](symbols-0976.md#sym-975460)

<a id="sym-975478"></a>

## UE::Insights::NetworkingProfiler::FNetStatsViewColumnFactory::CreateMaxInclusiveSizeColumn

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/ViewModels/NetStatsViewColumnFactory.h, строка 45 · prototype

```
TSharedRef<FTableColumn> UE::Insights::NetworkingProfiler::FNetStatsViewColumnFactory::CreateMaxInclusiveSizeColumn()
```

[Разбор связанной реализации](symbols-0976.md#sym-975462)

<a id="sym-975479"></a>

## UE::Insights::NetworkingProfiler::FNetStatsViewColumnFactory::CreateAverageInclusiveSizeColumn

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/ViewModels/NetStatsViewColumnFactory.h, строка 46 · prototype

```
TSharedRef<FTableColumn> UE::Insights::NetworkingProfiler::FNetStatsViewColumnFactory::CreateAverageInclusiveSizeColumn()
```

[Разбор связанной реализации](symbols-0976.md#sym-975464)

<a id="sym-975480"></a>

## UE::Insights::NetworkingProfiler::FNetStatsViewColumnFactory::CreateTotalExclusiveSizeColumn

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/ViewModels/NetStatsViewColumnFactory.h, строка 48 · prototype

```
TSharedRef<FTableColumn> UE::Insights::NetworkingProfiler::FNetStatsViewColumnFactory::CreateTotalExclusiveSizeColumn()
```

[Разбор связанной реализации](symbols-0976.md#sym-975466)

<a id="sym-975481"></a>

## UE::Insights::NetworkingProfiler::FNetStatsViewColumnFactory::CreateMaxExclusiveSizeColumn

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/ViewModels/NetStatsViewColumnFactory.h, строка 49 · prototype

```
TSharedRef<FTableColumn> UE::Insights::NetworkingProfiler::FNetStatsViewColumnFactory::CreateMaxExclusiveSizeColumn()
```

[Разбор связанной реализации](symbols-0976.md#sym-975468)

<a id="sym-975482"></a>

## UE::Insights::NetworkingProfiler::FNetStatsViewColumnFactory::CreateAverageExclusiveSizeColumn

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/ViewModels/NetStatsViewColumnFactory.h, строка 50 · prototype

```
TSharedRef<FTableColumn> UE::Insights::NetworkingProfiler::FNetStatsViewColumnFactory::CreateAverageExclusiveSizeColumn()
```

[Разбор связанной реализации](symbols-0976.md#sym-975470)

<a id="sym-975483"></a>

## UE::Insights::NetworkingProfiler::FPacketContentViewDrawStateBuilder::FPacketContentViewDrawStateBuilder

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/ViewModels/PacketContentViewDrawHelper.cpp, строка 30 · function

```
UE::Insights::NetworkingProfiler::FPacketContentViewDrawStateBuilder::FPacketContentViewDrawStateBuilder(FPacketContentViewDrawState & InDrawState,const FPacketContentViewport & InViewport,float InFontScale)
```

AST · строки 30–40

```
31 Инициализирует — : DrawState(InDrawState) , Viewport(InViewport) , MaxDepth(-1) , LastEventX2() , LastBox() , EventFont(FAppStyle::Get().GetFontStyle("SmallFont")) , FontScale(InFontScale)
39 Вызывает DrawState.Reset()
```

<a id="sym-975484"></a>

## UE::Insights::NetworkingProfiler::FPacketContentViewDrawStateBuilder::AddEvent

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/ViewModels/PacketContentViewDrawHelper.cpp, строка 44 · function

```
void UE::Insights::NetworkingProfiler::FPacketContentViewDrawStateBuilder::AddEvent(const TraceServices::FNetProfilerContentEvent & Event,const TCHAR * EventName,uint64 NetId)
```

AST с фрагментами · строки 44–284

```
46 Вызывает DrawState.Events.AddUninitialized()
47 Объявляет — FNetworkPacketEvent& PacketEvent = DrawState.Events.Last();
48 Записывает в PacketEvent.EventTypeIndex значение Event.EventTypeIndex
49 Записывает в PacketEvent.ObjectInstanceIndex значение Event.ObjectInstanceIndex
50 Записывает в PacketEvent.NetId значение NetId
51 Записывает в PacketEvent.BitOffset значение Event.StartPos
52 Записывает в PacketEvent.BitSize значение static_cast<uint32>(Event.EndPos - Event.StartPos)
53 Записывает в PacketEvent.Level значение Event.Level
55 Объявляет — const FAxisViewportDouble& ViewportX = Viewport.GetHorizontalAxisViewport();
57 Объявляет — float EventX1 = ViewportX.GetRoundedOffsetForValue(static_cast<double>(Event.StartPos));
58 Если (EventX1 > Viewport.GetWidth())
60   Завершает вызов без значения
68 Объявляет — float EventX2 = ViewportX.GetRoundedOffsetForValue(static_cast<double>(Event.EndPos));
69 Если (EventX2 < 0)
71   Завершает вызов без значения
75 Если (EventX1 == EventX2)
77   Записывает в EventX2 значение EventX1 + 1.0f
80 Объявляет — const int32 Depth = static_cast<int32>(Event.Level);
81 Если (Depth > MaxDepth)
83   Записывает в MaxDepth значение Depth
87 Если (LastBox.Num() <= Depth)
89   Вызывает LastBox.AddDefaulted(Depth + 1 - LastBox.Num())
93 Цикл с условием — while (LastEventX2.Num() <= Depth)
95   Вызывает LastEventX2.Add(-1.0f)
100 Объявляет — const float MinX = -2.0f;
101 Если (EventX1 < MinX)
103   Записывает в EventX1 значение MinX
107 Объявляет — const float MaxX = Viewport.GetWidth() + 2.0f;
108 Если (EventX2 > MaxX)
110   Записывает в EventX2 значение MaxX
113 Объявляет — const float EventW = EventX2 - EventX1;
116 Если (EventW == 1.0f && EventX1 == LastEventX2[Depth] - 1.0f)
119   Завершает вызов без значения
125 Объявляет — const uint32 Color = (Event.NameIndex + 0x2c2c57ed) * 0x2c2c57ed;
126 Объявляет — const FLinearColor EventColorFill(((Color >> 16) & 0xFF) / 255.0f, ((Color >> 8) & 0xFF) / 255.0f, (Color & 0xFF) / 255.0f, 1.0f);
127 Объявляет — constexpr float BorderColorFactor = 1.25f;
132 Записывает в LastEventX2[Depth] значение EventX2
134 Если (EventW > 2.0f)
136   Объявляет — FBoxData& Box = LastBox[Depth];
137   Если (Box.X1 < Box.X2)
139     Вызывает FlushBox(Box, Depth)
140     Вызывает Box.Reset()
144   Вызывает DrawState.InsideBoxes.AddUninitialized()
145   Объявляет — FPacketContentViewDrawState::FBoxPrimitive& InsideBox = DrawState.InsideBoxes.Last();
146   Записывает в InsideBox.Depth значение Depth
147   Записывает в InsideBox.X значение EventX1 + 1.0f
148   Записывает в InsideBox.W значение EventW - 2.0f
149   Записывает в InsideBox.Color значение EventColorFill
152   Вызывает DrawState.Borders.AddUninitialized()
153   Объявляет — FPacketContentViewDrawState::FBoxPrimitive& BorderBox = DrawState.Borders.Last();
154   Записывает в BorderBox.Depth значение Depth
155   Записывает в BorderBox.X значение EventX1
156   Записывает в BorderBox.W значение EventW
157   Записывает в BorderBox.Color значение FLinearColor(EventColorFill.R * BorderColorFactor, EventColorFill.G * BorderColorFactor, EventColorFill.B * BorderColorFactor, EventColorFill.A)
159 Иначе
161   Объявляет — FBoxData& Box = LastBox[Depth];
165   Если (Color == Box.Color && // same color EventX1 <= Box.X2)
169     Записывает в Box.X2 значение EventX2
170     Операция — DrawState.NumMergedBoxes++
172   Иначе
175     Если (Box.X1 < Box.X2)
177       Вызывает FlushBox(Box, Depth)
181     Записывает в Box.X1 значение EventX1
182     Записывает в Box.X2 значение EventX2
183     Записывает в Box.Color значение Color
184     Записывает в Box.LinearColor значение FLinearColor(EventColorFill.R * BorderColorFactor, EventColorFill.G * BorderColorFactor, EventColorFill.B * BorderColorFactor, EventColorFill.A)
189 Если (EventW > 8.0f)
191   Объявляет — TStringBuilder<512> Builder;
193   Вызывает Builder.Appendf(TEXT("%s"), EventName ? EventName : TEXT("?"))
194   Объявляет — const float MinWidth = static_cast<float>(Builder.Len()) * 2.0f + 48.0f;
195   Если (EventW > MinWidth)
197     Объявляет — const TraceServices::FNetProfilerBunchInfo& Info = Event.BunchInfo;
198     Если (Info.bIsValid)
200       Вызывает Builder.Appendf(TEXT(" ChannelId:%u"), Info.ChannelIndex)
202       Если (Info.bOpen && Info.bClose)
204         Вызывает Builder.Append(TEXT(" | OpenTemp"))
206       Иначе
206         Если (Event.BunchInfo.bOpen)
208           Вызывает Builder.Append(TEXT(" | Open"))
210         Иначе
210           Если (Event.BunchInfo.bClose)
212             Вызывает Builder.Appendf(TEXT(" | Close: %s"), LexToString(TraceServices::ENetProfilerChannelCloseReason(Info.ChannelCloseReason)))
214       Если (Event.BunchInfo.bReliable)
216         Вызывает Builder.Appendf(TEXT(" | Reliable: ChSeq: %u"), Info.Seq)
218       Если (Event.BunchInfo.bPartial)
220         Вызывает Builder.Appendf(TEXT(" | Partial%s%s"), Info.bPartialInitial ? TEXT("Initial") : TEXT(""), Info.bPartialFinal ? TEXT("Final") : TEXT(""))
222       Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS if (Event.BunchInfo.bIsReplicationPaused)
225       Вызывает Builder.Append(TEXT(" | ReplicationPaused"))
227       Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS if (Event.BunchInfo.bHasMustBeMappedGUIDs)
230       Вызывает Builder.Append(TEXT(" | HasMustBeMappedGUIDs"))
232       Если (Event.BunchInfo.bHasPackageMapExports)
234         Вызывает Builder.Append(TEXT(" | HasPackageMapExports"))
236       Если (Event.BunchInfo.bPartialCustomExportsFinal)
238         Вызывает Builder.Append(TEXT(" | HasCustomExports"))
241       Вызывает Builder.Append(TEXT(", "))
244     Если (Event.ObjectInstanceIndex != 0)
246       Вызывает Builder.Appendf(TEXT(" (NetId:%" UINT64_FMT ", "), NetId)
248     Иначе
250       Вызывает Builder.Append(TEXT(" ("))
252     Объявляет — const uint32 EventSize = static_cast<uint32>(Event.EndPos - Event.StartPos);
253     Если (EventSize == 1)
255       Вызывает Builder.Append(TEXT("1 bit)"))
257     Иначе
259       Вызывает Builder.Appendf(TEXT("%u bits)"), EventSize)
263   Объявляет — const FString Name(Builder);
265   Объявляет — const TSharedRef<FSlateFontMeasure> FontMeasureService = FSlateApplication::Get().GetRenderer()->GetFontMeasureService();
266   Объявляет — const int32 HorizontalOffset = FMath::RoundToInt((EventW - 2.0f) * FontScale);
267   Объявляет — const int32 LastWholeCharacterIndex = FontMeasureService->FindLastWholeCharacterIndexBeforeOffset(Name, EventFont, HorizontalOffset, FontScale);
269   Если (LastWholeCharacterIndex >= 0)
274     Объявляет — const bool bIsDarkColor = (EventColorFill.GetLuminance() < 0.4f);
276     Вызывает DrawState.Texts.AddDefaulted()
277     Объявляет — FPacketContentViewDrawState::FTextPrimitive& DrawText = DrawState.Texts.Last();
278     Записывает в DrawText.Depth значение Depth
279     Записывает в DrawText.X значение EventX1 + 2.0f
280     Записывает в DrawText.Text значение Name.Left(LastWholeCharacterIndex + 1)
281     Записывает в DrawText.bWhite значение bIsDarkColor
```

<a id="sym-975485"></a>

## UE::Insights::NetworkingProfiler::FPacketContentViewDrawStateBuilder::FlushBox

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/ViewModels/PacketContentViewDrawHelper.cpp, строка 288 · function

```
void UE::Insights::NetworkingProfiler::FPacketContentViewDrawStateBuilder::FlushBox(const FBoxData & Box,const int32 Depth)
```

AST · строки 288–296

```
290 Вызывает DrawState.Boxes.AddUninitialized()
291 Объявляет — FPacketContentViewDrawState::FBoxPrimitive& DrawBox = DrawState.Boxes.Last();
292 Записывает в DrawBox.Depth значение Depth
293 Записывает в DrawBox.X значение Box.X1
294 Записывает в DrawBox.W значение Box.X2 - Box.X1
295 Записывает в DrawBox.Color значение Box.LinearColor
```

<a id="sym-975486"></a>

## UE::Insights::NetworkingProfiler::FPacketContentViewDrawStateBuilder::Flush

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/ViewModels/PacketContentViewDrawHelper.cpp, строка 300 · function

```
void UE::Insights::NetworkingProfiler::FPacketContentViewDrawStateBuilder::Flush()
```

AST · строки 300–311

```
303 Цикл — for (int32 Depth = 0; Depth <= MaxDepth; ++Depth)
305   Объявляет — const FBoxData& Box = LastBox[Depth];
306   Если (Box.X1 < Box.X2)
308     Вызывает FlushBox(Box, Depth)
```

<a id="sym-975487"></a>

## UE::Insights::NetworkingProfiler::FPacketContentViewDrawHelper::FPacketContentViewDrawHelper

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/ViewModels/PacketContentViewDrawHelper.cpp, строка 317 · function

```
UE::Insights::NetworkingProfiler::FPacketContentViewDrawHelper::FPacketContentViewDrawHelper(const FDrawContext & InDrawContext,const FPacketContentViewport & InViewport)
```

AST · строки 317–326

```
318 Инициализирует — : DrawContext(InDrawContext) , Viewport(InViewport) , WhiteBrush(FAppStyle::Get().GetBrush("WhiteBrush")) , EventBorderBrush(FInsightsStyle::Get().GetBrush("EventBorder")) , HoveredEventBorderBrush(FInsightsStyle::Get().GetBrush("HoveredEventBorder")) , SelectedEventBorderBrush(FInsightsStyle::Get().GetBrush("SelectedEventBorder")) , EventFont(FAppStyle::Get().GetFontStyle("SmallFont"))
325 Пустое тело функции.
```

<a id="sym-975488"></a>

## UE::Insights::NetworkingProfiler::FPacketContentViewDrawHelper::DrawBackground

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/ViewModels/PacketContentViewDrawHelper.cpp, строка 330 · function

```
void UE::Insights::NetworkingProfiler::FPacketContentViewDrawHelper::DrawBackground() const
```

AST · строки 330–343

```
332 Объявляет — const FAxisViewportDouble& ViewportX = Viewport.GetHorizontalAxisViewport();
334 Объявляет — const float X0 = 0.0f;
335 Объявляет — const float X1 = ViewportX.GetMinPos() - ViewportX.GetPos();
336 Объявляет — const float X2 = ViewportX.GetMaxPos() - ViewportX.GetPos();
337 Объявляет — const float X3 = FMath::CeilToFloat(Viewport.GetWidth());
339 Объявляет — const float Y = 0.0f;
340 Объявляет — const float H = FMath::CeilToFloat(Viewport.GetHeight());
342 Вызывает FDrawHelpers::DrawBackground(DrawContext, WhiteBrush, X0, X1, X2, X3, Y, H)
```

<a id="sym-975489"></a>

## UE::Insights::NetworkingProfiler::FPacketContentViewDrawHelper::GetColorByType

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/ViewModels/PacketContentViewDrawHelper.cpp, строка 347 · function

```
FLinearColor UE::Insights::NetworkingProfiler::FPacketContentViewDrawHelper::GetColorByType(int32 Type)
```

AST · строки 347–379

```
349 Объявляет — constexpr float Alpha = 1.0f;
350 Выбор ветви — switch (Type)
352   Ветка 0
353     Возвращает FLinearColor(0.75f, 0.25f, 0.25f, Alpha)
355   Ветка 1
356     Возвращает FLinearColor(0.25f, 0.75f, 0.25f, Alpha)
358   Ветка 2
359     Возвращает FLinearColor(0.25f, 0.25f, 0.75f, Alpha)
361   Ветка 3
362     Возвращает FLinearColor(0.75f, 0.75f, 0.25f, Alpha)
364   Ветка 4
365     Возвращает FLinearColor(0.25f, 0.75f, 0.75f, Alpha)
367   Ветка 5
368     Возвращает FLinearColor(0.75f, 0.25f, 0.75f, Alpha)
374 Объявляет — uint32 Hash = (static_cast<uint32>(Type) + 0x2c2c57ed) * 0x2c2c57ed;
375 Возвращает FLinearColor(((Hash >> 16) & 0xFF) / 255.0f, ((Hash >> 8) & 0xFF) / 255.0f, ((Hash ) & 0xFF) / 255.0f, 1.0f)
```

<a id="sym-975490"></a>

## UE::Insights::NetworkingProfiler::FPacketContentViewDrawHelper::Draw

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/ViewModels/PacketContentViewDrawHelper.cpp, строка 383 · function

```
void UE::Insights::NetworkingProfiler::FPacketContentViewDrawHelper::Draw(const FPacketContentViewDrawState & DrawState,const float Opacity) const
```

AST · строки 383–463

```
388 Объявляет — const float BoxY0 = Viewport.GetTopEventPosY();
389 Объявляет — const float BoxDY = Viewport.GetEventHeight() + Viewport.GetEventDY();
390 Объявляет — const float EventFillH = Viewport.GetEventHeight();
391 Перебор — for (const FPacketContentViewDrawState::FBoxPrimitive& Box : DrawState.Boxes)
393   Вызывает DrawContext.DrawBox(Box.X, BoxY0 + BoxDY * (float)Box.Depth, Box.W, EventFillH, WhiteBrush, Box.Color.CopyWithNewOpacity(Opacity))
395 Операция — DrawContext.LayerId++
399 Если (Viewport.GetEventHeight() > 2.0f)
401   Объявляет — const float BoxY0 = Viewport.GetTopEventPosY() + 1.0f;
402   Объявляет — const float BoxDY = Viewport.GetEventHeight() + Viewport.GetEventDY();
403   Объявляет — const float EventFillH = Viewport.GetEventHeight() - 2.0f;
404   Перебор — for (const FPacketContentViewDrawState::FBoxPrimitive& Box : DrawState.InsideBoxes)
406     Вызывает DrawContext.DrawBox(Box.X, BoxY0 + BoxDY * (float)Box.Depth, Box.W, EventFillH, WhiteBrush, Box.Color.CopyWithNewOpacity(Opacity))
408   Операция — DrawContext.LayerId++
414 Ветка препроцессора — #if INSIGHTS_USE_LEGACY_BORDER
415   Объявляет — const float BoxY0 = Viewport.GetTopEventPosY();
416   Объявляет — const float BoxDY = Viewport.GetEventHeight() + Viewport.GetEventDY();
417   Объявляет — const float EventBorderH = Viewport.GetEventHeight();
418   Перебор — for (const FPacketContentViewDrawState::FBoxPrimitive& Box : DrawState.Borders)
420     Вызывает DrawContext.DrawBox(Box.X, BoxY0 + BoxDY * (float)Box.Depth, Box.W, EventBorderH, EventBorderBrush, Box.Color.CopyWithNewOpacity(Opacity))
422   Операция — DrawContext.LayerId++
423   Ветка препроцессора — #else
424     Если (Opacity == 1.0f)
426       Объявляет — const int32 EventBorderLayerId = DrawContext.LayerId - 2;
427       Объявляет — const float BoxY0 = Viewport.GetTopEventPosY();
428       Объявляет — const float BoxDY = Viewport.GetEventHeight() + Viewport.GetEventDY();
429       Объявляет — const float EventBorderH = Viewport.GetEventHeight();
430       Перебор — for (const FPacketContentViewDrawState::FBoxPrimitive& Box : DrawState.Borders)
432         Вызывает DrawContext.DrawBox(EventBorderLayerId, Box.X, BoxY0 + BoxDY * (float)Box.Depth, Box.W, EventBorderH, WhiteBrush, Box.Color)
435     Иначе
437       Объявляет — const float BoxY0 = Viewport.GetTopEventPosY();
438       Объявляет — const float BoxDY = Viewport.GetEventHeight() + Viewport.GetEventDY();
439       Объявляет — const float EventBorderH = Viewport.GetEventHeight();
440       Перебор — for (const FPacketContentViewDrawState::FBoxPrimitive& Box : DrawState.Borders)
442         Объявляет — FSlateRoundedBoxBrush Brush(FLinearColor(0.0f, 0.0f, 0.0f, 0.0f), 0.0f, Box.Color.CopyWithNewOpacity(Opacity), 1.0f);
443         Вызывает DrawContext.DrawBox(Box.X, BoxY0 + BoxDY * (float)Box.Depth, Box.W, EventBorderH, &Brush, FLinearColor(0.0f, 0.0f, 0.0f, 0.0f))
445       Операция — DrawContext.LayerId++
451 Если (Viewport.GetEventHeight() > 10.0f)
453   Объявляет — const float TextY0 = Viewport.GetTopEventPosY() + 1.0f;
454   Объявляет — const float TextDY = Viewport.GetEventHeight() + Viewport.GetEventDY();
455   Объявляет — const FLinearColor WhiteColor(1.0f, 1.0f, 1.0f, Opacity);
456   Объявляет — const FLinearColor BlackColor(0.0f, 0.0f, 0.0f, Opacity);
457   Перебор — for (const FPacketContentViewDrawState::FTextPrimitive& Text : DrawState.Texts)
459     Вызывает DrawContext.DrawText(Text.X, TextY0 + TextDY * (float)Text.Depth, Text.Text, EventFont, Text.bWhite ? WhiteColor : BlackColor)
461   Операция — DrawContext.LayerId++
```

<a id="sym-975491"></a>

## UE::Insights::NetworkingProfiler::FPacketContentViewDrawHelper::DrawEventHighlight

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/ViewModels/PacketContentViewDrawHelper.cpp, строка 467 · function

```
void UE::Insights::NetworkingProfiler::FPacketContentViewDrawHelper::DrawEventHighlight(const FNetworkPacketEvent & Event,EHighlightMode Mode) const
```

AST · строки 467–542

```
469 Объявляет — const FAxisViewportDouble& ViewportX = Viewport.GetHorizontalAxisViewport();
471 Объявляет — float EventX1 = ViewportX.GetRoundedOffsetForValue(static_cast<double>(Event.BitOffset));
472 Если (EventX1 > Viewport.GetWidth())
474   Завершает вызов без значения
477 Объявляет — float EventX2 = ViewportX.GetRoundedOffsetForValue(static_cast<double>(Event.BitOffset + Event.BitSize));
478 Если (EventX2 < 0)
480   Завершает вызов без значения
484 Если (EventX1 == EventX2)
486   Записывает в EventX2 значение EventX1 + 1.0f
490 Объявляет — const float MinX = -2.0f;
491 Если (EventX1 < MinX)
493   Записывает в EventX1 значение MinX
497 Объявляет — const float MaxX = Viewport.GetWidth() + 2.0f;
498 Если (EventX2 > MaxX)
500   Записывает в EventX2 значение MaxX
503 Объявляет — const float EventW = EventX2 - EventX1;
504 Объявляет — const float EventY = Viewport.GetTopEventPosY() + (Viewport.GetEventHeight() + Viewport.GetEventDY()) * static_cast<float>(Event.Level);
506 Ветка препроцессора — #if INSIGHTS_USE_LEGACY_BORDER
507   Объявляет — constexpr float BorderOffset = 1.0f;
508   Ветка препроцессора — #else
509     Объявляет — constexpr float BorderOffset = 2.0f;
512 Если (Mode == EHighlightMode::Hovered)
514   Объявляет — const FLinearColor Color(1.0f, 1.0f, 0.0f, 1.0f);
517   Ветка препроцессора — #if INSIGHTS_USE_LEGACY_BORDER
518     Вызывает DrawContext.DrawBox(EventX1 - BorderOffset, EventY - BorderOffset, EventW + 2 * BorderOffset, Viewport.GetEventHeight() + 2 * BorderOffset, HoveredEventBorderBrush, Color)
519     Ветка препроцессора — #else
520       Объявляет — FSlateRoundedBoxBrush Brush(FLinearColor(0.0f, 0.0f, 0.0f, 0.0f), 2.0f, Color, 2.0f);
521       Вызывает DrawContext.DrawBox(EventX1 - BorderOffset, EventY - BorderOffset, EventW + 2 * BorderOffset, Viewport.GetEventHeight() + 2 * BorderOffset, &Brush, FLinearColor(0.0f, 0.0f, 0.0f, 0.0f))
524 Иначе
527   Объявляет — const double Time = static_cast<double>(FPlatformTime::Cycles64()) * FPlatformTime::GetSecondsPerCycle64();
528   Объявляет — float Hue = static_cast<float>(FMath::Sin(2.0 * Time));
529   Записывает в Hue значение Hue * Hue
530   Объявляет — const float Blue = (Mode == EHighlightMode::SelectedAndHovered) ? 0.0f : Hue;
531   Объявляет — const FLinearColor Color(Hue, Hue, Blue, 1.0f);
534   Ветка препроцессора — #if INSIGHTS_USE_LEGACY_BORDER
535     Вызывает DrawContext.DrawBox(EventX1 - BorderOffset, EventY - BorderOffset, EventW + 2 * BorderOffset, Viewport.GetEventHeight() + 2 * BorderOffset, SelectedEventBorderBrush, Color)
536     Ветка препроцессора — #else
537       Объявляет — FSlateRoundedBoxBrush Brush(FLinearColor(0.0f, 0.0f, 0.0f, 0.0f), 2.0f, Color, 2.0f);
538       Вызывает DrawContext.DrawBox(EventX1 - BorderOffset, EventY - BorderOffset, EventW + 2 * BorderOffset, Viewport.GetEventHeight() + 2 * BorderOffset, &Brush, FLinearColor(0.0f, 0.0f, 0.0f, 0.0f))
541 Операция — DrawContext.LayerId++
```

<a id="sym-975492"></a>

## UE::Insights::NetworkingProfiler::FNetworkPacketEvent::FNetworkPacketEvent

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/ViewModels/PacketContentViewDrawHelper.h, строка 33 · function

```
UE::Insights::NetworkingProfiler::FNetworkPacketEvent::FNetworkPacketEvent()
```

AST · строки 33–40

```
34 Инициализирует — : EventTypeIndex(0) , ObjectInstanceIndex(0) , NetId(0) , BitOffset(0) , BitSize(0) , Level(0)
40 Пустое тело функции.
```

<a id="sym-975493"></a>

## UE::Insights::NetworkingProfiler::FNetworkPacketEvent::FNetworkPacketEvent

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/ViewModels/PacketContentViewDrawHelper.h, строка 42 · function

```
UE::Insights::NetworkingProfiler::FNetworkPacketEvent::FNetworkPacketEvent(uint32 InEventTypeIndex,uint32 InObjectInstanceIndex,uint64 InNetId,uint32 InBitOffset,uint32 InBitSize,uint32 InLevel)
```

AST · строки 42–49

```
43 Инициализирует — : EventTypeIndex(InEventTypeIndex) , ObjectInstanceIndex(InObjectInstanceIndex) , NetId(InNetId) , BitOffset(InBitOffset) , BitSize(InBitSize) , Level(InLevel)
49 Пустое тело функции.
```

<a id="sym-975494"></a>

## UE::Insights::NetworkingProfiler::FNetworkPacketEvent::FNetworkPacketEvent

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/ViewModels/PacketContentViewDrawHelper.h, строка 51 · function

```
UE::Insights::NetworkingProfiler::FNetworkPacketEvent::FNetworkPacketEvent(const FNetworkPacketEvent & Other)
```

AST · строки 51–59

```
52 Инициализирует — : EventTypeIndex(Other.EventTypeIndex) , ObjectInstanceIndex(Other.ObjectInstanceIndex) , NetId(Other.NetId) , BitOffset(Other.BitOffset) , BitSize(Other.BitSize) , Level(Other.Level)
58 Пустое тело функции.
```

<a id="sym-975495"></a>

## UE::Insights::NetworkingProfiler::FNetworkPacketEvent::operator =

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/ViewModels/PacketContentViewDrawHelper.h, строка 61 · function

```
FNetworkPacketEvent & UE::Insights::NetworkingProfiler::FNetworkPacketEvent::operator =(const FNetworkPacketEvent & Other)
```

Границы Ctags · строки 61–70

```
63 Записывает в EventTypeIndex значение Other.EventTypeIndex
64 Записывает в ObjectInstanceIndex значение Other.ObjectInstanceIndex
65 Записывает в NetId значение Other.NetId
66 Записывает в BitOffset значение Other.BitOffset
67 Записывает в BitSize значение Other.BitSize
68 Записывает в Level значение Other.Level
69 Возвращает *this
```

<a id="sym-975496"></a>

## UE::Insights::NetworkingProfiler::FNetworkPacketEvent::Equals

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/ViewModels/PacketContentViewDrawHelper.h, строка 72 · function

```
bool UE::Insights::NetworkingProfiler::FNetworkPacketEvent::Equals(const FNetworkPacketEvent & Other) const
```

AST · строки 72–80

```
74 Возвращает EventTypeIndex == Other.EventTypeIndex && ObjectInstanceIndex == Other.ObjectInstanceIndex && NetId == Other.NetId && BitOffset == Other.BitOffset && BitSize == Other.BitSize && Level == Other.Level
```

<a id="sym-975497"></a>

## UE::Insights::NetworkingProfiler::FNetworkPacketEvent::AreEquals

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/ViewModels/PacketContentViewDrawHelper.h, строка 82 · function

```
bool UE::Insights::NetworkingProfiler::FNetworkPacketEvent::AreEquals(const FNetworkPacketEvent & A,const FNetworkPacketEvent & B)
```

Возвращает результат A.Equals с аргументами B. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 82–85

```
84 Возвращает A.Equals(B)
```

<a id="sym-975498"></a>

## UE::Insights::NetworkingProfiler::FPacketContentViewDrawState::FPacketContentViewDrawState

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/ViewModels/PacketContentViewDrawHelper.h, строка 108 · function

```
UE::Insights::NetworkingProfiler::FPacketContentViewDrawState::FPacketContentViewDrawState()
```

AST · строки 108–117

```
109 Инициализирует — : Events() , Boxes() , InsideBoxes() , Borders() , Texts() , NumLanes(0) , NumMergedBoxes(0)
116 Пустое тело функции.
```

<a id="sym-975499"></a>

## UE::Insights::NetworkingProfiler::FPacketContentViewDrawState::Reset

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/ViewModels/PacketContentViewDrawHelper.h, строка 119 · function

```
void UE::Insights::NetworkingProfiler::FPacketContentViewDrawState::Reset()
```

AST · строки 119–128

```
121 Вызывает Events.Reset()
122 Вызывает Boxes.Reset()
123 Вызывает InsideBoxes.Reset()
124 Вызывает Borders.Reset()
125 Вызывает Texts.Reset()
126 Записывает в NumLanes значение 0
127 Записывает в NumMergedBoxes значение 0
```

<a id="sym-975500"></a>

## UE::Insights::NetworkingProfiler::FPacketContentViewDrawState::GetNumLanes

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/ViewModels/PacketContentViewDrawHelper.h, строка 130 · function

```
int32 UE::Insights::NetworkingProfiler::FPacketContentViewDrawState::GetNumLanes() const
```

AST · строки 130–130

```
130 Возвращает NumLanes
```

<a id="sym-975501"></a>

## UE::Insights::NetworkingProfiler::FPacketContentViewDrawState::GetNumEvents

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/ViewModels/PacketContentViewDrawHelper.h, строка 132 · function

```
int32 UE::Insights::NetworkingProfiler::FPacketContentViewDrawState::GetNumEvents() const
```

Возвращает результат Events.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 132–132

```
132 Возвращает Events.Num()
```

<a id="sym-975502"></a>

## UE::Insights::NetworkingProfiler::FPacketContentViewDrawState::GetNumMergedBoxes

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/ViewModels/PacketContentViewDrawHelper.h, строка 133 · function

```
int32 UE::Insights::NetworkingProfiler::FPacketContentViewDrawState::GetNumMergedBoxes() const
```

AST · строки 133–133

```
133 Возвращает NumMergedBoxes
```

<a id="sym-975503"></a>

## UE::Insights::NetworkingProfiler::FPacketContentViewDrawState::GetTotalNumBoxes

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/ViewModels/PacketContentViewDrawHelper.h, строка 134 · function

```
int32 UE::Insights::NetworkingProfiler::FPacketContentViewDrawState::GetTotalNumBoxes() const
```

AST · строки 134–134

```
134 Возвращает Boxes.Num() + InsideBoxes.Num()
```

<a id="sym-975504"></a>

## UE::Insights::NetworkingProfiler::FPacketContentViewDrawStateBuilder::FBoxData::FBoxData

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/ViewModels/PacketContentViewDrawHelper.h, строка 160 · function

```
UE::Insights::NetworkingProfiler::FPacketContentViewDrawStateBuilder::FBoxData::FBoxData()
```

AST · строки 160–160

```
160 Инициализирует — : X1(0.0f), X2(0.0f), Color(0)
160 Пустое тело функции.
```

<a id="sym-975505"></a>

## UE::Insights::NetworkingProfiler::FPacketContentViewDrawStateBuilder::FBoxData::Reset

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/ViewModels/PacketContentViewDrawHelper.h, строка 161 · function

```
void UE::Insights::NetworkingProfiler::FPacketContentViewDrawStateBuilder::FBoxData::Reset()
```

AST · строки 161–161

```
161 Записывает в X1 значение 0.0f
161 Записывает в X2 значение 0.0f
161 Записывает в Color значение 0
```

<a id="sym-975506"></a>

## UE::Insights::NetworkingProfiler::FPacketContentViewDrawStateBuilder::FPacketContentViewDrawStateBuilder

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/ViewModels/PacketContentViewDrawHelper.h, строка 165 · prototype

```
UE::Insights::NetworkingProfiler::FPacketContentViewDrawStateBuilder::FPacketContentViewDrawStateBuilder(FPacketContentViewDrawState & InState,const FPacketContentViewport & InViewport,float InFontScale)
```

[Разбор связанной реализации](symbols-0976.md#sym-975483)

<a id="sym-975507"></a>

## UE::Insights::NetworkingProfiler::FPacketContentViewDrawStateBuilder::FPacketContentViewDrawStateBuilder

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/ViewModels/PacketContentViewDrawHelper.h, строка 170 · prototype

```
UE::Insights::NetworkingProfiler::FPacketContentViewDrawStateBuilder::FPacketContentViewDrawStateBuilder(const FPacketContentViewDrawStateBuilder &)
```

Явное объявление · строки 170–170

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-975508"></a>

## UE::Insights::NetworkingProfiler::FPacketContentViewDrawStateBuilder::operator =

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/ViewModels/PacketContentViewDrawHelper.h, строка 171 · prototype

```
FPacketContentViewDrawStateBuilder & UE::Insights::NetworkingProfiler::FPacketContentViewDrawStateBuilder::operator =(const FPacketContentViewDrawStateBuilder &)
```

Явное объявление · строки 171–171

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-975509"></a>

## UE::Insights::NetworkingProfiler::FPacketContentViewDrawStateBuilder::AddEvent

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/ViewModels/PacketContentViewDrawHelper.h, строка 173 · prototype

```
void UE::Insights::NetworkingProfiler::FPacketContentViewDrawStateBuilder::AddEvent(const TraceServices::FNetProfilerContentEvent & Event,const TCHAR * Name,uint64 NetId)
```

[Разбор связанной реализации](symbols-0976.md#sym-975484)

<a id="sym-975510"></a>

## UE::Insights::NetworkingProfiler::FPacketContentViewDrawStateBuilder::Flush

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/ViewModels/PacketContentViewDrawHelper.h, строка 174 · prototype

```
void UE::Insights::NetworkingProfiler::FPacketContentViewDrawStateBuilder::Flush()
```

[Разбор связанной реализации](symbols-0976.md#sym-975486)

<a id="sym-975511"></a>

## UE::Insights::NetworkingProfiler::FPacketContentViewDrawStateBuilder::GetMaxDepth

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/ViewModels/PacketContentViewDrawHelper.h, строка 176 · function

```
int32 UE::Insights::NetworkingProfiler::FPacketContentViewDrawStateBuilder::GetMaxDepth() const
```

AST · строки 176–176

```
176 Возвращает MaxDepth
```

<a id="sym-975512"></a>

## UE::Insights::NetworkingProfiler::FPacketContentViewDrawStateBuilder::FlushBox

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/ViewModels/PacketContentViewDrawHelper.h, строка 179 · prototype

```
void UE::Insights::NetworkingProfiler::FPacketContentViewDrawStateBuilder::FlushBox(const FBoxData & Box,const int32 Depth)
```

[Разбор связанной реализации](symbols-0976.md#sym-975485)

<a id="sym-975513"></a>

## UE::Insights::NetworkingProfiler::FPacketContentViewDrawHelper::FPacketContentViewDrawHelper

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/ViewModels/PacketContentViewDrawHelper.h, строка 207 · prototype

```
UE::Insights::NetworkingProfiler::FPacketContentViewDrawHelper::FPacketContentViewDrawHelper(const FDrawContext & InDrawContext,const FPacketContentViewport & InViewport)
```

[Разбор связанной реализации](symbols-0976.md#sym-975487)

<a id="sym-975514"></a>

## UE::Insights::NetworkingProfiler::FPacketContentViewDrawHelper::FPacketContentViewDrawHelper

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/ViewModels/PacketContentViewDrawHelper.h, строка 212 · prototype

```
UE::Insights::NetworkingProfiler::FPacketContentViewDrawHelper::FPacketContentViewDrawHelper(const FPacketContentViewDrawHelper &)
```

Явное объявление · строки 212–212

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-975515"></a>

## UE::Insights::NetworkingProfiler::FPacketContentViewDrawHelper::operator =

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/ViewModels/PacketContentViewDrawHelper.h, строка 213 · prototype

```
FPacketContentViewDrawHelper & UE::Insights::NetworkingProfiler::FPacketContentViewDrawHelper::operator =(const FPacketContentViewDrawHelper &)
```

Явное объявление · строки 213–213

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-975516"></a>

## UE::Insights::NetworkingProfiler::FPacketContentViewDrawHelper::GetWhiteBrush

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/ViewModels/PacketContentViewDrawHelper.h, строка 215 · function

```
const FSlateBrush * UE::Insights::NetworkingProfiler::FPacketContentViewDrawHelper::GetWhiteBrush() const
```

AST · строки 215–215

```
215 Возвращает WhiteBrush
```

<a id="sym-975517"></a>

## UE::Insights::NetworkingProfiler::FPacketContentViewDrawHelper::GetEventFont

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/ViewModels/PacketContentViewDrawHelper.h, строка 216 · function

```
const FSlateFontInfo & UE::Insights::NetworkingProfiler::FPacketContentViewDrawHelper::GetEventFont() const
```

Границы Ctags · строки 216–216

```
216 Возвращает EventFont
```

<a id="sym-975518"></a>

## UE::Insights::NetworkingProfiler::FPacketContentViewDrawHelper::DrawBackground

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/ViewModels/PacketContentViewDrawHelper.h, строка 218 · prototype

```
void UE::Insights::NetworkingProfiler::FPacketContentViewDrawHelper::DrawBackground() const
```

[Разбор связанной реализации](symbols-0976.md#sym-975488)

<a id="sym-975519"></a>

## UE::Insights::NetworkingProfiler::FPacketContentViewDrawHelper::Draw

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/ViewModels/PacketContentViewDrawHelper.h, строка 219 · prototype

```
void UE::Insights::NetworkingProfiler::FPacketContentViewDrawHelper::Draw(const FPacketContentViewDrawState & DrawState,const float Opacity=1.0f) const
```

[Разбор связанной реализации](symbols-0976.md#sym-975490)

<a id="sym-975520"></a>

## UE::Insights::NetworkingProfiler::FPacketContentViewDrawHelper::DrawEventHighlight

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/ViewModels/PacketContentViewDrawHelper.h, строка 220 · prototype

```
void UE::Insights::NetworkingProfiler::FPacketContentViewDrawHelper::DrawEventHighlight(const FNetworkPacketEvent & Event,EHighlightMode Mode) const
```

[Разбор связанной реализации](symbols-0976.md#sym-975491)

<a id="sym-975521"></a>

## UE::Insights::NetworkingProfiler::FPacketContentViewDrawHelper::GetColorByType

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/ViewModels/PacketContentViewDrawHelper.h, строка 222 · prototype

```
FLinearColor UE::Insights::NetworkingProfiler::FPacketContentViewDrawHelper::GetColorByType(int32 Type)
```

[Разбор связанной реализации](symbols-0976.md#sym-975489)

<a id="sym-975522"></a>

## UE::Insights::NetworkingProfiler::FPacketContentViewport::FPacketContentViewport

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/ViewModels/PacketContentViewport.h, строка 18 · function

```
UE::Insights::NetworkingProfiler::FPacketContentViewport::FPacketContentViewport()
```

Передаёт управление Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 18–21

```
20 Вызывает Reset()
```

<a id="sym-975523"></a>

## UE::Insights::NetworkingProfiler::FPacketContentViewport::Reset

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/ViewModels/PacketContentViewport.h, строка 23 · function

```
void UE::Insights::NetworkingProfiler::FPacketContentViewport::Reset()
```

AST · строки 23–30

```
25 Вызывает HorizontalAxisViewport.Reset()
26 Записывает в Height значение 0.0f
27 Записывает в TopEventPosY значение 32.0f + 4.0f
28 Записывает в EventHeight значение 14.0f
29 Записывает в EventDY значение 2.0f
```

<a id="sym-975524"></a>

## UE::Insights::NetworkingProfiler::FPacketContentViewport::GetHorizontalAxisViewport

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/ViewModels/PacketContentViewport.h, строка 32 · function

```
const FAxisViewportDouble & UE::Insights::NetworkingProfiler::FPacketContentViewport::GetHorizontalAxisViewport() const
```

Границы Ctags · строки 32–32

```
32 Возвращает HorizontalAxisViewport
```

<a id="sym-975525"></a>

## UE::Insights::NetworkingProfiler::FPacketContentViewport::GetHorizontalAxisViewport

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/ViewModels/PacketContentViewport.h, строка 33 · function

```
FAxisViewportDouble & UE::Insights::NetworkingProfiler::FPacketContentViewport::GetHorizontalAxisViewport()
```

Границы Ctags · строки 33–33

```
33 Возвращает HorizontalAxisViewport
```

<a id="sym-975526"></a>

## UE::Insights::NetworkingProfiler::FPacketContentViewport::GetWidth

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/ViewModels/PacketContentViewport.h, строка 35 · function

```
float UE::Insights::NetworkingProfiler::FPacketContentViewport::GetWidth() const
```

Возвращает результат HorizontalAxisViewport.GetSize без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 35–35

```
35 Возвращает HorizontalAxisViewport.GetSize()
```

<a id="sym-975527"></a>

## UE::Insights::NetworkingProfiler::FPacketContentViewport::GetHeight

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/ViewModels/PacketContentViewport.h, строка 36 · function

```
float UE::Insights::NetworkingProfiler::FPacketContentViewport::GetHeight() const
```

AST · строки 36–36

```
36 Возвращает Height
```

<a id="sym-975528"></a>

## UE::Insights::NetworkingProfiler::FPacketContentViewport::SetSize

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/ViewModels/PacketContentViewport.h, строка 38 · function

```
bool UE::Insights::NetworkingProfiler::FPacketContentViewport::SetSize(const float InWidth,const float InHeight)
```

AST · строки 38–48

```
40 Объявляет — const bool bWidthChanged = HorizontalAxisViewport.SetSize(InWidth);
41 Если (bWidthChanged || Height != InHeight)
43   Записывает в Height значение InHeight
44   Вызывает OnSizeChanged()
45   Возвращает true
47 Возвращает false
```

<a id="sym-975529"></a>

## UE::Insights::NetworkingProfiler::FPacketContentViewport::GetTopEventPosY

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/ViewModels/PacketContentViewport.h, строка 50 · function

```
float UE::Insights::NetworkingProfiler::FPacketContentViewport::GetTopEventPosY() const
```

AST · строки 50–50

```
50 Возвращает TopEventPosY
```

<a id="sym-975530"></a>

## UE::Insights::NetworkingProfiler::FPacketContentViewport::SetTopEventPosY

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/ViewModels/PacketContentViewport.h, строка 51 · function

```
void UE::Insights::NetworkingProfiler::FPacketContentViewport::SetTopEventPosY(float InTopEventPosY)
```

Выполняет присваивание TopEventPosY из InTopEventPosY. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 51–51

```
51 Записывает в TopEventPosY значение InTopEventPosY
```

<a id="sym-975531"></a>

## UE::Insights::NetworkingProfiler::FPacketContentViewport::GetEventHeight

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/ViewModels/PacketContentViewport.h, строка 53 · function

```
float UE::Insights::NetworkingProfiler::FPacketContentViewport::GetEventHeight() const
```

AST · строки 53–53

```
53 Возвращает EventHeight
```

<a id="sym-975532"></a>

## UE::Insights::NetworkingProfiler::FPacketContentViewport::SetEventHeight

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/ViewModels/PacketContentViewport.h, строка 54 · function

```
void UE::Insights::NetworkingProfiler::FPacketContentViewport::SetEventHeight(float InEventHeight)
```

Выполняет присваивание EventHeight из InEventHeight. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 54–54

```
54 Записывает в EventHeight значение InEventHeight
```

<a id="sym-975533"></a>

## UE::Insights::NetworkingProfiler::FPacketContentViewport::GetEventDY

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/ViewModels/PacketContentViewport.h, строка 56 · function

```
float UE::Insights::NetworkingProfiler::FPacketContentViewport::GetEventDY() const
```

AST · строки 56–56

```
56 Возвращает EventDY
```

<a id="sym-975534"></a>

## UE::Insights::NetworkingProfiler::FPacketContentViewport::SetEventDY

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/ViewModels/PacketContentViewport.h, строка 57 · function

```
void UE::Insights::NetworkingProfiler::FPacketContentViewport::SetEventDY(float InEventDY)
```

Выполняет присваивание EventDY из InEventDY. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 57–57

```
57 Записывает в EventDY значение InEventDY
```

<a id="sym-975535"></a>

## UE::Insights::NetworkingProfiler::FPacketContentViewport::OnSizeChanged

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/ViewModels/PacketContentViewport.h, строка 60 · function

```
void UE::Insights::NetworkingProfiler::FPacketContentViewport::OnSizeChanged()
```

AST · строки 60–62

```
61 Пустое тело функции.
```

<a id="sym-975536"></a>

## UE::Insights::NetworkingProfiler::FNetworkPacketAggregatedSample::AddPacket

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/ViewModels/PacketViewDrawHelper.cpp, строка 28 · function

```
void UE::Insights::NetworkingProfiler::FNetworkPacketAggregatedSample::AddPacket(const int32 PacketIndex,const TraceServices::FNetProfilerPacket & Packet)
```

AST · строки 28–69

```
30 Операция — NumPackets++
32 Объявляет — const double TimeStamp = static_cast<double>(Packet.TimeStamp);
33 Если (TimeStamp < StartTime)
35   Записывает в StartTime значение TimeStamp
37 Если (TimeStamp > EndTime)
39   Записывает в EndTime значение TimeStamp
42 Если (Packet.TotalPacketSizeInBytes > LargestPacket.TotalSizeInBytes)
44   Записывает в LargestPacket.Index значение PacketIndex
45   Записывает в LargestPacket.SequenceNumber значение Packet.SequenceNumber
46   Записывает в LargestPacket.ContentSizeInBits значение Packet.ContentSizeInBits
47   Записывает в LargestPacket.TotalSizeInBytes значение Packet.TotalPacketSizeInBytes
48   Записывает в LargestPacket.TimeStamp значение TimeStamp
49   Записывает в LargestPacket.Status значение Packet.DeliveryStatus
50   Записывает в LargestPacket.ConnectionState значение Packet.ConnectionState
53 Выбор ветви — switch (AggregatedStatus)
55   Ветка TraceServices::ENetProfilerDeliveryStatus::Unknown
56     Записывает в AggregatedStatus значение Packet.DeliveryStatus
57     Выходит из ближайшего цикла или switch — break;
59   Ветка TraceServices::ENetProfilerDeliveryStatus::Dropped
60     Выходит из ближайшего цикла или switch — break;
62   Ветка TraceServices::ENetProfilerDeliveryStatus::Delivered
63     Если (Packet.DeliveryStatus == TraceServices::ENetProfilerDeliveryStatus::Dropped)
65       Записывает в AggregatedStatus значение TraceServices::ENetProfilerDeliveryStatus::Dropped
67     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-975537"></a>

## UE::Insights::NetworkingProfiler::FNetworkPacketSeriesBuilder::FNetworkPacketSeriesBuilder

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/ViewModels/PacketViewDrawHelper.cpp, строка 75 · function

```
UE::Insights::NetworkingProfiler::FNetworkPacketSeriesBuilder::FNetworkPacketSeriesBuilder(FNetworkPacketSeries & InSeries,const FPacketViewport & InViewport)
```

AST · строки 75–88

```
76 Инициализирует — : Series(InSeries) , Viewport(InViewport) , NumAddedPackets(0)
80 Записывает в SampleW значение Viewport.GetSampleWidth()
81 Записывает в PacketsPerSample значение Viewport.GetNumPacketsPerSample()
82 Записывает в NumSamples значение FMath::Max(0, FMath::CeilToInt(Viewport.GetWidth() / SampleW))
83 Записывает в FirstPacketIndex значение Viewport.GetFirstPacketIndex()
85 Записывает в Series.NumAggregatedPackets значение 0
86 Вызывает Series.Samples.Reset()
87 Вызывает Series.Samples.AddDefaulted(NumSamples)
```

<a id="sym-975538"></a>

## UE::Insights::NetworkingProfiler::FNetworkPacketSeriesBuilder::AddPacket

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/ViewModels/PacketViewDrawHelper.cpp, строка 92 · function

```
FNetworkPacketAggregatedSample * UE::Insights::NetworkingProfiler::FNetworkPacketSeriesBuilder::AddPacket(const int32 PacketIndex,const TraceServices::FNetProfilerPacket & Packet)
```

AST · строки 92–106

```
94 Операция — NumAddedPackets++
96 Объявляет — int32 SampleIndex = (PacketIndex - FirstPacketIndex) / PacketsPerSample;
97 Если (SampleIndex >= 0 && SampleIndex < NumSamples)
99   Объявляет — FNetworkPacketAggregatedSample& Sample = Series.Samples[SampleIndex];
100   Вызывает Sample.AddPacket(PacketIndex, Packet)
101   Операция — Series.NumAggregatedPackets++
102   Возвращает &Sample
105 Возвращает nullptr
```

<a id="sym-975539"></a>

## UE::Insights::NetworkingProfiler::FNetworkPacketSeriesBuilder::SetHighlightEventTypeIndex

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/ViewModels/PacketViewDrawHelper.cpp, строка 108 · function

```
void UE::Insights::NetworkingProfiler::FNetworkPacketSeriesBuilder::SetHighlightEventTypeIndex(int32 EventTypeIndex)
```

Выполняет присваивание Series.HighlightEventTypeIndex из EventTypeIndex. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 108–111

```
110 Записывает в Series.HighlightEventTypeIndex значение EventTypeIndex
```

<a id="sym-975540"></a>

## UE::Insights::NetworkingProfiler::FPacketViewDrawHelper::FPacketViewDrawHelper

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/ViewModels/PacketViewDrawHelper.cpp, строка 117 · function

```
UE::Insights::NetworkingProfiler::FPacketViewDrawHelper::FPacketViewDrawHelper(const FDrawContext & InDrawContext,const FPacketViewport & InViewport)
```

AST · строки 117–128

```
118 Инициализирует — : DrawContext(InDrawContext) , Viewport(InViewport) , WhiteBrush(FAppStyle::Get().GetBrush("WhiteBrush")) //, EventBorderBrush(FInsightsStyle::Get().GetBrush("EventBorder")) , HoveredEventBorderBrush(FInsightsStyle::Get().GetBrush("HoveredEventBorder")) , SelectedEventBorderBrush(FInsightsStyle::Get().GetBrush("SelectedEventBorder")) , SelectionFont(FAppStyle::Get().GetFontStyle("SmallFont")) , NumPackets(0) , NumDrawSamples(0)
127 Пустое тело функции.
```

<a id="sym-975541"></a>

## UE::Insights::NetworkingProfiler::FPacketViewDrawHelper::DrawBackground

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/ViewModels/PacketViewDrawHelper.cpp, строка 132 · function

```
void UE::Insights::NetworkingProfiler::FPacketViewDrawHelper::DrawBackground() const
```

AST · строки 132–145

```
134 Объявляет — const FAxisViewportInt32& ViewportX = Viewport.GetHorizontalAxisViewport();
136 Объявляет — const float X0 = 0.0f;
137 Объявляет — const float X1 = ViewportX.GetMinPos() - ViewportX.GetPos();
138 Объявляет — const float X2 = ViewportX.GetMaxPos() - ViewportX.GetPos();
139 Объявляет — const float X3 = FMath::CeilToFloat(Viewport.GetWidth());
141 Объявляет — const float Y = 0.0f;
142 Объявляет — const float H = FMath::CeilToFloat(Viewport.GetHeight());
144 Вызывает FDrawHelpers::DrawBackground(DrawContext, WhiteBrush, X0, X1, X2, X3, Y, H)
```

<a id="sym-975542"></a>

## UE::Insights::NetworkingProfiler::FPacketViewDrawHelper::GetColorByStatus

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/ViewModels/PacketViewDrawHelper.cpp, строка 149 · function

```
FLinearColor UE::Insights::NetworkingProfiler::FPacketViewDrawHelper::GetColorByStatus(TraceServices::ENetProfilerDeliveryStatus Status)
```

AST · строки 149–166

```
151 Объявляет — constexpr float Alpha = 1.0f;
152 Выбор ветви — switch (Status)
154   Ветка TraceServices::ENetProfilerDeliveryStatus::Unknown
155     Возвращает FLinearColor(0.25f, 0.25f, 0.25f, Alpha)
157   Ветка TraceServices::ENetProfilerDeliveryStatus::Delivered
158     Возвращает FLinearColor(0.5f, 1.0f, 0.5f, Alpha)
160   Ветка TraceServices::ENetProfilerDeliveryStatus::Dropped
161     Возвращает FLinearColor(1.0f, 0.5f, 0.5f, Alpha)
163   Ветка default
164     Возвращает FLinearColor(1.0f, 0.0f, 0.0f, Alpha)
```

<a id="sym-975543"></a>

## UE::Insights::NetworkingProfiler::FPacketViewDrawHelper::DrawCached

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/ViewModels/PacketViewDrawHelper.cpp, строка 170 · function

```
void UE::Insights::NetworkingProfiler::FPacketViewDrawHelper::DrawCached(const FNetworkPacketSeries & Series) const
```

AST · строки 170–249

```
172 Если (Series.NumAggregatedPackets == 0)
174   Завершает вызов без значения
177 Обновляет NumPackets операцией += с Series.NumAggregatedPackets
179 Объявляет — const float SampleW = Viewport.GetSampleWidth();
180 Объявляет — const int32 NumSamples = Series.Samples.Num();
182 Объявляет — const FAxisViewportDouble& ViewportY = Viewport.GetVerticalAxisViewport();
184 Объявляет — const float ViewHeight = FMath::RoundToFloat(Viewport.GetHeight());
185 Объявляет — const float BaselineY = FMath::RoundToFloat(ViewportY.GetOffsetForValue(0.0));
187 Объявляет — const FLinearColor ColorFilterMatch = FPacketContentViewDrawHelper::GetColorByType(Series.HighlightEventTypeIndex);
189 Цикл — for (int32 SampleIndex = 0; SampleIndex < NumSamples; SampleIndex++)
191   Объявляет — const FNetworkPacketAggregatedSample& Sample = Series.Samples[SampleIndex];
192   Если (Sample.NumPackets == 0)
194     Переходит к следующей итерации — continue;
197   Операция — NumDrawSamples++
199   Объявляет — const float X = static_cast<float>(SampleIndex) * SampleW;
202   Объявляет — const float ValueY = FMath::RoundToFloat(ViewportY.GetOffsetForValue(static_cast<double>(Sample.LargestPacket.TotalSizeInBytes * 8)));
204   Объявляет — const float FilterMatchContentValueY = FMath::RoundToFloat(ViewportY.GetOffsetForValue(static_cast<double>(Sample.FilterMatchHighlightSizeInBits)));
205   Объявляет — const float FilterMatchContentH = FilterMatchContentValueY - BaselineY;
206   Объявляет — const float FilterMatchContentY = ViewHeight - FilterMatchContentH;
208   Объявляет — const float H = ValueY - BaselineY;
209   Объявляет — const float Y = ViewHeight - H;
211   Объявляет — FLinearColor ColorFill = GetColorByStatus(Sample.AggregatedStatus);
212   Если (!Sample.bAtLeastOnePacketMatchesFilter)
214     Записывает в ColorFill.A значение 0.1f
216   Объявляет — const FLinearColor ColorBorder(ColorFill.R * 0.75f, ColorFill.G * 0.75f, ColorFill.B * 0.75f, ColorFill.A);
218   Если (SampleW > 2.0f)
220     Вызывает DrawContext.DrawBox(X + 1.0f, Y + 1.0f, SampleW - 2.0f, H - 2.0f, WhiteBrush, ColorFill)
222     Если (Sample.FilterMatchHighlightSizeInBits > 0U)
224       Вызывает DrawContext.DrawBox(X + 1.0f, FilterMatchContentY + 1.0f, SampleW - 2.0f, FilterMatchContentH - 2.0f, WhiteBrush, ColorFilterMatch)
228     Вызывает DrawContext.DrawBox(X, Y, 1.0, H, WhiteBrush, ColorBorder)
229     Вызывает DrawContext.DrawBox(X + SampleW - 1.0f, Y, 1.0, H, WhiteBrush, ColorBorder)
230     Вызывает DrawContext.DrawBox(X + 1.0f, Y, SampleW - 2.0f, 1.0f, WhiteBrush, ColorBorder)
231     Вызывает DrawContext.DrawBox(X + 1.0f, Y + H - 1.0f, SampleW - 2.0f, 1.0f, WhiteBrush, ColorBorder)
233   Иначе
235     Вызывает DrawContext.DrawBox(X, Y, SampleW, H, WhiteBrush, ColorBorder)
237     Если (Sample.FilterMatchHighlightSizeInBits > 0U)
239       Вызывает DrawContext.DrawBox(X, FilterMatchContentY, SampleW, FilterMatchContentH, WhiteBrush, ColorFilterMatch)
242   Если (Sample.AggregatedStatus == TraceServices::ENetProfilerDeliveryStatus::Dropped)
244     Вызывает DrawContext.DrawBox(X + (SampleW/2.f), 0.f, 1.f, Y + H, WhiteBrush, FLinearColor::Red)
248 Операция — DrawContext.LayerId++
```

<a id="sym-975544"></a>

## UE::Insights::NetworkingProfiler::FPacketViewDrawHelper::DrawSampleHighlight

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/ViewModels/PacketViewDrawHelper.cpp, строка 253 · function

```
void UE::Insights::NetworkingProfiler::FPacketViewDrawHelper::DrawSampleHighlight(const FNetworkPacketAggregatedSample & Sample,EHighlightMode Mode) const
```

AST · строки 253–309

```
255 Объявляет — const float SampleW = Viewport.GetSampleWidth();
256 Объявляет — const int32 PacketsPerSample = Viewport.GetNumPacketsPerSample();
257 Объявляет — const int32 FirstPacketIndex = Viewport.GetFirstPacketIndex();
258 Объявляет — const int32 SampleIndex = (Sample.LargestPacket.Index - FirstPacketIndex) / PacketsPerSample;
259 Объявляет — const float X = static_cast<float>(SampleIndex) * SampleW;
261 Объявляет — const FAxisViewportDouble& ViewportY = Viewport.GetVerticalAxisViewport();
263 Объявляет — const float ViewHeight = FMath::RoundToFloat(Viewport.GetHeight());
264 Объявляет — const float BaselineY = FMath::RoundToFloat(ViewportY.GetOffsetForValue(0.0));
267 Объявляет — const double Value = static_cast<double>(Sample.LargestPacket.TotalSizeInBytes * 8);
268 Объявляет — const float ValueY = FMath::RoundToFloat(ViewportY.GetOffsetForValue(Value));
270 Объявляет — const float H = ValueY - BaselineY;
271 Объявляет — const float Y = ViewHeight - H;
273 Ветка препроцессора — #if INSIGHTS_USE_LEGACY_BORDER
274   Объявляет — constexpr float BorderOffset = 1.0f;
275   Ветка препроцессора — #else
276     Объявляет — constexpr float BorderOffset = 2.0f;
279 Если (Mode == EHighlightMode::Hovered)
281   Объявляет — const FLinearColor Color(1.0f, 1.0f, 0.0f, 1.0f);
284   Ветка препроцессора — #if INSIGHTS_USE_LEGACY_BORDER
285     Вызывает DrawContext.DrawBox(X - BorderOffset, Y - BorderOffset, SampleW + 2 * BorderOffset, H + 2 * BorderOffset, HoveredEventBorderBrush, Color)
286     Ветка препроцессора — #else
287       Объявляет — FSlateRoundedBoxBrush Brush(FLinearColor(0.0f, 0.0f, 0.0f, 0.0f), 2.0f, Color, 2.0f);
288       Вызывает DrawContext.DrawBox(X - BorderOffset, Y - BorderOffset, SampleW + 2 * BorderOffset, H + 2 * BorderOffset, &Brush, FLinearColor(0.0f, 0.0f, 0.0f, 0.0f))
291 Иначе
294   Объявляет — const double Time = static_cast<double>(FPlatformTime::Cycles64()) * FPlatformTime::GetSecondsPerCycle64();
295   Объявляет — float Hue = static_cast<float>(FMath::Sin(2.0 * Time));
296   Записывает в Hue значение Hue * Hue
297   Объявляет — const float Blue = (Mode == EHighlightMode::SelectedAndHovered) ? 0.0f : Hue;
298   Объявляет — const FLinearColor Color(Hue, Hue, Blue, 1.0f);
301   Ветка препроцессора — #if INSIGHTS_USE_LEGACY_BORDER
302     Вызывает DrawContext.DrawBox(X - BorderOffset, Y - BorderOffset, SampleW + 2 * BorderOffset, H + 2 * BorderOffset, SelectedEventBorderBrush, Color)
303     Ветка препроцессора — #else
304       Объявляет — FSlateRoundedBoxBrush Brush(FLinearColor(0.0f, 0.0f, 0.0f, 0.0f), 2.0f, Color, 2.0f);
305       Вызывает DrawContext.DrawBox(X - BorderOffset, Y - BorderOffset, SampleW + 2 * BorderOffset, H + 2 * BorderOffset, &Brush, FLinearColor(0.0f, 0.0f, 0.0f, 0.0f))
308 Операция — DrawContext.LayerId++
```

<a id="sym-975545"></a>

## UE::Insights::NetworkingProfiler::FPacketViewDrawHelper::DrawSelection

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/ViewModels/PacketViewDrawHelper.cpp, строка 313 · function

```
void UE::Insights::NetworkingProfiler::FPacketViewDrawHelper::DrawSelection(int32 StartPacketIndex,int32 EndPacketIndex,double SelectionTimeSpan) const
```

AST · строки 313–353

```
315 Объявляет — const float SampleW = Viewport.GetSampleWidth();
316 Объявляет — const int32 PacketsPerSample = Viewport.GetNumPacketsPerSample();
317 Объявляет — const int32 FirstPacketIndex = Viewport.GetFirstPacketIndex();
319 Объявляет — const int32 StartSampleIndex = (StartPacketIndex - FirstPacketIndex) / PacketsPerSample;
320 Объявляет — const float X1 = FMath::Max(-2.0f, static_cast<float>(StartSampleIndex) * SampleW);
322 Объявляет — const int32 EndSampleIndex = (EndPacketIndex - FirstPacketIndex) / PacketsPerSample;
323 Объявляет — const float X2 = FMath::Min(Viewport.GetWidth() + 2.0f, static_cast<float>(EndSampleIndex) * SampleW);
325 Объявляет — const FAxisViewportDouble& ViewportY = Viewport.GetVerticalAxisViewport();
327 Объявляет — const float ViewHeight = FMath::RoundToFloat(Viewport.GetHeight());
328 Объявляет — const float Y = 0.0f;
329 Объявляет — const float H = ViewHeight - Y;
341 Объявляет — const int32 PacketCount = EndPacketIndex - StartPacketIndex;
342 Если (PacketCount > 1)
344   Объявляет — const float MinX = 0.0f;
345   Объявляет — const float MaxX = Viewport.GetWidth();
347   Если (X1 <= MaxX && X2 >= MinX)
349     Объявляет — const FString Text = FString::Printf(TEXT("%d packets (%.3f s)"), PacketCount, (float)SelectionTimeSpan);
350     Вызывает FDrawHelpers::DrawSelection(DrawContext, MinX, MaxX, X1, X2, Y, H, 30.0f, Text, WhiteBrush, SelectionFont)
```

<a id="sym-975546"></a>

## UE::Insights::NetworkingProfiler::FNetworkPacket::FNetworkPacket

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/ViewModels/PacketViewDrawHelper.h, строка 36 · function

```
UE::Insights::NetworkingProfiler::FNetworkPacket::FNetworkPacket()
```

AST · строки 36–44

```
37 Инициализирует — : Index(-1) , SequenceNumber(0) , ContentSizeInBits(0) , TotalSizeInBytes(0) , TimeStamp(std::numeric_limits<double>::infinity()) , ConnectionState(TraceServices::ENetProfilerConnectionState::USOCK_Invalid) , Status(TraceServices::ENetProfilerDeliveryStatus::Unknown)
44 Пустое тело функции.
```

<a id="sym-975547"></a>

## UE::Insights::NetworkingProfiler::FNetworkPacket::FNetworkPacket

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/ViewModels/PacketViewDrawHelper.h, строка 46 · prototype

```
UE::Insights::NetworkingProfiler::FNetworkPacket::FNetworkPacket(const FNetworkPacket &)
```

Явное объявление · строки 46–46

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-975548"></a>

## UE::Insights::NetworkingProfiler::FNetworkPacket::operator =

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/ViewModels/PacketViewDrawHelper.h, строка 47 · prototype

```
FNetworkPacket & UE::Insights::NetworkingProfiler::FNetworkPacket::operator =(const FNetworkPacket &)
```

Явное объявление · строки 47–47

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-975549"></a>

## UE::Insights::NetworkingProfiler::FNetworkPacket::FNetworkPacket

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/ViewModels/PacketViewDrawHelper.h, строка 49 · prototype

```
UE::Insights::NetworkingProfiler::FNetworkPacket::FNetworkPacket(FNetworkPacket &&)
```

Явное объявление · строки 49–49

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-975550"></a>

## UE::Insights::NetworkingProfiler::FNetworkPacket::operator =

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/ViewModels/PacketViewDrawHelper.h, строка 50 · prototype

```
FNetworkPacket & UE::Insights::NetworkingProfiler::FNetworkPacket::operator =(FNetworkPacket &&)
```

Явное объявление · строки 50–50

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-975551"></a>

## UE::Insights::NetworkingProfiler::FNetworkPacket::Equals

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/ViewModels/PacketViewDrawHelper.h, строка 52 · function

```
bool UE::Insights::NetworkingProfiler::FNetworkPacket::Equals(const FNetworkPacket & Other) const
```

AST · строки 52–60

```
54 Возвращает Index == Other.Index && SequenceNumber == Other.SequenceNumber //&& ContentSizeInBits == Other.ContentSizeInBits && TotalSizeInBytes == Other.TotalSizeInBytes /*&& TimeStamp == Other.TimeStamp && Status == Other.Status*/
```

<a id="sym-975552"></a>

## UE::Insights::NetworkingProfiler::FNetworkPacket::AreEquals

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/ViewModels/PacketViewDrawHelper.h, строка 62 · function

```
bool UE::Insights::NetworkingProfiler::FNetworkPacket::AreEquals(const FNetworkPacket & A,const FNetworkPacket & B)
```

Возвращает результат A.Equals с аргументами B. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 62–65

```
64 Возвращает A.Equals(B)
```

<a id="sym-975553"></a>

## UE::Insights::NetworkingProfiler::FNetworkPacketAggregatedSample::FNetworkPacketAggregatedSample

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/ViewModels/PacketViewDrawHelper.h, строка 91 · function

```
UE::Insights::NetworkingProfiler::FNetworkPacketAggregatedSample::FNetworkPacketAggregatedSample()
```

AST · строки 91–99

```
92 Инициализирует — : NumPackets(0) , StartTime(DBL_MAX) , EndTime(-DBL_MAX) , AggregatedStatus(TraceServices::ENetProfilerDeliveryStatus::Unknown) , LargestPacket() , bAtLeastOnePacketMatchesFilter(true) , FilterMatchHighlightSizeInBits(0)
99 Пустое тело функции.
```

<a id="sym-975554"></a>

## UE::Insights::NetworkingProfiler::FNetworkPacketAggregatedSample::FNetworkPacketAggregatedSample

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/ViewModels/PacketViewDrawHelper.h, строка 101 · prototype

```
UE::Insights::NetworkingProfiler::FNetworkPacketAggregatedSample::FNetworkPacketAggregatedSample(const FNetworkPacketAggregatedSample &)
```

Явное объявление · строки 101–101

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-975555"></a>

## UE::Insights::NetworkingProfiler::FNetworkPacketAggregatedSample::operator =

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/ViewModels/PacketViewDrawHelper.h, строка 102 · prototype

```
FNetworkPacketAggregatedSample & UE::Insights::NetworkingProfiler::FNetworkPacketAggregatedSample::operator =(const FNetworkPacketAggregatedSample &)
```

Явное объявление · строки 102–102

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-975556"></a>

## UE::Insights::NetworkingProfiler::FNetworkPacketAggregatedSample::FNetworkPacketAggregatedSample

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/ViewModels/PacketViewDrawHelper.h, строка 104 · prototype

```
UE::Insights::NetworkingProfiler::FNetworkPacketAggregatedSample::FNetworkPacketAggregatedSample(FNetworkPacketAggregatedSample &&)
```

Явное объявление · строки 104–104

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-975557"></a>

## UE::Insights::NetworkingProfiler::FNetworkPacketAggregatedSample::operator =

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/ViewModels/PacketViewDrawHelper.h, строка 105 · prototype

```
FNetworkPacketAggregatedSample & UE::Insights::NetworkingProfiler::FNetworkPacketAggregatedSample::operator =(FNetworkPacketAggregatedSample &&)
```

Явное объявление · строки 105–105

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-975558"></a>

## UE::Insights::NetworkingProfiler::FNetworkPacketAggregatedSample::AddPacket

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/ViewModels/PacketViewDrawHelper.h, строка 107 · prototype

```
void UE::Insights::NetworkingProfiler::FNetworkPacketAggregatedSample::AddPacket(const int32 PacketIndex,const TraceServices::FNetProfilerPacket & Packet)
```

[Разбор связанной реализации](symbols-0976.md#sym-975536)

<a id="sym-975559"></a>

## UE::Insights::NetworkingProfiler::FNetworkPacketAggregatedSample::Equals

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/ViewModels/PacketViewDrawHelper.h, строка 109 · function

```
bool UE::Insights::NetworkingProfiler::FNetworkPacketAggregatedSample::Equals(const FNetworkPacketAggregatedSample & Other) const
```

AST · строки 109–116

```
111 Возвращает NumPackets == Other.NumPackets && StartTime == Other.StartTime && EndTime == Other.EndTime && AggregatedStatus == Other.AggregatedStatus && LargestPacket.Equals(Other.LargestPacket)
```

<a id="sym-975560"></a>

## UE::Insights::NetworkingProfiler::FNetworkPacketAggregatedSample::AreEquals

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/ViewModels/PacketViewDrawHelper.h, строка 118 · function

```
bool UE::Insights::NetworkingProfiler::FNetworkPacketAggregatedSample::AreEquals(const FNetworkPacketAggregatedSample & A,const FNetworkPacketAggregatedSample & B)
```

Возвращает результат A.Equals с аргументами B. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 118–121

```
120 Возвращает A.Equals(B)
```

<a id="sym-975561"></a>

## UE::Insights::NetworkingProfiler::FNetworkPacketSeries::FNetworkPacketSeries

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/ViewModels/PacketViewDrawHelper.h, строка 134 · function

```
UE::Insights::NetworkingProfiler::FNetworkPacketSeries::FNetworkPacketSeries()
```

AST · строки 134–139

```
135 Инициализирует — : NumAggregatedPackets(0) , Samples() , HighlightEventTypeIndex(-1)
138 Пустое тело функции.
```

<a id="sym-975562"></a>

## UE::Insights::NetworkingProfiler::FNetworkPacketSeries::Reset

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/ViewModels/PacketViewDrawHelper.h, строка 141 · function

```
void UE::Insights::NetworkingProfiler::FNetworkPacketSeries::Reset()
```

AST · строки 141–146

```
143 Записывает в NumAggregatedPackets значение 0
144 Вызывает Samples.Reset()
145 Записывает в HighlightEventTypeIndex значение -1
```

<a id="sym-975563"></a>

## UE::Insights::NetworkingProfiler::FNetworkPacketSeriesBuilder::FNetworkPacketSeriesBuilder

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/ViewModels/PacketViewDrawHelper.h, строка 154 · prototype

```
UE::Insights::NetworkingProfiler::FNetworkPacketSeriesBuilder::FNetworkPacketSeriesBuilder(FNetworkPacketSeries & InSeries,const FPacketViewport & InViewport)
```

[Разбор связанной реализации](symbols-0976.md#sym-975537)

<a id="sym-975564"></a>

## UE::Insights::NetworkingProfiler::FNetworkPacketSeriesBuilder::FNetworkPacketSeriesBuilder

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/ViewModels/PacketViewDrawHelper.h, строка 159 · prototype

```
UE::Insights::NetworkingProfiler::FNetworkPacketSeriesBuilder::FNetworkPacketSeriesBuilder(const FNetworkPacketSeriesBuilder &)
```

Явное объявление · строки 159–159

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-975565"></a>

## UE::Insights::NetworkingProfiler::FNetworkPacketSeriesBuilder::operator =

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/ViewModels/PacketViewDrawHelper.h, строка 160 · prototype

```
FNetworkPacketSeriesBuilder & UE::Insights::NetworkingProfiler::FNetworkPacketSeriesBuilder::operator =(const FNetworkPacketSeriesBuilder &)
```

Явное объявление · строки 160–160

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-975566"></a>

## UE::Insights::NetworkingProfiler::FNetworkPacketSeriesBuilder::AddPacket

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/ViewModels/PacketViewDrawHelper.h, строка 162 · prototype

```
FNetworkPacketAggregatedSample * UE::Insights::NetworkingProfiler::FNetworkPacketSeriesBuilder::AddPacket(int32 PacketIndex,const TraceServices::FNetProfilerPacket & Packet)
```

[Разбор связанной реализации](symbols-0976.md#sym-975538)

<a id="sym-975567"></a>

## UE::Insights::NetworkingProfiler::FNetworkPacketSeriesBuilder::GetNumAddedPackets

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/ViewModels/PacketViewDrawHelper.h, строка 164 · function

```
int32 UE::Insights::NetworkingProfiler::FNetworkPacketSeriesBuilder::GetNumAddedPackets() const
```

AST · строки 164–164

```
164 Возвращает NumAddedPackets
```

<a id="sym-975568"></a>

## UE::Insights::NetworkingProfiler::FNetworkPacketSeriesBuilder::SetHighlightEventTypeIndex

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/ViewModels/PacketViewDrawHelper.h, строка 166 · prototype

```
void UE::Insights::NetworkingProfiler::FNetworkPacketSeriesBuilder::SetHighlightEventTypeIndex(int32 EventTypeIndex)
```

[Разбор связанной реализации](symbols-0976.md#sym-975539)

<a id="sym-975569"></a>

## UE::Insights::NetworkingProfiler::FPacketViewDrawHelper::FPacketViewDrawHelper

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/ViewModels/PacketViewDrawHelper.h, строка 194 · prototype

```
UE::Insights::NetworkingProfiler::FPacketViewDrawHelper::FPacketViewDrawHelper(const FDrawContext & InDrawContext,const FPacketViewport & InViewport)
```

[Разбор связанной реализации](symbols-0976.md#sym-975540)

<a id="sym-975570"></a>

## UE::Insights::NetworkingProfiler::FPacketViewDrawHelper::FPacketViewDrawHelper

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/ViewModels/PacketViewDrawHelper.h, строка 199 · prototype

```
UE::Insights::NetworkingProfiler::FPacketViewDrawHelper::FPacketViewDrawHelper(const FPacketViewDrawHelper &)
```

Явное объявление · строки 199–199

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-975571"></a>

## UE::Insights::NetworkingProfiler::FPacketViewDrawHelper::operator =

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/ViewModels/PacketViewDrawHelper.h, строка 200 · prototype

```
FPacketViewDrawHelper & UE::Insights::NetworkingProfiler::FPacketViewDrawHelper::operator =(const FPacketViewDrawHelper &)
```

Явное объявление · строки 200–200

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-975572"></a>

## UE::Insights::NetworkingProfiler::FPacketViewDrawHelper::DrawBackground

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/ViewModels/PacketViewDrawHelper.h, строка 202 · prototype

```
void UE::Insights::NetworkingProfiler::FPacketViewDrawHelper::DrawBackground() const
```

[Разбор связанной реализации](symbols-0976.md#sym-975541)

<a id="sym-975573"></a>

## UE::Insights::NetworkingProfiler::FPacketViewDrawHelper::DrawCached

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/ViewModels/PacketViewDrawHelper.h, строка 203 · prototype

```
void UE::Insights::NetworkingProfiler::FPacketViewDrawHelper::DrawCached(const FNetworkPacketSeries & Series) const
```

[Разбор связанной реализации](symbols-0976.md#sym-975543)

<a id="sym-975574"></a>

## UE::Insights::NetworkingProfiler::FPacketViewDrawHelper::DrawSampleHighlight

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/ViewModels/PacketViewDrawHelper.h, строка 204 · prototype

```
void UE::Insights::NetworkingProfiler::FPacketViewDrawHelper::DrawSampleHighlight(const FNetworkPacketAggregatedSample & Sample,EHighlightMode Mode) const
```

[Разбор связанной реализации](symbols-0976.md#sym-975544)

<a id="sym-975575"></a>

## UE::Insights::NetworkingProfiler::FPacketViewDrawHelper::DrawSelection

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/ViewModels/PacketViewDrawHelper.h, строка 205 · prototype

```
void UE::Insights::NetworkingProfiler::FPacketViewDrawHelper::DrawSelection(int32 StartPacketIndex,int32 EndPacketIndex,double SelectionTimeSpan) const
```

[Разбор связанной реализации](symbols-0976.md#sym-975545)

<a id="sym-975576"></a>

## UE::Insights::NetworkingProfiler::FPacketViewDrawHelper::GetColorByStatus

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/ViewModels/PacketViewDrawHelper.h, строка 207 · prototype

```
FLinearColor UE::Insights::NetworkingProfiler::FPacketViewDrawHelper::GetColorByStatus(TraceServices::ENetProfilerDeliveryStatus Status)
```

[Разбор связанной реализации](symbols-0976.md#sym-975542)

<a id="sym-975577"></a>

## UE::Insights::NetworkingProfiler::FPacketViewDrawHelper::GetNumPackets

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/ViewModels/PacketViewDrawHelper.h, строка 209 · function

```
int32 UE::Insights::NetworkingProfiler::FPacketViewDrawHelper::GetNumPackets() const
```

AST · строки 209–209

```
209 Возвращает NumPackets
```

<a id="sym-975578"></a>

## UE::Insights::NetworkingProfiler::FPacketViewDrawHelper::GetNumDrawSamples

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/ViewModels/PacketViewDrawHelper.h, строка 210 · function

```
int32 UE::Insights::NetworkingProfiler::FPacketViewDrawHelper::GetNumDrawSamples() const
```

AST · строки 210–210

```
210 Возвращает NumDrawSamples
```

<a id="sym-975579"></a>

## UE::Insights::NetworkingProfiler::FPacketViewport::FPacketViewport

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/ViewModels/PacketViewport.h, строка 22 · function

```
UE::Insights::NetworkingProfiler::FPacketViewport::FPacketViewport()
```

Передаёт управление Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 22–25

```
24 Вызывает Reset()
```

<a id="sym-975580"></a>

## UE::Insights::NetworkingProfiler::FPacketViewport::Reset

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/ViewModels/PacketViewport.h, строка 27 · function

```
void UE::Insights::NetworkingProfiler::FPacketViewport::Reset()
```

AST · строки 27–31

```
29 Вызывает HorizontalAxisViewport.Reset()
30 Вызывает VerticalAxisViewport.Reset()
```

<a id="sym-975581"></a>

## UE::Insights::NetworkingProfiler::FPacketViewport::GetHorizontalAxisViewport

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/ViewModels/PacketViewport.h, строка 33 · function

```
const FAxisViewportInt32 & UE::Insights::NetworkingProfiler::FPacketViewport::GetHorizontalAxisViewport() const
```

Границы Ctags · строки 33–33

```
33 Возвращает HorizontalAxisViewport
```

<a id="sym-975582"></a>

## UE::Insights::NetworkingProfiler::FPacketViewport::GetHorizontalAxisViewport

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/ViewModels/PacketViewport.h, строка 34 · function

```
FAxisViewportInt32 & UE::Insights::NetworkingProfiler::FPacketViewport::GetHorizontalAxisViewport()
```

Границы Ctags · строки 34–34

```
34 Возвращает HorizontalAxisViewport
```

<a id="sym-975583"></a>

## UE::Insights::NetworkingProfiler::FPacketViewport::GetVerticalAxisViewport

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/ViewModels/PacketViewport.h, строка 36 · function

```
const FAxisViewportDouble & UE::Insights::NetworkingProfiler::FPacketViewport::GetVerticalAxisViewport() const
```

Границы Ctags · строки 36–36

```
36 Возвращает VerticalAxisViewport
```

<a id="sym-975584"></a>

## UE::Insights::NetworkingProfiler::FPacketViewport::GetVerticalAxisViewport

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/ViewModels/PacketViewport.h, строка 37 · function

```
FAxisViewportDouble & UE::Insights::NetworkingProfiler::FPacketViewport::GetVerticalAxisViewport()
```

Границы Ctags · строки 37–37

```
37 Возвращает VerticalAxisViewport
```

<a id="sym-975585"></a>

## UE::Insights::NetworkingProfiler::FPacketViewport::GetWidth

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/ViewModels/PacketViewport.h, строка 39 · function

```
float UE::Insights::NetworkingProfiler::FPacketViewport::GetWidth() const
```

Возвращает результат HorizontalAxisViewport.GetSize без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 39–39

```
39 Возвращает HorizontalAxisViewport.GetSize()
```

<a id="sym-975586"></a>

## UE::Insights::NetworkingProfiler::FPacketViewport::GetHeight

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/ViewModels/PacketViewport.h, строка 40 · function

```
float UE::Insights::NetworkingProfiler::FPacketViewport::GetHeight() const
```

Возвращает результат VerticalAxisViewport.GetSize без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 40–40

```
40 Возвращает VerticalAxisViewport.GetSize()
```

<a id="sym-975587"></a>

## UE::Insights::NetworkingProfiler::FPacketViewport::SetSize

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/ViewModels/PacketViewport.h, строка 42 · function

```
bool UE::Insights::NetworkingProfiler::FPacketViewport::SetSize(const float InWidth,const float InHeight)
```

AST · строки 42–52

```
44 Объявляет — const bool bWidthChanged = HorizontalAxisViewport.SetSize(InWidth);
45 Объявляет — const bool bHeightChanged = VerticalAxisViewport.SetSize(InHeight);
46 Если (bWidthChanged || bHeightChanged)
48   Вызывает OnSizeChanged()
49   Возвращает true
51 Возвращает false
```

<a id="sym-975588"></a>

## UE::Insights::NetworkingProfiler::FPacketViewport::GetSampleWidth

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/ViewModels/PacketViewport.h, строка 54 · function

```
float UE::Insights::NetworkingProfiler::FPacketViewport::GetSampleWidth() const
```

Возвращает результат HorizontalAxisViewport.GetSampleSize без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 54–54

```
54 Возвращает HorizontalAxisViewport.GetSampleSize()
```

<a id="sym-975589"></a>

## UE::Insights::NetworkingProfiler::FPacketViewport::GetNumPacketsPerSample

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/ViewModels/PacketViewport.h, строка 55 · function

```
int32 UE::Insights::NetworkingProfiler::FPacketViewport::GetNumPacketsPerSample() const
```

Возвращает результат HorizontalAxisViewport.GetNumSamplesPerPixel без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 55–55

```
55 Возвращает HorizontalAxisViewport.GetNumSamplesPerPixel()
```

<a id="sym-975590"></a>

## UE::Insights::NetworkingProfiler::FPacketViewport::GetFirstPacketIndex

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/ViewModels/PacketViewport.h, строка 56 · function

```
int32 UE::Insights::NetworkingProfiler::FPacketViewport::GetFirstPacketIndex() const
```

Возвращает результат HorizontalAxisViewport.GetValueAtOffset с аргументами 0.0f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 56–56

```
56 Возвращает HorizontalAxisViewport.GetValueAtOffset(0.0f)
```

<a id="sym-975591"></a>

## UE::Insights::NetworkingProfiler::FPacketViewport::OnSizeChanged

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/ViewModels/PacketViewport.h, строка 59 · function

```
void UE::Insights::NetworkingProfiler::FPacketViewport::OnSizeChanged()
```

AST · строки 59–61

```
60 Пустое тело функции.
```

<a id="sym-975592"></a>

## UE::Insights::NetworkingProfiler::SNetStatsCountersTableCell::Construct

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsCountersTableCell.cpp, строка 31 · function

```
BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION void UE::Insights::NetworkingProfiler::SNetStatsCountersTableCell::Construct(const FArguments & InArgs,const TSharedRef<ITableRow> & TableRow)
```

AST · строки 31–47

```
33 Записывает в TablePtr значение InArgs._TablePtr
34 Записывает в ColumnPtr значение InArgs._ColumnPtr
35 Записывает в NetStatsCounterNodePtr значение InArgs._NetStatsCounterNodePtr
37 Вызывает ensure(TablePtr.IsValid())
38 Вызывает ensure(ColumnPtr.IsValid())
39 Вызывает ensure(NetStatsCounterNodePtr.IsValid())
41 Записывает в SetHoveredCellDelegate значение InArgs._OnSetHoveredCell
43 Операция — ChildSlot [ GenerateWidgetForColumn(InArgs, TableRow) ]
```

<a id="sym-975593"></a>

## UE::Insights::NetworkingProfiler::SNetStatsCountersTableCell::GenerateWidgetForColumn

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsCountersTableCell.cpp, строка 51 · function

```
TSharedRef<SWidget> UE::Insights::NetworkingProfiler::SNetStatsCountersTableCell::GenerateWidgetForColumn(const FArguments & InArgs,const TSharedRef<ITableRow> & TableRow)
```

AST · строки 51–61

```
53 Если (InArgs._IsNameColumn)
55   Возвращает GenerateWidgetForNameColumn(InArgs, TableRow)
57 Иначе
59   Возвращает GenerateWidgetForStatsColumn(InArgs, TableRow)
```

<a id="sym-975594"></a>

## UE::Insights::NetworkingProfiler::SNetStatsCountersTableCell::GenerateWidgetForNameColumn

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsCountersTableCell.cpp, строка 65 · function

```
TSharedRef<SWidget> UE::Insights::NetworkingProfiler::SNetStatsCountersTableCell::GenerateWidgetForNameColumn(const FArguments & InArgs,const TSharedRef<ITableRow> & TableRow)
```

AST · строки 65–120

```
67 Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Right) .VAlign(VAlign_Center) [ SNew(SExpanderArrow, TableRow) ] // Info icon + tooltip + SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ SNew(SImage) .Visibility(this, &SNetStatsCountersTableCell::GetHintIconVisibility) .Image(FInsightsStyle::GetBrush("Icons.Hint.TreeItem")) .ToolTip(GetRowToolTip(TableRow)) ] // Name + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .HAlign(HAlign_Left) .Padding(FMargin(2.0f, 0.0f)) [ SNew(STextBlock) .Text(this, &SNetStatsCountersTableCell::GetDisplayName) .HighlightText(InArgs._HighlightText) .TextStyle(FInsightsStyle::Get(), TEXT("TreeTable.Tooltip")) .ColorAndOpacity(this, &SNetStatsCountersTableCell::GetColorAndOpacity) .ShadowColorAndOpacity(this, &SNetStatsCountersTableCell::GetShadowColorAndOpacity) ] // Name Suffix + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .HAlign(HAlign_Left) .Padding(FMargin(2.0f, 0.0f)) [ SNew(STextBlock) .Visibility(this, &SNetStatsCountersTableCell::HasExtraDisplayName) .Text(this, &SNetStatsCountersTableCell::GetExtraDisplayName) .TextStyle(FInsightsStyle::Get(), TEXT("TreeTable.Tooltip")) .ColorAndOpacity(this, &SNetStatsCountersTableCell::GetExtraColorAndOpacity) .ShadowColorAndOpacity(this, &SNetStatsCountersTableCell::GetShadowColorAndOpacity) ]
```

<a id="sym-975595"></a>

## UE::Insights::NetworkingProfiler::SNetStatsCountersTableCell::GetRowToolTip

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsCountersTableCell.cpp, строка 124 · function

```
TSharedPtr<IToolTip> UE::Insights::NetworkingProfiler::SNetStatsCountersTableCell::GetRowToolTip(const TSharedRef<ITableRow> & TableRow) const
```

AST · строки 124–128

```
126 Объявляет — TSharedRef<SNetStatsCountersTableRow> Row = StaticCastSharedRef<SNetStatsCountersTableRow, ITableRow>(TableRow);
127 Возвращает Row->GetRowToolTip()
```

<a id="sym-975596"></a>

## UE::Insights::NetworkingProfiler::SNetStatsCountersTableCell::GetValueAsText

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsCountersTableCell.cpp, строка 132 · function

```
FText UE::Insights::NetworkingProfiler::SNetStatsCountersTableCell::GetValueAsText() const
```

AST · строки 132–135

```
134 Возвращает NetStatsCounterNodePtr->IsGroup() ? FText::GetEmpty() : ColumnPtr->GetValueAsText(*NetStatsCounterNodePtr)
```

<a id="sym-975597"></a>

## UE::Insights::NetworkingProfiler::SNetStatsCountersTableCell::GenerateWidgetForStatsColumn

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsCountersTableCell.cpp, строка 139 · function

```
TSharedRef<SWidget> UE::Insights::NetworkingProfiler::SNetStatsCountersTableCell::GenerateWidgetForStatsColumn(const FArguments & InArgs,const TSharedRef<ITableRow> & TableRow)
```

AST · строки 139–158

```
141 Возвращает SNew(SHorizontalBox) // Value + SHorizontalBox::Slot() .FillWidth(1.0f) .VAlign(VAlign_Center) .HAlign(ColumnPtr->GetHorizontalAlignment()) .Padding(FMargin(2.0f, 0.0f)) [ SNew(STextBlock) .Text(this, &SNetStatsCountersTableCell::GetValueAsText) .TextStyle(FInsightsStyle::Get(), TEXT("TreeTable.Tooltip")) .ColorAndOpacity(this, &SNetStatsCountersTableCell::GetStatsColorAndOpacity) .ShadowColorAndOpacity(this, &SNetStatsCountersTableCell::GetShadowColorAndOpacity) ]
```

<a id="sym-975598"></a>

## UE::Insights::NetworkingProfiler::DECLARE_DELEGATE_ThreeParams

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsCountersTableCell.h, строка 24 · prototype

```
UE::Insights::NetworkingProfiler::DECLARE_DELEGATE_ThreeParams(FSetHoveredNetStatsCountersTableCell,TSharedPtr<FTable>,TSharedPtr<FTableColumn>,FNetStatsCounterNodePtr)
```

Явное объявление · строки 24–24

```
Объявляет одноадресный делегат. Аргументы объявления — (FSetHoveredNetStatsCountersTableCell,TSharedPtr<FTable>,TSharedPtr<FTableColumn>,FNetStatsCounterNodePtr). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:66  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type))
```

<a id="sym-975599"></a>

## UE::Insights::NetworkingProfiler::SNetStatsCountersTableCell::SLATE_BEGIN_ARGS

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsCountersTableCell.h, строка 29 · function

```
UE::Insights::NetworkingProfiler::SNetStatsCountersTableCell::SLATE_BEGIN_ARGS(SNetStatsCountersTableCell)
```

AST · строки 29–29

```
29 Пустое тело функции.
```

<a id="sym-975600"></a>

## UE::Insights::NetworkingProfiler::SNetStatsCountersTableCell::SLATE_EVENT

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsCountersTableCell.h, строка 30 · prototype

```
UE::Insights::NetworkingProfiler::SNetStatsCountersTableCell::SLATE_EVENT(FSetHoveredNetStatsCountersTableCell,OnSetHoveredCell)
```

[Одноимённые определения макроса](macros.md#macro-1810)

<a id="sym-975601"></a>

## UE::Insights::NetworkingProfiler::SNetStatsCountersTableCell::GenerateWidgetForColumn

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsCountersTableCell.h, строка 41 · prototype

```
TSharedRef<SWidget> UE::Insights::NetworkingProfiler::SNetStatsCountersTableCell::GenerateWidgetForColumn(const FArguments & InArgs,const TSharedRef<ITableRow> & TableRow)
```

[Разбор связанной реализации](symbols-0976.md#sym-975593)

<a id="sym-975602"></a>

## UE::Insights::NetworkingProfiler::SNetStatsCountersTableCell::GenerateWidgetForNameColumn

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsCountersTableCell.h, строка 42 · prototype

```
TSharedRef<SWidget> UE::Insights::NetworkingProfiler::SNetStatsCountersTableCell::GenerateWidgetForNameColumn(const FArguments & InArgs,const TSharedRef<ITableRow> & TableRow)
```

[Разбор связанной реализации](symbols-0976.md#sym-975594)

<a id="sym-975603"></a>

## UE::Insights::NetworkingProfiler::SNetStatsCountersTableCell::GenerateWidgetForStatsColumn

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsCountersTableCell.h, строка 43 · prototype

```
TSharedRef<SWidget> UE::Insights::NetworkingProfiler::SNetStatsCountersTableCell::GenerateWidgetForStatsColumn(const FArguments & InArgs,const TSharedRef<ITableRow> & TableRow)
```

[Разбор связанной реализации](symbols-0976.md#sym-975597)

<a id="sym-975604"></a>

## UE::Insights::NetworkingProfiler::SNetStatsCountersTableCell::OnMouseEnter

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsCountersTableCell.h, строка 51 · function

```
void UE::Insights::NetworkingProfiler::SNetStatsCountersTableCell::OnMouseEnter(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 51–55

```
53 Вызывает SCompoundWidget::OnMouseEnter(MyGeometry, MouseEvent)
54 Вызывает SetHoveredCellDelegate.ExecuteIfBound(TablePtr, ColumnPtr, NetStatsCounterNodePtr)
```

<a id="sym-975605"></a>

## UE::Insights::NetworkingProfiler::SNetStatsCountersTableCell::OnMouseLeave

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsCountersTableCell.h, строка 62 · function

```
void UE::Insights::NetworkingProfiler::SNetStatsCountersTableCell::OnMouseLeave(const FPointerEvent & MouseEvent)
```

AST · строки 62–66

```
64 Вызывает SCompoundWidget::OnMouseLeave(MouseEvent)
65 Вызывает SetHoveredCellDelegate.ExecuteIfBound(nullptr, nullptr, nullptr)
```

<a id="sym-975606"></a>

## UE::Insights::NetworkingProfiler::SNetStatsCountersTableCell::OnDragEnter

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsCountersTableCell.h, строка 85 · function

```
void UE::Insights::NetworkingProfiler::SNetStatsCountersTableCell::OnDragEnter(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

AST · строки 85–89

```
87 Вызывает SCompoundWidget::OnDragEnter(MyGeometry, DragDropEvent)
88 Вызывает SetHoveredCellDelegate.ExecuteIfBound(TablePtr, ColumnPtr, NetStatsCounterNodePtr)
```

<a id="sym-975607"></a>

## UE::Insights::NetworkingProfiler::SNetStatsCountersTableCell::OnDragLeave

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsCountersTableCell.h, строка 96 · function

```
void UE::Insights::NetworkingProfiler::SNetStatsCountersTableCell::OnDragLeave(const FDragDropEvent & DragDropEvent)
```

AST · строки 96–100

```
98 Вызывает SCompoundWidget::OnDragLeave(DragDropEvent)
99 Вызывает SetHoveredCellDelegate.ExecuteIfBound(nullptr, nullptr, nullptr)
```

<a id="sym-975608"></a>

## UE::Insights::NetworkingProfiler::SNetStatsCountersTableCell::GetHintIconVisibility

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsCountersTableCell.h, строка 102 · function

```
EVisibility UE::Insights::NetworkingProfiler::SNetStatsCountersTableCell::GetHintIconVisibility() const
```

AST · строки 102–105

```
104 Возвращает IsHovered() ? EVisibility::Visible : EVisibility::Hidden
```

<a id="sym-975609"></a>

## UE::Insights::NetworkingProfiler::SNetStatsCountersTableCell::GetRowToolTip

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsCountersTableCell.h, строка 107 · prototype

```
TSharedPtr<class IToolTip> UE::Insights::NetworkingProfiler::SNetStatsCountersTableCell::GetRowToolTip(const TSharedRef<ITableRow> & TableRow) const
```

[Разбор связанной реализации](symbols-0976.md#sym-975595)

<a id="sym-975610"></a>

## UE::Insights::NetworkingProfiler::SNetStatsCountersTableCell::GetDisplayName

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsCountersTableCell.h, строка 109 · function

```
FText UE::Insights::NetworkingProfiler::SNetStatsCountersTableCell::GetDisplayName() const
```

Возвращает результат NetStatsCounterNodePtr->GetDisplayName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 109–112

```
111 Возвращает NetStatsCounterNodePtr->GetDisplayName()
```

<a id="sym-975611"></a>

## UE::Insights::NetworkingProfiler::SNetStatsCountersTableCell::GetExtraDisplayName

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsCountersTableCell.h, строка 114 · function

```
FText UE::Insights::NetworkingProfiler::SNetStatsCountersTableCell::GetExtraDisplayName() const
```

Возвращает результат NetStatsCounterNodePtr->GetExtraDisplayName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 114–117

```
116 Возвращает NetStatsCounterNodePtr->GetExtraDisplayName()
```

<a id="sym-975612"></a>

## UE::Insights::NetworkingProfiler::SNetStatsCountersTableCell::HasExtraDisplayName

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsCountersTableCell.h, строка 119 · function

```
EVisibility UE::Insights::NetworkingProfiler::SNetStatsCountersTableCell::HasExtraDisplayName() const
```

AST · строки 119–122

```
121 Возвращает NetStatsCounterNodePtr->HasExtraDisplayName() ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-975613"></a>

## UE::Insights::NetworkingProfiler::SNetStatsCountersTableCell::GetValueAsText

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsCountersTableCell.h, строка 124 · prototype

```
FText UE::Insights::NetworkingProfiler::SNetStatsCountersTableCell::GetValueAsText() const
```

[Разбор связанной реализации](symbols-0976.md#sym-975596)

<a id="sym-975614"></a>

## UE::Insights::NetworkingProfiler::SNetStatsCountersTableCell::GetColorAndOpacity

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsCountersTableCell.h, строка 126 · function

```
FSlateColor UE::Insights::NetworkingProfiler::SNetStatsCountersTableCell::GetColorAndOpacity() const
```

AST · строки 126–133

```
128 Объявляет — const FLinearColor TextColor = NetStatsCounterNodePtr->IsFiltered() ? FLinearColor(1.0f, 1.0f, 1.0f, 0.5f) : FLinearColor(1.0f, 1.0f, 1.0f, 1.0f);
132 Возвращает TextColor
```

<a id="sym-975615"></a>

## UE::Insights::NetworkingProfiler::SNetStatsCountersTableCell::GetExtraColorAndOpacity

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsCountersTableCell.h, строка 135 · function

```
FSlateColor UE::Insights::NetworkingProfiler::SNetStatsCountersTableCell::GetExtraColorAndOpacity() const
```

AST · строки 135–142

```
137 Объявляет — const FLinearColor TextColor = NetStatsCounterNodePtr->IsFiltered() ? FLinearColor(0.5f, 0.5f, 0.5f, 0.5f) : FLinearColor(0.5f, 0.5f, 0.5f, 1.0f);
141 Возвращает TextColor
```

<a id="sym-975616"></a>

## UE::Insights::NetworkingProfiler::SNetStatsCountersTableCell::GetStatsColorAndOpacity

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsCountersTableCell.h, строка 144 · function

```
FSlateColor UE::Insights::NetworkingProfiler::SNetStatsCountersTableCell::GetStatsColorAndOpacity() const
```

AST · строки 144–153

```
146 Объявляет — const FLinearColor TextColor = NetStatsCounterNodePtr->IsFiltered() ? FLinearColor(1.0f, 1.0f, 1.0f, 0.5f) : NetStatsCounterNodePtr->GetAggregatedStats().Count == 0 ? FLinearColor(1.0f, 1.0f, 1.0f, 0.6f) : FLinearColor(1.0f, 1.0f, 1.0f, 1.0f);
152 Возвращает TextColor
```

<a id="sym-975617"></a>

## UE::Insights::NetworkingProfiler::SNetStatsCountersTableCell::GetShadowColorAndOpacity

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsCountersTableCell.h, строка 155 · function

```
FLinearColor UE::Insights::NetworkingProfiler::SNetStatsCountersTableCell::GetShadowColorAndOpacity() const
```

AST · строки 155–162

```
157 Объявляет — const FLinearColor ShadowColor = NetStatsCounterNodePtr->IsFiltered() ? FLinearColor(0.f, 0.f, 0.f, 0.25f) : FLinearColor(0.0f, 0.0f, 0.0f, 0.5f);
161 Возвращает ShadowColor
```

<a id="sym-975618"></a>

## UE::Insights::NetworkingProfiler::SNetStatsCountersTableRow::Construct

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsCountersTableRow.cpp, строка 28 · function

```
BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION void UE::Insights::NetworkingProfiler::SNetStatsCountersTableRow::Construct(const FArguments & InArgs,const TSharedRef<STableViewBase> & InOwnerTableView)
```

AST · строки 28–45

```
30 Записывает в OnShouldBeEnabled значение InArgs._OnShouldBeEnabled
31 Записывает в IsColumnVisibleDelegate значение InArgs._OnIsColumnVisible
32 Записывает в GetColumnOutlineHAlignmentDelegate значение InArgs._OnGetColumnOutlineHAlignmentDelegate
33 Записывает в SetHoveredCellDelegate значение InArgs._OnSetHoveredCell
35 Записывает в HighlightText значение InArgs._HighlightText
37 Записывает в TablePtr значение InArgs._TablePtr
38 Записывает в NetStatsCounterNodePtr значение InArgs._NetStatsCounterNodePtr
40 Записывает в RowToolTip значение MakeShared<SNetStatsCounterTableRowToolTip>(NetStatsCounterNodePtr)
42 Вызывает SetEnabled(TAttribute<bool>(this, &SNetStatsCountersTableRow::HandleShouldBeEnabled))
44 Вызывает SMultiColumnTableRow<FNetStatsCounterNodePtr>::Construct(SMultiColumnTableRow<FNetStatsCounterNodePtr>::FArguments(), InOwnerTableView)
```

<a id="sym-975619"></a>

## UE::Insights::NetworkingProfiler::SNetStatsCountersTableRow::GenerateWidgetForColumn

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsCountersTableRow.cpp, строка 49 · function

```
TSharedRef<SWidget> UE::Insights::NetworkingProfiler::SNetStatsCountersTableRow::GenerateWidgetForColumn(const FName & ColumnId)
```

AST · строки 49–84

```
51 Объявляет — TSharedPtr<FTableColumn> ColumnPtr = TablePtr->FindColumnChecked(ColumnId);
53 Возвращает SNew(SOverlay) .Visibility(EVisibility::SelfHitTestInvisible) +SOverlay::Slot() .Padding(0.0f) [ SNew(SImage) .Image(FInsightsStyle::GetBrush("TreeTable.RowBackground")) .ColorAndOpacity(this, &SNetStatsCountersTableRow::GetBackgroundColorAndOpacity) ] +SOverlay::Slot() .Padding(0.0f) [ SNew(SImage) .Image(this, &SNetStatsCountersTableRow::GetOutlineBrush, ColumnId) .ColorAndOpacity(this, &SNetStatsCountersTableRow::GetOutlineColorAndOpacity) ] +SOverlay::Slot() [ SNew(SNetStatsCountersTableCell, SharedThis(this)) .Visibility(this, &SNetStatsCountersTableRow::IsColumnVisible, ColumnId) .TablePtr(TablePtr) .ColumnPtr(ColumnPtr) .NetStatsCounterNodePtr(NetStatsCounterNodePtr) .HighlightText(HighlightText) .IsNameColumn(ColumnPtr->IsHierarchy()) .OnSetHoveredCell(this, &SNetStatsCountersTableRow::OnSetHoveredCell) ]
```

<a id="sym-975620"></a>

## UE::Insights::NetworkingProfiler::SNetStatsCountersTableRow::OnDragDetected

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsCountersTableRow.cpp, строка 90 · function

```
END_SLATE_FUNCTION_BUILD_OPTIMIZATION FReply UE::Insights::NetworkingProfiler::SNetStatsCountersTableRow::OnDragDetected(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 90–93

```
92 Возвращает SMultiColumnTableRow<FNetStatsCounterNodePtr>::OnDragDetected(MyGeometry, MouseEvent)
```

<a id="sym-975621"></a>

## UE::Insights::NetworkingProfiler::SNetStatsCountersTableRow::GetRowToolTip

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsCountersTableRow.cpp, строка 97 · function

```
TSharedRef<IToolTip> UE::Insights::NetworkingProfiler::SNetStatsCountersTableRow::GetRowToolTip() const
```

Возвращает результат RowToolTip.ToSharedRef без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 97–100

```
99 Возвращает RowToolTip.ToSharedRef()
```

<a id="sym-975622"></a>

## UE::Insights::NetworkingProfiler::SNetStatsCountersTableRow::InvalidateContent

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsCountersTableRow.cpp, строка 104 · function

```
void UE::Insights::NetworkingProfiler::SNetStatsCountersTableRow::InvalidateContent()
```

Передаёт управление RowToolTip->InvalidateWidget без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 104–107

```
106 Вызывает RowToolTip->InvalidateWidget()
```

<a id="sym-975623"></a>

## UE::Insights::NetworkingProfiler::SNetStatsCountersTableRow::GetBackgroundColorAndOpacity

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsCountersTableRow.cpp, строка 111 · function

```
FSlateColor UE::Insights::NetworkingProfiler::SNetStatsCountersTableRow::GetBackgroundColorAndOpacity() const
```

AST · строки 111–114

```
113 Возвращает GetBackgroundColorAndOpacity(NetStatsCounterNodePtr->GetAggregatedStats().Count)
```

<a id="sym-975624"></a>

## UE::Insights::NetworkingProfiler::SNetStatsCountersTableRow::GetBackgroundColorAndOpacity

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsCountersTableRow.cpp, строка 118 · function

```
FSlateColor UE::Insights::NetworkingProfiler::SNetStatsCountersTableRow::GetBackgroundColorAndOpacity(uint32 Size) const
```

AST · строки 118–125

```
120 Объявляет — const FLinearColor Color = Size > 1000 ? FLinearColor(0.3f, 0.0f, 0.0f, 1.0f) : Size > 100 ? FLinearColor(0.3f, 0.1f, 0.0f, 1.0f) : Size > 10 ? FLinearColor(0.0f, 0.1f, 0.0f, 1.0f) : FLinearColor(0.0f, 0.0f, 0.0f, 1.0f);
124 Возвращает Color
```

<a id="sym-975625"></a>

## UE::Insights::NetworkingProfiler::SNetStatsCountersTableRow::GetOutlineColorAndOpacity

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsCountersTableRow.cpp, строка 129 · function

```
FSlateColor UE::Insights::NetworkingProfiler::SNetStatsCountersTableRow::GetOutlineColorAndOpacity() const
```

Возвращает результат FLinearColor с аргументами 0.0f, 0.0f, 0.0f, 0.0f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 129–132

```
131 Возвращает FLinearColor(0.0f, 0.0f, 0.0f, 0.0f)
```

<a id="sym-975626"></a>

## UE::Insights::NetworkingProfiler::SNetStatsCountersTableRow::GetOutlineBrush

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsCountersTableRow.cpp, строка 136 · function

```
const FSlateBrush * UE::Insights::NetworkingProfiler::SNetStatsCountersTableRow::GetOutlineBrush(const FName ColumnId) const
```

AST · строки 136–144

```
138 Объявляет — EHorizontalAlignment HAlign = HAlign_Center;
139 Если (GetColumnOutlineHAlignmentDelegate.IsBound())
141   Записывает в HAlign значение GetColumnOutlineHAlignmentDelegate.Execute(ColumnId)
143 Возвращает FInsightsStyle::GetOutlineBrush(HAlign)
```

<a id="sym-975627"></a>

## UE::Insights::NetworkingProfiler::SNetStatsCountersTableRow::HandleShouldBeEnabled

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsCountersTableRow.cpp, строка 148 · function

```
bool UE::Insights::NetworkingProfiler::SNetStatsCountersTableRow::HandleShouldBeEnabled() const
```

AST · строки 148–159

```
150 Если (NetStatsCounterNodePtr->IsGroup())
152   Возвращает true
154 Если (OnShouldBeEnabled.IsBound())
156   Возвращает OnShouldBeEnabled.Execute(NetStatsCounterNodePtr)
158 Возвращает false
```

<a id="sym-975628"></a>

## UE::Insights::NetworkingProfiler::SNetStatsCountersTableRow::IsColumnVisible

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsCountersTableRow.cpp, строка 163 · function

```
EVisibility UE::Insights::NetworkingProfiler::SNetStatsCountersTableRow::IsColumnVisible(const FName ColumnId) const
```

AST · строки 163–171

```
165 Объявляет — EVisibility Result = EVisibility::Collapsed;
166 Если (IsColumnVisibleDelegate.IsBound())
168   Записывает в Result значение IsColumnVisibleDelegate.Execute(ColumnId) ? EVisibility::Visible : EVisibility::Collapsed
170 Возвращает Result
```

<a id="sym-975629"></a>

## UE::Insights::NetworkingProfiler::SNetStatsCountersTableRow::OnSetHoveredCell

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsCountersTableRow.cpp, строка 175 · function

```
void UE::Insights::NetworkingProfiler::SNetStatsCountersTableRow::OnSetHoveredCell(TSharedPtr<FTable> InTablePtr,TSharedPtr<FTableColumn> InColumnPtr,FNetStatsCounterNodePtr InNetStatsCounterNodePtr)
```

Передаёт управление SetHoveredCellDelegate.ExecuteIfBound с аргументами InTablePtr, InColumnPtr, InNetStatsCounterNodePtr. Сам вызов записан как отдельная инструкция.

AST · строки 175–178

```
177 Вызывает SetHoveredCellDelegate.ExecuteIfBound(InTablePtr, InColumnPtr, InNetStatsCounterNodePtr)
```

<a id="sym-975630"></a>

## UE::Insights::NetworkingProfiler::DECLARE_DELEGATE_RetVal_OneParam

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsCountersTableRow.h, строка 29 · prototype

```
UE::Insights::NetworkingProfiler::DECLARE_DELEGATE_RetVal_OneParam(bool,FNetStatsCounterNodeShouldBeEnabledDelegate,FNetStatsCounterNodePtr)
```

Явное объявление · строки 29–29

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FNetStatsCounterNodeShouldBeEnabledDelegate,FNetStatsCounterNodePtr). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-975631"></a>

## UE::Insights::NetworkingProfiler::DECLARE_DELEGATE_RetVal_OneParam

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsCountersTableRow.h, строка 30 · prototype

```
UE::Insights::NetworkingProfiler::DECLARE_DELEGATE_RetVal_OneParam(bool,FIsColumnVisibleDelegate,const FName)
```

Явное объявление · строки 30–30

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FIsColumnVisibleDelegate,const FName). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-975632"></a>

## UE::Insights::NetworkingProfiler::DECLARE_DELEGATE_RetVal_OneParam

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsCountersTableRow.h, строка 31 · prototype

```
UE::Insights::NetworkingProfiler::DECLARE_DELEGATE_RetVal_OneParam(EHorizontalAlignment,FGetColumnOutlineHAlignmentDelegate,const FName)
```

Явное объявление · строки 31–31

```
Объявляет одноадресный делегат. Аргументы объявления — (EHorizontalAlignment,FGetColumnOutlineHAlignmentDelegate,const FName). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-975633"></a>

## UE::Insights::NetworkingProfiler::DECLARE_DELEGATE_ThreeParams

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsCountersTableRow.h, строка 32 · prototype

```
UE::Insights::NetworkingProfiler::DECLARE_DELEGATE_ThreeParams(FSetHoveredNetStatsCounterTableCell,TSharedPtr<FTable>,TSharedPtr<FTableColumn>,FNetStatsCounterNodePtr)
```

Явное объявление · строки 32–32

```
Объявляет одноадресный делегат. Аргументы объявления — (FSetHoveredNetStatsCounterTableCell,TSharedPtr<FTable>,TSharedPtr<FTableColumn>,FNetStatsCounterNodePtr). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:66  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type))
```

<a id="sym-975634"></a>

## UE::Insights::NetworkingProfiler::SNetStatsCountersTableRow::SLATE_BEGIN_ARGS

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsCountersTableRow.h, строка 38 · function

```
UE::Insights::NetworkingProfiler::SNetStatsCountersTableRow::SLATE_BEGIN_ARGS(SNetStatsCountersTableRow)
```

AST · строки 38–38

```
38 Пустое тело функции.
```

<a id="sym-975635"></a>

## UE::Insights::NetworkingProfiler::SNetStatsCountersTableRow::Construct

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsCountersTableRow.h, строка 49 · prototype

```
void UE::Insights::NetworkingProfiler::SNetStatsCountersTableRow::Construct(const FArguments & InArgs,const TSharedRef<STableViewBase> & InOwnerTableView)
```

Реализация для этой записи пока не установлена.

<a id="sym-975636"></a>

## UE::Insights::NetworkingProfiler::SNetStatsCountersTableRow::GenerateWidgetForColumn

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsCountersTableRow.h, строка 51 · prototype

```
TSharedRef<SWidget> UE::Insights::NetworkingProfiler::SNetStatsCountersTableRow::GenerateWidgetForColumn(const FName & ColumnId)
```

[Разбор связанной реализации](symbols-0976.md#sym-975619)

<a id="sym-975637"></a>

## UE::Insights::NetworkingProfiler::SNetStatsCountersTableRow::OnDragDetected

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsCountersTableRow.h, строка 67 · prototype

```
FReply UE::Insights::NetworkingProfiler::SNetStatsCountersTableRow::OnDragDetected(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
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

<a id="sym-975638"></a>

## UE::Insights::NetworkingProfiler::SNetStatsCountersTableRow::GetRowToolTip

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsCountersTableRow.h, строка 69 · prototype

```
TSharedRef<IToolTip> UE::Insights::NetworkingProfiler::SNetStatsCountersTableRow::GetRowToolTip() const
```

[Разбор связанной реализации](symbols-0976.md#sym-975621)

<a id="sym-975639"></a>

## UE::Insights::NetworkingProfiler::SNetStatsCountersTableRow::InvalidateContent

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsCountersTableRow.h, строка 70 · prototype

```
void UE::Insights::NetworkingProfiler::SNetStatsCountersTableRow::InvalidateContent()
```

[Разбор связанной реализации](symbols-0976.md#sym-975622)

<a id="sym-975640"></a>

## UE::Insights::NetworkingProfiler::SNetStatsCountersTableRow::GetBackgroundColorAndOpacity

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsCountersTableRow.h, строка 73 · prototype

```
FSlateColor UE::Insights::NetworkingProfiler::SNetStatsCountersTableRow::GetBackgroundColorAndOpacity() const
```

[Разбор связанной реализации](symbols-0976.md#sym-975623)

<a id="sym-975641"></a>

## UE::Insights::NetworkingProfiler::SNetStatsCountersTableRow::GetBackgroundColorAndOpacity

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsCountersTableRow.h, строка 74 · prototype

```
FSlateColor UE::Insights::NetworkingProfiler::SNetStatsCountersTableRow::GetBackgroundColorAndOpacity(uint32 Size) const
```

[Разбор связанной реализации](symbols-0976.md#sym-975624)

<a id="sym-975642"></a>

## UE::Insights::NetworkingProfiler::SNetStatsCountersTableRow::GetOutlineColorAndOpacity

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsCountersTableRow.h, строка 75 · prototype

```
FSlateColor UE::Insights::NetworkingProfiler::SNetStatsCountersTableRow::GetOutlineColorAndOpacity() const
```

[Разбор связанной реализации](symbols-0976.md#sym-975625)

<a id="sym-975643"></a>

## UE::Insights::NetworkingProfiler::SNetStatsCountersTableRow::GetOutlineBrush

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsCountersTableRow.h, строка 76 · prototype

```
const FSlateBrush * UE::Insights::NetworkingProfiler::SNetStatsCountersTableRow::GetOutlineBrush(const FName ColumnId) const
```

[Разбор связанной реализации](symbols-0976.md#sym-975626)

<a id="sym-975644"></a>

## UE::Insights::NetworkingProfiler::SNetStatsCountersTableRow::HandleShouldBeEnabled

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsCountersTableRow.h, строка 77 · prototype

```
bool UE::Insights::NetworkingProfiler::SNetStatsCountersTableRow::HandleShouldBeEnabled() const
```

[Разбор связанной реализации](symbols-0976.md#sym-975627)

<a id="sym-975645"></a>

## UE::Insights::NetworkingProfiler::SNetStatsCountersTableRow::IsColumnVisible

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsCountersTableRow.h, строка 78 · prototype

```
EVisibility UE::Insights::NetworkingProfiler::SNetStatsCountersTableRow::IsColumnVisible(const FName ColumnId) const
```

[Разбор связанной реализации](symbols-0976.md#sym-975628)

<a id="sym-975646"></a>

## UE::Insights::NetworkingProfiler::SNetStatsCountersTableRow::OnSetHoveredCell

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsCountersTableRow.h, строка 79 · prototype

```
void UE::Insights::NetworkingProfiler::SNetStatsCountersTableRow::OnSetHoveredCell(TSharedPtr<FTable> InTablePtr,TSharedPtr<FTableColumn> InColumnPtr,FNetStatsCounterNodePtr InNetStatsCounterNodePtr)
```

[Разбор связанной реализации](symbols-0976.md#sym-975629)

<a id="sym-975647"></a>

## UE::Insights::NetworkingProfiler::SNetStatsCountersView::SNetStatsCountersView

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsCountersView.cpp, строка 42 · function

```
UE::Insights::NetworkingProfiler::SNetStatsCountersView::SNetStatsCountersView()
```

AST · строки 42–61

```
43 Инициализирует — : ProfilerWindow() , Table(MakeShared<FTable>()) , bExpansionSaved(false) , bFilterOutZeroCountStatsCounters(true) , GroupingMode(ENetStatsCounterGroupingMode::ByType) , AvailableSorters() , CurrentSorter(nullptr) , ColumnBeingSorted(GetDefaultColumnBeingSorted()) , ColumnSortMode(GetDefaultColumnSortMode()) , NextTimestamp(0) , ObjectsChangeCount(0) , GameInstanceIndex(0) , ConnectionIndex(0) , ConnectionMode(TraceServices::ENetProfilerConnectionMode::Outgoing) , StatsPacketStartIndex(0) , StatsPacketEndIndex(0)
60 Вызывает FMemory::Memset(bStatsCounterTypeIsVisible, 1)
```

<a id="sym-975648"></a>

## UE::Insights::NetworkingProfiler::SNetStatsCountersView::~SNetStatsCountersView

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsCountersView.cpp, строка 65 · function

```
UE::Insights::NetworkingProfiler::SNetStatsCountersView::~SNetStatsCountersView()
```

AST · строки 65–72

```
68 Если (FInsightsManager::Get().IsValid())
70   Вызывает FInsightsManager::Get()->GetSessionChangedEvent().RemoveAll(this)
```

<a id="sym-975649"></a>

## UE::Insights::NetworkingProfiler::SNetStatsCountersView::Construct

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsCountersView.cpp, строка 77 · function

```
BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION void UE::Insights::NetworkingProfiler::SNetStatsCountersView::Construct(const FArguments & InArgs,TSharedPtr<SNetworkingProfilerWindow> InProfilerWindow)
```

AST · строки 77–229

```
79 Записывает в ProfilerWindow значение InProfilerWindow
81 Вызывает SAssignNew(ExternalScrollbar, SScrollBar) .AlwaysShowScrollbar(true)
84 Операция — ChildSlot [ SNew(SVerticalBox) + SVerticalBox::Slot() .VAlign(VAlign_Center) .AutoHeight() .Padding(2.0f, 2.0f, 2.0f, 2.0f) [ SNew(SVerticalBox) + SVerticalBox::Slot() .VAlign(VAlign_Center) .Padding(2.0f) .AutoHeight() [ SNew(SHorizontalBox) // Search box + SHorizontalBox::Slot() .Padding(2.0f) .FillWidth(1.0f) .VAlign(VAlign_Center) [ SAssignNew(SearchBox, SSearchBox) .HintText(LOCTEXT("SearchBoxHint", "Search NetStatsCounters or groups")) .OnTextChanged(this, &SNetStatsCountersView::SearchBox_OnTextChanged) .IsEnabled(this, &SNetStatsCountersView::SearchBox_IsEnabled) .ToolTipText(LOCTEXT("FilterSearchHint", "Type here to search NetStatsCounters or groups")) ] // Filter out net stats counter types with zero count + SHorizontalBox::Slot() .VAlign(VAlign_Center) .Padding(2.0f) .AutoWidth() [ SNew(SCheckBox) .Style(FAppStyle::Get(), "ToggleButtonCheckbox") .HAlign(HAlign_Center) .Padding(3.0f) .OnCheckStateChanged(this, &SNetStatsCountersView::FilterOutZeroCountStatsCounters_OnCheckStateChanged) .IsChecked(this, &SNetStatsCountersView::FilterOutZeroCountStatsCounters_IsChecked) .ToolTipText(LOCTEXT("FilterOutZeroCountStatsCounters_Tooltip", "Filter out the stats counters having zero total instance counts (aggregated stats).")) [ SNew(SImage) .Image(FInsightsStyle::Get().GetBrush("Icons.ZeroCountFilter")) ] ] ] // Group by + SVerticalBox::Slot() .VAlign(VAlign_Center) .Padding(2.0f) .AutoHeight() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .Padding(0.0f, 0.0f, 4.0f, 0.0f) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(LOCTEXT("GroupByText", "Group by")) ] + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(SBox) .MinDesiredWidth(128.0f) [ SAssignNew(GroupByComboBox, SComboBox<TSharedPtr<ENetStatsCounterGroupingMode>>) .ToolTipText(this, &SNetStatsCountersView::GroupBy_GetSelectedTooltipText) .OptionsSource(&GroupByOptionsSource) .OnSelectionChanged(this, &SNetStatsCountersView::GroupBy_OnSelectionChanged) .OnGenerateWidget(this, &SNetStatsCountersView::GroupBy_OnGenerateWidget) [ SNew(STextBlock) .Text(this, &SNetStatsCountersView::GroupBy_GetSelectedText) ] ] ] ] ] // Tree view + SVerticalBox::Slot() .FillHeight(1.0f) .Padding(0.0f, 2.0f, 0.0f, 0.0f) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .FillWidth(1.0f) .Padding(0.0f) [ SAssignNew(TreeView, STreeView<FNetStatsCounterNodePtr>) .ExternalScrollbar(ExternalScrollbar) .SelectionMode(ESelectionMode::Multi) .TreeItemsSource(&FilteredGroupNodes) .OnGetChildren(this, &SNetStatsCountersView::TreeView_OnGetChildren) .OnGenerateRow(this, &SNetStatsCountersView::TreeView_OnGenerateRow) .OnSelectionChanged(this, &SNetStatsCountersView::TreeView_OnSelectionChanged) .OnMouseButtonDoubleClick(this, &SNetStatsCountersView::TreeView_OnMouseButtonDoubleClick) .OnContextMenuOpening(FOnContextMenuOpening::CreateSP(this, &SNetStatsCountersView::TreeView_GetMenuContent)) .HeaderRow ( SAssignNew(TreeViewHeaderRow, SHeaderRow) .Visibility(EVisibility::Visible) ) ] + SHorizontalBox::Slot() .AutoWidth() .Padding(0.0f) [ SNew(SBox) .WidthOverride(FOptionalSize(13.0f)) [ ExternalScrollbar.ToSharedRef() ] ] ] ]
213 Вызывает InitializeAndShowHeaderColumns()
217 Записывает в TextFilter значение MakeShared<FNetStatsCounterNodeTextFilter>(FNetStatsCounterNodeTextFilter::FItemToStringArray::CreateSP(this, &SNetStatsCountersView::HandleItemToStringArray))
218 Записывает в Filters значение MakeShared<FNetStatsCounterNodeFilterCollection>()
219 Вызывает Filters->Add(TextFilter)
221 Вызывает CreateGroupByOptionsSources()
222 Вызывает CreateSortings()
225 Вызывает FInsightsManager::Get()->GetSessionChangedEvent().AddSP(this, &SNetStatsCountersView::InsightsManager_OnSessionChanged)
228 Вызывает InsightsManager_OnSessionChanged()
```

<a id="sym-975650"></a>

## UE::Insights::NetworkingProfiler::SNetStatsCountersView::TreeView_GetMenuContent

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsCountersView.cpp, строка 234 · function

```
END_SLATE_FUNCTION_BUILD_OPTIMIZATION TSharedPtr<SWidget> UE::Insights::NetworkingProfiler::SNetStatsCountersView::TreeView_GetMenuContent()
```

AST · строки 234–357

```
236 Объявляет — const TArray<FNetStatsCounterNodePtr> SelectedNodes = TreeView->GetSelectedItems();
237 Объявляет — const int32 NumSelectedNodes = SelectedNodes.Num();
238 Объявляет — FNetStatsCounterNodePtr SelectedNode = NumSelectedNodes ? SelectedNodes[0] : nullptr;
240 Объявляет — FText SelectionStr;
242 Если (NumSelectedNodes == 0)
244   Записывает в SelectionStr значение LOCTEXT("NothingSelected", "Nothing selected")
246 Иначе
246   Если (NumSelectedNodes == 1)
248     Объявляет — FString ItemName = SelectedNode->GetName().ToString();
249     Объявляет — const int32 MaxStringLen = 64;
250     Если (ItemName.Len() > MaxStringLen)
252       Записывает в ItemName значение ItemName.Left(MaxStringLen) + TEXT("...")
254     Записывает в SelectionStr значение FText::FromString(ItemName)
256   Иначе
258     Записывает в SelectionStr значение FText::Format(LOCTEXT("MultipleSelection_Fmt", "{0} selected items"), FText::AsNumber(NumSelectedNodes))
261 Объявляет — const bool bShouldCloseWindowAfterMenuSelection = true;
262 Объявляет — FMenuBuilder MenuBuilder(bShouldCloseWindowAfterMenuSelection, NULL);
265 Вызывает MenuBuilder.BeginSection("Selection", LOCTEXT("ContextMenu_Header_Selection", "Selection"))
267 Операция — struct FLocal { static bool ReturnFalse() { return false; } }
275 Объявляет — FUIAction DummyUIAction;
276 Записывает в DummyUIAction.CanExecuteAction значение FCanExecuteAction::CreateStatic(&FLocal::ReturnFalse)
277 Вызывает MenuBuilder.AddMenuEntry ( SelectionStr, LOCTEXT("ContextMenu_Selection", "Currently selected items"), FSlateIcon(), DummyUIAction, NAME_None, EUserInterfaceActionType::Button )
287 Вызывает MenuBuilder.EndSection()
289 Вызывает MenuBuilder.BeginSection("Misc", LOCTEXT("ContextMenu_Header_Misc", "Miscellaneous"))
302 Вызывает MenuBuilder.AddSubMenu ( LOCTEXT("ContextMenu_Header_Misc_Sort", "Sort By"), LOCTEXT("ContextMenu_Header_Misc_Sort_Desc", "Sort by column"), FNewMenuDelegate::CreateSP(this, &SNetStatsCountersView::TreeView_BuildSortByMenu), false, FSlateIcon(FInsightsStyle::GetStyleSetName(), "Icons.SortBy") )
311 Вызывает MenuBuilder.EndSection()
313 Вызывает MenuBuilder.BeginSection("Columns", LOCTEXT("ContextMenu_Header_Columns", "Columns"))
315 Вызывает MenuBuilder.AddSubMenu ( LOCTEXT("ContextMenu_Header_Columns_View", "View Column"), LOCTEXT("ContextMenu_Header_Columns_View_Desc", "Hides or shows columns"), FNewMenuDelegate::CreateSP(this, &SNetStatsCountersView::TreeView_BuildViewColumnMenu), false, FSlateIcon(FInsightsStyle::GetStyleSetName(), "Icons.ViewColumn") )
324 Объявляет — FUIAction Action_ShowAllColumns ( FExecuteAction::CreateSP(this, &SNetStatsCountersView::ContextMenu_ShowAllColumns_Execute), FCanExecuteAction::CreateSP(this, &SNetStatsCountersView::ContextMenu_ShowAllColumns_CanExecute) );
329 Вызывает MenuBuilder.AddMenuEntry ( LOCTEXT("ContextMenu_Header_Columns_ShowAllColumns", "Show All Columns"), LOCTEXT("ContextMenu_Header_Columns_ShowAllColumns_Desc", "Resets tree view to show all columns."), FSlateIcon(FInsightsStyle::GetStyleSetName(), "Icons.ResetColumn"), Action_ShowAllColumns, NAME_None, EUserInterfaceActionType::Button )
339 Объявляет — FUIAction Action_ResetColumns ( FExecuteAction::CreateSP(this, &SNetStatsCountersView::ContextMenu_ResetColumns_Execute), FCanExecuteAction::CreateSP(this, &SNetStatsCountersView::ContextMenu_ResetColumns_CanExecute) );
344 Вызывает MenuBuilder.AddMenuEntry ( LOCTEXT("ContextMenu_Header_Columns_ResetColumns", "Reset Columns to Default"), LOCTEXT("ContextMenu_Header_Columns_ResetColumns_Desc", "Resets columns to default."), FSlateIcon(FInsightsStyle::GetStyleSetName(), "Icons.ResetColumn"), Action_ResetColumns, NAME_None, EUserInterfaceActionType::Button )
354 Вызывает MenuBuilder.EndSection()
356 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-975651"></a>

## UE::Insights::NetworkingProfiler::SNetStatsCountersView::TreeView_GetMenuContent::FLocal::ReturnFalse

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsCountersView.cpp, строка 269 · function

```
bool UE::Insights::NetworkingProfiler::SNetStatsCountersView::TreeView_GetMenuContent::FLocal::ReturnFalse()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 269–272

```
271 Возвращает false
```

<a id="sym-975652"></a>

## UE::Insights::NetworkingProfiler::SNetStatsCountersView::TreeView_BuildSortByMenu

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsCountersView.cpp, строка 361 · function

```
void UE::Insights::NetworkingProfiler::SNetStatsCountersView::TreeView_BuildSortByMenu(FMenuBuilder & MenuBuilder)
```

AST · строки 361–430

```
365 Вызывает MenuBuilder.BeginSection("ColumnName", LOCTEXT("ContextMenu_Header_Misc_ColumnName", "Column Name"))
367 Перебор — for (const TSharedRef<FTableColumn>& ColumnRef : Table->GetColumns())
369   Объявляет — const FTableColumn& Column = *ColumnRef;
371   Если (Column.IsVisible() && Column.CanBeSorted())
373     Объявляет — FUIAction Action_SortByColumn ( FExecuteAction::CreateSP(this, &SNetStatsCountersView::ContextMenu_SortByColumn_Execute, Column.GetId()), FCanExecuteAction::CreateSP(this, &SNetStatsCountersView::ContextMenu_SortByColumn_CanExecute, Column.GetId()), FIsActionChecked::CreateSP(this, &SNetStatsCountersView::ContextMenu_SortByColumn_IsChecked, Column.GetId()) );
379     Вызывает MenuBuilder.AddMenuEntry ( Column.GetTitleName(), Column.GetDescription(), FSlateIcon(), Action_SortByColumn, NAME_None, EUserInterfaceActionType::RadioButton )
391 Вызывает MenuBuilder.EndSection()
395 Вызывает MenuBuilder.BeginSection("SortMode", LOCTEXT("ContextMenu_Header_Misc_Sort_SortMode", "Sort Mode"))
397 Объявляет — FUIAction Action_SortAscending ( FExecuteAction::CreateSP(this, &SNetStatsCountersView::ContextMenu_SortMode_Execute, EColumnSortMode::Ascending), FCanExecuteAction::CreateSP(this, &SNetStatsCountersView::ContextMenu_SortMode_CanExecute, EColumnSortMode::Ascending), FIsActionChecked::CreateSP(this, &SNetStatsCountersView::ContextMenu_SortMode_IsChecked, EColumnSortMode::Ascending) );
403 Вызывает MenuBuilder.AddMenuEntry ( LOCTEXT("ContextMenu_Header_Misc_Sort_SortAscending", "Sort Ascending"), LOCTEXT("ContextMenu_Header_Misc_Sort_SortAscending_Desc", "Sorts ascending"), FSlateIcon(FAppStyle::Get().GetStyleSetName(), "Icons.SortUp"), Action_SortAscending, NAME_None, EUserInterfaceActionType::RadioButton )
413 Объявляет — FUIAction Action_SortDescending ( FExecuteAction::CreateSP(this, &SNetStatsCountersView::ContextMenu_SortMode_Execute, EColumnSortMode::Descending), FCanExecuteAction::CreateSP(this, &SNetStatsCountersView::ContextMenu_SortMode_CanExecute, EColumnSortMode::Descending), FIsActionChecked::CreateSP(this, &SNetStatsCountersView::ContextMenu_SortMode_IsChecked, EColumnSortMode::Descending) );
419 Вызывает MenuBuilder.AddMenuEntry ( LOCTEXT("ContextMenu_Header_Misc_Sort_SortDescending", "Sort Descending"), LOCTEXT("ContextMenu_Header_Misc_Sort_SortDescending_Desc", "Sorts descending"), FSlateIcon(FAppStyle::Get().GetStyleSetName(), "Icons.SortDown"), Action_SortDescending, NAME_None, EUserInterfaceActionType::RadioButton )
429 Вызывает MenuBuilder.EndSection()
```

<a id="sym-975653"></a>

## UE::Insights::NetworkingProfiler::SNetStatsCountersView::TreeView_BuildViewColumnMenu

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsCountersView.cpp, строка 434 · function

```
void UE::Insights::NetworkingProfiler::SNetStatsCountersView::TreeView_BuildViewColumnMenu(FMenuBuilder & MenuBuilder)
```

AST · строки 434–460

```
436 Вызывает MenuBuilder.BeginSection("ViewColumn", LOCTEXT("ContextMenu_Header_Columns_View", "View Column"))
438 Перебор — for (const TSharedRef<FTableColumn>& ColumnRef : Table->GetColumns())
440   Объявляет — const FTableColumn& Column = *ColumnRef;
442   Объявляет — FUIAction Action_ToggleColumn ( FExecuteAction::CreateSP(this, &SNetStatsCountersView::ToggleColumnVisibility, Column.GetId()), FCanExecuteAction::CreateSP(this, &SNetStatsCountersView::CanToggleColumnVisibility, Column.GetId()), FIsActionChecked::CreateSP(this, &SNetStatsCountersView::IsColumnVisible, Column.GetId()) );
448   Вызывает MenuBuilder.AddMenuEntry ( Column.GetTitleName(), Column.GetDescription(), FSlateIcon(), Action_ToggleColumn, NAME_None, EUserInterfaceActionType::ToggleButton )
459 Вызывает MenuBuilder.EndSection()
```

<a id="sym-975654"></a>

## UE::Insights::NetworkingProfiler::SNetStatsCountersView::InitializeAndShowHeaderColumns

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsCountersView.cpp, строка 464 · function

```
void UE::Insights::NetworkingProfiler::SNetStatsCountersView::InitializeAndShowHeaderColumns()
```

AST · строки 464–479

```
467 Объявляет — TArray<TSharedRef<FTableColumn>> Columns;
468 Вызывает FNetStatsCountersViewColumnFactory::CreateNetStatsCountersViewColumns(Columns)
469 Вызывает Table->SetColumns(Columns)
472 Перебор — for (const TSharedRef<FTableColumn>& ColumnRef : Table->GetColumns())
474   Если (ColumnRef->ShouldBeVisible())
476     Вызывает ShowColumn(ColumnRef->GetId())
```

<a id="sym-975655"></a>

## UE::Insights::NetworkingProfiler::SNetStatsCountersView::GetColumnHeaderText

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsCountersView.cpp, строка 483 · function

```
FText UE::Insights::NetworkingProfiler::SNetStatsCountersView::GetColumnHeaderText(const FName ColumnId) const
```

AST · строки 483–487

```
485 Объявляет — const FTableColumn& Column = *Table->FindColumnChecked(ColumnId);
486 Возвращает Column.GetShortName()
```

<a id="sym-975656"></a>

## UE::Insights::NetworkingProfiler::SNetStatsCountersView::TreeViewHeaderRow_GenerateColumnMenu

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsCountersView.cpp, строка 491 · function

```
TSharedRef<SWidget> UE::Insights::NetworkingProfiler::SNetStatsCountersView::TreeViewHeaderRow_GenerateColumnMenu(const FTableColumn & Column)
```

AST · строки 491–579

```
493 Объявляет — bool bIsMenuVisible = false;
495 Объявляет — const bool bShouldCloseWindowAfterMenuSelection = true;
496 Объявляет — FMenuBuilder MenuBuilder(bShouldCloseWindowAfterMenuSelection, NULL);
498 Если (Column.CanBeHidden())
500   Вызывает MenuBuilder.BeginSection("Column", LOCTEXT("TreeViewHeaderRow_Header_Column", "Column"))
502   Объявляет — FUIAction Action_HideColumn ( FExecuteAction::CreateSP(this, &SNetStatsCountersView::HideColumn, Column.GetId()), FCanExecuteAction::CreateSP(this, &SNetStatsCountersView::CanHideColumn, Column.GetId()) );
507   Вызывает MenuBuilder.AddMenuEntry ( LOCTEXT("TreeViewHeaderRow_HideColumn", "Hide"), LOCTEXT("TreeViewHeaderRow_HideColumn_Desc", "Hides the selected column"), FSlateIcon(), Action_HideColumn, NAME_None, EUserInterfaceActionType::Button )
517   Записывает в bIsMenuVisible значение true
518   Вызывает MenuBuilder.EndSection()
521 Если (Column.CanBeSorted())
523   Вызывает MenuBuilder.BeginSection("SortMode", LOCTEXT("ContextMenu_Header_Misc_Sort_SortMode", "Sort Mode"))
525   Объявляет — FUIAction Action_SortAscending ( FExecuteAction::CreateSP(this, &SNetStatsCountersView::HeaderMenu_SortMode_Execute, Column.GetId(), EColumnSortMode::Ascending), FCanExecuteAction::CreateSP(this, &SNetStatsCountersView::HeaderMenu_SortMode_CanExecute, Column.GetId(), EColumnSortMode::Ascending), FIsActionChecked::CreateSP(this, &SNetStatsCountersView::HeaderMenu_SortMode_IsChecked, Column.GetId(), EColumnSortMode::Ascending) );
531   Вызывает MenuBuilder.AddMenuEntry ( LOCTEXT("ContextMenu_Header_Misc_Sort_SortAscending", "Sort Ascending"), LOCTEXT("ContextMenu_Header_Misc_Sort_SortAscending_Desc", "Sorts ascending"), FSlateIcon(FAppStyle::Get().GetStyleSetName(), "Icons.SortUp"), Action_SortAscending, NAME_None, EUserInterfaceActionType::RadioButton )
541   Объявляет — FUIAction Action_SortDescending ( FExecuteAction::CreateSP(this, &SNetStatsCountersView::HeaderMenu_SortMode_Execute, Column.GetId(), EColumnSortMode::Descending), FCanExecuteAction::CreateSP(this, &SNetStatsCountersView::HeaderMenu_SortMode_CanExecute, Column.GetId(), EColumnSortMode::Descending), FIsActionChecked::CreateSP(this, &SNetStatsCountersView::HeaderMenu_SortMode_IsChecked, Column.GetId(), EColumnSortMode::Descending) );
547   Вызывает MenuBuilder.AddMenuEntry ( LOCTEXT("ContextMenu_Header_Misc_Sort_SortDescending", "Sort Descending"), LOCTEXT("ContextMenu_Header_Misc_Sort_SortDescending_Desc", "Sorts descending"), FSlateIcon(FAppStyle::Get().GetStyleSetName(), "Icons.SortDown"), Action_SortDescending, NAME_None, EUserInterfaceActionType::RadioButton )
557   Записывает в bIsMenuVisible значение true
558   Вызывает MenuBuilder.EndSection()
578 Возвращает bIsMenuVisible ? MenuBuilder.MakeWidget() : (TSharedRef<SWidget>)SNullWidget::NullWidget
```

<a id="sym-975657"></a>

## UE::Insights::NetworkingProfiler::SNetStatsCountersView::InsightsManager_OnSessionChanged

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsCountersView.cpp, строка 583 · function

```
void UE::Insights::NetworkingProfiler::SNetStatsCountersView::InsightsManager_OnSessionChanged()
```

AST · строки 583–596

```
585 Объявляет — TSharedPtr<const TraceServices::IAnalysisSession> NewSession = FInsightsManager::Get()->GetSession();
587 Если (NewSession != Session)
589   Записывает в Session значение NewSession
590   Вызывает Reset()
592 Иначе
594   Вызывает UpdateTree()
```

<a id="sym-975658"></a>

## UE::Insights::NetworkingProfiler::SNetStatsCountersView::UpdateTree

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsCountersView.cpp, строка 600 · function

```
void UE::Insights::NetworkingProfiler::SNetStatsCountersView::UpdateTree()
```

AST · строки 600–624

```
602 Объявляет — FStopwatch Stopwatch;
603 Вызывает Stopwatch.Start()
605 Вызывает CreateGroups()
607 Вызывает Stopwatch.Update()
608 Объявляет — const double Time1 = Stopwatch.GetAccumulatedTime();
610 Вызывает SortTreeNodes()
612 Вызывает Stopwatch.Update()
613 Объявляет — const double Time2 = Stopwatch.GetAccumulatedTime();
615 Вызывает ApplyFiltering()
617 Вызывает Stopwatch.Stop()
618 Объявляет — const double TotalTime = Stopwatch.GetAccumulatedTime();
619 Если (TotalTime > 0.1)
621   Вызывает UE_LOGF(LogNetworkingProfiler, Log, "[NetStats] Tree view updated in %.3fs (%d events) --> G:%.3fs + S:%.3fs + F:%.3fs", TotalTime, NetStatsCounterNodes.Num(), Time1, Time2 - Time1, TotalTime - Time2)
```

<a id="sym-975659"></a>

## UE::Insights::NetworkingProfiler::SNetStatsCountersView::ApplyFiltering

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsCountersView.cpp, строка 628 · function

```
void UE::Insights::NetworkingProfiler::SNetStatsCountersView::ApplyFiltering()
```

AST · строки 628–701

```
630 Вызывает FilteredGroupNodes.Reset()
633 Объявляет — const int32 NumGroups = GroupNodes.Num();
634 Цикл — for (int32 GroupIndex = 0; GroupIndex < NumGroups; ++GroupIndex)
636   Объявляет — FNetStatsCounterNodePtr& GroupPtr = GroupNodes[GroupIndex];
637   Вызывает GroupPtr->ClearFilteredChildren()
638   Объявляет — const bool bIsGroupVisible = Filters->PassesAllFilters(GroupPtr);
640   Объявляет — const TArray<FBaseTreeNodePtr>& GroupChildren = GroupPtr->GetChildren();
641   Объявляет — int32 NumVisibleChildren = 0;
642   Перебор — for (const FBaseTreeNodePtr& ChildPtr : GroupChildren)
644     Объявляет — const FNetStatsCounterNodePtr& NodePtr = StaticCastSharedPtr<FNetStatsCounterNode, FBaseTreeNode>(ChildPtr);
646     Объявляет — const bool bIsChildVisible = (!bFilterOutZeroCountStatsCounters || NodePtr->GetAggregatedStats().Count > 0) && bStatsCounterTypeIsVisible[static_cast<int>(NodePtr->GetType())] && Filters->PassesAllFilters(NodePtr);
649     Если (bIsChildVisible)
652       Вызывает GroupPtr->AddFilteredChild(NodePtr)
653       Операция — NumVisibleChildren++
657   Если (bIsGroupVisible || NumVisibleChildren > 0)
660     Вызывает FilteredGroupNodes.Add(GroupPtr)
661     Вызывает GroupPtr->SetExpansion(true)
663   Иначе
665     Вызывает GroupPtr->SetExpansion(false)
670 Объявляет — const bool bNonEmptyTextFilter = !TextFilter->GetRawFilterText().IsEmpty();
671 Если (bNonEmptyTextFilter)
673   Если (!bExpansionSaved)
675     Вызывает ExpandedNodes.Empty()
676     Вызывает TreeView->GetExpandedItems(ExpandedNodes)
677     Записывает в bExpansionSaved значение true
680   Перебор — for (const FNetStatsCounterNodePtr& GroupPtr : FilteredGroupNodes)
682     Вызывает TreeView->SetItemExpansion(GroupPtr, GroupPtr->IsExpanded())
685 Иначе
687   Если (bExpansionSaved)
690     Вызывает TreeView->ClearExpandedItems()
691     Цикл — for (auto It = ExpandedNodes.CreateConstIterator(); It; ++It)
693       Вызывает TreeView->SetItemExpansion(*It, true)
695     Записывает в bExpansionSaved значение false
700 Вызывает TreeView->RequestTreeRefresh()
```

<a id="sym-975660"></a>

## UE::Insights::NetworkingProfiler::SNetStatsCountersView::HandleItemToStringArray

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsCountersView.cpp, строка 705 · function

```
void UE::Insights::NetworkingProfiler::SNetStatsCountersView::HandleItemToStringArray(const FNetStatsCounterNodePtr & FNetStatsCounterNodePtr,TArray<FString> & OutSearchStrings) const
```

AST · строки 705–708

```
707 Вызывает OutSearchStrings.Add(FNetStatsCounterNodePtr->GetName().GetPlainNameString())
```

<a id="sym-975661"></a>

## UE::Insights::NetworkingProfiler::SNetStatsCountersView::GetToggleButtonForNetStatsCounterType

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsCountersView.cpp, строка 712 · function

```
TSharedRef<SWidget> UE::Insights::NetworkingProfiler::SNetStatsCountersView::GetToggleButtonForNetStatsCounterType(const ENetStatsCounterNodeType NodeType)
```

AST · строки 712–738

```
714 Возвращает SNew(SCheckBox) .Style(FAppStyle::Get(), "ToggleButtonCheckbox") .Padding(FMargin(4.0f, 2.0f, 4.0f, 2.0f)).Padding(2.0f) .OnCheckStateChanged(this, &SNetStatsCountersView::FilterByNetStatsCounterType_OnCheckStateChanged, NodeType) .IsChecked(this, &SNetStatsCountersView::FilterByNetStatsCounterType_IsChecked, NodeType) .ToolTipText(NetStatsCounterNodeTypeHelper::ToDescription(NodeType)) [ SNew(SHorizontalBox) //+ SHorizontalBox::Slot() //.AutoWidth() //.VAlign(VAlign_Center) //[ // SNew(SImage) // .Image(NetStatsCounterNodeTypeHelper::GetIcon(NodeType)) //] + SHorizontalBox::Slot() .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(NetStatsCounterNodeTypeHelper::ToText(NodeType)) ] ]
```

<a id="sym-975662"></a>

## UE::Insights::NetworkingProfiler::SNetStatsCountersView::FilterOutZeroCountStatsCounters_OnCheckStateChanged

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsCountersView.cpp, строка 742 · function

```
void UE::Insights::NetworkingProfiler::SNetStatsCountersView::FilterOutZeroCountStatsCounters_OnCheckStateChanged(ECheckBoxState NewState)
```

AST · строки 742–746

```
744 Записывает в bFilterOutZeroCountStatsCounters значение (NewState == ECheckBoxState::Checked)
745 Вызывает ApplyFiltering()
```

<a id="sym-975663"></a>

## UE::Insights::NetworkingProfiler::SNetStatsCountersView::FilterOutZeroCountStatsCounters_IsChecked

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsCountersView.cpp, строка 750 · function

```
ECheckBoxState UE::Insights::NetworkingProfiler::SNetStatsCountersView::FilterOutZeroCountStatsCounters_IsChecked() const
```

Выбирает возвращаемое выражение по условию bFilterOutZeroCountStatsCounters. При истинном условии вычисляется ECheckBoxState::Checked, при ложном — ECheckBoxState::Unchecked.

AST · строки 750–753

```
752 Возвращает bFilterOutZeroCountStatsCounters ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-975664"></a>

## UE::Insights::NetworkingProfiler::SNetStatsCountersView::FilterByNetStatsCounterType_OnCheckStateChanged

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsCountersView.cpp, строка 757 · function

```
void UE::Insights::NetworkingProfiler::SNetStatsCountersView::FilterByNetStatsCounterType_OnCheckStateChanged(ECheckBoxState NewState,const ENetStatsCounterNodeType InStatType)
```

AST · строки 757–761

```
759 Записывает в bStatsCounterTypeIsVisible[static_cast<int>(InStatType)] значение (NewState == ECheckBoxState::Checked)
760 Вызывает ApplyFiltering()
```

<a id="sym-975665"></a>

## UE::Insights::NetworkingProfiler::SNetStatsCountersView::FilterByNetStatsCounterType_IsChecked

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsCountersView.cpp, строка 765 · function

```
ECheckBoxState UE::Insights::NetworkingProfiler::SNetStatsCountersView::FilterByNetStatsCounterType_IsChecked(const ENetStatsCounterNodeType InStatType) const
```

AST · строки 765–768

```
767 Возвращает bStatsCounterTypeIsVisible[static_cast<int>(InStatType)] ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-975666"></a>

## UE::Insights::NetworkingProfiler::SNetStatsCountersView::TreeView_Refresh

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsCountersView.cpp, строка 774 · function

```
void UE::Insights::NetworkingProfiler::SNetStatsCountersView::TreeView_Refresh()
```

AST · строки 774–780

```
776 Если (TreeView.IsValid())
778   Вызывает TreeView->RequestTreeRefresh()
```

<a id="sym-975667"></a>

## UE::Insights::NetworkingProfiler::SNetStatsCountersView::TreeView_OnSelectionChanged

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsCountersView.cpp, строка 784 · function

```
void UE::Insights::NetworkingProfiler::SNetStatsCountersView::TreeView_OnSelectionChanged(FNetStatsCounterNodePtr SelectedItem,ESelectInfo::Type SelectInfo)
```

AST · строки 784–786

```
785 Пустое тело функции.
```

<a id="sym-975668"></a>

## UE::Insights::NetworkingProfiler::SNetStatsCountersView::TreeView_OnGetChildren

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsCountersView.cpp, строка 790 · function

```
void UE::Insights::NetworkingProfiler::SNetStatsCountersView::TreeView_OnGetChildren(FNetStatsCounterNodePtr InParent,TArray<FNetStatsCounterNodePtr> & OutChildren)
```

AST · строки 790–798

```
792 Объявляет — const TArray<FBaseTreeNodePtr>& Children = InParent->GetFilteredChildren();
793 Вызывает OutChildren.Reset(Children.Num())
794 Перебор — for (const FBaseTreeNodePtr& Child : Children)
796   Вызывает OutChildren.Add(StaticCastSharedPtr<FNetStatsCounterNode, FBaseTreeNode>(Child))
```

<a id="sym-975669"></a>

## UE::Insights::NetworkingProfiler::SNetStatsCountersView::TreeView_OnMouseButtonDoubleClick

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsCountersView.cpp, строка 802 · function

```
void UE::Insights::NetworkingProfiler::SNetStatsCountersView::TreeView_OnMouseButtonDoubleClick(FNetStatsCounterNodePtr NetEventNodePtr)
```

AST · строки 802–809

```
804 Если (NetEventNodePtr->IsGroup())
806   Объявляет — const bool bIsGroupExpanded = TreeView->IsItemExpanded(NetEventNodePtr);
807   Вызывает TreeView->SetItemExpansion(NetEventNodePtr, !bIsGroupExpanded)
```

<a id="sym-975670"></a>

## UE::Insights::NetworkingProfiler::SNetStatsCountersView::TreeView_OnGenerateRow

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsCountersView.cpp, строка 815 · function

```
TSharedRef<ITableRow> UE::Insights::NetworkingProfiler::SNetStatsCountersView::TreeView_OnGenerateRow(FNetStatsCounterNodePtr NetStatsCounterNodePtr,const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 815–828

```
817 Объявляет — TSharedRef<ITableRow> TableRow = SNew(SNetStatsCountersTableRow, OwnerTable) .OnShouldBeEnabled(this, &SNetStatsCountersView::TableRow_ShouldBeEnabled) .OnIsColumnVisible(this, &SNetStatsCountersView::IsColumnVisible) .OnSetHoveredCell(this, &SNetStatsCountersView::TableRow_SetHoveredCell) .OnGetColumnOutlineHAlignmentDelegate(this, &SNetStatsCountersView::TableRow_GetColumnOutlineHAlignment) .HighlightText(this, &SNetStatsCountersView::TableRow_GetHighlightText) .TablePtr(Table) .NetStatsCounterNodePtr(NetStatsCounterNodePtr);
827 Возвращает TableRow
```

<a id="sym-975671"></a>

## UE::Insights::NetworkingProfiler::SNetStatsCountersView::TableRow_ShouldBeEnabled

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsCountersView.cpp, строка 832 · function

```
bool UE::Insights::NetworkingProfiler::SNetStatsCountersView::TableRow_ShouldBeEnabled(FNetStatsCounterNodePtr NodePtr) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 832–835

```
834 Возвращает true
```

<a id="sym-975672"></a>

## UE::Insights::NetworkingProfiler::SNetStatsCountersView::TableRow_SetHoveredCell

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsCountersView.cpp, строка 839 · function

```
void UE::Insights::NetworkingProfiler::SNetStatsCountersView::TableRow_SetHoveredCell(TSharedPtr<FTable> InTablePtr,TSharedPtr<FTableColumn> InColumnPtr,FNetStatsCounterNodePtr InNodePtr)
```

AST · строки 839–848

```
841 Записывает в HoveredColumnId значение InColumnPtr ? InColumnPtr->GetId() : FName()
843 Объявляет — const bool bIsAnyMenusVisible = FSlateApplication::Get().AnyMenusVisible();
844 Если (!HasMouseCapture() && !bIsAnyMenusVisible)
846   Записывает в HoveredNodePtr значение InNodePtr
```

<a id="sym-975673"></a>

## UE::Insights::NetworkingProfiler::SNetStatsCountersView::TableRow_GetColumnOutlineHAlignment

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsCountersView.cpp, строка 852 · function

```
EHorizontalAlignment UE::Insights::NetworkingProfiler::SNetStatsCountersView::TableRow_GetColumnOutlineHAlignment(const FName ColumnId) const
```

AST · строки 852–871

```
854 Объявляет — const TIndirectArray<SHeaderRow::FColumn>& Columns = TreeViewHeaderRow->GetColumns();
857 Если (Columns.Num() == 0 || Columns[0].ColumnId == ColumnId)
860   Возвращает HAlign_Left
863 Иначе
863   Если (Columns[Columns.Num() - 1].ColumnId == ColumnId)
865     Возвращает HAlign_Right
869 Возвращает HAlign_Center
```

<a id="sym-975674"></a>

## UE::Insights::NetworkingProfiler::SNetStatsCountersView::TableRow_GetHighlightText

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsCountersView.cpp, строка 875 · function

```
FText UE::Insights::NetworkingProfiler::SNetStatsCountersView::TableRow_GetHighlightText() const
```

Возвращает результат SearchBox->GetText без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 875–878

```
877 Возвращает SearchBox->GetText()
```

<a id="sym-975675"></a>

## UE::Insights::NetworkingProfiler::SNetStatsCountersView::SearchBox_OnTextChanged

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsCountersView.cpp, строка 884 · function

```
void UE::Insights::NetworkingProfiler::SNetStatsCountersView::SearchBox_OnTextChanged(const FText & InFilterText)
```

AST · строки 884–889

```
886 Вызывает TextFilter->SetRawFilterText(InFilterText)
887 Вызывает SearchBox->SetError(TextFilter->GetFilterErrorText())
888 Вызывает ApplyFiltering()
```

<a id="sym-975676"></a>

## UE::Insights::NetworkingProfiler::SNetStatsCountersView::SearchBox_IsEnabled

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsCountersView.cpp, строка 893 · function

```
bool UE::Insights::NetworkingProfiler::SNetStatsCountersView::SearchBox_IsEnabled() const
```

AST · строки 893–896

```
895 Возвращает NetStatsCounterNodes.Num() > 0
```

<a id="sym-975677"></a>

## UE::Insights::NetworkingProfiler::SNetStatsCountersView::CreateGroups

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsCountersView.cpp, строка 902 · function

```
void UE::Insights::NetworkingProfiler::SNetStatsCountersView::CreateGroups()
```

AST · строки 902–956

```
904 Если (GroupingMode == ENetStatsCounterGroupingMode::Flat)
906   Вызывает GroupNodes.Reset()
908   Объявляет — const FName GroupName(TEXT("All"));
909   Объявляет — FNetStatsCounterNodePtr GroupPtr = MakeShared<FNetStatsCounterNode>(GroupName);
910   Вызывает GroupNodes.Add(GroupPtr)
912   Перебор — for (const FNetStatsCounterNodePtr& NodePtr : NetStatsCounterNodes)
914     Вызывает GroupPtr->AddChildAndSetParent(NodePtr)
916   Вызывает TreeView->SetItemExpansion(GroupPtr, true)
919 Иначе
919   Если (GroupingMode == ENetStatsCounterGroupingMode::ByType)
921     Объявляет — TMap<ENetStatsCounterNodeType, FNetStatsCounterNodePtr> GroupNodeSet;
922     Перебор — for (const FNetStatsCounterNodePtr& NodePtr : NetStatsCounterNodes)
924       Объявляет — const ENetStatsCounterNodeType NodeType = NodePtr->GetType();
925       Объявляет — FNetStatsCounterNodePtr GroupPtr = GroupNodeSet.FindRef(NodeType);
926       Если (!GroupPtr)
928         Объявляет — const FName GroupName = *NetStatsCounterNodeTypeHelper::ToText(NodeType).ToString();
929         Записывает в GroupPtr значение GroupNodeSet.Add(NodeType, MakeShared<FNetStatsCounterNode>(GroupName))
931       Вызывает GroupPtr->AddChildAndSetParent(NodePtr)
932       Вызывает TreeView->SetItemExpansion(GroupPtr, true)
934     Вызывает GroupNodeSet.KeySort([](const ENetStatsCounterNodeType& A, const ENetStatsCounterNodeType& B) { return A < B; })
935     Вызывает GroupNodeSet.GenerateValueArray(GroupNodes)
938   Иначе
938     Если (GroupingMode == ENetStatsCounterGroupingMode::ByName)
940       Объявляет — TMap<TCHAR, FNetStatsCounterNodePtr> GroupNodeSet;
941       Перебор — for (const FNetStatsCounterNodePtr& NodePtr : NetStatsCounterNodes)
943         Объявляет — FString FirstLetterStr(NodePtr->GetName().GetPlainNameString().Left(1).ToUpper());
944         Объявляет — const TCHAR FirstLetter = FirstLetterStr[0];
945         Объявляет — FNetStatsCounterNodePtr GroupPtr = GroupNodeSet.FindRef(FirstLetter);
946         Если (!GroupPtr)
948           Объявляет — const FName GroupName(FirstLetterStr);
949           Записывает в GroupPtr значение GroupNodeSet.Add(FirstLetter, MakeShared<FNetStatsCounterNode>(GroupName))
951         Вызывает GroupPtr->AddChildAndSetParent(NodePtr)
953       Вызывает GroupNodeSet.KeySort([](const TCHAR& A, const TCHAR& B) { return A < B; })
954       Вызывает GroupNodeSet.GenerateValueArray(GroupNodes)
```

<a id="sym-975678"></a>

## UE::Insights::NetworkingProfiler::SNetStatsCountersView::CreateGroups::__anonb08dcecb0102

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsCountersView.cpp, строка 934 · function

```
UE::Insights::NetworkingProfiler::SNetStatsCountersView::CreateGroups::__anonb08dcecb0102(const ENetStatsCounterNodeType& A, const ENetStatsCounterNodeType& B)
```

Лямбда AST · строки 934–934

```
934 Захват лямбды — []
934 Возвращает A < B
```

<a id="sym-975679"></a>

## UE::Insights::NetworkingProfiler::SNetStatsCountersView::CreateGroups::__anonb08dcecb0202

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsCountersView.cpp, строка 953 · function

```
UE::Insights::NetworkingProfiler::SNetStatsCountersView::CreateGroups::__anonb08dcecb0202(const TCHAR& A, const TCHAR& B)
```

Лямбда AST · строки 953–953

```
953 Захват лямбды — []
953 Возвращает A < B
```

<a id="sym-975680"></a>

## UE::Insights::NetworkingProfiler::SNetStatsCountersView::CreateGroupByOptionsSources

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsCountersView.cpp, строка 960 · function

```
void UE::Insights::NetworkingProfiler::SNetStatsCountersView::CreateGroupByOptionsSources()
```

AST · строки 960–976

```
962 Вызывает GroupByOptionsSource.Reset(3)
965 Вызывает GroupByOptionsSource.Add(MakeShared<ENetStatsCounterGroupingMode>(ENetStatsCounterGroupingMode::ByType))
966 Вызывает GroupByOptionsSource.Add(MakeShared<ENetStatsCounterGroupingMode>(ENetStatsCounterGroupingMode::Flat))
967 Вызывает GroupByOptionsSource.Add(MakeShared<ENetStatsCounterGroupingMode>(ENetStatsCounterGroupingMode::ByName))
969 Объявляет — ENetStatsCounterGroupingModePtr* GroupingModePtrPtr = GroupByOptionsSource.FindByPredicate([&](const ENetStatsCounterGroupingModePtr InGroupingModePtr) { return *InGroupingModePtr == GroupingMode; });
970 Если (GroupingModePtrPtr != nullptr)
972   Вызывает GroupByComboBox->SetSelectedItem(*GroupingModePtrPtr)
975 Вызывает GroupByComboBox->RefreshOptions()
```

<a id="sym-975681"></a>

## UE::Insights::NetworkingProfiler::SNetStatsCountersView::CreateGroupByOptionsSources::__anonb08dcecb0302

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsCountersView.cpp, строка 969 · function

```
UE::Insights::NetworkingProfiler::SNetStatsCountersView::CreateGroupByOptionsSources::__anonb08dcecb0302(const ENetStatsCounterGroupingModePtr InGroupingModePtr)
```

Лямбда AST · строки 969–969

```
969 Захват лямбды — [&]
969 Возвращает *InGroupingModePtr == GroupingMode
```

<a id="sym-975682"></a>

## UE::Insights::NetworkingProfiler::SNetStatsCountersView::GroupBy_OnSelectionChanged

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsCountersView.cpp, строка 980 · function

```
void UE::Insights::NetworkingProfiler::SNetStatsCountersView::GroupBy_OnSelectionChanged(TSharedPtr<ENetStatsCounterGroupingMode> NewGroupingMode,ESelectInfo::Type SelectInfo)
```

AST · строки 980–990

```
982 Если (SelectInfo != ESelectInfo::Direct)
984   Записывает в GroupingMode значение *NewGroupingMode
986   Вызывает CreateGroups()
987   Вызывает SortTreeNodes()
988   Вызывает ApplyFiltering()
```

<a id="sym-975683"></a>

## UE::Insights::NetworkingProfiler::SNetStatsCountersView::GroupBy_OnGenerateWidget

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsCountersView.cpp, строка 994 · function

```
TSharedRef<SWidget> UE::Insights::NetworkingProfiler::SNetStatsCountersView::GroupBy_OnGenerateWidget(TSharedPtr<ENetStatsCounterGroupingMode> InGroupingMode) const
```

AST · строки 994–999

```
996 Возвращает SNew(STextBlock) .Text(NetStatsCounterNodeGroupingHelper::ToText(*InGroupingMode)) .ToolTipText(NetStatsCounterNodeGroupingHelper::ToDescription(*InGroupingMode))
```

<a id="sym-975684"></a>

## UE::Insights::NetworkingProfiler::SNetStatsCountersView::GroupBy_GetSelectedText

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsCountersView.cpp, строка 1003 · function

```
FText UE::Insights::NetworkingProfiler::SNetStatsCountersView::GroupBy_GetSelectedText() const
```

Возвращает результат NetStatsCounterNodeGroupingHelper::ToText с аргументами GroupingMode. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1003–1006

```
1005 Возвращает NetStatsCounterNodeGroupingHelper::ToText(GroupingMode)
```

<a id="sym-975685"></a>

## UE::Insights::NetworkingProfiler::SNetStatsCountersView::GroupBy_GetSelectedTooltipText

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsCountersView.cpp, строка 1010 · function

```
FText UE::Insights::NetworkingProfiler::SNetStatsCountersView::GroupBy_GetSelectedTooltipText() const
```

Возвращает результат NetStatsCounterNodeGroupingHelper::ToDescription с аргументами GroupingMode. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1010–1013

```
1012 Возвращает NetStatsCounterNodeGroupingHelper::ToDescription(GroupingMode)
```

<a id="sym-975686"></a>

## UE::Insights::NetworkingProfiler::SNetStatsCountersView::GetDefaultColumnBeingSorted

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsCountersView.cpp, строка 1019 · function

```
const FName UE::Insights::NetworkingProfiler::SNetStatsCountersView::GetDefaultColumnBeingSorted()
```

AST · строки 1019–1022

```
1021 Возвращает FNetStatsCountersViewColumns::SumColumnID
```

<a id="sym-975687"></a>

## UE::Insights::NetworkingProfiler::SNetStatsCountersView::GetDefaultColumnSortMode

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsCountersView.cpp, строка 1026 · function

```
const EColumnSortMode::Type UE::Insights::NetworkingProfiler::SNetStatsCountersView::GetDefaultColumnSortMode()
```

AST · строки 1026–1029

```
1028 Возвращает EColumnSortMode::Descending
```

<a id="sym-975688"></a>

## UE::Insights::NetworkingProfiler::SNetStatsCountersView::CreateSortings

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsCountersView.cpp, строка 1033 · function

```
void UE::Insights::NetworkingProfiler::SNetStatsCountersView::CreateSortings()
```

AST · строки 1033–1051

```
1035 Вызывает AvailableSorters.Reset()
1036 Записывает в CurrentSorter значение nullptr
1038 Перебор — for (const TSharedRef<FTableColumn>& ColumnRef : Table->GetColumns())
1040   Если (ColumnRef->CanBeSorted())
1042     Объявляет — TSharedPtr<ITableCellValueSorter> SorterPtr = ColumnRef->GetValueSorter();
1043     Если (ensure(SorterPtr.IsValid()))
1045       Вызывает AvailableSorters.Add(SorterPtr)
1050 Вызывает UpdateCurrentSortingByColumn()
```

<a id="sym-975689"></a>

## UE::Insights::NetworkingProfiler::SNetStatsCountersView::UpdateCurrentSortingByColumn

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsCountersView.cpp, строка 1055 · function

```
void UE::Insights::NetworkingProfiler::SNetStatsCountersView::UpdateCurrentSortingByColumn()
```

AST · строки 1055–1059

```
1057 Объявляет — TSharedPtr<FTableColumn> ColumnPtr = Table->FindColumn(ColumnBeingSorted);
1058 Записывает в CurrentSorter значение ColumnPtr.IsValid() ? ColumnPtr->GetValueSorter() : nullptr
```

<a id="sym-975690"></a>

## UE::Insights::NetworkingProfiler::SNetStatsCountersView::SortTreeNodes

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsCountersView.cpp, строка 1063 · function

```
void UE::Insights::NetworkingProfiler::SNetStatsCountersView::SortTreeNodes()
```

AST · строки 1063–1072

```
1065 Если (CurrentSorter.IsValid())
1067   Перебор — for (FNetStatsCounterNodePtr& Root : GroupNodes)
1069     Вызывает SortTreeNodesRec(*Root, *CurrentSorter)
```

<a id="sym-975691"></a>

## UE::Insights::NetworkingProfiler::SNetStatsCountersView::SortTreeNodesRec

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsCountersView.cpp, строка 1076 · function

```
void UE::Insights::NetworkingProfiler::SNetStatsCountersView::SortTreeNodesRec(FNetStatsCounterNode & Node,const ITableCellValueSorter & Sorter)
```

AST · строки 1076–1088

```
1078 Объявляет — ESortMode SortMode = (ColumnSortMode == EColumnSortMode::Type::Descending) ? ESortMode::Descending : ESortMode::Ascending;
1079 Вызывает Node.SortChildren(Sorter, SortMode)
1081 Перебор — for (FBaseTreeNodePtr ChildPtr : Node.GetChildren())
1083   Если (ChildPtr->GetChildrenCount() > 0)
1085     Вызывает SortTreeNodesRec(*StaticCastSharedPtr<FNetStatsCounterNode>(ChildPtr), Sorter)
```

<a id="sym-975692"></a>

## UE::Insights::NetworkingProfiler::SNetStatsCountersView::GetSortModeForColumn

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsCountersView.cpp, строка 1092 · function

```
EColumnSortMode::Type UE::Insights::NetworkingProfiler::SNetStatsCountersView::GetSortModeForColumn(const FName ColumnId) const
```

AST · строки 1092–1100

```
1094 Если (ColumnBeingSorted != ColumnId)
1096   Возвращает EColumnSortMode::None
1099 Возвращает ColumnSortMode
```

<a id="sym-975693"></a>

## UE::Insights::NetworkingProfiler::SNetStatsCountersView::SetSortModeForColumn

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsCountersView.cpp, строка 1104 · function

```
void UE::Insights::NetworkingProfiler::SNetStatsCountersView::SetSortModeForColumn(const FName & ColumnId,const EColumnSortMode::Type SortMode)
```

AST · строки 1104–1112

```
1106 Записывает в ColumnBeingSorted значение ColumnId
1107 Записывает в ColumnSortMode значение SortMode
1108 Вызывает UpdateCurrentSortingByColumn()
1110 Вызывает SortTreeNodes()
1111 Вызывает ApplyFiltering()
```

<a id="sym-975694"></a>

## UE::Insights::NetworkingProfiler::SNetStatsCountersView::OnSortModeChanged

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsCountersView.cpp, строка 1116 · function

```
void UE::Insights::NetworkingProfiler::SNetStatsCountersView::OnSortModeChanged(const EColumnSortPriority::Type SortPriority,const FName & ColumnId,const EColumnSortMode::Type SortMode)
```

AST · строки 1116–1120

```
1118 Вызывает SetSortModeForColumn(ColumnId, SortMode)
1119 Вызывает TreeView_Refresh()
```

<a id="sym-975695"></a>

## UE::Insights::NetworkingProfiler::SNetStatsCountersView::HeaderMenu_SortMode_IsChecked

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsCountersView.cpp, строка 1126 · function

```
bool UE::Insights::NetworkingProfiler::SNetStatsCountersView::HeaderMenu_SortMode_IsChecked(const FName ColumnId,const EColumnSortMode::Type InSortMode)
```

AST · строки 1126–1129

```
1128 Возвращает ColumnBeingSorted == ColumnId && ColumnSortMode == InSortMode
```

<a id="sym-975696"></a>

## UE::Insights::NetworkingProfiler::SNetStatsCountersView::HeaderMenu_SortMode_CanExecute

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsCountersView.cpp, строка 1133 · function

```
bool UE::Insights::NetworkingProfiler::SNetStatsCountersView::HeaderMenu_SortMode_CanExecute(const FName ColumnId,const EColumnSortMode::Type InSortMode) const
```

AST · строки 1133–1137

```
1135 Объявляет — const FTableColumn& Column = *Table->FindColumnChecked(ColumnId);
1136 Возвращает Column.CanBeSorted()
```

<a id="sym-975697"></a>

## UE::Insights::NetworkingProfiler::SNetStatsCountersView::HeaderMenu_SortMode_Execute

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsCountersView.cpp, строка 1141 · function

```
void UE::Insights::NetworkingProfiler::SNetStatsCountersView::HeaderMenu_SortMode_Execute(const FName ColumnId,const EColumnSortMode::Type InSortMode)
```

AST · строки 1141–1145

```
1143 Вызывает SetSortModeForColumn(ColumnId, InSortMode)
1144 Вызывает TreeView_Refresh()
```

<a id="sym-975698"></a>

## UE::Insights::NetworkingProfiler::SNetStatsCountersView::ContextMenu_SortMode_IsChecked

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsCountersView.cpp, строка 1151 · function

```
bool UE::Insights::NetworkingProfiler::SNetStatsCountersView::ContextMenu_SortMode_IsChecked(const EColumnSortMode::Type InSortMode)
```

Результат определяет оператор == для левого операнда ColumnSortMode и правого операнда InSortMode.

AST · строки 1151–1154

```
1153 Возвращает ColumnSortMode == InSortMode
```

<a id="sym-975699"></a>

## UE::Insights::NetworkingProfiler::SNetStatsCountersView::ContextMenu_SortMode_CanExecute

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsCountersView.cpp, строка 1158 · function

```
bool UE::Insights::NetworkingProfiler::SNetStatsCountersView::ContextMenu_SortMode_CanExecute(const EColumnSortMode::Type InSortMode) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 1158–1161

```
1160 Возвращает true
```

<a id="sym-975700"></a>

## UE::Insights::NetworkingProfiler::SNetStatsCountersView::ContextMenu_SortMode_Execute

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsCountersView.cpp, строка 1165 · function

```
void UE::Insights::NetworkingProfiler::SNetStatsCountersView::ContextMenu_SortMode_Execute(const EColumnSortMode::Type InSortMode)
```

AST · строки 1165–1169

```
1167 Вызывает SetSortModeForColumn(ColumnBeingSorted, InSortMode)
1168 Вызывает TreeView_Refresh()
```

<a id="sym-975701"></a>

## UE::Insights::NetworkingProfiler::SNetStatsCountersView::ContextMenu_SortByColumn_IsChecked

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsCountersView.cpp, строка 1175 · function

```
bool UE::Insights::NetworkingProfiler::SNetStatsCountersView::ContextMenu_SortByColumn_IsChecked(const FName ColumnId)
```

Результат определяет оператор == для левого операнда ColumnId и правого операнда ColumnBeingSorted.

AST · строки 1175–1178

```
1177 Возвращает ColumnId == ColumnBeingSorted
```

<a id="sym-975702"></a>

## UE::Insights::NetworkingProfiler::SNetStatsCountersView::ContextMenu_SortByColumn_CanExecute

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsCountersView.cpp, строка 1182 · function

```
bool UE::Insights::NetworkingProfiler::SNetStatsCountersView::ContextMenu_SortByColumn_CanExecute(const FName ColumnId) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 1182–1185

```
1184 Возвращает true
```

<a id="sym-975703"></a>

## UE::Insights::NetworkingProfiler::SNetStatsCountersView::ContextMenu_SortByColumn_Execute

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsCountersView.cpp, строка 1189 · function

```
void UE::Insights::NetworkingProfiler::SNetStatsCountersView::ContextMenu_SortByColumn_Execute(const FName ColumnId)
```

AST · строки 1189–1193

```
1191 Вызывает SetSortModeForColumn(ColumnId, EColumnSortMode::Descending)
1192 Вызывает TreeView_Refresh()
```

<a id="sym-975704"></a>

## UE::Insights::NetworkingProfiler::SNetStatsCountersView::CanShowColumn

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsCountersView.cpp, строка 1199 · function

```
bool UE::Insights::NetworkingProfiler::SNetStatsCountersView::CanShowColumn(const FName ColumnId) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 1199–1202

```
1201 Возвращает true
```

<a id="sym-975705"></a>

## UE::Insights::NetworkingProfiler::SNetStatsCountersView::ShowColumn

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsCountersView.cpp, строка 1206 · function

```
void UE::Insights::NetworkingProfiler::SNetStatsCountersView::ShowColumn(const FName ColumnId)
```

AST · строки 1206–1255

```
1208 Объявляет — FTableColumn& Column = *Table->FindColumnChecked(ColumnId);
1209 Вызывает Column.Show()
1211 Объявляет — SHeaderRow::FColumn::FArguments ColumnArgs;
1212 Операция — ColumnArgs .ColumnId(Column.GetId()) .DefaultLabel(Column.GetShortName()) .ToolTip(SNetStatsCountersViewTooltip::GetColumnTooltip(Column)) .HAlignHeader(Column.GetHorizontalAlignment()) .VAlignHeader(VAlign_Center) .HeaderContentPadding(FMargin(2.0f)) .HAlignCell(HAlign_Fill) .VAlignCell(VAlign_Fill) .SortMode(this, &SNetStatsCountersView::GetSortModeForColumn, Column.GetId()) .OnSort(this, &SNetStatsCountersView::OnSortModeChanged) .FillWidth(Column.GetInitialWidth()) //.FixedWidth(Column.IsFixedWidth() ? Column.GetInitialWidth() : TOptional<float>()) .HeaderContent() [ SNew(SBox) .HeightOverride(24.0f) .Padding(FMargin(0.0f)) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(this, &SNetStatsCountersView::GetColumnHeaderText, Column.GetId()) ] ] .MenuContent() [ TreeViewHeaderRow_GenerateColumnMenu(Column) ]
1241 Объявляет — int32 ColumnIndex = 0;
1242 Объявляет — const int32 NewColumnPosition = Table->GetColumnPositionIndex(ColumnId);
1243 Объявляет — const int32 NumColumns = TreeViewHeaderRow->GetColumns().Num();
1244 Цикл — for (; ColumnIndex < NumColumns; ColumnIndex++)
1246   Объявляет — const SHeaderRow::FColumn& CurrentColumn = TreeViewHeaderRow->GetColumns()[ColumnIndex];
1247   Объявляет — const int32 CurrentColumnPosition = Table->GetColumnPositionIndex(CurrentColumn.ColumnId);
1248   Если (NewColumnPosition < CurrentColumnPosition)
1250     Выходит из ближайшего цикла или switch — break;
1254 Вызывает TreeViewHeaderRow->InsertColumn(ColumnArgs, ColumnIndex)
```

<a id="sym-975706"></a>

## UE::Insights::NetworkingProfiler::SNetStatsCountersView::CanHideColumn

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsCountersView.cpp, строка 1261 · function

```
bool UE::Insights::NetworkingProfiler::SNetStatsCountersView::CanHideColumn(const FName ColumnId) const
```

AST · строки 1261–1265

```
1263 Объявляет — const FTableColumn& Column = *Table->FindColumnChecked(ColumnId);
1264 Возвращает Column.CanBeHidden()
```

<a id="sym-975707"></a>

## UE::Insights::NetworkingProfiler::SNetStatsCountersView::HideColumn

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsCountersView.cpp, строка 1269 · function

```
void UE::Insights::NetworkingProfiler::SNetStatsCountersView::HideColumn(const FName ColumnId)
```

AST · строки 1269–1275

```
1271 Объявляет — FTableColumn& Column = *Table->FindColumnChecked(ColumnId);
1272 Вызывает Column.Hide()
1274 Вызывает TreeViewHeaderRow->RemoveColumn(ColumnId)
```

<a id="sym-975708"></a>

## UE::Insights::NetworkingProfiler::SNetStatsCountersView::IsColumnVisible

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsCountersView.cpp, строка 1281 · function

```
bool UE::Insights::NetworkingProfiler::SNetStatsCountersView::IsColumnVisible(const FName ColumnId) const
```

AST · строки 1281–1285

```
1283 Объявляет — const FTableColumn& Column = *Table->FindColumnChecked(ColumnId);
1284 Возвращает Column.IsVisible()
```

<a id="sym-975709"></a>

## UE::Insights::NetworkingProfiler::SNetStatsCountersView::CanToggleColumnVisibility

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsCountersView.cpp, строка 1289 · function

```
bool UE::Insights::NetworkingProfiler::SNetStatsCountersView::CanToggleColumnVisibility(const FName ColumnId) const
```

AST · строки 1289–1293

```
1291 Объявляет — const FTableColumn& Column = *Table->FindColumnChecked(ColumnId);
1292 Возвращает !Column.IsVisible() || Column.CanBeHidden()
```

<a id="sym-975710"></a>

## UE::Insights::NetworkingProfiler::SNetStatsCountersView::ToggleColumnVisibility

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsCountersView.cpp, строка 1297 · function

```
void UE::Insights::NetworkingProfiler::SNetStatsCountersView::ToggleColumnVisibility(const FName ColumnId)
```

AST · строки 1297–1308

```
1299 Объявляет — const FTableColumn& Column = *Table->FindColumnChecked(ColumnId);
1300 Если (Column.IsVisible())
1302   Вызывает HideColumn(ColumnId)
1304 Иначе
1306   Вызывает ShowColumn(ColumnId)
```

<a id="sym-975711"></a>

## UE::Insights::NetworkingProfiler::SNetStatsCountersView::ContextMenu_ShowAllColumns_CanExecute

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsCountersView.cpp, строка 1314 · function

```
bool UE::Insights::NetworkingProfiler::SNetStatsCountersView::ContextMenu_ShowAllColumns_CanExecute() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 1314–1317

```
1316 Возвращает true
```

<a id="sym-975712"></a>

## UE::Insights::NetworkingProfiler::SNetStatsCountersView::ContextMenu_ShowAllColumns_Execute

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsCountersView.cpp, строка 1321 · function

```
void UE::Insights::NetworkingProfiler::SNetStatsCountersView::ContextMenu_ShowAllColumns_Execute()
```

AST · строки 1321–1336

```
1323 Записывает в ColumnBeingSorted значение GetDefaultColumnBeingSorted()
1324 Записывает в ColumnSortMode значение GetDefaultColumnSortMode()
1325 Вызывает UpdateCurrentSortingByColumn()
1327 Перебор — for (const TSharedRef<FTableColumn>& ColumnRef : Table->GetColumns())
1329   Объявляет — const FTableColumn& Column = *ColumnRef;
1331   Если (!Column.IsVisible())
1333     Вызывает ShowColumn(Column.GetId())
```

<a id="sym-975713"></a>

## UE::Insights::NetworkingProfiler::SNetStatsCountersView::ContextMenu_ResetColumns_CanExecute

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsCountersView.cpp, строка 1342 · function

```
bool UE::Insights::NetworkingProfiler::SNetStatsCountersView::ContextMenu_ResetColumns_CanExecute() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 1342–1345

```
1344 Возвращает true
```

<a id="sym-975714"></a>

## UE::Insights::NetworkingProfiler::SNetStatsCountersView::ContextMenu_ResetColumns_Execute

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsCountersView.cpp, строка 1349 · function

```
void UE::Insights::NetworkingProfiler::SNetStatsCountersView::ContextMenu_ResetColumns_Execute()
```

AST · строки 1349–1368

```
1351 Записывает в ColumnBeingSorted значение GetDefaultColumnBeingSorted()
1352 Записывает в ColumnSortMode значение GetDefaultColumnSortMode()
1353 Вызывает UpdateCurrentSortingByColumn()
1355 Перебор — for (const TSharedRef<FTableColumn>& ColumnRef : Table->GetColumns())
1357   Объявляет — const FTableColumn& Column = *ColumnRef;
1359   Если (Column.ShouldBeVisible() && !Column.IsVisible())
1361     Вызывает ShowColumn(Column.GetId())
1363   Иначе
1363     Если (!Column.ShouldBeVisible() && Column.IsVisible())
1365       Вызывает HideColumn(Column.GetId())
```

<a id="sym-975715"></a>

## UE::Insights::NetworkingProfiler::SNetStatsCountersView::Reset

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsCountersView.cpp, строка 1372 · function

```
void UE::Insights::NetworkingProfiler::SNetStatsCountersView::Reset()
```

AST · строки 1372–1382

```
1374 Записывает в GameInstanceIndex значение 0
1375 Записывает в ConnectionIndex значение 0
1376 Записывает в ConnectionMode значение TraceServices::ENetProfilerConnectionMode::Outgoing
1378 Записывает в StatsPacketStartIndex значение 0
1379 Записывает в StatsPacketEndIndex значение 0
1381 Вызывает RebuildTree(true)
```

<a id="sym-975716"></a>

## UE::Insights::NetworkingProfiler::SNetStatsCountersView::Tick

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsCountersView.cpp, строка 1386 · function

```
void UE::Insights::NetworkingProfiler::SNetStatsCountersView::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 1386–1397

```
1389 Объявляет — const uint64 Time = FPlatformTime::Cycles64();
1390 Если (Time > NextTimestamp)
1392   Вызывает RebuildTree(false)
1394   Объявляет — const uint64 WaitTime = static_cast<uint64>(0.5 / FPlatformTime::GetSecondsPerCycle64());
1395   Записывает в NextTimestamp значение Time + WaitTime
```

<a id="sym-975717"></a>

## UE::Insights::NetworkingProfiler::SNetStatsCountersView::RebuildTree

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsCountersView.cpp, строка 1401 · function

```
void UE::Insights::NetworkingProfiler::SNetStatsCountersView::RebuildTree(bool bResync)
```

AST · строки 1401–1482

```
1403 Объявляет — FStopwatch SyncStopwatch;
1404 Объявляет — FStopwatch Stopwatch;
1405 Вызывает Stopwatch.Start()
1407 Если (bResync)
1409   Вызывает NetStatsCounterNodes.Empty()
1412 Объявляет — const uint32 PreviousNodeCount = NetStatsCounterNodes.Num();
1414 Вызывает SyncStopwatch.Start()
1415 Если (Session.IsValid())
1417   Объявляет — TraceServices::FAnalysisSessionReadScope SessionReadScope(*Session.Get());
1418   Объявляет — const TraceServices::INetProfilerProvider* NetProfilerProvider = TraceServices::ReadNetProfilerProvider(*Session.Get());
1419   Если (NetProfilerProvider)
1421     Вызывает NetProfilerProvider->ReadNetStatsCounterTypes([this, &bResync, NetProfilerProvider](const TraceServices::FNetProfilerStatsCounterType* NetStatsCounterTypes, uint64 InNetStatsCounterTypeCount) { const uint32 NetStatsCounterTypeCount = static_cast<uint32>(InNetStatsCounterTypeCount); if (NetStatsCounterTypeCount != NetStatsCounterNodes.Num()) { NetStatsCounterNodes.Empty(NetStatsCounterTypeCount); for (uint32 Index = 0; Index < NetStatsCounterTypeCount; ++Index) { const TraceServices::FNetProfilerStatsCounterType& NetStatsCounterType = NetStatsCounterTypes[Index]; ensure(NetStatsCounterType.StatsCounterTypeIndex == Index); const TCHAR* NamePtr = nullptr; NetProfilerProvider->ReadName(NetStatsCounterType.NameIndex, [&NamePtr](const TraceServices::FNetProfilerName& InName) { NamePtr = InName.Name; }); const FName Name(NamePtr); FNetStatsCounterNodePtr NetEventNodePtr = MakeShared<FNetStatsCounterNode>(NetStatsCounterType.StatsCounterTypeIndex, Name, NetStatsCounterType.Type); NetStatsCounterNodes.Add(NetEventNodePtr); } } })
1444 Вызывает SyncStopwatch.Stop()
1446 Если (bResync || NetStatsCounterNodes.Num() != PreviousNodeCount)
1448   Вызывает UpdateTree()
1449   Вызывает UpdateStatsInternal()
1452   Объявляет — TArray<FNetStatsCounterNodePtr> SelectedItems;
1453   Вызывает TreeView->GetSelectedItems(SelectedItems)
1455   Вызывает TreeView->RebuildList()
1458   Если (SelectedItems.Num() > 0)
1460     Вызывает TreeView->ClearSelection()
1461     Перебор — for (FNetStatsCounterNodePtr& NodePtr : SelectedItems)
1463       Записывает в NodePtr значение GetNetStatsCounterNode(NodePtr->GetCounterTypeIndex())
1465     Вызывает SelectedItems.RemoveAll([](const FNetStatsCounterNodePtr& NodePtr) { return !NodePtr.IsValid(); })
1466     Если (SelectedItems.Num() > 0)
1468       Вызывает TreeView->SetItemSelection(SelectedItems, true)
1469       Вызывает TreeView->RequestScrollIntoView(SelectedItems.Last())
1474 Вызывает Stopwatch.Stop()
1475 Объявляет — const double TotalTime = Stopwatch.GetAccumulatedTime();
1476 Если (TotalTime > 0.01)
1478   Объявляет — const double SyncTime = SyncStopwatch.GetAccumulatedTime();
1479   Вызывает UE_LOGF(LogNetworkingProfiler, Log, "[NetStatsCounters] Tree view rebuilt in %.4fs (%.4fs + %.4fs) --> %d net stats counters (%d added)", TotalTime, SyncTime, TotalTime - SyncTime, NetStatsCounterNodes.Num(), NetStatsCounterNodes.Num() - PreviousNodeCount)
```

<a id="sym-975718"></a>

## UE::Insights::NetworkingProfiler::SNetStatsCountersView::RebuildTree::__anonb08dcecb0402

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsCountersView.cpp, строка 1422 · function

```
UE::Insights::NetworkingProfiler::SNetStatsCountersView::RebuildTree::__anonb08dcecb0402(const TraceServices::FNetProfilerStatsCounterType* NetStatsCounterTypes, uint64 InNetStatsCounterTypeCount)
```

Лямбда AST · строки 1422–1441

```
1421 Захват лямбды — [this, &bResync, NetProfilerProvider]
1423 Объявляет — const uint32 NetStatsCounterTypeCount = static_cast<uint32>(InNetStatsCounterTypeCount);
1424 Если (NetStatsCounterTypeCount != NetStatsCounterNodes.Num())
1426   Вызывает NetStatsCounterNodes.Empty(NetStatsCounterTypeCount)
1427   Цикл — for (uint32 Index = 0; Index < NetStatsCounterTypeCount; ++Index)
1429     Объявляет — const TraceServices::FNetProfilerStatsCounterType& NetStatsCounterType = NetStatsCounterTypes[Index];
1430     Вызывает ensure(NetStatsCounterType.StatsCounterTypeIndex == Index)
1431     Объявляет — const TCHAR* NamePtr = nullptr;
1432     Вызывает NetProfilerProvider->ReadName(NetStatsCounterType.NameIndex, [&NamePtr](const TraceServices::FNetProfilerName& InName) { NamePtr = InName.Name; })
1436     Объявляет — const FName Name(NamePtr);
1437     Объявляет — FNetStatsCounterNodePtr NetEventNodePtr = MakeShared<FNetStatsCounterNode>(NetStatsCounterType.StatsCounterTypeIndex, Name, NetStatsCounterType.Type);
1438     Вызывает NetStatsCounterNodes.Add(NetEventNodePtr)
```

<a id="sym-975719"></a>

## UE::Insights::NetworkingProfiler::SNetStatsCountersView::RebuildTree::__anonb08dcecb0402::__anonb08dcecb0502

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsCountersView.cpp, строка 1433 · function

```
UE::Insights::NetworkingProfiler::SNetStatsCountersView::RebuildTree::__anonb08dcecb0402::__anonb08dcecb0502(const TraceServices::FNetProfilerName& InName)
```

Лямбда AST · строки 1433–1435

```
1432 Захват лямбды — [&NamePtr]
1434 Записывает в NamePtr значение InName.Name
```

<a id="sym-975720"></a>

## UE::Insights::NetworkingProfiler::SNetStatsCountersView::RebuildTree::__anonb08dcecb0602

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsCountersView.cpp, строка 1465 · function

```
UE::Insights::NetworkingProfiler::SNetStatsCountersView::RebuildTree::__anonb08dcecb0602(const FNetStatsCounterNodePtr& NodePtr)
```

Лямбда AST · строки 1465–1465

```
1465 Захват лямбды — []
1465 Возвращает !NodePtr.IsValid()
```

<a id="sym-975721"></a>

## UE::Insights::NetworkingProfiler::SNetStatsCountersView::ResetStats

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsCountersView.cpp, строка 1486 · function

```
void UE::Insights::NetworkingProfiler::SNetStatsCountersView::ResetStats()
```

AST · строки 1486–1496

```
1488 Записывает в GameInstanceIndex значение 0
1489 Записывает в ConnectionIndex значение 0
1490 Записывает в ConnectionMode значение TraceServices::ENetProfilerConnectionMode::Outgoing
1492 Записывает в StatsPacketStartIndex значение 0
1493 Записывает в StatsPacketEndIndex значение 0
1495 Вызывает UpdateStatsInternal()
```

<a id="sym-975722"></a>

## UE::Insights::NetworkingProfiler::SNetStatsCountersView::UpdateStats

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsCountersView.cpp, строка 1500 · function

```
void UE::Insights::NetworkingProfiler::SNetStatsCountersView::UpdateStats(uint32 InGameInstanceIndex,uint32 InConnectionIndex,TraceServices::ENetProfilerConnectionMode InConnectionMode,uint32 InStatsPacketStartIndex,uint32 InStatsPacketEndIndex)
```

AST · строки 1500–1510

```
1502 Записывает в GameInstanceIndex значение InGameInstanceIndex
1503 Записывает в ConnectionIndex значение InConnectionIndex
1504 Записывает в ConnectionMode значение InConnectionMode
1506 Записывает в StatsPacketStartIndex значение InStatsPacketStartIndex
1507 Записывает в StatsPacketEndIndex значение InStatsPacketEndIndex
1509 Вызывает UpdateStatsInternal()
```

<a id="sym-975723"></a>

## UE::Insights::NetworkingProfiler::SNetStatsCountersView::UpdateStatsInternal

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsCountersView.cpp, строка 1514 · function

```
void UE::Insights::NetworkingProfiler::SNetStatsCountersView::UpdateStatsInternal()
```

AST · строки 1514–1583

```
1516 Если (StatsPacketStartIndex >= StatsPacketEndIndex)
1519   Завершает вызов без значения
1522 Объявляет — FStopwatch AggregationStopwatch;
1523 Объявляет — FStopwatch Stopwatch;
1524 Вызывает Stopwatch.Start()
1526 Перебор — for (const FNetStatsCounterNodePtr& NetEventNodePtr : NetStatsCounterNodes)
1528   Вызывает NetEventNodePtr->ResetAggregatedStats()
1531 Если (Session.IsValid())
1533   Объявляет — TUniquePtr<TraceServices::ITable<TraceServices::FNetProfilerAggregatedStatsCounterStats>> AggregationResultTable;
1535   Вызывает AggregationStopwatch.Start()
1537   Объявляет — TraceServices::FAnalysisSessionReadScope SessionReadScope(*Session.Get());
1538   Объявляет — const TraceServices::INetProfilerProvider* NetProfilerProvider = TraceServices::ReadNetProfilerProvider(*Session.Get());
1539   Если (NetProfilerProvider)
1542     Вызывает AggregationResultTable.Reset(NetProfilerProvider->CreateStatsCountersAggregation(ConnectionIndex, ConnectionMode, StatsPacketStartIndex, StatsPacketEndIndex - 1))
1545   Вызывает AggregationStopwatch.Stop()
1547   Если (AggregationResultTable.IsValid())
1549     Объявляет — TUniquePtr<TraceServices::ITableReader<TraceServices::FNetProfilerAggregatedStatsCounterStats>> TableReader(AggregationResultTable->CreateReader());
1550     Цикл с условием — while (TableReader->IsValid())
1552       Объявляет — const TraceServices::FNetProfilerAggregatedStatsCounterStats* Row = TableReader->GetCurrentRow();
1553       Объявляет — FNetStatsCounterNodePtr NetStatsCounterNodePtr = GetNetStatsCounterNode(Row->StatsCounterTypeIndex);
1554       Если (NetStatsCounterNodePtr)
1556         Вызывает NetStatsCounterNodePtr->SetAggregatedStats(*Row)
1558         Объявляет — TSharedPtr<ITableRow> TableRowPtr = TreeView->WidgetFromItem(NetStatsCounterNodePtr);
1559         Если (TableRowPtr.IsValid())
1561           Объявляет — TSharedPtr<SNetStatsCountersTableRow> RowPtr = StaticCastSharedPtr<SNetStatsCountersTableRow, ITableRow>(TableRowPtr);
1562           Вызывает RowPtr->InvalidateContent()
1565       Вызывает TableReader->NextRow()
1570 Вызывает UpdateTree()
1572 Объявляет — const TArray<FNetStatsCounterNodePtr> SelectedNodes = TreeView->GetSelectedItems();
1573 Если (SelectedNodes.Num() > 0)
1575   Вызывает TreeView->RequestScrollIntoView(SelectedNodes[0])
1578 Вызывает Stopwatch.Stop()
1579 Объявляет — const double TotalTime = Stopwatch.GetAccumulatedTime();
1580 Объявляет — const double AggregationTime = AggregationStopwatch.GetAccumulatedTime();
1581 Вызывает UE_LOGF(LogNetworkingProfiler, Log, "[NetStats] Aggregated stats updated in %.4fs (%.4fs + %.4fs)", TotalTime, AggregationTime, TotalTime - AggregationTime)
```

<a id="sym-975724"></a>

## UE::Insights::NetworkingProfiler::SNetStatsCountersView::GetNetStatsCounterNode

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsCountersView.cpp, строка 1587 · function

```
FNetStatsCounterNodePtr UE::Insights::NetworkingProfiler::SNetStatsCountersView::GetNetStatsCounterNode(uint32 EventTypeIndex) const
```

AST · строки 1587–1590

```
1589 Возвращает (EventTypeIndex < (uint32)NetStatsCounterNodes.Num()) ? NetStatsCounterNodes[EventTypeIndex] : nullptr
```

<a id="sym-975725"></a>

## UE::Insights::NetworkingProfiler::SNetStatsCountersView::SelectNetStatsCounterNode

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsCountersView.cpp, строка 1594 · function

```
void UE::Insights::NetworkingProfiler::SNetStatsCountersView::SelectNetStatsCounterNode(uint32 EventTypeIndex)
```

AST · строки 1594–1602

```
1596 Объявляет — FNetStatsCounterNodePtr NodePtr = GetNetStatsCounterNode(EventTypeIndex);
1597 Если (NodePtr)
1599   Вызывает TreeView->SetSelection(NodePtr)
1600   Вызывает TreeView->RequestScrollIntoView(NodePtr)
```

<a id="sym-975726"></a>

## UE::Insights::NetworkingProfiler::SNetStatsCountersView::SNetStatsCountersView

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsCountersView.h, строка 62 · prototype

```
UE::Insights::NetworkingProfiler::SNetStatsCountersView::SNetStatsCountersView()
```

[Разбор связанной реализации](symbols-0976.md#sym-975647)

Комментарий исходника

```
Default constructor.
```

<a id="sym-975727"></a>

## UE::Insights::NetworkingProfiler::SNetStatsCountersView::~SNetStatsCountersView

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsCountersView.h, строка 65 · prototype

```
UE::Insights::NetworkingProfiler::SNetStatsCountersView::~SNetStatsCountersView()
```

[Разбор связанной реализации](symbols-0976.md#sym-975648)

Комментарий исходника

```
Virtual destructor.
```

<a id="sym-975728"></a>

## UE::Insights::NetworkingProfiler::SNetStatsCountersView::SLATE_BEGIN_ARGS

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsCountersView.h, строка 67 · function

```
UE::Insights::NetworkingProfiler::SNetStatsCountersView::SLATE_BEGIN_ARGS(SNetStatsCountersView)
```

AST · строки 67–67

```
67 Пустое тело функции.
```

<a id="sym-975729"></a>

## UE::Insights::NetworkingProfiler::SNetStatsCountersView::SLATE_END_ARGS

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsCountersView.h, строка 68 · prototype

```
UE::Insights::NetworkingProfiler::SNetStatsCountersView::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-975730"></a>

## UE::Insights::NetworkingProfiler::SNetStatsCountersView::GetTable

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsCountersView.h, строка 76 · function

```
TSharedPtr<FTable> UE::Insights::NetworkingProfiler::SNetStatsCountersView::GetTable() const
```

AST · строки 76–76

```
76 Возвращает Table
```

<a id="sym-975731"></a>

## UE::Insights::NetworkingProfiler::SNetStatsCountersView::Tick

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsCountersView.h, строка 85 · prototype

```
void UE::Insights::NetworkingProfiler::SNetStatsCountersView::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-0976.md#sym-975716)

Комментарий исходника

```
Ticks this widget. Override in derived classes, but always call the parent implementation.

@param  AllottedGeometry - the space allotted for this widget
@param  InCurrentTime    - current absolute real time
@param  InDeltaTime      - real time passed since last tick
```

<a id="sym-975732"></a>

## UE::Insights::NetworkingProfiler::SNetStatsCountersView::Reset

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsCountersView.h, строка 87 · prototype

```
void UE::Insights::NetworkingProfiler::SNetStatsCountersView::Reset()
```

[Разбор связанной реализации](symbols-0976.md#sym-975715)

<a id="sym-975733"></a>

## UE::Insights::NetworkingProfiler::SNetStatsCountersView::RebuildTree

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsCountersView.h, строка 93 · prototype

```
void UE::Insights::NetworkingProfiler::SNetStatsCountersView::RebuildTree(bool bResync)
```

[Разбор связанной реализации](symbols-0976.md#sym-975717)

Комментарий исходника

```
Rebuilds the tree (if necessary).
@param bResync - If true, it forces a resync with list of NetStatsCounters from Analysis, even if the list did not changed since last sync.
```

<a id="sym-975734"></a>

## UE::Insights::NetworkingProfiler::SNetStatsCountersView::ResetStats

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsCountersView.h, строка 95 · prototype

```
void UE::Insights::NetworkingProfiler::SNetStatsCountersView::ResetStats()
```

[Разбор связанной реализации](symbols-0976.md#sym-975721)

<a id="sym-975735"></a>

## UE::Insights::NetworkingProfiler::SNetStatsCountersView::UpdateStats

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsCountersView.h, строка 96 · prototype

```
void UE::Insights::NetworkingProfiler::SNetStatsCountersView::UpdateStats(uint32 InGameInstanceIndex,uint32 InConnectionIndex,TraceServices::ENetProfilerConnectionMode InConnectionMode,uint32 InStatsPacketStartIndex,uint32 InStatsPacketEndIndex)
```

[Разбор связанной реализации](symbols-0976.md#sym-975722)

<a id="sym-975736"></a>

## UE::Insights::NetworkingProfiler::SNetStatsCountersView::GetNetStatsCounterNode

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsCountersView.h, строка 98 · prototype

```
FNetStatsCounterNodePtr UE::Insights::NetworkingProfiler::SNetStatsCountersView::GetNetStatsCounterNode(uint32 TypeIndex) const
```

[Разбор связанной реализации](symbols-0976.md#sym-975724)

<a id="sym-975737"></a>

## UE::Insights::NetworkingProfiler::SNetStatsCountersView::SelectNetStatsCounterNode

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsCountersView.h, строка 99 · prototype

```
void UE::Insights::NetworkingProfiler::SNetStatsCountersView::SelectNetStatsCounterNode(uint32 TypeIndex)
```

[Разбор связанной реализации](symbols-0976.md#sym-975725)

<a id="sym-975738"></a>

## UE::Insights::NetworkingProfiler::SNetStatsCountersView::UpdateTree

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsCountersView.h, строка 102 · prototype

```
void UE::Insights::NetworkingProfiler::SNetStatsCountersView::UpdateTree()
```

[Разбор связанной реализации](symbols-0976.md#sym-975658)

<a id="sym-975739"></a>

## UE::Insights::NetworkingProfiler::SNetStatsCountersView::UpdateStatsInternal

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsCountersView.h, строка 104 · prototype

```
void UE::Insights::NetworkingProfiler::SNetStatsCountersView::UpdateStatsInternal()
```

[Разбор связанной реализации](symbols-0976.md#sym-975723)

<a id="sym-975740"></a>

## UE::Insights::NetworkingProfiler::SNetStatsCountersView::InsightsManager_OnSessionChanged

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsCountersView.h, строка 107 · prototype

```
void UE::Insights::NetworkingProfiler::SNetStatsCountersView::InsightsManager_OnSessionChanged()
```

[Разбор связанной реализации](symbols-0976.md#sym-975657)

Комментарий исходника

```
Called when the analysis session has changed.
```

<a id="sym-975741"></a>

## UE::Insights::NetworkingProfiler::SNetStatsCountersView::HandleItemToStringArray

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsCountersView.h, строка 116 · prototype

```
void UE::Insights::NetworkingProfiler::SNetStatsCountersView::HandleItemToStringArray(const FNetStatsCounterNodePtr & GroupOrStatNodePtr,TArray<FString> & OutSearchStrings) const
```

[Разбор связанной реализации](symbols-0976.md#sym-975660)

Комментарий исходника

```
Populates OutSearchStrings with the strings that should be used in searching.

@param GroupOrStatNodePtr - the group and stat node to get a text description from.
@param OutSearchStrings   - an array of strings to use in searching.
```

<a id="sym-975742"></a>

## UE::Insights::NetworkingProfiler::SNetStatsCountersView::TreeView_GetMenuContent

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsCountersView.h, строка 121 · prototype

```
TSharedPtr<SWidget> UE::Insights::NetworkingProfiler::SNetStatsCountersView::TreeView_GetMenuContent()
```

Реализация для этой записи пока не установлена.

<a id="sym-975743"></a>

## UE::Insights::NetworkingProfiler::SNetStatsCountersView::TreeView_BuildSortByMenu

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsCountersView.h, строка 122 · prototype

```
void UE::Insights::NetworkingProfiler::SNetStatsCountersView::TreeView_BuildSortByMenu(FMenuBuilder & MenuBuilder)
```

[Разбор связанной реализации](symbols-0976.md#sym-975652)

<a id="sym-975744"></a>

## UE::Insights::NetworkingProfiler::SNetStatsCountersView::TreeView_BuildViewColumnMenu

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsCountersView.h, строка 123 · prototype

```
void UE::Insights::NetworkingProfiler::SNetStatsCountersView::TreeView_BuildViewColumnMenu(FMenuBuilder & MenuBuilder)
```

[Разбор связанной реализации](symbols-0976.md#sym-975653)

<a id="sym-975745"></a>

## UE::Insights::NetworkingProfiler::SNetStatsCountersView::InitializeAndShowHeaderColumns

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsCountersView.h, строка 128 · prototype

```
void UE::Insights::NetworkingProfiler::SNetStatsCountersView::InitializeAndShowHeaderColumns()
```

[Разбор связанной реализации](symbols-0976.md#sym-975654)

<a id="sym-975746"></a>

## UE::Insights::NetworkingProfiler::SNetStatsCountersView::GetColumnHeaderText

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsCountersView.h, строка 130 · prototype

```
FText UE::Insights::NetworkingProfiler::SNetStatsCountersView::GetColumnHeaderText(const FName ColumnId) const
```

[Разбор связанной реализации](symbols-0976.md#sym-975655)

<a id="sym-975747"></a>

## UE::Insights::NetworkingProfiler::SNetStatsCountersView::TreeViewHeaderRow_GenerateColumnMenu

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsCountersView.h, строка 132 · prototype

```
TSharedRef<SWidget> UE::Insights::NetworkingProfiler::SNetStatsCountersView::TreeViewHeaderRow_GenerateColumnMenu(const FTableColumn & Column)
```

[Разбор связанной реализации](symbols-0976.md#sym-975656)

<a id="sym-975748"></a>

## UE::Insights::NetworkingProfiler::SNetStatsCountersView::TreeView_Refresh

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsCountersView.h, строка 137 · prototype

```
void UE::Insights::NetworkingProfiler::SNetStatsCountersView::TreeView_Refresh()
```

[Разбор связанной реализации](symbols-0976.md#sym-975666)

<a id="sym-975749"></a>

## UE::Insights::NetworkingProfiler::SNetStatsCountersView::TreeView_OnGetChildren

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsCountersView.h, строка 144 · prototype

```
void UE::Insights::NetworkingProfiler::SNetStatsCountersView::TreeView_OnGetChildren(FNetStatsCounterNodePtr InParent,TArray<FNetStatsCounterNodePtr> & OutChildren)
```

[Разбор связанной реализации](symbols-0976.md#sym-975668)

Комментарий исходника

```
Called by STreeView to retrieves the children for the specified parent item.
@param InParent    - The parent node to retrieve the children from.
@param OutChildren - List of children for the parent node.
```

<a id="sym-975750"></a>

## UE::Insights::NetworkingProfiler::SNetStatsCountersView::TreeView_OnSelectionChanged

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsCountersView.h, строка 147 · prototype

```
void UE::Insights::NetworkingProfiler::SNetStatsCountersView::TreeView_OnSelectionChanged(FNetStatsCounterNodePtr SelectedItem,ESelectInfo::Type SelectInfo)
```

[Разбор связанной реализации](symbols-0976.md#sym-975667)

Комментарий исходника

```
Called by STreeView when selection has changed.
```

<a id="sym-975751"></a>

## UE::Insights::NetworkingProfiler::SNetStatsCountersView::TreeView_OnMouseButtonDoubleClick

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsCountersView.h, строка 150 · prototype

```
void UE::Insights::NetworkingProfiler::SNetStatsCountersView::TreeView_OnMouseButtonDoubleClick(FNetStatsCounterNodePtr TreeNode)
```

[Разбор связанной реализации](symbols-0976.md#sym-975669)

Комментарий исходника

```
Called by STreeView when a tree item is double clicked.
```

<a id="sym-975752"></a>

## UE::Insights::NetworkingProfiler::SNetStatsCountersView::TreeView_OnGenerateRow

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsCountersView.h, строка 156 · prototype

```
TSharedRef<ITableRow> UE::Insights::NetworkingProfiler::SNetStatsCountersView::TreeView_OnGenerateRow(FNetStatsCounterNodePtr TreeNode,const TSharedRef<STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-0976.md#sym-975670)

Комментарий исходника

```
Called by STreeView to generate a table row for the specified item.
```

<a id="sym-975753"></a>

## UE::Insights::NetworkingProfiler::SNetStatsCountersView::TableRow_ShouldBeEnabled

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsCountersView.h, строка 158 · prototype

```
bool UE::Insights::NetworkingProfiler::SNetStatsCountersView::TableRow_ShouldBeEnabled(FNetStatsCounterNodePtr NodePtr) const
```

[Разбор связанной реализации](symbols-0976.md#sym-975671)

<a id="sym-975754"></a>

## UE::Insights::NetworkingProfiler::SNetStatsCountersView::TableRow_SetHoveredCell

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsCountersView.h, строка 160 · prototype

```
void UE::Insights::NetworkingProfiler::SNetStatsCountersView::TableRow_SetHoveredCell(TSharedPtr<FTable> TablePtr,TSharedPtr<FTableColumn> ColumnPtr,FNetStatsCounterNodePtr NodePtr)
```

[Разбор связанной реализации](symbols-0976.md#sym-975672)

<a id="sym-975755"></a>

## UE::Insights::NetworkingProfiler::SNetStatsCountersView::TableRow_GetColumnOutlineHAlignment

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsCountersView.h, строка 161 · prototype

```
EHorizontalAlignment UE::Insights::NetworkingProfiler::SNetStatsCountersView::TableRow_GetColumnOutlineHAlignment(const FName ColumnId) const
```

[Разбор связанной реализации](symbols-0976.md#sym-975673)

<a id="sym-975756"></a>

## UE::Insights::NetworkingProfiler::SNetStatsCountersView::TableRow_GetHighlightText

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsCountersView.h, строка 163 · prototype

```
FText UE::Insights::NetworkingProfiler::SNetStatsCountersView::TableRow_GetHighlightText() const
```

[Разбор связанной реализации](symbols-0976.md#sym-975674)

<a id="sym-975757"></a>

## UE::Insights::NetworkingProfiler::SNetStatsCountersView::ApplyFiltering

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsCountersView.h, строка 169 · prototype

```
void UE::Insights::NetworkingProfiler::SNetStatsCountersView::ApplyFiltering()
```

[Разбор связанной реализации](symbols-0976.md#sym-975659)

Комментарий исходника

```
Populates the group and stat tree with items based on the current data.
```

<a id="sym-975758"></a>

## UE::Insights::NetworkingProfiler::SNetStatsCountersView::FilterOutZeroCountStatsCounters_OnCheckStateChanged

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsCountersView.h, строка 171 · prototype

```
void UE::Insights::NetworkingProfiler::SNetStatsCountersView::FilterOutZeroCountStatsCounters_OnCheckStateChanged(ECheckBoxState NewRadioState)
```

[Разбор связанной реализации](symbols-0976.md#sym-975662)

<a id="sym-975759"></a>

## UE::Insights::NetworkingProfiler::SNetStatsCountersView::FilterOutZeroCountStatsCounters_IsChecked

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsCountersView.h, строка 172 · prototype

```
ECheckBoxState UE::Insights::NetworkingProfiler::SNetStatsCountersView::FilterOutZeroCountStatsCounters_IsChecked() const
```

[Разбор связанной реализации](symbols-0976.md#sym-975663)

<a id="sym-975760"></a>

## UE::Insights::NetworkingProfiler::SNetStatsCountersView::GetToggleButtonForNetStatsCounterType

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsCountersView.h, строка 174 · prototype

```
TSharedRef<SWidget> UE::Insights::NetworkingProfiler::SNetStatsCountersView::GetToggleButtonForNetStatsCounterType(const ENetStatsCounterNodeType InNetStatsCounterType)
```

[Разбор связанной реализации](symbols-0976.md#sym-975661)

<a id="sym-975761"></a>

## UE::Insights::NetworkingProfiler::SNetStatsCountersView::FilterByNetStatsCounterType_OnCheckStateChanged

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsCountersView.h, строка 175 · prototype

```
void UE::Insights::NetworkingProfiler::SNetStatsCountersView::FilterByNetStatsCounterType_OnCheckStateChanged(ECheckBoxState NewRadioState,const ENetStatsCounterNodeType InNetStatsCounterType)
```

[Разбор связанной реализации](symbols-0976.md#sym-975664)

<a id="sym-975762"></a>

## UE::Insights::NetworkingProfiler::SNetStatsCountersView::FilterByNetStatsCounterType_IsChecked

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsCountersView.h, строка 176 · prototype

```
ECheckBoxState UE::Insights::NetworkingProfiler::SNetStatsCountersView::FilterByNetStatsCounterType_IsChecked(const ENetStatsCounterNodeType InNetStatsCounterType) const
```

[Разбор связанной реализации](symbols-0976.md#sym-975665)

<a id="sym-975763"></a>

## UE::Insights::NetworkingProfiler::SNetStatsCountersView::SearchBox_IsEnabled

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsCountersView.h, строка 178 · prototype

```
bool UE::Insights::NetworkingProfiler::SNetStatsCountersView::SearchBox_IsEnabled() const
```

[Разбор связанной реализации](symbols-0976.md#sym-975676)

<a id="sym-975764"></a>

## UE::Insights::NetworkingProfiler::SNetStatsCountersView::SearchBox_OnTextChanged

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsCountersView.h, строка 179 · prototype

```
void UE::Insights::NetworkingProfiler::SNetStatsCountersView::SearchBox_OnTextChanged(const FText & InFilterText)
```

[Разбор связанной реализации](symbols-0976.md#sym-975675)

<a id="sym-975765"></a>

## UE::Insights::NetworkingProfiler::SNetStatsCountersView::CreateGroups

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsCountersView.h, строка 184 · prototype

```
void UE::Insights::NetworkingProfiler::SNetStatsCountersView::CreateGroups()
```

[Разбор связанной реализации](symbols-0976.md#sym-975677)

<a id="sym-975766"></a>

## UE::Insights::NetworkingProfiler::SNetStatsCountersView::CreateGroupByOptionsSources

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsCountersView.h, строка 185 · prototype

```
void UE::Insights::NetworkingProfiler::SNetStatsCountersView::CreateGroupByOptionsSources()
```

[Разбор связанной реализации](symbols-0976.md#sym-975680)

<a id="sym-975767"></a>

## UE::Insights::NetworkingProfiler::SNetStatsCountersView::GroupBy_OnSelectionChanged

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsCountersView.h, строка 187 · prototype

```
void UE::Insights::NetworkingProfiler::SNetStatsCountersView::GroupBy_OnSelectionChanged(TSharedPtr<ENetStatsCounterGroupingMode> NewGroupingMode,ESelectInfo::Type SelectInfo)
```

[Разбор связанной реализации](symbols-0976.md#sym-975682)

<a id="sym-975768"></a>

## UE::Insights::NetworkingProfiler::SNetStatsCountersView::GroupBy_OnGenerateWidget

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsCountersView.h, строка 189 · prototype

```
TSharedRef<SWidget> UE::Insights::NetworkingProfiler::SNetStatsCountersView::GroupBy_OnGenerateWidget(TSharedPtr<ENetStatsCounterGroupingMode> InGroupingMode) const
```

[Разбор связанной реализации](symbols-0976.md#sym-975683)

<a id="sym-975769"></a>

## UE::Insights::NetworkingProfiler::SNetStatsCountersView::GroupBy_GetSelectedText

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsCountersView.h, строка 191 · prototype

```
FText UE::Insights::NetworkingProfiler::SNetStatsCountersView::GroupBy_GetSelectedText() const
```

[Разбор связанной реализации](symbols-0976.md#sym-975684)

<a id="sym-975770"></a>

## UE::Insights::NetworkingProfiler::SNetStatsCountersView::GroupBy_GetSelectedTooltipText

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsCountersView.h, строка 193 · prototype

```
FText UE::Insights::NetworkingProfiler::SNetStatsCountersView::GroupBy_GetSelectedTooltipText() const
```

[Разбор связанной реализации](symbols-0976.md#sym-975685)

<a id="sym-975771"></a>

## UE::Insights::NetworkingProfiler::SNetStatsCountersView::GetDefaultColumnBeingSorted

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsCountersView.h, строка 198 · prototype

```
const FName UE::Insights::NetworkingProfiler::SNetStatsCountersView::GetDefaultColumnBeingSorted()
```

[Разбор связанной реализации](symbols-0976.md#sym-975686)

<a id="sym-975772"></a>

## UE::Insights::NetworkingProfiler::SNetStatsCountersView::GetDefaultColumnSortMode

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsCountersView.h, строка 199 · prototype

```
const EColumnSortMode::Type UE::Insights::NetworkingProfiler::SNetStatsCountersView::GetDefaultColumnSortMode()
```

[Разбор связанной реализации](symbols-0976.md#sym-975687)

<a id="sym-975773"></a>

## UE::Insights::NetworkingProfiler::SNetStatsCountersView::CreateSortings

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsCountersView.h, строка 201 · prototype

```
void UE::Insights::NetworkingProfiler::SNetStatsCountersView::CreateSortings()
```

[Разбор связанной реализации](symbols-0976.md#sym-975688)

<a id="sym-975774"></a>

## UE::Insights::NetworkingProfiler::SNetStatsCountersView::UpdateCurrentSortingByColumn

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsCountersView.h, строка 203 · prototype

```
void UE::Insights::NetworkingProfiler::SNetStatsCountersView::UpdateCurrentSortingByColumn()
```

[Разбор связанной реализации](symbols-0976.md#sym-975689)

<a id="sym-975775"></a>

## UE::Insights::NetworkingProfiler::SNetStatsCountersView::SortTreeNodes

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsCountersView.h, строка 204 · prototype

```
void UE::Insights::NetworkingProfiler::SNetStatsCountersView::SortTreeNodes()
```

[Разбор связанной реализации](symbols-0976.md#sym-975690)

<a id="sym-975776"></a>

## UE::Insights::NetworkingProfiler::SNetStatsCountersView::SortTreeNodesRec

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsCountersView.h, строка 205 · prototype

```
void UE::Insights::NetworkingProfiler::SNetStatsCountersView::SortTreeNodesRec(FNetStatsCounterNode & Node,const ITableCellValueSorter & Sorter)
```

[Разбор связанной реализации](symbols-0976.md#sym-975691)

<a id="sym-975777"></a>

## UE::Insights::NetworkingProfiler::SNetStatsCountersView::GetSortModeForColumn

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsCountersView.h, строка 207 · prototype

```
EColumnSortMode::Type UE::Insights::NetworkingProfiler::SNetStatsCountersView::GetSortModeForColumn(const FName ColumnId) const
```

[Разбор связанной реализации](symbols-0976.md#sym-975692)

<a id="sym-975778"></a>

## UE::Insights::NetworkingProfiler::SNetStatsCountersView::SetSortModeForColumn

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsCountersView.h, строка 208 · prototype

```
void UE::Insights::NetworkingProfiler::SNetStatsCountersView::SetSortModeForColumn(const FName & ColumnId,EColumnSortMode::Type SortMode)
```

[Разбор связанной реализации](symbols-0976.md#sym-975693)

<a id="sym-975779"></a>

## UE::Insights::NetworkingProfiler::SNetStatsCountersView::OnSortModeChanged

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsCountersView.h, строка 209 · prototype

```
void UE::Insights::NetworkingProfiler::SNetStatsCountersView::OnSortModeChanged(const EColumnSortPriority::Type SortPriority,const FName & ColumnId,const EColumnSortMode::Type SortMode)
```

[Разбор связанной реализации](symbols-0976.md#sym-975694)

<a id="sym-975780"></a>

## UE::Insights::NetworkingProfiler::SNetStatsCountersView::HeaderMenu_SortMode_IsChecked

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsCountersView.h, строка 215 · prototype

```
bool UE::Insights::NetworkingProfiler::SNetStatsCountersView::HeaderMenu_SortMode_IsChecked(const FName ColumnId,const EColumnSortMode::Type InSortMode)
```

[Разбор связанной реализации](symbols-0976.md#sym-975695)

Комментарий исходника

```
SortMode (HeaderMenu)
```

<a id="sym-975781"></a>

## UE::Insights::NetworkingProfiler::SNetStatsCountersView::HeaderMenu_SortMode_CanExecute

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsCountersView.h, строка 216 · prototype

```
bool UE::Insights::NetworkingProfiler::SNetStatsCountersView::HeaderMenu_SortMode_CanExecute(const FName ColumnId,const EColumnSortMode::Type InSortMode) const
```

[Разбор связанной реализации](symbols-0976.md#sym-975696)

<a id="sym-975782"></a>

## UE::Insights::NetworkingProfiler::SNetStatsCountersView::HeaderMenu_SortMode_Execute

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsCountersView.h, строка 217 · prototype

```
void UE::Insights::NetworkingProfiler::SNetStatsCountersView::HeaderMenu_SortMode_Execute(const FName ColumnId,const EColumnSortMode::Type InSortMode)
```

[Разбор связанной реализации](symbols-0976.md#sym-975697)

<a id="sym-975783"></a>

## UE::Insights::NetworkingProfiler::SNetStatsCountersView::ContextMenu_SortMode_IsChecked

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsCountersView.h, строка 220 · prototype

```
bool UE::Insights::NetworkingProfiler::SNetStatsCountersView::ContextMenu_SortMode_IsChecked(const EColumnSortMode::Type InSortMode)
```

[Разбор связанной реализации](symbols-0976.md#sym-975698)

Комментарий исходника

```
SortMode (ContextMenu)
```

<a id="sym-975784"></a>

## UE::Insights::NetworkingProfiler::SNetStatsCountersView::ContextMenu_SortMode_CanExecute

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsCountersView.h, строка 221 · prototype

```
bool UE::Insights::NetworkingProfiler::SNetStatsCountersView::ContextMenu_SortMode_CanExecute(const EColumnSortMode::Type InSortMode) const
```

[Разбор связанной реализации](symbols-0976.md#sym-975699)

<a id="sym-975785"></a>

## UE::Insights::NetworkingProfiler::SNetStatsCountersView::ContextMenu_SortMode_Execute

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsCountersView.h, строка 222 · prototype

```
void UE::Insights::NetworkingProfiler::SNetStatsCountersView::ContextMenu_SortMode_Execute(const EColumnSortMode::Type InSortMode)
```

[Разбор связанной реализации](symbols-0976.md#sym-975700)

<a id="sym-975786"></a>

## UE::Insights::NetworkingProfiler::SNetStatsCountersView::ContextMenu_SortByColumn_IsChecked

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsCountersView.h, строка 225 · prototype

```
bool UE::Insights::NetworkingProfiler::SNetStatsCountersView::ContextMenu_SortByColumn_IsChecked(const FName ColumnId)
```

[Разбор связанной реализации](symbols-0976.md#sym-975701)

Комментарий исходника

```
SortByColumn (ContextMenu)
```

<a id="sym-975787"></a>

## UE::Insights::NetworkingProfiler::SNetStatsCountersView::ContextMenu_SortByColumn_CanExecute

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsCountersView.h, строка 226 · prototype

```
bool UE::Insights::NetworkingProfiler::SNetStatsCountersView::ContextMenu_SortByColumn_CanExecute(const FName ColumnId) const
```

[Разбор связанной реализации](symbols-0976.md#sym-975702)

<a id="sym-975788"></a>

## UE::Insights::NetworkingProfiler::SNetStatsCountersView::ContextMenu_SortByColumn_Execute

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsCountersView.h, строка 227 · prototype

```
void UE::Insights::NetworkingProfiler::SNetStatsCountersView::ContextMenu_SortByColumn_Execute(const FName ColumnId)
```

[Разбор связанной реализации](symbols-0976.md#sym-975703)

<a id="sym-975789"></a>

## UE::Insights::NetworkingProfiler::SNetStatsCountersView::CanShowColumn

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsCountersView.h, строка 233 · prototype

```
bool UE::Insights::NetworkingProfiler::SNetStatsCountersView::CanShowColumn(const FName ColumnId) const
```

[Разбор связанной реализации](symbols-0976.md#sym-975704)

Комментарий исходника

```
ShowColumn
```

<a id="sym-975790"></a>

## UE::Insights::NetworkingProfiler::SNetStatsCountersView::ShowColumn

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsCountersView.h, строка 234 · prototype

```
void UE::Insights::NetworkingProfiler::SNetStatsCountersView::ShowColumn(const FName ColumnId)
```

[Разбор связанной реализации](symbols-0976.md#sym-975705)

<a id="sym-975791"></a>

## UE::Insights::NetworkingProfiler::SNetStatsCountersView::CanHideColumn

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsCountersView.h, строка 237 · prototype

```
bool UE::Insights::NetworkingProfiler::SNetStatsCountersView::CanHideColumn(const FName ColumnId) const
```

[Разбор связанной реализации](symbols-0976.md#sym-975706)

Комментарий исходника

```
HideColumn
```

<a id="sym-975792"></a>

## UE::Insights::NetworkingProfiler::SNetStatsCountersView::HideColumn

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsCountersView.h, строка 238 · prototype

```
void UE::Insights::NetworkingProfiler::SNetStatsCountersView::HideColumn(const FName ColumnId)
```

[Разбор связанной реализации](symbols-0976.md#sym-975707)

<a id="sym-975793"></a>

## UE::Insights::NetworkingProfiler::SNetStatsCountersView::IsColumnVisible

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsCountersView.h, строка 241 · prototype

```
bool UE::Insights::NetworkingProfiler::SNetStatsCountersView::IsColumnVisible(const FName ColumnId) const
```

[Разбор связанной реализации](symbols-0976.md#sym-975708)

Комментарий исходника

```
ToggleColumnVisibility
```

<a id="sym-975794"></a>

## UE::Insights::NetworkingProfiler::SNetStatsCountersView::CanToggleColumnVisibility

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsCountersView.h, строка 242 · prototype

```
bool UE::Insights::NetworkingProfiler::SNetStatsCountersView::CanToggleColumnVisibility(const FName ColumnId) const
```

[Разбор связанной реализации](symbols-0976.md#sym-975709)

<a id="sym-975795"></a>

## UE::Insights::NetworkingProfiler::SNetStatsCountersView::ToggleColumnVisibility

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsCountersView.h, строка 243 · prototype

```
void UE::Insights::NetworkingProfiler::SNetStatsCountersView::ToggleColumnVisibility(const FName ColumnId)
```

[Разбор связанной реализации](symbols-0976.md#sym-975710)

<a id="sym-975796"></a>

## UE::Insights::NetworkingProfiler::SNetStatsCountersView::ContextMenu_ShowAllColumns_CanExecute

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsCountersView.h, строка 246 · prototype

```
bool UE::Insights::NetworkingProfiler::SNetStatsCountersView::ContextMenu_ShowAllColumns_CanExecute() const
```

[Разбор связанной реализации](symbols-0976.md#sym-975711)

Комментарий исходника

```
ShowAllColumns (ContextMenu)
```

<a id="sym-975797"></a>

## UE::Insights::NetworkingProfiler::SNetStatsCountersView::ContextMenu_ShowAllColumns_Execute

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsCountersView.h, строка 247 · prototype

```
void UE::Insights::NetworkingProfiler::SNetStatsCountersView::ContextMenu_ShowAllColumns_Execute()
```

[Разбор связанной реализации](symbols-0976.md#sym-975712)

<a id="sym-975798"></a>

## UE::Insights::NetworkingProfiler::SNetStatsCountersView::ContextMenu_ShowMinMaxMedColumns_CanExecute

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsCountersView.h, строка 250 · prototype

```
bool UE::Insights::NetworkingProfiler::SNetStatsCountersView::ContextMenu_ShowMinMaxMedColumns_CanExecute() const
```

Комментарий исходника

```
MinMaxMedColumns (ContextMenu)
```

<a id="sym-975799"></a>

## UE::Insights::NetworkingProfiler::SNetStatsCountersView::ContextMenu_ShowMinMaxMedColumns_Execute

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsCountersView.h, строка 251 · prototype

```
void UE::Insights::NetworkingProfiler::SNetStatsCountersView::ContextMenu_ShowMinMaxMedColumns_Execute()
```

Реализация для этой записи пока не установлена.

<a id="sym-975800"></a>

## UE::Insights::NetworkingProfiler::SNetStatsCountersView::ContextMenu_ResetColumns_CanExecute

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsCountersView.h, строка 254 · prototype

```
bool UE::Insights::NetworkingProfiler::SNetStatsCountersView::ContextMenu_ResetColumns_CanExecute() const
```

[Разбор связанной реализации](symbols-0976.md#sym-975713)

Комментарий исходника

```
ResetColumns (ContextMenu)
```

<a id="sym-975801"></a>

## UE::Insights::NetworkingProfiler::SNetStatsCountersView::ContextMenu_ResetColumns_Execute

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsCountersView.h, строка 255 · prototype

```
void UE::Insights::NetworkingProfiler::SNetStatsCountersView::ContextMenu_ResetColumns_Execute()
```

[Разбор связанной реализации](symbols-0976.md#sym-975714)

<a id="sym-975802"></a>

## UE::Insights::NetworkingProfiler::SNetStatsCountersViewTooltip::GetTableTooltip

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsCountersViewTooltip.cpp, строка 35 · function

```
BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION TSharedPtr<SToolTip> UE::Insights::NetworkingProfiler::SNetStatsCountersViewTooltip::GetTableTooltip(const FTable & Table)
```

AST · строки 35–62

```
37 Объявляет — TSharedPtr<SToolTip> ColumnTooltip = SNew(SToolTip) [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .Padding(2.0f) [ SNew(STextBlock) .Text(Table.GetDisplayName()) .TextStyle(FInsightsStyle::Get(), TEXT("TreeTable.TooltipBold")) ] + SVerticalBox::Slot() .AutoHeight() .Padding(2.0f) [ SNew(STextBlock) .Text(Table.GetDescription()) .TextStyle(FInsightsStyle::Get(), TEXT("TreeTable.Tooltip")) ] ];
61 Возвращает ColumnTooltip
```

<a id="sym-975803"></a>

## UE::Insights::NetworkingProfiler::SNetStatsCountersViewTooltip::GetColumnTooltip

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsCountersViewTooltip.cpp, строка 66 · function

```
TSharedPtr<SToolTip> UE::Insights::NetworkingProfiler::SNetStatsCountersViewTooltip::GetColumnTooltip(const FTableColumn & Column)
```

AST · строки 66–93

```
68 Объявляет — TSharedPtr<SToolTip> ColumnTooltip = SNew(SToolTip) [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .Padding(2.0f) [ SNew(STextBlock) .Text(Column.GetTitleName()) .TextStyle(FInsightsStyle::Get(), TEXT("TreeTable.TooltipBold")) ] + SVerticalBox::Slot() .AutoHeight() .Padding(2.0f) [ SNew(STextBlock) .Text(Column.GetDescription()) .TextStyle(FInsightsStyle::Get(), TEXT("TreeTable.Tooltip")) ] ];
92 Возвращает ColumnTooltip
```

<a id="sym-975804"></a>

## UE::Insights::NetworkingProfiler::SNetStatsCountersViewTooltip::GetRowTooltip

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsCountersViewTooltip.cpp, строка 97 · function

```
TSharedPtr<SToolTip> UE::Insights::NetworkingProfiler::SNetStatsCountersViewTooltip::GetRowTooltip(const TSharedPtr<FNetStatsCounterNode> NetStatsCounterNodePtr)
```

AST · строки 97–249

```
99 Объявляет — const TraceServices::FNetProfilerAggregatedStatsCounterStats& Stats = NetStatsCounterNodePtr->GetAggregatedStats();
100 Объявляет — const FText InstanceCountText = FText::AsNumber(Stats.Count);
102 Объявляет — FText SumText = NetStatsCounterNodePtr->GetTextForAggregatedStatsSum(true);
103 Объявляет — FText MinText = NetStatsCounterNodePtr->GetTextForAggregatedStatsMin(true);
104 Объявляет — FText MaxText = NetStatsCounterNodePtr->GetTextForAggregatedStatsMax(true);
105 Объявляет — FText AvgText = NetStatsCounterNodePtr->GetTextForAggregatedStatsAverage(true);
107 Объявляет — TSharedPtr<SGridPanel> GridPanel;
108 Объявляет — TSharedPtr<SHorizontalBox> HBox;
110 Объявляет — TSharedPtr<SToolTip> TableCellTooltip = SNew(SToolTip) [ SAssignNew(HBox, SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .Padding(2.0f) [ SNew(SSeparator) .Orientation(Orient_Horizontal) ] + SVerticalBox::Slot() .AutoHeight() .Padding(2.0f) [ SNew(SGridPanel) // Id: [Id] + SGridPanel::Slot(0, 0) .Padding(2.0f) [ SNew(STextBlock) .Text(LOCTEXT("TT_Id", "Id:")) .TextStyle(FInsightsStyle::Get(), TEXT("TreeTable.TooltipBold")) ] + SGridPanel::Slot(1, 0) .Padding(2.0f) [ SNew(STextBlock) .Text(FText::AsNumber(NetStatsCounterNodePtr->GetCounterTypeIndex())) .TextStyle(FInsightsStyle::Get(), TEXT("TreeTable.Tooltip")) ] // Name: [Name] + SGridPanel::Slot(0, 1) .Padding(2.0f) [ SNew(STextBlock) .Text(LOCTEXT("TT_Name", "Name:")) .TextStyle(FInsightsStyle::Get(), TEXT("TreeTable.TooltipBold")) ] + SGridPanel::Slot(1, 1) .Padding(2.0f) [ SNew(STextBlock) .WrapTextAt(512.0f) .WrappingPolicy(ETextWrappingPolicy::AllowPerCharacterWrapping) .Text(FText::FromName(NetStatsCounterNodePtr->GetName())) .TextStyle(FInsightsStyle::Get(), TEXT("TreeTable.Tooltip")) ] // Counter Type: [Type] + SGridPanel::Slot(0, 3) .Padding(2.0f) [ SNew(STextBlock) .Text(LOCTEXT("TT_Type", "Node Type:")) .TextStyle(FInsightsStyle::Get(), TEXT("TreeTable.TooltipBold")) ] + SGridPanel::Slot(1, 3) .Padding(2.0f) [ SNew(STextBlock) .Text(NetStatsCounterNodeTypeHelper::ToText(NetStatsCounterNodePtr->GetType())) .TextStyle(FInsightsStyle::Get(), TEXT("TreeTable.Tooltip")) ] ] + SVerticalBox::Slot() .AutoHeight() .Padding(2.0f) [ SNew(SSeparator) .Orientation(Orient_Horizontal) ] + SVerticalBox::Slot() .AutoHeight() .Padding(2.0f) [ SNew(SGridPanel) + SGridPanel::Slot(0, 0) .Padding(2.0f) [ SNew(STextBlock) .Text(LOCTEXT("TT_NumInstances", "Num Instances:")) .TextStyle(FInsightsStyle::Get(), TEXT("TreeTable.TooltipBold")) ] + SGridPanel::Slot(1, 0) .Padding(2.0f) [ SNew(STextBlock) .Text(InstanceCountText) .TextStyle(FInsightsStyle::Get(), TEXT("TreeTable.Tooltip")) ] ] + SVerticalBox::Slot() .AutoHeight() .Padding(2.0f) [ SNew(SSeparator) .Orientation(Orient_Horizontal) ] + SVerticalBox::Slot() .AutoHeight() .Padding(2.0f) [ SAssignNew(GridPanel, SGridPanel) // Aggregated stats are added here. ] + SVerticalBox::Slot() .AutoHeight() .Padding(2.0f) [ SNew(SSeparator) .Orientation(Orient_Horizontal) ] ] ];
242 Объявляет — int32 Row = 1;
243 Вызывает AddAggregatedStatsRow(GridPanel, Row, LOCTEXT("TT_Sum", "Sum:"), SumText)
244 Вызывает AddAggregatedStatsRow(GridPanel, Row, LOCTEXT("TT_Max", "Max:"), MaxText)
245 Вызывает AddAggregatedStatsRow(GridPanel, Row, LOCTEXT("TT_Average", "Average:"), AvgText)
246 Вызывает AddAggregatedStatsRow(GridPanel, Row, LOCTEXT("TT_Min", "Min:"), MinText)
248 Возвращает TableCellTooltip
```

<a id="sym-975805"></a>

## UE::Insights::NetworkingProfiler::SNetStatsCountersViewTooltip::AddAggregatedStatsRow

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsCountersViewTooltip.cpp, строка 253 · function

```
void UE::Insights::NetworkingProfiler::SNetStatsCountersViewTooltip::AddAggregatedStatsRow(TSharedPtr<SGridPanel> Grid,int32 & Row,const FText & Name,const FText & Value)
```

AST · строки 253–274

```
255 Операция — Grid->AddSlot(0, Row) .Padding(2.0f) [ SNew(STextBlock) .Text(Name) .TextStyle(FInsightsStyle::Get(), TEXT("TreeTable.TooltipBold")) ]
263 Операция — Grid->AddSlot(1, Row) .Padding(2.0f) .HAlign(HAlign_Left) [ SNew(STextBlock) .Text(Value) .TextStyle(FInsightsStyle::Get(), TEXT("TreeTable.Tooltip")) .ColorAndOpacity(Row == 1 ? FLinearColor::Gray : FLinearColor::White) ]
273 Операция — Row++
```

<a id="sym-975806"></a>

## UE::Insights::NetworkingProfiler::SNetStatsCountersViewTooltip::SNetStatsCountersViewTooltip

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsCountersViewTooltip.h, строка 29 · prototype

```
UE::Insights::NetworkingProfiler::SNetStatsCountersViewTooltip::SNetStatsCountersViewTooltip()
```

Явное объявление · строки 29–29

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-975807"></a>

## UE::Insights::NetworkingProfiler::SNetStatsCountersViewTooltip::GetTableTooltip

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsCountersViewTooltip.h, строка 31 · prototype

```
TSharedPtr<SToolTip> UE::Insights::NetworkingProfiler::SNetStatsCountersViewTooltip::GetTableTooltip(const FTable & Table)
```

Реализация для этой записи пока не установлена.

<a id="sym-975808"></a>

## UE::Insights::NetworkingProfiler::SNetStatsCountersViewTooltip::GetColumnTooltip

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsCountersViewTooltip.h, строка 32 · prototype

```
TSharedPtr<SToolTip> UE::Insights::NetworkingProfiler::SNetStatsCountersViewTooltip::GetColumnTooltip(const FTableColumn & Column)
```

[Разбор связанной реализации](symbols-0976.md#sym-975803)

<a id="sym-975809"></a>

## UE::Insights::NetworkingProfiler::SNetStatsCountersViewTooltip::GetRowTooltip

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsCountersViewTooltip.h, строка 33 · prototype

```
TSharedPtr<SToolTip> UE::Insights::NetworkingProfiler::SNetStatsCountersViewTooltip::GetRowTooltip(const TSharedPtr<FNetStatsCounterNode> TreeNodePtr)
```

[Разбор связанной реализации](symbols-0976.md#sym-975804)

<a id="sym-975810"></a>

## UE::Insights::NetworkingProfiler::SNetStatsCountersViewTooltip::AddAggregatedStatsRow

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsCountersViewTooltip.h, строка 36 · prototype

```
void UE::Insights::NetworkingProfiler::SNetStatsCountersViewTooltip::AddAggregatedStatsRow(TSharedPtr<SGridPanel> Grid,int32 & Row,const FText & Name,const FText & Value)
```

[Разбор связанной реализации](symbols-0976.md#sym-975805)

<a id="sym-975811"></a>

## UE::Insights::NetworkingProfiler::SNetStatsCounterTableRowToolTip::SNetStatsCounterTableRowToolTip

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsCountersViewTooltip.h, строка 44 · function

```
UE::Insights::NetworkingProfiler::SNetStatsCounterTableRowToolTip::SNetStatsCounterTableRowToolTip(const TSharedPtr<FNetStatsCounterNode> InTreeNodePtr)
```

AST · строки 44–44

```
44 Инициализирует — : TreeNodePtr(InTreeNodePtr)
44 Пустое тело функции.
```

<a id="sym-975812"></a>

## UE::Insights::NetworkingProfiler::SNetStatsCounterTableRowToolTip::~SNetStatsCounterTableRowToolTip

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsCountersViewTooltip.h, строка 45 · prototype

```
UE::Insights::NetworkingProfiler::SNetStatsCounterTableRowToolTip::~SNetStatsCounterTableRowToolTip()
```

Явное объявление · строки 45–45

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-975813"></a>

## UE::Insights::NetworkingProfiler::SNetStatsCounterTableRowToolTip::AsWidget

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsCountersViewTooltip.h, строка 47 · function

```
TSharedRef<class SWidget> UE::Insights::NetworkingProfiler::SNetStatsCounterTableRowToolTip::AsWidget()
```

AST · строки 47–51

```
49 Вызывает CreateToolTipWidget()
50 Возвращает ToolTipWidget.ToSharedRef()
```

<a id="sym-975814"></a>

## UE::Insights::NetworkingProfiler::SNetStatsCounterTableRowToolTip::GetContentWidget

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsCountersViewTooltip.h, строка 53 · function

```
TSharedRef<SWidget> UE::Insights::NetworkingProfiler::SNetStatsCounterTableRowToolTip::GetContentWidget()
```

AST · строки 53–57

```
55 Вызывает CreateToolTipWidget()
56 Возвращает ToolTipWidget->GetContentWidget()
```

<a id="sym-975815"></a>

## UE::Insights::NetworkingProfiler::SNetStatsCounterTableRowToolTip::SetContentWidget

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsCountersViewTooltip.h, строка 59 · function

```
void UE::Insights::NetworkingProfiler::SNetStatsCounterTableRowToolTip::SetContentWidget(const TSharedRef<SWidget> & InContentWidget)
```

AST · строки 59–63

```
61 Вызывает CreateToolTipWidget()
62 Вызывает ToolTipWidget->SetContentWidget(InContentWidget)
```

<a id="sym-975816"></a>

## UE::Insights::NetworkingProfiler::SNetStatsCounterTableRowToolTip::InvalidateWidget

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsCountersViewTooltip.h, строка 65 · function

```
void UE::Insights::NetworkingProfiler::SNetStatsCounterTableRowToolTip::InvalidateWidget()
```

Передаёт управление ToolTipWidget.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 65–68

```
67 Вызывает ToolTipWidget.Reset()
```

<a id="sym-975817"></a>

## UE::Insights::NetworkingProfiler::SNetStatsCounterTableRowToolTip::IsEmpty

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsCountersViewTooltip.h, строка 70 · function

```
bool UE::Insights::NetworkingProfiler::SNetStatsCounterTableRowToolTip::IsEmpty() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 70–70

```
70 Возвращает false
```

<a id="sym-975818"></a>

## UE::Insights::NetworkingProfiler::SNetStatsCounterTableRowToolTip::IsInteractive

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsCountersViewTooltip.h, строка 71 · function

```
bool UE::Insights::NetworkingProfiler::SNetStatsCounterTableRowToolTip::IsInteractive() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 71–71

```
71 Возвращает false
```

<a id="sym-975819"></a>

## UE::Insights::NetworkingProfiler::SNetStatsCounterTableRowToolTip::OnOpening

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsCountersViewTooltip.h, строка 72 · function

```
void UE::Insights::NetworkingProfiler::SNetStatsCounterTableRowToolTip::OnOpening()
```

AST · строки 72–72

```
72 Пустое тело функции.
```

<a id="sym-975820"></a>

## UE::Insights::NetworkingProfiler::SNetStatsCounterTableRowToolTip::OnClosed

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsCountersViewTooltip.h, строка 73 · function

```
void UE::Insights::NetworkingProfiler::SNetStatsCounterTableRowToolTip::OnClosed()
```

AST · строки 73–73

```
73 Пустое тело функции.
```

<a id="sym-975821"></a>

## UE::Insights::NetworkingProfiler::SNetStatsCounterTableRowToolTip::CreateToolTipWidget

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsCountersViewTooltip.h, строка 76 · function

```
void UE::Insights::NetworkingProfiler::SNetStatsCounterTableRowToolTip::CreateToolTipWidget()
```

AST · строки 76–82

```
78 Если (!ToolTipWidget.IsValid())
80   Записывает в ToolTipWidget значение SNetStatsCountersViewTooltip::GetRowTooltip(TreeNodePtr)
```

<a id="sym-975822"></a>

## UE::Insights::NetworkingProfiler::SNetStatsTableCell::Construct

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsTableCell.cpp, строка 31 · function

```
BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION void UE::Insights::NetworkingProfiler::SNetStatsTableCell::Construct(const FArguments & InArgs,const TSharedRef<ITableRow> & TableRow)
```

AST · строки 31–47

```
33 Записывает в TablePtr значение InArgs._TablePtr
34 Записывает в ColumnPtr значение InArgs._ColumnPtr
35 Записывает в NetEventNodePtr значение InArgs._NetEventNodePtr
37 Вызывает ensure(TablePtr.IsValid())
38 Вызывает ensure(ColumnPtr.IsValid())
39 Вызывает ensure(NetEventNodePtr.IsValid())
41 Записывает в SetHoveredCellDelegate значение InArgs._OnSetHoveredCell
43 Операция — ChildSlot [ GenerateWidgetForColumn(InArgs, TableRow) ]
```

<a id="sym-975823"></a>

## UE::Insights::NetworkingProfiler::SNetStatsTableCell::GenerateWidgetForColumn

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsTableCell.cpp, строка 51 · function

```
TSharedRef<SWidget> UE::Insights::NetworkingProfiler::SNetStatsTableCell::GenerateWidgetForColumn(const FArguments & InArgs,const TSharedRef<ITableRow> & TableRow)
```

AST · строки 51–61

```
53 Если (InArgs._IsNameColumn)
55   Возвращает GenerateWidgetForNameColumn(InArgs, TableRow)
57 Иначе
59   Возвращает GenerateWidgetForStatsColumn(InArgs, TableRow)
```

<a id="sym-975824"></a>

## UE::Insights::NetworkingProfiler::SNetStatsTableCell::GenerateWidgetForNameColumn

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsTableCell.cpp, строка 65 · function

```
TSharedRef<SWidget> UE::Insights::NetworkingProfiler::SNetStatsTableCell::GenerateWidgetForNameColumn(const FArguments & InArgs,const TSharedRef<ITableRow> & TableRow)
```

AST · строки 65–120

```
67 Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Right) .VAlign(VAlign_Center) [ SNew(SExpanderArrow, TableRow) ] // Info icon + tooltip + SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ SNew(SImage) .Visibility(this, &SNetStatsTableCell::GetHintIconVisibility) .Image(FInsightsStyle::GetBrush("Icons.Hint.TreeItem")) .ToolTip(GetRowToolTip(TableRow)) ] // Name + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .HAlign(HAlign_Left) .Padding(FMargin(2.0f, 0.0f)) [ SNew(STextBlock) .Text(this, &SNetStatsTableCell::GetDisplayName) .HighlightText(InArgs._HighlightText) .TextStyle(FInsightsStyle::Get(), TEXT("TreeTable.Tooltip")) .ColorAndOpacity(this, &SNetStatsTableCell::GetColorAndOpacity) .ShadowColorAndOpacity(this, &SNetStatsTableCell::GetShadowColorAndOpacity) ] // Name Suffix + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .HAlign(HAlign_Left) .Padding(FMargin(2.0f, 0.0f)) [ SNew(STextBlock) .Visibility(this, &SNetStatsTableCell::HasExtraDisplayName) .Text(this, &SNetStatsTableCell::GetExtraDisplayName) .TextStyle(FInsightsStyle::Get(), TEXT("TreeTable.Tooltip")) .ColorAndOpacity(this, &SNetStatsTableCell::GetExtraColorAndOpacity) .ShadowColorAndOpacity(this, &SNetStatsTableCell::GetShadowColorAndOpacity) ]
```

<a id="sym-975825"></a>

## UE::Insights::NetworkingProfiler::SNetStatsTableCell::GetRowToolTip

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsTableCell.cpp, строка 124 · function

```
TSharedPtr<IToolTip> UE::Insights::NetworkingProfiler::SNetStatsTableCell::GetRowToolTip(const TSharedRef<ITableRow> & TableRow) const
```

AST · строки 124–128

```
126 Объявляет — TSharedRef<SNetStatsTableRow> Row = StaticCastSharedRef<SNetStatsTableRow, ITableRow>(TableRow);
127 Возвращает Row->GetRowToolTip()
```

<a id="sym-975826"></a>

## UE::Insights::NetworkingProfiler::SNetStatsTableCell::GetValueAsText

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsTableCell.cpp, строка 132 · function

```
FText UE::Insights::NetworkingProfiler::SNetStatsTableCell::GetValueAsText() const
```

AST · строки 132–135

```
134 Возвращает NetEventNodePtr->IsGroup() ? FText::GetEmpty() : ColumnPtr->GetValueAsText(*NetEventNodePtr)
```

<a id="sym-975827"></a>

## UE::Insights::NetworkingProfiler::SNetStatsTableCell::GenerateWidgetForStatsColumn

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsTableCell.cpp, строка 139 · function

```
TSharedRef<SWidget> UE::Insights::NetworkingProfiler::SNetStatsTableCell::GenerateWidgetForStatsColumn(const FArguments & InArgs,const TSharedRef<ITableRow> & TableRow)
```

AST · строки 139–158

```
141 Возвращает SNew(SHorizontalBox) // Value + SHorizontalBox::Slot() .FillWidth(1.0f) .VAlign(VAlign_Center) .HAlign(ColumnPtr->GetHorizontalAlignment()) .Padding(FMargin(2.0f, 0.0f)) [ SNew(STextBlock) .Text(this, &SNetStatsTableCell::GetValueAsText) .TextStyle(FInsightsStyle::Get(), TEXT("TreeTable.Tooltip")) .ColorAndOpacity(this, &SNetStatsTableCell::GetStatsColorAndOpacity) .ShadowColorAndOpacity(this, &SNetStatsTableCell::GetShadowColorAndOpacity) ]
```

<a id="sym-975828"></a>

## UE::Insights::NetworkingProfiler::DECLARE_DELEGATE_ThreeParams

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsTableCell.h, строка 24 · prototype

```
UE::Insights::NetworkingProfiler::DECLARE_DELEGATE_ThreeParams(FSetHoveredNetStatsTableCell,TSharedPtr<FTable>,TSharedPtr<FTableColumn>,FNetEventNodePtr)
```

Явное объявление · строки 24–24

```
Объявляет одноадресный делегат. Аргументы объявления — (FSetHoveredNetStatsTableCell,TSharedPtr<FTable>,TSharedPtr<FTableColumn>,FNetEventNodePtr). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:66  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type))
```

<a id="sym-975829"></a>

## UE::Insights::NetworkingProfiler::SNetStatsTableCell::SLATE_BEGIN_ARGS

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsTableCell.h, строка 29 · function

```
UE::Insights::NetworkingProfiler::SNetStatsTableCell::SLATE_BEGIN_ARGS(SNetStatsTableCell)
```

AST · строки 29–29

```
29 Пустое тело функции.
```

<a id="sym-975830"></a>

## UE::Insights::NetworkingProfiler::SNetStatsTableCell::SLATE_EVENT

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsTableCell.h, строка 30 · prototype

```
UE::Insights::NetworkingProfiler::SNetStatsTableCell::SLATE_EVENT(FSetHoveredNetStatsTableCell,OnSetHoveredCell)
```

[Одноимённые определения макроса](macros.md#macro-1810)

<a id="sym-975831"></a>

## UE::Insights::NetworkingProfiler::SNetStatsTableCell::GenerateWidgetForColumn

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsTableCell.h, строка 41 · prototype

```
TSharedRef<SWidget> UE::Insights::NetworkingProfiler::SNetStatsTableCell::GenerateWidgetForColumn(const FArguments & InArgs,const TSharedRef<ITableRow> & TableRow)
```

[Разбор связанной реализации](symbols-0976.md#sym-975823)

<a id="sym-975832"></a>

## UE::Insights::NetworkingProfiler::SNetStatsTableCell::GenerateWidgetForNameColumn

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsTableCell.h, строка 42 · prototype

```
TSharedRef<SWidget> UE::Insights::NetworkingProfiler::SNetStatsTableCell::GenerateWidgetForNameColumn(const FArguments & InArgs,const TSharedRef<ITableRow> & TableRow)
```

[Разбор связанной реализации](symbols-0976.md#sym-975824)

<a id="sym-975833"></a>

## UE::Insights::NetworkingProfiler::SNetStatsTableCell::GenerateWidgetForStatsColumn

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsTableCell.h, строка 43 · prototype

```
TSharedRef<SWidget> UE::Insights::NetworkingProfiler::SNetStatsTableCell::GenerateWidgetForStatsColumn(const FArguments & InArgs,const TSharedRef<ITableRow> & TableRow)
```

[Разбор связанной реализации](symbols-0976.md#sym-975827)

<a id="sym-975834"></a>

## UE::Insights::NetworkingProfiler::SNetStatsTableCell::OnMouseEnter

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsTableCell.h, строка 51 · function

```
void UE::Insights::NetworkingProfiler::SNetStatsTableCell::OnMouseEnter(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 51–55

```
53 Вызывает SCompoundWidget::OnMouseEnter(MyGeometry, MouseEvent)
54 Вызывает SetHoveredCellDelegate.ExecuteIfBound(TablePtr, ColumnPtr, NetEventNodePtr)
```

<a id="sym-975835"></a>

## UE::Insights::NetworkingProfiler::SNetStatsTableCell::OnMouseLeave

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsTableCell.h, строка 62 · function

```
void UE::Insights::NetworkingProfiler::SNetStatsTableCell::OnMouseLeave(const FPointerEvent & MouseEvent)
```

AST · строки 62–66

```
64 Вызывает SCompoundWidget::OnMouseLeave(MouseEvent)
65 Вызывает SetHoveredCellDelegate.ExecuteIfBound(nullptr, nullptr, nullptr)
```

<a id="sym-975836"></a>

## UE::Insights::NetworkingProfiler::SNetStatsTableCell::OnDragEnter

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsTableCell.h, строка 85 · function

```
void UE::Insights::NetworkingProfiler::SNetStatsTableCell::OnDragEnter(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

AST · строки 85–89

```
87 Вызывает SCompoundWidget::OnDragEnter(MyGeometry, DragDropEvent)
88 Вызывает SetHoveredCellDelegate.ExecuteIfBound(TablePtr, ColumnPtr, NetEventNodePtr)
```

<a id="sym-975837"></a>

## UE::Insights::NetworkingProfiler::SNetStatsTableCell::OnDragLeave

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsTableCell.h, строка 96 · function

```
void UE::Insights::NetworkingProfiler::SNetStatsTableCell::OnDragLeave(const FDragDropEvent & DragDropEvent)
```

AST · строки 96–100

```
98 Вызывает SCompoundWidget::OnDragLeave(DragDropEvent)
99 Вызывает SetHoveredCellDelegate.ExecuteIfBound(nullptr, nullptr, nullptr)
```

<a id="sym-975838"></a>

## UE::Insights::NetworkingProfiler::SNetStatsTableCell::GetHintIconVisibility

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsTableCell.h, строка 102 · function

```
EVisibility UE::Insights::NetworkingProfiler::SNetStatsTableCell::GetHintIconVisibility() const
```

AST · строки 102–105

```
104 Возвращает IsHovered() ? EVisibility::Visible : EVisibility::Hidden
```

<a id="sym-975839"></a>

## UE::Insights::NetworkingProfiler::SNetStatsTableCell::GetRowToolTip

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsTableCell.h, строка 107 · prototype

```
TSharedPtr<class IToolTip> UE::Insights::NetworkingProfiler::SNetStatsTableCell::GetRowToolTip(const TSharedRef<ITableRow> & TableRow) const
```

[Разбор связанной реализации](symbols-0976.md#sym-975825)

<a id="sym-975840"></a>

## UE::Insights::NetworkingProfiler::SNetStatsTableCell::GetDisplayName

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsTableCell.h, строка 109 · function

```
FText UE::Insights::NetworkingProfiler::SNetStatsTableCell::GetDisplayName() const
```

Возвращает результат NetEventNodePtr->GetDisplayName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 109–112

```
111 Возвращает NetEventNodePtr->GetDisplayName()
```

<a id="sym-975841"></a>

## UE::Insights::NetworkingProfiler::SNetStatsTableCell::GetExtraDisplayName

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsTableCell.h, строка 114 · function

```
FText UE::Insights::NetworkingProfiler::SNetStatsTableCell::GetExtraDisplayName() const
```

Возвращает результат NetEventNodePtr->GetExtraDisplayName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 114–117

```
116 Возвращает NetEventNodePtr->GetExtraDisplayName()
```

<a id="sym-975842"></a>

## UE::Insights::NetworkingProfiler::SNetStatsTableCell::HasExtraDisplayName

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsTableCell.h, строка 119 · function

```
EVisibility UE::Insights::NetworkingProfiler::SNetStatsTableCell::HasExtraDisplayName() const
```

AST · строки 119–122

```
121 Возвращает NetEventNodePtr->HasExtraDisplayName() ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-975843"></a>

## UE::Insights::NetworkingProfiler::SNetStatsTableCell::GetValueAsText

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsTableCell.h, строка 124 · prototype

```
FText UE::Insights::NetworkingProfiler::SNetStatsTableCell::GetValueAsText() const
```

[Разбор связанной реализации](symbols-0976.md#sym-975826)

<a id="sym-975844"></a>

## UE::Insights::NetworkingProfiler::SNetStatsTableCell::GetColorAndOpacity

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsTableCell.h, строка 126 · function

```
FSlateColor UE::Insights::NetworkingProfiler::SNetStatsTableCell::GetColorAndOpacity() const
```

AST · строки 126–133

```
128 Объявляет — const FLinearColor TextColor = NetEventNodePtr->IsFiltered() ? FLinearColor(1.0f, 1.0f, 1.0f, 0.5f) : FLinearColor(1.0f, 1.0f, 1.0f, 1.0f);
132 Возвращает TextColor
```

<a id="sym-975845"></a>

## UE::Insights::NetworkingProfiler::SNetStatsTableCell::GetExtraColorAndOpacity

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsTableCell.h, строка 135 · function

```
FSlateColor UE::Insights::NetworkingProfiler::SNetStatsTableCell::GetExtraColorAndOpacity() const
```

AST · строки 135–142

```
137 Объявляет — const FLinearColor TextColor = NetEventNodePtr->IsFiltered() ? FLinearColor(0.5f, 0.5f, 0.5f, 0.5f) : FLinearColor(0.5f, 0.5f, 0.5f, 1.0f);
141 Возвращает TextColor
```

<a id="sym-975846"></a>

## UE::Insights::NetworkingProfiler::SNetStatsTableCell::GetStatsColorAndOpacity

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsTableCell.h, строка 144 · function

```
FSlateColor UE::Insights::NetworkingProfiler::SNetStatsTableCell::GetStatsColorAndOpacity() const
```

AST · строки 144–153

```
146 Объявляет — const FLinearColor TextColor = NetEventNodePtr->IsFiltered() ? FLinearColor(1.0f, 1.0f, 1.0f, 0.5f) : NetEventNodePtr->GetAggregatedStats().InstanceCount == 0 ? FLinearColor(1.0f, 1.0f, 1.0f, 0.6f) : FLinearColor(1.0f, 1.0f, 1.0f, 1.0f);
152 Возвращает TextColor
```

<a id="sym-975847"></a>

## UE::Insights::NetworkingProfiler::SNetStatsTableCell::GetShadowColorAndOpacity

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsTableCell.h, строка 155 · function

```
FLinearColor UE::Insights::NetworkingProfiler::SNetStatsTableCell::GetShadowColorAndOpacity() const
```

AST · строки 155–162

```
157 Объявляет — const FLinearColor ShadowColor = NetEventNodePtr->IsFiltered() ? FLinearColor(0.f, 0.f, 0.f, 0.25f) : FLinearColor(0.0f, 0.0f, 0.0f, 0.5f);
161 Возвращает ShadowColor
```

<a id="sym-975848"></a>

## UE::Insights::NetworkingProfiler::SNetStatsTableRow::Construct

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsTableRow.cpp, строка 28 · function

```
BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION void UE::Insights::NetworkingProfiler::SNetStatsTableRow::Construct(const FArguments & InArgs,const TSharedRef<STableViewBase> & InOwnerTableView)
```

AST · строки 28–45

```
30 Записывает в OnShouldBeEnabled значение InArgs._OnShouldBeEnabled
31 Записывает в IsColumnVisibleDelegate значение InArgs._OnIsColumnVisible
32 Записывает в GetColumnOutlineHAlignmentDelegate значение InArgs._OnGetColumnOutlineHAlignmentDelegate
33 Записывает в SetHoveredCellDelegate значение InArgs._OnSetHoveredCell
35 Записывает в HighlightText значение InArgs._HighlightText
37 Записывает в TablePtr значение InArgs._TablePtr
38 Записывает в NetEventNodePtr значение InArgs._NetEventNodePtr
40 Записывает в RowToolTip значение MakeShared<SNetEventTableRowToolTip>(NetEventNodePtr)
42 Вызывает SetEnabled(TAttribute<bool>(this, &SNetStatsTableRow::HandleShouldBeEnabled))
44 Вызывает SMultiColumnTableRow<FNetEventNodePtr>::Construct(SMultiColumnTableRow<FNetEventNodePtr>::FArguments(), InOwnerTableView)
```

<a id="sym-975849"></a>

## UE::Insights::NetworkingProfiler::SNetStatsTableRow::GenerateWidgetForColumn

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsTableRow.cpp, строка 49 · function

```
TSharedRef<SWidget> UE::Insights::NetworkingProfiler::SNetStatsTableRow::GenerateWidgetForColumn(const FName & ColumnId)
```

AST · строки 49–84

```
51 Объявляет — TSharedPtr<FTableColumn> ColumnPtr = TablePtr->FindColumnChecked(ColumnId);
53 Возвращает SNew(SOverlay) .Visibility(EVisibility::SelfHitTestInvisible) +SOverlay::Slot() .Padding(0.0f) [ SNew(SImage) .Image(FInsightsStyle::GetBrush("TreeTable.RowBackground")) .ColorAndOpacity(this, &SNetStatsTableRow::GetBackgroundColorAndOpacity) ] +SOverlay::Slot() .Padding(0.0f) [ SNew(SImage) .Image(this, &SNetStatsTableRow::GetOutlineBrush, ColumnId) .ColorAndOpacity(this, &SNetStatsTableRow::GetOutlineColorAndOpacity) ] +SOverlay::Slot() [ SNew(SNetStatsTableCell, SharedThis(this)) .Visibility(this, &SNetStatsTableRow::IsColumnVisible, ColumnId) .TablePtr(TablePtr) .ColumnPtr(ColumnPtr) .NetEventNodePtr(NetEventNodePtr) .HighlightText(HighlightText) .IsNameColumn(ColumnPtr->IsHierarchy()) .OnSetHoveredCell(this, &SNetStatsTableRow::OnSetHoveredCell) ]
```

<a id="sym-975850"></a>

## UE::Insights::NetworkingProfiler::SNetStatsTableRow::OnDragDetected

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsTableRow.cpp, строка 90 · function

```
END_SLATE_FUNCTION_BUILD_OPTIMIZATION FReply UE::Insights::NetworkingProfiler::SNetStatsTableRow::OnDragDetected(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 90–93

```
92 Возвращает SMultiColumnTableRow<FNetEventNodePtr>::OnDragDetected(MyGeometry, MouseEvent)
```

<a id="sym-975851"></a>

## UE::Insights::NetworkingProfiler::SNetStatsTableRow::GetRowToolTip

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsTableRow.cpp, строка 97 · function

```
TSharedRef<IToolTip> UE::Insights::NetworkingProfiler::SNetStatsTableRow::GetRowToolTip() const
```

Возвращает результат RowToolTip.ToSharedRef без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 97–100

```
99 Возвращает RowToolTip.ToSharedRef()
```

<a id="sym-975852"></a>

## UE::Insights::NetworkingProfiler::SNetStatsTableRow::InvalidateContent

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsTableRow.cpp, строка 104 · function

```
void UE::Insights::NetworkingProfiler::SNetStatsTableRow::InvalidateContent()
```

Передаёт управление RowToolTip->InvalidateWidget без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 104–107

```
106 Вызывает RowToolTip->InvalidateWidget()
```

<a id="sym-975853"></a>

## UE::Insights::NetworkingProfiler::SNetStatsTableRow::GetBackgroundColorAndOpacity

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsTableRow.cpp, строка 111 · function

```
FSlateColor UE::Insights::NetworkingProfiler::SNetStatsTableRow::GetBackgroundColorAndOpacity() const
```

AST · строки 111–114

```
113 Возвращает GetBackgroundColorAndOpacity(NetEventNodePtr->GetAggregatedStats().TotalInclusive)
```

<a id="sym-975854"></a>

## UE::Insights::NetworkingProfiler::SNetStatsTableRow::GetBackgroundColorAndOpacity

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsTableRow.cpp, строка 118 · function

```
FSlateColor UE::Insights::NetworkingProfiler::SNetStatsTableRow::GetBackgroundColorAndOpacity(uint32 Size) const
```

AST · строки 118–125

```
120 Объявляет — const FLinearColor Color = Size > 1000 ? FLinearColor(0.3f, 0.0f, 0.0f, 1.0f) : Size > 100 ? FLinearColor(0.3f, 0.1f, 0.0f, 1.0f) : Size > 10 ? FLinearColor(0.0f, 0.1f, 0.0f, 1.0f) : FLinearColor(0.0f, 0.0f, 0.0f, 1.0f);
124 Возвращает Color
```

<a id="sym-975855"></a>

## UE::Insights::NetworkingProfiler::SNetStatsTableRow::GetOutlineColorAndOpacity

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsTableRow.cpp, строка 129 · function

```
FSlateColor UE::Insights::NetworkingProfiler::SNetStatsTableRow::GetOutlineColorAndOpacity() const
```

Возвращает результат FLinearColor с аргументами 0.0f, 0.0f, 0.0f, 0.0f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 129–132

```
131 Возвращает FLinearColor(0.0f, 0.0f, 0.0f, 0.0f)
```

<a id="sym-975856"></a>

## UE::Insights::NetworkingProfiler::SNetStatsTableRow::GetOutlineBrush

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsTableRow.cpp, строка 136 · function

```
const FSlateBrush * UE::Insights::NetworkingProfiler::SNetStatsTableRow::GetOutlineBrush(const FName ColumnId) const
```

AST · строки 136–144

```
138 Объявляет — EHorizontalAlignment HAlign = HAlign_Center;
139 Если (GetColumnOutlineHAlignmentDelegate.IsBound())
141   Записывает в HAlign значение GetColumnOutlineHAlignmentDelegate.Execute(ColumnId)
143 Возвращает FInsightsStyle::GetOutlineBrush(HAlign)
```

<a id="sym-975857"></a>

## UE::Insights::NetworkingProfiler::SNetStatsTableRow::HandleShouldBeEnabled

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsTableRow.cpp, строка 148 · function

```
bool UE::Insights::NetworkingProfiler::SNetStatsTableRow::HandleShouldBeEnabled() const
```

AST · строки 148–159

```
150 Если (NetEventNodePtr->IsGroup())
152   Возвращает true
154 Если (OnShouldBeEnabled.IsBound())
156   Возвращает OnShouldBeEnabled.Execute(NetEventNodePtr)
158 Возвращает false
```

<a id="sym-975858"></a>

## UE::Insights::NetworkingProfiler::SNetStatsTableRow::IsColumnVisible

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsTableRow.cpp, строка 163 · function

```
EVisibility UE::Insights::NetworkingProfiler::SNetStatsTableRow::IsColumnVisible(const FName ColumnId) const
```

AST · строки 163–171

```
165 Объявляет — EVisibility Result = EVisibility::Collapsed;
166 Если (IsColumnVisibleDelegate.IsBound())
168   Записывает в Result значение IsColumnVisibleDelegate.Execute(ColumnId) ? EVisibility::Visible : EVisibility::Collapsed
170 Возвращает Result
```

<a id="sym-975859"></a>

## UE::Insights::NetworkingProfiler::SNetStatsTableRow::OnSetHoveredCell

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsTableRow.cpp, строка 175 · function

```
void UE::Insights::NetworkingProfiler::SNetStatsTableRow::OnSetHoveredCell(TSharedPtr<FTable> InTablePtr,TSharedPtr<FTableColumn> InColumnPtr,FNetEventNodePtr InNetEventNodePtr)
```

Передаёт управление SetHoveredCellDelegate.ExecuteIfBound с аргументами InTablePtr, InColumnPtr, InNetEventNodePtr. Сам вызов записан как отдельная инструкция.

AST · строки 175–178

```
177 Вызывает SetHoveredCellDelegate.ExecuteIfBound(InTablePtr, InColumnPtr, InNetEventNodePtr)
```

<a id="sym-975860"></a>

## UE::Insights::NetworkingProfiler::DECLARE_DELEGATE_RetVal_OneParam

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsTableRow.h, строка 30 · prototype

```
UE::Insights::NetworkingProfiler::DECLARE_DELEGATE_RetVal_OneParam(bool,FNetEventNodeShouldBeEnabledDelegate,FNetEventNodePtr)
```

Явное объявление · строки 30–30

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FNetEventNodeShouldBeEnabledDelegate,FNetEventNodePtr). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-975861"></a>

## UE::Insights::NetworkingProfiler::DECLARE_DELEGATE_RetVal_OneParam

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsTableRow.h, строка 31 · prototype

```
UE::Insights::NetworkingProfiler::DECLARE_DELEGATE_RetVal_OneParam(bool,FIsColumnVisibleDelegate,const FName)
```

Явное объявление · строки 31–31

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FIsColumnVisibleDelegate,const FName). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-975862"></a>

## UE::Insights::NetworkingProfiler::DECLARE_DELEGATE_RetVal_OneParam

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsTableRow.h, строка 32 · prototype

```
UE::Insights::NetworkingProfiler::DECLARE_DELEGATE_RetVal_OneParam(EHorizontalAlignment,FGetColumnOutlineHAlignmentDelegate,const FName)
```

Явное объявление · строки 32–32

```
Объявляет одноадресный делегат. Аргументы объявления — (EHorizontalAlignment,FGetColumnOutlineHAlignmentDelegate,const FName). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-975863"></a>

## UE::Insights::NetworkingProfiler::DECLARE_DELEGATE_ThreeParams

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsTableRow.h, строка 33 · prototype

```
UE::Insights::NetworkingProfiler::DECLARE_DELEGATE_ThreeParams(FSetHoveredNetEventTableCell,TSharedPtr<FTable>,TSharedPtr<FTableColumn>,FNetEventNodePtr)
```

Явное объявление · строки 33–33

```
Объявляет одноадресный делегат. Аргументы объявления — (FSetHoveredNetEventTableCell,TSharedPtr<FTable>,TSharedPtr<FTableColumn>,FNetEventNodePtr). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:66  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type))
```

<a id="sym-975864"></a>

## UE::Insights::NetworkingProfiler::SNetStatsTableRow::SLATE_BEGIN_ARGS

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsTableRow.h, строка 39 · function

```
UE::Insights::NetworkingProfiler::SNetStatsTableRow::SLATE_BEGIN_ARGS(SNetStatsTableRow)
```

AST · строки 39–39

```
39 Пустое тело функции.
```

<a id="sym-975865"></a>

## UE::Insights::NetworkingProfiler::SNetStatsTableRow::Construct

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsTableRow.h, строка 50 · prototype

```
void UE::Insights::NetworkingProfiler::SNetStatsTableRow::Construct(const FArguments & InArgs,const TSharedRef<STableViewBase> & InOwnerTableView)
```

Реализация для этой записи пока не установлена.

<a id="sym-975866"></a>

## UE::Insights::NetworkingProfiler::SNetStatsTableRow::GenerateWidgetForColumn

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsTableRow.h, строка 52 · prototype

```
TSharedRef<SWidget> UE::Insights::NetworkingProfiler::SNetStatsTableRow::GenerateWidgetForColumn(const FName & ColumnId)
```

[Разбор связанной реализации](symbols-0976.md#sym-975849)

<a id="sym-975867"></a>

## UE::Insights::NetworkingProfiler::SNetStatsTableRow::OnDragDetected

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsTableRow.h, строка 68 · prototype

```
FReply UE::Insights::NetworkingProfiler::SNetStatsTableRow::OnDragDetected(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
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

<a id="sym-975868"></a>

## UE::Insights::NetworkingProfiler::SNetStatsTableRow::GetRowToolTip

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsTableRow.h, строка 70 · prototype

```
TSharedRef<IToolTip> UE::Insights::NetworkingProfiler::SNetStatsTableRow::GetRowToolTip() const
```

[Разбор связанной реализации](symbols-0976.md#sym-975851)

<a id="sym-975869"></a>

## UE::Insights::NetworkingProfiler::SNetStatsTableRow::InvalidateContent

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsTableRow.h, строка 71 · prototype

```
void UE::Insights::NetworkingProfiler::SNetStatsTableRow::InvalidateContent()
```

[Разбор связанной реализации](symbols-0976.md#sym-975852)

<a id="sym-975870"></a>

## UE::Insights::NetworkingProfiler::SNetStatsTableRow::GetBackgroundColorAndOpacity

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsTableRow.h, строка 74 · prototype

```
FSlateColor UE::Insights::NetworkingProfiler::SNetStatsTableRow::GetBackgroundColorAndOpacity() const
```

[Разбор связанной реализации](symbols-0976.md#sym-975853)

<a id="sym-975871"></a>

## UE::Insights::NetworkingProfiler::SNetStatsTableRow::GetBackgroundColorAndOpacity

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsTableRow.h, строка 75 · prototype

```
FSlateColor UE::Insights::NetworkingProfiler::SNetStatsTableRow::GetBackgroundColorAndOpacity(uint32 Size) const
```

[Разбор связанной реализации](symbols-0976.md#sym-975854)

<a id="sym-975872"></a>

## UE::Insights::NetworkingProfiler::SNetStatsTableRow::GetOutlineColorAndOpacity

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsTableRow.h, строка 76 · prototype

```
FSlateColor UE::Insights::NetworkingProfiler::SNetStatsTableRow::GetOutlineColorAndOpacity() const
```

[Разбор связанной реализации](symbols-0976.md#sym-975855)

<a id="sym-975873"></a>

## UE::Insights::NetworkingProfiler::SNetStatsTableRow::GetOutlineBrush

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsTableRow.h, строка 77 · prototype

```
const FSlateBrush * UE::Insights::NetworkingProfiler::SNetStatsTableRow::GetOutlineBrush(const FName ColumnId) const
```

[Разбор связанной реализации](symbols-0976.md#sym-975856)

<a id="sym-975874"></a>

## UE::Insights::NetworkingProfiler::SNetStatsTableRow::HandleShouldBeEnabled

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsTableRow.h, строка 78 · prototype

```
bool UE::Insights::NetworkingProfiler::SNetStatsTableRow::HandleShouldBeEnabled() const
```

[Разбор связанной реализации](symbols-0976.md#sym-975857)

<a id="sym-975875"></a>

## UE::Insights::NetworkingProfiler::SNetStatsTableRow::IsColumnVisible

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsTableRow.h, строка 79 · prototype

```
EVisibility UE::Insights::NetworkingProfiler::SNetStatsTableRow::IsColumnVisible(const FName ColumnId) const
```

[Разбор связанной реализации](symbols-0976.md#sym-975858)

<a id="sym-975876"></a>

## UE::Insights::NetworkingProfiler::SNetStatsTableRow::OnSetHoveredCell

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsTableRow.h, строка 80 · prototype

```
void UE::Insights::NetworkingProfiler::SNetStatsTableRow::OnSetHoveredCell(TSharedPtr<FTable> InTablePtr,TSharedPtr<FTableColumn> InColumnPtr,FNetEventNodePtr InNetEventNodePtr)
```

[Разбор связанной реализации](symbols-0976.md#sym-975859)

<a id="sym-975877"></a>

## UE::Insights::NetworkingProfiler::SNetStatsView::SNetStatsView

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsView.cpp, строка 42 · function

```
UE::Insights::NetworkingProfiler::SNetStatsView::SNetStatsView()
```

AST · строки 42–63

```
43 Инициализирует — : ProfilerWindowWeakPtr() , Table(MakeShared<FTable>()) , bExpansionSaved(false) , bFilterOutZeroCountEvents(false) , GroupingMode(ENetEventGroupingMode::Flat) , AvailableSorters() , CurrentSorter(nullptr) , ColumnBeingSorted(GetDefaultColumnBeingSorted()) , ColumnSortMode(GetDefaultColumnSortMode()) , NextTimestamp(0) , ObjectsChangeCount(0) , GameInstanceIndex(0) , ConnectionIndex(0) , ConnectionMode(TraceServices::ENetProfilerConnectionMode::Outgoing) , StatsPacketStartIndex(0) , StatsPacketEndIndex(0) , StatsStartPosition(0) , StatsEndPosition(0)
62 Вызывает FMemory::Memset(bNetEventTypeIsVisible, 1)
```

<a id="sym-975878"></a>

## UE::Insights::NetworkingProfiler::SNetStatsView::~SNetStatsView

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsView.cpp, строка 67 · function

```
UE::Insights::NetworkingProfiler::SNetStatsView::~SNetStatsView()
```

AST · строки 67–76

```
70 Если (FInsightsManager::Get().IsValid())
72   Вызывает FInsightsManager::Get()->GetSessionChangedEvent().RemoveAll(this)
75 Вызывает Session.Reset()
```

<a id="sym-975879"></a>

## UE::Insights::NetworkingProfiler::SNetStatsView::Construct

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsView.cpp, строка 81 · function

```
BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION void UE::Insights::NetworkingProfiler::SNetStatsView::Construct(const FArguments & InArgs,TSharedRef<SNetworkingProfilerWindow> InProfilerWindow)
```

AST · строки 81–232

```
83 Записывает в ProfilerWindowWeakPtr значение InProfilerWindow
85 Вызывает SAssignNew(ExternalScrollbar, SScrollBar) .AlwaysShowScrollbar(true)
88 Операция — ChildSlot [ SNew(SVerticalBox) + SVerticalBox::Slot() .VAlign(VAlign_Center) .AutoHeight() .Padding(2.0f, 2.0f, 2.0f, 2.0f) [ SNew(SVerticalBox) + SVerticalBox::Slot() .VAlign(VAlign_Center) .Padding(2.0f) .AutoHeight() [ SNew(SHorizontalBox) // Search box + SHorizontalBox::Slot() .Padding(2.0f) .FillWidth(1.0f) .VAlign(VAlign_Center) [ SAssignNew(SearchBox, SSearchBox) .HintText(LOCTEXT("SearchBoxHint", "Search net events or groups")) .OnTextChanged(this, &SNetStatsView::SearchBox_OnTextChanged) .IsEnabled(this, &SNetStatsView::SearchBox_IsEnabled) .ToolTipText(LOCTEXT("FilterSearchHint", "Type here to search net events or groups")) ] // Filter out net event types with zero instance count + SHorizontalBox::Slot() .Padding(2.0f) .AutoWidth() .VAlign(VAlign_Center) [ SNew(SCheckBox) .Style(FAppStyle::Get(), "ToggleButtonCheckbox") .HAlign(HAlign_Center) .Padding(3.0f) .OnCheckStateChanged(this, &SNetStatsView::FilterOutZeroCountEvents_OnCheckStateChanged) .IsChecked(this, &SNetStatsView::FilterOutZeroCountEvents_IsChecked) .ToolTipText(LOCTEXT("FilterOutZeroCountEvents_Tooltip", "Filter out the net event types having zero total instance count (aggregated stats).")) [ SNew(SImage) .Image(FInsightsStyle::Get().GetBrush("Icons.ZeroCountFilter")) ] ] ] // Group by + SVerticalBox::Slot() .VAlign(VAlign_Center) .Padding(2.0f) .AutoHeight() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .Padding(0.0f, 0.0f, 4.0f, 0.0f) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(LOCTEXT("GroupByText", "Group by")) ] + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(SBox) .MinDesiredWidth(128.0f) [ SAssignNew(GroupByComboBox, SComboBox<TSharedPtr<ENetEventGroupingMode>>) .ToolTipText(this, &SNetStatsView::GroupBy_GetSelectedTooltipText) .OptionsSource(&GroupByOptionsSource) .OnSelectionChanged(this, &SNetStatsView::GroupBy_OnSelectionChanged) .OnGenerateWidget(this, &SNetStatsView::GroupBy_OnGenerateWidget) [ SNew(STextBlock) .Text(this, &SNetStatsView::GroupBy_GetSelectedText) ] ] ] ] ] // Tree view + SVerticalBox::Slot() .FillHeight(1.0f) .Padding(0.0f, 2.0f, 0.0f, 0.0f) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .FillWidth(1.0f) .Padding(0.0f) [ SAssignNew(TreeView, STreeView<FNetEventNodePtr>) .ExternalScrollbar(ExternalScrollbar) .SelectionMode(ESelectionMode::Multi) .TreeItemsSource(&FilteredGroupNodes) .OnGetChildren(this, &SNetStatsView::TreeView_OnGetChildren) .OnGenerateRow(this, &SNetStatsView::TreeView_OnGenerateRow) .OnSelectionChanged(this, &SNetStatsView::TreeView_OnSelectionChanged) .OnMouseButtonDoubleClick(this, &SNetStatsView::TreeView_OnMouseButtonDoubleClick) .OnContextMenuOpening(FOnContextMenuOpening::CreateSP(this, &SNetStatsView::TreeView_GetMenuContent)) .HeaderRow ( SAssignNew(TreeViewHeaderRow, SHeaderRow) .Visibility(EVisibility::Visible) ) ] + SHorizontalBox::Slot() .AutoWidth() .Padding(0.0f) [ SNew(SBox) .WidthOverride(FOptionalSize(13.0f)) [ ExternalScrollbar.ToSharedRef() ] ] ] ]
217 Вызывает InitializeAndShowHeaderColumns()
220 Записывает в TextFilter значение MakeShared<FNetEventNodeTextFilter>(FNetEventNodeTextFilter::FItemToStringArray::CreateSP(this, &SNetStatsView::HandleItemToStringArray))
221 Записывает в Filters значение MakeShared<FNetEventNodeFilterCollection>()
222 Вызывает Filters->Add(TextFilter)
224 Вызывает CreateGroupByOptionsSources()
225 Вызывает CreateSortings()
228 Вызывает FInsightsManager::Get()->GetSessionChangedEvent().AddSP(this, &SNetStatsView::InsightsManager_OnSessionChanged)
231 Вызывает InsightsManager_OnSessionChanged()
```

<a id="sym-975880"></a>

## UE::Insights::NetworkingProfiler::SNetStatsView::TreeView_GetMenuContent

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsView.cpp, строка 237 · function

```
END_SLATE_FUNCTION_BUILD_OPTIMIZATION TSharedPtr<SWidget> UE::Insights::NetworkingProfiler::SNetStatsView::TreeView_GetMenuContent()
```

AST · строки 237–292

```
239 Объявляет — const TArray<FNetEventNodePtr> SelectedNodes = TreeView->GetSelectedItems();
240 Объявляет — const int32 NumSelectedNodes = SelectedNodes.Num();
241 Объявляет — FNetEventNodePtr SelectedNode = NumSelectedNodes ? SelectedNodes[0] : nullptr;
243 Объявляет — FText SelectionStr;
244 Если (NumSelectedNodes == 0)
246   Записывает в SelectionStr значение LOCTEXT("NothingSelected", "Nothing selected")
248 Иначе
248   Если (NumSelectedNodes == 1)
250     Объявляет — FString ItemName = SelectedNode->GetName().ToString();
251     Объявляет — const int32 MaxStringLen = 64;
252     Если (ItemName.Len() > MaxStringLen)
254       Записывает в ItemName значение ItemName.Left(MaxStringLen) + TEXT("...")
256     Записывает в SelectionStr значение FText::FromString(ItemName)
258   Иначе
260     Записывает в SelectionStr значение FText::Format(LOCTEXT("MultipleSelection_Fmt", "{0} selected items"), FText::AsNumber(NumSelectedNodes))
263 Объявляет — const bool bShouldCloseWindowAfterMenuSelection = true;
264 Объявляет — FMenuBuilder MenuBuilder(bShouldCloseWindowAfterMenuSelection, NULL);
267 Вызывает MenuBuilder.BeginSection("Selection", LOCTEXT("ContextMenu_Section_Selection", "Selection"))
269 Операция — struct FLocal { static bool ReturnFalse() { return false; } }
277 Объявляет — FUIAction DummyUIAction;
278 Записывает в DummyUIAction.CanExecuteAction значение FCanExecuteAction::CreateStatic(&FLocal::ReturnFalse)
279 Вызывает MenuBuilder.AddMenuEntry ( SelectionStr, LOCTEXT("ContextMenu_Selection", "Currently selected items"), FSlateIcon(), DummyUIAction, NAME_None, EUserInterfaceActionType::Button )
289 Вызывает MenuBuilder.EndSection()
291 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-975881"></a>

## UE::Insights::NetworkingProfiler::SNetStatsView::TreeView_GetMenuContent::FLocal::ReturnFalse

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsView.cpp, строка 271 · function

```
bool UE::Insights::NetworkingProfiler::SNetStatsView::TreeView_GetMenuContent::FLocal::ReturnFalse()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 271–274

```
273 Возвращает false
```

<a id="sym-975882"></a>

## UE::Insights::NetworkingProfiler::SNetStatsView::TreeView_BuildSortByMenu

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsView.cpp, строка 296 · function

```
void UE::Insights::NetworkingProfiler::SNetStatsView::TreeView_BuildSortByMenu(FMenuBuilder & MenuBuilder)
```

AST · строки 296–361

```
298 Вызывает MenuBuilder.BeginSection("SortColumn", LOCTEXT("ContextMenu_Section_SortColumn", "Sort Column"))
300 Перебор — for (const TSharedRef<FTableColumn>& ColumnRef : Table->GetColumns())
302   Объявляет — const FTableColumn& Column = *ColumnRef;
304   Если (Column.IsVisible() && Column.CanBeSorted())
306     Объявляет — FUIAction Action_SortByColumn ( FExecuteAction::CreateSP(this, &SNetStatsView::ContextMenu_SortByColumn_Execute, Column.GetId()), FCanExecuteAction::CreateSP(this, &SNetStatsView::ContextMenu_SortByColumn_CanExecute, Column.GetId()), FIsActionChecked::CreateSP(this, &SNetStatsView::ContextMenu_SortByColumn_IsChecked, Column.GetId()) );
312     Вызывает MenuBuilder.AddMenuEntry ( Column.GetTitleName(), Column.GetDescription(), FSlateIcon(), Action_SortByColumn, NAME_None, EUserInterfaceActionType::RadioButton )
324 Вызывает MenuBuilder.EndSection()
326 Вызывает MenuBuilder.BeginSection("SortMode", LOCTEXT("ContextMenu_Section_SortMode", "Sort Mode"))
328 Объявляет — FUIAction Action_SortAscending ( FExecuteAction::CreateSP(this, &SNetStatsView::ContextMenu_SortMode_Execute, EColumnSortMode::Ascending), FCanExecuteAction::CreateSP(this, &SNetStatsView::ContextMenu_SortMode_CanExecute, EColumnSortMode::Ascending), FIsActionChecked::CreateSP(this, &SNetStatsView::ContextMenu_SortMode_IsChecked, EColumnSortMode::Ascending) );
334 Вызывает MenuBuilder.AddMenuEntry ( LOCTEXT("ContextMenu_SortAscending", "Sort Ascending"), LOCTEXT("ContextMenu_SortAscending_Desc", "Sorts ascending."), FSlateIcon(FAppStyle::Get().GetStyleSetName(), "Icons.SortUp"), Action_SortAscending, NAME_None, EUserInterfaceActionType::RadioButton )
344 Объявляет — FUIAction Action_SortDescending ( FExecuteAction::CreateSP(this, &SNetStatsView::ContextMenu_SortMode_Execute, EColumnSortMode::Descending), FCanExecuteAction::CreateSP(this, &SNetStatsView::ContextMenu_SortMode_CanExecute, EColumnSortMode::Descending), FIsActionChecked::CreateSP(this, &SNetStatsView::ContextMenu_SortMode_IsChecked, EColumnSortMode::Descending) );
350 Вызывает MenuBuilder.AddMenuEntry ( LOCTEXT("ContextMenu_SortDescending", "Sort Descending"), LOCTEXT("ContextMenu_SortDescending_Desc", "Sorts descending."), FSlateIcon(FAppStyle::Get().GetStyleSetName(), "Icons.SortDown"), Action_SortDescending, NAME_None, EUserInterfaceActionType::RadioButton )
360 Вызывает MenuBuilder.EndSection()
```

<a id="sym-975883"></a>

## UE::Insights::NetworkingProfiler::SNetStatsView::TreeView_BuildViewColumnMenu

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsView.cpp, строка 365 · function

```
void UE::Insights::NetworkingProfiler::SNetStatsView::TreeView_BuildViewColumnMenu(FMenuBuilder & MenuBuilder)
```

AST · строки 365–391

```
367 Вызывает MenuBuilder.BeginSection("Columns", LOCTEXT("ContextMenu_Section_Columns", "Columns"))
369 Перебор — for (const TSharedRef<FTableColumn>& ColumnRef : Table->GetColumns())
371   Объявляет — const FTableColumn& Column = *ColumnRef;
373   Объявляет — FUIAction Action_ToggleColumn ( FExecuteAction::CreateSP(this, &SNetStatsView::ToggleColumnVisibility, Column.GetId()), FCanExecuteAction::CreateSP(this, &SNetStatsView::CanToggleColumnVisibility, Column.GetId()), FIsActionChecked::CreateSP(this, &SNetStatsView::IsColumnVisible, Column.GetId()) );
379   Вызывает MenuBuilder.AddMenuEntry ( Column.GetTitleName(), Column.GetDescription(), FSlateIcon(), Action_ToggleColumn, NAME_None, EUserInterfaceActionType::ToggleButton )
390 Вызывает MenuBuilder.EndSection()
```

<a id="sym-975884"></a>

## UE::Insights::NetworkingProfiler::SNetStatsView::InitializeAndShowHeaderColumns

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsView.cpp, строка 395 · function

```
void UE::Insights::NetworkingProfiler::SNetStatsView::InitializeAndShowHeaderColumns()
```

AST · строки 395–410

```
398 Объявляет — TArray<TSharedRef<FTableColumn>> Columns;
399 Вызывает FNetStatsViewColumnFactory::CreateNetStatsViewColumns(Columns)
400 Вызывает Table->SetColumns(Columns)
403 Перебор — for (const TSharedRef<FTableColumn>& ColumnRef : Table->GetColumns())
405   Если (ColumnRef->ShouldBeVisible())
407     Вызывает ShowColumn(ColumnRef->GetId())
```

<a id="sym-975885"></a>

## UE::Insights::NetworkingProfiler::SNetStatsView::GetColumnHeaderText

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsView.cpp, строка 414 · function

```
FText UE::Insights::NetworkingProfiler::SNetStatsView::GetColumnHeaderText(const FName ColumnId) const
```

AST · строки 414–418

```
416 Объявляет — const FTableColumn& Column = *Table->FindColumnChecked(ColumnId);
417 Возвращает Column.GetShortName()
```

<a id="sym-975886"></a>

## UE::Insights::NetworkingProfiler::SNetStatsView::TreeViewHeaderRow_GenerateColumnMenu

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsView.cpp, строка 422 · function

```
TSharedRef<SWidget> UE::Insights::NetworkingProfiler::SNetStatsView::TreeViewHeaderRow_GenerateColumnMenu(const FTableColumn & Column)
```

AST · строки 422–538

```
424 Объявляет — const bool bShouldCloseWindowAfterMenuSelection = true;
425 Объявляет — FMenuBuilder MenuBuilder(bShouldCloseWindowAfterMenuSelection, NULL);
427 Вызывает MenuBuilder.BeginSection("Sorting", LOCTEXT("ContextMenu_Section_Sorting", "Sorting"))
429 Если (Column.CanBeSorted())
431   Объявляет — FUIAction Action_SortAscending ( FExecuteAction::CreateSP(this, &SNetStatsView::HeaderMenu_SortMode_Execute, Column.GetId(), EColumnSortMode::Ascending), FCanExecuteAction::CreateSP(this, &SNetStatsView::HeaderMenu_SortMode_CanExecute, Column.GetId(), EColumnSortMode::Ascending), FIsActionChecked::CreateSP(this, &SNetStatsView::HeaderMenu_SortMode_IsChecked, Column.GetId(), EColumnSortMode::Ascending) );
437   Вызывает MenuBuilder.AddMenuEntry ( FText::Format(LOCTEXT("ContextMenu_SortAscending_Fmt", "Sort Ascending (by {0})"), Column.GetTitleName()), FText::Format(LOCTEXT("ContextMenu_SortAscending_Desc_Fmt", "Sorts ascending by {0}."), Column.GetTitleName()), FSlateIcon(FAppStyle::Get().GetStyleSetName(), "Icons.SortUp"), Action_SortAscending, NAME_None, EUserInterfaceActionType::RadioButton )
447   Объявляет — FUIAction Action_SortDescending ( FExecuteAction::CreateSP(this, &SNetStatsView::HeaderMenu_SortMode_Execute, Column.GetId(), EColumnSortMode::Descending), FCanExecuteAction::CreateSP(this, &SNetStatsView::HeaderMenu_SortMode_CanExecute, Column.GetId(), EColumnSortMode::Descending), FIsActionChecked::CreateSP(this, &SNetStatsView::HeaderMenu_SortMode_IsChecked, Column.GetId(), EColumnSortMode::Descending) );
453   Вызывает MenuBuilder.AddMenuEntry ( FText::Format(LOCTEXT("ContextMenu_SortDescending_Fmt", "Sort Descending (by {0})"), Column.GetTitleName()), FText::Format(LOCTEXT("ContextMenu_SortDescending_Desc_Fmt", "Sorts descending by {0}."), Column.GetTitleName()), FSlateIcon(FAppStyle::Get().GetStyleSetName(), "Icons.SortDown"), Action_SortDescending, NAME_None, EUserInterfaceActionType::RadioButton )
464 Вызывает MenuBuilder.AddSubMenu ( LOCTEXT("ContextMenu_SortBy_SubMenu", "Sort By"), LOCTEXT("ContextMenu_SortBy_SubMenu_Desc", "Sorts by a column."), FNewMenuDelegate::CreateSP(this, &SNetStatsView::TreeView_BuildSortByMenu), false, FSlateIcon(FInsightsStyle::GetStyleSetName(), "Icons.SortBy") )
473 Вызывает MenuBuilder.EndSection()
475 Вызывает MenuBuilder.BeginSection("ColumnVisibility", LOCTEXT("ContextMenu_Section_ColumnVisibility", "Column Visibility"))
477 Если (Column.CanBeHidden())
480   Объявляет — FUIAction Action_HideColumn ( FExecuteAction::CreateSP(this, &SNetStatsView::HideColumn, Column.GetId()), FCanExecuteAction::CreateSP(this, &SNetStatsView::CanHideColumn, Column.GetId()) );
485   Вызывает MenuBuilder.AddMenuEntry ( LOCTEXT("ContextMenu_HideColumn", "Hide"), LOCTEXT("ContextMenu_HideColumn_Desc", "Hides the selected column."), FSlateIcon(), Action_HideColumn, NAME_None, EUserInterfaceActionType::Button )
496 Вызывает MenuBuilder.AddSubMenu ( LOCTEXT("ContextMenu_ViewColumn_SubMenu", "View Column"), LOCTEXT("ContextMenu_ViewColumn_SubMenu_Desc", "Hides or shows columns."), FNewMenuDelegate::CreateSP(this, &SNetStatsView::TreeView_BuildViewColumnMenu), false, FSlateIcon(FInsightsStyle::GetStyleSetName(), "Icons.ViewColumn") )
505 Объявляет — FUIAction Action_ShowAllColumns ( FExecuteAction::CreateSP(this, &SNetStatsView::ContextMenu_ShowAllColumns_Execute), FCanExecuteAction::CreateSP(this, &SNetStatsView::ContextMenu_ShowAllColumns_CanExecute) );
510 Вызывает MenuBuilder.AddMenuEntry ( LOCTEXT("ContextMenu_ShowAllColumns", "Show All Columns"), LOCTEXT("ContextMenu_ShowAllColumns_Desc", "Resets tree view to show all columns."), FSlateIcon(FInsightsStyle::GetStyleSetName(), "Icons.ResetColumn"), Action_ShowAllColumns, NAME_None, EUserInterfaceActionType::Button )
520 Объявляет — FUIAction Action_ResetColumns ( FExecuteAction::CreateSP(this, &SNetStatsView::ContextMenu_ResetColumns_Execute), FCanExecuteAction::CreateSP(this, &SNetStatsView::ContextMenu_ResetColumns_CanExecute) );
525 Вызывает MenuBuilder.AddMenuEntry ( LOCTEXT("ContextMenu_ResetColumns", "Reset Columns to Default"), LOCTEXT("ContextMenu_ResetColumns_Desc", "Resets columns to default."), FSlateIcon(FInsightsStyle::GetStyleSetName(), "Icons.ResetColumn"), Action_ResetColumns, NAME_None, EUserInterfaceActionType::Button )
535 Вызывает MenuBuilder.EndSection()
537 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-975887"></a>

## UE::Insights::NetworkingProfiler::SNetStatsView::InsightsManager_OnSessionChanged

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsView.cpp, строка 542 · function

```
void UE::Insights::NetworkingProfiler::SNetStatsView::InsightsManager_OnSessionChanged()
```

AST · строки 542–554

```
544 Объявляет — TSharedPtr<const TraceServices::IAnalysisSession> NewSession = FInsightsManager::Get()->GetSession();
545 Если (NewSession != Session)
547   Записывает в Session значение NewSession
548   Вызывает Reset()
550 Иначе
552   Вызывает UpdateTree()
```

<a id="sym-975888"></a>

## UE::Insights::NetworkingProfiler::SNetStatsView::UpdateTree

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsView.cpp, строка 558 · function

```
void UE::Insights::NetworkingProfiler::SNetStatsView::UpdateTree()
```

AST · строки 558–582

```
560 Объявляет — FStopwatch Stopwatch;
561 Вызывает Stopwatch.Start()
563 Вызывает CreateGroups()
565 Вызывает Stopwatch.Update()
566 Объявляет — const double Time1 = Stopwatch.GetAccumulatedTime();
568 Вызывает SortTreeNodes()
570 Вызывает Stopwatch.Update()
571 Объявляет — const double Time2 = Stopwatch.GetAccumulatedTime();
573 Вызывает ApplyFiltering()
575 Вызывает Stopwatch.Stop()
576 Объявляет — const double TotalTime = Stopwatch.GetAccumulatedTime();
577 Если (TotalTime > 0.1)
579   Вызывает UE_LOGF(LogNetworkingProfiler, Log, "[NetStats] Tree view updated in %.3fs (%d events) --> G:%.3fs + S:%.3fs + F:%.3fs", TotalTime, NetEventNodes.Num(), Time1, Time2 - Time1, TotalTime - Time2)
```

<a id="sym-975889"></a>

## UE::Insights::NetworkingProfiler::SNetStatsView::ApplyFiltering

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsView.cpp, строка 586 · function

```
void UE::Insights::NetworkingProfiler::SNetStatsView::ApplyFiltering()
```

AST · строки 586–659

```
588 Вызывает FilteredGroupNodes.Reset()
591 Объявляет — const int32 NumGroups = GroupNodes.Num();
592 Цикл — for (int32 GroupIndex = 0; GroupIndex < NumGroups; ++GroupIndex)
594   Объявляет — FNetEventNodePtr& GroupPtr = GroupNodes[GroupIndex];
595   Вызывает GroupPtr->ClearFilteredChildren()
596   Объявляет — const bool bIsGroupVisible = Filters->PassesAllFilters(GroupPtr);
598   Объявляет — const TArray<FBaseTreeNodePtr>& GroupChildren = GroupPtr->GetChildren();
599   Объявляет — int32 NumVisibleChildren = 0;
600   Перебор — for (const FBaseTreeNodePtr& ChildPtr : GroupChildren)
602     Объявляет — const FNetEventNodePtr& NodePtr = StaticCastSharedPtr<FNetEventNode, FBaseTreeNode>(ChildPtr);
604     Объявляет — const bool bIsChildVisible = (!bFilterOutZeroCountEvents || NodePtr->GetAggregatedStats().InstanceCount > 0) && bNetEventTypeIsVisible[static_cast<int>(NodePtr->GetType())] && Filters->PassesAllFilters(NodePtr);
607     Если (bIsChildVisible)
610       Вызывает GroupPtr->AddFilteredChild(NodePtr)
611       Операция — NumVisibleChildren++
615   Если (bIsGroupVisible || NumVisibleChildren > 0)
618     Вызывает FilteredGroupNodes.Add(GroupPtr)
619     Вызывает GroupPtr->SetExpansion(true)
621   Иначе
623     Вызывает GroupPtr->SetExpansion(false)
628 Объявляет — const bool bNonEmptyTextFilter = !TextFilter->GetRawFilterText().IsEmpty();
629 Если (bNonEmptyTextFilter)
631   Если (!bExpansionSaved)
633     Вызывает ExpandedNodes.Empty()
634     Вызывает TreeView->GetExpandedItems(ExpandedNodes)
635     Записывает в bExpansionSaved значение true
638   Перебор — for (const FNetEventNodePtr& GroupPtr : FilteredGroupNodes)
640     Вызывает TreeView->SetItemExpansion(GroupPtr, GroupPtr->IsExpanded())
643 Иначе
645   Если (bExpansionSaved)
648     Вызывает TreeView->ClearExpandedItems()
649     Цикл — for (auto It = ExpandedNodes.CreateConstIterator(); It; ++It)
651       Вызывает TreeView->SetItemExpansion(*It, true)
653     Записывает в bExpansionSaved значение false
658 Вызывает TreeView->RequestTreeRefresh()
```

<a id="sym-975890"></a>

## UE::Insights::NetworkingProfiler::SNetStatsView::HandleItemToStringArray

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsView.cpp, строка 663 · function

```
void UE::Insights::NetworkingProfiler::SNetStatsView::HandleItemToStringArray(const FNetEventNodePtr & FNetEventNodePtr,TArray<FString> & OutSearchStrings) const
```

AST · строки 663–666

```
665 Вызывает OutSearchStrings.Add(FNetEventNodePtr->GetName().GetPlainNameString())
```

<a id="sym-975891"></a>

## UE::Insights::NetworkingProfiler::SNetStatsView::GetToggleButtonForNetEventType

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsView.cpp, строка 670 · function

```
TSharedRef<SWidget> UE::Insights::NetworkingProfiler::SNetStatsView::GetToggleButtonForNetEventType(const ENetEventNodeType NodeType)
```

AST · строки 670–698

```
672 Возвращает SNew(SCheckBox) .Style(FAppStyle::Get(), "ToggleButtonCheckbox") .Padding(FMargin(4.0f, 2.0f, 4.0f, 2.0f)) .HAlign(HAlign_Center) .OnCheckStateChanged(this, &SNetStatsView::FilterByNetEventType_OnCheckStateChanged, NodeType) .IsChecked(this, &SNetStatsView::FilterByNetEventType_IsChecked, NodeType) .ToolTipText(NetEventNodeTypeHelper::ToDescription(NodeType)) [ SNew(SHorizontalBox) //+ SHorizontalBox::Slot() //.Padding(0.0f, 0.0f, 2.0f, 0.0f) //.AutoWidth() //.VAlign(VAlign_Center) //[ // SNew(SImage) // .Image(NetEventNodeTypeHelper::GetIconForNetEventNodeType(NodeType)) //] + SHorizontalBox::Slot() .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(NetEventNodeTypeHelper::ToText(NodeType)) ] ]
```

<a id="sym-975892"></a>

## UE::Insights::NetworkingProfiler::SNetStatsView::FilterOutZeroCountEvents_OnCheckStateChanged

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsView.cpp, строка 702 · function

```
void UE::Insights::NetworkingProfiler::SNetStatsView::FilterOutZeroCountEvents_OnCheckStateChanged(ECheckBoxState NewState)
```

AST · строки 702–706

```
704 Записывает в bFilterOutZeroCountEvents значение (NewState == ECheckBoxState::Checked)
705 Вызывает ApplyFiltering()
```

<a id="sym-975893"></a>

## UE::Insights::NetworkingProfiler::SNetStatsView::FilterOutZeroCountEvents_IsChecked

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsView.cpp, строка 710 · function

```
ECheckBoxState UE::Insights::NetworkingProfiler::SNetStatsView::FilterOutZeroCountEvents_IsChecked() const
```

Выбирает возвращаемое выражение по условию bFilterOutZeroCountEvents. При истинном условии вычисляется ECheckBoxState::Checked, при ложном — ECheckBoxState::Unchecked.

AST · строки 710–713

```
712 Возвращает bFilterOutZeroCountEvents ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-975894"></a>

## UE::Insights::NetworkingProfiler::SNetStatsView::FilterByNetEventType_OnCheckStateChanged

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsView.cpp, строка 717 · function

```
void UE::Insights::NetworkingProfiler::SNetStatsView::FilterByNetEventType_OnCheckStateChanged(ECheckBoxState NewState,const ENetEventNodeType InStatType)
```

AST · строки 717–721

```
719 Записывает в bNetEventTypeIsVisible[static_cast<int>(InStatType)] значение (NewState == ECheckBoxState::Checked)
720 Вызывает ApplyFiltering()
```

<a id="sym-975895"></a>

## UE::Insights::NetworkingProfiler::SNetStatsView::FilterByNetEventType_IsChecked

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsView.cpp, строка 725 · function

```
ECheckBoxState UE::Insights::NetworkingProfiler::SNetStatsView::FilterByNetEventType_IsChecked(const ENetEventNodeType InStatType) const
```

AST · строки 725–728

```
727 Возвращает bNetEventTypeIsVisible[static_cast<int>(InStatType)] ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-975896"></a>

## UE::Insights::NetworkingProfiler::SNetStatsView::TreeView_Refresh

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsView.cpp, строка 734 · function

```
void UE::Insights::NetworkingProfiler::SNetStatsView::TreeView_Refresh()
```

AST · строки 734–740

```
736 Если (TreeView.IsValid())
738   Вызывает TreeView->RequestTreeRefresh()
```

<a id="sym-975897"></a>

## UE::Insights::NetworkingProfiler::SNetStatsView::TreeView_OnSelectionChanged

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsView.cpp, строка 744 · function

```
void UE::Insights::NetworkingProfiler::SNetStatsView::TreeView_OnSelectionChanged(FNetEventNodePtr SelectedItem,ESelectInfo::Type SelectInfo)
```

AST · строки 744–754

```
746 Если (SelectInfo != ESelectInfo::Direct)
748   Объявляет — TArray<FNetEventNodePtr> SelectedItems = TreeView->GetSelectedItems();
749   Если (SelectedItems.Num() == 1 && !SelectedItems[0]->IsGroup())
```

<a id="sym-975898"></a>

## UE::Insights::NetworkingProfiler::SNetStatsView::TreeView_OnGetChildren

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsView.cpp, строка 758 · function

```
void UE::Insights::NetworkingProfiler::SNetStatsView::TreeView_OnGetChildren(FNetEventNodePtr InParent,TArray<FNetEventNodePtr> & OutChildren)
```

AST · строки 758–766

```
760 Объявляет — const TArray<FBaseTreeNodePtr>& Children = InParent->GetFilteredChildren();
761 Вызывает OutChildren.Reset(Children.Num())
762 Перебор — for (const FBaseTreeNodePtr& Child : Children)
764   Вызывает OutChildren.Add(StaticCastSharedPtr<FNetEventNode, FBaseTreeNode>(Child))
```

<a id="sym-975899"></a>

## UE::Insights::NetworkingProfiler::SNetStatsView::TreeView_OnMouseButtonDoubleClick

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsView.cpp, строка 770 · function

```
void UE::Insights::NetworkingProfiler::SNetStatsView::TreeView_OnMouseButtonDoubleClick(FNetEventNodePtr NetEventNodePtr)
```

AST · строки 770–797

```
772 Если (NetEventNodePtr->IsGroup())
774   Объявляет — const bool bIsGroupExpanded = TreeView->IsItemExpanded(NetEventNodePtr);
775   Вызывает TreeView->SetItemExpansion(NetEventNodePtr, !bIsGroupExpanded)
777 Иначе
779   Объявляет — TSharedPtr<SNetworkingProfilerWindow> ProfilerWindow = GetProfilerWindow();
780   Объявляет — TSharedPtr<SPacketContentView> PacketContentView = ProfilerWindow.IsValid() ? ProfilerWindow->GetPacketContentView() : nullptr;
781   Если (PacketContentView.IsValid())
783     Объявляет — const uint32 EventTypeIndex = NetEventNodePtr->GetEventTypeIndex();
784     Объявляет — const uint32 FilterEventTypeIndex = PacketContentView->GetFilterEventTypeIndex();
786     Если (EventTypeIndex == FilterEventTypeIndex && PacketContentView->IsFilterByEventTypeEnabled())
788       Вызывает PacketContentView->DisableFilterEventType()
790     Иначе
792       Вызывает PacketContentView->EnableFilterEventType(EventTypeIndex)
```

<a id="sym-975900"></a>

## UE::Insights::NetworkingProfiler::SNetStatsView::TreeView_OnGenerateRow

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsView.cpp, строка 803 · function

```
TSharedRef<ITableRow> UE::Insights::NetworkingProfiler::SNetStatsView::TreeView_OnGenerateRow(FNetEventNodePtr NetEventNodePtr,const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 803–816

```
805 Объявляет — TSharedRef<ITableRow> TableRow = SNew(SNetStatsTableRow, OwnerTable) .OnShouldBeEnabled(this, &SNetStatsView::TableRow_ShouldBeEnabled) .OnIsColumnVisible(this, &SNetStatsView::IsColumnVisible) .OnSetHoveredCell(this, &SNetStatsView::TableRow_SetHoveredCell) .OnGetColumnOutlineHAlignmentDelegate(this, &SNetStatsView::TableRow_GetColumnOutlineHAlignment) .HighlightText(this, &SNetStatsView::TableRow_GetHighlightText) .TablePtr(Table) .NetEventNodePtr(NetEventNodePtr);
815 Возвращает TableRow
```

<a id="sym-975901"></a>

## UE::Insights::NetworkingProfiler::SNetStatsView::TableRow_ShouldBeEnabled

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsView.cpp, строка 820 · function

```
bool UE::Insights::NetworkingProfiler::SNetStatsView::TableRow_ShouldBeEnabled(FNetEventNodePtr NodePtr) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 820–823

```
822 Возвращает true
```

<a id="sym-975902"></a>

## UE::Insights::NetworkingProfiler::SNetStatsView::TableRow_SetHoveredCell

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsView.cpp, строка 827 · function

```
void UE::Insights::NetworkingProfiler::SNetStatsView::TableRow_SetHoveredCell(TSharedPtr<FTable> InTablePtr,TSharedPtr<FTableColumn> InColumnPtr,FNetEventNodePtr InNodePtr)
```

AST · строки 827–836

```
829 Записывает в HoveredColumnId значение InColumnPtr ? InColumnPtr->GetId() : FName()
831 Объявляет — const bool bIsAnyMenusVisible = FSlateApplication::Get().AnyMenusVisible();
832 Если (!HasMouseCapture() && !bIsAnyMenusVisible)
834   Записывает в HoveredNodePtr значение InNodePtr
```

<a id="sym-975903"></a>

## UE::Insights::NetworkingProfiler::SNetStatsView::TableRow_GetColumnOutlineHAlignment

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsView.cpp, строка 840 · function

```
EHorizontalAlignment UE::Insights::NetworkingProfiler::SNetStatsView::TableRow_GetColumnOutlineHAlignment(const FName ColumnId) const
```

AST · строки 840–859

```
842 Объявляет — const TIndirectArray<SHeaderRow::FColumn>& Columns = TreeViewHeaderRow->GetColumns();
845 Если (Columns.Num() == 0 || Columns[0].ColumnId == ColumnId)
848   Возвращает HAlign_Left
851 Иначе
851   Если (Columns[Columns.Num() - 1].ColumnId == ColumnId)
853     Возвращает HAlign_Right
857 Возвращает HAlign_Center
```

<a id="sym-975904"></a>

## UE::Insights::NetworkingProfiler::SNetStatsView::TableRow_GetHighlightText

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsView.cpp, строка 863 · function

```
FText UE::Insights::NetworkingProfiler::SNetStatsView::TableRow_GetHighlightText() const
```

Возвращает результат SearchBox->GetText без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 863–866

```
865 Возвращает SearchBox->GetText()
```

<a id="sym-975905"></a>

## UE::Insights::NetworkingProfiler::SNetStatsView::SearchBox_OnTextChanged

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsView.cpp, строка 872 · function

```
void UE::Insights::NetworkingProfiler::SNetStatsView::SearchBox_OnTextChanged(const FText & InFilterText)
```

AST · строки 872–877

```
874 Вызывает TextFilter->SetRawFilterText(InFilterText)
875 Вызывает SearchBox->SetError(TextFilter->GetFilterErrorText())
876 Вызывает ApplyFiltering()
```

<a id="sym-975906"></a>

## UE::Insights::NetworkingProfiler::SNetStatsView::SearchBox_IsEnabled

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsView.cpp, строка 881 · function

```
bool UE::Insights::NetworkingProfiler::SNetStatsView::SearchBox_IsEnabled() const
```

AST · строки 881–884

```
883 Возвращает NetEventNodes.Num() > 0
```

<a id="sym-975907"></a>

## UE::Insights::NetworkingProfiler::SNetStatsView::CreateGroups

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsView.cpp, строка 890 · function

```
void UE::Insights::NetworkingProfiler::SNetStatsView::CreateGroups()
```

AST · строки 890–963

```
892 Если (GroupingMode == ENetEventGroupingMode::Flat)
894   Вызывает GroupNodes.Reset()
896   Объявляет — const FName GroupName(TEXT("All"));
897   Объявляет — FNetEventNodePtr GroupPtr = MakeShared<FNetEventNode>(GroupName);
898   Вызывает GroupNodes.Add(GroupPtr)
900   Перебор — for (const FNetEventNodePtr& NodePtr : NetEventNodes)
902     Вызывает GroupPtr->AddChildAndSetParent(NodePtr)
904   Вызывает TreeView->SetItemExpansion(GroupPtr, true)
907 Иначе
907   Если (GroupingMode == ENetEventGroupingMode::ByType)
909     Объявляет — TMap<ENetEventNodeType, FNetEventNodePtr> GroupNodeSet;
910     Перебор — for (const FNetEventNodePtr& NodePtr : NetEventNodes)
912       Объявляет — const ENetEventNodeType NodeType = NodePtr->GetType();
913       Объявляет — FNetEventNodePtr GroupPtr = GroupNodeSet.FindRef(NodeType);
914       Если (!GroupPtr)
916         Объявляет — const FName GroupName = *NetEventNodeTypeHelper::ToText(NodeType).ToString();
917         Записывает в GroupPtr значение GroupNodeSet.Add(NodeType, MakeShared<FNetEventNode>(GroupName))
919       Вызывает GroupPtr->AddChildAndSetParent(NodePtr)
920       Вызывает TreeView->SetItemExpansion(GroupPtr, true)
922     Вызывает GroupNodeSet.KeySort([](const ENetEventNodeType& A, const ENetEventNodeType& B) { return A < B; })
923     Вызывает GroupNodeSet.GenerateValueArray(GroupNodes)
926   Иначе
926     Если (GroupingMode == ENetEventGroupingMode::ByName)
928       Объявляет — TMap<TCHAR, FNetEventNodePtr> GroupNodeSet;
929       Перебор — for (const FNetEventNodePtr& NodePtr : NetEventNodes)
931         Объявляет — FString FirstLetterStr(NodePtr->GetName().GetPlainNameString().Left(1).ToUpper());
932         Объявляет — const TCHAR FirstLetter = FirstLetterStr[0];
933         Объявляет — FNetEventNodePtr GroupPtr = GroupNodeSet.FindRef(FirstLetter);
934         Если (!GroupPtr)
936           Объявляет — const FName GroupName(FirstLetterStr);
937           Записывает в GroupPtr значение GroupNodeSet.Add(FirstLetter, MakeShared<FNetEventNode>(GroupName))
939         Вызывает GroupPtr->AddChildAndSetParent(NodePtr)
941       Вызывает GroupNodeSet.KeySort([](const TCHAR& A, const TCHAR& B) { return A < B; })
942       Вызывает GroupNodeSet.GenerateValueArray(GroupNodes)
945     Иначе
945       Если (GroupingMode == ENetEventGroupingMode::ByLevel)
947         Объявляет — TMap<uint32, FNetEventNodePtr> GroupNodeSet;
948         Перебор — for (const FNetEventNodePtr& NodePtr : NetEventNodes)
950           Объявляет — const uint32 Level = NodePtr->GetLevel();
951           Объявляет — FNetEventNodePtr GroupPtr = GroupNodeSet.FindRef(Level);
952           Если (!GroupPtr)
954             Объявляет — const FName GroupName(*FString::Printf(TEXT("Level %d"), Level));
955             Записывает в GroupPtr значение GroupNodeSet.Add(Level, MakeShared<FNetEventNode>(GroupName))
957           Вызывает GroupPtr->AddChildAndSetParent(NodePtr)
958           Вызывает TreeView->SetItemExpansion(GroupPtr, true)
960         Вызывает GroupNodeSet.KeySort([](const uint32& A, const uint32& B) { return A < B; })
961         Вызывает GroupNodeSet.GenerateValueArray(GroupNodes)
```

<a id="sym-975908"></a>

## UE::Insights::NetworkingProfiler::SNetStatsView::CreateGroups::__anon19f59f780102

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsView.cpp, строка 922 · function

```
UE::Insights::NetworkingProfiler::SNetStatsView::CreateGroups::__anon19f59f780102(const ENetEventNodeType& A, const ENetEventNodeType& B)
```

Лямбда AST · строки 922–922

```
922 Захват лямбды — []
922 Возвращает A < B
```

<a id="sym-975909"></a>

## UE::Insights::NetworkingProfiler::SNetStatsView::CreateGroups::__anon19f59f780202

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsView.cpp, строка 941 · function

```
UE::Insights::NetworkingProfiler::SNetStatsView::CreateGroups::__anon19f59f780202(const TCHAR& A, const TCHAR& B)
```

Лямбда AST · строки 941–941

```
941 Захват лямбды — []
941 Возвращает A < B
```

<a id="sym-975910"></a>

## UE::Insights::NetworkingProfiler::SNetStatsView::CreateGroups::__anon19f59f780302

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsView.cpp, строка 960 · function

```
UE::Insights::NetworkingProfiler::SNetStatsView::CreateGroups::__anon19f59f780302(const uint32& A, const uint32& B)
```

Лямбда AST · строки 960–960

```
960 Захват лямбды — []
960 Возвращает A < B
```

<a id="sym-975911"></a>

## UE::Insights::NetworkingProfiler::SNetStatsView::CreateGroupByOptionsSources

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsView.cpp, строка 967 · function

```
void UE::Insights::NetworkingProfiler::SNetStatsView::CreateGroupByOptionsSources()
```

AST · строки 967–984

```
969 Вызывает GroupByOptionsSource.Reset(3)
972 Вызывает GroupByOptionsSource.Add(MakeShared<ENetEventGroupingMode>(ENetEventGroupingMode::Flat))
973 Вызывает GroupByOptionsSource.Add(MakeShared<ENetEventGroupingMode>(ENetEventGroupingMode::ByName))
975 Вызывает GroupByOptionsSource.Add(MakeShared<ENetEventGroupingMode>(ENetEventGroupingMode::ByLevel))
977 Объявляет — ENetEventGroupingModePtr* GroupingModePtrPtr = GroupByOptionsSource.FindByPredicate([&](const ENetEventGroupingModePtr InGroupingModePtr) { return *InGroupingModePtr == GroupingMode; });
978 Если (GroupingModePtrPtr != nullptr)
980   Вызывает GroupByComboBox->SetSelectedItem(*GroupingModePtrPtr)
983 Вызывает GroupByComboBox->RefreshOptions()
```

<a id="sym-975912"></a>

## UE::Insights::NetworkingProfiler::SNetStatsView::CreateGroupByOptionsSources::__anon19f59f780402

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsView.cpp, строка 977 · function

```
UE::Insights::NetworkingProfiler::SNetStatsView::CreateGroupByOptionsSources::__anon19f59f780402(const ENetEventGroupingModePtr InGroupingModePtr)
```

Лямбда AST · строки 977–977

```
977 Захват лямбды — [&]
977 Возвращает *InGroupingModePtr == GroupingMode
```

<a id="sym-975913"></a>

## UE::Insights::NetworkingProfiler::SNetStatsView::GroupBy_OnSelectionChanged

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsView.cpp, строка 988 · function

```
void UE::Insights::NetworkingProfiler::SNetStatsView::GroupBy_OnSelectionChanged(TSharedPtr<ENetEventGroupingMode> NewGroupingMode,ESelectInfo::Type SelectInfo)
```

AST · строки 988–998

```
990 Если (SelectInfo != ESelectInfo::Direct)
992   Записывает в GroupingMode значение *NewGroupingMode
994   Вызывает CreateGroups()
995   Вызывает SortTreeNodes()
996   Вызывает ApplyFiltering()
```

<a id="sym-975914"></a>

## UE::Insights::NetworkingProfiler::SNetStatsView::GroupBy_OnGenerateWidget

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsView.cpp, строка 1002 · function

```
TSharedRef<SWidget> UE::Insights::NetworkingProfiler::SNetStatsView::GroupBy_OnGenerateWidget(TSharedPtr<ENetEventGroupingMode> InGroupingMode) const
```

AST · строки 1002–1007

```
1004 Возвращает SNew(STextBlock) .Text(NetEventNodeGroupingHelper::ToText(*InGroupingMode)) .ToolTipText(NetEventNodeGroupingHelper::ToDescription(*InGroupingMode))
```

<a id="sym-975915"></a>

## UE::Insights::NetworkingProfiler::SNetStatsView::GroupBy_GetSelectedText

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsView.cpp, строка 1011 · function

```
FText UE::Insights::NetworkingProfiler::SNetStatsView::GroupBy_GetSelectedText() const
```

Возвращает результат NetEventNodeGroupingHelper::ToText с аргументами GroupingMode. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1011–1014

```
1013 Возвращает NetEventNodeGroupingHelper::ToText(GroupingMode)
```

<a id="sym-975916"></a>

## UE::Insights::NetworkingProfiler::SNetStatsView::GroupBy_GetSelectedTooltipText

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsView.cpp, строка 1018 · function

```
FText UE::Insights::NetworkingProfiler::SNetStatsView::GroupBy_GetSelectedTooltipText() const
```

Возвращает результат NetEventNodeGroupingHelper::ToDescription с аргументами GroupingMode. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1018–1021

```
1020 Возвращает NetEventNodeGroupingHelper::ToDescription(GroupingMode)
```

<a id="sym-975917"></a>

## UE::Insights::NetworkingProfiler::SNetStatsView::GetDefaultColumnBeingSorted

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsView.cpp, строка 1027 · function

```
const FName UE::Insights::NetworkingProfiler::SNetStatsView::GetDefaultColumnBeingSorted()
```

AST · строки 1027–1030

```
1029 Возвращает FNetStatsViewColumns::TotalInclusiveSizeColumnID
```

<a id="sym-975918"></a>

## UE::Insights::NetworkingProfiler::SNetStatsView::GetDefaultColumnSortMode

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsView.cpp, строка 1034 · function

```
const EColumnSortMode::Type UE::Insights::NetworkingProfiler::SNetStatsView::GetDefaultColumnSortMode()
```

AST · строки 1034–1037

```
1036 Возвращает EColumnSortMode::Descending
```

<a id="sym-975919"></a>

## UE::Insights::NetworkingProfiler::SNetStatsView::CreateSortings

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsView.cpp, строка 1041 · function

```
void UE::Insights::NetworkingProfiler::SNetStatsView::CreateSortings()
```

AST · строки 1041–1059

```
1043 Вызывает AvailableSorters.Reset()
1044 Записывает в CurrentSorter значение nullptr
1046 Перебор — for (const TSharedRef<FTableColumn>& ColumnRef : Table->GetColumns())
1048   Если (ColumnRef->CanBeSorted())
1050     Объявляет — TSharedPtr<ITableCellValueSorter> SorterPtr = ColumnRef->GetValueSorter();
1051     Если (ensure(SorterPtr.IsValid()))
1053       Вызывает AvailableSorters.Add(SorterPtr)
1058 Вызывает UpdateCurrentSortingByColumn()
```

<a id="sym-975920"></a>

## UE::Insights::NetworkingProfiler::SNetStatsView::UpdateCurrentSortingByColumn

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsView.cpp, строка 1063 · function

```
void UE::Insights::NetworkingProfiler::SNetStatsView::UpdateCurrentSortingByColumn()
```

AST · строки 1063–1067

```
1065 Объявляет — TSharedPtr<FTableColumn> ColumnPtr = Table->FindColumn(ColumnBeingSorted);
1066 Записывает в CurrentSorter значение ColumnPtr.IsValid() ? ColumnPtr->GetValueSorter() : nullptr
```

<a id="sym-975921"></a>

## UE::Insights::NetworkingProfiler::SNetStatsView::SortTreeNodes

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsView.cpp, строка 1071 · function

```
void UE::Insights::NetworkingProfiler::SNetStatsView::SortTreeNodes()
```

AST · строки 1071–1080

```
1073 Если (CurrentSorter.IsValid())
1075   Перебор — for (FNetEventNodePtr& Root : GroupNodes)
1077     Вызывает SortTreeNodesRec(*Root, *CurrentSorter)
```

<a id="sym-975922"></a>

## UE::Insights::NetworkingProfiler::SNetStatsView::SortTreeNodesRec

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsView.cpp, строка 1084 · function

```
void UE::Insights::NetworkingProfiler::SNetStatsView::SortTreeNodesRec(FNetEventNode & Node,const ITableCellValueSorter & Sorter)
```

AST · строки 1084–1096

```
1086 Объявляет — ESortMode SortMode = (ColumnSortMode == EColumnSortMode::Type::Descending) ? ESortMode::Descending : ESortMode::Ascending;
1087 Вызывает Node.SortChildren(Sorter, SortMode)
1089 Перебор — for (FBaseTreeNodePtr ChildPtr : Node.GetChildren())
1091   Если (ChildPtr->GetChildrenCount() > 0)
1093     Вызывает SortTreeNodesRec(*StaticCastSharedPtr<FNetEventNode>(ChildPtr), Sorter)
```

<a id="sym-975923"></a>

## UE::Insights::NetworkingProfiler::SNetStatsView::GetSortModeForColumn

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsView.cpp, строка 1100 · function

```
EColumnSortMode::Type UE::Insights::NetworkingProfiler::SNetStatsView::GetSortModeForColumn(const FName ColumnId) const
```

AST · строки 1100–1108

```
1102 Если (ColumnBeingSorted != ColumnId)
1104   Возвращает EColumnSortMode::None
1107 Возвращает ColumnSortMode
```

<a id="sym-975924"></a>

## UE::Insights::NetworkingProfiler::SNetStatsView::SetSortModeForColumn

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsView.cpp, строка 1112 · function

```
void UE::Insights::NetworkingProfiler::SNetStatsView::SetSortModeForColumn(const FName & ColumnId,const EColumnSortMode::Type SortMode)
```

AST · строки 1112–1120

```
1114 Записывает в ColumnBeingSorted значение ColumnId
1115 Записывает в ColumnSortMode значение SortMode
1116 Вызывает UpdateCurrentSortingByColumn()
1118 Вызывает SortTreeNodes()
1119 Вызывает ApplyFiltering()
```

<a id="sym-975925"></a>

## UE::Insights::NetworkingProfiler::SNetStatsView::OnSortModeChanged

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsView.cpp, строка 1124 · function

```
void UE::Insights::NetworkingProfiler::SNetStatsView::OnSortModeChanged(const EColumnSortPriority::Type SortPriority,const FName & ColumnId,const EColumnSortMode::Type SortMode)
```

AST · строки 1124–1128

```
1126 Вызывает SetSortModeForColumn(ColumnId, SortMode)
1127 Вызывает TreeView_Refresh()
```

<a id="sym-975926"></a>

## UE::Insights::NetworkingProfiler::SNetStatsView::HeaderMenu_SortMode_IsChecked

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsView.cpp, строка 1134 · function

```
bool UE::Insights::NetworkingProfiler::SNetStatsView::HeaderMenu_SortMode_IsChecked(const FName ColumnId,const EColumnSortMode::Type InSortMode)
```

AST · строки 1134–1137

```
1136 Возвращает ColumnBeingSorted == ColumnId && ColumnSortMode == InSortMode
```

<a id="sym-975927"></a>

## UE::Insights::NetworkingProfiler::SNetStatsView::HeaderMenu_SortMode_CanExecute

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsView.cpp, строка 1141 · function

```
bool UE::Insights::NetworkingProfiler::SNetStatsView::HeaderMenu_SortMode_CanExecute(const FName ColumnId,const EColumnSortMode::Type InSortMode) const
```

AST · строки 1141–1145

```
1143 Объявляет — const FTableColumn& Column = *Table->FindColumnChecked(ColumnId);
1144 Возвращает Column.CanBeSorted()
```

<a id="sym-975928"></a>

## UE::Insights::NetworkingProfiler::SNetStatsView::HeaderMenu_SortMode_Execute

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsView.cpp, строка 1149 · function

```
void UE::Insights::NetworkingProfiler::SNetStatsView::HeaderMenu_SortMode_Execute(const FName ColumnId,const EColumnSortMode::Type InSortMode)
```

AST · строки 1149–1153

```
1151 Вызывает SetSortModeForColumn(ColumnId, InSortMode)
1152 Вызывает TreeView_Refresh()
```

<a id="sym-975929"></a>

## UE::Insights::NetworkingProfiler::SNetStatsView::ContextMenu_SortMode_IsChecked

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsView.cpp, строка 1159 · function

```
bool UE::Insights::NetworkingProfiler::SNetStatsView::ContextMenu_SortMode_IsChecked(const EColumnSortMode::Type InSortMode)
```

Результат определяет оператор == для левого операнда ColumnSortMode и правого операнда InSortMode.

AST · строки 1159–1162

```
1161 Возвращает ColumnSortMode == InSortMode
```

<a id="sym-975930"></a>

## UE::Insights::NetworkingProfiler::SNetStatsView::ContextMenu_SortMode_CanExecute

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsView.cpp, строка 1166 · function

```
bool UE::Insights::NetworkingProfiler::SNetStatsView::ContextMenu_SortMode_CanExecute(const EColumnSortMode::Type InSortMode) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 1166–1169

```
1168 Возвращает true
```

<a id="sym-975931"></a>

## UE::Insights::NetworkingProfiler::SNetStatsView::ContextMenu_SortMode_Execute

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsView.cpp, строка 1173 · function

```
void UE::Insights::NetworkingProfiler::SNetStatsView::ContextMenu_SortMode_Execute(const EColumnSortMode::Type InSortMode)
```

AST · строки 1173–1177

```
1175 Вызывает SetSortModeForColumn(ColumnBeingSorted, InSortMode)
1176 Вызывает TreeView_Refresh()
```

<a id="sym-975932"></a>

## UE::Insights::NetworkingProfiler::SNetStatsView::ContextMenu_SortByColumn_IsChecked

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsView.cpp, строка 1183 · function

```
bool UE::Insights::NetworkingProfiler::SNetStatsView::ContextMenu_SortByColumn_IsChecked(const FName ColumnId)
```

Результат определяет оператор == для левого операнда ColumnId и правого операнда ColumnBeingSorted.

AST · строки 1183–1186

```
1185 Возвращает ColumnId == ColumnBeingSorted
```

<a id="sym-975933"></a>

## UE::Insights::NetworkingProfiler::SNetStatsView::ContextMenu_SortByColumn_CanExecute

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsView.cpp, строка 1190 · function

```
bool UE::Insights::NetworkingProfiler::SNetStatsView::ContextMenu_SortByColumn_CanExecute(const FName ColumnId) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 1190–1193

```
1192 Возвращает true
```

<a id="sym-975934"></a>

## UE::Insights::NetworkingProfiler::SNetStatsView::ContextMenu_SortByColumn_Execute

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsView.cpp, строка 1197 · function

```
void UE::Insights::NetworkingProfiler::SNetStatsView::ContextMenu_SortByColumn_Execute(const FName ColumnId)
```

AST · строки 1197–1201

```
1199 Вызывает SetSortModeForColumn(ColumnId, EColumnSortMode::Descending)
1200 Вызывает TreeView_Refresh()
```

<a id="sym-975935"></a>

## UE::Insights::NetworkingProfiler::SNetStatsView::CanShowColumn

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsView.cpp, строка 1207 · function

```
bool UE::Insights::NetworkingProfiler::SNetStatsView::CanShowColumn(const FName ColumnId) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 1207–1210

```
1209 Возвращает true
```

<a id="sym-975936"></a>

## UE::Insights::NetworkingProfiler::SNetStatsView::ShowColumn

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsView.cpp, строка 1214 · function

```
void UE::Insights::NetworkingProfiler::SNetStatsView::ShowColumn(const FName ColumnId)
```

AST · строки 1214–1263

```
1216 Объявляет — FTableColumn& Column = *Table->FindColumnChecked(ColumnId);
1217 Вызывает Column.Show()
1219 Объявляет — SHeaderRow::FColumn::FArguments ColumnArgs;
1220 Операция — ColumnArgs .ColumnId(Column.GetId()) .DefaultLabel(Column.GetShortName()) .ToolTip(SNetStatsViewTooltip::GetColumnTooltip(Column)) .HAlignHeader(Column.GetHorizontalAlignment()) .VAlignHeader(VAlign_Center) .HAlignCell(HAlign_Fill) .VAlignCell(VAlign_Fill) .InitialSortMode(Column.GetInitialSortMode()) .SortMode(this, &SNetStatsView::GetSortModeForColumn, Column.GetId()) .OnSort(this, &SNetStatsView::OnSortModeChanged) .FillWidth(Column.GetInitialWidth()) //.FixedWidth(Column.IsFixedWidth() ? Column.GetInitialWidth() : TOptional<float>()) .HeaderContent() [ SNew(SBox) .HeightOverride(24.0f) .Padding(FMargin(0.0f)) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(this, &SNetStatsView::GetColumnHeaderText, Column.GetId()) ] ] .MenuContent() [ TreeViewHeaderRow_GenerateColumnMenu(Column) ]
1249 Объявляет — int32 ColumnIndex = 0;
1250 Объявляет — const int32 NewColumnPosition = Table->GetColumnPositionIndex(ColumnId);
1251 Объявляет — const int32 NumColumns = TreeViewHeaderRow->GetColumns().Num();
1252 Цикл — for (; ColumnIndex < NumColumns; ColumnIndex++)
1254   Объявляет — const SHeaderRow::FColumn& CurrentColumn = TreeViewHeaderRow->GetColumns()[ColumnIndex];
1255   Объявляет — const int32 CurrentColumnPosition = Table->GetColumnPositionIndex(CurrentColumn.ColumnId);
1256   Если (NewColumnPosition < CurrentColumnPosition)
1258     Выходит из ближайшего цикла или switch — break;
1262 Вызывает TreeViewHeaderRow->InsertColumn(ColumnArgs, ColumnIndex)
```

<a id="sym-975937"></a>

## UE::Insights::NetworkingProfiler::SNetStatsView::CanHideColumn

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsView.cpp, строка 1269 · function

```
bool UE::Insights::NetworkingProfiler::SNetStatsView::CanHideColumn(const FName ColumnId) const
```

AST · строки 1269–1273

```
1271 Объявляет — const FTableColumn& Column = *Table->FindColumnChecked(ColumnId);
1272 Возвращает Column.CanBeHidden()
```

<a id="sym-975938"></a>

## UE::Insights::NetworkingProfiler::SNetStatsView::HideColumn

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsView.cpp, строка 1277 · function

```
void UE::Insights::NetworkingProfiler::SNetStatsView::HideColumn(const FName ColumnId)
```

AST · строки 1277–1283

```
1279 Объявляет — FTableColumn& Column = *Table->FindColumnChecked(ColumnId);
1280 Вызывает Column.Hide()
1282 Вызывает TreeViewHeaderRow->RemoveColumn(ColumnId)
```

<a id="sym-975939"></a>

## UE::Insights::NetworkingProfiler::SNetStatsView::IsColumnVisible

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsView.cpp, строка 1289 · function

```
bool UE::Insights::NetworkingProfiler::SNetStatsView::IsColumnVisible(const FName ColumnId) const
```

AST · строки 1289–1293

```
1291 Объявляет — const FTableColumn& Column = *Table->FindColumnChecked(ColumnId);
1292 Возвращает Column.IsVisible()
```

<a id="sym-975940"></a>

## UE::Insights::NetworkingProfiler::SNetStatsView::CanToggleColumnVisibility

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsView.cpp, строка 1297 · function

```
bool UE::Insights::NetworkingProfiler::SNetStatsView::CanToggleColumnVisibility(const FName ColumnId) const
```

AST · строки 1297–1301

```
1299 Объявляет — const FTableColumn& Column = *Table->FindColumnChecked(ColumnId);
1300 Возвращает !Column.IsVisible() || Column.CanBeHidden()
```

<a id="sym-975941"></a>

## UE::Insights::NetworkingProfiler::SNetStatsView::ToggleColumnVisibility

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsView.cpp, строка 1305 · function

```
void UE::Insights::NetworkingProfiler::SNetStatsView::ToggleColumnVisibility(const FName ColumnId)
```

AST · строки 1305–1316

```
1307 Объявляет — const FTableColumn& Column = *Table->FindColumnChecked(ColumnId);
1308 Если (Column.IsVisible())
1310   Вызывает HideColumn(ColumnId)
1312 Иначе
1314   Вызывает ShowColumn(ColumnId)
```

<a id="sym-975942"></a>

## UE::Insights::NetworkingProfiler::SNetStatsView::ContextMenu_ShowAllColumns_CanExecute

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsView.cpp, строка 1322 · function

```
bool UE::Insights::NetworkingProfiler::SNetStatsView::ContextMenu_ShowAllColumns_CanExecute() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 1322–1325

```
1324 Возвращает true
```

<a id="sym-975943"></a>

## UE::Insights::NetworkingProfiler::SNetStatsView::ContextMenu_ShowAllColumns_Execute

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsView.cpp, строка 1329 · function

```
void UE::Insights::NetworkingProfiler::SNetStatsView::ContextMenu_ShowAllColumns_Execute()
```

AST · строки 1329–1344

```
1331 Записывает в ColumnBeingSorted значение GetDefaultColumnBeingSorted()
1332 Записывает в ColumnSortMode значение GetDefaultColumnSortMode()
1333 Вызывает UpdateCurrentSortingByColumn()
1335 Перебор — for (const TSharedRef<FTableColumn>& ColumnRef : Table->GetColumns())
1337   Объявляет — const FTableColumn& Column = *ColumnRef;
1339   Если (!Column.IsVisible())
1341     Вызывает ShowColumn(Column.GetId())
```

<a id="sym-975944"></a>

## UE::Insights::NetworkingProfiler::SNetStatsView::ContextMenu_ResetColumns_CanExecute

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsView.cpp, строка 1350 · function

```
bool UE::Insights::NetworkingProfiler::SNetStatsView::ContextMenu_ResetColumns_CanExecute() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 1350–1353

```
1352 Возвращает true
```

<a id="sym-975945"></a>

## UE::Insights::NetworkingProfiler::SNetStatsView::ContextMenu_ResetColumns_Execute

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsView.cpp, строка 1357 · function

```
void UE::Insights::NetworkingProfiler::SNetStatsView::ContextMenu_ResetColumns_Execute()
```

AST · строки 1357–1376

```
1359 Записывает в ColumnBeingSorted значение GetDefaultColumnBeingSorted()
1360 Записывает в ColumnSortMode значение GetDefaultColumnSortMode()
1361 Вызывает UpdateCurrentSortingByColumn()
1363 Перебор — for (const TSharedRef<FTableColumn>& ColumnRef : Table->GetColumns())
1365   Объявляет — const FTableColumn& Column = *ColumnRef;
1367   Если (Column.ShouldBeVisible() && !Column.IsVisible())
1369     Вызывает ShowColumn(Column.GetId())
1371   Иначе
1371     Если (!Column.ShouldBeVisible() && Column.IsVisible())
1373       Вызывает HideColumn(Column.GetId())
```

<a id="sym-975946"></a>

## UE::Insights::NetworkingProfiler::SNetStatsView::Reset

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsView.cpp, строка 1380 · function

```
void UE::Insights::NetworkingProfiler::SNetStatsView::Reset()
```

AST · строки 1380–1392

```
1382 Записывает в GameInstanceIndex значение 0
1383 Записывает в ConnectionIndex значение 0
1384 Записывает в ConnectionMode значение TraceServices::ENetProfilerConnectionMode::Outgoing
1386 Записывает в StatsPacketStartIndex значение 0
1387 Записывает в StatsPacketEndIndex значение 0
1388 Записывает в StatsStartPosition значение 0
1389 Записывает в StatsEndPosition значение 0
1391 Вызывает RebuildTree(true)
```

<a id="sym-975947"></a>

## UE::Insights::NetworkingProfiler::SNetStatsView::Tick

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsView.cpp, строка 1396 · function

```
void UE::Insights::NetworkingProfiler::SNetStatsView::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 1396–1407

```
1399 Объявляет — const uint64 Time = FPlatformTime::Cycles64();
1400 Если (Time > NextTimestamp)
1402   Вызывает RebuildTree(false)
1404   Объявляет — const uint64 WaitTime = static_cast<uint64>(0.5 / FPlatformTime::GetSecondsPerCycle64());
1405   Записывает в NextTimestamp значение Time + WaitTime
```

<a id="sym-975948"></a>

## UE::Insights::NetworkingProfiler::SNetStatsView::RebuildTree

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsView.cpp, строка 1411 · function

```
void UE::Insights::NetworkingProfiler::SNetStatsView::RebuildTree(bool bResync)
```

AST · строки 1411–1496

```
1413 Объявляет — FStopwatch Stopwatch;
1414 Вызывает Stopwatch.Start()
1416 Объявляет — FStopwatch SyncStopwatch;
1417 Вызывает SyncStopwatch.Start()
1419 Если (bResync)
1421   Вызывает NetEventNodes.Empty()
1424 Объявляет — const uint32 PreviousNodeCount = NetEventNodes.Num();
1426 Если (Session.IsValid())
1428   Объявляет — TraceServices::FAnalysisSessionReadScope SessionReadScope(*Session.Get());
1429   Объявляет — const TraceServices::INetProfilerProvider* NetProfilerProvider = TraceServices::ReadNetProfilerProvider(*Session.Get());
1430   Если (NetProfilerProvider)
1432     Вызывает NetProfilerProvider->ReadEventTypes([this, &bResync, NetProfilerProvider](const TraceServices::FNetProfilerEventType* NetEvents, uint64 InNetEventCount) { const uint32 NetEventCount = static_cast<uint32>(InNetEventCount); if (NetEventCount != NetEventNodes.Num()) { NetEventNodes.Empty(NetEventCount); for (uint32 Index = 0; Index < NetEventCount; ++Index) { const TraceServices::FNetProfilerEventType& NetEvent = NetEvents[Index]; ensure(NetEvent.EventTypeIndex == Index); const TCHAR* NamePtr = nullptr; NetProfilerProvider->ReadName(NetEvent.NameIndex, [&NamePtr](const TraceServices::FNetProfilerName& InName) { NamePtr = InName.Name; }); const FName Name(NamePtr); const ENetEventNodeType Type = ENetEventNodeType::NetEvent; FNetEventNodePtr NetEventNodePtr = MakeShared<FNetEventNode>(NetEvent.EventTypeIndex, Name, Type, NetEvent.Level); NetEventNodes.Add(NetEventNodePtr); } ensure(NetEventNodes.Num() == NetEventCount); } })
1458 Вызывает SyncStopwatch.Stop()
1460 Если (bResync || NetEventNodes.Num() != PreviousNodeCount)
1462   Вызывает UpdateTree()
1463   Вызывает UpdateStatsInternal()
1466   Объявляет — TArray<FNetEventNodePtr> SelectedItems;
1467   Вызывает TreeView->GetSelectedItems(SelectedItems)
1469   Вызывает TreeView->RebuildList()
1472   Если (SelectedItems.Num() > 0)
1474     Вызывает TreeView->ClearSelection()
1475     Перебор — for (FNetEventNodePtr& NodePtr : SelectedItems)
1477       Записывает в NodePtr значение GetNetEventNode(NodePtr->GetEventTypeIndex())
1479     Вызывает SelectedItems.RemoveAll([](const FNetEventNodePtr& NodePtr) { return !NodePtr.IsValid(); })
1480     Если (SelectedItems.Num() > 0)
1482       Вызывает TreeView->SetItemSelection(SelectedItems, true)
1483       Вызывает TreeView->RequestScrollIntoView(SelectedItems.Last())
1488 Вызывает Stopwatch.Stop()
1489 Объявляет — const double TotalTime = Stopwatch.GetAccumulatedTime();
1490 Если (TotalTime > 0.01)
1492   Объявляет — const double SyncTime = SyncStopwatch.GetAccumulatedTime();
1493   Вызывает UE_LOGF(LogNetworkingProfiler, Log, "[NetStats] Tree view rebuilt in %.4fs (sync: %.4fs + update: %.4fs) --> %d net events (%d added)", TotalTime, SyncTime, TotalTime - SyncTime, NetEventNodes.Num(), NetEventNodes.Num() - PreviousNodeCount)
```

<a id="sym-975949"></a>

## UE::Insights::NetworkingProfiler::SNetStatsView::RebuildTree::__anon19f59f780502

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsView.cpp, строка 1433 · function

```
UE::Insights::NetworkingProfiler::SNetStatsView::RebuildTree::__anon19f59f780502(const TraceServices::FNetProfilerEventType* NetEvents, uint64 InNetEventCount)
```

Лямбда AST · строки 1433–1454

```
1432 Захват лямбды — [this, &bResync, NetProfilerProvider]
1434 Объявляет — const uint32 NetEventCount = static_cast<uint32>(InNetEventCount);
1435 Если (NetEventCount != NetEventNodes.Num())
1437   Вызывает NetEventNodes.Empty(NetEventCount)
1438   Цикл — for (uint32 Index = 0; Index < NetEventCount; ++Index)
1440     Объявляет — const TraceServices::FNetProfilerEventType& NetEvent = NetEvents[Index];
1441     Вызывает ensure(NetEvent.EventTypeIndex == Index)
1442     Объявляет — const TCHAR* NamePtr = nullptr;
1443     Вызывает NetProfilerProvider->ReadName(NetEvent.NameIndex, [&NamePtr](const TraceServices::FNetProfilerName& InName) { NamePtr = InName.Name; })
1447     Объявляет — const FName Name(NamePtr);
1448     Объявляет — const ENetEventNodeType Type = ENetEventNodeType::NetEvent;
1449     Объявляет — FNetEventNodePtr NetEventNodePtr = MakeShared<FNetEventNode>(NetEvent.EventTypeIndex, Name, Type, NetEvent.Level);
1450     Вызывает NetEventNodes.Add(NetEventNodePtr)
1452   Вызывает ensure(NetEventNodes.Num() == NetEventCount)
```

<a id="sym-975950"></a>

## UE::Insights::NetworkingProfiler::SNetStatsView::RebuildTree::__anon19f59f780502::__anon19f59f780602

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsView.cpp, строка 1444 · function

```
UE::Insights::NetworkingProfiler::SNetStatsView::RebuildTree::__anon19f59f780502::__anon19f59f780602(const TraceServices::FNetProfilerName& InName)
```

Лямбда AST · строки 1444–1446

```
1443 Захват лямбды — [&NamePtr]
1445 Записывает в NamePtr значение InName.Name
```

<a id="sym-975951"></a>

## UE::Insights::NetworkingProfiler::SNetStatsView::RebuildTree::__anon19f59f780702

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsView.cpp, строка 1479 · function

```
UE::Insights::NetworkingProfiler::SNetStatsView::RebuildTree::__anon19f59f780702(const FNetEventNodePtr& NodePtr)
```

Лямбда AST · строки 1479–1479

```
1479 Захват лямбды — []
1479 Возвращает !NodePtr.IsValid()
```

<a id="sym-975952"></a>

## UE::Insights::NetworkingProfiler::SNetStatsView::ResetStats

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsView.cpp, строка 1500 · function

```
void UE::Insights::NetworkingProfiler::SNetStatsView::ResetStats()
```

AST · строки 1500–1512

```
1502 Записывает в GameInstanceIndex значение 0
1503 Записывает в ConnectionIndex значение 0
1504 Записывает в ConnectionMode значение TraceServices::ENetProfilerConnectionMode::Outgoing
1506 Записывает в StatsPacketStartIndex значение 0
1507 Записывает в StatsPacketEndIndex значение 0
1508 Записывает в StatsStartPosition значение 0
1509 Записывает в StatsEndPosition значение 0
1511 Вызывает UpdateStatsInternal()
```

<a id="sym-975953"></a>

## UE::Insights::NetworkingProfiler::SNetStatsView::UpdateStats

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsView.cpp, строка 1516 · function

```
void UE::Insights::NetworkingProfiler::SNetStatsView::UpdateStats(uint32 InGameInstanceIndex,uint32 InConnectionIndex,TraceServices::ENetProfilerConnectionMode InConnectionMode,uint32 InStatsPacketStartIndex,uint32 InStatsPacketEndIndex,uint32 InStatsStartPosition,uint32 InStatsEndPosition)
```

AST · строки 1516–1528

```
1518 Записывает в GameInstanceIndex значение InGameInstanceIndex
1519 Записывает в ConnectionIndex значение InConnectionIndex
1520 Записывает в ConnectionMode значение InConnectionMode
1522 Записывает в StatsPacketStartIndex значение InStatsPacketStartIndex
1523 Записывает в StatsPacketEndIndex значение InStatsPacketEndIndex
1524 Записывает в StatsStartPosition значение InStatsStartPosition
1525 Записывает в StatsEndPosition значение InStatsEndPosition
1527 Вызывает UpdateStatsInternal()
```

<a id="sym-975954"></a>

## UE::Insights::NetworkingProfiler::SNetStatsView::UpdateStatsInternal

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsView.cpp, строка 1532 · function

```
void UE::Insights::NetworkingProfiler::SNetStatsView::UpdateStatsInternal()
```

AST · строки 1532–1602

```
1534 Если (StatsPacketStartIndex >= StatsPacketEndIndex || // no packet selected? (StatsPacketEndIndex - StatsPacketStartIndex == 1 && StatsStartPosition >= StatsEndPosition))
1538   Завершает вызов без значения
1541 Объявляет — FStopwatch AggregationStopwatch;
1542 Объявляет — FStopwatch Stopwatch;
1543 Вызывает Stopwatch.Start()
1545 Перебор — for (const FNetEventNodePtr& NetEventNodePtr : NetEventNodes)
1547   Вызывает NetEventNodePtr->ResetAggregatedStats()
1550 Если (Session.IsValid())
1552   Объявляет — TUniquePtr<TraceServices::ITable<TraceServices::FNetProfilerAggregatedStats>> AggregationResultTable;
1554   Вызывает AggregationStopwatch.Start()
1556   Объявляет — TraceServices::FAnalysisSessionReadScope SessionReadScope(*Session.Get());
1557   Объявляет — const TraceServices::INetProfilerProvider* NetProfilerProvider = TraceServices::ReadNetProfilerProvider(*Session.Get());
1558   Если (NetProfilerProvider)
1561     Вызывает AggregationResultTable.Reset(NetProfilerProvider->CreateAggregation(ConnectionIndex, ConnectionMode, StatsPacketStartIndex, StatsPacketEndIndex - 1, StatsStartPosition, StatsEndPosition))
1564   Вызывает AggregationStopwatch.Stop()
1566   Если (AggregationResultTable.IsValid())
1568     Объявляет — TUniquePtr<TraceServices::ITableReader<TraceServices::FNetProfilerAggregatedStats>> TableReader(AggregationResultTable->CreateReader());
1569     Цикл с условием — while (TableReader->IsValid())
1571       Объявляет — const TraceServices::FNetProfilerAggregatedStats* Row = TableReader->GetCurrentRow();
1572       Объявляет — FNetEventNodePtr NetEventNodePtr = GetNetEventNode(Row->EventTypeIndex);
1573       Если (NetEventNodePtr)
1575         Вызывает NetEventNodePtr->SetAggregatedStats(*Row)
1577         Объявляет — TSharedPtr<ITableRow> TableRowPtr = TreeView->WidgetFromItem(NetEventNodePtr);
1578         Если (TableRowPtr.IsValid())
1580           Объявляет — TSharedPtr<SNetStatsTableRow> RowPtr = StaticCastSharedPtr<SNetStatsTableRow, ITableRow>(TableRowPtr);
1581           Вызывает RowPtr->InvalidateContent()
1584       Вызывает TableReader->NextRow()
1589 Вызывает UpdateTree()
1591 Объявляет — const TArray<FNetEventNodePtr> SelectedNodes = TreeView->GetSelectedItems();
1592 Если (SelectedNodes.Num() > 0)
1594   Вызывает TreeView->RequestScrollIntoView(SelectedNodes[0])
1597 Вызывает Stopwatch.Stop()
1598 Объявляет — const double TotalTime = Stopwatch.GetAccumulatedTime();
1599 Объявляет — const double AggregationTime = AggregationStopwatch.GetAccumulatedTime();
1600 Вызывает UE_LOGF(LogNetworkingProfiler, Log, "[NetStats] Aggregated stats updated in %.4fs (%.4fs + %.4fs)", TotalTime, AggregationTime, TotalTime - AggregationTime)
```

<a id="sym-975955"></a>

## UE::Insights::NetworkingProfiler::SNetStatsView::GetNetEventNode

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsView.cpp, строка 1606 · function

```
FNetEventNodePtr UE::Insights::NetworkingProfiler::SNetStatsView::GetNetEventNode(uint32 EventTypeIndex) const
```

AST · строки 1606–1609

```
1608 Возвращает (EventTypeIndex < (uint32)NetEventNodes.Num()) ? NetEventNodes[EventTypeIndex] : nullptr
```

<a id="sym-975956"></a>

## UE::Insights::NetworkingProfiler::SNetStatsView::SelectNetEventNode

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsView.cpp, строка 1613 · function

```
void UE::Insights::NetworkingProfiler::SNetStatsView::SelectNetEventNode(uint32 EventTypeIndex)
```

AST · строки 1613–1621

```
1615 Объявляет — FNetEventNodePtr NodePtr = GetNetEventNode(EventTypeIndex);
1616 Если (NodePtr)
1618   Вызывает TreeView->SetSelection(NodePtr)
1619   Вызывает TreeView->RequestScrollIntoView(NodePtr)
```

<a id="sym-975957"></a>

## UE::Insights::NetworkingProfiler::SNetStatsView::SNetStatsView

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsView.h, строка 60 · prototype

```
UE::Insights::NetworkingProfiler::SNetStatsView::SNetStatsView()
```

[Разбор связанной реализации](symbols-0976.md#sym-975877)

Комментарий исходника

```
Default constructor.
```

<a id="sym-975958"></a>

## UE::Insights::NetworkingProfiler::SNetStatsView::~SNetStatsView

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsView.h, строка 63 · prototype

```
UE::Insights::NetworkingProfiler::SNetStatsView::~SNetStatsView()
```

[Разбор связанной реализации](symbols-0976.md#sym-975878)

Комментарий исходника

```
Virtual destructor.
```

<a id="sym-975959"></a>

## UE::Insights::NetworkingProfiler::SNetStatsView::SLATE_BEGIN_ARGS

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsView.h, строка 65 · function

```
UE::Insights::NetworkingProfiler::SNetStatsView::SLATE_BEGIN_ARGS(SNetStatsView)
```

AST · строки 65–65

```
65 Пустое тело функции.
```

<a id="sym-975960"></a>

## UE::Insights::NetworkingProfiler::SNetStatsView::SLATE_END_ARGS

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsView.h, строка 66 · function

```
UE::Insights::NetworkingProfiler::SNetStatsView::SLATE_END_ARGS()
```

Возвращает результат ProfilerWindowWeakPtr.Pin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 66–75

```
74 Возвращает ProfilerWindowWeakPtr.Pin()
```

<a id="sym-975961"></a>

## UE::Insights::NetworkingProfiler::SNetStatsView::GetTable

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsView.h, строка 77 · function

```
TSharedPtr<FTable> UE::Insights::NetworkingProfiler::SNetStatsView::GetTable() const
```

AST · строки 77–77

```
77 Возвращает Table
```

<a id="sym-975962"></a>

## UE::Insights::NetworkingProfiler::SNetStatsView::Construct

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsView.h, строка 83 · prototype

```
void UE::Insights::NetworkingProfiler::SNetStatsView::Construct(const FArguments & InArgs,TSharedRef<SNetworkingProfilerWindow> InProfilerWindow)
```

Комментарий исходника

```
Construct this widget
@param InArgs - The declaration data for this widget
```

<a id="sym-975963"></a>

## UE::Insights::NetworkingProfiler::SNetStatsView::Tick

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsView.h, строка 92 · prototype

```
void UE::Insights::NetworkingProfiler::SNetStatsView::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-0976.md#sym-975947)

Комментарий исходника

```
Ticks this widget. Override in derived classes, but always call the parent implementation.

@param  AllottedGeometry - the space allotted for this widget
@param  InCurrentTime    - current absolute real time
@param  InDeltaTime      - real time passed since last tick
```

<a id="sym-975964"></a>

## UE::Insights::NetworkingProfiler::SNetStatsView::Reset

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsView.h, строка 94 · prototype

```
void UE::Insights::NetworkingProfiler::SNetStatsView::Reset()
```

[Разбор связанной реализации](symbols-0976.md#sym-975946)

<a id="sym-975965"></a>

## UE::Insights::NetworkingProfiler::SNetStatsView::RebuildTree

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsView.h, строка 100 · prototype

```
void UE::Insights::NetworkingProfiler::SNetStatsView::RebuildTree(bool bResync)
```

[Разбор связанной реализации](symbols-0976.md#sym-975948)

Комментарий исходника

```
Rebuilds the tree (if necessary).
@param bResync - If true, it forces a resync with list of net events from Analysis, even if the list did not changed since last sync.
```

<a id="sym-975966"></a>

## UE::Insights::NetworkingProfiler::SNetStatsView::ResetStats

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsView.h, строка 102 · prototype

```
void UE::Insights::NetworkingProfiler::SNetStatsView::ResetStats()
```

[Разбор связанной реализации](symbols-0976.md#sym-975952)

<a id="sym-975967"></a>

## UE::Insights::NetworkingProfiler::SNetStatsView::UpdateStats

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsView.h, строка 103 · prototype

```
void UE::Insights::NetworkingProfiler::SNetStatsView::UpdateStats(uint32 InGameInstanceIndex,uint32 InConnectionIndex,TraceServices::ENetProfilerConnectionMode InConnectionMode,uint32 InStatsPacketStartIndex,uint32 InStatsPacketEndIndex,uint32 InStatsStartPosition,uint32 InStatsEndPosition)
```

[Разбор связанной реализации](symbols-0976.md#sym-975953)

<a id="sym-975968"></a>

## UE::Insights::NetworkingProfiler::SNetStatsView::GetNetEventNode

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsView.h, строка 105 · prototype

```
FNetEventNodePtr UE::Insights::NetworkingProfiler::SNetStatsView::GetNetEventNode(uint32 EventTypeIndex) const
```

[Разбор связанной реализации](symbols-0976.md#sym-975955)

<a id="sym-975969"></a>

## UE::Insights::NetworkingProfiler::SNetStatsView::SelectNetEventNode

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsView.h, строка 106 · prototype

```
void UE::Insights::NetworkingProfiler::SNetStatsView::SelectNetEventNode(uint32 EventTypeIndex)
```

[Разбор связанной реализации](symbols-0976.md#sym-975956)

<a id="sym-975970"></a>

## UE::Insights::NetworkingProfiler::SNetStatsView::UpdateTree

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsView.h, строка 109 · prototype

```
void UE::Insights::NetworkingProfiler::SNetStatsView::UpdateTree()
```

[Разбор связанной реализации](symbols-0976.md#sym-975888)

<a id="sym-975971"></a>

## UE::Insights::NetworkingProfiler::SNetStatsView::UpdateStatsInternal

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsView.h, строка 111 · prototype

```
void UE::Insights::NetworkingProfiler::SNetStatsView::UpdateStatsInternal()
```

[Разбор связанной реализации](symbols-0976.md#sym-975954)

<a id="sym-975972"></a>

## UE::Insights::NetworkingProfiler::SNetStatsView::InsightsManager_OnSessionChanged

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsView.h, строка 114 · prototype

```
void UE::Insights::NetworkingProfiler::SNetStatsView::InsightsManager_OnSessionChanged()
```

[Разбор связанной реализации](symbols-0976.md#sym-975887)

Комментарий исходника

```
Called when the analysis session has changed.
```

<a id="sym-975973"></a>

## UE::Insights::NetworkingProfiler::SNetStatsView::HandleItemToStringArray

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsView.h, строка 123 · prototype

```
void UE::Insights::NetworkingProfiler::SNetStatsView::HandleItemToStringArray(const FNetEventNodePtr & GroupOrStatNodePtr,TArray<FString> & OutSearchStrings) const
```

[Разбор связанной реализации](symbols-0976.md#sym-975890)

Комментарий исходника

```
Populates OutSearchStrings with the strings that should be used in searching.

@param GroupOrStatNodePtr - the group and stat node to get a text description from.
@param OutSearchStrings   - an array of strings to use in searching.
```

<a id="sym-975974"></a>

## UE::Insights::NetworkingProfiler::SNetStatsView::TreeView_GetMenuContent

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsView.h, строка 128 · prototype

```
TSharedPtr<SWidget> UE::Insights::NetworkingProfiler::SNetStatsView::TreeView_GetMenuContent()
```

Реализация для этой записи пока не установлена.

<a id="sym-975975"></a>

## UE::Insights::NetworkingProfiler::SNetStatsView::TreeView_BuildSortByMenu

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsView.h, строка 129 · prototype

```
void UE::Insights::NetworkingProfiler::SNetStatsView::TreeView_BuildSortByMenu(FMenuBuilder & MenuBuilder)
```

[Разбор связанной реализации](symbols-0976.md#sym-975882)

<a id="sym-975976"></a>

## UE::Insights::NetworkingProfiler::SNetStatsView::TreeView_BuildViewColumnMenu

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsView.h, строка 130 · prototype

```
void UE::Insights::NetworkingProfiler::SNetStatsView::TreeView_BuildViewColumnMenu(FMenuBuilder & MenuBuilder)
```

[Разбор связанной реализации](symbols-0976.md#sym-975883)

<a id="sym-975977"></a>

## UE::Insights::NetworkingProfiler::SNetStatsView::InitializeAndShowHeaderColumns

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsView.h, строка 135 · prototype

```
void UE::Insights::NetworkingProfiler::SNetStatsView::InitializeAndShowHeaderColumns()
```

[Разбор связанной реализации](symbols-0976.md#sym-975884)

<a id="sym-975978"></a>

## UE::Insights::NetworkingProfiler::SNetStatsView::GetColumnHeaderText

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsView.h, строка 137 · prototype

```
FText UE::Insights::NetworkingProfiler::SNetStatsView::GetColumnHeaderText(const FName ColumnId) const
```

[Разбор связанной реализации](symbols-0976.md#sym-975885)

<a id="sym-975979"></a>

## UE::Insights::NetworkingProfiler::SNetStatsView::TreeViewHeaderRow_GenerateColumnMenu

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsView.h, строка 139 · prototype

```
TSharedRef<SWidget> UE::Insights::NetworkingProfiler::SNetStatsView::TreeViewHeaderRow_GenerateColumnMenu(const FTableColumn & Column)
```

[Разбор связанной реализации](symbols-0976.md#sym-975886)

<a id="sym-975980"></a>

## UE::Insights::NetworkingProfiler::SNetStatsView::TreeView_Refresh

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsView.h, строка 144 · prototype

```
void UE::Insights::NetworkingProfiler::SNetStatsView::TreeView_Refresh()
```

[Разбор связанной реализации](symbols-0976.md#sym-975896)

<a id="sym-975981"></a>

## UE::Insights::NetworkingProfiler::SNetStatsView::TreeView_OnGetChildren

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsView.h, строка 151 · prototype

```
void UE::Insights::NetworkingProfiler::SNetStatsView::TreeView_OnGetChildren(FNetEventNodePtr InParent,TArray<FNetEventNodePtr> & OutChildren)
```

[Разбор связанной реализации](symbols-0976.md#sym-975898)

Комментарий исходника

```
Called by STreeView to retrieves the children for the specified parent item.
@param InParent    - The parent node to retrieve the children from.
@param OutChildren - List of children for the parent node.
```

<a id="sym-975982"></a>

## UE::Insights::NetworkingProfiler::SNetStatsView::TreeView_OnSelectionChanged

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsView.h, строка 154 · prototype

```
void UE::Insights::NetworkingProfiler::SNetStatsView::TreeView_OnSelectionChanged(FNetEventNodePtr SelectedItem,ESelectInfo::Type SelectInfo)
```

[Разбор связанной реализации](symbols-0976.md#sym-975897)

Комментарий исходника

```
Called by STreeView when selection has changed.
```

<a id="sym-975983"></a>

## UE::Insights::NetworkingProfiler::SNetStatsView::TreeView_OnMouseButtonDoubleClick

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsView.h, строка 157 · prototype

```
void UE::Insights::NetworkingProfiler::SNetStatsView::TreeView_OnMouseButtonDoubleClick(FNetEventNodePtr TreeNode)
```

[Разбор связанной реализации](symbols-0976.md#sym-975899)

Комментарий исходника

```
Called by STreeView when a tree item is double clicked.
```

<a id="sym-975984"></a>

## UE::Insights::NetworkingProfiler::SNetStatsView::TreeView_OnGenerateRow

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsView.h, строка 163 · prototype

```
TSharedRef<ITableRow> UE::Insights::NetworkingProfiler::SNetStatsView::TreeView_OnGenerateRow(FNetEventNodePtr TreeNode,const TSharedRef<STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-0976.md#sym-975900)

Комментарий исходника

```
Called by STreeView to generate a table row for the specified item.
```

<a id="sym-975985"></a>

## UE::Insights::NetworkingProfiler::SNetStatsView::TableRow_ShouldBeEnabled

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsView.h, строка 165 · prototype

```
bool UE::Insights::NetworkingProfiler::SNetStatsView::TableRow_ShouldBeEnabled(FNetEventNodePtr NodePtr) const
```

[Разбор связанной реализации](symbols-0976.md#sym-975901)

<a id="sym-975986"></a>

## UE::Insights::NetworkingProfiler::SNetStatsView::TableRow_SetHoveredCell

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsView.h, строка 167 · prototype

```
void UE::Insights::NetworkingProfiler::SNetStatsView::TableRow_SetHoveredCell(TSharedPtr<FTable> TablePtr,TSharedPtr<FTableColumn> ColumnPtr,FNetEventNodePtr NodePtr)
```

[Разбор связанной реализации](symbols-0976.md#sym-975902)

<a id="sym-975987"></a>

## UE::Insights::NetworkingProfiler::SNetStatsView::TableRow_GetColumnOutlineHAlignment

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsView.h, строка 168 · prototype

```
EHorizontalAlignment UE::Insights::NetworkingProfiler::SNetStatsView::TableRow_GetColumnOutlineHAlignment(const FName ColumnId) const
```

[Разбор связанной реализации](symbols-0976.md#sym-975903)

<a id="sym-975988"></a>

## UE::Insights::NetworkingProfiler::SNetStatsView::TableRow_GetHighlightText

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsView.h, строка 170 · prototype

```
FText UE::Insights::NetworkingProfiler::SNetStatsView::TableRow_GetHighlightText() const
```

[Разбор связанной реализации](symbols-0976.md#sym-975904)

<a id="sym-975989"></a>

## UE::Insights::NetworkingProfiler::SNetStatsView::ApplyFiltering

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsView.h, строка 176 · prototype

```
void UE::Insights::NetworkingProfiler::SNetStatsView::ApplyFiltering()
```

[Разбор связанной реализации](symbols-0976.md#sym-975889)

Комментарий исходника

```
Populates the group and stat tree with items based on the current data.
```

<a id="sym-975990"></a>

## UE::Insights::NetworkingProfiler::SNetStatsView::FilterOutZeroCountEvents_OnCheckStateChanged

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsView.h, строка 178 · prototype

```
void UE::Insights::NetworkingProfiler::SNetStatsView::FilterOutZeroCountEvents_OnCheckStateChanged(ECheckBoxState NewRadioState)
```

[Разбор связанной реализации](symbols-0976.md#sym-975892)

<a id="sym-975991"></a>

## UE::Insights::NetworkingProfiler::SNetStatsView::FilterOutZeroCountEvents_IsChecked

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsView.h, строка 179 · prototype

```
ECheckBoxState UE::Insights::NetworkingProfiler::SNetStatsView::FilterOutZeroCountEvents_IsChecked() const
```

[Разбор связанной реализации](symbols-0976.md#sym-975893)

<a id="sym-975992"></a>

## UE::Insights::NetworkingProfiler::SNetStatsView::GetToggleButtonForNetEventType

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsView.h, строка 181 · prototype

```
TSharedRef<SWidget> UE::Insights::NetworkingProfiler::SNetStatsView::GetToggleButtonForNetEventType(const ENetEventNodeType InNetEventType)
```

[Разбор связанной реализации](symbols-0976.md#sym-975891)

<a id="sym-975993"></a>

## UE::Insights::NetworkingProfiler::SNetStatsView::FilterByNetEventType_OnCheckStateChanged

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsView.h, строка 182 · prototype

```
void UE::Insights::NetworkingProfiler::SNetStatsView::FilterByNetEventType_OnCheckStateChanged(ECheckBoxState NewRadioState,const ENetEventNodeType InNetEventType)
```

[Разбор связанной реализации](symbols-0976.md#sym-975894)

<a id="sym-975994"></a>

## UE::Insights::NetworkingProfiler::SNetStatsView::FilterByNetEventType_IsChecked

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsView.h, строка 183 · prototype

```
ECheckBoxState UE::Insights::NetworkingProfiler::SNetStatsView::FilterByNetEventType_IsChecked(const ENetEventNodeType InNetEventType) const
```

[Разбор связанной реализации](symbols-0976.md#sym-975895)

<a id="sym-975995"></a>

## UE::Insights::NetworkingProfiler::SNetStatsView::SearchBox_IsEnabled

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsView.h, строка 185 · prototype

```
bool UE::Insights::NetworkingProfiler::SNetStatsView::SearchBox_IsEnabled() const
```

[Разбор связанной реализации](symbols-0976.md#sym-975906)

<a id="sym-975996"></a>

## UE::Insights::NetworkingProfiler::SNetStatsView::SearchBox_OnTextChanged

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsView.h, строка 186 · prototype

```
void UE::Insights::NetworkingProfiler::SNetStatsView::SearchBox_OnTextChanged(const FText & InFilterText)
```

[Разбор связанной реализации](symbols-0976.md#sym-975905)

<a id="sym-975997"></a>

## UE::Insights::NetworkingProfiler::SNetStatsView::CreateGroups

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsView.h, строка 191 · prototype

```
void UE::Insights::NetworkingProfiler::SNetStatsView::CreateGroups()
```

[Разбор связанной реализации](symbols-0976.md#sym-975907)

<a id="sym-975998"></a>

## UE::Insights::NetworkingProfiler::SNetStatsView::CreateGroupByOptionsSources

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsView.h, строка 192 · prototype

```
void UE::Insights::NetworkingProfiler::SNetStatsView::CreateGroupByOptionsSources()
```

[Разбор связанной реализации](symbols-0976.md#sym-975911)

<a id="sym-975999"></a>

## UE::Insights::NetworkingProfiler::SNetStatsView::GroupBy_OnSelectionChanged

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsView.h, строка 194 · prototype

```
void UE::Insights::NetworkingProfiler::SNetStatsView::GroupBy_OnSelectionChanged(TSharedPtr<ENetEventGroupingMode> NewGroupingMode,ESelectInfo::Type SelectInfo)
```

[Разбор связанной реализации](symbols-0976.md#sym-975913)

<a id="sym-976000"></a>

## UE::Insights::NetworkingProfiler::SNetStatsView::GroupBy_OnGenerateWidget

Source/Developer/TraceInsights/Private/Insights/NetworkingProfiler/Widgets/SNetStatsView.h, строка 196 · prototype

```
TSharedRef<SWidget> UE::Insights::NetworkingProfiler::SNetStatsView::GroupBy_OnGenerateWidget(TSharedPtr<ENetEventGroupingMode> InGroupingMode) const
```

[Разбор связанной реализации](symbols-0976.md#sym-975914)

