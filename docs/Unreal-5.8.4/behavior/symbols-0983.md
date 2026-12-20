# Записи 982001–983000

[По модулям](README.md) · [Предыдущий том](symbols-0982.md) · [Следующий том](symbols-0984.md)

<a id="sym-982001"></a>

## UE::Insights::TimingProfiler::STimingView::QuickFind_Execute::__anon2d3a19102402

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.cpp, строка 5629 · function

```
UE::Insights::TimingProfiler::STimingView::QuickFind_Execute::__anon2d3a19102402(const FString& Text, TArray<FString>& OutSuggestions)
```

Лямбда AST · строки 5629–5631

```
5628 Захват лямбды — [this]
5630 Вызывает this->PopulateRegionCategorySuggestionList(Text, OutSuggestions)
```

<a id="sym-982002"></a>

## UE::Insights::TimingProfiler::STimingView::GoToFrame_CanExecute

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.cpp, строка 5669 · function

```
bool UE::Insights::TimingProfiler::STimingView::GoToFrame_CanExecute() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 5669–5672

```
5671 Возвращает true
```

<a id="sym-982003"></a>

## UE::Insights::TimingProfiler::STimingView::GoToFrame_Execute

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.cpp, строка 5676 · function

```
void UE::Insights::TimingProfiler::STimingView::GoToFrame_Execute()
```

AST · строки 5676–5741

```
5678 Объявляет — using namespace UE::Insights::TimingProfiler;
5681 Объявляет — TSharedRef<SWindow> Window = SNew(SWindow) .Title(LOCTEXT("GoToFrameTitle", "Go to Frame")) .SizingRule(ESizingRule::Autosized) .SupportsMaximize(false) .SupportsMinimize(false);
5688 Объявляет — const FInsightsSettings& Settings = FInsightsManager::GetSettings();
5691 Объявляет — TSharedRef<SGoToFrameDialog> Dialog = SNew(SGoToFrameDialog) .ParentWindow(Window) .InitialFrameType(Settings.GetGoToFrameType()) .InitialFrameNumber(Settings.GetGoToFrameFrameNumber()) .InitialSelectTimeRange(Settings.IsGoToFrameSelectTimeRangeEnabled()) .InitialZoomTimingView(Settings.IsGoToFrameZoomTimingViewEnabled()) .OnNavigate_Lambda([this](double StartTime, double EndTime, uint64 FrameNumber, bool bSelectTimeRange, bool bZoomTimingView, ETraceFrameType FrameType) { // Whenever navigate is called with valid parameters, save the values to disk FInsightsSettings& MutableSettings = FInsightsManager::GetSettings(); MutableSettings.SetGoToFrameType(FrameType); MutableSettings.SetGoToFrameFrameNumber((int64)FrameNumber); MutableSettings.SetGoToFrameSelectTimeRange(bSelectTimeRange); MutableSettings.SetGoToFrameZoomTimingView(bZoomTimingView); MutableSettings.SaveToConfig(); // When navigating to a Game Frame, ensure Game Frames track is visible. Same for Render Frames. if (TSharedPtr<FFrameSharedState> FrameState = GetFrameSharedState()) { if (TSharedPtr<FFrameTimingTrack> Track = FrameState->GetFrameTrack((uint32)FrameType)) { if (!Track->IsVisible()) { Track->Show(); HandleTrackVisibilityChanged(); } } } // Zoom or center based on navigate parameters const double Duration = EndTime - StartTime; if (bZoomTimingView) { ZoomOnTimeInterval(StartTime - Duration * 0.1, Duration * 1.2); } else { CenterOnTimeInterval(StartTime, Duration); } if (bSelectTimeRange) { SelectTimeInterval(StartTime, Duration); } });
5738 Вызывает Window->SetContent(Dialog)
5739 Вызывает Window->SetWidgetToFocusOnActivate(Dialog->GetFrameNumberBox())
5740 Вызывает FSlateApplication::Get().AddModalWindow(Window, SharedThis(this))
```

<a id="sym-982004"></a>

## UE::Insights::TimingProfiler::STimingView::GoToFrame_Execute::__anon2d3a19102502

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.cpp, строка 5698 · function

```
UE::Insights::TimingProfiler::STimingView::GoToFrame_Execute::__anon2d3a19102502(double StartTime, double EndTime, uint64 FrameNumber, bool bSelectTimeRange, bool bZoomTimingView, ETraceFrameType FrameType)
```

Лямбда AST · строки 5698–5735

```
5697 Захват лямбды — [this]
5700 Объявляет — FInsightsSettings& MutableSettings = FInsightsManager::GetSettings();
5701 Вызывает MutableSettings.SetGoToFrameType(FrameType)
5702 Вызывает MutableSettings.SetGoToFrameFrameNumber((int64)FrameNumber)
5703 Вызывает MutableSettings.SetGoToFrameSelectTimeRange(bSelectTimeRange)
5704 Вызывает MutableSettings.SetGoToFrameZoomTimingView(bZoomTimingView)
5705 Вызывает MutableSettings.SaveToConfig()
5708 Если (TSharedPtr<FFrameSharedState> FrameState = GetFrameSharedState())
5710   Если (TSharedPtr<FFrameTimingTrack> Track = FrameState->GetFrameTrack((uint32)FrameType))
5712     Если (!Track->IsVisible())
5714       Вызывает Track->Show()
5715       Вызывает HandleTrackVisibilityChanged()
5721 Объявляет — const double Duration = EndTime - StartTime;
5722 Если (bZoomTimingView)
5724   Вызывает ZoomOnTimeInterval(StartTime - Duration * 0.1, Duration * 1.2)
5726 Иначе
5728   Вызывает CenterOnTimeInterval(StartTime, Duration)
5731 Если (bSelectTimeRange)
5733   Вызывает SelectTimeInterval(StartTime, Duration)
```

<a id="sym-982005"></a>

## UE::Insights::TimingProfiler::STimingView::GoToTime_CanExecute

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.cpp, строка 5745 · function

```
bool UE::Insights::TimingProfiler::STimingView::GoToTime_CanExecute() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 5745–5748

```
5747 Возвращает true
```

<a id="sym-982006"></a>

## UE::Insights::TimingProfiler::STimingView::GoToTime_Execute

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.cpp, строка 5752 · function

```
void UE::Insights::TimingProfiler::STimingView::GoToTime_Execute()
```

AST · строки 5752–5803

```
5754 Объявляет — using namespace UE::Insights::TimingProfiler;
5757 Объявляет — TSharedRef<SWindow> Window = SNew(SWindow) .Title(LOCTEXT("GoToTimeTitle", "Go to Time")) .SizingRule(ESizingRule::Autosized) .SupportsMaximize(false) .SupportsMinimize(false);
5764 Объявляет — const FInsightsSettings& Settings = FInsightsManager::GetSettings();
5767 Объявляет — TSharedRef<SGoToTimeDialog> Dialog = SNew(SGoToTimeDialog) .ParentWindow(Window) .InitialTime(Settings.GetGoToTimeTime()) .InitialSelectTimeRange(Settings.IsGoToTimeSelectTimeRangeEnabled()) .InitialZoomTimingView(Settings.IsGoToTimeZoomTimingViewEnabled()) .InitialTimeRangeDuration(Settings.GetGoToTimeTimeRangeDuration()) .OnNavigate_Lambda([this](double TargetTime, bool bSelectTimeRange, bool bZoomTimingView, double TimeRangeDuration) { // Whenever navigate is called with valid parameters, save the values to disk FInsightsSettings& MutableSettings = FInsightsManager::GetSettings(); MutableSettings.SetGoToTimeTime(TargetTime); MutableSettings.SetGoToTimeSelectTimeRange(bSelectTimeRange); MutableSettings.SetGoToTimeZoomTimingView(bZoomTimingView); MutableSettings.SetGoToTimeTimeRangeDuration(TimeRangeDuration); MutableSettings.SaveToConfig(); // TargetTime is the start of the interval if (bSelectTimeRange) { SelectTimeInterval(TargetTime, TimeRangeDuration); } if (bZoomTimingView) { ZoomOnTimeInterval(TargetTime - TimeRangeDuration * 0.1, TimeRangeDuration * 1.2); } else { CenterOnTimeInterval(TargetTime, 0.0); } });
5800 Вызывает Window->SetContent(Dialog)
5801 Вызывает Window->SetWidgetToFocusOnActivate(Dialog->GetTimeBox())
5802 Вызывает FSlateApplication::Get().AddModalWindow(Window, SharedThis(this))
```

<a id="sym-982007"></a>

## UE::Insights::TimingProfiler::STimingView::GoToTime_Execute::__anon2d3a19102602

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.cpp, строка 5774 · function

```
UE::Insights::TimingProfiler::STimingView::GoToTime_Execute::__anon2d3a19102602(double TargetTime, bool bSelectTimeRange, bool bZoomTimingView, double TimeRangeDuration)
```

Лямбда AST · строки 5774–5797

```
5773 Захват лямбды — [this]
5776 Объявляет — FInsightsSettings& MutableSettings = FInsightsManager::GetSettings();
5777 Вызывает MutableSettings.SetGoToTimeTime(TargetTime)
5778 Вызывает MutableSettings.SetGoToTimeSelectTimeRange(bSelectTimeRange)
5779 Вызывает MutableSettings.SetGoToTimeZoomTimingView(bZoomTimingView)
5780 Вызывает MutableSettings.SetGoToTimeTimeRangeDuration(TimeRangeDuration)
5781 Вызывает MutableSettings.SaveToConfig()
5784 Если (bSelectTimeRange)
5786   Вызывает SelectTimeInterval(TargetTime, TimeRangeDuration)
5789 Если (bZoomTimingView)
5791   Вызывает ZoomOnTimeInterval(TargetTime - TimeRangeDuration * 0.1, TimeRangeDuration * 1.2)
5793 Иначе
5795   Вызывает CenterOnTimeInterval(TargetTime, 0.0)
```

<a id="sym-982008"></a>

## UE::Insights::TimingProfiler::STimingView::SpawnQuickFindTab

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.cpp, строка 5807 · function

```
TSharedRef<SDockTab> UE::Insights::TimingProfiler::STimingView::SpawnQuickFindTab(const FSpawnTabArgs & Args)
```

AST · строки 5807–5834

```
5809 Объявляет — const TSharedRef<SDockTab> DockTab = SNew(SDockTab) .TabRole(ETabRole::NomadTab);
5812 Объявляет — const TSharedPtr<SWindow>& OwnerWindow = Args.GetOwnerWindow();
5813 Если (OwnerWindow.IsValid() && OwnerWindow != FSlateApplication::Get().FindWidgetWindow(SharedThis(this)))
5815   Объявляет — TSharedPtr<SWindow> TopmostAncestor = OwnerWindow->GetTopmostAncestor();
5816   Если (TopmostAncestor != OwnerWindow)
5818     Объявляет — const FVector2D DPIProbePoint = TopmostAncestor->GetPositionInScreen() + FVector2D(10.0, 10.0);
5819     Объявляет — const float LocalDPIScaleFactor = FPlatformApplicationMisc::GetDPIScaleFactorAtPoint(static_cast<float>(DPIProbePoint.X), static_cast<float>(DPIProbePoint.Y));
5820     Вызывает OwnerWindow->Resize(FVector2D(600 * LocalDPIScaleFactor, 400 * LocalDPIScaleFactor))
5824 Если (!QuickFindWidgetSharedPtr.IsValid())
5826   Возвращает DockTab
5829 Вызывает DockTab->SetContent(QuickFindWidgetSharedPtr.ToSharedRef())
5830 Вызывает QuickFindWidgetSharedPtr->SetParentTab(DockTab)
5831 Записывает в QuickFindWidgetWeakPtr значение QuickFindWidgetSharedPtr
5832 Вызывает QuickFindWidgetSharedPtr.Reset()
5833 Возвращает DockTab
```

<a id="sym-982009"></a>

## UE::Insights::TimingProfiler::STimingView::CloseQuickFindTab

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.cpp, строка 5838 · function

```
void UE::Insights::TimingProfiler::STimingView::CloseQuickFindTab()
```

AST · строки 5838–5849

```
5840 Объявляет — TSharedPtr<::Insights::SQuickFind> QuickFindWidget = QuickFindWidgetWeakPtr.Pin();
5841 Если (QuickFindWidget)
5843   Объявляет — TSharedPtr<SDockTab> QuickFindTab = QuickFindWidget->GetParentTab().Pin();
5844   Если (QuickFindTab.IsValid())
5846     Вызывает QuickFindTab->RequestCloseTab()
```

<a id="sym-982010"></a>

## UE::Insights::TimingProfiler::STimingView::TrimAndSaveAs_CanExecute

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.cpp, строка 5853 · function

```
bool UE::Insights::TimingProfiler::STimingView::TrimAndSaveAs_CanExecute() const
```

AST · строки 5853–5876

```
5855 Если (SelectionStartTime >= SelectionEndTime)
5857   Возвращает false
5860 Объявляет — TSharedPtr<FInsightsManager> InsightsManager = FInsightsManager::Get();
5862 Объявляет — ETraceStreamType TraceStreamType = InsightsManager->GetTraceStreamType();
5863 Если (TraceStreamType != ETraceStreamType::TraceFile && TraceStreamType != ETraceStreamType::TraceStore)
5866   Возвращает false
5869 Объявляет — TSharedPtr<const TraceServices::IAnalysisSession> Session = InsightsManager->GetSession();
5870 Если (!Session)
5872   Возвращает false
5875 Возвращает true
```

<a id="sym-982011"></a>

## UE::Insights::TimingProfiler::STimingView::TrimAndSaveAs_Execute

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.cpp, строка 5880 · function

```
void UE::Insights::TimingProfiler::STimingView::TrimAndSaveAs_Execute()
```

AST · строки 5880–5998

```
5882 Если (SelectionStartTime >= SelectionEndTime)
5884   Завершает вызов без значения
5887 Объявляет — TraceServices::FTrimParameters TrimParams;
5888 Записывает в TrimParams.StartTime значение SelectionStartTime
5889 Записывает в TrimParams.EndTime значение SelectionEndTime
5893 Объявляет — TSharedPtr<FInsightsManager> InsightsManager = FInsightsManager::Get();
5895 Объявляет — TSharedPtr<const TraceServices::IAnalysisSession> Session = InsightsManager->GetSession();
5896 Если (!Session)
5898   Вызывает UE_LOGF(LogTimingProfiler, Error, "[TraceTrimmer] Invalid session!")
5899   Завершает вызов без значения
5905 Объявляет — TUniquePtr<UE::Trace::IInDataStream> InputDataStream;
5906 Объявляет — FString InputTraceName;
5908 Объявляет — ETraceStreamType TraceStreamType = InsightsManager->GetTraceStreamType();
5909 Если (TraceStreamType == ETraceStreamType::TraceFile)
5911   Записывает в InputTraceName значение Session->GetName()
5912   Вызывает FPaths::NormalizeFilename(InputTraceName)
5914   Записывает в InputDataStream значение MakeUnique<UE::Trace::FFileDataStream>()
5915   Объявляет — UE::Trace::FFileDataStream* FileDataStream = (UE::Trace::FFileDataStream*)InputDataStream.Get();
5916   Если (!FileDataStream->Open(*InputTraceName))
5918     Вызывает UE_LOGF(LogTimingProfiler, Error, "[TraceTrimmer] Cannot open the input trace file ('%ls')!", *InputTraceName)
5919     Завершает вызов без значения
5922 Иначе
5922   Если (TraceStreamType == ETraceStreamType::TraceStore)
5924     Записывает в InputTraceName значение Session->GetName()
5925     Вызывает FPaths::NormalizeFilename(InputTraceName)
5927     Объявляет — const uint32 TraceId = Session->GetTraceId();
5929     Объявляет — UE::Trace::FStoreClient* StoreClient = InsightsManager->GetStoreClient();
5930     Если (StoreClient)
5932       Записывает в InputDataStream значение StoreClient->ReadTrace(TraceId)
5935     Если (!InputDataStream)
5937       Вызывает UE_LOGF(LogTimingProfiler, Error, "[TraceTrimmer] Cannot open the input trace stream ('%ls')!", *InputTraceName)
5938       Завершает вызов без значения
5941   Иначе
5943     Вызывает UE_LOGF(LogTimingProfiler, Error, "[TraceTrimmer] Unsupported input trace stream ('%ls')!", *InsightsManager->GetTraceName())
5944     Завершает вызов без значения
5950 Объявляет — TArray<FString> SaveFilenames;
5951 Объявляет — bool bDialogResult = false;
5953 Если (IDesktopPlatform* DesktopPlatform = FDesktopPlatformModule::Get())
5955   Объявляет — const FString DefaultPath = FPaths::ProjectSavedDir();
5956   Объявляет — const FString DefaultFile = FPaths::GetBaseFilename(InputTraceName) + TEXT("_trim.utrace");
5958   Записывает в bDialogResult значение DesktopPlatform->SaveFileDialog( FSlateApplication::Get().FindBestParentWindowHandleForDialogs(nullptr), LOCTEXT("SaveTrimmedTraceAs", "Save Trimmed Trace As").ToString(), DefaultPath, DefaultFile, TEXT("Trace Files (*.utrace)|*.utrace|All Files (*.*)|*.*"), EFileDialogFlags::None, SaveFilenames )
5969 Если (!bDialogResult || SaveFilenames.Num() == 0)
5971   Завершает вызов без значения
5974 Объявляет — const FString& OutputTraceFile = SaveFilenames[0];
5979 Объявляет — TUniquePtr<UE::Trace::FFileOutDataStream> OutputDataStream = MakeUnique<UE::Trace::FFileOutDataStream>();
5980 Если (!OutputDataStream->Open(*OutputTraceFile))
5982   Вызывает UE_LOGF(LogTimingProfiler, Error, "[TraceTrimmer] Cannot write the output trace file ('%ls')!", *OutputTraceFile)
5983   Завершает вызов без значения
5989 Объявляет — int32 Result = TraceServices::Trim(TrimParams, *InputDataStream, *OutputDataStream);
5990 Если (Result == 0)
5992   Вызывает UE_LOGF(LogTimingProfiler, Log, "[TraceTrimmer] Success!")
5994 Иначе
5996   Вызывает UE_LOGF(LogTimingProfiler, Error, "[TraceTrimmer] Failed!")
```

<a id="sym-982012"></a>

## UE::Insights::TimingProfiler::STimingView::HandleTrackVisibilityChanged

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.cpp, строка 6002 · function

```
void UE::Insights::TimingProfiler::STimingView::HandleTrackVisibilityChanged()
```

AST · строки 6002–6028

```
6004 Если (HoveredTrack.IsValid())
6006   Вызывает HoveredTrack.Reset()
6007   Вызывает OnHoveredTrackChangedDelegate.Broadcast(HoveredTrack)
6009 Если (HoveredEvent.IsValid())
6011   Вызывает HoveredEvent.Reset()
6012   Вызывает OnHoveredEventChangedDelegate.Broadcast(HoveredEvent)
6014 Если (SelectedTrack.IsValid())
6016   Вызывает SelectedTrack.Reset()
6017   Вызывает OnSelectedTrackChangedDelegate.Broadcast(SelectedTrack)
6019 Если (SelectedEvent.IsValid())
6021   Вызывает SelectedEvent.Reset()
6022   Вызывает OnSelectedEventChangedDelegate.Broadcast(SelectedEvent)
6024 Вызывает Tooltip.SetDesiredOpacity(0.0f)
6026 Вызывает OnTrackVisibilityChangedDelegate.Broadcast()
6027 Вызывает FTimingProfilerManager::Get()->OnThreadFilterChanged()
```

<a id="sym-982013"></a>

## UE::Insights::TimingProfiler::STimingView::PreventThrottling

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.cpp, строка 6032 · function

```
void UE::Insights::TimingProfiler::STimingView::PreventThrottling()
```

Выполняет присваивание bPreventThrottling из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 6032–6035

```
6034 Записывает в bPreventThrottling значение true
```

<a id="sym-982014"></a>

## UE::Insights::TimingProfiler::STimingView::FindTrack

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.cpp, строка 6039 · function

```
TSharedPtr<FBaseTimingTrack> UE::Insights::TimingProfiler::STimingView::FindTrack(uint64 InTrackId)
```

AST · строки 6039–6043

```
6041 Объявляет — TSharedPtr<FBaseTimingTrack>* TrackPtrPtr = AllTracks.Find(InTrackId);
6042 Возвращает TrackPtrPtr ? *TrackPtrPtr : nullptr
```

<a id="sym-982015"></a>

## UE::Insights::TimingProfiler::STimingView::EnumerateTracks

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.cpp, строка 6047 · function

```
void UE::Insights::TimingProfiler::STimingView::EnumerateTracks(TFunctionRef<void (TSharedPtr<FBaseTimingTrack> Track)> Callback)
```

AST · строки 6047–6053

```
6049 Перебор — for (auto& Entry : AllTracks)
6051   Вызывает Callback(Entry.Value)
```

<a id="sym-982016"></a>

## UE::Insights::TimingProfiler::STimingView::GetExtenders

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.cpp, строка 6057 · function

```
TArray<Timing::ITimingViewExtender * > UE::Insights::TimingProfiler::STimingView::GetExtenders() const
```

AST · строки 6057–6060

```
6059 Возвращает IModularFeatures::Get().GetModularFeatureImplementations<Timing::ITimingViewExtender>(Timing::TimingViewExtenderFeatureName)
```

<a id="sym-982017"></a>

## UE::Insights::TimingProfiler::STimingView::GetOldExtenders

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.cpp, строка 6066 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS TArray<::Insights::ITimingViewExtender * > UE::Insights::TimingProfiler::STimingView::GetOldExtenders() const
```

AST · строки 6066–6069

```
6068 Возвращает IModularFeatures::Get().GetModularFeatureImplementations<::Insights::ITimingViewExtender>(::Insights::TimingViewExtenderFeatureName)
```

<a id="sym-982018"></a>

## UE::Insights::TimingProfiler::STimingView::ClearRelations

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.cpp, строка 6075 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS void UE::Insights::TimingProfiler::STimingView::ClearRelations()
```

Передаёт управление CurrentRelations.Empty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 6075–6078

```
6077 Вызывает CurrentRelations.Empty()
```

<a id="sym-982019"></a>

## UE::Insights::TimingProfiler::STimingView::FindFirstEvent

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.cpp, строка 6082 · function

```
void UE::Insights::TimingProfiler::STimingView::FindFirstEvent(bool bUseCustomFilter)
```

AST · строки 6082–6092

```
6084 Вызывает INSIGHTS_SCOPED_LOG(FindFirstEvent)
6086 Если (SelectedEvent.IsValid())
6088   Вызывает SelectedEvent.Reset()
6089   Вызывает OnSelectedEventChangedDelegate.Broadcast(SelectedEvent)
6091 Вызывает FindNextEvent(bUseCustomFilter)
```

<a id="sym-982020"></a>

## UE::Insights::TimingProfiler::STimingView::FindPrevEvent

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.cpp, строка 6096 · function

```
void UE::Insights::TimingProfiler::STimingView::FindPrevEvent(bool bUseCustomFilter)
```

AST · строки 6096–6137

```
6098 Вызывает INSIGHTS_SCOPED_LOG(FindPrevEvent)
6100 Объявляет — TSharedPtr<const ITimingEvent> BestMatchEvent;
6101 Объявляет — double StartTime = SelectedEvent.IsValid() ? SelectedEvent->GetStartTime() : std::numeric_limits<double>::max();
6103 Объявляет — TSharedPtr<FFilterConfigurator> Filter = bUseCustomFilter ? CustomFilterConfigurator : QuickFindVm->GetFilterConfigurator();
6105 Объявляет — auto EventFilter = [StartTime](double EventStartTime, double EventEndTime, uint32 EventDepth) { return EventStartTime < StartTime; };
6110 Объявляет — FTimingEventSearchParameters Params(std::numeric_limits<double>::lowest(), StartTime, ETimingEventSearchFlags::StopAtFirstMatch, EventFilter);
6111 Записывает в Params.FilterExecutor значение Filter
6112 Записывает в Params.SearchDirection значение FTimingEventSearchParameters::ESearchDirection::Backward
6114 Объявляет — TSharedPtr<const FBaseTimingTrack> PriorityTrack = SelectedEvent.IsValid() ? SelectedEvent->GetTrack().ToSharedPtr() : nullptr;
6115 Если (!PriorityTrack.IsValid() && Filter.IsValid())
6117   Записывает в PriorityTrack значение FindPriorityTrack(*Filter->GetRootNode())
6120 Вызывает EnumerateFilteredTracks(Filter, PriorityTrack, [&Params, &BestMatchEvent] (TSharedPtr<const FBaseTimingTrack> Track) { Params.StartTime = BestMatchEvent.IsValid() ? BestMatchEvent->GetStartTime() : std::numeric_limits<double>::lowest(); TSharedPtr<const ITimingEvent> FoundEvent = Track->SearchEvent(Params); if (FoundEvent.IsValid()) { if (!BestMatchEvent.IsValid() || BestMatchEvent->GetStartTime() < FoundEvent->GetStartTime()) { BestMatchEvent = FoundEvent; } } })
6136 Вызывает PostFindEvent(BestMatchEvent)
```

<a id="sym-982021"></a>

## UE::Insights::TimingProfiler::STimingView::FindPrevEvent::__anon2d3a19102702

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.cpp, строка 6106 · function

```
UE::Insights::TimingProfiler::STimingView::FindPrevEvent::__anon2d3a19102702(double EventStartTime, double EventEndTime, uint32 EventDepth)
```

Лямбда AST · строки 6106–6108

```
6105 Захват лямбды — [StartTime]
6107 Возвращает EventStartTime < StartTime
```

<a id="sym-982022"></a>

## UE::Insights::TimingProfiler::STimingView::FindPrevEvent::__anon2d3a19102802

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.cpp, строка 6123 · function

```
UE::Insights::TimingProfiler::STimingView::FindPrevEvent::__anon2d3a19102802(TSharedPtr<const FBaseTimingTrack> Track)
```

Лямбда AST · строки 6123–6134

```
6121 Захват лямбды — [&Params, &BestMatchEvent]
6124 Записывает в Params.StartTime значение BestMatchEvent.IsValid() ? BestMatchEvent->GetStartTime() : std::numeric_limits<double>::lowest()
6126 Объявляет — TSharedPtr<const ITimingEvent> FoundEvent = Track->SearchEvent(Params);
6127 Если (FoundEvent.IsValid())
6129   Если (!BestMatchEvent.IsValid() || BestMatchEvent->GetStartTime() < FoundEvent->GetStartTime())
6131     Записывает в BestMatchEvent значение FoundEvent
```

<a id="sym-982023"></a>

## UE::Insights::TimingProfiler::STimingView::FindNextEvent

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.cpp, строка 6141 · function

```
void UE::Insights::TimingProfiler::STimingView::FindNextEvent(bool bUseCustomFilter)
```

AST · строки 6141–6182

```
6143 Вызывает INSIGHTS_SCOPED_LOG(FindNextEvent)
6145 Объявляет — TSharedPtr<const ITimingEvent> BestMatchEvent;
6146 Объявляет — double StartTime = SelectedEvent.IsValid() ? SelectedEvent->GetStartTime() : std::numeric_limits<double>::lowest();
6148 Объявляет — TSharedPtr<FFilterConfigurator> Filter = bUseCustomFilter ? CustomFilterConfigurator : QuickFindVm->GetFilterConfigurator();
6150 Объявляет — auto EventFilter = [StartTime](double EventStartTime, double EventEndTime, uint32 EventDepth) { return EventStartTime > StartTime; };
6155 Объявляет — FTimingEventSearchParameters Params(StartTime, std::numeric_limits<double>::max(), ETimingEventSearchFlags::StopAtFirstMatch, EventFilter);
6156 Записывает в Params.FilterExecutor значение Filter
6158 Объявляет — TSharedPtr<const FBaseTimingTrack> PriorityTrack = SelectedEvent.IsValid() ? SelectedEvent->GetTrack().ToSharedPtr() : nullptr;
6159 Если (!PriorityTrack.IsValid() && Filter.IsValid())
6161   Записывает в PriorityTrack значение FindPriorityTrack(*Filter->GetRootNode())
6164 Вызывает EnumerateFilteredTracks(Filter, PriorityTrack, [&Params, &BestMatchEvent] (TSharedPtr<const FBaseTimingTrack> Track) { Params.EndTime = BestMatchEvent.IsValid() ? BestMatchEvent->GetStartTime() : std::numeric_limits<double>::max(); TSharedPtr<const ITimingEvent> FoundEvent = Track->SearchEvent(Params); if (FoundEvent.IsValid()) { if (BestMatchEvent.IsValid()) { ensure(FoundEvent->GetStartTime() < BestMatchEvent->GetStartTime()); } BestMatchEvent = FoundEvent; } })
6181 Вызывает PostFindEvent(BestMatchEvent)
```

<a id="sym-982024"></a>

## UE::Insights::TimingProfiler::STimingView::FindNextEvent::__anon2d3a19102902

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.cpp, строка 6151 · function

```
UE::Insights::TimingProfiler::STimingView::FindNextEvent::__anon2d3a19102902(double EventStartTime, double EventEndTime, uint32 EventDepth)
```

Лямбда AST · строки 6151–6153

```
6150 Захват лямбды — [StartTime]
6152 Возвращает EventStartTime > StartTime
```

<a id="sym-982025"></a>

## UE::Insights::TimingProfiler::STimingView::FindNextEvent::__anon2d3a19102a02

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.cpp, строка 6167 · function

```
UE::Insights::TimingProfiler::STimingView::FindNextEvent::__anon2d3a19102a02(TSharedPtr<const FBaseTimingTrack> Track)
```

Лямбда AST · строки 6167–6179

```
6165 Захват лямбды — [&Params, &BestMatchEvent]
6168 Записывает в Params.EndTime значение BestMatchEvent.IsValid() ? BestMatchEvent->GetStartTime() : std::numeric_limits<double>::max()
6170 Объявляет — TSharedPtr<const ITimingEvent> FoundEvent = Track->SearchEvent(Params);
6171 Если (FoundEvent.IsValid())
6173   Если (BestMatchEvent.IsValid())
6175     Вызывает ensure(FoundEvent->GetStartTime() < BestMatchEvent->GetStartTime())
6177   Записывает в BestMatchEvent значение FoundEvent
```

<a id="sym-982026"></a>

## UE::Insights::TimingProfiler::STimingView::FindLastEvent

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.cpp, строка 6186 · function

```
void UE::Insights::TimingProfiler::STimingView::FindLastEvent(bool bUseCustomFilter)
```

AST · строки 6186–6196

```
6188 Вызывает INSIGHTS_SCOPED_LOG(FindLastEvent)
6190 Если (SelectedEvent.IsValid())
6192   Вызывает SelectedEvent.Reset()
6193   Вызывает OnSelectedEventChangedDelegate.Broadcast(SelectedEvent)
6195 Вызывает FindPrevEvent(bUseCustomFilter)
```

<a id="sym-982027"></a>

## UE::Insights::TimingProfiler::STimingView::FindMaxEvent

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.cpp, строка 6200 · function

```
void UE::Insights::TimingProfiler::STimingView::FindMaxEvent()
```

AST · строки 6200–6254

```
6202 Вызывает INSIGHTS_SCOPED_LOG(FindMaxEvent)
6204 Если (SelectedEvent.IsValid())
6206   Вызывает SelectedEvent.Reset()
6207   Вызывает OnSelectedEventChangedDelegate.Broadcast(SelectedEvent)
6210 Объявляет — const double MaxValidTime = Viewport.GetMaxValidTime();
6211 Объявляет — TSharedPtr<const ITimingEvent> BestMatchEvent;
6212 Объявляет — double CurrentDuration = -1.0;
6214 Объявляет — TSharedPtr<FFilterConfigurator> Filter = QuickFindVm->GetFilterConfigurator();
6216 Объявляет — auto EventFilter = [&CurrentDuration, MaxValidTime](double EventStartTime, double EventEndTime, uint32 EventDepth) { const double Duration = EventEndTime == std::numeric_limits<double>::infinity() ? MaxValidTime - EventStartTime : EventEndTime - EventStartTime; return Duration > CurrentDuration; };
6223 Объявляет — auto EventMatched = [&CurrentDuration, MaxValidTime](double EventStartTime, double EventEndTime, uint32 EventDepth) { const double Duration = EventEndTime == std::numeric_limits<double>::infinity() ? MaxValidTime - EventStartTime : EventEndTime - EventStartTime; CurrentDuration = Duration; };
6230 Объявляет — FTimingEventSearchParameters Params(0.0, std::numeric_limits<double>::max(), ETimingEventSearchFlags::SearchAll, EventFilter, EventMatched);
6231 Записывает в Params.FilterExecutor значение Filter
6233 Объявляет — TSharedPtr<const FBaseTimingTrack> PriorityTrack = SelectedEvent.IsValid() ? SelectedEvent->GetTrack().ToSharedPtr() : nullptr;
6234 Если (!PriorityTrack.IsValid() && Filter.IsValid())
6236   Записывает в PriorityTrack значение FindPriorityTrack(*Filter->GetRootNode())
6239 Вызывает EnumerateFilteredTracks(Filter, PriorityTrack, [&Params, &BestMatchEvent] (TSharedPtr<const FBaseTimingTrack> Track) { TSharedPtr<const ITimingEvent> FoundEvent = Track->SearchEvent(Params); if (FoundEvent.IsValid()) { if (!BestMatchEvent.IsValid() || BestMatchEvent->GetDuration() < FoundEvent->GetDuration()) { BestMatchEvent = FoundEvent; } } })
6253 Вызывает PostFindEvent(BestMatchEvent)
```

<a id="sym-982028"></a>

## UE::Insights::TimingProfiler::STimingView::FindMaxEvent::__anon2d3a19102b02

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.cpp, строка 6217 · function

```
UE::Insights::TimingProfiler::STimingView::FindMaxEvent::__anon2d3a19102b02(double EventStartTime, double EventEndTime, uint32 EventDepth)
```

Лямбда AST · строки 6217–6221

```
6216 Захват лямбды — [&CurrentDuration, MaxValidTime]
6218 Объявляет — const double Duration = EventEndTime == std::numeric_limits<double>::infinity() ? MaxValidTime - EventStartTime : EventEndTime - EventStartTime;
6220 Возвращает Duration > CurrentDuration
```

<a id="sym-982029"></a>

## UE::Insights::TimingProfiler::STimingView::FindMaxEvent::__anon2d3a19102c02

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.cpp, строка 6224 · function

```
UE::Insights::TimingProfiler::STimingView::FindMaxEvent::__anon2d3a19102c02(double EventStartTime, double EventEndTime, uint32 EventDepth)
```

Лямбда AST · строки 6224–6228

```
6223 Захват лямбды — [&CurrentDuration, MaxValidTime]
6225 Объявляет — const double Duration = EventEndTime == std::numeric_limits<double>::infinity() ? MaxValidTime - EventStartTime : EventEndTime - EventStartTime;
6227 Записывает в CurrentDuration значение Duration
```

<a id="sym-982030"></a>

## UE::Insights::TimingProfiler::STimingView::FindMaxEvent::__anon2d3a19102d02

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.cpp, строка 6242 · function

```
UE::Insights::TimingProfiler::STimingView::FindMaxEvent::__anon2d3a19102d02(TSharedPtr<const FBaseTimingTrack> Track)
```

Лямбда AST · строки 6242–6251

```
6240 Захват лямбды — [&Params, &BestMatchEvent]
6243 Объявляет — TSharedPtr<const ITimingEvent> FoundEvent = Track->SearchEvent(Params);
6244 Если (FoundEvent.IsValid())
6246   Если (!BestMatchEvent.IsValid() || BestMatchEvent->GetDuration() < FoundEvent->GetDuration())
6248     Записывает в BestMatchEvent значение FoundEvent
```

<a id="sym-982031"></a>

## UE::Insights::TimingProfiler::STimingView::FindMinEvent

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.cpp, строка 6258 · function

```
void UE::Insights::TimingProfiler::STimingView::FindMinEvent()
```

AST · строки 6258–6312

```
6260 Вызывает INSIGHTS_SCOPED_LOG(FindMinEvent)
6262 Если (SelectedEvent.IsValid())
6264   Вызывает SelectedEvent.Reset()
6265   Вызывает OnSelectedEventChangedDelegate.Broadcast(SelectedEvent)
6268 Объявляет — const double MaxValidTime = Viewport.GetMaxValidTime();
6269 Объявляет — TSharedPtr<const ITimingEvent> BestMatchEvent;
6270 Объявляет — double CurrentDuration = std::numeric_limits<double>::max();
6272 Объявляет — TSharedPtr<FFilterConfigurator> Filter = QuickFindVm->GetFilterConfigurator();
6274 Объявляет — auto EventFilter = [&CurrentDuration, MaxValidTime](double EventStartTime, double EventEndTime, uint32 EventDepth) { const double Duration = EventEndTime == std::numeric_limits<double>::infinity() ? MaxValidTime - EventStartTime : EventEndTime - EventStartTime; return Duration < CurrentDuration; };
6281 Объявляет — auto EventMatched = [&CurrentDuration, MaxValidTime](double EventStartTime, double EventEndTime, uint32 EventDepth) { const double Duration = EventEndTime == std::numeric_limits<double>::infinity() ? MaxValidTime - EventStartTime : EventEndTime - EventStartTime; CurrentDuration = Duration; };
6288 Объявляет — FTimingEventSearchParameters Params(0.0, std::numeric_limits<double>::max(), ETimingEventSearchFlags::SearchAll, EventFilter, EventMatched);
6289 Записывает в Params.FilterExecutor значение Filter
6291 Объявляет — TSharedPtr<const FBaseTimingTrack> PriorityTrack = SelectedEvent.IsValid() ? SelectedEvent->GetTrack().ToSharedPtr() : nullptr;
6292 Если (!PriorityTrack.IsValid() && Filter.IsValid())
6294   Записывает в PriorityTrack значение FindPriorityTrack(*Filter->GetRootNode())
6297 Вызывает EnumerateFilteredTracks(Filter, PriorityTrack, [&Params, &BestMatchEvent] (TSharedPtr<const FBaseTimingTrack> Track) { TSharedPtr<const ITimingEvent> FoundEvent = Track->SearchEvent(Params); if (FoundEvent.IsValid()) { if (!BestMatchEvent.IsValid() || BestMatchEvent->GetDuration() > FoundEvent->GetDuration()) { BestMatchEvent = FoundEvent; } } })
6311 Вызывает PostFindEvent(BestMatchEvent)
```

<a id="sym-982032"></a>

## UE::Insights::TimingProfiler::STimingView::FindMinEvent::__anon2d3a19102e02

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.cpp, строка 6275 · function

```
UE::Insights::TimingProfiler::STimingView::FindMinEvent::__anon2d3a19102e02(double EventStartTime, double EventEndTime, uint32 EventDepth)
```

Лямбда AST · строки 6275–6279

```
6274 Захват лямбды — [&CurrentDuration, MaxValidTime]
6276 Объявляет — const double Duration = EventEndTime == std::numeric_limits<double>::infinity() ? MaxValidTime - EventStartTime : EventEndTime - EventStartTime;
6278 Возвращает Duration < CurrentDuration
```

<a id="sym-982033"></a>

## UE::Insights::TimingProfiler::STimingView::FindMinEvent::__anon2d3a19102f02

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.cpp, строка 6282 · function

```
UE::Insights::TimingProfiler::STimingView::FindMinEvent::__anon2d3a19102f02(double EventStartTime, double EventEndTime, uint32 EventDepth)
```

Лямбда AST · строки 6282–6286

```
6281 Захват лямбды — [&CurrentDuration, MaxValidTime]
6283 Объявляет — const double Duration = EventEndTime == std::numeric_limits<double>::infinity() ? MaxValidTime - EventStartTime : EventEndTime - EventStartTime;
6285 Записывает в CurrentDuration значение Duration
```

<a id="sym-982034"></a>

## UE::Insights::TimingProfiler::STimingView::FindMinEvent::__anon2d3a19103002

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.cpp, строка 6300 · function

```
UE::Insights::TimingProfiler::STimingView::FindMinEvent::__anon2d3a19103002(TSharedPtr<const FBaseTimingTrack> Track)
```

Лямбда AST · строки 6300–6309

```
6298 Захват лямбды — [&Params, &BestMatchEvent]
6301 Объявляет — TSharedPtr<const ITimingEvent> FoundEvent = Track->SearchEvent(Params);
6302 Если (FoundEvent.IsValid())
6304   Если (!BestMatchEvent.IsValid() || BestMatchEvent->GetDuration() > FoundEvent->GetDuration())
6306     Записывает в BestMatchEvent значение FoundEvent
```

<a id="sym-982035"></a>

## UE::Insights::TimingProfiler::STimingView::PostFindEvent

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.cpp, строка 6316 · function

```
void UE::Insights::TimingProfiler::STimingView::PostFindEvent(TSharedPtr<const ITimingEvent> BestMatchEvent)
```

AST · строки 6316–6342

```
6318 Если (BestMatchEvent)
6320   Записывает в SelectedEvent значение BestMatchEvent
6321   Объявляет — bool bZoomOnFoundEvent = true;
6322   Если (bZoomOnFoundEvent)
6324     Объявляет — const double Duration = Viewport.RestrictDuration(SelectedEvent->GetStartTime(), SelectedEvent->GetEndTime());
6325     Если (Duration > 0.0)
6327       Вызывает ZoomOnTimeInterval(SelectedEvent->GetStartTime() - Duration * 0.1, Duration * 1.2)
6330   Вызывает BringIntoView(SelectedEvent->GetStartTime(), SelectedEvent->GetEndTime())
6331   Объявляет — TSharedPtr<FBaseTimingTrack> Track = ConstCastSharedPtr<FBaseTimingTrack>(SelectedEvent->GetTrack().ToSharedPtr());
6332   Вызывает BringScrollableTrackIntoViewDelayed(Track, int32(SelectedEvent->GetDepth()))
6333   Вызывает SelectTimingTrack(Track, true)
6334   Вызывает OnSelectedTimingEventChanged()
6336 Иначе
6338   Объявляет — FMessageLog ReportMessageLog(FTimingProfilerManager::Get()->GetLogListingName());
6339   Вызывает ReportMessageLog.Error(LOCTEXT("NoEventFound", "No event found!"))
6340   Вызывает ReportMessageLog.Notify()
```

<a id="sym-982036"></a>

## UE::Insights::TimingProfiler::STimingView::FindPriorityTrack

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.cpp, строка 6346 · function

```
TSharedPtr<const FBaseTimingTrack> UE::Insights::TimingProfiler::STimingView::FindPriorityTrack(FFilterConfiguratorNode & Node)
```

AST · строки 6346–6377

```
6348 Перебор — for (FBaseTreeNodePtr Child : Node.GetChildren())
6350   Вызывает check(Child.IsValid() && Child->Is<FFilterConfiguratorNode>())
6351   Объявляет — FFilterConfiguratorNode& ChildNode = Child->As<FFilterConfiguratorNode>();
6352   Объявляет — TSharedPtr<FFilter> Filter = ChildNode.GetSelectedFilter();
6353   Если (Filter.IsValid())
6355     Если (Filter->GetKey() == static_cast<int32>(EFilterField::RegionName) || Filter->GetKey() == static_cast<int32>(EFilterField::RegionCategory))
6358       Перебор — for (auto& Entry : AllTracks)
6360         Если (Entry.Value->IsVisible() && Entry.Value->Is<FTimingRegionsTrack>())
6363           Возвращает Entry.Value
6366       Возвращает nullptr
6370   Объявляет — TSharedPtr<const FBaseTimingTrack> Result = FindPriorityTrack(ChildNode);
6371   Если (Result.IsValid())
6373     Возвращает Result
6376 Возвращает nullptr
```

<a id="sym-982037"></a>

## UE::Insights::TimingProfiler::STimingView::FilterAllTracks

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.cpp, строка 6381 · function

```
void UE::Insights::TimingProfiler::STimingView::FilterAllTracks()
```

AST · строки 6381–6391

```
6383 Вызывает LLM_SCOPE_BYTAG(Insights)
6385 Записывает в FilterConfigurator значение MakeShared<UE::Insights::FFilterConfigurator>(*QuickFindVm->GetFilterConfigurator())
6387 Перебор — for (auto& Entry : AllTracks)
6389   Вызывает Entry.Value->SetFilterConfigurator(FilterConfigurator)
```

<a id="sym-982038"></a>

## UE::Insights::TimingProfiler::STimingView::ClearFilters

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.cpp, строка 6395 · function

```
void UE::Insights::TimingProfiler::STimingView::ClearFilters()
```

AST · строки 6395–6405

```
6397 Вызывает LLM_SCOPE_BYTAG(Insights)
6399 Вызывает FilterConfigurator.Reset()
6401 Перебор — for (auto& Entry : AllTracks)
6403   Вызывает Entry.Value->SetFilterConfigurator(nullptr)
```

<a id="sym-982039"></a>

## UE::Insights::TimingProfiler::STimingView::PopulateTrackSuggestionList

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.cpp, строка 6409 · function

```
void UE::Insights::TimingProfiler::STimingView::PopulateTrackSuggestionList(const FString & Text,TArray<FString> & OutSuggestions)
```

AST · строки 6409–6418

```
6411 Перебор — for (auto& Entry : AllTracks)
6413   Если (Text.IsEmpty() || Entry.Value->GetName().Contains(Text))
6415     Вызывает OutSuggestions.Add(Entry.Value->GetName())
```

<a id="sym-982040"></a>

## UE::Insights::TimingProfiler::STimingView::PopulateTimerNameSuggestionList

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.cpp, строка 6422 · function

```
void UE::Insights::TimingProfiler::STimingView::PopulateTimerNameSuggestionList(const FString & Text,TArray<FString> & OutSuggestions)
```

AST · строки 6422–6456

```
6424 Объявляет — TSharedPtr<const TraceServices::IAnalysisSession> Session = FInsightsManager::Get()->GetSession();
6425 Если (!Session.IsValid())
6427   Завершает вызов без значения
6430 Объявляет — const TraceServices::ITimingProfilerProvider* TimingProfilerProvider = TraceServices::ReadTimingProfilerProvider(*Session.Get());
6431 Если (TimingProfilerProvider)
6433   Объявляет — TraceServices::FAnalysisSessionReadScope SessionReadScope(*Session.Get());
6435   Объявляет — const TraceServices::ITimingProfilerTimerReader& TimerReader = TimingProfilerProvider->GetTimerReader();
6437   Объявляет — uint32 TimerCount = TimerReader.GetTimerCount();
6438   Цикл — for (uint32 TimerIndex = 0; TimerIndex < TimerCount; ++TimerIndex)
6440     Объявляет — const TraceServices::FTimingProfilerTimer* Timer = TimerReader.GetTimer(TimerIndex);
6441     Если (Timer && Timer->Name)
6443       Если (Text.IsEmpty())
6445         Вызывает OutSuggestions.Add(Timer->Name)
6446         Переходит к следующей итерации — continue;
6448       Объявляет — const TCHAR* FoundString = FCString::Stristr(Timer->Name, *Text);
6449       Если (FoundString)
6451         Вызывает OutSuggestions.Add(Timer->Name)
```

<a id="sym-982041"></a>

## UE::Insights::TimingProfiler::STimingView::PopulateRegionNameSuggestionList

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.cpp, строка 6460 · function

```
void UE::Insights::TimingProfiler::STimingView::PopulateRegionNameSuggestionList(const FString & Text,TArray<FString> & OutSuggestions)
```

AST · строки 6460–6479

```
6462 Объявляет — TSharedPtr<const TraceServices::IAnalysisSession> Session = FInsightsManager::Get()->GetSession();
6463 Если (Session.IsValid())
6465   Объявляет — const TraceServices::IRegionProvider& RegionProvider = TraceServices::ReadRegionProvider(*Session);
6466   Объявляет — TraceServices::FProviderReadScopeLock RegionProviderScopedLock(RegionProvider);
6468   Вызывает RegionProvider.EnumerateTimers( [&Text, &OutSuggestions] (const TraceServices::FRegionTimer& Timer) -> bool { if (Timer.Name && (FCString::Stristr(Timer.Name, *Text) || Text.IsEmpty())) { OutSuggestions.Add(Timer.Name); } return true; })
```

<a id="sym-982042"></a>

## UE::Insights::TimingProfiler::STimingView::PopulateRegionNameSuggestionList::__anon2d3a19103102

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.cpp, строка 6471 · function

```
bool UE::Insights::TimingProfiler::STimingView::PopulateRegionNameSuggestionList::__anon2d3a19103102(const TraceServices::FRegionTimer& Timer)
```

Лямбда AST · строки 6471–6477

```
6469 Захват лямбды — [&Text, &OutSuggestions]
6472 Если (Timer.Name && (FCString::Stristr(Timer.Name, *Text) || Text.IsEmpty()))
6474   Вызывает OutSuggestions.Add(Timer.Name)
6476 Возвращает true
```

<a id="sym-982043"></a>

## UE::Insights::TimingProfiler::STimingView::PopulateRegionCategorySuggestionList

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.cpp, строка 6483 · function

```
void UE::Insights::TimingProfiler::STimingView::PopulateRegionCategorySuggestionList(const FString & Text,TArray<FString> & OutSuggestions)
```

AST · строки 6483–6502

```
6485 Объявляет — TSharedPtr<const TraceServices::IAnalysisSession> Session = FInsightsManager::Get()->GetSession();
6486 Если (Session.IsValid())
6488   Объявляет — const TraceServices::IRegionProvider& RegionProvider = TraceServices::ReadRegionProvider(*Session);
6489   Объявляет — TraceServices::FProviderReadScopeLock RegionProviderScopedLock(RegionProvider);
6491   Вызывает RegionProvider.EnumerateCategories( [&Text, &OutSuggestions] (const TraceServices::FRegionCategory& Category) -> bool { if (Category.Name && (FCString::Stristr(Category.Name, *Text) || Text.IsEmpty())) { OutSuggestions.Add(Category.Name); } return true; })
```

<a id="sym-982044"></a>

## UE::Insights::TimingProfiler::STimingView::PopulateRegionCategorySuggestionList::__anon2d3a19103202

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.cpp, строка 6494 · function

```
bool UE::Insights::TimingProfiler::STimingView::PopulateRegionCategorySuggestionList::__anon2d3a19103202(const TraceServices::FRegionCategory& Category)
```

Лямбда AST · строки 6494–6500

```
6492 Захват лямбды — [&Text, &OutSuggestions]
6495 Если (Category.Name && (FCString::Stristr(Category.Name, *Text) || Text.IsEmpty()))
6497   Вызывает OutSuggestions.Add(Category.Name)
6499 Возвращает true
```

<a id="sym-982045"></a>

## UE::Insights::TimingProfiler::FBaseTimingTrackFilterContext::FBaseTimingTrackFilterContext

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.cpp, строка 6512 · prototype

```
UE::Insights::TimingProfiler::FBaseTimingTrackFilterContext::FBaseTimingTrackFilterContext()
```

Явное объявление · строки 6512–6512

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-982046"></a>

## UE::Insights::TimingProfiler::FBaseTimingTrackFilterContext::~FBaseTimingTrackFilterContext

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.cpp, строка 6513 · prototype

```
UE::Insights::TimingProfiler::FBaseTimingTrackFilterContext::~FBaseTimingTrackFilterContext()
```

Явное объявление · строки 6513–6513

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-982047"></a>

## UE::Insights::TimingProfiler::FBaseTimingTrackFilterContext::GetDefaultReturnValue

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.cpp, строка 6515 · function

```
bool UE::Insights::TimingProfiler::FBaseTimingTrackFilterContext::GetDefaultReturnValue() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 6515–6518

```
6517 Возвращает true
```

<a id="sym-982048"></a>

## UE::Insights::TimingProfiler::FBaseTimingTrackFilterContext::HasData

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.cpp, строка 6520 · function

```
bool UE::Insights::TimingProfiler::FBaseTimingTrackFilterContext::HasData(int32 Key) const
```

Результат определяет оператор == для левого операнда Key и правого операнда TrackNameKey.

AST · строки 6520–6523

```
6522 Возвращает Key == TrackNameKey
```

<a id="sym-982049"></a>

## UE::Insights::TimingProfiler::FBaseTimingTrackFilterContext::GetDataType

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.cpp, строка 6525 · function

```
EFilterDataType UE::Insights::TimingProfiler::FBaseTimingTrackFilterContext::GetDataType(int32 Key) const
```

AST · строки 6525–6528

```
6527 Возвращает Key == TrackNameKey ? EFilterDataType::String : EFilterDataType::Void
```

<a id="sym-982050"></a>

## UE::Insights::TimingProfiler::FBaseTimingTrackFilterContext::GetDataAsStringView

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.cpp, строка 6530 · function

```
FStringView UE::Insights::TimingProfiler::FBaseTimingTrackFilterContext::GetDataAsStringView(int32 Key) const
```

AST · строки 6530–6533

```
6532 Возвращает Track && Key == TrackNameKey ? Track->GetName() : FStringView()
```

<a id="sym-982051"></a>

## UE::Insights::TimingProfiler::FBaseTimingTrackFilterContext::GetDataAsCString

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.cpp, строка 6534 · function

```
const TCHAR * UE::Insights::TimingProfiler::FBaseTimingTrackFilterContext::GetDataAsCString(int32 Key) const
```

AST · строки 6534–6537

```
6536 Возвращает Track && Key == TrackNameKey ? *Track->GetName() : nullptr
```

<a id="sym-982052"></a>

## UE::Insights::TimingProfiler::FBaseTimingTrackFilterContext::GetDataAsString

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.cpp, строка 6538 · function

```
const FString & UE::Insights::TimingProfiler::FBaseTimingTrackFilterContext::GetDataAsString(int32 Key) const
```

Границы Ctags · строки 6538–6541

```
6540 Возвращает Track && Key == TrackNameKey ? Track->GetName() : EmptyString
```

<a id="sym-982053"></a>

## UE::Insights::TimingProfiler::FBaseTimingTrackFilterContext::SetTrack

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.cpp, строка 6543 · function

```
void UE::Insights::TimingProfiler::FBaseTimingTrackFilterContext::SetTrack(const FBaseTimingTrack * InTrack)
```

Выполняет присваивание Track из InTrack. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 6543–6546

```
6545 Записывает в Track значение InTrack
```

<a id="sym-982054"></a>

## UE::Insights::TimingProfiler::STimingView::EnumerateFilteredTracks

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.cpp, строка 6554 · function

```
void UE::Insights::TimingProfiler::STimingView::EnumerateFilteredTracks(TSharedPtr<UE::Insights::FFilterConfigurator> InFilterConfigurator,TSharedPtr<const FBaseTimingTrack> PriorityTrack,EnumerateFilteredTracksCallback Callback)
```

AST · строки 6554–6586

```
6556 Объявляет — FBaseTimingTrackFilterContext FilterContext;
6561 Объявляет — uint64 SkipId = std::numeric_limits<uint64>::max();
6562 Если (PriorityTrack.IsValid())
6564   Записывает в SkipId значение PriorityTrack->GetId()
6565   Если (PriorityTrack->IsVisible())
6567     Вызывает FilterContext.SetTrack(PriorityTrack.Get())
6568     Если (InFilterConfigurator->ApplyFilters(FilterContext))
6570       Вызывает Callback(PriorityTrack)
6575 Перебор — for (auto& Entry : AllTracks)
6577   Если (Entry.Value->GetId() != SkipId && Entry.Value->IsVisible())
6579     Вызывает FilterContext.SetTrack(Entry.Value.Get())
6580     Если (InFilterConfigurator->ApplyFilters(FilterContext))
6582       Вызывает Callback(Entry.Value)
```

<a id="sym-982055"></a>

## UE::Insights::TimingProfiler::STimingView::GetFrameTypeToSnapTo

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.cpp, строка 6590 · function

```
ETraceFrameType UE::Insights::TimingProfiler::STimingView::GetFrameTypeToSnapTo()
```

AST · строки 6590–6606

```
6592 Объявляет — TSharedPtr<STimersView> TimersView = GetTimersView();
6593 Если (TimersView.IsValid())
6595   Объявляет — ETimerAggregationMode AggregationMode = TimersView->GetAggregationMode();
6596   Выбор ветви — switch (AggregationMode)
6598     Ветка ETimerAggregationMode::GameFrame
6599       Возвращает ETraceFrameType::TraceFrameType_Game
6600     Ветка ETimerAggregationMode::RenderingFrame
6601       Возвращает ETraceFrameType::TraceFrameType_Rendering
6605 Возвращает ETraceFrameType::TraceFrameType_Count
```

<a id="sym-982056"></a>

## UE::Insights::TimingProfiler::STimingView::FindEventInstance_CanExecute

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.cpp, строка 6610 · function

```
bool UE::Insights::TimingProfiler::STimingView::FindEventInstance_CanExecute() const
```

AST · строки 6610–6613

```
6612 Возвращает SelectedEvent.IsValid() && SelectedEvent->Is<FThreadTrackEvent>()
```

<a id="sym-982057"></a>

## UE::Insights::TimingProfiler::STimingView::FindEventInstance_Execute

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.cpp, строка 6617 · function

```
void UE::Insights::TimingProfiler::STimingView::FindEventInstance_Execute(ESelectEventType EventType)
```

AST · строки 6617–6625

```
6619 Если (!FindEventInstance_CanExecute())
6621   Завершает вызов без значения
6623 Объявляет — const FThreadTrackEvent ThreadTrackEvent = SelectedEvent->As<FThreadTrackEvent>();
6624 Вызывает SelectEventInstance(ThreadTrackEvent.GetTimerId(), EventType, false)
```

<a id="sym-982058"></a>

## UE::Insights::TimingProfiler::STimingView::FindEventInstanceInSelection_CanExecute

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.cpp, строка 6629 · function

```
bool UE::Insights::TimingProfiler::STimingView::FindEventInstanceInSelection_CanExecute() const
```

AST · строки 6629–6632

```
6631 Возвращает FindEventInstance_CanExecute() && SelectionEndTime > SelectionStartTime
```

<a id="sym-982059"></a>

## UE::Insights::TimingProfiler::STimingView::FindEventInstanceInSelection_Execute

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.cpp, строка 6636 · function

```
void UE::Insights::TimingProfiler::STimingView::FindEventInstanceInSelection_Execute(ESelectEventType EventType)
```

AST · строки 6636–6645

```
6638 Если (!FindEventInstanceInSelection_CanExecute())
6640   Завершает вызов без значения
6643 Объявляет — const FThreadTrackEvent ThreadTrackEvent = SelectedEvent->As<FThreadTrackEvent>();
6644 Вызывает SelectEventInstance(ThreadTrackEvent.GetTimerId(), EventType, true)
```

<a id="sym-982060"></a>

## UE::Insights::TimingProfiler::STimingView::SelectEventInstance

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.cpp, строка 6649 · function

```
void UE::Insights::TimingProfiler::STimingView::SelectEventInstance(uint32 TimerId,ESelectEventType Type,bool bUseSelection)
```

AST · строки 6649–6698

```
6651 Вызывает INSIGHTS_SCOPED_LOG(FindEvent)
6653 Объявляет — double IntervalStart = 0.0;
6654 Объявляет — double IntervalEnd = std::numeric_limits<double>::max();
6656 Если (bUseSelection && SelectionEndTime > SelectionStartTime)
6658   Записывает в IntervalStart значение SelectionStartTime
6659   Записывает в IntervalEnd значение SelectionEndTime
6662 Объявляет — const double MaxValidTime = Viewport.GetMaxValidTime();
6664 Объявляет — TSharedPtr<const ITimingEvent> TimingEvent;
6667 Вызывает MakeCustomFilterConfigurator(TimerId, IntervalStart, IntervalEnd)
6669 Выбор ветви — switch (Type)
6671   Ветка ESelectEventType::First
6672     Вызывает FindFirstEvent(true)
6673     Записывает в TimingEvent значение SelectedEvent
6674     Выходит из ближайшего цикла или switch — break;
6675   Ветка ESelectEventType::Previous
6676     Вызывает FindPrevEvent(true)
6677     Записывает в TimingEvent значение SelectedEvent
6678     Выходит из ближайшего цикла или switch — break;
6679   Ветка ESelectEventType::Next
6680     Вызывает FindNextEvent(true)
6681     Записывает в TimingEvent значение SelectedEvent
6682     Выходит из ближайшего цикла или switch — break;
6683   Ветка ESelectEventType::Last
6684     Вызывает FindLastEvent(true)
6685     Записывает в TimingEvent значение SelectedEvent
6686     Выходит из ближайшего цикла или switch — break;
6687   Ветка ESelectEventType::Min
6688     Вызывает SelectTimingEvent(nullptr, false, false)
6689     Записывает в TimingEvent значение ThreadTimingSharedState->FindMinEventInstance(TimerId, IntervalStart, IntervalEnd, MaxValidTime)
6690     Выходит из ближайшего цикла или switch — break;
6691   Ветка ESelectEventType::Max
6692     Вызывает SelectTimingEvent(nullptr, false, false)
6693     Записывает в TimingEvent значение ThreadTimingSharedState->FindMaxEventInstance(TimerId, IntervalStart, IntervalEnd, MaxValidTime)
6694     Выходит из ближайшего цикла или switch — break;
6697 Вызывает PostFindEvent(TimingEvent)
```

<a id="sym-982061"></a>

## UE::Insights::TimingProfiler::STimingView::UpdateFilters

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.cpp, строка 6702 · function

```
void UE::Insights::TimingProfiler::STimingView::UpdateFilters()
```

AST · строки 6702–6719

```
6704 Если (!bUpdateFilters)
6706   Завершает вызов без значения
6709 Если (FInsightsManager::Get()->IsAnalysisComplete())
6712   Записывает в bUpdateFilters значение false
6715 Если (FilterConfigurator.IsValid())
6717   Вызывает FilterConfigurator->Update()
```

<a id="sym-982062"></a>

## UE::Insights::TimingProfiler::STimingView::IsInTimingProfiler

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.cpp, строка 6723 · function

```
bool UE::Insights::TimingProfiler::STimingView::IsInTimingProfiler() const
```

AST · строки 6723–6726

```
6725 Возвращает GetName() == FInsightsManagerTabs::TimingProfilerTabId
```

<a id="sym-982063"></a>

## UE::Insights::TimingProfiler::STimingView::GetTimersView

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.cpp, строка 6730 · function

```
TSharedPtr<STimersView> UE::Insights::TimingProfiler::STimingView::GetTimersView() const
```

AST · строки 6730–6741

```
6732 Если (IsInTimingProfiler())
6734   Объявляет — TSharedPtr<STimingProfilerWindow> TimingWindow = FTimingProfilerManager::Get()->GetProfilerWindow();
6735   Если (TimingWindow.IsValid())
6737     Возвращает TimingWindow->GetTimersView()
6740 Возвращает nullptr
```

<a id="sym-982064"></a>

## UE::Insights::TimingProfiler::STimingView::GetLogView

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.cpp, строка 6745 · function

```
TSharedPtr<SLogView> UE::Insights::TimingProfiler::STimingView::GetLogView() const
```

AST · строки 6745–6756

```
6747 Если (IsInTimingProfiler())
6749   Объявляет — TSharedPtr<STimingProfilerWindow> TimingWindow = FTimingProfilerManager::Get()->GetProfilerWindow();
6750   Если (TimingWindow.IsValid())
6752     Возвращает TimingWindow->GetLogView()
6755 Возвращает nullptr
```

<a id="sym-982065"></a>

## UE::Insights::TimingProfiler::STimingView::FindAnnotationExtender

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.cpp, строка 6762 · function

```
FUserAnnotationsTimingViewExtender * UE::Insights::TimingProfiler::STimingView::FindAnnotationExtender() const
```

AST · строки 6762–6777

```
6766 Если (CachedAnnotationExtender)
6768   Возвращает CachedAnnotationExtender
6770 Объявляет — FTraceInsightsModule* Module = static_cast<FTraceInsightsModule*>( FModuleManager::GetModulePtr<IUnrealInsightsModule>("TraceInsights"));
6772 Если (Module)
6774   Записывает в CachedAnnotationExtender значение &Module->GetUserAnnotationsExtender()
6776 Возвращает CachedAnnotationExtender
```

<a id="sym-982066"></a>

## UE::Insights::TimingProfiler::STimingView::AddPointAnnotation_Execute

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.cpp, строка 6781 · function

```
void UE::Insights::TimingProfiler::STimingView::AddPointAnnotation_Execute()
```

AST · строки 6781–6799

```
6783 Объявляет — FUserAnnotationsTimingViewExtender* AnnotationExt = FindAnnotationExtender();
6784 Если (!AnnotationExt)
6786   Завершает вызов без значения
6789 Объявляет — TSharedPtr<FUserAnnotationStore> Store = AnnotationExt->GetAnnotationStoreForCurrentSession();
6790 Если (!Store.IsValid())
6792   Завершает вызов без значения
6795 Объявляет — const double Time = Viewport.SlateUnitsToTime(static_cast<float>(MousePosition.X));
6796 Объявляет — FUserAnnotationsTimingViewExtender::FAnnotationContext Ctx = FUserAnnotationsTimingViewExtender::BuildPointContext(*this, Time);
6798 Вызывает AnnotationExt->ShowAnnotationDialog(Store, Ctx)
```

<a id="sym-982067"></a>

## UE::Insights::TimingProfiler::STimingView::AddPointAnnotation_CanExecute

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.cpp, строка 6803 · function

```
bool UE::Insights::TimingProfiler::STimingView::AddPointAnnotation_CanExecute() const
```

AST · строки 6803–6813

```
6805 Если (SelectionEndTime > SelectionStartTime)
6807   Возвращает false
6809 Объявляет — FUserAnnotationsTimingViewExtender* AnnotationExt = FindAnnotationExtender();
6810 Возвращает AnnotationExt && AnnotationExt->IsAnnotationsTrackVisible(*this) && AnnotationExt->CanPersistAnnotations(*this)
```

<a id="sym-982068"></a>

## UE::Insights::TimingProfiler::STimingView::AddRangeAnnotation_Execute

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.cpp, строка 6817 · function

```
void UE::Insights::TimingProfiler::STimingView::AddRangeAnnotation_Execute()
```

AST · строки 6817–6834

```
6819 Объявляет — FUserAnnotationsTimingViewExtender* AnnotationExt = FindAnnotationExtender();
6820 Если (!AnnotationExt)
6822   Завершает вызов без значения
6825 Объявляет — TSharedPtr<FUserAnnotationStore> Store = AnnotationExt->GetAnnotationStoreForCurrentSession();
6826 Если (!Store.IsValid())
6828   Завершает вызов без значения
6831 Объявляет — FUserAnnotationsTimingViewExtender::FAnnotationContext Ctx = FUserAnnotationsTimingViewExtender::BuildRangeContext(*this, SelectionStartTime, SelectionEndTime);
6833 Вызывает AnnotationExt->ShowAnnotationDialog(Store, Ctx)
```

<a id="sym-982069"></a>

## UE::Insights::TimingProfiler::STimingView::AddRangeAnnotation_CanExecute

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.cpp, строка 6836 · function

```
bool UE::Insights::TimingProfiler::STimingView::AddRangeAnnotation_CanExecute() const
```

AST · строки 6836–6846

```
6838 Если (SelectionEndTime <= SelectionStartTime)
6840   Возвращает false
6842 Объявляет — FUserAnnotationsTimingViewExtender* AnnotationExt = FindAnnotationExtender();
6843 Возвращает AnnotationExt && AnnotationExt->IsAnnotationsTrackVisible(*this) && AnnotationExt->CanPersistAnnotations(*this)
```

<a id="sym-982070"></a>

## UE::Insights::TimingProfiler::STimingView::AddEventAnnotation_Execute

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.cpp, строка 6850 · function

```
void UE::Insights::TimingProfiler::STimingView::AddEventAnnotation_Execute()
```

AST · строки 6850–6872

```
6852 Объявляет — FUserAnnotationsTimingViewExtender* AnnotationExt = FindAnnotationExtender();
6853 Если (!AnnotationExt)
6855   Завершает вызов без значения
6858 Объявляет — TSharedPtr<FUserAnnotationStore> Store = AnnotationExt->GetAnnotationStoreForCurrentSession();
6859 Если (!Store.IsValid())
6861   Завершает вызов без значения
6864 Если (!HoveredEvent.IsValid() || !HoveredEvent->Is<FThreadTrackEvent>())
6866   Завершает вызов без значения
6869 Объявляет — FUserAnnotationsTimingViewExtender::FAnnotationContext Ctx = FUserAnnotationsTimingViewExtender::BuildEventContext(*this, *HoveredEvent);
6871 Вызывает AnnotationExt->ShowAnnotationDialog(Store, Ctx)
```

<a id="sym-982071"></a>

## UE::Insights::TimingProfiler::STimingView::AddEventAnnotation_CanExecute

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.cpp, строка 6874 · function

```
bool UE::Insights::TimingProfiler::STimingView::AddEventAnnotation_CanExecute() const
```

AST · строки 6874–6884

```
6876 Если (!HoveredEvent.IsValid() || !HoveredEvent->Is<FThreadTrackEvent>())
6878   Возвращает false
6880 Объявляет — FUserAnnotationsTimingViewExtender* AnnotationExt = FindAnnotationExtender();
6881 Возвращает AnnotationExt && AnnotationExt->IsAnnotationsTrackVisible(*this) && AnnotationExt->CanPersistAnnotations(*this)
```

<a id="sym-982072"></a>

## UE::Insights::TimingProfiler::STimingView::ToggleAllAnnotationVisibility_Execute

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.cpp, строка 6888 · function

```
void UE::Insights::TimingProfiler::STimingView::ToggleAllAnnotationVisibility_Execute()
```

AST · строки 6888–6895

```
6890 Объявляет — FUserAnnotationsTimingViewExtender* AnnotationExt = FindAnnotationExtender();
6891 Если (AnnotationExt)
6893   Вызывает AnnotationExt->ToggleAllAnnotationVisibility()
```

<a id="sym-982073"></a>

## UE::Insights::TimingProfiler::STimingView::ToggleAllAnnotationVisibility_IsChecked

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.cpp, строка 6897 · function

```
bool UE::Insights::TimingProfiler::STimingView::ToggleAllAnnotationVisibility_IsChecked() const
```

AST · строки 6897–6920

```
6899 Объявляет — FUserAnnotationsTimingViewExtender* AnnotationExt = FindAnnotationExtender();
6900 Если (!AnnotationExt)
6902   Возвращает false
6905 Объявляет — TSharedPtr<FUserAnnotationStore> Store = AnnotationExt->GetAnnotationStoreForCurrentSession();
6906 Если (!Store.IsValid())
6908   Возвращает false
6912 Перебор — for (const FUserAnnotation& Annotation : Store->GetAllAnnotations())
6914   Если (Annotation.bVisible)
6916     Возвращает true
6919 Возвращает false
```

<a id="sym-982074"></a>

## UE::Insights::TimingProfiler::STimingView::NextAnnotation_Execute

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.cpp, строка 6924 · function

```
void UE::Insights::TimingProfiler::STimingView::NextAnnotation_Execute()
```

AST · строки 6924–6931

```
6926 Объявляет — FUserAnnotationsTimingViewExtender* AnnotationExt = FindAnnotationExtender();
6927 Если (AnnotationExt)
6929   Вызывает AnnotationExt->NavigateToNextAnnotation(*this, /*bForward=*/true)
```

<a id="sym-982075"></a>

## UE::Insights::TimingProfiler::STimingView::PrevAnnotation_Execute

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.cpp, строка 6933 · function

```
void UE::Insights::TimingProfiler::STimingView::PrevAnnotation_Execute()
```

AST · строки 6933–6940

```
6935 Объявляет — FUserAnnotationsTimingViewExtender* AnnotationExt = FindAnnotationExtender();
6936 Если (AnnotationExt)
6938   Вызывает AnnotationExt->NavigateToNextAnnotation(*this, /*bForward=*/false)
```

<a id="sym-982076"></a>

## UE::Insights::TimingProfiler::STimingView::HasAnyAnnotations

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.cpp, строка 6942 · function

```
bool UE::Insights::TimingProfiler::STimingView::HasAnyAnnotations() const
```

AST · строки 6942–6952

```
6944 Объявляет — FUserAnnotationsTimingViewExtender* AnnotationExt = FindAnnotationExtender();
6945 Если (!AnnotationExt)
6947   Возвращает false
6950 Объявляет — TSharedPtr<FUserAnnotationStore> Store = AnnotationExt->GetAnnotationStoreForCurrentSession();
6951 Возвращает Store.IsValid() && Store->GetAllAnnotations().Num() > 0
```

<a id="sym-982077"></a>

## UE::Insights::TimingProfiler::STimingView::ToggleFloatingAnnotations_Execute

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.cpp, строка 6956 · function

```
void UE::Insights::TimingProfiler::STimingView::ToggleFloatingAnnotations_Execute()
```

AST · строки 6956–6963

```
6958 Объявляет — FUserAnnotationsTimingViewExtender* AnnotationExt = FindAnnotationExtender();
6959 Если (AnnotationExt)
6961   Вызывает AnnotationExt->ToggleFloatingAnnotations()
```

<a id="sym-982078"></a>

## UE::Insights::TimingProfiler::STimingView::ToggleFloatingAnnotations_IsChecked

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.cpp, строка 6965 · function

```
bool UE::Insights::TimingProfiler::STimingView::ToggleFloatingAnnotations_IsChecked() const
```

AST · строки 6965–6969

```
6967 Объявляет — FUserAnnotationsTimingViewExtender* AnnotationExt = FindAnnotationExtender();
6968 Возвращает AnnotationExt ? AnnotationExt->GetShowFloatingAnnotations() : true
```

<a id="sym-982079"></a>

## UE::Insights::TimingProfiler::STimingView::STimingView

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.h, строка 98 · prototype

```
UE::Insights::TimingProfiler::STimingView::STimingView()
```

[Разбор связанной реализации](symbols-0982.md#sym-981816)

Комментарий исходника

```
Default constructor.
```

<a id="sym-982080"></a>

## UE::Insights::TimingProfiler::STimingView::~STimingView

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.h, строка 101 · prototype

```
UE::Insights::TimingProfiler::STimingView::~STimingView()
```

[Разбор связанной реализации](symbols-0982.md#sym-981817)

Комментарий исходника

```
Virtual destructor.
```

<a id="sym-982081"></a>

## UE::Insights::TimingProfiler::STimingView::SLATE_BEGIN_ARGS

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.h, строка 103 · function

```
UE::Insights::TimingProfiler::STimingView::SLATE_BEGIN_ARGS(STimingView)
```

Выполняет присваивание _Clipping из EWidgetClipping::ClipToBounds. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 103–106

```
105 Записывает в _Clipping значение EWidgetClipping::ClipToBounds
```

<a id="sym-982082"></a>

## UE::Insights::TimingProfiler::STimingView::SLATE_END_ARGS

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.h, строка 107 · prototype

```
UE::Insights::TimingProfiler::STimingView::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-982083"></a>

## UE::Insights::TimingProfiler::STimingView::GetName

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.h, строка 117 · function

```
const FName & UE::Insights::TimingProfiler::STimingView::GetName() const
```

Границы Ctags · строки 117–117

```
117 Возвращает ViewName
```

<a id="sym-982084"></a>

## UE::Insights::TimingProfiler::STimingView::IsCompactModeEnabled

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.h, строка 119 · prototype

```
bool UE::Insights::TimingProfiler::STimingView::IsCompactModeEnabled() const
```

[Разбор связанной реализации](symbols-0982.md#sym-981974)

<a id="sym-982085"></a>

## UE::Insights::TimingProfiler::STimingView::ToggleCompactMode

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.h, строка 120 · prototype

```
void UE::Insights::TimingProfiler::STimingView::ToggleCompactMode()
```

[Разбор связанной реализации](symbols-0982.md#sym-981975)

<a id="sym-982086"></a>

## UE::Insights::TimingProfiler::STimingView::IsAutoHideEmptyTracksEnabled

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.h, строка 122 · prototype

```
bool UE::Insights::TimingProfiler::STimingView::IsAutoHideEmptyTracksEnabled() const
```

[Разбор связанной реализации](symbols-0982.md#sym-981976)

<a id="sym-982087"></a>

## UE::Insights::TimingProfiler::STimingView::ToggleAutoHideEmptyTracks

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.h, строка 123 · prototype

```
void UE::Insights::TimingProfiler::STimingView::ToggleAutoHideEmptyTracks()
```

[Разбор связанной реализации](symbols-0982.md#sym-981977)

<a id="sym-982088"></a>

## UE::Insights::TimingProfiler::STimingView::IsPanningOnScreenEdgesEnabled

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.h, строка 125 · prototype

```
bool UE::Insights::TimingProfiler::STimingView::IsPanningOnScreenEdgesEnabled() const
```

[Разбор связанной реализации](symbols-0982.md#sym-981978)

<a id="sym-982089"></a>

## UE::Insights::TimingProfiler::STimingView::TogglePanningOnScreenEdges

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.h, строка 126 · prototype

```
void UE::Insights::TimingProfiler::STimingView::TogglePanningOnScreenEdges()
```

[Разбор связанной реализации](symbols-0982.md#sym-981979)

<a id="sym-982090"></a>

## UE::Insights::TimingProfiler::STimingView::QuickFind_CanExecute

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.h, строка 128 · prototype

```
bool UE::Insights::TimingProfiler::STimingView::QuickFind_CanExecute() const
```

[Разбор связанной реализации](symbols-0982.md#sym-981997)

<a id="sym-982091"></a>

## UE::Insights::TimingProfiler::STimingView::QuickFind_Execute

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.h, строка 129 · prototype

```
void UE::Insights::TimingProfiler::STimingView::QuickFind_Execute()
```

[Разбор связанной реализации](symbols-0982.md#sym-981998)

<a id="sym-982092"></a>

## UE::Insights::TimingProfiler::STimingView::GoToFrame_CanExecute

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.h, строка 131 · prototype

```
bool UE::Insights::TimingProfiler::STimingView::GoToFrame_CanExecute() const
```

[Разбор связанной реализации](symbols-0983.md#sym-982002)

<a id="sym-982093"></a>

## UE::Insights::TimingProfiler::STimingView::GoToFrame_Execute

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.h, строка 132 · prototype

```
void UE::Insights::TimingProfiler::STimingView::GoToFrame_Execute()
```

[Разбор связанной реализации](symbols-0983.md#sym-982003)

<a id="sym-982094"></a>

## UE::Insights::TimingProfiler::STimingView::GoToTime_CanExecute

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.h, строка 134 · prototype

```
bool UE::Insights::TimingProfiler::STimingView::GoToTime_CanExecute() const
```

[Разбор связанной реализации](symbols-0983.md#sym-982005)

<a id="sym-982095"></a>

## UE::Insights::TimingProfiler::STimingView::GoToTime_Execute

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.h, строка 135 · prototype

```
void UE::Insights::TimingProfiler::STimingView::GoToTime_Execute()
```

[Разбор связанной реализации](symbols-0983.md#sym-982006)

<a id="sym-982096"></a>

## UE::Insights::TimingProfiler::STimingView::TrimAndSaveAs_CanExecute

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.h, строка 137 · prototype

```
bool UE::Insights::TimingProfiler::STimingView::TrimAndSaveAs_CanExecute() const
```

[Разбор связанной реализации](symbols-0983.md#sym-982010)

<a id="sym-982097"></a>

## UE::Insights::TimingProfiler::STimingView::TrimAndSaveAs_Execute

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.h, строка 138 · prototype

```
void UE::Insights::TimingProfiler::STimingView::TrimAndSaveAs_Execute()
```

[Разбор связанной реализации](symbols-0983.md#sym-982011)

<a id="sym-982098"></a>

## UE::Insights::TimingProfiler::STimingView::ToggleTrackVisibility_IsChecked

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.h, строка 140 · prototype

```
bool UE::Insights::TimingProfiler::STimingView::ToggleTrackVisibility_IsChecked(uint64 InTrackId) const
```

[Разбор связанной реализации](symbols-0982.md#sym-981995)

<a id="sym-982099"></a>

## UE::Insights::TimingProfiler::STimingView::ToggleTrackVisibility_Execute

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.h, строка 141 · prototype

```
void UE::Insights::TimingProfiler::STimingView::ToggleTrackVisibility_Execute(uint64 InTrackId)
```

[Разбор связанной реализации](symbols-0982.md#sym-981996)

<a id="sym-982100"></a>

## UE::Insights::TimingProfiler::STimingView::GetFrameSharedState

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.h, строка 143 · function

```
TSharedPtr<FFrameSharedState> UE::Insights::TimingProfiler::STimingView::GetFrameSharedState() const
```

AST · строки 143–143

```
143 Возвращает FrameSharedState
```

<a id="sym-982101"></a>

## UE::Insights::TimingProfiler::STimingView::GetThreadTimingSharedState

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.h, строка 144 · function

```
TSharedPtr<FThreadTimingSharedState> UE::Insights::TimingProfiler::STimingView::GetThreadTimingSharedState() const
```

AST · строки 144–144

```
144 Возвращает ThreadTimingSharedState
```

<a id="sym-982102"></a>

## UE::Insights::TimingProfiler::STimingView::GetLoadingSharedState

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.h, строка 145 · function

```
TSharedPtr<LoadingProfiler::FLoadingSharedState> UE::Insights::TimingProfiler::STimingView::GetLoadingSharedState() const
```

AST · строки 145–145

```
145 Возвращает LoadingSharedState
```

<a id="sym-982103"></a>

## UE::Insights::TimingProfiler::STimingView::GetFileActivitySharedState

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.h, строка 146 · function

```
TSharedPtr<FFileActivitySharedState> UE::Insights::TimingProfiler::STimingView::GetFileActivitySharedState() const
```

AST · строки 146–146

```
146 Возвращает FileActivitySharedState
```

<a id="sym-982104"></a>

## UE::Insights::TimingProfiler::STimingView::MakeCustomFilterConfigurator

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.h, строка 148 · prototype

```
TSharedPtr<FFilterConfigurator> UE::Insights::TimingProfiler::STimingView::MakeCustomFilterConfigurator(uint32 TimerId,double IntervalStart,double IntervalEnd)
```

[Разбор связанной реализации](symbols-0982.md#sym-981821)

<a id="sym-982105"></a>

## UE::Insights::TimingProfiler::STimingView::HideAllDefaultTracks

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.h, строка 150 · prototype

```
void UE::Insights::TimingProfiler::STimingView::HideAllDefaultTracks()
```

[Разбор связанной реализации](symbols-0982.md#sym-981822)

<a id="sym-982106"></a>

## UE::Insights::TimingProfiler::STimingView::GetTimeRulerTrack

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.h, строка 153 · function

```
TSharedRef<FTimeRulerTrack> UE::Insights::TimingProfiler::STimingView::GetTimeRulerTrack()
```

AST · строки 153–153

```
153 Возвращает TimeRulerTrack
```

<a id="sym-982107"></a>

## UE::Insights::TimingProfiler::STimingView::GetTimeRulerTrack

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.h, строка 154 · function

```
const TSharedRef<const FTimeRulerTrack> UE::Insights::TimingProfiler::STimingView::GetTimeRulerTrack() const
```

AST · строки 154–154

```
154 Возвращает TimeRulerTrack
```

<a id="sym-982108"></a>

## UE::Insights::TimingProfiler::STimingView::GetDefaultTimeMarker

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.h, строка 157 · function

```
TSharedRef<FTimeMarker> UE::Insights::TimingProfiler::STimingView::GetDefaultTimeMarker()
```

AST · строки 157–157

```
157 Возвращает DefaultTimeMarker
```

<a id="sym-982109"></a>

## UE::Insights::TimingProfiler::STimingView::GetDefaultTimeMarker

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.h, строка 158 · function

```
const TSharedRef<const FTimeMarker> UE::Insights::TimingProfiler::STimingView::GetDefaultTimeMarker() const
```

AST · строки 158–158

```
158 Возвращает DefaultTimeMarker
```

<a id="sym-982110"></a>

## UE::Insights::TimingProfiler::STimingView::Reset

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.h, строка 161 · prototype

```
void UE::Insights::TimingProfiler::STimingView::Reset(bool bIsFirstReset=false)
```

[Разбор связанной реализации](symbols-0982.md#sym-981823)

Комментарий исходника

```
Resets internal widget's data to the default one.
```

<a id="sym-982111"></a>

## UE::Insights::TimingProfiler::STimingView::Tick

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.h, строка 170 · prototype

```
void UE::Insights::TimingProfiler::STimingView::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-0982.md#sym-981829)

Комментарий исходника

```
Ticks this widget.  Override in derived classes, but always call the parent implementation.

@param  AllottedGeometry The space allotted for this widget
@param  InCurrentTime  Current absolute real time
@param  InDeltaTime  Real time passed since last tick
```

<a id="sym-982112"></a>

## UE::Insights::TimingProfiler::STimingView::OnPaint

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.h, строка 172 · prototype

```
int32 UE::Insights::TimingProfiler::STimingView::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

[Разбор связанной реализации](symbols-0982.md#sym-981842)

<a id="sym-982113"></a>

## UE::Insights::TimingProfiler::STimingView::OnMouseButtonDown

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.h, строка 182 · prototype

```
FReply UE::Insights::TimingProfiler::STimingView::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0982.md#sym-981860)

Комментарий исходника

```
The system calls this method to notify the widget that a mouse button was pressed within it. This event is bubbled.

@param MyGeometry The Geometry of the widget receiving the event
@param MouseEvent Information about the input event

@return Whether the event was handled along with possible requests for the system to take action.
```

<a id="sym-982114"></a>

## UE::Insights::TimingProfiler::STimingView::OnMouseButtonUp

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.h, строка 192 · prototype

```
FReply UE::Insights::TimingProfiler::STimingView::OnMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0982.md#sym-981862)

Комментарий исходника

```
The system calls this method to notify the widget that a mouse button was release within it. This event is bubbled.

@param MyGeometry The Geometry of the widget receiving the event
@param MouseEvent Information about the input event

@return Whether the event was handled along with possible requests for the system to take action.
```

<a id="sym-982115"></a>

## UE::Insights::TimingProfiler::STimingView::OnMouseButtonDoubleClick

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.h, строка 202 · prototype

```
FReply UE::Insights::TimingProfiler::STimingView::OnMouseButtonDoubleClick(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0982.md#sym-981864)

Комментарий исходника

```
Called when a mouse button is double clicked.  Override this in derived classes.

@param  InMyGeometry  Widget geometry
@param  InMouseEvent  Mouse button event

@return  Returns whether the event was handled, along with other possible actions
```

<a id="sym-982116"></a>

## UE::Insights::TimingProfiler::STimingView::OnMouseMove

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.h, строка 212 · prototype

```
FReply UE::Insights::TimingProfiler::STimingView::OnMouseMove(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0982.md#sym-981865)

Комментарий исходника

```
The system calls this method to notify the widget that a mouse moved within it. This event is bubbled.

@param MyGeometry The Geometry of the widget receiving the event
@param MouseEvent Information about the input event

@return Whether the event was handled along with possible requests for the system to take action.
```

<a id="sym-982117"></a>

## UE::Insights::TimingProfiler::STimingView::OnMouseEnter

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.h, строка 220 · prototype

```
void UE::Insights::TimingProfiler::STimingView::OnMouseEnter(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0982.md#sym-981866)

Комментарий исходника

```
The system will use this event to notify a widget that the cursor has entered it. This event is NOT bubbled.

@param MyGeometry The Geometry of the widget receiving the event
@param MouseEvent Information about the input event
```

<a id="sym-982118"></a>

## UE::Insights::TimingProfiler::STimingView::OnMouseLeave

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.h, строка 227 · prototype

```
void UE::Insights::TimingProfiler::STimingView::OnMouseLeave(const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0982.md#sym-981867)

Комментарий исходника

```
The system will use this event to notify a widget that the cursor has left it. This event is NOT bubbled.

@param MouseEvent Information about the input event
```

<a id="sym-982119"></a>

## UE::Insights::TimingProfiler::STimingView::OnMouseWheel

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.h, строка 236 · prototype

```
FReply UE::Insights::TimingProfiler::STimingView::OnMouseWheel(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0982.md#sym-981868)

Комментарий исходника

```
Called when the mouse wheel is spun. This event is bubbled.

@param  MouseEvent  Mouse event

@return  Returns whether the event was handled, along with other possible actions
```

<a id="sym-982120"></a>

## UE::Insights::TimingProfiler::STimingView::OnDrop

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.h, строка 246 · prototype

```
FReply UE::Insights::TimingProfiler::STimingView::OnDrop(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-0982.md#sym-981872)

Комментарий исходника

```
Called when the user is dropping something onto a widget; terminates drag and drop.

@param MyGeometry      The geometry of the widget receiving the event.
@param DragDropEvent   The drag and drop event.

@return A reply that indicated whether this event was handled.
```

<a id="sym-982121"></a>

## UE::Insights::TimingProfiler::STimingView::OnDragEnter

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.h, строка 265 · prototype

```
void UE::Insights::TimingProfiler::STimingView::OnDragEnter(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-0982.md#sym-981869)

Комментарий исходника

```
Called during drag and drop when the drag enters a widget.

Enter/Leave events in slate are meant as lightweight notifications.
So we do not want to capture mouse or set focus in response to these.
However, OnDragEnter must also support external APIs (e.g. OLE Drag/Drop)
Those require that we let them know whether we can handle the content
being dragged OnDragEnter.

The concession is to return a can_handled/cannot_handle
boolean rather than a full FReply.

@param MyGeometry      The geometry of the widget receiving the event.
@param DragDropEvent   The drag and drop event.

@return A reply that indicated whether the contents of the DragDropEvent can potentially be processed by this widget.
```

<a id="sym-982122"></a>

## UE::Insights::TimingProfiler::STimingView::OnDragLeave

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.h, строка 272 · prototype

```
void UE::Insights::TimingProfiler::STimingView::OnDragLeave(const FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-0982.md#sym-981870)

Комментарий исходника

```
Called during drag and drop when the drag leaves a widget.

@param DragDropEvent   The drag and drop event.
```

<a id="sym-982123"></a>

## UE::Insights::TimingProfiler::STimingView::OnDragOver

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.h, строка 282 · prototype

```
FReply UE::Insights::TimingProfiler::STimingView::OnDragOver(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-0982.md#sym-981871)

Комментарий исходника

```
Called during drag and drop when the mouse is being dragged over a widget.

@param MyGeometry      The geometry of the widget receiving the event.
@param DragDropEvent   The drag and drop event.

@return A reply that indicated whether this event was handled.
```

<a id="sym-982124"></a>

## UE::Insights::TimingProfiler::STimingView::OnCursorQuery

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.h, строка 289 · prototype

```
FCursorReply UE::Insights::TimingProfiler::STimingView::OnCursorQuery(const FGeometry & MyGeometry,const FPointerEvent & CursorEvent) const
```

[Разбор связанной реализации](symbols-0982.md#sym-981873)

Комментарий исходника

```
Called when the system wants to know which cursor to display for this Widget.  This event is bubbled.

@return  The cursor requested (can be None.)
```

<a id="sym-982125"></a>

## UE::Insights::TimingProfiler::STimingView::SupportsKeyboardFocus

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.h, строка 291 · function

```
bool UE::Insights::TimingProfiler::STimingView::SupportsKeyboardFocus() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 291–291

```
291 Возвращает true
```

<a id="sym-982126"></a>

## UE::Insights::TimingProfiler::STimingView::OnKeyDown

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.h, строка 292 · prototype

```
FReply UE::Insights::TimingProfiler::STimingView::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

[Разбор связанной реализации](symbols-0982.md#sym-981874)

<a id="sym-982127"></a>

## UE::Insights::TimingProfiler::STimingView::OnKeyUp

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.h, строка 293 · prototype

```
FReply UE::Insights::TimingProfiler::STimingView::OnKeyUp(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

[Разбор связанной реализации](symbols-0982.md#sym-981875)

<a id="sym-982128"></a>

## UE::Insights::TimingProfiler::STimingView::AddTopDockedTrack

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.h, строка 298 · function

```
void UE::Insights::TimingProfiler::STimingView::AddTopDockedTrack(TSharedPtr<FBaseTimingTrack> Track)
```

Передаёт управление AddTrack с аргументами Track, ETimingTrackLocation::TopDocked. Сам вызов записан как отдельная инструкция.

AST · строки 298–298

```
298 Вызывает AddTrack(Track, ETimingTrackLocation::TopDocked)
```

<a id="sym-982129"></a>

## UE::Insights::TimingProfiler::STimingView::RemoveTopDockedTrack

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.h, строка 299 · function

```
bool UE::Insights::TimingProfiler::STimingView::RemoveTopDockedTrack(TSharedPtr<FBaseTimingTrack> Track)
```

Возвращает результат RemoveTrack с аргументами Track. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 299–299

```
299 Возвращает RemoveTrack(Track)
```

<a id="sym-982130"></a>

## UE::Insights::TimingProfiler::STimingView::AddBottomDockedTrack

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.h, строка 301 · function

```
void UE::Insights::TimingProfiler::STimingView::AddBottomDockedTrack(TSharedPtr<FBaseTimingTrack> Track)
```

Передаёт управление AddTrack с аргументами Track, ETimingTrackLocation::BottomDocked. Сам вызов записан как отдельная инструкция.

AST · строки 301–301

```
301 Вызывает AddTrack(Track, ETimingTrackLocation::BottomDocked)
```

<a id="sym-982131"></a>

## UE::Insights::TimingProfiler::STimingView::RemoveBottomDockedTrack

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.h, строка 302 · function

```
bool UE::Insights::TimingProfiler::STimingView::RemoveBottomDockedTrack(TSharedPtr<FBaseTimingTrack> Track)
```

Возвращает результат RemoveTrack с аргументами Track. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 302–302

```
302 Возвращает RemoveTrack(Track)
```

<a id="sym-982132"></a>

## UE::Insights::TimingProfiler::STimingView::AddScrollableTrack

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.h, строка 304 · function

```
void UE::Insights::TimingProfiler::STimingView::AddScrollableTrack(TSharedPtr<FBaseTimingTrack> Track)
```

Передаёт управление AddTrack с аргументами Track, ETimingTrackLocation::Scrollable. Сам вызов записан как отдельная инструкция.

AST · строки 304–304

```
304 Вызывает AddTrack(Track, ETimingTrackLocation::Scrollable)
```

<a id="sym-982133"></a>

## UE::Insights::TimingProfiler::STimingView::RemoveScrollableTrack

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.h, строка 305 · function

```
bool UE::Insights::TimingProfiler::STimingView::RemoveScrollableTrack(TSharedPtr<FBaseTimingTrack> Track)
```

Возвращает результат RemoveTrack с аргументами Track. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 305–305

```
305 Возвращает RemoveTrack(Track)
```

<a id="sym-982134"></a>

## UE::Insights::TimingProfiler::STimingView::InvalidateScrollableTracksOrder

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.h, строка 306 · prototype

```
void UE::Insights::TimingProfiler::STimingView::InvalidateScrollableTracksOrder()
```

[Разбор связанной реализации](symbols-0982.md#sym-981855)

<a id="sym-982135"></a>

## UE::Insights::TimingProfiler::STimingView::AddForegroundTrack

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.h, строка 308 · function

```
void UE::Insights::TimingProfiler::STimingView::AddForegroundTrack(TSharedPtr<FBaseTimingTrack> Track)
```

Передаёт управление AddTrack с аргументами Track, ETimingTrackLocation::Foreground. Сам вызов записан как отдельная инструкция.

AST · строки 308–308

```
308 Вызывает AddTrack(Track, ETimingTrackLocation::Foreground)
```

<a id="sym-982136"></a>

## UE::Insights::TimingProfiler::STimingView::RemoveForegroundTrack

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.h, строка 309 · function

```
bool UE::Insights::TimingProfiler::STimingView::RemoveForegroundTrack(TSharedPtr<FBaseTimingTrack> Track)
```

Возвращает результат RemoveTrack с аргументами Track. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 309–309

```
309 Возвращает RemoveTrack(Track)
```

<a id="sym-982137"></a>

## UE::Insights::TimingProfiler::STimingView::AddTrack

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.h, строка 311 · prototype

```
void UE::Insights::TimingProfiler::STimingView::AddTrack(TSharedPtr<FBaseTimingTrack> Track,ETimingTrackLocation Location)
```

[Разбор связанной реализации](symbols-0982.md#sym-981852)

<a id="sym-982138"></a>

## UE::Insights::TimingProfiler::STimingView::RemoveTrack

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.h, строка 312 · prototype

```
bool UE::Insights::TimingProfiler::STimingView::RemoveTrack(TSharedPtr<FBaseTimingTrack> Track)
```

[Разбор связанной реализации](symbols-0982.md#sym-981853)

<a id="sym-982139"></a>

## UE::Insights::TimingProfiler::STimingView::FindTrack

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.h, строка 314 · prototype

```
TSharedPtr<FBaseTimingTrack> UE::Insights::TimingProfiler::STimingView::FindTrack(uint64 InTrackId)
```

[Разбор связанной реализации](symbols-0983.md#sym-982014)

<a id="sym-982140"></a>

## UE::Insights::TimingProfiler::STimingView::EnumerateTracks

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.h, строка 315 · prototype

```
void UE::Insights::TimingProfiler::STimingView::EnumerateTracks(TFunctionRef<void (TSharedPtr<FBaseTimingTrack> Track)> Callback)
```

[Разбор связанной реализации](symbols-0983.md#sym-982015)

<a id="sym-982141"></a>

## UE::Insights::TimingProfiler::STimingView::GetTimeMarker

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.h, строка 317 · prototype

```
double UE::Insights::TimingProfiler::STimingView::GetTimeMarker() const
```

[Разбор связанной реализации](symbols-0982.md#sym-981918)

<a id="sym-982142"></a>

## UE::Insights::TimingProfiler::STimingView::SetTimeMarker

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.h, строка 318 · prototype

```
void UE::Insights::TimingProfiler::STimingView::SetTimeMarker(double InTimeMarker)
```

[Разбор связанной реализации](symbols-0982.md#sym-981919)

<a id="sym-982143"></a>

## UE::Insights::TimingProfiler::STimingView::SetAndCenterOnTimeMarker

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.h, строка 319 · prototype

```
void UE::Insights::TimingProfiler::STimingView::SetAndCenterOnTimeMarker(double InTimeMarker)
```

[Разбор связанной реализации](symbols-0982.md#sym-981921)

<a id="sym-982144"></a>

## UE::Insights::TimingProfiler::STimingView::OnSelectionChanged

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.h, строка 321 · function

```
Timing::FSelectionChangedDelegate & UE::Insights::TimingProfiler::STimingView::OnSelectionChanged()
```

Границы Ctags · строки 321–321

```
321 Возвращает OnSelectionChangedDelegate
```

<a id="sym-982145"></a>

## UE::Insights::TimingProfiler::STimingView::OnTimeMarkerChanged

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.h, строка 322 · function

```
Timing::FTimeMarkerChangedDelegate & UE::Insights::TimingProfiler::STimingView::OnTimeMarkerChanged()
```

Границы Ctags · строки 322–322

```
322 Возвращает OnTimeMarkerChangedDelegate
```

<a id="sym-982146"></a>

## UE::Insights::TimingProfiler::STimingView::OnCustomTimeMarkerChanged

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.h, строка 323 · function

```
Timing::FCustomTimeMarkerChangedDelegate & UE::Insights::TimingProfiler::STimingView::OnCustomTimeMarkerChanged()
```

Границы Ctags · строки 323–323

```
323 Возвращает OnCustomTimeMarkerChangedDelegate
```

<a id="sym-982147"></a>

## UE::Insights::TimingProfiler::STimingView::OnHoveredTrackChanged

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.h, строка 324 · function

```
Timing::FHoveredTrackChangedDelegate & UE::Insights::TimingProfiler::STimingView::OnHoveredTrackChanged()
```

Границы Ctags · строки 324–324

```
324 Возвращает OnHoveredTrackChangedDelegate
```

<a id="sym-982148"></a>

## UE::Insights::TimingProfiler::STimingView::OnHoveredEventChanged

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.h, строка 325 · function

```
Timing::FHoveredEventChangedDelegate & UE::Insights::TimingProfiler::STimingView::OnHoveredEventChanged()
```

Границы Ctags · строки 325–325

```
325 Возвращает OnHoveredEventChangedDelegate
```

<a id="sym-982149"></a>

## UE::Insights::TimingProfiler::STimingView::OnSelectedTrackChanged

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.h, строка 326 · function

```
Timing::FSelectedTrackChangedDelegate & UE::Insights::TimingProfiler::STimingView::OnSelectedTrackChanged()
```

Границы Ctags · строки 326–326

```
326 Возвращает OnSelectedTrackChangedDelegate
```

<a id="sym-982150"></a>

## UE::Insights::TimingProfiler::STimingView::OnSelectedEventChanged

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.h, строка 327 · function

```
Timing::FSelectedEventChangedDelegate & UE::Insights::TimingProfiler::STimingView::OnSelectedEventChanged()
```

Границы Ctags · строки 327–327

```
327 Возвращает OnSelectedEventChangedDelegate
```

<a id="sym-982151"></a>

## UE::Insights::TimingProfiler::STimingView::OnTrackVisibilityChanged

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.h, строка 328 · function

```
Timing::FTrackVisibilityChangedDelegate & UE::Insights::TimingProfiler::STimingView::OnTrackVisibilityChanged()
```

Границы Ctags · строки 328–328

```
328 Возвращает OnTrackVisibilityChangedDelegate
```

<a id="sym-982152"></a>

## UE::Insights::TimingProfiler::STimingView::OnTrackAdded

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.h, строка 329 · function

```
Timing::FTrackAddedDelegate & UE::Insights::TimingProfiler::STimingView::OnTrackAdded()
```

Границы Ctags · строки 329–329

```
329 Возвращает OnTrackAddedDelegate
```

<a id="sym-982153"></a>

## UE::Insights::TimingProfiler::STimingView::OnTrackRemoved

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.h, строка 330 · function

```
Timing::FTrackRemovedDelegate & UE::Insights::TimingProfiler::STimingView::OnTrackRemoved()
```

Границы Ctags · строки 330–330

```
330 Возвращает OnTrackRemovedDelegate
```

<a id="sym-982154"></a>

## UE::Insights::TimingProfiler::STimingView::ResetSelectedEvent

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.h, строка 332 · function

```
void UE::Insights::TimingProfiler::STimingView::ResetSelectedEvent()
```

AST · строки 332–339

```
334 Если (SelectedEvent)
336   Вызывает SelectedEvent.Reset()
337   Вызывает OnSelectedEventChanged()
```

<a id="sym-982155"></a>

## UE::Insights::TimingProfiler::STimingView::ResetEventFilter

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.h, строка 341 · function

```
void UE::Insights::TimingProfiler::STimingView::ResetEventFilter()
```

Передаёт управление SetEventFilter с аргументами nullptr. Сам вызов записан как отдельная инструкция.

AST · строки 341–341

```
341 Вызывает SetEventFilter(nullptr)
```

<a id="sym-982156"></a>

## UE::Insights::TimingProfiler::STimingView::PreventThrottling

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.h, строка 343 · prototype

```
void UE::Insights::TimingProfiler::STimingView::PreventThrottling()
```

[Разбор связанной реализации](symbols-0983.md#sym-982013)

<a id="sym-982157"></a>

## UE::Insights::TimingProfiler::STimingView::AddOverlayWidget

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.h, строка 344 · prototype

```
void UE::Insights::TimingProfiler::STimingView::AddOverlayWidget(const TSharedRef<SWidget> & InWidget)
```

[Разбор связанной реализации](symbols-0982.md#sym-981920)

<a id="sym-982158"></a>

## UE::Insights::TimingProfiler::STimingView::GetCurrentRelations

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.h, строка 346 · function

```
const TArray<TUniquePtr<ITimingEventRelation>> & UE::Insights::TimingProfiler::STimingView::GetCurrentRelations() const
```

Границы Ctags · строки 346–346

```
346 Возвращает CurrentRelations
```

<a id="sym-982159"></a>

## UE::Insights::TimingProfiler::STimingView::EditCurrentRelations

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.h, строка 347 · function

```
TArray<TUniquePtr<ITimingEventRelation>> & UE::Insights::TimingProfiler::STimingView::EditCurrentRelations()
```

Границы Ctags · строки 347–347

```
347 Возвращает CurrentRelations
```

<a id="sym-982160"></a>

## UE::Insights::TimingProfiler::STimingView::AddRelation

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.h, строка 348 · function

```
void UE::Insights::TimingProfiler::STimingView::AddRelation(TUniquePtr<ITimingEventRelation> & Relation)
```

AST · строки 348–348

```
348 Вызывает CurrentRelations.Add(MoveTemp(Relation))
```

<a id="sym-982161"></a>

## UE::Insights::TimingProfiler::STimingView::ClearRelations

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.h, строка 349 · prototype

```
void UE::Insights::TimingProfiler::STimingView::ClearRelations()
```

[Разбор связанной реализации](symbols-0983.md#sym-982018)

<a id="sym-982162"></a>

## UE::Insights::TimingProfiler::STimingView::EnumerateAllTracks

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.h, строка 354 · prototype

```
void UE::Insights::TimingProfiler::STimingView::EnumerateAllTracks(TFunctionRef<bool (TSharedPtr<FBaseTimingTrack> &)> Callback)
```

[Разбор связанной реализации](symbols-0982.md#sym-981883)

Комментарий исходника

```
The callback should return 'true' to continue the enumeration.
```

<a id="sym-982163"></a>

## UE::Insights::TimingProfiler::STimingView::GetTrackList

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.h, строка 356 · function

```
const TArray<TSharedPtr<FBaseTimingTrack>> & UE::Insights::TimingProfiler::STimingView::GetTrackList(ETimingTrackLocation TrackLocation) const
```

Границы Ctags · строки 356–367

```
358 Объявляет — static const TArray<TSharedPtr<FBaseTimingTrack>> EmptyTrackList;
359 Выбор ветви — switch (TrackLocation)
361   Ветка ETimingTrackLocation::Scrollable
361     Возвращает ScrollableTracks
362   Ветка ETimingTrackLocation::TopDocked
362     Возвращает TopDockedTracks
363   Ветка ETimingTrackLocation::BottomDocked
363     Возвращает BottomDockedTracks
364   Ветка ETimingTrackLocation::Foreground
364     Возвращает ForegroundTracks
365   Ветка default
365     Возвращает EmptyTrackList
```

<a id="sym-982164"></a>

## UE::Insights::TimingProfiler::STimingView::GetLocationName

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.h, строка 369 · prototype

```
const TCHAR * UE::Insights::TimingProfiler::STimingView::GetLocationName(ETimingTrackLocation Location)
```

[Разбор связанной реализации](symbols-0982.md#sym-981851)

<a id="sym-982165"></a>

## UE::Insights::TimingProfiler::STimingView::ChangeTrackLocation

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.h, строка 371 · prototype

```
void UE::Insights::TimingProfiler::STimingView::ChangeTrackLocation(TSharedRef<FBaseTimingTrack> Track,ETimingTrackLocation NewLocation)
```

[Разбор связанной реализации](symbols-0982.md#sym-981884)

<a id="sym-982166"></a>

## UE::Insights::TimingProfiler::STimingView::CanChangeTrackLocation

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.h, строка 372 · prototype

```
bool UE::Insights::TimingProfiler::STimingView::CanChangeTrackLocation(TSharedRef<FBaseTimingTrack> Track,ETimingTrackLocation NewLocation) const
```

[Разбор связанной реализации](symbols-0982.md#sym-981885)

<a id="sym-982167"></a>

## UE::Insights::TimingProfiler::STimingView::CheckTrackLocation

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.h, строка 373 · prototype

```
bool UE::Insights::TimingProfiler::STimingView::CheckTrackLocation(TSharedRef<FBaseTimingTrack> Track,ETimingTrackLocation Location) const
```

[Разбор связанной реализации](symbols-0982.md#sym-981886)

<a id="sym-982168"></a>

## UE::Insights::TimingProfiler::STimingView::UpdateScrollableTracksOrder

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.h, строка 375 · prototype

```
void UE::Insights::TimingProfiler::STimingView::UpdateScrollableTracksOrder()
```

[Разбор связанной реализации](symbols-0982.md#sym-981856)

<a id="sym-982169"></a>

## UE::Insights::TimingProfiler::STimingView::GetFirstScrollableTrackOrder

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.h, строка 376 · prototype

```
int32 UE::Insights::TimingProfiler::STimingView::GetFirstScrollableTrackOrder() const
```

[Разбор связанной реализации](symbols-0982.md#sym-981857)

<a id="sym-982170"></a>

## UE::Insights::TimingProfiler::STimingView::GetLastScrollableTrackOrder

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.h, строка 377 · prototype

```
int32 UE::Insights::TimingProfiler::STimingView::GetLastScrollableTrackOrder() const
```

[Разбор связанной реализации](symbols-0982.md#sym-981858)

<a id="sym-982171"></a>

## UE::Insights::TimingProfiler::STimingView::HideAllScrollableTracks

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.h, строка 379 · prototype

```
void UE::Insights::TimingProfiler::STimingView::HideAllScrollableTracks()
```

[Разбор связанной реализации](symbols-0982.md#sym-981854)

<a id="sym-982172"></a>

## UE::Insights::TimingProfiler::STimingView::HandleTrackVisibilityChanged

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.h, строка 381 · prototype

```
void UE::Insights::TimingProfiler::STimingView::HandleTrackVisibilityChanged()
```

[Разбор связанной реализации](symbols-0983.md#sym-982012)

<a id="sym-982173"></a>

## UE::Insights::TimingProfiler::STimingView::IsOldGpu1TrackVisible

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.h, строка 383 · prototype

```
bool UE::Insights::TimingProfiler::STimingView::IsOldGpu1TrackVisible() const
```

[Разбор связанной реализации](symbols-0982.md#sym-981824)

<a id="sym-982174"></a>

## UE::Insights::TimingProfiler::STimingView::IsOldGpu2TrackVisible

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.h, строка 384 · prototype

```
bool UE::Insights::TimingProfiler::STimingView::IsOldGpu2TrackVisible() const
```

[Разбор связанной реализации](symbols-0982.md#sym-981825)

<a id="sym-982175"></a>

## UE::Insights::TimingProfiler::STimingView::IsAnyGpuTrackVisible

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.h, строка 385 · prototype

```
bool UE::Insights::TimingProfiler::STimingView::IsAnyGpuTrackVisible() const
```

[Разбор связанной реализации](symbols-0982.md#sym-981826)

<a id="sym-982176"></a>

## UE::Insights::TimingProfiler::STimingView::IsGpuTrackVisible

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.h, строка 386 · prototype

```
bool UE::Insights::TimingProfiler::STimingView::IsGpuTrackVisible(uint32 InQueueId) const
```

[Разбор связанной реализации](symbols-0982.md#sym-981827)

<a id="sym-982177"></a>

## UE::Insights::TimingProfiler::STimingView::IsCpuTrackVisible

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.h, строка 387 · prototype

```
bool UE::Insights::TimingProfiler::STimingView::IsCpuTrackVisible(uint32 InThreadId) const
```

[Разбор связанной реализации](symbols-0982.md#sym-981828)

<a id="sym-982178"></a>

## UE::Insights::TimingProfiler::STimingView::GetViewport

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.h, строка 391 · function

```
const FTimingTrackViewport & UE::Insights::TimingProfiler::STimingView::GetViewport() const
```

Границы Ctags · строки 391–391

```
391 Возвращает Viewport
```

<a id="sym-982179"></a>

## UE::Insights::TimingProfiler::STimingView::GetMousePosition

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.h, строка 393 · function

```
const FVector2D & UE::Insights::TimingProfiler::STimingView::GetMousePosition() const
```

Границы Ctags · строки 393–393

```
393 Возвращает MousePosition
```

<a id="sym-982180"></a>

## UE::Insights::TimingProfiler::STimingView::GetSelectionStartTime

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.h, строка 395 · function

```
double UE::Insights::TimingProfiler::STimingView::GetSelectionStartTime() const
```

AST · строки 395–395

```
395 Возвращает SelectionStartTime
```

<a id="sym-982181"></a>

## UE::Insights::TimingProfiler::STimingView::GetSelectionEndTime

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.h, строка 396 · function

```
double UE::Insights::TimingProfiler::STimingView::GetSelectionEndTime() const
```

AST · строки 396–396

```
396 Возвращает SelectionEndTime
```

<a id="sym-982182"></a>

## UE::Insights::TimingProfiler::STimingView::IsPanning

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.h, строка 398 · function

```
bool UE::Insights::TimingProfiler::STimingView::IsPanning() const
```

AST · строки 398–398

```
398 Возвращает bIsPanning
```

<a id="sym-982183"></a>

## UE::Insights::TimingProfiler::STimingView::IsSelecting

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.h, строка 399 · function

```
bool UE::Insights::TimingProfiler::STimingView::IsSelecting() const
```

AST · строки 399–399

```
399 Возвращает bIsSelecting
```

<a id="sym-982184"></a>

## UE::Insights::TimingProfiler::STimingView::IsTimeSelected

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.h, строка 401 · function

```
bool UE::Insights::TimingProfiler::STimingView::IsTimeSelected(double Time) const
```

AST · строки 401–401

```
401 Возвращает Time >= SelectionStartTime && Time < SelectionEndTime
```

<a id="sym-982185"></a>

## UE::Insights::TimingProfiler::STimingView::IsTimeSelectedInclusive

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.h, строка 402 · function

```
bool UE::Insights::TimingProfiler::STimingView::IsTimeSelectedInclusive(double Time) const
```

AST · строки 402–402

```
402 Возвращает Time >= SelectionStartTime && Time <= SelectionEndTime
```

<a id="sym-982186"></a>

## UE::Insights::TimingProfiler::STimingView::IsAutoScrollEnabled

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.h, строка 404 · function

```
bool UE::Insights::TimingProfiler::STimingView::IsAutoScrollEnabled() const
```

AST · строки 404–404

```
404 Возвращает bAutoScroll
```

<a id="sym-982187"></a>

## UE::Insights::TimingProfiler::STimingView::SetAutoScroll

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.h, строка 405 · prototype

```
void UE::Insights::TimingProfiler::STimingView::SetAutoScroll(bool bOnOff)
```

[Разбор связанной реализации](symbols-0982.md#sym-981889)

<a id="sym-982188"></a>

## UE::Insights::TimingProfiler::STimingView::ScrollAtPosY

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.h, строка 407 · prototype

```
void UE::Insights::TimingProfiler::STimingView::ScrollAtPosY(float ScrollPosY)
```

[Разбор связанной реализации](symbols-0982.md#sym-981904)

<a id="sym-982189"></a>

## UE::Insights::TimingProfiler::STimingView::BringIntoViewY

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.h, строка 408 · prototype

```
void UE::Insights::TimingProfiler::STimingView::BringIntoViewY(float InTopY,float InBottomY)
```

[Разбор связанной реализации](symbols-0982.md#sym-981905)

<a id="sym-982190"></a>

## UE::Insights::TimingProfiler::STimingView::BringScrollableTrackIntoView

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.h, строка 409 · prototype

```
void UE::Insights::TimingProfiler::STimingView::BringScrollableTrackIntoView(const FBaseTimingTrack & Track)
```

[Разбор связанной реализации](symbols-0982.md#sym-981906)

<a id="sym-982191"></a>

## UE::Insights::TimingProfiler::STimingView::BringScrollableTrackIntoViewDelayed

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.h, строка 410 · prototype

```
void UE::Insights::TimingProfiler::STimingView::BringScrollableTrackIntoViewDelayed(TSharedPtr<FBaseTimingTrack> Track,int32 LaneDepth=-1)
```

[Разбор связанной реализации](symbols-0982.md#sym-981907)

<a id="sym-982192"></a>

## UE::Insights::TimingProfiler::STimingView::ScrollAtTime

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.h, строка 411 · prototype

```
void UE::Insights::TimingProfiler::STimingView::ScrollAtTime(double StartTime)
```

[Разбор связанной реализации](symbols-0982.md#sym-981908)

<a id="sym-982193"></a>

## UE::Insights::TimingProfiler::STimingView::CenterOnTimeInterval

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.h, строка 412 · prototype

```
void UE::Insights::TimingProfiler::STimingView::CenterOnTimeInterval(double IntervalStartTime,double IntervalDuration)
```

[Разбор связанной реализации](symbols-0982.md#sym-981909)

<a id="sym-982194"></a>

## UE::Insights::TimingProfiler::STimingView::ZoomOnTimeInterval

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.h, строка 413 · prototype

```
void UE::Insights::TimingProfiler::STimingView::ZoomOnTimeInterval(double IntervalStartTime,double IntervalDuration)
```

[Разбор связанной реализации](symbols-0982.md#sym-981910)

<a id="sym-982195"></a>

## UE::Insights::TimingProfiler::STimingView::BringIntoView

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.h, строка 414 · prototype

```
void UE::Insights::TimingProfiler::STimingView::BringIntoView(double StartTime,double EndTime)
```

[Разбор связанной реализации](symbols-0982.md#sym-981911)

<a id="sym-982196"></a>

## UE::Insights::TimingProfiler::STimingView::SelectTimeInterval

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.h, строка 415 · prototype

```
void UE::Insights::TimingProfiler::STimingView::SelectTimeInterval(double IntervalStartTime,double IntervalDuration)
```

[Разбор связанной реализации](symbols-0982.md#sym-981912)

<a id="sym-982197"></a>

## UE::Insights::TimingProfiler::STimingView::SnapToFrameBound

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.h, строка 416 · prototype

```
void UE::Insights::TimingProfiler::STimingView::SnapToFrameBound(double & IntervalStartTime,double & IntervalDuration)
```

[Разбор связанной реализации](symbols-0982.md#sym-981913)

<a id="sym-982198"></a>

## UE::Insights::TimingProfiler::STimingView::SelectToTimeMarker

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.h, строка 417 · prototype

```
void UE::Insights::TimingProfiler::STimingView::SelectToTimeMarker(double InTimeMarker)
```

[Разбор связанной реализации](symbols-0982.md#sym-981922)

<a id="sym-982199"></a>

## UE::Insights::TimingProfiler::STimingView::SetTimeMarkersVisible

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.h, строка 420 · prototype

```
void UE::Insights::TimingProfiler::STimingView::SetTimeMarkersVisible(bool bOnOff)
```

[Разбор связанной реализации](symbols-0982.md#sym-981923)

Комментарий исходника

```
bool AreTimeMarkersVisible() { return MarkersTrack->IsVisible(); }
```

<a id="sym-982200"></a>

## UE::Insights::TimingProfiler::STimingView::SetDrawOnlyBookmarks

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.h, строка 422 · prototype

```
void UE::Insights::TimingProfiler::STimingView::SetDrawOnlyBookmarks(bool bOnOff)
```

[Разбор связанной реализации](symbols-0982.md#sym-981924)

Комментарий исходника

```
bool IsDrawOnlyBookmarksEnabled() { return MarkersTrack->IsBookmarksTrack(); }
```

<a id="sym-982201"></a>

## UE::Insights::TimingProfiler::STimingView::GetMainTimingGraphTrack

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.h, строка 424 · function

```
TSharedPtr<FTimingGraphTrack> UE::Insights::TimingProfiler::STimingView::GetMainTimingGraphTrack()
```

AST · строки 424–424

```
424 Возвращает GraphTrack
```

<a id="sym-982202"></a>

## UE::Insights::TimingProfiler::STimingView::GetHoveredTrack

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.h, строка 426 · function

```
const TSharedPtr<FBaseTimingTrack> UE::Insights::TimingProfiler::STimingView::GetHoveredTrack() const
```

AST · строки 426–426

```
426 Возвращает HoveredTrack
```

<a id="sym-982203"></a>

## UE::Insights::TimingProfiler::STimingView::GetHoveredEvent

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.h, строка 427 · function

```
const TSharedPtr<const ITimingEvent> UE::Insights::TimingProfiler::STimingView::GetHoveredEvent() const
```

AST · строки 427–427

```
427 Возвращает HoveredEvent
```

<a id="sym-982204"></a>

## UE::Insights::TimingProfiler::STimingView::GetSelectedTrack

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.h, строка 429 · function

```
const TSharedPtr<FBaseTimingTrack> UE::Insights::TimingProfiler::STimingView::GetSelectedTrack() const
```

AST · строки 429–429

```
429 Возвращает SelectedTrack
```

<a id="sym-982205"></a>

## UE::Insights::TimingProfiler::STimingView::GetSelectedEvent

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.h, строка 430 · function

```
const TSharedPtr<const ITimingEvent> UE::Insights::TimingProfiler::STimingView::GetSelectedEvent() const
```

AST · строки 430–430

```
430 Возвращает SelectedEvent
```

<a id="sym-982206"></a>

## UE::Insights::TimingProfiler::STimingView::SelectTimingTrack

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.h, строка 432 · prototype

```
void UE::Insights::TimingProfiler::STimingView::SelectTimingTrack(const TSharedPtr<FBaseTimingTrack> InTrack,bool bBringTrackIntoView)
```

[Разбор связанной реализации](symbols-0982.md#sym-981931)

<a id="sym-982207"></a>

## UE::Insights::TimingProfiler::STimingView::SelectTimingEvent

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.h, строка 433 · prototype

```
void UE::Insights::TimingProfiler::STimingView::SelectTimingEvent(const TSharedPtr<const ITimingEvent> InEvent,bool bBringEventIntoViewHorizontally,bool bBringEventIntoViewVertically=false)
```

[Разбор связанной реализации](symbols-0982.md#sym-981932)

<a id="sym-982208"></a>

## UE::Insights::TimingProfiler::STimingView::ToggleGraphSeries

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.h, строка 434 · prototype

```
void UE::Insights::TimingProfiler::STimingView::ToggleGraphSeries(const TSharedPtr<const ITimingEvent> InEvent)
```

[Разбор связанной реализации](symbols-0982.md#sym-981933)

<a id="sym-982209"></a>

## UE::Insights::TimingProfiler::STimingView::GetEventFilter

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.h, строка 436 · function

```
const TSharedPtr<ITimingEventFilter> UE::Insights::TimingProfiler::STimingView::GetEventFilter() const
```

AST · строки 436–436

```
436 Возвращает TimingEventFilter
```

<a id="sym-982210"></a>

## UE::Insights::TimingProfiler::STimingView::SetEventFilter

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.h, строка 437 · prototype

```
void UE::Insights::TimingProfiler::STimingView::SetEventFilter(const TSharedPtr<ITimingEventFilter> InEventFilter)
```

[Разбор связанной реализации](symbols-0982.md#sym-981944)

<a id="sym-982211"></a>

## UE::Insights::TimingProfiler::STimingView::ToggleEventFilterByEventType

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.h, строка 439 · prototype

```
void UE::Insights::TimingProfiler::STimingView::ToggleEventFilterByEventType(const uint64 EventType)
```

[Разбор связанной реализации](symbols-0982.md#sym-981945)

<a id="sym-982212"></a>

## UE::Insights::TimingProfiler::STimingView::IsFilterByEventType

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.h, строка 441 · prototype

```
bool UE::Insights::TimingProfiler::STimingView::IsFilterByEventType(const uint64 EventType) const
```

[Разбор связанной реализации](symbols-0982.md#sym-981946)

<a id="sym-982213"></a>

## UE::Insights::TimingProfiler::STimingView::GetTrackAt

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.h, строка 443 · prototype

```
const TSharedPtr<FBaseTimingTrack> UE::Insights::TimingProfiler::STimingView::GetTrackAt(float InPosX,float InPosY) const
```

[Разбор связанной реализации](symbols-0982.md#sym-981925)

<a id="sym-982214"></a>

## UE::Insights::TimingProfiler::STimingView::GetCommandList

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.h, строка 445 · function

```
TSharedPtr<FUICommandList> UE::Insights::TimingProfiler::STimingView::GetCommandList()
```

AST · строки 445–445

```
445 Возвращает CommandList
```

<a id="sym-982215"></a>

## UE::Insights::TimingProfiler::STimingView::CloseQuickFindTab

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.h, строка 447 · prototype

```
void UE::Insights::TimingProfiler::STimingView::CloseQuickFindTab()
```

[Разбор связанной реализации](symbols-0983.md#sym-982009)

<a id="sym-982216"></a>

## UE::Insights::TimingProfiler::STimingView::FindAnnotationExtender

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.h, строка 463 · prototype

```
UE::Insights::TimingProfiler::FUserAnnotationsTimingViewExtender * UE::Insights::TimingProfiler::STimingView::FindAnnotationExtender() const
```

[Разбор связанной реализации](symbols-0983.md#sym-982065)

Комментарий исходника

```
TODO: STimingView here reaches into a specific extender by type, and does so through
FTraceInsightsModule — both of which run against the ITimingViewExtender contract. When
STimingView is eventually split into a trace-agnostic base class (TraceInsightsCore) and a
TimingProfiler-specific derived class, annotations belong in the base as a generic feature.
The intended direction is to register the annotations extender as an IModularFeatures
implementation alongside other plugin extenders (see GetExtenders) and drive it through
generic ITimingViewExtender hooks or a dedicated interface, removing both the type-specific
access and the module dependency. The current direct access is scoped to these private
handlers and the TraceInsights module, so it can be migrated without touching external
callers.
```

<a id="sym-982217"></a>

## UE::Insights::TimingProfiler::STimingView::AddPointAnnotation_Execute

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.h, строка 473 · prototype

```
void UE::Insights::TimingProfiler::STimingView::AddPointAnnotation_Execute()
```

[Разбор связанной реализации](symbols-0983.md#sym-982066)

<a id="sym-982218"></a>

## UE::Insights::TimingProfiler::STimingView::AddPointAnnotation_CanExecute

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.h, строка 474 · prototype

```
bool UE::Insights::TimingProfiler::STimingView::AddPointAnnotation_CanExecute() const
```

[Разбор связанной реализации](symbols-0983.md#sym-982067)

<a id="sym-982219"></a>

## UE::Insights::TimingProfiler::STimingView::AddRangeAnnotation_Execute

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.h, строка 476 · prototype

```
void UE::Insights::TimingProfiler::STimingView::AddRangeAnnotation_Execute()
```

[Разбор связанной реализации](symbols-0983.md#sym-982068)

<a id="sym-982220"></a>

## UE::Insights::TimingProfiler::STimingView::AddRangeAnnotation_CanExecute

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.h, строка 477 · prototype

```
bool UE::Insights::TimingProfiler::STimingView::AddRangeAnnotation_CanExecute() const
```

[Разбор связанной реализации](symbols-0983.md#sym-982069)

<a id="sym-982221"></a>

## UE::Insights::TimingProfiler::STimingView::AddEventAnnotation_Execute

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.h, строка 479 · prototype

```
void UE::Insights::TimingProfiler::STimingView::AddEventAnnotation_Execute()
```

[Разбор связанной реализации](symbols-0983.md#sym-982070)

<a id="sym-982222"></a>

## UE::Insights::TimingProfiler::STimingView::AddEventAnnotation_CanExecute

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.h, строка 480 · prototype

```
bool UE::Insights::TimingProfiler::STimingView::AddEventAnnotation_CanExecute() const
```

[Разбор связанной реализации](symbols-0983.md#sym-982071)

<a id="sym-982223"></a>

## UE::Insights::TimingProfiler::STimingView::ToggleAllAnnotationVisibility_Execute

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.h, строка 482 · prototype

```
void UE::Insights::TimingProfiler::STimingView::ToggleAllAnnotationVisibility_Execute()
```

[Разбор связанной реализации](symbols-0983.md#sym-982072)

<a id="sym-982224"></a>

## UE::Insights::TimingProfiler::STimingView::ToggleAllAnnotationVisibility_IsChecked

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.h, строка 483 · prototype

```
bool UE::Insights::TimingProfiler::STimingView::ToggleAllAnnotationVisibility_IsChecked() const
```

[Разбор связанной реализации](symbols-0983.md#sym-982073)

<a id="sym-982225"></a>

## UE::Insights::TimingProfiler::STimingView::NextAnnotation_Execute

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.h, строка 485 · prototype

```
void UE::Insights::TimingProfiler::STimingView::NextAnnotation_Execute()
```

[Разбор связанной реализации](symbols-0983.md#sym-982074)

<a id="sym-982226"></a>

## UE::Insights::TimingProfiler::STimingView::PrevAnnotation_Execute

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.h, строка 486 · prototype

```
void UE::Insights::TimingProfiler::STimingView::PrevAnnotation_Execute()
```

[Разбор связанной реализации](symbols-0983.md#sym-982075)

<a id="sym-982227"></a>

## UE::Insights::TimingProfiler::STimingView::HasAnyAnnotations

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.h, строка 487 · prototype

```
bool UE::Insights::TimingProfiler::STimingView::HasAnyAnnotations() const
```

[Разбор связанной реализации](symbols-0983.md#sym-982076)

<a id="sym-982228"></a>

## UE::Insights::TimingProfiler::STimingView::ToggleFloatingAnnotations_Execute

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.h, строка 489 · prototype

```
void UE::Insights::TimingProfiler::STimingView::ToggleFloatingAnnotations_Execute()
```

[Разбор связанной реализации](symbols-0983.md#sym-982077)

<a id="sym-982229"></a>

## UE::Insights::TimingProfiler::STimingView::ToggleFloatingAnnotations_IsChecked

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.h, строка 490 · prototype

```
bool UE::Insights::TimingProfiler::STimingView::ToggleFloatingAnnotations_IsChecked() const
```

[Разбор связанной реализации](symbols-0983.md#sym-982078)

<a id="sym-982230"></a>

## UE::Insights::TimingProfiler::STimingView::GetFilterConfigurator

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.h, строка 492 · function

```
TSharedPtr<UE::Insights::FFilterConfigurator> UE::Insights::TimingProfiler::STimingView::GetFilterConfigurator()
```

AST · строки 492–492

```
492 Возвращает FilterConfigurator
```

<a id="sym-982231"></a>

## UE::Insights::TimingProfiler::STimingView::GetAllTracks

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.h, строка 494 · function

```
TMap<uint64,TSharedPtr<FBaseTimingTrack>> & UE::Insights::TimingProfiler::STimingView::GetAllTracks()
```

Границы Ctags · строки 494–494

```
494 Возвращает AllTracks
```

<a id="sym-982232"></a>

## UE::Insights::TimingProfiler::STimingView::SelectEventInstance

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.h, строка 496 · prototype

```
void UE::Insights::TimingProfiler::STimingView::SelectEventInstance(uint32 TimerId,ESelectEventType Type,bool bUseSelection)
```

[Разбор связанной реализации](symbols-0983.md#sym-982060)

<a id="sym-982233"></a>

## UE::Insights::TimingProfiler::STimingView::FindEventInstance_CanExecute

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.h, строка 498 · prototype

```
bool UE::Insights::TimingProfiler::STimingView::FindEventInstance_CanExecute() const
```

[Разбор связанной реализации](symbols-0983.md#sym-982056)

<a id="sym-982234"></a>

## UE::Insights::TimingProfiler::STimingView::FindEventInstance_Execute

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.h, строка 499 · prototype

```
void UE::Insights::TimingProfiler::STimingView::FindEventInstance_Execute(ESelectEventType EventType)
```

[Разбор связанной реализации](symbols-0983.md#sym-982057)

<a id="sym-982235"></a>

## UE::Insights::TimingProfiler::STimingView::FindEventInstanceInSelection_CanExecute

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.h, строка 500 · prototype

```
bool UE::Insights::TimingProfiler::STimingView::FindEventInstanceInSelection_CanExecute() const
```

[Разбор связанной реализации](symbols-0983.md#sym-982058)

<a id="sym-982236"></a>

## UE::Insights::TimingProfiler::STimingView::FindEventInstanceInSelection_Execute

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.h, строка 501 · prototype

```
void UE::Insights::TimingProfiler::STimingView::FindEventInstanceInSelection_Execute(ESelectEventType EventType)
```

[Разбор связанной реализации](symbols-0983.md#sym-982059)

<a id="sym-982237"></a>

## UE::Insights::TimingProfiler::STimingView::ComputeDesiredSize

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.h, строка 504 · function

```
FVector2D UE::Insights::TimingProfiler::STimingView::ComputeDesiredSize(float) const
```

Возвращает результат FVector2D с аргументами 16.0f, 16.0f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 504–507

```
506 Возвращает FVector2D(16.0f, 16.0f)
```

<a id="sym-982238"></a>

## UE::Insights::TimingProfiler::STimingView::BindCommands

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.h, строка 510 · prototype

```
void UE::Insights::TimingProfiler::STimingView::BindCommands()
```

[Разбор связанной реализации](symbols-0982.md#sym-981887)

Комментарий исходника

```
Binds our UI commands to delegates.
```

<a id="sym-982239"></a>

## UE::Insights::TimingProfiler::STimingView::CreateCompactMenuLine

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.h, строка 512 · prototype

```
void UE::Insights::TimingProfiler::STimingView::CreateCompactMenuLine(FMenuBuilder & MenuBuilder,FText Label,TSharedRef<SWidget> InnerWidget) const
```

[Разбор связанной реализации](symbols-0982.md#sym-981947)

<a id="sym-982240"></a>

## UE::Insights::TimingProfiler::STimingView::MakeCompactAutoScrollOptionsMenu

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.h, строка 513 · prototype

```
TSharedRef<SWidget> UE::Insights::TimingProfiler::STimingView::MakeCompactAutoScrollOptionsMenu()
```

[Разбор связанной реализации](symbols-0982.md#sym-981948)

<a id="sym-982241"></a>

## UE::Insights::TimingProfiler::STimingView::MakeAutoScrollOptionsMenu

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.h, строка 514 · prototype

```
TSharedRef<SWidget> UE::Insights::TimingProfiler::STimingView::MakeAutoScrollOptionsMenu()
```

[Разбор связанной реализации](symbols-0982.md#sym-981959)

<a id="sym-982242"></a>

## UE::Insights::TimingProfiler::STimingView::MakeAllTracksMenu

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.h, строка 516 · prototype

```
TSharedRef<SWidget> UE::Insights::TimingProfiler::STimingView::MakeAllTracksMenu()
```

[Разбор связанной реализации](symbols-0982.md#sym-981966)

<a id="sym-982243"></a>

## UE::Insights::TimingProfiler::STimingView::CreateAllTracksMenu

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.h, строка 517 · prototype

```
void UE::Insights::TimingProfiler::STimingView::CreateAllTracksMenu(FMenuBuilder & MenuBuilder)
```

[Разбор связанной реализации](symbols-0982.md#sym-981967)

<a id="sym-982244"></a>

## UE::Insights::TimingProfiler::STimingView::MakeCpuGpuTracksFilterMenu

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.h, строка 519 · prototype

```
TSharedRef<SWidget> UE::Insights::TimingProfiler::STimingView::MakeCpuGpuTracksFilterMenu()
```

[Разбор связанной реализации](symbols-0982.md#sym-981968)

<a id="sym-982245"></a>

## UE::Insights::TimingProfiler::STimingView::MakeOtherTracksFilterMenu

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.h, строка 521 · prototype

```
TSharedRef<SWidget> UE::Insights::TimingProfiler::STimingView::MakeOtherTracksFilterMenu()
```

[Разбор связанной реализации](symbols-0982.md#sym-981969)

<a id="sym-982246"></a>

## UE::Insights::TimingProfiler::STimingView::ShowHideGraphTrack_IsChecked

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.h, строка 522 · prototype

```
bool UE::Insights::TimingProfiler::STimingView::ShowHideGraphTrack_IsChecked() const
```

[Разбор связанной реализации](symbols-0982.md#sym-981970)

<a id="sym-982247"></a>

## UE::Insights::TimingProfiler::STimingView::ShowHideGraphTrack_Execute

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.h, строка 523 · prototype

```
void UE::Insights::TimingProfiler::STimingView::ShowHideGraphTrack_Execute()
```

[Разбор связанной реализации](symbols-0982.md#sym-981971)

<a id="sym-982248"></a>

## UE::Insights::TimingProfiler::STimingView::MakePluginTracksFilterMenu

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.h, строка 525 · prototype

```
TSharedRef<SWidget> UE::Insights::TimingProfiler::STimingView::MakePluginTracksFilterMenu()
```

[Разбор связанной реализации](symbols-0982.md#sym-981972)

<a id="sym-982249"></a>

## UE::Insights::TimingProfiler::STimingView::MakeViewModeMenu

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.h, строка 527 · prototype

```
TSharedRef<SWidget> UE::Insights::TimingProfiler::STimingView::MakeViewModeMenu()
```

[Разбор связанной реализации](symbols-0982.md#sym-981973)

<a id="sym-982250"></a>

## UE::Insights::TimingProfiler::STimingView::CreateDepthLimitMenu

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.h, строка 529 · prototype

```
void UE::Insights::TimingProfiler::STimingView::CreateDepthLimitMenu(FMenuBuilder & MenuBuilder)
```

[Разбор связанной реализации](symbols-0982.md#sym-981980)

<a id="sym-982251"></a>

## UE::Insights::TimingProfiler::STimingView::GetEventDepthLimitKeybindingText

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.h, строка 530 · prototype

```
FText UE::Insights::TimingProfiler::STimingView::GetEventDepthLimitKeybindingText(uint32 InDepthLimitMax) const
```

[Разбор связанной реализации](symbols-0982.md#sym-981985)

<a id="sym-982252"></a>

## UE::Insights::TimingProfiler::STimingView::GetNextEventDepthLimitMax

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.h, строка 531 · prototype

```
uint32 UE::Insights::TimingProfiler::STimingView::GetNextEventDepthLimitMax(uint32 InDepthLimitMax) const
```

[Разбор связанной реализации](symbols-0982.md#sym-981987)

<a id="sym-982253"></a>

## UE::Insights::TimingProfiler::STimingView::CheckEventDepthLimitMax

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.h, строка 532 · prototype

```
bool UE::Insights::TimingProfiler::STimingView::CheckEventDepthLimitMax(uint32 InDepthLimitMax) const
```

[Разбор связанной реализации](symbols-0982.md#sym-981986)

<a id="sym-982254"></a>

## UE::Insights::TimingProfiler::STimingView::ChooseNextEventDepthLimitMax

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.h, строка 533 · prototype

```
void UE::Insights::TimingProfiler::STimingView::ChooseNextEventDepthLimitMax()
```

[Разбор связанной реализации](symbols-0982.md#sym-981988)

<a id="sym-982255"></a>

## UE::Insights::TimingProfiler::STimingView::SetEventDepthLimitMax

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.h, строка 534 · prototype

```
void UE::Insights::TimingProfiler::STimingView::SetEventDepthLimitMax(uint32 InDepthLimitMax)
```

[Разбор связанной реализации](symbols-0982.md#sym-981989)

<a id="sym-982256"></a>

## UE::Insights::TimingProfiler::STimingView::SetEventDepthLimitMin

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.h, строка 535 · prototype

```
void UE::Insights::TimingProfiler::STimingView::SetEventDepthLimitMin(uint32 InDepthLimitMin)
```

[Разбор связанной реализации](symbols-0982.md#sym-981990)

<a id="sym-982257"></a>

## UE::Insights::TimingProfiler::STimingView::CreateCpuThreadTrackColoringModeMenu

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.h, строка 537 · prototype

```
void UE::Insights::TimingProfiler::STimingView::CreateCpuThreadTrackColoringModeMenu(FMenuBuilder & MenuBuilder)
```

[Разбор связанной реализации](symbols-0982.md#sym-981991)

<a id="sym-982258"></a>

## UE::Insights::TimingProfiler::STimingView::ChooseNextCpuThreadTrackColoringMode

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.h, строка 538 · prototype

```
void UE::Insights::TimingProfiler::STimingView::ChooseNextCpuThreadTrackColoringMode()
```

[Разбор связанной реализации](symbols-0982.md#sym-981992)

<a id="sym-982259"></a>

## UE::Insights::TimingProfiler::STimingView::SetCpuThreadTrackColoringMode

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.h, строка 539 · prototype

```
void UE::Insights::TimingProfiler::STimingView::SetCpuThreadTrackColoringMode(UE::Insights::ETimingEventsColoringMode Mode)
```

[Разбор связанной реализации](symbols-0982.md#sym-981993)

<a id="sym-982260"></a>

## UE::Insights::TimingProfiler::STimingView::CheckCpuThreadTrackColoringMode

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.h, строка 540 · prototype

```
bool UE::Insights::TimingProfiler::STimingView::CheckCpuThreadTrackColoringMode(UE::Insights::ETimingEventsColoringMode Mode)
```

[Разбор связанной реализации](symbols-0982.md#sym-981994)

<a id="sym-982261"></a>

## UE::Insights::TimingProfiler::STimingView::ShowContextMenu

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.h, строка 542 · prototype

```
void UE::Insights::TimingProfiler::STimingView::ShowContextMenu(const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0982.md#sym-981876)

<a id="sym-982262"></a>

## UE::Insights::TimingProfiler::STimingView::CreateTrackLocationMenu

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.h, строка 543 · prototype

```
void UE::Insights::TimingProfiler::STimingView::CreateTrackLocationMenu(FMenuBuilder & MenuBuilder,TSharedRef<FBaseTimingTrack> Track)
```

[Разбор связанной реализации](symbols-0982.md#sym-981882)

<a id="sym-982263"></a>

## UE::Insights::TimingProfiler::STimingView::AutoScroll_OnCheckStateChanged

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.h, строка 548 · prototype

```
void UE::Insights::TimingProfiler::STimingView::AutoScroll_OnCheckStateChanged(ECheckBoxState NewRadioState)
```

[Разбор связанной реализации](symbols-0982.md#sym-981890)

<a id="sym-982264"></a>

## UE::Insights::TimingProfiler::STimingView::AutoScroll_IsChecked

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.h, строка 549 · prototype

```
ECheckBoxState UE::Insights::TimingProfiler::STimingView::AutoScroll_IsChecked() const
```

[Разбор связанной реализации](symbols-0982.md#sym-981891)

<a id="sym-982265"></a>

## UE::Insights::TimingProfiler::STimingView::SetAutoScrollFrameAlignment

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.h, строка 551 · prototype

```
void UE::Insights::TimingProfiler::STimingView::SetAutoScrollFrameAlignment(int32 FrameType)
```

[Разбор связанной реализации](symbols-0982.md#sym-981892)

<a id="sym-982266"></a>

## UE::Insights::TimingProfiler::STimingView::CompareAutoScrollFrameAlignment

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.h, строка 552 · prototype

```
bool UE::Insights::TimingProfiler::STimingView::CompareAutoScrollFrameAlignment(int32 FrameType) const
```

[Разбор связанной реализации](symbols-0982.md#sym-981893)

<a id="sym-982267"></a>

## UE::Insights::TimingProfiler::STimingView::SetAutoScrollViewportOffset

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.h, строка 554 · prototype

```
void UE::Insights::TimingProfiler::STimingView::SetAutoScrollViewportOffset(double Percent)
```

[Разбор связанной реализации](symbols-0982.md#sym-981894)

<a id="sym-982268"></a>

## UE::Insights::TimingProfiler::STimingView::CompareAutoScrollViewportOffset

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.h, строка 555 · prototype

```
bool UE::Insights::TimingProfiler::STimingView::CompareAutoScrollViewportOffset(double Percent) const
```

[Разбор связанной реализации](symbols-0982.md#sym-981895)

<a id="sym-982269"></a>

## UE::Insights::TimingProfiler::STimingView::SetAutoScrollDelay

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.h, строка 557 · prototype

```
void UE::Insights::TimingProfiler::STimingView::SetAutoScrollDelay(double Delay)
```

[Разбор связанной реализации](symbols-0982.md#sym-981896)

<a id="sym-982270"></a>

## UE::Insights::TimingProfiler::STimingView::CompareAutoScrollDelay

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.h, строка 558 · prototype

```
bool UE::Insights::TimingProfiler::STimingView::CompareAutoScrollDelay(double Delay) const
```

[Разбор связанной реализации](symbols-0982.md#sym-981897)

<a id="sym-982271"></a>

## UE::Insights::TimingProfiler::STimingView::UpdatePositionForScrollableTracks

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.h, строка 562 · prototype

```
void UE::Insights::TimingProfiler::STimingView::UpdatePositionForScrollableTracks()
```

[Разбор связанной реализации](symbols-0982.md#sym-981840)

<a id="sym-982272"></a>

## UE::Insights::TimingProfiler::STimingView::EnforceHorizontalScrollLimits

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.h, строка 564 · prototype

```
double UE::Insights::TimingProfiler::STimingView::EnforceHorizontalScrollLimits(const double InStartTime)
```

[Разбор связанной реализации](symbols-0982.md#sym-981898)

<a id="sym-982273"></a>

## UE::Insights::TimingProfiler::STimingView::EnforceVerticalScrollLimits

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.h, строка 565 · prototype

```
float UE::Insights::TimingProfiler::STimingView::EnforceVerticalScrollLimits(const float InScrollPosY)
```

[Разбор связанной реализации](symbols-0982.md#sym-981899)

<a id="sym-982274"></a>

## UE::Insights::TimingProfiler::STimingView::HorizontalScrollBar_OnUserScrolled

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.h, строка 572 · prototype

```
void UE::Insights::TimingProfiler::STimingView::HorizontalScrollBar_OnUserScrolled(float ScrollOffset)
```

[Разбор связанной реализации](symbols-0982.md#sym-981900)

Комментарий исходника

```
Called when the user scrolls the horizontal scrollbar.

@param ScrollOffset Scroll offset as a fraction between 0 and 1.
```

<a id="sym-982275"></a>

## UE::Insights::TimingProfiler::STimingView::UpdateHorizontalScrollBar

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.h, строка 573 · prototype

```
void UE::Insights::TimingProfiler::STimingView::UpdateHorizontalScrollBar()
```

[Разбор связанной реализации](symbols-0982.md#sym-981901)

<a id="sym-982276"></a>

## UE::Insights::TimingProfiler::STimingView::VerticalScrollBar_OnUserScrolled

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.h, строка 580 · prototype

```
void UE::Insights::TimingProfiler::STimingView::VerticalScrollBar_OnUserScrolled(float ScrollOffset)
```

[Разбор связанной реализации](symbols-0982.md#sym-981902)

Комментарий исходника

```
Called when the user scrolls the vertical scrollbar.

@param ScrollOffset Scroll offset as a fraction between 0 and 1.
```

<a id="sym-982277"></a>

## UE::Insights::TimingProfiler::STimingView::UpdateVerticalScrollBar

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.h, строка 581 · prototype

```
void UE::Insights::TimingProfiler::STimingView::UpdateVerticalScrollBar()
```

[Разбор связанной реализации](symbols-0982.md#sym-981903)

<a id="sym-982278"></a>

## UE::Insights::TimingProfiler::STimingView::RaiseSelectionChanging

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.h, строка 585 · prototype

```
void UE::Insights::TimingProfiler::STimingView::RaiseSelectionChanging()
```

[Разбор связанной реализации](symbols-0982.md#sym-981914)

<a id="sym-982279"></a>

## UE::Insights::TimingProfiler::STimingView::RaiseSelectionChanged

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.h, строка 586 · prototype

```
void UE::Insights::TimingProfiler::STimingView::RaiseSelectionChanged()
```

[Разбор связанной реализации](symbols-0982.md#sym-981915)

<a id="sym-982280"></a>

## UE::Insights::TimingProfiler::STimingView::RaiseTimeMarkerChanging

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.h, строка 588 · prototype

```
void UE::Insights::TimingProfiler::STimingView::RaiseTimeMarkerChanging(TSharedRef<FTimeMarker> InTimeMarker)
```

[Разбор связанной реализации](symbols-0982.md#sym-981916)

<a id="sym-982281"></a>

## UE::Insights::TimingProfiler::STimingView::RaiseTimeMarkerChanged

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.h, строка 589 · prototype

```
void UE::Insights::TimingProfiler::STimingView::RaiseTimeMarkerChanged(TSharedRef<FTimeMarker> InTimeMarker)
```

[Разбор связанной реализации](symbols-0982.md#sym-981917)

<a id="sym-982282"></a>

## UE::Insights::TimingProfiler::STimingView::UpdateHoveredTimingEvent

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.h, строка 591 · prototype

```
void UE::Insights::TimingProfiler::STimingView::UpdateHoveredTimingEvent(float InMousePosX,float InMousePosY)
```

[Разбор связанной реализации](symbols-0982.md#sym-981927)

<a id="sym-982283"></a>

## UE::Insights::TimingProfiler::STimingView::OnSelectedTimingEventChanged

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.h, строка 593 · prototype

```
void UE::Insights::TimingProfiler::STimingView::OnSelectedTimingEventChanged()
```

[Разбор связанной реализации](symbols-0982.md#sym-981928)

<a id="sym-982284"></a>

## UE::Insights::TimingProfiler::STimingView::SelectHoveredTimingTrack

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.h, строка 595 · prototype

```
void UE::Insights::TimingProfiler::STimingView::SelectHoveredTimingTrack()
```

[Разбор связанной реализации](symbols-0982.md#sym-981929)

<a id="sym-982285"></a>

## UE::Insights::TimingProfiler::STimingView::SelectHoveredTimingEvent

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.h, строка 596 · prototype

```
void UE::Insights::TimingProfiler::STimingView::SelectHoveredTimingEvent()
```

[Разбор связанной реализации](symbols-0982.md#sym-981930)

<a id="sym-982286"></a>

## UE::Insights::TimingProfiler::STimingView::SelectLeftTimingEvent

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.h, строка 598 · prototype

```
void UE::Insights::TimingProfiler::STimingView::SelectLeftTimingEvent()
```

[Разбор связанной реализации](symbols-0982.md#sym-981934)

<a id="sym-982287"></a>

## UE::Insights::TimingProfiler::STimingView::SelectRightTimingEvent

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.h, строка 599 · prototype

```
void UE::Insights::TimingProfiler::STimingView::SelectRightTimingEvent()
```

[Разбор связанной реализации](symbols-0982.md#sym-981936)

<a id="sym-982288"></a>

## UE::Insights::TimingProfiler::STimingView::SelectUpTimingEvent

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.h, строка 600 · prototype

```
void UE::Insights::TimingProfiler::STimingView::SelectUpTimingEvent()
```

[Разбор связанной реализации](symbols-0982.md#sym-981938)

<a id="sym-982289"></a>

## UE::Insights::TimingProfiler::STimingView::SelectDownTimingEvent

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.h, строка 601 · prototype

```
void UE::Insights::TimingProfiler::STimingView::SelectDownTimingEvent()
```

[Разбор связанной реализации](symbols-0982.md#sym-981940)

<a id="sym-982290"></a>

## UE::Insights::TimingProfiler::STimingView::FrameSelection

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.h, строка 603 · prototype

```
void UE::Insights::TimingProfiler::STimingView::FrameSelection()
```

[Разбор связанной реализации](symbols-0982.md#sym-981943)

<a id="sym-982291"></a>

## UE::Insights::TimingProfiler::STimingView::GetExtenders

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.h, строка 606 · prototype

```
TArray<UE::Insights::Timing::ITimingViewExtender * > UE::Insights::TimingProfiler::STimingView::GetExtenders() const
```

Комментарий исходника

```
Get all the plugin extenders we care about
```

<a id="sym-982292"></a>

## UE::Insights::TimingProfiler::STimingView::GetOldExtenders

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.h, строка 609 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS TArray<::Insights::ITimingViewExtender * > UE::Insights::TimingProfiler::STimingView::GetOldExtenders() const
```

[Разбор связанной реализации](symbols-0983.md#sym-982017)

<a id="sym-982293"></a>

## UE::Insights::TimingProfiler::STimingView::AllowTracksToProcessOnMouseButtonDown

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.h, строка 613 · prototype

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS FReply UE::Insights::TimingProfiler::STimingView::AllowTracksToProcessOnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0982.md#sym-981859)

<a id="sym-982294"></a>

## UE::Insights::TimingProfiler::STimingView::AllowTracksToProcessOnMouseButtonUp

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.h, строка 614 · prototype

```
FReply UE::Insights::TimingProfiler::STimingView::AllowTracksToProcessOnMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0982.md#sym-981861)

<a id="sym-982295"></a>

## UE::Insights::TimingProfiler::STimingView::AllowTracksToProcessOnMouseButtonDoubleClick

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.h, строка 615 · prototype

```
FReply UE::Insights::TimingProfiler::STimingView::AllowTracksToProcessOnMouseButtonDoubleClick(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0982.md#sym-981863)

<a id="sym-982296"></a>

## UE::Insights::TimingProfiler::STimingView::SetTrackPosY

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.h, строка 617 · prototype

```
void UE::Insights::TimingProfiler::STimingView::SetTrackPosY(FBaseTimingTrack & Track,float TrackPosY) const
```

[Разбор связанной реализации](symbols-0982.md#sym-981841)

<a id="sym-982297"></a>

## UE::Insights::TimingProfiler::STimingView::FindFirstEvent

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.h, строка 619 · prototype

```
void UE::Insights::TimingProfiler::STimingView::FindFirstEvent(bool bUseCustomFilter)
```

[Разбор связанной реализации](symbols-0983.md#sym-982019)

<a id="sym-982298"></a>

## UE::Insights::TimingProfiler::STimingView::FindPrevEvent

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.h, строка 620 · prototype

```
void UE::Insights::TimingProfiler::STimingView::FindPrevEvent(bool bUseCustomFilter)
```

[Разбор связанной реализации](symbols-0983.md#sym-982020)

<a id="sym-982299"></a>

## UE::Insights::TimingProfiler::STimingView::FindNextEvent

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.h, строка 621 · prototype

```
void UE::Insights::TimingProfiler::STimingView::FindNextEvent(bool bUseCustomFilter)
```

[Разбор связанной реализации](symbols-0983.md#sym-982023)

<a id="sym-982300"></a>

## UE::Insights::TimingProfiler::STimingView::FindLastEvent

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.h, строка 622 · prototype

```
void UE::Insights::TimingProfiler::STimingView::FindLastEvent(bool bUseCustomFilter)
```

[Разбор связанной реализации](symbols-0983.md#sym-982026)

<a id="sym-982301"></a>

## UE::Insights::TimingProfiler::STimingView::FindMaxEvent

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.h, строка 623 · prototype

```
void UE::Insights::TimingProfiler::STimingView::FindMaxEvent()
```

[Разбор связанной реализации](symbols-0983.md#sym-982027)

<a id="sym-982302"></a>

## UE::Insights::TimingProfiler::STimingView::FindMinEvent

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.h, строка 624 · prototype

```
void UE::Insights::TimingProfiler::STimingView::FindMinEvent()
```

[Разбор связанной реализации](symbols-0983.md#sym-982031)

<a id="sym-982303"></a>

## UE::Insights::TimingProfiler::STimingView::PostFindEvent

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.h, строка 625 · prototype

```
void UE::Insights::TimingProfiler::STimingView::PostFindEvent(TSharedPtr<const ITimingEvent> BestMatchEvent)
```

[Разбор связанной реализации](symbols-0983.md#sym-982035)

<a id="sym-982304"></a>

## UE::Insights::TimingProfiler::STimingView::FindPriorityTrack

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.h, строка 626 · prototype

```
TSharedPtr<const FBaseTimingTrack> UE::Insights::TimingProfiler::STimingView::FindPriorityTrack(FFilterConfiguratorNode & Node)
```

[Разбор связанной реализации](symbols-0983.md#sym-982036)

<a id="sym-982305"></a>

## UE::Insights::TimingProfiler::STimingView::FilterAllTracks

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.h, строка 627 · prototype

```
void UE::Insights::TimingProfiler::STimingView::FilterAllTracks()
```

[Разбор связанной реализации](symbols-0983.md#sym-982037)

<a id="sym-982306"></a>

## UE::Insights::TimingProfiler::STimingView::ClearFilters

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.h, строка 628 · prototype

```
void UE::Insights::TimingProfiler::STimingView::ClearFilters()
```

[Разбор связанной реализации](symbols-0983.md#sym-982038)

<a id="sym-982307"></a>

## UE::Insights::TimingProfiler::STimingView::SpawnQuickFindTab

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.h, строка 630 · prototype

```
TSharedRef<SDockTab> UE::Insights::TimingProfiler::STimingView::SpawnQuickFindTab(const FSpawnTabArgs & Args)
```

[Разбор связанной реализации](symbols-0983.md#sym-982008)

<a id="sym-982308"></a>

## UE::Insights::TimingProfiler::STimingView::PopulateTrackSuggestionList

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.h, строка 631 · prototype

```
void UE::Insights::TimingProfiler::STimingView::PopulateTrackSuggestionList(const FString & Text,TArray<FString> & OutSuggestions)
```

[Разбор связанной реализации](symbols-0983.md#sym-982039)

<a id="sym-982309"></a>

## UE::Insights::TimingProfiler::STimingView::PopulateTimerNameSuggestionList

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.h, строка 632 · prototype

```
void UE::Insights::TimingProfiler::STimingView::PopulateTimerNameSuggestionList(const FString & Text,TArray<FString> & OutSuggestions)
```

[Разбор связанной реализации](symbols-0983.md#sym-982040)

<a id="sym-982310"></a>

## UE::Insights::TimingProfiler::STimingView::PopulateRegionNameSuggestionList

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.h, строка 633 · prototype

```
void UE::Insights::TimingProfiler::STimingView::PopulateRegionNameSuggestionList(const FString & Text,TArray<FString> & OutSuggestions)
```

[Разбор связанной реализации](symbols-0983.md#sym-982041)

<a id="sym-982311"></a>

## UE::Insights::TimingProfiler::STimingView::PopulateRegionCategorySuggestionList

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.h, строка 634 · prototype

```
void UE::Insights::TimingProfiler::STimingView::PopulateRegionCategorySuggestionList(const FString & Text,TArray<FString> & OutSuggestions)
```

[Разбор связанной реализации](symbols-0983.md#sym-982043)

<a id="sym-982312"></a>

## UE::Insights::TimingProfiler::STimingView::EnumerateFilteredTracks

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.h, строка 637 · prototype

```
void UE::Insights::TimingProfiler::STimingView::EnumerateFilteredTracks(TSharedPtr<UE::Insights::FFilterConfigurator> FilterConfigurator,TSharedPtr<const FBaseTimingTrack> PriorityTrack,EnumerateFilteredTracksCallback Callback)
```

[Разбор связанной реализации](symbols-0983.md#sym-982054)

<a id="sym-982313"></a>

## UE::Insights::TimingProfiler::STimingView::GetFrameTypeToSnapTo

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.h, строка 639 · prototype

```
ETraceFrameType UE::Insights::TimingProfiler::STimingView::GetFrameTypeToSnapTo()
```

[Разбор связанной реализации](symbols-0983.md#sym-982055)

<a id="sym-982314"></a>

## UE::Insights::TimingProfiler::STimingView::UpdateFilters

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.h, строка 644 · prototype

```
void UE::Insights::TimingProfiler::STimingView::UpdateFilters()
```

[Разбор связанной реализации](symbols-0983.md#sym-982061)

Комментарий исходника

```
The FilterConfigurator needs to be updated so that custom filters work correctly when analysis is still running
and the timer list can change.
```

<a id="sym-982315"></a>

## UE::Insights::TimingProfiler::STimingView::IsInTimingProfiler

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.h, строка 646 · prototype

```
bool UE::Insights::TimingProfiler::STimingView::IsInTimingProfiler() const
```

[Разбор связанной реализации](symbols-0983.md#sym-982062)

<a id="sym-982316"></a>

## UE::Insights::TimingProfiler::STimingView::GetTimersView

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.h, строка 647 · prototype

```
TSharedPtr<STimersView> UE::Insights::TimingProfiler::STimingView::GetTimersView() const
```

[Разбор связанной реализации](symbols-0983.md#sym-982063)

<a id="sym-982317"></a>

## UE::Insights::TimingProfiler::STimingView::GetLogView

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingView.h, строка 648 · prototype

```
TSharedPtr<SLogView> UE::Insights::TimingProfiler::STimingView::GetLogView() const
```

[Разбор связанной реализации](symbols-0983.md#sym-982064)

<a id="sym-982318"></a>

## STimingViewTrackListEntry::SLATE_BEGIN_ARGS

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingViewTrackList.cpp, строка 28 · function

```
STimingViewTrackListEntry::SLATE_BEGIN_ARGS(STimingViewTrackListEntry)
```

AST · строки 28–28

```
28 Пустое тело функции.
```

<a id="sym-982319"></a>

## STimingViewTrackListEntry::SLATE_ARGUMENT

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingViewTrackList.cpp, строка 30 · function

```
STimingViewTrackListEntry::SLATE_ARGUMENT(TSharedPtr<UE::Insights::TimingProfiler::STimingView>,TimingView)
```

Границы Ctags · строки 30–46

```
40 Записывает в TimingView значение InArgs._TimingView
41 Записывает в TrackLocation значение InArgs._TrackLocation
42 Записывает в Track значение InArgs._Track
43 Записывает в SearchText значение InArgs._SearchText
45 Вызывает STableRow<TSharedPtr<FBaseTimingTrack>>::Construct(STableRow<TSharedPtr<FBaseTimingTrack>>::FArguments(), InOwnerTable)
```

<a id="sym-982320"></a>

## STimingViewTrackListEntry::ConstructChildren

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingViewTrackList.cpp, строка 48 · function

```
void STimingViewTrackListEntry::ConstructChildren(ETableViewMode::Type InOwnerTableMode,const TAttribute<FMargin> & InPadding,const TSharedRef<SWidget> & InContent)
```

AST · строки 48–92

```
50 Операция — ChildSlot [ //SNew(SHorizontalBox) //+ SHorizontalBox::Slot() //.AutoWidth() //.Padding(2.0f) //.HAlign(HAlign_Center) //.VAlign(VAlign_Center) //[ SNew(SCheckBox) .IsChecked_Lambda([this](){ return Track.Pin()->IsVisible() ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; }) .OnCheckStateChanged_Lambda([this](ECheckBoxState InCheckBoxState) { Track.Pin()->SetVisibilityFlag(InCheckBoxState == ECheckBoxState::Checked); Track.Pin()->SetDirtyFlag(); TimingView.Pin()->HandleTrackVisibilityChanged(); }) .Content() [ SNew(STextBlock) .Text(FText::FromString(Track.Pin()->GetName())) .HighlightText(SearchText) ] //] //+ SHorizontalBox::Slot() //.FillWidth(1.0f) //.Padding(2.0f) //.HAlign(HAlign_Right) //.VAlign(VAlign_Center) //[ // SNew(SBox) // .HAlign(HAlign_Center) // .VAlign(VAlign_Center) // .WidthOverride(12.0f) // .HeightOverride(12.0f) // [ // SNew(SImage) // .ColorAndOpacity_Lambda([this]() { return FSlateColor(GraphSeries.Pin()->GetColor()); }) // .Image(FAppStyle::Get().GetBrush("Icons.Circle")) // ] //] ]
```

<a id="sym-982321"></a>

## STimingViewTrackListEntry::ConstructChildren::__anon1375d1010102

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingViewTrackList.cpp, строка 60 · function

```
STimingViewTrackListEntry::ConstructChildren::__anon1375d1010102()
```

Лямбда AST · строки 60–60

```
60 Захват лямбды — [this]
60 Возвращает Track.Pin()->IsVisible() ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-982322"></a>

## STimingViewTrackListEntry::ConstructChildren::__anon1375d1010202

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingViewTrackList.cpp, строка 62 · function

```
STimingViewTrackListEntry::ConstructChildren::__anon1375d1010202(ECheckBoxState InCheckBoxState)
```

Лямбда AST · строки 62–66

```
61 Захват лямбды — [this]
63 Вызывает Track.Pin()->SetVisibilityFlag(InCheckBoxState == ECheckBoxState::Checked)
64 Вызывает Track.Pin()->SetDirtyFlag()
65 Вызывает TimingView.Pin()->HandleTrackVisibilityChanged()
```

<a id="sym-982323"></a>

## STimingViewTrackList::Construct

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingViewTrackList.cpp, строка 111 · function

```
void STimingViewTrackList::Construct(const FArguments & InArgs,const TSharedRef<UE::Insights::TimingProfiler::STimingView> & InTimingView,ETimingTrackLocation InTrackLocation)
```

AST · строки 111–193

```
113 Записывает в TimingView значение InTimingView
114 Записывает в TrackLocation значение InTrackLocation
116 Записывает в FilteredTracks значение InTimingView->GetTrackList(TrackLocation)
118 Записывает в ListView значение SNew(SListView<TSharedPtr<FBaseTimingTrack>>) .IsFocusable(true) .SelectionMode(ESelectionMode::None) .ListItemsSource(&FilteredTracks) .OnGenerateRow(this, &STimingViewTrackList::OnGenerateRow)
124 Операция — ChildSlot [ SNew(SVerticalBox) +SVerticalBox::Slot() .AutoHeight() [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() .Padding(2.0f, 0.0f, 0.0f, 0.0f) [ // Checkbox for bulk operations SNew(SCheckBox) .IsChecked_Lambda([this]() { int32 NumVisible = 0; for (TSharedPtr<FBaseTimingTrack> Track : FilteredTracks) { if (Track->IsVisible()) { NumVisible++; } } if (NumVisible == 0) { return ECheckBoxState::Unchecked; } else if (NumVisible == FilteredTracks.Num()) { return ECheckBoxState::Checked; } return ECheckBoxState::Undetermined; }) .OnCheckStateChanged_Lambda([this](ECheckBoxState InCheckBoxState) { const bool bVisible = InCheckBoxState != ECheckBoxState::Unchecked; for (TSharedPtr<FBaseTimingTrack> Track : FilteredTracks) { Track->SetVisibilityFlag(bVisible); Track->SetDirtyFlag(); } TimingView.Pin()->HandleTrackVisibilityChanged(); }) ] + SHorizontalBox::Slot() .Padding(FMargin(0.0f, 0.0f, 4.0f, 0.0f)) .FillWidth(1.0f) [ // Search box allows for filtering SAssignNew(SearchBox, SSearchBox) .OnTextChanged_Lambda([this](const FText& InText){ SearchText = InText; RefreshFilter(); }) ] ] + SVerticalBox::Slot() .Padding(FMargin(2.0f, 0.0f)) .FillHeight(1.0f) [ SNew(SScrollBorder, ListView.ToSharedRef()) [ ListView.ToSharedRef() ] ] ]
191 Вызывает FSlateApplication::Get().SetKeyboardFocus(SearchBox)
192 Вызывает FSlateApplication::Get().SetUserFocus(0, SearchBox)
```

<a id="sym-982324"></a>

## STimingViewTrackList::Construct::__anon1375d1010302

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingViewTrackList.cpp, строка 138 · function

```
STimingViewTrackList::Construct::__anon1375d1010302()
```

Лямбда AST · строки 138–158

```
137 Захват лямбды — [this]
139 Объявляет — int32 NumVisible = 0;
140 Перебор — for (TSharedPtr<FBaseTimingTrack> Track : FilteredTracks)
142   Если (Track->IsVisible())
144     Операция — NumVisible++
148 Если (NumVisible == 0)
150   Возвращает ECheckBoxState::Unchecked
152 Иначе
152   Если (NumVisible == FilteredTracks.Num())
154     Возвращает ECheckBoxState::Checked
157 Возвращает ECheckBoxState::Undetermined
```

<a id="sym-982325"></a>

## STimingViewTrackList::Construct::__anon1375d1010402

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingViewTrackList.cpp, строка 160 · function

```
STimingViewTrackList::Construct::__anon1375d1010402(ECheckBoxState InCheckBoxState)
```

Лямбда AST · строки 160–168

```
159 Захват лямбды — [this]
161 Объявляет — const bool bVisible = InCheckBoxState != ECheckBoxState::Unchecked;
162 Перебор — for (TSharedPtr<FBaseTimingTrack> Track : FilteredTracks)
164   Вызывает Track->SetVisibilityFlag(bVisible)
165   Вызывает Track->SetDirtyFlag()
167 Вызывает TimingView.Pin()->HandleTrackVisibilityChanged()
```

<a id="sym-982326"></a>

## STimingViewTrackList::Construct::__anon1375d1010502

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingViewTrackList.cpp, строка 176 · function

```
STimingViewTrackList::Construct::__anon1375d1010502(const FText& InText)
```

Лямбда AST · строки 176–176

```
176 Захват лямбды — [this]
176 Записывает в SearchText значение InText
176 Вызывает RefreshFilter()
```

<a id="sym-982327"></a>

## STimingViewTrackList::OnGenerateRow

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingViewTrackList.cpp, строка 197 · function

```
TSharedRef<ITableRow> STimingViewTrackList::OnGenerateRow(TSharedPtr<FBaseTimingTrack> Item,const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 197–204

```
199 Возвращает SNew(STimingViewTrackListEntry, OwnerTable) .TimingView(TimingView.Pin()) .TrackLocation(TrackLocation) .Track(Item) .SearchText_Lambda([this](){ return SearchText; })
```

<a id="sym-982328"></a>

## STimingViewTrackList::OnGenerateRow::__anon1375d1010602

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingViewTrackList.cpp, строка 203 · function

```
STimingViewTrackList::OnGenerateRow::__anon1375d1010602()
```

Лямбда AST · строки 203–203

```
203 Захват лямбды — [this]
203 Возвращает SearchText
```

<a id="sym-982329"></a>

## STimingViewTrackList::RefreshFilter

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingViewTrackList.cpp, строка 208 · function

```
void STimingViewTrackList::RefreshFilter()
```

AST · строки 208–221

```
210 Вызывает FilteredTracks.Reset()
212 Перебор — for (TSharedPtr<FBaseTimingTrack> Track : TimingView.Pin()->GetTrackList(TrackLocation))
214   Если (SearchText.IsEmpty() || Track->GetName().Contains(SearchText.ToString()))
216     Вызывает FilteredTracks.Add(Track)
220 Вызывает ListView->RequestListRefresh()
```

<a id="sym-982330"></a>

## STimingViewTrackList::SLATE_BEGIN_ARGS

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingViewTrackList.h, строка 19 · function

```
STimingViewTrackList::SLATE_BEGIN_ARGS(STimingViewTrackList)
```

AST · строки 19–19

```
19 Пустое тело функции.
```

<a id="sym-982331"></a>

## STimingViewTrackList::SLATE_END_ARGS

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingViewTrackList.h, строка 21 · prototype

```
STimingViewTrackList::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-982332"></a>

## STimingViewTrackList::OnGenerateRow

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingViewTrackList.h, строка 27 · prototype

```
TSharedRef<ITableRow> STimingViewTrackList::OnGenerateRow(TSharedPtr<FBaseTimingTrack> Item,const TSharedRef<STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-0983.md#sym-982327)

Комментарий исходника

```
Generate a row for the list
```

<a id="sym-982333"></a>

## STimingViewTrackList::RefreshFilter

Source/Developer/TraceInsights/Private/Insights/Widgets/STimingViewTrackList.h, строка 30 · prototype

```
void STimingViewTrackList::RefreshFilter()
```

[Разбор связанной реализации](symbols-0983.md#sym-982329)

Комментарий исходника

```
Refresh the list as the filter has changed
```

<a id="sym-982334"></a>

## UE::Insights::ColorMapViridis

Source/Developer/TraceInsights/Public/Insights/Common/ColorMapUtils.h, строка 16 · function

```
FLinearColor UE::Insights::ColorMapViridis(float T)
```

AST · строки 16–35

```
18 Записывает в T значение FMath::Clamp(T, 0.0f, 1.0f)
21 Объявляет — static constexpr FLinearColor Colors[] = { FLinearColor(FColor( 68, 1, 84)), FLinearColor(FColor( 59, 82, 139)), FLinearColor(FColor( 33, 145, 140)), FLinearColor(FColor( 94, 201, 98)), FLinearColor(FColor(253, 231, 37)) };
29 Объявляет — constexpr int32 NumColors = UE_ARRAY_COUNT(Colors);
30 Объявляет — const float ScaledT = T * (NumColors - 1);
31 Объявляет — const int32 Index = FMath::Min(FMath::FloorToInt(ScaledT), NumColors - 2);
32 Объявляет — const float Fraction = ScaledT - Index;
34 Возвращает FMath::Lerp(Colors[Index], Colors[Index + 1], Fraction)
```

<a id="sym-982335"></a>

## UE::Insights::ColorMapInferno

Source/Developer/TraceInsights/Public/Insights/Common/ColorMapUtils.h, строка 37 · function

```
FLinearColor UE::Insights::ColorMapInferno(float T)
```

AST · строки 37–60

```
39 Записывает в T значение FMath::Clamp(T, 0.0f, 1.0f)
42 Объявляет — static constexpr FLinearColor Colors[] = { FLinearColor(FColor( 0, 0, 4)), FLinearColor(FColor( 33, 12, 74)), FLinearColor(FColor(163, 44, 97)), FLinearColor(FColor(230, 93, 47)), FLinearColor(FColor(249, 141, 10)), FLinearColor(FColor(251, 157, 7)), FLinearColor(FColor(252, 172, 17)), FLinearColor(FColor(250, 196, 42)), FLinearColor(FColor(252, 255, 165)) };
54 Объявляет — constexpr int32 NumColors = UE_ARRAY_COUNT(Colors);
55 Объявляет — const float ScaledT = T * (NumColors - 1);
56 Объявляет — const int32 Index = FMath::Min(FMath::FloorToInt(ScaledT), NumColors - 2);
57 Объявляет — const float Fraction = ScaledT - Index;
59 Возвращает FMath::Lerp(Colors[Index], Colors[Index + 1], Fraction)
```

<a id="sym-982336"></a>

## UE::Insights::ColorMapGrayscale

Source/Developer/TraceInsights/Public/Insights/Common/ColorMapUtils.h, строка 62 · function

```
FLinearColor UE::Insights::ColorMapGrayscale(float T)
```

AST · строки 62–66

```
64 Записывает в T значение FMath::Clamp(T, 0.0f, 1.0f)
65 Возвращает FLinearColor(T, T, T, 1.0f)
```

<a id="sym-982337"></a>

## TimeUtils::FormatTimeValue

Source/Developer/TraceInsights/Public/Insights/Common/TimeUtils.h, строка 33 · function

```
FString TimeUtils::FormatTimeValue(const double Duration,const int32 NumDigits=1)
```

Возвращает результат UE::Insights::FormatTimeValue с аргументами Duration, NumDigits. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 33–33

```
33 Возвращает UE::Insights::FormatTimeValue(Duration, NumDigits)
```

<a id="sym-982338"></a>

## TimeUtils::FormatTimeAuto

Source/Developer/TraceInsights/Public/Insights/Common/TimeUtils.h, строка 36 · function

```
FString TimeUtils::FormatTimeAuto(const double Duration,const int32 NumDigits=1)
```

Возвращает результат UE::Insights::FormatTimeAuto с аргументами Duration, NumDigits. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 36–36

```
36 Возвращает UE::Insights::FormatTimeAuto(Duration, NumDigits)
```

<a id="sym-982339"></a>

## TimeUtils::FormatTimeMs

Source/Developer/TraceInsights/Public/Insights/Common/TimeUtils.h, строка 39 · function

```
FString TimeUtils::FormatTimeMs(const double Duration,const int32 NumDigits=2,bool bAddTimeUnit=false)
```

Возвращает результат UE::Insights::FormatTimeMs с аргументами Duration, NumDigits, bAddTimeUnit. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 39–39

```
39 Возвращает UE::Insights::FormatTimeMs(Duration, NumDigits, bAddTimeUnit)
```

<a id="sym-982340"></a>

## TimeUtils::FormatTime

Source/Developer/TraceInsights/Public/Insights/Common/TimeUtils.h, строка 42 · function

```
FString TimeUtils::FormatTime(const double Time,const double Precision=0.0)
```

Возвращает результат UE::Insights::FormatTime с аргументами Time, Precision. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 42–42

```
42 Возвращает UE::Insights::FormatTime(Time, Precision)
```

<a id="sym-982341"></a>

## TimeUtils::FormatTimeHMS

Source/Developer/TraceInsights/Public/Insights/Common/TimeUtils.h, строка 45 · function

```
FString TimeUtils::FormatTimeHMS(const double Time,const double Precision=0.0)
```

Возвращает результат UE::Insights::FormatTimeHMS с аргументами Time, Precision. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 45–45

```
45 Возвращает UE::Insights::FormatTimeHMS(Time, Precision)
```

<a id="sym-982342"></a>

## TimeUtils::SplitTime

Source/Developer/TraceInsights/Public/Insights/Common/TimeUtils.h, строка 48 · function

```
void TimeUtils::SplitTime(const double Time,UE::Insights::FTimeSplit & OutTimeSplit)
```

Передаёт управление UE::Insights::SplitTime с аргументами Time, OutTimeSplit. Сам вызов записан как отдельная инструкция.

AST · строки 48–48

```
48 Вызывает UE::Insights::SplitTime(Time, OutTimeSplit)
```

<a id="sym-982343"></a>

## TimeUtils::FormatTimeSplit

Source/Developer/TraceInsights/Public/Insights/Common/TimeUtils.h, строка 51 · function

```
FString TimeUtils::FormatTimeSplit(const UE::Insights::FTimeSplit & TimeSplit,const double Precision=0.0)
```

Возвращает результат UE::Insights::FormatTimeSplit с аргументами TimeSplit, Precision. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 51–51

```
51 Возвращает UE::Insights::FormatTimeSplit(TimeSplit, Precision)
```

<a id="sym-982344"></a>

## TimeUtils::FormatTimeSplit

Source/Developer/TraceInsights/Public/Insights/Common/TimeUtils.h, строка 54 · function

```
FString TimeUtils::FormatTimeSplit(const double Time,const double Precision=0.0)
```

Возвращает результат UE::Insights::FormatTimeSplit с аргументами Time, Precision. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 54–54

```
54 Возвращает UE::Insights::FormatTimeSplit(Time, Precision)
```

<a id="sym-982345"></a>

## Insights::IInsightsManager::DECLARE_MULTICAST_DELEGATE

Source/Developer/TraceInsights/Public/Insights/IInsightsManager.h, строка 20 · prototype

```
Insights::IInsightsManager::DECLARE_MULTICAST_DELEGATE(FSessionChangedEvent)
```

Явное объявление · строки 20–20

```
Объявляет многоадресный делегат. Аргументы объявления — (FSessionChangedEvent). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-982346"></a>

## Insights::IInsightsManager::GetSessionChangedEvent

Source/Developer/TraceInsights/Public/Insights/IInsightsManager.h, строка 21 · prototype

```
FSessionChangedEvent & Insights::IInsightsManager::GetSessionChangedEvent()
```

Явное объявление · строки 21–21

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-982347"></a>

## Insights::IInsightsManager::DECLARE_MULTICAST_DELEGATE

Source/Developer/TraceInsights/Public/Insights/IInsightsManager.h, строка 24 · prototype

```
Insights::IInsightsManager::DECLARE_MULTICAST_DELEGATE(FSessionAnalysisCompletedEvent)
```

Явное объявление · строки 24–24

```
Объявляет многоадресный делегат. Аргументы объявления — (FSessionAnalysisCompletedEvent). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-982348"></a>

## Insights::IInsightsManager::GetSessionAnalysisCompletedEvent

Source/Developer/TraceInsights/Public/Insights/IInsightsManager.h, строка 25 · prototype

```
FSessionAnalysisCompletedEvent & Insights::IInsightsManager::GetSessionAnalysisCompletedEvent()
```

Явное объявление · строки 25–25

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-982349"></a>

## UE::Insights::Timing::FTimingViewExtenderTickParams::FTimingViewExtenderTickParams

Source/Developer/TraceInsights/Public/Insights/ITimingViewExtender.h, строка 30 · function

```
UE::Insights::Timing::FTimingViewExtenderTickParams::FTimingViewExtenderTickParams(ITimingViewSession & InSession,const TraceServices::IAnalysisSession * InAnalysisSession)
```

AST · строки 30–33

```
31 Инициализирует — : Session(InSession) , AnalysisSession(InAnalysisSession)
33 Пустое тело функции.
```

<a id="sym-982350"></a>

## UE::Insights::Timing::ITimingViewExtender::~ITimingViewExtender

Source/Developer/TraceInsights/Public/Insights/ITimingViewExtender.h, строка 44 · prototype

```
UE::Insights::Timing::ITimingViewExtender::~ITimingViewExtender()
```

Явное объявление · строки 44–44

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-982351"></a>

## UE::Insights::Timing::ITimingViewExtender::OnBeginSession

Source/Developer/TraceInsights/Public/Insights/ITimingViewExtender.h, строка 47 · prototype

```
void UE::Insights::Timing::ITimingViewExtender::OnBeginSession(ITimingViewSession & InSession)
```

Явное объявление · строки 47–47

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-982352"></a>

## UE::Insights::Timing::ITimingViewExtender::OnEndSession

Source/Developer/TraceInsights/Public/Insights/ITimingViewExtender.h, строка 50 · prototype

```
void UE::Insights::Timing::ITimingViewExtender::OnEndSession(ITimingViewSession & InSession)
```

Явное объявление · строки 50–50

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-982353"></a>

## UE::Insights::Timing::ITimingViewExtender::Tick

Source/Developer/TraceInsights/Public/Insights/ITimingViewExtender.h, строка 54 · function

```
void UE::Insights::Timing::ITimingViewExtender::Tick(ITimingViewSession & InSession,const TraceServices::IAnalysisSession & InAnalysisSession)
```

Границы Ctags · строки 54–54

```
54 Пустое тело функции.
```

<a id="sym-982354"></a>

## UE::Insights::Timing::ITimingViewExtender::Tick

Source/Developer/TraceInsights/Public/Insights/ITimingViewExtender.h, строка 57 · function

```
void UE::Insights::Timing::ITimingViewExtender::Tick(const FTimingViewExtenderTickParams & Params)
```

Границы Ctags · строки 57–57

```
57 Пустое тело функции.
```

<a id="sym-982355"></a>

## UE::Insights::Timing::ITimingViewExtender::ExtendCpuTracksFilterMenu

Source/Developer/TraceInsights/Public/Insights/ITimingViewExtender.h, строка 60 · function

```
void UE::Insights::Timing::ITimingViewExtender::ExtendCpuTracksFilterMenu(ITimingViewSession & InSession,FMenuBuilder & InMenuBuilder)
```

AST · строки 60–60

```
60 Пустое тело функции.
```

<a id="sym-982356"></a>

## UE::Insights::Timing::ITimingViewExtender::ExtendGpuTracksFilterMenu

Source/Developer/TraceInsights/Public/Insights/ITimingViewExtender.h, строка 62 · function

```
void UE::Insights::Timing::ITimingViewExtender::ExtendGpuTracksFilterMenu(ITimingViewSession & InSession,FMenuBuilder & InMenuBuilder)
```

AST · строки 62–62

```
62 Пустое тело функции.
```

<a id="sym-982357"></a>

## UE::Insights::Timing::ITimingViewExtender::ExtendOtherTracksFilterMenu

Source/Developer/TraceInsights/Public/Insights/ITimingViewExtender.h, строка 64 · function

```
void UE::Insights::Timing::ITimingViewExtender::ExtendOtherTracksFilterMenu(ITimingViewSession & InSession,FMenuBuilder & InMenuBuilder)
```

AST · строки 64–64

```
64 Пустое тело функции.
```

<a id="sym-982358"></a>

## UE::Insights::Timing::ITimingViewExtender::ExtendFilterMenu

Source/Developer/TraceInsights/Public/Insights/ITimingViewExtender.h, строка 66 · function

```
void UE::Insights::Timing::ITimingViewExtender::ExtendFilterMenu(ITimingViewSession & InSession,FMenuBuilder & InMenuBuilder)
```

AST · строки 66–66

```
66 Пустое тело функции.
```

<a id="sym-982359"></a>

## UE::Insights::Timing::ITimingViewExtender::ExtendGlobalContextMenu

Source/Developer/TraceInsights/Public/Insights/ITimingViewExtender.h, строка 70 · function

```
bool UE::Insights::Timing::ITimingViewExtender::ExtendGlobalContextMenu(ITimingViewSession & InSession,FMenuBuilder & InMenuBuilder)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 70–70

```
70 Возвращает false
```

<a id="sym-982360"></a>

## UE::Insights::Timing::ITimingViewExtender::AddQuickFindFilters

Source/Developer/TraceInsights/Public/Insights/ITimingViewExtender.h, строка 73 · function

```
void UE::Insights::Timing::ITimingViewExtender::AddQuickFindFilters(TSharedPtr<FFilterConfigurator> FilterConfigurator)
```

AST · строки 73–73

```
73 Пустое тело функции.
```

<a id="sym-982361"></a>

## UE::Insights::Timing::ITimingViewExtender::ExtendMenuToolbars

Source/Developer/TraceInsights/Public/Insights/ITimingViewExtender.h, строка 76 · function

```
void UE::Insights::Timing::ITimingViewExtender::ExtendMenuToolbars(ITimingViewSession & InSession,FToolBarBuilder & LeftToolbar,FToolBarBuilder & RightToolbar)
```

AST · строки 76–76

```
76 Пустое тело функции.
```

<a id="sym-982362"></a>

## Insights::ITimingViewExtender::~ITimingViewExtender

Source/Developer/TraceInsights/Public/Insights/ITimingViewExtender.h, строка 93 · prototype

```
Insights::ITimingViewExtender::~ITimingViewExtender()
```

Явное объявление · строки 93–93

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-982363"></a>

## Insights::ITimingViewExtender::OnBeginSession

Source/Developer/TraceInsights/Public/Insights/ITimingViewExtender.h, строка 95 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS void Insights::ITimingViewExtender::OnBeginSession(ITimingViewSession & InSession)
```

Явное объявление · строки 95–95

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-982364"></a>

## Insights::ITimingViewExtender::OnEndSession

Source/Developer/TraceInsights/Public/Insights/ITimingViewExtender.h, строка 96 · prototype

```
void Insights::ITimingViewExtender::OnEndSession(ITimingViewSession & InSession)
```

Явное объявление · строки 96–96

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-982365"></a>

## Insights::ITimingViewExtender::Tick

Source/Developer/TraceInsights/Public/Insights/ITimingViewExtender.h, строка 97 · prototype

```
void Insights::ITimingViewExtender::Tick(ITimingViewSession & InSession,const TraceServices::IAnalysisSession & InAnalysisSession)
```

Явное объявление · строки 97–97

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-982366"></a>

## Insights::ITimingViewExtender::ExtendCpuTracksFilterMenu

Source/Developer/TraceInsights/Public/Insights/ITimingViewExtender.h, строка 98 · function

```
void Insights::ITimingViewExtender::ExtendCpuTracksFilterMenu(ITimingViewSession & InSession,FMenuBuilder & InMenuBuilder)
```

AST · строки 98–98

```
98 Пустое тело функции.
```

<a id="sym-982367"></a>

## Insights::ITimingViewExtender::ExtendGpuTracksFilterMenu

Source/Developer/TraceInsights/Public/Insights/ITimingViewExtender.h, строка 99 · function

```
void Insights::ITimingViewExtender::ExtendGpuTracksFilterMenu(ITimingViewSession & InSession,FMenuBuilder & InMenuBuilder)
```

AST · строки 99–99

```
99 Пустое тело функции.
```

<a id="sym-982368"></a>

## Insights::ITimingViewExtender::ExtendOtherTracksFilterMenu

Source/Developer/TraceInsights/Public/Insights/ITimingViewExtender.h, строка 100 · function

```
void Insights::ITimingViewExtender::ExtendOtherTracksFilterMenu(ITimingViewSession & InSession,FMenuBuilder & InMenuBuilder)
```

AST · строки 100–100

```
100 Пустое тело функции.
```

<a id="sym-982369"></a>

## Insights::ITimingViewExtender::ExtendFilterMenu

Source/Developer/TraceInsights/Public/Insights/ITimingViewExtender.h, строка 101 · function

```
void Insights::ITimingViewExtender::ExtendFilterMenu(ITimingViewSession & InSession,FMenuBuilder & InMenuBuilder)
```

AST · строки 101–101

```
101 Пустое тело функции.
```

<a id="sym-982370"></a>

## Insights::ITimingViewExtender::ExtendGlobalContextMenu

Source/Developer/TraceInsights/Public/Insights/ITimingViewExtender.h, строка 102 · function

```
bool Insights::ITimingViewExtender::ExtendGlobalContextMenu(ITimingViewSession & InSession,FMenuBuilder & InMenuBuilder)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 102–102

```
102 Возвращает false
```

<a id="sym-982371"></a>

## Insights::ITimingViewExtender::AddQuickFindFilters

Source/Developer/TraceInsights/Public/Insights/ITimingViewExtender.h, строка 103 · function

```
void Insights::ITimingViewExtender::AddQuickFindFilters(TSharedPtr<UE::Insights::FFilterConfigurator> FilterConfigurator)
```

AST · строки 103–103

```
103 Пустое тело функции.
```

<a id="sym-982372"></a>

## UE::Insights::ITimingViewExtender::~ITimingViewExtender

Source/Developer/TraceInsights/Public/Insights/ITimingViewExtender.h, строка 119 · prototype

```
UE::Insights::ITimingViewExtender::~ITimingViewExtender()
```

Явное объявление · строки 119–119

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-982373"></a>

## UE::Insights::ITimingViewExtender::OnBeginSession

Source/Developer/TraceInsights/Public/Insights/ITimingViewExtender.h, строка 121 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS void UE::Insights::ITimingViewExtender::OnBeginSession(ITimingViewSession & InSession)
```

Явное объявление · строки 121–121

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-982374"></a>

## UE::Insights::ITimingViewExtender::OnEndSession

Source/Developer/TraceInsights/Public/Insights/ITimingViewExtender.h, строка 122 · prototype

```
void UE::Insights::ITimingViewExtender::OnEndSession(ITimingViewSession & InSession)
```

Явное объявление · строки 122–122

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-982375"></a>

## UE::Insights::ITimingViewExtender::Tick

Source/Developer/TraceInsights/Public/Insights/ITimingViewExtender.h, строка 123 · prototype

```
void UE::Insights::ITimingViewExtender::Tick(ITimingViewSession & InSession,const TraceServices::IAnalysisSession & InAnalysisSession)
```

Явное объявление · строки 123–123

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-982376"></a>

## UE::Insights::ITimingViewExtender::ExtendCpuTracksFilterMenu

Source/Developer/TraceInsights/Public/Insights/ITimingViewExtender.h, строка 124 · function

```
void UE::Insights::ITimingViewExtender::ExtendCpuTracksFilterMenu(ITimingViewSession & InSession,FMenuBuilder & InMenuBuilder)
```

AST · строки 124–124

```
124 Пустое тело функции.
```

<a id="sym-982377"></a>

## UE::Insights::ITimingViewExtender::ExtendGpuTracksFilterMenu

Source/Developer/TraceInsights/Public/Insights/ITimingViewExtender.h, строка 125 · function

```
void UE::Insights::ITimingViewExtender::ExtendGpuTracksFilterMenu(ITimingViewSession & InSession,FMenuBuilder & InMenuBuilder)
```

AST · строки 125–125

```
125 Пустое тело функции.
```

<a id="sym-982378"></a>

## UE::Insights::ITimingViewExtender::ExtendOtherTracksFilterMenu

Source/Developer/TraceInsights/Public/Insights/ITimingViewExtender.h, строка 126 · function

```
void UE::Insights::ITimingViewExtender::ExtendOtherTracksFilterMenu(ITimingViewSession & InSession,FMenuBuilder & InMenuBuilder)
```

AST · строки 126–126

```
126 Пустое тело функции.
```

<a id="sym-982379"></a>

## UE::Insights::ITimingViewExtender::ExtendFilterMenu

Source/Developer/TraceInsights/Public/Insights/ITimingViewExtender.h, строка 127 · function

```
void UE::Insights::ITimingViewExtender::ExtendFilterMenu(ITimingViewSession & InSession,FMenuBuilder & InMenuBuilder)
```

AST · строки 127–127

```
127 Пустое тело функции.
```

<a id="sym-982380"></a>

## UE::Insights::ITimingViewExtender::ExtendGlobalContextMenu

Source/Developer/TraceInsights/Public/Insights/ITimingViewExtender.h, строка 128 · function

```
bool UE::Insights::ITimingViewExtender::ExtendGlobalContextMenu(ITimingViewSession & InSession,FMenuBuilder & InMenuBuilder)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 128–128

```
128 Возвращает false
```

<a id="sym-982381"></a>

## UE::Insights::ITimingViewExtender::AddQuickFindFilters

Source/Developer/TraceInsights/Public/Insights/ITimingViewExtender.h, строка 129 · function

```
void UE::Insights::ITimingViewExtender::AddQuickFindFilters(TSharedPtr<UE::Insights::FFilterConfigurator> FilterConfigurator)
```

AST · строки 129–129

```
129 Пустое тело функции.
```

<a id="sym-982382"></a>

## UE::Insights::Timing::ENUM_CLASS_FLAGS

Source/Developer/TraceInsights/Public/Insights/ITimingViewSession.h, строка 44 · prototype

```
UE::Insights::Timing::ENUM_CLASS_FLAGS(ETimeChangedFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-982383"></a>

## UE::Insights::Timing::ITimeMarker::~ITimeMarker

Source/Developer/TraceInsights/Public/Insights/ITimingViewSession.h, строка 51 · prototype

```
UE::Insights::Timing::ITimeMarker::~ITimeMarker()
```

Явное объявление · строки 51–51

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-982384"></a>

## UE::Insights::Timing::ITimeMarker::GetTime

Source/Developer/TraceInsights/Public/Insights/ITimingViewSession.h, строка 53 · prototype

```
double UE::Insights::Timing::ITimeMarker::GetTime() const
```

Явное объявление · строки 53–53

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-982385"></a>

## UE::Insights::Timing::ITimeMarker::SetTime

Source/Developer/TraceInsights/Public/Insights/ITimingViewSession.h, строка 54 · prototype

```
void UE::Insights::Timing::ITimeMarker::SetTime(const double InTime)
```

Явное объявление · строки 54–54

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-982386"></a>

## UE::Insights::Timing::DECLARE_MULTICAST_DELEGATE_ThreeParams

Source/Developer/TraceInsights/Public/Insights/ITimingViewSession.h, строка 60 · prototype

```
UE::Insights::Timing::DECLARE_MULTICAST_DELEGATE_ThreeParams(FSelectionChangedDelegate,ETimeChangedFlags,double,double)
```

Явное объявление · строки 60–60

```
Объявляет многоадресный делегат. Аргументы объявления — (FSelectionChangedDelegate,ETimeChangedFlags,double,double). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:67  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type))
```

<a id="sym-982387"></a>

## UE::Insights::Timing::DECLARE_MULTICAST_DELEGATE_TwoParams

Source/Developer/TraceInsights/Public/Insights/ITimingViewSession.h, строка 63 · prototype

```
UE::Insights::Timing::DECLARE_MULTICAST_DELEGATE_TwoParams(FTimeMarkerChangedDelegate,ETimeChangedFlags,double)
```

Явное объявление · строки 63–63

```
Объявляет многоадресный делегат. Аргументы объявления — (FTimeMarkerChangedDelegate,ETimeChangedFlags,double). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-982388"></a>

## UE::Insights::Timing::DECLARE_MULTICAST_DELEGATE_TwoParams

Source/Developer/TraceInsights/Public/Insights/ITimingViewSession.h, строка 66 · prototype

```
UE::Insights::Timing::DECLARE_MULTICAST_DELEGATE_TwoParams(FCustomTimeMarkerChangedDelegate,ETimeChangedFlags,TSharedRef<ITimeMarker>)
```

Явное объявление · строки 66–66

```
Объявляет многоадресный делегат. Аргументы объявления — (FCustomTimeMarkerChangedDelegate,ETimeChangedFlags,TSharedRef<ITimeMarker>). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-982389"></a>

## UE::Insights::Timing::DECLARE_MULTICAST_DELEGATE_OneParam

Source/Developer/TraceInsights/Public/Insights/ITimingViewSession.h, строка 69 · prototype

```
UE::Insights::Timing::DECLARE_MULTICAST_DELEGATE_OneParam(FHoveredTrackChangedDelegate,const TSharedPtr<FBaseTimingTrack>)
```

Явное объявление · строки 69–69

```
Объявляет многоадресный делегат. Аргументы объявления — (FHoveredTrackChangedDelegate,const TSharedPtr<FBaseTimingTrack>). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-982390"></a>

## UE::Insights::Timing::DECLARE_MULTICAST_DELEGATE_OneParam

Source/Developer/TraceInsights/Public/Insights/ITimingViewSession.h, строка 72 · prototype

```
UE::Insights::Timing::DECLARE_MULTICAST_DELEGATE_OneParam(FHoveredEventChangedDelegate,const TSharedPtr<const ITimingEvent>)
```

Явное объявление · строки 72–72

```
Объявляет многоадресный делегат. Аргументы объявления — (FHoveredEventChangedDelegate,const TSharedPtr<const ITimingEvent>). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-982391"></a>

## UE::Insights::Timing::DECLARE_MULTICAST_DELEGATE_OneParam

Source/Developer/TraceInsights/Public/Insights/ITimingViewSession.h, строка 75 · prototype

```
UE::Insights::Timing::DECLARE_MULTICAST_DELEGATE_OneParam(FSelectedTrackChangedDelegate,const TSharedPtr<FBaseTimingTrack>)
```

Явное объявление · строки 75–75

```
Объявляет многоадресный делегат. Аргументы объявления — (FSelectedTrackChangedDelegate,const TSharedPtr<FBaseTimingTrack>). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-982392"></a>

## UE::Insights::Timing::DECLARE_MULTICAST_DELEGATE_OneParam

Source/Developer/TraceInsights/Public/Insights/ITimingViewSession.h, строка 78 · prototype

```
UE::Insights::Timing::DECLARE_MULTICAST_DELEGATE_OneParam(FSelectedEventChangedDelegate,const TSharedPtr<const ITimingEvent>)
```

Явное объявление · строки 78–78

```
Объявляет многоадресный делегат. Аргументы объявления — (FSelectedEventChangedDelegate,const TSharedPtr<const ITimingEvent>). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-982393"></a>

## UE::Insights::Timing::DECLARE_MULTICAST_DELEGATE

Source/Developer/TraceInsights/Public/Insights/ITimingViewSession.h, строка 81 · prototype

```
UE::Insights::Timing::DECLARE_MULTICAST_DELEGATE(FTrackVisibilityChangedDelegate)
```

Явное объявление · строки 81–81

```
Объявляет многоадресный делегат. Аргументы объявления — (FTrackVisibilityChangedDelegate). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-982394"></a>

## UE::Insights::Timing::DECLARE_MULTICAST_DELEGATE_OneParam

Source/Developer/TraceInsights/Public/Insights/ITimingViewSession.h, строка 84 · prototype

```
UE::Insights::Timing::DECLARE_MULTICAST_DELEGATE_OneParam(FTrackAddedDelegate,const TSharedPtr<const FBaseTimingTrack>)
```

Явное объявление · строки 84–84

```
Объявляет многоадресный делегат. Аргументы объявления — (FTrackAddedDelegate,const TSharedPtr<const FBaseTimingTrack>). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-982395"></a>

## UE::Insights::Timing::DECLARE_MULTICAST_DELEGATE_OneParam

Source/Developer/TraceInsights/Public/Insights/ITimingViewSession.h, строка 87 · prototype

```
UE::Insights::Timing::DECLARE_MULTICAST_DELEGATE_OneParam(FTrackRemovedDelegate,const TSharedPtr<const FBaseTimingTrack>)
```

Явное объявление · строки 87–87

```
Объявляет многоадресный делегат. Аргументы объявления — (FTrackRemovedDelegate,const TSharedPtr<const FBaseTimingTrack>). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-982396"></a>

## UE::Insights::Timing::ITimingViewSession::~ITimingViewSession

Source/Developer/TraceInsights/Public/Insights/ITimingViewSession.h, строка 95 · prototype

```
UE::Insights::Timing::ITimingViewSession::~ITimingViewSession()
```

Явное объявление · строки 95–95

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-982397"></a>

## UE::Insights::Timing::ITimingViewSession::GetName

Source/Developer/TraceInsights/Public/Insights/ITimingViewSession.h, строка 98 · prototype

```
const FName & UE::Insights::Timing::ITimingViewSession::GetName() const
```

Явное объявление · строки 98–98

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-982398"></a>

## UE::Insights::Timing::ITimingViewSession::AddTopDockedTrack

Source/Developer/TraceInsights/Public/Insights/ITimingViewSession.h, строка 101 · prototype

```
void UE::Insights::Timing::ITimingViewSession::AddTopDockedTrack(TSharedPtr<FBaseTimingTrack> Track)
```

Явное объявление · строки 101–101

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-982399"></a>

## UE::Insights::Timing::ITimingViewSession::RemoveTopDockedTrack

Source/Developer/TraceInsights/Public/Insights/ITimingViewSession.h, строка 103 · prototype

```
bool UE::Insights::Timing::ITimingViewSession::RemoveTopDockedTrack(TSharedPtr<FBaseTimingTrack> Track)
```

Явное объявление · строки 103–103

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-982400"></a>

## UE::Insights::Timing::ITimingViewSession::AddBottomDockedTrack

Source/Developer/TraceInsights/Public/Insights/ITimingViewSession.h, строка 106 · prototype

```
void UE::Insights::Timing::ITimingViewSession::AddBottomDockedTrack(TSharedPtr<FBaseTimingTrack> Track)
```

Явное объявление · строки 106–106

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-982401"></a>

## UE::Insights::Timing::ITimingViewSession::RemoveBottomDockedTrack

Source/Developer/TraceInsights/Public/Insights/ITimingViewSession.h, строка 108 · prototype

```
bool UE::Insights::Timing::ITimingViewSession::RemoveBottomDockedTrack(TSharedPtr<FBaseTimingTrack> Track)
```

Явное объявление · строки 108–108

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-982402"></a>

## UE::Insights::Timing::ITimingViewSession::AddScrollableTrack

Source/Developer/TraceInsights/Public/Insights/ITimingViewSession.h, строка 111 · prototype

```
void UE::Insights::Timing::ITimingViewSession::AddScrollableTrack(TSharedPtr<FBaseTimingTrack> Track)
```

Явное объявление · строки 111–111

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-982403"></a>

## UE::Insights::Timing::ITimingViewSession::RemoveScrollableTrack

Source/Developer/TraceInsights/Public/Insights/ITimingViewSession.h, строка 113 · prototype

```
bool UE::Insights::Timing::ITimingViewSession::RemoveScrollableTrack(TSharedPtr<FBaseTimingTrack> Track)
```

Явное объявление · строки 113–113

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-982404"></a>

## UE::Insights::Timing::ITimingViewSession::InvalidateScrollableTracksOrder

Source/Developer/TraceInsights/Public/Insights/ITimingViewSession.h, строка 115 · prototype

```
void UE::Insights::Timing::ITimingViewSession::InvalidateScrollableTracksOrder()
```

Явное объявление · строки 115–115

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-982405"></a>

## UE::Insights::Timing::ITimingViewSession::AddForegroundTrack

Source/Developer/TraceInsights/Public/Insights/ITimingViewSession.h, строка 118 · prototype

```
void UE::Insights::Timing::ITimingViewSession::AddForegroundTrack(TSharedPtr<FBaseTimingTrack> Track)
```

Явное объявление · строки 118–118

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-982406"></a>

## UE::Insights::Timing::ITimingViewSession::RemoveForegroundTrack

Source/Developer/TraceInsights/Public/Insights/ITimingViewSession.h, строка 120 · prototype

```
bool UE::Insights::Timing::ITimingViewSession::RemoveForegroundTrack(TSharedPtr<FBaseTimingTrack> Track)
```

Явное объявление · строки 120–120

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-982407"></a>

## UE::Insights::Timing::ITimingViewSession::AddTrack

Source/Developer/TraceInsights/Public/Insights/ITimingViewSession.h, строка 123 · prototype

```
void UE::Insights::Timing::ITimingViewSession::AddTrack(TSharedPtr<FBaseTimingTrack> Track,ETimingTrackLocation Location)
```

Явное объявление · строки 123–123

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-982408"></a>

## UE::Insights::Timing::ITimingViewSession::RemoveTrack

Source/Developer/TraceInsights/Public/Insights/ITimingViewSession.h, строка 125 · prototype

```
bool UE::Insights::Timing::ITimingViewSession::RemoveTrack(TSharedPtr<FBaseTimingTrack> Track)
```

Явное объявление · строки 125–125

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-982409"></a>

## UE::Insights::Timing::ITimingViewSession::FindTrack

Source/Developer/TraceInsights/Public/Insights/ITimingViewSession.h, строка 128 · prototype

```
TSharedPtr<FBaseTimingTrack> UE::Insights::Timing::ITimingViewSession::FindTrack(uint64 InTrackId)
```

Явное объявление · строки 128–128

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-982410"></a>

## UE::Insights::Timing::ITimingViewSession::EnumerateTracks

Source/Developer/TraceInsights/Public/Insights/ITimingViewSession.h, строка 131 · prototype

```
void UE::Insights::Timing::ITimingViewSession::EnumerateTracks(TFunctionRef<void (TSharedPtr<FBaseTimingTrack> Track)> Callback)
```

Явное объявление · строки 131–131

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-982411"></a>

## UE::Insights::Timing::ITimingViewSession::GetTimeMarker

Source/Developer/TraceInsights/Public/Insights/ITimingViewSession.h, строка 136 · prototype

```
double UE::Insights::Timing::ITimingViewSession::GetTimeMarker() const
```

Явное объявление · строки 136–136

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-982412"></a>

## UE::Insights::Timing::ITimingViewSession::SetTimeMarker

Source/Developer/TraceInsights/Public/Insights/ITimingViewSession.h, строка 138 · prototype

```
void UE::Insights::Timing::ITimingViewSession::SetTimeMarker(double InTimeMarker)
```

Явное объявление · строки 138–138

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-982413"></a>

## UE::Insights::Timing::ITimingViewSession::SetAndCenterOnTimeMarker

Source/Developer/TraceInsights/Public/Insights/ITimingViewSession.h, строка 140 · prototype

```
void UE::Insights::Timing::ITimingViewSession::SetAndCenterOnTimeMarker(double InTimeMarker)
```

Явное объявление · строки 140–140

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-982414"></a>

## UE::Insights::Timing::ITimingViewSession::OnSelectionChanged

Source/Developer/TraceInsights/Public/Insights/ITimingViewSession.h, строка 145 · prototype

```
FSelectionChangedDelegate & UE::Insights::Timing::ITimingViewSession::OnSelectionChanged()
```

Явное объявление · строки 145–145

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-982415"></a>

## UE::Insights::Timing::ITimingViewSession::OnTimeMarkerChanged

Source/Developer/TraceInsights/Public/Insights/ITimingViewSession.h, строка 147 · prototype

```
FTimeMarkerChangedDelegate & UE::Insights::Timing::ITimingViewSession::OnTimeMarkerChanged()
```

Явное объявление · строки 147–147

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-982416"></a>

## UE::Insights::Timing::ITimingViewSession::OnCustomTimeMarkerChanged

Source/Developer/TraceInsights/Public/Insights/ITimingViewSession.h, строка 149 · prototype

```
FCustomTimeMarkerChangedDelegate & UE::Insights::Timing::ITimingViewSession::OnCustomTimeMarkerChanged()
```

Явное объявление · строки 149–149

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-982417"></a>

## UE::Insights::Timing::ITimingViewSession::OnHoveredTrackChanged

Source/Developer/TraceInsights/Public/Insights/ITimingViewSession.h, строка 152 · prototype

```
FHoveredTrackChangedDelegate & UE::Insights::Timing::ITimingViewSession::OnHoveredTrackChanged()
```

Явное объявление · строки 152–152

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-982418"></a>

## UE::Insights::Timing::ITimingViewSession::OnHoveredEventChanged

Source/Developer/TraceInsights/Public/Insights/ITimingViewSession.h, строка 154 · prototype

```
FHoveredEventChangedDelegate & UE::Insights::Timing::ITimingViewSession::OnHoveredEventChanged()
```

Явное объявление · строки 154–154

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-982419"></a>

## UE::Insights::Timing::ITimingViewSession::OnSelectedTrackChanged

Source/Developer/TraceInsights/Public/Insights/ITimingViewSession.h, строка 157 · prototype

```
FSelectedTrackChangedDelegate & UE::Insights::Timing::ITimingViewSession::OnSelectedTrackChanged()
```

Явное объявление · строки 157–157

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-982420"></a>

## UE::Insights::Timing::ITimingViewSession::OnSelectedEventChanged

Source/Developer/TraceInsights/Public/Insights/ITimingViewSession.h, строка 159 · prototype

```
FSelectedEventChangedDelegate & UE::Insights::Timing::ITimingViewSession::OnSelectedEventChanged()
```

Явное объявление · строки 159–159

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-982421"></a>

## UE::Insights::Timing::ITimingViewSession::OnTrackVisibilityChanged

Source/Developer/TraceInsights/Public/Insights/ITimingViewSession.h, строка 162 · prototype

```
FTrackVisibilityChangedDelegate & UE::Insights::Timing::ITimingViewSession::OnTrackVisibilityChanged()
```

Явное объявление · строки 162–162

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-982422"></a>

## UE::Insights::Timing::ITimingViewSession::OnTrackAdded

Source/Developer/TraceInsights/Public/Insights/ITimingViewSession.h, строка 165 · prototype

```
FTrackAddedDelegate & UE::Insights::Timing::ITimingViewSession::OnTrackAdded()
```

Явное объявление · строки 165–165

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-982423"></a>

## UE::Insights::Timing::ITimingViewSession::OnTrackRemoved

Source/Developer/TraceInsights/Public/Insights/ITimingViewSession.h, строка 168 · prototype

```
FTrackRemovedDelegate & UE::Insights::Timing::ITimingViewSession::OnTrackRemoved()
```

Явное объявление · строки 168–168

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-982424"></a>

## UE::Insights::Timing::ITimingViewSession::ResetSelectedEvent

Source/Developer/TraceInsights/Public/Insights/ITimingViewSession.h, строка 173 · prototype

```
void UE::Insights::Timing::ITimingViewSession::ResetSelectedEvent()
```

Явное объявление · строки 173–173

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-982425"></a>

## UE::Insights::Timing::ITimingViewSession::ResetEventFilter

Source/Developer/TraceInsights/Public/Insights/ITimingViewSession.h, строка 176 · prototype

```
void UE::Insights::Timing::ITimingViewSession::ResetEventFilter()
```

Явное объявление · строки 176–176

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-982426"></a>

## UE::Insights::Timing::ITimingViewSession::PreventThrottling

Source/Developer/TraceInsights/Public/Insights/ITimingViewSession.h, строка 181 · prototype

```
void UE::Insights::Timing::ITimingViewSession::PreventThrottling()
```

Явное объявление · строки 181–181

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-982427"></a>

## UE::Insights::Timing::ITimingViewSession::AddOverlayWidget

Source/Developer/TraceInsights/Public/Insights/ITimingViewSession.h, строка 184 · prototype

```
void UE::Insights::Timing::ITimingViewSession::AddOverlayWidget(const TSharedRef<SWidget> & InWidget)
```

Явное объявление · строки 184–184

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-982428"></a>

## UE::Insights::Timing::ITimingViewSession::GetCurrentRelations

Source/Developer/TraceInsights/Public/Insights/ITimingViewSession.h, строка 189 · prototype

```
const TArray<TUniquePtr<ITimingEventRelation>> & UE::Insights::Timing::ITimingViewSession::GetCurrentRelations() const
```

Явное объявление · строки 189–189

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-982429"></a>

## UE::Insights::Timing::ITimingViewSession::EditCurrentRelations

Source/Developer/TraceInsights/Public/Insights/ITimingViewSession.h, строка 192 · prototype

```
TArray<TUniquePtr<ITimingEventRelation>> & UE::Insights::Timing::ITimingViewSession::EditCurrentRelations()
```

Явное объявление · строки 192–192

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-982430"></a>

## UE::Insights::Timing::ITimingViewSession::AddRelation

Source/Developer/TraceInsights/Public/Insights/ITimingViewSession.h, строка 195 · prototype

```
void UE::Insights::Timing::ITimingViewSession::AddRelation(TUniquePtr<ITimingEventRelation> & Relation)
```

Явное объявление · строки 195–195

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-982431"></a>

## UE::Insights::Timing::ITimingViewSession::ClearRelations

Source/Developer/TraceInsights/Public/Insights/ITimingViewSession.h, строка 198 · prototype

```
void UE::Insights::Timing::ITimingViewSession::ClearRelations()
```

Явное объявление · строки 198–198

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-982432"></a>

## Insights::ENUM_CLASS_FLAGS

Source/Developer/TraceInsights/Public/Insights/ITimingViewSession.h, строка 217 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS Insights::ENUM_CLASS_FLAGS(ETimeChangedFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-982433"></a>

## Insights::ITimeMarker::~ITimeMarker

Source/Developer/TraceInsights/Public/Insights/ITimingViewSession.h, строка 223 · prototype

```
Insights::ITimeMarker::~ITimeMarker()
```

Явное объявление · строки 223–223

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-982434"></a>

## Insights::ITimeMarker::GetTime

Source/Developer/TraceInsights/Public/Insights/ITimingViewSession.h, строка 225 · prototype

```
double Insights::ITimeMarker::GetTime() const
```

Явное объявление · строки 225–225

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-982435"></a>

## Insights::ITimeMarker::SetTime

Source/Developer/TraceInsights/Public/Insights/ITimingViewSession.h, строка 226 · prototype

```
void Insights::ITimeMarker::SetTime(const double InTime)
```

Явное объявление · строки 226–226

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-982436"></a>

## Insights::DECLARE_MULTICAST_DELEGATE_ThreeParams

Source/Developer/TraceInsights/Public/Insights/ITimingViewSession.h, строка 230 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS Insights::DECLARE_MULTICAST_DELEGATE_ThreeParams(FSelectionChangedDelegate,ETimeChangedFlags,double,double)
```

Явное объявление · строки 230–230

```
Объявляет многоадресный делегат. Аргументы объявления — (FSelectionChangedDelegate,ETimeChangedFlags,double,double). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:67  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type))
```

<a id="sym-982437"></a>

## Insights::DECLARE_MULTICAST_DELEGATE_TwoParams

Source/Developer/TraceInsights/Public/Insights/ITimingViewSession.h, строка 231 · prototype

```
Insights::DECLARE_MULTICAST_DELEGATE_TwoParams(FTimeMarkerChangedDelegate,ETimeChangedFlags,double)
```

Явное объявление · строки 231–231

```
Объявляет многоадресный делегат. Аргументы объявления — (FTimeMarkerChangedDelegate,ETimeChangedFlags,double). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-982438"></a>

## Insights::DECLARE_MULTICAST_DELEGATE_TwoParams

Source/Developer/TraceInsights/Public/Insights/ITimingViewSession.h, строка 232 · prototype

```
Insights::DECLARE_MULTICAST_DELEGATE_TwoParams(FCustomTimeMarkerChangedDelegate,ETimeChangedFlags,TSharedRef<ITimeMarker>)
```

Явное объявление · строки 232–232

```
Объявляет многоадресный делегат. Аргументы объявления — (FCustomTimeMarkerChangedDelegate,ETimeChangedFlags,TSharedRef<ITimeMarker>). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-982439"></a>

## Insights::DECLARE_MULTICAST_DELEGATE_OneParam

Source/Developer/TraceInsights/Public/Insights/ITimingViewSession.h, строка 233 · prototype

```
Insights::DECLARE_MULTICAST_DELEGATE_OneParam(FHoveredTrackChangedDelegate,const TSharedPtr<FBaseTimingTrack>)
```

Явное объявление · строки 233–233

```
Объявляет многоадресный делегат. Аргументы объявления — (FHoveredTrackChangedDelegate,const TSharedPtr<FBaseTimingTrack>). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-982440"></a>

## Insights::DECLARE_MULTICAST_DELEGATE_OneParam

Source/Developer/TraceInsights/Public/Insights/ITimingViewSession.h, строка 234 · prototype

```
Insights::DECLARE_MULTICAST_DELEGATE_OneParam(FHoveredEventChangedDelegate,const TSharedPtr<const ITimingEvent>)
```

Явное объявление · строки 234–234

```
Объявляет многоадресный делегат. Аргументы объявления — (FHoveredEventChangedDelegate,const TSharedPtr<const ITimingEvent>). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-982441"></a>

## Insights::DECLARE_MULTICAST_DELEGATE_OneParam

Source/Developer/TraceInsights/Public/Insights/ITimingViewSession.h, строка 235 · prototype

```
Insights::DECLARE_MULTICAST_DELEGATE_OneParam(FSelectedTrackChangedDelegate,const TSharedPtr<FBaseTimingTrack>)
```

Явное объявление · строки 235–235

```
Объявляет многоадресный делегат. Аргументы объявления — (FSelectedTrackChangedDelegate,const TSharedPtr<FBaseTimingTrack>). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-982442"></a>

## Insights::DECLARE_MULTICAST_DELEGATE_OneParam

Source/Developer/TraceInsights/Public/Insights/ITimingViewSession.h, строка 236 · prototype

```
Insights::DECLARE_MULTICAST_DELEGATE_OneParam(FSelectedEventChangedDelegate,const TSharedPtr<const ITimingEvent>)
```

Явное объявление · строки 236–236

```
Объявляет многоадресный делегат. Аргументы объявления — (FSelectedEventChangedDelegate,const TSharedPtr<const ITimingEvent>). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-982443"></a>

## Insights::DECLARE_MULTICAST_DELEGATE

Source/Developer/TraceInsights/Public/Insights/ITimingViewSession.h, строка 237 · prototype

```
Insights::DECLARE_MULTICAST_DELEGATE(FTrackVisibilityChangedDelegate)
```

Явное объявление · строки 237–237

```
Объявляет многоадресный делегат. Аргументы объявления — (FTrackVisibilityChangedDelegate). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-982444"></a>

## Insights::DECLARE_MULTICAST_DELEGATE_OneParam

Source/Developer/TraceInsights/Public/Insights/ITimingViewSession.h, строка 238 · prototype

```
Insights::DECLARE_MULTICAST_DELEGATE_OneParam(FTrackAddedDelegate,const TSharedPtr<const FBaseTimingTrack>)
```

Явное объявление · строки 238–238

```
Объявляет многоадресный делегат. Аргументы объявления — (FTrackAddedDelegate,const TSharedPtr<const FBaseTimingTrack>). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-982445"></a>

## Insights::DECLARE_MULTICAST_DELEGATE_OneParam

Source/Developer/TraceInsights/Public/Insights/ITimingViewSession.h, строка 239 · prototype

```
Insights::DECLARE_MULTICAST_DELEGATE_OneParam(FTrackRemovedDelegate,const TSharedPtr<const FBaseTimingTrack>)
```

Явное объявление · строки 239–239

```
Объявляет многоадресный делегат. Аргументы объявления — (FTrackRemovedDelegate,const TSharedPtr<const FBaseTimingTrack>). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-982446"></a>

## Insights::ITimingViewSession::~ITimingViewSession

Source/Developer/TraceInsights/Public/Insights/ITimingViewSession.h, строка 245 · prototype

```
Insights::ITimingViewSession::~ITimingViewSession()
```

Явное объявление · строки 245–245

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-982447"></a>

## Insights::ITimingViewSession::GetName

Source/Developer/TraceInsights/Public/Insights/ITimingViewSession.h, строка 246 · prototype

```
const FName & Insights::ITimingViewSession::GetName() const
```

Явное объявление · строки 246–246

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-982448"></a>

## Insights::ITimingViewSession::AddTopDockedTrack

Source/Developer/TraceInsights/Public/Insights/ITimingViewSession.h, строка 247 · prototype

```
void Insights::ITimingViewSession::AddTopDockedTrack(TSharedPtr<FBaseTimingTrack> Track)
```

Явное объявление · строки 247–247

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-982449"></a>

## Insights::ITimingViewSession::RemoveTopDockedTrack

Source/Developer/TraceInsights/Public/Insights/ITimingViewSession.h, строка 248 · prototype

```
bool Insights::ITimingViewSession::RemoveTopDockedTrack(TSharedPtr<FBaseTimingTrack> Track)
```

Явное объявление · строки 248–248

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-982450"></a>

## Insights::ITimingViewSession::AddBottomDockedTrack

Source/Developer/TraceInsights/Public/Insights/ITimingViewSession.h, строка 249 · prototype

```
void Insights::ITimingViewSession::AddBottomDockedTrack(TSharedPtr<FBaseTimingTrack> Track)
```

Явное объявление · строки 249–249

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-982451"></a>

## Insights::ITimingViewSession::RemoveBottomDockedTrack

Source/Developer/TraceInsights/Public/Insights/ITimingViewSession.h, строка 250 · prototype

```
bool Insights::ITimingViewSession::RemoveBottomDockedTrack(TSharedPtr<FBaseTimingTrack> Track)
```

Явное объявление · строки 250–250

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-982452"></a>

## Insights::ITimingViewSession::AddScrollableTrack

Source/Developer/TraceInsights/Public/Insights/ITimingViewSession.h, строка 251 · prototype

```
void Insights::ITimingViewSession::AddScrollableTrack(TSharedPtr<FBaseTimingTrack> Track)
```

Явное объявление · строки 251–251

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-982453"></a>

## Insights::ITimingViewSession::RemoveScrollableTrack

Source/Developer/TraceInsights/Public/Insights/ITimingViewSession.h, строка 252 · prototype

```
bool Insights::ITimingViewSession::RemoveScrollableTrack(TSharedPtr<FBaseTimingTrack> Track)
```

Явное объявление · строки 252–252

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-982454"></a>

## Insights::ITimingViewSession::InvalidateScrollableTracksOrder

Source/Developer/TraceInsights/Public/Insights/ITimingViewSession.h, строка 253 · prototype

```
void Insights::ITimingViewSession::InvalidateScrollableTracksOrder()
```

Явное объявление · строки 253–253

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-982455"></a>

## Insights::ITimingViewSession::AddForegroundTrack

Source/Developer/TraceInsights/Public/Insights/ITimingViewSession.h, строка 254 · prototype

```
void Insights::ITimingViewSession::AddForegroundTrack(TSharedPtr<FBaseTimingTrack> Track)
```

Явное объявление · строки 254–254

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-982456"></a>

## Insights::ITimingViewSession::RemoveForegroundTrack

Source/Developer/TraceInsights/Public/Insights/ITimingViewSession.h, строка 255 · prototype

```
bool Insights::ITimingViewSession::RemoveForegroundTrack(TSharedPtr<FBaseTimingTrack> Track)
```

Явное объявление · строки 255–255

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-982457"></a>

## Insights::ITimingViewSession::AddTrack

Source/Developer/TraceInsights/Public/Insights/ITimingViewSession.h, строка 256 · prototype

```
void Insights::ITimingViewSession::AddTrack(TSharedPtr<FBaseTimingTrack> Track,ETimingTrackLocation Location)
```

Явное объявление · строки 256–256

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-982458"></a>

## Insights::ITimingViewSession::RemoveTrack

Source/Developer/TraceInsights/Public/Insights/ITimingViewSession.h, строка 257 · prototype

```
bool Insights::ITimingViewSession::RemoveTrack(TSharedPtr<FBaseTimingTrack> Track)
```

Явное объявление · строки 257–257

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-982459"></a>

## Insights::ITimingViewSession::FindTrack

Source/Developer/TraceInsights/Public/Insights/ITimingViewSession.h, строка 258 · prototype

```
TSharedPtr<FBaseTimingTrack> Insights::ITimingViewSession::FindTrack(uint64 InTrackId)
```

Явное объявление · строки 258–258

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-982460"></a>

## Insights::ITimingViewSession::GetTimeMarker

Source/Developer/TraceInsights/Public/Insights/ITimingViewSession.h, строка 259 · prototype

```
double Insights::ITimingViewSession::GetTimeMarker() const
```

Явное объявление · строки 259–259

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-982461"></a>

## Insights::ITimingViewSession::SetTimeMarker

Source/Developer/TraceInsights/Public/Insights/ITimingViewSession.h, строка 260 · prototype

```
void Insights::ITimingViewSession::SetTimeMarker(double InTimeMarker)
```

Явное объявление · строки 260–260

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-982462"></a>

## Insights::ITimingViewSession::SetAndCenterOnTimeMarker

Source/Developer/TraceInsights/Public/Insights/ITimingViewSession.h, строка 261 · prototype

```
void Insights::ITimingViewSession::SetAndCenterOnTimeMarker(double InTimeMarker)
```

Явное объявление · строки 261–261

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-982463"></a>

## Insights::ITimingViewSession::OnSelectionChanged

Source/Developer/TraceInsights/Public/Insights/ITimingViewSession.h, строка 262 · prototype

```
FSelectionChangedDelegate & Insights::ITimingViewSession::OnSelectionChanged()
```

Явное объявление · строки 262–262

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-982464"></a>

## Insights::ITimingViewSession::OnTimeMarkerChanged

Source/Developer/TraceInsights/Public/Insights/ITimingViewSession.h, строка 263 · prototype

```
FTimeMarkerChangedDelegate & Insights::ITimingViewSession::OnTimeMarkerChanged()
```

Явное объявление · строки 263–263

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-982465"></a>

## Insights::ITimingViewSession::OnCustomTimeMarkerChanged

Source/Developer/TraceInsights/Public/Insights/ITimingViewSession.h, строка 264 · prototype

```
FCustomTimeMarkerChangedDelegate & Insights::ITimingViewSession::OnCustomTimeMarkerChanged()
```

Явное объявление · строки 264–264

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-982466"></a>

## Insights::ITimingViewSession::OnHoveredTrackChanged

Source/Developer/TraceInsights/Public/Insights/ITimingViewSession.h, строка 265 · prototype

```
FHoveredTrackChangedDelegate & Insights::ITimingViewSession::OnHoveredTrackChanged()
```

Явное объявление · строки 265–265

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-982467"></a>

## Insights::ITimingViewSession::OnHoveredEventChanged

Source/Developer/TraceInsights/Public/Insights/ITimingViewSession.h, строка 266 · prototype

```
FHoveredEventChangedDelegate & Insights::ITimingViewSession::OnHoveredEventChanged()
```

Явное объявление · строки 266–266

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-982468"></a>

## Insights::ITimingViewSession::OnSelectedTrackChanged

Source/Developer/TraceInsights/Public/Insights/ITimingViewSession.h, строка 267 · prototype

```
FSelectedTrackChangedDelegate & Insights::ITimingViewSession::OnSelectedTrackChanged()
```

Явное объявление · строки 267–267

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-982469"></a>

## Insights::ITimingViewSession::OnSelectedEventChanged

Source/Developer/TraceInsights/Public/Insights/ITimingViewSession.h, строка 268 · prototype

```
FSelectedEventChangedDelegate & Insights::ITimingViewSession::OnSelectedEventChanged()
```

Явное объявление · строки 268–268

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-982470"></a>

## Insights::ITimingViewSession::OnTrackVisibilityChanged

Source/Developer/TraceInsights/Public/Insights/ITimingViewSession.h, строка 269 · prototype

```
FTrackVisibilityChangedDelegate & Insights::ITimingViewSession::OnTrackVisibilityChanged()
```

Явное объявление · строки 269–269

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-982471"></a>

## Insights::ITimingViewSession::OnTrackAdded

Source/Developer/TraceInsights/Public/Insights/ITimingViewSession.h, строка 270 · prototype

```
FTrackAddedDelegate & Insights::ITimingViewSession::OnTrackAdded()
```

Явное объявление · строки 270–270

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-982472"></a>

## Insights::ITimingViewSession::OnTrackRemoved

Source/Developer/TraceInsights/Public/Insights/ITimingViewSession.h, строка 271 · prototype

```
FTrackRemovedDelegate & Insights::ITimingViewSession::OnTrackRemoved()
```

Явное объявление · строки 271–271

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-982473"></a>

## Insights::ITimingViewSession::ResetSelectedEvent

Source/Developer/TraceInsights/Public/Insights/ITimingViewSession.h, строка 272 · prototype

```
void Insights::ITimingViewSession::ResetSelectedEvent()
```

Явное объявление · строки 272–272

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-982474"></a>

## Insights::ITimingViewSession::ResetEventFilter

Source/Developer/TraceInsights/Public/Insights/ITimingViewSession.h, строка 273 · prototype

```
void Insights::ITimingViewSession::ResetEventFilter()
```

Явное объявление · строки 273–273

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-982475"></a>

## Insights::ITimingViewSession::PreventThrottling

Source/Developer/TraceInsights/Public/Insights/ITimingViewSession.h, строка 274 · prototype

```
void Insights::ITimingViewSession::PreventThrottling()
```

Явное объявление · строки 274–274

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-982476"></a>

## Insights::ITimingViewSession::AddOverlayWidget

Source/Developer/TraceInsights/Public/Insights/ITimingViewSession.h, строка 275 · prototype

```
void Insights::ITimingViewSession::AddOverlayWidget(const TSharedRef<SWidget> & InWidget)
```

Явное объявление · строки 275–275

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-982477"></a>

## FInsightsMajorTabConfig::FInsightsMajorTabConfig

Source/Developer/TraceInsights/Public/Insights/IUnrealInsightsModule.h, строка 109 · function

```
FInsightsMajorTabConfig::FInsightsMajorTabConfig()
```

AST · строки 109–113

```
110 Инициализирует — : Layout(nullptr) , WorkspaceGroup(nullptr) , bIsAvailable(true)
113 Пустое тело функции.
```

<a id="sym-982478"></a>

## FInsightsMajorTabConfig::Unavailable

Source/Developer/TraceInsights/Public/Insights/IUnrealInsightsModule.h, строка 116 · function

```
FInsightsMajorTabConfig FInsightsMajorTabConfig::Unavailable()
```

AST · строки 116–121

```
118 Объявляет — FInsightsMajorTabConfig Config;
119 Записывает в Config.bIsAvailable значение false
120 Возвращает Config
```

<a id="sym-982479"></a>

## FInsightsMajorTabConfig::ShouldRegisterMinorTab

Source/Developer/TraceInsights/Public/Insights/IUnrealInsightsModule.h, строка 123 · function

```
bool FInsightsMajorTabConfig::ShouldRegisterMinorTab(FName MinorTabId) const
```

AST · строки 123–126

```
125 Возвращает !DisabledMinorTabIds.Contains(MinorTabId)
```

<a id="sym-982480"></a>

## FInsightsMajorTabExtender::FInsightsMajorTabExtender

Source/Developer/TraceInsights/Public/Insights/IUnrealInsightsModule.h, строка 164 · function

```
FInsightsMajorTabExtender::FInsightsMajorTabExtender(TSharedPtr<FTabManager> & InTabManager,TSharedRef<FWorkspaceItem> InWorkspaceGroup)
```

AST · строки 164–168

```
165 Инициализирует — : MenuExtender(MakeShared<FExtender>()) , TabManager(InTabManager) , WorkspaceGroup(InWorkspaceGroup)
168 Пустое тело функции.
```

<a id="sym-982481"></a>

## FInsightsMajorTabExtender::GetMenuExtender

Source/Developer/TraceInsights/Public/Insights/IUnrealInsightsModule.h, строка 170 · function

```
TSharedPtr<FExtender> & FInsightsMajorTabExtender::GetMenuExtender()
```

Границы Ctags · строки 170–170

```
170 Возвращает MenuExtender
```

<a id="sym-982482"></a>

## FInsightsMajorTabExtender::GetLayoutExtender

Source/Developer/TraceInsights/Public/Insights/IUnrealInsightsModule.h, строка 171 · function

```
FLayoutExtender & FInsightsMajorTabExtender::GetLayoutExtender()
```

Границы Ctags · строки 171–171

```
171 Возвращает LayoutExtender
```

<a id="sym-982483"></a>

## FInsightsMajorTabExtender::AddMinorTabConfig

Source/Developer/TraceInsights/Public/Insights/IUnrealInsightsModule.h, строка 172 · function

```
FMinorTabConfig & FInsightsMajorTabExtender::AddMinorTabConfig()
```

Возвращает результат MinorTabs.AddDefaulted_GetRef без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 172–172

```
172 Возвращает MinorTabs.AddDefaulted_GetRef()
```

<a id="sym-982484"></a>

## FInsightsMajorTabExtender::GetTabManager

Source/Developer/TraceInsights/Public/Insights/IUnrealInsightsModule.h, строка 173 · function

```
TSharedPtr<FTabManager> FInsightsMajorTabExtender::GetTabManager() const
```

AST · строки 173–173

```
173 Возвращает TabManager
```

<a id="sym-982485"></a>

## FInsightsMajorTabExtender::GetWorkspaceGroup

Source/Developer/TraceInsights/Public/Insights/IUnrealInsightsModule.h, строка 174 · function

```
TSharedRef<FWorkspaceItem> FInsightsMajorTabExtender::GetWorkspaceGroup()
```

AST · строки 174–174

```
174 Возвращает WorkspaceGroup
```

<a id="sym-982486"></a>

## FInsightsMajorTabExtender::GetMinorTabs

Source/Developer/TraceInsights/Public/Insights/IUnrealInsightsModule.h, строка 175 · function

```
const TArray<FMinorTabConfig> & FInsightsMajorTabExtender::GetMinorTabs() const
```

Границы Ctags · строки 175–175

```
175 Возвращает MinorTabs
```

<a id="sym-982487"></a>

## DECLARE_MULTICAST_DELEGATE_OneParam

Source/Developer/TraceInsights/Public/Insights/IUnrealInsightsModule.h, строка 196 · prototype

```
DECLARE_MULTICAST_DELEGATE_OneParam(FOnRegisterMajorTabExtensions,FInsightsMajorTabExtender &)
```

Явное объявление · строки 196–196

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnRegisterMajorTabExtensions,FInsightsMajorTabExtender &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-982488"></a>

## IUnrealInsightsModule::~IUnrealInsightsModule

Source/Developer/TraceInsights/Public/Insights/IUnrealInsightsModule.h, строка 209 · prototype

```
IUnrealInsightsModule::~IUnrealInsightsModule()
```

Явное объявление · строки 209–209

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-982489"></a>

## IUnrealInsightsModule::RegisterComponent

Source/Developer/TraceInsights/Public/Insights/IUnrealInsightsModule.h, строка 214 · prototype

```
void IUnrealInsightsModule::RegisterComponent(TSharedPtr<IInsightsComponent> Component)
```

Явное объявление · строки 214–214

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-982490"></a>

## IUnrealInsightsModule::UnregisterComponent

Source/Developer/TraceInsights/Public/Insights/IUnrealInsightsModule.h, строка 219 · prototype

```
void IUnrealInsightsModule::UnregisterComponent(TSharedPtr<IInsightsComponent> Component)
```

Явное объявление · строки 219–219

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-982491"></a>

## IUnrealInsightsModule::CreateDefaultStore

Source/Developer/TraceInsights/Public/Insights/IUnrealInsightsModule.h, строка 226 · prototype

```
void IUnrealInsightsModule::CreateDefaultStore()
```

Явное объявление · строки 226–226

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-982492"></a>

## IUnrealInsightsModule::GetDefaultStoreDir

Source/Developer/TraceInsights/Public/Insights/IUnrealInsightsModule.h, строка 231 · prototype

```
FString IUnrealInsightsModule::GetDefaultStoreDir()
```

Явное объявление · строки 231–231

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-982493"></a>

## IUnrealInsightsModule::GetStoreClient

Source/Developer/TraceInsights/Public/Insights/IUnrealInsightsModule.h, строка 236 · prototype

```
UE::Trace::FStoreClient * IUnrealInsightsModule::GetStoreClient()
```

Явное объявление · строки 236–236

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-982494"></a>

## IUnrealInsightsModule::ConnectToStore

Source/Developer/TraceInsights/Public/Insights/IUnrealInsightsModule.h, строка 245 · prototype

```
bool IUnrealInsightsModule::ConnectToStore(const TCHAR * InStoreHost,uint32 InStorePort=0)
```

Явное объявление · строки 245–245

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-982495"></a>

## IUnrealInsightsModule::GetInsightsManager

Source/Developer/TraceInsights/Public/Insights/IUnrealInsightsModule.h, строка 252 · prototype

```
TSharedPtr<::Insights::IInsightsManager> IUnrealInsightsModule::GetInsightsManager()
```

Явное объявление · строки 252–252

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-982496"></a>

## IUnrealInsightsModule::GetAnalysisSession

Source/Developer/TraceInsights/Public/Insights/IUnrealInsightsModule.h, строка 259 · prototype

```
TSharedPtr<const TraceServices::IAnalysisSession> IUnrealInsightsModule::GetAnalysisSession() const
```

Явное объявление · строки 259–259

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-982497"></a>

## IUnrealInsightsModule::SetAutoQuit

Source/Developer/TraceInsights/Public/Insights/IUnrealInsightsModule.h, строка 267 · prototype

```
void IUnrealInsightsModule::SetAutoQuit(bool bInAutoQuit,bool bInWaitForSymbolResolver=false)
```

Явное объявление · строки 267–267

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-982498"></a>

## IUnrealInsightsModule::StartAnalysisForTrace

Source/Developer/TraceInsights/Public/Insights/IUnrealInsightsModule.h, строка 274 · prototype

```
void IUnrealInsightsModule::StartAnalysisForTrace(uint32 InTraceId)
```

Явное объявление · строки 274–274

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-982499"></a>

## IUnrealInsightsModule::StartAnalysisForTrace

Source/Developer/TraceInsights/Public/Insights/IUnrealInsightsModule.h, строка 277 · function

```
void IUnrealInsightsModule::StartAnalysisForTrace(uint32 InTraceId,bool bInAutoQuit,bool bInWaitForSymbolResolver=false)
```

AST · строки 277–281

```
279 Вызывает SetAutoQuit(bInAutoQuit, bInWaitForSymbolResolver)
280 Вызывает StartAnalysisForTrace(InTraceId)
```

<a id="sym-982500"></a>

## IUnrealInsightsModule::StartAnalysisForLastLiveSession

Source/Developer/TraceInsights/Public/Insights/IUnrealInsightsModule.h, строка 289 · prototype

```
void IUnrealInsightsModule::StartAnalysisForLastLiveSession(float InRetryTime=1.0f)
```

Явное объявление · строки 289–289

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-982501"></a>

## IUnrealInsightsModule::StartAnalysisForTraceFile

Source/Developer/TraceInsights/Public/Insights/IUnrealInsightsModule.h, строка 296 · prototype

```
void IUnrealInsightsModule::StartAnalysisForTraceFile(const TCHAR * InTraceFile)
```

Явное объявление · строки 296–296

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-982502"></a>

## IUnrealInsightsModule::StartAnalysisForTraceFile

Source/Developer/TraceInsights/Public/Insights/IUnrealInsightsModule.h, строка 299 · function

```
void IUnrealInsightsModule::StartAnalysisForTraceFile(const TCHAR * InTraceFile,bool bInAutoQuit,bool bInWaitForSymbolResolver=false)
```

AST · строки 299–303

```
301 Вызывает SetAutoQuit(bInAutoQuit, bInWaitForSymbolResolver)
302 Вызывает StartAnalysisForTraceFile(InTraceFile)
```

<a id="sym-982503"></a>

## IUnrealInsightsModule::StartAnalysisWithDirectTrace

Source/Developer/TraceInsights/Public/Insights/IUnrealInsightsModule.h, строка 313 · prototype

```
uint16 IUnrealInsightsModule::StartAnalysisWithDirectTrace(const TCHAR * InStreamName=nullptr,uint16 InPort=0)
```

Явное объявление · строки 313–313

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-982504"></a>

## IUnrealInsightsModule::StartAnalysisWithSecureTrace

Source/Developer/TraceInsights/Public/Insights/IUnrealInsightsModule.h, строка 325 · prototype

```
void IUnrealInsightsModule::StartAnalysisWithSecureTrace(FStringView Host,uint16 Port,TConstArrayView<uint8> AuthorizationToken,FStringView CertificateFile=FStringView (),TConstArrayView<uint8> CertificateAuthority=TConstArrayView<uint8> (),FAnsiStringView Identity=FAnsiStringView ())
```

Явное объявление · строки 325–325

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-982505"></a>

## IUnrealInsightsModule::StartAnalysisWithStream

Source/Developer/TraceInsights/Public/Insights/IUnrealInsightsModule.h, строка 333 · prototype

```
void IUnrealInsightsModule::StartAnalysisWithStream(TUniquePtr<UE::Trace::IInDataStream> && InStream,const TCHAR * InStreamName=nullptr)
```

Явное объявление · строки 333–333

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-982506"></a>

## IUnrealInsightsModule::RegisterMajorTabConfig

Source/Developer/TraceInsights/Public/Insights/IUnrealInsightsModule.h, строка 343 · prototype

```
void IUnrealInsightsModule::RegisterMajorTabConfig(const FName & InMajorTabId,const FInsightsMajorTabConfig & InConfig)
```

Явное объявление · строки 343–343

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-982507"></a>

## IUnrealInsightsModule::UnregisterMajorTabConfig

Source/Developer/TraceInsights/Public/Insights/IUnrealInsightsModule.h, строка 349 · prototype

```
void IUnrealInsightsModule::UnregisterMajorTabConfig(const FName & InMajorTabId)
```

Явное объявление · строки 349–349

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-982508"></a>

## IUnrealInsightsModule::OnRegisterMajorTabExtension

Source/Developer/TraceInsights/Public/Insights/IUnrealInsightsModule.h, строка 355 · prototype

```
FOnRegisterMajorTabExtensions & IUnrealInsightsModule::OnRegisterMajorTabExtension(const FName & InMajorTabId)
```

Явное объявление · строки 355–355

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-982509"></a>

## IUnrealInsightsModule::OnMajorTabCreated

Source/Developer/TraceInsights/Public/Insights/IUnrealInsightsModule.h, строка 358 · prototype

```
FOnInsightsMajorTabCreated & IUnrealInsightsModule::OnMajorTabCreated()
```

Явное объявление · строки 358–358

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-982510"></a>

## IUnrealInsightsModule::FindMajorTabConfig

Source/Developer/TraceInsights/Public/Insights/IUnrealInsightsModule.h, строка 361 · prototype

```
const FInsightsMajorTabConfig & IUnrealInsightsModule::FindMajorTabConfig(const FName & InMajorTabId) const
```

Явное объявление · строки 361–361

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-982511"></a>

## IUnrealInsightsModule::FindMajorTabLayoutExtension

Source/Developer/TraceInsights/Public/Insights/IUnrealInsightsModule.h, строка 363 · prototype

```
FOnRegisterMajorTabExtensions * IUnrealInsightsModule::FindMajorTabLayoutExtension(const FName & InMajorTabId)
```

Явное объявление · строки 363–363

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-982512"></a>

## IUnrealInsightsModule::SetUnrealInsightsLayoutIni

Source/Developer/TraceInsights/Public/Insights/IUnrealInsightsModule.h, строка 366 · prototype

```
void IUnrealInsightsModule::SetUnrealInsightsLayoutIni(const FString & InIniPath)
```

Явное объявление · строки 366–366

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-982513"></a>

## IUnrealInsightsModule::CreateSessionViewer

Source/Developer/TraceInsights/Public/Insights/IUnrealInsightsModule.h, строка 371 · prototype

```
void IUnrealInsightsModule::CreateSessionViewer(bool bAllowDebugTools=false)
```

Явное объявление · строки 371–371

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-982514"></a>

## IUnrealInsightsModule::ShutdownUserInterface

Source/Developer/TraceInsights/Public/Insights/IUnrealInsightsModule.h, строка 376 · prototype

```
void IUnrealInsightsModule::ShutdownUserInterface()
```

Явное объявление · строки 376–376

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-982515"></a>

## IUnrealInsightsModule::ScheduleCommand

Source/Developer/TraceInsights/Public/Insights/IUnrealInsightsModule.h, строка 381 · prototype

```
void IUnrealInsightsModule::ScheduleCommand(const FString & InCmd)
```

Явное объявление · строки 381–381

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-982516"></a>

## IUnrealInsightsModule::InitializeTesting

Source/Developer/TraceInsights/Public/Insights/IUnrealInsightsModule.h, строка 388 · prototype

```
void IUnrealInsightsModule::InitializeTesting(bool InInitAutomationModules,bool InAutoQuit)
```

Явное объявление · строки 388–388

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-982517"></a>

## IUnrealInsightsModule::Exec

Source/Developer/TraceInsights/Public/Insights/IUnrealInsightsModule.h, строка 391 · prototype

```
bool IUnrealInsightsModule::Exec(const TCHAR * Cmd,FOutputDevice & Ar)
```

Явное объявление · строки 391–391

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-982518"></a>

## IUnrealInsightsModule::SetAssetInfoProvider

Source/Developer/TraceInsights/Public/Insights/IUnrealInsightsModule.h, строка 398 · prototype

```
void IUnrealInsightsModule::SetAssetInfoProvider(TSharedPtr<UE::Insights::ObjectProfiler::IAssetInfoProvider> InProvider)
```

Явное объявление · строки 398–398

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-982519"></a>

## IUnrealInsightsModule::GetAssetInfoProvider

Source/Developer/TraceInsights/Public/Insights/IUnrealInsightsModule.h, строка 401 · prototype

```
TSharedPtr<UE::Insights::ObjectProfiler::IAssetInfoProvider> IUnrealInsightsModule::GetAssetInfoProvider() const
```

Явное объявление · строки 401–401

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-982520"></a>

## IUnrealInsightsModule::OpenMemoryAllocationsView

Source/Developer/TraceInsights/Public/Insights/IUnrealInsightsModule.h, строка 410 · function

```
UE_EXPERIMENTAL (5.8,"OpenMemoryAllocationsView may change or be removed in future releases.")void IUnrealInsightsModule::OpenMemoryAllocationsView(double InTimeA,const FText & InTabDisplayName,const TSet<FString> & InPackageFilter={})
```

AST · строки 410–410

```
410 Пустое тело функции.
```

<a id="sym-982521"></a>

## IInsightsComponent::Initialize

Source/Developer/TraceInsights/Public/Insights/IUnrealInsightsModule.h, строка 419 · prototype

```
void IInsightsComponent::Initialize(IUnrealInsightsModule & Module)
```

Явное объявление · строки 419–419

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-982522"></a>

## IInsightsComponent::Shutdown

Source/Developer/TraceInsights/Public/Insights/IUnrealInsightsModule.h, строка 422 · prototype

```
void IInsightsComponent::Shutdown()
```

Явное объявление · строки 422–422

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-982523"></a>

## IInsightsComponent::RegisterMajorTabs

Source/Developer/TraceInsights/Public/Insights/IUnrealInsightsModule.h, строка 425 · prototype

```
void IInsightsComponent::RegisterMajorTabs(IUnrealInsightsModule & InsightsModule)
```

Явное объявление · строки 425–425

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-982524"></a>

## IInsightsComponent::UnregisterMajorTabs

Source/Developer/TraceInsights/Public/Insights/IUnrealInsightsModule.h, строка 428 · prototype

```
void IInsightsComponent::UnregisterMajorTabs()
```

Явное объявление · строки 428–428

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-982525"></a>

## IInsightsComponent::OnWindowClosedEvent

Source/Developer/TraceInsights/Public/Insights/IUnrealInsightsModule.h, строка 431 · function

```
void IInsightsComponent::OnWindowClosedEvent()
```

AST · строки 431–431

```
431 Пустое тело функции.
```

<a id="sym-982526"></a>

## IInsightsComponent::Exec

Source/Developer/TraceInsights/Public/Insights/IUnrealInsightsModule.h, строка 434 · function

```
bool IInsightsComponent::Exec(const TCHAR * Cmd,FOutputDevice & Ar)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 434–434

```
434 Возвращает false
```

<a id="sym-982527"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Developer/TraceInsights/Public/Insights/Log.h, строка 8 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(TraceInsights,Verbose,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-982528"></a>

## UE::Insights::ObjectProfiler::FActorInfo::FActorInfo

Source/Developer/TraceInsights/Public/Insights/ObjectProfiler/IAssetInfoProvider.h, строка 34 · prototype

```
UE::Insights::ObjectProfiler::FActorInfo::FActorInfo()
```

Явное объявление · строки 34–34

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-982529"></a>

## UE::Insights::ObjectProfiler::FActorInfo::FActorInfo

Source/Developer/TraceInsights/Public/Insights/ObjectProfiler/IAssetInfoProvider.h, строка 35 · function

```
UE::Insights::ObjectProfiler::FActorInfo::FActorInfo(FSoftObjectPath && InPath,FGuid && InGuid)
```

AST · строки 35–35

```
35 Инициализирует — : Path(InPath), Guid(InGuid)
35 Вызывает UpdateHashInternal()
```

<a id="sym-982530"></a>

## UE::Insights::ObjectProfiler::FActorInfo::GetPath

Source/Developer/TraceInsights/Public/Insights/ObjectProfiler/IAssetInfoProvider.h, строка 37 · function

```
const FSoftObjectPath & UE::Insights::ObjectProfiler::FActorInfo::GetPath() const
```

Границы Ctags · строки 37–37

```
37 Возвращает Path
```

<a id="sym-982531"></a>

## UE::Insights::ObjectProfiler::FActorInfo::GetGuid

Source/Developer/TraceInsights/Public/Insights/ObjectProfiler/IAssetInfoProvider.h, строка 38 · function

```
const FGuid & UE::Insights::ObjectProfiler::FActorInfo::GetGuid() const
```

Границы Ctags · строки 38–38

```
38 Возвращает Guid
```

<a id="sym-982532"></a>

## UE::Insights::ObjectProfiler::GetTypeHash

Source/Developer/TraceInsights/Public/Insights/ObjectProfiler/IAssetInfoProvider.h, строка 40 · function

```
uint32 UE::Insights::ObjectProfiler::GetTypeHash(const FActorInfo & Info)
```

AST · строки 40–43

```
42 Возвращает Info.Hash
```

<a id="sym-982533"></a>

## UE::Insights::ObjectProfiler::operator ==

Source/Developer/TraceInsights/Public/Insights/ObjectProfiler/IAssetInfoProvider.h, строка 44 · function

```
bool UE::Insights::ObjectProfiler::operator ==(const FActorInfo & Left,const FActorInfo & Right)
```

AST · строки 44–49

```
46 Возвращает Left.Hash == Right.Hash && Left.Path == Right.Path && Left.Guid == Right.Guid
```

<a id="sym-982534"></a>

## UE::Insights::ObjectProfiler::operator !=

Source/Developer/TraceInsights/Public/Insights/ObjectProfiler/IAssetInfoProvider.h, строка 50 · function

```
bool UE::Insights::ObjectProfiler::operator !=(const FActorInfo & Left,const FActorInfo & Right)
```

AST · строки 50–53

```
52 Возвращает !(Left == Right)
```

<a id="sym-982535"></a>

## UE::Insights::ObjectProfiler::FActorInfo::UpdateHashInternal

Source/Developer/TraceInsights/Public/Insights/ObjectProfiler/IAssetInfoProvider.h, строка 56 · function

```
void UE::Insights::ObjectProfiler::FActorInfo::UpdateHashInternal()
```

AST · строки 56–59

```
58 Записывает в Hash значение Guid.IsValid() ? GetTypeHash(Guid) : GetTypeHash(Path)
```

<a id="sym-982536"></a>

## UE::Insights::ObjectProfiler::FActorSet::FActorSet

Source/Developer/TraceInsights/Public/Insights/ObjectProfiler/IAssetInfoProvider.h, строка 70 · prototype

```
UE::Insights::ObjectProfiler::FActorSet::FActorSet()
```

Явное объявление · строки 70–70

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-982537"></a>

## UE::Insights::ObjectProfiler::FActorSet::FActorSet

Source/Developer/TraceInsights/Public/Insights/ObjectProfiler/IAssetInfoProvider.h, строка 71 · function

```
UE::Insights::ObjectProfiler::FActorSet::FActorSet(TSet<FActorInfo> && InActors)
```

AST · строки 71–74

```
72 Инициализирует — : Actors(MoveTemp(InActors))
73 Пустое тело функции.
```

<a id="sym-982538"></a>

## UE::Insights::ObjectProfiler::FActorSet::GetActors

Source/Developer/TraceInsights/Public/Insights/ObjectProfiler/IAssetInfoProvider.h, строка 76 · function

```
const TSet<FActorInfo> & UE::Insights::ObjectProfiler::FActorSet::GetActors() const
```

Границы Ctags · строки 76–76

```
76 Возвращает Actors
```

<a id="sym-982539"></a>

## UE::Insights::ObjectProfiler::FActorSet::Num

Source/Developer/TraceInsights/Public/Insights/ObjectProfiler/IAssetInfoProvider.h, строка 77 · function

```
int32 UE::Insights::ObjectProfiler::FActorSet::Num() const
```

Возвращает результат Actors.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 77–77

```
77 Возвращает Actors.Num()
```

<a id="sym-982540"></a>

## UE::Insights::ObjectProfiler::IAssetInfoCategory::IAssetInfoCategory

Source/Developer/TraceInsights/Public/Insights/ObjectProfiler/IAssetInfoProvider.h, строка 86 · prototype

```
UE::Insights::ObjectProfiler::IAssetInfoCategory::IAssetInfoCategory()
```

Явное объявление · строки 86–86

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-982541"></a>

## UE::Insights::ObjectProfiler::IAssetInfoCategory::~IAssetInfoCategory

Source/Developer/TraceInsights/Public/Insights/ObjectProfiler/IAssetInfoProvider.h, строка 87 · prototype

```
UE::Insights::ObjectProfiler::IAssetInfoCategory::~IAssetInfoCategory()
```

Явное объявление · строки 87–87

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-982542"></a>

## UE::Insights::ObjectProfiler::IAssetInfoCategory::GetId

Source/Developer/TraceInsights/Public/Insights/ObjectProfiler/IAssetInfoProvider.h, строка 89 · prototype

```
uint32 UE::Insights::ObjectProfiler::IAssetInfoCategory::GetId() const
```

Явное объявление · строки 89–89

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-982543"></a>

## UE::Insights::ObjectProfiler::IAssetInfoCategory::GetDisplayName

Source/Developer/TraceInsights/Public/Insights/ObjectProfiler/IAssetInfoProvider.h, строка 91 · prototype

```
FText UE::Insights::ObjectProfiler::IAssetInfoCategory::GetDisplayName() const
```

Явное объявление · строки 91–91

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-982544"></a>

## UE::Insights::ObjectProfiler::IAssetInfoCategory::GetColor

Source/Developer/TraceInsights/Public/Insights/ObjectProfiler/IAssetInfoProvider.h, строка 92 · prototype

```
FLinearColor UE::Insights::ObjectProfiler::IAssetInfoCategory::GetColor() const
```

Явное объявление · строки 92–92

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-982545"></a>

## UE::Insights::ObjectProfiler::IAssetInfoCategory::GetIcon

Source/Developer/TraceInsights/Public/Insights/ObjectProfiler/IAssetInfoProvider.h, строка 93 · prototype

```
const FSlateBrush * UE::Insights::ObjectProfiler::IAssetInfoCategory::GetIcon() const
```

Явное объявление · строки 93–93

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-982546"></a>

## UE::Insights::ObjectProfiler::IAssetInfoProvider::IAssetInfoProvider

Source/Developer/TraceInsights/Public/Insights/ObjectProfiler/IAssetInfoProvider.h, строка 99 · prototype

```
UE::Insights::ObjectProfiler::IAssetInfoProvider::IAssetInfoProvider()
```

Явное объявление · строки 99–99

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-982547"></a>

## UE::Insights::ObjectProfiler::IAssetInfoProvider::~IAssetInfoProvider

Source/Developer/TraceInsights/Public/Insights/ObjectProfiler/IAssetInfoProvider.h, строка 100 · prototype

```
UE::Insights::ObjectProfiler::IAssetInfoProvider::~IAssetInfoProvider()
```

Явное объявление · строки 100–100

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-982548"></a>

## UE::Insights::ObjectProfiler::IAssetInfoProvider::GetClassCategory

Source/Developer/TraceInsights/Public/Insights/ObjectProfiler/IAssetInfoProvider.h, строка 102 · prototype

```
const IAssetInfoCategory & UE::Insights::ObjectProfiler::IAssetInfoProvider::GetClassCategory(const FName InClassName) const
```

Явное объявление · строки 102–102

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-982549"></a>

## UE::Insights::ObjectProfiler::IAssetInfoProvider::GetObjectCategory

Source/Developer/TraceInsights/Public/Insights/ObjectProfiler/IAssetInfoProvider.h, строка 103 · prototype

```
const IAssetInfoCategory & UE::Insights::ObjectProfiler::IAssetInfoProvider::GetObjectCategory(const FName InClassName,const TCHAR * InObjectName,const TCHAR * InObjectPath=nullptr) const
```

Явное объявление · строки 103–103

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-982550"></a>

## UE::Insights::ObjectProfiler::IAssetInfoProvider::GetDisplayName

Source/Developer/TraceInsights/Public/Insights/ObjectProfiler/IAssetInfoProvider.h, строка 105 · prototype

```
FText UE::Insights::ObjectProfiler::IAssetInfoProvider::GetDisplayName(const FAssetData & InAssetData,const FName InClassName) const
```

Явное объявление · строки 105–105

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-982551"></a>

## UE::Insights::ObjectProfiler::IAssetInfoProvider::GetColor

Source/Developer/TraceInsights/Public/Insights/ObjectProfiler/IAssetInfoProvider.h, строка 106 · prototype

```
FLinearColor UE::Insights::ObjectProfiler::IAssetInfoProvider::GetColor(const FAssetData & InAssetData,const FName InClassName) const
```

Явное объявление · строки 106–106

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-982552"></a>

## UE::Insights::ObjectProfiler::IAssetInfoProvider::GetIcon

Source/Developer/TraceInsights/Public/Insights/ObjectProfiler/IAssetInfoProvider.h, строка 107 · prototype

```
const FSlateBrush * UE::Insights::ObjectProfiler::IAssetInfoProvider::GetIcon(const FAssetData & InAssetData,const FName InClassName) const
```

Явное объявление · строки 107–107

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-982553"></a>

## UE::Insights::ObjectProfiler::IAssetInfoProvider::GetThumbnail

Source/Developer/TraceInsights/Public/Insights/ObjectProfiler/IAssetInfoProvider.h, строка 108 · prototype

```
const FSlateBrush * UE::Insights::ObjectProfiler::IAssetInfoProvider::GetThumbnail(const FAssetData & InAssetData,const FName InClassName) const
```

Явное объявление · строки 108–108

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-982554"></a>

## UE::Insights::ObjectProfiler::IAssetInfoProvider::GetAssetData

Source/Developer/TraceInsights/Public/Insights/ObjectProfiler/IAssetInfoProvider.h, строка 110 · function

```
bool UE::Insights::ObjectProfiler::IAssetInfoProvider::GetAssetData(const FObjectNode & InObjectNode,FAssetData & OutAsset) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 110–110

```
110 Возвращает false
```

<a id="sym-982555"></a>

## UE::Insights::ObjectProfiler::IAssetInfoProvider::FindMatchedAsset

Source/Developer/TraceInsights/Public/Insights/ObjectProfiler/IAssetInfoProvider.h, строка 111 · function

```
bool UE::Insights::ObjectProfiler::IAssetInfoProvider::FindMatchedAsset(const TArray<TSharedPtr<FTableTreeNode>> & InSelectedNodes,FAssetData & OutAsset) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 111–111

```
111 Возвращает false
```

<a id="sym-982556"></a>

## UE::Insights::ObjectProfiler::IAssetInfoProvider::GetActors

Source/Developer/TraceInsights/Public/Insights/ObjectProfiler/IAssetInfoProvider.h, строка 113 · function

```
bool UE::Insights::ObjectProfiler::IAssetInfoProvider::GetActors(const FAssetData & InAssetData,TArray<FSoftObjectPath> & OutActors) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 113–113

```
113 Возвращает false
```

<a id="sym-982557"></a>

## UE::Insights::ObjectProfiler::IAssetInfoProvider::MatchNamesToActors

Source/Developer/TraceInsights/Public/Insights/ObjectProfiler/IAssetInfoProvider.h, строка 114 · function

```
TMap<FName,TSharedRef<FActorSet>> UE::Insights::ObjectProfiler::IAssetInfoProvider::MatchNamesToActors(const TArray<FName> & PackageNames) const
```

AST · строки 114–114

```
114 Возвращает TMap<FName, TSharedRef<FActorSet>>()
```

<a id="sym-982558"></a>

## UE::Insights::ObjectProfiler::IAssetInfoProvider::GetValidationIssues

Source/Developer/TraceInsights/Public/Insights/ObjectProfiler/IAssetInfoProvider.h, строка 116 · function

```
void UE::Insights::ObjectProfiler::IAssetInfoProvider::GetValidationIssues(const FAssetData & InAssetData,TArray<FText> & OutIssues) const
```

AST · строки 116–116

```
116 Пустое тело функции.
```

<a id="sym-982559"></a>

## UE::Insights::ObjectProfiler::IAssetInfoProvider::BrowseToAsset

Source/Developer/TraceInsights/Public/Insights/ObjectProfiler/IAssetInfoProvider.h, строка 118 · function

```
bool UE::Insights::ObjectProfiler::IAssetInfoProvider::BrowseToAsset(const FAssetInfoNode & InAssetInfo) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 118–118

```
118 Возвращает false
```

<a id="sym-982560"></a>

## UE::Insights::ObjectProfiler::IAssetInfoProvider::BrowseToActor

Source/Developer/TraceInsights/Public/Insights/ObjectProfiler/IAssetInfoProvider.h, строка 119 · function

```
bool UE::Insights::ObjectProfiler::IAssetInfoProvider::BrowseToActor(const FAssetInfoNode & InAssetInfo) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 119–119

```
119 Возвращает false
```

<a id="sym-982561"></a>

## UE::Insights::ObjectProfiler::IAssetInfoProvider::ConvertRuntimePathToEditorPath

Source/Developer/TraceInsights/Public/Insights/ObjectProfiler/IAssetInfoProvider.h, строка 121 · function

```
void UE::Insights::ObjectProfiler::IAssetInfoProvider::ConvertRuntimePathToEditorPath(FString & ObjectPath) const
```

AST · строки 121–121

```
121 Пустое тело функции.
```

<a id="sym-982562"></a>

## UE::Insights::ObjectProfiler::IAssetInfoProvider::ShouldMaskAssetIdentity

Source/Developer/TraceInsights/Public/Insights/ObjectProfiler/IAssetInfoProvider.h, строка 123 · function

```
bool UE::Insights::ObjectProfiler::IAssetInfoProvider::ShouldMaskAssetIdentity(const FAssetData & MatchedAsset) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 123–123

```
123 Возвращает false
```

<a id="sym-982563"></a>

## UE::Insights::ObjectProfiler::IAssetInfoProvider::IsAssetOwnedByCurrentProject

Source/Developer/TraceInsights/Public/Insights/ObjectProfiler/IAssetInfoProvider.h, строка 125 · function

```
bool UE::Insights::ObjectProfiler::IAssetInfoProvider::IsAssetOwnedByCurrentProject(const FAssetData & MatchedAsset) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 125–125

```
125 Возвращает true
```

<a id="sym-982564"></a>

## UE::Insights::ObjectProfiler::FObjectProfilerExtenderTickParams::FObjectProfilerExtenderTickParams

Source/Developer/TraceInsights/Public/Insights/ObjectProfiler/IObjectProfilerExtender.h, строка 22 · function

```
UE::Insights::ObjectProfiler::FObjectProfilerExtenderTickParams::FObjectProfilerExtenderTickParams(const TraceServices::IAnalysisSession * InAnalysisSession)
```

AST · строки 22–24

```
23 Инициализирует — : AnalysisSession(InAnalysisSession)
24 Пустое тело функции.
```

<a id="sym-982565"></a>

## UE::Insights::ObjectProfiler::IObjectProfilerExtender::~IObjectProfilerExtender

Source/Developer/TraceInsights/Public/Insights/ObjectProfiler/IObjectProfilerExtender.h, строка 40 · prototype

```
UE::Insights::ObjectProfiler::IObjectProfilerExtender::~IObjectProfilerExtender()
```

Явное объявление · строки 40–40

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-982566"></a>

## UE::Insights::ObjectProfiler::IObjectProfilerExtender::OnBeginSession

Source/Developer/TraceInsights/Public/Insights/ObjectProfiler/IObjectProfilerExtender.h, строка 43 · function

```
void UE::Insights::ObjectProfiler::IObjectProfilerExtender::OnBeginSession(IObjectProfilerSession & InSession)
```

Границы Ctags · строки 43–43

```
43 Пустое тело функции.
```

<a id="sym-982567"></a>

## UE::Insights::ObjectProfiler::IObjectProfilerExtender::OnEndSession

Source/Developer/TraceInsights/Public/Insights/ObjectProfiler/IObjectProfilerExtender.h, строка 46 · function

```
void UE::Insights::ObjectProfiler::IObjectProfilerExtender::OnEndSession(IObjectProfilerSession & InSession)
```

Границы Ctags · строки 46–46

```
46 Пустое тело функции.
```

<a id="sym-982568"></a>

## UE::Insights::ObjectProfiler::IObjectProfilerExtender::Tick

Source/Developer/TraceInsights/Public/Insights/ObjectProfiler/IObjectProfilerExtender.h, строка 48 · function

```
void UE::Insights::ObjectProfiler::IObjectProfilerExtender::Tick(const FObjectProfilerExtenderTickParams & Params)
```

Границы Ctags · строки 48–48

```
48 Пустое тело функции.
```

<a id="sym-982569"></a>

## UE::Insights::ObjectProfiler::IObjectProfilerExtender::OnSnapshotTreeRebuilt

Source/Developer/TraceInsights/Public/Insights/ObjectProfiler/IObjectProfilerExtender.h, строка 51 · function

```
void UE::Insights::ObjectProfiler::IObjectProfilerExtender::OnSnapshotTreeRebuilt(const FOnSnapshotTreeRebuiltParams & Params)
```

Границы Ctags · строки 51–51

```
51 Пустое тело функции.
```

<a id="sym-982570"></a>

## UE::Insights::ObjectProfiler::IObjectProfilerSession::~IObjectProfilerSession

Source/Developer/TraceInsights/Public/Insights/ObjectProfiler/IObjectProfilerSession.h, строка 15 · prototype

```
UE::Insights::ObjectProfiler::IObjectProfilerSession::~IObjectProfilerSession()
```

Явное объявление · строки 15–15

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-982571"></a>

## UE::Insights::ObjectProfiler::IObjectProfilerSession::SetHideObjectsExternalToProject

Source/Developer/TraceInsights/Public/Insights/ObjectProfiler/IObjectProfilerSession.h, строка 18 · prototype

```
void UE::Insights::ObjectProfiler::IObjectProfilerSession::SetHideObjectsExternalToProject(bool bHide)
```

Явное объявление · строки 18–18

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-982572"></a>

## UE::Insights::ObjectProfiler::IObjectProfilerSession::IsHideObjectsExternalToProject

Source/Developer/TraceInsights/Public/Insights/ObjectProfiler/IObjectProfilerSession.h, строка 19 · prototype

```
bool UE::Insights::ObjectProfiler::IObjectProfilerSession::IsHideObjectsExternalToProject() const
```

Явное объявление · строки 19–19

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-982573"></a>

## UE::Insights::SpatialProfiler::ISpatialPlotViewExtender::~ISpatialPlotViewExtender

Source/Developer/TraceInsights/Public/Insights/SpatialProfiler/ISpatialPlotViewExtender.h, строка 89 · prototype

```
UE::Insights::SpatialProfiler::ISpatialPlotViewExtender::~ISpatialPlotViewExtender()
```

Явное объявление · строки 89–89

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-982574"></a>

## UE::Insights::SpatialProfiler::ISpatialPlotViewExtender::OnBeginSession

Source/Developer/TraceInsights/Public/Insights/SpatialProfiler/ISpatialPlotViewExtender.h, строка 91 · prototype

```
void UE::Insights::SpatialProfiler::ISpatialPlotViewExtender::OnBeginSession(const TraceServices::IAnalysisSession & InAnalysisSession)
```

Явное объявление · строки 91–91

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-982575"></a>

## UE::Insights::SpatialProfiler::ISpatialPlotViewExtender::OnEndSession

Source/Developer/TraceInsights/Public/Insights/SpatialProfiler/ISpatialPlotViewExtender.h, строка 92 · prototype

```
void UE::Insights::SpatialProfiler::ISpatialPlotViewExtender::OnEndSession()
```

Явное объявление · строки 92–92

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-982576"></a>

## UE::Insights::SpatialProfiler::ISpatialPlotViewExtender::GetLayerName

Source/Developer/TraceInsights/Public/Insights/SpatialProfiler/ISpatialPlotViewExtender.h, строка 95 · prototype

```
FName UE::Insights::SpatialProfiler::ISpatialPlotViewExtender::GetLayerName() const
```

Явное объявление · строки 95–95

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-982577"></a>

## UE::Insights::SpatialProfiler::ISpatialPlotViewExtender::GetLayerDisplayName

Source/Developer/TraceInsights/Public/Insights/SpatialProfiler/ISpatialPlotViewExtender.h, строка 96 · prototype

```
FText UE::Insights::SpatialProfiler::ISpatialPlotViewExtender::GetLayerDisplayName() const
```

Явное объявление · строки 96–96

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-982578"></a>

## UE::Insights::SpatialProfiler::ISpatialPlotViewExtender::GetLayerIcon

Source/Developer/TraceInsights/Public/Insights/SpatialProfiler/ISpatialPlotViewExtender.h, строка 97 · function

```
FSlateIcon UE::Insights::SpatialProfiler::ISpatialPlotViewExtender::GetLayerIcon() const
```

Возвращает результат FSlateIcon без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 97–97

```
97 Возвращает FSlateIcon()
```

<a id="sym-982579"></a>

## UE::Insights::SpatialProfiler::ISpatialPlotViewExtender::EnumerateRegions

Source/Developer/TraceInsights/Public/Insights/SpatialProfiler/ISpatialPlotViewExtender.h, строка 99 · function

```
void UE::Insights::SpatialProfiler::ISpatialPlotViewExtender::EnumerateRegions(TFunctionRef<void (const FSpatialPlotRegion &)> InCallback)
```

AST · строки 99–99

```
99 Пустое тело функции.
```

<a id="sym-982580"></a>

## UE::Insights::SpatialProfiler::ISpatialPlotViewExtender::EnumerateMarkers

Source/Developer/TraceInsights/Public/Insights/SpatialProfiler/ISpatialPlotViewExtender.h, строка 100 · function

```
void UE::Insights::SpatialProfiler::ISpatialPlotViewExtender::EnumerateMarkers(TFunctionRef<void (const FSpatialPlotMarker &)> InCallback)
```

AST · строки 100–100

```
100 Пустое тело функции.
```

<a id="sym-982581"></a>

## UE::Insights::SpatialProfiler::ISpatialPlotViewExtender::GetLegend

Source/Developer/TraceInsights/Public/Insights/SpatialProfiler/ISpatialPlotViewExtender.h, строка 103 · function

```
TOptional<FSpatialPlotLegend> UE::Insights::SpatialProfiler::ISpatialPlotViewExtender::GetLegend() const
```

AST · строки 103–103

```
103 Возвращает {}
```

<a id="sym-982582"></a>

## UE::Insights::SpatialProfiler::ISpatialPlotViewExtender::AppendTooltip

Source/Developer/TraceInsights/Public/Insights/SpatialProfiler/ISpatialPlotViewExtender.h, строка 106 · function

```
bool UE::Insights::SpatialProfiler::ISpatialPlotViewExtender::AppendTooltip(FTooltipDrawState & InOutTooltip,const FSpatialPlotHitTestResult & InHitTestResult) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 106–106

```
106 Возвращает false
```

<a id="sym-982583"></a>

## UE::Insights::SpatialProfiler::ISpatialPlotViewExtender::ExtendContextMenu

Source/Developer/TraceInsights/Public/Insights/SpatialProfiler/ISpatialPlotViewExtender.h, строка 108 · function

```
bool UE::Insights::SpatialProfiler::ISpatialPlotViewExtender::ExtendContextMenu(FMenuBuilder & InOutMenuBuilder,const FSpatialPlotHitTestResult & InHitTestResult) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 108–108

```
108 Возвращает false
```

<a id="sym-982584"></a>

## UE::Insights::SpatialProfiler::ISpatialPlotViewExtender::Tick

Source/Developer/TraceInsights/Public/Insights/SpatialProfiler/ISpatialPlotViewExtender.h, строка 110 · function

```
void UE::Insights::SpatialProfiler::ISpatialPlotViewExtender::Tick(const FSpatialPlotViewExtenderTickParams & InTickParams)
```

AST · строки 110–110

```
110 Пустое тело функции.
```

<a id="sym-982585"></a>

## UE::Insights::SpatialProfiler::ISpatialPlotViewExtender::GetChangeSerial

Source/Developer/TraceInsights/Public/Insights/SpatialProfiler/ISpatialPlotViewExtender.h, строка 113 · function

```
uint32 UE::Insights::SpatialProfiler::ISpatialPlotViewExtender::GetChangeSerial() const
```

AST · строки 113–113

```
113 Возвращает 0
```

<a id="sym-982586"></a>

## UE::Insights::SpatialProfiler::ISpatialPlotViewExtender::HasDataForSession

Source/Developer/TraceInsights/Public/Insights/SpatialProfiler/ISpatialPlotViewExtender.h, строка 116 · prototype

```
bool UE::Insights::SpatialProfiler::ISpatialPlotViewExtender::HasDataForSession(const TraceServices::IAnalysisSession & InAnalysisSession) const
```

Явное объявление · строки 116–116

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-982587"></a>

## UE::Insights::SpatialProfiler::ISpatialPlotViewExtender::HasControlPanel

Source/Developer/TraceInsights/Public/Insights/SpatialProfiler/ISpatialPlotViewExtender.h, строка 119 · function

```
bool UE::Insights::SpatialProfiler::ISpatialPlotViewExtender::HasControlPanel() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 119–119

```
119 Возвращает false
```

<a id="sym-982588"></a>

## UE::Insights::SpatialProfiler::ISpatialPlotViewExtender::CreateControlPanel

Source/Developer/TraceInsights/Public/Insights/SpatialProfiler/ISpatialPlotViewExtender.h, строка 122 · function

```
TSharedPtr<SWidget> UE::Insights::SpatialProfiler::ISpatialPlotViewExtender::CreateControlPanel()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 122–122

```
122 Возвращает nullptr
```

<a id="sym-982589"></a>

## FInsightsTestUtils::FInsightsTestUtils

Source/Developer/TraceInsights/Public/Insights/Tests/InsightsTestUtils.h, строка 28 · prototype

```
UE_API FInsightsTestUtils::FInsightsTestUtils(FAutomationTestBase * Test)
```

[Разбор связанной реализации](symbols-0978.md#sym-977788)

<a id="sym-982590"></a>

## FInsightsTestUtils::AnalyzeTrace

Source/Developer/TraceInsights/Public/Insights/Tests/InsightsTestUtils.h, строка 30 · prototype

```
UE_API bool FInsightsTestUtils::AnalyzeTrace(const TCHAR * Path) const
```

[Разбор связанной реализации](symbols-0978.md#sym-977789)

<a id="sym-982591"></a>

## FInsightsTestUtils::AnalyzeTrace

Source/Developer/TraceInsights/Public/Insights/Tests/InsightsTestUtils.h, строка 31 · prototype

```
UE_API bool FInsightsTestUtils::AnalyzeTrace(TSharedPtr<const TraceServices::IAnalysisSession> Session) const
```

[Разбор связанной реализации](symbols-0978.md#sym-977790)

<a id="sym-982592"></a>

## FInsightsTestUtils::FileContainsString

Source/Developer/TraceInsights/Public/Insights/Tests/InsightsTestUtils.h, строка 32 · prototype

```
UE_API bool FInsightsTestUtils::FileContainsString(const FString & PathToFile,const FString & ExpectedString,double Timeout) const
```

[Разбор связанной реализации](symbols-0978.md#sym-977792)

<a id="sym-982593"></a>

## FInsightsTestUtils::SetupUTS

Source/Developer/TraceInsights/Public/Insights/Tests/InsightsTestUtils.h, строка 33 · prototype

```
UE_API bool FInsightsTestUtils::SetupUTS(double Timeout=30.0,bool bUseFork=false) const
```

[Разбор связанной реализации](symbols-0978.md#sym-977795)

<a id="sym-982594"></a>

## FInsightsTestUtils::KillUTS

Source/Developer/TraceInsights/Public/Insights/Tests/InsightsTestUtils.h, строка 34 · prototype

```
UE_API bool FInsightsTestUtils::KillUTS(double Timeout=30.0) const
```

[Разбор связанной реализации](symbols-0978.md#sym-977796)

<a id="sym-982595"></a>

## FInsightsTestUtils::StartTracing

Source/Developer/TraceInsights/Public/Insights/Tests/InsightsTestUtils.h, строка 35 · prototype

```
UE_API bool FInsightsTestUtils::StartTracing(FTraceAuxiliary::EConnectionType ConnectionType,double Timeout=10.0) const
```

[Разбор связанной реализации](symbols-0978.md#sym-977794)

<a id="sym-982596"></a>

## FInsightsTestUtils::IsUnrealTraceServerReady

Source/Developer/TraceInsights/Public/Insights/Tests/InsightsTestUtils.h, строка 36 · prototype

```
UE_API bool FInsightsTestUtils::IsUnrealTraceServerReady(const TCHAR * Host=TEXT ("localhost"),int32 Port=0U) const
```

[Разбор связанной реализации](symbols-0978.md#sym-977793)

<a id="sym-982597"></a>

## FInsightsTestUtils::IsTraceHasLiveStatus

Source/Developer/TraceInsights/Public/Insights/Tests/InsightsTestUtils.h, строка 37 · prototype

```
UE_API bool FInsightsTestUtils::IsTraceHasLiveStatus(const FString & TraceName,const TCHAR * Host=TEXT ("localhost"),int32 Port=0U) const
```

[Разбор связанной реализации](symbols-0978.md#sym-977802)

<a id="sym-982598"></a>

## FInsightsTestUtils::GetMetadata

Source/Developer/TraceInsights/Public/Insights/Tests/InsightsTestUtils.h, строка 38 · prototype

```
UE_API bool FInsightsTestUtils::GetMetadata(const FString & TraceFilePath,TMap<FString,FString> & OutMetadata) const
```

[Разбор связанной реализации](symbols-0978.md#sym-977801)

<a id="sym-982599"></a>

## FInsightsTestUtils::ResetSession

Source/Developer/TraceInsights/Public/Insights/Tests/InsightsTestUtils.h, строка 39 · prototype

```
UE_API void FInsightsTestUtils::ResetSession() const
```

[Разбор связанной реализации](symbols-0978.md#sym-977797)

<a id="sym-982600"></a>

## FInsightsTestUtils::GetLiveTrace

Source/Developer/TraceInsights/Public/Insights/Tests/InsightsTestUtils.h, строка 40 · prototype

```
UE_API FString FInsightsTestUtils::GetLiveTrace(const TCHAR * Host=TEXT ("localhost"),int32 Port=0U) const
```

[Разбор связанной реализации](symbols-0978.md#sym-977803)

<a id="sym-982601"></a>

## FInsightsTestUtils::GetUTSPath

Source/Developer/TraceInsights/Public/Insights/Tests/InsightsTestUtils.h, строка 41 · prototype

```
UE_API FString FInsightsTestUtils::GetUTSPath() const
```

Реализация для этой записи пока не установлена.

<a id="sym-982602"></a>

## FInsightsTestUtils::GetSession

Source/Developer/TraceInsights/Public/Insights/Tests/InsightsTestUtils.h, строка 44 · prototype

```
TSharedPtr<const TraceServices::IAnalysisSession> FInsightsTestUtils::GetSession(const TCHAR * Path) const
```

[Разбор связанной реализации](symbols-0978.md#sym-977791)

<a id="sym-982603"></a>

## FInsightsTestUtils::CreateStoreClient

Source/Developer/TraceInsights/Public/Insights/Tests/InsightsTestUtils.h, строка 45 · prototype

```
TSharedPtr<UE::Trace::FStoreClient> FInsightsTestUtils::CreateStoreClient(const TCHAR * Host,int32 Port) const
```

[Разбор связанной реализации](symbols-0978.md#sym-977798)

<a id="sym-982604"></a>

## FInsightsTestUtils::GetValidSessionCount

Source/Developer/TraceInsights/Public/Insights/Tests/InsightsTestUtils.h, строка 46 · prototype

```
uint32 FInsightsTestUtils::GetValidSessionCount(TSharedPtr<UE::Trace::FStoreClient> StoreClient) const
```

[Разбор связанной реализации](symbols-0978.md#sym-977799)

<a id="sym-982605"></a>

## FInsightsTestUtils::FindTraceInfoByName

Source/Developer/TraceInsights/Public/Insights/Tests/InsightsTestUtils.h, строка 47 · prototype

```
const UE::Trace::FStoreClient::FTraceInfo * FInsightsTestUtils::FindTraceInfoByName(TSharedPtr<UE::Trace::FStoreClient> StoreClient,const FString & TraceName) const
```

[Разбор связанной реализации](symbols-0978.md#sym-977800)

<a id="sym-982606"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Developer/TraceInsights/Public/Insights/Tests/TimingProfilerTests.h, строка 14 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(TimingProfilerTests,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-982607"></a>

## FTimingProfilerTests::RunEnumerateBenchmark

Source/Developer/TraceInsights/Public/Insights/Tests/TimingProfilerTests.h, строка 43 · prototype

```
UE_API void FTimingProfilerTests::RunEnumerateBenchmark(const FEnumerateTestParams & InParams,FCheckValues & OutCheckValues)
```

[Разбор связанной реализации](symbols-0978.md#sym-977733)

<a id="sym-982608"></a>

## FTimingProfilerTests::RunEnumerateAsyncBenchmark

Source/Developer/TraceInsights/Public/Insights/Tests/TimingProfilerTests.h, строка 44 · prototype

```
UE_API void FTimingProfilerTests::RunEnumerateAsyncBenchmark(const FEnumerateTestParams & InParams,FCheckValues & OutCheckValues)
```

[Разбор связанной реализации](symbols-0978.md#sym-977736)

<a id="sym-982609"></a>

## FTimingProfilerTests::RunEnumerateAllTracksBenchmark

Source/Developer/TraceInsights/Public/Insights/Tests/TimingProfilerTests.h, строка 45 · prototype

```
UE_API void FTimingProfilerTests::RunEnumerateAllTracksBenchmark(const FEnumerateTestParams & InParams,FCheckValues & OutCheckValues)
```

[Разбор связанной реализации](symbols-0978.md#sym-977740)

<a id="sym-982610"></a>

## FTimingProfilerTests::RunEnumerateAsyncAllTracksBenchmark

Source/Developer/TraceInsights/Public/Insights/Tests/TimingProfilerTests.h, строка 46 · prototype

```
UE_API void FTimingProfilerTests::RunEnumerateAsyncAllTracksBenchmark(const FEnumerateTestParams & InParams,FCheckValues & OutCheckValues)
```

[Разбор связанной реализации](symbols-0978.md#sym-977744)

<a id="sym-982611"></a>

## FTimingProfilerTests::RunEnumerateSyncAsyncComparisonTest

Source/Developer/TraceInsights/Public/Insights/Tests/TimingProfilerTests.h, строка 47 · prototype

```
UE_API bool FTimingProfilerTests::RunEnumerateSyncAsyncComparisonTest(FAutomationTestBase & Test,const FEnumerateTestParams & InParam,bool bGameThreadOnly)
```

[Разбор связанной реализации](symbols-0978.md#sym-977751)

<a id="sym-982612"></a>

## FTimingProfilerTests::GetTimelineIndex

Source/Developer/TraceInsights/Public/Insights/Tests/TimingProfilerTests.h, строка 49 · prototype

```
UE_API uint32 FTimingProfilerTests::GetTimelineIndex(const TCHAR * InName)
```

[Разбор связанной реализации](symbols-0978.md#sym-977749)

<a id="sym-982613"></a>

## FTimingProfilerTests::VerifyCheckValues

Source/Developer/TraceInsights/Public/Insights/Tests/TimingProfilerTests.h, строка 50 · prototype

```
UE_API void FTimingProfilerTests::VerifyCheckValues(FAutomationTestBase & Test,FCheckValues First,FCheckValues Second)
```

[Разбор связанной реализации](symbols-0978.md#sym-977752)

<a id="sym-982614"></a>

## UE::Insights::TimingProfiler::FThreadTimingTrack::FThreadTimingTrack

Source/Developer/TraceInsights/Public/Insights/TimingProfiler/Tracks/ThreadTimingTrack.h, строка 18 · function

```
UE::Insights::TimingProfiler::FThreadTimingTrack::FThreadTimingTrack()
```

AST · строки 18–18

```
18 Пустое тело функции.
```

<a id="sym-982615"></a>

## UE::Insights::TimingProfiler::FThreadTimingTrack::FThreadTimingTrack

Source/Developer/TraceInsights/Public/Insights/TimingProfiler/Tracks/ThreadTimingTrack.h, строка 19 · function

```
UE::Insights::TimingProfiler::FThreadTimingTrack::FThreadTimingTrack(const FString & InTrackName)
```

AST · строки 19–19

```
19 Инициализирует — : FTimingEventsTrack(InTrackName)
19 Пустое тело функции.
```

<a id="sym-982616"></a>

## UE::Insights::TimingProfiler::FThreadTimingTrack::~FThreadTimingTrack

Source/Developer/TraceInsights/Public/Insights/TimingProfiler/Tracks/ThreadTimingTrack.h, строка 20 · prototype

```
UE::Insights::TimingProfiler::FThreadTimingTrack::~FThreadTimingTrack()
```

Явное объявление · строки 20–20

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-982617"></a>

## UE::Insights::TimingProfiler::FThreadTimingTrack::GetThreadId

Source/Developer/TraceInsights/Public/Insights/TimingProfiler/Tracks/ThreadTimingTrack.h, строка 22 · prototype

```
uint32 UE::Insights::TimingProfiler::FThreadTimingTrack::GetThreadId() const
```

Явное объявление · строки 22–22

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-982618"></a>

## UE::Insights::TimingProfiler::FThreadTimingTrack::GetDepthAt

Source/Developer/TraceInsights/Public/Insights/TimingProfiler/Tracks/ThreadTimingTrack.h, строка 23 · prototype

```
int32 UE::Insights::TimingProfiler::FThreadTimingTrack::GetDepthAt(double Time) const
```

Явное объявление · строки 23–23

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-982619"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Developer/TraceInsights/Public/Insights/TimingProfilerCommon.h, строка 8 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogTimingProfiler,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-982620"></a>

## FAxisViewportDouble::FAxisViewportDouble

Source/Developer/TraceInsights/Public/Insights/ViewModels/AxisViewportDouble.h, строка 19 · function

```
FAxisViewportDouble::FAxisViewportDouble()
```

Передаёт управление Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 19–22

```
21 Вызывает Reset()
```

<a id="sym-982621"></a>

## FAxisViewportDouble::Reset

Source/Developer/TraceInsights/Public/Insights/ViewModels/AxisViewportDouble.h, строка 24 · function

```
void FAxisViewportDouble::Reset()
```

AST · строки 24–38

```
26 Записывает в Size значение 0.0f
28 Записывает в MinValue значение 0.0
29 Записывает в MaxValue значение 0.0
31 Записывает в MinPosition значение 0.0f
32 Записывает в MaxPosition значение 0.0f
33 Записывает в Position значение 0.0f
35 Записывает в MinScale значение 0.01
36 Записывает в MaxScale значение 100.0
37 Записывает в Scale значение 1.0
```

<a id="sym-982622"></a>

## FAxisViewportDouble::ToDebugString

Source/Developer/TraceInsights/Public/Insights/ViewModels/AxisViewportDouble.h, строка 40 · function

```
FString FAxisViewportDouble::ToDebugString(const TCHAR * Sufix) const
```

AST · строки 40–43

```
42 Возвращает FString::Printf(TEXT("Scale%s: %g, Pos%s: %.2f"), Sufix, Scale, Sufix, Position)
```

<a id="sym-982623"></a>

## FAxisViewportDouble::GetSize

Source/Developer/TraceInsights/Public/Insights/ViewModels/AxisViewportDouble.h, строка 49 · function

```
float FAxisViewportDouble::GetSize() const
```

AST · строки 49–49

```
49 Возвращает Size
```

<a id="sym-982624"></a>

## FAxisViewportDouble::SetSize

Source/Developer/TraceInsights/Public/Insights/ViewModels/AxisViewportDouble.h, строка 50 · prototype

```
UE_API bool FAxisViewportDouble::SetSize(const float InSize)
```

[Разбор связанной реализации](symbols-0981.md#sym-980990)

<a id="sym-982625"></a>

## FAxisViewportDouble::GetMinValue

Source/Developer/TraceInsights/Public/Insights/ViewModels/AxisViewportDouble.h, строка 52 · function

```
double FAxisViewportDouble::GetMinValue() const
```

AST · строки 52–52

```
52 Возвращает MinValue
```

<a id="sym-982626"></a>

## FAxisViewportDouble::GetMaxValue

Source/Developer/TraceInsights/Public/Insights/ViewModels/AxisViewportDouble.h, строка 53 · function

```
double FAxisViewportDouble::GetMaxValue() const
```

AST · строки 53–53

```
53 Возвращает MaxValue
```

<a id="sym-982627"></a>

## FAxisViewportDouble::GetMinPos

Source/Developer/TraceInsights/Public/Insights/ViewModels/AxisViewportDouble.h, строка 55 · function

```
float FAxisViewportDouble::GetMinPos() const
```

AST · строки 55–55

```
55 Возвращает MinPosition
```

<a id="sym-982628"></a>

## FAxisViewportDouble::GetMaxPos

Source/Developer/TraceInsights/Public/Insights/ViewModels/AxisViewportDouble.h, строка 56 · function

```
float FAxisViewportDouble::GetMaxPos() const
```

AST · строки 56–56

```
56 Возвращает MaxPosition
```

<a id="sym-982629"></a>

## FAxisViewportDouble::GetPos

Source/Developer/TraceInsights/Public/Insights/ViewModels/AxisViewportDouble.h, строка 57 · function

```
float FAxisViewportDouble::GetPos() const
```

AST · строки 57–57

```
57 Возвращает Position
```

<a id="sym-982630"></a>

## FAxisViewportDouble::GetMinScale

Source/Developer/TraceInsights/Public/Insights/ViewModels/AxisViewportDouble.h, строка 59 · function

```
double FAxisViewportDouble::GetMinScale() const
```

AST · строки 59–59

```
59 Возвращает MinScale
```

<a id="sym-982631"></a>

## FAxisViewportDouble::GetMaxScale

Source/Developer/TraceInsights/Public/Insights/ViewModels/AxisViewportDouble.h, строка 60 · function

```
double FAxisViewportDouble::GetMaxScale() const
```

AST · строки 60–60

```
60 Возвращает MaxScale
```

<a id="sym-982632"></a>

## FAxisViewportDouble::GetScale

Source/Developer/TraceInsights/Public/Insights/ViewModels/AxisViewportDouble.h, строка 63 · function

```
double FAxisViewportDouble::GetScale() const
```

AST · строки 63–63

```
63 Возвращает Scale
```

<a id="sym-982633"></a>

## FAxisViewportDouble::SetMinMaxValueInterval

Source/Developer/TraceInsights/Public/Insights/ViewModels/AxisViewportDouble.h, строка 65 · function

```
void FAxisViewportDouble::SetMinMaxValueInterval(const double InMinValue,const double InMaxValue)
```

AST · строки 65–70

```
67 Записывает в MinValue значение InMinValue
68 Записывает в MaxValue значение InMaxValue
69 Вызывает UpdateMinMax()
```

<a id="sym-982634"></a>

## FAxisViewportDouble::GetValueAtPos

Source/Developer/TraceInsights/Public/Insights/ViewModels/AxisViewportDouble.h, строка 72 · function

```
double FAxisViewportDouble::GetValueAtPos(const float Pos) const
```

AST · строки 72–75

```
74 Возвращает static_cast<double>(Pos) / Scale
```

<a id="sym-982635"></a>

## FAxisViewportDouble::GetValueAtOffset

Source/Developer/TraceInsights/Public/Insights/ViewModels/AxisViewportDouble.h, строка 77 · function

```
double FAxisViewportDouble::GetValueAtOffset(const float Offset) const
```

AST · строки 77–80

```
79 Возвращает static_cast<double>(Position + Offset) / Scale
```

<a id="sym-982636"></a>

## FAxisViewportDouble::GetPosForValue

Source/Developer/TraceInsights/Public/Insights/ViewModels/AxisViewportDouble.h, строка 82 · function

```
float FAxisViewportDouble::GetPosForValue(const double Value) const
```

AST · строки 82–85

```
84 Возвращает static_cast<float>(Value * Scale)
```

<a id="sym-982637"></a>

## FAxisViewportDouble::GetOffsetForValue

Source/Developer/TraceInsights/Public/Insights/ViewModels/AxisViewportDouble.h, строка 87 · function

```
float FAxisViewportDouble::GetOffsetForValue(const double Value) const
```

AST · строки 87–90

```
89 Возвращает static_cast<float>(Value * Scale) - Position
```

<a id="sym-982638"></a>

## FAxisViewportDouble::GetRoundedOffsetForValue

Source/Developer/TraceInsights/Public/Insights/ViewModels/AxisViewportDouble.h, строка 92 · function

```
float FAxisViewportDouble::GetRoundedOffsetForValue(const double Value) const
```

AST · строки 92–95

```
94 Возвращает FMath::RoundToFloat(static_cast<float>(Value * Scale) - Position)
```

<a id="sym-982639"></a>

## FAxisViewportDouble::ScrollAtPos

Source/Developer/TraceInsights/Public/Insights/ViewModels/AxisViewportDouble.h, строка 97 · function

```
bool FAxisViewportDouble::ScrollAtPos(const float Pos)
```

AST · строки 97–106

```
99 Если (Position != Pos)
101   Записывает в Position значение Pos
102   Вызывает OnPositionChanged()
103   Возвращает true
105 Возвращает false
```

<a id="sym-982640"></a>

## FAxisViewportDouble::ScrollAtValue

Source/Developer/TraceInsights/Public/Insights/ViewModels/AxisViewportDouble.h, строка 108 · function

```
bool FAxisViewportDouble::ScrollAtValue(const double Value)
```

AST · строки 108–111

```
110 Возвращает ScrollAtPos(GetPosForValue(Value))
```

<a id="sym-982641"></a>

## FAxisViewportDouble::CenterOnValue

Source/Developer/TraceInsights/Public/Insights/ViewModels/AxisViewportDouble.h, строка 113 · function

```
bool FAxisViewportDouble::CenterOnValue(const double Value)
```

AST · строки 113–116

```
115 Возвращает ScrollAtPos(static_cast<float>(Value * Scale) - Size / 2.0f)
```

<a id="sym-982642"></a>

## FAxisViewportDouble::CenterOnValueInterval

Source/Developer/TraceInsights/Public/Insights/ViewModels/AxisViewportDouble.h, строка 118 · function

```
bool FAxisViewportDouble::CenterOnValueInterval(const double IntervalStartValue,const double IntervalEndValue)
```

AST · строки 118–129

```
120 Объявляет — const float IntervalSize = static_cast<float>(Scale * (IntervalEndValue- IntervalStartValue));
121 Если (IntervalSize > Size)
123   Возвращает ScrollAtValue(IntervalStartValue)
125 Иначе
127   Возвращает ScrollAtPos(static_cast<float>(IntervalStartValue * Scale) - (Size - IntervalSize) / 2.0f)
```

<a id="sym-982643"></a>

## FAxisViewportDouble::SetScaleLimits

Source/Developer/TraceInsights/Public/Insights/ViewModels/AxisViewportDouble.h, строка 131 · function

```
void FAxisViewportDouble::SetScaleLimits(const double InMinScale,const double InMaxScale)
```

AST · строки 131–135

```
133 Записывает в MinScale значение InMinScale
134 Записывает в MaxScale значение InMaxScale
```

<a id="sym-982644"></a>

## FAxisViewportDouble::SetScale

Source/Developer/TraceInsights/Public/Insights/ViewModels/AxisViewportDouble.h, строка 137 · prototype

```
UE_API bool FAxisViewportDouble::SetScale(const double NewScale)
```

[Разбор связанной реализации](symbols-0981.md#sym-980991)

<a id="sym-982645"></a>

## FAxisViewportDouble::ZoomWithFixedOffset

Source/Developer/TraceInsights/Public/Insights/ViewModels/AxisViewportDouble.h, строка 138 · prototype

```
UE_API bool FAxisViewportDouble::ZoomWithFixedOffset(const double NewScale,const float Offset)
```

[Разбор связанной реализации](symbols-0981.md#sym-980992)

<a id="sym-982646"></a>

## FAxisViewportDouble::RelativeZoomWithFixedOffset

Source/Developer/TraceInsights/Public/Insights/ViewModels/AxisViewportDouble.h, строка 139 · prototype

```
UE_API bool FAxisViewportDouble::RelativeZoomWithFixedOffset(const float Delta,const float Offset)
```

[Разбор связанной реализации](symbols-0981.md#sym-980993)

<a id="sym-982647"></a>

## FAxisViewportDouble::GetScrollLimits

Source/Developer/TraceInsights/Public/Insights/ViewModels/AxisViewportDouble.h, строка 141 · prototype

```
UE_API void FAxisViewportDouble::GetScrollLimits(float & OutMinPos,float & OutMaxPos)
```

[Разбор связанной реализации](symbols-0981.md#sym-980995)

<a id="sym-982648"></a>

## FAxisViewportDouble::EnforceScrollLimits

Source/Developer/TraceInsights/Public/Insights/ViewModels/AxisViewportDouble.h, строка 142 · prototype

```
UE_API bool FAxisViewportDouble::EnforceScrollLimits(const float InMinPos,const float InMaxPos,const float InterpolationFactor)
```

[Разбор связанной реализации](symbols-0981.md#sym-980996)

<a id="sym-982649"></a>

## FAxisViewportDouble::UpdatePosWithinLimits

Source/Developer/TraceInsights/Public/Insights/ViewModels/AxisViewportDouble.h, строка 143 · prototype

```
UE_API bool FAxisViewportDouble::UpdatePosWithinLimits()
```

[Разбор связанной реализации](symbols-0981.md#sym-980994)

<a id="sym-982650"></a>

## FAxisViewportDouble::OnUserScrolled

Source/Developer/TraceInsights/Public/Insights/ViewModels/AxisViewportDouble.h, строка 145 · prototype

```
UE_API void FAxisViewportDouble::OnUserScrolled(TSharedPtr<SScrollBar> ScrollBar,float ScrollOffset)
```

[Разбор связанной реализации](symbols-0981.md#sym-980997)

<a id="sym-982651"></a>

## FAxisViewportDouble::UpdateScrollBar

Source/Developer/TraceInsights/Public/Insights/ViewModels/AxisViewportDouble.h, строка 146 · prototype

```
UE_API void FAxisViewportDouble::UpdateScrollBar(TSharedPtr<SScrollBar> ScrollBar) const
```

[Разбор связанной реализации](symbols-0981.md#sym-980998)

<a id="sym-982652"></a>

## FAxisViewportDouble::OnSizeChanged

Source/Developer/TraceInsights/Public/Insights/ViewModels/AxisViewportDouble.h, строка 149 · function

```
void FAxisViewportDouble::OnSizeChanged()
```

AST · строки 149–151

```
150 Пустое тело функции.
```

<a id="sym-982653"></a>

## FAxisViewportDouble::OnPositionChanged

Source/Developer/TraceInsights/Public/Insights/ViewModels/AxisViewportDouble.h, строка 153 · function

```
void FAxisViewportDouble::OnPositionChanged()
```

AST · строки 153–155

```
154 Пустое тело функции.
```

<a id="sym-982654"></a>

## FAxisViewportDouble::OnScaleChanged

Source/Developer/TraceInsights/Public/Insights/ViewModels/AxisViewportDouble.h, строка 157 · function

```
void FAxisViewportDouble::OnScaleChanged()
```

Передаёт управление UpdateMinMax без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 157–160

```
159 Вызывает UpdateMinMax()
```

<a id="sym-982655"></a>

## FAxisViewportDouble::UpdateMinMax

Source/Developer/TraceInsights/Public/Insights/ViewModels/AxisViewportDouble.h, строка 162 · function

```
void FAxisViewportDouble::UpdateMinMax()
```

AST · строки 162–173

```
164 Записывает в MinPosition значение GetPosForValue(MinValue)
165 Записывает в MaxPosition значение GetPosForValue(MaxValue)
```

<a id="sym-982656"></a>

## FAxisViewportInt32::FAxisViewportInt32

Source/Developer/TraceInsights/Public/Insights/ViewModels/AxisViewportInt32.h, строка 19 · function

```
FAxisViewportInt32::FAxisViewportInt32()
```

Передаёт управление Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 19–22

```
21 Вызывает Reset()
```

<a id="sym-982657"></a>

## FAxisViewportInt32::Reset

Source/Developer/TraceInsights/Public/Insights/ViewModels/AxisViewportInt32.h, строка 24 · function

```
void FAxisViewportInt32::Reset()
```

AST · строки 24–38

```
26 Записывает в Size значение 0.0f
28 Записывает в MinValue значение 0
29 Записывает в MaxValue значение 0
31 Записывает в MinPosition значение 0.0f
32 Записывает в MaxPosition значение 0.0f
33 Записывает в Position значение 0.0f
35 Записывает в MinScale значение 0.0001f
36 Записывает в MaxScale значение 16.0f
37 Записывает в Scale значение MaxScale
```

<a id="sym-982658"></a>

## FAxisViewportInt32::ToDebugString

Source/Developer/TraceInsights/Public/Insights/ViewModels/AxisViewportInt32.h, строка 40 · function

```
FString FAxisViewportInt32::ToDebugString(const TCHAR * Sufix,const TCHAR * Unit) const
```

AST · строки 40–52

```
42 Если (Scale >= 1.0f)
44   Возвращает FString::Printf(TEXT("Scale%s: %.3f (%d pixels/%s), Pos%s: %.2f"), Sufix, Scale, FMath::RoundToInt(Scale), Unit, Sufix, Position)
47 Иначе
49   Возвращает FString::Printf(TEXT("Scale%s: %.3f (%d %ss/pixel), Pos%s: %.2f"), Sufix, Scale, FMath::RoundToInt(1.0f / Scale), Unit, Sufix, Position)
```

<a id="sym-982659"></a>

## FAxisViewportInt32::GetSize

Source/Developer/TraceInsights/Public/Insights/ViewModels/AxisViewportInt32.h, строка 58 · function

```
float FAxisViewportInt32::GetSize() const
```

AST · строки 58–58

```
58 Возвращает Size
```

<a id="sym-982660"></a>

## FAxisViewportInt32::SetSize

Source/Developer/TraceInsights/Public/Insights/ViewModels/AxisViewportInt32.h, строка 59 · prototype

```
UE_API bool FAxisViewportInt32::SetSize(const float InSize)
```

[Разбор связанной реализации](symbols-0981.md#sym-980999)

<a id="sym-982661"></a>

## FAxisViewportInt32::GetMinValue

Source/Developer/TraceInsights/Public/Insights/ViewModels/AxisViewportInt32.h, строка 61 · function

```
int32 FAxisViewportInt32::GetMinValue() const
```

AST · строки 61–61

```
61 Возвращает MinValue
```

<a id="sym-982662"></a>

## FAxisViewportInt32::GetMaxValue

Source/Developer/TraceInsights/Public/Insights/ViewModels/AxisViewportInt32.h, строка 62 · function

```
int32 FAxisViewportInt32::GetMaxValue() const
```

AST · строки 62–62

```
62 Возвращает MaxValue
```

<a id="sym-982663"></a>

## FAxisViewportInt32::GetMinPos

Source/Developer/TraceInsights/Public/Insights/ViewModels/AxisViewportInt32.h, строка 64 · function

```
float FAxisViewportInt32::GetMinPos() const
```

AST · строки 64–64

```
64 Возвращает MinPosition
```

<a id="sym-982664"></a>

## FAxisViewportInt32::GetMaxPos

Source/Developer/TraceInsights/Public/Insights/ViewModels/AxisViewportInt32.h, строка 65 · function

```
float FAxisViewportInt32::GetMaxPos() const
```

AST · строки 65–65

```
65 Возвращает MaxPosition
```

<a id="sym-982665"></a>

## FAxisViewportInt32::GetPos

Source/Developer/TraceInsights/Public/Insights/ViewModels/AxisViewportInt32.h, строка 66 · function

```
float FAxisViewportInt32::GetPos() const
```

AST · строки 66–66

```
66 Возвращает Position
```

<a id="sym-982666"></a>

## FAxisViewportInt32::GetMinScale

Source/Developer/TraceInsights/Public/Insights/ViewModels/AxisViewportInt32.h, строка 68 · function

```
float FAxisViewportInt32::GetMinScale() const
```

AST · строки 68–68

```
68 Возвращает MinScale
```

<a id="sym-982667"></a>

## FAxisViewportInt32::GetMaxScale

Source/Developer/TraceInsights/Public/Insights/ViewModels/AxisViewportInt32.h, строка 69 · function

```
float FAxisViewportInt32::GetMaxScale() const
```

AST · строки 69–69

```
69 Возвращает MaxScale
```

<a id="sym-982668"></a>

## FAxisViewportInt32::GetScale

Source/Developer/TraceInsights/Public/Insights/ViewModels/AxisViewportInt32.h, строка 75 · function

```
float FAxisViewportInt32::GetScale() const
```

AST · строки 75–75

```
75 Возвращает Scale
```

<a id="sym-982669"></a>

## FAxisViewportInt32::GetSampleSize

Source/Developer/TraceInsights/Public/Insights/ViewModels/AxisViewportInt32.h, строка 78 · function

```
float FAxisViewportInt32::GetSampleSize() const
```

AST · строки 78–78

```
78 Возвращает FMath::Max(1.0f, FMath::RoundToFloat(Scale))
```

<a id="sym-982670"></a>

## FAxisViewportInt32::GetNumSamplesPerPixel

Source/Developer/TraceInsights/Public/Insights/ViewModels/AxisViewportInt32.h, строка 81 · function

```
int32 FAxisViewportInt32::GetNumSamplesPerPixel() const
```

AST · строки 81–81

```
81 Возвращает FMath::Max(1, FMath::RoundToInt(1.0f / Scale))
```

<a id="sym-982671"></a>

## FAxisViewportInt32::SetMinMaxInterval

Source/Developer/TraceInsights/Public/Insights/ViewModels/AxisViewportInt32.h, строка 83 · function

```
void FAxisViewportInt32::SetMinMaxInterval(const int32 InMinValue,const int32 InMaxValue)
```

AST · строки 83–88

```
85 Записывает в MinValue значение InMinValue
86 Записывает в MaxValue значение InMaxValue
87 Вызывает UpdateMinMax()
```

<a id="sym-982672"></a>

## FAxisViewportInt32::GetValueAtPos

Source/Developer/TraceInsights/Public/Insights/ViewModels/AxisViewportInt32.h, строка 90 · function

```
int32 FAxisViewportInt32::GetValueAtPos(const float Pos) const
```

Возвращает результат FMath::RoundToInt с аргументами Pos / Scale. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 90–93

```
92 Возвращает FMath::RoundToInt(Pos / Scale)
```

<a id="sym-982673"></a>

## FAxisViewportInt32::GetValueAtOffset

Source/Developer/TraceInsights/Public/Insights/ViewModels/AxisViewportInt32.h, строка 95 · function

```
int32 FAxisViewportInt32::GetValueAtOffset(const float Offset) const
```

AST · строки 95–98

```
97 Возвращает FMath::RoundToInt((Position + Offset) / Scale)
```

<a id="sym-982674"></a>

## FAxisViewportInt32::GetPosForValue

Source/Developer/TraceInsights/Public/Insights/ViewModels/AxisViewportInt32.h, строка 100 · function

```
float FAxisViewportInt32::GetPosForValue(const int32 Value) const
```

AST · строки 100–103

```
102 Возвращает static_cast<float>(Value) * Scale
```

<a id="sym-982675"></a>

## FAxisViewportInt32::GetOffsetForValue

Source/Developer/TraceInsights/Public/Insights/ViewModels/AxisViewportInt32.h, строка 105 · function

```
float FAxisViewportInt32::GetOffsetForValue(const int32 Value) const
```

AST · строки 105–108

```
107 Возвращает static_cast<float>(Value) * Scale - Position
```

<a id="sym-982676"></a>

## FAxisViewportInt32::GetRoundedOffsetForValue

Source/Developer/TraceInsights/Public/Insights/ViewModels/AxisViewportInt32.h, строка 110 · function

```
float FAxisViewportInt32::GetRoundedOffsetForValue(const int32 Value) const
```

AST · строки 110–113

```
112 Возвращает FMath::RoundToFloat(static_cast<float>(Value) * Scale - Position)
```

<a id="sym-982677"></a>

## FAxisViewportInt32::ScrollAtPos

Source/Developer/TraceInsights/Public/Insights/ViewModels/AxisViewportInt32.h, строка 115 · function

```
bool FAxisViewportInt32::ScrollAtPos(const float Pos)
```

AST · строки 115–124

```
117 Если (Position != Pos)
119   Записывает в Position значение Pos
120   Вызывает OnPositionChanged()
121   Возвращает true
123 Возвращает false
```

<a id="sym-982678"></a>

## FAxisViewportInt32::ScrollAtValue

Source/Developer/TraceInsights/Public/Insights/ViewModels/AxisViewportInt32.h, строка 126 · function

```
bool FAxisViewportInt32::ScrollAtValue(const int32 Value)
```

AST · строки 126–129

```
128 Возвращает ScrollAtPos(GetPosForValue(Value))
```

<a id="sym-982679"></a>

## FAxisViewportInt32::CenterOnValue

Source/Developer/TraceInsights/Public/Insights/ViewModels/AxisViewportInt32.h, строка 131 · function

```
bool FAxisViewportInt32::CenterOnValue(const int32 Value)
```

AST · строки 131–134

```
133 Возвращает ScrollAtPos(static_cast<float>(Value) * Scale - Size / 2.0f)
```

<a id="sym-982680"></a>

## FAxisViewportInt32::CenterOnValueInterval

Source/Developer/TraceInsights/Public/Insights/ViewModels/AxisViewportInt32.h, строка 136 · function

```
bool FAxisViewportInt32::CenterOnValueInterval(const int32 IntervalStartValue,const int32 IntervalEndValue)
```

AST · строки 136–147

```
138 Объявляет — const float IntervalSize = Scale * static_cast<float>(IntervalEndValue - IntervalStartValue);
139 Если (IntervalSize > Size)
141   Возвращает ScrollAtValue(IntervalStartValue)
143 Иначе
145   Возвращает ScrollAtPos(static_cast<float>(IntervalStartValue) * Scale - (Size - IntervalSize) / 2.0f)
```

<a id="sym-982681"></a>

## FAxisViewportInt32::SetScaleLimits

Source/Developer/TraceInsights/Public/Insights/ViewModels/AxisViewportInt32.h, строка 149 · function

```
void FAxisViewportInt32::SetScaleLimits(const float InMinScale,const float InMaxScale)
```

AST · строки 149–153

```
151 Записывает в MinScale значение InMinScale
152 Записывает в MaxScale значение InMaxScale
```

<a id="sym-982682"></a>

## FAxisViewportInt32::SetScale

Source/Developer/TraceInsights/Public/Insights/ViewModels/AxisViewportInt32.h, строка 155 · prototype

```
UE_API bool FAxisViewportInt32::SetScale(const float NewScale)
```

[Разбор связанной реализации](symbols-0981.md#sym-981000)

<a id="sym-982683"></a>

## FAxisViewportInt32::ZoomWithFixedOffset

Source/Developer/TraceInsights/Public/Insights/ViewModels/AxisViewportInt32.h, строка 156 · prototype

```
UE_API bool FAxisViewportInt32::ZoomWithFixedOffset(const float NewScale,const float Offset)
```

[Разбор связанной реализации](symbols-0982.md#sym-981001)

<a id="sym-982684"></a>

## FAxisViewportInt32::RelativeZoomWithFixedOffset

Source/Developer/TraceInsights/Public/Insights/ViewModels/AxisViewportInt32.h, строка 157 · prototype

```
UE_API bool FAxisViewportInt32::RelativeZoomWithFixedOffset(const float Delta,const float Offset)
```

[Разбор связанной реализации](symbols-0982.md#sym-981002)

<a id="sym-982685"></a>

## FAxisViewportInt32::GetScrollLimits

Source/Developer/TraceInsights/Public/Insights/ViewModels/AxisViewportInt32.h, строка 159 · prototype

```
UE_API void FAxisViewportInt32::GetScrollLimits(float & OutMinPos,float & OutMaxPos)
```

[Разбор связанной реализации](symbols-0982.md#sym-981004)

<a id="sym-982686"></a>

## FAxisViewportInt32::EnforceScrollLimits

Source/Developer/TraceInsights/Public/Insights/ViewModels/AxisViewportInt32.h, строка 160 · prototype

```
UE_API bool FAxisViewportInt32::EnforceScrollLimits(const float InMinPos,const float InMaxPos,const float InterpolationFactor)
```

[Разбор связанной реализации](symbols-0982.md#sym-981005)

<a id="sym-982687"></a>

## FAxisViewportInt32::UpdatePosWithinLimits

Source/Developer/TraceInsights/Public/Insights/ViewModels/AxisViewportInt32.h, строка 161 · prototype

```
UE_API bool FAxisViewportInt32::UpdatePosWithinLimits()
```

[Разбор связанной реализации](symbols-0982.md#sym-981003)

<a id="sym-982688"></a>

## FAxisViewportInt32::OnUserScrolled

Source/Developer/TraceInsights/Public/Insights/ViewModels/AxisViewportInt32.h, строка 163 · prototype

```
UE_API void FAxisViewportInt32::OnUserScrolled(TSharedPtr<SScrollBar> ScrollBar,float ScrollOffset)
```

[Разбор связанной реализации](symbols-0982.md#sym-981006)

<a id="sym-982689"></a>

## FAxisViewportInt32::UpdateScrollBar

Source/Developer/TraceInsights/Public/Insights/ViewModels/AxisViewportInt32.h, строка 164 · prototype

```
UE_API void FAxisViewportInt32::UpdateScrollBar(TSharedPtr<SScrollBar> ScrollBar) const
```

[Разбор связанной реализации](symbols-0982.md#sym-981007)

<a id="sym-982690"></a>

## FAxisViewportInt32::OnSizeChanged

Source/Developer/TraceInsights/Public/Insights/ViewModels/AxisViewportInt32.h, строка 167 · function

```
void FAxisViewportInt32::OnSizeChanged()
```

AST · строки 167–169

```
168 Пустое тело функции.
```

<a id="sym-982691"></a>

## FAxisViewportInt32::OnPositionChanged

Source/Developer/TraceInsights/Public/Insights/ViewModels/AxisViewportInt32.h, строка 171 · function

```
void FAxisViewportInt32::OnPositionChanged()
```

AST · строки 171–173

```
172 Пустое тело функции.
```

<a id="sym-982692"></a>

## FAxisViewportInt32::OnScaleChanged

Source/Developer/TraceInsights/Public/Insights/ViewModels/AxisViewportInt32.h, строка 175 · function

```
void FAxisViewportInt32::OnScaleChanged()
```

Передаёт управление UpdateMinMax без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 175–178

```
177 Вызывает UpdateMinMax()
```

<a id="sym-982693"></a>

## FAxisViewportInt32::UpdateMinMax

Source/Developer/TraceInsights/Public/Insights/ViewModels/AxisViewportInt32.h, строка 180 · function

```
void FAxisViewportInt32::UpdateMinMax()
```

AST · строки 180–191

```
182 Записывает в MinPosition значение GetPosForValue(MinValue)
183 Записывает в MaxPosition значение GetPosForValue(MaxValue)
```

<a id="sym-982694"></a>

## ENUM_CLASS_FLAGS

Source/Developer/TraceInsights/Public/Insights/ViewModels/BaseTimingTrack.h, строка 51 · prototype

```
ENUM_CLASS_FLAGS(ETimingTrackLocation)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-982695"></a>

## ENUM_CLASS_FLAGS

Source/Developer/TraceInsights/Public/Insights/ViewModels/BaseTimingTrack.h, строка 79 · prototype

```
ENUM_CLASS_FLAGS(ETimingTrackFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-982696"></a>

## ENUM_CLASS_FLAGS

Source/Developer/TraceInsights/Public/Insights/ViewModels/BaseTimingTrack.h, строка 99 · prototype

```
ENUM_CLASS_FLAGS(EDrawEventMode)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-982697"></a>

## ITimingTrackUpdateContext::GetGeometry

Source/Developer/TraceInsights/Public/Insights/ViewModels/BaseTimingTrack.h, строка 106 · prototype

```
const FGeometry & ITimingTrackUpdateContext::GetGeometry() const
```

Явное объявление · строки 106–106

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-982698"></a>

## ITimingTrackUpdateContext::GetViewport

Source/Developer/TraceInsights/Public/Insights/ViewModels/BaseTimingTrack.h, строка 107 · prototype

```
const FTimingTrackViewport & ITimingTrackUpdateContext::GetViewport() const
```

Явное объявление · строки 107–107

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-982699"></a>

## ITimingTrackUpdateContext::GetMousePosition

Source/Developer/TraceInsights/Public/Insights/ViewModels/BaseTimingTrack.h, строка 108 · prototype

```
const FVector2D & ITimingTrackUpdateContext::GetMousePosition() const
```

Явное объявление · строки 108–108

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-982700"></a>

## ITimingTrackUpdateContext::GetHoveredEvent

Source/Developer/TraceInsights/Public/Insights/ViewModels/BaseTimingTrack.h, строка 109 · prototype

```
const TSharedPtr<const ITimingEvent> ITimingTrackUpdateContext::GetHoveredEvent() const
```

Явное объявление · строки 109–109

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-982701"></a>

## ITimingTrackUpdateContext::GetSelectedEvent

Source/Developer/TraceInsights/Public/Insights/ViewModels/BaseTimingTrack.h, строка 110 · prototype

```
const TSharedPtr<const ITimingEvent> ITimingTrackUpdateContext::GetSelectedEvent() const
```

Явное объявление · строки 110–110

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-982702"></a>

## ITimingTrackUpdateContext::GetEventFilter

Source/Developer/TraceInsights/Public/Insights/ViewModels/BaseTimingTrack.h, строка 111 · prototype

```
const TSharedPtr<ITimingEventFilter> ITimingTrackUpdateContext::GetEventFilter() const
```

Явное объявление · строки 111–111

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-982703"></a>

## ITimingTrackUpdateContext::GetCurrentRelations

Source/Developer/TraceInsights/Public/Insights/ViewModels/BaseTimingTrack.h, строка 112 · prototype

```
const TArray<TUniquePtr<ITimingEventRelation>> & ITimingTrackUpdateContext::GetCurrentRelations() const
```

Явное объявление · строки 112–112

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-982704"></a>

## ITimingTrackUpdateContext::GetCurrentTime

Source/Developer/TraceInsights/Public/Insights/ViewModels/BaseTimingTrack.h, строка 113 · prototype

```
double ITimingTrackUpdateContext::GetCurrentTime() const
```

Явное объявление · строки 113–113

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-982705"></a>

## ITimingTrackUpdateContext::GetDeltaTime

Source/Developer/TraceInsights/Public/Insights/ViewModels/BaseTimingTrack.h, строка 114 · prototype

```
float ITimingTrackUpdateContext::GetDeltaTime() const
```

Явное объявление · строки 114–114

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-982706"></a>

## ITimingTrackDrawContext::GetViewport

Source/Developer/TraceInsights/Public/Insights/ViewModels/BaseTimingTrack.h, строка 122 · prototype

```
const FTimingTrackViewport & ITimingTrackDrawContext::GetViewport() const
```

Явное объявление · строки 122–122

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-982707"></a>

## ITimingTrackDrawContext::GetMousePosition

Source/Developer/TraceInsights/Public/Insights/ViewModels/BaseTimingTrack.h, строка 123 · prototype

```
const FVector2D & ITimingTrackDrawContext::GetMousePosition() const
```

Явное объявление · строки 123–123

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-982708"></a>

## ITimingTrackDrawContext::GetHoveredEvent

Source/Developer/TraceInsights/Public/Insights/ViewModels/BaseTimingTrack.h, строка 124 · prototype

```
const TSharedPtr<const ITimingEvent> ITimingTrackDrawContext::GetHoveredEvent() const
```

Явное объявление · строки 124–124

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-982709"></a>

## ITimingTrackDrawContext::GetSelectedEvent

Source/Developer/TraceInsights/Public/Insights/ViewModels/BaseTimingTrack.h, строка 125 · prototype

```
const TSharedPtr<const ITimingEvent> ITimingTrackDrawContext::GetSelectedEvent() const
```

Явное объявление · строки 125–125

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-982710"></a>

## ITimingTrackDrawContext::GetEventFilter

Source/Developer/TraceInsights/Public/Insights/ViewModels/BaseTimingTrack.h, строка 126 · prototype

```
const TSharedPtr<ITimingEventFilter> ITimingTrackDrawContext::GetEventFilter() const
```

Явное объявление · строки 126–126

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-982711"></a>

## ITimingTrackDrawContext::GetDrawContext

Source/Developer/TraceInsights/Public/Insights/ViewModels/BaseTimingTrack.h, строка 127 · prototype

```
UE::Insights::FDrawContext & ITimingTrackDrawContext::GetDrawContext() const
```

Явное объявление · строки 127–127

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-982712"></a>

## ITimingTrackDrawContext::GetHelper

Source/Developer/TraceInsights/Public/Insights/ViewModels/BaseTimingTrack.h, строка 128 · prototype

```
const ITimingViewDrawHelper & ITimingTrackDrawContext::GetHelper() const
```

Явное объявление · строки 128–128

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-982713"></a>

## FBaseTimingTrack::FBaseTimingTrack

Source/Developer/TraceInsights/Public/Insights/ViewModels/BaseTimingTrack.h, строка 140 · function

```
FBaseTimingTrack::FBaseTimingTrack()
```

AST · строки 140–143

```
141 Инициализирует — : Id(GenerateId())
142 Пустое тело функции.
```

<a id="sym-982714"></a>

## FBaseTimingTrack::FBaseTimingTrack

Source/Developer/TraceInsights/Public/Insights/ViewModels/BaseTimingTrack.h, строка 145 · function

```
FBaseTimingTrack::FBaseTimingTrack(const FString & InName)
```

AST · строки 145–149

```
146 Инициализирует — : Id(GenerateId()) , Name(InName)
148 Пустое тело функции.
```

<a id="sym-982715"></a>

## FBaseTimingTrack::FBaseTimingTrack

Source/Developer/TraceInsights/Public/Insights/ViewModels/BaseTimingTrack.h, строка 151 · prototype

```
FBaseTimingTrack::FBaseTimingTrack(const FBaseTimingTrack &)
```

Явное объявление · строки 151–151

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-982716"></a>

## FBaseTimingTrack::~FBaseTimingTrack

Source/Developer/TraceInsights/Public/Insights/ViewModels/BaseTimingTrack.h, строка 153 · prototype

```
FBaseTimingTrack::~FBaseTimingTrack()
```

[Разбор связанной реализации](symbols-0982.md#sym-981009)

<a id="sym-982717"></a>

## FBaseTimingTrack::Reset

Source/Developer/TraceInsights/Public/Insights/ViewModels/BaseTimingTrack.h, строка 156 · function

```
void FBaseTimingTrack::Reset()
```

AST · строки 156–161

```
158 Записывает в PosY значение 0.0f
159 Записывает в Height значение 0.0f
160 Записывает в Flags значение ETimingTrackFlags::IsVisible | ETimingTrackFlags::IsDirty
```

<a id="sym-982718"></a>

## FBaseTimingTrack::GetId

Source/Developer/TraceInsights/Public/Insights/ViewModels/BaseTimingTrack.h, строка 163 · function

```
uint64 FBaseTimingTrack::GetId() const
```

AST · строки 163–163

```
163 Возвращает Id
```

<a id="sym-982719"></a>

## FBaseTimingTrack::GetName

Source/Developer/TraceInsights/Public/Insights/ViewModels/BaseTimingTrack.h, строка 165 · function

```
const FString & FBaseTimingTrack::GetName() const
```

Границы Ctags · строки 165–165

```
165 Возвращает Name
```

<a id="sym-982720"></a>

## FBaseTimingTrack::SetName

Source/Developer/TraceInsights/Public/Insights/ViewModels/BaseTimingTrack.h, строка 166 · function

```
void FBaseTimingTrack::SetName(const FString & InName)
```

Выполняет присваивание Name из InName. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 166–166

```
166 Записывает в Name значение InName
```

<a id="sym-982721"></a>

## FBaseTimingTrack::GetValidLocations

Source/Developer/TraceInsights/Public/Insights/ViewModels/BaseTimingTrack.h, строка 168 · function

```
ETimingTrackLocation FBaseTimingTrack::GetValidLocations() const
```

AST · строки 168–168

```
168 Возвращает ValidLocations
```

<a id="sym-982722"></a>

## FBaseTimingTrack::GetLocation

Source/Developer/TraceInsights/Public/Insights/ViewModels/BaseTimingTrack.h, строка 169 · function

```
ETimingTrackLocation FBaseTimingTrack::GetLocation() const
```

AST · строки 169–169

```
169 Возвращает Location
```

<a id="sym-982723"></a>

## FBaseTimingTrack::SetLocation

Source/Developer/TraceInsights/Public/Insights/ViewModels/BaseTimingTrack.h, строка 170 · prototype

```
void FBaseTimingTrack::SetLocation(ETimingTrackLocation InLocation)
```

[Разбор связанной реализации](symbols-0982.md#sym-981018)

<a id="sym-982724"></a>

## FBaseTimingTrack::OnLocationChanged

Source/Developer/TraceInsights/Public/Insights/ViewModels/BaseTimingTrack.h, строка 171 · function

```
void FBaseTimingTrack::OnLocationChanged()
```

Передаёт управление SetDirtyFlag без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 171–171

```
171 Вызывает SetDirtyFlag()
```

<a id="sym-982725"></a>

## FBaseTimingTrack::GetOrder

Source/Developer/TraceInsights/Public/Insights/ViewModels/BaseTimingTrack.h, строка 173 · function

```
int32 FBaseTimingTrack::GetOrder() const
```

AST · строки 173–173

```
173 Возвращает Order
```

<a id="sym-982726"></a>

## FBaseTimingTrack::SetOrder

Source/Developer/TraceInsights/Public/Insights/ViewModels/BaseTimingTrack.h, строка 174 · function

```
void FBaseTimingTrack::SetOrder(int32 InOrder)
```

Выполняет присваивание Order из InOrder. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 174–174

```
174 Записывает в Order значение InOrder
```

<a id="sym-982727"></a>

## FBaseTimingTrack::GetPosY

Source/Developer/TraceInsights/Public/Insights/ViewModels/BaseTimingTrack.h, строка 176 · function

```
float FBaseTimingTrack::GetPosY() const
```

AST · строки 176–176

```
176 Возвращает PosY
```

<a id="sym-982728"></a>

## FBaseTimingTrack::SetPosY

Source/Developer/TraceInsights/Public/Insights/ViewModels/BaseTimingTrack.h, строка 177 · function

```
void FBaseTimingTrack::SetPosY(float InPosY)
```

Выполняет присваивание PosY из InPosY. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 177–177

```
177 Записывает в PosY значение InPosY
```

<a id="sym-982729"></a>

## FBaseTimingTrack::GetHeight

Source/Developer/TraceInsights/Public/Insights/ViewModels/BaseTimingTrack.h, строка 179 · function

```
float FBaseTimingTrack::GetHeight() const
```

AST · строки 179–179

```
179 Возвращает Height
```

<a id="sym-982730"></a>

## FBaseTimingTrack::SetHeight

Source/Developer/TraceInsights/Public/Insights/ViewModels/BaseTimingTrack.h, строка 180 · function

```
void FBaseTimingTrack::SetHeight(float InHeight)
```

Выполняет присваивание Height из InHeight. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 180–180

```
180 Записывает в Height значение InHeight
```

<a id="sym-982731"></a>

## FBaseTimingTrack::IsVisible

Source/Developer/TraceInsights/Public/Insights/ViewModels/BaseTimingTrack.h, строка 182 · function

```
bool FBaseTimingTrack::IsVisible() const
```

Возвращает результат EnumHasAnyFlags с аргументами Flags, ETimingTrackFlags::IsVisible. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 182–182

```
182 Возвращает EnumHasAnyFlags(Flags, ETimingTrackFlags::IsVisible)
```

<a id="sym-982732"></a>

## FBaseTimingTrack::Show

Source/Developer/TraceInsights/Public/Insights/ViewModels/BaseTimingTrack.h, строка 183 · function

```
void FBaseTimingTrack::Show()
```

AST · строки 183–183

```
183 Обновляет Flags операцией |= с ETimingTrackFlags::IsVisible
183 Вызывает OnVisibilityChanged()
```

<a id="sym-982733"></a>

## FBaseTimingTrack::Hide

Source/Developer/TraceInsights/Public/Insights/ViewModels/BaseTimingTrack.h, строка 184 · function

```
void FBaseTimingTrack::Hide()
```

AST · строки 184–184

```
184 Обновляет Flags операцией &= с ~ETimingTrackFlags::IsVisible
184 Вызывает OnVisibilityChanged()
```

<a id="sym-982734"></a>

## FBaseTimingTrack::ToggleVisibility

Source/Developer/TraceInsights/Public/Insights/ViewModels/BaseTimingTrack.h, строка 185 · function

```
void FBaseTimingTrack::ToggleVisibility()
```

AST · строки 185–185

```
185 Обновляет Flags операцией ^= с ETimingTrackFlags::IsVisible
185 Вызывает OnVisibilityChanged()
```

<a id="sym-982735"></a>

## FBaseTimingTrack::SetVisibilityFlag

Source/Developer/TraceInsights/Public/Insights/ViewModels/BaseTimingTrack.h, строка 186 · function

```
void FBaseTimingTrack::SetVisibilityFlag(bool bIsVisible)
```

AST · строки 186–186

```
186 Операция — bIsVisible ? Show() : Hide()
```

<a id="sym-982736"></a>

## FBaseTimingTrack::OnVisibilityChanged

Source/Developer/TraceInsights/Public/Insights/ViewModels/BaseTimingTrack.h, строка 187 · function

```
void FBaseTimingTrack::OnVisibilityChanged()
```

AST · строки 187–187

```
187 Если (IsVisible())
187   Вызывает SetDirtyFlag()
```

<a id="sym-982737"></a>

## FBaseTimingTrack::IsDirty

Source/Developer/TraceInsights/Public/Insights/ViewModels/BaseTimingTrack.h, строка 189 · function

```
bool FBaseTimingTrack::IsDirty() const
```

Возвращает результат EnumHasAnyFlags с аргументами Flags, ETimingTrackFlags::IsDirty. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 189–189

```
189 Возвращает EnumHasAnyFlags(Flags, ETimingTrackFlags::IsDirty)
```

<a id="sym-982738"></a>

## FBaseTimingTrack::SetDirtyFlag

Source/Developer/TraceInsights/Public/Insights/ViewModels/BaseTimingTrack.h, строка 190 · function

```
void FBaseTimingTrack::SetDirtyFlag()
```

AST · строки 190–190

```
190 Обновляет Flags операцией |= с ETimingTrackFlags::IsDirty
190 Вызывает OnDirtyFlagChanged()
```

<a id="sym-982739"></a>

## FBaseTimingTrack::ClearDirtyFlag

Source/Developer/TraceInsights/Public/Insights/ViewModels/BaseTimingTrack.h, строка 191 · function

```
void FBaseTimingTrack::ClearDirtyFlag()
```

AST · строки 191–191

```
191 Обновляет Flags операцией &= с ~ETimingTrackFlags::IsDirty
191 Вызывает OnDirtyFlagChanged()
```

<a id="sym-982740"></a>

## FBaseTimingTrack::OnDirtyFlagChanged

Source/Developer/TraceInsights/Public/Insights/ViewModels/BaseTimingTrack.h, строка 192 · function

```
void FBaseTimingTrack::OnDirtyFlagChanged()
```

AST · строки 192–192

```
192 Пустое тело функции.
```

<a id="sym-982741"></a>

## FBaseTimingTrack::IsSelected

Source/Developer/TraceInsights/Public/Insights/ViewModels/BaseTimingTrack.h, строка 194 · function

```
bool FBaseTimingTrack::IsSelected() const
```

Возвращает результат EnumHasAnyFlags с аргументами Flags, ETimingTrackFlags::IsSelected. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 194–194

```
194 Возвращает EnumHasAnyFlags(Flags, ETimingTrackFlags::IsSelected)
```

<a id="sym-982742"></a>

## FBaseTimingTrack::Select

Source/Developer/TraceInsights/Public/Insights/ViewModels/BaseTimingTrack.h, строка 195 · function

```
void FBaseTimingTrack::Select()
```

AST · строки 195–195

```
195 Обновляет Flags операцией |= с ETimingTrackFlags::IsSelected
195 Вызывает OnSelectedFlagChanged()
```

<a id="sym-982743"></a>

## FBaseTimingTrack::Unselect

Source/Developer/TraceInsights/Public/Insights/ViewModels/BaseTimingTrack.h, строка 196 · function

```
void FBaseTimingTrack::Unselect()
```

AST · строки 196–196

```
196 Обновляет Flags операцией &= с ~ETimingTrackFlags::IsSelected
196 Вызывает OnSelectedFlagChanged()
```

<a id="sym-982744"></a>

## FBaseTimingTrack::ToggleSelectedFlag

Source/Developer/TraceInsights/Public/Insights/ViewModels/BaseTimingTrack.h, строка 197 · function

```
void FBaseTimingTrack::ToggleSelectedFlag()
```

AST · строки 197–197

```
197 Обновляет Flags операцией ^= с ETimingTrackFlags::IsSelected
197 Вызывает OnSelectedFlagChanged()
```

<a id="sym-982745"></a>

## FBaseTimingTrack::SetSelectedFlag

Source/Developer/TraceInsights/Public/Insights/ViewModels/BaseTimingTrack.h, строка 198 · function

```
void FBaseTimingTrack::SetSelectedFlag(bool bIsSelected)
```

AST · строки 198–198

```
198 Операция — bIsSelected ? Select() : Unselect()
```

<a id="sym-982746"></a>

## FBaseTimingTrack::OnSelectedFlagChanged

Source/Developer/TraceInsights/Public/Insights/ViewModels/BaseTimingTrack.h, строка 199 · function

```
void FBaseTimingTrack::OnSelectedFlagChanged()
```

AST · строки 199–199

```
199 Пустое тело функции.
```

<a id="sym-982747"></a>

## FBaseTimingTrack::IsHovered

Source/Developer/TraceInsights/Public/Insights/ViewModels/BaseTimingTrack.h, строка 201 · function

```
bool FBaseTimingTrack::IsHovered() const
```

Возвращает результат EnumHasAnyFlags с аргументами Flags, ETimingTrackFlags::IsHovered. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 201–201

```
201 Возвращает EnumHasAnyFlags(Flags, ETimingTrackFlags::IsHovered)
```

<a id="sym-982748"></a>

## FBaseTimingTrack::SetHoveredState

Source/Developer/TraceInsights/Public/Insights/ViewModels/BaseTimingTrack.h, строка 202 · function

```
void FBaseTimingTrack::SetHoveredState(bool bIsHovered)
```

AST · строки 202–202

```
202 Операция — bIsHovered ? Flags |= ETimingTrackFlags::IsHovered : Flags &= ~ETimingTrackFlags::IsHovered
```

<a id="sym-982749"></a>

## FBaseTimingTrack::IsHeaderHovered

Source/Developer/TraceInsights/Public/Insights/ViewModels/BaseTimingTrack.h, строка 203 · function

```
bool FBaseTimingTrack::IsHeaderHovered() const
```

Возвращает результат EnumHasAllFlags с аргументами Flags, ETimingTrackFlags::IsHovered | ETimingTrackFlags::IsHeaderHovered. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 203–203

```
203 Возвращает EnumHasAllFlags(Flags, ETimingTrackFlags::IsHovered | ETimingTrackFlags::IsHeaderHovered)
```

<a id="sym-982750"></a>

## FBaseTimingTrack::SetHeaderHoveredState

Source/Developer/TraceInsights/Public/Insights/ViewModels/BaseTimingTrack.h, строка 204 · function

```
void FBaseTimingTrack::SetHeaderHoveredState(bool bIsHeaderHovered)
```

AST · строки 204–204

```
204 Операция — bIsHeaderHovered ? Flags |= ETimingTrackFlags::IsHeaderHovered : Flags &= ~ETimingTrackFlags::IsHeaderHovered
```

<a id="sym-982751"></a>

## FBaseTimingTrack::PreUpdate

Source/Developer/TraceInsights/Public/Insights/ViewModels/BaseTimingTrack.h, строка 211 · function

```
void FBaseTimingTrack::PreUpdate(const ITimingTrackUpdateContext & Context)
```

AST · строки 211–211

```
211 Пустое тело функции.
```

<a id="sym-982752"></a>

## FBaseTimingTrack::Update

Source/Developer/TraceInsights/Public/Insights/ViewModels/BaseTimingTrack.h, строка 215 · function

```
void FBaseTimingTrack::Update(const ITimingTrackUpdateContext & Context)
```

AST · строки 215–215

```
215 Пустое тело функции.
```

<a id="sym-982753"></a>

## FBaseTimingTrack::PostUpdate

Source/Developer/TraceInsights/Public/Insights/ViewModels/BaseTimingTrack.h, строка 219 · function

```
void FBaseTimingTrack::PostUpdate(const ITimingTrackUpdateContext & Context)
```

AST · строки 219–219

```
219 Пустое тело функции.
```

<a id="sym-982754"></a>

## FBaseTimingTrack::PreDraw

Source/Developer/TraceInsights/Public/Insights/ViewModels/BaseTimingTrack.h, строка 224 · function

```
void FBaseTimingTrack::PreDraw(const ITimingTrackDrawContext & Context) const
```

AST · строки 224–224

```
224 Пустое тело функции.
```

<a id="sym-982755"></a>

## FBaseTimingTrack::Draw

Source/Developer/TraceInsights/Public/Insights/ViewModels/BaseTimingTrack.h, строка 227 · function

```
void FBaseTimingTrack::Draw(const ITimingTrackDrawContext & Context) const
```

AST · строки 227–227

```
227 Пустое тело функции.
```

<a id="sym-982756"></a>

## FBaseTimingTrack::DrawEvent

Source/Developer/TraceInsights/Public/Insights/ViewModels/BaseTimingTrack.h, строка 230 · function

```
void FBaseTimingTrack::DrawEvent(const ITimingTrackDrawContext & Context,const ITimingEvent & InTimingEvent,EDrawEventMode InDrawMode) const
```

AST · строки 230–230

```
230 Пустое тело функции.
```

<a id="sym-982757"></a>

## FBaseTimingTrack::PostDraw

Source/Developer/TraceInsights/Public/Insights/ViewModels/BaseTimingTrack.h, строка 233 · function

```
void FBaseTimingTrack::PostDraw(const ITimingTrackDrawContext & Context) const
```

AST · строки 233–233

```
233 Пустое тело функции.
```

<a id="sym-982758"></a>

## FBaseTimingTrack::OnMouseButtonDown

Source/Developer/TraceInsights/Public/Insights/ViewModels/BaseTimingTrack.h, строка 237 · function

```
FReply FBaseTimingTrack::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

Возвращает результат FReply::Unhandled без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 237–237

```
237 Возвращает FReply::Unhandled()
```

<a id="sym-982759"></a>

## FBaseTimingTrack::OnMouseButtonUp

Source/Developer/TraceInsights/Public/Insights/ViewModels/BaseTimingTrack.h, строка 238 · function

```
FReply FBaseTimingTrack::OnMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

Возвращает результат FReply::Unhandled без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 238–238

```
238 Возвращает FReply::Unhandled()
```

<a id="sym-982760"></a>

## FBaseTimingTrack::OnMouseButtonDoubleClick

Source/Developer/TraceInsights/Public/Insights/ViewModels/BaseTimingTrack.h, строка 239 · function

```
FReply FBaseTimingTrack::OnMouseButtonDoubleClick(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

Возвращает результат FReply::Unhandled без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 239–239

```
239 Возвращает FReply::Unhandled()
```

<a id="sym-982761"></a>

## FBaseTimingTrack::BuildContextMenu

Source/Developer/TraceInsights/Public/Insights/ViewModels/BaseTimingTrack.h, строка 241 · prototype

```
void FBaseTimingTrack::BuildContextMenu(FMenuBuilder & MenuBuilder)
```

[Разбор связанной реализации](symbols-0982.md#sym-981010)

<a id="sym-982762"></a>

## FBaseTimingTrack::GetEvent

Source/Developer/TraceInsights/Public/Insights/ViewModels/BaseTimingTrack.h, строка 250 · function

```
const TSharedPtr<const ITimingEvent> FBaseTimingTrack::GetEvent(float InPosX,float InPosY,const FTimingTrackViewport & Viewport) const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 250–250

```
250 Возвращает nullptr
```

<a id="sym-982763"></a>

## FBaseTimingTrack::SearchEvent

Source/Developer/TraceInsights/Public/Insights/ViewModels/BaseTimingTrack.h, строка 253 · function

```
const TSharedPtr<const ITimingEvent> FBaseTimingTrack::SearchEvent(const FTimingEventSearchParameters & InSearchParameters) const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 253–253

```
253 Возвращает nullptr
```

<a id="sym-982764"></a>

## FBaseTimingTrack::GetFilterByEvent

Source/Developer/TraceInsights/Public/Insights/ViewModels/BaseTimingTrack.h, строка 256 · function

```
TSharedPtr<ITimingEventFilter> FBaseTimingTrack::GetFilterByEvent(const TSharedPtr<const ITimingEvent> InTimingEvent) const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 256–256

```
256 Возвращает nullptr
```

<a id="sym-982765"></a>

## FBaseTimingTrack::UpdateEventStats

Source/Developer/TraceInsights/Public/Insights/ViewModels/BaseTimingTrack.h, строка 259 · function

```
void FBaseTimingTrack::UpdateEventStats(ITimingEvent & InOutEvent) const
```

AST · строки 259–259

```
259 Пустое тело функции.
```

<a id="sym-982766"></a>

## FBaseTimingTrack::OnEventHovered

Source/Developer/TraceInsights/Public/Insights/ViewModels/BaseTimingTrack.h, строка 262 · function

```
void FBaseTimingTrack::OnEventHovered(const ITimingEvent & InHoveredEvent) const
```

AST · строки 262–262

```
262 Пустое тело функции.
```

<a id="sym-982767"></a>

## FBaseTimingTrack::OnEventSelected

Source/Developer/TraceInsights/Public/Insights/ViewModels/BaseTimingTrack.h, строка 265 · function

```
void FBaseTimingTrack::OnEventSelected(const ITimingEvent & InSelectedEvent) const
```

AST · строки 265–265

```
265 Пустое тело функции.
```

<a id="sym-982768"></a>

## FBaseTimingTrack::InitTooltip

Source/Developer/TraceInsights/Public/Insights/ViewModels/BaseTimingTrack.h, строка 277 · function

```
void FBaseTimingTrack::InitTooltip(FTooltipDrawState & InOutTooltip,const ITimingEvent & InTooltipEvent) const
```

AST · строки 277–277

```
277 Пустое тело функции.
```

<a id="sym-982769"></a>

## FBaseTimingTrack::OnClipboardCopyEvent

Source/Developer/TraceInsights/Public/Insights/ViewModels/BaseTimingTrack.h, строка 280 · function

```
void FBaseTimingTrack::OnClipboardCopyEvent(const ITimingEvent & InSelectedEvent) const
```

AST · строки 280–280

```
280 Пустое тело функции.
```

<a id="sym-982770"></a>

## FBaseTimingTrack::GetChildTracks

Source/Developer/TraceInsights/Public/Insights/ViewModels/BaseTimingTrack.h, строка 295 · function

```
TArrayView<const TSharedRef<FBaseTimingTrack>> FBaseTimingTrack::GetChildTracks() const
```

AST · строки 295–295

```
295 Возвращает ChildTracks
```

<a id="sym-982771"></a>

## FBaseTimingTrack::GetChildTracks

Source/Developer/TraceInsights/Public/Insights/ViewModels/BaseTimingTrack.h, строка 296 · function

```
TArrayView<TSharedRef<FBaseTimingTrack>> FBaseTimingTrack::GetChildTracks()
```

AST · строки 296–296

```
296 Возвращает ChildTracks
```

<a id="sym-982772"></a>

## FBaseTimingTrack::AddChildTrack

Source/Developer/TraceInsights/Public/Insights/ViewModels/BaseTimingTrack.h, строка 305 · prototype

```
void FBaseTimingTrack::AddChildTrack(TSharedRef<FBaseTimingTrack> Track)
```

[Разбор связанной реализации](symbols-0982.md#sym-981011)

Комментарий исходника

```
Adds a child track to this track.
Note that this operation is idempotent. Calling this with the same track twice will only
add the track once.

@note This invalidates the result of `GetChildTracks`.
```

<a id="sym-982773"></a>

## FBaseTimingTrack::AddChildTrack

Source/Developer/TraceInsights/Public/Insights/ViewModels/BaseTimingTrack.h, строка 311 · prototype

```
void FBaseTimingTrack::AddChildTrack(TSharedRef<FBaseTimingTrack> Track,int32 Index)
```

[Разбор связанной реализации](symbols-0982.md#sym-981012)

Комментарий исходника

```
Inserts a child track to this track at the specified index.
@note This invalidates the result of `GetChildTracks`.
```

<a id="sym-982774"></a>

## FBaseTimingTrack::RemoveChildTrack

Source/Developer/TraceInsights/Public/Insights/ViewModels/BaseTimingTrack.h, строка 318 · prototype

```
void FBaseTimingTrack::RemoveChildTrack(TSharedRef<FBaseTimingTrack> Track)
```

[Разбор связанной реализации](symbols-0982.md#sym-981013)

Комментарий исходника

```
Removes the provided track from this track's child tracks.

@note This invalidates the result of `GetChildTracks`.
```

<a id="sym-982775"></a>

## FBaseTimingTrack::FindChildTrackOfType

Source/Developer/TraceInsights/Public/Insights/ViewModels/BaseTimingTrack.h, строка 331 · prototype

```
TSharedPtr<FBaseTimingTrack> FBaseTimingTrack::FindChildTrackOfType(FName TrackTypeName)
```

[Разбор связанной реализации](symbols-0982.md#sym-981014)

Комментарий исходника

```
Returns the first child track with the same type name.
Note that the type name is matched exactly (without considering inheritance.)
You should generally prefer the templated version over this.
```

<a id="sym-982776"></a>

## FBaseTimingTrack::FindChildTrackOfType

Source/Developer/TraceInsights/Public/Insights/ViewModels/BaseTimingTrack.h, строка 339 · function

```
TSharedPtr<T> FBaseTimingTrack::FindChildTrackOfType()
```

AST · строки 339–342

```
341 Возвращает StaticCastSharedPtr<T>(FindChildTrackOfType(T::GetStaticTypeName()))
```

<a id="sym-982777"></a>

## FBaseTimingTrack::SetParentTrack

Source/Developer/TraceInsights/Public/Insights/ViewModels/BaseTimingTrack.h, строка 344 · function

```
void FBaseTimingTrack::SetParentTrack(TWeakPtr<FBaseTimingTrack> InTrack)
```

Выполняет присваивание ParentTrack из InTrack. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 344–344

```
344 Записывает в ParentTrack значение InTrack
```

<a id="sym-982778"></a>

## FBaseTimingTrack::GetParentTrack

Source/Developer/TraceInsights/Public/Insights/ViewModels/BaseTimingTrack.h, строка 345 · function

```
TWeakPtr<FBaseTimingTrack> FBaseTimingTrack::GetParentTrack() const
```

AST · строки 345–345

```
345 Возвращает ParentTrack
```

<a id="sym-982779"></a>

## FBaseTimingTrack::IsChildTrack

Source/Developer/TraceInsights/Public/Insights/ViewModels/BaseTimingTrack.h, строка 346 · function

```
bool FBaseTimingTrack::IsChildTrack() const
```

Возвращает результат ParentTrack.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 346–346

```
346 Возвращает ParentTrack.IsValid()
```

<a id="sym-982780"></a>

## FBaseTimingTrack::GetChildTracksTopHeight

Source/Developer/TraceInsights/Public/Insights/ViewModels/BaseTimingTrack.h, строка 348 · prototype

```
float FBaseTimingTrack::GetChildTracksTopHeight(const FTimingViewLayout & Layout) const
```

[Разбор связанной реализации](symbols-0982.md#sym-981016)

<a id="sym-982781"></a>

## FBaseTimingTrack::UpdateChildTracksPosY

Source/Developer/TraceInsights/Public/Insights/ViewModels/BaseTimingTrack.h, строка 349 · prototype

```
void FBaseTimingTrack::UpdateChildTracksPosY(const FTimingViewLayout & Layout)
```

[Разбор связанной реализации](symbols-0982.md#sym-981017)

<a id="sym-982782"></a>

## FBaseTimingTrack::GetChildTrack

Source/Developer/TraceInsights/Public/Insights/ViewModels/BaseTimingTrack.h, строка 353 · prototype

```
TSharedPtr<FBaseTimingTrack> FBaseTimingTrack::GetChildTrack() const
```

[Разбор связанной реализации](symbols-0982.md#sym-981019)

Комментарий исходника

```
Legacy API supporting a single track. Do not use in new code.
```

<a id="sym-982783"></a>

## FBaseTimingTrack::SetChildTrack

Source/Developer/TraceInsights/Public/Insights/ViewModels/BaseTimingTrack.h, строка 355 · prototype

```
void FBaseTimingTrack::SetChildTrack(TSharedPtr<FBaseTimingTrack> InTrack)
```

[Разбор связанной реализации](symbols-0982.md#sym-981020)

<a id="sym-982784"></a>

## FBaseTimingTrack::SetFilterConfigurator

Source/Developer/TraceInsights/Public/Insights/ViewModels/BaseTimingTrack.h, строка 357 · function

```
void FBaseTimingTrack::SetFilterConfigurator(TSharedPtr<UE::Insights::FFilterConfigurator> InFilterConfigurator)
```

AST · строки 357–357

```
357 Пустое тело функции.
```

<a id="sym-982785"></a>

## FBaseTimingTrack::SetValidLocations

Source/Developer/TraceInsights/Public/Insights/ViewModels/BaseTimingTrack.h, строка 366 · function

```
void FBaseTimingTrack::SetValidLocations(ETimingTrackLocation InValidLocations)
```

Выполняет присваивание ValidLocations из InValidLocations. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 366–366

```
366 Записывает в ValidLocations значение InValidLocations
```

<a id="sym-982786"></a>

## FBaseTimingTrack::GenerateId

Source/Developer/TraceInsights/Public/Insights/ViewModels/BaseTimingTrack.h, строка 367 · function

```
uint64 FBaseTimingTrack::GenerateId()
```

AST · строки 367–367

```
367 Возвращает IdGenerator++
```

<a id="sym-982787"></a>

## FGraphValueViewport::GetBaselineY

Source/Developer/TraceInsights/Public/Insights/ViewModels/GraphSeries.h, строка 38 · function

```
double FGraphValueViewport::GetBaselineY() const
```

AST · строки 38–38

```
38 Возвращает BaselineY
```

<a id="sym-982788"></a>

## FGraphValueViewport::SetBaselineY

Source/Developer/TraceInsights/Public/Insights/ViewModels/GraphSeries.h, строка 39 · function

```
void FGraphValueViewport::SetBaselineY(const double InBaselineY)
```

Выполняет присваивание BaselineY из InBaselineY. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 39–39

```
39 Записывает в BaselineY значение InBaselineY
```

<a id="sym-982789"></a>

## FGraphValueViewport::GetScaleY

Source/Developer/TraceInsights/Public/Insights/ViewModels/GraphSeries.h, строка 44 · function

```
double FGraphValueViewport::GetScaleY() const
```

AST · строки 44–44

```
44 Возвращает ScaleY
```

<a id="sym-982790"></a>

## FGraphValueViewport::SetScaleY

Source/Developer/TraceInsights/Public/Insights/ViewModels/GraphSeries.h, строка 45 · function

```
void FGraphValueViewport::SetScaleY(const double InScaleY)
```

Выполняет присваивание ScaleY из InScaleY. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 45–45

```
45 Записывает в ScaleY значение InScaleY
```

<a id="sym-982791"></a>

## FGraphValueViewport::GetYForValue

Source/Developer/TraceInsights/Public/Insights/ViewModels/GraphSeries.h, строка 52 · function

```
float FGraphValueViewport::GetYForValue(double Value) const
```

AST · строки 52–55

```
54 Возвращает static_cast<float>(BaselineY - Value * ScaleY)
```

<a id="sym-982792"></a>

## FGraphValueViewport::GetRoundedYForValue

Source/Developer/TraceInsights/Public/Insights/ViewModels/GraphSeries.h, строка 56 · function

```
float FGraphValueViewport::GetRoundedYForValue(double Value) const
```

AST · строки 56–59

```
58 Возвращает FMath::RoundToFloat(FMath::Clamp<float>(GetYForValue(Value), -FLT_MAX, FLT_MAX))
```

<a id="sym-982793"></a>

## FGraphValueViewport::GetValueForY

Source/Developer/TraceInsights/Public/Insights/ViewModels/GraphSeries.h, строка 65 · function

```
double FGraphValueViewport::GetValueForY(float Y) const
```

AST · строки 65–68

```
67 Возвращает (BaselineY - static_cast<double>(Y)) / ScaleY
```

<a id="sym-982794"></a>

## FGraphSeries::FGraphSeries

Source/Developer/TraceInsights/Public/Insights/ViewModels/GraphSeries.h, строка 93 · prototype

```
UE_API FGraphSeries::FGraphSeries()
```

Реализация для этой записи пока не установлена.

<a id="sym-982795"></a>

## FGraphSeries::~FGraphSeries

Source/Developer/TraceInsights/Public/Insights/ViewModels/GraphSeries.h, строка 94 · prototype

```
UE_API FGraphSeries::~FGraphSeries()
```

[Разбор связанной реализации](symbols-0982.md#sym-981034)

<a id="sym-982796"></a>

## FGraphSeries::GetName

Source/Developer/TraceInsights/Public/Insights/ViewModels/GraphSeries.h, строка 96 · function

```
const FText & FGraphSeries::GetName() const
```

Границы Ctags · строки 96–96

```
96 Возвращает Name
```

<a id="sym-982797"></a>

## FGraphSeries::SetName

Source/Developer/TraceInsights/Public/Insights/ViewModels/GraphSeries.h, строка 97 · function

```
void FGraphSeries::SetName(const TCHAR * InName)
```

AST · строки 97–97

```
97 Записывает в Name значение FText::FromString(InName)
```

<a id="sym-982798"></a>

## FGraphSeries::SetName

Source/Developer/TraceInsights/Public/Insights/ViewModels/GraphSeries.h, строка 98 · function

```
void FGraphSeries::SetName(const FString & InName)
```

AST · строки 98–98

```
98 Записывает в Name значение FText::FromString(InName)
```

<a id="sym-982799"></a>

## FGraphSeries::SetName

Source/Developer/TraceInsights/Public/Insights/ViewModels/GraphSeries.h, строка 99 · function

```
void FGraphSeries::SetName(const FText & InName)
```

Выполняет присваивание Name из InName. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 99–99

```
99 Записывает в Name значение InName
```

<a id="sym-982800"></a>

## FGraphSeries::GetDescription

Source/Developer/TraceInsights/Public/Insights/ViewModels/GraphSeries.h, строка 101 · function

```
const FText & FGraphSeries::GetDescription() const
```

Границы Ctags · строки 101–101

```
101 Возвращает Description
```

<a id="sym-982801"></a>

## FGraphSeries::SetDescription

Source/Developer/TraceInsights/Public/Insights/ViewModels/GraphSeries.h, строка 102 · function

```
void FGraphSeries::SetDescription(const TCHAR * InDescription)
```

AST · строки 102–102

```
102 Записывает в Description значение FText::FromString(InDescription)
```

<a id="sym-982802"></a>

## FGraphSeries::SetDescription

Source/Developer/TraceInsights/Public/Insights/ViewModels/GraphSeries.h, строка 103 · function

```
void FGraphSeries::SetDescription(const FString & InDescription)
```

AST · строки 103–103

```
103 Записывает в Description значение FText::FromString(InDescription)
```

<a id="sym-982803"></a>

## FGraphSeries::SetDescription

Source/Developer/TraceInsights/Public/Insights/ViewModels/GraphSeries.h, строка 104 · function

```
void FGraphSeries::SetDescription(const FText & InDescription)
```

Выполняет присваивание Description из InDescription. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 104–104

```
104 Записывает в Description значение InDescription
```

<a id="sym-982804"></a>

## FGraphSeries::IsVisible

Source/Developer/TraceInsights/Public/Insights/ViewModels/GraphSeries.h, строка 106 · function

```
bool FGraphSeries::IsVisible() const
```

AST · строки 106–106

```
106 Возвращает bIsVisible
```

<a id="sym-982805"></a>

## FGraphSeries::SetVisibility

Source/Developer/TraceInsights/Public/Insights/ViewModels/GraphSeries.h, строка 107 · function

```
void FGraphSeries::SetVisibility(bool bOnOff)
```

Выполняет присваивание bIsVisible из bOnOff. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 107–107

```
107 Записывает в bIsVisible значение bOnOff
```

<a id="sym-982806"></a>

## FGraphSeries::IsDirty

Source/Developer/TraceInsights/Public/Insights/ViewModels/GraphSeries.h, строка 109 · function

```
bool FGraphSeries::IsDirty() const
```

AST · строки 109–109

```
109 Возвращает bIsDirty
```

<a id="sym-982807"></a>

## FGraphSeries::SetDirtyFlag

Source/Developer/TraceInsights/Public/Insights/ViewModels/GraphSeries.h, строка 110 · function

```
void FGraphSeries::SetDirtyFlag()
```

Выполняет присваивание bIsDirty из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 110–110

```
110 Записывает в bIsDirty значение true
```

<a id="sym-982808"></a>

## FGraphSeries::ClearDirtyFlag

Source/Developer/TraceInsights/Public/Insights/ViewModels/GraphSeries.h, строка 111 · function

```
void FGraphSeries::ClearDirtyFlag()
```

Выполняет присваивание bIsDirty из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 111–111

```
111 Записывает в bIsDirty значение false
```

<a id="sym-982809"></a>

## FGraphSeries::GetColor

Source/Developer/TraceInsights/Public/Insights/ViewModels/GraphSeries.h, строка 113 · function

```
const FLinearColor & FGraphSeries::GetColor() const
```

Границы Ctags · строки 113–113

```
113 Возвращает Color
```

<a id="sym-982810"></a>

## FGraphSeries::GetFillColor

Source/Developer/TraceInsights/Public/Insights/ViewModels/GraphSeries.h, строка 114 · function

```
const FLinearColor & FGraphSeries::GetFillColor() const
```

Границы Ctags · строки 114–114

```
114 Возвращает FillColor
```

<a id="sym-982811"></a>

## FGraphSeries::GetBorderColor

Source/Developer/TraceInsights/Public/Insights/ViewModels/GraphSeries.h, строка 115 · function

```
const FLinearColor & FGraphSeries::GetBorderColor() const
```

Границы Ctags · строки 115–115

```
115 Возвращает BorderColor
```

<a id="sym-982812"></a>

## FGraphSeries::SetColor

Source/Developer/TraceInsights/Public/Insights/ViewModels/GraphSeries.h, строка 117 · function

```
void FGraphSeries::SetColor(const FLinearColor & InColor)
```

AST · строки 117–125

```
119 Записывает в Color значение InColor
120 Записывает в FillColor значение InColor.CopyWithNewOpacity(0.1f)
121 Записывает в BorderColor значение FLinearColor(FMath::Min(InColor.R + 0.4f, 1.0f), FMath::Min(InColor.G + 0.4f, 1.0f), FMath::Min(InColor.B + 0.4f, 1.0f), InColor.A)
```

<a id="sym-982813"></a>

## FGraphSeries::SetColor

Source/Developer/TraceInsights/Public/Insights/ViewModels/GraphSeries.h, строка 127 · function

```
void FGraphSeries::SetColor(const FLinearColor & InColor,const FLinearColor & InBorderColor)
```

AST · строки 127–132

```
129 Записывает в Color значение InColor
130 Записывает в FillColor значение InColor.CopyWithNewOpacity(0.5f)
131 Записывает в BorderColor значение InBorderColor
```

<a id="sym-982814"></a>

## FGraphSeries::SetColor

Source/Developer/TraceInsights/Public/Insights/ViewModels/GraphSeries.h, строка 134 · function

```
void FGraphSeries::SetColor(const FLinearColor & InColor,const FLinearColor & InBorderColor,const FLinearColor & InFillColor)
```

AST · строки 134–139

```
136 Записывает в Color значение InColor
137 Записывает в FillColor значение InFillColor
138 Записывает в BorderColor значение InBorderColor
```

<a id="sym-982815"></a>

## FGraphSeries::HasEventDuration

Source/Developer/TraceInsights/Public/Insights/ViewModels/GraphSeries.h, строка 141 · function

```
bool FGraphSeries::HasEventDuration() const
```

AST · строки 141–141

```
141 Возвращает bHasEventDuration
```

<a id="sym-982816"></a>

## FGraphSeries::SetHasEventDuration

Source/Developer/TraceInsights/Public/Insights/ViewModels/GraphSeries.h, строка 142 · function

```
void FGraphSeries::SetHasEventDuration(bool bOnOff)
```

Выполняет присваивание bHasEventDuration из bOnOff. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 142–142

```
142 Записывает в bHasEventDuration значение bOnOff
```

<a id="sym-982817"></a>

## FGraphSeries::IsAutoZoomEnabled

Source/Developer/TraceInsights/Public/Insights/ViewModels/GraphSeries.h, строка 144 · function

```
bool FGraphSeries::IsAutoZoomEnabled() const
```

AST · строки 144–144

```
144 Возвращает bAutoZoom
```

<a id="sym-982818"></a>

## FGraphSeries::EnableAutoZoom

Source/Developer/TraceInsights/Public/Insights/ViewModels/GraphSeries.h, строка 145 · function

```
void FGraphSeries::EnableAutoZoom()
```

Выполняет присваивание bAutoZoom из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 145–145

```
145 Записывает в bAutoZoom значение true
```

<a id="sym-982819"></a>

## FGraphSeries::DisableAutoZoom

Source/Developer/TraceInsights/Public/Insights/ViewModels/GraphSeries.h, строка 146 · function

```
void FGraphSeries::DisableAutoZoom()
```

Выполняет присваивание bAutoZoom из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 146–146

```
146 Записывает в bAutoZoom значение false
```

<a id="sym-982820"></a>

## FGraphSeries::IsAutoZoomDirty

Source/Developer/TraceInsights/Public/Insights/ViewModels/GraphSeries.h, строка 148 · function

```
bool FGraphSeries::IsAutoZoomDirty() const
```

AST · строки 148–148

```
148 Возвращает bIsAutoZoomDirty
```

<a id="sym-982821"></a>

## FGraphSeries::SetAutoZoomDirty

Source/Developer/TraceInsights/Public/Insights/ViewModels/GraphSeries.h, строка 149 · function

```
void FGraphSeries::SetAutoZoomDirty()
```

Выполняет присваивание bIsAutoZoomDirty из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 149–149

```
149 Записывает в bIsAutoZoomDirty значение true
```

<a id="sym-982822"></a>

## FGraphSeries::ResetAutoZoomDirty

Source/Developer/TraceInsights/Public/Insights/ViewModels/GraphSeries.h, строка 150 · function

```
void FGraphSeries::ResetAutoZoomDirty()
```

Выполняет присваивание bIsAutoZoomDirty из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 150–150

```
150 Записывает в bIsAutoZoomDirty значение false
```

<a id="sym-982823"></a>

## FGraphSeries::IsUsingSharedViewport

Source/Developer/TraceInsights/Public/Insights/ViewModels/GraphSeries.h, строка 152 · function

```
bool FGraphSeries::IsUsingSharedViewport() const
```

AST · строки 152–152

```
152 Возвращает bUseSharedViewport
```

<a id="sym-982824"></a>

## FGraphSeries::EnableSharedViewport

Source/Developer/TraceInsights/Public/Insights/ViewModels/GraphSeries.h, строка 153 · function

```
void FGraphSeries::EnableSharedViewport()
```

Выполняет присваивание bUseSharedViewport из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 153–153

```
153 Записывает в bUseSharedViewport значение true
```

<a id="sym-982825"></a>

## FGraphSeries::HasHighThresholdValue

Source/Developer/TraceInsights/Public/Insights/ViewModels/GraphSeries.h, строка 155 · function

```
bool FGraphSeries::HasHighThresholdValue() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 155–155

```
155 Возвращает false
```

<a id="sym-982826"></a>

## FGraphSeries::GetHighThresholdValue

Source/Developer/TraceInsights/Public/Insights/ViewModels/GraphSeries.h, строка 156 · function

```
double FGraphSeries::GetHighThresholdValue() const
```

AST · строки 156–156

```
156 Возвращает +std::numeric_limits<double>::infinity()
```

<a id="sym-982827"></a>

## FGraphSeries::SetHighThresholdValue

Source/Developer/TraceInsights/Public/Insights/ViewModels/GraphSeries.h, строка 157 · function

```
void FGraphSeries::SetHighThresholdValue(double InValue)
```

AST · строки 157–157

```
157 Пустое тело функции.
```

<a id="sym-982828"></a>

## FGraphSeries::ResetHighThresholdValue

Source/Developer/TraceInsights/Public/Insights/ViewModels/GraphSeries.h, строка 158 · function

```
void FGraphSeries::ResetHighThresholdValue()
```

AST · строки 158–158

```
158 Пустое тело функции.
```

<a id="sym-982829"></a>

## FGraphSeries::HasLowThresholdValue

Source/Developer/TraceInsights/Public/Insights/ViewModels/GraphSeries.h, строка 160 · function

```
bool FGraphSeries::HasLowThresholdValue() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 160–160

```
160 Возвращает false
```

<a id="sym-982830"></a>

## FGraphSeries::GetLowThresholdValue

Source/Developer/TraceInsights/Public/Insights/ViewModels/GraphSeries.h, строка 161 · function

```
double FGraphSeries::GetLowThresholdValue() const
```

AST · строки 161–161

```
161 Возвращает -std::numeric_limits<double>::infinity()
```

<a id="sym-982831"></a>

## FGraphSeries::SetLowThresholdValue

Source/Developer/TraceInsights/Public/Insights/ViewModels/GraphSeries.h, строка 162 · function

```
void FGraphSeries::SetLowThresholdValue(double InValue)
```

AST · строки 162–162

```
162 Пустое тело функции.
```

<a id="sym-982832"></a>

## FGraphSeries::ResetLowThresholdValue

Source/Developer/TraceInsights/Public/Insights/ViewModels/GraphSeries.h, строка 163 · function

```
void FGraphSeries::ResetLowThresholdValue()
```

AST · строки 163–163

```
163 Пустое тело функции.
```

<a id="sym-982833"></a>

## FGraphSeries::GetBaselineY

Source/Developer/TraceInsights/Public/Insights/ViewModels/GraphSeries.h, строка 171 · function

```
double FGraphSeries::GetBaselineY() const
```

Возвращает результат ValueViewport.GetBaselineY без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 171–171

```
171 Возвращает ValueViewport.GetBaselineY()
```

<a id="sym-982834"></a>

## FGraphSeries::SetBaselineY

Source/Developer/TraceInsights/Public/Insights/ViewModels/GraphSeries.h, строка 172 · function

```
void FGraphSeries::SetBaselineY(const double InBaselineY)
```

Передаёт управление ValueViewport.SetBaselineY с аргументами InBaselineY. Сам вызов записан как отдельная инструкция.

AST · строки 172–172

```
172 Вызывает ValueViewport.SetBaselineY(InBaselineY)
```

<a id="sym-982835"></a>

## FGraphSeries::GetScaleY

Source/Developer/TraceInsights/Public/Insights/ViewModels/GraphSeries.h, строка 177 · function

```
double FGraphSeries::GetScaleY() const
```

Возвращает результат ValueViewport.GetScaleY без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 177–177

```
177 Возвращает ValueViewport.GetScaleY()
```

<a id="sym-982836"></a>

## FGraphSeries::SetScaleY

Source/Developer/TraceInsights/Public/Insights/ViewModels/GraphSeries.h, строка 178 · function

```
void FGraphSeries::SetScaleY(const double InScaleY)
```

AST · строки 178–178

```
178 Вызывает ValueViewport.SetScaleY(FMath::Max(InScaleY, DBL_EPSILON))
```

<a id="sym-982837"></a>

## FGraphSeries::GetYForValue

Source/Developer/TraceInsights/Public/Insights/ViewModels/GraphSeries.h, строка 185 · function

```
float FGraphSeries::GetYForValue(double Value) const
```

Возвращает результат ValueViewport.GetYForValue с аргументами Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 185–185

```
185 Возвращает ValueViewport.GetYForValue(Value)
```

<a id="sym-982838"></a>

## FGraphSeries::GetRoundedYForValue

Source/Developer/TraceInsights/Public/Insights/ViewModels/GraphSeries.h, строка 186 · function

```
float FGraphSeries::GetRoundedYForValue(double Value) const
```

Возвращает результат ValueViewport.GetRoundedYForValue с аргументами Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 186–186

```
186 Возвращает ValueViewport.GetRoundedYForValue(Value)
```

<a id="sym-982839"></a>

## FGraphSeries::GetValueForY

Source/Developer/TraceInsights/Public/Insights/ViewModels/GraphSeries.h, строка 192 · function

```
double FGraphSeries::GetValueForY(float Y) const
```

Возвращает результат ValueViewport.GetValueForY с аргументами Y. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 192–192

```
192 Возвращает ValueViewport.GetValueForY(Y)
```

<a id="sym-982840"></a>

## FGraphSeries::ComputeBaselineAndScale

Source/Developer/TraceInsights/Public/Insights/ViewModels/GraphSeries.h, строка 199 · function

```
void FGraphSeries::ComputeBaselineAndScale(const double InLowValue,const double InHighValue,const float InTopY,const float InBottomY,double & OutBaselineY,double & OutScaleY) const
```

AST · строки 199–207

```
201 Вызывает ensure(InLowValue < InHighValue)
202 Вызывает ensure(InTopY <= InBottomY)
203 Объявляет — const double InvRange = 1.0 / (InHighValue - InLowValue);
204 Записывает в OutScaleY значение static_cast<double>(InBottomY - InTopY) * InvRange
206 Записывает в OutBaselineY значение static_cast<double>(InTopY) + InHighValue * OutScaleY
```

<a id="sym-982841"></a>

## FGraphSeries::GetEvent

Source/Developer/TraceInsights/Public/Insights/ViewModels/GraphSeries.h, строка 220 · prototype

```
UE_API const FGraphSeriesEvent * FGraphSeries::GetEvent(const float PosX,const float PosY,const FTimingTrackViewport & Viewport,bool bCheckLine,bool bCheckBox) const
```

[Разбор связанной реализации](symbols-0982.md#sym-981035)

Комментарий исходника

```
@param X The horizontal coordinate of the point tested; in Slate pixels (local graph coordinates)
@param Y The vertical coordinate of the point tested; in Slate pixels (local graph coordinates)
@param Viewport The timing viewport used to transform time in local graph coordinates
@param bCheckLine If needs to check the bounding box of the horizontal line (determined by duration of event and value) or only the bounding box of the visual point
@param bCheckBox If needs to check the bounding box of the entire visual box (determined by duration of event, value and baseline)
@return A pointer to an Event located at (X, Y) coordinates, if any; nullptr if no event is located at respective coordinates
The returned pointer is valid only temporary until next Reset() or next usage of FGraphTrackBuilder for this series/track.
```

<a id="sym-982842"></a>

## FGraphSeries::UpdateAutoZoom

Source/Developer/TraceInsights/Public/Insights/ViewModels/GraphSeries.h, строка 223 · prototype

```
UE_API void FGraphSeries::UpdateAutoZoom(const float InTopY,const float InBottomY,const double InMinEventValue,const double InMaxEventValue,const bool bIsAutoZoomAnimated=true)
```

[Разбор связанной реализации](symbols-0982.md#sym-981038)

Комментарий исходника

```
Updates the track's auto-zoom. Does nothing if IsAutoZoomEnabled() is false.
```

<a id="sym-982843"></a>

## FGraphSeries::UpdateAutoZoomEx

Source/Developer/TraceInsights/Public/Insights/ViewModels/GraphSeries.h, строка 226 · prototype

```
UE_API bool FGraphSeries::UpdateAutoZoomEx(const float InTopY,const float InBottomY,const double InMinEventValue,const double InMaxEventValue,const bool bIsAutoZoomAnimated)
```

[Разбор связанной реализации](symbols-0982.md#sym-981037)

Комментарий исходника

```
Updates the track's auto-zoom. Returns true if viewport was changed. Sets bIsAutoZoomDirty=true if needs another update.
```

<a id="sym-982844"></a>

## FGraphSeries::FormatValue

Source/Developer/TraceInsights/Public/Insights/ViewModels/GraphSeries.h, строка 228 · prototype

```
UE_API FString FGraphSeries::FormatValue(double Value) const
```

[Разбор связанной реализации](symbols-0982.md#sym-981036)

<a id="sym-982845"></a>

## ENUM_CLASS_FLAGS

Source/Developer/TraceInsights/Public/Insights/ViewModels/GraphTrack.h, строка 51 · prototype

```
ENUM_CLASS_FLAGS(EGraphOptions)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-982846"></a>

## FGraphTrack::FGraphTrack

Source/Developer/TraceInsights/Public/Insights/ViewModels/GraphTrack.h, строка 70 · prototype

```
UE_API FGraphTrack::FGraphTrack()
```

Реализация для этой записи пока не установлена.

<a id="sym-982847"></a>

## FGraphTrack::FGraphTrack

Source/Developer/TraceInsights/Public/Insights/ViewModels/GraphTrack.h, строка 71 · prototype

```
UE_API FGraphTrack::FGraphTrack(const FString & InName)
```

[Разбор связанной реализации](symbols-0982.md#sym-981040)

<a id="sym-982848"></a>

## FGraphTrack::~FGraphTrack

Source/Developer/TraceInsights/Public/Insights/ViewModels/GraphTrack.h, строка 72 · prototype

```
UE_API FGraphTrack::~FGraphTrack()
```

[Разбор связанной реализации](symbols-0982.md#sym-981041)

<a id="sym-982849"></a>

## FGraphTrack::GetEnabledOptions

Source/Developer/TraceInsights/Public/Insights/ViewModels/GraphTrack.h, строка 77 · function

```
EGraphOptions FGraphTrack::GetEnabledOptions() const
```

AST · строки 77–77

```
77 Возвращает EnabledOptions
```

<a id="sym-982850"></a>

## FGraphTrack::SetEnabledOptions

Source/Developer/TraceInsights/Public/Insights/ViewModels/GraphTrack.h, строка 78 · function

```
void FGraphTrack::SetEnabledOptions(EGraphOptions Options)
```

Выполняет присваивание EnabledOptions из Options. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 78–78

```
78 Записывает в EnabledOptions значение Options
```

<a id="sym-982851"></a>

## FGraphTrack::AreAllOptionsEnabled

Source/Developer/TraceInsights/Public/Insights/ViewModels/GraphTrack.h, строка 80 · function

```
bool FGraphTrack::AreAllOptionsEnabled(EGraphOptions Options) const
```

Возвращает результат EnumHasAllFlags с аргументами EnabledOptions, Options. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 80–80

```
80 Возвращает EnumHasAllFlags(EnabledOptions, Options)
```

<a id="sym-982852"></a>

## FGraphTrack::IsAnyOptionEnabled

Source/Developer/TraceInsights/Public/Insights/ViewModels/GraphTrack.h, строка 81 · function

```
bool FGraphTrack::IsAnyOptionEnabled(EGraphOptions Options) const
```

Возвращает результат EnumHasAnyFlags с аргументами EnabledOptions, Options. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 81–81

```
81 Возвращает EnumHasAnyFlags(EnabledOptions, Options)
```

<a id="sym-982853"></a>

## FGraphTrack::EnableOptions

Source/Developer/TraceInsights/Public/Insights/ViewModels/GraphTrack.h, строка 82 · function

```
void FGraphTrack::EnableOptions(EGraphOptions Options)
```

AST · строки 82–82

```
82 Обновляет EnabledOptions операцией |= с Options
```

<a id="sym-982854"></a>

## FGraphTrack::DisableOptions

Source/Developer/TraceInsights/Public/Insights/ViewModels/GraphTrack.h, строка 83 · function

```
void FGraphTrack::DisableOptions(EGraphOptions Options)
```

AST · строки 83–83

```
83 Обновляет EnabledOptions операцией &= с ~Options
```

<a id="sym-982855"></a>

## FGraphTrack::ToggleOptions

Source/Developer/TraceInsights/Public/Insights/ViewModels/GraphTrack.h, строка 84 · function

```
void FGraphTrack::ToggleOptions(EGraphOptions Options)
```

AST · строки 84–84

```
84 Обновляет EnabledOptions операцией ^= с Options
```

<a id="sym-982856"></a>

## FGraphTrack::GetVisibleOptions

Source/Developer/TraceInsights/Public/Insights/ViewModels/GraphTrack.h, строка 86 · function

```
EGraphOptions FGraphTrack::GetVisibleOptions() const
```

AST · строки 86–86

```
86 Возвращает VisibleOptions
```

<a id="sym-982857"></a>

## FGraphTrack::SetVisibleOptions

Source/Developer/TraceInsights/Public/Insights/ViewModels/GraphTrack.h, строка 87 · function

```
void FGraphTrack::SetVisibleOptions(EGraphOptions Options)
```

Выполняет присваивание VisibleOptions из Options. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 87–87

```
87 Записывает в VisibleOptions значение Options
```

<a id="sym-982858"></a>

## FGraphTrack::GetEditableOptions

Source/Developer/TraceInsights/Public/Insights/ViewModels/GraphTrack.h, строка 89 · function

```
EGraphOptions FGraphTrack::GetEditableOptions() const
```

AST · строки 89–89

```
89 Возвращает EditableOptions
```

<a id="sym-982859"></a>

## FGraphTrack::SetEditableOptions

Source/Developer/TraceInsights/Public/Insights/ViewModels/GraphTrack.h, строка 90 · function

```
void FGraphTrack::SetEditableOptions(EGraphOptions Options)
```

Выполняет присваивание EditableOptions из Options. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 90–90

```
90 Записывает в EditableOptions значение Options
```

<a id="sym-982860"></a>

## FGraphTrack::Reset

Source/Developer/TraceInsights/Public/Insights/ViewModels/GraphTrack.h, строка 95 · prototype

```
UE_API void FGraphTrack::Reset()
```

[Разбор связанной реализации](symbols-0982.md#sym-981042)

<a id="sym-982861"></a>

## FGraphTrack::PostUpdate

Source/Developer/TraceInsights/Public/Insights/ViewModels/GraphTrack.h, строка 97 · prototype

```
UE_API void FGraphTrack::PostUpdate(const ITimingTrackUpdateContext & Context)
```

[Разбор связанной реализации](symbols-0982.md#sym-981043)

<a id="sym-982862"></a>

## FGraphTrack::PreDraw

Source/Developer/TraceInsights/Public/Insights/ViewModels/GraphTrack.h, строка 99 · prototype

```
UE_API void FGraphTrack::PreDraw(const ITimingTrackDrawContext & Context) const
```

[Разбор связанной реализации](symbols-0982.md#sym-981045)

<a id="sym-982863"></a>

## FGraphTrack::Draw

Source/Developer/TraceInsights/Public/Insights/ViewModels/GraphTrack.h, строка 100 · prototype

```
UE_API void FGraphTrack::Draw(const ITimingTrackDrawContext & Context) const
```

[Разбор связанной реализации](symbols-0982.md#sym-981046)

<a id="sym-982864"></a>

## FGraphTrack::DrawEvent

Source/Developer/TraceInsights/Public/Insights/ViewModels/GraphTrack.h, строка 101 · prototype

```
UE_API void FGraphTrack::DrawEvent(const ITimingTrackDrawContext & Context,const ITimingEvent & InTimingEvent,EDrawEventMode InDrawMode) const
```

[Разбор связанной реализации](symbols-0982.md#sym-981048)

<a id="sym-982865"></a>

## FGraphTrack::InitTooltip

Source/Developer/TraceInsights/Public/Insights/ViewModels/GraphTrack.h, строка 103 · prototype

```
UE_API void FGraphTrack::InitTooltip(FTooltipDrawState & InOutTooltip,const ITimingEvent & InTooltipEvent) const
```

[Разбор связанной реализации](symbols-0982.md#sym-981051)

<a id="sym-982866"></a>

## FGraphTrack::GetEvent

Source/Developer/TraceInsights/Public/Insights/ViewModels/GraphTrack.h, строка 105 · prototype

```
UE_API const TSharedPtr<const ITimingEvent> FGraphTrack::GetEvent(float InPosX,float InPosY,const FTimingTrackViewport & Viewport) const
```

[Разбор связанной реализации](symbols-0982.md#sym-981052)

<a id="sym-982867"></a>

## FGraphTrack::BuildContextMenu

Source/Developer/TraceInsights/Public/Insights/ViewModels/GraphTrack.h, строка 107 · prototype

```
UE_API void FGraphTrack::BuildContextMenu(FMenuBuilder & MenuBuilder)
```

[Разбор связанной реализации](symbols-0982.md#sym-981053)

<a id="sym-982868"></a>

## FGraphTrack::GetSeries

Source/Developer/TraceInsights/Public/Insights/ViewModels/GraphTrack.h, строка 111 · function

```
TArray<TSharedPtr<FGraphSeries>> & FGraphTrack::GetSeries()
```

Границы Ctags · строки 111–111

```
111 Возвращает AllSeries
```

<a id="sym-982869"></a>

## FGraphTrack::GetSharedValueViewport

Source/Developer/TraceInsights/Public/Insights/ViewModels/GraphTrack.h, строка 113 · function

```
FGraphValueViewport & FGraphTrack::GetSharedValueViewport()
```

Границы Ctags · строки 113–113

```
113 Возвращает SharedValueViewport
```

<a id="sym-982870"></a>

## FGraphTrack::GetSharedValueViewport

Source/Developer/TraceInsights/Public/Insights/ViewModels/GraphTrack.h, строка 114 · function

```
const FGraphValueViewport & FGraphTrack::GetSharedValueViewport() const
```

Границы Ctags · строки 114–114

```
114 Возвращает SharedValueViewport
```

<a id="sym-982871"></a>

## FGraphTrack::GetNumAddedEvents

Source/Developer/TraceInsights/Public/Insights/ViewModels/GraphTrack.h, строка 119 · function

```
int32 FGraphTrack::GetNumAddedEvents() const
```

AST · строки 119–119

```
119 Возвращает NumAddedEvents
```

<a id="sym-982872"></a>

## FGraphTrack::GetNumDrawPoints

Source/Developer/TraceInsights/Public/Insights/ViewModels/GraphTrack.h, строка 120 · function

```
int32 FGraphTrack::GetNumDrawPoints() const
```

AST · строки 120–120

```
120 Возвращает NumDrawPoints
```

<a id="sym-982873"></a>

## FGraphTrack::GetNumDrawLines

Source/Developer/TraceInsights/Public/Insights/ViewModels/GraphTrack.h, строка 121 · function

```
int32 FGraphTrack::GetNumDrawLines() const
```

AST · строки 121–121

```
121 Возвращает NumDrawLines
```

<a id="sym-982874"></a>

## FGraphTrack::GetNumDrawBoxes

Source/Developer/TraceInsights/Public/Insights/ViewModels/GraphTrack.h, строка 122 · function

```
int32 FGraphTrack::GetNumDrawBoxes() const
```

AST · строки 122–122

```
122 Возвращает NumDrawBoxes
```

<a id="sym-982875"></a>

## FGraphTrack::UpdateStats

Source/Developer/TraceInsights/Public/Insights/ViewModels/GraphTrack.h, строка 125 · prototype

```
UE_API void FGraphTrack::UpdateStats()
```

[Разбор связанной реализации](symbols-0982.md#sym-981044)

<a id="sym-982876"></a>

## FGraphTrack::DrawSeries

Source/Developer/TraceInsights/Public/Insights/ViewModels/GraphTrack.h, строка 127 · prototype

```
UE_API void FGraphTrack::DrawSeries(const FGraphSeries & Series,UE::Insights::FDrawContext & DrawContext,const FTimingTrackViewport & Viewport) const
```

[Разбор связанной реализации](symbols-0982.md#sym-981047)

<a id="sym-982877"></a>

## FGraphTrack::DrawVerticalAxisGrid

Source/Developer/TraceInsights/Public/Insights/ViewModels/GraphTrack.h, строка 129 · prototype

```
UE_API void FGraphTrack::DrawVerticalAxisGrid(const ITimingTrackDrawContext & Context) const
```

[Разбор связанной реализации](symbols-0982.md#sym-981049)

<a id="sym-982878"></a>

## FGraphTrack::DrawHeader

Source/Developer/TraceInsights/Public/Insights/ViewModels/GraphTrack.h, строка 130 · prototype

```
UE_API void FGraphTrack::DrawHeader(const ITimingTrackDrawContext & Context) const
```

[Разбор связанной реализации](symbols-0982.md#sym-981050)

<a id="sym-982879"></a>

## FGraphTrack::GetBorderY

Source/Developer/TraceInsights/Public/Insights/ViewModels/GraphTrack.h, строка 133 · function

```
float FGraphTrack::GetBorderY() const
```

AST · строки 133–133

```
133 Возвращает 0.0f
```

<a id="sym-982880"></a>

## FGraphTrack::ContextMenu_ToggleOption_CanExecute

Source/Developer/TraceInsights/Public/Insights/ViewModels/GraphTrack.h, строка 135 · prototype

```
UE_API bool FGraphTrack::ContextMenu_ToggleOption_CanExecute(EGraphOptions Option)
```

[Разбор связанной реализации](symbols-0982.md#sym-981054)

<a id="sym-982881"></a>

## FGraphTrack::ContextMenu_ToggleOption_Execute

Source/Developer/TraceInsights/Public/Insights/ViewModels/GraphTrack.h, строка 136 · prototype

```
UE_API void FGraphTrack::ContextMenu_ToggleOption_Execute(EGraphOptions Option)
```

[Разбор связанной реализации](symbols-0982.md#sym-981055)

<a id="sym-982882"></a>

## FGraphTrack::ContextMenu_ToggleOption_IsChecked

Source/Developer/TraceInsights/Public/Insights/ViewModels/GraphTrack.h, строка 137 · prototype

```
UE_API bool FGraphTrack::ContextMenu_ToggleOption_IsChecked(EGraphOptions Option)
```

[Разбор связанной реализации](symbols-0982.md#sym-981056)

<a id="sym-982883"></a>

## FGraphTrack::ContextMenu_ShowPointsWithBorder_CanExecute

Source/Developer/TraceInsights/Public/Insights/ViewModels/GraphTrack.h, строка 140 · prototype

```
UE_API bool FGraphTrack::ContextMenu_ShowPointsWithBorder_CanExecute()
```

[Разбор связанной реализации](symbols-0982.md#sym-981057)

<a id="sym-982884"></a>

## FGraphTrack::ContextMenu_UseEventDuration_CanExecute

Source/Developer/TraceInsights/Public/Insights/ViewModels/GraphTrack.h, строка 141 · prototype

```
UE_API bool FGraphTrack::ContextMenu_UseEventDuration_CanExecute()
```

[Разбор связанной реализации](symbols-0982.md#sym-981058)

<a id="sym-982885"></a>

## FRandomGraphTrack::FRandomGraphTrack

Source/Developer/TraceInsights/Public/Insights/ViewModels/GraphTrack.h, строка 176 · prototype

```
UE_API FRandomGraphTrack::FRandomGraphTrack()
```

Реализация для этой записи пока не установлена.

<a id="sym-982886"></a>

## FRandomGraphTrack::~FRandomGraphTrack

Source/Developer/TraceInsights/Public/Insights/ViewModels/GraphTrack.h, строка 177 · prototype

```
UE_API FRandomGraphTrack::~FRandomGraphTrack()
```

[Разбор связанной реализации](symbols-0982.md#sym-981061)

<a id="sym-982887"></a>

## FRandomGraphTrack::Update

Source/Developer/TraceInsights/Public/Insights/ViewModels/GraphTrack.h, строка 179 · prototype

```
UE_API void FRandomGraphTrack::Update(const ITimingTrackUpdateContext & Context)
```

[Разбор связанной реализации](symbols-0982.md#sym-981062)

<a id="sym-982888"></a>

## FRandomGraphTrack::AddDefaultSeries

Source/Developer/TraceInsights/Public/Insights/ViewModels/GraphTrack.h, строка 181 · prototype

```
UE_API void FRandomGraphTrack::AddDefaultSeries()
```

[Разбор связанной реализации](symbols-0982.md#sym-981060)

<a id="sym-982889"></a>

## FRandomGraphTrack::GenerateSeries

Source/Developer/TraceInsights/Public/Insights/ViewModels/GraphTrack.h, строка 184 · prototype

```
UE_API void FRandomGraphTrack::GenerateSeries(FGraphSeries & Series,const FTimingTrackViewport & Viewport,const int32 EventCount,int32 Seed)
```

[Разбор связанной реализации](symbols-0982.md#sym-981063)

<a id="sym-982890"></a>

## FGraphTrackBuilder::FPointInfo::FPointInfo

Source/Developer/TraceInsights/Public/Insights/ViewModels/GraphTrackBuilder.h, строка 24 · function

```
FGraphTrackBuilder::FPointInfo::FPointInfo()
```

AST · строки 24–24

```
24 Инициализирует — : bValid(false)
24 Пустое тело функции.
```

<a id="sym-982891"></a>

## FGraphTrackBuilder::FGraphTrackBuilder

Source/Developer/TraceInsights/Public/Insights/ViewModels/GraphTrackBuilder.h, строка 28 · prototype

```
UE_API FGraphTrackBuilder::FGraphTrackBuilder(FGraphTrack & InTrack,FGraphSeries & InSeries,const FTimingTrackViewport & InViewport)
```

[Разбор связанной реализации](symbols-0982.md#sym-981064)

<a id="sym-982892"></a>

## FGraphTrackBuilder::~FGraphTrackBuilder

Source/Developer/TraceInsights/Public/Insights/ViewModels/GraphTrackBuilder.h, строка 29 · prototype

```
UE_API FGraphTrackBuilder::~FGraphTrackBuilder()
```

[Разбор связанной реализации](symbols-0982.md#sym-981065)

<a id="sym-982893"></a>

## FGraphTrackBuilder::FGraphTrackBuilder

Source/Developer/TraceInsights/Public/Insights/ViewModels/GraphTrackBuilder.h, строка 34 · prototype

```
FGraphTrackBuilder::FGraphTrackBuilder(const FGraphTrackBuilder &)
```

Явное объявление · строки 34–34

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-982894"></a>

## FGraphTrackBuilder::operator =

Source/Developer/TraceInsights/Public/Insights/ViewModels/GraphTrackBuilder.h, строка 35 · prototype

```
FGraphTrackBuilder & FGraphTrackBuilder::operator =(const FGraphTrackBuilder &)
```

Явное объявление · строки 35–35

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-982895"></a>

## FGraphTrackBuilder::GetTrack

Source/Developer/TraceInsights/Public/Insights/ViewModels/GraphTrackBuilder.h, строка 37 · function

```
FGraphTrack & FGraphTrackBuilder::GetTrack() const
```

Границы Ctags · строки 37–37

```
37 Возвращает Track
```

<a id="sym-982896"></a>

## FGraphTrackBuilder::GetSeries

Source/Developer/TraceInsights/Public/Insights/ViewModels/GraphTrackBuilder.h, строка 38 · function

```
FGraphSeries & FGraphTrackBuilder::GetSeries() const
```

Границы Ctags · строки 38–38

```
38 Возвращает Series
```

<a id="sym-982897"></a>

## FGraphTrackBuilder::GetViewport

Source/Developer/TraceInsights/Public/Insights/ViewModels/GraphTrackBuilder.h, строка 39 · function

```
const FTimingTrackViewport & FGraphTrackBuilder::GetViewport() const
```

Границы Ctags · строки 39–39

```
39 Возвращает Viewport
```

<a id="sym-982898"></a>

## FGraphTrackBuilder::AddEvent

Source/Developer/TraceInsights/Public/Insights/ViewModels/GraphTrackBuilder.h, строка 41 · prototype

```
UE_API void FGraphTrackBuilder::AddEvent(double Time,double Duration,double Value,bool bConnected=true)
```

[Разбор связанной реализации](symbols-0982.md#sym-981066)

<a id="sym-982899"></a>

## FGraphTrackBuilder::BeginPoints

Source/Developer/TraceInsights/Public/Insights/ViewModels/GraphTrackBuilder.h, строка 44 · prototype

```
UE_API void FGraphTrackBuilder::BeginPoints()
```

[Разбор связанной реализации](symbols-0982.md#sym-981067)

<a id="sym-982900"></a>

## FGraphTrackBuilder::AddPoint

Source/Developer/TraceInsights/Public/Insights/ViewModels/GraphTrackBuilder.h, строка 45 · prototype

```
UE_API bool FGraphTrackBuilder::AddPoint(double Time,double Value)
```

[Разбор связанной реализации](symbols-0982.md#sym-981068)

<a id="sym-982901"></a>

## FGraphTrackBuilder::FlushPoints

Source/Developer/TraceInsights/Public/Insights/ViewModels/GraphTrackBuilder.h, строка 46 · prototype

```
UE_API void FGraphTrackBuilder::FlushPoints()
```

[Разбор связанной реализации](symbols-0982.md#sym-981069)

<a id="sym-982902"></a>

## FGraphTrackBuilder::EndPoints

Source/Developer/TraceInsights/Public/Insights/ViewModels/GraphTrackBuilder.h, строка 47 · prototype

```
UE_API void FGraphTrackBuilder::EndPoints()
```

[Разбор связанной реализации](symbols-0982.md#sym-981070)

<a id="sym-982903"></a>

## FGraphTrackBuilder::BeginConnectedLines

Source/Developer/TraceInsights/Public/Insights/ViewModels/GraphTrackBuilder.h, строка 49 · prototype

```
UE_API void FGraphTrackBuilder::BeginConnectedLines()
```

[Разбор связанной реализации](symbols-0982.md#sym-981071)

<a id="sym-982904"></a>

## FGraphTrackBuilder::AddConnectedLine

Source/Developer/TraceInsights/Public/Insights/ViewModels/GraphTrackBuilder.h, строка 50 · prototype

```
UE_API void FGraphTrackBuilder::AddConnectedLine(double Time,double Value,bool bNewBatch)
```

[Разбор связанной реализации](symbols-0982.md#sym-981072)

<a id="sym-982905"></a>

## FGraphTrackBuilder::FlushConnectedLine

Source/Developer/TraceInsights/Public/Insights/ViewModels/GraphTrackBuilder.h, строка 51 · prototype

```
UE_API void FGraphTrackBuilder::FlushConnectedLine()
```

[Разбор связанной реализации](symbols-0982.md#sym-981073)

<a id="sym-982906"></a>

## FGraphTrackBuilder::AddConnectedLinePoint

Source/Developer/TraceInsights/Public/Insights/ViewModels/GraphTrackBuilder.h, строка 52 · prototype

```
UE_API void FGraphTrackBuilder::AddConnectedLinePoint(float X,float Y)
```

[Разбор связанной реализации](symbols-0982.md#sym-981074)

<a id="sym-982907"></a>

## FGraphTrackBuilder::EndConnectedLines

Source/Developer/TraceInsights/Public/Insights/ViewModels/GraphTrackBuilder.h, строка 53 · prototype

```
UE_API void FGraphTrackBuilder::EndConnectedLines()
```

[Разбор связанной реализации](symbols-0982.md#sym-981075)

<a id="sym-982908"></a>

## FGraphTrackBuilder::BeginBoxes

Source/Developer/TraceInsights/Public/Insights/ViewModels/GraphTrackBuilder.h, строка 55 · prototype

```
UE_API void FGraphTrackBuilder::BeginBoxes()
```

[Разбор связанной реализации](symbols-0982.md#sym-981076)

<a id="sym-982909"></a>

## FGraphTrackBuilder::AddBox

Source/Developer/TraceInsights/Public/Insights/ViewModels/GraphTrackBuilder.h, строка 56 · prototype

```
UE_API void FGraphTrackBuilder::AddBox(double Time,double Duration,double Value)
```

[Разбор связанной реализации](symbols-0982.md#sym-981077)

<a id="sym-982910"></a>

## FGraphTrackBuilder::FlushBox

Source/Developer/TraceInsights/Public/Insights/ViewModels/GraphTrackBuilder.h, строка 57 · prototype

```
UE_API void FGraphTrackBuilder::FlushBox()
```

[Разбор связанной реализации](symbols-0982.md#sym-981078)

<a id="sym-982911"></a>

## FGraphTrackBuilder::EndBoxes

Source/Developer/TraceInsights/Public/Insights/ViewModels/GraphTrackBuilder.h, строка 58 · prototype

```
UE_API void FGraphTrackBuilder::EndBoxes()
```

[Разбор связанной реализации](symbols-0982.md#sym-981079)

<a id="sym-982912"></a>

## FGraphSeriesEvent::Equals

Source/Developer/TraceInsights/Public/Insights/ViewModels/GraphTrackEvent.h, строка 23 · function

```
bool FGraphSeriesEvent::Equals(const FGraphSeriesEvent & Other) const
```

AST · строки 23–26

```
25 Возвращает Time == Other.Time && Duration == Other.Duration && Value == Other.Value
```

<a id="sym-982913"></a>

## FGraphTrackEvent::FGraphTrackEvent

Source/Developer/TraceInsights/Public/Insights/ViewModels/GraphTrackEvent.h, строка 36 · function

```
FGraphTrackEvent::FGraphTrackEvent(const TSharedRef<const FGraphTrack> InTrack,const TSharedRef<const FGraphSeries> InSeries,const FGraphSeriesEvent & InSeriesEvent)
```

AST · строки 36–38

```
37 Инициализирует — : Track(InTrack), Series(InSeries), SeriesEvent(InSeriesEvent)
38 Пустое тело функции.
```

<a id="sym-982914"></a>

## FGraphTrackEvent::~FGraphTrackEvent

Source/Developer/TraceInsights/Public/Insights/ViewModels/GraphTrackEvent.h, строка 40 · prototype

```
FGraphTrackEvent::~FGraphTrackEvent()
```

Явное объявление · строки 40–40

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-982915"></a>

## FGraphTrackEvent::GetTrack

Source/Developer/TraceInsights/Public/Insights/ViewModels/GraphTrackEvent.h, строка 45 · prototype

```
UE_API const TSharedRef<const FBaseTimingTrack> FGraphTrackEvent::GetTrack() const
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 64](symbols-0983.md#sym-982920)

<a id="sym-982916"></a>

## FGraphTrackEvent::GetDepth

Source/Developer/TraceInsights/Public/Insights/ViewModels/GraphTrackEvent.h, строка 47 · function

```
uint32 FGraphTrackEvent::GetDepth() const
```

AST · строки 47–47

```
47 Возвращает 0
```

<a id="sym-982917"></a>

## FGraphTrackEvent::GetStartTime

Source/Developer/TraceInsights/Public/Insights/ViewModels/GraphTrackEvent.h, строка 49 · function

```
double FGraphTrackEvent::GetStartTime() const
```

AST · строки 49–49

```
49 Возвращает SeriesEvent.Time
```

<a id="sym-982918"></a>

## FGraphTrackEvent::GetEndTime

Source/Developer/TraceInsights/Public/Insights/ViewModels/GraphTrackEvent.h, строка 50 · function

```
double FGraphTrackEvent::GetEndTime() const
```

AST · строки 50–50

```
50 Возвращает SeriesEvent.Time + SeriesEvent.Duration
```

<a id="sym-982919"></a>

## FGraphTrackEvent::GetDuration

Source/Developer/TraceInsights/Public/Insights/ViewModels/GraphTrackEvent.h, строка 51 · function

```
double FGraphTrackEvent::GetDuration() const
```

AST · строки 51–51

```
51 Возвращает SeriesEvent.Duration
```

<a id="sym-982920"></a>

## FGraphTrackEvent::Equals

Source/Developer/TraceInsights/Public/Insights/ViewModels/GraphTrackEvent.h, строка 56 · function

```
bool FGraphTrackEvent::Equals(const ITimingEvent & Other) const
```

AST · строки 56–67

```
58 Если (GetTypeName() != Other.GetTypeName())
60   Возвращает false
63 Объявляет — const FGraphTrackEvent& OtherGraphEvent = Other.As<FGraphTrackEvent>();
64 Возвращает GetTrack() == Other.GetTrack() && Series == OtherGraphEvent.GetSeries() && SeriesEvent.Equals(OtherGraphEvent.GetSeriesEvent())
```

<a id="sym-982921"></a>

## FGraphTrackEvent::GetSeries

Source/Developer/TraceInsights/Public/Insights/ViewModels/GraphTrackEvent.h, строка 71 · function

```
const TSharedRef<const FGraphSeries> FGraphTrackEvent::GetSeries() const
```

AST · строки 71–71

```
71 Возвращает Series
```

<a id="sym-982922"></a>

## FGraphTrackEvent::GetSeriesEvent

Source/Developer/TraceInsights/Public/Insights/ViewModels/GraphTrackEvent.h, строка 72 · function

```
const FGraphSeriesEvent & FGraphTrackEvent::GetSeriesEvent() const
```

Границы Ctags · строки 72–72

```
72 Возвращает SeriesEvent
```

<a id="sym-982923"></a>

## FGraphTrackEvent::GetValue

Source/Developer/TraceInsights/Public/Insights/ViewModels/GraphTrackEvent.h, строка 73 · function

```
double FGraphTrackEvent::GetValue() const
```

AST · строки 73–73

```
73 Возвращает SeriesEvent.Value
```

<a id="sym-982924"></a>

## ITimingEvent::GetTrack

Source/Developer/TraceInsights/Public/Insights/ViewModels/ITimingEvent.h, строка 32 · prototype

```
const TSharedRef<const FBaseTimingTrack> ITimingEvent::GetTrack() const
```

Явное объявление · строки 32–32

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-982925"></a>

## ITimingEvent::CheckTrack

Source/Developer/TraceInsights/Public/Insights/ViewModels/ITimingEvent.h, строка 34 · function

```
bool ITimingEvent::CheckTrack(const FBaseTimingTrack * TrackPtr) const
```

AST · строки 34–34

```
34 Возвращает &GetTrack().Get() == TrackPtr
```

<a id="sym-982926"></a>

## ITimingEvent::GetDepth

Source/Developer/TraceInsights/Public/Insights/ViewModels/ITimingEvent.h, строка 36 · prototype

```
uint32 ITimingEvent::GetDepth() const
```

Явное объявление · строки 36–36

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-982927"></a>

## ITimingEvent::GetStartTime

Source/Developer/TraceInsights/Public/Insights/ViewModels/ITimingEvent.h, строка 38 · prototype

```
double ITimingEvent::GetStartTime() const
```

Явное объявление · строки 38–38

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-982928"></a>

## ITimingEvent::GetEndTime

Source/Developer/TraceInsights/Public/Insights/ViewModels/ITimingEvent.h, строка 39 · prototype

```
double ITimingEvent::GetEndTime() const
```

Явное объявление · строки 39–39

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-982929"></a>

## ITimingEvent::GetDuration

Source/Developer/TraceInsights/Public/Insights/ViewModels/ITimingEvent.h, строка 40 · prototype

```
double ITimingEvent::GetDuration() const
```

Явное объявление · строки 40–40

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-982930"></a>

## ITimingEvent::Equals

Source/Developer/TraceInsights/Public/Insights/ViewModels/ITimingEvent.h, строка 42 · prototype

```
bool ITimingEvent::Equals(const ITimingEvent & Other) const
```

Явное объявление · строки 42–42

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-982931"></a>

## ITimingEvent::AreEquals

Source/Developer/TraceInsights/Public/Insights/ViewModels/ITimingEvent.h, строка 44 · function

```
bool ITimingEvent::AreEquals(const ITimingEvent & A,const ITimingEvent & B)
```

Возвращает результат A.Equals с аргументами B. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 44–47

```
46 Возвращает A.Equals(B)
```

<a id="sym-982932"></a>

## ITimingEvent::AreValidAndEquals

Source/Developer/TraceInsights/Public/Insights/ViewModels/ITimingEvent.h, строка 49 · function

```
bool ITimingEvent::AreValidAndEquals(const TSharedPtr<const ITimingEvent> A,const TSharedPtr<const ITimingEvent> B)
```

AST · строки 49–52

```
51 Возвращает A.IsValid() && B.IsValid() && (*A).Equals(*B)
```

<a id="sym-982933"></a>

## ITimingEventFilter::FilterTrack

Source/Developer/TraceInsights/Public/Insights/ViewModels/ITimingEvent.h, строка 65 · prototype

```
bool ITimingEventFilter::FilterTrack(const FBaseTimingTrack & InTrack) const
```

Явное объявление · строки 65–65

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-982934"></a>

## ITimingEventFilter::FilterEvent

Source/Developer/TraceInsights/Public/Insights/ViewModels/ITimingEvent.h, строка 70 · prototype

```
bool ITimingEventFilter::FilterEvent(const ITimingEvent & InEvent) const
```

Явное объявление · строки 70–70

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-982935"></a>

## ITimingEventFilter::FilterEvent

Source/Developer/TraceInsights/Public/Insights/ViewModels/ITimingEvent.h, строка 71 · prototype

```
bool ITimingEventFilter::FilterEvent(double InEventStartTime,double InEventEndTime,uint32 InEventDepth,const TCHAR * InEventName,uint64 InEventType=0,uint32 InEventColor=0) const
```

Явное объявление · строки 71–71

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-982936"></a>

## ITimingEventFilter::GetChangeNumber

Source/Developer/TraceInsights/Public/Insights/ViewModels/ITimingEvent.h, строка 76 · prototype

```
uint32 ITimingEventFilter::GetChangeNumber() const
```

Явное объявление · строки 76–76

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-982937"></a>

## ITimingEventRelation::ITimingEventRelation

Source/Developer/TraceInsights/Public/Insights/ViewModels/ITimingEvent.h, строка 92 · function

```
ITimingEventRelation::ITimingEventRelation()
```

AST · строки 92–92

```
92 Пустое тело функции.
```

<a id="sym-982938"></a>

## ITimingEventRelation::~ITimingEventRelation

Source/Developer/TraceInsights/Public/Insights/ViewModels/ITimingEvent.h, строка 93 · prototype

```
ITimingEventRelation::~ITimingEventRelation()
```

Явное объявление · строки 93–93

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-982939"></a>

## ITimingEventRelation::Draw

Source/Developer/TraceInsights/Public/Insights/ViewModels/ITimingEvent.h, строка 95 · prototype

```
void ITimingEventRelation::Draw(const UE::Insights::FDrawContext & DrawContext,const FTimingTrackViewport & Viewport,const ITimingViewDrawHelper & Helper,const EDrawFilter Filter)
```

Явное объявление · строки 95–95

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-982940"></a>

## ITimingViewDrawHelper::GetWhiteBrush

Source/Developer/TraceInsights/Public/Insights/ViewModels/ITimingViewDrawHelper.h, строка 15 · prototype

```
const FSlateBrush * ITimingViewDrawHelper::GetWhiteBrush() const
```

Явное объявление · строки 15–15

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-982941"></a>

## ITimingViewDrawHelper::GetEventBorderBrush

Source/Developer/TraceInsights/Public/Insights/ViewModels/ITimingViewDrawHelper.h, строка 16 · prototype

```
const FSlateBrush * ITimingViewDrawHelper::GetEventBorderBrush() const
```

Явное объявление · строки 16–16

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-982942"></a>

## ITimingViewDrawHelper::GetHoveredEventBorderBrush

Source/Developer/TraceInsights/Public/Insights/ViewModels/ITimingViewDrawHelper.h, строка 17 · prototype

```
const FSlateBrush * ITimingViewDrawHelper::GetHoveredEventBorderBrush() const
```

Явное объявление · строки 17–17

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-982943"></a>

## ITimingViewDrawHelper::GetSelectedEventBorderBrush

Source/Developer/TraceInsights/Public/Insights/ViewModels/ITimingViewDrawHelper.h, строка 18 · prototype

```
const FSlateBrush * ITimingViewDrawHelper::GetSelectedEventBorderBrush() const
```

Явное объявление · строки 18–18

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-982944"></a>

## ITimingViewDrawHelper::GetEventFont

Source/Developer/TraceInsights/Public/Insights/ViewModels/ITimingViewDrawHelper.h, строка 19 · prototype

```
const FSlateFontInfo & ITimingViewDrawHelper::GetEventFont() const
```

Явное объявление · строки 19–19

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-982945"></a>

## ITimingViewDrawHelper::GetEdgeColor

Source/Developer/TraceInsights/Public/Insights/ViewModels/ITimingViewDrawHelper.h, строка 20 · prototype

```
FLinearColor ITimingViewDrawHelper::GetEdgeColor() const
```

Явное объявление · строки 20–20

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-982946"></a>

## ITimingViewDrawHelper::GetValidAreaColor

Source/Developer/TraceInsights/Public/Insights/ViewModels/ITimingViewDrawHelper.h, строка 21 · prototype

```
FLinearColor ITimingViewDrawHelper::GetValidAreaColor() const
```

Явное объявление · строки 21–21

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-982947"></a>

## ITimingViewDrawHelper::GetInvalidAreaColor

Source/Developer/TraceInsights/Public/Insights/ViewModels/ITimingViewDrawHelper.h, строка 22 · prototype

```
FLinearColor ITimingViewDrawHelper::GetInvalidAreaColor() const
```

Явное объявление · строки 22–22

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-982948"></a>

## ITimingViewDrawHelper::GetTrackNameTextColor

Source/Developer/TraceInsights/Public/Insights/ViewModels/ITimingViewDrawHelper.h, строка 23 · prototype

```
FLinearColor ITimingViewDrawHelper::GetTrackNameTextColor(const FBaseTimingTrack & Track) const
```

Явное объявление · строки 23–23

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-982949"></a>

## ITimingViewDrawHelper::GetTrackNameBackgroundColor

Source/Developer/TraceInsights/Public/Insights/ViewModels/ITimingViewDrawHelper.h, строка 24 · function

```
FLinearColor ITimingViewDrawHelper::GetTrackNameBackgroundColor(const FBaseTimingTrack & Track) const
```

Возвращает результат GetEdgeColor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 24–24

```
24 Возвращает GetEdgeColor()
```

<a id="sym-982950"></a>

## ITimingViewDrawHelper::GetHeaderBackgroundLayerId

Source/Developer/TraceInsights/Public/Insights/ViewModels/ITimingViewDrawHelper.h, строка 25 · prototype

```
int32 ITimingViewDrawHelper::GetHeaderBackgroundLayerId() const
```

Явное объявление · строки 25–25

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-982951"></a>

## ITimingViewDrawHelper::GetHeaderTextLayerId

Source/Developer/TraceInsights/Public/Insights/ViewModels/ITimingViewDrawHelper.h, строка 26 · prototype

```
int32 ITimingViewDrawHelper::GetHeaderTextLayerId() const
```

Явное объявление · строки 26–26

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-982952"></a>

## ITimingViewDrawHelper::GetRelationLayerId

Source/Developer/TraceInsights/Public/Insights/ViewModels/ITimingViewDrawHelper.h, строка 27 · prototype

```
int32 ITimingViewDrawHelper::GetRelationLayerId() const
```

Явное объявление · строки 27–27

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-982953"></a>

## ITimingViewDrawHelper::GetTextLayerId

Source/Developer/TraceInsights/Public/Insights/ViewModels/ITimingViewDrawHelper.h, строка 28 · prototype

```
int32 ITimingViewDrawHelper::GetTextLayerId() const
```

Явное объявление · строки 28–28

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-982954"></a>

## ITimingViewDrawHelper::GetFirstLayerId

Source/Developer/TraceInsights/Public/Insights/ViewModels/ITimingViewDrawHelper.h, строка 29 · prototype

```
int32 ITimingViewDrawHelper::GetFirstLayerId() const
```

Явное объявление · строки 29–29

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-982955"></a>

## ITimingViewDrawHelper::GetNumLayerIds

Source/Developer/TraceInsights/Public/Insights/ViewModels/ITimingViewDrawHelper.h, строка 30 · prototype

```
int32 ITimingViewDrawHelper::GetNumLayerIds() const
```

Явное объявление · строки 30–30

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-982956"></a>

## FThreadTrackEvent::FThreadTrackEvent

Source/Developer/TraceInsights/Public/Insights/ViewModels/ThreadTrackEvent.h, строка 19 · prototype

```
UE_API FThreadTrackEvent::FThreadTrackEvent(const TSharedRef<const FBaseTimingTrack> InTrack,double InStartTime,double InEndTime,uint32 InDepth)
```

Реализация для этой записи пока не установлена.

<a id="sym-982957"></a>

## FThreadTrackEvent::~FThreadTrackEvent

Source/Developer/TraceInsights/Public/Insights/ViewModels/ThreadTrackEvent.h, строка 20 · prototype

```
FThreadTrackEvent::~FThreadTrackEvent()
```

Явное объявление · строки 20–20

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-982958"></a>

## FThreadTrackEvent::GetTimerIndex

Source/Developer/TraceInsights/Public/Insights/ViewModels/ThreadTrackEvent.h, строка 22 · prototype

```
UE_API uint32 FThreadTrackEvent::GetTimerIndex() const
```

[Разбор связанной реализации](symbols-0982.md#sym-981197)

<a id="sym-982959"></a>

## FThreadTrackEvent::SetTimerIndex

Source/Developer/TraceInsights/Public/Insights/ViewModels/ThreadTrackEvent.h, строка 23 · prototype

```
UE_API void FThreadTrackEvent::SetTimerIndex(uint32 InTimerIndex)
```

[Разбор связанной реализации](symbols-0982.md#sym-981198)

<a id="sym-982960"></a>

## FThreadTrackEvent::GetTimerId

Source/Developer/TraceInsights/Public/Insights/ViewModels/ThreadTrackEvent.h, строка 25 · prototype

```
UE_API uint32 FThreadTrackEvent::GetTimerId() const
```

[Разбор связанной реализации](symbols-0982.md#sym-981199)

<a id="sym-982961"></a>

## FThreadTrackEvent::SetTimerId

Source/Developer/TraceInsights/Public/Insights/ViewModels/ThreadTrackEvent.h, строка 26 · prototype

```
UE_API void FThreadTrackEvent::SetTimerId(uint32 InTimerId)
```

[Разбор связанной реализации](symbols-0982.md#sym-981200)

<a id="sym-982962"></a>

## FTimingEvent::FTimingEvent

Source/Developer/TraceInsights/Public/Insights/ViewModels/TimingEvent.h, строка 28 · function

```
FTimingEvent::FTimingEvent(const TSharedRef<const FBaseTimingTrack> InTrack,double InStartTime,double InEndTime,uint32 InDepth,uint64 InType=uint64 (-1))
```

AST · строки 28–35

```
29 Инициализирует — : Track(InTrack) , StartTime(InStartTime) , EndTime(InEndTime) , ExclusiveTime(0.0) , Depth(InDepth) , Type(InType)
35 Пустое тело функции.
```

<a id="sym-982963"></a>

## FTimingEvent::~FTimingEvent

Source/Developer/TraceInsights/Public/Insights/ViewModels/TimingEvent.h, строка 37 · prototype

```
FTimingEvent::~FTimingEvent()
```

Явное объявление · строки 37–37

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-982964"></a>

## FTimingEvent::FTimingEvent

Source/Developer/TraceInsights/Public/Insights/ViewModels/TimingEvent.h, строка 39 · prototype

```
FTimingEvent::FTimingEvent(const FTimingEvent &)
```

Явное объявление · строки 39–39

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-982965"></a>

## FTimingEvent::operator =

Source/Developer/TraceInsights/Public/Insights/ViewModels/TimingEvent.h, строка 40 · prototype

```
FTimingEvent & FTimingEvent::operator =(const FTimingEvent &)
```

Явное объявление · строки 40–40

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-982966"></a>

## FTimingEvent::FTimingEvent

Source/Developer/TraceInsights/Public/Insights/ViewModels/TimingEvent.h, строка 42 · prototype

```
FTimingEvent::FTimingEvent(FTimingEvent &&)
```

Явное объявление · строки 42–42

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-982967"></a>

## FTimingEvent::operator =

Source/Developer/TraceInsights/Public/Insights/ViewModels/TimingEvent.h, строка 43 · prototype

```
FTimingEvent & FTimingEvent::operator =(FTimingEvent &&)
```

Явное объявление · строки 43–43

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-982968"></a>

## FTimingEvent::GetTrack

Source/Developer/TraceInsights/Public/Insights/ViewModels/TimingEvent.h, строка 48 · function

```
const TSharedRef<const FBaseTimingTrack> FTimingEvent::GetTrack() const
```

AST · строки 48–48

```
48 Возвращает Track
```

<a id="sym-982969"></a>

## FTimingEvent::GetDepth

Source/Developer/TraceInsights/Public/Insights/ViewModels/TimingEvent.h, строка 50 · function

```
uint32 FTimingEvent::GetDepth() const
```

AST · строки 50–50

```
50 Возвращает Depth
```

<a id="sym-982970"></a>

## FTimingEvent::GetStartTime

Source/Developer/TraceInsights/Public/Insights/ViewModels/TimingEvent.h, строка 52 · function

```
double FTimingEvent::GetStartTime() const
```

AST · строки 52–52

```
52 Возвращает StartTime
```

<a id="sym-982971"></a>

## FTimingEvent::GetEndTime

Source/Developer/TraceInsights/Public/Insights/ViewModels/TimingEvent.h, строка 53 · function

```
double FTimingEvent::GetEndTime() const
```

AST · строки 53–53

```
53 Возвращает EndTime
```

<a id="sym-982972"></a>

## FTimingEvent::GetDuration

Source/Developer/TraceInsights/Public/Insights/ViewModels/TimingEvent.h, строка 54 · function

```
double FTimingEvent::GetDuration() const
```

AST · строки 54–54

```
54 Возвращает EndTime - StartTime
```

<a id="sym-982973"></a>

## FTimingEvent::Equals

Source/Developer/TraceInsights/Public/Insights/ViewModels/TimingEvent.h, строка 56 · function

```
bool FTimingEvent::Equals(const ITimingEvent & Other) const
```

AST · строки 56–68

```
58 Если (GetTypeName() != Other.GetTypeName())
60   Возвращает false
63 Объявляет — const FTimingEvent& OtherTimingEvent = Other.As<FTimingEvent>();
64 Возвращает Track == Other.GetTrack() && Depth == OtherTimingEvent.GetDepth() && StartTime == OtherTimingEvent.GetStartTime() && EndTime == OtherTimingEvent.GetEndTime()
```

<a id="sym-982974"></a>

## FTimingEvent::GetSearchHandle

Source/Developer/TraceInsights/Public/Insights/ViewModels/TimingEvent.h, строка 72 · function

```
FTimingEventSearchHandle & FTimingEvent::GetSearchHandle() const
```

Границы Ctags · строки 72–72

```
72 Возвращает SearchHandle
```

<a id="sym-982975"></a>

## FTimingEvent::GetExclusiveTime

Source/Developer/TraceInsights/Public/Insights/ViewModels/TimingEvent.h, строка 74 · function

```
double FTimingEvent::GetExclusiveTime() const
```

AST · строки 74–74

```
74 Возвращает ExclusiveTime
```

<a id="sym-982976"></a>

## FTimingEvent::SetExclusiveTime

Source/Developer/TraceInsights/Public/Insights/ViewModels/TimingEvent.h, строка 75 · function

```
void FTimingEvent::SetExclusiveTime(double InExclusiveTime)
```

Выполняет присваивание ExclusiveTime из InExclusiveTime. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 75–75

```
75 Записывает в ExclusiveTime значение InExclusiveTime
```

<a id="sym-982977"></a>

## FTimingEvent::IsExclusiveTimeComputed

Source/Developer/TraceInsights/Public/Insights/ViewModels/TimingEvent.h, строка 76 · function

```
bool FTimingEvent::IsExclusiveTimeComputed() const
```

AST · строки 76–76

```
76 Возвращает bIsExclusiveTimeComputed
```

<a id="sym-982978"></a>

## FTimingEvent::SetIsExclusiveTimeComputed

Source/Developer/TraceInsights/Public/Insights/ViewModels/TimingEvent.h, строка 77 · function

```
void FTimingEvent::SetIsExclusiveTimeComputed(bool InIsExclusiveTime)
```

Выполняет присваивание bIsExclusiveTimeComputed из InIsExclusiveTime. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 77–77

```
77 Записывает в bIsExclusiveTimeComputed значение InIsExclusiveTime
```

<a id="sym-982979"></a>

## FTimingEvent::GetType

Source/Developer/TraceInsights/Public/Insights/ViewModels/TimingEvent.h, строка 79 · function

```
uint64 FTimingEvent::GetType() const
```

AST · строки 79–79

```
79 Возвращает Type
```

<a id="sym-982980"></a>

## FTimingEvent::ComputeEventColor

Source/Developer/TraceInsights/Public/Insights/ViewModels/TimingEvent.h, строка 81 · prototype

```
UE_API uint32 FTimingEvent::ComputeEventColor(uint32 Id)
```

Реализация для этой записи пока не установлена.

<a id="sym-982981"></a>

## FTimingEvent::ComputeEventColor

Source/Developer/TraceInsights/Public/Insights/ViewModels/TimingEvent.h, строка 82 · prototype

```
UE_API uint32 FTimingEvent::ComputeEventColor(const TCHAR * Str)
```

[Разбор связанной реализации](symbols-0982.md#sym-981202)

<a id="sym-982982"></a>

## FTimingEvent::ComputeEventColor

Source/Developer/TraceInsights/Public/Insights/ViewModels/TimingEvent.h, строка 83 · prototype

```
UE_API uint32 FTimingEvent::ComputeEventColor(const TCHAR * Str,TConstArrayView<uint8> Metadata)
```

[Разбор связанной реализации](symbols-0982.md#sym-981203)

<a id="sym-982983"></a>

## FTimingEvent::SetType

Source/Developer/TraceInsights/Public/Insights/ViewModels/TimingEvent.h, строка 86 · function

```
void FTimingEvent::SetType(uint64 InType)
```

Выполняет присваивание Type из InType. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 86–86

```
86 Записывает в Type значение InType
```

<a id="sym-982984"></a>

## FAcceptNoneTimingEventFilter::FAcceptNoneTimingEventFilter

Source/Developer/TraceInsights/Public/Insights/ViewModels/TimingEvent.h, строка 121 · function

```
FAcceptNoneTimingEventFilter::FAcceptNoneTimingEventFilter()
```

AST · строки 121–121

```
121 Пустое тело функции.
```

<a id="sym-982985"></a>

## FAcceptNoneTimingEventFilter::~FAcceptNoneTimingEventFilter

Source/Developer/TraceInsights/Public/Insights/ViewModels/TimingEvent.h, строка 122 · prototype

```
FAcceptNoneTimingEventFilter::~FAcceptNoneTimingEventFilter()
```

Явное объявление · строки 122–122

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-982986"></a>

## FAcceptNoneTimingEventFilter::FilterTrack

Source/Developer/TraceInsights/Public/Insights/ViewModels/TimingEvent.h, строка 124 · function

```
bool FAcceptNoneTimingEventFilter::FilterTrack(const FBaseTimingTrack & InTrack) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 124–124

```
124 Возвращает false
```

<a id="sym-982987"></a>

## FAcceptNoneTimingEventFilter::FilterEvent

Source/Developer/TraceInsights/Public/Insights/ViewModels/TimingEvent.h, строка 125 · function

```
bool FAcceptNoneTimingEventFilter::FilterEvent(const ITimingEvent & InEvent) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 125–125

```
125 Возвращает false
```

<a id="sym-982988"></a>

## FAcceptNoneTimingEventFilter::FilterEvent

Source/Developer/TraceInsights/Public/Insights/ViewModels/TimingEvent.h, строка 126 · function

```
bool FAcceptNoneTimingEventFilter::FilterEvent(double InEventStartTime,double InEventEndTime,uint32 InEventDepth,const TCHAR * InEventName,uint64 InEventType=0,uint32 InEventColor=0) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 126–126

```
126 Возвращает false
```

<a id="sym-982989"></a>

## FAcceptNoneTimingEventFilter::GetChangeNumber

Source/Developer/TraceInsights/Public/Insights/ViewModels/TimingEvent.h, строка 127 · function

```
uint32 FAcceptNoneTimingEventFilter::GetChangeNumber() const
```

AST · строки 127–127

```
127 Возвращает 0
```

<a id="sym-982990"></a>

## FAcceptAllTimingEventFilter::FAcceptAllTimingEventFilter

Source/Developer/TraceInsights/Public/Insights/ViewModels/TimingEvent.h, строка 137 · function

```
FAcceptAllTimingEventFilter::FAcceptAllTimingEventFilter()
```

AST · строки 137–137

```
137 Пустое тело функции.
```

<a id="sym-982991"></a>

## FAcceptAllTimingEventFilter::~FAcceptAllTimingEventFilter

Source/Developer/TraceInsights/Public/Insights/ViewModels/TimingEvent.h, строка 138 · prototype

```
FAcceptAllTimingEventFilter::~FAcceptAllTimingEventFilter()
```

Явное объявление · строки 138–138

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-982992"></a>

## FAcceptAllTimingEventFilter::FilterTrack

Source/Developer/TraceInsights/Public/Insights/ViewModels/TimingEvent.h, строка 140 · function

```
bool FAcceptAllTimingEventFilter::FilterTrack(const FBaseTimingTrack & InTrack) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 140–140

```
140 Возвращает true
```

<a id="sym-982993"></a>

## FAcceptAllTimingEventFilter::FilterEvent

Source/Developer/TraceInsights/Public/Insights/ViewModels/TimingEvent.h, строка 141 · function

```
bool FAcceptAllTimingEventFilter::FilterEvent(const ITimingEvent & InEvent) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 141–141

```
141 Возвращает true
```

<a id="sym-982994"></a>

## FAcceptAllTimingEventFilter::FilterEvent

Source/Developer/TraceInsights/Public/Insights/ViewModels/TimingEvent.h, строка 142 · function

```
bool FAcceptAllTimingEventFilter::FilterEvent(double InEventStartTime,double InEventEndTime,uint32 InEventDepth,const TCHAR * InEventName,uint64 InEventType=0,uint32 InEventColor=0) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 142–142

```
142 Возвращает true
```

<a id="sym-982995"></a>

## FAcceptAllTimingEventFilter::GetChangeNumber

Source/Developer/TraceInsights/Public/Insights/ViewModels/TimingEvent.h, строка 143 · function

```
uint32 FAcceptAllTimingEventFilter::GetChangeNumber() const
```

AST · строки 143–143

```
143 Возвращает 0
```

<a id="sym-982996"></a>

## FAggregatedTimingEventFilter::FAggregatedTimingEventFilter

Source/Developer/TraceInsights/Public/Insights/ViewModels/TimingEvent.h, строка 153 · function

```
FAggregatedTimingEventFilter::FAggregatedTimingEventFilter()
```

AST · строки 153–153

```
153 Инициализирует — : ChangeNumber(0)
153 Пустое тело функции.
```

<a id="sym-982997"></a>

## FAggregatedTimingEventFilter::~FAggregatedTimingEventFilter

Source/Developer/TraceInsights/Public/Insights/ViewModels/TimingEvent.h, строка 154 · prototype

```
FAggregatedTimingEventFilter::~FAggregatedTimingEventFilter()
```

Явное объявление · строки 154–154

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-982998"></a>

## FAggregatedTimingEventFilter::GetChangeNumber

Source/Developer/TraceInsights/Public/Insights/ViewModels/TimingEvent.h, строка 162 · function

```
uint32 FAggregatedTimingEventFilter::GetChangeNumber() const
```

AST · строки 162–162

```
162 Возвращает ChangeNumber
```

<a id="sym-982999"></a>

## FAggregatedTimingEventFilter::GetChildren

Source/Developer/TraceInsights/Public/Insights/ViewModels/TimingEvent.h, строка 166 · function

```
const TArray<TSharedPtr<ITimingEventFilter>> FAggregatedTimingEventFilter::GetChildren() const
```

AST · строки 166–166

```
166 Возвращает Children
```

<a id="sym-983000"></a>

## FAggregatedTimingEventFilter::AddChild

Source/Developer/TraceInsights/Public/Insights/ViewModels/TimingEvent.h, строка 167 · function

```
void FAggregatedTimingEventFilter::AddChild(TSharedPtr<ITimingEventFilter> InFilter)
```

AST · строки 167–167

```
167 Вызывает Children.Add(InFilter)
167 Операция — ChangeNumber++
```

