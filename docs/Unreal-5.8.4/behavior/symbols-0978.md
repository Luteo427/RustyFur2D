# Записи 977001–978000

[По модулям](README.md) · [Предыдущий том](symbols-0977.md) · [Следующий том](symbols-0979.md)

<a id="sym-977001"></a>

## UE::Insights::ObjectProfiler::SObjectProfilerWindow::SpawnTab_ObjectDetailsView

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/Widgets/SObjectProfilerWindow.h, строка 109 · prototype

```
TSharedRef<SDockTab> UE::Insights::ObjectProfiler::SObjectProfilerWindow::SpawnTab_ObjectDetailsView(const FSpawnTabArgs & Args)
```

Реализация для этой записи пока не установлена.

<a id="sym-977002"></a>

## UE::Insights::ObjectProfiler::SObjectProfilerWindow::OnTabClosed_ObjectDetailsView

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/Widgets/SObjectProfilerWindow.h, строка 110 · prototype

```
void UE::Insights::ObjectProfiler::SObjectProfilerWindow::OnTabClosed_ObjectDetailsView(TSharedRef<SDockTab> TabBeingClosed)
```

Реализация для этой записи пока не установлена.

<a id="sym-977003"></a>

## ShouldSkipActorAttribution

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/Widgets/SObjectTableTreeView.cpp, строка 87 · function

```
bool ShouldSkipActorAttribution(const FAssetData & Data)
```

AST · строки 87–110

```
89 Если (Data.PackageName.IsNone())
91   Возвращает false
94 Объявляет — FNameBuilder PackageNameView(Data.PackageName);
96 Если (GSkipScriptPackageActorAttribution && FPackageName::IsScriptPackage(PackageNameView))
98   Возвращает true
100 Если (GSkipTransientPackageActorAttribution && FPackageName::IsInEngineTransientPackages(PackageNameView))
102   Возвращает true
104 Если (GSkipVersePackageActorAttribution && FPackageName::IsVersePackage(PackageNameView))
106   Возвращает true
109 Возвращает false
```

<a id="sym-977004"></a>

## UE::Insights::ObjectProfiler::SObjectTableTreeView::SObjectTableTreeView

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/Widgets/SObjectTableTreeView.cpp, строка 117 · function

```
UE::Insights::ObjectProfiler::SObjectTableTreeView::SObjectTableTreeView()
```

AST · строки 117–148

```
119 Записывает в bRunInAsyncMode значение true
121 Записывает в MaxNodesToAutoExpand значение 8
122 Записывает в MaxDepthToAutoExpand значение 1
123 Записывает в MaxNodesToExpand значение 1000000
124 Записывает в MaxDepthToExpand значение 100
126 Ветка препроцессора — #if WITH_EDITOR
127   Записывает в bHideObjectsWithZeroReferencingActors значение true
128   Записывает в bCanShowReferencingActors значение true
129   Ветка препроцессора — #else
130     Записывает в bShowAdvancedUI значение true
131     Записывает в bIsViewPresetsDropDownVisible значение true
132     Записывает в bIsAdvancedFilterConfiguratorVisible значение true
133     Записывает в bIsHierarchyBreadcrumbTrailVisible значение true
136 Если (IConsoleVariable* CVar = IConsoleManager::Get().FindConsoleVariable(TEXT("Insights.EnableUEFNMode")))
138   Записывает в bIsSimplifiedMode значение CVar->GetBool()
140 Если (bIsSimplifiedMode)
142   Записывает в bShowAdvancedUI значение false
143   Записывает в bIsViewPresetsDropDownVisible значение false
144   Записывает в bIsAdvancedFilterConfiguratorVisible значение false
145   Записывает в bIsHierarchyBreadcrumbTrailVisible значение false
146   Записывает в bHideObjectsExternalToProject значение true
```

<a id="sym-977005"></a>

## UE::Insights::ObjectProfiler::SObjectTableTreeView::~SObjectTableTreeView

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/Widgets/SObjectTableTreeView.cpp, строка 152 · function

```
UE::Insights::ObjectProfiler::SObjectTableTreeView::~SObjectTableTreeView()
```

AST · строки 152–162

```
154 Объявляет — TArray<IObjectProfilerExtender*> Extenders = IModularFeatures::Get().GetModularFeatureImplementations<IObjectProfilerExtender>(ObjectProfilerExtenderFeatureName);
155 Перебор — for (IObjectProfilerExtender* Extender : Extenders)
157   Если (Extender)
159     Вызывает Extender->OnEndSession(*this)
```

<a id="sym-977006"></a>

## UE::Insights::ObjectProfiler::SObjectTableTreeView::Construct

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/Widgets/SObjectTableTreeView.cpp, строка 166 · function

```
void UE::Insights::ObjectProfiler::SObjectTableTreeView::Construct(const FArguments & InArgs)
```

AST · строки 166–189

```
168 Объявляет — TSharedRef<FObjectTable> TablePtr = MakeShared<FObjectTable>(bIsSimplifiedMode, bCanShowReferencingActors);
169 Вызывает TablePtr->Reset()
170 Вызывает TablePtr->SetDisplayName(LOCTEXT("ObjectsTableName", "Objects"))
172 Вызывает ConstructWidget(TablePtr)
175 Вызывает check(GetAvailableViewPresets() != nullptr)
176 Вызывает check(GetAvailableViewPresets()->Num() > 0)
177 Вызывает ApplyViewPreset(*(*GetAvailableViewPresets())[0])
179 Вызывает UpdateSelectionStatsText()
181 Объявляет — TArray<IObjectProfilerExtender*> Extenders = IModularFeatures::Get().GetModularFeatureImplementations<IObjectProfilerExtender>(ObjectProfilerExtenderFeatureName);
182 Перебор — for (IObjectProfilerExtender* Extender : Extenders)
184   Если (Extender)
186     Вызывает Extender->OnBeginSession(*this)
```

<a id="sym-977007"></a>

## UE::Insights::ObjectProfiler::SObjectTableTreeView::ConstructHeaderArea

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/Widgets/SObjectTableTreeView.cpp, строка 194 · function

```
BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION void UE::Insights::ObjectProfiler::SObjectTableTreeView::ConstructHeaderArea(TSharedRef<SVerticalBox> InHostBox)
```

AST с фрагментами · строки 194–311

```
199 Объявляет — TSharedRef<SHorizontalBox> TopLine = SNew(SHorizontalBox);
200 Вызывает ConstructSnapshotSelector(TopLine)
201 Операция — TopLine->AddSlot() .FillWidth(1.0f) .Padding(0.0f, 0.0f, 6.0f, 0.0f) .VAlign(VAlign_Center) [ SNew(SBox) ]
208 Вызывает ConstructViewPreset(TopLine, 140.0f)
210 Операция — InHostBox->AddSlot() .AutoHeight() .Padding(4.0f, 6.0f, 4.0f, 0.0f) [ SNew(SBox) .Visibility_Lambda([this]() { return bIsViewPresetsDropDownVisible ? EVisibility::Visible : EVisibility::Collapsed; }) [ TopLine ] ]
224 Операция — InHostBox->AddSlot() .AutoHeight() .Padding(4.0f, 6.0f, 4.0f, 2.0f) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .Padding(0.0f, 0.0f, 2.0f, 0.0f) .VAlign(VAlign_Center) [ SNew(SComboButton) .ComboButtonStyle(FAppStyle::Get(), "SimpleComboButton") .OnGetMenuContent(this, &SObjectTableTreeView::MakeFiltersMenu) .ToolTipText(LOCTEXT("FiltersMenuToolTip", "Filters")) .ContentPadding(FMargin(0.0f, 1.0f)) .ButtonContent() [ SNew(SImage) .Image(FInsightsStyle::GetBrush("Icons.Filter.ToolBar")) ] ] + SHorizontalBox::Slot() .FillWidth(1.0f) .VAlign(VAlign_Center) [ ConstructSearchBox() ] + SHorizontalBox::Slot() .AutoWidth() .Padding(2.0f, 0.0f, 0.0f, 0.0f) .VAlign(VAlign_Center) [ SNew(SBox) .Visibility_Lambda([this]() { return bIsAdvancedFilterConfiguratorVisible ? EVisibility::Visible : EVisibility::Collapsed; }) [ ConstructFilterConfiguratorButton() ] ] #if 0 // Visibility toggle for the Object Details panel + SHorizontalBox::Slot() .AutoWidth() .Padding(2.0f, 0.0f, 0.0f, 0.0f) .VAlign(VAlign_Center) [ SNew(SButton) .ContentPadding(FMargin(0.0f, 0.0f, 0.0f, 0.0f)) .OnClicked_Lambda([this]() -> FReply { ToggleObjectDetailsViewVisibility(); return FReply::Handled(); }) [ SNew(SImage) .Image_Lambda([this]() -> const FSlateBrush* { if (IsObjectDetailsViewVisible()) { return FInsightsStyle::Get().GetBrush("Icons.FindPrevious.ToolBar"); } else { return FInsightsStyle::Get().GetBrush("Icons.FindNext.ToolBar"); } }) ] ] #endif ]
301 Операция — InHostBox->AddSlot() .AutoHeight() .Padding(4.0f, 2.0f, 4.0f, 4.0f) [ SNew(SBox) .Visibility_Lambda([this]() { return bIsHierarchyBreadcrumbTrailVisible ? EVisibility::Visible : EVisibility::Collapsed; }) [ ConstructHierarchyBreadcrumbTrail() ] ]
```

<a id="sym-977008"></a>

## UE::Insights::ObjectProfiler::SObjectTableTreeView::ConstructHeaderArea::__anon017ef8000102

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/Widgets/SObjectTableTreeView.cpp, строка 215 · function

```
UE::Insights::ObjectProfiler::SObjectTableTreeView::ConstructHeaderArea::__anon017ef8000102()
```

Лямбда AST · строки 215–215

```
215 Захват лямбды — [this]
215 Возвращает bIsViewPresetsDropDownVisible ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-977009"></a>

## UE::Insights::ObjectProfiler::SObjectTableTreeView::ConstructHeaderArea::__anon017ef8000202

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/Widgets/SObjectTableTreeView.cpp, строка 260 · function

```
UE::Insights::ObjectProfiler::SObjectTableTreeView::ConstructHeaderArea::__anon017ef8000202()
```

Лямбда AST · строки 260–260

```
260 Захват лямбды — [this]
260 Возвращает bIsAdvancedFilterConfiguratorVisible ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-977010"></a>

## UE::Insights::ObjectProfiler::SObjectTableTreeView::ConstructHeaderArea::__anon017ef8000302

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/Widgets/SObjectTableTreeView.cpp, строка 306 · function

```
UE::Insights::ObjectProfiler::SObjectTableTreeView::ConstructHeaderArea::__anon017ef8000302()
```

Лямбда AST · строки 306–306

```
306 Захват лямбды — [this]
306 Возвращает bIsHierarchyBreadcrumbTrailVisible ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-977011"></a>

## UE::Insights::ObjectProfiler::SObjectTableTreeView::ConstructFooter

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/Widgets/SObjectTableTreeView.cpp, строка 317 · function

```
END_SLATE_FUNCTION_BUILD_OPTIMIZATION BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION TSharedPtr<SWidget> UE::Insights::ObjectProfiler::SObjectTableTreeView::ConstructFooter()
```

AST · строки 317–411

```
319 Ветка препроцессора — #if INSIGHTS_SHOW_FOOTER
320   Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot() .FillWidth(1.0f) + SHorizontalBox::Slot() .AutoWidth() .Padding(0.0f, 2.0f, 0.0f, 2.0f) [ SNew(STextBlock) .Text(this, &SObjectTableTreeView::GetNumSelectedObjectsText) ] + SHorizontalBox::Slot() .AutoWidth() .Padding(4.0f, 2.0f, 0.0f, 2.0f) [ SNew(STextBlock) .Text(this, &SObjectTableTreeView::GetSelectedObjectsText) .ColorAndOpacity(FSlateColor(EStyleColor::White25)) ] + SHorizontalBox::Slot() .AutoWidth() .Padding(0.0f, 2.0f, 0.0f, 2.0f) [ SNew(STextBlock) .Text(FText::FromString(TEXT(" (StructSize: "))) .ColorAndOpacity(FSlateColor(EStyleColor::White25)) .Visibility_Lambda([this]() { return !NumSelectedObjectsText.IsEmpty() ? EVisibility::Visible : EVisibility::Collapsed; }) ] + SHorizontalBox::Slot() .AutoWidth() .Padding(0.0f, 2.0f, 0.0f, 2.0f) [ SNew(STextBlock) .Text(this, &SObjectTableTreeView::GetSelectionStructSizeText) ] + SHorizontalBox::Slot() .AutoWidth() .Padding(0.0f, 2.0f, 0.0f, 2.0f) [ SNew(STextBlock) .Text(FText::FromString(TEXT(", SystemMemSize: "))) .ColorAndOpacity(FSlateColor(EStyleColor::White25)) .Visibility_Lambda([this]() { return !NumSelectedObjectsText.IsEmpty() ? EVisibility::Visible : EVisibility::Collapsed; }) ] + SHorizontalBox::Slot() .AutoWidth() .Padding(0.0f, 2.0f, 0.0f, 2.0f) [ SNew(STextBlock) .Text(this, &SObjectTableTreeView::GetSelectionSystemMemSizeText) ] + SHorizontalBox::Slot() .AutoWidth() .Padding(0.0f, 2.0f, 0.0f, 2.0f) [ SNew(STextBlock) .Text(FText::FromString(TEXT(", VideoMemSize: "))) .ColorAndOpacity(FSlateColor(EStyleColor::White25)) .Visibility_Lambda([this]() { return !NumSelectedObjectsText.IsEmpty() ? EVisibility::Visible : EVisibility::Collapsed; }) ] + SHorizontalBox::Slot() .AutoWidth() .Padding(0.0f, 2.0f, 0.0f, 2.0f) [ SNew(STextBlock) .Text(this, &SObjectTableTreeView::GetSelectionVideoMemSizeText) ] + SHorizontalBox::Slot() .AutoWidth() .Padding(0.0f, 2.0f, 0.0f, 2.0f) [ SNew(STextBlock) .Text(FText::FromString(TEXT(")"))) .ColorAndOpacity(FSlateColor(EStyleColor::White25)) .Visibility_Lambda([this]() { return !NumSelectedObjectsText.IsEmpty() ? EVisibility::Visible : EVisibility::Collapsed; }) ] + SHorizontalBox::Slot() .FillWidth(1.0f)
408   Ветка препроцессора — #else // INSIGHTS_SHOW_FOOTER
409     Возвращает nullptr
```

<a id="sym-977012"></a>

## UE::Insights::ObjectProfiler::SObjectTableTreeView::ConstructFooter::__anon017ef8000402

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/Widgets/SObjectTableTreeView.cpp, строка 349 · function

```
UE::Insights::ObjectProfiler::SObjectTableTreeView::ConstructFooter::__anon017ef8000402()
```

Лямбда AST · строки 349–349

```
349 Захват лямбды — [this]
349 Возвращает !NumSelectedObjectsText.IsEmpty() ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-977013"></a>

## UE::Insights::ObjectProfiler::SObjectTableTreeView::ConstructFooter::__anon017ef8000502

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/Widgets/SObjectTableTreeView.cpp, строка 367 · function

```
UE::Insights::ObjectProfiler::SObjectTableTreeView::ConstructFooter::__anon017ef8000502()
```

Лямбда AST · строки 367–367

```
367 Захват лямбды — [this]
367 Возвращает !NumSelectedObjectsText.IsEmpty() ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-977014"></a>

## UE::Insights::ObjectProfiler::SObjectTableTreeView::ConstructFooter::__anon017ef8000602

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/Widgets/SObjectTableTreeView.cpp, строка 385 · function

```
UE::Insights::ObjectProfiler::SObjectTableTreeView::ConstructFooter::__anon017ef8000602()
```

Лямбда AST · строки 385–385

```
385 Захват лямбды — [this]
385 Возвращает !NumSelectedObjectsText.IsEmpty() ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-977015"></a>

## UE::Insights::ObjectProfiler::SObjectTableTreeView::ConstructFooter::__anon017ef8000702

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/Widgets/SObjectTableTreeView.cpp, строка 403 · function

```
UE::Insights::ObjectProfiler::SObjectTableTreeView::ConstructFooter::__anon017ef8000702()
```

Лямбда AST · строки 403–403

```
403 Захват лямбды — [this]
403 Возвращает !NumSelectedObjectsText.IsEmpty() ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-977016"></a>

## UE::Insights::ObjectProfiler::SObjectTableTreeView::UpdateSelectionStatsText

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/Widgets/SObjectTableTreeView.cpp, строка 418 · function

```
END_SLATE_FUNCTION_BUILD_OPTIMIZATION void UE::Insights::ObjectProfiler::SObjectTableTreeView::UpdateSelectionStatsText()
```

AST · строки 418–466

```
420 Объявляет — TArray<FTableTreeNodePtr> SelectedNodes;
421 Объявляет — const int32 NumSelectedNodes = TreeView->GetSelectedItems(SelectedNodes);
423 Ветка препроцессора — #if INSIGHTS_SHOW_FOOTER
424   Если (NumSelectedNodes > 0)
426     Объявляет — int64 TotalCount = 0;
427     Объявляет — int64 TotalStructSize = 0;
428     Объявляет — int64 TotalSystemMemSize = 0;
429     Объявляет — int64 TotalVideoMemSize = 0;
430     Перебор — for (const FTableTreeNodePtr& SelectedNode : SelectedNodes)
432       Если (SelectedNode->Is<FObjectNode>())
434         Объявляет — const FObjectNode& ObjectNode = SelectedNode->As<FObjectNode>();
435         Операция — ++TotalCount
436         Обновляет TotalStructSize операцией += с ObjectNode.GetStructureSize()
437         Обновляет TotalSystemMemSize операцией += с ObjectNode.GetSystemMemorySize()
438         Обновляет TotalVideoMemSize операцией += с ObjectNode.GetVideoMemorySize()
442     Объявляет — FNumberFormattingOptions FormattingOptionsMem;
443     Записывает в FormattingOptionsMem.MaximumFractionalDigits значение 2
445     Записывает в NumSelectedObjectsText значение FText::AsNumber(TotalCount)
446     Записывает в SelectedObjectsText значение FText::Format(LOCTEXT("SelectionStatsFmt", "selected {0}|plural(one=object,other=objects)"), FText::AsNumber(TotalCount))
447     Записывает в SelectionStructSizeText значение TotalStructSize == 0 ? FText::FromString(TEXT("0")) : FText::AsMemory(TotalStructSize, &FormattingOptionsMem)
448     Записывает в SelectionSystemMemSizeText значение TotalSystemMemSize == 0 ? FText::FromString(TEXT("0")) : FText::AsMemory(TotalSystemMemSize, &FormattingOptionsMem)
449     Записывает в SelectionVideoMemSizeText значение TotalVideoMemSize == 0 ? FText::FromString(TEXT("0")) : FText::AsMemory(TotalVideoMemSize, &FormattingOptionsMem)
451   Иначе
453     Записывает в NumSelectedObjectsText значение FText::GetEmpty()
454     Записывает в SelectedObjectsText значение LOCTEXT("NoSelectionStats", "No object selected")
455     Записывает в SelectionStructSizeText значение FText::GetEmpty()
456     Записывает в SelectionSystemMemSizeText значение FText::GetEmpty()
457     Записывает в SelectionVideoMemSizeText значение FText::GetEmpty()
461 Если (TSharedPtr<SObjectDetailsView> ObjectDetailsView = WeakObjectDetailsView.Pin())
463   Вызывает ObjectDetailsView->SetTableTreeView(SharedThis(this))
464   Вызывает ObjectDetailsView->SetSelectedNodes(SelectedNodes)
```

<a id="sym-977017"></a>

## UE::Insights::ObjectProfiler::SObjectTableTreeView::TreeView_OnSelectionChanged

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/Widgets/SObjectTableTreeView.cpp, строка 470 · function

```
void UE::Insights::ObjectProfiler::SObjectTableTreeView::TreeView_OnSelectionChanged(FTableTreeNodePtr SelectedItem,ESelectInfo::Type SelectInfo)
```

Передаёт управление UpdateSelectionStatsText без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 470–473

```
472 Вызывает UpdateSelectionStatsText()
```

<a id="sym-977018"></a>

## UE::Insights::ObjectProfiler::SObjectTableTreeView::TreeView_OnMouseButtonDoubleClick

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/Widgets/SObjectTableTreeView.cpp, строка 477 · function

```
void UE::Insights::ObjectProfiler::SObjectTableTreeView::TreeView_OnMouseButtonDoubleClick(FTableTreeNodePtr NodePtr)
```

AST · строки 477–489

```
479 Если (NodePtr->IsGroup())
481   Объявляет — const bool bIsGroupExpanded = TreeView->IsItemExpanded(NodePtr);
482   Вызывает TreeView->SetItemExpansion(NodePtr, !bIsGroupExpanded)
484 Иначе
484   Если (NodePtr->Is<FObjectNode>())
486     Объявляет — FObjectNode& ObjectNode = NodePtr->As<FObjectNode>();
```

<a id="sym-977019"></a>

## UE::Insights::ObjectProfiler::FObjectSnapshotInfo::GetName

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/Widgets/SObjectTableTreeView.cpp, строка 495 · function

```
FText UE::Insights::ObjectProfiler::FObjectSnapshotInfo::GetName() const
```

AST · строки 495–503

```
497 Возвращает FText::Format(LOCTEXT("SnapshotNameFmt", "{0} ({1} objects) -- {2}"), FText::FromString(*UE::Insights::FormatTimeAuto(StartTime)), FText::AsNumber(ObjectCount), bHasTotalEstimatedMemory ? LOCTEXT("SnapshotHasTotalEstimatedMemory", "with total estimated memory") : LOCTEXT("SnapshotHasExclusiveEstimatedMemory", "with exclusive estimated memory"))
```

<a id="sym-977020"></a>

## UE::Insights::ObjectProfiler::FObjectSnapshotInfo::GetToolTip

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/Widgets/SObjectTableTreeView.cpp, строка 507 · function

```
FText UE::Insights::ObjectProfiler::FObjectSnapshotInfo::GetToolTip() const
```

AST · строки 507–516

```
509 Возвращает FText::Format(LOCTEXT("SnapshotToolTipFmt", "Snapshot Id: {0}\nTimestamp: {1}\nObjects: {2}\nEstimated Memory Mode: {3}"), Id, FText::FromString(*UE::Insights::FormatTimeAuto(StartTime)), FText::AsNumber(ObjectCount), bHasTotalEstimatedMemory ? LOCTEXT("SnapshotHasTotalEstimatedMemory2", "total") : LOCTEXT("SnapshotHasExclusiveEstimatedMemory2", "exclusive"))
```

<a id="sym-977021"></a>

## UE::Insights::ObjectProfiler::SObjectTableTreeView::UpdateAvailableSnapshots

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/Widgets/SObjectTableTreeView.cpp, строка 520 · function

```
void UE::Insights::ObjectProfiler::SObjectTableTreeView::UpdateAvailableSnapshots()
```

AST · строки 520–571

```
522 Объявляет — const FObjectSnapshotInfo* PreviousSelectedSnapshot = SelectedSnapshot.Get();
523 Объявляет — uint32 AvailableSnapshotCount = 0;
525 Если (Session.IsValid())
527   Объявляет — const TraceServices::IObjectProvider* ObjectProvider = TraceServices::ReadObjectProvider(*Session.Get());
528   Если (ObjectProvider)
530     Объявляет — TraceServices::FProviderReadScopeLock ProviderReadScope(*ObjectProvider);
532     Записывает в AvailableSnapshotCount значение ObjectProvider->GetNumSnapshots()
534     Если (AvailableSnapshotCount != uint32(AvailableSnapshots.Num()))
536       Вызывает check(AvailableSnapshotCount > uint32(AvailableSnapshots.Num()))
537       Цикл — for (uint32 SnapshotId = AvailableSnapshots.Num(); SnapshotId < AvailableSnapshotCount; ++SnapshotId)
539         Объявляет — TSharedRef<FObjectSnapshotInfo> SnapshotInfo = MakeShared<FObjectSnapshotInfo>();
540         Записывает в SnapshotInfo->Id значение SnapshotId
541         Объявляет — const TraceServices::IObjectSnapshot* Snapshot = ObjectProvider->GetSnapshot(SnapshotId);
542         Если (Snapshot)
544           Записывает в SnapshotInfo->StartTime значение Snapshot->GetStartTime()
545           Записывает в SnapshotInfo->EndTime значение Snapshot->GetEndTime()
546           Записывает в SnapshotInfo->ObjectCount значение Snapshot->GetObjectArrayNum()
547           Записывает в SnapshotInfo->bHasTotalEstimatedMemory значение Snapshot->HasTotalMemorySizes()
549         Вызывает AvailableSnapshots.Add(MoveTemp(SnapshotInfo))
551       Вызывает check(AvailableSnapshotCount == uint32(AvailableSnapshots.Num()))
556 Если (AvailableSnapshotCount == 0)
558   Вызывает AvailableSnapshots.Reset()
559   Вызывает SelectedSnapshot.Reset()
561 Иначе
561   Если (!SelectedSnapshot)
563     Вызывает check(AvailableSnapshotCount == AvailableSnapshots.Num())
564     Записывает в SelectedSnapshot значение AvailableSnapshots[0]
567 Если (SelectedSnapshot.Get() != PreviousSelectedSnapshot)
569   Вызывает RebuildTree(true)
```

<a id="sym-977022"></a>

## UE::Insights::ObjectProfiler::SObjectTableTreeView::ConstructSnapshotSelector

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/Widgets/SObjectTableTreeView.cpp, строка 576 · function

```
BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION void UE::Insights::ObjectProfiler::SObjectTableTreeView::ConstructSnapshotSelector(TSharedPtr<SHorizontalBox> Box)
```

AST · строки 576–605

```
578 Операция — Box->AddSlot() .AutoWidth() .VAlign(VAlign_Center) .Padding(0.0f, 0.0f, 4.0f, 0.0f) [ SNew(STextBlock) .Text(LOCTEXT("Snapshot", "Snapshot:")) ]
587 Операция — Box->AddSlot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(SBox) .MinDesiredWidth(100.0f) [ SAssignNew(SnapshotComboBox, SComboBox<TSharedRef<FObjectSnapshotInfo>>) .ToolTipText(this, &SObjectTableTreeView::Snapshot_GetSelectedToolTipText) .OptionsSource(&AvailableSnapshots) .OnSelectionChanged(this, &SObjectTableTreeView::Snapshot_OnSelectionChanged) .OnGenerateWidget(this, &SObjectTableTreeView::Snapshot_OnGenerateWidget) [ SNew(STextBlock) .Text(this, &SObjectTableTreeView::Snapshot_GetSelectedText) ] ] ]
```

<a id="sym-977023"></a>

## UE::Insights::ObjectProfiler::SObjectTableTreeView::Snapshot_OnSelectionChanged

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/Widgets/SObjectTableTreeView.cpp, строка 610 · function

```
END_SLATE_FUNCTION_BUILD_OPTIMIZATION void UE::Insights::ObjectProfiler::SObjectTableTreeView::Snapshot_OnSelectionChanged(TSharedPtr<FObjectSnapshotInfo> InSnapshot,ESelectInfo::Type SelectInfo)
```

AST · строки 610–614

```
612 Записывает в SelectedSnapshot значение InSnapshot
613 Вызывает RebuildTree(false)
```

<a id="sym-977024"></a>

## UE::Insights::ObjectProfiler::SObjectTableTreeView::Snapshot_OnGenerateWidget

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/Widgets/SObjectTableTreeView.cpp, строка 619 · function

```
BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION TSharedRef<SWidget> UE::Insights::ObjectProfiler::SObjectTableTreeView::Snapshot_OnGenerateWidget(TSharedRef<FObjectSnapshotInfo> InSnapshot)
```

AST · строки 619–625

```
621 Возвращает SNew(STextBlock) .Text(InSnapshot->GetName()) .ToolTipText(InSnapshot->GetToolTip()) .Margin(2.0f)
```

<a id="sym-977025"></a>

## UE::Insights::ObjectProfiler::SObjectTableTreeView::Snapshot_GetSelectedText

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/Widgets/SObjectTableTreeView.cpp, строка 630 · function

```
END_SLATE_FUNCTION_BUILD_OPTIMIZATION FText UE::Insights::ObjectProfiler::SObjectTableTreeView::Snapshot_GetSelectedText() const
```

AST · строки 630–633

```
632 Возвращает SelectedSnapshot ? SelectedSnapshot->GetName() : LOCTEXT("NoSnapshot", "N/A")
```

<a id="sym-977026"></a>

## UE::Insights::ObjectProfiler::SObjectTableTreeView::Snapshot_GetSelectedToolTipText

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/Widgets/SObjectTableTreeView.cpp, строка 637 · function

```
FText UE::Insights::ObjectProfiler::SObjectTableTreeView::Snapshot_GetSelectedToolTipText() const
```

AST · строки 637–640

```
639 Возвращает SelectedSnapshot ? SelectedSnapshot->GetToolTip() : LOCTEXT("NoSnapshot_ToolTip", "No Snapshot Available")
```

<a id="sym-977027"></a>

## UE::Insights::ObjectProfiler::SObjectTableTreeView::IsObjectDetailsViewVisible

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/Widgets/SObjectTableTreeView.cpp, строка 646 · function

```
bool UE::Insights::ObjectProfiler::SObjectTableTreeView::IsObjectDetailsViewVisible() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 646–649

```
648 Возвращает false
```

<a id="sym-977028"></a>

## UE::Insights::ObjectProfiler::SObjectTableTreeView::ToggleObjectDetailsViewVisibility

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/Widgets/SObjectTableTreeView.cpp, строка 653 · function

```
void UE::Insights::ObjectProfiler::SObjectTableTreeView::ToggleObjectDetailsViewVisibility()
```

AST · строки 653–655

```
654 Пустое тело функции.
```

<a id="sym-977029"></a>

## UE::Insights::ObjectProfiler::SObjectTableTreeView::SetHideObjectsExternalToProject

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/Widgets/SObjectTableTreeView.cpp, строка 661 · function

```
void UE::Insights::ObjectProfiler::SObjectTableTreeView::SetHideObjectsExternalToProject(bool bHide)
```

AST · строки 661–668

```
663 Если (bHideObjectsExternalToProject != bHide)
665   Записывает в bHideObjectsExternalToProject значение bHide
666   Вызывает OnNodeFilteringChanged()
```

<a id="sym-977030"></a>

## UE::Insights::ObjectProfiler::SObjectTableTreeView::MakeFiltersMenu

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/Widgets/SObjectTableTreeView.cpp, строка 672 · function

```
TSharedRef<SWidget> UE::Insights::ObjectProfiler::SObjectTableTreeView::MakeFiltersMenu()
```

AST · строки 672–1059

```
674 Объявляет — FMenuBuilder MenuBuilder(/*bInShouldCloseWindowAfterMenuSelection=*/true, nullptr);
675 Вызывает MenuBuilder.SetSearchable(false)
677 Вызывает MenuBuilder.BeginSection("Filters", LOCTEXT("ContextMenu_Section_Filters", "Filters"))
679 Если (bIsSimplifiedMode)
681   Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("HideObjectsExternalToProject", "Hide objects External to the Project"), LOCTEXT("HideObjectsExternalToProject_TT", "Hides objects that are not part of the current project."), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda( [this] { bHideObjectsExternalToProject = !bHideObjectsExternalToProject; OnNodeFilteringChanged(); }), FCanExecuteAction(), FIsActionChecked::CreateLambda( [this]() -> bool { return bHideObjectsExternalToProject; })), NAME_None, EUserInterfaceActionType::ToggleButton)
702 Если (bCanShowReferencingActors)
704   Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("HideObjectsWithZeroReferencingActors", "Hide objects with No Referencing Actors"), LOCTEXT("HideObjectsWithZeroReferencingActors_TT", "Hides the objects that are not referenced by any Actor."), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda( [this] { bHideObjectsWithZeroReferencingActors = !bHideObjectsWithZeroReferencingActors; OnNodeFilteringChanged(); }), FCanExecuteAction(), FIsActionChecked::CreateLambda( [this]() -> bool { return bHideObjectsWithZeroReferencingActors; })), NAME_None, EUserInterfaceActionType::ToggleButton)
725 Если (!bIsSimplifiedMode || !bHasTotalEstimatedMemory)
727   Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("HideObjectsWithZeroEstimatedMemory", "Hide objects with No Estimated Memory"), LOCTEXT("HideObjectsWithZeroEstimatedMemory_TT", "Hides the objects with no estimated memory (System + Video)."), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda( [this] { bHideObjectsWithZeroEstimatedMemory = !bHideObjectsWithZeroEstimatedMemory; OnNodeFilteringChanged(); }), FCanExecuteAction(), FIsActionChecked::CreateLambda( [this]() -> bool { return bHideObjectsWithZeroEstimatedMemory; })), NAME_None, EUserInterfaceActionType::ToggleButton)
747   Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("HideObjectsWithLowEstimatedMemory", "Hide objects with Low Estimated Memory"), LOCTEXT("HideObjectsWithLowEstimatedMemory_TT", "Hides the objects with exclusive estimated memory (system + video) < 1 MiB."), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda( [this] { bHideObjectsWithLowEstimatedMemory = !bHideObjectsWithLowEstimatedMemory; OnNodeFilteringChanged(); }), FCanExecuteAction(), FIsActionChecked::CreateLambda( [this]() -> bool { return bHideObjectsWithLowEstimatedMemory; })), NAME_None, EUserInterfaceActionType::ToggleButton)
767   Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("HideObjectsWithLowImpact", "Hide objects with Low Impact"), LOCTEXT("HideObjectsWithLowImpact_TT", "Hides the objects with impact % < 1%."), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda( [this] { bHideObjectsWithLowImpact = !bHideObjectsWithLowImpact; OnNodeFilteringChanged(); }), FCanExecuteAction(), FIsActionChecked::CreateLambda( [this]() -> bool { return bHideObjectsWithLowImpact; })), NAME_None, EUserInterfaceActionType::ToggleButton)
788 Если (!bIsSimplifiedMode || bHasTotalEstimatedMemory)
790   Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("HideObjectsWithZeroTotalEstimatedMemory", "Hide objects with No Total Estimated Memory"), LOCTEXT("HideObjectsWithZeroTotalEstimatedMemory_TT", "Hides the objects with no total estimated memory (System + Video)."), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda( [this] { bHideObjectsWithZeroTotalEstimatedMemory = !bHideObjectsWithZeroTotalEstimatedMemory; OnNodeFilteringChanged(); }), FCanExecuteAction::CreateLambda( [this] { return bHasTotalEstimatedMemory; }), FIsActionChecked::CreateLambda( [this]() -> bool { return bHideObjectsWithZeroTotalEstimatedMemory; })), NAME_None, EUserInterfaceActionType::ToggleButton)
814   Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("HideObjectsWithLowTotalEstimatedMemory", "Hide objects with Low Total Estimated Memory"), LOCTEXT("HideObjectsWithLowTotalEstimatedMemory_TT", "Hides the objects with total estimated memory (system + video) < 1 MiB."), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda( [this] { bHideObjectsWithLowTotalEstimatedMemory = !bHideObjectsWithLowTotalEstimatedMemory; OnNodeFilteringChanged(); }), FCanExecuteAction::CreateLambda( [this] { return bHasTotalEstimatedMemory; }), FIsActionChecked::CreateLambda( [this]() -> bool { return bHideObjectsWithLowTotalEstimatedMemory; })), NAME_None, EUserInterfaceActionType::ToggleButton)
838   Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("HideObjectsWithLowTotalImpact", "Hide objects with Low Total Impact"), LOCTEXT("HideObjectsWithLowTotalImpact_TT", "Hides the objects with total impact % < 1%."), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda( [this] { bHideObjectsWithLowTotalImpact = !bHideObjectsWithLowTotalImpact; OnNodeFilteringChanged(); }), FCanExecuteAction::CreateLambda( [this] { return bHasTotalEstimatedMemory; }), FIsActionChecked::CreateLambda( [this]() -> bool { return bHideObjectsWithLowTotalImpact; })), NAME_None, EUserInterfaceActionType::ToggleButton)
863 Если (!bIsSimplifiedMode)
865   Вызывает MenuBuilder.AddMenuSeparator()
867   Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("HidePackages", "Hide packages"), LOCTEXT("HidePackages_TT", "Hides the UPackage objects."), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda( [this] { bHidePackages = !bHidePackages; OnNodeFilteringChanged(); }), FCanExecuteAction(), FIsActionChecked::CreateLambda( [this]() -> bool { return bHidePackages; })), NAME_None, EUserInterfaceActionType::ToggleButton)
887   Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("HideSubObjects", "Hide sub-objects"), LOCTEXT("HideSubObjects_TT", "Hides the sub-objects."), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda( [this] { bHideSubObjects = !bHideSubObjects; OnNodeFilteringChanged(); }), FCanExecuteAction(), FIsActionChecked::CreateLambda( [this]() -> bool { return bHideSubObjects; })), NAME_None, EUserInterfaceActionType::ToggleButton)
908 Если (!bIsSimplifiedMode && bShowAdvancedUI)
910   Вызывает MenuBuilder.AddMenuSeparator()
912   Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("ShowOnlyFieldObjects", "Show only the UField objects"), LOCTEXT("ShowOnlyFieldObjects_TT", "Shows only the UField objects (including UStruct objects)."), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda( [this] { bShowOnlyFieldObjects = !bShowOnlyFieldObjects; bFilterByClassType = bShowOnlyFieldObjects || bShowOnlyStructObjects || bShowOnlyClassObjects || bShowOnlyFunctionObjects || bShowOnlyPackageObjects; OnNodeFilteringChanged(); }), FCanExecuteAction(), FIsActionChecked::CreateLambda( [this]() -> bool { return bShowOnlyFieldObjects; })), NAME_None, EUserInterfaceActionType::ToggleButton)
933   Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("ShowOnlyStructObjects", "Show only the UStruct objects"), LOCTEXT("ShowOnlyStructObjects_TT", "Shows only the UStruct objects (including UClass and UFunction objects)."), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda( [this] { bShowOnlyStructObjects = !bShowOnlyStructObjects; bFilterByClassType = bShowOnlyFieldObjects || bShowOnlyStructObjects || bShowOnlyClassObjects || bShowOnlyFunctionObjects || bShowOnlyPackageObjects; OnNodeFilteringChanged(); }), FCanExecuteAction(), FIsActionChecked::CreateLambda( [this]() -> bool { return bShowOnlyStructObjects; })), NAME_None, EUserInterfaceActionType::ToggleButton)
954   Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("ShowOnlyClassObjects", "Show only the UClass objects"), LOCTEXT("ShowOnlyClassObjects_TT", "Shows only the UClass objects."), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda( [this] { bShowOnlyClassObjects = !bShowOnlyClassObjects; bFilterByClassType = bShowOnlyFieldObjects || bShowOnlyStructObjects || bShowOnlyClassObjects || bShowOnlyFunctionObjects || bShowOnlyPackageObjects; OnNodeFilteringChanged(); }), FCanExecuteAction(), FIsActionChecked::CreateLambda( [this]() -> bool { return bShowOnlyClassObjects; })), NAME_None, EUserInterfaceActionType::ToggleButton)
975   Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("ShowOnlyFunctionObjects", "Show only the UFunction objects"), LOCTEXT("ShowOnlyFunctionObjects_TT", "Shows only the UFunction objects."), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda( [this] { bShowOnlyFunctionObjects = !bShowOnlyFunctionObjects; bFilterByClassType = bShowOnlyFieldObjects || bShowOnlyStructObjects || bShowOnlyClassObjects || bShowOnlyFunctionObjects || bShowOnlyPackageObjects; OnNodeFilteringChanged(); }), FCanExecuteAction(), FIsActionChecked::CreateLambda( [this]() -> bool { return bShowOnlyFunctionObjects; })), NAME_None, EUserInterfaceActionType::ToggleButton)
996   Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("ShowOnlyPackageObjects", "Show only the UPackage objects"), LOCTEXT("ShowOnlyPackageObjects_TT", "Shows only the UPackage objects."), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda( [this] { bShowOnlyPackageObjects = !bShowOnlyPackageObjects; bFilterByClassType = bShowOnlyFieldObjects || bShowOnlyStructObjects || bShowOnlyClassObjects || bShowOnlyFunctionObjects || bShowOnlyPackageObjects; OnNodeFilteringChanged(); }), FCanExecuteAction(), FIsActionChecked::CreateLambda( [this]() -> bool { return bShowOnlyPackageObjects; })), NAME_None, EUserInterfaceActionType::ToggleButton)
1018 Если (!bIsSimplifiedMode)
1020   Вызывает MenuBuilder.AddMenuSeparator()
1022   Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("ShowAdvancedUI", "Show Advanced UI"), LOCTEXT("ShowAdvancedUI_TT", "Shows the advanced UI options (ex.: the advanced filter configurator and the grouping breadcrumb trail)."), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda( [this] { if (bShowAdvancedUI) { bShowAdvancedUI = false; bIsViewPresetsDropDownVisible = false; bIsAdvancedFilterConfiguratorVisible = false; bIsHierarchyBreadcrumbTrailVisible = false; } else { bShowAdvancedUI = true; bIsViewPresetsDropDownVisible = true; bIsAdvancedFilterConfiguratorVisible = true; bIsHierarchyBreadcrumbTrailVisible = true; } OnNodeFilteringChanged(); }), FCanExecuteAction(), FIsActionChecked::CreateLambda( [this]() -> bool { return bShowAdvancedUI; })), NAME_None, EUserInterfaceActionType::ToggleButton)
1056 Вызывает MenuBuilder.EndSection()
1058 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-977031"></a>

## UE::Insights::ObjectProfiler::SObjectTableTreeView::MakeFiltersMenu::__anon017ef8000802

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/Widgets/SObjectTableTreeView.cpp, строка 688 · function

```
UE::Insights::ObjectProfiler::SObjectTableTreeView::MakeFiltersMenu::__anon017ef8000802
```

Лямбда AST · строки 688–691

```
687 Захват лямбды — [this]
689 Записывает в bHideObjectsExternalToProject значение !bHideObjectsExternalToProject
690 Вызывает OnNodeFilteringChanged()
```

<a id="sym-977032"></a>

## UE::Insights::ObjectProfiler::SObjectTableTreeView::MakeFiltersMenu::__anon017ef8000902

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/Widgets/SObjectTableTreeView.cpp, строка 695 · function

```
bool UE::Insights::ObjectProfiler::SObjectTableTreeView::MakeFiltersMenu::__anon017ef8000902()
```

Лямбда AST · строки 695–697

```
694 Захват лямбды — [this]
696 Возвращает bHideObjectsExternalToProject
```

<a id="sym-977033"></a>

## UE::Insights::ObjectProfiler::SObjectTableTreeView::MakeFiltersMenu::__anon017ef8000a02

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/Widgets/SObjectTableTreeView.cpp, строка 711 · function

```
UE::Insights::ObjectProfiler::SObjectTableTreeView::MakeFiltersMenu::__anon017ef8000a02
```

Лямбда AST · строки 711–714

```
710 Захват лямбды — [this]
712 Записывает в bHideObjectsWithZeroReferencingActors значение !bHideObjectsWithZeroReferencingActors
713 Вызывает OnNodeFilteringChanged()
```

<a id="sym-977034"></a>

## UE::Insights::ObjectProfiler::SObjectTableTreeView::MakeFiltersMenu::__anon017ef8000b02

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/Widgets/SObjectTableTreeView.cpp, строка 718 · function

```
bool UE::Insights::ObjectProfiler::SObjectTableTreeView::MakeFiltersMenu::__anon017ef8000b02()
```

Лямбда AST · строки 718–720

```
717 Захват лямбды — [this]
719 Возвращает bHideObjectsWithZeroReferencingActors
```

<a id="sym-977035"></a>

## UE::Insights::ObjectProfiler::SObjectTableTreeView::MakeFiltersMenu::__anon017ef8000c02

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/Widgets/SObjectTableTreeView.cpp, строка 734 · function

```
UE::Insights::ObjectProfiler::SObjectTableTreeView::MakeFiltersMenu::__anon017ef8000c02
```

Лямбда AST · строки 734–737

```
733 Захват лямбды — [this]
735 Записывает в bHideObjectsWithZeroEstimatedMemory значение !bHideObjectsWithZeroEstimatedMemory
736 Вызывает OnNodeFilteringChanged()
```

<a id="sym-977036"></a>

## UE::Insights::ObjectProfiler::SObjectTableTreeView::MakeFiltersMenu::__anon017ef8000d02

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/Widgets/SObjectTableTreeView.cpp, строка 741 · function

```
bool UE::Insights::ObjectProfiler::SObjectTableTreeView::MakeFiltersMenu::__anon017ef8000d02()
```

Лямбда AST · строки 741–743

```
740 Захват лямбды — [this]
742 Возвращает bHideObjectsWithZeroEstimatedMemory
```

<a id="sym-977037"></a>

## UE::Insights::ObjectProfiler::SObjectTableTreeView::MakeFiltersMenu::__anon017ef8000e02

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/Widgets/SObjectTableTreeView.cpp, строка 754 · function

```
UE::Insights::ObjectProfiler::SObjectTableTreeView::MakeFiltersMenu::__anon017ef8000e02
```

Лямбда AST · строки 754–757

```
753 Захват лямбды — [this]
755 Записывает в bHideObjectsWithLowEstimatedMemory значение !bHideObjectsWithLowEstimatedMemory
756 Вызывает OnNodeFilteringChanged()
```

<a id="sym-977038"></a>

## UE::Insights::ObjectProfiler::SObjectTableTreeView::MakeFiltersMenu::__anon017ef8000f02

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/Widgets/SObjectTableTreeView.cpp, строка 761 · function

```
bool UE::Insights::ObjectProfiler::SObjectTableTreeView::MakeFiltersMenu::__anon017ef8000f02()
```

Лямбда AST · строки 761–763

```
760 Захват лямбды — [this]
762 Возвращает bHideObjectsWithLowEstimatedMemory
```

<a id="sym-977039"></a>

## UE::Insights::ObjectProfiler::SObjectTableTreeView::MakeFiltersMenu::__anon017ef8001002

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/Widgets/SObjectTableTreeView.cpp, строка 774 · function

```
UE::Insights::ObjectProfiler::SObjectTableTreeView::MakeFiltersMenu::__anon017ef8001002
```

Лямбда AST · строки 774–777

```
773 Захват лямбды — [this]
775 Записывает в bHideObjectsWithLowImpact значение !bHideObjectsWithLowImpact
776 Вызывает OnNodeFilteringChanged()
```

<a id="sym-977040"></a>

## UE::Insights::ObjectProfiler::SObjectTableTreeView::MakeFiltersMenu::__anon017ef8001102

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/Widgets/SObjectTableTreeView.cpp, строка 781 · function

```
bool UE::Insights::ObjectProfiler::SObjectTableTreeView::MakeFiltersMenu::__anon017ef8001102()
```

Лямбда AST · строки 781–783

```
780 Захват лямбды — [this]
782 Возвращает bHideObjectsWithLowImpact
```

<a id="sym-977041"></a>

## UE::Insights::ObjectProfiler::SObjectTableTreeView::MakeFiltersMenu::__anon017ef8001202

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/Widgets/SObjectTableTreeView.cpp, строка 797 · function

```
UE::Insights::ObjectProfiler::SObjectTableTreeView::MakeFiltersMenu::__anon017ef8001202
```

Лямбда AST · строки 797–800

```
796 Захват лямбды — [this]
798 Записывает в bHideObjectsWithZeroTotalEstimatedMemory значение !bHideObjectsWithZeroTotalEstimatedMemory
799 Вызывает OnNodeFilteringChanged()
```

<a id="sym-977042"></a>

## UE::Insights::ObjectProfiler::SObjectTableTreeView::MakeFiltersMenu::__anon017ef8001302

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/Widgets/SObjectTableTreeView.cpp, строка 803 · function

```
UE::Insights::ObjectProfiler::SObjectTableTreeView::MakeFiltersMenu::__anon017ef8001302
```

Лямбда AST · строки 803–805

```
802 Захват лямбды — [this]
804 Возвращает bHasTotalEstimatedMemory
```

<a id="sym-977043"></a>

## UE::Insights::ObjectProfiler::SObjectTableTreeView::MakeFiltersMenu::__anon017ef8001402

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/Widgets/SObjectTableTreeView.cpp, строка 808 · function

```
bool UE::Insights::ObjectProfiler::SObjectTableTreeView::MakeFiltersMenu::__anon017ef8001402()
```

Лямбда AST · строки 808–810

```
807 Захват лямбды — [this]
809 Возвращает bHideObjectsWithZeroTotalEstimatedMemory
```

<a id="sym-977044"></a>

## UE::Insights::ObjectProfiler::SObjectTableTreeView::MakeFiltersMenu::__anon017ef8001502

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/Widgets/SObjectTableTreeView.cpp, строка 821 · function

```
UE::Insights::ObjectProfiler::SObjectTableTreeView::MakeFiltersMenu::__anon017ef8001502
```

Лямбда AST · строки 821–824

```
820 Захват лямбды — [this]
822 Записывает в bHideObjectsWithLowTotalEstimatedMemory значение !bHideObjectsWithLowTotalEstimatedMemory
823 Вызывает OnNodeFilteringChanged()
```

<a id="sym-977045"></a>

## UE::Insights::ObjectProfiler::SObjectTableTreeView::MakeFiltersMenu::__anon017ef8001602

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/Widgets/SObjectTableTreeView.cpp, строка 827 · function

```
UE::Insights::ObjectProfiler::SObjectTableTreeView::MakeFiltersMenu::__anon017ef8001602
```

Лямбда AST · строки 827–829

```
826 Захват лямбды — [this]
828 Возвращает bHasTotalEstimatedMemory
```

<a id="sym-977046"></a>

## UE::Insights::ObjectProfiler::SObjectTableTreeView::MakeFiltersMenu::__anon017ef8001702

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/Widgets/SObjectTableTreeView.cpp, строка 832 · function

```
bool UE::Insights::ObjectProfiler::SObjectTableTreeView::MakeFiltersMenu::__anon017ef8001702()
```

Лямбда AST · строки 832–834

```
831 Захват лямбды — [this]
833 Возвращает bHideObjectsWithLowTotalEstimatedMemory
```

<a id="sym-977047"></a>

## UE::Insights::ObjectProfiler::SObjectTableTreeView::MakeFiltersMenu::__anon017ef8001802

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/Widgets/SObjectTableTreeView.cpp, строка 845 · function

```
UE::Insights::ObjectProfiler::SObjectTableTreeView::MakeFiltersMenu::__anon017ef8001802
```

Лямбда AST · строки 845–848

```
844 Захват лямбды — [this]
846 Записывает в bHideObjectsWithLowTotalImpact значение !bHideObjectsWithLowTotalImpact
847 Вызывает OnNodeFilteringChanged()
```

<a id="sym-977048"></a>

## UE::Insights::ObjectProfiler::SObjectTableTreeView::MakeFiltersMenu::__anon017ef8001902

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/Widgets/SObjectTableTreeView.cpp, строка 851 · function

```
UE::Insights::ObjectProfiler::SObjectTableTreeView::MakeFiltersMenu::__anon017ef8001902
```

Лямбда AST · строки 851–853

```
850 Захват лямбды — [this]
852 Возвращает bHasTotalEstimatedMemory
```

<a id="sym-977049"></a>

## UE::Insights::ObjectProfiler::SObjectTableTreeView::MakeFiltersMenu::__anon017ef8001a02

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/Widgets/SObjectTableTreeView.cpp, строка 856 · function

```
bool UE::Insights::ObjectProfiler::SObjectTableTreeView::MakeFiltersMenu::__anon017ef8001a02()
```

Лямбда AST · строки 856–858

```
855 Захват лямбды — [this]
857 Возвращает bHideObjectsWithLowTotalImpact
```

<a id="sym-977050"></a>

## UE::Insights::ObjectProfiler::SObjectTableTreeView::MakeFiltersMenu::__anon017ef8001b02

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/Widgets/SObjectTableTreeView.cpp, строка 874 · function

```
UE::Insights::ObjectProfiler::SObjectTableTreeView::MakeFiltersMenu::__anon017ef8001b02
```

Лямбда AST · строки 874–877

```
873 Захват лямбды — [this]
875 Записывает в bHidePackages значение !bHidePackages
876 Вызывает OnNodeFilteringChanged()
```

<a id="sym-977051"></a>

## UE::Insights::ObjectProfiler::SObjectTableTreeView::MakeFiltersMenu::__anon017ef8001c02

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/Widgets/SObjectTableTreeView.cpp, строка 881 · function

```
bool UE::Insights::ObjectProfiler::SObjectTableTreeView::MakeFiltersMenu::__anon017ef8001c02()
```

Лямбда AST · строки 881–883

```
880 Захват лямбды — [this]
882 Возвращает bHidePackages
```

<a id="sym-977052"></a>

## UE::Insights::ObjectProfiler::SObjectTableTreeView::MakeFiltersMenu::__anon017ef8001d02

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/Widgets/SObjectTableTreeView.cpp, строка 894 · function

```
UE::Insights::ObjectProfiler::SObjectTableTreeView::MakeFiltersMenu::__anon017ef8001d02
```

Лямбда AST · строки 894–897

```
893 Захват лямбды — [this]
895 Записывает в bHideSubObjects значение !bHideSubObjects
896 Вызывает OnNodeFilteringChanged()
```

<a id="sym-977053"></a>

## UE::Insights::ObjectProfiler::SObjectTableTreeView::MakeFiltersMenu::__anon017ef8001e02

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/Widgets/SObjectTableTreeView.cpp, строка 901 · function

```
bool UE::Insights::ObjectProfiler::SObjectTableTreeView::MakeFiltersMenu::__anon017ef8001e02()
```

Лямбда AST · строки 901–903

```
900 Захват лямбды — [this]
902 Возвращает bHideSubObjects
```

<a id="sym-977054"></a>

## UE::Insights::ObjectProfiler::SObjectTableTreeView::MakeFiltersMenu::__anon017ef8001f02

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/Widgets/SObjectTableTreeView.cpp, строка 919 · function

```
UE::Insights::ObjectProfiler::SObjectTableTreeView::MakeFiltersMenu::__anon017ef8001f02
```

Лямбда AST · строки 919–923

```
918 Захват лямбды — [this]
920 Записывает в bShowOnlyFieldObjects значение !bShowOnlyFieldObjects
921 Записывает в bFilterByClassType значение bShowOnlyFieldObjects || bShowOnlyStructObjects || bShowOnlyClassObjects || bShowOnlyFunctionObjects || bShowOnlyPackageObjects
922 Вызывает OnNodeFilteringChanged()
```

<a id="sym-977055"></a>

## UE::Insights::ObjectProfiler::SObjectTableTreeView::MakeFiltersMenu::__anon017ef8002002

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/Widgets/SObjectTableTreeView.cpp, строка 927 · function

```
bool UE::Insights::ObjectProfiler::SObjectTableTreeView::MakeFiltersMenu::__anon017ef8002002()
```

Лямбда AST · строки 927–929

```
926 Захват лямбды — [this]
928 Возвращает bShowOnlyFieldObjects
```

<a id="sym-977056"></a>

## UE::Insights::ObjectProfiler::SObjectTableTreeView::MakeFiltersMenu::__anon017ef8002102

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/Widgets/SObjectTableTreeView.cpp, строка 940 · function

```
UE::Insights::ObjectProfiler::SObjectTableTreeView::MakeFiltersMenu::__anon017ef8002102
```

Лямбда AST · строки 940–944

```
939 Захват лямбды — [this]
941 Записывает в bShowOnlyStructObjects значение !bShowOnlyStructObjects
942 Записывает в bFilterByClassType значение bShowOnlyFieldObjects || bShowOnlyStructObjects || bShowOnlyClassObjects || bShowOnlyFunctionObjects || bShowOnlyPackageObjects
943 Вызывает OnNodeFilteringChanged()
```

<a id="sym-977057"></a>

## UE::Insights::ObjectProfiler::SObjectTableTreeView::MakeFiltersMenu::__anon017ef8002202

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/Widgets/SObjectTableTreeView.cpp, строка 948 · function

```
bool UE::Insights::ObjectProfiler::SObjectTableTreeView::MakeFiltersMenu::__anon017ef8002202()
```

Лямбда AST · строки 948–950

```
947 Захват лямбды — [this]
949 Возвращает bShowOnlyStructObjects
```

<a id="sym-977058"></a>

## UE::Insights::ObjectProfiler::SObjectTableTreeView::MakeFiltersMenu::__anon017ef8002302

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/Widgets/SObjectTableTreeView.cpp, строка 961 · function

```
UE::Insights::ObjectProfiler::SObjectTableTreeView::MakeFiltersMenu::__anon017ef8002302
```

Лямбда AST · строки 961–965

```
960 Захват лямбды — [this]
962 Записывает в bShowOnlyClassObjects значение !bShowOnlyClassObjects
963 Записывает в bFilterByClassType значение bShowOnlyFieldObjects || bShowOnlyStructObjects || bShowOnlyClassObjects || bShowOnlyFunctionObjects || bShowOnlyPackageObjects
964 Вызывает OnNodeFilteringChanged()
```

<a id="sym-977059"></a>

## UE::Insights::ObjectProfiler::SObjectTableTreeView::MakeFiltersMenu::__anon017ef8002402

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/Widgets/SObjectTableTreeView.cpp, строка 969 · function

```
bool UE::Insights::ObjectProfiler::SObjectTableTreeView::MakeFiltersMenu::__anon017ef8002402()
```

Лямбда AST · строки 969–971

```
968 Захват лямбды — [this]
970 Возвращает bShowOnlyClassObjects
```

<a id="sym-977060"></a>

## UE::Insights::ObjectProfiler::SObjectTableTreeView::MakeFiltersMenu::__anon017ef8002502

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/Widgets/SObjectTableTreeView.cpp, строка 982 · function

```
UE::Insights::ObjectProfiler::SObjectTableTreeView::MakeFiltersMenu::__anon017ef8002502
```

Лямбда AST · строки 982–986

```
981 Захват лямбды — [this]
983 Записывает в bShowOnlyFunctionObjects значение !bShowOnlyFunctionObjects
984 Записывает в bFilterByClassType значение bShowOnlyFieldObjects || bShowOnlyStructObjects || bShowOnlyClassObjects || bShowOnlyFunctionObjects || bShowOnlyPackageObjects
985 Вызывает OnNodeFilteringChanged()
```

<a id="sym-977061"></a>

## UE::Insights::ObjectProfiler::SObjectTableTreeView::MakeFiltersMenu::__anon017ef8002602

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/Widgets/SObjectTableTreeView.cpp, строка 990 · function

```
bool UE::Insights::ObjectProfiler::SObjectTableTreeView::MakeFiltersMenu::__anon017ef8002602()
```

Лямбда AST · строки 990–992

```
989 Захват лямбды — [this]
991 Возвращает bShowOnlyFunctionObjects
```

<a id="sym-977062"></a>

## UE::Insights::ObjectProfiler::SObjectTableTreeView::MakeFiltersMenu::__anon017ef8002702

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/Widgets/SObjectTableTreeView.cpp, строка 1003 · function

```
UE::Insights::ObjectProfiler::SObjectTableTreeView::MakeFiltersMenu::__anon017ef8002702
```

Лямбда AST · строки 1003–1007

```
1002 Захват лямбды — [this]
1004 Записывает в bShowOnlyPackageObjects значение !bShowOnlyPackageObjects
1005 Записывает в bFilterByClassType значение bShowOnlyFieldObjects || bShowOnlyStructObjects || bShowOnlyClassObjects || bShowOnlyFunctionObjects || bShowOnlyPackageObjects
1006 Вызывает OnNodeFilteringChanged()
```

<a id="sym-977063"></a>

## UE::Insights::ObjectProfiler::SObjectTableTreeView::MakeFiltersMenu::__anon017ef8002802

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/Widgets/SObjectTableTreeView.cpp, строка 1011 · function

```
bool UE::Insights::ObjectProfiler::SObjectTableTreeView::MakeFiltersMenu::__anon017ef8002802()
```

Лямбда AST · строки 1011–1013

```
1010 Захват лямбды — [this]
1012 Возвращает bShowOnlyPackageObjects
```

<a id="sym-977064"></a>

## UE::Insights::ObjectProfiler::SObjectTableTreeView::MakeFiltersMenu::__anon017ef8002902

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/Widgets/SObjectTableTreeView.cpp, строка 1029 · function

```
UE::Insights::ObjectProfiler::SObjectTableTreeView::MakeFiltersMenu::__anon017ef8002902
```

Лямбда AST · строки 1029–1045

```
1028 Захват лямбды — [this]
1030 Если (bShowAdvancedUI)
1032   Записывает в bShowAdvancedUI значение false
1033   Записывает в bIsViewPresetsDropDownVisible значение false
1034   Записывает в bIsAdvancedFilterConfiguratorVisible значение false
1035   Записывает в bIsHierarchyBreadcrumbTrailVisible значение false
1037 Иначе
1039   Записывает в bShowAdvancedUI значение true
1040   Записывает в bIsViewPresetsDropDownVisible значение true
1041   Записывает в bIsAdvancedFilterConfiguratorVisible значение true
1042   Записывает в bIsHierarchyBreadcrumbTrailVisible значение true
1044 Вызывает OnNodeFilteringChanged()
```

<a id="sym-977065"></a>

## UE::Insights::ObjectProfiler::SObjectTableTreeView::MakeFiltersMenu::__anon017ef8002a02

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/Widgets/SObjectTableTreeView.cpp, строка 1049 · function

```
bool UE::Insights::ObjectProfiler::SObjectTableTreeView::MakeFiltersMenu::__anon017ef8002a02()
```

Лямбда AST · строки 1049–1051

```
1048 Захват лямбды — [this]
1050 Возвращает bShowAdvancedUI
```

<a id="sym-977066"></a>

## UE::Insights::ObjectProfiler::SObjectTableTreeView::InternalCreateGroupings

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/Widgets/SObjectTableTreeView.cpp, строка 1065 · function

```
void UE::Insights::ObjectProfiler::SObjectTableTreeView::InternalCreateGroupings()
```

AST · строки 1065–1094

```
1067 Вызывает STableTreeView::InternalCreateGroupings()
1069 Вызывает AvailableGroupings.RemoveAll( [](TSharedPtr<FTreeNodeGrouping>& Grouping) { if (Grouping->Is<FTreeNodeGroupingByUniqueValue>()) { const FName ColumnId = Grouping->As<FTreeNodeGroupingByUniqueValue>().GetColumnId(); return (ColumnId == FObjectTableColumns::ObjectIdColumnId); } return false; })
1080 Объявляет — int32 Index = 1;
1082 Объявляет — auto ClassCategoryGrouping = MakeShared<FObjectGroupingByClassCategory>(SharedThis(this));
1083 Вызывает ClassCategoryGrouping->SetShouldHideObjectBaseClass(true)
1084 Вызывает ClassCategoryGrouping->SetShouldUpdateSegmentedBarGraph(true)
1085 Вызывает AvailableGroupings.Insert(ClassCategoryGrouping, Index++)
1087 Объявляет — auto ClassHierarchyGrouping = MakeShared<FObjectGroupingByClassHierarchy>(SharedThis(this));
1088 Вызывает ClassHierarchyGrouping->SetShouldHideObjectBaseClass(true)
1089 Вызывает ClassHierarchyGrouping->SetShouldUpdateSegmentedBarGraph(false)
1090 Вызывает AvailableGroupings.Insert(ClassHierarchyGrouping, Index++)
1092 Вызывает AvailableGroupings.Insert(MakeShared<FObjectGroupingByObjectName>(), Index++)
1093 Вызывает AvailableGroupings.Insert(MakeShared<FObjectGroupingByOuter>(), Index++)
```

<a id="sym-977067"></a>

## UE::Insights::ObjectProfiler::SObjectTableTreeView::InternalCreateGroupings::__anon017ef8002b02

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/Widgets/SObjectTableTreeView.cpp, строка 1071 · function

```
UE::Insights::ObjectProfiler::SObjectTableTreeView::InternalCreateGroupings::__anon017ef8002b02(TSharedPtr<FTreeNodeGrouping>& Grouping)
```

Лямбда AST · строки 1071–1078

```
1070 Захват лямбды — []
1072 Если (Grouping->Is<FTreeNodeGroupingByUniqueValue>())
1074   Объявляет — const FName ColumnId = Grouping->As<FTreeNodeGroupingByUniqueValue>().GetColumnId();
1075   Возвращает (ColumnId == FObjectTableColumns::ObjectIdColumnId)
1077 Возвращает false
```

<a id="sym-977068"></a>

## UE::Insights::ObjectProfiler::SObjectTableTreeView::InitAvailableViewPresets

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/Widgets/SObjectTableTreeView.cpp, строка 1098 · function

```
void UE::Insights::ObjectProfiler::SObjectTableTreeView::InitAvailableViewPresets()
```

AST · строки 1098–1106

```
1100 Вызывает AvailableViewPresets.Add(FObjectTableViewPresets::CreateAssetViewPreset(*this))
1101 Вызывает AvailableViewPresets.Add(FObjectTableViewPresets::CreateObjectViewPreset(*this))
1102 Вызывает AvailableViewPresets.Add(FObjectTableViewPresets::CreateClassViewPreset(*this))
1103 Вызывает AvailableViewPresets.Add(FObjectTableViewPresets::CreateOuterViewPreset(*this))
1105 Записывает в SelectedViewPreset значение AvailableViewPresets[0]
```

<a id="sym-977069"></a>

## UE::Insights::ObjectProfiler::SObjectTableTreeView::PostApplyAssetsViewPreset

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/Widgets/SObjectTableTreeView.cpp, строка 1110 · function

```
void UE::Insights::ObjectProfiler::SObjectTableTreeView::PostApplyAssetsViewPreset()
```

AST · строки 1110–1160

```
1112 Вызывает check(IsInGameThread())
1114 Если (bHasTotalEstimatedMemory)
1116   Записывает в bHideObjectsWithZeroEstimatedMemory значение false
1117   Записывает в bHideObjectsWithLowEstimatedMemory значение false
1118   Записывает в bHideObjectsWithLowImpact значение false
1120   Записывает в bHideObjectsWithZeroTotalEstimatedMemory значение true
1121   Записывает в bHideObjectsWithLowTotalEstimatedMemory значение false
1122   Записывает в bHideObjectsWithLowTotalImpact значение false
1124   Записывает в bHidePackages значение true
1125   Записывает в bHideSubObjects значение true
1127   Вызывает HideColumn(FObjectTableColumns::EstimatedSizeColumnId)
1128   Вызывает HideColumn(FObjectTableColumns::ImpactColumnId)
1129   Вызывает ShowColumn(FObjectTableColumns::TotalEstimatedSizeColumnId)
1130   Вызывает ShowColumn(FObjectTableColumns::TotalImpactColumnId)
1132   Записывает в ColumnBeingSorted значение FObjectTableColumns::TotalEstimatedSizeColumnId
1133   Записывает в ColumnSortMode значение EColumnSortMode::Descending
1134   Вызывает UpdateCurrentSortingByColumn()
1136 Иначе
1138   Записывает в bHideObjectsWithZeroEstimatedMemory значение true
1139   Записывает в bHideObjectsWithLowEstimatedMemory значение false
1140   Записывает в bHideObjectsWithLowImpact значение false
1142   Записывает в bHideObjectsWithZeroTotalEstimatedMemory значение false
1143   Записывает в bHideObjectsWithLowTotalEstimatedMemory значение false
1144   Записывает в bHideObjectsWithLowTotalImpact значение false
1146   Записывает в bHidePackages значение false
1147   Записывает в bHideSubObjects значение false
1149   Вызывает ShowColumn(FObjectTableColumns::EstimatedSizeColumnId)
1150   Вызывает ShowColumn(FObjectTableColumns::ImpactColumnId)
1151   Вызывает HideColumn(FObjectTableColumns::TotalEstimatedSizeColumnId)
1152   Вызывает HideColumn(FObjectTableColumns::TotalImpactColumnId)
1154   Записывает в ColumnBeingSorted значение FObjectTableColumns::EstimatedSizeColumnId
1155   Записывает в ColumnSortMode значение EColumnSortMode::Descending
1156   Вызывает UpdateCurrentSortingByColumn()
1159 Вызывает UpdateTree()
```

<a id="sym-977070"></a>

## UE::Insights::ObjectProfiler::SObjectTableTreeView::Reset

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/Widgets/SObjectTableTreeView.cpp, строка 1164 · function

```
void UE::Insights::ObjectProfiler::SObjectTableTreeView::Reset()
```

AST · строки 1164–1170

```
1166 Записывает в CurrentSnapshotId значение uint32(-1)
1167 Записывает в NextTimestamp значение 0
1168 Вызывает AvailableSnapshots.Empty()
1169 Вызывает STableTreeView::Reset()
```

<a id="sym-977071"></a>

## UE::Insights::ObjectProfiler::SObjectTableTreeView::Tick

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/Widgets/SObjectTableTreeView.cpp, строка 1174 · function

```
void UE::Insights::ObjectProfiler::SObjectTableTreeView::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 1174–1188

```
1176 Вызывает STableTreeView::Tick(AllottedGeometry, InCurrentTime, InDeltaTime)
1180 Объявляет — uint64 Time = FPlatformTime::Cycles64();
1181 Если (Time > NextTimestamp && !bIsUpdateRunning)
1183   Вызывает UpdateAvailableSnapshots()
1185   Объявляет — const uint64 WaitTime = static_cast<uint64>(3.0 / FPlatformTime::GetSecondsPerCycle64());
1186   Записывает в NextTimestamp значение Time + WaitTime
```

<a id="sym-977072"></a>

## UE::Insights::ObjectProfiler::SObjectTableTreeView::RebuildTree

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/Widgets/SObjectTableTreeView.cpp, строка 1192 · function

```
void UE::Insights::ObjectProfiler::SObjectTableTreeView::RebuildTree(bool bResync)
```

AST · строки 1192–1559

```
1194 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(SObjectTableTreeView::RebuildTree)
1196 Объявляет — FStopwatch Stopwatch;
1197 Вызывает Stopwatch.Start()
1199 Объявляет — FStopwatch SyncStopwatch;
1200 Вызывает SyncStopwatch.Start()
1202 Объявляет — bool bListHasChanged = false;
1204 Объявляет — const uint32 PendingSnapshotId = SelectedSnapshot ? SelectedSnapshot->Id : InvalidSnapshotId;
1205 Если (bResync || PendingSnapshotId != CurrentSnapshotId)
1207   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(RebuildTree_Resync)
1209   Записывает в bListHasChanged значение true
1210   Вызывает ObjectNodes.Empty()
1211   Вызывает Classes.Empty()
1212   Вызывает Packages.Empty()
1213   Вызывает TableRowNodes.Empty()
1214   Записывает в CurrentSnapshotId значение PendingSnapshotId
1215   Записывает в bHasTotalEstimatedMemory значение false
1217   Если (Session.IsValid())
1219     Объявляет — const TraceServices::IObjectProvider* ObjectProvider = TraceServices::ReadObjectProvider(*Session.Get());
1220     Если (ObjectProvider)
1222       Объявляет — TraceServices::FProviderReadScopeLock ProviderReadScope(*ObjectProvider);
1224       Объявляет — const TraceServices::IObjectSnapshot* Snapshot = ObjectProvider->GetSnapshot(PendingSnapshotId);
1225       Если (Snapshot)
1227         Записывает в bHasTotalEstimatedMemory значение Snapshot->HasTotalMemorySizes()
1229         Объявляет — const uint32 ObjectCount = Snapshot->GetObjectArrayNum();
1230         Вызывает ObjectNodes.AddDefaulted(ObjectCount)
1232         Объявляет — uint32 ValidObjectCount = 0;
1233         Объявляет — uint32 PackageCount = 0;
1234         Объявляет — uint32 FunctionCount = 0;
1235         Объявляет — uint32 ClassCount = 0;
1236         Объявляет — uint32 StructCount = 0;
1237         Объявляет — uint32 FieldCount = 0;
1240         Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(ResyncTree_CreateNodes)
1242         Объявляет — TSharedPtr<FObjectTable> ObjectTable = StaticCastSharedPtr<FObjectTable>(GetTable());
1243         Цикл — for (uint32 ObjectId = 0; ObjectId < ObjectCount; ++ObjectId)
1245           Объявляет — const TraceServices::FObjectInfo* Object = Snapshot->GetObject(ObjectId);
1246           Если (Object && Object->Id == ObjectId)
1248             Объявляет — TSharedPtr<FObjectNode> ObjectNode;
1249             Если (EnumHasAnyFlags(Object->FlagsEx, TraceServices::EObjectInfoFlags::IsPackage))
1251               Объявляет — auto PackageNode = MakeShared<FPackageObjectNode>(ObjectTable, *Object);
1252               Вызывает Packages.Add(PackageNode)
1253               Записывает в ObjectNode значение PackageNode
1254               Операция — ++PackageCount
1256             Иначе
1256               Если (EnumHasAnyFlags(Object->FlagsEx, TraceServices::EObjectInfoFlags::IsFunction))
1258                 Объявляет — auto FunctionNode = MakeShared<FFunctionObjectNode>(ObjectTable, *Object);
1259                 Записывает в ObjectNode значение FunctionNode
1260                 Операция — ++FunctionCount
1262               Иначе
1262                 Если (EnumHasAnyFlags(Object->FlagsEx, TraceServices::EObjectInfoFlags::IsClass))
1264                   Объявляет — auto ClassNode = MakeShared<FClassObjectNode>(ObjectTable, *Object);
1265                   Вызывает Classes.Add(ClassNode)
1266                   Записывает в ObjectNode значение ClassNode
1267                   Операция — ++ClassCount
1269                 Иначе
1269                   Если (EnumHasAnyFlags(Object->FlagsEx, TraceServices::EObjectInfoFlags::IsStruct))
1271                     Объявляет — auto StructNode = MakeShared<FStructObjectNode>(ObjectTable, *Object);
1272                     Записывает в ObjectNode значение StructNode
1273                     Операция — ++StructCount
1275                   Иначе
1275                     Если (EnumHasAnyFlags(Object->FlagsEx, TraceServices::EObjectInfoFlags::IsField))
1277                       Объявляет — auto FieldNode = MakeShared<FFieldObjectNode>(ObjectTable, *Object);
1278                       Записывает в ObjectNode значение FieldNode
1279                       Операция — ++FieldCount
1281                     Иначе
1283                       Записывает в ObjectNode значение MakeShared<FObjectNode>(ObjectTable, *Object)
1285             Записывает в ObjectNodes[ObjectId] значение ObjectNode
1286             Операция — ++ValidObjectCount
1291         Вызывает UE_LOGF(LogObjectProfiler, Log, "[Obj] Created nodes for %u objects (%u packages, %u functions, %u classes, %u structs, %u fields)", ValidObjectCount, PackageCount, FunctionCount, ClassCount, StructCount, FieldCount)
1295         Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(ResyncTree_UpdateTableRowNodes)
1297         Вызывает TableRowNodes.Reserve(ValidObjectCount)
1300         Перебор — for (TSharedPtr<FObjectNode>& NodePtr : ObjectNodes)
1302           Если (!NodePtr.IsValid())
1304             Переходит к следующей итерации — continue;
1308           Вызывает NodePtr->SetClass(GetObjectNode(NodePtr->GetClassId()))
1309           Вызывает NodePtr->SetOuter(GetObjectNode(NodePtr->GetOuterId()))
1312           Вызывает TableRowNodes.Add(NodePtr)
1317         Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(ResyncTree_UpdateObjectPaths)
1320         Перебор — for (TSharedPtr<FObjectNode>& NodePtr : ObjectNodes)
1322           Если (!NodePtr.IsValid())
1324             Переходит к следующей итерации — continue;
1328           Вызывает NodePtr->InitObjectPath()
1332         Объявляет — TSharedPtr<IAssetInfoProvider> AssetInfoProvider = WeakAssetInfoProvider.Pin();
1333         Если (AssetInfoProvider.IsValid())
1335           Объявляет — TSet<FName> PackageNamesSet;
1338           Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(ResyncTree_UpdateAssetData)
1340           Перебор — for (TSharedPtr<FObjectNode>& NodePtr : ObjectNodes)
1342             Если (!NodePtr.IsValid())
1344               Переходит к следующей итерации — continue;
1347             Вызывает NodePtr->ConvertObjectPath(AssetInfoProvider)
1349             Если (NodePtr->GetEstimatedMemorySize() == 0 && NodePtr->GetTotalEstimatedMemorySize() == 0)
1352               Переходит к следующей итерации — continue;
1355             Если (bHasTotalEstimatedMemory)
1357               Объявляет — TSharedPtr<FObjectNode> Outer = NodePtr->GetOuter();
1358               Объявляет — const bool bIsPackage = !Outer.IsValid();
1359               Если (bIsPackage)
1361                 Переходит к следующей итерации — continue;
1363               Объявляет — const bool bIsSubObject = Outer.IsValid() && Outer->GetOuter().IsValid();
1364               Если (bIsSubObject)
1366                 Переходит к следующей итерации — continue;
1370             Объявляет — FAssetData Data;
1372             Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(ResyncTree_GetAssetData)
1373             Вызывает AssetInfoProvider->GetAssetData(*NodePtr, Data)
1375             Если (Data.IsValid() && !Data.PackageName.IsNone())
1377               Если (!ShouldSkipActorAttribution(Data))
1379                 Вызывает PackageNamesSet.Add(Data.PackageName)
1381               Вызывает NodePtr->SetMatchedAsset(MoveTemp(Data))
1386           Объявляет — TMap<FName, TSharedRef<FActorSet>> NameToActorMap;
1388           Объявляет — FStopwatch MatchStopwatch;
1389           Вызывает MatchStopwatch.Start()
1391           Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(ResyncTree_MatchNamesToActors)
1392           Объявляет — TArray<FName> PackageNames = PackageNamesSet.Array();
1393           Записывает в NameToActorMap значение AssetInfoProvider->MatchNamesToActors(PackageNames)
1395           Вызывает MatchStopwatch.Stop()
1396           Вызывает UE_LOGF(LogObjectProfiler, Log, "[Obj] MatchNamesToActors: %d packages, %d actors matched in %.4fs", PackageNamesSet.Num(), NameToActorMap.Num(), MatchStopwatch.GetAccumulatedTime())
1401           Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(ResyncTree_UpdateMatchedActors)
1403           Перебор — for (TSharedPtr<FObjectNode>& NodePtr : ObjectNodes)
1405             Если (!NodePtr.IsValid())
1407               Переходит к следующей итерации — continue;
1410             Если (NodePtr->GetEstimatedMemorySize() == 0 && NodePtr->GetTotalEstimatedMemorySize() == 0)
1413               Переходит к следующей итерации — continue;
1416             Если (bHasTotalEstimatedMemory)
1418               Объявляет — TSharedPtr<FObjectNode> Outer = NodePtr->GetOuter();
1419               Объявляет — const bool bIsPackage = !Outer.IsValid();
1420               Если (bIsPackage)
1422                 Переходит к следующей итерации — continue;
1424               Объявляет — const bool bIsSubObject = Outer.IsValid() && Outer->GetOuter().IsValid();
1425               Если (bIsSubObject)
1427                 Переходит к следующей итерации — continue;
1431             Объявляет — const FAssetData& MatchedAsset = NodePtr->GetMatchedAsset();
1432             Если (!MatchedAsset.PackageName.IsNone())
1434               Объявляет — TSharedRef<FActorSet>* ActorSet = NameToActorMap.Find(MatchedAsset.PackageName);
1435               Если (ActorSet)
1437                 Вызывает NodePtr->SetMatchedActors(*ActorSet)
1443           Если (bIsSimplifiedMode && GMaskAssetNames)
1445             Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(ResyncTree_UpdateIdentity)
1447             Перебор — for (TSharedPtr<FObjectNode>& NodePtr : ObjectNodes)
1449               Если (!NodePtr.IsValid())
1451                 Переходит к следующей итерации — continue;
1455               Если (NodePtr->IsField())
1457                 Переходит к следующей итерации — continue;
1460               Объявляет — const FAssetData& MatchedAsset = NodePtr->GetMatchedAsset();
1461               Если (MatchedAsset.IsValid())
1463                 Вызывает NodePtr->SetIdentityMasked(AssetInfoProvider->ShouldMaskAssetIdentity(MatchedAsset))
1465               Иначе
1467                 Вызывает NodePtr->SetIdentityMasked(true)
1472           Если (bIsSimplifiedMode)
1474             Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(ResyncTree_SetOwnedByCurrentProject)
1476             Перебор — for (TSharedPtr<FObjectNode>& NodePtr : ObjectNodes)
1478               Если (!NodePtr.IsValid())
1480                 Переходит к следующей итерации — continue;
1483               Объявляет — const FAssetData& MatchedAsset = NodePtr->GetMatchedAsset();
1484               Если (MatchedAsset.IsValid())
1486                 Вызывает NodePtr->SetOwnedByCurrentProject(AssetInfoProvider->IsAssetOwnedByCurrentProject(MatchedAsset))
1496 Вызывает SyncStopwatch.Stop()
1498 Если (bListHasChanged)
1501   Объявляет — TArray<FTableTreeNodePtr> SelectedItems;
1502   Вызывает TreeView->GetSelectedItems(SelectedItems)
1504   Объявляет — TSharedPtr<ITableTreeViewPreset> Preset = GetSelectedViewPreset();
1505   Если (Preset.IsValid() && (Preset->GetName().ToString().Compare(FString("Assets")) == 0))
1508     Вызывает PostApplyAssetsViewPreset()
1510   Иначе
1512     Вызывает UpdateTree()
1515   Вызывает TreeView->RebuildList()
1518   Если (SelectedItems.Num() > 0)
1520     Вызывает TreeView->ClearSelection()
1521     Перебор — for (FTableTreeNodePtr& NodePtr : SelectedItems)
1523       Если (!NodePtr->Is<FObjectNode>())
1525         Вызывает NodePtr.Reset()
1526         Переходит к следующей итерации — continue;
1528       Записывает в NodePtr значение GetObjectNode(NodePtr->As<FObjectNode>().GetObjectId())
1530     Вызывает SelectedItems.RemoveAll([](const FTableTreeNodePtr& NodePtr) { return !NodePtr.IsValid(); })
1531     Если (SelectedItems.Num() > 0)
1533       Вызывает TreeView->SetItemSelection(SelectedItems, true)
1534       Вызывает TreeView->RequestScrollIntoView(SelectedItems.Last())
1539 Вызывает Stopwatch.Stop()
1540 Объявляет — const double TotalTime = Stopwatch.GetAccumulatedTime();
1541 Если (TotalTime > 0.01)
1543   Объявляет — const double SyncTime = SyncStopwatch.GetAccumulatedTime();
1544   Вызывает UE_LOGF(LogObjectProfiler, Log, "[Obj] Tree view rebuilt in %.4fs (sync: %.4fs + update: %.4fs) --> %d objects", TotalTime, SyncTime, TotalTime - SyncTime, TableRowNodes.Num())
1548 Объявляет — TArray<IObjectProfilerExtender*> Extenders = IModularFeatures::Get().GetModularFeatureImplementations<IObjectProfilerExtender>(ObjectProfilerExtenderFeatureName);
1549 Перебор — for (IObjectProfilerExtender* Extender : Extenders)
1551   Если (Extender)
1553     Объявляет — FOnSnapshotTreeRebuiltParams Params;
1554     Записывает в Params.SnapshotId значение CurrentSnapshotId
1555     Записывает в Params.RebuildDurationSeconds значение TotalTime
1556     Вызывает Extender->OnSnapshotTreeRebuilt(Params)
```

<a id="sym-977073"></a>

## UE::Insights::ObjectProfiler::SObjectTableTreeView::RebuildTree::__anon017ef8002c02

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/Widgets/SObjectTableTreeView.cpp, строка 1530 · function

```
UE::Insights::ObjectProfiler::SObjectTableTreeView::RebuildTree::__anon017ef8002c02(const FTableTreeNodePtr& NodePtr)
```

Лямбда AST · строки 1530–1530

```
1530 Захват лямбды — []
1530 Возвращает !NodePtr.IsValid()
```

<a id="sym-977074"></a>

## UE::Insights::ObjectProfiler::SObjectTableTreeView::ExtendMenu

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/Widgets/SObjectTableTreeView.cpp, строка 1563 · function

```
void UE::Insights::ObjectProfiler::SObjectTableTreeView::ExtendMenu(TSharedRef<FExtender> Extender)
```

AST · строки 1563–1567

```
1565 Вызывает Extender->AddMenuExtension("Misc", EExtensionHook::Before, nullptr, FMenuExtensionDelegate::CreateSP(this, &SObjectTableTreeView::ExtendMenuBeforeMisc))
1566 Вызывает Extender->AddMenuExtension("Misc", EExtensionHook::After, nullptr, FMenuExtensionDelegate::CreateSP(this, &SObjectTableTreeView::ExtendMenuAfterMisc))
```

<a id="sym-977075"></a>

## UE::Insights::ObjectProfiler::SObjectTableTreeView::ExtendMenuBeforeMisc

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/Widgets/SObjectTableTreeView.cpp, строка 1571 · function

```
void UE::Insights::ObjectProfiler::SObjectTableTreeView::ExtendMenuBeforeMisc(FMenuBuilder & MenuBuilder)
```

AST · строки 1571–1577

```
1573 Вызывает MenuBuilder.BeginSection("UObject1", LOCTEXT("ContextMenu_Section_UObject1", "UObject 1"))
1576 Вызывает MenuBuilder.EndSection()
```

<a id="sym-977076"></a>

## UE::Insights::ObjectProfiler::SObjectTableTreeView::ExtendMenuAfterMisc

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/Widgets/SObjectTableTreeView.cpp, строка 1581 · function

```
void UE::Insights::ObjectProfiler::SObjectTableTreeView::ExtendMenuAfterMisc(FMenuBuilder & MenuBuilder)
```

AST · строки 1581–1587

```
1583 Вызывает MenuBuilder.BeginSection("UObject2", LOCTEXT("ContextMenu_Section_UObject2", "UObject 2"))
1586 Вызывает MenuBuilder.EndSection()
```

<a id="sym-977077"></a>

## UE::Insights::ObjectProfiler::SObjectTableTreeView::HasCustomNodeFilter

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/Widgets/SObjectTableTreeView.cpp, строка 1591 · function

```
bool UE::Insights::ObjectProfiler::SObjectTableTreeView::HasCustomNodeFilter() const
```

AST · строки 1591–1604

```
1593 Возвращает bFilterByClassType || bHideObjectsWithZeroReferencingActors || bHideObjectsWithZeroEstimatedMemory || bHideObjectsWithLowEstimatedMemory || bHideObjectsWithLowImpact || bHideObjectsWithZeroTotalEstimatedMemory || bHideObjectsWithLowTotalEstimatedMemory || bHideObjectsWithLowTotalImpact || bHidePackages || bHideSubObjects || bHideObjectsExternalToProject
```

<a id="sym-977078"></a>

## UE::Insights::ObjectProfiler::SObjectTableTreeView::FilterNodeCustom

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/Widgets/SObjectTableTreeView.cpp, строка 1608 · function

```
bool UE::Insights::ObjectProfiler::SObjectTableTreeView::FilterNodeCustom(const FTableTreeNode & InNode) const
```

AST · строки 1608–1736

```
1610 Если (InNode.Is<FObjectNode>())
1612   Объявляет — const FObjectNode& ObjectNode = InNode.As<FObjectNode>();
1614   Если (bHideObjectsExternalToProject && !ObjectNode.IsOwnedByCurrentProject())
1616     Возвращает false
1619   Если (bFilterByClassType)
1621     Если (bShowOnlyFieldObjects)
1623       Если (!ObjectNode.Is<FFieldObjectNode>())
1625         Возвращает false
1628     Если (bShowOnlyStructObjects)
1630       Если (!ObjectNode.Is<FStructObjectNode>())
1632         Возвращает false
1635     Если (bShowOnlyClassObjects)
1637       Если (!ObjectNode.Is<FClassObjectNode>())
1639         Возвращает false
1642     Если (bShowOnlyFunctionObjects)
1644       Если (!ObjectNode.Is<FFunctionObjectNode>())
1646         Возвращает false
1649     Если (bShowOnlyPackageObjects)
1651       Если (!ObjectNode.Is<FPackageObjectNode>())
1653         Возвращает false
1658   Если (bHideObjectsWithZeroReferencingActors)
1660     Объявляет — const uint32 NumReferences = ObjectNode.GetNumReferences();
1661     Если (NumReferences == 0)
1663       Возвращает false
1667   Если (bHideObjectsWithZeroEstimatedMemory)
1669     Объявляет — const int64 EstimatedMemSize = ObjectNode.GetEstimatedMemorySize();
1670     Если (EstimatedMemSize == 0)
1672       Возвращает false
1675   Если (bHideObjectsWithLowEstimatedMemory)
1677     Объявляет — const int64 EstimatedMemSize = ObjectNode.GetEstimatedMemorySize();
1678     Если (EstimatedMemSize < 1024 * 1024)
1680       Возвращает false
1683   Если (bHideObjectsWithLowImpact)
1685     Объявляет — TOptional<double> EstimatedImpact = ObjectNode.GetEstimatedMemoryImpact();
1686     Если (!EstimatedImpact.IsSet() || EstimatedImpact.GetValue() < 0.01)
1688       Возвращает false
1692   Если (bHideObjectsWithZeroTotalEstimatedMemory)
1694     Объявляет — const int64 EstimatedMemSize = ObjectNode.GetTotalEstimatedMemorySize();
1695     Если (EstimatedMemSize == 0)
1697       Возвращает false
1700   Если (bHideObjectsWithLowTotalEstimatedMemory)
1702     Объявляет — const int64 EstimatedMemSize = ObjectNode.GetTotalEstimatedMemorySize();
1703     Если (EstimatedMemSize < 1024 * 1024)
1705       Возвращает false
1708   Если (bHideObjectsWithLowTotalImpact)
1710     Объявляет — TOptional<double> EstimatedImpact = ObjectNode.GetTotalEstimatedMemoryImpact();
1711     Если (!EstimatedImpact.IsSet() || EstimatedImpact.GetValue() < 0.01)
1713       Возвращает false
1717   Если (bHidePackages)
1719     Объявляет — TSharedPtr<FObjectNode> Outer = ObjectNode.GetOuter();
1720     Если (!Outer.IsValid())
1722       Возвращает false
1725   Если (bHideSubObjects)
1727     Объявляет — TSharedPtr<FObjectNode> Outer = ObjectNode.GetOuter();
1728     Если (Outer.IsValid() && Outer->GetOuter().IsValid())
1730       Возвращает false
1735 Возвращает true
```

<a id="sym-977079"></a>

## UE::Insights::ObjectProfiler::SObjectTableTreeView::UpdateBannerText

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/Widgets/SObjectTableTreeView.cpp, строка 1740 · function

```
void UE::Insights::ObjectProfiler::SObjectTableTreeView::UpdateBannerText()
```

AST · строки 1740–1749

```
1742 Если (bHideObjectsExternalToProject && FilteredNodesPtr && FilteredNodesPtr->Num() == 0 && TableRowNodes.Num() > 0)
1744   Записывает в TreeViewBannerText значение LOCTEXT("OnlyExternalObjectsFound", "All objects have been filtered out. Uncheck 'Hide External Objects' in the toolbar.")
1745   Завершает вызов без значения
1748 Вызывает STableTreeView::UpdateBannerText()
```

<a id="sym-977080"></a>

## UE::Insights::ObjectProfiler::SObjectTableTreeView::GetObjectNode

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/Widgets/SObjectTableTreeView.cpp, строка 1753 · function

```
TSharedPtr<FObjectNode> UE::Insights::ObjectProfiler::SObjectTableTreeView::GetObjectNode(uint32 ObjectId)
```

AST · строки 1753–1756

```
1755 Возвращает (ObjectId < uint32(ObjectNodes.Num())) ? ObjectNodes[ObjectId] : nullptr
```

<a id="sym-977081"></a>

## UE::Insights::ObjectProfiler::SObjectTableTreeView::SelectObjectNode

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/Widgets/SObjectTableTreeView.cpp, строка 1760 · function

```
void UE::Insights::ObjectProfiler::SObjectTableTreeView::SelectObjectNode(uint32 ObjectId)
```

AST · строки 1760–1768

```
1762 Объявляет — TSharedPtr<FObjectNode> NodePtr = GetObjectNode(ObjectId);
1763 Если (NodePtr)
1765   Вызывает TreeView->SetSelection(NodePtr)
1766   Вызывает TreeView->RequestScrollIntoView(NodePtr)
```

<a id="sym-977082"></a>

## UE::Insights::ObjectProfiler::FObjectSnapshotInfo::FObjectSnapshotInfo

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/Widgets/SObjectTableTreeView.h, строка 31 · function

```
UE::Insights::ObjectProfiler::FObjectSnapshotInfo::FObjectSnapshotInfo()
```

AST · строки 31–31

```
31 Пустое тело функции.
```

<a id="sym-977083"></a>

## UE::Insights::ObjectProfiler::FObjectSnapshotInfo::GetId

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/Widgets/SObjectTableTreeView.h, строка 33 · function

```
uint32 UE::Insights::ObjectProfiler::FObjectSnapshotInfo::GetId() const
```

AST · строки 33–33

```
33 Возвращает Id
```

<a id="sym-977084"></a>

## UE::Insights::ObjectProfiler::FObjectSnapshotInfo::HasTotalEstimatedMemory

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/Widgets/SObjectTableTreeView.h, строка 34 · function

```
bool UE::Insights::ObjectProfiler::FObjectSnapshotInfo::HasTotalEstimatedMemory() const
```

AST · строки 34–34

```
34 Возвращает bHasTotalEstimatedMemory
```

<a id="sym-977085"></a>

## UE::Insights::ObjectProfiler::FObjectSnapshotInfo::GetName

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/Widgets/SObjectTableTreeView.h, строка 36 · prototype

```
FText UE::Insights::ObjectProfiler::FObjectSnapshotInfo::GetName() const
```

[Разбор связанной реализации](symbols-0978.md#sym-977019)

<a id="sym-977086"></a>

## UE::Insights::ObjectProfiler::FObjectSnapshotInfo::GetToolTip

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/Widgets/SObjectTableTreeView.h, строка 37 · prototype

```
FText UE::Insights::ObjectProfiler::FObjectSnapshotInfo::GetToolTip() const
```

[Разбор связанной реализации](symbols-0978.md#sym-977020)

<a id="sym-977087"></a>

## UE::Insights::ObjectProfiler::SObjectTableTreeView::SObjectTableTreeView

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/Widgets/SObjectTableTreeView.h, строка 55 · prototype

```
UE::Insights::ObjectProfiler::SObjectTableTreeView::SObjectTableTreeView()
```

[Разбор связанной реализации](symbols-0978.md#sym-977004)

Комментарий исходника

```
Default constructor.
```

<a id="sym-977088"></a>

## UE::Insights::ObjectProfiler::SObjectTableTreeView::~SObjectTableTreeView

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/Widgets/SObjectTableTreeView.h, строка 58 · prototype

```
UE::Insights::ObjectProfiler::SObjectTableTreeView::~SObjectTableTreeView()
```

[Разбор связанной реализации](symbols-0978.md#sym-977005)

Комментарий исходника

```
Virtual destructor.
```

<a id="sym-977089"></a>

## UE::Insights::ObjectProfiler::SObjectTableTreeView::SLATE_BEGIN_ARGS

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/Widgets/SObjectTableTreeView.h, строка 60 · function

```
UE::Insights::ObjectProfiler::SObjectTableTreeView::SLATE_BEGIN_ARGS(SObjectTableTreeView)
```

AST · строки 60–60

```
60 Пустое тело функции.
```

<a id="sym-977090"></a>

## UE::Insights::ObjectProfiler::SObjectTableTreeView::SLATE_END_ARGS

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/Widgets/SObjectTableTreeView.h, строка 61 · prototype

```
UE::Insights::ObjectProfiler::SObjectTableTreeView::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-977091"></a>

## UE::Insights::ObjectProfiler::SObjectTableTreeView::ConstructHeaderArea

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/Widgets/SObjectTableTreeView.h, строка 69 · prototype

```
void UE::Insights::ObjectProfiler::SObjectTableTreeView::ConstructHeaderArea(TSharedRef<SVerticalBox> InHostBox)
```

Реализация для этой записи пока не установлена.

<a id="sym-977092"></a>

## UE::Insights::ObjectProfiler::SObjectTableTreeView::ConstructFooter

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/Widgets/SObjectTableTreeView.h, строка 70 · prototype

```
TSharedPtr<SWidget> UE::Insights::ObjectProfiler::SObjectTableTreeView::ConstructFooter()
```

Реализация для этой записи пока не установлена.

<a id="sym-977093"></a>

## UE::Insights::ObjectProfiler::SObjectTableTreeView::Reset

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/Widgets/SObjectTableTreeView.h, строка 72 · prototype

```
void UE::Insights::ObjectProfiler::SObjectTableTreeView::Reset()
```

[Разбор связанной реализации](symbols-0978.md#sym-977070)

<a id="sym-977094"></a>

## UE::Insights::ObjectProfiler::SObjectTableTreeView::GetSegmentedBarGraph

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/Widgets/SObjectTableTreeView.h, строка 74 · function

```
TWeakPtr<SSegmentedBarGraph> UE::Insights::ObjectProfiler::SObjectTableTreeView::GetSegmentedBarGraph() const
```

AST · строки 74–77

```
76 Возвращает WeakSegmentedBarGraph
```

<a id="sym-977095"></a>

## UE::Insights::ObjectProfiler::SObjectTableTreeView::SetSegmentedBarGraph

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/Widgets/SObjectTableTreeView.h, строка 79 · function

```
void UE::Insights::ObjectProfiler::SObjectTableTreeView::SetSegmentedBarGraph(TWeakPtr<SSegmentedBarGraph> InSegmentedBarGraph)
```

Выполняет присваивание WeakSegmentedBarGraph из InSegmentedBarGraph. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 79–82

```
81 Записывает в WeakSegmentedBarGraph значение InSegmentedBarGraph
```

<a id="sym-977096"></a>

## UE::Insights::ObjectProfiler::SObjectTableTreeView::GetObjectDetailsView

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/Widgets/SObjectTableTreeView.h, строка 84 · function

```
TWeakPtr<SObjectDetailsView> UE::Insights::ObjectProfiler::SObjectTableTreeView::GetObjectDetailsView() const
```

AST · строки 84–87

```
86 Возвращает WeakObjectDetailsView
```

<a id="sym-977097"></a>

## UE::Insights::ObjectProfiler::SObjectTableTreeView::SetObjectDetailsView

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/Widgets/SObjectTableTreeView.h, строка 89 · function

```
void UE::Insights::ObjectProfiler::SObjectTableTreeView::SetObjectDetailsView(TWeakPtr<SObjectDetailsView> InObjectDetailsView)
```

Выполняет присваивание WeakObjectDetailsView из InObjectDetailsView. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 89–92

```
91 Записывает в WeakObjectDetailsView значение InObjectDetailsView
```

<a id="sym-977098"></a>

## UE::Insights::ObjectProfiler::SObjectTableTreeView::Tick

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/Widgets/SObjectTableTreeView.h, строка 101 · prototype

```
void UE::Insights::ObjectProfiler::SObjectTableTreeView::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-0978.md#sym-977071)

Комментарий исходника

```
Ticks this widget.  Override in derived classes, but always call the parent implementation.

@param  AllottedGeometry The space allotted for this widget
@param  InCurrentTime  Current absolute real time
@param  InDeltaTime  Real time passed since last tick
```

<a id="sym-977099"></a>

## UE::Insights::ObjectProfiler::SObjectTableTreeView::RebuildTree

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/Widgets/SObjectTableTreeView.h, строка 107 · prototype

```
void UE::Insights::ObjectProfiler::SObjectTableTreeView::RebuildTree(bool bResync)
```

[Разбор связанной реализации](symbols-0978.md#sym-977072)

Комментарий исходника

```
Rebuilds the tree (if necessary).
@param bResync - If true, it forces a resync
```

<a id="sym-977100"></a>

## UE::Insights::ObjectProfiler::SObjectTableTreeView::GetAssetInfoProvider

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/Widgets/SObjectTableTreeView.h, строка 109 · function

```
TSharedPtr<IAssetInfoProvider> UE::Insights::ObjectProfiler::SObjectTableTreeView::GetAssetInfoProvider() const
```

Возвращает результат WeakAssetInfoProvider.Pin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 109–112

```
111 Возвращает WeakAssetInfoProvider.Pin()
```

<a id="sym-977101"></a>

## UE::Insights::ObjectProfiler::SObjectTableTreeView::SetAssetInfoProvider

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/Widgets/SObjectTableTreeView.h, строка 114 · function

```
void UE::Insights::ObjectProfiler::SObjectTableTreeView::SetAssetInfoProvider(TSharedPtr<IAssetInfoProvider> InAssetInfoProvider)
```

AST · строки 114–117

```
116 Записывает в WeakAssetInfoProvider значение InAssetInfoProvider.ToWeakPtr()
```

<a id="sym-977102"></a>

## UE::Insights::ObjectProfiler::SObjectTableTreeView::GetObjectNode

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/Widgets/SObjectTableTreeView.h, строка 119 · prototype

```
TSharedPtr<FObjectNode> UE::Insights::ObjectProfiler::SObjectTableTreeView::GetObjectNode(uint32 ObjectId)
```

[Разбор связанной реализации](symbols-0978.md#sym-977080)

<a id="sym-977103"></a>

## UE::Insights::ObjectProfiler::SObjectTableTreeView::SelectObjectNode

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/Widgets/SObjectTableTreeView.h, строка 120 · prototype

```
void UE::Insights::ObjectProfiler::SObjectTableTreeView::SelectObjectNode(uint32 ObjectId)
```

[Разбор связанной реализации](symbols-0978.md#sym-977081)

<a id="sym-977104"></a>

## UE::Insights::ObjectProfiler::SObjectTableTreeView::IsHideObjectsExternalToProject

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/Widgets/SObjectTableTreeView.h, строка 123 · function

```
bool UE::Insights::ObjectProfiler::SObjectTableTreeView::IsHideObjectsExternalToProject() const
```

AST · строки 123–123

```
123 Возвращает bHideObjectsExternalToProject
```

<a id="sym-977105"></a>

## UE::Insights::ObjectProfiler::SObjectTableTreeView::SetHideObjectsExternalToProject

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/Widgets/SObjectTableTreeView.h, строка 124 · prototype

```
void UE::Insights::ObjectProfiler::SObjectTableTreeView::SetHideObjectsExternalToProject(bool bHide)
```

[Разбор связанной реализации](symbols-0978.md#sym-977029)

<a id="sym-977106"></a>

## UE::Insights::ObjectProfiler::SObjectTableTreeView::HasTotalEstimatedMemory

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/Widgets/SObjectTableTreeView.h, строка 127 · function

```
bool UE::Insights::ObjectProfiler::SObjectTableTreeView::HasTotalEstimatedMemory() const
```

AST · строки 127–127

```
127 Возвращает bHasTotalEstimatedMemory
```

<a id="sym-977107"></a>

## UE::Insights::ObjectProfiler::SObjectTableTreeView::PostApplyAssetsViewPreset

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/Widgets/SObjectTableTreeView.h, строка 129 · prototype

```
void UE::Insights::ObjectProfiler::SObjectTableTreeView::PostApplyAssetsViewPreset()
```

[Разбор связанной реализации](symbols-0978.md#sym-977069)

<a id="sym-977108"></a>

## UE::Insights::ObjectProfiler::SObjectTableTreeView::InternalCreateGroupings

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/Widgets/SObjectTableTreeView.h, строка 132 · prototype

```
void UE::Insights::ObjectProfiler::SObjectTableTreeView::InternalCreateGroupings()
```

[Разбор связанной реализации](symbols-0978.md#sym-977066)

<a id="sym-977109"></a>

## UE::Insights::ObjectProfiler::SObjectTableTreeView::ExtendMenu

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/Widgets/SObjectTableTreeView.h, строка 134 · prototype

```
void UE::Insights::ObjectProfiler::SObjectTableTreeView::ExtendMenu(TSharedRef<FExtender> Extender)
```

[Разбор связанной реализации](symbols-0978.md#sym-977074)

<a id="sym-977110"></a>

## UE::Insights::ObjectProfiler::SObjectTableTreeView::ExtendMenuBeforeMisc

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/Widgets/SObjectTableTreeView.h, строка 135 · prototype

```
void UE::Insights::ObjectProfiler::SObjectTableTreeView::ExtendMenuBeforeMisc(FMenuBuilder & MenuBuilder)
```

[Разбор связанной реализации](symbols-0978.md#sym-977075)

<a id="sym-977111"></a>

## UE::Insights::ObjectProfiler::SObjectTableTreeView::ExtendMenuAfterMisc

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/Widgets/SObjectTableTreeView.h, строка 136 · prototype

```
void UE::Insights::ObjectProfiler::SObjectTableTreeView::ExtendMenuAfterMisc(FMenuBuilder & MenuBuilder)
```

[Разбор связанной реализации](symbols-0978.md#sym-977076)

<a id="sym-977112"></a>

## UE::Insights::ObjectProfiler::SObjectTableTreeView::HasCustomNodeFilter

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/Widgets/SObjectTableTreeView.h, строка 138 · prototype

```
bool UE::Insights::ObjectProfiler::SObjectTableTreeView::HasCustomNodeFilter() const
```

[Разбор связанной реализации](symbols-0978.md#sym-977077)

<a id="sym-977113"></a>

## UE::Insights::ObjectProfiler::SObjectTableTreeView::FilterNodeCustom

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/Widgets/SObjectTableTreeView.h, строка 139 · prototype

```
bool UE::Insights::ObjectProfiler::SObjectTableTreeView::FilterNodeCustom(const FTableTreeNode & InNode) const
```

[Разбор связанной реализации](symbols-0978.md#sym-977078)

<a id="sym-977114"></a>

## UE::Insights::ObjectProfiler::SObjectTableTreeView::TreeView_OnMouseButtonDoubleClick

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/Widgets/SObjectTableTreeView.h, строка 141 · prototype

```
void UE::Insights::ObjectProfiler::SObjectTableTreeView::TreeView_OnMouseButtonDoubleClick(FTableTreeNodePtr NodePtr)
```

[Разбор связанной реализации](symbols-0978.md#sym-977018)

<a id="sym-977115"></a>

## UE::Insights::ObjectProfiler::SObjectTableTreeView::TreeView_OnSelectionChanged

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/Widgets/SObjectTableTreeView.h, строка 142 · prototype

```
void UE::Insights::ObjectProfiler::SObjectTableTreeView::TreeView_OnSelectionChanged(FTableTreeNodePtr SelectedItem,ESelectInfo::Type SelectInfo)
```

[Разбор связанной реализации](symbols-0978.md#sym-977017)

<a id="sym-977116"></a>

## UE::Insights::ObjectProfiler::SObjectTableTreeView::UpdateBannerText

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/Widgets/SObjectTableTreeView.h, строка 144 · prototype

```
void UE::Insights::ObjectProfiler::SObjectTableTreeView::UpdateBannerText()
```

[Разбор связанной реализации](symbols-0978.md#sym-977079)

<a id="sym-977117"></a>

## UE::Insights::ObjectProfiler::SObjectTableTreeView::UpdateAvailableSnapshots

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/Widgets/SObjectTableTreeView.h, строка 147 · prototype

```
void UE::Insights::ObjectProfiler::SObjectTableTreeView::UpdateAvailableSnapshots()
```

[Разбор связанной реализации](symbols-0978.md#sym-977021)

<a id="sym-977118"></a>

## UE::Insights::ObjectProfiler::SObjectTableTreeView::ConstructSnapshotSelector

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/Widgets/SObjectTableTreeView.h, строка 148 · prototype

```
void UE::Insights::ObjectProfiler::SObjectTableTreeView::ConstructSnapshotSelector(TSharedPtr<SHorizontalBox> Box)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 200](symbols-0978.md#sym-977007)

<a id="sym-977119"></a>

## UE::Insights::ObjectProfiler::SObjectTableTreeView::Snapshot_OnSelectionChanged

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/Widgets/SObjectTableTreeView.h, строка 149 · prototype

```
void UE::Insights::ObjectProfiler::SObjectTableTreeView::Snapshot_OnSelectionChanged(TSharedPtr<FObjectSnapshotInfo> InSnapshot,ESelectInfo::Type SelectInfo)
```

Реализация для этой записи пока не установлена.

<a id="sym-977120"></a>

## UE::Insights::ObjectProfiler::SObjectTableTreeView::Snapshot_OnGenerateWidget

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/Widgets/SObjectTableTreeView.h, строка 150 · prototype

```
TSharedRef<SWidget> UE::Insights::ObjectProfiler::SObjectTableTreeView::Snapshot_OnGenerateWidget(TSharedRef<FObjectSnapshotInfo> InSnapshot)
```

Реализация для этой записи пока не установлена.

<a id="sym-977121"></a>

## UE::Insights::ObjectProfiler::SObjectTableTreeView::Snapshot_GetSelectedText

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/Widgets/SObjectTableTreeView.h, строка 151 · prototype

```
FText UE::Insights::ObjectProfiler::SObjectTableTreeView::Snapshot_GetSelectedText() const
```

Реализация для этой записи пока не установлена.

<a id="sym-977122"></a>

## UE::Insights::ObjectProfiler::SObjectTableTreeView::Snapshot_GetSelectedToolTipText

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/Widgets/SObjectTableTreeView.h, строка 152 · prototype

```
FText UE::Insights::ObjectProfiler::SObjectTableTreeView::Snapshot_GetSelectedToolTipText() const
```

[Разбор связанной реализации](symbols-0978.md#sym-977026)

<a id="sym-977123"></a>

## UE::Insights::ObjectProfiler::SObjectTableTreeView::MakeFiltersMenu

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/Widgets/SObjectTableTreeView.h, строка 154 · prototype

```
TSharedRef<SWidget> UE::Insights::ObjectProfiler::SObjectTableTreeView::MakeFiltersMenu()
```

[Разбор связанной реализации](symbols-0978.md#sym-977030)

<a id="sym-977124"></a>

## UE::Insights::ObjectProfiler::SObjectTableTreeView::IsObjectDetailsViewVisible

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/Widgets/SObjectTableTreeView.h, строка 156 · prototype

```
bool UE::Insights::ObjectProfiler::SObjectTableTreeView::IsObjectDetailsViewVisible() const
```

[Разбор связанной реализации](symbols-0978.md#sym-977027)

<a id="sym-977125"></a>

## UE::Insights::ObjectProfiler::SObjectTableTreeView::ToggleObjectDetailsViewVisibility

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/Widgets/SObjectTableTreeView.h, строка 157 · prototype

```
void UE::Insights::ObjectProfiler::SObjectTableTreeView::ToggleObjectDetailsViewVisibility()
```

[Разбор связанной реализации](symbols-0978.md#sym-977028)

<a id="sym-977126"></a>

## UE::Insights::ObjectProfiler::SObjectTableTreeView::UpdateSelectionStatsText

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/Widgets/SObjectTableTreeView.h, строка 159 · prototype

```
void UE::Insights::ObjectProfiler::SObjectTableTreeView::UpdateSelectionStatsText()
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 179](symbols-0978.md#sym-977006) · [строка 472](symbols-0978.md#sym-977017)

<a id="sym-977127"></a>

## UE::Insights::ObjectProfiler::SObjectTableTreeView::GetNumSelectedObjectsText

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/Widgets/SObjectTableTreeView.h, строка 160 · function

```
FText UE::Insights::ObjectProfiler::SObjectTableTreeView::GetNumSelectedObjectsText() const
```

AST · строки 160–160

```
160 Возвращает NumSelectedObjectsText
```

<a id="sym-977128"></a>

## UE::Insights::ObjectProfiler::SObjectTableTreeView::GetSelectedObjectsText

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/Widgets/SObjectTableTreeView.h, строка 161 · function

```
FText UE::Insights::ObjectProfiler::SObjectTableTreeView::GetSelectedObjectsText() const
```

AST · строки 161–161

```
161 Возвращает SelectedObjectsText
```

<a id="sym-977129"></a>

## UE::Insights::ObjectProfiler::SObjectTableTreeView::GetSelectionStructSizeText

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/Widgets/SObjectTableTreeView.h, строка 162 · function

```
FText UE::Insights::ObjectProfiler::SObjectTableTreeView::GetSelectionStructSizeText() const
```

AST · строки 162–162

```
162 Возвращает SelectionStructSizeText
```

<a id="sym-977130"></a>

## UE::Insights::ObjectProfiler::SObjectTableTreeView::GetSelectionSystemMemSizeText

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/Widgets/SObjectTableTreeView.h, строка 163 · function

```
FText UE::Insights::ObjectProfiler::SObjectTableTreeView::GetSelectionSystemMemSizeText() const
```

AST · строки 163–163

```
163 Возвращает SelectionSystemMemSizeText
```

<a id="sym-977131"></a>

## UE::Insights::ObjectProfiler::SObjectTableTreeView::GetSelectionVideoMemSizeText

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/Widgets/SObjectTableTreeView.h, строка 164 · function

```
FText UE::Insights::ObjectProfiler::SObjectTableTreeView::GetSelectionVideoMemSizeText() const
```

AST · строки 164–164

```
164 Возвращает SelectionVideoMemSizeText
```

<a id="sym-977132"></a>

## UE::Insights::ObjectProfiler::SObjectTableTreeView::InitAvailableViewPresets

Source/Developer/TraceInsights/Private/Insights/ObjectProfiler/Widgets/SObjectTableTreeView.h, строка 166 · prototype

```
void UE::Insights::ObjectProfiler::SObjectTableTreeView::InitAvailableViewPresets()
```

[Разбор связанной реализации](symbols-0978.md#sym-977068)

<a id="sym-977133"></a>

## UE::Insights::SpatialProfiler::FSpatialProfilerManager::Get

Source/Developer/TraceInsights/Private/Insights/SpatialProfiler/SpatialProfilerManager.cpp, строка 32 · function

```
TSharedPtr<FSpatialProfilerManager> UE::Insights::SpatialProfiler::FSpatialProfilerManager::Get()
```

AST · строки 32–35

```
34 Возвращает Instance
```

<a id="sym-977134"></a>

## UE::Insights::SpatialProfiler::FSpatialProfilerManager::CreateInstance

Source/Developer/TraceInsights/Private/Insights/SpatialProfiler/SpatialProfilerManager.cpp, строка 39 · function

```
TSharedPtr<FSpatialProfilerManager> UE::Insights::SpatialProfiler::FSpatialProfilerManager::CreateInstance()
```

AST · строки 39–49

```
41 Вызывает ensure(!Instance.IsValid())
42 Если (Instance.IsValid())
44   Вызывает Instance.Reset()
47 Записывает в Instance значение MakeShared<FSpatialProfilerManager>()
48 Возвращает Instance
```

<a id="sym-977135"></a>

## UE::Insights::SpatialProfiler::FSpatialProfilerManager::~FSpatialProfilerManager

Source/Developer/TraceInsights/Private/Insights/SpatialProfiler/SpatialProfilerManager.cpp, строка 53 · function

```
UE::Insights::SpatialProfiler::FSpatialProfilerManager::~FSpatialProfilerManager()
```

Передаёт управление ensure с аргументами !bIsInitialized. Сам вызов записан как отдельная инструкция.

AST · строки 53–56

```
55 Вызывает ensure(!bIsInitialized)
```

<a id="sym-977136"></a>

## UE::Insights::SpatialProfiler::FSpatialProfilerManager::Initialize

Source/Developer/TraceInsights/Private/Insights/SpatialProfiler/SpatialProfilerManager.cpp, строка 60 · function

```
void UE::Insights::SpatialProfiler::FSpatialProfilerManager::Initialize(IUnrealInsightsModule & InsightsModule)
```

AST · строки 60–77

```
62 Если (!ensure(!bIsInitialized))
64   Завершает вызов без значения
66 Записывает в bIsInitialized значение true
68 Записывает в OnTickHandle значение FTSTicker::GetCoreTicker().AddTicker(FTickerDelegate::CreateSP(this, &ThisClass::Tick), 0.0f)
70 Вызывает InsightsModule.OnRegisterMajorTabExtension(SpatialProfilerTabId).AddRaw(this, &ThisClass::RegisterExtenderControlPanels)
72 Если (TSharedPtr<::Insights::IInsightsManager> InsightsManager = InsightsModule.GetInsightsManager())
74   Вызывает InsightsManager->GetSessionChangedEvent().AddSP(this, &ThisClass::InsightsSessionChangedHandler)
76 Вызывает InsightsSessionChangedHandler()
```

<a id="sym-977137"></a>

## UE::Insights::SpatialProfiler::FSpatialProfilerManager::Shutdown

Source/Developer/TraceInsights/Private/Insights/SpatialProfiler/SpatialProfilerManager.cpp, строка 81 · function

```
void UE::Insights::SpatialProfiler::FSpatialProfilerManager::Shutdown()
```

AST · строки 81–102

```
83 Если (!ensure(bIsInitialized))
85   Завершает вызов без значения
87 Записывает в bIsInitialized значение false
89 Если (IUnrealInsightsModule* UnrealInsightsModule = FModuleManager::GetModulePtr<IUnrealInsightsModule>("TraceInsights"))
91   Вызывает UnrealInsightsModule->OnRegisterMajorTabExtension(SpatialProfilerTabId).RemoveAll(this)
93   Если (TSharedPtr<::Insights::IInsightsManager> InsightsManager = UnrealInsightsModule->GetInsightsManager())
95     Вызывает InsightsManager->GetSessionChangedEvent().RemoveAll(this)
99 Вызывает FTSTicker::GetCoreTicker().RemoveTicker(OnTickHandle)
101 Вызывает FSpatialProfilerManager::Instance.Reset()
```

<a id="sym-977138"></a>

## UE::Insights::SpatialProfiler::FSpatialProfilerManager::OnWindowClosedEvent

Source/Developer/TraceInsights/Private/Insights/SpatialProfiler/SpatialProfilerManager.cpp, строка 106 · function

```
void UE::Insights::SpatialProfiler::FSpatialProfilerManager::OnWindowClosedEvent()
```

AST · строки 106–116

```
108 Если (TSharedPtr<SSpatialInsightsWindow> Wnd = WeakSpatialInsightsWindow.Pin())
110   Объявляет — TSharedPtr<TimingProfiler::STimingView> TimingView = Wnd->GetTimingView();
111   Если (TimingView)
113     Вызывает TimingView->CloseQuickFindTab()
```

<a id="sym-977139"></a>

## UE::Insights::SpatialProfiler::FSpatialProfilerManager::RegisterMajorTabs

Source/Developer/TraceInsights/Private/Insights/SpatialProfiler/SpatialProfilerManager.cpp, строка 120 · function

```
void UE::Insights::SpatialProfiler::FSpatialProfilerManager::RegisterMajorTabs(IUnrealInsightsModule & InsightsModule)
```

AST · строки 120–142

```
122 Объявляет — const FInsightsMajorTabConfig& Config = InsightsModule.FindMajorTabConfig(SpatialProfilerTabId);
123 Если (!Config.bIsAvailable)
125   Завершает вызов без значения
129 Объявляет — FTabSpawnerEntry& TabSpawnerEntry = FGlobalTabmanager::Get()->RegisterNomadTabSpawner( /* TabId */ SpatialProfilerTabId, /* OnSpawnTab */ FOnSpawnTab::CreateSP(AsShared(), &ThisClass::SpatialInsightsWindow_SpawnTab), /* CanSpawnTab */ FCanSpawnTab::CreateSP(AsShared(), &ThisClass::SpatialInsightsWindow_CanSpawnTab));
133 Вызывает TabSpawnerEntry.SetDisplayName(Config.TabLabel.Get(LOCTEXT("SpatialInsights_TabLabel", "Spatial Insights")))
134 Вызывает TabSpawnerEntry.SetTooltipText(Config.TabTooltip.Get(LOCTEXT("SpatialInsights_TabTooltip", "Open the Spatial Insights tab.")))
136 Объявляет — TSharedRef<FWorkspaceItem> Group = Config.WorkspaceGroup ? Config.WorkspaceGroup.ToSharedRef() : FInsightsManager::Get()->GetInsightsMenuBuilder()->GetInsightsToolsGroup();
141 Вызывает TabSpawnerEntry.SetGroup(Group)
```

<a id="sym-977140"></a>

## UE::Insights::SpatialProfiler::FSpatialProfilerManager::UnregisterMajorTabs

Source/Developer/TraceInsights/Private/Insights/SpatialProfiler/SpatialProfilerManager.cpp, строка 146 · function

```
void UE::Insights::SpatialProfiler::FSpatialProfilerManager::UnregisterMajorTabs()
```

AST · строки 146–149

```
148 Вызывает FGlobalTabmanager::Get()->UnregisterNomadTabSpawner(SpatialProfilerTabId)
```

<a id="sym-977141"></a>

## UE::Insights::SpatialProfiler::FSpatialProfilerManager::InsightsSessionChangedHandler

Source/Developer/TraceInsights/Private/Insights/SpatialProfiler/SpatialProfilerManager.cpp, строка 153 · function

```
void UE::Insights::SpatialProfiler::FSpatialProfilerManager::InsightsSessionChangedHandler()
```

AST · строки 153–178

```
155 Записывает в bIsAvailable значение false
157 Если (IUnrealInsightsModule* UnrealInsightsModule = FModuleManager::GetModulePtr<IUnrealInsightsModule>("TraceInsights"))
159   Если (UnrealInsightsModule->GetAnalysisSession())
161     Вызывает AvailabilityCheck.Enable(1.0)
163   Иначе
165     Вызывает AvailabilityCheck.Disable()
168 Иначе
170   Вызывает AvailabilityCheck.Disable()
173 Объявляет — TSharedPtr<SSpatialInsightsWindow> Wnd = WeakSpatialInsightsWindow.Pin();
174 Если (Wnd.IsValid())
176   Вызывает Wnd->Reset()
```

<a id="sym-977142"></a>

## UE::Insights::SpatialProfiler::FSpatialProfilerManager::SpatialInsightsWindow_CanSpawnTab

Source/Developer/TraceInsights/Private/Insights/SpatialProfiler/SpatialProfilerManager.cpp, строка 182 · function

```
bool UE::Insights::SpatialProfiler::FSpatialProfilerManager::SpatialInsightsWindow_CanSpawnTab(const FSpawnTabArgs & Args) const
```

AST · строки 182–185

```
184 Возвращает bIsAvailable
```

<a id="sym-977143"></a>

## UE::Insights::SpatialProfiler::FSpatialProfilerManager::SpatialInsightsWindow_SpawnTab

Source/Developer/TraceInsights/Private/Insights/SpatialProfiler/SpatialProfilerManager.cpp, строка 189 · function

```
TSharedRef<SDockTab> UE::Insights::SpatialProfiler::FSpatialProfilerManager::SpatialInsightsWindow_SpawnTab(const FSpawnTabArgs & Args)
```

AST · строки 189–197

```
191 Объявляет — const TSharedRef<SDockTab> DockTab = SNew(SDockTab) .TabRole(ETabRole::NomadTab) .OnTabClosed_Raw(this, &ThisClass::SpatialInsightsWindow_TabClosed);
195 Вызывает DockTab->SetContent(SAssignNew(WeakSpatialInsightsWindow, SSpatialInsightsWindow, DockTab, Args.GetOwnerWindow()))
196 Возвращает DockTab
```

<a id="sym-977144"></a>

## UE::Insights::SpatialProfiler::FSpatialProfilerManager::SpatialInsightsWindow_TabClosed

Source/Developer/TraceInsights/Private/Insights/SpatialProfiler/SpatialProfilerManager.cpp, строка 201 · function

```
void UE::Insights::SpatialProfiler::FSpatialProfilerManager::SpatialInsightsWindow_TabClosed(TSharedRef<SDockTab> TabBeingClosed)
```

AST · строки 201–210

```
203 Если (TSharedPtr<SSpatialInsightsWindow> SpatialInsightsWindow = WeakSpatialInsightsWindow.Pin())
205   Вызывает SpatialInsightsWindow->CloseAllOpenTabs()
207 Вызывает WeakSpatialInsightsWindow.Reset()
209 Вызывает TabBeingClosed->SetOnTabClosed({})
```

<a id="sym-977145"></a>

## UE::Insights::SpatialProfiler::FSpatialProfilerManager::Tick

Source/Developer/TraceInsights/Private/Insights/SpatialProfiler/SpatialProfilerManager.cpp, строка 214 · function

```
bool UE::Insights::SpatialProfiler::FSpatialProfilerManager::Tick(float DeltaTime)
```

AST · строки 214–266

```
216 Если (!bIsAvailable && AvailabilityCheck.Tick())
218   Объявляет — const IUnrealInsightsModule& UnrealInsightsModule = FModuleManager::LoadModuleChecked<IUnrealInsightsModule>("TraceInsights");
220   Объявляет — bool bHasSpatialData = false;
222   Объявляет — TSharedPtr<const TraceServices::IAnalysisSession> Session = UnrealInsightsModule.GetAnalysisSession();
223   Если (Session.IsValid())
225     Объявляет — TraceServices::FAnalysisSessionReadScope SessionReadScope(*Session.Get());
227     Если (Session->IsAnalysisComplete())
230       Вызывает AvailabilityCheck.Disable()
234     Если (!bHasSpatialData)
236       Объявляет — TArray<ISpatialPlotViewExtender*> Extenders = IModularFeatures::Get().GetModularFeatureImplementations<ISpatialPlotViewExtender>(SpatialPlotViewExtenderFeatureName);
237       Перебор — for (ISpatialPlotViewExtender* Extender : Extenders)
239         Если (Extender->HasDataForSession(*Session))
241           Записывает в bHasSpatialData значение true
242           Выходит из ближайшего цикла или switch — break;
247   Иначе
250     Вызывает AvailabilityCheck.Disable()
253   Если (bHasSpatialData)
255     Записывает в bIsAvailable значение true
257     Если (FGlobalTabmanager::Get()->HasTabSpawner(SpatialProfilerTabId))
259       Объявляет — constexpr bool bInvokeAsInactive = true;
260       Вызывает FGlobalTabmanager::Get()->TryInvokeTab(SpatialProfilerTabId, bInvokeAsInactive)
265 Возвращает true
```

<a id="sym-977146"></a>

## UE::Insights::SpatialProfiler::FSpatialProfilerManager::RegisterExtenderControlPanels

Source/Developer/TraceInsights/Private/Insights/SpatialProfiler/SpatialProfilerManager.cpp, строка 270 · function

```
void UE::Insights::SpatialProfiler::FSpatialProfilerManager::RegisterExtenderControlPanels(FInsightsMajorTabExtender & InOutExtender)
```

AST · строки 270–327

```
272 Объявляет — TArray<ISpatialPlotViewExtender*> Extenders = IModularFeatures::Get().GetModularFeatureImplementations<ISpatialPlotViewExtender>(SpatialPlotViewExtenderFeatureName);
274 Объявляет — TSet<FName> SeenLayerNames;
275 Перебор — for (ISpatialPlotViewExtender* Extender : Extenders)
277   Объявляет — const FName LayerName = Extender->GetLayerName();
279   Если (SeenLayerNames.Contains(LayerName))
281     Вызывает UE_LOGF(LogSpatialPlotView, Warning, "Duplicate ISpatialPlotViewExtender layer name: %ls. Skipping control panel registration.", *LayerName.ToString())
282     Переходит к следующей итерации — continue;
284   Вызывает SeenLayerNames.Add(LayerName)
286   Если (!Extender->HasControlPanel())
288     Переходит к следующей итерации — continue;
291   Объявляет — const FName TabId = FSpatialInsightsTabs::GetControlPanelTabId(LayerName);
293   Объявляет — FMinorTabConfig& Config = InOutExtender.AddMinorTabConfig();
294   Записывает в Config.TabId значение TabId
295   Записывает в Config.TabLabel значение Extender->GetLayerDisplayName()
296   Записывает в Config.TabIcon значение Extender->GetLayerIcon()
297   Записывает в Config.WorkspaceGroup значение InOutExtender.GetWorkspaceGroup()
298   Записывает в Config.OnSpawnTab значение FOnSpawnTab::CreateLambda([LayerName](const FSpawnTabArgs&) -> TSharedRef<SDockTab> { TSharedPtr<SWidget> ControlPanel; TArray<ISpatialPlotViewExtender*> Extenders = IModularFeatures::Get().GetModularFeatureImplementations<ISpatialPlotViewExtender>(SpatialPlotViewExtenderFeatureName); ISpatialPlotViewExtender** FoundExtender = Extenders.FindByPredicate([&LayerName](ISpatialPlotViewExtender* E) { return E->GetLayerName() == LayerName; }); if (FoundExtender && (*FoundExtender)->HasControlPanel()) { ControlPanel = (*FoundExtender)->CreateControlPanel(); } if (!ControlPanel.IsValid()) { ControlPanel = SNew(STextBlock).Text(LOCTEXT("ControlPanelUnavailable", "Control panel unavailable")); } return SNew(SDockTab) .ShouldAutosize(false) .TabRole(ETabRole::PanelTab) [ ControlPanel.ToSharedRef() ]; })
322   Вызывает InOutExtender.GetLayoutExtender().ExtendStack( FSpatialInsightsTabs::RightPanelExtensionId, ELayoutExtensionPosition::After, FTabManager::FTab(TabId, ETabState::OpenedTab))
```

<a id="sym-977147"></a>

## UE::Insights::SpatialProfiler::FSpatialProfilerManager::RegisterExtenderControlPanels::__anon37b8e4e00102

Source/Developer/TraceInsights/Private/Insights/SpatialProfiler/SpatialProfilerManager.cpp, строка 299 · function

```
TSharedRef<SDockTab> UE::Insights::SpatialProfiler::FSpatialProfilerManager::RegisterExtenderControlPanels::__anon37b8e4e00102(const FSpawnTabArgs&)
```

Лямбда AST · строки 299–320

```
298 Захват лямбды — [LayerName]
300 Объявляет — TSharedPtr<SWidget> ControlPanel;
302 Объявляет — TArray<ISpatialPlotViewExtender*> Extenders = IModularFeatures::Get().GetModularFeatureImplementations<ISpatialPlotViewExtender>(SpatialPlotViewExtenderFeatureName);
303 Объявляет — ISpatialPlotViewExtender** FoundExtender = Extenders.FindByPredicate([&LayerName](ISpatialPlotViewExtender* E) { return E->GetLayerName() == LayerName; });
304 Если (FoundExtender && (*FoundExtender)->HasControlPanel())
306   Записывает в ControlPanel значение (*FoundExtender)->CreateControlPanel()
309 Если (!ControlPanel.IsValid())
311   Записывает в ControlPanel значение SNew(STextBlock).Text(LOCTEXT("ControlPanelUnavailable", "Control panel unavailable"))
314 Возвращает SNew(SDockTab) .ShouldAutosize(false) .TabRole(ETabRole::PanelTab) [ ControlPanel.ToSharedRef() ]
```

<a id="sym-977148"></a>

## UE::Insights::SpatialProfiler::FSpatialProfilerManager::RegisterExtenderControlPanels::__anon37b8e4e00102::__anon37b8e4e00202

Source/Developer/TraceInsights/Private/Insights/SpatialProfiler/SpatialProfilerManager.cpp, строка 303 · function

```
UE::Insights::SpatialProfiler::FSpatialProfilerManager::RegisterExtenderControlPanels::__anon37b8e4e00102::__anon37b8e4e00202(ISpatialPlotViewExtender* E)
```

Лямбда AST · строки 303–303

```
303 Захват лямбды — [&LayerName]
303 Возвращает E->GetLayerName() == LayerName
```

<a id="sym-977149"></a>

## UE::Insights::SpatialProfiler::FSpatialProfilerManager::FSpatialProfilerManager

Source/Developer/TraceInsights/Private/Insights/SpatialProfiler/SpatialProfilerManager.h, строка 22 · prototype

```
UE::Insights::SpatialProfiler::FSpatialProfilerManager::FSpatialProfilerManager()
```

Явное объявление · строки 22–22

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-977150"></a>

## UE::Insights::SpatialProfiler::FSpatialProfilerManager::~FSpatialProfilerManager

Source/Developer/TraceInsights/Private/Insights/SpatialProfiler/SpatialProfilerManager.h, строка 23 · prototype

```
UE::Insights::SpatialProfiler::FSpatialProfilerManager::~FSpatialProfilerManager()
```

[Разбор связанной реализации](symbols-0978.md#sym-977135)

<a id="sym-977151"></a>

## UE::Insights::SpatialProfiler::FSpatialProfilerManager::CreateInstance

Source/Developer/TraceInsights/Private/Insights/SpatialProfiler/SpatialProfilerManager.h, строка 26 · prototype

```
TSharedPtr<FSpatialProfilerManager> UE::Insights::SpatialProfiler::FSpatialProfilerManager::CreateInstance()
```

[Разбор связанной реализации](symbols-0978.md#sym-977134)

Комментарий исходника

```
Creates an instance of the Spatial Profiler manager.
```

<a id="sym-977152"></a>

## UE::Insights::SpatialProfiler::FSpatialProfilerManager::Get

Source/Developer/TraceInsights/Private/Insights/SpatialProfiler/SpatialProfilerManager.h, строка 29 · prototype

```
TSharedPtr<FSpatialProfilerManager> UE::Insights::SpatialProfiler::FSpatialProfilerManager::Get()
```

[Разбор связанной реализации](symbols-0978.md#sym-977133)

Комментарий исходника

```
@return the global instance of the Spatial Profiler manager.
```

<a id="sym-977153"></a>

## UE::Insights::SpatialProfiler::FSpatialProfilerManager::Initialize

Source/Developer/TraceInsights/Private/Insights/SpatialProfiler/SpatialProfilerManager.h, строка 32 · prototype

```
void UE::Insights::SpatialProfiler::FSpatialProfilerManager::Initialize(IUnrealInsightsModule & InsightsModule)
```

[Разбор связанной реализации](symbols-0978.md#sym-977136)

Комментарий исходника

```
~ Begin IInsightsComponent interface
```

<a id="sym-977154"></a>

## UE::Insights::SpatialProfiler::FSpatialProfilerManager::Shutdown

Source/Developer/TraceInsights/Private/Insights/SpatialProfiler/SpatialProfilerManager.h, строка 33 · prototype

```
void UE::Insights::SpatialProfiler::FSpatialProfilerManager::Shutdown()
```

[Разбор связанной реализации](symbols-0978.md#sym-977137)

<a id="sym-977155"></a>

## UE::Insights::SpatialProfiler::FSpatialProfilerManager::RegisterMajorTabs

Source/Developer/TraceInsights/Private/Insights/SpatialProfiler/SpatialProfilerManager.h, строка 34 · prototype

```
void UE::Insights::SpatialProfiler::FSpatialProfilerManager::RegisterMajorTabs(IUnrealInsightsModule & InsightsModule)
```

[Разбор связанной реализации](symbols-0978.md#sym-977139)

<a id="sym-977156"></a>

## UE::Insights::SpatialProfiler::FSpatialProfilerManager::UnregisterMajorTabs

Source/Developer/TraceInsights/Private/Insights/SpatialProfiler/SpatialProfilerManager.h, строка 35 · prototype

```
void UE::Insights::SpatialProfiler::FSpatialProfilerManager::UnregisterMajorTabs()
```

[Разбор связанной реализации](symbols-0978.md#sym-977140)

<a id="sym-977157"></a>

## UE::Insights::SpatialProfiler::FSpatialProfilerManager::OnWindowClosedEvent

Source/Developer/TraceInsights/Private/Insights/SpatialProfiler/SpatialProfilerManager.h, строка 36 · prototype

```
void UE::Insights::SpatialProfiler::FSpatialProfilerManager::OnWindowClosedEvent()
```

[Разбор связанной реализации](symbols-0978.md#sym-977138)

<a id="sym-977158"></a>

## UE::Insights::SpatialProfiler::FSpatialProfilerManager::InsightsSessionChangedHandler

Source/Developer/TraceInsights/Private/Insights/SpatialProfiler/SpatialProfilerManager.h, строка 41 · prototype

```
void UE::Insights::SpatialProfiler::FSpatialProfilerManager::InsightsSessionChangedHandler()
```

[Разбор связанной реализации](symbols-0978.md#sym-977141)

<a id="sym-977159"></a>

## UE::Insights::SpatialProfiler::FSpatialProfilerManager::RegisterExtenderControlPanels

Source/Developer/TraceInsights/Private/Insights/SpatialProfiler/SpatialProfilerManager.h, строка 42 · prototype

```
void UE::Insights::SpatialProfiler::FSpatialProfilerManager::RegisterExtenderControlPanels(FInsightsMajorTabExtender & InOutExtender)
```

[Разбор связанной реализации](symbols-0978.md#sym-977146)

<a id="sym-977160"></a>

## UE::Insights::SpatialProfiler::FSpatialProfilerManager::SpatialInsightsWindow_CanSpawnTab

Source/Developer/TraceInsights/Private/Insights/SpatialProfiler/SpatialProfilerManager.h, строка 44 · prototype

```
bool UE::Insights::SpatialProfiler::FSpatialProfilerManager::SpatialInsightsWindow_CanSpawnTab(const FSpawnTabArgs & Args) const
```

[Разбор связанной реализации](symbols-0978.md#sym-977142)

<a id="sym-977161"></a>

## UE::Insights::SpatialProfiler::FSpatialProfilerManager::SpatialInsightsWindow_SpawnTab

Source/Developer/TraceInsights/Private/Insights/SpatialProfiler/SpatialProfilerManager.h, строка 45 · prototype

```
TSharedRef<SDockTab> UE::Insights::SpatialProfiler::FSpatialProfilerManager::SpatialInsightsWindow_SpawnTab(const FSpawnTabArgs & Args)
```

[Разбор связанной реализации](symbols-0978.md#sym-977143)

<a id="sym-977162"></a>

## UE::Insights::SpatialProfiler::FSpatialProfilerManager::SpatialInsightsWindow_TabClosed

Source/Developer/TraceInsights/Private/Insights/SpatialProfiler/SpatialProfilerManager.h, строка 46 · prototype

```
void UE::Insights::SpatialProfiler::FSpatialProfilerManager::SpatialInsightsWindow_TabClosed(TSharedRef<SDockTab> TabBeingClosed)
```

[Разбор связанной реализации](symbols-0978.md#sym-977144)

<a id="sym-977163"></a>

## UE::Insights::SpatialProfiler::FSpatialProfilerManager::Tick

Source/Developer/TraceInsights/Private/Insights/SpatialProfiler/SpatialProfilerManager.h, строка 48 · prototype

```
bool UE::Insights::SpatialProfiler::FSpatialProfilerManager::Tick(float DeltaTime)
```

[Разбор связанной реализации](symbols-0978.md#sym-977145)

<a id="sym-977164"></a>

## UE::Insights::SpatialProfiler::SLATE_IMPLEMENT_WIDGET

Source/Developer/TraceInsights/Private/Insights/SpatialProfiler/Widgets/SSpatialInsightsWindow.cpp, строка 40 · function

```
UE::Insights::SpatialProfiler::SLATE_IMPLEMENT_WIDGET(SSpatialInsightsWindow)
```

Границы Ctags · строки 40–47

```
45 Пустое тело функции.
```

<a id="sym-977165"></a>

## UE::Insights::SpatialProfiler::SSpatialInsightsWindow::SSpatialInsightsWindow

Source/Developer/TraceInsights/Private/Insights/SpatialProfiler/Widgets/SSpatialInsightsWindow.cpp, строка 51 · function

```
UE::Insights::SpatialProfiler::SSpatialInsightsWindow::SSpatialInsightsWindow()
```

AST · строки 51–54

```
52 Инициализирует — : SMajorTabWindow(SpatialProfilerTabId)
53 Пустое тело функции.
```

<a id="sym-977166"></a>

## UE::Insights::SpatialProfiler::SSpatialInsightsWindow::~SSpatialInsightsWindow

Source/Developer/TraceInsights/Private/Insights/SpatialProfiler/Widgets/SSpatialInsightsWindow.cpp, строка 58 · function

```
UE::Insights::SpatialProfiler::SSpatialInsightsWindow::~SSpatialInsightsWindow()
```

AST · строки 58–64

```
60 Вызывает CloseAllOpenTabs()
62 Вызывает check(!SpatialPlotView)
63 Вызывает check(!TimingView)
```

<a id="sym-977167"></a>

## UE::Insights::SpatialProfiler::SSpatialInsightsWindow::GetAnalyticsEventName

Source/Developer/TraceInsights/Private/Insights/SpatialProfiler/Widgets/SSpatialInsightsWindow.cpp, строка 68 · function

```
const TCHAR * UE::Insights::SpatialProfiler::SSpatialInsightsWindow::GetAnalyticsEventName() const
```

Возвращает результат TEXT с аргументами "Insights.Usage.SpatialInsights". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 68–71

```
70 Возвращает TEXT("Insights.Usage.SpatialInsights")
```

<a id="sym-977168"></a>

## UE::Insights::SpatialProfiler::SSpatialInsightsWindow::Reset

Source/Developer/TraceInsights/Private/Insights/SpatialProfiler/Widgets/SSpatialInsightsWindow.cpp, строка 75 · function

```
void UE::Insights::SpatialProfiler::SSpatialInsightsWindow::Reset()
```

AST · строки 75–88

```
77 Если (SpatialPlotView)
79   Вызывает SpatialPlotView->Reset()
82 Если (TimingView)
85   Вызывает TimingView->Reset()
86   Вызывает TimingView->SetTimeMarker(0.0)
```

<a id="sym-977169"></a>

## UE::Insights::SpatialProfiler::SSpatialInsightsWindow::Construct

Source/Developer/TraceInsights/Private/Insights/SpatialProfiler/Widgets/SSpatialInsightsWindow.cpp, строка 92 · function

```
void UE::Insights::SpatialProfiler::SSpatialInsightsWindow::Construct(const FArguments & InArgs,const TSharedRef<SDockTab> & ConstructUnderMajorTab,const TSharedPtr<SWindow> & ConstructUnderWindow)
```

AST · строки 92–96

```
94 Объявляет — Super::FArguments Args;
95 Вызывает Super::Construct(Args, ConstructUnderMajorTab, ConstructUnderWindow)
```

<a id="sym-977170"></a>

## UE::Insights::SpatialProfiler::SSpatialInsightsWindow::RegisterTabSpawners

Source/Developer/TraceInsights/Private/Insights/SpatialProfiler/Widgets/SSpatialInsightsWindow.cpp, строка 100 · function

```
void UE::Insights::SpatialProfiler::SSpatialInsightsWindow::RegisterTabSpawners()
```

AST · строки 100–131

```
102 Вызывает check(GetTabManager().IsValid())
103 Объявляет — FTabManager* TabManagerPtr = GetTabManager().Get();
104 Вызывает check(GetWorkspaceMenuGroup().IsValid())
105 Объявляет — const TSharedRef<FWorkspaceItem> Group = GetWorkspaceMenuGroup().ToSharedRef();
107 Объявляет — IUnrealInsightsModule& InsightsModule = FModuleManager::LoadModuleChecked<IUnrealInsightsModule>("TraceInsights");
108 Объявляет — const FInsightsMajorTabConfig& Config = InsightsModule.FindMajorTabConfig(SpatialProfilerTabId);
110 Если (Config.ShouldRegisterMinorTab(FSpatialInsightsTabs::TimingViewID))
112   Объявляет — FTabSpawnerEntry& TabSpawnerEntry = TabManagerPtr->RegisterTabSpawner( /* TabId */ FSpatialInsightsTabs::TimingViewID, /* OnSpawnTab */ FOnSpawnTab::CreateRaw(this, &SSpatialInsightsWindow::SpawnTab_TimingView));
115   Вызывает TabSpawnerEntry.SetDisplayName(LOCTEXT("TimingViewTabTitle", "Timing View"))
116   Вызывает TabSpawnerEntry.SetIcon(FSlateIcon(FInsightsStyle::GetStyleSetName(), "Icons.TimingView"))
117   Вызывает TabSpawnerEntry.SetTooltipText(LOCTEXT("TimingViewTabToolTip", "Opens the Timing View."))
118   Вызывает TabSpawnerEntry.SetGroup(Group)
121 Если (Config.ShouldRegisterMinorTab(FSpatialInsightsTabs::SpatialPlotViewID))
123   Объявляет — FTabSpawnerEntry& TabSpawnerEntry = TabManagerPtr->RegisterTabSpawner( /* TabId */ FSpatialInsightsTabs::SpatialPlotViewID, /* OnSpawnTab */ FOnSpawnTab::CreateRaw(this, &SSpatialInsightsWindow::SpawnTab_SpatialPlotView));
126   Вызывает TabSpawnerEntry.SetDisplayName(LOCTEXT("SpatialPlotViewTabTitle", "Plot View"))
127   Вызывает TabSpawnerEntry.SetIcon(FSlateIcon(FInsightsStyle::GetStyleSetName(), "Icons.SpatialPlotView"))
128   Вызывает TabSpawnerEntry.SetTooltipText(LOCTEXT("SpatialPlotViewTabToolTip", "Opens the Plot View."))
129   Вызывает TabSpawnerEntry.SetGroup(Group)
```

<a id="sym-977171"></a>

## UE::Insights::SpatialProfiler::SSpatialInsightsWindow::CreateDefaultTabLayout

Source/Developer/TraceInsights/Private/Insights/SpatialProfiler/Widgets/SSpatialInsightsWindow.cpp, строка 136 · function

```
BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION TSharedRef<FTabManager::FLayout> UE::Insights::SpatialProfiler::SSpatialInsightsWindow::CreateDefaultTabLayout() const
```

AST · строки 136–170

```
138 Возвращает FTabManager::NewLayout("SpatialInsightsLayout_v1.4") ->AddArea ( FTabManager::NewPrimaryArea() ->SetOrientation(Orient_Horizontal) ->Split ( FTabManager::NewSplitter() ->SetOrientation(Orient_Vertical) ->SetSizeCoefficient(0.75f) ->Split ( FTabManager::NewStack() ->SetSizeCoefficient(0.7f) ->AddTab(FSpatialInsightsTabs::SpatialPlotViewID, ETabState::OpenedTab) ->SetHideTabWell(true) ) ->Split ( FTabManager::NewStack() ->SetSizeCoefficient(0.3f) ->AddTab(FSpatialInsightsTabs::TimingViewID, ETabState::OpenedTab) ->SetHideTabWell(true) ) ) ->Split ( FTabManager::NewStack() ->SetSizeCoefficient(0.25f) ->SetExtensionId(FSpatialInsightsTabs::RightPanelExtensionId) ) )
```

<a id="sym-977172"></a>

## UE::Insights::SpatialProfiler::SSpatialInsightsWindow::CreateToolbar

Source/Developer/TraceInsights/Private/Insights/SpatialProfiler/Widgets/SSpatialInsightsWindow.cpp, строка 176 · function

```
END_SLATE_FUNCTION_BUILD_OPTIMIZATION TSharedRef<SWidget> UE::Insights::SpatialProfiler::SSpatialInsightsWindow::CreateToolbar(TSharedPtr<FExtender> Extender)
```

AST · строки 176–188

```
178 Вызывает RegisterToolBarMenus()
180 Объявляет — FToolMenuContext MenuContext(nullptr, Extender);
184 Объявляет — UToolMenuWidgetCollectionContext* WidgetCollection = UToolMenuWidgetCollectionContext::Get(MenuContext);
185 Вызывает WidgetCollection->AddWidget(SharedThis(this))
187 Возвращает UToolMenus::Get()->GenerateWidget(Private::MainToolbarName, MenuContext)
```

<a id="sym-977173"></a>

## UE::Insights::SpatialProfiler::SSpatialInsightsWindow::RegisterToolBarMenus

Source/Developer/TraceInsights/Private/Insights/SpatialProfiler/Widgets/SSpatialInsightsWindow.cpp, строка 192 · function

```
void UE::Insights::SpatialProfiler::SSpatialInsightsWindow::RegisterToolBarMenus()
```

AST · строки 192–284

```
194 Объявляет — UToolMenus* ToolMenus = UToolMenus::Get();
195 Если (!ToolMenus || ToolMenus->IsMenuRegistered(Private::MainToolbarName))
197   Завершает вызов без значения
200 Объявляет — FToolMenuOwnerScoped OwnerScoped(UE_MODULE_NAME);
201 Объявляет — UToolMenu* MainToolbar = UToolMenus::Get()->RegisterMenu(Private::MainToolbarName, NAME_None, EMultiBoxType::SlimHorizontalToolBar);
203 Объявляет — FToolMenuSection& Section = MainToolbar->AddSection("ExtenderToggles");
205 Вызывает Section.AddDynamicEntry("ExtenderToggleEntries", FNewToolMenuSectionDelegate::CreateLambda([](FToolMenuSection& InSection) { UToolMenuWidgetCollectionContext* WidgetCollection = InSection.FindContext<UToolMenuWidgetCollectionContext>(); TSharedPtr<SSpatialInsightsWindow> Window = WidgetCollection ? WidgetCollection->FindWidget<SSpatialInsightsWindow>() : nullptr; if (!Window) { return; } TWeakPtr<SSpatialInsightsWindow> WeakWindow = Window; TArray<ISpatialPlotViewExtender*> Extenders = IModularFeatures::Get().GetModularFeatureImplementations<ISpatialPlotViewExtender>(SpatialPlotViewExtenderFeatureName); TSet<FName> SeenLayerNames; for (ISpatialPlotViewExtender* Extender : Extenders) { const FName LayerName = Extender->GetLayerName(); const FText DisplayName = Extender->GetLayerDisplayName(); const FSlateIcon LayerIcon = Extender->GetLayerIcon(); const bool bHasControlPanel = Extender->HasControlPanel(); if (SeenLayerNames.Contains(LayerName)) { UE_LOGF(LogSpatialPlotView, Warning, "Duplicate ISpatialPlotViewExtender layer name: %ls. Skipping toolbar entry.", *LayerName.ToString()); continue; } SeenLayerNames.Add(LayerName); InSection.AddEntry(FToolMenuEntry::InitMenuEntry( LayerName, DisplayName, FText::Format(LOCTEXT("ToggleExtenderTooltip", "Show/Hide {0} layer"), DisplayName), LayerIcon, FToolUIAction( FToolMenuExecuteAction::CreateLambda([WeakWindow, LayerName, bHasControlPanel](const FToolMenuContext&) { TSharedPtr<SSpatialInsightsWindow> Wnd = WeakWindow.Pin(); TSharedPtr<SSpatialPlotView> PlotView = Wnd ? Wnd->GetSpatialPlotView() : nullptr; if (!PlotView) { return; } const bool bNowVisible = !PlotView->IsExtenderVisible(LayerName); PlotView->SetExtenderVisible(LayerName, bNowVisible); if (!bHasControlPanel) { return; } TSharedPtr<FTabManager> TabMgr = Wnd->GetTabManager(); if (!TabMgr) { return; } const FName ControlPanelTabId = FSpatialInsightsTabs::GetControlPanelTabId(LayerName); if (bNowVisible) { TabMgr->TryInvokeTab(ControlPanelTabId); } else if (TSharedPtr<SDockTab> Tab = TabMgr->FindExistingLiveTab(ControlPanelTabId)) { Tab->RequestCloseTab(); } }), FToolMenuCanExecuteAction(), FToolMenuGetActionCheckState::CreateLambda([WeakWindow, LayerName](const FToolMenuContext&) -> ECheckBoxState { TSharedPtr<SSpatialInsightsWindow> Wnd = WeakWindow.Pin(); TSharedPtr<SSpatialPlotView> PlotView = Wnd ? Wnd->GetSpatialPlotView() : nullptr; return (PlotView && PlotView->IsExtenderVisible(LayerName)) ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; }) ), EUserInterfaceActionType::ToggleButton )); } }))
```

<a id="sym-977174"></a>

## UE::Insights::SpatialProfiler::SSpatialInsightsWindow::RegisterToolBarMenus::__anone454e5bc0102

Source/Developer/TraceInsights/Private/Insights/SpatialProfiler/Widgets/SSpatialInsightsWindow.cpp, строка 206 · function

```
UE::Insights::SpatialProfiler::SSpatialInsightsWindow::RegisterToolBarMenus::__anone454e5bc0102(FToolMenuSection& InSection)
```

Лямбда AST · строки 206–283

```
205 Захват лямбды — []
207 Объявляет — UToolMenuWidgetCollectionContext* WidgetCollection = InSection.FindContext<UToolMenuWidgetCollectionContext>();
208 Объявляет — TSharedPtr<SSpatialInsightsWindow> Window = WidgetCollection ? WidgetCollection->FindWidget<SSpatialInsightsWindow>() : nullptr;
209 Если (!Window)
211   Завершает вызов без значения
214 Объявляет — TWeakPtr<SSpatialInsightsWindow> WeakWindow = Window;
216 Объявляет — TArray<ISpatialPlotViewExtender*> Extenders = IModularFeatures::Get().GetModularFeatureImplementations<ISpatialPlotViewExtender>(SpatialPlotViewExtenderFeatureName);
218 Объявляет — TSet<FName> SeenLayerNames;
219 Перебор — for (ISpatialPlotViewExtender* Extender : Extenders)
221   Объявляет — const FName LayerName = Extender->GetLayerName();
222   Объявляет — const FText DisplayName = Extender->GetLayerDisplayName();
223   Объявляет — const FSlateIcon LayerIcon = Extender->GetLayerIcon();
224   Объявляет — const bool bHasControlPanel = Extender->HasControlPanel();
226   Если (SeenLayerNames.Contains(LayerName))
228     Вызывает UE_LOGF(LogSpatialPlotView, Warning, "Duplicate ISpatialPlotViewExtender layer name: %ls. Skipping toolbar entry.", *LayerName.ToString())
229     Переходит к следующей итерации — continue;
231   Вызывает SeenLayerNames.Add(LayerName)
233   Вызывает InSection.AddEntry(FToolMenuEntry::InitMenuEntry( LayerName, DisplayName, FText::Format(LOCTEXT("ToggleExtenderTooltip", "Show/Hide {0} layer"), DisplayName), LayerIcon, FToolUIAction( FToolMenuExecuteAction::CreateLambda([WeakWindow, LayerName, bHasControlPanel](const FToolMenuContext&) { TSharedPtr<SSpatialInsightsWindow> Wnd = WeakWindow.Pin(); TSharedPtr<SSpatialPlotView> PlotView = Wnd ? Wnd->GetSpatialPlotView() : nullptr; if (!PlotView) { return; } const bool bNowVisible = !PlotView->IsExtenderVisible(LayerName); PlotView->SetExtenderVisible(LayerName, bNowVisible); if (!bHasControlPanel) { return; } TSharedPtr<FTabManager> TabMgr = Wnd->GetTabManager(); if (!TabMgr) { return; } const FName ControlPanelTabId = FSpatialInsightsTabs::GetControlPanelTabId(LayerName); if (bNowVisible) { TabMgr->TryInvokeTab(ControlPanelTabId); } else if (TSharedPtr<SDockTab> Tab = TabMgr->FindExistingLiveTab(ControlPanelTabId)) { Tab->RequestCloseTab(); } }), FToolMenuCanExecuteAction(), FToolMenuGetActionCheckState::CreateLambda([WeakWindow, LayerName](const FToolMenuContext&) -> ECheckBoxState { TSharedPtr<SSpatialInsightsWindow> Wnd = WeakWindow.Pin(); TSharedPtr<SSpatialPlotView> PlotView = Wnd ? Wnd->GetSpatialPlotView() : nullptr; return (PlotView && PlotView->IsExtenderVisible(LayerName)) ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; }) ), EUserInterfaceActionType::ToggleButton ))
```

<a id="sym-977175"></a>

## UE::Insights::SpatialProfiler::SSpatialInsightsWindow::RegisterToolBarMenus::__anone454e5bc0102::__anone454e5bc0202

Source/Developer/TraceInsights/Private/Insights/SpatialProfiler/Widgets/SSpatialInsightsWindow.cpp, строка 240 · function

```
UE::Insights::SpatialProfiler::SSpatialInsightsWindow::RegisterToolBarMenus::__anone454e5bc0102::__anone454e5bc0202(const FToolMenuContext&)
```

Лямбда AST · строки 240–271

```
239 Захват лямбды — [WeakWindow, LayerName, bHasControlPanel]
241 Объявляет — TSharedPtr<SSpatialInsightsWindow> Wnd = WeakWindow.Pin();
242 Объявляет — TSharedPtr<SSpatialPlotView> PlotView = Wnd ? Wnd->GetSpatialPlotView() : nullptr;
243 Если (!PlotView)
245   Завершает вызов без значения
248 Объявляет — const bool bNowVisible = !PlotView->IsExtenderVisible(LayerName);
249 Вызывает PlotView->SetExtenderVisible(LayerName, bNowVisible)
251 Если (!bHasControlPanel)
253   Завершает вызов без значения
256 Объявляет — TSharedPtr<FTabManager> TabMgr = Wnd->GetTabManager();
257 Если (!TabMgr)
259   Завершает вызов без значения
262 Объявляет — const FName ControlPanelTabId = FSpatialInsightsTabs::GetControlPanelTabId(LayerName);
263 Если (bNowVisible)
265   Вызывает TabMgr->TryInvokeTab(ControlPanelTabId)
267 Иначе
267   Если (TSharedPtr<SDockTab> Tab = TabMgr->FindExistingLiveTab(ControlPanelTabId))
269     Вызывает Tab->RequestCloseTab()
```

<a id="sym-977176"></a>

## UE::Insights::SpatialProfiler::SSpatialInsightsWindow::RegisterToolBarMenus::__anone454e5bc0102::__anone454e5bc0302

Source/Developer/TraceInsights/Private/Insights/SpatialProfiler/Widgets/SSpatialInsightsWindow.cpp, строка 274 · function

```
ECheckBoxState UE::Insights::SpatialProfiler::SSpatialInsightsWindow::RegisterToolBarMenus::__anone454e5bc0102::__anone454e5bc0302(const FToolMenuContext&)
```

Лямбда AST · строки 274–278

```
273 Захват лямбды — [WeakWindow, LayerName]
275 Объявляет — TSharedPtr<SSpatialInsightsWindow> Wnd = WeakWindow.Pin();
276 Объявляет — TSharedPtr<SSpatialPlotView> PlotView = Wnd ? Wnd->GetSpatialPlotView() : nullptr;
277 Возвращает (PlotView && PlotView->IsExtenderVisible(LayerName)) ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-977177"></a>

## UE::Insights::SpatialProfiler::SSpatialInsightsWindow::SpawnTab_TimingView

Source/Developer/TraceInsights/Private/Insights/SpatialProfiler/Widgets/SSpatialInsightsWindow.cpp, строка 289 · function

```
BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION TSharedRef<SDockTab> UE::Insights::SpatialProfiler::SSpatialInsightsWindow::SpawnTab_TimingView(const FSpawnTabArgs & Args)
```

AST · строки 289–306

```
291 Объявляет — const TSharedRef<SDockTab> DockTab = SNew(SDockTab) .ShouldAutosize(false) .TabRole(ETabRole::PanelTab) .OnTabClosed_Raw(this, &ThisClass::OnTimingViewTabClosed) [ SAssignNew(TimingView, TimingProfiler::STimingView, SpatialProfilerTabId) ];
300 Вызывает TimingView->Reset(true)
301 Вызывает TimingView->SetTimeMarker(0.0)
303 Вызывает AddOpenTab(DockTab)
305 Возвращает DockTab
```

<a id="sym-977178"></a>

## UE::Insights::SpatialProfiler::SSpatialInsightsWindow::OnTimingViewTabClosed

Source/Developer/TraceInsights/Private/Insights/SpatialProfiler/Widgets/SSpatialInsightsWindow.cpp, строка 311 · function

```
END_SLATE_FUNCTION_BUILD_OPTIMIZATION void UE::Insights::SpatialProfiler::SSpatialInsightsWindow::OnTimingViewTabClosed(TSharedRef<SDockTab> TabBeingClosed)
```

AST · строки 311–316

```
313 Записывает в TimingView значение nullptr
315 Вызывает RemoveOpenTab(TabBeingClosed)
```

<a id="sym-977179"></a>

## UE::Insights::SpatialProfiler::SSpatialInsightsWindow::SpawnTab_SpatialPlotView

Source/Developer/TraceInsights/Private/Insights/SpatialProfiler/Widgets/SSpatialInsightsWindow.cpp, строка 321 · function

```
BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION TSharedRef<SDockTab> UE::Insights::SpatialProfiler::SSpatialInsightsWindow::SpawnTab_SpatialPlotView(const FSpawnTabArgs & Args)
```

AST · строки 321–337

```
323 Объявляет — const TSharedRef<SDockTab> DockTab = SNew(SDockTab) .ShouldAutosize(false) .TabRole(ETabRole::PanelTab) .OnTabClosed_Raw(this, &ThisClass::OnSpatialPlotViewTabClosed) [ SAssignNew(SpatialPlotView, SSpatialPlotView) .CurrentTraceTime_Lambda([this]() { return TimingView.IsValid() ? TimingView->GetTimeMarker() : 0.0; }) ];
332 Вызывает SpatialPlotView->Reset(true)
334 Вызывает AddOpenTab(DockTab)
336 Возвращает DockTab
```

<a id="sym-977180"></a>

## UE::Insights::SpatialProfiler::SSpatialInsightsWindow::SpawnTab_SpatialPlotView::__anone454e5bc0402

Source/Developer/TraceInsights/Private/Insights/SpatialProfiler/Widgets/SSpatialInsightsWindow.cpp, строка 329 · function

```
UE::Insights::SpatialProfiler::SSpatialInsightsWindow::SpawnTab_SpatialPlotView::__anone454e5bc0402()
```

Лямбда AST · строки 329–329

```
329 Захват лямбды — [this]
329 Возвращает TimingView.IsValid() ? TimingView->GetTimeMarker() : 0.0
```

<a id="sym-977181"></a>

## UE::Insights::SpatialProfiler::SSpatialInsightsWindow::OnSpatialPlotViewTabClosed

Source/Developer/TraceInsights/Private/Insights/SpatialProfiler/Widgets/SSpatialInsightsWindow.cpp, строка 342 · function

```
END_SLATE_FUNCTION_BUILD_OPTIMIZATION void UE::Insights::SpatialProfiler::SSpatialInsightsWindow::OnSpatialPlotViewTabClosed(TSharedRef<SDockTab> TabBeingClosed)
```

AST · строки 342–347

```
344 Записывает в SpatialPlotView значение nullptr
346 Вызывает RemoveOpenTab(TabBeingClosed)
```

<a id="sym-977182"></a>

## UE::Insights::SpatialProfiler::FSpatialInsightsTabs::GetControlPanelTabId

Source/Developer/TraceInsights/Private/Insights/SpatialProfiler/Widgets/SSpatialInsightsWindow.h, строка 40 · function

```
FName UE::Insights::SpatialProfiler::FSpatialInsightsTabs::GetControlPanelTabId(FName InLayerName)
```

AST · строки 40–43

```
42 Возвращает FName(*(FString(TEXT("SpatialExtenderPanel_")) + InLayerName.ToString()))
```

<a id="sym-977183"></a>

## UE::Insights::SpatialProfiler::SSpatialInsightsWindow::SSpatialInsightsWindow

Source/Developer/TraceInsights/Private/Insights/SpatialProfiler/Widgets/SSpatialInsightsWindow.h, строка 59 · prototype

```
UE::Insights::SpatialProfiler::SSpatialInsightsWindow::SSpatialInsightsWindow()
```

[Разбор связанной реализации](symbols-0978.md#sym-977165)

<a id="sym-977184"></a>

## UE::Insights::SpatialProfiler::SSpatialInsightsWindow::SLATE_BEGIN_ARGS

Source/Developer/TraceInsights/Private/Insights/SpatialProfiler/Widgets/SSpatialInsightsWindow.h, строка 62 · function

```
UE::Insights::SpatialProfiler::SSpatialInsightsWindow::SLATE_BEGIN_ARGS(SSpatialInsightsWindow)
```

AST · строки 62–62

```
62 Пустое тело функции.
```

<a id="sym-977185"></a>

## UE::Insights::SpatialProfiler::SSpatialInsightsWindow::SLATE_END_ARGS

Source/Developer/TraceInsights/Private/Insights/SpatialProfiler/Widgets/SSpatialInsightsWindow.h, строка 63 · prototype

```
UE::Insights::SpatialProfiler::SSpatialInsightsWindow::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-977186"></a>

## UE::Insights::SpatialProfiler::SSpatialInsightsWindow::Reset

Source/Developer/TraceInsights/Private/Insights/SpatialProfiler/Widgets/SSpatialInsightsWindow.h, строка 71 · prototype

```
void UE::Insights::SpatialProfiler::SSpatialInsightsWindow::Reset()
```

[Разбор связанной реализации](symbols-0978.md#sym-977168)

Комментарий исходника

```
~ Begin SMajorTabWindow interface
```

<a id="sym-977187"></a>

## UE::Insights::SpatialProfiler::SSpatialInsightsWindow::GetAnalyticsEventName

Source/Developer/TraceInsights/Private/Insights/SpatialProfiler/Widgets/SSpatialInsightsWindow.h, строка 77 · prototype

```
const TCHAR * UE::Insights::SpatialProfiler::SSpatialInsightsWindow::GetAnalyticsEventName() const
```

[Разбор связанной реализации](symbols-0978.md#sym-977167)

Комментарий исходника

```
~ Begin SMajorTabWindow interface
```

<a id="sym-977188"></a>

## UE::Insights::SpatialProfiler::SSpatialInsightsWindow::RegisterTabSpawners

Source/Developer/TraceInsights/Private/Insights/SpatialProfiler/Widgets/SSpatialInsightsWindow.h, строка 78 · prototype

```
void UE::Insights::SpatialProfiler::SSpatialInsightsWindow::RegisterTabSpawners()
```

[Разбор связанной реализации](symbols-0978.md#sym-977170)

<a id="sym-977189"></a>

## UE::Insights::SpatialProfiler::SSpatialInsightsWindow::CreateDefaultTabLayout

Source/Developer/TraceInsights/Private/Insights/SpatialProfiler/Widgets/SSpatialInsightsWindow.h, строка 79 · prototype

```
TSharedRef<FTabManager::FLayout> UE::Insights::SpatialProfiler::SSpatialInsightsWindow::CreateDefaultTabLayout() const
```

Реализация для этой записи пока не установлена.

<a id="sym-977190"></a>

## UE::Insights::SpatialProfiler::SSpatialInsightsWindow::CreateToolbar

Source/Developer/TraceInsights/Private/Insights/SpatialProfiler/Widgets/SSpatialInsightsWindow.h, строка 80 · prototype

```
TSharedRef<SWidget> UE::Insights::SpatialProfiler::SSpatialInsightsWindow::CreateToolbar(TSharedPtr<FExtender> Extender)
```

Реализация для этой записи пока не установлена.

<a id="sym-977191"></a>

## UE::Insights::SpatialProfiler::SSpatialInsightsWindow::RegisterToolBarMenus

Source/Developer/TraceInsights/Private/Insights/SpatialProfiler/Widgets/SSpatialInsightsWindow.h, строка 85 · prototype

```
void UE::Insights::SpatialProfiler::SSpatialInsightsWindow::RegisterToolBarMenus()
```

[Разбор связанной реализации](symbols-0978.md#sym-977173)

<a id="sym-977192"></a>

## UE::Insights::SpatialProfiler::SSpatialInsightsWindow::SpawnTab_TimingView

Source/Developer/TraceInsights/Private/Insights/SpatialProfiler/Widgets/SSpatialInsightsWindow.h, строка 87 · prototype

```
TSharedRef<SDockTab> UE::Insights::SpatialProfiler::SSpatialInsightsWindow::SpawnTab_TimingView(const FSpawnTabArgs & Args)
```

Реализация для этой записи пока не установлена.

<a id="sym-977193"></a>

## UE::Insights::SpatialProfiler::SSpatialInsightsWindow::OnTimingViewTabClosed

Source/Developer/TraceInsights/Private/Insights/SpatialProfiler/Widgets/SSpatialInsightsWindow.h, строка 88 · prototype

```
void UE::Insights::SpatialProfiler::SSpatialInsightsWindow::OnTimingViewTabClosed(TSharedRef<SDockTab> TabBeingClosed)
```

Реализация для этой записи пока не установлена.

<a id="sym-977194"></a>

## UE::Insights::SpatialProfiler::SSpatialInsightsWindow::SpawnTab_SpatialPlotView

Source/Developer/TraceInsights/Private/Insights/SpatialProfiler/Widgets/SSpatialInsightsWindow.h, строка 90 · prototype

```
TSharedRef<SDockTab> UE::Insights::SpatialProfiler::SSpatialInsightsWindow::SpawnTab_SpatialPlotView(const FSpawnTabArgs & Args)
```

Реализация для этой записи пока не установлена.

<a id="sym-977195"></a>

## UE::Insights::SpatialProfiler::SSpatialInsightsWindow::OnSpatialPlotViewTabClosed

Source/Developer/TraceInsights/Private/Insights/SpatialProfiler/Widgets/SSpatialInsightsWindow.h, строка 91 · prototype

```
void UE::Insights::SpatialProfiler::SSpatialInsightsWindow::OnSpatialPlotViewTabClosed(TSharedRef<SDockTab> TabBeingClosed)
```

Реализация для этой записи пока не установлена.

<a id="sym-977196"></a>

## UE::Insights::SpatialProfiler::SSpatialInsightsWindow::GetSpatialPlotView

Source/Developer/TraceInsights/Private/Insights/SpatialProfiler/Widgets/SSpatialInsightsWindow.h, строка 94 · function

```
TSharedPtr<SSpatialPlotView> UE::Insights::SpatialProfiler::SSpatialInsightsWindow::GetSpatialPlotView() const
```

AST · строки 94–94

```
94 Возвращает SpatialPlotView
```

<a id="sym-977197"></a>

## UE::Insights::SpatialProfiler::SSpatialInsightsWindow::GetTimingView

Source/Developer/TraceInsights/Private/Insights/SpatialProfiler/Widgets/SSpatialInsightsWindow.h, строка 95 · function

```
TSharedPtr<TimingProfiler::STimingView> UE::Insights::SpatialProfiler::SSpatialInsightsWindow::GetTimingView() const
```

AST · строки 95–95

```
95 Возвращает TimingView
```

<a id="sym-977198"></a>

## DEFINE_LOG_CATEGORY

Source/Developer/TraceInsights/Private/Insights/SpatialProfiler/Widgets/SSpatialPlotView.cpp, строка 29 · prototype

```
DEFINE_LOG_CATEGORY(LogSpatialPlotView)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-977199"></a>

## UE::Insights::SpatialProfiler::Private::TransformBox2D

Source/Developer/TraceInsights/Private/Insights/SpatialProfiler/Widgets/SSpatialPlotView.cpp, строка 44 · function

```
UE::Math::TBox2<T> UE::Insights::SpatialProfiler::Private::TransformBox2D(const UE::Math::TBox2<T> & Box,const TTransform2<T> & Transform)
```

AST · строки 44–67

```
46 Если (!Box.bIsValid)
48   Возвращает UE::Math::TBox2<T>(ForceInit)
51 Объявляет — UE::Math::TVector2<T> Centre, Extents;
52 Вызывает Box.GetCenterAndExtents(Centre, Extents)
54 Объявляет — const UE::Math::TVector2<T> TransformedCentre = Transform.TransformPoint(Centre);
56 Объявляет — const TMatrix2x2<T>& Matrix = Transform.GetMatrix();
59 Объявляет — T M00, M01, M10, M11;
60 Вызывает Matrix.GetMatrix(M00, M01, M10, M11)
61 Объявляет — const UE::Math::TVector2<T> AbsTransformX(FMath::Abs(M00), FMath::Abs(M10));
62 Объявляет — const UE::Math::TVector2<T> AbsTransformY(FMath::Abs(M01), FMath::Abs(M11));
64 Объявляет — const UE::Math::TVector2<T> NewHalfExtents = AbsTransformX * Extents.X + AbsTransformY * Extents.Y;
66 Возвращает UE::Math::TBox2<T>(TransformedCentre - NewHalfExtents, TransformedCentre + NewHalfExtents)
```

<a id="sym-977200"></a>

## UE::Insights::SpatialProfiler::SSpatialPlotView::FSpatialViewState::ProduceTransforms

Source/Developer/TraceInsights/Private/Insights/SpatialProfiler/Widgets/SSpatialPlotView.cpp, строка 76 · function

```
void UE::Insights::SpatialProfiler::SSpatialPlotView::FSpatialViewState::ProduceTransforms(const FVector2f & InWidgetSize,FTransform2d & OutWorldToScreen,FTransform2d & OutScreenToWorld) const
```

Границы Ctags · строки 76–83

```
78 Объявляет — FTransform2d T = FTransform2d(FocusCenter);
79 Объявляет — FTransform2d R = FTransform2d(FQuat2d(Rotation));
80 Объявляет — FTransform2d S = FTransform2d(FScale2d(Scale), InWidgetSize * 0.5f);
81 Записывает в OutWorldToScreen значение Concatenate(T, R, S)
82 Записывает в OutScreenToWorld значение OutWorldToScreen.Inverse()
```

<a id="sym-977201"></a>

## UE::Insights::SpatialProfiler::SLATE_IMPLEMENT_WIDGET

Source/Developer/TraceInsights/Private/Insights/SpatialProfiler/Widgets/SSpatialPlotView.cpp, строка 85 · function

```
UE::Insights::SpatialProfiler::SLATE_IMPLEMENT_WIDGET(SSpatialPlotView)
```

Границы Ctags · строки 85–90

```
88 Пустое тело функции.
```

<a id="sym-977202"></a>

## UE::Insights::SpatialProfiler::SSpatialPlotView::SSpatialPlotView

Source/Developer/TraceInsights/Private/Insights/SpatialProfiler/Widgets/SSpatialPlotView.cpp, строка 92 · prototype

```
UE::Insights::SpatialProfiler::SSpatialPlotView::SSpatialPlotView()
```

Явное объявление · строки 92–92

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-977203"></a>

## UE::Insights::SpatialProfiler::SSpatialPlotView::~SSpatialPlotView

Source/Developer/TraceInsights/Private/Insights/SpatialProfiler/Widgets/SSpatialPlotView.cpp, строка 93 · prototype

```
UE::Insights::SpatialProfiler::SSpatialPlotView::~SSpatialPlotView()
```

Явное объявление · строки 93–93

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-977204"></a>

## UE::Insights::SpatialProfiler::SSpatialPlotView::Construct

Source/Developer/TraceInsights/Private/Insights/SpatialProfiler/Widgets/SSpatialPlotView.cpp, строка 95 · function

```
void UE::Insights::SpatialProfiler::SSpatialPlotView::Construct(const FArguments & InArgs)
```

Выполняет присваивание CurrentTraceTime из InArgs._CurrentTraceTime. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 95–98

```
97 Записывает в CurrentTraceTime значение InArgs._CurrentTraceTime
```

<a id="sym-977205"></a>

## UE::Insights::SpatialProfiler::SSpatialPlotView::Reset

Source/Developer/TraceInsights/Private/Insights/SpatialProfiler/Widgets/SSpatialPlotView.cpp, строка 100 · function

```
void UE::Insights::SpatialProfiler::SSpatialPlotView::Reset(bool bIsFirstReset)
```

AST · строки 100–129

```
102 Вызывает CachedExtenderDrawStates.Empty()
103 Вызывает HiddenExtenders.Empty()
104 Записывает в HoveredFingerprint значение 0
105 Вызывает Tooltip.SetDesiredOpacity(0.0f)
106 Записывает в SessionState значение FSpatialViewState()
107 Записывает в bShouldAutoFrame значение true
109 Объявляет — TArray<ISpatialPlotViewExtender*> Extenders = GetExtenders();
111 Если (!bIsFirstReset)
113   Перебор — for (ISpatialPlotViewExtender* Extender : Extenders)
115     Вызывает Extender->OnEndSession()
119 Объявляет — TSharedPtr<const TraceServices::IAnalysisSession> AnalysisSession = FModuleManager::LoadModuleChecked<IUnrealInsightsModule>("TraceInsights").GetAnalysisSession();
120 Если (AnalysisSession.IsValid())
122   Перебор — for (ISpatialPlotViewExtender* Extender : Extenders)
124     Вызывает Extender->OnBeginSession(*AnalysisSession)
128 Вызывает ClearBackgroundImage()
```

<a id="sym-977206"></a>

## UE::Insights::SpatialProfiler::ParseMinimapBoundsJson

Source/Developer/TraceInsights/Private/Insights/SpatialProfiler/Widgets/SSpatialPlotView.cpp, строка 135 · function

```
TOptional<FBox2D> UE::Insights::SpatialProfiler::ParseMinimapBoundsJson(const FString & InJsonPath)
```

AST · строки 135–165

```
137 Объявляет — FString JsonString;
138 Если (!FFileHelper::LoadFileToString(JsonString, *InJsonPath))
140   Вызывает UE_LOGF(LogSpatialPlotView, Warning, "SSpatialPlotView: Failed to read sidecar JSON: %ls", *InJsonPath)
141   Возвращает {}
144 Объявляет — TSharedPtr<FJsonObject> JsonObject;
145 Если (!FJsonSerializer::Deserialize(TJsonReaderFactory<>::Create(JsonString), JsonObject) || !JsonObject.IsValid())
147   Вызывает UE_LOGF(LogSpatialPlotView, Warning, "SSpatialPlotView: Failed to parse JSON: %ls", *InJsonPath)
148   Возвращает {}
151 Объявляет — const TArray<TSharedPtr<FJsonValue>>* BoundsMinArray = nullptr;
152 Объявляет — const TArray<TSharedPtr<FJsonValue>>* BoundsMaxArray = nullptr;
153 Если (!JsonObject->TryGetArrayField(TEXT("worldBoundsMin"), BoundsMinArray) || BoundsMinArray->Num() < 2 || !JsonObject->TryGetArrayField(TEXT("worldBoundsMax"), BoundsMaxArray) || BoundsMaxArray->Num() < 2)
156   Вызывает UE_LOGF(LogSpatialPlotView, Warning, "SSpatialPlotView: JSON missing worldBoundsMin/worldBoundsMax arrays: %ls", *InJsonPath)
157   Возвращает {}
160 Объявляет — FBox2D Bounds;
161 Записывает в Bounds.Min значение FVector2D((*BoundsMinArray)[0]->AsNumber(), (*BoundsMinArray)[1]->AsNumber())
162 Записывает в Bounds.Max значение FVector2D((*BoundsMaxArray)[0]->AsNumber(), (*BoundsMaxArray)[1]->AsNumber())
163 Записывает в Bounds.bIsValid значение true
164 Возвращает Bounds
```

<a id="sym-977207"></a>

## UE::Insights::SpatialProfiler::SSpatialPlotView::LoadBackgroundImage

Source/Developer/TraceInsights/Private/Insights/SpatialProfiler/Widgets/SSpatialPlotView.cpp, строка 167 · function

```
bool UE::Insights::SpatialProfiler::SSpatialPlotView::LoadBackgroundImage(const FString & InImagePath)
```

AST · строки 167–204

```
169 Вызывает ClearBackgroundImage()
172 Объявляет — const FString JsonPath = InImagePath + TEXT(".json");
173 Объявляет — TOptional<FBox2D> Bounds = ParseMinimapBoundsJson(JsonPath);
174 Если (!Bounds.IsSet())
176   Вызывает UE_LOGF(LogSpatialPlotView, Warning, "SSpatialPlotView: No valid sidecar found at %ls. Use wp.Editor.ExportMinimapForInsights to export a minimap with metadata.", *JsonPath)
177   Возвращает false
181 Объявляет — TArray<uint8> FileData;
182 Если (!FFileHelper::LoadFileToArray(FileData, *InImagePath))
184   Вызывает UE_LOGF(LogSpatialPlotView, Warning, "Failed to read image file: %ls", *InImagePath)
185   Возвращает false
188 Объявляет — IImageWrapperModule& ImageWrapperModule = FModuleManager::LoadModuleChecked<IImageWrapperModule>(FName("ImageWrapper"));
189 Объявляет — FImage Image;
190 Если (!ImageWrapperModule.DecompressImage(FileData.GetData(), FileData.Num(), Image))
192   Вызывает UE_LOGF(LogSpatialPlotView, Warning, "Failed to decode image: %ls", *InImagePath)
193   Возвращает false
196 Записывает в BackgroundImageBrush значение FSlateDynamicImageBrush::CreateWithImageData( FName(*InImagePath), FVector2D(Image.SizeX, Image.SizeY), TArray<uint8>(Image.RawData))
200 Записывает в BackgroundWorldBounds значение Bounds.GetValue()
202 Вызывает UE_LOGF(LogSpatialPlotView, Display, "SSpatialPlotView: Background image loaded (%dx%d): %ls", Image.SizeX, Image.SizeY, *InImagePath)
203 Возвращает true
```

<a id="sym-977208"></a>

## UE::Insights::SpatialProfiler::SSpatialPlotView::ClearBackgroundImage

Source/Developer/TraceInsights/Private/Insights/SpatialProfiler/Widgets/SSpatialPlotView.cpp, строка 206 · function

```
void UE::Insights::SpatialProfiler::SSpatialPlotView::ClearBackgroundImage()
```

AST · строки 206–210

```
208 Вызывает BackgroundImageBrush.Reset()
209 Вызывает BackgroundWorldBounds.Reset()
```

<a id="sym-977209"></a>

## UE::Insights::SpatialProfiler::SSpatialPlotView::OnPaint

Source/Developer/TraceInsights/Private/Insights/SpatialProfiler/Widgets/SSpatialPlotView.cpp, строка 212 · function

```
int32 UE::Insights::SpatialProfiler::SSpatialPlotView::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

AST · строки 212–224

```
214 Записывает в LayerId значение PaintBackgroundImage(AllottedGeometry, MyCullingRect, OutDrawElements, LayerId)
215 Записывает в LayerId значение PaintGrid(AllottedGeometry, MyCullingRect, OutDrawElements, LayerId)
216 Записывает в LayerId значение PaintExtenders(AllottedGeometry, MyCullingRect, OutDrawElements, LayerId)
217 Записывает в LayerId значение PaintLegends(AllottedGeometry, MyCullingRect, OutDrawElements, LayerId)
219 Объявляет — FDrawContext DrawContext(AllottedGeometry, MyCullingRect, InWidgetStyle, ESlateDrawEffect::None, OutDrawElements, LayerId);
220 Вызывает Tooltip.Draw(DrawContext)
222 Возвращает SCompoundWidget::OnPaint(Args, AllottedGeometry, MyCullingRect, OutDrawElements, LayerId, InWidgetStyle, bParentEnabled)
```

<a id="sym-977210"></a>

## UE::Insights::SpatialProfiler::SSpatialPlotView::OnMouseButtonDown

Source/Developer/TraceInsights/Private/Insights/SpatialProfiler/Widgets/SSpatialPlotView.cpp, строка 226 · function

```
FReply UE::Insights::SpatialProfiler::SSpatialPlotView::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & Event)
```

AST · строки 226–237

```
228 Записывает в MousePositionOnButtonDown значение MyGeometry.AbsoluteToLocal(Event.GetScreenSpacePosition())
229 Если (Event.GetEffectingButton() == EKeys::RightMouseButton)
231   Записывает в bShouldAutoFrame значение false
232   Записывает в bIsPanning значение true
233   Записывает в LastPanCursor значение MyGeometry.AbsoluteToLocal(Event.GetScreenSpacePosition())
234   Возвращает FReply::Handled().CaptureMouse(AsShared())
236 Возвращает FReply::Unhandled()
```

<a id="sym-977211"></a>

## UE::Insights::SpatialProfiler::SSpatialPlotView::OnMouseMove

Source/Developer/TraceInsights/Private/Insights/SpatialProfiler/Widgets/SSpatialPlotView.cpp, строка 239 · function

```
FReply UE::Insights::SpatialProfiler::SSpatialPlotView::OnMouseMove(const FGeometry & MyGeometry,const FPointerEvent & Event)
```

AST · строки 239–260

```
241 Объявляет — FVector2D MousePosition = MyGeometry.AbsoluteToLocal(Event.GetScreenSpacePosition());
243 Если (HasMouseCapture())
245   Если (bIsPanning)
247     Обновляет SessionState.FocusCenter операцией += с (MousePosition - LastPanCursor) / SessionState.Scale
248     Записывает в LastPanCursor значение MousePosition
249     Возвращает FReply::Handled()
253 Если (!bIsPanning)
255   Вызывает UpdateTooltip(MyGeometry, Event)
256   Возвращает FReply::Handled()
259 Возвращает FReply::Unhandled()
```

<a id="sym-977212"></a>

## UE::Insights::SpatialProfiler::SSpatialPlotView::OnMouseButtonUp

Source/Developer/TraceInsights/Private/Insights/SpatialProfiler/Widgets/SSpatialPlotView.cpp, строка 262 · function

```
FReply UE::Insights::SpatialProfiler::SSpatialPlotView::OnMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & Event)
```

AST · строки 262–281

```
264 Записывает в MousePositionOnButtonUp значение MyGeometry.AbsoluteToLocal(Event.GetScreenSpacePosition())
265 Объявляет — bool bIsMouseClick = MousePositionOnButtonUp.Equals(MousePositionOnButtonDown, 2.0f);
266 Если (Event.GetEffectingButton() == EKeys::RightMouseButton)
268   Если (bIsPanning)
270     Записывает в bIsPanning значение false
273   Если (bIsMouseClick)
275     Вызывает ShowContextMenu(MyGeometry, Event)
278   Возвращает FReply::Handled().ReleaseMouseCapture()
280 Возвращает FReply::Unhandled()
```

<a id="sym-977213"></a>

## UE::Insights::SpatialProfiler::SSpatialPlotView::OnMouseWheel

Source/Developer/TraceInsights/Private/Insights/SpatialProfiler/Widgets/SSpatialPlotView.cpp, строка 283 · function

```
FReply UE::Insights::SpatialProfiler::SSpatialPlotView::OnMouseWheel(const FGeometry & MyGeometry,const FPointerEvent & Event)
```

AST · строки 283–305

```
285 Записывает в bShouldAutoFrame значение false
286 Объявляет — float Delta = Event.GetWheelDelta() * 0.1f;
289 Объявляет — FTransform2d WorldToScreenBefore, ScreenToWorldBefore;
290 Вызывает SessionState.ProduceTransforms(FVector2f(MyGeometry.GetLocalSize()), WorldToScreenBefore, ScreenToWorldBefore)
291 Объявляет — FVector2f ScreenPos = MyGeometry.AbsoluteToLocal(Event.GetScreenSpacePosition());
292 Объявляет — FVector2d WorldPosBefore = ScreenToWorldBefore.TransformPoint(FVector2d(ScreenPos));
295 Записывает в SessionState.Scale значение FMath::Clamp(SessionState.Scale * (1.f + Delta), Private::MinViewScale, Private::MaxViewScale)
298 Объявляет — FTransform2d WorldToScreenAfter, ScreenToWorldAfter;
299 Вызывает SessionState.ProduceTransforms(FVector2f(MyGeometry.GetLocalSize()), WorldToScreenAfter, ScreenToWorldAfter)
300 Объявляет — FVector2d WorldPosAfter = ScreenToWorldAfter.TransformPoint(FVector2d(ScreenPos));
303 Обновляет SessionState.FocusCenter операцией += с FVector2d(WorldPosAfter - WorldPosBefore)
304 Возвращает FReply::Handled()
```

<a id="sym-977214"></a>

## UE::Insights::SpatialProfiler::SSpatialPlotView::OnMouseCaptureLost

Source/Developer/TraceInsights/Private/Insights/SpatialProfiler/Widgets/SSpatialPlotView.cpp, строка 307 · function

```
void UE::Insights::SpatialProfiler::SSpatialPlotView::OnMouseCaptureLost(const FCaptureLostEvent & CaptureLostEvent)
```

AST · строки 307–312

```
309 Записывает в bIsPanning значение false
311 Вызывает Super::OnMouseCaptureLost(CaptureLostEvent)
```

<a id="sym-977215"></a>

## UE::Insights::SpatialProfiler::SSpatialPlotView::OnMouseLeave

Source/Developer/TraceInsights/Private/Insights/SpatialProfiler/Widgets/SSpatialPlotView.cpp, строка 314 · function

```
void UE::Insights::SpatialProfiler::SSpatialPlotView::OnMouseLeave(const FPointerEvent & MouseEvent)
```

AST · строки 314–320

```
316 Вызывает Tooltip.SetDesiredOpacity(0.0f)
317 Записывает в HoveredFingerprint значение 0
319 Вызывает Super::OnMouseLeave(MouseEvent)
```

<a id="sym-977216"></a>

## UE::Insights::SpatialProfiler::SSpatialPlotView::OnCursorQuery

Source/Developer/TraceInsights/Private/Insights/SpatialProfiler/Widgets/SSpatialPlotView.cpp, строка 322 · function

```
FCursorReply UE::Insights::SpatialProfiler::SSpatialPlotView::OnCursorQuery(const FGeometry & MyGeometry,const FPointerEvent & CursorEvent) const
```

AST · строки 322–326

```
324 Возвращает bIsPanning ? FCursorReply::Cursor(EMouseCursor::GrabHand) : FCursorReply::Unhandled()
```

<a id="sym-977217"></a>

## UE::Insights::SpatialProfiler::SSpatialPlotView::Tick

Source/Developer/TraceInsights/Private/Insights/SpatialProfiler/Widgets/SSpatialPlotView.cpp, строка 328 · function

```
void UE::Insights::SpatialProfiler::SSpatialPlotView::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 328–347

```
330 Объявляет — FSpatialPlotViewExtenderTickParams TickParams;
331 Записывает в TickParams.CurrentTraceTime значение CurrentTraceTime.Get()
332 Записывает в TickParams.DeltaTime значение InDeltaTime
334 Вызывает Tooltip.Update()
336 Объявляет — TArray<ISpatialPlotViewExtender*> Extenders = GetExtenders();
337 Перебор — for (ISpatialPlotViewExtender* Extender : Extenders)
339   Вызывает Extender->Tick(TickParams)
341 Вызывает CacheExtenderDrawStates(Extenders)
343 Если (bShouldAutoFrame)
345   Вызывает AutoFrameToContent(AllottedGeometry)
```

<a id="sym-977218"></a>

## UE::Insights::SpatialProfiler::SSpatialPlotView::GetExtenders

Source/Developer/TraceInsights/Private/Insights/SpatialProfiler/Widgets/SSpatialPlotView.cpp, строка 349 · function

```
TArray<ISpatialPlotViewExtender * > UE::Insights::SpatialProfiler::SSpatialPlotView::GetExtenders() const
```

AST · строки 349–352

```
351 Возвращает IModularFeatures::Get().GetModularFeatureImplementations<ISpatialPlotViewExtender>(SpatialPlotViewExtenderFeatureName)
```

<a id="sym-977219"></a>

## UE::Insights::SpatialProfiler::SSpatialPlotView::FindCachedExtenderDrawState

Source/Developer/TraceInsights/Private/Insights/SpatialProfiler/Widgets/SSpatialPlotView.cpp, строка 354 · function

```
const SSpatialPlotView::FExtenderDrawState * UE::Insights::SpatialProfiler::SSpatialPlotView::FindCachedExtenderDrawState(const ISpatialPlotViewExtender * InExtender) const
```

AST · строки 354–364

```
356 Перебор — for (const FExtenderDrawState& State : CachedExtenderDrawStates)
358   Если (State.Extender == InExtender)
360     Возвращает &State
363 Возвращает nullptr
```

<a id="sym-977220"></a>

## UE::Insights::SpatialProfiler::SSpatialPlotView::SetExtenderVisible

Source/Developer/TraceInsights/Private/Insights/SpatialProfiler/Widgets/SSpatialPlotView.cpp, строка 366 · function

```
void UE::Insights::SpatialProfiler::SSpatialPlotView::SetExtenderVisible(FName InLayerName,bool bIsVisible)
```

AST · строки 366–376

```
368 Если (bIsVisible)
370   Вызывает HiddenExtenders.Remove(InLayerName)
372 Иначе
374   Вызывает HiddenExtenders.Add(InLayerName)
```

<a id="sym-977221"></a>

## UE::Insights::SpatialProfiler::SSpatialPlotView::IsExtenderVisible

Source/Developer/TraceInsights/Private/Insights/SpatialProfiler/Widgets/SSpatialPlotView.cpp, строка 378 · function

```
bool UE::Insights::SpatialProfiler::SSpatialPlotView::IsExtenderVisible(FName InLayerName) const
```

AST · строки 378–381

```
380 Возвращает !HiddenExtenders.Contains(InLayerName)
```

<a id="sym-977222"></a>

## UE::Insights::SpatialProfiler::SSpatialPlotView::CacheExtenderDrawStates

Source/Developer/TraceInsights/Private/Insights/SpatialProfiler/Widgets/SSpatialPlotView.cpp, строка 383 · function

```
void UE::Insights::SpatialProfiler::SSpatialPlotView::CacheExtenderDrawStates(const TArray<ISpatialPlotViewExtender * > & InExtenders)
```

AST · строки 383–444

```
385 Объявляет — TArray<FExtenderDrawState> NewExtenderDrawStates;
387 Объявляет — const double TraceTime = CurrentTraceTime.Get();
388 Объявляет — const bool bTimeChanged = (TraceTime != CachedTraceTime);
390 Объявляет — IUnrealInsightsModule& UnrealInsightsModule = FModuleManager::LoadModuleChecked<IUnrealInsightsModule>("TraceInsights");
391 Объявляет — TSharedPtr<const TraceServices::IAnalysisSession> CurrentSession = UnrealInsightsModule.GetAnalysisSession();
392 Если (CurrentSession.IsValid())
394   Объявляет — TraceServices::FAnalysisSessionReadScope SessionReadScope(*CurrentSession.Get());
396   Перебор — for (ISpatialPlotViewExtender* Extender : InExtenders)
398     Если (HiddenExtenders.Contains(Extender->GetLayerName()))
400       Переходит к следующей итерации — continue;
403     Объявляет — FExtenderDrawState& NewExtenderDrawState = NewExtenderDrawStates.AddDefaulted_GetRef();
404     Записывает в NewExtenderDrawState.Extender значение Extender
405     Записывает в NewExtenderDrawState.CachedChangeSerial значение Extender->GetChangeSerial()
407     Объявляет — FExtenderDrawState* OldExtenderDrawStatePtr = CachedExtenderDrawStates.FindByPredicate([Extender](const FExtenderDrawState& DrawState) { return DrawState.Extender == Extender; });
412     Объявляет — const bool bCanReuse = OldExtenderDrawStatePtr && !bTimeChanged && NewExtenderDrawState.CachedChangeSerial != 0 && NewExtenderDrawState.CachedChangeSerial == OldExtenderDrawStatePtr->CachedChangeSerial;
417     Если (bCanReuse)
419       Записывает в NewExtenderDrawState.Regions значение MoveTemp(OldExtenderDrawStatePtr->Regions)
420       Записывает в NewExtenderDrawState.Markers значение MoveTemp(OldExtenderDrawStatePtr->Markers)
421       Записывает в NewExtenderDrawState.Legend значение MoveTemp(OldExtenderDrawStatePtr->Legend)
423     Иначе
425       Вызывает Extender->EnumerateRegions([&NewExtenderDrawState](const FSpatialPlotRegion& Region) { NewExtenderDrawState.Regions.Add(Region); })
430       Вызывает Extender->EnumerateMarkers([&NewExtenderDrawState](const FSpatialPlotMarker& Marker) { NewExtenderDrawState.Markers.Add(Marker); })
435       Записывает в NewExtenderDrawState.Legend значение Extender->GetLegend()
437       Записывает в HoveredFingerprint значение 0
441   Вызывает Swap(CachedExtenderDrawStates, NewExtenderDrawStates)
442   Записывает в CachedTraceTime значение TraceTime
```

<a id="sym-977223"></a>

## UE::Insights::SpatialProfiler::SSpatialPlotView::CacheExtenderDrawStates::__anonba8ef6150102

Source/Developer/TraceInsights/Private/Insights/SpatialProfiler/Widgets/SSpatialPlotView.cpp, строка 408 · function

```
UE::Insights::SpatialProfiler::SSpatialPlotView::CacheExtenderDrawStates::__anonba8ef6150102(const FExtenderDrawState& DrawState)
```

Лямбда AST · строки 408–410

```
407 Захват лямбды — [Extender]
409 Возвращает DrawState.Extender == Extender
```

<a id="sym-977224"></a>

## UE::Insights::SpatialProfiler::SSpatialPlotView::CacheExtenderDrawStates::__anonba8ef6150202

Source/Developer/TraceInsights/Private/Insights/SpatialProfiler/Widgets/SSpatialPlotView.cpp, строка 426 · function

```
UE::Insights::SpatialProfiler::SSpatialPlotView::CacheExtenderDrawStates::__anonba8ef6150202(const FSpatialPlotRegion& Region)
```

Лямбда AST · строки 426–428

```
425 Захват лямбды — [&NewExtenderDrawState]
427 Вызывает NewExtenderDrawState.Regions.Add(Region)
```

<a id="sym-977225"></a>

## UE::Insights::SpatialProfiler::SSpatialPlotView::CacheExtenderDrawStates::__anonba8ef6150302

Source/Developer/TraceInsights/Private/Insights/SpatialProfiler/Widgets/SSpatialPlotView.cpp, строка 431 · function

```
UE::Insights::SpatialProfiler::SSpatialPlotView::CacheExtenderDrawStates::__anonba8ef6150302(const FSpatialPlotMarker& Marker)
```

Лямбда AST · строки 431–433

```
430 Захват лямбды — [&NewExtenderDrawState]
432 Вызывает NewExtenderDrawState.Markers.Add(Marker)
```

<a id="sym-977226"></a>

## UE::Insights::SpatialProfiler::SSpatialPlotView::AutoFrameToContent

Source/Developer/TraceInsights/Private/Insights/SpatialProfiler/Widgets/SSpatialPlotView.cpp, строка 446 · function

```
void UE::Insights::SpatialProfiler::SSpatialPlotView::AutoFrameToContent(const FGeometry & InAllottedGeometry)
```

AST · строки 446–488

```
448 Объявляет — FBox2D ContentBounds(ForceInit);
450 Перебор — for (const FExtenderDrawState& DrawState : CachedExtenderDrawStates)
452   Перебор — for (const FSpatialPlotRegion& Region : DrawState.Regions)
454     Обновляет ContentBounds операцией += с Region.Bounds
456   Перебор — for (const FSpatialPlotMarker& Marker : DrawState.Markers)
458     Обновляет ContentBounds операцией += с Marker.Position
462 Если (!ContentBounds.bIsValid)
464   Завершает вызов без значения
467 Объявляет — const FVector2D ContentSize = ContentBounds.GetSize();
468 Объявляет — const FVector2D WidgetSize(InAllottedGeometry.GetLocalSize());
470 Если (WidgetSize.X <= 0.0 || WidgetSize.Y <= 0.0)
472   Завершает вызов без значения
476 Объявляет — constexpr double AutoFramePaddingFactor = 1.2;
477 Объявляет — constexpr double MinExtent = 10000.0;
478 Объявляет — const double PaddedWidth = FMath::Max(ContentSize.X, MinExtent) * AutoFramePaddingFactor;
479 Объявляет — const double PaddedHeight = FMath::Max(ContentSize.Y, MinExtent) * AutoFramePaddingFactor;
481 Объявляет — const double ScaleX = WidgetSize.X / PaddedWidth;
482 Объявляет — const double ScaleY = WidgetSize.Y / PaddedHeight;
484 Записывает в SessionState.Scale значение FMath::Clamp(static_cast<float>(FMath::Min(ScaleX, ScaleY)), Private::MinViewScale, Private::MaxViewScale)
485 Записывает в SessionState.FocusCenter значение -ContentBounds.GetCenter()
487 Записывает в bShouldAutoFrame значение false
```

<a id="sym-977227"></a>

## UE::Insights::SpatialProfiler::SSpatialPlotView::HitTestExtenderDrawState

Source/Developer/TraceInsights/Private/Insights/SpatialProfiler/Widgets/SSpatialPlotView.cpp, строка 490 · function

```
FSpatialPlotHitTestResult UE::Insights::SpatialProfiler::SSpatialPlotView::HitTestExtenderDrawState(const FExtenderDrawState & InExtenderDrawState,const FGeometry & InAllottedGeometry,const FPointerEvent & InMouseEvent) const
```

AST · строки 490–518

```
492 Объявляет — FSpatialPlotHitTestResult HitTestResult;
494 Объявляет — FVector2D MousePosition = InAllottedGeometry.AbsoluteToLocal(InMouseEvent.GetScreenSpacePosition());
495 Объявляет — FTransform2d WorldToScreen, ScreenToWorld;
496 Вызывает SessionState.ProduceTransforms(InAllottedGeometry.GetLocalSize(), WorldToScreen, ScreenToWorld)
498 Объявляет — FVector2D WorldMousePosition = ScreenToWorld.TransformPoint(MousePosition);
500 Перебор — for (const FSpatialPlotRegion& Region : InExtenderDrawState.Regions)
502   Если (Region.Bounds.IsInsideOrOn(WorldMousePosition))
504     Вызывает HitTestResult.Regions.Add(Region)
508 Перебор — for (const FSpatialPlotMarker& Marker : InExtenderDrawState.Markers)
510   Объявляет — FVector2D ScreenMarkerPosition = WorldToScreen.TransformPoint(Marker.Position);
511   Если (FVector2D::DistSquared(ScreenMarkerPosition, MousePosition) <= Private::MarkerHitRadiusSq)
513     Вызывает HitTestResult.Markers.Add(Marker)
517 Возвращает HitTestResult
```

<a id="sym-977228"></a>

## UE::Insights::SpatialProfiler::SSpatialPlotView::UpdateTooltip

Source/Developer/TraceInsights/Private/Insights/SpatialProfiler/Widgets/SSpatialPlotView.cpp, строка 520 · function

```
void UE::Insights::SpatialProfiler::SSpatialPlotView::UpdateTooltip(const FGeometry & InAllottedGeometry,const FPointerEvent & InMouseEvent)
```

AST · строки 520–582

```
523 Объявляет — const TArray<ISpatialPlotViewExtender*> LiveExtenders = GetExtenders();
525 Операция — struct FExtenderHit { ISpatialPlotViewExtender* Extender = nullptr; FSpatialPlotHitTestResult Result; }
530 Объявляет — TArray<FExtenderHit> Hits;
531 Вызывает Hits.Reserve(LiveExtenders.Num())
533 Объявляет — uint32 NewFingerprint = 0;
534 Перебор — for (ISpatialPlotViewExtender* Extender : LiveExtenders)
536   Если (const FExtenderDrawState* CachedExtenderDrawState = FindCachedExtenderDrawState(Extender))
538     Объявляет — FExtenderHit& Hit = Hits.AddDefaulted_GetRef();
539     Записывает в Hit.Extender значение Extender
540     Записывает в Hit.Result значение HitTestExtenderDrawState(*CachedExtenderDrawState, InAllottedGeometry, InMouseEvent)
541     Перебор — for (const FSpatialPlotRegion& Region : Hit.Result.Regions)
543       Записывает в NewFingerprint значение HashCombine(NewFingerprint, GetTypeHash(Region.Id))
545     Перебор — for (const FSpatialPlotMarker& Marker : Hit.Result.Markers)
547       Записывает в NewFingerprint значение HashCombine(NewFingerprint, GetTypeHash(Marker.Id))
552 Если (NewFingerprint != HoveredFingerprint)
554   Записывает в HoveredFingerprint значение NewFingerprint
555   Если (NewFingerprint == 0)
557     Вызывает Tooltip.SetDesiredOpacity(0.0f)
558     Завершает вызов без значения
561   Вызывает Tooltip.ResetContent()
563   Объявляет — bool bHasContent = false;
564   Перебор — for (const FExtenderHit& Hit : Hits)
566     Обновляет bHasContent операцией |= с Hit.Extender->AppendTooltip(Tooltip, Hit.Result)
569   Если (bHasContent)
571     Вызывает Tooltip.UpdateLayout()
572     Вызывает Tooltip.SetDesiredOpacity(1.f)
574   Иначе
576     Вызывает Tooltip.SetDesiredOpacity(0.0f)
580 Объявляет — FVector2D MousePosition = InAllottedGeometry.AbsoluteToLocal(InMouseEvent.GetScreenSpacePosition());
581 Вызывает Tooltip.SetPosition(MousePosition, 0, InAllottedGeometry.GetLocalSize().X, 0, InAllottedGeometry.GetLocalSize().Y)
```

<a id="sym-977229"></a>

## UE::Insights::SpatialProfiler::SSpatialPlotView::ShowContextMenu

Source/Developer/TraceInsights/Private/Insights/SpatialProfiler/Widgets/SSpatialPlotView.cpp, строка 584 · function

```
void UE::Insights::SpatialProfiler::SSpatialPlotView::ShowContextMenu(const FGeometry & InAllottedGeometry,const FPointerEvent & InMouseEvent)
```

AST · строки 584–661

```
586 Объявляет — const bool bShouldCloseWindowAfterMenuSelection = true;
587 Объявляет — FMenuBuilder MenuBuilder(bShouldCloseWindowAfterMenuSelection, nullptr);
589 Объявляет — FVector2D MousePosition = InAllottedGeometry.AbsoluteToLocal(InMouseEvent.GetScreenSpacePosition());
590 Объявляет — FTransform2d WorldToScreen, ScreenToWorld;
591 Вызывает SessionState.ProduceTransforms(InAllottedGeometry.GetLocalSize(), WorldToScreen, ScreenToWorld)
592 Объявляет — FVector2D WorldMousePosition = ScreenToWorld.TransformPoint(MousePosition);
594 Объявляет — FString BugItGoCommand = FString::Printf(TEXT("BugItGo %.1f %.1f %.1f 0 0 0"), WorldMousePosition.X, WorldMousePosition.Y, Private::BugItGoDefaultZ);
596 Вызывает MenuBuilder.BeginSection(TEXT("Navigation"))
597 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("CopyBugItGoCommand", "Copy BugItGo Command"), LOCTEXT("CopyBugItGoCommandTooltip", "Copy a BugItGo console command for this location to the clipboard"), FSlateIcon(), FUIAction(FExecuteAction::CreateLambda([BugItGoCommand = MoveTemp(BugItGoCommand)]() { FPlatformApplicationMisc::ClipboardCopy(*BugItGoCommand); })) )
603 Вызывает MenuBuilder.EndSection()
605 Вызывает MenuBuilder.BeginSection(TEXT("BackgroundImage"))
607 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("LoadBackgroundImage", "Load Background Image..."), LOCTEXT("LoadBackgroundImageTooltip", "Load a minimap image exported with wp.Editor.ExportMinimapForInsights"), FSlateIcon(), FUIAction(FExecuteAction::CreateLambda([this]() { IDesktopPlatform* DesktopPlatform = FDesktopPlatformModule::Get(); if (!DesktopPlatform) { return; } TArray<FString> OutFiles; const bool bOpened = DesktopPlatform->OpenFileDialog( FSlateApplication::Get().FindBestParentWindowHandleForDialogs(nullptr), LOCTEXT("LoadBackgroundImageDialogTitle", "Load Background Image").ToString(), FString(), FString(), TEXT("Image Files (*.png;*.jpg;*.jpeg)|*.png;*.jpg;*.jpeg"), EFileDialogFlags::None, OutFiles); if (bOpened && OutFiles.Num() > 0) { this->LoadBackgroundImage(OutFiles[0]); } })) )
636 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("ClearBackgroundImage", "Clear Background Image"), LOCTEXT("ClearBackgroundImageTooltip", "Remove the background image"), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([this]() { this->ClearBackgroundImage(); }), FCanExecuteAction::CreateLambda([this]() { return BackgroundImageBrush.IsValid(); })) )
645 Вызывает MenuBuilder.EndSection()
647 Перебор — for (ISpatialPlotViewExtender* Extender : GetExtenders())
649   Если (const FExtenderDrawState* CachedExtenderDrawState = FindCachedExtenderDrawState(Extender))
651     Объявляет — FSpatialPlotHitTestResult HitTestResult = HitTestExtenderDrawState(*CachedExtenderDrawState, InAllottedGeometry, InMouseEvent);
652     Вызывает Extender->ExtendContextMenu(MenuBuilder, HitTestResult)
656 Объявляет — TSharedRef<SWidget> MenuWidget = MenuBuilder.MakeWidget();
658 Объявляет — FWidgetPath EventPath = InMouseEvent.GetEventPath() != nullptr ? *InMouseEvent.GetEventPath() : FWidgetPath();
659 Объявляет — const FVector2D ScreenSpacePosition = InMouseEvent.GetScreenSpacePosition();
660 Вызывает FSlateApplication::Get().PushMenu(SharedThis(this), EventPath, MenuWidget, ScreenSpacePosition, FPopupTransitionEffect::ContextMenu)
```

<a id="sym-977230"></a>

## UE::Insights::SpatialProfiler::SSpatialPlotView::ShowContextMenu::__anonba8ef6150402

Source/Developer/TraceInsights/Private/Insights/SpatialProfiler/Widgets/SSpatialPlotView.cpp, строка 601 · function

```
UE::Insights::SpatialProfiler::SSpatialPlotView::ShowContextMenu::__anonba8ef6150402()
```

Лямбда AST · строки 601–601

```
601 Захват лямбды — [BugItGoCommand = MoveTemp(BugItGoCommand)]
601 Вызывает FPlatformApplicationMisc::ClipboardCopy(*BugItGoCommand)
```

<a id="sym-977231"></a>

## UE::Insights::SpatialProfiler::SSpatialPlotView::ShowContextMenu::__anonba8ef6150502

Source/Developer/TraceInsights/Private/Insights/SpatialProfiler/Widgets/SSpatialPlotView.cpp, строка 612 · function

```
UE::Insights::SpatialProfiler::SSpatialPlotView::ShowContextMenu::__anonba8ef6150502()
```

Лямбда AST · строки 612–633

```
611 Захват лямбды — [this]
613 Объявляет — IDesktopPlatform* DesktopPlatform = FDesktopPlatformModule::Get();
614 Если (!DesktopPlatform)
616   Завершает вызов без значения
619 Объявляет — TArray<FString> OutFiles;
620 Объявляет — const bool bOpened = DesktopPlatform->OpenFileDialog( FSlateApplication::Get().FindBestParentWindowHandleForDialogs(nullptr), LOCTEXT("LoadBackgroundImageDialogTitle", "Load Background Image").ToString(), FString(), FString(), TEXT("Image Files (*.png;*.jpg;*.jpeg)|*.png;*.jpg;*.jpeg"), EFileDialogFlags::None, OutFiles);
629 Если (bOpened && OutFiles.Num() > 0)
631   Вызывает this->LoadBackgroundImage(OutFiles[0])
```

<a id="sym-977232"></a>

## UE::Insights::SpatialProfiler::SSpatialPlotView::ShowContextMenu::__anonba8ef6150602

Source/Developer/TraceInsights/Private/Insights/SpatialProfiler/Widgets/SSpatialPlotView.cpp, строка 641 · function

```
UE::Insights::SpatialProfiler::SSpatialPlotView::ShowContextMenu::__anonba8ef6150602()
```

Лямбда AST · строки 641–641

```
641 Захват лямбды — [this]
641 Вызывает this->ClearBackgroundImage()
```

<a id="sym-977233"></a>

## UE::Insights::SpatialProfiler::SSpatialPlotView::ShowContextMenu::__anonba8ef6150702

Source/Developer/TraceInsights/Private/Insights/SpatialProfiler/Widgets/SSpatialPlotView.cpp, строка 642 · function

```
UE::Insights::SpatialProfiler::SSpatialPlotView::ShowContextMenu::__anonba8ef6150702()
```

Лямбда AST · строки 642–642

```
642 Захват лямбды — [this]
642 Возвращает BackgroundImageBrush.IsValid()
```

<a id="sym-977234"></a>

## UE::Insights::SpatialProfiler::SSpatialPlotView::PaintBackgroundImage

Source/Developer/TraceInsights/Private/Insights/SpatialProfiler/Widgets/SSpatialPlotView.cpp, строка 663 · function

```
int32 UE::Insights::SpatialProfiler::SSpatialPlotView::PaintBackgroundImage(const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId) const
```

AST · строки 663–687

```
665 Если (!BackgroundWorldBounds.IsSet() || !BackgroundImageBrush.IsValid())
667   Возвращает LayerId
670 Объявляет — FTransform2d WorldToScreen, ScreenToWorld;
671 Вызывает SessionState.ProduceTransforms(AllottedGeometry.GetLocalSize(), WorldToScreen, ScreenToWorld)
673 Объявляет — const FBox2D ScreenBounds = Private::TransformBox2D(BackgroundWorldBounds.GetValue(), WorldToScreen);
674 Объявляет — const FPaintGeometry Geo = AllottedGeometry.ToPaintGeometry( ScreenBounds.GetSize(), FSlateLayoutTransform(ScreenBounds.Min));
678 Вызывает FSlateDrawElement::MakeBox( OutDrawElements, LayerId, Geo, BackgroundImageBrush.Get(), ESlateDrawEffect::None, FLinearColor::White)
686 Возвращает LayerId + 1
```

<a id="sym-977235"></a>

## UE::Insights::SpatialProfiler::SSpatialPlotView::PaintGrid

Source/Developer/TraceInsights/Private/Insights/SpatialProfiler/Widgets/SSpatialPlotView.cpp, строка 689 · function

```
int32 UE::Insights::SpatialProfiler::SSpatialPlotView::PaintGrid(const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId) const
```

AST · строки 689–817

```
692 Объявляет — constexpr int32 BaseCellSize = 100;
693 Объявляет — constexpr float WantedCellScreenSize = 16.0f;
694 Объявляет — constexpr float BaseAlpha = 0.25f;
696 Объявляет — FTransform2d WorldToScreen, ScreenToWorld;
697 Вызывает SessionState.ProduceTransforms(AllottedGeometry.GetLocalSize(), WorldToScreen, ScreenToWorld)
700 Объявляет — const FVector2f CellVector = WorldToScreen.TransformVector(FVector2f(BaseCellSize, BaseCellSize));
701 Объявляет — const float BaseCellScreenSize = CellVector.GetMax();
702 Если (BaseCellScreenSize <= 0.0f)
704   Возвращает LayerId
707 Объявляет — int32 EffectiveCellSize = BaseCellSize;
708 Если (BaseCellScreenSize <= WantedCellScreenSize)
710   Объявляет — const float InflationRatio = WantedCellScreenSize / BaseCellScreenSize;
711   Объявляет — const uint32 Inflation = FMath::RoundUpToPowerOfTwo(FMath::CeilToInt(InflationRatio));
712   Записывает в EffectiveCellSize значение BaseCellSize * Inflation
715 Объявляет — const float CellScreenSize = WorldToScreen.TransformVector(FVector2f(static_cast<float>(EffectiveCellSize))).GetAbsMax();
718 Объявляет — const FBox2f ViewRect(FVector2f::ZeroVector, AllottedGeometry.GetLocalSize());
719 Объявляет — const FBox2d ViewRectWorld = Private::TransformBox2D(FBox2D(ViewRect), ScreenToWorld);
722 Если (ViewRectWorld.GetArea() <= 0.0)
724   Возвращает LayerId
728 Объявляет — const FPaintGeometry PaintGeometry = AllottedGeometry.ToPaintGeometry();
730 Операция — struct FGridLevel { int32 Granularity; float Thickness; }
737 Объявляет — constexpr FGridLevel GridLevels[] = { { 4, 1.0f }, // Fine grid { 2, 1.0f }, // Medium grid { 1, 2.0f } // Coarse grid (thicker) };
743 Перебор — for (const FGridLevel& Level : GridLevels)
745   Объявляет — const int64 CurrentCellSize = EffectiveCellSize / Level.Granularity;
746   Объявляет — const float CurrentCellScreenSize = CellScreenSize / static_cast<float>(Level.Granularity);
749   Объявляет — float Alpha = FMath::Min(CurrentCellScreenSize / WantedCellScreenSize, 1.0f);
752   Если (CurrentCellScreenSize < WantedCellScreenSize * 0.5f)
754     Обновляет Alpha операцией *= с FMath::Max(0.0f, (CurrentCellScreenSize - WantedCellScreenSize * 0.25f) / (WantedCellScreenSize * 0.25f))
758   Объявляет — const bool bAtBaseResolution = (EffectiveCellSize >= BaseCellSize * Level.Granularity);
759   Если (!bAtBaseResolution)
761     Обновляет Alpha операцией *= с 0.5f
765   Если (Alpha <= 0.01f)
767     Переходит к следующей итерации — continue;
770   Объявляет — const FLinearColor GridColor(0.1f, 0.1f, 0.1f, Alpha * BaseAlpha);
773   Объявляет — const double CellSizeD = static_cast<double>(CurrentCellSize);
774   Объявляет — const int64 MinGridX = FMath::FloorToInt64(ViewRectWorld.Min.X / CellSizeD);
775   Объявляет — const int64 MaxGridX = FMath::CeilToInt64(ViewRectWorld.Max.X / CellSizeD);
776   Объявляет — const int64 MinGridY = FMath::FloorToInt64(ViewRectWorld.Min.Y / CellSizeD);
777   Объявляет — const int64 MaxGridY = FMath::CeilToInt64(ViewRectWorld.Max.Y / CellSizeD);
780   Если (MinGridX >= MaxGridX || MinGridY >= MaxGridY)
782     Переходит к следующей итерации — continue;
786   Объявляет — const double WorldMinX = static_cast<double>(MinGridX) * CellSizeD;
787   Объявляет — const double WorldMaxX = static_cast<double>(MaxGridX) * CellSizeD;
788   Объявляет — const double WorldMinY = static_cast<double>(MinGridY) * CellSizeD;
789   Объявляет — const double WorldMaxY = static_cast<double>(MaxGridY) * CellSizeD;
792   Цикл — for (int64 GridY = MinGridY; GridY <= MaxGridY; ++GridY)
794     Объявляет — const double Y = static_cast<double>(GridY) * CellSizeD;
795     Объявляет — const FVector2f LineStart(WorldToScreen.TransformPoint(FVector2d(WorldMinX, Y)));
796     Объявляет — const FVector2f LineEnd(WorldToScreen.TransformPoint(FVector2d(WorldMaxX, Y)));
798     Вызывает FSlateDrawElement::MakeLines( OutDrawElements, LayerId, PaintGeometry, { LineStart, LineEnd }, ESlateDrawEffect::None, GridColor, false, Level.Thickness)
804   Цикл — for (int64 GridX = MinGridX; GridX <= MaxGridX; ++GridX)
806     Объявляет — const double X = static_cast<double>(GridX) * CellSizeD;
807     Объявляет — const FVector2f LineStart(WorldToScreen.TransformPoint(FVector2d(X, WorldMinY)));
808     Объявляет — const FVector2f LineEnd(WorldToScreen.TransformPoint(FVector2d(X, WorldMaxY)));
810     Вызывает FSlateDrawElement::MakeLines( OutDrawElements, LayerId, PaintGeometry, { LineStart, LineEnd }, ESlateDrawEffect::None, GridColor, false, Level.Thickness)
816 Возвращает LayerId + 1
```

<a id="sym-977236"></a>

## UE::Insights::SpatialProfiler::SSpatialPlotView::PaintExtenders

Source/Developer/TraceInsights/Private/Insights/SpatialProfiler/Widgets/SSpatialPlotView.cpp, строка 819 · function

```
int32 UE::Insights::SpatialProfiler::SSpatialPlotView::PaintExtenders(const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId) const
```

AST · строки 819–860

```
821 Если (CachedExtenderDrawStates.IsEmpty())
823   Возвращает LayerId
826 Объявляет — const FSlateBrush* Brush = FAppStyle::Get().GetBrush("WhiteBrush");
828 Объявляет — FTransform2d WorldToScreen, ScreenToWorld;
829 Вызывает SessionState.ProduceTransforms(AllottedGeometry.GetLocalSize(), WorldToScreen, ScreenToWorld)
831 Перебор — for (const FExtenderDrawState& ExtenderDrawState : CachedExtenderDrawStates)
833   Перебор — for (const FSpatialPlotRegion& Region : ExtenderDrawState.Regions)
835     Объявляет — FBox2D ScreenBounds = Private::TransformBox2D(Region.Bounds, WorldToScreen);
836     Объявляет — FPaintGeometry Geo = AllottedGeometry.ToPaintGeometry(ScreenBounds.Max - ScreenBounds.Min, FSlateLayoutTransform(ScreenBounds.Min));
837     Вызывает FSlateDrawElement::MakeBox(OutDrawElements, LayerId, Geo, Brush, ESlateDrawEffect::None, Region.FillColor)
839     Объявляет — const FVector2f BottomLeft(ScreenBounds.Min);
840     Объявляет — const FVector2f TopRight(ScreenBounds.Max);
841     Объявляет — TArray<FVector2f> BorderPoints = { BottomLeft, FVector2f(BottomLeft.X, TopRight.Y), TopRight, FVector2f(TopRight.X, BottomLeft.Y), BottomLeft };
848     Вызывает FSlateDrawElement::MakeLines(OutDrawElements, LayerId + 1, AllottedGeometry.ToPaintGeometry(), BorderPoints, ESlateDrawEffect::None, Region.BorderColor)
851   Перебор — for (const FSpatialPlotMarker& Marker : ExtenderDrawState.Markers)
853     Объявляет — FVector2d ScreenPosition = WorldToScreen.TransformPoint(Marker.Position);
854     Объявляет — FPaintGeometry Geo = AllottedGeometry.ToPaintGeometry(FVector2f(Private::MarkerSize, Private::MarkerSize), FSlateLayoutTransform(ScreenPosition - FVector2D(Private::MarkerSize * 0.5f, Private::MarkerSize * 0.5f)));
855     Вызывает FSlateDrawElement::MakeBox(OutDrawElements, LayerId + 2, Geo, Brush, ESlateDrawEffect::None, Marker.Color)
859 Возвращает LayerId + 3
```

<a id="sym-977237"></a>

## UE::Insights::SpatialProfiler::SSpatialPlotView::PaintLegends

Source/Developer/TraceInsights/Private/Insights/SpatialProfiler/Widgets/SSpatialPlotView.cpp, строка 862 · function

```
int32 UE::Insights::SpatialProfiler::SSpatialPlotView::PaintLegends(const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId) const
```

AST · строки 862–1030

```
865 Объявляет — TArray<const FSpatialPlotLegend*> Legends;
866 Перебор — for (const FExtenderDrawState& DrawState : CachedExtenderDrawStates)
868   Если (DrawState.Legend.IsSet())
870     Вызывает Legends.Add(&DrawState.Legend.GetValue())
874 Если (Legends.IsEmpty())
876   Возвращает LayerId
879 Объявляет — const FSlateBrush* WhiteBrush = FAppStyle::Get().GetBrush("WhiteBrush");
880 Объявляет — const FSlateFontInfo Font = FAppStyle::Get().GetFontStyle("SmallFont");
881 Объявляет — const FSlateFontInfo BoldFont = FAppStyle::Get().GetFontStyle("SmallFontBold");
882 Объявляет — const TSharedRef<FSlateFontMeasure> FontMeasure = FSlateApplication::Get().GetRenderer()->GetFontMeasureService();
883 Объявляет — const float FontScale = AllottedGeometry.Scale;
885 Объявляет — constexpr float Padding = 6.0f;
886 Объявляет — constexpr float SwatchSize = 12.0f;
887 Объявляет — constexpr float SwatchGap = 4.0f;
888 Объявляет — constexpr float LineHeight = 16.0f;
889 Объявляет — constexpr float TitleHeight = 16.0f;
890 Объявляет — constexpr float TitleContentGap = 4.0f;
891 Объявляет — constexpr float GradientBarWidth = 16.0f;
892 Объявляет — constexpr float GradientBarHeight = 100.0f;
893 Объявляет — constexpr float GradientLabelGap = 4.0f;
894 Объявляет — constexpr float SectionSeparator = 6.0f;
897 Объявляет — float TotalHeight = Padding;
898 Объявляет — float MaxWidth = 0.0f;
900 Цикл — for (int32 LegendIdx = 0; LegendIdx < Legends.Num(); ++LegendIdx)
902   Объявляет — const FSpatialPlotLegend& Legend = *Legends[LegendIdx];
904   Если (LegendIdx > 0)
906     Обновляет TotalHeight операцией += с SectionSeparator
910   Объявляет — const FVector2D TitleSize = FontMeasure->Measure(Legend.Title.ToString(), BoldFont, FontScale) / FontScale;
911   Записывает в MaxWidth значение FMath::Max(MaxWidth, Padding + static_cast<float>(TitleSize.X) + Padding)
912   Обновляет TotalHeight операцией += с TitleHeight + TitleContentGap
914   Если (Legend.Type == ESpatialPlotLegendType::Discrete)
916     Перебор — for (const FSpatialPlotLegendEntry& Entry : Legend.Entries)
918       Объявляет — const FString LabelStr = Entry.Label.ToString();
919       Объявляет — const FVector2D LabelSize = FontMeasure->Measure(LabelStr, Font, FontScale) / FontScale;
920       Записывает в MaxWidth значение FMath::Max(MaxWidth, Padding + SwatchSize + SwatchGap + static_cast<float>(LabelSize.X) + Padding)
921       Обновляет TotalHeight операцией += с LineHeight
924   Иначе
926     Если (Legend.Entries.Num() >= 2)
928       Объявляет — float MaxLabelWidth = 0.0f;
929       Перебор — for (const FSpatialPlotLegendEntry& Entry : Legend.Entries)
931         Если (!Entry.Label.IsEmpty())
933           Объявляет — const FString LabelStr = Entry.Label.ToString();
934           Объявляет — const FVector2D LabelSize = FontMeasure->Measure(LabelStr, Font, FontScale) / FontScale;
935           Записывает в MaxLabelWidth значение FMath::Max(MaxLabelWidth, static_cast<float>(LabelSize.X))
938       Записывает в MaxWidth значение FMath::Max(MaxWidth, Padding + GradientBarWidth + GradientLabelGap + MaxLabelWidth + Padding)
939       Обновляет TotalHeight операцией += с GradientBarHeight
943 Обновляет TotalHeight операцией += с Padding
946 Объявляет — const FVector2D WidgetSize = AllottedGeometry.GetLocalSize();
947 Объявляет — const float BoxX = Padding;
948 Объявляет — const float BoxY = static_cast<float>(WidgetSize.Y) - TotalHeight - Padding;
951 Объявляет — const FLinearColor BackgroundColor(0.05f, 0.05f, 0.05f, 0.85f);
952 Вызывает FSlateDrawElement::MakeBox(OutDrawElements, LayerId, AllottedGeometry.ToPaintGeometry(FVector2D(MaxWidth, TotalHeight), FSlateLayoutTransform(FVector2D(BoxX, BoxY))), WhiteBrush, ESlateDrawEffect::None, BackgroundColor)
953 Операция — LayerId++
956 Объявляет — float CursorY = BoxY + Padding;
958 Цикл — for (int32 LegendIdx = 0; LegendIdx < Legends.Num(); ++LegendIdx)
960   Объявляет — const FSpatialPlotLegend& Legend = *Legends[LegendIdx];
962   Если (LegendIdx > 0)
965     Объявляет — const FLinearColor SeparatorColor(0.3f, 0.3f, 0.3f, 0.6f);
966     Вызывает FSlateDrawElement::MakeBox(OutDrawElements, LayerId, AllottedGeometry.ToPaintGeometry(FVector2D(MaxWidth - 2.0f * Padding, 1.0f), FSlateLayoutTransform(FVector2D(BoxX + Padding, CursorY + SectionSeparator * 0.5f - 0.5f))), WhiteBrush, ESlateDrawEffect::None, SeparatorColor)
967     Обновляет CursorY операцией += с SectionSeparator
971   Объявляет — const FLinearColor TitleColor(0.9f, 0.9f, 0.5f, 1.0f);
972   Вызывает FSlateDrawElement::MakeText(OutDrawElements, LayerId, AllottedGeometry.ToPaintGeometry(FSlateLayoutTransform(1.0f, FVector2D(BoxX + Padding, CursorY))), Legend.Title.ToString(), BoldFont, ESlateDrawEffect::None, TitleColor)
973   Обновляет CursorY операцией += с TitleHeight + TitleContentGap
975   Если (Legend.Type == ESpatialPlotLegendType::Discrete)
977     Перебор — for (const FSpatialPlotLegendEntry& Entry : Legend.Entries)
980       Объявляет — const float SwatchY = CursorY + (LineHeight - SwatchSize) * 0.5f;
981       Вызывает FSlateDrawElement::MakeBox(OutDrawElements, LayerId, AllottedGeometry.ToPaintGeometry(FVector2D(SwatchSize, SwatchSize), FSlateLayoutTransform(FVector2D(BoxX + Padding, SwatchY))), WhiteBrush, ESlateDrawEffect::None, Entry.Color)
984       Объявляет — const FLinearColor LabelColor(0.9f, 0.9f, 0.9f, 1.0f);
985       Вызывает FSlateDrawElement::MakeText(OutDrawElements, LayerId, AllottedGeometry.ToPaintGeometry(FSlateLayoutTransform(1.0f, FVector2D(BoxX + Padding + SwatchSize + SwatchGap, CursorY + 1.0f))), Entry.Label.ToString(), Font, ESlateDrawEffect::None, LabelColor)
987       Обновляет CursorY операцией += с LineHeight
990   Иначе
992     Если (Legend.Entries.Num() >= 2)
994       Объявляет — const float BarX = BoxX + Padding;
995       Объявляет — const float BarY = CursorY;
998       Объявляет — TArray<FSlateGradientStop> GradientStops;
999       Объявляет — const int32 NumStops = Legend.Entries.Num();
1000       Цикл — for (int32 StopIndex = 0; StopIndex < NumStops; ++StopIndex)
1002         Объявляет — const float StopY = GradientBarHeight * (static_cast<float>(StopIndex) / static_cast<float>(NumStops - 1));
1003         Вызывает GradientStops.Add(FSlateGradientStop(FVector2D(0.0f, StopY), Legend.Entries[StopIndex].Color))
1007       Вызывает FSlateDrawElement::MakeGradient(OutDrawElements, LayerId, AllottedGeometry.ToPaintGeometry(FVector2D(GradientBarWidth, GradientBarHeight), FSlateLayoutTransform(FVector2D(BarX, BarY))), GradientStops, Orient_Horizontal, ESlateDrawEffect::None)
1010       Объявляет — const FLinearColor LabelColor(0.9f, 0.9f, 0.9f, 1.0f);
1011       Объявляет — const float LabelX = BarX + GradientBarWidth + GradientLabelGap;
1012       Цикл — for (int32 StopIndex = 0; StopIndex < NumStops; ++StopIndex)
1014         Если (!Legend.Entries[StopIndex].Label.IsEmpty())
1016           Объявляет — const FString LabelStr = Legend.Entries[StopIndex].Label.ToString();
1017           Объявляет — const FVector2D LabelSize = FontMeasure->Measure(LabelStr, Font, FontScale) / FontScale;
1018           Объявляет — const float StopY = GradientBarHeight * (static_cast<float>(StopIndex) / static_cast<float>(NumStops - 1));
1019           Объявляет — const float LabelY = BarY + StopY - static_cast<float>(LabelSize.Y) * 0.5f;
1020           Вызывает FSlateDrawElement::MakeText(OutDrawElements, LayerId, AllottedGeometry.ToPaintGeometry(FSlateLayoutTransform(1.0f, FVector2D(LabelX, LabelY))), LabelStr, Font, ESlateDrawEffect::None, LabelColor)
1024       Обновляет CursorY операцией += с GradientBarHeight
1029 Возвращает LayerId + 1
```

<a id="sym-977238"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Developer/TraceInsights/Private/Insights/SpatialProfiler/Widgets/SSpatialPlotView.h, строка 15 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogSpatialPlotView,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-977239"></a>

## UE::Insights::SpatialProfiler::SSpatialPlotView::SSpatialPlotView

Source/Developer/TraceInsights/Private/Insights/SpatialProfiler/Widgets/SSpatialPlotView.h, строка 31 · prototype

```
UE::Insights::SpatialProfiler::SSpatialPlotView::SSpatialPlotView()
```

[Разбор связанной реализации](symbols-0978.md#sym-977202)

<a id="sym-977240"></a>

## UE::Insights::SpatialProfiler::SSpatialPlotView::SLATE_BEGIN_ARGS

Source/Developer/TraceInsights/Private/Insights/SpatialProfiler/Widgets/SSpatialPlotView.h, строка 34 · function

```
UE::Insights::SpatialProfiler::SSpatialPlotView::SLATE_BEGIN_ARGS(SSpatialPlotView)
```

Выполняет присваивание _Clipping из EWidgetClipping::ClipToBounds. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 34–37

```
36 Записывает в _Clipping значение EWidgetClipping::ClipToBounds
```

<a id="sym-977241"></a>

## UE::Insights::SpatialProfiler::SSpatialPlotView::SLATE_ATTRIBUTE

Source/Developer/TraceInsights/Private/Insights/SpatialProfiler/Widgets/SSpatialPlotView.h, строка 38 · prototype

```
UE::Insights::SpatialProfiler::SSpatialPlotView::SLATE_ATTRIBUTE(double,CurrentTraceTime)
```

[Одноимённые определения макроса](macros.md#macro-1805)

<a id="sym-977242"></a>

## UE::Insights::SpatialProfiler::SSpatialPlotView::SLATE_END_ARGS

Source/Developer/TraceInsights/Private/Insights/SpatialProfiler/Widgets/SSpatialPlotView.h, строка 39 · prototype

```
UE::Insights::SpatialProfiler::SSpatialPlotView::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-977243"></a>

## UE::Insights::SpatialProfiler::SSpatialPlotView::Reset

Source/Developer/TraceInsights/Private/Insights/SpatialProfiler/Widgets/SSpatialPlotView.h, строка 42 · prototype

```
void UE::Insights::SpatialProfiler::SSpatialPlotView::Reset(bool bIsFirstReset=false)
```

[Разбор связанной реализации](symbols-0978.md#sym-977205)

<a id="sym-977244"></a>

## UE::Insights::SpatialProfiler::SSpatialPlotView::OnPaint

Source/Developer/TraceInsights/Private/Insights/SpatialProfiler/Widgets/SSpatialPlotView.h, строка 47 · prototype

```
int32 UE::Insights::SpatialProfiler::SSpatialPlotView::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

[Разбор связанной реализации](symbols-0978.md#sym-977209)

Комментарий исходника

```
~ Begin SWidget interface
```

<a id="sym-977245"></a>

## UE::Insights::SpatialProfiler::SSpatialPlotView::OnMouseButtonDown

Source/Developer/TraceInsights/Private/Insights/SpatialProfiler/Widgets/SSpatialPlotView.h, строка 48 · prototype

```
FReply UE::Insights::SpatialProfiler::SSpatialPlotView::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & Event)
```

[Разбор связанной реализации](symbols-0978.md#sym-977210)

<a id="sym-977246"></a>

## UE::Insights::SpatialProfiler::SSpatialPlotView::OnMouseMove

Source/Developer/TraceInsights/Private/Insights/SpatialProfiler/Widgets/SSpatialPlotView.h, строка 49 · prototype

```
FReply UE::Insights::SpatialProfiler::SSpatialPlotView::OnMouseMove(const FGeometry & MyGeometry,const FPointerEvent & Event)
```

[Разбор связанной реализации](symbols-0978.md#sym-977211)

<a id="sym-977247"></a>

## UE::Insights::SpatialProfiler::SSpatialPlotView::OnMouseButtonUp

Source/Developer/TraceInsights/Private/Insights/SpatialProfiler/Widgets/SSpatialPlotView.h, строка 50 · prototype

```
FReply UE::Insights::SpatialProfiler::SSpatialPlotView::OnMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & Event)
```

[Разбор связанной реализации](symbols-0978.md#sym-977212)

<a id="sym-977248"></a>

## UE::Insights::SpatialProfiler::SSpatialPlotView::OnMouseWheel

Source/Developer/TraceInsights/Private/Insights/SpatialProfiler/Widgets/SSpatialPlotView.h, строка 51 · prototype

```
FReply UE::Insights::SpatialProfiler::SSpatialPlotView::OnMouseWheel(const FGeometry & MyGeometry,const FPointerEvent & Event)
```

[Разбор связанной реализации](symbols-0978.md#sym-977213)

<a id="sym-977249"></a>

## UE::Insights::SpatialProfiler::SSpatialPlotView::OnMouseLeave

Source/Developer/TraceInsights/Private/Insights/SpatialProfiler/Widgets/SSpatialPlotView.h, строка 52 · prototype

```
void UE::Insights::SpatialProfiler::SSpatialPlotView::OnMouseLeave(const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0978.md#sym-977215)

<a id="sym-977250"></a>

## UE::Insights::SpatialProfiler::SSpatialPlotView::OnMouseCaptureLost

Source/Developer/TraceInsights/Private/Insights/SpatialProfiler/Widgets/SSpatialPlotView.h, строка 53 · prototype

```
void UE::Insights::SpatialProfiler::SSpatialPlotView::OnMouseCaptureLost(const FCaptureLostEvent & CaptureLostEvent)
```

[Разбор связанной реализации](symbols-0978.md#sym-977214)

<a id="sym-977251"></a>

## UE::Insights::SpatialProfiler::SSpatialPlotView::OnCursorQuery

Source/Developer/TraceInsights/Private/Insights/SpatialProfiler/Widgets/SSpatialPlotView.h, строка 54 · prototype

```
FCursorReply UE::Insights::SpatialProfiler::SSpatialPlotView::OnCursorQuery(const FGeometry & MyGeometry,const FPointerEvent & CursorEvent) const
```

[Разбор связанной реализации](symbols-0978.md#sym-977216)

<a id="sym-977252"></a>

## UE::Insights::SpatialProfiler::SSpatialPlotView::Tick

Source/Developer/TraceInsights/Private/Insights/SpatialProfiler/Widgets/SSpatialPlotView.h, строка 55 · prototype

```
void UE::Insights::SpatialProfiler::SSpatialPlotView::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-0978.md#sym-977217)

<a id="sym-977253"></a>

## UE::Insights::SpatialProfiler::SSpatialPlotView::FSpatialViewState::ProduceTransforms

Source/Developer/TraceInsights/Private/Insights/SpatialProfiler/Widgets/SSpatialPlotView.h, строка 70 · prototype

```
void UE::Insights::SpatialProfiler::SSpatialPlotView::FSpatialViewState::ProduceTransforms(const FVector2f & InWidgetSize,FTransform2d & OutWorldToScreen,FTransform2d & OutScreenToWorld) const
```

[Разбор связанной реализации](symbols-0978.md#sym-977200)

Комментарий исходника

```
Build both transforms (world->screen and screen->world).
```

<a id="sym-977254"></a>

## UE::Insights::SpatialProfiler::SSpatialPlotView::PaintBackgroundImage

Source/Developer/TraceInsights/Private/Insights/SpatialProfiler/Widgets/SSpatialPlotView.h, строка 73 · prototype

```
int32 UE::Insights::SpatialProfiler::SSpatialPlotView::PaintBackgroundImage(const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId) const
```

[Разбор связанной реализации](symbols-0978.md#sym-977234)

<a id="sym-977255"></a>

## UE::Insights::SpatialProfiler::SSpatialPlotView::PaintGrid

Source/Developer/TraceInsights/Private/Insights/SpatialProfiler/Widgets/SSpatialPlotView.h, строка 74 · prototype

```
int32 UE::Insights::SpatialProfiler::SSpatialPlotView::PaintGrid(const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId) const
```

[Разбор связанной реализации](symbols-0978.md#sym-977235)

<a id="sym-977256"></a>

## UE::Insights::SpatialProfiler::SSpatialPlotView::PaintExtenders

Source/Developer/TraceInsights/Private/Insights/SpatialProfiler/Widgets/SSpatialPlotView.h, строка 75 · prototype

```
int32 UE::Insights::SpatialProfiler::SSpatialPlotView::PaintExtenders(const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId) const
```

[Разбор связанной реализации](symbols-0978.md#sym-977236)

<a id="sym-977257"></a>

## UE::Insights::SpatialProfiler::SSpatialPlotView::PaintLegends

Source/Developer/TraceInsights/Private/Insights/SpatialProfiler/Widgets/SSpatialPlotView.h, строка 76 · prototype

```
int32 UE::Insights::SpatialProfiler::SSpatialPlotView::PaintLegends(const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId) const
```

[Разбор связанной реализации](symbols-0978.md#sym-977237)

<a id="sym-977258"></a>

## UE::Insights::SpatialProfiler::SSpatialPlotView::GetExtenders

Source/Developer/TraceInsights/Private/Insights/SpatialProfiler/Widgets/SSpatialPlotView.h, строка 78 · prototype

```
TArray<ISpatialPlotViewExtender * > UE::Insights::SpatialProfiler::SSpatialPlotView::GetExtenders() const
```

[Разбор связанной реализации](symbols-0978.md#sym-977218)

<a id="sym-977259"></a>

## UE::Insights::SpatialProfiler::SSpatialPlotView::CacheExtenderDrawStates

Source/Developer/TraceInsights/Private/Insights/SpatialProfiler/Widgets/SSpatialPlotView.h, строка 89 · prototype

```
void UE::Insights::SpatialProfiler::SSpatialPlotView::CacheExtenderDrawStates(const TArray<ISpatialPlotViewExtender * > & InExtenders)
```

[Разбор связанной реализации](symbols-0978.md#sym-977222)

<a id="sym-977260"></a>

## UE::Insights::SpatialProfiler::SSpatialPlotView::AutoFrameToContent

Source/Developer/TraceInsights/Private/Insights/SpatialProfiler/Widgets/SSpatialPlotView.h, строка 90 · prototype

```
void UE::Insights::SpatialProfiler::SSpatialPlotView::AutoFrameToContent(const FGeometry & InAllottedGeometry)
```

[Разбор связанной реализации](symbols-0978.md#sym-977226)

<a id="sym-977261"></a>

## UE::Insights::SpatialProfiler::SSpatialPlotView::HitTestExtenderDrawState

Source/Developer/TraceInsights/Private/Insights/SpatialProfiler/Widgets/SSpatialPlotView.h, строка 91 · prototype

```
FSpatialPlotHitTestResult UE::Insights::SpatialProfiler::SSpatialPlotView::HitTestExtenderDrawState(const FExtenderDrawState & InExtenderDrawState,const FGeometry & InAllottedGeometry,const FPointerEvent & InMouseEvent) const
```

[Разбор связанной реализации](symbols-0978.md#sym-977227)

<a id="sym-977262"></a>

## UE::Insights::SpatialProfiler::SSpatialPlotView::UpdateTooltip

Source/Developer/TraceInsights/Private/Insights/SpatialProfiler/Widgets/SSpatialPlotView.h, строка 93 · prototype

```
void UE::Insights::SpatialProfiler::SSpatialPlotView::UpdateTooltip(const FGeometry & InAllottedGeometry,const FPointerEvent & InMouseEvent)
```

[Разбор связанной реализации](symbols-0978.md#sym-977228)

<a id="sym-977263"></a>

## UE::Insights::SpatialProfiler::SSpatialPlotView::ShowContextMenu

Source/Developer/TraceInsights/Private/Insights/SpatialProfiler/Widgets/SSpatialPlotView.h, строка 94 · prototype

```
void UE::Insights::SpatialProfiler::SSpatialPlotView::ShowContextMenu(const FGeometry & InAllottedGeometry,const FPointerEvent & InMouseEvent)
```

[Разбор связанной реализации](symbols-0978.md#sym-977229)

<a id="sym-977264"></a>

## UE::Insights::SpatialProfiler::SSpatialPlotView::SetExtenderVisible

Source/Developer/TraceInsights/Private/Insights/SpatialProfiler/Widgets/SSpatialPlotView.h, строка 97 · prototype

```
void UE::Insights::SpatialProfiler::SSpatialPlotView::SetExtenderVisible(FName InLayerName,bool bIsVisible)
```

[Разбор связанной реализации](symbols-0978.md#sym-977220)

<a id="sym-977265"></a>

## UE::Insights::SpatialProfiler::SSpatialPlotView::IsExtenderVisible

Source/Developer/TraceInsights/Private/Insights/SpatialProfiler/Widgets/SSpatialPlotView.h, строка 98 · prototype

```
bool UE::Insights::SpatialProfiler::SSpatialPlotView::IsExtenderVisible(FName InLayerName) const
```

[Разбор связанной реализации](symbols-0978.md#sym-977221)

<a id="sym-977266"></a>

## UE::Insights::SpatialProfiler::SSpatialPlotView::FindCachedExtenderDrawState

Source/Developer/TraceInsights/Private/Insights/SpatialProfiler/Widgets/SSpatialPlotView.h, строка 115 · prototype

```
const FExtenderDrawState * UE::Insights::SpatialProfiler::SSpatialPlotView::FindCachedExtenderDrawState(const ISpatialPlotViewExtender * InExtender) const
```

Реализация для этой записи пока не установлена.

<a id="sym-977267"></a>

## UE::Insights::SpatialProfiler::SSpatialPlotView::LoadBackgroundImage

Source/Developer/TraceInsights/Private/Insights/SpatialProfiler/Widgets/SSpatialPlotView.h, строка 128 · prototype

```
bool UE::Insights::SpatialProfiler::SSpatialPlotView::LoadBackgroundImage(const FString & InImagePath)
```

[Разбор связанной реализации](symbols-0978.md#sym-977207)

Комментарий исходника

```
Background image (minimap) state.
```

<a id="sym-977268"></a>

## UE::Insights::SpatialProfiler::SSpatialPlotView::ClearBackgroundImage

Source/Developer/TraceInsights/Private/Insights/SpatialProfiler/Widgets/SSpatialPlotView.h, строка 129 · prototype

```
void UE::Insights::SpatialProfiler::SSpatialPlotView::ClearBackgroundImage()
```

[Разбор связанной реализации](symbols-0978.md#sym-977208)

<a id="sym-977269"></a>

## UE::Insights::Private::CopyToClipboardImpl

Source/Developer/TraceInsights/Private/Insights/Table/ViewModels/TableCommands.cpp, строка 12 · function

```
void UE::Insights::Private::CopyToClipboardImpl(TSharedRef<FTable> Table,TArray<FBaseTreeNodePtr> SelectedNodes,TSharedPtr<ITableCellValueSorter> Sorter,ESortMode ColumnSortMode)
```

AST · строки 12–32

```
14 Если (SelectedNodes.Num() == 0)
16   Завершает вызов без значения
19 Объявляет — FString ClipboardText;
21 Если (Sorter.IsValid())
23   Вызывает Sorter->Sort(SelectedNodes, ColumnSortMode)
26 Вызывает Table->GetVisibleColumnsData(SelectedNodes, NAME_None, TEXT('\t'), true, ClipboardText)
28 Если (ClipboardText.Len() > 0)
30   Вызывает FPlatformApplicationMisc::ClipboardCopy(*ClipboardText)
```

<a id="sym-977270"></a>

## UE::Insights::Private::CopyNameToClipboardImpl

Source/Developer/TraceInsights/Private/Insights/Table/ViewModels/TableCommands.cpp, строка 34 · function

```
void UE::Insights::Private::CopyNameToClipboardImpl(TSharedRef<FTable> Table,TArray<FBaseTreeNodePtr> SelectedNodes,TSharedPtr<ITableCellValueSorter> Sorter,ESortMode ColumnSortMode)
```

AST · строки 34–58

```
36 Если (SelectedNodes.Num() == 0)
38   Завершает вызов без значения
41 Если (Sorter.IsValid())
43   Вызывает Sorter->Sort(SelectedNodes, ColumnSortMode)
46 Объявляет — FString ClipboardText = FString::JoinBy( SelectedNodes, TEXT("\n"), [](const FBaseTreeNodePtr& Node) { return Node->GetDisplayName().ToString(); });
54 Если (ClipboardText.Len() > 0)
56   Вызывает FPlatformApplicationMisc::ClipboardCopy(*ClipboardText)
```

<a id="sym-977271"></a>

## UE::Insights::Private::CopyNameToClipboardImpl::__anond52cb9130102

Source/Developer/TraceInsights/Private/Insights/Table/ViewModels/TableCommands.cpp, строка 50 · function

```
UE::Insights::Private::CopyNameToClipboardImpl::__anond52cb9130102(const FBaseTreeNodePtr& Node)
```

Лямбда AST · строки 50–52

```
49 Захват лямбды — []
51 Возвращает Node->GetDisplayName().ToString()
```

<a id="sym-977272"></a>

## UE::Insights::Private::ConvertNodes

Source/Developer/TraceInsights/Private/Insights/Table/ViewModels/TableCommands.h, строка 18 · function

```
TArray<FBaseTreeNodePtr> UE::Insights::Private::ConvertNodes(const TArray<TreeNodePtrType> & InNodes)
```

AST · строки 18–26

```
20 Объявляет — TArray<FBaseTreeNodePtr> BaseNodes;
21 Вызывает Algo::Transform(InNodes, BaseNodes, [](const TreeNodePtrType& Ptr) { return StaticCastSharedPtr<FBaseTreeNodePtr::ElementType>(Ptr); })
25 Возвращает BaseNodes
```

<a id="sym-977273"></a>

## UE::Insights::Private::ConvertNodes::__anon598681780102

Source/Developer/TraceInsights/Private/Insights/Table/ViewModels/TableCommands.h, строка 22 · function

```
UE::Insights::Private::ConvertNodes::__anon598681780102(const TreeNodePtrType& Ptr)
```

Лямбда AST · строки 22–24

```
21 Захват лямбды — []
23 Возвращает StaticCastSharedPtr<FBaseTreeNodePtr::ElementType>(Ptr)
```

<a id="sym-977274"></a>

## UE::Insights::Private::CopyToClipboardImpl

Source/Developer/TraceInsights/Private/Insights/Table/ViewModels/TableCommands.h, строка 28 · prototype

```
void UE::Insights::Private::CopyToClipboardImpl(TSharedRef<FTable> Table,TArray<FBaseTreeNodePtr> SelectedNodes,TSharedPtr<ITableCellValueSorter> Sorter,ESortMode ColumnSortMode)
```

[Разбор связанной реализации](symbols-0978.md#sym-977269)

<a id="sym-977275"></a>

## UE::Insights::Private::CopyNameToClipboardImpl

Source/Developer/TraceInsights/Private/Insights/Table/ViewModels/TableCommands.h, строка 29 · prototype

```
void UE::Insights::Private::CopyNameToClipboardImpl(TSharedRef<FTable> Table,TArray<FBaseTreeNodePtr> SelectedNodes,TSharedPtr<ITableCellValueSorter> Sorter,ESortMode ColumnSortMode)
```

[Разбор связанной реализации](symbols-0978.md#sym-977270)

<a id="sym-977276"></a>

## UE::Insights::CopyToClipboard

Source/Developer/TraceInsights/Private/Insights/Table/ViewModels/TableCommands.h, строка 34 · function

```
void UE::Insights::CopyToClipboard(TSharedRef<FTable> Table,const TArray<TreeNodePtrType> & SelectedNodes,TSharedPtr<ITableCellValueSorter> Sorter,ESortMode ColumnSortMode)
```

AST · строки 34–37

```
36 Вызывает Private::CopyToClipboardImpl(Table, Private::ConvertNodes(SelectedNodes), MoveTemp(Sorter), ColumnSortMode)
```

<a id="sym-977277"></a>

## UE::Insights::CopyNameToClipboard

Source/Developer/TraceInsights/Private/Insights/Table/ViewModels/TableCommands.h, строка 40 · function

```
void UE::Insights::CopyNameToClipboard(TSharedRef<FTable> Table,const TArray<TreeNodePtrType> & SelectedNodes,TSharedPtr<ITableCellValueSorter> Sorter,ESortMode ColumnSortMode)
```

AST · строки 40–43

```
42 Вызывает Private::CopyNameToClipboardImpl(Table, Private::ConvertNodes(SelectedNodes), MoveTemp(Sorter), ColumnSortMode)
```

<a id="sym-977278"></a>

## UE::Insights::SSessionTableTreeView::~SSessionTableTreeView

Source/Developer/TraceInsights/Private/Insights/Table/Widgets/SSessionTableTreeView.cpp, строка 17 · function

```
UE::Insights::SSessionTableTreeView::~SSessionTableTreeView()
```

AST · строки 17–26

```
20 Если (FInsightsManager::Get().IsValid())
22   Вызывает FInsightsManager::Get()->GetSessionChangedEvent().RemoveAll(this)
25 Вызывает Session.Reset()
```

<a id="sym-977279"></a>

## UE::Insights::SSessionTableTreeView::ConstructWidget

Source/Developer/TraceInsights/Private/Insights/Table/Widgets/SSessionTableTreeView.cpp, строка 30 · function

```
void UE::Insights::SSessionTableTreeView::ConstructWidget(TSharedPtr<FTable> InTablePtr)
```

AST · строки 30–42

```
32 Вызывает UE::Insights::STableTreeView::ConstructWidget(InTablePtr)
35 Вызывает FInsightsManager::Get()->GetSessionChangedEvent().AddSP(this, &SSessionTableTreeView::InsightsManager_OnSessionChanged)
38 Вызывает InsightsManager_OnSessionChanged()
40 Вызывает CreateGroupings()
41 Вызывает CreateSortings()
```

<a id="sym-977280"></a>

## UE::Insights::SSessionTableTreeView::InsightsManager_OnSessionChanged

Source/Developer/TraceInsights/Private/Insights/Table/Widgets/SSessionTableTreeView.cpp, строка 46 · function

```
void UE::Insights::SSessionTableTreeView::InsightsManager_OnSessionChanged()
```

AST · строки 46–58

```
48 Объявляет — TSharedPtr<const TraceServices::IAnalysisSession> NewSession = FInsightsManager::Get()->GetSession();
49 Если (NewSession != Session)
51   Записывает в Session значение NewSession
52   Вызывает Reset()
54 Иначе
56   Вызывает UpdateTree()
```

<a id="sym-977281"></a>

## UE::Insights::SSessionTableTreeView::ConstructWidget

Source/Developer/TraceInsights/Private/Insights/Table/Widgets/SSessionTableTreeView.h, строка 26 · prototype

```
void UE::Insights::SSessionTableTreeView::ConstructWidget(TSharedPtr<FTable> InTablePtr)
```

[Разбор связанной реализации](symbols-0978.md#sym-977279)

<a id="sym-977282"></a>

## UE::Insights::SSessionTableTreeView::InsightsManager_OnSessionChanged

Source/Developer/TraceInsights/Private/Insights/Table/Widgets/SSessionTableTreeView.h, строка 29 · prototype

```
void UE::Insights::SSessionTableTreeView::InsightsManager_OnSessionChanged()
```

[Разбор связанной реализации](symbols-0978.md#sym-977280)

Комментарий исходника

```
Called when the analysis session has changed.
```

<a id="sym-977283"></a>

## UE::Insights::TaskGraphProfiler::FTaskGraphProfilerManager::Get

Source/Developer/TraceInsights/Private/Insights/TaskGraphProfiler/TaskGraphProfilerManager.cpp, строка 43 · function

```
TSharedPtr<FTaskGraphProfilerManager> UE::Insights::TaskGraphProfiler::FTaskGraphProfilerManager::Get()
```

AST · строки 43–46

```
45 Возвращает FTaskGraphProfilerManager::Instance
```

<a id="sym-977284"></a>

## UE::Insights::TaskGraphProfiler::FTaskGraphProfilerManager::CreateInstance

Source/Developer/TraceInsights/Private/Insights/TaskGraphProfiler/TaskGraphProfilerManager.cpp, строка 50 · function

```
TSharedPtr<FTaskGraphProfilerManager> UE::Insights::TaskGraphProfiler::FTaskGraphProfilerManager::CreateInstance()
```

AST · строки 50–61

```
52 Вызывает ensure(!FTaskGraphProfilerManager::Instance.IsValid())
53 Если (FTaskGraphProfilerManager::Instance.IsValid())
55   Вызывает FTaskGraphProfilerManager::Instance.Reset()
58 Записывает в FTaskGraphProfilerManager::Instance значение MakeShared<FTaskGraphProfilerManager>(FInsightsManager::Get()->GetCommandList())
60 Возвращает FTaskGraphProfilerManager::Instance
```

<a id="sym-977285"></a>

## UE::Insights::TaskGraphProfiler::FTaskGraphProfilerManager::FTaskGraphProfilerManager

Source/Developer/TraceInsights/Private/Insights/TaskGraphProfiler/TaskGraphProfilerManager.cpp, строка 65 · function

```
UE::Insights::TaskGraphProfiler::FTaskGraphProfilerManager::FTaskGraphProfilerManager(TSharedRef<FUICommandList> InCommandList)
```

AST · строки 65–69

```
66 Инициализирует — : bIsInitialized(false) , bIsAvailable(false)
68 Пустое тело функции.
```

<a id="sym-977286"></a>

## UE::Insights::TaskGraphProfiler::FTaskGraphProfilerManager::Initialize

Source/Developer/TraceInsights/Private/Insights/TaskGraphProfiler/TaskGraphProfilerManager.cpp, строка 73 · function

```
void UE::Insights::TaskGraphProfiler::FTaskGraphProfilerManager::Initialize(IUnrealInsightsModule & InsightsModule)
```

AST · строки 73–96

```
75 Вызывает ensure(!bIsInitialized)
76 Если (bIsInitialized)
78   Завершает вызов без значения
80 Записывает в bIsInitialized значение true
82 Вызывает InitializeColorCode()
85 Записывает в OnTick значение FTickerDelegate::CreateSP(this, &FTaskGraphProfilerManager::Tick)
86 Записывает в OnTickHandle значение FTSTicker::GetCoreTicker().AddTicker(OnTick, 0.0f)
88 Объявляет — FOnRegisterMajorTabExtensions* TimingProfilerLayoutExtension = InsightsModule.FindMajorTabLayoutExtension(FInsightsManagerTabs::TimingProfilerTabId);
89 Если (TimingProfilerLayoutExtension)
91   Вызывает TimingProfilerLayoutExtension->AddRaw(this, &FTaskGraphProfilerManager::RegisterTimingProfilerLayoutExtensions)
94 Вызывает FInsightsManager::Get()->GetSessionChangedEvent().AddSP(this, &FTaskGraphProfilerManager::OnSessionChanged)
95 Вызывает OnSessionChanged()
```

<a id="sym-977287"></a>

## UE::Insights::TaskGraphProfiler::FTaskGraphProfilerManager::Shutdown

Source/Developer/TraceInsights/Private/Insights/TaskGraphProfiler/TaskGraphProfilerManager.cpp, строка 100 · function

```
void UE::Insights::TaskGraphProfiler::FTaskGraphProfilerManager::Shutdown()
```

AST · строки 100–114

```
102 Если (!bIsInitialized)
104   Завершает вызов без значения
106 Записывает в bIsInitialized значение false
108 Вызывает FInsightsManager::Get()->GetSessionChangedEvent().RemoveAll(this)
111 Вызывает FTSTicker::RemoveTicker(OnTickHandle)
113 Вызывает FTaskGraphProfilerManager::Instance.Reset()
```

<a id="sym-977288"></a>

## UE::Insights::TaskGraphProfiler::FTaskGraphProfilerManager::~FTaskGraphProfilerManager

Source/Developer/TraceInsights/Private/Insights/TaskGraphProfiler/TaskGraphProfilerManager.cpp, строка 118 · function

```
UE::Insights::TaskGraphProfiler::FTaskGraphProfilerManager::~FTaskGraphProfilerManager()
```

AST · строки 118–126

```
120 Вызывает ensure(!bIsInitialized)
122 Если (TaskTimingSharedState.IsValid())
124   Вызывает IModularFeatures::Get().UnregisterModularFeature(Timing::TimingViewExtenderFeatureName, TaskTimingSharedState.Get())
```

<a id="sym-977289"></a>

## UE::Insights::TaskGraphProfiler::FTaskGraphProfilerManager::RegisterMajorTabs

Source/Developer/TraceInsights/Private/Insights/TaskGraphProfiler/TaskGraphProfilerManager.cpp, строка 130 · function

```
void UE::Insights::TaskGraphProfiler::FTaskGraphProfilerManager::RegisterMajorTabs(IUnrealInsightsModule & InsightsModule)
```

AST · строки 130–132

```
131 Пустое тело функции.
```

<a id="sym-977290"></a>

## UE::Insights::TaskGraphProfiler::FTaskGraphProfilerManager::UnregisterMajorTabs

Source/Developer/TraceInsights/Private/Insights/TaskGraphProfiler/TaskGraphProfilerManager.cpp, строка 136 · function

```
void UE::Insights::TaskGraphProfiler::FTaskGraphProfilerManager::UnregisterMajorTabs()
```

AST · строки 136–138

```
137 Пустое тело функции.
```

<a id="sym-977291"></a>

## UE::Insights::TaskGraphProfiler::FTaskGraphProfilerManager::Tick

Source/Developer/TraceInsights/Private/Insights/TaskGraphProfiler/TaskGraphProfilerManager.cpp, строка 142 · function

```
bool UE::Insights::TaskGraphProfiler::FTaskGraphProfilerManager::Tick(float DeltaTime)
```

AST · строки 142–188

```
145 Если (!bIsAvailable && AvailabilityCheck.Tick())
147   Объявляет — bool bShouldBeAvailable = false;
149   Объявляет — TSharedPtr<const TraceServices::IAnalysisSession> Session = FInsightsManager::Get()->GetSession();
150   Если (Session.IsValid())
152     Объявляет — TraceServices::FAnalysisSessionReadScope SessionReadScope(*Session.Get());
154     Объявляет — const TraceServices::ITasksProvider* TasksProvider = TraceServices::ReadTasksProvider(*Session.Get());
155     Объявляет — TSharedPtr<FTabManager> TabManagerShared = TimingTabManager.Pin();
156     Если (TasksProvider && TasksProvider->GetNumTasks() > 0 && TabManagerShared.IsValid())
158       Объявляет — TSharedPtr<TimingProfiler::STimingView> TimingView = GetTimingView();
159       Если (!TimingView.IsValid())
161         Возвращает true
164       Записывает в bIsAvailable значение true
166       Если (!TaskTimingSharedState.IsValid())
168         Записывает в TaskTimingSharedState значение MakeShared<FTaskTimingSharedState>(TimingView.Get())
169         Вызывает IModularFeatures::Get().RegisterModularFeature(Timing::TimingViewExtenderFeatureName, TaskTimingSharedState.Get())
171       Вызывает TabManagerShared->TryInvokeTab(FTaskGraphProfilerTabs::TaskTableTreeViewTabID, true)
174     Если (Session->IsAnalysisComplete())
177       Вызывает AvailabilityCheck.Disable()
180   Иначе
183     Вызывает AvailabilityCheck.Disable()
187 Возвращает true
```

<a id="sym-977292"></a>

## UE::Insights::TaskGraphProfiler::FTaskGraphProfilerManager::OnSessionChanged

Source/Developer/TraceInsights/Private/Insights/TaskGraphProfiler/TaskGraphProfilerManager.cpp, строка 192 · function

```
void UE::Insights::TaskGraphProfiler::FTaskGraphProfilerManager::OnSessionChanged()
```

AST · строки 192–203

```
194 Записывает в bIsAvailable значение false
195 Если (FInsightsManager::Get()->GetSession().IsValid())
197   Вызывает AvailabilityCheck.Enable(0.5)
199 Иначе
201   Вызывает AvailabilityCheck.Disable()
```

<a id="sym-977293"></a>

## UE::Insights::TaskGraphProfiler::FTaskGraphProfilerManager::RegisterTimingProfilerLayoutExtensions

Source/Developer/TraceInsights/Private/Insights/TaskGraphProfiler/TaskGraphProfilerManager.cpp, строка 207 · function

```
void UE::Insights::TaskGraphProfiler::FTaskGraphProfilerManager::RegisterTimingProfilerLayoutExtensions(FInsightsMajorTabExtender & InOutExtender)
```

AST · строки 207–223

```
209 Записывает в TimingTabManager значение InOutExtender.GetTabManager()
211 Объявляет — FMinorTabConfig& MinorTabConfig = InOutExtender.AddMinorTabConfig();
212 Записывает в MinorTabConfig.TabId значение FTaskGraphProfilerTabs::TaskTableTreeViewTabID
213 Записывает в MinorTabConfig.TabLabel значение LOCTEXT("TaskTableTreeViewTabTitle", "Tasks")
214 Записывает в MinorTabConfig.TabTooltip значение LOCTEXT("TaskTableTreeViewTabTitleTooltip", "Opens the Task Table Tree View tab, that allows Task Graph profiling.")
215 Записывает в MinorTabConfig.TabIcon значение FSlateIcon(FInsightsStyle::GetStyleSetName(), "Icons.TasksView")
216 Записывает в MinorTabConfig.OnSpawnTab значение FOnSpawnTab::CreateRaw(this, &FTaskGraphProfilerManager::SpawnTab_TaskTableTreeView)
217 Записывает в MinorTabConfig.CanSpawnTab значение FCanSpawnTab::CreateRaw(this, &FTaskGraphProfilerManager::CanSpawnTab_TaskTableTreeView)
218 Записывает в MinorTabConfig.WorkspaceGroup значение InOutExtender.GetWorkspaceGroup()
220 Вызывает InOutExtender.GetLayoutExtender().ExtendLayout(FTimingProfilerTabs::StatsCountersID , ELayoutExtensionPosition::After , FTabManager::FTab(FTaskGraphProfilerTabs::TaskTableTreeViewTabID, ETabState::ClosedTab))
```

<a id="sym-977294"></a>

## UE::Insights::TaskGraphProfiler::FTaskGraphProfilerManager::SpawnTab_TaskTableTreeView

Source/Developer/TraceInsights/Private/Insights/TaskGraphProfiler/TaskGraphProfilerManager.cpp, строка 227 · function

```
TSharedRef<SDockTab> UE::Insights::TaskGraphProfiler::FTaskGraphProfilerManager::SpawnTab_TaskTableTreeView(const FSpawnTabArgs & Args)
```

AST · строки 227–245

```
229 Объявляет — TSharedRef<FTaskTable> TaskTable = MakeShared<FTaskTable>();
230 Вызывает TaskTable->Reset()
231 Вызывает TaskTable->SetDisplayName(LOCTEXT("TaskTableTreeViewTabTitle", "Tasks"))
233 Объявляет — const TSharedRef<SDockTab> DockTab = SNew(SDockTab) .ShouldAutosize(false) .TabRole(ETabRole::PanelTab) [ SAssignNew(TaskTableTreeView, STaskTableTreeView, TaskTable) ];
240 Вызывает RegisterOnWindowClosedEventHandle()
242 Вызывает DockTab->SetOnTabClosed(SDockTab::FOnTabClosedCallback::CreateRaw(this, &FTaskGraphProfilerManager::OnTaskTableTreeViewTabClosed))
244 Возвращает DockTab
```

<a id="sym-977295"></a>

## UE::Insights::TaskGraphProfiler::FTaskGraphProfilerManager::CanSpawnTab_TaskTableTreeView

Source/Developer/TraceInsights/Private/Insights/TaskGraphProfiler/TaskGraphProfilerManager.cpp, строка 249 · function

```
bool UE::Insights::TaskGraphProfiler::FTaskGraphProfilerManager::CanSpawnTab_TaskTableTreeView(const FSpawnTabArgs & Args)
```

AST · строки 249–252

```
251 Возвращает bIsAvailable
```

<a id="sym-977296"></a>

## UE::Insights::TaskGraphProfiler::FTaskGraphProfilerManager::OnTaskTableTreeViewTabClosed

Source/Developer/TraceInsights/Private/Insights/TaskGraphProfiler/TaskGraphProfilerManager.cpp, строка 256 · function

```
void UE::Insights::TaskGraphProfiler::FTaskGraphProfilerManager::OnTaskTableTreeViewTabClosed(TSharedRef<SDockTab> TabBeingClosed)
```

AST · строки 256–264

```
258 Если (TaskTableTreeView.IsValid())
260   Вызывает TaskTableTreeView->OnClose()
263 Вызывает TaskTableTreeView.Reset()
```

<a id="sym-977297"></a>

## UE::Insights::TaskGraphProfiler::FTaskGraphProfilerManager::ShowTaskRelations

Source/Developer/TraceInsights/Private/Insights/TaskGraphProfiler/TaskGraphProfilerManager.cpp, строка 268 · function

```
void UE::Insights::TaskGraphProfiler::FTaskGraphProfilerManager::ShowTaskRelations(const TraceServices::FTaskInfo * Task,const TraceServices::ITasksProvider * TasksProvider,const FThreadTrackEvent * InSelectedEvent)
```

AST · строки 268–319

```
270 Вызывает check(Task != nullptr)
272 Если (!GetShowAnyRelations())
274   Завершает вызов без значения
277 Объявляет — auto GetSingleTaskRelationsForAll = [this, TasksProvider, InSelectedEvent](const TArray< TraceServices::FTaskInfo::FRelationInfo>& Collection) { for (const TraceServices::FTaskInfo::FRelationInfo& Relation : Collection) { const TraceServices::FTaskInfo* Task = TasksProvider->TryGetTask(Relation.RelativeId); if (Task != nullptr) { GetSingleTaskTransitions(Task, TasksProvider, InSelectedEvent); } } };
289 Если (bShowCriticalPath)
291   Вызывает GetRelationsOnCriticalPath(Task)
293 Если (bShowTransitions)
295   Вызывает GetSingleTaskTransitions(Task, TasksProvider, InSelectedEvent)
297 Если (bShowConnections)
299   Вызывает GetSingleTaskConnections(Task, TasksProvider, InSelectedEvent)
301 Если (bShowPrerequisites)
303   Вызывает GetSingleTaskRelationsForAll(Task->Prerequisites)
305 Если (bShowSubsequents)
307   Вызывает GetSingleTaskRelationsForAll(Task->Subsequents)
309 Если (bShowParentTasks)
311   Вызывает GetSingleTaskRelationsForAll(Task->ParentTasks)
313 Если (bShowNestedTasks)
315   Вызывает GetSingleTaskRelationsForAll(Task->NestedTasks)
318 Вызывает OutputWarnings()
```

<a id="sym-977298"></a>

## UE::Insights::TaskGraphProfiler::FTaskGraphProfilerManager::ShowTaskRelations::__anon498ddc8e0102

Source/Developer/TraceInsights/Private/Insights/TaskGraphProfiler/TaskGraphProfilerManager.cpp, строка 278 · function

```
UE::Insights::TaskGraphProfiler::FTaskGraphProfilerManager::ShowTaskRelations::__anon498ddc8e0102(const TArray< TraceServices::FTaskInfo::FRelationInfo>& Collection)
```

Лямбда AST · строки 278–287

```
277 Захват лямбды — [this, TasksProvider, InSelectedEvent]
279 Перебор — for (const TraceServices::FTaskInfo::FRelationInfo& Relation : Collection)
281   Объявляет — const TraceServices::FTaskInfo* Task = TasksProvider->TryGetTask(Relation.RelativeId);
282   Если (Task != nullptr)
284     Вызывает GetSingleTaskTransitions(Task, TasksProvider, InSelectedEvent)
```

<a id="sym-977299"></a>

## UE::Insights::TaskGraphProfiler::FTaskGraphProfilerManager::GetSingleTaskTransitions

Source/Developer/TraceInsights/Private/Insights/TaskGraphProfiler/TaskGraphProfilerManager.cpp, строка 323 · function

```
void UE::Insights::TaskGraphProfiler::FTaskGraphProfilerManager::GetSingleTaskTransitions(const TraceServices::FTaskInfo * Task,const TraceServices::ITasksProvider * TasksProvider,const FThreadTrackEvent * InSelectedEvent)
```

AST · строки 323–347

```
325 Если (Task->CreatedTimestamp != Task->LaunchedTimestamp || Task->CreatedThreadId != Task->LaunchedThreadId)
327   Вызывает AddRelation(InSelectedEvent, Task->CreatedTimestamp, Task->CreatedThreadId, Task->LaunchedTimestamp, Task->LaunchedThreadId, ETaskEventType::Created)
330 Если (Task->LaunchedTimestamp != Task->ScheduledTimestamp || Task->LaunchedThreadId != Task->ScheduledThreadId)
332   Вызывает AddRelation(InSelectedEvent, Task->LaunchedTimestamp, Task->LaunchedThreadId, Task->ScheduledTimestamp, Task->ScheduledThreadId, ETaskEventType::Launched)
335 Объявляет — int32 ExecutionStartedDepth = GetDepthOfTaskExecution(Task->StartedTimestamp, Task->FinishedTimestamp, Task->StartedThreadId);
336 Вызывает AddRelation(InSelectedEvent, Task->ScheduledTimestamp, Task->ScheduledThreadId, -1, Task->StartedTimestamp, Task->StartedThreadId, ExecutionStartedDepth, ETaskEventType::Scheduled)
338 Если (Task->FinishedTimestamp != Task->CompletedTimestamp || Task->CompletedThreadId != Task->StartedThreadId)
340   Вызывает AddRelation(InSelectedEvent, Task->FinishedTimestamp, Task->StartedThreadId, ExecutionStartedDepth, Task->CompletedTimestamp, Task->CompletedThreadId, -1, ETaskEventType::Finished)
343 Если (Task->CompletedTimestamp != Task->DestroyedTimestamp || Task->CompletedThreadId != Task->DestroyedThreadId)
345   Вызывает AddRelation(InSelectedEvent, Task->CompletedTimestamp, Task->CompletedThreadId, Task->DestroyedTimestamp, Task->DestroyedThreadId, ETaskEventType::Completed)
```

<a id="sym-977300"></a>

## UE::Insights::TaskGraphProfiler::FTaskGraphProfilerManager::GetSingleTaskConnections

Source/Developer/TraceInsights/Private/Insights/TaskGraphProfiler/TaskGraphProfilerManager.cpp, строка 351 · function

```
void UE::Insights::TaskGraphProfiler::FTaskGraphProfilerManager::GetSingleTaskConnections(const TraceServices::FTaskInfo * Task,const TraceServices::ITasksProvider * TasksProvider,const FThreadTrackEvent * InSelectedEvent)
```

AST · строки 351–394

```
353 Объявляет — const int32 MaxTasksToShow = 30;
355 Объявляет — int32 NumPrerequisitesToShow = FMath::Min(Task->Prerequisites.Num(), MaxTasksToShow);
356 Цикл — for (int32 i = 0; i != NumPrerequisitesToShow; ++i)
358   Объявляет — const TraceServices::FTaskInfo* Prerequisite = TasksProvider->TryGetTask(Task->Prerequisites[i].RelativeId);
359   Вызывает check(Prerequisite != nullptr)
361   Вызывает AddRelation(InSelectedEvent, Prerequisite->FinishedTimestamp, Prerequisite->StartedThreadId, Task->StartedTimestamp, Task->StartedThreadId, ETaskEventType::PrerequisiteStarted)
364 Объявляет — int32 NumSubsequentsToShow = FMath::Min(Task->Subsequents.Num(), MaxTasksToShow);
365 Цикл — for (int32 i = 0; i != NumSubsequentsToShow; ++i)
367   Объявляет — const TraceServices::FTaskInfo* Subsequent = TasksProvider->TryGetTask(Task->Subsequents[i].RelativeId);
368   Вызывает check(Subsequent != nullptr)
370   Вызывает AddRelation(InSelectedEvent, Task->CompletedTimestamp, Task->CompletedThreadId, Subsequent->StartedTimestamp, Subsequent->StartedThreadId, ETaskEventType::SubsequentStarted)
373 Объявляет — int32 NumParentsToShow = FMath::Min(Task->ParentTasks.Num(), MaxTasksToShow);
374 Цикл — for (int32 i = 0; i != NumParentsToShow; ++i)
376   Объявляет — const TraceServices::FTaskInfo* ParentTask = TasksProvider->TryGetTask(Task->ParentTasks[i].RelativeId);
377   Вызывает check(ParentTask != nullptr)
379   Вызывает AddRelation(InSelectedEvent, Task->CompletedTimestamp, Task->CompletedThreadId, ParentTask->CompletedTimestamp, ParentTask->CompletedThreadId, ETaskEventType::ParentStarted)
382 Объявляет — int32 NumNestedToShow = FMath::Min(Task->NestedTasks.Num(), MaxTasksToShow);
383 Цикл — for (int32 i = 0; i != NumNestedToShow; ++i)
385   Объявляет — const TraceServices::FTaskInfo::FRelationInfo& RelationInfo = Task->NestedTasks[i];
386   Объявляет — const TraceServices::FTaskInfo* NestedTask = TasksProvider->TryGetTask(RelationInfo.RelativeId);
387   Вызывает check(NestedTask != nullptr)
389   Объявляет — int32 NestedExecutionStartedDepth = GetDepthOfTaskExecution(NestedTask->StartedTimestamp, NestedTask->FinishedTimestamp, NestedTask->StartedThreadId);
391   Вызывает AddRelation(InSelectedEvent, RelationInfo.Timestamp, Task->StartedThreadId, -1, NestedTask->StartedTimestamp, NestedTask->StartedThreadId, NestedExecutionStartedDepth, ETaskEventType::NestedStarted)
392   Вызывает AddRelation(InSelectedEvent, NestedTask->FinishedTimestamp, NestedTask->StartedThreadId, NestedExecutionStartedDepth, Task->CompletedTimestamp, Task->CompletedThreadId, -1, ETaskEventType::NestedCompleted)
```

<a id="sym-977301"></a>

## UE::Insights::TaskGraphProfiler::FTaskGraphProfilerManager::GetRelationsOnCriticalPath

Source/Developer/TraceInsights/Private/Insights/TaskGraphProfiler/TaskGraphProfilerManager.cpp, строка 398 · function

```
void UE::Insights::TaskGraphProfiler::FTaskGraphProfilerManager::GetRelationsOnCriticalPath(const TraceServices::FTaskInfo * Task)
```

AST · строки 398–431

```
400 Объявляет — TSharedPtr<const TraceServices::IAnalysisSession> Session = FInsightsManager::Get()->GetSession();
401 Если (!Session.IsValid())
403   Завершает вызов без значения
406 Объявляет — TArray<FTaskGraphRelation> Relations;
408 Объявляет — TraceServices::FAnalysisSessionReadScope SessionReadScope(*Session.Get());
410 Объявляет — const TraceServices::ITasksProvider* TasksProvider = TraceServices::ReadTasksProvider(*Session.Get());
412 Если (TasksProvider == nullptr)
414   Завершает вызов без значения
417 Объявляет — TSharedPtr<TimingProfiler::STimingView> TimingView = GetTimingView();
418 Если (!TimingView.IsValid())
420   Завершает вызов без значения
423 Вызывает GetRelationsOnCriticalPathAscendingRec(Task, TasksProvider, Relations)
424 Вызывает GetRelationsOnCriticalPathDescendingRec(Task, TasksProvider, Relations)
427 Перебор — for (FTaskGraphRelation& Relation : Relations)
429   Вызывает AddRelation(nullptr, Relation.GetSourceTime(), Relation.GetSourceThreadId(), Relation.GetSourceDepth(), Relation.GetTargetTime(), Relation.GetTargetThreadId(), Relation.GetTargetDepth(), ETaskEventType::CriticalPath)
```

<a id="sym-977302"></a>

## UE::Insights::TaskGraphProfiler::FTaskGraphProfilerManager::ShowTaskRelations

Source/Developer/TraceInsights/Private/Insights/TaskGraphProfiler/TaskGraphProfilerManager.cpp, строка 435 · function

```
void UE::Insights::TaskGraphProfiler::FTaskGraphProfilerManager::ShowTaskRelations(const FThreadTrackEvent * InSelectedEvent,uint32 ThreadId)
```

AST · строки 435–459

```
437 Объявляет — TSharedPtr<const TraceServices::IAnalysisSession> Session = FInsightsManager::Get()->GetSession();
438 Если (!Session.IsValid())
440   Завершает вызов без значения
443 Объявляет — TraceServices::FAnalysisSessionReadScope SessionReadScope(*Session.Get());
445 Объявляет — const TraceServices::ITasksProvider* TasksProvider = TraceServices::ReadTasksProvider(*Session.Get());
447 Если (TasksProvider == nullptr)
449   Завершает вызов без значения
452 Объявляет — const TraceServices::FTaskInfo* Task = TasksProvider->TryGetTask(ThreadId, InSelectedEvent->GetStartTime());
453 Вызывает ClearTaskRelations()
455 Если (Task != nullptr)
457   Вызывает ShowTaskRelations(Task, TasksProvider, InSelectedEvent)
```

<a id="sym-977303"></a>

## UE::Insights::TaskGraphProfiler::FTaskGraphProfilerManager::ShowTaskRelations

Source/Developer/TraceInsights/Private/Insights/TaskGraphProfiler/TaskGraphProfilerManager.cpp, строка 463 · function

```
void UE::Insights::TaskGraphProfiler::FTaskGraphProfilerManager::ShowTaskRelations(TaskTrace::FId TaskId)
```

AST · строки 463–487

```
465 Объявляет — TSharedPtr<const TraceServices::IAnalysisSession> Session = FInsightsManager::Get()->GetSession();
466 Если (!Session.IsValid())
468   Завершает вызов без значения
471 Объявляет — TraceServices::FAnalysisSessionReadScope SessionReadScope(*Session.Get());
473 Объявляет — const TraceServices::ITasksProvider* TasksProvider = TraceServices::ReadTasksProvider(*Session.Get());
475 Если (TasksProvider == nullptr)
477   Завершает вызов без значения
480 Объявляет — const TraceServices::FTaskInfo* Task = TasksProvider->TryGetTask(TaskId);
481 Вызывает ClearTaskRelations()
483 Если (Task != nullptr)
485   Вызывает ShowTaskRelations(Task, TasksProvider, nullptr)
```

<a id="sym-977304"></a>

## UE::Insights::TaskGraphProfiler::FTaskGraphProfilerManager::OnWindowClosedEvent

Source/Developer/TraceInsights/Private/Insights/TaskGraphProfiler/TaskGraphProfilerManager.cpp, строка 491 · function

```
void UE::Insights::TaskGraphProfiler::FTaskGraphProfilerManager::OnWindowClosedEvent()
```

AST · строки 491–510

```
493 Вызывает OnWindowClosedEventHandle.Reset()
495 Если (TaskTableTreeView.IsValid())
497   Вызывает TaskTableTreeView->OnClose()
500 Объявляет — TSharedPtr<FTabManager> TimingTabManagerSharedPtr = TimingTabManager.Pin();
502 Если (TimingTabManagerSharedPtr.IsValid())
504   Объявляет — TSharedPtr<SDockTab> Tab = TimingTabManagerSharedPtr->FindExistingLiveTab(FTaskGraphProfilerTabs::TaskTableTreeViewTabID);
505   Если (Tab.IsValid())
507     Вызывает Tab->RequestCloseTab()
```

<a id="sym-977305"></a>

## UE::Insights::TaskGraphProfiler::FTaskGraphProfilerManager::InitializeColorCode

Source/Developer/TraceInsights/Private/Insights/TaskGraphProfiler/TaskGraphProfilerManager.cpp, строка 514 · function

```
void UE::Insights::TaskGraphProfiler::FTaskGraphProfilerManager::InitializeColorCode()
```

AST · строки 514–536

```
516 Объявляет — auto ToLiniarColorNoAlpha = [](uint32 Value) { const float R = static_cast<float>((Value & 0xFF000000) >> 24) / 255.0f; const float G = static_cast<float>((Value & 0x00FF0000) >> 16) / 255.0f; const float B = static_cast<float>((Value & 0x0000FF00) >> 8) / 255.0f; return FLinearColor(R, G, B); };
524 Записывает в ColorCode[static_cast<uint32>(ETaskEventType::Created)] значение ToLiniarColorNoAlpha(0xFFDC1AFF)
525 Записывает в ColorCode[static_cast<uint32>(ETaskEventType::Launched)] значение ToLiniarColorNoAlpha(0x8BC24AFF)
526 Записывает в ColorCode[static_cast<uint32>(ETaskEventType::Scheduled)] значение ToLiniarColorNoAlpha(0x26BBFFFF)
527 Записывает в ColorCode[static_cast<uint32>(ETaskEventType::Started)] значение ToLiniarColorNoAlpha(0xFF0000FF)
528 Записывает в ColorCode[static_cast<uint32>(ETaskEventType::Finished)] значение ToLiniarColorNoAlpha(0xFFDC1AFF)
529 Записывает в ColorCode[static_cast<uint32>(ETaskEventType::Completed)] значение ToLiniarColorNoAlpha(0xFE9B07FF)
530 Записывает в ColorCode[static_cast<uint32>(ETaskEventType::PrerequisiteStarted)] значение ToLiniarColorNoAlpha(0xFF729CFF)
531 Записывает в ColorCode[static_cast<uint32>(ETaskEventType::ParentStarted)] значение ToLiniarColorNoAlpha(0xB68F55FF)
532 Записывает в ColorCode[static_cast<uint32>(ETaskEventType::NestedStarted)] значение ToLiniarColorNoAlpha(0xB68F55FF)
533 Записывает в ColorCode[static_cast<uint32>(ETaskEventType::SubsequentStarted)] значение ToLiniarColorNoAlpha(0xFE9B07FF)
534 Записывает в ColorCode[static_cast<uint32>(ETaskEventType::NestedCompleted)] значение ToLiniarColorNoAlpha(0x804D39FF)
535 Записывает в ColorCode[static_cast<uint32>(ETaskEventType::CriticalPath)] значение ToLiniarColorNoAlpha(0xA139BFFF)
```

<a id="sym-977306"></a>

## UE::Insights::TaskGraphProfiler::FTaskGraphProfilerManager::InitializeColorCode::__anon498ddc8e0202

Source/Developer/TraceInsights/Private/Insights/TaskGraphProfiler/TaskGraphProfilerManager.cpp, строка 517 · function

```
UE::Insights::TaskGraphProfiler::FTaskGraphProfilerManager::InitializeColorCode::__anon498ddc8e0202(uint32 Value)
```

Лямбда AST · строки 517–522

```
516 Захват лямбды — []
518 Объявляет — const float R = static_cast<float>((Value & 0xFF000000) >> 24) / 255.0f;
519 Объявляет — const float G = static_cast<float>((Value & 0x00FF0000) >> 16) / 255.0f;
520 Объявляет — const float B = static_cast<float>((Value & 0x0000FF00) >> 8) / 255.0f;
521 Возвращает FLinearColor(R, G, B)
```

<a id="sym-977307"></a>

## UE::Insights::TaskGraphProfiler::FTaskGraphProfilerManager::GetColorForTaskEvent

Source/Developer/TraceInsights/Private/Insights/TaskGraphProfiler/TaskGraphProfilerManager.cpp, строка 540 · function

```
FLinearColor UE::Insights::TaskGraphProfiler::FTaskGraphProfilerManager::GetColorForTaskEvent(ETaskEventType InEvent)
```

AST · строки 540–544

```
542 Вызывает check(InEvent < ETaskEventType::NumTaskEventTypes)
543 Возвращает ColorCode[static_cast<uint32>(InEvent)]
```

<a id="sym-977308"></a>

## UE::Insights::TaskGraphProfiler::FTaskGraphProfilerManager::GetColorForTaskEventAsPackedARGB

Source/Developer/TraceInsights/Private/Insights/TaskGraphProfiler/TaskGraphProfilerManager.cpp, строка 548 · function

```
uint32 UE::Insights::TaskGraphProfiler::FTaskGraphProfilerManager::GetColorForTaskEventAsPackedARGB(ETaskEventType InEvent)
```

AST · строки 548–551

```
550 Возвращает GetColorForTaskEvent(InEvent).ToFColor(false).ToPackedARGB()
```

<a id="sym-977309"></a>

## UE::Insights::TaskGraphProfiler::FTaskGraphProfilerManager::AddRelation

Source/Developer/TraceInsights/Private/Insights/TaskGraphProfiler/TaskGraphProfilerManager.cpp, строка 555 · function

```
void UE::Insights::TaskGraphProfiler::FTaskGraphProfilerManager::AddRelation(const FThreadTrackEvent * InSelectedEvent,double SourceTimestamp,uint32 SourceThreadId,double TargetTimestamp,uint32 TargetThreadId,ETaskEventType Type)
```

Передаёт управление AddRelation с аргументами InSelectedEvent, SourceTimestamp, SourceThreadId, -1, TargetTimestamp, TargetThreadId, -1, Type. Сам вызов записан как отдельная инструкция.

AST · строки 555–558

```
557 Вызывает AddRelation(InSelectedEvent, SourceTimestamp, SourceThreadId, -1, TargetTimestamp, TargetThreadId, -1, Type)
```

<a id="sym-977310"></a>

## UE::Insights::TaskGraphProfiler::FTaskGraphProfilerManager::AddRelation

Source/Developer/TraceInsights/Private/Insights/TaskGraphProfiler/TaskGraphProfilerManager.cpp, строка 562 · function

```
void UE::Insights::TaskGraphProfiler::FTaskGraphProfilerManager::AddRelation(const FThreadTrackEvent * InSelectedEvent,double SourceTimestamp,uint32 SourceThreadId,int32 SourceDepth,double TargetTimestamp,uint32 TargetThreadId,int32 TargetDepth,ETaskEventType Type)
```

AST · строки 562–615

```
564 Если (SourceTimestamp == TraceServices::FTaskInfo::InvalidTimestamp || TargetTimestamp == TraceServices::FTaskInfo::InvalidTimestamp)
566   Завершает вызов без значения
569 Объявляет — TSharedPtr<TimingProfiler::STimingView> TimingView = GetTimingView();
570 Если (!TimingView.IsValid())
572   Завершает вызов без значения
575 Объявляет — TSharedPtr<TimingProfiler::FThreadTimingSharedState> ThreadSharedState = TimingView->GetThreadTimingSharedState();
577 Объявляет — TUniquePtr<ITimingEventRelation> Relation = MakeUnique<FTaskGraphRelation>(SourceTimestamp, SourceThreadId, TargetTimestamp, TargetThreadId, Type);
578 Объявляет — FTaskGraphRelation* TaskRelationPtr = StaticCast<FTaskGraphRelation*>(Relation.Get());
580 Если (!TaskRelationPtr->GetSourceTrack().IsValid())
582   Объявляет — TSharedPtr<const TimingProfiler::FCpuTimingTrack> Track = ThreadSharedState->GetCpuTrack(TaskRelationPtr->GetSourceThreadId());
583   Если (Track.IsValid())
585     Вызывает TaskRelationPtr->SetSourceTrack(Track)
586     Вызывает TaskRelationPtr->SetSourceDepth(GetRelationDisplayDepth(Track, TaskRelationPtr->GetSourceTime(), SourceDepth))
590 Если (!TaskRelationPtr->GetTargetTrack().IsValid())
593   Объявляет — TSharedPtr<const TimingProfiler::FCpuTimingTrack> Track = ThreadSharedState->GetCpuTrack(TaskRelationPtr->GetTargetThreadId());
594   Если (Track.IsValid())
596     Вызывает TaskRelationPtr->SetTargetTrack(Track)
597     Вызывает TaskRelationPtr->SetTargetDepth(GetRelationDisplayDepth(Track, TaskRelationPtr->GetTargetTime(), TargetDepth))
601 Если (TaskRelationPtr->GetSourceTrack().IsValid() && !TaskRelationPtr->GetSourceTrack()->IsVisible())
603   Вызывает HiddenTrackNames.Add(TaskRelationPtr->GetSourceTrack()->GetName())
606 Если (TaskRelationPtr->GetTargetTrack().IsValid() && !TaskRelationPtr->GetTargetTrack()->IsVisible())
608   Вызывает HiddenTrackNames.Add(TaskRelationPtr->GetTargetTrack()->GetName())
611 Если (TaskRelationPtr->GetSourceTrack().IsValid() && TaskRelationPtr->GetTargetTrack().IsValid())
613   Вызывает TimingView->AddRelation(Relation)
```

<a id="sym-977311"></a>

## UE::Insights::TaskGraphProfiler::FTaskGraphProfilerManager::GetRelationDisplayDepth

Source/Developer/TraceInsights/Private/Insights/TaskGraphProfiler/TaskGraphProfilerManager.cpp, строка 619 · function

```
int32 UE::Insights::TaskGraphProfiler::FTaskGraphProfilerManager::GetRelationDisplayDepth(TSharedPtr<const TimingProfiler::FThreadTimingTrack> Track,double Time,int32 KnownDepth)
```

AST · строки 619–630

```
621 Если (KnownDepth >= 0)
623   Возвращает KnownDepth
626 Записывает в KnownDepth значение Track->GetDepthAt(Time) - 1
629 Возвращает FMath::Max(KnownDepth, 0)
```

<a id="sym-977312"></a>

## UE::Insights::TaskGraphProfiler::FTaskGraphProfilerManager::ClearTaskRelations

Source/Developer/TraceInsights/Private/Insights/TaskGraphProfiler/TaskGraphProfilerManager.cpp, строка 634 · function

```
void UE::Insights::TaskGraphProfiler::FTaskGraphProfilerManager::ClearTaskRelations()
```

AST · строки 634–649

```
636 Объявляет — TSharedPtr<TimingProfiler::STimingView> TimingView = GetTimingView();
637 Если (!TimingView.IsValid())
639   Завершает вызов без значения
642 Объявляет — TArray<TUniquePtr<ITimingEventRelation>>& Relations = TimingView->EditCurrentRelations();
643 Вызывает Relations.RemoveAll([](TUniquePtr<ITimingEventRelation>& Relations) { return Relations->Is<FTaskGraphRelation>(); })
648 Вызывает HiddenTrackNames.Empty()
```

<a id="sym-977313"></a>

## UE::Insights::TaskGraphProfiler::FTaskGraphProfilerManager::ClearTaskRelations::__anon498ddc8e0302

Source/Developer/TraceInsights/Private/Insights/TaskGraphProfiler/TaskGraphProfilerManager.cpp, строка 644 · function

```
UE::Insights::TaskGraphProfiler::FTaskGraphProfilerManager::ClearTaskRelations::__anon498ddc8e0302(TUniquePtr<ITimingEventRelation>& Relations)
```

Лямбда AST · строки 644–646

```
643 Захват лямбды — []
645 Возвращает Relations->Is<FTaskGraphRelation>()
```

<a id="sym-977314"></a>

## UE::Insights::TaskGraphProfiler::FTaskGraphProfilerManager::GetDepthOfTaskExecution

Source/Developer/TraceInsights/Private/Insights/TaskGraphProfiler/TaskGraphProfilerManager.cpp, строка 653 · function

```
int32 UE::Insights::TaskGraphProfiler::FTaskGraphProfilerManager::GetDepthOfTaskExecution(double TaskStartedTime,double TaskFinishedTime,uint32 ThreadId)
```

AST · строки 653–707

```
655 Объявляет — int32 Depth = -1;
657 Объявляет — TSharedPtr<TimingProfiler::STimingView> TimingView = GetTimingView();
658 Если (!TimingView.IsValid())
660   Возвращает Depth
663 Объявляет — TSharedPtr<TimingProfiler::FThreadTimingSharedState> ThreadSharedState = TimingView->GetThreadTimingSharedState();
665 Объявляет — TSharedPtr<TimingProfiler::FCpuTimingTrack> Track = ThreadSharedState->GetCpuTrack(ThreadId);
667 Если (!Track.IsValid())
669   Возвращает Depth
672 Объявляет — TSharedPtr<const TraceServices::IAnalysisSession> Session = FInsightsManager::Get()->GetSession();
673 Если (Session.IsValid())
675   Объявляет — const TraceServices::ITimingProfilerProvider* TimingProfilerProvider = TraceServices::ReadTimingProfilerProvider(*Session.Get());
676   Если (TimingProfilerProvider)
678     Объявляет — TraceServices::FAnalysisSessionReadScope SessionReadScope(*Session.Get());
680     Вызывает TimingProfilerProvider->ReadTimeline(Track->GetTimelineIndex(), [TaskStartedTime, TaskFinishedTime, &Depth] (const TraceServices::ITimingProfilerProvider::Timeline& Timeline) { Timeline.EnumerateEventsDownSampled(TaskStartedTime, TaskFinishedTime, 0, [TaskStartedTime, &Depth] (bool IsEnter, double Time, const TraceServices::FTimingProfilerEvent& Event) { if (Time < TaskStartedTime) { check(IsEnter); ++Depth; return TraceServices::EEventEnumerate::Continue; } if (IsEnter) { ++Depth; } return TraceServices::EEventEnumerate::Stop; }); })
706 Возвращает Depth
```

<a id="sym-977315"></a>

## UE::Insights::TaskGraphProfiler::FTaskGraphProfilerManager::GetDepthOfTaskExecution::__anon498ddc8e0402

Source/Developer/TraceInsights/Private/Insights/TaskGraphProfiler/TaskGraphProfilerManager.cpp, строка 683 · function

```
UE::Insights::TaskGraphProfiler::FTaskGraphProfilerManager::GetDepthOfTaskExecution::__anon498ddc8e0402(const TraceServices::ITimingProfilerProvider::Timeline& Timeline)
```

Лямбда AST · строки 683–702

```
681 Захват лямбды — [TaskStartedTime, TaskFinishedTime, &Depth]
684 Вызывает Timeline.EnumerateEventsDownSampled(TaskStartedTime, TaskFinishedTime, 0, [TaskStartedTime, &Depth] (bool IsEnter, double Time, const TraceServices::FTimingProfilerEvent& Event) { if (Time < TaskStartedTime) { check(IsEnter); ++Depth; return TraceServices::EEventEnumerate::Continue; } if (IsEnter) { ++Depth; } return TraceServices::EEventEnumerate::Stop; })
```

<a id="sym-977316"></a>

## UE::Insights::TaskGraphProfiler::FTaskGraphProfilerManager::GetDepthOfTaskExecution::__anon498ddc8e0402::__anon498ddc8e0502

Source/Developer/TraceInsights/Private/Insights/TaskGraphProfiler/TaskGraphProfilerManager.cpp, строка 687 · function

```
UE::Insights::TaskGraphProfiler::FTaskGraphProfilerManager::GetDepthOfTaskExecution::__anon498ddc8e0402::__anon498ddc8e0502(bool IsEnter, double Time, const TraceServices::FTimingProfilerEvent& Event)
```

Лямбда AST · строки 687–701

```
685 Захват лямбды — [TaskStartedTime, &Depth]
688 Если (Time < TaskStartedTime)
690   Вызывает check(IsEnter)
691   Операция — ++Depth
692   Возвращает TraceServices::EEventEnumerate::Continue
695 Если (IsEnter)
697   Операция — ++Depth
700 Возвращает TraceServices::EEventEnumerate::Stop
```

<a id="sym-977317"></a>

## UE::Insights::TaskGraphProfiler::FTaskGraphProfilerManager::GetRelationsOnCriticalPathAscendingRec

Source/Developer/TraceInsights/Private/Insights/TaskGraphProfiler/TaskGraphProfilerManager.cpp, строка 711 · function

```
double UE::Insights::TaskGraphProfiler::FTaskGraphProfilerManager::GetRelationsOnCriticalPathAscendingRec(const TraceServices::FTaskInfo * Task,const TraceServices::ITasksProvider * TasksProvider,TArray<FTaskGraphRelation> & Relations)
```

AST · строки 711–761

```
713 Объявляет — double MaxChainDuration = 0;
714 Объявляет — int32 InitialRelationNum = Relations.Num();
715 Объявляет — const TraceServices::FTaskInfo* NextTaskInChain = nullptr;
717 Если (Task->Prerequisites.Num() > 0)
719   Объявляет — TArray<FTaskGraphRelation> AscendingRelations;
721   Перебор — for (const TraceServices::FTaskInfo::FRelationInfo& PrerequisiteTaskRelation : Task->Prerequisites)
723     Объявляет — const TraceServices::FTaskInfo* PrerequisiteTaskInfo = TasksProvider->TryGetTask(PrerequisiteTaskRelation.RelativeId);
724     Если (PrerequisiteTaskInfo != nullptr)
726       Объявляет — double ChainDuration = GetRelationsOnCriticalPathAscendingRec(PrerequisiteTaskInfo, TasksProvider, AscendingRelations);
727       Если (ChainDuration > MaxChainDuration)
729         Записывает в MaxChainDuration значение ChainDuration
730         Записывает в NextTaskInChain значение PrerequisiteTaskInfo
732         Если (Relations.Num() > InitialRelationNum)
734           Вызывает Relations.RemoveAt(InitialRelationNum, Relations.Num() - InitialRelationNum, EAllowShrinking::No)
737         Вызывает Relations.Append(AscendingRelations)
739       Вызывает AscendingRelations.Empty(AscendingRelations.Max())
744 Если (NextTaskInChain)
746   Объявляет — int32 SourceDepth = GetDepthOfTaskExecution(NextTaskInChain->StartedTimestamp, NextTaskInChain->FinishedTimestamp, NextTaskInChain->StartedThreadId);
747   Объявляет — int32 TargetDepth = GetDepthOfTaskExecution(Task->StartedTimestamp, Task->FinishedTimestamp, Task->StartedThreadId);
748   Объявляет — FTaskGraphRelation& NewRelation = Relations.Emplace_GetRef(NextTaskInChain->FinishedTimestamp, NextTaskInChain->StartedThreadId, Task->StartedTimestamp, Task->StartedThreadId, ETaskEventType::CriticalPath);
749   Вызывает NewRelation.SetSourceDepth(SourceDepth)
750   Вызывает NewRelation.SetTargetDepth(TargetDepth)
752 Иначе
754   Объявляет — int32 TargetDepth = GetDepthOfTaskExecution(Task->StartedTimestamp, Task->FinishedTimestamp, Task->StartedThreadId);
755   Объявляет — FTaskGraphRelation& NewRelation = Relations.Emplace_GetRef(Task->CreatedTimestamp, Task->CreatedThreadId, Task->StartedTimestamp, Task->StartedThreadId, ETaskEventType::CriticalPath);
756   Вызывает NewRelation.SetTargetDepth(TargetDepth)
759 Объявляет — double TaskDuration = Task->FinishedTimestamp - Task->StartedTimestamp;
760 Возвращает MaxChainDuration + TaskDuration
```

<a id="sym-977318"></a>

## UE::Insights::TaskGraphProfiler::FTaskGraphProfilerManager::GetRelationsOnCriticalPathDescendingRec

Source/Developer/TraceInsights/Private/Insights/TaskGraphProfiler/TaskGraphProfilerManager.cpp, строка 765 · function

```
double UE::Insights::TaskGraphProfiler::FTaskGraphProfilerManager::GetRelationsOnCriticalPathDescendingRec(const TraceServices::FTaskInfo * Task,const TraceServices::ITasksProvider * TasksProvider,TArray<FTaskGraphRelation> & Relations)
```

AST · строки 765–809

```
767 Объявляет — double MaxChainDuration = 0;
768 Объявляет — const TraceServices::FTaskInfo* NextTaskInChain = nullptr;
769 Объявляет — int32 InitialRelationNum = Relations.Num();
771 Если (Task->Subsequents.Num() > 0)
773   Объявляет — TArray<FTaskGraphRelation> DescendingRelations;
775   Перебор — for (const TraceServices::FTaskInfo::FRelationInfo& SubsequentTaskRelation : Task->Subsequents)
777     Объявляет — const TraceServices::FTaskInfo* SubsequentTaskInfo = TasksProvider->TryGetTask(SubsequentTaskRelation.RelativeId);
778     Если (SubsequentTaskInfo != nullptr)
780       Объявляет — double ChainDuration = GetRelationsOnCriticalPathDescendingRec(SubsequentTaskInfo, TasksProvider, DescendingRelations);
781       Если (ChainDuration > MaxChainDuration)
783         Записывает в MaxChainDuration значение ChainDuration
784         Записывает в NextTaskInChain значение SubsequentTaskInfo
786         Если (Relations.Num() > InitialRelationNum)
788           Вызывает Relations.RemoveAt(InitialRelationNum, Relations.Num() - InitialRelationNum, EAllowShrinking::No)
791         Вызывает Relations.Append(DescendingRelations)
793       Вызывает DescendingRelations.Empty(DescendingRelations.Max())
798 Если (NextTaskInChain)
800   Объявляет — int32 SourceDepth = GetDepthOfTaskExecution(Task->StartedTimestamp, Task->FinishedTimestamp, Task->StartedThreadId);
801   Объявляет — int32 TargetDepth = GetDepthOfTaskExecution(NextTaskInChain->StartedTimestamp, NextTaskInChain->FinishedTimestamp, NextTaskInChain->StartedThreadId);
802   Объявляет — FTaskGraphRelation& NewRelation = Relations.Emplace_GetRef(FTaskGraphRelation(Task->FinishedTimestamp, Task->StartedThreadId, NextTaskInChain->StartedTimestamp, NextTaskInChain->StartedThreadId, ETaskEventType::CriticalPath));
803   Вызывает NewRelation.SetSourceDepth(SourceDepth)
804   Вызывает NewRelation.SetTargetDepth(TargetDepth)
807 Объявляет — double TaskDuration = Task->FinishedTimestamp - Task->StartedTimestamp;
808 Возвращает MaxChainDuration + TaskDuration
```

<a id="sym-977319"></a>

## UE::Insights::TaskGraphProfiler::FTaskGraphProfilerManager::SelectTaskInTaskTable

Source/Developer/TraceInsights/Private/Insights/TaskGraphProfiler/TaskGraphProfilerManager.cpp, строка 813 · function

```
void UE::Insights::TaskGraphProfiler::FTaskGraphProfilerManager::SelectTaskInTaskTable(TaskTrace::FId InId)
```

AST · строки 813–819

```
815 Если (TaskTableTreeView.IsValid())
817   Вызывает TaskTableTreeView->SelectTaskEntry(InId)
```

<a id="sym-977320"></a>

## UE::Insights::TaskGraphProfiler::FTaskGraphProfilerManager::RegisterOnWindowClosedEventHandle

Source/Developer/TraceInsights/Private/Insights/TaskGraphProfiler/TaskGraphProfilerManager.cpp, строка 823 · function

```
void UE::Insights::TaskGraphProfiler::FTaskGraphProfilerManager::RegisterOnWindowClosedEventHandle()
```

AST · строки 823–837

```
825 Если (!OnWindowClosedEventHandle.IsValid())
827   Объявляет — using namespace UE::Insights::TimingProfiler;
829   Объявляет — TSharedPtr<STimingProfilerWindow> Window = FTimingProfilerManager::Get()->GetProfilerWindow();
830   Если (!Window.IsValid())
832     Завершает вызов без значения
835   Записывает в OnWindowClosedEventHandle значение Window->GetWindowClosedEvent().AddSP(this, &FTaskGraphProfilerManager::OnWindowClosedEvent)
```

<a id="sym-977321"></a>

## UE::Insights::TaskGraphProfiler::FTaskGraphProfilerManager::OutputWarnings

Source/Developer/TraceInsights/Private/Insights/TaskGraphProfiler/TaskGraphProfilerManager.cpp, строка 841 · function

```
void UE::Insights::TaskGraphProfiler::FTaskGraphProfilerManager::OutputWarnings()
```

AST · строки 841–885

```
843 Если (HiddenTrackNames.Num() == 0)
845   Завершает вызов без значения
848 Объявляет — TStringBuilder<256> TrackList;
850 Объявляет — constexpr int32 MaxListedTracks = 3;
851 Объявляет — int32 NumTracks = 0;
853 Перебор — for (FString TrackName : HiddenTrackNames)
855   Операция — ++NumTracks
856   Вызывает TrackList.Append(TrackName)
857   Вызывает TrackList.Append(TEXT(","))
859   Если (NumTracks >= MaxListedTracks)
861     Выходит из ближайшего цикла или switch — break;
865 Объявляет — int32 RemainingTracksNum = HiddenTrackNames.Num() - NumTracks;
866 Объявляет — FText WarningMessage;
867 Если (RemainingTracksNum > 0)
869   Записывает в WarningMessage значение FText::Format(LOCTEXT("RelationsOnMoreHiddenTracksWarningFmt", "Some task relations point to hidden tracks: {0} and {1} more."), FText::FromString(TrackList.ToString()), RemainingTracksNum)
873 Иначе
875   Вызывает TrackList.RemoveSuffix(1)
876   Записывает в WarningMessage значение FText::Format(LOCTEXT("RelationsOnHiddenTracksWarningFmt", "Some task relations point to hidden tracks: {0}."), FText::FromString(TrackList.ToString()))
880 Объявляет — using namespace UE::Insights::TimingProfiler;
881 Объявляет — FName LogListingName = FTimingProfilerManager::Get()->GetLogListingName();
882 Объявляет — FMessageLog ReportMessageLog(LogListingName);
883 Вызывает ReportMessageLog.Warning(WarningMessage)
884 Вызывает ReportMessageLog.Notify()
```

<a id="sym-977322"></a>

## UE::Insights::TaskGraphProfiler::FTaskGraphProfilerManager::GetTimingView

Source/Developer/TraceInsights/Private/Insights/TaskGraphProfiler/TaskGraphProfilerManager.cpp, строка 889 · function

```
TSharedPtr<TimingProfiler::STimingView> UE::Insights::TaskGraphProfiler::FTaskGraphProfilerManager::GetTimingView()
```

AST · строки 889–894

```
891 Объявляет — using namespace UE::Insights::TimingProfiler;
892 Объявляет — TSharedPtr<STimingProfilerWindow> Window = FTimingProfilerManager::Get()->GetProfilerWindow();
893 Возвращает Window.IsValid() ? Window->GetTimingView() : nullptr
```

<a id="sym-977323"></a>

## UE::Insights::TaskGraphProfiler::FTaskGraphProfilerManager::FTaskGraphProfilerManager

Source/Developer/TraceInsights/Private/Insights/TaskGraphProfiler/TaskGraphProfilerManager.h, строка 77 · prototype

```
UE::Insights::TaskGraphProfiler::FTaskGraphProfilerManager::FTaskGraphProfilerManager(TSharedRef<FUICommandList> InCommandList)
```

[Разбор связанной реализации](symbols-0978.md#sym-977285)

Комментарий исходника

```
Creates the Task Graph Profiler manager, only one instance can exist.
```

<a id="sym-977324"></a>

## UE::Insights::TaskGraphProfiler::FTaskGraphProfilerManager::~FTaskGraphProfilerManager

Source/Developer/TraceInsights/Private/Insights/TaskGraphProfiler/TaskGraphProfilerManager.h, строка 80 · prototype

```
UE::Insights::TaskGraphProfiler::FTaskGraphProfilerManager::~FTaskGraphProfilerManager()
```

[Разбор связанной реализации](symbols-0978.md#sym-977288)

Комментарий исходника

```
Virtual destructor.
```

<a id="sym-977325"></a>

## UE::Insights::TaskGraphProfiler::FTaskGraphProfilerManager::CreateInstance

Source/Developer/TraceInsights/Private/Insights/TaskGraphProfiler/TaskGraphProfilerManager.h, строка 83 · prototype

```
TSharedPtr<FTaskGraphProfilerManager> UE::Insights::TaskGraphProfiler::FTaskGraphProfilerManager::CreateInstance()
```

[Разбор связанной реализации](symbols-0978.md#sym-977284)

Комментарий исходника

```
Creates an instance of the Task Graph Profiler manager.
```

<a id="sym-977326"></a>

## UE::Insights::TaskGraphProfiler::FTaskGraphProfilerManager::Get

Source/Developer/TraceInsights/Private/Insights/TaskGraphProfiler/TaskGraphProfilerManager.h, строка 92 · prototype

```
TSharedPtr<FTaskGraphProfilerManager> UE::Insights::TaskGraphProfiler::FTaskGraphProfilerManager::Get()
```

[Разбор связанной реализации](symbols-0978.md#sym-977283)

Комментарий исходника

```
@return the global instance of the Task Graph Profiler manager.
This is an internal singleton and cannot be used outside TraceInsights.
For external use:
    IUnrealInsightsModule& Module = FModuleManager::Get().LoadModuleChecked<IUnrealInsightsModule>("TraceInsights");
    Module.GetTaskGraphProfilerManager();
```

<a id="sym-977327"></a>

## UE::Insights::TaskGraphProfiler::FTaskGraphProfilerManager::Initialize

Source/Developer/TraceInsights/Private/Insights/TaskGraphProfiler/TaskGraphProfilerManager.h, строка 97 · prototype

```
void UE::Insights::TaskGraphProfiler::FTaskGraphProfilerManager::Initialize(IUnrealInsightsModule & InsightsModule)
```

[Разбор связанной реализации](symbols-0978.md#sym-977286)

<a id="sym-977328"></a>

## UE::Insights::TaskGraphProfiler::FTaskGraphProfilerManager::Shutdown

Source/Developer/TraceInsights/Private/Insights/TaskGraphProfiler/TaskGraphProfilerManager.h, строка 98 · prototype

```
void UE::Insights::TaskGraphProfiler::FTaskGraphProfilerManager::Shutdown()
```

[Разбор связанной реализации](symbols-0978.md#sym-977287)

<a id="sym-977329"></a>

## UE::Insights::TaskGraphProfiler::FTaskGraphProfilerManager::RegisterMajorTabs

Source/Developer/TraceInsights/Private/Insights/TaskGraphProfiler/TaskGraphProfilerManager.h, строка 99 · prototype

```
void UE::Insights::TaskGraphProfiler::FTaskGraphProfilerManager::RegisterMajorTabs(IUnrealInsightsModule & InsightsModule)
```

[Разбор связанной реализации](symbols-0978.md#sym-977289)

<a id="sym-977330"></a>

## UE::Insights::TaskGraphProfiler::FTaskGraphProfilerManager::UnregisterMajorTabs

Source/Developer/TraceInsights/Private/Insights/TaskGraphProfiler/TaskGraphProfilerManager.h, строка 100 · prototype

```
void UE::Insights::TaskGraphProfiler::FTaskGraphProfilerManager::UnregisterMajorTabs()
```

[Разбор связанной реализации](symbols-0978.md#sym-977290)

<a id="sym-977331"></a>

## UE::Insights::TaskGraphProfiler::FTaskGraphProfilerManager::OnWindowClosedEvent

Source/Developer/TraceInsights/Private/Insights/TaskGraphProfiler/TaskGraphProfilerManager.h, строка 101 · prototype

```
void UE::Insights::TaskGraphProfiler::FTaskGraphProfilerManager::OnWindowClosedEvent()
```

[Разбор связанной реализации](symbols-0978.md#sym-977304)

<a id="sym-977332"></a>

## UE::Insights::TaskGraphProfiler::FTaskGraphProfilerManager::SpawnTab_TaskTableTreeView

Source/Developer/TraceInsights/Private/Insights/TaskGraphProfiler/TaskGraphProfilerManager.h, строка 103 · prototype

```
TSharedRef<SDockTab> UE::Insights::TaskGraphProfiler::FTaskGraphProfilerManager::SpawnTab_TaskTableTreeView(const FSpawnTabArgs & Args)
```

[Разбор связанной реализации](symbols-0978.md#sym-977294)

<a id="sym-977333"></a>

## UE::Insights::TaskGraphProfiler::FTaskGraphProfilerManager::CanSpawnTab_TaskTableTreeView

Source/Developer/TraceInsights/Private/Insights/TaskGraphProfiler/TaskGraphProfilerManager.h, строка 104 · prototype

```
bool UE::Insights::TaskGraphProfiler::FTaskGraphProfilerManager::CanSpawnTab_TaskTableTreeView(const FSpawnTabArgs & Args)
```

[Разбор связанной реализации](symbols-0978.md#sym-977295)

<a id="sym-977334"></a>

## UE::Insights::TaskGraphProfiler::FTaskGraphProfilerManager::OnTaskTableTreeViewTabClosed

Source/Developer/TraceInsights/Private/Insights/TaskGraphProfiler/TaskGraphProfilerManager.h, строка 105 · prototype

```
void UE::Insights::TaskGraphProfiler::FTaskGraphProfilerManager::OnTaskTableTreeViewTabClosed(TSharedRef<SDockTab> TabBeingClosed)
```

[Разбор связанной реализации](symbols-0978.md#sym-977296)

<a id="sym-977335"></a>

## UE::Insights::TaskGraphProfiler::FTaskGraphProfilerManager::GetIsAvailable

Source/Developer/TraceInsights/Private/Insights/TaskGraphProfiler/TaskGraphProfilerManager.h, строка 108 · function

```
bool UE::Insights::TaskGraphProfiler::FTaskGraphProfilerManager::GetIsAvailable()
```

AST · строки 108–108

```
108 Возвращает bIsAvailable
```

<a id="sym-977336"></a>

## UE::Insights::TaskGraphProfiler::FTaskGraphProfilerManager::OnSessionChanged

Source/Developer/TraceInsights/Private/Insights/TaskGraphProfiler/TaskGraphProfilerManager.h, строка 110 · prototype

```
void UE::Insights::TaskGraphProfiler::FTaskGraphProfilerManager::OnSessionChanged()
```

[Разбор связанной реализации](symbols-0978.md#sym-977292)

<a id="sym-977337"></a>

## UE::Insights::TaskGraphProfiler::FTaskGraphProfilerManager::ShowTaskRelations

Source/Developer/TraceInsights/Private/Insights/TaskGraphProfiler/TaskGraphProfilerManager.h, строка 112 · prototype

```
void UE::Insights::TaskGraphProfiler::FTaskGraphProfilerManager::ShowTaskRelations(const FThreadTrackEvent * InSelectedEvent,uint32 ThreadId)
```

[Разбор связанной реализации](symbols-0978.md#sym-977302)

<a id="sym-977338"></a>

## UE::Insights::TaskGraphProfiler::FTaskGraphProfilerManager::ShowTaskRelations

Source/Developer/TraceInsights/Private/Insights/TaskGraphProfiler/TaskGraphProfilerManager.h, строка 113 · prototype

```
void UE::Insights::TaskGraphProfiler::FTaskGraphProfilerManager::ShowTaskRelations(TaskTrace::FId TaskId)
```

[Разбор связанной реализации](symbols-0978.md#sym-977303)

<a id="sym-977339"></a>

## UE::Insights::TaskGraphProfiler::FTaskGraphProfilerManager::AddRelation

Source/Developer/TraceInsights/Private/Insights/TaskGraphProfiler/TaskGraphProfilerManager.h, строка 114 · prototype

```
void UE::Insights::TaskGraphProfiler::FTaskGraphProfilerManager::AddRelation(const FThreadTrackEvent * InSelectedEvent,double SourceTimestamp,uint32 SourceThreadId,double TargetTimestamp,uint32 TargetThreadId,ETaskEventType Type)
```

[Разбор связанной реализации](symbols-0978.md#sym-977309)

<a id="sym-977340"></a>

## UE::Insights::TaskGraphProfiler::FTaskGraphProfilerManager::AddRelation

Source/Developer/TraceInsights/Private/Insights/TaskGraphProfiler/TaskGraphProfilerManager.h, строка 115 · prototype

```
void UE::Insights::TaskGraphProfiler::FTaskGraphProfilerManager::AddRelation(const FThreadTrackEvent * InSelectedEvent,double SourceTimestamp,uint32 SourceThreadId,int32 SourceDepth,double TargetTimestamp,uint32 TargetThreadId,int32 TargetDepth,ETaskEventType Type)
```

[Разбор связанной реализации](symbols-0978.md#sym-977310)

<a id="sym-977341"></a>

## UE::Insights::TaskGraphProfiler::FTaskGraphProfilerManager::ClearTaskRelations

Source/Developer/TraceInsights/Private/Insights/TaskGraphProfiler/TaskGraphProfilerManager.h, строка 116 · prototype

```
void UE::Insights::TaskGraphProfiler::FTaskGraphProfilerManager::ClearTaskRelations()
```

[Разбор связанной реализации](symbols-0978.md#sym-977312)

<a id="sym-977342"></a>

## UE::Insights::TaskGraphProfiler::FTaskGraphProfilerManager::GetColorForTaskEvent

Source/Developer/TraceInsights/Private/Insights/TaskGraphProfiler/TaskGraphProfilerManager.h, строка 117 · prototype

```
FLinearColor UE::Insights::TaskGraphProfiler::FTaskGraphProfilerManager::GetColorForTaskEvent(ETaskEventType InEvent)
```

[Разбор связанной реализации](symbols-0978.md#sym-977307)

<a id="sym-977343"></a>

## UE::Insights::TaskGraphProfiler::FTaskGraphProfilerManager::GetColorForTaskEventAsPackedARGB

Source/Developer/TraceInsights/Private/Insights/TaskGraphProfiler/TaskGraphProfilerManager.h, строка 118 · prototype

```
uint32 UE::Insights::TaskGraphProfiler::FTaskGraphProfilerManager::GetColorForTaskEventAsPackedARGB(ETaskEventType InEvent)
```

[Разбор связанной реализации](symbols-0978.md#sym-977308)

<a id="sym-977344"></a>

## UE::Insights::TaskGraphProfiler::FTaskGraphProfilerManager::GetTaskTimingSharedState

Source/Developer/TraceInsights/Private/Insights/TaskGraphProfiler/TaskGraphProfilerManager.h, строка 120 · function

```
TSharedPtr<FTaskTimingSharedState> UE::Insights::TaskGraphProfiler::FTaskGraphProfilerManager::GetTaskTimingSharedState()
```

AST · строки 120–120

```
120 Возвращает TaskTimingSharedState
```

<a id="sym-977345"></a>

## UE::Insights::TaskGraphProfiler::FTaskGraphProfilerManager::GetShowCriticalPath

Source/Developer/TraceInsights/Private/Insights/TaskGraphProfiler/TaskGraphProfilerManager.h, строка 122 · function

```
bool UE::Insights::TaskGraphProfiler::FTaskGraphProfilerManager::GetShowCriticalPath() const
```

AST · строки 122–122

```
122 Возвращает bShowCriticalPath
```

<a id="sym-977346"></a>

## UE::Insights::TaskGraphProfiler::FTaskGraphProfilerManager::SetShowCriticalPath

Source/Developer/TraceInsights/Private/Insights/TaskGraphProfiler/TaskGraphProfilerManager.h, строка 123 · function

```
void UE::Insights::TaskGraphProfiler::FTaskGraphProfilerManager::SetShowCriticalPath(bool bInValue)
```

Выполняет присваивание bShowCriticalPath из bInValue. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 123–123

```
123 Записывает в bShowCriticalPath значение bInValue
```

<a id="sym-977347"></a>

## UE::Insights::TaskGraphProfiler::FTaskGraphProfilerManager::GetShowTransitions

Source/Developer/TraceInsights/Private/Insights/TaskGraphProfiler/TaskGraphProfilerManager.h, строка 125 · function

```
bool UE::Insights::TaskGraphProfiler::FTaskGraphProfilerManager::GetShowTransitions() const
```

AST · строки 125–125

```
125 Возвращает bShowTransitions
```

<a id="sym-977348"></a>

## UE::Insights::TaskGraphProfiler::FTaskGraphProfilerManager::SetShowTransitions

Source/Developer/TraceInsights/Private/Insights/TaskGraphProfiler/TaskGraphProfilerManager.h, строка 126 · function

```
void UE::Insights::TaskGraphProfiler::FTaskGraphProfilerManager::SetShowTransitions(bool bInValue)
```

Выполняет присваивание bShowTransitions из bInValue. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 126–126

```
126 Записывает в bShowTransitions значение bInValue
```

<a id="sym-977349"></a>

## UE::Insights::TaskGraphProfiler::FTaskGraphProfilerManager::GetShowConnections

Source/Developer/TraceInsights/Private/Insights/TaskGraphProfiler/TaskGraphProfilerManager.h, строка 128 · function

```
bool UE::Insights::TaskGraphProfiler::FTaskGraphProfilerManager::GetShowConnections() const
```

AST · строки 128–128

```
128 Возвращает bShowConnections
```

<a id="sym-977350"></a>

## UE::Insights::TaskGraphProfiler::FTaskGraphProfilerManager::SetShowConnections

Source/Developer/TraceInsights/Private/Insights/TaskGraphProfiler/TaskGraphProfilerManager.h, строка 129 · function

```
void UE::Insights::TaskGraphProfiler::FTaskGraphProfilerManager::SetShowConnections(bool bInValue)
```

Выполняет присваивание bShowConnections из bInValue. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 129–129

```
129 Записывает в bShowConnections значение bInValue
```

<a id="sym-977351"></a>

## UE::Insights::TaskGraphProfiler::FTaskGraphProfilerManager::GetShowPrerequisites

Source/Developer/TraceInsights/Private/Insights/TaskGraphProfiler/TaskGraphProfilerManager.h, строка 131 · function

```
bool UE::Insights::TaskGraphProfiler::FTaskGraphProfilerManager::GetShowPrerequisites() const
```

AST · строки 131–131

```
131 Возвращает bShowPrerequisites
```

<a id="sym-977352"></a>

## UE::Insights::TaskGraphProfiler::FTaskGraphProfilerManager::SetShowPrerequisites

Source/Developer/TraceInsights/Private/Insights/TaskGraphProfiler/TaskGraphProfilerManager.h, строка 132 · function

```
void UE::Insights::TaskGraphProfiler::FTaskGraphProfilerManager::SetShowPrerequisites(bool bInValue)
```

Выполняет присваивание bShowPrerequisites из bInValue. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 132–132

```
132 Записывает в bShowPrerequisites значение bInValue
```

<a id="sym-977353"></a>

## UE::Insights::TaskGraphProfiler::FTaskGraphProfilerManager::GetShowSubsequents

Source/Developer/TraceInsights/Private/Insights/TaskGraphProfiler/TaskGraphProfilerManager.h, строка 134 · function

```
bool UE::Insights::TaskGraphProfiler::FTaskGraphProfilerManager::GetShowSubsequents() const
```

AST · строки 134–134

```
134 Возвращает bShowSubsequents
```

<a id="sym-977354"></a>

## UE::Insights::TaskGraphProfiler::FTaskGraphProfilerManager::SetShowSubsequents

Source/Developer/TraceInsights/Private/Insights/TaskGraphProfiler/TaskGraphProfilerManager.h, строка 135 · function

```
void UE::Insights::TaskGraphProfiler::FTaskGraphProfilerManager::SetShowSubsequents(bool bInValue)
```

Выполняет присваивание bShowSubsequents из bInValue. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 135–135

```
135 Записывает в bShowSubsequents значение bInValue
```

<a id="sym-977355"></a>

## UE::Insights::TaskGraphProfiler::FTaskGraphProfilerManager::GetShowParentTasks

Source/Developer/TraceInsights/Private/Insights/TaskGraphProfiler/TaskGraphProfilerManager.h, строка 137 · function

```
bool UE::Insights::TaskGraphProfiler::FTaskGraphProfilerManager::GetShowParentTasks() const
```

AST · строки 137–137

```
137 Возвращает bShowParentTasks
```

<a id="sym-977356"></a>

## UE::Insights::TaskGraphProfiler::FTaskGraphProfilerManager::SetShowParentTasks

Source/Developer/TraceInsights/Private/Insights/TaskGraphProfiler/TaskGraphProfilerManager.h, строка 138 · function

```
void UE::Insights::TaskGraphProfiler::FTaskGraphProfilerManager::SetShowParentTasks(bool bInValue)
```

Выполняет присваивание bShowParentTasks из bInValue. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 138–138

```
138 Записывает в bShowParentTasks значение bInValue
```

<a id="sym-977357"></a>

## UE::Insights::TaskGraphProfiler::FTaskGraphProfilerManager::GetShowNestedTasks

Source/Developer/TraceInsights/Private/Insights/TaskGraphProfiler/TaskGraphProfilerManager.h, строка 140 · function

```
bool UE::Insights::TaskGraphProfiler::FTaskGraphProfilerManager::GetShowNestedTasks() const
```

AST · строки 140–140

```
140 Возвращает bShowNestedTasks
```

<a id="sym-977358"></a>

## UE::Insights::TaskGraphProfiler::FTaskGraphProfilerManager::SetShowNestedTasks

Source/Developer/TraceInsights/Private/Insights/TaskGraphProfiler/TaskGraphProfilerManager.h, строка 141 · function

```
void UE::Insights::TaskGraphProfiler::FTaskGraphProfilerManager::SetShowNestedTasks(bool bInValue)
```

Выполняет присваивание bShowNestedTasks из bInValue. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 141–141

```
141 Записывает в bShowNestedTasks значение bInValue
```

<a id="sym-977359"></a>

## UE::Insights::TaskGraphProfiler::FTaskGraphProfilerManager::GetShowAnyRelations

Source/Developer/TraceInsights/Private/Insights/TaskGraphProfiler/TaskGraphProfilerManager.h, строка 143 · function

```
bool UE::Insights::TaskGraphProfiler::FTaskGraphProfilerManager::GetShowAnyRelations() const
```

AST · строки 143–143

```
143 Возвращает GetShowCriticalPath() || GetShowTransitions() || GetShowConnections() || GetShowPrerequisites() || GetShowSubsequents() || GetShowParentTasks() || GetShowNestedTasks()
```

<a id="sym-977360"></a>

## UE::Insights::TaskGraphProfiler::FTaskGraphProfilerManager::GetDepthOfTaskExecution

Source/Developer/TraceInsights/Private/Insights/TaskGraphProfiler/TaskGraphProfilerManager.h, строка 145 · prototype

```
int32 UE::Insights::TaskGraphProfiler::FTaskGraphProfilerManager::GetDepthOfTaskExecution(double TaskStartedTime,double TaskFinishedTime,uint32 ThreadId)
```

[Разбор связанной реализации](symbols-0978.md#sym-977314)

<a id="sym-977361"></a>

## UE::Insights::TaskGraphProfiler::FTaskGraphProfilerManager::SelectTaskInTaskTable

Source/Developer/TraceInsights/Private/Insights/TaskGraphProfiler/TaskGraphProfilerManager.h, строка 147 · prototype

```
void UE::Insights::TaskGraphProfiler::FTaskGraphProfilerManager::SelectTaskInTaskTable(TaskTrace::FId)
```

[Разбор связанной реализации](symbols-0978.md#sym-977319)

<a id="sym-977362"></a>

## UE::Insights::TaskGraphProfiler::FTaskGraphProfilerManager::RegisterOnWindowClosedEventHandle

Source/Developer/TraceInsights/Private/Insights/TaskGraphProfiler/TaskGraphProfilerManager.h, строка 149 · prototype

```
void UE::Insights::TaskGraphProfiler::FTaskGraphProfilerManager::RegisterOnWindowClosedEventHandle()
```

[Разбор связанной реализации](symbols-0978.md#sym-977320)

<a id="sym-977363"></a>

## UE::Insights::TaskGraphProfiler::FTaskGraphProfilerManager::Tick

Source/Developer/TraceInsights/Private/Insights/TaskGraphProfiler/TaskGraphProfilerManager.h, строка 153 · prototype

```
bool UE::Insights::TaskGraphProfiler::FTaskGraphProfilerManager::Tick(float DeltaTime)
```

[Разбор связанной реализации](symbols-0978.md#sym-977291)

Комментарий исходника

```
Updates this manager, done through FCoreTicker.
```

<a id="sym-977364"></a>

## UE::Insights::TaskGraphProfiler::FTaskGraphProfilerManager::RegisterTimingProfilerLayoutExtensions

Source/Developer/TraceInsights/Private/Insights/TaskGraphProfiler/TaskGraphProfilerManager.h, строка 155 · prototype

```
void UE::Insights::TaskGraphProfiler::FTaskGraphProfilerManager::RegisterTimingProfilerLayoutExtensions(FInsightsMajorTabExtender & InOutExtender)
```

[Разбор связанной реализации](symbols-0978.md#sym-977293)

<a id="sym-977365"></a>

## UE::Insights::TaskGraphProfiler::FTaskGraphProfilerManager::ShowTaskRelations

Source/Developer/TraceInsights/Private/Insights/TaskGraphProfiler/TaskGraphProfilerManager.h, строка 157 · prototype

```
void UE::Insights::TaskGraphProfiler::FTaskGraphProfilerManager::ShowTaskRelations(const TraceServices::FTaskInfo * Task,const TraceServices::ITasksProvider * TasksProvider,const FThreadTrackEvent * InSelectedEvent)
```

[Разбор связанной реализации](symbols-0978.md#sym-977297)

<a id="sym-977366"></a>

## UE::Insights::TaskGraphProfiler::FTaskGraphProfilerManager::GetSingleTaskTransitions

Source/Developer/TraceInsights/Private/Insights/TaskGraphProfiler/TaskGraphProfilerManager.h, строка 158 · prototype

```
void UE::Insights::TaskGraphProfiler::FTaskGraphProfilerManager::GetSingleTaskTransitions(const TraceServices::FTaskInfo * Task,const TraceServices::ITasksProvider * TasksProvider,const FThreadTrackEvent * InSelectedEvent)
```

[Разбор связанной реализации](symbols-0978.md#sym-977299)

<a id="sym-977367"></a>

## UE::Insights::TaskGraphProfiler::FTaskGraphProfilerManager::GetSingleTaskConnections

Source/Developer/TraceInsights/Private/Insights/TaskGraphProfiler/TaskGraphProfilerManager.h, строка 159 · prototype

```
void UE::Insights::TaskGraphProfiler::FTaskGraphProfilerManager::GetSingleTaskConnections(const TraceServices::FTaskInfo * Task,const TraceServices::ITasksProvider * TasksProvider,const FThreadTrackEvent * InSelectedEvent)
```

[Разбор связанной реализации](symbols-0978.md#sym-977300)

<a id="sym-977368"></a>

## UE::Insights::TaskGraphProfiler::FTaskGraphProfilerManager::GetRelationsOnCriticalPath

Source/Developer/TraceInsights/Private/Insights/TaskGraphProfiler/TaskGraphProfilerManager.h, строка 160 · prototype

```
void UE::Insights::TaskGraphProfiler::FTaskGraphProfilerManager::GetRelationsOnCriticalPath(const TraceServices::FTaskInfo * Task)
```

[Разбор связанной реализации](symbols-0978.md#sym-977301)

<a id="sym-977369"></a>

## UE::Insights::TaskGraphProfiler::FTaskGraphProfilerManager::GetRelationsOnCriticalPathAscendingRec

Source/Developer/TraceInsights/Private/Insights/TaskGraphProfiler/TaskGraphProfilerManager.h, строка 162 · prototype

```
double UE::Insights::TaskGraphProfiler::FTaskGraphProfilerManager::GetRelationsOnCriticalPathAscendingRec(const TraceServices::FTaskInfo * Task,const TraceServices::ITasksProvider * TasksProvider,TArray<FTaskGraphRelation> & Relations)
```

[Разбор связанной реализации](symbols-0978.md#sym-977317)

<a id="sym-977370"></a>

## UE::Insights::TaskGraphProfiler::FTaskGraphProfilerManager::GetRelationsOnCriticalPathDescendingRec

Source/Developer/TraceInsights/Private/Insights/TaskGraphProfiler/TaskGraphProfilerManager.h, строка 163 · prototype

```
double UE::Insights::TaskGraphProfiler::FTaskGraphProfilerManager::GetRelationsOnCriticalPathDescendingRec(const TraceServices::FTaskInfo * Task,const TraceServices::ITasksProvider * TasksProvider,TArray<FTaskGraphRelation> & Relations)
```

[Разбор связанной реализации](symbols-0978.md#sym-977318)

<a id="sym-977371"></a>

## UE::Insights::TaskGraphProfiler::FTaskGraphProfilerManager::InitializeColorCode

Source/Developer/TraceInsights/Private/Insights/TaskGraphProfiler/TaskGraphProfilerManager.h, строка 165 · prototype

```
void UE::Insights::TaskGraphProfiler::FTaskGraphProfilerManager::InitializeColorCode()
```

[Разбор связанной реализации](symbols-0978.md#sym-977305)

<a id="sym-977372"></a>

## UE::Insights::TaskGraphProfiler::FTaskGraphProfilerManager::GetRelationDisplayDepth

Source/Developer/TraceInsights/Private/Insights/TaskGraphProfiler/TaskGraphProfilerManager.h, строка 166 · prototype

```
int32 UE::Insights::TaskGraphProfiler::FTaskGraphProfilerManager::GetRelationDisplayDepth(TSharedPtr<const TimingProfiler::FThreadTimingTrack> Track,double Time,int32 KnownDepth)
```

[Разбор связанной реализации](symbols-0978.md#sym-977311)

<a id="sym-977373"></a>

## UE::Insights::TaskGraphProfiler::FTaskGraphProfilerManager::OutputWarnings

Source/Developer/TraceInsights/Private/Insights/TaskGraphProfiler/TaskGraphProfilerManager.h, строка 168 · prototype

```
void UE::Insights::TaskGraphProfiler::FTaskGraphProfilerManager::OutputWarnings()
```

[Разбор связанной реализации](symbols-0978.md#sym-977321)

<a id="sym-977374"></a>

## UE::Insights::TaskGraphProfiler::FTaskGraphProfilerManager::GetTimingView

Source/Developer/TraceInsights/Private/Insights/TaskGraphProfiler/TaskGraphProfilerManager.h, строка 170 · prototype

```
TSharedPtr<UE::Insights::TimingProfiler::STimingView> UE::Insights::TaskGraphProfiler::FTaskGraphProfilerManager::GetTimingView()
```

Реализация для этой записи пока не установлена.

<a id="sym-977375"></a>

## UE::Insights::TaskGraphProfiler::FTaskEntry::FTaskEntry

Source/Developer/TraceInsights/Private/Insights/TaskGraphProfiler/ViewModels/TaskEntry.cpp, строка 13 · function

```
UE::Insights::TaskGraphProfiler::FTaskEntry::FTaskEntry(const TraceServices::FTaskInfo & TaskInfo)
```

AST · строки 13–37

```
14 Инициализирует — : Id(TaskInfo.Id) , DebugName(TaskInfo.DebugName) , bTracked(TaskInfo.bTracked) , ThreadToExecuteOn(TaskInfo.ThreadToExecuteOn) , CreatedTimestamp(TaskInfo.CreatedTimestamp) , LaunchedTimestamp(TaskInfo.LaunchedTimestamp) , ScheduledTimestamp(TaskInfo.ScheduledTimestamp) , StartedTimestamp(TaskInfo.StartedTimestamp) , FinishedTimestamp(TaskInfo.FinishedTimestamp) , CompletedTimestamp(TaskInfo.CompletedTimestamp) , DestroyedTimestamp(TaskInfo.DestroyedTimestamp) , CreatedThreadId(TaskInfo.CreatedThreadId) , LaunchedThreadId(TaskInfo.LaunchedThreadId) , ScheduledThreadId(TaskInfo.ScheduledThreadId) , StartedThreadId(TaskInfo.StartedThreadId) , CompletedThreadId(TaskInfo.CompletedThreadId) , DestroyedThreadId(TaskInfo.DestroyedThreadId) , TaskSize(TaskInfo.TaskSize) , NumPrerequisites(TaskInfo.Prerequisites.Num()) , NumSubsequents(TaskInfo.Subsequents.Num()) , NumParents(TaskInfo.ParentTasks.Num()) , NumNested(TaskInfo.NestedTasks.Num())
36 Пустое тело функции.
```

<a id="sym-977376"></a>

## UE::Insights::TaskGraphProfiler::FTaskEntry::FTaskEntry

Source/Developer/TraceInsights/Private/Insights/TaskGraphProfiler/ViewModels/TaskEntry.h, строка 19 · prototype

```
UE::Insights::TaskGraphProfiler::FTaskEntry::FTaskEntry(const TraceServices::FTaskInfo & TaskInfo)
```

[Разбор связанной реализации](symbols-0978.md#sym-977375)

<a id="sym-977377"></a>

## UE::Insights::TaskGraphProfiler::FTaskEntry::~FTaskEntry

Source/Developer/TraceInsights/Private/Insights/TaskGraphProfiler/ViewModels/TaskEntry.h, строка 20 · prototype

```
UE::Insights::TaskGraphProfiler::FTaskEntry::~FTaskEntry()
```

Явное объявление · строки 20–20

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-977378"></a>

## UE::Insights::TaskGraphProfiler::FTaskEntry::GetId

Source/Developer/TraceInsights/Private/Insights/TaskGraphProfiler/ViewModels/TaskEntry.h, строка 22 · function

```
TaskTrace::FId UE::Insights::TaskGraphProfiler::FTaskEntry::GetId() const
```

AST · строки 22–22

```
22 Возвращает Id
```

<a id="sym-977379"></a>

## UE::Insights::TaskGraphProfiler::FTaskEntry::GetDebugName

Source/Developer/TraceInsights/Private/Insights/TaskGraphProfiler/ViewModels/TaskEntry.h, строка 24 · function

```
const TCHAR * UE::Insights::TaskGraphProfiler::FTaskEntry::GetDebugName() const
```

AST · строки 24–24

```
24 Возвращает DebugName
```

<a id="sym-977380"></a>

## UE::Insights::TaskGraphProfiler::FTaskEntry::IsTracked

Source/Developer/TraceInsights/Private/Insights/TaskGraphProfiler/ViewModels/TaskEntry.h, строка 25 · function

```
bool UE::Insights::TaskGraphProfiler::FTaskEntry::IsTracked() const
```

AST · строки 25–25

```
25 Возвращает bTracked
```

<a id="sym-977381"></a>

## UE::Insights::TaskGraphProfiler::FTaskEntry::GetThreadToExecuteOn

Source/Developer/TraceInsights/Private/Insights/TaskGraphProfiler/ViewModels/TaskEntry.h, строка 26 · function

```
int32 UE::Insights::TaskGraphProfiler::FTaskEntry::GetThreadToExecuteOn() const
```

AST · строки 26–26

```
26 Возвращает ThreadToExecuteOn
```

<a id="sym-977382"></a>

## UE::Insights::TaskGraphProfiler::FTaskEntry::GetCreatedTimestamp

Source/Developer/TraceInsights/Private/Insights/TaskGraphProfiler/ViewModels/TaskEntry.h, строка 28 · function

```
double UE::Insights::TaskGraphProfiler::FTaskEntry::GetCreatedTimestamp() const
```

AST · строки 28–28

```
28 Возвращает CreatedTimestamp
```

<a id="sym-977383"></a>

## UE::Insights::TaskGraphProfiler::FTaskEntry::GetCreatedThreadId

Source/Developer/TraceInsights/Private/Insights/TaskGraphProfiler/ViewModels/TaskEntry.h, строка 29 · function

```
uint32 UE::Insights::TaskGraphProfiler::FTaskEntry::GetCreatedThreadId() const
```

AST · строки 29–29

```
29 Возвращает CreatedThreadId
```

<a id="sym-977384"></a>

## UE::Insights::TaskGraphProfiler::FTaskEntry::GetLaunchedTimestamp

Source/Developer/TraceInsights/Private/Insights/TaskGraphProfiler/ViewModels/TaskEntry.h, строка 31 · function

```
double UE::Insights::TaskGraphProfiler::FTaskEntry::GetLaunchedTimestamp() const
```

AST · строки 31–31

```
31 Возвращает LaunchedTimestamp
```

<a id="sym-977385"></a>

## UE::Insights::TaskGraphProfiler::FTaskEntry::GetLaunchedThreadId

Source/Developer/TraceInsights/Private/Insights/TaskGraphProfiler/ViewModels/TaskEntry.h, строка 32 · function

```
uint32 UE::Insights::TaskGraphProfiler::FTaskEntry::GetLaunchedThreadId() const
```

AST · строки 32–32

```
32 Возвращает LaunchedThreadId
```

<a id="sym-977386"></a>

## UE::Insights::TaskGraphProfiler::FTaskEntry::GetScheduledTimestamp

Source/Developer/TraceInsights/Private/Insights/TaskGraphProfiler/ViewModels/TaskEntry.h, строка 34 · function

```
double UE::Insights::TaskGraphProfiler::FTaskEntry::GetScheduledTimestamp() const
```

AST · строки 34–34

```
34 Возвращает ScheduledTimestamp
```

<a id="sym-977387"></a>

## UE::Insights::TaskGraphProfiler::FTaskEntry::GetScheduledThreadId

Source/Developer/TraceInsights/Private/Insights/TaskGraphProfiler/ViewModels/TaskEntry.h, строка 35 · function

```
uint32 UE::Insights::TaskGraphProfiler::FTaskEntry::GetScheduledThreadId() const
```

AST · строки 35–35

```
35 Возвращает ScheduledThreadId
```

<a id="sym-977388"></a>

## UE::Insights::TaskGraphProfiler::FTaskEntry::GetStartedTimestamp

Source/Developer/TraceInsights/Private/Insights/TaskGraphProfiler/ViewModels/TaskEntry.h, строка 37 · function

```
double UE::Insights::TaskGraphProfiler::FTaskEntry::GetStartedTimestamp() const
```

AST · строки 37–37

```
37 Возвращает StartedTimestamp
```

<a id="sym-977389"></a>

## UE::Insights::TaskGraphProfiler::FTaskEntry::GetStartedThreadId

Source/Developer/TraceInsights/Private/Insights/TaskGraphProfiler/ViewModels/TaskEntry.h, строка 38 · function

```
uint32 UE::Insights::TaskGraphProfiler::FTaskEntry::GetStartedThreadId() const
```

AST · строки 38–38

```
38 Возвращает StartedThreadId
```

<a id="sym-977390"></a>

## UE::Insights::TaskGraphProfiler::FTaskEntry::GetFinishedTimestamp

Source/Developer/TraceInsights/Private/Insights/TaskGraphProfiler/ViewModels/TaskEntry.h, строка 40 · function

```
double UE::Insights::TaskGraphProfiler::FTaskEntry::GetFinishedTimestamp() const
```

AST · строки 40–40

```
40 Возвращает FinishedTimestamp
```

<a id="sym-977391"></a>

## UE::Insights::TaskGraphProfiler::FTaskEntry::GetCompletedTimestamp

Source/Developer/TraceInsights/Private/Insights/TaskGraphProfiler/ViewModels/TaskEntry.h, строка 42 · function

```
double UE::Insights::TaskGraphProfiler::FTaskEntry::GetCompletedTimestamp() const
```

AST · строки 42–42

```
42 Возвращает CompletedTimestamp
```

<a id="sym-977392"></a>

## UE::Insights::TaskGraphProfiler::FTaskEntry::GetCompletedThreadId

Source/Developer/TraceInsights/Private/Insights/TaskGraphProfiler/ViewModels/TaskEntry.h, строка 43 · function

```
uint32 UE::Insights::TaskGraphProfiler::FTaskEntry::GetCompletedThreadId() const
```

AST · строки 43–43

```
43 Возвращает CompletedThreadId
```

<a id="sym-977393"></a>

## UE::Insights::TaskGraphProfiler::FTaskEntry::GetDestroyedTimestamp

Source/Developer/TraceInsights/Private/Insights/TaskGraphProfiler/ViewModels/TaskEntry.h, строка 45 · function

```
double UE::Insights::TaskGraphProfiler::FTaskEntry::GetDestroyedTimestamp() const
```

AST · строки 45–45

```
45 Возвращает DestroyedTimestamp
```

<a id="sym-977394"></a>

## UE::Insights::TaskGraphProfiler::FTaskEntry::GetDestroyedThreadId

Source/Developer/TraceInsights/Private/Insights/TaskGraphProfiler/ViewModels/TaskEntry.h, строка 46 · function

```
uint32 UE::Insights::TaskGraphProfiler::FTaskEntry::GetDestroyedThreadId() const
```

AST · строки 46–46

```
46 Возвращает DestroyedThreadId
```

<a id="sym-977395"></a>

## UE::Insights::TaskGraphProfiler::FTaskEntry::GetTaskSize

Source/Developer/TraceInsights/Private/Insights/TaskGraphProfiler/ViewModels/TaskEntry.h, строка 48 · function

```
uint64 UE::Insights::TaskGraphProfiler::FTaskEntry::GetTaskSize() const
```

AST · строки 48–48

```
48 Возвращает TaskSize
```

<a id="sym-977396"></a>

## UE::Insights::TaskGraphProfiler::FTaskEntry::GetNumPrerequisites

Source/Developer/TraceInsights/Private/Insights/TaskGraphProfiler/ViewModels/TaskEntry.h, строка 50 · function

```
uint32 UE::Insights::TaskGraphProfiler::FTaskEntry::GetNumPrerequisites() const
```

AST · строки 50–50

```
50 Возвращает NumPrerequisites
```

<a id="sym-977397"></a>

## UE::Insights::TaskGraphProfiler::FTaskEntry::GetNumSubsequents

Source/Developer/TraceInsights/Private/Insights/TaskGraphProfiler/ViewModels/TaskEntry.h, строка 51 · function

```
uint32 UE::Insights::TaskGraphProfiler::FTaskEntry::GetNumSubsequents() const
```

AST · строки 51–51

```
51 Возвращает NumSubsequents
```

<a id="sym-977398"></a>

## UE::Insights::TaskGraphProfiler::FTaskEntry::GetNumParents

Source/Developer/TraceInsights/Private/Insights/TaskGraphProfiler/ViewModels/TaskEntry.h, строка 52 · function

```
uint32 UE::Insights::TaskGraphProfiler::FTaskEntry::GetNumParents() const
```

AST · строки 52–52

```
52 Возвращает NumParents
```

<a id="sym-977399"></a>

## UE::Insights::TaskGraphProfiler::FTaskEntry::GetNumNested

Source/Developer/TraceInsights/Private/Insights/TaskGraphProfiler/ViewModels/TaskEntry.h, строка 53 · function

```
uint32 UE::Insights::TaskGraphProfiler::FTaskEntry::GetNumNested() const
```

AST · строки 53–53

```
53 Возвращает NumNested
```

<a id="sym-977400"></a>

## UE::Insights::TaskGraphProfiler::INSIGHTS_IMPLEMENT_RTTI

Source/Developer/TraceInsights/Private/Insights/TaskGraphProfiler/ViewModels/TaskGraphRelation.cpp, строка 19 · function

```
UE::Insights::TaskGraphProfiler::INSIGHTS_IMPLEMENT_RTTI(FTaskGraphRelation)
```

Границы Ctags · строки 19–30

```
25 Записывает в SourceTime значение InSourceTime
26 Записывает в SourceThreadId значение InSourceThreadId
27 Записывает в TargetTime значение InTargetTime
28 Записывает в TargetThreadId значение InTargetThreadId
29 Записывает в Type значение InType
```

<a id="sym-977401"></a>

## UE::Insights::TaskGraphProfiler::FTaskGraphRelation::Draw

Source/Developer/TraceInsights/Private/Insights/TaskGraphProfiler/ViewModels/TaskGraphRelation.cpp, строка 34 · function

```
void UE::Insights::TaskGraphProfiler::FTaskGraphRelation::Draw(const FDrawContext & DrawContext,const FTimingTrackViewport & Viewport,const ITimingViewDrawHelper & Helper,const ITimingEventRelation::EDrawFilter Filter)
```

AST · строки 34–181

```
36 Объявляет — int32 LayerId = Helper.GetRelationLayerId();
38 Объявляет — TSharedPtr<const FBaseTimingTrack> SourceTrackShared = SourceTrack.Pin();
39 Объявляет — TSharedPtr<const FBaseTimingTrack> TargetTrackShared = TargetTrack.Pin();
41 Если (!SourceTrackShared.IsValid() || !TargetTrackShared.IsValid())
43   Завершает вызов без значения
46 Если (Filter == ITimingEventRelation::EDrawFilter::BetweenScrollableTracks)
48   Если (SourceTrackShared->GetLocation() != ETimingTrackLocation::Scrollable || TargetTrackShared->GetLocation() != ETimingTrackLocation::Scrollable)
51     Завершает вызов без значения
55 Если (Filter == ITimingEventRelation::EDrawFilter::BetweenDockedTracks)
57   Если (SourceTrackShared->GetLocation() == ETimingTrackLocation::Scrollable && TargetTrackShared->GetLocation() == ETimingTrackLocation::Scrollable)
60     Завершает вызов без значения
63   Записывает в LayerId значение DrawContext.LayerId
66 Объявляет — const int32 OutlineLayerId = LayerId - 1;
68 Объявляет — float X1 = Viewport.TimeToSlateUnitsRounded(SourceTime);
69 Объявляет — float X2 = Viewport.TimeToSlateUnitsRounded(TargetTime);
70 Если (FMath::Max(X1, X2) < 0.0f || FMath::Min(X1, X2) > Viewport.GetWidth())
72   Завершает вызов без значения
75 Если (!SourceTrackShared->IsVisible() && !TargetTrackShared->IsVisible())
77   Завершает вызов без значения
80 Объявляет — const int32 MaxEventDepth = (int32)TimingProfiler::FTimingProfilerManager::Get()->GetEventDepthLimit() - 1;
82 Объявляет — float Y1 = 0.0f;
83 Объявляет — float Y2 = 0.0f;
84 Если (SourceTrackShared->IsVisible())
86   Объявляет — int32 ActualSourceDepth = FMath::Min(SourceDepth, MaxEventDepth);
87   Записывает в Y1 значение SourceTrackShared->GetPosY()
88   Обновляет Y1 операцией += с Viewport.GetLayout().GetLaneY(ActualSourceDepth) + Viewport.GetLayout().EventH / 2.0f
89   Обновляет Y1 операцией += с SourceTrackShared->GetChildTracksTopHeight(Viewport.GetLayout())
91 Иначе
93   Записывает в Y1 значение TargetTrackShared->GetPosY()
96 Если (TargetTrackShared->IsVisible())
98   Объявляет — int32 ActualTargetDepth = FMath::Min(TargetDepth, MaxEventDepth);
99   Записывает в Y2 значение TargetTrackShared->GetPosY()
100   Обновляет Y2 операцией += с Viewport.GetLayout().GetLaneY(ActualTargetDepth) + Viewport.GetLayout().EventH / 2.0f
101   Обновляет Y2 операцией += с TargetTrackShared->GetChildTracksTopHeight(Viewport.GetLayout())
103 Иначе
105   Записывает в Y2 значение SourceTrackShared->GetPosY()
108 Объявляет — const FVector2D StartPoint = FVector2D(X1, Y1);
109 Объявляет — const FVector2D EndPoint = FVector2D(X2, Y2);
110 Объявляет — const double Distance = FVector2D::Distance(StartPoint, EndPoint);
112 Объявляет — constexpr double LineHeightAtStart = 4.0;
113 Объявляет — constexpr double LineLengthAtStart = 4.0;
114 Объявляет — constexpr double LineLengthAtEnd = 12.0;
116 Объявляет — const FVector2D StartDir(FMath::Max(static_cast<double>(X2 - X1), 4.0 * (LineLengthAtStart + LineLengthAtEnd)), 0.0);
118 Объявляет — constexpr float OutlineThickness = 5.0f;
119 Объявляет — constexpr float LineThickness = 3.0f;
121 Объявляет — constexpr double ArrowDirectionLen = 10.0;
122 Объявляет — constexpr double ArrowRotationAngle = 20.0;
123 Объявляет — FVector2D ArrowDirection(-ArrowDirectionLen, 0.0);
125 Объявляет — const FLinearColor OutlineColor(0.0f, 0.0f, 0.0f, 1.0f);
126 Объявляет — const FLinearColor Color = FTaskGraphProfilerManager::Get()->GetColorForTaskEvent(Type);
128 Объявляет — TArray<FVector2D> LinePoints;
129 Вызывает LinePoints.Add(StartPoint + FVector2D(0.0, -LineHeightAtStart / 2.0))
130 Вызывает LinePoints.Add(StartPoint + FVector2D(0.0, +LineHeightAtStart / 2.0))
131 Вызывает DrawContext.DrawLines(OutlineLayerId, 0.0f, 0.0f, LinePoints, OutlineColor, /*bAntialias=*/ true, OutlineThickness)
132 Вызывает DrawContext.DrawLines(LayerId, 0.0f, 0.0f, LinePoints, Color, /*bAntialias=*/ true, LineThickness)
134 Объявляет — constexpr double MinDistance = 1.5 * (LineLengthAtStart + LineLengthAtEnd);
135 Объявляет — constexpr double MaxDistance = 10000.0;
136 Если (Distance > MinDistance && Distance < MaxDistance && !FMath::IsNearlyEqual(StartPoint.Y, EndPoint.Y))
138   Объявляет — FVector2D SplineStart(StartPoint.X + LineLengthAtStart, StartPoint.Y);
139   Объявляет — FVector2D SplineEnd(EndPoint.X - LineLengthAtEnd, EndPoint.Y);
140   Вызывает DrawContext.DrawSpline(OutlineLayerId, 0.0f, 0.0f, SplineStart, StartDir, SplineEnd, StartDir, OutlineThickness, OutlineColor)
141   Вызывает DrawContext.DrawSpline(LayerId, 0.0f, 0.0f, SplineStart, StartDir, SplineEnd, StartDir, LineThickness, Color)
143   Вызывает LinePoints.Empty()
144   Вызывает LinePoints.Add(StartPoint)
145   Вызывает LinePoints.Add(SplineStart)
146   Вызывает DrawContext.DrawLines(OutlineLayerId, 0.0f, 0.0f, LinePoints, OutlineColor, /*bAntialias=*/ true, OutlineThickness)
147   Вызывает DrawContext.DrawLines(LayerId, 0.0f, 0.0f, LinePoints, Color, /*bAntialias=*/ true, LineThickness)
149   Вызывает LinePoints.Empty()
150   Вызывает LinePoints.Add(SplineEnd)
151   Вызывает LinePoints.Add(EndPoint)
152   Вызывает DrawContext.DrawLines(OutlineLayerId, 0.0f, 0.0f, LinePoints, OutlineColor, /*bAntialias=*/ true, OutlineThickness)
153   Вызывает DrawContext.DrawLines(LayerId, 0.0f, 0.0f, LinePoints, Color, /*bAntialias=*/ true, LineThickness)
155 Иначе
157   Вызывает LinePoints.Empty()
158   Вызывает LinePoints.Add(StartPoint)
159   Вызывает LinePoints.Add(EndPoint)
160   Вызывает DrawContext.DrawLines(OutlineLayerId, 0.0f, 0.0f, LinePoints, OutlineColor, /*bAntialias=*/ true, OutlineThickness)
161   Вызывает DrawContext.DrawLines(LayerId, 0.0f, 0.0f, LinePoints, Color, /*bAntialias=*/ true, LineThickness)
163   Записывает в ArrowDirection значение StartPoint - EndPoint
164   Вызывает ArrowDirection.Normalize()
165   Обновляет ArrowDirection операцией *= с ArrowDirectionLen
168 Объявляет — FVector2D ArrowOrigin = EndPoint;
170 Вызывает LinePoints.Empty()
171 Вызывает LinePoints.Add(ArrowOrigin)
172 Вызывает LinePoints.Add(ArrowOrigin + ArrowDirection.GetRotated(-ArrowRotationAngle))
173 Вызывает DrawContext.DrawLines(OutlineLayerId, 0.0f, 0.0f, LinePoints, OutlineColor, /*bAntialias=*/ true, OutlineThickness)
174 Вызывает DrawContext.DrawLines(LayerId, 0.0f, 0.0f, LinePoints, Color, /*bAntialias=*/ true, LineThickness)
176 Вызывает LinePoints.Empty()
177 Вызывает LinePoints.Add(ArrowOrigin)
178 Вызывает LinePoints.Add(ArrowOrigin + ArrowDirection.GetRotated(ArrowRotationAngle))
179 Вызывает DrawContext.DrawLines(OutlineLayerId, 0.0f, 0.0f, LinePoints, OutlineColor, /*bAntialias=*/ true, OutlineThickness)
180 Вызывает DrawContext.DrawLines(LayerId, 0.0f, 0.0f, LinePoints, Color, /*bAntialias=*/ true, LineThickness)
```

<a id="sym-977402"></a>

## UE::Insights::TaskGraphProfiler::FTaskGraphRelation::FTaskGraphRelation

Source/Developer/TraceInsights/Private/Insights/TaskGraphProfiler/ViewModels/TaskGraphRelation.h, строка 19 · prototype

```
UE::Insights::TaskGraphProfiler::FTaskGraphRelation::FTaskGraphRelation(double InSourceTime,int32 InSourceThreadId,double InTargetTime,int32 InTargetThreadId,ETaskEventType InType)
```

Реализация для этой записи пока не установлена.

<a id="sym-977403"></a>

## UE::Insights::TaskGraphProfiler::FTaskGraphRelation::Draw

Source/Developer/TraceInsights/Private/Insights/TaskGraphProfiler/ViewModels/TaskGraphRelation.h, строка 21 · prototype

```
void UE::Insights::TaskGraphProfiler::FTaskGraphRelation::Draw(const FDrawContext & DrawContext,const FTimingTrackViewport & Viewport,const ITimingViewDrawHelper & Helper,const ITimingEventRelation::EDrawFilter Filter)
```

[Разбор связанной реализации](symbols-0978.md#sym-977401)

<a id="sym-977404"></a>

## UE::Insights::TaskGraphProfiler::FTaskGraphRelation::SetSourceTrack

Source/Developer/TraceInsights/Private/Insights/TaskGraphProfiler/ViewModels/TaskGraphRelation.h, строка 23 · function

```
void UE::Insights::TaskGraphProfiler::FTaskGraphRelation::SetSourceTrack(TSharedPtr<const FBaseTimingTrack> InSourceTrack)
```

Выполняет присваивание SourceTrack из InSourceTrack. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 23–23

```
23 Записывает в SourceTrack значение InSourceTrack
```

<a id="sym-977405"></a>

## UE::Insights::TaskGraphProfiler::FTaskGraphRelation::GetSourceTrack

Source/Developer/TraceInsights/Private/Insights/TaskGraphProfiler/ViewModels/TaskGraphRelation.h, строка 24 · function

```
TSharedPtr<const FBaseTimingTrack> UE::Insights::TaskGraphProfiler::FTaskGraphRelation::GetSourceTrack()
```

Возвращает результат SourceTrack.Pin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 24–24

```
24 Возвращает SourceTrack.Pin()
```

<a id="sym-977406"></a>

## UE::Insights::TaskGraphProfiler::FTaskGraphRelation::SetTargetTrack

Source/Developer/TraceInsights/Private/Insights/TaskGraphProfiler/ViewModels/TaskGraphRelation.h, строка 26 · function

```
void UE::Insights::TaskGraphProfiler::FTaskGraphRelation::SetTargetTrack(TSharedPtr<const FBaseTimingTrack> InTargetTrack)
```

Выполняет присваивание TargetTrack из InTargetTrack. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 26–26

```
26 Записывает в TargetTrack значение InTargetTrack
```

<a id="sym-977407"></a>

## UE::Insights::TaskGraphProfiler::FTaskGraphRelation::GetTargetTrack

Source/Developer/TraceInsights/Private/Insights/TaskGraphProfiler/ViewModels/TaskGraphRelation.h, строка 27 · function

```
TSharedPtr<const FBaseTimingTrack> UE::Insights::TaskGraphProfiler::FTaskGraphRelation::GetTargetTrack()
```

Возвращает результат TargetTrack.Pin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 27–27

```
27 Возвращает TargetTrack.Pin()
```

<a id="sym-977408"></a>

## UE::Insights::TaskGraphProfiler::FTaskGraphRelation::GetSourceTime

Source/Developer/TraceInsights/Private/Insights/TaskGraphProfiler/ViewModels/TaskGraphRelation.h, строка 29 · function

```
double UE::Insights::TaskGraphProfiler::FTaskGraphRelation::GetSourceTime()
```

AST · строки 29–29

```
29 Возвращает SourceTime
```

<a id="sym-977409"></a>

## UE::Insights::TaskGraphProfiler::FTaskGraphRelation::GetSourceThreadId

Source/Developer/TraceInsights/Private/Insights/TaskGraphProfiler/ViewModels/TaskGraphRelation.h, строка 30 · function

```
int32 UE::Insights::TaskGraphProfiler::FTaskGraphRelation::GetSourceThreadId()
```

AST · строки 30–30

```
30 Возвращает SourceThreadId
```

<a id="sym-977410"></a>

## UE::Insights::TaskGraphProfiler::FTaskGraphRelation::SetSourceDepth

Source/Developer/TraceInsights/Private/Insights/TaskGraphProfiler/ViewModels/TaskGraphRelation.h, строка 31 · function

```
void UE::Insights::TaskGraphProfiler::FTaskGraphRelation::SetSourceDepth(int32 InDepth)
```

Выполняет присваивание SourceDepth из InDepth. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 31–31

```
31 Записывает в SourceDepth значение InDepth
```

<a id="sym-977411"></a>

## UE::Insights::TaskGraphProfiler::FTaskGraphRelation::GetSourceDepth

Source/Developer/TraceInsights/Private/Insights/TaskGraphProfiler/ViewModels/TaskGraphRelation.h, строка 32 · function

```
int32 UE::Insights::TaskGraphProfiler::FTaskGraphRelation::GetSourceDepth()
```

AST · строки 32–32

```
32 Возвращает SourceDepth
```

<a id="sym-977412"></a>

## UE::Insights::TaskGraphProfiler::FTaskGraphRelation::GetTargetTime

Source/Developer/TraceInsights/Private/Insights/TaskGraphProfiler/ViewModels/TaskGraphRelation.h, строка 34 · function

```
double UE::Insights::TaskGraphProfiler::FTaskGraphRelation::GetTargetTime()
```

AST · строки 34–34

```
34 Возвращает TargetTime
```

<a id="sym-977413"></a>

## UE::Insights::TaskGraphProfiler::FTaskGraphRelation::GetTargetThreadId

Source/Developer/TraceInsights/Private/Insights/TaskGraphProfiler/ViewModels/TaskGraphRelation.h, строка 35 · function

```
int32 UE::Insights::TaskGraphProfiler::FTaskGraphRelation::GetTargetThreadId()
```

AST · строки 35–35

```
35 Возвращает TargetThreadId
```

<a id="sym-977414"></a>

## UE::Insights::TaskGraphProfiler::FTaskGraphRelation::SetTargetDepth

Source/Developer/TraceInsights/Private/Insights/TaskGraphProfiler/ViewModels/TaskGraphRelation.h, строка 36 · function

```
void UE::Insights::TaskGraphProfiler::FTaskGraphRelation::SetTargetDepth(int32 InDepth)
```

Выполняет присваивание TargetDepth из InDepth. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 36–36

```
36 Записывает в TargetDepth значение InDepth
```

<a id="sym-977415"></a>

## UE::Insights::TaskGraphProfiler::FTaskGraphRelation::GetTargetDepth

Source/Developer/TraceInsights/Private/Insights/TaskGraphProfiler/ViewModels/TaskGraphRelation.h, строка 37 · function

```
int32 UE::Insights::TaskGraphProfiler::FTaskGraphRelation::GetTargetDepth()
```

AST · строки 37–37

```
37 Возвращает TargetDepth
```

<a id="sym-977416"></a>

## UE::Insights::TaskGraphProfiler::FTaskGraphRelation::GetType

Source/Developer/TraceInsights/Private/Insights/TaskGraphProfiler/ViewModels/TaskGraphRelation.h, строка 39 · function

```
ETaskEventType UE::Insights::TaskGraphProfiler::FTaskGraphRelation::GetType()
```

AST · строки 39–39

```
39 Возвращает Type
```

<a id="sym-977417"></a>

## UE::Insights::TaskGraphProfiler::INSIGHTS_IMPLEMENT_RTTI

Source/Developer/TraceInsights/Private/Insights/TaskGraphProfiler/ViewModels/TaskNode.cpp, строка 10 · function

```
UE::Insights::TaskGraphProfiler::INSIGHTS_IMPLEMENT_RTTI(FTaskNode) const
```

Границы Ctags · строки 10–15

```
14 Возвращает FText::FromString(FString::Printf(TEXT("task_%d"), GetRowIndex()))
```

<a id="sym-977418"></a>

## UE::Insights::TaskGraphProfiler::FTaskNode::FTaskNode

Source/Developer/TraceInsights/Private/Insights/TaskGraphProfiler/ViewModels/TaskNode.h, строка 45 · function

```
UE::Insights::TaskGraphProfiler::FTaskNode::FTaskNode(TWeakPtr<FTaskTable> InParentTable,int32 InRowIndex)
```

AST · строки 45–48

```
46 Инициализирует — : FTableTreeNode(InParentTable, InRowIndex)
47 Пустое тело функции.
```

<a id="sym-977419"></a>

## UE::Insights::TaskGraphProfiler::FTaskNode::GetTaskTableChecked

Source/Developer/TraceInsights/Private/Insights/TaskGraphProfiler/ViewModels/TaskNode.h, строка 50 · function

```
FTaskTable & UE::Insights::TaskGraphProfiler::FTaskNode::GetTaskTableChecked() const
```

Границы Ctags · строки 50–55

```
52 Объявляет — const TSharedPtr<FTable>& TablePin = GetParentTable().Pin();
53 Вызывает check(TablePin.IsValid())
54 Возвращает *StaticCastSharedPtr<FTaskTable>(TablePin)
```

<a id="sym-977420"></a>

## UE::Insights::TaskGraphProfiler::FTaskNode::GetDisplayName

Source/Developer/TraceInsights/Private/Insights/TaskGraphProfiler/ViewModels/TaskNode.h, строка 57 · prototype

```
const FText UE::Insights::TaskGraphProfiler::FTaskNode::GetDisplayName() const
```

Реализация для этой записи пока не установлена.

<a id="sym-977421"></a>

## UE::Insights::TaskGraphProfiler::FTaskNode::IsValidTask

Source/Developer/TraceInsights/Private/Insights/TaskGraphProfiler/ViewModels/TaskNode.h, строка 59 · function

```
bool UE::Insights::TaskGraphProfiler::FTaskNode::IsValidTask() const
```

AST · строки 59–59

```
59 Возвращает GetTaskTableChecked().IsValidRowIndex(GetRowIndex())
```

<a id="sym-977422"></a>

## UE::Insights::TaskGraphProfiler::FTaskNode::GetTask

Source/Developer/TraceInsights/Private/Insights/TaskGraphProfiler/ViewModels/TaskNode.h, строка 60 · function

```
const FTaskEntry * UE::Insights::TaskGraphProfiler::FTaskNode::GetTask() const
```

AST · строки 60–60

```
60 Возвращает GetTaskTableChecked().GetTask(GetRowIndex())
```

<a id="sym-977423"></a>

## UE::Insights::TaskGraphProfiler::FTaskNode::GetTaskChecked

Source/Developer/TraceInsights/Private/Insights/TaskGraphProfiler/ViewModels/TaskNode.h, строка 61 · function

```
const FTaskEntry & UE::Insights::TaskGraphProfiler::FTaskNode::GetTaskChecked() const
```

Границы Ctags · строки 61–61

```
61 Возвращает GetTaskTableChecked().GetTaskChecked(GetRowIndex())
```

<a id="sym-977424"></a>

## UE::Insights::TaskGraphProfiler::FTaskColumnValueGetter::GetValue

Source/Developer/TraceInsights/Private/Insights/TaskGraphProfiler/ViewModels/TaskTable.cpp, строка 56 · function

```
const TOptional<FTableCellValue> UE::Insights::TaskGraphProfiler::FTaskColumnValueGetter::GetValue(const FTableColumn & Column,const FBaseTreeNode & Node) const
```

AST · строки 56–77

```
58 Если (Node.IsGroup())
60   Объявляет — const FTableTreeNode& NodePtr = static_cast<const FTableTreeNode&>(Node);
61   Если (NodePtr.HasAggregatedValue(Column.GetId()))
63     Возвращает NodePtr.GetAggregatedValue(Column.GetId())
66 Иначе
68   Объявляет — const FTaskNode& TaskNode = static_cast<const FTaskNode&>(Node);
69   Объявляет — const FTaskEntry* Task = TaskNode.GetTask();
70   Если (Task)
72     Возвращает Getter(Column, *Task)
76 Возвращает TOptional<FTableCellValue>()
```

<a id="sym-977425"></a>

## UE::Insights::TaskGraphProfiler::GetRelativeValue

Source/Developer/TraceInsights/Private/Insights/TaskGraphProfiler/ViewModels/TaskTable.cpp, строка 82 · function

```
double UE::Insights::TaskGraphProfiler::GetRelativeValue(double ValueA,double ValueB)
```

AST · строки 82–90

```
84 Если (ValueA == TraceServices::FTaskInfo::InvalidTimestamp || ValueB == TraceServices::FTaskInfo::InvalidTimestamp)
86   Возвращает TraceServices::FTaskInfo::InvalidTimestamp
89 Возвращает ValueA - ValueB
```

<a id="sym-977426"></a>

## UE::Insights::TaskGraphProfiler::DefaultTaskFieldGetterFuncts::GetDebugName

Source/Developer/TraceInsights/Private/Insights/TaskGraphProfiler/ViewModels/TaskTable.cpp, строка 96 · function

```
FTableCellValue UE::Insights::TaskGraphProfiler::DefaultTaskFieldGetterFuncts::GetDebugName(const FTableColumn & Column,const FTaskEntry & Task)
```

AST · строки 96–96

```
96 Возвращает FTableCellValue(Task.GetDebugName())
```

<a id="sym-977427"></a>

## UE::Insights::TaskGraphProfiler::DefaultTaskFieldGetterFuncts::GetCreatedTimestamp

Source/Developer/TraceInsights/Private/Insights/TaskGraphProfiler/ViewModels/TaskTable.cpp, строка 97 · function

```
FTableCellValue UE::Insights::TaskGraphProfiler::DefaultTaskFieldGetterFuncts::GetCreatedTimestamp(const FTableColumn & Column,const FTaskEntry & Task)
```

AST · строки 97–97

```
97 Возвращает FTableCellValue(Task.GetCreatedTimestamp())
```

<a id="sym-977428"></a>

## UE::Insights::TaskGraphProfiler::DefaultTaskFieldGetterFuncts::GetCreatedThreadId

Source/Developer/TraceInsights/Private/Insights/TaskGraphProfiler/ViewModels/TaskTable.cpp, строка 98 · function

```
FTableCellValue UE::Insights::TaskGraphProfiler::DefaultTaskFieldGetterFuncts::GetCreatedThreadId(const FTableColumn & Column,const FTaskEntry & Task)
```

AST · строки 98–98

```
98 Возвращает FTableCellValue((int64)Task.GetCreatedThreadId())
```

<a id="sym-977429"></a>

## UE::Insights::TaskGraphProfiler::DefaultTaskFieldGetterFuncts::GetLaunchedTimestamp

Source/Developer/TraceInsights/Private/Insights/TaskGraphProfiler/ViewModels/TaskTable.cpp, строка 100 · function

```
FTableCellValue UE::Insights::TaskGraphProfiler::DefaultTaskFieldGetterFuncts::GetLaunchedTimestamp(const FTableColumn & Column,const FTaskEntry & Task)
```

AST · строки 100–100

```
100 Возвращает FTableCellValue(Task.GetLaunchedTimestamp())
```

<a id="sym-977430"></a>

## UE::Insights::TaskGraphProfiler::DefaultTaskFieldGetterFuncts::GetLaunchedThreadId

Source/Developer/TraceInsights/Private/Insights/TaskGraphProfiler/ViewModels/TaskTable.cpp, строка 101 · function

```
FTableCellValue UE::Insights::TaskGraphProfiler::DefaultTaskFieldGetterFuncts::GetLaunchedThreadId(const FTableColumn & Column,const FTaskEntry & Task)
```

AST · строки 101–101

```
101 Возвращает FTableCellValue((int64)Task.GetLaunchedThreadId())
```

<a id="sym-977431"></a>

## UE::Insights::TaskGraphProfiler::DefaultTaskFieldGetterFuncts::GetScheduledTimestamp

Source/Developer/TraceInsights/Private/Insights/TaskGraphProfiler/ViewModels/TaskTable.cpp, строка 103 · function

```
FTableCellValue UE::Insights::TaskGraphProfiler::DefaultTaskFieldGetterFuncts::GetScheduledTimestamp(const FTableColumn & Column,const FTaskEntry & Task)
```

AST · строки 103–103

```
103 Возвращает FTableCellValue(Task.GetScheduledTimestamp())
```

<a id="sym-977432"></a>

## UE::Insights::TaskGraphProfiler::DefaultTaskFieldGetterFuncts::GetScheduledThreadId

Source/Developer/TraceInsights/Private/Insights/TaskGraphProfiler/ViewModels/TaskTable.cpp, строка 104 · function

```
FTableCellValue UE::Insights::TaskGraphProfiler::DefaultTaskFieldGetterFuncts::GetScheduledThreadId(const FTableColumn & Column,const FTaskEntry & Task)
```

AST · строки 104–104

```
104 Возвращает FTableCellValue((int64)Task.GetScheduledThreadId())
```

<a id="sym-977433"></a>

## UE::Insights::TaskGraphProfiler::DefaultTaskFieldGetterFuncts::GetStartedTimestamp

Source/Developer/TraceInsights/Private/Insights/TaskGraphProfiler/ViewModels/TaskTable.cpp, строка 106 · function

```
FTableCellValue UE::Insights::TaskGraphProfiler::DefaultTaskFieldGetterFuncts::GetStartedTimestamp(const FTableColumn & Column,const FTaskEntry & Task)
```

AST · строки 106–106

```
106 Возвращает FTableCellValue(Task.GetStartedTimestamp())
```

<a id="sym-977434"></a>

## UE::Insights::TaskGraphProfiler::DefaultTaskFieldGetterFuncts::GetStartedThreadId

Source/Developer/TraceInsights/Private/Insights/TaskGraphProfiler/ViewModels/TaskTable.cpp, строка 107 · function

```
FTableCellValue UE::Insights::TaskGraphProfiler::DefaultTaskFieldGetterFuncts::GetStartedThreadId(const FTableColumn & Column,const FTaskEntry & Task)
```

AST · строки 107–107

```
107 Возвращает FTableCellValue((int64)Task.GetStartedThreadId())
```

<a id="sym-977435"></a>

## UE::Insights::TaskGraphProfiler::DefaultTaskFieldGetterFuncts::GetFinishedTimestamp

Source/Developer/TraceInsights/Private/Insights/TaskGraphProfiler/ViewModels/TaskTable.cpp, строка 109 · function

```
FTableCellValue UE::Insights::TaskGraphProfiler::DefaultTaskFieldGetterFuncts::GetFinishedTimestamp(const FTableColumn & Column,const FTaskEntry & Task)
```

AST · строки 109–109

```
109 Возвращает FTableCellValue(Task.GetFinishedTimestamp())
```

<a id="sym-977436"></a>

## UE::Insights::TaskGraphProfiler::DefaultTaskFieldGetterFuncts::GetCompletedTimestamp

Source/Developer/TraceInsights/Private/Insights/TaskGraphProfiler/ViewModels/TaskTable.cpp, строка 111 · function

```
FTableCellValue UE::Insights::TaskGraphProfiler::DefaultTaskFieldGetterFuncts::GetCompletedTimestamp(const FTableColumn & Column,const FTaskEntry & Task)
```

AST · строки 111–111

```
111 Возвращает FTableCellValue(Task.GetCompletedTimestamp())
```

<a id="sym-977437"></a>

## UE::Insights::TaskGraphProfiler::DefaultTaskFieldGetterFuncts::GetCompletedThreadId

Source/Developer/TraceInsights/Private/Insights/TaskGraphProfiler/ViewModels/TaskTable.cpp, строка 112 · function

```
FTableCellValue UE::Insights::TaskGraphProfiler::DefaultTaskFieldGetterFuncts::GetCompletedThreadId(const FTableColumn & Column,const FTaskEntry & Task)
```

AST · строки 112–112

```
112 Возвращает FTableCellValue((int64)Task.GetCompletedThreadId())
```

<a id="sym-977438"></a>

## UE::Insights::TaskGraphProfiler::DefaultTaskFieldGetterFuncts::GetDestroyedTimestamp

Source/Developer/TraceInsights/Private/Insights/TaskGraphProfiler/ViewModels/TaskTable.cpp, строка 114 · function

```
FTableCellValue UE::Insights::TaskGraphProfiler::DefaultTaskFieldGetterFuncts::GetDestroyedTimestamp(const FTableColumn & Column,const FTaskEntry & Task)
```

AST · строки 114–114

```
114 Возвращает FTableCellValue(Task.GetDestroyedTimestamp())
```

<a id="sym-977439"></a>

## UE::Insights::TaskGraphProfiler::DefaultTaskFieldGetterFuncts::GetDestroyedThreadId

Source/Developer/TraceInsights/Private/Insights/TaskGraphProfiler/ViewModels/TaskTable.cpp, строка 115 · function

```
FTableCellValue UE::Insights::TaskGraphProfiler::DefaultTaskFieldGetterFuncts::GetDestroyedThreadId(const FTableColumn & Column,const FTaskEntry & Task)
```

AST · строки 115–115

```
115 Возвращает FTableCellValue((int64)Task.GetDestroyedThreadId())
```

<a id="sym-977440"></a>

## UE::Insights::TaskGraphProfiler::DefaultTaskFieldGetterFuncts::GetTaskSize

Source/Developer/TraceInsights/Private/Insights/TaskGraphProfiler/ViewModels/TaskTable.cpp, строка 117 · function

```
FTableCellValue UE::Insights::TaskGraphProfiler::DefaultTaskFieldGetterFuncts::GetTaskSize(const FTableColumn & Column,const FTaskEntry & Task)
```

AST · строки 117–117

```
117 Возвращает FTableCellValue((int64)Task.GetTaskSize())
```

<a id="sym-977441"></a>

## UE::Insights::TaskGraphProfiler::DefaultTaskFieldGetterFuncts::GetNumParents

Source/Developer/TraceInsights/Private/Insights/TaskGraphProfiler/ViewModels/TaskTable.cpp, строка 119 · function

```
FTableCellValue UE::Insights::TaskGraphProfiler::DefaultTaskFieldGetterFuncts::GetNumParents(const FTableColumn & Column,const FTaskEntry & Task)
```

AST · строки 119–119

```
119 Возвращает FTableCellValue((int64)Task.GetNumParents())
```

<a id="sym-977442"></a>

## UE::Insights::TaskGraphProfiler::DefaultTaskFieldGetterFuncts::GetNumNested

Source/Developer/TraceInsights/Private/Insights/TaskGraphProfiler/ViewModels/TaskTable.cpp, строка 120 · function

```
FTableCellValue UE::Insights::TaskGraphProfiler::DefaultTaskFieldGetterFuncts::GetNumNested(const FTableColumn & Column,const FTaskEntry & Task)
```

AST · строки 120–120

```
120 Возвращает FTableCellValue((int64)Task.GetNumNested())
```

<a id="sym-977443"></a>

## UE::Insights::TaskGraphProfiler::DefaultTaskFieldGetterFuncts::GetNumSubsequents

Source/Developer/TraceInsights/Private/Insights/TaskGraphProfiler/ViewModels/TaskTable.cpp, строка 121 · function

```
FTableCellValue UE::Insights::TaskGraphProfiler::DefaultTaskFieldGetterFuncts::GetNumSubsequents(const FTableColumn & Column,const FTaskEntry & Task)
```

AST · строки 121–121

```
121 Возвращает FTableCellValue((int64)Task.GetNumSubsequents())
```

<a id="sym-977444"></a>

## UE::Insights::TaskGraphProfiler::DefaultTaskFieldGetterFuncts::GetNumPrerequisites

Source/Developer/TraceInsights/Private/Insights/TaskGraphProfiler/ViewModels/TaskTable.cpp, строка 122 · function

```
FTableCellValue UE::Insights::TaskGraphProfiler::DefaultTaskFieldGetterFuncts::GetNumPrerequisites(const FTableColumn & Column,const FTaskEntry & Task)
```

AST · строки 122–122

```
122 Возвращает FTableCellValue((int64)Task.GetNumPrerequisites())
```

<a id="sym-977445"></a>

## UE::Insights::TaskGraphProfiler::RelativeToPreviousTaskFieldGetterFuncts::GetCreatedTimestamp

Source/Developer/TraceInsights/Private/Insights/TaskGraphProfiler/ViewModels/TaskTable.cpp, строка 129 · function

```
FTableCellValue UE::Insights::TaskGraphProfiler::RelativeToPreviousTaskFieldGetterFuncts::GetCreatedTimestamp(const FTableColumn & Column,const FTaskEntry & Task)
```

AST · строки 129–129

```
129 Возвращает FTableCellValue(Task.GetCreatedTimestamp())
```

<a id="sym-977446"></a>

## UE::Insights::TaskGraphProfiler::RelativeToPreviousTaskFieldGetterFuncts::GetLaunchedTimestamp

Source/Developer/TraceInsights/Private/Insights/TaskGraphProfiler/ViewModels/TaskTable.cpp, строка 130 · function

```
FTableCellValue UE::Insights::TaskGraphProfiler::RelativeToPreviousTaskFieldGetterFuncts::GetLaunchedTimestamp(const FTableColumn & Column,const FTaskEntry & Task)
```

AST · строки 130–130

```
130 Возвращает FTableCellValue(GetRelativeValue(Task.GetLaunchedTimestamp(), Task.GetCreatedTimestamp()))
```

<a id="sym-977447"></a>

## UE::Insights::TaskGraphProfiler::RelativeToPreviousTaskFieldGetterFuncts::GetScheduledTimestamp

Source/Developer/TraceInsights/Private/Insights/TaskGraphProfiler/ViewModels/TaskTable.cpp, строка 131 · function

```
FTableCellValue UE::Insights::TaskGraphProfiler::RelativeToPreviousTaskFieldGetterFuncts::GetScheduledTimestamp(const FTableColumn & Column,const FTaskEntry & Task)
```

AST · строки 131–131

```
131 Возвращает FTableCellValue(GetRelativeValue(Task.GetScheduledTimestamp(), Task.GetLaunchedTimestamp()))
```

<a id="sym-977448"></a>

## UE::Insights::TaskGraphProfiler::RelativeToPreviousTaskFieldGetterFuncts::GetStartedTimestamp

Source/Developer/TraceInsights/Private/Insights/TaskGraphProfiler/ViewModels/TaskTable.cpp, строка 132 · function

```
FTableCellValue UE::Insights::TaskGraphProfiler::RelativeToPreviousTaskFieldGetterFuncts::GetStartedTimestamp(const FTableColumn & Column,const FTaskEntry & Task)
```

AST · строки 132–132

```
132 Возвращает FTableCellValue(GetRelativeValue(Task.GetStartedTimestamp(), Task.GetScheduledTimestamp()))
```

<a id="sym-977449"></a>

## UE::Insights::TaskGraphProfiler::RelativeToPreviousTaskFieldGetterFuncts::GetFinishedTimestamp

Source/Developer/TraceInsights/Private/Insights/TaskGraphProfiler/ViewModels/TaskTable.cpp, строка 133 · function

```
FTableCellValue UE::Insights::TaskGraphProfiler::RelativeToPreviousTaskFieldGetterFuncts::GetFinishedTimestamp(const FTableColumn & Column,const FTaskEntry & Task)
```

AST · строки 133–133

```
133 Возвращает FTableCellValue(GetRelativeValue(Task.GetFinishedTimestamp(), Task.GetStartedTimestamp()))
```

<a id="sym-977450"></a>

## UE::Insights::TaskGraphProfiler::RelativeToPreviousTaskFieldGetterFuncts::GetCompletedTimestamp

Source/Developer/TraceInsights/Private/Insights/TaskGraphProfiler/ViewModels/TaskTable.cpp, строка 134 · function

```
FTableCellValue UE::Insights::TaskGraphProfiler::RelativeToPreviousTaskFieldGetterFuncts::GetCompletedTimestamp(const FTableColumn & Column,const FTaskEntry & Task)
```

AST · строки 134–134

```
134 Возвращает FTableCellValue(GetRelativeValue(Task.GetCompletedTimestamp(), Task.GetFinishedTimestamp()))
```

<a id="sym-977451"></a>

## UE::Insights::TaskGraphProfiler::RelativeToPreviousTaskFieldGetterFuncts::GetDestroyedTimestamp

Source/Developer/TraceInsights/Private/Insights/TaskGraphProfiler/ViewModels/TaskTable.cpp, строка 135 · function

```
FTableCellValue UE::Insights::TaskGraphProfiler::RelativeToPreviousTaskFieldGetterFuncts::GetDestroyedTimestamp(const FTableColumn & Column,const FTaskEntry & Task)
```

AST · строки 135–135

```
135 Возвращает FTableCellValue(GetRelativeValue(Task.GetDestroyedTimestamp(), Task.GetCompletedTimestamp()))
```

<a id="sym-977452"></a>

## UE::Insights::TaskGraphProfiler::RelativeToCreatedTaskFieldGetterFuncts::GetCreatedTimestamp

Source/Developer/TraceInsights/Private/Insights/TaskGraphProfiler/ViewModels/TaskTable.cpp, строка 142 · function

```
FTableCellValue UE::Insights::TaskGraphProfiler::RelativeToCreatedTaskFieldGetterFuncts::GetCreatedTimestamp(const FTableColumn & Column,const FTaskEntry & Task)
```

AST · строки 142–142

```
142 Возвращает FTableCellValue(Task.GetCreatedTimestamp())
```

<a id="sym-977453"></a>

## UE::Insights::TaskGraphProfiler::RelativeToCreatedTaskFieldGetterFuncts::GetLaunchedTimestamp

Source/Developer/TraceInsights/Private/Insights/TaskGraphProfiler/ViewModels/TaskTable.cpp, строка 143 · function

```
FTableCellValue UE::Insights::TaskGraphProfiler::RelativeToCreatedTaskFieldGetterFuncts::GetLaunchedTimestamp(const FTableColumn & Column,const FTaskEntry & Task)
```

AST · строки 143–143

```
143 Возвращает FTableCellValue(GetRelativeValue(Task.GetLaunchedTimestamp(), Task.GetCreatedTimestamp()))
```

<a id="sym-977454"></a>

## UE::Insights::TaskGraphProfiler::RelativeToCreatedTaskFieldGetterFuncts::GetScheduledTimestamp

Source/Developer/TraceInsights/Private/Insights/TaskGraphProfiler/ViewModels/TaskTable.cpp, строка 144 · function

```
FTableCellValue UE::Insights::TaskGraphProfiler::RelativeToCreatedTaskFieldGetterFuncts::GetScheduledTimestamp(const FTableColumn & Column,const FTaskEntry & Task)
```

AST · строки 144–144

```
144 Возвращает FTableCellValue(GetRelativeValue(Task.GetScheduledTimestamp(), Task.GetCreatedTimestamp()))
```

<a id="sym-977455"></a>

## UE::Insights::TaskGraphProfiler::RelativeToCreatedTaskFieldGetterFuncts::GetStartedTimestamp

Source/Developer/TraceInsights/Private/Insights/TaskGraphProfiler/ViewModels/TaskTable.cpp, строка 145 · function

```
FTableCellValue UE::Insights::TaskGraphProfiler::RelativeToCreatedTaskFieldGetterFuncts::GetStartedTimestamp(const FTableColumn & Column,const FTaskEntry & Task)
```

AST · строки 145–145

```
145 Возвращает FTableCellValue(GetRelativeValue(Task.GetStartedTimestamp(), Task.GetCreatedTimestamp()))
```

<a id="sym-977456"></a>

## UE::Insights::TaskGraphProfiler::RelativeToCreatedTaskFieldGetterFuncts::GetFinishedTimestamp

Source/Developer/TraceInsights/Private/Insights/TaskGraphProfiler/ViewModels/TaskTable.cpp, строка 146 · function

```
FTableCellValue UE::Insights::TaskGraphProfiler::RelativeToCreatedTaskFieldGetterFuncts::GetFinishedTimestamp(const FTableColumn & Column,const FTaskEntry & Task)
```

AST · строки 146–146

```
146 Возвращает FTableCellValue(GetRelativeValue(Task.GetFinishedTimestamp(), Task.GetCreatedTimestamp()))
```

<a id="sym-977457"></a>

## UE::Insights::TaskGraphProfiler::RelativeToCreatedTaskFieldGetterFuncts::GetCompletedTimestamp

Source/Developer/TraceInsights/Private/Insights/TaskGraphProfiler/ViewModels/TaskTable.cpp, строка 147 · function

```
FTableCellValue UE::Insights::TaskGraphProfiler::RelativeToCreatedTaskFieldGetterFuncts::GetCompletedTimestamp(const FTableColumn & Column,const FTaskEntry & Task)
```

AST · строки 147–147

```
147 Возвращает FTableCellValue(GetRelativeValue(Task.GetCompletedTimestamp(), Task.GetCreatedTimestamp()))
```

<a id="sym-977458"></a>

## UE::Insights::TaskGraphProfiler::RelativeToCreatedTaskFieldGetterFuncts::GetDestroyedTimestamp

Source/Developer/TraceInsights/Private/Insights/TaskGraphProfiler/ViewModels/TaskTable.cpp, строка 148 · function

```
FTableCellValue UE::Insights::TaskGraphProfiler::RelativeToCreatedTaskFieldGetterFuncts::GetDestroyedTimestamp(const FTableColumn & Column,const FTaskEntry & Task)
```

AST · строки 148–148

```
148 Возвращает FTableCellValue(GetRelativeValue(Task.GetDestroyedTimestamp(), Task.GetCreatedTimestamp()))
```

<a id="sym-977459"></a>

## UE::Insights::TaskGraphProfiler::FTaskDoubleValueFormatterAsTimeAuto::FormatValue

Source/Developer/TraceInsights/Private/Insights/TaskGraphProfiler/ViewModels/TaskTable.cpp, строка 156 · function

```
FText UE::Insights::TaskGraphProfiler::FTaskDoubleValueFormatterAsTimeAuto::FormatValue(const TOptional<FTableCellValue> & InValue) const
```

AST · строки 156–168

```
158 Если (InValue.IsSet())
160   Объявляет — const double Value = InValue.GetValue().Double;
161   Если (Value != TraceServices::FTaskInfo::InvalidTimestamp)
163     Возвращает FText::FromString(FormatTimeAuto(Value))
167 Возвращает FText::FromString(TEXT("N/A"))
```

<a id="sym-977460"></a>

## UE::Insights::TaskGraphProfiler::FTaskDoubleValueFormatterAsTimeAuto::FormatValueForTooltip

Source/Developer/TraceInsights/Private/Insights/TaskGraphProfiler/ViewModels/TaskTable.cpp, строка 170 · function

```
FText UE::Insights::TaskGraphProfiler::FTaskDoubleValueFormatterAsTimeAuto::FormatValueForTooltip(const TOptional<FTableCellValue> & InValue) const
```

AST · строки 170–186

```
172 Если (InValue.IsSet())
174   Объявляет — const double Value = InValue.GetValue().Double;
175   Если (Value == 0.0)
177     Возвращает FText::FromString(TEXT("0"))
179   Иначе
179     Если (Value != TraceServices::FTaskInfo::InvalidTimestamp)
181       Возвращает FText::FromString(FString::Printf(TEXT("%f (%s)"), Value, *FormatTimeAuto(Value)))
185 Возвращает FText::FromString(TEXT("N/A"))
```

<a id="sym-977461"></a>

## UE::Insights::TaskGraphProfiler::FTaskTable::FTaskTable

Source/Developer/TraceInsights/Private/Insights/TaskGraphProfiler/ViewModels/TaskTable.cpp, строка 193 · function

```
UE::Insights::TaskGraphProfiler::FTaskTable::FTaskTable()
```

AST · строки 193–195

```
194 Пустое тело функции.
```

<a id="sym-977462"></a>

## UE::Insights::TaskGraphProfiler::FTaskTable::~FTaskTable

Source/Developer/TraceInsights/Private/Insights/TaskGraphProfiler/ViewModels/TaskTable.cpp, строка 199 · function

```
UE::Insights::TaskGraphProfiler::FTaskTable::~FTaskTable()
```

AST · строки 199–201

```
200 Пустое тело функции.
```

<a id="sym-977463"></a>

## UE::Insights::TaskGraphProfiler::FTaskTable::Reset

Source/Developer/TraceInsights/Private/Insights/TaskGraphProfiler/ViewModels/TaskTable.cpp, строка 205 · function

```
void UE::Insights::TaskGraphProfiler::FTaskTable::Reset()
```

AST · строки 205–210

```
207 Вызывает FTable::Reset()
209 Вызывает AddDefaultColumns()
```

<a id="sym-977464"></a>

## UE::Insights::TaskGraphProfiler::FTaskTable::AddDefaultColumns

Source/Developer/TraceInsights/Private/Insights/TaskGraphProfiler/ViewModels/TaskTable.cpp, строка 214 · function

```
void UE::Insights::TaskGraphProfiler::FTaskTable::AddDefaultColumns()
```

AST · строки 214–823

```
216 Объявляет — using namespace UE::Insights;
221 Объявляет — const int32 HierarchyColumnIndex = -1;
222 Объявляет — const TCHAR* HierarchyColumnName = nullptr;
223 Вызывает AddHierarchyColumn(HierarchyColumnIndex, HierarchyColumnName)
225 Объявляет — const TSharedRef<FTableColumn>& ColumnRef = GetColumns()[0];
226 Вызывает ColumnRef->SetInitialWidth(100.0f)
227 Вызывает ColumnRef->SetShortName(LOCTEXT("TaskColumnName", "Hierarchy"))
228 Вызывает ColumnRef->SetTitleName(LOCTEXT("TaskColumnTitle", "Task Hierarchy"))
229 Вызывает ColumnRef->SetDescription(LOCTEXT("TaskColumnDesc", "Hierarchy of the task's tree"))
232 Объявляет — int32 ColumnIndex = 0;
237 Объявляет — TSharedRef<FTableColumn> ColumnRef = MakeShared<FTableColumn>(FTaskTableColumns::DebugNameColumnId);
238 Объявляет — FTableColumn& Column = *ColumnRef;
240 Вызывает Column.SetIndex(ColumnIndex++)
242 Вызывает Column.SetShortName(LOCTEXT("DebugNameColumnName", "DebugName"))
243 Вызывает Column.SetTitleName(LOCTEXT("DebugNameColumnTitle", "DebugName"))
244 Вызывает Column.SetDescription(LOCTEXT("DebugNameColumnDesc", "DebugName"))
246 Вызывает Column.SetFlags(ETableColumnFlags::ShouldBeVisible | ETableColumnFlags::CanBeHidden | ETableColumnFlags::CanBeFiltered)
248 Вызывает Column.SetHorizontalAlignment(HAlign_Left)
249 Вызывает Column.SetInitialWidth(200.0f)
251 Вызывает Column.SetDataType(ETableCellDataType::CString)
253 Объявляет — TSharedRef<ITableCellValueGetter> Getter = MakeShared<FTaskColumnValueGetter<DefaultTaskFieldGetterFuncts::GetDebugName>>();
254 Вызывает Column.SetValueGetter(Getter)
256 Объявляет — TSharedRef<ITableCellValueFormatter> Formatter = MakeShared<FCStringValueFormatterAsText>();
257 Вызывает Column.SetValueFormatter(Formatter)
259 Объявляет — TSharedRef<ITableCellValueSorter> Sorter = MakeShared<FSorterByCStringValue>(ColumnRef);
260 Вызывает Column.SetValueSorter(Sorter)
262 Вызывает Column.SetAggregation(ETableColumnAggregation::SameValue)
264 Вызывает AddColumn(ColumnRef)
270 Объявляет — TSharedRef<FTableColumn> ColumnRef = MakeShared<FTableColumn>(FTaskTableColumns::CreatedTimestampColumnId);
271 Объявляет — FTableColumn& Column = *ColumnRef;
273 Вызывает Column.SetIndex(ColumnIndex++)
275 Вызывает Column.SetShortName(LOCTEXT("CreatedTimestampColumnName", "Created"))
276 Вызывает Column.SetTitleName(LOCTEXT("CreatedTimestampColumnTitle", "Created"))
277 Вызывает Column.SetDescription(LOCTEXT("CreatedTimestampColumnDesc", "The time when the task was created."))
279 Вызывает Column.SetFlags(ETableColumnFlags::ShouldBeVisible | ETableColumnFlags::CanBeHidden | ETableColumnFlags::CanBeFiltered)
281 Вызывает Column.SetHorizontalAlignment(HAlign_Left)
282 Вызывает Column.SetInitialWidth(100.0f)
284 Вызывает Column.SetDataType(ETableCellDataType::Double)
286 Объявляет — TSharedRef<ITableCellValueGetter> Getter = MakeShared<FTaskColumnValueGetter<DefaultTaskFieldGetterFuncts::GetCreatedTimestamp>>();
287 Вызывает Column.SetValueGetter(Getter)
289 Объявляет — TSharedRef<ITableCellValueFormatter> Formatter = MakeShared<FTaskDoubleValueFormatterAsTimeAuto>();
290 Вызывает Column.SetValueFormatter(Formatter)
292 Объявляет — TSharedRef<ITableCellValueSorter> Sorter = MakeShared<FSorterByDoubleValue>(ColumnRef);
293 Вызывает Column.SetValueSorter(Sorter)
295 Вызывает Column.SetAggregation(ETableColumnAggregation::Min)
297 Вызывает AddColumn(ColumnRef)
302 Объявляет — TSharedRef<FTableColumn> ColumnRef = MakeShared<FTableColumn>(FTaskTableColumns::CreatedThreadIdColumnId);
303 Объявляет — FTableColumn& Column = *ColumnRef;
305 Вызывает Column.SetIndex(ColumnIndex++)
307 Вызывает Column.SetShortName(LOCTEXT("CreatedThreadIdColumnName", "Created Thread Id"))
308 Вызывает Column.SetTitleName(LOCTEXT("CreatedThreadIdColumnTitle", "Created Thread Id"))
309 Вызывает Column.SetDescription(LOCTEXT("CreatedThreadIdColumnDesc", "The thread the task was created on."))
311 Вызывает Column.SetFlags(ETableColumnFlags::CanBeHidden | ETableColumnFlags::CanBeFiltered)
313 Вызывает Column.SetHorizontalAlignment(HAlign_Left)
314 Вызывает Column.SetInitialWidth(100.0f)
316 Вызывает Column.SetDataType(ETableCellDataType::Int64)
318 Объявляет — TSharedRef<ITableCellValueGetter> Getter = MakeShared<FTaskColumnValueGetter<DefaultTaskFieldGetterFuncts::GetCreatedThreadId>>();
319 Вызывает Column.SetValueGetter(Getter)
321 Объявляет — TSharedRef<ITableCellValueFormatter> Formatter = MakeShared<FInt64ValueFormatterAsNumber>();
322 Вызывает Column.SetValueFormatter(Formatter)
324 Объявляет — TSharedRef<ITableCellValueSorter> Sorter = MakeShared<FSorterByInt64Value>(ColumnRef);
325 Вызывает Column.SetValueSorter(Sorter)
327 Вызывает AddColumn(ColumnRef)
333 Объявляет — TSharedRef<FTableColumn> ColumnRef = MakeShared<FTableColumn>(FTaskTableColumns::LaunchedTimestampColumnId);
334 Объявляет — FTableColumn& Column = *ColumnRef;
336 Вызывает Column.SetIndex(ColumnIndex++)
338 Вызывает Column.SetShortName(LOCTEXT("LaunchedTimestampColumnName", "Launched"))
339 Вызывает Column.SetTitleName(LOCTEXT("LaunchedTimestampColumnTitle", "Launched"))
340 Вызывает Column.SetDescription(LOCTEXT("LaunchedTimestampColumnDesc", "The time when the task was Launched."))
342 Вызывает Column.SetFlags(ETableColumnFlags::ShouldBeVisible | ETableColumnFlags::CanBeHidden | ETableColumnFlags::CanBeFiltered)
344 Вызывает Column.SetHorizontalAlignment(HAlign_Left)
345 Вызывает Column.SetInitialWidth(100.0f)
347 Вызывает Column.SetDataType(ETableCellDataType::Double)
349 Объявляет — TSharedRef<ITableCellValueGetter> Getter = MakeShared<FTaskColumnValueGetter<DefaultTaskFieldGetterFuncts::GetLaunchedTimestamp>>();
350 Вызывает Column.SetValueGetter(Getter)
352 Объявляет — TSharedRef<ITableCellValueFormatter> Formatter = MakeShared<FTaskDoubleValueFormatterAsTimeAuto>();
353 Вызывает Column.SetValueFormatter(Formatter)
355 Объявляет — TSharedRef<ITableCellValueSorter> Sorter = MakeShared<FSorterByDoubleValue>(ColumnRef);
356 Вызывает Column.SetValueSorter(Sorter)
358 Вызывает Column.SetAggregation(ETableColumnAggregation::Min)
360 Вызывает AddColumn(ColumnRef)
365 Объявляет — TSharedRef<FTableColumn> ColumnRef = MakeShared<FTableColumn>(FTaskTableColumns::LaunchedThreadIdColumnId);
366 Объявляет — FTableColumn& Column = *ColumnRef;
368 Вызывает Column.SetIndex(ColumnIndex++)
370 Вызывает Column.SetShortName(LOCTEXT("LaunchedThreadIdColumnName", "Launched Thread Id"))
371 Вызывает Column.SetTitleName(LOCTEXT("LaunchedThreadIdColumnTitle", "Launched Thread Id"))
372 Вызывает Column.SetDescription(LOCTEXT("LaunchedThreadIdColumnDesc", "The thread the task was Launched on."))
374 Вызывает Column.SetFlags(ETableColumnFlags::CanBeHidden | ETableColumnFlags::CanBeFiltered)
376 Вызывает Column.SetHorizontalAlignment(HAlign_Left)
377 Вызывает Column.SetInitialWidth(100.0f)
379 Вызывает Column.SetDataType(ETableCellDataType::Int64)
381 Объявляет — TSharedRef<ITableCellValueGetter> Getter = MakeShared<FTaskColumnValueGetter<DefaultTaskFieldGetterFuncts::GetLaunchedThreadId>>();
381 Операция — ;
382 Вызывает Column.SetValueGetter(Getter)
384 Объявляет — TSharedRef<ITableCellValueFormatter> Formatter = MakeShared<FInt64ValueFormatterAsNumber>();
385 Вызывает Column.SetValueFormatter(Formatter)
387 Объявляет — TSharedRef<ITableCellValueSorter> Sorter = MakeShared<FSorterByInt64Value>(ColumnRef);
388 Вызывает Column.SetValueSorter(Sorter)
390 Вызывает AddColumn(ColumnRef)
396 Объявляет — TSharedRef<FTableColumn> ColumnRef = MakeShared<FTableColumn>(FTaskTableColumns::ScheduledTimestampColumnId);
397 Объявляет — FTableColumn& Column = *ColumnRef;
399 Вызывает Column.SetIndex(ColumnIndex++)
401 Вызывает Column.SetShortName(LOCTEXT("ScheduledTimestampColumnName", "Scheduled"))
402 Вызывает Column.SetTitleName(LOCTEXT("ScheduledTimestampColumnTitle", "Scheduled"))
403 Вызывает Column.SetDescription(LOCTEXT("ScheduledTimestampColumnDesc", "The time when the task was Scheduled."))
405 Вызывает Column.SetFlags(ETableColumnFlags::ShouldBeVisible | ETableColumnFlags::CanBeHidden | ETableColumnFlags::CanBeFiltered)
407 Вызывает Column.SetHorizontalAlignment(HAlign_Left)
408 Вызывает Column.SetInitialWidth(100.0f)
410 Вызывает Column.SetDataType(ETableCellDataType::Double)
412 Объявляет — TSharedRef<ITableCellValueGetter> Getter = MakeShared<FTaskColumnValueGetter<DefaultTaskFieldGetterFuncts::GetScheduledTimestamp>>();
413 Вызывает Column.SetValueGetter(Getter)
415 Объявляет — TSharedRef<ITableCellValueFormatter> Formatter = MakeShared<FTaskDoubleValueFormatterAsTimeAuto>();
416 Вызывает Column.SetValueFormatter(Formatter)
418 Объявляет — TSharedRef<ITableCellValueSorter> Sorter = MakeShared<FSorterByDoubleValue>(ColumnRef);
419 Вызывает Column.SetValueSorter(Sorter)
421 Вызывает Column.SetAggregation(ETableColumnAggregation::Min)
423 Вызывает AddColumn(ColumnRef)
428 Объявляет — TSharedRef<FTableColumn> ColumnRef = MakeShared<FTableColumn>(FTaskTableColumns::ScheduledThreadIdColumnId);
429 Объявляет — FTableColumn& Column = *ColumnRef;
431 Вызывает Column.SetIndex(ColumnIndex++)
433 Вызывает Column.SetShortName(LOCTEXT("ScheduledThreadIdColumnName", "Scheduled Thread Id"))
434 Вызывает Column.SetTitleName(LOCTEXT("ScheduledThreadIdColumnTitle", "Scheduled Thread Id"))
435 Вызывает Column.SetDescription(LOCTEXT("ScheduledThreadIdColumnDesc", "The thread the task was Scheduled on."))
437 Вызывает Column.SetFlags(ETableColumnFlags::CanBeHidden | ETableColumnFlags::CanBeFiltered)
439 Вызывает Column.SetHorizontalAlignment(HAlign_Left)
440 Вызывает Column.SetInitialWidth(100.0f)
442 Вызывает Column.SetDataType(ETableCellDataType::Int64)
444 Объявляет — TSharedRef<ITableCellValueGetter> Getter = MakeShared<FTaskColumnValueGetter<DefaultTaskFieldGetterFuncts::GetScheduledThreadId>>();
445 Вызывает Column.SetValueGetter(Getter)
447 Объявляет — TSharedRef<ITableCellValueFormatter> Formatter = MakeShared<FInt64ValueFormatterAsNumber>();
448 Вызывает Column.SetValueFormatter(Formatter)
450 Объявляет — TSharedRef<ITableCellValueSorter> Sorter = MakeShared<FSorterByInt64Value>(ColumnRef);
451 Вызывает Column.SetValueSorter(Sorter)
453 Вызывает AddColumn(ColumnRef)
458 Объявляет — TSharedRef<FTableColumn> ColumnRef = MakeShared<FTableColumn>(FTaskTableColumns::StartedTimestampColumnId);
459 Объявляет — FTableColumn& Column = *ColumnRef;
461 Вызывает Column.SetIndex(ColumnIndex++)
463 Вызывает Column.SetShortName(LOCTEXT("StartedTimestampColumnName", "Started"))
464 Вызывает Column.SetTitleName(LOCTEXT("StartedTimestampColumnTitle", "Started"))
465 Вызывает Column.SetDescription(LOCTEXT("StartedTimestampColumnDesc", "The time when the task was Started."))
467 Вызывает Column.SetFlags(ETableColumnFlags::ShouldBeVisible | ETableColumnFlags::CanBeHidden | ETableColumnFlags::CanBeFiltered)
469 Вызывает Column.SetHorizontalAlignment(HAlign_Left)
470 Вызывает Column.SetInitialWidth(100.0f)
472 Вызывает Column.SetDataType(ETableCellDataType::Double)
474 Объявляет — TSharedRef<ITableCellValueGetter> Getter = MakeShared<FTaskColumnValueGetter<DefaultTaskFieldGetterFuncts::GetStartedTimestamp>>();
475 Вызывает Column.SetValueGetter(Getter)
477 Объявляет — TSharedRef<ITableCellValueFormatter> Formatter = MakeShared<FTaskDoubleValueFormatterAsTimeAuto>();
478 Вызывает Column.SetValueFormatter(Formatter)
480 Объявляет — TSharedRef<ITableCellValueSorter> Sorter = MakeShared<FSorterByDoubleValue>(ColumnRef);
481 Вызывает Column.SetValueSorter(Sorter)
483 Вызывает Column.SetAggregation(ETableColumnAggregation::Min)
485 Вызывает AddColumn(ColumnRef)
490 Объявляет — TSharedRef<FTableColumn> ColumnRef = MakeShared<FTableColumn>(FTaskTableColumns::StartedThreadIdColumnId);
491 Объявляет — FTableColumn& Column = *ColumnRef;
493 Вызывает Column.SetIndex(ColumnIndex++)
495 Вызывает Column.SetShortName(LOCTEXT("StartedThreadIdColumnName", "Started Thread Id"))
496 Вызывает Column.SetTitleName(LOCTEXT("StartedThreadIdColumnTitle", "Started Thread Id"))
497 Вызывает Column.SetDescription(LOCTEXT("StartedThreadIdColumnDesc", "The thread the task was Started on."))
499 Вызывает Column.SetFlags(ETableColumnFlags::CanBeHidden | ETableColumnFlags::CanBeFiltered)
501 Вызывает Column.SetHorizontalAlignment(HAlign_Left)
502 Вызывает Column.SetInitialWidth(100.0f)
504 Вызывает Column.SetDataType(ETableCellDataType::Int64)
506 Объявляет — TSharedRef<ITableCellValueGetter> Getter = MakeShared<FTaskColumnValueGetter<DefaultTaskFieldGetterFuncts::GetStartedThreadId>>();
507 Вызывает Column.SetValueGetter(Getter)
509 Объявляет — TSharedRef<ITableCellValueFormatter> Formatter = MakeShared<FInt64ValueFormatterAsNumber>();
510 Вызывает Column.SetValueFormatter(Formatter)
512 Объявляет — TSharedRef<ITableCellValueSorter> Sorter = MakeShared<FSorterByInt64Value>(ColumnRef);
513 Вызывает Column.SetValueSorter(Sorter)
515 Вызывает AddColumn(ColumnRef)
520 Объявляет — TSharedRef<FTableColumn> ColumnRef = MakeShared<FTableColumn>(FTaskTableColumns::FinishedTimestampColumnId);
521 Объявляет — FTableColumn& Column = *ColumnRef;
523 Вызывает Column.SetIndex(ColumnIndex++)
525 Вызывает Column.SetShortName(LOCTEXT("FinishedTimestampColumnName", "Finished"))
526 Вызывает Column.SetTitleName(LOCTEXT("FinishedTimestampColumnTitle", "Finished"))
527 Вызывает Column.SetDescription(LOCTEXT("FinishedTimestampColumnDesc", "The time when the task was Finished."))
529 Вызывает Column.SetFlags(ETableColumnFlags::ShouldBeVisible | ETableColumnFlags::CanBeHidden | ETableColumnFlags::CanBeFiltered)
531 Вызывает Column.SetHorizontalAlignment(HAlign_Left)
532 Вызывает Column.SetInitialWidth(100.0f)
534 Вызывает Column.SetDataType(ETableCellDataType::Double)
536 Объявляет — TSharedRef<ITableCellValueGetter> Getter = MakeShared<FTaskColumnValueGetter<DefaultTaskFieldGetterFuncts::GetFinishedTimestamp>>();
537 Вызывает Column.SetValueGetter(Getter)
539 Объявляет — TSharedRef<ITableCellValueFormatter> Formatter = MakeShared<FTaskDoubleValueFormatterAsTimeAuto>();
540 Вызывает Column.SetValueFormatter(Formatter)
542 Объявляет — TSharedRef<ITableCellValueSorter> Sorter = MakeShared<FSorterByDoubleValue>(ColumnRef);
543 Вызывает Column.SetValueSorter(Sorter)
545 Вызывает Column.SetAggregation(ETableColumnAggregation::Min)
547 Вызывает AddColumn(ColumnRef)
552 Объявляет — TSharedRef<FTableColumn> ColumnRef = MakeShared<FTableColumn>(FTaskTableColumns::CompletedTimestampColumnId);
553 Объявляет — FTableColumn& Column = *ColumnRef;
555 Вызывает Column.SetIndex(ColumnIndex++)
557 Вызывает Column.SetShortName(LOCTEXT("CompletedTimestampColumnName", "Completed"))
558 Вызывает Column.SetTitleName(LOCTEXT("CompletedTimestampColumnTitle", "Completed"))
559 Вызывает Column.SetDescription(LOCTEXT("CompletedTimestampColumnDesc", "The time when the task was Completed."))
561 Вызывает Column.SetFlags(ETableColumnFlags::ShouldBeVisible | ETableColumnFlags::CanBeHidden | ETableColumnFlags::CanBeFiltered)
563 Вызывает Column.SetHorizontalAlignment(HAlign_Left)
564 Вызывает Column.SetInitialWidth(100.0f)
566 Вызывает Column.SetDataType(ETableCellDataType::Double)
568 Объявляет — TSharedRef<ITableCellValueGetter> Getter = MakeShared<FTaskColumnValueGetter<DefaultTaskFieldGetterFuncts::GetCompletedTimestamp>>();
569 Вызывает Column.SetValueGetter(Getter)
571 Объявляет — TSharedRef<ITableCellValueFormatter> Formatter = MakeShared<FTaskDoubleValueFormatterAsTimeAuto>();
572 Вызывает Column.SetValueFormatter(Formatter)
574 Объявляет — TSharedRef<ITableCellValueSorter> Sorter = MakeShared<FSorterByDoubleValue>(ColumnRef);
575 Вызывает Column.SetValueSorter(Sorter)
577 Вызывает Column.SetAggregation(ETableColumnAggregation::Min)
579 Вызывает AddColumn(ColumnRef)
584 Объявляет — TSharedRef<FTableColumn> ColumnRef = MakeShared<FTableColumn>(FTaskTableColumns::CompletedThreadIdColumnId);
585 Объявляет — FTableColumn& Column = *ColumnRef;
587 Вызывает Column.SetIndex(ColumnIndex++)
589 Вызывает Column.SetShortName(LOCTEXT("CompletedThreadIdColumnName", "Completed Thread Id"))
590 Вызывает Column.SetTitleName(LOCTEXT("CompletedThreadIdColumnTitle", "Completed Thread Id"))
591 Вызывает Column.SetDescription(LOCTEXT("CompletedThreadIdColumnDesc", "The thread the task was Completed on."))
593 Вызывает Column.SetFlags(ETableColumnFlags::CanBeHidden | ETableColumnFlags::CanBeFiltered)
595 Вызывает Column.SetHorizontalAlignment(HAlign_Left)
596 Вызывает Column.SetInitialWidth(100.0f)
598 Вызывает Column.SetDataType(ETableCellDataType::Int64)
600 Объявляет — TSharedRef<ITableCellValueGetter> Getter = MakeShared<FTaskColumnValueGetter<DefaultTaskFieldGetterFuncts::GetCompletedThreadId>>();
601 Вызывает Column.SetValueGetter(Getter)
603 Объявляет — TSharedRef<ITableCellValueFormatter> Formatter = MakeShared<FInt64ValueFormatterAsNumber>();
604 Вызывает Column.SetValueFormatter(Formatter)
606 Объявляет — TSharedRef<ITableCellValueSorter> Sorter = MakeShared<FSorterByInt64Value>(ColumnRef);
607 Вызывает Column.SetValueSorter(Sorter)
609 Вызывает AddColumn(ColumnRef)
614 Объявляет — TSharedRef<FTableColumn> ColumnRef = MakeShared<FTableColumn>(FTaskTableColumns::DestroyedTimestampColumnId);
615 Объявляет — FTableColumn& Column = *ColumnRef;
617 Вызывает Column.SetIndex(ColumnIndex++)
619 Вызывает Column.SetShortName(LOCTEXT("DestroyedTimestampColumnName", "Destroyed"))
620 Вызывает Column.SetTitleName(LOCTEXT("DestroyedTimestampColumnTitle", "Destroyed"))
621 Вызывает Column.SetDescription(LOCTEXT("DestroyedTimestampColumnDesc", "The time when the task was Destroyed."))
623 Вызывает Column.SetFlags(ETableColumnFlags::ShouldBeVisible | ETableColumnFlags::CanBeHidden | ETableColumnFlags::CanBeFiltered)
625 Вызывает Column.SetHorizontalAlignment(HAlign_Left)
626 Вызывает Column.SetInitialWidth(100.0f)
628 Вызывает Column.SetDataType(ETableCellDataType::Double)
630 Объявляет — TSharedRef<ITableCellValueGetter> Getter = MakeShared<FTaskColumnValueGetter<DefaultTaskFieldGetterFuncts::GetDestroyedTimestamp>>();
631 Вызывает Column.SetValueGetter(Getter)
633 Объявляет — TSharedRef<ITableCellValueFormatter> Formatter = MakeShared<FTaskDoubleValueFormatterAsTimeAuto>();
634 Вызывает Column.SetValueFormatter(Formatter)
636 Объявляет — TSharedRef<ITableCellValueSorter> Sorter = MakeShared<FSorterByDoubleValue>(ColumnRef);
637 Вызывает Column.SetValueSorter(Sorter)
639 Вызывает Column.SetAggregation(ETableColumnAggregation::Min)
641 Вызывает AddColumn(ColumnRef)
646 Объявляет — TSharedRef<FTableColumn> ColumnRef = MakeShared<FTableColumn>(FTaskTableColumns::DestroyedThreadIdColumnId);
647 Объявляет — FTableColumn& Column = *ColumnRef;
649 Вызывает Column.SetIndex(ColumnIndex++)
651 Вызывает Column.SetShortName(LOCTEXT("DestroyedThreadIdColumnName", "Destroyed Thread Id"))
652 Вызывает Column.SetTitleName(LOCTEXT("DestroyedThreadIdColumnTitle", "Destroyed Thread Id"))
653 Вызывает Column.SetDescription(LOCTEXT("DestroyedThreadIdColumnDesc", "The thread the task was Destroyed on."))
655 Вызывает Column.SetFlags(ETableColumnFlags::CanBeHidden | ETableColumnFlags::CanBeFiltered)
657 Вызывает Column.SetHorizontalAlignment(HAlign_Left)
658 Вызывает Column.SetInitialWidth(100.0f)
660 Вызывает Column.SetDataType(ETableCellDataType::Int64)
662 Объявляет — TSharedRef<ITableCellValueGetter> Getter = MakeShared<FTaskColumnValueGetter<DefaultTaskFieldGetterFuncts::GetDestroyedThreadId>>();
663 Вызывает Column.SetValueGetter(Getter)
665 Объявляет — TSharedRef<ITableCellValueFormatter> Formatter = MakeShared<FInt64ValueFormatterAsNumber>();
666 Вызывает Column.SetValueFormatter(Formatter)
668 Объявляет — TSharedRef<ITableCellValueSorter> Sorter = MakeShared<FSorterByInt64Value>(ColumnRef);
669 Вызывает Column.SetValueSorter(Sorter)
671 Вызывает AddColumn(ColumnRef)
676 Объявляет — TSharedRef<FTableColumn> ColumnRef = MakeShared<FTableColumn>(FTaskTableColumns::TaskSizeColumnId);
677 Объявляет — FTableColumn& Column = *ColumnRef;
679 Вызывает Column.SetIndex(ColumnIndex++)
681 Вызывает Column.SetShortName(LOCTEXT("TaskSizeColumnName", "Task Size"))
682 Вызывает Column.SetTitleName(LOCTEXT("TaskSizeColumnTitle", "Task Size"))
683 Вызывает Column.SetDescription(LOCTEXT("TaskSizeColumnDesc", "The size of the task including user-provided task body."))
685 Вызывает Column.SetFlags(ETableColumnFlags::ShouldBeVisible | ETableColumnFlags::CanBeHidden | ETableColumnFlags::CanBeFiltered)
687 Вызывает Column.SetHorizontalAlignment(HAlign_Left)
688 Вызывает Column.SetInitialWidth(60.0f)
690 Вызывает Column.SetDataType(ETableCellDataType::Int64)
692 Объявляет — TSharedRef<ITableCellValueGetter> Getter = MakeShared<FTaskColumnValueGetter<DefaultTaskFieldGetterFuncts::GetTaskSize>>();
693 Вызывает Column.SetValueGetter(Getter)
695 Объявляет — TSharedRef<ITableCellValueFormatter> Formatter = MakeShared<FInt64ValueFormatterAsNumber>();
696 Вызывает Column.SetValueFormatter(Formatter)
698 Объявляет — TSharedRef<ITableCellValueSorter> Sorter = MakeShared<FSorterByInt64Value>(ColumnRef);
699 Вызывает Column.SetValueSorter(Sorter)
701 Вызывает AddColumn(ColumnRef)
706 Объявляет — TSharedRef<FTableColumn> ColumnRef = MakeShared<FTableColumn>(FTaskTableColumns::NumParentColumnId);
707 Объявляет — FTableColumn& Column = *ColumnRef;
709 Вызывает Column.SetIndex(ColumnIndex++)
711 Вызывает Column.SetShortName(LOCTEXT("ParentTasksColumnName", "Parent Tasks"))
712 Вызывает Column.SetTitleName(LOCTEXT("ParentTasksColumnTitle", "Parent Tasks"))
713 Вызывает Column.SetDescription(LOCTEXT("ParentTasksColumnDesc", "The number of parent tasks."))
715 Вызывает Column.SetFlags(ETableColumnFlags::ShouldBeVisible | ETableColumnFlags::CanBeHidden | ETableColumnFlags::CanBeFiltered)
717 Вызывает Column.SetHorizontalAlignment(HAlign_Left)
718 Вызывает Column.SetInitialWidth(100.0f)
720 Вызывает Column.SetDataType(ETableCellDataType::Int64)
722 Объявляет — TSharedRef<ITableCellValueGetter> Getter = MakeShared<FTaskColumnValueGetter<DefaultTaskFieldGetterFuncts::GetNumParents>>();
723 Вызывает Column.SetValueGetter(Getter)
725 Объявляет — TSharedRef<ITableCellValueFormatter> Formatter = MakeShared<FInt64ValueFormatterAsNumber>();
726 Вызывает Column.SetValueFormatter(Formatter)
728 Объявляет — TSharedRef<ITableCellValueSorter> Sorter = MakeShared<FSorterByInt64Value>(ColumnRef);
729 Вызывает Column.SetValueSorter(Sorter)
731 Вызывает AddColumn(ColumnRef)
736 Объявляет — TSharedRef<FTableColumn> ColumnRef = MakeShared<FTableColumn>(FTaskTableColumns::NumNestedColumnId);
737 Объявляет — FTableColumn& Column = *ColumnRef;
739 Вызывает Column.SetIndex(ColumnIndex++)
741 Вызывает Column.SetShortName(LOCTEXT("NestedTasksColumnName", "Nested Tasks"))
742 Вызывает Column.SetTitleName(LOCTEXT("NestedTasksColumnTitle", "Nested Tasks"))
743 Вызывает Column.SetDescription(LOCTEXT("NestedTasksColumnDesc", "The number of nested tasks."))
745 Вызывает Column.SetFlags(ETableColumnFlags::ShouldBeVisible | ETableColumnFlags::CanBeHidden | ETableColumnFlags::CanBeFiltered)
747 Вызывает Column.SetHorizontalAlignment(HAlign_Left)
748 Вызывает Column.SetInitialWidth(100.0f)
750 Вызывает Column.SetDataType(ETableCellDataType::Int64)
752 Объявляет — TSharedRef<ITableCellValueGetter> Getter = MakeShared<FTaskColumnValueGetter<DefaultTaskFieldGetterFuncts::GetNumNested>>();
753 Вызывает Column.SetValueGetter(Getter)
755 Объявляет — TSharedRef<ITableCellValueFormatter> Formatter = MakeShared<FInt64ValueFormatterAsNumber>();
756 Вызывает Column.SetValueFormatter(Formatter)
758 Объявляет — TSharedRef<ITableCellValueSorter> Sorter = MakeShared<FSorterByInt64Value>(ColumnRef);
759 Вызывает Column.SetValueSorter(Sorter)
761 Вызывает AddColumn(ColumnRef)
766 Объявляет — TSharedRef<FTableColumn> ColumnRef = MakeShared<FTableColumn>(FTaskTableColumns::NumSubsequentsColumnId);
767 Объявляет — FTableColumn& Column = *ColumnRef;
769 Вызывает Column.SetIndex(ColumnIndex++)
771 Вызывает Column.SetShortName(LOCTEXT("SubsequentTasksColumnName", "Subsequent Tasks"))
772 Вызывает Column.SetTitleName(LOCTEXT("SubsequentTasksColumnTitle", "Subsequent Tasks"))
773 Вызывает Column.SetDescription(LOCTEXT("SubsequentTasksColumnDesc", "The number of Subsequent tasks."))
775 Вызывает Column.SetFlags(ETableColumnFlags::ShouldBeVisible | ETableColumnFlags::CanBeHidden | ETableColumnFlags::CanBeFiltered)
777 Вызывает Column.SetHorizontalAlignment(HAlign_Left)
778 Вызывает Column.SetInitialWidth(100.0f)
780 Вызывает Column.SetDataType(ETableCellDataType::Int64)
782 Объявляет — TSharedRef<ITableCellValueGetter> Getter = MakeShared<FTaskColumnValueGetter<DefaultTaskFieldGetterFuncts::GetNumSubsequents>>();
783 Вызывает Column.SetValueGetter(Getter)
785 Объявляет — TSharedRef<ITableCellValueFormatter> Formatter = MakeShared<FInt64ValueFormatterAsNumber>();
786 Вызывает Column.SetValueFormatter(Formatter)
788 Объявляет — TSharedRef<ITableCellValueSorter> Sorter = MakeShared<FSorterByInt64Value>(ColumnRef);
789 Вызывает Column.SetValueSorter(Sorter)
791 Вызывает AddColumn(ColumnRef)
796 Объявляет — TSharedRef<FTableColumn> ColumnRef = MakeShared<FTableColumn>(FTaskTableColumns::NumPrerequisitesColumnId);
797 Объявляет — FTableColumn& Column = *ColumnRef;
799 Вызывает Column.SetIndex(ColumnIndex++)
801 Вызывает Column.SetShortName(LOCTEXT("PrerequisiteTasksColumnName", "Prerequisite Tasks"))
802 Вызывает Column.SetTitleName(LOCTEXT("PrerequisiteTasksColumnTitle", "Prerequisite Tasks"))
803 Вызывает Column.SetDescription(LOCTEXT("PrerequisiteTasksColumnDesc", "The number of Prerequisite tasks."))
805 Вызывает Column.SetFlags(ETableColumnFlags::ShouldBeVisible | ETableColumnFlags::CanBeHidden | ETableColumnFlags::CanBeFiltered)
807 Вызывает Column.SetHorizontalAlignment(HAlign_Left)
808 Вызывает Column.SetInitialWidth(100.0f)
810 Вызывает Column.SetDataType(ETableCellDataType::Int64)
812 Объявляет — TSharedRef<ITableCellValueGetter> Getter = MakeShared<FTaskColumnValueGetter<DefaultTaskFieldGetterFuncts::GetNumPrerequisites>>();
813 Вызывает Column.SetValueGetter(Getter)
815 Объявляет — TSharedRef<ITableCellValueFormatter> Formatter = MakeShared<FInt64ValueFormatterAsNumber>();
816 Вызывает Column.SetValueFormatter(Formatter)
818 Объявляет — TSharedRef<ITableCellValueSorter> Sorter = MakeShared<FSorterByInt64Value>(ColumnRef);
819 Вызывает Column.SetValueSorter(Sorter)
821 Вызывает AddColumn(ColumnRef)
```

<a id="sym-977465"></a>

## UE::Insights::TaskGraphProfiler::FTaskTable::SwitchToAbsoluteTimestamps

Source/Developer/TraceInsights/Private/Insights/TaskGraphProfiler/ViewModels/TaskTable.cpp, строка 827 · function

```
void UE::Insights::TaskGraphProfiler::FTaskTable::SwitchToAbsoluteTimestamps()
```

AST · строки 827–835

```
829 Вызывает FindColumnChecked(FTaskTableColumns::LaunchedTimestampColumnId)->SetValueGetter(MakeShared<FTaskColumnValueGetter<DefaultTaskFieldGetterFuncts::GetLaunchedTimestamp>>())
830 Вызывает FindColumnChecked(FTaskTableColumns::ScheduledTimestampColumnId)->SetValueGetter(MakeShared<FTaskColumnValueGetter<DefaultTaskFieldGetterFuncts::GetScheduledTimestamp>>())
831 Вызывает FindColumnChecked(FTaskTableColumns::StartedTimestampColumnId)->SetValueGetter(MakeShared<FTaskColumnValueGetter<DefaultTaskFieldGetterFuncts::GetStartedTimestamp>>())
832 Вызывает FindColumnChecked(FTaskTableColumns::FinishedTimestampColumnId)->SetValueGetter(MakeShared<FTaskColumnValueGetter<DefaultTaskFieldGetterFuncts::GetFinishedTimestamp>>())
833 Вызывает FindColumnChecked(FTaskTableColumns::CompletedTimestampColumnId)->SetValueGetter(MakeShared<FTaskColumnValueGetter<DefaultTaskFieldGetterFuncts::GetCompletedTimestamp>>())
834 Вызывает FindColumnChecked(FTaskTableColumns::DestroyedTimestampColumnId)->SetValueGetter(MakeShared<FTaskColumnValueGetter<DefaultTaskFieldGetterFuncts::GetDestroyedTimestamp>>())
```

<a id="sym-977466"></a>

## UE::Insights::TaskGraphProfiler::FTaskTable::SwitchToRelativeToPreviousTimestamps

Source/Developer/TraceInsights/Private/Insights/TaskGraphProfiler/ViewModels/TaskTable.cpp, строка 839 · function

```
void UE::Insights::TaskGraphProfiler::FTaskTable::SwitchToRelativeToPreviousTimestamps()
```

AST · строки 839–847

```
841 Вызывает FindColumnChecked(FTaskTableColumns::LaunchedTimestampColumnId)->SetValueGetter(MakeShared<FTaskColumnValueGetter<RelativeToPreviousTaskFieldGetterFuncts::GetLaunchedTimestamp>>())
842 Вызывает FindColumnChecked(FTaskTableColumns::ScheduledTimestampColumnId)->SetValueGetter(MakeShared<FTaskColumnValueGetter<RelativeToPreviousTaskFieldGetterFuncts::GetScheduledTimestamp>>())
843 Вызывает FindColumnChecked(FTaskTableColumns::StartedTimestampColumnId)->SetValueGetter(MakeShared<FTaskColumnValueGetter<RelativeToPreviousTaskFieldGetterFuncts::GetStartedTimestamp>>())
844 Вызывает FindColumnChecked(FTaskTableColumns::FinishedTimestampColumnId)->SetValueGetter(MakeShared<FTaskColumnValueGetter<RelativeToPreviousTaskFieldGetterFuncts::GetFinishedTimestamp>>())
845 Вызывает FindColumnChecked(FTaskTableColumns::CompletedTimestampColumnId)->SetValueGetter(MakeShared<FTaskColumnValueGetter<RelativeToPreviousTaskFieldGetterFuncts::GetCompletedTimestamp>>())
846 Вызывает FindColumnChecked(FTaskTableColumns::DestroyedTimestampColumnId)->SetValueGetter(MakeShared<FTaskColumnValueGetter<RelativeToPreviousTaskFieldGetterFuncts::GetDestroyedTimestamp>>())
```

<a id="sym-977467"></a>

## UE::Insights::TaskGraphProfiler::FTaskTable::SwitchToRelativeToCreatedTimestamps

Source/Developer/TraceInsights/Private/Insights/TaskGraphProfiler/ViewModels/TaskTable.cpp, строка 851 · function

```
void UE::Insights::TaskGraphProfiler::FTaskTable::SwitchToRelativeToCreatedTimestamps()
```

AST · строки 851–859

```
853 Вызывает FindColumnChecked(FTaskTableColumns::LaunchedTimestampColumnId)->SetValueGetter(MakeShared<FTaskColumnValueGetter<RelativeToCreatedTaskFieldGetterFuncts::GetLaunchedTimestamp>>())
854 Вызывает FindColumnChecked(FTaskTableColumns::ScheduledTimestampColumnId)->SetValueGetter(MakeShared<FTaskColumnValueGetter<RelativeToCreatedTaskFieldGetterFuncts::GetScheduledTimestamp>>())
855 Вызывает FindColumnChecked(FTaskTableColumns::StartedTimestampColumnId)->SetValueGetter(MakeShared<FTaskColumnValueGetter<RelativeToCreatedTaskFieldGetterFuncts::GetStartedTimestamp>>())
856 Вызывает FindColumnChecked(FTaskTableColumns::FinishedTimestampColumnId)->SetValueGetter(MakeShared<FTaskColumnValueGetter<RelativeToCreatedTaskFieldGetterFuncts::GetFinishedTimestamp>>())
857 Вызывает FindColumnChecked(FTaskTableColumns::CompletedTimestampColumnId)->SetValueGetter(MakeShared<FTaskColumnValueGetter<RelativeToCreatedTaskFieldGetterFuncts::GetCompletedTimestamp>>())
858 Вызывает FindColumnChecked(FTaskTableColumns::DestroyedTimestampColumnId)->SetValueGetter(MakeShared<FTaskColumnValueGetter<RelativeToCreatedTaskFieldGetterFuncts::GetDestroyedTimestamp>>())
```

<a id="sym-977468"></a>

## UE::Insights::TaskGraphProfiler::FTaskTable::FTaskTable

Source/Developer/TraceInsights/Private/Insights/TaskGraphProfiler/ViewModels/TaskTable.h, строка 52 · prototype

```
UE::Insights::TaskGraphProfiler::FTaskTable::FTaskTable()
```

[Разбор связанной реализации](symbols-0978.md#sym-977461)

<a id="sym-977469"></a>

## UE::Insights::TaskGraphProfiler::FTaskTable::~FTaskTable

Source/Developer/TraceInsights/Private/Insights/TaskGraphProfiler/ViewModels/TaskTable.h, строка 53 · prototype

```
UE::Insights::TaskGraphProfiler::FTaskTable::~FTaskTable()
```

[Разбор связанной реализации](symbols-0978.md#sym-977462)

<a id="sym-977470"></a>

## UE::Insights::TaskGraphProfiler::FTaskTable::Reset

Source/Developer/TraceInsights/Private/Insights/TaskGraphProfiler/ViewModels/TaskTable.h, строка 55 · prototype

```
void UE::Insights::TaskGraphProfiler::FTaskTable::Reset()
```

[Разбор связанной реализации](symbols-0978.md#sym-977463)

<a id="sym-977471"></a>

## UE::Insights::TaskGraphProfiler::FTaskTable::GetTaskEntries

Source/Developer/TraceInsights/Private/Insights/TaskGraphProfiler/ViewModels/TaskTable.h, строка 57 · function

```
TArray<FTaskEntry> & UE::Insights::TaskGraphProfiler::FTaskTable::GetTaskEntries()
```

Границы Ctags · строки 57–57

```
57 Возвращает TaskEntries
```

<a id="sym-977472"></a>

## UE::Insights::TaskGraphProfiler::FTaskTable::GetTaskEntries

Source/Developer/TraceInsights/Private/Insights/TaskGraphProfiler/ViewModels/TaskTable.h, строка 58 · function

```
const TArray<FTaskEntry> & UE::Insights::TaskGraphProfiler::FTaskTable::GetTaskEntries() const
```

Границы Ctags · строки 58–58

```
58 Возвращает TaskEntries
```

<a id="sym-977473"></a>

## UE::Insights::TaskGraphProfiler::FTaskTable::IsValidRowIndex

Source/Developer/TraceInsights/Private/Insights/TaskGraphProfiler/ViewModels/TaskTable.h, строка 60 · function

```
bool UE::Insights::TaskGraphProfiler::FTaskTable::IsValidRowIndex(int32 InIndex) const
```

AST · строки 60–60

```
60 Возвращает InIndex >= 0 && InIndex < TaskEntries.Num()
```

<a id="sym-977474"></a>

## UE::Insights::TaskGraphProfiler::FTaskTable::GetTask

Source/Developer/TraceInsights/Private/Insights/TaskGraphProfiler/ViewModels/TaskTable.h, строка 61 · function

```
const FTaskEntry * UE::Insights::TaskGraphProfiler::FTaskTable::GetTask(int32 InIndex) const
```

AST · строки 61–61

```
61 Возвращает IsValidRowIndex(InIndex) ? &TaskEntries[InIndex] : nullptr
```

<a id="sym-977475"></a>

## UE::Insights::TaskGraphProfiler::FTaskTable::GetTaskChecked

Source/Developer/TraceInsights/Private/Insights/TaskGraphProfiler/ViewModels/TaskTable.h, строка 62 · function

```
const FTaskEntry & UE::Insights::TaskGraphProfiler::FTaskTable::GetTaskChecked(int32 InIndex) const
```

Границы Ctags · строки 62–62

```
62 Вызывает check(IsValidRowIndex(InIndex))
62 Возвращает TaskEntries[InIndex]
```

<a id="sym-977476"></a>

## UE::Insights::TaskGraphProfiler::FTaskTable::SwitchToAbsoluteTimestamps

Source/Developer/TraceInsights/Private/Insights/TaskGraphProfiler/ViewModels/TaskTable.h, строка 64 · prototype

```
void UE::Insights::TaskGraphProfiler::FTaskTable::SwitchToAbsoluteTimestamps()
```

[Разбор связанной реализации](symbols-0978.md#sym-977465)

<a id="sym-977477"></a>

## UE::Insights::TaskGraphProfiler::FTaskTable::SwitchToRelativeToPreviousTimestamps

Source/Developer/TraceInsights/Private/Insights/TaskGraphProfiler/ViewModels/TaskTable.h, строка 65 · prototype

```
void UE::Insights::TaskGraphProfiler::FTaskTable::SwitchToRelativeToPreviousTimestamps()
```

[Разбор связанной реализации](symbols-0978.md#sym-977466)

<a id="sym-977478"></a>

## UE::Insights::TaskGraphProfiler::FTaskTable::SwitchToRelativeToCreatedTimestamps

Source/Developer/TraceInsights/Private/Insights/TaskGraphProfiler/ViewModels/TaskTable.h, строка 66 · prototype

```
void UE::Insights::TaskGraphProfiler::FTaskTable::SwitchToRelativeToCreatedTimestamps()
```

[Разбор связанной реализации](symbols-0978.md#sym-977467)

<a id="sym-977479"></a>

## UE::Insights::TaskGraphProfiler::FTaskTable::AddDefaultColumns

Source/Developer/TraceInsights/Private/Insights/TaskGraphProfiler/ViewModels/TaskTable.h, строка 69 · prototype

```
void UE::Insights::TaskGraphProfiler::FTaskTable::AddDefaultColumns()
```

[Разбор связанной реализации](symbols-0978.md#sym-977464)

<a id="sym-977480"></a>

## UE::Insights::TaskGraphProfiler::FTaskTimingStateCommands::FTaskTimingStateCommands

Source/Developer/TraceInsights/Private/Insights/TaskGraphProfiler/ViewModels/TaskTimingTrack.cpp, строка 44 · function

```
UE::Insights::TaskGraphProfiler::FTaskTimingStateCommands::FTaskTimingStateCommands()
```

AST · строки 44–51

```
45 Инициализирует — : TCommands<FTaskTimingStateCommands>( TEXT("TaskTimingStateCommands"), NSLOCTEXT("Contexts", "TaskTimingStateCommands", "Insights - Task Timing View"), NAME_None, FInsightsStyle::GetStyleSetName())
50 Пустое тело функции.
```

<a id="sym-977481"></a>

## UE::Insights::TaskGraphProfiler::FTaskTimingStateCommands::~FTaskTimingStateCommands

Source/Developer/TraceInsights/Private/Insights/TaskGraphProfiler/ViewModels/TaskTimingTrack.cpp, строка 53 · function

```
UE::Insights::TaskGraphProfiler::FTaskTimingStateCommands::~FTaskTimingStateCommands()
```

AST · строки 53–55

```
54 Пустое тело функции.
```

<a id="sym-977482"></a>

## UE::Insights::TaskGraphProfiler::FTaskTimingStateCommands::RegisterCommands

Source/Developer/TraceInsights/Private/Insights/TaskGraphProfiler/ViewModels/TaskTimingTrack.cpp, строка 59 · function

```
UE_DISABLE_OPTIMIZATION_SHIP void UE::Insights::TaskGraphProfiler::FTaskTimingStateCommands::RegisterCommands()
```

AST · строки 59–113

```
61 Вызывает UI_COMMAND(Command_ShowTaskTransitions, "Show Task Transitions", "Show/hide transitions between the stages of the current task (for a selected CPU timing event.)", EUserInterfaceActionType::ToggleButton, FInputChord(EKeys::T))
67 Вызывает UI_COMMAND(Command_ShowTaskConnections, "Show Task Connections", "Show/hide connections between:\nThe current task's prerequisites completed time and the current task's started time.\nThe current task's completed time and the current task's subsequents started time.\nThe current task's nested tasks added time and their started time.", EUserInterfaceActionType::ToggleButton, FInputChord())
72 Вызывает UI_COMMAND(Command_ShowTaskPrerequisites, "Show Transitions of Prerequisites", "Show/hide stage transitions for the current task's prerequisites.", EUserInterfaceActionType::ToggleButton, FInputChord(EKeys::P))
78 Вызывает UI_COMMAND(Command_ShowTaskSubsequents, "Show Transitions of Subsequents", "Show/hide stage transitions for the current task's subsequents.", EUserInterfaceActionType::ToggleButton, FInputChord(EKeys::S))
84 Вызывает UI_COMMAND(Command_ShowParentTasks, "Show Transitions of Parent Tasks", "Show/hide stage transitions for the current task's parent tasks.", EUserInterfaceActionType::ToggleButton, FInputChord(EKeys::R))
90 Вызывает UI_COMMAND(Command_ShowNestedTasks, "Show Transitions of Nested Tasks", "Show/hide stage transitions for the current task's nested tasks.", EUserInterfaceActionType::ToggleButton, FInputChord(EKeys::N))
96 Вызывает UI_COMMAND(Command_ShowCriticalPath, "Show Task Critical Path", "Show/hide relations representing the critical path containing the current task.", EUserInterfaceActionType::ToggleButton, FInputChord())
102 Вызывает UI_COMMAND(Command_ShowTaskTrack, "Show Task Overview Track", "Show/hide the Task Overview Track when a task is selected.", EUserInterfaceActionType::ToggleButton, FInputChord())
108 Вызывает UI_COMMAND(Command_ShowDetailedTaskTrackInfo, "Show Detailed Info on the Task Overview Track", "Show the current task's prerequisites/nested tasks/subsequents in the Task Overview Track.", EUserInterfaceActionType::ToggleButton, FInputChord())
```

<a id="sym-977483"></a>

## UE::Insights::TaskGraphProfiler::FTaskTimingSharedState::FTaskTimingSharedState

Source/Developer/TraceInsights/Private/Insights/TaskGraphProfiler/ViewModels/TaskTimingTrack.cpp, строка 131 · function

```
UE::Insights::TaskGraphProfiler::FTaskTimingSharedState::FTaskTimingSharedState(TimingProfiler::STimingView * InTimingView)
```

AST · строки 131–134

```
132 Инициализирует — : TimingViewSession(InTimingView)
133 Пустое тело функции.
```

<a id="sym-977484"></a>

## UE::Insights::TaskGraphProfiler::FTaskTimingSharedState::OnBeginSession

Source/Developer/TraceInsights/Private/Insights/TaskGraphProfiler/ViewModels/TaskTimingTrack.cpp, строка 138 · function

```
void UE::Insights::TaskGraphProfiler::FTaskTimingSharedState::OnBeginSession(Timing::ITimingViewSession & InSession)
```

AST · строки 138–153

```
140 Если (&InSession != TimingViewSession)
142   Если (InSession.GetName() == FInsightsManagerTabs::TimingProfilerTabId)
144     Записывает в TimingViewSession значение &InSession
146   Иначе
148     Завершает вызов без значения
152 Записывает в TaskTrack значение nullptr
```

<a id="sym-977485"></a>

## UE::Insights::TaskGraphProfiler::FTaskTimingSharedState::OnEndSession

Source/Developer/TraceInsights/Private/Insights/TaskGraphProfiler/ViewModels/TaskTimingTrack.cpp, строка 157 · function

```
void UE::Insights::TaskGraphProfiler::FTaskTimingSharedState::OnEndSession(Timing::ITimingViewSession & InSession)
```

AST · строки 157–167

```
159 Если (&InSession != TimingViewSession)
161   Завершает вызов без значения
164 Вызывает FTaskGraphProfilerManager::Get()->ClearTaskRelations()
165 Записывает в TaskTrack значение nullptr
166 Записывает в TimingViewSession значение nullptr
```

<a id="sym-977486"></a>

## UE::Insights::TaskGraphProfiler::FTaskTimingSharedState::Tick

Source/Developer/TraceInsights/Private/Insights/TaskGraphProfiler/ViewModels/TaskTimingTrack.cpp, строка 171 · function

```
void UE::Insights::TaskGraphProfiler::FTaskTimingSharedState::Tick(Timing::ITimingViewSession & InSession,const TraceServices::IAnalysisSession & InAnalysisSession)
```

AST · строки 171–208

```
173 Если (&InSession != TimingViewSession)
175   Завершает вызов без значения
178 Если (!TaskTrack.IsValid() && FTaskGraphProfilerManager::Get()->GetIsAvailable())
180   Объявляет — TSharedPtr<TimingProfiler::STimingView> TimingView = GetTimingView();
182   Вызывает InitCommandList(TimingView)
184   Вызывает FTaskGraphProfilerManager::Get()->RegisterOnWindowClosedEventHandle()
186   Записывает в TaskTrack значение MakeShared<FTaskTimingTrack>(*this, TEXT("Task Overview"), 0)
187   Вызывает TaskTrack->SetVisibilityFlag(true)
188   Вызывает TaskTrack->SetOrder(FTimingTrackOrder::Task)
190   Вызывает TimingView->OnSelectedEventChanged().AddSP(TaskTrack.Get(), &FTaskTimingTrack::OnTimingEventSelected)
192   Вызывает InSession.AddTopDockedTrack(TaskTrack)
195 Если (bResetOnNextTick)
197   Записывает в bResetOnNextTick значение false
199   Объявляет — TSharedPtr<TimingProfiler::STimingView> TimingView = GetTimingView();
200   Если (TimingView.IsValid() && !TimingView->GetSelectedEvent().IsValid() && (!TimingView->GetSelectedTrack().IsValid() || TimingView->GetSelectedTrack().Get() != TaskTrack.Get()))
204     Вызывает SetTaskId(TaskTrace::InvalidId)
205     Вызывает FTaskGraphProfilerManager::Get()->ClearTaskRelations()
```

<a id="sym-977487"></a>

## UE::Insights::TaskGraphProfiler::FTaskTimingSharedState::GetTimingView

Source/Developer/TraceInsights/Private/Insights/TaskGraphProfiler/ViewModels/TaskTimingTrack.cpp, строка 212 · function

```
TSharedPtr<TimingProfiler::STimingView> UE::Insights::TaskGraphProfiler::FTaskTimingSharedState::GetTimingView()
```

AST · строки 212–217

```
214 Объявляет — using namespace UE::Insights::TimingProfiler;
215 Объявляет — TSharedPtr<STimingProfilerWindow> Window = FTimingProfilerManager::Get()->GetProfilerWindow();
216 Возвращает Window.IsValid() ? Window->GetTimingView() : nullptr
```

<a id="sym-977488"></a>

## UE::Insights::TaskGraphProfiler::FTaskTimingSharedState::ExtendFilterMenu

Source/Developer/TraceInsights/Private/Insights/TaskGraphProfiler/ViewModels/TaskTimingTrack.cpp, строка 221 · function

```
void UE::Insights::TaskGraphProfiler::FTaskTimingSharedState::ExtendFilterMenu(Timing::ITimingViewSession & InSession,FMenuBuilder & InOutMenuBuilder)
```

AST · строки 221–227

```
223 Если (&InSession != TimingViewSession)
225   Завершает вызов без значения
```

<a id="sym-977489"></a>

## UE::Insights::TaskGraphProfiler::FTaskTimingSharedState::SetTaskId

Source/Developer/TraceInsights/Private/Insights/TaskGraphProfiler/ViewModels/TaskTimingTrack.cpp, строка 231 · function

```
void UE::Insights::TaskGraphProfiler::FTaskTimingSharedState::SetTaskId(TaskTrace::FId InTaskId)
```

AST · строки 231–237

```
233 Если (TaskTrack.IsValid())
235   Вызывает TaskTrack->SetTaskId(InTaskId)
```

<a id="sym-977490"></a>

## UE::Insights::TaskGraphProfiler::FTaskTimingSharedState::ExtendOtherTracksFilterMenu

Source/Developer/TraceInsights/Private/Insights/TaskGraphProfiler/ViewModels/TaskTimingTrack.cpp, строка 241 · function

```
void UE::Insights::TaskGraphProfiler::FTaskTimingSharedState::ExtendOtherTracksFilterMenu(Timing::ITimingViewSession & InSession,FMenuBuilder & InMenuBuilder)
```

AST · строки 241–258

```
243 Если (&InSession != TimingViewSession)
245   Завершает вызов без значения
248 Вызывает InMenuBuilder.BeginSection("TaskGraphInsightsOptions", LOCTEXT("OthersMenu_Section_Tasks", "Tasks"))
250 Вызывает InMenuBuilder.AddSubMenu ( LOCTEXT("ContextMenu_Tasks_SubMenu", "Tasks"), LOCTEXT("ContextMenu_Tasks_SubMenu_Desc", "Task Graph Insights settings"), FNewMenuDelegate::CreateSP(this, &FTaskTimingSharedState::BuildTasksSubMenu) )
257 Вызывает InMenuBuilder.EndSection()
```

<a id="sym-977491"></a>

## UE::Insights::TaskGraphProfiler::FTaskTimingSharedState::BuildTasksSubMenu

Source/Developer/TraceInsights/Private/Insights/TaskGraphProfiler/ViewModels/TaskTimingTrack.cpp, строка 262 · function

```
void UE::Insights::TaskGraphProfiler::FTaskTimingSharedState::BuildTasksSubMenu(FMenuBuilder & MenuBuilder)
```

AST · строки 262–348

```
264 Вызывает MenuBuilder.AddMenuEntry ( FTaskTimingStateCommands::Get().Command_ShowCriticalPath, NAME_None, TAttribute<FText>(), TAttribute<FText>(), FSlateIcon(FInsightsStyle::GetStyleSetName(), "Icons.ShowTaskCriticalPath") )
273 Вызывает MenuBuilder.AddMenuEntry ( FTaskTimingStateCommands::Get().Command_ShowTaskTransitions, NAME_None, TAttribute<FText>(), TAttribute<FText>(), FSlateIcon(FInsightsStyle::GetStyleSetName(), "Icons.ShowTaskTransitions") )
282 Вызывает MenuBuilder.AddMenuEntry ( FTaskTimingStateCommands::Get().Command_ShowTaskConnections, NAME_None, TAttribute<FText>(), TAttribute<FText>(), FSlateIcon(FInsightsStyle::GetStyleSetName(), "Icons.ShowTaskConnections") )
291 Вызывает MenuBuilder.AddSeparator()
293 Вызывает MenuBuilder.AddMenuEntry ( FTaskTimingStateCommands::Get().Command_ShowTaskPrerequisites, NAME_None, TAttribute<FText>(), TAttribute<FText>(), FSlateIcon(FInsightsStyle::GetStyleSetName(), "Icons.ShowTaskPrerequisites") )
302 Вызывает MenuBuilder.AddMenuEntry ( FTaskTimingStateCommands::Get().Command_ShowTaskSubsequents, NAME_None, TAttribute<FText>(), TAttribute<FText>(), FSlateIcon(FInsightsStyle::GetStyleSetName(), "Icons.ShowTaskSubsequents") )
311 Вызывает MenuBuilder.AddMenuEntry ( FTaskTimingStateCommands::Get().Command_ShowParentTasks, NAME_None, TAttribute<FText>(), TAttribute<FText>(), FSlateIcon(FInsightsStyle::GetStyleSetName(), "Icons.ShowParentTasks") )
320 Вызывает MenuBuilder.AddMenuEntry ( FTaskTimingStateCommands::Get().Command_ShowNestedTasks, NAME_None, TAttribute<FText>(), TAttribute<FText>(), FSlateIcon(FInsightsStyle::GetStyleSetName(), "Icons.ShowNestedTasks") )
329 Вызывает MenuBuilder.AddSeparator()
331 Вызывает MenuBuilder.AddMenuEntry ( FTaskTimingStateCommands::Get().Command_ShowTaskTrack, NAME_None, TAttribute<FText>(), TAttribute<FText>(), FSlateIcon(FInsightsStyle::GetStyleSetName(), "Icons.ShowTaskTrack") )
340 Вызывает MenuBuilder.AddMenuEntry ( FTaskTimingStateCommands::Get().Command_ShowDetailedTaskTrackInfo, NAME_None, TAttribute<FText>(), TAttribute<FText>(), FSlateIcon(FInsightsStyle::GetStyleSetName(), "Icons.ShowDetailedTaskTrackInfo") )
```

<a id="sym-977492"></a>

## UE::Insights::TaskGraphProfiler::FTaskTimingSharedState::InitCommandList

Source/Developer/TraceInsights/Private/Insights/TaskGraphProfiler/ViewModels/TaskTimingTrack.cpp, строка 352 · function

```
void UE::Insights::TaskGraphProfiler::FTaskTimingSharedState::InitCommandList(TSharedPtr<TimingProfiler::STimingView> TimingView)
```

AST · строки 352–420

```
354 Если (!ensure(TimingView.IsValid()))
356   Завершает вызов без значения
359 Объявляет — TSharedPtr<FUICommandList> CommandList = TimingView->GetCommandList();
360 Если (!ensure(CommandList.IsValid()))
362   Завершает вызов без значения
365 Вызывает FTaskTimingStateCommands::Register()
367 Вызывает CommandList->MapAction( FTaskTimingStateCommands::Get().Command_ShowTaskTransitions, FExecuteAction::CreateSP(this, &FTaskTimingSharedState::ContextMenu_ShowTaskTransitions_Execute), FCanExecuteAction::CreateSP(this, &FTaskTimingSharedState::ContextMenu_ShowTaskTransitions_CanExecute), FIsActionChecked::CreateSP(this, &FTaskTimingSharedState::ContextMenu_ShowTaskTransitions_IsChecked))
373 Вызывает CommandList->MapAction( FTaskTimingStateCommands::Get().Command_ShowTaskConnections, FExecuteAction::CreateSP(this, &FTaskTimingSharedState::ContextMenu_ShowTaskConnections_Execute), FCanExecuteAction::CreateSP(this, &FTaskTimingSharedState::ContextMenu_ShowTaskConnections_CanExecute), FIsActionChecked::CreateSP(this, &FTaskTimingSharedState::ContextMenu_ShowTaskConnections_IsChecked))
379 Вызывает CommandList->MapAction( FTaskTimingStateCommands::Get().Command_ShowTaskPrerequisites, FExecuteAction::CreateSP(this, &FTaskTimingSharedState::ContextMenu_ShowTaskPrerequisites_Execute), FCanExecuteAction::CreateSP(this, &FTaskTimingSharedState::ContextMenu_ShowTaskPrerequisites_CanExecute), FIsActionChecked::CreateSP(this, &FTaskTimingSharedState::ContextMenu_ShowTaskPrerequisites_IsChecked))
385 Вызывает CommandList->MapAction( FTaskTimingStateCommands::Get().Command_ShowTaskSubsequents, FExecuteAction::CreateSP(this, &FTaskTimingSharedState::ContextMenu_ShowTaskSubsequents_Execute), FCanExecuteAction::CreateSP(this, &FTaskTimingSharedState::ContextMenu_ShowTaskSubsequents_CanExecute), FIsActionChecked::CreateSP(this, &FTaskTimingSharedState::ContextMenu_ShowTaskSubsequents_IsChecked))
391 Вызывает CommandList->MapAction( FTaskTimingStateCommands::Get().Command_ShowParentTasks, FExecuteAction::CreateSP(this, &FTaskTimingSharedState::ContextMenu_ShowParentTasks_Execute), FCanExecuteAction::CreateSP(this, &FTaskTimingSharedState::ContextMenu_ShowParentTasks_CanExecute), FIsActionChecked::CreateSP(this, &FTaskTimingSharedState::ContextMenu_ShowParentTasks_IsChecked))
397 Вызывает CommandList->MapAction( FTaskTimingStateCommands::Get().Command_ShowNestedTasks, FExecuteAction::CreateSP(this, &FTaskTimingSharedState::ContextMenu_ShowNestedTasks_Execute), FCanExecuteAction::CreateSP(this, &FTaskTimingSharedState::ContextMenu_ShowNestedTasks_CanExecute), FIsActionChecked::CreateSP(this, &FTaskTimingSharedState::ContextMenu_ShowNestedTasks_IsChecked))
403 Вызывает CommandList->MapAction( FTaskTimingStateCommands::Get().Command_ShowCriticalPath, FExecuteAction::CreateSP(this, &FTaskTimingSharedState::ContextMenu_ShowCriticalPath_Execute), FCanExecuteAction::CreateSP(this, &FTaskTimingSharedState::ContextMenu_ShowCriticalPath_CanExecute), FIsActionChecked::CreateSP(this, &FTaskTimingSharedState::ContextMenu_ShowCriticalPath_IsChecked))
409 Вызывает CommandList->MapAction( FTaskTimingStateCommands::Get().Command_ShowTaskTrack, FExecuteAction::CreateSP(this, &FTaskTimingSharedState::ContextMenu_ShowTaskTrack_Execute), FCanExecuteAction::CreateSP(this, &FTaskTimingSharedState::ContextMenu_ShowTaskTrack_CanExecute), FIsActionChecked::CreateSP(this, &FTaskTimingSharedState::ContextMenu_ShowTaskTrack_IsChecked))
415 Вызывает CommandList->MapAction( FTaskTimingStateCommands::Get().Command_ShowDetailedTaskTrackInfo, FExecuteAction::CreateSP(this, &FTaskTimingSharedState::ContextMenu_ShowDetailedTaskTrackInfo_Execute), FCanExecuteAction::CreateSP(this, &FTaskTimingSharedState::ContextMenu_ShowDetailedTaskTrackInfo_CanExecute), FIsActionChecked::CreateSP(this, &FTaskTimingSharedState::ContextMenu_ShowDetailedTaskTrackInfo_IsChecked))
```

<a id="sym-977493"></a>

## UE::Insights::TaskGraphProfiler::FTaskTimingSharedState::ContextMenu_ShowTaskTransitions_Execute

Source/Developer/TraceInsights/Private/Insights/TaskGraphProfiler/ViewModels/TaskTimingTrack.cpp, строка 425 · function

```
void UE::Insights::TaskGraphProfiler::FTaskTimingSharedState::ContextMenu_ShowTaskTransitions_Execute()
```

AST · строки 425–433

```
427 Объявляет — TSharedPtr<FTaskGraphProfilerManager> TaskGraphManager = FTaskGraphProfilerManager::Get();
428 Если (TaskGraphManager.IsValid() && TaskGraphManager->GetIsAvailable())
430   Вызывает TaskGraphManager->SetShowTransitions(!TaskGraphManager->GetShowTransitions())
431   Вызывает OnTaskSettingsChanged()
```

<a id="sym-977494"></a>

## UE::Insights::TaskGraphProfiler::FTaskTimingSharedState::ContextMenu_ShowTaskTransitions_CanExecute

Source/Developer/TraceInsights/Private/Insights/TaskGraphProfiler/ViewModels/TaskTimingTrack.cpp, строка 437 · function

```
bool UE::Insights::TaskGraphProfiler::FTaskTimingSharedState::ContextMenu_ShowTaskTransitions_CanExecute()
```

AST · строки 437–440

```
439 Возвращает FTaskGraphProfilerManager::Get().IsValid() && FTaskGraphProfilerManager::Get()->GetIsAvailable()
```

<a id="sym-977495"></a>

## UE::Insights::TaskGraphProfiler::FTaskTimingSharedState::ContextMenu_ShowTaskTransitions_IsChecked

Source/Developer/TraceInsights/Private/Insights/TaskGraphProfiler/ViewModels/TaskTimingTrack.cpp, строка 444 · function

```
bool UE::Insights::TaskGraphProfiler::FTaskTimingSharedState::ContextMenu_ShowTaskTransitions_IsChecked()
```

AST · строки 444–448

```
446 Объявляет — TSharedPtr<FTaskGraphProfilerManager> TaskGraphManager = FTaskGraphProfilerManager::Get();
447 Возвращает TaskGraphManager.IsValid() && TaskGraphManager->GetIsAvailable() && TaskGraphManager->GetShowTransitions()
```

<a id="sym-977496"></a>

## UE::Insights::TaskGraphProfiler::FTaskTimingSharedState::ContextMenu_ShowTaskConnections_Execute

Source/Developer/TraceInsights/Private/Insights/TaskGraphProfiler/ViewModels/TaskTimingTrack.cpp, строка 453 · function

```
void UE::Insights::TaskGraphProfiler::FTaskTimingSharedState::ContextMenu_ShowTaskConnections_Execute()
```

AST · строки 453–461

```
455 Объявляет — TSharedPtr<FTaskGraphProfilerManager> TaskGraphManager = FTaskGraphProfilerManager::Get();
456 Если (TaskGraphManager.IsValid() && TaskGraphManager->GetIsAvailable())
458   Вызывает TaskGraphManager->SetShowConnections(!TaskGraphManager->GetShowConnections())
459   Вызывает OnTaskSettingsChanged()
```

<a id="sym-977497"></a>

## UE::Insights::TaskGraphProfiler::FTaskTimingSharedState::ContextMenu_ShowTaskConnections_CanExecute

Source/Developer/TraceInsights/Private/Insights/TaskGraphProfiler/ViewModels/TaskTimingTrack.cpp, строка 465 · function

```
bool UE::Insights::TaskGraphProfiler::FTaskTimingSharedState::ContextMenu_ShowTaskConnections_CanExecute()
```

AST · строки 465–468

```
467 Возвращает FTaskGraphProfilerManager::Get().IsValid() && FTaskGraphProfilerManager::Get()->GetIsAvailable()
```

<a id="sym-977498"></a>

## UE::Insights::TaskGraphProfiler::FTaskTimingSharedState::ContextMenu_ShowTaskConnections_IsChecked

Source/Developer/TraceInsights/Private/Insights/TaskGraphProfiler/ViewModels/TaskTimingTrack.cpp, строка 472 · function

```
bool UE::Insights::TaskGraphProfiler::FTaskTimingSharedState::ContextMenu_ShowTaskConnections_IsChecked()
```

AST · строки 472–476

```
474 Объявляет — TSharedPtr<FTaskGraphProfilerManager> TaskGraphManager = FTaskGraphProfilerManager::Get();
475 Возвращает TaskGraphManager.IsValid() && TaskGraphManager->GetIsAvailable() && TaskGraphManager->GetShowConnections()
```

<a id="sym-977499"></a>

## UE::Insights::TaskGraphProfiler::FTaskTimingSharedState::ContextMenu_ShowTaskPrerequisites_CanExecute

Source/Developer/TraceInsights/Private/Insights/TaskGraphProfiler/ViewModels/TaskTimingTrack.cpp, строка 481 · function

```
bool UE::Insights::TaskGraphProfiler::FTaskTimingSharedState::ContextMenu_ShowTaskPrerequisites_CanExecute()
```

AST · строки 481–484

```
483 Возвращает FTaskGraphProfilerManager::Get().IsValid() && FTaskGraphProfilerManager::Get()->GetIsAvailable()
```

<a id="sym-977500"></a>

## UE::Insights::TaskGraphProfiler::FTaskTimingSharedState::ContextMenu_ShowTaskPrerequisites_IsChecked

Source/Developer/TraceInsights/Private/Insights/TaskGraphProfiler/ViewModels/TaskTimingTrack.cpp, строка 488 · function

```
bool UE::Insights::TaskGraphProfiler::FTaskTimingSharedState::ContextMenu_ShowTaskPrerequisites_IsChecked()
```

AST · строки 488–492

```
490 Объявляет — TSharedPtr<FTaskGraphProfilerManager> TaskGraphManager = FTaskGraphProfilerManager::Get();
491 Возвращает TaskGraphManager.IsValid() && TaskGraphManager->GetIsAvailable() && TaskGraphManager->GetShowPrerequisites()
```

<a id="sym-977501"></a>

## UE::Insights::TaskGraphProfiler::FTaskTimingSharedState::ContextMenu_ShowTaskPrerequisites_Execute

Source/Developer/TraceInsights/Private/Insights/TaskGraphProfiler/ViewModels/TaskTimingTrack.cpp, строка 496 · function

```
void UE::Insights::TaskGraphProfiler::FTaskTimingSharedState::ContextMenu_ShowTaskPrerequisites_Execute()
```

AST · строки 496–504

```
498 Объявляет — TSharedPtr<FTaskGraphProfilerManager> TaskGraphManager = FTaskGraphProfilerManager::Get();
499 Если (TaskGraphManager.IsValid() && TaskGraphManager->GetIsAvailable())
501   Вызывает TaskGraphManager->SetShowPrerequisites(!TaskGraphManager->GetShowPrerequisites())
502   Вызывает OnTaskSettingsChanged()
```

<a id="sym-977502"></a>

## UE::Insights::TaskGraphProfiler::FTaskTimingSharedState::ContextMenu_ShowTaskSubsequents_CanExecute

Source/Developer/TraceInsights/Private/Insights/TaskGraphProfiler/ViewModels/TaskTimingTrack.cpp, строка 509 · function

```
bool UE::Insights::TaskGraphProfiler::FTaskTimingSharedState::ContextMenu_ShowTaskSubsequents_CanExecute()
```

AST · строки 509–512

```
511 Возвращает FTaskGraphProfilerManager::Get().IsValid() && FTaskGraphProfilerManager::Get()->GetIsAvailable()
```

<a id="sym-977503"></a>

## UE::Insights::TaskGraphProfiler::FTaskTimingSharedState::ContextMenu_ShowTaskSubsequents_IsChecked

Source/Developer/TraceInsights/Private/Insights/TaskGraphProfiler/ViewModels/TaskTimingTrack.cpp, строка 516 · function

```
bool UE::Insights::TaskGraphProfiler::FTaskTimingSharedState::ContextMenu_ShowTaskSubsequents_IsChecked()
```

AST · строки 516–520

```
518 Объявляет — TSharedPtr<FTaskGraphProfilerManager> TaskGraphManager = FTaskGraphProfilerManager::Get();
519 Возвращает TaskGraphManager.IsValid() && TaskGraphManager->GetIsAvailable() && TaskGraphManager->GetShowSubsequents()
```

<a id="sym-977504"></a>

## UE::Insights::TaskGraphProfiler::FTaskTimingSharedState::ContextMenu_ShowTaskSubsequents_Execute

Source/Developer/TraceInsights/Private/Insights/TaskGraphProfiler/ViewModels/TaskTimingTrack.cpp, строка 524 · function

```
void UE::Insights::TaskGraphProfiler::FTaskTimingSharedState::ContextMenu_ShowTaskSubsequents_Execute()
```

AST · строки 524–532

```
526 Объявляет — TSharedPtr<FTaskGraphProfilerManager> TaskGraphManager = FTaskGraphProfilerManager::Get();
527 Если (TaskGraphManager.IsValid() && TaskGraphManager->GetIsAvailable())
529   Вызывает TaskGraphManager->SetShowSubsequents(!TaskGraphManager->GetShowSubsequents())
530   Вызывает OnTaskSettingsChanged()
```

<a id="sym-977505"></a>

## UE::Insights::TaskGraphProfiler::FTaskTimingSharedState::ContextMenu_ShowParentTasks_CanExecute

Source/Developer/TraceInsights/Private/Insights/TaskGraphProfiler/ViewModels/TaskTimingTrack.cpp, строка 537 · function

```
bool UE::Insights::TaskGraphProfiler::FTaskTimingSharedState::ContextMenu_ShowParentTasks_CanExecute()
```

AST · строки 537–540

```
539 Возвращает FTaskGraphProfilerManager::Get().IsValid() && FTaskGraphProfilerManager::Get()->GetIsAvailable()
```

<a id="sym-977506"></a>

## UE::Insights::TaskGraphProfiler::FTaskTimingSharedState::ContextMenu_ShowParentTasks_IsChecked

Source/Developer/TraceInsights/Private/Insights/TaskGraphProfiler/ViewModels/TaskTimingTrack.cpp, строка 544 · function

```
bool UE::Insights::TaskGraphProfiler::FTaskTimingSharedState::ContextMenu_ShowParentTasks_IsChecked()
```

AST · строки 544–548

```
546 Объявляет — TSharedPtr<FTaskGraphProfilerManager> TaskGraphManager = FTaskGraphProfilerManager::Get();
547 Возвращает TaskGraphManager.IsValid() && TaskGraphManager->GetIsAvailable() && TaskGraphManager->GetShowParentTasks()
```

<a id="sym-977507"></a>

## UE::Insights::TaskGraphProfiler::FTaskTimingSharedState::ContextMenu_ShowParentTasks_Execute

Source/Developer/TraceInsights/Private/Insights/TaskGraphProfiler/ViewModels/TaskTimingTrack.cpp, строка 552 · function

```
void UE::Insights::TaskGraphProfiler::FTaskTimingSharedState::ContextMenu_ShowParentTasks_Execute()
```

AST · строки 552–560

```
554 Объявляет — TSharedPtr<FTaskGraphProfilerManager> TaskGraphManager = FTaskGraphProfilerManager::Get();
555 Если (TaskGraphManager.IsValid() && TaskGraphManager->GetIsAvailable())
557   Вызывает TaskGraphManager->SetShowParentTasks(!TaskGraphManager->GetShowParentTasks())
558   Вызывает OnTaskSettingsChanged()
```

<a id="sym-977508"></a>

## UE::Insights::TaskGraphProfiler::FTaskTimingSharedState::ContextMenu_ShowNestedTasks_CanExecute

Source/Developer/TraceInsights/Private/Insights/TaskGraphProfiler/ViewModels/TaskTimingTrack.cpp, строка 565 · function

```
bool UE::Insights::TaskGraphProfiler::FTaskTimingSharedState::ContextMenu_ShowNestedTasks_CanExecute()
```

AST · строки 565–568

```
567 Возвращает FTaskGraphProfilerManager::Get().IsValid() && FTaskGraphProfilerManager::Get()->GetIsAvailable()
```

<a id="sym-977509"></a>

## UE::Insights::TaskGraphProfiler::FTaskTimingSharedState::ContextMenu_ShowNestedTasks_IsChecked

Source/Developer/TraceInsights/Private/Insights/TaskGraphProfiler/ViewModels/TaskTimingTrack.cpp, строка 572 · function

```
bool UE::Insights::TaskGraphProfiler::FTaskTimingSharedState::ContextMenu_ShowNestedTasks_IsChecked()
```

AST · строки 572–576

```
574 Объявляет — TSharedPtr<FTaskGraphProfilerManager> TaskGraphManager = FTaskGraphProfilerManager::Get();
575 Возвращает TaskGraphManager.IsValid() && TaskGraphManager->GetIsAvailable() && TaskGraphManager->GetShowNestedTasks()
```

<a id="sym-977510"></a>

## UE::Insights::TaskGraphProfiler::FTaskTimingSharedState::ContextMenu_ShowNestedTasks_Execute

Source/Developer/TraceInsights/Private/Insights/TaskGraphProfiler/ViewModels/TaskTimingTrack.cpp, строка 580 · function

```
void UE::Insights::TaskGraphProfiler::FTaskTimingSharedState::ContextMenu_ShowNestedTasks_Execute()
```

AST · строки 580–588

```
582 Объявляет — TSharedPtr<FTaskGraphProfilerManager> TaskGraphManager = FTaskGraphProfilerManager::Get();
583 Если (TaskGraphManager.IsValid() && TaskGraphManager->GetIsAvailable())
585   Вызывает TaskGraphManager->SetShowNestedTasks(!TaskGraphManager->GetShowNestedTasks())
586   Вызывает OnTaskSettingsChanged()
```

<a id="sym-977511"></a>

## UE::Insights::TaskGraphProfiler::FTaskTimingSharedState::ContextMenu_ShowCriticalPath_CanExecute

Source/Developer/TraceInsights/Private/Insights/TaskGraphProfiler/ViewModels/TaskTimingTrack.cpp, строка 593 · function

```
bool UE::Insights::TaskGraphProfiler::FTaskTimingSharedState::ContextMenu_ShowCriticalPath_CanExecute()
```

AST · строки 593–596

```
595 Возвращает FTaskGraphProfilerManager::Get().IsValid() && FTaskGraphProfilerManager::Get()->GetIsAvailable()
```

<a id="sym-977512"></a>

## UE::Insights::TaskGraphProfiler::FTaskTimingSharedState::ContextMenu_ShowCriticalPath_IsChecked

Source/Developer/TraceInsights/Private/Insights/TaskGraphProfiler/ViewModels/TaskTimingTrack.cpp, строка 600 · function

```
bool UE::Insights::TaskGraphProfiler::FTaskTimingSharedState::ContextMenu_ShowCriticalPath_IsChecked()
```

AST · строки 600–604

```
602 Объявляет — TSharedPtr<FTaskGraphProfilerManager> TaskGraphManager = FTaskGraphProfilerManager::Get();
603 Возвращает TaskGraphManager.IsValid() && TaskGraphManager->GetIsAvailable() && TaskGraphManager->GetShowCriticalPath()
```

<a id="sym-977513"></a>

## UE::Insights::TaskGraphProfiler::FTaskTimingSharedState::ContextMenu_ShowCriticalPath_Execute

Source/Developer/TraceInsights/Private/Insights/TaskGraphProfiler/ViewModels/TaskTimingTrack.cpp, строка 608 · function

```
void UE::Insights::TaskGraphProfiler::FTaskTimingSharedState::ContextMenu_ShowCriticalPath_Execute()
```

AST · строки 608–616

```
610 Объявляет — TSharedPtr<FTaskGraphProfilerManager> TaskGraphManager = FTaskGraphProfilerManager::Get();
611 Если (TaskGraphManager.IsValid() && TaskGraphManager->GetIsAvailable())
613   Вызывает TaskGraphManager->SetShowCriticalPath(!TaskGraphManager->GetShowCriticalPath())
614   Вызывает OnTaskSettingsChanged()
```

<a id="sym-977514"></a>

## UE::Insights::TaskGraphProfiler::FTaskTimingSharedState::ContextMenu_ShowTaskTrack_Execute

Source/Developer/TraceInsights/Private/Insights/TaskGraphProfiler/ViewModels/TaskTimingTrack.cpp, строка 620 · function

```
void UE::Insights::TaskGraphProfiler::FTaskTimingSharedState::ContextMenu_ShowTaskTrack_Execute()
```

AST · строки 620–626

```
622 Если (TaskTrack.IsValid())
624   Вызывает TaskTrack->ToggleVisibility()
```

<a id="sym-977515"></a>

## UE::Insights::TaskGraphProfiler::FTaskTimingSharedState::ContextMenu_ShowTaskTrack_CanExecute

Source/Developer/TraceInsights/Private/Insights/TaskGraphProfiler/ViewModels/TaskTimingTrack.cpp, строка 630 · function

```
bool UE::Insights::TaskGraphProfiler::FTaskTimingSharedState::ContextMenu_ShowTaskTrack_CanExecute()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 630–633

```
632 Возвращает true
```

<a id="sym-977516"></a>

## UE::Insights::TaskGraphProfiler::FTaskTimingSharedState::ContextMenu_ShowTaskTrack_IsChecked

Source/Developer/TraceInsights/Private/Insights/TaskGraphProfiler/ViewModels/TaskTimingTrack.cpp, строка 637 · function

```
bool UE::Insights::TaskGraphProfiler::FTaskTimingSharedState::ContextMenu_ShowTaskTrack_IsChecked()
```

AST · строки 637–645

```
639 Если (TaskTrack.IsValid())
641   Возвращает TaskTrack->IsVisible()
644 Возвращает false
```

<a id="sym-977517"></a>

## UE::Insights::TaskGraphProfiler::FTaskTimingSharedState::ContextMenu_ShowDetailedTaskTrackInfo_Execute

Source/Developer/TraceInsights/Private/Insights/TaskGraphProfiler/ViewModels/TaskTimingTrack.cpp, строка 649 · function

```
void UE::Insights::TaskGraphProfiler::FTaskTimingSharedState::ContextMenu_ShowDetailedTaskTrackInfo_Execute()
```

AST · строки 649–656

```
651 Если (TaskTrack.IsValid())
653   Вызывает TaskTrack->SetShowDetailedInfoOnTaskTrack(!TaskTrack->GetShowDetailedInfoOnTaskTrack())
654   Вызывает TaskTrack->SetDirtyFlag()
```

<a id="sym-977518"></a>

## UE::Insights::TaskGraphProfiler::FTaskTimingSharedState::ContextMenu_ShowDetailedTaskTrackInfo_CanExecute

Source/Developer/TraceInsights/Private/Insights/TaskGraphProfiler/ViewModels/TaskTimingTrack.cpp, строка 660 · function

```
bool UE::Insights::TaskGraphProfiler::FTaskTimingSharedState::ContextMenu_ShowDetailedTaskTrackInfo_CanExecute()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 660–663

```
662 Возвращает true
```

<a id="sym-977519"></a>

## UE::Insights::TaskGraphProfiler::FTaskTimingSharedState::ContextMenu_ShowDetailedTaskTrackInfo_IsChecked

Source/Developer/TraceInsights/Private/Insights/TaskGraphProfiler/ViewModels/TaskTimingTrack.cpp, строка 667 · function

```
bool UE::Insights::TaskGraphProfiler::FTaskTimingSharedState::ContextMenu_ShowDetailedTaskTrackInfo_IsChecked()
```

AST · строки 667–675

```
669 Если (TaskTrack.IsValid())
671   Возвращает TaskTrack->GetShowDetailedInfoOnTaskTrack()
674 Возвращает false
```

<a id="sym-977520"></a>

## UE::Insights::TaskGraphProfiler::FTaskTimingSharedState::OnTaskSettingsChanged

Source/Developer/TraceInsights/Private/Insights/TaskGraphProfiler/ViewModels/TaskTimingTrack.cpp, строка 679 · function

```
void UE::Insights::TaskGraphProfiler::FTaskTimingSharedState::OnTaskSettingsChanged()
```

AST · строки 679–706

```
681 Если (!TaskTrack.IsValid())
683   Завершает вызов без значения
686 Вызывает FTaskGraphProfilerManager::Get()->ClearTaskRelations()
687 Вызывает TaskTrack->SetTaskId(TaskTrace::InvalidId)
689 Объявляет — TSharedPtr<TimingProfiler::STimingView> TimingView = GetTimingView();
690 Если (!TimingView)
692   Завершает вызов без значения
695 Объявляет — TSharedPtr<const ITimingEvent> SelectedEvent = TimingView->GetSelectedEvent();
696 Если (SelectedEvent.IsValid() && SelectedEvent->Is<const FThreadTrackEvent>())
698   Вызывает TaskTrack->OnTimingEventSelected(SelectedEvent)
699   Завершает вызов без значения
702 Если (TaskTrack->GetTaskId() != TaskTrace::InvalidId)
704   Вызывает FTaskGraphProfilerManager::Get()->ShowTaskRelations(TaskTrack->GetTaskId())
```

<a id="sym-977521"></a>

## UE::Insights::TaskGraphProfiler::INSIGHTS_IMPLEMENT_RTTI

Source/Developer/TraceInsights/Private/Insights/TaskGraphProfiler/ViewModels/TaskTimingTrack.cpp, строка 712 · function

```
UE::Insights::TaskGraphProfiler::INSIGHTS_IMPLEMENT_RTTI(FTaskTimingTrack)
```

Границы Ctags с фрагментами · строки 712–810

```
718 Если (TaskId == TaskTrace::InvalidId)
720   Завершает вызов без значения
723 Объявляет — TSharedPtr<const TraceServices::IAnalysisSession> Session = FInsightsManager::Get()->GetSession();
724 Если (!Session.IsValid())
726   Завершает вызов без значения
729 Объявляет — TraceServices::FAnalysisSessionReadScope SessionReadScope(*Session.Get());
731 Объявляет — const TraceServices::ITasksProvider* TasksProvider = TraceServices::ReadTasksProvider(*Session.Get());
732 Если (!TasksProvider)
734   Завершает вызов без значения
737 Объявляет — const TraceServices::FTaskInfo* Task = TasksProvider->TryGetTask(TaskId);
738 Если (!Task)
740   Завершает вызов без значения
743 Вызывает Builder.AddEvent(Task->CreatedTimestamp, Task->LaunchedTimestamp, 0, TEXT("Created"), 0, FTaskGraphProfilerManager::Get()->GetColorForTaskEventAsPackedARGB(ETaskEventType::Created))
744 Вызывает Builder.AddEvent(Task->LaunchedTimestamp, Task->ScheduledTimestamp, 0, TEXT("Launched"), 0, FTaskGraphProfilerManager::Get()->GetColorForTaskEventAsPackedARGB(ETaskEventType::Launched))
745 Вызывает Builder.AddEvent(Task->ScheduledTimestamp, Task->StartedTimestamp, 0, TEXT("Scheduled"), 0, FTaskGraphProfilerManager::Get()->GetColorForTaskEventAsPackedARGB(ETaskEventType::Scheduled))
746 Вызывает Builder.AddEvent(Task->StartedTimestamp, Task->FinishedTimestamp, 0, TEXT("Executing"), 0, FTaskGraphProfilerManager::Get()->GetColorForTaskEventAsPackedARGB(ETaskEventType::Started))
747 Вызывает Builder.AddEvent(Task->FinishedTimestamp, Task->CompletedTimestamp, 0, TEXT("Finished"), 0, FTaskGraphProfilerManager::Get()->GetColorForTaskEventAsPackedARGB(ETaskEventType::Finished))
748 Вызывает Builder.AddEvent(Task->CompletedTimestamp, Task->DestroyedTimestamp, 0, TEXT("Completed"), 0, FTaskGraphProfilerManager::Get()->GetColorForTaskEventAsPackedARGB(ETaskEventType::Completed))
750 Если (bShowDetailInfoOnTaskTrack)
752   Объявляет — const uint32 MaxEventDepth = TimingProfiler::FTimingProfilerManager::Get()->GetEventDepthLimit() - 1;
754   Объявляет — uint32 Depth = 0;
755   Перебор — for (TraceServices::FTaskInfo::FRelationInfo Relation : Task->Prerequisites)
757     Если (Depth >= MaxEventDepth)
759       Выходит из ближайшего цикла или switch — break;
761     Объявляет — const TraceServices::FTaskInfo* TaskInfo = TasksProvider->TryGetTask(Relation.RelativeId);
762     Если (TaskInfo)
764       Вызывает Builder.AddEvent(TaskInfo->StartedTimestamp, TaskInfo->FinishedTimestamp, ++Depth, *FString::Printf(TEXT("Prerequisite Task %" UINT64_FMT " Executing"), TaskInfo->Id), 0, FTaskGraphProfilerManager::Get()->GetColorForTaskEventAsPackedARGB(ETaskEventType::PrerequisiteStarted))
769   Перебор — for (TraceServices::FTaskInfo::FRelationInfo Relation : Task->ParentTasks)
771     Если (Depth >= MaxEventDepth)
773       Выходит из ближайшего цикла или switch — break;
775     Объявляет — const TraceServices::FTaskInfo* TaskInfo = TasksProvider->TryGetTask(Relation.RelativeId);
776     Если (TaskInfo)
778       Вызывает Builder.AddEvent(TaskInfo->StartedTimestamp, TaskInfo->FinishedTimestamp, ++Depth, *FString::Printf(TEXT("Parent Task %" UINT64_FMT " Executing"), TaskInfo->Id), 0, FTaskGraphProfilerManager::Get()->GetColorForTaskEventAsPackedARGB(ETaskEventType::ParentStarted))
782   Записывает в Depth значение 0
783   Перебор — for (TraceServices::FTaskInfo::FRelationInfo Relation : Task->NestedTasks)
785     Если (Depth >= MaxEventDepth)
787       Выходит из ближайшего цикла или switch — break;
789     Объявляет — const TraceServices::FTaskInfo* TaskInfo = TasksProvider->TryGetTask(Relation.RelativeId);
790     Если (TaskInfo)
792       Вызывает Builder.AddEvent(TaskInfo->StartedTimestamp, TaskInfo->FinishedTimestamp, ++Depth, *FString::Printf(TEXT("Nested Task %" UINT64_FMT " Executing"), TaskInfo->Id), 0, FTaskGraphProfilerManager::Get()->GetColorForTaskEventAsPackedARGB(ETaskEventType::NestedStarted))
796   Записывает в Depth значение 0
797   Перебор — for (TraceServices::FTaskInfo::FRelationInfo Relation : Task->Subsequents)
799     Если (Depth >= MaxEventDepth)
801       Выходит из ближайшего цикла или switch — break;
803     Объявляет — const TraceServices::FTaskInfo* TaskInfo = TasksProvider->TryGetTask(Relation.RelativeId);
804     Если (TaskInfo)
806       Вызывает Builder.AddEvent(TaskInfo->StartedTimestamp, TaskInfo->FinishedTimestamp, ++Depth, *FString::Printf(TEXT("Subsequent Task %" UINT64_FMT " Executing"), TaskInfo->Id), 0, FTaskGraphProfilerManager::Get()->GetColorForTaskEventAsPackedARGB(ETaskEventType::SubsequentStarted))
```

<a id="sym-977522"></a>

## UE::Insights::TaskGraphProfiler::FTaskTimingTrack::BuildFilteredDrawState

Source/Developer/TraceInsights/Private/Insights/TaskGraphProfiler/ViewModels/TaskTimingTrack.cpp, строка 814 · function

```
void UE::Insights::TaskGraphProfiler::FTaskTimingTrack::BuildFilteredDrawState(ITimingEventsTrackDrawStateBuilder & Builder,const ITimingTrackUpdateContext & Context)
```

Передаёт управление BuildDrawState с аргументами Builder, Context. Сам вызов записан как отдельная инструкция.

AST · строки 814–817

```
816 Вызывает BuildDrawState(Builder, Context)
```

<a id="sym-977523"></a>

## UE::Insights::TaskGraphProfiler::FTaskTimingTrack::PostDraw

Source/Developer/TraceInsights/Private/Insights/TaskGraphProfiler/ViewModels/TaskTimingTrack.cpp, строка 821 · function

```
void UE::Insights::TaskGraphProfiler::FTaskTimingTrack::PostDraw(const ITimingTrackDrawContext & Context) const
```

AST · строки 821–823

```
822 Пустое тело функции.
```

<a id="sym-977524"></a>

## UE::Insights::TaskGraphProfiler::FTaskTimingTrack::OnTimingEventSelected

Source/Developer/TraceInsights/Private/Insights/TaskGraphProfiler/ViewModels/TaskTimingTrack.cpp, строка 827 · function

```
void UE::Insights::TaskGraphProfiler::FTaskTimingTrack::OnTimingEventSelected(TSharedPtr<const ITimingEvent> InSelectedEvent)
```

AST · строки 827–883

```
829 Если (!FTaskGraphProfilerManager::Get()->GetShowAnyRelations())
831   Завершает вызов без значения
834 Если ((InSelectedEvent.IsValid() && InSelectedEvent->GetTrack()->Is<FTaskTimingTrack>()) || IsSelected())
838   Завершает вызов без значения
841 Если (!InSelectedEvent.IsValid() || !InSelectedEvent->Is<FThreadTrackEvent>())
843   Если (TaskId != TaskTrace::InvalidId)
845     Записывает в TaskId значение TaskTrace::InvalidId
846     Вызывает FTaskGraphProfilerManager::Get()->ClearTaskRelations()
847     Вызывает SetDirtyFlag()
849   Завершает вызов без значения
852 Объявляет — TSharedPtr<const TraceServices::IAnalysisSession> Session = FInsightsManager::Get()->GetSession();
853 Если (!Session.IsValid())
855   Завершает вызов без значения
858 Объявляет — TraceServices::FAnalysisSessionReadScope SessionReadScope(*Session.Get());
860 Объявляет — const TraceServices::ITasksProvider* TasksProvider = TraceServices::ReadTasksProvider(*Session.Get());
861 Если (!TasksProvider)
863   Завершает вызов без значения
866 Объявляет — const FThreadTrackEvent &ThreadEvent = InSelectedEvent->As<FThreadTrackEvent>();
867 Вызывает GetEventRelations(ThreadEvent)
869 Объявляет — uint32 ThreadId = StaticCastSharedRef<const TimingProfiler::FThreadTimingTrack>(ThreadEvent.GetTrack())->GetThreadId();
871 Объявляет — const TraceServices::FTaskInfo* Task = TasksProvider->TryGetTask(ThreadId, ThreadEvent.GetStartTime());
872 Если (Task)
874   Записывает в TaskId значение Task->Id
875   Вызывает FTaskGraphProfilerManager::Get()->SelectTaskInTaskTable(TaskId)
877 Иначе
879   Записывает в TaskId значение TaskTrace::InvalidId
882 Вызывает SetDirtyFlag()
```

<a id="sym-977525"></a>

## UE::Insights::TaskGraphProfiler::FTaskTimingTrack::GetEvent

Source/Developer/TraceInsights/Private/Insights/TaskGraphProfiler/ViewModels/TaskTimingTrack.cpp, строка 887 · function

```
const TSharedPtr<const ITimingEvent> UE::Insights::TaskGraphProfiler::FTaskTimingTrack::GetEvent(float InPosX,float InPosY,const FTimingTrackViewport & Viewport) const
```

AST · строки 887–1012

```
889 Объявляет — TSharedPtr<FTaskTrackEvent> TimingEvent;
891 Если (TaskId == TaskTrace::InvalidId)
893   Возвращает TimingEvent
896 Объявляет — const FTimingViewLayout& Layout = Viewport.GetLayout();
897 Объявляет — const float TopLaneY = GetPosY() + 1.0f + Layout.TimelineDY;
898 Объявляет — const float DY = InPosY - TopLaneY;
901 Если (DY >= 0 && DY < GetHeight() - 1.0f - 2 * Layout.TimelineDY)
903   Объявляет — const double EventTime = Viewport.SlateUnitsToTime(InPosX);
904   Объявляет — const int32 Depth = static_cast<int32>(DY / (Layout.EventH + Layout.EventDY));
906   Объявляет — TSharedPtr<const TraceServices::IAnalysisSession> Session = FInsightsManager::Get()->GetSession();
907   Если (!Session.IsValid())
909     Возвращает TimingEvent
912   Объявляет — TraceServices::FAnalysisSessionReadScope SessionReadScope(*Session.Get());
914   Объявляет — const TraceServices::ITasksProvider* TasksProvider = TraceServices::ReadTasksProvider(*Session.Get());
915   Если (!TasksProvider)
917     Возвращает TimingEvent
920   Объявляет — const TraceServices::FTaskInfo* Task = TasksProvider->TryGetTask(TaskId);
921   Если (!Task)
923     Возвращает TimingEvent
926   Объявляет — const double SecondsPerPixel = 1.0 / Viewport.GetScaleX();
928   Объявляет — auto IsEventTimeBetween = [SecondsPerPixel, EventTime](double TimeA, double TimeB) { return EventTime >= TimeA - 2 * SecondsPerPixel && EventTime <= TimeB + 2 * SecondsPerPixel; };
933   Если (Depth == 0)
935     Если (IsEventTimeBetween(Task->CreatedTimestamp, Task->LaunchedTimestamp))
937       Записывает в TimingEvent значение MakeShared<FTaskTrackEvent>(SharedThis(this), Task->CreatedTimestamp, Task->LaunchedTimestamp, 0, ETaskEventType::Created)
939     Иначе
939       Если (IsEventTimeBetween(Task->LaunchedTimestamp, Task->ScheduledTimestamp))
941         Записывает в TimingEvent значение MakeShared<FTaskTrackEvent>(SharedThis(this), Task->LaunchedTimestamp, Task->ScheduledTimestamp, 0, ETaskEventType::Launched)
943       Иначе
943         Если (IsEventTimeBetween(Task->ScheduledTimestamp, Task->StartedTimestamp))
945           Записывает в TimingEvent значение MakeShared<FTaskTrackEvent>(SharedThis(this), Task->ScheduledTimestamp, Task->StartedTimestamp, 0, ETaskEventType::Scheduled)
948         Иначе
948           Если (IsEventTimeBetween(Task->FinishedTimestamp, Task->CompletedTimestamp))
950             Записывает в TimingEvent значение MakeShared<FTaskTrackEvent>(SharedThis(this), Task->FinishedTimestamp, Task->CompletedTimestamp, 0, ETaskEventType::Finished)
952           Иначе
952             Если (IsEventTimeBetween(Task->CompletedTimestamp, Task->DestroyedTimestamp))
954               Записывает в TimingEvent значение MakeShared<FTaskTrackEvent>(SharedThis(this), Task->CompletedTimestamp >= Task->FinishedTimestamp ? Task->CompletedTimestamp : Task->FinishedTimestamp, Task->DestroyedTimestamp, 0, ETaskEventType::Completed)
956             Иначе
956               Если (IsEventTimeBetween(Task->StartedTimestamp, Task->FinishedTimestamp))
958                 Записывает в TimingEvent значение MakeShared<FTaskTrackEvent>(SharedThis(this), Task->StartedTimestamp, Task->FinishedTimestamp, 0, ETaskEventType::Started)
961     Если (TimingEvent.IsValid())
963       Вызывает TimingEvent->SetTaskId(Task->Id)
966   Иначе
966     Если (bShowDetailInfoOnTaskTrack)
968       Объявляет — auto GetEventFromRelations = [&TasksProvider, this, EventTime, Depth, SecondsPerPixel] (const TArray<TraceServices::FTaskInfo::FRelationInfo>& Relations, int32 RelationIndex, ETaskEventType EventType) -> TSharedPtr<FTaskTrackEvent> { if (RelationIndex < 0 || Relations.Num() <= RelationIndex) { return nullptr; } const TraceServices::FTaskInfo::FRelationInfo& Relation = Relations[RelationIndex]; { const TraceServices::FTaskInfo* TaskInfo = TasksProvider->TryGetTask(Relation.RelativeId); if (TaskInfo && EventTime >= TaskInfo->StartedTimestamp - 2 * SecondsPerPixel && EventTime <= TaskInfo->FinishedTimestamp + 2 * SecondsPerPixel) { TSharedPtr<FTaskTrackEvent> NewTimingEvent = MakeShared<FTaskTrackEvent>(SharedThis(this), TaskInfo->StartedTimestamp, TaskInfo->FinishedTimestamp, Depth, EventType); NewTimingEvent->SetTaskId(TaskInfo->Id); return NewTimingEvent; } } return nullptr; };
992       Записывает в TimingEvent значение GetEventFromRelations(Task->Prerequisites, Depth - 1, ETaskEventType::PrerequisiteStarted)
994       Если (!TimingEvent.IsValid())
996         Записывает в TimingEvent значение GetEventFromRelations(Task->ParentTasks, Depth - 1 - Task->Prerequisites.Num(), ETaskEventType::ParentStarted)
999       Если (!TimingEvent.IsValid())
1001         Записывает в TimingEvent значение GetEventFromRelations(Task->NestedTasks, Depth - 1, ETaskEventType::NestedStarted)
1004       Если (!TimingEvent.IsValid())
1006         Записывает в TimingEvent значение GetEventFromRelations(Task->Subsequents, Depth - 1, ETaskEventType::SubsequentStarted)
1011 Возвращает TimingEvent
```

<a id="sym-977526"></a>

## UE::Insights::TaskGraphProfiler::FTaskTimingTrack::GetEvent::__anona2f721890102

Source/Developer/TraceInsights/Private/Insights/TaskGraphProfiler/ViewModels/TaskTimingTrack.cpp, строка 929 · function

```
UE::Insights::TaskGraphProfiler::FTaskTimingTrack::GetEvent::__anona2f721890102(double TimeA, double TimeB)
```

Лямбда AST · строки 929–931

```
928 Захват лямбды — [SecondsPerPixel, EventTime]
930 Возвращает EventTime >= TimeA - 2 * SecondsPerPixel && EventTime <= TimeB + 2 * SecondsPerPixel
```

<a id="sym-977527"></a>

## UE::Insights::TaskGraphProfiler::FTaskTimingTrack::GetEvent::__anona2f721890202

Source/Developer/TraceInsights/Private/Insights/TaskGraphProfiler/ViewModels/TaskTimingTrack.cpp, строка 971 · function

```
TSharedPtr<FTaskTrackEvent> UE::Insights::TaskGraphProfiler::FTaskTimingTrack::GetEvent::__anona2f721890202(const TArray<TraceServices::FTaskInfo::FRelationInfo>& Relations, int32 RelationIndex, ETaskEventType EventType)
```

Лямбда AST · строки 971–990

```
969 Захват лямбды — [&TasksProvider, this, EventTime, Depth, SecondsPerPixel]
972 Если (RelationIndex < 0 || Relations.Num() <= RelationIndex)
974   Возвращает nullptr
976 Объявляет — const TraceServices::FTaskInfo::FRelationInfo& Relation = Relations[RelationIndex];
978 Объявляет — const TraceServices::FTaskInfo* TaskInfo = TasksProvider->TryGetTask(Relation.RelativeId);
979 Если (TaskInfo && EventTime >= TaskInfo->StartedTimestamp - 2 * SecondsPerPixel && EventTime <= TaskInfo->FinishedTimestamp + 2 * SecondsPerPixel)
983   Объявляет — TSharedPtr<FTaskTrackEvent> NewTimingEvent = MakeShared<FTaskTrackEvent>(SharedThis(this), TaskInfo->StartedTimestamp, TaskInfo->FinishedTimestamp, Depth, EventType);
984   Вызывает NewTimingEvent->SetTaskId(TaskInfo->Id)
985   Возвращает NewTimingEvent
989 Возвращает nullptr
```

<a id="sym-977528"></a>

## UE::Insights::TaskGraphProfiler::FTaskTimingTrack::InitTooltip

Source/Developer/TraceInsights/Private/Insights/TaskGraphProfiler/ViewModels/TaskTimingTrack.cpp, строка 1016 · function

```
void UE::Insights::TaskGraphProfiler::FTaskTimingTrack::InitTooltip(FTooltipDrawState & InOutTooltip,const ITimingEvent & InTooltipEvent) const
```

AST с фрагментами · строки 1016–1098

```
1018 Вызывает InOutTooltip.ResetContent()
1020 Если (!InTooltipEvent.CheckTrack(this) || !InTooltipEvent.Is<FTaskTrackEvent>())
1022   Завершает вызов без значения
1025 Объявляет — const FTaskTrackEvent& TaskTrackEvent = InTooltipEvent.As<FTaskTrackEvent>();
1026 Вызывает InOutTooltip.AddTitle(TaskTrackEvent.GetEventName())
1028 Объявляет — using namespace UE::Insights;
1029 Вызывает InOutTooltip.AddNameValueTextLine(TaskTrackEvent.GetStartLabel(), FormatTimeAuto(TaskTrackEvent.GetStartTime(), 6))
1030 Вызывает InOutTooltip.AddNameValueTextLine(TaskTrackEvent.GetEndLabel(), FormatTimeAuto(TaskTrackEvent.GetEndTime(), 6))
1031 Вызывает InOutTooltip.AddNameValueTextLine(TEXT("Duration:"), FormatTimeAuto(TaskTrackEvent.GetEndTime() - TaskTrackEvent.GetStartTime()))
1033 Объявляет — TSharedPtr<const TraceServices::IAnalysisSession> Session = FInsightsManager::Get()->GetSession();
1034 Если (!Session.IsValid())
1036   Завершает вызов без значения
1039 Объявляет — TraceServices::FAnalysisSessionReadScope SessionReadScope(*Session.Get());
1041 Объявляет — const TraceServices::ITasksProvider* TasksProvider = TraceServices::ReadTasksProvider(*Session.Get());
1042 Если (!TasksProvider)
1044   Завершает вызов без значения
1047 Объявляет — const TraceServices::FTaskInfo* Task = TasksProvider->TryGetTask(TaskTrackEvent.GetTaskId());
1048 Если (!Task)
1050   Завершает вызов без значения
1053 Вызывает InOutTooltip.AddNameValueTextLine(TEXT("Task Id:"), FString::Printf(TEXT("%" UINT64_FMT), Task->Id))
1055 Выбор ветви — switch (TaskTrackEvent.GetTaskEventType())
1057   Ветка ETaskEventType::Created
1058     Выходит из ближайшего цикла или switch — break;
1059   Ветка ETaskEventType::PrerequisiteStarted
1060   Ветка ETaskEventType::ParentStarted
1061   Ветка ETaskEventType::NestedStarted
1062   Ветка ETaskEventType::SubsequentStarted
1064     Объявляет — const TraceServices::IThreadProvider& ThreadProvider = TraceServices::ReadThreadProvider(*Session.Get());
1065     Объявляет — const TCHAR* StartedThreadName = ThreadProvider.GetThreadName(Task->StartedThreadId);
1066     Если (StartedThreadName)
1068       Вызывает InOutTooltip.AddNameValueTextLine(TEXT("Executed Thread Id:"), FString::Printf(TEXT("%u (%s)"), Task->StartedThreadId, StartedThreadName))
1070     Иначе
1072       Вызывает InOutTooltip.AddNameValueTextLine(TEXT("Executed Thread Id:"), FString::Printf(TEXT("%u (<unknown>)"), Task->StartedThreadId))
1074     Выходит из ближайшего цикла или switch — break;
1076   Ветка ETaskEventType::Launched
1078     Вызывает InOutTooltip.AddNameValueTextLine(TEXT("Prerequisite tasks:"), FString::Printf(TEXT("%d"), Task->Prerequisites.Num()))
1079     Выходит из ближайшего цикла или switch — break;
1081   Ветка ETaskEventType::Scheduled
1082     Выходит из ближайшего цикла или switch — break;
1083   Ветка ETaskEventType::Started
1084     Вызывает InOutTooltip.AddNameValueTextLine(TEXT("Nested tasks:"), FString::Printf(TEXT("%d"), Task->NestedTasks.Num()))
1085     Выходит из ближайшего цикла или switch — break;
1086   Ветка ETaskEventType::Finished
1087     Выходит из ближайшего цикла или switch — break;
1088   Ветка ETaskEventType::Completed
1089     Вызывает InOutTooltip.AddNameValueTextLine(TEXT("Parent tasks:"), FString::Printf(TEXT("%d"), Task->ParentTasks.Num()))
1090     Вызывает InOutTooltip.AddNameValueTextLine(TEXT("Subsequent tasks:"), FString::Printf(TEXT("%d"), Task->Subsequents.Num()))
1091     Выходит из ближайшего цикла или switch — break;
1092   Ветка default
1093     Вызывает checkf(false, TEXT("Unknown task event type"))
1094     Выходит из ближайшего цикла или switch — break;
1097 Вызывает InOutTooltip.UpdateLayout()
```

<a id="sym-977529"></a>

## UE::Insights::TaskGraphProfiler::FTaskTimingTrack::GetEventRelations

Source/Developer/TraceInsights/Private/Insights/TaskGraphProfiler/ViewModels/TaskTimingTrack.cpp, строка 1102 · function

```
void UE::Insights::TaskGraphProfiler::FTaskTimingTrack::GetEventRelations(const FThreadTrackEvent & InSelectedEvent)
```

AST · строки 1102–1174

```
1104 Объявляет — const int32 MaxTasksToShow = 30;
1105 Объявляет — double StartTime = InSelectedEvent.GetStartTime();
1106 Объявляет — double EndTime = InSelectedEvent.GetEndTime();
1108 Объявляет — TSharedRef<const TimingProfiler::FThreadTimingTrack> EventTrack = StaticCastSharedRef<const TimingProfiler::FThreadTimingTrack>(InSelectedEvent.GetTrack());
1109 Объявляет — uint32 ThreadId = EventTrack->GetThreadId();
1111 Вызывает FTaskGraphProfilerManager::Get()->ShowTaskRelations(&InSelectedEvent, ThreadId)
1113 Объявляет — TSharedPtr<const TraceServices::IAnalysisSession> Session = FInsightsManager::Get()->GetSession();
1114 Если (!Session.IsValid())
1116   Завершает вызов без значения
1119 Объявляет — const TraceServices::ITasksProvider* TasksProvider = TraceServices::ReadTasksProvider(*Session.Get());
1120 Если (!TasksProvider)
1122   Завершает вызов без значения
1125 Объявляет — const TraceServices::ITimingProfilerProvider* TimingProfilerProvider = TraceServices::ReadTimingProfilerProvider(*Session.Get());
1126 Если (!TimingProfilerProvider)
1128   Завершает вызов без значения
1132 Объявляет — TraceServices::FAnalysisSessionReadScope SessionReadScope(*Session.Get());
1134 Объявляет — const TraceServices::ITimingProfilerTimerReader& TimerReader = TimingProfilerProvider->GetTimerReader();
1136 Объявляет — const FThreadTrackEvent& ThreadTrackEvent = *static_cast<const FThreadTrackEvent*>(&InSelectedEvent);
1137 Объявляет — const TraceServices::FTimingProfilerTimer* Timer = TimerReader.GetTimer(ThreadTrackEvent.GetTimerIndex());
1138 Если (!Timer)
1140   Завершает вызов без значения
1144 Объявляет — const TraceServices::FWaitingForTasks* Waiting = TasksProvider->TryGetWaiting(Timer->Name, ThreadId, StartTime);
1145 Если (Waiting)
1147   Объявляет — int32 NumWaitedTasksToShow = FMath::Min(Waiting->Tasks.Num(), MaxTasksToShow);
1148   Цикл — for (int32 TaskIndex = 0; TaskIndex != NumWaitedTasksToShow; ++TaskIndex)
1150     Объявляет — const TraceServices::FTaskInfo* WaitedTask = TasksProvider->TryGetTask(Waiting->Tasks[TaskIndex]);
1151     Если (WaitedTask)
1153       Объявляет — int32 WaitingTaskExecutionDepth = FTaskGraphProfilerManager::Get()->GetDepthOfTaskExecution(WaitedTask->StartedTimestamp, WaitedTask->FinishedTimestamp, WaitedTask->StartedThreadId);
1155       Вызывает FTaskGraphProfilerManager::Get()->AddRelation(&InSelectedEvent, StartTime, ThreadId, -1, WaitedTask->StartedTimestamp, WaitedTask->StartedThreadId, WaitingTaskExecutionDepth, ETaskEventType::NestedStarted)
1156       Вызывает FTaskGraphProfilerManager::Get()->AddRelation(&InSelectedEvent, WaitedTask->CompletedTimestamp, WaitedTask->CompletedThreadId, WaitedTask->CompletedTimestamp, ThreadId, ETaskEventType::NestedCompleted)
1161 Объявляет — TArray<TaskTrace::FId> ParallelForTasks = TasksProvider->TryGetParallelForTasks(Timer->Name, ThreadId, StartTime, EndTime);
1162 Объявляет — int32 NumTasksToShow = FMath::Min(ParallelForTasks.Num(), MaxTasksToShow);
1163 Цикл — for (int32 TaskIndex = 0; TaskIndex != NumTasksToShow; ++TaskIndex)
1165   Объявляет — const TraceServices::FTaskInfo* Task = TasksProvider->TryGetTask(ParallelForTasks[TaskIndex]);
1166   Если (Task)
1168     Объявляет — int32 TaskExecutionDepth = FTaskGraphProfilerManager::Get()->GetDepthOfTaskExecution(Task->StartedTimestamp, Task->FinishedTimestamp, Task->StartedThreadId);
1169     Вызывает FTaskGraphProfilerManager::Get()->AddRelation(&InSelectedEvent, Task->StartedTimestamp, ThreadId, -1, Task->StartedTimestamp, Task->StartedThreadId, TaskExecutionDepth, ETaskEventType::NestedStarted)
1170     Вызывает FTaskGraphProfilerManager::Get()->AddRelation(&InSelectedEvent, Task->CompletedTimestamp, Task->CompletedThreadId, Task->CompletedTimestamp, ThreadId, ETaskEventType::NestedCompleted)
```

<a id="sym-977530"></a>

## UE::Insights::TaskGraphProfiler::FTaskTimingTrack::OnMouseButtonDown

Source/Developer/TraceInsights/Private/Insights/TaskGraphProfiler/ViewModels/TaskTimingTrack.cpp, строка 1178 · function

```
FReply UE::Insights::TaskGraphProfiler::FTaskTimingTrack::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 1178–1186

```
1180 Если (MouseEvent.GetEffectingButton() == EKeys::LeftMouseButton)
1182   Записывает в MousePositionOnButtonDown значение MyGeometry.AbsoluteToLocal(MouseEvent.GetScreenSpacePosition())
1185 Возвращает FReply::Unhandled()
```

<a id="sym-977531"></a>

## UE::Insights::TaskGraphProfiler::FTaskTimingTrack::OnMouseButtonUp

Source/Developer/TraceInsights/Private/Insights/TaskGraphProfiler/ViewModels/TaskTimingTrack.cpp, строка 1190 · function

```
FReply UE::Insights::TaskGraphProfiler::FTaskTimingTrack::OnMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 1190–1200

```
1192 Объявляет — FVector2D MousePositionOnButtonUp = MyGeometry.AbsoluteToLocal(MouseEvent.GetScreenSpacePosition());
1194 Если (MouseEvent.GetEffectingButton() == EKeys::LeftMouseButton && MousePositionOnButtonUp.Equals(MousePositionOnButtonDown, 2.0f))
1196   Вызывает SharedState.SetResetOnNextTick(true)
1199 Возвращает FReply::Unhandled()
```

<a id="sym-977532"></a>

## UE::Insights::TaskGraphProfiler::FTaskTimingSharedState::FTaskTimingSharedState

Source/Developer/TraceInsights/Private/Insights/TaskGraphProfiler/ViewModels/TaskTimingTrack.h, строка 29 · prototype

```
UE::Insights::TaskGraphProfiler::FTaskTimingSharedState::FTaskTimingSharedState(TimingProfiler::STimingView * InTimingView)
```

[Разбор связанной реализации](symbols-0978.md#sym-977483)

<a id="sym-977533"></a>

## UE::Insights::TaskGraphProfiler::FTaskTimingSharedState::~FTaskTimingSharedState

Source/Developer/TraceInsights/Private/Insights/TaskGraphProfiler/ViewModels/TaskTimingTrack.h, строка 30 · prototype

```
UE::Insights::TaskGraphProfiler::FTaskTimingSharedState::~FTaskTimingSharedState()
```

Явное объявление · строки 30–30

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-977534"></a>

## UE::Insights::TaskGraphProfiler::FTaskTimingSharedState::GetTaskTrack

Source/Developer/TraceInsights/Private/Insights/TaskGraphProfiler/ViewModels/TaskTimingTrack.h, строка 32 · function

```
TSharedPtr<FTaskTimingTrack> UE::Insights::TaskGraphProfiler::FTaskTimingSharedState::GetTaskTrack()
```

AST · строки 32–32

```
32 Возвращает TaskTrack
```

<a id="sym-977535"></a>

## UE::Insights::TaskGraphProfiler::FTaskTimingSharedState::IsTaskTrackVisible

Source/Developer/TraceInsights/Private/Insights/TaskGraphProfiler/ViewModels/TaskTimingTrack.h, строка 34 · prototype

```
bool UE::Insights::TaskGraphProfiler::FTaskTimingSharedState::IsTaskTrackVisible() const
```

Реализация для этой записи пока не установлена.

<a id="sym-977536"></a>

## UE::Insights::TaskGraphProfiler::FTaskTimingSharedState::OnBeginSession

Source/Developer/TraceInsights/Private/Insights/TaskGraphProfiler/ViewModels/TaskTimingTrack.h, строка 39 · prototype

```
void UE::Insights::TaskGraphProfiler::FTaskTimingSharedState::OnBeginSession(Timing::ITimingViewSession & InSession)
```

[Разбор связанной реализации](symbols-0978.md#sym-977484)

<a id="sym-977537"></a>

## UE::Insights::TaskGraphProfiler::FTaskTimingSharedState::OnEndSession

Source/Developer/TraceInsights/Private/Insights/TaskGraphProfiler/ViewModels/TaskTimingTrack.h, строка 40 · prototype

```
void UE::Insights::TaskGraphProfiler::FTaskTimingSharedState::OnEndSession(Timing::ITimingViewSession & InSession)
```

[Разбор связанной реализации](symbols-0978.md#sym-977485)

<a id="sym-977538"></a>

## UE::Insights::TaskGraphProfiler::FTaskTimingSharedState::Tick

Source/Developer/TraceInsights/Private/Insights/TaskGraphProfiler/ViewModels/TaskTimingTrack.h, строка 41 · prototype

```
void UE::Insights::TaskGraphProfiler::FTaskTimingSharedState::Tick(Timing::ITimingViewSession & InSession,const TraceServices::IAnalysisSession & InAnalysisSession)
```

[Разбор связанной реализации](symbols-0978.md#sym-977486)

<a id="sym-977539"></a>

## UE::Insights::TaskGraphProfiler::FTaskTimingSharedState::ExtendFilterMenu

Source/Developer/TraceInsights/Private/Insights/TaskGraphProfiler/ViewModels/TaskTimingTrack.h, строка 42 · prototype

```
void UE::Insights::TaskGraphProfiler::FTaskTimingSharedState::ExtendFilterMenu(Timing::ITimingViewSession & InSession,FMenuBuilder & InMenuBuilder)
```

[Разбор связанной реализации](symbols-0978.md#sym-977488)

<a id="sym-977540"></a>

## UE::Insights::TaskGraphProfiler::FTaskTimingSharedState::ExtendOtherTracksFilterMenu

Source/Developer/TraceInsights/Private/Insights/TaskGraphProfiler/ViewModels/TaskTimingTrack.h, строка 43 · prototype

```
void UE::Insights::TaskGraphProfiler::FTaskTimingSharedState::ExtendOtherTracksFilterMenu(Timing::ITimingViewSession & InSession,FMenuBuilder & InMenuBuilder)
```

[Разбор связанной реализации](symbols-0978.md#sym-977490)

<a id="sym-977541"></a>

## UE::Insights::TaskGraphProfiler::FTaskTimingSharedState::IsTaskTrackToggleOn

Source/Developer/TraceInsights/Private/Insights/TaskGraphProfiler/ViewModels/TaskTimingTrack.h, строка 47 · function

```
bool UE::Insights::TaskGraphProfiler::FTaskTimingSharedState::IsTaskTrackToggleOn() const
```

AST · строки 47–47

```
47 Возвращает bShowHideTaskTrack
```

<a id="sym-977542"></a>

## UE::Insights::TaskGraphProfiler::FTaskTimingSharedState::SetTaskTrackToggle

Source/Developer/TraceInsights/Private/Insights/TaskGraphProfiler/ViewModels/TaskTimingTrack.h, строка 48 · function

```
void UE::Insights::TaskGraphProfiler::FTaskTimingSharedState::SetTaskTrackToggle(bool bOnOff)
```

Выполняет присваивание bShowHideTaskTrack из bOnOff. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 48–48

```
48 Записывает в bShowHideTaskTrack значение bOnOff
```

<a id="sym-977543"></a>

## UE::Insights::TaskGraphProfiler::FTaskTimingSharedState::ShowTaskTrack

Source/Developer/TraceInsights/Private/Insights/TaskGraphProfiler/ViewModels/TaskTimingTrack.h, строка 49 · function

```
void UE::Insights::TaskGraphProfiler::FTaskTimingSharedState::ShowTaskTrack()
```

Передаёт управление SetTaskTrackToggle с аргументами true. Сам вызов записан как отдельная инструкция.

AST · строки 49–49

```
49 Вызывает SetTaskTrackToggle(true)
```

<a id="sym-977544"></a>

## UE::Insights::TaskGraphProfiler::FTaskTimingSharedState::HideTaskTrack

Source/Developer/TraceInsights/Private/Insights/TaskGraphProfiler/ViewModels/TaskTimingTrack.h, строка 50 · function

```
void UE::Insights::TaskGraphProfiler::FTaskTimingSharedState::HideTaskTrack()
```

Передаёт управление SetTaskTrackToggle с аргументами false. Сам вызов записан как отдельная инструкция.

AST · строки 50–50

```
50 Вызывает SetTaskTrackToggle(false)
```

<a id="sym-977545"></a>

## UE::Insights::TaskGraphProfiler::FTaskTimingSharedState::SetTaskId

Source/Developer/TraceInsights/Private/Insights/TaskGraphProfiler/ViewModels/TaskTimingTrack.h, строка 52 · prototype

```
void UE::Insights::TaskGraphProfiler::FTaskTimingSharedState::SetTaskId(TaskTrace::FId InTaskId)
```

[Разбор связанной реализации](symbols-0978.md#sym-977489)

<a id="sym-977546"></a>

## UE::Insights::TaskGraphProfiler::FTaskTimingSharedState::SetResetOnNextTick

Source/Developer/TraceInsights/Private/Insights/TaskGraphProfiler/ViewModels/TaskTimingTrack.h, строка 54 · function

```
void UE::Insights::TaskGraphProfiler::FTaskTimingSharedState::SetResetOnNextTick(bool bInValue)
```

Выполняет присваивание bResetOnNextTick из bInValue. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 54–54

```
54 Записывает в bResetOnNextTick значение bInValue
```

<a id="sym-977547"></a>

## UE::Insights::TaskGraphProfiler::FTaskTimingSharedState::GetTimingView

Source/Developer/TraceInsights/Private/Insights/TaskGraphProfiler/ViewModels/TaskTimingTrack.h, строка 56 · prototype

```
TSharedPtr<TimingProfiler::STimingView> UE::Insights::TaskGraphProfiler::FTaskTimingSharedState::GetTimingView()
```

[Разбор связанной реализации](symbols-0978.md#sym-977487)

<a id="sym-977548"></a>

## UE::Insights::TaskGraphProfiler::FTaskTimingSharedState::InitCommandList

Source/Developer/TraceInsights/Private/Insights/TaskGraphProfiler/ViewModels/TaskTimingTrack.h, строка 59 · prototype

```
void UE::Insights::TaskGraphProfiler::FTaskTimingSharedState::InitCommandList(TSharedPtr<TimingProfiler::STimingView> TimingView)
```

[Разбор связанной реализации](symbols-0978.md#sym-977492)

<a id="sym-977549"></a>

## UE::Insights::TaskGraphProfiler::FTaskTimingSharedState::BuildTasksSubMenu

Source/Developer/TraceInsights/Private/Insights/TaskGraphProfiler/ViewModels/TaskTimingTrack.h, строка 61 · prototype

```
void UE::Insights::TaskGraphProfiler::FTaskTimingSharedState::BuildTasksSubMenu(FMenuBuilder & MenuBuilder)
```

[Разбор связанной реализации](symbols-0978.md#sym-977491)

<a id="sym-977550"></a>

## UE::Insights::TaskGraphProfiler::FTaskTimingSharedState::ContextMenu_ShowTaskTransitions_Execute

Source/Developer/TraceInsights/Private/Insights/TaskGraphProfiler/ViewModels/TaskTimingTrack.h, строка 63 · prototype

```
void UE::Insights::TaskGraphProfiler::FTaskTimingSharedState::ContextMenu_ShowTaskTransitions_Execute()
```

[Разбор связанной реализации](symbols-0978.md#sym-977493)

<a id="sym-977551"></a>

## UE::Insights::TaskGraphProfiler::FTaskTimingSharedState::ContextMenu_ShowTaskTransitions_CanExecute

Source/Developer/TraceInsights/Private/Insights/TaskGraphProfiler/ViewModels/TaskTimingTrack.h, строка 64 · prototype

```
bool UE::Insights::TaskGraphProfiler::FTaskTimingSharedState::ContextMenu_ShowTaskTransitions_CanExecute()
```

[Разбор связанной реализации](symbols-0978.md#sym-977494)

<a id="sym-977552"></a>

## UE::Insights::TaskGraphProfiler::FTaskTimingSharedState::ContextMenu_ShowTaskTransitions_IsChecked

Source/Developer/TraceInsights/Private/Insights/TaskGraphProfiler/ViewModels/TaskTimingTrack.h, строка 65 · prototype

```
bool UE::Insights::TaskGraphProfiler::FTaskTimingSharedState::ContextMenu_ShowTaskTransitions_IsChecked()
```

[Разбор связанной реализации](symbols-0978.md#sym-977495)

<a id="sym-977553"></a>

## UE::Insights::TaskGraphProfiler::FTaskTimingSharedState::ContextMenu_ShowTaskConnections_Execute

Source/Developer/TraceInsights/Private/Insights/TaskGraphProfiler/ViewModels/TaskTimingTrack.h, строка 67 · prototype

```
void UE::Insights::TaskGraphProfiler::FTaskTimingSharedState::ContextMenu_ShowTaskConnections_Execute()
```

[Разбор связанной реализации](symbols-0978.md#sym-977496)

<a id="sym-977554"></a>

## UE::Insights::TaskGraphProfiler::FTaskTimingSharedState::ContextMenu_ShowTaskConnections_CanExecute

Source/Developer/TraceInsights/Private/Insights/TaskGraphProfiler/ViewModels/TaskTimingTrack.h, строка 68 · prototype

```
bool UE::Insights::TaskGraphProfiler::FTaskTimingSharedState::ContextMenu_ShowTaskConnections_CanExecute()
```

[Разбор связанной реализации](symbols-0978.md#sym-977497)

<a id="sym-977555"></a>

## UE::Insights::TaskGraphProfiler::FTaskTimingSharedState::ContextMenu_ShowTaskConnections_IsChecked

Source/Developer/TraceInsights/Private/Insights/TaskGraphProfiler/ViewModels/TaskTimingTrack.h, строка 69 · prototype

```
bool UE::Insights::TaskGraphProfiler::FTaskTimingSharedState::ContextMenu_ShowTaskConnections_IsChecked()
```

[Разбор связанной реализации](symbols-0978.md#sym-977498)

<a id="sym-977556"></a>

## UE::Insights::TaskGraphProfiler::FTaskTimingSharedState::ContextMenu_ShowTaskPrerequisites_Execute

Source/Developer/TraceInsights/Private/Insights/TaskGraphProfiler/ViewModels/TaskTimingTrack.h, строка 71 · prototype

```
void UE::Insights::TaskGraphProfiler::FTaskTimingSharedState::ContextMenu_ShowTaskPrerequisites_Execute()
```

[Разбор связанной реализации](symbols-0978.md#sym-977501)

<a id="sym-977557"></a>

## UE::Insights::TaskGraphProfiler::FTaskTimingSharedState::ContextMenu_ShowTaskPrerequisites_CanExecute

Source/Developer/TraceInsights/Private/Insights/TaskGraphProfiler/ViewModels/TaskTimingTrack.h, строка 72 · prototype

```
bool UE::Insights::TaskGraphProfiler::FTaskTimingSharedState::ContextMenu_ShowTaskPrerequisites_CanExecute()
```

[Разбор связанной реализации](symbols-0978.md#sym-977499)

<a id="sym-977558"></a>

## UE::Insights::TaskGraphProfiler::FTaskTimingSharedState::ContextMenu_ShowTaskPrerequisites_IsChecked

Source/Developer/TraceInsights/Private/Insights/TaskGraphProfiler/ViewModels/TaskTimingTrack.h, строка 73 · prototype

```
bool UE::Insights::TaskGraphProfiler::FTaskTimingSharedState::ContextMenu_ShowTaskPrerequisites_IsChecked()
```

[Разбор связанной реализации](symbols-0978.md#sym-977500)

<a id="sym-977559"></a>

## UE::Insights::TaskGraphProfiler::FTaskTimingSharedState::ContextMenu_ShowTaskSubsequents_Execute

Source/Developer/TraceInsights/Private/Insights/TaskGraphProfiler/ViewModels/TaskTimingTrack.h, строка 75 · prototype

```
void UE::Insights::TaskGraphProfiler::FTaskTimingSharedState::ContextMenu_ShowTaskSubsequents_Execute()
```

[Разбор связанной реализации](symbols-0978.md#sym-977504)

<a id="sym-977560"></a>

## UE::Insights::TaskGraphProfiler::FTaskTimingSharedState::ContextMenu_ShowTaskSubsequents_CanExecute

Source/Developer/TraceInsights/Private/Insights/TaskGraphProfiler/ViewModels/TaskTimingTrack.h, строка 76 · prototype

```
bool UE::Insights::TaskGraphProfiler::FTaskTimingSharedState::ContextMenu_ShowTaskSubsequents_CanExecute()
```

[Разбор связанной реализации](symbols-0978.md#sym-977502)

<a id="sym-977561"></a>

## UE::Insights::TaskGraphProfiler::FTaskTimingSharedState::ContextMenu_ShowTaskSubsequents_IsChecked

Source/Developer/TraceInsights/Private/Insights/TaskGraphProfiler/ViewModels/TaskTimingTrack.h, строка 77 · prototype

```
bool UE::Insights::TaskGraphProfiler::FTaskTimingSharedState::ContextMenu_ShowTaskSubsequents_IsChecked()
```

[Разбор связанной реализации](symbols-0978.md#sym-977503)

<a id="sym-977562"></a>

## UE::Insights::TaskGraphProfiler::FTaskTimingSharedState::ContextMenu_ShowParentTasks_Execute

Source/Developer/TraceInsights/Private/Insights/TaskGraphProfiler/ViewModels/TaskTimingTrack.h, строка 79 · prototype

```
void UE::Insights::TaskGraphProfiler::FTaskTimingSharedState::ContextMenu_ShowParentTasks_Execute()
```

[Разбор связанной реализации](symbols-0978.md#sym-977507)

<a id="sym-977563"></a>

## UE::Insights::TaskGraphProfiler::FTaskTimingSharedState::ContextMenu_ShowParentTasks_CanExecute

Source/Developer/TraceInsights/Private/Insights/TaskGraphProfiler/ViewModels/TaskTimingTrack.h, строка 80 · prototype

```
bool UE::Insights::TaskGraphProfiler::FTaskTimingSharedState::ContextMenu_ShowParentTasks_CanExecute()
```

[Разбор связанной реализации](symbols-0978.md#sym-977505)

<a id="sym-977564"></a>

## UE::Insights::TaskGraphProfiler::FTaskTimingSharedState::ContextMenu_ShowParentTasks_IsChecked

Source/Developer/TraceInsights/Private/Insights/TaskGraphProfiler/ViewModels/TaskTimingTrack.h, строка 81 · prototype

```
bool UE::Insights::TaskGraphProfiler::FTaskTimingSharedState::ContextMenu_ShowParentTasks_IsChecked()
```

[Разбор связанной реализации](symbols-0978.md#sym-977506)

<a id="sym-977565"></a>

## UE::Insights::TaskGraphProfiler::FTaskTimingSharedState::ContextMenu_ShowNestedTasks_Execute

Source/Developer/TraceInsights/Private/Insights/TaskGraphProfiler/ViewModels/TaskTimingTrack.h, строка 83 · prototype

```
void UE::Insights::TaskGraphProfiler::FTaskTimingSharedState::ContextMenu_ShowNestedTasks_Execute()
```

[Разбор связанной реализации](symbols-0978.md#sym-977510)

<a id="sym-977566"></a>

## UE::Insights::TaskGraphProfiler::FTaskTimingSharedState::ContextMenu_ShowNestedTasks_CanExecute

Source/Developer/TraceInsights/Private/Insights/TaskGraphProfiler/ViewModels/TaskTimingTrack.h, строка 84 · prototype

```
bool UE::Insights::TaskGraphProfiler::FTaskTimingSharedState::ContextMenu_ShowNestedTasks_CanExecute()
```

[Разбор связанной реализации](symbols-0978.md#sym-977508)

<a id="sym-977567"></a>

## UE::Insights::TaskGraphProfiler::FTaskTimingSharedState::ContextMenu_ShowNestedTasks_IsChecked

Source/Developer/TraceInsights/Private/Insights/TaskGraphProfiler/ViewModels/TaskTimingTrack.h, строка 85 · prototype

```
bool UE::Insights::TaskGraphProfiler::FTaskTimingSharedState::ContextMenu_ShowNestedTasks_IsChecked()
```

[Разбор связанной реализации](symbols-0978.md#sym-977509)

<a id="sym-977568"></a>

## UE::Insights::TaskGraphProfiler::FTaskTimingSharedState::ContextMenu_ShowCriticalPath_Execute

Source/Developer/TraceInsights/Private/Insights/TaskGraphProfiler/ViewModels/TaskTimingTrack.h, строка 87 · prototype

```
void UE::Insights::TaskGraphProfiler::FTaskTimingSharedState::ContextMenu_ShowCriticalPath_Execute()
```

[Разбор связанной реализации](symbols-0978.md#sym-977513)

<a id="sym-977569"></a>

## UE::Insights::TaskGraphProfiler::FTaskTimingSharedState::ContextMenu_ShowCriticalPath_CanExecute

Source/Developer/TraceInsights/Private/Insights/TaskGraphProfiler/ViewModels/TaskTimingTrack.h, строка 88 · prototype

```
bool UE::Insights::TaskGraphProfiler::FTaskTimingSharedState::ContextMenu_ShowCriticalPath_CanExecute()
```

[Разбор связанной реализации](symbols-0978.md#sym-977511)

<a id="sym-977570"></a>

## UE::Insights::TaskGraphProfiler::FTaskTimingSharedState::ContextMenu_ShowCriticalPath_IsChecked

Source/Developer/TraceInsights/Private/Insights/TaskGraphProfiler/ViewModels/TaskTimingTrack.h, строка 89 · prototype

```
bool UE::Insights::TaskGraphProfiler::FTaskTimingSharedState::ContextMenu_ShowCriticalPath_IsChecked()
```

[Разбор связанной реализации](symbols-0978.md#sym-977512)

<a id="sym-977571"></a>

## UE::Insights::TaskGraphProfiler::FTaskTimingSharedState::ContextMenu_ShowTaskTrack_Execute

Source/Developer/TraceInsights/Private/Insights/TaskGraphProfiler/ViewModels/TaskTimingTrack.h, строка 91 · prototype

```
void UE::Insights::TaskGraphProfiler::FTaskTimingSharedState::ContextMenu_ShowTaskTrack_Execute()
```

[Разбор связанной реализации](symbols-0978.md#sym-977514)

<a id="sym-977572"></a>

## UE::Insights::TaskGraphProfiler::FTaskTimingSharedState::ContextMenu_ShowTaskTrack_CanExecute

Source/Developer/TraceInsights/Private/Insights/TaskGraphProfiler/ViewModels/TaskTimingTrack.h, строка 92 · prototype

```
bool UE::Insights::TaskGraphProfiler::FTaskTimingSharedState::ContextMenu_ShowTaskTrack_CanExecute()
```

[Разбор связанной реализации](symbols-0978.md#sym-977515)

<a id="sym-977573"></a>

## UE::Insights::TaskGraphProfiler::FTaskTimingSharedState::ContextMenu_ShowTaskTrack_IsChecked

Source/Developer/TraceInsights/Private/Insights/TaskGraphProfiler/ViewModels/TaskTimingTrack.h, строка 93 · prototype

```
bool UE::Insights::TaskGraphProfiler::FTaskTimingSharedState::ContextMenu_ShowTaskTrack_IsChecked()
```

[Разбор связанной реализации](symbols-0978.md#sym-977516)

<a id="sym-977574"></a>

## UE::Insights::TaskGraphProfiler::FTaskTimingSharedState::ContextMenu_ShowDetailedTaskTrackInfo_Execute

Source/Developer/TraceInsights/Private/Insights/TaskGraphProfiler/ViewModels/TaskTimingTrack.h, строка 95 · prototype

```
void UE::Insights::TaskGraphProfiler::FTaskTimingSharedState::ContextMenu_ShowDetailedTaskTrackInfo_Execute()
```

[Разбор связанной реализации](symbols-0978.md#sym-977517)

<a id="sym-977575"></a>

## UE::Insights::TaskGraphProfiler::FTaskTimingSharedState::ContextMenu_ShowDetailedTaskTrackInfo_CanExecute

Source/Developer/TraceInsights/Private/Insights/TaskGraphProfiler/ViewModels/TaskTimingTrack.h, строка 96 · prototype

```
bool UE::Insights::TaskGraphProfiler::FTaskTimingSharedState::ContextMenu_ShowDetailedTaskTrackInfo_CanExecute()
```

[Разбор связанной реализации](symbols-0978.md#sym-977518)

<a id="sym-977576"></a>

## UE::Insights::TaskGraphProfiler::FTaskTimingSharedState::ContextMenu_ShowDetailedTaskTrackInfo_IsChecked

Source/Developer/TraceInsights/Private/Insights/TaskGraphProfiler/ViewModels/TaskTimingTrack.h, строка 97 · prototype

```
bool UE::Insights::TaskGraphProfiler::FTaskTimingSharedState::ContextMenu_ShowDetailedTaskTrackInfo_IsChecked()
```

[Разбор связанной реализации](symbols-0978.md#sym-977519)

<a id="sym-977577"></a>

## UE::Insights::TaskGraphProfiler::FTaskTimingSharedState::OnTaskSettingsChanged

Source/Developer/TraceInsights/Private/Insights/TaskGraphProfiler/ViewModels/TaskTimingTrack.h, строка 99 · prototype

```
void UE::Insights::TaskGraphProfiler::FTaskTimingSharedState::OnTaskSettingsChanged()
```

[Разбор связанной реализации](symbols-0978.md#sym-977520)

<a id="sym-977578"></a>

## UE::Insights::TaskGraphProfiler::FTaskTimingTrack::FTaskTimingTrack

Source/Developer/TraceInsights/Private/Insights/TaskGraphProfiler/ViewModels/TaskTimingTrack.h, строка 117 · function

```
UE::Insights::TaskGraphProfiler::FTaskTimingTrack::FTaskTimingTrack(FTaskTimingSharedState & InSharedState,const FString & InName,uint32 InTimelineIndex)
```

AST · строки 117–122

```
118 Инициализирует — : FTimingEventsTrack(InName) , TimelineIndex(InTimelineIndex) , SharedState(InSharedState)
121 Пустое тело функции.
```

<a id="sym-977579"></a>

## UE::Insights::TaskGraphProfiler::FTaskTimingTrack::~FTaskTimingTrack

Source/Developer/TraceInsights/Private/Insights/TaskGraphProfiler/ViewModels/TaskTimingTrack.h, строка 124 · prototype

```
UE::Insights::TaskGraphProfiler::FTaskTimingTrack::~FTaskTimingTrack()
```

Явное объявление · строки 124–124

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-977580"></a>

## UE::Insights::TaskGraphProfiler::FTaskTimingTrack::GetTimelineIndex

Source/Developer/TraceInsights/Private/Insights/TaskGraphProfiler/ViewModels/TaskTimingTrack.h, строка 126 · function

```
uint32 UE::Insights::TaskGraphProfiler::FTaskTimingTrack::GetTimelineIndex() const
```

AST · строки 126–126

```
126 Возвращает TimelineIndex
```

<a id="sym-977581"></a>

## UE::Insights::TaskGraphProfiler::FTaskTimingTrack::BuildDrawState

Source/Developer/TraceInsights/Private/Insights/TaskGraphProfiler/ViewModels/TaskTimingTrack.h, строка 128 · prototype

```
void UE::Insights::TaskGraphProfiler::FTaskTimingTrack::BuildDrawState(ITimingEventsTrackDrawStateBuilder & Builder,const ITimingTrackUpdateContext & Context)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 816](symbols-0978.md#sym-977522)

<a id="sym-977582"></a>

## UE::Insights::TaskGraphProfiler::FTaskTimingTrack::BuildFilteredDrawState

Source/Developer/TraceInsights/Private/Insights/TaskGraphProfiler/ViewModels/TaskTimingTrack.h, строка 129 · prototype

```
void UE::Insights::TaskGraphProfiler::FTaskTimingTrack::BuildFilteredDrawState(ITimingEventsTrackDrawStateBuilder & Builder,const ITimingTrackUpdateContext & Context)
```

[Разбор связанной реализации](symbols-0978.md#sym-977522)

<a id="sym-977583"></a>

## UE::Insights::TaskGraphProfiler::FTaskTimingTrack::OnMouseButtonDown

Source/Developer/TraceInsights/Private/Insights/TaskGraphProfiler/ViewModels/TaskTimingTrack.h, строка 130 · prototype

```
FReply UE::Insights::TaskGraphProfiler::FTaskTimingTrack::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0978.md#sym-977530)

<a id="sym-977584"></a>

## UE::Insights::TaskGraphProfiler::FTaskTimingTrack::OnMouseButtonUp

Source/Developer/TraceInsights/Private/Insights/TaskGraphProfiler/ViewModels/TaskTimingTrack.h, строка 131 · prototype

```
FReply UE::Insights::TaskGraphProfiler::FTaskTimingTrack::OnMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0978.md#sym-977531)

<a id="sym-977585"></a>

## UE::Insights::TaskGraphProfiler::FTaskTimingTrack::PostDraw

Source/Developer/TraceInsights/Private/Insights/TaskGraphProfiler/ViewModels/TaskTimingTrack.h, строка 133 · prototype

```
void UE::Insights::TaskGraphProfiler::FTaskTimingTrack::PostDraw(const ITimingTrackDrawContext & Context) const
```

[Разбор связанной реализации](symbols-0978.md#sym-977523)

<a id="sym-977586"></a>

## UE::Insights::TaskGraphProfiler::FTaskTimingTrack::InitTooltip

Source/Developer/TraceInsights/Private/Insights/TaskGraphProfiler/ViewModels/TaskTimingTrack.h, строка 135 · prototype

```
void UE::Insights::TaskGraphProfiler::FTaskTimingTrack::InitTooltip(FTooltipDrawState & InOutTooltip,const ITimingEvent & InTooltipEvent) const
```

[Разбор связанной реализации](symbols-0978.md#sym-977528)

<a id="sym-977587"></a>

## UE::Insights::TaskGraphProfiler::FTaskTimingTrack::GetEvent

Source/Developer/TraceInsights/Private/Insights/TaskGraphProfiler/ViewModels/TaskTimingTrack.h, строка 137 · prototype

```
const TSharedPtr<const ITimingEvent> UE::Insights::TaskGraphProfiler::FTaskTimingTrack::GetEvent(float InPosX,float InPosY,const FTimingTrackViewport & Viewport) const
```

[Разбор связанной реализации](symbols-0978.md#sym-977525)

<a id="sym-977588"></a>

## UE::Insights::TaskGraphProfiler::FTaskTimingTrack::SetTaskId

Source/Developer/TraceInsights/Private/Insights/TaskGraphProfiler/ViewModels/TaskTimingTrack.h, строка 139 · function

```
void UE::Insights::TaskGraphProfiler::FTaskTimingTrack::SetTaskId(TaskTrace::FId InTaskId)
```

AST · строки 139–139

```
139 Записывает в TaskId значение InTaskId
139 Вызывает SetDirtyFlag()
```

<a id="sym-977589"></a>

## UE::Insights::TaskGraphProfiler::FTaskTimingTrack::GetTaskId

Source/Developer/TraceInsights/Private/Insights/TaskGraphProfiler/ViewModels/TaskTimingTrack.h, строка 140 · function

```
TaskTrace::FId UE::Insights::TaskGraphProfiler::FTaskTimingTrack::GetTaskId()
```

AST · строки 140–140

```
140 Возвращает TaskId
```

<a id="sym-977590"></a>

## UE::Insights::TaskGraphProfiler::FTaskTimingTrack::OnTimingEventSelected

Source/Developer/TraceInsights/Private/Insights/TaskGraphProfiler/ViewModels/TaskTimingTrack.h, строка 142 · prototype

```
void UE::Insights::TaskGraphProfiler::FTaskTimingTrack::OnTimingEventSelected(TSharedPtr<const ITimingEvent> InSelectedEvent)
```

[Разбор связанной реализации](symbols-0978.md#sym-977524)

<a id="sym-977591"></a>

## UE::Insights::TaskGraphProfiler::FTaskTimingTrack::GetEventRelations

Source/Developer/TraceInsights/Private/Insights/TaskGraphProfiler/ViewModels/TaskTimingTrack.h, строка 143 · prototype

```
void UE::Insights::TaskGraphProfiler::FTaskTimingTrack::GetEventRelations(const FThreadTrackEvent & InSelectedEvent)
```

[Разбор связанной реализации](symbols-0978.md#sym-977529)

<a id="sym-977592"></a>

## UE::Insights::TaskGraphProfiler::FTaskTimingTrack::SetShowDetailedInfoOnTaskTrack

Source/Developer/TraceInsights/Private/Insights/TaskGraphProfiler/ViewModels/TaskTimingTrack.h, строка 145 · function

```
void UE::Insights::TaskGraphProfiler::FTaskTimingTrack::SetShowDetailedInfoOnTaskTrack(bool InValue)
```

Выполняет присваивание bShowDetailInfoOnTaskTrack из InValue. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 145–145

```
145 Записывает в bShowDetailInfoOnTaskTrack значение InValue
```

<a id="sym-977593"></a>

## UE::Insights::TaskGraphProfiler::FTaskTimingTrack::GetShowDetailedInfoOnTaskTrack

Source/Developer/TraceInsights/Private/Insights/TaskGraphProfiler/ViewModels/TaskTimingTrack.h, строка 146 · function

```
bool UE::Insights::TaskGraphProfiler::FTaskTimingTrack::GetShowDetailedInfoOnTaskTrack()
```

AST · строки 146–146

```
146 Возвращает bShowDetailInfoOnTaskTrack
```

<a id="sym-977594"></a>

## UE::Insights::TaskGraphProfiler::INSIGHTS_IMPLEMENT_RTTI

Source/Developer/TraceInsights/Private/Insights/TaskGraphProfiler/ViewModels/TaskTrackEvent.cpp, строка 10 · function

```
UE::Insights::TaskGraphProfiler::INSIGHTS_IMPLEMENT_RTTI(FTaskTrackEvent)
```

Границы Ctags · строки 10–17

```
17 Пустое тело функции.
```

<a id="sym-977595"></a>

## UE::Insights::TaskGraphProfiler::FTaskTrackEvent::GetStartLabel

Source/Developer/TraceInsights/Private/Insights/TaskGraphProfiler/ViewModels/TaskTrackEvent.cpp, строка 21 · function

```
FString UE::Insights::TaskGraphProfiler::FTaskTrackEvent::GetStartLabel() const
```

AST · строки 21–47

```
23 Выбор ветви — switch (TaskEventType)
25   Ветка ETaskEventType::Created
26     Возвращает TEXT("Created Time:")
27   Ветка ETaskEventType::Launched
28     Возвращает TEXT("Launched Time")
29   Ветка ETaskEventType::Scheduled
30     Возвращает TEXT("Scheduled Time:")
31   Ветка ETaskEventType::Started
32   Ветка ETaskEventType::PrerequisiteStarted
33   Ветка ETaskEventType::ParentStarted
34   Ветка ETaskEventType::NestedStarted
35   Ветка ETaskEventType::SubsequentStarted
36     Возвращает TEXT("Started Time:")
37   Ветка ETaskEventType::Finished
38     Возвращает TEXT("Finished Time:")
39   Ветка ETaskEventType::Completed
40     Возвращает TEXT("Completed Time:")
41   Ветка default
42     Вызывает checkf(false, TEXT("Unknown task event type"))
43     Выходит из ближайшего цикла или switch — break;
46 Возвращает TEXT("")
```

<a id="sym-977596"></a>

## UE::Insights::TaskGraphProfiler::FTaskTrackEvent::GetEndLabel

Source/Developer/TraceInsights/Private/Insights/TaskGraphProfiler/ViewModels/TaskTrackEvent.cpp, строка 51 · function

```
FString UE::Insights::TaskGraphProfiler::FTaskTrackEvent::GetEndLabel() const
```

AST · строки 51–77

```
53 Выбор ветви — switch (TaskEventType)
55   Ветка ETaskEventType::Created
56     Возвращает TEXT("Launched Time:")
57   Ветка ETaskEventType::Launched
58     Возвращает TEXT("Scheduled Time")
59   Ветка ETaskEventType::Scheduled
60     Возвращает TEXT("Started Time:")
61   Ветка ETaskEventType::Started
62   Ветка ETaskEventType::PrerequisiteStarted
63   Ветка ETaskEventType::ParentStarted
64   Ветка ETaskEventType::NestedStarted
65   Ветка ETaskEventType::SubsequentStarted
66     Возвращает TEXT("Finished Time:")
67   Ветка ETaskEventType::Finished
68     Возвращает TEXT("Completed Time:")
69   Ветка ETaskEventType::Completed
70     Возвращает TEXT("Destroyed Time:")
71   Ветка default
72     Вызывает checkf(false, TEXT("Unknown task event type"))
73     Выходит из ближайшего цикла или switch — break;
76 Возвращает TEXT("")
```

<a id="sym-977597"></a>

## UE::Insights::TaskGraphProfiler::FTaskTrackEvent::GetEventName

Source/Developer/TraceInsights/Private/Insights/TaskGraphProfiler/ViewModels/TaskTrackEvent.cpp, строка 81 · function

```
FString UE::Insights::TaskGraphProfiler::FTaskTrackEvent::GetEventName() const
```

AST с фрагментами · строки 81–112

```
83 Выбор ветви — switch (TaskEventType)
85   Ветка ETaskEventType::Created
86     Возвращает TEXT("Created")
87   Ветка ETaskEventType::Launched
88     Возвращает TEXT("Launched")
89   Ветка ETaskEventType::Scheduled
90     Возвращает TEXT("Scheduled")
91   Ветка ETaskEventType::Started
92     Возвращает TEXT("Executing")
93   Ветка ETaskEventType::Finished
94     Возвращает TEXT("Finished")
95   Ветка ETaskEventType::Completed
96     Возвращает TEXT("Completed")
97   Ветка ETaskEventType::PrerequisiteStarted
98     Возвращает FString::Printf(TEXT("Prerequisite Task %" UINT64_FMT " Executing"), GetTaskId())
99   Ветка ETaskEventType::ParentStarted
100     Возвращает FString::Printf(TEXT("Parent Task %" UINT64_FMT " Executing"), GetTaskId())
101   Ветка ETaskEventType::NestedStarted
102     Возвращает FString::Printf(TEXT("Nested Task %" UINT64_FMT " Executing"), GetTaskId())
103   Ветка ETaskEventType::SubsequentStarted
104     Возвращает FString::Printf(TEXT("Subsequent Task %" UINT64_FMT " Executing"), GetTaskId())
106   Ветка default
107     Вызывает checkf(false, TEXT("Unknown task event type"))
108     Выходит из ближайшего цикла или switch — break;
111 Возвращает TEXT("")
```

<a id="sym-977598"></a>

## UE::Insights::TaskGraphProfiler::FTaskTrackEvent::FTaskTrackEvent

Source/Developer/TraceInsights/Private/Insights/TaskGraphProfiler/ViewModels/TaskTrackEvent.h, строка 23 · prototype

```
UE::Insights::TaskGraphProfiler::FTaskTrackEvent::FTaskTrackEvent(const TSharedRef<const FBaseTimingTrack> InTrack,double InStartTime,double InEndTime,uint32 InDepth,ETaskEventType InTaskEventType)
```

Реализация для этой записи пока не установлена.

<a id="sym-977599"></a>

## UE::Insights::TaskGraphProfiler::FTaskTrackEvent::~FTaskTrackEvent

Source/Developer/TraceInsights/Private/Insights/TaskGraphProfiler/ViewModels/TaskTrackEvent.h, строка 24 · prototype

```
UE::Insights::TaskGraphProfiler::FTaskTrackEvent::~FTaskTrackEvent()
```

Явное объявление · строки 24–24

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-977600"></a>

## UE::Insights::TaskGraphProfiler::FTaskTrackEvent::GetStartLabel

Source/Developer/TraceInsights/Private/Insights/TaskGraphProfiler/ViewModels/TaskTrackEvent.h, строка 26 · prototype

```
FString UE::Insights::TaskGraphProfiler::FTaskTrackEvent::GetStartLabel() const
```

[Разбор связанной реализации](symbols-0978.md#sym-977595)

<a id="sym-977601"></a>

## UE::Insights::TaskGraphProfiler::FTaskTrackEvent::GetEndLabel

Source/Developer/TraceInsights/Private/Insights/TaskGraphProfiler/ViewModels/TaskTrackEvent.h, строка 27 · prototype

```
FString UE::Insights::TaskGraphProfiler::FTaskTrackEvent::GetEndLabel() const
```

[Разбор связанной реализации](symbols-0978.md#sym-977596)

<a id="sym-977602"></a>

## UE::Insights::TaskGraphProfiler::FTaskTrackEvent::GetEventName

Source/Developer/TraceInsights/Private/Insights/TaskGraphProfiler/ViewModels/TaskTrackEvent.h, строка 29 · prototype

```
FString UE::Insights::TaskGraphProfiler::FTaskTrackEvent::GetEventName() const
```

[Разбор связанной реализации](symbols-0978.md#sym-977597)

<a id="sym-977603"></a>

## UE::Insights::TaskGraphProfiler::FTaskTrackEvent::GetTaskEventType

Source/Developer/TraceInsights/Private/Insights/TaskGraphProfiler/ViewModels/TaskTrackEvent.h, строка 31 · function

```
ETaskEventType UE::Insights::TaskGraphProfiler::FTaskTrackEvent::GetTaskEventType() const
```

AST · строки 31–31

```
31 Возвращает TaskEventType
```

<a id="sym-977604"></a>

## UE::Insights::TaskGraphProfiler::FTaskTrackEvent::GetTaskId

Source/Developer/TraceInsights/Private/Insights/TaskGraphProfiler/ViewModels/TaskTrackEvent.h, строка 33 · function

```
TaskTrace::FId UE::Insights::TaskGraphProfiler::FTaskTrackEvent::GetTaskId() const
```

AST · строки 33–33

```
33 Возвращает TaskId
```

<a id="sym-977605"></a>

## UE::Insights::TaskGraphProfiler::FTaskTrackEvent::SetTaskId

Source/Developer/TraceInsights/Private/Insights/TaskGraphProfiler/ViewModels/TaskTrackEvent.h, строка 34 · function

```
void UE::Insights::TaskGraphProfiler::FTaskTrackEvent::SetTaskId(TaskTrace::FId InTaskId)
```

Выполняет присваивание TaskId из InTaskId. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 34–34

```
34 Записывает в TaskId значение InTaskId
```

<a id="sym-977606"></a>

## UE::Insights::TaskGraphProfiler::FTaskTableTreeViewCommands::FTaskTableTreeViewCommands

Source/Developer/TraceInsights/Private/Insights/TaskGraphProfiler/Widgets/STaskTableTreeView.cpp, строка 40 · function

```
UE::Insights::TaskGraphProfiler::FTaskTableTreeViewCommands::FTaskTableTreeViewCommands()
```

AST · строки 40–47

```
41 Инициализирует — : TCommands<FTaskTableTreeViewCommands>( TEXT("TaskTableTreeViewCommands"), NSLOCTEXT("Contexts", "TaskTableTreeViewCommands", "Insights - Task Table Tree View"), NAME_None, FInsightsStyle::GetStyleSetName())
46 Пустое тело функции.
```

<a id="sym-977607"></a>

## UE::Insights::TaskGraphProfiler::FTaskTableTreeViewCommands::~FTaskTableTreeViewCommands

Source/Developer/TraceInsights/Private/Insights/TaskGraphProfiler/Widgets/STaskTableTreeView.cpp, строка 49 · function

```
UE::Insights::TaskGraphProfiler::FTaskTableTreeViewCommands::~FTaskTableTreeViewCommands()
```

AST · строки 49–51

```
50 Пустое тело функции.
```

<a id="sym-977608"></a>

## UE::Insights::TaskGraphProfiler::FTaskTableTreeViewCommands::RegisterCommands

Source/Developer/TraceInsights/Private/Insights/TaskGraphProfiler/Widgets/STaskTableTreeView.cpp, строка 55 · function

```
UE_DISABLE_OPTIMIZATION_SHIP void UE::Insights::TaskGraphProfiler::FTaskTableTreeViewCommands::RegisterCommands()
```

AST · строки 55–68

```
57 Вызывает UI_COMMAND(Command_GoToTask, "Go To Task", "Pans and zooms to the task in the Timing View.", EUserInterfaceActionType::Button, FInputChord())
63 Вызывает UI_COMMAND(Command_OpenInIDE, "Open in IDE", "Opens the source location where the selected task was launched, in IDE.", EUserInterfaceActionType::Button, FInputChord())
```

<a id="sym-977609"></a>

## UE::Insights::TaskGraphProfiler::STaskTableTreeView::STaskTableTreeView

Source/Developer/TraceInsights/Private/Insights/TaskGraphProfiler/Widgets/STaskTableTreeView.cpp, строка 77 · function

```
UE::Insights::TaskGraphProfiler::STaskTableTreeView::STaskTableTreeView()
```

Выполняет присваивание bRunInAsyncMode из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 77–80

```
79 Записывает в bRunInAsyncMode значение true
```

<a id="sym-977610"></a>

## UE::Insights::TaskGraphProfiler::STaskTableTreeView::~STaskTableTreeView

Source/Developer/TraceInsights/Private/Insights/TaskGraphProfiler/Widgets/STaskTableTreeView.cpp, строка 84 · function

```
UE::Insights::TaskGraphProfiler::STaskTableTreeView::~STaskTableTreeView()
```

AST · строки 84–86

```
85 Пустое тело функции.
```

<a id="sym-977611"></a>

## UE::Insights::TaskGraphProfiler::STaskTableTreeView::Construct

Source/Developer/TraceInsights/Private/Insights/TaskGraphProfiler/Widgets/STaskTableTreeView.cpp, строка 90 · function

```
void UE::Insights::TaskGraphProfiler::STaskTableTreeView::Construct(const FArguments & InArgs,TSharedPtr<FTaskTable> InTablePtr)
```

AST · строки 90–98

```
92 Вызывает ConstructWidget(InTablePtr)
94 Вызывает AddCommmands()
97 Вызывает TimestampOptions_OnSelectionChanged(SelectedTimestampOption)
```

<a id="sym-977612"></a>

## UE::Insights::TaskGraphProfiler::STaskTableTreeView::ExtendMenu

Source/Developer/TraceInsights/Private/Insights/TaskGraphProfiler/Widgets/STaskTableTreeView.cpp, строка 102 · function

```
void UE::Insights::TaskGraphProfiler::STaskTableTreeView::ExtendMenu(FMenuBuilder & MenuBuilder)
```

AST · строки 102–168

```
104 Вызывает MenuBuilder.BeginSection("Task", LOCTEXT("ContextMenu_Section_Task", "Task"))
107 Вызывает MenuBuilder.AddMenuEntry( FTaskTableTreeViewCommands::Get().Command_GoToTask, NAME_None, TAttribute<FText>(), TAttribute<FText>(), FSlateIcon(FInsightsStyle::GetStyleSetName(), "Icons.GoToTask"))
116 Объявляет — FString File;
117 Объявляет — uint32 Line = 0;
118 Объявляет — bool bIsValidSource = GetSourceFileAndLineForSelectedTask(File, Line);
119 Объявляет — FString UsablePath;
120 Объявляет — const bool bPathExists = FInsightsManager::Get()->GetSourceFilePathHelper().GetUsableFilePath(File, UsablePath);
122 Объявляет — ISourceCodeAccessModule& SourceCodeAccessModule = FModuleManager::LoadModuleChecked<ISourceCodeAccessModule>("SourceCodeAccess");
123 Объявляет — ISourceCodeAccessor& SourceCodeAccessor = SourceCodeAccessModule.GetAccessor();
125 Объявляет — FText ItemLabel;
126 Объявляет — FText ItemToolTip;
128 Если (SourceCodeAccessor.CanAccessSourceCode())
130   Записывает в ItemLabel значение FText::Format(LOCTEXT("ContextMenu_OpenSource", "Open Source in {0}"), SourceCodeAccessor.GetNameText())
131   Если (bIsValidSource)
133     Записывает в ItemToolTip значение FText::Format(LOCTEXT("ContextMenu_OpenSource_Desc1", "Opens the source location where the selected task was launched, in {0}.\n{1} ({2})"), SourceCodeAccessor.GetNameText(), FText::FromString(UsablePath), FText::AsNumber(Line, &FNumberFormattingOptions::DefaultNoGrouping()))
138   Иначе
140     Записывает в ItemToolTip значение FText::Format(LOCTEXT("ContextMenu_OpenSource_Desc2", "Opens the source location where the selected task was launched, in {0}."), SourceCodeAccessor.GetNameText())
144 Иначе
146   Записывает в ItemLabel значение LOCTEXT("ContextMenu_OpenSourceNA", "Open Source")
147   Если (bIsValidSource)
149     Записывает в ItemToolTip значение FText::Format(LOCTEXT("ContextMenu_OpenSourceNA_Desc1", "{0} ({1})\nSource Code Accessor is not available."), FText::FromString(UsablePath), FText::AsNumber(Line, &FNumberFormattingOptions::DefaultNoGrouping()))
153   Иначе
155     Записывает в ItemToolTip значение LOCTEXT("ContextMenu_OpenSourceNA_Desc2", "Source Code Accessor is not available.")
159 Вызывает MenuBuilder.AddMenuEntry( FTaskTableTreeViewCommands::Get().Command_OpenInIDE, NAME_None, ItemLabel, ItemToolTip, FSlateIcon(SourceCodeAccessor.GetStyleSet(), SourceCodeAccessor.GetOpenIconName()))
167 Вызывает MenuBuilder.EndSection()
```

<a id="sym-977613"></a>

## UE::Insights::TaskGraphProfiler::STaskTableTreeView::AddCommmands

Source/Developer/TraceInsights/Private/Insights/TaskGraphProfiler/Widgets/STaskTableTreeView.cpp, строка 172 · function

```
void UE::Insights::TaskGraphProfiler::STaskTableTreeView::AddCommmands()
```

AST · строки 172–178

```
174 Вызывает FTaskTableTreeViewCommands::Register()
176 Вызывает CommandList->MapAction(FTaskTableTreeViewCommands::Get().Command_GoToTask, FExecuteAction::CreateSP(this, &STaskTableTreeView::ContextMenu_GoToTask_Execute), FCanExecuteAction::CreateSP(this, &STaskTableTreeView::ContextMenu_GoToTask_CanExecute))
177 Вызывает CommandList->MapAction(FTaskTableTreeViewCommands::Get().Command_OpenInIDE, FExecuteAction::CreateSP(this, &STaskTableTreeView::ContextMenu_OpenInIDE_Execute), FCanExecuteAction::CreateSP(this, &STaskTableTreeView::ContextMenu_OpenInIDE_CanExecute))
```

<a id="sym-977614"></a>

## UE::Insights::TaskGraphProfiler::STaskTableTreeView::Reset

Source/Developer/TraceInsights/Private/Insights/TaskGraphProfiler/Widgets/STaskTableTreeView.cpp, строка 182 · function

```
void UE::Insights::TaskGraphProfiler::STaskTableTreeView::Reset()
```

Передаёт управление STableTreeView::Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 182–185

```
184 Вызывает STableTreeView::Reset()
```

<a id="sym-977615"></a>

## UE::Insights::TaskGraphProfiler::STaskTableTreeView::Tick

Source/Developer/TraceInsights/Private/Insights/TaskGraphProfiler/Widgets/STaskTableTreeView.cpp, строка 189 · function

```
void UE::Insights::TaskGraphProfiler::STaskTableTreeView::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 189–197

```
191 Вызывает STableTreeView::Tick(AllottedGeometry, InCurrentTime, InDeltaTime)
193 Если (!bIsUpdateRunning)
195   Вызывает RebuildTree(false)
```

<a id="sym-977616"></a>

## UE::Insights::TaskGraphProfiler::STaskTableTreeView::RebuildTree

Source/Developer/TraceInsights/Private/Insights/TaskGraphProfiler/Widgets/STaskTableTreeView.cpp, строка 201 · function

```
void UE::Insights::TaskGraphProfiler::STaskTableTreeView::RebuildTree(bool bResync)
```

AST · строки 201–248

```
203 Объявляет — using namespace UE::Insights::TimingProfiler;
205 Объявляет — double NewQueryStartTime = FTimingProfilerManager::Get()->GetSelectionStartTime();
206 Объявляет — double NewQueryEndTime = FTimingProfilerManager::Get()->GetSelectionEndTime();
208 Если (NewQueryStartTime >= NewQueryEndTime)
210   Завершает вызов без значения
213 Если (bResync || NewQueryStartTime != QueryStartTime || NewQueryEndTime != QueryEndTime)
215   Вызывает StopAllTableDataTasks()
217   Записывает в QueryStartTime значение NewQueryStartTime
218   Записывает в QueryEndTime значение NewQueryEndTime
219   Объявляет — TSharedPtr<FTaskTable> TaskTable = GetTaskTable();
220   Объявляет — TArray<FTaskEntry>& Tasks = TaskTable->GetTaskEntries();
221   Вызывает Tasks.Empty()
222   Вызывает TableRowNodes.Empty()
224   Если (QueryStartTime < QueryEndTime && Session.IsValid())
226     Объявляет — const TraceServices::ITasksProvider* TasksProvider = TraceServices::ReadTasksProvider(*Session.Get());
227     Если (TasksProvider)
229       Объявляет — TraceServices::FAnalysisSessionReadScope SessionReadScope(*Session.Get());
231       Объявляет — TArray<FTableTreeNodePtr>* Nodes = &TableRowNodes;
232       Вызывает TasksProvider->EnumerateTasks(QueryStartTime, QueryEndTime, SelectedTasksSelectionOption, [&Tasks, &TaskTable, Nodes] (const TraceServices::FTaskInfo& TaskInfo) { Tasks.Emplace(TaskInfo); int32 Index = Tasks.Num() - 1; FTaskNodePtr NodePtr = MakeShared<FTaskNode>(TaskTable, Index); Nodes->Add(NodePtr); return TraceServices::ETaskEnumerationResult::Continue; })
245   Вызывает UpdateTree()
246   Вызывает TreeView->RebuildList()
```

<a id="sym-977617"></a>

## UE::Insights::TaskGraphProfiler::STaskTableTreeView::RebuildTree::__anon00143d2a0102

Source/Developer/TraceInsights/Private/Insights/TaskGraphProfiler/Widgets/STaskTableTreeView.cpp, строка 235 · function

```
UE::Insights::TaskGraphProfiler::STaskTableTreeView::RebuildTree::__anon00143d2a0102(const TraceServices::FTaskInfo& TaskInfo)
```

Лямбда AST · строки 235–241

```
233 Захват лямбды — [&Tasks, &TaskTable, Nodes]
236 Вызывает Tasks.Emplace(TaskInfo)
237 Объявляет — int32 Index = Tasks.Num() - 1;
238 Объявляет — FTaskNodePtr NodePtr = MakeShared<FTaskNode>(TaskTable, Index);
239 Вызывает Nodes->Add(NodePtr)
240 Возвращает TraceServices::ETaskEnumerationResult::Continue
```

<a id="sym-977618"></a>

## UE::Insights::TaskGraphProfiler::STaskTableTreeView::IsRunning

Source/Developer/TraceInsights/Private/Insights/TaskGraphProfiler/Widgets/STaskTableTreeView.cpp, строка 252 · function

```
bool UE::Insights::TaskGraphProfiler::STaskTableTreeView::IsRunning() const
```

Возвращает результат STableTreeView::IsRunning без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 252–255

```
254 Возвращает STableTreeView::IsRunning()
```

<a id="sym-977619"></a>

## UE::Insights::TaskGraphProfiler::STaskTableTreeView::GetAllOperationsDuration

Source/Developer/TraceInsights/Private/Insights/TaskGraphProfiler/Widgets/STaskTableTreeView.cpp, строка 259 · function

```
double UE::Insights::TaskGraphProfiler::STaskTableTreeView::GetAllOperationsDuration()
```

Возвращает результат STableTreeView::GetAllOperationsDuration без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 259–262

```
261 Возвращает STableTreeView::GetAllOperationsDuration()
```

<a id="sym-977620"></a>

## UE::Insights::TaskGraphProfiler::STaskTableTreeView::GetCurrentOperationName

Source/Developer/TraceInsights/Private/Insights/TaskGraphProfiler/Widgets/STaskTableTreeView.cpp, строка 266 · function

```
FText UE::Insights::TaskGraphProfiler::STaskTableTreeView::GetCurrentOperationName() const
```

Возвращает результат STableTreeView::GetCurrentOperationName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 266–269

```
268 Возвращает STableTreeView::GetCurrentOperationName()
```

<a id="sym-977621"></a>

## UE::Insights::TaskGraphProfiler::STaskTableTreeView::ConstructHeaderArea

Source/Developer/TraceInsights/Private/Insights/TaskGraphProfiler/Widgets/STaskTableTreeView.cpp, строка 274 · function

```
BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION void UE::Insights::TaskGraphProfiler::STaskTableTreeView::ConstructHeaderArea(TSharedRef<SVerticalBox> InWidgetContent)
```

AST · строки 274–387

```
276 Операция — InWidgetContent->AddSlot() .VAlign(VAlign_Center) .AutoHeight() .Padding(2.0f) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .FillWidth(1.0f) .VAlign(VAlign_Center) [ ConstructSearchBox() ] + SHorizontalBox::Slot() .AutoWidth() .Padding(4.0f, 0.0f, 0.0f, 0.0f) .VAlign(VAlign_Center) [ ConstructFilterConfiguratorButton() ] ]
299 Операция — InWidgetContent->AddSlot() .VAlign(VAlign_Center) .AutoHeight() .Padding(2.0f) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Left) .Padding(0.0f, 0.0f, 4.0f, 0.0f) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(LOCTEXT("Tasks", "Tasks")) ] + SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Left) .Padding(4.0f, 0.0f, 10.0f, 0.0f) [ SNew(SBox) .MinDesiredWidth(160.0f) [ SNew(SComboBox<TSharedPtr<TraceServices::ETaskEnumerationOption>>) .OptionsSource(GetAvailableTasksSelectionOptions()) .OnSelectionChanged(this, &STaskTableTreeView::TasksSelectionOptions_OnSelectionChanged) .OnGenerateWidget(this, &STaskTableTreeView::TasksSelectionOptions_OnGenerateWidget) .IsEnabled(this, &STaskTableTreeView::TasksSelectionOptions_IsEnabled) [ SNew(STextBlock) .Text(this, &STaskTableTreeView::TasksSelectionOptions_GetSelectionText) ] ] ] + SHorizontalBox::Slot() .FillWidth(1.0f) .Padding(0.0f, 0.0f, 4.0f, 0.0f) .VAlign(VAlign_Center) .HAlign(HAlign_Right) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .Padding(0.0f, 0.0f, 4.0f, 0.0f) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(LOCTEXT("Timestamps", "Timestamps")) ] + SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Right) .Padding(4.0f, 0.0f, 0.0f, 0.0f) [ SNew(SBox) .MinDesiredWidth(160.0f) [ SNew(SComboBox<TSharedPtr<ETimestampOptions>>) .OptionsSource(GetAvailableTimestampOptions()) .OnSelectionChanged(this, &STaskTableTreeView::TimestampOptions_OnSelectionChanged) .OnGenerateWidget(this, &STaskTableTreeView::TimestampOptions_OnGenerateWidget) .IsEnabled(this, &STaskTableTreeView::TimestampOptions_IsEnabled) [ SNew(STextBlock) .Text(this, &STaskTableTreeView::TimestampOptions_GetSelectionText) ] ] ] ] ]
373 Операция — InWidgetContent->AddSlot() .VAlign(VAlign_Center) .AutoHeight() .Padding(2.0f) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .FillWidth(1.0f) .VAlign(VAlign_Center) [ ConstructHierarchyBreadcrumbTrail() ] ]
```

<a id="sym-977622"></a>

## UE::Insights::TaskGraphProfiler::STaskTableTreeView::ConstructFooter

Source/Developer/TraceInsights/Private/Insights/TaskGraphProfiler/Widgets/STaskTableTreeView.cpp, строка 391 · function

```
TSharedPtr<SWidget> UE::Insights::TaskGraphProfiler::STaskTableTreeView::ConstructFooter()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 391–394

```
393 Возвращает nullptr
```

<a id="sym-977623"></a>

## UE::Insights::TaskGraphProfiler::STaskTableTreeView::TimestampOptions_OnGenerateWidget

Source/Developer/TraceInsights/Private/Insights/TaskGraphProfiler/Widgets/STaskTableTreeView.cpp, строка 398 · function

```
TSharedRef<SWidget> UE::Insights::TaskGraphProfiler::STaskTableTreeView::TimestampOptions_OnGenerateWidget(TSharedPtr<ETimestampOptions> InOption)
```

AST · строки 398–432

```
400 Объявляет — auto GetTooltipText = [](ETimestampOptions InOption) { switch (InOption) { case ETimestampOptions::Absolute: { return LOCTEXT("AbsoluteValueTooltip", "The timestamps for all columns will show absolute values."); } case ETimestampOptions::RelativeToPrevious: { return LOCTEXT("RelativeToPreviousTooltip", "The timestamps for all columns will show values relative to the previous stage. Ex: Scheduled will be relative to Launched."); } case ETimestampOptions::RelativeToCreated: { return LOCTEXT("RelativeToCreatedTooltip", "The timestamps for all columns will show values relative to the created time."); } } return FText(); };
421 Объявляет — TSharedRef<SHorizontalBox> Widget = SNew(SHorizontalBox);
422 Операция — Widget->AddSlot() .AutoWidth() [ SNew(STextBlock) .Text(TimestampOptions_GetText(*InOption)) .ToolTipText(GetTooltipText(*InOption)) .Margin(2.0f) ]
431 Возвращает Widget
```

<a id="sym-977624"></a>

## UE::Insights::TaskGraphProfiler::STaskTableTreeView::TimestampOptions_OnGenerateWidget::__anon00143d2a0202

Source/Developer/TraceInsights/Private/Insights/TaskGraphProfiler/Widgets/STaskTableTreeView.cpp, строка 401 · function

```
UE::Insights::TaskGraphProfiler::STaskTableTreeView::TimestampOptions_OnGenerateWidget::__anon00143d2a0202(ETimestampOptions InOption)
```

Лямбда AST · строки 401–419

```
400 Захват лямбды — []
402 Выбор ветви — switch (InOption)
404   Ветка ETimestampOptions::Absolute
406     Возвращает LOCTEXT("AbsoluteValueTooltip", "The timestamps for all columns will show absolute values.")
408   Ветка ETimestampOptions::RelativeToPrevious
410     Возвращает LOCTEXT("RelativeToPreviousTooltip", "The timestamps for all columns will show values relative to the previous stage. Ex: Scheduled will be relative to Launched.")
412   Ветка ETimestampOptions::RelativeToCreated
414     Возвращает LOCTEXT("RelativeToCreatedTooltip", "The timestamps for all columns will show values relative to the created time.")
418 Возвращает FText()
```

<a id="sym-977625"></a>

## UE::Insights::TaskGraphProfiler::STaskTableTreeView::TasksSelectionOptions_OnGenerateWidget

Source/Developer/TraceInsights/Private/Insights/TaskGraphProfiler/Widgets/STaskTableTreeView.cpp, строка 436 · function

```
TSharedRef<SWidget> UE::Insights::TaskGraphProfiler::STaskTableTreeView::TasksSelectionOptions_OnGenerateWidget(TSharedPtr<TraceServices::ETaskEnumerationOption> InOption)
```

AST · строки 436–492

```
438 Объявляет — using namespace TraceServices;
440 Объявляет — auto GetTooltipText = [](ETaskEnumerationOption InOption) { switch (InOption) { case ETaskEnumerationOption::Alive: { return LOCTEXT("AliveTooltip", "Tasks that were created before the selection and destroyed after."); } case ETaskEnumerationOption::Launched: { return LOCTEXT("LaunchedTooltip", "Tasks that were launched during the selection."); } case ETaskEnumerationOption::Active: { return LOCTEXT("ActiveTooltip", "Tasks that were active (being executed) at any moment of the selection."); } case ETaskEnumerationOption::WaitingForPrerequisites: { return LOCTEXT("WaitingForPrerequisitesTooltip", "Tasks that are blocked by prerequisites for the entire duration of the selection."); } case ETaskEnumerationOption::Queued: { return LOCTEXT("QueuedTooltip", "Tasks that for the entire duration of the selection are waiting in the scheduler queue."); } case ETaskEnumerationOption::Executing: { return LOCTEXT("ExecutingTooltip", "Tasks that for the entire duration of the selection have been executed."); } case ETaskEnumerationOption::WaitingForNested: { return LOCTEXT("WaitingForNestedTooltip", "Tasks that for the entire duration of the selection have been waiting for nested tasks."); } case ETaskEnumerationOption::Completed: { return LOCTEXT("CompletedTooltip", "Tasks that for the entire duration of the selection have been already completed but not destroyed."); } } return FText(); };
481 Объявляет — TSharedRef<SHorizontalBox> Widget = SNew(SHorizontalBox);
482 Операция — Widget->AddSlot() .AutoWidth() [ SNew(STextBlock) .Text(TasksSelectionOptions_GetText(*InOption)) .ToolTipText(GetTooltipText(*InOption)) .Margin(2.0f) ]
491 Возвращает Widget
```

<a id="sym-977626"></a>

## UE::Insights::TaskGraphProfiler::STaskTableTreeView::TasksSelectionOptions_OnGenerateWidget::__anon00143d2a0302

Source/Developer/TraceInsights/Private/Insights/TaskGraphProfiler/Widgets/STaskTableTreeView.cpp, строка 441 · function

```
UE::Insights::TaskGraphProfiler::STaskTableTreeView::TasksSelectionOptions_OnGenerateWidget::__anon00143d2a0302(ETaskEnumerationOption InOption)
```

Лямбда AST · строки 441–479

```
440 Захват лямбды — []
442 Выбор ветви — switch (InOption)
444   Ветка ETaskEnumerationOption::Alive
446     Возвращает LOCTEXT("AliveTooltip", "Tasks that were created before the selection and destroyed after.")
448   Ветка ETaskEnumerationOption::Launched
450     Возвращает LOCTEXT("LaunchedTooltip", "Tasks that were launched during the selection.")
452   Ветка ETaskEnumerationOption::Active
454     Возвращает LOCTEXT("ActiveTooltip", "Tasks that were active (being executed) at any moment of the selection.")
456   Ветка ETaskEnumerationOption::WaitingForPrerequisites
458     Возвращает LOCTEXT("WaitingForPrerequisitesTooltip", "Tasks that are blocked by prerequisites for the entire duration of the selection.")
460   Ветка ETaskEnumerationOption::Queued
462     Возвращает LOCTEXT("QueuedTooltip", "Tasks that for the entire duration of the selection are waiting in the scheduler queue.")
464   Ветка ETaskEnumerationOption::Executing
466     Возвращает LOCTEXT("ExecutingTooltip", "Tasks that for the entire duration of the selection have been executed.")
468   Ветка ETaskEnumerationOption::WaitingForNested
470     Возвращает LOCTEXT("WaitingForNestedTooltip", "Tasks that for the entire duration of the selection have been waiting for nested tasks.")
472   Ветка ETaskEnumerationOption::Completed
474     Возвращает LOCTEXT("CompletedTooltip", "Tasks that for the entire duration of the selection have been already completed but not destroyed.")
478 Возвращает FText()
```

<a id="sym-977627"></a>

## UE::Insights::TaskGraphProfiler::STaskTableTreeView::InternalCreateGroupings

Source/Developer/TraceInsights/Private/Insights/TaskGraphProfiler/Widgets/STaskTableTreeView.cpp, строка 497 · function

```
END_SLATE_FUNCTION_BUILD_OPTIMIZATION void UE::Insights::TaskGraphProfiler::STaskTableTreeView::InternalCreateGroupings()
```

Передаёт управление STableTreeView::InternalCreateGroupings без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 497–500

```
499 Вызывает STableTreeView::InternalCreateGroupings()
```

<a id="sym-977628"></a>

## UE::Insights::TaskGraphProfiler::STaskTableTreeView::GetAvailableTimestampOptions

Source/Developer/TraceInsights/Private/Insights/TaskGraphProfiler/Widgets/STaskTableTreeView.cpp, строка 504 · function

```
const TArray<TSharedPtr<STaskTableTreeView::ETimestampOptions>> * UE::Insights::TaskGraphProfiler::STaskTableTreeView::GetAvailableTimestampOptions()
```

AST · строки 504–514

```
506 Если (AvailableTimestampOptions.Num() == 0)
508   Вызывает AvailableTimestampOptions.Add(MakeShared<ETimestampOptions>(ETimestampOptions::Absolute))
509   Вызывает AvailableTimestampOptions.Add(MakeShared<ETimestampOptions>(ETimestampOptions::RelativeToPrevious))
510   Вызывает AvailableTimestampOptions.Add(MakeShared<ETimestampOptions>(ETimestampOptions::RelativeToCreated))
513 Возвращает &AvailableTimestampOptions
```

<a id="sym-977629"></a>

## UE::Insights::TaskGraphProfiler::STaskTableTreeView::GetAvailableTasksSelectionOptions

Source/Developer/TraceInsights/Private/Insights/TaskGraphProfiler/Widgets/STaskTableTreeView.cpp, строка 518 · function

```
const TArray<TSharedPtr<TraceServices::ETaskEnumerationOption>> * UE::Insights::TaskGraphProfiler::STaskTableTreeView::GetAvailableTasksSelectionOptions()
```

AST · строки 518–534

```
520 Если (AvailableTasksSelectionOptions.Num() == 0)
522   Объявляет — using namespace TraceServices;
523   Вызывает AvailableTasksSelectionOptions.Add(MakeShared<ETaskEnumerationOption>(ETaskEnumerationOption::Alive))
524   Вызывает AvailableTasksSelectionOptions.Add(MakeShared<ETaskEnumerationOption>(ETaskEnumerationOption::Launched))
525   Вызывает AvailableTasksSelectionOptions.Add(MakeShared<ETaskEnumerationOption>(ETaskEnumerationOption::Active))
526   Вызывает AvailableTasksSelectionOptions.Add(MakeShared<ETaskEnumerationOption>(ETaskEnumerationOption::WaitingForPrerequisites))
527   Вызывает AvailableTasksSelectionOptions.Add(MakeShared<ETaskEnumerationOption>(ETaskEnumerationOption::Queued))
528   Вызывает AvailableTasksSelectionOptions.Add(MakeShared<ETaskEnumerationOption>(ETaskEnumerationOption::Executing))
529   Вызывает AvailableTasksSelectionOptions.Add(MakeShared<ETaskEnumerationOption>(ETaskEnumerationOption::WaitingForNested))
530   Вызывает AvailableTasksSelectionOptions.Add(MakeShared<ETaskEnumerationOption>(ETaskEnumerationOption::Completed))
533 Возвращает &AvailableTasksSelectionOptions
```

<a id="sym-977630"></a>

## UE::Insights::TaskGraphProfiler::STaskTableTreeView::TimestampOptions_OnSelectionChanged

Source/Developer/TraceInsights/Private/Insights/TaskGraphProfiler/Widgets/STaskTableTreeView.cpp, строка 538 · function

```
void UE::Insights::TaskGraphProfiler::STaskTableTreeView::TimestampOptions_OnSelectionChanged(TSharedPtr<ETimestampOptions> InOption,ESelectInfo::Type SelectInfo)
```

Передаёт управление TimestampOptions_OnSelectionChanged с аргументами *InOption. Сам вызов записан как отдельная инструкция.

AST · строки 538–541

```
540 Вызывает TimestampOptions_OnSelectionChanged(*InOption)
```

<a id="sym-977631"></a>

## UE::Insights::TaskGraphProfiler::STaskTableTreeView::TimestampOptions_OnSelectionChanged

Source/Developer/TraceInsights/Private/Insights/TaskGraphProfiler/Widgets/STaskTableTreeView.cpp, строка 545 · function

```
void UE::Insights::TaskGraphProfiler::STaskTableTreeView::TimestampOptions_OnSelectionChanged(ETimestampOptions InOption)
```

AST · строки 545–569

```
547 Записывает в SelectedTimestampOption значение InOption
549 Выбор ветви — switch (SelectedTimestampOption)
551   Ветка ETimestampOptions::Absolute
553     Вызывает GetTaskTable()->SwitchToAbsoluteTimestamps()
554     Выходит из ближайшего цикла или switch — break;
556   Ветка ETimestampOptions::RelativeToPrevious
558     Вызывает GetTaskTable()->SwitchToRelativeToPreviousTimestamps()
559     Выходит из ближайшего цикла или switch — break;
561   Ветка ETimestampOptions::RelativeToCreated
563     Вызывает GetTaskTable()->SwitchToRelativeToCreatedTimestamps()
564     Выходит из ближайшего цикла или switch — break;
568 Вызывает UpdateTree()
```

<a id="sym-977632"></a>

## UE::Insights::TaskGraphProfiler::STaskTableTreeView::TasksSelectionOptions_OnSelectionChanged

Source/Developer/TraceInsights/Private/Insights/TaskGraphProfiler/Widgets/STaskTableTreeView.cpp, строка 573 · function

```
void UE::Insights::TaskGraphProfiler::STaskTableTreeView::TasksSelectionOptions_OnSelectionChanged(TSharedPtr<TraceServices::ETaskEnumerationOption> InOption,ESelectInfo::Type SelectInfo)
```

Передаёт управление TasksSelectionOptions_OnSelectionChanged с аргументами *InOption. Сам вызов записан как отдельная инструкция.

AST · строки 573–576

```
575 Вызывает TasksSelectionOptions_OnSelectionChanged(*InOption)
```

<a id="sym-977633"></a>

## UE::Insights::TaskGraphProfiler::STaskTableTreeView::TasksSelectionOptions_OnSelectionChanged

Source/Developer/TraceInsights/Private/Insights/TaskGraphProfiler/Widgets/STaskTableTreeView.cpp, строка 580 · function

```
void UE::Insights::TaskGraphProfiler::STaskTableTreeView::TasksSelectionOptions_OnSelectionChanged(TraceServices::ETaskEnumerationOption InOption)
```

AST · строки 580–584

```
582 Записывает в SelectedTasksSelectionOption значение InOption
583 Вызывает RebuildTree(true)
```

<a id="sym-977634"></a>

## UE::Insights::TaskGraphProfiler::STaskTableTreeView::TimestampOptions_GetSelectionText

Source/Developer/TraceInsights/Private/Insights/TaskGraphProfiler/Widgets/STaskTableTreeView.cpp, строка 588 · function

```
FText UE::Insights::TaskGraphProfiler::STaskTableTreeView::TimestampOptions_GetSelectionText() const
```

Возвращает результат TimestampOptions_GetText с аргументами SelectedTimestampOption. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 588–591

```
590 Возвращает TimestampOptions_GetText(SelectedTimestampOption)
```

<a id="sym-977635"></a>

## UE::Insights::TaskGraphProfiler::STaskTableTreeView::TimestampOptions_GetText

Source/Developer/TraceInsights/Private/Insights/TaskGraphProfiler/Widgets/STaskTableTreeView.cpp, строка 595 · function

```
FText UE::Insights::TaskGraphProfiler::STaskTableTreeView::TimestampOptions_GetText(ETimestampOptions InOption) const
```

AST · строки 595–614

```
597 Выбор ветви — switch (InOption)
599   Ветка ETimestampOptions::Absolute
601     Возвращает LOCTEXT("Absolute", "Absolute")
603   Ветка ETimestampOptions::RelativeToPrevious
605     Возвращает LOCTEXT("RelativeToPrevious", "Relative To Previous")
607   Ветка ETimestampOptions::RelativeToCreated
609     Возвращает LOCTEXT("RelativeToCreated", "Relative To Created")
613 Возвращает FText()
```

<a id="sym-977636"></a>

## UE::Insights::TaskGraphProfiler::STaskTableTreeView::TasksSelectionOptions_GetSelectionText

Source/Developer/TraceInsights/Private/Insights/TaskGraphProfiler/Widgets/STaskTableTreeView.cpp, строка 618 · function

```
FText UE::Insights::TaskGraphProfiler::STaskTableTreeView::TasksSelectionOptions_GetSelectionText() const
```

Возвращает результат TasksSelectionOptions_GetText с аргументами SelectedTasksSelectionOption. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 618–621

```
620 Возвращает TasksSelectionOptions_GetText(SelectedTasksSelectionOption)
```

<a id="sym-977637"></a>

## UE::Insights::TaskGraphProfiler::STaskTableTreeView::TasksSelectionOptions_GetText

Source/Developer/TraceInsights/Private/Insights/TaskGraphProfiler/Widgets/STaskTableTreeView.cpp, строка 625 · function

```
FText UE::Insights::TaskGraphProfiler::STaskTableTreeView::TasksSelectionOptions_GetText(TraceServices::ETaskEnumerationOption InOption) const
```

AST · строки 625–666

```
627 Объявляет — using namespace TraceServices;
629 Выбор ветви — switch (InOption)
631   Ветка ETaskEnumerationOption::Alive
633     Возвращает LOCTEXT("Alive", "Alive")
635   Ветка ETaskEnumerationOption::Launched
637     Возвращает LOCTEXT("Launched", "Launched")
639   Ветка ETaskEnumerationOption::Active
641     Возвращает LOCTEXT("Active", "Active")
643   Ветка ETaskEnumerationOption::WaitingForPrerequisites
645     Возвращает LOCTEXT("WaitingForPrerequisites", "Waiting for prerequisites")
647   Ветка ETaskEnumerationOption::Queued
649     Возвращает LOCTEXT("Queued", "Queued")
651   Ветка ETaskEnumerationOption::Executing
653     Возвращает LOCTEXT("Executing", "Executing")
655   Ветка ETaskEnumerationOption::WaitingForNested
657     Возвращает LOCTEXT("WaitingForNested", "Waiting for nested")
659   Ветка ETaskEnumerationOption::Completed
661     Возвращает LOCTEXT("Completed", "Completed")
665 Возвращает FText()
```

<a id="sym-977638"></a>

## UE::Insights::TaskGraphProfiler::STaskTableTreeView::TimestampOptions_IsEnabled

Source/Developer/TraceInsights/Private/Insights/TaskGraphProfiler/Widgets/STaskTableTreeView.cpp, строка 670 · function

```
bool UE::Insights::TaskGraphProfiler::STaskTableTreeView::TimestampOptions_IsEnabled() const
```

Возвращает результат применения оператора ! к bIsUpdateRunning.

AST · строки 670–673

```
672 Возвращает !bIsUpdateRunning
```

<a id="sym-977639"></a>

## UE::Insights::TaskGraphProfiler::STaskTableTreeView::TasksSelectionOptions_IsEnabled

Source/Developer/TraceInsights/Private/Insights/TaskGraphProfiler/Widgets/STaskTableTreeView.cpp, строка 677 · function

```
bool UE::Insights::TaskGraphProfiler::STaskTableTreeView::TasksSelectionOptions_IsEnabled() const
```

Возвращает результат применения оператора ! к bIsUpdateRunning.

AST · строки 677–680

```
679 Возвращает !bIsUpdateRunning
```

<a id="sym-977640"></a>

## UE::Insights::TaskGraphProfiler::STaskTableTreeView::ContextMenu_GoToTask_CanExecute

Source/Developer/TraceInsights/Private/Insights/TaskGraphProfiler/Widgets/STaskTableTreeView.cpp, строка 684 · function

```
bool UE::Insights::TaskGraphProfiler::STaskTableTreeView::ContextMenu_GoToTask_CanExecute() const
```

AST · строки 684–702

```
686 Объявляет — TArray<FTableTreeNodePtr> SelectedItems;
687 Вызывает TreeView->GetSelectedItems(SelectedItems)
689 Если (SelectedItems.Num() != 1)
691   Возвращает false
694 Объявляет — FTaskNodePtr SelectedTask = StaticCastSharedPtr<FTaskNode>(SelectedItems[0]);
696 Если (!SelectedTask.IsValid() || SelectedTask->IsGroup())
698   Возвращает false
701 Возвращает true
```

<a id="sym-977641"></a>

## UE::Insights::TaskGraphProfiler::STaskTableTreeView::ContextMenu_GoToTask_Execute

Source/Developer/TraceInsights/Private/Insights/TaskGraphProfiler/Widgets/STaskTableTreeView.cpp, строка 706 · function

```
void UE::Insights::TaskGraphProfiler::STaskTableTreeView::ContextMenu_GoToTask_Execute()
```

AST · строки 706–769

```
708 Объявляет — TArray<FTableTreeNodePtr> SelectedItems;
709 Вызывает TreeView->GetSelectedItems(SelectedItems)
711 Если (SelectedItems.Num() != 1)
713   Завершает вызов без значения
716 Объявляет — FTaskNodePtr SelectedTask = StaticCastSharedPtr<FTaskNode>(SelectedItems[0]);
717 Объявляет — const FTaskEntry* TaskEntry = SelectedTask.IsValid() ? SelectedTask->GetTask() : nullptr;
719 Если (TaskEntry == nullptr)
721   Завершает вызов без значения
724 Объявляет — using namespace UE::Insights::TimingProfiler;
726 Объявляет — TSharedPtr<STimingProfilerWindow> TimingWindow = FTimingProfilerManager::Get()->GetProfilerWindow();
727 Если (!TimingWindow.IsValid())
729   Завершает вызов без значения
732 Объявляет — TSharedPtr<STimingView> TimingView = TimingWindow->GetTimingView();
733 Если (!TimingView.IsValid())
735   Завершает вызов без значения
738 Объявляет — double CreatedTimestamp = TaskEntry->GetCreatedTimestamp();
739 Если (CreatedTimestamp == TraceServices::FTaskInfo::InvalidTimestamp)
741   Записывает в CreatedTimestamp значение TimingView->GetViewport().GetMinValidTime()
743 Объявляет — double FinishedTimestamp = TaskEntry->GetFinishedTimestamp();
744 Если (FinishedTimestamp == TraceServices::FTaskInfo::InvalidTimestamp)
746   Записывает в FinishedTimestamp значение TimingView->GetViewport().GetMaxValidTime()
748 Объявляет — const double Duration = FinishedTimestamp - CreatedTimestamp;
749 Вызывает TimingView->ZoomOnTimeInterval(CreatedTimestamp - Duration * 0.15, Duration * 1.30)
751 Если (TSharedPtr<FTaskTimingSharedState> TaskSharedState = FTaskGraphProfilerManager::Get()->GetTaskTimingSharedState())
753   Если (FTaskGraphProfilerManager::Get()->GetShowAnyRelations())
755     Вызывает TaskSharedState->SetTaskId(TaskEntry->GetId())
759 Если (TSharedPtr<FThreadTimingSharedState> ThreadTimingState = TimingView->GetThreadTimingSharedState())
761   Если (TSharedPtr<FCpuTimingTrack> Track = ThreadTimingState->GetCpuTrack(TaskEntry->GetStartedThreadId()))
763     Вызывает TimingView->SelectTimingTrack(nullptr, false)
764     Вызывает TimingView->SelectTimingTrack(Track, true)
768 Вызывает FTaskGraphProfilerManager::Get()->ShowTaskRelations(TaskEntry->GetId())
```

<a id="sym-977642"></a>

## UE::Insights::TaskGraphProfiler::STaskTableTreeView::ContextMenu_OpenInIDE_CanExecute

Source/Developer/TraceInsights/Private/Insights/TaskGraphProfiler/Widgets/STaskTableTreeView.cpp, строка 773 · function

```
bool UE::Insights::TaskGraphProfiler::STaskTableTreeView::ContextMenu_OpenInIDE_CanExecute() const
```

AST · строки 773–786

```
775 Объявляет — ISourceCodeAccessModule& SourceCodeAccessModule = FModuleManager::LoadModuleChecked<ISourceCodeAccessModule>("SourceCodeAccess");
776 Объявляет — ISourceCodeAccessor& SourceCodeAccessor = SourceCodeAccessModule.GetAccessor();
778 Если (!SourceCodeAccessor.CanAccessSourceCode())
780   Возвращает false
783 Объявляет — FString File;
784 Объявляет — uint32 Line = 0;
785 Возвращает GetSourceFileAndLineForSelectedTask(File, Line)
```

<a id="sym-977643"></a>

## UE::Insights::TaskGraphProfiler::STaskTableTreeView::GetSourceFileAndLineForSelectedTask

Source/Developer/TraceInsights/Private/Insights/TaskGraphProfiler/Widgets/STaskTableTreeView.cpp, строка 790 · function

```
bool UE::Insights::TaskGraphProfiler::STaskTableTreeView::GetSourceFileAndLineForSelectedTask(FString & OutFile,uint32 & OutLine) const
```

AST · строки 790–834

```
792 Объявляет — TArray<FTableTreeNodePtr> SelectedItems;
793 Вызывает TreeView->GetSelectedItems(SelectedItems)
795 Если (SelectedItems.Num() != 1)
797   Возвращает false
800 Объявляет — FTableTreeNodePtr SelectedTreeNode = SelectedItems[0];
801 Если (!SelectedTreeNode.IsValid() || !SelectedTreeNode->Is<FTaskNode>())
803   Возвращает false
806 Объявляет — FTaskNodePtr SelectedTask = StaticCastSharedPtr<FTaskNode>(SelectedTreeNode);
808 Объявляет — const FTaskEntry* TaskEntry = SelectedTask->GetTask();
809 Если (TaskEntry == nullptr || TaskEntry->GetDebugName() == nullptr)
811   Возвращает false
814 Объявляет — const FString DebugName = TaskEntry->GetDebugName();
815 Если (DebugName.Len() < 4 || DebugName[DebugName.Len() - 1] != TEXT(')'))
818   Возвращает false
821 Объявляет — int32 OpenBracketPos;
822 Если (!DebugName.FindChar(TEXT('('), OpenBracketPos) || OpenBracketPos > DebugName.Len() - 3)
825   Возвращает false
828 Записывает в OutFile значение DebugName.Left(OpenBracketPos)
830 Объявляет — FString LineStr = DebugName.Mid(OpenBracketPos + 1, DebugName.Len() - OpenBracketPos - 2);
831 Записывает в OutLine значение FCString::Atoi(*LineStr)
833 Возвращает true
```

<a id="sym-977644"></a>

## UE::Insights::TaskGraphProfiler::STaskTableTreeView::ContextMenu_OpenInIDE_Execute

Source/Developer/TraceInsights/Private/Insights/TaskGraphProfiler/Widgets/STaskTableTreeView.cpp, строка 838 · function

```
void UE::Insights::TaskGraphProfiler::STaskTableTreeView::ContextMenu_OpenInIDE_Execute()
```

AST · строки 838–860

```
840 Объявляет — FString File;
841 Объявляет — uint32 Line = 0;
842 Если (!GetSourceFileAndLineForSelectedTask(File, Line))
844   Завершает вызов без значения
847 Объявляет — FString UsablePath;
848 Объявляет — const bool bPathExists = FInsightsManager::Get()->GetSourceFilePathHelper().GetUsableFilePath(File, UsablePath);
849 Объявляет — ISourceCodeAccessModule& SourceCodeAccessModule = FModuleManager::LoadModuleChecked<ISourceCodeAccessModule>("SourceCodeAccess");
851 Если (bPathExists)
853   Объявляет — ISourceCodeAccessor& SourceCodeAccessor = SourceCodeAccessModule.GetAccessor();
854   Вызывает SourceCodeAccessor.OpenFileAtLine(UsablePath, Line)
856 Иначе
858   Вызывает SourceCodeAccessModule.OnOpenFileFailed().Broadcast(UsablePath)
```

<a id="sym-977645"></a>

## UE::Insights::TaskGraphProfiler::STaskTableTreeView::TreeView_OnMouseButtonDoubleClick

Source/Developer/TraceInsights/Private/Insights/TaskGraphProfiler/Widgets/STaskTableTreeView.cpp, строка 864 · function

```
void UE::Insights::TaskGraphProfiler::STaskTableTreeView::TreeView_OnMouseButtonDoubleClick(FTableTreeNodePtr TreeNode)
```

AST · строки 864–872

```
866 Если (!TreeNode->IsGroup())
868   Вызывает ContextMenu_GoToTask_Execute()
871 Вызывает STableTreeView::TreeView_OnMouseButtonDoubleClick(TreeNode)
```

<a id="sym-977646"></a>

## UE::Insights::TaskGraphProfiler::STaskTableTreeView::SelectTaskEntry

Source/Developer/TraceInsights/Private/Insights/TaskGraphProfiler/Widgets/STaskTableTreeView.cpp, строка 876 · function

```
void UE::Insights::TaskGraphProfiler::STaskTableTreeView::SelectTaskEntry(TaskTrace::FId InId)
```

AST · строки 876–880

```
878 Записывает в TaskIdToSelect значение InId
879 Вызывает StartTableDataTask<FSearchForItemToSelectTask>(SharedThis(this))
```

<a id="sym-977647"></a>

## UE::Insights::TaskGraphProfiler::STaskTableTreeView::SearchForItem

Source/Developer/TraceInsights/Private/Insights/TaskGraphProfiler/Widgets/STaskTableTreeView.cpp, строка 884 · function

```
void UE::Insights::TaskGraphProfiler::STaskTableTreeView::SearchForItem(TSharedPtr<FTableTaskCancellationToken> CancellationToken)
```

AST · строки 884–903

```
886 Объявляет — TSharedPtr<FTaskTable> TaskTable = GetTaskTable();
887 Объявляет — TArray<FTaskEntry>& Tasks = TaskTable->GetTaskEntries();
889 Объявляет — uint32 NumEntries = (uint32)Tasks.Num();
890 Цикл — for (uint32 Index = 0; Index < NumEntries; ++Index)
892   Если (CancellationToken->ShouldCancel())
894     Выходит из ближайшего цикла или switch — break;
897   Если (Tasks[Index].GetId() == TaskIdToSelect)
899     Вызывает TGraphTask<FSelectNodeByTableRowIndexTask>::CreateTask().ConstructAndDispatchWhenReady(CancellationToken, SharedThis(this), Index)
900     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-977648"></a>

## UE::Insights::TaskGraphProfiler::STaskTableTreeView::STaskTableTreeView

Source/Developer/TraceInsights/Private/Insights/TaskGraphProfiler/Widgets/STaskTableTreeView.h, строка 42 · prototype

```
UE::Insights::TaskGraphProfiler::STaskTableTreeView::STaskTableTreeView()
```

[Разбор связанной реализации](symbols-0978.md#sym-977609)

Комментарий исходника

```
Default constructor.
```

<a id="sym-977649"></a>

## UE::Insights::TaskGraphProfiler::STaskTableTreeView::~STaskTableTreeView

Source/Developer/TraceInsights/Private/Insights/TaskGraphProfiler/Widgets/STaskTableTreeView.h, строка 45 · prototype

```
UE::Insights::TaskGraphProfiler::STaskTableTreeView::~STaskTableTreeView()
```

[Разбор связанной реализации](symbols-0978.md#sym-977610)

Комментарий исходника

```
Virtual destructor.
```

<a id="sym-977650"></a>

## UE::Insights::TaskGraphProfiler::STaskTableTreeView::SLATE_BEGIN_ARGS

Source/Developer/TraceInsights/Private/Insights/TaskGraphProfiler/Widgets/STaskTableTreeView.h, строка 47 · function

```
UE::Insights::TaskGraphProfiler::STaskTableTreeView::SLATE_BEGIN_ARGS(STaskTableTreeView)
```

AST · строки 47–47

```
47 Пустое тело функции.
```

<a id="sym-977651"></a>

## UE::Insights::TaskGraphProfiler::STaskTableTreeView::SLATE_END_ARGS

Source/Developer/TraceInsights/Private/Insights/TaskGraphProfiler/Widgets/STaskTableTreeView.h, строка 48 · prototype

```
UE::Insights::TaskGraphProfiler::STaskTableTreeView::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-977652"></a>

## UE::Insights::TaskGraphProfiler::STaskTableTreeView::ConstructHeaderArea

Source/Developer/TraceInsights/Private/Insights/TaskGraphProfiler/Widgets/STaskTableTreeView.h, строка 56 · prototype

```
void UE::Insights::TaskGraphProfiler::STaskTableTreeView::ConstructHeaderArea(TSharedRef<SVerticalBox> InWidgetContent)
```

Реализация для этой записи пока не установлена.

<a id="sym-977653"></a>

## UE::Insights::TaskGraphProfiler::STaskTableTreeView::ConstructFooter

Source/Developer/TraceInsights/Private/Insights/TaskGraphProfiler/Widgets/STaskTableTreeView.h, строка 58 · prototype

```
TSharedPtr<SWidget> UE::Insights::TaskGraphProfiler::STaskTableTreeView::ConstructFooter()
```

[Разбор связанной реализации](symbols-0978.md#sym-977622)

<a id="sym-977654"></a>

## UE::Insights::TaskGraphProfiler::STaskTableTreeView::GetTaskTable

Source/Developer/TraceInsights/Private/Insights/TaskGraphProfiler/Widgets/STaskTableTreeView.h, строка 60 · function

```
TSharedPtr<FTaskTable> UE::Insights::TaskGraphProfiler::STaskTableTreeView::GetTaskTable()
```

AST · строки 60–60

```
60 Возвращает StaticCastSharedPtr<FTaskTable>(GetTable())
```

<a id="sym-977655"></a>

## UE::Insights::TaskGraphProfiler::STaskTableTreeView::GetTaskTable

Source/Developer/TraceInsights/Private/Insights/TaskGraphProfiler/Widgets/STaskTableTreeView.h, строка 61 · function

```
const TSharedPtr<FTaskTable> UE::Insights::TaskGraphProfiler::STaskTableTreeView::GetTaskTable() const
```

AST · строки 61–61

```
61 Возвращает StaticCastSharedPtr<FTaskTable>(GetTable())
```

<a id="sym-977656"></a>

## UE::Insights::TaskGraphProfiler::STaskTableTreeView::Reset

Source/Developer/TraceInsights/Private/Insights/TaskGraphProfiler/Widgets/STaskTableTreeView.h, строка 65 · prototype

```
void UE::Insights::TaskGraphProfiler::STaskTableTreeView::Reset()
```

[Разбор связанной реализации](symbols-0978.md#sym-977614)

<a id="sym-977657"></a>

## UE::Insights::TaskGraphProfiler::STaskTableTreeView::Tick

Source/Developer/TraceInsights/Private/Insights/TaskGraphProfiler/Widgets/STaskTableTreeView.h, строка 74 · prototype

```
void UE::Insights::TaskGraphProfiler::STaskTableTreeView::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-0978.md#sym-977615)

Комментарий исходника

```
Ticks this widget.  Override in derived classes, but always call the parent implementation.

@param  AllottedGeometry The space allotted for this widget
@param  InCurrentTime  Current absolute real time
@param  InDeltaTime  Real time passed since last tick
```

<a id="sym-977658"></a>

## UE::Insights::TaskGraphProfiler::STaskTableTreeView::RebuildTree

Source/Developer/TraceInsights/Private/Insights/TaskGraphProfiler/Widgets/STaskTableTreeView.h, строка 80 · prototype

```
void UE::Insights::TaskGraphProfiler::STaskTableTreeView::RebuildTree(bool bResync)
```

[Разбор связанной реализации](symbols-0978.md#sym-977616)

Комментарий исходника

```
Rebuilds the tree (if necessary).
@param bResync - If true, it forces a resync even if the list did not changed since last sync.
```

<a id="sym-977659"></a>

## UE::Insights::TaskGraphProfiler::STaskTableTreeView::IsRunning

Source/Developer/TraceInsights/Private/Insights/TaskGraphProfiler/Widgets/STaskTableTreeView.h, строка 85 · prototype

```
bool UE::Insights::TaskGraphProfiler::STaskTableTreeView::IsRunning() const
```

[Разбор связанной реализации](symbols-0978.md#sym-977618)

<a id="sym-977660"></a>

## UE::Insights::TaskGraphProfiler::STaskTableTreeView::GetAllOperationsDuration

Source/Developer/TraceInsights/Private/Insights/TaskGraphProfiler/Widgets/STaskTableTreeView.h, строка 86 · prototype

```
double UE::Insights::TaskGraphProfiler::STaskTableTreeView::GetAllOperationsDuration()
```

[Разбор связанной реализации](symbols-0978.md#sym-977619)

<a id="sym-977661"></a>

## UE::Insights::TaskGraphProfiler::STaskTableTreeView::GetCurrentOperationName

Source/Developer/TraceInsights/Private/Insights/TaskGraphProfiler/Widgets/STaskTableTreeView.h, строка 87 · prototype

```
FText UE::Insights::TaskGraphProfiler::STaskTableTreeView::GetCurrentOperationName() const
```

[Разбор связанной реализации](symbols-0978.md#sym-977620)

<a id="sym-977662"></a>

## UE::Insights::TaskGraphProfiler::STaskTableTreeView::TreeView_OnMouseButtonDoubleClick

Source/Developer/TraceInsights/Private/Insights/TaskGraphProfiler/Widgets/STaskTableTreeView.h, строка 91 · prototype

```
void UE::Insights::TaskGraphProfiler::STaskTableTreeView::TreeView_OnMouseButtonDoubleClick(FTableTreeNodePtr TreeNode)
```

[Разбор связанной реализации](symbols-0978.md#sym-977645)

<a id="sym-977663"></a>

## UE::Insights::TaskGraphProfiler::STaskTableTreeView::SelectTaskEntry

Source/Developer/TraceInsights/Private/Insights/TaskGraphProfiler/Widgets/STaskTableTreeView.h, строка 93 · prototype

```
void UE::Insights::TaskGraphProfiler::STaskTableTreeView::SelectTaskEntry(TaskTrace::FId InId)
```

[Разбор связанной реализации](symbols-0978.md#sym-977646)

<a id="sym-977664"></a>

## UE::Insights::TaskGraphProfiler::STaskTableTreeView::InternalCreateGroupings

Source/Developer/TraceInsights/Private/Insights/TaskGraphProfiler/Widgets/STaskTableTreeView.h, строка 96 · prototype

```
void UE::Insights::TaskGraphProfiler::STaskTableTreeView::InternalCreateGroupings()
```

Реализация для этой записи пока не установлена.

<a id="sym-977665"></a>

## UE::Insights::TaskGraphProfiler::STaskTableTreeView::ExtendMenu

Source/Developer/TraceInsights/Private/Insights/TaskGraphProfiler/Widgets/STaskTableTreeView.h, строка 98 · prototype

```
void UE::Insights::TaskGraphProfiler::STaskTableTreeView::ExtendMenu(FMenuBuilder & MenuBuilder)
```

[Разбор связанной реализации](symbols-0978.md#sym-977612)

<a id="sym-977666"></a>

## UE::Insights::TaskGraphProfiler::STaskTableTreeView::SearchForItem

Source/Developer/TraceInsights/Private/Insights/TaskGraphProfiler/Widgets/STaskTableTreeView.h, строка 100 · prototype

```
void UE::Insights::TaskGraphProfiler::STaskTableTreeView::SearchForItem(TSharedPtr<FTableTaskCancellationToken> CancellationToken)
```

[Разбор связанной реализации](symbols-0978.md#sym-977647)

<a id="sym-977667"></a>

## UE::Insights::TaskGraphProfiler::STaskTableTreeView::AddCommmands

Source/Developer/TraceInsights/Private/Insights/TaskGraphProfiler/Widgets/STaskTableTreeView.h, строка 103 · prototype

```
void UE::Insights::TaskGraphProfiler::STaskTableTreeView::AddCommmands()
```

[Разбор связанной реализации](symbols-0978.md#sym-977613)

<a id="sym-977668"></a>

## UE::Insights::TaskGraphProfiler::STaskTableTreeView::GetAvailableTimestampOptions

Source/Developer/TraceInsights/Private/Insights/TaskGraphProfiler/Widgets/STaskTableTreeView.h, строка 105 · prototype

```
const TArray<TSharedPtr<ETimestampOptions>> * UE::Insights::TaskGraphProfiler::STaskTableTreeView::GetAvailableTimestampOptions()
```

Реализация для этой записи пока не установлена.

<a id="sym-977669"></a>

## UE::Insights::TaskGraphProfiler::STaskTableTreeView::TimestampOptions_OnGenerateWidget

Source/Developer/TraceInsights/Private/Insights/TaskGraphProfiler/Widgets/STaskTableTreeView.h, строка 106 · prototype

```
TSharedRef<SWidget> UE::Insights::TaskGraphProfiler::STaskTableTreeView::TimestampOptions_OnGenerateWidget(TSharedPtr<ETimestampOptions> InOption)
```

[Разбор связанной реализации](symbols-0978.md#sym-977623)

<a id="sym-977670"></a>

## UE::Insights::TaskGraphProfiler::STaskTableTreeView::TimestampOptions_OnSelectionChanged

Source/Developer/TraceInsights/Private/Insights/TaskGraphProfiler/Widgets/STaskTableTreeView.h, строка 107 · prototype

```
void UE::Insights::TaskGraphProfiler::STaskTableTreeView::TimestampOptions_OnSelectionChanged(TSharedPtr<ETimestampOptions> InOption,ESelectInfo::Type SelectInfo)
```

[Разбор связанной реализации](symbols-0978.md#sym-977630)

<a id="sym-977671"></a>

## UE::Insights::TaskGraphProfiler::STaskTableTreeView::TimestampOptions_OnSelectionChanged

Source/Developer/TraceInsights/Private/Insights/TaskGraphProfiler/Widgets/STaskTableTreeView.h, строка 108 · prototype

```
void UE::Insights::TaskGraphProfiler::STaskTableTreeView::TimestampOptions_OnSelectionChanged(ETimestampOptions InOption)
```

[Разбор связанной реализации](symbols-0978.md#sym-977631)

<a id="sym-977672"></a>

## UE::Insights::TaskGraphProfiler::STaskTableTreeView::TimestampOptions_GetSelectionText

Source/Developer/TraceInsights/Private/Insights/TaskGraphProfiler/Widgets/STaskTableTreeView.h, строка 109 · prototype

```
FText UE::Insights::TaskGraphProfiler::STaskTableTreeView::TimestampOptions_GetSelectionText() const
```

[Разбор связанной реализации](symbols-0978.md#sym-977634)

<a id="sym-977673"></a>

## UE::Insights::TaskGraphProfiler::STaskTableTreeView::TimestampOptions_GetText

Source/Developer/TraceInsights/Private/Insights/TaskGraphProfiler/Widgets/STaskTableTreeView.h, строка 110 · prototype

```
FText UE::Insights::TaskGraphProfiler::STaskTableTreeView::TimestampOptions_GetText(ETimestampOptions InOption) const
```

[Разбор связанной реализации](symbols-0978.md#sym-977635)

<a id="sym-977674"></a>

## UE::Insights::TaskGraphProfiler::STaskTableTreeView::TimestampOptions_IsEnabled

Source/Developer/TraceInsights/Private/Insights/TaskGraphProfiler/Widgets/STaskTableTreeView.h, строка 111 · prototype

```
bool UE::Insights::TaskGraphProfiler::STaskTableTreeView::TimestampOptions_IsEnabled() const
```

[Разбор связанной реализации](symbols-0978.md#sym-977638)

<a id="sym-977675"></a>

## UE::Insights::TaskGraphProfiler::STaskTableTreeView::GetAvailableTasksSelectionOptions

Source/Developer/TraceInsights/Private/Insights/TaskGraphProfiler/Widgets/STaskTableTreeView.h, строка 113 · prototype

```
const TArray<TSharedPtr<TraceServices::ETaskEnumerationOption>> * UE::Insights::TaskGraphProfiler::STaskTableTreeView::GetAvailableTasksSelectionOptions()
```

[Разбор связанной реализации](symbols-0978.md#sym-977629)

<a id="sym-977676"></a>

## UE::Insights::TaskGraphProfiler::STaskTableTreeView::TasksSelectionOptions_OnGenerateWidget

Source/Developer/TraceInsights/Private/Insights/TaskGraphProfiler/Widgets/STaskTableTreeView.h, строка 114 · prototype

```
TSharedRef<SWidget> UE::Insights::TaskGraphProfiler::STaskTableTreeView::TasksSelectionOptions_OnGenerateWidget(TSharedPtr<TraceServices::ETaskEnumerationOption> InOption)
```

[Разбор связанной реализации](symbols-0978.md#sym-977625)

<a id="sym-977677"></a>

## UE::Insights::TaskGraphProfiler::STaskTableTreeView::TasksSelectionOptions_OnSelectionChanged

Source/Developer/TraceInsights/Private/Insights/TaskGraphProfiler/Widgets/STaskTableTreeView.h, строка 115 · prototype

```
void UE::Insights::TaskGraphProfiler::STaskTableTreeView::TasksSelectionOptions_OnSelectionChanged(TSharedPtr<TraceServices::ETaskEnumerationOption> InOption,ESelectInfo::Type SelectInfo)
```

[Разбор связанной реализации](symbols-0978.md#sym-977632)

<a id="sym-977678"></a>

## UE::Insights::TaskGraphProfiler::STaskTableTreeView::TasksSelectionOptions_OnSelectionChanged

Source/Developer/TraceInsights/Private/Insights/TaskGraphProfiler/Widgets/STaskTableTreeView.h, строка 116 · prototype

```
void UE::Insights::TaskGraphProfiler::STaskTableTreeView::TasksSelectionOptions_OnSelectionChanged(TraceServices::ETaskEnumerationOption InOption)
```

[Разбор связанной реализации](symbols-0978.md#sym-977633)

<a id="sym-977679"></a>

## UE::Insights::TaskGraphProfiler::STaskTableTreeView::TasksSelectionOptions_GetSelectionText

Source/Developer/TraceInsights/Private/Insights/TaskGraphProfiler/Widgets/STaskTableTreeView.h, строка 117 · prototype

```
FText UE::Insights::TaskGraphProfiler::STaskTableTreeView::TasksSelectionOptions_GetSelectionText() const
```

[Разбор связанной реализации](symbols-0978.md#sym-977636)

<a id="sym-977680"></a>

## UE::Insights::TaskGraphProfiler::STaskTableTreeView::TasksSelectionOptions_GetText

Source/Developer/TraceInsights/Private/Insights/TaskGraphProfiler/Widgets/STaskTableTreeView.h, строка 118 · prototype

```
FText UE::Insights::TaskGraphProfiler::STaskTableTreeView::TasksSelectionOptions_GetText(TraceServices::ETaskEnumerationOption InOption) const
```

[Разбор связанной реализации](symbols-0978.md#sym-977637)

<a id="sym-977681"></a>

## UE::Insights::TaskGraphProfiler::STaskTableTreeView::TasksSelectionOptions_IsEnabled

Source/Developer/TraceInsights/Private/Insights/TaskGraphProfiler/Widgets/STaskTableTreeView.h, строка 119 · prototype

```
bool UE::Insights::TaskGraphProfiler::STaskTableTreeView::TasksSelectionOptions_IsEnabled() const
```

[Разбор связанной реализации](symbols-0978.md#sym-977639)

<a id="sym-977682"></a>

## UE::Insights::TaskGraphProfiler::STaskTableTreeView::ContextMenu_GoToTask_CanExecute

Source/Developer/TraceInsights/Private/Insights/TaskGraphProfiler/Widgets/STaskTableTreeView.h, строка 121 · prototype

```
bool UE::Insights::TaskGraphProfiler::STaskTableTreeView::ContextMenu_GoToTask_CanExecute() const
```

[Разбор связанной реализации](symbols-0978.md#sym-977640)

<a id="sym-977683"></a>

## UE::Insights::TaskGraphProfiler::STaskTableTreeView::ContextMenu_GoToTask_Execute

Source/Developer/TraceInsights/Private/Insights/TaskGraphProfiler/Widgets/STaskTableTreeView.h, строка 122 · prototype

```
void UE::Insights::TaskGraphProfiler::STaskTableTreeView::ContextMenu_GoToTask_Execute()
```

[Разбор связанной реализации](symbols-0978.md#sym-977641)

<a id="sym-977684"></a>

## UE::Insights::TaskGraphProfiler::STaskTableTreeView::ContextMenu_OpenInIDE_CanExecute

Source/Developer/TraceInsights/Private/Insights/TaskGraphProfiler/Widgets/STaskTableTreeView.h, строка 124 · prototype

```
bool UE::Insights::TaskGraphProfiler::STaskTableTreeView::ContextMenu_OpenInIDE_CanExecute() const
```

[Разбор связанной реализации](symbols-0978.md#sym-977642)

<a id="sym-977685"></a>

## UE::Insights::TaskGraphProfiler::STaskTableTreeView::ContextMenu_OpenInIDE_Execute

Source/Developer/TraceInsights/Private/Insights/TaskGraphProfiler/Widgets/STaskTableTreeView.h, строка 125 · prototype

```
void UE::Insights::TaskGraphProfiler::STaskTableTreeView::ContextMenu_OpenInIDE_Execute()
```

[Разбор связанной реализации](symbols-0978.md#sym-977644)

<a id="sym-977686"></a>

## UE::Insights::TaskGraphProfiler::STaskTableTreeView::GetSourceFileAndLineForSelectedTask

Source/Developer/TraceInsights/Private/Insights/TaskGraphProfiler/Widgets/STaskTableTreeView.h, строка 127 · prototype

```
bool UE::Insights::TaskGraphProfiler::STaskTableTreeView::GetSourceFileAndLineForSelectedTask(FString & OutFile,uint32 & OutLine) const
```

[Разбор связанной реализации](symbols-0978.md#sym-977643)

<a id="sym-977687"></a>

## DEFINE_LATENT_AUTOMATION_COMMAND_FIVE_PARAMETER

Source/Developer/TraceInsights/Private/Insights/Tests/FunctionalTests/ExportCommandsTests.cpp, строка 14 · prototype

```
DEFINE_LATENT_AUTOMATION_COMMAND_FIVE_PARAMETER(FVerifyExportedLinesCommand,const FString,ExportReportPath,const FString,CmdLogPath,const FString,Elements,FAutomationTestBase *,Test,double,Timeout)
```

[Одноимённые определения макроса](macros.md#macro-416)

<a id="sym-977688"></a>

## FVerifyExportedLinesCommand::Update

Source/Developer/TraceInsights/Private/Insights/Tests/FunctionalTests/ExportCommandsTests.cpp, строка 16 · function

```
bool FVerifyExportedLinesCommand::Update()
```

AST · строки 16–39

```
18 Если (FPlatformTime::Seconds() - StartTime >= Timeout)
20   Вызывает Test->AddError(TEXT("The FVerifyExportedLinesCommand timed out"))
21   Возвращает true
24 Объявляет — FString FileContent;
25 Если (FFileHelper::LoadFileToString(FileContent, *ExportReportPath))
27   Объявляет — TArray<FString> Lines;
28   Объявляет — FString ExpectedResult;
29   Объявляет — FInsightsTestUtils Utils(Test);
30   Вызывает FileContent.ParseIntoArrayLines(Lines)
31   Записывает в ExpectedResult значение FString::Printf(TEXT("Exported %d %s to file"), Lines.Num() - 1, *Elements)
32   Если (Utils.FileContainsString(CmdLogPath, ExpectedResult, 1.0f))
34     Возвращает true
38 Возвращает false
```

<a id="sym-977689"></a>

## DEFINE_LATENT_AUTOMATION_COMMAND_FOUR_PARAMETER

Source/Developer/TraceInsights/Private/Insights/Tests/FunctionalTests/ExportCommandsTests.cpp, строка 41 · prototype

```
DEFINE_LATENT_AUTOMATION_COMMAND_FOUR_PARAMETER(FDeleteDirectoryCommand,IPlatformFile &,PlatformFile,const FString,DirectoryPath,FAutomationTestBase *,Test,double,Timeout)
```

[Одноимённые определения макроса](macros.md#macro-417)

<a id="sym-977690"></a>

## FDeleteDirectoryCommand::Update

Source/Developer/TraceInsights/Private/Insights/Tests/FunctionalTests/ExportCommandsTests.cpp, строка 43 · function

```
bool FDeleteDirectoryCommand::Update()
```

AST · строки 43–59

```
45 Если (FPlatformTime::Seconds() - StartTime >= Timeout)
47   Вызывает Test->AddError(TEXT("The FDeleteDirectoryCommand timed out"))
48   Возвращает true
51 Вызывает IFileManager::Get().DeleteDirectory(*DirectoryPath, false, true)
53 Если (!PlatformFile.DirectoryExists(*DirectoryPath))
55   Возвращает true
58 Возвращает false
```

<a id="sym-977691"></a>

## FCommandsExportThreadsDataTest::RunTest

Source/Developer/TraceInsights/Private/Insights/Tests/FunctionalTests/ExportCommandsTests.cpp, строка 65 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FCommandsExportThreadsDataTest,"System.Insights.Trace.Analysis.CommandsExport.ThreadsData",EAutomationTestFlags::ProgramContext|EAutomationTestFlags::EngineFilter)bool FCommandsExportThreadsDataTest::RunTest(const FString & Parameters)
```

AST · строки 65–92

```
67 Объявляет — IPlatformFile& PlatformFile = FPlatformFileManager::Get().GetPlatformFile();
68 Объявляет — const FString SourceTracePath = FPaths::RootDir() / TEXT("EngineTest/SourceAssets/Utrace/CommandsExportTest_5.4.utrace");
69 Объявляет — const FString StoreTracePath = TEXT("CommandsExportTest_5.4.utrace");
70 Объявляет — const FString TestResultsDirPath = TEXT("TestResults");
71 Объявляет — const FString CmdThreadLogPath = TestResultsDirPath / TEXT("Logs/cmd_treads.log");
72 Объявляет — const FString ExportThreadsReportPath = TestResultsDirPath / TEXT("SingleCommand/Threads.csv");
73 Объявляет — const FString ExportThreadsTask = TEXT("TimingInsights.ExportThreads ") + ExportThreadsReportPath;
74 Объявляет — double Timeout = 30.0;
76 Вызывает UTEST_TRUE(TEXT("Trace in project exists"), PlatformFile.FileExists(*SourceTracePath))
77 Вызывает PlatformFile.CopyFile(*StoreTracePath, *SourceTracePath)
78 Вызывает UTEST_TRUE(TEXT("Trace in store should exists after copy"), PlatformFile.FileExists(*StoreTracePath))
80 Если (PlatformFile.DirectoryExists(*TestResultsDirPath))
82   Вызывает AddInfo(TEXT("The TestResults directory already exists. Deleting to avoid undefined behavior"))
83   Вызывает ADD_LATENT_AUTOMATION_COMMAND(FDeleteDirectoryCommand(PlatformFile, TestResultsDirPath, this, Timeout))
86 Объявляет — FString InsightsParameters = FString::Printf(TEXT("-OpenTraceFile=\"%s\" -ABSLOG=\"%s\" -AutoQuit -NoUI -ExecOnAnalysisCompleteCmd=\"%s\" -log"), *StoreTracePath, *CmdThreadLogPath, *ExportThreadsTask);
87 Вызывает UE::Insights::FMiscUtils::OpenUnrealInsights(*InsightsParameters)
88 Вызывает ADD_LATENT_AUTOMATION_COMMAND(FVerifyExportedLinesCommand(ExportThreadsReportPath, CmdThreadLogPath, TEXT("threads"), this, Timeout))
89 Вызывает ADD_LATENT_AUTOMATION_COMMAND(FDeleteDirectoryCommand(PlatformFile, TestResultsDirPath, this, Timeout))
91 Возвращает true
```

<a id="sym-977692"></a>

## FCommandsExportTimersDataTest::RunTest

Source/Developer/TraceInsights/Private/Insights/Tests/FunctionalTests/ExportCommandsTests.cpp, строка 96 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FCommandsExportTimersDataTest,"System.Insights.Trace.Analysis.CommandsExport.TimersData",EAutomationTestFlags::ProgramContext|EAutomationTestFlags::EngineFilter)bool FCommandsExportTimersDataTest::RunTest(const FString & Parameters)
```

AST · строки 96–123

```
98 Объявляет — IPlatformFile& PlatformFile = FPlatformFileManager::Get().GetPlatformFile();
99 Объявляет — const FString SourceTracePath = FPaths::RootDir() / TEXT("EngineTest/SourceAssets/Utrace/CommandsExportTest_5.4.utrace");
100 Объявляет — const FString StoreTracePath = TEXT("CommandsExportTest_5.4.utrace");
101 Объявляет — const FString TestResultsDirPath = TEXT("TestResults");
102 Объявляет — const FString CmdTimersLogPath = TestResultsDirPath / TEXT("Logs/cmd_timers.log");
103 Объявляет — const FString ExportTimersReportPath = TestResultsDirPath / TEXT("SingleCommand/Timers.csv");
104 Объявляет — const FString ExportTimersTask = TEXT("TimingInsights.ExportTimers ") + ExportTimersReportPath;
105 Объявляет — double Timeout = 30.0;
107 Вызывает UTEST_TRUE(TEXT("Trace in project exists"), PlatformFile.FileExists(*SourceTracePath))
108 Вызывает PlatformFile.CopyFile(*StoreTracePath, *SourceTracePath)
109 Вызывает UTEST_TRUE(TEXT("Trace in store should exists after copy"), PlatformFile.FileExists(*StoreTracePath))
111 Если (PlatformFile.DirectoryExists(*TestResultsDirPath))
113   Вызывает AddInfo(TEXT("The TestResults directory already exists. Deleting to avoid undefined behavior"))
114   Вызывает ADD_LATENT_AUTOMATION_COMMAND(FDeleteDirectoryCommand(PlatformFile, TestResultsDirPath, this, Timeout))
117 Объявляет — FString InsightsParameters = FString::Printf(TEXT("-OpenTraceFile=\"%s\" -ABSLOG=\"%s\" -AutoQuit -NoUI -ExecOnAnalysisCompleteCmd=\"%s\" -log"), *StoreTracePath, *CmdTimersLogPath, *ExportTimersTask);
118 Вызывает UE::Insights::FMiscUtils::OpenUnrealInsights(*InsightsParameters)
119 Вызывает ADD_LATENT_AUTOMATION_COMMAND(FVerifyExportedLinesCommand(ExportTimersReportPath, CmdTimersLogPath, TEXT("timers"), this, Timeout))
120 Вызывает ADD_LATENT_AUTOMATION_COMMAND(FDeleteDirectoryCommand(PlatformFile, TestResultsDirPath, this, Timeout))
122 Возвращает true
```

<a id="sym-977693"></a>

## FCommandsExportTimingEventsDataTest::RunTest

Source/Developer/TraceInsights/Private/Insights/Tests/FunctionalTests/ExportCommandsTests.cpp, строка 127 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FCommandsExportTimingEventsDataTest,"System.Insights.Trace.Analysis.CommandsExport.TimingEventsData",EAutomationTestFlags::ProgramContext|EAutomationTestFlags::EngineFilter)bool FCommandsExportTimingEventsDataTest::RunTest(const FString & Parameters)
```

AST · строки 127–154

```
129 Объявляет — IPlatformFile& PlatformFile = FPlatformFileManager::Get().GetPlatformFile();
130 Объявляет — const FString SourceTracePath = FPaths::RootDir() / TEXT("EngineTest/SourceAssets/Utrace/CommandsExportTest_5.4.utrace");
131 Объявляет — const FString StoreTracePath = TEXT("CommandsExportTest_5.4.utrace");
132 Объявляет — const FString TestResultsDirPath = TEXT("TestResults");
133 Объявляет — const FString CmdTimingEventsLogPath = TestResultsDirPath / TEXT("Logs/cmd_timing_events.log");
134 Объявляет — const FString ExportTimingEventsReportPath = TestResultsDirPath / TEXT("SingleCommand/TimingEvents.txt");
135 Объявляет — const FString ExportTimingEventsTask = TEXT("TimingInsights.ExportTimingEvents " + ExportTimingEventsReportPath);
136 Объявляет — double Timeout = 30.0;
138 Вызывает UTEST_TRUE(TEXT("Trace in project exists"), PlatformFile.FileExists(*SourceTracePath))
139 Вызывает PlatformFile.CopyFile(*StoreTracePath, *SourceTracePath)
140 Вызывает UTEST_TRUE(TEXT("Trace in store should exists after copy"), PlatformFile.FileExists(*StoreTracePath))
142 Если (PlatformFile.DirectoryExists(*TestResultsDirPath))
144   Вызывает AddInfo(TEXT("The TestResults directory already exists. Deleting to avoid undefined behavior"))
145   Вызывает ADD_LATENT_AUTOMATION_COMMAND(FDeleteDirectoryCommand(PlatformFile, TestResultsDirPath, this, Timeout))
148 Объявляет — FString InsightsParameters = FString::Printf(TEXT("-OpenTraceFile=\"%s\" -ABSLOG=\"%s\" -AutoQuit -NoUI -ExecOnAnalysisCompleteCmd=\"%s\" -log"), *StoreTracePath, *CmdTimingEventsLogPath, *ExportTimingEventsTask);
149 Вызывает UE::Insights::FMiscUtils::OpenUnrealInsights(*InsightsParameters)
150 Вызывает ADD_LATENT_AUTOMATION_COMMAND(FVerifyExportedLinesCommand(ExportTimingEventsReportPath, CmdTimingEventsLogPath, TEXT("timing events"), this, Timeout))
151 Вызывает ADD_LATENT_AUTOMATION_COMMAND(FDeleteDirectoryCommand(PlatformFile, TestResultsDirPath, this, Timeout))
153 Возвращает true
```

<a id="sym-977694"></a>

## FCommandsExportFilteredTimingEventsDataTest::RunTest

Source/Developer/TraceInsights/Private/Insights/Tests/FunctionalTests/ExportCommandsTests.cpp, строка 158 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FCommandsExportFilteredTimingEventsDataTest,"System.Insights.Trace.Analysis.CommandsExport.FilteredTimingEventsData",EAutomationTestFlags::ProgramContext|EAutomationTestFlags::EngineFilter)bool FCommandsExportFilteredTimingEventsDataTest::RunTest(const FString & Parameters)
```

AST · строки 158–206

```
160 Объявляет — IPlatformFile& PlatformFile = FPlatformFileManager::Get().GetPlatformFile();
161 Объявляет — const FString SourceTracePath = FPaths::RootDir() / TEXT("EngineTest/SourceAssets/Utrace/CommandsExportTest_5.4.utrace");
162 Объявляет — const FString StoreTracePath = TEXT("CommandsExportTest_5.4.utrace");
163 Объявляет — const FString TestResultsDirPath = TEXT("TestResults");
164 Объявляет — const FString CmdTimingEventsNonDefaultLogPath = TestResultsDirPath / TEXT("Logs/cmd_timing_non_default.log");
165 Объявляет — const FString ExportTimingEventsNonDefaultReportPath = TestResultsDirPath / TEXT("SingleCommand/TimingEventsNonDefault.csv");
166 Объявляет — const FString ExportTimingEventsBorderedTask = TEXT("TimingInsights.ExportTimingEvents " + ExportTimingEventsNonDefaultReportPath + " -columns=ThreadId,ThreadName,TimerId,TimerName,StartTime,EndTime,Duration,Depth -threads=GameThread -timers=* -startTime=10 -endTime=20");
167 Объявляет — double Timeout = 30.0;
169 Вызывает UTEST_TRUE(TEXT("Trace in project exists"), PlatformFile.FileExists(*SourceTracePath))
170 Вызывает PlatformFile.CopyFile(*StoreTracePath, *SourceTracePath)
171 Вызывает UTEST_TRUE(TEXT("Trace in store should exists after copy"), PlatformFile.FileExists(*StoreTracePath))
173 Если (PlatformFile.DirectoryExists(*TestResultsDirPath))
175   Вызывает AddInfo(TEXT("The TestResults directory already exists. Deleting to avoid undefined behavior"))
176   Вызывает ADD_LATENT_AUTOMATION_COMMAND(FDeleteDirectoryCommand(PlatformFile, TestResultsDirPath, this, Timeout))
179 Объявляет — FString InsightsParameters = FString::Printf(TEXT("-OpenTraceFile=\"%s\" -ABSLOG=\"%s\" -AutoQuit -NoUI -ExecOnAnalysisCompleteCmd=\"%s\" -log"), *StoreTracePath, *CmdTimingEventsNonDefaultLogPath, *ExportTimingEventsBorderedTask);
180 Вызывает UE::Insights::FMiscUtils::OpenUnrealInsights(*InsightsParameters)
182 Объявляет — const TArray<FStringView> ExpectedTimingEventsBorderedElements = { TEXTVIEW("ThreadId"), TEXTVIEW("ThreadName"), TEXTVIEW("TimerId"), TEXTVIEW("TimerName"), TEXTVIEW("StartTime"), TEXTVIEW("EndTime"), TEXTVIEW("Duration"), TEXTVIEW("Depth"), };
194 Объявляет — bool bLineFound = false;
195 Объявляет — FInsightsTestUtils Utils(this);
196 Цикл — for (int i = 0; i < ExpectedTimingEventsBorderedElements.Num(); i++)
198   Записывает в bLineFound значение Utils.FileContainsString(ExportTimingEventsNonDefaultReportPath, ExpectedTimingEventsBorderedElements[i].GetData(), Timeout)
199   Вызывает UTEST_TRUE(FString::Printf(TEXT("Line '%s' should exists in file: '%s'"), ExpectedTimingEventsBorderedElements[i].GetData(), *ExportTimingEventsNonDefaultReportPath), bLineFound)
202 Вызывает ADD_LATENT_AUTOMATION_COMMAND(FVerifyExportedLinesCommand(ExportTimingEventsNonDefaultReportPath, CmdTimingEventsNonDefaultLogPath, TEXT("timing events"), this, Timeout))
203 Вызывает ADD_LATENT_AUTOMATION_COMMAND(FDeleteDirectoryCommand(PlatformFile, TestResultsDirPath, this, Timeout))
205 Возвращает true
```

<a id="sym-977695"></a>

## FCommandsExportMultipleExportCommandsTest::RunTest

Source/Developer/TraceInsights/Private/Insights/Tests/FunctionalTests/ExportCommandsTests.cpp, строка 210 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FCommandsExportMultipleExportCommandsTest,"System.Insights.Trace.Analysis.CommandsExport.MultipleExportCommands",EAutomationTestFlags::ProgramContext|EAutomationTestFlags::EngineFilter)bool FCommandsExportMultipleExportCommandsTest::RunTest(const FString & Parameters)
```

AST · строки 210–276

```
212 Объявляет — IPlatformFile& PlatformFile = FPlatformFileManager::Get().GetPlatformFile();
213 Объявляет — const FString SourceTracePath = FPaths::RootDir() / TEXT("EngineTest/SourceAssets/Utrace/CommandsExportTest_5.4.utrace");
214 Объявляет — const FString SourceExportPath = FPaths::RootDir() / TEXT("EngineTest/SourceAssets/Rsp/export.rsp");
215 Объявляет — const FString StoreTracePath = TEXT("CommandsExportTest_5.4.utrace");
216 Объявляет — const FString LogResultExportPath = TEXT("export.rsp");
217 Объявляет — const FString TestResultsDirPath = TEXT("TestResults");
218 Объявляет — const FString CmdExportLogPath = TestResultsDirPath / TEXT("Logs/cmd_export.log");
219 Объявляет — double Timeout = 30.0;
221 Вызывает UTEST_TRUE(TEXT("Trace in project exists"), PlatformFile.FileExists(*SourceTracePath))
222 Вызывает UTEST_TRUE(TEXT("Export in project exists"), PlatformFile.FileExists(*SourceExportPath))
223 Вызывает PlatformFile.CopyFile(*LogResultExportPath, *SourceExportPath)
224 Вызывает PlatformFile.CopyFile(*StoreTracePath, *SourceTracePath)
225 Вызывает UTEST_TRUE(TEXT("Rsp in log directory should exists after copy"), PlatformFile.FileExists(*LogResultExportPath))
226 Вызывает UTEST_TRUE(TEXT("Trace in store should exists after copy"), PlatformFile.FileExists(*StoreTracePath))
228 Если (PlatformFile.DirectoryExists(*TestResultsDirPath))
230   Вызывает AddInfo(TEXT("The TestResults directory already exists. Deleting to avoid undefined behavior"))
231   Вызывает ADD_LATENT_AUTOMATION_COMMAND(FDeleteDirectoryCommand(PlatformFile, TestResultsDirPath, this, Timeout))
234 Объявляет — FString InsightsParameters = FString::Printf(TEXT("-OpenTraceFile=\"%s\" -ABSLOG=\"%s\" -AutoQuit -NoUI -ExecOnAnalysisCompleteCmd=\"@=%s\" -log"), *StoreTracePath, *CmdExportLogPath, *LogResultExportPath);
235 Вызывает UE::Insights::FMiscUtils::OpenUnrealInsights(*InsightsParameters)
237 Объявляет — const TArray<FStringView> ExpectedThreadsElementsRsp = { TEXTVIEW("/TestResults/RSPtest/CSV/Threads_rsp.csv"), TEXTVIEW("/TestResults/RSPtest/TSV/Threads_rsp.tsv"), TEXTVIEW("/TestResults/RSPtest/TXT/Threads_rsp.txt"), };
243 Объявляет — const TArray<FStringView> ExpectedTimersElementsRsp = { TEXTVIEW("/TestResults/RSPtest/CSV/Timers_rsp.csv"), TEXTVIEW("/TestResults/RSPtest/TSV/Timers_rsp.tsv"), TEXTVIEW("/TestResults/RSPtest/TXT/Timers_rsp.txt"), };
249 Объявляет — const TArray<FStringView> ExpectedTimingEventsRsp = { TEXTVIEW("/TestResults/RSPtest/CSV/TimingEvents_rsp.csv"), TEXTVIEW("/TestResults/RSPtest/TSV/TimingEvents_rsp.tsv"), TEXTVIEW("/TestResults/RSPtest/TXT/TimingEvents_rsp.txt"), };
255 Объявляет — const TMap<FStringView, TArray<FStringView>> ExpectedElementsRspMap = { {TEXTVIEW("threads"), ExpectedThreadsElementsRsp}, {TEXTVIEW("timers"), ExpectedTimersElementsRsp}, {TEXTVIEW("timing events"), ExpectedTimingEventsRsp}, };
262 Объявляет — bool bLineFound = false;
263 Объявляет — FInsightsTestUtils Utils(this);
264 Перебор — for (const auto& [Element, ExpectedElementsRsp] : ExpectedElementsRspMap)
266   Цикл — for (int i = 0; i < ExpectedElementsRsp.Num(); i++)
268     Записывает в bLineFound значение Utils.FileContainsString(CmdExportLogPath, ExpectedElementsRsp[i].GetData(), Timeout)
269     Вызывает UTEST_TRUE(FString::Printf(TEXT("Line '%s' should exists in file: '%s'"), ExpectedElementsRsp[i].GetData(), *CmdExportLogPath), bLineFound)
270     Вызывает ADD_LATENT_AUTOMATION_COMMAND(FVerifyExportedLinesCommand(ExpectedElementsRsp[i].GetData(), CmdExportLogPath, Element.GetData(), this, Timeout))
273 Вызывает ADD_LATENT_AUTOMATION_COMMAND(FDeleteDirectoryCommand(PlatformFile, TestResultsDirPath, this, Timeout))
275 Возвращает true
```

<a id="sym-977696"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Developer/TraceInsights/Private/Insights/Tests/FunctionalTests/MemoryInsightsTests.cpp, строка 32 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(MemoryInsightsTests,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-977697"></a>

## FMemoryInsightsTestBase::FMemoryInsightsTestBase

Source/Developer/TraceInsights/Private/Insights/Tests/FunctionalTests/MemoryInsightsTests.cpp, строка 39 · function

```
FMemoryInsightsTestBase::FMemoryInsightsTestBase(const FString & InName,const bool bInComplexTask)
```

AST · строки 39–42

```
40 Инициализирует — : FAutomationTestBase(InName, bInComplexTask)
41 Пустое тело функции.
```

<a id="sym-977698"></a>

## FMemoryInsightsTestBase::CanRunInEnvironment

Source/Developer/TraceInsights/Private/Insights/Tests/FunctionalTests/MemoryInsightsTests.cpp, строка 44 · function

```
bool FMemoryInsightsTestBase::CanRunInEnvironment(const FString & TestParams,FString * OutReason,bool * OutWarn) const
```

AST · строки 44–65

```
46 Объявляет — using namespace UE::Insights::MemoryProfiler;
48 Объявляет — FMemorySharedState* SharedState = FMemoryProfilerManager::Get()->GetSharedState();
49 Если (!SharedState)
51   Если (OutReason)
53     Записывает в *OutReason значение TEXT("ProfilerWindow should be valid. Please, run this test through Insights Session automation tab.")
56   Если (OutWarn)
58     Записывает в *OutWarn значение true
61   Возвращает false
64 Возвращает true
```

<a id="sym-977699"></a>

## FMemoryInsightsUploadLLMXMLReportsTraceTest::RunTest

Source/Developer/TraceInsights/Private/Insights/Tests/FunctionalTests/MemoryInsightsTests.cpp, строка 69 · function

```
IMPLEMENT_CUSTOM_SIMPLE_AUTOMATION_TEST (FMemoryInsightsUploadLLMXMLReportsTraceTest,FMemoryInsightsTestBase,"System.Insights.Trace.Analysis.MemoryInsights.UploadMemoryInsightsLLMXMLReportsTrace",EAutomationTestFlags::ProgramContext|EAutomationTestFlags::EngineFilter)bool FMemoryInsightsUploadLLMXMLReportsTraceTest::RunTest(const FString & Parameters)
```

AST · строки 69–93

```
71 Объявляет — using namespace UE::Insights::MemoryProfiler;
73 Объявляет — const FString ReportGraphsXMLPath = FPaths::RootDir() / TEXT("EngineTest/SourceAssets/Utrace/ReportGraphs.xml");
74 Объявляет — const FString LLMReportTypesXMLPath = FPaths::RootDir() / TEXT("EngineTest/SourceAssets/Utrace/LLMReportTypes.xml");
76 Объявляет — FMemorySharedState* SharedState = FMemoryProfilerManager::Get()->GetSharedState();
77 Вызывает SharedState->RemoveAllMemTagGraphTracks()
78 Объявляет — const int DefaultTracksAmount = SharedState->GetTimingView()->GetAllTracks().Num();
79 Вызывает SharedState->RemoveAllMemTagGraphTracks()
80 Вызывает AddExpectedError("Failed to load Report")
81 Вызывает SharedState->CreateTracksFromReport(ReportGraphsXMLPath)
82 Записывает в SharedState значение FMemoryProfilerManager::Get()->GetSharedState()
83 Объявляет — const int AfterReportGraphsUploadTrackAmount = SharedState->GetTimingView()->GetAllTracks().Num();
84 Вызывает TestTrue("Tracks amount should be default ", DefaultTracksAmount == AfterReportGraphsUploadTrackAmount)
86 Вызывает SharedState->RemoveAllMemTagGraphTracks()
87 Вызывает SharedState->CreateTracksFromReport(LLMReportTypesXMLPath)
88 Записывает в SharedState значение FMemoryProfilerManager::Get()->GetSharedState()
89 Объявляет — const int AfterLLMReportTypesUploadTrackAmount = SharedState->GetTimingView()->GetAllTracks().Num();
90 Вызывает TestTrue("Tracks should not be default", DefaultTracksAmount != AfterLLMReportTypesUploadTrackAmount)
92 Возвращает true
```

<a id="sym-977700"></a>

## DEFINE_LATENT_AUTOMATION_COMMAND_THREE_PARAMETER

Source/Developer/TraceInsights/Private/Insights/Tests/FunctionalTests/MemoryInsightsTests.cpp, строка 95 · prototype

```
DEFINE_LATENT_AUTOMATION_COMMAND_THREE_PARAMETER(FWaitForRunningQuieryFinishedCommand,TSharedPtr<UE::Insights::MemoryProfiler::SMemAllocTableTreeView>,MemAllocTableTreeView,double,Timeout,FAutomationTestBase *,Test)
```

[Одноимённые определения макроса](macros.md#macro-419)

<a id="sym-977701"></a>

## FWaitForRunningQuieryFinishedCommand::Update

Source/Developer/TraceInsights/Private/Insights/Tests/FunctionalTests/MemoryInsightsTests.cpp, строка 96 · function

```
bool FWaitForRunningQuieryFinishedCommand::Update()
```

AST · строки 96–110

```
98 Если (!MemAllocTableTreeView->IsRunning())
100   Возвращает true
103 Если (FPlatformTime::Seconds() - StartTime >= Timeout)
105   Вызывает Test->AddError(TEXT("FWaitForRunningQuieryFinishedCommand timed out"))
106   Возвращает true
109 Возвращает false
```

<a id="sym-977702"></a>

## DEFINE_LATENT_AUTOMATION_COMMAND_TWO_PARAMETER

Source/Developer/TraceInsights/Private/Insights/Tests/FunctionalTests/MemoryInsightsTests.cpp, строка 112 · prototype

```
DEFINE_LATENT_AUTOMATION_COMMAND_TWO_PARAMETER(FChangeGroupingCommand,TSharedPtr<UE::Insights::MemoryProfiler::SMemAllocTableTreeView>,MemAllocTableTreeView,FAutomationTestBase *,Test)
```

[Одноимённые определения макроса](macros.md#macro-420)

<a id="sym-977703"></a>

## FChangeGroupingCommand::Update

Source/Developer/TraceInsights/Private/Insights/Tests/FunctionalTests/MemoryInsightsTests.cpp, строка 113 · function

```
bool FChangeGroupingCommand::Update()
```

AST · строки 113–128

```
115 Объявляет — TArray<TSharedPtr<UE::Insights::FTreeNodeGrouping>> CurrentGroupings;
116 Перебор — for (const auto& Grouping : MemAllocTableTreeView->GetAvailableGroupings())
118   Если (Grouping->GetTitleName().ToString().Contains(TEXT("By Free Callstack")))
120     Вызывает CurrentGroupings.Add(Grouping)
124 Вызывает Test->TestTrue(TEXT("CurrentGroupings should not be empty"), !CurrentGroupings.IsEmpty())
125 Вызывает MemAllocTableTreeView->SetCurrentGroupings(CurrentGroupings)
127 Возвращает true
```

<a id="sym-977704"></a>

## DEFINE_LATENT_AUTOMATION_COMMAND_THREE_PARAMETER

Source/Developer/TraceInsights/Private/Insights/Tests/FunctionalTests/MemoryInsightsTests.cpp, строка 130 · prototype

```
DEFINE_LATENT_AUTOMATION_COMMAND_THREE_PARAMETER(FVerifyHierarchyCallStackCommand,TSharedPtr<UE::Insights::MemoryProfiler::SMemAllocTableTreeView>,MemAllocTableTreeView,double,Timeout,FAutomationTestBase *,Test)
```

[Одноимённые определения макроса](macros.md#macro-419)

<a id="sym-977705"></a>

## FVerifyHierarchyCallStackCommand::Update

Source/Developer/TraceInsights/Private/Insights/Tests/FunctionalTests/MemoryInsightsTests.cpp, строка 131 · function

```
bool FVerifyHierarchyCallStackCommand::Update()
```

AST · строки 131–161

```
133 Объявляет — using namespace UE::Insights::MemoryProfiler;
134 Объявляет — FInsightsTestUtils InsightsTestUtils(Test);
136 Если (!MemAllocTableTreeView->IsRunningAsyncUpdate())
138   Перебор — for (const TSharedPtr<UE::Insights::FTableTreeNode>& Node : MemAllocTableTreeView->GetTableRowNodes())
140     Объявляет — const FMemAllocNode& MemAllocNode = static_cast<const FMemAllocNode&>(*Node);
141     Объявляет — const FMemoryAlloc Alloc = MemAllocNode.GetMemAllocChecked();
142     Если (!(!Alloc.GetAllocCallstack() || Alloc.GetAllocCallstack()->Num() == 0 || (Alloc.GetAllocCallstack()->Num() != 0 && Alloc.GetAllocCallstack()->Num() < 256)))
144       Вызывает Test->AddError(TEXT("Resolved alloc callstack should be valid"))
146     Если (!(!Alloc.GetFreeCallstack() || Alloc.GetFreeCallstack()->Num() == 0 || (Alloc.GetFreeCallstack()->Num() != 0 && Alloc.GetFreeCallstack()->Num() < 256)))
148       Вызывает Test->AddError(TEXT("Resolved free callstack should be valid"))
151   Возвращает true
154 Если (FPlatformTime::Seconds() - StartTime >= Timeout)
156   Вызывает Test->AddError(TEXT("FVerifyHierarchyCallStackCommand timed out"))
157   Возвращает true
160 Возвращает false
```

<a id="sym-977706"></a>

## MemoryInsightsAllocationsQueryTableTest

Source/Developer/TraceInsights/Private/Insights/Tests/FunctionalTests/MemoryInsightsTests.cpp, строка 209 · function

```
bool MemoryInsightsAllocationsQueryTableTest(const FString & Parameters,const TMap<TraceServices::IAllocationsProvider::EQueryRule,UE::Insights::MemoryProfiler::SMemAllocTableTreeView::FQueryParams> AllocsTimeMarkerGetterMap,FAutomationTestBase * Test)
```

AST · строки 209–246

```
211 Объявляет — using namespace UE::Insights::MemoryProfiler;
213 Объявляет — double Timeout = 30.0;
214 Объявляет — TSharedPtr<SMemoryProfilerWindow> ProfilerWindow = FMemoryProfilerManager::Get()->GetProfilerWindow();
215 Объявляет — TSharedPtr<UE::Insights::FInsightsManager> InsightsManager = UE::Insights::FInsightsManager::Get();
216 Объявляет — FMemorySharedState& SharedState = ProfilerWindow->GetSharedState();
218 Объявляет — TSharedPtr<FMemoryRuleSpec> MemoryRule = *Algo::FindByPredicate(SharedState.GetMemoryRules(), [&Parameters](const TSharedPtr<FMemoryRuleSpec>& Rule) { return Rule->GetShortName().ToString().Contains(Parameters); });
224 Если (!MemoryRule.IsValid())
226   Вызывает Test->AddError(TEXT("MemoryRule should not be null"))
227   Возвращает false
230 Объявляет — TSharedPtr<SMemAllocTableTreeView> MemAllocTableTreeView = ProfilerWindow->ShowMemAllocTableTreeViewTab();
232 Объявляет — SMemAllocTableTreeView::FQueryParams QueryParams = AllocsTimeMarkerGetterMap.FindChecked(MemoryRule->GetValue());
233 Если (MemoryRule->GetValue() == TraceServices::IAllocationsProvider::EQueryRule::Aaf)
235   Записывает в QueryParams.TimeMarkers[0] значение InsightsManager->GetSessionDuration() - 10.0
237 Записывает в QueryParams.Rule значение MemoryRule
238 Вызывает MemAllocTableTreeView->SetQueryParams(QueryParams)
240 Вызывает ADD_LATENT_AUTOMATION_COMMAND(FWaitForRunningQuieryFinishedCommand(MemAllocTableTreeView, Timeout, Test))
241 Вызывает ADD_LATENT_AUTOMATION_COMMAND(FChangeGroupingCommand(MemAllocTableTreeView, Test))
242 Вызывает ADD_LATENT_AUTOMATION_COMMAND(FWaitForRunningQuieryFinishedCommand(MemAllocTableTreeView, Timeout, Test))
243 Вызывает ADD_LATENT_AUTOMATION_COMMAND(FVerifyHierarchyCallStackCommand(MemAllocTableTreeView, Timeout, Test))
245 Возвращает true
```

<a id="sym-977707"></a>

## MemoryInsightsAllocationsQueryTableTest::__anonb8b710600102

Source/Developer/TraceInsights/Private/Insights/Tests/FunctionalTests/MemoryInsightsTests.cpp, строка 220 · function

```
MemoryInsightsAllocationsQueryTableTest::__anonb8b710600102(const TSharedPtr<FMemoryRuleSpec>& Rule)
```

Лямбда AST · строки 220–222

```
219 Захват лямбды — [&Parameters]
221 Возвращает Rule->GetShortName().ToString().Contains(Parameters)
```

<a id="sym-977708"></a>

## FMemoryInsightsAllocationsQueryTableEditorPackageTest::RunTest

Source/Developer/TraceInsights/Private/Insights/Tests/FunctionalTests/MemoryInsightsTests.cpp, строка 249 · function

```
IMPLEMENT_COMPLEX_AUTOMATION_TEST (FMemoryInsightsAllocationsQueryTableEditorPackageTest,"System.Insights.Trace.Analysis.MemoryInsights.AllocationsQueryTable.Editor.Package",EAutomationTestFlags::ProgramContext|EAutomationTestFlags::EngineFilter)bool FMemoryInsightsAllocationsQueryTableEditorPackageTest::RunTest(const FString & Parameters)
```

AST · строки 249–253

```
251 Объявляет — bool bSuccess = MemoryInsightsAllocationsQueryTableTest(Parameters, AllocsTimeMarkerEditorPackageGetterMap, this);
252 Возвращает bSuccess
```

<a id="sym-977709"></a>

## FMemoryInsightsAllocationsQueryTableEditorPackageTest::GetTests

Source/Developer/TraceInsights/Private/Insights/Tests/FunctionalTests/MemoryInsightsTests.cpp, строка 255 · function

```
void FMemoryInsightsAllocationsQueryTableEditorPackageTest::GetTests(TArray<FString> & OutBeautifiedNames,TArray<FString> & OutTestCommands) const
```

AST · строки 255–281

```
257 Объявляет — using namespace UE::Insights::MemoryProfiler;
259 Если (!FMemoryProfilerManager::Get().IsValid())
261   Завершает вызов без значения
263 Объявляет — TSharedPtr<SMemoryProfilerWindow> ProfilerWindow = FMemoryProfilerManager::Get()->GetProfilerWindow();
264 Если (!ProfilerWindow.IsValid())
266   Завершает вызов без значения
269 Объявляет — FMemorySharedState& SharedState = ProfilerWindow->GetSharedState();
271 Перебор — for (const auto& MemoryRule : SharedState.GetMemoryRules())
273   Если (!TemporaryExcludedRules.Contains(MemoryRule->GetValue()))
275     Объявляет — const FString& MemoryRuleName = MemoryRule->GetShortName().ToString();
277     Вызывает OutBeautifiedNames.Add(FString::Printf(TEXT("%s"), *MemoryRuleName))
278     Вызывает OutTestCommands.Add(MemoryRuleName)
```

<a id="sym-977710"></a>

## FMemoryInsightsAllocationsQueryTableStandaloneTest::RunTest

Source/Developer/TraceInsights/Private/Insights/Tests/FunctionalTests/MemoryInsightsTests.cpp, строка 284 · function

```
IMPLEMENT_COMPLEX_AUTOMATION_TEST (FMemoryInsightsAllocationsQueryTableStandaloneTest,"System.Insights.Trace.Analysis.MemoryInsights.AllocationsQueryTable.Standalone",EAutomationTestFlags::ProgramContext|EAutomationTestFlags::EngineFilter)bool FMemoryInsightsAllocationsQueryTableStandaloneTest::RunTest(const FString & Parameters)
```

AST · строки 284–288

```
286 Объявляет — bool bSuccess = MemoryInsightsAllocationsQueryTableTest(Parameters, AllocsTimeMarkerStandaloneGameGetterMap, this);
287 Возвращает bSuccess
```

<a id="sym-977711"></a>

## FMemoryInsightsAllocationsQueryTableStandaloneTest::GetTests

Source/Developer/TraceInsights/Private/Insights/Tests/FunctionalTests/MemoryInsightsTests.cpp, строка 290 · function

```
void FMemoryInsightsAllocationsQueryTableStandaloneTest::GetTests(TArray<FString> & OutBeautifiedNames,TArray<FString> & OutTestCommands) const
```

AST · строки 290–316

```
292 Объявляет — using namespace UE::Insights::MemoryProfiler;
294 Если (!FMemoryProfilerManager::Get().IsValid())
296   Завершает вызов без значения
298 Объявляет — TSharedPtr<SMemoryProfilerWindow> ProfilerWindow = FMemoryProfilerManager::Get()->GetProfilerWindow();
299 Если (!ProfilerWindow.IsValid())
301   Завершает вызов без значения
304 Объявляет — FMemorySharedState& SharedState = ProfilerWindow->GetSharedState();
306 Перебор — for (const auto& MemoryRule : SharedState.GetMemoryRules())
308   Если (!TemporaryExcludedRules.Contains(MemoryRule->GetValue()))
310     Объявляет — const FString& MemoryRuleName = MemoryRule->GetShortName().ToString();
312     Вызывает OutBeautifiedNames.Add(FString::Printf(TEXT("%s"), *MemoryRuleName))
313     Вызывает OutTestCommands.Add(MemoryRuleName)
```

<a id="sym-977712"></a>

## DEFINE_LOG_CATEGORY

Source/Developer/TraceInsights/Private/Insights/Tests/FunctionalTests/TimingProfilerTests.cpp, строка 20 · prototype

```
DEFINE_LOG_CATEGORY(TimingProfilerTests)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-977713"></a>

## AnalyzeTrace

Source/Developer/TraceInsights/Private/Insights/Tests/FunctionalTests/TimingProfilerTests.cpp, строка 26 · function

```
bool AnalyzeTrace(const FString & RelativePath,FAutomationTestBase * Test)
```

AST · строки 26–31

```
28 Объявляет — FInsightsTestUtils Utils(Test);
29 Объявляет — FString AbsolutePath = FPaths::RootDir() / RelativePath;
30 Возвращает Utils.AnalyzeTrace(*AbsolutePath)
```

<a id="sym-977714"></a>

## FEnumerateTest::RunTest

Source/Developer/TraceInsights/Private/Insights/Tests/FunctionalTests/TimingProfilerTests.cpp, строка 34 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FEnumerateTest,"System.Insights.Analysis.TimingInsights.Enumerate",EAutomationTestFlags::EditorContext|EAutomationTestFlags::ProgramContext|EAutomationTestFlags::EngineFilter)bool FEnumerateTest::RunTest(const FString & Parameters)
```

AST · строки 34–57

```
36 Если (!AnalyzeTrace(TEXT("EngineTest/SourceAssets/Utrace/r424_win64_game_11590231.utrace"), this))
38   Возвращает !HasAnyErrors()
41 Объявляет — FTimingProfilerTests::FEnumerateTestParams Params;
42 Записывает в Params.Interval значение 0.01
43 Записывает в Params.NumEnumerations значение 10000
45 Объявляет — FTimingProfilerTests::FCheckValues CheckValues;
46 Вызывает FTimingProfilerTests::RunEnumerateBenchmark(Params, CheckValues)
48 Вызывает TestEqual(TEXT("SessionDuration"), CheckValues.SessionDuration, 307.0172116, 1.e-6)
49 Вызывает TestEqual(TEXT("TotalEventDuration"), CheckValues.TotalEventDuration, 680.943945, 1.e-6)
50 Вызывает TestEqual(TEXT("EventCount"), CheckValues.EventCount, 10836057ull)
51 Вызывает TestEqual(TEXT("SumDepth"), (uint64)CheckValues.SumDepth, 80030008ull)
52 Вызывает TestEqual(TEXT("SumTimerIndex"), (uint64)CheckValues.SumTimerIndex, 4137608268ull)
54 Вызывает AddInfo(FString::Printf(TEXT("Enumeration Duration: %f seconds."), CheckValues.EnumerationDuration))
56 Возвращает !HasAnyErrors()
```

<a id="sym-977715"></a>

## FEnumeratePerformanceTest::RunTest

Source/Developer/TraceInsights/Private/Insights/Tests/FunctionalTests/TimingProfilerTests.cpp, строка 60 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FEnumeratePerformanceTest,"System.Insights.Analysis.TimingInsights.EnumeratePerformance",EAutomationTestFlags::EditorContext|EAutomationTestFlags::ProgramContext|EAutomationTestFlags::EngineFilter)bool FEnumeratePerformanceTest::RunTest(const FString & Parameters)
```

AST · строки 60–93

```
62 Если (!AnalyzeTrace(TEXT("EngineTest/SourceAssets/Utrace/r425_win64_game_13649855.utrace"), this))
64   Возвращает !HasAnyErrors()
67 Объявляет — FTimingProfilerTests::FEnumerateTestParams Params;
68 Записывает в Params.Interval значение 0.01
69 Записывает в Params.NumEnumerations значение 100000
71 Объявляет — FTimingProfilerTests::FCheckValues CheckValues;
72 Вызывает FTimingProfilerTests::RunEnumerateBenchmark(Params, CheckValues)
74 Вызывает TestEqual(TEXT("SessionDuration"), CheckValues.SessionDuration, 341.073285, 1.e-6)
75 Вызывает TestEqual(TEXT("TotalEventDuration"), CheckValues.TotalEventDuration, 10912.775537, 1.e-6)
76 Вызывает TestEqual(TEXT("EventCount"), CheckValues.EventCount, 137000700ull)
77 Вызывает TestEqual(TEXT("SumDepth"), (uint64)CheckValues.SumDepth, 1134384338ull)
78 Вызывает TestEqual(TEXT("SumTimerIndex"), (uint64)CheckValues.SumTimerIndex, 3636619455ull)
80 Объявляет — const double BenchmarkBaseline = 16.0;
81 Вызывает AddInfo(FString::Printf(TEXT("Enumeration Duration: %f seconds."), CheckValues.EnumerationDuration))
83 Если (CheckValues.EnumerationDuration > 1.5 * BenchmarkBaseline)
85   Вызывает AddWarning(FString::Printf(TEXT("Enumeration duration (%f seconds) exceeded baseline by %.2f%%."), CheckValues.EnumerationDuration, CheckValues.EnumerationDuration / BenchmarkBaseline * 100.0))
87 Иначе
87   Если (CheckValues.EnumerationDuration > 1.25 * BenchmarkBaseline)
89     Вызывает AddInfo(FString::Printf(TEXT("Enumeration duration (%f seconds) exceeded baseline by %.2f%%."), CheckValues.EnumerationDuration, CheckValues.EnumerationDuration / BenchmarkBaseline * 100.0))
92 Возвращает !HasAnyErrors()
```

<a id="sym-977716"></a>

## FEnumerateFastTest::RunTest

Source/Developer/TraceInsights/Private/Insights/Tests/FunctionalTests/TimingProfilerTests.cpp, строка 96 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FEnumerateFastTest,"System.Insights.Analysis.TimingInsights.EnumerateFast",EAutomationTestFlags::EditorContext|EAutomationTestFlags::ProgramContext|EAutomationTestFlags::EngineFilter)bool FEnumerateFastTest::RunTest(const FString & Parameters)
```

AST · строки 96–119

```
98 Если (!AnalyzeTrace(TEXT("EngineTest/SourceAssets/Utrace/r423_win64_game_10478456.utrace"), this))
100   Возвращает !HasAnyErrors()
103 Объявляет — FTimingProfilerTests::FEnumerateTestParams Params;
104 Записывает в Params.Interval значение 0.01
105 Записывает в Params.NumEnumerations значение 10000
107 Объявляет — FTimingProfilerTests::FCheckValues CheckValues;
108 Вызывает FTimingProfilerTests::RunEnumerateBenchmark(Params, CheckValues)
110 Вызывает TestEqual(TEXT("SessionDuration"), CheckValues.SessionDuration, 305.232584, 1.e-6)
111 Вызывает TestEqual(TEXT("TotalEventDuration"), CheckValues.TotalEventDuration, 1647.693886, 1.e-6)
112 Вызывает TestEqual(TEXT("EventCount"), CheckValues.EventCount, 1759740ull)
113 Вызывает TestEqual(TEXT("SumDepth"), (uint64)CheckValues.SumDepth, 15189227ull)
114 Вызывает TestEqual(TEXT("SumTimerIndex"), (uint64)CheckValues.SumTimerIndex, 1241561258ull)
116 Вызывает AddInfo(FString::Printf(TEXT("Enumeration Duration: %f seconds."), CheckValues.EnumerationDuration))
118 Возвращает !HasAnyErrors()
```

<a id="sym-977717"></a>

## EnumerateEventsToFile::RunTest

Source/Developer/TraceInsights/Private/Insights/Tests/FunctionalTests/TimingProfilerTests.cpp, строка 122 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (EnumerateEventsToFile,"System.Insights.Trace.Analysis.TimingInsights.EnumerateEventsToFile",EAutomationTestFlags::EditorContext|EAutomationTestFlags::ProgramContext|EAutomationTestFlags::EngineFilter)bool EnumerateEventsToFile::RunTest(const FString & Parameters)
```

AST · строки 122–168

```
124 Если (!AnalyzeTrace(TEXT("EngineTest/SourceAssets/Utrace/r423_win64_game_10478456.utrace"), this))
126   Возвращает !HasAnyErrors()
129 Объявляет — double SessionTime = 0.0;
130 Объявляет — uint32 TimelineIndex = (uint32)-1;
132 Объявляет — TSharedPtr<const TraceServices::IAnalysisSession> Session = UE::Insights::FInsightsManager::Get()->GetSession();
133 Если (Session.IsValid())
135   Объявляет — const TraceServices::ITimingProfilerProvider* TimingProfilerProvider = TraceServices::ReadTimingProfilerProvider(*Session.Get());
136   Если (TimingProfilerProvider)
138     Объявляет — TraceServices::FAnalysisSessionReadScope SessionReadScope(*Session.Get());
140     Записывает в TimelineIndex значение FTimingProfilerTests::GetTimelineIndex(TEXT("GameThread"))
142     Вызывает AddErrorIfFalse(TimelineIndex != (uint32)-1, TEXT("Failed to get track named GameThread"))
144     Объявляет — const TraceServices::ITimingProfilerTimerReader& TimerReader = TimingProfilerProvider->GetTimerReader();
146     Объявляет — FString FilePath = FPaths::ProjectSavedDir() + TEXT("/EnumerateEventsToFile.txt");
147     Объявляет — TUniquePtr<FArchive> ArchiveWriter = TUniquePtr<FArchive>(IFileManager::Get().CreateFileWriter(*FilePath));
148     Вызывает TimingProfilerProvider->ReadTimeline(TimelineIndex, [Session, &ArchiveWriter, &TimerReader] (const TraceServices::ITimingProfilerProvider::Timeline& Timeline) { Timeline.EnumerateEvents(-1.0, Session->GetDurationSeconds() + 1.0, [&ArchiveWriter, &TimerReader] (double EventStartTime, double EventEndTime, uint32 EventDepth, const TraceServices::FTimingProfilerEvent& Event) { const TraceServices::FTimingProfilerTimer* Timer = TimerReader.GetTimer(Event.TimerIndex); (*ArchiveWriter) << FString::Printf(TEXT("%s %f %f %d\n"), Timer->Name, EventStartTime, EventEndTime, EventDepth).GetCharArray(); return TraceServices::EEventEnumerate::Continue; }); })
163     Вызывает ArchiveWriter->Close()
167 Возвращает !HasAnyErrors()
```

<a id="sym-977718"></a>

## EnumerateEventsToFile::RunTest::__anon36fa36c90102

Source/Developer/TraceInsights/Private/Insights/Tests/FunctionalTests/TimingProfilerTests.cpp, строка 151 · function

```
EnumerateEventsToFile::RunTest::__anon36fa36c90102(const TraceServices::ITimingProfilerProvider::Timeline& Timeline)
```

Лямбда AST · строки 151–161

```
149 Захват лямбды — [Session, &ArchiveWriter, &TimerReader]
152 Вызывает Timeline.EnumerateEvents(-1.0, Session->GetDurationSeconds() + 1.0, [&ArchiveWriter, &TimerReader] (double EventStartTime, double EventEndTime, uint32 EventDepth, const TraceServices::FTimingProfilerEvent& Event) { const TraceServices::FTimingProfilerTimer* Timer = TimerReader.GetTimer(Event.TimerIndex); (*ArchiveWriter) << FString::Printf(TEXT("%s %f %f %d\n"), Timer->Name, EventStartTime, EventEndTime, EventDepth).GetCharArray(); return TraceServices::EEventEnumerate::Continue; })
```

<a id="sym-977719"></a>

## EnumerateEventsToFile::RunTest::__anon36fa36c90102::__anon36fa36c90202

Source/Developer/TraceInsights/Private/Insights/Tests/FunctionalTests/TimingProfilerTests.cpp, строка 155 · function

```
EnumerateEventsToFile::RunTest::__anon36fa36c90102::__anon36fa36c90202(double EventStartTime, double EventEndTime, uint32 EventDepth, const TraceServices::FTimingProfilerEvent& Event)
```

Лямбда AST · строки 155–160

```
153 Захват лямбды — [&ArchiveWriter, &TimerReader]
156 Объявляет — const TraceServices::FTimingProfilerTimer* Timer = TimerReader.GetTimer(Event.TimerIndex);
158 Операция — (*ArchiveWriter) << FString::Printf(TEXT("%s %f %f %d\n"), Timer->Name, EventStartTime, EventEndTime, EventDepth).GetCharArray()
159 Возвращает TraceServices::EEventEnumerate::Continue
```

<a id="sym-977720"></a>

## EnumerateScopesToFile::RunTest

Source/Developer/TraceInsights/Private/Insights/Tests/FunctionalTests/TimingProfilerTests.cpp, строка 171 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (EnumerateScopesToFile,"System.Insights.Trace.Analysis.TimingInsights.EnumerateScopesToFile",EAutomationTestFlags::ProgramContext|EAutomationTestFlags::EngineFilter)bool EnumerateScopesToFile::RunTest(const FString & Parameters)
```

AST · строки 171–212

```
173 Объявляет — double SessionTime = 0.0;
174 Объявляет — uint32 TimelineIndex = (uint32)-1;
176 Объявляет — TSharedPtr<const TraceServices::IAnalysisSession> Session = UE::Insights::FInsightsManager::Get()->GetSession();
177 Если (Session.IsValid())
179   Объявляет — const TraceServices::ITimingProfilerProvider* TimingProfilerProvider = TraceServices::ReadTimingProfilerProvider(*Session.Get());
180   Если (TimingProfilerProvider)
182     Объявляет — TraceServices::FAnalysisSessionReadScope SessionReadScope(*Session.Get());
184     Записывает в TimelineIndex значение FTimingProfilerTests::GetTimelineIndex(TEXT("GameThread"))
186     Вызывает AddErrorIfFalse(TimelineIndex != (uint32)-1, TEXT("Failed to get track named GameThread"))
188     Объявляет — const TraceServices::ITimingProfilerTimerReader& TimerReader = TimingProfilerProvider->GetTimerReader();
190     Объявляет — FString FilePath = FPaths::ProjectSavedDir() + TEXT("/EnumerateScopesToFile.txt");
191     Объявляет — TUniquePtr<FArchive> ArchiveWriter = TUniquePtr<FArchive>(IFileManager::Get().CreateFileWriter(*FilePath));
192     Вызывает TimingProfilerProvider->ReadTimeline(TimelineIndex, [Session, &ArchiveWriter, &TimerReader] (const TraceServices::ITimingProfilerProvider::Timeline& Timeline) { Timeline.EnumerateEvents(-1.0, Session->GetDurationSeconds() + 1.0, [&ArchiveWriter, &TimerReader] (bool bStart, double Time, const TraceServices::FTimingProfilerEvent& Event) { const TraceServices::FTimingProfilerTimer* Timer = TimerReader.GetTimer(Event.TimerIndex); (*ArchiveWriter) << FString::Printf(TEXT("%s %d %f\n"), Timer->Name, (int32)bStart, Time).GetCharArray(); return TraceServices::EEventEnumerate::Continue; }); })
207     Вызывает ArchiveWriter->Close()
211 Возвращает !HasAnyErrors()
```

<a id="sym-977721"></a>

## EnumerateScopesToFile::RunTest::__anon36fa36c90302

Source/Developer/TraceInsights/Private/Insights/Tests/FunctionalTests/TimingProfilerTests.cpp, строка 195 · function

```
EnumerateScopesToFile::RunTest::__anon36fa36c90302(const TraceServices::ITimingProfilerProvider::Timeline& Timeline)
```

Лямбда AST · строки 195–205

```
193 Захват лямбды — [Session, &ArchiveWriter, &TimerReader]
196 Вызывает Timeline.EnumerateEvents(-1.0, Session->GetDurationSeconds() + 1.0, [&ArchiveWriter, &TimerReader] (bool bStart, double Time, const TraceServices::FTimingProfilerEvent& Event) { const TraceServices::FTimingProfilerTimer* Timer = TimerReader.GetTimer(Event.TimerIndex); (*ArchiveWriter) << FString::Printf(TEXT("%s %d %f\n"), Timer->Name, (int32)bStart, Time).GetCharArray(); return TraceServices::EEventEnumerate::Continue; })
```

<a id="sym-977722"></a>

## EnumerateScopesToFile::RunTest::__anon36fa36c90302::__anon36fa36c90402

Source/Developer/TraceInsights/Private/Insights/Tests/FunctionalTests/TimingProfilerTests.cpp, строка 199 · function

```
EnumerateScopesToFile::RunTest::__anon36fa36c90302::__anon36fa36c90402(bool bStart, double Time, const TraceServices::FTimingProfilerEvent& Event)
```

Лямбда AST · строки 199–204

```
197 Захват лямбды — [&ArchiveWriter, &TimerReader]
200 Объявляет — const TraceServices::FTimingProfilerTimer* Timer = TimerReader.GetTimer(Event.TimerIndex);
202 Операция — (*ArchiveWriter) << FString::Printf(TEXT("%s %d %f\n"), Timer->Name, (int32)bStart, Time).GetCharArray()
203 Возвращает TraceServices::EEventEnumerate::Continue
```

<a id="sym-977723"></a>

## InsightsEnumerate10K::RunTest

Source/Developer/TraceInsights/Private/Insights/Tests/FunctionalTests/TimingProfilerTests.cpp, строка 215 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (InsightsEnumerate10K,"System.Insights.Trace.Analysis.TimingInsights.Enumerate10K",EAutomationTestFlags::ProgramContext|EAutomationTestFlags::EngineFilter)bool InsightsEnumerate10K::RunTest(const FString & Parameters)
```

AST · строки 215–225

```
217 Объявляет — FTimingProfilerTests::FEnumerateTestParams Params;
218 Записывает в Params.Interval значение 0.01
219 Записывает в Params.NumEnumerations значение 10000
221 Объявляет — FTimingProfilerTests::FCheckValues CheckValues;
222 Вызывает FTimingProfilerTests::RunEnumerateBenchmark(Params, CheckValues)
224 Возвращает !HasAnyErrors()
```

<a id="sym-977724"></a>

## InsightsEnumerate100K::RunTest

Source/Developer/TraceInsights/Private/Insights/Tests/FunctionalTests/TimingProfilerTests.cpp, строка 228 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (InsightsEnumerate100K,"System.Insights.Trace.Analysis.TimingInsights.Enumerate100K",EAutomationTestFlags::ProgramContext|EAutomationTestFlags::EngineFilter)bool InsightsEnumerate100K::RunTest(const FString & Parameters)
```

AST · строки 228–238

```
230 Объявляет — FTimingProfilerTests::FEnumerateTestParams Params;
231 Записывает в Params.Interval значение 0.01
232 Записывает в Params.NumEnumerations значение 100000
234 Объявляет — FTimingProfilerTests::FCheckValues CheckValues;
235 Вызывает FTimingProfilerTests::RunEnumerateBenchmark(Params, CheckValues)
237 Возвращает !HasAnyErrors()
```

<a id="sym-977725"></a>

## EnumerateByEndTimeAsyncAllTracks::RunTest

Source/Developer/TraceInsights/Private/Insights/Tests/FunctionalTests/TimingProfilerTests.cpp, строка 241 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (EnumerateByEndTimeAsyncAllTracks,"System.Insights.Trace.Analysis.TimingInsights.EnumerateByEndTimeAsyncAllTracks",EAutomationTestFlags::ProgramContext|EAutomationTestFlags::EngineFilter)bool EnumerateByEndTimeAsyncAllTracks::RunTest(const FString & Parameters)
```

AST · строки 241–251

```
243 Объявляет — FTimingProfilerTests::FEnumerateTestParams Params;
244 Записывает в Params.Interval значение 24.0 * 3600
245 Записывает в Params.NumEnumerations значение 1
246 Записывает в Params.SortOrder значение TraceServices::EEventSortOrder::ByEndTime
248 Вызывает FTimingProfilerTests::RunEnumerateSyncAsyncComparisonTest(*this, Params, false)
250 Возвращает !HasAnyErrors()
```

<a id="sym-977726"></a>

## EnumerateByEndTimeAsyncGameThreadTrack::RunTest

Source/Developer/TraceInsights/Private/Insights/Tests/FunctionalTests/TimingProfilerTests.cpp, строка 254 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (EnumerateByEndTimeAsyncGameThreadTrack,"System.Insights.Trace.Analysis.TimingInsights.EnumerateByEndTimeAsyncGameThreadTrack",EAutomationTestFlags::ProgramContext|EAutomationTestFlags::EngineFilter)bool EnumerateByEndTimeAsyncGameThreadTrack::RunTest(const FString & Parameters)
```

AST · строки 254–264

```
256 Объявляет — FTimingProfilerTests::FEnumerateTestParams Params;
257 Записывает в Params.Interval значение 24.0 * 3600
258 Записывает в Params.NumEnumerations значение 1
259 Записывает в Params.SortOrder значение TraceServices::EEventSortOrder::ByEndTime
261 Вызывает FTimingProfilerTests::RunEnumerateSyncAsyncComparisonTest(*this, Params, true)
263 Возвращает !HasAnyErrors()
```

<a id="sym-977727"></a>

## EnumerateByEndTimeAllTracks10sIntervals::RunTest

Source/Developer/TraceInsights/Private/Insights/Tests/FunctionalTests/TimingProfilerTests.cpp, строка 267 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (EnumerateByEndTimeAllTracks10sIntervals,"System.Insights.Trace.Analysis.TimingInsights.EnumerateByEndTimeAllTracks10sIntervals",EAutomationTestFlags::ProgramContext|EAutomationTestFlags::EngineFilter)bool EnumerateByEndTimeAllTracks10sIntervals::RunTest(const FString & Parameters)
```

AST · строки 267–277

```
269 Объявляет — FTimingProfilerTests::FEnumerateTestParams Params;
270 Записывает в Params.Interval значение 10.0
271 Записывает в Params.NumEnumerations значение 100
272 Записывает в Params.SortOrder значение TraceServices::EEventSortOrder::ByEndTime
274 Вызывает FTimingProfilerTests::RunEnumerateSyncAsyncComparisonTest(*this, Params, false)
276 Возвращает !HasAnyErrors()
```

<a id="sym-977728"></a>

## EnumerateByEndTimeAllTracks5sIntervals::RunTest

Source/Developer/TraceInsights/Private/Insights/Tests/FunctionalTests/TimingProfilerTests.cpp, строка 280 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (EnumerateByEndTimeAllTracks5sIntervals,"System.Insights.Trace.Analysis.TimingInsights.EnumerateByEndTimeAllTracks5sIntervals",EAutomationTestFlags::ProgramContext|EAutomationTestFlags::EngineFilter)bool EnumerateByEndTimeAllTracks5sIntervals::RunTest(const FString & Parameters)
```

AST · строки 280–290

```
282 Объявляет — FTimingProfilerTests::FEnumerateTestParams Params;
283 Записывает в Params.Interval значение 5.0
284 Записывает в Params.NumEnumerations значение 200
285 Записывает в Params.SortOrder значение TraceServices::EEventSortOrder::ByEndTime
287 Вызывает FTimingProfilerTests::RunEnumerateSyncAsyncComparisonTest(*this, Params, false)
289 Возвращает !HasAnyErrors()
```

<a id="sym-977729"></a>

## EnumerateByStartTimeAsyncAllTracks::RunTest

Source/Developer/TraceInsights/Private/Insights/Tests/FunctionalTests/TimingProfilerTests.cpp, строка 297 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (EnumerateByStartTimeAsyncAllTracks,"System.Insights.Trace.Analysis.TimingInsights.EnumerateByStartTimeAsyncAllTracks",EAutomationTestFlags::ProgramContext|EAutomationTestFlags::EngineFilter)bool EnumerateByStartTimeAsyncAllTracks::RunTest(const FString & Parameters)
```

AST · строки 297–307

```
299 Объявляет — FTimingProfilerTests::FEnumerateTestParams Params;
300 Записывает в Params.Interval значение 24.0 * 3600
301 Записывает в Params.NumEnumerations значение 1
302 Записывает в Params.SortOrder значение TraceServices::EEventSortOrder::ByStartTime
304 Вызывает FTimingProfilerTests::RunEnumerateSyncAsyncComparisonTest(*this, Params, false)
306 Возвращает !HasAnyErrors()
```

<a id="sym-977730"></a>

## EnumerateByStartTimeAsyncGameThreadTrack::RunTest

Source/Developer/TraceInsights/Private/Insights/Tests/FunctionalTests/TimingProfilerTests.cpp, строка 310 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (EnumerateByStartTimeAsyncGameThreadTrack,"System.Insights.Trace.Analysis.TimingInsights.EnumerateByStartTimeAsyncGameThreadTrack",EAutomationTestFlags::ProgramContext|EAutomationTestFlags::EngineFilter)bool EnumerateByStartTimeAsyncGameThreadTrack::RunTest(const FString & Parameters)
```

AST · строки 310–320

```
312 Объявляет — FTimingProfilerTests::FEnumerateTestParams Params;
313 Записывает в Params.Interval значение 24.0 * 3600
314 Записывает в Params.NumEnumerations значение 1
315 Записывает в Params.SortOrder значение TraceServices::EEventSortOrder::ByStartTime
317 Вызывает FTimingProfilerTests::RunEnumerateSyncAsyncComparisonTest(*this, Params, true)
319 Возвращает !HasAnyErrors()
```

<a id="sym-977731"></a>

## EnumerateByStartTimeAllTracks10sIntervals::RunTest

Source/Developer/TraceInsights/Private/Insights/Tests/FunctionalTests/TimingProfilerTests.cpp, строка 323 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (EnumerateByStartTimeAllTracks10sIntervals,"System.Insights.Trace.Analysis.TimingInsights.EnumerateByStartTimeAllTracks10sIntervals",EAutomationTestFlags::ProgramContext|EAutomationTestFlags::EngineFilter)bool EnumerateByStartTimeAllTracks10sIntervals::RunTest(const FString & Parameters)
```

AST · строки 323–333

```
325 Объявляет — FTimingProfilerTests::FEnumerateTestParams Params;
326 Записывает в Params.Interval значение 10.0
327 Записывает в Params.NumEnumerations значение 100
328 Записывает в Params.SortOrder значение TraceServices::EEventSortOrder::ByStartTime
330 Вызывает FTimingProfilerTests::RunEnumerateSyncAsyncComparisonTest(*this, Params, false)
332 Возвращает !HasAnyErrors()
```

<a id="sym-977732"></a>

## EnumerateByStartTimeAllTracks5sIntervals::RunTest

Source/Developer/TraceInsights/Private/Insights/Tests/FunctionalTests/TimingProfilerTests.cpp, строка 336 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (EnumerateByStartTimeAllTracks5sIntervals,"System.Insights.Trace.Analysis.TimingInsights.EnumerateByStartTimeAllTracks5sIntervals",EAutomationTestFlags::ProgramContext|EAutomationTestFlags::EngineFilter)bool EnumerateByStartTimeAllTracks5sIntervals::RunTest(const FString & Parameters)
```

AST · строки 336–346

```
338 Объявляет — FTimingProfilerTests::FEnumerateTestParams Params;
339 Записывает в Params.Interval значение 5.0
340 Записывает в Params.NumEnumerations значение 200
341 Записывает в Params.SortOrder значение TraceServices::EEventSortOrder::ByStartTime
343 Вызывает FTimingProfilerTests::RunEnumerateSyncAsyncComparisonTest(*this, Params, false)
345 Возвращает !HasAnyErrors()
```

<a id="sym-977733"></a>

## FTimingProfilerTests::RunEnumerateBenchmark

Source/Developer/TraceInsights/Private/Insights/Tests/FunctionalTests/TimingProfilerTests.cpp, строка 349 · function

```
void FTimingProfilerTests::RunEnumerateBenchmark(const FEnumerateTestParams & InParams,FCheckValues & OutCheckValues)
```

AST · строки 349–405

```
351 Вызывает UE_LOGF(TimingProfilerTests, Log, "RUNNING BENCHMARK...")
353 Объявляет — UE::Insights::FStopwatch Stopwatch;
354 Вызывает Stopwatch.Start()
356 Объявляет — double SessionTime = 0.0;
357 Объявляет — uint32 TimelineIndex = (uint32)-1;
359 Объявляет — TSharedPtr<const TraceServices::IAnalysisSession> Session = UE::Insights::FInsightsManager::Get()->GetSession();
360 Если (Session.IsValid())
362   Объявляет — const TraceServices::ITimingProfilerProvider* TimingProfilerProvider = TraceServices::ReadTimingProfilerProvider(*Session.Get());
363   Если (TimingProfilerProvider)
365     Объявляет — TraceServices::FAnalysisSessionReadScope SessionReadScope(*Session.Get());
367     Записывает в SessionTime значение Session->GetDurationSeconds()
368     Записывает в OutCheckValues.SessionDuration значение SessionTime
370     Объявляет — const double TimeIncrement = SessionTime / static_cast<double>(InParams.NumEnumerations);
372     Записывает в TimelineIndex значение GetTimelineIndex(TEXT("GameThread"))
374     Вызывает TimingProfilerProvider->ReadTimeline(TimelineIndex, [&OutCheckValues, &InParams, TimeIncrement] (const TraceServices::ITimingProfilerProvider::Timeline& Timeline) { double Time = 0.0; for (int32 Index = 0; Index < InParams.NumEnumerations; ++Index) { Timeline.EnumerateEvents(Time, Time + InParams.Interval, [&OutCheckValues] (double EventStartTime, double EventEndTime, uint32 EventDepth, const TraceServices::FTimingProfilerEvent& Event) { EventEndTime = FMath::Min(EventEndTime, OutCheckValues.SessionDuration); OutCheckValues.TotalEventDuration += EventEndTime - EventStartTime; ++OutCheckValues.EventCount; OutCheckValues.SumDepth += EventDepth; OutCheckValues.SumTimerIndex += Event.TimerIndex; return TraceServices::EEventEnumerate::Continue; }); Time += TimeIncrement; } })
399 Вызывает Stopwatch.Stop()
400 Записывает в OutCheckValues.EnumerationDuration значение Stopwatch.GetAccumulatedTime()
401 Вызывает UE_LOGF(TimingProfilerTests, Log, "BENCHMARK RESULT: %f seconds", OutCheckValues.EnumerationDuration)
402 Вызывает UE_LOGF(TimingProfilerTests, Log, "SessionTime: %f seconds", SessionTime)
403 Вызывает UE_LOGF(TimingProfilerTests, Log, "TimelineIndex: %u", TimelineIndex)
404 Вызывает UE_LOGF(TimingProfilerTests, Log, "Check Values: %f %llu %u %u", OutCheckValues.TotalEventDuration, OutCheckValues.EventCount, OutCheckValues.SumDepth, OutCheckValues.SumTimerIndex)
```

<a id="sym-977734"></a>

## FTimingProfilerTests::RunEnumerateBenchmark::__anon36fa36c90502

Source/Developer/TraceInsights/Private/Insights/Tests/FunctionalTests/TimingProfilerTests.cpp, строка 377 · function

```
FTimingProfilerTests::RunEnumerateBenchmark::__anon36fa36c90502(const TraceServices::ITimingProfilerProvider::Timeline& Timeline)
```

Лямбда AST · строки 377–395

```
375 Захват лямбды — [&OutCheckValues, &InParams, TimeIncrement]
378 Объявляет — double Time = 0.0;
379 Цикл — for (int32 Index = 0; Index < InParams.NumEnumerations; ++Index)
381   Вызывает Timeline.EnumerateEvents(Time, Time + InParams.Interval, [&OutCheckValues] (double EventStartTime, double EventEndTime, uint32 EventDepth, const TraceServices::FTimingProfilerEvent& Event) { EventEndTime = FMath::Min(EventEndTime, OutCheckValues.SessionDuration); OutCheckValues.TotalEventDuration += EventEndTime - EventStartTime; ++OutCheckValues.EventCount; OutCheckValues.SumDepth += EventDepth; OutCheckValues.SumTimerIndex += Event.TimerIndex; return TraceServices::EEventEnumerate::Continue; })
393   Обновляет Time операцией += с TimeIncrement
```

<a id="sym-977735"></a>

## FTimingProfilerTests::RunEnumerateBenchmark::__anon36fa36c90502::__anon36fa36c90602

Source/Developer/TraceInsights/Private/Insights/Tests/FunctionalTests/TimingProfilerTests.cpp, строка 384 · function

```
FTimingProfilerTests::RunEnumerateBenchmark::__anon36fa36c90502::__anon36fa36c90602(double EventStartTime, double EventEndTime, uint32 EventDepth, const TraceServices::FTimingProfilerEvent& Event)
```

Лямбда AST · строки 384–391

```
382 Захват лямбды — [&OutCheckValues]
385 Записывает в EventEndTime значение FMath::Min(EventEndTime, OutCheckValues.SessionDuration)
386 Обновляет OutCheckValues.TotalEventDuration операцией += с EventEndTime - EventStartTime
387 Операция — ++OutCheckValues.EventCount
388 Обновляет OutCheckValues.SumDepth операцией += с EventDepth
389 Обновляет OutCheckValues.SumTimerIndex операцией += с Event.TimerIndex
390 Возвращает TraceServices::EEventEnumerate::Continue
```

<a id="sym-977736"></a>

## FTimingProfilerTests::RunEnumerateAsyncBenchmark

Source/Developer/TraceInsights/Private/Insights/Tests/FunctionalTests/TimingProfilerTests.cpp, строка 407 · function

```
void FTimingProfilerTests::RunEnumerateAsyncBenchmark(const FEnumerateTestParams & InParams,FCheckValues & OutCheckValues)
```

AST · строки 407–485

```
409 Вызывает UE_LOGF(TimingProfilerTests, Log, "RUNNING ASYNC ENUMERATE BENCHMARK...")
411 Объявляет — UE::Insights::FStopwatch Stopwatch;
412 Вызывает Stopwatch.Start()
414 Объявляет — double SessionTime = 0.0;
415 Объявляет — uint32 TimelineIndex = (uint32)-1;
417 Объявляет — TSharedPtr<const TraceServices::IAnalysisSession> Session = UE::Insights::FInsightsManager::Get()->GetSession();
418 Если (Session.IsValid())
420   Объявляет — const TraceServices::ITimingProfilerProvider* TimingProfilerProvider = TraceServices::ReadTimingProfilerProvider(*Session.Get());
421   Если (TimingProfilerProvider)
423     Объявляет — TraceServices::FAnalysisSessionReadScope SessionReadScope(*Session.Get());
425     Записывает в SessionTime значение Session->GetDurationSeconds()
426     Записывает в OutCheckValues.SessionDuration значение SessionTime
428     Объявляет — const double TimeIncrement = SessionTime / static_cast<double>(InParams.NumEnumerations);
430     Записывает в TimelineIndex значение GetTimelineIndex(TEXT("GameThread"))
432     Объявляет — TArray<FCheckValues> TaskCheckValues;
434     Вызывает TimingProfilerProvider->ReadTimeline(TimelineIndex, [SessionTime, &InParams, TimeIncrement, &TaskCheckValues] (const TraceServices::ITimingProfilerProvider::Timeline& Timeline) { double Time = 0.0; for (int32 Index = 0; Index < InParams.NumEnumerations; ++Index) { TraceServices::ITimeline<TraceServices::FTimingProfilerEvent>::EnumerateAsyncParams Params; Params.IntervalStart = Time; Params.IntervalEnd = Time + InParams.Interval; Params.Resolution = 0.0; Params.SortOrder = InParams.SortOrder; Params.SetupCallback = [&TaskCheckValues](uint32 NumTasks) { TaskCheckValues.AddDefaulted(NumTasks); }; Params.EventRangeCallback = [&TaskCheckValues, SessionTime] (double EventStartTime, double EventEndTime, uint32 EventDepth, const TraceServices::FTimingProfilerEvent& Event, uint32 TaskIndex) { EventEndTime = FMath::Min(EventEndTime, SessionTime); TaskCheckValues[TaskIndex].TotalEventDuration += EventEndTime - EventStartTime; ++TaskCheckValues[TaskIndex].EventCount; TaskCheckValues[TaskIndex].SumDepth += EventDepth; TaskCheckValues[TaskIndex].SumTimerIndex += Event.TimerIndex; return TraceServices::EEventEnumerate::Continue; }; Timeline.EnumerateEventsDownSampledAsync(Params); Time += TimeIncrement; } })
469     Перебор — for (auto& CheckValues : TaskCheckValues)
471       Обновляет OutCheckValues.TotalEventDuration операцией += с CheckValues.TotalEventDuration
472       Обновляет OutCheckValues.EventCount операцией += с CheckValues.EventCount
473       Обновляет OutCheckValues.SumDepth операцией += с CheckValues.SumDepth
474       Обновляет OutCheckValues.SumTimerIndex операцией += с CheckValues.SumTimerIndex
479 Вызывает Stopwatch.Stop()
480 Записывает в OutCheckValues.EnumerationDuration значение Stopwatch.GetAccumulatedTime()
481 Вызывает UE_LOGF(TimingProfilerTests, Log, "ASYNC ENUMERATE BENCHMARK RESULT: %f seconds", OutCheckValues.EnumerationDuration)
482 Вызывает UE_LOGF(TimingProfilerTests, Log, "SessionTime: %f seconds", SessionTime)
483 Вызывает UE_LOGF(TimingProfilerTests, Log, "TimelineIndex: %u", TimelineIndex)
484 Вызывает UE_LOGF(TimingProfilerTests, Log, "Check Values: %f %llu %u %u", OutCheckValues.TotalEventDuration, OutCheckValues.EventCount, OutCheckValues.SumDepth, OutCheckValues.SumTimerIndex)
```

<a id="sym-977737"></a>

## FTimingProfilerTests::RunEnumerateAsyncBenchmark::__anon36fa36c90702

Source/Developer/TraceInsights/Private/Insights/Tests/FunctionalTests/TimingProfilerTests.cpp, строка 437 · function

```
FTimingProfilerTests::RunEnumerateAsyncBenchmark::__anon36fa36c90702(const TraceServices::ITimingProfilerProvider::Timeline& Timeline)
```

Лямбда AST · строки 437–467

```
435 Захват лямбды — [SessionTime, &InParams, TimeIncrement, &TaskCheckValues]
438 Объявляет — double Time = 0.0;
439 Цикл — for (int32 Index = 0; Index < InParams.NumEnumerations; ++Index)
441   Объявляет — TraceServices::ITimeline<TraceServices::FTimingProfilerEvent>::EnumerateAsyncParams Params;
442   Записывает в Params.IntervalStart значение Time
443   Записывает в Params.IntervalEnd значение Time + InParams.Interval
444   Записывает в Params.Resolution значение 0.0
445   Записывает в Params.SortOrder значение InParams.SortOrder
446   Записывает в Params.SetupCallback значение [&TaskCheckValues](uint32 NumTasks) { TaskCheckValues.AddDefaulted(NumTasks); }
451   Записывает в Params.EventRangeCallback значение [&TaskCheckValues, SessionTime] (double EventStartTime, double EventEndTime, uint32 EventDepth, const TraceServices::FTimingProfilerEvent& Event, uint32 TaskIndex) { EventEndTime = FMath::Min(EventEndTime, SessionTime); TaskCheckValues[TaskIndex].TotalEventDuration += EventEndTime - EventStartTime; ++TaskCheckValues[TaskIndex].EventCount; TaskCheckValues[TaskIndex].SumDepth += EventDepth; TaskCheckValues[TaskIndex].SumTimerIndex += Event.TimerIndex; return TraceServices::EEventEnumerate::Continue; }
463   Вызывает Timeline.EnumerateEventsDownSampledAsync(Params)
465   Обновляет Time операцией += с TimeIncrement
```

<a id="sym-977738"></a>

## FTimingProfilerTests::RunEnumerateAsyncBenchmark::__anon36fa36c90702::__anon36fa36c90802

Source/Developer/TraceInsights/Private/Insights/Tests/FunctionalTests/TimingProfilerTests.cpp, строка 448 · function

```
FTimingProfilerTests::RunEnumerateAsyncBenchmark::__anon36fa36c90702::__anon36fa36c90802(uint32 NumTasks)
```

Лямбда AST · строки 448–450

```
447 Захват лямбды — [&TaskCheckValues]
449 Вызывает TaskCheckValues.AddDefaulted(NumTasks)
```

<a id="sym-977739"></a>

## FTimingProfilerTests::RunEnumerateAsyncBenchmark::__anon36fa36c90702::__anon36fa36c90902

Source/Developer/TraceInsights/Private/Insights/Tests/FunctionalTests/TimingProfilerTests.cpp, строка 454 · function

```
FTimingProfilerTests::RunEnumerateAsyncBenchmark::__anon36fa36c90702::__anon36fa36c90902(double EventStartTime, double EventEndTime, uint32 EventDepth, const TraceServices::FTimingProfilerEvent& Event, uint32 TaskIndex)
```

Лямбда AST · строки 454–461

```
452 Захват лямбды — [&TaskCheckValues, SessionTime]
455 Записывает в EventEndTime значение FMath::Min(EventEndTime, SessionTime)
456 Обновляет TaskCheckValues[TaskIndex].TotalEventDuration операцией += с EventEndTime - EventStartTime
457 Операция — ++TaskCheckValues[TaskIndex].EventCount
458 Обновляет TaskCheckValues[TaskIndex].SumDepth операцией += с EventDepth
459 Обновляет TaskCheckValues[TaskIndex].SumTimerIndex операцией += с Event.TimerIndex
460 Возвращает TraceServices::EEventEnumerate::Continue
```

<a id="sym-977740"></a>

## FTimingProfilerTests::RunEnumerateAllTracksBenchmark

Source/Developer/TraceInsights/Private/Insights/Tests/FunctionalTests/TimingProfilerTests.cpp, строка 487 · function

```
void FTimingProfilerTests::RunEnumerateAllTracksBenchmark(const FEnumerateTestParams & InParams,FCheckValues & OutCheckValues)
```

AST · строки 487–549

```
489 Вызывает UE_LOGF(TimingProfilerTests, Log, "RUNNING ENUMERATE ALL TRACKS BENCHMARK...")
491 Объявляет — UE::Insights::FStopwatch Stopwatch;
492 Вызывает Stopwatch.Start()
494 Объявляет — double SessionTime = 0.0;
495 Объявляет — uint32 TimelineIndex = (uint32)-1;
497 Объявляет — TSharedPtr<const TraceServices::IAnalysisSession> Session = UE::Insights::FInsightsManager::Get()->GetSession();
498 Если (Session.IsValid())
500   Объявляет — const TraceServices::ITimingProfilerProvider* TimingProfilerProvider = TraceServices::ReadTimingProfilerProvider(*Session.Get());
501   Если (TimingProfilerProvider)
503     Объявляет — TraceServices::FAnalysisSessionReadScope SessionReadScope(*Session.Get());
505     Записывает в SessionTime значение Session->GetDurationSeconds()
506     Записывает в OutCheckValues.SessionDuration значение SessionTime
508     Объявляет — const double TimeIncrement = SessionTime / static_cast<double>(InParams.NumEnumerations);
510     Объявляет — const TraceServices::IThreadProvider& ThreadProvider = TraceServices::ReadThreadProvider(*Session.Get());
511     Вызывает ThreadProvider.EnumerateThreads( [&TimelineIndex, TimingProfilerProvider, &OutCheckValues, &InParams, TimeIncrement] (const TraceServices::FThreadInfo& ThreadInfo) { TimingProfilerProvider->GetCpuThreadTimelineIndex(ThreadInfo.Id, TimelineIndex); TimingProfilerProvider->ReadTimeline(TimelineIndex, [&OutCheckValues, &InParams, TimeIncrement] (const TraceServices::ITimingProfilerProvider::Timeline& Timeline) { double Time = 0.0; for (int32 Index = 0; Index < InParams.NumEnumerations; ++Index) { Timeline.EnumerateEvents(Time, Time + InParams.Interval, [&OutCheckValues] (double EventStartTime, double EventEndTime, uint32 EventDepth, const TraceServices::FTimingProfilerEvent& Event) { EventEndTime = FMath::Min(EventEndTime, OutCheckValues.SessionDuration); OutCheckValues.TotalEventDuration += EventEndTime - EventStartTime; ++OutCheckValues.EventCount; OutCheckValues.SumDepth += EventDepth; OutCheckValues.SumTimerIndex += Event.TimerIndex; return TraceServices::EEventEnumerate::Continue; }); Time += TimeIncrement; } }); })
543 Вызывает Stopwatch.Stop()
544 Записывает в OutCheckValues.EnumerationDuration значение Stopwatch.GetAccumulatedTime()
545 Вызывает UE_LOGF(TimingProfilerTests, Log, "ENUMERATE ALL TRACKS BENCHMARK RESULT: %f seconds", OutCheckValues.EnumerationDuration)
546 Вызывает UE_LOGF(TimingProfilerTests, Log, "SessionTime: %f seconds", SessionTime)
547 Вызывает UE_LOGF(TimingProfilerTests, Log, "TimelineIndex: %u", TimelineIndex)
548 Вызывает UE_LOGF(TimingProfilerTests, Log, "Check Values: %f %llu %u %u", OutCheckValues.TotalEventDuration, OutCheckValues.EventCount, OutCheckValues.SumDepth, OutCheckValues.SumTimerIndex)
```

<a id="sym-977741"></a>

## FTimingProfilerTests::RunEnumerateAllTracksBenchmark::__anon36fa36c90a02

Source/Developer/TraceInsights/Private/Insights/Tests/FunctionalTests/TimingProfilerTests.cpp, строка 514 · function

```
FTimingProfilerTests::RunEnumerateAllTracksBenchmark::__anon36fa36c90a02(const TraceServices::FThreadInfo& ThreadInfo)
```

Лямбда AST · строки 514–539

```
512 Захват лямбды — [&TimelineIndex, TimingProfilerProvider, &OutCheckValues, &InParams, TimeIncrement]
515 Вызывает TimingProfilerProvider->GetCpuThreadTimelineIndex(ThreadInfo.Id, TimelineIndex)
517 Вызывает TimingProfilerProvider->ReadTimeline(TimelineIndex, [&OutCheckValues, &InParams, TimeIncrement] (const TraceServices::ITimingProfilerProvider::Timeline& Timeline) { double Time = 0.0; for (int32 Index = 0; Index < InParams.NumEnumerations; ++Index) { Timeline.EnumerateEvents(Time, Time + InParams.Interval, [&OutCheckValues] (double EventStartTime, double EventEndTime, uint32 EventDepth, const TraceServices::FTimingProfilerEvent& Event) { EventEndTime = FMath::Min(EventEndTime, OutCheckValues.SessionDuration); OutCheckValues.TotalEventDuration += EventEndTime - EventStartTime; ++OutCheckValues.EventCount; OutCheckValues.SumDepth += EventDepth; OutCheckValues.SumTimerIndex += Event.TimerIndex; return TraceServices::EEventEnumerate::Continue; }); Time += TimeIncrement; } })
```

<a id="sym-977742"></a>

## FTimingProfilerTests::RunEnumerateAllTracksBenchmark::__anon36fa36c90a02::__anon36fa36c90b02

Source/Developer/TraceInsights/Private/Insights/Tests/FunctionalTests/TimingProfilerTests.cpp, строка 520 · function

```
FTimingProfilerTests::RunEnumerateAllTracksBenchmark::__anon36fa36c90a02::__anon36fa36c90b02(const TraceServices::ITimingProfilerProvider::Timeline& Timeline)
```

Лямбда AST · строки 520–538

```
518 Захват лямбды — [&OutCheckValues, &InParams, TimeIncrement]
521 Объявляет — double Time = 0.0;
522 Цикл — for (int32 Index = 0; Index < InParams.NumEnumerations; ++Index)
524   Вызывает Timeline.EnumerateEvents(Time, Time + InParams.Interval, [&OutCheckValues] (double EventStartTime, double EventEndTime, uint32 EventDepth, const TraceServices::FTimingProfilerEvent& Event) { EventEndTime = FMath::Min(EventEndTime, OutCheckValues.SessionDuration); OutCheckValues.TotalEventDuration += EventEndTime - EventStartTime; ++OutCheckValues.EventCount; OutCheckValues.SumDepth += EventDepth; OutCheckValues.SumTimerIndex += Event.TimerIndex; return TraceServices::EEventEnumerate::Continue; })
536   Обновляет Time операцией += с TimeIncrement
```

<a id="sym-977743"></a>

## FTimingProfilerTests::RunEnumerateAllTracksBenchmark::__anon36fa36c90a02::__anon36fa36c90b02::__anon36fa36c90c02

Source/Developer/TraceInsights/Private/Insights/Tests/FunctionalTests/TimingProfilerTests.cpp, строка 527 · function

```
FTimingProfilerTests::RunEnumerateAllTracksBenchmark::__anon36fa36c90a02::__anon36fa36c90b02::__anon36fa36c90c02(double EventStartTime, double EventEndTime, uint32 EventDepth, const TraceServices::FTimingProfilerEvent& Event)
```

Лямбда AST · строки 527–534

```
525 Захват лямбды — [&OutCheckValues]
528 Записывает в EventEndTime значение FMath::Min(EventEndTime, OutCheckValues.SessionDuration)
529 Обновляет OutCheckValues.TotalEventDuration операцией += с EventEndTime - EventStartTime
530 Операция — ++OutCheckValues.EventCount
531 Обновляет OutCheckValues.SumDepth операцией += с EventDepth
532 Обновляет OutCheckValues.SumTimerIndex операцией += с Event.TimerIndex
533 Возвращает TraceServices::EEventEnumerate::Continue
```

<a id="sym-977744"></a>

## FTimingProfilerTests::RunEnumerateAsyncAllTracksBenchmark

Source/Developer/TraceInsights/Private/Insights/Tests/FunctionalTests/TimingProfilerTests.cpp, строка 551 · function

```
void FTimingProfilerTests::RunEnumerateAsyncAllTracksBenchmark(const FEnumerateTestParams & InParams,FCheckValues & OutCheckValues)
```

AST · строки 551–636

```
553 Вызывает UE_LOGF(TimingProfilerTests, Log, "RUNNING ASYNC ENUMERATE ALL TRACKS BENCHMARK...")
555 Объявляет — UE::Insights::FStopwatch Stopwatch;
556 Вызывает Stopwatch.Start()
558 Объявляет — double SessionTime = 0.0;
559 Объявляет — uint32 TimelineIndex = (uint32)-1;
561 Объявляет — TSharedPtr<const TraceServices::IAnalysisSession> Session = UE::Insights::FInsightsManager::Get()->GetSession();
562 Если (Session.IsValid())
564   Объявляет — const TraceServices::ITimingProfilerProvider* TimingProfilerProvider = TraceServices::ReadTimingProfilerProvider(*Session.Get());
565   Если (TimingProfilerProvider)
567     Объявляет — TraceServices::FAnalysisSessionReadScope SessionReadScope(*Session.Get());
569     Записывает в SessionTime значение Session->GetDurationSeconds()
570     Записывает в OutCheckValues.SessionDuration значение SessionTime
572     Объявляет — const double TimeIncrement = SessionTime / static_cast<double>(InParams.NumEnumerations);
574     Объявляет — TArray<FCheckValues> TaskCheckValues;
576     Объявляет — const TraceServices::IThreadProvider& ThreadProvider = TraceServices::ReadThreadProvider(*Session.Get());
577     Вызывает ThreadProvider.EnumerateThreads( [&TimelineIndex, TimingProfilerProvider, &OutCheckValues, &InParams, TimeIncrement, &TaskCheckValues] (const TraceServices::FThreadInfo& ThreadInfo) { TimingProfilerProvider->GetCpuThreadTimelineIndex(ThreadInfo.Id, TimelineIndex); TimingProfilerProvider->ReadTimeline(TimelineIndex, [&OutCheckValues, &InParams, TimeIncrement, &TaskCheckValues] (const TraceServices::ITimingProfilerProvider::Timeline& Timeline) { double Time = 0.0; for (int32 Index = 0; Index < InParams.NumEnumerations; ++Index) { TraceServices::ITimeline<TraceServices::FTimingProfilerEvent>::EnumerateAsyncParams Params; Params.IntervalStart = Time; Params.IntervalEnd = Time + InParams.Interval; Params.Resolution = 0.0; Params.SortOrder = InParams.SortOrder; Params.SetupCallback = [&TaskCheckValues](uint32 NumTasks) { TaskCheckValues.AddDefaulted(NumTasks); }; Params.EventRangeCallback = [&OutCheckValues, &TaskCheckValues] (double EventStartTime, double EventEndTime, uint32 EventDepth, const TraceServices::FTimingProfilerEvent& Event, uint32 TaskIndex) { EventEndTime = FMath::Min(EventEndTime, OutCheckValues.SessionDuration); TaskCheckValues[TaskIndex].TotalEventDuration += EventEndTime - EventStartTime; ++TaskCheckValues[TaskIndex].EventCount; TaskCheckValues[TaskIndex].SumDepth += EventDepth; TaskCheckValues[TaskIndex].SumTimerIndex += Event.TimerIndex; return TraceServices::EEventEnumerate::Continue; }; Timeline.EnumerateEventsDownSampledAsync(Params); for (auto& CheckValues : TaskCheckValues) { OutCheckValues.TotalEventDuration += CheckValues.TotalEventDuration; OutCheckValues.EventCount += CheckValues.EventCount; OutCheckValues.SumDepth += CheckValues.SumDepth; OutCheckValues.SumTimerIndex += CheckValues.SumTimerIndex; } TaskCheckValues.Empty(); Time += TimeIncrement; } }); })
630 Вызывает Stopwatch.Stop()
631 Записывает в OutCheckValues.EnumerationDuration значение Stopwatch.GetAccumulatedTime()
632 Вызывает UE_LOGF(TimingProfilerTests, Log, "ASYNC ENUMERATE ALL TRACKS BENCHMARK RESULT: %f seconds", OutCheckValues.EnumerationDuration)
633 Вызывает UE_LOGF(TimingProfilerTests, Log, "SessionTime: %f seconds", SessionTime)
634 Вызывает UE_LOGF(TimingProfilerTests, Log, "TimelineIndex: %u", TimelineIndex)
635 Вызывает UE_LOGF(TimingProfilerTests, Log, "Check Values: %f %llu %u %u", OutCheckValues.TotalEventDuration, OutCheckValues.EventCount, OutCheckValues.SumDepth, OutCheckValues.SumTimerIndex)
```

<a id="sym-977745"></a>

## FTimingProfilerTests::RunEnumerateAsyncAllTracksBenchmark::__anon36fa36c90d02

Source/Developer/TraceInsights/Private/Insights/Tests/FunctionalTests/TimingProfilerTests.cpp, строка 580 · function

```
FTimingProfilerTests::RunEnumerateAsyncAllTracksBenchmark::__anon36fa36c90d02(const TraceServices::FThreadInfo& ThreadInfo)
```

Лямбда AST · строки 580–626

```
578 Захват лямбды — [&TimelineIndex, TimingProfilerProvider, &OutCheckValues, &InParams, TimeIncrement, &TaskCheckValues]
581 Вызывает TimingProfilerProvider->GetCpuThreadTimelineIndex(ThreadInfo.Id, TimelineIndex)
583 Вызывает TimingProfilerProvider->ReadTimeline(TimelineIndex, [&OutCheckValues, &InParams, TimeIncrement, &TaskCheckValues] (const TraceServices::ITimingProfilerProvider::Timeline& Timeline) { double Time = 0.0; for (int32 Index = 0; Index < InParams.NumEnumerations; ++Index) { TraceServices::ITimeline<TraceServices::FTimingProfilerEvent>::EnumerateAsyncParams Params; Params.IntervalStart = Time; Params.IntervalEnd = Time + InParams.Interval; Params.Resolution = 0.0; Params.SortOrder = InParams.SortOrder; Params.SetupCallback = [&TaskCheckValues](uint32 NumTasks) { TaskCheckValues.AddDefaulted(NumTasks); }; Params.EventRangeCallback = [&OutCheckValues, &TaskCheckValues] (double EventStartTime, double EventEndTime, uint32 EventDepth, const TraceServices::FTimingProfilerEvent& Event, uint32 TaskIndex) { EventEndTime = FMath::Min(EventEndTime, OutCheckValues.SessionDuration); TaskCheckValues[TaskIndex].TotalEventDuration += EventEndTime - EventStartTime; ++TaskCheckValues[TaskIndex].EventCount; TaskCheckValues[TaskIndex].SumDepth += EventDepth; TaskCheckValues[TaskIndex].SumTimerIndex += Event.TimerIndex; return TraceServices::EEventEnumerate::Continue; }; Timeline.EnumerateEventsDownSampledAsync(Params); for (auto& CheckValues : TaskCheckValues) { OutCheckValues.TotalEventDuration += CheckValues.TotalEventDuration; OutCheckValues.EventCount += CheckValues.EventCount; OutCheckValues.SumDepth += CheckValues.SumDepth; OutCheckValues.SumTimerIndex += CheckValues.SumTimerIndex; } TaskCheckValues.Empty(); Time += TimeIncrement; } })
```

<a id="sym-977746"></a>

## FTimingProfilerTests::RunEnumerateAsyncAllTracksBenchmark::__anon36fa36c90d02::__anon36fa36c90e02

Source/Developer/TraceInsights/Private/Insights/Tests/FunctionalTests/TimingProfilerTests.cpp, строка 586 · function

```
FTimingProfilerTests::RunEnumerateAsyncAllTracksBenchmark::__anon36fa36c90d02::__anon36fa36c90e02(const TraceServices::ITimingProfilerProvider::Timeline& Timeline)
```

Лямбда AST · строки 586–625

```
584 Захват лямбды — [&OutCheckValues, &InParams, TimeIncrement, &TaskCheckValues]
587 Объявляет — double Time = 0.0;
588 Цикл — for (int32 Index = 0; Index < InParams.NumEnumerations; ++Index)
590   Объявляет — TraceServices::ITimeline<TraceServices::FTimingProfilerEvent>::EnumerateAsyncParams Params;
591   Записывает в Params.IntervalStart значение Time
592   Записывает в Params.IntervalEnd значение Time + InParams.Interval
593   Записывает в Params.Resolution значение 0.0
594   Записывает в Params.SortOrder значение InParams.SortOrder
595   Записывает в Params.SetupCallback значение [&TaskCheckValues](uint32 NumTasks) { TaskCheckValues.AddDefaulted(NumTasks); }
600   Записывает в Params.EventRangeCallback значение [&OutCheckValues, &TaskCheckValues] (double EventStartTime, double EventEndTime, uint32 EventDepth, const TraceServices::FTimingProfilerEvent& Event, uint32 TaskIndex) { EventEndTime = FMath::Min(EventEndTime, OutCheckValues.SessionDuration); TaskCheckValues[TaskIndex].TotalEventDuration += EventEndTime - EventStartTime; ++TaskCheckValues[TaskIndex].EventCount; TaskCheckValues[TaskIndex].SumDepth += EventDepth; TaskCheckValues[TaskIndex].SumTimerIndex += Event.TimerIndex; return TraceServices::EEventEnumerate::Continue; }
612   Вызывает Timeline.EnumerateEventsDownSampledAsync(Params)
614   Перебор — for (auto& CheckValues : TaskCheckValues)
616     Обновляет OutCheckValues.TotalEventDuration операцией += с CheckValues.TotalEventDuration
617     Обновляет OutCheckValues.EventCount операцией += с CheckValues.EventCount
618     Обновляет OutCheckValues.SumDepth операцией += с CheckValues.SumDepth
619     Обновляет OutCheckValues.SumTimerIndex операцией += с CheckValues.SumTimerIndex
622   Вызывает TaskCheckValues.Empty()
623   Обновляет Time операцией += с TimeIncrement
```

<a id="sym-977747"></a>

## FTimingProfilerTests::RunEnumerateAsyncAllTracksBenchmark::__anon36fa36c90d02::__anon36fa36c90e02::__anon36fa36c90f02

Source/Developer/TraceInsights/Private/Insights/Tests/FunctionalTests/TimingProfilerTests.cpp, строка 597 · function

```
FTimingProfilerTests::RunEnumerateAsyncAllTracksBenchmark::__anon36fa36c90d02::__anon36fa36c90e02::__anon36fa36c90f02(uint32 NumTasks)
```

Лямбда AST · строки 597–599

```
596 Захват лямбды — [&TaskCheckValues]
598 Вызывает TaskCheckValues.AddDefaulted(NumTasks)
```

<a id="sym-977748"></a>

## FTimingProfilerTests::RunEnumerateAsyncAllTracksBenchmark::__anon36fa36c90d02::__anon36fa36c90e02::__anon36fa36c91002

Source/Developer/TraceInsights/Private/Insights/Tests/FunctionalTests/TimingProfilerTests.cpp, строка 603 · function

```
FTimingProfilerTests::RunEnumerateAsyncAllTracksBenchmark::__anon36fa36c90d02::__anon36fa36c90e02::__anon36fa36c91002(double EventStartTime, double EventEndTime, uint32 EventDepth, const TraceServices::FTimingProfilerEvent& Event, uint32 TaskIndex)
```

Лямбда AST · строки 603–610

```
601 Захват лямбды — [&OutCheckValues, &TaskCheckValues]
604 Записывает в EventEndTime значение FMath::Min(EventEndTime, OutCheckValues.SessionDuration)
605 Обновляет TaskCheckValues[TaskIndex].TotalEventDuration операцией += с EventEndTime - EventStartTime
606 Операция — ++TaskCheckValues[TaskIndex].EventCount
607 Обновляет TaskCheckValues[TaskIndex].SumDepth операцией += с EventDepth
608 Обновляет TaskCheckValues[TaskIndex].SumTimerIndex операцией += с Event.TimerIndex
609 Возвращает TraceServices::EEventEnumerate::Continue
```

<a id="sym-977749"></a>

## FTimingProfilerTests::GetTimelineIndex

Source/Developer/TraceInsights/Private/Insights/Tests/FunctionalTests/TimingProfilerTests.cpp, строка 638 · function

```
uint32 FTimingProfilerTests::GetTimelineIndex(const TCHAR * InName)
```

AST · строки 638–662

```
640 Объявляет — uint32 TimelineIndex = (uint32)-1;
643 Объявляет — TSharedPtr<const TraceServices::IAnalysisSession> Session = UE::Insights::FInsightsManager::Get()->GetSession();
644 Вызывает check(Session.IsValid())
646 Объявляет — const TraceServices::ITimingProfilerProvider* TimingProfilerProvider = TraceServices::ReadTimingProfilerProvider(*Session.Get());
647 Если (TimingProfilerProvider)
649   Объявляет — const TraceServices::IThreadProvider& ThreadProvider = TraceServices::ReadThreadProvider(*Session.Get());
650   Вызывает ThreadProvider.EnumerateThreads( [&TimelineIndex, TimingProfilerProvider, InName] (const TraceServices::FThreadInfo& ThreadInfo) { if (!FCString::Strcmp(ThreadInfo.Name, InName)) { TimingProfilerProvider->GetCpuThreadTimelineIndex(ThreadInfo.Id, TimelineIndex); } })
661 Возвращает TimelineIndex
```

<a id="sym-977750"></a>

## FTimingProfilerTests::GetTimelineIndex::__anon36fa36c91102

Source/Developer/TraceInsights/Private/Insights/Tests/FunctionalTests/TimingProfilerTests.cpp, строка 653 · function

```
FTimingProfilerTests::GetTimelineIndex::__anon36fa36c91102(const TraceServices::FThreadInfo& ThreadInfo)
```

Лямбда AST · строки 653–658

```
651 Захват лямбды — [&TimelineIndex, TimingProfilerProvider, InName]
654 Если (!FCString::Strcmp(ThreadInfo.Name, InName))
656   Вызывает TimingProfilerProvider->GetCpuThreadTimelineIndex(ThreadInfo.Id, TimelineIndex)
```

<a id="sym-977751"></a>

## FTimingProfilerTests::RunEnumerateSyncAsyncComparisonTest

Source/Developer/TraceInsights/Private/Insights/Tests/FunctionalTests/TimingProfilerTests.cpp, строка 664 · function

```
bool FTimingProfilerTests::RunEnumerateSyncAsyncComparisonTest(FAutomationTestBase & Test,const FEnumerateTestParams & InParams,bool bGameThreadOnly)
```

AST · строки 664–686

```
666 Объявляет — FTimingProfilerTests::FCheckValues CheckValues;
667 Объявляет — FTimingProfilerTests::FCheckValues CheckValuesAsync;
669 Если (bGameThreadOnly)
671   Вызывает FTimingProfilerTests::RunEnumerateBenchmark(InParams, CheckValues)
672   Вызывает FTimingProfilerTests::RunEnumerateAsyncBenchmark(InParams, CheckValuesAsync)
674 Иначе
676   Вызывает FTimingProfilerTests::RunEnumerateAllTracksBenchmark(InParams, CheckValues)
677   Вызывает FTimingProfilerTests::RunEnumerateAsyncAllTracksBenchmark(InParams, CheckValuesAsync)
680 Вызывает FTimingProfilerTests::VerifyCheckValues(Test, CheckValues, CheckValuesAsync)
682 Вызывает Test.AddInfo(FString::Printf(TEXT("Enumeration Duration: %f seconds."), CheckValues.EnumerationDuration))
683 Вызывает Test.AddInfo(FString::Printf(TEXT("Async Enumeration Duration: %f seconds."), CheckValuesAsync.EnumerationDuration))
685 Возвращает !Test.HasAnyErrors()
```

<a id="sym-977752"></a>

## FTimingProfilerTests::VerifyCheckValues

Source/Developer/TraceInsights/Private/Insights/Tests/FunctionalTests/TimingProfilerTests.cpp, строка 688 · function

```
void FTimingProfilerTests::VerifyCheckValues(FAutomationTestBase & Test,FCheckValues First,FCheckValues Second)
```

AST · строки 688–695

```
690 Вызывает Test.TestEqual(TEXT("SessionDuration"), First.SessionDuration, Second.SessionDuration, 1.e-6)
691 Вызывает Test.TestEqual(TEXT("TotalEventDuration"), First.TotalEventDuration, Second.TotalEventDuration, 1.e-3)
692 Вызывает Test.TestEqual(TEXT("EventCount"), First.EventCount, Second.EventCount)
693 Вызывает Test.TestEqual(TEXT("SumDepth"), (uint64)First.SumDepth, (uint64)Second.SumDepth)
694 Вызывает Test.TestEqual(TEXT("SumTimerIndex"), (uint64)First.SumTimerIndex, (uint64)Second.SumTimerIndex)
```

<a id="sym-977753"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Developer/TraceInsights/Private/Insights/Tests/FunctionalTests/UITests.cpp, строка 22 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(UITests,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-977754"></a>

## FHideAndShowAllTimingViewTabs::RunTest

Source/Developer/TraceInsights/Private/Insights/Tests/FunctionalTests/UITests.cpp, строка 25 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FHideAndShowAllTimingViewTabs,"System.Insights.Analysis.TimingInsights.HideAndShowAllTimingViewTabs",EAutomationTestFlags::ProgramContext|EAutomationTestFlags::EngineFilter)bool FHideAndShowAllTimingViewTabs::RunTest(const FString & Parameters)
```

AST · строки 25–45

```
27 Объявляет — using namespace UE::Insights::TimingProfiler;
28 Объявляет — TSharedPtr<FTimingProfilerManager> TimingProfilerManager = FTimingProfilerManager::Get();
30 Вызывает TimingProfilerManager->ShowHideTimingView(false)
31 Вызывает TimingProfilerManager->ShowHideCalleesTreeView(false)
32 Вызывает TimingProfilerManager->ShowHideCallersTreeView(false)
33 Вызывает TimingProfilerManager->ShowHideFramesTrack(false)
34 Вызывает TimingProfilerManager->ShowHideLogView(false)
35 Вызывает TimingProfilerManager->ShowHideTimersView(false)
37 Вызывает TimingProfilerManager->ShowHideTimingView(true)
38 Вызывает TimingProfilerManager->ShowHideCalleesTreeView(true)
39 Вызывает TimingProfilerManager->ShowHideCallersTreeView(true)
40 Вызывает TimingProfilerManager->ShowHideFramesTrack(true)
41 Вызывает TimingProfilerManager->ShowHideLogView(true)
42 Вызывает TimingProfilerManager->ShowHideTimersView(true)
44 Возвращает true
```

<a id="sym-977755"></a>

## FMemoryFilterValueConverterTest::RunTest

Source/Developer/TraceInsights/Private/Insights/Tests/FunctionalTests/UITests.cpp, строка 48 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FMemoryFilterValueConverterTest,"System.Insights.Analysis.MemoryFilterValueConverter",EAutomationTestFlags_ApplicationContextMask|EAutomationTestFlags::EngineFilter)bool FMemoryFilterValueConverterTest::RunTest(const FString & Parameters)
```

AST · строки 48–82

```
50 Объявляет — using namespace UE::Insights::MemoryProfiler;
51 Объявляет — FMemoryFilterValueConverter Converter;
53 Объявляет — FText Error;
54 Объявляет — int64 Value;
56 Вызывает Converter.Convert(TEXT("152485"), Value, Error)
57 Вызывает TestEqual(TEXT("BasicValue"), 152485LL, Value)
59 Вызывает Converter.Convert(TEXT("125.56"), Value, Error)
60 Вызывает TestEqual(TEXT("DoubleValue"), 125LL, Value)
62 Вызывает Converter.Convert(TEXT("3 KiB"), Value, Error)
63 Вызывает TestEqual(TEXT("Kib"), 3072LL, Value)
65 Вызывает Converter.Convert(TEXT("7.14 KiB"), Value, Error)
66 Вызывает TestEqual(TEXT("KibDouble"), 7311LL, Value)
68 Вызывает Converter.Convert(TEXT("5 MiB"), Value, Error)
69 Вызывает TestEqual(TEXT("Mib"), 5242880LL, Value)
71 Вызывает Converter.Convert(TEXT("1 EiB"), Value, Error)
72 Вызывает TestEqual(TEXT("Eib"), 1152921504606846976LL, Value)
74 Вызывает Converter.Convert(TEXT("2 kib"), Value, Error)
75 Вызывает TestEqual(TEXT("CaseInsesitive"), 2048LL, Value)
77 Вызывает TestFalse(TEXT("Fail1"), Converter.Convert(TEXT("23test"), Value, Error))
78 Вызывает TestFalse(TEXT("Fail2"), Converter.Convert(TEXT("43 kOb"), Value, Error))
79 Вызывает TestFalse(TEXT("FailInvalidChar"), Converter.Convert(TEXT("45,"), Value, Error))
81 Возвращает !HasAnyErrors()
```

<a id="sym-977756"></a>

## FTimeFilterValueConverterTest::RunTest

Source/Developer/TraceInsights/Private/Insights/Tests/FunctionalTests/UITests.cpp, строка 85 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FTimeFilterValueConverterTest,"System.Insights.Analysis.TimeFilterValueConverter",EAutomationTestFlags_ApplicationContextMask|EAutomationTestFlags::EngineFilter)bool FTimeFilterValueConverterTest::RunTest(const FString & Parameters)
```

AST · строки 85–130

```
87 Объявляет — UE::Insights::FTimeFilterValueConverter Converter;
89 Объявляет — FText Error;
90 Объявляет — double Value;
92 Вызывает Converter.Convert(TEXT("15.3"), Value, Error)
93 Вызывает TestEqual(TEXT("ValueInSeconds"), 15.3, Value)
95 Вызывает Converter.Convert(TEXT("0.2"), Value, Error)
96 Вызывает TestEqual(TEXT("ValueInSeconds2"), 0.2, Value)
98 Вызывает Converter.Convert(TEXT("0.4s"), Value, Error)
99 Вызывает TestEqual(TEXT("ValueInSeconds3"), 0.4, Value)
101 Вызывает Converter.Convert(TEXT("125.56ms"), Value, Error)
102 Вызывает TestEqual(TEXT("ValueInMiliseconds"), 0.12556, Value)
104 Вызывает Converter.Convert(TEXT("14.2 µs"), Value, Error)
105 Вызывает TestEqual(TEXT("ValueInMicroseconds"), 14.2 * 1.e-6, Value)
107 Вызывает Converter.Convert(TEXT("0.72us"), Value, Error)
108 Вызывает TestEqual(TEXT("ValueInMicroseconds2"), 0.72 * 1.e-6, Value)
110 Вызывает Converter.Convert(TEXT("3ns"), Value, Error)
111 Вызывает TestEqual(TEXT("ValueInNanoseconds"), 3 * 1.e-9, Value)
113 Вызывает Converter.Convert(TEXT("17ns"), Value, Error)
114 Вызывает TestEqual(TEXT("ValueInPicoseconds"), 17 * 1.e-12, Value)
116 Вызывает Converter.Convert(TEXT("0.5m"), Value, Error)
117 Вызывает TestEqual(TEXT("ValueInMinutes"), 30.0, Value)
119 Вызывает Converter.Convert(TEXT("1.1h"), Value, Error)
120 Вызывает TestEqual(TEXT("ValueInHours"), 3960.0, Value)
122 Вызывает Converter.Convert(TEXT("2d"), Value, Error)
123 Вызывает TestEqual(TEXT("ValueInHours"), 2 * 60 * 60 * 24.0, Value)
125 Вызывает TestFalse(TEXT("Fail1"), Converter.Convert(TEXT("1.23ss"), Value, Error))
126 Вызывает TestFalse(TEXT("Fail2"), Converter.Convert(TEXT("abc"), Value, Error))
127 Вызывает TestFalse(TEXT("FailInvalidChar"), Converter.Convert(TEXT("0,2"), Value, Error))
129 Возвращает !HasAnyErrors()
```

<a id="sym-977757"></a>

## DEFINE_LOG_CATEGORY

Source/Developer/TraceInsights/Private/Insights/Tests/InsightsTestRunner.cpp, строка 27 · prototype

```
DEFINE_LOG_CATEGORY(InsightsTestRunner)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-977758"></a>

## FInsightsTestRunner::ScheduleCommand

Source/Developer/TraceInsights/Private/Insights/Tests/InsightsTestRunner.cpp, строка 39 · function

```
void FInsightsTestRunner::ScheduleCommand(const FString & InCmd)
```

AST · строки 39–49

```
41 Объявляет — FString ActualCmd = InCmd.Replace(TEXT("\""), TEXT(""));
42 Если (!ActualCmd.StartsWith(TEXT("Automation RunTests")))
44   Вызывает UE_LOGF(InsightsTestRunner, Warning, "[InsightsTestRunner] Command %ls does not start with Automation RunTests. Command will be ignored.", *InCmd)
45   Завершает вызов без значения
48 Записывает в CommandToExecute значение ActualCmd
```

<a id="sym-977759"></a>

## FInsightsTestRunner::Initialize

Source/Developer/TraceInsights/Private/Insights/Tests/InsightsTestRunner.cpp, строка 53 · function

```
void FInsightsTestRunner::Initialize(IUnrealInsightsModule & InsightsModule)
```

AST · строки 53–80

```
55 Если (bInitAutomationModules)
57   Вызывает FApp::SetSessionName(TEXT("UnrealInsights"))
58   Объявляет — ISessionServicesModule& SessionServicesModule = FModuleManager::LoadModuleChecked<ISessionServicesModule>("SessionServices");
59   Объявляет — auto SessionService = SessionServicesModule.GetSessionService();
60   Вызывает SessionService->Start()
63   Вызывает SessionServicesModule.GetSessionManager()
65   Объявляет — IAutomationControllerModule& AutomationControllerModule = FModuleManager::LoadModuleChecked<IAutomationControllerModule>(TEXT("AutomationController"));
66   Вызывает AutomationControllerModule.Init()
69   Вызывает GetTargetPlatformManager()
70   Вызывает FModuleManager::Get().LoadModule("AutomationWindow")
71   Вызывает FModuleManager::Get().LoadModule("AutomationWorker")
74 Объявляет — using namespace UE::Insights;
75 Записывает в SessionAnalysisCompletedHandle значение FInsightsManager::Get()->GetSessionAnalysisCompletedEvent().AddSP(this, &FInsightsTestRunner::OnSessionAnalysisCompleted)
78 Записывает в OnTick значение FTickerDelegate::CreateSP(this, &FInsightsTestRunner::Tick)
79 Записывает в OnTickHandle значение FTSTicker::GetCoreTicker().AddTicker(OnTick, 1.0f)
```

<a id="sym-977760"></a>

## FInsightsTestRunner::Shutdown

Source/Developer/TraceInsights/Private/Insights/Tests/InsightsTestRunner.cpp, строка 84 · function

```
void FInsightsTestRunner::Shutdown()
```

Передаёт управление FTSTicker::RemoveTicker с аргументами OnTickHandle. Сам вызов записан как отдельная инструкция.

AST · строки 84–87

```
86 Вызывает FTSTicker::RemoveTicker(OnTickHandle)
```

<a id="sym-977761"></a>

## FInsightsTestRunner::RegisterMajorTabs

Source/Developer/TraceInsights/Private/Insights/Tests/InsightsTestRunner.cpp, строка 91 · function

```
void FInsightsTestRunner::RegisterMajorTabs(IUnrealInsightsModule & InsightsModule)
```

AST · строки 91–111

```
93 Объявляет — using namespace UE::Insights;
95 Если (bInitAutomationModules)
97   Объявляет — const FInsightsMajorTabConfig& AutomationConfig = InsightsModule.FindMajorTabConfig(FInsightsManagerTabs::AutomationWindowTabId);
98   Если (AutomationConfig.bIsAvailable)
101     Объявляет — FTabSpawnerEntry& TabSpawnerEntry = FGlobalTabmanager::Get()->RegisterNomadTabSpawner(FInsightsManagerTabs::AutomationWindowTabId, FOnSpawnTab::CreateRaw(this, &FInsightsTestRunner::SpawnAutomationWindowTab)) .SetDisplayName(AutomationConfig.TabLabel.IsSet() ? AutomationConfig.TabLabel.GetValue() : LOCTEXT("AutomationTab", "Automation")) .SetTooltipText(AutomationConfig.TabTooltip.IsSet() ? AutomationConfig.TabTooltip.GetValue() : LOCTEXT("AutomationTooltipText", "Opens the automation tab.")) .SetIcon(AutomationConfig.TabIcon.IsSet() ? AutomationConfig.TabIcon.GetValue() : FSlateIcon(FInsightsCoreStyle::GetStyleSetName(), "Icons.TestAutomation"));
107     Объявляет — TSharedRef<FWorkspaceItem> Group = AutomationConfig.WorkspaceGroup.IsValid() ? AutomationConfig.WorkspaceGroup.ToSharedRef() : FInsightsManager::Get()->GetInsightsMenuBuilder()->GetWindowsGroup();
108     Вызывает TabSpawnerEntry.SetGroup(Group)
```

<a id="sym-977762"></a>

## FInsightsTestRunner::UnregisterMajorTabs

Source/Developer/TraceInsights/Private/Insights/Tests/InsightsTestRunner.cpp, строка 115 · function

```
void FInsightsTestRunner::UnregisterMajorTabs()
```

AST · строки 115–119

```
117 Объявляет — using namespace UE::Insights;
118 Вызывает FGlobalTabmanager::Get()->UnregisterNomadTabSpawner(FInsightsManagerTabs::AutomationWindowTabId)
```

<a id="sym-977763"></a>

## FInsightsTestRunner::CreateInstance

Source/Developer/TraceInsights/Private/Insights/Tests/InsightsTestRunner.cpp, строка 123 · function

```
TSharedPtr<FInsightsTestRunner> FInsightsTestRunner::CreateInstance()
```

AST · строки 123–134

```
125 Вызывает ensure(!FInsightsTestRunner::Instance.IsValid())
126 Если (FInsightsTestRunner::Instance.IsValid())
128   Вызывает FInsightsTestRunner::Instance.Reset()
131 Записывает в FInsightsTestRunner::Instance значение MakeShared<FInsightsTestRunner>()
133 Возвращает FInsightsTestRunner::Instance
```

<a id="sym-977764"></a>

## FInsightsTestRunner::Get

Source/Developer/TraceInsights/Private/Insights/Tests/InsightsTestRunner.cpp, строка 138 · function

```
TSharedPtr<FInsightsTestRunner> FInsightsTestRunner::Get()
```

AST · строки 138–141

```
140 Возвращает FInsightsTestRunner::Instance
```

<a id="sym-977765"></a>

## FInsightsTestRunner::RunTests

Source/Developer/TraceInsights/Private/Insights/Tests/InsightsTestRunner.cpp, строка 145 · function

```
void FInsightsTestRunner::RunTests()
```

AST · строки 145–163

```
147 Если (CommandToExecute.IsEmpty())
149   Завершает вызов без значения
152 Объявляет — IAutomationControllerModule& AutomationControllerModule = FModuleManager::LoadModuleChecked<IAutomationControllerModule>(TEXT("AutomationController"));
153 Объявляет — IAutomationControllerManagerRef AutomationControllerManager = AutomationControllerModule.GetAutomationController();
155 Объявляет — bool& bIsRunningTestsLocal = bIsRunningTests;
156 Вызывает AutomationControllerManager->OnTestsComplete().AddLambda([&bIsRunningTestsLocal]() { bIsRunningTestsLocal = false; })
161 Записывает в bIsRunningTests значение true
162 Вызывает StaticExec(NULL, *CommandToExecute)
```

<a id="sym-977766"></a>

## FInsightsTestRunner::RunTests::__anon50b9aff90102

Source/Developer/TraceInsights/Private/Insights/Tests/InsightsTestRunner.cpp, строка 157 · function

```
FInsightsTestRunner::RunTests::__anon50b9aff90102()
```

Лямбда AST · строки 157–159

```
156 Захват лямбды — [&bIsRunningTestsLocal]
158 Записывает в bIsRunningTestsLocal значение false
```

<a id="sym-977767"></a>

## FInsightsTestRunner::~FInsightsTestRunner

Source/Developer/TraceInsights/Private/Insights/Tests/InsightsTestRunner.cpp, строка 167 · function

```
FInsightsTestRunner::~FInsightsTestRunner()
```

AST · строки 167–169

```
168 Пустое тело функции.
```

<a id="sym-977768"></a>

## FInsightsTestRunner::OnSessionAnalysisCompleted

Source/Developer/TraceInsights/Private/Insights/Tests/InsightsTestRunner.cpp, строка 173 · function

```
void FInsightsTestRunner::OnSessionAnalysisCompleted()
```

AST · строки 173–181

```
175 Вызывает RunTests()
177 Записывает в bIsAnalysisComplete значение true
179 Объявляет — using namespace UE::Insights;
180 Вызывает FInsightsManager::Get()->GetSessionAnalysisCompletedEvent().Remove(SessionAnalysisCompletedHandle)
```

<a id="sym-977769"></a>

## FInsightsTestRunner::SpawnAutomationWindowTab

Source/Developer/TraceInsights/Private/Insights/Tests/InsightsTestRunner.cpp, строка 185 · function

```
TSharedRef<SDockTab> FInsightsTestRunner::SpawnAutomationWindowTab(const FSpawnTabArgs & Args)
```

AST · строки 185–218

```
187 Объявляет — const TSharedRef<SDockTab> DockTab = SNew(SDockTab) .TabRole(ETabRole::NomadTab);
190 Объявляет — IAutomationWindowModule& AutomationWindowModule = FModuleManager::LoadModuleChecked<IAutomationWindowModule>("AutomationWindow");
191 Объявляет — IAutomationControllerModule& AutomationControllerModule = FModuleManager::LoadModuleChecked<IAutomationControllerModule>(TEXT("AutomationController"));
192 Объявляет — IAutomationControllerManagerPtr AutomationController = AutomationControllerModule.GetAutomationController();
193 Объявляет — ISessionServicesModule& SessionServicesModule = FModuleManager::LoadModuleChecked<ISessionServicesModule>("SessionServices");
195 Объявляет — auto SessionManager = SessionServicesModule.GetSessionManager();
197 Объявляет — auto TabWidget = AutomationWindowModule.CreateAutomationWindow( AutomationController.ToSharedRef(), SessionManager.ToSharedRef() );
202 Вызывает DockTab->SetContent(TabWidget)
204 Объявляет — TArray<TSharedPtr<ISessionInfo>> OutSessions;
205 Вызывает SessionManager->GetSessions(OutSessions)
206 Перебор — for (auto Session : OutSessions)
208   Если (Session->GetSessionName() == TEXT("UnrealInsights"))
210     Вызывает SessionManager->SelectSession(OutSessions[0])
211     Объявляет — TArray<TSharedPtr<ISessionInstanceInfo>> OutSessionsInstances;
212     Вызывает OutSessions[0]->GetInstances(OutSessionsInstances)
214     Вызывает SessionManager->SetInstanceSelected(OutSessionsInstances[0].ToSharedRef(), true)
217 Возвращает DockTab
```

<a id="sym-977770"></a>

## FInsightsTestRunner::Tick

Source/Developer/TraceInsights/Private/Insights/Tests/InsightsTestRunner.cpp, строка 222 · function

```
bool FInsightsTestRunner::Tick(float DeltaTime)
```

AST · строки 222–236

```
224 Если (bAutoQuit && bIsAnalysisComplete && !bIsRunningTests)
226   Вызывает RequestEngineExit(AutoQuitMsgOnComplete)
229 Объявляет — IAutomationWorkerModule& AutomationWorkerModule = FModuleManager::LoadModuleChecked<IAutomationWorkerModule>("AutomationWorker");
230 Объявляет — IAutomationControllerModule& AutomationControllerModule = FModuleManager::LoadModuleChecked<IAutomationControllerModule>(TEXT("AutomationController"));
232 Вызывает AutomationControllerModule.Tick()
233 Вызывает AutomationWorkerModule.Tick()
235 Возвращает true
```

<a id="sym-977771"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Developer/TraceInsights/Private/Insights/Tests/InsightsTestRunner.h, строка 13 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(InsightsTestRunner,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-977772"></a>

## FInsightsTestRunner::~FInsightsTestRunner

Source/Developer/TraceInsights/Private/Insights/Tests/InsightsTestRunner.h, строка 18 · prototype

```
FInsightsTestRunner::~FInsightsTestRunner()
```

[Разбор связанной реализации](symbols-0978.md#sym-977767)

<a id="sym-977773"></a>

## FInsightsTestRunner::ScheduleCommand

Source/Developer/TraceInsights/Private/Insights/Tests/InsightsTestRunner.h, строка 20 · prototype

```
void FInsightsTestRunner::ScheduleCommand(const FString & InCmd)
```

[Разбор связанной реализации](symbols-0978.md#sym-977758)

<a id="sym-977774"></a>

## FInsightsTestRunner::Initialize

Source/Developer/TraceInsights/Private/Insights/Tests/InsightsTestRunner.h, строка 22 · prototype

```
void FInsightsTestRunner::Initialize(IUnrealInsightsModule & InsightsModule)
```

[Разбор связанной реализации](symbols-0978.md#sym-977759)

<a id="sym-977775"></a>

## FInsightsTestRunner::Shutdown

Source/Developer/TraceInsights/Private/Insights/Tests/InsightsTestRunner.h, строка 23 · prototype

```
void FInsightsTestRunner::Shutdown()
```

[Разбор связанной реализации](symbols-0978.md#sym-977760)

<a id="sym-977776"></a>

## FInsightsTestRunner::RegisterMajorTabs

Source/Developer/TraceInsights/Private/Insights/Tests/InsightsTestRunner.h, строка 24 · prototype

```
void FInsightsTestRunner::RegisterMajorTabs(IUnrealInsightsModule & InsightsModule)
```

[Разбор связанной реализации](symbols-0978.md#sym-977761)

<a id="sym-977777"></a>

## FInsightsTestRunner::UnregisterMajorTabs

Source/Developer/TraceInsights/Private/Insights/Tests/InsightsTestRunner.h, строка 25 · prototype

```
void FInsightsTestRunner::UnregisterMajorTabs()
```

[Разбор связанной реализации](symbols-0978.md#sym-977762)

<a id="sym-977778"></a>

## FInsightsTestRunner::CreateInstance

Source/Developer/TraceInsights/Private/Insights/Tests/InsightsTestRunner.h, строка 27 · prototype

```
TSharedPtr<FInsightsTestRunner> FInsightsTestRunner::CreateInstance()
```

[Разбор связанной реализации](symbols-0978.md#sym-977763)

<a id="sym-977779"></a>

## FInsightsTestRunner::Get

Source/Developer/TraceInsights/Private/Insights/Tests/InsightsTestRunner.h, строка 28 · prototype

```
TSharedPtr<FInsightsTestRunner> FInsightsTestRunner::Get()
```

[Разбор связанной реализации](symbols-0978.md#sym-977764)

<a id="sym-977780"></a>

## FInsightsTestRunner::Tick

Source/Developer/TraceInsights/Private/Insights/Tests/InsightsTestRunner.h, строка 30 · prototype

```
bool FInsightsTestRunner::Tick(float DeltaTime)
```

[Разбор связанной реализации](symbols-0978.md#sym-977770)

<a id="sym-977781"></a>

## FInsightsTestRunner::SetAutoQuit

Source/Developer/TraceInsights/Private/Insights/Tests/InsightsTestRunner.h, строка 32 · function

```
void FInsightsTestRunner::SetAutoQuit(bool InAutoQuit)
```

Выполняет присваивание bAutoQuit из InAutoQuit. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 32–32

```
32 Записывает в bAutoQuit значение InAutoQuit
```

<a id="sym-977782"></a>

## FInsightsTestRunner::GetAutoQuit

Source/Developer/TraceInsights/Private/Insights/Tests/InsightsTestRunner.h, строка 33 · function

```
bool FInsightsTestRunner::GetAutoQuit() const
```

AST · строки 33–33

```
33 Возвращает bAutoQuit
```

<a id="sym-977783"></a>

## FInsightsTestRunner::SetInitAutomationModules

Source/Developer/TraceInsights/Private/Insights/Tests/InsightsTestRunner.h, строка 35 · function

```
void FInsightsTestRunner::SetInitAutomationModules(bool InInitAutomationModules)
```

Выполняет присваивание bInitAutomationModules из InInitAutomationModules. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 35–35

```
35 Записывает в bInitAutomationModules значение InInitAutomationModules
```

<a id="sym-977784"></a>

## FInsightsTestRunner::GetInitAutomationModules

Source/Developer/TraceInsights/Private/Insights/Tests/InsightsTestRunner.h, строка 36 · function

```
bool FInsightsTestRunner::GetInitAutomationModules() const
```

AST · строки 36–36

```
36 Возвращает bInitAutomationModules
```

<a id="sym-977785"></a>

## FInsightsTestRunner::RunTests

Source/Developer/TraceInsights/Private/Insights/Tests/InsightsTestRunner.h, строка 37 · prototype

```
void FInsightsTestRunner::RunTests()
```

[Разбор связанной реализации](symbols-0978.md#sym-977765)

<a id="sym-977786"></a>

## FInsightsTestRunner::SpawnAutomationWindowTab

Source/Developer/TraceInsights/Private/Insights/Tests/InsightsTestRunner.h, строка 40 · prototype

```
TSharedRef<SDockTab> FInsightsTestRunner::SpawnAutomationWindowTab(const FSpawnTabArgs & Args)
```

[Разбор связанной реализации](symbols-0978.md#sym-977769)

<a id="sym-977787"></a>

## FInsightsTestRunner::OnSessionAnalysisCompleted

Source/Developer/TraceInsights/Private/Insights/Tests/InsightsTestRunner.h, строка 41 · prototype

```
void FInsightsTestRunner::OnSessionAnalysisCompleted()
```

[Разбор связанной реализации](symbols-0978.md#sym-977768)

<a id="sym-977788"></a>

## FInsightsTestUtils::FInsightsTestUtils

Source/Developer/TraceInsights/Private/Insights/Tests/InsightsTestUtils.cpp, строка 29 · function

```
FInsightsTestUtils::FInsightsTestUtils(FAutomationTestBase * InTest)
```

AST · строки 29–37

```
29 Инициализирует — : Test(InTest)
32 Ветка препроцессора — #if WITH_EDITOR
33   Объявляет — ITraceServicesModule& TraceServicesModule = FModuleManager::LoadModuleChecked<ITraceServicesModule>("TraceServices");
34   Объявляет — TSharedPtr<TraceServices::IModuleService> ModuleService = TraceServicesModule.GetModuleService();
35   Вызывает ModuleService->SetModuleEnabled(FName("TraceModule_LoadTimeProfiler"), true)
```

<a id="sym-977789"></a>

## FInsightsTestUtils::AnalyzeTrace

Source/Developer/TraceInsights/Private/Insights/Tests/InsightsTestUtils.cpp, строка 41 · function

```
bool FInsightsTestUtils::AnalyzeTrace(const TCHAR * Path) const
```

AST · строки 41–51

```
43 Объявляет — TSharedPtr<const TraceServices::IAnalysisSession> Session = GetSession(Path);
44 Если (!Session)
46   Вызывает Test->AddError(TEXT("Session analysis failed to start."))
47   Возвращает false
50 Возвращает AnalyzeTrace(Session)
```

<a id="sym-977790"></a>

## FInsightsTestUtils::AnalyzeTrace

Source/Developer/TraceInsights/Private/Insights/Tests/InsightsTestUtils.cpp, строка 55 · function

```
bool FInsightsTestUtils::AnalyzeTrace(TSharedPtr<const TraceServices::IAnalysisSession> Session) const
```

AST · строки 55–88

```
57 Если (!Session)
59   Вызывает Test->AddError(TEXT("Session analysis failed to start."))
60   Возвращает false
63 Объявляет — UE::Insights::FStopwatch StopWatch;
64 Вызывает StopWatch.Start()
66 Объявляет — double Duration = 0.0f;
67 Объявляет — constexpr double MaxDuration = 75.0f;
68 Цикл с условием — while (!Session->IsAnalysisComplete())
70   Вызывает FPlatformProcess::Sleep(0.033f)
72   Если (Duration > MaxDuration)
74     Вызывает Test->AddError(FString::Format(TEXT("Session analysis took longer than the maximum allowed time of {0} seconds. Aborting test."), { MaxDuration }))
75     Возвращает false
78   Вызывает StopWatch.Update()
79   Записывает в Duration значение StopWatch.GetAccumulatedTime()
82 Вызывает StopWatch.Stop()
83 Записывает в Duration значение StopWatch.GetAccumulatedTime()
85 Вызывает Test->AddInfo(FString::Format(TEXT("Session analysis took {0} seconds."), { Duration }))
87 Возвращает true
```

<a id="sym-977791"></a>

## FInsightsTestUtils::GetSession

Source/Developer/TraceInsights/Private/Insights/Tests/InsightsTestUtils.cpp, строка 92 · function

```
TSharedPtr<const TraceServices::IAnalysisSession> FInsightsTestUtils::GetSession(const TCHAR * TraceFilePath) const
```

AST · строки 92–105

```
94 Объявляет — IUnrealInsightsModule& TraceInsightsModule = FModuleManager::LoadModuleChecked<IUnrealInsightsModule>("TraceInsights");
96 Если (!FPaths::FileExists(TraceFilePath))
98   Вызывает Test->AddError(FString::Printf(TEXT("File does not exist: %s."), TraceFilePath))
99   Возвращает nullptr
102 Вызывает TraceInsightsModule.StartAnalysisForTraceFile(TraceFilePath)
104 Возвращает TraceInsightsModule.GetAnalysisSession()
```

<a id="sym-977792"></a>

## FInsightsTestUtils::FileContainsString

Source/Developer/TraceInsights/Private/Insights/Tests/InsightsTestUtils.cpp, строка 109 · function

```
bool FInsightsTestUtils::FileContainsString(const FString & PathToFile,const FString & ExpectedString,double Timeout) const
```

AST · строки 109–141

```
111 Объявляет — double StartTime = FPlatformTime::Seconds();
112 Цикл с условием — while (FPlatformTime::Seconds() - StartTime < Timeout)
114   Если (!FPaths::FileExists(PathToFile))
116     Вызывает Test->AddInfo("Unable to find EngineTest.log at " + PathToFile)
117     Вызывает FPlatformProcess::Sleep(0.1f)
119   Иначе
121     Объявляет — FString LogFileContents;
122     Объявляет — IPlatformFile& PlatformFile = FPlatformFileManager::Get().GetPlatformFile();
123     Объявляет — TUniquePtr<IFileHandle> FileHandle(PlatformFile.OpenRead(*PathToFile, true));
124     Если (FileHandle)
126       Объявляет — TArray<uint8> FileData;
127       Вызывает FileData.SetNumUninitialized(static_cast<int32>(FileHandle->Size()))
128       Вызывает FileHandle->Read(FileData.GetData(), FileData.Num())
129       Вызывает FFileHelper::BufferToString(LogFileContents, FileData.GetData(), FileData.Num())
131       Если (LogFileContents.Contains(ExpectedString))
133         Возвращает true
136     Вызывает FPlatformProcess::Sleep(0.1f)
140 Возвращает false
```

<a id="sym-977793"></a>

## FInsightsTestUtils::IsUnrealTraceServerReady

Source/Developer/TraceInsights/Private/Insights/Tests/InsightsTestUtils.cpp, строка 145 · function

```
bool FInsightsTestUtils::IsUnrealTraceServerReady(const TCHAR * Host,int32 Port) const
```

AST · строки 145–164

```
147 Объявляет — using namespace UE::Trace;
148 Объявляет — TUniquePtr<FStoreClient> StoreClient = FStoreClient::Create(Host, Port);
149 Если (!StoreClient.IsValid())
151   Вызывает Test->AddInfo(TEXT("Cannot connect to UTS"))
152   Возвращает false
154 Объявляет — const UE::Trace::FStoreClient::FVersion* Version = StoreClient->GetVersion();
155 Если (!Version)
157   Вызывает Test->AddError(TEXT("Cannot get version of UTS"))
158   Возвращает false
160 Объявляет — uint32 MajorVersion = Version->GetMajorVersion();
161 Объявляет — uint32 MinorVersion = Version->GetMinorVersion();
162 Вызывает Test->AddInfo(FString::Printf(TEXT("Connected to UTS version %u.%u"), MajorVersion, MinorVersion))
163 Возвращает true
```

<a id="sym-977794"></a>

## FInsightsTestUtils::StartTracing

Source/Developer/TraceInsights/Private/Insights/Tests/InsightsTestUtils.cpp, строка 168 · function

```
bool FInsightsTestUtils::StartTracing(FTraceAuxiliary::EConnectionType ConnectionType,double Timeout) const
```

AST · строки 168–198

```
170 Объявляет — bool bStarted = false;
172 Объявляет — double TraceVerifyStartTime = FPlatformTime::Seconds();
173 Цикл с условием — while (FPlatformTime::Seconds() - TraceVerifyStartTime < Timeout)
175   Если (FTraceAuxiliary::IsConnected())
177     Выходит из ближайшего цикла или switch — break;
180   Выбор ветви — switch (ConnectionType)
182     Ветка FTraceAuxiliary::EConnectionType::Network
183       Вызывает Test->AddInfo(TEXT("Connection type is Network"))
184       Записывает в bStarted значение FTraceAuxiliary::Start(FTraceAuxiliary::EConnectionType::Network, TEXT("localhost"), nullptr)
185       Выходит из ближайшего цикла или switch — break;
186     Ветка FTraceAuxiliary::EConnectionType::File
187       Вызывает Test->AddInfo(TEXT("Connection type is File"))
188       Записывает в bStarted значение FTraceAuxiliary::Start(FTraceAuxiliary::EConnectionType::File, nullptr, nullptr)
189       Выходит из ближайшего цикла или switch — break;
190     Ветка default
191       Вызывает Test->AddWarning(TEXT("Not expected connection type"))
194   Вызывает FPlatformProcess::Sleep(0.4f)
197 Возвращает bStarted
```

<a id="sym-977795"></a>

## FInsightsTestUtils::SetupUTS

Source/Developer/TraceInsights/Private/Insights/Tests/InsightsTestUtils.cpp, строка 202 · function

```
bool FInsightsTestUtils::SetupUTS(double Timeout,bool bUseFork) const
```

AST · строки 202–272

```
204 Объявляет — const FString UnrealTraceServerName = TEXT("UnrealTraceServer");
206 Если (FPlatformProcess::IsApplicationRunning(*UnrealTraceServerName))
208   Вызывает Test->AddInfo(TEXT("UTS is already running"))
209   Возвращает true
212 Объявляет — const FString UTSPath = GetUTSPath();
213 Если (!FPaths::FileExists(UTSPath))
215   Вызывает Test->AddError(FString::Printf(TEXT("UTS executable can't be found at '%s'"), *UTSPath))
216   Возвращает false
219 Объявляет — FString UTSParameters;
220 Если (bUseFork)
222   Записывает в UTSParameters значение TEXT("fork")
224 Иначе
226   Записывает в UTSParameters значение TEXT("daemon")
228 Обновляет UTSParameters операцией += с FString::Printf(TEXT(" --sponsor %d"), FPlatformProcess::GetCurrentProcessId())
229 Объявляет — constexpr bool bLaunchDetached = true;
230 Объявляет — constexpr bool bLaunchHidden = false;
231 Объявляет — constexpr bool bLaunchReallyHidden = false;
232 Объявляет — uint32 ProcessID = 0;
233 Объявляет — const int32 PriorityModifier = 0;
234 Объявляет — const TCHAR* OptionalWorkingDirectory = nullptr;
235 Объявляет — void* PipeWriteChild = nullptr;
236 Объявляет — void* PipeOutput = nullptr;
237 Вызывает verify(FPlatformProcess::CreatePipe(PipeOutput, PipeWriteChild))
238 Объявляет — FProcHandle UTSHandle = FPlatformProcess::CreateProc(*UTSPath, *UTSParameters, bLaunchDetached, bLaunchHidden, bLaunchReallyHidden, &ProcessID, PriorityModifier, OptionalWorkingDirectory, PipeWriteChild, nullptr);
239 Если (!UTSHandle.IsValid())
241   Вызывает Test->AddError(TEXT("The UTSHandle should be valid"))
242   Возвращает false
245 Объявляет — double StartTime = FPlatformTime::Seconds();
246 Цикл с условием — while (FPlatformTime::Seconds() - StartTime < Timeout && FPlatformProcess::IsProcRunning(UTSHandle))
248   Вызывает FPlatformProcess::Sleep(0.1f)
249   Если (!FPlatformProcess::IsApplicationRunning(*UnrealTraceServerName))
251     Вызывает Test->AddInfo(TEXT("UTS not started yet"))
252     Переходит к следующей итерации — continue;
254   Если (!IsUnrealTraceServerReady())
256     Вызывает Test->AddInfo(TEXT("UTS not ready yet"))
257     Переходит к следующей итерации — continue;
259   Вызывает Test->AddInfo(TEXT("UTS is ready"))
260   Возвращает true
263 Вызывает Test->AddError(TEXT("UTS failed to start"))
264 Если (!FPlatformProcess::IsProcRunning(UTSHandle))
266   Объявляет — FString StringOutput = FPlatformProcess::ReadPipe(PipeOutput);
267   Объявляет — int32 ExitCode = 0;
268   Вызывает FPlatformProcess::GetProcReturnCode(UTSHandle, &ExitCode)
269   Вызывает Test->AddError(FString::Printf(TEXT("UTS exitcode=%d stdout:\n%s"), ExitCode, *StringOutput))
271 Возвращает false
```

<a id="sym-977796"></a>

## FInsightsTestUtils::KillUTS

Source/Developer/TraceInsights/Private/Insights/Tests/InsightsTestUtils.cpp, строка 276 · function

```
bool FInsightsTestUtils::KillUTS(double Timeout) const
```

AST · строки 276–310

```
278 Объявляет — const FString UnrealTraceServerName = TEXT("UnrealTraceServer");
280 Объявляет — const FString UTSPath = GetUTSPath();
281 Объявляет — FString UTSParameters = TEXT("kill");
282 Объявляет — constexpr bool bLaunchDetached = true;
283 Объявляет — constexpr bool bLaunchHidden = false;
284 Объявляет — constexpr bool bLaunchReallyHidden = false;
285 Объявляет — uint32 ProcessID = 0;
286 Объявляет — const int32 PriorityModifier = 0;
287 Объявляет — const TCHAR* OptionalWorkingDirectory = nullptr;
288 Объявляет — void* PipeWriteChild = nullptr;
289 Объявляет — void* PipeReadChild = nullptr;
290 Объявляет — FProcHandle UTSHandle = FPlatformProcess::CreateProc(*UTSPath, *UTSParameters, bLaunchDetached, bLaunchHidden, bLaunchReallyHidden, &ProcessID, PriorityModifier, OptionalWorkingDirectory, PipeWriteChild, PipeReadChild);
291 Если (!UTSHandle.IsValid())
293   Вызывает Test->AddError(TEXT("The UTSHandle should be valid"))
294   Возвращает false
297 Объявляет — double StartTime = FPlatformTime::Seconds();
298 Цикл с условием — while (FPlatformTime::Seconds() - StartTime < Timeout)
300   Вызывает FPlatformProcess::Sleep(0.1f)
301   Если (!FPlatformProcess::IsApplicationRunning(*UnrealTraceServerName))
303     Вызывает Test->AddInfo(TEXT("The UTS successfully killed"))
304     Возвращает true
308 Вызывает Test->AddError(TEXT("UTS failed to kill"))
309 Возвращает false
```

<a id="sym-977797"></a>

## FInsightsTestUtils::ResetSession

Source/Developer/TraceInsights/Private/Insights/Tests/InsightsTestUtils.cpp, строка 314 · function

```
void FInsightsTestUtils::ResetSession() const
```

AST · строки 314–322

```
316 Объявляет — using namespace UE::Insights;
317 Объявляет — TSharedPtr<FInsightsManager> InsightsManager = FInsightsManager::Get();
318 Если (InsightsManager.IsValid())
320   Вызывает InsightsManager->ResetSession()
```

<a id="sym-977798"></a>

## FInsightsTestUtils::CreateStoreClient

Source/Developer/TraceInsights/Private/Insights/Tests/InsightsTestUtils.cpp, строка 326 · function

```
TSharedPtr<UE::Trace::FStoreClient> FInsightsTestUtils::CreateStoreClient(const TCHAR * Host,int32 Port) const
```

AST · строки 326–336

```
328 Объявляет — TUniquePtr<UE::Trace::FStoreClient> StoreClient = UE::Trace::FStoreClient::Create(Host, Port);
329 Объявляет — TSharedPtr<UE::Trace::FStoreClient> SharedStoreClient = TSharedPtr<UE::Trace::FStoreClient>(StoreClient.Release());
330 Если (!SharedStoreClient.IsValid())
332   Вызывает Test->AddInfo(TEXT("The StoreClient shouldn't be null"))
335 Возвращает SharedStoreClient
```

<a id="sym-977799"></a>

## FInsightsTestUtils::GetValidSessionCount

Source/Developer/TraceInsights/Private/Insights/Tests/InsightsTestUtils.cpp, строка 340 · function

```
uint32 FInsightsTestUtils::GetValidSessionCount(TSharedPtr<UE::Trace::FStoreClient> StoreClient) const
```

AST · строки 340–345

```
342 Объявляет — uint32 SessionCount = StoreClient->GetSessionCount();
343 Вызывает Test->AddInfo(FString::Printf(TEXT("The SessionCount is %d"), SessionCount))
344 Возвращает SessionCount
```

<a id="sym-977800"></a>

## FInsightsTestUtils::FindTraceInfoByName

Source/Developer/TraceInsights/Private/Insights/Tests/InsightsTestUtils.cpp, строка 349 · function

```
const UE::Trace::FStoreClient::FTraceInfo * FInsightsTestUtils::FindTraceInfoByName(TSharedPtr<UE::Trace::FStoreClient> StoreClient,const FString & TraceName) const
```

AST · строки 349–377

```
351 Объявляет — uint32 SessionCount = GetValidSessionCount(StoreClient);
353 Цикл — for (uint32 Index = 0; Index < SessionCount; ++Index)
355   Объявляет — const UE::Trace::FStoreClient::FSessionInfo* SessionInfo = StoreClient->GetSessionInfo(Index);
356   Если (!SessionInfo)
358     Переходит к следующей итерации — continue;
361   Объявляет — uint32 TraceId = SessionInfo->GetTraceId();
362   Объявляет — const UE::Trace::FStoreClient::FTraceInfo* TraceInfo = StoreClient->GetTraceInfoById(TraceId);
363   Если (TraceInfo)
365     Объявляет — const FUtf8StringView Utf8TraceNameView = TraceInfo->GetName();
366     Объявляет — FString ActualTraceName(Utf8TraceNameView);
367     Если (TraceName.Contains(ActualTraceName))
369       Вызывает Test->AddInfo(FString::Printf(TEXT("The live trace is %s"), *ActualTraceName))
370       Возвращает TraceInfo
375 Вызывает Test->AddInfo(FString::Printf(TEXT("The trace with name %s does not have live status"), *TraceName))
376 Возвращает nullptr
```

<a id="sym-977801"></a>

## FInsightsTestUtils::GetMetadata

Source/Developer/TraceInsights/Private/Insights/Tests/InsightsTestUtils.cpp, строка 381 · function

```
bool FInsightsTestUtils::GetMetadata(const FString & TraceFilePath,TMap<FString,FString> & OutMetadata) const
```

AST · строки 381–415

```
383 Объявляет — TSharedPtr<const TraceServices::IAnalysisSession> Session = GetSession(*TraceFilePath);
384 Если (!Session)
386   Вызывает Test->AddError(TEXT("Unable to retrieve metadata from an invalid session."))
387   Возвращает false
390 Вызывает AnalyzeTrace(Session)
392 Объявляет — TraceServices::FAnalysisSessionReadScope SessionReadScope(*Session.Get());
393 Объявляет — const TraceServices::IDiagnosticsProvider* DiagnosticsProvider = TraceServices::ReadDiagnosticsProvider(*Session.Get());
394 Если (DiagnosticsProvider && DiagnosticsProvider->IsSessionInfoAvailable())
396   Объявляет — TraceServices::FSessionInfo SessionInfo = DiagnosticsProvider->GetSessionInfo();
398   Вызывает OutMetadata.Add("Platform", SessionInfo.Platform)
399   Вызывает OutMetadata.Add("AppName", SessionInfo.AppName)
400   Вызывает OutMetadata.Add("ProjectName", SessionInfo.ProjectName)
401   Вызывает OutMetadata.Add("Branch", SessionInfo.Branch)
402   Вызывает OutMetadata.Add("BuildVersion", SessionInfo.BuildVersion)
403   Вызывает OutMetadata.Add("EngineVersion", SessionInfo.EngineVersion)
404   Вызывает OutMetadata.Add("Changelist", FString::FromInt(SessionInfo.Changelist))
405   Вызывает OutMetadata.Add("BuildConfigurationType", LexToString(SessionInfo.ConfigurationType))
406   Вызывает OutMetadata.Add("BuildTargetType", LexToString(SessionInfo.TargetType))
407   Вызывает OutMetadata.Add("CommandLine", SessionInfo.CommandLine)
408   Вызывает OutMetadata.Add("VFSPaths", SessionInfo.VFSPaths)
410   Возвращает true
413 Вызывает Test->AddError(TEXT("Metadata map is empty"))
414 Возвращает false
```

<a id="sym-977802"></a>

## FInsightsTestUtils::IsTraceHasLiveStatus

Source/Developer/TraceInsights/Private/Insights/Tests/InsightsTestUtils.cpp, строка 419 · function

```
bool FInsightsTestUtils::IsTraceHasLiveStatus(const FString & TraceName,const TCHAR * Host,int32 Port) const
```

AST · строки 419–435

```
421 Объявляет — TSharedPtr<UE::Trace::FStoreClient> StoreClient = CreateStoreClient(Host, Port);
422 Если (!StoreClient.IsValid())
424   Возвращает false
427 Объявляет — const UE::Trace::FStoreClient::FTraceInfo* TraceInfo = FindTraceInfoByName(StoreClient, TraceName);
428 Если (TraceInfo)
430   Вызывает Test->AddInfo(TEXT("Trace is live"))
431   Возвращает true
434 Возвращает false
```

<a id="sym-977803"></a>

## FInsightsTestUtils::GetLiveTrace

Source/Developer/TraceInsights/Private/Insights/Tests/InsightsTestUtils.cpp, строка 439 · function

```
FString FInsightsTestUtils::GetLiveTrace(const TCHAR * Host,int32 Port) const
```

AST · строки 439–468

```
441 Объявляет — TSharedPtr<UE::Trace::FStoreClient> StoreClient = CreateStoreClient(Host, Port);
442 Если (!StoreClient.IsValid())
444   Возвращает TEXT("")
447 Объявляет — const uint32 SessionCount = GetValidSessionCount(StoreClient);
448 Цикл — for (uint32 Index = 0; Index < SessionCount; ++Index)
450   Объявляет — const UE::Trace::FStoreClient::FSessionInfo* SessionInfo = StoreClient->GetSessionInfo(Index);
451   Если (!SessionInfo)
453     Переходит к следующей итерации — continue;
456   Объявляет — uint32 TraceId = SessionInfo->GetTraceId();
457   Объявляет — const UE::Trace::FStoreClient::FTraceInfo* Info = StoreClient->GetTraceInfoById(TraceId);
458   Если (Info)
460     Объявляет — FString LiveTraceName(static_cast<FString>(Info->GetName()));
461     Записывает в LiveTraceName значение LiveTraceName + TEXT(".utrace")
462     Возвращает LiveTraceName
466 Вызывает Test->AddInfo(TEXT("There isn't any live trace"))
467 Возвращает TEXT("")
```

<a id="sym-977804"></a>

## FInsightsTestUtils::FInsightsTestUtils::GetUTSPath

Source/Developer/TraceInsights/Private/Insights/Tests/InsightsTestUtils.cpp, строка 472 · function

```
FString FInsightsTestUtils::FInsightsTestUtils::GetUTSPath() const
```

Границы Ctags · строки 472–500

```
474 Ветка препроцессора — #if PLATFORM_WINDOWS
475   Объявляет — const FString EnginePathToUTS = FString(TEXT("Engine/Binaries/Win64/UnrealTraceServer.exe"));
478 Ветка препроцессора — #if PLATFORM_MAC
479   Объявляет — const FString EnginePathToUTS = FString(TEXT("Engine/Binaries/Mac/UnrealTraceServer"));
482 Ветка препроцессора — #if PLATFORM_LINUX
483   Объявляет — const FString EnginePathToUTS = FString(TEXT("Engine/Binaries/Linux/UnrealTraceServer"));
486 Объявляет — FString EntireUTSPath;
487 Объявляет — FString RootDirectory = FPaths::RootDir();
488 Цикл с условием — while (FPaths::DirectoryExists(RootDirectory))
490   Записывает в EntireUTSPath значение FPaths::Combine(*RootDirectory, EnginePathToUTS)
491   Если (FPaths::FileExists(EntireUTSPath))
493     Возвращает EntireUTSPath
495   Записывает в RootDirectory значение FPaths::GetPath(RootDirectory)
498 Вызывает Test->AddError(TEXT("Coudln't find UTS file"))
499 Возвращает {}
```

<a id="sym-977805"></a>

## FTraceInsightsUnitTest::RunTest

Source/Developer/TraceInsights/Private/Insights/Tests/UnitTests.cpp, строка 11 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FTraceInsightsUnitTest,UnitTests.GetData (),EAutomationTestFlags_ApplicationContextMask|EAutomationTestFlags::SmokeFilter)bool FTraceInsightsUnitTest::RunTest(const FString & Parameters)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 11–14

```
13 Возвращает true
```

<a id="sym-977806"></a>

## UE::Insights::TimingProfiler::INSIGHTS_IMPLEMENT_RTTI

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/GraphTracks/CounterGraphSeries.cpp, строка 22 · function

```
UE::Insights::TimingProfiler::INSIGHTS_IMPLEMENT_RTTI(FCounterGraphSeries)
```

Границы Ctags · строки 22–60

```
28 Объявляет — TSharedPtr<const TraceServices::IAnalysisSession> Session = UE::Insights::FInsightsManager::Get()->GetSession();
29 Если (Session.IsValid())
31   Объявляет — TraceServices::FAnalysisSessionReadScope SessionReadScope(*Session.Get());
32   Объявляет — const TraceServices::ICounterProvider& CountersProvider = TraceServices::ReadCounterProvider(*Session.Get());
33   Если (CounterId < CountersProvider.GetCounterCount())
35     Вызывает CountersProvider.ReadCounter(CounterId, [this](const TraceServices::ICounter& Counter) { const TCHAR* CounterName = Counter.GetName(); if (CounterName) { SetName(CounterName); } switch(Counter.GetDisplayHint()) { case TraceServices::CounterDisplayHint_Memory: Type = EGraphType::Memory; break; case TraceServices::CounterDisplayHint_Bandwidth: Type = EGraphType::Bandwidth; break; case TraceServices::CounterDisplayHint_Percent: Type = EGraphType::Percent; break; // case TraceServices::CounterDisplayHint_Time: // Type = EGraphType::Time; break; default: Type = EGraphType::Dimensionless; } bIsFloatingPoint = Counter.IsFloatingPoint(); })
```

<a id="sym-977807"></a>

## UE::Insights::TimingProfiler::INSIGHTS_IMPLEMENT_RTTI::__anone2c470140102

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/GraphTracks/CounterGraphSeries.cpp, строка 37 · function

```
UE::Insights::TimingProfiler::INSIGHTS_IMPLEMENT_RTTI::__anone2c470140102(const TraceServices::ICounter& Counter)
```

Лямбда AST · строки 37–57

```
36 Захват лямбды — [this]
38 Объявляет — const TCHAR* CounterName = Counter.GetName();
39 Если (CounterName)
41   Вызывает SetName(CounterName)
43 Выбор ветви — switch(Counter.GetDisplayHint())
45   Ветка TraceServices::CounterDisplayHint_Memory
46     Записывает в Type значение EGraphType::Memory
46     Выходит из ближайшего цикла или switch — break;
47   Ветка TraceServices::CounterDisplayHint_Bandwidth
48     Записывает в Type значение EGraphType::Bandwidth
48     Выходит из ближайшего цикла или switch — break;
49   Ветка TraceServices::CounterDisplayHint_Percent
50     Записывает в Type значение EGraphType::Percent
50     Выходит из ближайшего цикла или switch — break;
53   Ветка default
54     Записывает в Type значение EGraphType::Dimensionless
56 Записывает в bIsFloatingPoint значение Counter.IsFloatingPoint()
```

<a id="sym-977808"></a>

## UE::Insights::TimingProfiler::FCounterGraphSeries::FormatValue

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/GraphTracks/CounterGraphSeries.cpp, строка 64 · function

```
FString UE::Insights::TimingProfiler::FCounterGraphSeries::FormatValue(double Value) const
```

AST · строки 64–122

```
66 Выбор ветви — switch(Type)
68   Ветка EGraphType::Time
69     Возвращает FormatTimeAuto(Value)
71   Ветка EGraphType::Memory
73     Объявляет — const int64 MemValue = static_cast<int64>(Value);
74     Если (MemValue == 0)
76       Возвращает TEXT("0")
78     Если (MemValue < 1024)
80       Возвращает FString::Printf(TEXT("%s bytes"), *FText::AsNumber(MemValue).ToString())
82     Иначе
84       Объявляет — FNumberFormattingOptions FormattingOptions;
85       Записывает в FormattingOptions.MaximumFractionalDigits значение 2
86       Возвращает FString::Printf(TEXT("%s (%s bytes)"), *FText::AsMemory(MemValue, &FormattingOptions).ToString(), *FText::AsNumber(MemValue).ToString())
90   Ветка EGraphType::Bandwidth
92     Если (Value > 1024.0)
94       Объявляет — FNumberFormattingOptions FormattingOptions;
95       Записывает в FormattingOptions.MaximumFractionalDigits значение 2
96       Возвращает FString::Printf(TEXT("%s/s"), *FText::AsMemory(static_cast<int64>(Value), &FormattingOptions).ToString())
98     Иначе
100       Возвращает FString::Printf(TEXT("%s bytes/s"), *FText::AsNumber(Value).ToString())
104   Ветка EGraphType::Percent
106     Объявляет — FNumberFormattingOptions FormattingOptions;
107     Записывает в FormattingOptions.MaximumFractionalDigits значение 2
108     Возвращает FText::AsPercent(Value).ToString()
111   Ветка default
112     Если (bIsFloatingPoint)
114       Возвращает FString::Printf(TEXT("%g"), Value)
116     Иначе
118       Объявляет — const int64 Int64Value = static_cast<int64>(Value);
119       Возвращает FText::AsNumber(Int64Value).ToString()
```

<a id="sym-977809"></a>

## UE::Insights::TimingProfiler::FCounterGraphSeries::Update

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/GraphTracks/CounterGraphSeries.cpp, строка 126 · function

```
void UE::Insights::TimingProfiler::FCounterGraphSeries::Update(FTimingGraphTrack & GraphTrack,const FTimingTrackViewport & Viewport)
```

AST · строки 126–209

```
128 Объявляет — FGraphTrackBuilder Builder(GraphTrack, *this, Viewport);
130 Объявляет — TSharedPtr<const TraceServices::IAnalysisSession> Session = UE::Insights::FInsightsManager::Get()->GetSession();
131 Если (!Session.IsValid())
133   Завершает вызов без значения
136 Объявляет — TraceServices::FAnalysisSessionReadScope SessionReadScope(*Session.Get());
138 Объявляет — const TraceServices::ICounterProvider& CounterProvider = TraceServices::ReadCounterProvider(*Session.Get());
139 Вызывает CounterProvider.ReadCounter(CounterId, [this, &Viewport, &Builder, &GraphTrack] (const TraceServices::ICounter& Counter) { const float TopY = 4.0f; const float BottomY = GraphTrack.GetHeight() - 4.0f; if (IsAutoZoomEnabled() && TopY < BottomY) { double MinValue = std::numeric_limits<double>::infinity(); double MaxValue = -std::numeric_limits<double>::infinity(); if (Counter.IsFloatingPoint()) { Counter.EnumerateFloatValues(Viewport.GetStartTime(), Viewport.GetEndTime(), true, [&Builder, &MinValue, &MaxValue] (double Time, double Value) { if (Value < MinValue) { MinValue = Value; } if (Value > MaxValue) { MaxValue = Value; } }); } else { Counter.EnumerateValues(Viewport.GetStartTime(), Viewport.GetEndTime(), true, [&Builder, &MinValue, &MaxValue] (double Time, int64 IntValue) { const double Value = static_cast<double>(IntValue); if (Value < MinValue) { MinValue = Value; } if (Value > MaxValue) { MaxValue = Value; } }); } UpdateAutoZoom(TopY, BottomY, MinValue, MaxValue); } if (Counter.IsFloatingPoint()) { Counter.EnumerateFloatValues(Viewport.GetStartTime(), Viewport.GetEndTime(), true, [&Builder] (double Time, double Value) { //TODO: add a "value unit converter" Builder.AddEvent(Time, 0.0, Value); }); } else { Counter.EnumerateValues(Viewport.GetStartTime(), Viewport.GetEndTime(), true, [&Builder] (double Time, int64 IntValue) { //TODO: add a "value unit converter" Builder.AddEvent(Time, 0.0, static_cast<double>(IntValue)); }); } })
```

<a id="sym-977810"></a>

## UE::Insights::TimingProfiler::FCounterGraphSeries::Update::__anone2c470140202

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/GraphTracks/CounterGraphSeries.cpp, строка 142 · function

```
UE::Insights::TimingProfiler::FCounterGraphSeries::Update::__anone2c470140202(const TraceServices::ICounter& Counter)
```

Лямбда AST · строки 142–208

```
140 Захват лямбды — [this, &Viewport, &Builder, &GraphTrack]
143 Объявляет — const float TopY = 4.0f;
144 Объявляет — const float BottomY = GraphTrack.GetHeight() - 4.0f;
146 Если (IsAutoZoomEnabled() && TopY < BottomY)
148   Объявляет — double MinValue = std::numeric_limits<double>::infinity();
149   Объявляет — double MaxValue = -std::numeric_limits<double>::infinity();
151   Если (Counter.IsFloatingPoint())
153     Вызывает Counter.EnumerateFloatValues(Viewport.GetStartTime(), Viewport.GetEndTime(), true, [&Builder, &MinValue, &MaxValue] (double Time, double Value) { if (Value < MinValue) { MinValue = Value; } if (Value > MaxValue) { MaxValue = Value; } })
167   Иначе
169     Вызывает Counter.EnumerateValues(Viewport.GetStartTime(), Viewport.GetEndTime(), true, [&Builder, &MinValue, &MaxValue] (double Time, int64 IntValue) { const double Value = static_cast<double>(IntValue); if (Value < MinValue) { MinValue = Value; } if (Value > MaxValue) { MaxValue = Value; } })
185   Вызывает UpdateAutoZoom(TopY, BottomY, MinValue, MaxValue)
188 Если (Counter.IsFloatingPoint())
190   Вызывает Counter.EnumerateFloatValues(Viewport.GetStartTime(), Viewport.GetEndTime(), true, [&Builder] (double Time, double Value) { //TODO: add a "value unit converter" Builder.AddEvent(Time, 0.0, Value); })
198 Иначе
200   Вызывает Counter.EnumerateValues(Viewport.GetStartTime(), Viewport.GetEndTime(), true, [&Builder] (double Time, int64 IntValue) { //TODO: add a "value unit converter" Builder.AddEvent(Time, 0.0, static_cast<double>(IntValue)); })
```

<a id="sym-977811"></a>

## UE::Insights::TimingProfiler::FCounterGraphSeries::Update::__anone2c470140202::__anone2c470140302

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/GraphTracks/CounterGraphSeries.cpp, строка 156 · function

```
UE::Insights::TimingProfiler::FCounterGraphSeries::Update::__anone2c470140202::__anone2c470140302(double Time, double Value)
```

Лямбда AST · строки 156–165

```
154 Захват лямбды — [&Builder, &MinValue, &MaxValue]
157 Если (Value < MinValue)
159   Записывает в MinValue значение Value
161 Если (Value > MaxValue)
163   Записывает в MaxValue значение Value
```

<a id="sym-977812"></a>

## UE::Insights::TimingProfiler::FCounterGraphSeries::Update::__anone2c470140202::__anone2c470140402

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/GraphTracks/CounterGraphSeries.cpp, строка 172 · function

```
UE::Insights::TimingProfiler::FCounterGraphSeries::Update::__anone2c470140202::__anone2c470140402(double Time, int64 IntValue)
```

Лямбда AST · строки 172–182

```
170 Захват лямбды — [&Builder, &MinValue, &MaxValue]
173 Объявляет — const double Value = static_cast<double>(IntValue);
174 Если (Value < MinValue)
176   Записывает в MinValue значение Value
178 Если (Value > MaxValue)
180   Записывает в MaxValue значение Value
```

<a id="sym-977813"></a>

## UE::Insights::TimingProfiler::FCounterGraphSeries::Update::__anone2c470140202::__anone2c470140502

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/GraphTracks/CounterGraphSeries.cpp, строка 193 · function

```
UE::Insights::TimingProfiler::FCounterGraphSeries::Update::__anone2c470140202::__anone2c470140502(double Time, double Value)
```

Лямбда AST · строки 193–196

```
191 Захват лямбды — [&Builder]
195 Вызывает Builder.AddEvent(Time, 0.0, Value)
```

<a id="sym-977814"></a>

## UE::Insights::TimingProfiler::FCounterGraphSeries::Update::__anone2c470140202::__anone2c470140602

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/GraphTracks/CounterGraphSeries.cpp, строка 203 · function

```
UE::Insights::TimingProfiler::FCounterGraphSeries::Update::__anone2c470140202::__anone2c470140602(double Time, int64 IntValue)
```

Лямбда AST · строки 203–206

```
201 Захват лямбды — [&Builder]
205 Вызывает Builder.AddEvent(Time, 0.0, static_cast<double>(IntValue))
```

<a id="sym-977815"></a>

## UE::Insights::TimingProfiler::FCounterGraphSeries::FCounterGraphSeries

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/GraphTracks/CounterGraphSeries.h, строка 18 · function

```
UE::Insights::TimingProfiler::FCounterGraphSeries::FCounterGraphSeries(uint32 InCounterId)
```

AST · строки 18–18

```
18 Инициализирует — : CounterId(InCounterId)
18 Пустое тело функции.
```

<a id="sym-977816"></a>

## UE::Insights::TimingProfiler::FCounterGraphSeries::~FCounterGraphSeries

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/GraphTracks/CounterGraphSeries.h, строка 19 · prototype

```
UE::Insights::TimingProfiler::FCounterGraphSeries::~FCounterGraphSeries()
```

Явное объявление · строки 19–19

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-977817"></a>

## UE::Insights::TimingProfiler::FCounterGraphSeries::InitFromProvider

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/GraphTracks/CounterGraphSeries.h, строка 21 · prototype

```
void UE::Insights::TimingProfiler::FCounterGraphSeries::InitFromProvider()
```

Реализация для этой записи пока не установлена.

<a id="sym-977818"></a>

## UE::Insights::TimingProfiler::FCounterGraphSeries::FormatValue

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/GraphTracks/CounterGraphSeries.h, строка 22 · prototype

```
FString UE::Insights::TimingProfiler::FCounterGraphSeries::FormatValue(double Value) const
```

[Разбор связанной реализации](symbols-0978.md#sym-977808)

<a id="sym-977819"></a>

## UE::Insights::TimingProfiler::FCounterGraphSeries::GetCounterId

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/GraphTracks/CounterGraphSeries.h, строка 23 · function

```
uint32 UE::Insights::TimingProfiler::FCounterGraphSeries::GetCounterId() const
```

AST · строки 23–23

```
23 Возвращает CounterId
```

<a id="sym-977820"></a>

## UE::Insights::TimingProfiler::FCounterGraphSeries::IsTimeUnit

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/GraphTracks/CounterGraphSeries.h, строка 24 · function

```
bool UE::Insights::TimingProfiler::FCounterGraphSeries::IsTimeUnit() const
```

Результат определяет оператор == для левого операнда Type и правого операнда EGraphType::Time.

AST · строки 24–24

```
24 Возвращает Type == EGraphType::Time
```

<a id="sym-977821"></a>

## UE::Insights::TimingProfiler::FCounterGraphSeries::Update

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/GraphTracks/CounterGraphSeries.h, строка 25 · prototype

```
void UE::Insights::TimingProfiler::FCounterGraphSeries::Update(FTimingGraphTrack & GraphTrack,const FTimingTrackViewport & Viewport)
```

[Разбор связанной реализации](symbols-0978.md#sym-977809)

<a id="sym-977822"></a>

## UE::Insights::TimingProfiler::INSIGHTS_IMPLEMENT_RTTI

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/GraphTracks/FrameGraphSeries.cpp, строка 24 · function

```
UE::Insights::TimingProfiler::INSIGHTS_IMPLEMENT_RTTI(FFrameGraphSeries)
```

Границы Ctags · строки 24–38

```
30 Если (Value != 0.0)
32   Возвращает FString::Printf(TEXT("%s (%g fps)"), *FormatTimeAuto(Value), 1.0 / Value)
34 Иначе
36   Возвращает FString(TEXT("0"))
```

<a id="sym-977823"></a>

## UE::Insights::TimingProfiler::CreateGameFrameGraphSeries

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/GraphTracks/FrameGraphSeries.cpp, строка 42 · function

```
TSharedRef<FFrameGraphSeries> UE::Insights::TimingProfiler::CreateGameFrameGraphSeries(const FGraphValueViewport & SharedValueViewport)
```

AST · строки 42–55

```
44 Объявляет — TSharedRef<FFrameGraphSeries> NewSeries = MakeShared<FFrameGraphSeries>(TraceFrameType_Game);
45 Объявляет — FFrameGraphSeries& Series = *NewSeries;
47 Вызывает Series.SetName(TEXT("Game Frames"))
48 Вызывает Series.SetDescription(TEXT("Duration of Game frames"))
49 Вызывает Series.SetColor(FLinearColor(0.3f, 0.3f, 1.0f, 1.0f), FLinearColor(1.0f, 1.0f, 1.0f, 1.0f))
50 Вызывает Series.SetBaselineY(SharedValueViewport.GetBaselineY())
51 Вызывает Series.SetScaleY(SharedValueViewport.GetScaleY())
52 Вызывает Series.EnableSharedViewport()
54 Возвращает NewSeries
```

<a id="sym-977824"></a>

## UE::Insights::TimingProfiler::CreateRenderingFrameGraphSeries

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/GraphTracks/FrameGraphSeries.cpp, строка 59 · function

```
TSharedRef<FFrameGraphSeries> UE::Insights::TimingProfiler::CreateRenderingFrameGraphSeries(const FGraphValueViewport & SharedValueViewport)
```

AST · строки 59–72

```
61 Объявляет — TSharedRef<FFrameGraphSeries> NewSeries = MakeShared<FFrameGraphSeries>(TraceFrameType_Rendering);
62 Объявляет — FFrameGraphSeries& Series = *NewSeries;
64 Вызывает Series.SetName(TEXT("Rendering Frames"))
65 Вызывает Series.SetDescription(TEXT("Duration of Rendering frames"))
66 Вызывает Series.SetColor(FLinearColor(1.0f, 0.3f, 0.3f, 1.0f), FLinearColor(1.0f, 1.0f, 1.0f, 1.0f))
67 Вызывает Series.SetBaselineY(SharedValueViewport.GetBaselineY())
68 Вызывает Series.SetScaleY(SharedValueViewport.GetScaleY())
69 Вызывает Series.EnableSharedViewport()
71 Возвращает NewSeries
```

<a id="sym-977825"></a>

## UE::Insights::TimingProfiler::FFrameGraphSeries::Update

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/GraphTracks/FrameGraphSeries.cpp, строка 76 · function

```
void UE::Insights::TimingProfiler::FFrameGraphSeries::Update(FTimingGraphTrack & GraphTrack,const FTimingTrackViewport & Viewport)
```

AST · строки 76–106

```
78 Объявляет — FGraphTrackBuilder Builder(GraphTrack, *this, Viewport);
80 Объявляет — TSharedPtr<const TraceServices::IAnalysisSession> Session = UE::Insights::FInsightsManager::Get()->GetSession();
81 Если (!Session.IsValid())
83   Завершает вызов без значения
86 Объявляет — TraceServices::FAnalysisSessionReadScope SessionReadScope(*Session.Get());
88 Объявляет — const TraceServices::IFrameProvider& FramesProvider = ReadFrameProvider(*Session.Get());
90 Объявляет — const TArray64<double>& FrameStartTimes = FramesProvider.GetFrameStartTimes(FrameType);
92 Объявляет — const int64 StartLowerBound = Algo::LowerBound(FrameStartTimes, Viewport.GetStartTime());
93 Объявляет — const uint64 StartIndex = (StartLowerBound > 1) ? StartLowerBound - 2 : 0;
95 Объявляет — const int64 EndLowerBound = Algo::LowerBound(FrameStartTimes, Viewport.GetEndTime());
96 Объявляет — const uint64 EndIndex = EndLowerBound + 1;
98 Вызывает FramesProvider.EnumerateFrames(FrameType, StartIndex, EndIndex, [&Builder] (const TraceServices::FFrame& Frame) { //TODO: add a "frame converter" (i.e. to fps, milliseconds or seconds) const double Duration = Frame.EndTime - Frame.StartTime; Builder.AddEvent(Frame.StartTime, Duration, Duration); })
```

<a id="sym-977826"></a>

## UE::Insights::TimingProfiler::FFrameGraphSeries::Update::__anon37cd48df0102

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/GraphTracks/FrameGraphSeries.cpp, строка 101 · function

```
UE::Insights::TimingProfiler::FFrameGraphSeries::Update::__anon37cd48df0102(const TraceServices::FFrame& Frame)
```

Лямбда AST · строки 101–105

```
99 Захват лямбды — [&Builder]
103 Объявляет — const double Duration = Frame.EndTime - Frame.StartTime;
104 Вызывает Builder.AddEvent(Frame.StartTime, Duration, Duration)
```

<a id="sym-977827"></a>

## UE::Insights::TimingProfiler::FFrameGraphSeries::FFrameGraphSeries

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/GraphTracks/FrameGraphSeries.h, строка 22 · function

```
UE::Insights::TimingProfiler::FFrameGraphSeries::FFrameGraphSeries(ETraceFrameType InFrameType)
```

AST · строки 22–22

```
22 Инициализирует — : FrameType(InFrameType)
22 Пустое тело функции.
```

<a id="sym-977828"></a>

## UE::Insights::TimingProfiler::FFrameGraphSeries::~FFrameGraphSeries

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/GraphTracks/FrameGraphSeries.h, строка 23 · prototype

```
UE::Insights::TimingProfiler::FFrameGraphSeries::~FFrameGraphSeries()
```

Явное объявление · строки 23–23

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-977829"></a>

## UE::Insights::TimingProfiler::FFrameGraphSeries::GetFrameType

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/GraphTracks/FrameGraphSeries.h, строка 25 · function

```
ETraceFrameType UE::Insights::TimingProfiler::FFrameGraphSeries::GetFrameType() const
```

AST · строки 25–25

```
25 Возвращает FrameType
```

<a id="sym-977830"></a>

## UE::Insights::TimingProfiler::FFrameGraphSeries::IsTimeUnit

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/GraphTracks/FrameGraphSeries.h, строка 26 · function

```
bool UE::Insights::TimingProfiler::FFrameGraphSeries::IsTimeUnit() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 26–26

```
26 Возвращает true
```

<a id="sym-977831"></a>

## UE::Insights::TimingProfiler::FFrameGraphSeries::FormatValue

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/GraphTracks/FrameGraphSeries.h, строка 28 · prototype

```
FString UE::Insights::TimingProfiler::FFrameGraphSeries::FormatValue(double Value) const
```

Реализация для этой записи пока не установлена.

<a id="sym-977832"></a>

## UE::Insights::TimingProfiler::FFrameGraphSeries::Update

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/GraphTracks/FrameGraphSeries.h, строка 29 · prototype

```
void UE::Insights::TimingProfiler::FFrameGraphSeries::Update(FTimingGraphTrack & GraphTrack,const FTimingTrackViewport & Viewport)
```

[Разбор связанной реализации](symbols-0978.md#sym-977825)

<a id="sym-977833"></a>

## UE::Insights::TimingProfiler::CreateGameFrameGraphSeries

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/GraphTracks/FrameGraphSeries.h, строка 35 · prototype

```
TSharedRef<FFrameGraphSeries> UE::Insights::TimingProfiler::CreateGameFrameGraphSeries(const FGraphValueViewport & SharedValueViewport)
```

[Разбор связанной реализации](symbols-0978.md#sym-977823)

<a id="sym-977834"></a>

## UE::Insights::TimingProfiler::CreateRenderingFrameGraphSeries

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/GraphTracks/FrameGraphSeries.h, строка 36 · prototype

```
TSharedRef<FFrameGraphSeries> UE::Insights::TimingProfiler::CreateRenderingFrameGraphSeries(const FGraphValueViewport & SharedValueViewport)
```

[Разбор связанной реализации](symbols-0978.md#sym-977824)

<a id="sym-977835"></a>

## UE::Insights::TimingProfiler::INSIGHTS_IMPLEMENT_RTTI

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/GraphTracks/FrameStatsTimerGraphSeries.cpp, строка 27 · function

```
UE::Insights::TimingProfiler::INSIGHTS_IMPLEMENT_RTTI(FFrameStatsTimerGraphSeries)
```

Возвращает результат FormatTimeAuto с аргументами Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 27–34

```
33 Возвращает FormatTimeAuto(Value)
```

<a id="sym-977836"></a>

## UE::Insights::TimingProfiler::FFrameStatsTimerGraphSeries::Update

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/GraphTracks/FrameStatsTimerGraphSeries.cpp, строка 38 · function

```
void UE::Insights::TimingProfiler::FFrameStatsTimerGraphSeries::Update(FTimingGraphTrack & GraphTrack,const FTimingTrackViewport & Viewport)
```

AST · строки 38–130

```
40 Объявляет — FGraphTrackBuilder Builder(GraphTrack, *this, Viewport);
42 Объявляет — TSharedPtr<const TraceServices::IAnalysisSession> Session = UE::Insights::FInsightsManager::Get()->GetSession();
43 Если (!Session.IsValid())
45   Завершает вызов без значения
48 Объявляет — TSet<uint32> VisibleTimelines;
49 Вызывает GraphTrack.GetVisibleTimelineIndexes(VisibleTimelines)
51 Объявляет — TSet<uint32> VisibleCpuSamplingThreads;
52 Вызывает GraphTrack.GetVisibleCpuSamplingThreads(VisibleCpuSamplingThreads)
54 Объявляет — double SessionDuration = 0.0;
56 Объявляет — TraceServices::FAnalysisSessionReadScope SessionReadScope(*Session.Get());
57 Записывает в SessionDuration значение Session->GetDurationSeconds()
60 Если (CachedSessionDuration != SessionDuration || CachedTimelineCount != VisibleTimelines.Num() || CachedCpuSamplingTimelineCount != VisibleCpuSamplingThreads.Num())
64   Записывает в CachedSessionDuration значение SessionDuration
65   Записывает в CachedTimelineCount значение VisibleTimelines.Num()
66   Записывает в CachedCpuSamplingTimelineCount значение VisibleCpuSamplingThreads.Num()
67   Вызывает FrameStatsCachedEvents.Empty()
69   Объявляет — TraceServices::FAnalysisSessionReadScope SessionReadScope(*Session.Get());
71   Объявляет — const TraceServices::IFrameProvider& FramesProvider = ReadFrameProvider(*Session.Get());
73   Объявляет — uint64 FrameCount = FramesProvider.GetFrameCount(FrameType);
74   Если (FrameCount == 0)
76     Завершает вызов без значения
79   Вызывает FramesProvider.EnumerateFrames(FrameType, 0ull, FrameCount, [this] (const TraceServices::FFrame& Frame) { FFrameStatsCachedEvent Event; Event.FrameStartTime = Frame.StartTime; Event.FrameEndTime = Frame.EndTime; Event.Duration.store(0.0f); FrameStatsCachedEvents.Add(Event); })
91   Если (VisibleTimelines.Num() > 0)
93     Вызывает FFrameStatsHelper::ComputeFrameStatsForTimer(FrameStatsCachedEvents, TimerId, VisibleTimelines)
97   Если (VisibleCpuSamplingThreads.Num() > 0)
99     Объявляет — const TraceServices::IStackSamplesProvider* StackSamplesProvider = TraceServices::ReadStackSamplesProvider(*Session.Get());
100     Если (StackSamplesProvider)
102       Перебор — for (uint32 ThreadId : VisibleCpuSamplingThreads)
104         Объявляет — TraceServices::FProviderReadScopeLock _(*StackSamplesProvider);
105         Объявляет — const TraceServices::ITimingProfilerProvider::Timeline& Timeline = *StackSamplesProvider->GetTimeline(ThreadId);
106         Вызывает FFrameStatsHelper::ComputeFrameStatsForTimer(FrameStatsCachedEvents, TimerId, Timeline)
112 Если (FrameStatsCachedEvents.Num() > 0)
114   Объявляет — int32 StartIndex = Algo::UpperBoundBy(FrameStatsCachedEvents, Viewport.GetStartTime(), &FFrameStatsCachedEvent::FrameStartTime);
115   Если (StartIndex > 0)
117     Операция — StartIndex--
119   Объявляет — int32 EndIndex = Algo::UpperBoundBy(FrameStatsCachedEvents, Viewport.GetEndTime(), &FFrameStatsCachedEvent::FrameStartTime);
120   Если (EndIndex < FrameStatsCachedEvents.Num())
122     Операция — EndIndex++
124   Цикл — for (int32 Index = StartIndex; Index < EndIndex; ++Index)
126     Объявляет — const FFrameStatsCachedEvent& Entry = FrameStatsCachedEvents[Index];
127     Вызывает Builder.AddEvent(Entry.FrameStartTime, Entry.Duration.load(), Entry.Duration.load())
```

<a id="sym-977837"></a>

## UE::Insights::TimingProfiler::FFrameStatsTimerGraphSeries::Update::__anon6fe0728f0102

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/GraphTracks/FrameStatsTimerGraphSeries.cpp, строка 82 · function

```
UE::Insights::TimingProfiler::FFrameStatsTimerGraphSeries::Update::__anon6fe0728f0102(const TraceServices::FFrame& Frame)
```

Лямбда AST · строки 82–88

```
80 Захват лямбды — [this]
83 Объявляет — FFrameStatsCachedEvent Event;
84 Записывает в Event.FrameStartTime значение Frame.StartTime
85 Записывает в Event.FrameEndTime значение Frame.EndTime
86 Вызывает Event.Duration.store(0.0f)
87 Вызывает FrameStatsCachedEvents.Add(Event)
```

<a id="sym-977838"></a>

## UE::Insights::TimingProfiler::FFrameStatsTimerGraphSeries::FFrameStatsTimerGraphSeries

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/GraphTracks/FrameStatsTimerGraphSeries.h, строка 19 · function

```
UE::Insights::TimingProfiler::FFrameStatsTimerGraphSeries::FFrameStatsTimerGraphSeries(uint32 InTimerId,ETraceFrameType InFrameType)
```

AST · строки 19–19

```
19 Инициализирует — : TimerId(InTimerId), FrameType(InFrameType)
19 Пустое тело функции.
```

<a id="sym-977839"></a>

## UE::Insights::TimingProfiler::FFrameStatsTimerGraphSeries::~FFrameStatsTimerGraphSeries

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/GraphTracks/FrameStatsTimerGraphSeries.h, строка 20 · prototype

```
UE::Insights::TimingProfiler::FFrameStatsTimerGraphSeries::~FFrameStatsTimerGraphSeries()
```

Явное объявление · строки 20–20

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-977840"></a>

## UE::Insights::TimingProfiler::FFrameStatsTimerGraphSeries::GetTimerId

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/GraphTracks/FrameStatsTimerGraphSeries.h, строка 22 · function

```
uint32 UE::Insights::TimingProfiler::FFrameStatsTimerGraphSeries::GetTimerId() const
```

AST · строки 22–22

```
22 Возвращает TimerId
```

<a id="sym-977841"></a>

## UE::Insights::TimingProfiler::FFrameStatsTimerGraphSeries::GetFrameType

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/GraphTracks/FrameStatsTimerGraphSeries.h, строка 23 · function

```
ETraceFrameType UE::Insights::TimingProfiler::FFrameStatsTimerGraphSeries::GetFrameType() const
```

AST · строки 23–23

```
23 Возвращает FrameType
```

<a id="sym-977842"></a>

## UE::Insights::TimingProfiler::FFrameStatsTimerGraphSeries::IsTimer

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/GraphTracks/FrameStatsTimerGraphSeries.h, строка 24 · function

```
bool UE::Insights::TimingProfiler::FFrameStatsTimerGraphSeries::IsTimer(uint32 InTimerId) const
```

Результат определяет оператор == для левого операнда TimerId и правого операнда InTimerId.

AST · строки 24–24

```
24 Возвращает TimerId == InTimerId
```

<a id="sym-977843"></a>

## UE::Insights::TimingProfiler::FFrameStatsTimerGraphSeries::IsTimeUnit

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/GraphTracks/FrameStatsTimerGraphSeries.h, строка 25 · function

```
bool UE::Insights::TimingProfiler::FFrameStatsTimerGraphSeries::IsTimeUnit() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 25–25

```
25 Возвращает true
```

<a id="sym-977844"></a>

## UE::Insights::TimingProfiler::FFrameStatsTimerGraphSeries::FormatValue

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/GraphTracks/FrameStatsTimerGraphSeries.h, строка 27 · prototype

```
FString UE::Insights::TimingProfiler::FFrameStatsTimerGraphSeries::FormatValue(double Value) const
```

Реализация для этой записи пока не установлена.

<a id="sym-977845"></a>

## UE::Insights::TimingProfiler::FFrameStatsTimerGraphSeries::Update

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/GraphTracks/FrameStatsTimerGraphSeries.h, строка 28 · prototype

```
void UE::Insights::TimingProfiler::FFrameStatsTimerGraphSeries::Update(FTimingGraphTrack & GraphTrack,const FTimingTrackViewport & Viewport)
```

[Разбор связанной реализации](symbols-0978.md#sym-977836)

<a id="sym-977846"></a>

## UE::Insights::TimingProfiler::INSIGHTS_IMPLEMENT_RTTI

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/GraphTracks/TimerGraphSeries.cpp, строка 26 · function

```
UE::Insights::TimingProfiler::INSIGHTS_IMPLEMENT_RTTI(FTimerGraphSeries)
```

Возвращает результат FormatTimeAuto с аргументами Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 26–33

```
32 Возвращает FormatTimeAuto(Value)
```

<a id="sym-977847"></a>

## UE::Insights::TimingProfiler::FTimerGraphSeries::Update

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/GraphTracks/TimerGraphSeries.cpp, строка 37 · function

```
void UE::Insights::TimingProfiler::FTimerGraphSeries::Update(FTimingGraphTrack & GraphTrack,const FTimingTrackViewport & Viewport)
```

AST · строки 37–174

```
39 Объявляет — FGraphTrackBuilder Builder(GraphTrack, *this, Viewport);
41 Объявляет — TSharedPtr<const TraceServices::IAnalysisSession> Session = UE::Insights::FInsightsManager::Get()->GetSession();
42 Если (!Session.IsValid())
44   Завершает вызов без значения
47 Объявляет — TSet<uint32> VisibleTimelines;
48 Вызывает GraphTrack.GetVisibleTimelineIndexes(VisibleTimelines)
50 Объявляет — TSet<uint32> VisibleCpuSamplingThreads;
51 Вызывает GraphTrack.GetVisibleCpuSamplingThreads(VisibleCpuSamplingThreads)
53 Объявляет — double SessionDuration = 0.0;
55 Объявляет — TraceServices::FAnalysisSessionReadScope SessionReadScope(*Session.Get());
56 Записывает в SessionDuration значение Session->GetDurationSeconds()
59 Если (CachedSessionDuration != SessionDuration || CachedTimelineCount != VisibleTimelines.Num() || CachedCpuSamplingTimelineCount != VisibleCpuSamplingThreads.Num())
63   Записывает в CachedSessionDuration значение SessionDuration
64   Записывает в CachedTimelineCount значение VisibleTimelines.Num()
65   Записывает в CachedCpuSamplingTimelineCount значение VisibleCpuSamplingThreads.Num()
66   Вызывает CachedEvents.Empty()
68   Объявляет — uint32 NumTimelinesContainingEvent = 0;
70   Объявляет — const TraceServices::ITimingProfilerProvider* TimingProfilerProvider = TraceServices::ReadTimingProfilerProvider(*Session.Get());
71   Если (TimingProfilerProvider)
73     Объявляет — TraceServices::FAnalysisSessionReadScope SessionReadScope(*Session.Get());
75     Объявляет — const TraceServices::ITimingProfilerTimerReader& TimerReader = TimingProfilerProvider->GetTimerReader();
77     Объявляет — auto TimelineCallback = [this, SessionDuration, &GraphTrack, &TimerReader, &Viewport, &NumTimelinesContainingEvent] (const TraceServices::ITimingProfilerProvider::Timeline& Timeline) { TArray<TArray<FSimpleTimingEvent>> Events; TraceServices::ITimingProfilerTimeline::EnumerateAsyncParams Params; Params.IntervalStart = 0; Params.IntervalEnd = SessionDuration; Params.Resolution = 0.0; Params.SetupCallback = [&Events] (uint32 NumTasks) { Events.AddDefaulted(NumTasks); }; Params.EventRangeCallback = [this, &Events, &TimerReader] (double StartTime, double EndTime, uint32 Depth, const TraceServices::FTimingProfilerEvent& Event, uint32 TaskIndex) { const TraceServices::FTimingProfilerTimer* Timer = TimerReader.GetTimer(Event.TimerIndex); if (ensure(Timer != nullptr)) { if (Timer->Id == TimerId) { const double Duration = EndTime - StartTime; Events[TaskIndex].Add({ StartTime, Duration }); } } return TraceServices::EEventEnumerate::Continue; }; Timeline.EnumerateEventsDownSampledAsync(Params); int32 NumOfCachedEvents = CachedEvents.Num(); for (auto& Array : Events) //-V1078 { for (auto& Event : Array) { CachedEvents.Add(Event); } Array.Empty(); } if (NumOfCachedEvents != CachedEvents.Num()) { ++NumTimelinesContainingEvent; } };
127     Перебор — for (uint32 TimelineIndex : VisibleTimelines)
129       Вызывает TimingProfilerProvider->ReadTimeline(TimelineIndex, TimelineCallback)
133     Если (VisibleCpuSamplingThreads.Num() > 0)
135       Объявляет — const TraceServices::IStackSamplesProvider* StackSamplesProvider = TraceServices::ReadStackSamplesProvider(*Session.Get());
136       Если (StackSamplesProvider)
138         Перебор — for (uint32 ThreadId : VisibleCpuSamplingThreads)
140           Объявляет — TraceServices::FProviderReadScopeLock _(*StackSamplesProvider);
141           Объявляет — const TraceServices::ITimingProfilerProvider::Timeline& Timeline = *StackSamplesProvider->GetTimeline(ThreadId);
142           Вызывает TimelineCallback(Timeline)
150   Если (NumTimelinesContainingEvent > 1)
152     Вызывает CachedEvents.Sort(&CompareEventsByStartTime)
156 Если (CachedEvents.Num() > 0)
158   Объявляет — int32 StartIndex = Algo::UpperBoundBy(CachedEvents, Viewport.GetStartTime(), &FSimpleTimingEvent::StartTime);
159   Если (StartIndex > 0)
161     Операция — StartIndex--
163   Объявляет — int32 EndIndex = Algo::UpperBoundBy(CachedEvents, Viewport.GetEndTime(), &FSimpleTimingEvent::StartTime);
164   Если (EndIndex < CachedEvents.Num())
166     Операция — EndIndex++
168   Цикл — for (int32 Index = StartIndex; Index < EndIndex; ++Index)
170     Объявляет — const FSimpleTimingEvent& Event = CachedEvents[Index];
171     Вызывает Builder.AddEvent(Event.StartTime, Event.Duration, Event.Duration)
```

<a id="sym-977848"></a>

## UE::Insights::TimingProfiler::FTimerGraphSeries::Update::__anon5b31afd50102

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/GraphTracks/TimerGraphSeries.cpp, строка 80 · function

```
UE::Insights::TimingProfiler::FTimerGraphSeries::Update::__anon5b31afd50102(const TraceServices::ITimingProfilerProvider::Timeline& Timeline)
```

Лямбда AST · строки 80–124

```
78 Захват лямбды — [this, SessionDuration, &GraphTrack, &TimerReader, &Viewport, &NumTimelinesContainingEvent]
81 Объявляет — TArray<TArray<FSimpleTimingEvent>> Events;
83 Объявляет — TraceServices::ITimingProfilerTimeline::EnumerateAsyncParams Params;
84 Записывает в Params.IntervalStart значение 0
85 Записывает в Params.IntervalEnd значение SessionDuration
86 Записывает в Params.Resolution значение 0.0
87 Записывает в Params.SetupCallback значение [&Events] (uint32 NumTasks) { Events.AddDefaulted(NumTasks); }
93 Записывает в Params.EventRangeCallback значение [this, &Events, &TimerReader] (double StartTime, double EndTime, uint32 Depth, const TraceServices::FTimingProfilerEvent& Event, uint32 TaskIndex) { const TraceServices::FTimingProfilerTimer* Timer = TimerReader.GetTimer(Event.TimerIndex); if (ensure(Timer != nullptr)) { if (Timer->Id == TimerId) { const double Duration = EndTime - StartTime; Events[TaskIndex].Add({ StartTime, Duration }); } } return TraceServices::EEventEnumerate::Continue; }
108 Вызывает Timeline.EnumerateEventsDownSampledAsync(Params)
110 Объявляет — int32 NumOfCachedEvents = CachedEvents.Num();
111 Перебор — for (auto& Array : Events) //-V1078
113   Перебор — for (auto& Event : Array)
115     Вызывает CachedEvents.Add(Event)
117   Вызывает Array.Empty()
120 Если (NumOfCachedEvents != CachedEvents.Num())
122   Операция — ++NumTimelinesContainingEvent
```

<a id="sym-977849"></a>

## UE::Insights::TimingProfiler::FTimerGraphSeries::Update::__anon5b31afd50102::__anon5b31afd50202

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/GraphTracks/TimerGraphSeries.cpp, строка 90 · function

```
UE::Insights::TimingProfiler::FTimerGraphSeries::Update::__anon5b31afd50102::__anon5b31afd50202(uint32 NumTasks)
```

Лямбда AST · строки 90–92

```
88 Захват лямбды — [&Events]
91 Вызывает Events.AddDefaulted(NumTasks)
```

<a id="sym-977850"></a>

## UE::Insights::TimingProfiler::FTimerGraphSeries::Update::__anon5b31afd50102::__anon5b31afd50302

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/GraphTracks/TimerGraphSeries.cpp, строка 96 · function

```
UE::Insights::TimingProfiler::FTimerGraphSeries::Update::__anon5b31afd50102::__anon5b31afd50302(double StartTime, double EndTime, uint32 Depth, const TraceServices::FTimingProfilerEvent& Event, uint32 TaskIndex)
```

Лямбда AST · строки 96–107

```
94 Захват лямбды — [this, &Events, &TimerReader]
97 Объявляет — const TraceServices::FTimingProfilerTimer* Timer = TimerReader.GetTimer(Event.TimerIndex);
98 Если (ensure(Timer != nullptr))
100   Если (Timer->Id == TimerId)
102     Объявляет — const double Duration = EndTime - StartTime;
103     Вызывает Events[TaskIndex].Add({ StartTime, Duration })
106 Возвращает TraceServices::EEventEnumerate::Continue
```

<a id="sym-977851"></a>

## UE::Insights::TimingProfiler::FTimerGraphSeries::FTimerGraphSeries

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/GraphTracks/TimerGraphSeries.h, строка 25 · function

```
UE::Insights::TimingProfiler::FTimerGraphSeries::FTimerGraphSeries(uint32 InTimerId)
```

AST · строки 25–25

```
25 Инициализирует — : TimerId(InTimerId)
25 Пустое тело функции.
```

<a id="sym-977852"></a>

## UE::Insights::TimingProfiler::FTimerGraphSeries::~FTimerGraphSeries

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/GraphTracks/TimerGraphSeries.h, строка 26 · prototype

```
UE::Insights::TimingProfiler::FTimerGraphSeries::~FTimerGraphSeries()
```

Явное объявление · строки 26–26

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-977853"></a>

## UE::Insights::TimingProfiler::FTimerGraphSeries::GetTimerId

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/GraphTracks/TimerGraphSeries.h, строка 28 · function

```
uint32 UE::Insights::TimingProfiler::FTimerGraphSeries::GetTimerId() const
```

AST · строки 28–28

```
28 Возвращает TimerId
```

<a id="sym-977854"></a>

## UE::Insights::TimingProfiler::FTimerGraphSeries::IsTimer

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/GraphTracks/TimerGraphSeries.h, строка 29 · function

```
bool UE::Insights::TimingProfiler::FTimerGraphSeries::IsTimer(uint32 InTimerId) const
```

Результат определяет оператор == для левого операнда TimerId и правого операнда InTimerId.

AST · строки 29–29

```
29 Возвращает TimerId == InTimerId
```

<a id="sym-977855"></a>

## UE::Insights::TimingProfiler::FTimerGraphSeries::IsTimeUnit

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/GraphTracks/TimerGraphSeries.h, строка 30 · function

```
bool UE::Insights::TimingProfiler::FTimerGraphSeries::IsTimeUnit() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 30–30

```
30 Возвращает true
```

<a id="sym-977856"></a>

## UE::Insights::TimingProfiler::FTimerGraphSeries::FormatValue

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/GraphTracks/TimerGraphSeries.h, строка 32 · prototype

```
FString UE::Insights::TimingProfiler::FTimerGraphSeries::FormatValue(double Value) const
```

Реализация для этой записи пока не установлена.

<a id="sym-977857"></a>

## UE::Insights::TimingProfiler::FTimerGraphSeries::Update

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/GraphTracks/TimerGraphSeries.h, строка 33 · prototype

```
void UE::Insights::TimingProfiler::FTimerGraphSeries::Update(FTimingGraphTrack & GraphTrack,const FTimingTrackViewport & Viewport)
```

[Разбор связанной реализации](symbols-0978.md#sym-977847)

<a id="sym-977858"></a>

## UE::Insights::TimingProfiler::FTimerGraphSeries::CompareEventsByStartTime

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/GraphTracks/TimerGraphSeries.h, строка 36 · function

```
bool UE::Insights::TimingProfiler::FTimerGraphSeries::CompareEventsByStartTime(const FSimpleTimingEvent & EventA,const FSimpleTimingEvent & EventB)
```

Результат определяет оператор < для левого операнда EventA.StartTime и правого операнда EventB.StartTime.

AST · строки 36–39

```
38 Возвращает EventA.StartTime < EventB.StartTime
```

<a id="sym-977859"></a>

## UE::Insights::TimingProfiler::INSIGHTS_IMPLEMENT_RTTI

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/GraphTracks/TimingGraphSeries.cpp, строка 10 · function

```
UE::Insights::TimingProfiler::INSIGHTS_IMPLEMENT_RTTI(FTimingGraphSeries)
```

Границы Ctags · строки 10–19

```
16 Вызывает FGraphSeries::SetVisibility(bOnOff)
18 Вызывает VisibilityChangedDelegate.Broadcast(bOnOff)
```

<a id="sym-977860"></a>

## UE::Insights::TimingProfiler::DECLARE_MULTICAST_DELEGATE_OneParam

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/GraphTracks/TimingGraphSeries.h, строка 19 · prototype

```
UE::Insights::TimingProfiler::DECLARE_MULTICAST_DELEGATE_OneParam(FSeriesVisibilityChangedDelegate,bool bOnOff)
```

Явное объявление · строки 19–19

```
Объявляет многоадресный делегат. Аргументы объявления — (FSeriesVisibilityChangedDelegate,bool bOnOff). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-977861"></a>

## UE::Insights::TimingProfiler::FTimingGraphSeries::FTimingGraphSeries

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/GraphTracks/TimingGraphSeries.h, строка 26 · function

```
UE::Insights::TimingProfiler::FTimingGraphSeries::FTimingGraphSeries()
```

AST · строки 26–26

```
26 Пустое тело функции.
```

<a id="sym-977862"></a>

## UE::Insights::TimingProfiler::FTimingGraphSeries::~FTimingGraphSeries

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/GraphTracks/TimingGraphSeries.h, строка 27 · prototype

```
UE::Insights::TimingProfiler::FTimingGraphSeries::~FTimingGraphSeries()
```

Явное объявление · строки 27–27

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-977863"></a>

## UE::Insights::TimingProfiler::FTimingGraphSeries::IsTimer

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/GraphTracks/TimingGraphSeries.h, строка 29 · function

```
bool UE::Insights::TimingProfiler::FTimingGraphSeries::IsTimer(uint32 TimerId) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 29–29

```
29 Возвращает false
```

<a id="sym-977864"></a>

## UE::Insights::TimingProfiler::FTimingGraphSeries::IsTimeUnit

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/GraphTracks/TimingGraphSeries.h, строка 30 · function

```
bool UE::Insights::TimingProfiler::FTimingGraphSeries::IsTimeUnit() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 30–30

```
30 Возвращает false
```

<a id="sym-977865"></a>

## UE::Insights::TimingProfiler::FTimingGraphSeries::SetVisibility

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/GraphTracks/TimingGraphSeries.h, строка 32 · prototype

```
void UE::Insights::TimingProfiler::FTimingGraphSeries::SetVisibility(bool bOnOff)
```

Реализация для этой записи пока не установлена.

<a id="sym-977866"></a>

## UE::Insights::TimingProfiler::FTimingGraphSeries::Update

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/GraphTracks/TimingGraphSeries.h, строка 34 · prototype

```
void UE::Insights::TimingProfiler::FTimingGraphSeries::Update(FTimingGraphTrack & GraphTrack,const FTimingTrackViewport & Viewport)
```

Явное объявление · строки 34–34

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-977867"></a>

## UE::Insights::TimingProfiler::INSIGHTS_IMPLEMENT_RTTI

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/GraphTracks/TimingGraphTrack.cpp, строка 32 · function

```
UE::Insights::TimingProfiler::INSIGHTS_IMPLEMENT_RTTI(FTimingGraphTrack)
```

Границы Ctags · строки 32–50

```
40 Вызывает LoadDefaultSettings()
43 Обновляет EnabledOptions операцией |= с EGraphOptions::ShowBaseline | EGraphOptions::ShowThresholds | EGraphOptions::ShowVerticalAxisGrid | EGraphOptions::ShowHeader
49 Записывает в bNotifyTimersOnDestruction значение InTimingView->GetName() == FInsightsManagerTabs::TimingProfilerTabId
```

<a id="sym-977868"></a>

## UE::Insights::TimingProfiler::FTimingGraphTrack::~FTimingGraphTrack

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/GraphTracks/TimingGraphTrack.cpp, строка 54 · function

```
UE::Insights::TimingProfiler::FTimingGraphTrack::~FTimingGraphTrack()
```

AST · строки 54–103

```
56 Если (OnTrackVisibilityChangedHandle.IsValid())
58   Вызывает UnregisterTimingViewCallbacks()
61 Если (GameFrameSeriesVisibilityHandle.IsValid())
63   Объявляет — TSharedPtr<FTimingGraphSeries> GameFramesSeries = GetFrameSeries(ETraceFrameType::TraceFrameType_Game);
64   Если (GameFramesSeries.IsValid())
66     Вызывает GameFramesSeries->VisibilityChangedDelegate.Remove(GameFrameSeriesVisibilityHandle)
70 Если (RenderingFrameSeriesVisibilityHandle.IsValid())
72   Объявляет — TSharedPtr<FTimingGraphSeries> RenderingFramesSeries = GetFrameSeries(ETraceFrameType::TraceFrameType_Rendering);
73   Если (RenderingFramesSeries.IsValid())
75     Вызывает RenderingFramesSeries->VisibilityChangedDelegate.Remove(RenderingFrameSeriesVisibilityHandle)
79 Если (bNotifyTimersOnDestruction)
81   Объявляет — TSharedPtr<STimingProfilerWindow> ProfilerWindow = FTimingProfilerManager::Get()->GetProfilerWindow();
82   Если (ProfilerWindow.IsValid())
84     Объявляет — TArray<uint32> TimerIds;
85     Перебор — for (TSharedPtr<FGraphSeries>& Series : AllSeries)
87       Если (Series->Is<FTimerGraphSeries>())
89         Вызывает TimerIds.Add(Series->As<FTimerGraphSeries>().GetTimerId())
91       Иначе
91         Если (Series->Is<FFrameStatsTimerGraphSeries>())
93           Вызывает TimerIds.Add(Series->As<FFrameStatsTimerGraphSeries>().GetTimerId())
96     Вызывает AllSeries.Reset()
97     Перебор — for (uint32 TimerId : TimerIds)
99       Вызывает ProfilerWindow->OnTimerAddedToGraphsChanged(TimerId)
```

<a id="sym-977869"></a>

## UE::Insights::TimingProfiler::FTimingGraphTrack::RegisterTimingViewCallbacks

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/GraphTracks/TimingGraphTrack.cpp, строка 107 · function

```
void UE::Insights::TimingProfiler::FTimingGraphTrack::RegisterTimingViewCallbacks()
```

AST · строки 107–138

```
109 Объявляет — TSharedPtr<STimingView> TimingViewPtr = TimingView.Pin();
110 Если (TimingViewPtr.IsValid())
112   Объявляет — auto OnTrackAddedRemovedLambda = [this](const TSharedPtr<const FBaseTimingTrack> Track) { if (Track->Is<FThreadTimingTrack>()) { // If there are more series than the default frame series. if (AllSeries.Num() > ETraceFrameType::TraceFrameType_Count) { SetDirtyFlag(); } } };
125   Записывает в OnTrackAddedHandle значение TimingViewPtr->OnTrackAdded().AddLambda(OnTrackAddedRemovedLambda)
126   Записывает в OnTrackRemovedHandle значение TimingViewPtr->OnTrackRemoved().AddLambda(OnTrackAddedRemovedLambda)
128   Записывает в OnTrackVisibilityChangedHandle значение TimingViewPtr->OnTrackVisibilityChanged().AddLambda( [this]() { // If there are more series than the default frame series. if (AllSeries.Num() > ETraceFrameType::TraceFrameType_Count) { SetDirtyFlag(); } })
```

<a id="sym-977870"></a>

## UE::Insights::TimingProfiler::FTimingGraphTrack::RegisterTimingViewCallbacks::__anona868e8a60102

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/GraphTracks/TimingGraphTrack.cpp, строка 114 · function

```
UE::Insights::TimingProfiler::FTimingGraphTrack::RegisterTimingViewCallbacks::__anona868e8a60102(const TSharedPtr<const FBaseTimingTrack> Track)
```

Лямбда AST · строки 114–123

```
113 Захват лямбды — [this]
115 Если (Track->Is<FThreadTimingTrack>())
118   Если (AllSeries.Num() > ETraceFrameType::TraceFrameType_Count)
120     Вызывает SetDirtyFlag()
```

<a id="sym-977871"></a>

## UE::Insights::TimingProfiler::FTimingGraphTrack::RegisterTimingViewCallbacks::__anona868e8a60202

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/GraphTracks/TimingGraphTrack.cpp, строка 130 · function

```
UE::Insights::TimingProfiler::FTimingGraphTrack::RegisterTimingViewCallbacks::__anona868e8a60202()
```

Лямбда AST · строки 130–136

```
129 Захват лямбды — [this]
132 Если (AllSeries.Num() > ETraceFrameType::TraceFrameType_Count)
134   Вызывает SetDirtyFlag()
```

<a id="sym-977872"></a>

## UE::Insights::TimingProfiler::FTimingGraphTrack::UnregisterTimingViewCallbacks

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/GraphTracks/TimingGraphTrack.cpp, строка 142 · function

```
void UE::Insights::TimingProfiler::FTimingGraphTrack::UnregisterTimingViewCallbacks()
```

AST · строки 142–155

```
144 Объявляет — TSharedPtr<STimingView> TimingViewPtr = TimingView.Pin();
145 Если (TimingView.IsValid())
147   Вызывает TimingViewPtr->OnTrackAdded().Remove(OnTrackAddedHandle)
148   Вызывает TimingViewPtr->OnTrackRemoved().Remove(OnTrackRemovedHandle)
149   Вызывает TimingViewPtr->OnTrackVisibilityChanged().Remove(OnTrackVisibilityChangedHandle)
152 Вызывает OnTrackAddedHandle.Reset()
153 Вызывает OnTrackRemovedHandle.Reset()
154 Вызывает OnTrackVisibilityChangedHandle.Reset()
```

<a id="sym-977873"></a>

## UE::Insights::TimingProfiler::FTimingGraphTrack::Update

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/GraphTracks/TimingGraphTrack.cpp, строка 159 · function

```
void UE::Insights::TimingProfiler::FTimingGraphTrack::Update(const ITimingTrackUpdateContext & Context)
```

AST · строки 159–207

```
161 Вызывает FGraphTrack::Update(Context)
163 Если (!OnTrackVisibilityChangedHandle.IsValid())
165   Вызывает RegisterTimingViewCallbacks()
168 Объявляет — const bool bIsEntireGraphTrackDirty = IsDirty() || Context.GetViewport().IsHorizontalViewportDirty();
169 Объявляет — bool bNeedsUpdate = bIsEntireGraphTrackDirty;
171 Если (!bNeedsUpdate)
173   Перебор — for (TSharedPtr<FGraphSeries>& Series : AllSeries)
175     Если (Series->IsVisible() && Series->IsDirty())
178       Записывает в bNeedsUpdate значение true
179       Выходит из ближайшего цикла или switch — break;
184 Если (bNeedsUpdate)
186   Вызывает ClearDirtyFlag()
188   Записывает в NumAddedEvents значение 0
190   Объявляет — const FTimingTrackViewport& Viewport = Context.GetViewport();
192   Перебор — for (TSharedPtr<FGraphSeries>& Series : AllSeries)
194     Если (Series->IsVisible() && (bIsEntireGraphTrackDirty || Series->IsDirty()) && Series->Is<FTimingGraphSeries>())
199       Вызывает Series->ClearDirtyFlag()
201       Вызывает Series->As<FTimingGraphSeries>().Update(*this, Viewport)
205   Вызывает UpdateStats()
```

<a id="sym-977874"></a>

## UE::Insights::TimingProfiler::FTimingGraphTrack::AddDefaultFrameSeries

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/GraphTracks/TimingGraphTrack.cpp, строка 213 · function

```
void UE::Insights::TimingProfiler::FTimingGraphTrack::AddDefaultFrameSeries()
```

AST · строки 213–244

```
215 Объявляет — TSharedPtr<STimingView> TimingViewPtr = TimingView.Pin();
217 Объявляет — TSharedRef<FFrameGraphSeries> GameFramesSeries = CreateGameFrameGraphSeries(SharedValueViewport);
218 Объявляет — TSharedRef<FFrameGraphSeries> RenderingFramesSeries = CreateRenderingFrameGraphSeries(SharedValueViewport);
220 Если (TimingViewPtr.IsValid() && TimingViewPtr->GetName() == FInsightsManagerTabs::TimingProfilerTabId)
223   Объявляет — const FInsightsSettings& Settings = UE::Insights::FInsightsManager::Get()->GetSettings();
225   Вызывает GameFramesSeries->SetVisibility(Settings.GetTimingViewMainGraphShowGameFrames())
226   Записывает в GameFrameSeriesVisibilityHandle значение GameFramesSeries->VisibilityChangedDelegate.AddLambda( [](bool bOnOff) { FInsightsSettings& Settings = UE::Insights::FInsightsManager::Get()->GetSettings(); Settings.SetAndSaveTimingViewMainGraphShowGameFrames(bOnOff); })
233   Вызывает RenderingFramesSeries->SetVisibility(Settings.GetTimingViewMainGraphShowRenderingFrames())
234   Записывает в RenderingFrameSeriesVisibilityHandle значение RenderingFramesSeries->VisibilityChangedDelegate.AddLambda( [](bool bOnOff) { FInsightsSettings& Settings = UE::Insights::FInsightsManager::Get()->GetSettings(); Settings.SetAndSaveTimingViewMainGraphShowRenderingFrames(bOnOff); })
242 Вызывает AllSeries.Add(GameFramesSeries.ToSharedPtr())
243 Вызывает AllSeries.Add(RenderingFramesSeries.ToSharedPtr())
```

<a id="sym-977875"></a>

## UE::Insights::TimingProfiler::FTimingGraphTrack::AddDefaultFrameSeries::__anona868e8a60302

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/GraphTracks/TimingGraphTrack.cpp, строка 228 · function

```
UE::Insights::TimingProfiler::FTimingGraphTrack::AddDefaultFrameSeries::__anona868e8a60302(bool bOnOff)
```

Лямбда AST · строки 228–231

```
227 Захват лямбды — []
229 Объявляет — FInsightsSettings& Settings = UE::Insights::FInsightsManager::Get()->GetSettings();
230 Вызывает Settings.SetAndSaveTimingViewMainGraphShowGameFrames(bOnOff)
```

<a id="sym-977876"></a>

## UE::Insights::TimingProfiler::FTimingGraphTrack::AddDefaultFrameSeries::__anona868e8a60402

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/GraphTracks/TimingGraphTrack.cpp, строка 236 · function

```
UE::Insights::TimingProfiler::FTimingGraphTrack::AddDefaultFrameSeries::__anona868e8a60402(bool bOnOff)
```

Лямбда AST · строки 236–239

```
235 Захват лямбды — []
237 Объявляет — FInsightsSettings& Settings = UE::Insights::FInsightsManager::Get()->GetSettings();
238 Вызывает Settings.SetAndSaveTimingViewMainGraphShowRenderingFrames(bOnOff)
```

<a id="sym-977877"></a>

## UE::Insights::TimingProfiler::FTimingGraphTrack::GetFrameSeries

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/GraphTracks/TimingGraphTrack.cpp, строка 248 · function

```
TSharedPtr<FTimingGraphSeries> UE::Insights::TimingProfiler::FTimingGraphTrack::GetFrameSeries(ETraceFrameType FrameType)
```

AST · строки 248–258

```
250 Объявляет — TSharedPtr<FGraphSeries>* Ptr = AllSeries.FindByPredicate( [FrameType] (const TSharedPtr<FGraphSeries>& Series) { return Series->Is<FFrameGraphSeries>() && Series->As<FFrameGraphSeries>().GetFrameType() == FrameType; });
257 Возвращает (Ptr != nullptr) ? StaticCastSharedPtr<FTimingGraphSeries>(*Ptr) : nullptr
```

<a id="sym-977878"></a>

## UE::Insights::TimingProfiler::FTimingGraphTrack::GetFrameSeries::__anona868e8a60502

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/GraphTracks/TimingGraphTrack.cpp, строка 253 · function

```
UE::Insights::TimingProfiler::FTimingGraphTrack::GetFrameSeries::__anona868e8a60502(const TSharedPtr<FGraphSeries>& Series)
```

Лямбда AST · строки 253–256

```
251 Захват лямбды — [FrameType]
254 Возвращает Series->Is<FFrameGraphSeries>() && Series->As<FFrameGraphSeries>().GetFrameType() == FrameType
```

<a id="sym-977879"></a>

## UE::Insights::TimingProfiler::FTimingGraphTrack::GetTimerSeries

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/GraphTracks/TimingGraphTrack.cpp, строка 264 · function

```
TSharedPtr<FTimingGraphSeries> UE::Insights::TimingProfiler::FTimingGraphTrack::GetTimerSeries(uint32 TimerId)
```

AST · строки 264–274

```
266 Объявляет — TSharedPtr<FGraphSeries>* Ptr = AllSeries.FindByPredicate( [TimerId] (const TSharedPtr<FGraphSeries>& Series) { return Series->Is<FTimerGraphSeries>() && Series->As<FTimerGraphSeries>().GetTimerId() == TimerId; });
273 Возвращает (Ptr != nullptr) ? StaticCastSharedPtr<FTimingGraphSeries>(*Ptr) : nullptr
```

<a id="sym-977880"></a>

## UE::Insights::TimingProfiler::FTimingGraphTrack::GetTimerSeries::__anona868e8a60602

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/GraphTracks/TimingGraphTrack.cpp, строка 269 · function

```
UE::Insights::TimingProfiler::FTimingGraphTrack::GetTimerSeries::__anona868e8a60602(const TSharedPtr<FGraphSeries>& Series)
```

Лямбда AST · строки 269–272

```
267 Захват лямбды — [TimerId]
270 Возвращает Series->Is<FTimerGraphSeries>() && Series->As<FTimerGraphSeries>().GetTimerId() == TimerId
```

<a id="sym-977881"></a>

## UE::Insights::TimingProfiler::FTimingGraphTrack::AddTimerSeries

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/GraphTracks/TimingGraphTrack.cpp, строка 278 · function

```
TSharedPtr<FTimingGraphSeries> UE::Insights::TimingProfiler::FTimingGraphTrack::AddTimerSeries(uint32 TimerId,FLinearColor Color)
```

AST · строки 278–296

```
280 Объявляет — TSharedRef<FTimerGraphSeries> NewSeries = MakeShared<FTimerGraphSeries>(TimerId);
281 Объявляет — FTimerGraphSeries& Series = *NewSeries;
283 Вызывает Series.SetName(TEXT("<Timer>"))
284 Вызывает Series.SetDescription(TEXT("Timer series"))
286 Объявляет — const FLinearColor BorderColor(Color.R + 0.4f, Color.G + 0.4f, Color.B + 0.4f, 1.0f);
287 Вызывает Series.SetColor(Color, BorderColor)
290 Вызывает Series.SetBaselineY(SharedValueViewport.GetBaselineY())
291 Вызывает Series.SetScaleY(SharedValueViewport.GetScaleY())
292 Вызывает Series.EnableSharedViewport()
294 Вызывает AllSeries.Add(NewSeries)
295 Возвращает NewSeries
```

<a id="sym-977882"></a>

## UE::Insights::TimingProfiler::FTimingGraphTrack::RemoveTimerSeries

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/GraphTracks/TimingGraphTrack.cpp, строка 300 · function

```
void UE::Insights::TimingProfiler::FTimingGraphTrack::RemoveTimerSeries(uint32 TimerId)
```

AST · строки 300–309

```
302 Вызывает AllSeries.RemoveAll( [TimerId] (const TSharedPtr<FGraphSeries>& Series) { return Series->Is<FTimerGraphSeries>() && Series->As<FTimerGraphSeries>().GetTimerId() == TimerId; })
```

<a id="sym-977883"></a>

## UE::Insights::TimingProfiler::FTimingGraphTrack::RemoveTimerSeries::__anona868e8a60702

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/GraphTracks/TimingGraphTrack.cpp, строка 305 · function

```
UE::Insights::TimingProfiler::FTimingGraphTrack::RemoveTimerSeries::__anona868e8a60702(const TSharedPtr<FGraphSeries>& Series)
```

Лямбда AST · строки 305–308

```
303 Захват лямбды — [TimerId]
306 Возвращает Series->Is<FTimerGraphSeries>() && Series->As<FTimerGraphSeries>().GetTimerId() == TimerId
```

<a id="sym-977884"></a>

## UE::Insights::TimingProfiler::FTimingGraphTrack::GetFrameStatsTimerSeries

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/GraphTracks/TimingGraphTrack.cpp, строка 315 · function

```
TSharedPtr<FTimingGraphSeries> UE::Insights::TimingProfiler::FTimingGraphTrack::GetFrameStatsTimerSeries(uint32 TimerId,ETraceFrameType FrameType)
```

AST · строки 315–326

```
317 Объявляет — TSharedPtr<FGraphSeries>* Ptr = AllSeries.FindByPredicate( [TimerId, FrameType] (const TSharedPtr<FGraphSeries>& Series) { return Series->Is<FFrameStatsTimerGraphSeries>() && Series->As<FFrameStatsTimerGraphSeries>().GetTimerId() == TimerId && Series->As<FFrameStatsTimerGraphSeries>().GetFrameType() == FrameType; });
325 Возвращает (Ptr != nullptr) ? StaticCastSharedPtr<FTimingGraphSeries>(*Ptr) : nullptr
```

<a id="sym-977885"></a>

## UE::Insights::TimingProfiler::FTimingGraphTrack::GetFrameStatsTimerSeries::__anona868e8a60802

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/GraphTracks/TimingGraphTrack.cpp, строка 320 · function

```
UE::Insights::TimingProfiler::FTimingGraphTrack::GetFrameStatsTimerSeries::__anona868e8a60802(const TSharedPtr<FGraphSeries>& Series)
```

Лямбда AST · строки 320–324

```
318 Захват лямбды — [TimerId, FrameType]
321 Возвращает Series->Is<FFrameStatsTimerGraphSeries>() && Series->As<FFrameStatsTimerGraphSeries>().GetTimerId() == TimerId && Series->As<FFrameStatsTimerGraphSeries>().GetFrameType() == FrameType
```

<a id="sym-977886"></a>

## UE::Insights::TimingProfiler::FTimingGraphTrack::AddFrameStatsTimerSeries

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/GraphTracks/TimingGraphTrack.cpp, строка 330 · function

```
TSharedPtr<FTimingGraphSeries> UE::Insights::TimingProfiler::FTimingGraphTrack::AddFrameStatsTimerSeries(uint32 TimerId,ETraceFrameType FrameType,FLinearColor Color)
```

AST · строки 330–348

```
332 Объявляет — TSharedRef<FFrameStatsTimerGraphSeries> NewSeries = MakeShared<FFrameStatsTimerGraphSeries>(TimerId, FrameType);
333 Объявляет — FFrameStatsTimerGraphSeries& Series = *NewSeries;
335 Вызывает Series.SetName(TEXT("<Frame Stats Timer>"))
336 Вызывает Series.SetDescription(TEXT("Frame Stats Timer series"))
338 Объявляет — const FLinearColor BorderColor(Color.R + 0.4f, Color.G + 0.4f, Color.B + 0.4f, 1.0f);
339 Вызывает Series.SetColor(Color, BorderColor)
342 Вызывает Series.SetBaselineY(SharedValueViewport.GetBaselineY())
343 Вызывает Series.SetScaleY(SharedValueViewport.GetScaleY())
344 Вызывает Series.EnableSharedViewport()
346 Вызывает AllSeries.Add(NewSeries)
347 Возвращает NewSeries
```

<a id="sym-977887"></a>

## UE::Insights::TimingProfiler::FTimingGraphTrack::RemoveFrameStatsTimerSeries

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/GraphTracks/TimingGraphTrack.cpp, строка 352 · function

```
void UE::Insights::TimingProfiler::FTimingGraphTrack::RemoveFrameStatsTimerSeries(uint32 TimerId,ETraceFrameType FrameType)
```

AST · строки 352–362

```
354 Вызывает AllSeries.RemoveAll( [TimerId, FrameType] (const TSharedPtr<FGraphSeries>& Series) { return Series->Is<FFrameStatsTimerGraphSeries>() && Series->As<FFrameStatsTimerGraphSeries>().GetTimerId() == TimerId && Series->As<FFrameStatsTimerGraphSeries>().GetFrameType() == FrameType; })
```

<a id="sym-977888"></a>

## UE::Insights::TimingProfiler::FTimingGraphTrack::RemoveFrameStatsTimerSeries::__anona868e8a60902

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/GraphTracks/TimingGraphTrack.cpp, строка 357 · function

```
UE::Insights::TimingProfiler::FTimingGraphTrack::RemoveFrameStatsTimerSeries::__anona868e8a60902(const TSharedPtr<FGraphSeries>& Series)
```

Лямбда AST · строки 357–361

```
355 Захват лямбды — [TimerId, FrameType]
358 Возвращает Series->Is<FFrameStatsTimerGraphSeries>() && Series->As<FFrameStatsTimerGraphSeries>().GetTimerId() == TimerId && Series->As<FFrameStatsTimerGraphSeries>().GetFrameType() == FrameType
```

<a id="sym-977889"></a>

## UE::Insights::TimingProfiler::FTimingGraphTrack::GetStatsCounterSeries

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/GraphTracks/TimingGraphTrack.cpp, строка 368 · function

```
TSharedPtr<FTimingGraphSeries> UE::Insights::TimingProfiler::FTimingGraphTrack::GetStatsCounterSeries(uint32 CounterId)
```

AST · строки 368–378

```
370 Объявляет — TSharedPtr<FGraphSeries>* Ptr = AllSeries.FindByPredicate( [CounterId] (const TSharedPtr<FGraphSeries>& Series) { return Series->Is<FCounterGraphSeries>() && Series->As<FCounterGraphSeries>().GetCounterId() == CounterId; });
377 Возвращает (Ptr != nullptr) ? StaticCastSharedPtr<FTimingGraphSeries>(*Ptr) : nullptr
```

<a id="sym-977890"></a>

## UE::Insights::TimingProfiler::FTimingGraphTrack::GetStatsCounterSeries::__anona868e8a60a02

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/GraphTracks/TimingGraphTrack.cpp, строка 373 · function

```
UE::Insights::TimingProfiler::FTimingGraphTrack::GetStatsCounterSeries::__anona868e8a60a02(const TSharedPtr<FGraphSeries>& Series)
```

Лямбда AST · строки 373–376

```
371 Захват лямбды — [CounterId]
374 Возвращает Series->Is<FCounterGraphSeries>() && Series->As<FCounterGraphSeries>().GetCounterId() == CounterId
```

<a id="sym-977891"></a>

## UE::Insights::TimingProfiler::FTimingGraphTrack::AddStatsCounterSeries

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/GraphTracks/TimingGraphTrack.cpp, строка 382 · function

```
TSharedPtr<FTimingGraphSeries> UE::Insights::TimingProfiler::FTimingGraphTrack::AddStatsCounterSeries(uint32 CounterId,FLinearColor Color)
```

AST · строки 382–401

```
384 Объявляет — TSharedRef<FCounterGraphSeries> NewSeries = MakeShared<FCounterGraphSeries>(CounterId);
385 Объявляет — FCounterGraphSeries& Series = *NewSeries;
387 Вызывает Series.SetName(TEXT("<StatsCounter>"))
388 Вызывает Series.SetDescription(TEXT("Stats counter series"))
390 Объявляет — FLinearColor BorderColor(Color.R + 0.4f, Color.G + 0.4f, Color.B + 0.4f, 1.0f);
391 Вызывает Series.SetColor(Color, BorderColor)
393 Вызывает Series.SetBaselineY(GetHeight() - 1.0f)
394 Вызывает Series.SetScaleY(1.0)
395 Вызывает Series.EnableAutoZoom()
397 Вызывает Series.InitFromProvider()
399 Вызывает AllSeries.Add(NewSeries)
400 Возвращает NewSeries
```

<a id="sym-977892"></a>

## UE::Insights::TimingProfiler::FTimingGraphTrack::RemoveStatsCounterSeries

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/GraphTracks/TimingGraphTrack.cpp, строка 405 · function

```
void UE::Insights::TimingProfiler::FTimingGraphTrack::RemoveStatsCounterSeries(uint32 CounterId)
```

AST · строки 405–414

```
407 Вызывает AllSeries.RemoveAll( [CounterId] (const TSharedPtr<FGraphSeries>& Series) { return Series->Is<FCounterGraphSeries>() && Series->As<FCounterGraphSeries>().GetCounterId() == CounterId; })
```

<a id="sym-977893"></a>

## UE::Insights::TimingProfiler::FTimingGraphTrack::RemoveStatsCounterSeries::__anona868e8a60b02

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/GraphTracks/TimingGraphTrack.cpp, строка 410 · function

```
UE::Insights::TimingProfiler::FTimingGraphTrack::RemoveStatsCounterSeries::__anona868e8a60b02(const TSharedPtr<FGraphSeries>& Series)
```

Лямбда AST · строки 410–413

```
408 Захват лямбды — [CounterId]
411 Возвращает Series->Is<FCounterGraphSeries>() && Series->As<FCounterGraphSeries>().GetCounterId() == CounterId
```

<a id="sym-977894"></a>

## UE::Insights::TimingProfiler::FTimingGraphTrack::GetThreadTimingSharedState

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/GraphTracks/TimingGraphTrack.cpp, строка 418 · function

```
TSharedPtr<FThreadTimingSharedState> UE::Insights::TimingProfiler::FTimingGraphTrack::GetThreadTimingSharedState() const
```

AST · строки 418–427

```
420 Объявляет — TSharedPtr<STimingView> TimingViewPtr = TimingView.Pin();
421 Если (!TimingViewPtr.IsValid())
423   Возвращает nullptr
426 Возвращает TimingViewPtr->GetThreadTimingSharedState()
```

<a id="sym-977895"></a>

## UE::Insights::TimingProfiler::FTimingGraphTrack::GetVisibleTimelineIndexes

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/GraphTracks/TimingGraphTrack.cpp, строка 431 · function

```
void UE::Insights::TimingProfiler::FTimingGraphTrack::GetVisibleTimelineIndexes(TSet<uint32> & TimelineIndexes)
```

AST · строки 431–438

```
433 Объявляет — TSharedPtr<FThreadTimingSharedState> ThreadSharedState = GetThreadTimingSharedState();
434 Если (ThreadSharedState)
436   Вызывает ThreadSharedState->GetVisibleTimelineIndexes(TimelineIndexes)
```

<a id="sym-977896"></a>

## UE::Insights::TimingProfiler::FTimingGraphTrack::GetVisibleCpuSamplingThreads

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/GraphTracks/TimingGraphTrack.cpp, строка 442 · function

```
void UE::Insights::TimingProfiler::FTimingGraphTrack::GetVisibleCpuSamplingThreads(TSet<uint32> & Threads)
```

AST · строки 442–449

```
444 Объявляет — TSharedPtr<FThreadTimingSharedState> ThreadSharedState = GetThreadTimingSharedState();
445 Если (ThreadSharedState)
447   Вызывает ThreadSharedState->GetVisibleCpuSamplingThreads(Threads)
```

<a id="sym-977897"></a>

## UE::Insights::TimingProfiler::FTimingGraphTrack::ContextMenu_ToggleOption_Execute

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/GraphTracks/TimingGraphTrack.cpp, строка 453 · function

```
void UE::Insights::TimingProfiler::FTimingGraphTrack::ContextMenu_ToggleOption_Execute(EGraphOptions Option)
```

AST · строки 453–492

```
455 Вызывает FGraphTrack::ContextMenu_ToggleOption_Execute(Option)
457 Объявляет — TSharedPtr<STimingView> TimingViewPtr = TimingView.Pin();
458 Если (!TimingViewPtr.IsValid())
460   Завершает вызов без значения
462 Если (TimingViewPtr->GetName() != FInsightsManagerTabs::TimingProfilerTabId)
464   Завершает вызов без значения
467 Объявляет — FInsightsSettings& Settings = UE::Insights::FInsightsManager::Get()->GetSettings();
468 Если (EnumHasAnyFlags(Option, EGraphOptions::ShowPoints))
470   Вызывает Settings.SetAndSaveTimingViewMainGraphShowPoints(EnumHasAnyFlags(EnabledOptions, EGraphOptions::ShowPoints))
472 Если (EnumHasAnyFlags(Option, EGraphOptions::ShowPointsWithBorder))
474   Вызывает Settings.SetAndSaveTimingViewMainGraphShowPointsWithBorder(EnumHasAnyFlags(EnabledOptions, EGraphOptions::ShowPointsWithBorder))
476 Если (EnumHasAnyFlags(Option, EGraphOptions::ShowLines))
478   Вызывает Settings.SetAndSaveTimingViewMainGraphShowConnectedLines(EnumHasAnyFlags(EnabledOptions, EGraphOptions::ShowLines))
480 Если (EnumHasAnyFlags(Option, EGraphOptions::ShowPolygon))
482   Вызывает Settings.SetAndTimingViewMainGraphShowPolygons(EnumHasAnyFlags(EnabledOptions, EGraphOptions::ShowPolygon))
484 Если (EnumHasAnyFlags(Option, EGraphOptions::UseEventDuration))
486   Вызывает Settings.SetAndSaveTimingViewMainGraphShowEventDuration(EnumHasAnyFlags(EnabledOptions, EGraphOptions::UseEventDuration))
488 Если (EnumHasAnyFlags(Option, EGraphOptions::ShowBars))
490   Вызывает Settings.SetAndSaveTimingViewMainGraphShowBars(EnumHasAnyFlags(EnabledOptions, EGraphOptions::ShowBars))
```

<a id="sym-977898"></a>

## UE::Insights::TimingProfiler::FTimingGraphTrack::LoadDefaultSettings

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/GraphTracks/TimingGraphTrack.cpp, строка 496 · function

```
void UE::Insights::TimingProfiler::FTimingGraphTrack::LoadDefaultSettings()
```

AST · строки 496–527

```
498 Объявляет — TSharedPtr<STimingView> TimingViewPtr = TimingView.Pin();
499 Если (TimingViewPtr.IsValid() && TimingViewPtr->GetName() == FInsightsManagerTabs::TimingProfilerTabId)
501   Объявляет — const FInsightsSettings& Settings = UE::Insights::FInsightsManager::Get()->GetSettings();
502   Если (Settings.GetTimingViewMainGraphShowPoints())
504     Обновляет EnabledOptions операцией |= с EGraphOptions::ShowPoints
506   Если (Settings.GetTimingViewMainGraphShowPointsWithBorder())
508     Обновляет EnabledOptions операцией |= с EGraphOptions::ShowPointsWithBorder
510   Если (Settings.GetTimingViewMainGraphShowConnectedLines())
512     Обновляет EnabledOptions операцией |= с EGraphOptions::ShowLines
514   Если (Settings.GetTimingViewMainGraphShowPolygons())
516     Обновляет EnabledOptions операцией |= с EGraphOptions::ShowPolygon
518   Если (Settings.GetTimingViewMainGraphShowEventDuration())
520     Обновляет EnabledOptions операцией |= с EGraphOptions::UseEventDuration
522   Если (Settings.GetTimingViewMainGraphShowBars())
524     Обновляет EnabledOptions операцией |= с EGraphOptions::ShowBars
```

<a id="sym-977899"></a>

## UE::Insights::TimingProfiler::FTimingGraphTrack::DrawVerticalAxisGrid

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/GraphTracks/TimingGraphTrack.cpp, строка 531 · function

```
void UE::Insights::TimingProfiler::FTimingGraphTrack::DrawVerticalAxisGrid(const ITimingTrackDrawContext & Context) const
```

AST · строки 531–646

```
533 Объявляет — FTimingGraphSeries* FirstTimeUnitSeries = nullptr;
534 Перебор — for (const TSharedPtr<FGraphSeries>& Series : AllSeries)
536   Если (Series->IsVisible() && Series->Is<FTimingGraphSeries>() && Series->As<FTimingGraphSeries>().IsTimeUnit())
540     Записывает в FirstTimeUnitSeries значение &Series->As<FTimingGraphSeries>()
541     Выходит из ближайшего цикла или switch — break;
544 Если (!FirstTimeUnitSeries)
546   Завершает вызов без значения
549 Объявляет — FAxisViewportDouble ViewportY;
550 Вызывает ViewportY.SetSize(GetHeight())
551 Вызывает ViewportY.SetScaleLimits(std::numeric_limits<double>::min(), std::numeric_limits<double>::max())
552 Вызывает ViewportY.SetScale(SharedValueViewport.GetScaleY())
553 Вызывает ViewportY.ScrollAtPos(static_cast<float>(SharedValueViewport.GetBaselineY()) - GetHeight())
555 Объявляет — const float ViewWidth = Context.GetViewport().GetWidth();
556 Объявляет — const float RoundedViewHeight = FMath::RoundToFloat(GetHeight());
558 Объявляет — const float X0 = ViewWidth - 12.0f;
559 Объявляет — const float Y0 = GetPosY();
561 Объявляет — constexpr float MinDY = 32.0f;
562 Объявляет — constexpr float TextH = 14.0f;
564 Объявляет — UE::Insights::FDrawContext& DrawContext = Context.GetDrawContext();
565 Объявляет — const FSlateBrush* Brush = Context.GetHelper().GetWhiteBrush();
567 Объявляет — const TSharedRef<FSlateFontMeasure> FontMeasureService = FSlateApplication::Get().GetRenderer()->GetFontMeasureService();
568 Объявляет — const float FontScale = DrawContext.Geometry.Scale;
570 Объявляет — const double TopValue = ViewportY.GetValueAtOffset(RoundedViewHeight);
571 Объявляет — const double GridValue = ViewportY.GetValueAtOffset(MinDY);
572 Объявляет — const double BottomValue = ViewportY.GetValueAtOffset(0.0f);
573 Объявляет — const double Delta = GridValue - BottomValue;
575 Если (Delta > 0.0)
577   Объявляет — const double Thresholds[] = { 1.0e-9, // 1ns 1.0e-8, // 10ns 1.0e-7, // 100ns 1.0e-6, // 1us 1.0e-5, // 10us 0.0001, // 100us 0.001, // 1ms 0.01, // 10ms 0.1, // 100ms 1.0, // 1s 10.0, // 10s 60.0, // 1m 600.0, // 10m 3600.0, // 1h 36000.0,// 10h 86400.0 // 1d };
596   Объявляет — constexpr int32 NumThresholds = sizeof(Thresholds) / sizeof(double);
597   Объявляет — int32 Index = static_cast<int32>(Algo::LowerBound(Thresholds, Delta));
598   Если (Index > 0)
600     Операция — Index--
602   Объявляет — double TickUnit = Thresholds[Index];
603   Объявляет — int64 DeltaTicks = static_cast<int64>(FMath::CeilToDouble(Delta / TickUnit));
604   Если (Index < NumThresholds - 1)
606     Объявляет — const double NextTickUnit = Thresholds[Index + 1];
607     Если (NextTickUnit <= static_cast<double>(DeltaTicks + 1) * TickUnit)
609       Записывает в TickUnit значение NextTickUnit
610       Записывает в DeltaTicks значение 1
612     Иначе
612       Если (DeltaTicks != 1 && DeltaTicks != 5 && DeltaTicks % 2 == 1)
614         Операция — DeltaTicks++
617   Объявляет — const double Grid = static_cast<double>(DeltaTicks) * TickUnit;
618   Объявляет — const double StartValue = FMath::GridSnap(BottomValue, Grid);
620   Объявляет — const FLinearColor GridColor(0.0f, 0.0f, 0.0f, 0.1f);
621   Объявляет — const FLinearColor TextBgColor(0.05f, 0.05f, 0.05f, 1.0f);
622   Объявляет — const FLinearColor TextColor = FirstTimeUnitSeries->GetColor().CopyWithNewOpacity(1.0f);
624   Цикл — for (double Value = StartValue; Value < TopValue; Value += Grid)
626     Объявляет — const float Y = Y0 + RoundedViewHeight - FMath::RoundToFloat(ViewportY.GetOffsetForValue(Value));
628     Объявляет — const FString LabelText = UE::Insights::FormatTimeAuto(Value);
631     Вызывает DrawContext.DrawBox(0, Y, ViewWidth, 1, Brush, GridColor)
633     Объявляет — const FVector2D LabelTextSize = FontMeasureService->Measure(LabelText, Font, FontScale) / FontScale;
634     Объявляет — const float LabelX = X0 - static_cast<float>(LabelTextSize.X) - 4.0f;
635     Объявляет — const float LabelY = FMath::Min(Y0 + GetHeight() - TextH, FMath::Max(Y0, Y - TextH / 2));
638     Вызывает DrawContext.DrawBox(LabelX, LabelY, static_cast<float>(LabelTextSize.X) + 4.0f, TextH, Brush, TextBgColor)
641     Вызывает DrawContext.DrawText(LabelX + 2.0f, LabelY + 1.0f, LabelText, Font, TextColor)
644   Операция — DrawContext.LayerId++
```

<a id="sym-977900"></a>

## UE::Insights::TimingProfiler::FTimingGraphTrack::HasAnySeriesForTimer

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/GraphTracks/TimingGraphTrack.cpp, строка 650 · function

```
bool UE::Insights::TimingProfiler::FTimingGraphTrack::HasAnySeriesForTimer(uint32 TimerId) const
```

AST · строки 650–661

```
652 Перебор — for (const TSharedPtr<FGraphSeries>& Series : AllSeries)
654   Если (Series->Is<FTimingGraphSeries>() && Series->As<FTimingGraphSeries>().IsTimer(TimerId))
657     Возвращает true
660 Возвращает false
```

<a id="sym-977901"></a>

## UE::Insights::TimingProfiler::FTimingGraphTrack::GetNumSeriesForTimer

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/GraphTracks/TimingGraphTrack.cpp, строка 665 · function

```
uint32 UE::Insights::TimingProfiler::FTimingGraphTrack::GetNumSeriesForTimer(uint32 TimerId) const
```

AST · строки 665–677

```
667 Объявляет — uint32 NumSeries = 0;
668 Перебор — for (const TSharedPtr<FGraphSeries>& Series : AllSeries)
670   Если (Series->Is<FTimingGraphSeries>() && Series->As<FTimingGraphSeries>().IsTimer(TimerId))
673     Операция — ++NumSeries
676 Возвращает NumSeries
```

<a id="sym-977902"></a>

## UE::Insights::TimingProfiler::FTimingGraphTrack::FTimingGraphTrack

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/GraphTracks/TimingGraphTrack.h, строка 25 · prototype

```
UE::Insights::TimingProfiler::FTimingGraphTrack::FTimingGraphTrack(TSharedPtr<STimingView> InTimingView)
```

Реализация для этой записи пока не установлена.

<a id="sym-977903"></a>

## UE::Insights::TimingProfiler::FTimingGraphTrack::~FTimingGraphTrack

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/GraphTracks/TimingGraphTrack.h, строка 26 · prototype

```
UE::Insights::TimingProfiler::FTimingGraphTrack::~FTimingGraphTrack()
```

[Разбор связанной реализации](symbols-0978.md#sym-977868)

<a id="sym-977904"></a>

## UE::Insights::TimingProfiler::FTimingGraphTrack::Update

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/GraphTracks/TimingGraphTrack.h, строка 28 · prototype

```
void UE::Insights::TimingProfiler::FTimingGraphTrack::Update(const ITimingTrackUpdateContext & Context)
```

[Разбор связанной реализации](symbols-0978.md#sym-977873)

<a id="sym-977905"></a>

## UE::Insights::TimingProfiler::FTimingGraphTrack::AddDefaultFrameSeries

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/GraphTracks/TimingGraphTrack.h, строка 30 · prototype

```
void UE::Insights::TimingProfiler::FTimingGraphTrack::AddDefaultFrameSeries()
```

[Разбор связанной реализации](symbols-0978.md#sym-977874)

<a id="sym-977906"></a>

## UE::Insights::TimingProfiler::FTimingGraphTrack::GetFrameSeries

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/GraphTracks/TimingGraphTrack.h, строка 31 · prototype

```
TSharedPtr<FTimingGraphSeries> UE::Insights::TimingProfiler::FTimingGraphTrack::GetFrameSeries(ETraceFrameType FrameType)
```

[Разбор связанной реализации](symbols-0978.md#sym-977877)

<a id="sym-977907"></a>

## UE::Insights::TimingProfiler::FTimingGraphTrack::GetTimerSeries

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/GraphTracks/TimingGraphTrack.h, строка 33 · prototype

```
TSharedPtr<FTimingGraphSeries> UE::Insights::TimingProfiler::FTimingGraphTrack::GetTimerSeries(uint32 TimerId)
```

[Разбор связанной реализации](symbols-0978.md#sym-977879)

<a id="sym-977908"></a>

## UE::Insights::TimingProfiler::FTimingGraphTrack::AddTimerSeries

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/GraphTracks/TimingGraphTrack.h, строка 34 · prototype

```
TSharedPtr<FTimingGraphSeries> UE::Insights::TimingProfiler::FTimingGraphTrack::AddTimerSeries(uint32 TimerId,FLinearColor Color)
```

[Разбор связанной реализации](symbols-0978.md#sym-977881)

<a id="sym-977909"></a>

## UE::Insights::TimingProfiler::FTimingGraphTrack::RemoveTimerSeries

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/GraphTracks/TimingGraphTrack.h, строка 35 · prototype

```
void UE::Insights::TimingProfiler::FTimingGraphTrack::RemoveTimerSeries(uint32 TimerId)
```

[Разбор связанной реализации](symbols-0978.md#sym-977882)

<a id="sym-977910"></a>

## UE::Insights::TimingProfiler::FTimingGraphTrack::GetFrameStatsTimerSeries

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/GraphTracks/TimingGraphTrack.h, строка 37 · prototype

```
TSharedPtr<FTimingGraphSeries> UE::Insights::TimingProfiler::FTimingGraphTrack::GetFrameStatsTimerSeries(uint32 TimerId,ETraceFrameType FrameType)
```

[Разбор связанной реализации](symbols-0978.md#sym-977884)

<a id="sym-977911"></a>

## UE::Insights::TimingProfiler::FTimingGraphTrack::AddFrameStatsTimerSeries

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/GraphTracks/TimingGraphTrack.h, строка 38 · prototype

```
TSharedPtr<FTimingGraphSeries> UE::Insights::TimingProfiler::FTimingGraphTrack::AddFrameStatsTimerSeries(uint32 TimerId,ETraceFrameType FrameType,FLinearColor Color)
```

[Разбор связанной реализации](symbols-0978.md#sym-977886)

<a id="sym-977912"></a>

## UE::Insights::TimingProfiler::FTimingGraphTrack::RemoveFrameStatsTimerSeries

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/GraphTracks/TimingGraphTrack.h, строка 39 · prototype

```
void UE::Insights::TimingProfiler::FTimingGraphTrack::RemoveFrameStatsTimerSeries(uint32 TimerId,ETraceFrameType FrameType)
```

[Разбор связанной реализации](symbols-0978.md#sym-977887)

<a id="sym-977913"></a>

## UE::Insights::TimingProfiler::FTimingGraphTrack::GetStatsCounterSeries

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/GraphTracks/TimingGraphTrack.h, строка 41 · prototype

```
TSharedPtr<FTimingGraphSeries> UE::Insights::TimingProfiler::FTimingGraphTrack::GetStatsCounterSeries(uint32 CounterId)
```

[Разбор связанной реализации](symbols-0978.md#sym-977889)

<a id="sym-977914"></a>

## UE::Insights::TimingProfiler::FTimingGraphTrack::AddStatsCounterSeries

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/GraphTracks/TimingGraphTrack.h, строка 42 · prototype

```
TSharedPtr<FTimingGraphSeries> UE::Insights::TimingProfiler::FTimingGraphTrack::AddStatsCounterSeries(uint32 CounterId,FLinearColor Color)
```

[Разбор связанной реализации](symbols-0978.md#sym-977891)

<a id="sym-977915"></a>

## UE::Insights::TimingProfiler::FTimingGraphTrack::RemoveStatsCounterSeries

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/GraphTracks/TimingGraphTrack.h, строка 43 · prototype

```
void UE::Insights::TimingProfiler::FTimingGraphTrack::RemoveStatsCounterSeries(uint32 CounterId)
```

[Разбор связанной реализации](symbols-0978.md#sym-977892)

<a id="sym-977916"></a>

## UE::Insights::TimingProfiler::FTimingGraphTrack::HasAnySeriesForTimer

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/GraphTracks/TimingGraphTrack.h, строка 45 · prototype

```
bool UE::Insights::TimingProfiler::FTimingGraphTrack::HasAnySeriesForTimer(uint32 TimerId) const
```

[Разбор связанной реализации](symbols-0978.md#sym-977900)

<a id="sym-977917"></a>

## UE::Insights::TimingProfiler::FTimingGraphTrack::GetNumSeriesForTimer

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/GraphTracks/TimingGraphTrack.h, строка 46 · prototype

```
uint32 UE::Insights::TimingProfiler::FTimingGraphTrack::GetNumSeriesForTimer(uint32 TimerId) const
```

[Разбор связанной реализации](symbols-0978.md#sym-977901)

<a id="sym-977918"></a>

## UE::Insights::TimingProfiler::FTimingGraphTrack::GetVisibleTimelineIndexes

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/GraphTracks/TimingGraphTrack.h, строка 48 · prototype

```
void UE::Insights::TimingProfiler::FTimingGraphTrack::GetVisibleTimelineIndexes(TSet<uint32> & TimelineIndexes)
```

[Разбор связанной реализации](symbols-0978.md#sym-977895)

<a id="sym-977919"></a>

## UE::Insights::TimingProfiler::FTimingGraphTrack::GetVisibleCpuSamplingThreads

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/GraphTracks/TimingGraphTrack.h, строка 49 · prototype

```
void UE::Insights::TimingProfiler::FTimingGraphTrack::GetVisibleCpuSamplingThreads(TSet<uint32> & Threads)
```

[Разбор связанной реализации](symbols-0978.md#sym-977896)

<a id="sym-977920"></a>

## UE::Insights::TimingProfiler::FTimingGraphTrack::RegisterTimingViewCallbacks

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/GraphTracks/TimingGraphTrack.h, строка 52 · prototype

```
void UE::Insights::TimingProfiler::FTimingGraphTrack::RegisterTimingViewCallbacks()
```

[Разбор связанной реализации](symbols-0978.md#sym-977869)

<a id="sym-977921"></a>

## UE::Insights::TimingProfiler::FTimingGraphTrack::UnregisterTimingViewCallbacks

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/GraphTracks/TimingGraphTrack.h, строка 53 · prototype

```
void UE::Insights::TimingProfiler::FTimingGraphTrack::UnregisterTimingViewCallbacks()
```

[Разбор связанной реализации](symbols-0978.md#sym-977872)

<a id="sym-977922"></a>

## UE::Insights::TimingProfiler::FTimingGraphTrack::GetThreadTimingSharedState

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/GraphTracks/TimingGraphTrack.h, строка 55 · prototype

```
TSharedPtr<FThreadTimingSharedState> UE::Insights::TimingProfiler::FTimingGraphTrack::GetThreadTimingSharedState() const
```

[Разбор связанной реализации](symbols-0978.md#sym-977894)

<a id="sym-977923"></a>

## UE::Insights::TimingProfiler::FTimingGraphTrack::DrawVerticalAxisGrid

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/GraphTracks/TimingGraphTrack.h, строка 57 · prototype

```
void UE::Insights::TimingProfiler::FTimingGraphTrack::DrawVerticalAxisGrid(const ITimingTrackDrawContext & Context) const
```

[Разбор связанной реализации](symbols-0978.md#sym-977899)

<a id="sym-977924"></a>

## UE::Insights::TimingProfiler::FTimingGraphTrack::LoadDefaultSettings

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/GraphTracks/TimingGraphTrack.h, строка 59 · prototype

```
void UE::Insights::TimingProfiler::FTimingGraphTrack::LoadDefaultSettings()
```

[Разбор связанной реализации](symbols-0978.md#sym-977898)

<a id="sym-977925"></a>

## UE::Insights::TimingProfiler::FTimingGraphTrack::ContextMenu_ToggleOption_Execute

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/GraphTracks/TimingGraphTrack.h, строка 62 · prototype

```
void UE::Insights::TimingProfiler::FTimingGraphTrack::ContextMenu_ToggleOption_Execute(EGraphOptions Option)
```

[Разбор связанной реализации](symbols-0978.md#sym-977897)

<a id="sym-977926"></a>

## UE::Insights::TimingProfiler::FUserAnnotation::IsRange

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Models/UserAnnotation.h, строка 33 · function

```
bool UE::Insights::TimingProfiler::FUserAnnotation::IsRange() const
```

Результат определяет оператор > для левого операнда EndTime и правого операнда Time.

AST · строки 33–33

```
33 Возвращает EndTime > Time
```

<a id="sym-977927"></a>

## UE::Insights::TimingProfiler::FUserAnnotation::HasEventAnchor

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Models/UserAnnotation.h, строка 68 · function

```
bool UE::Insights::TimingProfiler::FUserAnnotation::HasEventAnchor() const
```

AST · строки 68–68

```
68 Возвращает !TimerName.IsEmpty() && EventEndTime > EventStartTime
```

<a id="sym-977928"></a>

## UE::Insights::TimingProfiler::EscapeIniString

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Models/UserAnnotationStore.cpp, строка 22 · function

```
FString UE::Insights::TimingProfiler::EscapeIniString(const FString & In)
```

AST · строки 22–29

```
24 Объявляет — FString Out = In;
25 Вызывает Out.ReplaceInline(TEXT("\\"), TEXT("\\\\"))
26 Вызывает Out.ReplaceInline(TEXT("\n"), TEXT("\\n"))
27 Вызывает Out.ReplaceInline(TEXT("\r"), TEXT("\\r"))
28 Возвращает Out
```

<a id="sym-977929"></a>

## UE::Insights::TimingProfiler::UnescapeIniStringInline

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Models/UserAnnotationStore.cpp, строка 31 · function

```
void UE::Insights::TimingProfiler::UnescapeIniStringInline(FString & InOut)
```

AST · строки 31–39

```
35 Вызывает InOut.ReplaceInline(TEXT("\\\\"), TEXT("\x01"))
36 Вызывает InOut.ReplaceInline(TEXT("\\n"), TEXT("\n"))
37 Вызывает InOut.ReplaceInline(TEXT("\\r"), TEXT("\r"))
38 Вызывает InOut.ReplaceInline(TEXT("\x01"), TEXT("\\"))
```

<a id="sym-977930"></a>

## UE::Insights::TimingProfiler::FUserAnnotationStore::FUserAnnotationStore

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Models/UserAnnotationStore.cpp, строка 43 · function

```
UE::Insights::TimingProfiler::FUserAnnotationStore::FUserAnnotationStore(TSharedPtr<FTraceMetadataFile> InMetadataFile)
```

AST · строки 43–46

```
44 Инициализирует — : MetadataFile(InMetadataFile)
45 Пустое тело функции.
```

<a id="sym-977931"></a>

## UE::Insights::TimingProfiler::FUserAnnotationStore::LoadFromMetadata

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Models/UserAnnotationStore.cpp, строка 50 · function

```
void UE::Insights::TimingProfiler::FUserAnnotationStore::LoadFromMetadata()
```

AST · строки 50–72

```
52 Вызывает Annotations.Empty()
54 Если (!MetadataFile.IsValid() || !MetadataFile->IsLoaded())
56   Завершает вызов без значения
59 Объявляет — int32 Count = 0;
60 Вызывает MetadataFile->GetInt(AnnotationsSectionName, TEXT("AnnotationCount"), Count)
62 Цикл — for (int32 i = 0; i < Count; ++i)
64   Объявляет — FUserAnnotation Annotation;
65   Если (ReadAnnotationFromMetadata(i, Annotation))
67     Вызывает Annotations.Add(MoveTemp(Annotation))
71 Операция — ++ChangeNumber
```

<a id="sym-977932"></a>

## UE::Insights::TimingProfiler::FUserAnnotationStore::SyncSectionFromAnnotations

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Models/UserAnnotationStore.cpp, строка 76 · function

```
void UE::Insights::TimingProfiler::FUserAnnotationStore::SyncSectionFromAnnotations()
```

AST · строки 76–90

```
78 Если (!MetadataFile.IsValid())
80   Завершает вызов без значения
83 Вызывает MetadataFile->ClearSection(AnnotationsSectionName)
84 Вызывает MetadataFile->SetInt(AnnotationsSectionName, TEXT("AnnotationCount"), Annotations.Num())
86 Цикл — for (int32 i = 0; i < Annotations.Num(); ++i)
88   Вызывает WriteAnnotationToMetadata(i, Annotations[i])
```

<a id="sym-977933"></a>

## UE::Insights::TimingProfiler::FUserAnnotationStore::SetAnnotationsVisible

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Models/UserAnnotationStore.cpp, строка 94 · function

```
void UE::Insights::TimingProfiler::FUserAnnotationStore::SetAnnotationsVisible(bool bInVisible)
```

Выполняет присваивание bAnnotationsVisible из bInVisible. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 94–100

```
99 Записывает в bAnnotationsVisible значение bInVisible
```

<a id="sym-977934"></a>

## UE::Insights::TimingProfiler::FUserAnnotationStore::SaveToMetadata

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Models/UserAnnotationStore.cpp, строка 104 · function

```
bool UE::Insights::TimingProfiler::FUserAnnotationStore::SaveToMetadata()
```

AST · строки 104–113

```
106 Если (!MetadataFile.IsValid())
108   Возвращает false
111 Вызывает SyncSectionFromAnnotations()
112 Возвращает MetadataFile->Save()
```

<a id="sym-977935"></a>

## UE::Insights::TimingProfiler::FUserAnnotationStore::AddAnnotation

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Models/UserAnnotationStore.cpp, строка 117 · function

```
bool UE::Insights::TimingProfiler::FUserAnnotationStore::AddAnnotation(const FUserAnnotation & Annotation)
```

AST · строки 117–130

```
119 Вызывает Annotations.Add(Annotation)
120 Операция — ++ChangeNumber
122 Если (!SaveToMetadata())
124   Вызывает Annotations.Pop()
125   Операция — --ChangeNumber
126   Вызывает SyncSectionFromAnnotations()
127   Возвращает false
129 Возвращает true
```

<a id="sym-977936"></a>

## UE::Insights::TimingProfiler::FUserAnnotationStore::UpdateAnnotation

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Models/UserAnnotationStore.cpp, строка 134 · function

```
bool UE::Insights::TimingProfiler::FUserAnnotationStore::UpdateAnnotation(const FUserAnnotation & Annotation)
```

AST · строки 134–155

```
136 Цикл — for (int32 i = 0; i < Annotations.Num(); ++i)
138   Если (Annotations[i].Id == Annotation.Id)
140     Объявляет — FUserAnnotation Previous = Annotations[i];
141     Записывает в Annotations[i] значение Annotation
142     Операция — ++ChangeNumber
144     Если (!SaveToMetadata())
146       Записывает в Annotations[i] значение MoveTemp(Previous)
147       Операция — --ChangeNumber
148       Вызывает SyncSectionFromAnnotations()
149       Возвращает false
151     Возвращает true
154 Возвращает false
```

<a id="sym-977937"></a>

## UE::Insights::TimingProfiler::FUserAnnotationStore::RemoveAnnotation

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Models/UserAnnotationStore.cpp, строка 159 · function

```
bool UE::Insights::TimingProfiler::FUserAnnotationStore::RemoveAnnotation(const FGuid & Id)
```

AST · строки 159–180

```
161 Цикл — for (int32 i = 0; i < Annotations.Num(); ++i)
163   Если (Annotations[i].Id == Id)
165     Объявляет — FUserAnnotation Removed = MoveTemp(Annotations[i]);
166     Вызывает Annotations.RemoveAt(i)
167     Операция — ++ChangeNumber
169     Если (!SaveToMetadata())
171       Вызывает Annotations.Insert(MoveTemp(Removed), i)
172       Операция — --ChangeNumber
173       Вызывает SyncSectionFromAnnotations()
174       Возвращает false
176     Возвращает true
179 Возвращает false
```

<a id="sym-977938"></a>

## UE::Insights::TimingProfiler::FUserAnnotationStore::FindAnnotation

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Models/UserAnnotationStore.cpp, строка 184 · function

```
const FUserAnnotation * UE::Insights::TimingProfiler::FUserAnnotationStore::FindAnnotation(const FGuid & Id) const
```

AST · строки 184–194

```
186 Перебор — for (const FUserAnnotation& Annotation : Annotations)
188   Если (Annotation.Id == Id)
190     Возвращает &Annotation
193 Возвращает nullptr
```

<a id="sym-977939"></a>

## UE::Insights::TimingProfiler::FUserAnnotationStore::EnumerateAnnotations

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Models/UserAnnotationStore.cpp, строка 198 · function

```
void UE::Insights::TimingProfiler::FUserAnnotationStore::EnumerateAnnotations(double StartTime,double EndTime,TFunctionRef<void (const FUserAnnotation &)> Callback) const
```

AST · строки 198–219

```
200 Перебор — for (const FUserAnnotation& Annotation : Annotations)
202   Если (Annotation.IsRange())
205     Если (Annotation.EndTime >= StartTime && Annotation.Time <= EndTime)
207       Вызывает Callback(Annotation)
210   Иначе
213     Если (Annotation.Time >= StartTime && Annotation.Time <= EndTime)
215       Вызывает Callback(Annotation)
```

<a id="sym-977940"></a>

## UE::Insights::TimingProfiler::FUserAnnotationStore::WriteAnnotationToMetadata

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Models/UserAnnotationStore.cpp, строка 223 · function

```
void UE::Insights::TimingProfiler::FUserAnnotationStore::WriteAnnotationToMetadata(int32 Index,const FUserAnnotation & Annotation)
```

AST · строки 223–287

```
225 Объявляет — const FString Prefix = FString::Printf(TEXT("Annotation%d"), Index);
227 Вызывает MetadataFile->SetString(AnnotationsSectionName, *(Prefix + TEXT(".Id")), Annotation.Id.ToString())
229 Вызывает MetadataFile->SetDouble(AnnotationsSectionName, *(Prefix + TEXT(".Time")), Annotation.Time)
231 Вызывает MetadataFile->SetInt(AnnotationsSectionName, *(Prefix + TEXT(".GameFrame")), static_cast<int32>(Annotation.GameFrameNumber))
233 Вызывает MetadataFile->SetInt(AnnotationsSectionName, *(Prefix + TEXT(".RenderFrame")), static_cast<int32>(Annotation.RenderFrameNumber))
235 Если (Annotation.IsRange())
237   Вызывает MetadataFile->SetDouble(AnnotationsSectionName, *(Prefix + TEXT(".EndTime")), Annotation.EndTime)
239   Вызывает MetadataFile->SetInt(AnnotationsSectionName, *(Prefix + TEXT(".GameFrameEnd")), static_cast<int32>(Annotation.GameFrameNumberEnd))
241   Вызывает MetadataFile->SetInt(AnnotationsSectionName, *(Prefix + TEXT(".RenderFrameEnd")), static_cast<int32>(Annotation.RenderFrameNumberEnd))
244 Если (!Annotation.ThreadName.IsEmpty())
246   Вызывает MetadataFile->SetString(AnnotationsSectionName, *(Prefix + TEXT(".ThreadName")), EscapeIniString(Annotation.ThreadName))
249 Если (Annotation.HasEventAnchor())
251   Вызывает MetadataFile->SetString(AnnotationsSectionName, *(Prefix + TEXT(".TimerName")), EscapeIniString(Annotation.TimerName))
253   Вызывает MetadataFile->SetDouble(AnnotationsSectionName, *(Prefix + TEXT(".EventStartTime")), Annotation.EventStartTime)
255   Вызывает MetadataFile->SetDouble(AnnotationsSectionName, *(Prefix + TEXT(".EventEndTime")), Annotation.EventEndTime)
257   Вызывает MetadataFile->SetInt(AnnotationsSectionName, *(Prefix + TEXT(".EventDepth")), static_cast<int32>(Annotation.EventDepth))
260 Вызывает MetadataFile->SetString(AnnotationsSectionName, *(Prefix + TEXT(".Text")), EscapeIniString(Annotation.Text))
262 Если (!Annotation.Description.IsEmpty())
264   Вызывает MetadataFile->SetString(AnnotationsSectionName, *(Prefix + TEXT(".Description")), EscapeIniString(Annotation.Description))
267 Вызывает MetadataFile->SetString(AnnotationsSectionName, *(Prefix + TEXT(".Color")), FString::Printf(TEXT("(R=%f,G=%f,B=%f,A=%f)"), Annotation.Color.R, Annotation.Color.G, Annotation.Color.B, Annotation.Color.A))
271 Если (!Annotation.bVisible)
273   Вызывает MetadataFile->SetInt(AnnotationsSectionName, *(Prefix + TEXT(".bVisible")), Annotation.bVisible ? 1 : 0)
276 Вызывает MetadataFile->SetString(AnnotationsSectionName, *(Prefix + TEXT(".Author")), EscapeIniString(Annotation.Author))
278 Если (!Annotation.Source.IsEmpty())
280   Вызывает MetadataFile->SetString(AnnotationsSectionName, *(Prefix + TEXT(".Source")), EscapeIniString(Annotation.Source))
283 Вызывает MetadataFile->SetString(AnnotationsSectionName, *(Prefix + TEXT(".CreatedAt")), Annotation.CreatedAt.ToIso8601())
285 Вызывает MetadataFile->SetString(AnnotationsSectionName, *(Prefix + TEXT(".ModifiedAt")), Annotation.ModifiedAt.ToIso8601())
```

<a id="sym-977941"></a>

## UE::Insights::TimingProfiler::FUserAnnotationStore::ReadAnnotationFromMetadata

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Models/UserAnnotationStore.cpp, строка 291 · function

```
bool UE::Insights::TimingProfiler::FUserAnnotationStore::ReadAnnotationFromMetadata(int32 Index,FUserAnnotation & OutAnnotation)
```

AST · строки 291–389

```
293 Объявляет — const FString Prefix = FString::Printf(TEXT("Annotation%d"), Index);
295 Объявляет — FString IdStr;
296 Если (!MetadataFile->GetString(AnnotationsSectionName, *(Prefix + TEXT(".Id")), IdStr))
298   Возвращает false
300 Если (!FGuid::Parse(IdStr, OutAnnotation.Id))
302   Возвращает false
305 Вызывает MetadataFile->GetDouble(AnnotationsSectionName, *(Prefix + TEXT(".Time")), OutAnnotation.Time)
306 Вызывает MetadataFile->GetDouble(AnnotationsSectionName, *(Prefix + TEXT(".EndTime")), OutAnnotation.EndTime)
308 Объявляет — int32 GameFrame = 0;
309 Если (MetadataFile->GetInt(AnnotationsSectionName, *(Prefix + TEXT(".GameFrame")), GameFrame))
311   Записывает в OutAnnotation.GameFrameNumber значение static_cast<uint32>(GameFrame)
313 Объявляет — int32 RenderFrame = 0;
314 Если (MetadataFile->GetInt(AnnotationsSectionName, *(Prefix + TEXT(".RenderFrame")), RenderFrame))
316   Записывает в OutAnnotation.RenderFrameNumber значение static_cast<uint32>(RenderFrame)
318 Объявляет — int32 GameFrameEnd = 0;
319 Если (MetadataFile->GetInt(AnnotationsSectionName, *(Prefix + TEXT(".GameFrameEnd")), GameFrameEnd))
321   Записывает в OutAnnotation.GameFrameNumberEnd значение static_cast<uint32>(GameFrameEnd)
323 Объявляет — int32 RenderFrameEnd = 0;
324 Если (MetadataFile->GetInt(AnnotationsSectionName, *(Prefix + TEXT(".RenderFrameEnd")), RenderFrameEnd))
326   Записывает в OutAnnotation.RenderFrameNumberEnd значение static_cast<uint32>(RenderFrameEnd)
328 Если (MetadataFile->GetString(AnnotationsSectionName, *(Prefix + TEXT(".ThreadName")), OutAnnotation.ThreadName))
330   Вызывает UnescapeIniStringInline(OutAnnotation.ThreadName)
333 Если (MetadataFile->GetString(AnnotationsSectionName, *(Prefix + TEXT(".TimerName")), OutAnnotation.TimerName))
335   Вызывает UnescapeIniStringInline(OutAnnotation.TimerName)
337 Вызывает MetadataFile->GetDouble(AnnotationsSectionName, *(Prefix + TEXT(".EventStartTime")), OutAnnotation.EventStartTime)
338 Вызывает MetadataFile->GetDouble(AnnotationsSectionName, *(Prefix + TEXT(".EventEndTime")), OutAnnotation.EventEndTime)
339 Объявляет — int32 EventDepth = 0;
340 Если (MetadataFile->GetInt(AnnotationsSectionName, *(Prefix + TEXT(".EventDepth")), EventDepth))
342   Записывает в OutAnnotation.EventDepth значение static_cast<uint32>(EventDepth)
345 Если (MetadataFile->GetString(AnnotationsSectionName, *(Prefix + TEXT(".Text")), OutAnnotation.Text))
347   Вызывает UnescapeIniStringInline(OutAnnotation.Text)
349 Если (MetadataFile->GetString(AnnotationsSectionName, *(Prefix + TEXT(".Description")), OutAnnotation.Description))
351   Вызывает UnescapeIniStringInline(OutAnnotation.Description)
354 Объявляет — FString ColorStr;
355 Если (MetadataFile->GetString(AnnotationsSectionName, *(Prefix + TEXT(".Color")), ColorStr))
357   Вызывает OutAnnotation.Color.InitFromString(ColorStr)
361 Объявляет — int32 VisibleInt = 1;
362 Если (MetadataFile->GetInt(AnnotationsSectionName, *(Prefix + TEXT(".bVisible")), VisibleInt))
364   Записывает в OutAnnotation.bVisible значение (VisibleInt != 0)
367 Если (MetadataFile->GetString(AnnotationsSectionName, *(Prefix + TEXT(".Author")), OutAnnotation.Author))
369   Вызывает UnescapeIniStringInline(OutAnnotation.Author)
371 Если (MetadataFile->GetString(AnnotationsSectionName, *(Prefix + TEXT(".Source")), OutAnnotation.Source))
373   Вызывает UnescapeIniStringInline(OutAnnotation.Source)
376 Объявляет — FString CreatedAtStr;
377 Если (MetadataFile->GetString(AnnotationsSectionName, *(Prefix + TEXT(".CreatedAt")), CreatedAtStr))
379   Вызывает FDateTime::ParseIso8601(*CreatedAtStr, OutAnnotation.CreatedAt)
382 Объявляет — FString ModifiedAtStr;
383 Если (MetadataFile->GetString(AnnotationsSectionName, *(Prefix + TEXT(".ModifiedAt")), ModifiedAtStr))
385   Вызывает FDateTime::ParseIso8601(*ModifiedAtStr, OutAnnotation.ModifiedAt)
388 Возвращает true
```

<a id="sym-977942"></a>

## UE::Insights::TimingProfiler::FUserAnnotationStore::FUserAnnotationStore

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Models/UserAnnotationStore.h, строка 25 · prototype

```
UE::Insights::TimingProfiler::FUserAnnotationStore::FUserAnnotationStore(TSharedPtr<FTraceMetadataFile> InMetadataFile)
```

[Разбор связанной реализации](symbols-0978.md#sym-977930)

<a id="sym-977943"></a>

## UE::Insights::TimingProfiler::FUserAnnotationStore::LoadFromMetadata

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Models/UserAnnotationStore.h, строка 27 · prototype

```
void UE::Insights::TimingProfiler::FUserAnnotationStore::LoadFromMetadata()
```

[Разбор связанной реализации](symbols-0978.md#sym-977931)

<a id="sym-977944"></a>

## UE::Insights::TimingProfiler::FUserAnnotationStore::SaveToMetadata

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Models/UserAnnotationStore.h, строка 28 · prototype

```
bool UE::Insights::TimingProfiler::FUserAnnotationStore::SaveToMetadata()
```

[Разбор связанной реализации](symbols-0978.md#sym-977934)

<a id="sym-977945"></a>

## UE::Insights::TimingProfiler::FUserAnnotationStore::AddAnnotation

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Models/UserAnnotationStore.h, строка 30 · prototype

```
bool UE::Insights::TimingProfiler::FUserAnnotationStore::AddAnnotation(const FUserAnnotation & Annotation)
```

[Разбор связанной реализации](symbols-0978.md#sym-977935)

<a id="sym-977946"></a>

## UE::Insights::TimingProfiler::FUserAnnotationStore::UpdateAnnotation

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Models/UserAnnotationStore.h, строка 31 · prototype

```
bool UE::Insights::TimingProfiler::FUserAnnotationStore::UpdateAnnotation(const FUserAnnotation & Annotation)
```

[Разбор связанной реализации](symbols-0978.md#sym-977936)

<a id="sym-977947"></a>

## UE::Insights::TimingProfiler::FUserAnnotationStore::RemoveAnnotation

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Models/UserAnnotationStore.h, строка 32 · prototype

```
bool UE::Insights::TimingProfiler::FUserAnnotationStore::RemoveAnnotation(const FGuid & Id)
```

[Разбор связанной реализации](symbols-0978.md#sym-977937)

<a id="sym-977948"></a>

## UE::Insights::TimingProfiler::FUserAnnotationStore::FindAnnotation

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Models/UserAnnotationStore.h, строка 33 · prototype

```
const FUserAnnotation * UE::Insights::TimingProfiler::FUserAnnotationStore::FindAnnotation(const FGuid & Id) const
```

[Разбор связанной реализации](symbols-0978.md#sym-977938)

<a id="sym-977949"></a>

## UE::Insights::TimingProfiler::FUserAnnotationStore::EnumerateAnnotations

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Models/UserAnnotationStore.h, строка 35 · prototype

```
void UE::Insights::TimingProfiler::FUserAnnotationStore::EnumerateAnnotations(double StartTime,double EndTime,TFunctionRef<void (const FUserAnnotation &)> Callback) const
```

[Разбор связанной реализации](symbols-0978.md#sym-977939)

<a id="sym-977950"></a>

## UE::Insights::TimingProfiler::FUserAnnotationStore::GetAllAnnotations

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Models/UserAnnotationStore.h, строка 37 · function

```
const TArray<FUserAnnotation> & UE::Insights::TimingProfiler::FUserAnnotationStore::GetAllAnnotations() const
```

Границы Ctags · строки 37–37

```
37 Возвращает Annotations
```

<a id="sym-977951"></a>

## UE::Insights::TimingProfiler::FUserAnnotationStore::GetChangeNumber

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Models/UserAnnotationStore.h, строка 38 · function

```
uint64 UE::Insights::TimingProfiler::FUserAnnotationStore::GetChangeNumber() const
```

AST · строки 38–38

```
38 Возвращает ChangeNumber
```

<a id="sym-977952"></a>

## UE::Insights::TimingProfiler::FUserAnnotationStore::AreAnnotationsVisible

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Models/UserAnnotationStore.h, строка 41 · function

```
bool UE::Insights::TimingProfiler::FUserAnnotationStore::AreAnnotationsVisible() const
```

AST · строки 41–41

```
41 Возвращает bAnnotationsVisible
```

<a id="sym-977953"></a>

## UE::Insights::TimingProfiler::FUserAnnotationStore::SetAnnotationsVisible

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Models/UserAnnotationStore.h, строка 42 · prototype

```
void UE::Insights::TimingProfiler::FUserAnnotationStore::SetAnnotationsVisible(bool bInVisible)
```

[Разбор связанной реализации](symbols-0978.md#sym-977933)

<a id="sym-977954"></a>

## UE::Insights::TimingProfiler::FUserAnnotationStore::SyncSectionFromAnnotations

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Models/UserAnnotationStore.h, строка 46 · prototype

```
void UE::Insights::TimingProfiler::FUserAnnotationStore::SyncSectionFromAnnotations()
```

[Разбор связанной реализации](symbols-0978.md#sym-977932)

Комментарий исходника

```
Rewrites the [Annotations] section in MetadataFile from the in-memory Annotations array.
```

<a id="sym-977955"></a>

## UE::Insights::TimingProfiler::FUserAnnotationStore::WriteAnnotationToMetadata

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Models/UserAnnotationStore.h, строка 47 · prototype

```
void UE::Insights::TimingProfiler::FUserAnnotationStore::WriteAnnotationToMetadata(int32 Index,const FUserAnnotation & Annotation)
```

[Разбор связанной реализации](symbols-0978.md#sym-977940)

<a id="sym-977956"></a>

## UE::Insights::TimingProfiler::FUserAnnotationStore::ReadAnnotationFromMetadata

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Models/UserAnnotationStore.h, строка 48 · prototype

```
bool UE::Insights::TimingProfiler::FUserAnnotationStore::ReadAnnotationFromMetadata(int32 Index,FUserAnnotation & OutAnnotation)
```

[Разбор связанной реализации](symbols-0978.md#sym-977941)

<a id="sym-977957"></a>

## UE::Insights::TimingProfiler::FTimingProfilerCommands::FTimingProfilerCommands

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/TimingProfilerCommands.cpp, строка 24 · function

```
UE::Insights::TimingProfiler::FTimingProfilerCommands::FTimingProfilerCommands()
```

AST · строки 24–31

```
25 Инициализирует — : TCommands<FTimingProfilerCommands>( TEXT("TimingProfilerCommands"), NSLOCTEXT("Contexts", "TimingProfilerCommands", "Insights - Timing Insights"), NAME_None, FInsightsStyle::GetStyleSetName())
30 Пустое тело функции.
```

<a id="sym-977958"></a>

## UE::Insights::TimingProfiler::FTimingProfilerCommands::RegisterCommands

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/TimingProfilerCommands.cpp, строка 37 · function

```
UE_DISABLE_OPTIMIZATION_SHIP void UE::Insights::TimingProfiler::FTimingProfilerCommands::RegisterCommands()
```

AST · строки 37–92

```
39 Вызывает UI_COMMAND(ToggleFramesTrackVisibility, "Frames", "Toggles the visibility of the Frames track.", EUserInterfaceActionType::ToggleButton, FInputChord())
45 Вызывает UI_COMMAND(ToggleTimingViewVisibility, "Timing", "Toggles the visibility of the main Timing view.", EUserInterfaceActionType::ToggleButton, FInputChord())
51 Вызывает UI_COMMAND(ToggleTimersViewVisibility, "Timers", "Toggles the visibility of the Timers view.", EUserInterfaceActionType::ToggleButton, FInputChord())
57 Вызывает UI_COMMAND(ToggleCallersTreeViewVisibility, "Callers", "Toggles the visibility of the Callers tree view.", EUserInterfaceActionType::ToggleButton, FInputChord())
63 Вызывает UI_COMMAND(ToggleCalleesTreeViewVisibility, "Callees", "Toggles the visibility of the Callees tree view.", EUserInterfaceActionType::ToggleButton, FInputChord())
69 Вызывает UI_COMMAND(ToggleStatsCountersViewVisibility, "Counters", "Toggles the visibility of the Counters view.", EUserInterfaceActionType::ToggleButton, FInputChord())
75 Вызывает UI_COMMAND(ToggleLogViewVisibility, "Log", "Toggles the visibility of the Log view.", EUserInterfaceActionType::ToggleButton, FInputChord())
81 Вызывает UI_COMMAND(ToggleModulesViewVisibility, "Modules", "Toggles the visibility of the Modules view.", EUserInterfaceActionType::ToggleButton, FInputChord())
87 Вызывает UI_COMMAND(ToggleUserAnnotationsViewVisibility, "Annotations", "Toggles the visibility of the Annotations panel", EUserInterfaceActionType::ToggleButton, FInputChord())
```

<a id="sym-977959"></a>

## UE::Insights::TimingProfiler::FTimingViewCommands::FTimingViewCommands

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/TimingProfilerCommands.cpp, строка 99 · function

```
UE_ENABLE_OPTIMIZATION_SHIP UE::Insights::TimingProfiler::FTimingViewCommands::FTimingViewCommands()
```

AST · строки 99–106

```
100 Инициализирует — : TCommands<FTimingViewCommands>( TEXT("TimingViewCommands"), NSLOCTEXT("Contexts", "TimingViewCommands", "Insights - Timing View"), NAME_None, FInsightsStyle::GetStyleSetName())
105 Пустое тело функции.
```

<a id="sym-977960"></a>

## UE::Insights::TimingProfiler::FTimingViewCommands::RegisterCommands

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/TimingProfilerCommands.cpp, строка 112 · function

```
UE_DISABLE_OPTIMIZATION_SHIP void UE::Insights::TimingProfiler::FTimingViewCommands::RegisterCommands()
```

AST · строки 112–239

```
114 Вызывает UI_COMMAND(AutoHideEmptyTracks, "Auto Hide Empty Tracks", "Auto hide empty tracks (ex.: ones without timing events in the current viewport).\nThis option is persistent to the UnrealInsightsSettings.ini file.", EUserInterfaceActionType::ToggleButton, FInputChord(EKeys::V))
120 Вызывает UI_COMMAND(PanningOnScreenEdges, "Allow Panning on Screen Edges", "If enabled, the panning is allowed to continue when the mouse cursor reaches the edges of the screen.\nThis option is persistent to the UnrealInsightsSettings.ini file.", EUserInterfaceActionType::ToggleButton, FInputChord())
126 Вызывает UI_COMMAND(ToggleCompactMode, "Compact Mode", "Toggle compact mode for supporting tracks.\n(ex.: the timing tracks will be displayed with reduced height)", EUserInterfaceActionType::ToggleButton, FInputChord(EKeys::C))
132 Вызывает UI_COMMAND(ShowMainGraphTrack, "Graph Track", "Shows/hides the main Graph track.", EUserInterfaceActionType::ToggleButton, FInputChord(EKeys::G))
138 Вызывает UI_COMMAND(QuickFind, "Quick Find...", "Quick find or filter events in the timing view.", EUserInterfaceActionType::Button, FInputChord(EModifierKey::Control, EKeys::F))
144 Вызывает UI_COMMAND(GoToFrame, "Go to Frame...", "Navigate the timing view to a specific game or render frame by number.", EUserInterfaceActionType::Button, FInputChord(EModifierKey::Control, EKeys::G))
150 Вызывает UI_COMMAND(GoToTime, "Go to Time...", "Navigate the timing view to a specific timestamp.", EUserInterfaceActionType::Button, FInputChord(EModifierKey::Control, EKeys::T))
156 Вызывает UI_COMMAND(TrimAndSaveAs, "Trim and Save As...", "Trim the current trace using the selected time range and save it as new trace file.", EUserInterfaceActionType::Button, FInputChord())
162 Вызывает UI_COMMAND(NextAnnotation, "Next Annotation", "Navigate to the next user annotation", EUserInterfaceActionType::Button, FInputChord(EModifierKey::Control, EKeys::N))
168 Вызывает UI_COMMAND(PrevAnnotation, "Previous Annotation", "Navigate to the previous user annotation", EUserInterfaceActionType::Button, FInputChord(EModifierKey::Control | EModifierKey::Shift, EKeys::N))
174 Вызывает UI_COMMAND(ToggleFloatingAnnotations, "Toggle Floating Annotations", "Toggle floating annotation callouts", EUserInterfaceActionType::ToggleButton, FInputChord())
180 Вызывает UI_COMMAND(ToggleAllAnnotationVisibility, "Toggle All Annotations", "Show or hide all user annotations", EUserInterfaceActionType::Button, FInputChord())
186 Вызывает UI_COMMAND(AddPointAnnotation, "Add Time Annotation", "Add a time annotation at the current position.\nRequires the Annotations track to be visible (toggle via Other menu).", EUserInterfaceActionType::Button, FInputChord(EModifierKey::Control, EKeys::B))
192 Вызывает UI_COMMAND(AddRangeAnnotation, "Add Range Annotation", "Add a range annotation over the current selection.\nRequires the Annotations track to be visible (toggle via Other menu).", EUserInterfaceActionType::Button, FInputChord(EModifierKey::Control | EModifierKey::Shift, EKeys::B))
198 Вызывает UI_COMMAND(AddEventAnnotation, "Add Event Annotation", "Add an annotation on the hovered event.\nRequires the Annotations track to be visible (toggle via Other menu).", EUserInterfaceActionType::Button, FInputChord(EModifierKey::Control | EModifierKey::Alt, EKeys::B))
204 Вызывает UI_COMMAND(FindPreviousInstance, "Previous Instance", "Navigates to and selects the previous timing event instance for the selected event's timer.", EUserInterfaceActionType::Button, FInputChord(EModifierKey::Shift, EKeys::Comma))
210 Вызывает UI_COMMAND(FindNextInstance, "Next Instance", "Navigates to and selects the next timing event instance for the selected event's timer.", EUserInterfaceActionType::Button, FInputChord(EModifierKey::Shift, EKeys::Period))
216 Вызывает UI_COMMAND(FindMaxInstance, "Maximum Duration Instance", "Navigates to and selects the timing event instance with the maximum duration, for the selected event's timer.", EUserInterfaceActionType::Button, FInputChord(EModifierKey::Shift, EKeys::Slash))
222 Вызывает UI_COMMAND(FindPreviousInstanceInSelection, "Previous Instance in Selection", "Navigates to and selects the previous timing event instance for the selected event's timer, in the selected time range.", EUserInterfaceActionType::Button, FInputChord(EKeys::Comma))
228 Вызывает UI_COMMAND(FindNextInstanceInSelection, "Next Instance in Selection", "Navigates to and selects the next timing event instance for the selected event's timer, in the selected time range.", EUserInterfaceActionType::Button, FInputChord(EKeys::Period))
234 Вызывает UI_COMMAND(FindMaxInstanceInSelection, "Maximum Duration Instance in Selection", "Navigates to and selects the timing event instance with the maximum duration, for the selected event's timer, in the selected time range.", EUserInterfaceActionType::Button, FInputChord(EKeys::Slash))
```

<a id="sym-977961"></a>

## UE::Insights::TimingProfiler::FTimingProfilerCommands::FTimingProfilerCommands

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/TimingProfilerCommands.h, строка 23 · prototype

```
UE::Insights::TimingProfiler::FTimingProfilerCommands::FTimingProfilerCommands()
```

[Разбор связанной реализации](symbols-0978.md#sym-977957)

<a id="sym-977962"></a>

## UE::Insights::TimingProfiler::FTimingProfilerCommands::~FTimingProfilerCommands

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/TimingProfilerCommands.h, строка 24 · prototype

```
UE::Insights::TimingProfiler::FTimingProfilerCommands::~FTimingProfilerCommands()
```

Явное объявление · строки 24–24

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-977963"></a>

## UE::Insights::TimingProfiler::FTimingProfilerCommands::RegisterCommands

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/TimingProfilerCommands.h, строка 25 · prototype

```
void UE::Insights::TimingProfiler::FTimingProfilerCommands::RegisterCommands()
```

Реализация для этой записи пока не установлена.

<a id="sym-977964"></a>

## UE::Insights::TimingProfiler::FTimingViewCommands::FTimingViewCommands

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/TimingProfilerCommands.h, строка 61 · prototype

```
UE::Insights::TimingProfiler::FTimingViewCommands::FTimingViewCommands()
```

Реализация для этой записи пока не установлена.

<a id="sym-977965"></a>

## UE::Insights::TimingProfiler::FTimingViewCommands::~FTimingViewCommands

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/TimingProfilerCommands.h, строка 62 · prototype

```
UE::Insights::TimingProfiler::FTimingViewCommands::~FTimingViewCommands()
```

Явное объявление · строки 62–62

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-977966"></a>

## UE::Insights::TimingProfiler::FTimingViewCommands::RegisterCommands

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/TimingProfilerCommands.h, строка 63 · prototype

```
void UE::Insights::TimingProfiler::FTimingViewCommands::RegisterCommands()
```

Реализация для этой записи пока не установлена.

<a id="sym-977967"></a>

## UE::Insights::TimingProfiler::FTimingProfilerActionManager::FTimingProfilerActionManager

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/TimingProfilerCommands.h, строка 141 · function

```
UE::Insights::TimingProfiler::FTimingProfilerActionManager::FTimingProfilerActionManager(class FTimingProfilerManager * Instance)
```

AST · строки 141–143

```
142 Инициализирует — : This(Instance)
143 Пустое тело функции.
```

<a id="sym-977968"></a>

## DEFINE_LOG_CATEGORY

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/TimingProfilerManager.cpp, строка 37 · prototype

```
DEFINE_LOG_CATEGORY(LogTimingProfiler)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-977969"></a>

## UE::Insights::TimingProfiler::FTimingProfilerManager::Get

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/TimingProfilerManager.cpp, строка 57 · function

```
TSharedPtr<FTimingProfilerManager> UE::Insights::TimingProfiler::FTimingProfilerManager::Get()
```

AST · строки 57–60

```
59 Возвращает FTimingProfilerManager::Instance
```

<a id="sym-977970"></a>

## UE::Insights::TimingProfiler::FTimingProfilerManager::CreateInstance

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/TimingProfilerManager.cpp, строка 64 · function

```
TSharedPtr<FTimingProfilerManager> UE::Insights::TimingProfiler::FTimingProfilerManager::CreateInstance()
```

AST · строки 64–75

```
66 Вызывает ensure(!FTimingProfilerManager::Instance.IsValid())
67 Если (FTimingProfilerManager::Instance.IsValid())
69   Вызывает FTimingProfilerManager::Instance.Reset()
72 Записывает в FTimingProfilerManager::Instance значение MakeShared<FTimingProfilerManager>(FInsightsManager::Get()->GetCommandList())
74 Возвращает FTimingProfilerManager::Instance
```

<a id="sym-977971"></a>

## UE::Insights::TimingProfiler::FTimingProfilerManager::FTimingProfilerManager

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/TimingProfilerManager.cpp, строка 79 · function

```
UE::Insights::TimingProfiler::FTimingProfilerManager::FTimingProfilerManager(TSharedRef<FUICommandList> InCommandList)
```

AST · строки 79–87

```
80 Инициализирует — : CommandList(InCommandList) , ActionManager(this) , Filter(MakeShared<FLogFilter>()) , TimerButterflyAggregator(MakeShared<FTimerButterflyAggregator>()) , MajorTabId(FInsightsManagerTabs::TimingProfilerTabId) , LogListingName("TimingInsights")
86 Пустое тело функции.
```

<a id="sym-977972"></a>

## UE::Insights::TimingProfiler::FTimingProfilerManager::Initialize

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/TimingProfilerManager.cpp, строка 91 · function

```
void UE::Insights::TimingProfiler::FTimingProfilerManager::Initialize(IUnrealInsightsModule & InsightsModule)
```

AST · строки 91–117

```
93 Вызывает ensure(!bIsInitialized)
94 Если (bIsInitialized)
96   Завершает вызов без значения
98 Записывает в bIsInitialized значение true
100 Вызывает UE_LOGF(LogTimingProfiler, Log, "Initialize")
103 Записывает в OnTick значение FTickerDelegate::CreateSP(this, &FTimingProfilerManager::Tick)
104 Записывает в OnTickHandle значение FTSTicker::GetCoreTicker().AddTicker(OnTick, 0.0f)
106 Объявляет — const FInsightsSettings& Settings = FInsightsManager::Get()->GetSettings();
107 Записывает в EventDepthLimitMin значение Settings.GetTimingTrackDepthLimitMin()
108 Записывает в EventDepthLimitMax значение Settings.GetTimingTrackDepthLimitMax()
110 Вызывает FTimingProfilerCommands::Register()
111 Вызывает BindCommands()
113 Вызывает InsightsModule.OnRegisterMajorTabExtension(MajorTabId)
115 Вызывает FInsightsManager::Get()->GetSessionChangedEvent().AddSP(this, &FTimingProfilerManager::OnSessionChanged)
116 Вызывает OnSessionChanged()
```

<a id="sym-977973"></a>

## UE::Insights::TimingProfiler::FTimingProfilerManager::Shutdown

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/TimingProfilerManager.cpp, строка 121 · function

```
void UE::Insights::TimingProfiler::FTimingProfilerManager::Shutdown()
```

AST · строки 121–151

```
123 Если (!bIsInitialized)
125   Завершает вызов без значения
127 Записывает в bIsInitialized значение false
130 Если (FModuleManager::Get().IsModuleLoaded("MessageLog"))
132   Объявляет — FMessageLogModule& MessageLogModule = FModuleManager::LoadModuleChecked<FMessageLogModule>("MessageLog");
133   Если (MessageLogModule.IsRegisteredLogListing(GetLogListingName()))
135     Вызывает MessageLogModule.UnregisterLogListing(GetLogListingName())
139 Вызывает FInsightsManager::Get()->GetSessionChangedEvent().RemoveAll(this)
141 Вызывает FTimingProfilerCommands::Unregister()
143 Вызывает Filter->Reset()
146 Вызывает FTSTicker::RemoveTicker(OnTickHandle)
148 Вызывает FTimingProfilerManager::Instance.Reset()
150 Вызывает UE_LOGF(LogTimingProfiler, Log, "Shutdown")
```

<a id="sym-977974"></a>

## UE::Insights::TimingProfiler::FTimingProfilerManager::~FTimingProfilerManager

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/TimingProfilerManager.cpp, строка 155 · function

```
UE::Insights::TimingProfiler::FTimingProfilerManager::~FTimingProfilerManager()
```

Передаёт управление ensure с аргументами !bIsInitialized. Сам вызов записан как отдельная инструкция.

AST · строки 155–158

```
157 Вызывает ensure(!bIsInitialized)
```

<a id="sym-977975"></a>

## UE::Insights::TimingProfiler::FTimingProfilerManager::BindCommands

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/TimingProfilerManager.cpp, строка 162 · function

```
void UE::Insights::TimingProfiler::FTimingProfilerManager::BindCommands()
```

AST · строки 162–173

```
164 Вызывает ActionManager.Map_ToggleFramesTrackVisibility()
165 Вызывает ActionManager.Map_ToggleTimingViewVisibility()
166 Вызывает ActionManager.Map_ToggleTimersViewVisibility()
167 Вызывает ActionManager.Map_ToggleCallersTreeViewVisibility()
168 Вызывает ActionManager.Map_ToggleCalleesTreeViewVisibility()
169 Вызывает ActionManager.Map_ToggleStatsCountersViewVisibility()
170 Вызывает ActionManager.Map_ToggleLogViewVisibility()
171 Вызывает ActionManager.Map_ToggleModulesViewVisibility()
172 Вызывает ActionManager.Map_ToggleUserAnnotationsViewVisibility()
```

<a id="sym-977976"></a>

## UE::Insights::TimingProfiler::FTimingProfilerManager::RegisterMajorTabs

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/TimingProfilerManager.cpp, строка 177 · function

```
void UE::Insights::TimingProfiler::FTimingProfilerManager::RegisterMajorTabs(IUnrealInsightsModule & InsightsModule)
```

AST · строки 177–203

```
179 Объявляет — bool bShouldRegister = true;
181 Ветка препроцессора — #if WITH_EDITOR
182   Записывает в bShouldRegister значение GEnableTimingInsightsInEditor
185 Если (!bIsTabRegistered && bShouldRegister)
187   Записывает в bIsTabRegistered значение true
188   Объявляет — const FInsightsMajorTabConfig& Config = InsightsModule.FindMajorTabConfig(MajorTabId);
189   Если (Config.bIsAvailable)
192     Объявляет — FTabSpawnerEntry& TabSpawnerEntry = FGlobalTabmanager::Get()->RegisterNomadTabSpawner(MajorTabId, FOnSpawnTab::CreateRaw(this, &FTimingProfilerManager::SpawnTab), FCanSpawnTab::CreateRaw(this, &FTimingProfilerManager::CanSpawnTab)) .SetDisplayName(Config.TabLabel.IsSet() ? Config.TabLabel.GetValue() : LOCTEXT("TimingProfilerTabTitle", "Timing Insights")) .SetTooltipText(Config.TabTooltip.IsSet() ? Config.TabTooltip.GetValue() : LOCTEXT("TimingProfilerTooltipText", "Open the Timing Insights tab.")) .SetIcon(Config.TabIcon.IsSet() ? Config.TabIcon.GetValue() : FSlateIcon(FInsightsStyle::GetStyleSetName(), "Icons.TimingProfiler"));
199     Объявляет — TSharedRef<FWorkspaceItem> Group = Config.WorkspaceGroup.IsValid() ? Config.WorkspaceGroup.ToSharedRef() : FInsightsManager::Get()->GetInsightsMenuBuilder()->GetInsightsToolsGroup();
200     Вызывает TabSpawnerEntry.SetGroup(Group)
```

<a id="sym-977977"></a>

## UE::Insights::TimingProfiler::FTimingProfilerManager::UnregisterMajorTabs

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/TimingProfilerManager.cpp, строка 207 · function

```
void UE::Insights::TimingProfiler::FTimingProfilerManager::UnregisterMajorTabs()
```

AST · строки 207–211

```
209 Вызывает FGlobalTabmanager::Get()->UnregisterNomadTabSpawner(MajorTabId)
210 Записывает в bIsTabRegistered значение false
```

<a id="sym-977978"></a>

## UE::Insights::TimingProfiler::FTimingProfilerManager::SpawnTab

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/TimingProfilerManager.cpp, строка 215 · function

```
TSharedRef<SDockTab> UE::Insights::TimingProfiler::FTimingProfilerManager::SpawnTab(const FSpawnTabArgs & Args)
```

AST · строки 215–230

```
217 Объявляет — const TSharedRef<SDockTab> DockTab = SNew(SDockTab) .TabRole(ETabRole::NomadTab);
221 Вызывает DockTab->SetOnTabClosed(SDockTab::FOnTabClosedCallback::CreateRaw(this, &FTimingProfilerManager::OnTabClosed))
224 Объявляет — TSharedRef<STimingProfilerWindow> Window = SNew(STimingProfilerWindow, DockTab, Args.GetOwnerWindow());
225 Вызывает DockTab->SetContent(Window)
227 Вызывает AssignProfilerWindow(Window)
229 Возвращает DockTab
```

<a id="sym-977979"></a>

## UE::Insights::TimingProfiler::FTimingProfilerManager::CanSpawnTab

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/TimingProfilerManager.cpp, строка 234 · function

```
bool UE::Insights::TimingProfiler::FTimingProfilerManager::CanSpawnTab(const FSpawnTabArgs & Args) const
```

AST · строки 234–241

```
236 Ветка препроцессора — #if WITH_EDITOR
237   Возвращает true
238   Ветка препроцессора — #else
239     Возвращает bIsAvailable
```

<a id="sym-977980"></a>

## UE::Insights::TimingProfiler::FTimingProfilerManager::OnTabClosed

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/TimingProfilerManager.cpp, строка 245 · function

```
void UE::Insights::TimingProfiler::FTimingProfilerManager::OnTabClosed(TSharedRef<SDockTab> TabBeingClosed)
```

AST · строки 245–253

```
247 Вызывает OnWindowClosedEvent()
249 Вызывает RemoveProfilerWindow()
252 Вызывает TabBeingClosed->SetOnTabClosed(SDockTab::FOnTabClosedCallback())
```

<a id="sym-977981"></a>

## UE::Insights::TimingProfiler::FTimingProfilerManager::GetCommandList

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/TimingProfilerManager.cpp, строка 257 · function

```
const TSharedRef<FUICommandList> UE::Insights::TimingProfiler::FTimingProfilerManager::GetCommandList() const
```

AST · строки 257–260

```
259 Возвращает CommandList
```

<a id="sym-977982"></a>

## UE::Insights::TimingProfiler::FTimingProfilerManager::GetCommands

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/TimingProfilerManager.cpp, строка 264 · function

```
const FTimingProfilerCommands & UE::Insights::TimingProfiler::FTimingProfilerManager::GetCommands()
```

Возвращает результат FTimingProfilerCommands::Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 264–267

```
266 Возвращает FTimingProfilerCommands::Get()
```

<a id="sym-977983"></a>

## UE::Insights::TimingProfiler::FTimingProfilerManager::GetActionManager

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/TimingProfilerManager.cpp, строка 271 · function

```
FTimingProfilerActionManager & UE::Insights::TimingProfiler::FTimingProfilerManager::GetActionManager()
```

Границы Ctags · строки 271–274

```
273 Возвращает FTimingProfilerManager::Instance->ActionManager
```

<a id="sym-977984"></a>

## UE::Insights::TimingProfiler::FTimingProfilerManager::Tick

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/TimingProfilerManager.cpp, строка 278 · function

```
bool UE::Insights::TimingProfiler::FTimingProfilerManager::Tick(float DeltaTime)
```

AST · строки 278–321

```
280 Ветка препроцессора — #if WITH_EDITOR
281   Если (!bIsTabRegistered && GEnableTimingInsightsInEditor)
283     Объявляет — IUnrealInsightsModule& TraceInsightsModule = FModuleManager::LoadModuleChecked<IUnrealInsightsModule>("TraceInsights");
284     Вызывает RegisterMajorTabs(TraceInsightsModule)
288 Объявляет — TSharedPtr<FInsightsManager> InsightsManager = FInsightsManager::Get();
289 Вызывает check(InsightsManager.IsValid())
291 Объявляет — TSharedPtr<const TraceServices::IAnalysisSession> Session = InsightsManager->GetSession();
292 Если (Session.IsValid())
295   Если (!bIsAvailable && AvailabilityCheck.Tick())
297     Записывает в bIsAvailable значение true
299     Объявляет — FMessageLogModule& MessageLogModule = FModuleManager::LoadModuleChecked<FMessageLogModule>("MessageLog");
300     Вызывает MessageLogModule.RegisterLogListing(GetLogListingName(), LOCTEXT("TimingInsights", "Timing Insights"))
301     Вызывает MessageLogModule.EnableMessageLogDisplay(true)
303     Ветка препроцессора — #if !WITH_EDITOR
304       Если (FGlobalTabmanager::Get()->HasTabSpawner(MajorTabId))
306         Вызывает UE_LOGF(LogTimingProfiler, Log, "Opening the \"Timing Insights\" tab...")
307         Вызывает FGlobalTabmanager::Get()->TryInvokeTab(MajorTabId)
311   Иначе
314     Вызывает AvailabilityCheck.Disable()
317   Вызывает TimerButterflyAggregator->Tick(Session, 0.0f, DeltaTime, [this]() { FinishTimerButterflyAggregation(); })
320 Возвращает true
```

<a id="sym-977985"></a>

## UE::Insights::TimingProfiler::FTimingProfilerManager::Tick::__anona83256140102

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/TimingProfilerManager.cpp, строка 317 · function

```
UE::Insights::TimingProfiler::FTimingProfilerManager::Tick::__anona83256140102()
```

Лямбда AST · строки 317–317

```
317 Захват лямбды — [this]
317 Вызывает FinishTimerButterflyAggregation()
```

<a id="sym-977986"></a>

## UE::Insights::TimingProfiler::FTimingProfilerManager::FinishTimerButterflyAggregation

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/TimingProfilerManager.cpp, строка 325 · function

```
void UE::Insights::TimingProfiler::FTimingProfilerManager::FinishTimerButterflyAggregation()
```

AST · строки 325–348

```
327 Объявляет — TSharedPtr<STimingProfilerWindow> Wnd = GetProfilerWindow();
328 Если (Wnd)
330   Объявляет — TSharedPtr<STimerTreeView> CallersTreeView = Wnd->GetCallersTreeView();
331   Если (CallersTreeView)
333     Объявляет — TraceServices::ITimingProfilerButterfly* TimingProfilerButterfly = TimerButterflyAggregator->GetResultButterfly();
334     Объявляет — const TraceServices::FTimingProfilerButterflyNode& Callers = TimingProfilerButterfly->GenerateCallersTree(SelectedTimerId);
335     Вызывает CallersTreeView->SetTree(Callers)
338   Объявляет — TSharedPtr<STimerTreeView> CalleesTreeView = Wnd->GetCalleesTreeView();
339   Если (CalleesTreeView)
341     Объявляет — TraceServices::ITimingProfilerButterfly* TimingProfilerButterfly = TimerButterflyAggregator->GetResultButterfly();
342     Объявляет — const TraceServices::FTimingProfilerButterflyNode& Callees = TimingProfilerButterfly->GenerateCalleesTree(SelectedTimerId);
343     Вызывает CalleesTreeView->SetTree(Callees)
347 Вызывает TimerButterflyAggregator->ResetResults()
```

<a id="sym-977987"></a>

## UE::Insights::TimingProfiler::FTimingProfilerManager::ActivateMajorTab

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/TimingProfilerManager.cpp, строка 352 · function

```
void UE::Insights::TimingProfiler::FTimingProfilerManager::ActivateMajorTab()
```

AST · строки 352–361

```
355 Объявляет — TSharedPtr<SDockTab> MajorTab = FGlobalTabmanager::Get()->FindExistingLiveTab(MajorTabId);
356 Если (MajorTab.IsValid())
358   Вызывает MajorTab->ActivateInParent(ETabActivationCause::SetDirectly)
359   Вызывает ActivateView()
```

<a id="sym-977988"></a>

## UE::Insights::TimingProfiler::FTimingProfilerManager::ActivateView

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/TimingProfilerManager.cpp, строка 365 · function

```
void UE::Insights::TimingProfiler::FTimingProfilerManager::ActivateView()
```

AST · строки 365–379

```
368 Объявляет — TSharedPtr<STimingProfilerWindow> Wnd = GetProfilerWindow();
369 Если (Wnd)
371   Объявляет — TSharedPtr<FTabManager> TabManager = Wnd->GetTabManager();
372   Объявляет — TSharedPtr<SDockTab> MinorTab = TabManager->FindExistingLiveTab(FTimingProfilerTabs::TimingViewID);
373   Если (MinorTab.IsValid())
375     Вызывает MinorTab->ActivateInParent(ETabActivationCause::SetDirectly)
376     Вызывает FSlateApplication::Get().SetKeyboardFocus(MinorTab->GetContent())
```

<a id="sym-977989"></a>

## UE::Insights::TimingProfiler::FTimingProfilerManager::OnSessionChanged

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/TimingProfilerManager.cpp, строка 383 · function

```
void UE::Insights::TimingProfiler::FTimingProfilerManager::OnSessionChanged()
```

AST · строки 383–406

```
385 Вызывает UE_LOGF(LogTimingProfiler, Log, "OnSessionChanged")
387 Записывает в bIsAvailable значение false
388 Если (FInsightsManager::Get()->GetSession().IsValid())
390   Вызывает AvailabilityCheck.Enable(0.0)
392 Иначе
394   Вызывает AvailabilityCheck.Disable()
397 Объявляет — TSharedPtr<STimingProfilerWindow> Wnd = GetProfilerWindow();
398 Если (Wnd)
400   Вызывает Wnd->Reset()
403 Записывает в SelectionStartTime значение 0.0
404 Записывает в SelectionEndTime значение 0.0
405 Записывает в SelectedTimerId значение InvalidTimerId
```

<a id="sym-977990"></a>

## UE::Insights::TimingProfiler::FTimingProfilerManager::ShowHideFramesTrack

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/TimingProfilerManager.cpp, строка 410 · function

```
void UE::Insights::TimingProfiler::FTimingProfilerManager::ShowHideFramesTrack(const bool bIsVisible)
```

AST · строки 410–419

```
412 Записывает в bIsFramesTrackVisible значение bIsVisible
414 Объявляет — TSharedPtr<STimingProfilerWindow> Wnd = GetProfilerWindow();
415 Если (Wnd)
417   Вызывает Wnd->ShowHideTab(FTimingProfilerTabs::FramesTrackID, bIsFramesTrackVisible)
```

<a id="sym-977991"></a>

## UE::Insights::TimingProfiler::FTimingProfilerManager::ShowHideTimingView

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/TimingProfilerManager.cpp, строка 423 · function

```
void UE::Insights::TimingProfiler::FTimingProfilerManager::ShowHideTimingView(const bool bIsVisible)
```

AST · строки 423–432

```
425 Записывает в bIsTimingViewVisible значение bIsVisible
427 Объявляет — TSharedPtr<STimingProfilerWindow> Wnd = GetProfilerWindow();
428 Если (Wnd)
430   Вызывает Wnd->ShowHideTab(FTimingProfilerTabs::TimingViewID, bIsVisible)
```

<a id="sym-977992"></a>

## UE::Insights::TimingProfiler::FTimingProfilerManager::ShowHideTimersView

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/TimingProfilerManager.cpp, строка 436 · function

```
void UE::Insights::TimingProfiler::FTimingProfilerManager::ShowHideTimersView(const bool bIsVisible)
```

AST · строки 436–450

```
438 Записывает в bIsTimersViewVisible значение bIsVisible
440 Объявляет — TSharedPtr<STimingProfilerWindow> Wnd = GetProfilerWindow();
441 Если (Wnd)
443   Вызывает Wnd->ShowHideTab(FTimingProfilerTabs::TimersID, bIsVisible)
445   Если (bIsTimersViewVisible)
447     Вызывает UpdateAggregatedTimerStats()
```

<a id="sym-977993"></a>

## UE::Insights::TimingProfiler::FTimingProfilerManager::ShowHideCallersTreeView

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/TimingProfilerManager.cpp, строка 454 · function

```
void UE::Insights::TimingProfiler::FTimingProfilerManager::ShowHideCallersTreeView(const bool bIsVisible)
```

AST · строки 454–468

```
456 Записывает в bIsCallersTreeViewVisible значение bIsVisible
458 Объявляет — TSharedPtr<STimingProfilerWindow> Wnd = GetProfilerWindow();
459 Если (Wnd)
461   Вызывает Wnd->ShowHideTab(FTimingProfilerTabs::CallersID, bIsVisible)
463   Если (bIsCallersTreeViewVisible)
465     Вызывает UpdateCallersAndCallees()
```

<a id="sym-977994"></a>

## UE::Insights::TimingProfiler::FTimingProfilerManager::ShowHideCalleesTreeView

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/TimingProfilerManager.cpp, строка 472 · function

```
void UE::Insights::TimingProfiler::FTimingProfilerManager::ShowHideCalleesTreeView(const bool bIsVisible)
```

AST · строки 472–486

```
474 Записывает в bIsCalleesTreeViewVisible значение bIsVisible
476 Объявляет — TSharedPtr<STimingProfilerWindow> Wnd = GetProfilerWindow();
477 Если (Wnd)
479   Вызывает Wnd->ShowHideTab(FTimingProfilerTabs::CalleesID, bIsVisible)
481   Если (bIsCalleesTreeViewVisible)
483     Вызывает UpdateCallersAndCallees()
```

<a id="sym-977995"></a>

## UE::Insights::TimingProfiler::FTimingProfilerManager::ShowHideStatsCountersView

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/TimingProfilerManager.cpp, строка 490 · function

```
void UE::Insights::TimingProfiler::FTimingProfilerManager::ShowHideStatsCountersView(const bool bIsVisible)
```

AST · строки 490–504

```
492 Записывает в bIsStatsCountersViewVisible значение bIsVisible
494 Объявляет — TSharedPtr<STimingProfilerWindow> Wnd = GetProfilerWindow();
495 Если (Wnd)
497   Вызывает Wnd->ShowHideTab(FTimingProfilerTabs::StatsCountersID, bIsVisible)
499   Если (bIsStatsCountersViewVisible)
501     Вызывает UpdateAggregatedCounterStats()
```

<a id="sym-977996"></a>

## UE::Insights::TimingProfiler::FTimingProfilerManager::ShowHideLogView

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/TimingProfilerManager.cpp, строка 508 · function

```
void UE::Insights::TimingProfiler::FTimingProfilerManager::ShowHideLogView(const bool bIsVisible)
```

AST · строки 508–517

```
510 Записывает в bIsLogViewVisible значение bIsVisible
512 Объявляет — TSharedPtr<STimingProfilerWindow> Wnd = GetProfilerWindow();
513 Если (Wnd)
515   Вызывает Wnd->ShowHideTab(FTimingProfilerTabs::LogViewID, bIsVisible)
```

<a id="sym-977997"></a>

## UE::Insights::TimingProfiler::FTimingProfilerManager::ShowHideModulesView

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/TimingProfilerManager.cpp, строка 521 · function

```
void UE::Insights::TimingProfiler::FTimingProfilerManager::ShowHideModulesView(const bool bIsVisible)
```

AST · строки 521–530

```
523 Записывает в bIsModulesViewVisible значение bIsVisible
525 Объявляет — TSharedPtr<STimingProfilerWindow> Wnd = GetProfilerWindow();
526 Если (Wnd)
528   Вызывает Wnd->ShowHideTab(FTimingProfilerTabs::ModulesViewID, bIsVisible)
```

<a id="sym-977998"></a>

## UE::Insights::TimingProfiler::FTimingProfilerManager::ShowHideUserAnnotationsView

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/TimingProfilerManager.cpp, строка 534 · function

```
void UE::Insights::TimingProfiler::FTimingProfilerManager::ShowHideUserAnnotationsView(const bool bIsVisible)
```

AST · строки 534–543

```
536 Записывает в bIsUserAnnotationsViewVisible значение bIsVisible
538 Объявляет — TSharedPtr<STimingProfilerWindow> Wnd = GetProfilerWindow();
539 Если (Wnd)
541   Вызывает Wnd->ShowHideTab(FTimingProfilerTabs::UserAnnotationsID, bIsVisible)
```

<a id="sym-977999"></a>

## UE::Insights::TimingProfiler::FTimingProfilerManager::SetSelectedTimeRange

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/TimingProfilerManager.cpp, строка 547 · function

```
void UE::Insights::TimingProfiler::FTimingProfilerManager::SetSelectedTimeRange(double InStartTime,double InEndTime)
```

AST · строки 547–559

```
549 Если (InStartTime != SelectionStartTime || InEndTime != SelectionEndTime)
552   Записывает в SelectionStartTime значение InStartTime
553   Записывает в SelectionEndTime значение InEndTime
555   Вызывает UpdateCallersAndCallees()
556   Вызывает UpdateAggregatedTimerStats()
557   Вызывает UpdateAggregatedCounterStats()
```

<a id="sym-978000"></a>

## UE::Insights::TimingProfiler::FTimingProfilerManager::GetTimerNode

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/TimingProfilerManager.cpp, строка 563 · function

```
FTimerNodePtr UE::Insights::TimingProfiler::FTimingProfilerManager::GetTimerNode(uint32 InTimerId) const
```

AST · строки 563–585

```
565 Объявляет — TSharedPtr<STimingProfilerWindow> Wnd = GetProfilerWindow();
566 Если (Wnd)
568   Объявляет — TSharedPtr<STimersView> TimersView = Wnd->GetTimersView();
569   Если (TimersView)
571     Объявляет — FTimerNodePtr TimerNodePtr = TimersView->GetTimerNode(InTimerId);
573     Если (TimerNodePtr == nullptr)
577       Вызывает TimersView->RebuildTree(false)
578       Записывает в TimerNodePtr значение TimersView->GetTimerNode(InTimerId)
581     Возвращает TimerNodePtr
584 Возвращает nullptr
```

