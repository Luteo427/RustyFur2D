# Записи 961001–962000

[По модулям](README.md) · [Предыдущий том](symbols-0961.md) · [Следующий том](symbols-0963.md)

<a id="sym-961001"></a>

## SScreenComparisonRow::GetAddNewButtonTooltip

Source/Developer/ScreenShotComparison/Private/Widgets/SScreenComparisonRow.h, строка 61 · prototype

```
FText SScreenComparisonRow::GetAddNewButtonTooltip() const
```

[Разбор связанной реализации](symbols-0961.md#sym-960976)

<a id="sym-961002"></a>

## SScreenComparisonRow::CanAddNew

Source/Developer/ScreenShotComparison/Private/Widgets/SScreenComparisonRow.h, строка 62 · prototype

```
bool SScreenComparisonRow::CanAddNew() const
```

[Разбор связанной реализации](symbols-0961.md#sym-960980)

<a id="sym-961003"></a>

## SScreenComparisonRow::AddNew

Source/Developer/ScreenShotComparison/Private/Widgets/SScreenComparisonRow.h, строка 63 · prototype

```
FReply SScreenComparisonRow::AddNew()
```

[Разбор связанной реализации](symbols-0961.md#sym-960981)

<a id="sym-961004"></a>

## SScreenComparisonRow::CanAddPlatformSpecificNew

Source/Developer/ScreenShotComparison/Private/Widgets/SScreenComparisonRow.h, строка 65 · prototype

```
bool SScreenComparisonRow::CanAddPlatformSpecificNew() const
```

[Разбор связанной реализации](symbols-0961.md#sym-960982)

<a id="sym-961005"></a>

## SScreenComparisonRow::AddPlatformSpecificNew

Source/Developer/ScreenShotComparison/Private/Widgets/SScreenComparisonRow.h, строка 66 · prototype

```
FReply SScreenComparisonRow::AddPlatformSpecificNew()
```

[Разбор связанной реализации](symbols-0961.md#sym-960983)

<a id="sym-961006"></a>

## SScreenComparisonRow::CanReplace

Source/Developer/ScreenShotComparison/Private/Widgets/SScreenComparisonRow.h, строка 68 · prototype

```
bool SScreenComparisonRow::CanReplace() const
```

[Разбор связанной реализации](symbols-0961.md#sym-960984)

<a id="sym-961007"></a>

## SScreenComparisonRow::Replace

Source/Developer/ScreenShotComparison/Private/Widgets/SScreenComparisonRow.h, строка 69 · prototype

```
FReply SScreenComparisonRow::Replace()
```

[Разбор связанной реализации](symbols-0961.md#sym-960985)

<a id="sym-961008"></a>

## SScreenComparisonRow::CanAddAsAlternative

Source/Developer/ScreenShotComparison/Private/Widgets/SScreenComparisonRow.h, строка 71 · prototype

```
bool SScreenComparisonRow::CanAddAsAlternative() const
```

[Разбор связанной реализации](symbols-0961.md#sym-960986)

<a id="sym-961009"></a>

## SScreenComparisonRow::AddAlternative

Source/Developer/ScreenShotComparison/Private/Widgets/SScreenComparisonRow.h, строка 72 · prototype

```
FReply SScreenComparisonRow::AddAlternative()
```

[Разбор связанной реализации](symbols-0961.md#sym-960987)

<a id="sym-961010"></a>

## SScreenComparisonRow::Remove

Source/Developer/ScreenShotComparison/Private/Widgets/SScreenComparisonRow.h, строка 74 · prototype

```
FReply SScreenComparisonRow::Remove()
```

[Разбор связанной реализации](symbols-0961.md#sym-960988)

<a id="sym-961011"></a>

## SScreenComparisonRow::OnCompareImages

Source/Developer/ScreenShotComparison/Private/Widgets/SScreenComparisonRow.h, строка 76 · prototype

```
FReply SScreenComparisonRow::OnCompareImages(const FGeometry & InGeometry,const FPointerEvent & InEvent)
```

[Разбор связанной реализации](symbols-0961.md#sym-960989)

<a id="sym-961012"></a>

## SScreenComparisonRow::OnCompareNewImage

Source/Developer/ScreenShotComparison/Private/Widgets/SScreenComparisonRow.h, строка 77 · prototype

```
FReply SScreenComparisonRow::OnCompareNewImage(const FGeometry & InGeometry,const FPointerEvent & InEvent)
```

[Разбор связанной реализации](symbols-0961.md#sym-960990)

<a id="sym-961013"></a>

## SScreenComparisonRow::OnImageClicked

Source/Developer/ScreenShotComparison/Private/Widgets/SScreenComparisonRow.h, строка 78 · prototype

```
FReply SScreenComparisonRow::OnImageClicked(const FGeometry & InGeometry,const FPointerEvent & InEvent,TSharedPtr<FSlateDynamicImageBrush> Image)
```

[Разбор связанной реализации](symbols-0961.md#sym-960991)

<a id="sym-961014"></a>

## SScreenShotBrowser::Construct

Source/Developer/ScreenShotComparison/Private/Widgets/SScreenShotBrowser.cpp, строка 29 · function

```
void SScreenShotBrowser::Construct(const FArguments & InArgs,IScreenShotManagerRef InScreenShotManager)
```

AST · строки 29–337

```
31 Записывает в ScreenShotManager значение InScreenShotManager
34 Объявляет — FString ReportPath = FPaths::AutomationReportsDir();
37 Если (!IFileManager::Get().DirectoryExists(*ReportPath))
39   Вызывает IFileManager::Get().MakeDirectory(*ReportPath, true)
42 Записывает в ComparisonRoot значение FPaths::ConvertRelativePathToFull(ReportPath)
43 Записывает в bReportsChanged значение true
45 Записывает в bDisplayingSuccess значение false
46 Записывает в bDisplayingError значение true
47 Записывает в bDisplayingNew значение true
48 Записывает в ReportFilterString значение FString()
50 Вызывает FModuleManager::Get().LoadModuleChecked(FName("ImageWrapper"))
52 Операция — ChildSlot [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .Padding(2.0f) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .Padding(2.f, 0.f) [ SNew(SPositiveActionButton) .Text(LOCTEXT("AddAllNewReports", "Add All New Reports")) .ToolTipText(LOCTEXT("AddAllNewReportsTooltip", "Adds all filtered new screenshots contained in the reports.")) .IsEnabled_Lambda([this]() -> bool { return FilteredComparisonList.Num() > 0 && ISourceControlModule::Get().IsEnabled(); }) .OnClicked_Lambda([this]() { for (int Entry = FilteredComparisonList.Num() - 1; Entry >= 0; --Entry) { TSharedPtr<FScreenComparisonModel> Model = FilteredComparisonList[Entry]; const FImageComparisonResult& Comparison = Model->Report.GetComparisonResult(); if (CanAddNewReportResult(Comparison)) { FilteredComparisonList.RemoveAt(Entry); ComparisonList.Remove(Model); Model->AddNew(); // Avoid thrashing P4 const float SleepBetweenOperations = 0.005f; FPlatformProcess::Sleep(SleepBetweenOperations); } } return FReply::Handled(); }) ] + SHorizontalBox::Slot() .AutoWidth() .Padding(2.f, 0.f) [ SNew(SNegativeActionButton) .ActionButtonStyle(EActionButtonStyle::Warning) .Text(LOCTEXT("ReplaceAllReports", "Replace All Reports")) .ToolTipText(LOCTEXT("ReplaceAllReportsTooltip", "Replaces all filtered screenshots containing a different result in the reports.")) .IsEnabled_Lambda([this]() -> bool { return FilteredComparisonList.Num() > 0 && ISourceControlModule::Get().IsEnabled(); }) .OnClicked_Lambda([this]() { for (int Entry = FilteredComparisonList.Num() - 1; Entry >= 0; --Entry) { TSharedPtr<FScreenComparisonModel> Model = FilteredComparisonList[Entry]; const FImageComparisonResult& Comparison = Model->Report.GetComparisonResult(); if (!CanAddNewReportResult(Comparison)) { FilteredComparisonList.RemoveAt(Entry); ComparisonList.Remove(Model); Model->Replace(); // Avoid thrashing P4 const float SleepBetweenOperations = 0.005f; FPlatformProcess::Sleep(SleepBetweenOperations); } } return FReply::Handled(); }) ] + SHorizontalBox::Slot() .AutoWidth() .Padding(2.f, 0.f) [ SNew(SNegativeActionButton) .Text(LOCTEXT("DeleteAllReports", "Delete All Reports")) .ToolTipText(LOCTEXT("DeleteAllReportsTooltip", "Deletes all the filtered reports. Reports are not removed unless the user resolves them, \nso if you just want to reset the state of the reports, clear them here and then re-run the tests.")) .IsEnabled_Lambda([this]() -> bool { return FilteredComparisonList.Num() > 0; }) .OnClicked_Lambda([this]() { while (FilteredComparisonList.Num() > 0) { TSharedPtr<FScreenComparisonModel> Model = FilteredComparisonList.Pop(); Model->Complete(true); } return FReply::Handled(); }) ] + SHorizontalBox::Slot() .AutoWidth() .Padding(2.0f, 0.0f) [ SNew(SDirectoryPicker) .Directory(ComparisonRoot) .OnDirectoryChanged(this, &SScreenShotBrowser::OnDirectoryChanged) ] ] + SVerticalBox::Slot() .AutoHeight() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .FillWidth(1.0f) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .FillWidth(1.0f) .HAlign(HAlign_Fill) .Padding(10.0f, 0.0f) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .FillWidth(1.0f) .Padding(2.0f, 0.0f) .HAlign(HAlign_Fill) [ SNew(SSearchBox) .HintText(LOCTEXT("ScreenshotFilterHint", "Search")) .ToolTipText(LOCTEXT("Search Tests", "Search Tests")) .OnTextChanged(this, &SScreenShotBrowser::OnReportFilterTextChanged) ] +SHorizontalBox::Slot() .AutoWidth() .Padding(2.0f, 0.0f) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() [ SNew(SCheckBox) .HAlign(HAlign_Center) .IsChecked(bDisplayingSuccess ? ECheckBoxState::Checked : ECheckBoxState::Unchecked) .OnCheckStateChanged(this, &SScreenShotBrowser::DisplaySuccess_OnCheckStateChanged) ] + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(STextBlock) .AutoWrapText(true) .Text(LOCTEXT("DisplaySuccess", "Show Passed")) ] ] + SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Right) .Padding(2.0f, 0.0f) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() [ SNew(SCheckBox) .HAlign(HAlign_Center) .IsChecked( bDisplayingError ? ECheckBoxState::Checked : ECheckBoxState::Unchecked) .OnCheckStateChanged(this, &SScreenShotBrowser::DisplayError_OnCheckStateChanged) ] + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(STextBlock) .AutoWrapText(true) .Text(LOCTEXT("DisplayErrors", "Show Fails")) ] ] + SHorizontalBox::Slot() .AutoWidth() .Padding(2.0f, 0.0f) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() [ SNew(SCheckBox) .HAlign(HAlign_Center) .IsChecked(bDisplayingNew ? ECheckBoxState::Checked : ECheckBoxState::Unchecked) .OnCheckStateChanged(this, &SScreenShotBrowser::DisplayNew_OnCheckStateChanged) ] + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(STextBlock) .AutoWrapText(true) .Text(LOCTEXT("DisplayNew", "Show New")) ] ] // Empty horizontal slot that works as a spacer + SHorizontalBox::Slot() .FillWidth(1.0f) .Padding(2.0f, 0.0f) .HAlign(HAlign_Fill) ] ] ] + SVerticalBox::Slot() .FillHeight( 1.0f ) [ SAssignNew(ComparisonView, SListView< TSharedPtr<FScreenComparisonModel> >) .ListItemsSource(&FilteredComparisonList) .OnGenerateRow(this, &SScreenShotBrowser::OnGenerateWidgetForScreenResults) .Visibility(this, &SScreenShotBrowser::GetReportsVisibility) .SelectionMode(ESelectionMode::None) .HeaderRow ( SNew(SHeaderRow) + SHeaderRow::Column("Name") .DefaultLabel(LOCTEXT("ColumnHeader_Name", "Name")) .FillWidth(1.0f) .VAlignCell(VAlign_Center) + SHeaderRow::Column("Date") .DefaultLabel(LOCTEXT("ColumnHeader_Date", "Date")) .FixedWidth(120) .VAlignHeader(VAlign_Center) .HAlignHeader(HAlign_Center) .HAlignCell(HAlign_Center) .VAlignCell(VAlign_Center) + SHeaderRow::Column("Platform") .DefaultLabel(LOCTEXT("ColumnHeader_Platform", "Platform")) .FixedWidth(120) .VAlignHeader(VAlign_Center) .HAlignHeader(HAlign_Center) .HAlignCell(HAlign_Center) .VAlignCell(VAlign_Center) + SHeaderRow::Column("Delta") .DefaultLabel(LOCTEXT("ColumnHeader_Delta", "Local | Global Delta")) .FixedWidth(120) .VAlignHeader(VAlign_Center) .HAlignHeader(HAlign_Center) .HAlignCell(HAlign_Center) .VAlignCell(VAlign_Center) + SHeaderRow::Column("Preview") .DefaultLabel(LOCTEXT("ColumnHeader_Preview", "Preview")) .FixedWidth(500) .HAlignHeader(HAlign_Left) .HAlignCell(HAlign_Center) .VAlignCell(VAlign_Center) ) ] + SVerticalBox::Slot() .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ SNew(SThrobber) .Visibility(this, &SScreenShotBrowser::GetReportsUpdatingThrobberVisibility) ] ]
336 Вызывает RefreshDirectoryWatcher()
```

<a id="sym-961015"></a>

## SScreenShotBrowser::Construct::__anonc39087b80102

Source/Developer/ScreenShotComparison/Private/Widgets/SScreenShotBrowser.cpp, строка 69 · function

```
bool SScreenShotBrowser::Construct::__anonc39087b80102()
```

Лямбда AST · строки 69–71

```
68 Захват лямбды — [this]
70 Возвращает FilteredComparisonList.Num() > 0 && ISourceControlModule::Get().IsEnabled()
```

<a id="sym-961016"></a>

## SScreenShotBrowser::Construct::__anonc39087b80202

Source/Developer/ScreenShotComparison/Private/Widgets/SScreenShotBrowser.cpp, строка 73 · function

```
SScreenShotBrowser::Construct::__anonc39087b80202()
```

Лямбда AST · строки 73–92

```
72 Захват лямбды — [this]
74 Цикл — for (int Entry = FilteredComparisonList.Num() - 1; Entry >= 0; --Entry)
76   Объявляет — TSharedPtr<FScreenComparisonModel> Model = FilteredComparisonList[Entry];
77   Объявляет — const FImageComparisonResult& Comparison = Model->Report.GetComparisonResult();
79   Если (CanAddNewReportResult(Comparison))
81     Вызывает FilteredComparisonList.RemoveAt(Entry)
82     Вызывает ComparisonList.Remove(Model)
83     Вызывает Model->AddNew()
86     Объявляет — const float SleepBetweenOperations = 0.005f;
87     Вызывает FPlatformProcess::Sleep(SleepBetweenOperations)
91 Возвращает FReply::Handled()
```

<a id="sym-961017"></a>

## SScreenShotBrowser::Construct::__anonc39087b80302

Source/Developer/ScreenShotComparison/Private/Widgets/SScreenShotBrowser.cpp, строка 104 · function

```
bool SScreenShotBrowser::Construct::__anonc39087b80302()
```

Лямбда AST · строки 104–106

```
103 Захват лямбды — [this]
105 Возвращает FilteredComparisonList.Num() > 0 && ISourceControlModule::Get().IsEnabled()
```

<a id="sym-961018"></a>

## SScreenShotBrowser::Construct::__anonc39087b80402

Source/Developer/ScreenShotComparison/Private/Widgets/SScreenShotBrowser.cpp, строка 108 · function

```
SScreenShotBrowser::Construct::__anonc39087b80402()
```

Лямбда AST · строки 108–127

```
107 Захват лямбды — [this]
109 Цикл — for (int Entry = FilteredComparisonList.Num() - 1; Entry >= 0; --Entry)
111   Объявляет — TSharedPtr<FScreenComparisonModel> Model = FilteredComparisonList[Entry];
112   Объявляет — const FImageComparisonResult& Comparison = Model->Report.GetComparisonResult();
114   Если (!CanAddNewReportResult(Comparison))
116     Вызывает FilteredComparisonList.RemoveAt(Entry)
117     Вызывает ComparisonList.Remove(Model)
118     Вызывает Model->Replace()
121     Объявляет — const float SleepBetweenOperations = 0.005f;
122     Вызывает FPlatformProcess::Sleep(SleepBetweenOperations)
126 Возвращает FReply::Handled()
```

<a id="sym-961019"></a>

## SScreenShotBrowser::Construct::__anonc39087b80502

Source/Developer/ScreenShotComparison/Private/Widgets/SScreenShotBrowser.cpp, строка 138 · function

```
bool SScreenShotBrowser::Construct::__anonc39087b80502()
```

Лямбда AST · строки 138–140

```
137 Захват лямбды — [this]
139 Возвращает FilteredComparisonList.Num() > 0
```

<a id="sym-961020"></a>

## SScreenShotBrowser::Construct::__anonc39087b80602

Source/Developer/ScreenShotComparison/Private/Widgets/SScreenShotBrowser.cpp, строка 142 · function

```
SScreenShotBrowser::Construct::__anonc39087b80602()
```

Лямбда AST · строки 142–150

```
141 Захват лямбды — [this]
143 Цикл с условием — while (FilteredComparisonList.Num() > 0)
145   Объявляет — TSharedPtr<FScreenComparisonModel> Model = FilteredComparisonList.Pop();
146   Вызывает Model->Complete(true)
149 Возвращает FReply::Handled()
```

<a id="sym-961021"></a>

## SScreenShotBrowser::~SScreenShotBrowser

Source/Developer/ScreenShotComparison/Private/Widgets/SScreenShotBrowser.cpp, строка 339 · function

```
SScreenShotBrowser::~SScreenShotBrowser()
```

AST · строки 339–351

```
342 Если (FModuleManager::Get().IsModuleLoaded(TEXT("DirectoryWatcher")))
344   Объявляет — FDirectoryWatcherModule& DirectoryWatcherModule = FModuleManager::LoadModuleChecked<FDirectoryWatcherModule>(TEXT("DirectoryWatcher"));
346   Если (DirectoryWatchingHandle.IsValid())
348     Вызывает DirectoryWatcherModule.Get()->UnregisterDirectoryChangedCallback_Handle(ComparisonRoot, DirectoryWatchingHandle)
```

<a id="sym-961022"></a>

## SScreenShotBrowser::Tick

Source/Developer/ScreenShotComparison/Private/Widgets/SScreenShotBrowser.cpp, строка 353 · function

```
void SScreenShotBrowser::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 353–362

```
355 Если ( bReportsChanged )
357   Вызывает RequestRebuildTree()
360 Вызывает ContinueRebuildTreeIfReady()
361 Вызывает FinishRebuildTreeIfReady()
```

<a id="sym-961023"></a>

## SScreenShotBrowser::OnDirectoryChanged

Source/Developer/ScreenShotComparison/Private/Widgets/SScreenShotBrowser.cpp, строка 364 · function

```
void SScreenShotBrowser::OnDirectoryChanged(const FString & Directory)
```

AST · строки 364–371

```
366 Записывает в ComparisonRoot значение Directory
368 Вызывает RefreshDirectoryWatcher()
370 Записывает в bReportsChanged значение true
```

<a id="sym-961024"></a>

## SScreenShotBrowser::RefreshDirectoryWatcher

Source/Developer/ScreenShotComparison/Private/Widgets/SScreenShotBrowser.cpp, строка 373 · function

```
void SScreenShotBrowser::RefreshDirectoryWatcher()
```

AST · строки 373–383

```
375 Объявляет — FDirectoryWatcherModule& DirectoryWatcherModule = FModuleManager::LoadModuleChecked<FDirectoryWatcherModule>(TEXT("DirectoryWatcher"));
377 Если ( DirectoryWatchingHandle.IsValid() )
379   Вызывает DirectoryWatcherModule.Get()->UnregisterDirectoryChangedCallback_Handle(ComparisonRoot, DirectoryWatchingHandle)
382 Вызывает DirectoryWatcherModule.Get()->RegisterDirectoryChangedCallback_Handle(ComparisonRoot, IDirectoryWatcher::FDirectoryChanged::CreateRaw(this, &SScreenShotBrowser::OnReportsChanged), DirectoryWatchingHandle, IDirectoryWatcher::WatchOptions::IncludeDirectoryChanges)
```

<a id="sym-961025"></a>

## SScreenShotBrowser::OnReportsChanged

Source/Developer/ScreenShotComparison/Private/Widgets/SScreenShotBrowser.cpp, строка 385 · function

```
void SScreenShotBrowser::OnReportsChanged(const TArray<struct FFileChangeData> &)
```

Выполняет присваивание bReportsChanged из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 385–388

```
387 Записывает в bReportsChanged значение true
```

<a id="sym-961026"></a>

## SScreenShotBrowser::OnGenerateWidgetForScreenResults

Source/Developer/ScreenShotComparison/Private/Widgets/SScreenShotBrowser.cpp, строка 390 · function

```
TSharedRef<ITableRow> SScreenShotBrowser::OnGenerateWidgetForScreenResults(TSharedPtr<FScreenComparisonModel> InItem,const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 390–400

```
392 Вызывает check(InItem.IsValid())
394 Объявляет — TSharedRef<SScreenComparisonRow> ResultWidget = SNew(SScreenComparisonRow, OwnerTable) .ScreenshotManager(ScreenShotManager) .ComparisonDirectory(ComparisonRoot) .ComparisonResult(InItem);
399 Возвращает ResultWidget
```

<a id="sym-961027"></a>

## SScreenShotBrowser::DisplaySuccess_OnCheckStateChanged

Source/Developer/ScreenShotComparison/Private/Widgets/SScreenShotBrowser.cpp, строка 402 · function

```
void SScreenShotBrowser::DisplaySuccess_OnCheckStateChanged(ECheckBoxState NewRadioState)
```

AST · строки 402–406

```
404 Записывает в bDisplayingSuccess значение (NewRadioState == ECheckBoxState::Checked)
405 Вызывает ApplyReportFilterToWidgets()
```

<a id="sym-961028"></a>

## SScreenShotBrowser::DisplayError_OnCheckStateChanged

Source/Developer/ScreenShotComparison/Private/Widgets/SScreenShotBrowser.cpp, строка 408 · function

```
void SScreenShotBrowser::DisplayError_OnCheckStateChanged(ECheckBoxState NewRadioState)
```

AST · строки 408–412

```
410 Записывает в bDisplayingError значение (NewRadioState == ECheckBoxState::Checked)
411 Вызывает ApplyReportFilterToWidgets()
```

<a id="sym-961029"></a>

## SScreenShotBrowser::DisplayNew_OnCheckStateChanged

Source/Developer/ScreenShotComparison/Private/Widgets/SScreenShotBrowser.cpp, строка 414 · function

```
void SScreenShotBrowser::DisplayNew_OnCheckStateChanged(ECheckBoxState NewRadioState)
```

AST · строки 414–418

```
416 Записывает в bDisplayingNew значение (NewRadioState == ECheckBoxState::Checked)
417 Вызывает ApplyReportFilterToWidgets()
```

<a id="sym-961030"></a>

## SScreenShotBrowser::OnReportFilterTextChanged

Source/Developer/ScreenShotComparison/Private/Widgets/SScreenShotBrowser.cpp, строка 420 · function

```
void SScreenShotBrowser::OnReportFilterTextChanged(const FText & InText)
```

AST · строки 420–424

```
422 Записывает в ReportFilterString значение InText.ToString()
423 Вызывает ApplyReportFilterToWidgets()
```

<a id="sym-961031"></a>

## SScreenShotBrowser::MatchesReportFilterCriteria

Source/Developer/ScreenShotComparison/Private/Widgets/SScreenShotBrowser.cpp, строка 426 · function

```
bool SScreenShotBrowser::MatchesReportFilterCriteria(const FString & ComparisonName,const FImageComparisonResult & ComparisonResult) const
```

AST · строки 426–451

```
428 Если (!ReportFilterString.IsEmpty() && !ComparisonName.Contains(ReportFilterString, ESearchCase::IgnoreCase))
430   Возвращает false
433 Объявляет — bool bIsNew = ComparisonResult.IsNew();
434 Объявляет — bool bIsFail = !bIsNew && !ComparisonResult.AreSimilar();
435 Объявляет — bool bIsPass = !bIsNew && !bIsFail;
437 Если (bIsPass && !bDisplayingSuccess)
439   Возвращает false
441 Если (bIsNew && !bDisplayingNew)
443   Возвращает false
445 Если (bIsFail && !bDisplayingError)
447   Возвращает false
450 Возвращает true
```

<a id="sym-961032"></a>

## SScreenShotBrowser::ApplyReportFilterToWidgets

Source/Developer/ScreenShotComparison/Private/Widgets/SScreenShotBrowser.cpp, строка 453 · function

```
void SScreenShotBrowser::ApplyReportFilterToWidgets()
```

AST · строки 453–464

```
455 Вызывает FilteredComparisonList.Reset()
456 Перебор — for (auto& Item : ComparisonList)
458   Если (Item.IsValid() && MatchesReportFilterCriteria(Item->GetName(), Item->Report.GetComparisonResult()))
460     Вызывает FilteredComparisonList.Add(Item)
463 Вызывает ComparisonView->RequestListRefresh()
```

<a id="sym-961033"></a>

## SScreenShotBrowser::RequestRebuildTree

Source/Developer/ScreenShotComparison/Private/Widgets/SScreenShotBrowser.cpp, строка 466 · function

```
void SScreenShotBrowser::RequestRebuildTree()
```

AST · строки 466–477

```
468 Записывает в bReportsChanged значение false
470 Вызывает PendingOpenComparisonReportsResult.Reset()
471 Вызывает PendingScreenComparisonModelsLoadResult.Reset()
472 Вызывает ComparisonList.Empty()
473 Вызывает FilteredComparisonList.Reset()
474 Вызывает CurrentReports.Reset()
476 Записывает в PendingOpenComparisonReportsResult значение ScreenShotManager->OpenComparisonReportsAsync(ComparisonRoot)
```

<a id="sym-961034"></a>

## SScreenShotBrowser::ContinueRebuildTreeIfReady

Source/Developer/ScreenShotComparison/Private/Widgets/SScreenShotBrowser.cpp, строка 479 · function

```
void SScreenShotBrowser::ContinueRebuildTreeIfReady()
```

AST · строки 479–539

```
481 Вызывает check(IsInGameThread())
483 Если (PendingOpenComparisonReportsResult.IsValid() && PendingOpenComparisonReportsResult.IsReady())
486   Записывает в CurrentReports значение PendingOpenComparisonReportsResult.Get()
487   Вызывает PendingOpenComparisonReportsResult.Reset()
489   Если ((!CurrentReports.IsValid()) || CurrentReports->IsEmpty())
491     Завершает вызов без значения
494   Вызывает CurrentReports->Sort([](const FComparisonReport& LHS, const FComparisonReport& RHS) { return LHS.GetReportPath().Compare(RHS.GetReportPath()) < 0; })
496   Записывает в PendingScreenComparisonModelsLoadResult значение Async(EAsyncExecution::ThreadPool, [CurrentReportsWPtr = CurrentReports.ToWeakPtr()]() -> TArray<TSharedPtr<FScreenComparisonModel>> { int32 CurrentReportsNum = 0; { TSharedPtr<TArray<FComparisonReport>> CurrentReportsSPtr = CurrentReportsWPtr.Pin(); if (CurrentReportsSPtr.IsValid()) { CurrentReportsNum = CurrentReportsSPtr->Num(); } else { // The current reports list is outdated. Cancel the job. return {}; } } if (CurrentReportsNum <= 0) { return {}; } TArray<TSharedPtr<FScreenComparisonModel>> Result; Result.Reserve(CurrentReportsNum); for (int32 CurrentReportIndex = 0; CurrentReportIndex < CurrentReportsNum; ++CurrentReportIndex) { TSharedPtr<TArray<FComparisonReport>> CurrentReportsSPtr = CurrentReportsWPtr.Pin(); if (CurrentReportsSPtr.IsValid()) { const FComparisonReport& Report = (*CurrentReportsSPtr)[CurrentReportIndex]; Result.Add(MakeShared<FScreenComparisonModel>(Report)); } else { // The current reports list is outdated. Cancel the job. return {}; } } return Result; })
```

<a id="sym-961035"></a>

## SScreenShotBrowser::ContinueRebuildTreeIfReady::__anonc39087b80702

Source/Developer/ScreenShotComparison/Private/Widgets/SScreenShotBrowser.cpp, строка 494 · function

```
SScreenShotBrowser::ContinueRebuildTreeIfReady::__anonc39087b80702(const FComparisonReport& LHS, const FComparisonReport& RHS)
```

Лямбда AST · строки 494–494

```
494 Захват лямбды — []
494 Возвращает LHS.GetReportPath().Compare(RHS.GetReportPath()) < 0
```

<a id="sym-961036"></a>

## SScreenShotBrowser::ContinueRebuildTreeIfReady::__anonc39087b80802

Source/Developer/ScreenShotComparison/Private/Widgets/SScreenShotBrowser.cpp, строка 497 · function

```
TArray<TSharedPtr<FScreenComparisonModel>> SScreenShotBrowser::ContinueRebuildTreeIfReady::__anonc39087b80802()
```

Лямбда AST · строки 497–537

```
496 Захват лямбды — [CurrentReportsWPtr = CurrentReports.ToWeakPtr()]
498 Объявляет — int32 CurrentReportsNum = 0;
500 Объявляет — TSharedPtr<TArray<FComparisonReport>> CurrentReportsSPtr = CurrentReportsWPtr.Pin();
501 Если (CurrentReportsSPtr.IsValid())
503   Записывает в CurrentReportsNum значение CurrentReportsSPtr->Num()
505 Иначе
508   Возвращает {}
513 Если (CurrentReportsNum <= 0)
515   Возвращает {}
518 Объявляет — TArray<TSharedPtr<FScreenComparisonModel>> Result;
519 Вызывает Result.Reserve(CurrentReportsNum)
521 Цикл — for (int32 CurrentReportIndex = 0; CurrentReportIndex < CurrentReportsNum; ++CurrentReportIndex)
523   Объявляет — TSharedPtr<TArray<FComparisonReport>> CurrentReportsSPtr = CurrentReportsWPtr.Pin();
524   Если (CurrentReportsSPtr.IsValid())
526     Объявляет — const FComparisonReport& Report = (*CurrentReportsSPtr)[CurrentReportIndex];
527     Вызывает Result.Add(MakeShared<FScreenComparisonModel>(Report))
529   Иначе
532     Возвращает {}
536 Возвращает Result
```

<a id="sym-961037"></a>

## SScreenShotBrowser::FinishRebuildTreeIfReady

Source/Developer/ScreenShotComparison/Private/Widgets/SScreenShotBrowser.cpp, строка 541 · function

```
void SScreenShotBrowser::FinishRebuildTreeIfReady()
```

AST · строки 541–562

```
543 Вызывает check(IsInGameThread())
545 Если (PendingScreenComparisonModelsLoadResult.IsValid() && PendingScreenComparisonModelsLoadResult.IsReady())
548   Записывает в ComparisonList значение PendingScreenComparisonModelsLoadResult.Get()
549   Вызывает PendingScreenComparisonModelsLoadResult.Reset()
551   Перебор — for (auto& Model : ComparisonList)
553     Вызывает Model->OnComplete.AddLambda([this, Model]() { ComparisonList.Remove(Model); FilteredComparisonList.Remove(Model); ComparisonView->RequestListRefresh(); })
560   Вызывает ApplyReportFilterToWidgets()
```

<a id="sym-961038"></a>

## SScreenShotBrowser::FinishRebuildTreeIfReady::__anonc39087b80902

Source/Developer/ScreenShotComparison/Private/Widgets/SScreenShotBrowser.cpp, строка 553 · function

```
SScreenShotBrowser::FinishRebuildTreeIfReady::__anonc39087b80902()
```

Лямбда AST · строки 553–557

```
553 Захват лямбды — [this, Model]
554 Вызывает ComparisonList.Remove(Model)
555 Вызывает FilteredComparisonList.Remove(Model)
556 Вызывает ComparisonView->RequestListRefresh()
```

<a id="sym-961039"></a>

## SScreenShotBrowser::GetReportsVisibility

Source/Developer/ScreenShotComparison/Private/Widgets/SScreenShotBrowser.cpp, строка 564 · function

```
EVisibility SScreenShotBrowser::GetReportsVisibility() const
```

AST · строки 564–567

```
566 Возвращает (PendingOpenComparisonReportsResult.IsValid() || PendingScreenComparisonModelsLoadResult.IsValid() ? EVisibility::Collapsed : EVisibility::Visible)
```

<a id="sym-961040"></a>

## SScreenShotBrowser::GetReportsUpdatingThrobberVisibility

Source/Developer/ScreenShotComparison/Private/Widgets/SScreenShotBrowser.cpp, строка 569 · function

```
EVisibility SScreenShotBrowser::GetReportsUpdatingThrobberVisibility() const
```

AST · строки 569–572

```
571 Возвращает (GetReportsVisibility() == EVisibility::Visible ? EVisibility::Collapsed : EVisibility::Visible)
```

<a id="sym-961041"></a>

## SScreenShotBrowser::CanAddNewReportResult

Source/Developer/ScreenShotComparison/Private/Widgets/SScreenShotBrowser.cpp, строка 574 · function

```
bool SScreenShotBrowser::CanAddNewReportResult(const FImageComparisonResult & Comparison)
```

Возвращает результат Comparison.IsNew без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 574–577

```
576 Возвращает Comparison.IsNew()
```

<a id="sym-961042"></a>

## SScreenShotBrowser::SLATE_BEGIN_ARGS

Source/Developer/ScreenShotComparison/Private/Widgets/SScreenShotBrowser.h, строка 26 · function

```
SScreenShotBrowser::SLATE_BEGIN_ARGS(SScreenShotBrowser)
```

AST · строки 26–26

```
26 Пустое тело функции.
```

<a id="sym-961043"></a>

## SScreenShotBrowser::Construct

Source/Developer/ScreenShotComparison/Private/Widgets/SScreenShotBrowser.h, строка 37 · prototype

```
void SScreenShotBrowser::Construct(const FArguments & InArgs,IScreenShotManagerRef InScreenShotManager)
```

[Разбор связанной реализации](symbols-0962.md#sym-961014)

Комментарий исходника

```
Construct this widget.

@param InArgs - The declaration data for this widget.
@param InScreenShotManager - The screen shot manager containing the screen shot data.
```

<a id="sym-961044"></a>

## SScreenShotBrowser::~SScreenShotBrowser

Source/Developer/ScreenShotComparison/Private/Widgets/SScreenShotBrowser.h, строка 38 · prototype

```
SScreenShotBrowser::~SScreenShotBrowser()
```

[Разбор связанной реализации](symbols-0962.md#sym-961021)

<a id="sym-961045"></a>

## SScreenShotBrowser::Tick

Source/Developer/ScreenShotComparison/Private/Widgets/SScreenShotBrowser.h, строка 40 · prototype

```
void SScreenShotBrowser::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-0962.md#sym-961022)

<a id="sym-961046"></a>

## SScreenShotBrowser::OnGenerateWidgetForScreenResults

Source/Developer/ScreenShotComparison/Private/Widgets/SScreenShotBrowser.h, строка 44 · prototype

```
TSharedRef<ITableRow> SScreenShotBrowser::OnGenerateWidgetForScreenResults(TSharedPtr<FScreenComparisonModel> InItem,const TSharedRef<STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-0962.md#sym-961026)

<a id="sym-961047"></a>

## SScreenShotBrowser::DisplaySuccess_OnCheckStateChanged

Source/Developer/ScreenShotComparison/Private/Widgets/SScreenShotBrowser.h, строка 46 · prototype

```
void SScreenShotBrowser::DisplaySuccess_OnCheckStateChanged(ECheckBoxState NewRadioState)
```

[Разбор связанной реализации](symbols-0962.md#sym-961027)

<a id="sym-961048"></a>

## SScreenShotBrowser::DisplayError_OnCheckStateChanged

Source/Developer/ScreenShotComparison/Private/Widgets/SScreenShotBrowser.h, строка 47 · prototype

```
void SScreenShotBrowser::DisplayError_OnCheckStateChanged(ECheckBoxState NewRadioState)
```

[Разбор связанной реализации](symbols-0962.md#sym-961028)

<a id="sym-961049"></a>

## SScreenShotBrowser::DisplayNew_OnCheckStateChanged

Source/Developer/ScreenShotComparison/Private/Widgets/SScreenShotBrowser.h, строка 48 · prototype

```
void SScreenShotBrowser::DisplayNew_OnCheckStateChanged(ECheckBoxState NewRadioState)
```

[Разбор связанной реализации](symbols-0962.md#sym-961029)

<a id="sym-961050"></a>

## SScreenShotBrowser::OnReportFilterTextChanged

Source/Developer/ScreenShotComparison/Private/Widgets/SScreenShotBrowser.h, строка 49 · prototype

```
void SScreenShotBrowser::OnReportFilterTextChanged(const FText & InText)
```

[Разбор связанной реализации](symbols-0962.md#sym-961030)

<a id="sym-961051"></a>

## SScreenShotBrowser::OnDirectoryChanged

Source/Developer/ScreenShotComparison/Private/Widgets/SScreenShotBrowser.h, строка 53 · prototype

```
void SScreenShotBrowser::OnDirectoryChanged(const FString & Directory)
```

[Разбор связанной реализации](symbols-0962.md#sym-961023)

<a id="sym-961052"></a>

## SScreenShotBrowser::RefreshDirectoryWatcher

Source/Developer/ScreenShotComparison/Private/Widgets/SScreenShotBrowser.h, строка 55 · prototype

```
void SScreenShotBrowser::RefreshDirectoryWatcher()
```

[Разбор связанной реализации](symbols-0962.md#sym-961024)

<a id="sym-961053"></a>

## SScreenShotBrowser::OnReportsChanged

Source/Developer/ScreenShotComparison/Private/Widgets/SScreenShotBrowser.h, строка 57 · prototype

```
void SScreenShotBrowser::OnReportsChanged(const TArray<struct FFileChangeData> &)
```

[Разбор связанной реализации](symbols-0962.md#sym-961025)

<a id="sym-961054"></a>

## SScreenShotBrowser::RequestRebuildTree

Source/Developer/ScreenShotComparison/Private/Widgets/SScreenShotBrowser.h, строка 62 · prototype

```
void SScreenShotBrowser::RequestRebuildTree()
```

[Разбор связанной реализации](symbols-0962.md#sym-961033)

Комментарий исходника

```
Requests regeneration of the widgets when it is needed.
```

<a id="sym-961055"></a>

## SScreenShotBrowser::ContinueRebuildTreeIfReady

Source/Developer/ScreenShotComparison/Private/Widgets/SScreenShotBrowser.h, строка 67 · prototype

```
void SScreenShotBrowser::ContinueRebuildTreeIfReady()
```

[Разбор связанной реализации](symbols-0962.md#sym-961034)

Комментарий исходника

```
Rebuilds screenshot tree if there are any pending comparison reports that are ready to be displayed.
```

<a id="sym-961056"></a>

## SScreenShotBrowser::FinishRebuildTreeIfReady

Source/Developer/ScreenShotComparison/Private/Widgets/SScreenShotBrowser.h, строка 72 · prototype

```
void SScreenShotBrowser::FinishRebuildTreeIfReady()
```

[Разбор связанной реализации](symbols-0962.md#sym-961037)

Комментарий исходника

```
Finishes rebuilding of screenshot tree if all the report model metadata is loaded.
```

<a id="sym-961057"></a>

## SScreenShotBrowser::GetReportsVisibility

Source/Developer/ScreenShotComparison/Private/Widgets/SScreenShotBrowser.h, строка 77 · prototype

```
EVisibility SScreenShotBrowser::GetReportsVisibility() const
```

[Разбор связанной реализации](symbols-0962.md#sym-961039)

Комментарий исходника

```
Gets reports tree widget visibility.
```

<a id="sym-961058"></a>

## SScreenShotBrowser::GetReportsUpdatingThrobberVisibility

Source/Developer/ScreenShotComparison/Private/Widgets/SScreenShotBrowser.h, строка 82 · prototype

```
EVisibility SScreenShotBrowser::GetReportsUpdatingThrobberVisibility() const
```

[Разбор связанной реализации](symbols-0962.md#sym-961040)

Комментарий исходника

```
Gets throbber visibility (report tree rebuild process is in progress).
```

<a id="sym-961059"></a>

## SScreenShotBrowser::CanAddNewReportResult

Source/Developer/ScreenShotComparison/Private/Widgets/SScreenShotBrowser.h, строка 84 · prototype

```
bool SScreenShotBrowser::CanAddNewReportResult(const FImageComparisonResult & Comparison)
```

[Разбор связанной реализации](symbols-0962.md#sym-961041)

<a id="sym-961060"></a>

## SScreenShotBrowser::MatchesReportFilterCriteria

Source/Developer/ScreenShotComparison/Private/Widgets/SScreenShotBrowser.h, строка 93 · prototype

```
bool SScreenShotBrowser::MatchesReportFilterCriteria(const FString & ComparisonName,const FImageComparisonResult & ComparisonResult) const
```

[Разбор связанной реализации](symbols-0962.md#sym-961031)

Комментарий исходника

```
Checks whether or not the information is valid against the report filtering criteria.

@param ComparisonName - The name of the item to be checked against.
@param ComparisonResult - The ImageComparisonResult used to be checked against the display criteria.
@return true if the passed in information matches the current filtering criteria
```

<a id="sym-961061"></a>

## SScreenShotBrowser::ApplyReportFilterToWidgets

Source/Developer/ScreenShotComparison/Private/Widgets/SScreenShotBrowser.h, строка 98 · prototype

```
void SScreenShotBrowser::ApplyReportFilterToWidgets()
```

[Разбор связанной реализации](symbols-0962.md#sym-961032)

Комментарий исходника

```
Apply the current report filter to the widgets of comparison view.
```

<a id="sym-961062"></a>

## SScreenShotImagePopup::Construct

Source/Developer/ScreenShotComparison/Private/Widgets/SScreenShotImagePopup.cpp, строка 13 · function

```
void SScreenShotImagePopup::Construct(const FArguments & InArgs)
```

AST · строки 13–34

```
16 Записывает в DynamicImageBrush значение InArgs._ImageBrush
19 Операция — ChildSlot [ SNew(SBorder) . BorderImage(FAppStyle::GetBrush("Menu.Background")) . Padding(10) [ SNew(SBox) .WidthOverride(InArgs._ImageSize.X) .HeightOverride(InArgs._ImageSize.Y) [ SNew(SImage) .Image( DynamicImageBrush.Get() ) ] ] ]
```

<a id="sym-961063"></a>

## SScreenShotImagePopup::SLATE_BEGIN_ARGS

Source/Developer/ScreenShotComparison/Private/Widgets/SScreenShotImagePopup.h, строка 21 · function

```
SScreenShotImagePopup::SLATE_BEGIN_ARGS(SScreenShotImagePopup)
```

AST · строки 21–21

```
21 Пустое тело функции.
```

<a id="sym-961064"></a>

## SScreenShotImagePopup::SLATE_ARGUMENT

Source/Developer/ScreenShotComparison/Private/Widgets/SScreenShotImagePopup.h, строка 24 · prototype

```
SScreenShotImagePopup::SLATE_ARGUMENT(TSharedPtr<FSlateDynamicImageBrush>,ImageBrush)
```

[Одноимённые определения макроса](macros.md#macro-1803)

Комментарий исходника

```
The assest name for the screen shot
```

<a id="sym-961065"></a>

## IScreenShotComparisonModule::CreateScreenShotComparison

Source/Developer/ScreenShotComparison/Public/Interfaces/IScreenShotComparisonModule.h, строка 27 · prototype

```
TSharedRef<class SWidget> IScreenShotComparisonModule::CreateScreenShotComparison(const IScreenShotManagerRef & InScreenShotManager)
```

Явное объявление · строки 27–27

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-961066"></a>

## IScreenShotComparisonModule::~IScreenShotComparisonModule

Source/Developer/ScreenShotComparison/Public/Interfaces/IScreenShotComparisonModule.h, строка 34 · prototype

```
IScreenShotComparisonModule::~IScreenShotComparisonModule()
```

Явное объявление · строки 34–34

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-961067"></a>

## FImageDelta::FImageDelta

Source/Developer/ScreenShotComparisonTools/Private/ImageComparer.cpp, строка 32 · function

```
FImageDelta::FImageDelta(int32 InWidth,int32 InHeight)
```

AST · строки 32–37

```
33 Инициализирует — : Width(InWidth) , Height(InHeight)
36 Вызывает Image.SetNumUninitialized(Width * Height * 4)
```

<a id="sym-961068"></a>

## FImageDelta::SetPixel

Source/Developer/ScreenShotComparisonTools/Private/ImageComparer.cpp, строка 41 · function

```
void FImageDelta::SetPixel(int32 X,int32 Y,FColor Color)
```

AST · строки 41–50

```
43 Объявляет — int32 Offset = ( Y * Width + X ) * 4;
44 Вызывает check(Offset < ( Width * Height * 4 ))
46 Записывает в Image[Offset] значение Color.R
47 Записывает в Image[Offset + 1] значение Color.G
48 Записывает в Image[Offset + 2] значение Color.B
49 Записывает в Image[Offset + 3] значение Color.A
```

<a id="sym-961069"></a>

## FImageDelta::SetPixelGrayScale

Source/Developer/ScreenShotComparisonTools/Private/ImageComparer.cpp, строка 52 · function

```
void FImageDelta::SetPixelGrayScale(int32 X,int32 Y,FColor Color)
```

AST · строки 52–63

```
54 Объявляет — int32 Offset = ( Y * Width + X ) * 4;
55 Вызывает check(Offset < ( Width * Height * 4 ))
57 Объявляет — const double Brightness = FPixelOperations::GetLuminance(Color);
59 Записывает в Image[Offset] значение Brightness
60 Записывает в Image[Offset + 1] значение Brightness
61 Записывает в Image[Offset + 2] значение Brightness
62 Записывает в Image[Offset + 3] значение Color.A
```

<a id="sym-961070"></a>

## FImageDelta::SetClearPixel

Source/Developer/ScreenShotComparisonTools/Private/ImageComparer.cpp, строка 65 · function

```
void FImageDelta::SetClearPixel(int32 X,int32 Y)
```

AST · строки 65–74

```
67 Объявляет — int32 Offset = ( Y * Width + X ) * 4;
68 Вызывает check(Offset < ( Width * Height * 4 ))
70 Записывает в Image[Offset] значение 0
71 Записывает в Image[Offset + 1] значение 0
72 Записывает в Image[Offset + 2] значение 0
73 Записывает в Image[Offset + 3] значение 255
```

<a id="sym-961071"></a>

## FImageDelta::SetErrorPixel

Source/Developer/ScreenShotComparisonTools/Private/ImageComparer.cpp, строка 76 · function

```
void FImageDelta::SetErrorPixel(int32 X,int32 Y,FColor ErrorColor=FColor (255,255,255,255))
```

AST · строки 76–85

```
78 Объявляет — int32 Offset = ( Y * Width + X ) * 4;
79 Вызывает check(Offset < ( Width * Height * 4 ))
81 Записывает в Image[Offset] значение ErrorColor.R
82 Записывает в Image[Offset + 1] значение ErrorColor.G
83 Записывает в Image[Offset + 2] значение ErrorColor.B
84 Записывает в Image[Offset + 3] значение ErrorColor.A
```

<a id="sym-961072"></a>

## FImageDelta::Save

Source/Developer/ScreenShotComparisonTools/Private/ImageComparer.cpp, строка 87 · function

```
void FImageDelta::Save(FString OutputDeltaFile)
```

AST · строки 87–113

```
90 Объявляет — FString TempDeltaFile = OutputDeltaFile.IsEmpty() ? FString(FPlatformProcess::UserTempDir()) : OutputDeltaFile;
93 Если (FPaths::GetExtension(TempDeltaFile).IsEmpty())
95   Записывает в TempDeltaFile значение FPaths::CreateTempFilename(*TempDeltaFile, TEXT("ImageCompare-"), TEXT(".png"))
98 Объявляет — IImageWrapperModule& ImageWrapperModule = FModuleManager::GetModuleChecked<IImageWrapperModule>(FName("ImageWrapper"));
99 Объявляет — TSharedPtr<IImageWrapper> ImageWriter = ImageWrapperModule.CreateImageWrapper(EImageFormat::PNG);
101 Если ( ImageWriter.IsValid() )
103   Если ( ImageWriter->SetRaw(Image.GetData(), Image.Num(), Width, Height, ERGBFormat::RGBA, 8) )
105     Объявляет — TArray64<uint8> PngData = ImageWriter->GetCompressed();
107     Если ( FFileHelper::SaveArrayToFile(PngData, *TempDeltaFile) )
109       Записывает в OutputComparisonFile значение TempDeltaFile
```

<a id="sym-961073"></a>

## FPixelOperations::GetHue

Source/Developer/ScreenShotComparisonTools/Private/ImageComparer.cpp, строка 116 · function

```
float FPixelOperations::GetHue(const FColor & Color)
```

AST · строки 116–149

```
118 Объявляет — float R = Color.R / 255.0f;
119 Объявляет — float G = Color.G / 255.0f;
120 Объявляет — float B = Color.B / 255.0f;
122 Объявляет — float Max = FMath::Max3(R, G, B);
123 Объявляет — float Min = FMath::Min3(R, G, B);
125 Если ( Max == Min )
127   Возвращает 0
129 Иначе
131   Объявляет — float Hue = 0;
132   Объявляет — float Delta = Max - Min;
134   Если ( Max == R )
136     Записывает в Hue значение ( G - B ) / Delta + ( G < B ? 6 : 0 )
138   Иначе
138     Если ( Max == G )
140       Записывает в Hue значение ( B - R ) / Delta + 2
142     Иначе
142       Если ( Max == B )
144         Записывает в Hue значение ( R - G ) / Delta + 4
147   Возвращает Hue /= 6.0f
```

<a id="sym-961074"></a>

## FPixelOperations::IsAntialiased

Source/Developer/ScreenShotComparisonTools/Private/ImageComparer.cpp, строка 151 · function

```
bool FPixelOperations::IsAntialiased(const FColor & SourcePixel,const FComparableImage * Image,int32 X,int32 Y,const FImageTolerance & Tolerance)
```

AST · строки 151–209

```
153 Объявляет — int32 hasHighContrastSibling = 0;
154 Объявляет — int32 hasSiblingWithDifferentHue = 0;
155 Объявляет — int32 hasEquivalentSibling = 0;
157 Объявляет — float SourceHue = GetHue(SourcePixel);
159 Объявляет — int32 Distance = 1;
160 Цикл — for ( int32 i = Distance * -1; i <= Distance; i++ )
162   Цикл — for ( int32 j = Distance * -1; j <= Distance; j++ )
164     Если ( i == 0 && j == 0 )
168     Иначе
170       Если ( !Image->CanGetPixel(X + j, Y + i) )
172         Переходит к следующей итерации — continue;
175       Объявляет — FColor TargetPixel = Image->GetPixel(X + j, Y + i);
177       Объявляет — double TargetPixelBrightness = GetLuminance(TargetPixel);
178       Объявляет — float TargetPixelHue = GetHue(TargetPixel);
180       Если ( FPixelOperations::IsContrasting(SourcePixel, TargetPixel, Tolerance) )
182         Операция — hasHighContrastSibling++
185       Если ( FPixelOperations::IsRGBSame(SourcePixel, TargetPixel) )
187         Операция — hasEquivalentSibling++
190       Если ( FMath::Abs(SourceHue - TargetPixelHue) > 0.3 )
192         Операция — hasSiblingWithDifferentHue++
195       Если ( hasSiblingWithDifferentHue > 1 || hasHighContrastSibling > 1 )
197         Возвращает true
203 Если ( hasEquivalentSibling < 2 )
205   Возвращает true
208 Возвращает false
```

<a id="sym-961075"></a>

## FComparisonReport::FComparisonReport

Source/Developer/ScreenShotComparisonTools/Private/ImageComparer.cpp, строка 211 · function

```
FComparisonReport::FComparisonReport(const FString & InReportRootDirectory,const FString & InReportFile)
```

AST · строки 211–216

```
213 Записывает в ReportRootDirectory значение InReportRootDirectory
214 Записывает в ReportFile значение InReportFile
215 Записывает в ReportPath значение FPaths::GetPath(InReportFile)
```

<a id="sym-961076"></a>

## FComparableImage::LoadFile

Source/Developer/ScreenShotComparisonTools/Private/ImageComparer.cpp, строка 218 · function

```
bool FComparableImage::LoadFile(const FString & ImagePath,FText & OutError)
```

AST · строки 218–231

```
220 Объявляет — TArray64<uint8> ImageData;
221 Объявляет — const bool OpenSuccess = FFileHelper::LoadFileToArray(ImageData, *ImagePath);
223 Если ( !OpenSuccess )
225   Записывает в OutError значение LOCTEXT("ErrorOpeningImageA", "Unable to read image")
226   Возвращает false
229 Объявляет — const FString ImageExtension = FPaths::GetExtension(ImagePath);
230 Возвращает LoadCompressedData(ImageData.GetData(), ImageData.Num(), ImageExtension, OutError)
```

<a id="sym-961077"></a>

## FComparableImage::LoadCompressedData

Source/Developer/ScreenShotComparisonTools/Private/ImageComparer.cpp, строка 233 · function

```
bool FComparableImage::LoadCompressedData(const void * CompressedData,int64 CompressedSize,const FString & ImageExtension,FText & OutError)
```

AST · строки 233–262

```
235 Вызывает LLM_SCOPE_BYNAME(TEXT("AutomationTest/ImageCompare"))
236 Объявляет — const EImageFormat ImageFormat = ImageWrapperHelper::GetImageFormat(ImageExtension);
238 Объявляет — IImageWrapperModule& ImageWrapperModule = FModuleManager::GetModuleChecked<IImageWrapperModule>(FName("ImageWrapper"));
239 Объявляет — TSharedPtr<IImageWrapper> ImageReader = ImageWrapperModule.CreateImageWrapper(ImageFormat);
241 Если ( !ImageReader.IsValid() )
243   Записывает в OutError значение FText::Format(LOCTEXT("ImageWrapperMissing", "Unable to locate image processor for file format {0}"), FText::FromString(ImageExtension))
244   Возвращает false
247 Если ( !ImageReader->SetCompressed(CompressedData, CompressedSize) )
249   Записывает в OutError значение LOCTEXT("ErrorParsingImageA", "Unable to parse image")
250   Возвращает false
253 Если ( !ImageReader->GetRaw(ERGBFormat::RGBA, 8, Bytes) )
255   Записывает в OutError значение LOCTEXT("ErrorReadingRawDataA", "Unable to decompress image")
256   Возвращает false
259 Записывает в Width значение ImageReader->GetWidth()
260 Записывает в Height значение ImageReader->GetHeight()
261 Возвращает true
```

<a id="sym-961078"></a>

## FImageComparer::Compare

Source/Developer/ScreenShotComparisonTools/Private/ImageComparer.cpp, строка 264 · function

```
FImageComparisonResult FImageComparer::Compare(const FString & ImagePathA,const FString & ImagePathB,FImageTolerance Tolerance,const FString & OutDeltaPath)
```

AST · строки 264–291

```
266 Объявляет — FText ErrorA, ErrorB;
267 Объявляет — FComparableImage ImageA, ImageB;
269 Если ( !ImageA.LoadFile(ImagePathA, ErrorA) )
271   Объявляет — FImageComparisonResult Results;
272   Записывает в Results.ApprovedFilePath значение ImagePathA
273   Записывает в Results.IncomingFilePath значение ImagePathB
274   Записывает в Results.ErrorMessage значение ErrorA
275   Возвращает Results
278 Если ( !ImageB.LoadFile(ImagePathB, ErrorB) )
280   Объявляет — FImageComparisonResult Results;
281   Записывает в Results.ApprovedFilePath значение ImagePathA
282   Записывает в Results.IncomingFilePath значение ImagePathB
283   Записывает в Results.ErrorMessage значение ErrorB
284   Возвращает Results
287 Объявляет — FImageComparisonResult Results = Compare(&ImageA, &ImageB, Tolerance, OutDeltaPath);
288 Записывает в Results.ApprovedFilePath значение ImagePathA
289 Записывает в Results.IncomingFilePath значение ImagePathB
290 Возвращает Results
```

<a id="sym-961079"></a>

## FImageComparer::Compare

Source/Developer/ScreenShotComparisonTools/Private/ImageComparer.cpp, строка 293 · function

```
FImageComparisonResult FImageComparer::Compare(const FComparableImage * ImageA,const FComparableImage * ImageB,FImageTolerance Tolerance,const FString & OutDeltaPath)
```

AST · строки 293–413

```
295 Вызывает LLM_SCOPE_BYNAME(TEXT("AutomationTest/ImageCompare"))
296 Объявляет — FImageComparisonResult Results;
300 Объявляет — const int32 MinWidth = FMath::Min(ImageA->Width, ImageB->Width);
301 Объявляет — const int32 MinHeight = FMath::Min(ImageA->Height, ImageB->Height);
303 Объявляет — const int32 CompareWidth = FMath::Max(ImageA->Width, ImageB->Width);
304 Объявляет — const int32 CompareHeight = FMath::Max(ImageA->Height, ImageB->Height);
306 Объявляет — FImageDelta ImageDelta(CompareWidth, CompareHeight);
308 Объявляет — volatile int32 MismatchCount = 0;
311 Объявляет — int32 BlockSizeX = FMath::RoundFromZero(CompareWidth / 10.0);
312 Объявляет — int32 BlockSizeY = FMath::RoundFromZero(CompareHeight / 10.0);
313 Объявляет — volatile int32 LocalMismatches[100];
314 Вызывает FPlatformMemory::Memzero((void*)&LocalMismatches, 100 * sizeof(int32))
316 Вызывает ParallelFor(CompareWidth, [&] (int32 ColumnIndex) { for ( int Y = 0; Y < CompareHeight; Y++ ) { // If different sizes, fail comparisons outside the bounds of the smaller image if ( ColumnIndex >= MinWidth || Y >= MinHeight ) { ImageDelta.SetErrorPixel(ColumnIndex, Y, FColor(255, 0, 0, 255)); FPlatformAtomics::InterlockedIncrement(&MismatchCount); int32 SpacialHash = ( ( Y / BlockSizeY ) * 10 + ( ColumnIndex / BlockSizeX ) ); FPlatformAtomics::InterlockedIncrement(&LocalMismatches[SpacialHash]); continue; } FColor PixelA = ImageA->GetPixel(ColumnIndex, Y); FColor PixelB = ImageB->GetPixel(ColumnIndex, Y); if ( Tolerance.IgnoreColors ) { if ( FPixelOperations::IsBrightnessSimilar(PixelA, PixelB, Tolerance) ) { ImageDelta.SetClearPixel(ColumnIndex, Y); } else { ImageDelta.SetErrorPixel(ColumnIndex, Y); FPlatformAtomics::InterlockedIncrement(&MismatchCount); int32 SpacialHash = ( (Y / BlockSizeY) * 10 + ( ColumnIndex / BlockSizeX ) ); FPlatformAtomics::InterlockedIncrement(&LocalMismatches[SpacialHash]); } // Next Pixel continue; } if ( FPixelOperations::IsRGBSimilar(PixelA, PixelB, Tolerance) ) { ImageDelta.SetClearPixel(ColumnIndex, Y); } else if ( Tolerance.IgnoreAntiAliasing && ( FPixelOperations::IsAntialiased(PixelA, ImageA, ColumnIndex, Y, Tolerance) || FPixelOperations::IsAntialiased(PixelB, ImageB, ColumnIndex, Y, Tolerance) ) ) { if ( FPixelOperations::IsBrightnessSimilar(PixelA, PixelB, Tolerance) ) { ImageDelta.SetClearPixel(ColumnIndex, Y); } else { ImageDelta.SetErrorPixel(ColumnIndex, Y); FPlatformAtomics::InterlockedIncrement(&MismatchCount); int32 SpacialHash = ( ( Y / BlockSizeY ) * 10 + ( ColumnIndex / BlockSizeX ) ); FPlatformAtomics::InterlockedIncrement(&LocalMismatches[SpacialHash]); } } else { ImageDelta.SetErrorPixel(ColumnIndex, Y); FPlatformAtomics::InterlockedIncrement(&MismatchCount); int32 SpacialHash = ( ( Y / BlockSizeY ) * 10 + ( ColumnIndex / BlockSizeX ) ); FPlatformAtomics::InterlockedIncrement(&LocalMismatches[SpacialHash]); } } })
383 Если (!OutDeltaPath.IsEmpty())
385   Вызывает ImageDelta.Save(OutDeltaPath)
388 Объявляет — int32 MaximumLocalMismatches = 0;
389 Цикл — for ( int32 SpacialIndex = 0; SpacialIndex < 100; SpacialIndex++ )
391   Записывает в MaximumLocalMismatches значение FMath::Max(MaximumLocalMismatches, LocalMismatches[SpacialIndex])
394 Записывает в Results.Tolerance значение Tolerance
395 Записывает в Results.MaxLocalDifference значение MaximumLocalMismatches / (double)( BlockSizeX * BlockSizeY )
396 Записывает в Results.GlobalDifference значение MismatchCount / (double)( CompareHeight * CompareWidth )
397 Записывает в Results.ComparisonFilePath значение ImageDelta.OutputComparisonFile
398 Записывает в Results.CreationTime значение FDateTime::Now()
401 Если ( ImageA->Width != ImageB->Width || ImageA->Height != ImageB->Height )
403   Записывает в Results.ErrorMessage значение FText::FormatNamed(LOCTEXT("DifferentImageSizes", "Image comparison failed as sizes do not match, {WidthA}x{HeightA} vs {WidthB}x{HeightB}"), TEXT("WidthA"), ImageA->Width, TEXT("HeightA"), ImageA->Height, TEXT("WidthB"), ImageB->Width, TEXT("HeightB"), ImageB->Height)
407   Записывает в Results.Tolerance значение Tolerance
408   Записывает в Results.MaxLocalDifference значение 1.0f
409   Записывает в Results.GlobalDifference значение 1.0f
412 Возвращает Results
```

<a id="sym-961080"></a>

## FImageComparer::Compare::__anon16cc2d2a0102

Source/Developer/ScreenShotComparisonTools/Private/ImageComparer.cpp, строка 318 · function

```
FImageComparer::Compare::__anon16cc2d2a0102(int32 ColumnIndex)
```

Лямбда AST · строки 318–381

```
317 Захват лямбды — [&]
319 Цикл — for ( int Y = 0; Y < CompareHeight; Y++ )
322   Если ( ColumnIndex >= MinWidth || Y >= MinHeight )
324     Вызывает ImageDelta.SetErrorPixel(ColumnIndex, Y, FColor(255, 0, 0, 255))
325     Вызывает FPlatformAtomics::InterlockedIncrement(&MismatchCount)
326     Объявляет — int32 SpacialHash = ( ( Y / BlockSizeY ) * 10 + ( ColumnIndex / BlockSizeX ) );
327     Вызывает FPlatformAtomics::InterlockedIncrement(&LocalMismatches[SpacialHash])
328     Переходит к следующей итерации — continue;
331   Объявляет — FColor PixelA = ImageA->GetPixel(ColumnIndex, Y);
332   Объявляет — FColor PixelB = ImageB->GetPixel(ColumnIndex, Y);
334   Если ( Tolerance.IgnoreColors )
336     Если ( FPixelOperations::IsBrightnessSimilar(PixelA, PixelB, Tolerance) )
338       Вызывает ImageDelta.SetClearPixel(ColumnIndex, Y)
340     Иначе
342       Вызывает ImageDelta.SetErrorPixel(ColumnIndex, Y)
343       Вызывает FPlatformAtomics::InterlockedIncrement(&MismatchCount)
344       Объявляет — int32 SpacialHash = ( (Y / BlockSizeY) * 10 + ( ColumnIndex / BlockSizeX ) );
345       Вызывает FPlatformAtomics::InterlockedIncrement(&LocalMismatches[SpacialHash])
349     Переходит к следующей итерации — continue;
352   Если ( FPixelOperations::IsRGBSimilar(PixelA, PixelB, Tolerance) )
354     Вызывает ImageDelta.SetClearPixel(ColumnIndex, Y)
356   Иначе
356     Если ( Tolerance.IgnoreAntiAliasing && ( FPixelOperations::IsAntialiased(PixelA, ImageA, ColumnIndex, Y, Tolerance) || FPixelOperations::IsAntialiased(PixelB, ImageB, ColumnIndex, Y, Tolerance) ) )
361       Если ( FPixelOperations::IsBrightnessSimilar(PixelA, PixelB, Tolerance) )
363         Вызывает ImageDelta.SetClearPixel(ColumnIndex, Y)
365       Иначе
367         Вызывает ImageDelta.SetErrorPixel(ColumnIndex, Y)
368         Вызывает FPlatformAtomics::InterlockedIncrement(&MismatchCount)
369         Объявляет — int32 SpacialHash = ( ( Y / BlockSizeY ) * 10 + ( ColumnIndex / BlockSizeX ) );
370         Вызывает FPlatformAtomics::InterlockedIncrement(&LocalMismatches[SpacialHash])
373     Иначе
375       Вызывает ImageDelta.SetErrorPixel(ColumnIndex, Y)
376       Вызывает FPlatformAtomics::InterlockedIncrement(&MismatchCount)
377       Объявляет — int32 SpacialHash = ( ( Y / BlockSizeY ) * 10 + ( ColumnIndex / BlockSizeX ) );
378       Вызывает FPlatformAtomics::InterlockedIncrement(&LocalMismatches[SpacialHash])
```

<a id="sym-961081"></a>

## FImageComparer::CompareStructuralSimilarity

Source/Developer/ScreenShotComparisonTools/Private/ImageComparer.cpp, строка 415 · function

```
double FImageComparer::CompareStructuralSimilarity(const FString & ImagePathA,const FString & ImagePathB,EStructuralSimilarityComponent InCompareComponent,const FString & OutDeltaPath)
```

AST · строки 415–446

```
417 Объявляет — FImageComparisonResult Results;
418 Записывает в Results.ApprovedFilePath значение ImagePathA
419 Записывает в Results.IncomingFilePath значение ImagePathB
421 Объявляет — FText ErrorA, ErrorB;
422 Объявляет — FComparableImage ImageA, ImageB;
424 Если ( !ImageA.LoadFile(ImagePathA, ErrorA) )
426   Записывает в Results.ErrorMessage значение ErrorA
427   Возвращает 0.0f
430 Если ( !ImageB.LoadFile(ImagePathB, ErrorB) )
432   Записывает в Results.ErrorMessage значение ErrorB
433   Возвращает 0.0f
436 Если ( ImageA.Width != ImageB.Width || ImageA.Height != ImageB.Height )
438   Записывает в Results.ErrorMessage значение LOCTEXT("DifferentSizesUnsupported", "We can not compare images of different sizes at this time.")
439   Возвращает 0.0f
445 Возвращает CompareStructuralSimilarity(&ImageA, &ImageB, InCompareComponent, OutDeltaPath)
```

<a id="sym-961082"></a>

## FImageComparer::CompareStructuralSimilarity

Source/Developer/ScreenShotComparisonTools/Private/ImageComparer.cpp, строка 448 · function

```
double FImageComparer::CompareStructuralSimilarity(const FComparableImage * ImageA,const FComparableImage * ImageB,EStructuralSimilarityComponent InCompareComponent,const FString & OutDeltaPath)
```

AST · строки 448–571

```
452 Объявляет — const double K1 = 0.01;
453 Объявляет — const double K2 = 0.03;
455 Объявляет — const int32 BitsPerComponent = 8;
457 Объявляет — const int32 MaxWindowSize = 8;
459 Объявляет — const int32 ImageWidth = ImageA->Width;
460 Объявляет — const int32 ImageHeight = ImageA->Height;
462 Объявляет — int32 TotalWindows = 0;
463 Объявляет — double TotalSSIM = 0;
465 Объявляет — FImageDelta ImageDelta(ImageWidth, ImageHeight);
467 Цикл — for ( int32 X = 0; X < ImageWidth; X += MaxWindowSize )
469   Цикл — for ( int32 Y = 0; Y < ImageHeight; Y += MaxWindowSize )
471     Объявляет — const int32 WindowWidth = FMath::Min(MaxWindowSize, ImageWidth - X);
472     Объявляет — const int32 WindowHeight = FMath::Min(MaxWindowSize, ImageHeight - Y);
473     Объявляет — const int32 WindowEndX = X + WindowWidth;
474     Объявляет — const int32 WindowEndY = Y + WindowHeight;
476     Объявляет — double AverageA = 0;
477     Объявляет — double AverageB = 0;
478     Объявляет — double VarianceA = 0;
479     Объявляет — double VarianceB = 0;
480     Объявляет — double CovarianceAB = 0;
482     Объявляет — TArray<double> ComponentA;
483     Объявляет — TArray<double> ComponentB;
486     Цикл — for ( int32 WindowX = X; WindowX < WindowEndX; WindowX++ )
488       Цикл — for ( int32 WindowY = Y; WindowY < WindowEndY; WindowY++ )
490         Если ( InCompareComponent == EStructuralSimilarityComponent::Luminance )
492           Объявляет — const double LuminanceA = FPixelOperations::GetLuminance(ImageA->GetPixel(WindowX, WindowY));
493           Объявляет — const double LuminanceB = FPixelOperations::GetLuminance(ImageB->GetPixel(WindowX, WindowY));
494           Обновляет AverageA операцией += с LuminanceA
495           Обновляет AverageB операцией += с LuminanceB
496           Вызывает ComponentA.Add(LuminanceA)
497           Вызывает ComponentB.Add(LuminanceB)
499         Иначе
501           Объявляет — const FColor ColorA = ImageA->GetPixel(WindowX, WindowY);
502           Объявляет — const FColor ColorB = ImageB->GetPixel(WindowX, WindowY);
503           Объявляет — const double ColorLumpA = ( ColorA.R + ColorA.G + ColorA.B ) * ( ColorA.A / 255.0 );
504           Объявляет — const double ColorLumpB = ( ColorB.R + ColorB.G + ColorB.B ) * ( ColorB.A / 255.0 );
505           Обновляет AverageA операцией += с ColorLumpA
506           Обновляет AverageB операцией += с ColorLumpB
507           Вызывает ComponentA.Add(ColorLumpA)
508           Вызывает ComponentB.Add(ColorLumpB)
513     Объявляет — int32 WindowComponentCount = WindowWidth * WindowHeight;
516     Обновляет AverageA операцией /= с (double)WindowComponentCount
517     Обновляет AverageB операцией /= с (double)WindowComponentCount
519     Вызывает check(ComponentA.Num() == WindowComponentCount)
520     Вызывает check(ComponentB.Num() == WindowComponentCount)
523     Цикл — for ( int32 ComponentIndex = 0; ComponentIndex < WindowComponentCount; ComponentIndex++ )
525       Объявляет — const double DifferenceA = ComponentA[ComponentIndex] - AverageA;
526       Объявляет — const double DifferenceB = ComponentB[ComponentIndex] - AverageB;
528       Объявляет — const double SquaredDifferenceA = FMath::Pow(DifferenceA, 2);
529       Объявляет — const double SquaredDifferenceB = FMath::Pow(DifferenceB, 2);
531       Обновляет VarianceA операцией += с SquaredDifferenceA
532       Обновляет VarianceB операцией += с SquaredDifferenceB
533       Обновляет CovarianceAB операцией += с DifferenceA * DifferenceB
537     Обновляет VarianceA операцией /= с (double)WindowComponentCount
538     Обновляет VarianceB операцией /= с (double)WindowComponentCount
539     Обновляет CovarianceAB операцией /= с (double)WindowComponentCount
542     Объявляет — float L = ( 1 << BitsPerComponent ) - 1;
545     Объявляет — double C1 = FMath::Pow(K1 * L, 2);
546     Объявляет — double C2 = FMath::Pow(K2 * L, 2);
548     Объявляет — double Luminance = ( 2 * AverageA * AverageB + C1 ) / ( FMath::Pow(AverageA, 2) + FMath::Pow(AverageB, 2) + C1 );
549     Объявляет — double Contrast = ( 2 * CovarianceAB + C2) / ( VarianceA + VarianceB + C2 );
551     Объявляет — double WindowSSIM = Luminance * Contrast;
552     Объявляет — double WindowDSIM = (1 - FMath::Clamp(WindowSSIM, 0.0, 1.0)) / 2;
553     Объявляет — auto Color = FColor(WindowDSIM, WindowDSIM, WindowDSIM);
554     Цикл — for (int i = 0; i < MaxWindowSize; ++i)
554       Цикл — for (int j = 0; j < MaxWindowSize; ++j)
555         Вызывает ImageDelta.SetErrorPixel(X + i, Y + j, Color)
558     Обновляет TotalSSIM операцией += с WindowSSIM
559     Операция — TotalWindows++
563 Если (!OutDeltaPath.IsEmpty())
565   Вызывает ImageDelta.Save(OutDeltaPath)
568 Объявляет — double SSIM = TotalSSIM / TotalWindows;
570 Возвращает FMath::Clamp(SSIM, 0.0, 1.0)
```

<a id="sym-961083"></a>

## DEFINE_LOG_CATEGORY

Source/Developer/ScreenShotComparisonTools/Private/ScreenShotManager.cpp, строка 23 · prototype

```
DEFINE_LOG_CATEGORY(LogScreenShotManager)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-961084"></a>

## IsCompatible

Source/Developer/ScreenShotComparisonTools/Private/ScreenShotManager.cpp, строка 28 · function

```
bool IsCompatible(const FAutomationScreenshotMetadata & Reference,const FAutomationScreenshotMetadata & Incoming)
```

AST · строки 28–32

```
31 Возвращает Substrate::IsSubstrateEnabled() ? true : !Reference.bIsSubstrate
```

<a id="sym-961085"></a>

## FScreenShotManager::FScreenShotManager

Source/Developer/ScreenShotComparisonTools/Private/ScreenShotManager.cpp, строка 45 · function

```
FScreenShotManager::FScreenShotManager()
```

AST · строки 45–59

```
47 Вызывает FModuleManager::Get().LoadModuleChecked(FName("ImageWrapper"))
49 Записывает в ScreenshotResultsFolder значение FPaths::AutomationReportsDir()
50 Записывает в ScreenshotTempDeltaFolder значение FPaths::Combine(FPaths::AutomationTransientDir(), TEXT("Delta/"))
52 Объявляет — const UScreenShotComparisonSettings* ScreenshotSettings = GetDefault<UScreenShotComparisonSettings>();
53 Записывает в bUseConfidentialPlatformPaths значение ScreenshotSettings->bUseConfidentialPlatformPathsForSavedResults
58 Вызывает BuildFallbackPlatformsListFromConfig()
```

<a id="sym-961086"></a>

## FScreenShotManager::~FScreenShotManager

Source/Developer/ScreenShotComparisonTools/Private/ScreenShotManager.cpp, строка 61 · function

```
FScreenShotManager::~FScreenShotManager()
```

AST · строки 61–63

```
62 Пустое тело функции.
```

<a id="sym-961087"></a>

## FScreenShotManager::GetPathComponentForRHI

Source/Developer/ScreenShotComparisonTools/Private/ScreenShotManager.cpp, строка 67 · function

```
FString FScreenShotManager::GetPathComponentForRHI(const FAutomationScreenshotMetadata & MetaData) const
```

AST · строки 67–79

```
69 Объявляет — FString RHIInfo = MetaData.Rhi;
71 Если (!RHIInfo.IsEmpty())
73   Обновляет RHIInfo операцией += с TEXT("_")
76 Обновляет RHIInfo операцией += с MetaData.FeatureLevel
78 Возвращает RHIInfo
```

<a id="sym-961088"></a>

## FScreenShotManager::GetPathComponentForPlatformAndRHI

Source/Developer/ScreenShotComparisonTools/Private/ScreenShotManager.cpp, строка 82 · function

```
FString FScreenShotManager::GetPathComponentForPlatformAndRHI(const FAutomationScreenshotMetadata & MetaData) const
```

AST · строки 82–85

```
84 Возвращает FPaths::Combine(MetaData.Platform, GetPathComponentForRHI(MetaData))
```

<a id="sym-961089"></a>

## FScreenShotManager::GetPathComponentForTestImages

Source/Developer/ScreenShotComparisonTools/Private/ScreenShotManager.cpp, строка 90 · function

```
FString FScreenShotManager::GetPathComponentForTestImages(const FAutomationScreenshotMetadata & MetaData,bool bIncludeVariantName) const
```

AST · строки 90–103

```
92 Объявляет — FString FilePath;
93 Если (bIncludeVariantName)
95   Записывает в FilePath значение FPaths::Combine(MetaData.Context, *MetaData.ScreenShotName, *MetaData.VariantName)
97 Иначе
99   Записывает в FilePath значение FPaths::Combine(MetaData.Context, *MetaData.ScreenShotName)
101 Вызывает FPaths::NormalizeDirectoryName(FilePath)
102 Возвращает FilePath
```

<a id="sym-961090"></a>

## FScreenShotManager::GetApprovedFolderForImageWithOptions

Source/Developer/ScreenShotComparisonTools/Private/ScreenShotManager.cpp, строка 105 · function

```
FString FScreenShotManager::GetApprovedFolderForImageWithOptions(const FAutomationScreenshotMetadata & MetaData,EApprovedFolderOptions InOptions) const
```

AST · строки 105–141

```
107 Объявляет — const FDataDrivenPlatformInfo& PlatInfo = FDataDrivenPlatformInfoRegistry::GetPlatformInfo(MetaData.Platform);
109 Объявляет — bool bUsePlatformPath = PlatInfo.bIsConfidential && (InOptions & EApprovedFolderOptions::UsePlatformFolders) != 0;
112 Объявляет — FString TestFolder = GetPathComponentForTestImages(MetaData, false);
114 Объявляет — FString OutPath = FPaths::ProjectDir();
116 Ветка препроцессора — #if !WITH_EDITOR
118   Если (FModuleManager::Get().IsModuleLoaded("LauncherServices"))
120     Объявляет — ILauncherServicesModule& LauncherServicesModule = FModuleManager::LoadModuleChecked<ILauncherServicesModule>("LauncherServices");
121     Объявляет — FString ProjectPath = FPaths::GetPath(LauncherServicesModule.GetProfileManager()->GetProjectPath());
122     Записывает в OutPath значение !ProjectPath.IsEmpty() && FPaths::DirectoryExists(ProjectPath) ? ProjectPath : OutPath
126 Если (bUsePlatformPath)
128   Записывает в OutPath значение FPaths::Combine(OutPath, TEXT("Platforms"), MetaData.Platform, TEXT("Test/Screenshots/"), TestFolder, GetPathComponentForRHI(MetaData))
130 Иначе
132   Записывает в OutPath значение FPaths::Combine(OutPath, TEXT("Test/Screenshots/"), TestFolder, MetaData.Platform, GetPathComponentForRHI(MetaData))
135 Если (!OutPath.EndsWith(TEXT("/")))
137   Обновляет OutPath операцией += с TEXT("/")
140 Возвращает OutPath
```

<a id="sym-961091"></a>

## FScreenShotManager::GetIdealApprovedFolderForImage

Source/Developer/ScreenShotComparisonTools/Private/ScreenShotManager.cpp, строка 143 · function

```
FString FScreenShotManager::GetIdealApprovedFolderForImage(const FAutomationScreenshotMetadata & MetaData) const
```

AST · строки 143–147

```
145 Объявляет — EApprovedFolderOptions DefaultOptions = bUseConfidentialPlatformPaths ? EApprovedFolderOptions::UsePlatformFolders : EApprovedFolderOptions::None;
146 Возвращает GetApprovedFolderForImageWithOptions(MetaData, DefaultOptions)
```

<a id="sym-961092"></a>

## FScreenShotManager::FindApprovedFiles

Source/Developer/ScreenShotComparisonTools/Private/ScreenShotManager.cpp, строка 149 · function

```
TArray<FString> FScreenShotManager::FindApprovedFiles(const FAutomationScreenshotMetadata & IncomingMetaData,const FString & FilePattern) const
```

AST · строки 149–242

```
151 Объявляет — TArray<FString> TriedPaths;
153 Объявляет — auto FindImages = [&TriedPaths, FilePattern](TArray<FString>& OutApprovedImages, const FString& InPath) { IFileManager::Get().FindFilesRecursive(OutApprovedImages, *InPath, *FilePattern, true, false); TriedPaths.Emplace(InPath); };
159 Объявляет — TArray<FString> ApprovedImages;
161 Объявляет — EApprovedFolderOptions Options = bUseConfidentialPlatformPaths ? EApprovedFolderOptions::UsePlatformFolders : EApprovedFolderOptions::None;
164 Объявляет — FString ApprovedPath = GetApprovedFolderForImageWithOptions(IncomingMetaData, Options);
165 Вызывает FindImages(ApprovedImages, ApprovedPath)
168 Объявляет — const FString FirstApprovedPath = ApprovedPath;
171 Если (ApprovedImages.Num() == 0 && bUseConfidentialPlatformPaths)
174   Записывает в ApprovedPath значение FPaths::GetPath(GetApprovedFolderForImageWithOptions(IncomingMetaData, EApprovedFolderOptions::None))
175   Вызывает FindImages(ApprovedImages, ApprovedPath)
179 Если (ApprovedImages.Num() == 0)
181   Объявляет — FString CurrentPlatformRHI = GetPathComponentForPlatformAndRHI(IncomingMetaData);
183   Вызывает UE_LOGF(LogScreenShotManager, Log, "No ideal-image found at %ls. Checking fallback images", *FirstApprovedPath)
185   Цикл с условием — while (ApprovedImages.Num() == 0)
187     Объявляет — const FString* FallbackPlatformRHI = FallbackPlatforms.Find(CurrentPlatformRHI);
188     Если (!FallbackPlatformRHI)
190       Выходит из ближайшего цикла или switch — break;
193     Записывает в CurrentPlatformRHI значение *FallbackPlatformRHI
195     Объявляет — TArray<FString> Components;
196     Вызывает CurrentPlatformRHI.ParseIntoArray(Components, TEXT("/"))
198     Если (Components.Num() == 2)
200       Объявляет — TArray<FString> FeatureLevels;
201       Вызывает Components[1].ParseIntoArray(FeatureLevels, TEXT("_"))
203       Объявляет — FAutomationScreenshotMetadata CopiedMetaData = IncomingMetaData;
204       Записывает в CopiedMetaData.Platform значение Components[0]
205       Если (FeatureLevels.Num() > 1)
207         Записывает в CopiedMetaData.Rhi значение FeatureLevels[0]
208         Записывает в CopiedMetaData.FeatureLevel значение FeatureLevels[1]
210       Иначе
213         Записывает в CopiedMetaData.Rhi значение TEXT("")
214         Записывает в CopiedMetaData.FeatureLevel значение FeatureLevels[0]
217       Записывает в ApprovedPath значение FPaths::GetPath(GetIdealApprovedFolderForImage(CopiedMetaData))
218       Вызывает FindImages(ApprovedImages, ApprovedPath)
220       Если (ApprovedImages.Num())
222         Вызывает UE_LOGF(LogScreenShotManager, Log, "Using fallback images from %ls", *ApprovedPath)
225     Иначе
227       Вызывает UE_LOGF(LogScreenShotManager, Error, "Invalid fallback Platform/RHI string %ls", *CurrentPlatformRHI)
232 Если (ApprovedImages.IsEmpty())
234   Вызывает UE_LOGF(LogScreenShotManager, Log, "Couldn't Find any fallback images, tried the following paths:")
235   Перебор — for (const FString& TriedPath : TriedPaths)
237     Вызывает UE_LOGF(LogScreenShotManager, Log, "    %ls", *TriedPath)
241 Возвращает ApprovedImages
```

<a id="sym-961093"></a>

## FScreenShotManager::FindApprovedFiles::__anon4008d2270102

Source/Developer/ScreenShotComparisonTools/Private/ScreenShotManager.cpp, строка 154 · function

```
FScreenShotManager::FindApprovedFiles::__anon4008d2270102(TArray<FString>& OutApprovedImages, const FString& InPath)
```

Лямбда AST · строки 154–157

```
153 Захват лямбды — [&TriedPaths, FilePattern]
155 Вызывает IFileManager::Get().FindFilesRecursive(OutApprovedImages, *InPath, *FilePattern, true, false)
156 Вызывает TriedPaths.Emplace(InPath)
```

<a id="sym-961094"></a>

## FScreenShotManager::CompareScreenshotAsync

Source/Developer/ScreenShotComparisonTools/Private/ScreenShotManager.cpp, строка 247 · function

```
TFuture<FImageComparisonResult> FScreenShotManager::CompareScreenshotAsync(const FString & IncomingPath,const FAutomationScreenshotMetadata & MetaData,const EScreenShotCompareOptions Options)
```

AST · строки 247–250

```
249 Возвращает Async(EAsyncExecution::Thread, [this, IncomingPath, MetaData, Options] () { return CompareScreenshot(IncomingPath, MetaData, Options); })
```

<a id="sym-961095"></a>

## FScreenShotManager::CompareScreenshotAsync::__anon4008d2270202

Source/Developer/ScreenShotComparisonTools/Private/ScreenShotManager.cpp, строка 249 · function

```
FScreenShotManager::CompareScreenshotAsync::__anon4008d2270202()
```

Лямбда AST · строки 249–249

```
249 Захват лямбды — [this, IncomingPath, MetaData, Options]
249 Возвращает CompareScreenshot(IncomingPath, MetaData, Options)
```

<a id="sym-961096"></a>

## FScreenShotManager::CompareScreenshot

Source/Developer/ScreenShotComparisonTools/Private/ScreenShotManager.cpp, строка 271 · function

```
FImageComparisonResult FScreenShotManager::CompareScreenshot(const FString & InUnapprovedIncomingFilePath,const FAutomationScreenshotMetadata & IncomingMetaData,const EScreenShotCompareOptions Options)
```

AST · строки 271–534

```
276 Объявляет — FString IdealApprovedFolderPath = GetIdealApprovedFolderForImage(IncomingMetaData);
278 Объявляет — FString ResultsSubFolder = GetPathComponentForTestImages(IncomingMetaData, true);
281 Объявляет — FImageTolerance DefaultTolerance = FImageTolerance::DefaultIgnoreLess;
282 Записывает в DefaultTolerance.IgnoreAntiAliasing значение true
285 Объявляет — TArray<FString> ApprovedDeviceShots = FindApprovedFiles(IncomingMetaData, TEXT("*.png"));
287 Объявляет — TOptional<FAutomationScreenshotMetadata> NearestExistingApprovedImageMetadata;
290 Объявляет — FImageComparisonResult ComparisonResult;
293 Если (ApprovedDeviceShots.Num() > 0)
295   Объявляет — TOptional<FAutomationScreenshotMetadata> ExistingMetadata;
298   Объявляет — FString MetadataFile = FPaths::ChangeExtension(InUnapprovedIncomingFilePath, ".json");
300   Объявляет — FString Json;
301   Если ( FFileHelper::LoadFileToString(Json, *MetadataFile) )
303     Объявляет — FAutomationScreenshotMetadata Metadata;
304     Если ( FJsonObjectConverter::JsonObjectStringToUStruct(Json, &Metadata, 0, 0) )
306       Записывает в ExistingMetadata значение Metadata
311   Объявляет — FString NearestExistingApprovedImage;
312   Если ( ExistingMetadata.IsSet() )
314     Объявляет — int32 MatchScore = -1;
316     Перебор — for ( FString ApprovedShot : ApprovedDeviceShots )
318       Объявляет — FString ApprovedMetadataFile = FPaths::ChangeExtension(ApprovedShot, ".json");
320       Объявляет — FString Json;
321       Если ( FFileHelper::LoadFileToString(Json, *ApprovedMetadataFile) )
323         Объявляет — FAutomationScreenshotMetadata Metadata;
324         Если ( FJsonObjectConverter::JsonObjectStringToUStruct(Json, &Metadata, 0, 0) )
327           Объявляет — const bool bCompatibleScreenShot = ApprovedDeviceShots.Num() == 1 || IsCompatible(Metadata, ExistingMetadata.GetValue());
328           Если (!bCompatibleScreenShot)
330             Переходит к следующей итерации — continue;
333           Объявляет — int32 Comparison = Metadata.Compare(ExistingMetadata.GetValue());
334           Если ( Comparison > MatchScore )
336             Записывает в MatchScore значение Comparison
337             Записывает в NearestExistingApprovedImage значение ApprovedShot
338             Записывает в NearestExistingApprovedImageMetadata значение Metadata
344   Иначе
347     Записывает в NearestExistingApprovedImage значение ApprovedDeviceShots[0]
350   Объявляет — FImageTolerance Tolerance = DefaultTolerance;
352   Если ( ExistingMetadata.IsSet() && ExistingMetadata->bHasComparisonRules )
354     Записывает в Tolerance.Red значение ExistingMetadata->ToleranceRed
355     Записывает в Tolerance.Green значение ExistingMetadata->ToleranceGreen
356     Записывает в Tolerance.Blue значение ExistingMetadata->ToleranceBlue
357     Записывает в Tolerance.Alpha значение ExistingMetadata->ToleranceAlpha
358     Записывает в Tolerance.MinBrightness значение ExistingMetadata->ToleranceMinBrightness
359     Записывает в Tolerance.MaxBrightness значение ExistingMetadata->ToleranceMaxBrightness
360     Записывает в Tolerance.IgnoreAntiAliasing значение ExistingMetadata->bIgnoreAntiAliasing
361     Записывает в Tolerance.IgnoreColors значение ExistingMetadata->bIgnoreColors
362     Записывает в Tolerance.MaximumLocalError значение ExistingMetadata->MaximumLocalError
363     Записывает в Tolerance.MaximumGlobalError значение ExistingMetadata->MaximumGlobalError
370   Объявляет — FImageComparer Comparer;
372   Записывает в ComparisonResult значение Comparer.Compare(NearestExistingApprovedImage, InUnapprovedIncomingFilePath, Tolerance, ScreenshotTempDeltaFolder)
374 Иначе
377   Записывает в ComparisonResult.IncomingFilePath значение InUnapprovedIncomingFilePath
378   Записывает в ComparisonResult.CreationTime значение FDateTime::UtcNow()
380   Вызывает UE_LOGF(LogScreenShotManager, Log, "No ideal-image found. Assuming %ls is a new test image", *InUnapprovedIncomingFilePath)
383 Записывает в ComparisonResult.SourcePlatform значение IncomingMetaData.Platform
384 Записывает в ComparisonResult.SourceRHI значение IncomingMetaData.Rhi
385 Записывает в ComparisonResult.IdealApprovedFolderPath значение IdealApprovedFolderPath
387 Записывает в ComparisonResult.ScreenshotPath значение ResultsSubFolder
388 Записывает в ComparisonResult.ComparisonId значение IncomingMetaData.Id
403 Вызывает FPaths::MakePathRelativeTo(ComparisonResult.IncomingFilePath, *FPaths::ProjectDir())
404 Вызывает FPaths::MakePathRelativeTo(ComparisonResult.IdealApprovedFolderPath, *FPaths::ProjectDir())
406 Если (!ComparisonResult.ApprovedFilePath.IsEmpty())
408   Вызывает FPaths::MakePathRelativeTo(ComparisonResult.ApprovedFilePath, *FPaths::ProjectDir())
411 Если (!ComparisonResult.ComparisonFilePath.IsEmpty())
413   Вызывает FPaths::MakePathRelativeTo(ComparisonResult.ComparisonFilePath, *FPaths::ProjectDir())
418 Объявляет — FString ReportPathOnDisk = FPaths::Combine(ScreenshotResultsFolder, ResultsSubFolder, IncomingMetaData.Platform, GetPathComponentForRHI(IncomingMetaData), TEXT("/"));
427 Записывает в ComparisonResult.ReportApprovedFilePath значение FPaths::Combine(ReportPathOnDisk, TEXT("Approved.png"))
428 Записывает в ComparisonResult.ReportIncomingFilePath значение FPaths::Combine(ReportPathOnDisk, TEXT("Incoming.png"))
429 Записывает в ComparisonResult.ReportComparisonFilePath значение FPaths::Combine(ReportPathOnDisk, TEXT("Delta.png"))
432 Если (!ComparisonResult.IsIdeal() && !ComparisonResult.IsNew())
434   Вызывает check(NearestExistingApprovedImageMetadata.IsSet())
435   Объявляет — FString ApprovedName = FString::Printf(TEXT("Approved_%s.png"), *GetPathComponentForPlatformAndRHI(*NearestExistingApprovedImageMetadata).Replace(TEXT("/"), TEXT("_")));
436   Записывает в ComparisonResult.ReportApprovedFilePath значение FPaths::Combine(ReportPathOnDisk, ApprovedName)
439 Объявляет — const FString ProjectDir = FPaths::GetPath(FPaths::IsProjectFilePathSet() ? FPaths::GetProjectFilePath() : FPaths::ProjectDir());
451 Объявляет — const FString IncomingFileFullPath = *FPaths::Combine(ProjectDir, ComparisonResult.IncomingFilePath);
453 Если (IFileManager::Get().Copy(*ComparisonResult.ReportIncomingFilePath, *IncomingFileFullPath, true, true) == COPY_OK)
455   Вызывает IFileManager::Get().Copy(*FPaths::ChangeExtension(ComparisonResult.ReportIncomingFilePath, ".json"), *FPaths::ChangeExtension(IncomingFileFullPath, ".json"), true, true)
457 Иначе
459   Вызывает UE_LOGF(LogScreenShotManager, Error, "Failed to copy incoming image to %ls", *ComparisonResult.ReportApprovedFilePath)
478 Объявляет — FString IncomingTraceFile = FPaths::ChangeExtension(InUnapprovedIncomingFilePath, TEXT(".rdc"));
479 Если (IFileManager::Get().FileExists(*IncomingTraceFile))
481   Вызывает IFileManager::Get().Move(*(FPaths::Combine(ReportPathOnDisk, TEXT("Incoming.rdc"))), *IncomingTraceFile, true, true)
485 Если (ComparisonResult.ComparisonFilePath.Len())
487   Объявляет — FString ComparisonFileFullPath = *FPaths::Combine(ProjectDir, ComparisonResult.ComparisonFilePath);
489   Если (IFileManager::Get().Copy(*ComparisonResult.ReportComparisonFilePath, *ComparisonFileFullPath, true, true) == COPY_OK)
493   Иначе
495     Вызывает UE_LOGF(LogScreenShotManager, Error, "Failed to move delta image to %ls", *ComparisonResult.ReportComparisonFilePath)
502 Если (ComparisonResult.ApprovedFilePath.Len())
505   Объявляет — FString ApprovedFileFullPath = *FPaths::Combine(ProjectDir, ComparisonResult.ApprovedFilePath);
507   Если (IFileManager::Get().Copy(*ComparisonResult.ReportApprovedFilePath, *ApprovedFileFullPath, true, true) == COPY_OK)
509     Вызывает IFileManager::Get().Copy(*FPaths::ChangeExtension(ComparisonResult.ReportApprovedFilePath, ".json"), *FPaths::ChangeExtension(ApprovedFileFullPath, ".json"), true, true)
511   Иначе
513     Вызывает UE_LOGF(LogScreenShotManager, Error, "Failed to copy approved image to %ls", *ComparisonResult.ReportApprovedFilePath)
519 Вызывает FPaths::MakePathRelativeTo(ComparisonResult.ReportApprovedFilePath, *ScreenshotResultsFolder)
520 Вызывает FPaths::MakePathRelativeTo(ComparisonResult.ReportIncomingFilePath, *ScreenshotResultsFolder)
521 Вызывает FPaths::MakePathRelativeTo(ComparisonResult.ReportComparisonFilePath, *ScreenshotResultsFolder)
524 Объявляет — FString Json;
525 Если ( FJsonObjectConverter::UStructToJsonObjectString(ComparisonResult, Json) )
527   Объявляет — FString ComparisonReportFile = FPaths::Combine(ReportPathOnDisk, TEXT("Report.json"));
528   Вызывает FFileHelper::SaveStringToFile(Json, *ComparisonReportFile, FFileHelper::EEncodingOptions::ForceUTF8WithoutBOM)
530   Вызывает UE_LOGF(LogScreenShotManager, Log, "Saved report to %ls", *ComparisonReportFile)
533 Возвращает ComparisonResult
```

<a id="sym-961097"></a>

## FScreenShotManager::ExportScreenshotComparisonResult

Source/Developer/ScreenShotComparisonTools/Private/ScreenShotManager.cpp, строка 537 · function

```
FScreenshotExportResult FScreenShotManager::ExportScreenshotComparisonResult(FString ScreenshotName,FString RootExportFolder,bool bOnlyGeneratedFiles)
```

AST · строки 537–572

```
539 Вызывает FPaths::NormalizeDirectoryName(RootExportFolder)
541 Если (RootExportFolder.IsEmpty())
543   Записывает в RootExportFolder значение GetDefaultExportDirectory()
546 Объявляет — FScreenshotExportResult Results;
547 Записывает в Results.Success значение false
548 Записывает в Results.ExportPath значение RootExportFolder
550 Объявляет — FString Destination = RootExportFolder / ScreenshotName;
551 Если (!IFileManager::Get().MakeDirectory(*Destination, /*Tree =*/true))
553   Возвращает Results
556 Объявляет — TArray<FString> Patterns;
557 Если (bOnlyGeneratedFiles)
559   Вызывает Patterns.Add(TEXT("Incoming.*"))
560   Вызывает Patterns.Add(TEXT("Delta.png"))
561   Вызывает Patterns.Add(TEXT("Report.json"))
563 Иначе
565   Вызывает Patterns.Add(TEXT("*"))
568 Вызывает CopyDirectory(Destination, ScreenshotResultsFolder / ScreenshotName, Patterns)
570 Записывает в Results.Success значение true
571 Возвращает Results
```

<a id="sym-961098"></a>

## FScreenShotManager::OpenComparisonReportsAsync

Source/Developer/ScreenShotComparisonTools/Private/ScreenShotManager.cpp, строка 574 · function

```
TFuture<TSharedPtr<TArray<FComparisonReport>>> FScreenShotManager::OpenComparisonReportsAsync(const FString & ImportPath)
```

AST · строки 574–659

```
576 Объявляет — FString PreprocessedImportPath(ImportPath);
577 Вызывает FPaths::NormalizeDirectoryName(PreprocessedImportPath)
578 Обновляет PreprocessedImportPath операцией += с TEXT("/")
580 Объявляет — TArray<FString> ComparisonReportPaths;
581 Вызывает IFileManager::Get().FindFilesRecursive(ComparisonReportPaths, *PreprocessedImportPath, TEXT("Report.json"), true, false, false)
585 Записывает в PendingComparisonReportPaths значение MakeShared<TArray<FString>>(MoveTemp(ComparisonReportPaths))
587 Возвращает Async(EAsyncExecution::ThreadPool, [this, ImportPathToUse = MoveTemp(PreprocessedImportPath), ReportPathsWPtr = PendingComparisonReportPaths.ToWeakPtr()]() -> TSharedPtr<TArray<FComparisonReport>> { int32 ReportPathsNum = 0; { TSharedPtr<TArray<FString>> ReportPathsSPtr = ReportPathsWPtr.Pin(); if (ReportPathsSPtr.IsValid()) { ReportPathsNum = ReportPathsSPtr->Num(); } else { // The reports paths list is outdated. Cancel the job with default return value. return nullptr; } } if (ReportPathsNum <= 0) { return nullptr; } TSharedPtr<TArray<FComparisonReport>> ComparisonReports = MakeShared<TArray<FComparisonReport>>(); ComparisonReports->Reserve(ReportPathsNum); for (int32 ReportPathIndex = 0; ReportPathIndex < ReportPathsNum; ++ReportPathIndex) { FString ReportPath; { TSharedPtr<TArray<FString>> ReportPathsSPtr = ReportPathsWPtr.Pin(); if (ReportPathsSPtr.IsValid()) { ReportPath = (*ReportPathsSPtr)[ReportPathIndex]; check(!ReportPath.IsEmpty()); } else { // The reports paths list is outdated. Cancel the job with default return value. return nullptr; } } FString JsonString; if (FFileHelper::LoadFileToString(JsonString, *ReportPath)) { TSharedRef<TJsonReader<>> JsonReader = TJsonReaderFactory<>::Create(JsonString); TSharedPtr<FJsonObject> JsonComparisonReport; if (!FJsonSerializer::Deserialize(JsonReader, JsonComparisonReport)) { return nullptr; } FImageComparisonResult ComparisonResult; ComparisonResult.SetInvalid(); if (FJsonObjectConverter::JsonObjectToUStruct(JsonComparisonReport.ToSharedRef(), &ComparisonResult, 0, 0)) { if (ComparisonResult.IsValid()) { FComparisonReport Report = FComparisonReport(ImportPathToUse, ReportPath); Report.SetComparisonResult(ComparisonResult); ComparisonReports->Add(Report); } else { UE_LOGF(LogScreenShotManager, Error, "Report %ls has invalid version '%d' (Current Version=%d)", *ReportPath, ComparisonResult.Version, int32(ComparisonResult.CurrentVersion)); } } } } return ComparisonReports; })
```

<a id="sym-961099"></a>

## FScreenShotManager::OpenComparisonReportsAsync::__anon4008d2270302

Source/Developer/ScreenShotComparisonTools/Private/ScreenShotManager.cpp, строка 588 · function

```
TSharedPtr<TArray<FComparisonReport>> FScreenShotManager::OpenComparisonReportsAsync::__anon4008d2270302()
```

Лямбда AST · строки 588–658

```
587 Захват лямбды — [this, ImportPathToUse = MoveTemp(PreprocessedImportPath), ReportPathsWPtr = PendingComparisonReportPaths.ToWeakPtr()]
589 Объявляет — int32 ReportPathsNum = 0;
591 Объявляет — TSharedPtr<TArray<FString>> ReportPathsSPtr = ReportPathsWPtr.Pin();
592 Если (ReportPathsSPtr.IsValid())
594   Записывает в ReportPathsNum значение ReportPathsSPtr->Num()
596 Иначе
599   Возвращает nullptr
603 Если (ReportPathsNum <= 0)
605   Возвращает nullptr
608 Объявляет — TSharedPtr<TArray<FComparisonReport>> ComparisonReports = MakeShared<TArray<FComparisonReport>>();
609 Вызывает ComparisonReports->Reserve(ReportPathsNum)
611 Цикл — for (int32 ReportPathIndex = 0; ReportPathIndex < ReportPathsNum; ++ReportPathIndex)
613   Объявляет — FString ReportPath;
615   Объявляет — TSharedPtr<TArray<FString>> ReportPathsSPtr = ReportPathsWPtr.Pin();
616   Если (ReportPathsSPtr.IsValid())
618     Записывает в ReportPath значение (*ReportPathsSPtr)[ReportPathIndex]
619     Вызывает check(!ReportPath.IsEmpty())
621   Иначе
624     Возвращает nullptr
628   Объявляет — FString JsonString;
629   Если (FFileHelper::LoadFileToString(JsonString, *ReportPath))
631     Объявляет — TSharedRef<TJsonReader<>> JsonReader = TJsonReaderFactory<>::Create(JsonString);
633     Объявляет — TSharedPtr<FJsonObject> JsonComparisonReport;
634     Если (!FJsonSerializer::Deserialize(JsonReader, JsonComparisonReport))
636       Возвращает nullptr
639     Объявляет — FImageComparisonResult ComparisonResult;
640     Вызывает ComparisonResult.SetInvalid()
641     Если (FJsonObjectConverter::JsonObjectToUStruct(JsonComparisonReport.ToSharedRef(), &ComparisonResult, 0, 0))
643       Если (ComparisonResult.IsValid())
645         Объявляет — FComparisonReport Report = FComparisonReport(ImportPathToUse, ReportPath);
646         Вызывает Report.SetComparisonResult(ComparisonResult)
647         Вызывает ComparisonReports->Add(Report)
649       Иначе
651         Вызывает UE_LOGF(LogScreenShotManager, Error, "Report %ls has invalid version '%d' (Current Version=%d)", *ReportPath, ComparisonResult.Version, int32(ComparisonResult.CurrentVersion))
657 Возвращает ComparisonReports
```

<a id="sym-961100"></a>

## FScreenShotManager::CompareImageSequence

Source/Developer/ScreenShotComparisonTools/Private/ScreenShotManager.cpp, строка 661 · function

```
TSharedPtr<FImageComparisonResult> FScreenShotManager::CompareImageSequence(const TMap<FString,FString> & Sequence,const FAutomationScreenshotMetadata & Metadata)
```

AST · строки 661–761

```
664 Перебор — for (const TPair<FString, FString>& Pair : Sequence)
666   Объявляет — const FString& OldImagePath = Pair.Key;
667   Объявляет — const FString& NewImagePath = Pair.Value;
670   Объявляет — FString DeltaPath = FPaths::ChangeExtension(NewImagePath, TEXT(""));
671   Объявляет — FString OldExtension = FPaths::GetExtension(NewImagePath, true);
672   Обновляет DeltaPath операцией += с TEXT("_Delta") + OldExtension
675   Объявляет — const FImageTolerance DefaultTolerance = FImageTolerance::DefaultIgnoreLess;
676   Объявляет — FImageComparer Comparer;
677   Объявляет — FImageTolerance Tolerance = DefaultTolerance;
679   Если (Metadata.bHasComparisonRules)
681     Записывает в Tolerance.Red значение Metadata.ToleranceRed
682     Записывает в Tolerance.Green значение Metadata.ToleranceGreen
683     Записывает в Tolerance.Blue значение Metadata.ToleranceBlue
684     Записывает в Tolerance.Alpha значение Metadata.ToleranceAlpha
685     Записывает в Tolerance.MinBrightness значение Metadata.ToleranceMinBrightness
686     Записывает в Tolerance.MaxBrightness значение Metadata.ToleranceMaxBrightness
687     Записывает в Tolerance.IgnoreAntiAliasing значение Metadata.bIgnoreAntiAliasing
688     Записывает в Tolerance.IgnoreColors значение Metadata.bIgnoreColors
689     Записывает в Tolerance.MaximumLocalError значение Metadata.MaximumLocalError
690     Записывает в Tolerance.MaximumGlobalError значение Metadata.MaximumGlobalError
693   Объявляет — FImageComparisonResult ComparisonResult = Comparer.Compare(OldImagePath, NewImagePath, Tolerance, DeltaPath);
695   Если (!ComparisonResult.AreSimilar())
697     Записывает в ComparisonResult.SourcePlatform значение Metadata.Platform
698     Записывает в ComparisonResult.SourceRHI значение Metadata.Rhi
699     Записывает в ComparisonResult.IdealApprovedFolderPath значение GetIdealApprovedFolderForImage(Metadata)
699     Операция — ;
700     Записывает в ComparisonResult.ScreenshotPath значение GetPathComponentForTestImages(Metadata, true)
701     Объявляет — FString ReportPathOnDisk = FPaths::Combine(ScreenshotResultsFolder, GetPathComponentForTestImages(Metadata, true), Metadata.Platform, GetPathComponentForRHI(Metadata), TEXT("/"));
703     Записывает в ComparisonResult.ReportApprovedFilePath значение FPaths::Combine(ReportPathOnDisk, TEXT("Approved.png"))
704     Записывает в ComparisonResult.ReportIncomingFilePath значение FPaths::Combine(ReportPathOnDisk, TEXT("Incoming.png"))
705     Записывает в ComparisonResult.ReportComparisonFilePath значение FPaths::Combine(ReportPathOnDisk, TEXT("Delta.png"))
707     Объявляет — TArray<TPair<FString, FString>> FilesToCopy;
708     Вызывает FilesToCopy.Emplace(ComparisonResult.ApprovedFilePath, FPaths::ConvertRelativePathToFull(ComparisonResult.ReportApprovedFilePath))
709     Вызывает FilesToCopy.Emplace(ComparisonResult.IncomingFilePath, FPaths::ConvertRelativePathToFull(ComparisonResult.ReportIncomingFilePath))
710     Вызывает FilesToCopy.Emplace(ComparisonResult.ComparisonFilePath, FPaths::ConvertRelativePathToFull(ComparisonResult.ReportComparisonFilePath))
712     Вызывает ParallelFor(FilesToCopy.Num(), [&](int32 Index) { const TPair<FString, FString>& FilePathPair = FilesToCopy[Index]; IFileManager::Get().Copy(*FilePathPair.Value, *FilePathPair.Key, true, true); })
718     Вызывает FPaths::MakePathRelativeTo(ComparisonResult.ReportApprovedFilePath, *ScreenshotResultsFolder)
719     Вызывает FPaths::MakePathRelativeTo(ComparisonResult.ReportIncomingFilePath, *ScreenshotResultsFolder)
720     Вызывает FPaths::MakePathRelativeTo(ComparisonResult.ReportComparisonFilePath, *ScreenshotResultsFolder)
721     Вызывает FPaths::MakePathRelativeTo(ComparisonResult.IncomingFilePath, *FPaths::ProjectDir())
722     Вызывает FPaths::MakePathRelativeTo(ComparisonResult.IdealApprovedFolderPath, *FPaths::ProjectDir())
724     Если (!ComparisonResult.ApprovedFilePath.IsEmpty())
726       Вызывает FPaths::MakePathRelativeTo(ComparisonResult.ApprovedFilePath, *FPaths::ProjectDir())
728     Если (!ComparisonResult.ComparisonFilePath.IsEmpty())
730       Вызывает FPaths::MakePathRelativeTo(ComparisonResult.ComparisonFilePath, *FPaths::ProjectDir())
733     Если (ComparisonResult.ErrorMessage.IsEmpty())
735       Записывает в ComparisonResult.ErrorMessage значение FText::Format( LOCTEXT("CompareImageSequenceError", "Frame '{0}' is not similar to Ground Truth"), FText::FromString(FPaths::GetBaseFilename(ComparisonResult.ApprovedFilePath)) )
742     Объявляет — FString Json;
743     Если (FJsonObjectConverter::UStructToJsonObjectString(ComparisonResult, Json))
745       Объявляет — FString ComparisonReportFile = FPaths::Combine(ReportPathOnDisk, TEXT("Report.json"));
746       Вызывает FFileHelper::SaveStringToFile(Json, *ComparisonReportFile, FFileHelper::EEncodingOptions::ForceUTF8WithoutBOM)
748       Вызывает UE_LOGF(LogScreenShotManager, Log, "Saved report to %ls", *ComparisonReportFile)
750     Если (FJsonObjectConverter::UStructToJsonObjectString(Metadata, Json))
752       Объявляет — FString MetadataPath = FPaths::Combine(ReportPathOnDisk, TEXT("Incoming.json"));
753       Вызывает FFileHelper::SaveStringToFile(Json, *MetadataPath, FFileHelper::EEncodingOptions::ForceUTF8WithoutBOM)
756     Возвращает MakeShareable(new FImageComparisonResult(ComparisonResult))
760 Возвращает nullptr
```

<a id="sym-961101"></a>

## FScreenShotManager::CompareImageSequence::__anon4008d2270402

Source/Developer/ScreenShotComparisonTools/Private/ScreenShotManager.cpp, строка 713 · function

```
FScreenShotManager::CompareImageSequence::__anon4008d2270402(int32 Index)
```

Лямбда AST · строки 713–716

```
712 Захват лямбды — [&]
714 Объявляет — const TPair<FString, FString>& FilePathPair = FilesToCopy[Index];
715 Вызывает IFileManager::Get().Copy(*FilePathPair.Value, *FilePathPair.Key, true, true)
```

<a id="sym-961102"></a>

## FScreenShotManager::NotifyAutomationTestFrameworkOfImageComparison

Source/Developer/ScreenShotComparisonTools/Private/ScreenShotManager.cpp, строка 763 · function

```
void FScreenShotManager::NotifyAutomationTestFrameworkOfImageComparison(const FImageComparisonResult & ComparisonResult)
```

AST · строки 763–783

```
765 Объявляет — FAutomationScreenshotCompareResults Results( FGuid::NewGuid(), ComparisonResult.ErrorMessage.ToString(), ComparisonResult.MaxLocalDifference, ComparisonResult.GlobalDifference, ComparisonResult.IsNew(), ComparisonResult.AreSimilar(), ComparisonResult.IncomingFilePath, ComparisonResult.ReportComparisonFilePath, ComparisonResult.ReportApprovedFilePath, ComparisonResult.ReportIncomingFilePath, ComparisonResult.ScreenshotPath );
778 Вызывает FAutomationTestFramework::Get().NotifyScreenshotComparisonReport(Results)
779 Если (FAutomationTestBase* CurrentTest = FAutomationTestFramework::Get().GetCurrentTest())
781   Вызывает CurrentTest->AddEvent(Results.ToAutomationEvent())
```

<a id="sym-961103"></a>

## FScreenShotManager::GetDefaultExportDirectory

Source/Developer/ScreenShotComparisonTools/Private/ScreenShotManager.cpp, строка 785 · function

```
FString FScreenShotManager::GetDefaultExportDirectory() const
```

AST · строки 785–788

```
787 Возвращает FPaths::Combine(FPaths::ProjectSavedDir(),TEXT("Exported/imageCompare"))
```

<a id="sym-961104"></a>

## FScreenShotManager::CopyDirectory

Source/Developer/ScreenShotComparisonTools/Private/ScreenShotManager.cpp, строка 790 · function

```
void FScreenShotManager::CopyDirectory(const FString & DestDir,const FString & SrcDir,const TArray<FString> Patterns)
```

AST · строки 790–807

```
792 Объявляет — TArray<FString> FilesToCopy;
794 Объявляет — FString AbsoluteSrcDir = FPaths::ConvertRelativePathToFull(SrcDir);
796 Перебор — for (auto& Pattern : Patterns)
798   Вызывает IFileManager::Get().FindFilesRecursive(FilesToCopy, *AbsoluteSrcDir, *Pattern, /*Files=*/true, /*Directories=*/false, /*bClearFileNames=*/false )
801 Вызывает ParallelFor(FilesToCopy.Num(), [&](int32 Index) { const FString& SourceFilePath = FilesToCopy[Index]; FString DestFilePath = FPaths::Combine(DestDir, SourceFilePath.RightChop(AbsoluteSrcDir.Len())); IFileManager::Get().Copy(*DestFilePath, *SourceFilePath, true, true); })
```

<a id="sym-961105"></a>

## FScreenShotManager::CopyDirectory::__anon4008d2270502

Source/Developer/ScreenShotComparisonTools/Private/ScreenShotManager.cpp, строка 802 · function

```
FScreenShotManager::CopyDirectory::__anon4008d2270502(int32 Index)
```

Лямбда AST · строки 802–806

```
801 Захват лямбды — [&]
803 Объявляет — const FString& SourceFilePath = FilesToCopy[Index];
804 Объявляет — FString DestFilePath = FPaths::Combine(DestDir, SourceFilePath.RightChop(AbsoluteSrcDir.Len()));
805 Вызывает IFileManager::Get().Copy(*DestFilePath, *SourceFilePath, true, true)
```

<a id="sym-961106"></a>

## FScreenShotManager::BuildFallbackPlatformsListFromConfig

Source/Developer/ScreenShotComparisonTools/Private/ScreenShotManager.cpp, строка 809 · function

```
void FScreenShotManager::BuildFallbackPlatformsListFromConfig()
```

AST · строки 809–893

```
811 Вызывает FallbackPlatforms.Empty()
813 Объявляет — const UScreenShotComparisonSettings* ScreenshotSettings = GetDefault<UScreenShotComparisonSettings>();
814 Объявляет — TSet<FScreenshotFallbackEntry> ScreenshotFallbackPlatforms(ScreenshotSettings->ScreenshotFallbackPlatforms);
815 Ветка препроцессора — #if WITH_EDITOR
816   Вызывает ScreenshotFallbackPlatforms.Append(UScreenShotComparisonSettings::GetAllPlatformSettings())
819 Если (ScreenshotFallbackPlatforms.Num() > 0)
821   Перебор — for (const FScreenshotFallbackEntry& Entry : ScreenshotFallbackPlatforms)
823     Объявляет — FString Parent = Entry.Parent;
824     Объявляет — FString Child = Entry.Child;
826     Если (Parent.StartsWith(TEXT("/")))
828       Вызывает UE_LOGF(LogScreenShotManager, Warning, "Fallback parent is malformed and has a leading '/'. This will be stripped but please correct. '%ls'", *Parent)
829       Записывает в Parent значение Parent.RightChop(1)
833     Если (Child.StartsWith(TEXT("/")))
835       Вызывает UE_LOGF(LogScreenShotManager, Warning, "Fallback child is malformed and has a leading '/'. This will be stripped but please correct. '%ls'", *Child)
836       Записывает в Child значение Child.RightChop(1)
839     Объявляет — FString& ParentValue = FallbackPlatforms.FindOrAdd(Child);
840     Записывает в ParentValue значение Parent
845 Если (GConfig)
847   Перебор — for (const FString& ConfigFilename : GConfig->GetFilenames())
849     Объявляет — const FConfigSection* FallbackSection = GConfig->GetSection(TEXT("AutomationTestFallbackHierarchy"), false, ConfigFilename);
850     Если (FallbackSection)
852       Вызывает UE_LOGF(LogScreenShotManager, Warning, "Please move FallbackPlatform entries in [AutomationTestFallbackHierarchy] to +ScreenshotFallbackPlatforms= under[/Script/ScreenShotComparisonTools.ScreenShotComparisonSettings] in DefaultEngine.ini")
855       Цикл — for (FConfigSection::TConstIterator Section(*FallbackSection); Section; ++Section)
857         Если (Section.Key() == TEXT("FallbackPlatform"))
859           Объявляет — FString FallbackValue = Section.Value().GetValue();
860           Объявляет — FString Child, Parent;
861           Объявляет — bool bSuccess = false;
863           Если (FParse::Value(*FallbackValue, TEXT("Child="), Child, true) && FParse::Value(*FallbackValue, TEXT("Parent="), Parent, true))
865             Если (Parent.StartsWith(TEXT("/")))
867               Вызывает UE_LOGF(LogScreenShotManager, Warning, "Fallback parent is malformed and has a leading '/'. This will be stripped but please correct. '%ls'", *Parent)
868               Записывает в Parent значение Parent.RightChop(1)
872             Если (Child.StartsWith(TEXT("/")))
874               Вызывает UE_LOGF(LogScreenShotManager, Warning, "Fallback child is malformed and has a leading '/'. This will be stripped but please correct. '%ls'", *Child)
875               Записывает в Child значение Child.RightChop(1)
879             Объявляет — FString& Fallback = FallbackPlatforms.FindOrAdd(Child);
880             Записывает в Fallback значение Parent
881             Записывает в bSuccess значение true
884           Если (!bSuccess)
886             Вызывает UE_LOGF(LogScreenShotManager, Error, "Invalid fallback platform definition: '%ls'", *FallbackValue)
```

<a id="sym-961107"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Developer/ScreenShotComparisonTools/Private/ScreenShotManager.h, строка 15 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogScreenShotManager,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-961108"></a>

## FScreenShotManager::FScreenShotManager

Source/Developer/ScreenShotComparisonTools/Private/ScreenShotManager.h, строка 38 · prototype

```
FScreenShotManager::FScreenShotManager()
```

[Разбор связанной реализации](symbols-0962.md#sym-961085)

Комментарий исходника

```
Creates and initializes a new instance.
```

<a id="sym-961109"></a>

## FScreenShotManager::~FScreenShotManager

Source/Developer/ScreenShotComparisonTools/Private/ScreenShotManager.h, строка 40 · prototype

```
FScreenShotManager::~FScreenShotManager()
```

[Разбор связанной реализации](symbols-0962.md#sym-961086)

<a id="sym-961110"></a>

## FScreenShotManager::CompareScreenshotAsync

Source/Developer/ScreenShotComparisonTools/Private/ScreenShotManager.h, строка 46 · prototype

```
TFuture<FImageComparisonResult> FScreenShotManager::CompareScreenshotAsync(const FString & IncomingPath,const FAutomationScreenshotMetadata & MetaData,const EScreenShotCompareOptions Options)
```

[Разбор связанной реализации](symbols-0962.md#sym-961094)

<a id="sym-961111"></a>

## FScreenShotManager::ExportScreenshotComparisonResult

Source/Developer/ScreenShotComparisonTools/Private/ScreenShotManager.h, строка 48 · prototype

```
FScreenshotExportResult FScreenShotManager::ExportScreenshotComparisonResult(FString ScreenshotName,FString ExportPath=TEXT (""),bool bOnlyGeneratedFiles=false)
```

[Разбор связанной реализации](symbols-0962.md#sym-961097)

<a id="sym-961112"></a>

## FScreenShotManager::OpenComparisonReportsAsync

Source/Developer/ScreenShotComparisonTools/Private/ScreenShotManager.h, строка 50 · prototype

```
TFuture<TSharedPtr<TArray<FComparisonReport>>> FScreenShotManager::OpenComparisonReportsAsync(const FString & ImportPath)
```

[Разбор связанной реализации](symbols-0962.md#sym-961098)

<a id="sym-961113"></a>

## FScreenShotManager::GetIdealApprovedFolderForImage

Source/Developer/ScreenShotComparisonTools/Private/ScreenShotManager.h, строка 52 · prototype

```
FString FScreenShotManager::GetIdealApprovedFolderForImage(const FAutomationScreenshotMetadata & MetaData) const
```

[Разбор связанной реализации](symbols-0962.md#sym-961091)

<a id="sym-961114"></a>

## FScreenShotManager::FindApprovedFiles

Source/Developer/ScreenShotComparisonTools/Private/ScreenShotManager.h, строка 54 · prototype

```
TArray<FString> FScreenShotManager::FindApprovedFiles(const FAutomationScreenshotMetadata & IncomingMetaData,const FString & FilePattern) const
```

[Разбор связанной реализации](symbols-0962.md#sym-961092)

<a id="sym-961115"></a>

## FScreenShotManager::CompareImageSequence

Source/Developer/ScreenShotComparisonTools/Private/ScreenShotManager.h, строка 56 · prototype

```
TSharedPtr<FImageComparisonResult> FScreenShotManager::CompareImageSequence(const TMap<FString,FString> & Sequence,const FAutomationScreenshotMetadata & Metadata)
```

[Разбор связанной реализации](symbols-0962.md#sym-961100)

<a id="sym-961116"></a>

## FScreenShotManager::NotifyAutomationTestFrameworkOfImageComparison

Source/Developer/ScreenShotComparisonTools/Private/ScreenShotManager.h, строка 58 · prototype

```
void FScreenShotManager::NotifyAutomationTestFrameworkOfImageComparison(const FImageComparisonResult & Result)
```

[Разбор связанной реализации](symbols-0962.md#sym-961102)

<a id="sym-961117"></a>

## FScreenShotManager::GetPathComponentForRHI

Source/Developer/ScreenShotComparisonTools/Private/ScreenShotManager.h, строка 64 · prototype

```
FString FScreenShotManager::GetPathComponentForRHI(const FAutomationScreenshotMetadata & MetaData) const
```

[Разбор связанной реализации](symbols-0962.md#sym-961087)

<a id="sym-961118"></a>

## FScreenShotManager::GetPathComponentForPlatformAndRHI

Source/Developer/ScreenShotComparisonTools/Private/ScreenShotManager.h, строка 65 · prototype

```
FString FScreenShotManager::GetPathComponentForPlatformAndRHI(const FAutomationScreenshotMetadata & MetaData) const
```

[Разбор связанной реализации](symbols-0962.md#sym-961088)

<a id="sym-961119"></a>

## FScreenShotManager::GetPathComponentForTestImages

Source/Developer/ScreenShotComparisonTools/Private/ScreenShotManager.h, строка 66 · prototype

```
FString FScreenShotManager::GetPathComponentForTestImages(const FAutomationScreenshotMetadata & MetaData,bool bIncludeVariantName) const
```

[Разбор связанной реализации](symbols-0962.md#sym-961089)

<a id="sym-961120"></a>

## FScreenShotManager::GetApprovedFolderForImageWithOptions

Source/Developer/ScreenShotComparisonTools/Private/ScreenShotManager.h, строка 69 · prototype

```
FString FScreenShotManager::GetApprovedFolderForImageWithOptions(const FAutomationScreenshotMetadata & MetaData,EApprovedFolderOptions InOptions) const
```

[Разбор связанной реализации](symbols-0962.md#sym-961090)

<a id="sym-961121"></a>

## FScreenShotManager::GetDefaultExportDirectory

Source/Developer/ScreenShotComparisonTools/Private/ScreenShotManager.h, строка 71 · prototype

```
FString FScreenShotManager::GetDefaultExportDirectory() const
```

[Разбор связанной реализации](symbols-0962.md#sym-961103)

<a id="sym-961122"></a>

## FScreenShotManager::CompareScreenshot

Source/Developer/ScreenShotComparisonTools/Private/ScreenShotManager.h, строка 73 · prototype

```
FImageComparisonResult FScreenShotManager::CompareScreenshot(const FString & IncomingPath,const FAutomationScreenshotMetadata & MetaData,const EScreenShotCompareOptions Options)
```

[Разбор связанной реализации](symbols-0962.md#sym-961096)

<a id="sym-961123"></a>

## FScreenShotManager::CopyDirectory

Source/Developer/ScreenShotComparisonTools/Private/ScreenShotManager.h, строка 75 · prototype

```
void FScreenShotManager::CopyDirectory(const FString & DestDir,const FString & SrcDir,const TArray<FString> Patterns)
```

[Разбор связанной реализации](symbols-0962.md#sym-961104)

<a id="sym-961124"></a>

## FScreenShotManager::BuildFallbackPlatformsListFromConfig

Source/Developer/ScreenShotComparisonTools/Private/ScreenShotManager.h, строка 77 · prototype

```
void FScreenShotManager::BuildFallbackPlatformsListFromConfig()
```

[Разбор связанной реализации](symbols-0962.md#sym-961106)

<a id="sym-961125"></a>

## operator |

Source/Developer/ScreenShotComparisonTools/Private/ScreenShotManager.h, строка 90 · function

```
FScreenShotManager::EApprovedFolderOptions operator |(FScreenShotManager::EApprovedFolderOptions lhs,FScreenShotManager::EApprovedFolderOptions rhs)
```

AST · строки 90–93

```
92 Возвращает static_cast<FScreenShotManager::EApprovedFolderOptions>(static_cast<int8>(lhs) | static_cast<int8>(rhs))
```

<a id="sym-961126"></a>

## operator &

Source/Developer/ScreenShotComparisonTools/Private/ScreenShotManager.h, строка 95 · function

```
bool operator &(FScreenShotManager::EApprovedFolderOptions & lhs,FScreenShotManager::EApprovedFolderOptions rhs)
```

AST · строки 95–98

```
97 Возвращает (static_cast<int8>(lhs) & static_cast<int8>(rhs)) != 0
```

<a id="sym-961127"></a>

## FScreenShotToolsModule::GetScreenShotManager

Source/Developer/ScreenShotComparisonTools/Private/ScreenShotToolsModule.cpp, строка 23 · function

```
IScreenShotManagerPtr FScreenShotToolsModule::GetScreenShotManager()
```

AST · строки 23–26

```
25 Возвращает ScreenShotManager
```

<a id="sym-961128"></a>

## FScreenShotToolsModule::ShutdownModule

Source/Developer/ScreenShotComparisonTools/Private/ScreenShotToolsModule.cpp, строка 35 · function

```
void FScreenShotToolsModule::ShutdownModule()
```

Передаёт управление ScreenShotManager.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 35–38

```
37 Вызывает ScreenShotManager.Reset()
```

<a id="sym-961129"></a>

## FScreenShotToolsModule::StartupModule

Source/Developer/ScreenShotComparisonTools/Private/ScreenShotToolsModule.cpp, строка 43 · function

```
void FScreenShotToolsModule::StartupModule()
```

AST · строки 43–50

```
46 Если (!ScreenShotManager.IsValid())
48   Записывает в ScreenShotManager значение MakeShareable(new FScreenShotManager())
```

<a id="sym-961130"></a>

## IMPLEMENT_MODULE

Source/Developer/ScreenShotComparisonTools/Private/ScreenShotToolsModule.cpp, строка 59 · prototype

```
IMPLEMENT_MODULE(FScreenShotToolsModule,ScreenShotComparisonTools)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-961131"></a>

## UScreenShotComparisonSettings::UScreenShotComparisonSettings

Source/Developer/ScreenShotComparisonTools/Private/ScreenshotComparisonSettings.cpp, строка 11 · function

```
UScreenShotComparisonSettings::UScreenShotComparisonSettings(const FObjectInitializer & ObjectInitializer)
```

AST · строки 11–15

```
12 Инициализирует — : Super(ObjectInitializer)
13 Пустое тело функции.
```

<a id="sym-961132"></a>

## UScreenShotComparisonSettings::LoadSettings

Source/Developer/ScreenShotComparisonTools/Private/ScreenshotComparisonSettings.cpp, строка 17 · function

```
void UScreenShotComparisonSettings::LoadSettings()
```

AST · строки 17–21

```
19 Вызывает ScreenshotFallbackPlatforms.Empty()
20 Вызывает UObject::LoadConfig(GetClass())
```

<a id="sym-961133"></a>

## UScreenShotComparisonSettings::Create

Source/Developer/ScreenShotComparisonTools/Private/ScreenshotComparisonSettings.cpp, строка 23 · function

```
UScreenShotComparisonSettings * UScreenShotComparisonSettings::Create(const FString & PlatformName)
```

AST · строки 23–28

```
25 Объявляет — UScreenShotComparisonSettings* Settings = NewObject<UScreenShotComparisonSettings>();
26 Вызывает Settings->SetPlatform(PlatformName)
27 Возвращает Settings
```

<a id="sym-961134"></a>

## UScreenShotComparisonSettings::GetConfigOverridePlatform

Source/Developer/ScreenShotComparisonTools/Private/ScreenshotComparisonSettings.cpp, строка 30 · function

```
const TCHAR * UScreenShotComparisonSettings::GetConfigOverridePlatform() const
```

AST · строки 30–33

```
32 Возвращает *Platform
```

<a id="sym-961135"></a>

## UScreenShotComparisonSettings::GetPlatformName

Source/Developer/ScreenShotComparisonTools/Private/ScreenshotComparisonSettings.cpp, строка 35 · function

```
const FString & UScreenShotComparisonSettings::GetPlatformName() const
```

Границы Ctags · строки 35–38

```
37 Возвращает Platform
```

<a id="sym-961136"></a>

## UScreenShotComparisonSettings::SetPlatform

Source/Developer/ScreenShotComparisonTools/Private/ScreenshotComparisonSettings.cpp, строка 40 · function

```
void UScreenShotComparisonSettings::SetPlatform(const FString & PlatformName)
```

AST · строки 40–44

```
42 Записывает в Platform значение PlatformName
43 Вызывает LoadSettings()
```

<a id="sym-961137"></a>

## UScreenShotComparisonSettings::GetAllPlatformSettings

Source/Developer/ScreenShotComparisonTools/Private/ScreenshotComparisonSettings.cpp, строка 47 · function

```
const TSet<FScreenshotFallbackEntry> & UScreenShotComparisonSettings::GetAllPlatformSettings()
```

Границы Ctags · строки 47–71

```
49 Объявляет — static TOptional<TSet<FScreenshotFallbackEntry>> ScreenshotFallbackEntries;
51 Если (!ScreenshotFallbackEntries.IsSet())
53   Вызывает ScreenshotFallbackEntries.Emplace()
55   Перебор — for (const auto& Pair : FDataDrivenPlatformInfoRegistry::GetAllPlatformInfos())
57     Если (Pair.Value.bIsFakePlatform || Pair.Value.bEnabledForUse == false)
59       Переходит к следующей итерации — continue;
62     Объявляет — FString PlatformName = Pair.Key.ToString();
63     Объявляет — UScreenShotComparisonSettings* Settings (UScreenShotComparisonSettings::Create(PlatformName));
64     Вызывает check(nullptr != Settings)
66     Вызывает ScreenshotFallbackEntries->Append(Settings->ScreenshotFallbackPlatforms)
70 Возвращает ScreenshotFallbackEntries.GetValue()
```

<a id="sym-961138"></a>

## FImageTolerance::GENERATED_USTRUCT_BODY

Source/Developer/ScreenShotComparisonTools/Public/ImageComparer.h, строка 30 · prototype

```
FImageTolerance::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-961139"></a>

## FImageTolerance::FImageTolerance

Source/Developer/ScreenShotComparisonTools/Public/ImageComparer.h, строка 64 · function

```
FImageTolerance::FImageTolerance()
```

AST · строки 64–76

```
65 Инициализирует — : Red(0) , Green(0) , Blue(0) , Alpha(0) , MinBrightness(0) , MaxBrightness(255) , IgnoreAntiAliasing(false) , IgnoreColors(false) , MaximumLocalError(0.0f) , MaximumGlobalError(0.0f)
75 Пустое тело функции.
```

<a id="sym-961140"></a>

## FImageTolerance::FImageTolerance

Source/Developer/ScreenShotComparisonTools/Public/ImageComparer.h, строка 78 · function

```
FImageTolerance::FImageTolerance(uint8 R,uint8 G,uint8 B,uint8 A,uint8 InMinBrightness,uint8 InMaxBrightness,bool InIgnoreAntiAliasing,bool InIgnoreColors,float InMaximumLocalError,float InMaximumGlobalError)
```

AST · строки 78–90

```
79 Инициализирует — : Red(R) , Green(G) , Blue(B) , Alpha(A) , MinBrightness(InMinBrightness) , MaxBrightness(InMaxBrightness) , IgnoreAntiAliasing(InIgnoreAntiAliasing) , IgnoreColors(InIgnoreColors) , MaximumLocalError(InMaximumLocalError) , MaximumGlobalError(InMaximumGlobalError)
89 Пустое тело функции.
```

<a id="sym-961141"></a>

## GetImageToleranceForPreset

Source/Developer/ScreenShotComparisonTools/Public/ImageComparer.h, строка 109 · function

```
FImageTolerance GetImageToleranceForPreset(EImageTolerancePreset Preset,FImageTolerance CustomTolerance)
```

AST · строки 109–123

```
111 Выбор ветви — switch (Preset)
113   Ветка EImageTolerancePreset::IgnoreNothing
113     Возвращает FImageTolerance::DefaultIgnoreNothing
114   Ветка EImageTolerancePreset::IgnoreLess
114     Возвращает FImageTolerance::DefaultIgnoreLess
115   Ветка EImageTolerancePreset::IgnoreAntiAliasing
115     Возвращает FImageTolerance::DefaultIgnoreAntiAliasing
116   Ветка EImageTolerancePreset::IgnoreColors
116     Возвращает FImageTolerance::DefaultIgnoreColors
117   Ветка EImageTolerancePreset::Custom
117     Возвращает CustomTolerance
118   Ветка default
119     Вызывает check(0)
122 Возвращает FImageTolerance()
```

<a id="sym-961142"></a>

## FPixelOperations::GetLuminance

Source/Developer/ScreenShotComparisonTools/Public/ImageComparer.h, строка 130 · function

```
double FPixelOperations::GetLuminance(const FColor & Color)
```

AST · строки 130–134

```
133 Возвращает (0.2126 * Color.R + 0.7152 * Color.G + 0.0722 * Color.B) * (Color.A / 255.0)
```

<a id="sym-961143"></a>

## FPixelOperations::IsBrightnessSimilar

Source/Developer/ScreenShotComparisonTools/Public/ImageComparer.h, строка 136 · function

```
bool FPixelOperations::IsBrightnessSimilar(const FColor & ColorA,const FColor & ColorB,const FImageTolerance & Tolerance)
```

AST · строки 136–145

```
138 Объявляет — const bool AlphaSimilar = FMath::IsNearlyEqual((float)ColorA.A, ColorB.A, Tolerance.Alpha);
140 Объявляет — const double BrightnessA = FPixelOperations::GetLuminance(ColorA);
141 Объявляет — const double BrightnessB = FPixelOperations::GetLuminance(ColorB);
142 Объявляет — const bool BrightnessSimilar = FMath::IsNearlyEqual(BrightnessA, BrightnessB, Tolerance.MinBrightness);
144 Возвращает BrightnessSimilar && AlphaSimilar
```

<a id="sym-961144"></a>

## FPixelOperations::IsRGBSame

Source/Developer/ScreenShotComparisonTools/Public/ImageComparer.h, строка 147 · function

```
bool FPixelOperations::IsRGBSame(const FColor & ColorA,const FColor & ColorB)
```

AST · строки 147–152

```
149 Возвращает ColorA.R == ColorB.R && ColorA.G == ColorB.G && ColorA.B == ColorB.B
```

<a id="sym-961145"></a>

## FPixelOperations::IsRGBSimilar

Source/Developer/ScreenShotComparisonTools/Public/ImageComparer.h, строка 154 · function

```
bool FPixelOperations::IsRGBSimilar(const FColor & ColorA,const FColor & ColorB,const FImageTolerance & Tolerance)
```

AST · строки 154–162

```
156 Объявляет — const bool RedSimilar = FMath::IsNearlyEqual((float)ColorA.R, ColorB.R, Tolerance.Red);
157 Объявляет — const bool GreenSimilar = FMath::IsNearlyEqual((float)ColorA.G, ColorB.G, Tolerance.Green);
158 Объявляет — const bool BlueSimilar = FMath::IsNearlyEqual((float)ColorA.B, ColorB.B, Tolerance.Blue);
159 Объявляет — const bool AlphaSimilar = FMath::IsNearlyEqual((float)ColorA.A, ColorB.A, Tolerance.Alpha);
161 Возвращает RedSimilar && GreenSimilar && BlueSimilar && AlphaSimilar
```

<a id="sym-961146"></a>

## FPixelOperations::IsContrasting

Source/Developer/ScreenShotComparisonTools/Public/ImageComparer.h, строка 164 · function

```
bool FPixelOperations::IsContrasting(const FColor & ColorA,const FColor & ColorB,const FImageTolerance & Tolerance)
```

AST · строки 164–170

```
166 Объявляет — const double BrightnessA = FPixelOperations::GetLuminance(ColorA);
167 Объявляет — const double BrightnessB = FPixelOperations::GetLuminance(ColorB);
169 Возвращает FMath::Abs(BrightnessA - BrightnessB) > Tolerance.MaxBrightness
```

<a id="sym-961147"></a>

## FPixelOperations::GetHue

Source/Developer/ScreenShotComparisonTools/Public/ImageComparer.h, строка 172 · prototype

```
float FPixelOperations::GetHue(const FColor & Color)
```

[Разбор связанной реализации](symbols-0962.md#sym-961073)

<a id="sym-961148"></a>

## FPixelOperations::IsAntialiased

Source/Developer/ScreenShotComparisonTools/Public/ImageComparer.h, строка 174 · prototype

```
bool FPixelOperations::IsAntialiased(const FColor & SourcePixel,const FComparableImage * Image,int32 X,int32 Y,const FImageTolerance & Tolerance)
```

[Разбор связанной реализации](symbols-0962.md#sym-961074)

<a id="sym-961149"></a>

## FComparableImage::FComparableImage

Source/Developer/ScreenShotComparisonTools/Public/ImageComparer.h, строка 187 · function

```
FComparableImage::FComparableImage()
```

AST · строки 187–189

```
188 Пустое тело функции.
```

<a id="sym-961150"></a>

## FComparableImage::CanGetPixel

Source/Developer/ScreenShotComparisonTools/Public/ImageComparer.h, строка 191 · function

```
bool FComparableImage::CanGetPixel(int32 X,int32 Y) const
```

AST · строки 191–194

```
193 Возвращает X >= 0 && Y >= 0 && X < Width && Y < Height
```

<a id="sym-961151"></a>

## FComparableImage::GetPixel

Source/Developer/ScreenShotComparisonTools/Public/ImageComparer.h, строка 196 · function

```
FColor FComparableImage::GetPixel(int32 X,int32 Y) const
```

AST · строки 196–206

```
198 Объявляет — int64 Offset = ( (int64)Y * Width + X ) * 4;
199 Вызывает check(Offset < ( (int64)Width * Height * 4 ))
201 Возвращает FColor( Bytes[Offset], Bytes[Offset + 1], Bytes[Offset + 2], Bytes[Offset + 3])
```

<a id="sym-961152"></a>

## FComparableImage::LoadFile

Source/Developer/ScreenShotComparisonTools/Public/ImageComparer.h, строка 216 · prototype

```
UE_API bool FComparableImage::LoadFile(const FString & ImagePath,FText & OutError)
```

[Разбор связанной реализации](symbols-0962.md#sym-961076)

Комментарий исходника

```
Populate image by loading an file

@param ImagePath Path for the image file to load
@param OutError Contains the error message if load fails

@return true if success
```

<a id="sym-961153"></a>

## FComparableImage::LoadCompressedData

Source/Developer/ScreenShotComparisonTools/Public/ImageComparer.h, строка 228 · prototype

```
UE_API bool FComparableImage::LoadCompressedData(const void * CompressedData,int64 CompressedSize,const FString & ImageExtension,FText & OutError)
```

[Разбор связанной реализации](symbols-0962.md#sym-961077)

Комментарий исходника

```
Populate image by loading compressed data

@param CompressedData The memory address of the start of the compressed data.
@param CompressedSize The size of the compressed data parsed.
@param ImageExtension File extension of the image format
@param OutError Contains the error message if load fails

@return true if success
```

<a id="sym-961154"></a>

## FImageComparisonResult::FImageComparisonResult

Source/Developer/ScreenShotComparisonTools/Public/ImageComparer.h, строка 360 · function

```
FImageComparisonResult::FImageComparisonResult()
```

AST · строки 360–368

```
361 Инициализирует — : CreationTime(0) , MaxLocalDifference(0.0f) , GlobalDifference(0.0f) , ErrorMessage() , bSkipAttachingImages(false) , Version(CurrentVersion)
367 Пустое тело функции.
```

<a id="sym-961155"></a>

## FImageComparisonResult::FImageComparisonResult

Source/Developer/ScreenShotComparisonTools/Public/ImageComparer.h, строка 370 · function

```
FImageComparisonResult::FImageComparisonResult(const FText & Error)
```

AST · строки 370–378

```
371 Инициализирует — : CreationTime(0) , MaxLocalDifference(0.0f) , GlobalDifference(0.0f) , ErrorMessage(Error) , bSkipAttachingImages(false) , Version(CurrentVersion)
377 Пустое тело функции.
```

<a id="sym-961156"></a>

## FImageComparisonResult::IsValid

Source/Developer/ScreenShotComparisonTools/Public/ImageComparer.h, строка 383 · function

```
bool FImageComparisonResult::IsValid() const
```

AST · строки 383–386

```
385 Возвращает Version >= OldestSupportedVersion && Version <= CurrentVersion
```

<a id="sym-961157"></a>

## FImageComparisonResult::SetInvalid

Source/Developer/ScreenShotComparisonTools/Public/ImageComparer.h, строка 392 · function

```
void FImageComparisonResult::SetInvalid()
```

Выполняет присваивание Version из 0. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 392–395

```
394 Записывает в Version значение 0
```

<a id="sym-961158"></a>

## FImageComparisonResult::IsNew

Source/Developer/ScreenShotComparisonTools/Public/ImageComparer.h, строка 400 · function

```
bool FImageComparisonResult::IsNew() const
```

Возвращает результат ApprovedFilePath.IsEmpty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 400–403

```
402 Возвращает ApprovedFilePath.IsEmpty()
```

<a id="sym-961159"></a>

## FImageComparisonResult::IsIdeal

Source/Developer/ScreenShotComparisonTools/Public/ImageComparer.h, строка 409 · function

```
bool FImageComparisonResult::IsIdeal() const
```

AST · строки 409–412

```
411 Возвращает FPaths::GetPath(ApprovedFilePath) == IdealApprovedFolderPath
```

<a id="sym-961160"></a>

## FImageComparisonResult::AreSimilar

Source/Developer/ScreenShotComparisonTools/Public/ImageComparer.h, строка 417 · function

```
bool FImageComparisonResult::AreSimilar() const
```

AST · строки 417–435

```
419 Если ( IsNew() )
421   Возвращает false
424 Если (!ErrorMessage.IsEmpty())
426   Возвращает false
429 Если ( MaxLocalDifference > Tolerance.MaximumLocalError || GlobalDifference > Tolerance.MaximumGlobalError )
431   Возвращает false
434 Возвращает true
```

<a id="sym-961161"></a>

## FComparisonReport::FComparisonReport

Source/Developer/ScreenShotComparisonTools/Public/ImageComparer.h, строка 447 · prototype

```
UE_API FComparisonReport::FComparisonReport(const FString & InReportRootDirectory,const FString & InReportFile)
```

[Разбор связанной реализации](symbols-0962.md#sym-961075)

<a id="sym-961162"></a>

## FComparisonReport::SetComparisonResult

Source/Developer/ScreenShotComparisonTools/Public/ImageComparer.h, строка 449 · function

```
void FComparisonReport::SetComparisonResult(const FImageComparisonResult & InResult)
```

Выполняет присваивание Comparison из InResult. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 449–452

```
451 Записывает в Comparison значение InResult
```

<a id="sym-961163"></a>

## FComparisonReport::GetComparisonResult

Source/Developer/ScreenShotComparisonTools/Public/ImageComparer.h, строка 454 · function

```
const FImageComparisonResult & FComparisonReport::GetComparisonResult() const
```

Границы Ctags · строки 454–457

```
456 Возвращает Comparison
```

<a id="sym-961164"></a>

## FComparisonReport::GetReportFile

Source/Developer/ScreenShotComparisonTools/Public/ImageComparer.h, строка 462 · function

```
const FString & FComparisonReport::GetReportFile() const
```

Границы Ctags · строки 462–462

```
462 Возвращает ReportFile
```

<a id="sym-961165"></a>

## FComparisonReport::GetReportPath

Source/Developer/ScreenShotComparisonTools/Public/ImageComparer.h, строка 467 · function

```
const FString & FComparisonReport::GetReportPath() const
```

Границы Ctags · строки 467–467

```
467 Возвращает ReportPath
```

<a id="sym-961166"></a>

## FComparisonReport::GetReportRootDirectory

Source/Developer/ScreenShotComparisonTools/Public/ImageComparer.h, строка 472 · function

```
const FString & FComparisonReport::GetReportRootDirectory() const
```

Границы Ctags · строки 472–472

```
472 Возвращает ReportRootDirectory
```

<a id="sym-961167"></a>

## FImageComparer::Compare

Source/Developer/ScreenShotComparisonTools/Public/ImageComparer.h, строка 489 · prototype

```
UE_API FImageComparisonResult FImageComparer::Compare(const FString & ImagePathA,const FString & ImagePathB,FImageTolerance Tolerance,const FString & OutDeltaPath)
```

[Разбор связанной реализации](symbols-0962.md#sym-961078)

<a id="sym-961168"></a>

## FImageComparer::Compare

Source/Developer/ScreenShotComparisonTools/Public/ImageComparer.h, строка 490 · prototype

```
UE_API FImageComparisonResult FImageComparer::Compare(const FComparableImage * ImageA,const FComparableImage * ImageB,FImageTolerance Tolerance,const FString & OutDeltaPath)
```

[Разбор связанной реализации](symbols-0962.md#sym-961079)

<a id="sym-961169"></a>

## FImageComparer::CompareStructuralSimilarity

Source/Developer/ScreenShotComparisonTools/Public/ImageComparer.h, строка 501 · prototype

```
UE_API double FImageComparer::CompareStructuralSimilarity(const FString & ImagePathA,const FString & ImagePathB,EStructuralSimilarityComponent InCompareComponent,const FString & OutDeltaPath)
```

[Разбор связанной реализации](symbols-0962.md#sym-961081)

Комментарий исходника

```
https://en.wikipedia.org/wiki/Structural_similarity
```

<a id="sym-961170"></a>

## FImageComparer::CompareStructuralSimilarity

Source/Developer/ScreenShotComparisonTools/Public/ImageComparer.h, строка 502 · prototype

```
UE_API double FImageComparer::CompareStructuralSimilarity(const FComparableImage * ImageA,const FComparableImage * ImageB,EStructuralSimilarityComponent InCompareComponent,const FString & OutDeltaPath)
```

[Разбор связанной реализации](symbols-0962.md#sym-961082)

<a id="sym-961171"></a>

## FScreenshotExportResult::FScreenshotExportResult

Source/Developer/ScreenShotComparisonTools/Public/Interfaces/IScreenShotManager.h, строка 31 · function

```
FScreenshotExportResult::FScreenshotExportResult()
```

AST · строки 31–34

```
32 Инициализирует — : Success(false)
33 Пустое тело функции.
```

<a id="sym-961172"></a>

## IScreenShotManager::~IScreenShotManager

Source/Developer/ScreenShotComparisonTools/Public/Interfaces/IScreenShotManager.h, строка 55 · prototype

```
IScreenShotManager::~IScreenShotManager()
```

Явное объявление · строки 55–55

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-961173"></a>

## IScreenShotManager::CompareScreenshotAsync

Source/Developer/ScreenShotComparisonTools/Public/Interfaces/IScreenShotManager.h, строка 66 · prototype

```
TFuture<FImageComparisonResult> IScreenShotManager::CompareScreenshotAsync(const FString & IncomingPath,const FAutomationScreenshotMetadata & MetaData,const EScreenShotCompareOptions Options)
```

Явное объявление · строки 66–66

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-961174"></a>

## IScreenShotManager::ExportScreenshotComparisonResult

Source/Developer/ScreenShotComparisonTools/Public/Interfaces/IScreenShotManager.h, строка 71 · prototype

```
FScreenshotExportResult IScreenShotManager::ExportScreenshotComparisonResult(FString ScreenshotName,FString ExportPath=FString{},bool bOnlyGeneratedFiles=false)
```

Явное объявление · строки 71–71

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-961175"></a>

## IScreenShotManager::OpenComparisonReportsAsync

Source/Developer/ScreenShotComparisonTools/Public/Interfaces/IScreenShotManager.h, строка 76 · prototype

```
TFuture<TSharedPtr<TArray<FComparisonReport>>> IScreenShotManager::OpenComparisonReportsAsync(const FString & ImportPath)
```

Явное объявление · строки 76–76

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-961176"></a>

## IScreenShotManager::GetIdealApprovedFolderForImage

Source/Developer/ScreenShotComparisonTools/Public/Interfaces/IScreenShotManager.h, строка 82 · prototype

```
FString IScreenShotManager::GetIdealApprovedFolderForImage(const FAutomationScreenshotMetadata & MetaData) const
```

Явное объявление · строки 82–82

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-961177"></a>

## IScreenShotManager::FindApprovedFiles

Source/Developer/ScreenShotComparisonTools/Public/Interfaces/IScreenShotManager.h, строка 87 · prototype

```
TArray<FString> IScreenShotManager::FindApprovedFiles(const FAutomationScreenshotMetadata & IncomingMetaData,const FString & FilePattern) const
```

Явное объявление · строки 87–87

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-961178"></a>

## IScreenShotManager::CompareImageSequence

Source/Developer/ScreenShotComparisonTools/Public/Interfaces/IScreenShotManager.h, строка 92 · prototype

```
TSharedPtr<FImageComparisonResult> IScreenShotManager::CompareImageSequence(const TMap<FString,FString> & Sequence,const FAutomationScreenshotMetadata & Metadata)
```

Явное объявление · строки 92–92

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-961179"></a>

## IScreenShotManager::NotifyAutomationTestFrameworkOfImageComparison

Source/Developer/ScreenShotComparisonTools/Public/Interfaces/IScreenShotManager.h, строка 97 · prototype

```
void IScreenShotManager::NotifyAutomationTestFrameworkOfImageComparison(const FImageComparisonResult & Result)
```

Явное объявление · строки 97–97

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-961180"></a>

## IScreenShotToolsModule::GetScreenShotManager

Source/Developer/ScreenShotComparisonTools/Public/Interfaces/IScreenShotToolsModule.h, строка 26 · prototype

```
IScreenShotManagerPtr IScreenShotToolsModule::GetScreenShotManager()
```

Явное объявление · строки 26–26

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-961181"></a>

## IScreenShotToolsModule::~IScreenShotToolsModule

Source/Developer/ScreenShotComparisonTools/Public/Interfaces/IScreenShotToolsModule.h, строка 33 · prototype

```
IScreenShotToolsModule::~IScreenShotToolsModule()
```

Явное объявление · строки 33–33

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-961182"></a>

## FScreenshotFallbackEntry::GENERATED_USTRUCT_BODY

Source/Developer/ScreenShotComparisonTools/Public/ScreenShotComparisonSettings.h, строка 19 · prototype

```
FScreenshotFallbackEntry::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-961183"></a>

## FScreenshotFallbackEntry::operator ==

Source/Developer/ScreenShotComparisonTools/Public/ScreenShotComparisonSettings.h, строка 27 · function

```
bool FScreenshotFallbackEntry::operator ==(const FScreenshotFallbackEntry & Other) const
```

Результат определяет оператор == для левого операнда Child и правого операнда Other.Child.

AST · строки 27–30

```
29 Возвращает Child == Other.Child
```

<a id="sym-961184"></a>

## GetTypeHash

Source/Developer/ScreenShotComparisonTools/Public/ScreenShotComparisonSettings.h, строка 33 · function

```
uint32 GetTypeHash(const FScreenshotFallbackEntry & Object)
```

Возвращает результат GetTypeHash с аргументами Object.Child. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 33–36

```
35 Возвращает GetTypeHash(Object.Child)
```

<a id="sym-961185"></a>

## UScreenShotComparisonSettings::Create

Source/Developer/ScreenShotComparisonTools/Public/ScreenShotComparisonSettings.h, строка 61 · prototype

```
UE_API UScreenShotComparisonSettings * UScreenShotComparisonSettings::Create(const FString & PlatformName=FString{})
```

[Разбор связанной реализации](symbols-0962.md#sym-961133)

Комментарий исходника

```
Creates class instance
@param PlatformName Reference to a string containing platform name (if it is empty the current platform name is used).
```

<a id="sym-961186"></a>

## UScreenShotComparisonSettings::LoadSettings

Source/Developer/ScreenShotComparisonTools/Public/ScreenShotComparisonSettings.h, строка 66 · prototype

```
UE_API void UScreenShotComparisonSettings::LoadSettings()
```

[Разбор связанной реализации](symbols-0962.md#sym-961132)

Комментарий исходника

```
Loads settings of corresponding config.
```

<a id="sym-961187"></a>

## UScreenShotComparisonSettings::GetConfigOverridePlatform

Source/Developer/ScreenShotComparisonTools/Public/ScreenShotComparisonSettings.h, строка 71 · prototype

```
UE_API const TCHAR * UScreenShotComparisonSettings::GetConfigOverridePlatform() const
```

[Разбор связанной реализации](symbols-0962.md#sym-961134)

Комментарий исходника

```
Overrides config hierarchy platform to be used in UObject internals
```

<a id="sym-961188"></a>

## UScreenShotComparisonSettings::GetAllPlatformSettings

Source/Developer/ScreenShotComparisonTools/Public/ScreenShotComparisonSettings.h, строка 75 · prototype

```
UE_API const TSet<FScreenshotFallbackEntry> & UScreenShotComparisonSettings::GetAllPlatformSettings()
```

[Разбор связанной реализации](symbols-0962.md#sym-961137)

<a id="sym-961189"></a>

## UScreenShotComparisonSettings::GetPlatformName

Source/Developer/ScreenShotComparisonTools/Public/ScreenShotComparisonSettings.h, строка 83 · prototype

```
UE_API const FString & UScreenShotComparisonSettings::GetPlatformName() const
```

[Разбор связанной реализации](symbols-0962.md#sym-961135)

Комментарий исходника

```
Returns platform name reference. As the class can store platform-independent config, it returns an empty string if the platform was not specified.
```

<a id="sym-961190"></a>

## UScreenShotComparisonSettings::SetPlatform

Source/Developer/ScreenShotComparisonTools/Public/ScreenShotComparisonSettings.h, строка 89 · prototype

```
UE_API void UScreenShotComparisonSettings::SetPlatform(const FString & PlatformName)
```

[Разбор связанной реализации](symbols-0962.md#sym-961136)

Комментарий исходника

```
Sets platform and reloads settings.
@param PlatformName Reference to a string containing platform name (if it is empty the default config is used).
```

<a id="sym-961191"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Developer/ScriptDisassembler/Private/ScriptDisassembler.cpp, строка 14 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogScriptDisassembler,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-961192"></a>

## FKismetBytecodeDisassembler::FKismetBytecodeDisassembler

Source/Developer/ScriptDisassembler/Private/ScriptDisassembler.cpp, строка 20 · function

```
FKismetBytecodeDisassembler::FKismetBytecodeDisassembler(FOutputDevice & InAr)
```

AST · строки 20–24

```
21 Инициализирует — : Ar(InAr)
23 Вызывает InitTables()
```

<a id="sym-961193"></a>

## FKismetBytecodeDisassembler::DisassembleStructure

Source/Developer/ScriptDisassembler/Private/ScriptDisassembler.cpp, строка 27 · function

```
void FKismetBytecodeDisassembler::DisassembleStructure(UFunction * Source)
```

AST · строки 27–41

```
29 Вызывает Script.Empty()
30 Вызывает Script.Append(Source->Script)
32 Объявляет — int32 ScriptIndex = 0;
33 Цикл с условием — while (ScriptIndex < Script.Num())
35   Вызывает Ar.Logf(TEXT("Label_0x%X:"), ScriptIndex)
37   Вызывает AddIndent()
38   Вызывает SerializeExpr(ScriptIndex)
39   Вызывает DropIndent()
```

<a id="sym-961194"></a>

## FKismetBytecodeDisassembler::DisassembleAllFunctionsInClasses

Source/Developer/ScriptDisassembler/Private/ScriptDisassembler.cpp, строка 44 · function

```
void FKismetBytecodeDisassembler::DisassembleAllFunctionsInClasses(FOutputDevice & Ar,const FString & ClassnameSubstring)
```

AST · строки 44–74

```
46 Объявляет — FKismetBytecodeDisassembler Disasm(Ar);
48 Цикл — for (TObjectIterator<UClass> ClassIter; ClassIter; ++ClassIter)
50   Объявляет — UClass* Class = *ClassIter;
52   Объявляет — FString ClassName = Class->GetName();
53   Если (FCString::Strifind(*ClassName, *ClassnameSubstring))
55     Вызывает Ar.Logf(TEXT("Processing class %s"), *ClassName)
57     Цикл — for (TFieldIterator<UFunction> FunctionIter(Class, EFieldIteratorFlags::ExcludeSuper); FunctionIter; ++FunctionIter)
59       Объявляет — UFunction* Function = *FunctionIter;
60       Объявляет — FString FunctionName = Function->GetName();
61       Вызывает Ar.Logf(TEXT("  Processing function %s (%d bytes)"), *FunctionName, Function->Script.Num())
63       Вызывает Disasm.DisassembleStructure(Function)
65       Вызывает Ar.Logf(TEXT(""))
68     Вызывает Ar.Logf(TEXT(""))
69     Вызывает Ar.Logf(TEXT("-----------"))
70     Вызывает Ar.Logf(TEXT(""))
```

<a id="sym-961195"></a>

## FKismetBytecodeDisassembler::SerializeExpr

Source/Developer/ScriptDisassembler/Private/ScriptDisassembler.cpp, строка 76 · function

```
EExprToken FKismetBytecodeDisassembler::SerializeExpr(int32 & ScriptIndex)
```

AST · строки 76–88

```
78 Вызывает AddIndent()
80 Объявляет — EExprToken Opcode = (EExprToken)Script[ScriptIndex];
81 Операция — ScriptIndex++
83 Вызывает ProcessCommon(ScriptIndex, Opcode)
85 Вызывает DropIndent()
87 Возвращает Opcode
```

<a id="sym-961196"></a>

## FKismetBytecodeDisassembler::ReadINT

Source/Developer/ScriptDisassembler/Private/ScriptDisassembler.cpp, строка 90 · function

```
int32 FKismetBytecodeDisassembler::ReadINT(int32 & ScriptIndex)
```

AST · строки 90–98

```
92 Объявляет — int32 Value = Script[ScriptIndex];
92 Операция — ++ScriptIndex
93 Записывает в Value значение Value | ((int32)Script[ScriptIndex] << 8)
93 Операция — ++ScriptIndex
94 Записывает в Value значение Value | ((int32)Script[ScriptIndex] << 16)
94 Операция — ++ScriptIndex
95 Записывает в Value значение Value | ((int32)Script[ScriptIndex] << 24)
95 Операция — ++ScriptIndex
97 Возвращает Value
```

<a id="sym-961197"></a>

## FKismetBytecodeDisassembler::ReadQWORD

Source/Developer/ScriptDisassembler/Private/ScriptDisassembler.cpp, строка 100 · function

```
uint64 FKismetBytecodeDisassembler::ReadQWORD(int32 & ScriptIndex)
```

AST · строки 100–112

```
102 Объявляет — uint64 Value = Script[ScriptIndex];
102 Операция — ++ScriptIndex
103 Записывает в Value значение Value | ((uint64)Script[ScriptIndex] << 8)
103 Операция — ++ScriptIndex
104 Записывает в Value значение Value | ((uint64)Script[ScriptIndex] << 16)
104 Операция — ++ScriptIndex
105 Записывает в Value значение Value | ((uint64)Script[ScriptIndex] << 24)
105 Операция — ++ScriptIndex
106 Записывает в Value значение Value | ((uint64)Script[ScriptIndex] << 32)
106 Операция — ++ScriptIndex
107 Записывает в Value значение Value | ((uint64)Script[ScriptIndex] << 40)
107 Операция — ++ScriptIndex
108 Записывает в Value значение Value | ((uint64)Script[ScriptIndex] << 48)
108 Операция — ++ScriptIndex
109 Записывает в Value значение Value | ((uint64)Script[ScriptIndex] << 56)
109 Операция — ++ScriptIndex
111 Возвращает Value
```

<a id="sym-961198"></a>

## FKismetBytecodeDisassembler::ReadBYTE

Source/Developer/ScriptDisassembler/Private/ScriptDisassembler.cpp, строка 114 · function

```
uint8 FKismetBytecodeDisassembler::ReadBYTE(int32 & ScriptIndex)
```

AST · строки 114–119

```
116 Объявляет — uint8 Value = Script[ScriptIndex];
116 Операция — ++ScriptIndex
118 Возвращает Value
```

<a id="sym-961199"></a>

## FKismetBytecodeDisassembler::ReadName

Source/Developer/ScriptDisassembler/Private/ScriptDisassembler.cpp, строка 121 · function

```
FString FKismetBytecodeDisassembler::ReadName(int32 & ScriptIndex)
```

AST · строки 121–127

```
123 Объявляет — const FScriptName ConstValue = *(FScriptName*)(Script.GetData() + ScriptIndex);
124 Обновляет ScriptIndex операцией += с sizeof(FScriptName)
126 Возвращает ScriptNameToName(ConstValue).ToString()
```

<a id="sym-961200"></a>

## FKismetBytecodeDisassembler::ReadWORD

Source/Developer/ScriptDisassembler/Private/ScriptDisassembler.cpp, строка 129 · function

```
uint16 FKismetBytecodeDisassembler::ReadWORD(int32 & ScriptIndex)
```

AST · строки 129–134

```
131 Объявляет — uint16 Value = Script[ScriptIndex];
131 Операция — ++ScriptIndex
132 Записывает в Value значение Value | ((uint16)Script[ScriptIndex] << 8)
132 Операция — ++ScriptIndex
133 Возвращает Value
```

<a id="sym-961201"></a>

## FKismetBytecodeDisassembler::ReadFLOAT

Source/Developer/ScriptDisassembler/Private/ScriptDisassembler.cpp, строка 136 · function

```
float FKismetBytecodeDisassembler::ReadFLOAT(int32 & ScriptIndex)
```

AST · строки 136–141

```
138 Объявляет — union { float f; int32 i; } Result;
139 Записывает в Result.i значение ReadINT(ScriptIndex)
140 Возвращает Result.f
```

<a id="sym-961202"></a>

## FKismetBytecodeDisassembler::ReadDOUBLE

Source/Developer/ScriptDisassembler/Private/ScriptDisassembler.cpp, строка 143 · function

```
double FKismetBytecodeDisassembler::ReadDOUBLE(int32 & ScriptIndex)
```

AST · строки 143–148

```
145 Объявляет — union { double d; int64 i; } Result;
146 Записывает в Result.i значение ReadQWORD(ScriptIndex)
147 Возвращает Result.d
```

<a id="sym-961203"></a>

## FKismetBytecodeDisassembler::ReadFVECTOR

Source/Developer/ScriptDisassembler/Private/ScriptDisassembler.cpp, строка 150 · function

```
FVector FKismetBytecodeDisassembler::ReadFVECTOR(int32 & ScriptIndex)
```

AST · строки 150–157

```
152 Объявляет — FVector Vec;
153 Записывает в Vec.X значение ReadDOUBLE(ScriptIndex)
154 Записывает в Vec.Y значение ReadDOUBLE(ScriptIndex)
155 Записывает в Vec.Z значение ReadDOUBLE(ScriptIndex)
156 Возвращает Vec
```

<a id="sym-961204"></a>

## FKismetBytecodeDisassembler::ReadFROTATOR

Source/Developer/ScriptDisassembler/Private/ScriptDisassembler.cpp, строка 159 · function

```
FRotator FKismetBytecodeDisassembler::ReadFROTATOR(int32 & ScriptIndex)
```

AST · строки 159–166

```
161 Объявляет — FRotator Rotator;
162 Записывает в Rotator.Pitch значение ReadDOUBLE(ScriptIndex)
163 Записывает в Rotator.Yaw значение ReadDOUBLE(ScriptIndex)
164 Записывает в Rotator.Roll значение ReadDOUBLE(ScriptIndex)
165 Возвращает Rotator
```

<a id="sym-961205"></a>

## FKismetBytecodeDisassembler::ReadFQUAT

Source/Developer/ScriptDisassembler/Private/ScriptDisassembler.cpp, строка 168 · function

```
FQuat FKismetBytecodeDisassembler::ReadFQUAT(int32 & ScriptIndex)
```

AST · строки 168–176

```
170 Объявляет — FQuat Quat;
171 Записывает в Quat.X значение ReadDOUBLE(ScriptIndex)
172 Записывает в Quat.Y значение ReadDOUBLE(ScriptIndex)
173 Записывает в Quat.Z значение ReadDOUBLE(ScriptIndex)
174 Записывает в Quat.W значение ReadDOUBLE(ScriptIndex)
175 Возвращает Quat
```

<a id="sym-961206"></a>

## FKismetBytecodeDisassembler::ReadFTRANSFORM

Source/Developer/ScriptDisassembler/Private/ScriptDisassembler.cpp, строка 178 · function

```
FTransform FKismetBytecodeDisassembler::ReadFTRANSFORM(int32 & ScriptIndex)
```

AST · строки 178–186

```
180 Объявляет — FTransform Transform;
181 Объявляет — FQuat TmpRotation = ReadFQUAT(ScriptIndex);
182 Объявляет — FVector TmpTranslation = ReadFVECTOR(ScriptIndex);
183 Объявляет — FVector TmpScale = ReadFVECTOR(ScriptIndex);
184 Вызывает Transform.SetComponents(TmpRotation, TmpTranslation, TmpScale)
185 Возвращает Transform
```

<a id="sym-961207"></a>

## FKismetBytecodeDisassembler::ReadSkipCount

Source/Developer/ScriptDisassembler/Private/ScriptDisassembler.cpp, строка 188 · function

```
CodeSkipSizeType FKismetBytecodeDisassembler::ReadSkipCount(int32 & ScriptIndex)
```

AST · строки 188–196

```
190 Ветка препроцессора — #if SCRIPT_LIMIT_BYTECODE_TO_64KB
191   Возвращает ReadWORD(ScriptIndex)
192   Ветка препроцессора — #else
193     Операция — static_assert(sizeof(CodeSkipSizeType) == 4, "Update this code as size changed.");
194     Возвращает ReadINT(ScriptIndex)
```

<a id="sym-961208"></a>

## FKismetBytecodeDisassembler::ReadString

Source/Developer/ScriptDisassembler/Private/ScriptDisassembler.cpp, строка 198 · function

```
FString FKismetBytecodeDisassembler::ReadString(int32 & ScriptIndex)
```

AST · строки 198–216

```
200 Объявляет — const EExprToken Opcode = (EExprToken)Script[ScriptIndex++];
202 Выбор ветви — switch (Opcode)
204   Ветка EX_StringConst
205     Возвращает ReadString8(ScriptIndex)
207   Ветка EX_UnicodeStringConst
208     Возвращает ReadString16(ScriptIndex)
210   Ветка default
211     Вызывает checkf(false, TEXT("FKismetBytecodeDisassembler::ReadString - Unexpected opcode. Expected %d or %d, got %d"), (int)EX_StringConst, (int)EX_UnicodeStringConst, (int)Opcode)
212     Выходит из ближайшего цикла или switch — break;
215 Возвращает FString()
```

<a id="sym-961209"></a>

## FKismetBytecodeDisassembler::ReadString8

Source/Developer/ScriptDisassembler/Private/ScriptDisassembler.cpp, строка 218 · function

```
FString FKismetBytecodeDisassembler::ReadString8(int32 & ScriptIndex)
```

AST · строки 218–229

```
220 Объявляет — FString Result;
222 Тело цикла — do
224   Обновляет Result операцией += с (ANSICHAR)ReadBYTE(ScriptIndex)
222 Условие продолжения — (Script[ScriptIndex-1] != 0)
228 Возвращает Result
```

<a id="sym-961210"></a>

## FKismetBytecodeDisassembler::ReadString16

Source/Developer/ScriptDisassembler/Private/ScriptDisassembler.cpp, строка 231 · function

```
FString FKismetBytecodeDisassembler::ReadString16(int32 & ScriptIndex)
```

AST · строки 231–242

```
233 Объявляет — FString Result;
235 Тело цикла — do
237   Обновляет Result операцией += с (TCHAR)ReadWORD(ScriptIndex)
235 Условие продолжения — ((Script[ScriptIndex-1] != 0) || (Script[ScriptIndex-2] != 0))
241 Возвращает Result
```

<a id="sym-961211"></a>

## FKismetBytecodeDisassembler::ProcessCommon

Source/Developer/ScriptDisassembler/Private/ScriptDisassembler.cpp, строка 244 · function

```
void FKismetBytecodeDisassembler::ProcessCommon(int32 & ScriptIndex,EExprToken Opcode)
```

AST с фрагментами · строки 244–1265

```
246 Объявляет — static const TCHAR* CastNameTable[CST_Max] = { TEXT("ObjectToInterface"), TEXT("ObjectToBool"), TEXT("InterfaceToBool"), TEXT("DoubleToFloat"), TEXT("FloatToDouble"), };
254 Объявляет — auto PrintVariable = [&ScriptIndex, Opcode, this](FStringView VariableDescription) { FProperty* PropertyPtr = ReadPointer<FProperty>(ScriptIndex); FString PropertyName = TEXT("(null)"); FString PropertyType = TEXT("(null)"); FString ParameterType; if (PropertyPtr) { PropertyName = PropertyPtr->GetName(); FString ExtendedPropertyType; PropertyType = PropertyPtr->GetCPPType(&ExtendedPropertyType); PropertyType += ExtendedPropertyType; if (PropertyPtr->HasAnyPropertyFlags(CPF_ParmFlags)) { ParameterType = TEXT("("); if (PropertyPtr->HasAnyPropertyFlags(CPF_Parm)) { ParameterType += TEXT("Parameter,"); } if (PropertyPtr->HasAnyPropertyFlags(CPF_OutParm)) { ParameterType += TEXT("Out,"); } if (PropertyPtr->HasAnyPropertyFlags(CPF_ReturnParm)) { ParameterType += TEXT("Return,"); } if (PropertyPtr->HasAnyPropertyFlags(CPF_RequiredParm)) { ParameterType += TEXT("Required,"); } if (PropertyPtr->HasAnyPropertyFlags(CPF_ReferenceParm)) { ParameterType += TEXT("Reference,"); } if (PropertyPtr->HasAnyPropertyFlags(CPF_ConstParm)) { ParameterType += TEXT("Const,"); } int32 LastCommaLocation = ParameterType.Len() - 1; check(LastCommaLocation > 0); ParameterType[LastCommaLocation] = TCHAR(')'); } } FString Output = FString::Printf(TEXT("%s $%X: %s of type %s named %s."), *Indents, (int32)Opcode, VariableDescription.GetData(), *PropertyType, *PropertyName); if (ParameterType.Len() > 0) { Output += FString::Printf(TEXT(" Parameter flags: %s."), *ParameterType); } Ar.Logf(TEXT("%s"), *Output); };
319 Выбор ветви — switch (Opcode)
321   Ветка EX_Cast
324     Объявляет — uint8 ConversionType = ReadBYTE(ScriptIndex);
325     Вызывает check(CastNameTable[ConversionType] != nullptr)
326     Вызывает Ar.Logf(TEXT("%s $%X: Cast of type %d (%s)"), *Indents, (int32)Opcode, ConversionType, CastNameTable[ConversionType])
327     Вызывает AddIndent()
329     Вызывает Ar.Logf(TEXT("%s Argument:"), *Indents)
330     Вызывает SerializeExpr(ScriptIndex)
332     Вызывает DropIndent()
333     Выходит из ближайшего цикла или switch — break;
335   Ветка EX_SetSet
337     Вызывает Ar.Logf(TEXT("%s $%X: set set"), *Indents, (int32)Opcode)
338     Вызывает SerializeExpr(ScriptIndex)
339     Вызывает ReadINT(ScriptIndex)
340     Цикл с условием — while (SerializeExpr(ScriptIndex) != EX_EndSet)
344     Выходит из ближайшего цикла или switch — break;
346   Ветка EX_EndSet
348     Вызывает Ar.Logf(TEXT("%s $%X: EX_EndSet"), *Indents, (int32)Opcode)
349     Выходит из ближайшего цикла или switch — break;
351   Ветка EX_SetConst
353     Объявляет — FProperty* InnerProp = ReadPointer<FProperty>(ScriptIndex);
354     Объявляет — int32 Num = ReadINT(ScriptIndex);
355     Вызывает Ar.Logf(TEXT("%s $%X: set set const - elements number: %d, inner property: %s"), *Indents, (int32)Opcode, Num, *GetNameSafe(InnerProp))
356     Цикл с условием — while (SerializeExpr(ScriptIndex) != EX_EndSetConst)
360     Выходит из ближайшего цикла или switch — break;
362   Ветка EX_EndSetConst
364     Вызывает Ar.Logf(TEXT("%s $%X: EX_EndSetConst"), *Indents, (int32)Opcode)
365     Выходит из ближайшего цикла или switch — break;
367   Ветка EX_SetMap
369     Вызывает Ar.Logf(TEXT("%s $%X: set map"), *Indents, (int32)Opcode)
370     Вызывает SerializeExpr(ScriptIndex)
371     Вызывает ReadINT(ScriptIndex)
372     Цикл с условием — while (SerializeExpr(ScriptIndex) != EX_EndMap)
376     Выходит из ближайшего цикла или switch — break;
378   Ветка EX_EndMap
380     Вызывает Ar.Logf(TEXT("%s $%X: EX_EndMap"), *Indents, (int32)Opcode)
381     Выходит из ближайшего цикла или switch — break;
383   Ветка EX_MapConst
385     Объявляет — FProperty* KeyProp = ReadPointer<FProperty>(ScriptIndex);
386     Объявляет — FProperty* ValProp = ReadPointer<FProperty>(ScriptIndex);
387     Объявляет — int32 Num = ReadINT(ScriptIndex);
388     Вызывает Ar.Logf(TEXT("%s $%X: set map const - elements number: %d, key property: %s, val property: %s"), *Indents, (int32)Opcode, Num, *GetNameSafe(KeyProp), *GetNameSafe(ValProp))
389     Цикл с условием — while (SerializeExpr(ScriptIndex) != EX_EndMapConst)
393     Выходит из ближайшего цикла или switch — break;
395   Ветка EX_EndMapConst
397     Вызывает Ar.Logf(TEXT("%s $%X: EX_EndMapConst"), *Indents, (int32)Opcode)
398     Выходит из ближайшего цикла или switch — break;
400   Ветка EX_ObjToInterfaceCast
406     Объявляет — UClass* InterfaceClass = ReadPointer<UClass>(ScriptIndex);
407     Вызывает Ar.Logf(TEXT("%s $%X: ObjToInterfaceCast to %s"), *Indents, (int32)Opcode, *InterfaceClass->GetName())
409     Вызывает SerializeExpr( ScriptIndex )
410     Выходит из ближайшего цикла или switch — break;
412   Ветка EX_CrossInterfaceCast
418     Объявляет — UClass* InterfaceClass = ReadPointer<UClass>(ScriptIndex);
419     Вызывает Ar.Logf(TEXT("%s $%X: InterfaceToInterfaceCast to %s"), *Indents, (int32)Opcode, *InterfaceClass->GetName())
421     Вызывает SerializeExpr( ScriptIndex )
422     Выходит из ближайшего цикла или switch — break;
424   Ветка EX_InterfaceToObjCast
430     Объявляет — UClass* ObjectClass = ReadPointer<UClass>(ScriptIndex);
431     Вызывает Ar.Logf(TEXT("%s $%X: InterfaceToObjCast to %s"), *Indents, (int32)Opcode, *ObjectClass->GetName())
433     Вызывает SerializeExpr( ScriptIndex )
434     Выходит из ближайшего цикла или switch — break;
436   Ветка EX_Let
438     Вызывает Ar.Logf(TEXT("%s $%X: Let (Variable = Expression)"), *Indents, (int32)Opcode)
439     Вызывает AddIndent()
441     Вызывает ReadPointer<FProperty>(ScriptIndex)
444     Вызывает Ar.Logf(TEXT("%s Variable:"), *Indents)
445     Вызывает SerializeExpr( ScriptIndex )
448     Вызывает Ar.Logf(TEXT("%s Expression:"), *Indents)
449     Вызывает SerializeExpr( ScriptIndex )
451     Вызывает DropIndent()
452     Выходит из ближайшего цикла или switch — break;
454   Ветка EX_LetObj
455   Ветка EX_LetWeakObjPtr
457     Если ( Opcode == EX_LetObj )
459       Вызывает Ar.Logf(TEXT("%s $%X: Let Obj (Variable = Expression)"), *Indents, (int32)Opcode)
461     Иначе
463       Вызывает Ar.Logf(TEXT("%s $%X: Let WeakObjPtr (Variable = Expression)"), *Indents, (int32)Opcode)
465     Вызывает AddIndent()
468     Вызывает Ar.Logf(TEXT("%s Variable:"), *Indents)
469     Вызывает SerializeExpr( ScriptIndex )
472     Вызывает Ar.Logf(TEXT("%s Expression:"), *Indents)
473     Вызывает SerializeExpr( ScriptIndex )
475     Вызывает DropIndent()
476     Выходит из ближайшего цикла или switch — break;
478   Ветка EX_LetBool
480     Вызывает Ar.Logf(TEXT("%s $%X: LetBool (Variable = Expression)"), *Indents, (int32)Opcode)
481     Вызывает AddIndent()
484     Вызывает Ar.Logf(TEXT("%s Variable:"), *Indents)
485     Вызывает SerializeExpr( ScriptIndex )
488     Вызывает Ar.Logf(TEXT("%s Expression:"), *Indents)
489     Вызывает SerializeExpr( ScriptIndex )
491     Вызывает DropIndent()
492     Выходит из ближайшего цикла или switch — break;
494   Ветка EX_LetValueOnPersistentFrame
496     Вызывает Ar.Logf(TEXT("%s $%X: LetValueOnPersistentFrame"), *Indents, (int32)Opcode)
497     Вызывает AddIndent()
499     Объявляет — auto Prop = ReadPointer<FProperty>(ScriptIndex);
500     Вызывает Ar.Logf(TEXT("%s Destination variable: %s, offset: %d"), *Indents, *GetNameSafe(Prop), Prop ? Prop->GetOffset_ForDebug() : 0)
503     Вызывает Ar.Logf(TEXT("%s Expression:"), *Indents)
504     Вызывает SerializeExpr(ScriptIndex)
506     Вызывает DropIndent()
508     Выходит из ближайшего цикла или switch — break;
510   Ветка EX_StructMemberContext
512     Вызывает Ar.Logf(TEXT("%s $%X: Struct member context "), *Indents, (int32)Opcode)
513     Вызывает AddIndent()
515     Объявляет — FProperty* Prop = ReadPointer<FProperty>(ScriptIndex);
517     Если (!Prop)
519       Вызывает Ar.Logf(TEXT("%s Member named <NULL> @ offset <UNKNOWN>"), *Indents)
521     Иначе
523       Вызывает Ar.Logf(TEXT("%s Member named %s @ offset %d"), *Indents, *(Prop->GetName()), Prop->GetOffset_ForDebug())
527     Вызывает Ar.Logf(TEXT("%s Expression to struct:"), *Indents)
528     Вызывает SerializeExpr( ScriptIndex )
530     Вызывает DropIndent()
532     Выходит из ближайшего цикла или switch — break;
534   Ветка EX_LetDelegate
536     Вызывает Ar.Logf(TEXT("%s $%X: LetDelegate (Variable = Expression)"), *Indents, (int32)Opcode)
537     Вызывает AddIndent()
540     Вызывает Ar.Logf(TEXT("%s Variable:"), *Indents)
541     Вызывает SerializeExpr( ScriptIndex )
544     Вызывает Ar.Logf(TEXT("%s Expression:"), *Indents)
545     Вызывает SerializeExpr( ScriptIndex )
547     Вызывает DropIndent()
548     Выходит из ближайшего цикла или switch — break;
550   Ветка EX_LocalVirtualFunction
552     Объявляет — FString FunctionName = ReadName(ScriptIndex);
553     Вызывает Ar.Logf(TEXT("%s $%X: Local Virtual Script Function named %s"), *Indents, (int32)Opcode, *FunctionName)
555     Цикл с условием — while (SerializeExpr(ScriptIndex) != EX_EndFunctionParms)
558     Выходит из ближайшего цикла или switch — break;
560   Ветка EX_LocalFinalFunction
562     Объявляет — UStruct* StackNode = ReadPointer<UStruct>(ScriptIndex);
563     Вызывает Ar.Logf(TEXT("%s $%X: Local Final Script Function (stack node %s::%s)"), *Indents, (int32)Opcode, StackNode ? *StackNode->GetOuter()->GetName() : TEXT("(null)"), StackNode ? *StackNode->GetName() : TEXT("(null)"))
565     Цикл с условием — while (SerializeExpr(ScriptIndex) != EX_EndFunctionParms)
569     Выходит из ближайшего цикла или switch — break;
571   Ветка EX_LetMulticastDelegate
573     Вызывает Ar.Logf(TEXT("%s $%X: LetMulticastDelegate (Variable = Expression)"), *Indents, (int32)Opcode)
574     Вызывает AddIndent()
577     Вызывает Ar.Logf(TEXT("%s Variable:"), *Indents)
578     Вызывает SerializeExpr( ScriptIndex )
581     Вызывает Ar.Logf(TEXT("%s Expression:"), *Indents)
582     Вызывает SerializeExpr( ScriptIndex )
584     Вызывает DropIndent()
585     Выходит из ближайшего цикла или switch — break;
587   Ветка EX_ComputedJump
589     Вызывает Ar.Logf(TEXT("%s $%X: Computed Jump, offset specified by expression:"), *Indents, (int32)Opcode)
591     Вызывает AddIndent()
592     Вызывает SerializeExpr( ScriptIndex )
593     Вызывает DropIndent()
595     Выходит из ближайшего цикла или switch — break;
597   Ветка EX_Jump
599     Объявляет — CodeSkipSizeType SkipCount = ReadSkipCount(ScriptIndex);
600     Вызывает Ar.Logf(TEXT("%s $%X: Jump to offset 0x%X"), *Indents, (int32)Opcode, SkipCount)
601     Выходит из ближайшего цикла или switch — break;
603   Ветка EX_LocalVariable
605     Вызывает PrintVariable(TEXT("Local variable"))
606     Выходит из ближайшего цикла или switch — break;
608   Ветка EX_DefaultVariable
610     Вызывает PrintVariable(TEXT("Default variable"))
611     Выходит из ближайшего цикла или switch — break;
613   Ветка EX_InstanceVariable
615     Вызывает PrintVariable(TEXT("Instance variable"))
616     Выходит из ближайшего цикла или switch — break;
618   Ветка EX_LocalOutVariable
620     Вызывает PrintVariable(TEXT("Local out variable"))
621     Выходит из ближайшего цикла или switch — break;
623   Ветка EX_ClassSparseDataVariable
625     Вызывает PrintVariable(TEXT("Class sparse data variable"))
626     Выходит из ближайшего цикла или switch — break;
628   Ветка EX_InterfaceContext
630     Вызывает Ar.Logf(TEXT("%s $%X: EX_InterfaceContext:"), *Indents, (int32)Opcode)
631     Вызывает SerializeExpr(ScriptIndex)
632     Выходит из ближайшего цикла или switch — break;
634   Ветка EX_DeprecatedOp4A
636     Вызывает Ar.Logf(TEXT("%s $%X: This opcode has been removed and does nothing."), *Indents, (int32)Opcode)
637     Выходит из ближайшего цикла или switch — break;
639   Ветка EX_Nothing
641     Вызывает Ar.Logf(TEXT("%s $%X: EX_Nothing"), *Indents, (int32)Opcode)
642     Выходит из ближайшего цикла или switch — break;
644   Ветка EX_NothingInt32
646     Объявляет — int32 Value = ReadINT(ScriptIndex);
647     Вызывает Ar.Logf(TEXT("%s $%X: EX_NothingInt32 %d"), *Indents, (int32)Opcode, Value)
648     Выходит из ближайшего цикла или switch — break;
650   Ветка EX_EndOfScript
652     Вызывает Ar.Logf(TEXT("%s $%X: EX_EndOfScript"), *Indents, (int32)Opcode)
653     Выходит из ближайшего цикла или switch — break;
655   Ветка EX_EndFunctionParms
657     Вызывает Ar.Logf(TEXT("%s $%X: EX_EndFunctionParms"), *Indents, (int32)Opcode)
658     Выходит из ближайшего цикла или switch — break;
660   Ветка EX_EndStructConst
662     Вызывает Ar.Logf(TEXT("%s $%X: EX_EndStructConst"), *Indents, (int32)Opcode)
663     Выходит из ближайшего цикла или switch — break;
665   Ветка EX_EndArray
667     Вызывает Ar.Logf(TEXT("%s $%X: EX_EndArray"), *Indents, (int32)Opcode)
668     Выходит из ближайшего цикла или switch — break;
670   Ветка EX_EndArrayConst
672     Вызывает Ar.Logf(TEXT("%s $%X: EX_EndArrayConst"), *Indents, (int32)Opcode)
673     Выходит из ближайшего цикла или switch — break;
675   Ветка EX_IntZero
677     Вызывает Ar.Logf(TEXT("%s $%X: EX_IntZero"), *Indents, (int32)Opcode)
678     Выходит из ближайшего цикла или switch — break;
680   Ветка EX_IntOne
682     Вызывает Ar.Logf(TEXT("%s $%X: EX_IntOne"), *Indents, (int32)Opcode)
683     Выходит из ближайшего цикла или switch — break;
685   Ветка EX_True
687     Вызывает Ar.Logf(TEXT("%s $%X: EX_True"), *Indents, (int32)Opcode)
688     Выходит из ближайшего цикла или switch — break;
690   Ветка EX_False
692     Вызывает Ar.Logf(TEXT("%s $%X: EX_False"), *Indents, (int32)Opcode)
693     Выходит из ближайшего цикла или switch — break;
695   Ветка EX_NoObject
697     Вызывает Ar.Logf(TEXT("%s $%X: EX_NoObject"), *Indents, (int32)Opcode)
698     Выходит из ближайшего цикла или switch — break;
700   Ветка EX_NoInterface
702     Вызывает Ar.Logf(TEXT("%s $%X: EX_NoObject"), *Indents, (int32)Opcode)
703     Выходит из ближайшего цикла или switch — break;
705   Ветка EX_Self
707     Вызывает Ar.Logf(TEXT("%s $%X: EX_Self"), *Indents, (int32)Opcode)
708     Выходит из ближайшего цикла или switch — break;
710   Ветка EX_EndParmValue
712     Вызывает Ar.Logf(TEXT("%s $%X: EX_EndParmValue"), *Indents, (int32)Opcode)
713     Выходит из ближайшего цикла или switch — break;
715   Ветка EX_Return
717     Вызывает Ar.Logf(TEXT("%s $%X: Return expression"), *Indents, (int32)Opcode)
719     Вызывает SerializeExpr( ScriptIndex )
720     Выходит из ближайшего цикла или switch — break;
722   Ветка EX_CallMath
724     Объявляет — UStruct* StackNode = ReadPointer<UStruct>(ScriptIndex);
725     Вызывает Ar.Logf(TEXT("%s $%X: Call Math (stack node %s::%s)"), *Indents, (int32)Opcode, *GetNameSafe(StackNode ? StackNode->GetOuter() : nullptr), *GetNameSafe(StackNode))
727     Цикл с условием — while (SerializeExpr(ScriptIndex) != EX_EndFunctionParms)
731     Выходит из ближайшего цикла или switch — break;
733   Ветка EX_FinalFunction
735     Объявляет — UStruct* StackNode = ReadPointer<UStruct>(ScriptIndex);
736     Вызывает Ar.Logf(TEXT("%s $%X: Final Function (stack node %s::%s)"), *Indents, (int32)Opcode, StackNode ? *StackNode->GetOuter()->GetName() : TEXT("(null)"), StackNode ? *StackNode->GetName() : TEXT("(null)"))
738     Цикл с условием — while (SerializeExpr(ScriptIndex) != EX_EndFunctionParms)
742     Выходит из ближайшего цикла или switch — break;
744   Ветка EX_CallMulticastDelegate
746     Объявляет — UStruct* StackNode = ReadPointer<UStruct>(ScriptIndex);
747     Вызывает Ar.Logf(TEXT("%s $%X: CallMulticastDelegate (signature %s::%s) delegate:"), *Indents, (int32)Opcode, StackNode ? *StackNode->GetOuter()->GetName() : TEXT("(null)"), StackNode ? *StackNode->GetName() : TEXT("(null)"))
748     Вызывает SerializeExpr( ScriptIndex )
749     Вызывает Ar.Logf(TEXT("Params:"))
750     Цикл с условием — while (SerializeExpr(ScriptIndex) != EX_EndFunctionParms)
754     Выходит из ближайшего цикла или switch — break;
756   Ветка EX_VirtualFunction
758     Объявляет — FString FunctionName = ReadName(ScriptIndex);
759     Вызывает Ar.Logf(TEXT("%s $%X: Virtual Function named %s"), *Indents, (int32)Opcode, *FunctionName)
761     Цикл с условием — while (SerializeExpr(ScriptIndex) != EX_EndFunctionParms)
764     Выходит из ближайшего цикла или switch — break;
766   Ветка EX_ClassContext
767   Ветка EX_Context
768   Ветка EX_Context_FailSilent
770     Вызывает Ar.Logf(TEXT("%s $%X: %s"), *Indents, (int32)Opcode, Opcode == EX_ClassContext ? TEXT("Class Context") : TEXT("Context"))
771     Вызывает AddIndent()
774     Вызывает Ar.Logf(TEXT("%s ObjectExpression:"), *Indents)
775     Вызывает SerializeExpr( ScriptIndex )
777     Если (Opcode == EX_Context_FailSilent)
779       Вызывает Ar.Logf(TEXT(" Can fail silently on access none "))
783     Объявляет — CodeSkipSizeType SkipCount = ReadSkipCount(ScriptIndex);
784     Вызывает Ar.Logf(TEXT("%s Skip 0x%X bytes to offset 0x%X"), *Indents, SkipCount, ScriptIndex + sizeof(FField*) + SkipCount)
787     Объявляет — FField* Field = ReadPointer<FField>(ScriptIndex);
788     Вызывает Ar.Logf(TEXT("%s R-Value Property: %s"), *Indents, Field ? *Field->GetName() : TEXT("(null)"))
791     Вызывает Ar.Logf(TEXT("%s ContextExpression:"), *Indents)
792     Вызывает SerializeExpr( ScriptIndex )
794     Вызывает DropIndent()
795     Выходит из ближайшего цикла или switch — break;
797   Ветка EX_IntConst
799     Объявляет — int32 ConstValue = ReadINT(ScriptIndex);
800     Вызывает Ar.Logf(TEXT("%s $%X: literal int32 %d"), *Indents, (int32)Opcode, ConstValue)
801     Выходит из ближайшего цикла или switch — break;
803   Ветка EX_Int64Const
805     Объявляет — int64 ConstValue = ReadQWORD(ScriptIndex);
806     Вызывает Ar.Logf(TEXT("%s $%X: literal int64 0x%" INT64_X_FMT), *Indents, (int32)Opcode, ConstValue)
807     Выходит из ближайшего цикла или switch — break;
809   Ветка EX_UInt64Const
811     Объявляет — uint64 ConstValue = ReadQWORD(ScriptIndex);
812     Вызывает Ar.Logf(TEXT("%s $%X: literal uint64 0x%" UINT64_X_FMT), *Indents, (int32)Opcode, ConstValue)
813     Выходит из ближайшего цикла или switch — break;
815   Ветка EX_SkipOffsetConst
817     Объявляет — CodeSkipSizeType ConstValue = ReadSkipCount(ScriptIndex);
818     Вызывает Ar.Logf(TEXT("%s $%X: literal CodeSkipSizeType 0x%X"), *Indents, (int32)Opcode, ConstValue)
819     Выходит из ближайшего цикла или switch — break;
821   Ветка EX_FloatConst
823     Объявляет — float ConstValue = ReadFLOAT(ScriptIndex);
824     Вызывает Ar.Logf(TEXT("%s $%X: literal float %f"), *Indents, (int32)Opcode, ConstValue)
825     Выходит из ближайшего цикла или switch — break;
827   Ветка EX_DoubleConst
829     Объявляет — double ConstValue = ReadDOUBLE(ScriptIndex);
830     Вызывает Ar.Logf(TEXT("%s $%X: literal double %lf"), *Indents, (int32)Opcode, ConstValue)
831     Выходит из ближайшего цикла или switch — break;
833   Ветка EX_StringConst
835     Объявляет — FString ConstValue = ReadString8(ScriptIndex);
836     Вызывает Ar.Logf(TEXT("%s $%X: literal ansi string \"%s\""), *Indents, (int32)Opcode, *ConstValue)
837     Выходит из ближайшего цикла или switch — break;
839   Ветка EX_UnicodeStringConst
841     Объявляет — FString ConstValue = ReadString16(ScriptIndex);
842     Вызывает Ar.Logf(TEXT("%s $%X: literal unicode string \"%s\""), *Indents, (int32)Opcode, *ConstValue)
843     Выходит из ближайшего цикла или switch — break;
845   Ветка EX_TextConst
848     Объявляет — const EBlueprintTextLiteralType TextLiteralType = (EBlueprintTextLiteralType)Script[ScriptIndex++];
850     Выбор ветви — switch (TextLiteralType)
852       Ветка EBlueprintTextLiteralType::Empty
854         Вызывает Ar.Logf(TEXT("%s $%X: literal text - empty"), *Indents, (int32)Opcode)
856         Выходит из ближайшего цикла или switch — break;
858       Ветка EBlueprintTextLiteralType::LocalizedText
859       Ветка EBlueprintTextLiteralType::LocalizedTextWithNotes
861         Объявляет — const FString SourceString = ReadString(ScriptIndex);
862         Объявляет — const FString KeyString = ReadString(ScriptIndex);
863         Объявляет — const FString Namespace = ReadString(ScriptIndex);
864         Если (TextLiteralType == EBlueprintTextLiteralType::LocalizedTextWithNotes)
866           Объявляет — const FString DevNotes = ReadString(ScriptIndex);
867           Вызывает Ar.Logf(TEXT("%s $%X: literal text - localized text { namespace: \"%s\", key: \"%s\", source: \"%s\", devnotes: \"%s\" }"), *Indents, (int32)Opcode, *Namespace, *KeyString, *SourceString, *DevNotes)
869         Иначе
871           Вызывает Ar.Logf(TEXT("%s $%X: literal text - localized text { namespace: \"%s\", key: \"%s\", source: \"%s\" }"), *Indents, (int32)Opcode, *Namespace, *KeyString, *SourceString)
874         Выходит из ближайшего цикла или switch — break;
876       Ветка EBlueprintTextLiteralType::InvariantText
878         Объявляет — const FString SourceString = ReadString(ScriptIndex);
879         Вызывает Ar.Logf(TEXT("%s $%X: literal text - invariant text: \"%s\""), *Indents, (int32)Opcode, *SourceString)
881         Выходит из ближайшего цикла или switch — break;
883       Ветка EBlueprintTextLiteralType::LiteralString
885         Объявляет — const FString SourceString = ReadString(ScriptIndex);
886         Вызывает Ar.Logf(TEXT("%s $%X: literal text - literal string: \"%s\""), *Indents, (int32)Opcode, *SourceString)
888         Выходит из ближайшего цикла или switch — break;
890       Ветка EBlueprintTextLiteralType::StringTableEntry
892         Вызывает ReadPointer<UObject>(ScriptIndex)
893         Объявляет — const FString TableIdString = ReadString(ScriptIndex);
894         Объявляет — const FString KeyString = ReadString(ScriptIndex);
895         Вызывает Ar.Logf(TEXT("%s $%X: literal text - string table entry { tableid: \"%s\", key: \"%s\" }"), *Indents, (int32)Opcode, *TableIdString, *KeyString)
897         Выходит из ближайшего цикла или switch — break;
899       Ветка default
900         Вызывает checkf(false, TEXT("Unknown EBlueprintTextLiteralType! Please update FKismetBytecodeDisassembler::ProcessCommon to handle this type of text."))
901         Выходит из ближайшего цикла или switch — break;
903     Выходит из ближайшего цикла или switch — break;
905   Ветка EX_PropertyConst
907     Объявляет — FProperty* Pointer = ReadPointer<FProperty>(ScriptIndex);
908     Вызывает Ar.Logf(TEXT("%s $%X: EX_PropertyConst (%p:%s)"), *Indents, (int32)Opcode, Pointer, Pointer ? *Pointer->GetName() : TEXT("(null)"))
909     Выходит из ближайшего цикла или switch — break;
911   Ветка EX_ObjectConst
913     Объявляет — UObject* Pointer = ReadPointer<UObject>(ScriptIndex);
914     Вызывает Ar.Logf(TEXT("%s $%X: EX_ObjectConst (%p:%s)"), *Indents, (int32)Opcode, Pointer, Pointer ? (Pointer->IsValidLowLevel() ? *Pointer->GetFullName() : TEXT("(not a valid object)")) : TEXT("(null)"))
915     Выходит из ближайшего цикла или switch — break;
917   Ветка EX_SoftObjectConst
919     Вызывает Ar.Logf(TEXT("%s $%X: EX_SoftObjectConst"), *Indents, (int32)Opcode)
920     Вызывает SerializeExpr(ScriptIndex)
921     Выходит из ближайшего цикла или switch — break;
923   Ветка EX_FieldPathConst
925     Вызывает Ar.Logf(TEXT("%s $%X: EX_FieldPathConst"), *Indents, (int32)Opcode)
926     Вызывает SerializeExpr(ScriptIndex)
927     Выходит из ближайшего цикла или switch — break;
929   Ветка EX_NameConst
931     Объявляет — FString ConstValue = ReadName(ScriptIndex);
932     Вызывает Ar.Logf(TEXT("%s $%X: literal name %s"), *Indents, (int32)Opcode, *ConstValue)
933     Выходит из ближайшего цикла или switch — break;
935   Ветка EX_RotationConst
937     Объявляет — const FRotator Rotator = ReadFROTATOR(ScriptIndex);
938     Вызывает Ar.Logf(TEXT("%s $%X: literal rotation (%f,%f,%f)"), *Indents, (int32)Opcode, Rotator.Pitch, Rotator.Yaw, Rotator.Roll)
939     Выходит из ближайшего цикла или switch — break;
941   Ветка EX_VectorConst
943     Объявляет — FVector Vec = ReadFVECTOR(ScriptIndex);
944     Вызывает Ar.Logf(TEXT("%s $%X: literal vector (%f,%f,%f)"), *Indents, (int32)Opcode, Vec.X, Vec.Y, Vec.Z)
945     Выходит из ближайшего цикла или switch — break;
947   Ветка EX_Vector3fConst
949     Объявляет — FVector3f Vec = (FVector3f)ReadFVECTOR(ScriptIndex);
950     Вызывает Ar.Logf(TEXT("%s $%X: literal float vector (%f,%f,%f)"), *Indents, (int32)Opcode, Vec.X, Vec.Y, Vec.Z)
951     Выходит из ближайшего цикла или switch — break;
953   Ветка EX_TransformConst
955     Объявляет — const FTransform Transform = ReadFTRANSFORM(ScriptIndex);
956     Объявляет — const FQuat Rotation = Transform.GetRotation();
957     Объявляет — const FVector Translation = Transform.GetTranslation();
958     Объявляет — const FVector Scale = Transform.GetScale3D();
959     Вызывает Ar.Logf(TEXT("%s $%X: literal transform R(%f,%f,%f,%f) T(%f,%f,%f) S(%f,%f,%f)"), *Indents, (int32)Opcode, Rotation.X, Rotation.Y, Rotation.Z, Rotation.W, Translation.X, Translation.Y, Translation.Z, Scale.X, Scale.Y, Scale.Z)
965     Выходит из ближайшего цикла или switch — break;
967   Ветка EX_StructConst
969     Объявляет — UScriptStruct* Struct = ReadPointer<UScriptStruct>(ScriptIndex);
970     Объявляет — int32 SerializedSize = ReadINT(ScriptIndex);
971     Вызывает Ar.Logf(TEXT("%s $%X: literal struct %s (serialized size: %d)"), *Indents, (int32)Opcode, *Struct->GetName(), SerializedSize)
972     Цикл с условием — while (SerializeExpr(ScriptIndex) != EX_EndStructConst)
976     Выходит из ближайшего цикла или switch — break;
978   Ветка EX_SetArray
980     Вызывает Ar.Logf(TEXT("%s $%X: set array"), *Indents, (int32)Opcode)
981     Вызывает SerializeExpr(ScriptIndex)
982     Цикл с условием — while (SerializeExpr(ScriptIndex) != EX_EndArray)
986     Выходит из ближайшего цикла или switch — break;
988   Ветка EX_ArrayConst
990     Объявляет — FProperty* InnerProp = ReadPointer<FProperty>(ScriptIndex);
991     Объявляет — int32 Num = ReadINT(ScriptIndex);
992     Вызывает Ar.Logf(TEXT("%s $%X: set array const - elements number: %d, inner property: %s"), *Indents, (int32)Opcode, Num, *GetNameSafe(InnerProp))
993     Цикл с условием — while (SerializeExpr(ScriptIndex) != EX_EndArrayConst)
997     Выходит из ближайшего цикла или switch — break;
999   Ветка EX_BitFieldConst
1001     Объявляет — FProperty* BitProperty = ReadPointer<FProperty>(ScriptIndex);
1002     Объявляет — uint8 ConstValue = ReadBYTE(ScriptIndex);
1003     Вызывает Ar.Logf(TEXT("%s $%X: set bit property %s to value %d"), *Indents, (int32)Opcode, *GetNameSafe(BitProperty), ConstValue)
1004     Выходит из ближайшего цикла или switch — break;
1006   Ветка EX_ByteConst
1008     Объявляет — uint8 ConstValue = ReadBYTE(ScriptIndex);
1009     Вызывает Ar.Logf(TEXT("%s $%X: literal byte %d"), *Indents, (int32)Opcode, ConstValue)
1010     Выходит из ближайшего цикла или switch — break;
1012   Ветка EX_IntConstByte
1014     Объявляет — int32 ConstValue = ReadBYTE(ScriptIndex);
1015     Вызывает Ar.Logf(TEXT("%s $%X: literal int %d"), *Indents, (int32)Opcode, ConstValue)
1016     Выходит из ближайшего цикла или switch — break;
1018   Ветка EX_MetaCast
1020     Объявляет — UClass* Class = ReadPointer<UClass>(ScriptIndex);
1021     Вызывает Ar.Logf(TEXT("%s $%X: MetaCast to %s of expr:"), *Indents, (int32)Opcode, *Class->GetName())
1022     Вызывает SerializeExpr( ScriptIndex )
1023     Выходит из ближайшего цикла или switch — break;
1025   Ветка EX_DynamicCast
1027     Объявляет — UClass* Class = ReadPointer<UClass>(ScriptIndex);
1028     Вызывает Ar.Logf(TEXT("%s $%X: DynamicCast to %s of expr:"), *Indents, (int32)Opcode, *Class->GetName())
1029     Вызывает SerializeExpr( ScriptIndex )
1030     Выходит из ближайшего цикла или switch — break;
1032   Ветка EX_JumpIfNot
1035     Объявляет — CodeSkipSizeType SkipCount = ReadSkipCount(ScriptIndex);
1037     Вызывает Ar.Logf(TEXT("%s $%X: Jump to offset 0x%X if not expr:"), *Indents, (int32)Opcode, SkipCount)
1040     Вызывает SerializeExpr( ScriptIndex )
1041     Выходит из ближайшего цикла или switch — break;
1043   Ветка EX_Assert
1045     Объявляет — uint16 LineNumber = ReadWORD(ScriptIndex);
1046     Объявляет — uint8 InDebugMode = ReadBYTE(ScriptIndex);
1048     Вызывает Ar.Logf(TEXT("%s $%X: assert at line %d, in debug mode = %d with expr:"), *Indents, (int32)Opcode, LineNumber, InDebugMode)
1049     Вызывает SerializeExpr( ScriptIndex )
1050     Выходит из ближайшего цикла или switch — break;
1052   Ветка EX_Skip
1054     Объявляет — CodeSkipSizeType W = ReadSkipCount(ScriptIndex);
1055     Вызывает Ar.Logf(TEXT("%s $%X: possibly skip 0x%X bytes of expr:"), *Indents, (int32)Opcode, W)
1058     Вызывает SerializeExpr( ScriptIndex )
1060     Выходит из ближайшего цикла или switch — break;
1062   Ветка EX_InstanceDelegate
1065     Объявляет — FString FuncName = ReadName(ScriptIndex);
1067     Вызывает Ar.Logf(TEXT("%s $%X: instance delegate function named %s"), *Indents, (int32)Opcode, *FuncName)
1068     Выходит из ближайшего цикла или switch — break;
1070   Ветка EX_AddMulticastDelegate
1072     Вызывает Ar.Logf(TEXT("%s $%X: Add MC delegate"), *Indents, (int32)Opcode)
1073     Вызывает SerializeExpr( ScriptIndex )
1074     Вызывает SerializeExpr( ScriptIndex )
1075     Выходит из ближайшего цикла или switch — break;
1077   Ветка EX_RemoveMulticastDelegate
1079     Вызывает Ar.Logf(TEXT("%s $%X: Remove MC delegate"), *Indents, (int32)Opcode)
1080     Вызывает SerializeExpr( ScriptIndex )
1081     Вызывает SerializeExpr( ScriptIndex )
1082     Выходит из ближайшего цикла или switch — break;
1084   Ветка EX_ClearMulticastDelegate
1086     Вызывает Ar.Logf(TEXT("%s $%X: Clear MC delegate"), *Indents, (int32)Opcode)
1087     Вызывает SerializeExpr( ScriptIndex )
1088     Выходит из ближайшего цикла или switch — break;
1090   Ветка EX_BindDelegate
1093     Объявляет — FString FuncName = ReadName(ScriptIndex);
1095     Вызывает Ar.Logf(TEXT("%s $%X: BindDelegate '%s' "), *Indents, (int32)Opcode, *FuncName)
1097     Вызывает Ar.Logf(TEXT("%s Delegate:"), *Indents)
1098     Вызывает SerializeExpr( ScriptIndex )
1100     Вызывает Ar.Logf(TEXT("%s Object:"), *Indents)
1101     Вызывает SerializeExpr( ScriptIndex )
1103     Выходит из ближайшего цикла или switch — break;
1105   Ветка EX_PushExecutionFlow
1107     Объявляет — CodeSkipSizeType SkipCount = ReadSkipCount(ScriptIndex);
1108     Вызывает Ar.Logf(TEXT("%s $%X: FlowStack.Push(0x%X);"), *Indents, (int32)Opcode, SkipCount)
1109     Выходит из ближайшего цикла или switch — break;
1111   Ветка EX_PopExecutionFlow
1113     Вызывает Ar.Logf(TEXT("%s $%X: if (FlowStack.Num()) { jump to statement at FlowStack.Pop(); } else { ERROR!!! }"), *Indents, (int32)Opcode)
1114     Выходит из ближайшего цикла или switch — break;
1116   Ветка EX_PopExecutionFlowIfNot
1118     Вызывает Ar.Logf(TEXT("%s $%X: if (!condition) { if (FlowStack.Num()) { jump to statement at FlowStack.Pop(); } else { ERROR!!! } }"), *Indents, (int32)Opcode)
1120     Вызывает SerializeExpr( ScriptIndex )
1121     Выходит из ближайшего цикла или switch — break;
1123   Ветка EX_Breakpoint
1125     Вызывает Ar.Logf(TEXT("%s $%X: <<< BREAKPOINT >>>"), *Indents, (int32)Opcode)
1126     Выходит из ближайшего цикла или switch — break;
1128   Ветка EX_WireTracepoint
1130     Вызывает Ar.Logf(TEXT("%s $%X: .. wire debug site .."), *Indents, (int32)Opcode)
1131     Выходит из ближайшего цикла или switch — break;
1133   Ветка EX_InstrumentationEvent
1135     Объявляет — const uint8 EventType = ReadBYTE(ScriptIndex);
1136     Выбор ветви — switch (EventType)
1138       Ветка EScriptInstrumentation::InlineEvent
1139         Вызывает Ar.Logf(TEXT("%s $%X: .. instrumented inline event .."), *Indents, (int32)Opcode)
1140         Выходит из ближайшего цикла или switch — break;
1141       Ветка EScriptInstrumentation::Stop
1142         Вызывает Ar.Logf(TEXT("%s $%X: .. instrumented event stop .."), *Indents, (int32)Opcode)
1143         Выходит из ближайшего цикла или switch — break;
1144       Ветка EScriptInstrumentation::PureNodeEntry
1145         Вызывает Ar.Logf(TEXT("%s $%X: .. instrumented pure node entry site .."), *Indents, (int32)Opcode)
1146         Выходит из ближайшего цикла или switch — break;
1147       Ветка EScriptInstrumentation::NodeDebugSite
1148         Вызывает Ar.Logf(TEXT("%s $%X: .. instrumented debug site .."), *Indents, (int32)Opcode)
1149         Выходит из ближайшего цикла или switch — break;
1150       Ветка EScriptInstrumentation::NodeEntry
1151         Вызывает Ar.Logf(TEXT("%s $%X: .. instrumented wire entry site .."), *Indents, (int32)Opcode)
1152         Выходит из ближайшего цикла или switch — break;
1153       Ветка EScriptInstrumentation::NodeExit
1154         Вызывает Ar.Logf(TEXT("%s $%X: .. instrumented wire exit site .."), *Indents, (int32)Opcode)
1155         Выходит из ближайшего цикла или switch — break;
1156       Ветка EScriptInstrumentation::PushState
1157         Вызывает Ar.Logf(TEXT("%s $%X: .. push execution state .."), *Indents, (int32)Opcode)
1158         Выходит из ближайшего цикла или switch — break;
1159       Ветка EScriptInstrumentation::RestoreState
1160         Вызывает Ar.Logf(TEXT("%s $%X: .. restore execution state .."), *Indents, (int32)Opcode)
1161         Выходит из ближайшего цикла или switch — break;
1162       Ветка EScriptInstrumentation::ResetState
1163         Вызывает Ar.Logf(TEXT("%s $%X: .. reset execution state .."), *Indents, (int32)Opcode)
1164         Выходит из ближайшего цикла или switch — break;
1165       Ветка EScriptInstrumentation::SuspendState
1166         Вызывает Ar.Logf(TEXT("%s $%X: .. suspend execution state .."), *Indents, (int32)Opcode)
1167         Выходит из ближайшего цикла или switch — break;
1168       Ветка EScriptInstrumentation::PopState
1169         Вызывает Ar.Logf(TEXT("%s $%X: .. pop execution state .."), *Indents, (int32)Opcode)
1170         Выходит из ближайшего цикла или switch — break;
1171       Ветка EScriptInstrumentation::TunnelEndOfThread
1172         Вызывает Ar.Logf(TEXT("%s $%X: .. tunnel end of thread .."), *Indents, (int32)Opcode)
1173         Выходит из ближайшего цикла или switch — break;
1175     Выходит из ближайшего цикла или switch — break;
1177   Ветка EX_Tracepoint
1179     Вызывает Ar.Logf(TEXT("%s $%X: .. debug site .."), *Indents, (int32)Opcode)
1180     Выходит из ближайшего цикла или switch — break;
1182   Ветка EX_SwitchValue
1184     Объявляет — const uint16 NumCases = ReadWORD(ScriptIndex);
1185     Объявляет — const CodeSkipSizeType AfterSkip = ReadSkipCount(ScriptIndex);
1187     Вызывает Ar.Logf(TEXT("%s $%X: Switch Value %d cases, end in 0x%X"), *Indents, (int32)Opcode, NumCases, AfterSkip)
1188     Вызывает AddIndent()
1189     Вызывает Ar.Logf(TEXT("%s Index:"), *Indents)
1190     Вызывает SerializeExpr(ScriptIndex)
1192     Цикл — for (uint16 CaseIndex = 0; CaseIndex < NumCases; ++CaseIndex)
1194       Вызывает Ar.Logf(TEXT("%s [%d] Case Index (label: 0x%X):"), *Indents, CaseIndex, ScriptIndex)
1195       Вызывает SerializeExpr(ScriptIndex)
1196       Объявляет — const CodeSkipSizeType OffsetToNextCase = ReadSkipCount(ScriptIndex);
1197       Вызывает Ar.Logf(TEXT("%s [%d] Offset to the next case: 0x%X"), *Indents, CaseIndex, OffsetToNextCase)
1198       Вызывает Ar.Logf(TEXT("%s [%d] Case Result:"), *Indents, CaseIndex)
1199       Вызывает SerializeExpr(ScriptIndex)
1202     Вызывает Ar.Logf(TEXT("%s Default result (label: 0x%X):"), *Indents, ScriptIndex)
1203     Вызывает SerializeExpr(ScriptIndex)
1204     Вызывает Ar.Logf(TEXT("%s (label: 0x%X)"), *Indents, ScriptIndex)
1205     Вызывает DropIndent()
1206     Выходит из ближайшего цикла или switch — break;
1208   Ветка EX_ArrayGetByRef
1210     Вызывает Ar.Logf(TEXT("%s $%X: Array Get-by-Ref Index"), *Indents, (int32)Opcode)
1211     Вызывает AddIndent()
1212     Вызывает SerializeExpr(ScriptIndex)
1213     Вызывает SerializeExpr(ScriptIndex)
1214     Вызывает DropIndent()
1215     Выходит из ближайшего цикла или switch — break;
1217   Ветка EX_AutoRtfmTransact
1220     Объявляет — int32 Value = ReadINT(ScriptIndex);
1221     Объявляет — CodeSkipSizeType SkipCount = ReadSkipCount(ScriptIndex);
1223     Вызывает Ar.Logf(TEXT("%s $%X: AutoRtfmTransact %d to offset 0x%X"), *Indents, (int32)Opcode, Value, SkipCount)
1225     Цикл с условием — while (SerializeExpr(ScriptIndex) != EX_AutoRtfmStopTransact)
1229     Выходит из ближайшего цикла или switch — break;
1231   Ветка EX_AutoRtfmStopTransact
1233     Объявляет — int32 Value = ReadINT(ScriptIndex);
1234     Объявляет — EAutoRtfmStopTransactMode Mode = EAutoRtfmStopTransactMode(ReadBYTE(ScriptIndex));
1236     Объявляет — const TCHAR* ModeText = TEXT("");
1237     Выбор ветви — switch(Mode)
1239       Ветка EAutoRtfmStopTransactMode::GracefulExit
1239         Записывает в ModeText значение TEXT("GracefulExit")
1239         Выходит из ближайшего цикла или switch — break;
1240       Ветка EAutoRtfmStopTransactMode::AbortingExit
1240         Записывает в ModeText значение TEXT("AbortingExit")
1240         Выходит из ближайшего цикла или switch — break;
1241       Ветка EAutoRtfmStopTransactMode::AbortingExitAndAbortParent
1241         Записывает в ModeText значение TEXT("AbortingExitAndAbortParent")
1241         Выходит из ближайшего цикла или switch — break;
1244     Вызывает Ar.Logf(TEXT("%s $%X: EX_AutoRtfmStopTransact (%s) %d"), *Indents, (int32)Opcode, ModeText, Value)
1245     Выходит из ближайшего цикла или switch — break;
1247   Ветка EX_AutoRtfmAbortIfNot
1249     Вызывает Ar.Logf(TEXT("%s $%X: EX_AutoRtfmAbortIfNot"), *Indents, (int32)Opcode)
1250     Вызывает SerializeExpr(ScriptIndex)
1251     Выходит из ближайшего цикла или switch — break;
1253   Ветка EX_AutoRtfmAbort
1255     Вызывает Ar.Logf(TEXT("%s $%X: EX_AutoRtfmAbort"), *Indents, (int32)Opcode)
1256     Выходит из ближайшего цикла или switch — break;
1258   Ветка default
1261     Вызывает UE_LOGF(LogScriptDisassembler, Warning, "Unknown bytecode 0x%02X; ignoring it", (uint8)Opcode )
1262     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-961212"></a>

## FKismetBytecodeDisassembler::ProcessCommon::__anonaebf40aa0302

Source/Developer/ScriptDisassembler/Private/ScriptDisassembler.cpp, строка 255 · function

```
FKismetBytecodeDisassembler::ProcessCommon::__anonaebf40aa0302(FStringView VariableDescription)
```

Лямбда AST · строки 255–317

```
254 Захват лямбды — [&ScriptIndex, Opcode, this]
256 Объявляет — FProperty* PropertyPtr = ReadPointer<FProperty>(ScriptIndex);
257 Объявляет — FString PropertyName = TEXT("(null)");
258 Объявляет — FString PropertyType = TEXT("(null)");
259 Объявляет — FString ParameterType;
261 Если (PropertyPtr)
263   Записывает в PropertyName значение PropertyPtr->GetName()
265   Объявляет — FString ExtendedPropertyType;
266   Записывает в PropertyType значение PropertyPtr->GetCPPType(&ExtendedPropertyType)
267   Обновляет PropertyType операцией += с ExtendedPropertyType
269   Если (PropertyPtr->HasAnyPropertyFlags(CPF_ParmFlags))
271     Записывает в ParameterType значение TEXT("(")
272     Если (PropertyPtr->HasAnyPropertyFlags(CPF_Parm))
274       Обновляет ParameterType операцией += с TEXT("Parameter,")
277     Если (PropertyPtr->HasAnyPropertyFlags(CPF_OutParm))
279       Обновляет ParameterType операцией += с TEXT("Out,")
282     Если (PropertyPtr->HasAnyPropertyFlags(CPF_ReturnParm))
284       Обновляет ParameterType операцией += с TEXT("Return,")
287     Если (PropertyPtr->HasAnyPropertyFlags(CPF_RequiredParm))
289       Обновляет ParameterType операцией += с TEXT("Required,")
292     Если (PropertyPtr->HasAnyPropertyFlags(CPF_ReferenceParm))
294       Обновляет ParameterType операцией += с TEXT("Reference,")
297     Если (PropertyPtr->HasAnyPropertyFlags(CPF_ConstParm))
299       Обновляет ParameterType операцией += с TEXT("Const,")
302     Объявляет — int32 LastCommaLocation = ParameterType.Len() - 1;
303     Вызывает check(LastCommaLocation > 0)
304     Записывает в ParameterType[LastCommaLocation] значение TCHAR(')')
308 Объявляет — FString Output = FString::Printf(TEXT("%s $%X: %s of type %s named %s."), *Indents, (int32)Opcode, VariableDescription.GetData(), *PropertyType, *PropertyName);
311 Если (ParameterType.Len() > 0)
313   Обновляет Output операцией += с FString::Printf(TEXT(" Parameter flags: %s."), *ParameterType)
316 Вызывает Ar.Logf(TEXT("%s"), *Output)
```

<a id="sym-961213"></a>

## FKismetBytecodeDisassembler::InitTables

Source/Developer/ScriptDisassembler/Private/ScriptDisassembler.cpp, строка 1267 · function

```
void FKismetBytecodeDisassembler::InitTables()
```

AST · строки 1267–1269

```
1268 Пустое тело функции.
```

<a id="sym-961214"></a>

## FKismetBytecodeDisassembler::FKismetBytecodeDisassembler

Source/Developer/ScriptDisassembler/Public/ScriptDisassembler.h, строка 37 · prototype

```
FKismetBytecodeDisassembler::FKismetBytecodeDisassembler(FOutputDevice & InAr)
```

[Разбор связанной реализации](symbols-0962.md#sym-961192)

Комментарий исходника

```
Construct a disassembler that will output to the specified archive.

@param	InAr	The archive to emit disassembled bytecode to.
```

<a id="sym-961215"></a>

## FKismetBytecodeDisassembler::DisassembleStructure

Source/Developer/ScriptDisassembler/Public/ScriptDisassembler.h, строка 44 · prototype

```
void FKismetBytecodeDisassembler::DisassembleStructure(UFunction * Source)
```

[Разбор связанной реализации](symbols-0962.md#sym-961193)

Комментарий исходника

```
Disassemble all of the script code in a single structure.

@param [in,out]	Source	The structure to disassemble.
```

<a id="sym-961216"></a>

## FKismetBytecodeDisassembler::DisassembleAllFunctionsInClasses

Source/Developer/ScriptDisassembler/Public/ScriptDisassembler.h, строка 52 · prototype

```
void FKismetBytecodeDisassembler::DisassembleAllFunctionsInClasses(FOutputDevice & Ar,const FString & ClassnameSubstring)
```

[Разбор связанной реализации](symbols-0962.md#sym-961194)

Комментарий исходника

```
Disassemble all functions in any classes that have matching names.

@param	InAr	The archive to emit disassembled bytecode to.
@param	ClassnameSubstring	A class must contain this substring to be disassembled.
```

<a id="sym-961217"></a>

## FKismetBytecodeDisassembler::ReadINT

Source/Developer/ScriptDisassembler/Public/ScriptDisassembler.h, строка 56 · prototype

```
int32 FKismetBytecodeDisassembler::ReadINT(int32 & ScriptIndex)
```

[Разбор связанной реализации](symbols-0962.md#sym-961196)

Комментарий исходника

```
Reading functions
```

<a id="sym-961218"></a>

## FKismetBytecodeDisassembler::ReadQWORD

Source/Developer/ScriptDisassembler/Public/ScriptDisassembler.h, строка 57 · prototype

```
uint64 FKismetBytecodeDisassembler::ReadQWORD(int32 & ScriptIndex)
```

[Разбор связанной реализации](symbols-0962.md#sym-961197)

<a id="sym-961219"></a>

## FKismetBytecodeDisassembler::ReadBYTE

Source/Developer/ScriptDisassembler/Public/ScriptDisassembler.h, строка 58 · prototype

```
uint8 FKismetBytecodeDisassembler::ReadBYTE(int32 & ScriptIndex)
```

[Разбор связанной реализации](symbols-0962.md#sym-961198)

<a id="sym-961220"></a>

## FKismetBytecodeDisassembler::ReadName

Source/Developer/ScriptDisassembler/Public/ScriptDisassembler.h, строка 59 · prototype

```
FString FKismetBytecodeDisassembler::ReadName(int32 & ScriptIndex)
```

[Разбор связанной реализации](symbols-0962.md#sym-961199)

<a id="sym-961221"></a>

## FKismetBytecodeDisassembler::ReadWORD

Source/Developer/ScriptDisassembler/Public/ScriptDisassembler.h, строка 60 · prototype

```
uint16 FKismetBytecodeDisassembler::ReadWORD(int32 & ScriptIndex)
```

[Разбор связанной реализации](symbols-0962.md#sym-961200)

<a id="sym-961222"></a>

## FKismetBytecodeDisassembler::ReadFLOAT

Source/Developer/ScriptDisassembler/Public/ScriptDisassembler.h, строка 61 · prototype

```
float FKismetBytecodeDisassembler::ReadFLOAT(int32 & ScriptIndex)
```

[Разбор связанной реализации](symbols-0962.md#sym-961201)

<a id="sym-961223"></a>

## FKismetBytecodeDisassembler::ReadDOUBLE

Source/Developer/ScriptDisassembler/Public/ScriptDisassembler.h, строка 62 · prototype

```
double FKismetBytecodeDisassembler::ReadDOUBLE(int32 & ScriptIndex)
```

[Разбор связанной реализации](symbols-0962.md#sym-961202)

<a id="sym-961224"></a>

## FKismetBytecodeDisassembler::ReadFVECTOR

Source/Developer/ScriptDisassembler/Public/ScriptDisassembler.h, строка 63 · prototype

```
FVector FKismetBytecodeDisassembler::ReadFVECTOR(int32 & ScriptIndex)
```

[Разбор связанной реализации](symbols-0962.md#sym-961203)

<a id="sym-961225"></a>

## FKismetBytecodeDisassembler::ReadFROTATOR

Source/Developer/ScriptDisassembler/Public/ScriptDisassembler.h, строка 64 · prototype

```
FRotator FKismetBytecodeDisassembler::ReadFROTATOR(int32 & ScriptIndex)
```

[Разбор связанной реализации](symbols-0962.md#sym-961204)

<a id="sym-961226"></a>

## FKismetBytecodeDisassembler::ReadFQUAT

Source/Developer/ScriptDisassembler/Public/ScriptDisassembler.h, строка 65 · prototype

```
FQuat FKismetBytecodeDisassembler::ReadFQUAT(int32 & ScriptIndex)
```

[Разбор связанной реализации](symbols-0962.md#sym-961205)

<a id="sym-961227"></a>

## FKismetBytecodeDisassembler::ReadFTRANSFORM

Source/Developer/ScriptDisassembler/Public/ScriptDisassembler.h, строка 66 · prototype

```
FTransform FKismetBytecodeDisassembler::ReadFTRANSFORM(int32 & ScriptIndex)
```

[Разбор связанной реализации](symbols-0962.md#sym-961206)

<a id="sym-961228"></a>

## FKismetBytecodeDisassembler::ReadSkipCount

Source/Developer/ScriptDisassembler/Public/ScriptDisassembler.h, строка 67 · prototype

```
CodeSkipSizeType FKismetBytecodeDisassembler::ReadSkipCount(int32 & ScriptIndex)
```

[Разбор связанной реализации](symbols-0962.md#sym-961207)

<a id="sym-961229"></a>

## FKismetBytecodeDisassembler::ReadString

Source/Developer/ScriptDisassembler/Public/ScriptDisassembler.h, строка 68 · prototype

```
FString FKismetBytecodeDisassembler::ReadString(int32 & ScriptIndex)
```

[Разбор связанной реализации](symbols-0962.md#sym-961208)

<a id="sym-961230"></a>

## FKismetBytecodeDisassembler::ReadString8

Source/Developer/ScriptDisassembler/Public/ScriptDisassembler.h, строка 69 · prototype

```
FString FKismetBytecodeDisassembler::ReadString8(int32 & ScriptIndex)
```

[Разбор связанной реализации](symbols-0962.md#sym-961209)

<a id="sym-961231"></a>

## FKismetBytecodeDisassembler::ReadString16

Source/Developer/ScriptDisassembler/Public/ScriptDisassembler.h, строка 70 · prototype

```
FString FKismetBytecodeDisassembler::ReadString16(int32 & ScriptIndex)
```

[Разбор связанной реализации](symbols-0962.md#sym-961210)

<a id="sym-961232"></a>

## FKismetBytecodeDisassembler::SerializeExpr

Source/Developer/ScriptDisassembler/Public/ScriptDisassembler.h, строка 72 · prototype

```
EExprToken FKismetBytecodeDisassembler::SerializeExpr(int32 & ScriptIndex)
```

[Разбор связанной реализации](symbols-0962.md#sym-961195)

<a id="sym-961233"></a>

## FKismetBytecodeDisassembler::ProcessCommon

Source/Developer/ScriptDisassembler/Public/ScriptDisassembler.h, строка 73 · prototype

```
void FKismetBytecodeDisassembler::ProcessCommon(int32 & ScriptIndex,EExprToken Opcode)
```

[Разбор связанной реализации](symbols-0962.md#sym-961211)

<a id="sym-961234"></a>

## FKismetBytecodeDisassembler::InitTables

Source/Developer/ScriptDisassembler/Public/ScriptDisassembler.h, строка 75 · prototype

```
void FKismetBytecodeDisassembler::InitTables()
```

[Разбор связанной реализации](symbols-0962.md#sym-961213)

<a id="sym-961235"></a>

## FKismetBytecodeDisassembler::Skip

Source/Developer/ScriptDisassembler/Public/ScriptDisassembler.h, строка 78 · function

```
void FKismetBytecodeDisassembler::Skip(int32 & ScriptIndex)
```

AST · строки 78–81

```
80 Обновляет ScriptIndex операцией += с sizeof(T)
```

<a id="sym-961236"></a>

## FKismetBytecodeDisassembler::AddIndent

Source/Developer/ScriptDisassembler/Public/ScriptDisassembler.h, строка 83 · function

```
void FKismetBytecodeDisassembler::AddIndent()
```

AST · строки 83–86

```
85 Обновляет Indents операцией += с TEXT("  ")
```

<a id="sym-961237"></a>

## FKismetBytecodeDisassembler::DropIndent

Source/Developer/ScriptDisassembler/Public/ScriptDisassembler.h, строка 88 · function

```
void FKismetBytecodeDisassembler::DropIndent()
```

AST · строки 88–92

```
91 Вызывает Indents.LeftInline(Indents.Len() - 2)
```

<a id="sym-961238"></a>

## FKismetBytecodeDisassembler::ReadPointer

Source/Developer/ScriptDisassembler/Public/ScriptDisassembler.h, строка 95 · function

```
T * FKismetBytecodeDisassembler::ReadPointer(int32 & ScriptIndex)
```

AST · строки 95–98

```
97 Возвращает (T*)ReadQWORD(ScriptIndex)
```

<a id="sym-961239"></a>

## DECLARE_DELEGATE_TwoParams

Source/Developer/SessionFrontend/Private/Models/SessionBrowserOwnerFilter.h, строка 16 · prototype

```
DECLARE_DELEGATE_TwoParams(FOnSessionBrowserOwnerFilterStateChanged,const FString &,bool)
```

Явное объявление · строки 16–16

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnSessionBrowserOwnerFilterStateChanged,const FString &,bool). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-961240"></a>

## FSessionBrowserOwnerFilter::FSessionBrowserOwnerFilter

Source/Developer/SessionFrontend/Private/Models/SessionBrowserOwnerFilter.h, строка 34 · function

```
FSessionBrowserOwnerFilter::FSessionBrowserOwnerFilter(const FString & InOwnerName,bool InEnabled,FOnSessionBrowserOwnerFilterStateChanged InOnStateChanged)
```

AST · строки 34–38

```
35 Инициализирует — : Enabled(InEnabled) , OwnerName(InOwnerName) , OnStateChanged(InOnStateChanged)
38 Пустое тело функции.
```

<a id="sym-961241"></a>

## FSessionBrowserOwnerFilter::EnableFromCheckState

Source/Developer/SessionFrontend/Private/Models/SessionBrowserOwnerFilter.h, строка 47 · function

```
void FSessionBrowserOwnerFilter::EnableFromCheckState(ECheckBoxState CheckState)
```

AST · строки 47–52

```
49 Записывает в Enabled значение (CheckState == ECheckBoxState::Checked)
51 Вызывает OnStateChanged.ExecuteIfBound(OwnerName, Enabled)
```

<a id="sym-961242"></a>

## FSessionBrowserOwnerFilter::GetOwnerName

Source/Developer/SessionFrontend/Private/Models/SessionBrowserOwnerFilter.h, строка 59 · function

```
const FString & FSessionBrowserOwnerFilter::GetOwnerName()
```

Границы Ctags · строки 59–62

```
61 Возвращает OwnerName
```

<a id="sym-961243"></a>

## FSessionBrowserOwnerFilter::GetCheckStateFromIsEnabled

Source/Developer/SessionFrontend/Private/Models/SessionBrowserOwnerFilter.h, строка 69 · function

```
ECheckBoxState FSessionBrowserOwnerFilter::GetCheckStateFromIsEnabled() const
```

AST · строки 69–72

```
71 Возвращает (Enabled ? ECheckBoxState::Checked : ECheckBoxState::Unchecked)
```

<a id="sym-961244"></a>

## FSessionBrowserOwnerFilter::IsEnabled

Source/Developer/SessionFrontend/Private/Models/SessionBrowserOwnerFilter.h, строка 79 · function

```
bool FSessionBrowserOwnerFilter::IsEnabled() const
```

AST · строки 79–82

```
81 Возвращает Enabled
```

<a id="sym-961245"></a>

## FSessionBrowserTreeItem::~FSessionBrowserTreeItem

Source/Developer/SessionFrontend/Private/Models/SessionBrowserTreeItems.h, строка 25 · prototype

```
FSessionBrowserTreeItem::~FSessionBrowserTreeItem()
```

Явное объявление · строки 25–25

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-961246"></a>

## FSessionBrowserTreeItem::AddChild

Source/Developer/SessionFrontend/Private/Models/SessionBrowserTreeItems.h, строка 35 · function

```
void FSessionBrowserTreeItem::AddChild(const TSharedRef<FSessionBrowserTreeItem> & Child)
```

Передаёт управление Children.Add с аргументами Child. Сам вызов записан как отдельная инструкция.

AST · строки 35–38

```
37 Вызывает Children.Add(Child)
```

<a id="sym-961247"></a>

## FSessionBrowserTreeItem::ClearChildren

Source/Developer/SessionFrontend/Private/Models/SessionBrowserTreeItems.h, строка 45 · function

```
void FSessionBrowserTreeItem::ClearChildren()
```

Передаёт управление Children.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 45–48

```
47 Вызывает Children.Reset()
```

<a id="sym-961248"></a>

## FSessionBrowserTreeItem::GetChildren

Source/Developer/SessionFrontend/Private/Models/SessionBrowserTreeItems.h, строка 56 · function

```
const TArray<TSharedPtr<FSessionBrowserTreeItem>> & FSessionBrowserTreeItem::GetChildren()
```

Границы Ctags · строки 56–59

```
58 Возвращает Children
```

<a id="sym-961249"></a>

## FSessionBrowserTreeItem::GetParent

Source/Developer/SessionFrontend/Private/Models/SessionBrowserTreeItems.h, строка 67 · function

```
const TSharedPtr<FSessionBrowserTreeItem> & FSessionBrowserTreeItem::GetParent()
```

Границы Ctags · строки 67–70

```
69 Возвращает Parent
```

<a id="sym-961250"></a>

## FSessionBrowserTreeItem::SetParent

Source/Developer/SessionFrontend/Private/Models/SessionBrowserTreeItems.h, строка 78 · function

```
void FSessionBrowserTreeItem::SetParent(const TSharedPtr<FSessionBrowserTreeItem> & Node)
```

Выполняет присваивание Parent из Node. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 78–81

```
80 Записывает в Parent значение Node
```

<a id="sym-961251"></a>

## FSessionBrowserTreeItem::GetType

Source/Developer/SessionFrontend/Private/Models/SessionBrowserTreeItems.h, строка 85 · prototype

```
ESessionBrowserTreeNodeType FSessionBrowserTreeItem::GetType()
```

Явное объявление · строки 85–85

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-961252"></a>

## FSessionBrowserGroupTreeItem::FSessionBrowserGroupTreeItem

Source/Developer/SessionFrontend/Private/Models/SessionBrowserTreeItems.h, строка 106 · function

```
FSessionBrowserGroupTreeItem::FSessionBrowserGroupTreeItem(const FText & InGroupName,const FText & InToolTipText)
```

AST · строки 106–109

```
107 Инициализирует — : GroupName(InGroupName) , ToolTipText(InToolTipText)
109 Пустое тело функции.
```

<a id="sym-961253"></a>

## FSessionBrowserGroupTreeItem::~FSessionBrowserGroupTreeItem

Source/Developer/SessionFrontend/Private/Models/SessionBrowserTreeItems.h, строка 112 · prototype

```
FSessionBrowserGroupTreeItem::~FSessionBrowserGroupTreeItem()
```

Явное объявление · строки 112–112

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-961254"></a>

## FSessionBrowserGroupTreeItem::GetGroupName

Source/Developer/SessionFrontend/Private/Models/SessionBrowserTreeItems.h, строка 121 · function

```
FText FSessionBrowserGroupTreeItem::GetGroupName() const
```

AST · строки 121–124

```
123 Возвращает GroupName
```

<a id="sym-961255"></a>

## FSessionBrowserGroupTreeItem::GetToolTipText

Source/Developer/SessionFrontend/Private/Models/SessionBrowserTreeItems.h, строка 131 · function

```
FText FSessionBrowserGroupTreeItem::GetToolTipText() const
```

AST · строки 131–134

```
133 Возвращает ToolTipText
```

<a id="sym-961256"></a>

## FSessionBrowserGroupTreeItem::GetType

Source/Developer/SessionFrontend/Private/Models/SessionBrowserTreeItems.h, строка 140 · function

```
ESessionBrowserTreeNodeType FSessionBrowserGroupTreeItem::GetType()
```

AST · строки 140–143

```
142 Возвращает ESessionBrowserTreeNodeType::Group
```

<a id="sym-961257"></a>

## FSessionBrowserInstanceTreeItem::FSessionBrowserInstanceTreeItem

Source/Developer/SessionFrontend/Private/Models/SessionBrowserTreeItems.h, строка 164 · function

```
FSessionBrowserInstanceTreeItem::FSessionBrowserInstanceTreeItem(const TSharedRef<ISessionInstanceInfo> & InInstanceInfo)
```

AST · строки 164–166

```
165 Инициализирует — : InstanceInfo(InInstanceInfo)
166 Пустое тело функции.
```

<a id="sym-961258"></a>

## FSessionBrowserInstanceTreeItem::~FSessionBrowserInstanceTreeItem

Source/Developer/SessionFrontend/Private/Models/SessionBrowserTreeItems.h, строка 169 · prototype

```
FSessionBrowserInstanceTreeItem::~FSessionBrowserInstanceTreeItem()
```

Явное объявление · строки 169–169

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-961259"></a>

## FSessionBrowserInstanceTreeItem::GetInstanceInfo

Source/Developer/SessionFrontend/Private/Models/SessionBrowserTreeItems.h, строка 178 · function

```
TSharedPtr<ISessionInstanceInfo> FSessionBrowserInstanceTreeItem::GetInstanceInfo() const
```

Возвращает результат InstanceInfo.Pin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 178–181

```
180 Возвращает InstanceInfo.Pin()
```

<a id="sym-961260"></a>

## FSessionBrowserInstanceTreeItem::GetType

Source/Developer/SessionFrontend/Private/Models/SessionBrowserTreeItems.h, строка 187 · function

```
ESessionBrowserTreeNodeType FSessionBrowserInstanceTreeItem::GetType()
```

AST · строки 187–190

```
189 Возвращает ESessionBrowserTreeNodeType::Instance
```

<a id="sym-961261"></a>

## FSessionBrowserSessionTreeItem::FSessionBrowserSessionTreeItem

Source/Developer/SessionFrontend/Private/Models/SessionBrowserTreeItems.h, строка 208 · function

```
FSessionBrowserSessionTreeItem::FSessionBrowserSessionTreeItem(const TSharedRef<ISessionInfo> & InSessionInfo)
```

AST · строки 208–210

```
209 Инициализирует — : SessionInfo(InSessionInfo)
210 Пустое тело функции.
```

<a id="sym-961262"></a>

## FSessionBrowserSessionTreeItem::~FSessionBrowserSessionTreeItem

Source/Developer/SessionFrontend/Private/Models/SessionBrowserTreeItems.h, строка 213 · prototype

```
FSessionBrowserSessionTreeItem::~FSessionBrowserSessionTreeItem()
```

Явное объявление · строки 213–213

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-961263"></a>

## FSessionBrowserSessionTreeItem::GetSessionInfo

Source/Developer/SessionFrontend/Private/Models/SessionBrowserTreeItems.h, строка 222 · function

```
TSharedPtr<ISessionInfo> FSessionBrowserSessionTreeItem::GetSessionInfo() const
```

Возвращает результат SessionInfo.Pin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 222–225

```
224 Возвращает SessionInfo.Pin()
```

<a id="sym-961264"></a>

## FSessionBrowserSessionTreeItem::GetType

Source/Developer/SessionFrontend/Private/Models/SessionBrowserTreeItems.h, строка 231 · function

```
ESessionBrowserTreeNodeType FSessionBrowserSessionTreeItem::GetType()
```

AST · строки 231–234

```
233 Возвращает ESessionBrowserTreeNodeType::Session
```

<a id="sym-961265"></a>

## DECLARE_DELEGATE_TwoParams

Source/Developer/SessionFrontend/Private/Models/SessionConsoleCategoryFilter.h, строка 14 · prototype

```
DECLARE_DELEGATE_TwoParams(FOnSessionConsoleCategoryFilterStateChanged,const FName &,bool)
```

Явное объявление · строки 14–14

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnSessionConsoleCategoryFilterStateChanged,const FName &,bool). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-961266"></a>

## FSessionConsoleCategoryFilter::FSessionConsoleCategoryFilter

Source/Developer/SessionFrontend/Private/Models/SessionConsoleCategoryFilter.h, строка 32 · function

```
FSessionConsoleCategoryFilter::FSessionConsoleCategoryFilter(const FName & InCategory,bool InEnabled,FOnSessionConsoleCategoryFilterStateChanged InOnStateChanged)
```

AST · строки 32–36

```
33 Инициализирует — : Category(InCategory) , Enabled(InEnabled) , OnStateChanged(InOnStateChanged)
36 Пустое тело функции.
```

<a id="sym-961267"></a>

## FSessionConsoleCategoryFilter::EnableFromCheckState

Source/Developer/SessionFrontend/Private/Models/SessionConsoleCategoryFilter.h, строка 45 · function

```
void FSessionConsoleCategoryFilter::EnableFromCheckState(ECheckBoxState CheckState)
```

AST · строки 45–50

```
47 Записывает в Enabled значение (CheckState == ECheckBoxState::Checked)
49 Вызывает OnStateChanged.ExecuteIfBound(Category, Enabled)
```

<a id="sym-961268"></a>

## FSessionConsoleCategoryFilter::GetCategory

Source/Developer/SessionFrontend/Private/Models/SessionConsoleCategoryFilter.h, строка 57 · function

```
FName FSessionConsoleCategoryFilter::GetCategory()
```

AST · строки 57–60

```
59 Возвращает Category
```

<a id="sym-961269"></a>

## FSessionConsoleCategoryFilter::GetCheckStateFromIsEnabled

Source/Developer/SessionFrontend/Private/Models/SessionConsoleCategoryFilter.h, строка 67 · function

```
ECheckBoxState FSessionConsoleCategoryFilter::GetCheckStateFromIsEnabled() const
```

AST · строки 67–70

```
69 Возвращает (Enabled ? ECheckBoxState::Checked : ECheckBoxState::Unchecked)
```

<a id="sym-961270"></a>

## FSessionConsoleCategoryFilter::IsEnabled

Source/Developer/SessionFrontend/Private/Models/SessionConsoleCategoryFilter.h, строка 77 · function

```
bool FSessionConsoleCategoryFilter::IsEnabled() const
```

AST · строки 77–80

```
79 Возвращает Enabled
```

<a id="sym-961271"></a>

## FSessionConsoleCommands::FSessionConsoleCommands

Source/Developer/SessionFrontend/Private/Models/SessionConsoleCommands.h, строка 22 · function

```
FSessionConsoleCommands::FSessionConsoleCommands()
```

AST · строки 22–28

```
23 Инициализирует — : TCommands<FSessionConsoleCommands>( "SessionConsole", NSLOCTEXT("Contexts", "SessionConsole", "Session Console"), NAME_None, FSessionFrontendStyle::GetStyleSetName() )
28 Пустое тело функции.
```

<a id="sym-961272"></a>

## FSessionConsoleCommands::RegisterCommands

Source/Developer/SessionFrontend/Private/Models/SessionConsoleCommands.h, строка 34 · function

```
void FSessionConsoleCommands::RegisterCommands()
```

AST · строки 34–39

```
36 Вызывает UI_COMMAND(Clear, "Clear Log", "Clear the log window", EUserInterfaceActionType::Button, FInputChord())
37 Вызывает UI_COMMAND(SessionCopy, "Copy", "Copy the selected log messages to the clipboard", EUserInterfaceActionType::Button, FInputChord())
38 Вызывает UI_COMMAND(SessionSave, "Save Log...", "Save the entire log to a file", EUserInterfaceActionType::ToggleButton, FInputChord())
```

<a id="sym-961273"></a>

## FSessionConsoleLogMessage::FSessionConsoleLogMessage

Source/Developer/SessionFrontend/Private/Models/SessionConsoleLogMessage.h, строка 42 · function

```
FSessionConsoleLogMessage::FSessionConsoleLogMessage(const FMessageAddress & InSender,const FString & InInstanceName,float InTimeSeconds,const FString & InText,ELogVerbosity::Type InVerbosity,const FName & InCategory)
```

AST · строки 42–50

```
43 Инициализирует — : Category(InCategory) , InstanceName(InInstanceName) , Sender(InSender) , Text((InCategory != NAME_None) ? InCategory.ToString() + TEXT(": ") + InText : InText) , Time(FDateTime::Now()) , TimeSeconds(InTimeSeconds) , Verbosity(InVerbosity)
50 Пустое тело функции.
```

<a id="sym-961274"></a>

## DECLARE_DELEGATE_TwoParams

Source/Developer/SessionFrontend/Private/Models/SessionConsoleVerbosityFilter.h, строка 14 · prototype

```
DECLARE_DELEGATE_TwoParams(FOnSessionConsoleVerbosityFilterStateChanged,ELogVerbosity::Type,bool)
```

Явное объявление · строки 14–14

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnSessionConsoleVerbosityFilterStateChanged,ELogVerbosity::Type,bool). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-961275"></a>

## FSessionConsoleVerbosityFilter::FSessionConsoleVerbosityFilter

Source/Developer/SessionFrontend/Private/Models/SessionConsoleVerbosityFilter.h, строка 34 · function

```
FSessionConsoleVerbosityFilter::FSessionConsoleVerbosityFilter(ELogVerbosity::Type InVerbosity,const FSlateBrush * InIcon,bool InEnabled,const FString & InName,FOnSessionConsoleVerbosityFilterStateChanged InOnStateChanged)
```

AST · строки 34–40

```
35 Инициализирует — : Enabled(InEnabled) , Icon(InIcon) , Name(InName) , Verbosity(InVerbosity) , OnStateChanged(InOnStateChanged)
40 Пустое тело функции.
```

<a id="sym-961276"></a>

## FSessionConsoleVerbosityFilter::EnableFromCheckState

Source/Developer/SessionFrontend/Private/Models/SessionConsoleVerbosityFilter.h, строка 49 · function

```
void FSessionConsoleVerbosityFilter::EnableFromCheckState(ECheckBoxState CheckState)
```

AST · строки 49–54

```
51 Записывает в Enabled значение (CheckState == ECheckBoxState::Checked)
53 Вызывает OnStateChanged.ExecuteIfBound(Verbosity, Enabled)
```

<a id="sym-961277"></a>

## FSessionConsoleVerbosityFilter::GetCheckStateFromIsEnabled

Source/Developer/SessionFrontend/Private/Models/SessionConsoleVerbosityFilter.h, строка 61 · function

```
ECheckBoxState FSessionConsoleVerbosityFilter::GetCheckStateFromIsEnabled() const
```

AST · строки 61–64

```
63 Возвращает (Enabled ? ECheckBoxState::Checked : ECheckBoxState::Unchecked)
```

<a id="sym-961278"></a>

## FSessionConsoleVerbosityFilter::GetIcon

Source/Developer/SessionFrontend/Private/Models/SessionConsoleVerbosityFilter.h, строка 71 · function

```
const FSlateBrush * FSessionConsoleVerbosityFilter::GetIcon() const
```

AST · строки 71–74

```
73 Возвращает Icon
```

<a id="sym-961279"></a>

## FSessionConsoleVerbosityFilter::GetName

Source/Developer/SessionFrontend/Private/Models/SessionConsoleVerbosityFilter.h, строка 81 · function

```
const FString & FSessionConsoleVerbosityFilter::GetName() const
```

Границы Ctags · строки 81–84

```
83 Возвращает Name
```

<a id="sym-961280"></a>

## FSessionConsoleVerbosityFilter::GetVerbosity

Source/Developer/SessionFrontend/Private/Models/SessionConsoleVerbosityFilter.h, строка 91 · function

```
ELogVerbosity::Type FSessionConsoleVerbosityFilter::GetVerbosity() const
```

AST · строки 91–94

```
93 Возвращает Verbosity
```

<a id="sym-961281"></a>

## FSessionConsoleVerbosityFilter::IsEnabled

Source/Developer/SessionFrontend/Private/Models/SessionConsoleVerbosityFilter.h, строка 101 · function

```
bool FSessionConsoleVerbosityFilter::IsEnabled() const
```

AST · строки 101–104

```
103 Возвращает Enabled
```

<a id="sym-961282"></a>

## FSessionFrontendModule::CreateSessionBrowser

Source/Developer/SessionFrontend/Private/SessionFrontendModule.cpp, строка 33 · function

```
TSharedRef<class SWidget> FSessionFrontendModule::CreateSessionBrowser(const TSharedRef<ISessionManager> & SessionManager)
```

Возвращает результат SNew с аргументами SSessionBrowser, SessionManager. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 33–36

```
35 Возвращает SNew(SSessionBrowser, SessionManager)
```

<a id="sym-961283"></a>

## FSessionFrontendModule::CreateSessionConsole

Source/Developer/SessionFrontend/Private/SessionFrontendModule.cpp, строка 38 · function

```
TSharedRef<class SWidget> FSessionFrontendModule::CreateSessionConsole(const TSharedRef<ISessionManager> & SessionManager)
```

Возвращает результат SNew с аргументами SSessionConsole, SessionManager. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 38–41

```
40 Возвращает SNew(SSessionConsole, SessionManager)
```

<a id="sym-961284"></a>

## FSessionFrontendModule::InvokeSessionFrontend

Source/Developer/SessionFrontend/Private/SessionFrontendModule.cpp, строка 43 · function

```
void FSessionFrontendModule::InvokeSessionFrontend(FName SubTabToActivate=NAME_None)
```

AST · строки 43–53

```
45 Вызывает FGlobalTabmanager::Get()->TryInvokeTab(SessionFrontendTabName)
46 Если ( WeakFrontend.IsValid() )
48   Если ( SubTabToActivate != NAME_None )
50     Вызывает WeakFrontend.Pin()->GetTabManager()->TryInvokeTab(SubTabToActivate)
```

<a id="sym-961285"></a>

## FSessionFrontendModule::StartupModule

Source/Developer/SessionFrontend/Private/SessionFrontendModule.cpp, строка 59 · function

```
void FSessionFrontendModule::StartupModule()
```

AST · строки 59–69

```
61 Вызывает FSessionFrontendStyle::Initialize()
63 Объявляет — auto& TabSpawnerEntry = FGlobalTabmanager::Get()->RegisterNomadTabSpawner(SessionFrontendTabName, FOnSpawnTab::CreateRaw(this, &FSessionFrontendModule::SpawnSessionFrontendTab)) .SetDisplayName(NSLOCTEXT("FSessionFrontendModule", "FrontendTabTitle", "Session Frontend")) .SetTooltipText(NSLOCTEXT("FSessionFrontendModule", "FrontendTooltipText", "Open the Session Frontend tab.")) .SetIcon(FSlateIcon(FSessionFrontendStyle::GetStyleSetName(), "SessionFrontEnd.TabIcon"));
68 Вызывает TabSpawnerEntry.SetGroup(WorkspaceMenu::GetMenuStructure().GetToolsCategory())
```

<a id="sym-961286"></a>

## FSessionFrontendModule::ShutdownModule

Source/Developer/SessionFrontend/Private/SessionFrontendModule.cpp, строка 71 · function

```
void FSessionFrontendModule::ShutdownModule()
```

AST · строки 71–76

```
73 Вызывает FSessionFrontendStyle::Shutdown()
75 Вызывает FGlobalTabmanager::Get()->UnregisterNomadTabSpawner(SessionFrontendTabName)
```

<a id="sym-961287"></a>

## FSessionFrontendModule::SpawnSessionFrontendTab

Source/Developer/SessionFrontend/Private/SessionFrontendModule.cpp, строка 86 · function

```
TSharedRef<SDockTab> FSessionFrontendModule::SpawnSessionFrontendTab(const FSpawnTabArgs & SpawnTabArgs)
```

AST · строки 86–97

```
88 Объявляет — const TSharedRef<SDockTab> DockTab = SNew(SDockTab) .TabRole(ETabRole::MajorTab);
91 Объявляет — TSharedRef<SSessionFrontend> Frontend = SNew(SSessionFrontend, DockTab, SpawnTabArgs.GetOwnerWindow());
92 Записывает в WeakFrontend значение Frontend
94 Вызывает DockTab->SetContent(Frontend)
96 Возвращает DockTab
```

<a id="sym-961288"></a>

## IMPLEMENT_MODULE

Source/Developer/SessionFrontend/Private/SessionFrontendModule.cpp, строка 104 · prototype

```
IMPLEMENT_MODULE(FSessionFrontendModule,SessionFrontend)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-961289"></a>

## FSessionFrontendStyle::Initialize

Source/Developer/SessionFrontend/Private/SessionFrontendStyle.cpp, строка 42 · function

```
void FSessionFrontendStyle::Initialize()
```

AST · строки 42–83

```
44 Вызывает LLM_SCOPE_BYNAME(TEXT("SessionFrontend"))
47 Если ( StyleSet.IsValid() )
49   Завершает вызов без значения
52 Записывает в StyleSet значение MakeShareable(new FSlateStyleSet("SessionFrontendStyle") )
54 Вызывает StyleSet->SetContentRoot(FPaths::EngineContentDir() / TEXT("Editor/Slate"))
55 Вызывает StyleSet->SetCoreContentRoot(FPaths::EngineContentDir() / TEXT("Slate"))
59 Вызывает StyleSet->Set("SessionConsole.SessionCopy", new IMAGE_BRUSH("Icons/icon_file_open_40x", Icon40x40))
60 Вызывает StyleSet->Set("SessionConsole.SessionCopy.Small", new IMAGE_BRUSH("Icons/icon_file_open_16px", Icon20x20))
61 Вызывает StyleSet->Set("SessionConsole.Clear", new IMAGE_BRUSH("Icons/icon_file_new_40x", Icon40x40))
62 Вызывает StyleSet->Set("SessionConsole.Clear.Small", new IMAGE_BRUSH("Icons/icon_file_new_16px", Icon20x20))
63 Вызывает StyleSet->Set("SessionConsole.SessionSave", new IMAGE_BRUSH("Icons/icon_file_savelevels_40x", Icon40x40))
64 Вызывает StyleSet->Set("SessionConsole.SessionSave.Small", new IMAGE_BRUSH("Icons/icon_file_savelevels_16px", Icon20x20))
69 Вызывает StyleSet->Set("SessionFrontEnd.TabIcon", new CORE_IMAGE_BRUSH_SVG("Starship/Common/SessionFrontend", Icon16x16))
70 Вызывает StyleSet->Set("SessionFrontEnd.Tabs.Tools", new CORE_IMAGE_BRUSH("/Icons/icon_tab_Tools_16x", Icon16x16))
71 Вызывает StyleSet->Set("SessionFrontEnd.Tabs.Console", new CORE_IMAGE_BRUSH_SVG("Starship/Common/Console", Icon16x16))
72 Вызывает StyleSet->Set("SessionFrontEnd.Tabs.Automation", new CORE_IMAGE_BRUSH_SVG("Starship/Common/AutomationTools", Icon16x16))
73 Вызывает StyleSet->Set("SessionFrontEnd.Tabs.ScreenComparison", new CORE_IMAGE_BRUSH_SVG("Starship/Common/Monitor", Icon16x16))
74 Вызывает StyleSet->Set("SessionFrontEnd.Tabs.TraceControl", new IMAGE_BRUSH_SVG("Starship/Common/TraceDataFiltering", Icon16x16))
79 Вызывает StyleSet->Set("SessionBrowser.Row.Name", new IMAGE_BRUSH("ContentBrowser/FilterChecked", FVector2D(7.0f, 24.0f)))
82 Вызывает FSlateStyleRegistry::RegisterSlateStyle( *StyleSet.Get() )
```

<a id="sym-961290"></a>

## FSessionFrontendStyle::Shutdown

Source/Developer/SessionFrontend/Private/SessionFrontendStyle.cpp, строка 85 · function

```
void FSessionFrontendStyle::Shutdown()
```

AST · строки 85–93

```
87 Если ( StyleSet.IsValid() )
89   Вызывает FSlateStyleRegistry::UnRegisterSlateStyle( *StyleSet.Get() )
90   Вызывает ensure( StyleSet.IsUnique() )
91   Вызывает StyleSet.Reset()
```

<a id="sym-961291"></a>

## FSessionFrontendStyle::Get

Source/Developer/SessionFrontend/Private/SessionFrontendStyle.cpp, строка 95 · function

```
const ISlateStyle & FSessionFrontendStyle::Get()
```

Границы Ctags · строки 95–98

```
97 Возвращает *( StyleSet.Get() )
```

<a id="sym-961292"></a>

## FSessionFrontendStyle::GetStyleSetName

Source/Developer/SessionFrontend/Private/SessionFrontendStyle.cpp, строка 100 · function

```
const FName & FSessionFrontendStyle::GetStyleSetName()
```

Возвращает результат StyleSet->GetStyleSetName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 100–103

```
102 Возвращает StyleSet->GetStyleSetName()
```

<a id="sym-961293"></a>

## FSessionFrontendStyle::Initialize

Source/Developer/SessionFrontend/Private/SessionFrontendStyle.h, строка 10 · prototype

```
void FSessionFrontendStyle::Initialize()
```

[Разбор связанной реализации](symbols-0962.md#sym-961289)

<a id="sym-961294"></a>

## FSessionFrontendStyle::Shutdown

Source/Developer/SessionFrontend/Private/SessionFrontendStyle.h, строка 11 · prototype

```
void FSessionFrontendStyle::Shutdown()
```

[Разбор связанной реализации](symbols-0962.md#sym-961290)

<a id="sym-961295"></a>

## FSessionFrontendStyle::Get

Source/Developer/SessionFrontend/Private/SessionFrontendStyle.h, строка 13 · prototype

```
const ISlateStyle & FSessionFrontendStyle::Get()
```

[Разбор связанной реализации](symbols-0962.md#sym-961291)

<a id="sym-961296"></a>

## FSessionFrontendStyle::GetStyleSetName

Source/Developer/SessionFrontend/Private/SessionFrontendStyle.h, строка 14 · prototype

```
const FName & FSessionFrontendStyle::GetStyleSetName()
```

[Разбор связанной реализации](symbols-0962.md#sym-961292)

<a id="sym-961297"></a>

## FSessionFrontendStyle::GetBrush

Source/Developer/SessionFrontend/Private/SessionFrontendStyle.h, строка 15 · function

```
const FSlateBrush * FSessionFrontendStyle::GetBrush(FName PropertyName,const ANSICHAR * Specifier=NULL)
```

Возвращает результат StyleSet->GetBrush с аргументами PropertyName, Specifier. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 15–18

```
17 Возвращает StyleSet->GetBrush(PropertyName, Specifier)
```

<a id="sym-961298"></a>

## SSessionBrowser::~SSessionBrowser

Source/Developer/SessionFrontend/Private/Widgets/Browser/SSessionBrowser.cpp, строка 19 · function

```
SSessionBrowser::~SSessionBrowser()
```

AST · строки 19–31

```
21 Если (SessionManager.IsValid())
23   Перебор — for (auto& SessionInfo : AvailableSessions)
25     Вызывает SessionInfo->OnInstanceDiscovered().RemoveAll(this)
27   Вызывает SessionManager->OnInstanceSelectionChanged().RemoveAll(this)
28   Вызывает SessionManager->OnSelectedSessionChanged().RemoveAll(this)
29   Вызывает SessionManager->OnSessionsUpdated().RemoveAll(this)
```

<a id="sym-961299"></a>

## SSessionBrowser::Construct

Source/Developer/SessionFrontend/Private/Widgets/Browser/SSessionBrowser.cpp, строка 38 · function

```
BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION void SSessionBrowser::Construct(const FArguments & InArgs,TSharedRef<ISessionManager> InSessionManager)
```

AST · строки 38–126

```
40 Записывает в IgnoreSessionManagerEvents значение false
41 Записывает в updatingTreeExpansion значение false
42 Записывает в bCanSetDefaultSelection значение true
43 Записывает в SessionManager значение InSessionManager
45 Операция — ChildSlot [ SNew(SVerticalBox) + SVerticalBox::Slot() .FillHeight(1.0f) [ SNew(SOverlay) + SOverlay::Slot() [ // session tree SNew(SBorder) .BorderImage(FAppStyle::GetBrush("ToolPanel.GroupBorder")) .Padding(0.0f) [ SAssignNew(SessionTreeView, STreeView<TSharedPtr<FSessionBrowserTreeItem>>) .OnExpansionChanged(this, &SSessionBrowser::HandleSessionTreeViewExpansionChanged) .OnGenerateRow(this, &SSessionBrowser::HandleSessionTreeViewGenerateRow) .OnGetChildren(this, &SSessionBrowser::HandleSessionTreeViewGetChildren) .OnSelectionChanged(this, &SSessionBrowser::HandleSessionTreeViewSelectionChanged) .SelectionMode(ESelectionMode::Single) .TreeItemsSource(&SessionTreeItems) .HeaderRow ( SNew(SHeaderRow) + SHeaderRow::Column("Name") .DefaultLabel(LOCTEXT("InstanceListNameColumnHeader", "Name")) .FillWidth(0.4f) + SHeaderRow::Column("Type") .DefaultLabel(LOCTEXT("InstanceListTypeColumnHeader", "Type")) .FillWidth(0.15f) + SHeaderRow::Column("Device") .DefaultLabel(LOCTEXT("InstanceListDeviceColumnHeader", "Device")) .FillWidth(0.3f) + SHeaderRow::Column("Status") .DefaultLabel(LOCTEXT("InstanceListStatusColumnHeader", "Status")) .FillWidth(0.15f) .HAlignCell(HAlign_Right) .HAlignHeader(HAlign_Right) ) ] ] + SOverlay::Slot() .VAlign(EVerticalAlignment::VAlign_Bottom) .HAlign(EHorizontalAlignment::HAlign_Left) .Padding(FMargin(3.0f, 0.0f, 3.0f, 5.0f)) [ SNew(STextBlock) .AutoWrapText(true) .ColorAndOpacity(FSlateColor(EStyleColor::AccentGray)) .Visibility_Lambda([this]() { return ItemMap.Num() < 10 ? EVisibility::Visible : EVisibility::Collapsed; }) .Text(LOCTEXT("MessagingInfo", "Sessions must be launched with the \"-messaging\" argument to be visible.")) ] ] ]
107 Записывает в AppGroupItem значение MakeShareable(new FSessionBrowserGroupTreeItem(LOCTEXT("AppGroupName", "This Application"), LOCTEXT("AppGroupToolTip", "The application instance that this session browser belongs to")))
108 Записывает в OtherGroupItem значение MakeShareable(new FSessionBrowserGroupTreeItem(LOCTEXT("OtherGroupName", "Other Sessions"), LOCTEXT("OtherGroupToolTip", "All sessions that belong to other users")))
109 Записывает в OwnerGroupItem значение MakeShareable(new FSessionBrowserGroupTreeItem(LOCTEXT("OwnerGroupName", "My Sessions"), LOCTEXT("OwnerGroupToolTip", "All sessions that were started by you")))
110 Записывает в StandaloneGroupItem значение MakeShareable(new FSessionBrowserGroupTreeItem(LOCTEXT("StandaloneGroupName", "Standalone Instances"), LOCTEXT("StandaloneGroupToolTip", "Engine instances that don't belong to any particular session")))
112 Вызывает SessionTreeItems.Add(AppGroupItem)
113 Вызывает SessionTreeItems.Add(OwnerGroupItem)
114 Вызывает SessionTreeItems.Add(OtherGroupItem)
115 Вызывает SessionTreeItems.Add(StandaloneGroupItem)
117 Вызывает SessionManager->OnInstanceSelectionChanged().AddSP(this, &SSessionBrowser::HandleSessionManagerInstanceSelectionChanged)
118 Вызывает SessionManager->OnSelectedSessionChanged().AddSP(this, &SSessionBrowser::HandleSessionManagerSelectedSessionChanged)
119 Вызывает SessionManager->OnSessionsUpdated().AddSP(this, &SSessionBrowser::HandleSessionManagerSessionsUpdated)
121 Вызывает ReloadSessions()
123 Записывает в updatingTreeExpansion значение true
124 Вызывает SessionTreeView->SetSingleExpandedItem(AppGroupItem)
125 Записывает в updatingTreeExpansion значение false
```

<a id="sym-961300"></a>

## SSessionBrowser::Construct::__anonf959793c0102

Source/Developer/SessionFrontend/Private/Widgets/Browser/SSessionBrowser.cpp, строка 101 · function

```
SSessionBrowser::Construct::__anonf959793c0102()
```

Лямбда AST · строки 101–101

```
101 Захват лямбды — [this]
101 Возвращает ItemMap.Num() < 10 ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-961301"></a>

## SSessionBrowser::ExpandItem

Source/Developer/SessionFrontend/Private/Widgets/Browser/SSessionBrowser.cpp, строка 133 · function

```
END_SLATE_FUNCTION_BUILD_OPTIMIZATION void SSessionBrowser::ExpandItem(const TSharedPtr<FSessionBrowserTreeItem> & Item)
```

AST · строки 133–146

```
135 Вызывает SessionTreeView->SetItemExpansion(Item, true)
137 Если (Item.IsValid())
139   Объявляет — const auto& ParentItem = Item->GetParent();
141   Если (ParentItem.IsValid())
143     Вызывает SessionTreeView->SetItemExpansion(ParentItem, true)
```

<a id="sym-961302"></a>

## SSessionBrowser::FilterSessions

Source/Developer/SessionFrontend/Private/Widgets/Browser/SSessionBrowser.cpp, строка 149 · function

```
void SSessionBrowser::FilterSessions()
```

AST · строки 149–232

```
152 Вызывает AppGroupItem->ClearChildren()
153 Вызывает OwnerGroupItem->ClearChildren()
154 Вызывает OtherGroupItem->ClearChildren()
155 Вызывает StandaloneGroupItem->ClearChildren()
158 Объявляет — TMap<FGuid, TSharedPtr<FSessionBrowserTreeItem>> NewItemMap;
160 Перебор — for (auto& SessionInfo : AvailableSessions)
163   Объявляет — bool LocalOwner = SessionInfo->GetSessionOwner() == FPlatformProcess::UserName(false);
165   Если (!SessionInfo->IsStandalone() && !LocalOwner)
167     Переходит к следующей итерации — continue;
170   Объявляет — TSharedPtr<FSessionBrowserTreeItem> SessionItem = ItemMap.FindRef(SessionInfo->GetSessionId());
172   Если (SessionItem.IsValid())
174     Вызывает SessionItem->ClearChildren()
176   Иначе
178     Записывает в SessionItem значение MakeShareable(new FSessionBrowserSessionTreeItem(SessionInfo.ToSharedRef()))
181   Вызывает NewItemMap.Add(SessionInfo->GetSessionId(), SessionItem)
184   Объявляет — TArray<TSharedPtr<ISessionInstanceInfo>> Instances;
185   Вызывает SessionInfo->GetInstances(Instances)
187   Если (LocalOwner)
189     Если (!FApp::IsThisInstance(Instances[0]->GetInstanceId()))
191       Вызывает OwnerGroupItem->AddChild(SessionItem.ToSharedRef())
192       Вызывает SessionItem->SetParent(OwnerGroupItem)
195   Иначе
195     Если (SessionInfo->IsStandalone())
197       Вызывает StandaloneGroupItem->AddChild(SessionItem.ToSharedRef())
198       Вызывает SessionItem->SetParent(StandaloneGroupItem)
200     Иначе
202       Вызывает OtherGroupItem->AddChild(SessionItem.ToSharedRef())
203       Вызывает SessionItem->SetParent(OtherGroupItem)
207   Перебор — for (auto& InstanceInfo : Instances)
209     Объявляет — TSharedPtr<FSessionBrowserTreeItem> InstanceItem = ItemMap.FindRef(InstanceInfo->GetInstanceId());
211     Если (!InstanceItem.IsValid())
213       Записывает в InstanceItem значение MakeShareable(new FSessionBrowserInstanceTreeItem(InstanceInfo.ToSharedRef()))
216     Вызывает AddInstanceItemToTree(SessionItem, InstanceItem, InstanceInfo)
218     Вызывает NewItemMap.Add(InstanceInfo->GetInstanceId(), InstanceItem)
222 Записывает в ItemMap значение NewItemMap
225 Вызывает SessionTreeView->RequestTreeRefresh()
227 Если ( bCanSetDefaultSelection && SessionTreeView->GetNumItemsSelected() == 0 && ThisAppInstance.IsValid() && !FApp::GetSessionName().Equals("UnrealInsights"))
229   Записывает в bCanSetDefaultSelection значение false
230   Вызывает SessionTreeView->SetItemSelection(ThisAppInstance.Pin(), true, ESelectInfo::Direct)
```

<a id="sym-961303"></a>

## SSessionBrowser::AddInstanceItemToTree

Source/Developer/SessionFrontend/Private/Widgets/Browser/SSessionBrowser.cpp, строка 234 · function

```
void SSessionBrowser::AddInstanceItemToTree(TSharedPtr<FSessionBrowserTreeItem> & SessionItem,const TSharedPtr<FSessionBrowserTreeItem> & InstanceItem,const TSharedPtr<ISessionInstanceInfo> & InstanceInfo)
```

AST · строки 234–249

```
237 Если (FApp::IsThisInstance(InstanceInfo->GetInstanceId()))
239   Вызывает AppGroupItem->AddChild(InstanceItem.ToSharedRef())
240   Вызывает InstanceItem->SetParent(AppGroupItem)
242   Записывает в ThisAppInstance значение InstanceItem
244 Иначе
246   Вызывает InstanceItem->SetParent(SessionItem)
247   Вызывает SessionItem->AddChild(InstanceItem.ToSharedRef())
```

<a id="sym-961304"></a>

## SSessionBrowser::ReloadSessions

Source/Developer/SessionFrontend/Private/Widgets/Browser/SSessionBrowser.cpp, строка 251 · function

```
void SSessionBrowser::ReloadSessions()
```

AST · строки 251–266

```
253 Перебор — for (auto& SessionInfo : AvailableSessions)
255   Вызывает SessionInfo->OnInstanceDiscovered().RemoveAll(this)
258 Вызывает SessionManager->GetSessions(AvailableSessions)
260 Перебор — for (auto& SessionInfo : AvailableSessions)
262   Вызывает SessionInfo->OnInstanceDiscovered().AddSP(this, &SSessionBrowser::HandleSessionManagerInstanceDiscovered)
265 Вызывает FilterSessions()
```

<a id="sym-961305"></a>

## SSessionBrowser::HandleSessionManagerInstanceSelectionChanged

Source/Developer/SessionFrontend/Private/Widgets/Browser/SSessionBrowser.cpp, строка 272 · function

```
void SSessionBrowser::HandleSessionManagerInstanceSelectionChanged(const TSharedPtr<ISessionInstanceInfo> & Instance,bool Selected)
```

AST · строки 272–286

```
274 Если (IgnoreSessionManagerEvents)
276   Завершает вызов без значения
279 Объявляет — const auto& InstanceItem = ItemMap.FindRef(Instance->GetInstanceId());
281 Если (InstanceItem.IsValid())
283   Вызывает SessionTreeView->ClearSelection()
284   Вызывает SessionTreeView->SetItemSelection(InstanceItem, Selected)
```

<a id="sym-961306"></a>

## SSessionBrowser::HandleSessionManagerSelectedSessionChanged

Source/Developer/SessionFrontend/Private/Widgets/Browser/SSessionBrowser.cpp, строка 289 · function

```
void SSessionBrowser::HandleSessionManagerSelectedSessionChanged(const TSharedPtr<ISessionInfo> & SelectedSession)
```

AST · строки 289–308

```
291 Если (IgnoreSessionManagerEvents)
293   Завершает вызов без значения
296 Записывает в updatingTreeExpansion значение true
298 Если (SelectedSession.IsValid())
300   Вызывает ExpandItem(ItemMap.FindRef(SelectedSession->GetSessionId()))
302 Иначе
304   Вызывает SessionTreeView->SetSingleExpandedItem(nullptr)
307 Записывает в updatingTreeExpansion значение false
```

<a id="sym-961307"></a>

## SSessionBrowser::HandleSessionManagerInstanceDiscovered

Source/Developer/SessionFrontend/Private/Widgets/Browser/SSessionBrowser.cpp, строка 310 · function

```
void SSessionBrowser::HandleSessionManagerInstanceDiscovered(const TSharedRef<ISessionInfo> & OwnerSession,const TSharedRef<ISessionInstanceInfo> & DiscoveredInstance)
```

AST · строки 310–328

```
312 Объявляет — TSharedPtr<FSessionBrowserTreeItem> SessionItem = ItemMap.FindRef(OwnerSession->GetSessionId());
313 Если (SessionItem.IsValid())
316   Объявляет — TSharedPtr<FSessionBrowserTreeItem> InstanceItem = ItemMap.FindRef(DiscoveredInstance->GetInstanceId());
317   Если (!InstanceItem.IsValid())
319     Записывает в InstanceItem значение MakeShareable(new FSessionBrowserInstanceTreeItem(DiscoveredInstance))
321     Вызывает AddInstanceItemToTree(SessionItem, InstanceItem, DiscoveredInstance)
322     Вызывает ItemMap.Add(DiscoveredInstance->GetInstanceId(), InstanceItem)
325     Вызывает SessionTreeView->RequestTreeRefresh()
```

<a id="sym-961308"></a>

## SSessionBrowser::HandleSessionManagerSessionsUpdated

Source/Developer/SessionFrontend/Private/Widgets/Browser/SSessionBrowser.cpp, строка 330 · function

```
void SSessionBrowser::HandleSessionManagerSessionsUpdated()
```

Передаёт управление ReloadSessions без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 330–333

```
332 Вызывает ReloadSessions()
```

<a id="sym-961309"></a>

## SSessionBrowser::HandleSessionTreeRowGetToolTipText

Source/Developer/SessionFrontend/Private/Widgets/Browser/SSessionBrowser.cpp, строка 335 · function

```
FText SSessionBrowser::HandleSessionTreeRowGetToolTipText(TSharedPtr<FSessionBrowserTreeItem> Item) const
```

AST · строки 335–362

```
337 Объявляет — FTextBuilder ToolTipTextBuilder;
339 Если (Item->GetType() == ESessionBrowserTreeNodeType::Instance)
341   Объявляет — TSharedPtr<ISessionInstanceInfo> InstanceInfo = StaticCastSharedPtr<FSessionBrowserInstanceTreeItem>(Item)->GetInstanceInfo();
343   Если (InstanceInfo.IsValid())
345     Объявляет — const FCoreTexts& CoreTexts = FCoreTexts::Get();
346     Объявляет — const FText PlayHasBegunText = InstanceInfo->PlayHasBegun() ? CoreTexts.Yes : CoreTexts.No;
348     Вызывает ToolTipTextBuilder.AppendLineFormat(LOCTEXT("InstanceToolTipInstanceId", "Instance ID: {0}"), FText::FromString(InstanceInfo->GetInstanceId().ToString(EGuidFormats::DigitsWithHyphensInBraces)))
349     Вызывает ToolTipTextBuilder.AppendLine()
350     Вызывает ToolTipTextBuilder.AppendLineFormat(LOCTEXT("InstanceToolTipBuildDate", "Build Date: {0}"), FText::FromString(InstanceInfo->GetBuildDate()))
351     Вызывает ToolTipTextBuilder.AppendLineFormat(LOCTEXT("InstanceToolTipEngineVersion", "Engine Version: {0}"), InstanceInfo->GetEngineVersion() == 0 ? LOCTEXT("CustomBuildVersion", "Custom Build") : FText::FromString(FString::FromInt(InstanceInfo->GetEngineVersion())))
352     Вызывает ToolTipTextBuilder.AppendLineFormat(LOCTEXT("InstanceToolTipPlatform", "Platform: {0}"), FText::FromString(InstanceInfo->GetPlatformName()))
353     Вызывает ToolTipTextBuilder.AppendLineFormat(LOCTEXT("InstanceToolTipCurrentLevel", "Current Level: {0}"), FText::FromString(InstanceInfo->GetCurrentLevel()))
354     Вызывает ToolTipTextBuilder.AppendLineFormat(LOCTEXT("InstanceToolTipWorldTimeSeconds", "World Time: {0}"), FText::AsTimespan(FTimespan::FromSeconds(InstanceInfo->GetWorldTimeSeconds())))
355     Вызывает ToolTipTextBuilder.AppendLineFormat(LOCTEXT("InstanceToolTipPlayBegun", "Play Has Begun: {0}"), PlayHasBegunText)
356     Вызывает ToolTipTextBuilder.AppendLine()
357     Вызывает ToolTipTextBuilder.AppendLineFormat(LOCTEXT("SessionToolTipLastUpdateTime", "Last Update Time: {0}"), FText::AsDateTime(InstanceInfo->GetLastUpdateTime()))
361 Возвращает ToolTipTextBuilder.ToText()
```

<a id="sym-961310"></a>

## SSessionBrowser::HandleSessionTreeViewExpansionChanged

Source/Developer/SessionFrontend/Private/Widgets/Browser/SSessionBrowser.cpp, строка 365 · function

```
void SSessionBrowser::HandleSessionTreeViewExpansionChanged(TSharedPtr<FSessionBrowserTreeItem> TreeItem,bool bIsExpanded)
```

AST · строки 365–404

```
367 Если ( updatingTreeExpansion || !TreeItem.IsValid())
369   Завершает вызов без значения
372 Если (TreeItem->GetType() == ESessionBrowserTreeNodeType::Instance)
374   Завершает вызов без значения
377 Записывает в IgnoreSessionManagerEvents значение true
379 Если (bIsExpanded)
381   Записывает в updatingTreeExpansion значение true
383   Вызывает ExpandItem(TreeItem)
385   Записывает в updatingTreeExpansion значение false
388   Если (TreeItem->GetType() == ESessionBrowserTreeNodeType::Session)
390     Вызывает SessionManager->SelectSession(StaticCastSharedPtr<FSessionBrowserSessionTreeItem>(TreeItem)->GetSessionInfo())
392   Иначе
394     Вызывает SessionManager->SelectSession(nullptr)
397 Иначе
397   Если (TreeItem->GetType() != ESessionBrowserTreeNodeType::Instance)
400     Вызывает SessionManager->SelectSession(nullptr)
403 Записывает в IgnoreSessionManagerEvents значение false
```

<a id="sym-961311"></a>

## SSessionBrowser::HandleSessionTreeViewGenerateRow

Source/Developer/SessionFrontend/Private/Widgets/Browser/SSessionBrowser.cpp, строка 407 · function

```
TSharedRef<ITableRow> SSessionBrowser::HandleSessionTreeViewGenerateRow(TSharedPtr<FSessionBrowserTreeItem> Item,const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 407–425

```
409 Если (Item->GetType() == ESessionBrowserTreeNodeType::Group)
411   Возвращает SNew(SSessionBrowserTreeGroupRow, OwnerTable) .Item(StaticCastSharedRef<FSessionBrowserGroupTreeItem>(Item.ToSharedRef()))
415 Если (Item->GetType() == ESessionBrowserTreeNodeType::Session)
417   Возвращает SNew(SSessionBrowserTreeSessionRow, OwnerTable) .Item(StaticCastSharedRef<FSessionBrowserSessionTreeItem>(Item.ToSharedRef()))
421 Возвращает SNew(SSessionBrowserTreeInstanceRow, OwnerTable) .Item(StaticCastSharedRef<FSessionBrowserInstanceTreeItem>(Item.ToSharedRef())) .ToolTipText(this, &SSessionBrowser::HandleSessionTreeRowGetToolTipText, Item) .ShowSelection(true)
```

<a id="sym-961312"></a>

## SSessionBrowser::HandleSessionTreeViewGetChildren

Source/Developer/SessionFrontend/Private/Widgets/Browser/SSessionBrowser.cpp, строка 428 · function

```
void SSessionBrowser::HandleSessionTreeViewGetChildren(TSharedPtr<FSessionBrowserTreeItem> Item,TArray<TSharedPtr<FSessionBrowserTreeItem>> & OutChildren)
```

AST · строки 428–434

```
430 Если (Item.IsValid())
432   Записывает в OutChildren значение Item->GetChildren()
```

<a id="sym-961313"></a>

## SSessionBrowser::HandleSessionTreeViewSelectionChanged

Source/Developer/SessionFrontend/Private/Widgets/Browser/SSessionBrowser.cpp, строка 437 · function

```
void SSessionBrowser::HandleSessionTreeViewSelectionChanged(const TSharedPtr<FSessionBrowserTreeItem> Item,ESelectInfo::Type SelectInfo)
```

AST · строки 437–476

```
439 Записывает в IgnoreSessionManagerEvents значение true
441 Если (Item.IsValid())
443   Если (Item->GetType() == ESessionBrowserTreeNodeType::Instance)
445     Объявляет — const auto& InstanceInfo = StaticCastSharedPtr<FSessionBrowserInstanceTreeItem>(Item)->GetInstanceInfo();
447     Если (InstanceInfo.IsValid())
449       Вызывает SessionManager->SelectSession(InstanceInfo->GetOwnerSession())
451       Вызывает SessionManager->SetInstanceSelected(InstanceInfo.ToSharedRef(), true)
458 Объявляет — TArray<TSharedPtr<ISessionInstanceInfo>> UnselectedSessions;
459 Перебор — for (const auto& InstanceInfo : SessionManager->GetSelectedInstances())
461   Объявляет — const TSharedPtr<FSessionBrowserTreeItem>& InstanceItem = ItemMap.FindRef(InstanceInfo->GetInstanceId());
463   Если (!SessionTreeView->IsItemSelected(InstanceItem))
465     Вызывает UnselectedSessions.Add(InstanceInfo)
469 Перебор — for (const auto& Session : UnselectedSessions)
471   Вызывает SessionManager->SetInstanceSelected(Session.ToSharedRef(), false)
475 Записывает в IgnoreSessionManagerEvents значение false
```

<a id="sym-961314"></a>

## SSessionBrowser::HandleTerminateSessionButtonClicked

Source/Developer/SessionFrontend/Private/Widgets/Browser/SSessionBrowser.cpp, строка 479 · function

```
FReply SSessionBrowser::HandleTerminateSessionButtonClicked()
```

AST · строки 479–501

```
481 Объявляет — int32 DialogResult = FMessageDialog::Open(EAppMsgType::YesNo, LOCTEXT("TerminateSessionDialogPrompt", "Are you sure you want to terminate this session and its instances?"));
483 Если (DialogResult == EAppReturnType::Yes)
485   Объявляет — const TSharedPtr<ISessionInfo>& SelectedSession = SessionManager->GetSelectedSession();
487   Если (SelectedSession.IsValid())
489     Если (SelectedSession->GetSessionOwner() == FPlatformProcess::UserName(false))
491       Вызывает SelectedSession->Terminate()
493     Иначе
495       Вызывает FMessageDialog::Open( EAppMsgType::Ok, FText::Format( LOCTEXT("TerminateDeniedPrompt", "You are not authorized to terminate the currently selected session, because it is owned by {0}"), FText::FromString( SelectedSession->GetSessionOwner() ) ) )
500 Возвращает FReply::Handled()
```

<a id="sym-961315"></a>

## SSessionBrowser::HandleTerminateSessionButtonIsEnabled

Source/Developer/SessionFrontend/Private/Widgets/Browser/SSessionBrowser.cpp, строка 504 · function

```
bool SSessionBrowser::HandleTerminateSessionButtonIsEnabled() const
```

AST · строки 504–507

```
506 Возвращает SessionManager->GetSelectedSession().IsValid()
```

<a id="sym-961316"></a>

## SSessionBrowserCommandBar::Construct

Source/Developer/SessionFrontend/Private/Widgets/Browser/SSessionBrowserCommandBar.cpp, строка 13 · function

```
void SSessionBrowserCommandBar::Construct(const FArguments & InArgs)
```

AST · строки 13–19

```
15 Операция — ChildSlot [ SNew(SHorizontalBox) ]
```

<a id="sym-961317"></a>

## SSessionBrowserCommandBar::SLATE_BEGIN_ARGS

Source/Developer/SessionFrontend/Private/Widgets/Browser/SSessionBrowserCommandBar.h, строка 17 · function

```
SSessionBrowserCommandBar::SLATE_BEGIN_ARGS(SSessionBrowserCommandBar)
```

AST · строки 17–17

```
17 Пустое тело функции.
```

<a id="sym-961318"></a>

## SSessionBrowserCommandBar::Construct

Source/Developer/SessionFrontend/Private/Widgets/Browser/SSessionBrowserCommandBar.h, строка 27 · prototype

```
void SSessionBrowserCommandBar::Construct(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-0962.md#sym-961316)

Комментарий исходника

```
Construct this widget

@param InArgs The declaration data for this widget.
```

<a id="sym-961319"></a>

## SSessionBrowserTreeGroupRow::SLATE_BEGIN_ARGS

Source/Developer/SessionFrontend/Private/Widgets/Browser/SSessionBrowserTreeGroupRow.h, строка 33 · function

```
SSessionBrowserTreeGroupRow::SLATE_BEGIN_ARGS(SSessionBrowserTreeGroupRow)
```

AST · строки 33–33

```
33 Пустое тело функции.
```

<a id="sym-961320"></a>

## SSessionBrowserTreeGroupRow::Construct

Source/Developer/SessionFrontend/Private/Widgets/Browser/SSessionBrowserTreeGroupRow.h, строка 47 · function

```
BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION void SSessionBrowserTreeGroupRow::Construct(const FArguments & InArgs,const TSharedRef<STableViewBase> & InOwnerTableView)
```

AST · строки 47–91

```
49 Записывает в HighlightText значение InArgs._HighlightText
50 Записывает в Item значение InArgs._Item
52 Операция — ChildSlot .Padding(0.0f, 2.0f, 0.0f, 0.0f) [ SNew(SBorder) .BorderBackgroundColor(FLinearColor(0.6f, 0.6f, 0.6f, 1.0f)) .BorderImage(this, &SSessionBrowserTreeGroupRow::HandleBorderBackgroundImage) .Padding(1.5f,3.0f) .ToolTipText(Item->GetToolTipText()) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .FillWidth(1.0f) .VAlign(VAlign_Center) [ SNew(STextBlock) .ColorAndOpacity(this, &SSessionBrowserTreeGroupRow::HandleGroupNameColorAndOpacity) .Text(this, &SSessionBrowserTreeGroupRow::HandleGroupNameText) .Font(FAppStyle::GetFontStyle("DetailsView.CategoryFontStyle")) .ShadowOffset(FVector2D(1.0f, 1.0f)) ] + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(SImage) .Image(this, &SSessionBrowserTreeGroupRow::HandlePullDownImage) .ColorAndOpacity(IsHovered() ? FStyleColors::ForegroundHover : FStyleColors::Foreground) ] ] ]
85 Вызывает STableRow<TSharedPtr<FSessionBrowserGroupTreeItem>>::ConstructInternal( STableRow<TSharedPtr<FSessionBrowserGroupTreeItem>>::FArguments() .ShowSelection(false) .Style(FAppStyle::Get(), "TableView.Row"), InOwnerTableView )
```

<a id="sym-961321"></a>

## SSessionBrowserTreeGroupRow::OnMouseButtonDown

Source/Developer/SessionFrontend/Private/Widgets/Browser/SSessionBrowserTreeGroupRow.h, строка 98 · function

```
FReply SSessionBrowserTreeGroupRow::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 98–110

```
100 Если (MouseEvent.GetEffectingButton() == EKeys::LeftMouseButton)
102   Вызывает ToggleExpansion()
104   Возвращает FReply::Handled()
106 Иначе
108   Возвращает FReply::Unhandled()
```

<a id="sym-961322"></a>

## SSessionBrowserTreeGroupRow::HandleBorderBackgroundImage

Source/Developer/SessionFrontend/Private/Widgets/Browser/SSessionBrowserTreeGroupRow.h, строка 115 · function

```
const FSlateBrush * SSessionBrowserTreeGroupRow::HandleBorderBackgroundImage() const
```

AST · строки 115–125

```
117 Если (IsHovered())
119   Возвращает FAppStyle::GetBrush("Brushes.Hover")
121 Иначе
123   Возвращает FAppStyle::GetBrush("Brushes.Header")
```

<a id="sym-961323"></a>

## SSessionBrowserTreeGroupRow::HandleGroupNameColorAndOpacity

Source/Developer/SessionFrontend/Private/Widgets/Browser/SSessionBrowserTreeGroupRow.h, строка 128 · function

```
FSlateColor SSessionBrowserTreeGroupRow::HandleGroupNameColorAndOpacity() const
```

AST · строки 128–133

```
130 Возвращает (Item->GetChildren().Num() == 0) ? FSlateColor::UseSubduedForeground() : FSlateColor::UseForeground()
```

<a id="sym-961324"></a>

## SSessionBrowserTreeGroupRow::HandleGroupNameText

Source/Developer/SessionFrontend/Private/Widgets/Browser/SSessionBrowserTreeGroupRow.h, строка 136 · function

```
FText SSessionBrowserTreeGroupRow::HandleGroupNameText() const
```

AST · строки 136–146

```
138 Объявляет — int32 NumSessions = Item->GetChildren().Num();
140 Если ((NumSessions > 0) && (Item->GetChildren()[0]->GetType() == ESessionBrowserTreeNodeType::Session))
142   Возвращает FText::Format(LOCTEXT("GroupNameFormat", "{0} ({1})"), Item->GetGroupName(), FText::AsNumber(NumSessions))
145 Возвращает Item->GetGroupName()
```

<a id="sym-961325"></a>

## SSessionBrowserTreeGroupRow::HandlePullDownImage

Source/Developer/SessionFrontend/Private/Widgets/Browser/SSessionBrowserTreeGroupRow.h, строка 149 · function

```
const FSlateBrush * SSessionBrowserTreeGroupRow::HandlePullDownImage() const
```

AST · строки 149–154

```
151 Возвращает IsItemExpanded() ? FAppStyle::GetBrush("Icons.ChevronUp") : FAppStyle::GetBrush("Icons.ChevronDown")
```

<a id="sym-961326"></a>

## SSessionBrowserTreeInstanceRow::SLATE_BEGIN_ARGS

Source/Developer/SessionFrontend/Private/Widgets/Browser/SSessionBrowserTreeInstanceRow.h, строка 38 · function

```
SSessionBrowserTreeInstanceRow::SLATE_BEGIN_ARGS(SSessionBrowserTreeInstanceRow)
```

AST · строки 38–38

```
38 Пустое тело функции.
```

<a id="sym-961327"></a>

## SSessionBrowserTreeInstanceRow::Construct

Source/Developer/SessionFrontend/Private/Widgets/Browser/SSessionBrowserTreeInstanceRow.h, строка 52 · function

```
void SSessionBrowserTreeInstanceRow::Construct(const FArguments & InArgs,const TSharedRef<STableViewBase> & InOwnerTableView)
```

AST · строки 52–58

```
54 Записывает в HighlightText значение InArgs._HighlightText
55 Записывает в Item значение InArgs._Item
57 Вызывает SMultiColumnTableRow<TSharedPtr<FSessionBrowserTreeItem>>::Construct(FSuperRowType::FArguments().ShowSelection(InArgs._ShowSelection).Style(FAppStyle::Get(), "TableView.Row"), InOwnerTableView)
```

<a id="sym-961328"></a>

## SSessionBrowserTreeInstanceRow::GenerateWidgetForColumn

Source/Developer/SessionFrontend/Private/Widgets/Browser/SSessionBrowserTreeInstanceRow.h, строка 69 · function

```
BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION TSharedRef<SWidget> SSessionBrowserTreeInstanceRow::GenerateWidgetForColumn(const FName & ColumnName)
```

AST · строки 69–187

```
71 Если (ColumnName == "Device")
73   Объявляет — TSharedPtr<ISessionInstanceInfo> InstanceInfo = Item->GetInstanceInfo();
75   Если (InstanceInfo.IsValid())
77     Объявляет — const PlatformInfo::FTargetPlatformInfo* const PlatformInfo = PlatformInfo::FindPlatformInfo(*InstanceInfo->GetPlatformName());
79     Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(SBox) .WidthOverride(24) .HeightOverride(24) [ SNew(SImage) .Image((PlatformInfo) ? FAppStyle::GetBrush(PlatformInfo->GetIconStyleName(EPlatformIconSize::Normal)) : FStyleDefaults::GetNoBrush()) ] ] + SHorizontalBox::Slot() .FillWidth(1.0f) .Padding(2.0f, 0.0f, 0.0f, 0.0f) .VAlign(VAlign_Center) [ SNew(STextBlock) .ColorAndOpacity(this, &SSessionBrowserTreeInstanceRow::HandleTextColorAndOpacity) .Text(this, &SSessionBrowserTreeInstanceRow::HandleDeviceColumnText) ]
105 Иначе
105   Если (ColumnName == "Level")
107     Возвращает SNew(SBox) .Padding(FMargin(4.0, 0.0)) .VAlign(VAlign_Center) [ SNew(STextBlock) .ColorAndOpacity(this, &SSessionBrowserTreeInstanceRow::HandleTextColorAndOpacity) .Text(this, &SSessionBrowserTreeInstanceRow::HandleLevelColumnText) ]
116   Иначе
116     Если (ColumnName == "Name")
118       Объявляет — TSharedPtr<ISessionInstanceInfo> InstanceInfo = Item->GetInstanceInfo();
120       Если (InstanceInfo.IsValid())
122         Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .Padding(FMargin(0.0f, 0.0f, 0.0f, 0.0f)) .VAlign(VAlign_Center) [ SNew(SImage) .Image(FSessionFrontendStyle::GetBrush("SessionBrowser.Row.Name")) .ColorAndOpacity(this, &SSessionBrowserTreeInstanceRow::GetNameImageColor) ] + SHorizontalBox::Slot() .AutoWidth() .Padding(FMargin(4.0f, 0.0f, 0.0f, 0.0f)) .VAlign(VAlign_Center) [ SNew(STextBlock) .Font(FAppStyle::GetFontStyle("BoldFont")) .Text(FText::FromString(InstanceInfo->GetInstanceName())) .ColorAndOpacity(this, &SSessionBrowserTreeInstanceRow::HandleTextColorAndOpacity) ]
146     Иначе
146       Если (ColumnName == "Status")
148         Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .Padding(FMargin(4.0f, 0.0f, 0.0f, 0.0f)) .VAlign(VAlign_Center) [ SNew(SImage) .Image(this, &SSessionBrowserTreeInstanceRow::HandleAuthorizedImage) ] + SHorizontalBox::Slot() .AutoWidth() .Padding(FMargin(4.0f, 0.0f, 1.5f, 0.0f)) .VAlign(VAlign_Center) [ SNew(SImage) .Image(FAppStyle::GetBrush("Icons.FilledCircle")) .ColorAndOpacity(this, &SSessionBrowserTreeInstanceRow::HandleStatusImageColor) ]
169       Иначе
169         Если (ColumnName == "Type")
171           Объявляет — TSharedPtr<ISessionInstanceInfo> InstanceInfo = Item->GetInstanceInfo();
173           Если (InstanceInfo.IsValid())
175             Возвращает SNew(SBox) .Padding(FMargin(4.0f, 0.0f)) .VAlign(VAlign_Center) [ SNew(STextBlock) .ColorAndOpacity(this, &SSessionBrowserTreeInstanceRow::HandleTextColorAndOpacity) .Text(this, &SSessionBrowserTreeInstanceRow::HandleInstanceTypeText) ]
186 Возвращает SNullWidget::NullWidget
```

<a id="sym-961329"></a>

## SSessionBrowserTreeInstanceRow::HandleAuthorizedImage

Source/Developer/SessionFrontend/Private/Widgets/Browser/SSessionBrowserTreeInstanceRow.h, строка 193 · function

```
const FSlateBrush * SSessionBrowserTreeInstanceRow::HandleAuthorizedImage() const
```

AST · строки 193–203

```
195 Объявляет — TSharedPtr<ISessionInstanceInfo> InstanceInfo = Item->GetInstanceInfo();
197 Если (InstanceInfo.IsValid() && !InstanceInfo->IsAuthorized())
199   Возвращает FAppStyle::GetBrush("Icons.Lock")
202 Возвращает nullptr
```

<a id="sym-961330"></a>

## SSessionBrowserTreeInstanceRow::HandleDeviceColumnText

Source/Developer/SessionFrontend/Private/Widgets/Browser/SSessionBrowserTreeInstanceRow.h, строка 206 · function

```
FText SSessionBrowserTreeInstanceRow::HandleDeviceColumnText() const
```

AST · строки 206–216

```
208 Объявляет — TSharedPtr<ISessionInstanceInfo> InstanceInfo = Item->GetInstanceInfo();
210 Если (InstanceInfo.IsValid())
212   Возвращает FText::FromString(InstanceInfo->GetDeviceName())
215 Возвращает FText::GetEmpty()
```

<a id="sym-961331"></a>

## SSessionBrowserTreeInstanceRow::GetNameImageColor

Source/Developer/SessionFrontend/Private/Widgets/Browser/SSessionBrowserTreeInstanceRow.h, строка 219 · function

```
FSlateColor SSessionBrowserTreeInstanceRow::GetNameImageColor() const
```

AST · строки 219–229

```
221 Объявляет — TSharedPtr<ISessionInstanceInfo> InstanceInfo = Item->GetInstanceInfo();
223 Если (InstanceInfo.IsValid())
225   Возвращает FLinearColor((GetTypeHash(InstanceInfo->GetInstanceId()) & 0xff) * 360.0f / 256.0f, 0.8f, 0.3f, 1.0f).HSVToLinearRGB()
228 Возвращает FLinearColor::Transparent
```

<a id="sym-961332"></a>

## SSessionBrowserTreeInstanceRow::GetNameTextColor

Source/Developer/SessionFrontend/Private/Widgets/Browser/SSessionBrowserTreeInstanceRow.h, строка 232 · function

```
FSlateColor SSessionBrowserTreeInstanceRow::GetNameTextColor() const
```

AST · строки 232–242

```
234 Объявляет — FSlateColor Color = GetNameImageColor();
236 Если (Color == FLinearColor::Transparent)
238   Записывает в Color значение FSlateColor::UseSubduedForeground()
238   Операция — ;
241 Возвращает Color
```

<a id="sym-961333"></a>

## SSessionBrowserTreeInstanceRow::HandleInstanceBorderBrush

Source/Developer/SessionFrontend/Private/Widgets/Browser/SSessionBrowserTreeInstanceRow.h, строка 245 · function

```
const FSlateBrush * SSessionBrowserTreeInstanceRow::HandleInstanceBorderBrush() const
```

AST · строки 245–260

```
247 Объявляет — TSharedPtr<ISessionInstanceInfo> InstanceInfo = Item->GetInstanceInfo();
249 Если (InstanceInfo.IsValid())
251   Если (FDateTime::UtcNow() - InstanceInfo->GetLastUpdateTime() < FTimespan::FromSeconds(10.0))
253     Возвращает FAppStyle::GetBrush("ErrorReporting.Box")
256   Возвращает FAppStyle::GetBrush("ErrorReporting.EmptyBox")
259 Возвращает nullptr
```

<a id="sym-961334"></a>

## SSessionBrowserTreeInstanceRow::HandleInstanceTypeText

Source/Developer/SessionFrontend/Private/Widgets/Browser/SSessionBrowserTreeInstanceRow.h, строка 263 · function

```
FText SSessionBrowserTreeInstanceRow::HandleInstanceTypeText() const
```

AST · строки 263–273

```
265 Объявляет — TSharedPtr<ISessionInstanceInfo> InstanceInfo = Item->GetInstanceInfo();
267 Если (InstanceInfo.IsValid())
269   Возвращает FText::FromString(InstanceInfo->GetInstanceType())
272 Возвращает FText::GetEmpty()
```

<a id="sym-961335"></a>

## SSessionBrowserTreeInstanceRow::HandleLevelColumnText

Source/Developer/SessionFrontend/Private/Widgets/Browser/SSessionBrowserTreeInstanceRow.h, строка 276 · function

```
FText SSessionBrowserTreeInstanceRow::HandleLevelColumnText() const
```

AST · строки 276–286

```
278 Объявляет — TSharedPtr<ISessionInstanceInfo> InstanceInfo = Item->GetInstanceInfo();
280 Если (InstanceInfo.IsValid())
282   Возвращает FText::FromString(InstanceInfo->GetCurrentLevel())
285 Возвращает FText::GetEmpty()
```

<a id="sym-961336"></a>

## SSessionBrowserTreeInstanceRow::HandleStatusImageColor

Source/Developer/SessionFrontend/Private/Widgets/Browser/SSessionBrowserTreeInstanceRow.h, строка 289 · function

```
FSlateColor SSessionBrowserTreeInstanceRow::HandleStatusImageColor() const
```

AST · строки 289–304

```
291 Объявляет — TSharedPtr<ISessionInstanceInfo> InstanceInfo = Item->GetInstanceInfo();
293 Если (InstanceInfo.IsValid())
295   Если (FDateTime::UtcNow() - InstanceInfo->GetLastUpdateTime() < FTimespan::FromSeconds(10.0))
297     Возвращает FStyleColors::AccentGreen
300   Возвращает FStyleColors::AccentGray
303 Возвращает FStyleColors::Error
```

<a id="sym-961337"></a>

## SSessionBrowserTreeInstanceRow::HandleTextColorAndOpacity

Source/Developer/SessionFrontend/Private/Widgets/Browser/SSessionBrowserTreeInstanceRow.h, строка 307 · function

```
FSlateColor SSessionBrowserTreeInstanceRow::HandleTextColorAndOpacity() const
```

AST · строки 307–320

```
309 Объявляет — TSharedPtr<ISessionInstanceInfo> InstanceInfo = Item->GetInstanceInfo();
311 Если (InstanceInfo.IsValid())
313   Если (FDateTime::UtcNow() - InstanceInfo->GetLastUpdateTime() < FTimespan::FromSeconds(10.0))
315     Возвращает FSlateColor::UseForeground()
319 Возвращает FSlateColor::UseSubduedForeground()
```

<a id="sym-961338"></a>

## SSessionBrowserTreeSessionRow::SLATE_BEGIN_ARGS

Source/Developer/SessionFrontend/Private/Widgets/Browser/SSessionBrowserTreeSessionRow.h, строка 34 · function

```
SSessionBrowserTreeSessionRow::SLATE_BEGIN_ARGS(SSessionBrowserTreeSessionRow)
```

AST · строки 34–34

```
34 Пустое тело функции.
```

<a id="sym-961339"></a>

## SSessionBrowserTreeSessionRow::Construct

Source/Developer/SessionFrontend/Private/Widgets/Browser/SSessionBrowserTreeSessionRow.h, строка 48 · function

```
BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION void SSessionBrowserTreeSessionRow::Construct(const FArguments & InArgs,const TSharedRef<STableViewBase> & InOwnerTableView)
```

AST · строки 48–88

```
50 Записывает в HighlightText значение InArgs._HighlightText
51 Записывает в Item значение InArgs._Item
53 Операция — ChildSlot .Padding(0.0f, 2.0f, 0.0f, 0.0f) [ SNew(SBox) .Padding(FMargin(0.0f, 3.0f, 16.0f, 3.0f)) .ToolTipText(this, &SSessionBrowserTreeSessionRow::HandleBorderToolTipText) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(2.0f, 2.0f, 2.0f, 2.0f) [ SNew(SExpanderArrow, SharedThis(this)) .IndentAmount(0.0f) ] + SHorizontalBox::Slot() .FillWidth(1.0f) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(this, &SSessionBrowserTreeSessionRow::HandleSessionNameText) .Font(FAppStyle::GetFontStyle("PropertyWindow.NormalFont")) ] ] ]
82 Вызывает STableRow<TSharedPtr<FSessionBrowserSessionTreeItem>>::ConstructInternal( STableRow<TSharedPtr<FSessionBrowserSessionTreeItem>>::FArguments() .ShowSelection(false) .Style(FAppStyle::Get(), "TableView.Row"), InOwnerTableView )
```

<a id="sym-961340"></a>

## SSessionBrowserTreeSessionRow::SanitizeSessionName

Source/Developer/SessionFrontend/Private/Widgets/Browser/SSessionBrowserTreeSessionRow.h, строка 93 · function

```
FText SSessionBrowserTreeSessionRow::SanitizeSessionName(const TSharedPtr<ISessionInfo> & SessionInfo) const
```

AST · строки 93–129

```
95 Объявляет — const FString& SessionName = SessionInfo->GetSessionName();
96 Объявляет — const FString& SessionOwner = SessionInfo->GetSessionOwner();
99 Если (!SessionName.IsEmpty())
101   Если (SessionInfo->GetSessionOwner() != FPlatformProcess::UserName(false))
103     Возвращает FText::Format(LOCTEXT("SessionNameFormat", "{0} - {1}"), FText::FromString(SessionName), FText::FromString(SessionOwner))
106   Возвращает FText::FromString(SessionName)
110 Объявляет — TArray<TSharedPtr<ISessionInstanceInfo>> Instances;
111 Вызывает SessionInfo->GetInstances(Instances)
113 Если (Instances.Num() > 0)
115   Объявляет — const TSharedPtr<ISessionInstanceInfo>& FirstInstance = Instances[0];
117   Если ((Instances.Num() == 1) && FApp::IsThisInstance(FirstInstance->GetInstanceId()))
119     Возвращает LOCTEXT("ThisApplicationSessionText", "This Application")
123 Если (SessionInfo->GetSessionOwner() != FPlatformProcess::UserName(false))
125   Возвращает FText::Format(LOCTEXT("UnnamedSessionFormat", "Unnamed - {0}"), FText::FromString(SessionOwner))
128 Возвращает LOCTEXT("UnnamedSessionText", "Unnamed")
```

<a id="sym-961341"></a>

## SSessionBrowserTreeSessionRow::OnMouseButtonDown

Source/Developer/SessionFrontend/Private/Widgets/Browser/SSessionBrowserTreeSessionRow.h, строка 135 · function

```
FReply SSessionBrowserTreeSessionRow::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 135–147

```
137 Если (MouseEvent.GetEffectingButton() == EKeys::LeftMouseButton)
139   Вызывает ToggleExpansion()
141   Возвращает FReply::Handled()
143 Иначе
145   Возвращает FReply::Unhandled()
```

<a id="sym-961342"></a>

## SSessionBrowserTreeSessionRow::HandleBorderBackgroundImage

Source/Developer/SessionFrontend/Private/Widgets/Browser/SSessionBrowserTreeSessionRow.h, строка 152 · function

```
const FSlateBrush * SSessionBrowserTreeSessionRow::HandleBorderBackgroundImage() const
```

AST · строки 152–162

```
154 Если (IsHovered())
156   Возвращает FAppStyle::GetBrush("Brushes.Hover")
158 Иначе
160   Возвращает FAppStyle::GetBrush("Brushes.Header")
```

<a id="sym-961343"></a>

## SSessionBrowserTreeSessionRow::HandleBorderToolTipText

Source/Developer/SessionFrontend/Private/Widgets/Browser/SSessionBrowserTreeSessionRow.h, строка 165 · function

```
FText SSessionBrowserTreeSessionRow::HandleBorderToolTipText() const
```

AST · строки 165–184

```
167 Объявляет — FTextBuilder ToolTipTextBuilder;
169 Объявляет — TSharedPtr<ISessionInfo> SessionInfo = Item->GetSessionInfo();
171 Если (SessionInfo.IsValid())
173   Объявляет — const FCoreTexts& CoreTexts = FCoreTexts::Get();
175   Вызывает ToolTipTextBuilder.AppendLineFormat(LOCTEXT("SessionToolTipSessionId", "Session ID: {0}"), FText::FromString(SessionInfo->GetSessionId().ToString(EGuidFormats::DigitsWithHyphensInBraces)))
176   Вызывает ToolTipTextBuilder.AppendLine()
177   Вызывает ToolTipTextBuilder.AppendLineFormat(LOCTEXT("SessionToolTipNumInstances", "Total Instances: {0}"), FText::AsNumber(SessionInfo->GetNumInstances()))
178   Вызывает ToolTipTextBuilder.AppendLineFormat(LOCTEXT("SessionToolTipIsStandalone", "Is Standalone: {0}"), SessionInfo->IsStandalone() ? CoreTexts.Yes : CoreTexts.No)
179   Вызывает ToolTipTextBuilder.AppendLine()
180   Вызывает ToolTipTextBuilder.AppendLineFormat(LOCTEXT("SessionToolTipLastUpdateTime", "Last Update Time: {0}"), FText::AsDateTime(SessionInfo->GetLastUpdateTime()))
183 Возвращает ToolTipTextBuilder.ToText()
```

<a id="sym-961344"></a>

## SSessionBrowserTreeSessionRow::HandleSessionNameText

Source/Developer/SessionFrontend/Private/Widgets/Browser/SSessionBrowserTreeSessionRow.h, строка 187 · function

```
FText SSessionBrowserTreeSessionRow::HandleSessionNameText() const
```

AST · строки 187–190

```
189 Возвращает SanitizeSessionName(Item->GetSessionInfo())
```

<a id="sym-961345"></a>

## SSessionConsole::~SSessionConsole

Source/Developer/SessionFrontend/Private/Widgets/Console/SSessionConsole.cpp, строка 30 · function

```
SSessionConsole::~SSessionConsole()
```

AST · строки 30–38

```
32 Если (SessionManager.IsValid())
34   Вызывает SessionManager->OnInstanceSelectionChanged().RemoveAll(this)
35   Вызывает SessionManager->OnLogReceived().RemoveAll(this)
36   Вызывает SessionManager->OnSelectedSessionChanged().RemoveAll(this)
```

<a id="sym-961346"></a>

## SSessionConsole::Construct

Source/Developer/SessionFrontend/Private/Widgets/Console/SSessionConsole.cpp, строка 45 · function

```
BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION void SSessionConsole::Construct(const FArguments & InArgs,TSharedRef<ISessionManager> InSessionManager)
```

AST · строки 45–174

```
47 Записывает в SessionManager значение InSessionManager
48 Записывает в ShouldScrollToLast значение true
51 Записывает в UICommandList значение MakeShareable(new FUICommandList)
52 Вызывает BindCommands()
54 Операция — ChildSlot [ SNew(SOverlay) + SOverlay::Slot() [ SNew(SVerticalBox) .IsEnabled(this, &SSessionConsole::HandleMainContentIsEnabled) + SVerticalBox::Slot() .AutoHeight() [ // toolbar SNew(SSessionConsoleToolbar, UICommandList.ToSharedRef()) ] + SVerticalBox::Slot() .AutoHeight() .Padding(0.0f, 4.0f, 0.0f, 0.0f) [ // filter bar SNew(SExpandableArea) .AreaTitle(LOCTEXT("FilterBarAreaTitle", "Log Filter")) .InitiallyCollapsed(true) .Padding(FMargin(8.0f, 6.0f)) .BodyContent() [ SAssignNew(FilterBar, SSessionConsoleFilterBar) .OnFilterChanged(this, &SSessionConsole::HandleFilterChanged) ] ] //content area for the log + SVerticalBox::Slot() .FillHeight(1.0f) .Padding(0.0f, 4.0f, 0.0f, 0.0f) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .FillWidth(1.0f) [ // log list SNew(SBorder) .BorderImage(FAppStyle::GetBrush("ToolPanel.GroupBorder")) .Padding(0.0f) [ SAssignNew(LogListView, SListView<TSharedPtr<FSessionLogMessage>>) .ListItemsSource(&LogMessages) .SelectionMode(ESelectionMode::Multi) .OnGenerateRow(this, &SSessionConsole::HandleLogListGenerateRow) .OnItemScrolledIntoView(this, &SSessionConsole::HandleLogListItemScrolledIntoView) .HeaderRow ( SNew(SHeaderRow) + SHeaderRow::Column("Verbosity") .DefaultLabel(LOCTEXT("LogListVerbosityColumnHeader", " ")) .FixedWidth(24.0f) + SHeaderRow::Column("Instance") .DefaultLabel(LOCTEXT("LogListHostNameColumnHeader", "Instance")) .FillWidth(0.20f) + SHeaderRow::Column("TimeSeconds") .DefaultLabel(LOCTEXT("LogListTimestampColumnHeader", "Seconds")) .FillWidth(0.10f) + SHeaderRow::Column("Message") .DefaultLabel(LOCTEXT("LogListTextColumnHeader", "Message")) .FillWidth(0.70f) ) ] ] //Shortcut buttons + SHorizontalBox::Slot() .FillWidth(0.2f) [ SAssignNew(ShortcutWindow, SSessionConsoleShortcutWindow) .OnCommandSubmitted(this, &SSessionConsole::HandleCommandSubmitted) ] ] + SVerticalBox::Slot() .AutoHeight() .Padding(0.0f, 4.0f, 0.0f, 0.0f) [ SNew(SBorder) .Padding(FMargin(8.0f, 6.0f)) .BorderImage(FAppStyle::GetBrush("ToolPanel.GroupBorder")) [ // command bar SAssignNew(CommandBar, SSessionConsoleCommandBar) .OnCommandSubmitted(this, &SSessionConsole::HandleCommandSubmitted) .OnPromoteToShortcutClicked(this, &SSessionConsole::HandleCommandBarPromoteToShortcutClicked) ] ] ] + SOverlay::Slot() .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("NotificationList.ItemBackground")) .Padding(8.0f) .Visibility(this, &SSessionConsole::HandleSelectSessionOverlayVisibility) [ SNew(STextBlock) .Text(LOCTEXT("SelectSessionOverlayText", "Please select at least one instance from the Session Browser")) ] ] ]
169 Вызывает SessionManager->OnInstanceSelectionChanged().AddSP(this, &SSessionConsole::HandleSessionManagerInstanceSelectionChanged)
170 Вызывает SessionManager->OnLogReceived().AddSP(this, &SSessionConsole::HandleSessionManagerLogReceived)
171 Вызывает SessionManager->OnSelectedSessionChanged().AddSP(this, &SSessionConsole::HandleSessionManagerSelectedSessionChanged)
173 Вызывает ReloadLog(true)
```

<a id="sym-961347"></a>

## SSessionConsole::BindCommands

Source/Developer/SessionFrontend/Private/Widgets/Console/SSessionConsole.cpp, строка 181 · function

```
END_SLATE_FUNCTION_BUILD_OPTIMIZATION void SSessionConsole::BindCommands()
```

AST · строки 181–201

```
183 Вызывает FSessionConsoleCommands::Register()
185 Объявляет — const FSessionConsoleCommands& Commands = FSessionConsoleCommands::Get();
187 Вызывает UICommandList->MapAction( Commands.Clear, FExecuteAction::CreateSP(this, &SSessionConsole::HandleClearActionExecute), FCanExecuteAction::CreateSP(this, &SSessionConsole::HandleClearActionCanExecute))
192 Вызывает UICommandList->MapAction( Commands.SessionCopy, FExecuteAction::CreateSP(this, &SSessionConsole::HandleCopyActionExecute), FCanExecuteAction::CreateSP(this, &SSessionConsole::HandleCopyActionCanExecute))
197 Вызывает UICommandList->MapAction( Commands.SessionSave, FExecuteAction::CreateSP(this, &SSessionConsole::HandleSaveActionExecute), FCanExecuteAction::CreateSP(this, &SSessionConsole::HandleSaveActionCanExecute))
```

<a id="sym-961348"></a>

## SSessionConsole::ClearLog

Source/Developer/SessionFrontend/Private/Widgets/Console/SSessionConsole.cpp, строка 204 · function

```
void SSessionConsole::ClearLog()
```

AST · строки 204–208

```
206 Вызывает LogMessages.Reset()
207 Вызывает LogListView->RequestListRefresh()
```

<a id="sym-961349"></a>

## SSessionConsole::CopyLog

Source/Developer/SessionFrontend/Private/Widgets/Console/SSessionConsole.cpp, строка 211 · function

```
void SSessionConsole::CopyLog()
```

AST · строки 211–229

```
213 Объявляет — TArray<TSharedPtr<FSessionLogMessage>> SelectedItems = LogListView->GetSelectedItems();
215 Если (SelectedItems.Num() == 0)
217   Завершает вызов без значения
220 Объявляет — FString SelectedText;
222 Перебор — for (const auto& Item : SelectedItems)
224   Обновляет SelectedText операцией += с FString::Printf(TEXT("%s [%s] %09.3f: %s"), *Item->Time.ToString(), *Item->InstanceName, Item->TimeSeconds, *Item->Text)
225   Обновляет SelectedText операцией += с LINE_TERMINATOR
228 Вызывает FPlatformApplicationMisc::ClipboardCopy(*SelectedText)
```

<a id="sym-961350"></a>

## SSessionConsole::ReloadLog

Source/Developer/SessionFrontend/Private/Widgets/Console/SSessionConsole.cpp, строка 232 · function

```
void SSessionConsole::ReloadLog(bool FullyReload)
```

AST · строки 232–274

```
235 Если (FullyReload)
237   Вызывает AvailableLogs.Reset()
239   Объявляет — const auto& SelectedInstances = SessionManager->GetSelectedInstances();
241   Перебор — for (const auto& Instance : SelectedInstances)
243     Объявляет — const TArray<TSharedPtr<FSessionLogMessage>>& InstanceLog = Instance->GetLog();
245     Перебор — for (const auto& LogMessage : InstanceLog)
247       Вызывает AvailableLogs.HeapPush(LogMessage, FSessionLogMessage::TimeComparer())
251   Вызывает CommandBar->SetNumSelectedInstances(SelectedInstances.Num())
254 Вызывает LogMessages.Reset()
257 Вызывает FilterBar->ResetFilter()
259 Перебор — for (const auto& LogMessage : AvailableLogs)
261   Если (FilterBar->FilterLogMessage(LogMessage.ToSharedRef()))
263     Вызывает LogMessages.Add(LogMessage)
268 Вызывает LogListView->RequestListRefresh()
270 Если (LogMessages.Num() > 0)
272   Вызывает LogListView->RequestScrollIntoView(LogMessages.Last())
```

<a id="sym-961351"></a>

## SSessionConsole::SaveLog

Source/Developer/SessionFrontend/Private/Widgets/Console/SSessionConsole.cpp, строка 277 · function

```
void SSessionConsole::SaveLog()
```

AST · строки 277–346

```
279 Объявляет — IDesktopPlatform* DesktopPlatform = FDesktopPlatformModule::Get();
281 Если (DesktopPlatform == nullptr)
283   Вызывает FMessageDialog::Open(EAppMsgType::Ok, LOCTEXT("SaveLogDialogUnsupportedError", "Saving is not supported on this platform!"))
285   Завершает вызов без значения
288 Объявляет — TArray<FString> Filenames;
291 Объявляет — TSharedPtr<SWindow> ParentWindow = FSlateApplication::Get().FindWidgetWindow(AsShared());
292 Объявляет — void* ParentWindowHandle = (ParentWindow.IsValid() && ParentWindow->GetNativeWindow().IsValid()) ? ParentWindow->GetNativeWindow()->GetOSWindowHandle() : nullptr;
294 Если (!DesktopPlatform->SaveFileDialog( ParentWindowHandle, LOCTEXT("SaveLogDialogTitle", "Save Log As...").ToString(), LastLogFileSaveDirectory, TEXT("Session.log"), TEXT("Log Files (*.log)|*.log"), EFileDialogFlags::None, Filenames))
303   Завершает вызов без значения
307 Если (Filenames.Num() == 0)
309   Завершает вызов без значения
312 Объявляет — FString Filename = Filenames[0];
315 Записывает в LastLogFileSaveDirectory значение FPaths::GetPath(Filename)
318 Если (FPaths::GetExtension(Filename).IsEmpty())
320   Обновляет Filename операцией += с Filename + TEXT(".log")
324 Объявляет — FArchive* LogFile = IFileManager::Get().CreateFileWriter(*Filename);
326 Если (LogFile != nullptr)
328   Перебор — for (const auto& LogMessage : LogMessages)
330     Объявляет — FString LogEntry = FString::Printf(TEXT("%s [%s] %09.3f: %s"), *LogMessage->Time.ToString(), *LogMessage->InstanceName, LogMessage->TimeSeconds, *LogMessage->Text) + LINE_TERMINATOR;
336     Вызывает LogFile->Serialize(TCHAR_TO_ANSI(*LogEntry), LogEntry.Len())
339   Вызывает LogFile->Close()
340   Операция — delete LogFile
342 Иначе
344   Вызывает FMessageDialog::Open(EAppMsgType::Ok, LOCTEXT("SaveLogDialogFileError", "Failed to open the specified file for saving!"))
```

<a id="sym-961352"></a>

## SSessionConsole::SendCommand

Source/Developer/SessionFrontend/Private/Widgets/Console/SSessionConsole.cpp, строка 349 · function

```
void SSessionConsole::SendCommand(const FString & CommandString)
```

AST · строки 349–360

```
351 Если (CommandString.IsEmpty())
353   Завершает вызов без значения
356 Перебор — for (auto& Instance : SessionManager->GetSelectedInstances())
358   Вызывает Instance->ExecuteCommand(CommandString)
```

<a id="sym-961353"></a>

## SSessionConsole::OnKeyDown

Source/Developer/SessionFrontend/Private/Widgets/Console/SSessionConsole.cpp, строка 367 · function

```
FReply SSessionConsole::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

AST · строки 367–387

```
369 Если (InKeyEvent.IsControlDown())
371   Если (InKeyEvent.GetKey() == EKeys::C)
373     Вызывает CopyLog()
375     Возвращает FReply::Handled()
378   Если (InKeyEvent.GetKey() == EKeys::S)
380     Вызывает SaveLog()
382     Возвращает FReply::Handled()
386 Возвращает FReply::Unhandled()
```

<a id="sym-961354"></a>

## SSessionConsole::HandleClearActionExecute

Source/Developer/SessionFrontend/Private/Widgets/Console/SSessionConsole.cpp, строка 393 · function

```
void SSessionConsole::HandleClearActionExecute()
```

Передаёт управление ClearLog без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 393–396

```
395 Вызывает ClearLog()
```

<a id="sym-961355"></a>

## SSessionConsole::HandleClearActionCanExecute

Source/Developer/SessionFrontend/Private/Widgets/Console/SSessionConsole.cpp, строка 399 · function

```
bool SSessionConsole::HandleClearActionCanExecute()
```

AST · строки 399–402

```
401 Возвращает (LogMessages.Num() > 0)
```

<a id="sym-961356"></a>

## SSessionConsole::HandleCommandBarPromoteToShortcutClicked

Source/Developer/SessionFrontend/Private/Widgets/Console/SSessionConsole.cpp, строка 405 · function

```
void SSessionConsole::HandleCommandBarPromoteToShortcutClicked(const FString & CommandString)
```

Передаёт управление ShortcutWindow->AddShortcut с аргументами CommandString, CommandString. Сам вызов записан как отдельная инструкция.

AST · строки 405–408

```
407 Вызывает ShortcutWindow->AddShortcut(CommandString, CommandString)
```

<a id="sym-961357"></a>

## SSessionConsole::HandleCommandSubmitted

Source/Developer/SessionFrontend/Private/Widgets/Console/SSessionConsole.cpp, строка 411 · function

```
void SSessionConsole::HandleCommandSubmitted(const FString & CommandString)
```

Передаёт управление SendCommand с аргументами CommandString. Сам вызов записан как отдельная инструкция.

AST · строки 411–414

```
413 Вызывает SendCommand(CommandString)
```

<a id="sym-961358"></a>

## SSessionConsole::HandleCopyActionExecute

Source/Developer/SessionFrontend/Private/Widgets/Console/SSessionConsole.cpp, строка 417 · function

```
void SSessionConsole::HandleCopyActionExecute()
```

Передаёт управление CopyLog без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 417–420

```
419 Вызывает CopyLog()
```

<a id="sym-961359"></a>

## SSessionConsole::HandleCopyActionCanExecute

Source/Developer/SessionFrontend/Private/Widgets/Console/SSessionConsole.cpp, строка 423 · function

```
bool SSessionConsole::HandleCopyActionCanExecute()
```

AST · строки 423–426

```
425 Возвращает (LogListView->GetNumItemsSelected() > 0)
```

<a id="sym-961360"></a>

## SSessionConsole::HandleFilterChanged

Source/Developer/SessionFrontend/Private/Widgets/Console/SSessionConsole.cpp, строка 429 · function

```
void SSessionConsole::HandleFilterChanged()
```

AST · строки 429–434

```
431 Записывает в HighlightText значение FilterBar->GetFilterText().ToString()
433 Вызывает ReloadLog(false)
```

<a id="sym-961361"></a>

## SSessionConsole::HandleLogListItemScrolledIntoView

Source/Developer/SessionFrontend/Private/Widgets/Console/SSessionConsole.cpp, строка 437 · function

```
void SSessionConsole::HandleLogListItemScrolledIntoView(TSharedPtr<FSessionLogMessage> Item,const TSharedPtr<ITableRow> & TableRow)
```

AST · строки 437–447

```
439 Если (LogMessages.Num() > 0)
441   Записывает в ShouldScrollToLast значение LogListView->IsItemVisible(LogMessages.Last())
443 Иначе
445   Записывает в ShouldScrollToLast значение true
```

<a id="sym-961362"></a>

## SSessionConsole::HandleLogListGenerateRow

Source/Developer/SessionFrontend/Private/Widgets/Console/SSessionConsole.cpp, строка 450 · function

```
TSharedRef<ITableRow> SSessionConsole::HandleLogListGenerateRow(TSharedPtr<FSessionLogMessage> Message,const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 450–456

```
452 Возвращает SNew(SSessionConsoleLogTableRow, OwnerTable) .HighlightText(this, &SSessionConsole::HandleLogListGetHighlightText) .LogMessage(Message) .ToolTipText(FText::FromString(Message->Text))
```

<a id="sym-961363"></a>

## SSessionConsole::HandleLogListGetHighlightText

Source/Developer/SessionFrontend/Private/Widgets/Console/SSessionConsole.cpp, строка 459 · function

```
FText SSessionConsole::HandleLogListGetHighlightText() const
```

Возвращает результат FText::FromString с аргументами HighlightText. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 459–462

```
461 Возвращает FText::FromString(HighlightText)
```

<a id="sym-961364"></a>

## SSessionConsole::HandleMainContentIsEnabled

Source/Developer/SessionFrontend/Private/Widgets/Console/SSessionConsole.cpp, строка 465 · function

```
bool SSessionConsole::HandleMainContentIsEnabled() const
```

AST · строки 465–468

```
467 Возвращает (SessionManager->GetSelectedInstances().Num() > 0)
```

<a id="sym-961365"></a>

## SSessionConsole::HandleSaveActionExecute

Source/Developer/SessionFrontend/Private/Widgets/Console/SSessionConsole.cpp, строка 471 · function

```
void SSessionConsole::HandleSaveActionExecute()
```

Передаёт управление SaveLog без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 471–474

```
473 Вызывает SaveLog()
```

<a id="sym-961366"></a>

## SSessionConsole::HandleSaveActionCanExecute

Source/Developer/SessionFrontend/Private/Widgets/Console/SSessionConsole.cpp, строка 477 · function

```
bool SSessionConsole::HandleSaveActionCanExecute()
```

AST · строки 477–480

```
479 Возвращает (LogMessages.Num() > 0)
```

<a id="sym-961367"></a>

## SSessionConsole::HandleSelectSessionOverlayVisibility

Source/Developer/SessionFrontend/Private/Widgets/Console/SSessionConsole.cpp, строка 483 · function

```
EVisibility SSessionConsole::HandleSelectSessionOverlayVisibility() const
```

AST · строки 483–491

```
485 Если (SessionManager->GetSelectedInstances().Num() > 0)
487   Возвращает EVisibility::Hidden
490 Возвращает EVisibility::Visible
```

<a id="sym-961368"></a>

## SSessionConsole::HandleSessionManagerInstanceSelectionChanged

Source/Developer/SessionFrontend/Private/Widgets/Console/SSessionConsole.cpp, строка 494 · function

```
void SSessionConsole::HandleSessionManagerInstanceSelectionChanged(const TSharedPtr<ISessionInstanceInfo> &,bool)
```

Передаёт управление ReloadLog с аргументами true. Сам вызов записан как отдельная инструкция.

AST · строки 494–497

```
496 Вызывает ReloadLog(true)
```

<a id="sym-961369"></a>

## SSessionConsole::HandleSessionManagerLogReceived

Source/Developer/SessionFrontend/Private/Widgets/Console/SSessionConsole.cpp, строка 500 · function

```
void SSessionConsole::HandleSessionManagerLogReceived(const TSharedRef<ISessionInfo> & Session,const TSharedRef<ISessionInstanceInfo> & Instance,const TSharedRef<FSessionLogMessage> & Message)
```

AST · строки 500–522

```
502 Если (!SessionManager->IsInstanceSelected(Instance))
504   Завершает вызов без значения
508 Вызывает AvailableLogs.Add(Message)
509 Если (!FilterBar->FilterLogMessage(Message))
511   Завершает вызов без значения
514 Вызывает LogMessages.Add(Message)
516 Вызывает LogListView->RequestListRefresh()
518 Если (ShouldScrollToLast)
520   Вызывает LogListView->RequestScrollIntoView(Message)
```

<a id="sym-961370"></a>

## SSessionConsole::HandleSessionManagerSelectedSessionChanged

Source/Developer/SessionFrontend/Private/Widgets/Console/SSessionConsole.cpp, строка 525 · function

```
void SSessionConsole::HandleSessionManagerSelectedSessionChanged(const TSharedPtr<ISessionInfo> & SelectedSession)
```

Передаёт управление ReloadLog с аргументами true. Сам вызов записан как отдельная инструкция.

AST · строки 525–528

```
527 Вызывает ReloadLog(true)
```

<a id="sym-961371"></a>

## SSessionConsole::SLATE_BEGIN_ARGS

Source/Developer/SessionFrontend/Private/Widgets/Console/SSessionConsole.h, строка 34 · function

```
SSessionConsole::SLATE_BEGIN_ARGS(SSessionConsole)
```

AST · строки 34–34

```
34 Пустое тело функции.
```

<a id="sym-961372"></a>

## SSessionConsole::~SSessionConsole

Source/Developer/SessionFrontend/Private/Widgets/Console/SSessionConsole.h, строка 40 · prototype

```
SSessionConsole::~SSessionConsole()
```

[Разбор связанной реализации](symbols-0962.md#sym-961345)

Комментарий исходника

```
Destructor.
```

<a id="sym-961373"></a>

## SSessionConsole::Construct

Source/Developer/SessionFrontend/Private/Widgets/Console/SSessionConsole.h, строка 50 · prototype

```
void SSessionConsole::Construct(const FArguments & InArgs,TSharedRef<ISessionManager> InSessionManager)
```

Комментарий исходника

```
Construct this widget

@param InArgs The declaration data for this widget.
@param InSessionManager The session manager to use.
```

<a id="sym-961374"></a>

## SSessionConsole::BindCommands

Source/Developer/SessionFrontend/Private/Widgets/Console/SSessionConsole.h, строка 55 · prototype

```
void SSessionConsole::BindCommands()
```

Комментарий исходника

```
Binds the device commands on our toolbar.
```

<a id="sym-961375"></a>

## SSessionConsole::ClearLog

Source/Developer/SessionFrontend/Private/Widgets/Console/SSessionConsole.h, строка 62 · prototype

```
void SSessionConsole::ClearLog()
```

[Разбор связанной реализации](symbols-0962.md#sym-961348)

Комментарий исходника

```
Clears the log list view.

@see CopyLog, ReloadLog, SaveLog
```

<a id="sym-961376"></a>

## SSessionConsole::CopyLog

Source/Developer/SessionFrontend/Private/Widgets/Console/SSessionConsole.h, строка 69 · prototype

```
void SSessionConsole::CopyLog()
```

[Разбор связанной реализации](symbols-0962.md#sym-961349)

Комментарий исходника

```
Copies the selected log messages to the clipboard.

@see ClearLog, ReloadLog, SaveLog
```

<a id="sym-961377"></a>

## SSessionConsole::ReloadLog

Source/Developer/SessionFrontend/Private/Widgets/Console/SSessionConsole.h, строка 77 · prototype

```
void SSessionConsole::ReloadLog(bool FullyReload)
```

[Разбор связанной реализации](symbols-0962.md#sym-961350)

Комментарий исходника

```
Reloads the log messages for the currently selected engine instances.

@param FullyReload Whether to fully reload the log entries or only re-apply filtering.
@see ClearLog, CopyLog, SaveLog
```

<a id="sym-961378"></a>

## SSessionConsole::SaveLog

Source/Developer/SessionFrontend/Private/Widgets/Console/SSessionConsole.h, строка 84 · prototype

```
void SSessionConsole::SaveLog()
```

[Разбор связанной реализации](symbols-0962.md#sym-961351)

Комментарий исходника

```
Saves all log messages to a file.

@see ClearLog, CopyLog, ReloadLog
```

<a id="sym-961379"></a>

## SSessionConsole::SendCommand

Source/Developer/SessionFrontend/Private/Widgets/Console/SSessionConsole.h, строка 91 · prototype

```
void SSessionConsole::SendCommand(const FString & CommandString)
```

[Разбор связанной реализации](symbols-0962.md#sym-961352)

Комментарий исходника

```
Sends the command entered into the input field.

@param CommandString The command string to send.
```

<a id="sym-961380"></a>

## SSessionConsole::OnKeyDown

Source/Developer/SessionFrontend/Private/Widgets/Console/SSessionConsole.h, строка 97 · prototype

```
FReply SSessionConsole::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

[Разбор связанной реализации](symbols-0962.md#sym-961353)

<a id="sym-961381"></a>

## SSessionConsole::HandleClearActionExecute

Source/Developer/SessionFrontend/Private/Widgets/Console/SSessionConsole.h, строка 102 · prototype

```
void SSessionConsole::HandleClearActionExecute()
```

[Разбор связанной реализации](symbols-0962.md#sym-961354)

Комментарий исходника

```
Callback for executing the 'Clear' action.
```

<a id="sym-961382"></a>

## SSessionConsole::HandleClearActionCanExecute

Source/Developer/SessionFrontend/Private/Widgets/Console/SSessionConsole.h, строка 105 · prototype

```
bool SSessionConsole::HandleClearActionCanExecute()
```

[Разбор связанной реализации](symbols-0962.md#sym-961355)

Комментарий исходника

```
Callback for determining the 'Clear' action can execute.
```

<a id="sym-961383"></a>

## SSessionConsole::HandleCopyActionExecute

Source/Developer/SessionFrontend/Private/Widgets/Console/SSessionConsole.h, строка 108 · prototype

```
void SSessionConsole::HandleCopyActionExecute()
```

[Разбор связанной реализации](symbols-0962.md#sym-961358)

Комментарий исходника

```
Callback for executing the 'Copy' action.
```

<a id="sym-961384"></a>

## SSessionConsole::HandleCopyActionCanExecute

Source/Developer/SessionFrontend/Private/Widgets/Console/SSessionConsole.h, строка 111 · prototype

```
bool SSessionConsole::HandleCopyActionCanExecute()
```

[Разбор связанной реализации](symbols-0962.md#sym-961359)

Комментарий исходника

```
Callback for determining the 'Copy' action can execute.
```

<a id="sym-961385"></a>

## SSessionConsole::HandleSaveActionExecute

Source/Developer/SessionFrontend/Private/Widgets/Console/SSessionConsole.h, строка 114 · prototype

```
void SSessionConsole::HandleSaveActionExecute()
```

[Разбор связанной реализации](symbols-0962.md#sym-961365)

Комментарий исходника

```
Callback for executing the 'Save' action.
```

<a id="sym-961386"></a>

## SSessionConsole::HandleSaveActionCanExecute

Source/Developer/SessionFrontend/Private/Widgets/Console/SSessionConsole.h, строка 117 · prototype

```
bool SSessionConsole::HandleSaveActionCanExecute()
```

[Разбор связанной реализации](symbols-0962.md#sym-961366)

Комментарий исходника

```
Callback for determining the 'Save' action can execute.
```

<a id="sym-961387"></a>

## SSessionConsole::HandleCommandBarPromoteToShortcutClicked

Source/Developer/SessionFrontend/Private/Widgets/Console/SSessionConsole.h, строка 120 · prototype

```
void SSessionConsole::HandleCommandBarPromoteToShortcutClicked(const FString & CommandString)
```

[Разбор связанной реализации](symbols-0962.md#sym-961356)

Комментарий исходника

```
Callback for promoting console command to shortcuts.
```

<a id="sym-961388"></a>

## SSessionConsole::HandleCommandSubmitted

Source/Developer/SessionFrontend/Private/Widgets/Console/SSessionConsole.h, строка 123 · prototype

```
void SSessionConsole::HandleCommandSubmitted(const FString & CommandString)
```

[Разбор связанной реализации](symbols-0962.md#sym-961357)

Комментарий исходника

```
Callback for submitting console commands.
```

<a id="sym-961389"></a>

## SSessionConsole::HandleFilterChanged

Source/Developer/SessionFrontend/Private/Widgets/Console/SSessionConsole.h, строка 126 · prototype

```
void SSessionConsole::HandleFilterChanged()
```

[Разбор связанной реализации](symbols-0962.md#sym-961360)

Комментарий исходника

```
Callback for changing the filter settings.
```

<a id="sym-961390"></a>

## SSessionConsole::HandleLogListItemScrolledIntoView

Source/Developer/SessionFrontend/Private/Widgets/Console/SSessionConsole.h, строка 129 · prototype

```
void SSessionConsole::HandleLogListItemScrolledIntoView(TSharedPtr<FSessionLogMessage> Item,const TSharedPtr<ITableRow> & TableRow)
```

[Разбор связанной реализации](symbols-0962.md#sym-961361)

Комментарий исходника

```
Callback for scrolling a log item into view.
```

<a id="sym-961391"></a>

## SSessionConsole::HandleLogListGenerateRow

Source/Developer/SessionFrontend/Private/Widgets/Console/SSessionConsole.h, строка 132 · prototype

```
TSharedRef<ITableRow> SSessionConsole::HandleLogListGenerateRow(TSharedPtr<FSessionLogMessage> Message,const TSharedRef<STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-0962.md#sym-961362)

Комментарий исходника

```
Callback for generating a row widget for the log list view.
```

<a id="sym-961392"></a>

## SSessionConsole::HandleLogListGetHighlightText

Source/Developer/SessionFrontend/Private/Widgets/Console/SSessionConsole.h, строка 135 · prototype

```
FText SSessionConsole::HandleLogListGetHighlightText() const
```

[Разбор связанной реализации](symbols-0962.md#sym-961363)

Комментарий исходника

```
Callback for getting the highlight string for log messages.
```

<a id="sym-961393"></a>

## SSessionConsole::HandleLogListSelectionChanged

Source/Developer/SessionFrontend/Private/Widgets/Console/SSessionConsole.h, строка 138 · prototype

```
void SSessionConsole::HandleLogListSelectionChanged(TSharedPtr<FSessionLogMessage> InItem,ESelectInfo::Type SelectInfo)
```

Комментарий исходника

```
Callback for selecting log messages.
```

<a id="sym-961394"></a>

## SSessionConsole::HandleMainContentIsEnabled

Source/Developer/SessionFrontend/Private/Widgets/Console/SSessionConsole.h, строка 141 · prototype

```
bool SSessionConsole::HandleMainContentIsEnabled() const
```

[Разбор связанной реализации](symbols-0962.md#sym-961364)

Комментарий исходника

```
Callback for getting the enabled state of the console box.
```

<a id="sym-961395"></a>

## SSessionConsole::HandleSelectSessionOverlayVisibility

Source/Developer/SessionFrontend/Private/Widgets/Console/SSessionConsole.h, строка 144 · prototype

```
EVisibility SSessionConsole::HandleSelectSessionOverlayVisibility() const
```

[Разбор связанной реализации](symbols-0962.md#sym-961367)

Комментарий исходника

```
Callback for determining the visibility of the 'Select a session' overlay.
```

<a id="sym-961396"></a>

## SSessionConsole::HandleSessionManagerInstanceSelectionChanged

Source/Developer/SessionFrontend/Private/Widgets/Console/SSessionConsole.h, строка 147 · prototype

```
void SSessionConsole::HandleSessionManagerInstanceSelectionChanged(const TSharedPtr<ISessionInstanceInfo> & Instance,bool Selected)
```

[Разбор связанной реализации](symbols-0962.md#sym-961368)

Комментарий исходника

```
Callback for changing the engine instance selection.
```

<a id="sym-961397"></a>

## SSessionConsole::HandleSessionManagerLogReceived

Source/Developer/SessionFrontend/Private/Widgets/Console/SSessionConsole.h, строка 150 · prototype

```
void SSessionConsole::HandleSessionManagerLogReceived(const TSharedRef<ISessionInfo> & Session,const TSharedRef<ISessionInstanceInfo> & Instance,const TSharedRef<FSessionLogMessage> & Message)
```

[Разбор связанной реализации](symbols-0962.md#sym-961369)

Комментарий исходника

```
Callback for received log entries.
```

<a id="sym-961398"></a>

## SSessionConsole::HandleSessionManagerSelectedSessionChanged

Source/Developer/SessionFrontend/Private/Widgets/Console/SSessionConsole.h, строка 153 · prototype

```
void SSessionConsole::HandleSessionManagerSelectedSessionChanged(const TSharedPtr<ISessionInfo> & SelectedSession)
```

[Разбор связанной реализации](symbols-0962.md#sym-961370)

Комментарий исходника

```
Callback for changing the selected session.
```

<a id="sym-961399"></a>

## SSessionConsoleCommandBar::Construct

Source/Developer/SessionFrontend/Private/Widgets/Console/SSessionConsoleCommandBar.cpp, строка 18 · function

```
BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION void SSessionConsoleCommandBar::Construct(const FArguments & InArgs)
```

AST · строки 18–71

```
20 Записывает в OnCommandSubmitted значение InArgs._OnCommandSubmitted
21 Записывает в OnPromoteToShortcutClicked значение InArgs._OnPromoteToShortcutClicked
23 Операция — ChildSlot [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .FillWidth(1.0f) [ // command input SAssignNew(InputTextBox, SSuggestionTextBox) .ClearKeyboardFocusOnCommit(false) .OnShowingHistory(this, &SSessionConsoleCommandBar::HandleInputTextShowingHistory) .OnShowingSuggestions(this, &SSessionConsoleCommandBar::HandleInputTextShowingSuggestions) .OnTextChanged(this, &SSessionConsoleCommandBar::HandleInputTextChanged) .OnTextCommitted(this, &SSessionConsoleCommandBar::HandleInputTextCommitted) ] + SHorizontalBox::Slot() .AutoWidth() .Padding(4.0f, 0.0f, 0.0f, 0.0f) [ // send button SAssignNew(SendButton, SButton) .ContentPadding(FMargin(6.0f, 2.0f)) .IsEnabled(false) .OnClicked(this, &SSessionConsoleCommandBar::HandleSendButtonClicked) .ToolTipText(LOCTEXT("SendButtonTooltip", "Send the command")) [ SNew(STextBlock) .Text(LOCTEXT("SendButtonLabel", "Send Command")) ] ] + SHorizontalBox::Slot() .AutoWidth() .Padding(4.0f, 0.0f, 0.0f, 0.0f) [ // send button SAssignNew(PromoteToShortcutButton, SButton) .ContentPadding(FMargin(6.0f, 2.0f)) .IsEnabled(false) .OnClicked(this, &SSessionConsoleCommandBar::HandlePromoteToShortcutButtonClicked) .ToolTipText(LOCTEXT("PromoteConsoleCommandButtonTooltip", "Promote Command to Shortcut")) [ SNew(STextBlock) .Text(LOCTEXT("PromoteConsoleCommandButtonLabel", "Promote to Shortcut")) ] ] ]
```

<a id="sym-961400"></a>

## SSessionConsoleCommandBar::SetNumSelectedInstances

Source/Developer/SessionFrontend/Private/Widgets/Console/SSessionConsoleCommandBar.cpp, строка 75 · function

```
END_SLATE_FUNCTION_BUILD_OPTIMIZATION void SSessionConsoleCommandBar::SetNumSelectedInstances(int Count)
```

AST · строки 75–85

```
77 Объявляет — FString CommandString = InputTextBox->GetText().ToString();
78 Вызывает CommandString.TrimStartInline()
80 Объявляет — bool bEnableButtons = (Count > 0) && !CommandString.IsEmpty();
82 Вызывает InputTextBox->SetEnabled(Count > 0)
83 Вызывает SendButton->SetEnabled(bEnableButtons)
84 Вызывает PromoteToShortcutButton->SetEnabled(bEnableButtons)
```

<a id="sym-961401"></a>

## SSessionConsoleCommandBar::SubmitCommand

Source/Developer/SessionFrontend/Private/Widgets/Console/SSessionConsoleCommandBar.cpp, строка 91 · function

```
void SSessionConsoleCommandBar::SubmitCommand(const FString & Command)
```

AST · строки 91–99

```
93 Вызывает OnCommandSubmitted.ExecuteIfBound(Command)
95 Вызывает CommandHistory.Remove(Command)
96 Вызывает CommandHistory.Add(Command)
98 Вызывает InputTextBox->SetText(FText::GetEmpty())
```

<a id="sym-961402"></a>

## SSessionConsoleCommandBar::HandleInputTextChanged

Source/Developer/SessionFrontend/Private/Widgets/Console/SSessionConsoleCommandBar.cpp, строка 105 · function

```
void SSessionConsoleCommandBar::HandleInputTextChanged(const FText & InText)
```

AST · строки 105–112

```
107 Объявляет — FString CommandString = InputTextBox->GetText().ToString();
108 Вызывает CommandString.TrimStartInline()
110 Вызывает SendButton->SetEnabled(!CommandString.IsEmpty())
111 Вызывает PromoteToShortcutButton->SetEnabled(!CommandString.IsEmpty())
```

<a id="sym-961403"></a>

## SSessionConsoleCommandBar::HandleInputTextCommitted

Source/Developer/SessionFrontend/Private/Widgets/Console/SSessionConsoleCommandBar.cpp, строка 115 · function

```
void SSessionConsoleCommandBar::HandleInputTextCommitted(const FText & InText,ETextCommit::Type CommitInfo)
```

AST · строки 115–121

```
117 Если (CommitInfo == ETextCommit::OnEnter)
119   Вызывает SubmitCommand(InText.ToString())
```

<a id="sym-961404"></a>

## SSessionConsoleCommandBar::HandleInputTextShowingHistory

Source/Developer/SessionFrontend/Private/Widgets/Console/SSessionConsoleCommandBar.cpp, строка 124 · function

```
void SSessionConsoleCommandBar::HandleInputTextShowingHistory(TArray<FString> & OutHistory)
```

Выполняет присваивание OutHistory из CommandHistory. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 124–127

```
126 Записывает в OutHistory значение CommandHistory
```

<a id="sym-961405"></a>

## SSessionConsoleCommandBar::HandleInputTextShowingSuggestions

Source/Developer/SessionFrontend/Private/Widgets/Console/SSessionConsoleCommandBar.cpp, строка 130 · function

```
void SSessionConsoleCommandBar::HandleInputTextShowingSuggestions(const FString & Text,TArray<FString> & OutSuggestions)
```

AST · строки 130–133

```
131 Пустое тело функции.
```

<a id="sym-961406"></a>

## SSessionConsoleCommandBar::HandlePromoteToShortcutButtonClicked

Source/Developer/SessionFrontend/Private/Widgets/Console/SSessionConsoleCommandBar.cpp, строка 136 · function

```
FReply SSessionConsoleCommandBar::HandlePromoteToShortcutButtonClicked()
```

AST · строки 136–146

```
138 Если (OnPromoteToShortcutClicked.IsBound())
140   Объявляет — FString CommandString = InputTextBox->GetText().ToString();
141   Вызывает CommandString.TrimStartInline()
142   Вызывает OnPromoteToShortcutClicked.Execute(CommandString)
145 Возвращает FReply::Handled()
```

<a id="sym-961407"></a>

## SSessionConsoleCommandBar::HandleSendButtonClicked

Source/Developer/SessionFrontend/Private/Widgets/Console/SSessionConsoleCommandBar.cpp, строка 149 · function

```
FReply SSessionConsoleCommandBar::HandleSendButtonClicked()
```

AST · строки 149–154

```
151 Вызывает SubmitCommand(InputTextBox->GetText().ToString())
153 Возвращает FReply::Handled()
```

<a id="sym-961408"></a>

## SSessionConsoleCommandBar::SLATE_BEGIN_ARGS

Source/Developer/SessionFrontend/Private/Widgets/Console/SSessionConsoleCommandBar.h, строка 25 · function

```
SSessionConsoleCommandBar::SLATE_BEGIN_ARGS(SSessionConsoleCommandBar)
```

AST · строки 25–25

```
25 Пустое тело функции.
```

<a id="sym-961409"></a>

## SSessionConsoleCommandBar::Construct

Source/Developer/SessionFrontend/Private/Widgets/Console/SSessionConsoleCommandBar.h, строка 42 · prototype

```
void SSessionConsoleCommandBar::Construct(const FArguments & InArgs)
```

Комментарий исходника

```
Construct this widget

@param InArgs The declaration data for this widget.
```

<a id="sym-961410"></a>

## SSessionConsoleCommandBar::SetNumSelectedInstances

Source/Developer/SessionFrontend/Private/Widgets/Console/SSessionConsoleCommandBar.h, строка 49 · prototype

```
void SSessionConsoleCommandBar::SetNumSelectedInstances(int Count)
```

Комментарий исходника

```
Sets the number of selected engine instances.

@param Count Number of selected instances.
```

<a id="sym-961411"></a>

## SSessionConsoleCommandBar::SubmitCommand

Source/Developer/SessionFrontend/Private/Widgets/Console/SSessionConsoleCommandBar.h, строка 58 · prototype

```
void SSessionConsoleCommandBar::SubmitCommand(const FString & Command)
```

[Разбор связанной реализации](symbols-0962.md#sym-961401)

Комментарий исходника

```
Submits the entered command.

@param Command the command to submit.
```

<a id="sym-961412"></a>

## SSessionConsoleCommandBar::HandleInputTextChanged

Source/Developer/SessionFrontend/Private/Widgets/Console/SSessionConsoleCommandBar.h, строка 63 · prototype

```
void SSessionConsoleCommandBar::HandleInputTextChanged(const FText & InText)
```

[Разбор связанной реализации](symbols-0962.md#sym-961402)

Комментарий исходника

```
Handles changing the input text box's content.
```

<a id="sym-961413"></a>

## SSessionConsoleCommandBar::HandleInputTextCommitted

Source/Developer/SessionFrontend/Private/Widgets/Console/SSessionConsoleCommandBar.h, строка 66 · prototype

```
void SSessionConsoleCommandBar::HandleInputTextCommitted(const FText & InText,ETextCommit::Type CommitInfo)
```

[Разбор связанной реализации](symbols-0962.md#sym-961403)

Комментарий исходника

```
Handles committing the input text box's content.
```

<a id="sym-961414"></a>

## SSessionConsoleCommandBar::HandleInputTextShowingHistory

Source/Developer/SessionFrontend/Private/Widgets/Console/SSessionConsoleCommandBar.h, строка 69 · prototype

```
void SSessionConsoleCommandBar::HandleInputTextShowingHistory(TArray<FString> & OutHistory)
```

[Разбор связанной реализации](symbols-0962.md#sym-961404)

Комментарий исходника

```
Handles showing a history in the input text box.
```

<a id="sym-961415"></a>

## SSessionConsoleCommandBar::HandleInputTextShowingSuggestions

Source/Developer/SessionFrontend/Private/Widgets/Console/SSessionConsoleCommandBar.h, строка 72 · prototype

```
void SSessionConsoleCommandBar::HandleInputTextShowingSuggestions(const FString & Text,TArray<FString> & OutSuggestions)
```

[Разбор связанной реализации](symbols-0962.md#sym-961405)

Комментарий исходника

```
Handles showing suggestions in the input text box.
```

<a id="sym-961416"></a>

## SSessionConsoleCommandBar::HandlePromoteToShortcutButtonClicked

Source/Developer/SessionFrontend/Private/Widgets/Console/SSessionConsoleCommandBar.h, строка 75 · prototype

```
FReply SSessionConsoleCommandBar::HandlePromoteToShortcutButtonClicked()
```

[Разбор связанной реализации](symbols-0962.md#sym-961406)

Комментарий исходника

```
Handles clicking the promote to shortcut button.
```

<a id="sym-961417"></a>

## SSessionConsoleCommandBar::HandleSendButtonClicked

Source/Developer/SessionFrontend/Private/Widgets/Console/SSessionConsoleCommandBar.h, строка 78 · prototype

```
FReply SSessionConsoleCommandBar::HandleSendButtonClicked()
```

[Разбор связанной реализации](symbols-0962.md#sym-961407)

Комментарий исходника

```
Handles clicking the send button.
```

<a id="sym-961418"></a>

## SSessionConsoleFilterBar::Construct

Source/Developer/SessionFrontend/Private/Widgets/Console/SSessionConsoleFilterBar.cpp, строка 20 · function

```
BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION void SSessionConsoleFilterBar::Construct(const FArguments & InArgs)
```

AST · строки 20–104

```
22 Записывает в OnFilterChanged значение InArgs._OnFilterChanged
25 Вызывает AddVerbosityFilter(ELogVerbosity::Fatal, LOCTEXT("FatalVerbosityFilterTooltip", "Fatal errors").ToString(), "Icons.Error")
26 Вызывает AddVerbosityFilter(ELogVerbosity::Error, LOCTEXT("ErrorVerbosityFilterTooltip", "Errors").ToString(), "Icons.Error")
27 Вызывает AddVerbosityFilter(ELogVerbosity::Warning, LOCTEXT("WarningVerbosityFilterTooltip", "Warnings").ToString(), "Icons.Warning")
28 Вызывает AddVerbosityFilter(ELogVerbosity::Log, LOCTEXT("LogVerbosityFilterTooltip", "Log Messages").ToString(), "Icons.Info")
29 Вызывает AddVerbosityFilter(ELogVerbosity::Display, LOCTEXT("DisplayVerbosityFilterTooltip", "Display Messages").ToString(), "Icons.Info")
30 Вызывает AddVerbosityFilter(ELogVerbosity::Verbose, LOCTEXT("VerboseVerbosityFilterTooltip", "Verbose Messages").ToString(), "Icons.Info")
31 Вызывает AddVerbosityFilter(ELogVerbosity::VeryVerbose, LOCTEXT("VeryVerboseVerbosityFilterTooltip", "Very Verbose Messages").ToString(), "Icons.Info")
33 Операция — ChildSlot [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .FillWidth(1.0f) .VAlign(VAlign_Center) [ // search box SAssignNew(FilterStringTextBox, SSearchBox) .HintText(LOCTEXT("SearchBoxHint", "Search log messages")) .OnTextChanged(this, &SSessionConsoleFilterBar::HandleFilterStringTextChanged) ] + SHorizontalBox::Slot() .AutoWidth() .Padding(4.0f, 0.0f, 0.0f, 0.0f) [ // highlight only check box SAssignNew(HighlightOnlyCheckBox, SCheckBox) .Padding(FMargin(6.0, 2.0)) .OnCheckStateChanged(this, &SSessionConsoleFilterBar::HandleHighlightOnlyCheckBoxCheckStateChanged) .ToolTipText(LOCTEXT("HighlightOnlyCheckBoxTooltip", "Only highlight the search text instead of filtering the list of log messages")) [ SNew(STextBlock) .Text(LOCTEXT("HighlightOnlyCheckBoxLabel", "Highlight Only")) ] ] + SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Right) .Padding(16.0f, 0.0f, 0.0f, 0.0f) [ // category filter SNew(SComboButton) .ButtonContent() [ SNew(STextBlock) .Text(LOCTEXT("CategoryComboButtonText", "Categories")) ] .ContentPadding(FMargin(6.0f, 2.0f)) .MenuContent() [ SAssignNew(CategoriesListView, SListView<FSessionConsoleCategoryFilterPtr>) .ListItemsSource(&CategoriesList) .OnGenerateRow(this, &SSessionConsoleFilterBar::HandleCategoryFilterGenerateRow) ] ] + SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Right) .Padding(4.0f, 0.0f, 0.0f, 0.0f) [ // verbosity filter SNew(SComboButton) .ButtonContent() [ SNew(STextBlock) .Text(LOCTEXT("VerbosityComboButtonText", "Verbosities")) ] .ContentPadding(FMargin(6.0f, 2.0f)) .MenuContent() [ SAssignNew(VerbositiesListView, SListView<FSessionConsoleVerbosityFilterPtr>) .ListItemsSource(&VerbositiesList) .OnGenerateRow(this, &SSessionConsoleFilterBar::HandleVerbosityFilterGenerateRow) ] ] ]
```

<a id="sym-961419"></a>

## SSessionConsoleFilterBar::FilterLogMessage

Source/Developer/SessionFrontend/Private/Widgets/Console/SSessionConsoleFilterBar.cpp, строка 108 · function

```
END_SLATE_FUNCTION_BUILD_OPTIMIZATION bool SSessionConsoleFilterBar::FilterLogMessage(const TSharedRef<FSessionLogMessage> & LogMessage)
```

AST · строки 108–136

```
111 Объявляет — int32& CategoryCounter = CategoryCounters.FindOrAdd(LogMessage->Category);
113 Если (CategoryCounter == 0)
115   Вызывает AddCategoryFilter(LogMessage->Category)
118 Операция — ++CategoryCounter
121 Операция — ++VerbosityCounters.FindOrAdd(LogMessage->Verbosity)
124 Если (DisabledCategories.Contains(LogMessage->Category) || DisabledVerbosities.Contains(LogMessage->Verbosity))
127   Возвращает false
130 Если (HighlightOnlyCheckBox->IsChecked() || FilterStringTextBox->GetText().IsEmpty())
132   Возвращает true
135 Возвращает (LogMessage->Text.Contains(FilterStringTextBox->GetText().ToString()))
```

<a id="sym-961420"></a>

## SSessionConsoleFilterBar::ResetFilter

Source/Developer/SessionFrontend/Private/Widgets/Console/SSessionConsoleFilterBar.cpp, строка 139 · function

```
void SSessionConsoleFilterBar::ResetFilter()
```

AST · строки 139–146

```
141 Вызывает CategoriesList.Reset()
142 Вызывает CategoryCounters.Reset()
143 Вызывает VerbosityCounters.Reset()
145 Вызывает CategoriesListView->RequestListRefresh()
```

<a id="sym-961421"></a>

## SSessionConsoleFilterBar::AddCategoryFilter

Source/Developer/SessionFrontend/Private/Widgets/Console/SSessionConsoleFilterBar.cpp, строка 152 · function

```
void SSessionConsoleFilterBar::AddCategoryFilter(const FName & Category)
```

AST · строки 152–162

```
154 Вызывает CategoriesList.Add(MakeShareable( new FSessionConsoleCategoryFilter(Category, !DisabledCategories.Contains(Category), FOnSessionConsoleCategoryFilterStateChanged::CreateSP(this, &SSessionConsoleFilterBar::HandleCategoryFilterStateChanged) ) ))
161 Вызывает CategoriesListView->RequestListRefresh()
```

<a id="sym-961422"></a>

## SSessionConsoleFilterBar::AddVerbosityFilter

Source/Developer/SessionFrontend/Private/Widgets/Console/SSessionConsoleFilterBar.cpp, строка 165 · function

```
void SSessionConsoleFilterBar::AddVerbosityFilter(ELogVerbosity::Type Verbosity,const FString & Name,const FName & Icon)
```

AST · строки 165–172

```
167 Вызывает VerbositiesList.Add(MakeShareable( new FSessionConsoleVerbosityFilter(Verbosity, FAppStyle::GetBrush(Icon), true, Name, FOnSessionConsoleVerbosityFilterStateChanged::CreateSP(this, &SSessionConsoleFilterBar::HandleVerbosityFilterStateChanged)) ) )
```

<a id="sym-961423"></a>

## SSessionConsoleFilterBar::HandleCategoryFilterGenerateRow

Source/Developer/SessionFrontend/Private/Widgets/Console/SSessionConsoleFilterBar.cpp, строка 178 · function

```
TSharedRef<ITableRow> SSessionConsoleFilterBar::HandleCategoryFilterGenerateRow(FSessionConsoleCategoryFilterPtr Filter,const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 178–191

```
180 Возвращает SNew(STableRow<FSessionConsoleCategoryFilterPtr>, OwnerTable) [ SNew(SCheckBox) .IsChecked(Filter.Get(), &FSessionConsoleCategoryFilter::GetCheckStateFromIsEnabled) .Padding(FMargin(6.0, 2.0)) .OnCheckStateChanged(Filter.Get(), &FSessionConsoleCategoryFilter::EnableFromCheckState) [ SNew(STextBlock) .Text(this, &SSessionConsoleFilterBar::HandleCategoryFilterGetRowText, Filter) ] ]
```

<a id="sym-961424"></a>

## SSessionConsoleFilterBar::HandleCategoryFilterGetRowText

Source/Developer/SessionFrontend/Private/Widgets/Console/SSessionConsoleFilterBar.cpp, строка 194 · function

```
FText SSessionConsoleFilterBar::HandleCategoryFilterGetRowText(FSessionConsoleCategoryFilterPtr Filter) const
```

AST · строки 194–197

```
196 Возвращает FText::Format(LOCTEXT("CategoryFilterRowFmt", "{0} ({1})"), FText::FromName(Filter->GetCategory()), FText::AsNumber(CategoryCounters.FindRef(Filter->GetCategory())))
```

<a id="sym-961425"></a>

## SSessionConsoleFilterBar::HandleCategoryFilterStateChanged

Source/Developer/SessionFrontend/Private/Widgets/Console/SSessionConsoleFilterBar.cpp, строка 200 · function

```
void SSessionConsoleFilterBar::HandleCategoryFilterStateChanged(const FName & Category,bool Enabled)
```

AST · строки 200–212

```
202 Если (Enabled)
204   Вызывает DisabledCategories.Remove(Category)
206 Иначе
208   Вызывает DisabledCategories.AddUnique(Category)
211 Вызывает OnFilterChanged.ExecuteIfBound()
```

<a id="sym-961426"></a>

## SSessionConsoleFilterBar::HandleFilterStringTextChanged

Source/Developer/SessionFrontend/Private/Widgets/Console/SSessionConsoleFilterBar.cpp, строка 215 · function

```
void SSessionConsoleFilterBar::HandleFilterStringTextChanged(const FText & NewText)
```

Передаёт управление OnFilterChanged.ExecuteIfBound без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 215–218

```
217 Вызывает OnFilterChanged.ExecuteIfBound()
```

<a id="sym-961427"></a>

## SSessionConsoleFilterBar::HandleHighlightOnlyCheckBoxCheckStateChanged

Source/Developer/SessionFrontend/Private/Widgets/Console/SSessionConsoleFilterBar.cpp, строка 221 · function

```
void SSessionConsoleFilterBar::HandleHighlightOnlyCheckBoxCheckStateChanged(ECheckBoxState CheckedState)
```

Передаёт управление OnFilterChanged.ExecuteIfBound без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 221–224

```
223 Вызывает OnFilterChanged.ExecuteIfBound()
```

<a id="sym-961428"></a>

## SSessionConsoleFilterBar::HandleVerbosityFilterGetRowText

Source/Developer/SessionFrontend/Private/Widgets/Console/SSessionConsoleFilterBar.cpp, строка 227 · function

```
FText SSessionConsoleFilterBar::HandleVerbosityFilterGetRowText(FSessionConsoleVerbosityFilterPtr Filter) const
```

AST · строки 227–230

```
229 Возвращает FText::Format(LOCTEXT("VerbosityFilterRowFmt", "{0} ({1})"), FText::FromString(Filter->GetName()), FText::AsNumber(VerbosityCounters.FindRef(Filter->GetVerbosity())))
```

<a id="sym-961429"></a>

## SSessionConsoleFilterBar::HandleVerbosityFilterGenerateRow

Source/Developer/SessionFrontend/Private/Widgets/Console/SSessionConsoleFilterBar.cpp, строка 233 · function

```
BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION TSharedRef<ITableRow> SSessionConsoleFilterBar::HandleVerbosityFilterGenerateRow(FSessionConsoleVerbosityFilterPtr Filter,const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 233–264

```
235 Возвращает SNew(STableRow<FSessionConsoleVerbosityFilterPtr>, OwnerTable) [ SNew(SCheckBox) .IsChecked(Filter.Get(), &FSessionConsoleVerbosityFilter::GetCheckStateFromIsEnabled) .Padding(FMargin(2.0f, 0.0f)) .OnCheckStateChanged(Filter.Get(), &FSessionConsoleVerbosityFilter::EnableFromCheckState) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .Padding(2.0f, 0.0f) .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ SNew(SImage) .Image(Filter->GetIcon()) ] + SHorizontalBox::Slot() .AutoWidth() .Padding(2.0f, 0.0f) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(this, &SSessionConsoleFilterBar::HandleVerbosityFilterGetRowText, Filter) ] ] ]
```

<a id="sym-961430"></a>

## SSessionConsoleFilterBar::HandleVerbosityFilterStateChanged

Source/Developer/SessionFrontend/Private/Widgets/Console/SSessionConsoleFilterBar.cpp, строка 267 · function

```
END_SLATE_FUNCTION_BUILD_OPTIMIZATION void SSessionConsoleFilterBar::HandleVerbosityFilterStateChanged(ELogVerbosity::Type Verbosity,bool Enabled)
```

AST · строки 267–279

```
269 Если (Enabled)
271   Вызывает DisabledVerbosities.Remove(Verbosity)
273 Иначе
275   Вызывает DisabledVerbosities.AddUnique(Verbosity)
278 Вызывает OnFilterChanged.ExecuteIfBound()
```

<a id="sym-961431"></a>

## SSessionConsoleFilterBar::GetFilterText

Source/Developer/SessionFrontend/Private/Widgets/Console/SSessionConsoleFilterBar.cpp, строка 281 · function

```
FText SSessionConsoleFilterBar::GetFilterText() const
```

Возвращает результат FilterStringTextBox->GetText без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 281–284

```
283 Возвращает FilterStringTextBox->GetText()
```

<a id="sym-961432"></a>

## SSessionConsoleFilterBar::SLATE_BEGIN_ARGS

Source/Developer/SessionFrontend/Private/Widgets/Console/SSessionConsoleFilterBar.h, строка 25 · function

```
SSessionConsoleFilterBar::SLATE_BEGIN_ARGS(SSessionConsoleFilterBar)
```

AST · строки 25–25

```
25 Пустое тело функции.
```

<a id="sym-961433"></a>

## SSessionConsoleFilterBar::Construct

Source/Developer/SessionFrontend/Private/Widgets/Console/SSessionConsoleFilterBar.h, строка 39 · prototype

```
void SSessionConsoleFilterBar::Construct(const FArguments & InArgs)
```

Комментарий исходника

```
Construct this widget

@param InArgs The declaration data for this widget.
```

<a id="sym-961434"></a>

## SSessionConsoleFilterBar::FilterLogMessage

Source/Developer/SessionFrontend/Private/Widgets/Console/SSessionConsoleFilterBar.h, строка 47 · prototype

```
bool SSessionConsoleFilterBar::FilterLogMessage(const TSharedRef<FSessionLogMessage> & LogMessage)
```

Комментарий исходника

```
Filters the specified log message based on the current filter settings.

@param LogMessage The log message to filter.
@return true if the log message passed the filter, false otherwise.
```

<a id="sym-961435"></a>

## SSessionConsoleFilterBar::GetFilterText

Source/Developer/SessionFrontend/Private/Widgets/Console/SSessionConsoleFilterBar.h, строка 54 · prototype

```
FText SSessionConsoleFilterBar::GetFilterText() const
```

[Разбор связанной реализации](symbols-0962.md#sym-961431)

Комментарий исходника

```
Gets the current filter string.

@return Filter string.
```

<a id="sym-961436"></a>

## SSessionConsoleFilterBar::ResetFilter

Source/Developer/SessionFrontend/Private/Widgets/Console/SSessionConsoleFilterBar.h, строка 57 · prototype

```
void SSessionConsoleFilterBar::ResetFilter()
```

[Разбор связанной реализации](symbols-0962.md#sym-961420)

Комментарий исходника

```
Resets the categories and filter counters.
```

<a id="sym-961437"></a>

## SSessionConsoleFilterBar::AddCategoryFilter

Source/Developer/SessionFrontend/Private/Widgets/Console/SSessionConsoleFilterBar.h, строка 67 · prototype

```
void SSessionConsoleFilterBar::AddCategoryFilter(const FName & Category)
```

[Разбор связанной реализации](symbols-0962.md#sym-961421)

Комментарий исходника

```
Adds a category filter.

@param Category The filter's category.
@see AddVerbosityFilter
```

<a id="sym-961438"></a>

## SSessionConsoleFilterBar::AddVerbosityFilter

Source/Developer/SessionFrontend/Private/Widgets/Console/SSessionConsoleFilterBar.h, строка 77 · prototype

```
void SSessionConsoleFilterBar::AddVerbosityFilter(ELogVerbosity::Type Verbosity,const FString & Name,const FName & Icon)
```

[Разбор связанной реализации](symbols-0962.md#sym-961422)

Комментарий исходника

```
Adds a verbosity filter.

@param Verbosity The filters verbosity level.
@param Name The name of the filter.
@param Icon The name of the filter's icon.
@see AddVerbosityFilter
```

<a id="sym-961439"></a>

## SSessionConsoleFilterBar::HandleCategoryFilterGenerateRow

Source/Developer/SessionFrontend/Private/Widgets/Console/SSessionConsoleFilterBar.h, строка 82 · prototype

```
TSharedRef<ITableRow> SSessionConsoleFilterBar::HandleCategoryFilterGenerateRow(FSessionConsoleCategoryFilterPtr Filter,const TSharedRef<STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-0962.md#sym-961423)

Комментарий исходника

```
Callback for generating a row widget for the category filter list.
```

<a id="sym-961440"></a>

## SSessionConsoleFilterBar::HandleCategoryFilterGetRowText

Source/Developer/SessionFrontend/Private/Widgets/Console/SSessionConsoleFilterBar.h, строка 85 · prototype

```
FText SSessionConsoleFilterBar::HandleCategoryFilterGetRowText(FSessionConsoleCategoryFilterPtr Filter) const
```

[Разбор связанной реализации](symbols-0962.md#sym-961424)

Комментарий исходника

```
Callback for getting the text for a row in the category filter drop-down.
```

<a id="sym-961441"></a>

## SSessionConsoleFilterBar::HandleCategoryFilterStateChanged

Source/Developer/SessionFrontend/Private/Widgets/Console/SSessionConsoleFilterBar.h, строка 88 · prototype

```
void SSessionConsoleFilterBar::HandleCategoryFilterStateChanged(const FName & ChangedCategory,bool Enabled)
```

[Разбор связанной реализации](symbols-0962.md#sym-961425)

Комментарий исходника

```
Callback for changing the enabled state of a category filter.
```

<a id="sym-961442"></a>

## SSessionConsoleFilterBar::HandleFilterStringTextChanged

Source/Developer/SessionFrontend/Private/Widgets/Console/SSessionConsoleFilterBar.h, строка 91 · prototype

```
void SSessionConsoleFilterBar::HandleFilterStringTextChanged(const FText & NewText)
```

[Разбор связанной реализации](symbols-0962.md#sym-961426)

Комментарий исходника

```
Callback for changing the filter string text box text.
```

<a id="sym-961443"></a>

## SSessionConsoleFilterBar::HandleHighlightOnlyCheckBoxCheckStateChanged

Source/Developer/SessionFrontend/Private/Widgets/Console/SSessionConsoleFilterBar.h, строка 94 · prototype

```
void SSessionConsoleFilterBar::HandleHighlightOnlyCheckBoxCheckStateChanged(ECheckBoxState CheckedState)
```

[Разбор связанной реализации](symbols-0962.md#sym-961427)

Комментарий исходника

```
Callback for changing the checked state of the 'Filter' check box.
```

<a id="sym-961444"></a>

## SSessionConsoleFilterBar::HandleVerbosityFilterGenerateRow

Source/Developer/SessionFrontend/Private/Widgets/Console/SSessionConsoleFilterBar.h, строка 97 · prototype

```
TSharedRef<ITableRow> SSessionConsoleFilterBar::HandleVerbosityFilterGenerateRow(FSessionConsoleVerbosityFilterPtr Filter,const TSharedRef<STableViewBase> & OwnerTable)
```

Комментарий исходника

```
Callback for generating a row widget for the verbosity filter list.
```

<a id="sym-961445"></a>

## SSessionConsoleFilterBar::HandleVerbosityFilterGetRowText

Source/Developer/SessionFrontend/Private/Widgets/Console/SSessionConsoleFilterBar.h, строка 100 · prototype

```
FText SSessionConsoleFilterBar::HandleVerbosityFilterGetRowText(FSessionConsoleVerbosityFilterPtr Filter) const
```

[Разбор связанной реализации](symbols-0962.md#sym-961428)

Комментарий исходника

```
Callback for getting the text for a row in the verbosity filter drop-down.
```

<a id="sym-961446"></a>

## SSessionConsoleFilterBar::HandleVerbosityFilterStateChanged

Source/Developer/SessionFrontend/Private/Widgets/Console/SSessionConsoleFilterBar.h, строка 103 · prototype

```
void SSessionConsoleFilterBar::HandleVerbosityFilterStateChanged(ELogVerbosity::Type Verbosity,bool Enabled)
```

Комментарий исходника

```
Callback for changing the check state of a filter button.
```

<a id="sym-961447"></a>

## SSessionConsoleLogTableRow::SLATE_BEGIN_ARGS

Source/Developer/SessionFrontend/Private/Widgets/Console/SSessionConsoleLogTableRow.h, строка 33 · function

```
SSessionConsoleLogTableRow::SLATE_BEGIN_ARGS(SSessionConsoleLogTableRow)
```

AST · строки 33–33

```
33 Пустое тело функции.
```

<a id="sym-961448"></a>

## SSessionConsoleLogTableRow::Construct

Source/Developer/SessionFrontend/Private/Widgets/Console/SSessionConsoleLogTableRow.h, строка 45 · function

```
void SSessionConsoleLogTableRow::Construct(const FArguments & InArgs,const TSharedRef<STableViewBase> & InOwnerTableView)
```

AST · строки 45–51

```
47 Записывает в HighlightText значение InArgs._HighlightText
48 Записывает в LogMessage значение InArgs._LogMessage
50 Вызывает SMultiColumnTableRow<TSharedPtr<FSessionLogMessage>>::Construct(FSuperRowType::FArguments(), InOwnerTableView)
```

<a id="sym-961449"></a>

## SSessionConsoleLogTableRow::GenerateWidgetForColumn

Source/Developer/SessionFrontend/Private/Widgets/Console/SSessionConsoleLogTableRow.h, строка 58 · function

```
BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION TSharedRef<SWidget> SSessionConsoleLogTableRow::GenerateWidgetForColumn(const FName & ColumnName)
```

AST · строки 58–135

```
60 Если (ColumnName == "Instance")
62   Возвращает SNew(SBox) .Padding(FMargin(4.0f, 1.0f, 4.0f, 0.0f)) .HAlign(HAlign_Left) [ SNew(SBorder) .BorderBackgroundColor(this, &SSessionConsoleLogTableRow::HandleGetBorderColor) .BorderImage(FAppStyle::GetBrush("ErrorReporting.Box")) .ColorAndOpacity(FLinearColor(0.25f, 0.25f, 0.25f)) .Padding(FMargin(6.0f, 3.0f)) .Content() [ SNew(STextBlock) .Font(FAppStyle::GetFontStyle("BoldFont")) .Text(FText::FromString(LogMessage->InstanceName)) ] ]
79 Иначе
79   Если (ColumnName == "Message")
81     Возвращает SNew(SBox) .Padding(FMargin(4.0f, 0.0f)) .VAlign(VAlign_Center) [ SNew(STextBlock) .ColorAndOpacity(HandleGetTextColor()) .HighlightText(HighlightText) .Text(FText::FromString(LogMessage->Text.Replace(TEXT("\n"), TEXT(" | ")).Replace(TEXT("\r"), TEXT("")))) ]
91   Иначе
91     Если (ColumnName == "TimeSeconds")
93       Объявляет — static const FNumberFormattingOptions FormatOptions = FNumberFormattingOptions() .SetMinimumFractionalDigits(3) .SetMaximumFractionalDigits(3);
97       Возвращает SNew(SBox) .HAlign(HAlign_Right) .VAlign(VAlign_Center) .Padding(FMargin(0.0f, 0.0f, 8.0f, 0.0f)) [ SNew(STextBlock) .ColorAndOpacity(HandleGetTextColor()) .Text(FText::AsNumber(LogMessage->TimeSeconds, &FormatOptions)) ]
107     Иначе
107       Если (ColumnName == "Verbosity")
109         Объявляет — const FSlateBrush* Icon;
111         Если ((LogMessage->Verbosity == ELogVerbosity::Error) || (LogMessage->Verbosity == ELogVerbosity::Fatal))
114           Записывает в Icon значение FAppStyle::GetBrush("Icons.Error")
116         Иначе
116           Если (LogMessage->Verbosity == ELogVerbosity::Warning)
118             Записывает в Icon значение FAppStyle::GetBrush("Icons.Warning")
120           Иначе
122             Записывает в Icon значение FAppStyle::GetBrush("Icons.Info")
125         Возвращает SNew(SBox) .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ SNew(SImage) .Image(Icon) ]
134 Возвращает SNullWidget::NullWidget
```

<a id="sym-961450"></a>

## SSessionConsoleLogTableRow::HandleGetBorderColor

Source/Developer/SessionFrontend/Private/Widgets/Console/SSessionConsoleLogTableRow.h, строка 141 · function

```
FSlateColor SSessionConsoleLogTableRow::HandleGetBorderColor() const
```

AST · строки 141–144

```
143 Возвращает FLinearColor((GetTypeHash(LogMessage->InstanceId) & 0xff) * 360.0f / 256.0f, 0.8f, 0.3f, 1.0f).HSVToLinearRGB()
```

<a id="sym-961451"></a>

## SSessionConsoleLogTableRow::HandleGetTextColor

Source/Developer/SessionFrontend/Private/Widgets/Console/SSessionConsoleLogTableRow.h, строка 147 · function

```
FSlateColor SSessionConsoleLogTableRow::HandleGetTextColor() const
```

AST · строки 147–162

```
149 Если ((LogMessage->Verbosity == ELogVerbosity::Error) || (LogMessage->Verbosity == ELogVerbosity::Fatal))
152   Возвращает FLinearColor::Red
154 Иначе
154   Если (LogMessage->Verbosity == ELogVerbosity::Warning)
156     Возвращает FLinearColor::Yellow
158   Иначе
160     Возвращает FSlateColor::UseForeground()
```

<a id="sym-961452"></a>

## SSessionConsoleShortcutWindow::AddShortcut

Source/Developer/SessionFrontend/Private/Widgets/Console/SSessionConsoleShortcutWindow.cpp, строка 28 · function

```
void SSessionConsoleShortcutWindow::AddShortcut(const FString & InName,const FString & InCommandString)
```

AST · строки 28–32

```
30 Вызывает AddShortcutInternal(InName, InCommandString)
31 Вызывает SaveShortcuts()
```

<a id="sym-961453"></a>

## SSessionConsoleShortcutWindow::Construct

Source/Developer/SessionFrontend/Private/Widgets/Console/SSessionConsoleShortcutWindow.cpp, строка 36 · function

```
BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION void SSessionConsoleShortcutWindow::Construct(const FArguments & InArgs)
```

AST · строки 36–64

```
38 Записывает в OnCommandSubmitted значение InArgs._OnCommandSubmitted
40 Операция — ChildSlot [ SNew(SVerticalBox) + SVerticalBox::Slot() .FillHeight(1.0f) .Padding(6.0f, 0.0f, 0.0f, 0.0f) [ SAssignNew(ShortcutListView, SListView<TSharedPtr<FConsoleShortcutData>>) .ListItemsSource(&Shortcuts) .SelectionMode(ESelectionMode::None) .OnGenerateRow(this, &SSessionConsoleShortcutWindow::HandleShortcutListViewGenerateRow) .HeaderRow ( SNew(SHeaderRow) + SHeaderRow::Column("Command") .DefaultLabel(LOCTEXT("ShortcutHeaderText", "Shortcuts")) ) ] ]
62 Вызывает LoadShortcuts()
63 Вызывает RebuildUI()
```

<a id="sym-961454"></a>

## SSessionConsoleShortcutWindow::AddShortcutInternal

Source/Developer/SessionFrontend/Private/Widgets/Console/SSessionConsoleShortcutWindow.cpp, строка 71 · function

```
END_SLATE_FUNCTION_BUILD_OPTIMIZATION void SSessionConsoleShortcutWindow::AddShortcutInternal(const FString & InName,const FString & InCommandString)
```

AST · строки 71–79

```
73 Объявляет — TSharedPtr<FConsoleShortcutData> NewCommand = MakeShareable(new FConsoleShortcutData());
74 Записывает в NewCommand->Name значение InName
75 Записывает в NewCommand->Command значение InCommandString
77 Вызывает Shortcuts.Add(NewCommand)
78 Вызывает RebuildUI()
```

<a id="sym-961455"></a>

## SSessionConsoleShortcutWindow::HandleEditCommandActionExecute

Source/Developer/SessionFrontend/Private/Widgets/Console/SSessionConsoleShortcutWindow.cpp, строка 82 · function

```
void SSessionConsoleShortcutWindow::HandleEditCommandActionExecute(TSharedPtr<FConsoleShortcutData> InShortcut,bool bInEditCommand,FText InPromptTitle)
```

AST · строки 82–103

```
84 Объявляет — FString DefaultString = bInEditCommand ? InShortcut->Command : InShortcut->Name;
86 Записывает в EditedShortcut значение InShortcut
87 Записывает в bEditCommand значение bInEditCommand
89 Объявляет — TSharedRef<STextEntryPopup> TextEntry = SNew(STextEntryPopup) .Label(InPromptTitle) .DefaultText(FText::FromString(*DefaultString)) .OnTextCommitted(this, &SSessionConsoleShortcutWindow::HandleShortcutTextEntryCommitted) .SelectAllTextWhenFocused(true) .ClearKeyboardFocusOnCommit(false);
96 Записывает в NameEntryMenu значение FSlateApplication::Get().PushMenu( SharedThis(this), FWidgetPath(), TextEntry, FSlateApplication::Get().GetCursorPos(), FPopupTransitionEffect(FPopupTransitionEffect::TypeInPopup) )
```

<a id="sym-961456"></a>

## SSessionConsoleShortcutWindow::GetShortcutFilename

Source/Developer/SessionFrontend/Private/Widgets/Console/SSessionConsoleShortcutWindow.cpp, строка 106 · function

```
FString SSessionConsoleShortcutWindow::GetShortcutFilename() const
```

AST · строки 106–110

```
108 Объявляет — FString Filename = FPaths::EngineSavedDir() + TEXT("ConsoleShortcuts.txt");
109 Возвращает Filename
```

<a id="sym-961457"></a>

## SSessionConsoleShortcutWindow::LoadShortcuts

Source/Developer/SessionFrontend/Private/Widgets/Console/SSessionConsoleShortcutWindow.cpp, строка 113 · function

```
void SSessionConsoleShortcutWindow::LoadShortcuts()
```

AST · строки 113–137

```
116 Вызывает Shortcuts.Empty()
119 Объявляет — FString Content;
120 Вызывает FFileHelper::LoadFileToString(Content, *GetShortcutFilename())
122 Объявляет — TSharedPtr<FJsonObject> ShortcutStream;
123 Объявляет — TSharedRef<TJsonReader<>> Reader = TJsonReaderFactory<>::Create(Content);
124 Объявляет — bool bResult = FJsonSerializer::Deserialize(Reader, ShortcutStream);
126 Если (ShortcutStream.IsValid())
128   Объявляет — int32 CommandCount = ShortcutStream->GetNumberField(TEXT("Count"));
129   Цикл — for (int32 i = 0; i < CommandCount; ++i)
131     Объявляет — FString Name = ShortcutStream->GetStringField(FString::Printf(TEXT("Shortcut.%d.Name"), i));
132     Объявляет — FString Command = ShortcutStream->GetStringField(FString::Printf(TEXT("Shortcut.%d.Command"), i));
134     Вызывает AddShortcut(Name, Command)
```

<a id="sym-961458"></a>

## SSessionConsoleShortcutWindow::RebuildUI

Source/Developer/SessionFrontend/Private/Widgets/Console/SSessionConsoleShortcutWindow.cpp, строка 140 · function

```
void SSessionConsoleShortcutWindow::RebuildUI()
```

AST · строки 140–144

```
142 Вызывает ShortcutListView->RequestListRefresh()
143 Вызывает SetVisibility(Shortcuts.Num() > 0 ? EVisibility::Visible : EVisibility::Collapsed)
```

<a id="sym-961459"></a>

## SSessionConsoleShortcutWindow::HandleDeleteCommandActionExecute

Source/Developer/SessionFrontend/Private/Widgets/Console/SSessionConsoleShortcutWindow.cpp, строка 147 · function

```
void SSessionConsoleShortcutWindow::HandleDeleteCommandActionExecute(TSharedPtr<FConsoleShortcutData> InShortcut)
```

AST · строки 147–151

```
149 Вызывает Shortcuts.Remove(InShortcut)
150 Вызывает RebuildUI()
```

<a id="sym-961460"></a>

## SSessionConsoleShortcutWindow::SaveShortcuts

Source/Developer/SessionFrontend/Private/Widgets/Console/SSessionConsoleShortcutWindow.cpp, строка 154 · function

```
void SSessionConsoleShortcutWindow::SaveShortcuts() const
```

AST · строки 154–170

```
156 Объявляет — TSharedPtr<FJsonObject> ShortcutStream = MakeShareable(new FJsonObject);
158 Вызывает ShortcutStream->SetNumberField(TEXT("Count"), Shortcuts.Num())
159 Цикл — for (int32 i = 0; i < Shortcuts.Num(); ++i)
161   Вызывает ShortcutStream->SetStringField(FString::Printf(TEXT("Shortcut.%d.Name"), i), Shortcuts[i]->Name)
162   Вызывает ShortcutStream->SetStringField(FString::Printf(TEXT("Shortcut.%d.Command"), i), Shortcuts[i]->Command)
165 Объявляет — FString Content;
166 Объявляет — TSharedRef< TJsonWriter<>> Writer = TJsonWriterFactory<>::Create(&Content);
167 Вызывает FJsonSerializer::Serialize(ShortcutStream.ToSharedRef(), Writer)
169 Вызывает FFileHelper::SaveStringToFile(*Content, *GetShortcutFilename())
```

<a id="sym-961461"></a>

## SSessionConsoleShortcutWindow::HandleExecuteButtonClicked

Source/Developer/SessionFrontend/Private/Widgets/Console/SSessionConsoleShortcutWindow.cpp, строка 176 · function

```
FReply SSessionConsoleShortcutWindow::HandleExecuteButtonClicked(TSharedPtr<FConsoleShortcutData> InShortcut)
```

AST · строки 176–184

```
178 Если (OnCommandSubmitted.IsBound())
180   Вызывает OnCommandSubmitted.Execute(InShortcut->Command)
183 Возвращает FReply::Handled()
```

<a id="sym-961462"></a>

## SSessionConsoleShortcutWindow::HandleShortcutListViewGenerateRow

Source/Developer/SessionFrontend/Private/Widgets/Console/SSessionConsoleShortcutWindow.cpp, строка 187 · function

```
TSharedRef<ITableRow> SSessionConsoleShortcutWindow::HandleShortcutListViewGenerateRow(TSharedPtr<FConsoleShortcutData> InItem,const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 187–256

```
189 Объявляет — FMenuBuilder ContextMenuBuilder(true, NULL);
191 Вызывает ContextMenuBuilder.BeginSection("SessionConsoleShortcut")
193 Вызывает ContextMenuBuilder.AddMenuEntry( NSLOCTEXT("SessionFrontend", "ContextMenu.EditName", "Edit Name"), FText(), FSlateIcon(), FUIAction(FExecuteAction::CreateSP(this, &SSessionConsoleShortcutWindow::HandleEditCommandActionExecute, InItem, false, LOCTEXT("ShortcutOptionsEditNameTitle", "Name:"))) )
200 Вызывает ContextMenuBuilder.AddMenuEntry( NSLOCTEXT("SessionFrontend", "ContextMenu.EditCommand", "Edit Command"), FText(), FSlateIcon(), FUIAction(FExecuteAction::CreateSP(this, &SSessionConsoleShortcutWindow::HandleEditCommandActionExecute, InItem, true, LOCTEXT("ShortcutOptionsEditCommandTitle", "Command:"))) )
207 Вызывает ContextMenuBuilder.EndSection()
209 Вызывает ContextMenuBuilder.BeginSection("SessionConsoleShortcut2")
211 Вызывает ContextMenuBuilder.AddMenuEntry( NSLOCTEXT("SessionFrontend", "ContextMenu.DeleteCommand", "Delete Command"), FText(), FSlateIcon(), FUIAction(FExecuteAction::CreateSP(this, &SSessionConsoleShortcutWindow::HandleDeleteCommandActionExecute, InItem)) )
218 Вызывает ContextMenuBuilder.EndSection()
220 Возвращает SNew(STableRow<TSharedPtr<FConsoleShortcutData>>, OwnerTable) .Padding(2) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .FillWidth(1.0f) .Padding(0) [ // execute button SNew(SButton) .VAlign(VAlign_Center) .ToolTipText(FText::FromString(InItem->Command)) .OnClicked(FOnClicked::CreateSP(this, &SSessionConsoleShortcutWindow::HandleExecuteButtonClicked, InItem)) [ SNew(STextBlock) .Text(FText::FromString(InItem->Name)) ] ] + SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Right) .VAlign(VAlign_Center) [ // edit options pull-down SNew(SComboButton) .ButtonStyle(FAppStyle::Get(), "NoBorder") .ForegroundColor(FAppStyle::GetSlateColor("DefaultForeground")) .ContentPadding(FMargin(6.f, 2.f)) .MenuContent() [ ContextMenuBuilder.MakeWidget() ] ] ]
```

<a id="sym-961463"></a>

## SSessionConsoleShortcutWindow::HandleShortcutTextEntryCommitted

Source/Developer/SessionFrontend/Private/Widgets/Console/SSessionConsoleShortcutWindow.cpp, строка 259 · function

```
void SSessionConsoleShortcutWindow::HandleShortcutTextEntryCommitted(const FText & CommandText,ETextCommit::Type CommitInfo)
```

AST · строки 259–283

```
261 Если (NameEntryMenu.IsValid())
263   Вызывает NameEntryMenu.Pin()->Dismiss()
265   Объявляет — int32 IndexOfShortcut = Shortcuts.IndexOfByKey(EditedShortcut);
267   Если (EditedShortcut.IsValid() && (IndexOfShortcut != INDEX_NONE))
270     Объявляет — TSharedPtr<FConsoleShortcutData> NewCommand = MakeShareable(new FConsoleShortcutData());
271     Записывает в *NewCommand значение *EditedShortcut
272     Записывает в Shortcuts[IndexOfShortcut] значение NewCommand
274     Объявляет — FString& StringToChange = bEditCommand ? NewCommand->Command : NewCommand->Name;
275     Записывает в StringToChange значение CommandText.ToString()
278   Вызывает EditedShortcut.Reset()
281 Вызывает RebuildUI()
282 Вызывает SaveShortcuts()
```

<a id="sym-961464"></a>

## SSessionConsoleShortcutWindow::SLATE_BEGIN_ARGS

Source/Developer/SessionFrontend/Private/Widgets/Console/SSessionConsoleShortcutWindow.h, строка 32 · function

```
SSessionConsoleShortcutWindow::SLATE_BEGIN_ARGS(SSessionConsoleShortcutWindow)
```

AST · строки 32–32

```
32 Пустое тело функции.
```

<a id="sym-961465"></a>

## SSessionConsoleShortcutWindow::AddShortcut

Source/Developer/SessionFrontend/Private/Widgets/Console/SSessionConsoleShortcutWindow.h, строка 47 · prototype

```
void SSessionConsoleShortcutWindow::AddShortcut(const FString & InName,const FString & InCommandString)
```

[Разбор связанной реализации](symbols-0962.md#sym-961452)

Комментарий исходника

```
Adds a new shortcut to the list of commands and saves the list.

@param InName The name of the shortcut to add.
@param InCommandString The command associated with the shortcut.
```

<a id="sym-961466"></a>

## SSessionConsoleShortcutWindow::Construct

Source/Developer/SessionFrontend/Private/Widgets/Console/SSessionConsoleShortcutWindow.h, строка 54 · prototype

```
void SSessionConsoleShortcutWindow::Construct(const FArguments & InArgs)
```

Комментарий исходника

```
Constructs this widget.

@param InArgs The construction arguments.
```

<a id="sym-961467"></a>

## SSessionConsoleShortcutWindow::AddShortcutInternal

Source/Developer/SessionFrontend/Private/Widgets/Console/SSessionConsoleShortcutWindow.h, строка 64 · prototype

```
void SSessionConsoleShortcutWindow::AddShortcutInternal(const FString & InName,const FString & InCommandString)
```

Комментарий исходника

```
Adds a new shortcut to the list of commands.

@param InName The name of the shortcut.
@param InCommandString The command string.
```

<a id="sym-961468"></a>

## SSessionConsoleShortcutWindow::GetShortcutFilename

Source/Developer/SessionFrontend/Private/Widgets/Console/SSessionConsoleShortcutWindow.h, строка 71 · prototype

```
FString SSessionConsoleShortcutWindow::GetShortcutFilename() const
```

[Разбор связанной реализации](symbols-0962.md#sym-961456)

Комментарий исходника

```
Gets the name of the file that stores the shortcuts.

@return The file name.
```

<a id="sym-961469"></a>

## SSessionConsoleShortcutWindow::LoadShortcuts

Source/Developer/SessionFrontend/Private/Widgets/Console/SSessionConsoleShortcutWindow.h, строка 78 · prototype

```
void SSessionConsoleShortcutWindow::LoadShortcuts()
```

[Разбор связанной реализации](symbols-0962.md#sym-961457)

Комментарий исходника

```
Loads commands from save file.

@see SaveShortcuts
```

<a id="sym-961470"></a>

## SSessionConsoleShortcutWindow::RebuildUI

Source/Developer/SessionFrontend/Private/Widgets/Console/SSessionConsoleShortcutWindow.h, строка 81 · prototype

```
void SSessionConsoleShortcutWindow::RebuildUI()
```

[Разбор связанной реализации](symbols-0962.md#sym-961458)

Комментарий исходника

```
Rebuild UI or hide of there are no entries.
```

<a id="sym-961471"></a>

## SSessionConsoleShortcutWindow::SaveShortcuts

Source/Developer/SessionFrontend/Private/Widgets/Console/SSessionConsoleShortcutWindow.h, строка 88 · prototype

```
void SSessionConsoleShortcutWindow::SaveShortcuts() const
```

[Разбор связанной реализации](symbols-0962.md#sym-961460)

Комментарий исходника

```
Saves commands to save file.

@see LoadShortcuts
```

<a id="sym-961472"></a>

## SSessionConsoleShortcutWindow::HandleDeleteCommandActionExecute

Source/Developer/SessionFrontend/Private/Widgets/Console/SSessionConsoleShortcutWindow.h, строка 93 · prototype

```
void SSessionConsoleShortcutWindow::HandleDeleteCommandActionExecute(TSharedPtr<FConsoleShortcutData> InShortcut)
```

[Разбор связанной реализации](symbols-0962.md#sym-961459)

Комментарий исходника

```
Callback for when a shortcut should be removed.
```

<a id="sym-961473"></a>

## SSessionConsoleShortcutWindow::HandleExecuteButtonClicked

Source/Developer/SessionFrontend/Private/Widgets/Console/SSessionConsoleShortcutWindow.h, строка 96 · prototype

```
FReply SSessionConsoleShortcutWindow::HandleExecuteButtonClicked(TSharedPtr<FConsoleShortcutData> InShortcut)
```

[Разбор связанной реализации](symbols-0962.md#sym-961461)

Комментарий исходника

```
Callback for when a shortcut is executed.
```

<a id="sym-961474"></a>

## SSessionConsoleShortcutWindow::HandleEditCommandActionExecute

Source/Developer/SessionFrontend/Private/Widgets/Console/SSessionConsoleShortcutWindow.h, строка 99 · prototype

```
void SSessionConsoleShortcutWindow::HandleEditCommandActionExecute(TSharedPtr<FConsoleShortcutData> InShortcut,bool bInEditCommand,FText InPromptTitle)
```

[Разбор связанной реализации](symbols-0962.md#sym-961455)

Комментарий исходника

```
Callback for when a shortcut name or command is being edited.
```

<a id="sym-961475"></a>

## SSessionConsoleShortcutWindow::HandleShortcutListViewGenerateRow

Source/Developer/SessionFrontend/Private/Widgets/Console/SSessionConsoleShortcutWindow.h, строка 102 · prototype

```
TSharedRef<ITableRow> SSessionConsoleShortcutWindow::HandleShortcutListViewGenerateRow(TSharedPtr<FConsoleShortcutData> InItem,const TSharedRef<STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-0962.md#sym-961462)

Комментарий исходника

```
Generates a row widget for a shortcut.
```

<a id="sym-961476"></a>

## SSessionConsoleShortcutWindow::HandleShortcutTextEntryCommitted

Source/Developer/SessionFrontend/Private/Widgets/Console/SSessionConsoleShortcutWindow.h, строка 105 · prototype

```
void SSessionConsoleShortcutWindow::HandleShortcutTextEntryCommitted(const FText & CommandText,ETextCommit::Type CommitInfo)
```

[Разбор связанной реализации](symbols-0962.md#sym-961463)

Комментарий исходника

```
Callback for committing changes to command.
```

<a id="sym-961477"></a>

## SSessionConsoleToolbar::Construct

Source/Developer/SessionFrontend/Private/Widgets/Console/SSessionConsoleToolbar.cpp, строка 16 · function

```
BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION void SSessionConsoleToolbar::Construct(const FArguments & InArgs,const TSharedRef<FUICommandList> & CommandList)
```

AST · строки 16–38

```
18 Вызывает FSessionConsoleCommands::Register()
21 Объявляет — FToolBarBuilder Toolbar(CommandList, FMultiBoxCustomization::None);
23 Вызывает Toolbar.AddToolBarButton(FSessionConsoleCommands::Get().SessionCopy)
24 Вызывает Toolbar.AddSeparator()
25 Вызывает Toolbar.AddToolBarButton(FSessionConsoleCommands::Get().Clear)
26 Вызывает Toolbar.AddToolBarButton(FSessionConsoleCommands::Get().SessionSave)
29 Операция — ChildSlot [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("ToolPanel.GroupBorder")) .Padding(0.0f) [ Toolbar.MakeWidget() ] ]
```

<a id="sym-961478"></a>

## SSessionConsoleToolbar::SLATE_BEGIN_ARGS

Source/Developer/SessionFrontend/Private/Widgets/Console/SSessionConsoleToolbar.h, строка 20 · function

```
SSessionConsoleToolbar::SLATE_BEGIN_ARGS(SSessionConsoleToolbar)
```

AST · строки 20–20

```
20 Пустое тело функции.
```

<a id="sym-961479"></a>

## SSessionConsoleToolbar::Construct

Source/Developer/SessionFrontend/Private/Widgets/Console/SSessionConsoleToolbar.h, строка 31 · prototype

```
void SSessionConsoleToolbar::Construct(const FArguments & InArgs,const TSharedRef<FUICommandList> & CommandList)
```

Комментарий исходника

```
Constructs the widget.

@param InArgs The construction arguments.
@param CommandList The command list to use.
```

<a id="sym-961480"></a>

## SSessionFrontend::Construct

Source/Developer/SessionFrontend/Private/Widgets/SSessionFrontend.cpp, строка 44 · function

```
void SSessionFrontend::Construct(const FArguments & InArgs,const TSharedRef<SDockTab> & ConstructUnderMajorTab,const TSharedPtr<SWindow> & ConstructUnderWindow)
```

AST · строки 44–125

```
46 Вызывает InitializeControllers()
49 Записывает в TabManager значение FGlobalTabmanager::Get()->NewTabManager(ConstructUnderMajorTab)
50 Объявляет — TSharedRef<FWorkspaceItem> AppMenuGroup = TabManager->AddLocalWorkspaceMenuCategory(LOCTEXT("SessionFrontendMenuGroupName", "Session Frontend"));
52 Вызывает TabManager->SetAllowWindowMenuBar(true)
54 Вызывает TabManager->RegisterTabSpawner(AutomationTabId, FOnSpawnTab::CreateRaw(this, &SSessionFrontend::HandleTabManagerSpawnTab, AutomationTabId)) .SetDisplayName(LOCTEXT("AutomationTabTitle", "Automation")) .SetIcon(FSlateIcon(FSessionFrontendStyle::GetStyleSetName(), "SessionFrontEnd.Tabs.Automation")) .SetGroup(AppMenuGroup)
59 Вызывает TabManager->RegisterTabSpawner(SessionBrowserTabId, FOnSpawnTab::CreateRaw(this, &SSessionFrontend::HandleTabManagerSpawnTab, SessionBrowserTabId)) .SetDisplayName(LOCTEXT("SessionBrowserTitle", "Session Browser")) .SetIcon(FSlateIcon(FSessionFrontendStyle::GetStyleSetName(), "SessionFrontEnd.Tabs.Tools")) .SetGroup(AppMenuGroup)
64 Вызывает TabManager->RegisterTabSpawner(SessionConsoleTabId, FOnSpawnTab::CreateRaw(this, &SSessionFrontend::HandleTabManagerSpawnTab, SessionConsoleTabId)) .SetDisplayName(LOCTEXT("ConsoleTabTitle", "Console")) .SetIcon(FSlateIcon(FSessionFrontendStyle::GetStyleSetName(), "SessionFrontEnd.Tabs.Console")) .SetGroup(AppMenuGroup)
69 Вызывает TabManager->RegisterTabSpawner(TraceControlTabId, FOnSpawnTab::CreateRaw(this, &SSessionFrontend::HandleTabManagerSpawnTab, TraceControlTabId)) .SetDisplayName(LOCTEXT("TraceControlTabTitle", "Trace Control")) .SetIcon(FSlateIcon(FSessionFrontendStyle::GetStyleSetName(), "SessionFrontEnd.Tabs.TraceControl")) .SetGroup(AppMenuGroup)
74 Вызывает TabManager->RegisterTabSpawner(SessionScreenTabId, FOnSpawnTab::CreateRaw(this, &SSessionFrontend::HandleTabManagerSpawnTab, SessionScreenTabId)) .SetDisplayName(LOCTEXT("ScreenTabTitle", "Screen Comparison")) .SetIcon(FSlateIcon(FSessionFrontendStyle::GetStyleSetName(), "SessionFrontEnd.Tabs.ScreenComparison")) .SetGroup(AppMenuGroup)
80 Объявляет — const TSharedRef<FTabManager::FLayout> Layout = FTabManager::NewLayout("SessionFrontendLayout_v1.4") ->AddArea ( FTabManager::NewPrimaryArea() ->SetOrientation(Orient_Horizontal) ->Split ( // session browser FTabManager::NewStack() ->AddTab(SessionBrowserTabId, ETabState::OpenedTab) ->SetHideTabWell(true) ->SetSizeCoefficient(0.25f) ) ->Split ( // applications FTabManager::NewStack() ->AddTab(TraceControlTabId, ETabState::OpenedTab) ->AddTab(SessionConsoleTabId, ETabState::OpenedTab) ->AddTab(AutomationTabId, ETabState::OpenedTab) ->AddTab(SessionScreenTabId, ETabState::OpenedTab) ->SetSizeCoefficient(0.75f) ->SetForegroundTab(TraceControlTabId) ) );
107 Объявляет — FMenuBarBuilder MenuBarBuilder = FMenuBarBuilder(TSharedPtr<FUICommandList>());
109 Вызывает MenuBarBuilder.AddPullDownMenu( LOCTEXT("WindowMenuLabel", "Window"), FText::GetEmpty(), FNewMenuDelegate::CreateStatic(&SSessionFrontend::FillWindowMenu, TabManager), "Window" )
116 Объявляет — TSharedRef<SWidget> MenuWidget = MenuBarBuilder.MakeWidget();
118 Операция — ChildSlot [ TabManager->RestoreFrom(Layout, ConstructUnderWindow).ToSharedRef() ]
124 Вызывает TabManager->SetMenuMultiBox(MenuBarBuilder.GetMultiBox(), MenuWidget)
```

<a id="sym-961481"></a>

## SSessionFrontend::FillWindowMenu

Source/Developer/SessionFrontend/Private/Widgets/SSessionFrontend.cpp, строка 131 · function

```
void SSessionFrontend::FillWindowMenu(FMenuBuilder & MenuBuilder,const TSharedPtr<FTabManager> TabManager)
```

AST · строки 131–143

```
133 Если (!TabManager.IsValid())
135   Завершает вызов без значения
138 Ветка препроцессора — #if !WITH_EDITOR
139   Вызывает FGlobalTabmanager::Get()->PopulateTabSpawnerMenu(MenuBuilder, WorkspaceMenu::GetMenuStructure().GetStructureRoot())
142 Вызывает TabManager->PopulateLocalTabSpawnerMenu(MenuBuilder)
```

<a id="sym-961482"></a>

## SSessionFrontend::InitializeControllers

Source/Developer/SessionFrontend/Private/Widgets/SSessionFrontend.cpp, строка 146 · function

```
void SSessionFrontend::InitializeControllers()
```

AST · строки 146–158

```
149 Объявляет — ISessionServicesModule& SessionServicesModule = FModuleManager::LoadModuleChecked<ISessionServicesModule>("SessionServices");
150 Объявляет — ITargetDeviceServicesModule& TargetDeviceServicesModule = FModuleManager::LoadModuleChecked<ITargetDeviceServicesModule>("TargetDeviceServices");
151 Объявляет — IScreenShotToolsModule& ScreenShotModule = FModuleManager::LoadModuleChecked<IScreenShotToolsModule>("ScreenShotComparisonTools");
154 Записывает в DeviceProxyManager значение TargetDeviceServicesModule.GetDeviceProxyManager()
155 Записывает в SessionManager значение SessionServicesModule.GetSessionManager()
156 Записывает в ScreenShotManager значение ScreenShotModule.GetScreenShotManager()
157 Записывает в TraceController значение SessionServicesModule.GetTraceController()
```

<a id="sym-961483"></a>

## SSessionFrontend::HandleAutomationModuleShutdown

Source/Developer/SessionFrontend/Private/Widgets/SSessionFrontend.cpp, строка 164 · function

```
void SSessionFrontend::HandleAutomationModuleShutdown()
```

AST · строки 164–172

```
166 Объявляет — IAutomationWindowModule& AutomationWindowModule = FModuleManager::LoadModuleChecked<IAutomationWindowModule>("AutomationWindow");
167 Объявляет — TSharedPtr<SDockTab> AutomationWindowModuleTab = AutomationWindowModule.GetAutomationWindowTab().Pin();
168 Если (AutomationWindowModuleTab.IsValid())
170   Вызывает AutomationWindowModuleTab->RequestCloseTab()
```

<a id="sym-961484"></a>

## SSessionFrontend::HandleTabManagerSpawnTab

Source/Developer/SessionFrontend/Private/Widgets/SSessionFrontend.cpp, строка 175 · function

```
TSharedRef<SDockTab> SSessionFrontend::HandleTabManagerSpawnTab(const FSpawnTabArgs & Args,FName TabIdentifier) const
```

AST · строки 175–226

```
177 Объявляет — TSharedPtr<SWidget> TabWidget = SNullWidget::NullWidget;
179 Объявляет — TSharedRef<SDockTab> DockTab = SNew(SDockTab) .TabRole(ETabRole::PanelTab);
182 Если (TabIdentifier == AutomationTabId)
185   Объявляет — IAutomationControllerModule& AutomationControllerModule = FModuleManager::LoadModuleChecked<IAutomationControllerModule>(TEXT("AutomationController"));
186   Объявляет — IAutomationControllerManagerPtr AutomationController = AutomationControllerModule.GetAutomationController();
187   Объявляет — IAutomationWindowModule& AutomationWindowModule = FModuleManager::LoadModuleChecked<IAutomationWindowModule>("AutomationWindow");
189   Вызывает AutomationController->OnShutdown().AddSP(const_cast<SSessionFrontend*>(this), &SSessionFrontend::HandleAutomationModuleShutdown)
191   Записывает в TabWidget значение AutomationWindowModule.CreateAutomationWindow( AutomationController.ToSharedRef(), SessionManager.ToSharedRef() )
196   Вызывает AutomationWindowModule.OnShutdown().BindSP(const_cast<SSessionFrontend*>(this), &SSessionFrontend::HandleAutomationModuleShutdown)
198 Иначе
198   Если (TabIdentifier == SessionBrowserTabId)
200     Записывает в TabWidget значение SNew(SSessionBrowser, SessionManager.ToSharedRef())
202   Иначе
202     Если (TabIdentifier == SessionConsoleTabId)
204       Записывает в TabWidget значение SNew(SSessionConsole, SessionManager.ToSharedRef())
206     Иначе
206       Если (TabIdentifier == TraceControlTabId)
208         Записывает в TabWidget значение FModuleManager::LoadModuleChecked<UE::TraceTools::ITraceToolsModule>("TraceTools").CreateTraceControlWidget(TraceController)
210       Иначе
210         Если (TabIdentifier == SessionScreenTabId)
212           Записывает в TabWidget значение FModuleManager::LoadModuleChecked<IScreenShotComparisonModule>("ScreenShotComparison").CreateScreenShotComparison( ScreenShotManager.ToSharedRef() )
217 Вызывает DockTab->SetContent(TabWidget.ToSharedRef())
220 Если (TabIdentifier == AutomationTabId)
222   Вызывает FModuleManager::LoadModuleChecked<IAutomationWindowModule>("AutomationWindow").SetAutomationWindowTab(DockTab)
225 Возвращает DockTab
```

<a id="sym-961485"></a>

## SSessionFrontend::SLATE_BEGIN_ARGS

Source/Developer/SessionFrontend/Private/Widgets/SSessionFrontend.h, строка 27 · function

```
SSessionFrontend::SLATE_BEGIN_ARGS(SSessionFrontend)
```

AST · строки 27–27

```
27 Пустое тело функции.
```

<a id="sym-961486"></a>

## SSessionFrontend::Construct

Source/Developer/SessionFrontend/Private/Widgets/SSessionFrontend.h, строка 39 · prototype

```
void SSessionFrontend::Construct(const FArguments & InArgs,const TSharedRef<SDockTab> & ConstructUnderMajorTab,const TSharedPtr<SWindow> & ConstructUnderWindow)
```

[Разбор связанной реализации](symbols-0962.md#sym-961480)

Комментарий исходника

```
Constructs the application.

@param InArgs The Slate argument list.
@param ConstructUnderMajorTab The major tab which will contain the session front-end.
@param ConstructUnderWindow The window in which this widget is being constructed.
```

<a id="sym-961487"></a>

## SSessionFrontend::GetTabManager

Source/Developer/SessionFrontend/Private/Widgets/SSessionFrontend.h, строка 41 · function

```
TSharedPtr<FTabManager> SSessionFrontend::GetTabManager() const
```

AST · строки 41–41

```
41 Возвращает TabManager
```

<a id="sym-961488"></a>

## SSessionFrontend::FillWindowMenu

Source/Developer/SessionFrontend/Private/Widgets/SSessionFrontend.h, строка 51 · prototype

```
void SSessionFrontend::FillWindowMenu(FMenuBuilder & MenuBuilder,const TSharedPtr<FTabManager> TabManager)
```

[Разбор связанной реализации](symbols-0962.md#sym-961481)

Комментарий исходника

```
Fills the Window menu with menu items.

@param MenuBuilder The multi-box builder that should be filled with content for this pull-down menu.
@param TabManager A Tab Manager from which to populate tab spawner menu items.
```

<a id="sym-961489"></a>

## SSessionFrontend::InitializeControllers

Source/Developer/SessionFrontend/Private/Widgets/SSessionFrontend.h, строка 54 · prototype

```
void SSessionFrontend::InitializeControllers()
```

[Разбор связанной реализации](symbols-0962.md#sym-961482)

Комментарий исходника

```
Creates and initializes the controller classes.
```

<a id="sym-961490"></a>

## SSessionFrontend::HandleAutomationModuleShutdown

Source/Developer/SessionFrontend/Private/Widgets/SSessionFrontend.h, строка 59 · prototype

```
void SSessionFrontend::HandleAutomationModuleShutdown()
```

[Разбор связанной реализации](symbols-0962.md#sym-961483)

Комментарий исходника

```
Callback for handling automation module shutdowns.
```

<a id="sym-961491"></a>

## SSessionFrontend::HandleTabManagerSpawnTab

Source/Developer/SessionFrontend/Private/Widgets/SSessionFrontend.h, строка 62 · prototype

```
TSharedRef<SDockTab> SSessionFrontend::HandleTabManagerSpawnTab(const FSpawnTabArgs & Args,FName TabIdentifier) const
```

[Разбор связанной реализации](symbols-0962.md#sym-961484)

Комментарий исходника

```
Callback for spawning tabs.
```

<a id="sym-961492"></a>

## ISessionFrontendModule::CreateSessionBrowser

Source/Developer/SessionFrontend/Public/ISessionFrontendModule.h, строка 25 · prototype

```
TSharedRef<SWidget> ISessionFrontendModule::CreateSessionBrowser(const TSharedRef<ISessionManager> & SessionManager)
```

Явное объявление · строки 25–25

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-961493"></a>

## ISessionFrontendModule::CreateSessionConsole

Source/Developer/SessionFrontend/Public/ISessionFrontendModule.h, строка 32 · prototype

```
TSharedRef<SWidget> ISessionFrontendModule::CreateSessionConsole(const TSharedRef<ISessionManager> & SessionManager)
```

Явное объявление · строки 32–32

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-961494"></a>

## ISessionFrontendModule::InvokeSessionFrontend

Source/Developer/SessionFrontend/Public/ISessionFrontendModule.h, строка 37 · prototype

```
void ISessionFrontendModule::InvokeSessionFrontend(FName SubTabToActivate=NAME_None)
```

Явное объявление · строки 37–37

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-961495"></a>

## ISessionFrontendModule::~ISessionFrontendModule

Source/Developer/SessionFrontend/Public/ISessionFrontendModule.h, строка 42 · prototype

```
ISessionFrontendModule::~ISessionFrontendModule()
```

Явное объявление · строки 42–42

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-961496"></a>

## SSessionBrowser::SLATE_BEGIN_ARGS

Source/Developer/SessionFrontend/Public/Widgets/Browser/SSessionBrowser.h, строка 31 · function

```
SSessionBrowser::SLATE_BEGIN_ARGS(SSessionBrowser)
```

AST · строки 31–31

```
31 Пустое тело функции.
```

<a id="sym-961497"></a>

## SSessionBrowser::~SSessionBrowser

Source/Developer/SessionFrontend/Public/Widgets/Browser/SSessionBrowser.h, строка 37 · prototype

```
UE_API SSessionBrowser::~SSessionBrowser()
```

[Разбор связанной реализации](symbols-0962.md#sym-961298)

Комментарий исходника

```
Destructor.
```

<a id="sym-961498"></a>

## SSessionBrowser::Construct

Source/Developer/SessionFrontend/Public/Widgets/Browser/SSessionBrowser.h, строка 47 · prototype

```
UE_API void SSessionBrowser::Construct(const FArguments & InArgs,TSharedRef<ISessionManager> InSessionManager)
```

Комментарий исходника

```
Construct this widget.

@param InArgs The declaration data for this widget.
@param InSessionManager The session manager to use.
```

<a id="sym-961499"></a>

## SSessionBrowser::ExpandItem

Source/Developer/SessionFrontend/Public/Widgets/Browser/SSessionBrowser.h, строка 56 · prototype

```
UE_API void SSessionBrowser::ExpandItem(const TSharedPtr<FSessionBrowserTreeItem> & Item)
```

Комментарий исходника

```
Fully expands the specified tree view item.

@param Item The tree view item to expand.
```

<a id="sym-961500"></a>

## SSessionBrowser::FilterSessions

Source/Developer/SessionFrontend/Public/Widgets/Browser/SSessionBrowser.h, строка 59 · prototype

```
UE_API void SSessionBrowser::FilterSessions()
```

[Разбор связанной реализации](symbols-0962.md#sym-961302)

Комментарий исходника

```
Filters the session tree.
```

<a id="sym-961501"></a>

## SSessionBrowser::AddInstanceItemToTree

Source/Developer/SessionFrontend/Public/Widgets/Browser/SSessionBrowser.h, строка 62 · prototype

```
UE_API void SSessionBrowser::AddInstanceItemToTree(TSharedPtr<FSessionBrowserTreeItem> & SessionItem,const TSharedPtr<FSessionBrowserTreeItem> & InstanceItem,const TSharedPtr<ISessionInstanceInfo> & InstanceInfo)
```

[Разбор связанной реализации](symbols-0962.md#sym-961303)

Комментарий исходника

```
Adds items for this session in the tree.
```

<a id="sym-961502"></a>

## SSessionBrowser::ReloadSessions

Source/Developer/SessionFrontend/Public/Widgets/Browser/SSessionBrowser.h, строка 65 · prototype

```
UE_API void SSessionBrowser::ReloadSessions()
```

[Разбор связанной реализации](symbols-0962.md#sym-961304)

Комментарий исходника

```
Reloads the sessions list.
```

<a id="sym-961503"></a>

## SSessionBrowser::HandleSessionManagerInstanceSelectionChanged

Source/Developer/SessionFrontend/Public/Widgets/Browser/SSessionBrowser.h, строка 70 · prototype

```
UE_API void SSessionBrowser::HandleSessionManagerInstanceSelectionChanged(const TSharedPtr<ISessionInstanceInfo> & Instance,bool Selected)
```

[Разбор связанной реализации](symbols-0962.md#sym-961305)

Комментарий исходника

```
Callback for changing the selection state of an instance.
```

<a id="sym-961504"></a>

## SSessionBrowser::HandleSessionManagerSelectedSessionChanged

Source/Developer/SessionFrontend/Public/Widgets/Browser/SSessionBrowser.h, строка 73 · prototype

```
UE_API void SSessionBrowser::HandleSessionManagerSelectedSessionChanged(const TSharedPtr<ISessionInfo> & SelectedSession)
```

[Разбор связанной реализации](symbols-0962.md#sym-961306)

Комментарий исходника

```
Callback for changing the selected session in the session manager.
```

<a id="sym-961505"></a>

## SSessionBrowser::HandleSessionManagerSessionsUpdated

Source/Developer/SessionFrontend/Public/Widgets/Browser/SSessionBrowser.h, строка 76 · prototype

```
UE_API void SSessionBrowser::HandleSessionManagerSessionsUpdated()
```

[Разбор связанной реализации](symbols-0962.md#sym-961308)

Комментарий исходника

```
Callback for updating the session list in the session manager.
```

<a id="sym-961506"></a>

## SSessionBrowser::HandleSessionManagerInstanceDiscovered

Source/Developer/SessionFrontend/Public/Widgets/Browser/SSessionBrowser.h, строка 79 · prototype

```
UE_API void SSessionBrowser::HandleSessionManagerInstanceDiscovered(const TSharedRef<ISessionInfo> & OwnerSession,const TSharedRef<ISessionInstanceInfo> & DiscoveredInstance)
```

[Разбор связанной реализации](symbols-0962.md#sym-961307)

Комментарий исходника

```
Callback from the session manager to notify there's a new session instance.
```

<a id="sym-961507"></a>

## SSessionBrowser::HandleSessionTreeRowGetToolTipText

Source/Developer/SessionFrontend/Public/Widgets/Browser/SSessionBrowser.h, строка 82 · prototype

```
UE_API FText SSessionBrowser::HandleSessionTreeRowGetToolTipText(TSharedPtr<FSessionBrowserTreeItem> Item) const
```

[Разбор связанной реализации](symbols-0962.md#sym-961309)

Комментарий исходника

```
Callback for getting the tool tip text of a session tree row.
```

<a id="sym-961508"></a>

## SSessionBrowser::HandleSessionTreeViewExpansionChanged

Source/Developer/SessionFrontend/Public/Widgets/Browser/SSessionBrowser.h, строка 85 · prototype

```
UE_API void SSessionBrowser::HandleSessionTreeViewExpansionChanged(TSharedPtr<FSessionBrowserTreeItem> TreeItem,bool bIsExpanded)
```

[Разбор связанной реализации](symbols-0962.md#sym-961310)

Комментарий исходника

```
Callback for session tree view selection changes.
```

<a id="sym-961509"></a>

## SSessionBrowser::HandleSessionTreeViewGenerateRow

Source/Developer/SessionFrontend/Public/Widgets/Browser/SSessionBrowser.h, строка 88 · prototype

```
UE_API TSharedRef<ITableRow> SSessionBrowser::HandleSessionTreeViewGenerateRow(TSharedPtr<FSessionBrowserTreeItem> Item,const TSharedRef<STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-0962.md#sym-961311)

Комментарий исходника

```
Callback for generating a row widget in the session tree view.
```

<a id="sym-961510"></a>

## SSessionBrowser::HandleSessionTreeViewGetChildren

Source/Developer/SessionFrontend/Public/Widgets/Browser/SSessionBrowser.h, строка 91 · prototype

```
UE_API void SSessionBrowser::HandleSessionTreeViewGetChildren(TSharedPtr<FSessionBrowserTreeItem> Item,TArray<TSharedPtr<FSessionBrowserTreeItem>> & OutChildren)
```

[Разбор связанной реализации](symbols-0962.md#sym-961312)

Комментарий исходника

```
Callback for getting the children of a node in the session tree view.
```

<a id="sym-961511"></a>

## SSessionBrowser::HandleSessionTreeViewSelectionChanged

Source/Developer/SessionFrontend/Public/Widgets/Browser/SSessionBrowser.h, строка 94 · prototype

```
UE_API void SSessionBrowser::HandleSessionTreeViewSelectionChanged(const TSharedPtr<FSessionBrowserTreeItem> Item,ESelectInfo::Type SelectInfo)
```

[Разбор связанной реализации](symbols-0962.md#sym-961313)

Комментарий исходника

```
Callback for session tree view selection changes.
```

<a id="sym-961512"></a>

## SSessionBrowser::HandleTerminateSessionButtonClicked

Source/Developer/SessionFrontend/Public/Widgets/Browser/SSessionBrowser.h, строка 97 · prototype

```
UE_API FReply SSessionBrowser::HandleTerminateSessionButtonClicked()
```

[Разбор связанной реализации](symbols-0962.md#sym-961314)

Комментарий исходника

```
Callback for clicking the 'Terminate Session' button.
```

<a id="sym-961513"></a>

## SSessionBrowser::HandleTerminateSessionButtonIsEnabled

Source/Developer/SessionFrontend/Public/Widgets/Browser/SSessionBrowser.h, строка 100 · prototype

```
UE_API bool SSessionBrowser::HandleTerminateSessionButtonIsEnabled() const
```

[Разбор связанной реализации](symbols-0962.md#sym-961315)

Комментарий исходника

```
Callback for getting the enabled state of the 'Terminate Session' button.
```

<a id="sym-961514"></a>

## FSettingsCategory::FSettingsCategory

Source/Developer/Settings/Private/SettingsCategory.cpp, строка 10 · function

```
FSettingsCategory::FSettingsCategory(const FName & InName)
```

AST · строки 10–12

```
11 Инициализирует — : Name(InName)
12 Пустое тело функции.
```

<a id="sym-961515"></a>

## FSettingsCategory::AddSection

Source/Developer/Settings/Private/SettingsCategory.cpp, строка 18 · function

```
ISettingsSectionRef FSettingsCategory::AddSection(const FName & SectionName,const FText & InDisplayName,const FText & InDescription,const TWeakObjectPtr<UObject> & SettingsObject)
```

AST · строки 18–28

```
20 Объявляет — TSharedPtr<FSettingsSection>& Section = Sections.FindOrAdd(SectionName);
22 Если (!Section.IsValid() || (Section->GetSettingsObject() != SettingsObject) || Section->GetCustomWidget().IsValid())
24   Записывает в Section значение MakeShareable(new FSettingsSection(AsShared(), SectionName, InDisplayName, InDescription, SettingsObject))
27 Возвращает Section.ToSharedRef()
```

<a id="sym-961516"></a>

## FSettingsCategory::AddSection

Source/Developer/Settings/Private/SettingsCategory.cpp, строка 31 · function

```
ISettingsSectionRef FSettingsCategory::AddSection(const FName & SectionName,const FText & InDisplayName,const FText & InDescription,const TSharedRef<SWidget> & CustomWidget)
```

AST · строки 31–41

```
33 Объявляет — TSharedPtr<FSettingsSection>& Section = Sections.FindOrAdd(SectionName);
35 Если (!Section.IsValid() || (Section->GetSettingsObject() != nullptr) || (Section->GetCustomWidget().Pin() != CustomWidget))
37   Записывает в Section значение MakeShareable(new FSettingsSection(AsShared(), SectionName, InDisplayName, InDescription, CustomWidget))
40 Возвращает Section.ToSharedRef()
```

<a id="sym-961517"></a>

## FSettingsCategory::Describe

Source/Developer/Settings/Private/SettingsCategory.cpp, строка 44 · function

```
void FSettingsCategory::Describe(const FText & InDisplayName,const FText & InDescription)
```

AST · строки 44–48

```
46 Записывает в Description значение InDescription
47 Записывает в DisplayName значение InDisplayName
```

<a id="sym-961518"></a>

## FSettingsCategory::RemoveSection

Source/Developer/Settings/Private/SettingsCategory.cpp, строка 51 · function

```
void FSettingsCategory::RemoveSection(const FName & SectionName)
```

Передаёт управление Sections.Remove с аргументами SectionName. Сам вызов записан как отдельная инструкция.

AST · строки 51–54

```
53 Вызывает Sections.Remove(SectionName)
```

<a id="sym-961519"></a>

## FSettingsCategory::ReinstancingComplete

Source/Developer/Settings/Private/SettingsCategory.cpp, строка 57 · function

```
void FSettingsCategory::ReinstancingComplete(IReload * Reload)
```

AST · строки 57–63

```
59 Перебор — for (TTuple<FName, TSharedPtr<FSettingsSection>>& SectionPair : Sections)
61   Вызывает SectionPair.Value->ReinstancingComplete(Reload)
```

<a id="sym-961520"></a>

## FSettingsCategory::GetSection

Source/Developer/Settings/Private/SettingsCategory.cpp, строка 70 · function

```
ISettingsSectionPtr FSettingsCategory::GetSection(const FName & SectionName,bool bIgnoreVisibility) const
```

AST · строки 70–78

```
72 Объявляет — ISettingsSectionPtr Section = Sections.FindRef(SectionName);
73 Если (bIgnoreVisibility || (Section.IsValid() && SectionVisibilityPermissionList.PassesFilter(Section->GetName())))
75   Возвращает Section
77 Возвращает nullptr
```

<a id="sym-961521"></a>

## FSettingsCategory::GetSections

Source/Developer/Settings/Private/SettingsCategory.cpp, строка 80 · function

```
int32 FSettingsCategory::GetSections(TArray<ISettingsSectionPtr> & OutSections,bool bIgnoreVisibility) const
```

AST · строки 80–93

```
82 Вызывает OutSections.Empty(Sections.Num())
84 Цикл — for (TMap<FName, TSharedPtr<FSettingsSection> >::TConstIterator It(Sections); It; ++It)
86   Если (bIgnoreVisibility || SectionVisibilityPermissionList.PassesFilter(It.Value()->GetName()))
88     Вызывает OutSections.Add(It.Value())
92 Возвращает OutSections.Num()
```

<a id="sym-961522"></a>

## FSettingsCategory::FSettingsCategory

Source/Developer/Settings/Private/SettingsCategory.h, строка 28 · prototype

```
FSettingsCategory::FSettingsCategory(const FName & InName)
```

[Разбор связанной реализации](symbols-0962.md#sym-961514)

Комментарий исходника

```
Creates and initializes a new instance.

@param InName The category's name.
```

<a id="sym-961523"></a>

## FSettingsCategory::AddSection

Source/Developer/Settings/Private/SettingsCategory.h, строка 43 · prototype

```
ISettingsSectionRef FSettingsCategory::AddSection(const FName & SectionName,const FText & InDisplayName,const FText & InDescription,const TWeakObjectPtr<UObject> & SettingsObject)
```

[Разбор связанной реализации](symbols-0962.md#sym-961515)

Комментарий исходника

```
Adds a settings section to this settings category.

If a section with the specified settings objects already exists, the existing section will be returned.

@param SectionName The name of the settings section to add.
@param DisplayName The section's localized display name.
@param Description The section's localized description text.
@param SettingsObject The object that holds the section's settings.
@return The added settings section.
```

<a id="sym-961524"></a>

## FSettingsCategory::AddSection

Source/Developer/Settings/Private/SettingsCategory.h, строка 56 · prototype

```
ISettingsSectionRef FSettingsCategory::AddSection(const FName & SectionName,const FText & InDisplayName,const FText & InDescription,const TSharedRef<SWidget> & CustomWidget)
```

[Разбор связанной реализации](symbols-0962.md#sym-961516)

Комментарий исходника

```
Adds a settings section to this settings category.

If a section with the specified settings objects already exists, the existing section will be returned.

@param SectionName The name of the settings section to add.
@param DisplayName The section's localized display name.
@param Description The section's localized description text.
@param CustomWidget A custom settings widget.
@return The added settings section.
```

<a id="sym-961525"></a>

## FSettingsCategory::Describe

Source/Developer/Settings/Private/SettingsCategory.h, строка 66 · prototype

```
void FSettingsCategory::Describe(const FText & InDisplayName,const FText & InDescription)
```

[Разбор связанной реализации](symbols-0962.md#sym-961517)

Комментарий исходника

```
Updates the details of this settings category.

@param InDisplayName The category's localized display name.
@param InDescription The category's localized description text.
@param InIconName The name of the category's icon.
@return The category.
```

<a id="sym-961526"></a>

## FSettingsCategory::RemoveSection

Source/Developer/Settings/Private/SettingsCategory.h, строка 73 · prototype

```
void FSettingsCategory::RemoveSection(const FName & SectionName)
```

[Разбор связанной реализации](symbols-0962.md#sym-961518)

Комментарий исходника

```
Removes a settings section.

@param SectionName The name of the section to remove.
```

<a id="sym-961527"></a>

## FSettingsCategory::ReinstancingComplete

Source/Developer/Settings/Private/SettingsCategory.h, строка 81 · prototype

```
void FSettingsCategory::ReinstancingComplete(IReload * Reload)
```

[Разбор связанной реализации](symbols-0962.md#sym-961519)

Комментарий исходника

```
Invoked when reinstancing is complete.  Allows for settings objects to update their settings object pointers.

@param Reload The active reload
```

<a id="sym-961528"></a>

## FSettingsCategory::GetDescription

Source/Developer/Settings/Private/SettingsCategory.h, строка 88 · function

```
const FText & FSettingsCategory::GetDescription() const
```

Границы Ctags · строки 88–91

```
90 Возвращает Description
```

<a id="sym-961529"></a>

## FSettingsCategory::GetDisplayName

Source/Developer/Settings/Private/SettingsCategory.h, строка 93 · function

```
const FText & FSettingsCategory::GetDisplayName() const
```

Границы Ctags · строки 93–96

```
95 Возвращает DisplayName
```

<a id="sym-961530"></a>

## FSettingsCategory::GetName

Source/Developer/Settings/Private/SettingsCategory.h, строка 98 · function

```
const FName & FSettingsCategory::GetName() const
```

Границы Ctags · строки 98–101

```
100 Возвращает Name
```

<a id="sym-961531"></a>

## FSettingsCategory::GetSection

Source/Developer/Settings/Private/SettingsCategory.h, строка 104 · prototype

```
ISettingsSectionPtr FSettingsCategory::GetSection(const FName & SectionName,bool bIgnoreVisibility=false) const
```

[Разбор связанной реализации](symbols-0962.md#sym-961520)

Комментарий исходника

```
Gets a section if it's visible according to IsSectionVisiblePermissionList. bIgnoreVisibility=true will return the section even if it's filtered
```

<a id="sym-961532"></a>

## FSettingsCategory::GetSections

Source/Developer/Settings/Private/SettingsCategory.h, строка 107 · prototype

```
int32 FSettingsCategory::GetSections(TArray<ISettingsSectionPtr> & OutSections,bool bIgnoreVisibility=false) const
```

[Разбор связанной реализации](symbols-0962.md#sym-961521)

Комментарий исходника

```
Gets all visible sections according to IsSectionVisiblePermissionList. bIgnoreVisibility=true will return sections even if they're filtered
```

<a id="sym-961533"></a>

## FSettingsCategory::GetSectionVisibilityPermissionList

Source/Developer/Settings/Private/SettingsCategory.h, строка 109 · function

```
FNamePermissionList * FSettingsCategory::GetSectionVisibilityPermissionList()
```

Применяет унарный оператор & к SectionVisibilityPermissionList и возвращает результат.

AST · строки 109–112

```
111 Возвращает &SectionVisibilityPermissionList
```

<a id="sym-961534"></a>

## FSettingsContainer::FSettingsContainer

Source/Developer/Settings/Private/SettingsContainer.cpp, строка 11 · function

```
FSettingsContainer::FSettingsContainer(const FName & InName)
```

AST · строки 11–13

```
12 Инициализирует — : Name(InName)
13 Пустое тело функции.
```

<a id="sym-961535"></a>

## FSettingsContainer::AddSection

Source/Developer/Settings/Private/SettingsContainer.cpp, строка 19 · function

```
ISettingsSectionPtr FSettingsContainer::AddSection(const FName & CategoryName,const FName & SectionName,const FText & InDisplayName,const FText & InDescription,const TWeakObjectPtr<UObject> & SettingsObject)
```

AST · строки 19–33

```
21 Объявляет — TSharedPtr<FSettingsCategory> Category = Categories.FindRef(CategoryName);
23 Если (!Category.IsValid())
25   Вызывает DescribeCategory(CategoryName, FText::FromString(FName::NameToDisplayString(CategoryName.ToString(), false)), FText::GetEmpty())
26   Записывает в Category значение Categories.FindRef(CategoryName)
29 Объявляет — ISettingsSectionRef Section = Category->AddSection(SectionName, InDisplayName, InDescription, SettingsObject);
30 Вызывает CategoryModifiedDelegate.Broadcast(CategoryName)
32 Возвращает Section
```

<a id="sym-961536"></a>

## FSettingsContainer::AddSection

Source/Developer/Settings/Private/SettingsContainer.cpp, строка 36 · function

```
ISettingsSectionPtr FSettingsContainer::AddSection(const FName & CategoryName,const FName & SectionName,const FText & InDisplayName,const FText & InDescription,const TSharedRef<SWidget> & CustomWidget)
```

AST · строки 36–50

```
38 Объявляет — TSharedPtr<FSettingsCategory> Category = Categories.FindRef(CategoryName);
40 Если (!Category.IsValid())
42   Вызывает DescribeCategory(CategoryName, FText::FromString(FName::NameToDisplayString(CategoryName.ToString(), false)), FText::GetEmpty())
43   Записывает в Category значение Categories.FindRef(CategoryName)
46 Объявляет — ISettingsSectionRef Section = Category->AddSection(SectionName, InDisplayName, InDescription, CustomWidget);
47 Вызывает CategoryModifiedDelegate.Broadcast(CategoryName)
49 Возвращает Section
```

<a id="sym-961537"></a>

## FSettingsContainer::RemoveSection

Source/Developer/Settings/Private/SettingsContainer.cpp, строка 53 · function

```
void FSettingsContainer::RemoveSection(const FName & CategoryName,const FName & SectionName)
```

AST · строки 53–68

```
55 Объявляет — TSharedPtr<FSettingsCategory> Category = Categories.FindRef(CategoryName);
57 Если (Category.IsValid())
59   Объявляет — ISettingsSectionPtr Section = Category->GetSection(SectionName, true);
61   Если (Section.IsValid())
63     Вызывает Category->RemoveSection(SectionName)
64     Вызывает SectionRemovedDelegate.Broadcast(Section.ToSharedRef())
65     Вызывает CategoryModifiedDelegate.Broadcast(CategoryName)
```

<a id="sym-961538"></a>

## FSettingsContainer::ReinstancingComplete

Source/Developer/Settings/Private/SettingsContainer.cpp, строка 71 · function

```
void FSettingsContainer::ReinstancingComplete(IReload * Reload)
```

AST · строки 71–77

```
73 Перебор — for (TTuple<FName, TSharedPtr<FSettingsCategory>>& CategoryPair : Categories)
75   Вызывает CategoryPair.Value->ReinstancingComplete(Reload)
```

<a id="sym-961539"></a>

## FSettingsContainer::Describe

Source/Developer/Settings/Private/SettingsContainer.cpp, строка 83 · function

```
void FSettingsContainer::Describe(const FText & InDisplayName,const FText & InDescription,const FName & InIconName)
```

AST · строки 83–88

```
85 Записывает в Description значение InDescription
86 Записывает в DisplayName значение InDisplayName
87 Записывает в IconName значение InIconName
```

<a id="sym-961540"></a>

## FSettingsContainer::DescribeCategory

Source/Developer/Settings/Private/SettingsContainer.cpp, строка 91 · function

```
void FSettingsContainer::DescribeCategory(const FName & CategoryName,const FText & InDisplayName,const FText & InDescription)
```

AST · строки 91–102

```
93 Объявляет — TSharedPtr<FSettingsCategory>& Category = Categories.FindOrAdd(CategoryName);
95 Если (!Category.IsValid())
97   Записывает в Category значение MakeShareable(new FSettingsCategory(CategoryName))
100 Вызывает Category->Describe(InDisplayName, InDescription)
101 Вызывает CategoryModifiedDelegate.Broadcast(CategoryName)
```

<a id="sym-961541"></a>

## FSettingsContainer::GetCategories

Source/Developer/Settings/Private/SettingsContainer.cpp, строка 105 · function

```
int32 FSettingsContainer::GetCategories(TArray<ISettingsCategoryPtr> & OutCategories) const
```

AST · строки 105–139

```
107 Вызывает OutCategories.Empty(Categories.Num())
108 Вызывает Algo::Transform(Categories, OutCategories, [](const TPair<FName, TSharedPtr<FSettingsCategory>>& Iter) { return Iter.Value; })
110 Вызывает OutCategories.StableSort([this](const ISettingsCategoryPtr& CatetoryA, const ISettingsCategoryPtr& CategoryB) { auto GetCategoryPriority = [this](const ISettingsCategoryPtr& Category) { static const FName AdvancedCategoryName("Advanced"); const FName GameSpecificCategoryName = FApp::GetProjectName(); if (const float* Priority = CategorySortPriorities.Find(Category->GetName())) { return *Priority; } else if (Category->GetName() == GameSpecificCategoryName) { return -1.f; } else if (Category->GetName() == AdvancedCategoryName) { return 1.f; } else { return 0.f; } }; return GetCategoryPriority(CatetoryA) < GetCategoryPriority(CategoryB); })
138 Возвращает OutCategories.Num()
```

<a id="sym-961542"></a>

## FSettingsContainer::GetCategories::__anon4ada17c90102

Source/Developer/Settings/Private/SettingsContainer.cpp, строка 108 · function

```
FSettingsContainer::GetCategories::__anon4ada17c90102(const TPair<FName, TSharedPtr<FSettingsCategory>>& Iter)
```

Лямбда AST · строки 108–108

```
108 Захват лямбды — []
108 Возвращает Iter.Value
```

<a id="sym-961543"></a>

## FSettingsContainer::GetCategories::__anon4ada17c90202

Source/Developer/Settings/Private/SettingsContainer.cpp, строка 111 · function

```
FSettingsContainer::GetCategories::__anon4ada17c90202(const ISettingsCategoryPtr& CatetoryA, const ISettingsCategoryPtr& CategoryB)
```

Лямбда AST · строки 111–136

```
110 Захват лямбды — [this]
112 Объявляет — auto GetCategoryPriority = [this](const ISettingsCategoryPtr& Category) { static const FName AdvancedCategoryName("Advanced"); const FName GameSpecificCategoryName = FApp::GetProjectName(); if (const float* Priority = CategorySortPriorities.Find(Category->GetName())) { return *Priority; } else if (Category->GetName() == GameSpecificCategoryName) { return -1.f; } else if (Category->GetName() == AdvancedCategoryName) { return 1.f; } else { return 0.f; } };
135 Возвращает GetCategoryPriority(CatetoryA) < GetCategoryPriority(CategoryB)
```

<a id="sym-961544"></a>

## FSettingsContainer::GetCategories::__anon4ada17c90202::__anon4ada17c90302

Source/Developer/Settings/Private/SettingsContainer.cpp, строка 113 · function

```
FSettingsContainer::GetCategories::__anon4ada17c90202::__anon4ada17c90302(const ISettingsCategoryPtr& Category)
```

Лямбда AST · строки 113–133

```
112 Захват лямбды — [this]
114 Объявляет — static const FName AdvancedCategoryName("Advanced");
115 Объявляет — const FName GameSpecificCategoryName = FApp::GetProjectName();
117 Если (const float* Priority = CategorySortPriorities.Find(Category->GetName()))
119   Возвращает *Priority
121 Иначе
121   Если (Category->GetName() == GameSpecificCategoryName)
123     Возвращает -1.f
125   Иначе
125     Если (Category->GetName() == AdvancedCategoryName)
127       Возвращает 1.f
129     Иначе
131       Возвращает 0.f
```

<a id="sym-961545"></a>

## FSettingsContainer::SetCategorySortPriority

Source/Developer/Settings/Private/SettingsContainer.cpp, строка 141 · function

```
void FSettingsContainer::SetCategorySortPriority(FName CategoryName,float Priority)
```

Передаёт управление CategorySortPriorities.Add с аргументами CategoryName, Priority. Сам вызов записан как отдельная инструкция.

AST · строки 141–144

```
143 Вызывает CategorySortPriorities.Add(CategoryName, Priority)
```

<a id="sym-961546"></a>

## FSettingsContainer::ResetCategorySortPriority

Source/Developer/Settings/Private/SettingsContainer.cpp, строка 146 · function

```
void FSettingsContainer::ResetCategorySortPriority(FName CategoryName)
```

Передаёт управление CategorySortPriorities.Remove с аргументами CategoryName. Сам вызов записан как отдельная инструкция.

AST · строки 146–149

```
148 Вызывает CategorySortPriorities.Remove(CategoryName)
```

<a id="sym-961547"></a>

## FSettingsContainer::FSettingsContainer

Source/Developer/Settings/Private/SettingsContainer.h, строка 25 · prototype

```
FSettingsContainer::FSettingsContainer(const FName & InName)
```

[Разбор связанной реализации](symbols-0962.md#sym-961534)

Комментарий исходника

```
Creates and initializes a new instance.

@param InName The container's name.
```

<a id="sym-961548"></a>

## FSettingsContainer::AddSection

Source/Developer/Settings/Private/SettingsContainer.h, строка 41 · prototype

```
ISettingsSectionPtr FSettingsContainer::AddSection(const FName & CategoryName,const FName & SectionName,const FText & InDisplayName,const FText & InDescription,const TWeakObjectPtr<UObject> & SettingsObject)
```

[Разбор связанной реализации](symbols-0962.md#sym-961535)

Комментарий исходника

```
Adds a settings section to the specified settings category (using a settings object).

If a section with the specified settings objects already exists, the existing section will be replaced.

@param CategoryName The name of the category to add the section to.
@param SectionName The name of the settings section to add.
@param DisplayName The section's localized display name.
@param Description The section's localized description text.
@param SettingsObject The object that holds the section's settings.
@return The added settings section, or nullptr if the category does not exist.
```

<a id="sym-961549"></a>

## FSettingsContainer::AddSection

Source/Developer/Settings/Private/SettingsContainer.h, строка 55 · prototype

```
ISettingsSectionPtr FSettingsContainer::AddSection(const FName & CategoryName,const FName & SectionName,const FText & InDisplayName,const FText & InDescription,const TSharedRef<SWidget> & CustomWidget)
```

[Разбор связанной реализации](symbols-0962.md#sym-961536)

Комментарий исходника

```
Adds a settings section to the specified category (using a custom settings widget).

If a section with the specified settings objects already exists, the existing section will be replaced.

@param CategoryName The name of the category to add the section to.
@param SectionName The name of the settings section to add.
@param DisplayName The section's localized display name.
@param Description The section's localized description text.
@param CustomWidget A custom settings widget.
@return The added settings section, or nullptr if the category does not exist.
```

<a id="sym-961550"></a>

## FSettingsContainer::RemoveSection

Source/Developer/Settings/Private/SettingsContainer.h, строка 63 · prototype

```
void FSettingsContainer::RemoveSection(const FName & CategoryName,const FName & SectionName)
```

[Разбор связанной реализации](symbols-0962.md#sym-961537)

Комментарий исходника

```
Removes a settings section.

@param CategoryName The name of the category that contains the section.
@param SectionName The name of the section to remove.
```

<a id="sym-961551"></a>

## FSettingsContainer::ReinstancingComplete

Source/Developer/Settings/Private/SettingsContainer.h, строка 71 · prototype

```
void FSettingsContainer::ReinstancingComplete(IReload * Reload)
```

[Разбор связанной реализации](symbols-0962.md#sym-961538)

Комментарий исходника

```
Invoked when reinstancing is complete.  Allows for settings objects to update their settings object pointers.

@param Reload The active reload
```

<a id="sym-961552"></a>

## FSettingsContainer::Describe

Source/Developer/Settings/Private/SettingsContainer.h, строка 78 · prototype

```
void FSettingsContainer::Describe(const FText & InDisplayName,const FText & InDescription,const FName & InIconName)
```

[Разбор связанной реализации](symbols-0962.md#sym-961539)

<a id="sym-961553"></a>

## FSettingsContainer::DescribeCategory

Source/Developer/Settings/Private/SettingsContainer.h, строка 79 · prototype

```
void FSettingsContainer::DescribeCategory(const FName & CategoryName,const FText & InDisplayName,const FText & InDescription)
```

[Разбор связанной реализации](symbols-0962.md#sym-961540)

<a id="sym-961554"></a>

## FSettingsContainer::GetCategories

Source/Developer/Settings/Private/SettingsContainer.h, строка 80 · prototype

```
int32 FSettingsContainer::GetCategories(TArray<TSharedPtr<ISettingsCategory>> & OutCategories) const
```

Реализация для этой записи пока не установлена.

<a id="sym-961555"></a>

## FSettingsContainer::GetCategory

Source/Developer/Settings/Private/SettingsContainer.h, строка 82 · function

```
TSharedPtr<ISettingsCategory> FSettingsContainer::GetCategory(const FName & CategoryName) const
```

Возвращает результат Categories.FindRef с аргументами CategoryName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 82–85

```
84 Возвращает Categories.FindRef(CategoryName)
```

<a id="sym-961556"></a>

## FSettingsContainer::GetDescription

Source/Developer/Settings/Private/SettingsContainer.h, строка 87 · function

```
const FText & FSettingsContainer::GetDescription() const
```

Границы Ctags · строки 87–90

```
89 Возвращает Description
```

<a id="sym-961557"></a>

## FSettingsContainer::GetDisplayName

Source/Developer/Settings/Private/SettingsContainer.h, строка 92 · function

```
const FText & FSettingsContainer::GetDisplayName() const
```

Границы Ctags · строки 92–95

```
94 Возвращает DisplayName
```

<a id="sym-961558"></a>

## FSettingsContainer::GetIconName

Source/Developer/Settings/Private/SettingsContainer.h, строка 97 · function

```
const FName & FSettingsContainer::GetIconName() const
```

Границы Ctags · строки 97–100

```
99 Возвращает IconName
```

<a id="sym-961559"></a>

## FSettingsContainer::GetName

Source/Developer/Settings/Private/SettingsContainer.h, строка 102 · function

```
const FName & FSettingsContainer::GetName() const
```

Границы Ctags · строки 102–105

```
104 Возвращает Name
```

<a id="sym-961560"></a>

## FSettingsContainer::OnCategoryModified

Source/Developer/Settings/Private/SettingsContainer.h, строка 107 · function

```
FOnCategoryModified & FSettingsContainer::OnCategoryModified()
```

Границы Ctags · строки 107–110

```
109 Возвращает CategoryModifiedDelegate
```

<a id="sym-961561"></a>

## FSettingsContainer::OnSectionRemoved

Source/Developer/Settings/Private/SettingsContainer.h, строка 112 · function

```
FOnSectionRemoved & FSettingsContainer::OnSectionRemoved()
```

Границы Ctags · строки 112–115

```
114 Возвращает SectionRemovedDelegate
```

<a id="sym-961562"></a>

## FSettingsContainer::SetCategorySortPriority

Source/Developer/Settings/Private/SettingsContainer.h, строка 117 · prototype

```
void FSettingsContainer::SetCategorySortPriority(FName CategoryName,float Priority)
```

[Разбор связанной реализации](symbols-0962.md#sym-961545)

<a id="sym-961563"></a>

## FSettingsContainer::ResetCategorySortPriority

Source/Developer/Settings/Private/SettingsContainer.h, строка 118 · prototype

```
void FSettingsContainer::ResetCategorySortPriority(FName CategoryName)
```

[Разбор связанной реализации](symbols-0962.md#sym-961546)

<a id="sym-961564"></a>

## FSettingsModule::GetContainerNames

Source/Developer/Settings/Private/SettingsModule.cpp, строка 25 · function

```
void FSettingsModule::GetContainerNames(TArray<FName> & OutNames) const
```

Передаёт управление ContainerNamesToContainers.GenerateKeyArray с аргументами OutNames. Сам вызов записан как отдельная инструкция.

AST · строки 25–28

```
27 Вызывает ContainerNamesToContainers.GenerateKeyArray(OutNames)
```

<a id="sym-961565"></a>

## FSettingsModule::GetContainer

Source/Developer/Settings/Private/SettingsModule.cpp, строка 30 · function

```
ISettingsContainerPtr FSettingsModule::GetContainer(const FName & ContainerName)
```

Возвращает результат ContainerNamesToContainers.FindRef с аргументами ContainerName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 30–33

```
32 Возвращает ContainerNamesToContainers.FindRef(ContainerName)
```

<a id="sym-961566"></a>

## FSettingsModule::RegisterSettings

Source/Developer/Settings/Private/SettingsModule.cpp, строка 35 · function

```
ISettingsSectionPtr FSettingsModule::RegisterSettings(const FName & ContainerName,const FName & CategoryName,const FName & SectionName,const FText & DisplayName,const FText & Description,const TWeakObjectPtr<UObject> & SettingsObject)
```

AST · строки 35–38

```
37 Возвращает FindOrAddContainer(ContainerName)->AddSection(CategoryName, SectionName, DisplayName, Description, SettingsObject)
```

<a id="sym-961567"></a>

## FSettingsModule::RegisterSettings

Source/Developer/Settings/Private/SettingsModule.cpp, строка 40 · function

```
ISettingsSectionPtr FSettingsModule::RegisterSettings(const FName & ContainerName,const FName & CategoryName,const FName & SectionName,const FText & DisplayName,const FText & Description,const TSharedRef<SWidget> & CustomWidget)
```

AST · строки 40–43

```
42 Возвращает FindOrAddContainer(ContainerName)->AddSection(CategoryName, SectionName, DisplayName, Description, CustomWidget)
```

<a id="sym-961568"></a>

## FSettingsModule::RegisterViewer

Source/Developer/Settings/Private/SettingsModule.cpp, строка 45 · function

```
void FSettingsModule::RegisterViewer(const FName & ContainerName,ISettingsViewer & SettingsViewer)
```

Передаёт управление ContainerNamesToViewers.Add с аргументами ContainerName, &SettingsViewer. Сам вызов записан как отдельная инструкция.

AST · строки 45–48

```
47 Вызывает ContainerNamesToViewers.Add(ContainerName, &SettingsViewer)
```

<a id="sym-961569"></a>

## FSettingsModule::ShowViewer

Source/Developer/Settings/Private/SettingsModule.cpp, строка 50 · function

```
void FSettingsModule::ShowViewer(const FName & ContainerName,const FName & CategoryName,const FName & SectionName)
```

AST · строки 50–58

```
52 Объявляет — ISettingsViewer** Viewer = ContainerNamesToViewers.Find(ContainerName);
54 Если (Viewer != nullptr)
56   Вызывает (*Viewer)->ShowSettings(CategoryName, SectionName)
```

<a id="sym-961570"></a>

## FSettingsModule::UnregisterViewer

Source/Developer/Settings/Private/SettingsModule.cpp, строка 60 · function

```
void FSettingsModule::UnregisterViewer(const FName & ContainerName)
```

Передаёт управление ContainerNamesToViewers.Remove с аргументами ContainerName. Сам вызов записан как отдельная инструкция.

AST · строки 60–63

```
62 Вызывает ContainerNamesToViewers.Remove(ContainerName)
```

<a id="sym-961571"></a>

## FSettingsModule::UnregisterSettings

Source/Developer/Settings/Private/SettingsModule.cpp, строка 65 · function

```
void FSettingsModule::UnregisterSettings(const FName & ContainerName,const FName & CategoryName,const FName & SectionName)
```

AST · строки 65–73

```
67 Объявляет — TSharedPtr<FSettingsContainer> Container = ContainerNamesToContainers.FindRef(ContainerName);
69 Если (Container.IsValid())
71   Вызывает Container->RemoveSection(CategoryName, SectionName)
```

<a id="sym-961572"></a>

## FSettingsModule::OnContainerAdded

Source/Developer/Settings/Private/SettingsModule.cpp, строка 75 · function

```
FOnContainerAdded & FSettingsModule::OnContainerAdded()
```

Границы Ctags · строки 75–78

```
77 Возвращает ContainerAddedDelegate
```

<a id="sym-961573"></a>

## FSettingsModule::StartupModule

Source/Developer/Settings/Private/SettingsModule.cpp, строка 84 · function

```
void FSettingsModule::StartupModule()
```

AST · строки 84–109

```
87 Объявляет — TSharedRef<FSettingsContainer> EditorSettingsContainer = FindOrAddContainer("Editor");
88 Вызывает EditorSettingsContainer->Describe(LOCTEXT("EditorPreferencesSubMenuLabel", "Editor Preferences"), LOCTEXT("EditorPreferencesSubMenuToolTip", "Configure the behavior and features of this Editor"), NAME_None)
89 Вызывает EditorSettingsContainer->DescribeCategory("General", LOCTEXT("EditorGeneralCategoryName", "General"), LOCTEXT("EditorGeneralCategoryDescription", "General Editor settings"))
90 Вызывает EditorSettingsContainer->DescribeCategory("LevelEditor", LOCTEXT("EditorLevelEditorCategoryName", "Level Editor"), LOCTEXT("EditorLevelEditorCategoryDescription", "Level Editor settings"))
91 Вызывает EditorSettingsContainer->DescribeCategory("ContentEditors", LOCTEXT("EditorContentEditorsCategoryName", "Content Editors"), LOCTEXT("EditorContentEditorsCategoryDescription", "Content editors settings"))
92 Вызывает EditorSettingsContainer->DescribeCategory("Privacy", LOCTEXT("EditorPrivacyCategoryName", "Privacy"), LOCTEXT("EditorPrivacyCategoryDescription", "Privacy settings"))
93 Вызывает EditorSettingsContainer->DescribeCategory("Plugins", LOCTEXT("EditorPluginsCategoryName", "Plugins"), LOCTEXT("EditorPluginsCategoryDescription", "Plugins settings"))
94 Вызывает EditorSettingsContainer->DescribeCategory("Advanced", LOCTEXT("EditorAdvancedCategoryName", "Advanced"), LOCTEXT("EditorAdvancedCategoryDescription", "Advanced editor settings"))
97 Объявляет — TSharedRef<FSettingsContainer> ProjectSettingsContainer = FindOrAddContainer("Project");
98 Вызывает ProjectSettingsContainer->Describe(LOCTEXT("ProjectSettingsSubMenuLabel", "Project Settings"), LOCTEXT("ProjectSettingsSubMenuToolTip", "Change the settings of the currently loaded project"), NAME_None)
99 Вызывает ProjectSettingsContainer->DescribeCategory("Project", LOCTEXT("ProjectProjectCategoryName", "Project"), LOCTEXT("ProjectProjectCategoryDescription", "Project settings"))
100 Вызывает ProjectSettingsContainer->DescribeCategory("Game", LOCTEXT("ProjectGameCategoryName", "Game"), LOCTEXT("ProjectGameCategoryDescription", "Game settings"))
101 Вызывает ProjectSettingsContainer->DescribeCategory("Engine", LOCTEXT("ProjectEngineCategoryName", "Engine"), LOCTEXT("ProjectEngineCategoryDescription", "Project settings specific to the engine"))
102 Вызывает ProjectSettingsContainer->DescribeCategory("Editor", LOCTEXT("ProjectEditorCategoryName", "Editor"), LOCTEXT("ProjectEditorCategoryDescription", "Project settings specific to the editor"))
103 Вызывает ProjectSettingsContainer->DescribeCategory("Platforms", LOCTEXT("ProjectPlatformsCategoryName", "Platforms"), LOCTEXT("ProjectPlatformsCategoryDescription", "Platform settings"))
104 Вызывает ProjectSettingsContainer->DescribeCategory("Plugins", LOCTEXT("ProjectPluginsCategoryName", "Plugins"), LOCTEXT("ProjectPluginsCategoryDescription", "Plugins settings"))
106 Ветка препроцессора — #if WITH_RELOAD
107   Записывает в OnReloadHandle значение FCoreUObjectDelegates::ReloadReinstancingCompleteDelegate.AddLambda([this] { ReinstancingComplete(); })
```

<a id="sym-961574"></a>

## FSettingsModule::StartupModule::__anonf1de5cec0102

Source/Developer/Settings/Private/SettingsModule.cpp, строка 107 · function

```
FSettingsModule::StartupModule::__anonf1de5cec0102
```

Лямбда AST · строки 107–107

```
107 Захват лямбды — [this]
107 Вызывает ReinstancingComplete()
```

<a id="sym-961575"></a>

## FSettingsModule::ShutdownModule

Source/Developer/Settings/Private/SettingsModule.cpp, строка 111 · function

```
void FSettingsModule::ShutdownModule()
```

AST · строки 111–117

```
113 Ветка препроцессора — #if WITH_RELOAD
114   Вызывает FCoreUObjectDelegates::ReloadReinstancingCompleteDelegate.Remove(OnReloadHandle)
115   Вызывает OnReloadHandle.Reset()
```

<a id="sym-961576"></a>

## FSettingsModule::FindOrAddContainer

Source/Developer/Settings/Private/SettingsModule.cpp, строка 127 · function

```
TSharedRef<FSettingsContainer> FSettingsModule::FindOrAddContainer(const FName & ContainerName)
```

AST · строки 127–139

```
129 Объявляет — TSharedPtr<FSettingsContainer>& Container = ContainerNamesToContainers.FindOrAdd(ContainerName);
131 Если (!Container.IsValid())
133   Записывает в Container значение MakeShareable(new FSettingsContainer(ContainerName))
135   Вызывает ContainerAddedDelegate.Broadcast(ContainerName)
138 Возвращает Container.ToSharedRef()
```

<a id="sym-961577"></a>

## FSettingsModule::ReinstancingComplete

Source/Developer/Settings/Private/SettingsModule.cpp, строка 142 · function

```
void FSettingsModule::ReinstancingComplete()
```

AST · строки 142–152

```
144 Объявляет — IReload* Reload = GetActiveReloadInterface();
145 Если (Reload != nullptr)
147   Перебор — for (TTuple <FName, TSharedPtr<FSettingsContainer> >& ContainerPair : ContainerNamesToContainers)
149     Вызывает ContainerPair.Value->ReinstancingComplete(Reload)
```

<a id="sym-961578"></a>

## IMPLEMENT_MODULE

Source/Developer/Settings/Private/SettingsModule.cpp, строка 179 · prototype

```
IMPLEMENT_MODULE(FSettingsModule,Settings)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-961579"></a>

## FSettingsSection::FSettingsSection

Source/Developer/Settings/Private/SettingsSection.cpp, строка 16 · function

```
FSettingsSection::FSettingsSection(const ISettingsCategoryRef & InCategory,const FName & InName,const FText & InDisplayName,const FText & InDescription,const TWeakObjectPtr<UObject> & InSettingsObject)
```

AST · строки 16–22

```
17 Инициализирует — : Category(InCategory) , Description(InDescription) , DisplayName(InDisplayName) , Name(InName) , SettingsObject(InSettingsObject)
22 Пустое тело функции.
```

<a id="sym-961580"></a>

## FSettingsSection::FSettingsSection

Source/Developer/Settings/Private/SettingsSection.cpp, строка 25 · function

```
FSettingsSection::FSettingsSection(const ISettingsCategoryRef & InCategory,const FName & InName,const FText & InDisplayName,const FText & InDescription,const TSharedRef<SWidget> & InCustomWidget)
```

AST · строки 25–31

```
26 Инициализирует — : Category(InCategory) , CustomWidget(InCustomWidget) , Description(InDescription) , DisplayName(InDisplayName) , Name(InName)
31 Пустое тело функции.
```

<a id="sym-961581"></a>

## FSettingsSection::ReinstancingComplete

Source/Developer/Settings/Private/SettingsSection.cpp, строка 34 · function

```
void FSettingsSection::ReinstancingComplete(IReload * Reload)
```

AST · строки 34–37

```
36 Записывает в SettingsObject значение Reload->GetReinstancedCDO(SettingsObject.Get(true))
```

<a id="sym-961582"></a>

## FSettingsSection::CanEdit

Source/Developer/Settings/Private/SettingsSection.cpp, строка 43 · function

```
bool FSettingsSection::CanEdit() const
```

AST · строки 43–51

```
45 Если (CanEditDelegate.IsBound())
47   Возвращает CanEditDelegate.Execute()
50 Возвращает true
```

<a id="sym-961583"></a>

## FSettingsSection::CanExport

Source/Developer/Settings/Private/SettingsSection.cpp, строка 54 · function

```
bool FSettingsSection::CanExport() const
```

AST · строки 54–57

```
56 Возвращает (ExportDelegate.IsBound() || (SettingsObject.IsValid() && SettingsObject->GetClass()->HasAnyClassFlags(CLASS_Config)))
```

<a id="sym-961584"></a>

## FSettingsSection::CanImport

Source/Developer/Settings/Private/SettingsSection.cpp, строка 60 · function

```
bool FSettingsSection::CanImport() const
```

AST · строки 60–63

```
62 Возвращает (ImportDelegate.IsBound() || (SettingsObject.IsValid() && SettingsObject->GetClass()->HasAnyClassFlags(CLASS_Config)))
```

<a id="sym-961585"></a>

## FSettingsSection::CanResetDefaults

Source/Developer/Settings/Private/SettingsSection.cpp, строка 66 · function

```
bool FSettingsSection::CanResetDefaults() const
```

AST · строки 66–69

```
68 Возвращает (ResetDefaultsDelegate.IsBound() || (SettingsObject.IsValid() && SettingsObject->GetClass()->HasAnyClassFlags(CLASS_Config) && !SettingsObject->GetClass()->HasAnyClassFlags(CLASS_DefaultConfig | CLASS_GlobalUserConfig | CLASS_ProjectUserConfig)))
```

<a id="sym-961586"></a>

## FSettingsSection::CanSave

Source/Developer/Settings/Private/SettingsSection.cpp, строка 72 · function

```
bool FSettingsSection::CanSave() const
```

AST · строки 72–75

```
74 Возвращает (SaveDelegate.IsBound() || (SettingsObject.IsValid() && SettingsObject->GetClass()->HasAnyClassFlags(CLASS_Config)))
```

<a id="sym-961587"></a>

## FSettingsSection::CanSaveDefaults

Source/Developer/Settings/Private/SettingsSection.cpp, строка 78 · function

```
bool FSettingsSection::CanSaveDefaults() const
```

AST · строки 78–81

```
80 Возвращает (SaveDefaultsDelegate.IsBound() || (SettingsObject.IsValid() && SettingsObject->GetClass()->HasAnyClassFlags(CLASS_Config) && !SettingsObject->GetClass()->HasAnyClassFlags(CLASS_DefaultConfig | CLASS_GlobalUserConfig | CLASS_ProjectUserConfig)))
```

<a id="sym-961588"></a>

## FSettingsSection::Export

Source/Developer/Settings/Private/SettingsSection.cpp, строка 84 · function

```
bool FSettingsSection::Export(const FString & Filename)
```

AST · строки 84–99

```
86 Если (ExportDelegate.IsBound())
88   Возвращает ExportDelegate.Execute(Filename)
91 Если (SettingsObject.IsValid())
93   Вызывает SettingsObject->SaveConfig(CPF_Config, *Filename)
95   Возвращает true
98 Возвращает false
```

<a id="sym-961589"></a>

## FSettingsSection::GetCategory

Source/Developer/Settings/Private/SettingsSection.cpp, строка 102 · function

```
TWeakPtr<ISettingsCategory> FSettingsSection::GetCategory()
```

AST · строки 102–105

```
104 Возвращает Category
```

<a id="sym-961590"></a>

## FSettingsSection::GetCustomWidget

Source/Developer/Settings/Private/SettingsSection.cpp, строка 108 · function

```
TWeakPtr<SWidget> FSettingsSection::GetCustomWidget() const
```

AST · строки 108–111

```
110 Возвращает CustomWidget
```

<a id="sym-961591"></a>

## FSettingsSection::GetDescription

Source/Developer/Settings/Private/SettingsSection.cpp, строка 114 · function

```
const FText & FSettingsSection::GetDescription() const
```

Границы Ctags · строки 114–117

```
116 Возвращает Description
```

<a id="sym-961592"></a>

## FSettingsSection::GetDisplayName

Source/Developer/Settings/Private/SettingsSection.cpp, строка 120 · function

```
const FText & FSettingsSection::GetDisplayName() const
```

Границы Ctags · строки 120–123

```
122 Возвращает DisplayName
```

<a id="sym-961593"></a>

## FSettingsSection::GetName

Source/Developer/Settings/Private/SettingsSection.cpp, строка 126 · function

```
const FName & FSettingsSection::GetName() const
```

Границы Ctags · строки 126–129

```
128 Возвращает Name
```

<a id="sym-961594"></a>

## FSettingsSection::GetSettingsObject

Source/Developer/Settings/Private/SettingsSection.cpp, строка 132 · function

```
TWeakObjectPtr<UObject> FSettingsSection::GetSettingsObject() const
```

AST · строки 132–135

```
134 Возвращает SettingsObject
```

<a id="sym-961595"></a>

## FSettingsSection::GetStatus

Source/Developer/Settings/Private/SettingsSection.cpp, строка 138 · function

```
FText FSettingsSection::GetStatus() const
```

AST · строки 138–146

```
140 Если (StatusDelegate.IsBound())
142   Возвращает StatusDelegate.Execute()
145 Возвращает FText::GetEmpty()
```

<a id="sym-961596"></a>

## FSettingsSection::HasDefaultSettingsObject

Source/Developer/Settings/Private/SettingsSection.cpp, строка 149 · function

```
bool FSettingsSection::HasDefaultSettingsObject()
```

AST · строки 149–158

```
151 Если (!SettingsObject.IsValid())
153   Возвращает false
157 Возвращает SettingsObject->GetClass()->HasAnyClassFlags(CLASS_DefaultConfig)
```

<a id="sym-961597"></a>

## FSettingsSection::Import

Source/Developer/Settings/Private/SettingsSection.cpp, строка 161 · function

```
bool FSettingsSection::Import(const FString & Filename)
```

AST · строки 161–176

```
163 Если (ImportDelegate.IsBound())
165   Возвращает ImportDelegate.Execute(Filename)
168 Если (SettingsObject.IsValid())
170   Вызывает SettingsObject->LoadConfig(SettingsObject->GetClass(), *Filename, UE::LCPF_PropagateToInstances)
172   Возвращает true
175 Возвращает false
```

<a id="sym-961598"></a>

## FSettingsSection::ResetDefaults

Source/Developer/Settings/Private/SettingsSection.cpp, строка 178 · function

```
bool FSettingsSection::ResetDefaults()
```

AST · строки 178–243

```
180 Если (ResetDefaultsDelegate.IsBound())
182   Возвращает ResetDefaultsDelegate.Execute()
185 Если (SettingsObject.IsValid() && SettingsObject->GetClass()->HasAnyClassFlags(CLASS_Config) && !SettingsObject->GetClass()->HasAnyClassFlags(CLASS_DefaultConfig | CLASS_GlobalUserConfig | CLASS_ProjectUserConfig))
187   Объявляет — UClass* SettingsClass = SettingsObject->GetClass();
188   Объявляет — const FString ConfigName = SettingsClass->GetConfigName();
192   Вызывает GConfig->EmptySection(*SettingsClass->GetPathName(), ConfigName)
193   Вызывает GConfig->Flush(false)
196   Вызывает FConfigContext::ForceReloadIntoGConfig().Load(*FPaths::GetBaseFilename(ConfigName))
199   Объявляет — UObject* TempDefaultObject;
201   Объявляет — UClass* ParentClass = SettingsClass->GetSuperClass();
202   Объявляет — UObject* ParentDefaultObject = nullptr;
203   Если (ParentClass)
205     Вызывает UObjectForceRegistration(ParentClass)
206     Записывает в ParentDefaultObject значение ParentClass->GetDefaultObject()
207     Вызывает check(GConfig)
209   Записывает в TempDefaultObject значение StaticAllocateObject(SettingsClass, GetTransientPackage(), NAME_None, RF_ClassDefaultObject)
210   Вызывает check(SettingsObject.Get() != TempDefaultObject)
212   Объявляет — EObjectInitializerOptions InitOptions = EObjectInitializerOptions::None;
213   Если (!SettingsClass->HasAnyClassFlags(CLASS_Native | CLASS_Intrinsic))
216     Обновляет InitOptions операцией |= с EObjectInitializerOptions::InitializeProperties
218   Вызывает (*SettingsClass->ClassConstructor)(FObjectInitializer(TempDefaultObject, ParentDefaultObject, InitOptions))
219   Вызывает TempDefaultObject->Rename(nullptr, nullptr, REN_DoNotDirty | REN_DontCreateRedirectors | REN_NonTransactional)
223   Цикл — for (const FProperty* Property = SettingsClass->PropertyLink; Property; Property = Property->PropertyLinkNext)
225     Если (!Property->HasAnyPropertyFlags(CPF_Config | CPF_GlobalConfig))
227       Переходит к следующей итерации — continue;
230     Вызывает Property->CopyCompleteValue_InContainer(SettingsObject.Get(), TempDefaultObject)
233   Вызывает TempDefaultObject->MarkAsGarbage()
234   Записывает в TempDefaultObject значение nullptr
237   Вызывает SettingsObject->ReloadConfig(nullptr, nullptr, UE::LCPF_PropagateToInstances|UE::LCPF_PropagateToChildDefaultObjects)
239   Возвращает true
242 Возвращает false
```

<a id="sym-961599"></a>

## FSettingsSection::NotifySectionOnPropertyModified

Source/Developer/Settings/Private/SettingsSection.cpp, строка 245 · function

```
bool FSettingsSection::NotifySectionOnPropertyModified()
```

AST · строки 245–255

```
247 Объявляет — bool bShouldSaveChanges = true;
249 Если (ModifiedDelegate.IsBound())
252   Записывает в bShouldSaveChanges значение ModifiedDelegate.Execute()
254 Возвращает bShouldSaveChanges
```

<a id="sym-961600"></a>

## FSettingsSection::Save

Source/Developer/Settings/Private/SettingsSection.cpp, строка 257 · function

```
bool FSettingsSection::Save()
```

AST · строки 257–292

```
259 Если (ModifiedDelegate.IsBound() && !ModifiedDelegate.Execute())
261   Возвращает false
264 Если (SaveDelegate.IsBound())
266   Возвращает SaveDelegate.Execute()
269 Если (SettingsObject.IsValid())
271   Если (SettingsObject->GetClass()->HasAnyClassFlags(CLASS_DefaultConfig))
273     Вызывает SettingsObject->TryUpdateDefaultConfigFile()
275   Иначе
275     Если (SettingsObject->GetClass()->HasAnyClassFlags(CLASS_GlobalUserConfig))
277       Вызывает SettingsObject->UpdateGlobalUserConfigFile()
279     Иначе
279       Если (SettingsObject->GetClass()->HasAnyClassFlags(CLASS_ProjectUserConfig))
281         Вызывает SettingsObject->UpdateProjectUserConfigFile()
283       Иначе
285         Вызывает SettingsObject->SaveConfig()
288   Возвращает true
291 Возвращает false
```

<a id="sym-961601"></a>

## FSettingsSection::SaveDefaults

Source/Developer/Settings/Private/SettingsSection.cpp, строка 295 · function

```
bool FSettingsSection::SaveDefaults()
```

AST · строки 295–311

```
297 Если (SaveDefaultsDelegate.IsBound())
299   Возвращает SaveDefaultsDelegate.Execute()
302 Если (SettingsObject.IsValid())
304   Вызывает SettingsObject->TryUpdateDefaultConfigFile()
305   Вызывает SettingsObject->ReloadConfig(nullptr, nullptr, UE::LCPF_PropagateToInstances)
307   Возвращает true
310 Возвращает false
```

<a id="sym-961602"></a>

## FSettingsSection::Select

Source/Developer/Settings/Private/SettingsSection.cpp, строка 313 · function

```
void FSettingsSection::Select()
```

AST · строки 313–319

```
315 Если (SelectDelegate.IsBound())
317   Вызывает SelectDelegate.Execute()
```

<a id="sym-961603"></a>

## FSettingsSection::FSettingsSection

Source/Developer/Settings/Private/SettingsSection.h, строка 30 · prototype

```
FSettingsSection::FSettingsSection(const ISettingsCategoryRef & InCategory,const FName & InName,const FText & InDisplayName,const FText & InDescription,const TWeakObjectPtr<UObject> & InSettingsObject)
```

[Разбор связанной реализации](symbols-0962.md#sym-961579)

Комментарий исходника

```
Creates and initializes a new settings section from the given settings object.

@param InCategory The settings category that owns this section.
@param InName The setting section's name.
@param InDisplayName The section's localized display name.
@param InDescription The section's localized description text.
@param InSettingsObject The object that holds the settings for this section.
```

<a id="sym-961604"></a>

## FSettingsSection::FSettingsSection

Source/Developer/Settings/Private/SettingsSection.h, строка 41 · prototype

```
FSettingsSection::FSettingsSection(const ISettingsCategoryRef & InCategory,const FName & InName,const FText & InDisplayName,const FText & InDescription,const TSharedRef<SWidget> & InCustomWidget)
```

[Разбор связанной реализации](symbols-0962.md#sym-961580)

Комментарий исходника

```
Creates and initializes a new settings section from the given custom settings widget.

@param InCategory The settings category that owns this section.
@param InName The setting section's name.
@param InDisplayName The section's localized display name.
@param InDescription The section's localized description text.
@param InCustomWidget A custom settings widget.
```

<a id="sym-961605"></a>

## FSettingsSection::ReinstancingComplete

Source/Developer/Settings/Private/SettingsSection.h, строка 49 · prototype

```
void FSettingsSection::ReinstancingComplete(IReload * Reload)
```

[Разбор связанной реализации](symbols-0962.md#sym-961581)

Комментарий исходника

```
Invoked when reinstancing is complete.  Allows for settings objects to update their settings object pointers.

@param Reload The active reload
```

<a id="sym-961606"></a>

## FSettingsSection::CanEdit

Source/Developer/Settings/Private/SettingsSection.h, строка 56 · prototype

```
bool FSettingsSection::CanEdit() const
```

[Разбор связанной реализации](symbols-0962.md#sym-961582)

<a id="sym-961607"></a>

## FSettingsSection::CanExport

Source/Developer/Settings/Private/SettingsSection.h, строка 57 · prototype

```
bool FSettingsSection::CanExport() const
```

[Разбор связанной реализации](symbols-0962.md#sym-961583)

<a id="sym-961608"></a>

## FSettingsSection::CanImport

Source/Developer/Settings/Private/SettingsSection.h, строка 58 · prototype

```
bool FSettingsSection::CanImport() const
```

[Разбор связанной реализации](symbols-0962.md#sym-961584)

<a id="sym-961609"></a>

## FSettingsSection::CanResetDefaults

Source/Developer/Settings/Private/SettingsSection.h, строка 59 · prototype

```
bool FSettingsSection::CanResetDefaults() const
```

[Разбор связанной реализации](symbols-0962.md#sym-961585)

<a id="sym-961610"></a>

## FSettingsSection::CanSave

Source/Developer/Settings/Private/SettingsSection.h, строка 60 · prototype

```
bool FSettingsSection::CanSave() const
```

[Разбор связанной реализации](symbols-0962.md#sym-961586)

<a id="sym-961611"></a>

## FSettingsSection::CanSaveDefaults

Source/Developer/Settings/Private/SettingsSection.h, строка 61 · prototype

```
bool FSettingsSection::CanSaveDefaults() const
```

[Разбор связанной реализации](symbols-0962.md#sym-961587)

<a id="sym-961612"></a>

## FSettingsSection::Export

Source/Developer/Settings/Private/SettingsSection.h, строка 62 · prototype

```
bool FSettingsSection::Export(const FString & Filename)
```

[Разбор связанной реализации](symbols-0962.md#sym-961588)

<a id="sym-961613"></a>

## FSettingsSection::GetCategory

Source/Developer/Settings/Private/SettingsSection.h, строка 63 · prototype

```
TWeakPtr<ISettingsCategory> FSettingsSection::GetCategory()
```

[Разбор связанной реализации](symbols-0962.md#sym-961589)

<a id="sym-961614"></a>

## FSettingsSection::GetCustomWidget

Source/Developer/Settings/Private/SettingsSection.h, строка 64 · prototype

```
TWeakPtr<SWidget> FSettingsSection::GetCustomWidget() const
```

[Разбор связанной реализации](symbols-0962.md#sym-961590)

<a id="sym-961615"></a>

## FSettingsSection::GetDescription

Source/Developer/Settings/Private/SettingsSection.h, строка 65 · prototype

```
const FText & FSettingsSection::GetDescription() const
```

[Разбор связанной реализации](symbols-0962.md#sym-961591)

<a id="sym-961616"></a>

## FSettingsSection::GetDisplayName

Source/Developer/Settings/Private/SettingsSection.h, строка 66 · prototype

```
const FText & FSettingsSection::GetDisplayName() const
```

[Разбор связанной реализации](symbols-0962.md#sym-961592)

<a id="sym-961617"></a>

## FSettingsSection::GetName

Source/Developer/Settings/Private/SettingsSection.h, строка 67 · prototype

```
const FName & FSettingsSection::GetName() const
```

[Разбор связанной реализации](symbols-0962.md#sym-961593)

<a id="sym-961618"></a>

## FSettingsSection::GetSettingsObject

Source/Developer/Settings/Private/SettingsSection.h, строка 68 · prototype

```
TWeakObjectPtr<UObject> FSettingsSection::GetSettingsObject() const
```

[Разбор связанной реализации](symbols-0962.md#sym-961594)

<a id="sym-961619"></a>

## FSettingsSection::GetStatus

Source/Developer/Settings/Private/SettingsSection.h, строка 69 · prototype

```
FText FSettingsSection::GetStatus() const
```

[Разбор связанной реализации](symbols-0962.md#sym-961595)

<a id="sym-961620"></a>

## FSettingsSection::HasDefaultSettingsObject

Source/Developer/Settings/Private/SettingsSection.h, строка 70 · prototype

```
bool FSettingsSection::HasDefaultSettingsObject()
```

[Разбор связанной реализации](symbols-0962.md#sym-961596)

<a id="sym-961621"></a>

## FSettingsSection::Import

Source/Developer/Settings/Private/SettingsSection.h, строка 71 · prototype

```
bool FSettingsSection::Import(const FString & Filename)
```

[Разбор связанной реализации](symbols-0962.md#sym-961597)

<a id="sym-961622"></a>

## FSettingsSection::OnCanEdit

Source/Developer/Settings/Private/SettingsSection.h, строка 73 · function

```
FOnCanEdit & FSettingsSection::OnCanEdit()
```

Границы Ctags · строки 73–76

```
75 Возвращает CanEditDelegate
```

<a id="sym-961623"></a>

## FSettingsSection::OnExport

Source/Developer/Settings/Private/SettingsSection.h, строка 78 · function

```
FOnExport & FSettingsSection::OnExport()
```

Границы Ctags · строки 78–81

```
80 Возвращает ExportDelegate
```

<a id="sym-961624"></a>

## FSettingsSection::OnImport

Source/Developer/Settings/Private/SettingsSection.h, строка 83 · function

```
FOnImport & FSettingsSection::OnImport()
```

Границы Ctags · строки 83–86

```
85 Возвращает ImportDelegate
```

<a id="sym-961625"></a>

## FSettingsSection::OnModified

Source/Developer/Settings/Private/SettingsSection.h, строка 88 · function

```
FOnModified & FSettingsSection::OnModified()
```

Границы Ctags · строки 88–91

```
90 Возвращает ModifiedDelegate
```

<a id="sym-961626"></a>

## FSettingsSection::OnResetDefaults

Source/Developer/Settings/Private/SettingsSection.h, строка 93 · function

```
FOnResetDefaults & FSettingsSection::OnResetDefaults()
```

Границы Ctags · строки 93–96

```
95 Возвращает ResetDefaultsDelegate
```

<a id="sym-961627"></a>

## FSettingsSection::OnSave

Source/Developer/Settings/Private/SettingsSection.h, строка 98 · function

```
FOnSave & FSettingsSection::OnSave()
```

Границы Ctags · строки 98–101

```
100 Возвращает SaveDelegate
```

<a id="sym-961628"></a>

## FSettingsSection::OnSaveDefaults

Source/Developer/Settings/Private/SettingsSection.h, строка 103 · function

```
FOnSaveDefaults & FSettingsSection::OnSaveDefaults()
```

Границы Ctags · строки 103–106

```
105 Возвращает SaveDefaultsDelegate
```

<a id="sym-961629"></a>

## FSettingsSection::OnStatus

Source/Developer/Settings/Private/SettingsSection.h, строка 108 · function

```
FOnStatus & FSettingsSection::OnStatus()
```

Границы Ctags · строки 108–111

```
110 Возвращает StatusDelegate
```

<a id="sym-961630"></a>

## FSettingsSection::OnSelect

Source/Developer/Settings/Private/SettingsSection.h, строка 113 · function

```
FOnSelect & FSettingsSection::OnSelect()
```

Границы Ctags · строки 113–116

```
115 Возвращает SelectDelegate
```

<a id="sym-961631"></a>

## FSettingsSection::ResetDefaults

Source/Developer/Settings/Private/SettingsSection.h, строка 118 · prototype

```
bool FSettingsSection::ResetDefaults()
```

[Разбор связанной реализации](symbols-0962.md#sym-961598)

<a id="sym-961632"></a>

## FSettingsSection::NotifySectionOnPropertyModified

Source/Developer/Settings/Private/SettingsSection.h, строка 119 · prototype

```
bool FSettingsSection::NotifySectionOnPropertyModified()
```

[Разбор связанной реализации](symbols-0962.md#sym-961599)

<a id="sym-961633"></a>

## FSettingsSection::Save

Source/Developer/Settings/Private/SettingsSection.h, строка 120 · prototype

```
bool FSettingsSection::Save()
```

[Разбор связанной реализации](symbols-0962.md#sym-961600)

<a id="sym-961634"></a>

## FSettingsSection::SaveDefaults

Source/Developer/Settings/Private/SettingsSection.h, строка 121 · prototype

```
bool FSettingsSection::SaveDefaults()
```

[Разбор связанной реализации](symbols-0962.md#sym-961601)

<a id="sym-961635"></a>

## FSettingsSection::Select

Source/Developer/Settings/Private/SettingsSection.h, строка 123 · prototype

```
void FSettingsSection::Select()
```

[Разбор связанной реализации](symbols-0962.md#sym-961602)

<a id="sym-961636"></a>

## ISettingsCategory::GetDescription

Source/Developer/Settings/Public/ISettingsCategory.h, строка 25 · prototype

```
const FText & ISettingsCategory::GetDescription() const
```

Явное объявление · строки 25–25

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-961637"></a>

## ISettingsCategory::GetDisplayName

Source/Developer/Settings/Public/ISettingsCategory.h, строка 32 · prototype

```
const FText & ISettingsCategory::GetDisplayName() const
```

Явное объявление · строки 32–32

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-961638"></a>

## ISettingsCategory::GetSection

Source/Developer/Settings/Public/ISettingsCategory.h, строка 40 · prototype

```
TSharedPtr<ISettingsSection> ISettingsCategory::GetSection(const FName & SectionName,bool bIgnoreVisibility=false) const
```

Явное объявление · строки 40–40

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-961639"></a>

## ISettingsCategory::GetSections

Source/Developer/Settings/Public/ISettingsCategory.h, строка 48 · prototype

```
int32 ISettingsCategory::GetSections(TArray<TSharedPtr<ISettingsSection>> & OutSections,bool bIgnoreVisibility=false) const
```

Явное объявление · строки 48–48

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-961640"></a>

## ISettingsCategory::GetName

Source/Developer/Settings/Public/ISettingsCategory.h, строка 55 · prototype

```
const FName & ISettingsCategory::GetName() const
```

Явное объявление · строки 55–55

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-961641"></a>

## ISettingsCategory::GetSectionVisibilityPermissionList

Source/Developer/Settings/Public/ISettingsCategory.h, строка 57 · prototype

```
class:FNamePermissionList * ISettingsCategory::GetSectionVisibilityPermissionList()
```

Явное объявление · строки 57–57

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-961642"></a>

## ISettingsCategory::~ISettingsCategory

Source/Developer/Settings/Public/ISettingsCategory.h, строка 62 · prototype

```
ISettingsCategory::~ISettingsCategory()
```

Явное объявление · строки 62–62

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-961643"></a>

## ISettingsContainer::Describe

Source/Developer/Settings/Public/ISettingsContainer.h, строка 28 · prototype

```
void ISettingsContainer::Describe(const FText & InDisplayName,const FText & InDescription,const FName & InIconName)
```

Явное объявление · строки 28–28

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-961644"></a>

## ISettingsContainer::DescribeCategory

Source/Developer/Settings/Public/ISettingsContainer.h, строка 37 · prototype

```
void ISettingsContainer::DescribeCategory(const FName & CategoryName,const FText & DisplayName,const FText & Description)
```

Явное объявление · строки 37–37

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-961645"></a>

## ISettingsContainer::GetCategories

Source/Developer/Settings/Public/ISettingsContainer.h, строка 45 · prototype

```
int32 ISettingsContainer::GetCategories(TArray<TSharedPtr<ISettingsCategory>> & OutCategories) const
```

Явное объявление · строки 45–45

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-961646"></a>

## ISettingsContainer::GetCategory

Source/Developer/Settings/Public/ISettingsContainer.h, строка 52 · prototype

```
TSharedPtr<ISettingsCategory> ISettingsContainer::GetCategory(const FName & CategoryName) const
```

Явное объявление · строки 52–52

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-961647"></a>

## ISettingsContainer::GetDescription

Source/Developer/Settings/Public/ISettingsContainer.h, строка 59 · prototype

```
const FText & ISettingsContainer::GetDescription() const
```

Явное объявление · строки 59–59

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-961648"></a>

## ISettingsContainer::GetDisplayName

Source/Developer/Settings/Public/ISettingsContainer.h, строка 66 · prototype

```
const FText & ISettingsContainer::GetDisplayName() const
```

Явное объявление · строки 66–66

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-961649"></a>

## ISettingsContainer::GetIconName

Source/Developer/Settings/Public/ISettingsContainer.h, строка 73 · prototype

```
const FName & ISettingsContainer::GetIconName() const
```

Явное объявление · строки 73–73

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-961650"></a>

## ISettingsContainer::GetName

Source/Developer/Settings/Public/ISettingsContainer.h, строка 80 · prototype

```
const FName & ISettingsContainer::GetName() const
```

Явное объявление · строки 80–80

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-961651"></a>

## ISettingsContainer::SetCategorySortPriority

Source/Developer/Settings/Public/ISettingsContainer.h, строка 92 · prototype

```
void ISettingsContainer::SetCategorySortPriority(FName CategoryName,float Priority)
```

Явное объявление · строки 92–92

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-961652"></a>

## ISettingsContainer::ResetCategorySortPriority

Source/Developer/Settings/Public/ISettingsContainer.h, строка 99 · prototype

```
void ISettingsContainer::ResetCategorySortPriority(FName CategoryName)
```

Явное объявление · строки 99–99

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-961653"></a>

## ISettingsContainer::DECLARE_MULTICAST_DELEGATE_OneParam

Source/Developer/Settings/Public/ISettingsContainer.h, строка 108 · prototype

```
ISettingsContainer::DECLARE_MULTICAST_DELEGATE_OneParam(FOnCategoryModified,const FName &)
```

Явное объявление · строки 108–108

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnCategoryModified,const FName &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-961654"></a>

## ISettingsContainer::DECLARE_MULTICAST_DELEGATE_OneParam

Source/Developer/Settings/Public/ISettingsContainer.h, строка 116 · prototype

```
ISettingsContainer::DECLARE_MULTICAST_DELEGATE_OneParam(FOnSectionRemoved,const TSharedRef<ISettingsSection> &)
```

Явное объявление · строки 116–116

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnSectionRemoved,const TSharedRef<ISettingsSection> &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-961655"></a>

## ISettingsContainer::~ISettingsContainer

Source/Developer/Settings/Public/ISettingsContainer.h, строка 122 · prototype

```
ISettingsContainer::~ISettingsContainer()
```

Явное объявление · строки 122–122

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-961656"></a>

## ISettingsModule::GetContainerNames

Source/Developer/Settings/Public/ISettingsModule.h, строка 26 · prototype

```
void ISettingsModule::GetContainerNames(TArray<FName> & OutNames) const
```

Явное объявление · строки 26–26

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-961657"></a>

## ISettingsModule::GetContainer

Source/Developer/Settings/Public/ISettingsModule.h, строка 34 · prototype

```
TSharedPtr<ISettingsContainer> ISettingsModule::GetContainer(const FName & ContainerName)
```

Явное объявление · строки 34–34

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-961658"></a>

## ISettingsModule::RegisterSettings

Source/Developer/Settings/Public/ISettingsModule.h, строка 49 · prototype

```
TSharedPtr<ISettingsSection> ISettingsModule::RegisterSettings(const FName & ContainerName,const FName & CategoryName,const FName & SectionName,const FText & DisplayName,const FText & Description,const TWeakObjectPtr<UObject> & SettingsObject)
```

Явное объявление · строки 49–49

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-961659"></a>

## ISettingsModule::RegisterSettings

Source/Developer/Settings/Public/ISettingsModule.h, строка 64 · prototype

```
TSharedPtr<ISettingsSection> ISettingsModule::RegisterSettings(const FName & ContainerName,const FName & CategoryName,const FName & SectionName,const FText & DisplayName,const FText & Description,const TSharedRef<SWidget> & CustomWidget)
```

Явное объявление · строки 64–64

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-961660"></a>

## ISettingsModule::RegisterViewer

Source/Developer/Settings/Public/ISettingsModule.h, строка 72 · prototype

```
void ISettingsModule::RegisterViewer(const FName & ContainerName,ISettingsViewer & SettingsViewer)
```

Явное объявление · строки 72–72

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-961661"></a>

## ISettingsModule::ShowViewer

Source/Developer/Settings/Public/ISettingsModule.h, строка 81 · prototype

```
void ISettingsModule::ShowViewer(const FName & ContainerName,const FName & CategoryName,const FName & SectionName)
```

Явное объявление · строки 81–81

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-961662"></a>

## ISettingsModule::UnregisterSettings

Source/Developer/Settings/Public/ISettingsModule.h, строка 90 · prototype

```
void ISettingsModule::UnregisterSettings(const FName & ContainerName,const FName & CategoryName,const FName & SectionName)
```

Явное объявление · строки 90–90

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-961663"></a>

## ISettingsModule::UnregisterViewer

Source/Developer/Settings/Public/ISettingsModule.h, строка 97 · prototype

```
void ISettingsModule::UnregisterViewer(const FName & ContainerName)
```

Явное объявление · строки 97–97

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-961664"></a>

## ISettingsModule::DECLARE_MULTICAST_DELEGATE_OneParam

Source/Developer/Settings/Public/ISettingsModule.h, строка 106 · prototype

```
ISettingsModule::DECLARE_MULTICAST_DELEGATE_OneParam(FOnContainerAdded,const FName &)
```

Явное объявление · строки 106–106

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnContainerAdded,const FName &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-961665"></a>

## ISettingsModule::~ISettingsModule

Source/Developer/Settings/Public/ISettingsModule.h, строка 112 · prototype

```
ISettingsModule::~ISettingsModule()
```

Явное объявление · строки 112–112

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-961666"></a>

## ISettingsSection::CanEdit

Source/Developer/Settings/Public/ISettingsSection.h, строка 27 · prototype

```
bool ISettingsSection::CanEdit() const
```

Явное объявление · строки 27–27

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-961667"></a>

## ISettingsSection::CanExport

Source/Developer/Settings/Public/ISettingsSection.h, строка 34 · prototype

```
bool ISettingsSection::CanExport() const
```

Явное объявление · строки 34–34

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-961668"></a>

## ISettingsSection::CanImport

Source/Developer/Settings/Public/ISettingsSection.h, строка 41 · prototype

```
bool ISettingsSection::CanImport() const
```

Явное объявление · строки 41–41

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-961669"></a>

## ISettingsSection::CanResetDefaults

Source/Developer/Settings/Public/ISettingsSection.h, строка 48 · prototype

```
bool ISettingsSection::CanResetDefaults() const
```

Явное объявление · строки 48–48

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-961670"></a>

## ISettingsSection::CanSave

Source/Developer/Settings/Public/ISettingsSection.h, строка 58 · prototype

```
bool ISettingsSection::CanSave() const
```

Явное объявление · строки 58–58

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-961671"></a>

## ISettingsSection::CanSaveDefaults

Source/Developer/Settings/Public/ISettingsSection.h, строка 65 · prototype

```
bool ISettingsSection::CanSaveDefaults() const
```

Явное объявление · строки 65–65

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-961672"></a>

## ISettingsSection::Export

Source/Developer/Settings/Public/ISettingsSection.h, строка 73 · prototype

```
bool ISettingsSection::Export(const FString & Filename)
```

Явное объявление · строки 73–73

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-961673"></a>

## ISettingsSection::GetCategory

Source/Developer/Settings/Public/ISettingsSection.h, строка 80 · prototype

```
TWeakPtr<ISettingsCategory> ISettingsSection::GetCategory()
```

Явное объявление · строки 80–80

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-961674"></a>

## ISettingsSection::GetCustomWidget

Source/Developer/Settings/Public/ISettingsSection.h, строка 87 · prototype

```
TWeakPtr<SWidget> ISettingsSection::GetCustomWidget() const
```

Явное объявление · строки 87–87

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-961675"></a>

## ISettingsSection::GetDescription

Source/Developer/Settings/Public/ISettingsSection.h, строка 94 · prototype

```
const FText & ISettingsSection::GetDescription() const
```

Явное объявление · строки 94–94

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-961676"></a>

## ISettingsSection::GetDisplayName

Source/Developer/Settings/Public/ISettingsSection.h, строка 101 · prototype

```
const FText & ISettingsSection::GetDisplayName() const
```

Явное объявление · строки 101–101

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-961677"></a>

## ISettingsSection::GetName

Source/Developer/Settings/Public/ISettingsSection.h, строка 108 · prototype

```
const FName & ISettingsSection::GetName() const
```

Явное объявление · строки 108–108

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-961678"></a>

## ISettingsSection::GetSettingsObject

Source/Developer/Settings/Public/ISettingsSection.h, строка 115 · prototype

```
TWeakObjectPtr<UObject> ISettingsSection::GetSettingsObject() const
```

Явное объявление · строки 115–115

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-961679"></a>

## ISettingsSection::GetStatus

Source/Developer/Settings/Public/ISettingsSection.h, строка 122 · prototype

```
FText ISettingsSection::GetStatus() const
```

Явное объявление · строки 122–122

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-961680"></a>

## ISettingsSection::HasDefaultSettingsObject

Source/Developer/Settings/Public/ISettingsSection.h, строка 129 · prototype

```
bool ISettingsSection::HasDefaultSettingsObject()
```

Явное объявление · строки 129–129

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-961681"></a>

## ISettingsSection::Import

Source/Developer/Settings/Public/ISettingsSection.h, строка 137 · prototype

```
bool ISettingsSection::Import(const FString & Filename)
```

Явное объявление · строки 137–137

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-961682"></a>

## ISettingsSection::ResetDefaults

Source/Developer/Settings/Public/ISettingsSection.h, строка 144 · prototype

```
bool ISettingsSection::ResetDefaults()
```

Явное объявление · строки 144–144

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-961683"></a>

## ISettingsSection::NotifySectionOnPropertyModified

Source/Developer/Settings/Public/ISettingsSection.h, строка 151 · prototype

```
bool ISettingsSection::NotifySectionOnPropertyModified()
```

Явное объявление · строки 151–151

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-961684"></a>

## ISettingsSection::Save

Source/Developer/Settings/Public/ISettingsSection.h, строка 158 · prototype

```
bool ISettingsSection::Save()
```

Явное объявление · строки 158–158

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-961685"></a>

## ISettingsSection::SaveDefaults

Source/Developer/Settings/Public/ISettingsSection.h, строка 165 · prototype

```
bool ISettingsSection::SaveDefaults()
```

Явное объявление · строки 165–165

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-961686"></a>

## ISettingsSection::Select

Source/Developer/Settings/Public/ISettingsSection.h, строка 170 · prototype

```
void ISettingsSection::Select()
```

Явное объявление · строки 170–170

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-961687"></a>

## ISettingsSection::DECLARE_DELEGATE_RetVal

Source/Developer/Settings/Public/ISettingsSection.h, строка 179 · prototype

```
ISettingsSection::DECLARE_DELEGATE_RetVal(bool,FOnCanEdit)
```

Явное объявление · строки 179–179

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FOnCanEdit). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:41  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType())
```

<a id="sym-961688"></a>

## ISettingsSection::DECLARE_DELEGATE_RetVal_OneParam

Source/Developer/Settings/Public/ISettingsSection.h, строка 188 · prototype

```
ISettingsSection::DECLARE_DELEGATE_RetVal_OneParam(bool,FOnExport,const FString &)
```

Явное объявление · строки 188–188

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FOnExport,const FString &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-961689"></a>

## ISettingsSection::DECLARE_DELEGATE_RetVal_OneParam

Source/Developer/Settings/Public/ISettingsSection.h, строка 197 · prototype

```
ISettingsSection::DECLARE_DELEGATE_RetVal_OneParam(bool,FOnImport,const FString &)
```

Явное объявление · строки 197–197

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FOnImport,const FString &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-961690"></a>

## ISettingsSection::DECLARE_DELEGATE_RetVal

Source/Developer/Settings/Public/ISettingsSection.h, строка 205 · prototype

```
ISettingsSection::DECLARE_DELEGATE_RetVal(bool,FOnModified)
```

Явное объявление · строки 205–205

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FOnModified). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:41  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType())
```

<a id="sym-961691"></a>

## ISettingsSection::DECLARE_DELEGATE_RetVal

Source/Developer/Settings/Public/ISettingsSection.h, строка 213 · prototype

```
ISettingsSection::DECLARE_DELEGATE_RetVal(bool,FOnResetDefaults)
```

Явное объявление · строки 213–213

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FOnResetDefaults). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:41  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType())
```

<a id="sym-961692"></a>

## ISettingsSection::DECLARE_DELEGATE_RetVal

Source/Developer/Settings/Public/ISettingsSection.h, строка 221 · prototype

```
ISettingsSection::DECLARE_DELEGATE_RetVal(bool,FOnSave)
```

Явное объявление · строки 221–221

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FOnSave). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:41  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType())
```

<a id="sym-961693"></a>

## ISettingsSection::DECLARE_DELEGATE_RetVal

Source/Developer/Settings/Public/ISettingsSection.h, строка 229 · prototype

```
ISettingsSection::DECLARE_DELEGATE_RetVal(bool,FOnSaveDefaults)
```

Явное объявление · строки 229–229

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FOnSaveDefaults). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:41  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType())
```

<a id="sym-961694"></a>

## ISettingsSection::DECLARE_DELEGATE_RetVal

Source/Developer/Settings/Public/ISettingsSection.h, строка 237 · prototype

```
ISettingsSection::DECLARE_DELEGATE_RetVal(FText,FOnStatus)
```

Явное объявление · строки 237–237

```
Объявляет одноадресный делегат. Аргументы объявления — (FText,FOnStatus). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:41  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType())
```

<a id="sym-961695"></a>

## ISettingsSection::DECLARE_DELEGATE

Source/Developer/Settings/Public/ISettingsSection.h, строка 245 · prototype

```
ISettingsSection::DECLARE_DELEGATE(FOnSelect)
```

Явное объявление · строки 245–245

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnSelect). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:20  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void())
```

<a id="sym-961696"></a>

## ISettingsSection::~ISettingsSection

Source/Developer/Settings/Public/ISettingsSection.h, строка 250 · prototype

```
ISettingsSection::~ISettingsSection()
```

Явное объявление · строки 250–250

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-961697"></a>

## ISettingsViewer::ShowSettings

Source/Developer/Settings/Public/ISettingsViewer.h, строка 20 · prototype

```
void ISettingsViewer::ShowSettings(const FName & CategoryName,const FName & SectionName)
```

Явное объявление · строки 20–20

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-961698"></a>

## ISettingsViewer::~ISettingsViewer

Source/Developer/Settings/Public/ISettingsViewer.h, строка 25 · prototype

```
ISettingsViewer::~ISettingsViewer()
```

Явное объявление · строки 25–25

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-961699"></a>

## FPerPlatformSettingsCustomization::MakeInstance

Source/Developer/SettingsEditor/Private/Customizations/PerPlatformSettingsCustomization.cpp, строка 12 · function

```
TSharedRef<IPropertyTypeCustomization> FPerPlatformSettingsCustomization::MakeInstance()
```

Возвращает результат MakeShareable с аргументами new FPerPlatformSettingsCustomization. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 12–15

```
14 Возвращает MakeShareable(new FPerPlatformSettingsCustomization)
```

<a id="sym-961700"></a>

## FPerPlatformSettingsCustomization::FPerPlatformSettingsCustomization

Source/Developer/SettingsEditor/Private/Customizations/PerPlatformSettingsCustomization.cpp, строка 17 · function

```
FPerPlatformSettingsCustomization::FPerPlatformSettingsCustomization()
```

AST · строки 17–19

```
18 Пустое тело функции.
```

<a id="sym-961701"></a>

## FPerPlatformSettingsCustomization::CustomizeHeader

Source/Developer/SettingsEditor/Private/Customizations/PerPlatformSettingsCustomization.cpp, строка 21 · function

```
void FPerPlatformSettingsCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> PropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

AST · строки 21–36

```
24 Объявляет — static const FName ShowOnlyInners("ShowOnlyInnerProperties");
25 Объявляет — const bool bShowHeader = !PropertyHandle->HasMetaData(ShowOnlyInners);
26 Если (bShowHeader)
28   Операция — HeaderRow .WholeRowContent() .MaxDesiredWidth(TOptional<float>()) .MaxDesiredWidth(TOptional<float>()) [ PropertyHandle->CreatePropertyNameWidget() ]
```

<a id="sym-961702"></a>

## FPerPlatformSettingsCustomization::CustomizeChildren

Source/Developer/SettingsEditor/Private/Customizations/PerPlatformSettingsCustomization.cpp, строка 38 · function

```
void FPerPlatformSettingsCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> PropertyHandle,IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

AST · строки 38–78

```
40 Объявляет — TSharedPtr<IPropertyHandle> SettingsProperty = PropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FPerPlatformSettings, Settings));
41 Объявляет — TSharedPtr<IPropertyHandleArray> SettingsPropertyArray = SettingsProperty->AsArray();
43 Объявляет — uint32 NumSettings;
44 Вызывает SettingsPropertyArray->GetNumElements(NumSettings)
45 Цикл — for (uint32 Index = 0; Index < NumSettings; ++Index)
47   Объявляет — TSharedPtr<IPropertyHandle> PlatformSettingsProperty = SettingsPropertyArray->GetElement(Index);
48   Если (PlatformSettingsProperty->IsValidHandle())
50     Объявляет — UObject* PlatformSettingsObject;
51     Объявляет — FPropertyAccess::Result Result = PlatformSettingsProperty->GetValue(PlatformSettingsObject);
52     Если (Result == FPropertyAccess::Success)
54       Если (UPlatformSettings* PlatformSettings = Cast<UPlatformSettings>(PlatformSettingsObject))
56         Объявляет — FAddPropertyParams Params = FAddPropertyParams() .UniqueId(PlatformSettings->GetFName()) .AllowChildren(true) .CreateCategoryNodes(false);
61         Объявляет — IDetailGroup& PlatformGroup = ChildBuilder.AddGroup(PlatformSettings->GetFName(), FText::FromName(PlatformSettings->GetPlatformIniName()));
63         Объявляет — TSharedPtr<IPropertyHandle> PlatformSettingsPropertyArrayEntry = PlatformSettingsProperty->GetChildHandle(0);
67         Объявляет — uint32 PlatformPropertiesChildHandleCount;
68         Вызывает PlatformSettingsPropertyArrayEntry->GetNumChildren(PlatformPropertiesChildHandleCount)
69         Цикл — for (uint32 PlatformPropertyIndex = 0; PlatformPropertyIndex < PlatformPropertiesChildHandleCount; PlatformPropertyIndex++)
71           Объявляет — TSharedPtr<IPropertyHandle> PlatformPropertyHandle = PlatformSettingsPropertyArrayEntry->GetChildHandle(PlatformPropertyIndex);
72           Вызывает PlatformGroup.AddPropertyRow(PlatformPropertyHandle.ToSharedRef())
```

<a id="sym-961703"></a>

## FPerPlatformSettingsCustomization::MakeInstance

Source/Developer/SettingsEditor/Private/Customizations/PerPlatformSettingsCustomization.h, строка 18 · prototype

```
TSharedRef<IPropertyTypeCustomization> FPerPlatformSettingsCustomization::MakeInstance()
```

[Разбор связанной реализации](symbols-0962.md#sym-961699)

Комментарий исходника

```
Makes a new instance of this detail layout class for a specific detail view requesting it
```

<a id="sym-961704"></a>

## FPerPlatformSettingsCustomization::CustomizeHeader

Source/Developer/SettingsEditor/Private/Customizations/PerPlatformSettingsCustomization.h, строка 20 · prototype

```
void FPerPlatformSettingsCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> PropertyHandle,class FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

[Разбор связанной реализации](symbols-0962.md#sym-961701)

<a id="sym-961705"></a>

## FPerPlatformSettingsCustomization::CustomizeChildren

Source/Developer/SettingsEditor/Private/Customizations/PerPlatformSettingsCustomization.h, строка 21 · prototype

```
void FPerPlatformSettingsCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> PropertyHandle,class IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

[Разбор связанной реализации](symbols-0962.md#sym-961702)

<a id="sym-961706"></a>

## FPerPlatformSettingsCustomization::FPerPlatformSettingsCustomization

Source/Developer/SettingsEditor/Private/Customizations/PerPlatformSettingsCustomization.h, строка 24 · prototype

```
FPerPlatformSettingsCustomization::FPerPlatformSettingsCustomization()
```

[Разбор связанной реализации](symbols-0962.md#sym-961700)

<a id="sym-961707"></a>

## UE::SettingsEditor::Private::__anone98713a80102

Source/Developer/SettingsEditor/Private/Customizations/SettingsEditorCustomization.cpp, строка 27 · function

```
UE::SettingsEditor::Private::__anone98713a80102()
```

Лямбда AST · строки 27–41

```
26 Захват лямбды — []
28 Объявляет — const FPropertyEditorModule& PropertyEditorModule = FModuleManager::GetModuleChecked<FPropertyEditorModule>("PropertyEditor");
29 Объявляет — const ISettingsModule& SettingsModule = FModuleManager::LoadModuleChecked<ISettingsModule>(TEXT("Settings"));
30 Объявляет — TArray<FName> SettingsDetailsViewIds;
31 Вызывает SettingsModule.GetContainerNames(SettingsDetailsViewIds)
33 Вызывает FSettingsEditorCustomization::ClearObjectDefaultPropertyValues()
34 Перебор — for (const FName& SettingsDetailsViewId : SettingsDetailsViewIds)
36   Если (const TSharedPtr<IDetailsView> EditorDetailsView = PropertyEditorModule.FindDetailView(SettingsDetailsViewId))
38     Вызывает EditorDetailsView->RequestForceRefresh()
```

<a id="sym-961708"></a>

## FSettingsEditorCustomization::MakeInstance

Source/Developer/SettingsEditor/Private/Customizations/SettingsEditorCustomization.cpp, строка 45 · function

```
TSharedRef<IDetailCustomization> FSettingsEditorCustomization::MakeInstance()
```

AST · строки 45–48

```
47 Возвращает MakeShared<FSettingsEditorCustomization>()
```

<a id="sym-961709"></a>

## FSettingsEditorCustomization::ClearObjectDefaultPropertyValues

Source/Developer/SettingsEditor/Private/Customizations/SettingsEditorCustomization.cpp, строка 50 · function

```
void FSettingsEditorCustomization::ClearObjectDefaultPropertyValues()
```

Передаёт управление ObjectDefaultPropertyValues.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 50–53

```
52 Вызывает ObjectDefaultPropertyValues.Reset()
```

<a id="sym-961710"></a>

## FSettingsEditorCustomization::CustomizeDetails

Source/Developer/SettingsEditor/Private/Customizations/SettingsEditorCustomization.cpp, строка 55 · function

```
void FSettingsEditorCustomization::CustomizeDetails(IDetailLayoutBuilder & InDetailLayoutBuilder)
```

AST · строки 55–158

```
57 Объявляет — TArray<TWeakObjectPtr<UObject>> SettingsObjects;
58 Вызывает InDetailLayoutBuilder.GetObjectsBeingCustomized(SettingsObjects)
60 Объявляет — static const FTextFormat TokenCombineFormat = INVTEXT("{0} {1}");
61 Объявляет — static const FText SearchKeyCVar = LOCTEXT("SearchKeyCVar", "CVar:");
62 Объявляет — static const FTextFormat TokenDelimiter = INVTEXT("\"{0}\"");
64 Объявляет — ISettingsEditorModule::FSearchTerm* CVarSearchTerm = nullptr;
65 Если (ISettingsEditorModule* SettingsEditorModule = FModuleManager::GetModulePtr<ISettingsEditorModule>(TEXT("SettingsEditor")))
67   Если (const TSharedPtr<IDetailsView> DetailsView = InDetailLayoutBuilder.GetDetailsViewSharedPtr())
69     Объявляет — const FName SearchContext = DetailsView->GetIdentifier();
70     Если (SettingsEditorModule->RegisterSearchTerm(SearchContext, SearchKeyCVar.ToString()))
72       Записывает в CVarSearchTerm значение SettingsEditorModule->FindSearchTerm(SearchContext, SearchKeyCVar.ToString())
73       Записывает в CVarSearchTerm->Label значение LOCTEXT("SearchKeyCVarLabel", "CVar")
74       Записывает в CVarSearchTerm->Tooltip значение LOCTEXT("SearchKeyCVarTooltip", "Filters properties to show those with a Console Variable")
75       Записывает в CVarSearchTerm->IconStyleSetName значение "OutputLogStyle"
76       Записывает в CVarSearchTerm->IconStyleName значение "DebugConsole.Icon"
77       Вызывает CVarSearchTerm->DisallowedSections.Add(TEXT("InputBindings"))
78       Вызывает CVarSearchTerm->AllowedSections.Add(NAME_None)
80       Записывает в CVarSearchTerm->bShowFilter значение SearchContext.IsEqual("Project")
85 Перебор — for (const TWeakObjectPtr<UObject>& SettingsObject : SettingsObjects)
87   Объявляет — TStrongObjectPtr<UObject> PinnedSettingsObject = SettingsObject.Pin();
88   Если (!PinnedSettingsObject)
90     Переходит к следующей итерации — continue;
93   Вызывает CacheResetDefaultPropertyValues(InDetailLayoutBuilder, PinnedSettingsObject.Get())
95   Объявляет — const UClass* SettingsClass = SettingsObject->GetClass();
96   Перебор — for (const FProperty* SettingsProperty : TFieldRange<FProperty>(SettingsClass, EFieldIteratorFlags::IncludeSuper))
98     Если (!SettingsProperty->HasAnyPropertyFlags(CPF_Config | CPF_GlobalConfig))
100       Переходит к следующей итерации — continue;
103     Объявляет — TSharedRef<IPropertyHandle> PropertyHandle = InDetailLayoutBuilder.GetProperty(SettingsProperty->GetFName(), SettingsClass);
104     Если (!PropertyHandle->IsValidHandle())
106       Переходит к следующей итерации — continue;
109     Объявляет — IDetailPropertyRow* PropertyRow = InDetailLayoutBuilder.EditDefaultProperty(PropertyHandle);
110     Если (!PropertyRow)
112       Переходит к следующей итерации — continue;
116     Вызывает PropertyRow->OverrideResetToDefault( FResetToDefaultOverride::Create( FIsResetToDefaultVisible::CreateSP(this, &FSettingsEditorCustomization::IsResetToDefaultVisible), FResetToDefaultHandler::CreateSP(this, &FSettingsEditorCustomization::OnResetToDefault) ) )
123     Объявляет — const FString& CVar = SettingsProperty->GetMetaData(TEXT("ConsoleVariable"));
124     Если (CVarSearchTerm != nullptr && !CVar.IsEmpty())
126       Объявляет — FDetailWidgetRow& Row = PropertyRow->CustomWidget(true);
127       Операция — Row.NameContent() [ PropertyHandle->CreatePropertyNameWidget() ]
132       Операция — Row.ValueContent() [ PropertyHandle->CreatePropertyValueWidget() ]
138       Объявляет — FText FilterText = FText::FormatOrdered(TokenDelimiter, FText::FromString(CVar));
141       Вызывает CVarSearchTerm->Values.Add(CVar)
145       Объявляет — FString NativeDisplayName = PinnedSettingsObject->GetClass()->GetMetaData("DisplayName");
146       Если (NativeDisplayName.IsEmpty())
148         Записывает в NativeDisplayName значение FName::NameToDisplayString(PinnedSettingsObject->GetClass()->GetName(), false)
150       Вызывает CVarSearchTerm->AllowedSections.Add(FName(NativeDisplayName))
153       Записывает в FilterText значение FText::FormatOrdered(TokenCombineFormat, SearchKeyCVar.ToLower(), FilterText)
154       Вызывает Row.FilterString(FilterText)
```

<a id="sym-961711"></a>

## FSettingsEditorCustomization::OnResetToDefault

Source/Developer/SettingsEditor/Private/Customizations/SettingsEditorCustomization.cpp, строка 160 · function

```
void FSettingsEditorCustomization::OnResetToDefault(TSharedPtr<IPropertyHandle> InHandle)
```

AST · строки 160–183

```
162 Объявляет — TArray<UObject*> SettingsOuterObjects;
163 Вызывает InHandle->GetOuterObjects(SettingsOuterObjects)
164 Если (SettingsOuterObjects.IsEmpty() || !SettingsOuterObjects[0])
166   Завершает вызов без значения
169 Объявляет — TMap<FName, FString>* PropertyValues = ObjectDefaultPropertyValues.Find(SettingsOuterObjects[0]->GetPathName());
170 Если (!PropertyValues)
172   Завершает вызов без значения
175 Объявляет — const FString* DefaultValuePtr = PropertyValues->Find(InHandle->GetProperty()->GetFName());
176 Если (!DefaultValuePtr)
178   Завершает вызов без значения
181 Объявляет — const FString DefaultValue = *DefaultValuePtr;
182 Вызывает InHandle->SetValueFromFormattedString(DefaultValue)
```

<a id="sym-961712"></a>

## FSettingsEditorCustomization::IsResetToDefaultVisible

Source/Developer/SettingsEditor/Private/Customizations/SettingsEditorCustomization.cpp, строка 185 · function

```
bool FSettingsEditorCustomization::IsResetToDefaultVisible(TSharedPtr<IPropertyHandle> InHandle)
```

AST · строки 185–214

```
187 Объявляет — TArray<UObject*> SettingsOuterObjects;
188 Вызывает InHandle->GetOuterObjects(SettingsOuterObjects)
189 Если (SettingsOuterObjects.IsEmpty() || !SettingsOuterObjects[0])
191   Возвращает false
194 Объявляет — TMap<FName, FString>* PropertyValues = ObjectDefaultPropertyValues.Find(SettingsOuterObjects[0]->GetPathName());
195 Если (!PropertyValues)
197   Возвращает false
200 Объявляет — const FString* DefaultValuePtr = PropertyValues->Find(InHandle->GetProperty()->GetFName());
201 Если (!DefaultValuePtr)
203   Возвращает false
206 Объявляет — FString CurrentValue;
207 Объявляет — constexpr EPropertyPortFlags PortFlags = PPF_None;
208 Если (InHandle->GetValueAsFormattedString(CurrentValue, PortFlags) != FPropertyAccess::Success)
210   Возвращает false
213 Возвращает !CurrentValue.Equals(*DefaultValuePtr, ESearchCase::CaseSensitive)
```

<a id="sym-961713"></a>

## FSettingsEditorCustomization::CacheResetDefaultPropertyValues

Source/Developer/SettingsEditor/Private/Customizations/SettingsEditorCustomization.cpp, строка 216 · function

```
void FSettingsEditorCustomization::CacheResetDefaultPropertyValues(const IDetailLayoutBuilder & InDetailLayoutBuilder,UObject * InSettingsObject)
```

AST с фрагментами · строки 216–469

```
218 Если (!GConfig || !InSettingsObject || ObjectDefaultPropertyValues.Contains(InSettingsObject->GetPathName()))
223   Завершает вызов без значения
226 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FSettingsEditorCustomization::CacheResetDefaultPropertyValues)
228 Объявляет — const UClass* SettingsClass = InSettingsObject->GetClass();
229 Объявляет — const bool bIsDefaultConfig = SettingsClass->HasAnyClassFlags(CLASS_DefaultConfig);
231 Объявляет — const FString ConfigFilePath = bIsDefaultConfig ? SettingsClass->GetDefaultObject()->GetDefaultConfigFilename() : SettingsClass->GetConfigName();
235 Объявляет — FString SectionName = SettingsClass->GetPathName();
237 Вызывает InSettingsObject->OverrideConfigSection(SectionName)
240 Объявляет — UObject* DefaultObject = InSettingsObject;
243 Объявляет — UObject* TempDefaultObject = nullptr;
244 Операция — ON_SCOPE_EXIT { if (TempDefaultObject) { /* * Let's clear the CDO flag to avoid throwaway object to be mistaken for the real CDO during collection (FSettingsEditorModule::RegisterAutoDiscoveredSettings), * and treated as the original CDO, even though it is marked as garbage, there is no check for that. * The settings editor details view would hide itself since the underlying collected object to display is not valid (SSettingsEditor::HandleSettingsViewVisibility). */ TempDefaultObject->ClearFlags(RF_ClassDefaultObject); TempDefaultObject->MarkAsGarbage(); TempDefaultObject = nullptr; } }
260 Если (!SettingsClass->HasAnyClassFlags(CLASS_Abstract))
263   Объявляет — const FConfigFile* ConfigFile = GConfig->Find(ConfigFilePath);
264   Если (const FConfigSection* ConfigSection = ConfigFile ? ConfigFile->FindSection(SectionName) : nullptr)
267     Записывает в TempDefaultObject значение StaticAllocateObject(SettingsClass, GetTransientPackage(), NAME_None, RF_ClassDefaultObject | RF_Transient)
269     Объявляет — EObjectInitializerOptions InitOptions = EObjectInitializerOptions::None;
270     Если (!SettingsClass->HasAnyClassFlags(CLASS_Native | CLASS_Intrinsic))
273       Обновляет InitOptions операцией |= с EObjectInitializerOptions::InitializeProperties
277     Вызывает (*SettingsClass->ClassConstructor)(FObjectInitializer(TempDefaultObject, nullptr, InitOptions))
280     Записывает в DefaultObject значение TempDefaultObject
285 Объявляет — const FString ConfigName = FPaths::GetBaseFilename(SettingsClass->GetConfigName());
286 Объявляет — const FString BaseIniPath = FConfigCacheIni::NormalizeConfigIniPath((FPaths::EngineConfigDir() / FString::Printf(TEXT("Base%s.ini"), *ConfigName)));
289 Объявляет — FConfigFile ConfigFile;
290 Если (FConfigFile* BaseConfigFile = GConfig->Find(BaseIniPath))
292   Объявляет — FString Buffer;
293   Вызывает BaseConfigFile->WriteToString(Buffer)
294   Вызывает ConfigFile.CombineFromBuffer(Buffer, FString(), /** HandleSymbolCommands */true)
298 Объявляет — TMap<FName, FString>& PropertyValues = ObjectDefaultPropertyValues.FindOrAdd(InSettingsObject->GetPathName());
299 Перебор — for (FProperty* SettingsProperty : TFieldRange<FProperty>(SettingsClass, EFieldIteratorFlags::IncludeSuper))
301   Если (!SettingsProperty->HasAnyPropertyFlags(CPF_Config | CPF_GlobalConfig))
303     Переходит к следующей итерации — continue;
306   Объявляет — TSharedRef<IPropertyHandle> PropertyHandle = InDetailLayoutBuilder.GetProperty(SettingsProperty->GetFName(), SettingsClass);
307   Если (!PropertyHandle->IsValidHandle())
309     Переходит к следующей итерации — continue;
312   Объявляет — FString DefaultValue;
313   Объявляет — FString DefaultValueSource = TEXT("Class Default Object");
314   Объявляет — bool bFound = false;
317   Объявляет — const FString& ConsoleVar = PropertyHandle->GetMetaData(TEXT("ConsoleVariable"));
318   Если (!ConsoleVar.IsEmpty())
320     Если (IConsoleVariable* CVar = IConsoleManager::Get().FindConsoleVariable(*ConsoleVar))
322       Записывает в DefaultValue значение CVar->GetDefaultValue()
324       Объявляет — const UEnum* Enum = nullptr;
325       Объявляет — int64 EnumValue;
326       Вызывает LexFromString(EnumValue, *DefaultValue)
329       Если (const FBoolProperty* BoolProperty = CastField<FBoolProperty>(SettingsProperty))
331         Записывает в DefaultValue значение DefaultValue.ToBool() ? FCoreTexts::Get().True.ToString() : FCoreTexts::Get().False.ToString()
332         Записывает в bFound значение true
335       Иначе
335         Если (const FByteProperty* ByteProperty = CastField<FByteProperty>(SettingsProperty))
337           Записывает в Enum значение ByteProperty->Enum.Get()
339         Иначе
339           Если (const FEnumProperty* EnumProperty = CastField<FEnumProperty>(SettingsProperty))
341             Записывает в Enum значение EnumProperty->GetEnum()
344           Иначе
346             Записывает в bFound значение true
349       Если (Enum && Enum->IsValidEnumValue(EnumValue))
351         Записывает в DefaultValue значение Enum->GetNameStringByValue(EnumValue)
352         Записывает в bFound значение true
355       Если (bFound)
357         Записывает в DefaultValueSource значение FString::Printf(TEXT("CVAR=%s"), *ConsoleVar)
363   Если (!bFound)
365     Объявляет — const FString ConfigKey = SettingsProperty->GetName();
366     Объявляет — const FConfigSection* ConfigSection = ConfigFile.FindSection(SectionName);
367     Если (ConfigSection && ConfigSection->Contains(*ConfigKey))
369       Записывает в bFound значение true
372       Если (SettingsProperty->IsA<FArrayProperty>() || SettingsProperty->IsA<FSetProperty>())
375         Объявляет — FProperty* InnerProp = nullptr;
376         Если (const FSetProperty* SetProperty = CastField<FSetProperty>(SettingsProperty))
378           Записывает в InnerProp значение SetProperty->ElementProp
380         Иначе
380           Если (const FArrayProperty* ArrayProperty = CastField<FArrayProperty>(SettingsProperty))
382             Записывает в InnerProp значение ArrayProperty->Inner
385         Объявляет — TArray<FString> DefaultValues;
386         Вызывает ConfigFile.GetArray( *SectionName, *ConfigKey, DefaultValues )
393         Если (InnerProp && (InnerProp->IsA<FStrProperty>() || InnerProp->IsA<FNameProperty>() || InnerProp->IsA<FTextProperty>()))
397           Перебор — for (FString& Value : DefaultValues)
399             Записывает в Value значение FString::Printf(TEXT("\"%s\""), *Value)
404         Записывает в DefaultValue значение FString::Printf(TEXT("(%s)"), *FString::Join(DefaultValues, TEXT(",")))
406       Иначе
409         Вызывает ConfigFile.GetString( *SectionName, *ConfigKey, DefaultValue )
418       Объявляет — FString Normalized;
421       Объявляет — const int32 PropSize = SettingsProperty->GetSize();
422       Объявляет — const int32 PropAlignment = SettingsProperty->GetMinAlignment();
423       Если (void* TempBuffer = FMemory::Malloc(PropSize, PropAlignment))
425         Вызывает SettingsProperty->InitializeValue(TempBuffer)
427         Если (const TCHAR* Result = SettingsProperty->ImportText_Direct(*DefaultValue, TempBuffer, nullptr, PPF_None))
430           Вызывает SettingsProperty->ExportTextItem_Direct(Normalized, TempBuffer, nullptr, nullptr, PPF_None)
432         Иначе
434           Записывает в Normalized значение DefaultValue
437         Вызывает SettingsProperty->DestroyValue(TempBuffer)
438         Вызывает FMemory::Free(TempBuffer)
440       Иначе
442         Записывает в Normalized значение DefaultValue
445       Записывает в DefaultValue значение Normalized
446       Записывает в DefaultValueSource значение FString::Printf(TEXT("INI=%s[%s][%s]"), *BaseIniPath, *SectionName, *SettingsProperty->GetName())
451   Если (!bFound && !GetValueFromObject(PropertyHandle, DefaultObject, DefaultValue))
453     Вызывает UE_LOGF(LogSettingsEditor, Warning, "Could not retrieve default value for property %ls in %ls", *PropertyHandle->GetPropertyDisplayName().ToString(), *DefaultObject->GetName())
457   Вызывает PropertyValues.Add(SettingsProperty->GetFName(), DefaultValue)
460   Объявляет — const FText PropertyTooltip = FText::Format( INVTEXT("{0}\n\nDefault Value: {1}\n\nDefault Value Source: {2}"), PropertyHandle->GetToolTipText(), FText::FromString(*DefaultValue), FText::FromString(*DefaultValueSource) );
467   Вызывает PropertyHandle->SetToolTipText(PropertyTooltip)
```

<a id="sym-961714"></a>

## FSettingsEditorCustomization::GetValueFromObject

Source/Developer/SettingsEditor/Private/Customizations/SettingsEditorCustomization.cpp, строка 471 · function

```
bool FSettingsEditorCustomization::GetValueFromObject(const TSharedPtr<IPropertyHandle> & InPropertyHandle,UObject * InValueSource,FString & OutValue)
```

AST · строки 471–521

```
473 Если (!InValueSource || !InPropertyHandle || !InPropertyHandle->GetProperty())
475   Возвращает false
478 Объявляет — const FProperty* SettingsProperty = InPropertyHandle->GetProperty();
479 Объявляет — const void* PropertyAddress = InPropertyHandle->GetValueBaseAddress(reinterpret_cast<uint8*>(InValueSource));
481 Объявляет — constexpr uint32 PortFlags = PPF_None;
482 Если (InPropertyHandle->GetArrayIndex() == INDEX_NONE && SettingsProperty->ArrayDim > 1)
484   Вызывает FArrayProperty::ExportTextInnerItem(OutValue, SettingsProperty, PropertyAddress, SettingsProperty->ArrayDim, PropertyAddress, SettingsProperty->ArrayDim, nullptr, PortFlags)
487 Иначе
489   Вызывает SettingsProperty->ExportTextItem_Direct(OutValue, PropertyAddress, PropertyAddress, nullptr, PortFlags)
492 Объявляет — const UEnum* Enum = nullptr;
493 Объявляет — int64 EnumValue = 0;
494 Если (const FByteProperty* ByteProperty = CastField<FByteProperty>(SettingsProperty))
496   Если (ByteProperty->Enum != nullptr)
498     Записывает в Enum значение ByteProperty->Enum.Get()
499     Записывает в EnumValue значение ByteProperty->GetPropertyValue(PropertyAddress)
502 Иначе
502   Если (const FEnumProperty* EnumProperty = CastField<FEnumProperty>(SettingsProperty))
504     Записывает в Enum значение EnumProperty->GetEnum()
505     Записывает в EnumValue значение EnumProperty->GetUnderlyingProperty()->GetSignedIntPropertyValue(PropertyAddress)
508 Если (Enum)
510   Если (Enum->IsValidEnumValue(EnumValue))
512     Записывает в OutValue значение Enum->GetNameStringByValue(EnumValue)
514   Иначе
516     Возвращает false
520 Возвращает true
```

<a id="sym-961715"></a>

## FSettingsEditorCustomization::MakeInstance

Source/Developer/SettingsEditor/Private/Customizations/SettingsEditorCustomization.h, строка 16 · prototype

```
TSharedRef<IDetailCustomization> FSettingsEditorCustomization::MakeInstance()
```

[Разбор связанной реализации](symbols-0962.md#sym-961708)

<a id="sym-961716"></a>

## FSettingsEditorCustomization::ClearObjectDefaultPropertyValues

Source/Developer/SettingsEditor/Private/Customizations/SettingsEditorCustomization.h, строка 17 · prototype

```
void FSettingsEditorCustomization::ClearObjectDefaultPropertyValues()
```

[Разбор связанной реализации](symbols-0962.md#sym-961709)

<a id="sym-961717"></a>

## FSettingsEditorCustomization::CustomizeDetails

Source/Developer/SettingsEditor/Private/Customizations/SettingsEditorCustomization.h, строка 20 · prototype

```
void FSettingsEditorCustomization::CustomizeDetails(IDetailLayoutBuilder & InDetailLayoutBuilder)
```

[Разбор связанной реализации](symbols-0962.md#sym-961710)

Комментарий исходника

```
~ Begin IDetailCustomization
```

<a id="sym-961718"></a>

## FSettingsEditorCustomization::GetValueFromObject

Source/Developer/SettingsEditor/Private/Customizations/SettingsEditorCustomization.h, строка 26 · prototype

```
bool FSettingsEditorCustomization::GetValueFromObject(const TSharedPtr<IPropertyHandle> & InPropertyHandle,UObject * InValueSource,FString & OutValue)
```

[Разбор связанной реализации](symbols-0962.md#sym-961714)

<a id="sym-961719"></a>

## FSettingsEditorCustomization::CacheResetDefaultPropertyValues

Source/Developer/SettingsEditor/Private/Customizations/SettingsEditorCustomization.h, строка 29 · prototype

```
void FSettingsEditorCustomization::CacheResetDefaultPropertyValues(const IDetailLayoutBuilder & InDetailLayoutBuilder,UObject * InSettingsObject)
```

[Разбор связанной реализации](symbols-0962.md#sym-961713)

Комментарий исходника

```
Saves once at startup all settings object default property values
```

<a id="sym-961720"></a>

## FSettingsEditorCustomization::OnResetToDefault

Source/Developer/SettingsEditor/Private/Customizations/SettingsEditorCustomization.h, строка 30 · prototype

```
void FSettingsEditorCustomization::OnResetToDefault(TSharedPtr<IPropertyHandle> InHandle)
```

[Разбор связанной реализации](symbols-0962.md#sym-961711)

<a id="sym-961721"></a>

## FSettingsEditorCustomization::IsResetToDefaultVisible

Source/Developer/SettingsEditor/Private/Customizations/SettingsEditorCustomization.h, строка 31 · prototype

```
bool FSettingsEditorCustomization::IsResetToDefaultVisible(TSharedPtr<IPropertyHandle> InHandle)
```

[Разбор связанной реализации](symbols-0962.md#sym-961712)

<a id="sym-961722"></a>

## USettingsEditorMenuContext::GetSettingsEditor

Source/Developer/SettingsEditor/Private/Models/SettingsEditorMenuContext.h, строка 18 · function

```
TSharedPtr<SSettingsEditor> USettingsEditorMenuContext::GetSettingsEditor() const
```

Возвращает результат SettingsEditorWeak.Pin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 18–21

```
20 Возвращает SettingsEditorWeak.Pin()
```

<a id="sym-961723"></a>

## FSettingsEditorModel::FSettingsEditorModel

Source/Developer/SettingsEditor/Private/Models/SettingsEditorModel.h, строка 25 · function

```
FSettingsEditorModel::FSettingsEditorModel(const ISettingsContainerRef & InSettingsContainer)
```

AST · строки 25–29

```
26 Инициализирует — : SettingsContainer(InSettingsContainer)
28 Вызывает SettingsContainer->OnSectionRemoved().AddRaw(this, &FSettingsEditorModel::HandleSettingsContainerSectionRemoved)
```

<a id="sym-961724"></a>

## FSettingsEditorModel::~FSettingsEditorModel

Source/Developer/SettingsEditor/Private/Models/SettingsEditorModel.h, строка 32 · function

```
FSettingsEditorModel::~FSettingsEditorModel()
```

AST · строки 32–35

```
34 Вызывает SettingsContainer->OnSectionRemoved().RemoveAll(this)
```

<a id="sym-961725"></a>

## FSettingsEditorModel::GetSelectedSection

Source/Developer/SettingsEditor/Private/Models/SettingsEditorModel.h, строка 41 · function

```
const ISettingsSectionPtr & FSettingsEditorModel::GetSelectedSection() const
```

Границы Ctags · строки 41–44

```
43 Возвращает SelectedSection
```

<a id="sym-961726"></a>

## FSettingsEditorModel::GetSettingsContainer

Source/Developer/SettingsEditor/Private/Models/SettingsEditorModel.h, строка 46 · function

```
const ISettingsContainerRef & FSettingsEditorModel::GetSettingsContainer() const
```

Границы Ctags · строки 46–49

```
48 Возвращает SettingsContainer
```

<a id="sym-961727"></a>

## FSettingsEditorModel::OnSelectionChanged

Source/Developer/SettingsEditor/Private/Models/SettingsEditorModel.h, строка 51 · function

```
FSimpleMulticastDelegate & FSettingsEditorModel::OnSelectionChanged()
```

Границы Ctags · строки 51–54

```
53 Возвращает OnSelectionChangedDelegate
```

<a id="sym-961728"></a>

## FSettingsEditorModel::SelectSection

Source/Developer/SettingsEditor/Private/Models/SettingsEditorModel.h, строка 56 · function

```
void FSettingsEditorModel::SelectSection(const ISettingsSectionPtr & Section)
```

AST · строки 56–65

```
58 Если (Section == SelectedSection)
60   Завершает вызов без значения
63 Записывает в SelectedSection значение Section
64 Вызывает OnSelectionChangedDelegate.Broadcast()
```

<a id="sym-961729"></a>

## FSettingsEditorModel::GetSectionFromSectionObject

Source/Developer/SettingsEditor/Private/Models/SettingsEditorModel.h, строка 67 · function

```
ISettingsSectionPtr FSettingsEditorModel::GetSectionFromSectionObject(const UObject * SectionObject) const
```

AST · строки 67–87

```
69 Объявляет — TArray<ISettingsCategoryPtr> Categories;
70 Вызывает GetSettingsContainer()->GetCategories(Categories)
72 Перебор — for(ISettingsCategoryPtr& Category : Categories)
74   Объявляет — TArray<ISettingsSectionPtr> Sections;
75   Вызывает Category->GetSections(Sections)
77   Перебор — for(ISettingsSectionPtr& Section : Sections)
79     Если (Section->GetSettingsObject() == SectionObject)
81       Возвращает Section
86 Возвращает nullptr
```

<a id="sym-961730"></a>

## FSettingsEditorModel::HandleSettingsContainerSectionRemoved

Source/Developer/SettingsEditor/Private/Models/SettingsEditorModel.h, строка 92 · function

```
void FSettingsEditorModel::HandleSettingsContainerSectionRemoved(const ISettingsSectionRef & Section)
```

AST · строки 92–98

```
94 Если (SelectedSection == Section)
96   Вызывает SelectSection(nullptr)
```

<a id="sym-961731"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Developer/SettingsEditor/Private/SettingsEditorLogs.h, строка 7 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogSettingsEditor,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-961732"></a>

## DEFINE_LOG_CATEGORY

Source/Developer/SettingsEditor/Private/SettingsEditorModule.cpp, строка 28 · prototype

```
DEFINE_LOG_CATEGORY(LogSettingsEditor)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-961733"></a>

## FApplicationRestartRequiredNotification::SetOnRestartApplicationCallback

Source/Developer/SettingsEditor/Private/SettingsEditorModule.cpp, строка 44 · function

```
void FApplicationRestartRequiredNotification::SetOnRestartApplicationCallback(FSimpleDelegate InRestartApplicationDelegate)
```

Выполняет присваивание RestartApplicationDelegate из InRestartApplicationDelegate. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 44–47

```
46 Записывает в RestartApplicationDelegate значение InRestartApplicationDelegate
```

<a id="sym-961734"></a>

## FApplicationRestartRequiredNotification::OnRestartRequired

Source/Developer/SettingsEditor/Private/SettingsEditorModule.cpp, строка 49 · function

```
void FApplicationRestartRequiredNotification::OnRestartRequired()
```

AST · строки 49–89

```
51 Объявляет — TSharedPtr<SNotificationItem> NotificationPin = NotificationPtr.Pin();
52 Если (NotificationPin.IsValid() || !RestartApplicationDelegate.IsBound())
54   Завершает вызов без значения
57 Объявляет — FNotificationInfo Info( LOCTEXT("RestartRequiredTitle", "Restart required to apply new settings") );
60 Вызывает Info.ButtonDetails.Add(FNotificationButtonInfo( LOCTEXT("RestartNow", "Restart Now"), LOCTEXT("RestartNowToolTip", "Restart now to finish applying your new settings."), FSimpleDelegate::CreateRaw(this, &FApplicationRestartRequiredNotification::OnRestartClicked)) )
65 Вызывает Info.ButtonDetails.Add(FNotificationButtonInfo( LOCTEXT("RestartLater", "Restart Later"), LOCTEXT("RestartLaterToolTip", "Dismiss this notificaton without restarting. Some new settings will not be applied."), FSimpleDelegate::CreateRaw(this, &FApplicationRestartRequiredNotification::OnDismissClicked)) )
72 Записывает в Info.bFireAndForget значение false
75 Записывает в Info.WidthOverride значение 300.0f
77 Записывает в Info.bUseLargeFont значение false
78 Записывает в Info.bUseThrobber значение false
79 Записывает в Info.bUseSuccessFailIcons значение false
82 Записывает в NotificationPtr значение FSlateNotificationManager::Get().AddNotification(Info)
83 Записывает в NotificationPin значение NotificationPtr.Pin()
85 Если (NotificationPin.IsValid())
87   Вызывает NotificationPin->SetCompletionState(SNotificationItem::CS_Pending)
```

<a id="sym-961735"></a>

## FApplicationRestartRequiredNotification::OnRestartClicked

Source/Developer/SettingsEditor/Private/SettingsEditorModule.cpp, строка 92 · function

```
void FApplicationRestartRequiredNotification::OnRestartClicked()
```

AST · строки 92–104

```
94 Объявляет — TSharedPtr<SNotificationItem> NotificationPin = NotificationPtr.Pin();
95 Если (NotificationPin.IsValid())
97   Вызывает NotificationPin->SetText(LOCTEXT("RestartingNow", "Restarting..."))
98   Вызывает NotificationPin->SetCompletionState(SNotificationItem::CS_Success)
99   Вызывает NotificationPin->ExpireAndFadeout()
100   Вызывает NotificationPtr.Reset()
103 Вызывает RestartApplicationDelegate.ExecuteIfBound()
```

<a id="sym-961736"></a>

## FApplicationRestartRequiredNotification::OnDismissClicked

Source/Developer/SettingsEditor/Private/SettingsEditorModule.cpp, строка 106 · function

```
void FApplicationRestartRequiredNotification::OnDismissClicked()
```

AST · строки 106–116

```
108 Объявляет — TSharedPtr<SNotificationItem> NotificationPin = NotificationPtr.Pin();
109 Если (NotificationPin.IsValid())
111   Вызывает NotificationPin->SetText(LOCTEXT("RestartDismissed", "Restart Dismissed..."))
112   Вызывает NotificationPin->SetCompletionState(SNotificationItem::CS_None)
113   Вызывает NotificationPin->ExpireAndFadeout()
114   Вызывает NotificationPtr.Reset()
```

<a id="sym-961737"></a>

## FSettingsEditorModule::FSettingsEditorModule

Source/Developer/SettingsEditor/Private/SettingsEditorModule.cpp, строка 134 · function

```
FSettingsEditorModule::FSettingsEditorModule()
```

AST · строки 134–137

```
135 Инициализирует — : bAreSettingsStale(true)
136 Пустое тело функции.
```

<a id="sym-961738"></a>

## FSettingsEditorModule::StartupModule

Source/Developer/SettingsEditor/Private/SettingsEditorModule.cpp, строка 141 · function

```
void FSettingsEditorModule::StartupModule()
```

AST · строки 141–152

```
143 Объявляет — FPropertyEditorModule& PropertyModule = FModuleManager::LoadModuleChecked<FPropertyEditorModule>("PropertyEditor");
144 Вызывает PropertyModule.RegisterCustomPropertyTypeLayout( StaticStruct<FPerPlatformSettings>()->GetFName(), FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FPerPlatformSettingsCustomization::MakeInstance) )
149 Вызывает FModuleManager::Get().OnModulesChanged().AddRaw(this, &FSettingsEditorModule::ModulesChangesCallback)
151 Вызывает RegisterSettingsActions()
```

<a id="sym-961739"></a>

## FSettingsEditorModule::ShutdownModule

Source/Developer/SettingsEditor/Private/SettingsEditorModule.cpp, строка 154 · function

```
void FSettingsEditorModule::ShutdownModule()
```

AST · строки 154–166

```
156 Объявляет — ISettingsModule* SettingsModule = FModuleManager::GetModulePtr<ISettingsModule>("Settings");
158 Если ( SettingsModule != nullptr )
160   Вызывает UnregisterAutoDiscoveredSettings(*SettingsModule)
163 Вызывает FModuleManager::Get().OnModulesChanged().RemoveAll(this)
165 Вызывает UnregisterSettingsActions()
```

<a id="sym-961740"></a>

## FSettingsEditorModule::CreateEditor

Source/Developer/SettingsEditor/Private/SettingsEditorModule.cpp, строка 170 · function

```
TSharedRef<SWidget> FSettingsEditorModule::CreateEditor(const TSharedRef<ISettingsEditorModel> & Model)
```

AST · строки 170–181

```
172 Вызывает UpdateSettings(true)
174 Объявляет — TSharedRef<SWidget> Editor = SNew(SSettingsEditor, Model) .OnApplicationRestartRequired(FSimpleDelegate::CreateRaw(this, &FSettingsEditorModule::OnApplicationRestartRequired));
177 Вызывает ClearStaleEditorWidgets()
178 Вызывает EditorWidgets.Add(Editor)
180 Возвращает Editor
```

<a id="sym-961741"></a>

## FSettingsEditorModule::CreateModel

Source/Developer/SettingsEditor/Private/SettingsEditorModule.cpp, строка 183 · function

```
ISettingsEditorModelRef FSettingsEditorModule::CreateModel(const TSharedRef<ISettingsContainer> & SettingsContainer)
```

AST · строки 183–186

```
185 Возвращает MakeShareable(new FSettingsEditorModel(SettingsContainer))
```

<a id="sym-961742"></a>

## FSettingsEditorModule::OnApplicationRestartRequired

Source/Developer/SettingsEditor/Private/SettingsEditorModule.cpp, строка 188 · function

```
void FSettingsEditorModule::OnApplicationRestartRequired()
```

Передаёт управление ApplicationRestartRequiredNotification.OnRestartRequired без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 188–191

```
190 Вызывает ApplicationRestartRequiredNotification.OnRestartRequired()
```

<a id="sym-961743"></a>

## FSettingsEditorModule::SetRestartApplicationCallback

Source/Developer/SettingsEditor/Private/SettingsEditorModule.cpp, строка 193 · function

```
void FSettingsEditorModule::SetRestartApplicationCallback(FSimpleDelegate InRestartApplicationDelegate)
```

Передаёт управление ApplicationRestartRequiredNotification.SetOnRestartApplicationCallback с аргументами InRestartApplicationDelegate. Сам вызов записан как отдельная инструкция.

AST · строки 193–196

```
195 Вызывает ApplicationRestartRequiredNotification.SetOnRestartApplicationCallback(InRestartApplicationDelegate)
```

<a id="sym-961744"></a>

## FSettingsEditorModule::SetShouldRegisterSettingCallback

Source/Developer/SettingsEditor/Private/SettingsEditorModule.cpp, строка 198 · function

```
void FSettingsEditorModule::SetShouldRegisterSettingCallback(FShouldRegisterSettingsDelegate InShouldRegisterSettingDelegate)
```

AST · строки 198–201

```
200 Записывает в ShouldRegisterSettingsDelegate значение MoveTemp(InShouldRegisterSettingDelegate)
```

<a id="sym-961745"></a>

## FSettingsEditorModule::RegisterSearchTerm

Source/Developer/SettingsEditor/Private/SettingsEditorModule.cpp, строка 203 · function

```
bool FSettingsEditorModule::RegisterSearchTerm(FName InContainerName,const FString & InKey)
```

AST · строки 203–226

```
205 Если (InContainerName.IsNone() || InKey.IsEmpty())
207   Возвращает false
211 Если (FSearchTerm* SearchTerm = FindSearchTerm(InContainerName, InKey))
213   Возвращает true
216 Объявляет — TMap<FString, FSearchTerm>& ContainerKeys = SearchTerms.FindOrAdd(InContainerName);
217 Вызывает ContainerKeys.FindOrAdd(InKey)
220 Вызывает ContainerKeys.KeySort(TLess<FString>())
223 Вызывает OnSearchTermsChangedDelegate.Broadcast(InContainerName, InKey)
225 Возвращает true
```

<a id="sym-961746"></a>

## FSettingsEditorModule::OnSearchTermsChanged

Source/Developer/SettingsEditor/Private/SettingsEditorModule.cpp, строка 228 · function

```
FOnSearchTermsChanged::RegistrationType & FSettingsEditorModule::OnSearchTermsChanged()
```

Границы Ctags · строки 228–231

```
230 Возвращает OnSearchTermsChangedDelegate
```

<a id="sym-961747"></a>

## FSettingsEditorModule::FindSearchTerm

Source/Developer/SettingsEditor/Private/SettingsEditorModule.cpp, строка 233 · function

```
FSearchTerm * FSettingsEditorModule::FindSearchTerm(FName InContainerName,const FString & InKey)
```

AST · строки 233–241

```
235 Если (TMap<FString, FSearchTerm>* ContainerSearchTerms = SearchTerms.Find(InContainerName))
237   Возвращает ContainerSearchTerms->Find(InKey)
240 Возвращает nullptr
```

<a id="sym-961748"></a>

## FSettingsEditorModule::FindSearchTerm

Source/Developer/SettingsEditor/Private/SettingsEditorModule.cpp, строка 243 · function

```
const FSearchTerm * FSettingsEditorModule::FindSearchTerm(FName InContainerName,const FString & InKey) const
```

AST · строки 243–251

```
245 Если (const TMap<FString, FSearchTerm>* ContainerSearchTerms = SearchTerms.Find(InContainerName))
247   Возвращает ContainerSearchTerms->Find(InKey)
250 Возвращает nullptr
```

<a id="sym-961749"></a>

## FSettingsEditorModule::FindSearchTerms

Source/Developer/SettingsEditor/Private/SettingsEditorModule.cpp, строка 253 · function

```
const TMap<FString,FSearchTerm> * FSettingsEditorModule::FindSearchTerms(FName InContainerName) const
```

Возвращает результат SearchTerms.Find с аргументами InContainerName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 253–256

```
255 Возвращает SearchTerms.Find(InContainerName)
```

<a id="sym-961750"></a>

## FSettingsEditorModule::ModulesChangesCallback

Source/Developer/SettingsEditor/Private/SettingsEditorModule.cpp, строка 260 · function

```
void FSettingsEditorModule::ModulesChangesCallback(FName ModuleName,EModuleChangeReason ReasonForChange)
```

AST · строки 260–265

```
262 Вызывает ClearStaleEditorWidgets()
263 Записывает в bAreSettingsStale значение true
264 Вызывает UpdateSettingsNowOrDeferIfUnsafe()
```

<a id="sym-961751"></a>

## FSettingsEditorModule::UpdateSettings

Source/Developer/SettingsEditor/Private/SettingsEditorModule.cpp, строка 267 · function

```
void FSettingsEditorModule::UpdateSettings(bool bForce=false)
```

AST · строки 267–281

```
269 Если ( ( AnyActiveSettingsEditor() || bForce ) && bAreSettingsStale )
271   Записывает в bAreSettingsStale значение false
273   Объявляет — ISettingsModule* SettingsModule = FModuleManager::GetModulePtr<ISettingsModule>("Settings");
275   Если ( SettingsModule != nullptr )
277     Вызывает UnregisterAutoDiscoveredSettings(*SettingsModule)
278     Вызывает RegisterAutoDiscoveredSettings(*SettingsModule)
```

<a id="sym-961752"></a>

## FSettingsEditorModule::ClearStaleEditorWidgets

Source/Developer/SettingsEditor/Private/SettingsEditorModule.cpp, строка 283 · function

```
void FSettingsEditorModule::ClearStaleEditorWidgets()
```

AST · строки 283–293

```
285 Цикл — for ( int32 i = 0; i < EditorWidgets.Num(); i++ )
287   Если ( !EditorWidgets[i].IsValid() )
289     Вызывает EditorWidgets.RemoveAtSwap(i)
290     Операция — i--
```

<a id="sym-961753"></a>

## FSettingsEditorModule::UpdateSettingsNowOrDeferIfUnsafe

Source/Developer/SettingsEditor/Private/SettingsEditorModule.cpp, строка 295 · function

```
void FSettingsEditorModule::UpdateSettingsNowOrDeferIfUnsafe()
```

AST · строки 295–310

```
301 Объявляет — const bool bIsSafeToUpdateNow = !FUObjectThreadContext::Get().IsRoutingPostLoad;
302 Если (bIsSafeToUpdateNow)
304   Вызывает UpdateSettings()
306 Иначе
308   Вызывает DeferUpdateSettingsToNextTick()
```

<a id="sym-961754"></a>

## FSettingsEditorModule::DeferUpdateSettingsToNextTick

Source/Developer/SettingsEditor/Private/SettingsEditorModule.cpp, строка 312 · function

```
void FSettingsEditorModule::DeferUpdateSettingsToNextTick()
```

AST · строки 312–325

```
314 Если (bHasDeferredUpdate)
316   Завершает вызов без значения
319 Записывает в bHasDeferredUpdate значение true
320 Вызывает ExecuteOnGameThread(TEXT("UpdateSettings"), [this] { bHasDeferredUpdate = false; UpdateSettingsNowOrDeferIfUnsafe(); })
```

<a id="sym-961755"></a>

## FSettingsEditorModule::DeferUpdateSettingsToNextTick::__anon41fe6a1a0102

Source/Developer/SettingsEditor/Private/SettingsEditorModule.cpp, строка 321 · function

```
FSettingsEditorModule::DeferUpdateSettingsToNextTick::__anon41fe6a1a0102
```

Лямбда AST · строки 321–324

```
320 Захват лямбды — [this]
322 Записывает в bHasDeferredUpdate значение false
323 Вызывает UpdateSettingsNowOrDeferIfUnsafe()
```

<a id="sym-961756"></a>

## FSettingsEditorModule::AnyActiveSettingsEditor

Source/Developer/SettingsEditor/Private/SettingsEditorModule.cpp, строка 327 · function

```
bool FSettingsEditorModule::AnyActiveSettingsEditor()
```

AST · строки 327–330

```
329 Возвращает EditorWidgets.Num() > 0
```

<a id="sym-961757"></a>

## FSettingsEditorModule::RegisterAutoDiscoveredSettings

Source/Developer/SettingsEditor/Private/SettingsEditorModule.cpp, строка 334 · function

```
void FSettingsEditorModule::RegisterAutoDiscoveredSettings(ISettingsModule & SettingsModule)
```

AST · строки 334–361

```
337 Цикл — for ( TObjectIterator<UDeveloperSettings> SettingsIt(RF_NoFlags); SettingsIt; ++SettingsIt )
340   Если ( UDeveloperSettings* Settings = IsValid(*SettingsIt) ? *SettingsIt : nullptr )
343     Если ( Settings->HasAnyFlags(RF_ClassDefaultObject) && !Settings->GetClass()->HasAnyClassFlags(CLASS_Deprecated | CLASS_Abstract) )
346       Если ( Settings->GetClass()->HasAnyClassFlags(CLASS_Abstract) || !Settings->SupportsAutoRegistration() )
348         Переходит к следующей итерации — continue;
352       Если (ShouldRegisterSettingsDelegate.IsBound() && !ShouldRegisterSettingsDelegate.Execute(Settings))
354         Переходит к следующей итерации — continue;
357       Вызывает RegisterDeveloperSettings(SettingsModule, Settings)
```

<a id="sym-961758"></a>

## FSettingsEditorModule::RegisterDeveloperSettings

Source/Developer/SettingsEditor/Private/SettingsEditorModule.cpp, строка 363 · function

```
void FSettingsEditorModule::RegisterDeveloperSettings(ISettingsModule & SettingsModule,UDeveloperSettings * Settings)
```

AST · строки 363–391

```
365 Объявляет — FRegisteredSettings Registered;
366 Записывает в Registered.ContainerName значение Settings->GetContainerName()
367 Записывает в Registered.CategoryName значение Settings->GetCategoryName()
368 Записывает в Registered.SectionName значение Settings->GetSectionName()
370 Объявляет — TSharedPtr<SWidget> CustomWidget = Settings->GetCustomSettingsWidget();
371 Если (CustomWidget.IsValid())
374   Вызывает SettingsModule.RegisterSettings(Registered.ContainerName, Registered.CategoryName, Registered.SectionName, Settings->GetSectionText(), Settings->GetSectionDescription(), CustomWidget.ToSharedRef() )
380 Иначе
383   Вызывает SettingsModule.RegisterSettings(Registered.ContainerName, Registered.CategoryName, Registered.SectionName, Settings->GetSectionText(), Settings->GetSectionDescription(), Settings )
390 Вызывает AutoDiscoveredSettings.Add(Registered)
```

<a id="sym-961759"></a>

## FSettingsEditorModule::UnregisterAutoDiscoveredSettings

Source/Developer/SettingsEditor/Private/SettingsEditorModule.cpp, строка 393 · function

```
void FSettingsEditorModule::UnregisterAutoDiscoveredSettings(ISettingsModule & SettingsModule)
```

AST · строки 393–402

```
396 Перебор — for ( const FRegisteredSettings& Settings : AutoDiscoveredSettings )
398   Вызывает SettingsModule.UnregisterSettings(Settings.ContainerName, Settings.CategoryName, Settings.SectionName)
401 Вызывает AutoDiscoveredSettings.Reset()
```

<a id="sym-961760"></a>

## FSettingsEditorModule::RegisterSettingsActions

Source/Developer/SettingsEditor/Private/SettingsEditorModule.cpp, строка 405 · function

```
void FSettingsEditorModule::RegisterSettingsActions()
```

AST · строки 405–411

```
407 Если (FPropertyEditorModule* PropertyModule = FModuleManager::GetModulePtr<FPropertyEditorModule>("PropertyEditor"))
409   Вызывает PropertyModule->GetGlobalRowExtensionDelegate().AddStatic(&FSettingsEditorModule::OnExtendRowExtensionButtons)
```

<a id="sym-961761"></a>

## FSettingsEditorModule::UnregisterSettingsActions

Source/Developer/SettingsEditor/Private/SettingsEditorModule.cpp, строка 413 · function

```
void FSettingsEditorModule::UnregisterSettingsActions() const
```

AST · строки 413–419

```
415 Если (FPropertyEditorModule* PropertyModule = FModuleManager::GetModulePtr<FPropertyEditorModule>("PropertyEditor"))
417   Вызывает PropertyModule->GetGlobalRowExtensionDelegate().RemoveAll(this)
```

<a id="sym-961762"></a>

## FSettingsEditorModule::ExtendRowContextMenu

Source/Developer/SettingsEditor/Private/SettingsEditorModule.cpp, строка 421 · function

```
void FSettingsEditorModule::ExtendRowContextMenu()
```

AST · строки 421–441

```
423 Объявляет — static bool bMenuExtended = false;
425 Если (!bMenuExtended)
427   Объявляет — UToolMenus* Menus = UToolMenus::Get();
429   Вызывает checkf(Menus, TEXT("ToolMenus not available"))
431   Если (UToolMenu* ContextMenu = Menus->FindMenu(UE::PropertyEditor::RowContextMenuName))
433     Вызывает ContextMenu->AddDynamicSection( TEXT("FillSettingsRowContextSection"), FNewToolMenuDelegate::CreateStatic(&FSettingsEditorModule::FillSettingsRowContextSection) )
438     Записывает в bMenuExtended значение true
```

<a id="sym-961763"></a>

## FSettingsEditorModule::FillSettingsRowContextSection

Source/Developer/SettingsEditor/Private/SettingsEditorModule.cpp, строка 443 · function

```
void FSettingsEditorModule::FillSettingsRowContextSection(UToolMenu * InToolMenu)
```

AST · строки 443–477

```
445 Если (!InToolMenu)
447   Завершает вызов без значения
450 Объявляет — UDetailRowMenuContext* RowContext = InToolMenu->FindContext<UDetailRowMenuContext>();
451 Если (!RowContext || RowContext->PropertyHandles.IsEmpty() || !RowContext->PropertyHandles[0].IsValid())
455   Завершает вызов без значения
459 Объявляет — const FString CVar = GetCVarFromPropertyHandle(RowContext->PropertyHandles[0]);
460 Если (CVar.IsEmpty())
462   Завершает вызов без значения
465 Вызывает InToolMenu->AddMenuEntry( TEXT("CopyCVarName"), FToolMenuEntry::InitMenuEntry( TEXT("CopyCvarName"), LOCTEXT("CopyCVarName", "Copy CVar Name"), FText::Format(LOCTEXT("CopyPropertyCVarNameToolTip", "Copy the console variable name of this property to the system clipboard:\n{0}"), FText::FromString(CVar)), FSlateIcon(FCoreStyle::Get().GetStyleSetName(), "GenericCommands.Copy"), FUIAction( FExecuteAction::CreateLambda(&FSettingsEditorModule::CopyCVarToClipboard, CVar) ) ) )
```

<a id="sym-961764"></a>

## FSettingsEditorModule::OnExtendRowExtensionButtons

Source/Developer/SettingsEditor/Private/SettingsEditorModule.cpp, строка 479 · function

```
void FSettingsEditorModule::OnExtendRowExtensionButtons(const FOnGenerateGlobalRowExtensionArgs & InArgs,TArray<FPropertyRowExtensionButton> & OutExtensionButtons)
```

AST · строки 479–525

```
481 Если (!InArgs.PropertyHandle.IsValid() || !InArgs.PropertyHandle->IsValidHandle())
483   Завершает вызов без значения
486 Объявляет — const TSharedPtr<IDetailTreeNode> DetailNode = InArgs.OwnerTreeNode.Pin();
487 Если (!DetailNode.IsValid())
489   Завершает вызов без значения
492 Объявляет — const TSharedPtr<IDetailsView> DetailsView = DetailNode->GetNodeDetailsViewSharedPtr();
493 Если (!DetailsView)
495   Завершает вызов без значения
499 Объявляет — const FName ViewIdentifier = DetailsView->GetIdentifier();
500 Если (ViewIdentifier != TEXT("Project") && ViewIdentifier != TEXT("Editor"))
502   Завершает вызов без значения
506 Объявляет — const FString CVarMetaData = GetCVarFromPropertyHandle(InArgs.PropertyHandle);
507 Если (CVarMetaData.IsEmpty())
509   Завершает вызов без значения
513 Вызывает ExtendRowContextMenu()
515 Объявляет — FPropertyRowExtensionButton& ExtensionButton = OutExtensionButtons.Add_GetRef(FPropertyRowExtensionButton());
516 Записывает в ExtensionButton.Icon значение FSlateIcon("OutputLogStyle", "DebugConsole.Icon")
517 Записывает в ExtensionButton.Label значение LOCTEXT("ExtensionCopyCVarName", "Copy CVar Name")
518 Записывает в ExtensionButton.ToolTip значение FText::Format( LOCTEXT("ExtensionCopyCVarNameTooltip", "Copy CVar linked to this property row in the clipboard:\n{0}"), FText::FromString(CVarMetaData) )
522 Записывает в ExtensionButton.UIAction значение FUIAction( FExecuteAction::CreateLambda(&FSettingsEditorModule::CopyCVarToClipboard, CVarMetaData) )
```

<a id="sym-961765"></a>

## FSettingsEditorModule::GetCVarFromPropertyHandle

Source/Developer/SettingsEditor/Private/SettingsEditorModule.cpp, строка 527 · function

```
FString FSettingsEditorModule::GetCVarFromPropertyHandle(const TSharedPtr<IPropertyHandle> & InPropertyHandle)
```

AST · строки 527–539

```
529 Если (InPropertyHandle)
531   Объявляет — const FString ConsoleVariableMeta = TEXT("ConsoleVariable");
532   Если (InPropertyHandle->HasMetaData(*ConsoleVariableMeta))
534     Возвращает InPropertyHandle->GetMetaData(*ConsoleVariableMeta)
538 Возвращает FString()
```

<a id="sym-961766"></a>

## FSettingsEditorModule::CopyCVarToClipboard

Source/Developer/SettingsEditor/Private/SettingsEditorModule.cpp, строка 541 · function

```
void FSettingsEditorModule::CopyCVarToClipboard(const FString & InCVar)
```

AST · строки 541–551

```
543 Вызывает FPropertyEditorClipboard::ClipboardCopy(*InCVar)
546 Объявляет — FNotificationInfo NotificationInfo(LOCTEXT("CopyCVarNotification", "CVar copied to clipboard"));
547 Записывает в NotificationInfo.ExpireDuration значение 1.f
548 Записывает в NotificationInfo.bFireAndForget значение true
549 Записывает в NotificationInfo.Image значение FAppStyle::GetBrush("Icons.SuccessWithColor")
550 Вызывает FSlateNotificationManager::Get().AddNotification(NotificationInfo)
```

<a id="sym-961767"></a>

## IMPLEMENT_MODULE

Source/Developer/SettingsEditor/Private/SettingsEditorModule.cpp, строка 578 · prototype

```
IMPLEMENT_MODULE(FSettingsEditorModule,SettingsEditor)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-961768"></a>

## FSettingsEditorDrawerContent::FSettingsEditorDrawerContent

Source/Developer/SettingsEditor/Private/Widgets/SSettingsEditor.cpp, строка 52 · function

```
FSettingsEditorDrawerContent::FSettingsEditorDrawerContent(TSharedRef<SWidget> InSidebarContent)
```

AST · строки 52–54

```
53 Инициализирует — : SidebarContent(InSidebarContent)
54 Пустое тело функции.
```

<a id="sym-961769"></a>

## FSettingsEditorDrawerContent::GetUniqueId

Source/Developer/SettingsEditor/Private/Widgets/SSettingsEditor.cpp, строка 57 · function

```
FName FSettingsEditorDrawerContent::GetUniqueId() const
```

AST · строки 57–57

```
57 Возвращает SSettingsEditor::SettingsEditorSidebarId
```

<a id="sym-961770"></a>

## FSettingsEditorDrawerContent::GetSectionId

Source/Developer/SettingsEditor/Private/Widgets/SSettingsEditor.cpp, строка 58 · function

```
FName FSettingsEditorDrawerContent::GetSectionId() const
```

Возвращает результат TEXT с аргументами "Settings". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 58–58

```
58 Возвращает TEXT("Settings")
```

<a id="sym-961771"></a>

## FSettingsEditorDrawerContent::GetSectionDisplayText

Source/Developer/SettingsEditor/Private/Widgets/SSettingsEditor.cpp, строка 59 · function

```
FText FSettingsEditorDrawerContent::GetSectionDisplayText() const
```

Возвращает результат LOCTEXT с аргументами "SettingsSection", "Settings". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 59–59

```
59 Возвращает LOCTEXT("SettingsSection", "Settings")
```

<a id="sym-961772"></a>

## FSettingsEditorDrawerContent::CreateContentWidget

Source/Developer/SettingsEditor/Private/Widgets/SSettingsEditor.cpp, строка 60 · function

```
TSharedRef<SWidget> FSettingsEditorDrawerContent::CreateContentWidget()
```

AST · строки 60–60

```
60 Возвращает SidebarContent
```

<a id="sym-961773"></a>

## SSettingsEditor::~SSettingsEditor

Source/Developer/SettingsEditor/Private/Widgets/SSettingsEditor.cpp, строка 70 · function

```
SSettingsEditor::~SSettingsEditor()
```

AST · строки 70–83

```
72 Вызывает FCoreUObjectDelegates::OnObjectTransacted.RemoveAll(this)
73 Вызывает Model->OnSelectionChanged().RemoveAll(this)
74 Если (ISettingsEditorModule* SettingsEditorModule = FModuleManager::GetModulePtr<ISettingsEditorModule>(TEXT("SettingsEditor")))
76   Вызывает SettingsEditorModule->OnSearchTermsChanged().RemoveAll(this)
78 Если (MenuToolbarUpdateHandle.IsValid())
80   Вызывает FTSTicker::GetCoreTicker().RemoveTicker(MenuToolbarUpdateHandle)
81   Вызывает MenuToolbarUpdateHandle.Reset()
```

<a id="sym-961774"></a>

## SSettingsEditor::Construct

Source/Developer/SettingsEditor/Private/Widgets/SSettingsEditor.cpp, строка 89 · function

```
void SSettingsEditor::Construct(const FArguments & InArgs,const ISettingsEditorModelRef & InModel)
```

AST · строки 89–361

```
91 Записывает в Model значение InModel
92 Записывает в SettingsContainer значение InModel->GetSettingsContainer()
93 Записывает в OnApplicationRestartRequiredDelegate значение InArgs._OnApplicationRestartRequired
96 Объявляет — FDetailsViewArgs DetailsViewArgs;
98 Записывает в DetailsViewArgs.bAllowSearch значение true
99 Записывает в DetailsViewArgs.bHideSelectionTip значение true
100 Записывает в DetailsViewArgs.bLockable значение false
101 Записывает в DetailsViewArgs.bSearchInitialKeyFocus значение true
102 Записывает в DetailsViewArgs.bUpdatesFromSelection значение false
103 Записывает в DetailsViewArgs.NotifyHook значение this
104 Записывает в DetailsViewArgs.bShowOptions значение true
105 Записывает в DetailsViewArgs.bShowModifiedPropertiesOption значение false
106 Записывает в DetailsViewArgs.bShowAnimatedPropertiesOption значение false
107 Записывает в DetailsViewArgs.bShowDifferingPropertiesOption значение false
108 Записывает в DetailsViewArgs.bShowKeyablePropertiesOption значение false
109 Записывает в DetailsViewArgs.bShowHiddenPropertiesWhilePlayingOption значение false
110 Записывает в DetailsViewArgs.bShowPropertyMatrixButton значение false
111 Записывает в DetailsViewArgs.bShowSectionSelector значение true
112 Записывает в DetailsViewArgs.bAllowMultipleTopLevelObjects значение true
113 Записывает в DetailsViewArgs.bCustomNameAreaLocation значение true
114 Записывает в DetailsViewArgs.bCustomFilterAreaLocation значение true
115 Записывает в DetailsViewArgs.NameAreaSettings значение FDetailsViewArgs::HideNameArea
116 Записывает в DetailsViewArgs.RightColumnMinWidth значение 50.f
118 Записывает в DetailsViewArgs.ViewIdentifier значение SettingsContainer ? SettingsContainer->GetName() : TEXT("SSettingsEditor")
121 Записывает в SettingsView значение FModuleManager::GetModuleChecked<FPropertyEditorModule>("PropertyEditor").CreateDetailView(DetailsViewArgs)
122 Вызывает SettingsView->SetVisibility(TAttribute<EVisibility>::CreateSP(this, &SSettingsEditor::HandleSettingsViewVisibility))
123 Вызывает SettingsView->SetIsPropertyEditingEnabledDelegate(FIsPropertyEditingEnabled::CreateSP(this, &SSettingsEditor::HandleSettingsViewEnabled))
124 Вызывает SettingsView->SetGenericLayoutDetailsDelegate(FOnGetDetailCustomizationInstance::CreateStatic(&FSettingsEditorCustomization::MakeInstance))
126 Объявляет — TSharedPtr<FSettingsDetailRootObjectCustomization> RootObjectCustomization = MakeShareable(new FSettingsDetailRootObjectCustomization(Model, SettingsView.ToSharedRef()));
127 Вызывает RootObjectCustomization->Initialize()
128 Вызывает SettingsView->SetRootObjectCustomizationInstance(RootObjectCustomization)
131 Объявляет — TSharedPtr<SWidget> DetailsViewOptions;
132 Объявляет — TSharedPtr<SWidget> DetailsViewSections;
133 Если (const TSharedPtr<SWidget> FilterWidget = SettingsView->GetFilterAreaWidget())
135   Объявляет — TFunction<TSharedPtr<SWidget>(TSharedRef<SWidget>, TFunctionRef<bool(TSharedRef<SWidget>)>)> FindWidgetByPredicate = [&FindWidgetByPredicate](TSharedRef<SWidget> InWidget, TFunctionRef<bool(TSharedRef<SWidget>)> InPredicate)->TSharedPtr<SWidget> { if (InPredicate(InWidget)) { return InWidget; } if (FChildren* Children = InWidget->GetAllChildren()) { for (int32 Index = 0; Index < Children->Num(); ++Index) { const TSharedRef<SWidget> Widget = Children->GetChildAt(Index); if (TSharedPtr<SWidget> FoundWidget = FindWidgetByPredicate(Widget, InPredicate)) { return FoundWidget; } } } return nullptr; };
159   Записывает в DetailsViewOptions значение FindWidgetByPredicate(FilterWidget.ToSharedRef(), [](TSharedRef<SWidget> InWidget) { const TSharedPtr<FTagMetaData> MetaData = InWidget->GetMetaData<FTagMetaData>(); return MetaData && MetaData->Tag.IsEqual(TEXT("ViewOptions")); } )
167   Записывает в DetailsViewSections значение FindWidgetByPredicate(FilterWidget.ToSharedRef(), [](TSharedRef<SWidget> InWidget) { const TSharedPtr<FTagMetaData> MetaData = InWidget->GetMetaData<FTagMetaData>(); return MetaData && MetaData->Tag.IsEqual(TEXT("SectionView")); } )
175 Если (!ensureMsgf(DetailsViewOptions.IsValid(), TEXT("SettingsEditor : Details view options widget cannot be found")))
177   Записывает в DetailsViewOptions значение SNullWidget::NullWidget
180 Если (!ensureMsgf(DetailsViewSections.IsValid(), TEXT("SettingsEditor : Details view sections widget cannot be found")))
182   Записывает в DetailsViewSections значение SNullWidget::NullWidget
185 Вызывает FCoreUObjectDelegates::OnObjectTransacted.AddSP(this, &SSettingsEditor::HandleObjectTransacted)
188 Объявляет — UToolMenus* ToolMenus = UToolMenus::Get();
189 Если (IsValid(ToolMenus) && !ToolMenus->IsMenuRegistered(SettingsEditorToolbarName))
191   Объявляет — UToolMenu* const SettingsToolbarMenu = ToolMenus->RegisterMenu( SettingsEditorToolbarName, NAME_None /* parent */, EMultiBoxType::SlimHorizontalToolBar );
195   Записывает в SettingsToolbarMenu->StyleName значение "NoBackgroundViewportToolbar"
196   Записывает в SettingsToolbarMenu->bSeparateSections значение false
197   Вызывает SettingsToolbarMenu->AddDynamicSection( TEXT("Filters"), FNewToolMenuDelegate::CreateStatic(&SSettingsEditor::FillSettingsFiltersSection) )
205 Записывает в SidebarPanel значение SNew(SVerticalBox) + SVerticalBox::Slot() .Padding(4.f) .AutoHeight() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(0.0f) [ SAssignNew(MenuToolbarBox, SBox) .MinDesiredHeight(24.f) [ // Menu toolbar goes here SNullWidget::NullWidget ] ] + SHorizontalBox::Slot() .FillWidth(1.0f) .VAlign(VAlign_Center) .Padding(0.f) [ SAssignNew(SearchBox, SAssetSearchBox) .SuggestionListHeight(60.f) .ShowSearchHistory(false) // Only suggest, otherwise its confusing .DelayChangeNotificationsWhileTyping(true) .ToolTipText(FText::GetEmpty()) // Do not show any tooltip, it's showing when suggestions are listed... .HintText(this, &SSettingsEditor::GetSearchHintText) .OnTextChanged(this, &SSettingsEditor::OnSearchTextChanged) .OnTextCommitted(this, &SSettingsEditor::OnSearchTextCommitted) .OnAssetSearchBoxSuggestionFilter(this, &SSettingsEditor::OnAssetSearchSuggestionFilter) .OnAssetSearchBoxSuggestionChosen(this, &SSettingsEditor::OnAssetSearchSuggestionChosen) .OnKeyDownHandler(this, &SSettingsEditor::OnSearchKeyDownHandler) .AddMetaData<FTagMetaData>(FTagMetaData(TEXT("SettingsEditorSearchBox"))) ] + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(8.0f, 0.f, 0.f, 0.f) [ // Details view cogwheel with options DetailsViewOptions.ToSharedRef() ] + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(8.0f, 0.0f, 0.0f, 0.0f) [ // Import button SNew(SButton) .OnClicked(this, &SSettingsEditor::HandleImportButtonClicked) .Text(LOCTEXT("ImportAllButtonText", "Import All...")) .ToolTipText(LOCTEXT("ImportAllButtonTooltip", "Import all editor settings from a file on your computer")) ] + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(8.0f, 0.0f) [ // Export button SNew(SButton) .OnClicked(this, &SSettingsEditor::HandleExportButtonClicked) .Text(LOCTEXT("ExportAllButtonText", "Export All...")) .ToolTipText(LOCTEXT("ExportAllButtonTooltip", "Export all editor settings to a file on your computer")) ] ] + SVerticalBox::Slot() .AutoHeight() .Padding(4.f) [ // Details view sections selector DetailsViewSections.ToSharedRef() ] + SVerticalBox::Slot() .Padding(4.f) .FillHeight(1.f) [ // settings area SNew(SOverlay) + SOverlay::Slot() [ SettingsView.ToSharedRef() ] + SOverlay::Slot() .Expose(CustomWidgetSlot) ]
293 Объявляет — const TSharedRef<SSidebarContainer> SidebarContainer = SNew(SSidebarContainer);
294 Записывает в Sidebar значение SNew(SSidebar, SidebarContainer) .TabLocation(ESidebarTabLocation::Left) .InitialDrawerSize(0.20f) .DisablePin(true) .OnGetContent(FOnGetContent::CreateSPLambda(this, [this]() { return SidebarPanel.ToSharedRef(); }) )
303 Вызывает SidebarContainer->RebuildSidebar(Sidebar.ToSharedRef(), FSidebarState())
306 Объявляет — TSharedRef<SWidget> CategoryTreeWidget = SNew(SBorder) .BorderImage(FAppStyle::Get().GetBrush("SettingsEditor.ListBorder")) .Padding(8.f) [ SAssignNew(CategoryTree, SSettingsEditorCategoryTree, SettingsContainer) .InitialSelection(Model->GetSelectedSection()) .OnSelectionChanged(this, &SSettingsEditor::OnSectionSelectionChanged) ];
315 Объявляет — FSidebarDrawerConfig SidebarDrawerConfig;
316 Записывает в SidebarDrawerConfig.UniqueId значение SettingsEditorSidebarId
317 Записывает в SidebarDrawerConfig.ButtonText значение LOCTEXT("SidebarButtonText", "Settings")
318 Записывает в SidebarDrawerConfig.ToolTipText значение LOCTEXT("SidebarToolTipText", "Toggle the settings category tree sidebar when undocked")
319 Записывает в SidebarDrawerConfig.InitialState.bIsDocked значение true
320 Вызывает Sidebar->RegisterDrawer(MoveTemp(SidebarDrawerConfig))
321 Вызывает Sidebar->RegisterDrawerSection( SettingsEditorSidebarId, MakeShared<FSettingsEditorDrawerContent>(CategoryTreeWidget) )
326 Операция — ChildSlot [ SNew(SBorder) .BorderImage(FAppStyle::Get().GetBrush("Brushes.Panel")) .Padding(0.f) [ SidebarContainer ] ]
337 Вызывает Model->OnSelectionChanged().AddSP(this, &SSettingsEditor::HandleModelSelectionChanged)
338 Вызывает HandleModelSelectionChanged()
341 Вызывает UpdateToolbarMenu()
342 Если (ISettingsEditorModule* SettingsEditorModule = FModuleManager::GetModulePtr<ISettingsEditorModule>(TEXT("SettingsEditor")))
344   Вызывает SettingsEditorModule->OnSearchTermsChanged().AddSP(this, &SSettingsEditor::OnSearchTermsChanged)
348 Вызывает FTSTicker::GetCoreTicker().AddTicker( FTickerDelegate::CreateSPLambda( this, [this](float) { if (FSlateApplication::IsInitialized() && SearchBox.IsValid()) { FSlateApplication::Get().SetKeyboardFocus(SearchBox, EFocusCause::SetDirectly); } return false; // Stop } ) )
```

<a id="sym-961775"></a>

## SSettingsEditor::Construct::__anonafbfb16d0102

Source/Developer/SettingsEditor/Private/Widgets/SSettingsEditor.cpp, строка 137 · function

```
TSharedPtr<SWidget> SSettingsEditor::Construct::__anonafbfb16d0102(TSharedRef<SWidget> InWidget, TFunctionRef<bool(TSharedRef<SWidget>)> InPredicate)
```

Лямбда AST · строки 137–156

```
136 Захват лямбды — [&FindWidgetByPredicate]
138 Если (InPredicate(InWidget))
140   Возвращает InWidget
143 Если (FChildren* Children = InWidget->GetAllChildren())
145   Цикл — for (int32 Index = 0; Index < Children->Num(); ++Index)
147     Объявляет — const TSharedRef<SWidget> Widget = Children->GetChildAt(Index);
148     Если (TSharedPtr<SWidget> FoundWidget = FindWidgetByPredicate(Widget, InPredicate))
150       Возвращает FoundWidget
155 Возвращает nullptr
```

<a id="sym-961776"></a>

## SSettingsEditor::Construct::__anonafbfb16d0202

Source/Developer/SettingsEditor/Private/Widgets/SSettingsEditor.cpp, строка 160 · function

```
SSettingsEditor::Construct::__anonafbfb16d0202(TSharedRef<SWidget> InWidget)
```

Лямбда AST · строки 160–163

```
159 Захват лямбды — []
161 Объявляет — const TSharedPtr<FTagMetaData> MetaData = InWidget->GetMetaData<FTagMetaData>();
162 Возвращает MetaData && MetaData->Tag.IsEqual(TEXT("ViewOptions"))
```

<a id="sym-961777"></a>

## SSettingsEditor::Construct::__anonafbfb16d0302

Source/Developer/SettingsEditor/Private/Widgets/SSettingsEditor.cpp, строка 168 · function

```
SSettingsEditor::Construct::__anonafbfb16d0302(TSharedRef<SWidget> InWidget)
```

Лямбда AST · строки 168–171

```
167 Захват лямбды — []
169 Объявляет — const TSharedPtr<FTagMetaData> MetaData = InWidget->GetMetaData<FTagMetaData>();
170 Возвращает MetaData && MetaData->Tag.IsEqual(TEXT("SectionView"))
```

<a id="sym-961778"></a>

## SSettingsEditor::Construct::__anonafbfb16d0402

Source/Developer/SettingsEditor/Private/Widgets/SSettingsEditor.cpp, строка 299 · function

```
SSettingsEditor::Construct::__anonafbfb16d0402()
```

Лямбда AST · строки 299–301

```
298 Захват лямбды — [this]
300 Возвращает SidebarPanel.ToSharedRef()
```

<a id="sym-961779"></a>

## SSettingsEditor::Construct::__anonafbfb16d0502

Source/Developer/SettingsEditor/Private/Widgets/SSettingsEditor.cpp, строка 352 · function

```
SSettingsEditor::Construct::__anonafbfb16d0502(float)
```

Лямбда AST · строки 352–358

```
351 Захват лямбды — [this]
353 Если (FSlateApplication::IsInitialized() && SearchBox.IsValid())
355   Вызывает FSlateApplication::Get().SetKeyboardFocus(SearchBox, EFocusCause::SetDirectly)
357 Возвращает false
```

<a id="sym-961780"></a>

## SSettingsEditor::NotifyPostChange

Source/Developer/SettingsEditor/Private/Widgets/SSettingsEditor.cpp, строка 366 · function

```
void SSettingsEditor::NotifyPostChange(const FPropertyChangedEvent & PropertyChangedEvent,class FEditPropertyChain * PropertyThatChanged)
```

AST · строки 366–384

```
368 Если (PropertyChangedEvent.ChangeType != EPropertyChangeType::Interactive)
373   Если (PropertyChangedEvent.GetNumObjectsBeingEdited() > 0)
375     Объявляет — UObject* ObjectBeingEdited = (UObject*)PropertyChangedEvent.GetObjectBeingEdited(0);
376     Объявляет — const FProperty* MemberProperty = PropertyThatChanged->GetActiveMemberNode()->GetValue();
377     Объявляет — const FProperty* ChangedProperty = PropertyChangedEvent.Property;
379     Вызывает HandleSettingsPropertyChanged(ObjectBeingEdited, MemberProperty, ChangedProperty)
381     Вызывает ModifiedObjectCache.Add(ObjectBeingEdited)
```

<a id="sym-961781"></a>

## SSettingsEditor::HandleSettingsPropertyChanged

Source/Developer/SettingsEditor/Private/Widgets/SSettingsEditor.cpp, строка 386 · function

```
void SSettingsEditor::HandleSettingsPropertyChanged(UObject * ObjectBeingEdited,const FProperty * MemberProperty,const FProperty * ChangedProperty)
```

AST · строки 386–470

```
389 Объявляет — ISettingsSectionPtr Section = Model->GetSectionFromSectionObject(ObjectBeingEdited);
391 Объявляет — FString RelativePath;
392 Объявляет — bool bIsSourceControlled = false;
393 Объявляет — bool bIsNewFile = false;
396 Если (ObjectBeingEdited->GetClass()->HasAnyClassFlags(CLASS_DefaultConfig))
398   Записывает в RelativePath значение ObjectBeingEdited->GetDefaultConfigFilename()
399   Записывает в bIsSourceControlled значение true
401 Иначе
401   Если (ObjectBeingEdited->GetClass()->HasAnyClassFlags(CLASS_Config))
403     Записывает в RelativePath значение ObjectBeingEdited->GetClass()->GetConfigName()
406 Объявляет — FString FullPath = FPaths::ConvertRelativePathToFull(RelativePath);
408 Если (!FPlatformFileManager::Get().GetPlatformFile().FileExists(*FullPath))
410   Записывает в bIsNewFile значение true
413 Если (!bIsSourceControlled || !SettingsHelpers::CheckOutOrAddFile(FullPath))
415   Вызывает SettingsHelpers::MakeWritable(FullPath)
418 Если (Section.IsValid())
420   Вызывает RecordPreferenceChangedAnalytics(Section, MemberProperty)
423 Объявляет — static IConsoleVariable* NewPropertySaving = IConsoleManager::Get().FindConsoleVariable(TEXT("ini.UseNewPropertySaving"));
424 Объявляет — bool bUseFullSectionSave = false;
425 Если (NewPropertySaving->GetInt() == 0)
428   Объявляет — bool bIsArrayOrArrayElement = MemberProperty->IsA(FArrayProperty::StaticClass()) || MemberProperty->ArrayDim > 1 || ChangedProperty->GetOwner<FArrayProperty>();
432   Объявляет — bool bIsSetOrSetElement = MemberProperty->IsA(FSetProperty::StaticClass()) || ChangedProperty->GetOwner<FSetProperty>();
435   Объявляет — bool bIsMapOrMapElement = MemberProperty->IsA(FMapProperty::StaticClass()) || ChangedProperty->GetOwner<FMapProperty>();
438   Записывает в bUseFullSectionSave значение bIsArrayOrArrayElement || bIsSetOrSetElement || bIsMapOrMapElement
441 Если (ObjectBeingEdited->GetClass()->HasAnyClassFlags(CLASS_DefaultConfig) && !bUseFullSectionSave)
443   Если (!Section.IsValid() || Section->NotifySectionOnPropertyModified())
445     Вызывает ObjectBeingEdited->UpdateSinglePropertyInConfigFile(MemberProperty, ObjectBeingEdited->GetDefaultConfigFilename())
448 Иначе
448   Если (Section.IsValid())
450     Вызывает Section->Save()
454   Иначе
454     Если (ObjectBeingEdited->GetClass()->HasAnyClassFlags(CLASS_DefaultConfig))
456       Вызывает ObjectBeingEdited->TryUpdateDefaultConfigFile()
459 Если (bIsNewFile && bIsSourceControlled)
461   Вызывает SettingsHelpers::CheckOutOrAddFile(FullPath)
464 Объявляет — static const FName ConfigRestartRequiredKey = "ConfigRestartRequired";
465 Если (ChangedProperty->GetBoolMetaData(ConfigRestartRequiredKey) || MemberProperty->GetBoolMetaData(ConfigRestartRequiredKey))
467   Вызывает OnApplicationRestartRequiredDelegate.ExecuteIfBound()
```

<a id="sym-961782"></a>

## SSettingsEditor::HandleObjectTransacted

Source/Developer/SettingsEditor/Private/Widgets/SSettingsEditor.cpp, строка 472 · function

```
void SSettingsEditor::HandleObjectTransacted(UObject * InObject,const FTransactionObjectEvent & InTransactionEvent)
```

AST · строки 472–494

```
474 Если (InTransactionEvent.GetEventType() != ETransactionObjectEventType::UndoRedo)
476   Завершает вызов без значения
479 Если (!InTransactionEvent.HasPropertyChanges())
481   Завершает вызов без значения
484 Если (ModifiedObjectCache.Contains(InObject))
486   Перебор — for (const FName& PropertyName : InTransactionEvent.GetChangedProperties())
488     Если (const FProperty* MemberProperty = InObject->GetClass()->FindPropertyByName(PropertyName))
490       Вызывает HandleSettingsPropertyChanged(InObject, MemberProperty, MemberProperty)
```

<a id="sym-961783"></a>

## SSettingsEditor::GetSelectedSettingsObject

Source/Developer/SettingsEditor/Private/Widgets/SSettingsEditor.cpp, строка 499 · function

```
TWeakObjectPtr<UObject> SSettingsEditor::GetSelectedSettingsObject() const
```

AST · строки 499–509

```
501 Объявляет — ISettingsSectionPtr SelectedSection = Model->GetSelectedSection();
503 Если (SelectedSection.IsValid())
505   Возвращает SelectedSection->GetSettingsObject()
508 Возвращает nullptr
```

<a id="sym-961784"></a>

## SSettingsEditor::RecordPreferenceChangedAnalytics

Source/Developer/SettingsEditor/Private/Widgets/SSettingsEditor.cpp, строка 512 · function

```
void SSettingsEditor::RecordPreferenceChangedAnalytics(ISettingsSectionPtr SelectedSection,const FProperty * ChangedProperty) const
```

AST · строки 512–524

```
515 Если (FEngineAnalytics::IsAvailable() && ChangedProperty != nullptr && ChangedProperty->GetOwnerClass() != nullptr)
517   Объявляет — TArray<FAnalyticsEventAttribute> EventAttributes;
518   Вызывает EventAttributes.Add(FAnalyticsEventAttribute(TEXT("PropertySection"), SelectedSection->GetName().ToString()))
519   Вызывает EventAttributes.Add(FAnalyticsEventAttribute(TEXT("PropertyClass"), ChangedProperty->GetOwnerClass()->GetName()))
520   Вызывает EventAttributes.Add(FAnalyticsEventAttribute(TEXT("PropertyName"), ChangedProperty->GetName()))
522   Вызывает FEngineAnalytics::GetProvider().RecordEvent(TEXT("Editor.Usage.PreferencesChanged"), EventAttributes)
```

<a id="sym-961785"></a>

## SSettingsEditor::HandleModelSelectionChanged

Source/Developer/SettingsEditor/Private/Widgets/SSettingsEditor.cpp, строка 529 · function

```
void SSettingsEditor::HandleModelSelectionChanged()
```

AST · строки 529–594

```
532 Если (!FSlateApplication::IsInitialized())
534   Завершает вызов без значения
537 Если (const ISettingsSectionPtr SelectedSection = Model->GetSelectedSection())
540   Если (const TSharedPtr<SWidget> CustomWidget = SelectedSection->GetCustomWidget().Pin())
542     Вызывает CustomWidgetSlot->AttachWidget( CustomWidget.ToSharedRef() )
544   Иначе
546     Вызывает CustomWidgetSlot->AttachWidget( SNullWidget::NullWidget )
549   Записывает в bShowingAllSettings значение false
552   Вызывает CategoryTree->SetSelection(SelectedSection)
554 Иначе
556   Записывает в bShowingAllSettings значение true
557   Вызывает CustomWidgetSlot->AttachWidget( SNullWidget::NullWidget )
560   Вызывает CategoryTree->SetSelection(/** Section */nullptr)
564 Вызывает SearchKey.Reset()
565 Записывает в bAutoDetectKeybind значение false
566 Вызывает SetSearchFilter(FText::GetEmpty())
571 Объявляет — const bool bInit = SettingsView->GetSelectedObjects().IsEmpty();
573 Объявляет — TArray<UObject*> SettingsObjects;
574 Вызывает CategoryTree->ForEachSection([&SettingsObjects](const TSharedPtr<ISettingsSection>& Section) { if (UObject* SettingObject = Section->GetSettingsObject().Get()) { SettingsObjects.Add(SettingObject); } return true; // Continue } )
584 Вызывает SettingsView->SetObjects(SettingsObjects)
588 Объявляет — const bool bDockSidebar = SettingsObjects.Num() > 1;
589 Если (bInit && bDockSidebar != Sidebar->IsDrawerDocked(SettingsEditorSidebarId))
591   Вызывает Sidebar->SetDrawerDocked(SettingsEditorSidebarId, bDockSidebar)
```

<a id="sym-961786"></a>

## SSettingsEditor::HandleModelSelectionChanged::__anonafbfb16d0602

Source/Developer/SettingsEditor/Private/Widgets/SSettingsEditor.cpp, строка 575 · function

```
SSettingsEditor::HandleModelSelectionChanged::__anonafbfb16d0602(const TSharedPtr<ISettingsSection>& Section)
```

Лямбда AST · строки 575–582

```
574 Захват лямбды — [&SettingsObjects]
576 Если (UObject* SettingObject = Section->GetSettingsObject().Get())
578   Вызывает SettingsObjects.Add(SettingObject)
581 Возвращает true
```

<a id="sym-961787"></a>

## SSettingsEditor::HandleSettingsBoxVisibility

Source/Developer/SettingsEditor/Private/Widgets/SSettingsEditor.cpp, строка 596 · function

```
EVisibility SSettingsEditor::HandleSettingsBoxVisibility() const
```

AST · строки 596–606

```
598 Объявляет — ISettingsSectionPtr SelectedSection = Model->GetSelectedSection();
600 Если (SelectedSection.IsValid() || bShowingAllSettings)
602   Возвращает EVisibility::Visible
605 Возвращает EVisibility::Hidden
```

<a id="sym-961788"></a>

## SSettingsEditor::HandleExportButtonClicked

Source/Developer/SettingsEditor/Private/Widgets/SSettingsEditor.cpp, строка 608 · function

```
FReply SSettingsEditor::HandleExportButtonClicked()
```

AST · строки 608–710

```
610 Объявляет — const FString DefaultFileName = FString::Printf(TEXT("%s Settings Backup %s.ini"), *Model->GetSettingsContainer()->GetName().ToString(), *FDateTime::Now().ToString(TEXT("%Y-%m-%d %H%M%S")));
612 Объявляет — const TSharedPtr<SWindow> ParentWindow = FSlateApplication::Get().FindWidgetWindow(AsShared());
613 Объявляет — const void* ParentWindowHandle = ParentWindow.IsValid() && ParentWindow->GetNativeWindow().IsValid() ? ParentWindow->GetNativeWindow()->GetOSWindowHandle() : nullptr;
615 Объявляет — TArray<FString> OutSaveFiles;
616 Если (FDesktopPlatformModule::Get()->SaveFileDialog(ParentWindowHandle, LOCTEXT("ExportSettingsDialogTitle", "Export settings...").ToString(), FPaths::GetPath(GEditorPerProjectIni), DefaultFileName, TEXT("Config files (*.ini)|*.ini"), EFileDialogFlags::None, OutSaveFiles))
624   Объявляет — const FString DestinationFilePath = OutSaveFiles[0];
625   Если (GConfig->FindBranch(*DestinationFilePath, DestinationFilePath))
627     Вызывает SSettingsSectionHeader::ShowNotification(LOCTEXT("ExportSettingsExistingFileFailure", "Export settings failed. Cannot use a file that is already part of the config system."), SNotificationItem::CS_Fail)
628     Возвращает FReply::Handled()
631   Объявляет — FString DestinationFolder;
632   Объявляет — FString DestinationExtension;
633   Объявляет — FString DestinationFilenameWithoutExtension;
634   Вызывает FPaths::Split(DestinationFilePath, DestinationFolder, DestinationFilenameWithoutExtension, DestinationExtension)
637   Объявляет — const FString TempDestinationFolder = FPaths::ProjectSavedDir() / TEXT("TempExport");
639   Объявляет — constexpr bool bDeleteDirectoryRequireExists = false;
640   Объявляет — constexpr bool bDeleteDirectoryRecursively = true;
644   Если (FPaths::DirectoryExists(TempDestinationFolder))
646     Если (FMessageDialog::Open(EAppMsgType::OkCancel, LOCTEXT("ExportSettingsDeleteTempFolderMsg", "TempExport settings folder already exists within project's Saved folder, possibly from a previous failed export. Do you wish to delete this folder so this export may continue?"), LOCTEXT("ExportSettingsDeleteTempFolderTitle", "Delete Folder?")) == EAppReturnType::Ok)
650       Вызывает IFileManager::Get().DeleteDirectory(*TempDestinationFolder, bDeleteDirectoryRequireExists, bDeleteDirectoryRecursively)
652     Иначе
654       Вызывает SSettingsSectionHeader::ShowNotification(LOCTEXT("ExportSettingsExistingTempFolderFailure", "Export settings failed. TempExport folder already exists under project Saved folder."), SNotificationItem::CS_Fail)
655       Возвращает FReply::Handled()
659   Объявляет — FConfigBranch& TempBranch = GConfig->AddNewBranch(DestinationFilePath);
662   Объявляет — const FString TempDestinationFilePath = TempDestinationFolder / DestinationFilenameWithoutExtension + TEXT(".") + DestinationExtension;
664   Объявляет — TArray<ISettingsCategoryPtr> Categories;
665   Вызывает SettingsContainer->GetCategories(Categories)
667   Перебор — for (const ISettingsCategoryPtr& Category : Categories)
669     Объявляет — TArray<ISettingsSectionPtr> Sections;
670     Вызывает Category->GetSections(Sections)
671     Вызывает Sections.Sort([](const ISettingsSectionPtr& First, const ISettingsSectionPtr& Second) { return First->GetDisplayName().CompareTo(Second->GetDisplayName()) < 0; })
676     Перебор — for (const ISettingsSectionPtr& Section : Sections)
678       Если (!Section->Export(*TempDestinationFilePath))
680         Переходит к следующей итерации — continue;
683       Вызывает TempBranch.InMemoryFile.Combine(TempDestinationFilePath, /** HandleSymbolCommands */false)
684       Вызывает IFileManager::Get().Delete(*TempDestinationFilePath)
686       Объявляет — TArray<FString> AdditionalFiles;
687       Вызывает IFileManager::Get().FindFiles(AdditionalFiles, *TempDestinationFolder)
690       Перебор — for (const FString& AdditionalFile : AdditionalFiles)
692         Объявляет — FString AdditionalFilePath = TempDestinationFolder / AdditionalFile;
693         Объявляет — FString NewAdditionalFilePath = FString::Printf(TEXT("%s/%s_%s_%s"), *DestinationFolder, *DestinationFilenameWithoutExtension, *Section->GetDisplayName().ToString(), *AdditionalFile);
694         Вызывает IFileManager::Get().Copy(*NewAdditionalFilePath, *AdditionalFilePath)
695         Вызывает IFileManager::Get().Delete(*AdditionalFilePath)
700   Вызывает GConfig->Flush(true, *DestinationFilePath)
702   Вызывает IFileManager::Get().DeleteDirectory(*TempDestinationFolder, bDeleteDirectoryRequireExists, bDeleteDirectoryRecursively)
704   Вызывает SSettingsSectionHeader::ShowNotification(LOCTEXT("ExportSettingsSuccess", "Export settings succeeded"), SNotificationItem::CS_Success, DestinationFilePath)
705   Возвращает FReply::Handled()
708 Вызывает SSettingsSectionHeader::ShowNotification(LOCTEXT("ExportSettingsFailure", "Export settings failed"), SNotificationItem::CS_Fail)
709 Возвращает FReply::Handled()
```

<a id="sym-961789"></a>

## SSettingsEditor::HandleExportButtonClicked::__anonafbfb16d0702

Source/Developer/SettingsEditor/Private/Widgets/SSettingsEditor.cpp, строка 672 · function

```
SSettingsEditor::HandleExportButtonClicked::__anonafbfb16d0702(const ISettingsSectionPtr& First, const ISettingsSectionPtr& Second)
```

Лямбда AST · строки 672–674

```
671 Захват лямбды — []
673 Возвращает First->GetDisplayName().CompareTo(Second->GetDisplayName()) < 0
```

<a id="sym-961790"></a>

## SSettingsEditor::HandleImportButtonClicked

Source/Developer/SettingsEditor/Private/Widgets/SSettingsEditor.cpp, строка 712 · function

```
FReply SSettingsEditor::HandleImportButtonClicked()
```

AST · строки 712–749

```
714 Объявляет — const TSharedPtr<SWindow> ParentWindow = FSlateApplication::Get().FindWidgetWindow(AsShared());
715 Объявляет — const void* ParentWindowHandle = ParentWindow.IsValid() && ParentWindow->GetNativeWindow().IsValid() ? ParentWindow->GetNativeWindow()->GetOSWindowHandle() : nullptr;
717 Объявляет — TArray<FString> OutFiles;
718 Если (FDesktopPlatformModule::Get()->OpenFileDialog(ParentWindowHandle, LOCTEXT("ImportSettingsDialogTitle", "Import settings...").ToString(), FPaths::GetPath(GEditorPerProjectIni), TEXT(""), TEXT("Config files (*.ini)|*.ini"), EFileDialogFlags::None, OutFiles))
726   Объявляет — const FString FilePath = OutFiles[0];
728   Объявляет — TArray<ISettingsCategoryPtr> Categories;
729   Вызывает SettingsContainer->GetCategories(Categories)
730   Перебор — for (const ISettingsCategoryPtr& Category : Categories)
732     Объявляет — TArray<ISettingsSectionPtr> Sections;
733     Вызывает Category->GetSections(Sections)
735     Перебор — for (const ISettingsSectionPtr& Section : Sections)
737       Вызывает Section->Import(*FilePath)
741   Вызывает SSettingsSectionHeader::ShowNotification(LOCTEXT("ImportSettingsSuccess", "Import settings succeeded"), SNotificationItem::CS_Success)
743 Иначе
745   Вызывает SSettingsSectionHeader::ShowNotification(LOCTEXT("ImportSettingsFailure", "Import settings failed"), SNotificationItem::CS_Fail)
748 Возвращает FReply::Handled()
```

<a id="sym-961791"></a>

## SSettingsEditor::GetSearchHintText

Source/Developer/SettingsEditor/Private/Widgets/SSettingsEditor.cpp, строка 751 · function

```
FText SSettingsEditor::GetSearchHintText() const
```

AST · строки 751–780

```
754 Объявляет — static const FText KeyBindSearch = LOCTEXT("KeyBindSearch", "(Press any key(s) to search)");
755 Если (bAutoDetectKeybind)
757   Возвращает KeyBindSearch
760 Объявляет — FText SectionText;
761 Если (const TSharedPtr<ISettingsSection> SelectedSection = Model->GetSelectedSection())
763   Записывает в SectionText значение SelectedSection->GetDisplayName()
765 Иначе
767   Записывает в SectionText значение LOCTEXT("SettingsAllSection", "all settings")
770 Если (SearchKey.IsEmpty())
772   Объявляет — static const FText HintFormat = LOCTEXT("SearchHintText", "Search in {0}...");
773   Возвращает FText::Format(HintFormat, SectionText)
775 Иначе
777   Объявляет — static const FText AdvancedHintFormat = LOCTEXT("SearchAdvancedHintText", "Search in {0} for {1}...");
778   Возвращает FText::Format(AdvancedHintFormat, SectionText, FText::FromString(SearchKey.ToLower()))
```

<a id="sym-961792"></a>

## SSettingsEditor::OnSearchTextChanged

Source/Developer/SettingsEditor/Private/Widgets/SSettingsEditor.cpp, строка 782 · function

```
void SSettingsEditor::OnSearchTextChanged(const FText & InText)
```

AST · строки 782–788

```
784 Если (SettingsView.IsValid())
786   Вызывает SetSearchFilter(InText)
```

<a id="sym-961793"></a>

## SSettingsEditor::OnSearchTextCommitted

Source/Developer/SettingsEditor/Private/Widgets/SSettingsEditor.cpp, строка 790 · function

```
void SSettingsEditor::OnSearchTextCommitted(const FText & InText,ETextCommit::Type InType)
```

AST · строки 790–796

```
792 Если (SettingsView.IsValid() && InType == ETextCommit::Type::OnCleared)
794   Вызывает SetSearchFilter(FText::GetEmpty())
```

<a id="sym-961794"></a>

## SSettingsEditor::OnAssetSearchSuggestionFilter

Source/Developer/SettingsEditor/Private/Widgets/SSettingsEditor.cpp, строка 798 · function

```
void SSettingsEditor::OnAssetSearchSuggestionFilter(const FText & InText,TArray<FAssetSearchBoxSuggestion> & OutSuggestion,FText & OutText)
```

AST · строки 798–869

```
800 Объявляет — const ISettingsEditorModule* SettingsEditorModule = FModuleManager::GetModulePtr<ISettingsEditorModule>(TEXT("SettingsEditor"));
801 Если (!SettingsEditorModule || !SettingsContainer)
803   Завершает вызов без значения
806 Объявляет — const TMap<FString, ISettingsEditorModule::FSearchTerm>* SearchTerms = SettingsEditorModule->FindSearchTerms(SettingsContainer->GetName());
807 Если (!SearchTerms)
809   Завершает вызов без значения
812 Объявляет — static const FText SettingsCategory = LOCTEXT("SettingsEditor", "Settings");
815 Объявляет — FString ActiveSearch;
816 Если (!SearchKey.IsEmpty())
818   Записывает в ActiveSearch значение FText::FormatOrdered(TokenCombineFormat, FText::FromString(SearchKey), InText).ToString()
820 Иначе
822   Записывает в ActiveSearch значение InText.ToString()
825 Объявляет — const FName SelectedSectionName = GetSelectedSectionName();
826 Перебор — for (const TPair<FString, ISettingsEditorModule::FSearchTerm>& SearchTerm : *SearchTerms)
828   Если (!SearchTerm.Value.PassesSectionFilter(SelectedSectionName))
830     Переходит к следующей итерации — continue;
835   Объявляет — const bool bActiveSearchContainsSearchTermKey = ActiveSearch.Contains(SearchTerm.Key);
836   Объявляет — const bool bSearchTermContainsActiveSearch = SearchTerm.Key.Contains(ActiveSearch);
837   Если (bActiveSearchContainsSearchTermKey || bSearchTermContainsActiveSearch)
839     Объявляет — FString SearchBase = !SearchKey.IsEmpty() ? TEXT("") : SearchTerm.Key.ToLower();
840     Объявляет — FString SearchSuggestion = SearchBase;
841     Объявляет — FText SearchSuggestionLabel;
842     Если (!SearchBase.IsEmpty() && !bActiveSearchContainsSearchTermKey)
844       Записывает в SearchSuggestionLabel значение FText::FromString(SearchBase)
845       Вызывает OutSuggestion.Add(FAssetSearchBoxSuggestion(SearchSuggestion, SearchSuggestionLabel, SettingsCategory))
848     Объявляет — FString SearchCopy = ActiveSearch;
849     Вызывает SearchCopy.RemoveFromStart(SearchTerm.Key.ToLower() + TEXT(" "))
851     Перебор — for (const FString& SearchValue : SearchTerm.Value.Values)
854       Если (bSearchTermContainsActiveSearch || SearchCopy.IsEmpty() || SearchValue.Contains(SearchCopy))
856         Записывает в SearchSuggestion значение SearchBase + TEXT(" \"") + SearchValue + TEXT("\"")
857         Записывает в SearchSuggestionLabel значение FText::FromString(SearchSuggestion)
858         Вызывает OutSuggestion.Add(FAssetSearchBoxSuggestion(SearchSuggestion, SearchSuggestionLabel, SettingsCategory))
865 Если (OutSuggestion.Num() == 1 && OutSuggestion[0].SuggestionString == InText.ToString())
867   Вызывает OutSuggestion.Reset()
```

<a id="sym-961795"></a>

## SSettingsEditor::OnAssetSearchSuggestionChosen

Source/Developer/SettingsEditor/Private/Widgets/SSettingsEditor.cpp, строка 871 · function

```
FText SSettingsEditor::OnAssetSearchSuggestionChosen(const FText & InText,const FString & InSuggestion)
```

AST · строки 871–905

```
873 Объявляет — FString CurrentSearch = InText.ToString();
877 Объявляет — int32 SpaceIndex;
878 Если (CurrentSearch.FindChar(' ', SpaceIndex))
880   Записывает в CurrentSearch значение CurrentSearch.RightChop(SpaceIndex + 1)
883 Если (!InSuggestion.Contains(CurrentSearch))
885   Перебор — for (const auto& Char : InSuggestion)
887     Если (!CurrentSearch.IsEmpty() && CurrentSearch[0] == Char)
889       Вызывает CurrentSearch.RemoveAt(0)
891     Иначе
893       Выходит из ближайшего цикла или switch — break;
897   Записывает в CurrentSearch значение InSuggestion + CurrentSearch
899 Иначе
901   Записывает в CurrentSearch значение InSuggestion
904 Возвращает FText::FromString(CurrentSearch)
```

<a id="sym-961796"></a>

## SSettingsEditor::FillSettingsFiltersSection

Source/Developer/SettingsEditor/Private/Widgets/SSettingsEditor.cpp, строка 907 · function

```
void SSettingsEditor::FillSettingsFiltersSection(UToolMenu * InMenu)
```

AST · строки 907–963

```
909 Если (!InMenu)
911   Завершает вызов без значения
914 Объявляет — const USettingsEditorMenuContext* Context = InMenu->FindContext<USettingsEditorMenuContext>();
915 Если (!Context)
917   Завершает вызов без значения
920 Объявляет — const TSharedPtr<SSettingsEditor> SettingsEditor = Context->GetSettingsEditor();
921 Если (!SettingsEditor)
923   Завершает вызов без значения
926 Объявляет — const ISettingsEditorModule* SettingsEditorModule = FModuleManager::GetModulePtr<ISettingsEditorModule>(TEXT("SettingsEditor"));
927 Если (!SettingsEditorModule || !SettingsEditor->SettingsContainer)
929   Завершает вызов без значения
932 Объявляет — const TMap<FString, ISettingsEditorModule::FSearchTerm>* SearchTerms = SettingsEditorModule->FindSearchTerms(SettingsEditor->SettingsContainer->GetName());
933 Если (!SearchTerms)
935   Завершает вызов без значения
938 Объявляет — FToolMenuSection& FiltersSection = InMenu->FindOrAddSection("Filters", LOCTEXT("FiltersLabel", "Filters"));
939 Перебор — for (const TPair<FString, ISettingsEditorModule::FSearchTerm>& SearchTerm : *SearchTerms)
941   Объявляет — FToolMenuEntry MenuEntry = CreateFiltersCheckboxEntry(SettingsEditorModule, Context, SearchTerm.Key, SearchTerm.Value.Values);
944   Если (!SearchTerm.Value.IconStyleSetName.IsNone() && !SearchTerm.Value.IconStyleName.IsNone())
946     Записывает в MenuEntry.Icon значение FSlateIcon(SearchTerm.Value.IconStyleSetName, SearchTerm.Value.IconStyleName)
948   Иначе
950     Записывает в MenuEntry.Icon значение FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.Filter")
954   Если (!SearchTerm.Value.Label.IsEmpty())
956     Записывает в MenuEntry.Label значение SearchTerm.Value.Label
959   Вызывает FiltersSection .AddEntry(MenuEntry) .SetShowInToolbarTopLevel(true)
```

<a id="sym-961797"></a>

## SSettingsEditor::CreateFiltersCheckboxEntry

Source/Developer/SettingsEditor/Private/Widgets/SSettingsEditor.cpp, строка 965 · function

```
FToolMenuEntry SSettingsEditor::CreateFiltersCheckboxEntry(const ISettingsEditorModule * InSettingsEditorModule,const USettingsEditorMenuContext * InContext,const FString & InKey,const TSet<FString> & InValues)
```

AST · строки 965–984

```
967 Объявляет — const TSharedPtr<SSettingsEditor> SettingsEditor = InContext->GetSettingsEditor();
968 Вызывает checkf(SettingsEditor.IsValid(), TEXT("SettingsEditor must be valid"))
969 Вызывает checkf(InSettingsEditorModule != nullptr, TEXT("SettingsEditorModule must be valid"))
971 Объявляет — FUIAction FilterAction;
972 Записывает в FilterAction.ExecuteAction значение FExecuteAction::CreateSP(SettingsEditor.Get(), &SSettingsEditor::ToggleSearchFilterAction, InKey)
973 Записывает в FilterAction.GetActionCheckState значение FGetActionCheckState::CreateSP(SettingsEditor.Get(), &SSettingsEditor::IsSearchFilterActive, InKey)
974 Записывает в FilterAction.IsActionVisibleDelegate значение FIsActionButtonVisible::CreateSP(SettingsEditor.Get(), &SSettingsEditor::IsSearchFilterVisible, InKey)
976 Возвращает FToolMenuEntry::InitToolBarButton( FName(InKey), FilterAction, FText::FromString(InKey), TAttribute<FText>::CreateSP(SettingsEditor.Get(), &SSettingsEditor::GetSearchFilterTooltip, InSettingsEditorModule, InKey), TAttribute<FSlateIcon>(), EUserInterfaceActionType::ToggleButton )
```

<a id="sym-961798"></a>

## SSettingsEditor::ToggleSearchFilterAction

Source/Developer/SettingsEditor/Private/Widgets/SSettingsEditor.cpp, строка 986 · function

```
void SSettingsEditor::ToggleSearchFilterAction(FString InFilter)
```

AST · строки 986–1007

```
988 Если (IsSearchFilterActive(InFilter) == ECheckBoxState::Unchecked)
990   Записывает в SearchKey значение InFilter
993   Объявляет — static const FText KeybindKey = NSLOCTEXT("InputBindingEditor", "SearchKeyKeybind", "KeyBind:");
994   Если (SearchKey == KeybindKey.ToString())
996     Записывает в bAutoDetectKeybind значение true
999 Иначе
1001   Записывает в bAutoDetectKeybind значение false
1002   Вызывает SearchKey.Reset()
1005 Вызывает SetSearchFilter(FText::GetEmpty())
1006 Вызывает FSlateApplication::Get().SetKeyboardFocus(SearchBox, EFocusCause::SetDirectly)
```

<a id="sym-961799"></a>

## SSettingsEditor::IsSearchFilterActive

Source/Developer/SettingsEditor/Private/Widgets/SSettingsEditor.cpp, строка 1009 · function

```
ECheckBoxState SSettingsEditor::IsSearchFilterActive(FString InFilter)
```

AST · строки 1009–1013

```
1011 Объявляет — const bool bSearchFilterActive = SearchKey.Equals(InFilter, ESearchCase::CaseSensitive);
1012 Возвращает bSearchFilterActive ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-961800"></a>

## SSettingsEditor::SetSearchFilter

Source/Developer/SettingsEditor/Private/Widgets/SSettingsEditor.cpp, строка 1015 · function

```
void SSettingsEditor::SetSearchFilter(const FText & InSearch,bool bInStrict)
```

AST · строки 1015–1030

```
1017 Объявляет — FText SearchText = InSearch;
1018 Если (bInStrict)
1020   Записывает в SearchText значение FText::FormatOrdered(TokenDelimiter, SearchText)
1023 Если (!SearchKey.IsEmpty())
1025   Записывает в SearchText значение FText::FormatOrdered(TokenCombineFormat, FText::FromString(SearchKey), SearchText)
1028 Вызывает SearchBox->SetText(InSearch)
1029 Вызывает SettingsView->SetSearchText(SearchText)
```

<a id="sym-961801"></a>

## SSettingsEditor::IsSearchFilterVisible

Source/Developer/SettingsEditor/Private/Widgets/SSettingsEditor.cpp, строка 1032 · function

```
bool SSettingsEditor::IsSearchFilterVisible(FString InSearchTerm) const
```

AST · строки 1032–1048

```
1034 Объявляет — ISettingsEditorModule* SettingsEditorModule = FModuleManager::GetModulePtr<ISettingsEditorModule>(TEXT("SettingsEditor"));
1035 Если (!SettingsEditorModule || !SettingsContainer || !Model)
1037   Возвращает false
1040 Объявляет — const ISettingsEditorModule::FSearchTerm* SearchTerm = SettingsEditorModule->FindSearchTerm(SettingsContainer->GetName(), InSearchTerm);
1041 Если (!SearchTerm || !SearchTerm->bShowFilter)
1043   Возвращает false
1046 Объявляет — const FName SectionName = GetSelectedSectionName();
1047 Возвращает SearchTerm->PassesSectionFilter(SectionName)
```

<a id="sym-961802"></a>

## SSettingsEditor::GetSelectedSectionName

Source/Developer/SettingsEditor/Private/Widgets/SSettingsEditor.cpp, строка 1050 · function

```
FName SSettingsEditor::GetSelectedSectionName() const
```

AST · строки 1050–1065

```
1052 Объявляет — FName SectionName = NAME_None;
1053 Если (!Model)
1055   Возвращает SectionName
1057 Объявляет — const TSharedPtr<ISettingsSection>& SelectedSection = Model->GetSelectedSection();
1058 Если (!SelectedSection)
1060   Возвращает SectionName
1063 Записывает в SectionName значение SelectedSection->GetName()
1064 Возвращает SectionName
```

<a id="sym-961803"></a>

## SSettingsEditor::GetSearchFilterTooltip

Source/Developer/SettingsEditor/Private/Widgets/SSettingsEditor.cpp, строка 1067 · function

```
FText SSettingsEditor::GetSearchFilterTooltip(const ISettingsEditorModule * InSettingsEditorModule,FString InKey) const
```

AST · строки 1067–1087

```
1069 Объявляет — static const FTextFormat TooltipFormat = INVTEXT("{0}\n{1}");
1070 Объявляет — static const FText StatusTooltipText = LOCTEXT("DisabledSearchFilterToolTip", "Filter disabled since it is not relevant to the selected section");
1071 Объявляет — static const FText DefaultTooltipText = LOCTEXT("SearchFilterToolTip", "Toggles search filter to only show entries relevant to the selected context");
1073 Объявляет — FText TooltipText = DefaultTooltipText;
1074 Если (SettingsContainer && InSettingsEditorModule != nullptr)
1076   Если (const ISettingsEditorModule::FSearchTerm* SearchTerms = InSettingsEditorModule->FindSearchTerm(SettingsContainer->GetName(), InKey))
1078     Если (!SearchTerms->Tooltip.IsEmpty())
1080       Записывает в TooltipText значение SearchTerms->Tooltip
1085 Объявляет — const bool bIsFilterEnabled = IsSearchFilterVisible(InKey);
1086 Возвращает bIsFilterEnabled ? TooltipText : FText::Format(TooltipFormat, TooltipText, StatusTooltipText)
```

<a id="sym-961804"></a>

## SSettingsEditor::OnSectionSelectionChanged

Source/Developer/SettingsEditor/Private/Widgets/SSettingsEditor.cpp, строка 1089 · function

```
void SSettingsEditor::OnSectionSelectionChanged(TSharedPtr<ISettingsSection> InSection)
```

Передаёт управление Model->SelectSection с аргументами InSection. Сам вызов записан как отдельная инструкция.

AST · строки 1089–1092

```
1091 Вызывает Model->SelectSection(InSection)
```

<a id="sym-961805"></a>

## SSettingsEditor::OnSearchKeyDownHandler

Source/Developer/SettingsEditor/Private/Widgets/SSettingsEditor.cpp, строка 1094 · function

```
FReply SSettingsEditor::OnSearchKeyDownHandler(const FGeometry & InGeometry,const FKeyEvent & InEvent)
```

AST · строки 1094–1125

```
1096 Если (bAutoDetectKeybind)
1098   Объявляет — const FInputChord InputChord(InEvent.GetKey(), InEvent.IsShiftDown(), InEvent.IsControlDown(), InEvent.IsAltDown(), InEvent.IsCommandDown());
1101   Если (!InEvent.GetKey().IsModifierKey())
1104     Вызывает FSlateApplication::Get().ClearKeyboardFocus(EFocusCause::Cleared)
1107     Вызывает FTSTicker::GetCoreTicker().AddTicker(FTickerDelegate::CreateSPLambda(this, [this](float)->bool { if (FSlateApplication::IsInitialized()) { FSlateApplication::Get().SetKeyboardFocus(SearchBox, EFocusCause::SetDirectly); } return false; // Stop }) )
1119   Объявляет — constexpr bool bStrictSearch = true;
1120   Вызывает SetSearchFilter(InputChord.GetInputText(), bStrictSearch)
1121   Возвращает FReply::Handled()
1124 Возвращает FReply::Unhandled()
```

<a id="sym-961806"></a>

## SSettingsEditor::OnSearchKeyDownHandler::__anonafbfb16d0802

Source/Developer/SettingsEditor/Private/Widgets/SSettingsEditor.cpp, строка 1108 · function

```
bool SSettingsEditor::OnSearchKeyDownHandler::__anonafbfb16d0802(float)
```

Лямбда AST · строки 1108–1114

```
1107 Захват лямбды — [this]
1109 Если (FSlateApplication::IsInitialized())
1111   Вызывает FSlateApplication::Get().SetKeyboardFocus(SearchBox, EFocusCause::SetDirectly)
1113 Возвращает false
```

<a id="sym-961807"></a>

## SSettingsEditor::OnSearchTermsChanged

Source/Developer/SettingsEditor/Private/Widgets/SSettingsEditor.cpp, строка 1127 · function

```
void SSettingsEditor::OnSearchTermsChanged(FName InContainerName,const FString & InKey)
```

AST · строки 1127–1142

```
1129 Если (MenuToolbarUpdateHandle.IsValid())
1131   Завершает вызов без значения
1134 Записывает в MenuToolbarUpdateHandle значение FTSTicker::GetCoreTicker().AddTicker( FTickerDelegate::CreateSPLambda(this, [this](float) { UpdateToolbarMenu(); MenuToolbarUpdateHandle.Reset(); return false; }) )
```

<a id="sym-961808"></a>

## SSettingsEditor::OnSearchTermsChanged::__anonafbfb16d0902

Source/Developer/SettingsEditor/Private/Widgets/SSettingsEditor.cpp, строка 1136 · function

```
SSettingsEditor::OnSearchTermsChanged::__anonafbfb16d0902(float)
```

Лямбда AST · строки 1136–1140

```
1135 Захват лямбды — [this]
1137 Вызывает UpdateToolbarMenu()
1138 Вызывает MenuToolbarUpdateHandle.Reset()
1139 Возвращает false
```

<a id="sym-961809"></a>

## SSettingsEditor::UpdateToolbarMenu

Source/Developer/SettingsEditor/Private/Widgets/SSettingsEditor.cpp, строка 1144 · function

```
void SSettingsEditor::UpdateToolbarMenu()
```

AST · строки 1144–1153

```
1146 Если (UToolMenus* ToolMenus = UToolMenus::Get())
1148   Объявляет — USettingsEditorMenuContext* MenuContext = NewObject<USettingsEditorMenuContext>();
1149   Записывает в MenuContext->SettingsEditorWeak значение SharedThis(this)
1150   Объявляет — const TSharedRef<SWidget> MenuWidget = ToolMenus->GenerateWidget(SettingsEditorToolbarName, FToolMenuContext(MenuContext));
1151   Вызывает MenuToolbarBox->SetContent(MenuWidget)
```

<a id="sym-961810"></a>

## SSettingsEditor::HandleSettingsViewEnabled

Source/Developer/SettingsEditor/Private/Widgets/SSettingsEditor.cpp, строка 1155 · function

```
bool SSettingsEditor::HandleSettingsViewEnabled() const
```

AST · строки 1155–1160

```
1157 Объявляет — ISettingsSectionPtr SelectedSection = Model->GetSelectedSection();
1159 Возвращает (SelectedSection.IsValid() && SelectedSection->CanEdit()) || bShowingAllSettings
```

<a id="sym-961811"></a>

## SSettingsEditor::HandleSettingsViewVisibility

Source/Developer/SettingsEditor/Private/Widgets/SSettingsEditor.cpp, строка 1163 · function

```
EVisibility SSettingsEditor::HandleSettingsViewVisibility() const
```

AST · строки 1163–1173

```
1165 Объявляет — ISettingsSectionPtr SelectedSection = Model->GetSelectedSection();
1167 Если (bShowingAllSettings || (SelectedSection.IsValid() && SelectedSection->GetSettingsObject().IsValid()))
1169   Возвращает EVisibility::Visible
1172 Возвращает EVisibility::Hidden
```

<a id="sym-961812"></a>

## SSettingsEditor::SLATE_BEGIN_ARGS

Source/Developer/SettingsEditor/Private/Widgets/SSettingsEditor.h, строка 45 · function

```
SSettingsEditor::SLATE_BEGIN_ARGS(SSettingsEditor)
```

AST · строки 45–45

```
45 Пустое тело функции.
```

<a id="sym-961813"></a>

## SSettingsEditor::Construct

Source/Developer/SettingsEditor/Private/Widgets/SSettingsEditor.h, строка 62 · prototype

```
void SSettingsEditor::Construct(const FArguments & InArgs,const ISettingsEditorModelRef & InModel)
```

[Разбор связанной реализации](symbols-0962.md#sym-961774)

Комментарий исходника

```
Constructs the widget.

@param InArgs The Slate argument list.
@param InModel The view model.
```

<a id="sym-961814"></a>

## SSettingsEditor::NotifyPostChange

Source/Developer/SettingsEditor/Private/Widgets/SSettingsEditor.h, строка 68 · prototype

```
void SSettingsEditor::NotifyPostChange(const FPropertyChangedEvent & PropertyChangedEvent,class FEditPropertyChain * PropertyThatChanged)
```

[Разбор связанной реализации](symbols-0962.md#sym-961780)

<a id="sym-961815"></a>

## SSettingsEditor::GetSelectedSettingsObject

Source/Developer/SettingsEditor/Private/Widgets/SSettingsEditor.h, строка 78 · prototype

```
TWeakObjectPtr<UObject> SSettingsEditor::GetSelectedSettingsObject() const
```

[Разбор связанной реализации](symbols-0962.md#sym-961783)

Комментарий исходника

```
Gets the settings object of the selected section, if any.

@return The settings object.
```

<a id="sym-961816"></a>

## SSettingsEditor::RecordPreferenceChangedAnalytics

Source/Developer/SettingsEditor/Private/Widgets/SSettingsEditor.h, строка 87 · prototype

```
void SSettingsEditor::RecordPreferenceChangedAnalytics(ISettingsSectionPtr SelectedSection,const FProperty * ChangedProperty) const
```

[Разбор связанной реализации](symbols-0962.md#sym-961784)

Комментарий исходника

```
Reports a preference changed event to the analytics system.

@param SelectedSection The currently selected settings section.
@param ChangedProperty The member property that changed.
```

<a id="sym-961817"></a>

## SSettingsEditor::FillSettingsFiltersSection

Source/Developer/SettingsEditor/Private/Widgets/SSettingsEditor.h, строка 93 · prototype

```
void SSettingsEditor::FillSettingsFiltersSection(UToolMenu * InMenu)
```

[Разбор связанной реализации](symbols-0962.md#sym-961796)

<a id="sym-961818"></a>

## SSettingsEditor::CreateFiltersCheckboxEntry

Source/Developer/SettingsEditor/Private/Widgets/SSettingsEditor.h, строка 94 · prototype

```
FToolMenuEntry SSettingsEditor::CreateFiltersCheckboxEntry(const ISettingsEditorModule * InSettingsEditorModule,const USettingsEditorMenuContext * InContext,const FString & InKey,const TSet<FString> & InValues)
```

[Разбор связанной реализации](symbols-0962.md#sym-961797)

<a id="sym-961819"></a>

## SSettingsEditor::HandleSettingsPropertyChanged

Source/Developer/SettingsEditor/Private/Widgets/SSettingsEditor.h, строка 96 · prototype

```
void SSettingsEditor::HandleSettingsPropertyChanged(UObject * InObjectBeingEdited,const FProperty * InMemberProperty,const FProperty * InChangedProperty)
```

[Разбор связанной реализации](symbols-0962.md#sym-961781)

<a id="sym-961820"></a>

## SSettingsEditor::HandleObjectTransacted

Source/Developer/SettingsEditor/Private/Widgets/SSettingsEditor.h, строка 97 · prototype

```
void SSettingsEditor::HandleObjectTransacted(UObject * InObject,const FTransactionObjectEvent & InTransactionEvent)
```

[Разбор связанной реализации](symbols-0962.md#sym-961782)

<a id="sym-961821"></a>

## SSettingsEditor::HandleModelSelectionChanged

Source/Developer/SettingsEditor/Private/Widgets/SSettingsEditor.h, строка 100 · prototype

```
void SSettingsEditor::HandleModelSelectionChanged()
```

[Разбор связанной реализации](symbols-0962.md#sym-961785)

Комментарий исходника

```
Callback for changing the selected settings section.
```

<a id="sym-961822"></a>

## SSettingsEditor::HandleSettingsBoxVisibility

Source/Developer/SettingsEditor/Private/Widgets/SSettingsEditor.h, строка 103 · prototype

```
EVisibility SSettingsEditor::HandleSettingsBoxVisibility() const
```

[Разбор связанной реализации](symbols-0962.md#sym-961787)

Комментарий исходника

```
Callback for determining the visibility of the settings box.
```

<a id="sym-961823"></a>

## SSettingsEditor::HandleSettingsViewEnabled

Source/Developer/SettingsEditor/Private/Widgets/SSettingsEditor.h, строка 106 · prototype

```
bool SSettingsEditor::HandleSettingsViewEnabled() const
```

[Разбор связанной реализации](symbols-0962.md#sym-961810)

Комментарий исходника

```
Callback for checking whether the settings view is enabled.
```

<a id="sym-961824"></a>

## SSettingsEditor::HandleSettingsViewVisibility

Source/Developer/SettingsEditor/Private/Widgets/SSettingsEditor.h, строка 109 · prototype

```
EVisibility SSettingsEditor::HandleSettingsViewVisibility() const
```

[Разбор связанной реализации](symbols-0962.md#sym-961811)

Комментарий исходника

```
Callback for determining the visibility of the settings view.
```

<a id="sym-961825"></a>

## SSettingsEditor::HandleExportButtonClicked

Source/Developer/SettingsEditor/Private/Widgets/SSettingsEditor.h, строка 112 · prototype

```
FReply SSettingsEditor::HandleExportButtonClicked()
```

[Разбор связанной реализации](symbols-0962.md#sym-961788)

Комментарий исходника

```
Callback for exporting all sections as a single ini.
```

<a id="sym-961826"></a>

## SSettingsEditor::HandleImportButtonClicked

Source/Developer/SettingsEditor/Private/Widgets/SSettingsEditor.h, строка 115 · prototype

```
FReply SSettingsEditor::HandleImportButtonClicked()
```

[Разбор связанной реализации](symbols-0962.md#sym-961790)

Комментарий исходника

```
Callback for importing all sections from a single ini.
```

<a id="sym-961827"></a>

## SSettingsEditor::GetSearchHintText

Source/Developer/SettingsEditor/Private/Widgets/SSettingsEditor.h, строка 117 · prototype

```
FText SSettingsEditor::GetSearchHintText() const
```

[Разбор связанной реализации](symbols-0962.md#sym-961791)

<a id="sym-961828"></a>

## SSettingsEditor::OnSearchTextChanged

Source/Developer/SettingsEditor/Private/Widgets/SSettingsEditor.h, строка 118 · prototype

```
void SSettingsEditor::OnSearchTextChanged(const FText & InText)
```

[Разбор связанной реализации](symbols-0962.md#sym-961792)

<a id="sym-961829"></a>

## SSettingsEditor::OnSearchTextCommitted

Source/Developer/SettingsEditor/Private/Widgets/SSettingsEditor.h, строка 119 · prototype

```
void SSettingsEditor::OnSearchTextCommitted(const FText & InText,ETextCommit::Type InType)
```

[Разбор связанной реализации](symbols-0962.md#sym-961793)

<a id="sym-961830"></a>

## SSettingsEditor::OnAssetSearchSuggestionFilter

Source/Developer/SettingsEditor/Private/Widgets/SSettingsEditor.h, строка 120 · prototype

```
void SSettingsEditor::OnAssetSearchSuggestionFilter(const FText & InText,TArray<FAssetSearchBoxSuggestion> & OutSuggestion,FText & OutText)
```

[Разбор связанной реализации](symbols-0962.md#sym-961794)

<a id="sym-961831"></a>

## SSettingsEditor::OnAssetSearchSuggestionChosen

Source/Developer/SettingsEditor/Private/Widgets/SSettingsEditor.h, строка 121 · prototype

```
FText SSettingsEditor::OnAssetSearchSuggestionChosen(const FText & InText,const FString & InSuggestion)
```

[Разбор связанной реализации](symbols-0962.md#sym-961795)

<a id="sym-961832"></a>

## SSettingsEditor::ToggleSearchFilterAction

Source/Developer/SettingsEditor/Private/Widgets/SSettingsEditor.h, строка 123 · prototype

```
void SSettingsEditor::ToggleSearchFilterAction(FString InFilter)
```

[Разбор связанной реализации](symbols-0962.md#sym-961798)

<a id="sym-961833"></a>

## SSettingsEditor::IsSearchFilterActive

Source/Developer/SettingsEditor/Private/Widgets/SSettingsEditor.h, строка 124 · prototype

```
ECheckBoxState SSettingsEditor::IsSearchFilterActive(FString InFilter)
```

[Разбор связанной реализации](symbols-0962.md#sym-961799)

<a id="sym-961834"></a>

## SSettingsEditor::SetSearchFilter

Source/Developer/SettingsEditor/Private/Widgets/SSettingsEditor.h, строка 125 · prototype

```
void SSettingsEditor::SetSearchFilter(const FText & InSearch,bool bInStrict=false)
```

[Разбор связанной реализации](symbols-0962.md#sym-961800)

<a id="sym-961835"></a>

## SSettingsEditor::IsSearchFilterVisible

Source/Developer/SettingsEditor/Private/Widgets/SSettingsEditor.h, строка 126 · prototype

```
bool SSettingsEditor::IsSearchFilterVisible(FString InSearchTerm) const
```

[Разбор связанной реализации](symbols-0962.md#sym-961801)

<a id="sym-961836"></a>

## SSettingsEditor::GetSelectedSectionName

Source/Developer/SettingsEditor/Private/Widgets/SSettingsEditor.h, строка 127 · prototype

```
FName SSettingsEditor::GetSelectedSectionName() const
```

[Разбор связанной реализации](symbols-0962.md#sym-961802)

<a id="sym-961837"></a>

## SSettingsEditor::GetSearchFilterTooltip

Source/Developer/SettingsEditor/Private/Widgets/SSettingsEditor.h, строка 128 · prototype

```
FText SSettingsEditor::GetSearchFilterTooltip(const ISettingsEditorModule * InSettingsEditorModule,FString InKey) const
```

[Разбор связанной реализации](symbols-0962.md#sym-961803)

<a id="sym-961838"></a>

## SSettingsEditor::OnSectionSelectionChanged

Source/Developer/SettingsEditor/Private/Widgets/SSettingsEditor.h, строка 130 · prototype

```
void SSettingsEditor::OnSectionSelectionChanged(TSharedPtr<ISettingsSection> InSection)
```

[Разбор связанной реализации](symbols-0962.md#sym-961804)

<a id="sym-961839"></a>

## SSettingsEditor::OnSearchKeyDownHandler

Source/Developer/SettingsEditor/Private/Widgets/SSettingsEditor.h, строка 131 · prototype

```
FReply SSettingsEditor::OnSearchKeyDownHandler(const FGeometry & InGeometry,const FKeyEvent & InEvent)
```

[Разбор связанной реализации](symbols-0962.md#sym-961805)

<a id="sym-961840"></a>

## SSettingsEditor::OnSearchTermsChanged

Source/Developer/SettingsEditor/Private/Widgets/SSettingsEditor.h, строка 132 · prototype

```
void SSettingsEditor::OnSearchTermsChanged(FName InContainerName,const FString & InKey)
```

[Разбор связанной реализации](symbols-0962.md#sym-961807)

<a id="sym-961841"></a>

## SSettingsEditor::UpdateToolbarMenu

Source/Developer/SettingsEditor/Private/Widgets/SSettingsEditor.h, строка 134 · prototype

```
void SSettingsEditor::UpdateToolbarMenu()
```

[Разбор связанной реализации](symbols-0962.md#sym-961809)

<a id="sym-961842"></a>

## SSettingsEditorCategoryItem::Construct

Source/Developer/SettingsEditor/Private/Widgets/SSettingsEditorCategoryItem.cpp, строка 18 · function

```
void SSettingsEditorCategoryItem::Construct(const FArguments & InArgs,const TSharedRef<STableViewBase> & InOwner,const TSharedRef<FTreeItem> & InItem)
```

AST · строки 18–87

```
20 Записывает в ItemWeak значение InItem
23 Объявляет — const auto bIsCategory = InItem->Category.IsValid() && !InItem->Section.IsValid();
24 Объявляет — const auto bIsAllCategory = !InItem->Category.IsValid() && !InItem->Section.IsValid();
26 Объявляет — FText Label;
27 Объявляет — FText ToolTipText;
28 Объявляет — FName BorderPaddingName;
29 Если (bIsAllCategory)
31   Записывает в Label значение LOCTEXT("AllPropertiesLink", "All Settings")
32   Записывает в ToolTipText значение LOCTEXT("AllPropertiesLink_Tooltip", "Show all settings")
33   Записывает в BorderPaddingName значение TEXT("CategoryTreeItem.Root.AllBackgroundPadding")
35 Иначе
35   Если (bIsCategory)
37     Записывает в Label значение InItem->Category->GetDisplayName()
38     Записывает в ToolTipText значение InItem->Category->GetDescription()
39     Записывает в BorderPaddingName значение TEXT("CategoryTreeItem.Root.BackgroundPadding")
41   Иначе
43     Записывает в Label значение InItem->Section->GetDisplayName()
44     Записывает в ToolTipText значение InItem->Section->GetDescription()
45     Записывает в BorderPaddingName значение TEXT("CategoryTreeItem.BackgroundPadding")
48 Операция — this->ChildSlot [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Right) .VAlign(VAlign_Fill) [ SNew(SExpanderArrow, SharedThis(this)) .IndentAmount(0) ] + SHorizontalBox::Slot() .FillWidth(1) [ SNew(SBorder) .Padding(FAppStyle::Get().GetMargin(BorderPaddingName)) .BorderImage(FStyleDefaults::GetNoBrush()) [ SNew(SHorizontalBox) // Category name +SHorizontalBox::Slot() .VAlign(VAlign_Center) .Padding(FAppStyle::Get().GetFloat("CategoryTreeItem.PaddingAmount")) [ SNew(STextBlock) .Text(Label) .ToolTipText(ToolTipText) .TextStyle(FAppStyle::Get(), (bIsCategory || bIsAllCategory) ? "CategoryTreeItem.Root.Text" : "CategoryTreeItem.Text") ] ] ] ]
81 Вызывает STableRow<TSharedPtr<FTreeItem>>::ConstructInternal( STableRow::FArguments() .Style(&FAppStyle::Get(), "SimpleTableView.Row") .ShowSelection(!bIsCategory), InOwner )
```

<a id="sym-961843"></a>

## SSettingsEditorCategoryItem::SLATE_BEGIN_ARGS

Source/Developer/SettingsEditor/Private/Widgets/SSettingsEditorCategoryItem.h, строка 29 · function

```
SSettingsEditorCategoryItem::SLATE_BEGIN_ARGS(SSettingsEditorCategoryItem)
```

AST · строки 29–30

```
30 Пустое тело функции.
```

<a id="sym-961844"></a>

## SSettingsEditorCategoryItem::SLATE_END_ARGS

Source/Developer/SettingsEditor/Private/Widgets/SSettingsEditorCategoryItem.h, строка 31 · prototype

```
SSettingsEditorCategoryItem::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-961845"></a>

## SSettingsEditorCategoryTree::Construct

Source/Developer/SettingsEditor/Private/Widgets/SSettingsEditorCategoryTree.cpp, строка 15 · function

```
void SSettingsEditorCategoryTree::Construct(const FArguments & InArgs,const TSharedPtr<ISettingsContainer> & InSettingsContainer)
```

AST · строки 15–48

```
17 Вызывает checkf(InSettingsContainer.IsValid(), TEXT("Settings container must be valid"))
18 Записывает в SettingsContainer значение InSettingsContainer
19 Записывает в OnSelectionChanged значение InArgs._OnSelectionChanged
21 Операция — ChildSlot .VAlign(VAlign_Fill) [ SAssignNew(TreeView, STreeView<TSharedPtr<FTreeItem>>) .TreeViewStyle(&FAppStyle::Get().GetWidgetStyle<FTableViewStyle>("SimpleListView")) .SelectionMode(ESelectionMode::Single) .ClearSelectionOnClick(false) .TreeItemsSource(&TreeItemsSource) .OnIsSelectableOrNavigable(this, &SSettingsEditorCategoryTree::OnIsSelectable) .OnGenerateRow(this, &SSettingsEditorCategoryTree::OnTreeGenerateRow) .OnGetChildren(this, &SSettingsEditorCategoryTree::OnTreeGetChildren) .OnSelectionChanged(this, &SSettingsEditorCategoryTree::OnTreeSelectionChanged) ]
35 Вызывает UpdateTreeItemsSource()
37 Если (InArgs._InitialSelection.IsValid())
39   Вызывает SetSelectionInternal(InArgs._InitialSelection)
41 Иначе
43   Вызывает SetSelectionInternal(/** Section */nullptr)
46 Вызывает SettingsContainer->OnCategoryModified().AddSP(this, &SSettingsEditorCategoryTree::OnCategoryModified)
47 Вызывает FInternationalization::Get().OnCultureChanged().AddSP(this, &SSettingsEditorCategoryTree::OnCultureChanged)
```

<a id="sym-961846"></a>

## SSettingsEditorCategoryTree::~SSettingsEditorCategoryTree

Source/Developer/SettingsEditor/Private/Widgets/SSettingsEditorCategoryTree.cpp, строка 50 · function

```
SSettingsEditorCategoryTree::~SSettingsEditorCategoryTree()
```

AST · строки 50–57

```
52 Если (SettingsContainer)
54   Вызывает SettingsContainer->OnCategoryModified().RemoveAll(this)
56 Вызывает FInternationalization::Get().OnCultureChanged().RemoveAll(this)
```

<a id="sym-961847"></a>

## SSettingsEditorCategoryTree::SetSelection

Source/Developer/SettingsEditor/Private/Widgets/SSettingsEditorCategoryTree.cpp, строка 59 · function

```
void SSettingsEditorCategoryTree::SetSelection(TSharedPtr<ISettingsSection> InSection)
```

AST · строки 59–67

```
61 Если (TreeView->GetNumItemsSelected() == 1 && GetSelectedSection() == InSection)
63   Завершает вызов без значения
66 Вызывает SetSelectionInternal(InSection)
```

<a id="sym-961848"></a>

## SSettingsEditorCategoryTree::GetSelectedSection

Source/Developer/SettingsEditor/Private/Widgets/SSettingsEditorCategoryTree.cpp, строка 69 · function

```
TSharedPtr<ISettingsSection> SSettingsEditorCategoryTree::GetSelectedSection() const
```

AST · строки 69–73

```
71 Объявляет — TArray<TSharedPtr<FTreeItem>> SelectedItems = TreeView->GetSelectedItems();
72 Возвращает SelectedItems.IsValidIndex(0) && SelectedItems[0].IsValid() ? SelectedItems[0]->Section : nullptr
```

<a id="sym-961849"></a>

## SSettingsEditorCategoryTree::ForEachSection

Source/Developer/SettingsEditor/Private/Widgets/SSettingsEditorCategoryTree.cpp, строка 75 · function

```
void SSettingsEditorCategoryTree::ForEachSection(TFunctionRef<bool (const TSharedPtr<ISettingsSection> &)> InFunctor)
```

AST · строки 75–103

```
77 Перебор — for (const TSharedPtr<FTreeItem>& TreeItem : TreeItemsSource)
79   Если (!TreeItem.IsValid() || !TreeItem->Category.IsValid())
81     Переходит к следующей итерации — continue;
85   Если (TreeItem->Children.IsEmpty())
87     Вызывает OnTreeGetChildren(TreeItem, TreeItem->Children)
90   Перебор — for (const TSharedPtr<FTreeItem>& ChildItem : TreeItem->Children)
92     Если (!ChildItem.IsValid() || !ChildItem->Section.IsValid())
94       Переходит к следующей итерации — continue;
97     Если (!InFunctor(ChildItem->Section))
99       Завершает вызов без значения
```

<a id="sym-961850"></a>

## SSettingsEditorCategoryTree::OnTreeGenerateRow

Source/Developer/SettingsEditor/Private/Widgets/SSettingsEditorCategoryTree.cpp, строка 105 · function

```
TSharedRef<ITableRow> SSettingsEditorCategoryTree::OnTreeGenerateRow(TSharedPtr<FTreeItem> InItem,const TSharedRef<STableViewBase> & InOwnerTable)
```

AST · строки 105–108

```
107 Возвращает SNew(SSettingsEditorCategoryItem, InOwnerTable, InItem.ToSharedRef())
```

<a id="sym-961851"></a>

## SSettingsEditorCategoryTree::OnTreeGetChildren

Source/Developer/SettingsEditor/Private/Widgets/SSettingsEditorCategoryTree.cpp, строка 110 · function

```
void SSettingsEditorCategoryTree::OnTreeGetChildren(TSharedPtr<FTreeItem> InItem,TArray<TSharedPtr<FTreeItem>> & OutChildren)
```

AST с фрагментами · строки 110–164

```
113 Если (!InItem.IsValid() || !InItem->Category.IsValid() || InItem->Section.IsValid())
115   Завершает вызов без значения
119 Если (!InItem->Children.IsEmpty())
121   Записывает в OutChildren значение InItem->Children
122   Завершает вызов без значения
125 Объявляет — TArray<TSharedPtr<ISettingsSection>> CategorySections;
126 Вызывает InItem->Category->GetSections(CategorySections)
129 Операция — struct FSectionSortPredicate { FORCEINLINE bool operator()(const TSharedPtr<ISettingsSection>& InSectionA, const TSharedPtr<ISettingsSection>& InSectionB) const { if (!InSectionA.IsValid() && !InSectionB.IsValid()) { return false; } if (InSectionA.IsValid() != InSectionB.IsValid()) { return InSectionB.IsValid(); } return (InSectionA->GetDisplayName().CompareTo(InSectionB->GetDisplayName()) < 0); } }
147 Вызывает CategorySections.Sort(FSectionSortPredicate())
149 Вызывает InItem->Children.Reserve(CategorySections.Num())
150 Перебор — for (const TSharedPtr<ISettingsSection>& CategorySection : CategorySections)
152   Если (!CategorySection.IsValid())
154     Переходит к следующей итерации — continue;
157   Объявляет — TSharedPtr<FTreeItem> NewTreeItem = MakeShared<FTreeItem>();
158   Записывает в NewTreeItem->Category значение InItem->Category
159   Записывает в NewTreeItem->Section значение CategorySection
160   Вызывает InItem->Children.Add(NewTreeItem)
163 Записывает в OutChildren значение InItem->Children
```

<a id="sym-961852"></a>

## SSettingsEditorCategoryTree::OnTreeGetChildren::FSectionSortPredicate::operator ()

Source/Developer/SettingsEditor/Private/Widgets/SSettingsEditorCategoryTree.cpp, строка 131 · function

```
bool SSettingsEditorCategoryTree::OnTreeGetChildren::FSectionSortPredicate::operator ()(const TSharedPtr<ISettingsSection> & InSectionA,const TSharedPtr<ISettingsSection> & InSectionB) const
```

AST · строки 131–144

```
133 Если (!InSectionA.IsValid() && !InSectionB.IsValid())
135   Возвращает false
138 Если (InSectionA.IsValid() != InSectionB.IsValid())
140   Возвращает InSectionB.IsValid()
143 Возвращает (InSectionA->GetDisplayName().CompareTo(InSectionB->GetDisplayName()) < 0)
```

<a id="sym-961853"></a>

## SSettingsEditorCategoryTree::OnTreeSelectionChanged

Source/Developer/SettingsEditor/Private/Widgets/SSettingsEditorCategoryTree.cpp, строка 166 · function

```
void SSettingsEditorCategoryTree::OnTreeSelectionChanged(TSharedPtr<FTreeItem> InItem,ESelectInfo::Type InSelectInfo)
```

AST · строки 166–174

```
168 Если (!InItem.IsValid())
170   Завершает вызов без значения
173 Вызывает OnSelectionChanged.ExecuteIfBound(InItem->Section)
```

<a id="sym-961854"></a>

## SSettingsEditorCategoryTree::OnIsSelectable

Source/Developer/SettingsEditor/Private/Widgets/SSettingsEditorCategoryTree.cpp, строка 176 · function

```
bool SSettingsEditorCategoryTree::OnIsSelectable(TSharedPtr<UE::SettingsEditor::Private::FTreeItem> InItem)
```

AST · строки 176–187

```
178 Если (!InItem.IsValid())
180   Возвращает false
184 Объявляет — const bool bValidSection = InItem->Category.IsValid() && InItem->Section.IsValid();
185 Объявляет — const bool bAllSections = !InItem->Category.IsValid() && !InItem->Section.IsValid();
186 Возвращает bValidSection || bAllSections
```

<a id="sym-961855"></a>

## SSettingsEditorCategoryTree::UpdateTreeItemsSource

Source/Developer/SettingsEditor/Private/Widgets/SSettingsEditorCategoryTree.cpp, строка 189 · function

```
void SSettingsEditorCategoryTree::UpdateTreeItemsSource()
```

AST · строки 189–231

```
191 Вызывает TreeItemsSource.Reset()
193 Если (!SettingsContainer.IsValid())
195   Завершает вызов без значения
198 Объявляет — TArray<TSharedPtr<ISettingsCategory>> Categories;
199 Вызывает SettingsContainer->GetCategories(Categories)
201 Вызывает TreeItemsSource.Reserve(Categories.Num() + 1)
205 Объявляет — TSharedPtr<FTreeItem> AllTreeItem = MakeShared<FTreeItem>();
206 Записывает в AllTreeItem->Category значение nullptr
207 Записывает в AllTreeItem->Section значение nullptr
208 Вызывает TreeItemsSource.Add(AllTreeItem)
211 Перебор — for (const TSharedPtr<ISettingsCategory>& Category : Categories)
213   Если (!Category.IsValid())
215     Переходит к следующей итерации — continue;
218   Объявляет — TSharedPtr<FTreeItem> NewTreeItem = MakeShared<FTreeItem>();
219   Записывает в NewTreeItem->Category значение Category
220   Записывает в NewTreeItem->Section значение nullptr
221   Вызывает TreeItemsSource.Add(NewTreeItem)
224 Вызывает TreeView->RequestTreeRefresh()
227 Перебор — for (const TSharedPtr<FTreeItem>& Item : TreeItemsSource)
229   Вызывает TreeView->SetItemExpansion(Item.ToSharedRef(), true)
```

<a id="sym-961856"></a>

## SSettingsEditorCategoryTree::OnCultureChanged

Source/Developer/SettingsEditor/Private/Widgets/SSettingsEditorCategoryTree.cpp, строка 233 · function

```
void SSettingsEditorCategoryTree::OnCultureChanged()
```

Передаёт управление RefreshTreeItems без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 233–236

```
235 Вызывает RefreshTreeItems()
```

<a id="sym-961857"></a>

## SSettingsEditorCategoryTree::OnCategoryModified

Source/Developer/SettingsEditor/Private/Widgets/SSettingsEditorCategoryTree.cpp, строка 238 · function

```
void SSettingsEditorCategoryTree::OnCategoryModified(const FName & InCategory)
```

AST · строки 238–255

```
240 Если (CategoryUpdateDelegate.IsValid())
242   Завершает вызов без значения
245 Записывает в CategoryUpdateDelegate значение FTSTicker::GetCoreTicker().AddTicker( FTickerDelegate::CreateSPLambda(this, [this](float)->bool { CategoryUpdateDelegate.Reset(); RefreshTreeItems(); return false; // stop } ) )
```

<a id="sym-961858"></a>

## SSettingsEditorCategoryTree::OnCategoryModified::__anon2584b5db0102

Source/Developer/SettingsEditor/Private/Widgets/SSettingsEditorCategoryTree.cpp, строка 248 · function

```
bool SSettingsEditorCategoryTree::OnCategoryModified::__anon2584b5db0102(float)
```

Лямбда AST · строки 248–252

```
247 Захват лямбды — [this]
249 Вызывает CategoryUpdateDelegate.Reset()
250 Вызывает RefreshTreeItems()
251 Возвращает false
```

<a id="sym-961859"></a>

## SSettingsEditorCategoryTree::RefreshTreeItems

Source/Developer/SettingsEditor/Private/Widgets/SSettingsEditorCategoryTree.cpp, строка 257 · function

```
void SSettingsEditorCategoryTree::RefreshTreeItems()
```

AST · строки 257–262

```
259 Объявляет — const TSharedPtr<ISettingsSection> SelectedSection = GetSelectedSection();
260 Вызывает UpdateTreeItemsSource()
261 Вызывает SetSelectionInternal(SelectedSection)
```

<a id="sym-961860"></a>

## SSettingsEditorCategoryTree::SetSelectionInternal

Source/Developer/SettingsEditor/Private/Widgets/SSettingsEditorCategoryTree.cpp, строка 264 · function

```
void SSettingsEditorCategoryTree::SetSelectionInternal(TSharedPtr<ISettingsSection> InSection)
```

AST · строки 264–301

```
267 Если (!InSection.IsValid())
269   Если (TreeItemsSource.IsValidIndex(0))
271     Вызывает TreeView->SetSelection(TreeItemsSource[0], ESelectInfo::Direct)
273   Завершает вызов без значения
276 Объявляет — const TSharedPtr<ISettingsCategory> SettingsCategory = InSection->GetCategory().Pin();
277 Перебор — for (const TSharedPtr<FTreeItem>& TreeItem : TreeItemsSource)
279   Если (!TreeItem.IsValid())
281     Переходит к следующей итерации — continue;
284   Если (TreeItem->Category == SettingsCategory)
286     Перебор — for (const TSharedPtr<FTreeItem>& ChildItem : TreeItem->Children)
288       Если (!ChildItem.IsValid())
290         Переходит к следующей итерации — continue;
293       Если (ChildItem->Section == InSection)
295         Вызывает TreeView->SetSelection(ChildItem, ESelectInfo::Direct)
296         Завершает вызов без значения
```

<a id="sym-961861"></a>

## SSettingsEditorCategoryTree::DECLARE_DELEGATE_OneParam

Source/Developer/SettingsEditor/Private/Widgets/SSettingsEditorCategoryTree.h, строка 23 · function

```
SSettingsEditorCategoryTree::DECLARE_DELEGATE_OneParam(FOnSelectionChanged,TSharedPtr<ISettingsSection>)
```

Границы Ctags · строки 23–26

```
26 Пустое тело функции.
```

<a id="sym-961862"></a>

## SSettingsEditorCategoryTree::SLATE_EVENT

Source/Developer/SettingsEditor/Private/Widgets/SSettingsEditorCategoryTree.h, строка 28 · prototype

```
SSettingsEditorCategoryTree::SLATE_EVENT(FOnSelectionChanged,OnSelectionChanged)
```

[Одноимённые определения макроса](macros.md#macro-1810)

Комментарий исходника

```
Delegate for when selection has changed
```

<a id="sym-961863"></a>

## SSettingsEditorCategoryTree::SetSelection

Source/Developer/SettingsEditor/Private/Widgets/SSettingsEditorCategoryTree.h, строка 36 · prototype

```
void SSettingsEditorCategoryTree::SetSelection(TSharedPtr<ISettingsSection> InSection)
```

[Разбор связанной реализации](symbols-0962.md#sym-961847)

<a id="sym-961864"></a>

## SSettingsEditorCategoryTree::GetSelectedSection

Source/Developer/SettingsEditor/Private/Widgets/SSettingsEditorCategoryTree.h, строка 37 · prototype

```
TSharedPtr<ISettingsSection> SSettingsEditorCategoryTree::GetSelectedSection() const
```

[Разбор связанной реализации](symbols-0962.md#sym-961848)

<a id="sym-961865"></a>

## SSettingsEditorCategoryTree::ForEachSection

Source/Developer/SettingsEditor/Private/Widgets/SSettingsEditorCategoryTree.h, строка 39 · prototype

```
void SSettingsEditorCategoryTree::ForEachSection(TFunctionRef<bool (const TSharedPtr<ISettingsSection> &)> InFunctor)
```

[Разбор связанной реализации](symbols-0962.md#sym-961849)

<a id="sym-961866"></a>

## SSettingsEditorCategoryTree::OnTreeGenerateRow

Source/Developer/SettingsEditor/Private/Widgets/SSettingsEditorCategoryTree.h, строка 42 · prototype

```
TSharedRef<ITableRow> SSettingsEditorCategoryTree::OnTreeGenerateRow(TSharedPtr<UE::SettingsEditor::Private::FTreeItem> InItem,const TSharedRef<STableViewBase> & InOwnerTable)
```

Реализация для этой записи пока не установлена.

<a id="sym-961867"></a>

## SSettingsEditorCategoryTree::OnTreeGetChildren

Source/Developer/SettingsEditor/Private/Widgets/SSettingsEditorCategoryTree.h, строка 43 · prototype

```
void SSettingsEditorCategoryTree::OnTreeGetChildren(TSharedPtr<UE::SettingsEditor::Private::FTreeItem> InItem,TArray<TSharedPtr<UE::SettingsEditor::Private::FTreeItem>> & OutChildren)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 87](symbols-0962.md#sym-961849)

<a id="sym-961868"></a>

## SSettingsEditorCategoryTree::OnTreeSelectionChanged

Source/Developer/SettingsEditor/Private/Widgets/SSettingsEditorCategoryTree.h, строка 44 · prototype

```
void SSettingsEditorCategoryTree::OnTreeSelectionChanged(TSharedPtr<UE::SettingsEditor::Private::FTreeItem> InItem,ESelectInfo::Type InSelectInfo)
```

Реализация для этой записи пока не установлена.

<a id="sym-961869"></a>

## SSettingsEditorCategoryTree::OnIsSelectable

Source/Developer/SettingsEditor/Private/Widgets/SSettingsEditorCategoryTree.h, строка 45 · prototype

```
bool SSettingsEditorCategoryTree::OnIsSelectable(TSharedPtr<UE::SettingsEditor::Private::FTreeItem> InItem)
```

[Разбор связанной реализации](symbols-0962.md#sym-961854)

<a id="sym-961870"></a>

## SSettingsEditorCategoryTree::UpdateTreeItemsSource

Source/Developer/SettingsEditor/Private/Widgets/SSettingsEditorCategoryTree.h, строка 46 · prototype

```
void SSettingsEditorCategoryTree::UpdateTreeItemsSource()
```

[Разбор связанной реализации](symbols-0962.md#sym-961855)

<a id="sym-961871"></a>

## SSettingsEditorCategoryTree::OnCultureChanged

Source/Developer/SettingsEditor/Private/Widgets/SSettingsEditorCategoryTree.h, строка 49 · prototype

```
void SSettingsEditorCategoryTree::OnCultureChanged()
```

[Разбор связанной реализации](symbols-0962.md#sym-961856)

Комментарий исходника

```
Callback for when the user's culture has changed.
```

<a id="sym-961872"></a>

## SSettingsEditorCategoryTree::OnCategoryModified

Source/Developer/SettingsEditor/Private/Widgets/SSettingsEditorCategoryTree.h, строка 52 · prototype

```
void SSettingsEditorCategoryTree::OnCategoryModified(const FName & InCategory)
```

[Разбор связанной реализации](symbols-0962.md#sym-961857)

Комментарий исходника

```
Callback for the modification of categories in the settings container.
```

<a id="sym-961873"></a>

## SSettingsEditorCategoryTree::RefreshTreeItems

Source/Developer/SettingsEditor/Private/Widgets/SSettingsEditorCategoryTree.h, строка 54 · prototype

```
void SSettingsEditorCategoryTree::RefreshTreeItems()
```

[Разбор связанной реализации](symbols-0962.md#sym-961859)

<a id="sym-961874"></a>

## SSettingsEditorCategoryTree::SetSelectionInternal

Source/Developer/SettingsEditor/Private/Widgets/SSettingsEditorCategoryTree.h, строка 56 · prototype

```
void SSettingsEditorCategoryTree::SetSelectionInternal(TSharedPtr<ISettingsSection> InSection)
```

[Разбор связанной реализации](symbols-0962.md#sym-961860)

<a id="sym-961875"></a>

## SSettingsSectionHeader::ShowNotification

Source/Developer/SettingsEditor/Private/Widgets/SSettingsSectionHeader.cpp, строка 29 · function

```
void SSettingsSectionHeader::ShowNotification(const FText & InText,SNotificationItem::ECompletionState InCompletionState,FString InNavigateTo)
```

AST · строки 29–52

```
31 Объявляет — FNotificationInfo Notification(InText);
32 Записывает в Notification.ExpireDuration значение 10.f
33 Записывает в Notification.bFireAndForget значение true
34 Записывает в Notification.bUseSuccessFailIcons значение false
36 Если (!InNavigateTo.IsEmpty())
38   Записывает в Notification.Hyperlink значение FSimpleDelegate::CreateLambda([InNavigateTo]() { IPlatformFile& PlatformFile = FPlatformFileManager::Get().GetPlatformFile(); if (PlatformFile.FileExists(*InNavigateTo) || PlatformFile.DirectoryExists(*InNavigateTo)) { // Navigate in explorer FPlatformProcess::ExploreFolder(*InNavigateTo); } } )
48   Записывает в Notification.HyperlinkText значение LOCTEXT("NavigateToFile", "Navigate to file")
51 Вызывает FSlateNotificationManager::Get().AddNotification(Notification)->SetCompletionState(InCompletionState)
```

<a id="sym-961876"></a>

## SSettingsSectionHeader::ShowNotification::__anona6d31a640102

Source/Developer/SettingsEditor/Private/Widgets/SSettingsSectionHeader.cpp, строка 39 · function

```
SSettingsSectionHeader::ShowNotification::__anona6d31a640102()
```

Лямбда AST · строки 39–46

```
38 Захват лямбды — [InNavigateTo]
40 Объявляет — IPlatformFile& PlatformFile = FPlatformFileManager::Get().GetPlatformFile();
41 Если (PlatformFile.FileExists(*InNavigateTo) || PlatformFile.DirectoryExists(*InNavigateTo))
44   Вызывает FPlatformProcess::ExploreFolder(*InNavigateTo)
```

<a id="sym-961877"></a>

## SSettingsSectionHeader::Construct

Source/Developer/SettingsEditor/Private/Widgets/SSettingsSectionHeader.cpp, строка 54 · function

```
void SSettingsSectionHeader::Construct(const FArguments & InArgs,const UObject * InSettingsObject,ISettingsEditorModelPtr InModel,TSharedPtr<IDetailsView> InDetailsView,const TSharedPtr<ITableRow> & InTableRow)
```

AST · строки 54–186

```
56 Записывает в Model значение InModel
57 Записывает в SettingsObject значение MakeWeakObjectPtr(const_cast<UObject*>(InSettingsObject))
58 Записывает в SettingsSection значение Model->GetSectionFromSectionObject(InSettingsObject)
59 Записывает в DetailsView значение InDetailsView
60 Записывает в TableRow значение InTableRow
62 Вызывает Model->OnSelectionChanged().AddSP(this, &SSettingsSectionHeader::OnSettingsSelectionChanged)
65 Записывает в FileWatcherWidget значение SNew(SSettingsEditorCheckoutNotice) .Visibility(this, &SSettingsSectionHeader::GetCheckoutNoticeVisibility) .OnFileProbablyModifiedExternally(this, &SSettingsSectionHeader::HandleCheckoutNoticeFileProbablyModifiedExternally) .ConfigFilePath(this, &SSettingsSectionHeader::HandleCheckoutNoticeConfigFilePath)
72 Операция — ChildSlot .Padding(FMargin(0.0f, 8.0f, 0.0f, 5.0f)) [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() [ SNew(SVerticalBox) +SVerticalBox::Slot() .FillHeight(1.0f) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .VAlign(VAlign_Center) .Padding(2.0f, 2.0f, 2.0f, 2.0f) .AutoWidth() [ SNew(SExpanderArrow, InTableRow) ] + SHorizontalBox::Slot()// category title [ SNew(STextBlock) .Font(FAppStyle::GetFontStyle("SettingsEditor.CatgoryAndSectionFont")) .Text(GetSettingsBoxTitleText()) .OverflowPolicy(ETextOverflowPolicy::MiddleEllipsis) ] ] +SVerticalBox::Slot() .Padding(FMargin(0.f, 8.f, 0.f, 0.f)) .AutoHeight() .MinHeight(TAttribute<float>(this, &SSettingsSectionHeader::GetDescriptionRowMinHeight)) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .FillWidth(1.0f) .VAlign(VAlign_Fill) .Padding(20.0f, 0.0f, 0.0f, 0.0f) [ SNew(SBorder) .Padding(2.f, 0.f, 0.f, 0.f) .VAlign(VAlign_Center) .BorderImage(FAppStyle::GetBrush("NoBorder")) .Visibility(this, &SSettingsSectionHeader::GetContentVisibility) [ // category description SNew(STextBlock) .ColorAndOpacity(FSlateColor::UseSubduedForeground()) .Text(GetSettingsBoxDescriptionText()) .OverflowPolicy(ETextOverflowPolicy::Ellipsis) ] ] + SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Right) .VAlign(VAlign_Center) .Padding(16.0f, 0.0f, 0.0f, 0.0f) [ SNew(SHorizontalBox) .Visibility(this, &SSettingsSectionHeader::GetButtonRowVisibility) +SHorizontalBox::Slot() [ // set as default button SNew(SButton) .Visibility(this, &SSettingsSectionHeader::HandleSetAsDefaultButtonVisibility) .IsEnabled(this, &SSettingsSectionHeader::HandleSetAsDefaultButtonEnabled) .OnClicked(this, &SSettingsSectionHeader::HandleSetAsDefaultButtonClicked) .Text(LOCTEXT("SaveDefaultsButtonText", "Set as Default")) .ToolTipText(LOCTEXT("SaveDefaultsButtonTooltip", "Save the values below as the new default settings")) ] +SHorizontalBox::Slot() .AutoWidth() .Padding(8.0f, 0.0f, 0.0f, 0.0f) [ // import button SNew(SButton) .IsEnabled(this, &SSettingsSectionHeader::HandleImportButtonEnabled) .OnClicked(this, &SSettingsSectionHeader::HandleImportButtonClicked) .Text(LOCTEXT("ImportButtonText", "Import...")) .ToolTipText(LOCTEXT("ImportButtonTooltip", "Import these settings from a file on your computer")) ] +SHorizontalBox::Slot() .AutoWidth() .Padding(8.0f, 0.0f, 0.0f, 0.0f) [ // export button SNew(SButton) .IsEnabled(this, &SSettingsSectionHeader::HandleExportButtonEnabled) .OnClicked(this, &SSettingsSectionHeader::HandleExportButtonClicked) .Text(LOCTEXT("ExportButtonText", "Export...")) .ToolTipText(LOCTEXT("ExportButtonTooltip", "Export these settings to a file on your computer")) ] +SHorizontalBox::Slot() .AutoWidth() .Padding(8.0f, 0.0f, 0.0f, 0.0f) [ // reset defaults button SNew(SButton) .Visibility(this, &SSettingsSectionHeader::HandleSetAsDefaultButtonVisibility) .IsEnabled(this, &SSettingsSectionHeader::HandleResetToDefaultsButtonEnabled) .OnClicked(this, &SSettingsSectionHeader::HandleResetDefaultsButtonClicked) .Text(LOCTEXT("ResetDefaultsButtonText", "Reset to Defaults")) .ToolTipText(LOCTEXT("ResetDefaultsButtonTooltip", "Reset the settings below to their default values")) ] ] ] ] + SVerticalBox::Slot() .AutoHeight() .Padding(0.0f, 8.0f, 0.0f, 0.0f) [ FileWatcherWidget.ToSharedRef() ] ]
```

<a id="sym-961878"></a>

## SSettingsSectionHeader::GetSettingsBoxTitleText

Source/Developer/SettingsEditor/Private/Widgets/SSettingsSectionHeader.cpp, строка 188 · function

```
FText SSettingsSectionHeader::GetSettingsBoxTitleText() const
```

AST · строки 188–197

```
190 Если (SettingsSection.IsValid())
192   Объявляет — static const FText TitleFmt = FText::FromString(TEXT("{0} - {1}"));
193   Возвращает FText::Format(TitleFmt, SettingsSection->GetCategory().Pin()->GetDisplayName(), SettingsSection->GetDisplayName())
196 Возвращает FText::GetEmpty()
```

<a id="sym-961879"></a>

## SSettingsSectionHeader::GetSettingsBoxDescriptionText

Source/Developer/SettingsEditor/Private/Widgets/SSettingsSectionHeader.cpp, строка 199 · function

```
FText SSettingsSectionHeader::GetSettingsBoxDescriptionText() const
```

AST · строки 199–207

```
201 Если (SettingsSection.IsValid())
203   Возвращает SettingsSection->GetDescription()
206 Возвращает FText::GetEmpty()
```

<a id="sym-961880"></a>

## SSettingsSectionHeader::GetButtonRowVisibility

Source/Developer/SettingsEditor/Private/Widgets/SSettingsSectionHeader.cpp, строка 209 · function

```
EVisibility SSettingsSectionHeader::GetButtonRowVisibility() const
```

AST · строки 209–221

```
211 Объявляет — const EVisibility DefaultVisibility = GetContentVisibility();
213 Если (DefaultVisibility != EVisibility::Visible)
215   Возвращает DefaultVisibility
217 Иначе
219   Возвращает DetailsView.Pin()->HasActiveSearch() ? EVisibility::Collapsed : EVisibility::Visible
```

<a id="sym-961881"></a>

## SSettingsSectionHeader::GetContentVisibility

Source/Developer/SettingsEditor/Private/Widgets/SSettingsSectionHeader.cpp, строка 223 · function

```
EVisibility SSettingsSectionHeader::GetContentVisibility() const
```

AST · строки 223–226

```
225 Возвращает TableRow.IsValid() && TableRow.Pin()->IsItemExpanded() ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-961882"></a>

## SSettingsSectionHeader::HandleExportButtonClicked

Source/Developer/SettingsEditor/Private/Widgets/SSettingsSectionHeader.cpp, строка 228 · function

```
FReply SSettingsSectionHeader::HandleExportButtonClicked()
```

AST · строки 228–257

```
230 Если (SettingsSection.IsValid())
232   Если (LastExportDir.IsEmpty())
234     Записывает в LastExportDir значение FPaths::GetPath(GEditorPerProjectIni)
237   Объявляет — FString DefaultFileName = FString::Printf(TEXT("%s Backup %s.ini"), *SettingsSection->GetDisplayName().ToString(), *FDateTime::Now().ToString(TEXT("%Y-%m-%d %H%M%S")));
238   Объявляет — TArray<FString> OutFiles;
240   Объявляет — TSharedPtr<SWindow> ParentWindow = FSlateApplication::Get().FindWidgetWindow(AsShared());
241   Объявляет — void* ParentWindowHandle = (ParentWindow.IsValid() && ParentWindow->GetNativeWindow().IsValid()) ? ParentWindow->GetNativeWindow()->GetOSWindowHandle() : nullptr;
243   Если (FDesktopPlatformModule::Get()->SaveFileDialog(ParentWindowHandle, LOCTEXT("ExportSettingsDialogTitle", "Export settings...").ToString(), LastExportDir, DefaultFileName, TEXT("Config files (*.ini)|*.ini"), EFileDialogFlags::None, OutFiles))
245     Если (SettingsSection->Export(OutFiles[0]))
247       Вызывает ShowNotification(LOCTEXT("ExportSettingsSuccess", "Export settings succeeded"), SNotificationItem::CS_Success, OutFiles[0])
249     Иначе
251       Вызывает ShowNotification(LOCTEXT("ExportSettingsFailure", "Export settings failed"), SNotificationItem::CS_Fail)
256 Возвращает FReply::Handled()
```

<a id="sym-961883"></a>

## SSettingsSectionHeader::GetDescriptionRowMinHeight

Source/Developer/SettingsEditor/Private/Widgets/SSettingsSectionHeader.cpp, строка 260 · function

```
float SSettingsSectionHeader::GetDescriptionRowMinHeight() const
```

AST · строки 260–270

```
262 Если (GetContentVisibility() == EVisibility::Visible)
264   Возвращает 22.f
266 Иначе
268   Возвращает 0.f
```

<a id="sym-961884"></a>

## SSettingsSectionHeader::HandleExportButtonEnabled

Source/Developer/SettingsEditor/Private/Widgets/SSettingsSectionHeader.cpp, строка 273 · function

```
bool SSettingsSectionHeader::HandleExportButtonEnabled() const
```

AST · строки 273–281

```
275 Если (SettingsSection.IsValid())
277   Возвращает SettingsSection->CanExport()
280 Возвращает false
```

<a id="sym-961885"></a>

## SSettingsSectionHeader::HandleImportButtonClicked

Source/Developer/SettingsEditor/Private/Widgets/SSettingsSectionHeader.cpp, строка 284 · function

```
FReply SSettingsSectionHeader::HandleImportButtonClicked()
```

AST · строки 284–307

```
286 Если (SettingsSection.IsValid())
288   Объявляет — TArray<FString> OutFiles;
290   Объявляет — TSharedPtr<SWindow> ParentWindow = FSlateApplication::Get().FindWidgetWindow(AsShared());
291   Объявляет — void* ParentWindowHandle = (ParentWindow.IsValid() && ParentWindow->GetNativeWindow().IsValid()) ? ParentWindow->GetNativeWindow()->GetOSWindowHandle() : nullptr;
293   Если (FDesktopPlatformModule::Get()->OpenFileDialog(ParentWindowHandle, LOCTEXT("ImportSettingsDialogTitle", "Import settings...").ToString(), FPaths::GetPath(GEditorPerProjectIni), TEXT(""), TEXT("Config files (*.ini)|*.ini"), EFileDialogFlags::None, OutFiles))
295     Если (SettingsSection->Import(OutFiles[0]) && SettingsSection->Save())
297       Вызывает ShowNotification(LOCTEXT("ImportSettingsSuccess", "Import settings succeeded"), SNotificationItem::CS_Success)
299     Иначе
301       Вызывает ShowNotification(LOCTEXT("ImportSettingsFailure", "Import settings failed"), SNotificationItem::CS_Fail)
306 Возвращает FReply::Handled()
```

<a id="sym-961886"></a>

## SSettingsSectionHeader::HandleImportButtonEnabled

Source/Developer/SettingsEditor/Private/Widgets/SSettingsSectionHeader.cpp, строка 310 · function

```
bool SSettingsSectionHeader::HandleImportButtonEnabled() const
```

AST · строки 310–324

```
312 Если (SettingsSection.IsValid())
314   Объявляет — bool CanImport = SettingsSection->CanEdit() && SettingsSection->CanImport();
316   Если (SettingsObject->GetClass()->HasAnyClassFlags(CLASS_DefaultConfig))
318     Обновляет CanImport операцией &= с !IsDefaultConfigCheckOutNeeded()
320   Возвращает CanImport
323 Возвращает false
```

<a id="sym-961887"></a>

## SSettingsSectionHeader::GetDefaultConfigFilePath

Source/Developer/SettingsEditor/Private/Widgets/SSettingsSectionHeader.cpp, строка 332 · function

```
FString SSettingsSectionHeader::GetDefaultConfigFilePath() const
```

AST · строки 332–336

```
334 Объявляет — FString RelativeConfigFilePath = SettingsObject->GetDefaultConfigFilename();
335 Возвращает FPaths::ConvertRelativePathToFull(RelativeConfigFilePath)
```

<a id="sym-961888"></a>

## SSettingsSectionHeader::IsDefaultConfigCheckOutNeeded

Source/Developer/SettingsEditor/Private/Widgets/SSettingsSectionHeader.cpp, строка 344 · function

```
bool SSettingsSectionHeader::IsDefaultConfigCheckOutNeeded(bool bForceSourceControlUpdate) const
```

AST · строки 344–362

```
346 Если (SettingsObject.IsValid() && SettingsObject->GetClass()->HasAnyClassFlags(CLASS_Config | CLASS_DefaultConfig))
349   Если (FileWatcherWidget->GetVisibility().IsVisible())
351     Возвращает !FileWatcherWidget->IsUnlocked()
353   Иначе
355     Возвращает !SettingsHelpers::IsCheckedOut(GetDefaultConfigFilePath(), bForceSourceControlUpdate)
358 Иначе
360   Возвращает false
```

<a id="sym-961889"></a>

## SSettingsSectionHeader::HandleResetDefaultsButtonClicked

Source/Developer/SettingsEditor/Private/Widgets/SSettingsSectionHeader.cpp, строка 364 · function

```
FReply SSettingsSectionHeader::HandleResetDefaultsButtonClicked()
```

AST · строки 364–372

```
366 Если (SettingsSection.IsValid())
368   Вызывает SettingsSection->ResetDefaults()
371 Возвращает FReply::Handled()
```

<a id="sym-961890"></a>

## SSettingsSectionHeader::HandleResetToDefaultsButtonEnabled

Source/Developer/SettingsEditor/Private/Widgets/SSettingsSectionHeader.cpp, строка 375 · function

```
bool SSettingsSectionHeader::HandleResetToDefaultsButtonEnabled() const
```

AST · строки 375–383

```
377 Если (SettingsSection.IsValid())
379   Возвращает (SettingsSection->CanEdit() && SettingsSection->CanResetDefaults())
382 Возвращает false
```

<a id="sym-961891"></a>

## SSettingsSectionHeader::HandleSetAsDefaultButtonVisibility

Source/Developer/SettingsEditor/Private/Widgets/SSettingsSectionHeader.cpp, строка 385 · function

```
EVisibility SSettingsSectionHeader::HandleSetAsDefaultButtonVisibility() const
```

AST · строки 385–388

```
387 Возвращает (!bHideSetAsDefaultButton && (SettingsSection.IsValid() && SettingsSection->CanSaveDefaults())) ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-961892"></a>

## SSettingsSectionHeader::HandleSetAsDefaultButtonClicked

Source/Developer/SettingsEditor/Private/Widgets/SSettingsSectionHeader.cpp, строка 390 · function

```
FReply SSettingsSectionHeader::HandleSetAsDefaultButtonClicked()
```

AST · строки 390–474

```
392 Если (SettingsSection.IsValid())
394   Если (FMessageDialog::Open(EAppMsgType::YesNo, LOCTEXT("SaveAsDefaultUserConfirm", "Are you sure you want to update the default settings?")) != EAppReturnType::Yes)
396     Возвращает FReply::Handled()
399   Объявляет — bool FileNeedToBeAddedToSourceControl = false;
400   Объявляет — FText SaveAsDefaultNeedsAddMessage = LOCTEXT("SaveAsDefaultNeedsAddMessage", "The default configuration file for these settings is currently not under revision control. Would you like to add it to revision control?");
401   Объявляет — FString DefaultConfigFilePath = GetDefaultConfigFilePath();
403   Если (FPlatformFileManager::Get().GetPlatformFile().FileExists(*DefaultConfigFilePath))
405     Если (IsDefaultConfigCheckOutNeeded(true))
407       Если (ISourceControlModule::Get().IsEnabled())
409         Объявляет — FText DisplayMessage;
411         Если (SettingsHelpers::IsSourceControlled(DefaultConfigFilePath))
413           Записывает в DisplayMessage значение LOCTEXT("SaveAsDefaultNeedsCheckoutMessage", "The default configuration file for these settings is currently not checked out. Would you like to check it out from revision control?")
415         Иначе
417           Записывает в DisplayMessage значение SaveAsDefaultNeedsAddMessage
420         Если (FMessageDialog::Open(EAppMsgType::YesNo, DisplayMessage) == EAppReturnType::Yes)
422           Если (!CheckOutOrAddDefaultConfigFile())
424             Если (FMessageDialog::Open(EAppMsgType::YesNo, LOCTEXT("SaveAsDefaultsSourceControlOperationFailed", "The revision control operation failed. Would you like to make it writable?")) == EAppReturnType::Yes)
426               Вызывает MakeDefaultConfigFileWritable()
428             Иначе
430               Возвращает FReply::Handled()
435       Иначе
437         Если (FMessageDialog::Open(EAppMsgType::YesNo, LOCTEXT("SaveAsDefaultsIsReadOnlyMessage", "The default configuration file for these settings is not currently writable. Would you like to make it writable?")) == EAppReturnType::Yes)
439           Вызывает MakeDefaultConfigFileWritable()
441         Иначе
443           Возвращает FReply::Handled()
448   Иначе
450     Если (ISourceControlModule::Get().IsEnabled())
452       Записывает в FileNeedToBeAddedToSourceControl значение true
456   Вызывает SettingsSection->SaveDefaults()
458   Если (FileNeedToBeAddedToSourceControl)
460     Если (FMessageDialog::Open(EAppMsgType::YesNo, SaveAsDefaultNeedsAddMessage) == EAppReturnType::Yes)
462       Если (!CheckOutOrAddDefaultConfigFile(true))
464         Вызывает FMessageDialog::Open(EAppMsgType::Ok, LOCTEXT("SaveAsDefaultsSourceControlFailedAddManually", "The revision control operation failed. You will need to add it manually"))
465         Возвращает FReply::Handled()
470   Вызывает FMessageDialog::Open(EAppMsgType::Ok, LOCTEXT("SaveAsDefaultsSucceededMessage", "The default configuration file for these settings was updated successfully. \n\nIf checked into revision control this would affect other developers."))
473 Возвращает FReply::Handled()
```

<a id="sym-961893"></a>

## SSettingsSectionHeader::HandleSetAsDefaultButtonEnabled

Source/Developer/SettingsEditor/Private/Widgets/SSettingsSectionHeader.cpp, строка 477 · function

```
bool SSettingsSectionHeader::HandleSetAsDefaultButtonEnabled() const
```

AST · строки 477–485

```
479 Если (SettingsSection.IsValid())
481   Возвращает SettingsSection->CanSaveDefaults()
484 Возвращает false
```

<a id="sym-961894"></a>

## SSettingsSectionHeader::CheckOutOrAddDefaultConfigFile

Source/Developer/SettingsEditor/Private/Widgets/SSettingsSectionHeader.cpp, строка 492 · function

```
bool SSettingsSectionHeader::CheckOutOrAddDefaultConfigFile(bool bForceSourceControlUpdate)
```

AST · строки 492–515

```
494 Если (!SettingsObject.IsValid())
496   Возвращает false
500 Объявляет — FText ErrorMessage;
501 Объявляет — FString AbsoluteConfigFilePath = GetDefaultConfigFilePath();
503 Если (!SettingsHelpers::CheckOutOrAddFile(AbsoluteConfigFilePath, bForceSourceControlUpdate, false, &ErrorMessage))
506   Если (!ErrorMessage.IsEmpty())
508     Вызывает FMessageDialog::Open(EAppMsgType::Ok, ErrorMessage)
511   Возвращает false
514 Возвращает true
```

<a id="sym-961895"></a>

## SSettingsSectionHeader::MakeDefaultConfigFileWritable

Source/Developer/SettingsEditor/Private/Widgets/SSettingsSectionHeader.cpp, строка 522 · function

```
bool SSettingsSectionHeader::MakeDefaultConfigFileWritable()
```

AST · строки 522–532

```
524 Если (!SettingsObject.IsValid())
526   Возвращает false
529 Объявляет — FString AbsoluteConfigFilePath = GetDefaultConfigFilePath();
531 Возвращает SettingsHelpers::MakeWritable(AbsoluteConfigFilePath, true)
```

<a id="sym-961896"></a>

## SSettingsSectionHeader::HandleCheckoutNoticeConfigFilePath

Source/Developer/SettingsEditor/Private/Widgets/SSettingsSectionHeader.cpp, строка 535 · function

```
FString SSettingsSectionHeader::HandleCheckoutNoticeConfigFilePath() const
```

AST · строки 535–550

```
537 Если (SettingsObject.IsValid())
539   Если (SettingsObject->GetClass()->HasAnyClassFlags(CLASS_DefaultConfig))
541     Возвращает GetDefaultConfigFilePath()
543   Иначе
543     Если (SettingsObject->GetClass()->HasAnyClassFlags(CLASS_Config))
545       Возвращает SettingsObject->GetClass()->GetConfigName()
549 Возвращает FString()
```

<a id="sym-961897"></a>

## SSettingsSectionHeader::HandleCheckoutNoticeFileProbablyModifiedExternally

Source/Developer/SettingsEditor/Private/Widgets/SSettingsSectionHeader.cpp, строка 553 · function

```
void SSettingsSectionHeader::HandleCheckoutNoticeFileProbablyModifiedExternally()
```

AST · строки 553–559

```
555 Если (SettingsObject.IsValid() && SettingsObject->GetClass()->HasAnyClassFlags(CLASS_Config | CLASS_DefaultConfig))
557   Вызывает SettingsObject->ReloadConfig()
```

<a id="sym-961898"></a>

## SSettingsSectionHeader::GetCheckoutNoticeVisibility

Source/Developer/SettingsEditor/Private/Widgets/SSettingsSectionHeader.cpp, строка 562 · function

```
EVisibility SSettingsSectionHeader::GetCheckoutNoticeVisibility() const
```

AST · строки 562–578

```
564 Объявляет — const EVisibility DefaultVisibility = GetContentVisibility();
566 Если (DefaultVisibility != EVisibility::Visible)
568   Возвращает DefaultVisibility
572 Если (SettingsObject.IsValid() && SettingsObject->GetClass()->HasAnyClassFlags(CLASS_DefaultConfig) && !DetailsView.Pin()->HasActiveSearch())
574   Возвращает EVisibility::Visible
577 Возвращает EVisibility::Collapsed
```

<a id="sym-961899"></a>

## SSettingsSectionHeader::OnSettingsSelectionChanged

Source/Developer/SettingsEditor/Private/Widgets/SSettingsSectionHeader.cpp, строка 580 · function

```
void SSettingsSectionHeader::OnSettingsSelectionChanged()
```

Передаёт управление FileWatcherWidget->Invalidate без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 580–583

```
582 Вызывает FileWatcherWidget->Invalidate()
```

<a id="sym-961900"></a>

## FSettingsDetailRootObjectCustomization::FSettingsDetailRootObjectCustomization

Source/Developer/SettingsEditor/Private/Widgets/SSettingsSectionHeader.cpp, строка 586 · function

```
FSettingsDetailRootObjectCustomization::FSettingsDetailRootObjectCustomization(ISettingsEditorModelPtr InModel,const TSharedRef<IDetailsView> & InDetailsView)
```

AST · строки 586–590

```
587 Инициализирует — : Model(InModel) , DetailsView(InDetailsView)
589 Пустое тело функции.
```

<a id="sym-961901"></a>

## FSettingsDetailRootObjectCustomization::Initialize

Source/Developer/SettingsEditor/Private/Widgets/SSettingsSectionHeader.cpp, строка 592 · function

```
void FSettingsDetailRootObjectCustomization::Initialize()
```

AST · строки 592–597

```
594 Вызывает Model->OnSelectionChanged().AddSP(this, &FSettingsDetailRootObjectCustomization::OnSelectedSectionChanged)
596 Вызывает OnSelectedSectionChanged()
```

<a id="sym-961902"></a>

## FSettingsDetailRootObjectCustomization::CustomizeObjectHeader

Source/Developer/SettingsEditor/Private/Widgets/SSettingsSectionHeader.cpp, строка 599 · function

```
TSharedPtr<SWidget> FSettingsDetailRootObjectCustomization::CustomizeObjectHeader(const FDetailsObjectSet & InRootObjectSet,const TSharedPtr<ITableRow> & InTableRow)
```

AST · строки 599–602

```
601 Возвращает SNew(SSettingsSectionHeader, InRootObjectSet.RootObjects[0], Model, DetailsView.Pin(), InTableRow)
```

<a id="sym-961903"></a>

## FSettingsDetailRootObjectCustomization::AreObjectsVisible

Source/Developer/SettingsEditor/Private/Widgets/SSettingsSectionHeader.cpp, строка 604 · function

```
bool FSettingsDetailRootObjectCustomization::AreObjectsVisible(const FDetailsObjectSet & InRootObjectSet) const
```

AST · строки 604–607

```
606 Возвращает !SelectedSectionObject.IsValid() || (!InRootObjectSet.RootObjects.IsEmpty() && SelectedSectionObject == InRootObjectSet.RootObjects[0])
```

<a id="sym-961904"></a>

## FSettingsDetailRootObjectCustomization::ShouldDisplayHeader

Source/Developer/SettingsEditor/Private/Widgets/SSettingsSectionHeader.cpp, строка 609 · function

```
bool FSettingsDetailRootObjectCustomization::ShouldDisplayHeader(const FDetailsObjectSet & InRootObjects) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 609–612

```
611 Возвращает true
```

<a id="sym-961905"></a>

## FSettingsDetailRootObjectCustomization::OnSelectedSectionChanged

Source/Developer/SettingsEditor/Private/Widgets/SSettingsSectionHeader.cpp, строка 614 · function

```
void FSettingsDetailRootObjectCustomization::OnSelectedSectionChanged()
```

AST · строки 614–628

```
616 Объявляет — ISettingsSectionPtr SelectedSection = Model->GetSelectedSection();
617 Если (SelectedSection.IsValid())
619   Записывает в SelectedSectionObject значение SelectedSection->GetSettingsObject()
620   Вызывает SelectedSection->Select()
622 Иначе
624   Записывает в SelectedSectionObject значение nullptr
627 Вызывает DetailsView.Pin()->RefreshRootObjectVisibility()
```

<a id="sym-961906"></a>

## SSettingsSectionHeader::ShowNotification

Source/Developer/SettingsEditor/Private/Widgets/SSettingsSectionHeader.h, строка 21 · prototype

```
void SSettingsSectionHeader::ShowNotification(const FText & InText,SNotificationItem::ECompletionState InCompletionState,FString InNavigateTo=FString ())
```

[Разбор связанной реализации](symbols-0962.md#sym-961875)

<a id="sym-961907"></a>

## SSettingsSectionHeader::SLATE_BEGIN_ARGS

Source/Developer/SettingsEditor/Private/Widgets/SSettingsSectionHeader.h, строка 23 · function

```
SSettingsSectionHeader::SLATE_BEGIN_ARGS(SSettingsSectionHeader)
```

AST · строки 23–24

```
24 Пустое тело функции.
```

<a id="sym-961908"></a>

## SSettingsSectionHeader::SLATE_END_ARGS

Source/Developer/SettingsEditor/Private/Widgets/SSettingsSectionHeader.h, строка 25 · prototype

```
SSettingsSectionHeader::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-961909"></a>

## SSettingsSectionHeader::GetSettingsBoxTitleText

Source/Developer/SettingsEditor/Private/Widgets/SSettingsSectionHeader.h, строка 31 · prototype

```
FText SSettingsSectionHeader::GetSettingsBoxTitleText() const
```

[Разбор связанной реализации](symbols-0962.md#sym-961878)

<a id="sym-961910"></a>

## SSettingsSectionHeader::GetSettingsBoxDescriptionText

Source/Developer/SettingsEditor/Private/Widgets/SSettingsSectionHeader.h, строка 32 · prototype

```
FText SSettingsSectionHeader::GetSettingsBoxDescriptionText() const
```

[Разбор связанной реализации](symbols-0962.md#sym-961879)

<a id="sym-961911"></a>

## SSettingsSectionHeader::HandleExportButtonClicked

Source/Developer/SettingsEditor/Private/Widgets/SSettingsSectionHeader.h, строка 34 · prototype

```
FReply SSettingsSectionHeader::HandleExportButtonClicked()
```

[Разбор связанной реализации](symbols-0962.md#sym-961882)

<a id="sym-961912"></a>

## SSettingsSectionHeader::HandleExportButtonEnabled

Source/Developer/SettingsEditor/Private/Widgets/SSettingsSectionHeader.h, строка 37 · prototype

```
bool SSettingsSectionHeader::HandleExportButtonEnabled() const
```

[Разбор связанной реализации](symbols-0962.md#sym-961884)

<a id="sym-961913"></a>

## SSettingsSectionHeader::HandleImportButtonClicked

Source/Developer/SettingsEditor/Private/Widgets/SSettingsSectionHeader.h, строка 40 · prototype

```
FReply SSettingsSectionHeader::HandleImportButtonClicked()
```

[Разбор связанной реализации](symbols-0962.md#sym-961885)

<a id="sym-961914"></a>

## SSettingsSectionHeader::HandleImportButtonEnabled

Source/Developer/SettingsEditor/Private/Widgets/SSettingsSectionHeader.h, строка 41 · prototype

```
bool SSettingsSectionHeader::HandleImportButtonEnabled() const
```

[Разбор связанной реализации](symbols-0962.md#sym-961886)

<a id="sym-961915"></a>

## SSettingsSectionHeader::GetDefaultConfigFilePath

Source/Developer/SettingsEditor/Private/Widgets/SSettingsSectionHeader.h, строка 49 · prototype

```
FString SSettingsSectionHeader::GetDefaultConfigFilePath() const
```

[Разбор связанной реализации](symbols-0962.md#sym-961887)

Комментарий исходника

```
Gets the absolute path to the Default.ini for the specified object.

@return The path to the file.
```

<a id="sym-961916"></a>

## SSettingsSectionHeader::IsDefaultConfigCheckOutNeeded

Source/Developer/SettingsEditor/Private/Widgets/SSettingsSectionHeader.h, строка 57 · prototype

```
bool SSettingsSectionHeader::IsDefaultConfigCheckOutNeeded(bool bForceSourceControlUpdate=false) const
```

[Разбор связанной реализации](symbols-0962.md#sym-961888)

Комментарий исходника

```
Checks whether the default config file needs to be checked out for editing.

@return true if the file needs to be checked out, false otherwise.
```

<a id="sym-961917"></a>

## SSettingsSectionHeader::HandleResetDefaultsButtonClicked

Source/Developer/SettingsEditor/Private/Widgets/SSettingsSectionHeader.h, строка 59 · prototype

```
FReply SSettingsSectionHeader::HandleResetDefaultsButtonClicked()
```

[Разбор связанной реализации](symbols-0962.md#sym-961889)

<a id="sym-961918"></a>

## SSettingsSectionHeader::HandleResetToDefaultsButtonEnabled

Source/Developer/SettingsEditor/Private/Widgets/SSettingsSectionHeader.h, строка 62 · prototype

```
bool SSettingsSectionHeader::HandleResetToDefaultsButtonEnabled() const
```

[Разбор связанной реализации](symbols-0962.md#sym-961890)

<a id="sym-961919"></a>

## SSettingsSectionHeader::HandleSetAsDefaultButtonVisibility

Source/Developer/SettingsEditor/Private/Widgets/SSettingsSectionHeader.h, строка 64 · prototype

```
EVisibility SSettingsSectionHeader::HandleSetAsDefaultButtonVisibility() const
```

[Разбор связанной реализации](symbols-0962.md#sym-961891)

<a id="sym-961920"></a>

## SSettingsSectionHeader::HandleSetAsDefaultButtonClicked

Source/Developer/SettingsEditor/Private/Widgets/SSettingsSectionHeader.h, строка 66 · prototype

```
FReply SSettingsSectionHeader::HandleSetAsDefaultButtonClicked()
```

[Разбор связанной реализации](symbols-0962.md#sym-961892)

<a id="sym-961921"></a>

## SSettingsSectionHeader::HandleSetAsDefaultButtonEnabled

Source/Developer/SettingsEditor/Private/Widgets/SSettingsSectionHeader.h, строка 69 · prototype

```
bool SSettingsSectionHeader::HandleSetAsDefaultButtonEnabled() const
```

[Разбор связанной реализации](symbols-0962.md#sym-961893)

<a id="sym-961922"></a>

## SSettingsSectionHeader::CheckOutOrAddDefaultConfigFile

Source/Developer/SettingsEditor/Private/Widgets/SSettingsSectionHeader.h, строка 76 · prototype

```
bool SSettingsSectionHeader::CheckOutOrAddDefaultConfigFile(bool bForceSourceControlUpdate=false)
```

[Разбор связанной реализации](symbols-0962.md#sym-961894)

Комментарий исходника

```
Checks out the default configuration file for the currently selected settings object.

@return true if the check-out succeeded, false otherwise.
```

<a id="sym-961923"></a>

## SSettingsSectionHeader::MakeDefaultConfigFileWritable

Source/Developer/SettingsEditor/Private/Widgets/SSettingsSectionHeader.h, строка 83 · prototype

```
bool SSettingsSectionHeader::MakeDefaultConfigFileWritable()
```

[Разбор связанной реализации](symbols-0962.md#sym-961895)

Комментарий исходника

```
Makes the default configuration file for the currently selected settings object writable.

@return true if it was made writable, false otherwise.
```

<a id="sym-961924"></a>

## SSettingsSectionHeader::HandleCheckoutNoticeConfigFilePath

Source/Developer/SettingsEditor/Private/Widgets/SSettingsSectionHeader.h, строка 86 · prototype

```
FString SSettingsSectionHeader::HandleCheckoutNoticeConfigFilePath() const
```

[Разбор связанной реализации](symbols-0962.md#sym-961896)

Комментарий исходника

```
Returns the config file name currently being edited.
```

<a id="sym-961925"></a>

## SSettingsSectionHeader::HandleCheckoutNoticeFileProbablyModifiedExternally

Source/Developer/SettingsEditor/Private/Widgets/SSettingsSectionHeader.h, строка 89 · prototype

```
void SSettingsSectionHeader::HandleCheckoutNoticeFileProbablyModifiedExternally()
```

[Разбор связанной реализации](symbols-0962.md#sym-961897)

Комментарий исходника

```
Reloads the configuration object.
```

<a id="sym-961926"></a>

## SSettingsSectionHeader::GetCheckoutNoticeVisibility

Source/Developer/SettingsEditor/Private/Widgets/SSettingsSectionHeader.h, строка 92 · prototype

```
EVisibility SSettingsSectionHeader::GetCheckoutNoticeVisibility() const
```

[Разбор связанной реализации](symbols-0962.md#sym-961898)

Комментарий исходника

```
Callback for determining the visibility of the 'Locked' notice.
```

<a id="sym-961927"></a>

## SSettingsSectionHeader::GetButtonRowVisibility

Source/Developer/SettingsEditor/Private/Widgets/SSettingsSectionHeader.h, строка 94 · prototype

```
EVisibility SSettingsSectionHeader::GetButtonRowVisibility() const
```

[Разбор связанной реализации](symbols-0962.md#sym-961880)

<a id="sym-961928"></a>

## SSettingsSectionHeader::GetContentVisibility

Source/Developer/SettingsEditor/Private/Widgets/SSettingsSectionHeader.h, строка 96 · prototype

```
EVisibility SSettingsSectionHeader::GetContentVisibility() const
```

[Разбор связанной реализации](symbols-0962.md#sym-961881)

<a id="sym-961929"></a>

## SSettingsSectionHeader::GetDescriptionRowMinHeight

Source/Developer/SettingsEditor/Private/Widgets/SSettingsSectionHeader.h, строка 98 · prototype

```
float SSettingsSectionHeader::GetDescriptionRowMinHeight() const
```

[Разбор связанной реализации](symbols-0962.md#sym-961883)

<a id="sym-961930"></a>

## SSettingsSectionHeader::OnSettingsSelectionChanged

Source/Developer/SettingsEditor/Private/Widgets/SSettingsSectionHeader.h, строка 100 · prototype

```
void SSettingsSectionHeader::OnSettingsSelectionChanged()
```

[Разбор связанной реализации](symbols-0962.md#sym-961899)

<a id="sym-961931"></a>

## FSettingsDetailRootObjectCustomization::FSettingsDetailRootObjectCustomization

Source/Developer/SettingsEditor/Private/Widgets/SSettingsSectionHeader.h, строка 116 · prototype

```
FSettingsDetailRootObjectCustomization::FSettingsDetailRootObjectCustomization(ISettingsEditorModelPtr InModel,const TSharedRef<IDetailsView> & InDetailsView)
```

[Разбор связанной реализации](symbols-0962.md#sym-961900)

<a id="sym-961932"></a>

## FSettingsDetailRootObjectCustomization::Initialize

Source/Developer/SettingsEditor/Private/Widgets/SSettingsSectionHeader.h, строка 118 · prototype

```
void FSettingsDetailRootObjectCustomization::Initialize()
```

[Разбор связанной реализации](symbols-0962.md#sym-961901)

<a id="sym-961933"></a>

## FSettingsDetailRootObjectCustomization::CustomizeObjectHeader

Source/Developer/SettingsEditor/Private/Widgets/SSettingsSectionHeader.h, строка 121 · prototype

```
TSharedPtr<SWidget> FSettingsDetailRootObjectCustomization::CustomizeObjectHeader(const FDetailsObjectSet & InRootObjectSet,const TSharedPtr<ITableRow> & InTableRow)
```

[Разбор связанной реализации](symbols-0962.md#sym-961902)

Комментарий исходника

```
IDetailRootObjectCustomization interface
```

<a id="sym-961934"></a>

## FSettingsDetailRootObjectCustomization::AreObjectsVisible

Source/Developer/SettingsEditor/Private/Widgets/SSettingsSectionHeader.h, строка 122 · prototype

```
bool FSettingsDetailRootObjectCustomization::AreObjectsVisible(const FDetailsObjectSet & InRootObjectSet) const
```

[Разбор связанной реализации](symbols-0962.md#sym-961903)

<a id="sym-961935"></a>

## FSettingsDetailRootObjectCustomization::ShouldDisplayHeader

Source/Developer/SettingsEditor/Private/Widgets/SSettingsSectionHeader.h, строка 123 · prototype

```
bool FSettingsDetailRootObjectCustomization::ShouldDisplayHeader(const FDetailsObjectSet & InRootObjectSet) const
```

[Разбор связанной реализации](symbols-0962.md#sym-961904)

<a id="sym-961936"></a>

## FSettingsDetailRootObjectCustomization::GetExpansionArrowUsage

Source/Developer/SettingsEditor/Private/Widgets/SSettingsSectionHeader.h, строка 124 · function

```
EExpansionArrowUsage FSettingsDetailRootObjectCustomization::GetExpansionArrowUsage() const
```

AST · строки 124–124

```
124 Возвращает EExpansionArrowUsage::Custom
```

<a id="sym-961937"></a>

## FSettingsDetailRootObjectCustomization::OnSelectedSectionChanged

Source/Developer/SettingsEditor/Private/Widgets/SSettingsSectionHeader.h, строка 126 · prototype

```
void FSettingsDetailRootObjectCustomization::OnSelectedSectionChanged()
```

[Разбор связанной реализации](symbols-0962.md#sym-961905)

<a id="sym-961938"></a>

## ISettingsEditorModel::GetSelectedSection

Source/Developer/SettingsEditor/Public/ISettingsEditorModel.h, строка 27 · prototype

```
const TSharedPtr<ISettingsSection> & ISettingsEditorModel::GetSelectedSection() const
```

Явное объявление · строки 27–27

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-961939"></a>

## ISettingsEditorModel::GetSettingsContainer

Source/Developer/SettingsEditor/Public/ISettingsEditorModel.h, строка 34 · prototype

```
const TSharedRef<ISettingsContainer> & ISettingsEditorModel::GetSettingsContainer() const
```

Явное объявление · строки 34–34

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-961940"></a>

## ISettingsEditorModel::SelectSection

Source/Developer/SettingsEditor/Public/ISettingsEditorModel.h, строка 43 · prototype

```
void ISettingsEditorModel::SelectSection(const TSharedPtr<ISettingsSection> & Section)
```

Явное объявление · строки 43–43

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-961941"></a>

## ISettingsEditorModel::GetSectionFromSectionObject

Source/Developer/SettingsEditor/Public/ISettingsEditorModel.h, строка 52 · prototype

```
TSharedPtr<ISettingsSection> ISettingsEditorModel::GetSectionFromSectionObject(const UObject * SectionObject) const
```

Явное объявление · строки 52–52

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-961942"></a>

## ISettingsEditorModel::OnSelectionChanged

Source/Developer/SettingsEditor/Public/ISettingsEditorModel.h, строка 60 · prototype

```
FSimpleMulticastDelegate & ISettingsEditorModel::OnSelectionChanged()
```

Явное объявление · строки 60–60

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-961943"></a>

## ISettingsEditorModel::~ISettingsEditorModel

Source/Developer/SettingsEditor/Public/ISettingsEditorModel.h, строка 65 · prototype

```
ISettingsEditorModel::~ISettingsEditorModel()
```

Явное объявление · строки 65–65

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-961944"></a>

## DECLARE_DELEGATE_RetVal_OneParam

Source/Developer/SettingsEditor/Public/ISettingsEditorModule.h, строка 14 · prototype

```
DECLARE_DELEGATE_RetVal_OneParam(bool,FShouldRegisterSettingsDelegate,UDeveloperSettings *)
```

Явное объявление · строки 14–14

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FShouldRegisterSettingsDelegate,UDeveloperSettings *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-961945"></a>

## ISettingsEditorModule::CreateEditor

Source/Developer/SettingsEditor/Public/ISettingsEditorModule.h, строка 31 · prototype

```
TSharedRef<SWidget> ISettingsEditorModule::CreateEditor(const TSharedRef<ISettingsEditorModel> & Model)
```

Явное объявление · строки 31–31

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-961946"></a>

## ISettingsEditorModule::CreateModel

Source/Developer/SettingsEditor/Public/ISettingsEditorModule.h, строка 40 · prototype

```
TSharedRef<ISettingsEditorModel> ISettingsEditorModule::CreateModel(const TSharedRef<ISettingsContainer> & SettingsContainer)
```

Явное объявление · строки 40–40

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-961947"></a>

## ISettingsEditorModule::OnApplicationRestartRequired

Source/Developer/SettingsEditor/Public/ISettingsEditorModule.h, строка 45 · prototype

```
void ISettingsEditorModule::OnApplicationRestartRequired()
```

Явное объявление · строки 45–45

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-961948"></a>

## ISettingsEditorModule::SetRestartApplicationCallback

Source/Developer/SettingsEditor/Public/ISettingsEditorModule.h, строка 52 · prototype

```
void ISettingsEditorModule::SetRestartApplicationCallback(FSimpleDelegate InRestartApplicationDelegate)
```

Явное объявление · строки 52–52

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-961949"></a>

## ISettingsEditorModule::SetShouldRegisterSettingCallback

Source/Developer/SettingsEditor/Public/ISettingsEditorModule.h, строка 59 · prototype

```
void ISettingsEditorModule::SetShouldRegisterSettingCallback(FShouldRegisterSettingsDelegate InShouldRegisterSettingDelegate)
```

Явное объявление · строки 59–59

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-961950"></a>

## ISettingsEditorModule::UpdateSettings

Source/Developer/SettingsEditor/Public/ISettingsEditorModule.h, строка 66 · prototype

```
void ISettingsEditorModule::UpdateSettings(bool bForce=false)
```

Явное объявление · строки 66–66

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-961951"></a>

## ISettingsEditorModule::FSearchTerm::PassesSectionFilter

Source/Developer/SettingsEditor/Public/ISettingsEditorModule.h, строка 95 · function

```
bool ISettingsEditorModule::FSearchTerm::PassesSectionFilter(FName InSection) const
```

AST · строки 95–108

```
97 Если (DisallowedSections.Contains(InSection))
99   Возвращает false
102 Если (AllowedSections.IsEmpty() || AllowedSections.Contains(InSection))
104   Возвращает true
107 Возвращает false
```

<a id="sym-961952"></a>

## ISettingsEditorModule::RegisterSearchTerm

Source/Developer/SettingsEditor/Public/ISettingsEditorModule.h, строка 117 · prototype

```
bool ISettingsEditorModule::RegisterSearchTerm(FName InContainerName,const FString & InKey)
```

Явное объявление · строки 117–117

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-961953"></a>

## ISettingsEditorModule::DECLARE_MULTICAST_DELEGATE_TwoParams

Source/Developer/SettingsEditor/Public/ISettingsEditorModule.h, строка 122 · prototype

```
ISettingsEditorModule::DECLARE_MULTICAST_DELEGATE_TwoParams(FOnSearchTermsChanged,FName,const FString &)
```

Явное объявление · строки 122–122

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnSearchTermsChanged,FName,const FString &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-961954"></a>

## ISettingsEditorModule::FindSearchTerm

Source/Developer/SettingsEditor/Public/ISettingsEditorModule.h, строка 131 · prototype

```
FSearchTerm * ISettingsEditorModule::FindSearchTerm(FName InContainerName,const FString & InKey)
```

Явное объявление · строки 131–131

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-961955"></a>

## ISettingsEditorModule::FindSearchTerm

Source/Developer/SettingsEditor/Public/ISettingsEditorModule.h, строка 139 · prototype

```
const FSearchTerm * ISettingsEditorModule::FindSearchTerm(FName InContainerName,const FString & InKey) const
```

Явное объявление · строки 139–139

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-961956"></a>

## ISettingsEditorModule::FindSearchTerms

Source/Developer/SettingsEditor/Public/ISettingsEditorModule.h, строка 146 · prototype

```
const TMap<FString,FSearchTerm> * ISettingsEditorModule::FindSearchTerms(FName InContainerName) const
```

Явное объявление · строки 146–146

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-961957"></a>

## ISettingsEditorModule::~ISettingsEditorModule

Source/Developer/SettingsEditor/Public/ISettingsEditorModule.h, строка 149 · prototype

```
ISettingsEditorModule::~ISettingsEditorModule()
```

Явное объявление · строки 149–149

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-961958"></a>

## UE::ShaderCompilerCommon::RemoveUnusedOutputs

Source/Developer/ShaderCompilerCommon/Internal/ShaderCompilerCommonInternal.cpp, строка 11 · function

```
bool UE::ShaderCompilerCommon::RemoveUnusedOutputs(const FShaderCompilerInput & CompilerInput,FShaderCompilerOutput & CompilerOutput,FString & InOutSourceCode,FString & InOutEntryPoint,TConstArrayView<FStringView> InUsedOutputs,TConstArrayView<FStringView> InExceptions,TConstArrayView<UE::HlslParser::FScopedDeclarations> InScopedDeclarations)
```

AST · строки 11–38

```
20 Объявляет — TArray<FString> HlslParserErrors;
21 Если (!UE::HlslParser::RemoveUnusedOutputs(InOutSourceCode, InUsedOutputs, InExceptions, InScopedDeclarations, InOutEntryPoint, HlslParserErrors))
23   Записывает в CompilerOutput.bInterpolatorRemovalFailed значение true
24   Вызывает CompilerOutput.Errors.Add(FShaderCompilerError(FString::Printf(TEXT("Failed to remove unused outputs from shader: %s"), *CompilerInput.GenerateShaderName())))
25   Перебор — for (FString& Error : HlslParserErrors)
27     Вызывает CompilerOutput.Errors.Add(FShaderCompilerError(MoveTemp(Error)))
29   Возвращает false
31 Иначе
34   Записывает в CompilerOutput.ModifiedShaderSource значение InOutSourceCode
35   Записывает в CompilerOutput.ModifiedEntryPointName значение InOutEntryPoint
36   Возвращает true
```

<a id="sym-961959"></a>

## UE::ShaderCompilerCommon::RemoveUnusedInputs

Source/Developer/ShaderCompilerCommon/Internal/ShaderCompilerCommonInternal.cpp, строка 40 · function

```
bool UE::ShaderCompilerCommon::RemoveUnusedInputs(const FShaderCompilerInput & CompilerInput,FShaderCompilerOutput & CompilerOutput,FStringView InSourceCode,FStringView InEntryPointName,TConstArrayView<FString> InUsedInputs,TConstArrayView<UE::HlslParser::FScopedDeclarations> InScopedDeclarations)
```

AST · строки 40–69

```
48 Объявляет — TArray<FString> HlslParserErrors;
49 Объявляет — FString ModifiedSourceCode(InSourceCode);
50 Объявляет — FString ModifiedEntryPoint(InEntryPointName);
51 Объявляет — const TArray<FStringView> InUsedInputsView(MakeArrayView(InUsedInputs));
52 Если (!UE::HlslParser::RemoveUnusedInputs(ModifiedSourceCode, InUsedInputsView, InScopedDeclarations, ModifiedEntryPoint, HlslParserErrors))
54   Записывает в CompilerOutput.bInterpolatorRemovalFailed значение true
55   Вызывает CompilerOutput.Errors.Add(FShaderCompilerError(FString::Printf(TEXT("Failed to remove unused inputs from shader: %s"), *CompilerInput.GenerateShaderName())))
56   Перебор — for (FString& Error : HlslParserErrors)
58     Вызывает CompilerOutput.Errors.Add(FShaderCompilerError(MoveTemp(Error)))
60   Возвращает false
62 Иначе
65   Записывает в CompilerOutput.ModifiedShaderSource значение MoveTemp(ModifiedSourceCode)
66   Записывает в CompilerOutput.ModifiedEntryPointName значение MoveTemp(ModifiedEntryPoint)
67   Возвращает true
```

<a id="sym-961960"></a>

## UE::ShaderCompilerCommon::FDxcMalloc::Alloc

Source/Developer/ShaderCompilerCommon/Internal/ShaderCompilerCommonInternal.cpp, строка 80 · function

```
void * STDCALL UE::ShaderCompilerCommon::FDxcMalloc::Alloc(SIZE_T cb)
```

AST · строки 80–84

```
82 Записывает в cb значение FMath::Max(SIZE_T(1), cb)
83 Возвращает FMemory::Malloc(cb)
```

<a id="sym-961961"></a>

## UE::ShaderCompilerCommon::FDxcMalloc::Realloc

Source/Developer/ShaderCompilerCommon/Internal/ShaderCompilerCommonInternal.cpp, строка 86 · function

```
void * STDCALL UE::ShaderCompilerCommon::FDxcMalloc::Realloc(void * pv,SIZE_T cb)
```

AST · строки 86–90

```
88 Записывает в cb значение FMath::Max(SIZE_T(1), cb)
89 Возвращает FMemory::Realloc(pv, cb)
```

<a id="sym-961962"></a>

## UE::ShaderCompilerCommon::FDxcMalloc::Free

Source/Developer/ShaderCompilerCommon/Internal/ShaderCompilerCommonInternal.cpp, строка 92 · function

```
void STDCALL UE::ShaderCompilerCommon::FDxcMalloc::Free(void * pv)
```

Возвращает результат FMemory::Free с аргументами pv. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 92–95

```
94 Возвращает FMemory::Free(pv)
```

<a id="sym-961963"></a>

## UE::ShaderCompilerCommon::FDxcMalloc::GetSize

Source/Developer/ShaderCompilerCommon/Internal/ShaderCompilerCommonInternal.cpp, строка 97 · function

```
SIZE_T STDCALL UE::ShaderCompilerCommon::FDxcMalloc::GetSize(void * pv)
```

Возвращает результат FMemory::GetAllocSize с аргументами pv. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 97–100

```
99 Возвращает FMemory::GetAllocSize(pv)
```

<a id="sym-961964"></a>

## UE::ShaderCompilerCommon::FDxcMalloc::DidAlloc

Source/Developer/ShaderCompilerCommon/Internal/ShaderCompilerCommonInternal.cpp, строка 102 · function

```
int STDCALL UE::ShaderCompilerCommon::FDxcMalloc::DidAlloc(void * pv)
```

AST · строки 102–105

```
104 Возвращает 1
```

<a id="sym-961965"></a>

## UE::ShaderCompilerCommon::FDxcMalloc::HeapMinimize

Source/Developer/ShaderCompilerCommon/Internal/ShaderCompilerCommonInternal.cpp, строка 107 · function

```
void STDCALL UE::ShaderCompilerCommon::FDxcMalloc::HeapMinimize()
```

AST · строки 107–110

```
108 Пустое тело функции.
```

<a id="sym-961966"></a>

## UE::ShaderCompilerCommon::FDxcMalloc::AddRef

Source/Developer/ShaderCompilerCommon/Internal/ShaderCompilerCommonInternal.cpp, строка 114 · function

```
ULONG STDCALL UE::ShaderCompilerCommon::FDxcMalloc::AddRef()
```

AST · строки 114–117

```
116 Возвращает ++RefCount
```

<a id="sym-961967"></a>

## UE::ShaderCompilerCommon::FDxcMalloc::Release

Source/Developer/ShaderCompilerCommon/Internal/ShaderCompilerCommonInternal.cpp, строка 119 · function

```
ULONG STDCALL UE::ShaderCompilerCommon::FDxcMalloc::Release()
```

AST · строки 119–123

```
121 Вызывает check(RefCount > 0)
122 Возвращает --RefCount
```

<a id="sym-961968"></a>

## UE::ShaderCompilerCommon::FDxcMalloc::QueryInterface

Source/Developer/ShaderCompilerCommon/Internal/ShaderCompilerCommonInternal.cpp, строка 125 · function

```
HRESULT STDCALL UE::ShaderCompilerCommon::FDxcMalloc::QueryInterface(REFIID iid,void ** ppvObject)
```

AST · строки 125–129

```
127 Вызывает checkNoEntry()
128 Возвращает ERROR_NOINTERFACE
```

<a id="sym-961969"></a>

## UE::ShaderCompilerCommon::GetDxcMalloc

Source/Developer/ShaderCompilerCommon/Internal/ShaderCompilerCommonInternal.cpp, строка 132 · function

```
IMalloc * UE::ShaderCompilerCommon::GetDxcMalloc()
```

AST · строки 132–136

```
134 Объявляет — static FDxcMalloc Instance;
135 Возвращает &Instance
```

<a id="sym-961970"></a>

## UE::ShaderCompilerCommon::ProcessSpirvSpecializationConstants

Source/Developer/ShaderCompilerCommon/Internal/ShaderCompilerCommonInternal.cpp, строка 142 · function

```
FSpecializationConstantData UE::ShaderCompilerCommon::ProcessSpirvSpecializationConstants(const FShaderCompilerInput & Input,CrossCompiler::FShaderConductorContext & CompilerContext,spv_reflect::ShaderModule & Reflection,const FSpirvReflectBindings & UnspecializedBindings,FShaderCompilerOutput & Output)
```

AST · строки 142–400

```
149 Объявляет — auto& SpecializationConstantValues = Input.Environment.SpecializationConstantValues;
150 Объявляет — const int32 TotalSpecializationCount = SpecializationConstantValues.Num();
153 Если (TotalSpecializationCount <= 0)
155   Возвращает FSpecializationConstantData()
159 Объявляет — uint32 SPIRVSpecializationCount = 0;
160 Вызывает Reflection.EnumerateSpecializationConstants(&SPIRVSpecializationCount, nullptr)
161 Объявляет — TArray<SpvReflectSpecializationConstant*> SPIRVSpecConsts;
162 Вызывает SPIRVSpecConsts.SetNumZeroed(SPIRVSpecializationCount)
163 Вызывает Reflection.EnumerateSpecializationConstants(&SPIRVSpecializationCount, SPIRVSpecConsts.GetData())
166 Вызывает checkf((uint32)TotalSpecializationCount >= SPIRVSpecializationCount, TEXT("SPIRV specialization count (%u) is greater than expected (%d) by build environment."), SPIRVSpecializationCount, TotalSpecializationCount)
172 Объявляет — const ANSICHAR* OptimizerConfig[] = { // Freeze the spec constants "--freeze-spec-const", "--fold-spec-const-op-composite", // Remove dead code from the frozen constants "--eliminate-dead-code-aggressive", "--eliminate-dead-inserts", "--eliminate-dead-branches", "--eliminate-dead-members", "--eliminate-dead-variables", "--eliminate-dead-const", // Full -O passes (note: could probably be reduced) "--eliminate-dead-branches", "--merge-return", "--inline-entry-points-exhaustive", "--eliminate-dead-functions", "--eliminate-dead-code-aggressive", "--private-to-local", "--eliminate-local-single-block", "--eliminate-local-single-store", "--eliminate-dead-code-aggressive", "--scalar-replacement", "--convert-local-access-chains", "--eliminate-local-single-block", "--eliminate-local-single-store", "--eliminate-dead-code-aggressive", "--eliminate-local-multi-store", "--eliminate-dead-code-aggressive", "--ccp", "--eliminate-dead-code-aggressive", "--loop-unroll", "--eliminate-dead-branches", "--redundancy-elimination", "--combine-access-chains", "--simplify-instructions", "--scalar-replacement", "--convert-local-access-chains", "--eliminate-local-single-block", "--eliminate-local-single-store", "--eliminate-dead-code-aggressive", "--ssa-rewrite", "--eliminate-dead-code-aggressive", "--vector-dce", "--eliminate-dead-inserts", "--eliminate-dead-branches", "--simplify-instructions", "--if-conversion", "--copy-propagate-arrays", "--reduce-load-size", "--eliminate-dead-code-aggressive", "--merge-blocks", "--redundancy-elimination", "--eliminate-dead-branches", "--merge-blocks", "--simplify-instructions", "--eliminate-dead-members", "--eliminate-local-single-store", "--merge-blocks", "--eliminate-local-multi-store", "--redundancy-elimination", "--simplify-instructions", "--eliminate-dead-code-aggressive", "--cfg-cleanup" };
240 Объявляет — const bool bIsBindless = Input.IsBindlessEnabled();
243 Объявляет — TMap<FString, TArray<uint32>> ExcludedResources;
244 Объявляет — auto DiffResourceArrays = [&](const uint32 SpecHash, const TArray<SpvReflectDescriptorBinding*>& UnspecArray, const TArray<SpvReflectDescriptorBinding*>& SpecArray) { for (SpvReflectDescriptorBinding* UnspecBinding : UnspecArray) { if (!SpecArray.FindByPredicate([UnspecBinding](SpvReflectDescriptorBinding* SpecBinding) { return FCStringAnsi::Strcmp(UnspecBinding->name, SpecBinding->name) == 0; })) { TArray<uint32>& Hashes = ExcludedResources.FindOrAdd(UnspecBinding->name); Hashes.Add(SpecHash); } } };
258 Объявляет — auto DiffBindlessResources = [&](const uint32 SpecHash, const SpvReflectBlockVariable& UnspecGlobals, const SpvReflectBlockVariable& SpecGlobals) { TConstArrayView<SpvReflectBlockVariable> UnspecMembers(UnspecGlobals.members, UnspecGlobals.member_count); TConstArrayView<SpvReflectBlockVariable> SpecMembers(SpecGlobals.members, SpecGlobals.member_count); for (const SpvReflectBlockVariable& UnspecMember : UnspecMembers) { const FString MemberName(UnspecMember.name); FStringView AdjustedMemberName(MemberName); const EShaderParameterType BindlessParameterType = FShaderParameterParser::ParseAndRemoveBindlessParameterPrefix(AdjustedMemberName); if (BindlessParameterType != EShaderParameterType::LooseData) { if (!SpecMembers.FindByPredicate([&UnspecMember](const SpvReflectBlockVariable& SpecMember) { return (FCStringAnsi::Strcmp(UnspecMember.name, SpecMember.name) == 0); })) { TArray<uint32>& Hashes = ExcludedResources.FindOrAdd(FString(AdjustedMemberName)); Hashes.Add(SpecHash); } } } };
280 Объявляет — auto ProcessFullSpecialization = [&](const TArray<int32>& SpecValues) { // Set the default values to the combination we are evaluating for (SpvReflectSpecializationConstant* SpirvSpecConst : SPIRVSpecConsts) { checkf(SpirvSpecConst->default_value_size == 4, TEXT("All specialization constants should current be 32bit wide.")); checkf(SpirvSpecConst->constant_id < (uint32)SpecializationConstantValues.Num(), TEXT("Specialization constants index out of bounds.")); *((int32*)SpirvSpecConst->default_value) = SpecValues[SpirvSpecConst->constant_id]; } TArray<uint32> SpirvCopy(Reflection.GetCode(), Reflection.GetCodeSize() / sizeof(uint32)); if (CompilerContext.OptimizeSpirv(SpirvCopy, OptimizerConfig, UE_ARRAY_COUNT(OptimizerConfig))) { // Return code reflection if requested for shader analysis if (Input.Environment.CompilerFlags.Contains(CFLAG_OutputAnalysisArtifacts)) { FGenericShaderStat SpecConstReflection; if (CrossCompiler::FShaderConductorContext::Disassemble(CrossCompiler::EShaderConductorIR::Spirv, SpirvCopy.GetData(), SpirvCopy.NumBytes(), SpecConstReflection)) { FString SpecValString; for (int32 SpecId : SpecValues) { SpecValString.Append(FString::Printf(TEXT(".%d"), SpecId)); } SpecConstReflection.StatName = FName(SpecConstReflection.StatName.ToString() + SpecValString); Output.ShaderStatistics.Add(MoveTemp(SpecConstReflection)); } } // Parse the new SPIRV (no need to copy the SPIRV again) spv_reflect::ShaderModule EvalReflection(SpirvCopy.NumBytes(), SpirvCopy.GetData(), SPV_REFLECT_MODULE_FLAG_NO_COPY); // Grab resources in SPIRV with spec constats evaluated FSpirvReflectBindings EvalBindings; EvalBindings.GatherDescriptorBindings(EvalReflection); const uint32 SpecHash = GetTypeHash(SpecValues); if (bIsBindless) { const SpvReflectDescriptorBinding* const* UnspecializedGlobals = UnspecializedBindings.UniformBuffers.FindByPredicate([](const SpvReflectDescriptorBinding* Binding) { return FCStringAnsi::Strcmp("$Globals", Binding->name) == 0; }); SpvReflectDescriptorBinding** SpecializedGlobals = EvalBindings.UniformBuffers.FindByPredicate([](SpvReflectDescriptorBinding* Binding) { return FCStringAnsi::Strcmp("$Globals", Binding->name) == 0; }); if (UnspecializedGlobals && SpecializedGlobals) { DiffBindlessResources(SpecHash, (*UnspecializedGlobals)->block, (*SpecializedGlobals)->block); } } else { DiffResourceArrays(SpecHash, UnspecializedBindings.UniformBuffers, EvalBindings.UniformBuffers); DiffResourceArrays(SpecHash, UnspecializedBindings.Samplers, EvalBindings.Samplers); DiffResourceArrays(SpecHash, UnspecializedBindings.TextureSRVs, EvalBindings.TextureSRVs); DiffResourceArrays(SpecHash, UnspecializedBindings.TextureUAVs, EvalBindings.TextureUAVs); DiffResourceArrays(SpecHash, UnspecializedBindings.TBufferSRVs, EvalBindings.TBufferSRVs); DiffResourceArrays(SpecHash, UnspecializedBindings.TBufferUAVs, EvalBindings.TBufferUAVs); DiffResourceArrays(SpecHash, UnspecializedBindings.SBufferSRVs, EvalBindings.SBufferSRVs); DiffResourceArrays(SpecHash, UnspecializedBindings.SBufferUAVs, EvalBindings.SBufferUAVs); DiffResourceArrays(SpecHash, UnspecializedBindings.AccelerationStructures, EvalBindings.AccelerationStructures); } } };
354 Объявляет — TArray<int32> SpecValues;
355 Вызывает SpecValues.SetNumZeroed(TotalSpecializationCount)
356 Объявляет — const TFunction<void(int32)> ProcessDimension = [&](const int32 DimensionIndex) { for (int32 SpecIndex = 0; SpecIndex < SpecializationConstantValues[DimensionIndex].Num(); ++SpecIndex) { SpecValues[DimensionIndex] = SpecializationConstantValues[DimensionIndex][SpecIndex]; if (DimensionIndex < SpecializationConstantValues.Num() - 1) { ProcessDimension(DimensionIndex + 1); } else { ProcessFullSpecialization(SpecValues); } } };
374 Вызывает ProcessDimension(0)
384 Объявляет — FSpecializationConstantData SpecializationConstantData;
385 Записывает в SpecializationConstantData.Values значение Input.Environment.SpecializationConstantValues
387 Объявляет — TMap<uint32, TArray<uint32>> ExclusionMap;
388 Объявляет — const TMap<FString, FParameterAllocation>& ParameterMap = Output.ParameterMap.ParameterMap;
389 Перебор — for (auto& Pair : ExcludedResources)
391   Если (const FParameterAllocation* Param = ParameterMap.Find(Pair.Key))
393     Объявляет — TArray<uint32>& Hashes = ExclusionMap.FindOrAdd(Param->BaseIndex);
394     Записывает в Hashes значение MoveTemp(Pair.Value)
397 Вызывает SpecializationConstantData.SetExclusionMap(MoveTemp(ExclusionMap))
398 Вызывает SpecializationConstantData.Sort()
399 Возвращает SpecializationConstantData
```

<a id="sym-961971"></a>

## UE::ShaderCompilerCommon::ProcessSpirvSpecializationConstants::__anonc19c71590102

Source/Developer/ShaderCompilerCommon/Internal/ShaderCompilerCommonInternal.cpp, строка 245 · function

```
UE::ShaderCompilerCommon::ProcessSpirvSpecializationConstants::__anonc19c71590102(const uint32 SpecHash, const TArray<SpvReflectDescriptorBinding*>& UnspecArray, const TArray<SpvReflectDescriptorBinding*>& SpecArray)
```

Лямбда AST · строки 245–256

```
244 Захват лямбды — [&]
246 Перебор — for (SpvReflectDescriptorBinding* UnspecBinding : UnspecArray)
248   Если (!SpecArray.FindByPredicate([UnspecBinding](SpvReflectDescriptorBinding* SpecBinding) { return FCStringAnsi::Strcmp(UnspecBinding->name, SpecBinding->name) == 0; }))
252     Объявляет — TArray<uint32>& Hashes = ExcludedResources.FindOrAdd(UnspecBinding->name);
253     Вызывает Hashes.Add(SpecHash)
```

<a id="sym-961972"></a>

## UE::ShaderCompilerCommon::ProcessSpirvSpecializationConstants::__anonc19c71590102::__anonc19c71590202

Source/Developer/ShaderCompilerCommon/Internal/ShaderCompilerCommonInternal.cpp, строка 248 · function

```
UE::ShaderCompilerCommon::ProcessSpirvSpecializationConstants::__anonc19c71590102::__anonc19c71590202(SpvReflectDescriptorBinding* SpecBinding)
```

Лямбда AST · строки 248–250

```
248 Захват лямбды — [UnspecBinding]
249 Возвращает FCStringAnsi::Strcmp(UnspecBinding->name, SpecBinding->name) == 0
```

<a id="sym-961973"></a>

## UE::ShaderCompilerCommon::ProcessSpirvSpecializationConstants::__anonc19c71590302

Source/Developer/ShaderCompilerCommon/Internal/ShaderCompilerCommonInternal.cpp, строка 259 · function

```
UE::ShaderCompilerCommon::ProcessSpirvSpecializationConstants::__anonc19c71590302(const uint32 SpecHash, const SpvReflectBlockVariable& UnspecGlobals, const SpvReflectBlockVariable& SpecGlobals)
```

Лямбда AST · строки 259–278

```
258 Захват лямбды — [&]
260 Объявляет — TConstArrayView<SpvReflectBlockVariable> UnspecMembers(UnspecGlobals.members, UnspecGlobals.member_count);
261 Объявляет — TConstArrayView<SpvReflectBlockVariable> SpecMembers(SpecGlobals.members, SpecGlobals.member_count);
262 Перебор — for (const SpvReflectBlockVariable& UnspecMember : UnspecMembers)
264   Объявляет — const FString MemberName(UnspecMember.name);
265   Объявляет — FStringView AdjustedMemberName(MemberName);
266   Объявляет — const EShaderParameterType BindlessParameterType = FShaderParameterParser::ParseAndRemoveBindlessParameterPrefix(AdjustedMemberName);
267   Если (BindlessParameterType != EShaderParameterType::LooseData)
269     Если (!SpecMembers.FindByPredicate([&UnspecMember](const SpvReflectBlockVariable& SpecMember) { return (FCStringAnsi::Strcmp(UnspecMember.name, SpecMember.name) == 0); }))
273       Объявляет — TArray<uint32>& Hashes = ExcludedResources.FindOrAdd(FString(AdjustedMemberName));
274       Вызывает Hashes.Add(SpecHash)
```

<a id="sym-961974"></a>

## UE::ShaderCompilerCommon::ProcessSpirvSpecializationConstants::__anonc19c71590302::__anonc19c71590402

Source/Developer/ShaderCompilerCommon/Internal/ShaderCompilerCommonInternal.cpp, строка 269 · function

```
UE::ShaderCompilerCommon::ProcessSpirvSpecializationConstants::__anonc19c71590302::__anonc19c71590402(const SpvReflectBlockVariable& SpecMember)
```

Лямбда AST · строки 269–271

```
269 Захват лямбды — [&UnspecMember]
270 Возвращает (FCStringAnsi::Strcmp(UnspecMember.name, SpecMember.name) == 0)
```

<a id="sym-961975"></a>

## UE::ShaderCompilerCommon::ProcessSpirvSpecializationConstants::__anonc19c71590502

Source/Developer/ShaderCompilerCommon/Internal/ShaderCompilerCommonInternal.cpp, строка 281 · function

```
UE::ShaderCompilerCommon::ProcessSpirvSpecializationConstants::__anonc19c71590502(const TArray<int32>& SpecValues)
```

Лямбда AST · строки 281–351

```
280 Захват лямбды — [&]
283 Перебор — for (SpvReflectSpecializationConstant* SpirvSpecConst : SPIRVSpecConsts)
285   Вызывает checkf(SpirvSpecConst->default_value_size == 4, TEXT("All specialization constants should current be 32bit wide."))
286   Вызывает checkf(SpirvSpecConst->constant_id < (uint32)SpecializationConstantValues.Num(), TEXT("Specialization constants index out of bounds."))
288   Записывает в *((int32*)SpirvSpecConst->default_value) значение SpecValues[SpirvSpecConst->constant_id]
291 Объявляет — TArray<uint32> SpirvCopy(Reflection.GetCode(), Reflection.GetCodeSize() / sizeof(uint32));
293 Если (CompilerContext.OptimizeSpirv(SpirvCopy, OptimizerConfig, UE_ARRAY_COUNT(OptimizerConfig)))
296   Если (Input.Environment.CompilerFlags.Contains(CFLAG_OutputAnalysisArtifacts))
298     Объявляет — FGenericShaderStat SpecConstReflection;
299     Если (CrossCompiler::FShaderConductorContext::Disassemble(CrossCompiler::EShaderConductorIR::Spirv, SpirvCopy.GetData(), SpirvCopy.NumBytes(), SpecConstReflection))
301       Объявляет — FString SpecValString;
302       Перебор — for (int32 SpecId : SpecValues)
304         Вызывает SpecValString.Append(FString::Printf(TEXT(".%d"), SpecId))
306       Записывает в SpecConstReflection.StatName значение FName(SpecConstReflection.StatName.ToString() + SpecValString)
308       Вызывает Output.ShaderStatistics.Add(MoveTemp(SpecConstReflection))
313   Объявляет — spv_reflect::ShaderModule EvalReflection(SpirvCopy.NumBytes(), SpirvCopy.GetData(), SPV_REFLECT_MODULE_FLAG_NO_COPY);
316   Объявляет — FSpirvReflectBindings EvalBindings;
317   Вызывает EvalBindings.GatherDescriptorBindings(EvalReflection)
319   Объявляет — const uint32 SpecHash = GetTypeHash(SpecValues);
321   Если (bIsBindless)
323     Объявляет — const SpvReflectDescriptorBinding* const* UnspecializedGlobals = UnspecializedBindings.UniformBuffers.FindByPredicate([](const SpvReflectDescriptorBinding* Binding) { return FCStringAnsi::Strcmp("$Globals", Binding->name) == 0; });
328     Объявляет — SpvReflectDescriptorBinding** SpecializedGlobals = EvalBindings.UniformBuffers.FindByPredicate([](SpvReflectDescriptorBinding* Binding) { return FCStringAnsi::Strcmp("$Globals", Binding->name) == 0; });
333     Если (UnspecializedGlobals && SpecializedGlobals)
335       Вызывает DiffBindlessResources(SpecHash, (*UnspecializedGlobals)->block, (*SpecializedGlobals)->block)
338   Иначе
340     Вызывает DiffResourceArrays(SpecHash, UnspecializedBindings.UniformBuffers, EvalBindings.UniformBuffers)
341     Вызывает DiffResourceArrays(SpecHash, UnspecializedBindings.Samplers, EvalBindings.Samplers)
342     Вызывает DiffResourceArrays(SpecHash, UnspecializedBindings.TextureSRVs, EvalBindings.TextureSRVs)
343     Вызывает DiffResourceArrays(SpecHash, UnspecializedBindings.TextureUAVs, EvalBindings.TextureUAVs)
344     Вызывает DiffResourceArrays(SpecHash, UnspecializedBindings.TBufferSRVs, EvalBindings.TBufferSRVs)
345     Вызывает DiffResourceArrays(SpecHash, UnspecializedBindings.TBufferUAVs, EvalBindings.TBufferUAVs)
346     Вызывает DiffResourceArrays(SpecHash, UnspecializedBindings.SBufferSRVs, EvalBindings.SBufferSRVs)
347     Вызывает DiffResourceArrays(SpecHash, UnspecializedBindings.SBufferUAVs, EvalBindings.SBufferUAVs)
348     Вызывает DiffResourceArrays(SpecHash, UnspecializedBindings.AccelerationStructures, EvalBindings.AccelerationStructures)
```

<a id="sym-961976"></a>

## UE::ShaderCompilerCommon::ProcessSpirvSpecializationConstants::__anonc19c71590502::__anonc19c71590602

Source/Developer/ShaderCompilerCommon/Internal/ShaderCompilerCommonInternal.cpp, строка 324 · function

```
UE::ShaderCompilerCommon::ProcessSpirvSpecializationConstants::__anonc19c71590502::__anonc19c71590602(const SpvReflectDescriptorBinding* Binding)
```

Лямбда AST · строки 324–326

```
324 Захват лямбды — []
325 Возвращает FCStringAnsi::Strcmp("$Globals", Binding->name) == 0
```

<a id="sym-961977"></a>

## UE::ShaderCompilerCommon::ProcessSpirvSpecializationConstants::__anonc19c71590502::__anonc19c71590702

Source/Developer/ShaderCompilerCommon/Internal/ShaderCompilerCommonInternal.cpp, строка 329 · function

```
UE::ShaderCompilerCommon::ProcessSpirvSpecializationConstants::__anonc19c71590502::__anonc19c71590702(SpvReflectDescriptorBinding* Binding)
```

Лямбда AST · строки 329–331

```
329 Захват лямбды — []
330 Возвращает FCStringAnsi::Strcmp("$Globals", Binding->name) == 0
```

<a id="sym-961978"></a>

## UE::ShaderCompilerCommon::ProcessSpirvSpecializationConstants::__anonc19c71590802

Source/Developer/ShaderCompilerCommon/Internal/ShaderCompilerCommonInternal.cpp, строка 357 · function

```
UE::ShaderCompilerCommon::ProcessSpirvSpecializationConstants::__anonc19c71590802(const int32 DimensionIndex)
```

Лямбда AST · строки 357–371

```
356 Захват лямбды — [&]
358 Цикл — for (int32 SpecIndex = 0; SpecIndex < SpecializationConstantValues[DimensionIndex].Num(); ++SpecIndex)
360   Записывает в SpecValues[DimensionIndex] значение SpecializationConstantValues[DimensionIndex][SpecIndex]
362   Если (DimensionIndex < SpecializationConstantValues.Num() - 1)
364     Вызывает ProcessDimension(DimensionIndex + 1)
366   Иначе
368     Вызывает ProcessFullSpecialization(SpecValues)
```

<a id="sym-961979"></a>

## UE::ShaderCompilerCommon::RemoveUnusedOutputs

Source/Developer/ShaderCompilerCommon/Internal/ShaderCompilerCommonInternal.h, строка 20 · prototype

```
bool UE::ShaderCompilerCommon::RemoveUnusedOutputs(const FShaderCompilerInput & CompilerInput,FShaderCompilerOutput & CompilerOutput,FString & InOutSourceCode,FString & InOutEntryPoint,TConstArrayView<FStringView> InUsedOutputs,TConstArrayView<FStringView> InExceptions,TConstArrayView<UE::HlslParser::FScopedDeclarations> InScopedDeclarations)
```

[Разбор связанной реализации](symbols-0962.md#sym-961958)

<a id="sym-961980"></a>

## UE::ShaderCompilerCommon::RemoveUnusedInputs

Source/Developer/ShaderCompilerCommon/Internal/ShaderCompilerCommonInternal.h, строка 30 · prototype

```
bool UE::ShaderCompilerCommon::RemoveUnusedInputs(const FShaderCompilerInput & CompilerInput,FShaderCompilerOutput & CompilerOutput,FStringView InSourceCode,FStringView InEntryPointName,TConstArrayView<FString> InUsedInputs,TConstArrayView<UE::HlslParser::FScopedDeclarations> InScopedDeclarations={} )
```

[Разбор связанной реализации](symbols-0962.md#sym-961959)

<a id="sym-961981"></a>

## UE::ShaderCompilerCommon::GetDxcMalloc

Source/Developer/ShaderCompilerCommon/Internal/ShaderCompilerCommonInternal.h, строка 41 · prototype

```
IMalloc * UE::ShaderCompilerCommon::GetDxcMalloc()
```

[Разбор связанной реализации](symbols-0962.md#sym-961969)

Комментарий исходника

```
Get an IMalloc to overload DXC's allocator with our own in Windows
```

<a id="sym-961982"></a>

## UE::ShaderCompilerCommon::ProcessSpirvSpecializationConstants

Source/Developer/ShaderCompilerCommon/Internal/ShaderCompilerCommonInternal.h, строка 44 · prototype

```
FSpecializationConstantData UE::ShaderCompilerCommon::ProcessSpirvSpecializationConstants(const FShaderCompilerInput & Input,CrossCompiler::FShaderConductorContext & CompilerContext,spv_reflect::ShaderModule & Reflection,const FSpirvReflectBindings & UnspecializedBindings,FShaderCompilerOutput & Output)
```

[Разбор связанной реализации](symbols-0962.md#sym-961970)

<a id="sym-961983"></a>

## CrossCompiler::GetCrossCompilerLock

Source/Developer/ShaderCompilerCommon/Private/CrossCompiler.cpp, строка 7 · function

```
FCriticalSection * CrossCompiler::GetCrossCompilerLock()
```

AST · строки 7–11

```
9 Объявляет — static FCriticalSection HlslCcCs;
10 Возвращает &HlslCcCs
```

<a id="sym-961984"></a>

## DigestHash

Source/Developer/ShaderCompilerCommon/Private/DXCWrapper.cpp, строка 20 · function

```
BOOL __stdcall DigestHash(DIGEST_HANDLE Handle,PBYTE Data,DWORD Length)
```

AST · строки 20–25

```
22 Объявляет — FXxHash64Builder& Hasher = *reinterpret_cast<FXxHash64Builder*>(Handle);
23 Вызывает Hasher.Update(Data, Length)
24 Возвращает true
```

<a id="sym-961985"></a>

## GetLoadedModuleVersion

Source/Developer/ShaderCompilerCommon/Private/DXCWrapper.cpp, строка 28 · function

```
uint64 GetLoadedModuleVersion(const TCHAR * ModuleName)
```

AST · строки 28–67

```
30 Ветка препроцессора — #if PLATFORM_WINDOWS
31   Объявляет — HMODULE ModuleDll = ::GetModuleHandleW(ModuleName);
32   Если (ModuleDll == nullptr)
34     Возвращает 0
37   Объявляет — TCHAR DllPath[4096] = {};
38   Объявляет — int32 PathLen = ::GetModuleFileNameW(ModuleDll, DllPath, UE_ARRAY_COUNT(DllPath));
39   Если (PathLen == 0)
41     Возвращает 0
43   Вызывает check(PathLen < UE_ARRAY_COUNT(DllPath))
45   Объявляет — HANDLE DllHandle = ::CreateFileW(DllPath, GENERIC_READ, FILE_SHARE_READ | FILE_SHARE_WRITE, nullptr, OPEN_EXISTING, 0, nullptr);
46   Объявляет — FXxHash64Builder FileHashBuilder;
50   Объявляет — static FCriticalSection ImageHlpCs;
52   Объявляет — FScopeLock Lock(&ImageHlpCs);
53   Объявляет — bool bResult = ImageGetDigestStream( DllHandle, CERT_PE_IMAGE_DIGEST_ALL_IMPORT_INFO | CERT_PE_IMAGE_DIGEST_RESOURCES, DigestHash, reinterpret_cast<DIGEST_HANDLE>(&FileHashBuilder));
58   Вызывает check(bResult)
61   Вызывает CloseHandle(DllHandle)
63   Возвращает FileHashBuilder.Finalize().Hash
64   Ветка препроцессора — #else // PLATFORM_WINDOWS
65     Возвращает 0
```

<a id="sym-961986"></a>

## FDllHandle::FDllHandle

Source/Developer/ShaderCompilerCommon/Private/DXCWrapper.cpp, строка 69 · function

```
FDllHandle::FDllHandle(const TCHAR * InFilename)
```

AST · строки 69–82

```
71 Ветка препроцессора — #if PLATFORM_WINDOWS
72   Вызывает check(InFilename && *InFilename)
73   Ветка препроцессора — #if PLATFORM_CPU_ARM_FAMILY && !PLATFORM_WINDOWS_ARM64EC
74     Объявляет — FString ShaderConductorDir = FPaths::EngineDir() / TEXT("Binaries/ThirdParty/ShaderConductor/WinArm64");
75     Ветка препроцессора — #else
76       Объявляет — FString ShaderConductorDir = FPaths::EngineDir() / TEXT("Binaries/ThirdParty/ShaderConductor/Win64");
78   Объявляет — FString ModulePath = ShaderConductorDir / InFilename;
79   Записывает в Handle значение FPlatformProcess::GetDllHandle(*ModulePath)
80   Вызывает checkf(Handle, TEXT("Failed to load module: %s"), *ModulePath)
```

<a id="sym-961987"></a>

## FDllHandle::~FDllHandle

Source/Developer/ShaderCompilerCommon/Private/DXCWrapper.cpp, строка 84 · function

```
FDllHandle::~FDllHandle()
```

AST · строки 84–91

```
86 Если (Handle)
88   Вызывает FPlatformProcess::FreeDllHandle(Handle)
89   Записывает в Handle значение nullptr
```

<a id="sym-961988"></a>

## FDxcModuleWrapper::FDxcModuleWrapper

Source/Developer/ShaderCompilerCommon/Private/DXCWrapper.cpp, строка 94 · function

```
FDxcModuleWrapper::FDxcModuleWrapper()
```

AST · строки 94–117

```
96 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FDxcModuleWrapper::FDxcModuleWrapper)
98 Если (!GDxcHandle.IsValid())
100   Записывает в GDxilHandle значение new FDllHandle(TEXT("dxil.dll"))
101   Записывает в GDxcHandle значение new FDllHandle(TEXT("dxcompiler.dll"))
103 Иначе
105   Вызывает GDxilHandle->AddRef()
106   Вызывает GDxcHandle->AddRef()
109 Объявляет — static uint64 DxcVersion = GetLoadedModuleVersion(TEXT("dxcompiler.dll"));
114 Объявляет — static uint64 DxilVersion = GetLoadedModuleVersion(TEXT("dxil.dll"));
116 Записывает в ModuleVersionHash значение HashCombine(GetTypeHash(DxcVersion), GetTypeHash(DxilVersion))
```

<a id="sym-961989"></a>

## FDxcModuleWrapper::~FDxcModuleWrapper

Source/Developer/ShaderCompilerCommon/Private/DXCWrapper.cpp, строка 119 · function

```
FDxcModuleWrapper::~FDxcModuleWrapper()
```

AST · строки 119–123

```
121 Вызывает GDxcHandle.SafeRelease()
122 Вызывает GDxilHandle.SafeRelease()
```

<a id="sym-961990"></a>

## FShaderConductorModuleWrapper::FShaderConductorModuleWrapper

Source/Developer/ShaderCompilerCommon/Private/DXCWrapper.cpp, строка 126 · function

```
FShaderConductorModuleWrapper::FShaderConductorModuleWrapper()
```

AST · строки 126–140

```
128 Если (!GShaderConductorHandle.IsValid())
130   Записывает в GShaderConductorHandle значение new FDllHandle(TEXT("ShaderConductor.dll"))
132 Иначе
134   Вызывает GShaderConductorHandle->AddRef()
137 Объявляет — static uint64 DllVersion = GetLoadedModuleVersion(TEXT("ShaderConductor.dll"));
139 Записывает в ModuleVersionHash значение HashCombine(GetTypeHash(DllVersion), FDxcModuleWrapper::GetModuleVersionHash())
```

<a id="sym-961991"></a>

## FShaderConductorModuleWrapper::~FShaderConductorModuleWrapper

Source/Developer/ShaderCompilerCommon/Private/DXCWrapper.cpp, строка 142 · function

```
FShaderConductorModuleWrapper::~FShaderConductorModuleWrapper()
```

Передаёт управление GShaderConductorHandle.SafeRelease без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 142–145

```
144 Вызывает GShaderConductorHandle.SafeRelease()
```

<a id="sym-961992"></a>

## CrossCompiler::MetaDataPrintf

Source/Developer/ShaderCompilerCommon/Private/HlslccHeaderWriter.cpp, строка 16 · function

```
void CrossCompiler::MetaDataPrintf(FString & MetaData,UE::Core::TCheckedFormatString<FString::FmtCharType,Types...> Fmt,Types...Args)
```

AST · строки 16–23

```
18 Если (!MetaData.IsEmpty())
20   Обновляет MetaData операцией += с TEXT(",")
22 Обновляет MetaData операцией += с FString::Printf(Fmt, Args...)
```

<a id="sym-961993"></a>

## CrossCompiler::FHlslccHeaderWriter::WriteSourceInfo

Source/Developer/ShaderCompilerCommon/Private/HlslccHeaderWriter.cpp, строка 25 · function

```
void CrossCompiler::FHlslccHeaderWriter::WriteSourceInfo(const TCHAR * VirtualSourceFilePath,const TCHAR * EntryPointName)
```

AST · строки 25–30

```
27 Вызывает check(VirtualSourceFilePath != nullptr)
28 Вызывает check(EntryPointName != nullptr)
29 Записывает в Strings.SourceInfo значение FString::Printf(TEXT("%s:%s"), VirtualSourceFilePath, EntryPointName)
```

<a id="sym-961994"></a>

## CrossCompiler::FHlslccHeaderWriter::WriteCompilerInfo

Source/Developer/ShaderCompilerCommon/Private/HlslccHeaderWriter.cpp, строка 32 · function

```
void CrossCompiler::FHlslccHeaderWriter::WriteCompilerInfo(const TCHAR * CompilerName)
```

AST · строки 32–36

```
34 Вызывает check(CompilerName != nullptr)
35 Записывает в Strings.CompilerInfo значение CompilerName
```

<a id="sym-961995"></a>

## CrossCompiler::FHlslccHeaderWriter::WriteInputAttribute

Source/Developer/ShaderCompilerCommon/Private/HlslccHeaderWriter.cpp, строка 38 · function

```
void CrossCompiler::FHlslccHeaderWriter::WriteInputAttribute(const SpvReflectInterfaceVariable & Attribute)
```

Передаёт управление WriteIOAttribute с аргументами Strings.InputAttributes, Attribute, /*bIsInput:*/ true. Сам вызов записан как отдельная инструкция.

AST · строки 38–41

```
40 Вызывает WriteIOAttribute(Strings.InputAttributes, Attribute, /*bIsInput:*/ true)
```

<a id="sym-961996"></a>

## CrossCompiler::FHlslccHeaderWriter::WriteInputAttribute

Source/Developer/ShaderCompilerCommon/Private/HlslccHeaderWriter.cpp, строка 43 · function

```
void CrossCompiler::FHlslccHeaderWriter::WriteInputAttribute(const TCHAR * AttributeName,const TCHAR * TypeSpecifier,int32 Location,bool bLocationPrefix,bool bLocationSuffix)
```

Передаёт управление WriteIOAttribute с аргументами Strings.InputAttributes, AttributeName, TypeSpecifier, Location, bLocationPrefix, bLocationSuffix. Сам вызов записан как отдельная инструкция.

AST · строки 43–46

```
45 Вызывает WriteIOAttribute(Strings.InputAttributes, AttributeName, TypeSpecifier, Location, bLocationPrefix, bLocationSuffix)
```

<a id="sym-961997"></a>

## CrossCompiler::FHlslccHeaderWriter::WriteOutputAttribute

Source/Developer/ShaderCompilerCommon/Private/HlslccHeaderWriter.cpp, строка 48 · function

```
void CrossCompiler::FHlslccHeaderWriter::WriteOutputAttribute(const SpvReflectInterfaceVariable & Attribute)
```

Передаёт управление WriteIOAttribute с аргументами Strings.OutputAttributes, Attribute, /*bIsInput:*/ false. Сам вызов записан как отдельная инструкция.

AST · строки 48–51

```
50 Вызывает WriteIOAttribute(Strings.OutputAttributes, Attribute, /*bIsInput:*/ false)
```

<a id="sym-961998"></a>

## CrossCompiler::FHlslccHeaderWriter::WriteOutputAttribute

Source/Developer/ShaderCompilerCommon/Private/HlslccHeaderWriter.cpp, строка 53 · function

```
void CrossCompiler::FHlslccHeaderWriter::WriteOutputAttribute(const TCHAR * AttributeName,const TCHAR * TypeSpecifier,int32 Location,bool bLocationPrefix,bool bLocationSuffix)
```

Передаёт управление WriteIOAttribute с аргументами Strings.OutputAttributes, AttributeName, TypeSpecifier, Location, bLocationPrefix, bLocationSuffix. Сам вызов записан как отдельная инструкция.

AST · строки 53–56

```
55 Вызывает WriteIOAttribute(Strings.OutputAttributes, AttributeName, TypeSpecifier, Location, bLocationPrefix, bLocationSuffix)
```

<a id="sym-961999"></a>

## CrossCompiler::ConvertMetaDataTypeSpecifierPrimary

Source/Developer/ShaderCompilerCommon/Private/HlslccHeaderWriter.cpp, строка 58 · function

```
void CrossCompiler::ConvertMetaDataTypeSpecifierPrimary(const SpvReflectTypeDescription & TypeSpecifier,FString & OutTypeName,uint32 & OutTypeBitWidth,bool bBaseTypeOnly)
```

AST · строки 58–112

```
61 Если (TypeSpecifier.type_flags & SPV_REFLECT_TYPE_FLAG_BOOL)
63   Обновляет OutTypeName операцией += с TEXT('b')
64   Записывает в OutTypeBitWidth значение 8
66 Иначе
66   Если (TypeSpecifier.type_flags & SPV_REFLECT_TYPE_FLAG_INT)
68     Если (TypeSpecifier.traits.numeric.scalar.signedness)
70       Обновляет OutTypeName операцией += с TEXT('i')
72     Иначе
74       Обновляет OutTypeName операцией += с TEXT('u')
76     Записывает в OutTypeBitWidth значение 32
78   Иначе
78     Если (TypeSpecifier.type_flags & SPV_REFLECT_TYPE_FLAG_FLOAT)
80       Если (TypeSpecifier.traits.numeric.scalar.width == 16)
82         Обновляет OutTypeName операцией += с TEXT('h')
83         Записывает в OutTypeBitWidth значение 16
85       Иначе
87         Обновляет OutTypeName операцией += с TEXT('f')
88         Записывает в OutTypeBitWidth значение 32
92 Если (!bBaseTypeOnly)
95   Объявляет — const SpvReflectTypeFlags SpvScalarTypeFlags = (SPV_REFLECT_TYPE_FLAG_BOOL | SPV_REFLECT_TYPE_FLAG_INT | SPV_REFLECT_TYPE_FLAG_FLOAT);
96   Если (TypeSpecifier.type_flags & SPV_REFLECT_TYPE_FLAG_VECTOR)
98     Объявляет — static const TCHAR* VectorDims = TEXT("1234");
99     Объявляет — const uint32 VectorSize = TypeSpecifier.traits.numeric.vector.component_count;
100     Вызывает check(VectorSize >= 1 && VectorSize <= 4)
101     Обновляет OutTypeName операцией += с VectorDims[VectorSize - 1]
103   Иначе
103     Если (TypeSpecifier.type_flags & SPV_REFLECT_TYPE_FLAG_MATRIX)
107     Иначе
107       Если ((TypeSpecifier.type_flags & SpvScalarTypeFlags) != 0)
109         Обновляет OutTypeName операцией += с TEXT('1')
```

<a id="sym-962000"></a>

## CrossCompiler::ConvertMetaDataTypeSpecifier

Source/Developer/ShaderCompilerCommon/Private/HlslccHeaderWriter.cpp, строка 114 · function

```
FString CrossCompiler::ConvertMetaDataTypeSpecifier(const SpvReflectTypeDescription & TypeSpecifier,uint32 * OutTypeBitWidth=nullptr,bool bBaseTypeOnly=false)
```

AST · строки 114–124

```
116 Объявляет — FString TypeName;
117 Объявляет — uint32 TypeBitWidth = sizeof(float) * 8;
118 Вызывает ConvertMetaDataTypeSpecifierPrimary(TypeSpecifier, TypeName, TypeBitWidth, bBaseTypeOnly)
119 Если (OutTypeBitWidth)
121   Записывает в *OutTypeBitWidth значение TypeBitWidth
123 Возвращает TypeName
```

