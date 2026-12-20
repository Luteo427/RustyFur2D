# Записи 980001–981000

[По модулям](README.md) · [Предыдущий том](symbols-0980.md) · [Следующий том](symbols-0982.md)

<a id="sym-980001"></a>

## UE::Insights::TimingProfiler::SStatsView::ContextMenu_ExportOps_Execute

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SStatsView.cpp, строка 2514 · function

```
void UE::Insights::TimingProfiler::SStatsView::ContextMenu_ExportOps_Execute() const
```

AST · строки 2514–2573

```
2516 Если (!Session.IsValid())
2518   Завершает вызов без значения
2521 Объявляет — FStatsNodePtr SelectedNode = GetSingleSelectedStatsNode();
2522 Если (!SelectedNode.IsValid() || SelectedNode->IsGroup())
2524   Завершает вызов без значения
2527 Объявляет — const uint32 CounterId = SelectedNode->GetCounterId();
2528 Объявляет — FString CounterName = SelectedNode->GetDisplayName().ToString();
2530 Объявляет — const FString DialogTitle = LOCTEXT("ExportOps_Title", "Export Counter Ops").ToString();
2532 Объявляет — FString DefaultFile = CounterName.Replace(TEXT("(1/frame)"), TEXT("(1 per frame)"));
2533 Вызывает DefaultFile.ReplaceCharInline(TEXT('.'), TEXT('_'))
2534 Записывает в DefaultFile значение FPaths::MakeValidFileName(DefaultFile, TCHAR('_'))
2535 Если (DefaultFile.IsEmpty() || DefaultFile[DefaultFile.Len() - 1] == TEXT(' '))
2537   Обновляет DefaultFile операцией += с TEXT('_')
2539 Записывает в DefaultFile значение TEXT("CounterOps ") + DefaultFile + TEXT(".tsv")
2541 Объявляет — FString Filename;
2542 Если (!OpenSaveTextFileDialog(DialogTitle, DefaultFile, Filename))
2544   Завершает вызов без значения
2547 Объявляет — FTimingExporter Exporter(*Session.Get());
2548 Объявляет — FTimingExporter::FExportCounterParams Params;
2550 Записывает в Params.bExportOps значение true
2555 Записывает в Params.IntervalStartTime значение -std::numeric_limits<double>::infinity()
2556 Записывает в Params.IntervalEndTime значение +std::numeric_limits<double>::infinity()
2558 Объявляет — TSharedPtr<STimingView> TimingView = GetTimingView();
2559 Если (TimingView.IsValid())
2561   Объявляет — const double SelectionStartTime = TimingView->GetSelectionStartTime();
2562   Объявляет — const double SelectionEndTime = TimingView->GetSelectionEndTime();
2563   Если (SelectionStartTime < SelectionEndTime)
2565     Записывает в Params.IntervalStartTime значение SelectionStartTime
2566     Записывает в Params.IntervalEndTime значение SelectionEndTime
2572 Вызывает Exporter.ExportCounterAsText(*Filename, CounterId, Params)
```

<a id="sym-980002"></a>

## UE::Insights::TimingProfiler::SStatsView::ContextMenu_ExportCounters_CanExecute

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SStatsView.cpp, строка 2577 · function

```
bool UE::Insights::TimingProfiler::SStatsView::ContextMenu_ExportCounters_CanExecute() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 2577–2580

```
2579 Возвращает true
```

<a id="sym-980003"></a>

## UE::Insights::TimingProfiler::SStatsView::ContextMenu_ExportCounters_Execute

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SStatsView.cpp, строка 2584 · function

```
void UE::Insights::TimingProfiler::SStatsView::ContextMenu_ExportCounters_Execute() const
```

AST · строки 2584–2602

```
2586 Если (!Session.IsValid())
2588   Завершает вызов без значения
2591 Объявляет — const FString DialogTitle = LOCTEXT("ExportCounters_Title", "Export Counters").ToString();
2592 Объявляет — const FString DefaultFile = TEXT("Counters.tsv");
2593 Объявляет — FString Filename;
2594 Если (!OpenSaveTextFileDialog(DialogTitle, DefaultFile, Filename))
2596   Завершает вызов без значения
2599 Объявляет — FTimingExporter Exporter(*Session.Get());
2600 Объявляет — FTimingExporter::FExportCountersParams Params;
2601 Вызывает Exporter.ExportCountersAsText(*Filename, Params)
```

<a id="sym-980004"></a>

## UE::Insights::TimingProfiler::SStatsView::OpenSaveTextFileDialog

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SStatsView.cpp, строка 2606 · function

```
bool UE::Insights::TimingProfiler::SStatsView::OpenSaveTextFileDialog(const FString & InDialogTitle,const FString & InDefaultFile,FString & OutFilename) const
```

AST · строки 2606–2633

```
2608 Объявляет — TArray<FString> SaveFilenames;
2609 Объявляет — bool bDialogResult = false;
2611 Объявляет — IDesktopPlatform* DesktopPlatform = FDesktopPlatformModule::Get();
2612 Если (DesktopPlatform)
2614   Объявляет — const FString DefaultPath = FPaths::ProjectSavedDir();
2615   Записывает в bDialogResult значение DesktopPlatform->SaveFileDialog( FSlateApplication::Get().FindBestParentWindowHandleForDialogs(nullptr), InDialogTitle, DefaultPath, InDefaultFile, TEXT("Comma-Separated Values (*.csv)|*.csv|Tab-Separated Values (*.tsv)|*.tsv|Text Files (*.txt)|*.txt|All Files (*.*)|*.*"), EFileDialogFlags::None, SaveFilenames )
2626 Если (!bDialogResult || SaveFilenames.Num() == 0)
2628   Возвращает false
2631 Записывает в OutFilename значение SaveFilenames[0]
2632 Возвращает true
```

<a id="sym-980005"></a>

## UE::Insights::TimingProfiler::SStatsView::OpenExportFile

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SStatsView.cpp, строка 2637 · function

```
IFileHandle * UE::Insights::TimingProfiler::SStatsView::OpenExportFile(const TCHAR * InFilename) const
```

AST · строки 2637–2651

```
2639 Объявляет — IFileHandle* ExportFileHandle = FPlatformFileManager::Get().GetPlatformFile().OpenWrite(InFilename);
2641 Если (ExportFileHandle == nullptr)
2643   Объявляет — FName LogListingName = FTimingProfilerManager::Get()->GetLogListingName();
2644   Объявляет — FMessageLog ReportMessageLog((LogListingName != NAME_None) ? LogListingName : TEXT("Other"));
2645   Вызывает ReportMessageLog.Error(LOCTEXT("FailedToOpenFile", "Export failed. Failed to open file for write."))
2646   Вызывает ReportMessageLog.Notify()
2647   Возвращает nullptr
2650 Возвращает ExportFileHandle
```

<a id="sym-980006"></a>

## UE::Insights::TimingProfiler::SStatsView::ContextMenu_GenerateNewColor_CanExecute

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SStatsView.cpp, строка 2657 · function

```
bool UE::Insights::TimingProfiler::SStatsView::ContextMenu_GenerateNewColor_CanExecute() const
```

AST · строки 2657–2660

```
2659 Возвращает TreeView->GetNumItemsSelected() > 0
```

<a id="sym-980007"></a>

## UE::Insights::TimingProfiler::SStatsView::ContextMenu_GenerateNewColor_Execute

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SStatsView.cpp, строка 2664 · function

```
void UE::Insights::TimingProfiler::SStatsView::ContextMenu_GenerateNewColor_Execute() const
```

AST · строки 2664–2675

```
2666 Объявляет — TArray<FStatsNodePtr> SelectedNodes = TreeView->GetSelectedItems();
2667 Перебор — for (const FStatsNodePtr& SelectedNode : SelectedNodes)
2669   Если (SelectedNode->Is<FStatsNode>())
2671     Объявляет — FStatsNode& StatsNode = SelectedNode->As<FStatsNode>();
2672     Вызывает SetRandomColorToNode(StatsNode)
```

<a id="sym-980008"></a>

## UE::Insights::TimingProfiler::SStatsView::SetColorToNode

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SStatsView.cpp, строка 2679 · function

```
void UE::Insights::TimingProfiler::SStatsView::SetColorToNode(FStatsNode & StatsNode,FLinearColor CustomColor) const
```

AST · строки 2679–2695

```
2681 Вызывает StatsNode.SetColor(CustomColor)
2683 Объявляет — const uint32 CounterId = StatsNode.GetCounterId();
2684 Объявляет — const FLinearColor BorderColor(CustomColor.R + 0.4f, CustomColor.G + 0.4f, CustomColor.B + 0.4f, 1.0f);
2686 Объявляет — TSharedPtr<FTimingGraphTrack> GraphTrack = GetTimingViewMainGraphTrack();
2687 Если (GraphTrack.IsValid())
2689   Объявляет — TSharedPtr<FTimingGraphSeries> CounterSeries = GraphTrack->GetStatsCounterSeries(CounterId);
2690   Если (CounterSeries.IsValid())
2692     Вызывает CounterSeries->SetColor(CustomColor, BorderColor)
```

<a id="sym-980009"></a>

## UE::Insights::TimingProfiler::SStatsView::SetRandomColorToNode

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SStatsView.cpp, строка 2699 · function

```
void UE::Insights::TimingProfiler::SStatsView::SetRandomColorToNode(FStatsNode & StatsNode) const
```

AST · строки 2699–2712

```
2701 Объявляет — uint64 Time = FPlatformTime::Cycles64();
2702 Объявляет — uint32 Hash = (Time & 0xFFFFFFFF) ^ (Time >> 32);
2703 Записывает в Hash значение ((Hash << 5) + Hash) * 0xfb23618f
2705 Объявляет — const uint8 H = Hash & 0xFF;
2706 Объявляет — const uint8 S = 128 + ((Hash >> 8) & 0x7F);
2707 Объявляет — const uint8 V = 128 + ((Hash >> 16) & 0x7F);
2708 Объявляет — FLinearColor CustomColor = FLinearColor::MakeFromHSV8(H, S, V);
2709 Записывает в CustomColor.A значение 1.0f
2711 Вызывает SetColorToNode(StatsNode, CustomColor)
```

<a id="sym-980010"></a>

## UE::Insights::TimingProfiler::SStatsView::ContextMenu_EditColor_CanExecute

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SStatsView.cpp, строка 2716 · function

```
bool UE::Insights::TimingProfiler::SStatsView::ContextMenu_EditColor_CanExecute() const
```

AST · строки 2716–2719

```
2718 Возвращает TreeView->GetNumItemsSelected() > 0
```

<a id="sym-980011"></a>

## UE::Insights::TimingProfiler::SStatsView::ContextMenu_EditColor_Execute

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SStatsView.cpp, строка 2723 · function

```
void UE::Insights::TimingProfiler::SStatsView::ContextMenu_EditColor_Execute()
```

AST · строки 2723–2751

```
2725 Записывает в EditableColorValue значение FLinearColor(0.5f, 0.5f, 0.5f, 1.0f)
2727 Объявляет — TArray<FStatsNodePtr> SelectedNodes = TreeView->GetSelectedItems();
2728 Перебор — for (const FStatsNodePtr& SelectedNode : SelectedNodes)
2730   Если (SelectedNode->Is<FStatsNode>())
2732     Объявляет — FStatsNode& StatsNode = SelectedNode->As<FStatsNode>();
2733     Записывает в EditableColorValue значение StatsNode.GetColor()
2734     Выходит из ближайшего цикла или switch — break;
2738 Объявляет — FColorPickerArgs PickerArgs;
2740 Записывает в PickerArgs.bUseAlpha значение true
2741 Записывает в PickerArgs.bOnlyRefreshOnMouseUp значение false
2742 Записывает в PickerArgs.bOnlyRefreshOnOk значение false
2743 Записывает в PickerArgs.bExpandAdvancedSection значение false
2744 Записывает в PickerArgs.OnColorCommitted значение FOnLinearColorValueChanged::CreateSP(this, &SStatsView::SetEditableColor)
2745 Записывает в PickerArgs.OnColorPickerCancelled значение FOnColorPickerCancelled::CreateSP(this, &SStatsView::ColorPickerCancelled)
2746 Записывает в PickerArgs.InitialColor значение EditableColorValue
2747 Записывает в PickerArgs.ParentWidget значение SharedThis(this)
2750 Вызывает OpenColorPicker(PickerArgs)
```

<a id="sym-980012"></a>

## UE::Insights::TimingProfiler::SStatsView::GetEditableColor

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SStatsView.cpp, строка 2755 · function

```
FLinearColor UE::Insights::TimingProfiler::SStatsView::GetEditableColor() const
```

AST · строки 2755–2758

```
2757 Возвращает EditableColorValue
```

<a id="sym-980013"></a>

## UE::Insights::TimingProfiler::SStatsView::SetEditableColor

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SStatsView.cpp, строка 2762 · function

```
void UE::Insights::TimingProfiler::SStatsView::SetEditableColor(FLinearColor NewColor)
```

AST · строки 2762–2775

```
2764 Записывает в EditableColorValue значение NewColor
2766 Объявляет — TArray<FStatsNodePtr> SelectedNodes = TreeView->GetSelectedItems();
2767 Перебор — for (const FStatsNodePtr& SelectedNode : SelectedNodes)
2769   Если (SelectedNode->Is<FStatsNode>())
2771     Объявляет — FStatsNode& StatsNode = SelectedNode->As<FStatsNode>();
2772     Вызывает SetColorToNode(StatsNode, EditableColorValue)
```

<a id="sym-980014"></a>

## UE::Insights::TimingProfiler::SStatsView::ColorPickerCancelled

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SStatsView.cpp, строка 2779 · function

```
void UE::Insights::TimingProfiler::SStatsView::ColorPickerCancelled(FLinearColor OriginalColor)
```

Передаёт управление SetEditableColor с аргументами OriginalColor. Сам вызов записан как отдельная инструкция.

AST · строки 2779–2782

```
2781 Вызывает SetEditableColor(OriginalColor)
```

<a id="sym-980015"></a>

## UE::Insights::TimingProfiler::SStatsView::GetProfilerWindow

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SStatsView.cpp, строка 2788 · function

```
TSharedPtr<STimingProfilerWindow> UE::Insights::TimingProfiler::SStatsView::GetProfilerWindow() const
```

AST · строки 2788–2791

```
2790 Возвращает FTimingProfilerManager::Get()->GetProfilerWindow()
```

<a id="sym-980016"></a>

## UE::Insights::TimingProfiler::SStatsView::GetTimingView

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SStatsView.cpp, строка 2795 · function

```
TSharedPtr<STimingView> UE::Insights::TimingProfiler::SStatsView::GetTimingView() const
```

AST · строки 2795–2799

```
2797 Объявляет — TSharedPtr<STimingProfilerWindow> ProfilerWindow = GetProfilerWindow();
2798 Возвращает ProfilerWindow.IsValid() ? ProfilerWindow->GetTimingView() : nullptr
```

<a id="sym-980017"></a>

## UE::Insights::TimingProfiler::SStatsView::OnKeyDown

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SStatsView.cpp, строка 2803 · function

```
FReply UE::Insights::TimingProfiler::SStatsView::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

AST · строки 2803–2806

```
2805 Возвращает CommandList->ProcessCommandBindings(InKeyEvent) == true ? FReply::Handled() : FReply::Unhandled()
```

<a id="sym-980018"></a>

## UE::Insights::TimingProfiler::SStatsView::SStatsView

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SStatsView.h, строка 65 · prototype

```
UE::Insights::TimingProfiler::SStatsView::SStatsView()
```

[Разбор связанной реализации](symbols-0980.md#sym-979894)

Комментарий исходника

```
Default constructor.
```

<a id="sym-980019"></a>

## UE::Insights::TimingProfiler::SStatsView::~SStatsView

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SStatsView.h, строка 68 · prototype

```
UE::Insights::TimingProfiler::SStatsView::~SStatsView()
```

[Разбор связанной реализации](symbols-0980.md#sym-979895)

Комментарий исходника

```
Virtual destructor.
```

<a id="sym-980020"></a>

## UE::Insights::TimingProfiler::SStatsView::SLATE_BEGIN_ARGS

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SStatsView.h, строка 70 · function

```
UE::Insights::TimingProfiler::SStatsView::SLATE_BEGIN_ARGS(SStatsView)
```

AST · строки 70–70

```
70 Пустое тело функции.
```

<a id="sym-980021"></a>

## UE::Insights::TimingProfiler::SStatsView::SLATE_END_ARGS

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SStatsView.h, строка 71 · prototype

```
UE::Insights::TimingProfiler::SStatsView::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-980022"></a>

## UE::Insights::TimingProfiler::SStatsView::GetTable

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SStatsView.h, строка 79 · function

```
TSharedPtr<FTable> UE::Insights::TimingProfiler::SStatsView::GetTable() const
```

AST · строки 79–79

```
79 Возвращает Table
```

<a id="sym-980023"></a>

## UE::Insights::TimingProfiler::SStatsView::Reset

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SStatsView.h, строка 81 · prototype

```
void UE::Insights::TimingProfiler::SStatsView::Reset()
```

[Разбор связанной реализации](symbols-0980.md#sym-979975)

<a id="sym-980024"></a>

## UE::Insights::TimingProfiler::SStatsView::RebuildTree

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SStatsView.h, строка 87 · prototype

```
void UE::Insights::TimingProfiler::SStatsView::RebuildTree(bool bResync)
```

[Разбор связанной реализации](symbols-0980.md#sym-979978)

Комментарий исходника

```
Rebuilds the tree (if necessary).
@param bResync - If true, it forces a resync with list of counters from Analysis, even if the list did not changed since last sync.
```

<a id="sym-980025"></a>

## UE::Insights::TimingProfiler::SStatsView::ResetStats

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SStatsView.h, строка 89 · prototype

```
void UE::Insights::TimingProfiler::SStatsView::ResetStats()
```

[Разбор связанной реализации](symbols-0980.md#sym-979983)

<a id="sym-980026"></a>

## UE::Insights::TimingProfiler::SStatsView::UpdateStats

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SStatsView.h, строка 90 · prototype

```
void UE::Insights::TimingProfiler::SStatsView::UpdateStats(double StartTime,double EndTime)
```

[Разбор связанной реализации](symbols-0980.md#sym-979984)

<a id="sym-980027"></a>

## UE::Insights::TimingProfiler::SStatsView::GetCounterNode

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SStatsView.h, строка 92 · prototype

```
FStatsNodePtr UE::Insights::TimingProfiler::SStatsView::GetCounterNode(uint32 CounterId) const
```

[Разбор связанной реализации](symbols-0980.md#sym-979986)

<a id="sym-980028"></a>

## UE::Insights::TimingProfiler::SStatsView::SelectCounterNode

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SStatsView.h, строка 93 · prototype

```
void UE::Insights::TimingProfiler::SStatsView::SelectCounterNode(uint32 CounterId)
```

[Разбор связанной реализации](symbols-0980.md#sym-979987)

<a id="sym-980029"></a>

## UE::Insights::TimingProfiler::SStatsView::OnKeyDown

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SStatsView.h, строка 95 · prototype

```
FReply UE::Insights::TimingProfiler::SStatsView::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

[Разбор связанной реализации](symbols-0981.md#sym-980017)

<a id="sym-980030"></a>

## UE::Insights::TimingProfiler::SStatsView::InitCommandList

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SStatsView.h, строка 98 · prototype

```
void UE::Insights::TimingProfiler::SStatsView::InitCommandList()
```

[Разбор связанной реализации](symbols-0980.md#sym-979896)

<a id="sym-980031"></a>

## UE::Insights::TimingProfiler::SStatsView::UpdateTree

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SStatsView.h, строка 100 · prototype

```
void UE::Insights::TimingProfiler::SStatsView::UpdateTree()
```

[Разбор связанной реализации](symbols-0980.md#sym-979909)

<a id="sym-980032"></a>

## UE::Insights::TimingProfiler::SStatsView::UpdateNode

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SStatsView.h, строка 102 · prototype

```
void UE::Insights::TimingProfiler::SStatsView::UpdateNode(FStatsNodePtr NodePtr)
```

[Разбор связанной реализации](symbols-0980.md#sym-979982)

<a id="sym-980033"></a>

## UE::Insights::TimingProfiler::SStatsView::FinishAggregation

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SStatsView.h, строка 104 · prototype

```
void UE::Insights::TimingProfiler::SStatsView::FinishAggregation()
```

[Разбор связанной реализации](symbols-0980.md#sym-979985)

<a id="sym-980034"></a>

## UE::Insights::TimingProfiler::SStatsView::InsightsManager_OnSessionChanged

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SStatsView.h, строка 107 · prototype

```
void UE::Insights::TimingProfiler::SStatsView::InsightsManager_OnSessionChanged()
```

[Разбор связанной реализации](symbols-0980.md#sym-979907)

Комментарий исходника

```
Called when the session has changed.
```

<a id="sym-980035"></a>

## UE::Insights::TimingProfiler::SStatsView::InsightsManager_OnSessionAnalysisCompleted

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SStatsView.h, строка 110 · prototype

```
void UE::Insights::TimingProfiler::SStatsView::InsightsManager_OnSessionAnalysisCompleted()
```

[Разбор связанной реализации](symbols-0980.md#sym-979908)

Комментарий исходника

```
Called when the analysis was completed.
```

<a id="sym-980036"></a>

## UE::Insights::TimingProfiler::SStatsView::HandleItemToStringArray

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SStatsView.h, строка 119 · prototype

```
void UE::Insights::TimingProfiler::SStatsView::HandleItemToStringArray(const FStatsNodePtr & GroupOrStatNodePtr,TArray<FString> & OutSearchStrings) const
```

[Разбор связанной реализации](symbols-0980.md#sym-979911)

Комментарий исходника

```
Populates OutSearchStrings with the strings that should be used in searching.

@param GroupOrStatNodePtr - the group and stat node to get a text description from.
@param OutSearchStrings   - an array of strings to use in searching.
```

<a id="sym-980037"></a>

## UE::Insights::TimingProfiler::SStatsView::TreeView_GetMenuContent

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SStatsView.h, строка 124 · prototype

```
TSharedPtr<SWidget> UE::Insights::TimingProfiler::SStatsView::TreeView_GetMenuContent()
```

Реализация для этой записи пока не установлена.

<a id="sym-980038"></a>

## UE::Insights::TimingProfiler::SStatsView::TreeView_BuildSortByMenu

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SStatsView.h, строка 125 · prototype

```
void UE::Insights::TimingProfiler::SStatsView::TreeView_BuildSortByMenu(FMenuBuilder & MenuBuilder)
```

[Разбор связанной реализации](symbols-0980.md#sym-979902)

<a id="sym-980039"></a>

## UE::Insights::TimingProfiler::SStatsView::TreeView_BuildViewColumnMenu

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SStatsView.h, строка 126 · prototype

```
void UE::Insights::TimingProfiler::SStatsView::TreeView_BuildViewColumnMenu(FMenuBuilder & MenuBuilder)
```

[Разбор связанной реализации](symbols-0980.md#sym-979903)

<a id="sym-980040"></a>

## UE::Insights::TimingProfiler::SStatsView::ContextMenu_CopySelectedToClipboard_CanExecute

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SStatsView.h, строка 131 · prototype

```
bool UE::Insights::TimingProfiler::SStatsView::ContextMenu_CopySelectedToClipboard_CanExecute() const
```

[Разбор связанной реализации](symbols-0980.md#sym-979992)

<a id="sym-980041"></a>

## UE::Insights::TimingProfiler::SStatsView::ContextMenu_CopySelectedToClipboard_Execute

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SStatsView.h, строка 132 · prototype

```
void UE::Insights::TimingProfiler::SStatsView::ContextMenu_CopySelectedToClipboard_Execute()
```

[Разбор связанной реализации](symbols-0980.md#sym-979993)

<a id="sym-980042"></a>

## UE::Insights::TimingProfiler::SStatsView::ContextMenu_CopySelectedNameToClipboard_CanExecute

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SStatsView.h, строка 134 · prototype

```
bool UE::Insights::TimingProfiler::SStatsView::ContextMenu_CopySelectedNameToClipboard_CanExecute() const
```

[Разбор связанной реализации](symbols-0980.md#sym-979994)

<a id="sym-980043"></a>

## UE::Insights::TimingProfiler::SStatsView::ContextMenu_CopySelectedNameToClipboard_Execute

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SStatsView.h, строка 135 · prototype

```
void UE::Insights::TimingProfiler::SStatsView::ContextMenu_CopySelectedNameToClipboard_Execute()
```

[Разбор связанной реализации](symbols-0980.md#sym-979995)

<a id="sym-980044"></a>

## UE::Insights::TimingProfiler::SStatsView::ContextMenu_Export_CanExecute

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SStatsView.h, строка 140 · prototype

```
bool UE::Insights::TimingProfiler::SStatsView::ContextMenu_Export_CanExecute() const
```

[Разбор связанной реализации](symbols-0980.md#sym-979996)

<a id="sym-980045"></a>

## UE::Insights::TimingProfiler::SStatsView::ContextMenu_Export_Execute

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SStatsView.h, строка 141 · prototype

```
void UE::Insights::TimingProfiler::SStatsView::ContextMenu_Export_Execute()
```

[Разбор связанной реализации](symbols-0980.md#sym-979997)

<a id="sym-980046"></a>

## UE::Insights::TimingProfiler::SStatsView::ContextMenu_ExportValues_CanExecute

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SStatsView.h, строка 143 · prototype

```
bool UE::Insights::TimingProfiler::SStatsView::ContextMenu_ExportValues_CanExecute() const
```

[Разбор связанной реализации](symbols-0980.md#sym-979998)

<a id="sym-980047"></a>

## UE::Insights::TimingProfiler::SStatsView::ContextMenu_ExportValues_Execute

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SStatsView.h, строка 144 · prototype

```
void UE::Insights::TimingProfiler::SStatsView::ContextMenu_ExportValues_Execute() const
```

[Разбор связанной реализации](symbols-0980.md#sym-979999)

<a id="sym-980048"></a>

## UE::Insights::TimingProfiler::SStatsView::ContextMenu_ExportOps_CanExecute

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SStatsView.h, строка 146 · prototype

```
bool UE::Insights::TimingProfiler::SStatsView::ContextMenu_ExportOps_CanExecute() const
```

[Разбор связанной реализации](symbols-0980.md#sym-980000)

<a id="sym-980049"></a>

## UE::Insights::TimingProfiler::SStatsView::ContextMenu_ExportOps_Execute

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SStatsView.h, строка 147 · prototype

```
void UE::Insights::TimingProfiler::SStatsView::ContextMenu_ExportOps_Execute() const
```

[Разбор связанной реализации](symbols-0981.md#sym-980001)

<a id="sym-980050"></a>

## UE::Insights::TimingProfiler::SStatsView::ContextMenu_ExportCounters_CanExecute

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SStatsView.h, строка 149 · prototype

```
bool UE::Insights::TimingProfiler::SStatsView::ContextMenu_ExportCounters_CanExecute() const
```

[Разбор связанной реализации](symbols-0981.md#sym-980002)

<a id="sym-980051"></a>

## UE::Insights::TimingProfiler::SStatsView::ContextMenu_ExportCounters_Execute

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SStatsView.h, строка 150 · prototype

```
void UE::Insights::TimingProfiler::SStatsView::ContextMenu_ExportCounters_Execute() const
```

[Разбор связанной реализации](symbols-0981.md#sym-980003)

<a id="sym-980052"></a>

## UE::Insights::TimingProfiler::SStatsView::OpenSaveTextFileDialog

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SStatsView.h, строка 152 · prototype

```
bool UE::Insights::TimingProfiler::SStatsView::OpenSaveTextFileDialog(const FString & InDialogTitle,const FString & InDefaultFile,FString & OutFilename) const
```

[Разбор связанной реализации](symbols-0981.md#sym-980004)

<a id="sym-980053"></a>

## UE::Insights::TimingProfiler::SStatsView::OpenExportFile

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SStatsView.h, строка 153 · prototype

```
class:IFileHandle * UE::Insights::TimingProfiler::SStatsView::OpenExportFile(const TCHAR * InFilename) const
```

[Разбор связанной реализации](symbols-0981.md#sym-980005)

<a id="sym-980054"></a>

## UE::Insights::TimingProfiler::SStatsView::ContextMenu_GenerateNewColor_CanExecute

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SStatsView.h, строка 158 · prototype

```
bool UE::Insights::TimingProfiler::SStatsView::ContextMenu_GenerateNewColor_CanExecute() const
```

[Разбор связанной реализации](symbols-0981.md#sym-980006)

<a id="sym-980055"></a>

## UE::Insights::TimingProfiler::SStatsView::ContextMenu_GenerateNewColor_Execute

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SStatsView.h, строка 159 · prototype

```
void UE::Insights::TimingProfiler::SStatsView::ContextMenu_GenerateNewColor_Execute() const
```

[Разбор связанной реализации](symbols-0981.md#sym-980007)

<a id="sym-980056"></a>

## UE::Insights::TimingProfiler::SStatsView::ContextMenu_EditColor_CanExecute

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SStatsView.h, строка 161 · prototype

```
bool UE::Insights::TimingProfiler::SStatsView::ContextMenu_EditColor_CanExecute() const
```

[Разбор связанной реализации](symbols-0981.md#sym-980010)

<a id="sym-980057"></a>

## UE::Insights::TimingProfiler::SStatsView::ContextMenu_EditColor_Execute

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SStatsView.h, строка 162 · prototype

```
void UE::Insights::TimingProfiler::SStatsView::ContextMenu_EditColor_Execute()
```

[Разбор связанной реализации](symbols-0981.md#sym-980011)

<a id="sym-980058"></a>

## UE::Insights::TimingProfiler::SStatsView::SetColorToNode

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SStatsView.h, строка 164 · prototype

```
void UE::Insights::TimingProfiler::SStatsView::SetColorToNode(FStatsNode & StatsNode,FLinearColor CustomColor) const
```

[Разбор связанной реализации](symbols-0981.md#sym-980008)

<a id="sym-980059"></a>

## UE::Insights::TimingProfiler::SStatsView::SetRandomColorToNode

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SStatsView.h, строка 165 · prototype

```
void UE::Insights::TimingProfiler::SStatsView::SetRandomColorToNode(FStatsNode & StatsNode) const
```

[Разбор связанной реализации](symbols-0981.md#sym-980009)

<a id="sym-980060"></a>

## UE::Insights::TimingProfiler::SStatsView::GetEditableColor

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SStatsView.h, строка 167 · prototype

```
FLinearColor UE::Insights::TimingProfiler::SStatsView::GetEditableColor() const
```

[Разбор связанной реализации](symbols-0981.md#sym-980012)

<a id="sym-980061"></a>

## UE::Insights::TimingProfiler::SStatsView::SetEditableColor

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SStatsView.h, строка 168 · prototype

```
void UE::Insights::TimingProfiler::SStatsView::SetEditableColor(FLinearColor NewColor)
```

[Разбор связанной реализации](symbols-0981.md#sym-980013)

<a id="sym-980062"></a>

## UE::Insights::TimingProfiler::SStatsView::ColorPickerCancelled

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SStatsView.h, строка 169 · prototype

```
void UE::Insights::TimingProfiler::SStatsView::ColorPickerCancelled(FLinearColor OriginalColor)
```

[Разбор связанной реализации](symbols-0981.md#sym-980014)

<a id="sym-980063"></a>

## UE::Insights::TimingProfiler::SStatsView::InitializeAndShowHeaderColumns

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SStatsView.h, строка 174 · prototype

```
void UE::Insights::TimingProfiler::SStatsView::InitializeAndShowHeaderColumns()
```

[Разбор связанной реализации](symbols-0980.md#sym-979904)

<a id="sym-980064"></a>

## UE::Insights::TimingProfiler::SStatsView::GetColumnHeaderText

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SStatsView.h, строка 176 · prototype

```
FText UE::Insights::TimingProfiler::SStatsView::GetColumnHeaderText(const FName ColumnId) const
```

[Разбор связанной реализации](symbols-0980.md#sym-979905)

<a id="sym-980065"></a>

## UE::Insights::TimingProfiler::SStatsView::TreeViewHeaderRow_GenerateColumnMenu

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SStatsView.h, строка 178 · prototype

```
TSharedRef<SWidget> UE::Insights::TimingProfiler::SStatsView::TreeViewHeaderRow_GenerateColumnMenu(const FTableColumn & Column)
```

[Разбор связанной реализации](symbols-0980.md#sym-979906)

<a id="sym-980066"></a>

## UE::Insights::TimingProfiler::SStatsView::TreeView_Refresh

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SStatsView.h, строка 183 · prototype

```
void UE::Insights::TimingProfiler::SStatsView::TreeView_Refresh()
```

[Разбор связанной реализации](symbols-0980.md#sym-979920)

<a id="sym-980067"></a>

## UE::Insights::TimingProfiler::SStatsView::TreeView_OnGetChildren

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SStatsView.h, строка 190 · prototype

```
void UE::Insights::TimingProfiler::SStatsView::TreeView_OnGetChildren(FStatsNodePtr InParent,TArray<FStatsNodePtr> & OutChildren)
```

[Разбор связанной реализации](symbols-0980.md#sym-979923)

Комментарий исходника

```
Called by STreeView to retrieves the children for the specified parent item.
@param InParent    - The parent node to retrieve the children from.
@param OutChildren - List of children for the parent node.
```

<a id="sym-980068"></a>

## UE::Insights::TimingProfiler::SStatsView::TreeView_OnSelectionChanged

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SStatsView.h, строка 193 · prototype

```
void UE::Insights::TimingProfiler::SStatsView::TreeView_OnSelectionChanged(FStatsNodePtr SelectedItem,ESelectInfo::Type SelectInfo)
```

[Разбор связанной реализации](symbols-0980.md#sym-979921)

Комментарий исходника

```
Called by STreeView when selection has changed.
```

<a id="sym-980069"></a>

## UE::Insights::TimingProfiler::SStatsView::GetSingleSelectedStatsNode

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SStatsView.h, строка 195 · prototype

```
FStatsNodePtr UE::Insights::TimingProfiler::SStatsView::GetSingleSelectedStatsNode() const
```

[Разбор связанной реализации](symbols-0980.md#sym-979922)

<a id="sym-980070"></a>

## UE::Insights::TimingProfiler::SStatsView::TreeView_OnMouseButtonDoubleClick

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SStatsView.h, строка 198 · prototype

```
void UE::Insights::TimingProfiler::SStatsView::TreeView_OnMouseButtonDoubleClick(FStatsNodePtr TreeNode)
```

[Разбор связанной реализации](symbols-0980.md#sym-979924)

Комментарий исходника

```
Called by STreeView when a tree item is double clicked.
```

<a id="sym-980071"></a>

## UE::Insights::TimingProfiler::SStatsView::TreeView_OnGenerateRow

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SStatsView.h, строка 204 · prototype

```
TSharedRef<ITableRow> UE::Insights::TimingProfiler::SStatsView::TreeView_OnGenerateRow(FStatsNodePtr TreeNode,const TSharedRef<STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-0980.md#sym-979925)

Комментарий исходника

```
Called by STreeView to generate a table row for the specified item.
```

<a id="sym-980072"></a>

## UE::Insights::TimingProfiler::SStatsView::TableRow_ShouldBeEnabled

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SStatsView.h, строка 206 · prototype

```
bool UE::Insights::TimingProfiler::SStatsView::TableRow_ShouldBeEnabled(FStatsNodePtr NodePtr) const
```

[Разбор связанной реализации](symbols-0980.md#sym-979926)

<a id="sym-980073"></a>

## UE::Insights::TimingProfiler::SStatsView::TableRow_SetHoveredCell

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SStatsView.h, строка 208 · prototype

```
void UE::Insights::TimingProfiler::SStatsView::TableRow_SetHoveredCell(TSharedPtr<FTable> TablePtr,TSharedPtr<FTableColumn> ColumnPtr,FStatsNodePtr NodePtr)
```

[Разбор связанной реализации](symbols-0980.md#sym-979927)

<a id="sym-980074"></a>

## UE::Insights::TimingProfiler::SStatsView::TableRow_GetColumnOutlineHAlignment

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SStatsView.h, строка 209 · prototype

```
EHorizontalAlignment UE::Insights::TimingProfiler::SStatsView::TableRow_GetColumnOutlineHAlignment(const FName ColumnId) const
```

[Разбор связанной реализации](symbols-0980.md#sym-979928)

<a id="sym-980075"></a>

## UE::Insights::TimingProfiler::SStatsView::TableRow_GetHighlightText

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SStatsView.h, строка 211 · prototype

```
FText UE::Insights::TimingProfiler::SStatsView::TableRow_GetHighlightText() const
```

[Разбор связанной реализации](symbols-0980.md#sym-979929)

<a id="sym-980076"></a>

## UE::Insights::TimingProfiler::SStatsView::ApplyFiltering

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SStatsView.h, строка 217 · prototype

```
void UE::Insights::TimingProfiler::SStatsView::ApplyFiltering()
```

[Разбор связанной реализации](symbols-0980.md#sym-979910)

Комментарий исходника

```
Populates the group and stat tree with items based on the current data.
```

<a id="sym-980077"></a>

## UE::Insights::TimingProfiler::SStatsView::FilterOutZeroCountStats_OnCheckStateChanged

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SStatsView.h, строка 219 · prototype

```
void UE::Insights::TimingProfiler::SStatsView::FilterOutZeroCountStats_OnCheckStateChanged(ECheckBoxState NewRadioState)
```

[Разбор связанной реализации](symbols-0980.md#sym-979914)

<a id="sym-980078"></a>

## UE::Insights::TimingProfiler::SStatsView::FilterOutZeroCountStats_IsChecked

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SStatsView.h, строка 220 · prototype

```
ECheckBoxState UE::Insights::TimingProfiler::SStatsView::FilterOutZeroCountStats_IsChecked() const
```

[Разбор связанной реализации](symbols-0980.md#sym-979915)

<a id="sym-980079"></a>

## UE::Insights::TimingProfiler::SStatsView::GetToggleButtonForNodeType

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SStatsView.h, строка 222 · prototype

```
TSharedRef<SWidget> UE::Insights::TimingProfiler::SStatsView::GetToggleButtonForNodeType(const EStatsNodeType InNodeType)
```

[Разбор связанной реализации](symbols-0980.md#sym-979912)

<a id="sym-980080"></a>

## UE::Insights::TimingProfiler::SStatsView::FilterByStatsType_OnCheckStateChanged

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SStatsView.h, строка 223 · prototype

```
void UE::Insights::TimingProfiler::SStatsView::FilterByStatsType_OnCheckStateChanged(ECheckBoxState NewRadioState,const EStatsNodeType InNodeType)
```

[Разбор связанной реализации](symbols-0980.md#sym-979916)

<a id="sym-980081"></a>

## UE::Insights::TimingProfiler::SStatsView::FilterByStatsType_IsChecked

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SStatsView.h, строка 224 · prototype

```
ECheckBoxState UE::Insights::TimingProfiler::SStatsView::FilterByStatsType_IsChecked(const EStatsNodeType InNodeType) const
```

[Разбор связанной реализации](symbols-0980.md#sym-979917)

<a id="sym-980082"></a>

## UE::Insights::TimingProfiler::SStatsView::GetToggleButtonForDataType

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SStatsView.h, строка 226 · prototype

```
TSharedRef<SWidget> UE::Insights::TimingProfiler::SStatsView::GetToggleButtonForDataType(const EStatsNodeDataType InDataType)
```

[Разбор связанной реализации](symbols-0980.md#sym-979913)

<a id="sym-980083"></a>

## UE::Insights::TimingProfiler::SStatsView::FilterByStatsDataType_OnCheckStateChanged

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SStatsView.h, строка 227 · prototype

```
void UE::Insights::TimingProfiler::SStatsView::FilterByStatsDataType_OnCheckStateChanged(ECheckBoxState NewRadioState,const EStatsNodeDataType InDataType)
```

[Разбор связанной реализации](symbols-0980.md#sym-979918)

<a id="sym-980084"></a>

## UE::Insights::TimingProfiler::SStatsView::FilterByStatsDataType_IsChecked

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SStatsView.h, строка 228 · prototype

```
ECheckBoxState UE::Insights::TimingProfiler::SStatsView::FilterByStatsDataType_IsChecked(const EStatsNodeDataType InDataType) const
```

[Разбор связанной реализации](symbols-0980.md#sym-979919)

<a id="sym-980085"></a>

## UE::Insights::TimingProfiler::SStatsView::SearchBox_IsEnabled

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SStatsView.h, строка 230 · prototype

```
bool UE::Insights::TimingProfiler::SStatsView::SearchBox_IsEnabled() const
```

[Разбор связанной реализации](symbols-0980.md#sym-979931)

<a id="sym-980086"></a>

## UE::Insights::TimingProfiler::SStatsView::SearchBox_OnTextChanged

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SStatsView.h, строка 231 · prototype

```
void UE::Insights::TimingProfiler::SStatsView::SearchBox_OnTextChanged(const FText & InFilterText)
```

[Разбор связанной реализации](symbols-0980.md#sym-979930)

<a id="sym-980087"></a>

## UE::Insights::TimingProfiler::SStatsView::CreateGroups

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SStatsView.h, строка 236 · prototype

```
void UE::Insights::TimingProfiler::SStatsView::CreateGroups()
```

[Разбор связанной реализации](symbols-0980.md#sym-979932)

<a id="sym-980088"></a>

## UE::Insights::TimingProfiler::SStatsView::CreateGroupByOptionsSources

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SStatsView.h, строка 237 · prototype

```
void UE::Insights::TimingProfiler::SStatsView::CreateGroupByOptionsSources()
```

[Разбор связанной реализации](symbols-0980.md#sym-979938)

<a id="sym-980089"></a>

## UE::Insights::TimingProfiler::SStatsView::GroupBy_OnSelectionChanged

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SStatsView.h, строка 239 · prototype

```
void UE::Insights::TimingProfiler::SStatsView::GroupBy_OnSelectionChanged(TSharedPtr<EStatsGroupingMode> NewGroupingMode,ESelectInfo::Type SelectInfo)
```

[Разбор связанной реализации](symbols-0980.md#sym-979940)

<a id="sym-980090"></a>

## UE::Insights::TimingProfiler::SStatsView::GroupBy_OnGenerateWidget

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SStatsView.h, строка 241 · prototype

```
TSharedRef<SWidget> UE::Insights::TimingProfiler::SStatsView::GroupBy_OnGenerateWidget(TSharedPtr<EStatsGroupingMode> InGroupingMode) const
```

[Разбор связанной реализации](symbols-0980.md#sym-979941)

<a id="sym-980091"></a>

## UE::Insights::TimingProfiler::SStatsView::GroupBy_GetSelectedText

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SStatsView.h, строка 243 · prototype

```
FText UE::Insights::TimingProfiler::SStatsView::GroupBy_GetSelectedText() const
```

[Разбор связанной реализации](symbols-0980.md#sym-979942)

<a id="sym-980092"></a>

## UE::Insights::TimingProfiler::SStatsView::GroupBy_GetSelectedTooltipText

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SStatsView.h, строка 245 · prototype

```
FText UE::Insights::TimingProfiler::SStatsView::GroupBy_GetSelectedTooltipText() const
```

[Разбор связанной реализации](symbols-0980.md#sym-979943)

<a id="sym-980093"></a>

## UE::Insights::TimingProfiler::SStatsView::GetDefaultColumnBeingSorted

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SStatsView.h, строка 250 · prototype

```
const FName UE::Insights::TimingProfiler::SStatsView::GetDefaultColumnBeingSorted()
```

[Разбор связанной реализации](symbols-0980.md#sym-979944)

<a id="sym-980094"></a>

## UE::Insights::TimingProfiler::SStatsView::GetDefaultColumnSortMode

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SStatsView.h, строка 251 · prototype

```
const EColumnSortMode::Type UE::Insights::TimingProfiler::SStatsView::GetDefaultColumnSortMode()
```

[Разбор связанной реализации](symbols-0980.md#sym-979945)

<a id="sym-980095"></a>

## UE::Insights::TimingProfiler::SStatsView::CreateSortings

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SStatsView.h, строка 253 · prototype

```
void UE::Insights::TimingProfiler::SStatsView::CreateSortings()
```

[Разбор связанной реализации](symbols-0980.md#sym-979946)

<a id="sym-980096"></a>

## UE::Insights::TimingProfiler::SStatsView::UpdateCurrentSortingByColumn

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SStatsView.h, строка 255 · prototype

```
void UE::Insights::TimingProfiler::SStatsView::UpdateCurrentSortingByColumn()
```

[Разбор связанной реализации](symbols-0980.md#sym-979947)

<a id="sym-980097"></a>

## UE::Insights::TimingProfiler::SStatsView::SortTreeNodes

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SStatsView.h, строка 256 · prototype

```
void UE::Insights::TimingProfiler::SStatsView::SortTreeNodes()
```

[Разбор связанной реализации](symbols-0980.md#sym-979948)

<a id="sym-980098"></a>

## UE::Insights::TimingProfiler::SStatsView::SortTreeNodesRec

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SStatsView.h, строка 257 · prototype

```
void UE::Insights::TimingProfiler::SStatsView::SortTreeNodesRec(FStatsNode & Node,const ITableCellValueSorter & Sorter)
```

[Разбор связанной реализации](symbols-0980.md#sym-979949)

<a id="sym-980099"></a>

## UE::Insights::TimingProfiler::SStatsView::GetSortModeForColumn

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SStatsView.h, строка 259 · prototype

```
EColumnSortMode::Type UE::Insights::TimingProfiler::SStatsView::GetSortModeForColumn(const FName ColumnId) const
```

[Разбор связанной реализации](symbols-0980.md#sym-979950)

<a id="sym-980100"></a>

## UE::Insights::TimingProfiler::SStatsView::SetSortModeForColumn

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SStatsView.h, строка 260 · prototype

```
void UE::Insights::TimingProfiler::SStatsView::SetSortModeForColumn(const FName & ColumnId,EColumnSortMode::Type SortMode)
```

[Разбор связанной реализации](symbols-0980.md#sym-979951)

<a id="sym-980101"></a>

## UE::Insights::TimingProfiler::SStatsView::OnSortModeChanged

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SStatsView.h, строка 261 · prototype

```
void UE::Insights::TimingProfiler::SStatsView::OnSortModeChanged(const EColumnSortPriority::Type SortPriority,const FName & ColumnId,const EColumnSortMode::Type SortMode)
```

[Разбор связанной реализации](symbols-0980.md#sym-979952)

<a id="sym-980102"></a>

## UE::Insights::TimingProfiler::SStatsView::HeaderMenu_SortMode_IsChecked

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SStatsView.h, строка 267 · prototype

```
bool UE::Insights::TimingProfiler::SStatsView::HeaderMenu_SortMode_IsChecked(const FName ColumnId,const EColumnSortMode::Type InSortMode)
```

[Разбор связанной реализации](symbols-0980.md#sym-979953)

Комментарий исходника

```
SortMode (HeaderMenu)
```

<a id="sym-980103"></a>

## UE::Insights::TimingProfiler::SStatsView::HeaderMenu_SortMode_CanExecute

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SStatsView.h, строка 268 · prototype

```
bool UE::Insights::TimingProfiler::SStatsView::HeaderMenu_SortMode_CanExecute(const FName ColumnId,const EColumnSortMode::Type InSortMode) const
```

[Разбор связанной реализации](symbols-0980.md#sym-979954)

<a id="sym-980104"></a>

## UE::Insights::TimingProfiler::SStatsView::HeaderMenu_SortMode_Execute

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SStatsView.h, строка 269 · prototype

```
void UE::Insights::TimingProfiler::SStatsView::HeaderMenu_SortMode_Execute(const FName ColumnId,const EColumnSortMode::Type InSortMode)
```

[Разбор связанной реализации](symbols-0980.md#sym-979955)

<a id="sym-980105"></a>

## UE::Insights::TimingProfiler::SStatsView::ContextMenu_SortMode_IsChecked

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SStatsView.h, строка 272 · prototype

```
bool UE::Insights::TimingProfiler::SStatsView::ContextMenu_SortMode_IsChecked(const EColumnSortMode::Type InSortMode)
```

[Разбор связанной реализации](symbols-0980.md#sym-979956)

Комментарий исходника

```
SortMode (ContextMenu)
```

<a id="sym-980106"></a>

## UE::Insights::TimingProfiler::SStatsView::ContextMenu_SortMode_CanExecute

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SStatsView.h, строка 273 · prototype

```
bool UE::Insights::TimingProfiler::SStatsView::ContextMenu_SortMode_CanExecute(const EColumnSortMode::Type InSortMode) const
```

[Разбор связанной реализации](symbols-0980.md#sym-979957)

<a id="sym-980107"></a>

## UE::Insights::TimingProfiler::SStatsView::ContextMenu_SortMode_Execute

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SStatsView.h, строка 274 · prototype

```
void UE::Insights::TimingProfiler::SStatsView::ContextMenu_SortMode_Execute(const EColumnSortMode::Type InSortMode)
```

[Разбор связанной реализации](symbols-0980.md#sym-979958)

<a id="sym-980108"></a>

## UE::Insights::TimingProfiler::SStatsView::ContextMenu_SortByColumn_IsChecked

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SStatsView.h, строка 277 · prototype

```
bool UE::Insights::TimingProfiler::SStatsView::ContextMenu_SortByColumn_IsChecked(const FName ColumnId)
```

[Разбор связанной реализации](symbols-0980.md#sym-979959)

Комментарий исходника

```
SortByColumn (ContextMenu)
```

<a id="sym-980109"></a>

## UE::Insights::TimingProfiler::SStatsView::ContextMenu_SortByColumn_CanExecute

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SStatsView.h, строка 278 · prototype

```
bool UE::Insights::TimingProfiler::SStatsView::ContextMenu_SortByColumn_CanExecute(const FName ColumnId) const
```

[Разбор связанной реализации](symbols-0980.md#sym-979960)

<a id="sym-980110"></a>

## UE::Insights::TimingProfiler::SStatsView::ContextMenu_SortByColumn_Execute

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SStatsView.h, строка 279 · prototype

```
void UE::Insights::TimingProfiler::SStatsView::ContextMenu_SortByColumn_Execute(const FName ColumnId)
```

[Разбор связанной реализации](symbols-0980.md#sym-979961)

<a id="sym-980111"></a>

## UE::Insights::TimingProfiler::SStatsView::CanShowColumn

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SStatsView.h, строка 285 · prototype

```
bool UE::Insights::TimingProfiler::SStatsView::CanShowColumn(const FName ColumnId) const
```

[Разбор связанной реализации](symbols-0980.md#sym-979962)

Комментарий исходника

```
ShowColumn
```

<a id="sym-980112"></a>

## UE::Insights::TimingProfiler::SStatsView::ShowColumn

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SStatsView.h, строка 286 · prototype

```
void UE::Insights::TimingProfiler::SStatsView::ShowColumn(const FName ColumnId)
```

[Разбор связанной реализации](symbols-0980.md#sym-979963)

<a id="sym-980113"></a>

## UE::Insights::TimingProfiler::SStatsView::CanHideColumn

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SStatsView.h, строка 289 · prototype

```
bool UE::Insights::TimingProfiler::SStatsView::CanHideColumn(const FName ColumnId) const
```

[Разбор связанной реализации](symbols-0980.md#sym-979964)

Комментарий исходника

```
HideColumn
```

<a id="sym-980114"></a>

## UE::Insights::TimingProfiler::SStatsView::HideColumn

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SStatsView.h, строка 290 · prototype

```
void UE::Insights::TimingProfiler::SStatsView::HideColumn(const FName ColumnId)
```

[Разбор связанной реализации](symbols-0980.md#sym-979965)

<a id="sym-980115"></a>

## UE::Insights::TimingProfiler::SStatsView::IsColumnVisible

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SStatsView.h, строка 293 · prototype

```
bool UE::Insights::TimingProfiler::SStatsView::IsColumnVisible(const FName ColumnId) const
```

[Разбор связанной реализации](symbols-0980.md#sym-979966)

Комментарий исходника

```
ToggleColumnVisibility
```

<a id="sym-980116"></a>

## UE::Insights::TimingProfiler::SStatsView::CanToggleColumnVisibility

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SStatsView.h, строка 294 · prototype

```
bool UE::Insights::TimingProfiler::SStatsView::CanToggleColumnVisibility(const FName ColumnId) const
```

[Разбор связанной реализации](symbols-0980.md#sym-979967)

<a id="sym-980117"></a>

## UE::Insights::TimingProfiler::SStatsView::ToggleColumnVisibility

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SStatsView.h, строка 295 · prototype

```
void UE::Insights::TimingProfiler::SStatsView::ToggleColumnVisibility(const FName ColumnId)
```

[Разбор связанной реализации](symbols-0980.md#sym-979968)

<a id="sym-980118"></a>

## UE::Insights::TimingProfiler::SStatsView::ContextMenu_ShowAllColumns_CanExecute

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SStatsView.h, строка 298 · prototype

```
bool UE::Insights::TimingProfiler::SStatsView::ContextMenu_ShowAllColumns_CanExecute() const
```

[Разбор связанной реализации](symbols-0980.md#sym-979969)

Комментарий исходника

```
ShowAllColumns (ContextMenu)
```

<a id="sym-980119"></a>

## UE::Insights::TimingProfiler::SStatsView::ContextMenu_ShowAllColumns_Execute

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SStatsView.h, строка 299 · prototype

```
void UE::Insights::TimingProfiler::SStatsView::ContextMenu_ShowAllColumns_Execute()
```

[Разбор связанной реализации](symbols-0980.md#sym-979970)

<a id="sym-980120"></a>

## UE::Insights::TimingProfiler::SStatsView::ContextMenu_ShowMinMaxMedColumns_CanExecute

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SStatsView.h, строка 302 · prototype

```
bool UE::Insights::TimingProfiler::SStatsView::ContextMenu_ShowMinMaxMedColumns_CanExecute() const
```

[Разбор связанной реализации](symbols-0980.md#sym-979971)

Комментарий исходника

```
MinMaxMedColumns (ContextMenu)
```

<a id="sym-980121"></a>

## UE::Insights::TimingProfiler::SStatsView::ContextMenu_ShowMinMaxMedColumns_Execute

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SStatsView.h, строка 303 · prototype

```
void UE::Insights::TimingProfiler::SStatsView::ContextMenu_ShowMinMaxMedColumns_Execute()
```

[Разбор связанной реализации](symbols-0980.md#sym-979972)

<a id="sym-980122"></a>

## UE::Insights::TimingProfiler::SStatsView::ContextMenu_ResetColumns_CanExecute

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SStatsView.h, строка 306 · prototype

```
bool UE::Insights::TimingProfiler::SStatsView::ContextMenu_ResetColumns_CanExecute() const
```

[Разбор связанной реализации](symbols-0980.md#sym-979973)

Комментарий исходника

```
ResetColumns (ContextMenu)
```

<a id="sym-980123"></a>

## UE::Insights::TimingProfiler::SStatsView::ContextMenu_ResetColumns_Execute

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SStatsView.h, строка 307 · prototype

```
void UE::Insights::TimingProfiler::SStatsView::ContextMenu_ResetColumns_Execute()
```

[Разбор связанной реализации](symbols-0980.md#sym-979974)

<a id="sym-980124"></a>

## UE::Insights::TimingProfiler::SStatsView::GetTimingViewMainGraphTrack

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SStatsView.h, строка 312 · prototype

```
TSharedPtr<FTimingGraphTrack> UE::Insights::TimingProfiler::SStatsView::GetTimingViewMainGraphTrack() const
```

[Разбор связанной реализации](symbols-0980.md#sym-979988)

<a id="sym-980125"></a>

## UE::Insights::TimingProfiler::SStatsView::ToggleGraphSeries

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SStatsView.h, строка 314 · prototype

```
void UE::Insights::TimingProfiler::SStatsView::ToggleGraphSeries(TSharedRef<FTimingGraphTrack> GraphTrack,FStatsNodeRef NodePtr) const
```

[Разбор связанной реализации](symbols-0980.md#sym-979989)

<a id="sym-980126"></a>

## UE::Insights::TimingProfiler::SStatsView::IsSeriesInTimingViewMainGraph

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SStatsView.h, строка 315 · prototype

```
bool UE::Insights::TimingProfiler::SStatsView::IsSeriesInTimingViewMainGraph(FStatsNodePtr CounterNode) const
```

[Разбор связанной реализации](symbols-0980.md#sym-979990)

<a id="sym-980127"></a>

## UE::Insights::TimingProfiler::SStatsView::ToggleTimingViewMainGraphEventSeries

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SStatsView.h, строка 316 · prototype

```
void UE::Insights::TimingProfiler::SStatsView::ToggleTimingViewMainGraphEventSeries(FStatsNodePtr CounterNode) const
```

[Разбор связанной реализации](symbols-0980.md#sym-979991)

<a id="sym-980128"></a>

## UE::Insights::TimingProfiler::SStatsView::Tick

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SStatsView.h, строка 327 · prototype

```
void UE::Insights::TimingProfiler::SStatsView::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-0980.md#sym-979976)

Комментарий исходника

```
Ticks this widget.  Override in derived classes, but always call the parent implementation.

@param  AllottedGeometry The space allotted for this widget
@param  InCurrentTime  Current absolute real time
@param  InDeltaTime  Real time passed since last tick
```

<a id="sym-980129"></a>

## UE::Insights::TimingProfiler::SStatsView::GetProfilerWindow

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SStatsView.h, строка 329 · prototype

```
TSharedPtr<STimingProfilerWindow> UE::Insights::TimingProfiler::SStatsView::GetProfilerWindow() const
```

[Разбор связанной реализации](symbols-0981.md#sym-980015)

<a id="sym-980130"></a>

## UE::Insights::TimingProfiler::SStatsView::GetTimingView

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SStatsView.h, строка 330 · prototype

```
TSharedPtr<STimingView> UE::Insights::TimingProfiler::SStatsView::GetTimingView() const
```

[Разбор связанной реализации](symbols-0981.md#sym-980016)

<a id="sym-980131"></a>

## UE::Insights::TimingProfiler::SStatsViewTooltip::GetTableTooltip

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SStatsViewTooltip.cpp, строка 36 · function

```
BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION TSharedPtr<SToolTip> UE::Insights::TimingProfiler::SStatsViewTooltip::GetTableTooltip(const FTable & Table)
```

AST · строки 36–63

```
38 Объявляет — TSharedPtr<SToolTip> ColumnTooltip = SNew(SToolTip) [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .Padding(2.0f) [ SNew(STextBlock) .Text(Table.GetDisplayName()) .TextStyle(FInsightsStyle::Get(), TEXT("TreeTable.TooltipBold")) ] + SVerticalBox::Slot() .AutoHeight() .Padding(2.0f) [ SNew(STextBlock) .Text(Table.GetDescription()) .TextStyle(FInsightsStyle::Get(), TEXT("TreeTable.Tooltip")) ] ];
62 Возвращает ColumnTooltip
```

<a id="sym-980132"></a>

## UE::Insights::TimingProfiler::SStatsViewTooltip::GetColumnTooltip

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SStatsViewTooltip.cpp, строка 67 · function

```
TSharedPtr<SToolTip> UE::Insights::TimingProfiler::SStatsViewTooltip::GetColumnTooltip(const FTableColumn & Column)
```

AST · строки 67–94

```
69 Объявляет — TSharedPtr<SToolTip> ColumnTooltip = SNew(SToolTip) [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .Padding(2.0f) [ SNew(STextBlock) .Text(Column.GetTitleName()) .TextStyle(FInsightsStyle::Get(), TEXT("TreeTable.TooltipBold")) ] + SVerticalBox::Slot() .AutoHeight() .Padding(2.0f) [ SNew(STextBlock) .Text(Column.GetDescription()) .TextStyle(FInsightsStyle::Get(), TEXT("TreeTable.Tooltip")) ] ];
93 Возвращает ColumnTooltip
```

<a id="sym-980133"></a>

## UE::Insights::TimingProfiler::SStatsViewTooltip::GetRowTooltip

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SStatsViewTooltip.cpp, строка 98 · function

```
TSharedPtr<SToolTip> UE::Insights::TimingProfiler::SStatsViewTooltip::GetRowTooltip(const TSharedPtr<FStatsNode> StatsNodePtr)
```

AST · строки 98–271

```
100 Объявляет — const FText InstanceCountText = FText::AsNumber(StatsNodePtr->GetAggregatedStats().Count);
102 Объявляет — FText SumText = StatsNodePtr->GetTextForAggregatedStatsSum(true);
103 Объявляет — FText MinText = StatsNodePtr->GetTextForAggregatedStatsMin(true);
104 Объявляет — FText MaxText = StatsNodePtr->GetTextForAggregatedStatsMax(true);
105 Объявляет — FText AvgText = StatsNodePtr->GetTextForAggregatedStatsAverage(true);
106 Объявляет — FText MedText = StatsNodePtr->GetTextForAggregatedStatsMedian(true);
110 Объявляет — TSharedPtr<SGridPanel> GridPanel;
111 Объявляет — TSharedPtr<SHorizontalBox> HBox;
113 Объявляет — TSharedPtr<SToolTip> TableCellTooltip = SNew(SToolTip) [ SAssignNew(HBox, SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .Padding(2.0f) [ SNew(SSeparator) .Orientation(Orient_Horizontal) ] + SVerticalBox::Slot() .AutoHeight() .Padding(2.0f) [ SNew(SGridPanel) // Id: [Id] + SGridPanel::Slot(0, 0) .Padding(2.0f) [ SNew(STextBlock) .Text(LOCTEXT("TT_Id", "Id:")) .TextStyle(FInsightsStyle::Get(), TEXT("TreeTable.TooltipBold")) ] + SGridPanel::Slot(1, 0) .Padding(2.0f) [ SNew(STextBlock) .Text(FText::AsNumber(StatsNodePtr->GetCounterId())) .TextStyle(FInsightsStyle::Get(), TEXT("TreeTable.Tooltip")) ] // Name: [Name] + SGridPanel::Slot(0, 1) .Padding(2.0f) [ SNew(STextBlock) .Text(LOCTEXT("TT_Name", "Name:")) .TextStyle(FInsightsStyle::Get(), TEXT("TreeTable.TooltipBold")) ] + SGridPanel::Slot(1, 1) .Padding(2.0f) [ SNew(STextBlock) .WrapTextAt(512.0f) .WrappingPolicy(ETextWrappingPolicy::AllowPerCharacterWrapping) .Text(StatsNodePtr->GetDisplayName()) .TextStyle(FInsightsStyle::Get(), TEXT("TreeTable.Tooltip")) ] // Item Type: [Type] + SGridPanel::Slot(0, 3) .Padding(2.0f) [ SNew(STextBlock) .Text(LOCTEXT("TT_Type", "Item Type:")) .TextStyle(FInsightsStyle::Get(), TEXT("TreeTable.TooltipBold")) ] + SGridPanel::Slot(1, 3) .Padding(2.0f) [ SNew(STextBlock) .Text(StatsNodeTypeHelper::ToText(StatsNodePtr->GetType())) .TextStyle(FInsightsStyle::Get(), TEXT("TreeTable.Tooltip")) ] // Data Type: [DataType] + SGridPanel::Slot(0, 4) .Padding(2.0f) [ SNew(STextBlock) .Text(LOCTEXT("TT_DataType", "Data Type:")) .TextStyle(FInsightsStyle::Get(), TEXT("TreeTable.TooltipBold")) ] + SGridPanel::Slot(1, 4) .Padding(2.0f) [ SNew(STextBlock) .Text(StatsNodeDataTypeHelper::ToText(StatsNodePtr->GetDataType())) .TextStyle(FInsightsStyle::Get(), TEXT("TreeTable.Tooltip")) ] ] + SVerticalBox::Slot() .AutoHeight() .Padding(2.0f) [ SNew(SSeparator) .Orientation(Orient_Horizontal) ] + SVerticalBox::Slot() .AutoHeight() .Padding(2.0f) [ SNew(SGridPanel) + SGridPanel::Slot(0, 0) .Padding(2.0f) [ SNew(STextBlock) .Text(LOCTEXT("TT_NumInstances", "Num Instances:")) .TextStyle(FInsightsStyle::Get(), TEXT("TreeTable.TooltipBold")) ] + SGridPanel::Slot(1, 0) .Padding(2.0f) [ SNew(STextBlock) .Text(InstanceCountText) .TextStyle(FInsightsStyle::Get(), TEXT("TreeTable.Tooltip")) ] ] + SVerticalBox::Slot() .AutoHeight() .Padding(2.0f) [ SNew(SSeparator) .Orientation(Orient_Horizontal) ] + SVerticalBox::Slot() .AutoHeight() .Padding(2.0f) [ SAssignNew(GridPanel, SGridPanel) // Aggregated stats are added here. ] + SVerticalBox::Slot() .AutoHeight() .Padding(2.0f) [ SNew(SSeparator) .Orientation(Orient_Horizontal) ] ] ];
261 Объявляет — int32 Row = 1;
262 Вызывает AddAggregatedStatsRow(GridPanel, Row, LOCTEXT("TT_Sum", "Sum:"), SumText)
263 Вызывает AddAggregatedStatsRow(GridPanel, Row, LOCTEXT("TT_Max", "Max:"), MaxText)
265 Вызывает AddAggregatedStatsRow(GridPanel, Row, LOCTEXT("TT_Average", "Average:"), AvgText)
266 Вызывает AddAggregatedStatsRow(GridPanel, Row, LOCTEXT("TT_Median", "Median:"), MedText)
268 Вызывает AddAggregatedStatsRow(GridPanel, Row, LOCTEXT("TT_Min", "Min:"), MinText)
270 Возвращает TableCellTooltip
```

<a id="sym-980134"></a>

## UE::Insights::TimingProfiler::SStatsViewTooltip::AddAggregatedStatsRow

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SStatsViewTooltip.cpp, строка 275 · function

```
void UE::Insights::TimingProfiler::SStatsViewTooltip::AddAggregatedStatsRow(TSharedPtr<SGridPanel> Grid,int32 & Row,const FText & Name,const FText & Value)
```

AST · строки 275–296

```
277 Операция — Grid->AddSlot(0, Row) .Padding(2.0f) [ SNew(STextBlock) .Text(Name) .TextStyle(FInsightsStyle::Get(), TEXT("TreeTable.TooltipBold")) ]
285 Операция — Grid->AddSlot(1, Row) .Padding(2.0f) .HAlign(HAlign_Left) [ SNew(STextBlock) .Text(Value) .TextStyle(FInsightsStyle::Get(), TEXT("TreeTable.Tooltip")) .ColorAndOpacity(Row == 1 ? FLinearColor::Gray : FLinearColor::White) ]
295 Операция — Row++
```

<a id="sym-980135"></a>

## UE::Insights::TimingProfiler::SStatsViewTooltip::SStatsViewTooltip

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SStatsViewTooltip.h, строка 29 · prototype

```
UE::Insights::TimingProfiler::SStatsViewTooltip::SStatsViewTooltip()
```

Явное объявление · строки 29–29

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-980136"></a>

## UE::Insights::TimingProfiler::SStatsViewTooltip::GetTableTooltip

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SStatsViewTooltip.h, строка 31 · prototype

```
TSharedPtr<SToolTip> UE::Insights::TimingProfiler::SStatsViewTooltip::GetTableTooltip(const FTable & Table)
```

Реализация для этой записи пока не установлена.

<a id="sym-980137"></a>

## UE::Insights::TimingProfiler::SStatsViewTooltip::GetColumnTooltip

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SStatsViewTooltip.h, строка 32 · prototype

```
TSharedPtr<SToolTip> UE::Insights::TimingProfiler::SStatsViewTooltip::GetColumnTooltip(const FTableColumn & Column)
```

[Разбор связанной реализации](symbols-0981.md#sym-980132)

<a id="sym-980138"></a>

## UE::Insights::TimingProfiler::SStatsViewTooltip::GetRowTooltip

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SStatsViewTooltip.h, строка 33 · prototype

```
TSharedPtr<SToolTip> UE::Insights::TimingProfiler::SStatsViewTooltip::GetRowTooltip(const TSharedPtr<FStatsNode> TreeNodePtr)
```

[Разбор связанной реализации](symbols-0981.md#sym-980133)

<a id="sym-980139"></a>

## UE::Insights::TimingProfiler::SStatsViewTooltip::AddAggregatedStatsRow

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SStatsViewTooltip.h, строка 36 · prototype

```
void UE::Insights::TimingProfiler::SStatsViewTooltip::AddAggregatedStatsRow(TSharedPtr<SGridPanel> Grid,int32 & Row,const FText & Name,const FText & Value)
```

[Разбор связанной реализации](symbols-0981.md#sym-980134)

<a id="sym-980140"></a>

## UE::Insights::TimingProfiler::SStatsCounterTableRowToolTip::SStatsCounterTableRowToolTip

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SStatsViewTooltip.h, строка 44 · function

```
UE::Insights::TimingProfiler::SStatsCounterTableRowToolTip::SStatsCounterTableRowToolTip(const TSharedPtr<FStatsNode> InTreeNodePtr)
```

AST · строки 44–44

```
44 Инициализирует — : TreeNodePtr(InTreeNodePtr)
44 Пустое тело функции.
```

<a id="sym-980141"></a>

## UE::Insights::TimingProfiler::SStatsCounterTableRowToolTip::~SStatsCounterTableRowToolTip

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SStatsViewTooltip.h, строка 45 · prototype

```
UE::Insights::TimingProfiler::SStatsCounterTableRowToolTip::~SStatsCounterTableRowToolTip()
```

Явное объявление · строки 45–45

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-980142"></a>

## UE::Insights::TimingProfiler::SStatsCounterTableRowToolTip::AsWidget

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SStatsViewTooltip.h, строка 47 · function

```
TSharedRef<class SWidget> UE::Insights::TimingProfiler::SStatsCounterTableRowToolTip::AsWidget()
```

AST · строки 47–51

```
49 Вызывает CreateToolTipWidget()
50 Возвращает ToolTipWidget.ToSharedRef()
```

<a id="sym-980143"></a>

## UE::Insights::TimingProfiler::SStatsCounterTableRowToolTip::GetContentWidget

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SStatsViewTooltip.h, строка 53 · function

```
TSharedRef<SWidget> UE::Insights::TimingProfiler::SStatsCounterTableRowToolTip::GetContentWidget()
```

AST · строки 53–57

```
55 Вызывает CreateToolTipWidget()
56 Возвращает ToolTipWidget->GetContentWidget()
```

<a id="sym-980144"></a>

## UE::Insights::TimingProfiler::SStatsCounterTableRowToolTip::SetContentWidget

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SStatsViewTooltip.h, строка 59 · function

```
void UE::Insights::TimingProfiler::SStatsCounterTableRowToolTip::SetContentWidget(const TSharedRef<SWidget> & InContentWidget)
```

AST · строки 59–63

```
61 Вызывает CreateToolTipWidget()
62 Вызывает ToolTipWidget->SetContentWidget(InContentWidget)
```

<a id="sym-980145"></a>

## UE::Insights::TimingProfiler::SStatsCounterTableRowToolTip::InvalidateWidget

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SStatsViewTooltip.h, строка 65 · function

```
void UE::Insights::TimingProfiler::SStatsCounterTableRowToolTip::InvalidateWidget()
```

Передаёт управление ToolTipWidget.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 65–68

```
67 Вызывает ToolTipWidget.Reset()
```

<a id="sym-980146"></a>

## UE::Insights::TimingProfiler::SStatsCounterTableRowToolTip::IsEmpty

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SStatsViewTooltip.h, строка 70 · function

```
bool UE::Insights::TimingProfiler::SStatsCounterTableRowToolTip::IsEmpty() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 70–70

```
70 Возвращает false
```

<a id="sym-980147"></a>

## UE::Insights::TimingProfiler::SStatsCounterTableRowToolTip::IsInteractive

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SStatsViewTooltip.h, строка 71 · function

```
bool UE::Insights::TimingProfiler::SStatsCounterTableRowToolTip::IsInteractive() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 71–71

```
71 Возвращает false
```

<a id="sym-980148"></a>

## UE::Insights::TimingProfiler::SStatsCounterTableRowToolTip::OnOpening

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SStatsViewTooltip.h, строка 72 · function

```
void UE::Insights::TimingProfiler::SStatsCounterTableRowToolTip::OnOpening()
```

AST · строки 72–72

```
72 Пустое тело функции.
```

<a id="sym-980149"></a>

## UE::Insights::TimingProfiler::SStatsCounterTableRowToolTip::OnClosed

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SStatsViewTooltip.h, строка 73 · function

```
void UE::Insights::TimingProfiler::SStatsCounterTableRowToolTip::OnClosed()
```

AST · строки 73–73

```
73 Пустое тело функции.
```

<a id="sym-980150"></a>

## UE::Insights::TimingProfiler::SStatsCounterTableRowToolTip::CreateToolTipWidget

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SStatsViewTooltip.h, строка 76 · function

```
void UE::Insights::TimingProfiler::SStatsCounterTableRowToolTip::CreateToolTipWidget()
```

AST · строки 76–82

```
78 Если (!ToolTipWidget.IsValid())
80   Записывает в ToolTipWidget значение SStatsViewTooltip::GetRowTooltip(TreeNodePtr)
```

<a id="sym-980151"></a>

## UE::Insights::TimingProfiler::STimeMarkerEditBlock::Construct

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimeMarkerEditBlock.cpp, строка 27 · function

```
BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION void UE::Insights::TimingProfiler::STimeMarkerEditBlock::Construct(const FArguments & InArgs,TSharedRef<FTimeMarker> InTimeMarker)
```

AST · строки 27–115

```
29 Записывает в TimeMarker значение InTimeMarker
31 Записывает в Padding значение InArgs._Padding
32 Записывает в PreviousTimeMarker значение InArgs._PreviousTimeMarker
33 Записывает в OnGetTimingViewCallback значение InArgs._OnGetTimingView
34 Записывает в OnTimeMarkerChangedCallback значение InArgs._OnTimeMarkerChanged
36 Объявляет — const FText TimeMarkerName = FText::FromString(TimeMarker->GetName());
38 Операция — ChildSlot [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(Padding.Left, Padding.Top + 1.0f, 4.0f, Padding.Bottom + 1.0f) [ SNew(SCheckBox) .ToolTipText(LOCTEXT("VisibilityTooltip", "Time Marker Visibility\nShows the time marker in the Timing View.")) .IsChecked_Lambda([this]() { return TimeMarker->IsVisible() ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; }) .OnCheckStateChanged_Lambda([this](ECheckBoxState NewState) { TimeMarker->SetVisibility(NewState == ECheckBoxState::Checked); }) ] + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(0.0f, 1.0f, 0.0f, 1.0f) [ SNew(STextBlock) .Text(TimeMarkerName) .ToolTipText(FText::Format( LOCTEXT("NameTooltipFmt", "Time Marker '{0}'\nDouble click the name to move the time marker to the center of the Timing View."), TimeMarkerName)) .ColorAndOpacity(FSlateColor(TimeMarker->GetColor())) .OnDoubleClicked(this, &STimeMarkerEditBlock::OnLabelDoubleClicked) ] + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(4.0f, 1.0f, 0.0f, 1.0f) [ SNew(SEditableTextBox) .MinDesiredWidth(110.0f) .Text_Lambda([this]() { return FText::FromString(FString::Printf(TEXT("%.9f"), TimeMarker->GetTime())); }) .OnTextCommitted_Lambda([this](const FText& InText, ETextCommit::Type InCommitType) { const double Time = FCString::Atod(*InText.ToString()); TimeMarker->SetTime(Time); OnTimeMarkerChanged(); }) ] + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(4.0f, 1.0f, Padding.Right, 1.0f) [ SNew(STextBlock) .Text_Lambda([this]() { double Time = TimeMarker->GetTime(); if (PreviousTimeMarker.IsSet() && PreviousTimeMarker.Get().IsValid()) { double PrevTime = PreviousTimeMarker.Get()->GetTime(); return FText::FromString(FString::Printf(TEXT("%s (+%s)"), *FormatTime(Time, 0.1), *FormatTime(Time - PrevTime, 0.1))); } else { return FText::FromString(FormatTime(Time, 0.1)); } }) ] ]
```

<a id="sym-980152"></a>

## UE::Insights::TimingProfiler::STimeMarkerEditBlock::Construct::__anon2b5ea1e90102

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimeMarkerEditBlock.cpp, строка 50 · function

```
UE::Insights::TimingProfiler::STimeMarkerEditBlock::Construct::__anon2b5ea1e90102()
```

Лямбда AST · строки 50–52

```
49 Захват лямбды — [this]
51 Возвращает TimeMarker->IsVisible() ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-980153"></a>

## UE::Insights::TimingProfiler::STimeMarkerEditBlock::Construct::__anon2b5ea1e90202

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimeMarkerEditBlock.cpp, строка 54 · function

```
UE::Insights::TimingProfiler::STimeMarkerEditBlock::Construct::__anon2b5ea1e90202(ECheckBoxState NewState)
```

Лямбда AST · строки 54–56

```
53 Захват лямбды — [this]
55 Вызывает TimeMarker->SetVisibility(NewState == ECheckBoxState::Checked)
```

<a id="sym-980154"></a>

## UE::Insights::TimingProfiler::STimeMarkerEditBlock::Construct::__anon2b5ea1e90302

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimeMarkerEditBlock.cpp, строка 81 · function

```
UE::Insights::TimingProfiler::STimeMarkerEditBlock::Construct::__anon2b5ea1e90302()
```

Лямбда AST · строки 81–83

```
80 Захват лямбды — [this]
82 Возвращает FText::FromString(FString::Printf(TEXT("%.9f"), TimeMarker->GetTime()))
```

<a id="sym-980155"></a>

## UE::Insights::TimingProfiler::STimeMarkerEditBlock::Construct::__anon2b5ea1e90402

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimeMarkerEditBlock.cpp, строка 85 · function

```
UE::Insights::TimingProfiler::STimeMarkerEditBlock::Construct::__anon2b5ea1e90402(const FText& InText, ETextCommit::Type InCommitType)
```

Лямбда AST · строки 85–89

```
84 Захват лямбды — [this]
86 Объявляет — const double Time = FCString::Atod(*InText.ToString());
87 Вызывает TimeMarker->SetTime(Time)
88 Вызывает OnTimeMarkerChanged()
```

<a id="sym-980156"></a>

## UE::Insights::TimingProfiler::STimeMarkerEditBlock::Construct::__anon2b5ea1e90502

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimeMarkerEditBlock.cpp, строка 99 · function

```
UE::Insights::TimingProfiler::STimeMarkerEditBlock::Construct::__anon2b5ea1e90502()
```

Лямбда AST · строки 99–112

```
98 Захват лямбды — [this]
100 Объявляет — double Time = TimeMarker->GetTime();
101 Если (PreviousTimeMarker.IsSet() && PreviousTimeMarker.Get().IsValid())
103   Объявляет — double PrevTime = PreviousTimeMarker.Get()->GetTime();
104   Возвращает FText::FromString(FString::Printf(TEXT("%s (+%s)"), *FormatTime(Time, 0.1), *FormatTime(Time - PrevTime, 0.1)))
108 Иначе
110   Возвращает FText::FromString(FormatTime(Time, 0.1))
```

<a id="sym-980157"></a>

## UE::Insights::TimingProfiler::STimeMarkerEditBlock::GetTimingView

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimeMarkerEditBlock.cpp, строка 120 · function

```
END_SLATE_FUNCTION_BUILD_OPTIMIZATION TSharedPtr<STimingView> UE::Insights::TimingProfiler::STimeMarkerEditBlock::GetTimingView() const
```

AST · строки 120–127

```
122 Если (OnGetTimingViewCallback.IsBound())
124   Возвращает OnGetTimingViewCallback.Execute(TimeMarker.ToSharedRef())
126 Возвращает nullptr
```

<a id="sym-980158"></a>

## UE::Insights::TimingProfiler::STimeMarkerEditBlock::OnTimeMarkerChanged

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimeMarkerEditBlock.cpp, строка 131 · function

```
void UE::Insights::TimingProfiler::STimeMarkerEditBlock::OnTimeMarkerChanged()
```

AST · строки 131–134

```
133 Вызывает OnTimeMarkerChangedCallback.ExecuteIfBound(TimeMarker.ToSharedRef())
```

<a id="sym-980159"></a>

## UE::Insights::TimingProfiler::STimeMarkerEditBlock::OnLabelDoubleClicked

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimeMarkerEditBlock.cpp, строка 138 · function

```
FReply UE::Insights::TimingProfiler::STimeMarkerEditBlock::OnLabelDoubleClicked(const FGeometry & MyGeometry,const FPointerEvent & PointerEvent)
```

AST · строки 138–148

```
140 Объявляет — TSharedPtr<STimingView> TimingView = GetTimingView();
141 Если (TimingView.IsValid())
144   Объявляет — const double Time = (TimingView->GetViewport().GetStartTime() + TimingView->GetViewport().GetEndTime()) / 2.0;
145   Вызывает TimeMarker->SetTime(Time)
147 Возвращает FReply::Handled()
```

<a id="sym-980160"></a>

## UE::Insights::TimingProfiler::STimeMarkerEditBlock::SLATE_BEGIN_ARGS

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimeMarkerEditBlock.h, строка 25 · function

```
UE::Insights::TimingProfiler::STimeMarkerEditBlock::SLATE_BEGIN_ARGS(STimeMarkerEditBlock)
```

AST · строки 25–25

```
25 Пустое тело функции.
```

<a id="sym-980161"></a>

## UE::Insights::TimingProfiler::STimeMarkerEditBlock::SLATE_ARGUMENT

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimeMarkerEditBlock.h, строка 26 · prototype

```
UE::Insights::TimingProfiler::STimeMarkerEditBlock::SLATE_ARGUMENT(FMargin,Padding)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-980162"></a>

## UE::Insights::TimingProfiler::STimeMarkerEditBlock::GetTimingView

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimeMarkerEditBlock.h, строка 35 · prototype

```
TSharedPtr<STimingView> UE::Insights::TimingProfiler::STimeMarkerEditBlock::GetTimingView() const
```

Реализация для этой записи пока не установлена.

<a id="sym-980163"></a>

## UE::Insights::TimingProfiler::STimeMarkerEditBlock::OnTimeMarkerChanged

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimeMarkerEditBlock.h, строка 36 · prototype

```
void UE::Insights::TimingProfiler::STimeMarkerEditBlock::OnTimeMarkerChanged()
```

[Разбор связанной реализации](symbols-0981.md#sym-980158)

<a id="sym-980164"></a>

## UE::Insights::TimingProfiler::STimeMarkerEditBlock::OnLabelDoubleClicked

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimeMarkerEditBlock.h, строка 37 · prototype

```
FReply UE::Insights::TimingProfiler::STimeMarkerEditBlock::OnLabelDoubleClicked(const FGeometry & MyGeometry,const FPointerEvent & PointerEvent)
```

[Разбор связанной реализации](symbols-0981.md#sym-980159)

<a id="sym-980165"></a>

## UE::Insights::TimingProfiler::STimerTableCell::Construct

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimerTableCell.cpp, строка 32 · function

```
BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION void UE::Insights::TimingProfiler::STimerTableCell::Construct(const FArguments & InArgs,const TSharedRef<ITableRow> & TableRow)
```

AST · строки 32–48

```
34 Записывает в TablePtr значение InArgs._TablePtr
35 Записывает в ColumnPtr значение InArgs._ColumnPtr
36 Записывает в TimerNodePtr значение InArgs._TimerNodePtr
38 Вызывает ensure(TablePtr.IsValid())
39 Вызывает ensure(ColumnPtr.IsValid())
40 Вызывает ensure(TimerNodePtr.IsValid())
42 Записывает в SetHoveredCellDelegate значение InArgs._OnSetHoveredCell
44 Операция — ChildSlot [ GenerateWidgetForColumn(InArgs, TableRow) ]
```

<a id="sym-980166"></a>

## UE::Insights::TimingProfiler::STimerTableCell::GenerateWidgetForColumn

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimerTableCell.cpp, строка 52 · function

```
TSharedRef<SWidget> UE::Insights::TimingProfiler::STimerTableCell::GenerateWidgetForColumn(const FArguments & InArgs,const TSharedRef<ITableRow> & TableRow)
```

AST · строки 52–62

```
54 Если (InArgs._IsNameColumn)
56   Возвращает GenerateWidgetForNameColumn(InArgs, TableRow)
58 Иначе
60   Возвращает GenerateWidgetForStatsColumn(InArgs, TableRow)
```

<a id="sym-980167"></a>

## UE::Insights::TimingProfiler::STimerTableCell::GenerateWidgetForNameColumn

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimerTableCell.cpp, строка 66 · function

```
TSharedRef<SWidget> UE::Insights::TimingProfiler::STimerTableCell::GenerateWidgetForNameColumn(const FArguments & InArgs,const TSharedRef<ITableRow> & TableRow)
```

AST · строки 66–154

```
68 Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Right) .VAlign(VAlign_Center) [ SNew(SExpanderArrow, TableRow) ] + SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ SNew(SOverlay) // Hot path icon + SOverlay::Slot() [ SNew(SImage) .Visibility(this, &STimerTableCell::GetHotPathIconVisibility) .ColorAndOpacity(FLinearColor(1.0f, 0.3f, 0.3f, 1.0f)) .Image(FInsightsStyle::GetBrush("Icons.HotPath.TreeItem")) ] // Info icon + tooltip + SOverlay::Slot() [ SNew(SImage) .Visibility(this, &STimerTableCell::GetHintIconVisibility) .Image(FInsightsStyle::GetBrush("Icons.Hint.TreeItem")) .ToolTip(GetRowToolTip(TableRow)) ] ] // Color box + SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ SNew(SBox) .Visibility(this, &STimerTableCell::GetBoxVisibility) .WidthOverride(14.0f) .HeightOverride(14.0f) [ SNew(SBorder) .BorderImage(FAppStyle::Get().GetBrush("WhiteBrush")) .BorderBackgroundColor(this, &STimerTableCell::GetBoxColorAndOpacity) .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) ] ] // Name + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .HAlign(HAlign_Left) .Padding(FMargin(2.0f, 0.0f)) [ SNew(STextBlock) .Text(this, &STimerTableCell::GetDisplayName) .HighlightText(InArgs._HighlightText) .TextStyle(FInsightsStyle::Get(), TEXT("TreeTable.Tooltip")) .ColorAndOpacity(this, &STimerTableCell::GetColorAndOpacity) .ShadowColorAndOpacity(this, &STimerTableCell::GetShadowColorAndOpacity) ] // Name Suffix + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .HAlign(HAlign_Left) .Padding(FMargin(2.0f, 0.0f)) [ SNew(STextBlock) .Visibility(this, &STimerTableCell::HasExtraDisplayName) .Text(this, &STimerTableCell::GetExtraDisplayName) .TextStyle(FInsightsStyle::Get(), TEXT("TreeTable.Tooltip")) .ColorAndOpacity(this, &STimerTableCell::GetExtraColorAndOpacity) .ShadowColorAndOpacity(this, &STimerTableCell::GetShadowColorAndOpacity) ]
```

<a id="sym-980168"></a>

## UE::Insights::TimingProfiler::STimerTableCell::GetRowToolTip

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimerTableCell.cpp, строка 158 · function

```
TSharedPtr<IToolTip> UE::Insights::TimingProfiler::STimerTableCell::GetRowToolTip(const TSharedRef<ITableRow> & TableRow) const
```

AST · строки 158–162

```
160 Объявляет — TSharedRef<STimerTableRow> Row = StaticCastSharedRef<STimerTableRow, ITableRow>(TableRow);
161 Возвращает Row->GetRowToolTip()
```

<a id="sym-980169"></a>

## UE::Insights::TimingProfiler::STimerTableCell::GetValueAsText

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimerTableCell.cpp, строка 166 · function

```
FText UE::Insights::TimingProfiler::STimerTableCell::GetValueAsText() const
```

Возвращает результат ColumnPtr->GetValueAsText с аргументами *TimerNodePtr. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 166–169

```
168 Возвращает ColumnPtr->GetValueAsText(*TimerNodePtr)
```

<a id="sym-980170"></a>

## UE::Insights::TimingProfiler::STimerTableCell::GenerateWidgetForStatsColumn

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimerTableCell.cpp, строка 173 · function

```
TSharedRef<SWidget> UE::Insights::TimingProfiler::STimerTableCell::GenerateWidgetForStatsColumn(const FArguments & InArgs,const TSharedRef<ITableRow> & TableRow)
```

AST · строки 173–192

```
175 Возвращает SNew(SHorizontalBox) // Value + SHorizontalBox::Slot() .FillWidth(1.0f) .VAlign(VAlign_Center) .HAlign(ColumnPtr->GetHorizontalAlignment()) .Padding(FMargin(2.0f, 0.0f)) [ SNew(STextBlock) .Text(this, &STimerTableCell::GetValueAsText) .TextStyle(FInsightsStyle::Get(), TEXT("TreeTable.Tooltip")) .ColorAndOpacity(this, &STimerTableCell::GetStatsColorAndOpacity) .ShadowColorAndOpacity(this, &STimerTableCell::GetShadowColorAndOpacity) ]
```

<a id="sym-980171"></a>

## UE::Insights::TimingProfiler::DECLARE_DELEGATE_ThreeParams

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimerTableCell.h, строка 24 · prototype

```
UE::Insights::TimingProfiler::DECLARE_DELEGATE_ThreeParams(FSetHoveredTimerTableCell,TSharedPtr<FTable>,TSharedPtr<FTableColumn>,FTimerNodePtr)
```

Явное объявление · строки 24–24

```
Объявляет одноадресный делегат. Аргументы объявления — (FSetHoveredTimerTableCell,TSharedPtr<FTable>,TSharedPtr<FTableColumn>,FTimerNodePtr). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:66  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type))
```

<a id="sym-980172"></a>

## UE::Insights::TimingProfiler::STimerTableCell::SLATE_BEGIN_ARGS

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimerTableCell.h, строка 29 · function

```
UE::Insights::TimingProfiler::STimerTableCell::SLATE_BEGIN_ARGS(STimerTableCell)
```

AST · строки 29–29

```
29 Пустое тело функции.
```

<a id="sym-980173"></a>

## UE::Insights::TimingProfiler::STimerTableCell::SLATE_EVENT

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimerTableCell.h, строка 30 · prototype

```
UE::Insights::TimingProfiler::STimerTableCell::SLATE_EVENT(FSetHoveredTimerTableCell,OnSetHoveredCell)
```

[Одноимённые определения макроса](macros.md#macro-1810)

<a id="sym-980174"></a>

## UE::Insights::TimingProfiler::STimerTableCell::GenerateWidgetForColumn

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimerTableCell.h, строка 41 · prototype

```
TSharedRef<SWidget> UE::Insights::TimingProfiler::STimerTableCell::GenerateWidgetForColumn(const FArguments & InArgs,const TSharedRef<ITableRow> & TableRow)
```

[Разбор связанной реализации](symbols-0981.md#sym-980166)

<a id="sym-980175"></a>

## UE::Insights::TimingProfiler::STimerTableCell::GenerateWidgetForNameColumn

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimerTableCell.h, строка 42 · prototype

```
TSharedRef<SWidget> UE::Insights::TimingProfiler::STimerTableCell::GenerateWidgetForNameColumn(const FArguments & InArgs,const TSharedRef<ITableRow> & TableRow)
```

[Разбор связанной реализации](symbols-0981.md#sym-980167)

<a id="sym-980176"></a>

## UE::Insights::TimingProfiler::STimerTableCell::GenerateWidgetForStatsColumn

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimerTableCell.h, строка 43 · prototype

```
TSharedRef<SWidget> UE::Insights::TimingProfiler::STimerTableCell::GenerateWidgetForStatsColumn(const FArguments & InArgs,const TSharedRef<ITableRow> & TableRow)
```

[Разбор связанной реализации](symbols-0981.md#sym-980170)

<a id="sym-980177"></a>

## UE::Insights::TimingProfiler::STimerTableCell::OnMouseEnter

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimerTableCell.h, строка 51 · function

```
void UE::Insights::TimingProfiler::STimerTableCell::OnMouseEnter(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 51–55

```
53 Вызывает SCompoundWidget::OnMouseEnter(MyGeometry, MouseEvent)
54 Вызывает SetHoveredCellDelegate.ExecuteIfBound(TablePtr, ColumnPtr, TimerNodePtr)
```

<a id="sym-980178"></a>

## UE::Insights::TimingProfiler::STimerTableCell::OnMouseLeave

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimerTableCell.h, строка 62 · function

```
void UE::Insights::TimingProfiler::STimerTableCell::OnMouseLeave(const FPointerEvent & MouseEvent)
```

AST · строки 62–66

```
64 Вызывает SCompoundWidget::OnMouseLeave(MouseEvent)
65 Вызывает SetHoveredCellDelegate.ExecuteIfBound(nullptr, nullptr, nullptr)
```

<a id="sym-980179"></a>

## UE::Insights::TimingProfiler::STimerTableCell::OnDragEnter

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimerTableCell.h, строка 85 · function

```
void UE::Insights::TimingProfiler::STimerTableCell::OnDragEnter(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

AST · строки 85–89

```
87 Вызывает SCompoundWidget::OnDragEnter(MyGeometry, DragDropEvent)
88 Вызывает SetHoveredCellDelegate.ExecuteIfBound(TablePtr, ColumnPtr, TimerNodePtr)
```

<a id="sym-980180"></a>

## UE::Insights::TimingProfiler::STimerTableCell::OnDragLeave

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimerTableCell.h, строка 96 · function

```
void UE::Insights::TimingProfiler::STimerTableCell::OnDragLeave(const FDragDropEvent & DragDropEvent)
```

AST · строки 96–100

```
98 Вызывает SCompoundWidget::OnDragLeave(DragDropEvent)
99 Вызывает SetHoveredCellDelegate.ExecuteIfBound(nullptr, nullptr, nullptr)
```

<a id="sym-980181"></a>

## UE::Insights::TimingProfiler::STimerTableCell::GetHotPathIconVisibility

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimerTableCell.h, строка 102 · function

```
EVisibility UE::Insights::TimingProfiler::STimerTableCell::GetHotPathIconVisibility() const
```

AST · строки 102–105

```
104 Возвращает TimerNodePtr->IsHotPath() && !IsHovered() ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-980182"></a>

## UE::Insights::TimingProfiler::STimerTableCell::GetBoxVisibility

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimerTableCell.h, строка 107 · function

```
EVisibility UE::Insights::TimingProfiler::STimerTableCell::GetBoxVisibility() const
```

AST · строки 107–110

```
109 Возвращает TimerNodePtr->IsAddedToGraph() ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-980183"></a>

## UE::Insights::TimingProfiler::STimerTableCell::GetHintIconVisibility

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimerTableCell.h, строка 112 · function

```
EVisibility UE::Insights::TimingProfiler::STimerTableCell::GetHintIconVisibility() const
```

AST · строки 112–115

```
114 Возвращает IsHovered() ? EVisibility::Visible : EVisibility::Hidden
```

<a id="sym-980184"></a>

## UE::Insights::TimingProfiler::STimerTableCell::GetRowToolTip

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimerTableCell.h, строка 117 · prototype

```
TSharedPtr<class IToolTip> UE::Insights::TimingProfiler::STimerTableCell::GetRowToolTip(const TSharedRef<ITableRow> & TableRow) const
```

[Разбор связанной реализации](symbols-0981.md#sym-980168)

<a id="sym-980185"></a>

## UE::Insights::TimingProfiler::STimerTableCell::GetDisplayName

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimerTableCell.h, строка 119 · function

```
FText UE::Insights::TimingProfiler::STimerTableCell::GetDisplayName() const
```

Возвращает результат TimerNodePtr->GetDisplayName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 119–122

```
121 Возвращает TimerNodePtr->GetDisplayName()
```

<a id="sym-980186"></a>

## UE::Insights::TimingProfiler::STimerTableCell::GetExtraDisplayName

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimerTableCell.h, строка 124 · function

```
FText UE::Insights::TimingProfiler::STimerTableCell::GetExtraDisplayName() const
```

Возвращает результат TimerNodePtr->GetExtraDisplayName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 124–127

```
126 Возвращает TimerNodePtr->GetExtraDisplayName()
```

<a id="sym-980187"></a>

## UE::Insights::TimingProfiler::STimerTableCell::HasExtraDisplayName

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimerTableCell.h, строка 129 · function

```
EVisibility UE::Insights::TimingProfiler::STimerTableCell::HasExtraDisplayName() const
```

AST · строки 129–132

```
131 Возвращает TimerNodePtr->HasExtraDisplayName() ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-980188"></a>

## UE::Insights::TimingProfiler::STimerTableCell::GetValueAsText

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimerTableCell.h, строка 134 · prototype

```
FText UE::Insights::TimingProfiler::STimerTableCell::GetValueAsText() const
```

[Разбор связанной реализации](symbols-0981.md#sym-980169)

<a id="sym-980189"></a>

## UE::Insights::TimingProfiler::STimerTableCell::GetColorAndOpacity

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimerTableCell.h, строка 136 · function

```
FSlateColor UE::Insights::TimingProfiler::STimerTableCell::GetColorAndOpacity() const
```

AST · строки 136–143

```
138 Объявляет — const FLinearColor TextColor = TimerNodePtr->IsFiltered() ? FLinearColor(1.0f, 1.0f, 1.0f, 0.5f) : FLinearColor(1.0f, 1.0f, 1.0f, 1.0f);
142 Возвращает TextColor
```

<a id="sym-980190"></a>

## UE::Insights::TimingProfiler::STimerTableCell::GetExtraColorAndOpacity

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimerTableCell.h, строка 145 · function

```
FSlateColor UE::Insights::TimingProfiler::STimerTableCell::GetExtraColorAndOpacity() const
```

AST · строки 145–152

```
147 Объявляет — const FLinearColor TextColor = TimerNodePtr->IsFiltered() ? FLinearColor(0.5f, 0.5f, 0.5f, 0.5f) : FLinearColor(0.5f, 0.5f, 0.5f, 1.0f);
151 Возвращает TextColor
```

<a id="sym-980191"></a>

## UE::Insights::TimingProfiler::STimerTableCell::GetStatsColorAndOpacity

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimerTableCell.h, строка 154 · function

```
FSlateColor UE::Insights::TimingProfiler::STimerTableCell::GetStatsColorAndOpacity() const
```

AST · строки 154–163

```
156 Объявляет — const FLinearColor TextColor = TimerNodePtr->IsFiltered() ? FLinearColor(1.0f, 1.0f, 1.0f, 0.5f) : TimerNodePtr->GetAggregatedStats().InstanceCount == 0 ? FLinearColor(1.0f, 1.0f, 1.0f, 0.6f) : FLinearColor(1.0f, 1.0f, 1.0f, 1.0f);
162 Возвращает TextColor
```

<a id="sym-980192"></a>

## UE::Insights::TimingProfiler::STimerTableCell::GetBoxColorAndOpacity

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimerTableCell.h, строка 165 · function

```
FSlateColor UE::Insights::TimingProfiler::STimerTableCell::GetBoxColorAndOpacity() const
```

Возвращает результат TimerNodePtr->GetColor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 165–168

```
167 Возвращает TimerNodePtr->GetColor()
```

<a id="sym-980193"></a>

## UE::Insights::TimingProfiler::STimerTableCell::GetShadowColorAndOpacity

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimerTableCell.h, строка 170 · function

```
FLinearColor UE::Insights::TimingProfiler::STimerTableCell::GetShadowColorAndOpacity() const
```

AST · строки 170–177

```
172 Объявляет — const FLinearColor ShadowColor = TimerNodePtr->IsFiltered() ? FLinearColor(0.f, 0.f, 0.f, 0.25f) : FLinearColor(0.0f, 0.0f, 0.0f, 0.5f);
176 Возвращает ShadowColor
```

<a id="sym-980194"></a>

## UE::Insights::TimingProfiler::STimerTableRow::Construct

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimerTableRow.cpp, строка 29 · function

```
BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION void UE::Insights::TimingProfiler::STimerTableRow::Construct(const FArguments & InArgs,const TSharedRef<STableViewBase> & InOwnerTableView)
```

AST · строки 29–46

```
31 Записывает в OnShouldBeEnabled значение InArgs._OnShouldBeEnabled
32 Записывает в IsColumnVisibleDelegate значение InArgs._OnIsColumnVisible
33 Записывает в GetColumnOutlineHAlignmentDelegate значение InArgs._OnGetColumnOutlineHAlignmentDelegate
34 Записывает в SetHoveredCellDelegate значение InArgs._OnSetHoveredCell
36 Записывает в HighlightText значение InArgs._HighlightText
38 Записывает в TablePtr значение InArgs._TablePtr
39 Записывает в TimerNodePtr значение InArgs._TimerNodePtr
41 Записывает в RowToolTip значение MakeShared<STimerTableRowToolTip>(TimerNodePtr)
43 Вызывает SetEnabled(TAttribute<bool>(this, &STimerTableRow::HandleShouldBeEnabled))
45 Вызывает SMultiColumnTableRow<FTimerNodePtr>::Construct(SMultiColumnTableRow<FTimerNodePtr>::FArguments(), InOwnerTableView)
```

<a id="sym-980195"></a>

## UE::Insights::TimingProfiler::STimerTableRow::GenerateWidgetForColumn

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimerTableRow.cpp, строка 50 · function

```
TSharedRef<SWidget> UE::Insights::TimingProfiler::STimerTableRow::GenerateWidgetForColumn(const FName & ColumnId)
```

AST · строки 50–85

```
52 Объявляет — TSharedPtr<FTableColumn> ColumnPtr = TablePtr->FindColumnChecked(ColumnId);
54 Возвращает SNew(SOverlay) .Visibility(EVisibility::SelfHitTestInvisible) +SOverlay::Slot() .Padding(0.0f) [ SNew(SImage) .Image(FInsightsStyle::GetBrush("TreeTable.RowBackground")) .ColorAndOpacity(this, &STimerTableRow::GetBackgroundColorAndOpacity) ] +SOverlay::Slot() .Padding(0.0f) [ SNew(SImage) .Image(this, &STimerTableRow::GetOutlineBrush, ColumnId) .ColorAndOpacity(this, &STimerTableRow::GetOutlineColorAndOpacity) ] +SOverlay::Slot() [ SNew(STimerTableCell, SharedThis(this)) .Visibility(this, &STimerTableRow::IsColumnVisible, ColumnId) .TablePtr(TablePtr) .ColumnPtr(ColumnPtr) .TimerNodePtr(TimerNodePtr) .HighlightText(HighlightText) .IsNameColumn(ColumnPtr->IsHierarchy()) .OnSetHoveredCell(this, &STimerTableRow::OnSetHoveredCell) ]
```

<a id="sym-980196"></a>

## UE::Insights::TimingProfiler::STimerTableRow::OnDragDetected

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimerTableRow.cpp, строка 91 · function

```
END_SLATE_FUNCTION_BUILD_OPTIMIZATION FReply UE::Insights::TimingProfiler::STimerTableRow::OnDragDetected(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 91–118

```
117 Возвращает SMultiColumnTableRow<FTimerNodePtr>::OnDragDetected(MyGeometry, MouseEvent)
```

<a id="sym-980197"></a>

## UE::Insights::TimingProfiler::STimerTableRow::GetRowToolTip

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimerTableRow.cpp, строка 122 · function

```
TSharedRef<IToolTip> UE::Insights::TimingProfiler::STimerTableRow::GetRowToolTip() const
```

Возвращает результат RowToolTip.ToSharedRef без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 122–125

```
124 Возвращает RowToolTip.ToSharedRef()
```

<a id="sym-980198"></a>

## UE::Insights::TimingProfiler::STimerTableRow::InvalidateContent

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimerTableRow.cpp, строка 129 · function

```
void UE::Insights::TimingProfiler::STimerTableRow::InvalidateContent()
```

Передаёт управление RowToolTip->InvalidateWidget без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 129–132

```
131 Вызывает RowToolTip->InvalidateWidget()
```

<a id="sym-980199"></a>

## UE::Insights::TimingProfiler::STimerTableRow::GetBackgroundColorAndOpacity

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimerTableRow.cpp, строка 136 · function

```
FSlateColor UE::Insights::TimingProfiler::STimerTableRow::GetBackgroundColorAndOpacity() const
```

AST · строки 136–146

```
138 Если (TimerNodePtr->GetType() == ETimerNodeType::Group)
140   Возвращает FLinearColor(0.0f, 0.0f, 0.5f, 1.0f)
142 Иначе
144   Возвращает GetBackgroundColorAndOpacity(TimerNodePtr->GetAggregatedStats().TotalInclusiveTime)
```

<a id="sym-980200"></a>

## UE::Insights::TimingProfiler::STimerTableRow::GetBackgroundColorAndOpacity

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimerTableRow.cpp, строка 150 · function

```
FSlateColor UE::Insights::TimingProfiler::STimerTableRow::GetBackgroundColorAndOpacity(double Time) const
```

AST · строки 150–157

```
152 Объявляет — const FLinearColor Color = Time > FTimeValue::Second ? FLinearColor(0.3f, 0.0f, 0.0f, 1.0f) : Time > FTimeValue::Millisecond ? FLinearColor(0.3f, 0.1f, 0.0f, 1.0f) : Time > FTimeValue::Microsecond ? FLinearColor(0.0f, 0.1f, 0.0f, 1.0f) : FLinearColor(0.0f, 0.0f, 0.0f, 1.0f);
156 Возвращает Color
```

<a id="sym-980201"></a>

## UE::Insights::TimingProfiler::STimerTableRow::GetOutlineColorAndOpacity

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimerTableRow.cpp, строка 161 · function

```
FSlateColor UE::Insights::TimingProfiler::STimerTableRow::GetOutlineColorAndOpacity() const
```

Возвращает результат FLinearColor с аргументами 0.0f, 0.0f, 0.0f, 0.0f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 161–164

```
163 Возвращает FLinearColor(0.0f, 0.0f, 0.0f, 0.0f)
```

<a id="sym-980202"></a>

## UE::Insights::TimingProfiler::STimerTableRow::GetOutlineBrush

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimerTableRow.cpp, строка 168 · function

```
const FSlateBrush * UE::Insights::TimingProfiler::STimerTableRow::GetOutlineBrush(const FName ColumnId) const
```

AST · строки 168–176

```
170 Объявляет — EHorizontalAlignment HAlign = HAlign_Center;
171 Если (GetColumnOutlineHAlignmentDelegate.IsBound())
173   Записывает в HAlign значение GetColumnOutlineHAlignmentDelegate.Execute(ColumnId)
175 Возвращает FInsightsStyle::GetOutlineBrush(HAlign)
```

<a id="sym-980203"></a>

## UE::Insights::TimingProfiler::STimerTableRow::HandleShouldBeEnabled

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimerTableRow.cpp, строка 180 · function

```
bool UE::Insights::TimingProfiler::STimerTableRow::HandleShouldBeEnabled() const
```

AST · строки 180–191

```
182 Если (TimerNodePtr->IsGroup())
184   Возвращает true
186 Если (OnShouldBeEnabled.IsBound())
188   Возвращает OnShouldBeEnabled.Execute(TimerNodePtr)
190 Возвращает false
```

<a id="sym-980204"></a>

## UE::Insights::TimingProfiler::STimerTableRow::IsColumnVisible

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimerTableRow.cpp, строка 195 · function

```
EVisibility UE::Insights::TimingProfiler::STimerTableRow::IsColumnVisible(const FName ColumnId) const
```

AST · строки 195–203

```
197 Объявляет — EVisibility Result = EVisibility::Collapsed;
198 Если (IsColumnVisibleDelegate.IsBound())
200   Записывает в Result значение IsColumnVisibleDelegate.Execute(ColumnId) ? EVisibility::Visible : EVisibility::Collapsed
202 Возвращает Result
```

<a id="sym-980205"></a>

## UE::Insights::TimingProfiler::STimerTableRow::OnSetHoveredCell

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimerTableRow.cpp, строка 207 · function

```
void UE::Insights::TimingProfiler::STimerTableRow::OnSetHoveredCell(TSharedPtr<FTable> InTablePtr,TSharedPtr<FTableColumn> InColumnPtr,FTimerNodePtr InTimerNodePtr)
```

Передаёт управление SetHoveredCellDelegate.ExecuteIfBound с аргументами InTablePtr, InColumnPtr, InTimerNodePtr. Сам вызов записан как отдельная инструкция.

AST · строки 207–210

```
209 Вызывает SetHoveredCellDelegate.ExecuteIfBound(InTablePtr, InColumnPtr, InTimerNodePtr)
```

<a id="sym-980206"></a>

## UE::Insights::TimingProfiler::DECLARE_DELEGATE_RetVal_OneParam

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimerTableRow.h, строка 29 · prototype

```
UE::Insights::TimingProfiler::DECLARE_DELEGATE_RetVal_OneParam(bool,FTimerNodeShouldBeEnabledDelegate,FTimerNodePtr)
```

Явное объявление · строки 29–29

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FTimerNodeShouldBeEnabledDelegate,FTimerNodePtr). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-980207"></a>

## UE::Insights::TimingProfiler::DECLARE_DELEGATE_RetVal_OneParam

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimerTableRow.h, строка 30 · prototype

```
UE::Insights::TimingProfiler::DECLARE_DELEGATE_RetVal_OneParam(bool,FIsColumnVisibleDelegate,const FName)
```

Явное объявление · строки 30–30

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FIsColumnVisibleDelegate,const FName). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-980208"></a>

## UE::Insights::TimingProfiler::DECLARE_DELEGATE_RetVal_OneParam

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimerTableRow.h, строка 31 · prototype

```
UE::Insights::TimingProfiler::DECLARE_DELEGATE_RetVal_OneParam(EHorizontalAlignment,FGetColumnOutlineHAlignmentDelegate,const FName)
```

Явное объявление · строки 31–31

```
Объявляет одноадресный делегат. Аргументы объявления — (EHorizontalAlignment,FGetColumnOutlineHAlignmentDelegate,const FName). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-980209"></a>

## UE::Insights::TimingProfiler::DECLARE_DELEGATE_ThreeParams

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimerTableRow.h, строка 32 · prototype

```
UE::Insights::TimingProfiler::DECLARE_DELEGATE_ThreeParams(FSetHoveredTimerTableCell,TSharedPtr<FTable>,TSharedPtr<FTableColumn>,FTimerNodePtr)
```

Явное объявление · строки 32–32

```
Объявляет одноадресный делегат. Аргументы объявления — (FSetHoveredTimerTableCell,TSharedPtr<FTable>,TSharedPtr<FTableColumn>,FTimerNodePtr). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:66  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type))
```

<a id="sym-980210"></a>

## UE::Insights::TimingProfiler::STimerTableRow::SLATE_BEGIN_ARGS

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimerTableRow.h, строка 38 · function

```
UE::Insights::TimingProfiler::STimerTableRow::SLATE_BEGIN_ARGS(STimerTableRow)
```

AST · строки 38–38

```
38 Пустое тело функции.
```

<a id="sym-980211"></a>

## UE::Insights::TimingProfiler::STimerTableRow::Construct

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimerTableRow.h, строка 49 · prototype

```
void UE::Insights::TimingProfiler::STimerTableRow::Construct(const FArguments & InArgs,const TSharedRef<STableViewBase> & InOwnerTableView)
```

Реализация для этой записи пока не установлена.

<a id="sym-980212"></a>

## UE::Insights::TimingProfiler::STimerTableRow::GenerateWidgetForColumn

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimerTableRow.h, строка 51 · prototype

```
TSharedRef<SWidget> UE::Insights::TimingProfiler::STimerTableRow::GenerateWidgetForColumn(const FName & ColumnId)
```

[Разбор связанной реализации](symbols-0981.md#sym-980195)

<a id="sym-980213"></a>

## UE::Insights::TimingProfiler::STimerTableRow::OnDragDetected

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimerTableRow.h, строка 67 · prototype

```
FReply UE::Insights::TimingProfiler::STimerTableRow::OnDragDetected(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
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

<a id="sym-980214"></a>

## UE::Insights::TimingProfiler::STimerTableRow::GetRowToolTip

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimerTableRow.h, строка 69 · prototype

```
TSharedRef<IToolTip> UE::Insights::TimingProfiler::STimerTableRow::GetRowToolTip() const
```

[Разбор связанной реализации](symbols-0981.md#sym-980197)

<a id="sym-980215"></a>

## UE::Insights::TimingProfiler::STimerTableRow::InvalidateContent

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimerTableRow.h, строка 70 · prototype

```
void UE::Insights::TimingProfiler::STimerTableRow::InvalidateContent()
```

[Разбор связанной реализации](symbols-0981.md#sym-980198)

<a id="sym-980216"></a>

## UE::Insights::TimingProfiler::STimerTableRow::GetBackgroundColorAndOpacity

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimerTableRow.h, строка 73 · prototype

```
FSlateColor UE::Insights::TimingProfiler::STimerTableRow::GetBackgroundColorAndOpacity() const
```

[Разбор связанной реализации](symbols-0981.md#sym-980199)

<a id="sym-980217"></a>

## UE::Insights::TimingProfiler::STimerTableRow::GetBackgroundColorAndOpacity

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimerTableRow.h, строка 74 · prototype

```
FSlateColor UE::Insights::TimingProfiler::STimerTableRow::GetBackgroundColorAndOpacity(double Time) const
```

[Разбор связанной реализации](symbols-0981.md#sym-980200)

<a id="sym-980218"></a>

## UE::Insights::TimingProfiler::STimerTableRow::GetOutlineColorAndOpacity

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimerTableRow.h, строка 75 · prototype

```
FSlateColor UE::Insights::TimingProfiler::STimerTableRow::GetOutlineColorAndOpacity() const
```

[Разбор связанной реализации](symbols-0981.md#sym-980201)

<a id="sym-980219"></a>

## UE::Insights::TimingProfiler::STimerTableRow::GetOutlineBrush

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimerTableRow.h, строка 76 · prototype

```
const FSlateBrush * UE::Insights::TimingProfiler::STimerTableRow::GetOutlineBrush(const FName ColumnId) const
```

[Разбор связанной реализации](symbols-0981.md#sym-980202)

<a id="sym-980220"></a>

## UE::Insights::TimingProfiler::STimerTableRow::HandleShouldBeEnabled

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimerTableRow.h, строка 77 · prototype

```
bool UE::Insights::TimingProfiler::STimerTableRow::HandleShouldBeEnabled() const
```

[Разбор связанной реализации](symbols-0981.md#sym-980203)

<a id="sym-980221"></a>

## UE::Insights::TimingProfiler::STimerTableRow::IsColumnVisible

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimerTableRow.h, строка 78 · prototype

```
EVisibility UE::Insights::TimingProfiler::STimerTableRow::IsColumnVisible(const FName ColumnId) const
```

[Разбор связанной реализации](symbols-0981.md#sym-980204)

<a id="sym-980222"></a>

## UE::Insights::TimingProfiler::STimerTableRow::OnSetHoveredCell

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimerTableRow.h, строка 79 · prototype

```
void UE::Insights::TimingProfiler::STimerTableRow::OnSetHoveredCell(TSharedPtr<FTable> InTablePtr,TSharedPtr<FTableColumn> InColumnPtr,FTimerNodePtr InTimerNodePtr)
```

[Разбор связанной реализации](symbols-0981.md#sym-980205)

<a id="sym-980223"></a>

## UE::Insights::TimingProfiler::FTimerTreeViewCommands::FTimerTreeViewCommands

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimerTreeView.cpp, строка 50 · function

```
UE::Insights::TimingProfiler::FTimerTreeViewCommands::FTimerTreeViewCommands()
```

AST · строки 50–57

```
51 Инициализирует — : TCommands<FTimerTreeViewCommands>( TEXT("TimerTreeViewCommands"), NSLOCTEXT("Contexts", "TimerTreeViewCommands", "Insights - Timer Tree View"), NAME_None, FInsightsStyle::GetStyleSetName())
56 Пустое тело функции.
```

<a id="sym-980224"></a>

## UE::Insights::TimingProfiler::FTimerTreeViewCommands::~FTimerTreeViewCommands

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimerTreeView.cpp, строка 59 · function

```
UE::Insights::TimingProfiler::FTimerTreeViewCommands::~FTimerTreeViewCommands()
```

AST · строки 59–61

```
60 Пустое тело функции.
```

<a id="sym-980225"></a>

## UE::Insights::TimingProfiler::FTimerTreeViewCommands::RegisterCommands

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimerTreeView.cpp, строка 65 · function

```
UE_DISABLE_OPTIMIZATION_SHIP void UE::Insights::TimingProfiler::FTimerTreeViewCommands::RegisterCommands()
```

AST · строки 65–108

```
67 Вызывает UI_COMMAND(Command_CopyToClipboard, "Copy To Clipboard", "Copies the selection to clipboard.", EUserInterfaceActionType::Button, FInputChord(EModifierKey::Control, EKeys::C))
73 Вызывает UI_COMMAND(Command_CopyNameToClipboard, "Copy Name To Clipboard", "Copies the name of the selected timer to the clipboard.", EUserInterfaceActionType::Button, FInputChord(EModifierKey::Control | EModifierKey::Shift, EKeys::C))
79 Вызывает UI_COMMAND(Command_OpenSource, "Open Source", "Opens the source file of the selected timer in the registered IDE.", EUserInterfaceActionType::Button, FInputChord())
85 Вызывает UI_COMMAND(Command_FindMaxInstance, "Maximum Duration Instance", "Navigates to and selects the timing event instance with the maximum duration, for the selected timer.", EUserInterfaceActionType::Button, FInputChord())
91 Вызывает UI_COMMAND(Command_FindMinInstance, "Minimum Duration Instance", "Navigates to and selects the timing event instance with the minimum duration, for the selected timer.", EUserInterfaceActionType::Button, FInputChord())
97 Вызывает UI_COMMAND(Command_FindMaxInstanceInSelection, "Maximum Duration Instance in Selection", "Navigates to and selects the timing event instance with the maximum duration, for the selected timer, in the selected time range.", EUserInterfaceActionType::Button, FInputChord())
103 Вызывает UI_COMMAND(Command_FindMinInstanceInSelection, "Minimum Duration Instance in Selection", "Navigates to and selects the timing event instance with the minimum duration, for the selected timer, in the selected time range.", EUserInterfaceActionType::Button, FInputChord())
```

<a id="sym-980226"></a>

## UE::Insights::TimingProfiler::STimerTreeView::STimerTreeView

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimerTreeView.cpp, строка 124 · function

```
UE::Insights::TimingProfiler::STimerTreeView::STimerTreeView()
```

AST · строки 124–129

```
125 Инициализирует — : Table(MakeShared<FTable>()) , ColumnBeingSorted(GetDefaultColumnBeingSorted()) , ColumnSortMode(GetDefaultColumnSortMode())
128 Пустое тело функции.
```

<a id="sym-980227"></a>

## UE::Insights::TimingProfiler::STimerTreeView::~STimerTreeView

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimerTreeView.cpp, строка 133 · function

```
UE::Insights::TimingProfiler::STimerTreeView::~STimerTreeView()
```

Передаёт управление FTimerTreeViewCommands::Unregister без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 133–136

```
135 Вызывает FTimerTreeViewCommands::Unregister()
```

<a id="sym-980228"></a>

## UE::Insights::TimingProfiler::STimerTreeView::InitCommandList

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimerTreeView.cpp, строка 140 · function

```
void UE::Insights::TimingProfiler::STimerTreeView::InitCommandList()
```

AST · строки 140–151

```
142 Вызывает FTimerTreeViewCommands::Register()
143 Записывает в CommandList значение MakeShared<FUICommandList>()
144 Вызывает CommandList->MapAction(FTimerTreeViewCommands::Get().Command_CopyToClipboard, FExecuteAction::CreateSP(this, &STimerTreeView::ContextMenu_CopyToClipboard_Execute), FCanExecuteAction::CreateSP(this, &STimerTreeView::ContextMenu_CopyToClipboard_CanExecute))
145 Вызывает CommandList->MapAction(FTimerTreeViewCommands::Get().Command_CopyNameToClipboard, FExecuteAction::CreateSP(this, &STimerTreeView::ContextMenu_CopyTimerNameToClipboard_Execute), FCanExecuteAction::CreateSP(this, &STimerTreeView::ContextMenu_CopyTimerNameToClipboard_CanExecute))
146 Вызывает CommandList->MapAction(FTimerTreeViewCommands::Get().Command_OpenSource, FExecuteAction::CreateSP(this, &STimerTreeView::ContextMenu_OpenSource_Execute), FCanExecuteAction::CreateSP(this, &STimerTreeView::ContextMenu_OpenSource_CanExecute))
147 Вызывает CommandList->MapAction(FTimerTreeViewCommands::Get().Command_FindMaxInstance, FExecuteAction::CreateSP(this, &STimerTreeView::ContextMenu_FindInstance_Execute, ESelectEventType::Max), FCanExecuteAction::CreateSP(this, &STimerTreeView::ContextMenu_FindInstance_CanExecute))
148 Вызывает CommandList->MapAction(FTimerTreeViewCommands::Get().Command_FindMinInstance, FExecuteAction::CreateSP(this, &STimerTreeView::ContextMenu_FindInstance_Execute, ESelectEventType::Min), FCanExecuteAction::CreateSP(this, &STimerTreeView::ContextMenu_FindInstance_CanExecute))
149 Вызывает CommandList->MapAction(FTimerTreeViewCommands::Get().Command_FindMaxInstanceInSelection, FExecuteAction::CreateSP(this, &STimerTreeView::ContextMenu_FindInstanceInSelection_Execute, ESelectEventType::Max), FCanExecuteAction::CreateSP(this, &STimerTreeView::ContextMenu_FindInstanceInSelection_CanExecute))
150 Вызывает CommandList->MapAction(FTimerTreeViewCommands::Get().Command_FindMinInstanceInSelection, FExecuteAction::CreateSP(this, &STimerTreeView::ContextMenu_FindInstanceInSelection_Execute, ESelectEventType::Min), FCanExecuteAction::CreateSP(this, &STimerTreeView::ContextMenu_FindInstanceInSelection_CanExecute))
```

<a id="sym-980229"></a>

## UE::Insights::TimingProfiler::STimerTreeView::Construct

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimerTreeView.cpp, строка 156 · function

```
BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION void UE::Insights::TimingProfiler::STimerTreeView::Construct(const FArguments & InArgs,const FText & InViewName,ETreeType InTreeType)
```

AST · строки 156–262

```
158 Записывает в ViewName значение InViewName
159 Записывает в TreeType значение InTreeType
161 Объявляет — TSharedRef<FTimerButterflyAggregator> TimerButterflyAggregator = FTimingProfilerManager::Get()->GetTimerButterflyAggregator();
163 Вызывает SAssignNew(ExternalScrollbar, SScrollBar) .AlwaysShowScrollbar(true)
166 Операция — ChildSlot [ SNew(SVerticalBox) // Tree view + SVerticalBox::Slot() .FillHeight(1.0f) .Padding(0.0f) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .FillWidth(1.0f) .Padding(0.0f) [ SNew(SOverlay) + SOverlay::Slot() .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) [ SAssignNew(TreeView, STreeView<FTimerNodePtr>) .ExternalScrollbar(ExternalScrollbar) .SelectionMode(ESelectionMode::Multi) .TreeItemsSource(&TreeNodes) .OnGetChildren(this, &STimerTreeView::TreeView_OnGetChildren) .OnGenerateRow(this, &STimerTreeView::TreeView_OnGenerateRow) //.OnSelectionChanged(this, &STimerTreeView::TreeView_OnSelectionChanged) //.OnMouseButtonDoubleClick(this, &STimerTreeView::TreeView_OnMouseButtonDoubleClick) .OnContextMenuOpening(FOnContextMenuOpening::CreateSP(this, &STimerTreeView::TreeView_GetMenuContent)) .HeaderRow ( SAssignNew(TreeViewHeaderRow, SHeaderRow) .Visibility(EVisibility::Visible) ) ] + SOverlay::Slot() .HAlign(HAlign_Right) .VAlign(VAlign_Bottom) .Padding(16.0f) [ SAssignNew(AsyncOperationStatus, SAsyncOperationStatus, TimerButterflyAggregator) ] ] + SHorizontalBox::Slot() .AutoWidth() .Padding(0.0f) [ SNew(SBox) .WidthOverride(FOptionalSize(13.0f)) [ ExternalScrollbar.ToSharedRef() ] ] ] // Status bar + SVerticalBox::Slot() .AutoHeight() .Padding(0.0f) [ SNew(SBorder) .BorderImage(FAppStyle::Get().GetBrush("WhiteBrush")) .BorderBackgroundColor(FLinearColor(0.05f, 0.1f, 0.2f, 1.0f)) .HAlign(HAlign_Center) [ SNew(STextBlock) .Margin(FMargin(4.0f, 1.0f, 4.0f, 1.0f)) .Text(LOCTEXT("SelectionWarning", "Please select a time range and a timer!")) .ColorAndOpacity(FLinearColor(1.0f, 0.75f, 0.5f, 1.0f)) .Visibility_Lambda([]() { TSharedPtr<FTimingProfilerManager> TimingProfilerManager = FTimingProfilerManager::Get(); if (!TimingProfilerManager.IsValid()) { return EVisibility::Collapsed; } TSharedRef<FTimerButterflyAggregator> Aggregator = TimingProfilerManager->GetTimerButterflyAggregator(); if (Aggregator->IsRunning()) { return EVisibility::Collapsed; } return !TimingProfilerManager->IsValidTimeSelection() || !TimingProfilerManager->IsValidSelectedTimer() ? EVisibility::Visible : EVisibility::Collapsed; }) ] ] ]
257 Вызывает InitializeAndShowHeaderColumns()
259 Вызывает CreateSortings()
261 Вызывает InitCommandList()
```

<a id="sym-980230"></a>

## UE::Insights::TimingProfiler::STimerTreeView::Construct::__anonaa3ff8530102

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimerTreeView.cpp, строка 239 · function

```
UE::Insights::TimingProfiler::STimerTreeView::Construct::__anonaa3ff8530102()
```

Лямбда AST · строки 239–252

```
238 Захват лямбды — []
240 Объявляет — TSharedPtr<FTimingProfilerManager> TimingProfilerManager = FTimingProfilerManager::Get();
241 Если (!TimingProfilerManager.IsValid())
243   Возвращает EVisibility::Collapsed
245 Объявляет — TSharedRef<FTimerButterflyAggregator> Aggregator = TimingProfilerManager->GetTimerButterflyAggregator();
246 Если (Aggregator->IsRunning())
248   Возвращает EVisibility::Collapsed
250 Возвращает !TimingProfilerManager->IsValidTimeSelection() || !TimingProfilerManager->IsValidSelectedTimer() ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-980231"></a>

## UE::Insights::TimingProfiler::STimerTreeView::TreeView_GetMenuContent

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimerTreeView.cpp, строка 267 · function

```
END_SLATE_FUNCTION_BUILD_OPTIMIZATION TSharedPtr<SWidget> UE::Insights::TimingProfiler::STimerTreeView::TreeView_GetMenuContent()
```

AST · строки 267–477

```
269 Объявляет — int32 NumSelectedNodes = TreeView->GetNumItemsSelected();
270 Объявляет — FTimerNodePtr SingleSelectedNode = nullptr;
271 Объявляет — bool bIsValidNode = false;
273 Если (NumSelectedNodes == 1)
275   Объявляет — TArray<FTimerNodePtr> SelectedNodes = TreeView->GetSelectedItems();
276   Вызывает check(SelectedNodes.Num() == 1)
277   Записывает в SingleSelectedNode значение SelectedNodes[0]
278   Если (SingleSelectedNode.IsValid())
280     Записывает в bIsValidNode значение (SingleSelectedNode->GetType() != ETimerNodeType::Group)
282   Иначе
284     Записывает в NumSelectedNodes значение 0
288 Объявляет — FText SelectionStr;
289 Если (NumSelectedNodes == 0)
291   Записывает в SelectionStr значение LOCTEXT("NothingSelected", "Nothing selected")
293 Иначе
293   Если (NumSelectedNodes == 1)
295     Вызывает check(SingleSelectedNode.IsValid())
296     Объявляет — FString ItemName = SingleSelectedNode->GetDisplayName().ToString();
297     Объявляет — const int32 MaxStringLen = 64;
298     Если (ItemName.Len() > MaxStringLen)
300       Записывает в ItemName значение ItemName.Left(MaxStringLen) + TEXT("...")
302     Записывает в SelectionStr значение FText::FromString(ItemName)
304   Иначе
306     Записывает в SelectionStr значение FText::Format(LOCTEXT("MultipleSelection_Fmt", "{0} selected items"), FText::AsNumber(NumSelectedNodes))
309 Объявляет — const bool bShouldCloseWindowAfterMenuSelection = true;
310 Объявляет — FMenuBuilder MenuBuilder(bShouldCloseWindowAfterMenuSelection, CommandList.ToSharedRef());
313 Вызывает MenuBuilder.BeginSection("Selection", LOCTEXT("ContextMenu_Section_Selection", "Selection"))
315 Операция — struct FLocal { static bool ReturnFalse() { return false; } }
323 Объявляет — FUIAction DummyUIAction;
324 Записывает в DummyUIAction.CanExecuteAction значение FCanExecuteAction::CreateStatic(&FLocal::ReturnFalse)
325 Вызывает MenuBuilder.AddMenuEntry ( SelectionStr, LOCTEXT("ContextMenu_Selection", "Currently selected items"), FSlateIcon(), DummyUIAction, NAME_None, EUserInterfaceActionType::Button )
335 Вызывает MenuBuilder.EndSection()
338 Вызывает MenuBuilder.BeginSection("TimerOptions", LOCTEXT("ContextMenu_Section_TimerOptions", "Timer Options"))
340 Объявляет — auto CanExecute = [this, bIsValidNode]() { return bIsValidNode && GetTimingView().IsValid(); };
347 Объявляет — FUIAction Action_ToggleHighlight;
348 Записывает в Action_ToggleHighlight.CanExecuteAction значение FCanExecuteAction::CreateLambda(CanExecute)
349 Записывает в Action_ToggleHighlight.ExecuteAction значение FExecuteAction::CreateSP(this, &STimerTreeView::ToggleTimingViewEventFilter, SingleSelectedNode)
351 Объявляет — TSharedPtr<STimingView> TimingView = GetTimingView();
353 Если (bIsValidNode && TimingView.IsValid() && TimingView->IsFilterByEventType(SingleSelectedNode->GetTimerId()))
357   Вызывает MenuBuilder.AddMenuEntry ( LOCTEXT("ContextMenu_StopHighlightEvent", "Stop Highlighting Event"), LOCTEXT("ContextMenu_StopHighlightEvent_Desc", "Stops highlighting timing event instances for the selected timer."), FSlateIcon(FAppStyle::Get().GetStyleSetName(), "Icons.Visible"), Action_ToggleHighlight, NAME_None, EUserInterfaceActionType::Button )
367 Иначе
369   Вызывает MenuBuilder.AddMenuEntry ( LOCTEXT("ContextMenu_HighlightEvent", "Highlight Event"), LOCTEXT("ContextMenu_HighlightEvent_Desc", "Highlights all timing event instances for the selected timer."), FSlateIcon(FAppStyle::Get().GetStyleSetName(), "Icons.Visible"), Action_ToggleHighlight, NAME_None, EUserInterfaceActionType::Button )
381 Вызывает MenuBuilder.AddSubMenu ( LOCTEXT("ContextMenu_PlotTimer_SubMenu", "Plot Timer"), LOCTEXT("ContextMenu_PlotTimer_SubMenu_Desc", "Options to add the timer series to graph or frame tracks."), FNewMenuDelegate::CreateSP(this, &STimerTreeView::TreeView_BuildPlotTimerMenu), false, FSlateIcon(FAppStyle::Get().GetStyleSetName(), "Icons.AddGraphSeries") )
390 Вызывает MenuBuilder.AddSubMenu ( LOCTEXT("ContextMenu_FindInstance_SubMenu", "Find Instance"), LOCTEXT("ContextMenu_PlotInstance_SubMenu_Desc", "Find the instance of this timer with the minimum or maximum duration."), FNewMenuDelegate::CreateSP(this, &STimerTreeView::TreeView_FindMenu), false, FSlateIcon(FAppStyle::Get().GetStyleSetName(), "Icons.FindInstance") )
401 Объявляет — ISourceCodeAccessModule& SourceCodeAccessModule = FModuleManager::LoadModuleChecked<ISourceCodeAccessModule>("SourceCodeAccess");
402 Объявляет — ISourceCodeAccessor& SourceCodeAccessor = SourceCodeAccessModule.GetAccessor();
404 Объявляет — FString File;
405 Объявляет — uint32 Line = 0;
406 Объявляет — bool bIsValidSource = bIsValidNode && SingleSelectedNode->GetSourceFileAndLine(File, Line);
407 Объявляет — FString UsablePath;
408 Объявляет — const bool bPathExists = FInsightsManager::Get()->GetSourceFilePathHelper().GetUsableFilePath(File, UsablePath);
410 Объявляет — FText ItemLabel;
411 Объявляет — FText ItemToolTip;
413 Если (SourceCodeAccessor.CanAccessSourceCode())
415   Записывает в ItemLabel значение FText::Format(LOCTEXT("ContextMenu_OpenSource", "Open Source in {0}"), SourceCodeAccessor.GetNameText())
416   Если (bIsValidSource)
418     Записывает в ItemToolTip значение FText::Format(LOCTEXT("ContextMenu_OpenSource_Desc1", "Opens the source file of the selected timer in {0}.\n{1} ({2})"), SourceCodeAccessor.GetNameText(), FText::FromString(UsablePath), FText::AsNumber(Line, &FNumberFormattingOptions::DefaultNoGrouping()))
423   Иначе
425     Записывает в ItemToolTip значение FText::Format(LOCTEXT("ContextMenu_OpenSource_Desc2", "Opens the source file of the selected timer in {0}."), SourceCodeAccessor.GetNameText())
429 Иначе
431   Записывает в ItemLabel значение LOCTEXT("ContextMenu_OpenSourceNA", "Open Source")
432   Если (bIsValidSource)
434     Записывает в ItemToolTip значение FText::Format(LOCTEXT("ContextMenu_OpenSourceNA_Desc1", "{0} ({1})\nSource Code Accessor is not available."), FText::FromString(UsablePath), FText::AsNumber(Line, &FNumberFormattingOptions::DefaultNoGrouping()))
438   Иначе
440     Записывает в ItemToolTip значение LOCTEXT("ContextMenu_OpenSourceNA_Desc2", "Source Code Accessor is not available.")
444 Вызывает MenuBuilder.AddMenuEntry( FTimerTreeViewCommands::Get().Command_OpenSource, NAME_None, ItemLabel, ItemToolTip, FSlateIcon(SourceCodeAccessor.GetStyleSet(), SourceCodeAccessor.GetOpenIconName()))
452 Вызывает MenuBuilder.EndSection()
454 Вызывает MenuBuilder.BeginSection("Misc", LOCTEXT("ContextMenu_Section_Misc", "Miscellaneous"))
456 Вызывает MenuBuilder.AddMenuEntry ( FTimerTreeViewCommands::Get().Command_CopyToClipboard, NAME_None, TAttribute<FText>(), TAttribute<FText>(), FSlateIcon(FAppStyle::Get().GetStyleSetName(), "GenericCommands.Copy") )
465 Вызывает MenuBuilder.AddMenuEntry ( FTimerTreeViewCommands::Get().Command_CopyNameToClipboard, NAME_None, TAttribute<FText>(), TAttribute<FText>(), FSlateIcon(FAppStyle::Get().GetStyleSetName(), "GenericCommands.Copy") )
474 Вызывает MenuBuilder.EndSection()
476 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-980232"></a>

## UE::Insights::TimingProfiler::STimerTreeView::TreeView_GetMenuContent::FLocal::ReturnFalse

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimerTreeView.cpp, строка 317 · function

```
bool UE::Insights::TimingProfiler::STimerTreeView::TreeView_GetMenuContent::FLocal::ReturnFalse()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 317–320

```
319 Возвращает false
```

<a id="sym-980233"></a>

## UE::Insights::TimingProfiler::STimerTreeView::TreeView_GetMenuContent::__anonaa3ff8530202

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimerTreeView.cpp, строка 341 · function

```
UE::Insights::TimingProfiler::STimerTreeView::TreeView_GetMenuContent::__anonaa3ff8530202()
```

Лямбда AST · строки 341–343

```
340 Захват лямбды — [this, bIsValidNode]
342 Возвращает bIsValidNode && GetTimingView().IsValid()
```

<a id="sym-980234"></a>

## UE::Insights::TimingProfiler::STimerTreeView::TreeView_BuildSortByMenu

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimerTreeView.cpp, строка 481 · function

```
void UE::Insights::TimingProfiler::STimerTreeView::TreeView_BuildSortByMenu(FMenuBuilder & MenuBuilder)
```

AST · строки 481–546

```
483 Вызывает MenuBuilder.BeginSection("SortColumn", LOCTEXT("ContextMenu_Section_SortColumn", "Sort Column"))
485 Перебор — for (const TSharedRef<FTableColumn>& ColumnRef : Table->GetColumns())
487   Объявляет — const FTableColumn& Column = *ColumnRef;
489   Если (Column.IsVisible() && Column.CanBeSorted())
491     Объявляет — FUIAction Action_SortByColumn ( FExecuteAction::CreateSP(this, &STimerTreeView::ContextMenu_SortByColumn_Execute, Column.GetId()), FCanExecuteAction::CreateSP(this, &STimerTreeView::ContextMenu_SortByColumn_CanExecute, Column.GetId()), FIsActionChecked::CreateSP(this, &STimerTreeView::ContextMenu_SortByColumn_IsChecked, Column.GetId()) );
497     Вызывает MenuBuilder.AddMenuEntry ( Column.GetTitleName(), Column.GetDescription(), FSlateIcon(), Action_SortByColumn, NAME_None, EUserInterfaceActionType::RadioButton )
509 Вызывает MenuBuilder.EndSection()
511 Вызывает MenuBuilder.BeginSection("SortMode", LOCTEXT("ContextMenu_Section_SortMode", "Sort Mode"))
513 Объявляет — FUIAction Action_SortAscending ( FExecuteAction::CreateSP(this, &STimerTreeView::ContextMenu_SortMode_Execute, EColumnSortMode::Ascending), FCanExecuteAction::CreateSP(this, &STimerTreeView::ContextMenu_SortMode_CanExecute, EColumnSortMode::Ascending), FIsActionChecked::CreateSP(this, &STimerTreeView::ContextMenu_SortMode_IsChecked, EColumnSortMode::Ascending) );
519 Вызывает MenuBuilder.AddMenuEntry ( LOCTEXT("ContextMenu_SortAscending", "Sort Ascending"), LOCTEXT("ContextMenu_SortAscending_Desc", "Sorts ascending."), FSlateIcon(FAppStyle::Get().GetStyleSetName(), "Icons.SortUp"), Action_SortAscending, NAME_None, EUserInterfaceActionType::RadioButton )
529 Объявляет — FUIAction Action_SortDescending ( FExecuteAction::CreateSP(this, &STimerTreeView::ContextMenu_SortMode_Execute, EColumnSortMode::Descending), FCanExecuteAction::CreateSP(this, &STimerTreeView::ContextMenu_SortMode_CanExecute, EColumnSortMode::Descending), FIsActionChecked::CreateSP(this, &STimerTreeView::ContextMenu_SortMode_IsChecked, EColumnSortMode::Descending) );
535 Вызывает MenuBuilder.AddMenuEntry ( LOCTEXT("ContextMenu_SortDescending", "Sort Descending"), LOCTEXT("ContextMenu_SortDescending_Desc", "Sorts descending."), FSlateIcon(FAppStyle::Get().GetStyleSetName(), "Icons.SortDown"), Action_SortDescending, NAME_None, EUserInterfaceActionType::RadioButton )
545 Вызывает MenuBuilder.EndSection()
```

<a id="sym-980235"></a>

## UE::Insights::TimingProfiler::STimerTreeView::TreeView_BuildViewColumnMenu

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimerTreeView.cpp, строка 550 · function

```
void UE::Insights::TimingProfiler::STimerTreeView::TreeView_BuildViewColumnMenu(FMenuBuilder & MenuBuilder)
```

AST · строки 550–576

```
552 Вызывает MenuBuilder.BeginSection("Columns", LOCTEXT("ContextMenu_Section_Columns", "Columns"))
554 Перебор — for (const TSharedRef<FTableColumn>& ColumnRef : Table->GetColumns())
556   Объявляет — const FTableColumn& Column = *ColumnRef;
558   Объявляет — FUIAction Action_ToggleColumn ( FExecuteAction::CreateSP(this, &STimerTreeView::ToggleColumnVisibility, Column.GetId()), FCanExecuteAction::CreateSP(this, &STimerTreeView::CanToggleColumnVisibility, Column.GetId()), FIsActionChecked::CreateSP(this, &STimerTreeView::IsColumnVisible, Column.GetId()) );
564   Вызывает MenuBuilder.AddMenuEntry ( Column.GetTitleName(), Column.GetDescription(), FSlateIcon(), Action_ToggleColumn, NAME_None, EUserInterfaceActionType::ToggleButton )
575 Вызывает MenuBuilder.EndSection()
```

<a id="sym-980236"></a>

## UE::Insights::TimingProfiler::STimerTreeView::TreeView_BuildPlotTimerMenu

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimerTreeView.cpp, строка 580 · function

```
void UE::Insights::TimingProfiler::STimerTreeView::TreeView_BuildPlotTimerMenu(FMenuBuilder & MenuBuilder)
```

AST · строки 580–773

```
582 Вызывает MenuBuilder.SetSearchable(false)
584 Объявляет — FTimerNodePtr SelectedNode = GetSingleSelectedTimerNode();
585 Объявляет — const bool bIsValidNode = SelectedNode.IsValid() && SelectedNode->GetType() != ETimerNodeType::Group;
587 Объявляет — auto CanExecuteAddToGraphTrack = [this, bIsValidNode]() { return bIsValidNode && GetTimingView().IsValid(); };
592 Объявляет — auto CanExecuteAddToFramesTrack = [this, bIsValidNode]() { return bIsValidNode && GetFrameTrack().IsValid(); };
597 Вызывает MenuBuilder.BeginSection("Instance", LOCTEXT("Plot_Series_Instance_Section", "Instance"))
601 Объявляет — FUIAction Action_ToggleTimerInGraphTrack;
602 Записывает в Action_ToggleTimerInGraphTrack.CanExecuteAction значение FCanExecuteAction::CreateLambda(CanExecuteAddToGraphTrack)
603 Записывает в Action_ToggleTimerInGraphTrack.ExecuteAction значение FExecuteAction::CreateSP(this, &STimerTreeView::ToggleTimingViewMainGraphEventInstanceSeries, SelectedNode)
605 Если (bIsValidNode && IsInstanceSeriesInTimingViewMainGraph(SelectedNode))
608   Вызывает MenuBuilder.AddMenuEntry ( LOCTEXT("ContextMenu_RemoveFromGraphTrack", "Remove instance series from graph track"), LOCTEXT("ContextMenu_RemoveFromGraphTrack_Desc", "Removes the series containing event instances of the selected timer from the Main Graph track."), FSlateIcon(FInsightsStyle::GetStyleSetName(), "Icons.RemoveGraphSeries"), Action_ToggleTimerInGraphTrack, NAME_None, EUserInterfaceActionType::Button )
618 Иначе
620   Вызывает MenuBuilder.AddMenuEntry ( LOCTEXT("ContextMenu_AddToGraphTrack", "Add instance series to graph track"), LOCTEXT("ContextMenu_AddToGraphTrack_Desc", "Adds a series containing event instances of the selected timer to the Main Graph track."), FSlateIcon(FInsightsStyle::GetStyleSetName(), "Icons.AddGraphSeries"), Action_ToggleTimerInGraphTrack, NAME_None, EUserInterfaceActionType::Button )
632 Вызывает MenuBuilder.EndSection()
634 Вызывает MenuBuilder.BeginSection("Game Frame", LOCTEXT("Plot_Series_GameFrame_Section", "Game Frame"))
638 Объявляет — FUIAction Action_ToggleFrameStatsTimerInGraphTrack;
639 Записывает в Action_ToggleFrameStatsTimerInGraphTrack.CanExecuteAction значение FCanExecuteAction::CreateLambda(CanExecuteAddToGraphTrack)
640 Записывает в Action_ToggleFrameStatsTimerInGraphTrack.ExecuteAction значение FExecuteAction::CreateSP(this, &STimerTreeView::ToggleTimingViewMainGraphEventFrameStatsSeries, SelectedNode, ETraceFrameType::TraceFrameType_Game)
642 Если (bIsValidNode && IsFrameStatsSeriesInTimingViewMainGraph(SelectedNode, ETraceFrameType::TraceFrameType_Game))
645   Вызывает MenuBuilder.AddMenuEntry ( LOCTEXT("ContextMenu_RemoveGameFrameStatsFromGraphTrack", "Remove game frame stats series from graph track"), LOCTEXT("ContextMenu_RemoveGameFrameStatsFromGraphTrack_Desc", "Remove the game frame stats series for this timer."), FSlateIcon(FInsightsStyle::GetStyleSetName(), "Icons.RemoveGraphSeries"), Action_ToggleFrameStatsTimerInGraphTrack, NAME_None, EUserInterfaceActionType::Button )
655 Иначе
657   Вызывает MenuBuilder.AddMenuEntry ( LOCTEXT("ContextMenu_AddGameFrameStatsSeriesToGraphTrack", "Add game frame stats series to graph track"), LOCTEXT("ContextMenu_AddGameFrameStatsSeriesToGraphTrack_Desc", "Adds a game frame stats series for this timer. Each data entry is computed as the sum of all instances of this timer in a game frame."), FSlateIcon(FInsightsStyle::GetStyleSetName(), "Icons.AddGraphSeries"), Action_ToggleFrameStatsTimerInGraphTrack, NAME_None, EUserInterfaceActionType::Button )
671 Объявляет — FUIAction Action_ToggleFrameStatsTimerInFrameTrack;
672 Записывает в Action_ToggleFrameStatsTimerInFrameTrack.CanExecuteAction значение FCanExecuteAction::CreateLambda(CanExecuteAddToFramesTrack)
673 Записывает в Action_ToggleFrameStatsTimerInFrameTrack.ExecuteAction значение FExecuteAction::CreateSP(this, &STimerTreeView::ToggleFrameTrackSeries, SelectedNode, ETraceFrameType::TraceFrameType_Game)
675 Если (bIsValidNode && IsSeriesInFrameTrack(SelectedNode, ETraceFrameType::TraceFrameType_Game))
678   Вызывает MenuBuilder.AddMenuEntry ( LOCTEXT("ContextMenu_RemoveGameFrameStatsSeriesFromFrameTrack", "Remove game frame stats series from frame track"), LOCTEXT("ContextMenu_RemoveGameFrameStatsSeriesFromFrameTrack_Desc", "Remove the game frame stats series for this timer from the frame track."), FSlateIcon(FInsightsStyle::GetStyleSetName(), "Icons.RemoveGraphSeries"), Action_ToggleFrameStatsTimerInFrameTrack, NAME_None, EUserInterfaceActionType::Button )
688 Иначе
690   Вызывает MenuBuilder.AddMenuEntry ( LOCTEXT("ContextMenu_AddGameFrameStatsSeriesToFrameTrack", "Add game frame stats series to the frame track"), LOCTEXT("ContextMenu_AddGameFrameStatsSeriesToFrameTrack_Desc", "Adds a game frame stats series for this timer to the frame track. Each data entry is computed as the sum of all instances of this timer in a game frame."), FSlateIcon(FInsightsStyle::GetStyleSetName(), "Icons.AddGraphSeries"), Action_ToggleFrameStatsTimerInFrameTrack, NAME_None, EUserInterfaceActionType::Button )
702 Вызывает MenuBuilder.EndSection()
704 Вызывает MenuBuilder.BeginSection("Rendering Frame", LOCTEXT("Plot_Series_RenderingFrame_Section", "Rendering frame"))
708 Объявляет — FUIAction Action_ToggleFrameStatsTimerInGraphTrack;
709 Записывает в Action_ToggleFrameStatsTimerInGraphTrack.CanExecuteAction значение FCanExecuteAction::CreateLambda(CanExecuteAddToGraphTrack)
710 Записывает в Action_ToggleFrameStatsTimerInGraphTrack.ExecuteAction значение FExecuteAction::CreateSP(this, &STimerTreeView::ToggleTimingViewMainGraphEventFrameStatsSeries, SelectedNode, ETraceFrameType::TraceFrameType_Rendering)
712 Если (bIsValidNode && IsFrameStatsSeriesInTimingViewMainGraph(SelectedNode, ETraceFrameType::TraceFrameType_Rendering))
715   Вызывает MenuBuilder.AddMenuEntry ( LOCTEXT("ContextMenu_RemoveRenderingFrameStatsFromGraphTrack", "Remove rendering frame stats series from graph track"), LOCTEXT("ContextMenu_RemoveRenderingFrameStatsFromGraphTrack_Desc", "Remove the rendering frame stats series for this timer."), FSlateIcon(FInsightsStyle::GetStyleSetName(), "Icons.RemoveGraphSeries"), Action_ToggleFrameStatsTimerInGraphTrack, NAME_None, EUserInterfaceActionType::Button )
725 Иначе
727   Вызывает MenuBuilder.AddMenuEntry ( LOCTEXT("ContextMenu_AddRenderingFrameStatsSeriesToGraphTrack", "Add rendering frame stats series to graph track"), LOCTEXT("ContextMenu_AddRenderingFrameStatsSeriesToGraphTrack_Desc", "Adds a rendering frame stats series for this timer. Each data entry is computed as the sum of all instances of this timer in a rendering frame."), FSlateIcon(FInsightsStyle::GetStyleSetName(), "Icons.AddGraphSeries"), Action_ToggleFrameStatsTimerInGraphTrack, NAME_None, EUserInterfaceActionType::Button )
741 Объявляет — FUIAction Action_ToggleFrameStatsTimerInFrameTrack;
742 Записывает в Action_ToggleFrameStatsTimerInFrameTrack.CanExecuteAction значение FCanExecuteAction::CreateLambda(CanExecuteAddToFramesTrack)
743 Записывает в Action_ToggleFrameStatsTimerInFrameTrack.ExecuteAction значение FExecuteAction::CreateSP(this, &STimerTreeView::ToggleFrameTrackSeries, SelectedNode, ETraceFrameType::TraceFrameType_Rendering)
745 Если (bIsValidNode && IsSeriesInFrameTrack(SelectedNode, ETraceFrameType::TraceFrameType_Rendering))
748   Вызывает MenuBuilder.AddMenuEntry ( LOCTEXT("ContextMenu_RemoveRenderingFrameStatsFromFrameTrac", "Remove rendering frame stats series from frame track"), LOCTEXT("ContextMenu_RemoveRenderingFrameStatsFromFrameTrack_Desc", "Remove the rendering frame stats series for this timer from the frame track."), FSlateIcon(FInsightsStyle::GetStyleSetName(), "Icons.RemoveGraphSeries"), Action_ToggleFrameStatsTimerInFrameTrack, NAME_None, EUserInterfaceActionType::Button )
758 Иначе
760   Вызывает MenuBuilder.AddMenuEntry ( LOCTEXT("ContextMenu_AddRenderingFrameStatsSeriesToFrameTrack", "Add rendering frame stats series to the frame track"), LOCTEXT("ContextMenu_AddRenderingFrameStatsSeriesToFrameTrack_Desc", "Adds a rendering frame stats series for this timer to the frame track. Each data entry is computed as the sum of all instances of this timer in a rendering frame."), FSlateIcon(FInsightsStyle::GetStyleSetName(), "Icons.AddGraphSeries"), Action_ToggleFrameStatsTimerInFrameTrack, NAME_None, EUserInterfaceActionType::Button )
772 Вызывает MenuBuilder.EndSection()
```

<a id="sym-980237"></a>

## UE::Insights::TimingProfiler::STimerTreeView::TreeView_BuildPlotTimerMenu::__anonaa3ff8530302

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimerTreeView.cpp, строка 588 · function

```
UE::Insights::TimingProfiler::STimerTreeView::TreeView_BuildPlotTimerMenu::__anonaa3ff8530302()
```

Лямбда AST · строки 588–590

```
587 Захват лямбды — [this, bIsValidNode]
589 Возвращает bIsValidNode && GetTimingView().IsValid()
```

<a id="sym-980238"></a>

## UE::Insights::TimingProfiler::STimerTreeView::TreeView_BuildPlotTimerMenu::__anonaa3ff8530402

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimerTreeView.cpp, строка 593 · function

```
UE::Insights::TimingProfiler::STimerTreeView::TreeView_BuildPlotTimerMenu::__anonaa3ff8530402()
```

Лямбда AST · строки 593–595

```
592 Захват лямбды — [this, bIsValidNode]
594 Возвращает bIsValidNode && GetFrameTrack().IsValid()
```

<a id="sym-980239"></a>

## UE::Insights::TimingProfiler::STimerTreeView::TreeView_FindMenu

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimerTreeView.cpp, строка 777 · function

```
void UE::Insights::TimingProfiler::STimerTreeView::TreeView_FindMenu(FMenuBuilder & MenuBuilder)
```

AST · строки 777–818

```
779 Вызывает MenuBuilder.SetSearchable(false)
781 Вызывает MenuBuilder.AddMenuEntry ( FTimerTreeViewCommands::Get().Command_FindMaxInstance, NAME_None, TAttribute<FText>(), TAttribute<FText>(), FSlateIcon(FAppStyle::Get().GetStyleSetName(), "Icons.FindMaxInstance") )
790 Вызывает MenuBuilder.AddMenuEntry ( FTimerTreeViewCommands::Get().Command_FindMinInstance, NAME_None, TAttribute<FText>(), TAttribute<FText>(), FSlateIcon(FAppStyle::Get().GetStyleSetName(), "Icons.FindMinInstance") )
799 Вызывает MenuBuilder.AddMenuSeparator()
801 Вызывает MenuBuilder.AddMenuEntry ( FTimerTreeViewCommands::Get().Command_FindMaxInstanceInSelection, NAME_None, TAttribute<FText>(), TAttribute<FText>(), FSlateIcon(FAppStyle::Get().GetStyleSetName(), "Icons.FindMaxInstance") )
810 Вызывает MenuBuilder.AddMenuEntry ( FTimerTreeViewCommands::Get().Command_FindMinInstanceInSelection, NAME_None, TAttribute<FText>(), TAttribute<FText>(), FSlateIcon(FAppStyle::Get().GetStyleSetName(), "Icons.FindMinInstance") )
```

<a id="sym-980240"></a>

## UE::Insights::TimingProfiler::STimerTreeView::InitializeAndShowHeaderColumns

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimerTreeView.cpp, строка 822 · function

```
void UE::Insights::TimingProfiler::STimerTreeView::InitializeAndShowHeaderColumns()
```

AST · строки 822–853

```
825 Объявляет — TArray<TSharedRef<FTableColumn>> Columns;
826 Если (TreeType == ETreeType::Callers)
828   Вызывает FTimersViewColumnFactory::CreateCallersViewColumns(Columns)
830 Иначе
830   Если (TreeType == ETreeType::Callees)
832     Вызывает FTimersViewColumnFactory::CreateCalleesViewColumns(Columns)
834   Иначе
836     Вызывает FTimersViewColumnFactory::CreateTimersViewColumns(Columns)
838 Если (ensure(Columns.Num() > 0 && Columns[0]->IsHierarchy()))
840   Вызывает Columns[0]->SetShortName(ViewName)
841   Вызывает Columns[0]->SetTitleName(ViewName)
843 Вызывает Table->SetColumns(Columns)
846 Перебор — for (const TSharedRef<FTableColumn>& ColumnRef : Table->GetColumns())
848   Если (ColumnRef->ShouldBeVisible())
850     Вызывает ShowColumn(ColumnRef->GetId())
```

<a id="sym-980241"></a>

## UE::Insights::TimingProfiler::STimerTreeView::GetColumnHeaderText

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimerTreeView.cpp, строка 857 · function

```
FText UE::Insights::TimingProfiler::STimerTreeView::GetColumnHeaderText(const FName ColumnId) const
```

AST · строки 857–861

```
859 Объявляет — const FTableColumn& Column = *Table->FindColumnChecked(ColumnId);
860 Возвращает Column.GetShortName()
```

<a id="sym-980242"></a>

## UE::Insights::TimingProfiler::STimerTreeView::TreeViewHeaderRow_GenerateColumnMenu

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimerTreeView.cpp, строка 865 · function

```
TSharedRef<SWidget> UE::Insights::TimingProfiler::STimerTreeView::TreeViewHeaderRow_GenerateColumnMenu(const FTableColumn & Column)
```

AST · строки 865–980

```
867 Объявляет — const bool bShouldCloseWindowAfterMenuSelection = true;
868 Объявляет — FMenuBuilder MenuBuilder(bShouldCloseWindowAfterMenuSelection, NULL);
870 Вызывает MenuBuilder.BeginSection("Sorting", LOCTEXT("ContextMenu_Section_Sorting", "Sorting"))
872 Если (Column.CanBeSorted())
874   Объявляет — FUIAction Action_SortAscending ( FExecuteAction::CreateSP(this, &STimerTreeView::HeaderMenu_SortMode_Execute, Column.GetId(), EColumnSortMode::Ascending), FCanExecuteAction::CreateSP(this, &STimerTreeView::HeaderMenu_SortMode_CanExecute, Column.GetId(), EColumnSortMode::Ascending), FIsActionChecked::CreateSP(this, &STimerTreeView::HeaderMenu_SortMode_IsChecked, Column.GetId(), EColumnSortMode::Ascending) );
880   Вызывает MenuBuilder.AddMenuEntry ( FText::Format(LOCTEXT("ContextMenu_SortAscending_Fmt", "Sort Ascending (by {0})"), Column.GetTitleName()), FText::Format(LOCTEXT("ContextMenu_SortAscending_Desc_Fmt", "Sorts ascending by {0}."), Column.GetTitleName()), FSlateIcon(FAppStyle::Get().GetStyleSetName(), "Icons.SortUp"), Action_SortAscending, NAME_None, EUserInterfaceActionType::RadioButton )
890   Объявляет — FUIAction Action_SortDescending ( FExecuteAction::CreateSP(this, &STimerTreeView::HeaderMenu_SortMode_Execute, Column.GetId(), EColumnSortMode::Descending), FCanExecuteAction::CreateSP(this, &STimerTreeView::HeaderMenu_SortMode_CanExecute, Column.GetId(), EColumnSortMode::Descending), FIsActionChecked::CreateSP(this, &STimerTreeView::HeaderMenu_SortMode_IsChecked, Column.GetId(), EColumnSortMode::Descending) );
896   Вызывает MenuBuilder.AddMenuEntry ( FText::Format(LOCTEXT("ContextMenu_SortDescending_Fmt", "Sort Descending (by {0})"), Column.GetTitleName()), FText::Format(LOCTEXT("ContextMenu_SortDescending_Desc_Fmt", "Sorts descending by {0}."), Column.GetTitleName()), FSlateIcon(FAppStyle::Get().GetStyleSetName(), "Icons.SortDown"), Action_SortDescending, NAME_None, EUserInterfaceActionType::RadioButton )
907 Вызывает MenuBuilder.AddSubMenu ( LOCTEXT("ContextMenu_SortBy_SubMenu", "Sort By"), LOCTEXT("ContextMenu_SortBy_SubMenu_Desc", "Sorts by a column."), FNewMenuDelegate::CreateSP(this, &STimerTreeView::TreeView_BuildSortByMenu), false, FSlateIcon(FInsightsStyle::GetStyleSetName(), "Icons.SortBy") )
916 Вызывает MenuBuilder.EndSection()
918 Вызывает MenuBuilder.BeginSection("ColumnVisibility", LOCTEXT("ContextMenu_Section_ColumnVisibility", "Column Visibility"))
920 Если (Column.CanBeHidden())
922   Объявляет — FUIAction Action_HideColumn ( FExecuteAction::CreateSP(this, &STimerTreeView::HideColumn, Column.GetId()), FCanExecuteAction::CreateSP(this, &STimerTreeView::CanHideColumn, Column.GetId()) );
927   Вызывает MenuBuilder.AddMenuEntry ( LOCTEXT("ContextMenu_HideColumn", "Hide"), LOCTEXT("ContextMenu_HideColumn_Desc", "Hides the selected column."), FSlateIcon(), Action_HideColumn, NAME_None, EUserInterfaceActionType::Button )
938 Вызывает MenuBuilder.AddSubMenu ( LOCTEXT("ContextMenu_ViewColumn_SubMenu", "View Column"), LOCTEXT("ContextMenu_ViewColumn_SubMenu_Desc", "Hides or shows columns."), FNewMenuDelegate::CreateSP(this, &STimerTreeView::TreeView_BuildViewColumnMenu), false, FSlateIcon(FInsightsStyle::GetStyleSetName(), "Icons.ViewColumn") )
947 Объявляет — FUIAction Action_ShowAllColumns ( FExecuteAction::CreateSP(this, &STimerTreeView::ContextMenu_ShowAllColumns_Execute), FCanExecuteAction::CreateSP(this, &STimerTreeView::ContextMenu_ShowAllColumns_CanExecute) );
952 Вызывает MenuBuilder.AddMenuEntry ( LOCTEXT("ContextMenu_ShowAllColumns", "Show All Columns"), LOCTEXT("ContextMenu_ShowAllColumns_Desc", "Resets tree view to show all columns."), FSlateIcon(FInsightsStyle::GetStyleSetName(), "Icons.ResetColumn"), Action_ShowAllColumns, NAME_None, EUserInterfaceActionType::Button )
962 Объявляет — FUIAction Action_ResetColumns ( FExecuteAction::CreateSP(this, &STimerTreeView::ContextMenu_ResetColumns_Execute), FCanExecuteAction::CreateSP(this, &STimerTreeView::ContextMenu_ResetColumns_CanExecute) );
967 Вызывает MenuBuilder.AddMenuEntry ( LOCTEXT("ContextMenu_ResetColumns", "Reset Columns to Default"), LOCTEXT("ContextMenu_ResetColumns_Desc", "Resets columns to default."), FSlateIcon(FInsightsStyle::GetStyleSetName(), "Icons.ResetColumn"), Action_ResetColumns, NAME_None, EUserInterfaceActionType::Button )
977 Вызывает MenuBuilder.EndSection()
979 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-980243"></a>

## UE::Insights::TimingProfiler::STimerTreeView::TreeView_Refresh

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimerTreeView.cpp, строка 986 · function

```
void UE::Insights::TimingProfiler::STimerTreeView::TreeView_Refresh()
```

AST · строки 986–992

```
988 Если (TreeView.IsValid())
990   Вызывает TreeView->RequestTreeRefresh()
```

<a id="sym-980244"></a>

## UE::Insights::TimingProfiler::STimerTreeView::TreeView_OnSelectionChanged

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimerTreeView.cpp, строка 996 · function

```
void UE::Insights::TimingProfiler::STimerTreeView::TreeView_OnSelectionChanged(FTimerNodePtr SelectedItem,ESelectInfo::Type SelectInfo)
```

AST · строки 996–998

```
997 Пустое тело функции.
```

<a id="sym-980245"></a>

## UE::Insights::TimingProfiler::STimerTreeView::GetSingleSelectedTimerNode

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimerTreeView.cpp, строка 1002 · function

```
FTimerNodePtr UE::Insights::TimingProfiler::STimerTreeView::GetSingleSelectedTimerNode() const
```

AST · строки 1002–1011

```
1004 Если (TreeView->GetNumItemsSelected() != 1)
1006   Возвращает nullptr
1008 Объявляет — const TArray<FTimerNodePtr> SelectedNodes = TreeView->GetSelectedItems();
1009 Вызывает check(SelectedNodes.Num() == 1)
1010 Возвращает SelectedNodes[0]
```

<a id="sym-980246"></a>

## UE::Insights::TimingProfiler::STimerTreeView::TreeView_OnGetChildren

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimerTreeView.cpp, строка 1015 · function

```
void UE::Insights::TimingProfiler::STimerTreeView::TreeView_OnGetChildren(FTimerNodePtr InParent,TArray<FTimerNodePtr> & OutChildren)
```

AST · строки 1015–1038

```
1017 Объявляет — constexpr bool bUseFiltering = false;
1018 Если (bUseFiltering)
1020   Объявляет — const TArray<FBaseTreeNodePtr>& Children = InParent->GetFilteredChildren();
1021   Вызывает OutChildren.Reset(Children.Num())
1022   Перебор — for (const FBaseTreeNodePtr& Child : Children)
1024     Вызывает check(Child->Is<FTimerNode>())
1025     Вызывает OutChildren.Add(StaticCastSharedPtr<FTimerNode>(Child))
1028 Иначе
1030   Объявляет — const TArray<FBaseTreeNodePtr>& Children = InParent->GetChildren();
1031   Вызывает OutChildren.Reset(Children.Num())
1032   Перебор — for (const FBaseTreeNodePtr& Child : Children)
1034     Вызывает check(Child->Is<FTimerNode>())
1035     Вызывает OutChildren.Add(StaticCastSharedPtr<FTimerNode>(Child))
```

<a id="sym-980247"></a>

## UE::Insights::TimingProfiler::STimerTreeView::TreeView_OnMouseButtonDoubleClick

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimerTreeView.cpp, строка 1042 · function

```
void UE::Insights::TimingProfiler::STimerTreeView::TreeView_OnMouseButtonDoubleClick(FTimerNodePtr NodePtr)
```

AST · строки 1042–1049

```
1044 Если (NodePtr->GetChildrenCount() > 0)
1046   Объявляет — const bool bIsGroupExpanded = TreeView->IsItemExpanded(NodePtr);
1047   Вызывает TreeView->SetItemExpansion(NodePtr, !bIsGroupExpanded)
```

<a id="sym-980248"></a>

## UE::Insights::TimingProfiler::STimerTreeView::TreeView_OnGenerateRow

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimerTreeView.cpp, строка 1055 · function

```
TSharedRef<ITableRow> UE::Insights::TimingProfiler::STimerTreeView::TreeView_OnGenerateRow(FTimerNodePtr NodePtr,const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 1055–1068

```
1057 Объявляет — TSharedRef<ITableRow> TableRow = SNew(STimerTableRow, OwnerTable) .OnShouldBeEnabled(this, &STimerTreeView::TableRow_ShouldBeEnabled) .OnIsColumnVisible(this, &STimerTreeView::IsColumnVisible) .OnSetHoveredCell(this, &STimerTreeView::TableRow_SetHoveredCell) .OnGetColumnOutlineHAlignmentDelegate(this, &STimerTreeView::TableRow_GetColumnOutlineHAlignment) .HighlightText(this, &STimerTreeView::TableRow_GetHighlightText) .TablePtr(Table) .TimerNodePtr(NodePtr);
1067 Возвращает TableRow
```

<a id="sym-980249"></a>

## UE::Insights::TimingProfiler::STimerTreeView::TableRow_ShouldBeEnabled

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimerTreeView.cpp, строка 1072 · function

```
bool UE::Insights::TimingProfiler::STimerTreeView::TableRow_ShouldBeEnabled(FTimerNodePtr NodePtr) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 1072–1075

```
1074 Возвращает true
```

<a id="sym-980250"></a>

## UE::Insights::TimingProfiler::STimerTreeView::TableRow_SetHoveredCell

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimerTreeView.cpp, строка 1079 · function

```
void UE::Insights::TimingProfiler::STimerTreeView::TableRow_SetHoveredCell(TSharedPtr<FTable> InTablePtr,TSharedPtr<FTableColumn> InColumnPtr,FTimerNodePtr InNodePtr)
```

AST · строки 1079–1088

```
1081 Записывает в HoveredColumnId значение InColumnPtr ? InColumnPtr->GetId() : FName()
1083 Объявляет — const bool bIsAnyMenusVisible = FSlateApplication::Get().AnyMenusVisible();
1084 Если (!HasMouseCapture() && !bIsAnyMenusVisible)
1086   Записывает в HoveredNodePtr значение InNodePtr
```

<a id="sym-980251"></a>

## UE::Insights::TimingProfiler::STimerTreeView::TableRow_GetColumnOutlineHAlignment

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimerTreeView.cpp, строка 1092 · function

```
EHorizontalAlignment UE::Insights::TimingProfiler::STimerTreeView::TableRow_GetColumnOutlineHAlignment(const FName ColumnId) const
```

AST · строки 1092–1111

```
1094 Объявляет — const TIndirectArray<SHeaderRow::FColumn>& Columns = TreeViewHeaderRow->GetColumns();
1097 Если (Columns.Num() == 0 || Columns[0].ColumnId == ColumnId)
1100   Возвращает HAlign_Left
1103 Иначе
1103   Если (Columns[Columns.Num() - 1].ColumnId == ColumnId)
1105     Возвращает HAlign_Right
1109 Возвращает HAlign_Center
```

<a id="sym-980252"></a>

## UE::Insights::TimingProfiler::STimerTreeView::TableRow_GetHighlightText

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimerTreeView.cpp, строка 1115 · function

```
FText UE::Insights::TimingProfiler::STimerTreeView::TableRow_GetHighlightText() const
```

Возвращает результат FText::GetEmpty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1115–1118

```
1117 Возвращает FText::GetEmpty()
```

<a id="sym-980253"></a>

## UE::Insights::TimingProfiler::STimerTreeView::GetDefaultColumnBeingSorted

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimerTreeView.cpp, строка 1124 · function

```
const FName UE::Insights::TimingProfiler::STimerTreeView::GetDefaultColumnBeingSorted()
```

AST · строки 1124–1127

```
1126 Возвращает FTimersViewColumns::TotalInclusiveTimeColumnID
```

<a id="sym-980254"></a>

## UE::Insights::TimingProfiler::STimerTreeView::GetDefaultColumnSortMode

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimerTreeView.cpp, строка 1131 · function

```
const EColumnSortMode::Type UE::Insights::TimingProfiler::STimerTreeView::GetDefaultColumnSortMode()
```

AST · строки 1131–1134

```
1133 Возвращает EColumnSortMode::Descending
```

<a id="sym-980255"></a>

## UE::Insights::TimingProfiler::STimerTreeView::CreateSortings

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimerTreeView.cpp, строка 1138 · function

```
void UE::Insights::TimingProfiler::STimerTreeView::CreateSortings()
```

AST · строки 1138–1156

```
1140 Вызывает AvailableSorters.Reset()
1141 Записывает в CurrentSorter значение nullptr
1143 Перебор — for (const TSharedRef<FTableColumn>& ColumnRef : Table->GetColumns())
1145   Если (ColumnRef->CanBeSorted())
1147     Объявляет — TSharedPtr<ITableCellValueSorter> SorterPtr = ColumnRef->GetValueSorter();
1148     Если (ensure(SorterPtr.IsValid()))
1150       Вызывает AvailableSorters.Add(SorterPtr)
1155 Вызывает UpdateCurrentSortingByColumn()
```

<a id="sym-980256"></a>

## UE::Insights::TimingProfiler::STimerTreeView::UpdateCurrentSortingByColumn

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimerTreeView.cpp, строка 1160 · function

```
void UE::Insights::TimingProfiler::STimerTreeView::UpdateCurrentSortingByColumn()
```

AST · строки 1160–1164

```
1162 Объявляет — TSharedPtr<FTableColumn> ColumnPtr = Table->FindColumn(ColumnBeingSorted);
1163 Записывает в CurrentSorter значение ColumnPtr.IsValid() ? ColumnPtr->GetValueSorter() : nullptr
```

<a id="sym-980257"></a>

## UE::Insights::TimingProfiler::STimerTreeView::SortTreeNodes

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimerTreeView.cpp, строка 1168 · function

```
void UE::Insights::TimingProfiler::STimerTreeView::SortTreeNodes()
```

AST · строки 1168–1177

```
1170 Если (CurrentSorter.IsValid())
1172   Перебор — for (FTimerNodePtr& Root : TreeNodes)
1174     Вызывает SortTreeNodesRec(*Root, *CurrentSorter)
```

<a id="sym-980258"></a>

## UE::Insights::TimingProfiler::STimerTreeView::SortTreeNodesRec

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimerTreeView.cpp, строка 1181 · function

```
void UE::Insights::TimingProfiler::STimerTreeView::SortTreeNodesRec(FTimerNode & Node,const ITableCellValueSorter & Sorter)
```

AST · строки 1181–1194

```
1183 Объявляет — ESortMode SortMode = (ColumnSortMode == EColumnSortMode::Type::Descending) ? ESortMode::Descending : ESortMode::Ascending;
1184 Вызывает Node.SortChildren(Sorter, SortMode)
1186 Перебор — for (FBaseTreeNodePtr ChildPtr : Node.GetChildren())
1188   Если (ChildPtr->GetChildrenCount() > 0)
1190     Вызывает check(ChildPtr->Is<FTimerNode>())
1191     Вызывает SortTreeNodesRec(*StaticCastSharedPtr<FTimerNode>(ChildPtr), Sorter)
```

<a id="sym-980259"></a>

## UE::Insights::TimingProfiler::STimerTreeView::GetSortModeForColumn

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimerTreeView.cpp, строка 1198 · function

```
EColumnSortMode::Type UE::Insights::TimingProfiler::STimerTreeView::GetSortModeForColumn(const FName ColumnId) const
```

AST · строки 1198–1206

```
1200 Если (ColumnBeingSorted != ColumnId)
1202   Возвращает EColumnSortMode::None
1205 Возвращает ColumnSortMode
```

<a id="sym-980260"></a>

## UE::Insights::TimingProfiler::STimerTreeView::SetSortModeForColumn

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimerTreeView.cpp, строка 1210 · function

```
void UE::Insights::TimingProfiler::STimerTreeView::SetSortModeForColumn(const FName & ColumnId,const EColumnSortMode::Type SortMode)
```

AST · строки 1210–1217

```
1212 Записывает в ColumnBeingSorted значение ColumnId
1213 Записывает в ColumnSortMode значение SortMode
1214 Вызывает UpdateCurrentSortingByColumn()
1216 Вызывает SortTreeNodes()
```

<a id="sym-980261"></a>

## UE::Insights::TimingProfiler::STimerTreeView::OnSortModeChanged

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimerTreeView.cpp, строка 1221 · function

```
void UE::Insights::TimingProfiler::STimerTreeView::OnSortModeChanged(const EColumnSortPriority::Type SortPriority,const FName & ColumnId,const EColumnSortMode::Type SortMode)
```

AST · строки 1221–1225

```
1223 Вызывает SetSortModeForColumn(ColumnId, SortMode)
1224 Вызывает TreeView_Refresh()
```

<a id="sym-980262"></a>

## UE::Insights::TimingProfiler::STimerTreeView::HeaderMenu_SortMode_IsChecked

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimerTreeView.cpp, строка 1231 · function

```
bool UE::Insights::TimingProfiler::STimerTreeView::HeaderMenu_SortMode_IsChecked(const FName ColumnId,const EColumnSortMode::Type InSortMode)
```

AST · строки 1231–1234

```
1233 Возвращает ColumnBeingSorted == ColumnId && ColumnSortMode == InSortMode
```

<a id="sym-980263"></a>

## UE::Insights::TimingProfiler::STimerTreeView::HeaderMenu_SortMode_CanExecute

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimerTreeView.cpp, строка 1238 · function

```
bool UE::Insights::TimingProfiler::STimerTreeView::HeaderMenu_SortMode_CanExecute(const FName ColumnId,const EColumnSortMode::Type InSortMode) const
```

AST · строки 1238–1242

```
1240 Объявляет — const FTableColumn& Column = *Table->FindColumnChecked(ColumnId);
1241 Возвращает Column.CanBeSorted()
```

<a id="sym-980264"></a>

## UE::Insights::TimingProfiler::STimerTreeView::HeaderMenu_SortMode_Execute

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimerTreeView.cpp, строка 1246 · function

```
void UE::Insights::TimingProfiler::STimerTreeView::HeaderMenu_SortMode_Execute(const FName ColumnId,const EColumnSortMode::Type InSortMode)
```

AST · строки 1246–1250

```
1248 Вызывает SetSortModeForColumn(ColumnId, InSortMode)
1249 Вызывает TreeView_Refresh()
```

<a id="sym-980265"></a>

## UE::Insights::TimingProfiler::STimerTreeView::ContextMenu_SortMode_IsChecked

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimerTreeView.cpp, строка 1256 · function

```
bool UE::Insights::TimingProfiler::STimerTreeView::ContextMenu_SortMode_IsChecked(const EColumnSortMode::Type InSortMode)
```

Результат определяет оператор == для левого операнда ColumnSortMode и правого операнда InSortMode.

AST · строки 1256–1259

```
1258 Возвращает ColumnSortMode == InSortMode
```

<a id="sym-980266"></a>

## UE::Insights::TimingProfiler::STimerTreeView::ContextMenu_SortMode_CanExecute

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimerTreeView.cpp, строка 1263 · function

```
bool UE::Insights::TimingProfiler::STimerTreeView::ContextMenu_SortMode_CanExecute(const EColumnSortMode::Type InSortMode) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 1263–1266

```
1265 Возвращает true
```

<a id="sym-980267"></a>

## UE::Insights::TimingProfiler::STimerTreeView::ContextMenu_SortMode_Execute

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimerTreeView.cpp, строка 1270 · function

```
void UE::Insights::TimingProfiler::STimerTreeView::ContextMenu_SortMode_Execute(const EColumnSortMode::Type InSortMode)
```

AST · строки 1270–1274

```
1272 Вызывает SetSortModeForColumn(ColumnBeingSorted, InSortMode)
1273 Вызывает TreeView_Refresh()
```

<a id="sym-980268"></a>

## UE::Insights::TimingProfiler::STimerTreeView::ContextMenu_SortByColumn_IsChecked

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimerTreeView.cpp, строка 1280 · function

```
bool UE::Insights::TimingProfiler::STimerTreeView::ContextMenu_SortByColumn_IsChecked(const FName ColumnId)
```

Результат определяет оператор == для левого операнда ColumnId и правого операнда ColumnBeingSorted.

AST · строки 1280–1283

```
1282 Возвращает ColumnId == ColumnBeingSorted
```

<a id="sym-980269"></a>

## UE::Insights::TimingProfiler::STimerTreeView::ContextMenu_SortByColumn_CanExecute

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimerTreeView.cpp, строка 1287 · function

```
bool UE::Insights::TimingProfiler::STimerTreeView::ContextMenu_SortByColumn_CanExecute(const FName ColumnId) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 1287–1290

```
1289 Возвращает true
```

<a id="sym-980270"></a>

## UE::Insights::TimingProfiler::STimerTreeView::ContextMenu_SortByColumn_Execute

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimerTreeView.cpp, строка 1294 · function

```
void UE::Insights::TimingProfiler::STimerTreeView::ContextMenu_SortByColumn_Execute(const FName ColumnId)
```

AST · строки 1294–1298

```
1296 Вызывает SetSortModeForColumn(ColumnId, EColumnSortMode::Descending)
1297 Вызывает TreeView_Refresh()
```

<a id="sym-980271"></a>

## UE::Insights::TimingProfiler::STimerTreeView::CanShowColumn

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimerTreeView.cpp, строка 1304 · function

```
bool UE::Insights::TimingProfiler::STimerTreeView::CanShowColumn(const FName ColumnId) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 1304–1307

```
1306 Возвращает true
```

<a id="sym-980272"></a>

## UE::Insights::TimingProfiler::STimerTreeView::ShowColumn

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimerTreeView.cpp, строка 1311 · function

```
void UE::Insights::TimingProfiler::STimerTreeView::ShowColumn(const FName ColumnId)
```

AST · строки 1311–1360

```
1313 Объявляет — FTableColumn& Column = *Table->FindColumnChecked(ColumnId);
1314 Вызывает Column.Show()
1316 Объявляет — SHeaderRow::FColumn::FArguments ColumnArgs;
1317 Операция — ColumnArgs .ColumnId(Column.GetId()) .DefaultLabel(Column.GetShortName()) .ToolTip(STimersViewTooltip::GetColumnTooltipForMode(Column, ETimerAggregationMode::Instance)) .HAlignHeader(Column.GetHorizontalAlignment()) .VAlignHeader(VAlign_Center) .HAlignCell(HAlign_Fill) .VAlignCell(VAlign_Fill) .InitialSortMode(Column.GetInitialSortMode()) .SortMode(this, &STimerTreeView::GetSortModeForColumn, Column.GetId()) .OnSort(this, &STimerTreeView::OnSortModeChanged) .FillWidth(Column.GetInitialWidth()) //.FixedWidth(Column.IsFixedWidth() ? Column.GetInitialWidth() : TOptional<float>()) .HeaderContent() [ SNew(SBox) .HeightOverride(24.0f) .Padding(FMargin(0.0f)) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(this, &STimerTreeView::GetColumnHeaderText, Column.GetId()) ] ] .MenuContent() [ TreeViewHeaderRow_GenerateColumnMenu(Column) ]
1346 Объявляет — int32 ColumnIndex = 0;
1347 Объявляет — const int32 NewColumnPosition = Table->GetColumnPositionIndex(ColumnId);
1348 Объявляет — const int32 NumColumns = TreeViewHeaderRow->GetColumns().Num();
1349 Цикл — for (; ColumnIndex < NumColumns; ColumnIndex++)
1351   Объявляет — const SHeaderRow::FColumn& CurrentColumn = TreeViewHeaderRow->GetColumns()[ColumnIndex];
1352   Объявляет — const int32 CurrentColumnPosition = Table->GetColumnPositionIndex(CurrentColumn.ColumnId);
1353   Если (NewColumnPosition < CurrentColumnPosition)
1355     Выходит из ближайшего цикла или switch — break;
1359 Вызывает TreeViewHeaderRow->InsertColumn(ColumnArgs, ColumnIndex)
```

<a id="sym-980273"></a>

## UE::Insights::TimingProfiler::STimerTreeView::CanHideColumn

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimerTreeView.cpp, строка 1366 · function

```
bool UE::Insights::TimingProfiler::STimerTreeView::CanHideColumn(const FName ColumnId) const
```

AST · строки 1366–1370

```
1368 Объявляет — const FTableColumn& Column = *Table->FindColumnChecked(ColumnId);
1369 Возвращает Column.CanBeHidden()
```

<a id="sym-980274"></a>

## UE::Insights::TimingProfiler::STimerTreeView::HideColumn

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimerTreeView.cpp, строка 1374 · function

```
void UE::Insights::TimingProfiler::STimerTreeView::HideColumn(const FName ColumnId)
```

AST · строки 1374–1380

```
1376 Объявляет — FTableColumn& Column = *Table->FindColumnChecked(ColumnId);
1377 Вызывает Column.Hide()
1379 Вызывает TreeViewHeaderRow->RemoveColumn(ColumnId)
```

<a id="sym-980275"></a>

## UE::Insights::TimingProfiler::STimerTreeView::IsColumnVisible

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimerTreeView.cpp, строка 1386 · function

```
bool UE::Insights::TimingProfiler::STimerTreeView::IsColumnVisible(const FName ColumnId) const
```

AST · строки 1386–1390

```
1388 Объявляет — const FTableColumn& Column = *Table->FindColumnChecked(ColumnId);
1389 Возвращает Column.IsVisible()
```

<a id="sym-980276"></a>

## UE::Insights::TimingProfiler::STimerTreeView::CanToggleColumnVisibility

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimerTreeView.cpp, строка 1394 · function

```
bool UE::Insights::TimingProfiler::STimerTreeView::CanToggleColumnVisibility(const FName ColumnId) const
```

AST · строки 1394–1398

```
1396 Объявляет — const FTableColumn& Column = *Table->FindColumnChecked(ColumnId);
1397 Возвращает !Column.IsVisible() || Column.CanBeHidden()
```

<a id="sym-980277"></a>

## UE::Insights::TimingProfiler::STimerTreeView::ToggleColumnVisibility

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimerTreeView.cpp, строка 1402 · function

```
void UE::Insights::TimingProfiler::STimerTreeView::ToggleColumnVisibility(const FName ColumnId)
```

AST · строки 1402–1413

```
1404 Объявляет — const FTableColumn& Column = *Table->FindColumnChecked(ColumnId);
1405 Если (Column.IsVisible())
1407   Вызывает HideColumn(ColumnId)
1409 Иначе
1411   Вызывает ShowColumn(ColumnId)
```

<a id="sym-980278"></a>

## UE::Insights::TimingProfiler::STimerTreeView::ContextMenu_ShowAllColumns_CanExecute

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimerTreeView.cpp, строка 1419 · function

```
bool UE::Insights::TimingProfiler::STimerTreeView::ContextMenu_ShowAllColumns_CanExecute() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 1419–1422

```
1421 Возвращает true
```

<a id="sym-980279"></a>

## UE::Insights::TimingProfiler::STimerTreeView::ContextMenu_ShowAllColumns_Execute

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimerTreeView.cpp, строка 1426 · function

```
void UE::Insights::TimingProfiler::STimerTreeView::ContextMenu_ShowAllColumns_Execute()
```

AST · строки 1426–1441

```
1428 Записывает в ColumnBeingSorted значение GetDefaultColumnBeingSorted()
1429 Записывает в ColumnSortMode значение GetDefaultColumnSortMode()
1430 Вызывает UpdateCurrentSortingByColumn()
1432 Перебор — for (const TSharedRef<FTableColumn>& ColumnRef : Table->GetColumns())
1434   Объявляет — const FTableColumn& Column = *ColumnRef;
1436   Если (!Column.IsVisible())
1438     Вызывает ShowColumn(Column.GetId())
```

<a id="sym-980280"></a>

## UE::Insights::TimingProfiler::STimerTreeView::ContextMenu_ResetColumns_CanExecute

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimerTreeView.cpp, строка 1447 · function

```
bool UE::Insights::TimingProfiler::STimerTreeView::ContextMenu_ResetColumns_CanExecute() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 1447–1450

```
1449 Возвращает true
```

<a id="sym-980281"></a>

## UE::Insights::TimingProfiler::STimerTreeView::ContextMenu_ResetColumns_Execute

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimerTreeView.cpp, строка 1454 · function

```
void UE::Insights::TimingProfiler::STimerTreeView::ContextMenu_ResetColumns_Execute()
```

AST · строки 1454–1473

```
1456 Записывает в ColumnBeingSorted значение GetDefaultColumnBeingSorted()
1457 Записывает в ColumnSortMode значение GetDefaultColumnSortMode()
1458 Вызывает UpdateCurrentSortingByColumn()
1460 Перебор — for (const TSharedRef<FTableColumn>& ColumnRef : Table->GetColumns())
1462   Объявляет — const FTableColumn& Column = *ColumnRef;
1464   Если (Column.ShouldBeVisible() && !Column.IsVisible())
1466     Вызывает ShowColumn(Column.GetId())
1468   Иначе
1468     Если (!Column.ShouldBeVisible() && Column.IsVisible())
1470       Вызывает HideColumn(Column.GetId())
```

<a id="sym-980282"></a>

## UE::Insights::TimingProfiler::STimerTreeView::Reset

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimerTreeView.cpp, строка 1477 · function

```
void UE::Insights::TimingProfiler::STimerTreeView::Reset()
```

AST · строки 1477–1481

```
1479 Вызывает TreeNodes.Reset()
1480 Вызывает TreeView_Refresh()
```

<a id="sym-980283"></a>

## UE::Insights::TimingProfiler::STimerTreeView::SetTree

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimerTreeView.cpp, строка 1485 · function

```
void UE::Insights::TimingProfiler::STimerTreeView::SetTree(const TraceServices::FTimingProfilerButterflyNode & Root)
```

AST · строки 1485–1529

```
1487 Вызывает TreeNodes.Reset()
1488 Объявляет — FTimerNodePtr RootTimerNodePtr;
1490 Объявляет — TSharedPtr<const TraceServices::IAnalysisSession> Session = FInsightsManager::Get()->GetSession();
1491 Если (Session.IsValid())
1493   Объявляет — const TraceServices::ITimingProfilerProvider* TimingProfilerProvider = TraceServices::ReadTimingProfilerProvider(*Session.Get());
1494   Если (TimingProfilerProvider)
1496     Записывает в RootTimerNodePtr значение CreateTimerNodeRec(Root, *TimingProfilerProvider)
1497     Если (RootTimerNodePtr)
1500       Объявляет — FTimerNodePtr TimerNodePtr = RootTimerNodePtr;
1501       Цикл с условием — while (TimerNodePtr.IsValid())
1503         Вызывает TimerNodePtr->SetIsHotPath(true)
1504         Объявляет — const TArray<FBaseTreeNodePtr>& Children = TimerNodePtr->GetChildren();
1505         Если (Children.Num() > 0)
1507           Вызывает check(Children[0]->Is<FTimerNode>())
1508           Записывает в TimerNodePtr значение StaticCastSharedPtr<FTimerNode>(Children[0])
1510         Иначе
1512           Записывает в TimerNodePtr значение nullptr
1516       Вызывает TreeNodes.Add(RootTimerNodePtr)
1521 Вызывает SortTreeNodes()
1523 Вызывает TreeView_Refresh()
1525 Если (RootTimerNodePtr)
1527   Вызывает ExpandNodesRec(RootTimerNodePtr, 0)
```

<a id="sym-980284"></a>

## UE::Insights::TimingProfiler::STimerTreeView::CreateTimerNodeRec

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimerTreeView.cpp, строка 1533 · function

```
FTimerNodePtr UE::Insights::TimingProfiler::STimerTreeView::CreateTimerNodeRec(const TraceServices::FTimingProfilerButterflyNode & Node,const TraceServices::ITimingProfilerProvider & TimingProfilerProvider)
```

AST · строки 1533–1613

```
1535 Если (Node.Timer == nullptr)
1537   Возвращает nullptr
1540 Объявляет — const ETimerNodeType Type = Node.Timer->Type == TraceServices::ETimingProfilerTimerType::GpuScope ? ETimerNodeType::GpuScope : Node.Timer->Type == TraceServices::ETimingProfilerTimerType::VerseSampling ? ETimerNodeType::VerseSampling : Node.Timer->Type == TraceServices::ETimingProfilerTimerType::CpuScope ? ETimerNodeType::CpuScope : Node.Timer->Type == TraceServices::ETimingProfilerTimerType::CpuSampling ? ETimerNodeType::CpuSampling : ETimerNodeType::InvalidOrMax;
1547 Объявляет — TSharedPtr<STimingProfilerWindow> ProfilerWindow = FTimingProfilerManager::Get()->GetProfilerWindow();
1548 Объявляет — const bool bIsTimerAddedToGraphs = ProfilerWindow.IsValid() ? ProfilerWindow->IsTimerAddedToGraphs(Node.Timer->Id) : false;
1550 Объявляет — TStringBuilder<1024> StringBuilder;
1551 Если (FInsightsManager::Get()->GetSettings().GetShowFormatInTimerNames())
1553   Объявляет — TSharedPtr<const TraceServices::IAnalysisSession> Session = FInsightsManager::Get()->GetSession();
1554   Если (Session)
1556     Объявляет — TraceServices::FAnalysisSessionReadScope SessionReadScope(*Session.Get());
1557     Вызывает TimingProfilerProvider.MakeTimerDisplayName(*Node.Timer, StringBuilder)
1560 Иначе
1562   Вызывает StringBuilder.Append(Node.Timer->Name)
1565 Объявляет — FTimerNodePtr TimerNodePtr = MakeShared<FTimerNode>(Node.Timer->Id, *StringBuilder, Type, true);
1566 Объявляет — FLinearColor ColorOverride;
1568 Если (ProfilerWindow.IsValid() && ProfilerWindow->GetTimerColor(Node.Timer->Id, ColorOverride))
1570   Вызывает TimerNodePtr->SetColor(ColorOverride)
1573 Вызывает TimerNodePtr->SetAddedToGraphsFlag(bIsTimerAddedToGraphs)
1575 Объявляет — TraceServices::FTimingProfilerAggregatedStats AggregatedStats;
1576 Записывает в AggregatedStats.InstanceCount значение Node.Count
1577 Записывает в AggregatedStats.TotalInclusiveTime значение Node.InclusiveTime
1578 Записывает в AggregatedStats.TotalExclusiveTime значение Node.ExclusiveTime
1579 Записывает в AggregatedStats.AverageInclusiveTime значение Node.Count != 0 ? Node.InclusiveTime / (double)Node.Count : 0.0
1580 Записывает в AggregatedStats.AverageExclusiveTime значение Node.Count != 0 ? Node.ExclusiveTime / (double)Node.Count : 0.0
1581 Объявляет — constexpr double NanTimeValue = std::numeric_limits<double>::quiet_NaN();
1582 Записывает в AggregatedStats.MinInclusiveTime значение NanTimeValue
1583 Записывает в AggregatedStats.MinExclusiveTime значение NanTimeValue
1584 Записывает в AggregatedStats.MaxInclusiveTime значение NanTimeValue
1585 Записывает в AggregatedStats.MaxExclusiveTime значение NanTimeValue
1586 Записывает в AggregatedStats.MedianInclusiveTime значение NanTimeValue
1587 Записывает в AggregatedStats.MedianExclusiveTime значение NanTimeValue
1588 Вызывает TimerNodePtr->SetAggregatedStats(AggregatedStats)
1590 Перебор — for (const TraceServices::FTimingProfilerButterflyNode* ChildNodePtr : Node.Children)
1592   Если (ChildNodePtr != nullptr)
1594     Объявляет — FTimerNodePtr ChildTimerNodePtr = CreateTimerNodeRec(*ChildNodePtr, TimingProfilerProvider);
1595     Если (ChildTimerNodePtr)
1597       Вызывает TimerNodePtr->AddChildAndSetParent(ChildTimerNodePtr)
1603 Вызывает TimerNodePtr->SortChildren([](const FBaseTreeNodePtr& A, const FBaseTreeNodePtr& B) -> bool { checkSlow(A->Is<FTimerNode>()); const double InclTimeA = StaticCastSharedPtr<FTimerNode>(A)->GetAggregatedStats().TotalInclusiveTime; checkSlow(B->Is<FTimerNode>()); const double InclTimeB = StaticCastSharedPtr<FTimerNode>(B)->GetAggregatedStats().TotalInclusiveTime; return InclTimeA >= InclTimeB; })
1612 Возвращает TimerNodePtr
```

<a id="sym-980285"></a>

## UE::Insights::TimingProfiler::STimerTreeView::CreateTimerNodeRec::__anonaa3ff8530502

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimerTreeView.cpp, строка 1604 · function

```
bool UE::Insights::TimingProfiler::STimerTreeView::CreateTimerNodeRec::__anonaa3ff8530502(const FBaseTreeNodePtr& A, const FBaseTreeNodePtr& B)
```

Лямбда AST · строки 1604–1610

```
1603 Захват лямбды — []
1605 Вызывает checkSlow(A->Is<FTimerNode>())
1606 Объявляет — const double InclTimeA = StaticCastSharedPtr<FTimerNode>(A)->GetAggregatedStats().TotalInclusiveTime;
1607 Вызывает checkSlow(B->Is<FTimerNode>())
1608 Объявляет — const double InclTimeB = StaticCastSharedPtr<FTimerNode>(B)->GetAggregatedStats().TotalInclusiveTime;
1609 Возвращает InclTimeA >= InclTimeB
```

<a id="sym-980286"></a>

## UE::Insights::TimingProfiler::STimerTreeView::ExpandNodesRec

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimerTreeView.cpp, строка 1617 · function

```
void UE::Insights::TimingProfiler::STimerTreeView::ExpandNodesRec(FTimerNodePtr NodePtr,int32 Depth)
```

AST · строки 1617–1631

```
1621 Вызывает TreeView->SetItemExpansion(NodePtr, NodePtr->IsHotPath())
1625 Перебор — for (const FBaseTreeNodePtr& ChildPtr : NodePtr->GetChildren())
1627   Вызывает check(ChildPtr->Is<FTimerNode>())
1628   Вызывает ExpandNodesRec(StaticCastSharedPtr<FTimerNode>(ChildPtr), Depth + 1)
```

<a id="sym-980287"></a>

## UE::Insights::TimingProfiler::STimerTreeView::GetTimerNode

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimerTreeView.cpp, строка 1635 · function

```
FTimerNodePtr UE::Insights::TimingProfiler::STimerTreeView::GetTimerNode(uint32 TimerId) const
```

AST · строки 1635–1647

```
1637 Перебор — for (FTimerNodePtr TimerNode : TreeNodes)
1639   Объявляет — FTimerNodePtr FoundNode = GetTimerNodeRec(TimerId, TimerNode);
1640   Если (FoundNode)
1642     Возвращает FoundNode
1646 Возвращает nullptr
```

<a id="sym-980288"></a>

## UE::Insights::TimingProfiler::STimerTreeView::GetTimerNodeRec

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimerTreeView.cpp, строка 1651 · function

```
FTimerNodePtr UE::Insights::TimingProfiler::STimerTreeView::GetTimerNodeRec(uint32 TimerId,const FTimerNodePtr TimerNode) const
```

AST · строки 1651–1669

```
1653 Если (TimerNode->GetTimerId() == TimerId)
1655   Возвращает TimerNode
1658 Перебор — for (const FBaseTreeNodePtr& ChildPtr : TimerNode->GetChildren())
1660   Вызывает check(ChildPtr->Is<FTimerNode>())
1661   Объявляет — FTimerNodePtr FoundNode = GetTimerNodeRec(TimerId, StaticCastSharedPtr<FTimerNode>(ChildPtr));
1662   Если (FoundNode)
1664     Возвращает FoundNode
1668 Возвращает nullptr
```

<a id="sym-980289"></a>

## UE::Insights::TimingProfiler::STimerTreeView::ToggleTimingViewEventFilter

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimerTreeView.cpp, строка 1673 · function

```
void UE::Insights::TimingProfiler::STimerTreeView::ToggleTimingViewEventFilter(FTimerNodePtr TimerNode) const
```

AST · строки 1673–1681

```
1675 Объявляет — TSharedPtr<STimingView> TimingView = GetTimingView();
1676 Если (TimingView.IsValid())
1678   Объявляет — const uint64 EventType = static_cast<uint64>(TimerNode->GetTimerId());
1679   Вызывает TimingView->ToggleEventFilterByEventType(EventType)
```

<a id="sym-980290"></a>

## UE::Insights::TimingProfiler::STimerTreeView::GetTimingViewMainGraphTrack

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimerTreeView.cpp, строка 1685 · function

```
TSharedPtr<FTimingGraphTrack> UE::Insights::TimingProfiler::STimerTreeView::GetTimingViewMainGraphTrack() const
```

AST · строки 1685–1689

```
1687 Объявляет — TSharedPtr<STimingView> TimingView = GetTimingView();
1688 Возвращает TimingView.IsValid() ? TimingView->GetMainTimingGraphTrack() : nullptr
```

<a id="sym-980291"></a>

## UE::Insights::TimingProfiler::STimerTreeView::GetFrameTrack

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimerTreeView.cpp, строка 1693 · function

```
TSharedPtr<SFrameTrack> UE::Insights::TimingProfiler::STimerTreeView::GetFrameTrack() const
```

AST · строки 1693–1697

```
1695 Объявляет — TSharedPtr<STimingProfilerWindow> Wnd = GetProfilerWindow();
1696 Возвращает Wnd.IsValid() ? Wnd->GetFrameView() : nullptr
```

<a id="sym-980292"></a>

## UE::Insights::TimingProfiler::STimerTreeView::ToggleGraphInstanceSeries

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimerTreeView.cpp, строка 1701 · function

```
void UE::Insights::TimingProfiler::STimerTreeView::ToggleGraphInstanceSeries(TSharedRef<FTimingGraphTrack> GraphTrack,FTimerNodeRef NodePtr) const
```

AST · строки 1701–1724

```
1703 Объявляет — const uint32 TimerId = NodePtr->GetTimerId();
1705 Объявляет — TSharedPtr<FTimingGraphSeries> Series = GraphTrack->GetTimerSeries(TimerId);
1706 Если (Series.IsValid())
1708   Вызывает GraphTrack->RemoveTimerSeries(TimerId)
1709   Вызывает GraphTrack->SetDirtyFlag()
1711 Иначе
1713   Вызывает GraphTrack->Show()
1714   Записывает в Series значение GraphTrack->AddTimerSeries(TimerId, NodePtr->GetColor())
1715   Вызывает Series->SetName(NodePtr->GetDisplayName())
1716   Вызывает GraphTrack->SetDirtyFlag()
1719 Объявляет — TSharedPtr<STimingProfilerWindow> ProfilerWindow = GetProfilerWindow();
1720 Если (ProfilerWindow.IsValid())
1722   Вызывает ProfilerWindow->OnTimerAddedToGraphsChanged(TimerId)
```

<a id="sym-980293"></a>

## UE::Insights::TimingProfiler::STimerTreeView::IsInstanceSeriesInTimingViewMainGraph

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimerTreeView.cpp, строка 1728 · function

```
bool UE::Insights::TimingProfiler::STimerTreeView::IsInstanceSeriesInTimingViewMainGraph(FTimerNodePtr TimerNode) const
```

AST · строки 1728–1741

```
1730 Объявляет — TSharedPtr<FTimingGraphTrack> GraphTrack = GetTimingViewMainGraphTrack();
1732 Если (GraphTrack.IsValid())
1734   Объявляет — const uint32 TimerId = TimerNode->GetTimerId();
1735   Объявляет — TSharedPtr<FTimingGraphSeries> Series = GraphTrack->GetTimerSeries(TimerId);
1737   Возвращает Series.IsValid()
1740 Возвращает false
```

<a id="sym-980294"></a>

## UE::Insights::TimingProfiler::STimerTreeView::ToggleTimingViewMainGraphEventInstanceSeries

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimerTreeView.cpp, строка 1745 · function

```
void UE::Insights::TimingProfiler::STimerTreeView::ToggleTimingViewMainGraphEventInstanceSeries(FTimerNodePtr TimerNode) const
```

AST · строки 1745–1752

```
1747 Объявляет — TSharedPtr<FTimingGraphTrack> GraphTrack = GetTimingViewMainGraphTrack();
1748 Если (GraphTrack.IsValid())
1750   Вызывает ToggleGraphInstanceSeries(GraphTrack.ToSharedRef(), TimerNode.ToSharedRef())
```

<a id="sym-980295"></a>

## UE::Insights::TimingProfiler::STimerTreeView::ToggleGraphFrameStatsSeries

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimerTreeView.cpp, строка 1756 · function

```
void UE::Insights::TimingProfiler::STimerTreeView::ToggleGraphFrameStatsSeries(TSharedRef<FTimingGraphTrack> GraphTrack,FTimerNodeRef NodePtr,ETraceFrameType FrameType) const
```

AST · строки 1756–1782

```
1758 Объявляет — const uint32 TimerId = NodePtr->GetTimerId();
1760 Объявляет — TSharedPtr<FTimingGraphSeries> Series = GraphTrack->GetFrameStatsTimerSeries(TimerId, FrameType);
1761 Если (Series.IsValid())
1763   Вызывает GraphTrack->RemoveFrameStatsTimerSeries(TimerId, FrameType)
1764   Вызывает GraphTrack->SetDirtyFlag()
1766 Иначе
1768   Вызывает GraphTrack->Show()
1769   Записывает в Series значение GraphTrack->AddFrameStatsTimerSeries(TimerId, FrameType, NodePtr->GetColor())
1770   Объявляет — FText SeriesName = FText::Format(LOCTEXT("FrameStatsTimerSeriesName_Fmt", "{0} ({1})"), NodePtr->GetDisplayName(), FFrameTrackDrawHelper::FrameTypeToText(FrameType));
1773   Вызывает Series->SetName(SeriesName)
1774   Вызывает GraphTrack->SetDirtyFlag()
1777 Объявляет — TSharedPtr<STimingProfilerWindow> ProfilerWindow = GetProfilerWindow();
1778 Если (ProfilerWindow.IsValid())
1780   Вызывает ProfilerWindow->OnTimerAddedToGraphsChanged(TimerId)
```

<a id="sym-980296"></a>

## UE::Insights::TimingProfiler::STimerTreeView::IsFrameStatsSeriesInTimingViewMainGraph

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimerTreeView.cpp, строка 1786 · function

```
bool UE::Insights::TimingProfiler::STimerTreeView::IsFrameStatsSeriesInTimingViewMainGraph(FTimerNodePtr TimerNode,ETraceFrameType FrameType) const
```

AST · строки 1786–1802

```
1788 Если (!TimerNode.IsValid())
1790   Возвращает false
1793 Объявляет — TSharedPtr<FTimingGraphTrack> GraphTrack = GetTimingViewMainGraphTrack();
1794 Если (!GraphTrack.IsValid())
1796   Возвращает false
1799 Объявляет — const uint32 TimerId = TimerNode->GetTimerId();
1800 Объявляет — TSharedPtr<FTimingGraphSeries> Series = GraphTrack->GetFrameStatsTimerSeries(TimerId, FrameType);
1801 Возвращает Series.IsValid()
```

<a id="sym-980297"></a>

## UE::Insights::TimingProfiler::STimerTreeView::ToggleTimingViewMainGraphEventFrameStatsSeries

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimerTreeView.cpp, строка 1806 · function

```
void UE::Insights::TimingProfiler::STimerTreeView::ToggleTimingViewMainGraphEventFrameStatsSeries(FTimerNodePtr TimerNode,ETraceFrameType FrameType) const
```

AST · строки 1806–1820

```
1808 Если (!TimerNode.IsValid())
1810   Завершает вызов без значения
1813 Объявляет — TSharedPtr<FTimingGraphTrack> GraphTrack = GetTimingViewMainGraphTrack();
1814 Если (!GraphTrack.IsValid())
1816   Завершает вызов без значения
1819 Вызывает ToggleGraphFrameStatsSeries(GraphTrack.ToSharedRef(), TimerNode.ToSharedRef(), FrameType)
```

<a id="sym-980298"></a>

## UE::Insights::TimingProfiler::STimerTreeView::IsSeriesInFrameTrack

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimerTreeView.cpp, строка 1824 · function

```
bool UE::Insights::TimingProfiler::STimerTreeView::IsSeriesInFrameTrack(FTimerNodePtr TimerNode,ETraceFrameType FrameType) const
```

AST · строки 1824–1838

```
1826 Если (!TimerNode.IsValid())
1828   Возвращает false
1831 Объявляет — TSharedPtr<SFrameTrack> FrameTrack = GetFrameTrack();
1832 Если (!FrameTrack.IsValid())
1834   Возвращает false
1837 Возвращает FrameTrack->HasFrameStatSeries(FrameType, TimerNode->GetTimerId())
```

<a id="sym-980299"></a>

## UE::Insights::TimingProfiler::STimerTreeView::ToggleFrameTrackSeries

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimerTreeView.cpp, строка 1842 · function

```
void UE::Insights::TimingProfiler::STimerTreeView::ToggleFrameTrackSeries(FTimerNodePtr TimerNode,ETraceFrameType FrameType) const
```

AST · строки 1842–1874

```
1844 Если (!TimerNode.IsValid())
1846   Завершает вызов без значения
1849 Объявляет — TSharedPtr<SFrameTrack> FrameTrack = GetFrameTrack();
1850 Если (!FrameTrack.IsValid())
1852   Завершает вызов без значения
1855 Объявляет — const uint32 TimerId = TimerNode->GetTimerId();
1857 Если (FrameTrack->HasFrameStatSeries(FrameType, TimerId))
1859   Вызывает FrameTrack->RemoveTimerFrameStatSeries(FrameType, TimerId)
1861 Иначе
1863   Объявляет — FText SeriesName = FText::Format(LOCTEXT("FrameStatsTimerSeriesName_Fmt", "{0} ({1})"), TimerNode->GetDisplayName(), FFrameTrackDrawHelper::FrameTypeToText(FrameType));
1866   Вызывает FrameTrack->AddTimerFrameStatSeries(FrameType, TimerId, TimerNode->GetColor(), SeriesName)
1869 Объявляет — TSharedPtr<STimingProfilerWindow> ProfilerWindow = GetProfilerWindow();
1870 Если (ProfilerWindow.IsValid())
1872   Вызывает ProfilerWindow->OnTimerAddedToGraphsChanged(TimerId)
```

<a id="sym-980300"></a>

## UE::Insights::TimingProfiler::STimerTreeView::ContextMenu_CopyToClipboard_CanExecute

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimerTreeView.cpp, строка 1880 · function

```
bool UE::Insights::TimingProfiler::STimerTreeView::ContextMenu_CopyToClipboard_CanExecute() const
```

AST · строки 1880–1883

```
1882 Возвращает TreeView->GetNumItemsSelected() > 0
```

<a id="sym-980301"></a>

## UE::Insights::TimingProfiler::STimerTreeView::ContextMenu_CopyToClipboard_Execute

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimerTreeView.cpp, строка 1887 · function

```
void UE::Insights::TimingProfiler::STimerTreeView::ContextMenu_CopyToClipboard_Execute()
```

AST · строки 1887–1894

```
1889 Если (Table->IsValid())
1891   Объявляет — const ESortMode SortMode = ColumnSortMode == EColumnSortMode::Ascending ? Insights::ESortMode::Ascending : Insights::ESortMode::Descending;
1892   Вызывает UE::Insights::CopyToClipboard(Table.ToSharedRef(), TreeView->GetSelectedItems(), CurrentSorter, SortMode)
```

<a id="sym-980302"></a>

## UE::Insights::TimingProfiler::STimerTreeView::ContextMenu_CopyTimerNameToClipboard_CanExecute

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimerTreeView.cpp, строка 1898 · function

```
bool UE::Insights::TimingProfiler::STimerTreeView::ContextMenu_CopyTimerNameToClipboard_CanExecute() const
```

AST · строки 1898–1901

```
1900 Возвращает TreeView->GetNumItemsSelected() > 0
```

<a id="sym-980303"></a>

## UE::Insights::TimingProfiler::STimerTreeView::ContextMenu_CopyTimerNameToClipboard_Execute

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimerTreeView.cpp, строка 1905 · function

```
void UE::Insights::TimingProfiler::STimerTreeView::ContextMenu_CopyTimerNameToClipboard_Execute()
```

AST · строки 1905–1912

```
1907 Если (Table->IsValid())
1909   Объявляет — const ESortMode SortMode = ColumnSortMode == EColumnSortMode::Ascending ? Insights::ESortMode::Ascending : Insights::ESortMode::Descending;
1910   Вызывает UE::Insights::CopyNameToClipboard(Table.ToSharedRef(), TreeView->GetSelectedItems(), CurrentSorter, SortMode)
```

<a id="sym-980304"></a>

## UE::Insights::TimingProfiler::STimerTreeView::ContextMenu_OpenSource_CanExecute

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimerTreeView.cpp, строка 1918 · function

```
bool UE::Insights::TimingProfiler::STimerTreeView::ContextMenu_OpenSource_CanExecute() const
```

AST · строки 1918–1937

```
1920 Объявляет — ISourceCodeAccessModule& SourceCodeAccessModule = FModuleManager::LoadModuleChecked<ISourceCodeAccessModule>("SourceCodeAccess");
1921 Объявляет — ISourceCodeAccessor& SourceCodeAccessor = SourceCodeAccessModule.GetAccessor();
1923 Если (!SourceCodeAccessor.CanAccessSourceCode())
1925   Возвращает false
1928 Объявляет — FTimerNodePtr SelectedNode = GetSingleSelectedTimerNode();
1929 Если (!SelectedNode.IsValid())
1931   Возвращает false
1934 Объявляет — FString File;
1935 Объявляет — uint32 Line = 0;
1936 Возвращает SelectedNode->GetSourceFileAndLine(File, Line)
```

<a id="sym-980305"></a>

## UE::Insights::TimingProfiler::STimerTreeView::ContextMenu_OpenSource_Execute

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimerTreeView.cpp, строка 1941 · function

```
void UE::Insights::TimingProfiler::STimerTreeView::ContextMenu_OpenSource_Execute() const
```

AST · строки 1941–1948

```
1943 Объявляет — FTimerNodePtr SelectedNode = GetSingleSelectedTimerNode();
1944 Если (SelectedNode.IsValid())
1946   Вызывает OpenSourceFileInIDE(SelectedNode)
```

<a id="sym-980306"></a>

## UE::Insights::TimingProfiler::STimerTreeView::OpenSourceFileInIDE

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimerTreeView.cpp, строка 1952 · function

```
void UE::Insights::TimingProfiler::STimerTreeView::OpenSourceFileInIDE(FTimerNodePtr InNode) const
```

AST · строки 1952–1979

```
1954 Если (!InNode.IsValid() || InNode->GetType() == ETimerNodeType::Group)
1956   Завершает вызов без значения
1959 Объявляет — FString File;
1960 Объявляет — uint32 Line = 0;
1961 Если (!InNode->GetSourceFileAndLine(File, Line))
1963   Завершает вызов без значения
1966 Объявляет — ISourceCodeAccessModule& SourceCodeAccessModule = FModuleManager::LoadModuleChecked<ISourceCodeAccessModule>("SourceCodeAccess");
1968 Объявляет — FString UsablePath;
1969 Объявляет — const bool bPathExists = FInsightsManager::Get()->GetSourceFilePathHelper().GetUsableFilePath(File, UsablePath);
1970 Если (bPathExists)
1972   Объявляет — ISourceCodeAccessor& SourceCodeAccessor = SourceCodeAccessModule.GetAccessor();
1973   Вызывает SourceCodeAccessor.OpenFileAtLine(UsablePath, Line)
1975 Иначе
1977   Вызывает SourceCodeAccessModule.OnOpenFileFailed().Broadcast(UsablePath)
```

<a id="sym-980307"></a>

## UE::Insights::TimingProfiler::STimerTreeView::ContextMenu_FindInstance_CanExecute

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimerTreeView.cpp, строка 1985 · function

```
bool UE::Insights::TimingProfiler::STimerTreeView::ContextMenu_FindInstance_CanExecute() const
```

AST · строки 1985–1989

```
1987 Объявляет — FTimerNodePtr SelectedNode = GetSingleSelectedTimerNode();
1988 Возвращает SelectedNode.IsValid() && SelectedNode->GetType() != ETimerNodeType::Group
```

<a id="sym-980308"></a>

## UE::Insights::TimingProfiler::STimerTreeView::ContextMenu_FindInstance_Execute

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimerTreeView.cpp, строка 1993 · function

```
void UE::Insights::TimingProfiler::STimerTreeView::ContextMenu_FindInstance_Execute(ESelectEventType EventType) const
```

AST · строки 1993–2008

```
1995 Объявляет — FTimerNodePtr SelectedNode = GetSingleSelectedTimerNode();
1996 Если (!SelectedNode.IsValid() || SelectedNode->GetType() == ETimerNodeType::Group)
1998   Завершает вызов без значения
2001 Объявляет — TSharedPtr<STimingView> TimingView = GetTimingView();
2002 Если (!TimingView.IsValid())
2004   Завершает вызов без значения
2007 Вызывает TimingView->SelectEventInstance(SelectedNode->GetTimerId(), EventType, false)
```

<a id="sym-980309"></a>

## UE::Insights::TimingProfiler::STimerTreeView::ContextMenu_FindInstanceInSelection_CanExecute

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimerTreeView.cpp, строка 2012 · function

```
bool UE::Insights::TimingProfiler::STimerTreeView::ContextMenu_FindInstanceInSelection_CanExecute() const
```

AST · строки 2012–2027

```
2014 Объявляет — FTimerNodePtr SelectedNode = GetSingleSelectedTimerNode();
2015 Если (!SelectedNode.IsValid() || SelectedNode->GetType() == ETimerNodeType::Group)
2017   Возвращает false
2020 Объявляет — TSharedPtr<STimingView> TimingView = GetTimingView();
2021 Если (!TimingView.IsValid())
2023   Возвращает false
2026 Возвращает TimingView->GetSelectionEndTime() > TimingView->GetSelectionStartTime()
```

<a id="sym-980310"></a>

## UE::Insights::TimingProfiler::STimerTreeView::ContextMenu_FindInstanceInSelection_Execute

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimerTreeView.cpp, строка 2031 · function

```
void UE::Insights::TimingProfiler::STimerTreeView::ContextMenu_FindInstanceInSelection_Execute(ESelectEventType EventType) const
```

AST · строки 2031–2046

```
2033 Объявляет — FTimerNodePtr SelectedNode = GetSingleSelectedTimerNode();
2034 Если (!SelectedNode.IsValid() || SelectedNode->GetType() == ETimerNodeType::Group)
2036   Завершает вызов без значения
2039 Объявляет — TSharedPtr<STimingView> TimingView = GetTimingView();
2040 Если (!TimingView.IsValid())
2042   Завершает вызов без значения
2045 Вызывает TimingView->SelectEventInstance(SelectedNode->GetTimerId(), EventType, true)
```

<a id="sym-980311"></a>

## UE::Insights::TimingProfiler::STimerTreeView::GetProfilerWindow

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimerTreeView.cpp, строка 2052 · function

```
TSharedPtr<STimingProfilerWindow> UE::Insights::TimingProfiler::STimerTreeView::GetProfilerWindow() const
```

AST · строки 2052–2055

```
2054 Возвращает FTimingProfilerManager::Get()->GetProfilerWindow()
```

<a id="sym-980312"></a>

## UE::Insights::TimingProfiler::STimerTreeView::GetTimingView

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimerTreeView.cpp, строка 2059 · function

```
TSharedPtr<STimingView> UE::Insights::TimingProfiler::STimerTreeView::GetTimingView() const
```

AST · строки 2059–2063

```
2061 Объявляет — TSharedPtr<STimingProfilerWindow> ProfilerWindow = GetProfilerWindow();
2062 Возвращает ProfilerWindow.IsValid() ? ProfilerWindow->GetTimingView() : nullptr
```

<a id="sym-980313"></a>

## UE::Insights::TimingProfiler::STimerTreeView::OnKeyDown

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimerTreeView.cpp, строка 2067 · function

```
FReply UE::Insights::TimingProfiler::STimerTreeView::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

AST · строки 2067–2070

```
2069 Возвращает CommandList->ProcessCommandBindings(InKeyEvent) == true ? FReply::Handled() : FReply::Unhandled()
```

<a id="sym-980314"></a>

## UE::Insights::TimingProfiler::STimerTreeView::STimerTreeView

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimerTreeView.h, строка 60 · prototype

```
UE::Insights::TimingProfiler::STimerTreeView::STimerTreeView()
```

[Разбор связанной реализации](symbols-0981.md#sym-980226)

Комментарий исходника

```
Default constructor.
```

<a id="sym-980315"></a>

## UE::Insights::TimingProfiler::STimerTreeView::~STimerTreeView

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimerTreeView.h, строка 63 · prototype

```
UE::Insights::TimingProfiler::STimerTreeView::~STimerTreeView()
```

[Разбор связанной реализации](symbols-0981.md#sym-980227)

Комментарий исходника

```
Virtual destructor.
```

<a id="sym-980316"></a>

## UE::Insights::TimingProfiler::STimerTreeView::SLATE_BEGIN_ARGS

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimerTreeView.h, строка 65 · function

```
UE::Insights::TimingProfiler::STimerTreeView::SLATE_BEGIN_ARGS(STimerTreeView)
```

AST · строки 65–65

```
65 Пустое тело функции.
```

<a id="sym-980317"></a>

## UE::Insights::TimingProfiler::STimerTreeView::SLATE_END_ARGS

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimerTreeView.h, строка 66 · prototype

```
UE::Insights::TimingProfiler::STimerTreeView::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-980318"></a>

## UE::Insights::TimingProfiler::STimerTreeView::Reset

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimerTreeView.h, строка 74 · prototype

```
void UE::Insights::TimingProfiler::STimerTreeView::Reset()
```

[Разбор связанной реализации](symbols-0981.md#sym-980282)

<a id="sym-980319"></a>

## UE::Insights::TimingProfiler::STimerTreeView::SetTree

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimerTreeView.h, строка 76 · prototype

```
void UE::Insights::TimingProfiler::STimerTreeView::SetTree(const TraceServices::FTimingProfilerButterflyNode & Root)
```

[Разбор связанной реализации](symbols-0981.md#sym-980283)

<a id="sym-980320"></a>

## UE::Insights::TimingProfiler::STimerTreeView::GetTreeNodes

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimerTreeView.h, строка 78 · function

```
TArray<FTimerNodePtr> & UE::Insights::TimingProfiler::STimerTreeView::GetTreeNodes()
```

Границы Ctags · строки 78–78

```
78 Возвращает TreeNodes
```

<a id="sym-980321"></a>

## UE::Insights::TimingProfiler::STimerTreeView::GetTimerNode

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimerTreeView.h, строка 80 · prototype

```
FTimerNodePtr UE::Insights::TimingProfiler::STimerTreeView::GetTimerNode(uint32 TimerId) const
```

[Разбор связанной реализации](symbols-0981.md#sym-980287)

<a id="sym-980322"></a>

## UE::Insights::TimingProfiler::STimerTreeView::OnKeyDown

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimerTreeView.h, строка 82 · prototype

```
FReply UE::Insights::TimingProfiler::STimerTreeView::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

[Разбор связанной реализации](symbols-0981.md#sym-980313)

<a id="sym-980323"></a>

## UE::Insights::TimingProfiler::STimerTreeView::InitCommandList

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimerTreeView.h, строка 85 · prototype

```
void UE::Insights::TimingProfiler::STimerTreeView::InitCommandList()
```

[Разбор связанной реализации](symbols-0981.md#sym-980228)

<a id="sym-980324"></a>

## UE::Insights::TimingProfiler::STimerTreeView::CreateTimerNodeRec

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimerTreeView.h, строка 87 · prototype

```
FTimerNodePtr UE::Insights::TimingProfiler::STimerTreeView::CreateTimerNodeRec(const TraceServices::FTimingProfilerButterflyNode & Node,const TraceServices::ITimingProfilerProvider & TimingProfilerProvider)
```

[Разбор связанной реализации](symbols-0981.md#sym-980284)

<a id="sym-980325"></a>

## UE::Insights::TimingProfiler::STimerTreeView::ExpandNodesRec

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimerTreeView.h, строка 88 · prototype

```
void UE::Insights::TimingProfiler::STimerTreeView::ExpandNodesRec(FTimerNodePtr NodePtr,int32 Depth)
```

[Разбор связанной реализации](symbols-0981.md#sym-980286)

<a id="sym-980326"></a>

## UE::Insights::TimingProfiler::STimerTreeView::TreeView_GetMenuContent

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimerTreeView.h, строка 93 · prototype

```
TSharedPtr<SWidget> UE::Insights::TimingProfiler::STimerTreeView::TreeView_GetMenuContent()
```

Реализация для этой записи пока не установлена.

<a id="sym-980327"></a>

## UE::Insights::TimingProfiler::STimerTreeView::TreeView_BuildSortByMenu

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimerTreeView.h, строка 94 · prototype

```
void UE::Insights::TimingProfiler::STimerTreeView::TreeView_BuildSortByMenu(FMenuBuilder & MenuBuilder)
```

[Разбор связанной реализации](symbols-0981.md#sym-980234)

<a id="sym-980328"></a>

## UE::Insights::TimingProfiler::STimerTreeView::TreeView_BuildViewColumnMenu

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimerTreeView.h, строка 95 · prototype

```
void UE::Insights::TimingProfiler::STimerTreeView::TreeView_BuildViewColumnMenu(FMenuBuilder & MenuBuilder)
```

[Разбор связанной реализации](symbols-0981.md#sym-980235)

<a id="sym-980329"></a>

## UE::Insights::TimingProfiler::STimerTreeView::ContextMenu_CopyToClipboard_CanExecute

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimerTreeView.h, строка 100 · prototype

```
bool UE::Insights::TimingProfiler::STimerTreeView::ContextMenu_CopyToClipboard_CanExecute() const
```

[Разбор связанной реализации](symbols-0981.md#sym-980300)

<a id="sym-980330"></a>

## UE::Insights::TimingProfiler::STimerTreeView::ContextMenu_CopyToClipboard_Execute

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimerTreeView.h, строка 101 · prototype

```
void UE::Insights::TimingProfiler::STimerTreeView::ContextMenu_CopyToClipboard_Execute()
```

[Разбор связанной реализации](symbols-0981.md#sym-980301)

<a id="sym-980331"></a>

## UE::Insights::TimingProfiler::STimerTreeView::ContextMenu_CopyTimerNameToClipboard_CanExecute

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimerTreeView.h, строка 103 · prototype

```
bool UE::Insights::TimingProfiler::STimerTreeView::ContextMenu_CopyTimerNameToClipboard_CanExecute() const
```

[Разбор связанной реализации](symbols-0981.md#sym-980302)

<a id="sym-980332"></a>

## UE::Insights::TimingProfiler::STimerTreeView::ContextMenu_CopyTimerNameToClipboard_Execute

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimerTreeView.h, строка 104 · prototype

```
void UE::Insights::TimingProfiler::STimerTreeView::ContextMenu_CopyTimerNameToClipboard_Execute()
```

[Разбор связанной реализации](symbols-0981.md#sym-980303)

<a id="sym-980333"></a>

## UE::Insights::TimingProfiler::STimerTreeView::ContextMenu_OpenSource_CanExecute

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimerTreeView.h, строка 109 · prototype

```
bool UE::Insights::TimingProfiler::STimerTreeView::ContextMenu_OpenSource_CanExecute() const
```

[Разбор связанной реализации](symbols-0981.md#sym-980304)

<a id="sym-980334"></a>

## UE::Insights::TimingProfiler::STimerTreeView::ContextMenu_OpenSource_Execute

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimerTreeView.h, строка 110 · prototype

```
void UE::Insights::TimingProfiler::STimerTreeView::ContextMenu_OpenSource_Execute() const
```

[Разбор связанной реализации](symbols-0981.md#sym-980305)

<a id="sym-980335"></a>

## UE::Insights::TimingProfiler::STimerTreeView::OpenSourceFileInIDE

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimerTreeView.h, строка 112 · prototype

```
void UE::Insights::TimingProfiler::STimerTreeView::OpenSourceFileInIDE(FTimerNodePtr InNode) const
```

[Разбор связанной реализации](symbols-0981.md#sym-980306)

<a id="sym-980336"></a>

## UE::Insights::TimingProfiler::STimerTreeView::ContextMenu_GenerateNewColor_CanExecute

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimerTreeView.h, строка 117 · prototype

```
bool UE::Insights::TimingProfiler::STimerTreeView::ContextMenu_GenerateNewColor_CanExecute() const
```

Реализация для этой записи пока не установлена.

<a id="sym-980337"></a>

## UE::Insights::TimingProfiler::STimerTreeView::ContextMenu_GenerateNewColor_Execute

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimerTreeView.h, строка 118 · prototype

```
void UE::Insights::TimingProfiler::STimerTreeView::ContextMenu_GenerateNewColor_Execute() const
```

Реализация для этой записи пока не установлена.

<a id="sym-980338"></a>

## UE::Insights::TimingProfiler::STimerTreeView::TreeView_BuildPlotTimerMenu

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimerTreeView.h, строка 123 · prototype

```
void UE::Insights::TimingProfiler::STimerTreeView::TreeView_BuildPlotTimerMenu(FMenuBuilder & MenuBuilder)
```

[Разбор связанной реализации](symbols-0981.md#sym-980236)

<a id="sym-980339"></a>

## UE::Insights::TimingProfiler::STimerTreeView::TreeView_FindMenu

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimerTreeView.h, строка 128 · prototype

```
void UE::Insights::TimingProfiler::STimerTreeView::TreeView_FindMenu(FMenuBuilder & MenuBuilder)
```

[Разбор связанной реализации](symbols-0981.md#sym-980239)

<a id="sym-980340"></a>

## UE::Insights::TimingProfiler::STimerTreeView::ContextMenu_FindInstance_CanExecute

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimerTreeView.h, строка 130 · prototype

```
bool UE::Insights::TimingProfiler::STimerTreeView::ContextMenu_FindInstance_CanExecute() const
```

[Разбор связанной реализации](symbols-0981.md#sym-980307)

<a id="sym-980341"></a>

## UE::Insights::TimingProfiler::STimerTreeView::ContextMenu_FindInstance_Execute

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimerTreeView.h, строка 131 · prototype

```
void UE::Insights::TimingProfiler::STimerTreeView::ContextMenu_FindInstance_Execute(ESelectEventType EventType) const
```

[Разбор связанной реализации](symbols-0981.md#sym-980308)

<a id="sym-980342"></a>

## UE::Insights::TimingProfiler::STimerTreeView::ContextMenu_FindInstanceInSelection_CanExecute

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimerTreeView.h, строка 133 · prototype

```
bool UE::Insights::TimingProfiler::STimerTreeView::ContextMenu_FindInstanceInSelection_CanExecute() const
```

[Разбор связанной реализации](symbols-0981.md#sym-980309)

<a id="sym-980343"></a>

## UE::Insights::TimingProfiler::STimerTreeView::ContextMenu_FindInstanceInSelection_Execute

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimerTreeView.h, строка 134 · prototype

```
void UE::Insights::TimingProfiler::STimerTreeView::ContextMenu_FindInstanceInSelection_Execute(ESelectEventType EventType) const
```

[Разбор связанной реализации](symbols-0981.md#sym-980310)

<a id="sym-980344"></a>

## UE::Insights::TimingProfiler::STimerTreeView::InitializeAndShowHeaderColumns

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimerTreeView.h, строка 139 · prototype

```
void UE::Insights::TimingProfiler::STimerTreeView::InitializeAndShowHeaderColumns()
```

[Разбор связанной реализации](symbols-0981.md#sym-980240)

<a id="sym-980345"></a>

## UE::Insights::TimingProfiler::STimerTreeView::GetColumnHeaderText

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimerTreeView.h, строка 141 · prototype

```
FText UE::Insights::TimingProfiler::STimerTreeView::GetColumnHeaderText(const FName ColumnId) const
```

[Разбор связанной реализации](symbols-0981.md#sym-980241)

<a id="sym-980346"></a>

## UE::Insights::TimingProfiler::STimerTreeView::TreeViewHeaderRow_GenerateColumnMenu

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimerTreeView.h, строка 143 · prototype

```
TSharedRef<SWidget> UE::Insights::TimingProfiler::STimerTreeView::TreeViewHeaderRow_GenerateColumnMenu(const FTableColumn & Column)
```

[Разбор связанной реализации](symbols-0981.md#sym-980242)

<a id="sym-980347"></a>

## UE::Insights::TimingProfiler::STimerTreeView::TreeView_Refresh

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimerTreeView.h, строка 148 · prototype

```
void UE::Insights::TimingProfiler::STimerTreeView::TreeView_Refresh()
```

[Разбор связанной реализации](symbols-0981.md#sym-980243)

<a id="sym-980348"></a>

## UE::Insights::TimingProfiler::STimerTreeView::TreeView_OnGetChildren

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimerTreeView.h, строка 155 · prototype

```
void UE::Insights::TimingProfiler::STimerTreeView::TreeView_OnGetChildren(FTimerNodePtr InParent,TArray<FTimerNodePtr> & OutChildren)
```

[Разбор связанной реализации](symbols-0981.md#sym-980246)

Комментарий исходника

```
Called by STreeView to retrieves the children for the specified parent item.
@param InParent    - The parent node to retrieve the children from.
@param OutChildren - List of children for the parent node.
```

<a id="sym-980349"></a>

## UE::Insights::TimingProfiler::STimerTreeView::TreeView_OnSelectionChanged

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimerTreeView.h, строка 158 · prototype

```
void UE::Insights::TimingProfiler::STimerTreeView::TreeView_OnSelectionChanged(FTimerNodePtr SelectedItem,ESelectInfo::Type SelectInfo)
```

[Разбор связанной реализации](symbols-0981.md#sym-980244)

Комментарий исходника

```
Called by STreeView when selection has changed.
```

<a id="sym-980350"></a>

## UE::Insights::TimingProfiler::STimerTreeView::GetSingleSelectedTimerNode

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimerTreeView.h, строка 160 · prototype

```
FTimerNodePtr UE::Insights::TimingProfiler::STimerTreeView::GetSingleSelectedTimerNode() const
```

[Разбор связанной реализации](symbols-0981.md#sym-980245)

<a id="sym-980351"></a>

## UE::Insights::TimingProfiler::STimerTreeView::TreeView_OnMouseButtonDoubleClick

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimerTreeView.h, строка 163 · prototype

```
void UE::Insights::TimingProfiler::STimerTreeView::TreeView_OnMouseButtonDoubleClick(FTimerNodePtr TreeNode)
```

[Разбор связанной реализации](symbols-0981.md#sym-980247)

Комментарий исходника

```
Called by STreeView when a tree item is double clicked.
```

<a id="sym-980352"></a>

## UE::Insights::TimingProfiler::STimerTreeView::TreeView_OnGenerateRow

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimerTreeView.h, строка 169 · prototype

```
TSharedRef<ITableRow> UE::Insights::TimingProfiler::STimerTreeView::TreeView_OnGenerateRow(FTimerNodePtr TreeNode,const TSharedRef<STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-0981.md#sym-980248)

Комментарий исходника

```
Called by STreeView to generate a table row for the specified item.
```

<a id="sym-980353"></a>

## UE::Insights::TimingProfiler::STimerTreeView::TableRow_ShouldBeEnabled

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimerTreeView.h, строка 171 · prototype

```
bool UE::Insights::TimingProfiler::STimerTreeView::TableRow_ShouldBeEnabled(FTimerNodePtr NodePtr) const
```

[Разбор связанной реализации](symbols-0981.md#sym-980249)

<a id="sym-980354"></a>

## UE::Insights::TimingProfiler::STimerTreeView::TableRow_SetHoveredCell

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimerTreeView.h, строка 173 · prototype

```
void UE::Insights::TimingProfiler::STimerTreeView::TableRow_SetHoveredCell(TSharedPtr<FTable> TablePtr,TSharedPtr<FTableColumn> ColumnPtr,FTimerNodePtr NodePtr)
```

[Разбор связанной реализации](symbols-0981.md#sym-980250)

<a id="sym-980355"></a>

## UE::Insights::TimingProfiler::STimerTreeView::TableRow_GetColumnOutlineHAlignment

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimerTreeView.h, строка 174 · prototype

```
EHorizontalAlignment UE::Insights::TimingProfiler::STimerTreeView::TableRow_GetColumnOutlineHAlignment(const FName ColumnId) const
```

[Разбор связанной реализации](symbols-0981.md#sym-980251)

<a id="sym-980356"></a>

## UE::Insights::TimingProfiler::STimerTreeView::TableRow_GetHighlightText

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimerTreeView.h, строка 176 · prototype

```
FText UE::Insights::TimingProfiler::STimerTreeView::TableRow_GetHighlightText() const
```

[Разбор связанной реализации](symbols-0981.md#sym-980252)

<a id="sym-980357"></a>

## UE::Insights::TimingProfiler::STimerTreeView::GetDefaultColumnBeingSorted

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimerTreeView.h, строка 181 · prototype

```
const FName UE::Insights::TimingProfiler::STimerTreeView::GetDefaultColumnBeingSorted()
```

[Разбор связанной реализации](symbols-0981.md#sym-980253)

<a id="sym-980358"></a>

## UE::Insights::TimingProfiler::STimerTreeView::GetDefaultColumnSortMode

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimerTreeView.h, строка 182 · prototype

```
const EColumnSortMode::Type UE::Insights::TimingProfiler::STimerTreeView::GetDefaultColumnSortMode()
```

[Разбор связанной реализации](symbols-0981.md#sym-980254)

<a id="sym-980359"></a>

## UE::Insights::TimingProfiler::STimerTreeView::CreateSortings

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimerTreeView.h, строка 184 · prototype

```
void UE::Insights::TimingProfiler::STimerTreeView::CreateSortings()
```

[Разбор связанной реализации](symbols-0981.md#sym-980255)

<a id="sym-980360"></a>

## UE::Insights::TimingProfiler::STimerTreeView::UpdateCurrentSortingByColumn

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimerTreeView.h, строка 186 · prototype

```
void UE::Insights::TimingProfiler::STimerTreeView::UpdateCurrentSortingByColumn()
```

[Разбор связанной реализации](symbols-0981.md#sym-980256)

<a id="sym-980361"></a>

## UE::Insights::TimingProfiler::STimerTreeView::SortTreeNodes

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimerTreeView.h, строка 187 · prototype

```
void UE::Insights::TimingProfiler::STimerTreeView::SortTreeNodes()
```

[Разбор связанной реализации](symbols-0981.md#sym-980257)

<a id="sym-980362"></a>

## UE::Insights::TimingProfiler::STimerTreeView::SortTreeNodesRec

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimerTreeView.h, строка 188 · prototype

```
void UE::Insights::TimingProfiler::STimerTreeView::SortTreeNodesRec(FTimerNode & Node,const ITableCellValueSorter & Sorter)
```

[Разбор связанной реализации](symbols-0981.md#sym-980258)

<a id="sym-980363"></a>

## UE::Insights::TimingProfiler::STimerTreeView::GetSortModeForColumn

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimerTreeView.h, строка 190 · prototype

```
EColumnSortMode::Type UE::Insights::TimingProfiler::STimerTreeView::GetSortModeForColumn(const FName ColumnId) const
```

[Разбор связанной реализации](symbols-0981.md#sym-980259)

<a id="sym-980364"></a>

## UE::Insights::TimingProfiler::STimerTreeView::SetSortModeForColumn

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimerTreeView.h, строка 191 · prototype

```
void UE::Insights::TimingProfiler::STimerTreeView::SetSortModeForColumn(const FName & ColumnId,EColumnSortMode::Type SortMode)
```

[Разбор связанной реализации](symbols-0981.md#sym-980260)

<a id="sym-980365"></a>

## UE::Insights::TimingProfiler::STimerTreeView::OnSortModeChanged

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimerTreeView.h, строка 192 · prototype

```
void UE::Insights::TimingProfiler::STimerTreeView::OnSortModeChanged(const EColumnSortPriority::Type SortPriority,const FName & ColumnId,const EColumnSortMode::Type SortMode)
```

[Разбор связанной реализации](symbols-0981.md#sym-980261)

<a id="sym-980366"></a>

## UE::Insights::TimingProfiler::STimerTreeView::HeaderMenu_SortMode_IsChecked

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimerTreeView.h, строка 198 · prototype

```
bool UE::Insights::TimingProfiler::STimerTreeView::HeaderMenu_SortMode_IsChecked(const FName ColumnId,const EColumnSortMode::Type InSortMode)
```

[Разбор связанной реализации](symbols-0981.md#sym-980262)

Комментарий исходника

```
SortMode (HeaderMenu)
```

<a id="sym-980367"></a>

## UE::Insights::TimingProfiler::STimerTreeView::HeaderMenu_SortMode_CanExecute

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimerTreeView.h, строка 199 · prototype

```
bool UE::Insights::TimingProfiler::STimerTreeView::HeaderMenu_SortMode_CanExecute(const FName ColumnId,const EColumnSortMode::Type InSortMode) const
```

[Разбор связанной реализации](symbols-0981.md#sym-980263)

<a id="sym-980368"></a>

## UE::Insights::TimingProfiler::STimerTreeView::HeaderMenu_SortMode_Execute

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimerTreeView.h, строка 200 · prototype

```
void UE::Insights::TimingProfiler::STimerTreeView::HeaderMenu_SortMode_Execute(const FName ColumnId,const EColumnSortMode::Type InSortMode)
```

[Разбор связанной реализации](symbols-0981.md#sym-980264)

<a id="sym-980369"></a>

## UE::Insights::TimingProfiler::STimerTreeView::ContextMenu_SortMode_IsChecked

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimerTreeView.h, строка 203 · prototype

```
bool UE::Insights::TimingProfiler::STimerTreeView::ContextMenu_SortMode_IsChecked(const EColumnSortMode::Type InSortMode)
```

[Разбор связанной реализации](symbols-0981.md#sym-980265)

Комментарий исходника

```
SortMode (ContextMenu)
```

<a id="sym-980370"></a>

## UE::Insights::TimingProfiler::STimerTreeView::ContextMenu_SortMode_CanExecute

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimerTreeView.h, строка 204 · prototype

```
bool UE::Insights::TimingProfiler::STimerTreeView::ContextMenu_SortMode_CanExecute(const EColumnSortMode::Type InSortMode) const
```

[Разбор связанной реализации](symbols-0981.md#sym-980266)

<a id="sym-980371"></a>

## UE::Insights::TimingProfiler::STimerTreeView::ContextMenu_SortMode_Execute

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimerTreeView.h, строка 205 · prototype

```
void UE::Insights::TimingProfiler::STimerTreeView::ContextMenu_SortMode_Execute(const EColumnSortMode::Type InSortMode)
```

[Разбор связанной реализации](symbols-0981.md#sym-980267)

<a id="sym-980372"></a>

## UE::Insights::TimingProfiler::STimerTreeView::ContextMenu_SortByColumn_IsChecked

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimerTreeView.h, строка 208 · prototype

```
bool UE::Insights::TimingProfiler::STimerTreeView::ContextMenu_SortByColumn_IsChecked(const FName ColumnId)
```

[Разбор связанной реализации](symbols-0981.md#sym-980268)

Комментарий исходника

```
SortByColumn (ContextMenu)
```

<a id="sym-980373"></a>

## UE::Insights::TimingProfiler::STimerTreeView::ContextMenu_SortByColumn_CanExecute

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimerTreeView.h, строка 209 · prototype

```
bool UE::Insights::TimingProfiler::STimerTreeView::ContextMenu_SortByColumn_CanExecute(const FName ColumnId) const
```

[Разбор связанной реализации](symbols-0981.md#sym-980269)

<a id="sym-980374"></a>

## UE::Insights::TimingProfiler::STimerTreeView::ContextMenu_SortByColumn_Execute

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimerTreeView.h, строка 210 · prototype

```
void UE::Insights::TimingProfiler::STimerTreeView::ContextMenu_SortByColumn_Execute(const FName ColumnId)
```

[Разбор связанной реализации](symbols-0981.md#sym-980270)

<a id="sym-980375"></a>

## UE::Insights::TimingProfiler::STimerTreeView::CanShowColumn

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimerTreeView.h, строка 216 · prototype

```
bool UE::Insights::TimingProfiler::STimerTreeView::CanShowColumn(const FName ColumnId) const
```

[Разбор связанной реализации](symbols-0981.md#sym-980271)

Комментарий исходника

```
ShowColumn
```

<a id="sym-980376"></a>

## UE::Insights::TimingProfiler::STimerTreeView::ShowColumn

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimerTreeView.h, строка 217 · prototype

```
void UE::Insights::TimingProfiler::STimerTreeView::ShowColumn(const FName ColumnId)
```

[Разбор связанной реализации](symbols-0981.md#sym-980272)

<a id="sym-980377"></a>

## UE::Insights::TimingProfiler::STimerTreeView::CanHideColumn

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimerTreeView.h, строка 220 · prototype

```
bool UE::Insights::TimingProfiler::STimerTreeView::CanHideColumn(const FName ColumnId) const
```

[Разбор связанной реализации](symbols-0981.md#sym-980273)

Комментарий исходника

```
HideColumn
```

<a id="sym-980378"></a>

## UE::Insights::TimingProfiler::STimerTreeView::HideColumn

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimerTreeView.h, строка 221 · prototype

```
void UE::Insights::TimingProfiler::STimerTreeView::HideColumn(const FName ColumnId)
```

[Разбор связанной реализации](symbols-0981.md#sym-980274)

<a id="sym-980379"></a>

## UE::Insights::TimingProfiler::STimerTreeView::IsColumnVisible

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimerTreeView.h, строка 224 · prototype

```
bool UE::Insights::TimingProfiler::STimerTreeView::IsColumnVisible(const FName ColumnId) const
```

[Разбор связанной реализации](symbols-0981.md#sym-980275)

Комментарий исходника

```
ToggleColumnVisibility
```

<a id="sym-980380"></a>

## UE::Insights::TimingProfiler::STimerTreeView::CanToggleColumnVisibility

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimerTreeView.h, строка 225 · prototype

```
bool UE::Insights::TimingProfiler::STimerTreeView::CanToggleColumnVisibility(const FName ColumnId) const
```

[Разбор связанной реализации](symbols-0981.md#sym-980276)

<a id="sym-980381"></a>

## UE::Insights::TimingProfiler::STimerTreeView::ToggleColumnVisibility

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimerTreeView.h, строка 226 · prototype

```
void UE::Insights::TimingProfiler::STimerTreeView::ToggleColumnVisibility(const FName ColumnId)
```

[Разбор связанной реализации](symbols-0981.md#sym-980277)

<a id="sym-980382"></a>

## UE::Insights::TimingProfiler::STimerTreeView::ContextMenu_ShowAllColumns_CanExecute

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimerTreeView.h, строка 229 · prototype

```
bool UE::Insights::TimingProfiler::STimerTreeView::ContextMenu_ShowAllColumns_CanExecute() const
```

[Разбор связанной реализации](symbols-0981.md#sym-980278)

Комментарий исходника

```
ShowAllColumns (ContextMenu)
```

<a id="sym-980383"></a>

## UE::Insights::TimingProfiler::STimerTreeView::ContextMenu_ShowAllColumns_Execute

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimerTreeView.h, строка 230 · prototype

```
void UE::Insights::TimingProfiler::STimerTreeView::ContextMenu_ShowAllColumns_Execute()
```

[Разбор связанной реализации](symbols-0981.md#sym-980279)

<a id="sym-980384"></a>

## UE::Insights::TimingProfiler::STimerTreeView::ContextMenu_ResetColumns_CanExecute

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimerTreeView.h, строка 233 · prototype

```
bool UE::Insights::TimingProfiler::STimerTreeView::ContextMenu_ResetColumns_CanExecute() const
```

[Разбор связанной реализации](symbols-0981.md#sym-980280)

Комментарий исходника

```
ResetColumns (ContextMenu)
```

<a id="sym-980385"></a>

## UE::Insights::TimingProfiler::STimerTreeView::ContextMenu_ResetColumns_Execute

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimerTreeView.h, строка 234 · prototype

```
void UE::Insights::TimingProfiler::STimerTreeView::ContextMenu_ResetColumns_Execute()
```

[Разбор связанной реализации](symbols-0981.md#sym-980281)

<a id="sym-980386"></a>

## UE::Insights::TimingProfiler::STimerTreeView::ToggleTimingViewEventFilter

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimerTreeView.h, строка 239 · prototype

```
void UE::Insights::TimingProfiler::STimerTreeView::ToggleTimingViewEventFilter(FTimerNodePtr TimerNode) const
```

[Разбор связанной реализации](symbols-0981.md#sym-980289)

<a id="sym-980387"></a>

## UE::Insights::TimingProfiler::STimerTreeView::GetTimingViewMainGraphTrack

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimerTreeView.h, строка 244 · prototype

```
TSharedPtr<FTimingGraphTrack> UE::Insights::TimingProfiler::STimerTreeView::GetTimingViewMainGraphTrack() const
```

[Разбор связанной реализации](symbols-0981.md#sym-980290)

<a id="sym-980388"></a>

## UE::Insights::TimingProfiler::STimerTreeView::GetFrameTrack

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimerTreeView.h, строка 245 · prototype

```
TSharedPtr<SFrameTrack> UE::Insights::TimingProfiler::STimerTreeView::GetFrameTrack() const
```

[Разбор связанной реализации](symbols-0981.md#sym-980291)

<a id="sym-980389"></a>

## UE::Insights::TimingProfiler::STimerTreeView::ToggleGraphInstanceSeries

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimerTreeView.h, строка 247 · prototype

```
void UE::Insights::TimingProfiler::STimerTreeView::ToggleGraphInstanceSeries(TSharedRef<FTimingGraphTrack> GraphTrack,FTimerNodeRef NodePtr) const
```

[Разбор связанной реализации](symbols-0981.md#sym-980292)

<a id="sym-980390"></a>

## UE::Insights::TimingProfiler::STimerTreeView::IsInstanceSeriesInTimingViewMainGraph

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimerTreeView.h, строка 248 · prototype

```
bool UE::Insights::TimingProfiler::STimerTreeView::IsInstanceSeriesInTimingViewMainGraph(FTimerNodePtr TimerNode) const
```

[Разбор связанной реализации](symbols-0981.md#sym-980293)

<a id="sym-980391"></a>

## UE::Insights::TimingProfiler::STimerTreeView::ToggleTimingViewMainGraphEventInstanceSeries

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimerTreeView.h, строка 249 · prototype

```
void UE::Insights::TimingProfiler::STimerTreeView::ToggleTimingViewMainGraphEventInstanceSeries(FTimerNodePtr TimerNode) const
```

[Разбор связанной реализации](symbols-0981.md#sym-980294)

<a id="sym-980392"></a>

## UE::Insights::TimingProfiler::STimerTreeView::ToggleGraphFrameStatsSeries

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimerTreeView.h, строка 251 · prototype

```
void UE::Insights::TimingProfiler::STimerTreeView::ToggleGraphFrameStatsSeries(TSharedRef<FTimingGraphTrack> GraphTrack,FTimerNodeRef NodePtr,ETraceFrameType FrameType) const
```

[Разбор связанной реализации](symbols-0981.md#sym-980295)

<a id="sym-980393"></a>

## UE::Insights::TimingProfiler::STimerTreeView::IsFrameStatsSeriesInTimingViewMainGraph

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimerTreeView.h, строка 252 · prototype

```
bool UE::Insights::TimingProfiler::STimerTreeView::IsFrameStatsSeriesInTimingViewMainGraph(FTimerNodePtr TimerNode,ETraceFrameType FrameType) const
```

[Разбор связанной реализации](symbols-0981.md#sym-980296)

<a id="sym-980394"></a>

## UE::Insights::TimingProfiler::STimerTreeView::ToggleTimingViewMainGraphEventFrameStatsSeries

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimerTreeView.h, строка 253 · prototype

```
void UE::Insights::TimingProfiler::STimerTreeView::ToggleTimingViewMainGraphEventFrameStatsSeries(FTimerNodePtr TimerNode,ETraceFrameType FrameType) const
```

[Разбор связанной реализации](symbols-0981.md#sym-980297)

<a id="sym-980395"></a>

## UE::Insights::TimingProfiler::STimerTreeView::IsSeriesInFrameTrack

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimerTreeView.h, строка 255 · prototype

```
bool UE::Insights::TimingProfiler::STimerTreeView::IsSeriesInFrameTrack(FTimerNodePtr TimerNode,ETraceFrameType FrameType) const
```

[Разбор связанной реализации](symbols-0981.md#sym-980298)

<a id="sym-980396"></a>

## UE::Insights::TimingProfiler::STimerTreeView::ToggleFrameTrackSeries

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimerTreeView.h, строка 256 · prototype

```
void UE::Insights::TimingProfiler::STimerTreeView::ToggleFrameTrackSeries(FTimerNodePtr TimerNode,ETraceFrameType FrameType) const
```

[Разбор связанной реализации](symbols-0981.md#sym-980299)

<a id="sym-980397"></a>

## UE::Insights::TimingProfiler::STimerTreeView::GetProfilerWindow

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimerTreeView.h, строка 260 · prototype

```
TSharedPtr<STimingProfilerWindow> UE::Insights::TimingProfiler::STimerTreeView::GetProfilerWindow() const
```

[Разбор связанной реализации](symbols-0981.md#sym-980311)

<a id="sym-980398"></a>

## UE::Insights::TimingProfiler::STimerTreeView::GetTimingView

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimerTreeView.h, строка 261 · prototype

```
TSharedPtr<STimingView> UE::Insights::TimingProfiler::STimerTreeView::GetTimingView() const
```

[Разбор связанной реализации](symbols-0981.md#sym-980312)

<a id="sym-980399"></a>

## UE::Insights::TimingProfiler::STimerTreeView::GetTimerNodeRec

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimerTreeView.h, строка 263 · prototype

```
FTimerNodePtr UE::Insights::TimingProfiler::STimerTreeView::GetTimerNodeRec(uint32 TimerId,const FTimerNodePtr TimerNode) const
```

[Разбор связанной реализации](symbols-0981.md#sym-980288)

<a id="sym-980400"></a>

## UE::Insights::TimingProfiler::FTimersViewCommands::FTimersViewCommands

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimersView.cpp, строка 78 · function

```
UE::Insights::TimingProfiler::FTimersViewCommands::FTimersViewCommands()
```

AST · строки 78–85

```
79 Инициализирует — : TCommands<FTimersViewCommands>( TEXT("TimersViewCommands"), NSLOCTEXT("Contexts", "TimersViewCommands", "Insights - Timers View"), NAME_None, FInsightsStyle::GetStyleSetName())
84 Пустое тело функции.
```

<a id="sym-980401"></a>

## UE::Insights::TimingProfiler::FTimersViewCommands::~FTimersViewCommands

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimersView.cpp, строка 87 · function

```
UE::Insights::TimingProfiler::FTimersViewCommands::~FTimersViewCommands()
```

AST · строки 87–89

```
88 Пустое тело функции.
```

<a id="sym-980402"></a>

## UE::Insights::TimingProfiler::FTimersViewCommands::RegisterCommands

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimersView.cpp, строка 93 · function

```
UE_DISABLE_OPTIMIZATION_SHIP void UE::Insights::TimingProfiler::FTimersViewCommands::RegisterCommands()
```

AST · строки 93–226

```
95 Вызывает UI_COMMAND(Command_CopyToClipboard, "Copy To Clipboard", "Copies the selection (timers and their aggregated statistics) to clipboard.", EUserInterfaceActionType::Button, FInputChord(EModifierKey::Control, EKeys::C))
101 Вызывает UI_COMMAND(Command_CopyNameToClipboard, "Copy Name To Clipboard", "Copies the name of the selected timer to the clipboard.", EUserInterfaceActionType::Button, FInputChord(EModifierKey::Control | EModifierKey::Shift, EKeys::C))
107 Вызывает UI_COMMAND(Command_Export, "Export...", "Exports the selection (timers and their aggregated statistics) to a text file (tab-separated values or comma-separated values).", EUserInterfaceActionType::Button, FInputChord(EModifierKey::Control, EKeys::S))
113 Вызывает UI_COMMAND(Command_ExportTimingEventsSelection, "Export Timing Events (Selection)...", "Exports the timing events to a text file (tab-separated values or comma-separated values).\nOnly exports the timing events of the selected timer(s), for the visible CPU/GPU Thread tracks and in the selected time region (if any).", EUserInterfaceActionType::Button, FInputChord())
119 Вызывает UI_COMMAND(Command_ExportTimingEvents, "Export Timing Events (All)...", "Exports all the timing events (for all CPU/GPU threads) to a text file (tab-separated values or comma-separated values).", EUserInterfaceActionType::Button, FInputChord())
125 Вызывает UI_COMMAND(Command_ExportThreads, "Export Threads...", "Exports the list of threads to a text file (tab-separated values or comma-separated values).", EUserInterfaceActionType::Button, FInputChord())
131 Вызывает UI_COMMAND(Command_ExportTimers, "Export Timers...", "Exports the list of timers to a text file (tab-separated values or comma-separated values).", EUserInterfaceActionType::Button, FInputChord())
137 Вызывает UI_COMMAND(Command_OpenSource, "Open Source", "Opens the source file of the selected timer in the registered IDE.", EUserInterfaceActionType::Button, FInputChord())
143 Вызывает UI_COMMAND(Command_GenerateNewColor, "Generate New Color", "Generates a new random color for the selected timers.", EUserInterfaceActionType::Button, FInputChord())
149 Вызывает UI_COMMAND(Command_EditColor, "Edit Color...", "Changes color for the selected timers.", EUserInterfaceActionType::Button, FInputChord())
155 Вызывает UI_COMMAND(Command_FindFirstInstance, "First Instance", "Navigates to and selects the first timing event instance for the selected timer.", EUserInterfaceActionType::Button, FInputChord())
161 Вызывает UI_COMMAND(Command_FindPreviousInstance, "Previous Instance", "Navigates to and selects the previous timing event instance for the selected timer.", EUserInterfaceActionType::Button, FInputChord(EModifierKey::Shift, EKeys::Comma))
167 Вызывает UI_COMMAND(Command_FindNextInstance, "Next Instance", "Navigates to and selects the next timing event instance for the selected timer.", EUserInterfaceActionType::Button, FInputChord(EModifierKey::Shift, EKeys::Period))
173 Вызывает UI_COMMAND(Command_FindLastInstance, "Last Instance", "Navigates to and selects the last timing event instance for the selected timer.", EUserInterfaceActionType::Button, FInputChord())
179 Вызывает UI_COMMAND(Command_FindMaxInstance, "Maximum Duration Instance", "Navigates to and selects the timing event instance with the maximum duration, for the selected timer.", EUserInterfaceActionType::Button, FInputChord(EModifierKey::Shift, EKeys::Slash))
185 Вызывает UI_COMMAND(Command_FindMinInstance, "Minimum Duration Instance", "Navigates to and selects the timing event instance with the minimum duration, for the selected timer.", EUserInterfaceActionType::Button, FInputChord())
191 Вызывает UI_COMMAND(Command_FindFirstInstanceInSelection, "First Instance in Selection", "Navigates to and selects the first timing event instance for the selected timer, in the selected time range.", EUserInterfaceActionType::Button, FInputChord())
197 Вызывает UI_COMMAND(Command_FindPreviousInstanceInSelection, "Previous Instance in Selection", "Navigates to and selects the previous timing event instance for the selected timer, in the selected time range.", EUserInterfaceActionType::Button, FInputChord(EKeys::Comma))
203 Вызывает UI_COMMAND(Command_FindNextInstanceInSelection, "Next Instance in Selection", "Navigates to and selects the next timing event instance for the selected timer, in the selected time range.", EUserInterfaceActionType::Button, FInputChord(EKeys::Period))
209 Вызывает UI_COMMAND(Command_FindLastInstanceInSelection, "Last Instance in Selection", "Navigates to and selects the last timing event instance for the selected timer, in the selected time range.", EUserInterfaceActionType::Button, FInputChord())
215 Вызывает UI_COMMAND(Command_FindMaxInstanceInSelection, "Maximum Duration Instance in Selection", "Navigates to and selects the timing event instance with the maximum duration, for the selected timer, in the selected time range.", EUserInterfaceActionType::Button, FInputChord(EKeys::Slash))
221 Вызывает UI_COMMAND(Command_FindMinInstanceInSelection, "Minimum Duration Instance in Selection", "Navigates to and selects the timing event instance with the minimum duration, for the selected timer, in the selected time range.", EUserInterfaceActionType::Button, FInputChord())
```

<a id="sym-980403"></a>

## UE::Insights::TimingProfiler::STimersView::STimersView

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimersView.cpp, строка 257 · function

```
UE::Insights::TimingProfiler::STimersView::STimersView()
```

AST · строки 257–264

```
258 Инициализирует — : Table(MakeShared<FTable>()) , ColumnBeingSorted(GetDefaultColumnBeingSorted()) , ColumnSortMode(GetDefaultColumnSortMode()) , Aggregator(MakeShared<FTimerAggregator>())
263 Вызывает FMemory::Memset(bTimerTypeIsVisible, 1)
```

<a id="sym-980404"></a>

## UE::Insights::TimingProfiler::STimersView::~STimersView

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimersView.cpp, строка 268 · function

```
UE::Insights::TimingProfiler::STimersView::~STimersView()
```

AST · строки 268–283

```
270 Вызывает SaveSettings()
271 Вызывает SaveVisibleColumnsSettings()
274 Если (FInsightsManager::Get().IsValid())
276   Вызывает FInsightsManager::Get()->GetSessionChangedEvent().RemoveAll(this)
277   Вызывает FInsightsManager::Get()->GetSessionAnalysisCompletedEvent().RemoveAll(this)
280 Вызывает FTimersViewCommands::Unregister()
282 Вызывает Session.Reset()
```

<a id="sym-980405"></a>

## UE::Insights::TimingProfiler::STimersView::InitCommandList

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimersView.cpp, строка 287 · function

```
void UE::Insights::TimingProfiler::STimersView::InitCommandList()
```

AST · строки 287–313

```
289 Вызывает FTimersViewCommands::Register()
290 Записывает в CommandList значение MakeShared<FUICommandList>()
291 Вызывает CommandList->MapAction(FTimersViewCommands::Get().Command_CopyToClipboard, FExecuteAction::CreateSP(this, &STimersView::ContextMenu_CopyToClipboard_Execute), FCanExecuteAction::CreateSP(this, &STimersView::ContextMenu_CopyToClipboard_CanExecute))
292 Вызывает CommandList->MapAction(FTimersViewCommands::Get().Command_CopyNameToClipboard, FExecuteAction::CreateSP(this, &STimersView::ContextMenu_CopyTimerNameToClipboard_Execute), FCanExecuteAction::CreateSP(this, &STimersView::ContextMenu_CopyTimerNameToClipboard_CanExecute))
293 Вызывает CommandList->MapAction(FTimersViewCommands::Get().Command_Export, FExecuteAction::CreateSP(this, &STimersView::ContextMenu_Export_Execute), FCanExecuteAction::CreateSP(this, &STimersView::ContextMenu_Export_CanExecute))
294 Вызывает CommandList->MapAction(FTimersViewCommands::Get().Command_ExportTimingEventsSelection, FExecuteAction::CreateSP(this, &STimersView::ContextMenu_ExportTimingEventsSelection_Execute), FCanExecuteAction::CreateSP(this, &STimersView::ContextMenu_ExportTimingEventsSelection_CanExecute))
295 Вызывает CommandList->MapAction(FTimersViewCommands::Get().Command_ExportTimingEvents, FExecuteAction::CreateSP(this, &STimersView::ContextMenu_ExportTimingEvents_Execute), FCanExecuteAction::CreateSP(this, &STimersView::ContextMenu_ExportTimingEvents_CanExecute))
296 Вызывает CommandList->MapAction(FTimersViewCommands::Get().Command_ExportThreads, FExecuteAction::CreateSP(this, &STimersView::ContextMenu_ExportThreads_Execute), FCanExecuteAction::CreateSP(this, &STimersView::ContextMenu_ExportThreads_CanExecute))
297 Вызывает CommandList->MapAction(FTimersViewCommands::Get().Command_ExportTimers, FExecuteAction::CreateSP(this, &STimersView::ContextMenu_ExportTimers_Execute), FCanExecuteAction::CreateSP(this, &STimersView::ContextMenu_ExportTimers_CanExecute))
298 Вызывает CommandList->MapAction(FTimersViewCommands::Get().Command_OpenSource, FExecuteAction::CreateSP(this, &STimersView::ContextMenu_OpenSource_Execute), FCanExecuteAction::CreateSP(this, &STimersView::ContextMenu_OpenSource_CanExecute))
299 Вызывает CommandList->MapAction(FTimersViewCommands::Get().Command_GenerateNewColor, FExecuteAction::CreateSP(this, &STimersView::ContextMenu_GenerateNewColor_Execute), FCanExecuteAction::CreateSP(this, &STimersView::ContextMenu_GenerateNewColor_CanExecute))
300 Вызывает CommandList->MapAction(FTimersViewCommands::Get().Command_EditColor, FExecuteAction::CreateSP(this, &STimersView::ContextMenu_EditColor_Execute), FCanExecuteAction::CreateSP(this, &STimersView::ContextMenu_EditColor_CanExecute))
301 Вызывает CommandList->MapAction(FTimersViewCommands::Get().Command_FindFirstInstance, FExecuteAction::CreateSP(this, &STimersView::ContextMenu_FindInstance_Execute, ESelectEventType::First), FCanExecuteAction::CreateSP(this, &STimersView::ContextMenu_FindInstance_CanExecute))
302 Вызывает CommandList->MapAction(FTimersViewCommands::Get().Command_FindPreviousInstance, FExecuteAction::CreateSP(this, &STimersView::ContextMenu_FindInstance_Execute, ESelectEventType::Previous), FCanExecuteAction::CreateSP(this, &STimersView::ContextMenu_FindInstance_CanExecute))
303 Вызывает CommandList->MapAction(FTimersViewCommands::Get().Command_FindNextInstance, FExecuteAction::CreateSP(this, &STimersView::ContextMenu_FindInstance_Execute, ESelectEventType::Next), FCanExecuteAction::CreateSP(this, &STimersView::ContextMenu_FindInstance_CanExecute))
304 Вызывает CommandList->MapAction(FTimersViewCommands::Get().Command_FindLastInstance, FExecuteAction::CreateSP(this, &STimersView::ContextMenu_FindInstance_Execute, ESelectEventType::Last), FCanExecuteAction::CreateSP(this, &STimersView::ContextMenu_FindInstance_CanExecute))
305 Вызывает CommandList->MapAction(FTimersViewCommands::Get().Command_FindMaxInstance, FExecuteAction::CreateSP(this, &STimersView::ContextMenu_FindInstance_Execute, ESelectEventType::Max), FCanExecuteAction::CreateSP(this, &STimersView::ContextMenu_FindInstance_CanExecute))
306 Вызывает CommandList->MapAction(FTimersViewCommands::Get().Command_FindMinInstance, FExecuteAction::CreateSP(this, &STimersView::ContextMenu_FindInstance_Execute, ESelectEventType::Min), FCanExecuteAction::CreateSP(this, &STimersView::ContextMenu_FindInstance_CanExecute))
307 Вызывает CommandList->MapAction(FTimersViewCommands::Get().Command_FindFirstInstanceInSelection, FExecuteAction::CreateSP(this, &STimersView::ContextMenu_FindInstanceInSelection_Execute, ESelectEventType::First), FCanExecuteAction::CreateSP(this, &STimersView::ContextMenu_FindInstanceInSelection_CanExecute))
308 Вызывает CommandList->MapAction(FTimersViewCommands::Get().Command_FindPreviousInstanceInSelection, FExecuteAction::CreateSP(this, &STimersView::ContextMenu_FindInstanceInSelection_Execute, ESelectEventType::Previous), FCanExecuteAction::CreateSP(this, &STimersView::ContextMenu_FindInstanceInSelection_CanExecute))
309 Вызывает CommandList->MapAction(FTimersViewCommands::Get().Command_FindNextInstanceInSelection, FExecuteAction::CreateSP(this, &STimersView::ContextMenu_FindInstanceInSelection_Execute, ESelectEventType::Next), FCanExecuteAction::CreateSP(this, &STimersView::ContextMenu_FindInstanceInSelection_CanExecute))
310 Вызывает CommandList->MapAction(FTimersViewCommands::Get().Command_FindLastInstanceInSelection, FExecuteAction::CreateSP(this, &STimersView::ContextMenu_FindInstanceInSelection_Execute, ESelectEventType::Last), FCanExecuteAction::CreateSP(this, &STimersView::ContextMenu_FindInstanceInSelection_CanExecute))
311 Вызывает CommandList->MapAction(FTimersViewCommands::Get().Command_FindMaxInstanceInSelection, FExecuteAction::CreateSP(this, &STimersView::ContextMenu_FindInstanceInSelection_Execute, ESelectEventType::Max), FCanExecuteAction::CreateSP(this, &STimersView::ContextMenu_FindInstanceInSelection_CanExecute))
312 Вызывает CommandList->MapAction(FTimersViewCommands::Get().Command_FindMinInstanceInSelection, FExecuteAction::CreateSP(this, &STimersView::ContextMenu_FindInstanceInSelection_Execute, ESelectEventType::Min), FCanExecuteAction::CreateSP(this, &STimersView::ContextMenu_FindInstanceInSelection_CanExecute))
```

<a id="sym-980406"></a>

## UE::Insights::TimingProfiler::STimersView::Construct

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimersView.cpp, строка 318 · function

```
BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION void UE::Insights::TimingProfiler::STimersView::Construct(const FArguments & InArgs)
```

AST · строки 318–600

```
320 Вызывает SAssignNew(ExternalScrollbar, SScrollBar) .AlwaysShowScrollbar(true)
323 Операция — ChildSlot [ SNew(SVerticalBox) + SVerticalBox::Slot() .VAlign(VAlign_Center) .AutoHeight() .Padding(2.0f, 2.0f, 2.0f, 2.0f) [ SNew(SVerticalBox) + SVerticalBox::Slot() .VAlign(VAlign_Center) .Padding(2.0f) .AutoHeight() [ SNew(SHorizontalBox) // Search box + SHorizontalBox::Slot() .Padding(2.0f) .FillWidth(1.0f) .VAlign(VAlign_Center) [ SAssignNew(SearchBox, SSearchBox) .HintText(LOCTEXT("SearchBoxHint", "Search timers or groups")) .OnTextChanged(this, &STimersView::SearchBox_OnTextChanged) .IsEnabled(this, &STimersView::SearchBox_IsEnabled) .ToolTipText(LOCTEXT("FilterSearchHint", "Type here to search timer or group.")) ] // Filter by type (GPU Scope) + SHorizontalBox::Slot() .Padding(4.0f, 0.0f, 4.0f, 0.0f) .AutoWidth() .VAlign(VAlign_Center) [ GetToggleButtonForTimerType(ETimerNodeType::GpuScope) ] // Filter by type (Verse Sampling) + SHorizontalBox::Slot() .Padding(4.0f, 0.0f, 4.0f, 0.0f) .AutoWidth() .VAlign(VAlign_Center) [ GetToggleButtonForTimerType(ETimerNodeType::VerseSampling) ] // Filter by type (CPU Scope) + SHorizontalBox::Slot() .Padding(4.0f, 0.0f, 4.0f, 0.0f) .AutoWidth() .VAlign(VAlign_Center) [ GetToggleButtonForTimerType(ETimerNodeType::CpuScope) ] // Filter by type (CPU Sampling) + SHorizontalBox::Slot() .Padding(4.0f, 0.0f, 4.0f, 0.0f) .AutoWidth() .VAlign(VAlign_Center) [ GetToggleButtonForTimerType(ETimerNodeType::CpuSampling) ] // Filter out timers with zero instance count + SHorizontalBox::Slot() .Padding(2.0f) .AutoWidth() .VAlign(VAlign_Center) [ SNew(SCheckBox) .Style(FAppStyle::Get(), "ToggleButtonCheckbox") .HAlign(HAlign_Center) .Padding(3.0f) .OnCheckStateChanged(this, &STimersView::FilterOutZeroCountTimers_OnCheckStateChanged) .IsChecked(this, &STimersView::FilterOutZeroCountTimers_IsChecked) .ToolTipText(LOCTEXT("FilterOutZeroCountTimers_Tooltip", "Filter out the timers having zero total instance count (aggregated stats).")) [ SNew(SImage) .Image(FInsightsStyle::Get().GetBrush("Icons.ZeroCountFilter")) ] ] ] // Group by + SVerticalBox::Slot() .VAlign(VAlign_Center) .Padding(2.0f) .AutoHeight() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .Padding(0.0f, 0.0f, 4.0f, 0.0f) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(LOCTEXT("GroupByText", "Group by")) ] + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(SBox) .MinDesiredWidth(128.0f) [ SAssignNew(GroupByComboBox, SComboBox<TSharedPtr<ETimerGroupingMode>>) .ToolTipText(this, &STimersView::GroupBy_GetSelectedTooltipText) .OptionsSource(&GroupByOptionsSource) .OnSelectionChanged(this, &STimersView::GroupBy_OnSelectionChanged) .OnGenerateWidget(this, &STimersView::GroupBy_OnGenerateWidget) [ SNew(STextBlock) .Text(this, &STimersView::GroupBy_GetSelectedText) ] ] ] + SHorizontalBox::Slot() .FillWidth(1.0f) .Padding(0.0f, 0.0f, 4.0f, 0.0f) .VAlign(VAlign_Center) .HAlign(HAlign_Right) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .Padding(0.0f, 0.0f, 4.0f, 0.0f) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(LOCTEXT("Mode", "Mode")) .ToolTipText(LOCTEXT("ModeToolTip", "Aggregation Mode")) ] + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(SBox) .MinDesiredWidth(128.0f) [ SAssignNew(ModeComboBox, SComboBox<TSharedPtr<ETimerAggregationMode>>) .ToolTipText(this, &STimersView::Mode_GetSelectedTooltipText) .OptionsSource(&ModeOptionsSource) .OnSelectionChanged(this, &STimersView::Mode_OnSelectionChanged) .OnGenerateWidget(this, &STimersView::Mode_OnGenerateWidget) [ SNew(STextBlock) .Text(this, &STimersView::Mode_GetSelectedText) ] ] ] ] ] ] // Tree view + SVerticalBox::Slot() .FillHeight(1.0f) .Padding(0.0f, 2.0f, 0.0f, 0.0f) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .FillWidth(1.0f) .Padding(0.0f) [ SNew(SOverlay) + SOverlay::Slot() .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) [ SAssignNew(TreeView, STreeView<FTimerNodePtr>) .ExternalScrollbar(ExternalScrollbar) .SelectionMode(ESelectionMode::Multi) .TreeItemsSource(&FilteredGroupNodes) .OnGetChildren(this, &STimersView::TreeView_OnGetChildren) .OnGenerateRow(this, &STimersView::TreeView_OnGenerateRow) .OnSelectionChanged(this, &STimersView::TreeView_OnSelectionChanged) .OnMouseButtonDoubleClick(this, &STimersView::TreeView_OnMouseButtonDoubleClick) .OnContextMenuOpening(FOnContextMenuOpening::CreateSP(this, &STimersView::TreeView_GetMenuContent)) .HeaderRow ( SAssignNew(TreeViewHeaderRow, SHeaderRow) .Visibility(EVisibility::Visible) ) ] + SOverlay::Slot() .HAlign(HAlign_Right) .VAlign(VAlign_Bottom) .Padding(16.0f) [ SAssignNew(AsyncOperationStatus, SAsyncOperationStatus, Aggregator) ] ] + SHorizontalBox::Slot() .AutoWidth() .Padding(0.0f) [ SNew(SBox) .WidthOverride(FOptionalSize(13.0f)) [ ExternalScrollbar.ToSharedRef() ] ] ] // Status bar + SVerticalBox::Slot() .AutoHeight() .HAlign(HAlign_Fill) .Padding(0.0f) [ SNew(SBorder) .BorderImage(FAppStyle::Get().GetBrush("WhiteBrush")) .BorderBackgroundColor(FLinearColor(0.05f, 0.1f, 0.2f, 1.0f)) .HAlign(HAlign_Center) [ SNew(STextBlock) .Margin(FMargin(4.0f, 1.0f, 4.0f, 1.0f)) .Text(LOCTEXT("EmptyAggregationNote", "Please select a time range to update the aggregated statistics!")) .ColorAndOpacity(FLinearColor(1.0f, 0.75f, 0.5f, 1.0f)) .Visibility_Lambda([this]() { return Aggregator->IsEmptyTimeInterval() && !Aggregator->IsRunning() ? EVisibility::Visible : EVisibility::Collapsed; }) ] ] ]
564 Вызывает InitializeAndShowHeaderColumns()
565 Вызывает LoadSettings()
567 Вызывает Aggregator->SetAggregationMode(AggregationMode)
568 Вызывает SetTimingViewFrameType()
571 Записывает в TextFilter значение MakeShared<FTimerNodeTextFilter>(FTimerNodeTextFilter::FItemToStringArray::CreateSP(this, &STimersView::HandleItemToStringArray))
572 Записывает в Filters значение MakeShared<FTimerNodeFilterCollection>()
573 Вызывает Filters->Add(TextFilter)
575 Вызывает CreateGroupByOptionsSources()
576 Вызывает CreateModeOptionsSources()
577 Вызывает CreateSortings()
579 Вызывает InitCommandList()
582 Вызывает FInsightsManager::Get()->GetSessionChangedEvent().AddSP(this, &STimersView::InsightsManager_OnSessionChanged)
583 Вызывает FInsightsManager::Get()->GetSessionAnalysisCompletedEvent().AddSP(this, &STimersView::InsightsManager_OnSessionAnalysisCompleted)
586 Вызывает InsightsManager_OnSessionChanged()
588 Если (Session.IsValid())
590   Объявляет — TraceServices::IAnalysisSession& EditableSession = *const_cast<TraceServices::IAnalysisSession*>(Session.Get());
591   Объявляет — TraceServices::IEditableTimingProfilerProvider* TimingProfilerProvider = TraceServices::EditTimingProfilerProvider(EditableSession);
592   Если (TimingProfilerProvider)
594     Объявляет — TraceServices::FAnalysisSessionEditScope SessionEditScope(EditableSession);
596     Объявляет — FInsightsSettings& Settings = FInsightsManager::Get()->GetSettings();
597     Вызывает TimingProfilerProvider->SetRatioOfThreadsToUse(Settings.GetThreadRatio())
```

<a id="sym-980407"></a>

## UE::Insights::TimingProfiler::STimersView::Construct::__anonb8b844f60102

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimersView.cpp, строка 556 · function

```
UE::Insights::TimingProfiler::STimersView::Construct::__anonb8b844f60102()
```

Лямбда AST · строки 556–559

```
555 Захват лямбды — [this]
557 Возвращает Aggregator->IsEmptyTimeInterval() && !Aggregator->IsRunning() ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-980408"></a>

## UE::Insights::TimingProfiler::STimersView::TreeView_GetMenuContent

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimersView.cpp, строка 605 · function

```
END_SLATE_FUNCTION_BUILD_OPTIMIZATION TSharedPtr<SWidget> UE::Insights::TimingProfiler::STimersView::TreeView_GetMenuContent()
```

AST · строки 605–869

```
607 Объявляет — int32 NumSelectedNodes = TreeView->GetNumItemsSelected();
608 Объявляет — FTimerNodePtr SingleSelectedNode;
609 Объявляет — bool bIsValidNode = false;
611 Если (NumSelectedNodes == 1)
613   Объявляет — TArray<FTimerNodePtr> SelectedNodes = TreeView->GetSelectedItems();
614   Вызывает check(SelectedNodes.Num() == 1)
615   Записывает в SingleSelectedNode значение SelectedNodes[0]
616   Если (SingleSelectedNode.IsValid())
618     Записывает в bIsValidNode значение (SingleSelectedNode->GetType() != ETimerNodeType::Group)
620   Иначе
622     Записывает в NumSelectedNodes значение 0
626 Объявляет — FText SelectionStr;
627 Если (NumSelectedNodes == 0)
629   Записывает в SelectionStr значение LOCTEXT("NothingSelected", "Nothing selected")
631 Иначе
631   Если (NumSelectedNodes == 1)
633     Вызывает check(SingleSelectedNode.IsValid())
634     Объявляет — FString ItemName = SingleSelectedNode->GetDisplayName().ToString();
635     Объявляет — const int32 MaxStringLen = 64;
636     Если (ItemName.Len() > MaxStringLen)
638       Записывает в ItemName значение ItemName.Left(MaxStringLen) + TEXT("...")
640     Записывает в SelectionStr значение FText::FromString(ItemName)
642   Иначе
644     Записывает в SelectionStr значение FText::Format(LOCTEXT("MultipleSelection_Fmt", "{0} selected items"), FText::AsNumber(NumSelectedNodes))
647 Объявляет — const bool bShouldCloseWindowAfterMenuSelection = true;
648 Объявляет — FMenuBuilder MenuBuilder(bShouldCloseWindowAfterMenuSelection, CommandList.ToSharedRef());
651 Вызывает MenuBuilder.BeginSection("Selection", LOCTEXT("ContextMenu_Section_Selection", "Selection"))
653 Операция — struct FLocal { static bool ReturnFalse() { return false; } }
661 Объявляет — FUIAction DummyUIAction;
662 Записывает в DummyUIAction.CanExecuteAction значение FCanExecuteAction::CreateStatic(&FLocal::ReturnFalse)
663 Вызывает MenuBuilder.AddMenuEntry ( SelectionStr, LOCTEXT("ContextMenu_Selection", "Currently selected items"), FSlateIcon(), DummyUIAction, NAME_None, EUserInterfaceActionType::Button )
673 Вызывает MenuBuilder.EndSection()
676 Вызывает MenuBuilder.BeginSection("TimerOptions", LOCTEXT("ContextMenu_Section_TimerOptions", "Timer Options"))
678 Объявляет — auto CanExecute = [this, bIsValidNode]() { return bIsValidNode && GetTimingView().IsValid(); };
685 Объявляет — FUIAction Action_ToggleHighlight;
686 Записывает в Action_ToggleHighlight.CanExecuteAction значение FCanExecuteAction::CreateLambda(CanExecute)
687 Записывает в Action_ToggleHighlight.ExecuteAction значение FExecuteAction::CreateSP(this, &STimersView::ToggleTimingViewEventFilter, SingleSelectedNode)
689 Объявляет — TSharedPtr<STimingView> TimingView = GetTimingView();
691 Если (bIsValidNode && TimingView.IsValid() && TimingView->IsFilterByEventType(SingleSelectedNode->GetTimerId()))
695   Вызывает MenuBuilder.AddMenuEntry ( LOCTEXT("ContextMenu_StopHighlightEvent", "Stop Highlighting Event"), LOCTEXT("ContextMenu_StopHighlightEvent_Desc", "Stops highlighting timing event instances for the selected timer."), FSlateIcon(FAppStyle::Get().GetStyleSetName(), "Icons.Visible"), Action_ToggleHighlight, NAME_None, EUserInterfaceActionType::Button )
705 Иначе
707   Вызывает MenuBuilder.AddMenuEntry ( LOCTEXT("ContextMenu_HighlightEvent", "Highlight Event"), LOCTEXT("ContextMenu_HighlightEvent_Desc", "Highlights all timing event instances for the selected timer."), FSlateIcon(FAppStyle::Get().GetStyleSetName(), "Icons.Visible"), Action_ToggleHighlight, NAME_None, EUserInterfaceActionType::Button )
719 Вызывает MenuBuilder.AddSubMenu ( LOCTEXT("ContextMenu_PlotTimer_SubMenu", "Plot Timer"), LOCTEXT("ContextMenu_PlotTimer_SubMenu_Desc", "Options to add the timer series to graph or frame tracks."), FNewMenuDelegate::CreateSP(this, &STimersView::TreeView_BuildPlotTimerMenu), false, FSlateIcon(FAppStyle::Get().GetStyleSetName(), "Icons.AddGraphSeries") )
728 Вызывает MenuBuilder.AddSubMenu ( LOCTEXT("ContextMenu_FindInstance_SubMenu", "Find Instance"), LOCTEXT("ContextMenu_PlotInstance_SubMenu_Desc", "Find the instance of this timer with the minimum or maximum duration."), FNewMenuDelegate::CreateSP(this, &STimersView::TreeView_FindMenu), false, FSlateIcon(FAppStyle::Get().GetStyleSetName(), "Icons.FindInstance") )
739 Объявляет — ISourceCodeAccessModule& SourceCodeAccessModule = FModuleManager::LoadModuleChecked<ISourceCodeAccessModule>("SourceCodeAccess");
740 Объявляет — ISourceCodeAccessor& SourceCodeAccessor = SourceCodeAccessModule.GetAccessor();
742 Объявляет — FString File;
743 Объявляет — uint32 Line = 0;
744 Объявляет — bool bIsValidSource = bIsValidNode && SingleSelectedNode->GetSourceFileAndLine(File, Line);
745 Объявляет — FString UsablePath;
746 Объявляет — const bool bPathExists = FInsightsManager::Get()->GetSourceFilePathHelper().GetUsableFilePath(File, UsablePath);
748 Объявляет — FText ItemLabel;
749 Объявляет — FText ItemToolTip;
751 Если (SourceCodeAccessor.CanAccessSourceCode())
753   Записывает в ItemLabel значение FText::Format(LOCTEXT("ContextMenu_OpenSource", "Open Source in {0}"), SourceCodeAccessor.GetNameText())
754   Если (bIsValidSource)
756     Записывает в ItemToolTip значение FText::Format(LOCTEXT("ContextMenu_OpenSource_Desc1", "Opens the source file of the selected timer in {0}.\n{1} ({2})"), SourceCodeAccessor.GetNameText(), FText::FromString(UsablePath), FText::AsNumber(Line, &FNumberFormattingOptions::DefaultNoGrouping()))
761   Иначе
763     Записывает в ItemToolTip значение FText::Format(LOCTEXT("ContextMenu_OpenSource_Desc2", "Opens the source file of the selected timer in {0}."), SourceCodeAccessor.GetNameText())
767 Иначе
769   Записывает в ItemLabel значение LOCTEXT("ContextMenu_OpenSourceNA", "Open Source")
770   Если (bIsValidSource)
772     Записывает в ItemToolTip значение FText::Format(LOCTEXT("ContextMenu_OpenSourceNA_Desc1", "{0} ({1})\nSource Code Accessor is not available."), FText::FromString(UsablePath), FText::AsNumber(Line, &FNumberFormattingOptions::DefaultNoGrouping()))
776   Иначе
778     Записывает в ItemToolTip значение LOCTEXT("ContextMenu_OpenSourceNA_Desc2", "Source Code Accessor is not available.")
782 Вызывает MenuBuilder.AddMenuEntry( FTimersViewCommands::Get().Command_OpenSource, NAME_None, ItemLabel, ItemToolTip, FSlateIcon(SourceCodeAccessor.GetStyleSet(), SourceCodeAccessor.GetOpenIconName()))
790 Вызывает MenuBuilder.AddMenuEntry ( FTimersViewCommands::Get().Command_GenerateNewColor, NAME_None, TAttribute<FText>(), TAttribute<FText>(), FSlateIcon(FAppStyle::Get().GetStyleSetName(), "Icons.Refresh") )
799 Вызывает MenuBuilder.AddMenuEntry ( FTimersViewCommands::Get().Command_EditColor, NAME_None, TAttribute<FText>(), TAttribute<FText>(), FSlateIcon(FAppStyle::Get().GetStyleSetName(), "Icons.EyeDropper") )
808 Вызывает MenuBuilder.EndSection()
810 Вызывает MenuBuilder.BeginSection("Misc", LOCTEXT("ContextMenu_Section_Misc", "Miscellaneous"))
812 Вызывает MenuBuilder.AddSubMenu ( LOCTEXT("ContextMenu_Settings_SubMenu", "Settings"), LOCTEXT("ContextMenu_Settings_SubMenu_Desc", "Options to adjust timer-related settings."), FNewMenuDelegate::CreateSP(this, &STimersView::TreeView_BuildSettingsMenu), false, FSlateIcon(FAppStyle::Get().GetStyleSetName(), "Icons.Toolbar.Settings") )
821 Вызывает MenuBuilder.AddMenuEntry ( FTimersViewCommands::Get().Command_CopyToClipboard, NAME_None, TAttribute<FText>(), TAttribute<FText>(), FSlateIcon(FAppStyle::Get().GetStyleSetName(), "GenericCommands.Copy") )
830 Вызывает MenuBuilder.AddMenuEntry ( FTimersViewCommands::Get().Command_CopyNameToClipboard, NAME_None, TAttribute<FText>(), TAttribute<FText>(), FSlateIcon(FAppStyle::Get().GetStyleSetName(), "GenericCommands.Copy") )
839 Вызывает MenuBuilder.AddMenuEntry ( FTimersViewCommands::Get().Command_Export, NAME_None, TAttribute<FText>(), TAttribute<FText>(), FSlateIcon(FAppStyle::Get().GetStyleSetName(), "Icons.Save") )
848 Вызывает MenuBuilder.AddMenuEntry ( FTimersViewCommands::Get().Command_ExportTimingEventsSelection, NAME_None, TAttribute<FText>(), TAttribute<FText>(), FSlateIcon(FAppStyle::Get().GetStyleSetName(), "Icons.Save") )
857 Вызывает MenuBuilder.AddSubMenu ( LOCTEXT("ContextMenu_ExportOptions_SubMenu", "More Export Options"), LOCTEXT("ContextMenu_ExportOptions_SubMenu_Desc", "Exports threads, timers and timing events to text files."), FNewMenuDelegate::CreateSP(this, &STimersView::TreeView_BuildExportMenu), false, FSlateIcon(FAppStyle::Get().GetStyleSetName(), "Icons.Save") )
866 Вызывает MenuBuilder.EndSection()
868 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-980409"></a>

## UE::Insights::TimingProfiler::STimersView::TreeView_GetMenuContent::FLocal::ReturnFalse

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimersView.cpp, строка 655 · function

```
bool UE::Insights::TimingProfiler::STimersView::TreeView_GetMenuContent::FLocal::ReturnFalse()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 655–658

```
657 Возвращает false
```

<a id="sym-980410"></a>

## UE::Insights::TimingProfiler::STimersView::TreeView_GetMenuContent::__anonb8b844f60202

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimersView.cpp, строка 679 · function

```
UE::Insights::TimingProfiler::STimersView::TreeView_GetMenuContent::__anonb8b844f60202()
```

Лямбда AST · строки 679–681

```
678 Захват лямбды — [this, bIsValidNode]
680 Возвращает bIsValidNode && GetTimingView().IsValid()
```

<a id="sym-980411"></a>

## UE::Insights::TimingProfiler::STimersView::TreeView_BuildSortByMenu

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimersView.cpp, строка 873 · function

```
void UE::Insights::TimingProfiler::STimersView::TreeView_BuildSortByMenu(FMenuBuilder & MenuBuilder)
```

AST · строки 873–938

```
875 Вызывает MenuBuilder.BeginSection("SortColumn", LOCTEXT("ContextMenu_Section_SortColumn", "Sort Column"))
877 Перебор — for (const TSharedRef<FTableColumn>& ColumnRef : Table->GetColumns())
879   Объявляет — const FTableColumn& Column = *ColumnRef;
881   Если (Column.IsVisible() && Column.CanBeSorted())
883     Объявляет — FUIAction Action_SortByColumn ( FExecuteAction::CreateSP(this, &STimersView::ContextMenu_SortByColumn_Execute, Column.GetId()), FCanExecuteAction::CreateSP(this, &STimersView::ContextMenu_SortByColumn_CanExecute, Column.GetId()), FIsActionChecked::CreateSP(this, &STimersView::ContextMenu_SortByColumn_IsChecked, Column.GetId()) );
889     Вызывает MenuBuilder.AddMenuEntry ( Column.GetTitleName(), Column.GetDescription(), FSlateIcon(), Action_SortByColumn, NAME_None, EUserInterfaceActionType::RadioButton )
901 Вызывает MenuBuilder.EndSection()
903 Вызывает MenuBuilder.BeginSection("SortMode", LOCTEXT("ContextMenu_Section_SortMode", "Sort Mode"))
905 Объявляет — FUIAction Action_SortAscending ( FExecuteAction::CreateSP(this, &STimersView::ContextMenu_SortMode_Execute, EColumnSortMode::Ascending), FCanExecuteAction::CreateSP(this, &STimersView::ContextMenu_SortMode_CanExecute, EColumnSortMode::Ascending), FIsActionChecked::CreateSP(this, &STimersView::ContextMenu_SortMode_IsChecked, EColumnSortMode::Ascending) );
911 Вызывает MenuBuilder.AddMenuEntry ( LOCTEXT("ContextMenu_SortAscending", "Sort Ascending"), LOCTEXT("ContextMenu_SortAscending_Desc", "Sorts ascending."), FSlateIcon(FAppStyle::Get().GetStyleSetName(), "Icons.SortUp"), Action_SortAscending, NAME_None, EUserInterfaceActionType::RadioButton )
921 Объявляет — FUIAction Action_SortDescending ( FExecuteAction::CreateSP(this, &STimersView::ContextMenu_SortMode_Execute, EColumnSortMode::Descending), FCanExecuteAction::CreateSP(this, &STimersView::ContextMenu_SortMode_CanExecute, EColumnSortMode::Descending), FIsActionChecked::CreateSP(this, &STimersView::ContextMenu_SortMode_IsChecked, EColumnSortMode::Descending) );
927 Вызывает MenuBuilder.AddMenuEntry ( LOCTEXT("ContextMenu_SortDescending", "Sort Descending"), LOCTEXT("ContextMenu_SortDescending_Desc", "Sorts descending."), FSlateIcon(FAppStyle::Get().GetStyleSetName(), "Icons.SortDown"), Action_SortDescending, NAME_None, EUserInterfaceActionType::RadioButton )
937 Вызывает MenuBuilder.EndSection()
```

<a id="sym-980412"></a>

## UE::Insights::TimingProfiler::STimersView::TreeView_BuildViewColumnMenu

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimersView.cpp, строка 942 · function

```
void UE::Insights::TimingProfiler::STimersView::TreeView_BuildViewColumnMenu(FMenuBuilder & MenuBuilder)
```

AST · строки 942–968

```
944 Вызывает MenuBuilder.BeginSection("Columns", LOCTEXT("ContextMenu_Section_Columns", "Columns"))
946 Перебор — for (const TSharedRef<FTableColumn>& ColumnRef : Table->GetColumns())
948   Объявляет — const FTableColumn& Column = *ColumnRef;
950   Объявляет — FUIAction Action_ToggleColumn ( FExecuteAction::CreateSP(this, &STimersView::ToggleColumnVisibility, Column.GetId()), FCanExecuteAction::CreateSP(this, &STimersView::CanToggleColumnVisibility, Column.GetId()), FIsActionChecked::CreateSP(this, &STimersView::IsColumnVisible, Column.GetId()) );
956   Вызывает MenuBuilder.AddMenuEntry ( Column.GetTitleName(), Column.GetDescription(), FSlateIcon(), Action_ToggleColumn, NAME_None, EUserInterfaceActionType::ToggleButton )
967 Вызывает MenuBuilder.EndSection()
```

<a id="sym-980413"></a>

## UE::Insights::TimingProfiler::STimersView::TreeView_BuildExportMenu

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimersView.cpp, строка 972 · function

```
void UE::Insights::TimingProfiler::STimersView::TreeView_BuildExportMenu(FMenuBuilder & MenuBuilder)
```

AST · строки 972–1006

```
974 Вызывает MenuBuilder.SetSearchable(false)
976 Вызывает MenuBuilder.BeginSection("Export")
978 Вызывает MenuBuilder.AddMenuEntry ( FTimersViewCommands::Get().Command_ExportThreads, NAME_None, TAttribute<FText>(), TAttribute<FText>(), FSlateIcon(FAppStyle::Get().GetStyleSetName(), "Icons.Save") )
987 Вызывает MenuBuilder.AddMenuEntry ( FTimersViewCommands::Get().Command_ExportTimers, NAME_None, TAttribute<FText>(), TAttribute<FText>(), FSlateIcon(FAppStyle::Get().GetStyleSetName(), "Icons.Save") )
996 Вызывает MenuBuilder.AddMenuEntry ( FTimersViewCommands::Get().Command_ExportTimingEvents, NAME_None, TAttribute<FText>(), TAttribute<FText>(), FSlateIcon(FAppStyle::Get().GetStyleSetName(), "Icons.Save") )
1005 Вызывает MenuBuilder.EndSection()
```

<a id="sym-980414"></a>

## UE::Insights::TimingProfiler::STimersView::TreeView_BuildPlotTimerMenu

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimersView.cpp, строка 1010 · function

```
void UE::Insights::TimingProfiler::STimersView::TreeView_BuildPlotTimerMenu(FMenuBuilder & MenuBuilder)
```

AST · строки 1010–1203

```
1012 Вызывает MenuBuilder.SetSearchable(false)
1014 Объявляет — FTimerNodePtr SelectedNode = GetSingleSelectedTimerNode();
1015 Объявляет — const bool bIsValidNode = SelectedNode.IsValid() && SelectedNode->GetType() != ETimerNodeType::Group;
1017 Объявляет — auto CanExecuteAddToGraphTrack = [this, bIsValidNode]() { return bIsValidNode && GetTimingView().IsValid(); };
1022 Объявляет — auto CanExecuteAddToFramesTrack = [this, bIsValidNode]() { return bIsValidNode && GetFrameTrack().IsValid(); };
1027 Вызывает MenuBuilder.BeginSection("Instance", LOCTEXT("Plot_Series_Instance_Section", "Instance"))
1031 Объявляет — FUIAction Action_ToggleTimerInGraphTrack;
1032 Записывает в Action_ToggleTimerInGraphTrack.CanExecuteAction значение FCanExecuteAction::CreateLambda(CanExecuteAddToGraphTrack)
1033 Записывает в Action_ToggleTimerInGraphTrack.ExecuteAction значение FExecuteAction::CreateSP(this, &STimersView::ToggleTimingViewMainGraphEventInstanceSeries, SelectedNode)
1035 Если (bIsValidNode && IsInstanceSeriesInTimingViewMainGraph(SelectedNode))
1038   Вызывает MenuBuilder.AddMenuEntry ( LOCTEXT("ContextMenu_RemoveFromGraphTrack", "Remove instance series from graph track"), LOCTEXT("ContextMenu_RemoveFromGraphTrack_Desc", "Removes the series containing event instances of the selected timer from the Main Graph track."), FSlateIcon(FInsightsStyle::GetStyleSetName(), "Icons.RemoveGraphSeries"), Action_ToggleTimerInGraphTrack, NAME_None, EUserInterfaceActionType::Button )
1048 Иначе
1050   Вызывает MenuBuilder.AddMenuEntry ( LOCTEXT("ContextMenu_AddToGraphTrack", "Add instance series to graph track"), LOCTEXT("ContextMenu_AddToGraphTrack_Desc", "Adds a series containing event instances of the selected timer to the Main Graph track."), FSlateIcon(FInsightsStyle::GetStyleSetName(), "Icons.AddGraphSeries"), Action_ToggleTimerInGraphTrack, NAME_None, EUserInterfaceActionType::Button )
1062 Вызывает MenuBuilder.EndSection()
1064 Вызывает MenuBuilder.BeginSection("Game Frame", LOCTEXT("Plot_Series_GameFrame_Section", "Game Frame"))
1068 Объявляет — FUIAction Action_ToggleFrameStatsTimerInGraphTrack;
1069 Записывает в Action_ToggleFrameStatsTimerInGraphTrack.CanExecuteAction значение FCanExecuteAction::CreateLambda(CanExecuteAddToGraphTrack)
1070 Записывает в Action_ToggleFrameStatsTimerInGraphTrack.ExecuteAction значение FExecuteAction::CreateSP(this, &STimersView::ToggleTimingViewMainGraphEventFrameStatsSeries, SelectedNode, ETraceFrameType::TraceFrameType_Game)
1072 Если (bIsValidNode && IsFrameStatsSeriesInTimingViewMainGraph(SelectedNode, ETraceFrameType::TraceFrameType_Game))
1075   Вызывает MenuBuilder.AddMenuEntry ( LOCTEXT("ContextMenu_RemoveGameFrameStatsFromGraphTrack", "Remove game frame stats series from graph track"), LOCTEXT("ContextMenu_RemoveGameFrameStatsFromGraphTrack_Desc", "Remove the game frame stats series for this timer."), FSlateIcon(FInsightsStyle::GetStyleSetName(), "Icons.RemoveGraphSeries"), Action_ToggleFrameStatsTimerInGraphTrack, NAME_None, EUserInterfaceActionType::Button )
1085 Иначе
1087   Вызывает MenuBuilder.AddMenuEntry ( LOCTEXT("ContextMenu_AddGameFrameStatsSeriesToGraphTrack", "Add game frame stats series to graph track"), LOCTEXT("ContextMenu_AddGameFrameStatsSeriesToGraphTrack_Desc", "Adds a game frame stats series for this timer. Each data entry is computed as the sum of all instances of this timer in a game frame."), FSlateIcon(FInsightsStyle::GetStyleSetName(), "Icons.AddGraphSeries"), Action_ToggleFrameStatsTimerInGraphTrack, NAME_None, EUserInterfaceActionType::Button )
1101 Объявляет — FUIAction Action_ToggleFrameStatsTimerInFrameTrack;
1102 Записывает в Action_ToggleFrameStatsTimerInFrameTrack.CanExecuteAction значение FCanExecuteAction::CreateLambda(CanExecuteAddToFramesTrack)
1103 Записывает в Action_ToggleFrameStatsTimerInFrameTrack.ExecuteAction значение FExecuteAction::CreateSP(this, &STimersView::ToggleFrameTrackSeries, SelectedNode, ETraceFrameType::TraceFrameType_Game)
1105 Если (bIsValidNode && IsSeriesInFrameTrack(SelectedNode, ETraceFrameType::TraceFrameType_Game))
1108   Вызывает MenuBuilder.AddMenuEntry ( LOCTEXT("ContextMenu_RemoveGameFrameStatsSeriesFromFrameTrack", "Remove game frame stats series from frame track"), LOCTEXT("ContextMenu_RemoveGameFrameStatsSeriesFromFrameTrack_Desc", "Remove the game frame stats series for this timer from the frame track."), FSlateIcon(FInsightsStyle::GetStyleSetName(), "Icons.RemoveGraphSeries"), Action_ToggleFrameStatsTimerInFrameTrack, NAME_None, EUserInterfaceActionType::Button )
1118 Иначе
1120   Вызывает MenuBuilder.AddMenuEntry ( LOCTEXT("ContextMenu_AddGameFrameStatsSeriesToFrameTrack", "Add game frame stats series to the frame track"), LOCTEXT("ContextMenu_AddGameFrameStatsSeriesToFrameTrack_Desc", "Adds a game frame stats series for this timer to the frame track. Each data entry is computed as the sum of all instances of this timer in a game frame."), FSlateIcon(FInsightsStyle::GetStyleSetName(), "Icons.AddGraphSeries"), Action_ToggleFrameStatsTimerInFrameTrack, NAME_None, EUserInterfaceActionType::Button )
1132 Вызывает MenuBuilder.EndSection()
1134 Вызывает MenuBuilder.BeginSection("Rendering Frame", LOCTEXT("Plot_Series_RenderingFrame_Section", "Rendering frame"))
1138 Объявляет — FUIAction Action_ToggleFrameStatsTimerInGraphTrack;
1139 Записывает в Action_ToggleFrameStatsTimerInGraphTrack.CanExecuteAction значение FCanExecuteAction::CreateLambda(CanExecuteAddToGraphTrack)
1140 Записывает в Action_ToggleFrameStatsTimerInGraphTrack.ExecuteAction значение FExecuteAction::CreateSP(this, &STimersView::ToggleTimingViewMainGraphEventFrameStatsSeries, SelectedNode, ETraceFrameType::TraceFrameType_Rendering)
1142 Если (bIsValidNode && IsFrameStatsSeriesInTimingViewMainGraph(SelectedNode, ETraceFrameType::TraceFrameType_Rendering))
1145   Вызывает MenuBuilder.AddMenuEntry ( LOCTEXT("ContextMenu_RemoveRenderingFrameStatsFromGraphTrack", "Remove rendering frame stats series from graph track"), LOCTEXT("ContextMenu_RemoveRenderingFrameStatsFromGraphTrack_Desc", "Remove the rendering frame stats series for this timer."), FSlateIcon(FInsightsStyle::GetStyleSetName(), "Icons.RemoveGraphSeries"), Action_ToggleFrameStatsTimerInGraphTrack, NAME_None, EUserInterfaceActionType::Button )
1155 Иначе
1157   Вызывает MenuBuilder.AddMenuEntry ( LOCTEXT("ContextMenu_AddRenderingFrameStatsSeriesToGraphTrack", "Add rendering frame stats series to graph track"), LOCTEXT("ContextMenu_AddRenderingFrameStatsSeriesToGraphTrack_Desc", "Adds a rendering frame stats series for this timer. Each data entry is computed as the sum of all instances of this timer in a rendering frame."), FSlateIcon(FInsightsStyle::GetStyleSetName(), "Icons.AddGraphSeries"), Action_ToggleFrameStatsTimerInGraphTrack, NAME_None, EUserInterfaceActionType::Button )
1171 Объявляет — FUIAction Action_ToggleFrameStatsTimerInFrameTrack;
1172 Записывает в Action_ToggleFrameStatsTimerInFrameTrack.CanExecuteAction значение FCanExecuteAction::CreateLambda(CanExecuteAddToFramesTrack)
1173 Записывает в Action_ToggleFrameStatsTimerInFrameTrack.ExecuteAction значение FExecuteAction::CreateSP(this, &STimersView::ToggleFrameTrackSeries, SelectedNode, ETraceFrameType::TraceFrameType_Rendering)
1175 Если (bIsValidNode && IsSeriesInFrameTrack(SelectedNode, ETraceFrameType::TraceFrameType_Rendering))
1178   Вызывает MenuBuilder.AddMenuEntry ( LOCTEXT("ContextMenu_RemoveRenderingFrameStatsFromFrameTrac", "Remove rendering frame stats series from frame track"), LOCTEXT("ContextMenu_RemoveRenderingFrameStatsFromFrameTrack_Desc", "Remove the rendering frame stats series for this timer from the frame track."), FSlateIcon(FInsightsStyle::GetStyleSetName(), "Icons.RemoveGraphSeries"), Action_ToggleFrameStatsTimerInFrameTrack, NAME_None, EUserInterfaceActionType::Button )
1188 Иначе
1190   Вызывает MenuBuilder.AddMenuEntry ( LOCTEXT("ContextMenu_AddRenderingFrameStatsSeriesToFrameTrack", "Add rendering frame stats series to the frame track"), LOCTEXT("ContextMenu_AddRenderingFrameStatsSeriesToFrameTrack_Desc", "Adds a rendering frame stats series for this timer to the frame track. Each data entry is computed as the sum of all instances of this timer in a rendering frame."), FSlateIcon(FInsightsStyle::GetStyleSetName(), "Icons.AddGraphSeries"), Action_ToggleFrameStatsTimerInFrameTrack, NAME_None, EUserInterfaceActionType::Button )
1202 Вызывает MenuBuilder.EndSection()
```

<a id="sym-980415"></a>

## UE::Insights::TimingProfiler::STimersView::TreeView_BuildPlotTimerMenu::__anonb8b844f60302

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimersView.cpp, строка 1018 · function

```
UE::Insights::TimingProfiler::STimersView::TreeView_BuildPlotTimerMenu::__anonb8b844f60302()
```

Лямбда AST · строки 1018–1020

```
1017 Захват лямбды — [this, bIsValidNode]
1019 Возвращает bIsValidNode && GetTimingView().IsValid()
```

<a id="sym-980416"></a>

## UE::Insights::TimingProfiler::STimersView::TreeView_BuildPlotTimerMenu::__anonb8b844f60402

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimersView.cpp, строка 1023 · function

```
UE::Insights::TimingProfiler::STimersView::TreeView_BuildPlotTimerMenu::__anonb8b844f60402()
```

Лямбда AST · строки 1023–1025

```
1022 Захват лямбды — [this, bIsValidNode]
1024 Возвращает bIsValidNode && GetFrameTrack().IsValid()
```

<a id="sym-980417"></a>

## UE::Insights::TimingProfiler::STimersView::TreeView_FindMenu

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimersView.cpp, строка 1207 · function

```
void UE::Insights::TimingProfiler::STimersView::TreeView_FindMenu(FMenuBuilder & MenuBuilder)
```

AST · строки 1207–1320

```
1209 Вызывает MenuBuilder.SetSearchable(false)
1211 Вызывает MenuBuilder.AddMenuEntry ( FTimersViewCommands::Get().Command_FindFirstInstance, NAME_None, TAttribute<FText>(), TAttribute<FText>(), FSlateIcon(FInsightsStyle::Get().GetStyleSetName(), "Icons.FindFirst") )
1220 Вызывает MenuBuilder.AddMenuEntry ( FTimersViewCommands::Get().Command_FindPreviousInstance, NAME_None, TAttribute<FText>(), TAttribute<FText>(), FSlateIcon(FInsightsStyle::Get().GetStyleSetName(), "Icons.FindPrevious") )
1229 Вызывает MenuBuilder.AddMenuEntry ( FTimersViewCommands::Get().Command_FindNextInstance, NAME_None, TAttribute<FText>(), TAttribute<FText>(), FSlateIcon(FInsightsStyle::Get().GetStyleSetName(), "Icons.FindNext") )
1238 Вызывает MenuBuilder.AddMenuEntry ( FTimersViewCommands::Get().Command_FindLastInstance, NAME_None, TAttribute<FText>(), TAttribute<FText>(), FSlateIcon(FInsightsStyle::Get().GetStyleSetName(), "Icons.FindLast") )
1247 Вызывает MenuBuilder.AddMenuEntry ( FTimersViewCommands::Get().Command_FindMaxInstance, NAME_None, TAttribute<FText>(), TAttribute<FText>(), FSlateIcon(FAppStyle::Get().GetStyleSetName(), "Icons.FindMaxInstance") )
1256 Вызывает MenuBuilder.AddMenuEntry ( FTimersViewCommands::Get().Command_FindMinInstance, NAME_None, TAttribute<FText>(), TAttribute<FText>(), FSlateIcon(FAppStyle::Get().GetStyleSetName(), "Icons.FindMinInstance") )
1265 Вызывает MenuBuilder.AddMenuSeparator()
1267 Вызывает MenuBuilder.AddMenuEntry ( FTimersViewCommands::Get().Command_FindFirstInstanceInSelection, NAME_None, TAttribute<FText>(), TAttribute<FText>(), FSlateIcon(FInsightsStyle::Get().GetStyleSetName(), "Icons.FindFirst") )
1276 Вызывает MenuBuilder.AddMenuEntry ( FTimersViewCommands::Get().Command_FindPreviousInstanceInSelection, NAME_None, TAttribute<FText>(), TAttribute<FText>(), FSlateIcon(FInsightsStyle::Get().GetStyleSetName(), "Icons.FindPrevious") )
1285 Вызывает MenuBuilder.AddMenuEntry ( FTimersViewCommands::Get().Command_FindNextInstanceInSelection, NAME_None, TAttribute<FText>(), TAttribute<FText>(), FSlateIcon(FInsightsStyle::Get().GetStyleSetName(), "Icons.FindNext") )
1294 Вызывает MenuBuilder.AddMenuEntry ( FTimersViewCommands::Get().Command_FindLastInstanceInSelection, NAME_None, TAttribute<FText>(), TAttribute<FText>(), FSlateIcon(FInsightsStyle::Get().GetStyleSetName(), "Icons.FindLast") )
1303 Вызывает MenuBuilder.AddMenuEntry ( FTimersViewCommands::Get().Command_FindMaxInstanceInSelection, NAME_None, TAttribute<FText>(), TAttribute<FText>(), FSlateIcon(FAppStyle::Get().GetStyleSetName(), "Icons.FindMaxInstance") )
1312 Вызывает MenuBuilder.AddMenuEntry ( FTimersViewCommands::Get().Command_FindMinInstanceInSelection, NAME_None, TAttribute<FText>(), TAttribute<FText>(), FSlateIcon(FAppStyle::Get().GetStyleSetName(), "Icons.FindMinInstance") )
```

<a id="sym-980418"></a>

## UE::Insights::TimingProfiler::STimersView::TreeView_BuildSettingsMenu

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimersView.cpp, строка 1324 · function

```
void UE::Insights::TimingProfiler::STimersView::TreeView_BuildSettingsMenu(FMenuBuilder & MenuBuilder)
```

AST · строки 1324–1386

```
1326 Вызывает MenuBuilder.SetSearchable(false)
1328 Вызывает MenuBuilder.BeginSection("Settings")
1331 Вызывает MenuBuilder.AddEditableText ( LOCTEXT("ThreadsAggregation", "Number of Threads"), LOCTEXT("ThreadsAggregation_Tooltip", "Number of threads being used for Aggregation.\n" "Using higher values may cause systems to freeze.\n" "This value is persistent to the UnrealInsightsSettings.ini file."), FSlateIcon(), TAttribute<FText>::Create(TAttribute<FText>::FGetter::CreateRaw(this, &STimersView::GetThreadRatio)), FOnTextCommitted::CreateLambda([this](const FText& NewValue, ETextCommit::Type) { double Ratio = FCString::Atof(*NewValue.ToString()); OnThreadRatioCommited(Ratio); }) )
1349 Объявляет — FUIAction Action_SetSourceFilesSearchPath ( FExecuteAction::CreateSP(this, &STimersView::SetSourceFileSearchPaths_Execute), FCanExecuteAction::CreateLambda([]() { return true; }) );
1355 Вызывает MenuBuilder.AddMenuEntry ( LOCTEXT("SetSourceFilesSearchPath_Fmt", "Source File Path"), TAttribute<FText>::CreateSP(this, &STimersView::SetSourceFileSearchPaths_GetTooltip), FSlateIcon(), Action_SetSourceFilesSearchPath, NAME_None, EUserInterfaceActionType::Button )
1367 Объявляет — FUIAction Action_ShowFormatInTimerNames ( FExecuteAction::CreateSP(this, &STimersView::ToggleShowFormatInTimerNames_Execute), FCanExecuteAction::CreateLambda([]() { return true; }), FIsActionChecked::CreateLambda([]() { return FInsightsManager::Get()->GetSettings().GetShowFormatInTimerNames(); }) );
1374 Вызывает MenuBuilder.AddMenuEntry ( LOCTEXT("SetShowFormatInTimerNames_Fmt", "Show Format In Timer Names"), LOCTEXT("SetShowFormatInTimerNamesTooltip_Fmt", "Append the format to timers names for events with metadata."), FSlateIcon(), Action_ShowFormatInTimerNames, NAME_None, EUserInterfaceActionType::ToggleButton )
1385 Вызывает MenuBuilder.EndSection()
```

<a id="sym-980419"></a>

## UE::Insights::TimingProfiler::STimersView::TreeView_BuildSettingsMenu::__anonb8b844f60502

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimersView.cpp, строка 1341 · function

```
UE::Insights::TimingProfiler::STimersView::TreeView_BuildSettingsMenu::__anonb8b844f60502(const FText& NewValue, ETextCommit::Type)
```

Лямбда AST · строки 1341–1344

```
1340 Захват лямбды — [this]
1342 Объявляет — double Ratio = FCString::Atof(*NewValue.ToString());
1343 Вызывает OnThreadRatioCommited(Ratio)
```

<a id="sym-980420"></a>

## UE::Insights::TimingProfiler::STimersView::TreeView_BuildSettingsMenu::__anonb8b844f60602

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimersView.cpp, строка 1352 · function

```
UE::Insights::TimingProfiler::STimersView::TreeView_BuildSettingsMenu::__anonb8b844f60602()
```

Лямбда AST · строки 1352–1352

```
1352 Захват лямбды — []
1352 Возвращает true
```

<a id="sym-980421"></a>

## UE::Insights::TimingProfiler::STimersView::TreeView_BuildSettingsMenu::__anonb8b844f60702

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimersView.cpp, строка 1370 · function

```
UE::Insights::TimingProfiler::STimersView::TreeView_BuildSettingsMenu::__anonb8b844f60702()
```

Лямбда AST · строки 1370–1370

```
1370 Захват лямбды — []
1370 Возвращает true
```

<a id="sym-980422"></a>

## UE::Insights::TimingProfiler::STimersView::TreeView_BuildSettingsMenu::__anonb8b844f60802

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimersView.cpp, строка 1371 · function

```
UE::Insights::TimingProfiler::STimersView::TreeView_BuildSettingsMenu::__anonb8b844f60802()
```

Лямбда AST · строки 1371–1371

```
1371 Захват лямбды — []
1371 Возвращает FInsightsManager::Get()->GetSettings().GetShowFormatInTimerNames()
```

<a id="sym-980423"></a>

## UE::Insights::TimingProfiler::STimersView::InitializeAndShowHeaderColumns

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimersView.cpp, строка 1390 · function

```
void UE::Insights::TimingProfiler::STimersView::InitializeAndShowHeaderColumns()
```

AST · строки 1390–1405

```
1393 Объявляет — TArray<TSharedRef<FTableColumn>> Columns;
1394 Вызывает FTimersViewColumnFactory::CreateTimersViewColumns(Columns)
1395 Вызывает Table->SetColumns(Columns)
1398 Перебор — for (const TSharedRef<FTableColumn>& ColumnRef : Table->GetColumns())
1400   Если (ColumnRef->ShouldBeVisible())
1402     Вызывает ShowColumn(ColumnRef->GetId())
```

<a id="sym-980424"></a>

## UE::Insights::TimingProfiler::STimersView::GetColumnHeaderText

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimersView.cpp, строка 1409 · function

```
FText UE::Insights::TimingProfiler::STimersView::GetColumnHeaderText(const FName ColumnId) const
```

AST · строки 1409–1413

```
1411 Объявляет — const FTableColumn& Column = *Table->FindColumnChecked(ColumnId);
1412 Возвращает Column.GetShortName()
```

<a id="sym-980425"></a>

## UE::Insights::TimingProfiler::STimersView::TreeViewHeaderRow_GenerateColumnMenu

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimersView.cpp, строка 1417 · function

```
TSharedRef<SWidget> UE::Insights::TimingProfiler::STimersView::TreeViewHeaderRow_GenerateColumnMenu(const FTableColumn & Column)
```

AST · строки 1417–1547

```
1419 Объявляет — const bool bShouldCloseWindowAfterMenuSelection = true;
1420 Объявляет — FMenuBuilder MenuBuilder(bShouldCloseWindowAfterMenuSelection, NULL);
1422 Вызывает MenuBuilder.BeginSection("Sorting", LOCTEXT("ContextMenu_Section_Sorting", "Sorting"))
1424 Если (Column.CanBeSorted())
1426   Объявляет — FUIAction Action_SortAscending ( FExecuteAction::CreateSP(this, &STimersView::HeaderMenu_SortMode_Execute, Column.GetId(), EColumnSortMode::Ascending), FCanExecuteAction::CreateSP(this, &STimersView::HeaderMenu_SortMode_CanExecute, Column.GetId(), EColumnSortMode::Ascending), FIsActionChecked::CreateSP(this, &STimersView::HeaderMenu_SortMode_IsChecked, Column.GetId(), EColumnSortMode::Ascending) );
1432   Вызывает MenuBuilder.AddMenuEntry ( FText::Format(LOCTEXT("ContextMenu_SortAscending_Fmt", "Sort Ascending (by {0})"), Column.GetTitleName()), FText::Format(LOCTEXT("ContextMenu_SortAscending_Desc_Fmt", "Sorts ascending by {0}."), Column.GetTitleName()), FSlateIcon(FAppStyle::Get().GetStyleSetName(), "Icons.SortUp"), Action_SortAscending, NAME_None, EUserInterfaceActionType::RadioButton )
1442   Объявляет — FUIAction Action_SortDescending ( FExecuteAction::CreateSP(this, &STimersView::HeaderMenu_SortMode_Execute, Column.GetId(), EColumnSortMode::Descending), FCanExecuteAction::CreateSP(this, &STimersView::HeaderMenu_SortMode_CanExecute, Column.GetId(), EColumnSortMode::Descending), FIsActionChecked::CreateSP(this, &STimersView::HeaderMenu_SortMode_IsChecked, Column.GetId(), EColumnSortMode::Descending) );
1448   Вызывает MenuBuilder.AddMenuEntry ( FText::Format(LOCTEXT("ContextMenu_SortDescending_Fmt", "Sort Descending (by {0})"), Column.GetTitleName()), FText::Format(LOCTEXT("ContextMenu_SortDescending_Desc_Fmt", "Sorts descending by {0}."), Column.GetTitleName()), FSlateIcon(FAppStyle::Get().GetStyleSetName(), "Icons.SortDown"), Action_SortDescending, NAME_None, EUserInterfaceActionType::RadioButton )
1459 Вызывает MenuBuilder.AddSubMenu ( LOCTEXT("ContextMenu_SortBy_SubMenu", "Sort By"), LOCTEXT("ContextMenu_SortBy_SubMenu_Desc", "Sorts by a column."), FNewMenuDelegate::CreateSP(this, &STimersView::TreeView_BuildSortByMenu), false, FSlateIcon(FInsightsStyle::GetStyleSetName(), "Icons.SortBy") )
1468 Вызывает MenuBuilder.EndSection()
1470 Вызывает MenuBuilder.BeginSection("ColumnVisibility", LOCTEXT("ContextMenu_Section_ColumnVisibility", "Column Visibility"))
1472 Если (Column.CanBeHidden())
1474   Объявляет — FUIAction Action_HideColumn ( FExecuteAction::CreateSP(this, &STimersView::HideColumn, Column.GetId()), FCanExecuteAction::CreateSP(this, &STimersView::CanHideColumn, Column.GetId()) );
1479   Вызывает MenuBuilder.AddMenuEntry ( LOCTEXT("ContextMenu_HideColumn", "Hide"), LOCTEXT("ContextMenu_HideColumn_Desc", "Hides the selected column."), FSlateIcon(), Action_HideColumn, NAME_None, EUserInterfaceActionType::Button )
1490 Вызывает MenuBuilder.AddSubMenu ( LOCTEXT("ContextMenu_ViewColumn_SubMenu", "View Column"), LOCTEXT("ContextMenu_ViewColumn_SubMenu_Desc", "Hides or shows columns."), FNewMenuDelegate::CreateSP(this, &STimersView::TreeView_BuildViewColumnMenu), false, FSlateIcon(FInsightsStyle::GetStyleSetName(), "Icons.ViewColumn") )
1499 Объявляет — FUIAction Action_ShowAllColumns ( FExecuteAction::CreateSP(this, &STimersView::ContextMenu_ShowAllColumns_Execute), FCanExecuteAction::CreateSP(this, &STimersView::ContextMenu_ShowAllColumns_CanExecute) );
1504 Вызывает MenuBuilder.AddMenuEntry ( LOCTEXT("ContextMenu_ShowAllColumns", "Show All Columns"), LOCTEXT("ContextMenu_ShowAllColumns_Desc", "Resets tree view to show all columns."), FSlateIcon(FInsightsStyle::GetStyleSetName(), "Icons.ResetColumn"), Action_ShowAllColumns, NAME_None, EUserInterfaceActionType::Button )
1514 Объявляет — FUIAction Action_ShowMinMaxMedColumns ( FExecuteAction::CreateSP(this, &STimersView::ContextMenu_ShowMinMaxMedColumns_Execute), FCanExecuteAction::CreateSP(this, &STimersView::ContextMenu_ShowMinMaxMedColumns_CanExecute) );
1519 Вызывает MenuBuilder.AddMenuEntry ( LOCTEXT("ContextMenu_ShowMinMaxMedColumns", "Reset Columns to Min/Max/Median Preset"), LOCTEXT("ContextMenu_ShowMinMaxMedColumns_Desc", "Resets columns to Min/Max/Median preset."), FSlateIcon(FInsightsStyle::GetStyleSetName(), "Icons.ResetColumn"), Action_ShowMinMaxMedColumns, NAME_None, EUserInterfaceActionType::Button )
1529 Объявляет — FUIAction Action_ResetColumns ( FExecuteAction::CreateSP(this, &STimersView::ContextMenu_ResetColumns_Execute), FCanExecuteAction::CreateSP(this, &STimersView::ContextMenu_ResetColumns_CanExecute) );
1534 Вызывает MenuBuilder.AddMenuEntry ( LOCTEXT("ContextMenu_ResetColumns", "Reset Columns to Default"), LOCTEXT("ContextMenu_ResetColumns_Desc", "Resets columns to default."), FSlateIcon(FInsightsStyle::GetStyleSetName(), "Icons.ResetColumn"), Action_ResetColumns, NAME_None, EUserInterfaceActionType::Button )
1544 Вызывает MenuBuilder.EndSection()
1546 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-980426"></a>

## UE::Insights::TimingProfiler::STimersView::InsightsManager_OnSessionChanged

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimersView.cpp, строка 1551 · function

```
void UE::Insights::TimingProfiler::STimersView::InsightsManager_OnSessionChanged()
```

AST · строки 1551–1563

```
1553 Объявляет — TSharedPtr<const TraceServices::IAnalysisSession> NewSession = FInsightsManager::Get()->GetSession();
1554 Если (NewSession != Session)
1556   Записывает в Session значение NewSession
1557   Вызывает Reset()
1559 Иначе
1561   Вызывает UpdateTree()
```

<a id="sym-980427"></a>

## UE::Insights::TimingProfiler::STimersView::InsightsManager_OnSessionAnalysisCompleted

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimersView.cpp, строка 1567 · function

```
void UE::Insights::TimingProfiler::STimersView::InsightsManager_OnSessionAnalysisCompleted()
```

AST · строки 1567–1593

```
1570 Вызывает RebuildTree(true)
1573 Если (Aggregator->IsEmptyTimeInterval() && !Aggregator->IsRunning())
1575   Объявляет — TSharedPtr<FInsightsManager> InsightsManager = FInsightsManager::Get();
1576   Вызывает InsightsManager->UpdateSessionDuration()
1577   Объявляет — const double SessionDuration = InsightsManager->GetSessionDuration();
1579   Объявляет — constexpr double Delta = 0.0;
1581   Вызывает Aggregator->Cancel()
1582   Вызывает Aggregator->SetAggregationMode(AggregationMode)
1583   Вызывает Aggregator->SetTimeInterval(0.0 - Delta, SessionDuration + Delta)
1584   Вызывает Aggregator->Start()
1586   Если (ColumnBeingSorted == NAME_None)
1589     Вызывает SetSortModeForColumn(GetDefaultColumnBeingSorted(), GetDefaultColumnSortMode())
1590     Вызывает TreeView_Refresh()
```

<a id="sym-980428"></a>

## UE::Insights::TimingProfiler::STimersView::UpdateTree

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimersView.cpp, строка 1597 · function

```
void UE::Insights::TimingProfiler::STimersView::UpdateTree()
```

AST · строки 1597–1602

```
1599 Вызывает CreateGroups()
1600 Вызывает SortTreeNodes()
1601 Вызывает ApplyFiltering()
```

<a id="sym-980429"></a>

## UE::Insights::TimingProfiler::STimersView::ApplyFiltering

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimersView.cpp, строка 1606 · function

```
void UE::Insights::TimingProfiler::STimersView::ApplyFiltering()
```

AST · строки 1606–1727

```
1608 Объявляет — FStopwatch Stopwatch;
1609 Вызывает Stopwatch.Start()
1611 Вызывает FilteredGroupNodes.Reset()
1614 Объявляет — const int32 NumGroups = GroupNodes.Num();
1615 Цикл — for (int32 GroupIndex = 0; GroupIndex < NumGroups; ++GroupIndex)
1617   Объявляет — FTimerNodePtr& GroupPtr = GroupNodes[GroupIndex];
1618   Вызывает GroupPtr->ClearFilteredChildren()
1619   Объявляет — const bool bIsGroupVisible = Filters->PassesAllFilters(GroupPtr);
1621   Объявляет — const TArray<FBaseTreeNodePtr>& GroupChildren = GroupPtr->GetChildren();
1622   Объявляет — int32 NumVisibleChildren = 0;
1623   Перебор — for (const FBaseTreeNodePtr& ChildPtr : GroupChildren)
1625     Вызывает check(ChildPtr->Is<FTimerNode>())
1626     Объявляет — const FTimerNodePtr& NodePtr = StaticCastSharedPtr<FTimerNode>(ChildPtr);
1628     Объявляет — const bool bIsChildVisible = (!bFilterOutZeroCountTimers || NodePtr->GetAggregatedStats().InstanceCount > 0) && bTimerTypeIsVisible[static_cast<int>(NodePtr->GetType())] && Filters->PassesAllFilters(NodePtr);
1633     Если (bIsChildVisible)
1636       Вызывает GroupPtr->AddFilteredChild(NodePtr)
1637       Операция — NumVisibleChildren++
1641   Если (bIsGroupVisible || NumVisibleChildren > 0)
1644     Вызывает FilteredGroupNodes.Add(GroupPtr)
1645     Вызывает GroupPtr->SetExpansion(true)
1647   Иначе
1649     Вызывает GroupPtr->SetExpansion(false)
1654 Объявляет — const bool bNonEmptyTextFilter = !TextFilter->GetRawFilterText().IsEmpty();
1655 Если (bNonEmptyTextFilter)
1657   Если (!bExpansionSaved)
1659     Вызывает ExpandedNodes.Empty()
1660     Вызывает TreeView->GetExpandedItems(ExpandedNodes)
1661     Записывает в bExpansionSaved значение true
1664   Перебор — for (const FTimerNodePtr& GroupPtr : FilteredGroupNodes)
1666     Вызывает TreeView->SetItemExpansion(GroupPtr, GroupPtr->IsExpanded())
1669 Иначе
1671   Если (bExpansionSaved)
1674     Вызывает TreeView->ClearExpandedItems()
1675     Цикл — for (auto It = ExpandedNodes.CreateConstIterator(); It; ++It)
1677       Вызывает TreeView->SetItemExpansion(*It, true)
1679     Записывает в bExpansionSaved значение false
1684 Перебор — for (FTimerNodePtr& GroupPtr : FilteredGroupNodes)
1686   Объявляет — TraceServices::FTimingProfilerAggregatedStats& AggregatedStats = GroupPtr->GetAggregatedStats();
1688   Вызывает GroupPtr->ResetAggregatedStats()
1690   Объявляет — constexpr double NanTimeValue = std::numeric_limits<double>::quiet_NaN();
1691   Записывает в AggregatedStats.MedianInclusiveTime значение NanTimeValue
1692   Записывает в AggregatedStats.MedianExclusiveTime значение NanTimeValue
1694   Объявляет — const TArray<FBaseTreeNodePtr>& GroupChildren = GroupPtr->GetFilteredChildren();
1695   Перебор — for (const FBaseTreeNodePtr& ChildPtr : GroupChildren)
1697     Вызывает check(ChildPtr->Is<FTimerNode>())
1698     Объявляет — const FTimerNodePtr& NodePtr = StaticCastSharedPtr<FTimerNode>(ChildPtr);
1699     Объявляет — const TraceServices::FTimingProfilerAggregatedStats& NodeAggregatedStats = NodePtr->GetAggregatedStats();
1701     Если (NodeAggregatedStats.InstanceCount > 0)
1703       Обновляет AggregatedStats.InstanceCount операцией += с NodeAggregatedStats.InstanceCount
1704       Обновляет AggregatedStats.AverageInstanceCount операцией += с NodeAggregatedStats.AverageInstanceCount
1705       Обновляет AggregatedStats.AverageInclusiveTime операцией += с NodeAggregatedStats.AverageInclusiveTime
1706       Обновляет AggregatedStats.AverageExclusiveTime операцией += с NodeAggregatedStats.AverageExclusiveTime
1707       Обновляет AggregatedStats.TotalInclusiveTime операцией += с NodeAggregatedStats.TotalInclusiveTime
1708       Записывает в AggregatedStats.MinInclusiveTime значение FMath::Min(AggregatedStats.MinInclusiveTime, NodeAggregatedStats.MinInclusiveTime)
1709       Записывает в AggregatedStats.MaxInclusiveTime значение FMath::Max(AggregatedStats.MaxInclusiveTime, NodeAggregatedStats.MaxInclusiveTime)
1710       Обновляет AggregatedStats.TotalExclusiveTime операцией += с NodeAggregatedStats.TotalExclusiveTime
1711       Записывает в AggregatedStats.MinExclusiveTime значение FMath::Min(AggregatedStats.MinExclusiveTime, NodeAggregatedStats.MinExclusiveTime)
1712       Записывает в AggregatedStats.MaxExclusiveTime значение FMath::Max(AggregatedStats.MaxExclusiveTime, NodeAggregatedStats.MaxExclusiveTime)
1718 Вызывает TreeView->RequestTreeRefresh()
1720 Вызывает Stopwatch.Stop()
1721 Объявляет — const double TotalTime = Stopwatch.GetAccumulatedTime();
1722 Если (TotalTime > 0.1)
1724   Вызывает UE_LOGF(LogTimingProfiler, Log, "[Timers] Tree view filtered in %.3fs (%d timers)", TotalTime, TimerNodes.Num())
```

<a id="sym-980430"></a>

## UE::Insights::TimingProfiler::STimersView::HandleItemToStringArray

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimersView.cpp, строка 1731 · function

```
void UE::Insights::TimingProfiler::STimersView::HandleItemToStringArray(const FTimerNodePtr & FTimerNodePtr,TArray<FString> & OutSearchStrings) const
```

AST · строки 1731–1734

```
1733 Вызывает OutSearchStrings.Add(FTimerNodePtr->GetDisplayName().ToString())
```

<a id="sym-980431"></a>

## UE::Insights::TimingProfiler::STimersView::GetToggleButtonForTimerType

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimersView.cpp, строка 1738 · function

```
TSharedRef<SWidget> UE::Insights::TimingProfiler::STimersView::GetToggleButtonForTimerType(const ETimerNodeType NodeType)
```

AST · строки 1738–1771

```
1740 Возвращает SNew(SCheckBox) .Visibility_Lambda([this, NodeType]() { return static_cast<uint32>(NodeType) < static_cast<uint32>(ETimerNodeType::InvalidOrMax) && bTimerTypeIsEnabled[static_cast<uint32>(NodeType)] ? EVisibility::Visible : EVisibility::Collapsed; }) .Style(FAppStyle::Get(), "ToggleButtonCheckbox") .Padding(FMargin(4.0f, 2.0f, 4.0f, 2.0f)) .HAlign(HAlign_Center) .OnCheckStateChanged(this, &STimersView::FilterByTimerType_OnCheckStateChanged, NodeType) .IsChecked(this, &STimersView::FilterByTimerType_IsChecked, NodeType) .ToolTipText(TimerNodeTypeHelper::ToDescription(NodeType)) [ SNew(SHorizontalBox) //+ SHorizontalBox::Slot() //.Padding(0.0f, 0.0f, 2.0f, 0.0f) //.AutoWidth() //.VAlign(VAlign_Center) //[ // SNew(SImage) // .Image(TimerNodeTypeHelper::GetIconForTimerNodeType(NodeType)) //] + SHorizontalBox::Slot() .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(TimerNodeTypeHelper::ToText(NodeType)) ] ]
```

<a id="sym-980432"></a>

## UE::Insights::TimingProfiler::STimersView::GetToggleButtonForTimerType::__anonb8b844f60902

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimersView.cpp, строка 1742 · function

```
UE::Insights::TimingProfiler::STimersView::GetToggleButtonForTimerType::__anonb8b844f60902()
```

Лямбда AST · строки 1742–1745

```
1741 Захват лямбды — [this, NodeType]
1743 Возвращает static_cast<uint32>(NodeType) < static_cast<uint32>(ETimerNodeType::InvalidOrMax) && bTimerTypeIsEnabled[static_cast<uint32>(NodeType)] ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-980433"></a>

## UE::Insights::TimingProfiler::STimersView::FilterOutZeroCountTimers_OnCheckStateChanged

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimersView.cpp, строка 1775 · function

```
void UE::Insights::TimingProfiler::STimersView::FilterOutZeroCountTimers_OnCheckStateChanged(ECheckBoxState NewRadioState)
```

AST · строки 1775–1779

```
1777 Записывает в bFilterOutZeroCountTimers значение (NewRadioState == ECheckBoxState::Checked)
1778 Вызывает ApplyFiltering()
```

<a id="sym-980434"></a>

## UE::Insights::TimingProfiler::STimersView::FilterOutZeroCountTimers_IsChecked

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimersView.cpp, строка 1783 · function

```
ECheckBoxState UE::Insights::TimingProfiler::STimersView::FilterOutZeroCountTimers_IsChecked() const
```

Выбирает возвращаемое выражение по условию bFilterOutZeroCountTimers. При истинном условии вычисляется ECheckBoxState::Checked, при ложном — ECheckBoxState::Unchecked.

AST · строки 1783–1786

```
1785 Возвращает bFilterOutZeroCountTimers ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-980435"></a>

## UE::Insights::TimingProfiler::STimersView::FilterByTimerType_OnCheckStateChanged

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimersView.cpp, строка 1790 · function

```
void UE::Insights::TimingProfiler::STimersView::FilterByTimerType_OnCheckStateChanged(ECheckBoxState NewRadioState,const ETimerNodeType InNodeType)
```

AST · строки 1790–1794

```
1792 Записывает в bTimerTypeIsVisible[static_cast<int>(InNodeType)] значение (NewRadioState == ECheckBoxState::Checked)
1793 Вызывает ApplyFiltering()
```

<a id="sym-980436"></a>

## UE::Insights::TimingProfiler::STimersView::FilterByTimerType_IsChecked

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimersView.cpp, строка 1798 · function

```
ECheckBoxState UE::Insights::TimingProfiler::STimersView::FilterByTimerType_IsChecked(const ETimerNodeType InNodeType) const
```

AST · строки 1798–1801

```
1800 Возвращает bTimerTypeIsVisible[static_cast<int>(InNodeType)] ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-980437"></a>

## UE::Insights::TimingProfiler::STimersView::TreeView_Refresh

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimersView.cpp, строка 1807 · function

```
void UE::Insights::TimingProfiler::STimersView::TreeView_Refresh()
```

AST · строки 1807–1813

```
1809 Если (TreeView.IsValid())
1811   Вызывает TreeView->RequestTreeRefresh()
```

<a id="sym-980438"></a>

## UE::Insights::TimingProfiler::STimersView::TreeView_OnSelectionChanged

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimersView.cpp, строка 1817 · function

```
void UE::Insights::TimingProfiler::STimersView::TreeView_OnSelectionChanged(FTimerNodePtr SelectedItem,ESelectInfo::Type SelectInfo)
```

AST · строки 1817–1827

```
1819 Если (SelectInfo != ESelectInfo::Direct)
1821   Объявляет — FTimerNodePtr SelectedNode = GetSingleSelectedTimerNode();
1822   Если (SelectedNode.IsValid() && SelectedNode->GetType() != ETimerNodeType::Group)
1824     Вызывает FTimingProfilerManager::Get()->SetSelectedTimer(SelectedNode->GetTimerId())
```

<a id="sym-980439"></a>

## UE::Insights::TimingProfiler::STimersView::GetSingleSelectedTimerNode

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimersView.cpp, строка 1831 · function

```
FTimerNodePtr UE::Insights::TimingProfiler::STimersView::GetSingleSelectedTimerNode() const
```

AST · строки 1831–1840

```
1833 Если (TreeView->GetNumItemsSelected() != 1)
1835   Возвращает nullptr
1837 Объявляет — TArray<FTimerNodePtr> SelectedNodes = TreeView->GetSelectedItems();
1838 Вызывает check(SelectedNodes.Num() == 1)
1839 Возвращает SelectedNodes[0]
```

<a id="sym-980440"></a>

## UE::Insights::TimingProfiler::STimersView::TreeView_OnGetChildren

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimersView.cpp, строка 1844 · function

```
void UE::Insights::TimingProfiler::STimersView::TreeView_OnGetChildren(FTimerNodePtr InParent,TArray<FTimerNodePtr> & OutChildren)
```

AST · строки 1844–1853

```
1846 Объявляет — const TArray<FBaseTreeNodePtr>& Children = InParent->GetFilteredChildren();
1847 Вызывает OutChildren.Reset(Children.Num())
1848 Перебор — for (const FBaseTreeNodePtr& Child : Children)
1850   Вызывает check(Child->Is<FTimerNode>())
1851   Вызывает OutChildren.Add(StaticCastSharedPtr<FTimerNode>(Child))
```

<a id="sym-980441"></a>

## UE::Insights::TimingProfiler::STimersView::TreeView_OnMouseButtonDoubleClick

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimersView.cpp, строка 1857 · function

```
void UE::Insights::TimingProfiler::STimersView::TreeView_OnMouseButtonDoubleClick(FTimerNodePtr NodePtr)
```

AST · строки 1857–1875

```
1859 Если (NodePtr->GetType() == ETimerNodeType::Group)
1861   Объявляет — const bool bIsGroupExpanded = TreeView->IsItemExpanded(NodePtr);
1862   Вызывает TreeView->SetItemExpansion(NodePtr, !bIsGroupExpanded)
1864 Иначе
1866   Если (FSlateApplication::Get().GetModifierKeys().IsControlDown())
1868     Вызывает ToggleTimingViewEventFilter(NodePtr)
1870   Иначе
1872     Вызывает ToggleTimingViewMainGraphEventSeries(NodePtr)
```

<a id="sym-980442"></a>

## UE::Insights::TimingProfiler::STimersView::TreeView_OnGenerateRow

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimersView.cpp, строка 1881 · function

```
TSharedRef<ITableRow> UE::Insights::TimingProfiler::STimersView::TreeView_OnGenerateRow(FTimerNodePtr NodePtr,const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 1881–1894

```
1883 Объявляет — TSharedRef<ITableRow> TableRow = SNew(STimerTableRow, OwnerTable) .OnShouldBeEnabled(this, &STimersView::TableRow_ShouldBeEnabled) .OnIsColumnVisible(this, &STimersView::IsColumnVisible) .OnSetHoveredCell(this, &STimersView::TableRow_SetHoveredCell) .OnGetColumnOutlineHAlignmentDelegate(this, &STimersView::TableRow_GetColumnOutlineHAlignment) .HighlightText(this, &STimersView::TableRow_GetHighlightText) .TablePtr(Table) .TimerNodePtr(NodePtr);
1893 Возвращает TableRow
```

<a id="sym-980443"></a>

## UE::Insights::TimingProfiler::STimersView::TableRow_ShouldBeEnabled

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimersView.cpp, строка 1898 · function

```
bool UE::Insights::TimingProfiler::STimersView::TableRow_ShouldBeEnabled(FTimerNodePtr NodePtr) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 1898–1901

```
1900 Возвращает true
```

<a id="sym-980444"></a>

## UE::Insights::TimingProfiler::STimersView::TableRow_SetHoveredCell

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimersView.cpp, строка 1905 · function

```
void UE::Insights::TimingProfiler::STimersView::TableRow_SetHoveredCell(TSharedPtr<FTable> InTablePtr,TSharedPtr<FTableColumn> InColumnPtr,FTimerNodePtr InNodePtr)
```

AST · строки 1905–1914

```
1907 Записывает в HoveredColumnId значение InColumnPtr ? InColumnPtr->GetId() : FName()
1909 Объявляет — const bool bIsAnyMenusVisible = FSlateApplication::Get().AnyMenusVisible();
1910 Если (!HasMouseCapture() && !bIsAnyMenusVisible)
1912   Записывает в HoveredNodePtr значение InNodePtr
```

<a id="sym-980445"></a>

## UE::Insights::TimingProfiler::STimersView::TableRow_GetColumnOutlineHAlignment

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimersView.cpp, строка 1918 · function

```
EHorizontalAlignment UE::Insights::TimingProfiler::STimersView::TableRow_GetColumnOutlineHAlignment(const FName ColumnId) const
```

AST · строки 1918–1937

```
1920 Объявляет — const TIndirectArray<SHeaderRow::FColumn>& Columns = TreeViewHeaderRow->GetColumns();
1923 Если (Columns.Num() == 0 || Columns[0].ColumnId == ColumnId)
1926   Возвращает HAlign_Left
1929 Иначе
1929   Если (Columns[Columns.Num() - 1].ColumnId == ColumnId)
1931     Возвращает HAlign_Right
1935 Возвращает HAlign_Center
```

<a id="sym-980446"></a>

## UE::Insights::TimingProfiler::STimersView::TableRow_GetHighlightText

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimersView.cpp, строка 1941 · function

```
FText UE::Insights::TimingProfiler::STimersView::TableRow_GetHighlightText() const
```

Возвращает результат SearchBox->GetText без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1941–1944

```
1943 Возвращает SearchBox->GetText()
```

<a id="sym-980447"></a>

## UE::Insights::TimingProfiler::STimersView::SearchBox_OnTextChanged

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimersView.cpp, строка 1950 · function

```
void UE::Insights::TimingProfiler::STimersView::SearchBox_OnTextChanged(const FText & InFilterText)
```

AST · строки 1950–1955

```
1952 Вызывает TextFilter->SetRawFilterText(InFilterText)
1953 Вызывает SearchBox->SetError(TextFilter->GetFilterErrorText())
1954 Вызывает ApplyFiltering()
```

<a id="sym-980448"></a>

## UE::Insights::TimingProfiler::STimersView::GetMinimumThreadRatio

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimersView.cpp, строка 1961 · function

```
double UE::Insights::TimingProfiler::STimersView::GetMinimumThreadRatio() const
```

AST · строки 1961–1964

```
1963 Возвращает 1.0f / (double)GThreadPool->GetNumThreads()
```

<a id="sym-980449"></a>

## UE::Insights::TimingProfiler::STimersView::GetThreadRatio

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimersView.cpp, строка 1968 · function

```
FText UE::Insights::TimingProfiler::STimersView::GetThreadRatio() const
```

AST · строки 1968–1981

```
1970 Если (Session.IsValid())
1972   Объявляет — const TraceServices::ITimingProfilerProvider* TimingProfilerProvider = TraceServices::ReadTimingProfilerProvider(*Session.Get());
1973   Если (TimingProfilerProvider)
1975     Объявляет — TraceServices::FAnalysisSessionReadScope SessionReadScope(*Session.Get());
1977     Возвращает FText::AsNumber((int)(TimingProfilerProvider->GetRatioOfThreadsToUse() * GThreadPool->GetNumThreads()))
1980 Возвращает FText::AsNumber((int)(0.75 * GThreadPool->GetNumThreads()))
```

<a id="sym-980450"></a>

## UE::Insights::TimingProfiler::STimersView::OnThreadRatioCommited

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimersView.cpp, строка 1985 · function

```
void UE::Insights::TimingProfiler::STimersView::OnThreadRatioCommited(double InNewValue)
```

AST · строки 1985–2005

```
1987 Объявляет — double ClampedNewValue = FMath::Clamp( InNewValue / GThreadPool->GetNumThreads(), GetMinimumThreadRatio(), 1.0);
1992 Если (Session.IsValid())
1994   Объявляет — TraceServices::IAnalysisSession& EditableSession = *const_cast<TraceServices::IAnalysisSession*>(Session.Get());
1995   Объявляет — TraceServices::IEditableTimingProfilerProvider* TimingProfilerProvider = TraceServices::EditTimingProfilerProvider(EditableSession);
1996   Если (TimingProfilerProvider)
1998     Объявляет — TraceServices::FAnalysisSessionEditScope SessionEditScope(EditableSession);
1999     Вызывает TimingProfilerProvider->SetRatioOfThreadsToUse(ClampedNewValue)
2003 Объявляет — FInsightsSettings& Settings = FInsightsManager::Get()->GetSettings();
2004 Вызывает Settings.SetAndSaveThreadRatio(ClampedNewValue)
```

<a id="sym-980451"></a>

## UE::Insights::TimingProfiler::STimersView::SearchBox_IsEnabled

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimersView.cpp, строка 2009 · function

```
bool UE::Insights::TimingProfiler::STimersView::SearchBox_IsEnabled() const
```

AST · строки 2009–2012

```
2011 Возвращает TimerNodes.Num() > 0
```

<a id="sym-980452"></a>

## UE::Insights::TimingProfiler::STimersView::CreateGroups

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimersView.cpp, строка 2018 · function

```
void UE::Insights::TimingProfiler::STimersView::CreateGroups()
```

AST · строки 2018–2143

```
2020 Объявляет — FStopwatch Stopwatch;
2021 Вызывает Stopwatch.Start()
2023 Если (GroupingMode == ETimerGroupingMode::Flat)
2025   Вызывает GroupNodes.Reset()
2027   Объявляет — FTimerNodePtr GroupPtr = MakeShared<FTimerNode>(LOCTEXT("GroupName_All", "All"));
2028   Вызывает GroupNodes.Add(GroupPtr)
2030   Перебор — for (const FTimerNodePtr& NodePtr : TimerNodes)
2032     Вызывает GroupPtr->AddChildAndSetParent(NodePtr)
2034   Вызывает TreeView->SetItemExpansion(GroupPtr, true)
2037 Иначе
2037   Если (GroupingMode == ETimerGroupingMode::ByMetaGroupName)
2039     Объявляет — TMap<FName, FTimerNodePtr> GroupNodeSet;
2040     Перебор — for (const FTimerNodePtr& NodePtr : TimerNodes)
2042       Объявляет — const FName GroupName = NodePtr->GetMetaGroupName();
2043       Объявляет — FTimerNodePtr GroupPtr = GroupNodeSet.FindRef(GroupName);
2044       Если (!GroupPtr)
2046         Объявляет — const FText DisplayName = FText::FromName(GroupName);
2047         Записывает в GroupPtr значение GroupNodeSet.Add(GroupName, MakeShared<FTimerNode>(DisplayName))
2049       Вызывает GroupPtr->AddChildAndSetParent(NodePtr)
2050       Вызывает TreeView->SetItemExpansion(GroupPtr, true)
2052     Вызывает GroupNodeSet.KeySort([](const FName& A, const FName& B) { return A.Compare(B) < 0; })
2053     Вызывает GroupNodeSet.GenerateValueArray(GroupNodes)
2056   Иначе
2056     Если (GroupingMode == ETimerGroupingMode::ByType)
2058       Объявляет — TMap<ETimerNodeType, FTimerNodePtr> GroupNodeSet;
2059       Перебор — for (const FTimerNodePtr& NodePtr : TimerNodes)
2061         Объявляет — const ETimerNodeType NodeType = NodePtr->GetType();
2062         Объявляет — FTimerNodePtr GroupPtr = GroupNodeSet.FindRef(NodeType);
2063         Если (!GroupPtr)
2065           Объявляет — const FText GroupName = TimerNodeTypeHelper::ToText(NodeType);
2066           Записывает в GroupPtr значение GroupNodeSet.Add(NodeType, MakeShared<FTimerNode>(GroupName))
2068         Вызывает GroupPtr->AddChildAndSetParent(NodePtr)
2069         Вызывает TreeView->SetItemExpansion(GroupPtr, true)
2071       Вызывает GroupNodeSet.KeySort([](const ETimerNodeType& A, const ETimerNodeType& B) { return A < B; })
2072       Вызывает GroupNodeSet.GenerateValueArray(GroupNodes)
2075     Иначе
2075       Если (GroupingMode == ETimerGroupingMode::ByName)
2077         Объявляет — TMap<TCHAR, FTimerNodePtr> GroupNodeSet;
2078         Перебор — for (const FTimerNodePtr& NodePtr : TimerNodes)
2080           Объявляет — FString FirstLetterStr(NodePtr->GetDisplayName().ToString().Left(1).ToUpper());
2081           Объявляет — const TCHAR FirstLetter = FirstLetterStr.Len() > 0 ? FirstLetterStr[0] : TEXT('\0');
2082           Объявляет — FTimerNodePtr GroupPtr = GroupNodeSet.FindRef(FirstLetter);
2083           Если (!GroupPtr)
2085             Объявляет — const FText GroupName = FText::FromString(FirstLetterStr);
2086             Записывает в GroupPtr значение GroupNodeSet.Add(FirstLetter, MakeShared<FTimerNode>(GroupName))
2088           Вызывает GroupPtr->AddChildAndSetParent(NodePtr)
2090         Вызывает GroupNodeSet.KeySort([](const TCHAR& A, const TCHAR& B) { return A < B; })
2091         Вызывает GroupNodeSet.GenerateValueArray(GroupNodes)
2094       Иначе
2094         Если (GroupingMode == ETimerGroupingMode::ByInstanceCount)
2096           Объявляет — const TCHAR* Orders[] = { TEXT("1"), TEXT("10"), TEXT("100"), TEXT("1K"), TEXT("10K"), TEXT("100K"), TEXT("1M"), TEXT("10M"), TEXT("100M"), TEXT("1G"), TEXT("10G"), TEXT("100G"), TEXT("1T") };
2104           Объявляет — const uint32 MaxOrder = UE_ARRAY_COUNT(Orders);
2105           Объявляет — TMap<uint32, FTimerNodePtr> GroupNodeSet;
2106           Перебор — for (const FTimerNodePtr& NodePtr : TimerNodes)
2108             Объявляет — uint64 InstanceCount = NodePtr->GetAggregatedStats().InstanceCount;
2109             Объявляет — uint32 Order = 0;
2110             Цикл с условием — while (InstanceCount)
2112               Обновляет InstanceCount операцией /= с 10
2113               Операция — Order++
2115             Объявляет — FTimerNodePtr GroupPtr = GroupNodeSet.FindRef(Order);
2116             Если (!GroupPtr)
2118               Объявляет — const FText GroupName = (Order == 0) ? LOCTEXT("GroupName_ZeroCount", "Count == 0") : (Order < MaxOrder) ? FText::Format(LOCTEXT("GroupName_CountFmt1", "Count: [{0} .. {1})"), FText::FromString(Orders[Order - 1]), FText::FromString(Orders[Order])) : FText::Format(LOCTEXT("GroupName_CountFmt2", "Count >= {0}"), FText::FromString(Orders[MaxOrder - 1]));
2124               Записывает в GroupPtr значение GroupNodeSet.Add(Order, MakeShared<FTimerNode>(GroupName))
2126             Вызывает GroupPtr->AddChildAndSetParent(NodePtr)
2128           Вызывает GroupNodeSet.KeySort([](const uint32& A, const uint32& B) { return A > B; })
2129           Вызывает GroupNodeSet.GenerateValueArray(GroupNodes)
2131         Иначе
2133           Вызывает unimplemented()
2136 Вызывает Stopwatch.Stop()
2137 Объявляет — const double TotalTime = Stopwatch.GetAccumulatedTime();
2138 Если (TotalTime > 0.1)
2140   Вызывает UE_LOGF(LogTimingProfiler, Log, "[Timers] Tree view grouping updated in %.3fs (%d timers)", TotalTime, TimerNodes.Num())
```

<a id="sym-980453"></a>

## UE::Insights::TimingProfiler::STimersView::CreateGroups::__anonb8b844f60a02

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimersView.cpp, строка 2052 · function

```
UE::Insights::TimingProfiler::STimersView::CreateGroups::__anonb8b844f60a02(const FName& A, const FName& B)
```

Лямбда AST · строки 2052–2052

```
2052 Захват лямбды — []
2052 Возвращает A.Compare(B) < 0
```

<a id="sym-980454"></a>

## UE::Insights::TimingProfiler::STimersView::CreateGroups::__anonb8b844f60b02

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimersView.cpp, строка 2071 · function

```
UE::Insights::TimingProfiler::STimersView::CreateGroups::__anonb8b844f60b02(const ETimerNodeType& A, const ETimerNodeType& B)
```

Лямбда AST · строки 2071–2071

```
2071 Захват лямбды — []
2071 Возвращает A < B
```

<a id="sym-980455"></a>

## UE::Insights::TimingProfiler::STimersView::CreateGroups::__anonb8b844f60c02

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimersView.cpp, строка 2090 · function

```
UE::Insights::TimingProfiler::STimersView::CreateGroups::__anonb8b844f60c02(const TCHAR& A, const TCHAR& B)
```

Лямбда AST · строки 2090–2090

```
2090 Захват лямбды — []
2090 Возвращает A < B
```

<a id="sym-980456"></a>

## UE::Insights::TimingProfiler::STimersView::CreateGroups::__anonb8b844f60d02

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimersView.cpp, строка 2128 · function

```
UE::Insights::TimingProfiler::STimersView::CreateGroups::__anonb8b844f60d02(const uint32& A, const uint32& B)
```

Лямбда AST · строки 2128–2128

```
2128 Захват лямбды — []
2128 Возвращает A > B
```

<a id="sym-980457"></a>

## UE::Insights::TimingProfiler::STimersView::CreateGroupByOptionsSources

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimersView.cpp, строка 2147 · function

```
void UE::Insights::TimingProfiler::STimersView::CreateGroupByOptionsSources()
```

AST · строки 2147–2165

```
2149 Вызывает GroupByOptionsSource.Reset(3)
2152 Вызывает GroupByOptionsSource.Add(MakeShared<ETimerGroupingMode>(ETimerGroupingMode::Flat))
2153 Вызывает GroupByOptionsSource.Add(MakeShared<ETimerGroupingMode>(ETimerGroupingMode::ByName))
2155 Вызывает GroupByOptionsSource.Add(MakeShared<ETimerGroupingMode>(ETimerGroupingMode::ByType))
2156 Вызывает GroupByOptionsSource.Add(MakeShared<ETimerGroupingMode>(ETimerGroupingMode::ByInstanceCount))
2158 Объявляет — ETimerGroupingModePtr* GroupingModePtrPtr = GroupByOptionsSource.FindByPredicate([&](const ETimerGroupingModePtr InGroupingModePtr) { return *InGroupingModePtr == GroupingMode; });
2159 Если (GroupingModePtrPtr != nullptr)
2161   Вызывает GroupByComboBox->SetSelectedItem(*GroupingModePtrPtr)
2164 Вызывает GroupByComboBox->RefreshOptions()
```

<a id="sym-980458"></a>

## UE::Insights::TimingProfiler::STimersView::CreateGroupByOptionsSources::__anonb8b844f60e02

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimersView.cpp, строка 2158 · function

```
UE::Insights::TimingProfiler::STimersView::CreateGroupByOptionsSources::__anonb8b844f60e02(const ETimerGroupingModePtr InGroupingModePtr)
```

Лямбда AST · строки 2158–2158

```
2158 Захват лямбды — [&]
2158 Возвращает *InGroupingModePtr == GroupingMode
```

<a id="sym-980459"></a>

## UE::Insights::TimingProfiler::STimersView::GroupBy_OnSelectionChanged

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimersView.cpp, строка 2169 · function

```
void UE::Insights::TimingProfiler::STimersView::GroupBy_OnSelectionChanged(TSharedPtr<ETimerGroupingMode> NewGroupingMode,ESelectInfo::Type SelectInfo)
```

AST · строки 2169–2181

```
2171 Если (SelectInfo != ESelectInfo::Direct && NewGroupingMode.IsValid() && *NewGroupingMode != GroupingMode)
2175   Записывает в GroupingMode значение *NewGroupingMode
2177   Вызывает CreateGroups()
2178   Вызывает SortTreeNodes()
2179   Вызывает ApplyFiltering()
```

<a id="sym-980460"></a>

## UE::Insights::TimingProfiler::STimersView::GroupBy_OnGenerateWidget

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimersView.cpp, строка 2185 · function

```
TSharedRef<SWidget> UE::Insights::TimingProfiler::STimersView::GroupBy_OnGenerateWidget(TSharedPtr<ETimerGroupingMode> InGroupingMode) const
```

AST · строки 2185–2191

```
2187 Вызывает check(InGroupingMode.IsValid())
2188 Возвращает SNew(STextBlock) .Text(TimerNodeGroupingHelper::ToText(*InGroupingMode)) .ToolTipText(TimerNodeGroupingHelper::ToDescription(*InGroupingMode))
```

<a id="sym-980461"></a>

## UE::Insights::TimingProfiler::STimersView::GroupBy_GetSelectedText

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimersView.cpp, строка 2195 · function

```
FText UE::Insights::TimingProfiler::STimersView::GroupBy_GetSelectedText() const
```

Возвращает результат TimerNodeGroupingHelper::ToText с аргументами GroupingMode. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2195–2198

```
2197 Возвращает TimerNodeGroupingHelper::ToText(GroupingMode)
```

<a id="sym-980462"></a>

## UE::Insights::TimingProfiler::STimersView::GroupBy_GetSelectedTooltipText

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimersView.cpp, строка 2202 · function

```
FText UE::Insights::TimingProfiler::STimersView::GroupBy_GetSelectedTooltipText() const
```

Возвращает результат TimerNodeGroupingHelper::ToDescription с аргументами GroupingMode. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2202–2205

```
2204 Возвращает TimerNodeGroupingHelper::ToDescription(GroupingMode)
```

<a id="sym-980463"></a>

## UE::Insights::TimingProfiler::STimersView::CreateModeOptionsSources

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimersView.cpp, строка 2211 · function

```
void UE::Insights::TimingProfiler::STimersView::CreateModeOptionsSources()
```

AST · строки 2211–2228

```
2213 Вызывает ModeOptionsSource.Reset(uint32(ETimerAggregationMode::Count))
2214 Цикл — for (uint32 Mode = 0; Mode < uint32(ETimerAggregationMode::Count); ++Mode)
2216   Вызывает ModeOptionsSource.Add(MakeShared<ETimerAggregationMode>(ETimerAggregationMode(Mode)))
2219 Перебор — for (TSharedPtr<ETimerAggregationMode> Option : ModeOptionsSource)
2221   Если (*Option == AggregationMode)
2223     Вызывает ModeComboBox->SetSelectedItem(Option)
2227 Вызывает ModeComboBox->RefreshOptions()
```

<a id="sym-980464"></a>

## UE::Insights::TimingProfiler::STimersView::Mode_OnSelectionChanged

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimersView.cpp, строка 2232 · function

```
void UE::Insights::TimingProfiler::STimersView::Mode_OnSelectionChanged(TSharedPtr<ETimerAggregationMode> InAggregationMode,ESelectInfo::Type SelectInfo)
```

AST · строки 2232–2248

```
2234 Если (!InAggregationMode.IsValid() || *InAggregationMode == AggregationMode)
2236   Завершает вызов без значения
2239 Вызывает SaveVisibleColumnsSettings()
2240 Записывает в AggregationMode значение *InAggregationMode
2241 Вызывает LoadVisibleColumnsSettings()
2243 Вызывает SetTimingViewFrameType()
2245 Вызывает Aggregator->SetAggregationMode(AggregationMode)
2246 Вызывает Aggregator->Cancel()
2247 Вызывает Aggregator->Start()
```

<a id="sym-980465"></a>

## UE::Insights::TimingProfiler::STimersView::Mode_OnGenerateWidget

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimersView.cpp, строка 2252 · function

```
TSharedRef<SWidget> UE::Insights::TimingProfiler::STimersView::Mode_OnGenerateWidget(TSharedPtr<ETimerAggregationMode> InAggregationMode) const
```

AST · строки 2252–2258

```
2254 Вызывает check(InAggregationMode.IsValid())
2255 Возвращает SNew(STextBlock) .Text(Mode_GetText(*InAggregationMode)) .ToolTipText(Mode_GetTooltipText(*InAggregationMode))
```

<a id="sym-980466"></a>

## UE::Insights::TimingProfiler::STimersView::Mode_GetSelectedText

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimersView.cpp, строка 2262 · function

```
FText UE::Insights::TimingProfiler::STimersView::Mode_GetSelectedText() const
```

Возвращает результат Mode_GetText с аргументами AggregationMode. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2262–2265

```
2264 Возвращает Mode_GetText(AggregationMode)
```

<a id="sym-980467"></a>

## UE::Insights::TimingProfiler::STimersView::Mode_GetText

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimersView.cpp, строка 2269 · function

```
FText UE::Insights::TimingProfiler::STimersView::Mode_GetText(ETimerAggregationMode InAggregationMode) const
```

AST · строки 2269–2282

```
2271 Выбор ветви — switch (InAggregationMode)
2273   Ветка ETimerAggregationMode::Instance
2274     Возвращает LOCTEXT("InstanceMode", "Instance")
2275   Ветка ETimerAggregationMode::GameFrame
2276     Возвращает LOCTEXT("GameFrameMode", "Game Frame")
2277   Ветка ETimerAggregationMode::RenderingFrame
2278     Возвращает LOCTEXT("RenderingFrameMode", "Rendering Frame")
2281 Возвращает FText()
```

<a id="sym-980468"></a>

## UE::Insights::TimingProfiler::STimersView::Mode_GetSelectedTooltipText

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimersView.cpp, строка 2286 · function

```
FText UE::Insights::TimingProfiler::STimersView::Mode_GetSelectedTooltipText() const
```

Возвращает результат Mode_GetTooltipText с аргументами AggregationMode. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2286–2289

```
2288 Возвращает Mode_GetTooltipText(AggregationMode)
```

<a id="sym-980469"></a>

## UE::Insights::TimingProfiler::STimersView::Mode_GetTooltipText

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimersView.cpp, строка 2293 · function

```
FText UE::Insights::TimingProfiler::STimersView::Mode_GetTooltipText(ETimerAggregationMode InAggregationMode) const
```

AST · строки 2293–2306

```
2295 Выбор ветви — switch (InAggregationMode)
2297   Ветка ETimerAggregationMode::Instance
2298     Возвращает LOCTEXT("ModeInstanceTooltip", "'Instance' Aggregation Mode\nCalculates the stats per event instance.")
2299   Ветка ETimerAggregationMode::GameFrame
2300     Возвращает LOCTEXT("ModeGameFrameTooltip", "'Game Frame' Aggregation Mode\nCalculates the timer stats per game frame.")
2301   Ветка ETimerAggregationMode::RenderingFrame
2302     Возвращает LOCTEXT("ModeRenderingFrameTooltip", "'Rendering Frame' Aggregation Mode\nCalculates the timer stats per rendering frame.")
2305 Возвращает FText()
```

<a id="sym-980470"></a>

## UE::Insights::TimingProfiler::STimersView::GetDefaultColumnBeingSorted

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimersView.cpp, строка 2312 · function

```
const FName UE::Insights::TimingProfiler::STimersView::GetDefaultColumnBeingSorted()
```

AST · строки 2312–2315

```
2314 Возвращает FTimersViewColumns::TotalInclusiveTimeColumnID
```

<a id="sym-980471"></a>

## UE::Insights::TimingProfiler::STimersView::GetDefaultColumnSortMode

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimersView.cpp, строка 2319 · function

```
const EColumnSortMode::Type UE::Insights::TimingProfiler::STimersView::GetDefaultColumnSortMode()
```

AST · строки 2319–2322

```
2321 Возвращает EColumnSortMode::Descending
```

<a id="sym-980472"></a>

## UE::Insights::TimingProfiler::STimersView::CreateSortings

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimersView.cpp, строка 2326 · function

```
void UE::Insights::TimingProfiler::STimersView::CreateSortings()
```

AST · строки 2326–2344

```
2328 Вызывает AvailableSorters.Reset()
2329 Записывает в CurrentSorter значение nullptr
2331 Перебор — for (const TSharedRef<FTableColumn>& ColumnRef : Table->GetColumns())
2333   Если (ColumnRef->CanBeSorted())
2335     Объявляет — TSharedPtr<ITableCellValueSorter> SorterPtr = ColumnRef->GetValueSorter();
2336     Если (ensure(SorterPtr.IsValid()))
2338       Вызывает AvailableSorters.Add(SorterPtr)
2343 Вызывает UpdateCurrentSortingByColumn()
```

<a id="sym-980473"></a>

## UE::Insights::TimingProfiler::STimersView::UpdateCurrentSortingByColumn

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimersView.cpp, строка 2348 · function

```
void UE::Insights::TimingProfiler::STimersView::UpdateCurrentSortingByColumn()
```

AST · строки 2348–2352

```
2350 Объявляет — TSharedPtr<FTableColumn> ColumnPtr = Table->FindColumn(ColumnBeingSorted);
2351 Записывает в CurrentSorter значение ColumnPtr.IsValid() ? ColumnPtr->GetValueSorter() : nullptr
```

<a id="sym-980474"></a>

## UE::Insights::TimingProfiler::STimersView::SortTreeNodes

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimersView.cpp, строка 2356 · function

```
void UE::Insights::TimingProfiler::STimersView::SortTreeNodes()
```

AST · строки 2356–2378

```
2358 Объявляет — FStopwatch Stopwatch;
2359 Вызывает Stopwatch.Start()
2361 Если (CurrentSorter.IsValid())
2363   Перебор — for (FTimerNodePtr& Root : GroupNodes)
2365     Вызывает SortTreeNodesRec(*Root, *CurrentSorter)
2369 Вызывает Stopwatch.Stop()
2370 Объявляет — const double TotalTime = Stopwatch.GetAccumulatedTime();
2371 Если (TotalTime > 0.1)
2373   Вызывает UE_LOGF(LogTimingProfiler, Log, "[Timers] Tree view sorted (%ls, %c) in %.3fs (%d timers)", CurrentSorter.IsValid() ? *CurrentSorter->GetShortName().ToString() : TEXT("N/A"), (ColumnSortMode == EColumnSortMode::Type::Descending) ? TEXT('D') : TEXT('A'), TotalTime, TimerNodes.Num())
```

<a id="sym-980475"></a>

## UE::Insights::TimingProfiler::STimersView::SortTreeNodesRec

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimersView.cpp, строка 2382 · function

```
void UE::Insights::TimingProfiler::STimersView::SortTreeNodesRec(FTimerNode & Node,const ITableCellValueSorter & Sorter)
```

AST · строки 2382–2397

```
2384 Объявляет — ESortMode SortMode = (ColumnSortMode == EColumnSortMode::Type::Descending) ? ESortMode::Descending : ESortMode::Ascending;
2385 Вызывает Node.SortChildren(Sorter, SortMode)
2387 Ветка препроцессора — #if 0 // Current groupings creates only one level.
2388   Перебор — for (FBaseTreeNodePtr ChildPtr : Node.GetChildren())
2390     Если (ChildPtr->GetChildrenCount() > 0)
2392       Вызывает check(ChildPtr->Is<FTimerNode>())
2393       Вызывает SortTreeNodesRec(*StaticCastSharedPtr<FTimerNode>(ChildPtr), Sorter)
```

<a id="sym-980476"></a>

## UE::Insights::TimingProfiler::STimersView::GetSortModeForColumn

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimersView.cpp, строка 2401 · function

```
EColumnSortMode::Type UE::Insights::TimingProfiler::STimersView::GetSortModeForColumn(const FName ColumnId) const
```

AST · строки 2401–2409

```
2403 Если (ColumnBeingSorted != ColumnId)
2405   Возвращает EColumnSortMode::None
2408 Возвращает ColumnSortMode
```

<a id="sym-980477"></a>

## UE::Insights::TimingProfiler::STimersView::SetSortModeForColumn

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimersView.cpp, строка 2413 · function

```
void UE::Insights::TimingProfiler::STimersView::SetSortModeForColumn(const FName & ColumnId,const EColumnSortMode::Type SortMode)
```

AST · строки 2413–2421

```
2415 Записывает в ColumnBeingSorted значение ColumnId
2416 Записывает в ColumnSortMode значение SortMode
2417 Вызывает UpdateCurrentSortingByColumn()
2419 Вызывает SortTreeNodes()
2420 Вызывает ApplyFiltering()
```

<a id="sym-980478"></a>

## UE::Insights::TimingProfiler::STimersView::OnSortModeChanged

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimersView.cpp, строка 2425 · function

```
void UE::Insights::TimingProfiler::STimersView::OnSortModeChanged(const EColumnSortPriority::Type SortPriority,const FName & ColumnId,const EColumnSortMode::Type SortMode)
```

AST · строки 2425–2429

```
2427 Вызывает SetSortModeForColumn(ColumnId, SortMode)
2428 Вызывает TreeView_Refresh()
```

<a id="sym-980479"></a>

## UE::Insights::TimingProfiler::STimersView::HeaderMenu_SortMode_IsChecked

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimersView.cpp, строка 2435 · function

```
bool UE::Insights::TimingProfiler::STimersView::HeaderMenu_SortMode_IsChecked(const FName ColumnId,const EColumnSortMode::Type InSortMode)
```

AST · строки 2435–2438

```
2437 Возвращает ColumnBeingSorted == ColumnId && ColumnSortMode == InSortMode
```

<a id="sym-980480"></a>

## UE::Insights::TimingProfiler::STimersView::HeaderMenu_SortMode_CanExecute

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimersView.cpp, строка 2442 · function

```
bool UE::Insights::TimingProfiler::STimersView::HeaderMenu_SortMode_CanExecute(const FName ColumnId,const EColumnSortMode::Type InSortMode) const
```

AST · строки 2442–2446

```
2444 Объявляет — const FTableColumn& Column = *Table->FindColumnChecked(ColumnId);
2445 Возвращает Column.CanBeSorted()
```

<a id="sym-980481"></a>

## UE::Insights::TimingProfiler::STimersView::HeaderMenu_SortMode_Execute

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimersView.cpp, строка 2450 · function

```
void UE::Insights::TimingProfiler::STimersView::HeaderMenu_SortMode_Execute(const FName ColumnId,const EColumnSortMode::Type InSortMode)
```

AST · строки 2450–2454

```
2452 Вызывает SetSortModeForColumn(ColumnId, InSortMode)
2453 Вызывает TreeView_Refresh()
```

<a id="sym-980482"></a>

## UE::Insights::TimingProfiler::STimersView::ContextMenu_SortMode_IsChecked

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimersView.cpp, строка 2460 · function

```
bool UE::Insights::TimingProfiler::STimersView::ContextMenu_SortMode_IsChecked(const EColumnSortMode::Type InSortMode)
```

Результат определяет оператор == для левого операнда ColumnSortMode и правого операнда InSortMode.

AST · строки 2460–2463

```
2462 Возвращает ColumnSortMode == InSortMode
```

<a id="sym-980483"></a>

## UE::Insights::TimingProfiler::STimersView::ContextMenu_SortMode_CanExecute

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimersView.cpp, строка 2467 · function

```
bool UE::Insights::TimingProfiler::STimersView::ContextMenu_SortMode_CanExecute(const EColumnSortMode::Type InSortMode) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 2467–2470

```
2469 Возвращает true
```

<a id="sym-980484"></a>

## UE::Insights::TimingProfiler::STimersView::ContextMenu_SortMode_Execute

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimersView.cpp, строка 2474 · function

```
void UE::Insights::TimingProfiler::STimersView::ContextMenu_SortMode_Execute(const EColumnSortMode::Type InSortMode)
```

AST · строки 2474–2478

```
2476 Вызывает SetSortModeForColumn(ColumnBeingSorted, InSortMode)
2477 Вызывает TreeView_Refresh()
```

<a id="sym-980485"></a>

## UE::Insights::TimingProfiler::STimersView::ContextMenu_SortByColumn_IsChecked

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimersView.cpp, строка 2484 · function

```
bool UE::Insights::TimingProfiler::STimersView::ContextMenu_SortByColumn_IsChecked(const FName ColumnId)
```

Результат определяет оператор == для левого операнда ColumnId и правого операнда ColumnBeingSorted.

AST · строки 2484–2487

```
2486 Возвращает ColumnId == ColumnBeingSorted
```

<a id="sym-980486"></a>

## UE::Insights::TimingProfiler::STimersView::ContextMenu_SortByColumn_CanExecute

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimersView.cpp, строка 2491 · function

```
bool UE::Insights::TimingProfiler::STimersView::ContextMenu_SortByColumn_CanExecute(const FName ColumnId) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 2491–2494

```
2493 Возвращает true
```

<a id="sym-980487"></a>

## UE::Insights::TimingProfiler::STimersView::ContextMenu_SortByColumn_Execute

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimersView.cpp, строка 2498 · function

```
void UE::Insights::TimingProfiler::STimersView::ContextMenu_SortByColumn_Execute(const FName ColumnId)
```

AST · строки 2498–2502

```
2500 Вызывает SetSortModeForColumn(ColumnId, EColumnSortMode::Descending)
2501 Вызывает TreeView_Refresh()
```

<a id="sym-980488"></a>

## UE::Insights::TimingProfiler::STimersView::CanShowColumn

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimersView.cpp, строка 2508 · function

```
bool UE::Insights::TimingProfiler::STimersView::CanShowColumn(const FName ColumnId) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 2508–2511

```
2510 Возвращает true
```

<a id="sym-980489"></a>

## UE::Insights::TimingProfiler::STimersView::ShowColumn

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimersView.cpp, строка 2515 · function

```
void UE::Insights::TimingProfiler::STimersView::ShowColumn(const FName ColumnId)
```

AST · строки 2515–2564

```
2517 Объявляет — FTableColumn& Column = *Table->FindColumnChecked(ColumnId);
2518 Вызывает Column.Show()
2520 Объявляет — SHeaderRow::FColumn::FArguments ColumnArgs;
2521 Операция — ColumnArgs .ColumnId(Column.GetId()) .DefaultLabel(Column.GetShortName()) .ToolTip(STimersViewTooltip::GetColumnTooltip(Column)) .HAlignHeader(Column.GetHorizontalAlignment()) .VAlignHeader(VAlign_Center) .HAlignCell(HAlign_Fill) .VAlignCell(VAlign_Fill) .InitialSortMode(Column.GetInitialSortMode()) .SortMode(this, &STimersView::GetSortModeForColumn, Column.GetId()) .OnSort(this, &STimersView::OnSortModeChanged) .FillWidth(Column.GetInitialWidth()) //.FixedWidth(Column.IsFixedWidth() ? Column.GetInitialWidth() : TOptional<float>()) .HeaderContent() [ SNew(SBox) .HeightOverride(24.0f) .Padding(FMargin(0.0f)) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(this, &STimersView::GetColumnHeaderText, Column.GetId()) ] ] .MenuContent() [ TreeViewHeaderRow_GenerateColumnMenu(Column) ]
2550 Объявляет — int32 ColumnIndex = 0;
2551 Объявляет — const int32 NewColumnPosition = Table->GetColumnPositionIndex(ColumnId);
2552 Объявляет — const int32 NumColumns = TreeViewHeaderRow->GetColumns().Num();
2553 Цикл — for (; ColumnIndex < NumColumns; ColumnIndex++)
2555   Объявляет — const SHeaderRow::FColumn& CurrentColumn = TreeViewHeaderRow->GetColumns()[ColumnIndex];
2556   Объявляет — const int32 CurrentColumnPosition = Table->GetColumnPositionIndex(CurrentColumn.ColumnId);
2557   Если (NewColumnPosition < CurrentColumnPosition)
2559     Выходит из ближайшего цикла или switch — break;
2563 Вызывает TreeViewHeaderRow->InsertColumn(ColumnArgs, ColumnIndex)
```

<a id="sym-980490"></a>

## UE::Insights::TimingProfiler::STimersView::CanHideColumn

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimersView.cpp, строка 2570 · function

```
bool UE::Insights::TimingProfiler::STimersView::CanHideColumn(const FName ColumnId) const
```

AST · строки 2570–2574

```
2572 Объявляет — const FTableColumn& Column = *Table->FindColumnChecked(ColumnId);
2573 Возвращает Column.CanBeHidden()
```

<a id="sym-980491"></a>

## UE::Insights::TimingProfiler::STimersView::HideColumn

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimersView.cpp, строка 2578 · function

```
void UE::Insights::TimingProfiler::STimersView::HideColumn(const FName ColumnId)
```

AST · строки 2578–2584

```
2580 Объявляет — FTableColumn& Column = *Table->FindColumnChecked(ColumnId);
2581 Вызывает Column.Hide()
2583 Вызывает TreeViewHeaderRow->RemoveColumn(ColumnId)
```

<a id="sym-980492"></a>

## UE::Insights::TimingProfiler::STimersView::IsColumnVisible

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimersView.cpp, строка 2590 · function

```
bool UE::Insights::TimingProfiler::STimersView::IsColumnVisible(const FName ColumnId) const
```

AST · строки 2590–2594

```
2592 Объявляет — const FTableColumn& Column = *Table->FindColumnChecked(ColumnId);
2593 Возвращает Column.IsVisible()
```

<a id="sym-980493"></a>

## UE::Insights::TimingProfiler::STimersView::CanToggleColumnVisibility

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimersView.cpp, строка 2598 · function

```
bool UE::Insights::TimingProfiler::STimersView::CanToggleColumnVisibility(const FName ColumnId) const
```

AST · строки 2598–2602

```
2600 Объявляет — const FTableColumn& Column = *Table->FindColumnChecked(ColumnId);
2601 Возвращает !Column.IsVisible() || Column.CanBeHidden()
```

<a id="sym-980494"></a>

## UE::Insights::TimingProfiler::STimersView::ToggleColumnVisibility

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimersView.cpp, строка 2606 · function

```
void UE::Insights::TimingProfiler::STimersView::ToggleColumnVisibility(const FName ColumnId)
```

AST · строки 2606–2617

```
2608 Объявляет — const FTableColumn& Column = *Table->FindColumnChecked(ColumnId);
2609 Если (Column.IsVisible())
2611   Вызывает HideColumn(ColumnId)
2613 Иначе
2615   Вызывает ShowColumn(ColumnId)
```

<a id="sym-980495"></a>

## UE::Insights::TimingProfiler::STimersView::ContextMenu_ShowAllColumns_CanExecute

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimersView.cpp, строка 2623 · function

```
bool UE::Insights::TimingProfiler::STimersView::ContextMenu_ShowAllColumns_CanExecute() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 2623–2626

```
2625 Возвращает true
```

<a id="sym-980496"></a>

## UE::Insights::TimingProfiler::STimersView::ContextMenu_ShowAllColumns_Execute

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimersView.cpp, строка 2630 · function

```
void UE::Insights::TimingProfiler::STimersView::ContextMenu_ShowAllColumns_Execute()
```

AST · строки 2630–2645

```
2632 Записывает в ColumnBeingSorted значение GetDefaultColumnBeingSorted()
2633 Записывает в ColumnSortMode значение GetDefaultColumnSortMode()
2634 Вызывает UpdateCurrentSortingByColumn()
2636 Перебор — for (const TSharedRef<FTableColumn>& ColumnRef : Table->GetColumns())
2638   Объявляет — const FTableColumn& Column = *ColumnRef;
2640   Если (!Column.IsVisible())
2642     Вызывает ShowColumn(Column.GetId())
```

<a id="sym-980497"></a>

## UE::Insights::TimingProfiler::STimersView::ContextMenu_ShowMinMaxMedColumns_CanExecute

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimersView.cpp, строка 2651 · function

```
bool UE::Insights::TimingProfiler::STimersView::ContextMenu_ShowMinMaxMedColumns_CanExecute() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 2651–2654

```
2653 Возвращает true
```

<a id="sym-980498"></a>

## UE::Insights::TimingProfiler::STimersView::ContextMenu_ShowMinMaxMedColumns_Execute

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimersView.cpp, строка 2658 · function

```
void UE::Insights::TimingProfiler::STimersView::ContextMenu_ShowMinMaxMedColumns_Execute()
```

AST · строки 2658–2697

```
2660 Объявляет — TSet<FName> Preset = { FTimersViewColumns::NameColumnID, //FTimersViewColumns::MetaGroupNameColumnID, //FTimersViewColumns::TypeColumnID, FTimersViewColumns::InstanceCountColumnID, FTimersViewColumns::TotalInclusiveTimeColumnID, FTimersViewColumns::MaxInclusiveTimeColumnID, FTimersViewColumns::MedianInclusiveTimeColumnID, FTimersViewColumns::MinInclusiveTimeColumnID, FTimersViewColumns::TotalExclusiveTimeColumnID, FTimersViewColumns::MaxExclusiveTimeColumnID, FTimersViewColumns::MedianExclusiveTimeColumnID, FTimersViewColumns::MinExclusiveTimeColumnID, };
2678 Записывает в ColumnBeingSorted значение FTimersViewColumns::TotalInclusiveTimeColumnID
2679 Записывает в ColumnSortMode значение EColumnSortMode::Descending
2680 Вызывает UpdateCurrentSortingByColumn()
2682 Перебор — for (const TSharedRef<FTableColumn>& ColumnRef : Table->GetColumns())
2684   Объявляет — const FTableColumn& Column = *ColumnRef;
2686   Объявляет — const bool bShouldBeVisible = Preset.Contains(Column.GetId());
2688   Если (bShouldBeVisible && !Column.IsVisible())
2690     Вызывает ShowColumn(Column.GetId())
2692   Иначе
2692     Если (!bShouldBeVisible && Column.IsVisible())
2694       Вызывает HideColumn(Column.GetId())
```

<a id="sym-980499"></a>

## UE::Insights::TimingProfiler::STimersView::ContextMenu_ResetColumns_CanExecute

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimersView.cpp, строка 2703 · function

```
bool UE::Insights::TimingProfiler::STimersView::ContextMenu_ResetColumns_CanExecute() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 2703–2706

```
2705 Возвращает true
```

<a id="sym-980500"></a>

## UE::Insights::TimingProfiler::STimersView::ContextMenu_ResetColumns_Execute

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimersView.cpp, строка 2710 · function

```
void UE::Insights::TimingProfiler::STimersView::ContextMenu_ResetColumns_Execute()
```

AST · строки 2710–2729

```
2712 Записывает в ColumnBeingSorted значение GetDefaultColumnBeingSorted()
2713 Записывает в ColumnSortMode значение GetDefaultColumnSortMode()
2714 Вызывает UpdateCurrentSortingByColumn()
2716 Перебор — for (const TSharedRef<FTableColumn>& ColumnRef : Table->GetColumns())
2718   Объявляет — const FTableColumn& Column = *ColumnRef;
2720   Если (Column.ShouldBeVisible() && !Column.IsVisible())
2722     Вызывает ShowColumn(Column.GetId())
2724   Иначе
2724     Если (!Column.ShouldBeVisible() && Column.IsVisible())
2726       Вызывает HideColumn(Column.GetId())
```

<a id="sym-980501"></a>

## UE::Insights::TimingProfiler::STimersView::Reset

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimersView.cpp, строка 2733 · function

```
void UE::Insights::TimingProfiler::STimersView::Reset()
```

AST · строки 2733–2739

```
2735 Вызывает Aggregator->Cancel()
2736 Вызывает Aggregator->SetTimeInterval(0.0, 0.0)
2738 Вызывает RebuildTree(true)
```

<a id="sym-980502"></a>

## UE::Insights::TimingProfiler::STimersView::Tick

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimersView.cpp, строка 2743 · function

```
void UE::Insights::TimingProfiler::STimersView::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 2743–2799

```
2746 Объявляет — static uint64 NextTimestamp = 0;
2747 Объявляет — const uint64 Time = FPlatformTime::Cycles64();
2748 Если (Time > NextTimestamp)
2750   Вызывает RebuildTree(false)
2755   Объявляет — const double WaitTimeSec = 0.1 + TimerNodes.Num() / 20000.0;
2756   Объявляет — const uint64 WaitTime = static_cast<uint64>(WaitTimeSec / FPlatformTime::GetSecondsPerCycle64());
2757   Записывает в NextTimestamp значение Time + WaitTime
2760 Вызывает Aggregator->Tick(Session, InCurrentTime, InDeltaTime, [this]() { FinishAggregation(); })
2762 Если (Session.IsValid())
2764   Объявляет — const TraceServices::ITimingProfilerProvider* TimingProfilerProvider = TraceServices::ReadTimingProfilerProvider(*Session.Get());
2765   Если (TimingProfilerProvider)
2767     Объявляет — TraceServices::FAnalysisSessionReadScope SessionReadScope(*Session.Get());
2769     Записывает в bTimerTypeIsEnabled[static_cast<int>(ETimerNodeType::GpuScope)] значение TimingProfilerProvider->HasGpuTiming()
2770     Записывает в bTimerTypeIsEnabled[static_cast<int>(ETimerNodeType::VerseSampling)] значение TimingProfilerProvider->HasVerseTiming()
2771     Записывает в bTimerTypeIsEnabled[static_cast<int>(ETimerNodeType::CpuScope)] значение TimingProfilerProvider->HasCpuTiming()
2773   Иначе
2775     Записывает в bTimerTypeIsEnabled[static_cast<int>(ETimerNodeType::GpuScope)] значение false
2776     Записывает в bTimerTypeIsEnabled[static_cast<int>(ETimerNodeType::VerseSampling)] значение false
2777     Записывает в bTimerTypeIsEnabled[static_cast<int>(ETimerNodeType::CpuScope)] значение false
2780   Объявляет — const TraceServices::IStackSamplesProvider* StackSamplesProvider = TraceServices::ReadStackSamplesProvider(*Session.Get());
2781   Если (StackSamplesProvider)
2783     Объявляет — TraceServices::FProviderReadScopeLock _(*StackSamplesProvider);
2785     Записывает в bTimerTypeIsEnabled[static_cast<int>(ETimerNodeType::CpuSampling)] значение (StackSamplesProvider->GetTimelineCount() > 0)
2787   Иначе
2789     Записывает в bTimerTypeIsEnabled[static_cast<int>(ETimerNodeType::CpuSampling)] значение false
2792 Иначе
2794   Записывает в bTimerTypeIsEnabled[static_cast<int>(ETimerNodeType::GpuScope)] значение false
2795   Записывает в bTimerTypeIsEnabled[static_cast<int>(ETimerNodeType::VerseSampling)] значение false
2796   Записывает в bTimerTypeIsEnabled[static_cast<int>(ETimerNodeType::CpuScope)] значение false
2797   Записывает в bTimerTypeIsEnabled[static_cast<int>(ETimerNodeType::CpuSampling)] значение false
```

<a id="sym-980503"></a>

## UE::Insights::TimingProfiler::STimersView::Tick::__anonb8b844f60f02

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimersView.cpp, строка 2760 · function

```
UE::Insights::TimingProfiler::STimersView::Tick::__anonb8b844f60f02()
```

Лямбда AST · строки 2760–2760

```
2760 Захват лямбды — [this]
2760 Вызывает FinishAggregation()
```

<a id="sym-980504"></a>

## UE::Insights::TimingProfiler::STimersView::RebuildTree

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimersView.cpp, строка 2803 · function

```
void UE::Insights::TimingProfiler::STimersView::RebuildTree(bool bResync)
```

AST · строки 2803–2934

```
2805 Объявляет — FStopwatch Stopwatch;
2806 Вызывает Stopwatch.Start()
2808 Объявляет — FStopwatch SyncStopwatch;
2809 Вызывает SyncStopwatch.Start()
2811 Если (bResync)
2813   Вызывает TimerNodes.Empty()
2816 Объявляет — uint32 AddedNodeCount = 0;
2818 Если (Session.IsValid())
2820   Объявляет — const TraceServices::ITimingProfilerProvider* TimingProfilerProvider = TraceServices::ReadTimingProfilerProvider(*Session.Get());
2821   Если (TimingProfilerProvider)
2823     Объявляет — TraceServices::FAnalysisSessionReadScope SessionReadScope(*Session.Get());
2825     Объявляет — const TraceServices::ITimingProfilerTimerReader& TimerReader = TimingProfilerProvider->GetTimerReader();
2827     Объявляет — const uint32 PreviousNodeCount = TimerNodes.Num();
2828     Объявляет — const uint32 TimerCount = TimerReader.GetTimerCount();
2829     Если (TimerCount != PreviousNodeCount)
2831       Вызывает check(TimerCount > PreviousNodeCount)
2833       Вызывает TimerNodes.Reserve(TimerCount)
2835       Объявляет — TSharedPtr<SFrameTrack> FrameTrack = GetFrameTrack();
2836       Объявляет — TSharedPtr<FTimingGraphTrack> GraphTrack = GetTimingViewMainGraphTrack();
2839       Цикл — for (uint32 TimerIndex = PreviousNodeCount; TimerIndex < TimerCount; ++TimerIndex)
2841         Объявляет — const TraceServices::FTimingProfilerTimer* TimerPtr = TimerReader.GetTimer(TimerIndex);
2842         Вызывает check(TimerPtr != nullptr)
2843         Объявляет — const TraceServices::FTimingProfilerTimer& Timer = *TimerPtr;
2845         Вызывает ensure(Timer.Id == TimerIndex)
2847         Объявляет — const ETimerNodeType Type = Timer.Type == TraceServices::ETimingProfilerTimerType::GpuScope ? ETimerNodeType::GpuScope : Timer.Type == TraceServices::ETimingProfilerTimerType::VerseSampling ? ETimerNodeType::VerseSampling : Timer.Type == TraceServices::ETimingProfilerTimerType::CpuScope ? ETimerNodeType::CpuScope : Timer.Type == TraceServices::ETimingProfilerTimerType::CpuSampling ? ETimerNodeType::CpuSampling : ETimerNodeType::InvalidOrMax;
2854         Объявляет — FTimerNodePtr TimerNodePtr;
2855         Объявляет — TStringBuilder<1024> StringBuilder;
2856         Если (FInsightsManager::Get()->GetSettings().GetShowFormatInTimerNames())
2858           Вызывает TimingProfilerProvider->MakeTimerDisplayName(Timer, StringBuilder)
2860         Иначе
2862           Вызывает StringBuilder.Append(Timer.Name)
2865         Записывает в TimerNodePtr значение MakeShared<FTimerNode>(Timer.Id, *StringBuilder, Type, false)
2867         Объявляет — const bool bIsTimerAddedToGraphs = (FrameTrack.IsValid() && FrameTrack->HasAnySeriesForTimer(Timer.Id)) || (GraphTrack.IsValid() && GraphTrack->HasAnySeriesForTimer(Timer.Id));
2870         Вызывает TimerNodePtr->SetAddedToGraphsFlag(bIsTimerAddedToGraphs)
2872         Объявляет — FLinearColor ColorOverride;
2873         Объявляет — TSharedPtr<STimingProfilerWindow> ProfilerWindow = GetProfilerWindow();
2874         Если (ProfilerWindow.IsValid() && ProfilerWindow->GetTimerColor(Timer.Id, ColorOverride))
2876           Вызывает TimerNodePtr->SetColor(ColorOverride)
2879         Вызывает TimerNodes.Add(TimerNodePtr)
2880         Операция — ++AddedNodeCount
2882       Вызывает ensure(TimerNodes.Num() == TimerCount)
2887 Вызывает SyncStopwatch.Stop()
2889 Если (bResync || AddedNodeCount > 0)
2892   Если (TimerNodes.Num() > 10000)
2894     Записывает в ColumnBeingSorted значение NAME_None
2895     Записывает в ColumnSortMode значение GetDefaultColumnSortMode()
2896     Вызывает UpdateCurrentSortingByColumn()
2899   Вызывает UpdateTree()
2900   Вызывает Aggregator->Cancel()
2901   Вызывает Aggregator->Start()
2904   Объявляет — TArray<FTimerNodePtr> SelectedItems;
2905   Вызывает TreeView->GetSelectedItems(SelectedItems)
2907   Вызывает TreeView->RebuildList()
2910   Если (SelectedItems.Num() > 0)
2912     Вызывает TreeView->ClearSelection()
2913     Перебор — for (FTimerNodePtr& NodePtr : SelectedItems)
2915       Записывает в NodePtr значение GetTimerNode(NodePtr->GetTimerId())
2917     Вызывает SelectedItems.RemoveAll([](const FTimerNodePtr& NodePtr) { return !NodePtr.IsValid(); })
2918     Если (SelectedItems.Num() > 0)
2920       Вызывает TreeView->SetItemSelection(SelectedItems, true)
2921       Вызывает TreeView->RequestScrollIntoView(SelectedItems.Last())
2926 Вызывает Stopwatch.Stop()
2927 Объявляет — const double TotalTime = Stopwatch.GetAccumulatedTime();
2928 Если (TotalTime > 0.01)
2930   Объявляет — const double SyncTime = SyncStopwatch.GetAccumulatedTime();
2931   Вызывает UE_LOGF(LogTimingProfiler, Log, "[Timers] Tree view rebuilt in %.4fs (sync: %.4fs + update: %.4fs) --> %d timers (%d added)", TotalTime, SyncTime, TotalTime - SyncTime, TimerNodes.Num(), AddedNodeCount)
```

<a id="sym-980505"></a>

## UE::Insights::TimingProfiler::STimersView::RebuildTree::__anonb8b844f61002

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimersView.cpp, строка 2917 · function

```
UE::Insights::TimingProfiler::STimersView::RebuildTree::__anonb8b844f61002(const FTimerNodePtr& NodePtr)
```

Лямбда AST · строки 2917–2917

```
2917 Захват лямбды — []
2917 Возвращает !NodePtr.IsValid()
```

<a id="sym-980506"></a>

## UE::Insights::TimingProfiler::STimersView::ResetStats

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimersView.cpp, строка 2938 · function

```
void UE::Insights::TimingProfiler::STimersView::ResetStats()
```

AST · строки 2938–2942

```
2940 Вызывает Aggregator->Cancel()
2941 Вызывает Aggregator->SetTimeInterval(0.0, 0.0)
```

<a id="sym-980507"></a>

## UE::Insights::TimingProfiler::STimersView::UpdateStats

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimersView.cpp, строка 2946 · function

```
void UE::Insights::TimingProfiler::STimersView::UpdateStats(double StartTime,double EndTime)
```

AST · строки 2946–2955

```
2948 Если (Aggregator->GetIntervalStartTime() != StartTime || Aggregator->GetIntervalEndTime() != EndTime)
2951   Вызывает Aggregator->Cancel()
2952   Вызывает Aggregator->SetTimeInterval(StartTime, EndTime)
2953   Вызывает Aggregator->Start()
```

<a id="sym-980508"></a>

## UE::Insights::TimingProfiler::STimersView::FinishAggregation

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimersView.cpp, строка 2959 · function

```
void UE::Insights::TimingProfiler::STimersView::FinishAggregation()
```

AST · строки 2959–2988

```
2961 Перебор — for (const FTimerNodePtr& NodePtr : TimerNodes)
2963   Вызывает NodePtr->ResetAggregatedStats()
2966 Вызывает ApplyAggregation(Aggregator->GetResultTable())
2967 Вызывает Aggregator->ResetResults()
2970 Перебор — for (const FTimerNodePtr& NodePtr : TimerNodes)
2972   Объявляет — TSharedPtr<ITableRow> TableRowPtr = TreeView->WidgetFromItem(NodePtr);
2973   Если (TableRowPtr.IsValid())
2975     Объявляет — TSharedPtr<STimerTableRow> RowPtr = StaticCastSharedPtr<STimerTableRow, ITableRow>(TableRowPtr);
2976     Вызывает RowPtr->InvalidateContent()
2980 Вызывает UpdateTree()
2983 Объявляет — TArray<FTimerNodePtr> SelectedNodes = TreeView->GetSelectedItems();
2984 Если (SelectedNodes.Num() > 0)
2986   Вызывает TreeView->RequestScrollIntoView(SelectedNodes.Last())
```

<a id="sym-980509"></a>

## UE::Insights::TimingProfiler::STimersView::ApplyAggregation

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimersView.cpp, строка 2992 · function

```
void UE::Insights::TimingProfiler::STimersView::ApplyAggregation(TraceServices::ITable<TraceServices::FTimingProfilerAggregatedStats> * AggregatedStatsTable)
```

AST · строки 2992–3008

```
2994 Если (AggregatedStatsTable)
2996   Объявляет — TUniquePtr<TraceServices::ITableReader<TraceServices::FTimingProfilerAggregatedStats>> TableReader(AggregatedStatsTable->CreateReader());
2997   Цикл с условием — while (TableReader->IsValid())
2999     Объявляет — const TraceServices::FTimingProfilerAggregatedStats* Row = TableReader->GetCurrentRow();
3000     Объявляет — FTimerNodePtr TimerNodePtr = GetTimerNode(Row->Timer->Id);
3001     Если (TimerNodePtr)
3003       Вызывает TimerNodePtr->SetAggregatedStats(*Row)
3005     Вызывает TableReader->NextRow()
```

<a id="sym-980510"></a>

## UE::Insights::TimingProfiler::STimersView::GetTimerNode

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimersView.cpp, строка 3012 · function

```
FTimerNodePtr UE::Insights::TimingProfiler::STimersView::GetTimerNode(uint32 TimerId) const
```

AST · строки 3012–3015

```
3014 Возвращает (TimerId < (uint32)TimerNodes.Num()) ? TimerNodes[TimerId] : nullptr
```

<a id="sym-980511"></a>

## UE::Insights::TimingProfiler::STimersView::SelectTimerNode

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimersView.cpp, строка 3019 · function

```
void UE::Insights::TimingProfiler::STimersView::SelectTimerNode(uint32 TimerId)
```

AST · строки 3019–3034

```
3021 Объявляет — FTimerNodePtr NodePtr = GetTimerNode(TimerId);
3022 Если (NodePtr)
3024   Объявляет — FBaseTreeNodePtr ParentNodePtr = NodePtr->GetParent();
3025   Цикл с условием — while (ParentNodePtr.IsValid())
3027     Вызывает check(ParentNodePtr->Is<FTimerNode>())
3028     Вызывает TreeView->SetItemExpansion(StaticCastSharedPtr<FTimerNode>(ParentNodePtr), true)
3029     Записывает в ParentNodePtr значение ParentNodePtr->GetParent()
3031   Вызывает TreeView->SetSelection(NodePtr)
3032   Вызывает TreeView->RequestScrollIntoView(NodePtr)
```

<a id="sym-980512"></a>

## UE::Insights::TimingProfiler::STimersView::ToggleTimingViewEventFilter

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimersView.cpp, строка 3038 · function

```
void UE::Insights::TimingProfiler::STimersView::ToggleTimingViewEventFilter(FTimerNodePtr TimerNode) const
```

AST · строки 3038–3046

```
3040 Объявляет — TSharedPtr<STimingView> TimingView = GetTimingView();
3041 Если (TimingView.IsValid())
3043   Объявляет — const uint64 EventType = static_cast<uint64>(TimerNode->GetTimerId());
3044   Вызывает TimingView->ToggleEventFilterByEventType(EventType)
```

<a id="sym-980513"></a>

## UE::Insights::TimingProfiler::STimersView::GetTimingViewMainGraphTrack

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimersView.cpp, строка 3050 · function

```
TSharedPtr<FTimingGraphTrack> UE::Insights::TimingProfiler::STimersView::GetTimingViewMainGraphTrack() const
```

AST · строки 3050–3054

```
3052 Объявляет — TSharedPtr<STimingView> TimingView = GetTimingView();
3053 Возвращает TimingView.IsValid() ? TimingView->GetMainTimingGraphTrack() : nullptr
```

<a id="sym-980514"></a>

## UE::Insights::TimingProfiler::STimersView::GetFrameTrack

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimersView.cpp, строка 3058 · function

```
TSharedPtr<SFrameTrack> UE::Insights::TimingProfiler::STimersView::GetFrameTrack() const
```

AST · строки 3058–3062

```
3060 Объявляет — TSharedPtr<STimingProfilerWindow> Wnd = GetProfilerWindow();
3061 Возвращает Wnd.IsValid() ? Wnd->GetFrameView() : nullptr
```

<a id="sym-980515"></a>

## UE::Insights::TimingProfiler::STimersView::ToggleTimingViewMainGraphEventSeries

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimersView.cpp, строка 3066 · function

```
void UE::Insights::TimingProfiler::STimersView::ToggleTimingViewMainGraphEventSeries(FTimerNodePtr TimerNode) const
```

AST · строки 3066–3082

```
3068 Выбор ветви — switch (AggregationMode)
3070   Ветка ETimerAggregationMode::Instance
3071     Вызывает ToggleTimingViewMainGraphEventInstanceSeries(TimerNode)
3072     Выходит из ближайшего цикла или switch — break;
3073   Ветка ETimerAggregationMode::GameFrame
3074     Вызывает ToggleTimingViewMainGraphEventFrameStatsSeries(TimerNode, ETraceFrameType::TraceFrameType_Game)
3075     Выходит из ближайшего цикла или switch — break;
3076   Ветка ETimerAggregationMode::RenderingFrame
3077     Вызывает ToggleTimingViewMainGraphEventFrameStatsSeries(TimerNode, ETraceFrameType::TraceFrameType_Rendering)
3078     Выходит из ближайшего цикла или switch — break;
3079   Ветка default
3080     Вызывает ensure(0)
```

<a id="sym-980516"></a>

## UE::Insights::TimingProfiler::STimersView::ToggleGraphInstanceSeries

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimersView.cpp, строка 3086 · function

```
void UE::Insights::TimingProfiler::STimersView::ToggleGraphInstanceSeries(TSharedRef<FTimingGraphTrack> GraphTrack,FTimerNodeRef NodePtr) const
```

AST · строки 3086–3109

```
3088 Объявляет — const uint32 TimerId = NodePtr->GetTimerId();
3090 Объявляет — TSharedPtr<FTimingGraphSeries> Series = GraphTrack->GetTimerSeries(TimerId);
3091 Если (Series.IsValid())
3093   Вызывает GraphTrack->RemoveTimerSeries(TimerId)
3094   Вызывает GraphTrack->SetDirtyFlag()
3096 Иначе
3098   Вызывает GraphTrack->Show()
3099   Записывает в Series значение GraphTrack->AddTimerSeries(TimerId, NodePtr->GetColor())
3100   Вызывает Series->SetName(NodePtr->GetDisplayName())
3101   Вызывает GraphTrack->SetDirtyFlag()
3104 Объявляет — TSharedPtr<STimingProfilerWindow> ProfilerWindow = GetProfilerWindow();
3105 Если (ProfilerWindow.IsValid())
3107   Вызывает ProfilerWindow->OnTimerAddedToGraphsChanged(TimerId)
```

<a id="sym-980517"></a>

## UE::Insights::TimingProfiler::STimersView::IsInstanceSeriesInTimingViewMainGraph

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimersView.cpp, строка 3113 · function

```
bool UE::Insights::TimingProfiler::STimersView::IsInstanceSeriesInTimingViewMainGraph(FTimerNodePtr TimerNode) const
```

AST · строки 3113–3126

```
3115 Объявляет — TSharedPtr<FTimingGraphTrack> GraphTrack = GetTimingViewMainGraphTrack();
3117 Если (GraphTrack.IsValid())
3119   Объявляет — const uint32 TimerId = TimerNode->GetTimerId();
3120   Объявляет — TSharedPtr<FTimingGraphSeries> Series = GraphTrack->GetTimerSeries(TimerId);
3122   Возвращает Series.IsValid()
3125 Возвращает false
```

<a id="sym-980518"></a>

## UE::Insights::TimingProfiler::STimersView::ToggleTimingViewMainGraphEventInstanceSeries

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimersView.cpp, строка 3130 · function

```
void UE::Insights::TimingProfiler::STimersView::ToggleTimingViewMainGraphEventInstanceSeries(FTimerNodePtr TimerNode) const
```

AST · строки 3130–3137

```
3132 Объявляет — TSharedPtr<FTimingGraphTrack> GraphTrack = GetTimingViewMainGraphTrack();
3133 Если (GraphTrack.IsValid())
3135   Вызывает ToggleGraphInstanceSeries(GraphTrack.ToSharedRef(), TimerNode.ToSharedRef())
```

<a id="sym-980519"></a>

## UE::Insights::TimingProfiler::STimersView::ToggleGraphFrameStatsSeries

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimersView.cpp, строка 3141 · function

```
void UE::Insights::TimingProfiler::STimersView::ToggleGraphFrameStatsSeries(TSharedRef<FTimingGraphTrack> GraphTrack,FTimerNodeRef NodePtr,ETraceFrameType FrameType) const
```

AST · строки 3141–3167

```
3143 Объявляет — const uint32 TimerId = NodePtr->GetTimerId();
3145 Объявляет — TSharedPtr<FTimingGraphSeries> Series = GraphTrack->GetFrameStatsTimerSeries(TimerId, FrameType);
3146 Если (Series.IsValid())
3148   Вызывает GraphTrack->RemoveFrameStatsTimerSeries(TimerId, FrameType)
3149   Вызывает GraphTrack->SetDirtyFlag()
3151 Иначе
3153   Вызывает GraphTrack->Show()
3154   Записывает в Series значение GraphTrack->AddFrameStatsTimerSeries(TimerId, FrameType, NodePtr->GetColor())
3155   Объявляет — FText SeriesName = FText::Format(LOCTEXT("FrameStatsTimerSeriesName_Fmt", "{0} ({1})"), NodePtr->GetDisplayName(), FFrameTrackDrawHelper::FrameTypeToText(FrameType));
3158   Вызывает Series->SetName(SeriesName)
3159   Вызывает GraphTrack->SetDirtyFlag()
3162 Объявляет — TSharedPtr<STimingProfilerWindow> ProfilerWindow = GetProfilerWindow();
3163 Если (ProfilerWindow.IsValid())
3165   Вызывает ProfilerWindow->OnTimerAddedToGraphsChanged(TimerId)
```

<a id="sym-980520"></a>

## UE::Insights::TimingProfiler::STimersView::IsFrameStatsSeriesInTimingViewMainGraph

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimersView.cpp, строка 3171 · function

```
bool UE::Insights::TimingProfiler::STimersView::IsFrameStatsSeriesInTimingViewMainGraph(FTimerNodePtr TimerNode,ETraceFrameType FrameType) const
```

AST · строки 3171–3187

```
3173 Если (!TimerNode.IsValid())
3175   Возвращает false
3178 Объявляет — TSharedPtr<FTimingGraphTrack> GraphTrack = GetTimingViewMainGraphTrack();
3179 Если (!GraphTrack.IsValid())
3181   Возвращает false
3184 Объявляет — const uint32 TimerId = TimerNode->GetTimerId();
3185 Объявляет — TSharedPtr<FTimingGraphSeries> Series = GraphTrack->GetFrameStatsTimerSeries(TimerId, FrameType);
3186 Возвращает Series.IsValid()
```

<a id="sym-980521"></a>

## UE::Insights::TimingProfiler::STimersView::ToggleTimingViewMainGraphEventFrameStatsSeries

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimersView.cpp, строка 3191 · function

```
void UE::Insights::TimingProfiler::STimersView::ToggleTimingViewMainGraphEventFrameStatsSeries(FTimerNodePtr TimerNode,ETraceFrameType FrameType) const
```

AST · строки 3191–3205

```
3193 Если (!TimerNode.IsValid())
3195   Завершает вызов без значения
3198 Объявляет — TSharedPtr<FTimingGraphTrack> GraphTrack = GetTimingViewMainGraphTrack();
3199 Если (!GraphTrack.IsValid())
3201   Завершает вызов без значения
3204 Вызывает ToggleGraphFrameStatsSeries(GraphTrack.ToSharedRef(), TimerNode.ToSharedRef(), FrameType)
```

<a id="sym-980522"></a>

## UE::Insights::TimingProfiler::STimersView::IsSeriesInFrameTrack

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimersView.cpp, строка 3209 · function

```
bool UE::Insights::TimingProfiler::STimersView::IsSeriesInFrameTrack(FTimerNodePtr TimerNode,ETraceFrameType FrameType) const
```

AST · строки 3209–3223

```
3211 Если (!TimerNode.IsValid())
3213   Возвращает false
3216 Объявляет — TSharedPtr<SFrameTrack> FrameTrack = GetFrameTrack();
3217 Если (!FrameTrack.IsValid())
3219   Возвращает false
3222 Возвращает FrameTrack->HasFrameStatSeries(FrameType, TimerNode->GetTimerId())
```

<a id="sym-980523"></a>

## UE::Insights::TimingProfiler::STimersView::ToggleFrameTrackSeries

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimersView.cpp, строка 3227 · function

```
void UE::Insights::TimingProfiler::STimersView::ToggleFrameTrackSeries(FTimerNodePtr TimerNode,ETraceFrameType FrameType) const
```

AST · строки 3227–3259

```
3229 Если (!TimerNode.IsValid())
3231   Завершает вызов без значения
3234 Объявляет — TSharedPtr<SFrameTrack> FrameTrack = GetFrameTrack();
3235 Если (!FrameTrack.IsValid())
3237   Завершает вызов без значения
3240 Объявляет — const uint32 TimerId = TimerNode->GetTimerId();
3242 Если (FrameTrack->HasFrameStatSeries(FrameType, TimerId))
3244   Вызывает FrameTrack->RemoveTimerFrameStatSeries(FrameType, TimerId)
3246 Иначе
3248   Объявляет — FText SeriesName = FText::Format(LOCTEXT("FrameStatsTimerSeriesName_Fmt", "{0} ({1})"), TimerNode->GetDisplayName(), FFrameTrackDrawHelper::FrameTypeToText(FrameType));
3251   Вызывает FrameTrack->AddTimerFrameStatSeries(FrameType, TimerId, TimerNode->GetColor(), SeriesName)
3254 Объявляет — TSharedPtr<STimingProfilerWindow> ProfilerWindow = GetProfilerWindow();
3255 Если (ProfilerWindow.IsValid())
3257   Вызывает ProfilerWindow->OnTimerAddedToGraphsChanged(TimerId)
```

<a id="sym-980524"></a>

## UE::Insights::TimingProfiler::STimersView::ContextMenu_CopyToClipboard_CanExecute

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimersView.cpp, строка 3265 · function

```
bool UE::Insights::TimingProfiler::STimersView::ContextMenu_CopyToClipboard_CanExecute() const
```

AST · строки 3265–3268

```
3267 Возвращает TreeView->GetNumItemsSelected() > 0
```

<a id="sym-980525"></a>

## UE::Insights::TimingProfiler::STimersView::ContextMenu_CopyToClipboard_Execute

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimersView.cpp, строка 3272 · function

```
void UE::Insights::TimingProfiler::STimersView::ContextMenu_CopyToClipboard_Execute()
```

AST · строки 3272–3279

```
3274 Если (Table->IsValid())
3276   Объявляет — const ESortMode SortMode = ColumnSortMode == EColumnSortMode::Ascending ? Insights::ESortMode::Ascending : Insights::ESortMode::Descending;
3277   Вызывает UE::Insights::CopyToClipboard(Table.ToSharedRef(), TreeView->GetSelectedItems(), CurrentSorter, SortMode)
```

<a id="sym-980526"></a>

## UE::Insights::TimingProfiler::STimersView::ContextMenu_CopyTimerNameToClipboard_CanExecute

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimersView.cpp, строка 3283 · function

```
bool UE::Insights::TimingProfiler::STimersView::ContextMenu_CopyTimerNameToClipboard_CanExecute() const
```

AST · строки 3283–3286

```
3285 Возвращает TreeView->GetNumItemsSelected() > 0
```

<a id="sym-980527"></a>

## UE::Insights::TimingProfiler::STimersView::ContextMenu_CopyTimerNameToClipboard_Execute

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimersView.cpp, строка 3290 · function

```
void UE::Insights::TimingProfiler::STimersView::ContextMenu_CopyTimerNameToClipboard_Execute()
```

AST · строки 3290–3297

```
3292 Если (Table->IsValid())
3294   Объявляет — const ESortMode SortMode = ColumnSortMode == EColumnSortMode::Ascending ? Insights::ESortMode::Ascending : Insights::ESortMode::Descending;
3295   Вызывает UE::Insights::CopyNameToClipboard(Table.ToSharedRef(), TreeView->GetSelectedItems(), CurrentSorter, SortMode)
```

<a id="sym-980528"></a>

## UE::Insights::TimingProfiler::STimersView::ContextMenu_Export_CanExecute

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimersView.cpp, строка 3303 · function

```
bool UE::Insights::TimingProfiler::STimersView::ContextMenu_Export_CanExecute() const
```

AST · строки 3303–3306

```
3305 Возвращает TreeView->GetNumItemsSelected() > 0
```

<a id="sym-980529"></a>

## UE::Insights::TimingProfiler::STimersView::ContextMenu_Export_Execute

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimersView.cpp, строка 3310 · function

```
void UE::Insights::TimingProfiler::STimersView::ContextMenu_Export_Execute()
```

AST · строки 3310–3407

```
3312 Если (!Table->IsValid())
3314   Завершает вызов без значения
3317 Объявляет — TArray<FTimerNodePtr> SelectedTimerNodes = TreeView->GetSelectedItems();
3318 Если (SelectedTimerNodes.Num() == 0)
3320   Завершает вызов без значения
3323 Объявляет — TArray<FBaseTreeNodePtr> SelectedNodes;
3324 Перебор — for (FTimerNodePtr Node : SelectedTimerNodes)
3326   Вызывает SelectedNodes.Add(Node)
3329 Объявляет — const FString DialogTitle = LOCTEXT("Export_Title", "Export Aggregated Timer Stats").ToString();
3330 Объявляет — const FString DefaultFile = TEXT("TimerStats");
3331 Объявляет — FString Filename;
3332 Если (!OpenSaveTextFileDialog(DialogTitle, DefaultFile, Filename))
3334   Завершает вызов без значения
3337 Объявляет — TUniquePtr<IFileHandle> ExportFileHandle{ OpenExportFile(*Filename) };
3338 Если (!ExportFileHandle)
3340   Завершает вызов без значения
3343 Объявляет — FStopwatch Stopwatch;
3344 Вызывает Stopwatch.Start()
3346 Объявляет — bool bIsCSV = Filename.EndsWith(TEXT(".csv"));
3347 Объявляет — FUtf8FileWriter Writer(ExportFileHandle.Get(), bIsCSV);
3349 Объявляет — TArray<TSharedRef<FTableColumn>> VisibleColumns;
3350 Вызывает Table->GetVisibleColumns(VisibleColumns)
3354 Объявляет — bool bIsFirstColumn = true;
3355 Перебор — for (const TSharedRef<FTableColumn>& ColumnRef : VisibleColumns)
3357   Если (bIsFirstColumn)
3359     Записывает в bIsFirstColumn значение false
3361   Иначе
3363     Вызывает Writer.AppendSeparator()
3366   Объявляет — FString ColumnName = ColumnRef->GetShortName().ToString();
3367   Вызывает Writer.AppendValue(ColumnName)
3369 Вызывает Writer.AppendLineEnd()
3372 Если (CurrentSorter.IsValid())
3374   Вызывает CurrentSorter->Sort(SelectedNodes, ColumnSortMode == EColumnSortMode::Ascending ? ESortMode::Ascending : ESortMode::Descending)
3377 Объявляет — const int32 NodeCount = SelectedNodes.Num();
3378 Цикл — for (int32 Index = 0; Index < NodeCount; Index++)
3380   Объявляет — const FBaseTreeNodePtr& Node = SelectedNodes[Index];
3382   Объявляет — bool bIsFirstColumn = true;
3383   Перебор — for (const TSharedRef<FTableColumn>& ColumnRef : VisibleColumns)
3385     Если (bIsFirstColumn)
3387       Записывает в bIsFirstColumn значение false
3389     Иначе
3391       Вызывает Writer.AppendSeparator()
3394     Объявляет — FString Value = ColumnRef->GetValueAsSerializableString(*Node);
3395     Вызывает Writer.AppendValue(Value)
3397   Вызывает Writer.AppendLineEnd()
3400 Вызывает Writer.Flush()
3401 Вызывает ExportFileHandle->Flush()
3402 Вызывает ExportFileHandle.Reset()
3404 Вызывает Stopwatch.Stop()
3405 Объявляет — const double TotalTime = Stopwatch.GetAccumulatedTime();
3406 Вызывает UE_LOGF(TraceInsights, Log, "Exported aggregated timer stats to file in %.3fs (\"%ls\").", TotalTime, *Filename)
```

<a id="sym-980530"></a>

## UE::Insights::TimingProfiler::STimersView::ContextMenu_ExportTimingEventsSelection_CanExecute

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimersView.cpp, строка 3411 · function

```
bool UE::Insights::TimingProfiler::STimersView::ContextMenu_ExportTimingEventsSelection_CanExecute() const
```

AST · строки 3411–3414

```
3413 Возвращает TreeView->GetNumItemsSelected() > 0
```

<a id="sym-980531"></a>

## UE::Insights::TimingProfiler::STimersView::AddTimerNodeRecursive

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimersView.cpp, строка 3418 · function

```
void UE::Insights::TimingProfiler::STimersView::AddTimerNodeRecursive(FTimerNodePtr InNode,TSet<uint32> & InOutIncludedTimers) const
```

AST · строки 3418–3432

```
3420 Если (InNode->GetType() == ETimerNodeType::Group)
3422   Перебор — for (FBaseTreeNodePtr ChildNode : InNode->GetFilteredChildren())
3424     Вызывает check(ChildNode->Is<FTimerNode>())
3425     Вызывает AddTimerNodeRecursive(StaticCastSharedPtr<FTimerNode>(ChildNode), InOutIncludedTimers)
3428 Иначе
3430   Вызывает InOutIncludedTimers.Add(InNode->GetTimerId())
```

<a id="sym-980532"></a>

## UE::Insights::TimingProfiler::STimersView::ContextMenu_ExportTimingEventsSelection_Execute

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimersView.cpp, строка 3436 · function

```
void UE::Insights::TimingProfiler::STimersView::ContextMenu_ExportTimingEventsSelection_Execute() const
```

AST · строки 3436–3579

```
3438 Если (!Session.IsValid())
3440   Завершает вызов без значения
3443 Объявляет — const FString DialogTitle = LOCTEXT("ExportTimingEventsSelection_Title", "Export Timing Events (Selection)").ToString();
3444 Объявляет — const FString DefaultFile = TEXT("TimingEvents");
3445 Объявляет — FString Filename;
3446 Если (!OpenSaveTextFileDialog(DialogTitle, DefaultFile, Filename))
3448   Завершает вызов без значения
3451 Объявляет — FTimingExporter Exporter(*Session.Get());
3452 Объявляет — FTimingExporter::FExportTimingEventsParams Params;
3456 Объявляет — TSharedPtr<STimingView> TimingView = GetTimingView();
3463 Объявляет — TSet<uint32> IncludedThreads;
3464 Объявляет — TSet<uint32> ExcludedThreads;
3466 Если (TimingView.IsValid())
3470   Вызывает ExcludedThreads.Add(FGpuTimingTrack::Gpu1ThreadId)
3471   Вызывает ExcludedThreads.Add(FGpuTimingTrack::Gpu2ThreadId)
3475   Объявляет — const TraceServices::ITimingProfilerProvider* TimingProfilerProvider = TraceServices::ReadTimingProfilerProvider(*Session.Get());
3476   Если (TimingProfilerProvider)
3478     Объявляет — TraceServices::FAnalysisSessionReadScope SessionReadScope(*Session.Get());
3480     Вызывает TimingProfilerProvider->EnumerateGpuQueues( [&ExcludedThreads](const TraceServices::FGpuQueueInfo& QueueInfo) { ExcludedThreads.Add(QueueInfo.Id + (1 << 16)); })
3489   Вызывает ExcludedThreads.Add(FVerseTimingTrack::VerseThreadId)
3494   Объявляет — TraceServices::FAnalysisSessionReadScope SessionReadScope(*Session.Get());
3496   Объявляет — const TraceServices::IThreadProvider& ThreadProvider = TraceServices::ReadThreadProvider(*Session.Get());
3498   Вызывает ThreadProvider.EnumerateThreads( [&ExcludedThreads](const TraceServices::FThreadInfo& ThreadInfo) { ExcludedThreads.Add(ThreadInfo.Id); })
3506   Вызывает TimingView->EnumerateAllTracks( [&IncludedThreads, &ExcludedThreads] (TSharedPtr<FBaseTimingTrack>& Track) -> bool { if (Track->IsVisible()) { if (Track->Is<FGpuQueueTimingTrack>()) { const uint32 ThreadId = Track->As<FGpuQueueTimingTrack>().GetQueueId() + (1 << 16); ExcludedThreads.Remove(ThreadId); IncludedThreads.Add(ThreadId); } else if (Track->Is<FThreadTimingTrack>()) { const uint32 ThreadId = Track->As<FThreadTimingTrack>().GetThreadId(); ExcludedThreads.Remove(ThreadId); IncludedThreads.Add(ThreadId); } } return true; })
3528   Если (IncludedThreads.Num() < ExcludedThreads.Num())
3530     Записывает в Params.ThreadFilter значение FTimingExporter::MakeThreadFilterInclusive(IncludedThreads)
3532   Иначе
3534     Записывает в Params.ThreadFilter значение FTimingExporter::MakeThreadFilterExclusive(ExcludedThreads)
3546 Объявляет — TSet<uint32> IncludedTimers;
3548 Объявляет — TArray<FTimerNodePtr> SelectedNodes = TreeView->GetSelectedItems();
3549 Перебор — for (FTimerNodePtr Node : SelectedNodes)
3551   Вызывает AddTimerNodeRecursive(Node, IncludedTimers)
3554 Записывает в Params.TimingEventFilter значение FTimingExporter::MakeTimingEventFilterByTimersInclusive(IncludedTimers)
3563 Записывает в Params.IntervalStartTime значение -std::numeric_limits<double>::infinity()
3564 Записывает в Params.IntervalEndTime значение +std::numeric_limits<double>::infinity()
3565 Если (TimingView.IsValid())
3567   Объявляет — const double SelectionStartTime = TimingView->GetSelectionStartTime();
3568   Объявляет — const double SelectionEndTime = TimingView->GetSelectionEndTime();
3569   Если (SelectionStartTime < SelectionEndTime)
3571     Записывает в Params.IntervalStartTime значение SelectionStartTime
3572     Записывает в Params.IntervalEndTime значение SelectionEndTime
3578 Вызывает Exporter.ExportTimingEventsAsText(*Filename, Params)
```

<a id="sym-980533"></a>

## UE::Insights::TimingProfiler::STimersView::ContextMenu_ExportTimingEventsSelection_Execute::__anonb8b844f61102

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimersView.cpp, строка 3482 · function

```
UE::Insights::TimingProfiler::STimersView::ContextMenu_ExportTimingEventsSelection_Execute::__anonb8b844f61102(const TraceServices::FGpuQueueInfo& QueueInfo)
```

Лямбда AST · строки 3482–3484

```
3481 Захват лямбды — [&ExcludedThreads]
3483 Вызывает ExcludedThreads.Add(QueueInfo.Id + (1 << 16))
```

<a id="sym-980534"></a>

## UE::Insights::TimingProfiler::STimersView::ContextMenu_ExportTimingEventsSelection_Execute::__anonb8b844f61202

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimersView.cpp, строка 3500 · function

```
UE::Insights::TimingProfiler::STimersView::ContextMenu_ExportTimingEventsSelection_Execute::__anonb8b844f61202(const TraceServices::FThreadInfo& ThreadInfo)
```

Лямбда AST · строки 3500–3502

```
3499 Захват лямбды — [&ExcludedThreads]
3501 Вызывает ExcludedThreads.Add(ThreadInfo.Id)
```

<a id="sym-980535"></a>

## UE::Insights::TimingProfiler::STimersView::ContextMenu_ExportTimingEventsSelection_Execute::__anonb8b844f61302

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimersView.cpp, строка 3509 · function

```
bool UE::Insights::TimingProfiler::STimersView::ContextMenu_ExportTimingEventsSelection_Execute::__anonb8b844f61302(TSharedPtr<FBaseTimingTrack>& Track)
```

Лямбда AST · строки 3509–3526

```
3507 Захват лямбды — [&IncludedThreads, &ExcludedThreads]
3510 Если (Track->IsVisible())
3512   Если (Track->Is<FGpuQueueTimingTrack>())
3514     Объявляет — const uint32 ThreadId = Track->As<FGpuQueueTimingTrack>().GetQueueId() + (1 << 16);
3515     Вызывает ExcludedThreads.Remove(ThreadId)
3516     Вызывает IncludedThreads.Add(ThreadId)
3518   Иначе
3518     Если (Track->Is<FThreadTimingTrack>())
3520       Объявляет — const uint32 ThreadId = Track->As<FThreadTimingTrack>().GetThreadId();
3521       Вызывает ExcludedThreads.Remove(ThreadId)
3522       Вызывает IncludedThreads.Add(ThreadId)
3525 Возвращает true
```

<a id="sym-980536"></a>

## UE::Insights::TimingProfiler::STimersView::ContextMenu_ExportTimingEvents_CanExecute

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimersView.cpp, строка 3583 · function

```
bool UE::Insights::TimingProfiler::STimersView::ContextMenu_ExportTimingEvents_CanExecute() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 3583–3586

```
3585 Возвращает true
```

<a id="sym-980537"></a>

## UE::Insights::TimingProfiler::STimersView::ContextMenu_ExportTimingEvents_Execute

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimersView.cpp, строка 3590 · function

```
void UE::Insights::TimingProfiler::STimersView::ContextMenu_ExportTimingEvents_Execute() const
```

AST · строки 3590–3608

```
3592 Если (!Session.IsValid())
3594   Завершает вызов без значения
3597 Объявляет — const FString DialogTitle = LOCTEXT("ExportTimingEvents_Title", "Export Timing Events (All)").ToString();
3598 Объявляет — const FString DefaultFile = TEXT("TimingEvents");
3599 Объявляет — FString Filename;
3600 Если (!OpenSaveTextFileDialog(DialogTitle, DefaultFile, Filename))
3602   Завершает вызов без значения
3605 Объявляет — FTimingExporter Exporter(*Session.Get());
3606 Объявляет — FTimingExporter::FExportTimingEventsParams Params;
3607 Вызывает Exporter.ExportTimingEventsAsText(*Filename, Params)
```

<a id="sym-980538"></a>

## UE::Insights::TimingProfiler::STimersView::ContextMenu_ExportThreads_CanExecute

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimersView.cpp, строка 3612 · function

```
bool UE::Insights::TimingProfiler::STimersView::ContextMenu_ExportThreads_CanExecute() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 3612–3615

```
3614 Возвращает true
```

<a id="sym-980539"></a>

## UE::Insights::TimingProfiler::STimersView::ContextMenu_ExportThreads_Execute

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimersView.cpp, строка 3619 · function

```
void UE::Insights::TimingProfiler::STimersView::ContextMenu_ExportThreads_Execute() const
```

AST · строки 3619–3637

```
3621 Если (!Session.IsValid())
3623   Завершает вызов без значения
3626 Объявляет — const FString DialogTitle = LOCTEXT("ExportThreads_Title", "Export Threads").ToString();
3627 Объявляет — const FString DefaultFile = TEXT("Threads");
3628 Объявляет — FString Filename;
3629 Если (!OpenSaveTextFileDialog(DialogTitle, DefaultFile, Filename))
3631   Завершает вызов без значения
3634 Объявляет — FTimingExporter Exporter(*Session.Get());
3635 Объявляет — FTimingExporter::FExportThreadsParams Params;
3636 Вызывает Exporter.ExportThreadsAsText(*Filename, Params)
```

<a id="sym-980540"></a>

## UE::Insights::TimingProfiler::STimersView::ContextMenu_ExportTimers_CanExecute

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimersView.cpp, строка 3641 · function

```
bool UE::Insights::TimingProfiler::STimersView::ContextMenu_ExportTimers_CanExecute() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 3641–3644

```
3643 Возвращает true
```

<a id="sym-980541"></a>

## UE::Insights::TimingProfiler::STimersView::ContextMenu_ExportTimers_Execute

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimersView.cpp, строка 3648 · function

```
void UE::Insights::TimingProfiler::STimersView::ContextMenu_ExportTimers_Execute() const
```

AST · строки 3648–3668

```
3650 Если (!Session.IsValid())
3652   Завершает вызов без значения
3655 Объявляет — const FString DialogTitle = LOCTEXT("ExportTimers_Title", "Export Timers").ToString();
3656 Объявляет — const FString DefaultFile = TEXT("Timers");
3657 Объявляет — FString Filename;
3658 Если (!OpenSaveTextFileDialog(DialogTitle, DefaultFile, Filename))
3660   Завершает вызов без значения
3663 Объявляет — FTimingExporter Exporter(*Session.Get());
3664 Объявляет — FTimingExporter::FExportTimersParams Params;
3665 Записывает в Params.bShowFormatInTimerNames значение FInsightsManager::Get()->GetSettings().GetShowFormatInTimerNames()
3667 Вызывает Exporter.ExportTimersAsText(*Filename, Params)
```

<a id="sym-980542"></a>

## UE::Insights::TimingProfiler::STimersView::OpenSaveTextFileDialog

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimersView.cpp, строка 3672 · function

```
bool UE::Insights::TimingProfiler::STimersView::OpenSaveTextFileDialog(const FString & InDialogTitle,const FString & InDefaultFile,FString & OutFilename) const
```

AST · строки 3672–3699

```
3674 Объявляет — TArray<FString> SaveFilenames;
3675 Объявляет — bool bDialogResult = false;
3677 Объявляет — IDesktopPlatform* DesktopPlatform = FDesktopPlatformModule::Get();
3678 Если (DesktopPlatform)
3680   Объявляет — const FString DefaultPath = FPaths::ProjectSavedDir();
3681   Записывает в bDialogResult значение DesktopPlatform->SaveFileDialog( FSlateApplication::Get().FindBestParentWindowHandleForDialogs(nullptr), InDialogTitle, DefaultPath, InDefaultFile, TEXT("Comma-Separated Values (*.csv)|*.csv|Tab-Separated Values (*.tsv)|*.tsv|Text Files (*.txt)|*.txt|All Files (*.*)|*.*"), EFileDialogFlags::None, SaveFilenames )
3692 Если (!bDialogResult || SaveFilenames.Num() == 0)
3694   Возвращает false
3697 Записывает в OutFilename значение SaveFilenames[0]
3698 Возвращает true
```

<a id="sym-980543"></a>

## UE::Insights::TimingProfiler::STimersView::OpenExportFile

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimersView.cpp, строка 3703 · function

```
IFileHandle * UE::Insights::TimingProfiler::STimersView::OpenExportFile(const TCHAR * InFilename) const
```

AST · строки 3703–3717

```
3705 Объявляет — IFileHandle* ExportFileHandle = FPlatformFileManager::Get().GetPlatformFile().OpenWrite(InFilename);
3707 Если (ExportFileHandle == nullptr)
3709   Объявляет — FName LogListingName = FTimingProfilerManager::Get()->GetLogListingName();
3710   Объявляет — FMessageLog ReportMessageLog((LogListingName != NAME_None) ? LogListingName : TEXT("Other"));
3711   Вызывает ReportMessageLog.Error(LOCTEXT("FailedToOpenFile", "Export failed. Failed to open file for write."))
3712   Вызывает ReportMessageLog.Notify()
3713   Возвращает nullptr
3716 Возвращает ExportFileHandle
```

<a id="sym-980544"></a>

## UE::Insights::TimingProfiler::STimersView::ContextMenu_OpenSource_CanExecute

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimersView.cpp, строка 3723 · function

```
bool UE::Insights::TimingProfiler::STimersView::ContextMenu_OpenSource_CanExecute() const
```

AST · строки 3723–3742

```
3725 Объявляет — ISourceCodeAccessModule& SourceCodeAccessModule = FModuleManager::LoadModuleChecked<ISourceCodeAccessModule>("SourceCodeAccess");
3726 Объявляет — ISourceCodeAccessor& SourceCodeAccessor = SourceCodeAccessModule.GetAccessor();
3728 Если (!SourceCodeAccessor.CanAccessSourceCode())
3730   Возвращает false
3733 Объявляет — FTimerNodePtr SelectedNode = GetSingleSelectedTimerNode();
3734 Если (!SelectedNode.IsValid())
3736   Возвращает false
3739 Объявляет — FString File;
3740 Объявляет — uint32 Line = 0;
3741 Возвращает SelectedNode->GetSourceFileAndLine(File, Line)
```

<a id="sym-980545"></a>

## UE::Insights::TimingProfiler::STimersView::ContextMenu_OpenSource_Execute

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimersView.cpp, строка 3746 · function

```
void UE::Insights::TimingProfiler::STimersView::ContextMenu_OpenSource_Execute() const
```

AST · строки 3746–3753

```
3748 Объявляет — FTimerNodePtr SelectedNode = GetSingleSelectedTimerNode();
3749 Если (SelectedNode.IsValid())
3751   Вызывает OpenSourceFileInIDE(SelectedNode)
```

<a id="sym-980546"></a>

## UE::Insights::TimingProfiler::STimersView::OpenSourceFileInIDE

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimersView.cpp, строка 3757 · function

```
void UE::Insights::TimingProfiler::STimersView::OpenSourceFileInIDE(FTimerNodePtr InNode) const
```

AST · строки 3757–3784

```
3759 Если (!InNode.IsValid() || InNode->GetType() == ETimerNodeType::Group)
3761   Завершает вызов без значения
3764 Объявляет — FString File;
3765 Объявляет — uint32 Line = 0;
3766 Если (!InNode->GetSourceFileAndLine(File, Line))
3768   Завершает вызов без значения
3771 Объявляет — ISourceCodeAccessModule& SourceCodeAccessModule = FModuleManager::LoadModuleChecked<ISourceCodeAccessModule>("SourceCodeAccess");
3773 Объявляет — FString UsablePath;
3774 Объявляет — const bool bPathExists = FInsightsManager::Get()->GetSourceFilePathHelper().GetUsableFilePath(File, UsablePath);
3775 Если (bPathExists)
3777   Объявляет — ISourceCodeAccessor& SourceCodeAccessor = SourceCodeAccessModule.GetAccessor();
3778   Вызывает SourceCodeAccessor.OpenFileAtLine(UsablePath, Line)
3780 Иначе
3782   Вызывает SourceCodeAccessModule.OnOpenFileFailed().Broadcast(UsablePath)
```

<a id="sym-980547"></a>

## UE::Insights::TimingProfiler::STimersView::ContextMenu_GenerateNewColor_CanExecute

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimersView.cpp, строка 3790 · function

```
bool UE::Insights::TimingProfiler::STimersView::ContextMenu_GenerateNewColor_CanExecute() const
```

AST · строки 3790–3793

```
3792 Возвращает TreeView->GetNumItemsSelected() > 0
```

<a id="sym-980548"></a>

## UE::Insights::TimingProfiler::STimersView::ContextMenu_GenerateNewColor_Execute

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimersView.cpp, строка 3797 · function

```
void UE::Insights::TimingProfiler::STimersView::ContextMenu_GenerateNewColor_Execute() const
```

AST · строки 3797–3808

```
3799 Объявляет — TArray<FTimerNodePtr> SelectedNodes = TreeView->GetSelectedItems();
3800 Перебор — for (const FTimerNodePtr& SelectedNode : SelectedNodes)
3802   Если (SelectedNode->Is<FTimerNode>())
3804     Объявляет — FTimerNode& TimerNode = SelectedNode->As<FTimerNode>();
3805     Вызывает SetRandomColorToNode(TimerNode)
```

<a id="sym-980549"></a>

## UE::Insights::TimingProfiler::STimersView::SetColorToNode

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimersView.cpp, строка 3812 · function

```
void UE::Insights::TimingProfiler::STimersView::SetColorToNode(FTimerNode & TimerNode,FLinearColor CustomColor) const
```

AST · строки 3812–3821

```
3814 Вызывает TimerNode.SetColor(CustomColor)
3816 Объявляет — TSharedPtr<STimingProfilerWindow> ProfilerWindow = GetProfilerWindow();
3817 Если (ProfilerWindow.IsValid())
3819   Вызывает ProfilerWindow->SetTimerColor(TimerNode.GetTimerId(), CustomColor)
```

<a id="sym-980550"></a>

## UE::Insights::TimingProfiler::STimersView::SetRandomColorToNode

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimersView.cpp, строка 3825 · function

```
void UE::Insights::TimingProfiler::STimersView::SetRandomColorToNode(FTimerNode & TimerNode) const
```

AST · строки 3825–3838

```
3827 Объявляет — uint64 Time = FPlatformTime::Cycles64();
3828 Объявляет — uint32 Hash = (Time & 0xFFFFFFFF) ^ (Time >> 32);
3829 Записывает в Hash значение ((Hash << 5) + Hash) * 0xfb23618f
3831 Объявляет — const uint8 H = Hash & 0xFF;
3832 Объявляет — const uint8 S = 128 + ((Hash >> 8) & 0x7F);
3833 Объявляет — const uint8 V = 128 + ((Hash >> 16) & 0x7F);
3834 Объявляет — FLinearColor CustomColor = FLinearColor::MakeFromHSV8(H, S, V);
3835 Записывает в CustomColor.A значение 1.0f
3837 Вызывает SetColorToNode(TimerNode, CustomColor)
```

<a id="sym-980551"></a>

## UE::Insights::TimingProfiler::STimersView::ContextMenu_EditColor_CanExecute

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimersView.cpp, строка 3842 · function

```
bool UE::Insights::TimingProfiler::STimersView::ContextMenu_EditColor_CanExecute() const
```

AST · строки 3842–3845

```
3844 Возвращает TreeView->GetNumItemsSelected() > 0
```

<a id="sym-980552"></a>

## UE::Insights::TimingProfiler::STimersView::ContextMenu_EditColor_Execute

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimersView.cpp, строка 3849 · function

```
void UE::Insights::TimingProfiler::STimersView::ContextMenu_EditColor_Execute()
```

AST · строки 3849–3877

```
3851 Записывает в EditableColorValue значение FLinearColor(0.5f, 0.5f, 0.5f, 1.0f)
3853 Объявляет — TArray<FTimerNodePtr> SelectedNodes = TreeView->GetSelectedItems();
3854 Перебор — for (const FTimerNodePtr& SelectedNode : SelectedNodes)
3856   Если (SelectedNode->Is<FTimerNode>())
3858     Объявляет — FTimerNode& TimerNode = SelectedNode->As<FTimerNode>();
3859     Записывает в EditableColorValue значение TimerNode.GetColor()
3860     Выходит из ближайшего цикла или switch — break;
3864 Объявляет — FColorPickerArgs PickerArgs;
3866 Записывает в PickerArgs.bUseAlpha значение true
3867 Записывает в PickerArgs.bOnlyRefreshOnMouseUp значение false
3868 Записывает в PickerArgs.bOnlyRefreshOnOk значение false
3869 Записывает в PickerArgs.bExpandAdvancedSection значение false
3870 Записывает в PickerArgs.OnColorCommitted значение FOnLinearColorValueChanged::CreateSP(this, &STimersView::SetEditableColor)
3871 Записывает в PickerArgs.OnColorPickerCancelled значение FOnColorPickerCancelled::CreateSP(this, &STimersView::ColorPickerCancelled)
3872 Записывает в PickerArgs.InitialColor значение EditableColorValue
3873 Записывает в PickerArgs.ParentWidget значение SharedThis(this)
3876 Вызывает OpenColorPicker(PickerArgs)
```

<a id="sym-980553"></a>

## UE::Insights::TimingProfiler::STimersView::GetEditableColor

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimersView.cpp, строка 3881 · function

```
FLinearColor UE::Insights::TimingProfiler::STimersView::GetEditableColor() const
```

AST · строки 3881–3884

```
3883 Возвращает EditableColorValue
```

<a id="sym-980554"></a>

## UE::Insights::TimingProfiler::STimersView::SetEditableColor

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimersView.cpp, строка 3888 · function

```
void UE::Insights::TimingProfiler::STimersView::SetEditableColor(FLinearColor NewColor)
```

AST · строки 3888–3901

```
3890 Записывает в EditableColorValue значение NewColor
3892 Объявляет — TArray<FTimerNodePtr> SelectedNodes = TreeView->GetSelectedItems();
3893 Перебор — for (const FTimerNodePtr& SelectedNode : SelectedNodes)
3895   Если (SelectedNode->Is<FTimerNode>())
3897     Объявляет — FTimerNode& TimerNode = SelectedNode->As<FTimerNode>();
3898     Вызывает SetColorToNode(TimerNode, EditableColorValue)
```

<a id="sym-980555"></a>

## UE::Insights::TimingProfiler::STimersView::ColorPickerCancelled

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimersView.cpp, строка 3905 · function

```
void UE::Insights::TimingProfiler::STimersView::ColorPickerCancelled(FLinearColor OriginalColor)
```

Передаёт управление SetEditableColor с аргументами OriginalColor. Сам вызов записан как отдельная инструкция.

AST · строки 3905–3908

```
3907 Вызывает SetEditableColor(OriginalColor)
```

<a id="sym-980556"></a>

## UE::Insights::TimingProfiler::STimersView::ContextMenu_FindInstance_CanExecute

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimersView.cpp, строка 3914 · function

```
bool UE::Insights::TimingProfiler::STimersView::ContextMenu_FindInstance_CanExecute() const
```

AST · строки 3914–3918

```
3916 Объявляет — FTimerNodePtr SelectedNode = GetSingleSelectedTimerNode();
3917 Возвращает SelectedNode.IsValid() && SelectedNode->GetType() != ETimerNodeType::Group
```

<a id="sym-980557"></a>

## UE::Insights::TimingProfiler::STimersView::ContextMenu_FindInstance_Execute

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimersView.cpp, строка 3922 · function

```
void UE::Insights::TimingProfiler::STimersView::ContextMenu_FindInstance_Execute(ESelectEventType EventType) const
```

AST · строки 3922–3937

```
3924 Объявляет — FTimerNodePtr SelectedNode = GetSingleSelectedTimerNode();
3925 Если (!SelectedNode.IsValid() || SelectedNode->GetType() == ETimerNodeType::Group)
3927   Завершает вызов без значения
3930 Объявляет — TSharedPtr<STimingView> TimingView = GetTimingView();
3931 Если (!TimingView.IsValid())
3933   Завершает вызов без значения
3936 Вызывает TimingView->SelectEventInstance(SelectedNode->GetTimerId(), EventType, false)
```

<a id="sym-980558"></a>

## UE::Insights::TimingProfiler::STimersView::ContextMenu_FindInstanceInSelection_CanExecute

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimersView.cpp, строка 3941 · function

```
bool UE::Insights::TimingProfiler::STimersView::ContextMenu_FindInstanceInSelection_CanExecute() const
```

AST · строки 3941–3956

```
3943 Объявляет — FTimerNodePtr SelectedNode = GetSingleSelectedTimerNode();
3944 Если (!SelectedNode.IsValid() || SelectedNode->GetType() == ETimerNodeType::Group)
3946   Возвращает false
3949 Объявляет — TSharedPtr<STimingView> TimingView = GetTimingView();
3950 Если (!TimingView.IsValid())
3952   Возвращает false
3955 Возвращает TimingView->GetSelectionEndTime() > TimingView->GetSelectionStartTime()
```

<a id="sym-980559"></a>

## UE::Insights::TimingProfiler::STimersView::ContextMenu_FindInstanceInSelection_Execute

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimersView.cpp, строка 3960 · function

```
void UE::Insights::TimingProfiler::STimersView::ContextMenu_FindInstanceInSelection_Execute(ESelectEventType EventType) const
```

AST · строки 3960–3975

```
3962 Объявляет — FTimerNodePtr SelectedNode = GetSingleSelectedTimerNode();
3963 Если (!SelectedNode.IsValid() || SelectedNode->GetType() == ETimerNodeType::Group)
3965   Завершает вызов без значения
3968 Объявляет — TSharedPtr<STimingView> TimingView = GetTimingView();
3969 Если (!TimingView.IsValid())
3971   Завершает вызов без значения
3974 Вызывает TimingView->SelectEventInstance(SelectedNode->GetTimerId(), EventType, true)
```

<a id="sym-980560"></a>

## UE::Insights::TimingProfiler::STimersView::SaveVisibleColumnsSettings

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimersView.cpp, строка 3981 · function

```
void UE::Insights::TimingProfiler::STimersView::SaveVisibleColumnsSettings()
```

AST · строки 3981–4008

```
3983 Объявляет — FInsightsSettings& Settings = FInsightsManager::Get()->GetSettings();
3985 Объявляет — TArray<FString> Columns;
3986 Перебор — for (const TSharedRef<FTableColumn>& ColumnRef : Table->GetColumns())
3988   Если (ColumnRef->IsVisible() && ColumnRef->CanBeHidden())
3990     Вызывает Columns.Add(ColumnRef->GetId().ToString())
3994 Выбор ветви — switch (AggregationMode)
3996   Ветка ETimerAggregationMode::Instance
3997     Вызывает Settings.SetTimersViewInstanceVisibleColumns(Columns)
3998     Выходит из ближайшего цикла или switch — break;
3999   Ветка ETimerAggregationMode::GameFrame
4000     Вызывает Settings.SetTimersViewGameFrameVisibleColumns(Columns)
4001     Выходит из ближайшего цикла или switch — break;
4002   Ветка ETimerAggregationMode::RenderingFrame
4003     Вызывает Settings.SetTimersViewRenderingFrameVisibleColumns(Columns)
4004     Выходит из ближайшего цикла или switch — break;
4007 Вызывает Settings.SaveToConfig()
```

<a id="sym-980561"></a>

## UE::Insights::TimingProfiler::STimersView::SaveSettings

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimersView.cpp, строка 4012 · function

```
void UE::Insights::TimingProfiler::STimersView::SaveSettings()
```

AST · строки 4012–4025

```
4014 Объявляет — FInsightsSettings& Settings = FInsightsManager::Get()->GetSettings();
4016 Вызывает Settings.SetTimersViewAggregationMode(static_cast<int32>(AggregationMode))
4017 Вызывает Settings.SetTimersViewGroupingMode(static_cast<int32>(GroupingMode))
4018 Вызывает Settings.SetTimersViewShowGpuTimers(static_cast<int32>(bTimerTypeIsVisible[static_cast<int32>(ETimerNodeType::GpuScope)]))
4019 Вызывает Settings.SetTimersViewShowVerseSamplingTimers(static_cast<int32>(bTimerTypeIsVisible[static_cast<int32>(ETimerNodeType::VerseSampling)]))
4020 Вызывает Settings.SetTimersViewShowCpuTimers(static_cast<int32>(bTimerTypeIsVisible[static_cast<int32>(ETimerNodeType::CpuScope)]))
4021 Вызывает Settings.SetTimersViewShowCpuSamplingTimers(static_cast<int32>(bTimerTypeIsVisible[static_cast<int32>(ETimerNodeType::CpuSampling)]))
4022 Вызывает Settings.SetTimersViewShowZeroCountTimers(!bFilterOutZeroCountTimers)
4024 Вызывает Settings.SaveToConfig()
```

<a id="sym-980562"></a>

## UE::Insights::TimingProfiler::STimersView::LoadVisibleColumnsSettings

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimersView.cpp, строка 4029 · function

```
void UE::Insights::TimingProfiler::STimersView::LoadVisibleColumnsSettings()
```

AST · строки 4029–4059

```
4031 Объявляет — FInsightsSettings& Settings = FInsightsManager::Get()->GetSettings();
4032 Объявляет — TArray<FString> Columns;
4034 Выбор ветви — switch (AggregationMode)
4036   Ветка ETimerAggregationMode::Instance
4037     Записывает в Columns значение Settings.GetTimersViewInstanceVisibleColumns()
4038     Выходит из ближайшего цикла или switch — break;
4039   Ветка ETimerAggregationMode::GameFrame
4040     Записывает в Columns значение Settings.GetTimersViewGameFrameVisibleColumns()
4041     Выходит из ближайшего цикла или switch — break;
4042   Ветка ETimerAggregationMode::RenderingFrame
4043     Записывает в Columns значение Settings.GetTimersViewRenderingFrameVisibleColumns()
4044     Выходит из ближайшего цикла или switch — break;
4047 Перебор — for (const TSharedRef<FTableColumn>& ColumnRef : Table->GetColumns())
4049   Если (ColumnRef->CanBeHidden())
4051     Вызывает HideColumn(ColumnRef->GetId())
4055 Перебор — for (const FString& Column : Columns)
4057   Вызывает ShowColumn(FName(Column))
```

<a id="sym-980563"></a>

## UE::Insights::TimingProfiler::STimersView::LoadSettings

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimersView.cpp, строка 4063 · function

```
void UE::Insights::TimingProfiler::STimersView::LoadSettings()
```

AST · строки 4063–4076

```
4065 Объявляет — FInsightsSettings& Settings = FInsightsManager::Get()->GetSettings();
4067 Записывает в AggregationMode значение static_cast<ETimerAggregationMode>(Settings.GetTimersViewAggregationMode())
4068 Записывает в GroupingMode значение static_cast<ETimerGroupingMode>(Settings.GetTimersViewGroupingMode())
4069 Записывает в bTimerTypeIsVisible[static_cast<int32>(ETimerNodeType::GpuScope)] значение Settings.GetTimersViewShowGpuTimers()
4070 Записывает в bTimerTypeIsVisible[static_cast<int32>(ETimerNodeType::VerseSampling)] значение Settings.GetTimersViewShowVerseSamplingTimers()
4071 Записывает в bTimerTypeIsVisible[static_cast<int32>(ETimerNodeType::CpuScope)] значение Settings.GetTimersViewShowCpuTimers()
4072 Записывает в bTimerTypeIsVisible[static_cast<int32>(ETimerNodeType::CpuSampling)] значение Settings.GetTimersViewShowCpuSamplingTimers()
4073 Записывает в bFilterOutZeroCountTimers значение !Settings.GetTimersViewShowZeroCountTimers()
4075 Вызывает LoadVisibleColumnsSettings()
```

<a id="sym-980564"></a>

## UE::Insights::TimingProfiler::STimersView::SetTimingViewFrameType

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimersView.cpp, строка 4082 · function

```
void UE::Insights::TimingProfiler::STimersView::SetTimingViewFrameType()
```

AST · строки 4082–4089

```
4084 Объявляет — TSharedPtr<STimingView> TimingView = GetTimingView();
4085 Если (TimingView.IsValid())
4087   Вызывает TimingView->SelectTimeInterval(TimingView->GetSelectionStartTime(), TimingView->GetSelectionEndTime() - TimingView->GetSelectionStartTime())
```

<a id="sym-980565"></a>

## UE::Insights::TimingProfiler::STimersView::OnTimingViewTrackListChanged

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimersView.cpp, строка 4093 · function

```
void UE::Insights::TimingProfiler::STimersView::OnTimingViewTrackListChanged()
```

AST · строки 4093–4101

```
4095 Если (!Aggregator->IsEmptyTimeInterval())
4097   Вызывает Aggregator->Cancel()
4098   Вызывает Aggregator->SetAggregationMode(AggregationMode)
4099   Вызывает Aggregator->Start()
```

<a id="sym-980566"></a>

## UE::Insights::TimingProfiler::STimersView::GetProfilerWindow

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimersView.cpp, строка 4105 · function

```
TSharedPtr<STimingProfilerWindow> UE::Insights::TimingProfiler::STimersView::GetProfilerWindow() const
```

AST · строки 4105–4108

```
4107 Возвращает FTimingProfilerManager::Get()->GetProfilerWindow()
```

<a id="sym-980567"></a>

## UE::Insights::TimingProfiler::STimersView::GetTimingView

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimersView.cpp, строка 4112 · function

```
TSharedPtr<STimingView> UE::Insights::TimingProfiler::STimersView::GetTimingView() const
```

AST · строки 4112–4116

```
4114 Объявляет — TSharedPtr<STimingProfilerWindow> ProfilerWindow = GetProfilerWindow();
4115 Возвращает ProfilerWindow.IsValid() ? ProfilerWindow->GetTimingView() : nullptr
```

<a id="sym-980568"></a>

## UE::Insights::TimingProfiler::STimersView::OnKeyDown

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimersView.cpp, строка 4120 · function

```
FReply UE::Insights::TimingProfiler::STimersView::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

AST · строки 4120–4123

```
4122 Возвращает CommandList->ProcessCommandBindings(InKeyEvent) == true ? FReply::Handled() : FReply::Unhandled()
```

<a id="sym-980569"></a>

## UE::Insights::TimingProfiler::STimersView::SetSourceFileSearchPaths_GetTooltip

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimersView.cpp, строка 4127 · function

```
FText UE::Insights::TimingProfiler::STimersView::SetSourceFileSearchPaths_GetTooltip() const
```

AST · строки 4127–4131

```
4129 Объявляет — const FString& CurrentPath = FInsightsManager::Get()->GetSourceFilePathHelper().GetLocalRootDirectoryPath();
4130 Возвращает FText::Format(LOCTEXT("CurrentPathFmt", "Current path: {0}"), CurrentPath.Len() > 0 ? FText::FromString(CurrentPath) : LOCTEXT("None", "None"))
```

<a id="sym-980570"></a>

## UE::Insights::TimingProfiler::STimersView::SetSourceFileSearchPaths_Execute

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimersView.cpp, строка 4135 · function

```
void UE::Insights::TimingProfiler::STimersView::SetSourceFileSearchPaths_Execute()
```

AST · строки 4135–4156

```
4137 Если (IDesktopPlatform* DesktopPlatform = FDesktopPlatformModule::Get())
4139   Объявляет — bool bHasSelected = false;
4140   Объявляет — FString SelectedPath;
4141   Объявляет — const FString& CurrentPath = FInsightsManager::Get()->GetSourceFilePathHelper().GetLocalRootDirectoryPath();
4142   Объявляет — const FString Title = LOCTEXT("SetSourceFileSeachPaths", "Select repository root folder...").ToString();
4144   Записывает в bHasSelected значение DesktopPlatform->OpenDirectoryDialog( FSlateApplication::Get().FindBestParentWindowHandleForDialogs(AsShared()), Title, CurrentPath, SelectedPath )
4151   Если (bHasSelected)
4153     Вызывает FInsightsManager::Get()->GetSourceFilePathHelper().SetUserDefinedPath(SelectedPath)
```

<a id="sym-980571"></a>

## UE::Insights::TimingProfiler::STimersView::ToggleShowFormatInTimerNames_Execute

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimersView.cpp, строка 4160 · function

```
void UE::Insights::TimingProfiler::STimersView::ToggleShowFormatInTimerNames_Execute()
```

AST · строки 4160–4168

```
4162 Объявляет — FInsightsSettings& Settings = FInsightsManager::Get()->GetSettings();
4163 Вызывает Settings.SetAndSaveShowFormatInTimerNames(!Settings.GetShowFormatInTimerNames())
4165 Вызывает RebuildTree(true)
4167 Вызывает FTimingProfilerManager::Get()->UpdateCallersAndCallees()
```

<a id="sym-980572"></a>

## UE::Insights::TimingProfiler::STimersView::STimersView

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimersView.h, строка 68 · prototype

```
UE::Insights::TimingProfiler::STimersView::STimersView()
```

[Разбор связанной реализации](symbols-0981.md#sym-980403)

Комментарий исходника

```
Default constructor.
```

<a id="sym-980573"></a>

## UE::Insights::TimingProfiler::STimersView::~STimersView

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimersView.h, строка 71 · prototype

```
UE::Insights::TimingProfiler::STimersView::~STimersView()
```

[Разбор связанной реализации](symbols-0981.md#sym-980404)

Комментарий исходника

```
Virtual destructor.
```

<a id="sym-980574"></a>

## UE::Insights::TimingProfiler::STimersView::SLATE_BEGIN_ARGS

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimersView.h, строка 73 · function

```
UE::Insights::TimingProfiler::STimersView::SLATE_BEGIN_ARGS(STimersView)
```

AST · строки 73–73

```
73 Пустое тело функции.
```

<a id="sym-980575"></a>

## UE::Insights::TimingProfiler::STimersView::SLATE_END_ARGS

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimersView.h, строка 74 · prototype

```
UE::Insights::TimingProfiler::STimersView::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-980576"></a>

## UE::Insights::TimingProfiler::STimersView::GetTable

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimersView.h, строка 82 · function

```
TSharedPtr<FTable> UE::Insights::TimingProfiler::STimersView::GetTable() const
```

AST · строки 82–82

```
82 Возвращает Table
```

<a id="sym-980577"></a>

## UE::Insights::TimingProfiler::STimersView::Reset

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimersView.h, строка 84 · prototype

```
void UE::Insights::TimingProfiler::STimersView::Reset()
```

[Разбор связанной реализации](symbols-0981.md#sym-980501)

<a id="sym-980578"></a>

## UE::Insights::TimingProfiler::STimersView::RebuildTree

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimersView.h, строка 90 · prototype

```
void UE::Insights::TimingProfiler::STimersView::RebuildTree(bool bResync)
```

[Разбор связанной реализации](symbols-0981.md#sym-980504)

Комментарий исходника

```
Rebuilds the tree (if necessary).
@param bResync - If true, it forces a resync with list of timers from Analysis, even if the list did not changed since last sync.
```

<a id="sym-980579"></a>

## UE::Insights::TimingProfiler::STimersView::ResetStats

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimersView.h, строка 92 · prototype

```
void UE::Insights::TimingProfiler::STimersView::ResetStats()
```

[Разбор связанной реализации](symbols-0981.md#sym-980506)

<a id="sym-980580"></a>

## UE::Insights::TimingProfiler::STimersView::UpdateStats

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimersView.h, строка 93 · prototype

```
void UE::Insights::TimingProfiler::STimersView::UpdateStats(double StartTime,double EndTime)
```

[Разбор связанной реализации](symbols-0981.md#sym-980507)

<a id="sym-980581"></a>

## UE::Insights::TimingProfiler::STimersView::GetTimerNode

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimersView.h, строка 95 · prototype

```
FTimerNodePtr UE::Insights::TimingProfiler::STimersView::GetTimerNode(uint32 TimerId) const
```

[Разбор связанной реализации](symbols-0981.md#sym-980510)

<a id="sym-980582"></a>

## UE::Insights::TimingProfiler::STimersView::SelectTimerNode

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimersView.h, строка 96 · prototype

```
void UE::Insights::TimingProfiler::STimersView::SelectTimerNode(uint32 TimerId)
```

[Разбор связанной реализации](symbols-0981.md#sym-980511)

<a id="sym-980583"></a>

## UE::Insights::TimingProfiler::STimersView::GetAggregationMode

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimersView.h, строка 98 · function

```
ETimerAggregationMode UE::Insights::TimingProfiler::STimersView::GetAggregationMode()
```

AST · строки 98–98

```
98 Возвращает AggregationMode
```

<a id="sym-980584"></a>

## UE::Insights::TimingProfiler::STimersView::OnTimingViewTrackListChanged

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimersView.h, строка 100 · prototype

```
void UE::Insights::TimingProfiler::STimersView::OnTimingViewTrackListChanged()
```

[Разбор связанной реализации](symbols-0981.md#sym-980565)

<a id="sym-980585"></a>

## UE::Insights::TimingProfiler::STimersView::ToggleTimingViewMainGraphEventSeries

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimersView.h, строка 102 · prototype

```
void UE::Insights::TimingProfiler::STimersView::ToggleTimingViewMainGraphEventSeries(FTimerNodePtr TimerNode) const
```

[Разбор связанной реализации](symbols-0981.md#sym-980515)

<a id="sym-980586"></a>

## UE::Insights::TimingProfiler::STimersView::OnKeyDown

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimersView.h, строка 104 · prototype

```
FReply UE::Insights::TimingProfiler::STimersView::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

[Разбор связанной реализации](symbols-0981.md#sym-980568)

<a id="sym-980587"></a>

## UE::Insights::TimingProfiler::STimersView::InitCommandList

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimersView.h, строка 107 · prototype

```
void UE::Insights::TimingProfiler::STimersView::InitCommandList()
```

[Разбор связанной реализации](symbols-0981.md#sym-980405)

<a id="sym-980588"></a>

## UE::Insights::TimingProfiler::STimersView::UpdateTree

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimersView.h, строка 109 · prototype

```
void UE::Insights::TimingProfiler::STimersView::UpdateTree()
```

[Разбор связанной реализации](symbols-0981.md#sym-980428)

<a id="sym-980589"></a>

## UE::Insights::TimingProfiler::STimersView::FinishAggregation

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimersView.h, строка 111 · prototype

```
void UE::Insights::TimingProfiler::STimersView::FinishAggregation()
```

[Разбор связанной реализации](symbols-0981.md#sym-980508)

<a id="sym-980590"></a>

## UE::Insights::TimingProfiler::STimersView::ApplyAggregation

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimersView.h, строка 112 · prototype

```
void UE::Insights::TimingProfiler::STimersView::ApplyAggregation(TraceServices::ITable<TraceServices::FTimingProfilerAggregatedStats> * AggregatedStatsTable)
```

[Разбор связанной реализации](symbols-0981.md#sym-980509)

<a id="sym-980591"></a>

## UE::Insights::TimingProfiler::STimersView::InsightsManager_OnSessionChanged

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimersView.h, строка 115 · prototype

```
void UE::Insights::TimingProfiler::STimersView::InsightsManager_OnSessionChanged()
```

[Разбор связанной реализации](symbols-0981.md#sym-980426)

Комментарий исходника

```
Called when the session has changed.
```

<a id="sym-980592"></a>

## UE::Insights::TimingProfiler::STimersView::InsightsManager_OnSessionAnalysisCompleted

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimersView.h, строка 118 · prototype

```
void UE::Insights::TimingProfiler::STimersView::InsightsManager_OnSessionAnalysisCompleted()
```

[Разбор связанной реализации](symbols-0981.md#sym-980427)

Комментарий исходника

```
Called when the analysis was completed.
```

<a id="sym-980593"></a>

## UE::Insights::TimingProfiler::STimersView::HandleItemToStringArray

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimersView.h, строка 127 · prototype

```
void UE::Insights::TimingProfiler::STimersView::HandleItemToStringArray(const FTimerNodePtr & GroupOrStatNodePtr,TArray<FString> & OutSearchStrings) const
```

[Разбор связанной реализации](symbols-0981.md#sym-980430)

Комментарий исходника

```
Populates OutSearchStrings with the strings that should be used in searching.

@param GroupOrStatNodePtr - the group and stat node to get a text description from.
@param OutSearchStrings   - an array of strings to use in searching.
```

<a id="sym-980594"></a>

## UE::Insights::TimingProfiler::STimersView::TreeView_GetMenuContent

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimersView.h, строка 132 · prototype

```
TSharedPtr<SWidget> UE::Insights::TimingProfiler::STimersView::TreeView_GetMenuContent()
```

Реализация для этой записи пока не установлена.

<a id="sym-980595"></a>

## UE::Insights::TimingProfiler::STimersView::TreeView_BuildSortByMenu

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimersView.h, строка 133 · prototype

```
void UE::Insights::TimingProfiler::STimersView::TreeView_BuildSortByMenu(FMenuBuilder & MenuBuilder)
```

[Разбор связанной реализации](symbols-0981.md#sym-980411)

<a id="sym-980596"></a>

## UE::Insights::TimingProfiler::STimersView::TreeView_BuildViewColumnMenu

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimersView.h, строка 134 · prototype

```
void UE::Insights::TimingProfiler::STimersView::TreeView_BuildViewColumnMenu(FMenuBuilder & MenuBuilder)
```

[Разбор связанной реализации](symbols-0981.md#sym-980412)

<a id="sym-980597"></a>

## UE::Insights::TimingProfiler::STimersView::ContextMenu_CopyToClipboard_CanExecute

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimersView.h, строка 139 · prototype

```
bool UE::Insights::TimingProfiler::STimersView::ContextMenu_CopyToClipboard_CanExecute() const
```

[Разбор связанной реализации](symbols-0981.md#sym-980524)

<a id="sym-980598"></a>

## UE::Insights::TimingProfiler::STimersView::ContextMenu_CopyToClipboard_Execute

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimersView.h, строка 140 · prototype

```
void UE::Insights::TimingProfiler::STimersView::ContextMenu_CopyToClipboard_Execute()
```

[Разбор связанной реализации](symbols-0981.md#sym-980525)

<a id="sym-980599"></a>

## UE::Insights::TimingProfiler::STimersView::ContextMenu_CopyTimerNameToClipboard_CanExecute

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimersView.h, строка 142 · prototype

```
bool UE::Insights::TimingProfiler::STimersView::ContextMenu_CopyTimerNameToClipboard_CanExecute() const
```

[Разбор связанной реализации](symbols-0981.md#sym-980526)

<a id="sym-980600"></a>

## UE::Insights::TimingProfiler::STimersView::ContextMenu_CopyTimerNameToClipboard_Execute

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimersView.h, строка 143 · prototype

```
void UE::Insights::TimingProfiler::STimersView::ContextMenu_CopyTimerNameToClipboard_Execute()
```

[Разбор связанной реализации](symbols-0981.md#sym-980527)

<a id="sym-980601"></a>

## UE::Insights::TimingProfiler::STimersView::TreeView_BuildExportMenu

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimersView.h, строка 148 · prototype

```
void UE::Insights::TimingProfiler::STimersView::TreeView_BuildExportMenu(FMenuBuilder & MenuBuilder)
```

[Разбор связанной реализации](symbols-0981.md#sym-980413)

<a id="sym-980602"></a>

## UE::Insights::TimingProfiler::STimersView::ContextMenu_Export_CanExecute

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimersView.h, строка 150 · prototype

```
bool UE::Insights::TimingProfiler::STimersView::ContextMenu_Export_CanExecute() const
```

[Разбор связанной реализации](symbols-0981.md#sym-980528)

<a id="sym-980603"></a>

## UE::Insights::TimingProfiler::STimersView::ContextMenu_Export_Execute

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimersView.h, строка 151 · prototype

```
void UE::Insights::TimingProfiler::STimersView::ContextMenu_Export_Execute()
```

[Разбор связанной реализации](symbols-0981.md#sym-980529)

<a id="sym-980604"></a>

## UE::Insights::TimingProfiler::STimersView::AddTimerNodeRecursive

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimersView.h, строка 153 · prototype

```
void UE::Insights::TimingProfiler::STimersView::AddTimerNodeRecursive(FTimerNodePtr InNode,TSet<uint32> & InOutIncludedTimers) const
```

[Разбор связанной реализации](symbols-0981.md#sym-980531)

<a id="sym-980605"></a>

## UE::Insights::TimingProfiler::STimersView::ContextMenu_ExportTimingEventsSelection_CanExecute

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimersView.h, строка 155 · prototype

```
bool UE::Insights::TimingProfiler::STimersView::ContextMenu_ExportTimingEventsSelection_CanExecute() const
```

[Разбор связанной реализации](symbols-0981.md#sym-980530)

<a id="sym-980606"></a>

## UE::Insights::TimingProfiler::STimersView::ContextMenu_ExportTimingEventsSelection_Execute

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimersView.h, строка 156 · prototype

```
void UE::Insights::TimingProfiler::STimersView::ContextMenu_ExportTimingEventsSelection_Execute() const
```

[Разбор связанной реализации](symbols-0981.md#sym-980532)

<a id="sym-980607"></a>

## UE::Insights::TimingProfiler::STimersView::ContextMenu_ExportTimingEvents_CanExecute

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimersView.h, строка 158 · prototype

```
bool UE::Insights::TimingProfiler::STimersView::ContextMenu_ExportTimingEvents_CanExecute() const
```

[Разбор связанной реализации](symbols-0981.md#sym-980536)

<a id="sym-980608"></a>

## UE::Insights::TimingProfiler::STimersView::ContextMenu_ExportTimingEvents_Execute

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimersView.h, строка 159 · prototype

```
void UE::Insights::TimingProfiler::STimersView::ContextMenu_ExportTimingEvents_Execute() const
```

[Разбор связанной реализации](symbols-0981.md#sym-980537)

<a id="sym-980609"></a>

## UE::Insights::TimingProfiler::STimersView::ContextMenu_ExportThreads_CanExecute

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimersView.h, строка 161 · prototype

```
bool UE::Insights::TimingProfiler::STimersView::ContextMenu_ExportThreads_CanExecute() const
```

[Разбор связанной реализации](symbols-0981.md#sym-980538)

<a id="sym-980610"></a>

## UE::Insights::TimingProfiler::STimersView::ContextMenu_ExportThreads_Execute

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimersView.h, строка 162 · prototype

```
void UE::Insights::TimingProfiler::STimersView::ContextMenu_ExportThreads_Execute() const
```

[Разбор связанной реализации](symbols-0981.md#sym-980539)

<a id="sym-980611"></a>

## UE::Insights::TimingProfiler::STimersView::ContextMenu_ExportTimers_CanExecute

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimersView.h, строка 164 · prototype

```
bool UE::Insights::TimingProfiler::STimersView::ContextMenu_ExportTimers_CanExecute() const
```

[Разбор связанной реализации](symbols-0981.md#sym-980540)

<a id="sym-980612"></a>

## UE::Insights::TimingProfiler::STimersView::ContextMenu_ExportTimers_Execute

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimersView.h, строка 165 · prototype

```
void UE::Insights::TimingProfiler::STimersView::ContextMenu_ExportTimers_Execute() const
```

[Разбор связанной реализации](symbols-0981.md#sym-980541)

<a id="sym-980613"></a>

## UE::Insights::TimingProfiler::STimersView::OpenSaveTextFileDialog

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimersView.h, строка 167 · prototype

```
bool UE::Insights::TimingProfiler::STimersView::OpenSaveTextFileDialog(const FString & InDialogTitle,const FString & InDefaultFile,FString & OutFilename) const
```

[Разбор связанной реализации](symbols-0981.md#sym-980542)

<a id="sym-980614"></a>

## UE::Insights::TimingProfiler::STimersView::OpenExportFile

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimersView.h, строка 168 · prototype

```
class:IFileHandle * UE::Insights::TimingProfiler::STimersView::OpenExportFile(const TCHAR * InFilename) const
```

[Разбор связанной реализации](symbols-0981.md#sym-980543)

<a id="sym-980615"></a>

## UE::Insights::TimingProfiler::STimersView::ContextMenu_OpenSource_CanExecute

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimersView.h, строка 173 · prototype

```
bool UE::Insights::TimingProfiler::STimersView::ContextMenu_OpenSource_CanExecute() const
```

[Разбор связанной реализации](symbols-0981.md#sym-980544)

<a id="sym-980616"></a>

## UE::Insights::TimingProfiler::STimersView::ContextMenu_OpenSource_Execute

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimersView.h, строка 174 · prototype

```
void UE::Insights::TimingProfiler::STimersView::ContextMenu_OpenSource_Execute() const
```

[Разбор связанной реализации](symbols-0981.md#sym-980545)

<a id="sym-980617"></a>

## UE::Insights::TimingProfiler::STimersView::OpenSourceFileInIDE

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimersView.h, строка 176 · prototype

```
void UE::Insights::TimingProfiler::STimersView::OpenSourceFileInIDE(FTimerNodePtr InNode) const
```

[Разбор связанной реализации](symbols-0981.md#sym-980546)

<a id="sym-980618"></a>

## UE::Insights::TimingProfiler::STimersView::ContextMenu_GenerateNewColor_CanExecute

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimersView.h, строка 181 · prototype

```
bool UE::Insights::TimingProfiler::STimersView::ContextMenu_GenerateNewColor_CanExecute() const
```

[Разбор связанной реализации](symbols-0981.md#sym-980547)

<a id="sym-980619"></a>

## UE::Insights::TimingProfiler::STimersView::ContextMenu_GenerateNewColor_Execute

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimersView.h, строка 182 · prototype

```
void UE::Insights::TimingProfiler::STimersView::ContextMenu_GenerateNewColor_Execute() const
```

[Разбор связанной реализации](symbols-0981.md#sym-980548)

<a id="sym-980620"></a>

## UE::Insights::TimingProfiler::STimersView::ContextMenu_EditColor_CanExecute

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimersView.h, строка 184 · prototype

```
bool UE::Insights::TimingProfiler::STimersView::ContextMenu_EditColor_CanExecute() const
```

[Разбор связанной реализации](symbols-0981.md#sym-980551)

<a id="sym-980621"></a>

## UE::Insights::TimingProfiler::STimersView::ContextMenu_EditColor_Execute

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimersView.h, строка 185 · prototype

```
void UE::Insights::TimingProfiler::STimersView::ContextMenu_EditColor_Execute()
```

[Разбор связанной реализации](symbols-0981.md#sym-980552)

<a id="sym-980622"></a>

## UE::Insights::TimingProfiler::STimersView::SetColorToNode

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimersView.h, строка 187 · prototype

```
void UE::Insights::TimingProfiler::STimersView::SetColorToNode(FTimerNode & TimerNode,FLinearColor CustomColor) const
```

[Разбор связанной реализации](symbols-0981.md#sym-980549)

<a id="sym-980623"></a>

## UE::Insights::TimingProfiler::STimersView::SetRandomColorToNode

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimersView.h, строка 188 · prototype

```
void UE::Insights::TimingProfiler::STimersView::SetRandomColorToNode(FTimerNode & TimerNode) const
```

[Разбор связанной реализации](symbols-0981.md#sym-980550)

<a id="sym-980624"></a>

## UE::Insights::TimingProfiler::STimersView::GetEditableColor

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimersView.h, строка 190 · prototype

```
FLinearColor UE::Insights::TimingProfiler::STimersView::GetEditableColor() const
```

[Разбор связанной реализации](symbols-0981.md#sym-980553)

<a id="sym-980625"></a>

## UE::Insights::TimingProfiler::STimersView::SetEditableColor

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimersView.h, строка 191 · prototype

```
void UE::Insights::TimingProfiler::STimersView::SetEditableColor(FLinearColor NewColor)
```

[Разбор связанной реализации](symbols-0981.md#sym-980554)

<a id="sym-980626"></a>

## UE::Insights::TimingProfiler::STimersView::ColorPickerCancelled

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimersView.h, строка 192 · prototype

```
void UE::Insights::TimingProfiler::STimersView::ColorPickerCancelled(FLinearColor OriginalColor)
```

[Разбор связанной реализации](symbols-0981.md#sym-980555)

<a id="sym-980627"></a>

## UE::Insights::TimingProfiler::STimersView::TreeView_BuildPlotTimerMenu

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimersView.h, строка 197 · prototype

```
void UE::Insights::TimingProfiler::STimersView::TreeView_BuildPlotTimerMenu(FMenuBuilder & MenuBuilder)
```

[Разбор связанной реализации](symbols-0981.md#sym-980414)

<a id="sym-980628"></a>

## UE::Insights::TimingProfiler::STimersView::TreeView_FindMenu

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimersView.h, строка 202 · prototype

```
void UE::Insights::TimingProfiler::STimersView::TreeView_FindMenu(FMenuBuilder & MenuBuilder)
```

[Разбор связанной реализации](symbols-0981.md#sym-980417)

<a id="sym-980629"></a>

## UE::Insights::TimingProfiler::STimersView::ContextMenu_FindInstance_CanExecute

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimersView.h, строка 204 · prototype

```
bool UE::Insights::TimingProfiler::STimersView::ContextMenu_FindInstance_CanExecute() const
```

[Разбор связанной реализации](symbols-0981.md#sym-980556)

<a id="sym-980630"></a>

## UE::Insights::TimingProfiler::STimersView::ContextMenu_FindInstance_Execute

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimersView.h, строка 205 · prototype

```
void UE::Insights::TimingProfiler::STimersView::ContextMenu_FindInstance_Execute(ESelectEventType EventType) const
```

[Разбор связанной реализации](symbols-0981.md#sym-980557)

<a id="sym-980631"></a>

## UE::Insights::TimingProfiler::STimersView::ContextMenu_FindInstanceInSelection_CanExecute

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimersView.h, строка 207 · prototype

```
bool UE::Insights::TimingProfiler::STimersView::ContextMenu_FindInstanceInSelection_CanExecute() const
```

[Разбор связанной реализации](symbols-0981.md#sym-980558)

<a id="sym-980632"></a>

## UE::Insights::TimingProfiler::STimersView::ContextMenu_FindInstanceInSelection_Execute

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimersView.h, строка 208 · prototype

```
void UE::Insights::TimingProfiler::STimersView::ContextMenu_FindInstanceInSelection_Execute(ESelectEventType EventType) const
```

[Разбор связанной реализации](symbols-0981.md#sym-980559)

<a id="sym-980633"></a>

## UE::Insights::TimingProfiler::STimersView::TreeView_BuildSettingsMenu

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimersView.h, строка 213 · prototype

```
void UE::Insights::TimingProfiler::STimersView::TreeView_BuildSettingsMenu(FMenuBuilder & MenuBuilder)
```

[Разбор связанной реализации](symbols-0981.md#sym-980418)

<a id="sym-980634"></a>

## UE::Insights::TimingProfiler::STimersView::InitializeAndShowHeaderColumns

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimersView.h, строка 218 · prototype

```
void UE::Insights::TimingProfiler::STimersView::InitializeAndShowHeaderColumns()
```

[Разбор связанной реализации](symbols-0981.md#sym-980423)

<a id="sym-980635"></a>

## UE::Insights::TimingProfiler::STimersView::GetColumnHeaderText

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimersView.h, строка 220 · prototype

```
FText UE::Insights::TimingProfiler::STimersView::GetColumnHeaderText(const FName ColumnId) const
```

[Разбор связанной реализации](symbols-0981.md#sym-980424)

<a id="sym-980636"></a>

## UE::Insights::TimingProfiler::STimersView::TreeViewHeaderRow_GenerateColumnMenu

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimersView.h, строка 222 · prototype

```
TSharedRef<SWidget> UE::Insights::TimingProfiler::STimersView::TreeViewHeaderRow_GenerateColumnMenu(const FTableColumn & Column)
```

[Разбор связанной реализации](symbols-0981.md#sym-980425)

<a id="sym-980637"></a>

## UE::Insights::TimingProfiler::STimersView::TreeView_Refresh

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimersView.h, строка 227 · prototype

```
void UE::Insights::TimingProfiler::STimersView::TreeView_Refresh()
```

[Разбор связанной реализации](symbols-0981.md#sym-980437)

<a id="sym-980638"></a>

## UE::Insights::TimingProfiler::STimersView::TreeView_OnGetChildren

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimersView.h, строка 234 · prototype

```
void UE::Insights::TimingProfiler::STimersView::TreeView_OnGetChildren(FTimerNodePtr InParent,TArray<FTimerNodePtr> & OutChildren)
```

[Разбор связанной реализации](symbols-0981.md#sym-980440)

Комментарий исходника

```
Called by STreeView to retrieves the children for the specified parent item.
@param InParent    - The parent node to retrieve the children from.
@param OutChildren - List of children for the parent node.
```

<a id="sym-980639"></a>

## UE::Insights::TimingProfiler::STimersView::TreeView_OnSelectionChanged

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimersView.h, строка 237 · prototype

```
void UE::Insights::TimingProfiler::STimersView::TreeView_OnSelectionChanged(FTimerNodePtr SelectedItem,ESelectInfo::Type SelectInfo)
```

[Разбор связанной реализации](symbols-0981.md#sym-980438)

Комментарий исходника

```
Called by STreeView when selection has changed.
```

<a id="sym-980640"></a>

## UE::Insights::TimingProfiler::STimersView::GetSingleSelectedTimerNode

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimersView.h, строка 239 · prototype

```
FTimerNodePtr UE::Insights::TimingProfiler::STimersView::GetSingleSelectedTimerNode() const
```

[Разбор связанной реализации](symbols-0981.md#sym-980439)

<a id="sym-980641"></a>

## UE::Insights::TimingProfiler::STimersView::TreeView_OnMouseButtonDoubleClick

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimersView.h, строка 242 · prototype

```
void UE::Insights::TimingProfiler::STimersView::TreeView_OnMouseButtonDoubleClick(FTimerNodePtr TreeNode)
```

[Разбор связанной реализации](symbols-0981.md#sym-980441)

Комментарий исходника

```
Called by STreeView when a tree item is double clicked.
```

<a id="sym-980642"></a>

## UE::Insights::TimingProfiler::STimersView::TreeView_OnGenerateRow

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimersView.h, строка 248 · prototype

```
TSharedRef<ITableRow> UE::Insights::TimingProfiler::STimersView::TreeView_OnGenerateRow(FTimerNodePtr TreeNode,const TSharedRef<STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-0981.md#sym-980442)

Комментарий исходника

```
Called by STreeView to generate a table row for the specified item.
```

<a id="sym-980643"></a>

## UE::Insights::TimingProfiler::STimersView::TableRow_ShouldBeEnabled

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimersView.h, строка 250 · prototype

```
bool UE::Insights::TimingProfiler::STimersView::TableRow_ShouldBeEnabled(FTimerNodePtr NodePtr) const
```

[Разбор связанной реализации](symbols-0981.md#sym-980443)

<a id="sym-980644"></a>

## UE::Insights::TimingProfiler::STimersView::TableRow_SetHoveredCell

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimersView.h, строка 252 · prototype

```
void UE::Insights::TimingProfiler::STimersView::TableRow_SetHoveredCell(TSharedPtr<FTable> TablePtr,TSharedPtr<FTableColumn> ColumnPtr,FTimerNodePtr NodePtr)
```

[Разбор связанной реализации](symbols-0981.md#sym-980444)

<a id="sym-980645"></a>

## UE::Insights::TimingProfiler::STimersView::TableRow_GetColumnOutlineHAlignment

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimersView.h, строка 253 · prototype

```
EHorizontalAlignment UE::Insights::TimingProfiler::STimersView::TableRow_GetColumnOutlineHAlignment(const FName ColumnId) const
```

[Разбор связанной реализации](symbols-0981.md#sym-980445)

<a id="sym-980646"></a>

## UE::Insights::TimingProfiler::STimersView::TableRow_GetHighlightText

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimersView.h, строка 255 · prototype

```
FText UE::Insights::TimingProfiler::STimersView::TableRow_GetHighlightText() const
```

[Разбор связанной реализации](symbols-0981.md#sym-980446)

<a id="sym-980647"></a>

## UE::Insights::TimingProfiler::STimersView::ApplyFiltering

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimersView.h, строка 261 · prototype

```
void UE::Insights::TimingProfiler::STimersView::ApplyFiltering()
```

[Разбор связанной реализации](symbols-0981.md#sym-980429)

Комментарий исходника

```
Populates the group and stat tree with items based on the current data.
```

<a id="sym-980648"></a>

## UE::Insights::TimingProfiler::STimersView::FilterOutZeroCountTimers_OnCheckStateChanged

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimersView.h, строка 263 · prototype

```
void UE::Insights::TimingProfiler::STimersView::FilterOutZeroCountTimers_OnCheckStateChanged(ECheckBoxState NewRadioState)
```

[Разбор связанной реализации](symbols-0981.md#sym-980433)

<a id="sym-980649"></a>

## UE::Insights::TimingProfiler::STimersView::FilterOutZeroCountTimers_IsChecked

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimersView.h, строка 264 · prototype

```
ECheckBoxState UE::Insights::TimingProfiler::STimersView::FilterOutZeroCountTimers_IsChecked() const
```

[Разбор связанной реализации](symbols-0981.md#sym-980434)

<a id="sym-980650"></a>

## UE::Insights::TimingProfiler::STimersView::GetToggleButtonForTimerType

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimersView.h, строка 266 · prototype

```
TSharedRef<SWidget> UE::Insights::TimingProfiler::STimersView::GetToggleButtonForTimerType(const ETimerNodeType InNodeType)
```

[Разбор связанной реализации](symbols-0981.md#sym-980431)

<a id="sym-980651"></a>

## UE::Insights::TimingProfiler::STimersView::FilterByTimerType_OnCheckStateChanged

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimersView.h, строка 267 · prototype

```
void UE::Insights::TimingProfiler::STimersView::FilterByTimerType_OnCheckStateChanged(ECheckBoxState NewRadioState,const ETimerNodeType InNodeType)
```

[Разбор связанной реализации](symbols-0981.md#sym-980435)

<a id="sym-980652"></a>

## UE::Insights::TimingProfiler::STimersView::FilterByTimerType_IsChecked

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimersView.h, строка 268 · prototype

```
ECheckBoxState UE::Insights::TimingProfiler::STimersView::FilterByTimerType_IsChecked(const ETimerNodeType InNodeType) const
```

[Разбор связанной реализации](symbols-0981.md#sym-980436)

<a id="sym-980653"></a>

## UE::Insights::TimingProfiler::STimersView::SearchBox_IsEnabled

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimersView.h, строка 270 · prototype

```
bool UE::Insights::TimingProfiler::STimersView::SearchBox_IsEnabled() const
```

[Разбор связанной реализации](symbols-0981.md#sym-980451)

<a id="sym-980654"></a>

## UE::Insights::TimingProfiler::STimersView::SearchBox_OnTextChanged

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimersView.h, строка 271 · prototype

```
void UE::Insights::TimingProfiler::STimersView::SearchBox_OnTextChanged(const FText & InFilterText)
```

[Разбор связанной реализации](symbols-0981.md#sym-980447)

<a id="sym-980655"></a>

## UE::Insights::TimingProfiler::STimersView::GetMinimumThreadRatio

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimersView.h, строка 276 · prototype

```
double UE::Insights::TimingProfiler::STimersView::GetMinimumThreadRatio() const
```

[Разбор связанной реализации](symbols-0981.md#sym-980448)

<a id="sym-980656"></a>

## UE::Insights::TimingProfiler::STimersView::GetThreadRatio

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimersView.h, строка 277 · prototype

```
FText UE::Insights::TimingProfiler::STimersView::GetThreadRatio() const
```

[Разбор связанной реализации](symbols-0981.md#sym-980449)

<a id="sym-980657"></a>

## UE::Insights::TimingProfiler::STimersView::OnThreadRatioCommited

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimersView.h, строка 278 · prototype

```
void UE::Insights::TimingProfiler::STimersView::OnThreadRatioCommited(double InNewValue)
```

[Разбор связанной реализации](symbols-0981.md#sym-980450)

<a id="sym-980658"></a>

## UE::Insights::TimingProfiler::STimersView::CreateGroups

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimersView.h, строка 283 · prototype

```
void UE::Insights::TimingProfiler::STimersView::CreateGroups()
```

[Разбор связанной реализации](symbols-0981.md#sym-980452)

<a id="sym-980659"></a>

## UE::Insights::TimingProfiler::STimersView::CreateGroupByOptionsSources

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimersView.h, строка 284 · prototype

```
void UE::Insights::TimingProfiler::STimersView::CreateGroupByOptionsSources()
```

[Разбор связанной реализации](symbols-0981.md#sym-980457)

<a id="sym-980660"></a>

## UE::Insights::TimingProfiler::STimersView::GroupBy_OnSelectionChanged

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimersView.h, строка 286 · prototype

```
void UE::Insights::TimingProfiler::STimersView::GroupBy_OnSelectionChanged(TSharedPtr<ETimerGroupingMode> NewGroupingMode,ESelectInfo::Type SelectInfo)
```

[Разбор связанной реализации](symbols-0981.md#sym-980459)

<a id="sym-980661"></a>

## UE::Insights::TimingProfiler::STimersView::GroupBy_OnGenerateWidget

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimersView.h, строка 288 · prototype

```
TSharedRef<SWidget> UE::Insights::TimingProfiler::STimersView::GroupBy_OnGenerateWidget(TSharedPtr<ETimerGroupingMode> InGroupingMode) const
```

[Разбор связанной реализации](symbols-0981.md#sym-980460)

<a id="sym-980662"></a>

## UE::Insights::TimingProfiler::STimersView::GroupBy_GetSelectedText

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimersView.h, строка 290 · prototype

```
FText UE::Insights::TimingProfiler::STimersView::GroupBy_GetSelectedText() const
```

[Разбор связанной реализации](symbols-0981.md#sym-980461)

<a id="sym-980663"></a>

## UE::Insights::TimingProfiler::STimersView::GroupBy_GetSelectedTooltipText

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimersView.h, строка 292 · prototype

```
FText UE::Insights::TimingProfiler::STimersView::GroupBy_GetSelectedTooltipText() const
```

[Разбор связанной реализации](symbols-0981.md#sym-980462)

<a id="sym-980664"></a>

## UE::Insights::TimingProfiler::STimersView::CreateModeOptionsSources

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimersView.h, строка 297 · prototype

```
void UE::Insights::TimingProfiler::STimersView::CreateModeOptionsSources()
```

[Разбор связанной реализации](symbols-0981.md#sym-980463)

<a id="sym-980665"></a>

## UE::Insights::TimingProfiler::STimersView::Mode_OnSelectionChanged

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimersView.h, строка 298 · prototype

```
void UE::Insights::TimingProfiler::STimersView::Mode_OnSelectionChanged(TSharedPtr<ETimerAggregationMode> InAggregationMode,ESelectInfo::Type SelectInfo)
```

[Разбор связанной реализации](symbols-0981.md#sym-980464)

<a id="sym-980666"></a>

## UE::Insights::TimingProfiler::STimersView::Mode_OnGenerateWidget

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimersView.h, строка 299 · prototype

```
TSharedRef<SWidget> UE::Insights::TimingProfiler::STimersView::Mode_OnGenerateWidget(TSharedPtr<ETimerAggregationMode> InAggregationMode) const
```

[Разбор связанной реализации](symbols-0981.md#sym-980465)

<a id="sym-980667"></a>

## UE::Insights::TimingProfiler::STimersView::Mode_GetSelectedText

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimersView.h, строка 300 · prototype

```
FText UE::Insights::TimingProfiler::STimersView::Mode_GetSelectedText() const
```

[Разбор связанной реализации](symbols-0981.md#sym-980466)

<a id="sym-980668"></a>

## UE::Insights::TimingProfiler::STimersView::Mode_GetText

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimersView.h, строка 301 · prototype

```
FText UE::Insights::TimingProfiler::STimersView::Mode_GetText(ETimerAggregationMode InAggregationMode) const
```

[Разбор связанной реализации](symbols-0981.md#sym-980467)

<a id="sym-980669"></a>

## UE::Insights::TimingProfiler::STimersView::Mode_GetSelectedTooltipText

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimersView.h, строка 302 · prototype

```
FText UE::Insights::TimingProfiler::STimersView::Mode_GetSelectedTooltipText() const
```

[Разбор связанной реализации](symbols-0981.md#sym-980468)

<a id="sym-980670"></a>

## UE::Insights::TimingProfiler::STimersView::Mode_GetTooltipText

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimersView.h, строка 303 · prototype

```
FText UE::Insights::TimingProfiler::STimersView::Mode_GetTooltipText(ETimerAggregationMode InAggregationMode) const
```

[Разбор связанной реализации](symbols-0981.md#sym-980469)

<a id="sym-980671"></a>

## UE::Insights::TimingProfiler::STimersView::GetDefaultColumnBeingSorted

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimersView.h, строка 308 · prototype

```
const FName UE::Insights::TimingProfiler::STimersView::GetDefaultColumnBeingSorted()
```

[Разбор связанной реализации](symbols-0981.md#sym-980470)

<a id="sym-980672"></a>

## UE::Insights::TimingProfiler::STimersView::GetDefaultColumnSortMode

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimersView.h, строка 309 · prototype

```
const EColumnSortMode::Type UE::Insights::TimingProfiler::STimersView::GetDefaultColumnSortMode()
```

[Разбор связанной реализации](symbols-0981.md#sym-980471)

<a id="sym-980673"></a>

## UE::Insights::TimingProfiler::STimersView::CreateSortings

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimersView.h, строка 311 · prototype

```
void UE::Insights::TimingProfiler::STimersView::CreateSortings()
```

[Разбор связанной реализации](symbols-0981.md#sym-980472)

<a id="sym-980674"></a>

## UE::Insights::TimingProfiler::STimersView::UpdateCurrentSortingByColumn

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimersView.h, строка 313 · prototype

```
void UE::Insights::TimingProfiler::STimersView::UpdateCurrentSortingByColumn()
```

[Разбор связанной реализации](symbols-0981.md#sym-980473)

<a id="sym-980675"></a>

## UE::Insights::TimingProfiler::STimersView::SortTreeNodes

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimersView.h, строка 314 · prototype

```
void UE::Insights::TimingProfiler::STimersView::SortTreeNodes()
```

[Разбор связанной реализации](symbols-0981.md#sym-980474)

<a id="sym-980676"></a>

## UE::Insights::TimingProfiler::STimersView::SortTreeNodesRec

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimersView.h, строка 315 · prototype

```
void UE::Insights::TimingProfiler::STimersView::SortTreeNodesRec(FTimerNode & Node,const ITableCellValueSorter & Sorter)
```

[Разбор связанной реализации](symbols-0981.md#sym-980475)

<a id="sym-980677"></a>

## UE::Insights::TimingProfiler::STimersView::GetSortModeForColumn

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimersView.h, строка 317 · prototype

```
EColumnSortMode::Type UE::Insights::TimingProfiler::STimersView::GetSortModeForColumn(const FName ColumnId) const
```

[Разбор связанной реализации](symbols-0981.md#sym-980476)

<a id="sym-980678"></a>

## UE::Insights::TimingProfiler::STimersView::SetSortModeForColumn

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimersView.h, строка 318 · prototype

```
void UE::Insights::TimingProfiler::STimersView::SetSortModeForColumn(const FName & ColumnId,EColumnSortMode::Type SortMode)
```

[Разбор связанной реализации](symbols-0981.md#sym-980477)

<a id="sym-980679"></a>

## UE::Insights::TimingProfiler::STimersView::OnSortModeChanged

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimersView.h, строка 319 · prototype

```
void UE::Insights::TimingProfiler::STimersView::OnSortModeChanged(const EColumnSortPriority::Type SortPriority,const FName & ColumnId,const EColumnSortMode::Type SortMode)
```

[Разбор связанной реализации](symbols-0981.md#sym-980478)

<a id="sym-980680"></a>

## UE::Insights::TimingProfiler::STimersView::HeaderMenu_SortMode_IsChecked

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimersView.h, строка 325 · prototype

```
bool UE::Insights::TimingProfiler::STimersView::HeaderMenu_SortMode_IsChecked(const FName ColumnId,const EColumnSortMode::Type InSortMode)
```

[Разбор связанной реализации](symbols-0981.md#sym-980479)

Комментарий исходника

```
SortMode (HeaderMenu)
```

<a id="sym-980681"></a>

## UE::Insights::TimingProfiler::STimersView::HeaderMenu_SortMode_CanExecute

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimersView.h, строка 326 · prototype

```
bool UE::Insights::TimingProfiler::STimersView::HeaderMenu_SortMode_CanExecute(const FName ColumnId,const EColumnSortMode::Type InSortMode) const
```

[Разбор связанной реализации](symbols-0981.md#sym-980480)

<a id="sym-980682"></a>

## UE::Insights::TimingProfiler::STimersView::HeaderMenu_SortMode_Execute

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimersView.h, строка 327 · prototype

```
void UE::Insights::TimingProfiler::STimersView::HeaderMenu_SortMode_Execute(const FName ColumnId,const EColumnSortMode::Type InSortMode)
```

[Разбор связанной реализации](symbols-0981.md#sym-980481)

<a id="sym-980683"></a>

## UE::Insights::TimingProfiler::STimersView::ContextMenu_SortMode_IsChecked

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimersView.h, строка 330 · prototype

```
bool UE::Insights::TimingProfiler::STimersView::ContextMenu_SortMode_IsChecked(const EColumnSortMode::Type InSortMode)
```

[Разбор связанной реализации](symbols-0981.md#sym-980482)

Комментарий исходника

```
SortMode (ContextMenu)
```

<a id="sym-980684"></a>

## UE::Insights::TimingProfiler::STimersView::ContextMenu_SortMode_CanExecute

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimersView.h, строка 331 · prototype

```
bool UE::Insights::TimingProfiler::STimersView::ContextMenu_SortMode_CanExecute(const EColumnSortMode::Type InSortMode) const
```

[Разбор связанной реализации](symbols-0981.md#sym-980483)

<a id="sym-980685"></a>

## UE::Insights::TimingProfiler::STimersView::ContextMenu_SortMode_Execute

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimersView.h, строка 332 · prototype

```
void UE::Insights::TimingProfiler::STimersView::ContextMenu_SortMode_Execute(const EColumnSortMode::Type InSortMode)
```

[Разбор связанной реализации](symbols-0981.md#sym-980484)

<a id="sym-980686"></a>

## UE::Insights::TimingProfiler::STimersView::ContextMenu_SortByColumn_IsChecked

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimersView.h, строка 335 · prototype

```
bool UE::Insights::TimingProfiler::STimersView::ContextMenu_SortByColumn_IsChecked(const FName ColumnId)
```

[Разбор связанной реализации](symbols-0981.md#sym-980485)

Комментарий исходника

```
SortByColumn (ContextMenu)
```

<a id="sym-980687"></a>

## UE::Insights::TimingProfiler::STimersView::ContextMenu_SortByColumn_CanExecute

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimersView.h, строка 336 · prototype

```
bool UE::Insights::TimingProfiler::STimersView::ContextMenu_SortByColumn_CanExecute(const FName ColumnId) const
```

[Разбор связанной реализации](symbols-0981.md#sym-980486)

<a id="sym-980688"></a>

## UE::Insights::TimingProfiler::STimersView::ContextMenu_SortByColumn_Execute

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimersView.h, строка 337 · prototype

```
void UE::Insights::TimingProfiler::STimersView::ContextMenu_SortByColumn_Execute(const FName ColumnId)
```

[Разбор связанной реализации](symbols-0981.md#sym-980487)

<a id="sym-980689"></a>

## UE::Insights::TimingProfiler::STimersView::CanShowColumn

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimersView.h, строка 343 · prototype

```
bool UE::Insights::TimingProfiler::STimersView::CanShowColumn(const FName ColumnId) const
```

[Разбор связанной реализации](symbols-0981.md#sym-980488)

Комментарий исходника

```
ShowColumn
```

<a id="sym-980690"></a>

## UE::Insights::TimingProfiler::STimersView::ShowColumn

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimersView.h, строка 344 · prototype

```
void UE::Insights::TimingProfiler::STimersView::ShowColumn(const FName ColumnId)
```

[Разбор связанной реализации](symbols-0981.md#sym-980489)

<a id="sym-980691"></a>

## UE::Insights::TimingProfiler::STimersView::CanHideColumn

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimersView.h, строка 347 · prototype

```
bool UE::Insights::TimingProfiler::STimersView::CanHideColumn(const FName ColumnId) const
```

[Разбор связанной реализации](symbols-0981.md#sym-980490)

Комментарий исходника

```
HideColumn
```

<a id="sym-980692"></a>

## UE::Insights::TimingProfiler::STimersView::HideColumn

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimersView.h, строка 348 · prototype

```
void UE::Insights::TimingProfiler::STimersView::HideColumn(const FName ColumnId)
```

[Разбор связанной реализации](symbols-0981.md#sym-980491)

<a id="sym-980693"></a>

## UE::Insights::TimingProfiler::STimersView::IsColumnVisible

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimersView.h, строка 351 · prototype

```
bool UE::Insights::TimingProfiler::STimersView::IsColumnVisible(const FName ColumnId) const
```

[Разбор связанной реализации](symbols-0981.md#sym-980492)

Комментарий исходника

```
ToggleColumnVisibility
```

<a id="sym-980694"></a>

## UE::Insights::TimingProfiler::STimersView::CanToggleColumnVisibility

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimersView.h, строка 352 · prototype

```
bool UE::Insights::TimingProfiler::STimersView::CanToggleColumnVisibility(const FName ColumnId) const
```

[Разбор связанной реализации](symbols-0981.md#sym-980493)

<a id="sym-980695"></a>

## UE::Insights::TimingProfiler::STimersView::ToggleColumnVisibility

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimersView.h, строка 353 · prototype

```
void UE::Insights::TimingProfiler::STimersView::ToggleColumnVisibility(const FName ColumnId)
```

[Разбор связанной реализации](symbols-0981.md#sym-980494)

<a id="sym-980696"></a>

## UE::Insights::TimingProfiler::STimersView::ContextMenu_ShowAllColumns_CanExecute

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimersView.h, строка 356 · prototype

```
bool UE::Insights::TimingProfiler::STimersView::ContextMenu_ShowAllColumns_CanExecute() const
```

[Разбор связанной реализации](symbols-0981.md#sym-980495)

Комментарий исходника

```
ShowAllColumns (ContextMenu)
```

<a id="sym-980697"></a>

## UE::Insights::TimingProfiler::STimersView::ContextMenu_ShowAllColumns_Execute

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimersView.h, строка 357 · prototype

```
void UE::Insights::TimingProfiler::STimersView::ContextMenu_ShowAllColumns_Execute()
```

[Разбор связанной реализации](symbols-0981.md#sym-980496)

<a id="sym-980698"></a>

## UE::Insights::TimingProfiler::STimersView::ContextMenu_ShowMinMaxMedColumns_CanExecute

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimersView.h, строка 360 · prototype

```
bool UE::Insights::TimingProfiler::STimersView::ContextMenu_ShowMinMaxMedColumns_CanExecute() const
```

[Разбор связанной реализации](symbols-0981.md#sym-980497)

Комментарий исходника

```
MinMaxMedColumns (ContextMenu)
```

<a id="sym-980699"></a>

## UE::Insights::TimingProfiler::STimersView::ContextMenu_ShowMinMaxMedColumns_Execute

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimersView.h, строка 361 · prototype

```
void UE::Insights::TimingProfiler::STimersView::ContextMenu_ShowMinMaxMedColumns_Execute()
```

[Разбор связанной реализации](symbols-0981.md#sym-980498)

<a id="sym-980700"></a>

## UE::Insights::TimingProfiler::STimersView::ContextMenu_ResetColumns_CanExecute

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimersView.h, строка 364 · prototype

```
bool UE::Insights::TimingProfiler::STimersView::ContextMenu_ResetColumns_CanExecute() const
```

[Разбор связанной реализации](symbols-0981.md#sym-980499)

Комментарий исходника

```
ResetColumns (ContextMenu)
```

<a id="sym-980701"></a>

## UE::Insights::TimingProfiler::STimersView::ContextMenu_ResetColumns_Execute

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimersView.h, строка 365 · prototype

```
void UE::Insights::TimingProfiler::STimersView::ContextMenu_ResetColumns_Execute()
```

[Разбор связанной реализации](symbols-0981.md#sym-980500)

<a id="sym-980702"></a>

## UE::Insights::TimingProfiler::STimersView::ToggleTimingViewEventFilter

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimersView.h, строка 370 · prototype

```
void UE::Insights::TimingProfiler::STimersView::ToggleTimingViewEventFilter(FTimerNodePtr TimerNode) const
```

[Разбор связанной реализации](symbols-0981.md#sym-980512)

<a id="sym-980703"></a>

## UE::Insights::TimingProfiler::STimersView::GetTimingViewMainGraphTrack

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimersView.h, строка 375 · prototype

```
TSharedPtr<FTimingGraphTrack> UE::Insights::TimingProfiler::STimersView::GetTimingViewMainGraphTrack() const
```

[Разбор связанной реализации](symbols-0981.md#sym-980513)

<a id="sym-980704"></a>

## UE::Insights::TimingProfiler::STimersView::GetFrameTrack

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimersView.h, строка 376 · prototype

```
TSharedPtr<SFrameTrack> UE::Insights::TimingProfiler::STimersView::GetFrameTrack() const
```

[Разбор связанной реализации](symbols-0981.md#sym-980514)

<a id="sym-980705"></a>

## UE::Insights::TimingProfiler::STimersView::ToggleGraphInstanceSeries

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimersView.h, строка 378 · prototype

```
void UE::Insights::TimingProfiler::STimersView::ToggleGraphInstanceSeries(TSharedRef<FTimingGraphTrack> GraphTrack,FTimerNodeRef NodePtr) const
```

[Разбор связанной реализации](symbols-0981.md#sym-980516)

<a id="sym-980706"></a>

## UE::Insights::TimingProfiler::STimersView::IsInstanceSeriesInTimingViewMainGraph

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimersView.h, строка 379 · prototype

```
bool UE::Insights::TimingProfiler::STimersView::IsInstanceSeriesInTimingViewMainGraph(FTimerNodePtr TimerNode) const
```

[Разбор связанной реализации](symbols-0981.md#sym-980517)

<a id="sym-980707"></a>

## UE::Insights::TimingProfiler::STimersView::ToggleTimingViewMainGraphEventInstanceSeries

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimersView.h, строка 380 · prototype

```
void UE::Insights::TimingProfiler::STimersView::ToggleTimingViewMainGraphEventInstanceSeries(FTimerNodePtr TimerNode) const
```

[Разбор связанной реализации](symbols-0981.md#sym-980518)

<a id="sym-980708"></a>

## UE::Insights::TimingProfiler::STimersView::ToggleGraphFrameStatsSeries

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimersView.h, строка 382 · prototype

```
void UE::Insights::TimingProfiler::STimersView::ToggleGraphFrameStatsSeries(TSharedRef<FTimingGraphTrack> GraphTrack,FTimerNodeRef NodePtr,ETraceFrameType FrameType) const
```

[Разбор связанной реализации](symbols-0981.md#sym-980519)

<a id="sym-980709"></a>

## UE::Insights::TimingProfiler::STimersView::IsFrameStatsSeriesInTimingViewMainGraph

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimersView.h, строка 383 · prototype

```
bool UE::Insights::TimingProfiler::STimersView::IsFrameStatsSeriesInTimingViewMainGraph(FTimerNodePtr TimerNode,ETraceFrameType FrameType) const
```

[Разбор связанной реализации](symbols-0981.md#sym-980520)

<a id="sym-980710"></a>

## UE::Insights::TimingProfiler::STimersView::ToggleTimingViewMainGraphEventFrameStatsSeries

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimersView.h, строка 384 · prototype

```
void UE::Insights::TimingProfiler::STimersView::ToggleTimingViewMainGraphEventFrameStatsSeries(FTimerNodePtr TimerNode,ETraceFrameType FrameType) const
```

[Разбор связанной реализации](symbols-0981.md#sym-980521)

<a id="sym-980711"></a>

## UE::Insights::TimingProfiler::STimersView::IsSeriesInFrameTrack

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimersView.h, строка 386 · prototype

```
bool UE::Insights::TimingProfiler::STimersView::IsSeriesInFrameTrack(FTimerNodePtr TimerNode,ETraceFrameType FrameType) const
```

[Разбор связанной реализации](symbols-0981.md#sym-980522)

<a id="sym-980712"></a>

## UE::Insights::TimingProfiler::STimersView::ToggleFrameTrackSeries

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimersView.h, строка 387 · prototype

```
void UE::Insights::TimingProfiler::STimersView::ToggleFrameTrackSeries(FTimerNodePtr TimerNode,ETraceFrameType FrameType) const
```

[Разбор связанной реализации](symbols-0981.md#sym-980523)

<a id="sym-980713"></a>

## UE::Insights::TimingProfiler::STimersView::Tick

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimersView.h, строка 398 · prototype

```
void UE::Insights::TimingProfiler::STimersView::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-0981.md#sym-980502)

Комментарий исходника

```
Ticks this widget.  Override in derived classes, but always call the parent implementation.

@param  AllottedGeometry The space allotted for this widget
@param  InCurrentTime  Current absolute real time
@param  InDeltaTime  Real time passed since last tick
```

<a id="sym-980714"></a>

## UE::Insights::TimingProfiler::STimersView::SaveSettings

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimersView.h, строка 400 · prototype

```
void UE::Insights::TimingProfiler::STimersView::SaveSettings()
```

[Разбор связанной реализации](symbols-0981.md#sym-980561)

<a id="sym-980715"></a>

## UE::Insights::TimingProfiler::STimersView::SaveVisibleColumnsSettings

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimersView.h, строка 401 · prototype

```
void UE::Insights::TimingProfiler::STimersView::SaveVisibleColumnsSettings()
```

[Разбор связанной реализации](symbols-0981.md#sym-980560)

<a id="sym-980716"></a>

## UE::Insights::TimingProfiler::STimersView::LoadSettings

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimersView.h, строка 402 · prototype

```
void UE::Insights::TimingProfiler::STimersView::LoadSettings()
```

[Разбор связанной реализации](symbols-0981.md#sym-980563)

<a id="sym-980717"></a>

## UE::Insights::TimingProfiler::STimersView::LoadVisibleColumnsSettings

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimersView.h, строка 403 · prototype

```
void UE::Insights::TimingProfiler::STimersView::LoadVisibleColumnsSettings()
```

[Разбор связанной реализации](symbols-0981.md#sym-980562)

<a id="sym-980718"></a>

## UE::Insights::TimingProfiler::STimersView::SetTimingViewFrameType

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimersView.h, строка 405 · prototype

```
void UE::Insights::TimingProfiler::STimersView::SetTimingViewFrameType()
```

[Разбор связанной реализации](symbols-0981.md#sym-980564)

<a id="sym-980719"></a>

## UE::Insights::TimingProfiler::STimersView::SetSourceFileSearchPaths_GetTooltip

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimersView.h, строка 407 · prototype

```
FText UE::Insights::TimingProfiler::STimersView::SetSourceFileSearchPaths_GetTooltip() const
```

[Разбор связанной реализации](symbols-0981.md#sym-980569)

<a id="sym-980720"></a>

## UE::Insights::TimingProfiler::STimersView::SetSourceFileSearchPaths_Execute

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimersView.h, строка 408 · prototype

```
void UE::Insights::TimingProfiler::STimersView::SetSourceFileSearchPaths_Execute()
```

[Разбор связанной реализации](symbols-0981.md#sym-980570)

<a id="sym-980721"></a>

## UE::Insights::TimingProfiler::STimersView::ToggleShowFormatInTimerNames_Execute

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimersView.h, строка 410 · prototype

```
void UE::Insights::TimingProfiler::STimersView::ToggleShowFormatInTimerNames_Execute()
```

[Разбор связанной реализации](symbols-0981.md#sym-980571)

<a id="sym-980722"></a>

## UE::Insights::TimingProfiler::STimersView::GetProfilerWindow

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimersView.h, строка 412 · prototype

```
TSharedPtr<STimingProfilerWindow> UE::Insights::TimingProfiler::STimersView::GetProfilerWindow() const
```

[Разбор связанной реализации](symbols-0981.md#sym-980566)

<a id="sym-980723"></a>

## UE::Insights::TimingProfiler::STimersView::GetTimingView

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimersView.h, строка 413 · prototype

```
TSharedPtr<STimingView> UE::Insights::TimingProfiler::STimersView::GetTimingView() const
```

[Разбор связанной реализации](symbols-0981.md#sym-980567)

<a id="sym-980724"></a>

## UE::Insights::TimingProfiler::STimersViewTooltip::GetTableTooltip

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimersViewTooltip.cpp, строка 42 · function

```
BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION TSharedPtr<SToolTip> UE::Insights::TimingProfiler::STimersViewTooltip::GetTableTooltip(const FTable & Table)
```

AST · строки 42–69

```
44 Объявляет — TSharedPtr<SToolTip> ColumnTooltip = SNew(SToolTip) [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .Padding(2.0f) [ SNew(STextBlock) .Text(Table.GetDisplayName()) .TextStyle(FInsightsStyle::Get(), TEXT("TreeTable.TooltipBold")) ] + SVerticalBox::Slot() .AutoHeight() .Padding(2.0f) [ SNew(STextBlock) .Text(Table.GetDescription()) .TextStyle(FInsightsStyle::Get(), TEXT("TreeTable.Tooltip")) ] ];
68 Возвращает ColumnTooltip
```

<a id="sym-980725"></a>

## UE::Insights::TimingProfiler::STimersViewTooltip::GetColumnTooltip

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimersViewTooltip.cpp, строка 73 · function

```
TSharedPtr<SToolTip> UE::Insights::TimingProfiler::STimersViewTooltip::GetColumnTooltip(const FTableColumn & Column)
```

AST · строки 73–134

```
75 Объявляет — const FTimersTableColumn& TimersColumn = static_cast<const FTimersTableColumn&>(Column);
76 Объявляет — FText InstanceDescription = TimersColumn.GetDescription(ETimerAggregationMode::Instance);
77 Объявляет — FText GameFrameDescription = TimersColumn.GetDescription(ETimerAggregationMode::GameFrame);
78 Объявляет — FText RenderingDescription = TimersColumn.GetDescription(ETimerAggregationMode::RenderingFrame);
80 Объявляет — auto GetDescriptionLambda = [InstanceDescription, GameFrameDescription, RenderingDescription]() { ETimerAggregationMode AggregationMode = ETimerAggregationMode::Instance; TSharedPtr<STimingProfilerWindow> Window = FTimingProfilerManager::Get()->GetProfilerWindow(); if (Window.IsValid()) { TSharedPtr<STimersView> TimersView = Window->GetTimersView(); if (TimersView.IsValid()) { AggregationMode = TimersView->GetAggregationMode(); } } switch (AggregationMode) { case ETimerAggregationMode::Instance: return InstanceDescription; case ETimerAggregationMode::GameFrame: return GameFrameDescription; case ETimerAggregationMode::RenderingFrame: return RenderingDescription; default: ensure(0); } return InstanceDescription; };
109 Объявляет — TSharedPtr<SToolTip> ColumnTooltip = SNew(SToolTip) [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .Padding(2.0f) [ SNew(STextBlock) .Text(Column.GetTitleName()) .TextStyle(FInsightsStyle::Get(), TEXT("TreeTable.TooltipBold")) ] + SVerticalBox::Slot() .AutoHeight() .Padding(2.0f) [ SNew(STextBlock) .Text(TAttribute<FText>::CreateLambda(GetDescriptionLambda)) .TextStyle(FInsightsStyle::Get(), TEXT("TreeTable.Tooltip")) ] ];
133 Возвращает ColumnTooltip
```

<a id="sym-980726"></a>

## UE::Insights::TimingProfiler::STimersViewTooltip::GetColumnTooltip::__anonf29b1c410102

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimersViewTooltip.cpp, строка 81 · function

```
UE::Insights::TimingProfiler::STimersViewTooltip::GetColumnTooltip::__anonf29b1c410102()
```

Лямбда AST · строки 81–107

```
80 Захват лямбды — [InstanceDescription, GameFrameDescription, RenderingDescription]
82 Объявляет — ETimerAggregationMode AggregationMode = ETimerAggregationMode::Instance;
84 Объявляет — TSharedPtr<STimingProfilerWindow> Window = FTimingProfilerManager::Get()->GetProfilerWindow();
85 Если (Window.IsValid())
87   Объявляет — TSharedPtr<STimersView> TimersView = Window->GetTimersView();
88   Если (TimersView.IsValid())
90     Записывает в AggregationMode значение TimersView->GetAggregationMode()
94 Выбор ветви — switch (AggregationMode)
96   Ветка ETimerAggregationMode::Instance
97     Возвращает InstanceDescription
98   Ветка ETimerAggregationMode::GameFrame
99     Возвращает GameFrameDescription
100   Ветка ETimerAggregationMode::RenderingFrame
101     Возвращает RenderingDescription
102   Ветка default
103     Вызывает ensure(0)
106 Возвращает InstanceDescription
```

<a id="sym-980727"></a>

## UE::Insights::TimingProfiler::STimersViewTooltip::GetColumnTooltipForMode

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimersViewTooltip.cpp, строка 138 · function

```
TSharedPtr<SToolTip> UE::Insights::TimingProfiler::STimersViewTooltip::GetColumnTooltipForMode(const FTableColumn & Column,ETimerAggregationMode InAggregationMode)
```

AST · строки 138–168

```
140 Объявляет — const FTimersTableColumn& TimersColumn = static_cast<const FTimersTableColumn&>(Column);
141 Объявляет — FText Description = TimersColumn.GetDescription(InAggregationMode);
143 Объявляет — TSharedPtr<SToolTip> ColumnTooltip = SNew(SToolTip) [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .Padding(2.0f) [ SNew(STextBlock) .Text(Column.GetTitleName()) .TextStyle(FInsightsStyle::Get(), TEXT("TreeTable.TooltipBold")) ] + SVerticalBox::Slot() .AutoHeight() .Padding(2.0f) [ SNew(STextBlock) .Text(Description) .TextStyle(FInsightsStyle::Get(), TEXT("TreeTable.Tooltip")) ] ];
167 Возвращает ColumnTooltip
```

<a id="sym-980728"></a>

## UE::Insights::TimingProfiler::STimersViewTooltip::GetRowTooltip

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimersViewTooltip.cpp, строка 172 · function

```
TSharedPtr<SToolTip> UE::Insights::TimingProfiler::STimersViewTooltip::GetRowTooltip(const TSharedPtr<FTimerNode> TimerNodePtr)
```

AST · строки 172–408

```
174 Объявляет — const TraceServices::FTimingProfilerAggregatedStats& Stats = TimerNodePtr->GetAggregatedStats();
176 Объявляет — const FText InstanceCountText = FText::AsNumber(Stats.InstanceCount);
178 Объявляет — TSharedPtr<SGridPanel> GridPanel;
179 Объявляет — TSharedPtr<SHorizontalBox> HBox;
181 Объявляет — FText SourcePrefix;
182 Объявляет — FText SourceSuffix;
183 Вызывает GetSource(TimerNodePtr, SourcePrefix, SourceSuffix)
185 Объявляет — TSharedPtr<SVerticalBox> SourceWidget = SNew(SVerticalBox);
186 Если (!SourcePrefix.IsEmptyOrWhitespace())
188   Операция — SourceWidget->AddSlot() .AutoHeight() [ SNew(STextBlock) .Text(SourcePrefix) .TextStyle(FInsightsStyle::Get(), TEXT("TreeTable.Tooltip")) .ColorAndOpacity(FSlateColor::UseSubduedForeground()) ]
197 Если (!SourceSuffix.IsEmptyOrWhitespace())
199   Операция — SourceWidget->AddSlot() .AutoHeight() [ SNew(STextBlock) .Text(SourceSuffix) .TextStyle(FInsightsStyle::Get(), TEXT("TreeTable.Tooltip")) .ColorAndOpacity(FSlateColor::UseForeground()) ]
209 Объявляет — TSharedPtr<SToolTip> TableCellTooltip = SNew(SToolTip) [ SAssignNew(HBox, SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .Padding(2.0f) [ SNew(SSeparator) .Orientation(Orient_Horizontal) ] + SVerticalBox::Slot() .AutoHeight() .Padding(2.0f) [ SNew(SGridPanel) // Id: [Id] + SGridPanel::Slot(0, 0) .Padding(2.0f) [ SNew(STextBlock) .Text(LOCTEXT("TT_Id", "Id:")) .TextStyle(FInsightsStyle::Get(), TEXT("TreeTable.TooltipBold")) ] + SGridPanel::Slot(1, 0) .Padding(2.0f) [ SNew(STextBlock) .Text(FText::AsNumber(TimerNodePtr->GetTimerId())) .TextStyle(FInsightsStyle::Get(), TEXT("TreeTable.Tooltip")) ] // Name: [Name] + SGridPanel::Slot(0, 1) .Padding(2.0f) [ SNew(STextBlock) .Text(LOCTEXT("TT_Name", "Name:")) .TextStyle(FInsightsStyle::Get(), TEXT("TreeTable.TooltipBold")) ] + SGridPanel::Slot(1, 1) .Padding(2.0f) [ SNew(STextBlock) .WrapTextAt(1024.0f) .WrappingPolicy(ETextWrappingPolicy::AllowPerCharacterWrapping) .Text(TimerNodePtr->GetDisplayName()) .TextStyle(FInsightsStyle::Get(), TEXT("TreeTable.Tooltip")) ] // Item Type: [Type] + SGridPanel::Slot(0, 2) .Padding(2.0f) [ SNew(STextBlock) .Text(LOCTEXT("TT_Type", "Item Type:")) .TextStyle(FInsightsStyle::Get(), TEXT("TreeTable.TooltipBold")) ] + SGridPanel::Slot(1, 2) .Padding(2.0f) [ SNew(STextBlock) .Text(TimerNodeTypeHelper::ToText(TimerNodePtr->GetType())) .TextStyle(FInsightsStyle::Get(), TEXT("TreeTable.Tooltip")) ] // Source: [Source] + SGridPanel::Slot(0, 3) .Padding(2.0f) [ SNew(STextBlock) .Text(LOCTEXT("TT_Source", "Source:")) .TextStyle(FInsightsStyle::Get(), TEXT("TreeTable.TooltipBold")) ] + SGridPanel::Slot(1, 3) .Padding(2.0f) [ SourceWidget.ToSharedRef() ] ] + SVerticalBox::Slot() .AutoHeight() .Padding(2.0f) [ SNew(SSeparator) .Orientation(Orient_Horizontal) ] + SVerticalBox::Slot() .AutoHeight() .Padding(2.0f) [ SNew(SGridPanel) + SGridPanel::Slot(0, 0) .Padding(2.0f) [ SNew(STextBlock) .Text(LOCTEXT("TT_NumInstances", "Num Instances:")) .TextStyle(FInsightsStyle::Get(), TEXT("TreeTable.TooltipBold")) ] + SGridPanel::Slot(1, 0) .Padding(2.0f) [ SNew(STextBlock) .Text(InstanceCountText) .TextStyle(FInsightsStyle::Get(), TEXT("TreeTable.Tooltip")) ] ] + SVerticalBox::Slot() .AutoHeight() .Padding(2.0f) [ SNew(SSeparator) .Orientation(Orient_Horizontal) ] + SVerticalBox::Slot() .AutoHeight() .Padding(2.0f) [ SAssignNew(GridPanel, SGridPanel) + SGridPanel::Slot(1, 0) .Padding(2.0f) .HAlign(HAlign_Right) [ SNew(STextBlock) .Text(LOCTEXT("TT_InclusiveTime", "Inclusive")) .TextStyle(FInsightsStyle::Get(), TEXT("TreeTable.TooltipBold")) ] + SGridPanel::Slot(2, 0) .Padding(FMargin(8.0f, 2.0f, 2.0f, 2.0f)) .HAlign(HAlign_Right) [ SNew(STextBlock) .Text(LOCTEXT("TT_ExclusiveTime", "Exclusive")) .TextStyle(FInsightsStyle::Get(), TEXT("TreeTable.TooltipBold")) ] // Stats are added here. ] + SVerticalBox::Slot() .AutoHeight() .Padding(2.0f) [ SNew(SSeparator) .Orientation(Orient_Horizontal) ] ] ];
372 Объявляет — const int32 NumDigits = 5;
373 Объявляет — int32 Row = 1;
375 Если (true)
377   Объявляет — static constexpr TCHAR FormatString[] = TEXT("%.*fs (%s)");
378   Объявляет — const FText TotalInclusiveTimeText = FText::FromString(FString::Printf(FormatString, NumDigits, Stats.TotalInclusiveTime, *FormatTimeAuto(Stats.TotalInclusiveTime, 2)));
379   Объявляет — const FText TotalExclusiveTimeText = FText::FromString(FString::Printf(FormatString, NumDigits, Stats.TotalExclusiveTime, *FormatTimeAuto(Stats.TotalExclusiveTime, 2)));
380   Вызывает AddStatsRow(GridPanel, Row, LOCTEXT("TT_TotalTime", "Total Time:"), TotalInclusiveTimeText, TotalExclusiveTimeText)
382 Если (!std::isnan(Stats.MaxInclusiveTime) || !std::isnan(Stats.MaxExclusiveTime))
384   Объявляет — const FText MaxInclusiveTimeText = FText::FromString(FormatTimeMs(Stats.MaxInclusiveTime, NumDigits, true));
385   Объявляет — const FText MaxExclusiveTimeText = FText::FromString(FormatTimeMs(Stats.MaxExclusiveTime, NumDigits, true));
386   Вызывает AddStatsRow(GridPanel, Row, LOCTEXT("TT_MaxTime", "Max Time:"), MaxInclusiveTimeText, MaxExclusiveTimeText)
388 Если (true)
390   Объявляет — const FText AvgInclusiveTimeText = FText::FromString(FormatTimeMs(Stats.AverageInclusiveTime, NumDigits, true));
391   Объявляет — const FText AvgExclusiveTimeText = FText::FromString(FormatTimeMs(Stats.AverageExclusiveTime, NumDigits, true));
392   Вызывает AddStatsRow(GridPanel, Row, LOCTEXT("TT_AverageTime", "Average Time:"), AvgInclusiveTimeText, AvgExclusiveTimeText)
394 Если (!std::isnan(Stats.MedianInclusiveTime) || !std::isnan(Stats.MedianExclusiveTime))
396   Объявляет — const FText MedInclusiveTimeText = FText::FromString(FormatTimeMs(Stats.MedianInclusiveTime, NumDigits, true));
397   Объявляет — const FText MedExclusiveTimeText = FText::FromString(FormatTimeMs(Stats.MedianExclusiveTime, NumDigits, true));
398   Вызывает AddStatsRow(GridPanel, Row, LOCTEXT("TT_MedianTime", "Median Time:"), MedInclusiveTimeText, MedExclusiveTimeText)
400 Если (!std::isnan(Stats.MinInclusiveTime) || !std::isnan(Stats.MinExclusiveTime))
402   Объявляет — const FText MinInclusiveTimeText = FText::FromString(FormatTimeMs(Stats.MinInclusiveTime, NumDigits, true));
403   Объявляет — const FText MinExclusiveTimeText = FText::FromString(FormatTimeMs(Stats.MinExclusiveTime, NumDigits, true));
404   Вызывает AddStatsRow(GridPanel, Row, LOCTEXT("TT_MinTime", "Min Time:"), MinInclusiveTimeText, MinExclusiveTimeText)
407 Возвращает TableCellTooltip
```

<a id="sym-980729"></a>

## UE::Insights::TimingProfiler::STimersViewTooltip::AddStatsRow

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimersViewTooltip.cpp, строка 412 · function

```
void UE::Insights::TimingProfiler::STimersViewTooltip::AddStatsRow(TSharedPtr<SGridPanel> Grid,int32 & Row,const FText & Name,const FText & Value1,const FText & Value2)
```

AST · строки 412–441

```
414 Операция — Grid->AddSlot(0, Row) .Padding(2.0f) [ SNew(STextBlock) .Text(Name) .TextStyle(FInsightsStyle::Get(), TEXT("TreeTable.TooltipBold")) ]
422 Операция — Grid->AddSlot(1, Row) .Padding(2.0f) .HAlign(HAlign_Right) [ SNew(STextBlock) .Text(Value1) .TextStyle(FInsightsStyle::Get(), TEXT("TreeTable.Tooltip")) ]
431 Операция — Grid->AddSlot(2, Row) .Padding(FMargin(8.0f, 2.0f, 2.0f, 2.0f)) .HAlign(HAlign_Right) [ SNew(STextBlock) .Text(Value2) .TextStyle(FInsightsStyle::Get(), TEXT("TreeTable.Tooltip")) ]
440 Операция — Row++
```

<a id="sym-980730"></a>

## UE::Insights::TimingProfiler::STimersViewTooltip::GetSource

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimersViewTooltip.cpp, строка 447 · function

```
END_SLATE_FUNCTION_BUILD_OPTIMIZATION bool UE::Insights::TimingProfiler::STimersViewTooltip::GetSource(const TSharedPtr<FTimerNode> TreeNodePtr,FText & OutSourcePrefix,FText & OutSourceSuffix)
```

AST · строки 447–473

```
449 Объявляет — bool bIsSourceFileValid = false;
450 Если (TreeNodePtr.IsValid())
452   Объявляет — FString File;
453   Объявляет — uint32 Line;
454   Записывает в bIsSourceFileValid значение TreeNodePtr->GetSourceFileAndLine(File, Line)
455   Если (bIsSourceFileValid)
457     Объявляет — int32 Index = -1;
458     Если (!File.FindLastChar('\\', Index))
460       Вызывает File.FindLastChar('/', Index)
462     Операция — ++Index
463     Записывает в OutSourcePrefix значение FText::FromString(*File.Left(Index))
464     Записывает в OutSourceSuffix значение FText::FromString(*FString::Printf(TEXT("%s (%u)"), *File.RightChop(Index), Line))
467 Если (!bIsSourceFileValid)
469   Записывает в OutSourcePrefix значение LOCTEXT("Source_NA", "N/A")
470   Записывает в OutSourceSuffix значение FText::GetEmpty()
472 Возвращает bIsSourceFileValid
```

<a id="sym-980731"></a>

## UE::Insights::TimingProfiler::STimersViewTooltip::STimersViewTooltip

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimersViewTooltip.h, строка 32 · prototype

```
UE::Insights::TimingProfiler::STimersViewTooltip::STimersViewTooltip()
```

Явное объявление · строки 32–32

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-980732"></a>

## UE::Insights::TimingProfiler::STimersViewTooltip::GetTableTooltip

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimersViewTooltip.h, строка 34 · prototype

```
TSharedPtr<SToolTip> UE::Insights::TimingProfiler::STimersViewTooltip::GetTableTooltip(const FTable & Table)
```

Реализация для этой записи пока не установлена.

<a id="sym-980733"></a>

## UE::Insights::TimingProfiler::STimersViewTooltip::GetColumnTooltip

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimersViewTooltip.h, строка 35 · prototype

```
TSharedPtr<SToolTip> UE::Insights::TimingProfiler::STimersViewTooltip::GetColumnTooltip(const FTableColumn & Column)
```

[Разбор связанной реализации](symbols-0981.md#sym-980725)

<a id="sym-980734"></a>

## UE::Insights::TimingProfiler::STimersViewTooltip::GetColumnTooltipForMode

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimersViewTooltip.h, строка 36 · prototype

```
TSharedPtr<SToolTip> UE::Insights::TimingProfiler::STimersViewTooltip::GetColumnTooltipForMode(const FTableColumn & Column,ETimerAggregationMode InAggregationMode)
```

[Разбор связанной реализации](symbols-0981.md#sym-980727)

<a id="sym-980735"></a>

## UE::Insights::TimingProfiler::STimersViewTooltip::GetRowTooltip

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimersViewTooltip.h, строка 37 · prototype

```
TSharedPtr<SToolTip> UE::Insights::TimingProfiler::STimersViewTooltip::GetRowTooltip(const TSharedPtr<FTimerNode> TreeNodePtr)
```

[Разбор связанной реализации](symbols-0981.md#sym-980728)

<a id="sym-980736"></a>

## UE::Insights::TimingProfiler::STimersViewTooltip::GetSource

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimersViewTooltip.h, строка 39 · prototype

```
bool UE::Insights::TimingProfiler::STimersViewTooltip::GetSource(const TSharedPtr<FTimerNode> TreeNodePtr,FText & OutSourcePrefix,FText & OutSourceSuffix)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 183](symbols-0981.md#sym-980728)

<a id="sym-980737"></a>

## UE::Insights::TimingProfiler::STimersViewTooltip::AddStatsRow

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimersViewTooltip.h, строка 42 · prototype

```
void UE::Insights::TimingProfiler::STimersViewTooltip::AddStatsRow(TSharedPtr<SGridPanel> Grid,int32 & Row,const FText & Name,const FText & Value1,const FText & Value2)
```

[Разбор связанной реализации](symbols-0981.md#sym-980729)

<a id="sym-980738"></a>

## UE::Insights::TimingProfiler::STimerTableRowToolTip::STimerTableRowToolTip

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimersViewTooltip.h, строка 50 · function

```
UE::Insights::TimingProfiler::STimerTableRowToolTip::STimerTableRowToolTip(const TSharedPtr<FTimerNode> InTreeNodePtr)
```

AST · строки 50–50

```
50 Инициализирует — : TreeNodePtr(InTreeNodePtr)
50 Пустое тело функции.
```

<a id="sym-980739"></a>

## UE::Insights::TimingProfiler::STimerTableRowToolTip::~STimerTableRowToolTip

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimersViewTooltip.h, строка 51 · prototype

```
UE::Insights::TimingProfiler::STimerTableRowToolTip::~STimerTableRowToolTip()
```

Явное объявление · строки 51–51

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-980740"></a>

## UE::Insights::TimingProfiler::STimerTableRowToolTip::AsWidget

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimersViewTooltip.h, строка 53 · function

```
TSharedRef<class SWidget> UE::Insights::TimingProfiler::STimerTableRowToolTip::AsWidget()
```

AST · строки 53–57

```
55 Вызывает CreateToolTipWidget()
56 Возвращает ToolTipWidget.ToSharedRef()
```

<a id="sym-980741"></a>

## UE::Insights::TimingProfiler::STimerTableRowToolTip::GetContentWidget

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimersViewTooltip.h, строка 59 · function

```
TSharedRef<SWidget> UE::Insights::TimingProfiler::STimerTableRowToolTip::GetContentWidget()
```

AST · строки 59–63

```
61 Вызывает CreateToolTipWidget()
62 Возвращает ToolTipWidget->GetContentWidget()
```

<a id="sym-980742"></a>

## UE::Insights::TimingProfiler::STimerTableRowToolTip::SetContentWidget

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimersViewTooltip.h, строка 65 · function

```
void UE::Insights::TimingProfiler::STimerTableRowToolTip::SetContentWidget(const TSharedRef<SWidget> & InContentWidget)
```

AST · строки 65–69

```
67 Вызывает CreateToolTipWidget()
68 Вызывает ToolTipWidget->SetContentWidget(InContentWidget)
```

<a id="sym-980743"></a>

## UE::Insights::TimingProfiler::STimerTableRowToolTip::InvalidateWidget

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimersViewTooltip.h, строка 71 · function

```
void UE::Insights::TimingProfiler::STimerTableRowToolTip::InvalidateWidget()
```

Передаёт управление ToolTipWidget.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 71–74

```
73 Вызывает ToolTipWidget.Reset()
```

<a id="sym-980744"></a>

## UE::Insights::TimingProfiler::STimerTableRowToolTip::IsEmpty

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimersViewTooltip.h, строка 76 · function

```
bool UE::Insights::TimingProfiler::STimerTableRowToolTip::IsEmpty() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 76–76

```
76 Возвращает false
```

<a id="sym-980745"></a>

## UE::Insights::TimingProfiler::STimerTableRowToolTip::IsInteractive

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimersViewTooltip.h, строка 77 · function

```
bool UE::Insights::TimingProfiler::STimerTableRowToolTip::IsInteractive() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 77–77

```
77 Возвращает false
```

<a id="sym-980746"></a>

## UE::Insights::TimingProfiler::STimerTableRowToolTip::OnOpening

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimersViewTooltip.h, строка 78 · function

```
void UE::Insights::TimingProfiler::STimerTableRowToolTip::OnOpening()
```

AST · строки 78–78

```
78 Пустое тело функции.
```

<a id="sym-980747"></a>

## UE::Insights::TimingProfiler::STimerTableRowToolTip::OnClosed

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimersViewTooltip.h, строка 79 · function

```
void UE::Insights::TimingProfiler::STimerTableRowToolTip::OnClosed()
```

AST · строки 79–79

```
79 Пустое тело функции.
```

<a id="sym-980748"></a>

## UE::Insights::TimingProfiler::STimerTableRowToolTip::CreateToolTipWidget

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimersViewTooltip.h, строка 82 · function

```
void UE::Insights::TimingProfiler::STimerTableRowToolTip::CreateToolTipWidget()
```

AST · строки 82–88

```
84 Если (!ToolTipWidget.IsValid())
86   Записывает в ToolTipWidget значение STimersViewTooltip::GetRowTooltip(TreeNodePtr)
```

<a id="sym-980749"></a>

## UE::Insights::TimingProfiler::STimingProfilerToolbar::STimingProfilerToolbar

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimingProfilerToolbar.cpp, строка 28 · function

```
UE::Insights::TimingProfiler::STimingProfilerToolbar::STimingProfilerToolbar()
```

AST · строки 28–30

```
29 Пустое тело функции.
```

<a id="sym-980750"></a>

## UE::Insights::TimingProfiler::STimingProfilerToolbar::~STimingProfilerToolbar

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimingProfilerToolbar.cpp, строка 34 · function

```
UE::Insights::TimingProfiler::STimingProfilerToolbar::~STimingProfilerToolbar()
```

AST · строки 34–36

```
35 Пустое тело функции.
```

<a id="sym-980751"></a>

## UE::Insights::TimingProfiler::STimingProfilerToolbar::Construct

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimingProfilerToolbar.cpp, строка 40 · function

```
void UE::Insights::TimingProfiler::STimingProfilerToolbar::Construct(const FArguments & InArgs,const FInsightsMajorTabConfig & Config)
```

AST · строки 40–198

```
42 Операция — struct Local { static void MakeTabSpawnerMenu(FToolMenuSection& Section, const FInsightsMajorTabConfig& Config) { if (Config.ShouldRegisterMinorTab(FTimingProfilerTabs::FramesTrackID)) { Section.AddMenuEntry(FTimingProfilerCommands::Get().ToggleFramesTrackVisibility, TAttribute<FText>(), TAttribute<FText>(), FSlateIcon(FInsightsStyle::GetStyleSetName(), "Icons.FramesTrack.ToolBar")); } if (Config.ShouldRegisterMinorTab(FTimingProfilerTabs::TimingViewID)) { Section.AddMenuEntry(FTimingProfilerCommands::Get().ToggleTimingViewVisibility, TAttribute<FText>(), TAttribute<FText>(), FSlateIcon(FInsightsStyle::GetStyleSetName(), "Icons.TimingView.ToolBar")); } if (Config.ShouldRegisterMinorTab(FTimingProfilerTabs::TimersID)) { Section.AddMenuEntry(FTimingProfilerCommands::Get().ToggleTimersViewVisibility, TAttribute<FText>(), TAttribute<FText>(), FSlateIcon(FInsightsStyle::GetStyleSetName(), "Icons.TimersView.ToolBar")); } if (Config.ShouldRegisterMinorTab(FTimingProfilerTabs::CallersID)) { Section.AddMenuEntry(FTimingProfilerCommands::Get().ToggleCallersTreeViewVisibility, TAttribute<FText>(), TAttribute<FText>(), FSlateIcon(FInsightsStyle::GetStyleSetName(), "Icons.CallersView.ToolBar")); } if (Config.ShouldRegisterMinorTab(FTimingProfilerTabs::CalleesID)) { Section.AddMenuEntry(FTimingProfilerCommands::Get().ToggleCalleesTreeViewVisibility, TAttribute<FText>(), TAttribute<FText>(), FSlateIcon(FInsightsStyle::GetStyleSetName(), "Icons.CalleesView.ToolBar")); } if (Config.ShouldRegisterMinorTab(FTimingProfilerTabs::StatsCountersID)) { Section.AddMenuEntry(FTimingProfilerCommands::Get().ToggleStatsCountersViewVisibility, TAttribute<FText>(), TAttribute<FText>(), FSlateIcon(FInsightsStyle::GetStyleSetName(), "Icons.CountersView.ToolBar")); } if (Config.ShouldRegisterMinorTab(FTimingProfilerTabs::LogViewID)) { Section.AddMenuEntry(FTimingProfilerCommands::Get().ToggleLogViewVisibility, TAttribute<FText>(), TAttribute<FText>(), FSlateIcon(FInsightsStyle::GetStyleSetName(), "Icons.LogView.ToolBar")); } if (Config.ShouldRegisterMinorTab(FTimingProfilerTabs::ModulesViewID)) { Section.AddMenuEntry(FTimingProfilerCommands::Get().ToggleModulesViewVisibility, TAttribute<FText>(), TAttribute<FText>(), FSlateIcon(FInsightsStyle::GetStyleSetName(), "Icons.ModulesView.ToolBar")); } if (Config.ShouldRegisterMinorTab(FTimingProfilerTabs::UserAnnotationsID)) { Section.AddMenuEntry(FTimingProfilerCommands::Get().ToggleUserAnnotationsViewVisibility, TAttribute<FText>(), TAttribute<FText>(), FSlateIcon(FInsightsStyle::GetStyleSetName(), "Icons.Annotation.ToolBar")); } } static void FillViewToolbar(UToolMenu* MainToolBar, const FArguments& InArgs, const FInsightsMajorTabConfig& Config) { if (Config.bUseCompactTabSpawners) { const FName MenuName = FName("TimingProfiler.MainToolBar.PanelSelectorMenu"); const UToolMenus* ToolMenus = UToolMenus::Get(); if (ToolMenus->IsMenuRegistered(MenuName)) { return; } UToolMenu* PanelsMenu = UToolMenus::Get()->RegisterMenu(MenuName, NAME_None, EMultiBoxType::Menu); if (PanelsMenu == nullptr) { return; } FToolMenuSection& Section = PanelsMenu->AddSection("InsightsTabs"); Local::MakeTabSpawnerMenu(Section, Config); FToolMenuSection& ToolbarSection = MainToolBar->AddSection(FName("Main")); ToolbarSection.AddEntry(FToolMenuEntry::InitComboButton( "PanelSelector", FUIAction(), FNewToolMenuChoice(FNewToolMenuWidget::CreateLambda([MenuName](const FToolMenuContext& Ctx) { return UToolMenus::Get()->GenerateWidget(MenuName, Ctx); })), LOCTEXT("PanelsText", "Panels"), LOCTEXT("PanelsToolTip", "Open/Close the available panels."), FSlateIcon(FInsightsStyle::GetStyleSetName(), "Icons.PanelMenu.Toolbar"), false)); FSlimHorizontalToolBarBuilder ToolbarBuilder(nullptr, FMultiBoxCustomization::None); ToolbarBuilder.SetStyle(&FInsightsStyle::Get(), "LegacyExtendersToolbarStyle"); if (InArgs._ToolbarExtender.IsValid()) { InArgs._ToolbarExtender->Apply("MainToolbar", EExtensionHook::First, ToolbarBuilder); } ToolbarSection.AddEntry(FToolMenuEntry::InitWidget( "LegacyExtenders", ToolbarBuilder.MakeWidget(), FText())); } else { FToolMenuSection& ToolbarSection = MainToolBar->AddSection(FName("Main")); Local::MakeTabSpawnerMenu(ToolbarSection, Config); FSlimHorizontalToolBarBuilder ToolbarBuilder(nullptr, FMultiBoxCustomization::None); ToolbarBuilder.SetStyle(&FInsightsStyle::Get(), "LegacyExtendersToolbarStyle"); if (InArgs._ToolbarExtender.IsValid()) { InArgs._ToolbarExtender->Apply("MainToolbar", EExtensionHook::First, ToolbarBuilder); } ToolbarSection.AddEntry(FToolMenuEntry::InitWidget( "LegacyExtenders", ToolbarBuilder.MakeWidget(), FText())); } } static void FillRightSideToolbar(UToolMenu* ToolBar, const FArguments& InArgs, const FInsightsMajorTabConfig& Config) { FToolMenuSection& Section = ToolBar->AddSection("Debug"); Section.AddEntry(FToolMenuEntry::InitToolBarButton(FInsightsCommands::Get().ToggleDebugInfo, FText(), FText(), FSlateIcon(FInsightsStyle::GetStyleSetName(), "Icons.Debug.ToolBar"))); } }
158 Объявляет — TSharedPtr<FUICommandList> CommandList = FInsightsManager::Get()->GetCommandList();
160 Объявляет — const FName ToolBarName = FName("TimingProfiler.MainToolBar");
161 Объявляет — const FName RightSideToolBarName = FName("TimingProfiler.RightToolBar");
162 Объявляет — const UToolMenus* ToolMenus = UToolMenus::Get();
164 Если (!ToolMenus->IsMenuRegistered(ToolBarName))
166   Объявляет — FToolMenuOwnerScoped OwnerScoped(UE_MODULE_NAME);
167   Объявляет — UToolMenu* MainToolBar = UToolMenus::Get()->RegisterMenu(ToolBarName, NAME_None, EMultiBoxType::SlimHorizontalToolBar);
168   Вызывает Local::FillViewToolbar(MainToolBar, InArgs, Config)
170   Объявляет — UToolMenu* RightSideToolBar = UToolMenus::Get()->RegisterMenu(RightSideToolBarName, NAME_None, EMultiBoxType::SlimHorizontalToolBar);
171   Вызывает Local::FillRightSideToolbar(RightSideToolBar, InArgs, Config)
174 Объявляет — FToolMenuContext MenuContext(CommandList, InArgs._ToolbarExtender);
176 Операция — ChildSlot [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .HAlign(HAlign_Fill) .VAlign(VAlign_Center) .FillWidth(1.0) .Padding(0.0f) [ UToolMenus::Get()->GenerateWidget(ToolBarName, MenuContext) ] + SHorizontalBox::Slot() .HAlign(HAlign_Right) .VAlign(VAlign_Center) .AutoWidth() .Padding(0.0f) [ UToolMenus::Get()->GenerateWidget(RightSideToolBarName, MenuContext) ] ]
```

<a id="sym-980752"></a>

## UE::Insights::TimingProfiler::STimingProfilerToolbar::Construct::Local::MakeTabSpawnerMenu

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimingProfilerToolbar.cpp, строка 44 · function

```
void UE::Insights::TimingProfiler::STimingProfilerToolbar::Construct::Local::MakeTabSpawnerMenu(FToolMenuSection & Section,const FInsightsMajorTabConfig & Config)
```

AST · строки 44–82

```
46 Если (Config.ShouldRegisterMinorTab(FTimingProfilerTabs::FramesTrackID))
48   Вызывает Section.AddMenuEntry(FTimingProfilerCommands::Get().ToggleFramesTrackVisibility, TAttribute<FText>(), TAttribute<FText>(), FSlateIcon(FInsightsStyle::GetStyleSetName(), "Icons.FramesTrack.ToolBar"))
50 Если (Config.ShouldRegisterMinorTab(FTimingProfilerTabs::TimingViewID))
52   Вызывает Section.AddMenuEntry(FTimingProfilerCommands::Get().ToggleTimingViewVisibility, TAttribute<FText>(), TAttribute<FText>(), FSlateIcon(FInsightsStyle::GetStyleSetName(), "Icons.TimingView.ToolBar"))
54 Если (Config.ShouldRegisterMinorTab(FTimingProfilerTabs::TimersID))
56   Вызывает Section.AddMenuEntry(FTimingProfilerCommands::Get().ToggleTimersViewVisibility, TAttribute<FText>(), TAttribute<FText>(), FSlateIcon(FInsightsStyle::GetStyleSetName(), "Icons.TimersView.ToolBar"))
58 Если (Config.ShouldRegisterMinorTab(FTimingProfilerTabs::CallersID))
60   Вызывает Section.AddMenuEntry(FTimingProfilerCommands::Get().ToggleCallersTreeViewVisibility, TAttribute<FText>(), TAttribute<FText>(), FSlateIcon(FInsightsStyle::GetStyleSetName(), "Icons.CallersView.ToolBar"))
62 Если (Config.ShouldRegisterMinorTab(FTimingProfilerTabs::CalleesID))
64   Вызывает Section.AddMenuEntry(FTimingProfilerCommands::Get().ToggleCalleesTreeViewVisibility, TAttribute<FText>(), TAttribute<FText>(), FSlateIcon(FInsightsStyle::GetStyleSetName(), "Icons.CalleesView.ToolBar"))
66 Если (Config.ShouldRegisterMinorTab(FTimingProfilerTabs::StatsCountersID))
68   Вызывает Section.AddMenuEntry(FTimingProfilerCommands::Get().ToggleStatsCountersViewVisibility, TAttribute<FText>(), TAttribute<FText>(), FSlateIcon(FInsightsStyle::GetStyleSetName(), "Icons.CountersView.ToolBar"))
70 Если (Config.ShouldRegisterMinorTab(FTimingProfilerTabs::LogViewID))
72   Вызывает Section.AddMenuEntry(FTimingProfilerCommands::Get().ToggleLogViewVisibility, TAttribute<FText>(), TAttribute<FText>(), FSlateIcon(FInsightsStyle::GetStyleSetName(), "Icons.LogView.ToolBar"))
74 Если (Config.ShouldRegisterMinorTab(FTimingProfilerTabs::ModulesViewID))
76   Вызывает Section.AddMenuEntry(FTimingProfilerCommands::Get().ToggleModulesViewVisibility, TAttribute<FText>(), TAttribute<FText>(), FSlateIcon(FInsightsStyle::GetStyleSetName(), "Icons.ModulesView.ToolBar"))
78 Если (Config.ShouldRegisterMinorTab(FTimingProfilerTabs::UserAnnotationsID))
80   Вызывает Section.AddMenuEntry(FTimingProfilerCommands::Get().ToggleUserAnnotationsViewVisibility, TAttribute<FText>(), TAttribute<FText>(), FSlateIcon(FInsightsStyle::GetStyleSetName(), "Icons.Annotation.ToolBar"))
```

<a id="sym-980753"></a>

## UE::Insights::TimingProfiler::STimingProfilerToolbar::Construct::Local::FillViewToolbar

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimingProfilerToolbar.cpp, строка 84 · function

```
void UE::Insights::TimingProfiler::STimingProfilerToolbar::Construct::Local::FillViewToolbar(UToolMenu * MainToolBar,const FArguments & InArgs,const FInsightsMajorTabConfig & Config)
```

AST · строки 84–147

```
86 Если (Config.bUseCompactTabSpawners)
88   Объявляет — const FName MenuName = FName("TimingProfiler.MainToolBar.PanelSelectorMenu");
89   Объявляет — const UToolMenus* ToolMenus = UToolMenus::Get();
91   Если (ToolMenus->IsMenuRegistered(MenuName))
93     Завершает вызов без значения
96   Объявляет — UToolMenu* PanelsMenu = UToolMenus::Get()->RegisterMenu(MenuName, NAME_None, EMultiBoxType::Menu);
97   Если (PanelsMenu == nullptr)
99     Завершает вызов без значения
101   Объявляет — FToolMenuSection& Section = PanelsMenu->AddSection("InsightsTabs");
102   Вызывает Local::MakeTabSpawnerMenu(Section, Config)
104   Объявляет — FToolMenuSection& ToolbarSection = MainToolBar->AddSection(FName("Main"));
105   Вызывает ToolbarSection.AddEntry(FToolMenuEntry::InitComboButton( "PanelSelector", FUIAction(), FNewToolMenuChoice(FNewToolMenuWidget::CreateLambda([MenuName](const FToolMenuContext& Ctx) { return UToolMenus::Get()->GenerateWidget(MenuName, Ctx); })), LOCTEXT("PanelsText", "Panels"), LOCTEXT("PanelsToolTip", "Open/Close the available panels."), FSlateIcon(FInsightsStyle::GetStyleSetName(), "Icons.PanelMenu.Toolbar"), false))
116   Объявляет — FSlimHorizontalToolBarBuilder ToolbarBuilder(nullptr, FMultiBoxCustomization::None);
117   Вызывает ToolbarBuilder.SetStyle(&FInsightsStyle::Get(), "LegacyExtendersToolbarStyle")
119   Если (InArgs._ToolbarExtender.IsValid())
121     Вызывает InArgs._ToolbarExtender->Apply("MainToolbar", EExtensionHook::First, ToolbarBuilder)
124   Вызывает ToolbarSection.AddEntry(FToolMenuEntry::InitWidget( "LegacyExtenders", ToolbarBuilder.MakeWidget(), FText()))
129 Иначе
131   Объявляет — FToolMenuSection& ToolbarSection = MainToolBar->AddSection(FName("Main"));
132   Вызывает Local::MakeTabSpawnerMenu(ToolbarSection, Config)
134   Объявляет — FSlimHorizontalToolBarBuilder ToolbarBuilder(nullptr, FMultiBoxCustomization::None);
135   Вызывает ToolbarBuilder.SetStyle(&FInsightsStyle::Get(), "LegacyExtendersToolbarStyle")
137   Если (InArgs._ToolbarExtender.IsValid())
139     Вызывает InArgs._ToolbarExtender->Apply("MainToolbar", EExtensionHook::First, ToolbarBuilder)
142   Вызывает ToolbarSection.AddEntry(FToolMenuEntry::InitWidget( "LegacyExtenders", ToolbarBuilder.MakeWidget(), FText()))
```

<a id="sym-980754"></a>

## UE::Insights::TimingProfiler::STimingProfilerToolbar::Construct::Local::FillViewToolbar::__anon622b08050102

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimingProfilerToolbar.cpp, строка 108 · function

```
UE::Insights::TimingProfiler::STimingProfilerToolbar::Construct::Local::FillViewToolbar::__anon622b08050102(const FToolMenuContext& Ctx)
```

Лямбда AST · строки 108–110

```
108 Захват лямбды — [MenuName]
109 Возвращает UToolMenus::Get()->GenerateWidget(MenuName, Ctx)
```

<a id="sym-980755"></a>

## UE::Insights::TimingProfiler::STimingProfilerToolbar::Construct::Local::FillRightSideToolbar

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimingProfilerToolbar.cpp, строка 149 · function

```
void UE::Insights::TimingProfiler::STimingProfilerToolbar::Construct::Local::FillRightSideToolbar(UToolMenu * ToolBar,const FArguments & InArgs,const FInsightsMajorTabConfig & Config)
```

AST · строки 149–155

```
151 Объявляет — FToolMenuSection& Section = ToolBar->AddSection("Debug");
153 Вызывает Section.AddEntry(FToolMenuEntry::InitToolBarButton(FInsightsCommands::Get().ToggleDebugInfo, FText(), FText(), FSlateIcon(FInsightsStyle::GetStyleSetName(), "Icons.Debug.ToolBar")))
```

<a id="sym-980756"></a>

## UE::Insights::TimingProfiler::STimingProfilerToolbar::STimingProfilerToolbar

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimingProfilerToolbar.h, строка 21 · prototype

```
UE::Insights::TimingProfiler::STimingProfilerToolbar::STimingProfilerToolbar()
```

[Разбор связанной реализации](symbols-0981.md#sym-980749)

Комментарий исходника

```
Default constructor.
```

<a id="sym-980757"></a>

## UE::Insights::TimingProfiler::STimingProfilerToolbar::~STimingProfilerToolbar

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimingProfilerToolbar.h, строка 24 · prototype

```
UE::Insights::TimingProfiler::STimingProfilerToolbar::~STimingProfilerToolbar()
```

[Разбор связанной реализации](symbols-0981.md#sym-980750)

Комментарий исходника

```
Virtual destructor.
```

<a id="sym-980758"></a>

## UE::Insights::TimingProfiler::STimingProfilerToolbar::SLATE_BEGIN_ARGS

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimingProfilerToolbar.h, строка 26 · function

```
UE::Insights::TimingProfiler::STimingProfilerToolbar::SLATE_BEGIN_ARGS(STimingProfilerToolbar)
```

AST · строки 26–26

```
26 Пустое тело функции.
```

<a id="sym-980759"></a>

## UE::Insights::TimingProfiler::STimingProfilerToolbar::SLATE_ARGUMENT

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimingProfilerToolbar.h, строка 27 · prototype

```
UE::Insights::TimingProfiler::STimingProfilerToolbar::SLATE_ARGUMENT(TSharedPtr<FExtender>,ToolbarExtender)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-980760"></a>

## UE::Insights::TimingProfiler::STimingProfilerToolbar::SLATE_END_ARGS

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimingProfilerToolbar.h, строка 28 · prototype

```
UE::Insights::TimingProfiler::STimingProfilerToolbar::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-980761"></a>

## UE::Insights::TimingProfiler::STimingProfilerWindow::STimingProfilerWindow

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimingProfilerWindow.cpp, строка 51 · function

```
UE::Insights::TimingProfiler::STimingProfilerWindow::STimingProfilerWindow()
```

AST · строки 51–54

```
52 Инициализирует — : SMajorTabWindow(FInsightsManagerTabs::TimingProfilerTabId)
53 Пустое тело функции.
```

<a id="sym-980762"></a>

## UE::Insights::TimingProfiler::STimingProfilerWindow::~STimingProfilerWindow

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimingProfilerWindow.cpp, строка 58 · function

```
UE::Insights::TimingProfiler::STimingProfilerWindow::~STimingProfilerWindow()
```

AST · строки 58–71

```
60 Вызывает CloseAllOpenTabs()
62 Вызывает check(UserAnnotationsPanel == nullptr)
63 Вызывает check(ModulesView == nullptr)
64 Вызывает check(LogView == nullptr)
65 Вызывает check(StatsView == nullptr)
66 Вызывает check(CalleesTreeView == nullptr)
67 Вызывает check(CallersTreeView == nullptr)
68 Вызывает check(TimersView == nullptr)
69 Вызывает check(TimingView == nullptr)
70 Вызывает check(FrameTrack == nullptr)
```

<a id="sym-980763"></a>

## UE::Insights::TimingProfiler::STimingProfilerWindow::GetAnalyticsEventName

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimingProfilerWindow.cpp, строка 75 · function

```
const TCHAR * UE::Insights::TimingProfiler::STimingProfilerWindow::GetAnalyticsEventName() const
```

Возвращает результат TEXT с аргументами "Insights.Usage.TimingProfiler". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 75–78

```
77 Возвращает TEXT("Insights.Usage.TimingProfiler")
```

<a id="sym-980764"></a>

## UE::Insights::TimingProfiler::STimingProfilerWindow::Reset

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimingProfilerWindow.cpp, строка 82 · function

```
void UE::Insights::TimingProfiler::STimingProfilerWindow::Reset()
```

AST · строки 82–127

```
84 Если (FrameTrack)
86   Вызывает FrameTrack->Reset()
89 Если (TimingView)
91   Вызывает TimingView->Reset()
94 Если (TimersView)
96   Вызывает TimersView->Reset()
99 Если (CallersTreeView)
101   Вызывает CallersTreeView->Reset()
104 Если (CalleesTreeView)
106   Вызывает CalleesTreeView->Reset()
109 Если (StatsView)
111   Вызывает StatsView->Reset()
114 Если (LogView)
116   Вызывает LogView->Reset()
119 Если (ModulesView)
121   Вызывает ModulesView->Reset()
126 Вызывает TimerColors.Reset()
```

<a id="sym-980765"></a>

## UE::Insights::TimingProfiler::STimingProfilerWindow::SpawnTab_FramesTrack

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimingProfilerWindow.cpp, строка 132 · function

```
BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION TSharedRef<SDockTab> UE::Insights::TimingProfiler::STimingProfilerWindow::SpawnTab_FramesTrack(const FSpawnTabArgs & Args)
```

AST · строки 132–147

```
134 Вызывает FTimingProfilerManager::Get()->SetFramesTrackVisible(true)
136 Объявляет — const TSharedRef<SDockTab> DockTab = SNew(SDockTab) .ShouldAutosize(false) .TabRole(ETabRole::PanelTab) [ SAssignNew(FrameTrack, SFrameTrack) ];
143 Вызывает DockTab->SetOnTabClosed(SDockTab::FOnTabClosedCallback::CreateRaw(this, &STimingProfilerWindow::OnFramesTrackTabClosed))
144 Вызывает AddOpenTab(DockTab)
146 Возвращает DockTab
```

<a id="sym-980766"></a>

## UE::Insights::TimingProfiler::STimingProfilerWindow::OnFramesTrackTabClosed

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimingProfilerWindow.cpp, строка 152 · function

```
END_SLATE_FUNCTION_BUILD_OPTIMIZATION void UE::Insights::TimingProfiler::STimingProfilerWindow::OnFramesTrackTabClosed(TSharedRef<SDockTab> TabBeingClosed)
```

AST · строки 152–158

```
154 Вызывает FTimingProfilerManager::Get()->SetFramesTrackVisible(false)
155 Записывает в FrameTrack значение nullptr
157 Вызывает RemoveOpenTab(TabBeingClosed)
```

<a id="sym-980767"></a>

## UE::Insights::TimingProfiler::STimingProfilerWindow::SpawnTab_TimingView

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimingProfilerWindow.cpp, строка 163 · function

```
BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION TSharedRef<SDockTab> UE::Insights::TimingProfiler::STimingProfilerWindow::SpawnTab_TimingView(const FSpawnTabArgs & Args)
```

AST · строки 163–190

```
165 Вызывает FTimingProfilerManager::Get()->SetTimingViewVisible(true)
167 Объявляет — const TSharedRef<SDockTab> DockTab = SNew(SDockTab) .ShouldAutosize(false) .TabRole(ETabRole::PanelTab) [ SAssignNew(TimingView, STimingView, FInsightsManagerTabs::TimingProfilerTabId) ];
178 Вызывает GetCommandList()->Append(TimingView->GetCommandList().ToSharedRef())
180 Вызывает TimingView->Reset(true)
181 Вызывает TimingView->OnSelectionChanged().AddSP(this, &STimingProfilerWindow::OnTimeSelectionChanged)
182 Объявляет — const double SelectionStartTime = FTimingProfilerManager::Get()->GetSelectionStartTime();
183 Объявляет — const double SelectionEndTime = FTimingProfilerManager::Get()->GetSelectionEndTime();
184 Вызывает TimingView->SelectTimeInterval(SelectionStartTime, SelectionEndTime - SelectionStartTime)
186 Вызывает DockTab->SetOnTabClosed(SDockTab::FOnTabClosedCallback::CreateRaw(this, &STimingProfilerWindow::OnTimingViewTabClosed))
187 Вызывает AddOpenTab(DockTab)
189 Возвращает DockTab
```

<a id="sym-980768"></a>

## UE::Insights::TimingProfiler::STimingProfilerWindow::OnTimingViewTabClosed

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimingProfilerWindow.cpp, строка 195 · function

```
END_SLATE_FUNCTION_BUILD_OPTIMIZATION void UE::Insights::TimingProfiler::STimingProfilerWindow::OnTimingViewTabClosed(TSharedRef<SDockTab> TabBeingClosed)
```

AST · строки 195–205

```
197 Вызывает FTimingProfilerManager::Get()->SetTimingViewVisible(false)
198 Если (TimingView)
200   Вызывает TimingView->OnSelectionChanged().RemoveAll(this)
201   Записывает в TimingView значение nullptr
204 Вызывает RemoveOpenTab(TabBeingClosed)
```

<a id="sym-980769"></a>

## UE::Insights::TimingProfiler::STimingProfilerWindow::SpawnTab_Timers

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimingProfilerWindow.cpp, строка 210 · function

```
BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION TSharedRef<SDockTab> UE::Insights::TimingProfiler::STimingProfilerWindow::SpawnTab_Timers(const FSpawnTabArgs & Args)
```

AST · строки 210–225

```
212 Вызывает FTimingProfilerManager::Get()->SetTimersViewVisible(true)
214 Объявляет — const TSharedRef<SDockTab> DockTab = SNew(SDockTab) .ShouldAutosize(false) .TabRole(ETabRole::PanelTab) [ SAssignNew(TimersView, STimersView) ];
221 Вызывает DockTab->SetOnTabClosed(SDockTab::FOnTabClosedCallback::CreateRaw(this, &STimingProfilerWindow::OnTimersTabClosed))
222 Вызывает AddOpenTab(DockTab)
224 Возвращает DockTab
```

<a id="sym-980770"></a>

## UE::Insights::TimingProfiler::STimingProfilerWindow::OnTimersTabClosed

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimingProfilerWindow.cpp, строка 230 · function

```
END_SLATE_FUNCTION_BUILD_OPTIMIZATION void UE::Insights::TimingProfiler::STimingProfilerWindow::OnTimersTabClosed(TSharedRef<SDockTab> TabBeingClosed)
```

AST · строки 230–236

```
232 Вызывает FTimingProfilerManager::Get()->SetTimersViewVisible(false)
233 Записывает в TimersView значение nullptr
235 Вызывает RemoveOpenTab(TabBeingClosed)
```

<a id="sym-980771"></a>

## UE::Insights::TimingProfiler::STimingProfilerWindow::SpawnTab_Callers

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimingProfilerWindow.cpp, строка 241 · function

```
BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION TSharedRef<SDockTab> UE::Insights::TimingProfiler::STimingProfilerWindow::SpawnTab_Callers(const FSpawnTabArgs & Args)
```

AST · строки 241–256

```
243 Вызывает FTimingProfilerManager::Get()->SetCallersTreeViewVisible(true)
245 Объявляет — const TSharedRef<SDockTab> DockTab = SNew(SDockTab) .ShouldAutosize(false) .TabRole(ETabRole::PanelTab) [ SAssignNew(CallersTreeView, STimerTreeView, LOCTEXT("CallersTreeViewName", "Callers"), STimerTreeView::ETreeType::Callers) ];
252 Вызывает DockTab->SetOnTabClosed(SDockTab::FOnTabClosedCallback::CreateRaw(this, &STimingProfilerWindow::OnCallersTabClosed))
253 Вызывает AddOpenTab(DockTab)
255 Возвращает DockTab
```

<a id="sym-980772"></a>

## UE::Insights::TimingProfiler::STimingProfilerWindow::OnCallersTabClosed

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimingProfilerWindow.cpp, строка 261 · function

```
END_SLATE_FUNCTION_BUILD_OPTIMIZATION void UE::Insights::TimingProfiler::STimingProfilerWindow::OnCallersTabClosed(TSharedRef<SDockTab> TabBeingClosed)
```

AST · строки 261–267

```
263 Вызывает FTimingProfilerManager::Get()->SetCallersTreeViewVisible(false)
264 Записывает в CallersTreeView значение nullptr
266 Вызывает RemoveOpenTab(TabBeingClosed)
```

<a id="sym-980773"></a>

## UE::Insights::TimingProfiler::STimingProfilerWindow::SpawnTab_Callees

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimingProfilerWindow.cpp, строка 272 · function

```
BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION TSharedRef<SDockTab> UE::Insights::TimingProfiler::STimingProfilerWindow::SpawnTab_Callees(const FSpawnTabArgs & Args)
```

AST · строки 272–287

```
274 Вызывает FTimingProfilerManager::Get()->SetCalleesTreeViewVisible(true)
276 Объявляет — const TSharedRef<SDockTab> DockTab = SNew(SDockTab) .ShouldAutosize(false) .TabRole(ETabRole::PanelTab) [ SAssignNew(CalleesTreeView, STimerTreeView, LOCTEXT("CalleesTreeViewName", "Callees"), STimerTreeView::ETreeType::Callees) ];
283 Вызывает DockTab->SetOnTabClosed(SDockTab::FOnTabClosedCallback::CreateRaw(this, &STimingProfilerWindow::OnCalleesTabClosed))
284 Вызывает AddOpenTab(DockTab)
286 Возвращает DockTab
```

<a id="sym-980774"></a>

## UE::Insights::TimingProfiler::STimingProfilerWindow::OnCalleesTabClosed

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimingProfilerWindow.cpp, строка 292 · function

```
END_SLATE_FUNCTION_BUILD_OPTIMIZATION void UE::Insights::TimingProfiler::STimingProfilerWindow::OnCalleesTabClosed(TSharedRef<SDockTab> TabBeingClosed)
```

AST · строки 292–298

```
294 Вызывает FTimingProfilerManager::Get()->SetCalleesTreeViewVisible(false)
295 Записывает в CalleesTreeView значение nullptr
297 Вызывает RemoveOpenTab(TabBeingClosed)
```

<a id="sym-980775"></a>

## UE::Insights::TimingProfiler::STimingProfilerWindow::SpawnTab_StatsCounters

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimingProfilerWindow.cpp, строка 303 · function

```
BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION TSharedRef<SDockTab> UE::Insights::TimingProfiler::STimingProfilerWindow::SpawnTab_StatsCounters(const FSpawnTabArgs & Args)
```

AST · строки 303–318

```
305 Вызывает FTimingProfilerManager::Get()->SetStatsCountersViewVisible(true)
307 Объявляет — const TSharedRef<SDockTab> DockTab = SNew(SDockTab) .ShouldAutosize(false) .TabRole(ETabRole::PanelTab) [ SAssignNew(StatsView, SStatsView) ];
314 Вызывает DockTab->SetOnTabClosed(SDockTab::FOnTabClosedCallback::CreateRaw(this, &STimingProfilerWindow::OnStatsCountersTabClosed))
315 Вызывает AddOpenTab(DockTab)
317 Возвращает DockTab
```

<a id="sym-980776"></a>

## UE::Insights::TimingProfiler::STimingProfilerWindow::OnStatsCountersTabClosed

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimingProfilerWindow.cpp, строка 323 · function

```
END_SLATE_FUNCTION_BUILD_OPTIMIZATION void UE::Insights::TimingProfiler::STimingProfilerWindow::OnStatsCountersTabClosed(TSharedRef<SDockTab> TabBeingClosed)
```

AST · строки 323–329

```
325 Вызывает FTimingProfilerManager::Get()->SetStatsCountersViewVisible(false)
326 Записывает в StatsView значение nullptr
328 Вызывает RemoveOpenTab(TabBeingClosed)
```

<a id="sym-980777"></a>

## UE::Insights::TimingProfiler::STimingProfilerWindow::SpawnTab_LogView

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimingProfilerWindow.cpp, строка 334 · function

```
BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION TSharedRef<SDockTab> UE::Insights::TimingProfiler::STimingProfilerWindow::SpawnTab_LogView(const FSpawnTabArgs & Args)
```

AST · строки 334–349

```
336 Вызывает FTimingProfilerManager::Get()->SetLogViewVisible(true)
338 Объявляет — const TSharedRef<SDockTab> DockTab = SNew(SDockTab) .ShouldAutosize(false) .TabRole(ETabRole::PanelTab) [ SAssignNew(LogView, SLogView) ];
345 Вызывает DockTab->SetOnTabClosed(SDockTab::FOnTabClosedCallback::CreateRaw(this, &STimingProfilerWindow::OnLogViewTabClosed))
346 Вызывает AddOpenTab(DockTab)
348 Возвращает DockTab
```

<a id="sym-980778"></a>

## UE::Insights::TimingProfiler::STimingProfilerWindow::OnLogViewTabClosed

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimingProfilerWindow.cpp, строка 354 · function

```
END_SLATE_FUNCTION_BUILD_OPTIMIZATION void UE::Insights::TimingProfiler::STimingProfilerWindow::OnLogViewTabClosed(TSharedRef<SDockTab> TabBeingClosed)
```

AST · строки 354–360

```
356 Вызывает FTimingProfilerManager::Get()->SetLogViewVisible(false)
357 Записывает в LogView значение nullptr
359 Вызывает RemoveOpenTab(TabBeingClosed)
```

<a id="sym-980779"></a>

## UE::Insights::TimingProfiler::STimingProfilerWindow::SpawnTab_ModulesView

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimingProfilerWindow.cpp, строка 365 · function

```
BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION TSharedRef<SDockTab> UE::Insights::TimingProfiler::STimingProfilerWindow::SpawnTab_ModulesView(const FSpawnTabArgs & Args)
```

AST · строки 365–380

```
367 Вызывает FTimingProfilerManager::Get()->SetModulesViewVisible(true)
369 Объявляет — const TSharedRef<SDockTab> DockTab = SNew(SDockTab) .ShouldAutosize(false) .TabRole(ETabRole::PanelTab) [ SAssignNew(ModulesView, SModulesView) ];
376 Вызывает DockTab->SetOnTabClosed(SDockTab::FOnTabClosedCallback::CreateRaw(this, &STimingProfilerWindow::OnModulesViewClosed))
377 Вызывает AddOpenTab(DockTab)
379 Возвращает DockTab
```

<a id="sym-980780"></a>

## UE::Insights::TimingProfiler::STimingProfilerWindow::OnModulesViewClosed

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimingProfilerWindow.cpp, строка 385 · function

```
END_SLATE_FUNCTION_BUILD_OPTIMIZATION void UE::Insights::TimingProfiler::STimingProfilerWindow::OnModulesViewClosed(TSharedRef<SDockTab> TabBeingClosed)
```

AST · строки 385–391

```
387 Вызывает FTimingProfilerManager::Get()->SetModulesViewVisible(false)
388 Записывает в ModulesView значение nullptr
390 Вызывает RemoveOpenTab(TabBeingClosed)
```

<a id="sym-980781"></a>

## UE::Insights::TimingProfiler::STimingProfilerWindow::SpawnTab_UserAnnotations

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimingProfilerWindow.cpp, строка 396 · function

```
BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION TSharedRef<SDockTab> UE::Insights::TimingProfiler::STimingProfilerWindow::SpawnTab_UserAnnotations(const FSpawnTabArgs & Args)
```

AST · строки 396–412

```
398 Вызывает FTimingProfilerManager::Get()->SetUserAnnotationsViewVisible(true)
400 Объявляет — const TSharedRef<SDockTab> DockTab = SNew(SDockTab) .ShouldAutosize(false) .TabRole(ETabRole::PanelTab) [ SAssignNew(UserAnnotationsPanel, SUserAnnotationsPanel) .HostTimingView(TimingView) ];
408 Вызывает DockTab->SetOnTabClosed(SDockTab::FOnTabClosedCallback::CreateRaw(this, &STimingProfilerWindow::OnUserAnnotationsTabClosed))
409 Вызывает AddOpenTab(DockTab)
411 Возвращает DockTab
```

<a id="sym-980782"></a>

## UE::Insights::TimingProfiler::STimingProfilerWindow::OnUserAnnotationsTabClosed

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimingProfilerWindow.cpp, строка 417 · function

```
END_SLATE_FUNCTION_BUILD_OPTIMIZATION void UE::Insights::TimingProfiler::STimingProfilerWindow::OnUserAnnotationsTabClosed(TSharedRef<SDockTab> TabBeingClosed)
```

AST · строки 417–423

```
419 Вызывает FTimingProfilerManager::Get()->SetUserAnnotationsViewVisible(false)
420 Записывает в UserAnnotationsPanel значение nullptr
422 Вызывает RemoveOpenTab(TabBeingClosed)
```

<a id="sym-980783"></a>

## UE::Insights::TimingProfiler::STimingProfilerWindow::Construct

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimingProfilerWindow.cpp, строка 427 · function

```
void UE::Insights::TimingProfiler::STimingProfilerWindow::Construct(const FArguments & InArgs,const TSharedRef<SDockTab> & ConstructUnderMajorTab,const TSharedPtr<SWindow> & ConstructUnderWindow)
```

AST · строки 427–436

```
429 Объявляет — TSharedPtr<FTimingProfilerManager> TimingProfilerManager = FTimingProfilerManager::Get();
430 Вызывает ensure(TimingProfilerManager.IsValid())
432 Вызывает SetCommandList(TimingProfilerManager->GetCommandList())
434 Объявляет — SMajorTabWindow::FArguments Args;
435 Вызывает SMajorTabWindow::Construct(Args, ConstructUnderMajorTab, ConstructUnderWindow)
```

<a id="sym-980784"></a>

## UE::Insights::TimingProfiler::STimingProfilerWindow::CreateWorkspaceMenuGroup

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimingProfilerWindow.cpp, строка 440 · function

```
TSharedRef<FWorkspaceItem> UE::Insights::TimingProfiler::STimingProfilerWindow::CreateWorkspaceMenuGroup()
```

AST · строки 440–443

```
442 Возвращает GetTabManager()->AddLocalWorkspaceMenuCategory(LOCTEXT("TimingProfilerMenuGroupName", "Timing Insights"))
```

<a id="sym-980785"></a>

## UE::Insights::TimingProfiler::STimingProfilerWindow::RegisterTabSpawners

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimingProfilerWindow.cpp, строка 447 · function

```
void UE::Insights::TimingProfiler::STimingProfilerWindow::RegisterTabSpawners()
```

AST · строки 447–528

```
449 Вызывает check(GetTabManager().IsValid())
450 Объявляет — FTabManager* TabManagerPtr = GetTabManager().Get();
451 Вызывает check(GetWorkspaceMenuGroup().IsValid())
452 Объявляет — const TSharedRef<FWorkspaceItem> Group = GetWorkspaceMenuGroup().ToSharedRef();
454 Объявляет — IUnrealInsightsModule& InsightsModule = FModuleManager::LoadModuleChecked<IUnrealInsightsModule>("TraceInsights");
455 Объявляет — const FInsightsMajorTabConfig& Config = InsightsModule.FindMajorTabConfig(FInsightsManagerTabs::TimingProfilerTabId);
457 Если (Config.ShouldRegisterMinorTab(FTimingProfilerTabs::FramesTrackID))
459   Вызывает TabManagerPtr->RegisterTabSpawner(FTimingProfilerTabs::FramesTrackID, FOnSpawnTab::CreateRaw(this, &STimingProfilerWindow::SpawnTab_FramesTrack)) .SetDisplayName(LOCTEXT("FramesTrackTabTitle", "Frames")) .SetIcon(FSlateIcon(FInsightsStyle::GetStyleSetName(), "Icons.FramesTrack")) .SetGroup(Group)
465 Если (Config.ShouldRegisterMinorTab(FTimingProfilerTabs::TimingViewID))
467   Вызывает TabManagerPtr->RegisterTabSpawner(FTimingProfilerTabs::TimingViewID, FOnSpawnTab::CreateRaw(this, &STimingProfilerWindow::SpawnTab_TimingView)) .SetDisplayName(LOCTEXT("TimingViewTabTitle", "Timing View")) .SetIcon(FSlateIcon(FInsightsStyle::GetStyleSetName(), "Icons.TimingView")) .SetGroup(Group)
473 Если (Config.ShouldRegisterMinorTab(FTimingProfilerTabs::TimersID))
475   Вызывает TabManagerPtr->RegisterTabSpawner(FTimingProfilerTabs::TimersID, FOnSpawnTab::CreateRaw(this, &STimingProfilerWindow::SpawnTab_Timers)) .SetDisplayName(LOCTEXT("TimersTabTitle", "Timers")) .SetIcon(FSlateIcon(FInsightsStyle::GetStyleSetName(), "Icons.TimersView")) .SetGroup(Group)
481 Если (Config.ShouldRegisterMinorTab(FTimingProfilerTabs::CallersID))
483   Вызывает TabManagerPtr->RegisterTabSpawner(FTimingProfilerTabs::CallersID, FOnSpawnTab::CreateRaw(this, &STimingProfilerWindow::SpawnTab_Callers)) .SetDisplayName(LOCTEXT("CallersTabTitle", "Callers")) .SetIcon(FSlateIcon(FInsightsStyle::GetStyleSetName(), "Icons.CallersView")) .SetGroup(Group)
489 Если (Config.ShouldRegisterMinorTab(FTimingProfilerTabs::CalleesID))
491   Вызывает TabManagerPtr->RegisterTabSpawner(FTimingProfilerTabs::CalleesID, FOnSpawnTab::CreateRaw(this, &STimingProfilerWindow::SpawnTab_Callees)) .SetDisplayName(LOCTEXT("CalleesTabTitle", "Callees")) .SetIcon(FSlateIcon(FInsightsStyle::GetStyleSetName(), "Icons.CalleesView")) .SetGroup(Group)
497 Если (Config.ShouldRegisterMinorTab(FTimingProfilerTabs::StatsCountersID))
499   Вызывает TabManagerPtr->RegisterTabSpawner(FTimingProfilerTabs::StatsCountersID, FOnSpawnTab::CreateRaw(this, &STimingProfilerWindow::SpawnTab_StatsCounters)) .SetDisplayName(LOCTEXT("StatsCountersTabTitle", "Counters")) .SetIcon(FSlateIcon(FInsightsStyle::GetStyleSetName(), "Icons.CountersView")) .SetGroup(Group)
505 Если (Config.ShouldRegisterMinorTab(FTimingProfilerTabs::LogViewID))
507   Вызывает TabManagerPtr->RegisterTabSpawner(FTimingProfilerTabs::LogViewID, FOnSpawnTab::CreateRaw(this, &STimingProfilerWindow::SpawnTab_LogView)) .SetDisplayName(LOCTEXT("LogViewTabTitle", "Log View")) .SetIcon(FSlateIcon(FInsightsStyle::GetStyleSetName(), "Icons.LogView")) .SetGroup(Group)
513 Если (Config.ShouldRegisterMinorTab(FTimingProfilerTabs::ModulesViewID))
515   Вызывает TabManagerPtr->RegisterTabSpawner(FTimingProfilerTabs::ModulesViewID, FOnSpawnTab::CreateRaw(this, &STimingProfilerWindow::SpawnTab_ModulesView)) .SetDisplayName(LOCTEXT("ModulesViewTabTitle", "Modules")) .SetIcon(FSlateIcon(FInsightsStyle::GetStyleSetName(), "Icons.ModulesView")) .SetGroup(Group)
521 Если (Config.ShouldRegisterMinorTab(FTimingProfilerTabs::UserAnnotationsID))
523   Вызывает TabManagerPtr->RegisterTabSpawner(FTimingProfilerTabs::UserAnnotationsID, FOnSpawnTab::CreateRaw(this, &STimingProfilerWindow::SpawnTab_UserAnnotations)) .SetDisplayName(LOCTEXT("UserAnnotationsTabTitle", "Annotations")) .SetIcon(FSlateIcon(FInsightsStyle::GetStyleSetName(), "Icons.Annotation")) .SetGroup(Group)
```

<a id="sym-980786"></a>

## UE::Insights::TimingProfiler::STimingProfilerWindow::CreateDefaultTabLayout

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimingProfilerWindow.cpp, строка 533 · function

```
BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION TSharedRef<FTabManager::FLayout> UE::Insights::TimingProfiler::STimingProfilerWindow::CreateDefaultTabLayout() const
```

AST · строки 533–598

```
535 Возвращает FTabManager::NewLayout("InsightsTimingProfilerLayout_v1.3") ->AddArea ( FTabManager::NewPrimaryArea() ->SetOrientation(Orient_Horizontal) ->Split ( FTabManager::NewSplitter() ->SetSizeCoefficient(0.65f) ->SetOrientation(Orient_Vertical) ->Split ( FTabManager::NewStack() ->SetSizeCoefficient(0.1f) ->SetHideTabWell(true) ->AddTab(FTimingProfilerTabs::FramesTrackID, ETabState::OpenedTab) ) ->Split ( FTabManager::NewStack() ->SetSizeCoefficient(0.5f) ->SetHideTabWell(true) ->AddTab(FTimingProfilerTabs::TimingViewID, ETabState::OpenedTab) ) ->Split ( FTabManager::NewStack() ->SetSizeCoefficient(0.2f) ->SetHideTabWell(true) ->AddTab(FTimingProfilerTabs::LogViewID, ETabState::OpenedTab) ->AddTab(FTimingProfilerTabs::ModulesViewID, ETabState::OpenedTab) ) ) ->Split ( FTabManager::NewSplitter() ->SetSizeCoefficient(0.35f) ->SetOrientation(Orient_Vertical) ->Split ( FTabManager::NewStack() ->SetSizeCoefficient(0.67f) ->AddTab(FTimingProfilerTabs::TimersID, ETabState::OpenedTab) ->AddTab(FTimingProfilerTabs::StatsCountersID, ETabState::OpenedTab) ->AddTab(FTimingProfilerTabs::UserAnnotationsID, ETabState::OpenedTab) ->SetForegroundTab(FTimingProfilerTabs::TimersID) ) ->Split ( FTabManager::NewStack() ->SetSizeCoefficient(0.165f) ->SetHideTabWell(true) ->AddTab(FTimingProfilerTabs::CallersID, ETabState::OpenedTab) ) ->Split ( FTabManager::NewStack() ->SetSizeCoefficient(0.165f) ->SetHideTabWell(true) ->AddTab(FTimingProfilerTabs::CalleesID, ETabState::OpenedTab) ) ) )
```

<a id="sym-980787"></a>

## UE::Insights::TimingProfiler::STimingProfilerWindow::CreateToolbar

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimingProfilerWindow.cpp, строка 603 · function

```
END_SLATE_FUNCTION_BUILD_OPTIMIZATION TSharedRef<SWidget> UE::Insights::TimingProfiler::STimingProfilerWindow::CreateToolbar(TSharedPtr<FExtender> Extender)
```

AST · строки 603–609

```
605 Объявляет — IUnrealInsightsModule& InsightsModule = FModuleManager::LoadModuleChecked<IUnrealInsightsModule>("TraceInsights");
606 Объявляет — const FInsightsMajorTabConfig& Config = InsightsModule.FindMajorTabConfig(FInsightsManagerTabs::TimingProfilerTabId);
608 Возвращает SNew(STimingProfilerToolbar, Config).ToolbarExtender(Extender)
```

<a id="sym-980788"></a>

## UE::Insights::TimingProfiler::STimingProfilerWindow::OnTimeSelectionChanged

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimingProfilerWindow.cpp, строка 613 · function

```
void UE::Insights::TimingProfiler::STimingProfilerWindow::OnTimeSelectionChanged(Timing::ETimeChangedFlags InFlags,double InStartTime,double InEndTime)
```

AST · строки 613–619

```
615 Если (InFlags != Timing::ETimeChangedFlags::Interactive)
617   Вызывает FTimingProfilerManager::Get()->SetSelectedTimeRange(InStartTime, InEndTime)
```

<a id="sym-980789"></a>

## UE::Insights::TimingProfiler::STimingProfilerWindow::GetTimerColor

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimingProfilerWindow.cpp, строка 623 · function

```
bool UE::Insights::TimingProfiler::STimingProfilerWindow::GetTimerColor(uint32 TimerId,FLinearColor & OutColor)
```

AST · строки 623–632

```
625 Если (TimerColors.Contains(TimerId))
627   Записывает в OutColor значение *TimerColors.Find(TimerId)
628   Возвращает true
631 Возвращает false
```

<a id="sym-980790"></a>

## UE::Insights::TimingProfiler::STimingProfilerWindow::SetTimerColor

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimingProfilerWindow.cpp, строка 636 · function

```
void UE::Insights::TimingProfiler::STimingProfilerWindow::SetTimerColor(uint32 TimerId,FLinearColor Color)
```

AST · строки 636–690

```
638 Вызывает TimerColors.Add(TimerId, Color)
639 Объявляет — const FLinearColor BorderColor(Color.R + 0.4f, Color.G + 0.4f, Color.B + 0.4f, 1.0f);
641 Если (TimingView.IsValid())
643   Объявляет — TSharedPtr<FTimingGraphTrack> GraphTrack = TimingView->GetMainTimingGraphTrack();
644   Если (GraphTrack.IsValid())
646     Перебор — for (const TSharedPtr<FGraphSeries>& Series : GraphTrack->GetSeries())
648       Если (Series->Is<FTimingGraphSeries>())
650         Если (Series->As<FTimingGraphSeries>().IsTimer(TimerId))
652           Вызывает Series->SetColor(Color, BorderColor)
659 Если (FrameTrack.IsValid())
661   Перебор — for (const TSharedPtr<FFrameTrackSeries>& Series : FrameTrack->GetSeries())
663     Если (Series->Is<FTimerFrameStatsTrackSeries>())
665       Если (Series->As<FTimerFrameStatsTrackSeries>().GetTimerId() == TimerId)
667         Вызывает Series->SetColor(Color)
673 Если (CallersTreeView.IsValid())
675   Объявляет — FTimerNodePtr TimerNode = CallersTreeView->GetTimerNode(TimerId);
676   Если (TimerNode.IsValid())
678     Вызывает TimerNode->SetColor(Color)
682 Если (CalleesTreeView.IsValid())
684   Объявляет — FTimerNodePtr TimerNode = CalleesTreeView->GetTimerNode(TimerId);
685   Если (TimerNode.IsValid())
687     Вызывает TimerNode->SetColor(Color)
```

<a id="sym-980791"></a>

## UE::Insights::TimingProfiler::STimingProfilerWindow::IsTimerAddedToGraphs

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimingProfilerWindow.cpp, строка 694 · function

```
bool UE::Insights::TimingProfiler::STimingProfilerWindow::IsTimerAddedToGraphs(uint32 TimerId) const
```

AST · строки 694–713

```
696 Если (FrameTrack.IsValid() && FrameTrack->HasAnySeriesForTimer(TimerId))
699   Возвращает true
702 Если (TimingView.IsValid())
704   Объявляет — TSharedPtr<FTimingGraphTrack> GraphTrack = TimingView->GetMainTimingGraphTrack();
705   Если (GraphTrack.IsValid() && GraphTrack->HasAnySeriesForTimer(TimerId))
708     Возвращает true
712 Возвращает false
```

<a id="sym-980792"></a>

## UE::Insights::TimingProfiler::STimingProfilerWindow::OnTimerAddedToGraphsChanged

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimingProfilerWindow.cpp, строка 717 · function

```
void UE::Insights::TimingProfiler::STimingProfilerWindow::OnTimerAddedToGraphsChanged(uint32 TimerId)
```

AST · строки 717–756

```
719 Объявляет — const bool bIsAddedToGraphs = IsTimerAddedToGraphs(TimerId);
720 Объявляет — FLinearColor ColorOverride;
722 Если (TimersView.IsValid())
724   Объявляет — FTimerNodePtr TimerNode = TimersView->GetTimerNode(TimerId);
725   Если (TimerNode.IsValid())
727     Вызывает TimerNode->SetAddedToGraphsFlag(bIsAddedToGraphs)
731 Если (CallersTreeView.IsValid())
733   Объявляет — FTimerNodePtr TimerNode = CallersTreeView->GetTimerNode(TimerId);
734   Если (TimerNode.IsValid())
736     Вызывает TimerNode->SetAddedToGraphsFlag(bIsAddedToGraphs)
737     Если (GetTimerColor(TimerId, ColorOverride))
739       Вызывает TimerNode->SetColor(ColorOverride)
744 Если (CalleesTreeView.IsValid())
746   Объявляет — FTimerNodePtr TimerNode = CalleesTreeView->GetTimerNode(TimerId);
747   Если (TimerNode.IsValid())
749     Вызывает TimerNode->SetAddedToGraphsFlag(bIsAddedToGraphs)
750     Если (GetTimerColor(TimerId, ColorOverride))
752       Вызывает TimerNode->SetColor(ColorOverride)
```

<a id="sym-980793"></a>

## UE::Insights::TimingProfiler::STimingProfilerWindow::STimingProfilerWindow

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimingProfilerWindow.h, строка 33 · prototype

```
UE::Insights::TimingProfiler::STimingProfilerWindow::STimingProfilerWindow()
```

[Разбор связанной реализации](symbols-0981.md#sym-980761)

Комментарий исходника

```
Default constructor.
```

<a id="sym-980794"></a>

## UE::Insights::TimingProfiler::STimingProfilerWindow::~STimingProfilerWindow

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimingProfilerWindow.h, строка 36 · prototype

```
UE::Insights::TimingProfiler::STimingProfilerWindow::~STimingProfilerWindow()
```

[Разбор связанной реализации](symbols-0981.md#sym-980762)

Комментарий исходника

```
Virtual destructor.
```

<a id="sym-980795"></a>

## UE::Insights::TimingProfiler::STimingProfilerWindow::SLATE_BEGIN_ARGS

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimingProfilerWindow.h, строка 38 · function

```
UE::Insights::TimingProfiler::STimingProfilerWindow::SLATE_BEGIN_ARGS(STimingProfilerWindow)
```

AST · строки 38–38

```
38 Пустое тело функции.
```

<a id="sym-980796"></a>

## UE::Insights::TimingProfiler::STimingProfilerWindow::SLATE_END_ARGS

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimingProfilerWindow.h, строка 39 · prototype

```
UE::Insights::TimingProfiler::STimingProfilerWindow::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-980797"></a>

## UE::Insights::TimingProfiler::STimingProfilerWindow::Construct

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimingProfilerWindow.h, строка 44 · prototype

```
void UE::Insights::TimingProfiler::STimingProfilerWindow::Construct(const FArguments & InArgs,const TSharedRef<SDockTab> & ConstructUnderMajorTab,const TSharedPtr<SWindow> & ConstructUnderWindow)
```

[Разбор связанной реализации](symbols-0981.md#sym-980783)

Комментарий исходника

```
Constructs this widget.
```

<a id="sym-980798"></a>

## UE::Insights::TimingProfiler::STimingProfilerWindow::GetTimingView

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimingProfilerWindow.h, строка 46 · function

```
TSharedPtr<STimingView> UE::Insights::TimingProfiler::STimingProfilerWindow::GetTimingView() const
```

AST · строки 46–46

```
46 Возвращает TimingView
```

<a id="sym-980799"></a>

## UE::Insights::TimingProfiler::STimingProfilerWindow::GetTimersView

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimingProfilerWindow.h, строка 47 · function

```
TSharedPtr<STimersView> UE::Insights::TimingProfiler::STimingProfilerWindow::GetTimersView() const
```

AST · строки 47–47

```
47 Возвращает TimersView
```

<a id="sym-980800"></a>

## UE::Insights::TimingProfiler::STimingProfilerWindow::GetCallersTreeView

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimingProfilerWindow.h, строка 48 · function

```
TSharedPtr<STimerTreeView> UE::Insights::TimingProfiler::STimingProfilerWindow::GetCallersTreeView() const
```

AST · строки 48–48

```
48 Возвращает CallersTreeView
```

<a id="sym-980801"></a>

## UE::Insights::TimingProfiler::STimingProfilerWindow::GetCalleesTreeView

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimingProfilerWindow.h, строка 49 · function

```
TSharedPtr<STimerTreeView> UE::Insights::TimingProfiler::STimingProfilerWindow::GetCalleesTreeView() const
```

AST · строки 49–49

```
49 Возвращает CalleesTreeView
```

<a id="sym-980802"></a>

## UE::Insights::TimingProfiler::STimingProfilerWindow::GetStatsView

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimingProfilerWindow.h, строка 50 · function

```
TSharedPtr<SStatsView> UE::Insights::TimingProfiler::STimingProfilerWindow::GetStatsView() const
```

AST · строки 50–50

```
50 Возвращает StatsView
```

<a id="sym-980803"></a>

## UE::Insights::TimingProfiler::STimingProfilerWindow::GetLogView

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimingProfilerWindow.h, строка 51 · function

```
TSharedPtr<SLogView> UE::Insights::TimingProfiler::STimingProfilerWindow::GetLogView() const
```

AST · строки 51–51

```
51 Возвращает LogView
```

<a id="sym-980804"></a>

## UE::Insights::TimingProfiler::STimingProfilerWindow::GetFrameView

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimingProfilerWindow.h, строка 52 · function

```
TSharedPtr<SFrameTrack> UE::Insights::TimingProfiler::STimingProfilerWindow::GetFrameView() const
```

AST · строки 52–52

```
52 Возвращает FrameTrack
```

<a id="sym-980805"></a>

## UE::Insights::TimingProfiler::STimingProfilerWindow::GetTimerColor

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimingProfilerWindow.h, строка 55 · prototype

```
bool UE::Insights::TimingProfiler::STimingProfilerWindow::GetTimerColor(uint32 TimerId,FLinearColor & OutColor)
```

[Разбор связанной реализации](symbols-0981.md#sym-980789)

Комментарий исходника

```
Gets the color of a given timer, returns true if successful, false if the timer was not found.
```

<a id="sym-980806"></a>

## UE::Insights::TimingProfiler::STimingProfilerWindow::SetTimerColor

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimingProfilerWindow.h, строка 57 · prototype

```
void UE::Insights::TimingProfiler::STimingProfilerWindow::SetTimerColor(uint32 TimerId,FLinearColor Color)
```

[Разбор связанной реализации](symbols-0981.md#sym-980790)

Комментарий исходника

```
Updates the TMap and propagates the color to any relevant graphs and nodes.
```

<a id="sym-980807"></a>

## UE::Insights::TimingProfiler::STimingProfilerWindow::IsTimerAddedToGraphs

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimingProfilerWindow.h, строка 59 · prototype

```
bool UE::Insights::TimingProfiler::STimingProfilerWindow::IsTimerAddedToGraphs(uint32 TimerId) const
```

[Разбор связанной реализации](symbols-0981.md#sym-980791)

<a id="sym-980808"></a>

## UE::Insights::TimingProfiler::STimingProfilerWindow::OnTimerAddedToGraphsChanged

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimingProfilerWindow.h, строка 60 · prototype

```
void UE::Insights::TimingProfiler::STimingProfilerWindow::OnTimerAddedToGraphsChanged(uint32 TimerId)
```

[Разбор связанной реализации](symbols-0981.md#sym-980792)

<a id="sym-980809"></a>

## UE::Insights::TimingProfiler::STimingProfilerWindow::GetAnalyticsEventName

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimingProfilerWindow.h, строка 63 · prototype

```
const TCHAR * UE::Insights::TimingProfiler::STimingProfilerWindow::GetAnalyticsEventName() const
```

[Разбор связанной реализации](symbols-0981.md#sym-980763)

<a id="sym-980810"></a>

## UE::Insights::TimingProfiler::STimingProfilerWindow::CreateWorkspaceMenuGroup

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimingProfilerWindow.h, строка 64 · prototype

```
TSharedRef<FWorkspaceItem> UE::Insights::TimingProfiler::STimingProfilerWindow::CreateWorkspaceMenuGroup()
```

[Разбор связанной реализации](symbols-0981.md#sym-980784)

<a id="sym-980811"></a>

## UE::Insights::TimingProfiler::STimingProfilerWindow::RegisterTabSpawners

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimingProfilerWindow.h, строка 65 · prototype

```
void UE::Insights::TimingProfiler::STimingProfilerWindow::RegisterTabSpawners()
```

[Разбор связанной реализации](symbols-0981.md#sym-980785)

<a id="sym-980812"></a>

## UE::Insights::TimingProfiler::STimingProfilerWindow::CreateDefaultTabLayout

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimingProfilerWindow.h, строка 66 · prototype

```
TSharedRef<FTabManager::FLayout> UE::Insights::TimingProfiler::STimingProfilerWindow::CreateDefaultTabLayout() const
```

Реализация для этой записи пока не установлена.

<a id="sym-980813"></a>

## UE::Insights::TimingProfiler::STimingProfilerWindow::CreateToolbar

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimingProfilerWindow.h, строка 67 · prototype

```
TSharedRef<SWidget> UE::Insights::TimingProfiler::STimingProfilerWindow::CreateToolbar(TSharedPtr<FExtender> Extender)
```

Реализация для этой записи пока не установлена.

<a id="sym-980814"></a>

## UE::Insights::TimingProfiler::STimingProfilerWindow::SpawnTab_FramesTrack

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimingProfilerWindow.h, строка 70 · prototype

```
TSharedRef<SDockTab> UE::Insights::TimingProfiler::STimingProfilerWindow::SpawnTab_FramesTrack(const FSpawnTabArgs & Args)
```

Реализация для этой записи пока не установлена.

<a id="sym-980815"></a>

## UE::Insights::TimingProfiler::STimingProfilerWindow::OnFramesTrackTabClosed

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimingProfilerWindow.h, строка 71 · prototype

```
void UE::Insights::TimingProfiler::STimingProfilerWindow::OnFramesTrackTabClosed(TSharedRef<SDockTab> TabBeingClosed)
```

Реализация для этой записи пока не установлена.

<a id="sym-980816"></a>

## UE::Insights::TimingProfiler::STimingProfilerWindow::SpawnTab_TimingView

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimingProfilerWindow.h, строка 73 · prototype

```
TSharedRef<SDockTab> UE::Insights::TimingProfiler::STimingProfilerWindow::SpawnTab_TimingView(const FSpawnTabArgs & Args)
```

Реализация для этой записи пока не установлена.

<a id="sym-980817"></a>

## UE::Insights::TimingProfiler::STimingProfilerWindow::OnTimingViewTabClosed

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimingProfilerWindow.h, строка 74 · prototype

```
void UE::Insights::TimingProfiler::STimingProfilerWindow::OnTimingViewTabClosed(TSharedRef<SDockTab> TabBeingClosed)
```

Реализация для этой записи пока не установлена.

<a id="sym-980818"></a>

## UE::Insights::TimingProfiler::STimingProfilerWindow::SpawnTab_Timers

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimingProfilerWindow.h, строка 76 · prototype

```
TSharedRef<SDockTab> UE::Insights::TimingProfiler::STimingProfilerWindow::SpawnTab_Timers(const FSpawnTabArgs & Args)
```

Реализация для этой записи пока не установлена.

<a id="sym-980819"></a>

## UE::Insights::TimingProfiler::STimingProfilerWindow::OnTimersTabClosed

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimingProfilerWindow.h, строка 77 · prototype

```
void UE::Insights::TimingProfiler::STimingProfilerWindow::OnTimersTabClosed(TSharedRef<SDockTab> TabBeingClosed)
```

Реализация для этой записи пока не установлена.

<a id="sym-980820"></a>

## UE::Insights::TimingProfiler::STimingProfilerWindow::SpawnTab_Callers

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimingProfilerWindow.h, строка 79 · prototype

```
TSharedRef<SDockTab> UE::Insights::TimingProfiler::STimingProfilerWindow::SpawnTab_Callers(const FSpawnTabArgs & Args)
```

Реализация для этой записи пока не установлена.

<a id="sym-980821"></a>

## UE::Insights::TimingProfiler::STimingProfilerWindow::OnCallersTabClosed

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimingProfilerWindow.h, строка 80 · prototype

```
void UE::Insights::TimingProfiler::STimingProfilerWindow::OnCallersTabClosed(TSharedRef<SDockTab> TabBeingClosed)
```

Реализация для этой записи пока не установлена.

<a id="sym-980822"></a>

## UE::Insights::TimingProfiler::STimingProfilerWindow::SpawnTab_Callees

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimingProfilerWindow.h, строка 82 · prototype

```
TSharedRef<SDockTab> UE::Insights::TimingProfiler::STimingProfilerWindow::SpawnTab_Callees(const FSpawnTabArgs & Args)
```

Реализация для этой записи пока не установлена.

<a id="sym-980823"></a>

## UE::Insights::TimingProfiler::STimingProfilerWindow::OnCalleesTabClosed

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimingProfilerWindow.h, строка 83 · prototype

```
void UE::Insights::TimingProfiler::STimingProfilerWindow::OnCalleesTabClosed(TSharedRef<SDockTab> TabBeingClosed)
```

Реализация для этой записи пока не установлена.

<a id="sym-980824"></a>

## UE::Insights::TimingProfiler::STimingProfilerWindow::SpawnTab_StatsCounters

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimingProfilerWindow.h, строка 85 · prototype

```
TSharedRef<SDockTab> UE::Insights::TimingProfiler::STimingProfilerWindow::SpawnTab_StatsCounters(const FSpawnTabArgs & Args)
```

Реализация для этой записи пока не установлена.

<a id="sym-980825"></a>

## UE::Insights::TimingProfiler::STimingProfilerWindow::OnStatsCountersTabClosed

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimingProfilerWindow.h, строка 86 · prototype

```
void UE::Insights::TimingProfiler::STimingProfilerWindow::OnStatsCountersTabClosed(TSharedRef<SDockTab> TabBeingClosed)
```

Реализация для этой записи пока не установлена.

<a id="sym-980826"></a>

## UE::Insights::TimingProfiler::STimingProfilerWindow::SpawnTab_LogView

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimingProfilerWindow.h, строка 88 · prototype

```
TSharedRef<SDockTab> UE::Insights::TimingProfiler::STimingProfilerWindow::SpawnTab_LogView(const FSpawnTabArgs & Args)
```

Реализация для этой записи пока не установлена.

<a id="sym-980827"></a>

## UE::Insights::TimingProfiler::STimingProfilerWindow::OnLogViewTabClosed

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimingProfilerWindow.h, строка 89 · prototype

```
void UE::Insights::TimingProfiler::STimingProfilerWindow::OnLogViewTabClosed(TSharedRef<SDockTab> TabBeingClosed)
```

Реализация для этой записи пока не установлена.

<a id="sym-980828"></a>

## UE::Insights::TimingProfiler::STimingProfilerWindow::SpawnTab_ModulesView

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimingProfilerWindow.h, строка 91 · prototype

```
TSharedRef<SDockTab> UE::Insights::TimingProfiler::STimingProfilerWindow::SpawnTab_ModulesView(const FSpawnTabArgs & Args)
```

Реализация для этой записи пока не установлена.

<a id="sym-980829"></a>

## UE::Insights::TimingProfiler::STimingProfilerWindow::OnModulesViewClosed

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimingProfilerWindow.h, строка 92 · prototype

```
void UE::Insights::TimingProfiler::STimingProfilerWindow::OnModulesViewClosed(TSharedRef<SDockTab> TabBeingClosed)
```

Реализация для этой записи пока не установлена.

<a id="sym-980830"></a>

## UE::Insights::TimingProfiler::STimingProfilerWindow::SpawnTab_UserAnnotations

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimingProfilerWindow.h, строка 94 · prototype

```
TSharedRef<SDockTab> UE::Insights::TimingProfiler::STimingProfilerWindow::SpawnTab_UserAnnotations(const FSpawnTabArgs & Args)
```

Реализация для этой записи пока не установлена.

<a id="sym-980831"></a>

## UE::Insights::TimingProfiler::STimingProfilerWindow::OnUserAnnotationsTabClosed

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimingProfilerWindow.h, строка 95 · prototype

```
void UE::Insights::TimingProfiler::STimingProfilerWindow::OnUserAnnotationsTabClosed(TSharedRef<SDockTab> TabBeingClosed)
```

Реализация для этой записи пока не установлена.

<a id="sym-980832"></a>

## UE::Insights::TimingProfiler::STimingProfilerWindow::OnTimeSelectionChanged

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/STimingProfilerWindow.h, строка 97 · prototype

```
void UE::Insights::TimingProfiler::STimingProfilerWindow::OnTimeSelectionChanged(Timing::ETimeChangedFlags InFlags,double InStartTime,double InEndTime)
```

[Разбор связанной реализации](symbols-0981.md#sym-980788)

<a id="sym-980833"></a>

## UE::Insights::TimingProfiler::__anon712dac240111::NotifyAnnotationSaveFailed

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SUserAnnotationsPanel.cpp, строка 54 · function

```
void UE::Insights::TimingProfiler::__anon712dac240111::NotifyAnnotationSaveFailed()
```

AST · строки 54–65

```
56 Объявляет — FNotificationInfo Info(NSLOCTEXT("UE::Insights::TimingProfiler", "AnnotationUpdateFailed", "Failed to update annotation. The sidecar .ini file may be read-only."));
59 Записывает в Info.ExpireDuration значение 5.0f
60 Объявляет — TSharedPtr<SNotificationItem> Item = FSlateNotificationManager::Get().AddNotification(Info);
61 Если (Item.IsValid())
63   Вызывает Item->SetCompletionState(SNotificationItem::CS_Fail)
```

<a id="sym-980834"></a>

## UE::Insights::TimingProfiler::SUserAnnotationTableRow::SLATE_BEGIN_ARGS

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SUserAnnotationsPanel.cpp, строка 89 · function

```
UE::Insights::TimingProfiler::SUserAnnotationTableRow::SLATE_BEGIN_ARGS(SUserAnnotationTableRow)
```

AST · строки 89–89

```
89 Пустое тело функции.
```

<a id="sym-980835"></a>

## UE::Insights::TimingProfiler::SUserAnnotationTableRow::SLATE_ARGUMENT

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SUserAnnotationsPanel.cpp, строка 90 · function

```
UE::Insights::TimingProfiler::SUserAnnotationTableRow::SLATE_ARGUMENT(TSharedPtr<FUserAnnotation>,AnnotationPtr)
```

Границы Ctags · строки 90–104

```
98 Записывает в AnnotationPtr значение InArgs._AnnotationPtr
99 Записывает в AggregationMode значение InArgs._AggregationMode
100 Записывает в WeakStore значение InArgs._AnnotationStore
101 Записывает в WeakHostTimingView значение InArgs._HostTimingView
102 Вызывает SMultiColumnTableRow<TSharedPtr<FUserAnnotation>>::Construct( SMultiColumnTableRow<TSharedPtr<FUserAnnotation>>::FArguments(), InOwnerTable)
```

<a id="sym-980836"></a>

## UE::Insights::TimingProfiler::SUserAnnotationTableRow::GenerateWidgetForColumn

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SUserAnnotationsPanel.cpp, строка 106 · function

```
TSharedRef<SWidget> UE::Insights::TimingProfiler::SUserAnnotationTableRow::GenerateWidgetForColumn(const FName & ColumnName)
```

AST · строки 106–408

```
108 Если (!AnnotationPtr.IsValid())
110   Возвращает SNullWidget::NullWidget
113 Объявляет — const FUserAnnotation& Annotation = *AnnotationPtr;
115 Если (ColumnName == UserAnnotationColumns::VisibleColumnID)
117   Объявляет — const FGuid AnnotationId = Annotation.Id;
118   Объявляет — TWeakPtr<FUserAnnotationStore> StoreWeak = WeakStore;
119   Возвращает SNew(SCheckBox) .IsChecked(Annotation.bVisible ? ECheckBoxState::Checked : ECheckBoxState::Unchecked) .OnCheckStateChanged_Lambda([AnnotationId, StoreWeak](ECheckBoxState NewState) { TSharedPtr<FUserAnnotationStore> Store = StoreWeak.Pin(); if (!Store.IsValid()) { return; } const FUserAnnotation* Live = Store->FindAnnotation(AnnotationId); if (!Live) { return; } FUserAnnotation Updated = *Live; Updated.bVisible = (NewState == ECheckBoxState::Checked); Updated.ModifiedAt = FDateTime::UtcNow(); if (!Store->UpdateAnnotation(Updated)) { NotifyAnnotationSaveFailed(); } })
143 Если (ColumnName == UserAnnotationColumns::ColorColumnID)
145   Объявляет — const FGuid AnnotationId = Annotation.Id;
146   Объявляет — TWeakPtr<FUserAnnotationStore> StoreWeak = WeakStore;
148   Возвращает SNew(SBox) .Padding(FMargin(0.0f, 2.0f)) [ SNew(SBox) .WidthOverride(15.0f) .HeightOverride(15.0f) [ SNew(SBorder) .BorderImage(FAppStyle::Get().GetBrush("WhiteBrush")) .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) .BorderBackgroundColor_Lambda([AnnotationId, StoreWeak]() { TSharedPtr<FUserAnnotationStore> Store = StoreWeak.Pin(); if (Store.IsValid()) { if (const FUserAnnotation* Live = Store->FindAnnotation(AnnotationId)) { return FSlateColor(Live->Color); } } return FSlateColor(FLinearColor::White); }) .OnMouseButtonDown_Lambda([AnnotationId, StoreWeak](const FGeometry&, const FPointerEvent&) -> FReply { TSharedPtr<FUserAnnotationStore> Store = StoreWeak.Pin(); if (!Store.IsValid()) { return FReply::Unhandled(); } const FUserAnnotation* Live = Store->FindAnnotation(AnnotationId); if (!Live) { return FReply::Unhandled(); } FColorPickerArgs Args; Args.InitialColor = Live->Color; Args.bUseAlpha = false; Args.bIsModal = true; Args.OnColorCommitted = FOnLinearColorValueChanged::CreateLambda( [AnnotationId, StoreWeak](FLinearColor NewColor) { TSharedPtr<FUserAnnotationStore> Store = StoreWeak.Pin(); if (!Store.IsValid()) { return; } const FUserAnnotation* CommitLive = Store->FindAnnotation(AnnotationId); if (!CommitLive) { return; } FUserAnnotation Updated = *CommitLive; Updated.Color = NewColor; Updated.ModifiedAt = FDateTime::UtcNow(); if (!Store->UpdateAnnotation(Updated)) { NotifyAnnotationSaveFailed(); } }); OpenColorPicker(Args); return FReply::Handled(); }) ] ]
215 Если (ColumnName == UserAnnotationColumns::TypeColumnID)
217   Объявляет — const FText TypeText = Annotation.HasEventAnchor() ? LOCTEXT("TypeEvent", "Event") : Annotation.IsRange() ? LOCTEXT("TypeRange", "Range") : LOCTEXT("TypePoint", "Time");
222   Возвращает SNew(SBox).VAlign(VAlign_Center).Padding(FMargin(4.0f, 0.0f)) [ SNew(STextBlock).Text(TypeText) ]
228 Если (ColumnName == UserAnnotationColumns::TextColumnID)
230   Возвращает SNew(SBox).VAlign(VAlign_Center).Padding(FMargin(4.0f, 0.0f)) [ SNew(STextBlock).Text(FText::FromString(Annotation.Text)) ]
236 Если (ColumnName == UserAnnotationColumns::DescriptionColumnID)
238   Возвращает SNew(SBox).VAlign(VAlign_Center).Padding(FMargin(4.0f, 0.0f)) [ SNew(STextBlock) .Text(FText::FromString(Annotation.Description)) .ToolTipText(Annotation.Description.IsEmpty() ? FText::GetEmpty() : FText::FromString(Annotation.Description)) ]
248 Если (ColumnName == UserAnnotationColumns::TimeColumnID)
251   Объявляет — const FString StartStr = FormatTime(Annotation.Time, FTimeValue::Microsecond);
252   Объявляет — FString TooltipStr = StartStr;
253   Если (Annotation.IsRange())
255     Объявляет — const double Duration = Annotation.EndTime - Annotation.Time;
256     Записывает в TooltipStr значение FString::Printf(TEXT("%s \u2014 %s (%s)"), *StartStr, *FormatTime(Annotation.EndTime, FTimeValue::Microsecond), *FormatTime(Duration, FTimeValue::Microsecond))
261   Возвращает SNew(SBox) .VAlign(VAlign_Center) .Padding(FMargin(4.0f, 0.0f)) [ SNew(STextBlock) .Text(FText::FromString(StartStr)) .ToolTipText(FText::FromString(TooltipStr)) .OverflowPolicy(ETextOverflowPolicy::Ellipsis) ]
272 Если (ColumnName == UserAnnotationColumns::FramesColumnID)
274   Объявляет — FString FrameStr;
275   Объявляет — const bool bGameOnly = (AggregationMode == ETimerAggregationMode::GameFrame);
276   Объявляет — const bool bRenderOnly = (AggregationMode == ETimerAggregationMode::RenderingFrame);
278   Если (Annotation.IsRange())
281     Объявляет — const FString GameStr = (Annotation.GameFrameNumber == Annotation.GameFrameNumberEnd) ? FString::Printf(TEXT("G:%u"), Annotation.GameFrameNumber) : FString::Printf(TEXT("G:%u\u2014%u"), Annotation.GameFrameNumber, Annotation.GameFrameNumberEnd);
284     Объявляет — const FString RenderStr = (Annotation.RenderFrameNumber == Annotation.RenderFrameNumberEnd) ? FString::Printf(TEXT("R:%u"), Annotation.RenderFrameNumber) : FString::Printf(TEXT("R:%u\u2014%u"), Annotation.RenderFrameNumber, Annotation.RenderFrameNumberEnd);
288     Если (bGameOnly)
290       Записывает в FrameStr значение GameStr
292     Иначе
292       Если (bRenderOnly)
294         Записывает в FrameStr значение RenderStr
296       Иначе
298         Записывает в FrameStr значение GameStr + TEXT(" ") + RenderStr
301   Иначе
303     Если (bGameOnly)
305       Записывает в FrameStr значение FString::Printf(TEXT("G:%u"), Annotation.GameFrameNumber)
307     Иначе
307       Если (bRenderOnly)
309         Записывает в FrameStr значение FString::Printf(TEXT("R:%u"), Annotation.RenderFrameNumber)
311       Иначе
313         Записывает в FrameStr значение FString::Printf(TEXT("G:%u R:%u"), Annotation.GameFrameNumber, Annotation.RenderFrameNumber)
316   Возвращает SNew(SBox).VAlign(VAlign_Center).Padding(FMargin(4.0f, 0.0f)) [ SNew(STextBlock).Text(FText::FromString(FrameStr)) ]
322 Если (ColumnName == UserAnnotationColumns::TrackColumnID)
327   Объявляет — const FString ThreadName = Annotation.ThreadName;
329   Объявляет — const bool bHasTargetTrack = !ThreadName.IsEmpty();
334   Объявляет — FUserAnnotationsTimingViewExtender* ExtenderPtr = nullptr;
335   Если (bHasTargetTrack)
337     Объявляет — FTraceInsightsModule& Module = static_cast<FTraceInsightsModule&>( FModuleManager::LoadModuleChecked<IUnrealInsightsModule>("TraceInsights"));
339     Записывает в ExtenderPtr значение &Module.GetUserAnnotationsExtender()
343   Объявляет — TWeakPtr<STimingView> WeakHost = WeakHostTimingView;
344   Объявляет — auto IsTargetHidden = [ExtenderPtr, ThreadName, WeakHost]() -> bool { if (ExtenderPtr == nullptr) { return false; } // Suppress until analysis completes so the warning doesn't pop on mid-load. const TSharedPtr<FInsightsManager> InsightsManager = FInsightsManager::Get(); if (!InsightsManager.IsValid() || !InsightsManager->IsAnalysisComplete()) { return false; } const UE::Insights::Timing::ITimingViewSession* HostSession = WeakHost.Pin().Get(); return !ExtenderPtr->IsTargetThreadTrackVisible(HostSession, ThreadName); };
360   Объявляет — TSharedRef<STextBlock> TextBlock = SNew(STextBlock) .Text_Lambda([ThreadName, IsTargetHidden]() { if (IsTargetHidden()) { return FText::Format(LOCTEXT("TrackHiddenFmt", "(hidden) {0}"), FText::FromString(ThreadName)); } return FText::FromString(ThreadName); }) .ColorAndOpacity_Lambda([IsTargetHidden]() { return IsTargetHidden() ? FSlateColor(FLinearColor(1.0f, 0.6f, 0.2f, 1.0f)) : FSlateColor::UseForeground(); }) .ToolTipText_Lambda([IsTargetHidden]() { return IsTargetHidden() ? LOCTEXT("TrackHiddenTooltip", "The target track for this annotation is currently hidden. " "The annotation still exists but no highlight will render. " "Enable the track via the timing view's Other / All Tracks menu.") : FText::GetEmpty(); });
385   Возвращает SNew(SBox).VAlign(VAlign_Center).Padding(FMargin(4.0f, 0.0f)) [ TextBlock ]
391 Если (ColumnName == UserAnnotationColumns::AuthorColumnID)
393   Возвращает SNew(SBox).VAlign(VAlign_Center).Padding(FMargin(4.0f, 0.0f)) [ SNew(STextBlock).Text(FText::FromString(Annotation.Author)) ]
399 Если (ColumnName == UserAnnotationColumns::SourceColumnID)
401   Возвращает SNew(SBox).VAlign(VAlign_Center).Padding(FMargin(4.0f, 0.0f)) [ SNew(STextBlock).Text(FText::FromString(Annotation.Source)) ]
407 Возвращает SNullWidget::NullWidget
```

<a id="sym-980837"></a>

## UE::Insights::TimingProfiler::SUserAnnotationTableRow::GenerateWidgetForColumn::__anon712dac240202

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SUserAnnotationsPanel.cpp, строка 122 · function

```
UE::Insights::TimingProfiler::SUserAnnotationTableRow::GenerateWidgetForColumn::__anon712dac240202(ECheckBoxState NewState)
```

Лямбда AST · строки 122–140

```
121 Захват лямбды — [AnnotationId, StoreWeak]
123 Объявляет — TSharedPtr<FUserAnnotationStore> Store = StoreWeak.Pin();
124 Если (!Store.IsValid())
126   Завершает вызов без значения
128 Объявляет — const FUserAnnotation* Live = Store->FindAnnotation(AnnotationId);
129 Если (!Live)
131   Завершает вызов без значения
133 Объявляет — FUserAnnotation Updated = *Live;
134 Записывает в Updated.bVisible значение (NewState == ECheckBoxState::Checked)
135 Записывает в Updated.ModifiedAt значение FDateTime::UtcNow()
136 Если (!Store->UpdateAnnotation(Updated))
138   Вызывает NotifyAnnotationSaveFailed()
```

<a id="sym-980838"></a>

## UE::Insights::TimingProfiler::SUserAnnotationTableRow::GenerateWidgetForColumn::__anon712dac240302

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SUserAnnotationsPanel.cpp, строка 160 · function

```
UE::Insights::TimingProfiler::SUserAnnotationTableRow::GenerateWidgetForColumn::__anon712dac240302()
```

Лямбда AST · строки 160–170

```
159 Захват лямбды — [AnnotationId, StoreWeak]
161 Объявляет — TSharedPtr<FUserAnnotationStore> Store = StoreWeak.Pin();
162 Если (Store.IsValid())
164   Если (const FUserAnnotation* Live = Store->FindAnnotation(AnnotationId))
166     Возвращает FSlateColor(Live->Color)
169 Возвращает FSlateColor(FLinearColor::White)
```

<a id="sym-980839"></a>

## UE::Insights::TimingProfiler::SUserAnnotationTableRow::GenerateWidgetForColumn::__anon712dac240402

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SUserAnnotationsPanel.cpp, строка 172 · function

```
FReply UE::Insights::TimingProfiler::SUserAnnotationTableRow::GenerateWidgetForColumn::__anon712dac240402(const FGeometry&, const FPointerEvent&)
```

Лямбда AST · строки 172–210

```
171 Захват лямбды — [AnnotationId, StoreWeak]
173 Объявляет — TSharedPtr<FUserAnnotationStore> Store = StoreWeak.Pin();
174 Если (!Store.IsValid())
176   Возвращает FReply::Unhandled()
178 Объявляет — const FUserAnnotation* Live = Store->FindAnnotation(AnnotationId);
179 Если (!Live)
181   Возвращает FReply::Unhandled()
183 Объявляет — FColorPickerArgs Args;
184 Записывает в Args.InitialColor значение Live->Color
185 Записывает в Args.bUseAlpha значение false
186 Записывает в Args.bIsModal значение true
187 Записывает в Args.OnColorCommitted значение FOnLinearColorValueChanged::CreateLambda( [AnnotationId, StoreWeak](FLinearColor NewColor) { TSharedPtr<FUserAnnotationStore> Store = StoreWeak.Pin(); if (!Store.IsValid()) { return; } const FUserAnnotation* CommitLive = Store->FindAnnotation(AnnotationId); if (!CommitLive) { return; } FUserAnnotation Updated = *CommitLive; Updated.Color = NewColor; Updated.ModifiedAt = FDateTime::UtcNow(); if (!Store->UpdateAnnotation(Updated)) { NotifyAnnotationSaveFailed(); } })
208 Вызывает OpenColorPicker(Args)
209 Возвращает FReply::Handled()
```

<a id="sym-980840"></a>

## UE::Insights::TimingProfiler::SUserAnnotationTableRow::GenerateWidgetForColumn::__anon712dac240402::__anon712dac240502

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SUserAnnotationsPanel.cpp, строка 189 · function

```
UE::Insights::TimingProfiler::SUserAnnotationTableRow::GenerateWidgetForColumn::__anon712dac240402::__anon712dac240502(FLinearColor NewColor)
```

Лямбда AST · строки 189–207

```
188 Захват лямбды — [AnnotationId, StoreWeak]
190 Объявляет — TSharedPtr<FUserAnnotationStore> Store = StoreWeak.Pin();
191 Если (!Store.IsValid())
193   Завершает вызов без значения
195 Объявляет — const FUserAnnotation* CommitLive = Store->FindAnnotation(AnnotationId);
196 Если (!CommitLive)
198   Завершает вызов без значения
200 Объявляет — FUserAnnotation Updated = *CommitLive;
201 Записывает в Updated.Color значение NewColor
202 Записывает в Updated.ModifiedAt значение FDateTime::UtcNow()
203 Если (!Store->UpdateAnnotation(Updated))
205   Вызывает NotifyAnnotationSaveFailed()
```

<a id="sym-980841"></a>

## UE::Insights::TimingProfiler::SUserAnnotationTableRow::GenerateWidgetForColumn::__anon712dac240602

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SUserAnnotationsPanel.cpp, строка 345 · function

```
bool UE::Insights::TimingProfiler::SUserAnnotationTableRow::GenerateWidgetForColumn::__anon712dac240602()
```

Лямбда AST · строки 345–358

```
344 Захват лямбды — [ExtenderPtr, ThreadName, WeakHost]
346 Если (ExtenderPtr == nullptr)
348   Возвращает false
351 Объявляет — const TSharedPtr<FInsightsManager> InsightsManager = FInsightsManager::Get();
352 Если (!InsightsManager.IsValid() || !InsightsManager->IsAnalysisComplete())
354   Возвращает false
356 Объявляет — const UE::Insights::Timing::ITimingViewSession* HostSession = WeakHost.Pin().Get();
357 Возвращает !ExtenderPtr->IsTargetThreadTrackVisible(HostSession, ThreadName)
```

<a id="sym-980842"></a>

## UE::Insights::TimingProfiler::SUserAnnotationTableRow::GenerateWidgetForColumn::__anon712dac240702

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SUserAnnotationsPanel.cpp, строка 362 · function

```
UE::Insights::TimingProfiler::SUserAnnotationTableRow::GenerateWidgetForColumn::__anon712dac240702()
```

Лямбда AST · строки 362–369

```
361 Захват лямбды — [ThreadName, IsTargetHidden]
363 Если (IsTargetHidden())
365   Возвращает FText::Format(LOCTEXT("TrackHiddenFmt", "(hidden) {0}"), FText::FromString(ThreadName))
368 Возвращает FText::FromString(ThreadName)
```

<a id="sym-980843"></a>

## UE::Insights::TimingProfiler::SUserAnnotationTableRow::GenerateWidgetForColumn::__anon712dac240802

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SUserAnnotationsPanel.cpp, строка 371 · function

```
UE::Insights::TimingProfiler::SUserAnnotationTableRow::GenerateWidgetForColumn::__anon712dac240802()
```

Лямбда AST · строки 371–375

```
370 Захват лямбды — [IsTargetHidden]
372 Возвращает IsTargetHidden() ? FSlateColor(FLinearColor(1.0f, 0.6f, 0.2f, 1.0f)) : FSlateColor::UseForeground()
```

<a id="sym-980844"></a>

## UE::Insights::TimingProfiler::SUserAnnotationTableRow::GenerateWidgetForColumn::__anon712dac240902

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SUserAnnotationsPanel.cpp, строка 377 · function

```
UE::Insights::TimingProfiler::SUserAnnotationTableRow::GenerateWidgetForColumn::__anon712dac240902()
```

Лямбда AST · строки 377–384

```
376 Захват лямбды — [IsTargetHidden]
378 Возвращает IsTargetHidden() ? LOCTEXT("TrackHiddenTooltip", "The target track for this annotation is currently hidden. " "The annotation still exists but no highlight will render. " "Enable the track via the timing view's Other / All Tracks menu.") : FText::GetEmpty()
```

<a id="sym-980845"></a>

## UE::Insights::TimingProfiler::SUserAnnotationsPanel::Construct

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SUserAnnotationsPanel.cpp, строка 422 · function

```
BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION void UE::Insights::TimingProfiler::SUserAnnotationsPanel::Construct(const FArguments & InArgs)
```

AST · строки 422–633

```
424 Записывает в WeakHostTimingView значение InArgs._HostTimingView
429 Если (TSharedPtr<STimingView> Host = WeakHostTimingView.Pin())
431   Записывает в TrackVisibilityChangedHandle значение Host->OnTrackVisibilityChanged().AddLambda([WeakThis = TWeakPtr<SUserAnnotationsPanel>(SharedThis(this))]() { if (TSharedPtr<SUserAnnotationsPanel> Pinned = WeakThis.Pin()) { if (Pinned->ListView.IsValid()) { Pinned->ListView->RebuildList(); } } })
443 Операция — ChildSlot [ SNew(SVerticalBox) // Read-only banner — re-queries each frame so it appears as soon as writability is known. + SVerticalBox::Slot() .AutoHeight() .Padding(4.0f, 4.0f, 4.0f, 0.0f) [ SNew(SBorder) .BorderImage(FAppStyle::Get().GetBrush("ToolPanel.GroupBorder")) .Padding(6.0f) .Visibility_Lambda([]() -> EVisibility { FTraceInsightsModule& Module = static_cast<FTraceInsightsModule&>( FModuleManager::LoadModuleChecked<IUnrealInsightsModule>("TraceInsights")); return Module.GetUserAnnotationsExtender().IsAnyCurrentSessionReadOnly() ? EVisibility::Visible : EVisibility::Collapsed; }) [ SNew(STextBlock) .Text(LOCTEXT("ReadOnlyBanner", "Annotations are disabled for this trace — the sidecar .ini (or its folder) is read-only. " "Existing annotations remain viewable, but adding, editing, or deleting is blocked. " "Make the folder writable and reopen the trace to re-enable.")) .AutoWrapText(true) .ColorAndOpacity(FLinearColor(1.0f, 0.75f, 0.75f, 1.0f)) ] ] // Search box + SVerticalBox::Slot() .AutoHeight() .Padding(4.0f) [ SNew(SSearchBox) .OnTextChanged(this, &SUserAnnotationsPanel::OnSearchTextChanged) .HintText(LOCTEXT("SearchHint", "Filter annotations...")) ] // List view + SVerticalBox::Slot() .FillHeight(1.0f) [ SAssignNew(ListView, SListView<TSharedPtr<FUserAnnotation>>) .ListItemsSource(&FilteredAnnotations) .OnGenerateRow(this, &SUserAnnotationsPanel::OnGenerateRow) .OnSelectionChanged(this, &SUserAnnotationsPanel::OnSelectionChanged) .OnMouseButtonDoubleClick(this, &SUserAnnotationsPanel::OnListItemDoubleClicked) .OnContextMenuOpening(this, &SUserAnnotationsPanel::OnContextMenuOpening) .SelectionMode(ESelectionMode::Multi) .HeaderRow ( SAssignNew(HeaderRowPtr, SHeaderRow) + SHeaderRow::Column(UserAnnotationColumns::VisibleColumnID) .DefaultLabel(FText::GetEmpty()) .ManualWidth(40.0f) .HAlignHeader(HAlign_Center) .HAlignCell(HAlign_Center) .VAlignCell(VAlign_Center) .HeaderContent() [ SNew(SCheckBox) .IsChecked_Lambda([this]() { TSharedPtr<FUserAnnotationStore> Store = WeakAnnotationStore.Pin(); if (!Store.IsValid() || Store->GetAllAnnotations().Num() == 0) { return ECheckBoxState::Unchecked; } bool bAllVisible = true; bool bAnyVisible = false; for (const FUserAnnotation& Annotation : Store->GetAllAnnotations()) { if (Annotation.bVisible) { bAnyVisible = true; } else { bAllVisible = false; } } if (bAllVisible) { return ECheckBoxState::Checked; } if (bAnyVisible) { return ECheckBoxState::Undetermined; } return ECheckBoxState::Unchecked; }) .OnCheckStateChanged_Lambda([this](ECheckBoxState NewState) { TSharedPtr<FUserAnnotationStore> Store = WeakAnnotationStore.Pin(); if (!Store.IsValid()) { return; } const bool bNewVisible = (NewState == ECheckBoxState::Checked); bool bAnyFailed = false; for (const FUserAnnotation& Annotation : Store->GetAllAnnotations()) { if (Annotation.bVisible != bNewVisible) { FUserAnnotation Updated = Annotation; Updated.bVisible = bNewVisible; Updated.ModifiedAt = FDateTime::UtcNow(); if (!Store->UpdateAnnotation(Updated)) { bAnyFailed = true; } } } if (bAnyFailed) { NotifyAnnotationSaveFailed(); } }) ] + SHeaderRow::Column(UserAnnotationColumns::ColorColumnID) .DefaultLabel(FText::GetEmpty()) .ManualWidth(21.0f) .HAlignHeader(HAlign_Center) .HAlignCell(HAlign_Center) + SHeaderRow::Column(UserAnnotationColumns::TypeColumnID) .DefaultLabel(LOCTEXT("TypeColumn", "Type")) .FillWidth(0.08f) .SortMode(this, &SUserAnnotationsPanel::GetSortModeForColumn, UserAnnotationColumns::TypeColumnID) .OnSort(this, &SUserAnnotationsPanel::OnSortColumnHeader) + SHeaderRow::Column(UserAnnotationColumns::TextColumnID) .DefaultLabel(LOCTEXT("TextColumn", "Text")) .FillWidth(0.22f) .SortMode(this, &SUserAnnotationsPanel::GetSortModeForColumn, UserAnnotationColumns::TextColumnID) .OnSort(this, &SUserAnnotationsPanel::OnSortColumnHeader) + SHeaderRow::Column(UserAnnotationColumns::DescriptionColumnID) .DefaultLabel(LOCTEXT("DescriptionColumn", "Description")) .FillWidth(0.15f) .SortMode(this, &SUserAnnotationsPanel::GetSortModeForColumn, UserAnnotationColumns::DescriptionColumnID) .OnSort(this, &SUserAnnotationsPanel::OnSortColumnHeader) + SHeaderRow::Column(UserAnnotationColumns::TimeColumnID) .DefaultLabel(LOCTEXT("TimeColumn", "Time")) .FillWidth(0.22f) .SortMode(this, &SUserAnnotationsPanel::GetSortModeForColumn, UserAnnotationColumns::TimeColumnID) .OnSort(this, &SUserAnnotationsPanel::OnSortColumnHeader) + SHeaderRow::Column(UserAnnotationColumns::FramesColumnID) .DefaultLabel(LOCTEXT("FramesColumn", "Frames")) .FillWidth(0.13f) + SHeaderRow::Column(UserAnnotationColumns::TrackColumnID) .DefaultLabel(LOCTEXT("TrackColumn", "Track")) .FillWidth(0.10f) + SHeaderRow::Column(UserAnnotationColumns::AuthorColumnID) .DefaultLabel(LOCTEXT("AuthorColumn", "Author")) .FillWidth(0.10f) .SortMode(this, &SUserAnnotationsPanel::GetSortModeForColumn, UserAnnotationColumns::AuthorColumnID) .OnSort(this, &SUserAnnotationsPanel::OnSortColumnHeader) + SHeaderRow::Column(UserAnnotationColumns::SourceColumnID) .DefaultLabel(LOCTEXT("SourceColumn", "Source")) .FillWidth(0.08f) .SortMode(this, &SUserAnnotationsPanel::GetSortModeForColumn, UserAnnotationColumns::SourceColumnID) .OnSort(this, &SUserAnnotationsPanel::OnSortColumnHeader) ) ] // Keyboard shortcuts reference + SVerticalBox::Slot() .AutoHeight() .Padding(4.0f, 2.0f, 4.0f, 4.0f) [ SNew(SBorder) .BorderImage(FAppStyle::Get().GetBrush("ToolPanel.DarkGroupBorder")) .Padding(FMargin(6.0f, 3.0f)) [ SNew(STextBlock) .Text(LOCTEXT("AnnotationShortcuts", "Ctrl+B: Add Annotation | Ctrl+Shift+B: Add Range | Ctrl+Alt+B: Add Event | Ctrl+N / Ctrl+Shift+N: Next / Prev | Del: Delete | F2: Edit")) .ColorAndOpacity(FSlateColor::UseSubduedForeground()) .Font(FCoreStyle::GetDefaultFontStyle("Regular", 8)) ] ] ]
627 Если (HeaderRowPtr.IsValid())
629   Вызывает HeaderRowPtr->SetShowGeneratedColumn(UserAnnotationColumns::FramesColumnID, false)
630   Вызывает HeaderRowPtr->SetShowGeneratedColumn(UserAnnotationColumns::AuthorColumnID, false)
631   Вызывает HeaderRowPtr->SetShowGeneratedColumn(UserAnnotationColumns::SourceColumnID, false)
```

<a id="sym-980846"></a>

## UE::Insights::TimingProfiler::SUserAnnotationsPanel::Construct::__anon712dac240a02

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SUserAnnotationsPanel.cpp, строка 432 · function

```
UE::Insights::TimingProfiler::SUserAnnotationsPanel::Construct::__anon712dac240a02()
```

Лямбда AST · строки 432–440

```
431 Захват лямбды — [WeakThis = TWeakPtr<SUserAnnotationsPanel>(SharedThis(this))]
433 Если (TSharedPtr<SUserAnnotationsPanel> Pinned = WeakThis.Pin())
435   Если (Pinned->ListView.IsValid())
437     Вызывает Pinned->ListView->RebuildList()
```

<a id="sym-980847"></a>

## UE::Insights::TimingProfiler::SUserAnnotationsPanel::Construct::__anon712dac240b02

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SUserAnnotationsPanel.cpp, строка 456 · function

```
EVisibility UE::Insights::TimingProfiler::SUserAnnotationsPanel::Construct::__anon712dac240b02()
```

Лямбда AST · строки 456–461

```
455 Захват лямбды — []
457 Объявляет — FTraceInsightsModule& Module = static_cast<FTraceInsightsModule&>( FModuleManager::LoadModuleChecked<IUnrealInsightsModule>("TraceInsights"));
459 Возвращает Module.GetUserAnnotationsExtender().IsAnyCurrentSessionReadOnly() ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-980848"></a>

## UE::Insights::TimingProfiler::SUserAnnotationsPanel::Construct::__anon712dac240c02

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SUserAnnotationsPanel.cpp, строка 508 · function

```
UE::Insights::TimingProfiler::SUserAnnotationsPanel::Construct::__anon712dac240c02()
```

Лямбда AST · строки 508–524

```
507 Захват лямбды — [this]
509 Объявляет — TSharedPtr<FUserAnnotationStore> Store = WeakAnnotationStore.Pin();
510 Если (!Store.IsValid() || Store->GetAllAnnotations().Num() == 0)
512   Возвращает ECheckBoxState::Unchecked
514 Объявляет — bool bAllVisible = true;
515 Объявляет — bool bAnyVisible = false;
516 Перебор — for (const FUserAnnotation& Annotation : Store->GetAllAnnotations())
518   Если (Annotation.bVisible)
518     Записывает в bAnyVisible значение true
519   Иначе
519     Записывает в bAllVisible значение false
521 Если (bAllVisible)
521   Возвращает ECheckBoxState::Checked
522 Если (bAnyVisible)
522   Возвращает ECheckBoxState::Undetermined
523 Возвращает ECheckBoxState::Unchecked
```

<a id="sym-980849"></a>

## UE::Insights::TimingProfiler::SUserAnnotationsPanel::Construct::__anon712dac240d02

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SUserAnnotationsPanel.cpp, строка 526 · function

```
UE::Insights::TimingProfiler::SUserAnnotationsPanel::Construct::__anon712dac240d02(ECheckBoxState NewState)
```

Лямбда AST · строки 526–551

```
525 Захват лямбды — [this]
527 Объявляет — TSharedPtr<FUserAnnotationStore> Store = WeakAnnotationStore.Pin();
528 Если (!Store.IsValid())
530   Завершает вызов без значения
532 Объявляет — const bool bNewVisible = (NewState == ECheckBoxState::Checked);
533 Объявляет — bool bAnyFailed = false;
534 Перебор — for (const FUserAnnotation& Annotation : Store->GetAllAnnotations())
536   Если (Annotation.bVisible != bNewVisible)
538     Объявляет — FUserAnnotation Updated = Annotation;
539     Записывает в Updated.bVisible значение bNewVisible
540     Записывает в Updated.ModifiedAt значение FDateTime::UtcNow()
541     Если (!Store->UpdateAnnotation(Updated))
543       Записывает в bAnyFailed значение true
547 Если (bAnyFailed)
549   Вызывает NotifyAnnotationSaveFailed()
```

<a id="sym-980850"></a>

## UE::Insights::TimingProfiler::SUserAnnotationsPanel::~SUserAnnotationsPanel

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SUserAnnotationsPanel.cpp, строка 638 · function

```
END_SLATE_FUNCTION_BUILD_OPTIMIZATION UE::Insights::TimingProfiler::SUserAnnotationsPanel::~SUserAnnotationsPanel()
```

AST · строки 638–648

```
640 Если (TrackVisibilityChangedHandle.IsValid())
642   Если (TSharedPtr<STimingView> Host = WeakHostTimingView.Pin())
644     Вызывает Host->OnTrackVisibilityChanged().Remove(TrackVisibilityChangedHandle)
646   Вызывает TrackVisibilityChangedHandle.Reset()
```

<a id="sym-980851"></a>

## UE::Insights::TimingProfiler::SUserAnnotationsPanel::Tick

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SUserAnnotationsPanel.cpp, строка 652 · function

```
void UE::Insights::TimingProfiler::SUserAnnotationsPanel::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 652–722

```
654 Вызывает SCompoundWidget::Tick(AllottedGeometry, InCurrentTime, InDeltaTime)
657 Если (!CachedExtender)
659   Объявляет — FTraceInsightsModule* Module = static_cast<FTraceInsightsModule*>( FModuleManager::GetModulePtr<IUnrealInsightsModule>("TraceInsights"));
661   Если (Module)
663     Записывает в CachedExtender значение &Module->GetUserAnnotationsExtender()
666 Если (!CachedExtender)
668   Завершает вызов без значения
672 Вызывает CachedExtender->EnsureAllSessionsLoaded()
678 Объявляет — TSharedPtr<FUserAnnotationStore> CurrentStore = CachedExtender->GetAnnotationStoreForCurrentSession();
679 Объявляет — TSharedPtr<FUserAnnotationStore> PinnedStore = WeakAnnotationStore.Pin();
680 Если (CurrentStore.Get() != PinnedStore.Get())
682   Записывает в WeakAnnotationStore значение CurrentStore
683   Записывает в LastChangeNumber значение 0
688 Объявляет — TSharedPtr<FUserAnnotationStore> Store = WeakAnnotationStore.Pin();
689 Если (Store.IsValid())
691   Объявляет — const uint64 CurrentChangeNumber = Store->GetChangeNumber();
692   Если (CurrentChangeNumber != LastChangeNumber)
694     Записывает в LastChangeNumber значение CurrentChangeNumber
695     Вызывает RefreshAnnotationList()
700 Объявляет — ETimerAggregationMode CurrentAggMode = ETimerAggregationMode::Instance;
701 Объявляет — TSharedPtr<FTimingProfilerManager> Manager = FTimingProfilerManager::Get();
702 Если (Manager.IsValid())
704   Объявляет — TSharedPtr<STimingProfilerWindow> Wnd = Manager->GetProfilerWindow();
705   Если (Wnd.IsValid())
707     Объявляет — TSharedPtr<STimersView> TimersView = Wnd->GetTimersView();
708     Если (TimersView.IsValid())
710       Записывает в CurrentAggMode значение TimersView->GetAggregationMode()
714 Если (CurrentAggMode != CachedAggregationMode)
716   Записывает в CachedAggregationMode значение CurrentAggMode
717   Если (ListView.IsValid())
719     Вызывает ListView->RequestListRefresh()
```

<a id="sym-980852"></a>

## UE::Insights::TimingProfiler::SUserAnnotationsPanel::RefreshAnnotationList

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SUserAnnotationsPanel.cpp, строка 726 · function

```
void UE::Insights::TimingProfiler::SUserAnnotationsPanel::RefreshAnnotationList()
```

AST · строки 726–768

```
731 Объявляет — TSet<FGuid> PreviouslySelectedIds;
732 Если (ListView.IsValid())
734   Перебор — for (const TSharedPtr<FUserAnnotation>& Selected : ListView->GetSelectedItems())
736     Если (Selected.IsValid())
738       Вызывает PreviouslySelectedIds.Add(Selected->Id)
743 Вызывает AllAnnotations.Empty()
745 Объявляет — TSharedPtr<FUserAnnotationStore> Store = WeakAnnotationStore.Pin();
746 Если (Store.IsValid())
748   Перебор — for (const FUserAnnotation& Annotation : Store->GetAllAnnotations())
750     Вызывает AllAnnotations.Add(MakeShared<FUserAnnotation>(Annotation))
754 Вызывает ApplyFilter()
757 Если (ListView.IsValid() && PreviouslySelectedIds.Num() > 0)
759   Вызывает ListView->ClearSelection()
760   Перебор — for (const TSharedPtr<FUserAnnotation>& Item : FilteredAnnotations)
762     Если (Item.IsValid() && PreviouslySelectedIds.Contains(Item->Id))
764       Вызывает ListView->SetItemSelection(Item, true, ESelectInfo::Direct)
```

<a id="sym-980853"></a>

## UE::Insights::TimingProfiler::SUserAnnotationsPanel::ApplyFilter

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SUserAnnotationsPanel.cpp, строка 772 · function

```
void UE::Insights::TimingProfiler::SUserAnnotationsPanel::ApplyFilter()
```

AST · строки 772–860

```
774 Вызывает FilteredAnnotations.Empty()
776 Если (SearchText.IsEmpty())
778   Записывает в FilteredAnnotations значение AllAnnotations
780 Иначе
782   Перебор — for (const TSharedPtr<FUserAnnotation>& Annotation : AllAnnotations)
784     Если (Annotation.IsValid() && (Annotation->Text.Contains(SearchText, ESearchCase::IgnoreCase) || Annotation->Description.Contains(SearchText, ESearchCase::IgnoreCase)))
788       Вызывает FilteredAnnotations.Add(Annotation)
794 Если (SortMode != EColumnSortMode::None && SortByColumn != NAME_None)
796   Объявляет — const bool bAscending = (SortMode == EColumnSortMode::Ascending);
798   Если (SortByColumn == UserAnnotationColumns::TypeColumnID)
801     Объявляет — auto GetTypeOrder = [](const FUserAnnotation& Annotation) -> int32 { if (Annotation.HasEventAnchor()) return 0; if (Annotation.IsRange()) return 1; return 2; };
808     Вызывает FilteredAnnotations.Sort([&](const TSharedPtr<FUserAnnotation>& A, const TSharedPtr<FUserAnnotation>& B) { const int32 OrderA = GetTypeOrder(*A); const int32 OrderB = GetTypeOrder(*B); return bAscending ? (OrderA < OrderB) : (OrderA > OrderB); })
815   Иначе
815     Если (SortByColumn == UserAnnotationColumns::TextColumnID)
817       Вызывает FilteredAnnotations.Sort([bAscending](const TSharedPtr<FUserAnnotation>& A, const TSharedPtr<FUserAnnotation>& B) { const int32 Cmp = A->Text.Compare(B->Text, ESearchCase::IgnoreCase); return bAscending ? (Cmp < 0) : (Cmp > 0); })
823     Иначе
823       Если (SortByColumn == UserAnnotationColumns::DescriptionColumnID)
825         Вызывает FilteredAnnotations.Sort([bAscending](const TSharedPtr<FUserAnnotation>& A, const TSharedPtr<FUserAnnotation>& B) { const int32 Cmp = A->Description.Compare(B->Description, ESearchCase::IgnoreCase); return bAscending ? (Cmp < 0) : (Cmp > 0); })
831       Иначе
831         Если (SortByColumn == UserAnnotationColumns::TimeColumnID)
833           Вызывает FilteredAnnotations.Sort([bAscending](const TSharedPtr<FUserAnnotation>& A, const TSharedPtr<FUserAnnotation>& B) { return bAscending ? (A->Time < B->Time) : (A->Time > B->Time); })
838         Иначе
838           Если (SortByColumn == UserAnnotationColumns::AuthorColumnID)
840             Вызывает FilteredAnnotations.Sort([bAscending](const TSharedPtr<FUserAnnotation>& A, const TSharedPtr<FUserAnnotation>& B) { const int32 Cmp = A->Author.Compare(B->Author, ESearchCase::IgnoreCase); return bAscending ? (Cmp < 0) : (Cmp > 0); })
846           Иначе
846             Если (SortByColumn == UserAnnotationColumns::SourceColumnID)
848               Вызывает FilteredAnnotations.Sort([bAscending](const TSharedPtr<FUserAnnotation>& A, const TSharedPtr<FUserAnnotation>& B) { const int32 Cmp = A->Source.Compare(B->Source, ESearchCase::IgnoreCase); return bAscending ? (Cmp < 0) : (Cmp > 0); })
856 Если (ListView.IsValid())
858   Вызывает ListView->RequestListRefresh()
```

<a id="sym-980854"></a>

## UE::Insights::TimingProfiler::SUserAnnotationsPanel::ApplyFilter::__anon712dac240e02

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SUserAnnotationsPanel.cpp, строка 802 · function

```
int32 UE::Insights::TimingProfiler::SUserAnnotationsPanel::ApplyFilter::__anon712dac240e02(const FUserAnnotation& Annotation)
```

Лямбда AST · строки 802–806

```
801 Захват лямбды — []
803 Если (Annotation.HasEventAnchor())
803   Возвращает 0
804 Если (Annotation.IsRange())
804   Возвращает 1
805 Возвращает 2
```

<a id="sym-980855"></a>

## UE::Insights::TimingProfiler::SUserAnnotationsPanel::ApplyFilter::__anon712dac240f02

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SUserAnnotationsPanel.cpp, строка 809 · function

```
UE::Insights::TimingProfiler::SUserAnnotationsPanel::ApplyFilter::__anon712dac240f02(const TSharedPtr<FUserAnnotation>& A, const TSharedPtr<FUserAnnotation>& B)
```

Лямбда AST · строки 809–813

```
808 Захват лямбды — [&]
810 Объявляет — const int32 OrderA = GetTypeOrder(*A);
811 Объявляет — const int32 OrderB = GetTypeOrder(*B);
812 Возвращает bAscending ? (OrderA < OrderB) : (OrderA > OrderB)
```

<a id="sym-980856"></a>

## UE::Insights::TimingProfiler::SUserAnnotationsPanel::ApplyFilter::__anon712dac241002

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SUserAnnotationsPanel.cpp, строка 818 · function

```
UE::Insights::TimingProfiler::SUserAnnotationsPanel::ApplyFilter::__anon712dac241002(const TSharedPtr<FUserAnnotation>& A, const TSharedPtr<FUserAnnotation>& B)
```

Лямбда AST · строки 818–821

```
817 Захват лямбды — [bAscending]
819 Объявляет — const int32 Cmp = A->Text.Compare(B->Text, ESearchCase::IgnoreCase);
820 Возвращает bAscending ? (Cmp < 0) : (Cmp > 0)
```

<a id="sym-980857"></a>

## UE::Insights::TimingProfiler::SUserAnnotationsPanel::ApplyFilter::__anon712dac241102

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SUserAnnotationsPanel.cpp, строка 826 · function

```
UE::Insights::TimingProfiler::SUserAnnotationsPanel::ApplyFilter::__anon712dac241102(const TSharedPtr<FUserAnnotation>& A, const TSharedPtr<FUserAnnotation>& B)
```

Лямбда AST · строки 826–829

```
825 Захват лямбды — [bAscending]
827 Объявляет — const int32 Cmp = A->Description.Compare(B->Description, ESearchCase::IgnoreCase);
828 Возвращает bAscending ? (Cmp < 0) : (Cmp > 0)
```

<a id="sym-980858"></a>

## UE::Insights::TimingProfiler::SUserAnnotationsPanel::ApplyFilter::__anon712dac241202

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SUserAnnotationsPanel.cpp, строка 834 · function

```
UE::Insights::TimingProfiler::SUserAnnotationsPanel::ApplyFilter::__anon712dac241202(const TSharedPtr<FUserAnnotation>& A, const TSharedPtr<FUserAnnotation>& B)
```

Лямбда AST · строки 834–836

```
833 Захват лямбды — [bAscending]
835 Возвращает bAscending ? (A->Time < B->Time) : (A->Time > B->Time)
```

<a id="sym-980859"></a>

## UE::Insights::TimingProfiler::SUserAnnotationsPanel::ApplyFilter::__anon712dac241302

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SUserAnnotationsPanel.cpp, строка 841 · function

```
UE::Insights::TimingProfiler::SUserAnnotationsPanel::ApplyFilter::__anon712dac241302(const TSharedPtr<FUserAnnotation>& A, const TSharedPtr<FUserAnnotation>& B)
```

Лямбда AST · строки 841–844

```
840 Захват лямбды — [bAscending]
842 Объявляет — const int32 Cmp = A->Author.Compare(B->Author, ESearchCase::IgnoreCase);
843 Возвращает bAscending ? (Cmp < 0) : (Cmp > 0)
```

<a id="sym-980860"></a>

## UE::Insights::TimingProfiler::SUserAnnotationsPanel::ApplyFilter::__anon712dac241402

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SUserAnnotationsPanel.cpp, строка 849 · function

```
UE::Insights::TimingProfiler::SUserAnnotationsPanel::ApplyFilter::__anon712dac241402(const TSharedPtr<FUserAnnotation>& A, const TSharedPtr<FUserAnnotation>& B)
```

Лямбда AST · строки 849–852

```
848 Захват лямбды — [bAscending]
850 Объявляет — const int32 Cmp = A->Source.Compare(B->Source, ESearchCase::IgnoreCase);
851 Возвращает bAscending ? (Cmp < 0) : (Cmp > 0)
```

<a id="sym-980861"></a>

## UE::Insights::TimingProfiler::SUserAnnotationsPanel::OnSortColumnHeader

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SUserAnnotationsPanel.cpp, строка 864 · function

```
void UE::Insights::TimingProfiler::SUserAnnotationsPanel::OnSortColumnHeader(EColumnSortPriority::Type,const FName & ColumnId,EColumnSortMode::Type NewSortMode)
```

AST · строки 864–869

```
866 Записывает в SortByColumn значение ColumnId
867 Записывает в SortMode значение NewSortMode
868 Вызывает ApplyFilter()
```

<a id="sym-980862"></a>

## UE::Insights::TimingProfiler::SUserAnnotationsPanel::GetSortModeForColumn

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SUserAnnotationsPanel.cpp, строка 873 · function

```
EColumnSortMode::Type UE::Insights::TimingProfiler::SUserAnnotationsPanel::GetSortModeForColumn(FName ColumnId) const
```

AST · строки 873–880

```
875 Если (SortByColumn == ColumnId)
877   Возвращает SortMode
879 Возвращает EColumnSortMode::None
```

<a id="sym-980863"></a>

## UE::Insights::TimingProfiler::SUserAnnotationsPanel::NavigateToAnnotation

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SUserAnnotationsPanel.cpp, строка 884 · function

```
void UE::Insights::TimingProfiler::SUserAnnotationsPanel::NavigateToAnnotation(const FUserAnnotation & Annotation)
```

AST · строки 884–967

```
888 Объявляет — TSharedPtr<STimingView> TimingView = WeakHostTimingView.Pin();
889 Если (!TimingView.IsValid())
891   Объявляет — TSharedPtr<FTimingProfilerManager> Manager = FTimingProfilerManager::Get();
892   Если (!Manager.IsValid())
894     Завершает вызов без значения
896   Объявляет — TSharedPtr<STimingProfilerWindow> Wnd = Manager->GetProfilerWindow();
897   Если (!Wnd.IsValid())
899     Завершает вызов без значения
901   Записывает в TimingView значение Wnd->GetTimingView()
902   Если (!TimingView.IsValid())
904     Завершает вызов без значения
908 Если (Annotation.HasEventAnchor())
911   Объявляет — const double Duration = Annotation.EventEndTime - Annotation.EventStartTime;
912   Вызывает TimingView->ZoomOnTimeInterval(Annotation.EventStartTime - Duration * 0.1, Duration * 1.2)
914 Иначе
914   Если (Annotation.IsRange())
917     Объявляет — const double Duration = Annotation.EndTime - Annotation.Time;
918     Вызывает TimingView->ZoomOnTimeInterval(Annotation.Time - Duration * 0.1, Duration * 1.2)
920   Иначе
923     Вызывает TimingView->SetAndCenterOnTimeMarker(Annotation.Time)
926 Если (!Annotation.ThreadName.IsEmpty())
928   Объявляет — TSharedPtr<FBaseTimingTrack> TargetTrack;
929   Вызывает TimingView->EnumerateTracks([&TargetTrack, &Annotation](TSharedPtr<FBaseTimingTrack> Track) { if (!TargetTrack.IsValid() && Track.IsValid() && Track->GetName() == Annotation.ThreadName) { TargetTrack = Track; } })
937   Если (TargetTrack.IsValid())
940     Если (!TargetTrack->IsVisible())
942       Вызывает TargetTrack->SetVisibilityFlag(true)
945     Вызывает TimingView->BringScrollableTrackIntoView(*TargetTrack)
947     Если (Annotation.HasEventAnchor())
949       Объявляет — const FTimingTrackViewport& Viewport = TimingView->GetViewport();
950       Объявляет — const float EventMidX = Viewport.TimeToSlateUnitsRounded( (Annotation.EventStartTime + Annotation.EventEndTime) * 0.5);
952       Объявляет — const FTimingViewLayout& Layout = Viewport.GetLayout();
953       Объявляет — const float EventY = TargetTrack->GetPosY() + TargetTrack->GetChildTracksTopHeight(Layout) + Layout.GetLaneY(static_cast<int32>(Annotation.EventDepth)) + Layout.EventH * 0.5f;
958       Объявляет — const TSharedPtr<const ITimingEvent> Event = TargetTrack->GetEvent(EventMidX, EventY, Viewport);
960       Если (Event.IsValid())
962         Вызывает TimingView->SelectTimingEvent(Event, true, true)
```

<a id="sym-980864"></a>

## UE::Insights::TimingProfiler::SUserAnnotationsPanel::NavigateToAnnotation::__anon712dac241502

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SUserAnnotationsPanel.cpp, строка 930 · function

```
UE::Insights::TimingProfiler::SUserAnnotationsPanel::NavigateToAnnotation::__anon712dac241502(TSharedPtr<FBaseTimingTrack> Track)
```

Лямбда AST · строки 930–935

```
929 Захват лямбды — [&TargetTrack, &Annotation]
931 Если (!TargetTrack.IsValid() && Track.IsValid() && Track->GetName() == Annotation.ThreadName)
933   Записывает в TargetTrack значение Track
```

<a id="sym-980865"></a>

## UE::Insights::TimingProfiler::SUserAnnotationsPanel::OnGenerateRow

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SUserAnnotationsPanel.cpp, строка 971 · function

```
TSharedRef<ITableRow> UE::Insights::TimingProfiler::SUserAnnotationsPanel::OnGenerateRow(TSharedPtr<FUserAnnotation> Item,const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 971–993

```
973 Объявляет — ETimerAggregationMode CurrentMode = ETimerAggregationMode::Instance;
974 Объявляет — TSharedPtr<FTimingProfilerManager> Manager = FTimingProfilerManager::Get();
975 Если (Manager.IsValid())
977   Объявляет — TSharedPtr<STimingProfilerWindow> Wnd = Manager->GetProfilerWindow();
978   Если (Wnd.IsValid())
980     Объявляет — TSharedPtr<STimersView> TimersView = Wnd->GetTimersView();
981     Если (TimersView.IsValid())
983       Записывает в CurrentMode значение TimersView->GetAggregationMode()
988 Возвращает SNew(SUserAnnotationTableRow, OwnerTable) .AnnotationPtr(Item) .AggregationMode(CurrentMode) .AnnotationStore(WeakAnnotationStore) .HostTimingView(WeakHostTimingView)
```

<a id="sym-980866"></a>

## UE::Insights::TimingProfiler::SUserAnnotationsPanel::OnSelectionChanged

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SUserAnnotationsPanel.cpp, строка 997 · function

```
void UE::Insights::TimingProfiler::SUserAnnotationsPanel::OnSelectionChanged(TSharedPtr<FUserAnnotation> Item,ESelectInfo::Type SelectInfo)
```

AST · строки 997–1003

```
998 Пустое тело функции.
```

<a id="sym-980867"></a>

## UE::Insights::TimingProfiler::SUserAnnotationsPanel::OnListItemDoubleClicked

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SUserAnnotationsPanel.cpp, строка 1007 · function

```
void UE::Insights::TimingProfiler::SUserAnnotationsPanel::OnListItemDoubleClicked(TSharedPtr<FUserAnnotation> Item)
```

AST · строки 1007–1063

```
1009 Если (!Item.IsValid())
1011   Завершает вызов без значения
1014 Если (ListView.IsValid())
1016   Вызывает ListView->SetSelection(Item)
1022 Вызывает NavigateToAnnotation(*Item)
1025 Объявляет — TSharedPtr<STimingView> TimingView = WeakHostTimingView.Pin();
1026 Если (!TimingView.IsValid())
1028   Объявляет — TSharedPtr<FTimingProfilerManager> Manager = FTimingProfilerManager::Get();
1029   Если (!Manager.IsValid())
1031     Завершает вызов без значения
1033   Объявляет — TSharedPtr<STimingProfilerWindow> Wnd = Manager->GetProfilerWindow();
1034   Если (!Wnd.IsValid())
1036     Завершает вызов без значения
1038   Записывает в TimingView значение Wnd->GetTimingView()
1039   Если (!TimingView.IsValid())
1041     Завершает вызов без значения
1047 Если (Item->HasEventAnchor())
1049   Объявляет — const double Duration = Item->EventEndTime - Item->EventStartTime;
1050   Если (Duration > 0.0)
1052     Вызывает TimingView->SelectTimeInterval(Item->EventStartTime, Duration)
1055 Иначе
1055   Если (Item->IsRange())
1057     Объявляет — const double Duration = Item->EndTime - Item->Time;
1058     Если (Duration > 0.0)
1060       Вызывает TimingView->SelectTimeInterval(Item->Time, Duration)
```

<a id="sym-980868"></a>

## UE::Insights::TimingProfiler::SUserAnnotationsPanel::OnContextMenuOpening

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SUserAnnotationsPanel.cpp, строка 1067 · function

```
TSharedPtr<SWidget> UE::Insights::TimingProfiler::SUserAnnotationsPanel::OnContextMenuOpening()
```

AST · строки 1067–1352

```
1069 Если (!ListView.IsValid())
1071   Возвращает nullptr
1074 Объявляет — TSharedPtr<FUserAnnotationStore> Store = WeakAnnotationStore.Pin();
1075 Если (!Store.IsValid())
1077   Возвращает nullptr
1080 Объявляет — TArray<TSharedPtr<FUserAnnotation>> SelectedItems = ListView->GetSelectedItems();
1081 Объявляет — TWeakPtr<FUserAnnotationStore> WeakStore = Store;
1083 Объявляет — const bool bMultipleSelected = (SelectedItems.Num() > 1);
1085 Объявляет — FMenuBuilder MenuBuilder(true, nullptr);
1087 Вызывает MenuBuilder.BeginSection(TEXT("AnnotationActions"), LOCTEXT("AnnotationActions", "Annotation Actions"))
1090 Если (SelectedItems.Num() == 1)
1092   Объявляет — TSharedPtr<FUserAnnotation> SelectedAnnotation = SelectedItems[0];
1093   Если (!SelectedAnnotation.IsValid())
1095     Возвращает nullptr
1098   Объявляет — FString AnnotationText = SelectedAnnotation->Text;
1100   Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("NavigateToAnnotation", "Navigate To"), LOCTEXT("NavigateToAnnotation_Desc", "Navigate the timing view to this annotation"), FSlateIcon(FAppStyle::Get().GetStyleSetName(), "Icons.Search"), FUIAction(FExecuteAction::CreateLambda([this, SelectedAnnotation]() { if (SelectedAnnotation.IsValid()) { NavigateToAnnotation(*SelectedAnnotation); } })) )
1113   Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("EditAnnotation", "Edit..."), LOCTEXT("EditAnnotation_Desc", "Edit this annotation (same as F2)"), FSlateIcon(FAppStyle::Get().GetStyleSetName(), "Icons.Edit"), FUIAction(FExecuteAction::CreateSP(this, &SUserAnnotationsPanel::EditSelectedAnnotation)) )
1120   Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("CopyText", "Copy Text"), LOCTEXT("CopyText_Desc", "Copy the annotation text to the clipboard"), FSlateIcon(FAppStyle::Get().GetStyleSetName(), "GenericCommands.Copy"), FUIAction(FExecuteAction::CreateLambda([AnnotationText]() { FPlatformApplicationMisc::ClipboardCopy(*AnnotationText); })) )
1130   Объявляет — FString AnnotationDesc = SelectedAnnotation->Description;
1131   Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("PanelCopyDescription", "Copy Description"), LOCTEXT("PanelCopyDescription_Desc", "Copy the annotation description to the clipboard"), FSlateIcon(FAppStyle::Get().GetStyleSetName(), "GenericCommands.Copy"), FUIAction( FExecuteAction::CreateLambda([AnnotationDesc]() { FPlatformApplicationMisc::ClipboardCopy(*AnnotationDesc); }), FCanExecuteAction::CreateLambda([AnnotationDesc]() { return !AnnotationDesc.IsEmpty(); }) ) )
1147   Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("PanelCopyAll", "Copy Text + Description"), LOCTEXT("PanelCopyAll_Desc", "Copy both text and description to the clipboard"), FSlateIcon(FAppStyle::Get().GetStyleSetName(), "GenericCommands.Copy"), FUIAction(FExecuteAction::CreateLambda([AnnotationText, AnnotationDesc]() { FString Combined = AnnotationText; if (!AnnotationDesc.IsEmpty()) { Combined += TEXT("\n") + AnnotationDesc; } FPlatformApplicationMisc::ClipboardCopy(*Combined); })) )
1162   Вызывает MenuBuilder.AddMenuSeparator()
1164   Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("DeleteAnnotation", "Delete"), LOCTEXT("DeleteAnnotation_Desc", "Remove this annotation"), FSlateIcon(FAppStyle::Get().GetStyleSetName(), "Icons.Delete"), FUIAction(FExecuteAction::CreateSP(this, &SUserAnnotationsPanel::DeleteSelectedAnnotations)) )
1173 Если (bMultipleSelected)
1175   Объявляет — const int32 SelectedCount = SelectedItems.Num();
1178   Объявляет — TArray<TSharedPtr<FUserAnnotation>> ItemsCopy = SelectedItems;
1180   Вызывает MenuBuilder.AddMenuEntry( FText::Format(LOCTEXT("CopySelectedTextFmt", "Copy {0} Annotation Texts"), FText::AsNumber(SelectedCount)), LOCTEXT("CopySelectedText_Desc", "Copy all selected annotation texts to the clipboard"), FSlateIcon(FAppStyle::Get().GetStyleSetName(), "GenericCommands.Copy"), FUIAction(FExecuteAction::CreateLambda([ItemsCopy]() { FString Combined; for (const TSharedPtr<FUserAnnotation>& Item : ItemsCopy) { if (Item.IsValid()) { if (!Combined.IsEmpty()) { Combined += TEXT("\n"); } Combined += Item->Text; } } FPlatformApplicationMisc::ClipboardCopy(*Combined); })) )
1202   Вызывает MenuBuilder.AddMenuSeparator()
1204   Вызывает MenuBuilder.AddMenuEntry( FText::Format(LOCTEXT("DeleteSelectedFmt", "Delete {0} Annotations"), FText::AsNumber(SelectedCount)), LOCTEXT("DeleteSelected_Desc", "Remove all selected annotations"), FSlateIcon(FAppStyle::Get().GetStyleSetName(), "Icons.Delete"), FUIAction(FExecuteAction::CreateSP(this, &SUserAnnotationsPanel::DeleteSelectedAnnotations)) )
1212 Вызывает MenuBuilder.EndSection()
1214 Вызывает MenuBuilder.BeginSection(TEXT("AnnotationVisibility"), LOCTEXT("AnnotationVisibility", "Visibility"))
1216 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("HideAllAnnotations", "Hide All Annotations"), LOCTEXT("HideAllAnnotations_Desc", "Hide all annotations from the timing view"), FSlateIcon(FAppStyle::Get().GetStyleSetName(), "Icons.Visible"), FUIAction(FExecuteAction::CreateLambda([WeakStore]() { TSharedPtr<FUserAnnotationStore> PinnedStore = WeakStore.Pin(); if (PinnedStore.IsValid()) { bool bAnyFailed = false; for (const FUserAnnotation& Annotation : PinnedStore->GetAllAnnotations()) { if (Annotation.bVisible) { FUserAnnotation Updated = Annotation; Updated.bVisible = false; Updated.ModifiedAt = FDateTime::UtcNow(); if (!PinnedStore->UpdateAnnotation(Updated)) { bAnyFailed = true; } } } if (bAnyFailed) { NotifyAnnotationSaveFailed(); } } })) )
1247 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("ShowAllAnnotations", "Show All Annotations"), LOCTEXT("ShowAllAnnotations_Desc", "Show all annotations in the timing view"), FSlateIcon(FAppStyle::Get().GetStyleSetName(), "Icons.Visible"), FUIAction(FExecuteAction::CreateLambda([WeakStore]() { TSharedPtr<FUserAnnotationStore> PinnedStore = WeakStore.Pin(); if (PinnedStore.IsValid()) { bool bAnyFailed = false; for (const FUserAnnotation& Annotation : PinnedStore->GetAllAnnotations()) { if (!Annotation.bVisible) { FUserAnnotation Updated = Annotation; Updated.bVisible = true; Updated.ModifiedAt = FDateTime::UtcNow(); if (!PinnedStore->UpdateAnnotation(Updated)) { bAnyFailed = true; } } } if (bAnyFailed) { NotifyAnnotationSaveFailed(); } } })) )
1278 Вызывает MenuBuilder.EndSection()
1280 Вызывает MenuBuilder.BeginSection(TEXT("AnnotationDisplay"), LOCTEXT("AnnotationDisplay", "Display"))
1282 Объявляет — FTraceInsightsModule& Module = static_cast<FTraceInsightsModule&>( FModuleManager::LoadModuleChecked<IUnrealInsightsModule>("TraceInsights"));
1284 Объявляет — FUserAnnotationsTimingViewExtender& Extender = Module.GetUserAnnotationsExtender();
1286 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("PanelFloatingCallouts", "Floating Callouts"), LOCTEXT("PanelFloatingCallouts_Desc", "Show or hide floating annotation callouts on events"), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([&Extender]() { Extender.ToggleFloatingAnnotations(); }), FCanExecuteAction(), FIsActionChecked::CreateLambda([&Extender]() { return Extender.GetShowFloatingAnnotations(); }) ), NAME_None, EUserInterfaceActionType::ToggleButton )
1306 Вызывает MenuBuilder.EndSection()
1308 Вызывает MenuBuilder.BeginSection(TEXT("AnnotationColumns"), LOCTEXT("AnnotationColumns", "Columns"))
1310 Объявляет — TWeakPtr<SHeaderRow> WeakHeader = HeaderRowPtr;
1311 Объявляет — auto AddColumnToggle = [&MenuBuilder, WeakHeader](const FName& ColumnId, const FText& Label, const FText& Desc) { MenuBuilder.AddMenuEntry( Label, Desc, FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([WeakHeader, ColumnId]() { TSharedPtr<SHeaderRow> Header = WeakHeader.Pin(); if (Header.IsValid()) { Header->SetShowGeneratedColumn(ColumnId, !Header->IsColumnVisible(ColumnId)); } }), FCanExecuteAction(), FIsActionChecked::CreateLambda([WeakHeader, ColumnId]() { TSharedPtr<SHeaderRow> Header = WeakHeader.Pin(); return Header.IsValid() && Header->IsColumnVisible(ColumnId); }) ), NAME_None, EUserInterfaceActionType::ToggleButton ); };
1336 Вызывает AddColumnToggle(UserAnnotationColumns::FramesColumnID, LOCTEXT("ShowFramesColumn", "Show Frames Column"), LOCTEXT("ShowFramesColumn_Desc", "Show the Frames column (hidden by default)."))
1339 Вызывает AddColumnToggle(UserAnnotationColumns::TrackColumnID, LOCTEXT("ShowTrackColumn", "Show Track Column"), LOCTEXT("ShowTrackColumn_Desc", "Show the Track column. Shown by default because it surfaces \"(hidden) TrackName\" when an annotation's target track has been hidden in the timing view."))
1342 Вызывает AddColumnToggle(UserAnnotationColumns::AuthorColumnID, LOCTEXT("ShowAuthorColumn", "Show Author Column"), LOCTEXT("ShowAuthorColumn_Desc", "Show the Author column (hidden by default)."))
1345 Вызывает AddColumnToggle(UserAnnotationColumns::SourceColumnID, LOCTEXT("ShowSourceColumn", "Show Source Column"), LOCTEXT("ShowSourceColumn_Desc", "Show the Source column (hidden by default)."))
1349 Вызывает MenuBuilder.EndSection()
1351 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-980869"></a>

## UE::Insights::TimingProfiler::SUserAnnotationsPanel::OnContextMenuOpening::__anon712dac241602

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SUserAnnotationsPanel.cpp, строка 1105 · function

```
UE::Insights::TimingProfiler::SUserAnnotationsPanel::OnContextMenuOpening::__anon712dac241602()
```

Лямбда AST · строки 1105–1110

```
1104 Захват лямбды — [this, SelectedAnnotation]
1106 Если (SelectedAnnotation.IsValid())
1108   Вызывает NavigateToAnnotation(*SelectedAnnotation)
```

<a id="sym-980870"></a>

## UE::Insights::TimingProfiler::SUserAnnotationsPanel::OnContextMenuOpening::__anon712dac241702

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SUserAnnotationsPanel.cpp, строка 1125 · function

```
UE::Insights::TimingProfiler::SUserAnnotationsPanel::OnContextMenuOpening::__anon712dac241702()
```

Лямбда AST · строки 1125–1127

```
1124 Захват лямбды — [AnnotationText]
1126 Вызывает FPlatformApplicationMisc::ClipboardCopy(*AnnotationText)
```

<a id="sym-980871"></a>

## UE::Insights::TimingProfiler::SUserAnnotationsPanel::OnContextMenuOpening::__anon712dac241802

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SUserAnnotationsPanel.cpp, строка 1137 · function

```
UE::Insights::TimingProfiler::SUserAnnotationsPanel::OnContextMenuOpening::__anon712dac241802()
```

Лямбда AST · строки 1137–1139

```
1136 Захват лямбды — [AnnotationDesc]
1138 Вызывает FPlatformApplicationMisc::ClipboardCopy(*AnnotationDesc)
```

<a id="sym-980872"></a>

## UE::Insights::TimingProfiler::SUserAnnotationsPanel::OnContextMenuOpening::__anon712dac241902

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SUserAnnotationsPanel.cpp, строка 1141 · function

```
UE::Insights::TimingProfiler::SUserAnnotationsPanel::OnContextMenuOpening::__anon712dac241902()
```

Лямбда AST · строки 1141–1143

```
1140 Захват лямбды — [AnnotationDesc]
1142 Возвращает !AnnotationDesc.IsEmpty()
```

<a id="sym-980873"></a>

## UE::Insights::TimingProfiler::SUserAnnotationsPanel::OnContextMenuOpening::__anon712dac241a02

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SUserAnnotationsPanel.cpp, строка 1152 · function

```
UE::Insights::TimingProfiler::SUserAnnotationsPanel::OnContextMenuOpening::__anon712dac241a02()
```

Лямбда AST · строки 1152–1159

```
1151 Захват лямбды — [AnnotationText, AnnotationDesc]
1153 Объявляет — FString Combined = AnnotationText;
1154 Если (!AnnotationDesc.IsEmpty())
1156   Обновляет Combined операцией += с TEXT("\n") + AnnotationDesc
1158 Вызывает FPlatformApplicationMisc::ClipboardCopy(*Combined)
```

<a id="sym-980874"></a>

## UE::Insights::TimingProfiler::SUserAnnotationsPanel::OnContextMenuOpening::__anon712dac241b02

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SUserAnnotationsPanel.cpp, строка 1185 · function

```
UE::Insights::TimingProfiler::SUserAnnotationsPanel::OnContextMenuOpening::__anon712dac241b02()
```

Лямбда AST · строки 1185–1199

```
1184 Захват лямбды — [ItemsCopy]
1186 Объявляет — FString Combined;
1187 Перебор — for (const TSharedPtr<FUserAnnotation>& Item : ItemsCopy)
1189   Если (Item.IsValid())
1191     Если (!Combined.IsEmpty())
1193       Обновляет Combined операцией += с TEXT("\n")
1195     Обновляет Combined операцией += с Item->Text
1198 Вызывает FPlatformApplicationMisc::ClipboardCopy(*Combined)
```

<a id="sym-980875"></a>

## UE::Insights::TimingProfiler::SUserAnnotationsPanel::OnContextMenuOpening::__anon712dac241c02

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SUserAnnotationsPanel.cpp, строка 1221 · function

```
UE::Insights::TimingProfiler::SUserAnnotationsPanel::OnContextMenuOpening::__anon712dac241c02()
```

Лямбда AST · строки 1221–1244

```
1220 Захват лямбды — [WeakStore]
1222 Объявляет — TSharedPtr<FUserAnnotationStore> PinnedStore = WeakStore.Pin();
1223 Если (PinnedStore.IsValid())
1225   Объявляет — bool bAnyFailed = false;
1226   Перебор — for (const FUserAnnotation& Annotation : PinnedStore->GetAllAnnotations())
1228     Если (Annotation.bVisible)
1230       Объявляет — FUserAnnotation Updated = Annotation;
1231       Записывает в Updated.bVisible значение false
1232       Записывает в Updated.ModifiedAt значение FDateTime::UtcNow()
1233       Если (!PinnedStore->UpdateAnnotation(Updated))
1235         Записывает в bAnyFailed значение true
1239   Если (bAnyFailed)
1241     Вызывает NotifyAnnotationSaveFailed()
```

<a id="sym-980876"></a>

## UE::Insights::TimingProfiler::SUserAnnotationsPanel::OnContextMenuOpening::__anon712dac241d02

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SUserAnnotationsPanel.cpp, строка 1252 · function

```
UE::Insights::TimingProfiler::SUserAnnotationsPanel::OnContextMenuOpening::__anon712dac241d02()
```

Лямбда AST · строки 1252–1275

```
1251 Захват лямбды — [WeakStore]
1253 Объявляет — TSharedPtr<FUserAnnotationStore> PinnedStore = WeakStore.Pin();
1254 Если (PinnedStore.IsValid())
1256   Объявляет — bool bAnyFailed = false;
1257   Перебор — for (const FUserAnnotation& Annotation : PinnedStore->GetAllAnnotations())
1259     Если (!Annotation.bVisible)
1261       Объявляет — FUserAnnotation Updated = Annotation;
1262       Записывает в Updated.bVisible значение true
1263       Записывает в Updated.ModifiedAt значение FDateTime::UtcNow()
1264       Если (!PinnedStore->UpdateAnnotation(Updated))
1266         Записывает в bAnyFailed значение true
1270   Если (bAnyFailed)
1272     Вызывает NotifyAnnotationSaveFailed()
```

<a id="sym-980877"></a>

## UE::Insights::TimingProfiler::SUserAnnotationsPanel::OnContextMenuOpening::__anon712dac241e02

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SUserAnnotationsPanel.cpp, строка 1293 · function

```
UE::Insights::TimingProfiler::SUserAnnotationsPanel::OnContextMenuOpening::__anon712dac241e02()
```

Лямбда AST · строки 1293–1295

```
1292 Захват лямбды — [&Extender]
1294 Вызывает Extender.ToggleFloatingAnnotations()
```

<a id="sym-980878"></a>

## UE::Insights::TimingProfiler::SUserAnnotationsPanel::OnContextMenuOpening::__anon712dac241f02

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SUserAnnotationsPanel.cpp, строка 1298 · function

```
UE::Insights::TimingProfiler::SUserAnnotationsPanel::OnContextMenuOpening::__anon712dac241f02()
```

Лямбда AST · строки 1298–1300

```
1297 Захват лямбды — [&Extender]
1299 Возвращает Extender.GetShowFloatingAnnotations()
```

<a id="sym-980879"></a>

## UE::Insights::TimingProfiler::SUserAnnotationsPanel::OnContextMenuOpening::__anon712dac242002

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SUserAnnotationsPanel.cpp, строка 1312 · function

```
UE::Insights::TimingProfiler::SUserAnnotationsPanel::OnContextMenuOpening::__anon712dac242002(const FName& ColumnId, const FText& Label, const FText& Desc)
```

Лямбда AST · строки 1312–1334

```
1311 Захват лямбды — [&MenuBuilder, WeakHeader]
1313 Вызывает MenuBuilder.AddMenuEntry( Label, Desc, FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([WeakHeader, ColumnId]() { TSharedPtr<SHeaderRow> Header = WeakHeader.Pin(); if (Header.IsValid()) { Header->SetShowGeneratedColumn(ColumnId, !Header->IsColumnVisible(ColumnId)); } }), FCanExecuteAction(), FIsActionChecked::CreateLambda([WeakHeader, ColumnId]() { TSharedPtr<SHeaderRow> Header = WeakHeader.Pin(); return Header.IsValid() && Header->IsColumnVisible(ColumnId); }) ), NAME_None, EUserInterfaceActionType::ToggleButton )
```

<a id="sym-980880"></a>

## UE::Insights::TimingProfiler::SUserAnnotationsPanel::OnContextMenuOpening::__anon712dac242002::__anon712dac242102

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SUserAnnotationsPanel.cpp, строка 1317 · function

```
UE::Insights::TimingProfiler::SUserAnnotationsPanel::OnContextMenuOpening::__anon712dac242002::__anon712dac242102()
```

Лямбда AST · строки 1317–1323

```
1316 Захват лямбды — [WeakHeader, ColumnId]
1318 Объявляет — TSharedPtr<SHeaderRow> Header = WeakHeader.Pin();
1319 Если (Header.IsValid())
1321   Вызывает Header->SetShowGeneratedColumn(ColumnId, !Header->IsColumnVisible(ColumnId))
```

<a id="sym-980881"></a>

## UE::Insights::TimingProfiler::SUserAnnotationsPanel::OnContextMenuOpening::__anon712dac242002::__anon712dac242202

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SUserAnnotationsPanel.cpp, строка 1326 · function

```
UE::Insights::TimingProfiler::SUserAnnotationsPanel::OnContextMenuOpening::__anon712dac242002::__anon712dac242202()
```

Лямбда AST · строки 1326–1329

```
1325 Захват лямбды — [WeakHeader, ColumnId]
1327 Объявляет — TSharedPtr<SHeaderRow> Header = WeakHeader.Pin();
1328 Возвращает Header.IsValid() && Header->IsColumnVisible(ColumnId)
```

<a id="sym-980882"></a>

## UE::Insights::TimingProfiler::SUserAnnotationsPanel::OnSearchTextChanged

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SUserAnnotationsPanel.cpp, строка 1356 · function

```
void UE::Insights::TimingProfiler::SUserAnnotationsPanel::OnSearchTextChanged(const FText & NewText)
```

AST · строки 1356–1360

```
1358 Записывает в SearchText значение NewText.ToString()
1359 Вызывает ApplyFilter()
```

<a id="sym-980883"></a>

## UE::Insights::TimingProfiler::SUserAnnotationsPanel::OnKeyDown

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SUserAnnotationsPanel.cpp, строка 1364 · function

```
FReply UE::Insights::TimingProfiler::SUserAnnotationsPanel::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

AST · строки 1364–1379

```
1366 Если (InKeyEvent.GetKey() == EKeys::Delete)
1368   Вызывает DeleteSelectedAnnotations()
1369   Возвращает FReply::Handled()
1372 Если (InKeyEvent.GetKey() == EKeys::F2)
1374   Вызывает EditSelectedAnnotation()
1375   Возвращает FReply::Handled()
1378 Возвращает SCompoundWidget::OnKeyDown(MyGeometry, InKeyEvent)
```

<a id="sym-980884"></a>

## UE::Insights::TimingProfiler::SUserAnnotationsPanel::DeleteSelectedAnnotations

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SUserAnnotationsPanel.cpp, строка 1383 · function

```
void UE::Insights::TimingProfiler::SUserAnnotationsPanel::DeleteSelectedAnnotations()
```

AST · строки 1383–1477

```
1385 Если (!ListView.IsValid())
1387   Завершает вызов без значения
1390 Объявляет — TSharedPtr<FUserAnnotationStore> Store = WeakAnnotationStore.Pin();
1391 Если (!Store.IsValid())
1393   Завершает вызов без значения
1396 Объявляет — TArray<TSharedPtr<FUserAnnotation>> SelectedItems = ListView->GetSelectedItems();
1397 Если (SelectedItems.Num() == 0)
1399   Завершает вызов без значения
1404 Объявляет — TArray<FGuid> IdsToRemove;
1405 Объявляет — TArray<TPair<double, double>> SpansRemoved;
1406 Вызывает IdsToRemove.Reserve(SelectedItems.Num())
1407 Вызывает SpansRemoved.Reserve(SelectedItems.Num())
1408 Перебор — for (const TSharedPtr<FUserAnnotation>& Item : SelectedItems)
1410   Если (Item.IsValid())
1412     Вызывает IdsToRemove.Add(Item->Id)
1413     Если (Item->HasEventAnchor())
1415       Вызывает SpansRemoved.Emplace(Item->EventStartTime, Item->EventEndTime)
1417     Иначе
1417       Если (Item->IsRange())
1419         Вызывает SpansRemoved.Emplace(Item->Time, Item->EndTime)
1424 Объявляет — int32 NumFailed = 0;
1425 Перебор — for (const FGuid& Id : IdsToRemove)
1427   Если (!Store->RemoveAnnotation(Id))
1429     Операция — ++NumFailed
1436 Если (NumFailed > 0)
1438   Объявляет — FNotificationInfo Info(FText::Format( LOCTEXT("AnnotationDeleteFailedFmt", "Failed to delete {0} annotation(s). The sidecar .ini file may be read-only."), FText::AsNumber(NumFailed)));
1442   Записывает в Info.ExpireDuration значение 5.0f
1443   Объявляет — TSharedPtr<SNotificationItem> Item = FSlateNotificationManager::Get().AddNotification(Info);
1444   Если (Item.IsValid())
1446     Вызывает Item->SetCompletionState(SNotificationItem::CS_Fail)
1451 Объявляет — TSharedPtr<STimingView> TimingView = WeakHostTimingView.Pin();
1452 Если (!TimingView.IsValid())
1454   Если (TSharedPtr<FTimingProfilerManager> Manager = FTimingProfilerManager::Get())
1456     Если (TSharedPtr<STimingProfilerWindow> Wnd = Manager->GetProfilerWindow())
1458       Записывает в TimingView значение Wnd->GetTimingView()
1462 Если (TimingView.IsValid())
1464   Объявляет — const double SelStart = TimingView->GetSelectionStartTime();
1465   Объявляет — const double SelEnd = TimingView->GetSelectionEndTime();
1466   Объявляет — const double Epsilon = 1e-6;
1467   Перебор — for (const TPair<double, double>& Span : SpansRemoved)
1469     Если (FMath::IsNearlyEqual(SelStart, Span.Key, Epsilon) && FMath::IsNearlyEqual(SelEnd, Span.Value, Epsilon))
1472       Вызывает TimingView->SelectTimeInterval(0.0, 0.0)
1473       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-980885"></a>

## UE::Insights::TimingProfiler::SUserAnnotationsPanel::EditSelectedAnnotation

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SUserAnnotationsPanel.cpp, строка 1481 · function

```
void UE::Insights::TimingProfiler::SUserAnnotationsPanel::EditSelectedAnnotation()
```

AST · строки 1481–1511

```
1483 Если (!ListView.IsValid())
1485   Завершает вызов без значения
1488 Объявляет — TArray<TSharedPtr<FUserAnnotation>> SelectedItems = ListView->GetSelectedItems();
1489 Если (SelectedItems.Num() != 1 || !SelectedItems[0].IsValid())
1491   Завершает вызов без значения
1494 Объявляет — TSharedPtr<FUserAnnotationStore> Store = WeakAnnotationStore.Pin();
1495 Если (!Store.IsValid())
1497   Завершает вызов без значения
1500 Объявляет — const FUserAnnotation& SelectedAnnotation = *SelectedItems[0];
1502 Объявляет — FTraceInsightsModule& Module = static_cast<FTraceInsightsModule&>( FModuleManager::LoadModuleChecked<IUnrealInsightsModule>("TraceInsights"));
1504 Объявляет — FUserAnnotationsTimingViewExtender& Extender = Module.GetUserAnnotationsExtender();
1506 Объявляет — FUserAnnotationsTimingViewExtender::FAnnotationContext EditCtx = FUserAnnotationsTimingViewExtender::FAnnotationContext::FromAnnotation(SelectedAnnotation);
1509 Объявляет — const FGuid AnnotationId = SelectedAnnotation.Id;
1510 Вызывает Extender.ShowAnnotationDialog(Store, EditCtx, &AnnotationId)
```

<a id="sym-980886"></a>

## UE::Insights::TimingProfiler::SUserAnnotationsPanel::SLATE_BEGIN_ARGS

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SUserAnnotationsPanel.h, строка 31 · function

```
UE::Insights::TimingProfiler::SUserAnnotationsPanel::SLATE_BEGIN_ARGS(SUserAnnotationsPanel)
```

AST · строки 31–31

```
31 Пустое тело функции.
```

<a id="sym-980887"></a>

## UE::Insights::TimingProfiler::SUserAnnotationsPanel::SLATE_ARGUMENT

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SUserAnnotationsPanel.h, строка 34 · prototype

```
UE::Insights::TimingProfiler::SUserAnnotationsPanel::SLATE_ARGUMENT(TWeakPtr<STimingView>,HostTimingView)
```

[Одноимённые определения макроса](macros.md#macro-1803)

Комментарий исходника

```
The hosting window's STimingView — navigate() drives this one, not the first
 STimingView found globally. Leave unset to fall back to Timing Insights.
```

<a id="sym-980888"></a>

## UE::Insights::TimingProfiler::SUserAnnotationsPanel::~SUserAnnotationsPanel

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SUserAnnotationsPanel.h, строка 40 · prototype

```
UE::Insights::TimingProfiler::SUserAnnotationsPanel::~SUserAnnotationsPanel()
```

Реализация для этой записи пока не установлена.

<a id="sym-980889"></a>

## UE::Insights::TimingProfiler::SUserAnnotationsPanel::Tick

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SUserAnnotationsPanel.h, строка 42 · prototype

```
void UE::Insights::TimingProfiler::SUserAnnotationsPanel::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-0981.md#sym-980851)

<a id="sym-980890"></a>

## UE::Insights::TimingProfiler::SUserAnnotationsPanel::OnKeyDown

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SUserAnnotationsPanel.h, строка 43 · prototype

```
FReply UE::Insights::TimingProfiler::SUserAnnotationsPanel::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

[Разбор связанной реализации](symbols-0981.md#sym-980883)

<a id="sym-980891"></a>

## UE::Insights::TimingProfiler::SUserAnnotationsPanel::SupportsKeyboardFocus

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SUserAnnotationsPanel.h, строка 44 · function

```
bool UE::Insights::TimingProfiler::SUserAnnotationsPanel::SupportsKeyboardFocus() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 44–44

```
44 Возвращает true
```

<a id="sym-980892"></a>

## UE::Insights::TimingProfiler::SUserAnnotationsPanel::DeleteSelectedAnnotations

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SUserAnnotationsPanel.h, строка 47 · prototype

```
void UE::Insights::TimingProfiler::SUserAnnotationsPanel::DeleteSelectedAnnotations()
```

[Разбор связанной реализации](symbols-0981.md#sym-980884)

Комментарий исходника

```
Deletes all currently selected annotations.
```

<a id="sym-980893"></a>

## UE::Insights::TimingProfiler::SUserAnnotationsPanel::EditSelectedAnnotation

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SUserAnnotationsPanel.h, строка 50 · prototype

```
void UE::Insights::TimingProfiler::SUserAnnotationsPanel::EditSelectedAnnotation()
```

[Разбор связанной реализации](symbols-0981.md#sym-980885)

Комментарий исходника

```
Opens the edit dialog for the single selected annotation.
```

<a id="sym-980894"></a>

## UE::Insights::TimingProfiler::SUserAnnotationsPanel::RefreshAnnotationList

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SUserAnnotationsPanel.h, строка 54 · prototype

```
void UE::Insights::TimingProfiler::SUserAnnotationsPanel::RefreshAnnotationList()
```

[Разбор связанной реализации](symbols-0981.md#sym-980852)

Комментарий исходника

```
Refreshes the filtered annotation list from the store.
```

<a id="sym-980895"></a>

## UE::Insights::TimingProfiler::SUserAnnotationsPanel::ApplyFilter

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SUserAnnotationsPanel.h, строка 57 · prototype

```
void UE::Insights::TimingProfiler::SUserAnnotationsPanel::ApplyFilter()
```

[Разбор связанной реализации](symbols-0981.md#sym-980853)

Комментарий исходника

```
Applies the current search filter to the annotation list.
```

<a id="sym-980896"></a>

## UE::Insights::TimingProfiler::SUserAnnotationsPanel::NavigateToAnnotation

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SUserAnnotationsPanel.h, строка 60 · prototype

```
void UE::Insights::TimingProfiler::SUserAnnotationsPanel::NavigateToAnnotation(const FUserAnnotation & Annotation)
```

[Разбор связанной реализации](symbols-0981.md#sym-980863)

Комментарий исходника

```
Navigates the timing view to the given annotation.
```

<a id="sym-980897"></a>

## UE::Insights::TimingProfiler::SUserAnnotationsPanel::OnGenerateRow

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SUserAnnotationsPanel.h, строка 63 · prototype

```
TSharedRef<ITableRow> UE::Insights::TimingProfiler::SUserAnnotationsPanel::OnGenerateRow(TSharedPtr<FUserAnnotation> Item,const TSharedRef<STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-0981.md#sym-980865)

Комментарий исходника

```
List view callbacks.
```

<a id="sym-980898"></a>

## UE::Insights::TimingProfiler::SUserAnnotationsPanel::OnSelectionChanged

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SUserAnnotationsPanel.h, строка 64 · prototype

```
void UE::Insights::TimingProfiler::SUserAnnotationsPanel::OnSelectionChanged(TSharedPtr<FUserAnnotation> Item,ESelectInfo::Type SelectInfo)
```

[Разбор связанной реализации](symbols-0981.md#sym-980866)

<a id="sym-980899"></a>

## UE::Insights::TimingProfiler::SUserAnnotationsPanel::OnListItemDoubleClicked

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SUserAnnotationsPanel.h, строка 65 · prototype

```
void UE::Insights::TimingProfiler::SUserAnnotationsPanel::OnListItemDoubleClicked(TSharedPtr<FUserAnnotation> Item)
```

[Разбор связанной реализации](symbols-0981.md#sym-980867)

<a id="sym-980900"></a>

## UE::Insights::TimingProfiler::SUserAnnotationsPanel::OnContextMenuOpening

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SUserAnnotationsPanel.h, строка 68 · prototype

```
TSharedPtr<SWidget> UE::Insights::TimingProfiler::SUserAnnotationsPanel::OnContextMenuOpening()
```

[Разбор связанной реализации](symbols-0981.md#sym-980868)

Комментарий исходника

```
Context menu.
```

<a id="sym-980901"></a>

## UE::Insights::TimingProfiler::SUserAnnotationsPanel::OnSearchTextChanged

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SUserAnnotationsPanel.h, строка 71 · prototype

```
void UE::Insights::TimingProfiler::SUserAnnotationsPanel::OnSearchTextChanged(const FText & NewText)
```

[Разбор связанной реализации](symbols-0981.md#sym-980882)

Комментарий исходника

```
Search box callback.
```

<a id="sym-980902"></a>

## UE::Insights::TimingProfiler::SUserAnnotationsPanel::OnSortColumnHeader

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SUserAnnotationsPanel.h, строка 74 · prototype

```
void UE::Insights::TimingProfiler::SUserAnnotationsPanel::OnSortColumnHeader(EColumnSortPriority::Type SortPriority,const FName & ColumnId,EColumnSortMode::Type NewSortMode)
```

[Разбор связанной реализации](symbols-0981.md#sym-980861)

Комментарий исходника

```
Column sort callback.
```

<a id="sym-980903"></a>

## UE::Insights::TimingProfiler::SUserAnnotationsPanel::GetSortModeForColumn

Source/Developer/TraceInsights/Private/Insights/TimingProfiler/Widgets/SUserAnnotationsPanel.h, строка 77 · prototype

```
EColumnSortMode::Type UE::Insights::TimingProfiler::SUserAnnotationsPanel::GetSortModeForColumn(FName ColumnId) const
```

[Разбор связанной реализации](symbols-0981.md#sym-980862)

Комментарий исходника

```
Returns the current sort mode for the given column.
```

<a id="sym-980904"></a>

## DEFINE_LOG_CATEGORY

Source/Developer/TraceInsights/Private/Insights/TraceInsightsModule.cpp, строка 53 · prototype

```
DEFINE_LOG_CATEGORY(TraceInsights)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-980905"></a>

## UE::Insights::IMPLEMENT_MODULE

Source/Developer/TraceInsights/Private/Insights/TraceInsightsModule.cpp, строка 58 · prototype

```
UE::Insights::IMPLEMENT_MODULE(FTraceInsightsModule,TraceInsights)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-980906"></a>

## UE::Insights::FTraceInsightsModule::StartupModule

Source/Developer/TraceInsights/Private/Insights/TraceInsightsModule.cpp, строка 66 · function

```
void UE::Insights::FTraceInsightsModule::StartupModule()
```

AST · строки 66–107

```
68 Вызывает LLM_SCOPE_BYTAG(Insights)
70 Объявляет — ITraceInsightsCoreModule& TraceInsightsCoreModule = FModuleManager::LoadModuleChecked<ITraceInsightsCoreModule>("TraceInsightsCore");
72 Объявляет — ITraceServicesModule& TraceServicesModule = FModuleManager::LoadModuleChecked<ITraceServicesModule>("TraceServices");
73 Записывает в TraceAnalysisService значение TraceServicesModule.GetAnalysisService()
74 Записывает в TraceModuleService значение TraceServicesModule.GetModuleService()
76 Вызывает FInsightsStyle::Initialize()
77 Ветка препроцессора — #if !WITH_EDITOR
78   Вызывает FAppStyle::SetAppStyleSet(FInsightsStyle::Get())
82 Вызывает RegisterComponent(FInsightsManager::CreateInstance(TraceAnalysisService.ToSharedRef(), TraceModuleService.ToSharedRef()))
85 Вызывает RegisterComponent(UE::Insights::TimingProfiler::FTimingProfilerManager::CreateInstance())
86 Вызывает RegisterComponent(UE::Insights::LoadingProfiler::FLoadingProfilerManager::CreateInstance())
87 Вызывает RegisterComponent(UE::Insights::NetworkingProfiler::FNetworkingProfilerManager::CreateInstance())
88 Вызывает RegisterComponent(UE::Insights::MemoryProfiler::FMemoryProfilerManager::CreateInstance())
89 Вызывает RegisterComponent(UE::Insights::TaskGraphProfiler::FTaskGraphProfilerManager::CreateInstance())
90 Вызывает RegisterComponent(UE::Insights::ContextSwitches::FContextSwitchesProfilerManager::CreateInstance())
91 Вызывает RegisterComponent(UE::Insights::CookProfiler::FCookProfilerManager::CreateInstance())
92 Вызывает RegisterComponent(UE::Insights::ObjectProfiler::FObjectProfilerManager::CreateInstance())
93 Вызывает RegisterComponent(UE::Insights::SpatialProfiler::FSpatialProfilerManager::CreateInstance())
94 Вызывает RegisterComponent(Insights::FTableImportTool::CreateInstance())
97 Вызывает IModularFeatures::Get().RegisterModularFeature( UE::Insights::Timing::TimingViewExtenderFeatureName, &UserAnnotationsExtender)
101 Ветка препроцессора — #if !WITH_EDITOR
102   Объявляет — ISourceCodeAccessModule& SourceCodeAccessModule = FModuleManager::LoadModuleChecked<ISourceCodeAccessModule>("SourceCodeAccess");
103   Вызывает SourceCodeAccessModule.OnOpenFileFailed().AddRaw(this, &FTraceInsightsModule::HandleCodeAccessorOpenFileFailed)
106 Записывает в UnrealInsightsLayoutIni значение GConfig->GetConfigFilename(TEXT("UnrealInsightsLayout"))
```

<a id="sym-980907"></a>

## UE::Insights::FTraceInsightsModule::ShutdownModule

Source/Developer/TraceInsights/Private/Insights/TraceInsightsModule.cpp, строка 111 · function

```
void UE::Insights::FTraceInsightsModule::ShutdownModule()
```

AST · строки 111–181

```
113 Вызывает LLM_SCOPE_BYTAG(Insights)
115 Ветка препроцессора — #if !WITH_EDITOR
116   Если (FModuleManager::Get().IsModuleLoaded("SourceCodeAccess"))
118     Объявляет — ISourceCodeAccessModule& SourceCodeAccessModule = FModuleManager::GetModuleChecked<ISourceCodeAccessModule>("SourceCodeAccess");
119     Вызывает SourceCodeAccessModule.OnOpenFileFailed().RemoveAll(this)
124 Вызывает IModularFeatures::Get().UnregisterModularFeature( UE::Insights::Timing::TimingViewExtenderFeatureName, &UserAnnotationsExtender)
128 Если (PersistentLayout.IsValid())
131   Вызывает FLayoutSaveRestore::SaveToConfig(UnrealInsightsLayoutIni, PersistentLayout.ToSharedRef())
132   Вызывает GConfig->Flush(false, UnrealInsightsLayoutIni)
135 Вызывает UnregisterTabSpawners()
137 Операция — #define INSIGHTS_CHECK_SHARED_REFERENCES 1
138 Ветка препроцессора — #if INSIGHTS_CHECK_SHARED_REFERENCES
139   Объявляет — TSharedPtr<const TraceServices::IAnalysisSession> Session = FInsightsManager::Get()->GetSession();
140   Объявляет — auto TimingInsightsWindow = UE::Insights::TimingProfiler::FTimingProfilerManager::Get()->GetProfilerWindow();
141   Объявляет — auto AssetLoadingInsightsWindow = UE::Insights::LoadingProfiler::FLoadingProfilerManager::Get()->GetProfilerWindow();
142   Объявляет — auto NetworkingInsightsWindow0 = UE::Insights::NetworkingProfiler::FNetworkingProfilerManager::Get()->GetProfilerWindow(0);
143   Объявляет — auto MemoryInsightsWindow = UE::Insights::MemoryProfiler::FMemoryProfilerManager::Get()->GetProfilerWindow();
147 Цикл — for (int32 ComponentIndex = Components.Num() - 1; ComponentIndex >= 0; --ComponentIndex)
149   Вызывает Components[ComponentIndex]->Shutdown()
151 Вызывает Components.Reset()
153 Ветка препроцессора — #if INSIGHTS_CHECK_SHARED_REFERENCES
154   Вызывает ensure(MemoryInsightsWindow.GetSharedReferenceCount() <= 1)
155   Вызывает MemoryInsightsWindow.Reset()
157   Вызывает ensure(NetworkingInsightsWindow0.GetSharedReferenceCount() <= 1)
158   Вызывает NetworkingInsightsWindow0.Reset()
160   Вызывает ensure(AssetLoadingInsightsWindow.GetSharedReferenceCount() <= 1)
161   Вызывает AssetLoadingInsightsWindow.Reset()
163   Вызывает ensure(TimingInsightsWindow.GetSharedReferenceCount() <= 1)
164   Вызывает TimingInsightsWindow.Reset()
166   Если (ensure(Session.GetSharedReferenceCount() <= 1))
168     Вызывает Session.Reset()
170   Иначе
172     Вызывает UE_LOGF(TraceInsights, Warning, "The analysis Session is still referenced! Force delete!")
173     Объявляет — const TraceServices::IAnalysisSession* SessionPtr = Session.Get();
174     Вызывает Session.Reset()
175     Операция — delete SessionPtr
178 Операция — #undef INSIGHTS_CHECK_SHARED_REFERENCES
180 Вызывает FInsightsStyle::Shutdown()
```

<a id="sym-980908"></a>

## UE::Insights::FTraceInsightsModule::RegisterComponent

Source/Developer/TraceInsights/Private/Insights/TraceInsightsModule.cpp, строка 185 · function

```
void UE::Insights::FTraceInsightsModule::RegisterComponent(TSharedPtr<IInsightsComponent> Component)
```

AST · строки 185–193

```
187 Если (Component.IsValid())
189   Вызывает LLM_SCOPE_BYTAG(Insights)
190   Вызывает Components.Add(Component.ToSharedRef())
191   Вызывает Component->Initialize(*this)
```

<a id="sym-980909"></a>

## UE::Insights::FTraceInsightsModule::UnregisterComponent

Source/Developer/TraceInsights/Private/Insights/TraceInsightsModule.cpp, строка 197 · function

```
void UE::Insights::FTraceInsightsModule::UnregisterComponent(TSharedPtr<IInsightsComponent> Component)
```

AST · строки 197–205

```
199 Если (Component.IsValid())
201   Вызывает LLM_SCOPE_BYTAG(Insights)
202   Вызывает Component->Shutdown()
203   Вызывает Components.Remove(Component.ToSharedRef())
```

<a id="sym-980910"></a>

## UE::Insights::FTraceInsightsModule::GetInsightsManager

Source/Developer/TraceInsights/Private/Insights/TraceInsightsModule.cpp, строка 209 · function

```
TSharedPtr<::Insights::IInsightsManager> UE::Insights::FTraceInsightsModule::GetInsightsManager()
```

Возвращает результат FInsightsManager::Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 209–212

```
211 Возвращает FInsightsManager::Get()
```

<a id="sym-980911"></a>

## UE::Insights::FTraceInsightsModule::CreateDefaultStore

Source/Developer/TraceInsights/Private/Insights/TraceInsightsModule.cpp, строка 216 · function

```
void UE::Insights::FTraceInsightsModule::CreateDefaultStore()
```

AST · строки 216–219

```
218 Вызывает ConnectToStore(TEXT("127.0.0.1"))
```

<a id="sym-980912"></a>

## UE::Insights::FTraceInsightsModule::GetDefaultStoreDir

Source/Developer/TraceInsights/Private/Insights/TraceInsightsModule.cpp, строка 223 · function

```
FString UE::Insights::FTraceInsightsModule::GetDefaultStoreDir()
```

AST · строки 223–243

```
225 Объявляет — using UE::Trace::FStoreClient;
227 Объявляет — TUniquePtr<FStoreClient> StoreClient(FStoreClient::Create(TEXT("localhost")));
229 Если (!StoreClient)
231   Вызывает UE_LOGF(TraceInsights, Error, "Failed to connect to the store client.")
232   Возвращает FString("")
235 Объявляет — const FStoreClient::FStatus* Status = StoreClient->GetStatus();
236 Если (!Status)
238   Вызывает UE_LOGF(TraceInsights, Error, "Failed to get the status of the store client.")
239   Возвращает FString("")
242 Возвращает FString(Status->GetStoreDir())
```

<a id="sym-980913"></a>

## UE::Insights::FTraceInsightsModule::GetStoreClient

Source/Developer/TraceInsights/Private/Insights/TraceInsightsModule.cpp, строка 247 · function

```
UE::Trace::FStoreClient * UE::Insights::FTraceInsightsModule::GetStoreClient()
```

AST · строки 247–250

```
249 Возвращает FInsightsManager::Get()->GetStoreClient()
```

<a id="sym-980914"></a>

## UE::Insights::FTraceInsightsModule::ConnectToStore

Source/Developer/TraceInsights/Private/Insights/TraceInsightsModule.cpp, строка 254 · function

```
bool UE::Insights::FTraceInsightsModule::ConnectToStore(const TCHAR * InStoreHost,uint32 InStorePort)
```

AST · строки 254–257

```
256 Возвращает FInsightsManager::Get()->ConnectToStore(InStoreHost, InStorePort)
```

<a id="sym-980915"></a>

## UE::Insights::FTraceInsightsModule::RegisterTabSpawners

Source/Developer/TraceInsights/Private/Insights/TraceInsightsModule.cpp, строка 261 · function

```
void UE::Insights::FTraceInsightsModule::RegisterTabSpawners()
```

AST · строки 261–268

```
264 Перебор — for (TSharedRef<IInsightsComponent>& Component : Components)
266   Вызывает Component->RegisterMajorTabs(*this)
```

<a id="sym-980916"></a>

## UE::Insights::FTraceInsightsModule::UnregisterTabSpawners

Source/Developer/TraceInsights/Private/Insights/TraceInsightsModule.cpp, строка 272 · function

```
void UE::Insights::FTraceInsightsModule::UnregisterTabSpawners()
```

AST · строки 272–279

```
275 Цикл — for (int32 ComponentIndex = Components.Num() - 1; ComponentIndex >= 0; --ComponentIndex)
277   Вызывает Components[ComponentIndex]->UnregisterMajorTabs()
```

<a id="sym-980917"></a>

## UE::Insights::FTraceInsightsModule::CreateSessionViewer

Source/Developer/TraceInsights/Private/Insights/TraceInsightsModule.cpp, строка 283 · function

```
void UE::Insights::FTraceInsightsModule::CreateSessionViewer(bool bAllowDebugTools)
```

AST · строки 283–371

```
285 Вызывает RegisterTabSpawners()
287 Ветка препроцессора — #if !WITH_EDITOR || defined(__INTELLISENSE__)
292   Ветка препроцессора — #if PLATFORM_MAC
293     Объявляет — const bool bEmbedTitleAreaContent = true;
294     Ветка препроцессора — #else
295       Объявляет — const bool bEmbedTitleAreaContent = false;
299   Объявляет — FDisplayMetrics DisplayMetrics;
300   Вызывает FSlateApplication::Get().GetDisplayMetrics(DisplayMetrics)
301   Объявляет — const float DPIScaleFactor = FPlatformApplicationMisc::GetDPIScaleFactorAtPoint( static_cast<float>(DisplayMetrics.PrimaryDisplayWorkAreaRect.Left), static_cast<float>(DisplayMetrics.PrimaryDisplayWorkAreaRect.Top));
305   Объявляет — const FVector2D ClientSize(1280.f * DPIScaleFactor, 720.0f * DPIScaleFactor);
307   Объявляет — TSharedRef<SWindow> RootWindow = SNew(SWindow) .Title(NSLOCTEXT("TraceInsightsModule", "UnrealInsightsAppName", "Unreal Insights")) .CreateTitleBar(!bEmbedTitleAreaContent) .SupportsMaximize(true) .SupportsMinimize(true) .IsInitiallyMaximized(false) .IsInitiallyMinimized(false) .SizingRule(ESizingRule::UserSized) .AutoCenter(EAutoCenter::PreferredWorkArea) .ClientSize(ClientSize) .AdjustInitialSizeAndPositionForDPIScale(false);
319   Объявляет — const bool bShowRootWindowImmediately = false;
320   Вызывает FSlateApplication::Get().AddWindow(RootWindow, bShowRootWindowImmediately)
322   Вызывает FGlobalTabmanager::Get()->SetRootWindow(RootWindow)
323   Вызывает FGlobalTabmanager::Get()->SetAllowWindowMenuBar(true)
325   Вызывает FSlateNotificationManager::Get().SetRootWindow(RootWindow)
330   Объявляет — TSharedRef<FTabManager::FLayout> DefaultLayout = FTabManager::NewLayout("UnrealInsightsLayout_v1.2");
332   Вызывает AddAreaForSessionViewer(DefaultLayout)
334   Вызывает AddAreaForWidgetReflector(DefaultLayout, false)
337   Записывает в PersistentLayout значение FLayoutSaveRestore::LoadFromConfig(UnrealInsightsLayoutIni, DefaultLayout)
340   Объявляет — const EOutputCanBeNullptr OutputCanBeNullptr = EOutputCanBeNullptr::Never;
341   Объявляет — TSharedPtr<SWidget> Content = FGlobalTabmanager::Get()->RestoreFrom(PersistentLayout.ToSharedRef(), RootWindow, bEmbedTitleAreaContent, OutputCanBeNullptr);
343   Вызывает RootWindow->SetContent( SNew(SOverlay) + SOverlay::Slot() .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) [ Content.ToSharedRef() ] + SOverlay::Slot() .HAlign(HAlign_Right) .VAlign(VAlign_Top) .Padding(0.0f, 15.0f, 4.0f, 0.0f) [ VersionWidgetVM->CreateWidget() ] )
361   Вызывает RootWindow->GetOnWindowClosedEvent().AddRaw(this, &FTraceInsightsModule::OnWindowClosedEvent)
366   Вызывает RootWindow->ShowWindow()
367   Объявляет — const bool bForceWindowToFront = true;
368   Вызывает RootWindow->BringToFront(bForceWindowToFront)
```

<a id="sym-980918"></a>

## UE::Insights::FTraceInsightsModule::AddAreaForSessionViewer

Source/Developer/TraceInsights/Private/Insights/TraceInsightsModule.cpp, строка 375 · function

```
void UE::Insights::FTraceInsightsModule::AddAreaForSessionViewer(TSharedRef<FTabManager::FLayout> Layout)
```

AST · строки 375–414

```
377 Объявляет — TSharedRef<FTabManager::FStack> Stack = FTabManager::NewStack();
379 Ветка препроцессора — #if WITH_EDITOR
381   Вызывает Stack->AddTab(FInsightsManagerTabs::SessionInfoTabId, ETabState::ClosedTab)
382   Вызывает Stack->AddTab(FInsightsManagerTabs::TimingProfilerTabId, ETabState::ClosedTab)
383   Вызывает Stack->AddTab(FInsightsManagerTabs::LoadingProfilerTabId, ETabState::ClosedTab)
384   Вызывает Stack->AddTab(FInsightsManagerTabs::NetworkingProfilerTabId, ETabState::ClosedTab)
385   Вызывает Stack->AddTab(FInsightsManagerTabs::MemoryProfilerTabId, ETabState::ClosedTab)
386   Вызывает Stack->AddTab(UE::Insights::ObjectProfiler::ObjectProfilerTabId, ETabState::ClosedTab)
387   Вызывает Stack->AddTab(UE::Insights::SpatialProfiler::SpatialProfilerTabId, ETabState::ClosedTab)
391   Объявляет — const float DPIScaleFactor = FPlatformApplicationMisc::GetDPIScaleFactorAtPoint(10.0f, 10.0f);
392   Вызывает Layout->AddArea ( FTabManager::NewArea(1280.f * DPIScaleFactor, 720.0f * DPIScaleFactor) ->Split(Stack) )
397   Ветка препроцессора — #else
398     Вызывает Stack->AddTab(FInsightsManagerTabs::SessionInfoTabId, ETabState::OpenedTab)
399     Вызывает Stack->AddTab(FInsightsManagerTabs::TimingProfilerTabId, ETabState::OpenedTab)
400     Вызывает Stack->AddTab(FInsightsManagerTabs::LoadingProfilerTabId, ETabState::ClosedTab)
401     Вызывает Stack->AddTab(FInsightsManagerTabs::NetworkingProfilerTabId, ETabState::ClosedTab)
402     Вызывает Stack->AddTab(FInsightsManagerTabs::MemoryProfilerTabId, ETabState::ClosedTab)
403     Вызывает Stack->AddTab(FInsightsManagerTabs::MessageLogTabId, ETabState::ClosedTab)
404     Вызывает Stack->AddTab(UE::Insights::ObjectProfiler::ObjectProfilerTabId, ETabState::ClosedTab)
405     Вызывает Stack->AddTab(UE::Insights::SpatialProfiler::SpatialProfilerTabId, ETabState::ClosedTab)
406     Вызывает Stack->SetForegroundTab(FTabId(FInsightsManagerTabs::TimingProfilerTabId))
408     Вызывает Layout->AddArea ( FTabManager::NewPrimaryArea() ->Split(Stack) )
```

<a id="sym-980919"></a>

## UE::Insights::FTraceInsightsModule::AddAreaForWidgetReflector

Source/Developer/TraceInsights/Private/Insights/TraceInsightsModule.cpp, строка 418 · function

```
void UE::Insights::FTraceInsightsModule::AddAreaForWidgetReflector(TSharedRef<FTabManager::FLayout> Layout,bool bIsOpenedTab)
```

AST · строки 418–432

```
420 Объявляет — const float DPIScaleFactor = FPlatformApplicationMisc::GetDPIScaleFactorAtPoint(10.0f, 10.0f);
423 Вызывает Layout->AddArea ( FTabManager::NewArea(800.0f * DPIScaleFactor, 400.0f * DPIScaleFactor) ->SetWindow(FVector2D(10.0f * DPIScaleFactor, 10.0f * DPIScaleFactor), false) ->Split ( FTabManager::NewStack()->AddTab(FTabId("WidgetReflector"), bIsOpenedTab ? ETabState::OpenedTab : ETabState::ClosedTab) ) )
```

<a id="sym-980920"></a>

## UE::Insights::FTraceInsightsModule::ShutdownUserInterface

Source/Developer/TraceInsights/Private/Insights/TraceInsightsModule.cpp, строка 436 · function

```
void UE::Insights::FTraceInsightsModule::ShutdownUserInterface()
```

AST · строки 436–444

```
438 Если (PersistentLayout.IsValid())
441   Вызывает FLayoutSaveRestore::SaveToConfig(UnrealInsightsLayoutIni, PersistentLayout.ToSharedRef())
442   Вызывает GConfig->Flush(false, UnrealInsightsLayoutIni)
```

<a id="sym-980921"></a>

## UE::Insights::FTraceInsightsModule::RegisterMajorTabConfig

Source/Developer/TraceInsights/Private/Insights/TraceInsightsModule.cpp, строка 448 · function

```
void UE::Insights::FTraceInsightsModule::RegisterMajorTabConfig(const FName & InMajorTabId,const FInsightsMajorTabConfig & InConfig)
```

Передаёт управление TabConfigs.Add с аргументами InMajorTabId, InConfig. Сам вызов записан как отдельная инструкция.

AST · строки 448–451

```
450 Вызывает TabConfigs.Add(InMajorTabId, InConfig)
```

<a id="sym-980922"></a>

## UE::Insights::FTraceInsightsModule::UnregisterMajorTabConfig

Source/Developer/TraceInsights/Private/Insights/TraceInsightsModule.cpp, строка 455 · function

```
void UE::Insights::FTraceInsightsModule::UnregisterMajorTabConfig(const FName & InMajorTabId)
```

Передаёт управление TabConfigs.Remove с аргументами InMajorTabId. Сам вызов записан как отдельная инструкция.

AST · строки 455–458

```
457 Вызывает TabConfigs.Remove(InMajorTabId)
```

<a id="sym-980923"></a>

## UE::Insights::FTraceInsightsModule::OnRegisterMajorTabExtension

Source/Developer/TraceInsights/Private/Insights/TraceInsightsModule.cpp, строка 462 · function

```
FOnRegisterMajorTabExtensions & UE::Insights::FTraceInsightsModule::OnRegisterMajorTabExtension(const FName & InMajorTabId)
```

Возвращает результат MajorTabExtensionDelegates.FindOrAdd с аргументами InMajorTabId. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 462–465

```
464 Возвращает MajorTabExtensionDelegates.FindOrAdd(InMajorTabId)
```

<a id="sym-980924"></a>

## UE::Insights::FTraceInsightsModule::FindMajorTabConfig

Source/Developer/TraceInsights/Private/Insights/TraceInsightsModule.cpp, строка 469 · function

```
const FInsightsMajorTabConfig & UE::Insights::FTraceInsightsModule::FindMajorTabConfig(const FName & InMajorTabId) const
```

Границы Ctags · строки 469–479

```
471 Объявляет — const FInsightsMajorTabConfig* FoundConfig = TabConfigs.Find(InMajorTabId);
472 Если (FoundConfig != nullptr)
474   Возвращает *FoundConfig
477 Объявляет — static FInsightsMajorTabConfig DefaultConfig;
478 Возвращает DefaultConfig
```

<a id="sym-980925"></a>

## UE::Insights::FTraceInsightsModule::FindMajorTabLayoutExtension

Source/Developer/TraceInsights/Private/Insights/TraceInsightsModule.cpp, строка 483 · function

```
FOnRegisterMajorTabExtensions * UE::Insights::FTraceInsightsModule::FindMajorTabLayoutExtension(const FName & InMajorTabId)
```

Возвращает результат MajorTabExtensionDelegates.Find с аргументами InMajorTabId. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 483–486

```
485 Возвращает MajorTabExtensionDelegates.Find(InMajorTabId)
```

<a id="sym-980926"></a>

## UE::Insights::FTraceInsightsModule::GetUnrealInsightsLayoutIni

Source/Developer/TraceInsights/Private/Insights/TraceInsightsModule.cpp, строка 490 · function

```
const FString & UE::Insights::FTraceInsightsModule::GetUnrealInsightsLayoutIni()
```

Границы Ctags · строки 490–493

```
492 Возвращает UnrealInsightsLayoutIni
```

<a id="sym-980927"></a>

## UE::Insights::FTraceInsightsModule::SetUnrealInsightsLayoutIni

Source/Developer/TraceInsights/Private/Insights/TraceInsightsModule.cpp, строка 497 · function

```
void UE::Insights::FTraceInsightsModule::SetUnrealInsightsLayoutIni(const FString & InIniPath)
```

Выполняет присваивание UnrealInsightsLayoutIni из InIniPath. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 497–500

```
499 Записывает в UnrealInsightsLayoutIni значение InIniPath
```

<a id="sym-980928"></a>

## UE::Insights::FTraceInsightsModule::GetAnalysisSession

Source/Developer/TraceInsights/Private/Insights/TraceInsightsModule.cpp, строка 504 · function

```
TSharedPtr<const TraceServices::IAnalysisSession> UE::Insights::FTraceInsightsModule::GetAnalysisSession() const
```

AST · строки 504–507

```
506 Возвращает FInsightsManager::Get()->GetSession()
```

<a id="sym-980929"></a>

## UE::Insights::FTraceInsightsModule::SetAutoQuit

Source/Developer/TraceInsights/Private/Insights/TraceInsightsModule.cpp, строка 511 · function

```
void UE::Insights::FTraceInsightsModule::SetAutoQuit(bool bInAutoQuit,bool bInWaitForSymbolResolver)
```

AST · строки 511–514

```
513 Вызывает FInsightsManager::Get()->SetAutoQuit(bInAutoQuit, bInWaitForSymbolResolver)
```

<a id="sym-980930"></a>

## UE::Insights::FTraceInsightsModule::StartAnalysisForTrace

Source/Developer/TraceInsights/Private/Insights/TraceInsightsModule.cpp, строка 518 · function

```
void UE::Insights::FTraceInsightsModule::StartAnalysisForTrace(uint32 InTraceId)
```

AST · строки 518–525

```
520 Если (InTraceId != 0)
522   Вызывает FInsightsManager::Get()->LoadTrace(InTraceId)
524 Вызывает UpdateAppTitle()
```

<a id="sym-980931"></a>

## UE::Insights::FTraceInsightsModule::StartAnalysisForLastLiveSession

Source/Developer/TraceInsights/Private/Insights/TraceInsightsModule.cpp, строка 529 · function

```
void UE::Insights::FTraceInsightsModule::StartAnalysisForLastLiveSession(float InRetryTime)
```

AST · строки 529–533

```
531 Вызывает FInsightsManager::Get()->LoadLastLiveSession(InRetryTime)
532 Вызывает UpdateAppTitle()
```

<a id="sym-980932"></a>

## UE::Insights::FTraceInsightsModule::StartAnalysisForTraceFile

Source/Developer/TraceInsights/Private/Insights/TraceInsightsModule.cpp, строка 537 · function

```
void UE::Insights::FTraceInsightsModule::StartAnalysisForTraceFile(const TCHAR * InTraceFile)
```

AST · строки 537–544

```
539 Если (InTraceFile != nullptr)
541   Вызывает FInsightsManager::Get()->LoadTraceFile(FString(InTraceFile))
543 Вызывает UpdateAppTitle()
```

<a id="sym-980933"></a>

## UE::Insights::FTraceInsightsModule::StartAnalysisWithDirectTrace

Source/Developer/TraceInsights/Private/Insights/TraceInsightsModule.cpp, строка 548 · function

```
uint16 UE::Insights::FTraceInsightsModule::StartAnalysisWithDirectTrace(const TCHAR * InStreamName,uint16 InPort)
```

AST · строки 548–553

```
550 Объявляет — uint16 Port = FInsightsManager::Get()->ListenForDirectTrace(InStreamName, InPort);
551 Вызывает UpdateAppTitle()
552 Возвращает Port
```

<a id="sym-980934"></a>

## UE::Insights::FTraceInsightsModule::StartAnalysisWithSecureTrace

Source/Developer/TraceInsights/Private/Insights/TraceInsightsModule.cpp, строка 556 · function

```
void UE::Insights::FTraceInsightsModule::StartAnalysisWithSecureTrace(FStringView Host,uint16 Port,TConstArrayView<uint8> AuthorizationToken,FStringView CertificateFile,TConstArrayView<uint8> CertificateAuthority,FAnsiStringView Identity)
```

AST · строки 556–560

```
558 Вызывает FInsightsManager::Get()->ConnectToSecureTrace(Host, Port, AuthorizationToken, CertificateFile, CertificateAuthority, Identity)
559 Вызывает UpdateAppTitle()
```

<a id="sym-980935"></a>

## UE::Insights::FTraceInsightsModule::StartAnalysisWithStream

Source/Developer/TraceInsights/Private/Insights/TraceInsightsModule.cpp, строка 564 · function

```
void UE::Insights::FTraceInsightsModule::StartAnalysisWithStream(TUniquePtr<UE::Trace::IInDataStream> && InStream,const TCHAR * InStreamName)
```

AST · строки 564–568

```
566 Вызывает FInsightsManager::Get()->StartAnalysisWithStream(MoveTemp(InStream), InStreamName)
567 Вызывает UpdateAppTitle()
```

<a id="sym-980936"></a>

## UE::Insights::FTraceInsightsModule::OnWindowClosedEvent

Source/Developer/TraceInsights/Private/Insights/TraceInsightsModule.cpp, строка 572 · function

```
void UE::Insights::FTraceInsightsModule::OnWindowClosedEvent(const TSharedRef<SWindow> &)
```

AST · строки 572–580

```
574 Перебор — for (TSharedRef<IInsightsComponent>& Component : Components)
576   Вызывает Component->OnWindowClosedEvent()
579 Вызывает FGlobalTabmanager::Get()->SaveAllVisualState()
```

<a id="sym-980937"></a>

## UE::Insights::FTraceInsightsModule::InitializeTesting

Source/Developer/TraceInsights/Private/Insights/TraceInsightsModule.cpp, строка 584 · function

```
void UE::Insights::FTraceInsightsModule::InitializeTesting(bool bInInitAutomationModules,bool bInAutoQuit)
```

AST · строки 584–594

```
586 Ветка препроцессора — #if !UE_BUILD_SHIPPING && !WITH_EDITOR
587   Объявляет — auto TestRunner = FInsightsTestRunner::CreateInstance();
589   Вызывает TestRunner->SetInitAutomationModules(bInInitAutomationModules)
590   Вызывает TestRunner->SetAutoQuit(bInAutoQuit)
592   Вызывает RegisterComponent(TestRunner)
```

<a id="sym-980938"></a>

## UE::Insights::FTraceInsightsModule::ScheduleCommand

Source/Developer/TraceInsights/Private/Insights/TraceInsightsModule.cpp, строка 598 · function

```
void UE::Insights::FTraceInsightsModule::ScheduleCommand(const FString & InCmd)
```

AST · строки 598–613

```
600 Объявляет — FString ActualCmd = InCmd;
601 Вызывает ActualCmd.TrimCharInline(TEXT('\"'), nullptr)
602 Вызывает ActualCmd.TrimCharInline(TEXT('\''), nullptr)
604 Ветка препроцессора — #if !UE_BUILD_SHIPPING && !WITH_EDITOR
605   Если (ActualCmd.StartsWith(TEXT("Automation RunTests")))
607     Вызывает FInsightsTestRunner::Get()->ScheduleCommand(ActualCmd)
608     Завершает вызов без значения
612 Вызывает FInsightsManager::Get()->ScheduleCommand(ActualCmd)
```

<a id="sym-980939"></a>

## UE::Insights::FTraceInsightsModule::Exec

Source/Developer/TraceInsights/Private/Insights/TraceInsightsModule.cpp, строка 617 · function

```
bool UE::Insights::FTraceInsightsModule::Exec(const TCHAR * Cmd,FOutputDevice & Ar)
```

AST · строки 617–628

```
619 Перебор — for (TSharedRef<IInsightsComponent>& Component : Components)
621   Если (Component->Exec(Cmd, Ar))
623     Возвращает true
627 Возвращает false
```

<a id="sym-980940"></a>

## UE::Insights::FTraceInsightsModule::UpdateAppTitle

Source/Developer/TraceInsights/Private/Insights/TraceInsightsModule.cpp, строка 632 · function

```
void UE::Insights::FTraceInsightsModule::UpdateAppTitle()
```

AST · строки 632–635

```
634 Вызывает FInsightsManager::Get()->UpdateAppTitle()
```

<a id="sym-980941"></a>

## UE::Insights::FTraceInsightsModule::HandleCodeAccessorOpenFileFailed

Source/Developer/TraceInsights/Private/Insights/TraceInsightsModule.cpp, строка 639 · function

```
void UE::Insights::FTraceInsightsModule::HandleCodeAccessorOpenFileFailed(const FString & Filename)
```

AST · строки 639–646

```
641 Объявляет — FMessageLog ReportMessageLog(FInsightsManager::Get()->GetLogListingName());
642 Объявляет — FText Text = FText::Format(NSLOCTEXT("TraceInsightsModule", "FailedToOpenSourceFile", "Failed to open source file!\n\"{0}\""), FText::FromString(Filename));
643 Объявляет — TSharedRef<FTokenizedMessage> Message = FTokenizedMessage::Create(EMessageSeverity::Warning, Text);
644 Вызывает ReportMessageLog.AddMessage(Message)
645 Вызывает ReportMessageLog.Notify()
```

<a id="sym-980942"></a>

## UE::Insights::FTraceInsightsModule::SetAssetInfoProvider

Source/Developer/TraceInsights/Private/Insights/TraceInsightsModule.cpp, строка 650 · function

```
void UE::Insights::FTraceInsightsModule::SetAssetInfoProvider(TSharedPtr<UE::Insights::ObjectProfiler::IAssetInfoProvider> InProvider)
```

AST · строки 650–665

```
653 Записывает в AssetInfoProvider значение InProvider
656 Если (TSharedPtr<UE::Insights::ObjectProfiler::FObjectProfilerManager> Manager = UE::Insights::ObjectProfiler::FObjectProfilerManager::Get())
659   Если (TSharedPtr<UE::Insights::ObjectProfiler::SObjectProfilerWindow> Window = Manager->GetProfilerWindow())
662     Вызывает Window->SetAssetInfoProvider(InProvider)
```

<a id="sym-980943"></a>

## UE::Insights::FTraceInsightsModule::GetAssetInfoProvider

Source/Developer/TraceInsights/Private/Insights/TraceInsightsModule.cpp, строка 670 · function

```
TSharedPtr<UE::Insights::ObjectProfiler::IAssetInfoProvider> UE::Insights::FTraceInsightsModule::GetAssetInfoProvider() const
```

AST · строки 670–673

```
672 Возвращает AssetInfoProvider
```

<a id="sym-980944"></a>

## UE::Insights::FTraceInsightsModule::OpenMemoryAllocationsView

Source/Developer/TraceInsights/Private/Insights/TraceInsightsModule.cpp, строка 675 · function

```
void UE::Insights::FTraceInsightsModule::OpenMemoryAllocationsView(double InTimeA,const FText & InTabDisplayName,const TSet<FString> & InPackageFilter)
```

AST · строки 675–725

```
677 Объявляет — using namespace UE::Insights::MemoryProfiler;
679 Вызывает check(IsInGameThread())
681 Объявляет — TSharedPtr<FMemoryProfilerManager> Manager = FMemoryProfilerManager::Get();
682 Если (!Manager.IsValid())
684   Вызывает UE_LOGF(TraceInsights, Warning, "Cannot open Memory allocations view: Memory Profiler is not loaded.")
685   Завершает вызов без значения
688 Объявляет — TSharedPtr<SMemoryProfilerWindow> Window = Manager->GetProfilerWindow();
689 Если (!Window.IsValid())
691   Вызывает UE_LOGF(TraceInsights, Warning, "Cannot open Memory allocations view: Memory Profiler window is not open.")
692   Завершает вызов без значения
695 Объявляет — FMemorySharedState& SharedState = Window->GetSharedState();
697 Объявляет — TSharedPtr<FMemoryRuleSpec> ActiveAllocsRule;
698 Перебор — for (const TSharedPtr<FMemoryRuleSpec>& Rule : SharedState.GetMemoryRules())
700   Если (Rule.IsValid() && Rule->GetValue() == TraceServices::IAllocationsProvider::EQueryRule::aAf)
702     Записывает в ActiveAllocsRule значение Rule
703     Выходит из ближайшего цикла или switch — break;
707 Если (!ActiveAllocsRule.IsValid())
709   Вызывает UE_LOGF(TraceInsights, Warning, "Cannot open Memory allocations view: 'aAf' rule not registered.")
710   Завершает вызов без значения
713 Объявляет — TSharedPtr<SMemAllocTableTreeView> MemAllocTableTreeView = Window->OpenNewMemAllocTableTreeViewTab(InTabDisplayName);
714 Если (!MemAllocTableTreeView.IsValid())
716   Вызывает UE_LOGF(TraceInsights, Warning, "Cannot open Memory allocations view: failed to create allocations tab.")
717   Завершает вызов без значения
720 Объявляет — SMemAllocTableTreeView::FQueryParams QueryParams;
721 Записывает в QueryParams.Rule значение ActiveAllocsRule
722 Записывает в QueryParams.TimeMarkers[0] значение InTimeA
723 Записывает в QueryParams.PackageFilter значение InPackageFilter
724 Вызывает MemAllocTableTreeView->SetQueryParams(QueryParams)
```

<a id="sym-980945"></a>

## UE::Insights::FTraceInsightsModule::FTraceInsightsModule

Source/Developer/TraceInsights/Private/Insights/TraceInsightsModule.h, строка 40 · function

```
UE::Insights::FTraceInsightsModule::FTraceInsightsModule()
```

AST · строки 40–43

```
41 Инициализирует — : VersionWidgetVM(MakeShared<FVersionWidget>())
42 Пустое тело функции.
```

<a id="sym-980946"></a>

## UE::Insights::FTraceInsightsModule::~FTraceInsightsModule

Source/Developer/TraceInsights/Private/Insights/TraceInsightsModule.h, строка 44 · prototype

```
UE::Insights::FTraceInsightsModule::~FTraceInsightsModule()
```

Явное объявление · строки 44–44

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-980947"></a>

## UE::Insights::FTraceInsightsModule::StartupModule

Source/Developer/TraceInsights/Private/Insights/TraceInsightsModule.h, строка 46 · prototype

```
void UE::Insights::FTraceInsightsModule::StartupModule()
```

[Разбор связанной реализации](symbols-0981.md#sym-980906)

<a id="sym-980948"></a>

## UE::Insights::FTraceInsightsModule::ShutdownModule

Source/Developer/TraceInsights/Private/Insights/TraceInsightsModule.h, строка 47 · prototype

```
void UE::Insights::FTraceInsightsModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0981.md#sym-980907)

<a id="sym-980949"></a>

## UE::Insights::FTraceInsightsModule::SupportsDynamicReloading

Source/Developer/TraceInsights/Private/Insights/TraceInsightsModule.h, строка 49 · function

```
bool UE::Insights::FTraceInsightsModule::SupportsDynamicReloading()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 49–52

```
51 Возвращает false
```

<a id="sym-980950"></a>

## UE::Insights::FTraceInsightsModule::CreateDefaultStore

Source/Developer/TraceInsights/Private/Insights/TraceInsightsModule.h, строка 54 · prototype

```
void UE::Insights::FTraceInsightsModule::CreateDefaultStore()
```

[Разбор связанной реализации](symbols-0981.md#sym-980911)

<a id="sym-980951"></a>

## UE::Insights::FTraceInsightsModule::GetDefaultStoreDir

Source/Developer/TraceInsights/Private/Insights/TraceInsightsModule.h, строка 55 · prototype

```
FString UE::Insights::FTraceInsightsModule::GetDefaultStoreDir()
```

[Разбор связанной реализации](symbols-0981.md#sym-980912)

<a id="sym-980952"></a>

## UE::Insights::FTraceInsightsModule::GetStoreClient

Source/Developer/TraceInsights/Private/Insights/TraceInsightsModule.h, строка 57 · prototype

```
UE::Trace::FStoreClient * UE::Insights::FTraceInsightsModule::GetStoreClient()
```

[Разбор связанной реализации](symbols-0981.md#sym-980913)

<a id="sym-980953"></a>

## UE::Insights::FTraceInsightsModule::ConnectToStore

Source/Developer/TraceInsights/Private/Insights/TraceInsightsModule.h, строка 58 · prototype

```
bool UE::Insights::FTraceInsightsModule::ConnectToStore(const TCHAR * InStoreHost,uint32 InStorePort=0)
```

[Разбор связанной реализации](symbols-0981.md#sym-980914)

<a id="sym-980954"></a>

## UE::Insights::FTraceInsightsModule::CreateSessionViewer

Source/Developer/TraceInsights/Private/Insights/TraceInsightsModule.h, строка 60 · prototype

```
void UE::Insights::FTraceInsightsModule::CreateSessionViewer(bool bAllowDebugTools=false)
```

[Разбор связанной реализации](symbols-0981.md#sym-980917)

<a id="sym-980955"></a>

## UE::Insights::FTraceInsightsModule::GetInsightsManager

Source/Developer/TraceInsights/Private/Insights/TraceInsightsModule.h, строка 62 · prototype

```
TSharedPtr<::Insights::IInsightsManager> UE::Insights::FTraceInsightsModule::GetInsightsManager()
```

[Разбор связанной реализации](symbols-0981.md#sym-980910)

<a id="sym-980956"></a>

## UE::Insights::FTraceInsightsModule::GetAnalysisSession

Source/Developer/TraceInsights/Private/Insights/TraceInsightsModule.h, строка 63 · prototype

```
TSharedPtr<const TraceServices::IAnalysisSession> UE::Insights::FTraceInsightsModule::GetAnalysisSession() const
```

[Разбор связанной реализации](symbols-0981.md#sym-980928)

<a id="sym-980957"></a>

## UE::Insights::FTraceInsightsModule::SetAutoQuit

Source/Developer/TraceInsights/Private/Insights/TraceInsightsModule.h, строка 65 · prototype

```
void UE::Insights::FTraceInsightsModule::SetAutoQuit(bool bInAutoQuit,bool bInWaitForSymbolResolver=false)
```

[Разбор связанной реализации](symbols-0981.md#sym-980929)

<a id="sym-980958"></a>

## UE::Insights::FTraceInsightsModule::StartAnalysisForTrace

Source/Developer/TraceInsights/Private/Insights/TraceInsightsModule.h, строка 67 · prototype

```
void UE::Insights::FTraceInsightsModule::StartAnalysisForTrace(uint32 InTraceId)
```

[Разбор связанной реализации](symbols-0981.md#sym-980930)

<a id="sym-980959"></a>

## UE::Insights::FTraceInsightsModule::StartAnalysisForLastLiveSession

Source/Developer/TraceInsights/Private/Insights/TraceInsightsModule.h, строка 68 · prototype

```
void UE::Insights::FTraceInsightsModule::StartAnalysisForLastLiveSession(float InRetryTime=1.0f)
```

[Разбор связанной реализации](symbols-0981.md#sym-980931)

<a id="sym-980960"></a>

## UE::Insights::FTraceInsightsModule::StartAnalysisForTraceFile

Source/Developer/TraceInsights/Private/Insights/TraceInsightsModule.h, строка 69 · prototype

```
void UE::Insights::FTraceInsightsModule::StartAnalysisForTraceFile(const TCHAR * InTraceFile)
```

[Разбор связанной реализации](symbols-0981.md#sym-980932)

<a id="sym-980961"></a>

## UE::Insights::FTraceInsightsModule::StartAnalysisWithDirectTrace

Source/Developer/TraceInsights/Private/Insights/TraceInsightsModule.h, строка 70 · prototype

```
uint16 UE::Insights::FTraceInsightsModule::StartAnalysisWithDirectTrace(const TCHAR * InStreamName=nullptr,uint16 InPort=0)
```

[Разбор связанной реализации](symbols-0981.md#sym-980933)

<a id="sym-980962"></a>

## UE::Insights::FTraceInsightsModule::StartAnalysisWithSecureTrace

Source/Developer/TraceInsights/Private/Insights/TraceInsightsModule.h, строка 71 · prototype

```
void UE::Insights::FTraceInsightsModule::StartAnalysisWithSecureTrace(FStringView Host,uint16 Port,TConstArrayView<uint8> AuthorizationToken,FStringView CertificateFile=FStringView (),TConstArrayView<uint8> CertificateAuthority=TConstArrayView<uint8> (),FAnsiStringView Identity=FAnsiStringView ())
```

[Разбор связанной реализации](symbols-0981.md#sym-980934)

<a id="sym-980963"></a>

## UE::Insights::FTraceInsightsModule::StartAnalysisWithStream

Source/Developer/TraceInsights/Private/Insights/TraceInsightsModule.h, строка 72 · prototype

```
void UE::Insights::FTraceInsightsModule::StartAnalysisWithStream(TUniquePtr<UE::Trace::IInDataStream> && InStream,const TCHAR * InStreamName=nullptr)
```

[Разбор связанной реализации](symbols-0981.md#sym-980935)

<a id="sym-980964"></a>

## UE::Insights::FTraceInsightsModule::ShutdownUserInterface

Source/Developer/TraceInsights/Private/Insights/TraceInsightsModule.h, строка 74 · prototype

```
void UE::Insights::FTraceInsightsModule::ShutdownUserInterface()
```

[Разбор связанной реализации](symbols-0981.md#sym-980920)

<a id="sym-980965"></a>

## UE::Insights::FTraceInsightsModule::RegisterComponent

Source/Developer/TraceInsights/Private/Insights/TraceInsightsModule.h, строка 76 · prototype

```
void UE::Insights::FTraceInsightsModule::RegisterComponent(TSharedPtr<IInsightsComponent> Component)
```

[Разбор связанной реализации](symbols-0981.md#sym-980908)

<a id="sym-980966"></a>

## UE::Insights::FTraceInsightsModule::UnregisterComponent

Source/Developer/TraceInsights/Private/Insights/TraceInsightsModule.h, строка 77 · prototype

```
void UE::Insights::FTraceInsightsModule::UnregisterComponent(TSharedPtr<IInsightsComponent> Component)
```

[Разбор связанной реализации](symbols-0981.md#sym-980909)

<a id="sym-980967"></a>

## UE::Insights::FTraceInsightsModule::RegisterMajorTabConfig

Source/Developer/TraceInsights/Private/Insights/TraceInsightsModule.h, строка 79 · prototype

```
void UE::Insights::FTraceInsightsModule::RegisterMajorTabConfig(const FName & InMajorTabId,const FInsightsMajorTabConfig & InConfig)
```

[Разбор связанной реализации](symbols-0981.md#sym-980921)

<a id="sym-980968"></a>

## UE::Insights::FTraceInsightsModule::UnregisterMajorTabConfig

Source/Developer/TraceInsights/Private/Insights/TraceInsightsModule.h, строка 80 · prototype

```
void UE::Insights::FTraceInsightsModule::UnregisterMajorTabConfig(const FName & InMajorTabId)
```

[Разбор связанной реализации](symbols-0981.md#sym-980922)

<a id="sym-980969"></a>

## UE::Insights::FTraceInsightsModule::OnMajorTabCreated

Source/Developer/TraceInsights/Private/Insights/TraceInsightsModule.h, строка 81 · function

```
FOnInsightsMajorTabCreated & UE::Insights::FTraceInsightsModule::OnMajorTabCreated()
```

Границы Ctags · строки 81–81

```
81 Возвращает OnInsightsMajorTabCreatedDelegate
```

<a id="sym-980970"></a>

## UE::Insights::FTraceInsightsModule::OnRegisterMajorTabExtension

Source/Developer/TraceInsights/Private/Insights/TraceInsightsModule.h, строка 82 · prototype

```
FOnRegisterMajorTabExtensions & UE::Insights::FTraceInsightsModule::OnRegisterMajorTabExtension(const FName & InMajorTabId)
```

[Разбор связанной реализации](symbols-0981.md#sym-980923)

<a id="sym-980971"></a>

## UE::Insights::FTraceInsightsModule::FindMajorTabConfig

Source/Developer/TraceInsights/Private/Insights/TraceInsightsModule.h, строка 84 · prototype

```
const FInsightsMajorTabConfig & UE::Insights::FTraceInsightsModule::FindMajorTabConfig(const FName & InMajorTabId) const
```

[Разбор связанной реализации](symbols-0981.md#sym-980924)

<a id="sym-980972"></a>

## UE::Insights::FTraceInsightsModule::FindMajorTabLayoutExtension

Source/Developer/TraceInsights/Private/Insights/TraceInsightsModule.h, строка 86 · prototype

```
FOnRegisterMajorTabExtensions * UE::Insights::FTraceInsightsModule::FindMajorTabLayoutExtension(const FName & InMajorTabId)
```

[Разбор связанной реализации](symbols-0981.md#sym-980925)

<a id="sym-980973"></a>

## UE::Insights::FTraceInsightsModule::GetUnrealInsightsLayoutIni

Source/Developer/TraceInsights/Private/Insights/TraceInsightsModule.h, строка 89 · prototype

```
const FString & UE::Insights::FTraceInsightsModule::GetUnrealInsightsLayoutIni()
```

[Разбор связанной реализации](symbols-0981.md#sym-980926)

Комментарий исходника

```
Retrieve ini path for saving persistent layout data.
```

<a id="sym-980974"></a>

## UE::Insights::FTraceInsightsModule::SetUnrealInsightsLayoutIni

Source/Developer/TraceInsights/Private/Insights/TraceInsightsModule.h, строка 92 · prototype

```
void UE::Insights::FTraceInsightsModule::SetUnrealInsightsLayoutIni(const FString & InIniPath)
```

[Разбор связанной реализации](symbols-0981.md#sym-980927)

Комментарий исходника

```
Set the ini path for saving persistent layout data.
```

<a id="sym-980975"></a>

## UE::Insights::FTraceInsightsModule::InitializeTesting

Source/Developer/TraceInsights/Private/Insights/TraceInsightsModule.h, строка 94 · prototype

```
void UE::Insights::FTraceInsightsModule::InitializeTesting(bool InInitAutomationModules,bool InAutoQuit)
```

[Разбор связанной реализации](symbols-0981.md#sym-980937)

<a id="sym-980976"></a>

## UE::Insights::FTraceInsightsModule::ScheduleCommand

Source/Developer/TraceInsights/Private/Insights/TraceInsightsModule.h, строка 95 · prototype

```
void UE::Insights::FTraceInsightsModule::ScheduleCommand(const FString & InCmd)
```

[Разбор связанной реализации](symbols-0981.md#sym-980938)

<a id="sym-980977"></a>

## UE::Insights::FTraceInsightsModule::Exec

Source/Developer/TraceInsights/Private/Insights/TraceInsightsModule.h, строка 96 · prototype

```
bool UE::Insights::FTraceInsightsModule::Exec(const TCHAR * Cmd,FOutputDevice & Ar)
```

[Разбор связанной реализации](symbols-0981.md#sym-980939)

<a id="sym-980978"></a>

## UE::Insights::FTraceInsightsModule::SetAssetInfoProvider

Source/Developer/TraceInsights/Private/Insights/TraceInsightsModule.h, строка 98 · prototype

```
void UE::Insights::FTraceInsightsModule::SetAssetInfoProvider(TSharedPtr<UE::Insights::ObjectProfiler::IAssetInfoProvider> InProvider)
```

[Разбор связанной реализации](symbols-0981.md#sym-980942)

<a id="sym-980979"></a>

## UE::Insights::FTraceInsightsModule::GetAssetInfoProvider

Source/Developer/TraceInsights/Private/Insights/TraceInsightsModule.h, строка 99 · prototype

```
TSharedPtr<UE::Insights::ObjectProfiler::IAssetInfoProvider> UE::Insights::FTraceInsightsModule::GetAssetInfoProvider() const
```

[Разбор связанной реализации](symbols-0981.md#sym-980943)

<a id="sym-980980"></a>

## UE::Insights::FTraceInsightsModule::OpenMemoryAllocationsView

Source/Developer/TraceInsights/Private/Insights/TraceInsightsModule.h, строка 101 · prototype

```
void UE::Insights::FTraceInsightsModule::OpenMemoryAllocationsView(double InTimeA,const FText & InTabDisplayName,const TSet<FString> & InPackageFilter)
```

[Разбор связанной реализации](symbols-0981.md#sym-980944)

<a id="sym-980981"></a>

## UE::Insights::FTraceInsightsModule::GetUserAnnotationsExtender

Source/Developer/TraceInsights/Private/Insights/TraceInsightsModule.h, строка 104 · function

```
UE::Insights::TimingProfiler::FUserAnnotationsTimingViewExtender & UE::Insights::FTraceInsightsModule::GetUserAnnotationsExtender()
```

Границы Ctags · строки 104–104

```
104 Возвращает UserAnnotationsExtender
```

<a id="sym-980982"></a>

## UE::Insights::FTraceInsightsModule::RegisterTabSpawners

Source/Developer/TraceInsights/Private/Insights/TraceInsightsModule.h, строка 107 · prototype

```
void UE::Insights::FTraceInsightsModule::RegisterTabSpawners()
```

[Разбор связанной реализации](symbols-0981.md#sym-980915)

<a id="sym-980983"></a>

## UE::Insights::FTraceInsightsModule::UnregisterTabSpawners

Source/Developer/TraceInsights/Private/Insights/TraceInsightsModule.h, строка 108 · prototype

```
void UE::Insights::FTraceInsightsModule::UnregisterTabSpawners()
```

[Разбор связанной реализации](symbols-0981.md#sym-980916)

<a id="sym-980984"></a>

## UE::Insights::FTraceInsightsModule::AddAreaForSessionViewer

Source/Developer/TraceInsights/Private/Insights/TraceInsightsModule.h, строка 110 · prototype

```
void UE::Insights::FTraceInsightsModule::AddAreaForSessionViewer(TSharedRef<FTabManager::FLayout> Layout)
```

[Разбор связанной реализации](symbols-0981.md#sym-980918)

<a id="sym-980985"></a>

## UE::Insights::FTraceInsightsModule::AddAreaForWidgetReflector

Source/Developer/TraceInsights/Private/Insights/TraceInsightsModule.h, строка 111 · prototype

```
void UE::Insights::FTraceInsightsModule::AddAreaForWidgetReflector(TSharedRef<FTabManager::FLayout> Layout,bool bAllowDebugTools)
```

[Разбор связанной реализации](symbols-0981.md#sym-980919)

<a id="sym-980986"></a>

## UE::Insights::FTraceInsightsModule::SpawnSessionInfoTab

Source/Developer/TraceInsights/Private/Insights/TraceInsightsModule.h, строка 114 · prototype

```
TSharedRef<SDockTab> UE::Insights::FTraceInsightsModule::SpawnSessionInfoTab(const FSpawnTabArgs & Args)
```

Комментарий исходника

```
Session Info
```

<a id="sym-980987"></a>

## UE::Insights::FTraceInsightsModule::OnWindowClosedEvent

Source/Developer/TraceInsights/Private/Insights/TraceInsightsModule.h, строка 116 · prototype

```
void UE::Insights::FTraceInsightsModule::OnWindowClosedEvent(const TSharedRef<SWindow> &)
```

[Разбор связанной реализации](symbols-0981.md#sym-980936)

<a id="sym-980988"></a>

## UE::Insights::FTraceInsightsModule::UpdateAppTitle

Source/Developer/TraceInsights/Private/Insights/TraceInsightsModule.h, строка 118 · prototype

```
void UE::Insights::FTraceInsightsModule::UpdateAppTitle()
```

[Разбор связанной реализации](symbols-0981.md#sym-980940)

<a id="sym-980989"></a>

## UE::Insights::FTraceInsightsModule::HandleCodeAccessorOpenFileFailed

Source/Developer/TraceInsights/Private/Insights/TraceInsightsModule.h, строка 120 · prototype

```
void UE::Insights::FTraceInsightsModule::HandleCodeAccessorOpenFileFailed(const FString & Filename)
```

[Разбор связанной реализации](symbols-0981.md#sym-980941)

<a id="sym-980990"></a>

## FAxisViewportDouble::SetSize

Source/Developer/TraceInsights/Private/Insights/ViewModels/AxisViewportDouble.cpp, строка 9 · function

```
bool FAxisViewportDouble::SetSize(const float InSize)
```

AST · строки 9–18

```
11 Если (!FMath::IsNearlyEqual(Size, InSize, SLATE_UNITS_TOLERANCE))
13   Записывает в Size значение InSize
14   Вызывает OnSizeChanged()
15   Возвращает true
17 Возвращает false
```

<a id="sym-980991"></a>

## FAxisViewportDouble::SetScale

Source/Developer/TraceInsights/Private/Insights/ViewModels/AxisViewportDouble.cpp, строка 22 · function

```
bool FAxisViewportDouble::SetScale(const double NewScale)
```

AST · строки 22–32

```
24 Объявляет — const double LocalNewScale = FMath::Clamp(NewScale, MinScale, MaxScale);
25 Если (LocalNewScale != Scale)
27   Записывает в Scale значение LocalNewScale
28   Вызывает OnScaleChanged()
29   Возвращает true
31 Возвращает false
```

<a id="sym-980992"></a>

## FAxisViewportDouble::ZoomWithFixedOffset

Source/Developer/TraceInsights/Private/Insights/ViewModels/AxisViewportDouble.cpp, строка 36 · function

```
bool FAxisViewportDouble::ZoomWithFixedOffset(const double NewScale,const float Offset)
```

AST · строки 36–52

```
38 Объявляет — const double LocalNewScale = FMath::Clamp(NewScale, MinScale, MaxScale);
39 Если (LocalNewScale != Scale)
44   Записывает в Position значение (Position + Offset) * static_cast<float>(LocalNewScale / Scale) - Offset
45   Записывает в Scale значение LocalNewScale
47   Вызывает OnPositionChanged()
48   Вызывает OnScaleChanged()
49   Возвращает true
51 Возвращает false
```

<a id="sym-980993"></a>

## FAxisViewportDouble::RelativeZoomWithFixedOffset

Source/Developer/TraceInsights/Private/Insights/ViewModels/AxisViewportDouble.cpp, строка 56 · function

```
bool FAxisViewportDouble::RelativeZoomWithFixedOffset(const float Delta,const float Offset)
```

AST · строки 56–72

```
58 Объявляет — constexpr double ZoomStep = 0.25;
60 Объявляет — double NewScale;
62 Если (Delta > 0)
64   Записывает в NewScale значение Scale * FMath::Pow(1.0 + ZoomStep, static_cast<double>(Delta))
66 Иначе
68   Записывает в NewScale значение Scale * FMath::Pow(1.0 / (1.0 + ZoomStep), static_cast<double>(-Delta))
71 Возвращает ZoomWithFixedOffset(NewScale, Offset)
```

<a id="sym-980994"></a>

## FAxisViewportDouble::UpdatePosWithinLimits

Source/Developer/TraceInsights/Private/Insights/ViewModels/AxisViewportDouble.cpp, строка 76 · function

```
bool FAxisViewportDouble::UpdatePosWithinLimits()
```

AST · строки 76–81

```
78 Объявляет — float MinPos, MaxPos;
79 Вызывает GetScrollLimits(MinPos, MaxPos)
80 Возвращает EnforceScrollLimits(MinPos, MaxPos, 0.5)
```

<a id="sym-980995"></a>

## FAxisViewportDouble::GetScrollLimits

Source/Developer/TraceInsights/Private/Insights/ViewModels/AxisViewportDouble.cpp, строка 85 · function

```
void FAxisViewportDouble::GetScrollLimits(float & OutMinPos,float & OutMaxPos)
```

AST · строки 85–98

```
87 Если (MaxPosition - MinPosition < Size)
89   Записывает в OutMinPos значение MaxPosition - Size
90   Записывает в OutMaxPos значение MinPosition
92 Иначе
94   Объявляет — constexpr float ExtraSizeFactor = 0.15f;
95   Записывает в OutMinPos значение MinPosition - ExtraSizeFactor * Size
96   Записывает в OutMaxPos значение MaxPosition - (1.0f - ExtraSizeFactor) * Size
```

<a id="sym-980996"></a>

## FAxisViewportDouble::EnforceScrollLimits

Source/Developer/TraceInsights/Private/Insights/ViewModels/AxisViewportDouble.cpp, строка 102 · function

```
bool FAxisViewportDouble::EnforceScrollLimits(const float InMinPos,const float InMaxPos,const float InterpolationFactor)
```

AST · строки 102–131

```
104 Объявляет — float Pos = Position;
106 Если (Pos < InMinPos)
108   Записывает в Pos значение InterpolationFactor * Pos + (1.0f - InterpolationFactor) * InMinPos
110   Если (FMath::IsNearlyEqual(Pos, InMinPos, 0.5f))
112     Записывает в Pos значение InMinPos
115 Иначе
115   Если (Pos > InMaxPos)
117     Записывает в Pos значение InterpolationFactor * Pos + (1.0f - InterpolationFactor) * InMaxPos
119     Если (FMath::IsNearlyEqual(Pos, InMaxPos, 0.5f))
121       Записывает в Pos значение InMaxPos
124     Если (Pos < InMinPos)
126       Записывает в Pos значение InMinPos
130 Возвращает ScrollAtPos(Pos)
```

<a id="sym-980997"></a>

## FAxisViewportDouble::OnUserScrolled

Source/Developer/TraceInsights/Private/Insights/ViewModels/AxisViewportDouble.cpp, строка 135 · function

```
void FAxisViewportDouble::OnUserScrolled(TSharedPtr<SScrollBar> ScrollBar,float ScrollOffset)
```

AST · строки 135–145

```
137 Объявляет — const float SX = 1.0f / (MaxPosition - MinPosition);
138 Объявляет — const float ThumbSizeFraction = FMath::Clamp<float>(Size * SX, 0.0f, 1.0f);
139 Объявляет — const float OffsetFraction = FMath::Clamp<float>(ScrollOffset, 0.0f, 1.0f - ThumbSizeFraction);
141 Объявляет — const float Pos = MinPosition + OffsetFraction * (MaxPosition - MinPosition);
142 Вызывает ScrollAtPos(Pos)
144 Вызывает ScrollBar->SetState(OffsetFraction, ThumbSizeFraction)
```

<a id="sym-980998"></a>

## FAxisViewportDouble::UpdateScrollBar

Source/Developer/TraceInsights/Private/Insights/ViewModels/AxisViewportDouble.cpp, строка 149 · function

```
void FAxisViewportDouble::UpdateScrollBar(TSharedPtr<SScrollBar> ScrollBar) const
```

AST · строки 149–157

```
151 Объявляет — const float SX = 1.0f / (MaxPosition - MinPosition);
152 Объявляет — const float ThumbSizeFraction = FMath::Clamp<float>(Size * SX, 0.0f, 1.0f);
153 Объявляет — const float ScrollOffset = (Position - MinPosition) * SX;
154 Объявляет — const float OffsetFraction = FMath::Clamp<float>(ScrollOffset, 0.0f, 1.0f - ThumbSizeFraction);
156 Вызывает ScrollBar->SetState(OffsetFraction, ThumbSizeFraction)
```

<a id="sym-980999"></a>

## FAxisViewportInt32::SetSize

Source/Developer/TraceInsights/Private/Insights/ViewModels/AxisViewportInt32.cpp, строка 9 · function

```
bool FAxisViewportInt32::SetSize(const float InSize)
```

AST · строки 9–18

```
11 Если (!FMath::IsNearlyEqual(Size, InSize, SLATE_UNITS_TOLERANCE))
13   Записывает в Size значение InSize
14   Вызывает OnSizeChanged()
15   Возвращает true
17 Возвращает false
```

<a id="sym-981000"></a>

## FAxisViewportInt32::SetScale

Source/Developer/TraceInsights/Private/Insights/ViewModels/AxisViewportInt32.cpp, строка 22 · function

```
bool FAxisViewportInt32::SetScale(const float InNewScale)
```

AST · строки 22–32

```
24 Объявляет — const float LocalNewScale = FMath::Clamp(InNewScale, MinScale, MaxScale);
25 Если (LocalNewScale != Scale)
27   Записывает в Scale значение LocalNewScale
28   Вызывает OnScaleChanged()
29   Возвращает true
31 Возвращает false
```

